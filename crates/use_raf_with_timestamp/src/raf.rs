use leptos::prelude::*;

/// Creates a `requestAnimationFrame`-driven effect that can be paused and resumed.
///
/// The callback is invoked on every animation frame (roughly 60 times per second on
// most displays) while the effect is active. Calling `pause()` stops the loop and
/// cancels any pending frame; calling `resume()` restarts it.
///
/// # Parameters
/// - `callback`: The function to run on each animation frame.
/// - `immediate`: If `true`, the loop starts as soon as this hook is called.
///   If `false`, the caller must invoke `resume()` manually to start it.
///
/// # Returns
/// A [`Pauseable`] handle exposing:
/// - `is_active`: a `ReadSignal<bool>` that is `true` while the loop is running.
/// - `pause`: stop the loop.
/// - `resume`: (re)starts the loop.
///
/// # Platform behavior
/// - With the `hydrate` feature (client-side / WASM), the implementation wires into
///   the browser's `requestAnimationFrame` API using a self-rescheduling `Closure`.
/// - Without it (SSR / non-WASM), it degrades to a no-op that only tracks the
///   `is_active` signal so the same API shape compiles everywhere.
pub fn use_raf_with_timestamp(
    callback: impl Fn(UseRafFnCallbackArgs) + 'static,
    immediate: bool,
) -> Pausable<impl Fn() + Clone + Send + Sync, impl Fn() + Clone + Send + Sync> {
    // Shared reactive flag telling consumers (and the loop itself) whether the
    // effect is currently active. `false` initially so `immediate` controls start.
    let (is_active, set_active) = signal(false);

    // Compile-time branch based on whether we're running in the browser (hydrate).
    cfg_select! {
        feature = "hydrate" => {
            // WASM-only imports. `Rc`/`RefCell`/`Cell` are used because everything
            // here runs on a single thread (the JS event loop).
            use std::cell::{Cell, RefCell};
            use std::rc::Rc;

            use leptos::prelude::{ReadSignal, WriteSignal};
            use leptos::wasm_bindgen::{JsCast, closure::Closure};
            // `SendWrapper` lets us wrap non-`Send` Rc-based closures so the
            // returned `Pausable` satisfies the `Send + Sync` bounds expected by
            // callers, even though we know they only run on the JS thread.
            use send_wrapper::SendWrapper;

            type AnimationCallback = Closure<dyn Fn(f64)>;

            /// Internal state backing one `use_raf_fn` instance.
            ///
            /// Kept alive inside an `Rc` so the `Closure` passed to
            /// `requestAnimationFrame` can hold a `Weak` reference back to it and
            /// break the reference cycle on drop.
            struct RafState<F: Fn(UseRafFnCallbackArgs) + 'static> {
                /// Reactive flag mirroring whether the loop is running.
                is_active: ReadSignal<bool>,
                /// Setter paired with `is_active`.
                set_active: WriteSignal<bool>,
                /// The user's per-frame callback.
                callback: F,
                /// Handle returned by the most recent `requestAnimationFrame` call,
                /// stored so it can be cancelled on pause / drop
                handle: Cell<Option<i32>>,
                /// The JS closure registered with `requestAnimationFrame`. Lazily
                /// created by `ensure_closure` because it needs a `Rc` to `self`
                closure: RefCell<Option<AnimationCallback>>,
            }

            impl<F: Fn(UseRafFnCallbackArgs) + 'static> RafState<F> {
                /// Lazily creates the JS-facing `Closure` that will drive the loop.
                ///
                /// We only create this once per state and reuse it across frames,
                /// which is essential: allocating a new `Closure` every frame would
                /// leak unless manually freed.
                fn ensure_closure(self: &Rc<Self>) {
                    let mut slot = self.closure.borrow_mut();
                    if slot.is_some() {
                        return;
                    }

                    let weak = Rc::downgrade(self);
                    *slot = Some(Closure::wrap(Box::new(move |timestamp: f64| {
                        if let Some(this) = weak.upgrade() {
                            Self::tick(&this, timestamp);
                        }
                    }) as Box<dyn Fn(f64)>));
                }

                /// Schedules the next animation frame, creating the closure if
                /// needed, and stores the returned handle.
                fn schedule(self: &Rc<Self>) {
                    Self::ensure_closure(self);

                    let slot = self.closure.borrow();
                    // Reinterpret the type `Closure<dyn Fn()>` as a raw
                    // `js_sys::Function` so it can be handled to `requestAnimationFrame`
                    let func = slot.as_ref().unwrap().as_ref().unchecked_ref();
                    // `ok()` converts the `Result` into `Option`; a missing handle
                    // is tolerated (the loop simply stops).
                    let handle = window().request_animation_frame(func).ok();
                    self.handle.set(handle);
                }

                /// Body run on each animation frame.
                ///
                /// Order of operations:
                /// 1. Bail out if the effect has been paused since the frame was queued.
                /// 2. Invoke the user callback.
                /// 3. Bail out again if the callback itself paused the effect
                ///    (e.g. by calling `pause()` from inside the callback).
                ///
                /// 4.Schedule the next frame
                fn tick(self: &Rc<Self>, timestamp: f64) {
                    if !self.is_active.try_get_untracked().unwrap_or_default() {
                        return;
                    }

                    (self.callback)(UseRafFnCallbackArgs { timestamp });

                    if !self.is_active.try_get_untracked().unwrap_or_default() {
                        return;
                    }

                    Self::schedule(self);
                }

                /// Starts the loop if it isn't already running. Idempotent.
                fn resume(self: &Rc<Self>) {
                    // `unwrap_or(true)` treats "no signal value available yet"
                    // as active, so the first `resume` still transition state.
                    if !self.is_active.try_get_untracked().unwrap_or(true) {
                        self.set_active.set(true);
                        Self::schedule(self);
                    }
                }

                /// Stop the loop and cancel any pending frame.
                fn pause(self: &Rc<Self>) {
                    if self.is_active.try_get_untracked().unwrap_or_default() {
                        self.set_active.set(false);
                    }

                    if let Some(handle) = self.handle.take() {
                        let _ = window().cancel_animation_frame(handle);
                    }
                }
            }

            // On drop, make sure a queued frame is cancelled and the closure is
            // released. This prevents callbacks from firing after the component
            // owning this hook has been cleaned up.
            impl<F: Fn(UseRafFnCallbackArgs) + 'static> Drop for RafState<F> {
                fn drop(&mut self) {
                    if let Some(handle) = self.handle.take() {
                        let _ = window().cancel_animation_frame(handle);
                    }
                    self.closure.borrow_mut().take();
                }
            }

            // Own the shared state. All the returned closures will hold clones of
            // this `Rc` and drive it from the JS thread.
            let state = Rc::new(RafState {
                is_active,
                set_active,
                callback,
                handle: Cell::new(None),
                closure: RefCell::new(None),
            });

            // Build the public `resume` closure. `SendWrapper` asserts that this
            // (non-Send, Rc-based) closure will only ever be used on one thread,
            // satisfying the API's `Send + Sync` bounds.
            let resume = {
                let state = Rc::clone(&state);
                let wrapped = SendWrapper::new(move || RafState::resume(&state));
                move || wrapped()
            };

            // Build the public `pause` closure, same wrapping story.
            let pause = {
                let state = Rc::clone(&state);
                let wrapped = SendWrapper::new(move || RafState::pause(&state));
                move || wrapped()
            };

            // Optionally kick it off right away.
            if immediate {
                resume();
            }

            // Ensure the loop is paused when the owning scope is cleaned up.
            on_cleanup({
                let pause = pause.clone();
                move || pause()
            });

            Pausable { is_active, pause, resume }
        }

        _ => {
            // SSR / non-hydrate path: there is no `requestAnimationFrame`, so the
            // "effect" is a no-op that only flips the `is_active` signal. This
            // keeps the function's API identical across targets.
            let _ = callback;

            let resume = move || set_active.set(true);
            let pause = move || set_active.set(false);

            if immediate {
                resume();
            }

            on_cleanup({
                move || pause()
            });

            Pausable { is_active, pause, resume }
        }
    }
}

/// A handle returned by effects that can be paused and resumed.
///
/// `PauseFn` and `ResumeFn` are generic so callers can keep their concrete
/// closure types (which may not be nameable). Both must be `Clone + Send + Sync`
/// so the handle can be cloned and moved across closures freely.
#[derive(Clone)]
pub struct Pausable<PauseFn, ResumeFn>
where
    PauseFn: Fn() + Clone + Send + Sync,
    ResumeFn: Fn() + Clone + Send + Sync,
{
    /// A Signal that indicates whether a pausable instance is active. `false` when paused.
    pub is_active: ReadSignal<bool>,

    /// Temporarily pause the effect from executing.
    pub pause: PauseFn,

    /// Resume the effect.
    pub resume: ResumeFn,
}

/// Type of the argument for the callback of [`use_raf_with_timestamp`].
pub struct UseRafFnCallbackArgs {
    /// Time elapsed since the creation of the web page. See [MDN Docs](https://developer.mozilla.org/en-US/docs/Web/API/DOMHighResTimeStamp#the_time_origin) Time origin.
    pub timestamp: f64,
}
