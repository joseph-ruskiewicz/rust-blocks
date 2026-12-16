# Fieldwork sales dashboard

Run this Topcoat Blocks starter with Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Visit http://127.0.0.1:4000/dashboard.

Calendar selects up to 90 days of simulated orders. Graph compares daily orders. Metrics compares the most recent days within the selected range. Pivot and Report use sales in whole US dollars. Select a subtotal to see its source records. Print the statement with your browser or select Save as PDF.

Filters explores a segment of the daily ledger. Grid searches and sorts the daily totals. Sheet models a target for each channel. These three tools work independently. Sheet edits reset on navigation.

Replace `sample` and the channel and region assignments in `site/src/dashboard.rs` to connect your data. The dashboard serves the libraries' CSS and JavaScript from its own routes. Edit the components under `site/src/components` and the theme in `site/styles.css`.

[Live dashboard](https://topcoat-blocks.dev/dashboard) · [Topcoat Blocks](https://topcoat-blocks.dev)

MIT licensed.
