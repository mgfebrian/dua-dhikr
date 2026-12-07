use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, ArrowRight};
use strum::IntoEnumIterator;

use crate::{components::{button::{Button, ButtonVariant}, collapsible::{Collapsible, CollapsibleContent, CollapsibleList, CollapsibleTrigger}, select::{Select, SelectOption}}, models::data::{DuaVariant, Language, fetch_data}};

#[component]
pub fn DuaDropdown(selected_dua: Signal<Option<DuaVariant>>, language: Signal<Language>) -> Element {
    let presets = DuaVariant::iter().enumerate().map(|(i, variant)| {
        rsx! {
            SelectOption::<DuaVariant> {
                index: i,
                value: variant,
                text_value: "{variant.stringify()}",
                "{variant.stringify()}"
            }
        }
    });

    let languages = Language::iter().enumerate().map(|(i, lang)| {
        rsx! {
            SelectOption::<Language> { index: i, value: lang, text_value: "{lang.stringify()}", "{lang.stringify()}" }
        }
    });

    rsx! {
        div { class: "flex flex-row items-center justify-center",
            Select::<DuaVariant> {
                on_value_change: move |val: Option<DuaVariant>| selected_dua.set(val),
                width: "12rem",
                {presets}
            }
            Select::<Language> {
                on_value_change: move |val: Option<Language>| {
                    if let Some(selected_language) = val {
                        language.set(selected_language);
                    }
                },
                width: "12rem",
                default_value: language(),
                {languages}
            }
        }
    }
}

