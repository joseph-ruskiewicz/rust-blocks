---
name: topcoat-gauge
description: Compare a live reading against a target and warning threshold in Rust applications using topcoat-gauge and Topcoat.
---

# topcoat-gauge

Use a finite minimum and maximum. Set a target within the range. Dispatch gaugeupdate with a number to change the reading. gaugechange reports the reading and whether it reached the threshold.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add radial_gauge
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_gauge::CSS` as a stylesheet and `crate::components::topcoat_gauge::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::radial_gauge::radial_gauge;
use crate::components::topcoat_gauge::Gauge;
let gauge=Gauge::new(0.,100.,68.,80.).unwrap();
view! {
    radial_gauge(data: gauge)
}
```

## Check the integration

Test both limits, a nonzero minimum, rejected invalid input and the exact warning threshold.

[Documentation and demo](https://rustblocks.dev/gauge) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-gauge)
