---
name: topcoat-sidebar
description: Navigate workspace sections with a collapsible sidebar in Rust applications using topcoat-sidebar and Topcoat.
---

# topcoat-sidebar

Pass labels and panel descriptions to Sidebar::new. Listen for sectionchange on the root to connect selection to a router.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add side_nav
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_sidebar::CSS` as a stylesheet and `crate::components::topcoat_sidebar::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::side_nav::side_nav;
use crate::components::topcoat_sidebar::*;
let data = Sidebar::new(&[("Overview","12 projects in progress"),("Inbox","3 requests need a reply"),("Reports","Weekly summary ready")],0).unwrap();
view! {
    side_nav(data: data)
}
```

## Check the integration

Check the selected item survives collapse and keyboard focus stays visible.

[Documentation and demo](https://rustblocks.dev/sidebar) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-sidebar)
