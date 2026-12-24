#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::rc::Rc;

use any_spawner::Executor;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use use_intersection_observer::*;
use wasm_bindgen_test::*;
use web_sys::Element;
use web_sys::wasm_bindgen::JsCast;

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
    ratios: Rc<RefCell<Vec<f64>>>,
    _owner: Owner,
}

impl TestFixture {
    /// Initialize the executor + reactive owner and mount an on-screen box.
    fn new() -> Self {
        let _ = Executor::init_wasm_bindgen();
        let owner = Owner::new();
        owner.set();

        let el = append_box(&body(), OFF_SCREEN_STYLE);

        Self {
            el,
            seen: Default::default(),
            ratios: Default::default(),
            _owner: owner,
        }
    }

    /// Create an intersection observer on the fixture's element using default
    /// options, recording each callback's `is_intersecting` flag into `seen`.
    fn intersection_observer(
        &self,
    ) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone> {
        use_intersection_observer(vec![self.el.clone()], self.callback())
    }

    /// Create an intersection observer on the fixture's element using the
    /// supplied options, recording each callback's `is_intersecting` flag into
    /// `seen`.
    fn intersection_observer_with_options(
        &self,
        options: UseIntersectionObserverOptions<Element>,
    ) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone> {
        use_intersection_observer_with_options(vec![self.el.clone()], self.callback(), options)
    }

    /// Build a callback that appends each entry's `is_intersecting` flag to
    /// `self.seen`.
    fn callback(
        &self,
    ) -> impl FnMut(Vec<web_sys::IntersectionObserverEntry>, web_sys::IntersectionObserver) + 'static
    {
        let seen = Rc::clone(&self.seen);
        let ratios = Rc::clone(&self.ratios);
        move |entries, _| {
            let mut r = ratios.borrow_mut();
            let mut s = seen.borrow_mut();
            for e in &entries {
                r.push(e.intersection_ratio());
                s.extend(std::iter::once(e.is_intersecting()));
            }
        }
    }

    /// Move the observed element fully out of the viewport.
    fn move_off_screen(&self) {
        self.el.set_attribute("style", OFF_SCREEN_STYLE).unwrap();
    }

    /// Move the observed element into the top-left corner of the viewport so
    /// that it is fully visible.
    fn move_on_screen(&self) {
        self.el.set_attribute("style", ON_SCREEN_STYLE).unwrap()
    }

    /// Position the observed element so that `ratio` of its height is inside the
    /// viewport, with the element's bottom overflowing past the viewport's bottom
    /// edge. This exercises intermediate intersection ratios.
    fn move_to_visible_ratio(&self, ratio: f64) {
        let el: &web_sys::HtmlElement = self.el.unchecked_ref();
        let rect = el.get_bounding_client_rect();
        assert!(
            rect.height() > 0.0,
            "move_to_visible_ratio: element has zero height; is OFF_SCREEN_STYLE \
         collapsing it? (needed {}px of height to place at ratio {})",
            rect.height(),
            ratio,
        );

        let viewport_height = web_sys::window()
            .unwrap()
            .inner_height()
            .unwrap()
            .as_f64()
            .unwrap();

        // Element top at (viewport_height - ratio * height) → visible overlap is
        // exactly `ratio * height`, so the reported ratio ≈ `ratio`.
        let top = viewport_height - ratio * rect.height();

        let style = el.style();
        style.set_property("position", "fixed").unwrap();
        style.set_property("left", "0px").unwrap();
        style.set_property("top", &format!("{top}px")).unwrap();
        style.set_property("right", "auto").unwrap();
        style.set_property("bottom", "auto").unwrap();
        style.set_property("transform", "none").unwrap();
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

    /// Snapshot of the recorded `intersection_ratio` values, one per reported
    /// entry.
    fn ratios(&self) -> Vec<f64> {
        self.ratios.borrow().clone()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// An observer created with default options fires when the element transitions
/// between intersecting and non-intersecting states.
///
/// The fixture starts off-screen, so the first callback reports `false`. Moving
/// the element on-screen produces `true`, and moving if off-screen again
/// produces `false`
#[wasm_bindgen_test]
async fn reports_intersection_changes() {
    let fixture = TestFixture::new();

    let UseIntersectionObserverReturn { is_active, .. } = fixture.intersection_observer();

    fixture.settle().await;
    assert!(is_active.get_untracked());
    assert_eq!(fixture.seen(), vec![false]);

    fixture.move_on_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true]);

    fixture.move_off_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true, false]);
}

