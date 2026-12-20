# pars_bus_schedule

Rust port of the Java `ParsBusNum4` parser: it fetches a bus route page and prints
the text of every table cell inside the page's `div.entry-content` block.

## Usage

```bash
cargo run
cargo run -- <url>
```

Without an argument the route #4 page is used.

## Build and test

```bash
cargo build                  # build the binary
cargo build --all-targets    # build the binary and all test targets
cargo test                   # build and run every test
cargo test --test parser     # run only the parser integration tests
cargo test parses_saved_page # run a single test by name
```

The integration tests do not touch the network. `tests/fixtures/m-4.html` is a
saved copy of the original page, and the HTTP fetch test runs a one-shot local
server that serves that fixture in place of the real URL.
