---
name: topcoat-canvas
description: Draw freehand paths and shapes with undo, redo and PNG export in Rust applications using topcoat-canvas and Topcoat.
---

# topcoat-canvas

Surface dimensions are in pixels, up to 4096 per side. Pointer positions scale to the backing canvas. Listen for canvaschange with the stroke count. Use canvasexport for the PNG data URL. Drawings remain in memory.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add drawing_canvas
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_canvas::CSS` as a stylesheet and `crate::components::topcoat_canvas::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::drawing_canvas::drawing_canvas;
use crate::components::topcoat_canvas::Surface;
let surface=Surface::new(1200,480).unwrap();
view! {
    drawing_canvas(data: surface)
}
```

## Check the integration

Draw at two display sizes, undo and redo a stroke, clear, then confirm PNG dimensions.

[Documentation and demo](https://rustblocks.dev/canvas) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-canvas)
