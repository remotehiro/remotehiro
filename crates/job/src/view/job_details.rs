use html::helpers::{comma_split, human_duration};
use maud::{Markup, PreEscaped, html};
use model::job::Job;

use crate::view::{iso8601, max_salary, min_salary};

pub(crate) fn job_details(job: &Job) -> Markup {
    html! {
        h1 {
            (job.company_name) " is hiring a "
            @if job.is_remote {
                "Remote"
            } @else if !job.onsite_locations.is_empty() && !job.applicant_locations.is_empty() {
                "Hybrid"
            } @else {
                "On-site"
            }
            " " (job.position)
        }

        article {
            time datetime=(iso8601(job.created_at)) {
                "Posted " (human_duration(job.relative_created_at)) " ago"
            }
        }

        span { "Category: " (job.category_name) }

        br;

        span {
            "Tags: "
            @for (index0, tag) in job.tags.iter().enumerate() {
                @if index0 > 0 { ", " }
                (tag)
            }
        }

        br;

        article {
            h2 { "Location" }
            @if job.is_worldwide {
                span { "Worldwide" }
            }

            @if !job.onsite_locations.is_empty() {
                h3 { "On-site" }
                ul {
                    @for location in &job.onsite_locations {
                        li {
                            (location.country_flag) " " (location.city_name) ", " (location.country_name)
                        }
                    }
                }
            }

            @if !job.applicant_locations.is_empty() {
                h3 {
                    @if job.is_remote {
                        "Remote"
                    } @else {
                        "Work from home"
                    }
                }
                ul {
                    @for location in &job.applicant_locations {
                        li {
                            @if let Some(city_name) = &location.city_name {
                                (location.country_flag.as_deref().unwrap_or_default()) " " (city_name) ", " (location.country_name.as_deref().unwrap_or_default())
                            } @else if let Some(state_name) = &location.state_name {
                                (location.country_flag.as_deref().unwrap_or_default()) " " (state_name) ", " (location.country_name.as_deref().unwrap_or_default())
                            } @else if let Some(country_name) = &location.country_name {
                                (location.country_flag.as_deref().unwrap_or_default()) " " (country_name) " (any)"
                            } @else if let Some(business_region_name) = &location.business_region_name {
                                (location.business_region_flag.as_deref().unwrap_or_default()) " " (business_region_name) " (any)"
                            } @else if let Some(subregion_name) = &location.subregion_name {
                                (subregion_name)
                            } @else {
                                (location.region_name)
                            }
                        }
                    }
                }
            }
        }

        article {
            h2 { "Salary and compensation" }
            ul {
                @for location_salary in &job.location_salaries {
                    li {
                        b {
                            @if location_salary.region_id.is_none() {
                                "Worldwide"
                            } @else if let Some(city_name) = &location_salary.city_name {
                                (location_salary.country_flag.as_deref().unwrap_or_default()) " " (city_name) ", " (location_salary.country_name.as_deref().unwrap_or_default())
                            } @else if let Some(state_name) = &location_salary.state_name {
                                (location_salary.country_flag.as_deref().unwrap_or_default()) " " (state_name) ", " (location_salary.country_name.as_deref().unwrap_or_default()) " (any)"
                            } @else if let Some(country_name) = &location_salary.country_name {
                                (location_salary.country_flag.as_deref().unwrap_or_default()) " " (country_name) " (any)"
                            } @else if let Some(subregion_name) = &location_salary.subregion_name {
                                (subregion_name)
                            } @else {
                                (location_salary.region_name.as_deref().unwrap_or_default())
                            }
                        }
                        ": "
                        @if let Some(min_salary) = min_salary(location_salary) {
                            (location_salary.currency_symbol) (comma_split(min_salary))
                        }
                        @if let Some(max_salary) = max_salary(location_salary) {
                            " to " (location_salary.currency_symbol) (comma_split(max_salary))
                        }
                        " (annual)"
                    }
                }
            }
        }

        @if let Some(description_html) = &job.description_html {
            (PreEscaped(description_html))
        }
    }
}
