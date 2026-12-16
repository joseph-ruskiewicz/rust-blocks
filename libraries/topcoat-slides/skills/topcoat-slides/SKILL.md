---
name: topcoat-slides
description: Present slides with keyboard controls, speaker notes and fullscreen mode in Rust applications using topcoat-slides and Topcoat.
---

# topcoat-slides

Use Deck and add a title, body and private presenter reminder for each slide. Notes are part of the delivered page and are visible to anyone with access. Dispatch slidego with a zero-based index and listen for slidechange.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add slide_deck
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_slides::CSS` as a stylesheet and `crate::components::topcoat_slides::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::slide_deck::slide_deck;
use crate::components::topcoat_slides::Deck;
let mut deck=Deck::default();
deck.add("Field notes","A coastal guide","Introduce the team.");
view! {
    slide_deck(data: deck)
}
```

## Check the integration

Check empty and single-slide decks, arrow keys, end controls and note visibility when presenting.

[Documentation and demo](https://rustblocks.dev/slides) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-slides)
