# Topcoat Pivot

Drag dimensions to group records, aggregate values and inspect subtotals.

[Live demo and documentation](https://rustblocks.dev/pivot)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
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

Edit the registry component in crates/topcoat-pivot/registry/components. From site run `topcoat ui add pivot_table --registry topcoat-pivot --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.
