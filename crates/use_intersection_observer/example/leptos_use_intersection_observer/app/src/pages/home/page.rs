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
        let div = NodeRef::<Div>::new();
        let visible = RwSignal::new(false);

        let UseIntersectionObserverReturn {
            pause,
            resume,
            is_active,
        } = use_intersection_observer_with_options(
            div,
            move |e, _| {
                let next_visible = e.iter().any(|e| e.is_intersecting());
                if visible.get_untracked() != next_visible {
                    visible.set(next_visible);
                }
            },
            UseIntersectionObserverOptions {
                immediate: true,
                root: None,
                root_margin: "60px".to_string(),
                ..Default::default()
            },
        );

        view! {
            <div class="min-h-dvh">
                <Demo1 />
            </div>

        }
        .into_any()
    }
}
