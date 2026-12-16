# Topcoat Tree

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Searchable, editable trees with drag and drop.

[Live demo and documentation](https://topcoat-blocks.dev/tree)

[![Topcoat Tree demo](../../docs/screenshots/tree.jpg)](https://topcoat-blocks.dev/tree)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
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

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p tree-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/tree.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
