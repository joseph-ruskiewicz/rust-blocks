---
name: topcoat-databuilder
description: Generate repeatable datasets with typed columns and JSON export in Rust applications using topcoat-databuilder and Topcoat.
---

# topcoat-databuilder

Use text, number and boolean columns with unique names. The seed determines the sample values. Listen for datasetready with an array of objects. The demo limits output to 500 rows and 12 columns.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add data_builder
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_databuilder::CSS` as a stylesheet and `crate::components::topcoat_databuilder::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::data_builder::data_builder;
use crate::components::topcoat_databuilder::{Dataset,FieldType};
let mut data=Dataset::default();
data.add("Visits",FieldType::Number);
view! {
    data_builder(data: data)
}
```

## Check the integration

Test duplicate names, zero rows, deterministic results, adding a column, removing it and exporting JSON.

[Documentation and demo](https://rustblocks.dev/databuilder) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-databuilder)
