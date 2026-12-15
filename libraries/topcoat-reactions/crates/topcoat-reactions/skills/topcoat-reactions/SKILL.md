---
name: topcoat-reactions
description: Toggle named reactions and update counts for one viewer in Rust applications using topcoat-reactions and Topcoat.
---

# topcoat-reactions

Pass counts that include the current viewer. Persist reactionchange events by index with an authenticated user ID in your app.

## Add the component

This example targets topcoat-reactions 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-reactions
topcoat ui add reaction_bar --registry topcoat-reactions
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_reactions::CSS` as a stylesheet and `topcoat_reactions::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::reaction_bar::reaction_bar;
use topcoat_reactions::*;
let data = Reactions{counts:vec![("Like".into(),8,false),("Celebrate".into(),3,true),("Helpful".into(),0,false)]};
view! {
    reaction_bar(data: data)
}
```

## Check the integration

Check removal, toggling twice and independent counters.

[Documentation and demo](https://rustblocks.dev/reactions) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-reactions)
