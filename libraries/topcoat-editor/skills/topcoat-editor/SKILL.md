---
name: topcoat-editor
description: Build or debug Markdown editing and server-rendered previews in Rust apps using topcoat-editor and Topcoat.
---

# topcoat-editor

POST plain Markdown to the preview endpoint and return render(source) as UTF-8 text. Persist editorchange detail.source separately from the preview.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add markdown_editor
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_editor::CSS` as a stylesheet and `crate::components::topcoat_editor::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::markdown_editor::markdown_editor;
use crate::components::topcoat_editor::render;
let html = render("# First draft");

view! {
    markdown_editor(
        label: String::from("Notes"),
        source: String::from("# First draft"),
        endpoint: String::from("/preview")
    )
}
```

## Check the integration

Preview raw HTML and an image. Expect literal markup and image alt text. Reopen the saved Markdown and check the original source.

[Documentation and demo](https://rustblocks.dev/editor) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-editor)
