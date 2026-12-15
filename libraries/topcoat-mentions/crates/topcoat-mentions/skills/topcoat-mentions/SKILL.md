---
name: topcoat-mentions
description: Complete handles inside a message with keyboard suggestions in Rust applications using topcoat-mentions and Topcoat.
---

# topcoat-mentions

Supply unique handles without the leading at sign. Listen for the mention event. Resolve permissions and notification recipients in your application.

## Add the component

This example targets topcoat-mentions 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-mentions
topcoat ui add mention_input --registry topcoat-mentions
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_mentions::CSS` as a stylesheet and `topcoat_mentions::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::mention_input::mention_input;
use topcoat_mentions::*;
let data = Directory::new(&["alex","alina","casey","morgan","sam"]);
view! {
    mention_input(data: data)
}
```

## Check the integration

Check insertion in the middle of text, Escape and arrow navigation.

[Documentation and demo](https://rustblocks.dev/mentions) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-mentions)
