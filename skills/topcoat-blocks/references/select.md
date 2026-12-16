---
description: Search grouped options and select one or more tags in Rust applications using topcoat-select and Topcoat.
---

# topcoat-select

Set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.

## Add the component

```sh
topcoat-blocks add search_select
```

Serve `crate::components::topcoat_select::CSS` as a stylesheet and `crate::components::topcoat_select::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::search_select::search_select;
use crate::components::topcoat_select::Choices;
let mut choices=Choices::new(true);
choices.add("Serif","Georgia");
view! {
    search_select(data: choices)
}
```

## Check the integration

Try typing, arrow keys, Enter, Escape, removing a chip and replacing options asynchronously.

[Documentation and demo](https://topcoat-blocks.dev/select) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-select)
