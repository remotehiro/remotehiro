use maud::{DOCTYPE, Markup, PreEscaped, Render, html};

pub struct BaseLayout<'a> {
    pub title: &'a str,
    pub head: Markup,
    pub body: Markup,
    pub script: Markup,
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

                    link rel="stylesheet" href="/assets/css/vendors/normalize.min.css";
                    (self.head)

                    link rel="icon" type="image/webp" href="/assets/favicon/favicon-96x96.webp" sizes="96x96";
                    link rel="apple-touch-icon" sizes="180x180" href="/assets/favicon/apple-touch-icon.webp";
                    meta name="apple-mobile-web-app-title" content="RemoteHiro";
                    link rel="manifest" href="/assets/favicon/site.webmanifest";

                    @if self.build_info.version != "dev" {
                        script async src="/assets/script/script.js" {}
                        script {
                            (PreEscaped(r#"
        window.plausible=window.plausible||function(){(plausible.q=plausible.q||[]).push(arguments)},plausible.init=plausible.init||function(i){plausible.o=i||{}};
        plausible.init({
          endpoint: "/api/event"
        })
      "#))
                        }
                    }
                }

                body hx-ext="preload" {
                    (self.body)
                    (self.script)
                }
            }
        }
    }
}
