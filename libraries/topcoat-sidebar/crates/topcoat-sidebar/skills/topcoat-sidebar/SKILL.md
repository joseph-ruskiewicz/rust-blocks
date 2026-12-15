---
name: topcoat-sidebar
description: Navigate workspace sections with a collapsible sidebar in Rust applications using topcoat-sidebar and Topcoat.
---

# topcoat-sidebar

Pass labels and panel descriptions to Sidebar::new. Listen for sectionchange on the root to connect selection to a router.

## Add the component

This example targets topcoat-sidebar 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-sidebar
topcoat ui add side_nav --registry topcoat-sidebar
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_sidebar::CSS` as a stylesheet and `topcoat_sidebar::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::side_nav::side_nav;
use topcoat_sidebar::*;
let data = Sidebar::new(&[("Overview","12 projects in progress"),("Inbox","3 requests need a reply"),("Reports","Weekly summary ready")],0).unwrap();
view! {
    side_nav(data: data)
}
```

## Check the integration

Check the selected item survives collapse and keyboard focus stays visible.

[Documentation and demo](https://rustblocks.dev/sidebar) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-sidebar)
