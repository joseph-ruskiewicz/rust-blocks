# Rust Blocks

A Topcoat app combining topcoat-prompt conversation, message and prompt input components with topcoat-graph charts and a topcoat-grid table. The rows in src/data.rs are simulated. Local keyword matching in static/demo.js switches between the chart views rendered in Rust. No model or user data storage is involved.

Use Rust 1.99 or later and install the CLI with `cargo install topcoat-cli --version 0.12.1 --locked`.

Grid is a private preview. Clone `joseph-ruskiewicz/topcoat-grid` next to this repository before building. Cargo reads the library from `../topcoat-grid/crates/topcoat-grid`.

The Daily metrics example renders both months of chart data with Grid. The static site handles search, month filtering, sorting, column visibility, paging and CSV export in `static/demo.js`. Exports include all matching days and only visible columns.

Run `topcoat asset bundle && cargo run` to serve the app locally. For static hosting run `sh export.sh`. It starts a short-lived server on 127.0.0.1:39280 and writes the homepage and assets to dist/. Run `vercel deploy --prod` after exporting to publish the current build.

Try “Show signups as bars”, “API errors as a line” or “Downloads as an area chart”.

The inline gallery in src/examples.rs includes a weather chat, answer picker, season dashboard and ranked bars. The Rust Blocks answer picker switches between pre-rendered responses in static/demo.js. The other examples come from the topcoat-prompt and topcoat-graph repositories.

## Graph docs

Vercel proxies /graph and its subpages to the Topcoat Graph server on Fly.io.
The playground posts updates to its current URL. Keep these paths intact.
The /_topcoat fallback serves fonts, hashed assets and theme procedures that
aren't in the static export. The Rust Blocks homepage keeps its own local assets.
