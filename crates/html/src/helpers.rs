use std::collections::{HashMap, HashSet};

use time::Duration;

#[must_use]
pub fn comma_split(figure: i64) -> String {
    figure.to_string()
}

#[must_use]
pub fn format_salary(currency_symbol: &str, salary: i64) -> String {
    match salary {
        salary if salary < 1_000 => format!("{currency_symbol}{salary}"),
        salary if salary < 1_000_000 => format!("{currency_symbol}{}K", salary.abs() / 1_000),
        salary if salary < 1_000_000_000 => {
            format!("{currency_symbol}{}M", salary.abs() / 1_000_000)
        }
        salary => comma_split_formatted(currency_symbol, salary),
    }
}

fn comma_split_formatted(currency_symbol: &str, salary: i64) -> String {
    let digits = salary.to_string();
    let mut comma_split = String::from(currency_symbol);

    for (index0, digit) in digits.chars().enumerate() {
        if index0 > 0 && (digits.len() - index0).is_multiple_of(3) {
            comma_split.push(',');
        }

        comma_split.push(digit);
    }

    comma_split
}

#[must_use]
pub fn human_duration(duration: Duration) -> String {
    match duration.whole_seconds() {
        dur if dur < 60 => format!("{dur}s"),
        dur if (60..3_600).contains(&dur) => format!("{}m", duration.whole_minutes()),
        dur if (3_600..86_400).contains(&dur) => format!("{}h", duration.whole_hours()),
        _dur => format!("{}d", duration.whole_days()),
    }
}

#[must_use]
pub fn render_markdown(markdown_input: &str) -> String {
    let parser = pulldown_cmark::Parser::new(markdown_input);
    let mut html_output = String::new();

    pulldown_cmark::html::push_html(&mut html_output, parser);

    let mut url_schemes = HashSet::new();
    url_schemes.insert("https");

    ammonia::Builder::new()
        .url_schemes(url_schemes)
        .url_relative(ammonia::UrlRelative::Deny)
        .link_rel(Some("noopener noreferrer nofollow"))
        .strip_comments(true)
        .clean(html_output.as_str())
        .to_string()
}

fn a11y_fg_color(color_hex: &str) -> Option<i64> {
    let chars: Vec<char> = color_hex.chars().collect();
    let chunks: Vec<_> = chars
        .chunks(2)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect();

    tracing::debug!("{:#?}", chunks);

    match chunks.as_slice() {
        [r, g, b] => {
            let r = i64::from_str_radix(r.as_str(), 16).ok()?;
            let g = i64::from_str_radix(g.as_str(), 16).ok()?;
            let b = i64::from_str_radix(b.as_str(), 16).ok()?;

            Some((((r * 299) + (g * 587) + (b * 114)) / 1000 - 128) * -1000)
        }
        _ => None,
    }
}

#[must_use]
pub fn a11y_color(predicate: bool, bg_color_hex: &str) -> String {
    if predicate {
        if let Some(num) = a11y_fg_color(bg_color_hex) {
            format!("background: #{bg_color_hex};color:rgb({num:?},{num:?},{num:?});")
        } else {
            String::new()
        }
    } else {
        String::new()
    }
}

#[must_use]
pub fn string_array_contains(source: Vec<String>, dest: Vec<String>) -> bool {
    let mut dest_map = HashMap::with_capacity(dest.len());

    for dest_el in dest {
        dest_map.insert(dest_el, ());
    }

    for source_el in &source {
        if !dest_map.contains_key(source_el) {
            return false;
        }
    }

    true
}
