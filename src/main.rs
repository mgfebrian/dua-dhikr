use dioxus::prelude::*;

use crate::models::data::Language;
use crate::pages::dhikr::Dhikr;
use crate::pages::dua::Dua;
use crate::pages::home::Home;

use crate::components::navbar::Navbar;

mod components;
mod models;
mod pages;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]
        #[route("/")]
        Home {},
        #[route("/dhikr")]
        Dhikr {},
        #[route("/dua")]
        Dua {},
}

const FAVICON: Asset = asset!("/assets/icons/favicon.png");
const APPLE_ICON: Asset = asset!("/assets/icons/favicon.png");
const MANIFEST: Asset = asset!("/assets/icons/site.webmanifest");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const DX_COMPONENTS_THEME: Asset = asset!("/assets/dx-components-theme.css");

fn main() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, WindowBuilder, tao::window::Icon};

        let icon_bytes = include_bytes!("../assets/icons/favicon.png");
        let img = image::load_from_memory(icon_bytes)
            .expect("Failed load icon")
            .into_rgba8();
        let (width, height) = img.dimensions();
        let window_icon = Icon::from_rgba(img.into_raw(), width, height)
            .expect("Failed create window icon");

        dioxus::LaunchBuilder::desktop()
            .with_cfg(
                Config::new().with_window(
                    WindowBuilder::new()
                        .with_title("Islami Dua & Dzikr")
                        .with_window_icon(Some(window_icon)),
                ),
            )
            .launch(App);

    }

    #[cfg(not(feature = "desktop"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(Language::English));
    use_effect(move || {
        document::eval(r#"document.documentElement.setAttribute("data-theme", "dark");"#);
    });

    rsx! {
        document::Link { rel: "manifest", href: MANIFEST }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "apple-touch-icon", href: APPLE_ICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: DX_COMPONENTS_THEME }
        Router::<Route> {}
    }
}