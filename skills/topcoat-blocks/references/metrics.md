---
description: Build or debug KPI strips with trend comparisons and per-interval targets in Rust apps using topcoat-metrics and Topcoat.
---

# topcoat-metrics

Pass time-ordered values and a target for one interval. Metric::compare(n) sums the latest two non-overlapping windows and scales the target by n. Handle missing comparisons when fewer than 2n values exist.

## Add the component

```sh
topcoat-blocks add metric_strip
```

Serve `crate::components::topcoat_metrics::CSS` as a stylesheet and `crate::components::topcoat_metrics::JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/metrics) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-metrics)
