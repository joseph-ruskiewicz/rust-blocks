---
name: topcoat-graph
description: Build or debug bar, line, area and pie charts with accessible data tables in Rust apps using topcoat-graph and Topcoat.
---

# topcoat-graph

Use bars for categories, lines for trends, areas for magnitude over time and pie slices for parts of a whole. Match each series to category order. Install the chosen *_chart component. Use the Topcoat runtime for focus and hover tooltips.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add bar_chart
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use topcoat::view::view;

use crate::components::{
    bar_chart::bar_chart,
    chart::{ChartSeries, labels},
};

view! {
    bar_chart(
        label: "Mana cost distribution",
        category_header: "Cost",
        categories: labels(["0", "1", "2", "3", "4", "5", "6+"]),
        series: vec![ChartSeries::new("Cards", [2.0, 5.0, 12.0, 9.0, 4.0, 1.0, 0.0])],
        integer_ticks: true
    )
}
```

## Check the integration

Compare plotted values with the accessible table. Check label, category_header, keyboard tooltips and theme contrast. For custom SVG, use the installed geometry helpers in `crate::components::topcoat_graph`.

[Documentation and demo](https://rustblocks.dev/graph) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-graph)
