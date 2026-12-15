# Topcoat Metrics

Compare KPI trends, targets and changes across reporting periods.

[Live demo and documentation](https://rustblocks.dev/metrics)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add metric_strip
```

Import `crate::components::metric_strip::metric_strip`. Serve `crate::components::topcoat_metrics::CSS` as a stylesheet and `crate::components::topcoat_metrics::JS` as a deferred script. See the [demo routes](site/src/metrics.rs).

```rust
use crate::components::topcoat_metrics::{Metrics, Metric};
let kpis = Metrics(vec![Metric::new("Orders", vec![61, 73, 89, 92], 90)]);
// Inside view!
metric_strip(data: kpis)
```

Choose a period to compare its total with the preceding period. Each target applies to one interval. A zero baseline has no percentage change.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39502 cargo run --locked
```

Open http://127.0.0.1:39502/metrics. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-metrics/registry/components. From site run `topcoat ui add metric_strip --registry topcoat-metrics --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.
