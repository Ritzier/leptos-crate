use leptos::html::Div;
use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};
use use_intersection_observer::*;

use super::demo1::Demo1;

pub struct HomePage;

#[lazy_route]
impl LazyRoute for HomePage {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! {
            <div class="min-h-dvh">
                <Demo1 />
            </div>
        }
        .into_any()
    }
}
