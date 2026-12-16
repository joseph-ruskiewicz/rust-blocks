---
name: topcoat-slides
description: Present slides with keyboard controls, speaker notes and fullscreen mode in Rust applications using topcoat-slides and Topcoat.
---

# topcoat-slides

Use Deck and add a title, body and private presenter reminder for each slide. Notes are part of the delivered page and are visible to anyone with access. Dispatch slidego with a zero-based index and listen for slidechange.

## Add the component

This example targets topcoat-slides 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-slides
topcoat ui add slide_deck --registry topcoat-slides
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_slides::CSS` as a stylesheet and `topcoat_slides::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::slide_deck::slide_deck;
use topcoat_slides::Deck;
let mut deck=Deck::default();
deck.add("Field notes","A coastal guide","Introduce the team.");
view! {
    slide_deck(data: deck)
}
```

## Check the integration

Check empty and single-slide decks, arrow keys, end controls and note visibility when presenting.

[Documentation and demo](https://rustblocks.dev/slides) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-slides)
