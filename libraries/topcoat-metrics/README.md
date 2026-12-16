# Topcoat Metrics

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Compare KPI trends, targets and changes across reporting periods.

[Live demo and documentation](https://topcoat-blocks.dev/metrics)

[![Topcoat Metrics demo](../../docs/screenshots/metrics.jpg)](https://topcoat-blocks.dev/metrics)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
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

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p metrics-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/metrics.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
