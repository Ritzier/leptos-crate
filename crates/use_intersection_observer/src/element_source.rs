use leptos::html::ElementType;
use leptos::prelude::*;
use web_sys::Element;
use web_sys::wasm_bindgen::JsCast;

pub trait ElementSource {
    fn get_element(&self) -> Option<Element>;
}

impl<Els> ElementSource for NodeRef<Els>
where
    Els: ElementType,
    Els::Output: JsCast + Clone,
{
    fn get_element(&self) -> Option<Element> {
        self.get().and_then(|el| el.dyn_into::<Element>().ok())
    }
}

impl ElementSource for Element {
    fn get_element(&self) -> Option<Element> {
        Some(self.clone())
    }
}
