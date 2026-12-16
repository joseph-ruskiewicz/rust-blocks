---
description: Build or debug nested AND/OR filter builders for tabular data in Rust apps using topcoat-filters and Topcoat.
---

# topcoat-filters

Keep zero-based column indexes aligned with row values. Use Filter::all for AND and Filter::any for OR. Parse JSON.stringify(event.detail.query) from filterschange with Filter::parse and run matches on the server.

## Add the component

```sh
topcoat-blocks add filter_builder
```

Serve `crate::components::topcoat_filters::CSS` as a stylesheet and `crate::components::topcoat_filters::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::filter_builder::filter_builder;
use crate::components::topcoat_filters::{Filter, Op};

let query = Filter::all(vec![
    Filter::rule(1, Op::Above, "10"),
]);
let rows = vec![vec!["Studio".into(), "24".into()]];

view! {
    filter_builder(title: String::from("Teams"),
        columns: vec!["Name".into(), "Seats".into()],
        rows: rows, query: query)
}
```

## Check the integration

Compare server results with detail.count for nested groups. Empty AND matches all, empty OR matches none. Test numeric thresholds with 2 and 10.

[Documentation and demo](https://topcoat-blocks.dev/filters) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-filters)
