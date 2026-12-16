---
name: topcoat-gauge
description: Compare a live reading against a target and warning threshold in Rust applications using topcoat-gauge and Topcoat.
---

# topcoat-gauge

Use a finite minimum and maximum. Set a target within the range. Dispatch gaugeupdate with a number to change the reading. gaugechange reports the reading and whether it reached the threshold.

## Add the component

This example targets topcoat-gauge 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-gauge
topcoat ui add radial_gauge --registry topcoat-gauge
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_gauge::CSS` as a stylesheet and `topcoat_gauge::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::radial_gauge::radial_gauge;
use topcoat_gauge::Gauge;
let gauge=Gauge::new(0.,100.,68.,80.).unwrap();
view! {
    radial_gauge(data: gauge)
}
```

## Check the integration

Test both limits, a nonzero minimum, rejected invalid input and the exact warning threshold.

[Documentation and demo](https://rustblocks.dev/gauge) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-gauge)
