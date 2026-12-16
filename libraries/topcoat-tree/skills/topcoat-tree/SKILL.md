---
name: topcoat-tree
description: Build or debug hierarchical file trees with search, selection and reordering in Rust apps using topcoat-tree and Topcoat.
---

# topcoat-tree

Use stable node IDs and folder parent IDs. Load content on treeopen, save ordered nodes on treechange and track checked IDs on treeselect. Use topcoat-files for breadcrumb browsing and previews.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add file_tree
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_tree::CSS` as a stylesheet and `crate::components::topcoat_tree::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::file_tree::file_tree;
use crate::components::topcoat_tree::{Tree, Node};

let tree = Tree::new(vec![
    Node::folder(1, None, "src"),
    Node::file(2, Some(1), "main.rs")
]).unwrap();

view! {
    file_tree(label: String::from("Project"), tree: tree)
}
```

## Check the integration

Rename with F2, reorder siblings and move a file into a folder. Verify selection follows the ID.

[Documentation and demo](https://rustblocks.dev/tree) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tree)
