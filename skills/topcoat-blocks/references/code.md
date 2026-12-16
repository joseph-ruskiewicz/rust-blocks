---
description: Build or debug source editors with syntax highlighting and literal find and replace in Rust apps using topcoat-code and Topcoat.
---

# topcoat-code

Store codechange detail.text against the open file before dispatching codeopen to .tce with {name, text}. Use topcoat-editor for Markdown previews.

## Add the component

```sh
topcoat-blocks add code_editor
```

Serve `crate::components::topcoat_code::CSS` as a stylesheet and `crate::components::topcoat_code::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::code_editor::code_editor;
use crate::components::topcoat_code::Document;

let doc = Document::new("main.rs", "fn main() {}");

view! {
    code_editor(document: doc)
}
```

## Check the integration

Switch between two files and reopen the first. Verify edits survive and case-sensitive search finds only the intended matches.

[Documentation and demo](https://topcoat-blocks.dev/code) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-code)
