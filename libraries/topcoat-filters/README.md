# Topcoat Filters

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Nested AND and OR conditions for filtering records.

[Live demo and documentation](https://topcoat-blocks.dev/filters)

[![Topcoat Filters demo](../../docs/screenshots/filters.jpg)](https://topcoat-blocks.dev/filters)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add filter_builder
```

Import `crate::components::filter_builder::filter_builder`. Serve `crate::components::topcoat_filters::CSS` as a stylesheet and `crate::components::topcoat_filters::JS` as a deferred script. See the [demo routes](site/src/filters.rs).

```rust
use crate::components::topcoat_filters::{Filter, Op};

let query = Filter::all(vec![
    Filter::rule(1, Op::Above, "10"),
]);
let rows = vec![vec!["Studio".into(), "24".into()]];

// Inside view!
filter_builder(title: String::from("Teams"),
    columns: vec!["Name".into(), "Seats".into()],
    rows: rows, query: query)
```

Combine rules with Filter::all (AND) and Filter::any (OR). Columns use zero-based indexes. Equals and Contains ignore case. Above and Below compare finite numbers. Empty AND matches every row and empty OR matches none. Use Filter::matches on the server. The filterschange event carries detail.query and detail.count. Send JSON.stringify(detail.query) to Filter::parse to reuse the rules.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39482 cargo run --locked
```

Open http://127.0.0.1:39482/filters. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p filters-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/filters.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
