# Rust Blocks

A Topcoat app combining topcoat-prompt conversation, message and prompt input components with topcoat-graph charts and a topcoat-grid table. The rows in src/data.rs are simulated. Local keyword matching in static/demo.js switches between the chart views rendered in Rust. No model or user data storage is involved.

Use Rust 1.99 or later and install the CLI with `cargo install topcoat-cli --version 0.12.1 --locked`.

Clone [topcoat-grid](https://github.com/joseph-ruskiewicz/topcoat-grid) next to this repository before building. Cargo reads the library from `../topcoat-grid/crates/topcoat-grid`.

The Daily metrics example renders both months of chart data with Grid. The static site handles search, month filtering, sorting, column visibility, paging and CSV export in `static/demo.js`. Exports include all matching days and only visible columns.

Run `topcoat asset bundle && cargo run` to serve the app locally. For static hosting run `sh export.sh`. It starts a short-lived server on 127.0.0.1:39280 and writes the homepage and assets to dist/.

Try “Show signups as bars”, “API errors as a line” or “Downloads as an area chart”.

The inline gallery in src/examples.rs includes a weather chat, answer picker, season dashboard and ranked bars. The Rust Blocks answer picker switches between pre-rendered responses in static/demo.js. The other examples come from the topcoat-prompt and topcoat-graph repositories.

## Deploy Rust Blocks and the eight documentation sites

Alongside Grid, [Forms](https://github.com/joseph-ruskiewicz/topcoat-forms), [Kanban](https://github.com/joseph-ruskiewicz/topcoat-kanban), [Editor](https://github.com/joseph-ruskiewicz/topcoat-editor), [Flow](https://github.com/joseph-ruskiewicz/topcoat-flow) and [Calendar](https://github.com/joseph-ruskiewicz/topcoat-calendar), clone `joseph-ruskiewicz/topcoat-graph` and `joseph-ruskiewicz/topcoat-prompt` beside this checkout. Install Zig 0.14.1,
the Topcoat CLI, and the Rust Linux target with `rustup target add x86_64-unknown-linux-musl`.
Link the Vercel CLI to the rust-blocks project. Build locally from this directory.

```sh
./build-vercel.sh
vercel deploy --prebuilt
```

On the preview, check the homepage, /forms, /kanban, /editor, /flow, /flow?embed=1, /calendar, /calendar?preset=7d, /grid, /grid?filter_plan=Pro, /grid/teams.csv, /prompt, /prompt/docs/message, /prompt/blocks, /prompt/showcase, /graph, /graph/blocks and the horizontal
toggle at /graph/docs/bar_chart. After those pass, run
`vercel deploy --prebuilt --prod` with the same output.

The gallery embeds /forms, /kanban and /editor with ?embed=1. Check form validation at /forms/validate and live Markdown rendering at /editor/preview with the browser tests in each package.

Flow serves the workflow editor and docs under /flow. The gallery loads /flow?embed=1 from the same deployment.

Calendar serves the date range picker and traffic report under /calendar. The homepage gallery submits the selected dates to this route.
Grid serves its documentation, scripts, CSS and CSV downloads under /grid.
The Build Output API routes in `vercel/config.json` send /prompt and /prompt/actions to the Prompt function. The chat demos at `/prompt/full/chat-app` and `/prompt/full/live` use the Prompt function for WebSocket rendering and actions. Reloads and disconnects reset each session. Graph pages, generated
font CSS and Topcoat runtime requests go to the Graph function. The homepage and
hashed assets are static. Use `--assemble-only` to repackage existing builds
when only the routes have changed.
