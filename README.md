# Rust Blocks

Build [Topcoat](https://github.com/tokio-rs/topcoat) apps with **99 editable Rust components across 65 libraries**. Try a [live demo](#library-demos), [browse the guides](https://rustblocks.dev/docs) or [start with a template](https://rustblocks.dev/templates).

## Quick start

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add a sortable table and a bar chart inside a Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add data_grid bar_chart
```

The CLI copies editable source into `src/components/`. Commit those files and `topcoat-blocks.json` with your app. Run `topcoat-blocks list` to find more components or [build an install command](https://rustblocks.dev/rust-blocks).

## Library demos

Choose a library to read its source and setup guide. The links in the second column open live demos on [rustblocks.dev](https://rustblocks.dev/).

[Charts and data](#charts-and-data) · [Planning](#planning) · [AI interfaces](#ai-interfaces) · [Collaboration](#collaboration) · [Content and media](#content-and-media) · [Developer tools](#developer-tools) · [App controls](#app-controls) · [Navigation](#navigation) · [Overlays](#overlays) · [Commerce](#commerce)

### Charts and data

| Library | Live demo |
| --- | --- |
| [topcoat-databuilder](libraries/topcoat-databuilder) | [Generate sample data with typed columns and export JSON](https://rustblocks.dev/databuilder) |
| [topcoat-filters](libraries/topcoat-filters) | [Combine AND and OR rules to narrow a table](https://rustblocks.dev/filters) |
| [topcoat-gauge](libraries/topcoat-gauge) | [Compare a reading with a target and a warning threshold](https://rustblocks.dev/gauge) |
| [topcoat-graph](libraries/topcoat-graph) | [Explore bar, line, area and pie charts with accessible data tables](https://rustblocks.dev/graph) |
| [topcoat-grid](libraries/topcoat-grid) | [Sort and filter rows, resize columns and download a CSV](https://rustblocks.dev/grid) |
| [topcoat-heatmap](libraries/topcoat-heatmap) | [Compare values across rows and columns using a shared color scale](https://rustblocks.dev/heatmap) |
| [topcoat-inspector](libraries/topcoat-inspector) | [Search nested JSON and copy a value’s JSON Pointer](https://rustblocks.dev/inspector) |
| [topcoat-map](libraries/topcoat-map) | [Zoom into clusters of map markers](https://rustblocks.dev/map) |
| [topcoat-metrics](libraries/topcoat-metrics) | [Compare trends and targets across reporting periods](https://rustblocks.dev/metrics) |
| [topcoat-pivot](libraries/topcoat-pivot) | [Group records, compare subtotals and drill into the underlying rows](https://rustblocks.dev/pivot) |
| [topcoat-query](libraries/topcoat-query) | [Filter and sort a dataset with a visual query builder](https://rustblocks.dev/query) |
| [topcoat-report](libraries/topcoat-report) | [Preview a report with page breaks for printing](https://rustblocks.dev/report) |
| [topcoat-sheet](libraries/topcoat-sheet) | [Edit spreadsheet formulas and exchange data as CSV](https://rustblocks.dev/sheet) |
| [topcoat-sparkline](libraries/topcoat-sparkline) | [Inspect individual values in compact line and area charts](https://rustblocks.dev/sparkline) |

### Planning

| Library | Live demo |
| --- | --- |
| [topcoat-calendar](libraries/topcoat-calendar) | [Compare traffic across two date ranges](https://rustblocks.dev/calendar) |
| [topcoat-flow](libraries/topcoat-flow) | [Connect nodes and edit a dependency graph](https://rustblocks.dev/flow) |
| [topcoat-gantt](libraries/topcoat-gantt) | [Plan milestones and track progress across dependent tasks](https://rustblocks.dev/gantt) |
| [topcoat-kanban](libraries/topcoat-kanban) | [Move cards between columns and test work limits](https://rustblocks.dev/kanban) |
| [topcoat-timeline](libraries/topcoat-timeline) | [Reschedule linked tasks on a timeline](https://rustblocks.dev/timeline) |

### AI interfaces

| Library | Live demo |
| --- | --- |
| [topcoat-agent](libraries/topcoat-agent) | [Pause, resume or cancel a running task](https://rustblocks.dev/agent) |
| [topcoat-artifacts](libraries/topcoat-artifacts) | [Compare versions of a text artifact and download a revision](https://rustblocks.dev/artifacts) |
| [topcoat-reasoning](libraries/topcoat-reasoning) | [Review a decision alongside its evidence and assumptions](https://rustblocks.dev/reasoning) |

### Collaboration

| Library | Live demo |
| --- | --- |
| [topcoat-activity](libraries/topcoat-activity) | [Filter a project’s activity history and export the results](https://rustblocks.dev/activity) |
| [topcoat-comments](libraries/topcoat-comments) | [Reply to a task discussion, mention a teammate and resolve the thread](https://rustblocks.dev/comments) |
| [topcoat-inbox](libraries/topcoat-inbox) | [Search messages, filter unread conversations and archive threads](https://rustblocks.dev/inbox) |
| [topcoat-mentions](libraries/topcoat-mentions) | [Type a handle and choose a suggested teammate](https://rustblocks.dev/mentions) |
| [topcoat-notify](libraries/topcoat-notify) | [Follow progress updates and review notifications](https://rustblocks.dev/notify) |
| [topcoat-presence](libraries/topcoat-presence) | [See who’s online and follow teammates’ cursors](https://rustblocks.dev/presence) |
| [topcoat-prompt](libraries/topcoat-prompt) | [Try a streaming chat with tool calls and alternate replies](https://rustblocks.dev/prompt) |
| [topcoat-reactions](libraries/topcoat-reactions) | [Toggle reactions and watch the counts change](https://rustblocks.dev/reactions) |
| [topcoat-whiteboard](libraries/topcoat-whiteboard) | [Sketch and arrange notes on a zoomable canvas](https://rustblocks.dev/whiteboard) |

### Content and media

| Library | Live demo |
| --- | --- |
| [topcoat-canvas](libraries/topcoat-canvas) | [Draw paths and shapes, undo changes and export a PNG](https://rustblocks.dev/canvas) |
| [topcoat-editor](libraries/topcoat-editor) | [Edit Markdown and preview the rendered result](https://rustblocks.dev/editor) |
| [topcoat-files](libraries/topcoat-files) | [Browse folders, move files and preview their contents](https://rustblocks.dev/files) |
| [topcoat-image](libraries/topcoat-image) | [Crop, rotate, resize and filter an image in the browser](https://rustblocks.dev/image) |
| [topcoat-markdown](libraries/topcoat-markdown) | [Read a document with a generated outline and download its Markdown](https://rustblocks.dev/markdown) |
| [topcoat-media](libraries/topcoat-media) | [Browse images, audio and captioned video with the keyboard](https://rustblocks.dev/media) |
| [topcoat-pdf](libraries/topcoat-pdf) | [Search and annotate a PDF in the browser](https://rustblocks.dev/pdf) |
| [topcoat-signature](libraries/topcoat-signature) | [Draw or type a signature and export it as SVG or PNG](https://rustblocks.dev/signature) |
| [topcoat-slides](libraries/topcoat-slides) | [Present slides with keyboard controls and speaker notes](https://rustblocks.dev/slides) |
| [topcoat-upload](libraries/topcoat-upload) | [Queue files, preview them and track upload progress](https://rustblocks.dev/upload) |

### Developer tools

| Library | Live demo |
| --- | --- |
| [topcoat-code](libraries/topcoat-code) | [Edit highlighted source and find and replace text](https://rustblocks.dev/code) |
| [topcoat-diff](libraries/topcoat-diff) | [Compare code in unified and side-by-side views](https://rustblocks.dev/diff) |
| [topcoat-terminal](libraries/topcoat-terminal) | [Browse command history and ANSI-colored output](https://rustblocks.dev/terminal) |

### App controls

| Library | Live demo |
| --- | --- |
| [topcoat-auth](libraries/topcoat-auth) | [Explore sign-in options and the account menu](https://rustblocks.dev/auth) |
| [topcoat-color](libraries/topcoat-color) | [Convert colors, build gradients and check text contrast](https://rustblocks.dev/color) |
| [topcoat-command](libraries/topcoat-command) | [Search for an action and run it from the keyboard](https://rustblocks.dev/command) |
| [topcoat-datepicker](libraries/topcoat-datepicker) | [Pick a date or range with local times and presets](https://rustblocks.dev/datepicker) |
| [topcoat-dock](libraries/topcoat-dock) | [Drag tabs between groups and resize the workspace](https://rustblocks.dev/dock) |
| [topcoat-forms](libraries/topcoat-forms) | [Step through a form and try its validation rules](https://rustblocks.dev/forms) |
| [topcoat-layout](libraries/topcoat-layout) | [Resize, collapse and reorder split panes](https://rustblocks.dev/layout) |
| [topcoat-onboarding](libraries/topcoat-onboarding) | [Track setup steps and see which prerequisites remain](https://rustblocks.dev/onboarding) |
| [topcoat-select](libraries/topcoat-select) | [Search grouped options and select multiple tags](https://rustblocks.dev/select) |
| [topcoat-settings](libraries/topcoat-settings) | [Edit preferences and review unsaved changes](https://rustblocks.dev/settings) |
| [topcoat-tour](libraries/topcoat-tour) | [Step through a guided product tour using the keyboard](https://rustblocks.dev/tour) |
| [topcoat-tree](libraries/topcoat-tree) | [Search, select and reorder files in a tree](https://rustblocks.dev/tree) |

### Navigation

| Library | Live demo |
| --- | --- |
| [topcoat-breadcrumbs](libraries/topcoat-breadcrumbs) | [Expand a shortened path and jump to a parent folder](https://rustblocks.dev/breadcrumbs) |
| [topcoat-sidebar](libraries/topcoat-sidebar) | [Collapse the sidebar and navigate workspace sections](https://rustblocks.dev/sidebar) |
| [topcoat-tabs](libraries/topcoat-tabs) | [Switch panels with the arrow, Home and End keys](https://rustblocks.dev/tabs) |

### Overlays

| Library | Live demo |
| --- | --- |
| [topcoat-drawer](libraries/topcoat-drawer) | [Open a side panel to inspect details without leaving the page](https://rustblocks.dev/drawer) |
| [topcoat-modal](libraries/topcoat-modal) | [Confirm or cancel an action in a native dialog](https://rustblocks.dev/modal) |
| [topcoat-popover](libraries/topcoat-popover) | [Open contextual actions while keeping the page interactive](https://rustblocks.dev/popover) |

### Commerce

| Library | Live demo |
| --- | --- |
| [topcoat-cart](libraries/topcoat-cart) | [Change item quantities and watch the subtotal update](https://rustblocks.dev/cart) |
| [topcoat-checkout](libraries/topcoat-checkout) | [Compare delivery options and preview an order total](https://rustblocks.dev/checkout) |
| [topcoat-pricing](libraries/topcoat-pricing) | [Switch between monthly and annual plan prices](https://rustblocks.dev/pricing) |

## Command line

The [CLI guide](crates/topcoat-blocks) covers project setup, editable components, offline templates and agent skills. To build from this checkout, run `cargo install --path crates/topcoat-blocks --locked`.

Before releasing a CLI update, regenerate the component registry, run `python3 package-templates.py`, `python3 package-skills.py` and `python3 scripts/bundle-cli.py` in order. Test with `cargo test --manifest-path crates/topcoat-blocks/Cargo.toml --locked`. Run `sh tests/standalone.sh` to compile a clean Topcoat project with two components, all 99, and finally none.

## Component sources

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
