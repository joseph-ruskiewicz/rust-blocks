---
name: topcoat-mentions
description: Complete handles inside a message with keyboard suggestions in Rust applications using topcoat-mentions and Topcoat.
---

# topcoat-mentions

Supply unique handles without the leading at sign. Listen for the mention event. Resolve permissions and notification recipients in your application.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add mention_input
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_mentions::CSS` as a stylesheet and `crate::components::topcoat_mentions::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::mention_input::mention_input;
use crate::components::topcoat_mentions::*;
let data = Directory::new(&["alex","alina","casey","morgan","sam"]);
view! {
    mention_input(data: data)
}
```

## Check the integration

Check insertion in the middle of text, Escape and arrow navigation.

[Documentation and demo](https://rustblocks.dev/mentions) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-mentions)
