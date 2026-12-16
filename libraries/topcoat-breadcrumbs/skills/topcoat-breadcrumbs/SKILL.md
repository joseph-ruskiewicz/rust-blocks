---
name: topcoat-breadcrumbs
description: Collapse long breadcrumb trails and navigate to ancestors in Rust applications using topcoat-breadcrumbs and Topcoat.
---

# topcoat-breadcrumbs

Use Trail::new for ordered labels. The current position emits trailchange. Map the index to application routes inside your own handler.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add breadcrumb_trail
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_breadcrumbs::CSS` as a stylesheet and `crate::components::topcoat_breadcrumbs::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::breadcrumb_trail::breadcrumb_trail;
use crate::components::topcoat_breadcrumbs::*;
let data = Trail::new(&["Home","Studio","Design","Brand","Logos"]).unwrap();
view! {
    breadcrumb_trail(data: data)
}
```

## Check the integration

Check expansion and moving back to an earlier level.

[Documentation and demo](https://rustblocks.dev/breadcrumbs) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-breadcrumbs)
