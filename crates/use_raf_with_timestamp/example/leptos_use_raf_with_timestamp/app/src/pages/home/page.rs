use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};

use use_raf_with_timestamp::*;

pub struct HomePage;

#[lazy_route]
impl LazyRoute for HomePage {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        let (count, set_count) = signal(0);
        let (timestamp, set_timestamp) = signal(0.0);

        let Pausable {
            is_active,
            pause,
            resume,
        } = use_raf_with_timestamp(
            move |UseRafFnCallbackArgs { timestamp }| {
                set_count.update(|n| *n += 1);
                set_timestamp.set(timestamp);
            },
            true,
        );

        view! {
            <div class="flex justify-center items-center min-h-dvh">

                <div class="p-8 w-full max-w-md rounded-2xl border border-slate-200">

                    <!-- "Header" -->
                    <div class="flex justify-between items-center mb-8">
                        <div>
                            <h2 class="text-xl font-bold tracking-tight text-slate-300">
                                "Counter Dashboard"
                            </h2>
                        </div>

                        <!-- "Status indicator" -->
                        <span class="inline-flex gap-2 items-center py-1.5 px-3 text-sm font-medium rounded-full">
                            <span
                                class="w-2 h-2 rounded-full"
                                class=("bg-emerald-500", move || is_active.get())
                                class=("bg-gray-300", move || !is_active.get())
                            ></span>
                            {move || if is_active.get() { "Active" } else { "Paused" }}
                        </span>
                    </div>

                    <!-- "Counter display" -->
                    <div class="py-8 px-6 mb-8 text-center rounded-xl">
                        <p class="mb-2 text-sm font-medium tracking-widest uppercase">
                            "Current Count"
                        </p>

                        <span class="text-6xl font-extrabold tabular-nums tracking-tight">
                            {move || count.get()}
                        </span>

                        <p class="mt-4 font-mono text-xs tabular-nums text-slate-400">
                            "timestamp: " {move || format!("{:.3}s", timestamp.get() / 1000.0)}
                        </p>
                    </div>

                    <!-- "Action buttons" -->
                    <div class="flex gap-3">

                        <button
                            on:click=move |_| {
                                pause();
                            }
                            class="flex-1 py-3 px-5 font-semibold rounded-xl transition-all duration-200 focus:ring-2 focus:ring-offset-2 focus:outline-none active:scale-95 bg-slate-100 text-slate-700 hover:bg-slate-200 focus:ring-slate-400"
                        >
                            "Pause"
                        </button>

                        <button
                            on:click=move |_| {
                                resume();
                            }
                            class="flex-1 py-3 px-5 font-semibold text-white bg-indigo-600 rounded-xl transition-all duration-200 hover:bg-indigo-700 focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2 focus:outline-none active:scale-95"
                        >
                            "Resume"
                        </button>

                    </div>

                </div>

            </div>

        }
        .into_any()
    }
}
