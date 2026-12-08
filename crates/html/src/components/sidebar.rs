use maud::{Markup, Render, html};

use crate::components::nav::nav;

pub struct Sidebar<'a> {
    pub build_info: &'a model::server::BuildInfo,
    pub caller: Markup,
}

impl Render for Sidebar<'_> {
    fn render(&self) -> Markup {
        html! {
            aside class="sidebar" {
                (nav())
                (self.caller)

                footer class="sidebar__build-info" {
                    span { (self.build_info.version) }
                    @if let Some(commit_hash) = &self.build_info.commit_hash {
                        " "
                        span { (commit_hash) }
                    }
                }
            }
        }
    }
}
