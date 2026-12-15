---
name: rust-blocks
description: Combine multiple Rust Blocks libraries in a Topcoat app, including chat dashboards, planning tools, team collaboration, document review and IDE workspaces. Use for cross-component state, asset setup and event wiring.
---

# Rust Blocks

Choose the libraries the feature needs. For a single component, use the corresponding topcoat-* skill if available. The [catalog](https://rustblocks.dev/) links each library’s demo and installation guide.

## Install a set of components

Check the existing Cargo manifest and installed components first. For a new project use the [feature picker](https://rustblocks.dev/rust-blocks). For example, run `cargo add rust-blocks --features gantt,media` then `topcoat ui add gantt_chart media_gallery --registry rust-blocks`. Use `--features all` for the full library set. No features are enabled by default.

Use `rust_blocks::gantt::Schedule` in umbrella apps and `topcoat_gantt::Schedule` with the standalone dependency. Preserve the registry already in use when updating components. In the combined registry, choose `prompt_file_upload` for Prompt or `file_upload` for Upload.

## Choose the owner of each state change

- For reports, apply calendar dates and filters to authorized rows before deriving graph series and grid rows. Preserve date parameters across grid submissions. Use metrics for period comparisons, pivot for subtotals, sheet for editable formulas and report for print layouts.
- For chat, let prompt manage the input UI. Keep model requests and message IDs in the app. Associate a graph or grid with the answer it describes so switching branches restores the right data.
- For an IDE, connect files to code by stable file ID. Save codechange text before opening another file. Use diff for comparisons, editor for Markdown, tree for hierarchical selection, dock for tabs and layout for split panels. Route terminal commands and command palette selections through explicit app actions.
- For project planning, keep one task ID across kanban, gantt, timeline and flow. Map stable IDs to the dependency indices in Schedule when constructing the Gantt view. Validate dependency changes before updating the board. Use forms and upload for intake, notify for progress, map for locations and tour for onboarding.
- For creative work, keep whiteboard items separate from the viewport transform. Save boardchange snapshots and show exported SVGs alongside captioned video and audio in media.

## Compose a report

In a themed Topcoat app with UI and Tailwind, add each registry as a direct dependency. Check existing components before copying source over edits.

```sh
cargo add topcoat-graph topcoat-grid
topcoat ui add bar_chart --registry topcoat-graph
topcoat ui add data_grid --registry topcoat-grid
```

Inside a Topcoat page, derive both views from the same rows. This chart summarizes the entire input slice. If the chart should follow grid filters, apply shared filters upstream.

```rust
use crate::components::{
    bar_chart::bar_chart, chart::ChartSeries, data_grid::data_grid,
};
use topcoat::{router::parse_query_params, view::view};
use topcoat_grid::{Column, Grid};
use std::collections::HashMap;

let rows = [2_u32, 10, 6];
let columns = [Column::<u32>::new("units", "Units",
    |n| n.to_string(), |a, b| a.cmp(b))];
let params = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
let grid = Grid::from_query(&rows, &columns, &params, 10, None);
view! {
    bar_chart(label: "Daily units", category_header: "Day",
        categories: vec!["Mon".into(), "Tue".into(), "Wed".into()],
        series: vec![ChartSeries::new("Units", rows.map(f64::from))])
    data_grid(label: String::from("Units"), grid: grid)
}
```

## Verify the page

Load each library’s CSS and deferred script once where required. Enable the Topcoat runtime for chart tooltips and stage Lucide icons for Prompt. Run `topcoat asset bundle` and `cargo check` in the app. Exercise a state change, refresh and verify the intended state survives. Check that keyboard actions affect only the focused component.

When editing the Rust Blocks showcase, keep the static export in mind. Its demo switches pre-rendered views in `static/demo.js`. Server routes for persistence, uploads and previews need a running backend.

## Review documents

Use the [document review template](https://rustblocks.dev/review) for a working integration. Install `cargo add rust-blocks --features pdf,image,signature` and run `topcoat ui add pdf_viewer image_editor signature_pad --registry rust-blocks`.

1. Serve CSS and deferred JS for each feature. Mount `rust_blocks::pdf::{PDFJS, WORKER, WRITER}` as JavaScript at `/pdf/reader.mjs`, `/pdf/worker.mjs` and `/pdf/writer.mjs` respectively.
2. Dispatch `pdfopen` or `imageopen` with a local File in `detail`. Wait for `pdfopenend` before placement. Keep the files local unless the app explicitly supports upload.
3. Dispatch `signaturerequest` on the signature pad. Pass the PNG data URL from `signatureexport` or the edited canvas to `pdfstamp` on the viewer. The next page click places the mark.
4. Reopen the downloaded copy to verify page and placement. Export review notes separately. Marks are flattened, do not redact content and provide no identity verification.

## Collaborate on a board

Use the [workspace example](https://rustblocks.dev/workspace) to combine comments, presence, activity, kanban and notify. Enable the five matching Cargo features and install `comment_thread presence_bar activity_feed kanban_board notification_center` from the rust-blocks registry.

1. Anchor conversations to stable card IDs. Dispatch `commentselect` on selection. Persist `commentchange` operations by unique ID and replay with `commentapply`.
2. Use Presence with the default same-browser transport for tabs. For multiple browsers, set data-remote on the presence section before loading JS and forward `presencechange` to other sessions via `presenceapply`. Send editing state without draft text.
3. Derive `activityadd` and `notify` events from accepted changes. Use authenticated user IDs in production. The sample relay stores temporary events in one process and cannot guarantee persistence.
4. Verify two independent contexts see new tasks, moves, comments, mentions and cursor positions. Verify separate rooms stay isolated.
