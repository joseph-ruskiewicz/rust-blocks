# Topcoat Tree

Searchable, editable trees with drag and drop.

[Live demo and documentation](https://rustblocks.dev/tree)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add file_tree
```

Import `crate::components::file_tree::file_tree`. Serve `crate::components::topcoat_tree::CSS` as a stylesheet and `crate::components::topcoat_tree::JS` as a deferred script. See the [demo routes](site/src/tree.rs).

```rust
use crate::components::topcoat_tree::{Tree, Node};

let tree = Tree::new(vec![
    Node::folder(1, None, "src"),
    Node::file(2, Some(1), "main.rs")
]).unwrap();

// Inside view!
file_tree(label: String::from("Project"), tree: tree)
```

Focus a row and use the arrows to navigate. Space selects, F2 renames, and Alt + up or down reorders siblings. Drop on a folder to move inside or on a row edge to reorder. A treeopen event carries the file ID. treechange supplies ordered nodes and treeselect supplies checked IDs. Use render_icon for custom Rust icons. The demo loads file content on first open and keeps edits in memory until reload.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39441 cargo run --locked
```

Open http://127.0.0.1:39441/tree. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-tree/registry/components. From site run `topcoat ui add file_tree --registry topcoat-tree --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.
