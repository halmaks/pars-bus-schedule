use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use pars_bus_schedule::{fetch_schedule, parse_schedule};

/// Original page saved on 2026-12-20, used as a stable fixture.
const FIXTURE_HTML: &str = include_str!("fixtures/m-4.html");
/// Expected parser output for the fixture, generated from the saved page.
const EXPECTED_LINES: &str = include_str!("fixtures/m-4.expected.txt");

fn expected_lines() -> Vec<String> {
    EXPECTED_LINES.lines().map(str::to_owned).collect()
}

#[test]
fn parses_saved_page() {
    let lines = parse_schedule(FIXTURE_HTML).expect("fixture should parse");

    assert_eq!(lines, expected_lines());
}

#[test]
fn mocked_url_is_fetched_and_parsed() {
    let (url, server) = serve_once(FIXTURE_HTML);

    let lines = fetch_schedule(&url).expect("mocked page should be fetched and parsed");
    server.join().expect("mock server should finish cleanly");

    assert_eq!(lines, expected_lines());
}

#[test]
fn missing_content_block_is_an_error() {
    let err = parse_schedule("<html><body><p>no schedule here</p></body></html>")
        .expect_err("page without div.entry-content should fail");

    assert!(
        err.to_string().contains("div.entry-content"),
        "unexpected error: {err}"
    );
}

/// Starts a one-shot HTTP server on a random local port that serves `body`.
/// Returns the URL to request and the server thread handle.
fn serve_once(body: &'static str) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("should bind to a free local port");
    let address = listener.local_addr().expect("should read local address");

    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("should accept one request");

        // Wait for the request headers before sending the response.
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);

        let response = format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: text/html; charset=utf-8\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            body.len(),
            body
        );

        stream
            .write_all(response.as_bytes())
            .expect("should write response");
        stream.flush().expect("should flush response");
    });

    (format!("http://{address}/ap2/rasp/gorod/m-4/"), handle)
}
