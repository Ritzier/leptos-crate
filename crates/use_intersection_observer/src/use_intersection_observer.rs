use leptos::prelude::*;

use crate::element_source::ElementSource;
use crate::options::UseIntersectionObserverOptions;
use crate::return_type::UseIntersectionObserverReturn;

pub fn use_intersection_observer<Els, F>(
    target: Els,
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
    #[cfg_attr(feature = "ssr", allow(unused_variables))] target: Els,
    #[cfg_attr(feature = "ssr", allow(unused_variables, unused_mut))] mut callback: F,
    options: UseIntersectionObserverOptions<Els>,
) -> UseIntersectionObserverReturn<impl Fn() + Clone, impl Fn() + Clone>
where
    Els: ElementSource + 'static + Clone,
    F: FnMut(Vec<web_sys::IntersectionObserverEntry>, web_sys::IntersectionObserver) + 'static,
{
    let (is_active, set_active) = signal(options.immediate);

    cfg_select! {
        feature = "ssr" => {
            let _ = set_active;
            let _ = options;

            let pause = { move || set_active.set(false) };
            let resume = move || set_active.set(true);

            UseIntersectionObserverReturn {
                is_active: is_active.into(),
                pause,
                resume,
            }
        }

        _ => {
            use std::cell::{Cell, RefCell};
            use std::rc::Rc;

            use leptos::wasm_bindgen::JsCast;
            use send_wrapper::SendWrapper;
            use web_sys::wasm_bindgen::prelude::{Closure, JsValue};
            use web_sys::{
                IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, js_sys,
            };

            type ObserverClosure = Closure<dyn FnMut(js_sys::Array, IntersectionObserver)>;

            let UseIntersectionObserverOptions {
                immediate: _,
                root,
                root_margin,
                thresholds,
            } = options;

            let observer_slot: Rc<RefCell<Option<IntersectionObserver>>> = Rc::new(RefCell::new(None));
            let element_slot: Rc<RefCell<Option<web_sys::Element>>> = Rc::new(RefCell::new(None));
            let closure_slot: Rc<RefCell<Option<ObserverClosure>>> =
                Rc::new(RefCell::new(Some(Closure::new(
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
                ))));

            // Free the JS closure when the component is umounts
            on_cleanup({
                // Closure required `Send + Sync` wrap with `SendWrapper`
                let closure_slot = SendWrapper::new(closure_slot.clone());

                move || {
                    closure_slot.borrow_mut().take();
                }
            });

            let disconnect = {
                let observer_slot = observer_slot.clone();
                move || {
                    if let Some(observer) = observer_slot.borrow_mut().take() {
                        observer.disconnect();
                    }
                }
            };

            let target_cell: Cell<Option<Els>> = Cell::new(Some(target));

            let mut root = Cell::new(root.and_then(|root| root.get_element()));
            let thresholds_js: js_sys::Array = thresholds
                .iter()
                .copied()
                .map(JsValue::from)
                .collect();

            Effect::new({
                let disconnect = disconnect.clone();
                let observer_slot = observer_slot.clone();
                let closure_slot = closure_slot.clone();
                let element_slot = element_slot.clone();
                move |_| {
                    // Extract the target element once (NodeRefs populate before Effect runs).
                    if let Some(t) = target_cell.replace(None) {
                        let element = t.get_element().unwrap();
                        *element_slot.borrow_mut() = Some(element);
                    }

                    disconnect();

                    if !is_active.get() {
                        return;
                    }

                    let Some(el) = element_slot.borrow().clone() else {
                        return;
                    };

                    let options = IntersectionObserverInit::new();

                    options.set_root_margin(&root_margin);

                    options.set_threshold(&thresholds_js);

                    if let Some(root) = root.get_mut() {
                        let root = root.clone();
                        options.set_root(Some(&root));
                    }

                    let closure_ref = closure_slot.borrow();
                    let closure = closure_ref
                        .as_ref()
                        .expect("closure alive for component lifetime");
                    let obs =
                        IntersectionObserver::new_with_options(closure.as_ref().unchecked_ref(), &options)
                            .expect("IntersectionObserver::new_with_options");
                    obs.observe(&el);
                    *observer_slot.borrow_mut() = Some(obs);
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
    }
}
