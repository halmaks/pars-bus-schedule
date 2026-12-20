use std::time::Duration;

use scraper::{ElementRef, Html, Selector};

/// Default route #4 page (same as in the Java version, ParsBusNum4).
pub const DEFAULT_URL: &str = "http://ap2polotsk.of.by/ap2/rasp/gorod/m-4/";
/// Request timeout in milliseconds — same as `Jsoup.parse(new URL(...), 7000)`.
const TIMEOUT: Duration = Duration::from_millis(7000);

/// Fetches a schedule page from `url` and returns the text of every table cell
/// inside its `div.entry-content` block.
pub fn fetch_schedule(url: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .user_agent(concat!("pars_bus_schedule/", env!("CARGO_PKG_VERSION")))
        .build()?;

    let html = client.get(url).send()?.error_for_status()?.text()?;
    parse_schedule(&html)
}

/// Extracts the text of every `<td>` inside `div.entry-content`.
pub fn parse_schedule(html: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let document = Html::parse_document(html);

    let content_selector = Selector::parse("div.entry-content").unwrap();
    let cell_selector = Selector::parse("td").unwrap();

    let content = document
        .select(&content_selector)
        .next()
        .ok_or("Element hasn't been found: div.entry-content")?;

    Ok(content.select(&cell_selector).map(normalize_text).collect())
}

/// Mirrors the semantics of Jsoup `Element::text()`:
/// collects the text of all descendants and collapses whitespace into single spaces.
fn normalize_text(element: ElementRef<'_>) -> String {
    let raw: String = element.text().collect();
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}
