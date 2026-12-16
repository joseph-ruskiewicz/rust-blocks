# Topcoat Pivot

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Drag dimensions to group records, aggregate values and inspect subtotals.

[Live demo and documentation](https://topcoat-blocks.dev/pivot)

[![Topcoat Pivot demo](../../docs/screenshots/pivot.jpg)](https://topcoat-blocks.dev/pivot)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add pivot_table
```

Import `crate::components::pivot_table::pivot_table`. Serve `crate::components::topcoat_pivot::CSS` as a stylesheet and `crate::components::topcoat_pivot::JS` as a deferred script. See the [demo routes](site/src/pivot.rs).

```rust
use crate::components::topcoat_pivot::{Pivot, Record};
let sales = Pivot::new("Region", "Channel", vec![Record::new("West", "Online", 120)]);
// Inside view!
pivot_table(data: sales)
```

Swap the axes by dragging a field or pressing Swap axes. Select a value to inspect the records behind it. Amounts use whole units.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39501 cargo run --locked
```

Open http://127.0.0.1:39501/pivot. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p pivot-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/pivot.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
