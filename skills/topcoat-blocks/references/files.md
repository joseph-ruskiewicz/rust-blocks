---
description: Build or debug virtual file browsers with breadcrumbs, moves and previews in Rust apps using topcoat-files and Topcoat.
---

# topcoat-files

Use fileopen detail.id as the key across filemove events. IDs follow initial entry order. Dispatch fileupdate with {id, text} to .tfm to refresh a preview. Persist virtual moves in the app if needed.

## Add the component

```sh
topcoat-blocks add file_browser
```

Serve `crate::components::topcoat_files::CSS` as a stylesheet and `crate::components::topcoat_files::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::file_browser::file_browser;
use crate::components::topcoat_files::{Entry, Explorer};

let files = Explorer::new(vec![
    Entry::folder("src"),
    Entry::file("src/main.rs", "fn main() {}"),
]).unwrap();

view! {
    file_browser(title: String::from("Files"), explorer: files)
}
```

## Check the integration

Move a file between folders and update it by ID. Check the new path and preview, then exercise filereset.

[Documentation and demo](https://topcoat-blocks.dev/files) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-files)
