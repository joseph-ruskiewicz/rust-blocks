---
name: topcoat-databuilder
description: Generate repeatable datasets with typed columns and JSON export in Rust applications using topcoat-databuilder and Topcoat.
---

# topcoat-databuilder

Use text, number and boolean columns with unique names. The seed determines the sample values. Listen for datasetready with an array of objects. The demo limits output to 500 rows and 12 columns.

## Add the component

This example targets topcoat-databuilder 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-databuilder
topcoat ui add data_builder --registry topcoat-databuilder
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_databuilder::CSS` as a stylesheet and `topcoat_databuilder::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::data_builder::data_builder;
use topcoat_databuilder::{Dataset,FieldType};
let mut data=Dataset::default();
data.add("Visits",FieldType::Number);
view! {
    data_builder(data: data)
}
```

## Check the integration

Test duplicate names, zero rows, deterministic results, adding a column, removing it and exporting JSON.

[Documentation and demo](https://rustblocks.dev/databuilder) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-databuilder)
