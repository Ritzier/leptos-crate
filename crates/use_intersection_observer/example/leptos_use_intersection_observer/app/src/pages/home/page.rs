use leptos::html::Div;
use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};
use use_intersection_observer::*;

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
        } = use_intersection_observer(
            div,
            move |e, _| {
                cfg_select! {
                    feature = "hydrate" => {
                        let next_visible = e.iter().any(|e| e.is_intersecting());
                        if visible.get_untracked() != next_visible {
                            visible.set(next_visible);
                        }
                    }

                    _ => {
                        drop(e);
                    }
                }
            },
            true,
        );

        view! {
            <div class="sticky top-4 z-50">
                "Visible: "
                <span
                    class="bold"
                    class=("text-blue-500", move || visible.get())
                    class=("text-red-500", move || !visible.get())
                >
                    {move || { visible.get() }}
                </span>
                <span
                    class="bold"
                    class=("text-green-500", move || is_active.get())
                    class=("text-gray-500", move || !is_active.get())
                >
                    {move || if is_active.get() { "Active" } else { "Deactive" }}
                </span>
                <button on:click=move |_| {
                    pause();
                }>"Pause"</button>
                <button on:click=move |_| {
                    resume();
                }>"Rusume"</button>
            </div>

            <div class="flex justify-center items-center h-[120dvh]">"Scroll down"</div>

            <div
                class="flex justify-center items-center border-2 border-dashed h-[40dvh]"
                node_ref=div
            >
                "Here am I"
            </div>

            <div class="flex justify-center items-center h-[120dvh]">"End"</div>
        }
        .into_any()
    }
}
