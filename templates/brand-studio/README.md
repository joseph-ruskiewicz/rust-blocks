# Brand studio

[Live demo](https://rustblocks.dev/brand-studio) · [Rust Blocks](https://rustblocks.dev/)

Pick a typeface and palette, preview a scheduled theme and export CSS or JSON.

Use Rust 1.99 or newer. Run from the extracted folder.

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/studio. Edit site/src/studio.rs for the layout and initial values, site/src/studio.js for event handling, and site/src/studio.css for styling.

Select a font and edit ink and paper to see the preview. Contrast covers solid endpoints. Scheduling takes a snapshot of the current theme and applies it in this open tab at the selected local time. A date range restores the preceding theme at the end. Closing or refreshing clears pending work. Exported themes contain the palette, gradient and typography, not the timer.

The template uses three standalone crates. To add the same components to a new Topcoat project using the combined registry, run

```sh
cargo add rust-blocks --features select,datepicker,color
topcoat ui add search_select date_picker color_picker --registry rust-blocks
```

Use the corresponding rust_blocks modules in place of standalone crate imports.