#[component]
pub fn DuaData(selected_dua: Signal<Option<DuaVariant>>, current_index: Signal<usize>, language: Signal<Language>) -> Element {
    let dua_data = use_memo(move || {
        let current_language = *language.read();

        match *selected_dua.read() {
            Some(variant) => {
                Some(fetch_data(variant, current_language))
            },
            None => {
                None
            }
        }
    });

    match *selected_dua.read() {
        None => {
            rsx! {
                p { class: "text-neutral-400", "Please select dua" }
            }
        },
        Some(_) => match &*dua_data.read() {
            Some(Ok(items)) => {
                let total_items = items.len();
                let idx = *current_index.read();

                let Some(current_item) = items.get(idx) else {
                    return rsx! {
                        p { "Dua data is empty" }
                    }
                };

                rsx! {
                    div { class: "flex flex-col items-center gap-6 text-center",
                        div { class: "w-full flex flex-col items-center justify-between gap-2",
                            div { class: "w-full rounded-2xl bg-neutral-900/80 border border-neutral-800 p-6 sm:p-8 flex flex-col gap-5 text-center shadow-lg",
                                div { class: "flex flex-row items-center justify-between gap-2",
                                    span { class: "px-3 py-1 rounded-full bg-neutral-900 border border-neutral-800 text-xs font-medium text-neutral-400",
                                        "{idx + 1} / {total_items}"
                                    }

                                    if let Some(notes) = &current_item.notes {
                                        if !notes.trim().is_empty() {
                                            div { class: "rounded-xl bg-amber-950/30 border border-amber-800/40 p-3.5 flex flex-col gap-1",
                                                h4 { class: "text-xs font-semibold uppercase tracking-wider text-amber-400",
                                                    "{notes}"
                                                }
                                            }
                                        }
                                    }
                                }

                                h2 { class: "text-lg sm:text-xl font-bold text-white tracking-tight",
                                    "{current_item.title}"
                                }

                                p {
                                    dir: "rtl",
                                    lang: "ar",
                                    class: "text-2xl sm:text-3xl md:text-4xl leading-normal sm:leading-[1.8] font-serif text-neutral-100 text-right sm:text-center py-2",
                                    "{current_item.arabic}"
                                }

                                p { class: "text-sm sm:text-base italic text-emerald-400/90 leading-relaxed",
                                    "{current_item.latin}"
                                }

                                div { class: "w-full border-t border-neutral-800/80 pt-3 text-left",
                                    Collapsible {
                                        class: "w-full max-w-none",
                                        style: "width: 100%; max-width: 100%;",
                                        CollapsibleTrigger {
                                            class: "w-full flex items-center justify-between py-2 px-3 rounded-lg bg-neutral-800/80 hover:bg-neutral-800 text-sm sm:text-sm font-semibold text-neutral-100 transition cursor-pointer",
                                            style: "width: 100%; max-width: 100%;",
                                            span { "Detail" }
                                        }
                                        CollapsibleList {
                                            class: "w-full max-w-none",
                                            style: "width: 100%; max-width: 100%;",
                                            CollapsibleContent { class: "w-full max-w-none",
                                                div { class: "w-full mt-3 rounded-xl bg-neutral-950/60 border border-neutral-800/80 p-4 flex flex-col gap-4",
                                                    div { class: "flex flex-col gap-1",
                                                        span { class: "text-[11px] font-semibold uppercase tracking-wider text-emerald-400",
                                                            "Translation"
                                                        }
                                                        p { class: "text-xs sm:text-sm text-neutral-200 leading-relaxed",
                                                            "{current_item.translation}"
                                                        }
                                                    }

                                                    if let Some(benefits) = &current_item.benefits {
                                                        if !benefits.trim().is_empty() {
                                                            div { class: "border-t border-neutral-800/80 pt-3 flex flex-col gap-1",
                                                                span { class: "text-[11px] font-semibold uppercase tracking-wider text-emerald-400",
                                                                    "Benefits / Fawaid"
                                                                }
                                                                p { class: "text-xs sm:text-sm text-neutral-300 leading-relaxed",
                                                                    "{benefits}"
                                                                }
                                                            }
                                                        }
                                                    }

                                                    if let Some(source) = &current_item.source {
                                                        if !source.trim().is_empty() {
                                                            div { class: "border-t border-neutral-800/80 pt-3 flex flex-col gap-1",
                                                                span { class: "text-[11px] font-semibold uppercase tracking-wider text-neutral-500",
                                                                    "Source"
                                                                }
                                                                p { class: "text-xs text-neutral-400 italic leading-relaxed",
                                                                    "{source}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "flex flex-row items-center justify-center gap-4",
                            div { class: "order-2",
                                Button {
                                    disabled: idx == 0,
                                    onclick: move |_| {
                                        if idx > 0 {
                                            current_index.set(idx - 1);
                                        }
                                    },
                                    variant: ButtonVariant::Secondary,
                                    style: "width: 3.5rem; height: 3.5rem; border-radius: 9999px; padding: 0; font-size: 1.75rem; display: flex; align-items: center; justify-content: center;",
                                    ArrowLeft {
                                        size: 40,
                                        stroke: "white",
                                        style: "width: 1.75rem; height: 1.75rem;",
                                    }
                                }
                            }

                            div { class: "order-4",
                                Button {
                                    disabled: idx + 1 >= total_items,
                                    onclick: move |_| {
                                        if idx + 1 < total_items {
                                            current_index.set(idx + 1);
                                        }
                                    },
                                    variant: ButtonVariant::Secondary,
                                    style: "width: 3.5rem; height: 3.5rem; border-radius: 9999px; padding: 0; font-size: 1.75rem; display: flex; align-items: center; justify-content: center;",
                                    ArrowRight {
                                        size: 40,
                                        stroke: "white",
                                        style: "width: 1.75rem; height: 1.75rem;",
                                    }
                                }
                            }
                        }
                    
                    }
                }
            },
            Some(Err(err)) => rsx! {
                p { class: "text-red-400", "{err}" }
            },
            None => rsx! {}
        }
    }
}

#[component]
pub fn Dua() -> Element {
    let mut current_index = use_signal(|| 0usize);
    let selected_dua = use_signal(|| None::<DuaVariant>);
    let language = use_context::<Signal<Language>>();

    use_effect(move || {
        let _ = selected_dua.read();
        current_index.set(0);
    });

    rsx! {
        div { class: "w-full max-w-2xl mx-auto px-4 py-8 flex flex-col items-center justify-center text-center gap-6",
            h1 { class: "text-xl", "Dua Page" }

            DuaDropdown { selected_dua, language }

            DuaData { selected_dua, current_index, language }
        }
    }
}