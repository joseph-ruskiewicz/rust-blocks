---
description: Generate repeatable datasets with typed columns and JSON export in Rust applications using topcoat-databuilder and Topcoat.
---

# topcoat-databuilder

Use text, number and boolean columns with unique names. The seed determines the sample values. Listen for datasetready with an array of objects. The demo limits output to 500 rows and 12 columns.

## Add the component

```sh
topcoat-blocks add data_builder
```

Serve `crate::components::topcoat_databuilder::CSS` as a stylesheet and `crate::components::topcoat_databuilder::JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/databuilder) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-databuilder)
