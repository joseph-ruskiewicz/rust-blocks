# Traffic monitor

[Live demo](https://rustblocks.dev/traffic-monitor) · [Rust Blocks](https://rustblocks.dev/)

Select a traffic reading to see capacity and the weekly trend for that time of day.

Use Rust 1.99 or newer. Run from the extracted folder.

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/monitor. Edit site/src/monitor.rs for the layout and initial values, site/src/monitor.js for event handling, and site/src/monitor.css for styling.

The sample uses fixed counts and a capacity of 100. The heatmap controls both the gauge and the sparkline. Change the threshold to explore warning states. The gauge slider never overwrites the underlying data.

The template uses three standalone crates. To add the same components to a new Topcoat project using the combined registry, run

```sh
cargo add rust-blocks --features heatmap,gauge,sparkline
topcoat ui add heat_map radial_gauge spark_line --registry rust-blocks
```

Use the corresponding rust_blocks modules in place of standalone crate imports.
