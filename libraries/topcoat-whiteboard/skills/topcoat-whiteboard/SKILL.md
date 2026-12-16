---
name: topcoat-whiteboard
description: Sketch, annotate and arrange notes on a zoomable canvas in Rust applications using topcoat-whiteboard and Topcoat.
---

# topcoat-whiteboard

Pan across the board, draw with a pointer and double-click notes to edit them. Undo and redo preserve the viewport. Export the drawing as SVG or listen for boardchange to persist the items.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add drawing_board
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_whiteboard::CSS` as a stylesheet and `crate::components::topcoat_whiteboard::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::drawing_board::drawing_board;
use crate::components::topcoat_whiteboard::Board;
let board = Board::default().note(40, 30, "First sketch");
view! {
    drawing_board(data: board)
}
```

## Check the integration

Draw a stroke, move a note, undo and redo. Verify the SVG export and test zoom with a touchpad.

[Documentation and demo](https://rustblocks.dev/whiteboard) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-whiteboard)
