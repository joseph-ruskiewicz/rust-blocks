---
description: Browse nested JSON, search values and copy JSON Pointer paths in Rust applications using topcoat-inspector and Topcoat.
---

# topcoat-inspector

Supply a JSON string or dispatch inspectdata with a JSON-compatible value. The demo limits input to 200000 characters and previews up to 2000 nodes at 50 levels. Listen for inspectselect with path and value.

## Add the component

```sh
topcoat-blocks add json_inspector
```

Serve `crate::components::topcoat_inspector::CSS` as a stylesheet and `crate::components::topcoat_inspector::JS` as a deferred script. Load both once per page.

## Page example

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

[Documentation and demo](https://topcoat-blocks.dev/inspector) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-inspector)
