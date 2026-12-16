---
description: Build or debug hierarchical file trees with search, selection and reordering in Rust apps using topcoat-tree and Topcoat.
---

# topcoat-tree

Use stable node IDs and folder parent IDs. Load content on treeopen, save ordered nodes on treechange and track checked IDs on treeselect. Use topcoat-files for breadcrumb browsing and previews.

## Add the component

```sh
topcoat-blocks add file_tree
```

Serve `crate::components::topcoat_tree::CSS` as a stylesheet and `crate::components::topcoat_tree::JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/tree) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tree)
