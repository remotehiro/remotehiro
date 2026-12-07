use maud::{Markup, html};

use crate::components::nav::nav;

#[must_use]
pub fn sidebar(caller: Markup) -> Markup {
    html! {
        aside class="sidebar" {
            (nav())
            (caller)
        }
    }
}
