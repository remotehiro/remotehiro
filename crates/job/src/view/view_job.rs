use html::{
    components::sidebar::sidebar,
    helpers::{format_salary, render_markdown},
    layouts::base::BaseLayout,
};
use maud::{Markup, PreEscaped, Render, html};
use model::job::{Job, ViewPage};
use serde_json::{Map, Value, json};

use crate::view::{SHORT_DATE_FORMAT, job_details::job_details, max_salary, min_salary};

pub struct ViewJobPage<'a> {
    pub page: &'a ViewPage,
    pub query: Option<&'a str>,
}

fn tojson(value: &Value) -> String {
    serde_json::to_string_pretty(value)
        .unwrap_or_default()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

fn job_posting(job: &Job) -> Value {
    let mut job_posting = Map::new();

    job_posting.insert("@context".to_owned(), json!("https://schema.org"));
    job_posting.insert("@type".to_owned(), json!("JobPosting"));
    job_posting.insert("title".to_owned(), json!(job.position));
    job_posting.insert(
        "datePosted".to_owned(),
        json!(job.created_at.format(SHORT_DATE_FORMAT).unwrap_or_default()),
    );
    job_posting.insert(
        "description".to_owned(),
        json!(render_markdown(&job.description)),
    );
    job_posting.insert(
        "hiringOrganization".to_owned(),
        json!({
            "@type": "Organization",
            "name": job.company_name,
        }),
    );
    job_posting.insert(
        "employmentType".to_owned(),
        json!(job.employment_type.to_uppercase().replace('-', "_")),
    );
    job_posting.insert("directApply".to_owned(), json!(false));

    if let Some(location_salary) = job.location_salaries.first() {
        let mut value = Map::new();

        value.insert("@type".to_owned(), json!("QuantitativeValue"));
        value.insert("minValue".to_owned(), json!(min_salary(location_salary)));

        if let Some(max_salary) = max_salary(location_salary) {
            value.insert("maxValue".to_owned(), json!(max_salary));
        }

        value.insert("unitText".to_owned(), json!("YEAR"));

        job_posting.insert(
            "baseSalary".to_owned(),
            json!({
                "@type": "MonetaryAmount",
                "currency": location_salary.currency_code,
                "value": value,
            }),
        );
    }

    if job.is_remote {
        job_posting.insert("jobLocationType".to_owned(), json!("TELECOMMUTE"));
    }

    if !job.onsite_locations.is_empty() {
        let job_location: Vec<Value> = job
            .onsite_locations
            .iter()
            .map(|location| {
                json!({
                    "@type": "Place",
                    "address": {
                        "@type": "PostalAddress",
                        "addressLocality": location.city_name,
                        "addressCountry": location.country_iso2,
                    },
                })
            })
            .collect();

        job_posting.insert("jobLocation".to_owned(), json!(job_location));
    }

    if job.is_remote && job.is_worldwide {
        job_posting.insert(
            "applicantLocationRequirements".to_owned(),
            json!({
                "@type": "Country",
                "name": "Worldwide",
            }),
        );
    } else if job.is_remote && !job.applicant_locations.is_empty() {
        let applicant_location_requirements: Vec<Value> = job
            .applicant_locations
            .iter()
            .map(|location| {
                json!({
                    "@type": if location.country_name.is_some() { "Country" } else { "AdministrativeArea" },
                    "name": location
                        .country_name
                        .as_ref()
                        .or(location.subregion_name.as_ref())
                        .or(location.business_region_name.as_ref())
                        .unwrap_or(&location.region_name),
                })
            })
            .collect();

        job_posting.insert(
            "applicantLocationRequirements".to_owned(),
            json!(applicant_location_requirements),
        );
    }

    job_posting.insert(
        "url".to_owned(),
        json!(format!(
            "https://www.remotehiro.com/jobs/{}-{}",
            slug::slugify(&job.position),
            job.id
        )),
    );

    Value::Object(job_posting)
}

impl Render for ViewJobPage<'_> {
    fn render(&self) -> Markup {
        let ViewPage { job, build_info } = self.page;
        let query = self.query;

        let location_type = if job.is_remote {
            "Remote"
        } else if !job.onsite_locations.is_empty() && !job.applicant_locations.is_empty() {
            "Hybrid"
        } else {
            "On-site"
        };

        let min_salary_formatted = job
            .location_salaries
            .first()
            .and_then(|location_salary| {
                min_salary(location_salary)
                    .map(|min_salary| format_salary(&location_salary.currency_symbol, min_salary))
            })
            .unwrap_or_default();

        let title = format!(
            "{} {location_type} {} (Starting {min_salary_formatted}) at {}",
            job.employment_type, job.position, job.company_name
        );

        let href = match query {
            Some(query) if !query.is_empty() => format!("/?{query}"),
            _ => "/".to_owned(),
        };

        let url = format!(
            "https://www.remotehiro.com/jobs/{}-{}",
            slug::slugify(&job.position),
            job.id
        );

        let head = html! {
            @if let Some(commit_hash) = &build_info.commit_hash {
                link rel="stylesheet" href={ "/assets/css/pages/job_view/style-" (commit_hash) ".css" };
            } @else {
                link rel="stylesheet" href="/assets/css/pages/job_view/style.css";
            }

            (PreEscaped("<!-- Primary Meta Tags -->"))
            meta name="description" content={ (job.company_name) " is hiring a " (job.position) " (Starting " (min_salary_formatted) ")." };

            (PreEscaped("<!-- Open Graph / Facebook -->"))
            meta property="og:type" content="website";
            meta property="og:url" content=(url);
            meta property="og:title" content={ (job.position) " (Starting " (min_salary_formatted) ") at " (job.company_name) };
            meta property="og:description" content={ (job.company_name) " is hiring a " (job.position) " (Starting " (min_salary_formatted) ")." };
            meta property="og:image" content={ (url) "/thumb.png" };

            (PreEscaped("<!-- X (Twitter) -->"))
            meta name="twitter:card" content="summary_large_image";
            meta name="twitter:url" content=(url);
            meta name="twitter:title" content={ (job.position) " (Starting " (min_salary_formatted) ") at " (job.company_name) };
            meta name="twitter:description" content={ (job.company_name) " is hiring a " (job.position) " (Starting " (min_salary_formatted) ")." };
            meta name="twitter:image" content={ (url) "/thumb.png" };

            link rel="canonical" href=(url);

            script type="application/ld+json" {
                (PreEscaped(tojson(&job_posting(job))))
            }
        };

        let body = html! {
            main class="page-container" {
                (sidebar(html! {}))

                section class="job-page-description" style="padding-top: 1rem;" {
                    article {
                        a href=(href) preload="mouseover" {
                            "[Back to job results]"
                        }
                    }

                    br;

                    @if let Some(apply_url) = &job.apply_url {
                        article {
                            a href=(apply_url) target="_blank" rel="nofollow noopener" { "[Apply for this position]" }
                        }
                    }

                    @if let Some(apply_email) = &job.apply_email {
                        article {
                            a href={ "mailto:" (apply_email) } { "[Apply for this position]" }
                        }
                    }

                    (job_details(job))

                    @if let Some(apply_url) = &job.apply_url {
                        article {
                            a href=(apply_url) target="_blank" rel="nofollow noopener" { "[Apply for this position]" }
                        }
                    }

                    @if let Some(apply_email) = &job.apply_email {
                        article {
                            a href={ "mailto:" (apply_email) } { "[Apply for this position]" }
                        }
                    }
                }
            }
        };

        BaseLayout {
            title: &title,
            head,
            body,
            script: html! {},
            build_info,
        }
        .render()
    }
}
