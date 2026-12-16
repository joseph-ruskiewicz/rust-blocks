---
name: topcoat-metrics
description: Build or debug KPI strips with trend comparisons and per-interval targets in Rust apps using topcoat-metrics and Topcoat.
---

# topcoat-metrics

Pass time-ordered values and a target for one interval. Metric::compare(n) sums the latest two non-overlapping windows and scales the target by n. Handle missing comparisons when fewer than 2n values exist.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add metric_strip
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_metrics::CSS` as a stylesheet and `crate::components::topcoat_metrics::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::metric_strip::metric_strip;
use crate::components::topcoat_metrics::{Metrics, Metric};
let kpis = Metrics(vec![Metric::new("Orders", vec![61, 73, 89, 92], 90)]);
view! {
    metric_strip(data: kpis)
}
```

## Check the integration

For the sample, compare(2) should yield 181 against 134 with a target of 180. When the previous total is zero, change() returns None. Show an unavailable indicator.

[Documentation and demo](https://rustblocks.dev/metrics) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-metrics)
