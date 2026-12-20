use std::process::ExitCode;
use std::time::Duration;

use scraper::{ElementRef, Html, Selector};

/// Default route #4 page (same as in the Java version, ParsBusNum4).
const DEFAULT_URL: &str = "http://ap2polotsk.of.by/ap2/rasp/gorod/m-4/";
/// Request timeout in milliseconds — same as `Jsoup.parse(new URL(...), 7000)`.
const TIMEOUT: Duration = Duration::from_millis(7000);

fn main() -> ExitCode {
    let url = std::env::args().nth(1).unwrap_or_else(|| DEFAULT_URL.to_owned());

    match run(&url) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Ошибка: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .user_agent(concat!("pars_bus_schedule/", env!("CARGO_PKG_VERSION")))
        .build()?;

    let html = client.get(url).send()?.error_for_status()?.text()?;
    let document = Html::parse_document(&html);

    let content_selector = Selector::parse("div.entry-content").unwrap();
    let cell_selector = Selector::parse("td").unwrap();

    let content = document
        .select(&content_selector)
        .next()
        .ok_or("Element hasn't been found: div.entry-content")?;
    
    for cell in content.select(&cell_selector) {
        println!("{}", normalize_text(cell));
    }

    Ok(())
}

/// Mirrors the semantics of Jsoup `Element::text()`:
/// collects the text of all descendants and collapses whitespace into single spaces.
fn normalize_text(element: ElementRef<'_>) -> String {
    let raw: String = element.text().collect();
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}
