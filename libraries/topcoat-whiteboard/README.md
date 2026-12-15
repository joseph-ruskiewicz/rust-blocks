# Topcoat Whiteboard

Sketch, annotate and arrange notes on a zoomable canvas.

[Live demo and documentation](https://rustblocks.dev/whiteboard)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add drawing_board
```

Import `crate::components::drawing_board::drawing_board`. Serve `crate::components::topcoat_whiteboard::CSS` as a stylesheet and `crate::components::topcoat_whiteboard::JS` as a deferred script. See the [demo routes](site/src/whiteboard.rs).

```rust
use crate::components::topcoat_whiteboard::Board;
let board = Board::default().note(40, 30, "First sketch");
// Inside view!
drawing_board(data: board)
```

Pan across the board, draw with a pointer and double-click notes to edit them. Undo and redo preserve the viewport. Export the drawing as SVG or listen for boardchange to persist the items.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39512 cargo run --locked
```

Open http://127.0.0.1:39512/whiteboard. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-whiteboard/registry/components. From site run `topcoat ui add drawing_board --registry topcoat-whiteboard --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Agent skill](skills/topcoat-whiteboard/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-whiteboard.zip)
