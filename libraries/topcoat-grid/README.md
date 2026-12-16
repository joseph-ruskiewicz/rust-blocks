# topcoat-grid

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

[Documentation and live demo](https://topcoat-blocks.dev/grid) · [Rust API](https://topcoat-blocks.dev/grid#api)

Server-rendered tables for Topcoat. Search across displayed values, sort by typed
Rust fields and page through results using ordinary GET forms. No JavaScript required.

[![Topcoat Grid demo](../../docs/screenshots/grid.jpg)](https://topcoat-blocks.dev/grid)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add data_grid
```

Use the [demo handler](site/src/grid.rs) as a starting point. Each column has a
unique key, a heading, a display function and a comparator. The comparator works
on the original rows so formatting numbers doesn't change their order.


## Interactive tables

Pass the request's decoded query map to `Grid::from_query`. The component uses
one GET form. Apply submits search and filter changes, and a column heading
submits a sort. Both start on page one. Other query parameters aren't preserved.

- Call `.faceted()` on a column to offer an exact match dropdown. Options come
  from nonempty displayed values. Multiple filters combine with AND.
- Open Columns and choose Update columns. The first column stays visible.
  Search and filters include hidden fields. Hiding a sorted column drops its sort.
- Supply a stable unique row ID function to enable selection. Check rows and
  choose Update selection, or use Select page. Navigation also submits checked
  rows. Grid.selected includes selected IDs outside the current page and filters.
  IDs appear in the URL, so use short, non-sensitive values.
- Pass `render_cell` to turn a column key and display value into a Topcoat
  `Child`. The demo uses badges and meters. Sorting still compares typed rows.

Try `/?filter_plan=Pro&sort=-seats&pick_Atlas=1`. Query keys include
`q`, `sort`, `order` (new sort), `page`, `filter_<key>`, `columns`,
`show_<key>`, `pick_<id>`, `pick_page`, `clear` and `deselect`.

## Scope

The grid works with an in-memory slice. Filter rows for access
before building the grid. Recheck permissions before any action on selected IDs. Search formats values across the dataset on each request.
Cells render escaped text by default. This first version supports one grid per page.

Run `cargo test --locked -p grid-demo` for the core tests.

## Live updates and resizing

Serve `crate::components::topcoat_grid::GRID_JS` as JavaScript and load it with a deferred script
tag. See [the live updates guide](https://topcoat-blocks.dev/grid#live) for a complete example. Search waits
220 ms after typing. Form actions fetch the current route and replace just the
grid, or the surrounding `data-grid-region` if present. Widths survive updates
until reload. Drag a header divider or focus it and press Left or Right.

## CSV download

Set `export_url` to a GET route and call `Grid::export_csv(rows, columns, &params)`
with the same authorized rows and query map as the page. Send the result as
a text/csv attachment. This exports all filtered rows in sort order with only
visible columns. Selection and page size do not affect the download.
The export is built in memory and prefixes formula-like text with an apostrophe.


## Run the demo

The demo imports the Rust files in [components/](components/) and [helpers/](helpers/) directly. The grid script lives in [assets/](assets/).

Use Rust 1.99+ and the Topcoat CLI (0.12.x).

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39310 cargo run
```

Open http://127.0.0.1:39310/grid?q=pro&sort=-seats to see Pro teams ranked by seat count.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/grid.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
