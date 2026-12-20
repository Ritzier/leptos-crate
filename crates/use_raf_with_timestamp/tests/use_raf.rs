use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use use_raf_with_timestamp::{Pausable, UseRafFnCallbackArgs, use_raf_with_timestamp};
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
async fn first_frame_after_resume_does_not_span_the_pause() {
    let owner = Owner::new();
    owner.set();

    let deltas: Rc<RefCell<Vec<f64>>> = Rc::new(RefCell::new(Vec::new()));
    let last_timestamp = Rc::new(Cell::new(0.0));

    let Pausable {
        is_active: _,
        pause,
        resume,
    } = use_raf_with_timestamp(
        {
            let deltas = Rc::clone(&deltas);
            let last_timestamp = Rc::clone(&last_timestamp);

            move |UseRafFnCallbackArgs { timestamp }| {
                let prev = last_timestamp.get();
                let delta = if prev == 0.0 { 0.0 } else { timestamp - prev };
                deltas.borrow_mut().push(delta);
                last_timestamp.set(timestamp);
            }
        },
        true,
    );

    let resume = {
        let last_timestamp = Rc::clone(&last_timestamp);
        move || {
            last_timestamp.set(0.0);
            resume();
        }
    };

    TimeoutFuture::new(200).await;

    pause();
    let frames_before_pause = deltas.borrow().len();
    assert!(
        frames_before_pause > 0,
        "the callback should have run while active"
    );

    // Stay paused far longer than a frame.
    TimeoutFuture::new(600).await;
    assert_eq!(
        deltas.borrow().len(),
        frames_before_pause,
        "the callback must not run while paused"
    );

    resume();
    TimeoutFuture::new(200).await;
    pause();

    let deltas = deltas.borrow();
    assert!(
        deltas.len() > frames_before_pause,
        "the callback should run again after resuming"
    );

    let first_after_resume = deltas[frames_before_pause];
    assert!(
        first_after_resume < 100.0,
        "the first delta after resuming was {first_after_resume}ms, which includes the paused time"
    );
}

#[wasm_bindgen_test]
async fn raf_state_drops_when_owner_and_pausable_are_dropped() {
    let owner = Owner::new();
    owner.set();

    let marker: Rc<()> = Rc::new(());
    let marker_for_cb = Rc::clone(&marker);
    let call_count = Rc::new(Cell::new(0usize));
    let call_count_for_cb = Rc::clone(&call_count);

    let pausable = use_raf_with_timestamp(
        move |_| {
            // `black_box` prevents the compiler from eliding the capture —
            // we need `marker_for_cb` to actually live inside the closure.
            std::hint::black_box(&marker_for_cb);
            call_count_for_cb.set(call_count_for_cb.get() + 1);
        },
        true,
    );

    // Let some frames run so we can be sure the hook is live and that the
    // closure really is being invoked.
    TimeoutFuture::new(200).await;
    assert!(
        call_count.get() > 0,
        "the callback should have run while the effect is active"
    );
    assert_eq!(
        Rc::strong_count(&marker),
        2,
        "callback's captured data should be held inside RafState"
    );

    // Run the owner's cleanup callbacks: this invokes `on_cleanup` → `pause()`
    // (which cancels any pending RAF) and then drops the cleanup closure,
    // releasing its Rc<RafState> clone.
    //
    // If your leptos version doesn't expose `Owner::cleanup`, use
    // `owner.dispose()` or plain `drop(owner)` instead (any of these should
    // trigger the cleanup stack).
    owner.cleanup();

    // Sanity: the `Pausable` still owns Rc<RafState>, so the callback is
    // not yet freed.
    assert_eq!(
        Rc::strong_count(&marker),
        2,
        "RafState should still be alive while the Pausable handle exists"
    );

    // Drop the handle: this releases the last two Rc<RafState> clones (the
    // `pause` and `resume` closures). Strong count hits 0 → RafState::drop
    // runs → `callback` field drops → our marker clone is freed.
    drop(pausable);

    assert_eq!(
        Rc::strong_count(&marker),
        1,
        "RafState and its callback should have been dropped"
    );

    // Also verify the observable behavior: the RAF loop must not keep
    // firing after RafState drops.
    let frames_at_drop = call_count.get();
    TimeoutFuture::new(200).await;
    assert_eq!(
        call_count.get(),
        frames_at_drop,
        "no frames should fire after RafState drops"
    );
}
