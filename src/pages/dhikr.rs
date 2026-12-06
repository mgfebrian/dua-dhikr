use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowLeft;
use dioxus_icons::lucide::ArrowRight;
use dioxus_icons::lucide::Plus;
use dioxus_icons::lucide::Save;
use dioxus_icons::lucide::X;
use strum::EnumCount;
use strum::IntoEnumIterator;

use crate::components::button::Button;
use crate::components::button::ButtonVariant;
use crate::components::select::Select;
use crate::components::select::SelectOption;
use crate::models::data::DhikrSelection;
use crate::models::data::DhikrVariant;
use crate::models::data::Language;
use crate::models::data::fetch_data;

#[component]
fn DhikrCounter(count: Signal<i32>, current_index: Signal<usize>, total_items: Option<usize>, variant: Option<DhikrSelection>) -> Element {
    let idx = *current_index.read();
    let total_items = total_items.unwrap_or(0);

    rsx! {
        div { class: "flex flex-row items-center justify-center gap-4",
            div { class: "order-3",
                Button {
                    onclick: move |_| count += 1,
                    variant: ButtonVariant::Primary,
                    style: "width: 5rem; height: 5rem; border-radius: 9999px; padding: 0; font-size: 3rem; display: flex; align-items: center; justify-content: center;",
                    Plus {
                        size: 32,
                        stroke: "black",
                        style: "width: 2rem; height: 2rem;",
                    }
                }
            }

            div { class: "order-first",
                Button {
                    onclick: move |_| count.set(0),
                    variant: ButtonVariant::Destructive,
                    style: "width: 3.5rem; height: 3.5rem; border-radius: 9999px; padding: 0; font-size: 1.75rem; display: flex; align-items: center; justify-content: center;",
                    X {
                        size: 40,
                        stroke: "white",
                        style: "width: 1.75rem; height: 1.75rem;",
                    }
                }
            }

            div { class: "order-last",
                Button {
                    variant: ButtonVariant::Secondary,
                    disabled: if variant.is_none() { true } else { false },
                    style: "width: 3.5rem; height: 3.5rem; border-radius: 9999px; padding: 0; font-size: 1.75rem; display: flex; align-items: center; justify-content: center;",
                    Save {
                        size: 40,
                        stroke: "white",
                        style: "width: 1.75rem; height: 1.75rem;",
                    }
                }
            }

            if variant.is_some_and(|dhikr| dhikr != DhikrSelection::Custom) {
                div { class: "order-2",
                    Button {
                        disabled: idx == 0,
                        onclick: move |_| {
                            if idx > 0 {
                                current_index.set(idx - 1);
                                count.set(0);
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
                                count.set(0);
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
}

#[component]
fn DhikrDropdown(selected_dhikr: Signal<Option<DhikrSelection>>, current_index: Signal<usize>) -> Element {
    let presets = DhikrVariant::iter().enumerate().map(|(i, variant)| {
        rsx! {
            SelectOption::<DhikrSelection> {
                index: i,
                value: DhikrSelection::Preset(variant),
                text_value: "{variant.stringify()}",
                "{variant.stringify()}"
            }
        }
    });

    rsx! {
        Select::<DhikrSelection> {
            on_value_change: move |val: Option<DhikrSelection>| selected_dhikr.set(val),
            width: "12rem",
            {presets}
            SelectOption::<DhikrSelection> {
                index: DhikrVariant::COUNT,
                value: DhikrSelection::Custom,
                text_value: "Custom",
                "Custom"
            }
        }
    }
}

#[component]
fn DhikrData(count: Signal<i32>, selected_dhikr: Signal<Option<DhikrSelection>>, current_index: Signal<usize>) -> Element {
    let dhikr_data = use_memo(move || {
        match *selected_dhikr.read() {
            Some(DhikrSelection::Preset(variant)) => {
                Some(fetch_data(variant, Language::English))
            },
            Some(DhikrSelection::Custom) | None => {
                None
            }
        }
    });

    match *selected_dhikr.read() {
        None => rsx! {
            p { class: "text-neutral-400", "Please select dhikr" }
            DhikrCounter { count, current_index }
        },
        Some(DhikrSelection::Custom) => rsx! {
            p { class: "text-neutral-600", "Custom Mode" }
            DhikrCounter {
                count,
                current_index,
                variant: DhikrSelection::Custom,
            }
        },
        Some(DhikrSelection::Preset(_)) => match &*dhikr_data.read() {
            Some(Ok(items)) => {
                let total_items = items.len();
                let idx = *current_index.read();

                let Some(current_item) = items.get(idx) else {
                    return rsx! {
                        p { "Dzikir data is empty" }
                    }
                };

                rsx! {
                    div { class: "flex flex-col items-center gap-6 text-center",
                        span { class: "text-sm text-neutral-400", "{idx + 1} / {total_items}" }

                        h2 { class: "text-xl font-bold", "{current_item.title}" }

                        DhikrCounter {
                            count,
                            current_index,
                            total_items,
                            variant: *selected_dhikr.read(),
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
pub fn Dhikr() -> Element {
    let mut count = use_signal(|| 0);
    let mut current_index = use_signal(|| 0usize);
    let selected_dhikr = use_signal(|| None::<DhikrSelection>);

    use_effect(move || {
        let _ = selected_dhikr.read();
        current_index.set(0);
        count.set(0)
    });

    rsx! {
        div { class: "w-full max-w-4xl mx-auto px-4 py-8 flex flex-col items-center justify-center text-center gap-5",
            h1 { class: "text-xl", "Select Dhikr" }
            h1 { class: "text-xl", "{count.read()}" }

            DhikrDropdown { selected_dhikr, current_index }

            DhikrData { count, selected_dhikr, current_index }
        }
    }
}