---
name: topcoat-modal
description: Confirm or cancel an action in a native modal dialog in Rust applications using topcoat-modal and Topcoat.
---

# topcoat-modal

Build a Modal with a trigger, heading, body and action. Handle modalchange events with the result. Keep the native dialog focus behavior.

## Add the component

This example targets topcoat-modal 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-modal
topcoat ui add confirm_modal --registry topcoat-modal
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_modal::CSS` as a stylesheet and `topcoat_modal::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::confirm_modal::confirm_modal;
use topcoat_modal::*;
let data = Modal::new("Review changes","Publish this draft?","The demo only records your selection.","Publish").unwrap();
view! {
    confirm_modal(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://rustblocks.dev/modal) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-modal)
