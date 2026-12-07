use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn Home() -> Element {
    rsx! {
        section { class: "flex-1 w-full max-w-3xl mx-auto px-4 py-12 flex flex-col items-center justify-center gap-10 text-center",

            div { class: "flex flex-col items-center gap-3 max-w-xl",
                span { class: "px-3 py-1 rounded-full bg-emerald-950/60 border border-emerald-800/50 text-xs font-medium text-emerald-300 tracking-wide",
                    "Daily Remembrance & Supplication"
                }
                h1 { class: "text-3xl sm:text-4xl font-bold text-white tracking-tight",
                    "Dua & Dhikr"
                }
                p { class: "text-sm sm:text-base text-neutral-400 leading-relaxed",
                    "A simple, distraction-free companion for your daily Islamic supplications and remembrance."
                }
            }

            div { class: "w-full grid grid-cols-1 sm:grid-cols-2 gap-4 sm:gap-6 text-left",

                // 1. Card: Dua Page
                Link {
                    to: Route::Dua {},
                    class: "group rounded-2xl bg-neutral-900/80 hover:bg-neutral-900 border border-neutral-800 hover:border-emerald-700/60 p-6 flex flex-col justify-between gap-6 shadow-lg transition-all duration-200",

                    div { class: "flex flex-col gap-3",
                        div { class: "w-11 h-11 rounded-xl bg-emerald-950/70 border border-emerald-800/50 flex items-center justify-center text-emerald-400 font-serif text-xl",
                            "دعاء"
                        }
                        h2 { class: "text-xl font-bold text-white group-hover:text-emerald-300 transition",
                            "Dua"
                        }
                        p { class: "text-xs sm:text-sm text-neutral-400 leading-relaxed",
                            "Explore a curated collection of authentic Islamic supplications with Arabic text, transliteration, translation, and benefits."
                        }
                    }

                    div { class: "flex items-center justify-between pt-2 border-t border-neutral-800/80 text-xs font-semibold text-emerald-400",
                        span { "Browse Duas" }
                        span { class: "group-hover:translate-x-1 transition-transform",
                            "→"
                        }
                    }
                }

                Link {
                    to: Route::Dhikr {},
                    class: "group rounded-2xl bg-neutral-900/80 hover:bg-neutral-900 border border-neutral-800 hover:border-emerald-700/60 p-6 flex flex-col justify-between gap-6 shadow-lg transition-all duration-200",

                    div { class: "flex flex-col gap-3",
                        div { class: "w-11 h-11 rounded-xl bg-emerald-950/70 border border-emerald-800/50 flex items-center justify-center text-emerald-400 font-serif text-xl",
                            "ذكر"
                        }
                        h2 { class: "text-xl font-bold text-white group-hover:text-emerald-300 transition",
                            "Dhikr"
                        }
                        p { class: "text-xs sm:text-sm text-neutral-400 leading-relaxed",
                            "An interactive digital counter to help keep track of your morning, evening, post-prayer, or custom Islamic remembrance."
                        }
                    }

                    div { class: "flex items-center justify-between pt-2 border-t border-neutral-800/80 text-xs font-semibold text-emerald-400",
                        span { "Start Counting" }
                        span { class: "group-hover:translate-x-1 transition-transform",
                            "→"
                        }
                    }
                }
            }
        }
    }
}