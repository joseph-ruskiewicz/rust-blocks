---
name: topcoat-tabs
description: Switch accessible panels with arrow keys and Home or End in Rust applications using topcoat-tabs and Topcoat.
---

# topcoat-tabs

Use Tabs::new with label and content pairs. Arrow keys activate the adjacent tab. Listen for tabchange to sync the selected index.

## Add the component

This example targets topcoat-tabs 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-tabs
topcoat ui add tab_group --registry topcoat-tabs
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_tabs::CSS` as a stylesheet and `topcoat_tabs::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::tab_group::tab_group;
use topcoat_tabs::*;
let data = Tabs::new(&[("Summary","Launch the fall collection"),("Tasks","Finish product photography"),("Notes","Review samples on Tuesday")],0).unwrap();
view! {
    tab_group(data: data)
}
```

## Check the integration

Check wrapping focus, a single visible panel and independent tab groups.

[Documentation and demo](https://rustblocks.dev/tabs) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-tabs)
