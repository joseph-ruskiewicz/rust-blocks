---
name: topcoat-kanban
description: Build or debug kanban boards, card moves and column limits in Rust apps using topcoat-kanban and Topcoat.
---

# topcoat-kanban

Map boardchange detail.columns string IDs back to model IDs. Apply move_card with zero-based destination column and index. Reconcile rejected moves with the last accepted board.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add kanban_board
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_kanban::CSS` as a stylesheet and `crate::components::topcoat_kanban::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::kanban_board::kanban_board;
use crate::components::topcoat_kanban::{Board, Column, Card};

let mut board = Board::new(vec![
    Column::new("Ready", vec![
        Card::new(1, "Review copy", "Docs", "Alex")
    ]),
    Column::new("Doing", vec![]).limit(2)
]).unwrap();
board.move_card(1, 1, 0).unwrap();

view! {
    kanban_board(title: String::from("Launch"), board: board)
}
```

## Check the integration

Move into a full column and verify the original order stays intact. Reload after a permitted reorder.

[Documentation and demo](https://rustblocks.dev/kanban) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-kanban)
