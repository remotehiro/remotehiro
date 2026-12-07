use html::helpers::{a11y_color, format_salary, human_duration};
use maud::{Markup, PreEscaped, html};
use model::job::{AddonHighlight, Job};

use crate::view::{OFFSET_DATE_TIME_FORMAT, iso8601, max_salary, min_salary};

pub(crate) fn entry(job: &Job) -> Markup {
    let (AddonHighlight::Basic(addon_highlight_color)
    | AddonHighlight::Custom(addon_highlight_color)
    | AddonHighlight::None(addon_highlight_color)) = &job.addon_highlight;

    html! {
        tr
            id={ "job-" (job.id) }
            class="job"
            style=(a11y_color(!matches!(job.addon_highlight, AddonHighlight::None(_)), addon_highlight_color)) {
            td class="job__position" {
                a
                    href={ "/jobs/" (slug::slugify(&job.position)) "-" (job.id) }
                    style=""
                    preload="mouseover" {
                    (job.position)
                }

                @if let Some(bumped_at) = job.bumped_at {
                    span class="job__position-bumped" title={ "Bumped " (bumped_at.format(OFFSET_DATE_TIME_FORMAT).unwrap_or_default()) } {
                        "🎈"
                    }
                }
            }

            td class="job__salary" {
                @if let Some(location_salary) = job.location_salaries.first() {
                    @if let Some(min_salary) = min_salary(location_salary) {
                        (format_salary(&location_salary.currency_symbol, min_salary))
                    }

                    @if let Some(max_salary) = max_salary(location_salary) {
                        " - " (format_salary(&location_salary.currency_symbol, max_salary))
                    }
                }
            }

            td class="job__company" {
                span style="color: inherit;" preload="mouseover" {
                    (job.company_name)
                }
            }

            td class="job__category" {
                a { (job.category_name) }
            }

            td class="job__location_type" {
                @if job.is_remote {
                    "Remote"
                } @else if !job.onsite_locations.is_empty() && !job.applicant_locations.is_empty() {
                    "Hybrid"
                } @else {
                    "On-site"
                }
            }

            td class="job__employment_type" {
                (job.employment_type)
            }

            td class="job__location" {
                @if job.is_worldwide {
                    "Worldwide"
                } @else if job.locations.len() > 2 {
                    details {
                        summary {
                            @for (index0, location) in job.locations.iter().take(2).enumerate() {
                                @if index0 > 0 { ", " }
                                (location)
                            }
                            ", +" (job.locations.len() - 2) " others"
                        }

                        p {
                            @if !job.onsite_locations.is_empty() {
                                span {
                                    b { "On-site" } ": "
                                    @for (index0, location) in job.onsite_locations.iter().enumerate() {
                                        @if index0 > 0 { ", " }
                                        (location.city_name) " (" (location.country_iso2) ")"
                                    }
                                }
                            }

                            span {
                                b {
                                    @if job.is_remote {
                                        "Remote"
                                    } @else if !job.onsite_locations.is_empty() && !job.applicant_locations.is_empty() {
                                        "Hybrid"
                                    } @else {
                                        "On-site"
                                    }
                                }
                                ": "
                                @for (index0, location) in job.applicant_locations.iter().enumerate() {
                                    @if index0 > 0 { ", " }
                                    @if let Some(city_name) = &location.city_name {
                                        (city_name) " (" (location.country_iso2.as_deref().unwrap_or_default()) ")"
                                    } @else if let Some(country_name) = &location.country_name {
                                        (country_name)
                                    } @else if let Some(state_name) = &location.state_name {
                                        (state_name)
                                    } @else if let Some(subregion_name) = &location.subregion_name {
                                        (subregion_name)
                                    } @else if let Some(business_region_name) = &location.business_region_name {
                                        (location.business_region_flag.as_deref().unwrap_or_default()) " " (business_region_name)
                                    } @else {
                                        (location.region_name)
                                    }
                                }
                            }
                        }
                    }
                } @else {
                    @for (index0, location) in job.locations.iter().enumerate() {
                        @if index0 > 0 { ", " }
                        (location)
                    }
                }
            }

            td class="job__created_at" {
                @if let Some(bumped_at) = job.bumped_at {
                    @let bumped_at = bumped_at.format(OFFSET_DATE_TIME_FORMAT).unwrap_or_default();
                    time datetime=(bumped_at) title=(bumped_at) {
                        (human_duration(job.relative_bumped_at.unwrap_or_default())) " ago"
                    }
                } @else {
                    @let created_at = iso8601(job.created_at);
                    time datetime=(created_at) title=(created_at) {
                        (human_duration(job.relative_created_at)) " ago"
                    }
                }
            }

            td class="job__mobile" {
                div class="job__mobile-position" {
                    div {
                        a
                            href={ "/jobs/" (slug::slugify(&job.position)) "-" (job.id) }
                            style="color: inherit;"
                            preload="mouseover" {
                            (job.position)
                        }

                        @if job.is_pinned {
                            span { "📌" }
                        }
                    }
                }

                div class="job__mobile-company" {
                    (PreEscaped("<!-- TODO: Support images -->"))
                    (PreEscaped(r#"<!-- <img src="https://placehold.co/5x5.webp"> -->"#))
                    span { (job.company_name) }
                }

                div class="job__mobile-details" {
                    span {
                        @if let Some(location_salary) = job.location_salaries.first() {
                            @if let Some(min_salary) = min_salary(location_salary) {
                                (format_salary(&location_salary.currency_symbol, min_salary))
                            }

                            @if let Some(max_salary) = max_salary(location_salary) {
                                " - " (format_salary(&location_salary.currency_symbol, max_salary))
                            }
                        }
                    }
                    " | "
                    span {
                        @if job.is_remote {
                            "Remote"
                        } @else if !job.onsite_locations.is_empty() && !job.applicant_locations.is_empty() {
                            "Hybrid"
                        } @else {
                            "On-site"
                        }
                    }
                    " | "
                    span { (job.employment_type) }
                }

                div class="job__mobile-locations" {
                    span {
                        @if job.is_worldwide {
                            "Worldwide"
                        } @else if job.locations.len() > 2 {
                            details {
                                summary {
                                    @for (index0, location) in job.locations.iter().take(3).enumerate() {
                                        @if index0 > 0 { "," }
                                        (location)
                                    }
                                    ", +" (job.locations.len() - 3) " more"
                                }

                                p {
                                    @for location in &job.locations {
                                        (location)
                                    }
                                }
                            }
                        } @else {
                            @for (index0, location) in job.locations.iter().enumerate() {
                                @if index0 > 0 { "," }
                                (location)
                            }
                        }
                    }
                }
            }

            td class="job__pinned" {
                @if job.is_pinned {
                    span title={ "Pinned until " (job.addon_pinned_until.and_then(|addon_pinned_until| addon_pinned_until.format(OFFSET_DATE_TIME_FORMAT).ok()).unwrap_or_default()) } {
                        "📌"
                    }
                }
            }
        }
    }
}

pub(crate) fn table(caller: Markup) -> Markup {
    html! {
        table class="table jobs" {
            thead {
                th class="table__th--align-left job__position-heading" { "Position" }
                th class="table__th--align-left job__salary-heading" { "Salary" }
                th class="table__th--align-left job__company-heading" { "Company" }
                th class="table__th--align-left job__category-heading" { "Category" }
                th class="table__th--align-left job__location_type-heading" { "Type" }
                th class="table__th--align-left job__employment_type-heading" { "Employment" }
                th class="table__th--align-left job__location-heading" { "Location" }
                th class="table__th--align-left job__created-at-heading" {}
                th class="table__th--align-left job__pinned-heading" {}
            }

            tbody {
                (caller)
            }
        }
    }
}
