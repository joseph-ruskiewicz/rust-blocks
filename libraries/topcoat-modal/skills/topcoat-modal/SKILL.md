---
name: topcoat-modal
description: Confirm or cancel an action in a native modal dialog in Rust applications using topcoat-modal and Topcoat.
---

# topcoat-modal

Build a Modal with a trigger, heading, body and action. Handle modalchange events with the result. Keep the native dialog focus behavior.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add confirm_modal
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_modal::CSS` as a stylesheet and `crate::components::topcoat_modal::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::confirm_modal::confirm_modal;
use crate::components::topcoat_modal::*;
let data = Modal::new("Review changes","Publish this draft?","The demo only records your selection.","Publish").unwrap();
view! {
    confirm_modal(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://rustblocks.dev/modal) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-modal)
