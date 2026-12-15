---
name: topcoat-artifacts
description: Inspect, compare and download versioned text artifacts in Rust applications using topcoat-artifacts and Topcoat.
---

# topcoat-artifacts

Use Artifacts::new with version names and plain text. Render untrusted text as text only. The comparison shows changes against the previous version.

## Add the component

This example targets topcoat-artifacts 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-artifacts
topcoat ui add artifact_viewer --registry topcoat-artifacts
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_artifacts::CSS` as a stylesheet and `topcoat_artifacts::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::artifact_viewer::artifact_viewer;
use topcoat_artifacts::*;
let data = Artifacts::new(&[("Draft 1","New chart types are available."),("Draft 2","Explore three new chart types.\nStart with the weekly dashboard.")],1).unwrap();
view! {
    artifact_viewer(data: data)
}
```

## Check the integration

Select a different revision, compare its text and verify the downloaded file.

[Documentation and demo](https://rustblocks.dev/artifacts) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-artifacts)
