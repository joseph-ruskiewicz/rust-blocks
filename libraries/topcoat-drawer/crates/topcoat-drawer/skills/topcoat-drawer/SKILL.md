---
name: topcoat-drawer
description: Open a side panel for contextual details and actions in Rust applications using topcoat-drawer and Topcoat.
---

# topcoat-drawer

Build a Drawer with a trigger, heading, body and action. Handle drawerchange events with the result. Keep the native dialog focus behavior.

## Add the component

This example targets topcoat-drawer 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-drawer
topcoat ui add side_drawer --registry topcoat-drawer
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_drawer::CSS` as a stylesheet and `topcoat_drawer::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::side_drawer::side_drawer;
use topcoat_drawer::*;
let data = Drawer::new("View shipment","Shipment 1842","In transit. Your parcel is due on Friday.","Acknowledge").unwrap();
view! {
    side_drawer(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://rustblocks.dev/drawer) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-drawer)
