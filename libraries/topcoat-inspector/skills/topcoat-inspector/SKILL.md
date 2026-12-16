---
name: topcoat-inspector
description: Browse nested JSON, search values and copy JSON Pointer paths in Rust applications using topcoat-inspector and Topcoat.
---

# topcoat-inspector

Supply a JSON string or dispatch inspectdata with a JSON-compatible value. The demo limits input to 200000 characters and previews up to 2000 nodes at 50 levels. Listen for inspectselect with path and value.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add json_inspector
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_inspector::CSS` as a stylesheet and `crate::components::topcoat_inspector::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::json_inspector::json_inspector;
use crate::components::topcoat_inspector::Document;
let document=Document::new(r#"{"team":"Harbor"}"#);
view! {
    json_inspector(data: document)
}
```

## Check the integration

Check invalid JSON, escaped paths, arrays, null and a document containing HTML-like strings.

[Documentation and demo](https://rustblocks.dev/inspector) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-inspector)
