---
name: topcoat-query
description: Filter and sort local data with a visual query builder in Rust applications using topcoat-query and Topcoat.
---

# topcoat-query

Dispatch querydata with a nonempty array of flat records. Listen for queryresult with the filtered records. Numeric comparisons ignore blank and nonnumeric cells. This component never executes SQL.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add query_builder
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_query::CSS` as a stylesheet and `crate::components::topcoat_query::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::query_builder::query_builder;
use crate::components::topcoat_query::Table;
let mut table=Table::new(&["Team","Visits"]);
table.push(&["Oak","630"]);
view! {
    query_builder(data: table)
}
```

## Check the integration

Verify text search, numeric comparison, sorting, reset and replacing the source data.

[Documentation and demo](https://rustblocks.dev/query) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-query)
