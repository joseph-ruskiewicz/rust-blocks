# Traffic monitor

[Live demo](https://topcoat-blocks.dev/traffic-monitor) · [Topcoat Blocks](https://topcoat-blocks.dev/)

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

In another Topcoat UI app, install these components with the Topcoat Blocks CLI.

```sh
topcoat-blocks add heat_map radial_gauge spark_line
```
