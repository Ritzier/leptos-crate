#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::rc::Rc;

use any_spawner::Executor;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use use_intersection_observer::*;
use wasm_bindgen_test::*;
use web_sys::Element;

wasm_bindgen_test_configure!(run_in_browser);

// ---------------------------------------------------------------------------
// Test constants
// ---------------------------------------------------------------------------

/// A small box in the top-left of the viewport.
const ON_SCREEN_STYLE: &str = "position: fixed; left: 0; top: 0; width: 20px; height: 20px;";

/// The same box, moved entirely outside the viewport.
const OFF_SCREEN_STYLE: &str = "position: fixed; left: -100px; top: 0; width: 20px; height: 20px;";

/// How long to wait for the observer to deliver its callback.
const OBSERVER_SETTLE_MS: u32 = 150;

// ---------------------------------------------------------------------------
// Shared types
// ---------------------------------------------------------------------------

/// Sequence of `is_intersecting` values seen by the observer callback.
type Seen = Rc<RefCell<Vec<bool>>>;

// ---------------------------------------------------------------------------
// DOM helpers
// ---------------------------------------------------------------------------

fn body() -> web_sys::Element {
    document().body().unwrap().into()
}

fn append_box(parent: &web_sys::Element, style: &str) -> web_sys::Element {
    let el = document().create_element("div").unwrap();
    el.set_attribute("style", style).unwrap();
    parent.append_child(&el).unwrap();
    el
}

// ---------------------------------------------------------------------------
// Test fixture
// ---------------------------------------------------------------------------

/// Sets up the WASM executor, a reactive `Owner`, an on-screen element, and a
/// recorder that captures every callback the observer fires.
struct TestFixture {
    el: web_sys::Element,
    seen: Seen,
    _owner: Owner,
}

impl TestFixture {
    /// Initialize the executor + reactive owner and mount an on-screen box.
    fn new() -> Self {
        let _ = Executor::init_wasm_bindgen();
        let owner = Owner::new();
        owner.set();

        let el = append_box(&body(), ON_SCREEN_STYLE);

        Self {
            el,
            seen: Default::default(),
            _owner: owner,
        }
    }

    /// Create an intersection observer on the fixture's element using default
    /// options, recording each callback's `is_intersecting` flag into `seen`.
    fn intersection_observer(
        &self,
    ) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone> {
        use_intersection_observer(self.el.clone(), self.callback())
    }

    /// Create an intersection observer on the fixture's element using the
    /// supplied options, recording each callback's `is_intersecting` flag into
    /// `seen`.
    fn intersection_observer_with_options(
        &self,
        options: UseIntersectionObserverOptions<Element>,
    ) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone> {
        use_intersection_observer_with_options(self.el.clone(), self.callback(), options)
    }

    /// Build a callback that appends each entry's `is_intersecting` flag to
    /// `self.seen`.
    fn callback(
        &self,
    ) -> impl FnMut(Vec<web_sys::IntersectionObserverEntry>, web_sys::IntersectionObserver) + 'static
    {
        let seen = Rc::clone(&self.seen);
        move |entries, _| {
            seen.borrow_mut()
                .extend(entries.iter().map(|e| e.is_intersecting()));
        }
    }

    /// Move the observed element fully out of the viewport.
    fn move_off_screen(&self) {
        self.el.set_attribute("style", OFF_SCREEN_STYLE).unwrap();
    }

    /// Wait long enough for the observer to deliver its latest callback.
    async fn settle(&self) {
        TimeoutFuture::new(OBSERVER_SETTLE_MS).await;
    }

    /// Snapshot of the recorded `is_intersecting` values.
    fn seen(&self) -> Vec<bool> {
        self.seen.borrow().clone()
    }

    /// Number of callbacks received so far.
    fn seen_len(&self) -> usize {
        self.seen.borrow().len()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[wasm_bindgen_test]
async fn reports_intersection_changes() {
    let fixture = TestFixture::new();

    let UseIntersectionObserverReturn { is_active, .. } = fixture.intersection_observer();

    fixture.settle().await;
    assert!(is_active.get_untracked());
    assert_eq!(fixture.seen(), vec![true]);

    fixture.move_off_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![true, false]);
}

#[wasm_bindgen_test]
async fn pause_and_resume_observing() {
    let fixture = TestFixture::new();

    let UseIntersectionObserverReturn {
        pause,
        resume,
        is_active,
    } = fixture.intersection_observer();

    fixture.settle().await;
    assert_eq!(fixture.seen_len(), 1);

    pause();
    assert!(!is_active.get_untracked());

    fixture.move_off_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen_len(), 1, "no callbacks while paused");

    resume();
    assert!(is_active.get_untracked());
    fixture.settle().await;
    assert_eq!(
        fixture.seen().last(),
        Some(&false),
        "resuming reports the current state"
    );
}

#[wasm_bindgen_test]
async fn does_not_start_when_not_immediate() {
    // Don't start
    let immediate = false;

    let fixture = TestFixture::new();

    let UseIntersectionObserverReturn {
        pause: _,
        resume,
        is_active,
    } = fixture.intersection_observer_with_options(UseIntersectionObserverOptions {
        immediate,
        ..Default::default()
    });

    fixture.settle().await;
    assert!(!is_active.get_untracked());
    assert!(fixture.seen().is_empty());

    resume();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![true]);
}
