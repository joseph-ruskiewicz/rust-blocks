# Rust Blocks

Rust Blocks is an open-source collection of editable Rust components for [Topcoat](https://github.com/tokio-rs/topcoat). [Explore the demos](https://rustblocks.dev/) or [browse the component guides](https://rustblocks.dev/docs).

## Command line

Install with `cargo install topcoat-blocks-cli --locked` or build from this checkout with `cargo install --path crates/topcoat-blocks --locked`. Run `topcoat-blocks list` to browse the catalog or [build a command](https://rustblocks.dev/rust-blocks). The [CLI guide](crates/topcoat-blocks) covers project setup, editable components, offline templates and agent skills.

Before releasing a CLI update, regenerate the component registry, run `python3 package-templates.py`, `python3 package-skills.py` and `python3 scripts/bundle-cli.py` in order. Test with `cargo test --manifest-path crates/topcoat-blocks/Cargo.toml --locked`. Run `sh tests/standalone.sh` to compile a clean Topcoat project with two components, all 99, and finally none.

## Component sources

The [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) package installs the `topcoat-blocks` command. Run `topcoat-blocks add data_grid bar_chart` in a Topcoat UI app. The CLI copies source and supporting files to `src/components`. It records installed files in `topcoat-blocks.json`. Commit both.

The local packages in `libraries/` support the demos and tests. Run `python3 scripts/sync-registry.py` after editing those sources. The internal `crates/rust-blocks` registry supports the catalog generator and compatibility checks for legacy projects.

## Brand studio

[Source](templates/brand-studio) · [Live demo](https://rustblocks.dev/brand-studio) · Run `node tests/studio.cjs https://rustblocks.dev/brand-studio` to check the workflow.

## Account center

[Source](templates/account-center) · [Live demo](https://rustblocks.dev/account-center) · Run `node tests/account.cjs https://rustblocks.dev/account-center` to check the workflow.

## Traffic monitor

[Source](templates/traffic-monitor) · [Live demo](https://rustblocks.dev/traffic-monitor) · Run `node tests/monitor.cjs https://rustblocks.dev/traffic-monitor` to check the workflow.

## Data lab

[Source](templates/data-lab) · [Live demo](https://rustblocks.dev/data-lab) · Run `node tests/lab.cjs https://rustblocks.dev/data-lab` to check the workflow.

## Publishing desk

[Source](templates/publishing-desk) · [Live demo](https://rustblocks.dev/publishing-desk) · Run `node tests/publisher.cjs https://rustblocks.dev/publishing-desk` to check the workflow.

## Team workspace

[Run the template](templates/team-workspace) or [open a temporary room](https://rustblocks.dev/workspace). The hosted version shares the dashboard function for POST /relay/sync. Rebuild with `sh scripts/build-dashboard.sh` after editing the relay. Verify two separate browser contexts with `node tests/workspace.cjs https://rustblocks.dev/workspace`.

## Document review

[Run the template](templates/document-review) or [try it online](https://rustblocks.dev/review). Run `node tests/review.cjs https://rustblocks.dev/review` with Playwright to verify placement, export, notes and mobile layouts.

## Website

Install agent skills from your project directory. Replace `codex` with `claude` or `gemini` to choose the client. Replace `all` with names like `grid pdf` for a subset.

```sh
curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex all
```

[Review the script](https://rustblocks.dev/install.sh) before running it. Pass `--list` to list names. Put `--global` before the client to install for your user account. The installer verifies SHA-256 checksums and stops if an existing skill differs. Back up customizations before using `--force`. [ZIP fallback](https://rustblocks.dev/skills/all.zip).

Run `python3 package-skills.py` to regenerate `dist/skills/`. The Vercel build runs this step during assembly.

A Topcoat app combining topcoat-prompt conversation, message and prompt input components with topcoat-graph charts and a topcoat-grid table. The rows in src/data.rs are simulated. Local keyword matching in static/demo.js switches between the chart views rendered in Rust. No model or user data storage is involved.

Use Rust 1.99 or later and install the CLI with `cargo install topcoat-cli --version 0.12.1 --locked`.

All component libraries and sites live under `libraries/`.

The Daily metrics example renders both months of chart data with Grid. The static site handles search, month filtering, sorting, column visibility, paging and CSV export in `static/demo.js`. Exports include all matching days and only visible columns.

Run `topcoat asset bundle && cargo run` to serve the app locally. For static hosting run `sh export.sh`. It starts a short-lived server on 127.0.0.1:39280 and writes the homepage and assets to dist/.

Try “Show signups as bars”, “API errors as a line” or “Downloads as an area chart”.

The inline gallery in src/examples.rs includes a weather chat, answer picker, season dashboard and ranked bars. The Rust Blocks answer picker switches between pre-rendered responses in static/demo.js. The other examples come from the local Prompt and Graph sites.

## Docs, playground and themes

The [component sources](libraries) include all 65 libraries and their sites. Run a single site from `libraries/topcoat-grid/site` with `topcoat asset bundle && cargo run --locked`. The 54 static examples and 11 server-backed apps keep their existing public routes.

For a local static preview, run these commands from the repository root after syncing the registry. The server-backed example apps need their own backends. The docs, static demos and playground work with the preview server alone.

```sh
sh export.sh
sh export-demos.sh
python3 package-skills.py
python3 scripts/build-docs.py
python3 scripts/preview-docs.py
```

Visit [Docs](http://127.0.0.1:39765/docs), [Playground](http://127.0.0.1:39765/playground) or [Themes](http://127.0.0.1:39765/themes). Select a library with a URL such as `/playground?library=tabs`. The playground renders the exported HTML, CSS and JavaScript in a sandbox. Open the Rust source link to see how Topcoat generated the example. Compile Rust in a local project. The PDF worker and server-backed examples run in their own demos.

The theme builder shares the current palette across examples in the same tab. Export CSS or JSON. Load CSS after the library stylesheet and add the `rb-theme` class to a container around the main element. Use the exported variables for custom drawing and charts.

After export, run `sh tests/docs.sh` with Chromium and playwright-core available. Set PLAYWRIGHT_PATH and CHROMIUM if needed. The test starts a temporary web server on port 39765. Set PORT to use a different one.

## Deploy Rust Blocks and the 65 documentation sites

The build uses this checkout alone. Install Zig 0.14.1,
the Topcoat CLI, and the Rust Linux target with `rustup target add x86_64-unknown-linux-musl`.
Link the Vercel CLI to the rust-blocks project. Build locally from this directory.

```sh
./build-vercel.sh
vercel deploy --prebuilt
```

On the preview, check the homepage, /templates, /sheet, /map, /notify, /dock, /filters, /tour, /terminal, /code, /files, /pivot, /metrics, /report, /gantt, /whiteboard, /media, /pdf, /image, /signature, /comments, /presence, /activity, /markdown, /slides, /canvas, /databuilder, /query, /inspector, /heatmap, /gauge, /sparkline, /select, /datepicker, /color, /auth, /settings, /onboarding, /dashboard, /workspace, /review, /ide, /layout, /upload, /diff, /tree, /timeline, /command, /forms, /kanban, /editor, /flow, /flow?embed=1, /calendar, /calendar?preset=7d, /grid, /grid?filter_plan=Pro, /grid/teams.csv, /prompt, /prompt/docs/message, /prompt/blocks, /prompt/showcase, /graph, /graph/blocks and the horizontal
toggle at /graph/docs/bar_chart. After those pass, run
`vercel deploy --prebuilt --prod` with the same output.

The gallery embeds /sheet, /map, /notify, /dock, /filters, /tour, /terminal, /code, /files, /pivot, /metrics, /report, /gantt, /whiteboard, /media, /pdf, /image, /signature, /comments, /presence, /activity, /markdown, /slides, /canvas, /databuilder, /query, /inspector, /heatmap, /gauge, /sparkline, /select, /datepicker, /color, /auth, /settings, /onboarding, /layout, /upload, /diff, /tree, /timeline, /command, /forms, /kanban and /editor with ?embed=1. Check form validation at /forms/validate and live Markdown rendering at /editor/preview with the browser tests in each package.

Flow serves the workflow editor and docs under /flow. The gallery loads /flow?embed=1 from the same deployment.

Calendar serves the date range picker and traffic report under /calendar. The homepage gallery submits the selected dates to this route.
Grid serves its documentation, scripts, CSS and CSV downloads under /grid.
The Build Output API routes in `vercel/config.json` send /prompt and /prompt/actions to the Prompt function. The chat demos at `/prompt/full/chat-app` and `/prompt/full/live` use the Prompt function for WebSocket rendering and actions. Reloads and disconnects reset each session. Graph pages, generated
font CSS and Topcoat runtime requests go to the Graph function. The homepage and
hashed assets are static. `sh export-demos.sh` renders Sheet, Map, Notify, Dock, Filters, Tour, Terminal, Code, Files, Pivot, Metrics, Report, Gantt, Whiteboard, Media, PDF, Image, Signature, Comments, Presence, Activity, Markdown, Slides, Canvas, Databuilder, Query, Inspector, Heatmap, Gauge, Sparkline, Select, Datepicker, Color, Auth, Settings, Onboarding, Layout, Diff and Timeline with and without the docs so they use no serverless functions. Upload validates files on the server and discards the contents. Use `--assemble-only` to repackage existing builds
when only the routes have changed.


## Starter applications

The sales dashboard at /dashboard combines eight libraries in `templates/sales-dashboard`. Run `sh scripts/build-dashboard.sh` to rebuild its Linux function. Run `node tests/dashboard.cjs https://rustblocks.dev/dashboard` to verify the live app.

Studio IDE at /ide runs in memory and simulates terminal commands. Its source lives in `templates/studio-ide`.

Run `python3 package-templates.py` to build the 12 downloadable workspaces from `templates/`. The packager includes the local helper modules, assets and licenses listed in each project's `site/topcoat-blocks.json`. Test extracted projects with `cd site && topcoat asset bundle && cargo build --locked`. Use the static export or Vercel for template downloads.

## Example source and library navigation

The homepage and library pages use Preview and Code tabs. The Code tab loads the source on demand and keeps the preview in place. Graph and Prompt use Topcoat tabs in their documentation. The full-page Prompt demos and the other library sites load `static/example-tabs.js` when hosted on Rust Blocks. The script also links related libraries. Embedded demos leave navigation to their parent.

Run `sh export.sh` from this checkout. The export builds source pages in `dist/code` from the demo files listed in `export-examples.py`. Only include files intended for public display. After deployment run `node tests/examples.cjs https://rustblocks.dev` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for custom paths.

## License

Rust Blocks is available under the [MIT License](LICENSE). Bundled third-party software retains its own licenses. See the [PDF library notices](libraries/topcoat-pdf/crates/topcoat-pdf/vendor/NOTICE) and [document review template licenses](templates/document-review/THIRD-PARTY.txt).
