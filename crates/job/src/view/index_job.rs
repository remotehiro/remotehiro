use std::mem::discriminant;

use html::{
    components::sidebar::sidebar, helpers::string_array_contains, layouts::base::BaseLayout,
};
use maud::{Markup, PreEscaped, Render, html};
use model::job::{IndexFilters, IndexPage};

use crate::view::job;

pub struct IndexJobPage<'a> {
    pub index_page: &'a IndexPage,
    pub filters: &'a IndexFilters,
}

impl Render for IndexJobPage<'_> {
    fn render(&self) -> Markup {
        let IndexPage {
            regions,
            countries,
            categories,
            tags,
            jobs,
            employment_types,
            build_info,
            available_currencies,
            ..
        } = self.index_page;
        let filters = self.filters;

        let head = html! {
            @if let Some(commit_hash) = &build_info.commit_hash {
                link rel="stylesheet" href={ "/assets/css/pages/job_index/style-" (commit_hash) ".css" };
            } @else {
                link rel="stylesheet" href="/assets/css/pages/job_index/style.css";
            }
            link rel="canonical" href="https://www.remotehiro.com/";
            link rel="alternate" type="application/rss+xml" title="remotehiro jobs" href="/jobs.rss";

            meta name="description" content="Find remote jobs for programming, quality assurance, design, and more. Browse open positions with salary details from companies hiring worldwide.";

            meta property="og:type" content="website";
            meta property="og:url" content="https://www.remotehiro.com/";
            meta property="og:title" content="Remote jobs for programming, quality assurance, design, and more";
            meta property="og:description" content="Find remote jobs for programming, quality assurance, design, and more. Browse open positions with salary details from companies hiring worldwide.";
            meta property="og:image" content="https://www.remotehiro.com/assets/images/thumbnail.jpg";

            meta name="twitter:card" content="summary_large_image";
            meta name="twitter:url" content="https://www.remotehiro.com/";
            meta name="twitter:title" content="Remote jobs for programming, quality assurance, design, and more";
            meta name="twitter:description" content="Find remote jobs for programming, quality assurance, design, and more. Browse open positions with salary details from companies hiring worldwide.";
            meta name="twitter:image" content="https://www.remotehiro.com/assets/images/thumbnail.jpg";

            script type="application/ld+json" {
                (PreEscaped(r#"
  {
    "@context": "https://schema.org",
    "@type": "WebSite",
    "name": "RemoteHiro",
    "url": "https://www.remotehiro.com/",
    "potentialAction": {
      "@type": "SearchAction",
      "target": "https://www.remotehiro.com/?query={search_term_string}",
      "query-input": "required name=search_term_string"
    }
  }
  "#))
            }
        };

        let body = html! {
            main class="index-container" {
                (sidebar(html! {
                    button id="toggle-filters" { "Filters" }

                    search {
                        form id="filters" method="GET" action="/" {
                            noscript {
                                menu {
                                    button type="submit" { "Apply filters" }
                                }
                            }

                            fieldset {
                                input
                                    type="text"
                                    name="query"
                                    placeholder="Search for a job"
                                    value=(filters.query.as_deref().unwrap_or_default());
                            }

                            fieldset id="salary" class="fieldset" {
                                legend { "Salary" }
                                div {
                                    label {
                                        "Min"
                                        input type="number" name="min_salary" placeholder="80000" min="1";
                                    }
                                    label {
                                        select name="currency" {
                                            @for currency in available_currencies {
                                                option
                                                    value=(format!("{currency:?}"))
                                                    selected[filters.currency.as_ref().map(discriminant) == Some(discriminant(currency))] {
                                                    (format!("{currency:?}"))
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            fieldset class="fieldset" {
                                legend {
                                    label {
                                        input
                                            id="employment_type"
                                            type="checkbox"
                                            checked[filters.employment_types.is_some() && string_array_contains(employment_types.iter().map(|r#type| r#type.name.clone()).collect(), filters.employment_types.clone().unwrap_or_default())];
                                        "Employment"
                                    }
                                }

                                ul class="filter-fieldset-container" {
                                    @for r#type in employment_types {
                                        li {
                                            label {
                                                input
                                                    type="checkbox"
                                                    name="employment_type"
                                                    value=(r#type.name)
                                                    checked[filters.employment_types.as_ref().is_some_and(|employment_types| employment_types.contains(&r#type.name))];
                                                (r#type.name)
                                            }
                                        }
                                    }
                                }
                            }

                            fieldset class="fieldset" {
                                legend {
                                    label {
                                        input
                                            id="category"
                                            type="checkbox"
                                            checked[filters.categories.is_some() && string_array_contains(categories.iter().map(|category| category.name.clone()).collect(), filters.categories.clone().unwrap_or_default())];
                                        "Category"
                                    }
                                }

                                ul class="filter-fieldset-container" {
                                    @for category in categories {
                                        li {
                                            label {
                                                input
                                                    type="checkbox"
                                                    name="category"
                                                    value=(category.name)
                                                    checked[filters.categories.as_ref().is_some_and(|categories| categories.contains(&category.name))];
                                                (category.name)
                                            }
                                        }
                                    }
                                }
                            }

                            fieldset id="tag" class="fieldset" {
                                legend {
                                    label {
                                        input
                                            id="tag"
                                            type="checkbox"
                                            checked[filters.tags.is_some() && string_array_contains(tags.iter().map(|tag| tag.name.clone()).collect(), filters.tags.clone().unwrap_or_default())];
                                        "Tags"
                                    }
                                }

                                search { input id="tags-search" type="text" placeholder="Search tags"; }

                                ul class="filter-fieldset-container" {
                                    @for tag in tags {
                                        div {
                                            label class="tag" data-tag-name=(tag.name.to_lowercase()) {
                                                input
                                                    type="checkbox"
                                                    name="tag"
                                                    value=(tag.name)
                                                    checked[filters.tags.as_ref().is_some_and(|tags| tags.contains(&tag.name))];
                                                span { (tag.name) }
                                            }
                                        }
                                    }
                                }
                            }

                            fieldset class="fieldset" {
                                legend {
                                    label {
                                        input
                                            id="region"
                                            type="checkbox"
                                            checked[filters.regions.is_some() && string_array_contains(regions.iter().map(|region| region.name.clone()).collect(), filters.regions.clone().unwrap_or_default())];
                                        "Regions"
                                    }
                                }

                                ul class="filter-fieldset-container" {
                                    @for region in regions {
                                        li {
                                            label {
                                                input
                                                    type="checkbox"
                                                    name="region"
                                                    value=(region.name)
                                                    checked[filters.regions.as_ref().is_some_and(|regions| regions.contains(&region.name))];
                                                (region.name)
                                            }
                                        }
                                    }
                                }
                            }

                            fieldset class="fieldset" {
                                legend {
                                    label {
                                        input
                                            id="country"
                                            type="checkbox"
                                            checked[filters.countries.is_some() && string_array_contains(countries.iter().map(|country| country.iso2.clone()).collect(), filters.countries.clone().unwrap_or_default())];
                                        "Countries"
                                    }
                                }
                                search { input id="countries-search" type="text" placeholder="Search countries"; }
                                ul class="filter-fieldset-container" {
                                    @for country in countries {
                                        li {
                                            label class="country" data-country-name=(country.name.to_lowercase()) {
                                                input
                                                    type="checkbox"
                                                    name="country"
                                                    value=(country.iso2)
                                                    checked[filters.countries.as_ref().is_some_and(|countries| countries.contains(&country.iso2))];
                                                (country.name)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }))

                section class="jobs-container" {
                    (job::table(html! {
                        @for l in jobs {
                            (job::entry(l))
                        }
                    }))
                }
            }
        };

        let script = html! {
            script src="/assets/script/index.js" {}
            script src="/assets/script/preload.js" {}
        };

        BaseLayout {
            title: "Remote jobs for programming, quality assurance, design, and more",
            head,
            body,
            script,
            build_info,
        }
        .render()
    }
}
