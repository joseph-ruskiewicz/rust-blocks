---
name: topcoat-pivot
description: Build or debug pivot tables with grouped records, subtotals and drill-downs in Rust apps using topcoat-pivot and Topcoat.
---

# topcoat-pivot

Supply row and column labels in Record::new order and use whole units for amounts. Use Pivot::value with Aggregate::Sum, Count or Mean. Pass None for the axis to subtotal. Preserve the distinction between an empty group and zero.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add pivot_table
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_pivot::CSS` as a stylesheet and `crate::components::topcoat_pivot::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::pivot_table::pivot_table;
use crate::components::topcoat_pivot::{Pivot, Record};
let sales = Pivot::new("Region", "Channel", vec![Record::new("West", "Online", 120)]);
view! {
    pivot_table(data: sales)
}
```

## Check the integration

Swap axes and confirm the grand total stays fixed. Inspect a subtotal and compare its records with the input, including duplicate categories.

[Documentation and demo](https://rustblocks.dev/pivot) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-pivot)
