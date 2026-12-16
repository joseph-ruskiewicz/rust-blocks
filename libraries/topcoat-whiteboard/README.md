# Topcoat Whiteboard

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Sketch, annotate and arrange notes on a zoomable canvas.

[Live demo and documentation](https://topcoat-blocks.dev/whiteboard)

[![Topcoat Whiteboard demo](../../docs/screenshots/whiteboard.jpg)](https://topcoat-blocks.dev/whiteboard)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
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

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p whiteboard-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/whiteboard.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
