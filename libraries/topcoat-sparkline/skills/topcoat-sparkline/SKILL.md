---
name: topcoat-sparkline
description: Draw compact line and area charts with accessible point values in Rust applications using topcoat-sparkline and Topcoat.
---

# topcoat-sparkline

Use finite readings in time order. Listen for sparkpoint on hover or keyboard navigation. Replace the series with a sparkdata event carrying an array of numbers.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add spark_line
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_sparkline::CSS` as a stylesheet and `crate::components::topcoat_sparkline::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::spark_line::spark_line;
use crate::components::topcoat_sparkline::Series;
let series=Series::new("Visitors",vec![3.,7.,4.,9.]).unwrap();
view! {
    spark_line(data: series)
}
```

## Check the integration

Check a flat series, negative values, first and last points and keyboard selection.

[Documentation and demo](https://rustblocks.dev/sparkline) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-sparkline)
