# Topcoat Query

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Filter and sort local data with a visual query builder.

[Live demo and documentation](https://topcoat-blocks.dev/query)

[![Topcoat Query demo](../../docs/screenshots/query.jpg)](https://topcoat-blocks.dev/query)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add query_builder
```

Import `crate::components::query_builder::query_builder`. Serve `crate::components::topcoat_query::CSS` as a stylesheet and `crate::components::topcoat_query::JS` as a deferred script. See the [demo routes](site/src/query.rs).

```rust
use crate::components::topcoat_query::Table;
let mut table=Table::new(&["Team","Visits"]);
table.push(&["Oak","630"]);
// Inside view!
query_builder(data: table)
```

Dispatch querydata with a nonempty array of flat records. Listen for queryresult with the filtered records. Numeric comparisons ignore blank and nonnumeric cells. This component never executes SQL.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39551 cargo run --locked
```

Open http://127.0.0.1:39551/query. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p query-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/query.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
