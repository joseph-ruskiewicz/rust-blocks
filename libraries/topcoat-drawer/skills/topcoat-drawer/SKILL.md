---
name: topcoat-drawer
description: Open a side panel for contextual details and actions in Rust applications using topcoat-drawer and Topcoat.
---

# topcoat-drawer

Build a Drawer with a trigger, heading, body and action. Handle drawerchange events with the result. Keep the native dialog focus behavior.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add side_drawer
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_drawer::CSS` as a stylesheet and `crate::components::topcoat_drawer::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::side_drawer::side_drawer;
use crate::components::topcoat_drawer::*;
let data = Drawer::new("View shipment","Shipment 1842","In transit. Your parcel is due on Friday.","Acknowledge").unwrap();
view! {
    side_drawer(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://rustblocks.dev/drawer) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-drawer)
