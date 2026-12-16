---
name: topcoat-select
description: Search grouped options and select one or more tags in Rust applications using topcoat-select and Topcoat.
---

# topcoat-select

Set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.

## Add the component

This example targets topcoat-select 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-select
topcoat ui add search_select --registry topcoat-select
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_select::CSS` as a stylesheet and `topcoat_select::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::search_select::search_select;
use topcoat_select::Choices;
let mut choices=Choices::new(true);
choices.add("Serif","Georgia");
view! {
    search_select(data: choices)
}
```

## Check the integration

Try typing, arrow keys, Enter, Escape, removing a chip and replacing options asynchronously.

[Documentation and demo](https://rustblocks.dev/select) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-select)
