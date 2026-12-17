---
description: Choose values, run dropdown actions or search grouped options in Rust applications using topcoat-select and Topcoat.
---

# topcoat-select

Use select for a native form field, dropdown for actions and search_select for searchable tags.

## Add the component

```sh
# Select and Dropdown require the GitHub build.
cargo install --git https://github.com/joseph-ruskiewicz/topcoat-blocks topcoat-blocks-cli --locked
topcoat-blocks add select dropdown search_select
```

Serve `crate::components::topcoat_select::CSS` as a stylesheet and `crate::components::topcoat_select::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::{dropdown::dropdown, select::select, search_select::search_select};
use crate::components::topcoat_select::Choices;

let mut choices = Choices::new(true);
choices.add("Serif", "Georgia");
view! {
    select(label: "Weight".to_string(), name: "weight".to_string(),
        selected: "400".to_string(),
        options: vec![("400".into(), "Regular".into()), ("700".into(), "Bold".into())])
    dropdown(label: "Actions".to_string(),
        actions: vec![("reset".into(), "Reset weight".into())])
    search_select(data: choices)
}
```

Use native option children for dynamic choices and forward attributes such as `required` or `aria-label` through `attrs`. If you omit `label`, supply an accessible name or an enclosing label.

Select submits the chosen value under its name and emits the native change event. Dropdown emits dropdownaction with the action ID in event.detail. Use the arrow keys to navigate and Escape to close. For search_select, set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.

## Check the integration

Try typing, arrow keys, Enter, Escape, removing a chip and replacing options asynchronously.

[Documentation and demo](https://topcoat-blocks.dev/select) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-select)
