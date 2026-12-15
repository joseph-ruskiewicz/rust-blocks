# Publishing desk

[Live demo](https://rustblocks.dev/publishing-desk) · [Rust Blocks](https://rustblocks.dev/)

Read an article, walk through a presentation and sketch a visual for the selected slide.

Use Rust 1.99 or newer. Run from the extracted folder.

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/publisher. Edit site/src/publisher.rs for the layout and initial values, site/src/publisher.js for event handling, and site/src/publisher.css for styling.

The outline maps to slides by heading index. Update both the article and deck in publisher.rs when adapting the template. Attached drawings are snapshots stored in memory. Speaker notes are included in the page source. Keep sensitive material out of public decks.

The template uses three standalone crates. To add the same components to a new Topcoat project using the combined registry, run

```sh
cargo add rust-blocks --features markdown,slides,canvas
topcoat ui add markdown_reader slide_deck drawing_canvas --registry rust-blocks
```

Use the corresponding rust_blocks modules in place of standalone crate imports.
