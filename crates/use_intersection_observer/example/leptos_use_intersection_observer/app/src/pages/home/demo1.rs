use leptos::html::Div;
use leptos::prelude::*;
use use_intersection_observer::*;

#[component]
pub fn Demo1() -> impl IntoView {
    let target = NodeRef::<Div>::new();
    let (visible, set_visible) = signal(false);

    let UseIntersectionObserverReturn {
        pause,
        resume,
        is_active,
    } = use_intersection_observer(target, move |e, _| {
        let next_visible = e.iter().any(|e| e.is_intersecting());
        if visible.get_untracked() != next_visible {
            set_visible.set(next_visible);
        }
    });

    view! {
        <div class="p-6 mx-auto space-y-6 max-w-2xl">

            <h1 class="text-2xl font-semibold text-gray-50 tracing-tight">"Demo 1"</h1>

            <!-- "Status badges row" -->
            <div class="flex flex-wrap gap-3 items-center">

                <span class="inline-flex gap-2 items-center py-1.5 px-3 text-sm font-medium bg-gray-800 rounded-full ring-1 ring-inset ring-gray-700">

                    <!-- "Visible" -->
                    <span
                        class="w-2 h-2 bg-gray-600 rounded-full transition-colors data-[on=true]:bg-green-400 data-[on=true]:shadow-[0_0_8px] data-[on=true]:shadow-green-400/60"
                        data-on=move || visible.get().to_string()
                    />

                    <span class="text-gray-300">"Visible:"</span>

                    <span
                        class="font-mono text-xs"
                        class=("text-green-400", move || visible.get())
                        class=("tet-gray-500", move || !visible.get())
                    >
                        {move || visible.get()}
                    </span>

                </span>

                <!-- "Intersection" -->
                <span class="inline-flex gap-2 items-center py-1.5 px-3 text-sm font-medium bg-gray-800 rounded-full ring-1 ring-inset ring-gray-700">
                    <span
                        class="w-2 h-2 bg-gray-600 rounded-full transition-colors data-[active=true]:bg-green-400 data-[active=true]:shadow-[0_0_8px] data-[active=true]:shadow-green-400/60"
                        data-active=move || is_active.get().to_string()
                    />
                    <span class="text-gray-300">"Observer active:"</span>
                    <span
                        class="font-mono text-xs"
                        class=("text-green-400", move || is_active.get())
                        class=("tet-gray-500", move || !is_active.get())
                    >
                        {move || is_active.get().to_string()}
                    </span>
                </span>

            </div>

            <!-- "Controls" -->
            <div class="flex gap-2 items-center">
                <button
                    type="button"
                    on:click=move |_| pause()
                    disabled=move || !is_active.get()
                    class="inline-flex items-center py-1.5 px-3 text-sm font-medium text-gray-200 bg-gray-800 rounded-md ring-1 ring-inset ring-gray-700 shadow-sm transition hover:bg-gray-700 disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:bg-gray-800"
                >
                    "Pause"
                </button>
                <button
                    type="button"
                    on:click=move |_| resume()
                    disabled=move || is_active.get()
                    class="inline-flex items-center py-1.5 px-3 text-sm font-medium text-gray-200 bg-gray-800 rounded-md ring-1 ring-inset ring-gray-700 shadow-sm transition hover:bg-gray-700 disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:bg-gray-800"
                >
                    "Resume"
                </button>
            </div>

            <!-- "Scroll container" -->
            <div class="flex overflow-y-scroll flex-col gap-4 p-4 bg-gray-900 rounded-lg border-2 border-gray-700 border-dashed h-[40dvh]">
                <div class="flex justify-center items-center text-sm font-medium text-gray-600 rounded-md border-2 border-gray-700 border-dashed h-[120%] shrink-0">
                    "Scroll down ↓"
                </div>

                <div
                    node_ref=target
                    class="flex justify-center items-center text-sm font-medium text-gray-400 bg-gray-800 rounded-md border-2 border-gray-700 border-dashed transition-colors duration-300 h-[120%] shrink-0 data-[visible=true]:border-green-500 data-[visible=true]:bg-green-500/10 data-[visible=true]:text-green-300 data-[visible=true]:shadow-[0_0_24px_-4px] data-[visible=true]:shadow-green-500/40"
                    data-visible=move || visible.get().to_string()
                >
                    <span>"Here am I"</span>
                </div>

                <div class="flex justify-center items-center text-sm font-medium text-gray-600 rounded-md border-2 border-gray-700 border-dashed h-[120%] shrink-0">
                    "End"
                </div>
            </div>
        </div>
    }
}
