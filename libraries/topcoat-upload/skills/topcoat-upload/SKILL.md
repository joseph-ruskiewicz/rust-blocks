---
name: topcoat-upload
description: Build or debug file queues, upload previews and progress in Rust apps using topcoat-upload and Topcoat.
---

# topcoat-upload

Handle one raw same-origin POST per file. Enforce body limits and Policy::check on the server. Authenticate, validate the full format and store the file before returning 2xx. Track uploadchange detail.files.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add file_upload
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_upload::CSS` as a stylesheet and `crate::components::topcoat_upload::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::file_upload::file_upload;
use crate::components::topcoat_upload::{Format, Policy};

let policy = Policy::new(2 * 1024 * 1024, 5,
    vec![Format::Png, Format::Jpeg]).unwrap();

view! {
    file_upload(title: String::from("Images"),
        policy: policy, endpoint: String::from("/receive"))
}
```

## Check the integration

Try an oversized file and a mismatched signature. Check the server rejects both and the queue reports failure.

[Documentation and demo](https://rustblocks.dev/upload) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-upload)
