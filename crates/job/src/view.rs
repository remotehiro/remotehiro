mod index_job;
mod job;
mod job_details;
mod job_thumbnail;
mod view_job;

use axum::response::Html;
use maud::{PreEscaped, Render, html};
use resvg::{tiny_skia, usvg};
use time::format_description::{
    BorrowedFormatItem,
    well_known::{Iso8601, iso8601},
};

pub use index_job::IndexJobPage;
pub use view_job::ViewJobPage;

pub(crate) const SERDE_CONFIG: iso8601::EncodedConfig = iso8601::Config::DEFAULT
    .set_year_is_six_digits(true)
    .encode();

pub(crate) const OFFSET_DATE_TIME_FORMAT: &[BorrowedFormatItem<'_>] = time::macros::format_description!(
    "[year]-[month]-[day] [hour]:[minute]:[second].[subsecond] [offset_hour sign:mandatory]:[offset_minute]:[offset_second]"
);

pub(crate) const SHORT_DATE_FORMAT: &[BorrowedFormatItem<'_>] =
    time::macros::format_description!("[year]-[month]-[day]");

pub(crate) const FULL_DATE_FORMAT: &[BorrowedFormatItem<'_>] =
    time::macros::format_description!("[weekday], [month repr:long] [day padding:none] [year]");

pub(crate) fn iso8601(datetime: time::OffsetDateTime) -> String {
    datetime
        .format(&Iso8601::<SERDE_CONFIG>)
        .unwrap_or_default()
}

pub(crate) fn min_salary(location_salary: &model::job::LocationSalary) -> Option<i64> {
    match location_salary.currency_code.as_str() {
        "EUR" => Some(location_salary.min_salary_eur),
        "USD" => Some(location_salary.min_salary_usd),
        "JPY" => Some(location_salary.min_salary_jpy),
        "GBP" => Some(location_salary.min_salary_gbp),
        "AUD" => Some(location_salary.min_salary_aud),
        "CAD" => Some(location_salary.min_salary_cad),
        _ => None,
    }
}

pub(crate) fn max_salary(location_salary: &model::job::LocationSalary) -> Option<i64> {
    match location_salary.currency_code.as_str() {
        "EUR" => location_salary.max_salary_eur,
        "USD" => location_salary.max_salary_usd,
        "JPY" => location_salary.max_salary_jpy,
        "GBP" => location_salary.max_salary_gbp,
        "AUD" => location_salary.max_salary_aud,
        "CAD" => location_salary.max_salary_cad,
        _ => None,
    }
}

pub fn render_index(
    index_page: model::job::IndexPage,
    filters: model::job::IndexFilters,
) -> Html<String> {
    let html = IndexJobPage {
        index_page: &index_page,
        filters: &filters,
    }
    .render()
    .into_string();

    Html(html)
}

pub fn render_index_partial(jobs: Vec<model::job::Job>) -> Html<String> {
    let html = html! {
        @for j in &jobs {
            (job::entry(j))
        }
    }
    .into_string();

    Html(html)
}

pub fn render_view(page: model::job::ViewPage, query: Option<&str>) -> Html<String> {
    let html = ViewJobPage { page: &page, query }.render().into_string();
    Html(html)
}

pub fn render_index_rss(
    jobs: Vec<model::job::Job>,
) -> Result<String, crate::error::RenderRssError> {
    let mut items: Vec<rss::Item> = Vec::new();

    for job in &jobs {
        let guid = rss::GuidBuilder::default()
            .value(format!(
                "{}-{}",
                job.updated_at.unix_timestamp_nanos(),
                job.id
            ))
            .permalink(false)
            .build();

        let content = job_details::job_details(job).into_string();

        let item = rss::ItemBuilder::default()
            .title(job.position.clone())
            .category(job.category_name.as_str().into())
            .author(job.company_name.clone())
            .content(content)
            .link(format!(
                "https://www.remotehiro.com/jobs/{}-{}?utm_medium=rss",
                slug::slugify(job.position.as_str()),
                job.id
            ))
            .pub_date(
                job.created_at
                    .format(&time::format_description::well_known::Rfc2822)?,
            )
            .guid(guid)
            .build();

        items.push(item);
    }

    let channel = rss::ChannelBuilder::default()
        .title("remotehiro jobs")
        .link("https://www.remotehiro.com")
        .description("find work, anywhere")
        .items(items)
        .language("en".to_string())
        .atom_ext(Some(rss::extension::atom::AtomExtension {
            links: vec![rss::extension::atom::Link {
                rel: "self".into(),
                href: "https://remotehiro.com".to_string(),
                ..Default::default()
            }],
        }))
        .build();

    let utf8 = channel.write_to(Vec::new())?;
    let xml = String::from_utf8(utf8)?;
    Ok(xml)
}

pub fn render_job_thumbnail(job: model::job::Job) -> Result<Vec<u8>, ()> {
    println!("hi");
    let svg = job_thumbnail::job_thumbnail(&job).into_string();
    println!("bye");

    let mut opt = usvg::Options {
        ..usvg::Options::default()
    };

    opt.fontdb_mut().load_system_fonts();
    let tree = usvg::Tree::from_data(svg.as_bytes(), &opt).unwrap();

    let pixmap_size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(pixmap_size.width(), pixmap_size.height()).unwrap();
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());

    Ok(pixmap.encode_png().unwrap())
}

#[must_use]
pub fn render_sitemap(jobs: &[model::job::Job]) -> String {
    html! {
        (PreEscaped(r#"<?xml version="1.0" encoding="UTF-8"?>"#))
        urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" {
            url {
                loc { "https://www.remotehiro.com/" }
                changefreq { "daily" }
                priority { "1.0" }
            }

            @for job in jobs {
                url {
                    loc { "https://www.remotehiro.com/jobs/" (slug::slugify(&job.position)) "-" (job.id) }
                    lastmod { (job.updated_at.format(SHORT_DATE_FORMAT).unwrap_or_default()) }
                    priority { "0.8" }
                }
            }
        }
    }
    .into_string()
}
