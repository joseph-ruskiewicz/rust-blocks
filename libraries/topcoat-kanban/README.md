# Topcoat Kanban

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Project boards with card ordering and work limits.

[Live demo and documentation](https://topcoat-blocks.dev/kanban)

[![Topcoat Kanban demo](../../docs/screenshots/kanban.jpg)](https://topcoat-blocks.dev/kanban)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add kanban_board
```

Import `crate::components::kanban_board::kanban_board`. Load `crate::components::topcoat_kanban::CSS` as a stylesheet and `crate::components::topcoat_kanban::JS` as a deferred script. See the [example routes](site/src/kanban.rs).

```rust
use crate::components::topcoat_kanban::{Board, Column, Card};

let mut board = Board::new(vec![
    Column::new("Ready", vec![
        Card::new(1, "Review copy", "Docs", "Alex")
    ]),
    Column::new("Doing", vec![]).limit(2)
]).unwrap();
board.move_card(1, 1, 0).unwrap();

// Inside view!
kanban_board(title: String::from("Launch"), board: board)
```

Listen for boardchange on the board. event.detail.columns contains ordered cards with string IDs. For server-side moves, call move_card(id, column, index) with zero-based destination indices. Failed moves leave the original board intact. Reloading resets this demo.


## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p kanban-demo`. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium. Set PLAYWRIGHT_PATH and CHROMIUM if the module or executable lives outside its standard location.

MIT licensed.


## Run the demo

Use the Topcoat 0.12 CLI and a current stable Rust compiler.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39432 cargo run --locked
```

Open http://127.0.0.1:39432/kanban. Add ?embed=1 for the demo without navigation or docs.

Use drag and drop or Alt plus the arrow keys to move a focused card. Open a card to edit the title, label, owner or column. The dialog also works on touchscreens. The board enforces work limits when adding or moving cards.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/kanban.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
