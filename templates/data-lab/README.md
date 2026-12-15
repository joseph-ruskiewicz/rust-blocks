# Data lab

[Live demo](https://rustblocks.dev/data-lab) · [Rust Blocks](https://rustblocks.dev/)

Generate typed sample data, filter and sort the records and inspect the resulting JSON.

Use Rust 1.99 or newer. Run from the extracted folder.

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/lab. Edit site/src/lab.rs for the layout and initial values, site/src/lab.js for event handling, and site/src/lab.css for styling.

The builder produces typed rows locally. Query filters them without executing SQL. Export filtered JSON downloads just the visible subset, while Save JSON downloads every generated record. The inspector does not modify the input dataset.

The template uses three standalone crates. To add the same components to a new Topcoat project using the combined registry, run

```sh
cargo add rust-blocks --features databuilder,query,inspector
topcoat ui add data_builder query_builder json_inspector --registry rust-blocks
```

Use the corresponding rust_blocks modules in place of standalone crate imports.
