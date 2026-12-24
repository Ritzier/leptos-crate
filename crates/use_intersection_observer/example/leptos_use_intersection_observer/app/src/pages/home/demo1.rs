use leptos::html::Div;
use leptos::prelude::*;
use use_intersection_observer::*;

#[component]
pub fn Demo1() -> impl IntoView {
    let target = NodeRef::<Div>::new();
    let node = NodeRef::<Div>::new();
    let (visible, set_visible) = signal(false);

    // Raw text inputs (source of truth of the UI)
    let (root_margin, set_root_margin) = signal("0px".to_string());
    let (thresholds_text, set_thresholds_text) = signal("0.0".to_string());

    let (use_element_root, set_use_element_root) = signal(true);

    // Parsed/sorted thresholds derived from the text input
    let thresholds = Memo::new(move |_| {
        let mut v: Vec<f64> = thresholds_text
            .get()
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|s| s.trim().parse::<f64>().ok())
            .filter(|v| (0.0..=1.0).contains(v)) // IO thresholds must be in [0, 1]
            .collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if v.is_empty() { vec![0.0] } else { v }
    });

    let pause_cb: RwSignal<Option<Callback<()>>> = RwSignal::new(None);
    let resume_cb: RwSignal<Option<Callback<()>>> = RwSignal::new(None);
    let is_active_sig: RwSignal<bool> = RwSignal::new(false);

    Effect::new(move |_| {
        let current_margin = root_margin.get();
        let current_thresholds = thresholds.get();

        let root = match use_element_root.get() {
            true => Some(node),
            false => None,
        };

        let options = UseIntersectionObserverOptions {
            immediate: true,
            root,
            root_margin: current_margin,
            thresholds: current_thresholds,
        };

        let UseIntersectionObserverReturn {
            pause,
            resume,
            is_active,
        } = use_intersection_observer_with_options(
            vec![target],
            move |e, _| {
                for entry in &e {
                    leptos::logging::log!("Ratio: {}", entry.intersection_ratio());
                }

                let next_visible = e.iter().any(|e| e.is_intersecting());
                if visible.get_untracked() != next_visible {
                    set_visible.set(next_visible);
                }
            },
            options,
        );

        pause_cb.set(Some(Callback::new(move |_| pause())));
        resume_cb.set(Some(Callback::new(move |_| resume())));

        Effect::new(move |_| {
            is_active_sig.set(is_active.get());
        });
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
                        data-active=move || is_active_sig.get().to_string()
                    />
                    <span class="text-gray-300">"Observer active:"</span>
                    <span
                        class="font-mono text-xs"
                        class=("text-green-400", move || is_active_sig.get())
                        class=("tet-gray-500", move || !is_active_sig.get())
                    >
                        {move || is_active_sig.get().to_string()}
                    </span>
                </span>

            </div>

            <!-- "Config inputs" -->
            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <label class="flex flex-col gap-1 text-sm">
                    <span class="text-gray-400">"root_margin"</span>
                    <input
                        type="text"
                        prop:value=move || root_margin.get()
                        on:input=move |ev| set_root_margin.set(event_target_value(&ev))
                        placeholder="0px"
                        class="py-1.5 px-3 font-mono text-sm text-gray-200 bg-gray-800 rounded-md ring-1 ring-inset ring-gray-700 focus:ring-2 focus:ring-green-500 focus:outline-none"
                    />
                </label>

                <label class="flex flex-col gap-1 text-sm">
                    <span class="text-gray-400">"thresholds"</span>
                    <input
                        type="text"
                        prop:value=move || thresholds_text.get()
                        on:input=move |ev| set_thresholds_text.set(event_target_value(&ev))
                        placeholder="0.0, 0.5, 1.0"
                        class="py-1.5 px-3 font-mono text-sm text-gray-200 bg-gray-800 rounded-md ring-1 ring-inset ring-gray-700 focus:ring-2 focus:ring-green-500 focus:outline-none"
                    />
                </label>

                <!-- "Root toggle" -->
                <label class="flex gap-2 items-center text-sm cursor-pointer select-none">
                    <input
                        type="checkbox"
                        prop:checked=move || use_element_root.get()
                        on:change=move |ev| set_use_element_root.set(event_target_checked(&ev))
                        class="w-4 h-4 text-green-500 bg-gray-800 rounded border-gray-600 focus:ring-green-500 focus:ring-offset-0"
                    />
                    <span class="text-gray-300">
                        "Use scroll container as root"
                        <span class="ml-1 font-mono text-xs text-gray-500">
                            {move || { if use_element_root.get() { "Some(node)" } else { "None" } }}
                        </span>
                    </span>
                </label>
            </div>

            <!-- "Controls" -->
            <div class="flex gap-2 items-center">
                <button
                    type="button"
                    on:click=move |_| {
                        if let Some(cb) = pause_cb.get() {
                            cb.run(());
                        }
                    }
                    disabled=move || !is_active_sig.get()
                    class="inline-flex items-center py-1.5 px-3 text-sm font-medium text-gray-200 bg-gray-800 rounded-md ring-1 ring-inset ring-gray-700 shadow-sm transition hover:bg-gray-700 disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:bg-gray-800"
                >
                    "Pause"
                </button>
                <button
                    type="button"
                    on:click=move |_| {
                        if let Some(cb) = resume_cb.get() {
                            cb.run(());
                        }
                    }
                    disabled=move || is_active_sig.get()
                    class="inline-flex items-center py-1.5 px-3 text-sm font-medium text-gray-200 bg-gray-800 rounded-md ring-1 ring-inset ring-gray-700 shadow-sm transition hover:bg-gray-700 disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:bg-gray-800"
                >
                    "Resume"
                </button>
            </div>

            <!-- "Scroll container" -->
            <div
                node_ref=node
                class="flex overflow-y-scroll flex-col gap-4 p-4 bg-gray-900 rounded-lg border-2 border-gray-700 border-dashed h-[40dvh]"
            >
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
