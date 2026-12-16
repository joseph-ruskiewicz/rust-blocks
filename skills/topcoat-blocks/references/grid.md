---
description: Build or debug server-rendered tables with sorting, facets, pagination and CSV downloads in Rust apps using topcoat-grid and Topcoat.
---

# topcoat-grid

Build columns with unique keys and compare typed fields before formatting. Pass decoded GET parameters to Grid::from_query. Scope rows before search, including hidden fields. Use stable public IDs and recheck permissions for selected rows.

## Add the component

```sh
topcoat-blocks add data_grid
```

## Page example

```rust
use std::collections::HashMap;
use topcoat::router::parse_query_params;
use crate::components::topcoat_grid::{Column, Grid};
use crate::components::data_grid::data_grid;

type Team = (&'static str, &'static str, u32, u32);
const TEAMS: &[Team] = &[("Atlas", "Pro", 24, 834), ("Birch", "Free", 3, 72)];
let columns: [Column<Team>; 2] = [
    Column::new("team", "Team", |t| t.0.into(),
        |a, b| a.0.cmp(b.0)),
    Column::new("seats", "Seats", |t| t.2.to_string(),
        |a, b| a.2.cmp(&b.2)),
];

let params = parse_query_params::<HashMap<String, String>>(cx)
    .unwrap_or_default();
let grid = Grid::from_query(TEAMS, &columns, &params, 5,
    Some(|team| team.0.into()));

view! { data_grid(label: String::from("Teams"), grid: grid) }
```

## Check the integration

Sort 2 and 10 numerically. Call Grid::export_csv with the same rows, columns and query. Check all filtered pages and only visible columns. For live updates defer crate::components::topcoat_grid::GRID_JS.

[Documentation and demo](https://topcoat-blocks.dev/grid) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-grid)

## Compose a report

In a themed Topcoat app with UI and Tailwind, check existing components before copying source over edits.

```sh
topcoat-blocks add bar_chart data_grid
```

Inside a Topcoat page, derive both views from the same rows. This chart summarizes the entire input slice. If the chart should follow grid filters, apply shared filters upstream.

```rust
use crate::components::{
    bar_chart::bar_chart, chart::ChartSeries, data_grid::data_grid,
};
use topcoat::{router::parse_query_params, view::view};
use crate::components::topcoat_grid::{Column, Grid};
use std::collections::HashMap;

let rows = [2_u32, 10, 6];
let columns = [Column::<u32>::new("units", "Units",
    |n| n.to_string(), |a, b| a.cmp(b))];
let params = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
let grid = Grid::from_query(&rows, &columns, &params, 10, None);
view! {
    bar_chart(label: "Daily units", category_header: "Day",
        categories: vec!["Mon".into(), "Tue".into(), "Wed".into()],
        series: vec![ChartSeries::new("Units", rows.map(f64::from))])
    data_grid(label: String::from("Units"), grid: grid)
}
```
