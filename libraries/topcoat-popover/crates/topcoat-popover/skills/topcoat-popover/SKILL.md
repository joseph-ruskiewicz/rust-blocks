---
name: topcoat-popover
description: Reveal contextual actions in a dismissible nonmodal popup in Rust applications using topcoat-popover and Topcoat.
---

# topcoat-popover

Build a Popover with a trigger, heading, body and action. Handle popoverchange events with the result. Use a browser with the Popover API.

## Add the component

This example targets topcoat-popover 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-popover
topcoat ui add action_popover --registry topcoat-popover
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_popover::CSS` as a stylesheet and `topcoat_popover::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::action_popover::action_popover;
use topcoat_popover::*;
let data = Popover::new("Show details","Team plan","12 of 15 seats are assigned.","View seats").unwrap();
view! {
    action_popover(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://rustblocks.dev/popover) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-popover)
