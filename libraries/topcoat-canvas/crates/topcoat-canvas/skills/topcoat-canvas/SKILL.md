---
name: topcoat-canvas
description: Draw freehand paths and shapes with undo, redo and PNG export in Rust applications using topcoat-canvas and Topcoat.
---

# topcoat-canvas

Surface dimensions are in pixels, up to 4096 per side. Pointer positions scale to the backing canvas. Listen for canvaschange with the stroke count. Use canvasexport for the PNG data URL. Drawings remain in memory.

## Add the component

This example targets topcoat-canvas 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-canvas
topcoat ui add drawing_canvas --registry topcoat-canvas
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_canvas::CSS` as a stylesheet and `topcoat_canvas::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::drawing_canvas::drawing_canvas;
use topcoat_canvas::Surface;
let surface=Surface::new(1200,480).unwrap();
view! {
    drawing_canvas(data: surface)
}
```

## Check the integration

Draw at two display sizes, undo and redo a stroke, clear, then confirm PNG dimensions.

[Documentation and demo](https://rustblocks.dev/canvas) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-canvas)
