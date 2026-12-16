---
name: topcoat-grid
description: Build or debug server-rendered tables with sorting, facets, pagination and CSV downloads in Rust apps using topcoat-grid and Topcoat.
---

# topcoat-grid

Build columns with unique keys and compare typed fields before formatting. Pass decoded GET parameters to Grid::from_query. Scope rows before search, including hidden fields. Use stable public IDs and recheck permissions for selected rows.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add data_grid
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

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

[Documentation and demo](https://rustblocks.dev/grid) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-grid)
