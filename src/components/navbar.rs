use dioxus::prelude::*;

use crate::Route;

#[component]
fn NavItem(to: Route, label: String) -> Element {
    let current_route = use_route::<Route>();
    let is_active = current_route == to;
    
    let style_class = if is_active {
        "underline underline-offset-2 font-semibold"
    } else {
        "hover:text-gray-100"
    };

    rsx! {
        Link { to, class: "{style_class}", "{label}" }
    }
}

/// Shared navbar component.
#[component]
pub fn Navbar() -> Element {
    rsx! {
        div { id: "navbar",
            NavItem { to: Route::Home {}, label: "Home" }
            NavItem { to: Route::Dhikr {}, label: "Dhikr" }
            NavItem { to: Route::Dua {}, label: "Dua" }
        }

        div { id: "hero", Outlet::<Route> {} }
    }
}