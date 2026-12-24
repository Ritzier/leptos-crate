use leptos::prelude::*;

use crate::element_source::ElementSource;
use crate::options::UseIntersectionObserverOptions;
use crate::return_type::UseIntersectionObserverReturn;

pub fn use_intersection_observer<Els, F>(
    target: Vec<Els>,
    callback: F,
) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone>
where
    Els: ElementSource + 'static + Clone,
    F: FnMut(Vec<web_sys::IntersectionObserverEntry>, web_sys::IntersectionObserver) + 'static,
{
    use_intersection_observer_with_options(
        target,
        callback,
        UseIntersectionObserverOptions::default(),
    )
}

pub fn use_intersection_observer_with_options<Els, F>(
    #[cfg_attr(feature = "ssr", allow(unused_variables))] target: Vec<Els>,
    #[cfg_attr(feature = "ssr", allow(unused_variables))] callback: F,
    options: UseIntersectionObserverOptions<Els>,
) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone>
where
    Els: ElementSource + 'static + Clone,
    F: FnMut(Vec<web_sys::IntersectionObserverEntry>, web_sys::IntersectionObserver) + 'static,
{
    #[cfg(feature = "ssr")]
    {
        use_intersection_observer_ssr(options)
    }

    #[cfg(not(feature = "ssr"))]
    {
        use_intersection_observer_csr(target, callback, options)
    }
}

#[cfg(feature = "ssr")]
fn use_intersection_observer_ssr<Els>(
    options: UseIntersectionObserverOptions<Els>,
) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone>
where
    Els: ElementSource + 'static + Clone,
{
    let (is_active, set_active) = signal(options.immediate);

    let pause = { move || set_active.set(false) };
    let resume = move || set_active.set(true);

    UseIntersectionObserverReturn {
        is_active: is_active.into(),
        pause,
        resume,
    }
}

#[cfg(not(feature = "ssr"))]
fn use_intersection_observer_csr<Els, F>(
    target: Vec<Els>,
    mut callback: F,
    options: UseIntersectionObserverOptions<Els>,
) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone>
where
    Els: ElementSource + 'static + Clone,
    F: FnMut(Vec<web_sys::IntersectionObserverEntry>, web_sys::IntersectionObserver) + 'static,
{
    use std::cell::RefCell;
    use std::rc::Rc;

    use leptos::wasm_bindgen::JsCast;
    use send_wrapper::SendWrapper;
    use web_sys::wasm_bindgen::prelude::{Closure, JsValue};
    use web_sys::{
        IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, js_sys,
    };

    type ObserverClosure = Closure<dyn FnMut(js_sys::Array, IntersectionObserver)>;

    struct State<Els> {
        observer: RefCell<Option<IntersectionObserver>>,
        elements: RefCell<Vec<web_sys::Element>>,
        closure: RefCell<Option<ObserverClosure>>,
        targets: RefCell<Vec<Els>>,
        root: RefCell<Option<web_sys::Element>>,
    }

    impl<Els> State<Els> {
        fn disconnect(&self) {
            if let Some(obs) = self.observer.borrow_mut().take() {
                obs.disconnect();
            }
        }
    }

    let UseIntersectionObserverOptions {
        immediate,
        root,
        root_margin,
        thresholds,
    } = options;

    let (is_active, set_active) = signal(immediate);

    let closure = Closure::new(
        move |entries: js_sys::Array, observer: IntersectionObserver| {
            callback(
                entries
                    .to_vec()
                    .into_iter()
                    .map(|v| v.unchecked_into::<IntersectionObserverEntry>())
                    .collect(),
                observer,
            )
        },
    );

    let state = Rc::new(State {
        observer: RefCell::new(None),
        elements: RefCell::new(Vec::new()),
        closure: RefCell::new(Some(closure)),
        targets: RefCell::new(target),
        root: RefCell::new(root.and_then(|r| r.get_element())),
    });

    on_cleanup({
        let state = SendWrapper::new(state.clone());
        move || {
            #[cfg(debug_assertions)]
            leptos::logging::debug_log!("UseIntersectionObserver is drop");
            state.disconnect();
            state.closure.borrow_mut().take();
        }
    });

    let thresholds_js: js_sys::Array = thresholds.iter().copied().map(JsValue::from).collect();

    Effect::new({
        let state = state.clone();
        move |_| {
            // Try to resolve every still-pending target into a DOM element.
            // Any that resolve are collected; targets are cleared once at
            // least one element is available (mirrors the single-element
            // behaviour of taking the target once it is mounted).
            let extracted: Vec<web_sys::Element> = state
                .targets
                .borrow()
                .iter()
                .filter_map(|t| t.get_element())
                .collect();
            if !extracted.is_empty() {
                *state.elements.borrow_mut() = extracted;
                state.targets.borrow_mut().clear();
            }

            state.disconnect();

            if !is_active.get() {
                return;
            }

            let elements = state.elements.borrow().clone();
            if elements.is_empty() {
                return;
            }

            let options = IntersectionObserverInit::new();
            options.set_root_margin(&root_margin);
            options.set_threshold(&thresholds_js);

            if let Some(root) = state.root.borrow().clone() {
                options.set_root(Some(&root));
            }

            let closure_ref = state.closure.borrow();

            let Some(closure) = closure_ref.as_ref() else {
                leptos::logging::error!("closure alive for component lifetime");
                return;
            };

            let obs = match IntersectionObserver::new_with_options(
                closure.as_ref().unchecked_ref(),
                &options,
            ) {
                Ok(obs) => obs,
                Err(e) => {
                    leptos::logging::error!("IntersectionObserver::new_with_options: {e:#?}",);
                    return;
                }
            };

            for el in &elements {
                obs.observe(el);
            }

            *state.observer.borrow_mut() = Some(obs);
        }
    });

    let pause = { move || set_active.set(false) };
    let resume = move || set_active.set(true);

    UseIntersectionObserverReturn {
        is_active: is_active.into(),
        pause,
        resume,
    }
}