/// Pausing an observer suppresses callbacks without discarding the element;
/// resuming re-observes and reports the element's current intersection state.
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

/// With `immediate: false`, the observer stays idle until `resume` is invoked,
/// and only then begins reporting (starting with the element's current state).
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
    assert_eq!(fixture.seen(), vec![false]);

    fixture.move_on_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true]);
}

/// With multiple thresholds configured, the observer fires on each threshold
/// crossing, reporting the updated intersection ratio in every callbcak.
///
/// The element is progressively revealed (crossing 0.1, 0.2, then 0.3 upward),
/// the hidden again (crossing all three downward) and fully revealed once more
/// (crossing all three upward).
#[wasm_bindgen_test]
async fn fires_on_each_threshold_crossing() {
    let fixture = TestFixture::new();

    let options = UseIntersectionObserverOptions {
        thresholds: vec![0.1, 0.2, 0.3],
        ..Default::default()
    };
    let UseIntersectionObserverReturn { is_active, .. } =
        fixture.intersection_observer_with_options(options);

    fixture.settle().await;
    assert!(is_active.get_untracked());
    assert_eq!(fixture.seen(), vec![false]);
    assert_eq!(fixture.ratios(), vec![0.0]);

    // ~15% visible: crosses the 0.1 threshold only.
    fixture.move_to_visible_ratio(0.15);
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true]);
    let ratios = fixture.ratios();
    assert_eq!(ratios.len(), 2);
    assert!(
        (ratios[1] - 0.15).abs() < 0.05,
        "expected ratio ~0.15, got {}",
        ratios[1]
    );

    // ~25% visible: crosses the 0.2 threshold.
    fixture.move_to_visible_ratio(0.25);
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true, true]);
    let ratios = fixture.ratios();
    assert_eq!(ratios.len(), 3);
    assert!(
        (ratios[2] - 0.25).abs() < 0.05,
        "expected ratio ~0.25, got {}",
        ratios[2]
    );

    // ~50% visible: crosses the 0.3 threshold.
    fixture.move_to_visible_ratio(0.5);
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true, true, true]);
    let ratios = fixture.ratios();
    assert_eq!(ratios.len(), 4);
    assert!(
        (ratios[3] - 0.5).abs() < 0.05,
        "expected ratio ~0.5, got {}",
        ratios[3]
    );

    // Fully off screen: crosses 0.3, 0.2, 0.1 downward.
    fixture.move_off_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true, true, true, false]);
    assert_eq!(fixture.ratios().last(), Some(&0.0));

    // Fully on screen: crosses 0.1, 0.2, 0.3 upward.
    fixture.move_on_screen();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![false, true, true, true, false, true]);
    assert_eq!(fixture.ratios().last(), Some(&1.0));
}

/// A positive `root_margin` expands the root's intersection box, so an element
/// that is fully outside the viewport can still be reported as intersecting.
///
/// The fixture's element sits at `left: -100px` with `width: 20px`, i.e. it
/// occupies `x ∈ [-100, -80]`. A `200px` root margin expands the root box to
/// `x ∈ [-200, viewport_width + 200]`, fully containing the element (ratio
/// `1.0`). Pushing the element past that expanded box (`left: -300px`) brings
/// it back out of view (ratio `0.0`).
#[wasm_bindgen_test]
async fn root_margin_expands_root_box() {
    let fixture = TestFixture::new();

    let options = UseIntersectionObserverOptions {
        root_margin: "200px".to_string(),
        ..Default::default()
    };
    let UseIntersectionObserverReturn { is_active, .. } =
        fixture.intersection_observer_with_options(options);

    // The element is off-screen relative to the viewport, but inside the
    // root-margin-expanded box, so it is reported as fully intersecting.
    fixture.settle().await;
    assert!(is_active.get_untracked());
    assert_eq!(fixture.seen(), vec![true]);
    assert_eq!(fixture.ratios(), vec![1.0]);

    // Move the element beyond the expanded root box: `x ∈ [-300, -280]`, which
    // lies outside `[-200, viewport_width + 200]`.
    fixture
        .el
        .set_attribute(
            "style",
            "position: fixed; left: -300px; top: 0; width: 20px; height: 20px;",
        )
        .unwrap();
    fixture.settle().await;
    assert_eq!(fixture.seen(), vec![true, false]);
    assert_eq!(fixture.ratios().last(), Some(&0.0));
}
