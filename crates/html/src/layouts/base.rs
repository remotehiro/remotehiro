use maud::{DOCTYPE, Markup, Render, html};

pub struct BaseLayout<'a> {
    pub title: &'a str,
    pub head: Option<Markup>,
    pub body: Markup,
    pub script: Option<Markup>,
    pub build_info: &'a model::server::BuildInfo,
}

impl Render for BaseLayout<'_> {
    fn render(&self) -> Markup {
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="UTF-8";
                    meta name="viewport" content="width=device-width, initial-scale=1.0";
                    meta name="color-scheme" content="light dark";
                    title { (self.title) "| RemoteHiro" }

                    link rel="stylesheet" href=(static_asset!("css/vendors/normalize.min.css"));

                    @if let Some(head) = &self.head {
                        (head)
                    }

                    link rel="icon" type="image/webp" href="/assets/favicon/favicon-96x96.webp" sizes="96x96";
                    link rel="apple-touch-icon" sizes="180x180" href="/assets/favicon/apple-touch-icon.webp";
                    meta name="apple-mobile-web-app-title" content="RemoteHiro";
                    link rel="manifest" href="/assets/favicon/site.webmanifest";

                    script defer src=(static_asset!("script/app.js")) {}
                }

                body hx-ext="preload" {
                    (self.body)

                    @if let Some(script) = &self.script {
                        (script)
                    }
                }
            }
        }
    }
}
