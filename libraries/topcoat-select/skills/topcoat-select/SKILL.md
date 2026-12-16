---
name: topcoat-select
description: Search grouped options and select one or more tags in Rust applications using topcoat-select and Topcoat.
---

# topcoat-select

Set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add search_select
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_select::CSS` as a stylesheet and `crate::components::topcoat_select::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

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

[Documentation and demo](https://rustblocks.dev/select) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-select)
