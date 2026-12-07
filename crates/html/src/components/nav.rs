use maud::{Markup, html};

#[must_use]
pub fn nav() -> Markup {
    html! {
        hgroup class="brand" {
            h3 { "remotehiro" }
            span { "find work, anywhere" }
        }

        nav class="nav" {
            ul {
                li { a href="/" { "Jobs" } }
                li { a target="_blank" href="https://github.com/tacohirosystems/remotehiro" { "Source code" } }
            }
        }
    }
}
