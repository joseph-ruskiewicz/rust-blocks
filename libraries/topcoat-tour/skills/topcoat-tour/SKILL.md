---
name: topcoat-tour
description: Build or debug guided product tours with keyboard navigation in Rust apps using topcoat-tour and Topcoat.
---

# topcoat-tour

Target element IDs without #. Mount the launcher alongside its targets. Use tourchange detail.state to distinguish step, skipped and finished before marking onboarding complete.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add guided_tour
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_tour::CSS` as a stylesheet and `crate::components::topcoat_tour::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::guided_tour::guided_tour;
use crate::components::topcoat_tour::{Step, Tour};

let steps = Tour::new(vec![
    Step::new("draft", "Your draft", "Edit this text."),
]).unwrap();

view! {
    <textarea id="draft"></textarea>
    guided_tour(label: String::from("Start tour"), tour: steps)
}
```

## Check the integration

Hide a target and advance with the arrow keys. Press Escape and check focus returns to the launcher.

[Documentation and demo](https://rustblocks.dev/tour) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tour)
