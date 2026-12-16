---
name: topcoat-inspector
description: Browse nested JSON, search values and copy JSON Pointer paths in Rust applications using topcoat-inspector and Topcoat.
---

# topcoat-inspector

Supply a JSON string or dispatch inspectdata with a JSON-compatible value. The demo limits input to 200000 characters and previews up to 2000 nodes at 50 levels. Listen for inspectselect with path and value.

## Add the component

This example targets topcoat-inspector 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-inspector
topcoat ui add json_inspector --registry topcoat-inspector
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_inspector::CSS` as a stylesheet and `topcoat_inspector::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::json_inspector::json_inspector;
use topcoat_inspector::Document;
let document=Document::new(r#"{"team":"Harbor"}"#);
view! {
    json_inspector(data: document)
}
```

## Check the integration

Check invalid JSON, escaped paths, arrays, null and a document containing HTML-like strings.

[Documentation and demo](https://rustblocks.dev/inspector) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-inspector)
