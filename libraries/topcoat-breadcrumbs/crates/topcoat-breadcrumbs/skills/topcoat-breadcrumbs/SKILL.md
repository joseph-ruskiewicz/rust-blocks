---
name: topcoat-breadcrumbs
description: Collapse long breadcrumb trails and navigate to ancestors in Rust applications using topcoat-breadcrumbs and Topcoat.
---

# topcoat-breadcrumbs

Use Trail::new for ordered labels. The current position emits trailchange. Map the index to application routes inside your own handler.

## Add the component

This example targets topcoat-breadcrumbs 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-breadcrumbs
topcoat ui add breadcrumb_trail --registry topcoat-breadcrumbs
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_breadcrumbs::CSS` as a stylesheet and `topcoat_breadcrumbs::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::breadcrumb_trail::breadcrumb_trail;
use topcoat_breadcrumbs::*;
let data = Trail::new(&["Home","Studio","Design","Brand","Logos"]).unwrap();
view! {
    breadcrumb_trail(data: data)
}
```

## Check the integration

Check expansion and moving back to an earlier level.

[Documentation and demo](https://rustblocks.dev/breadcrumbs) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-breadcrumbs)
