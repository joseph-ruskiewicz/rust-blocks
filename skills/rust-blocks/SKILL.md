---
name: rust-blocks
description: Combine multiple Rust Blocks libraries in a Topcoat app, including chat dashboards, planning tools, team collaboration, document review and IDE workspaces. Use for cross-component state, asset setup and event wiring.
---

# Rust Blocks

Choose the libraries the feature needs. For a single component, use the corresponding topcoat-* skill if available. The [catalog](https://rustblocks.dev/) links each library’s demo and installation guide.

## Install a set of components

Use `topcoat-blocks list` to find component names. In a themed Topcoat UI app, run `topcoat-blocks add gantt_chart media_gallery`. Use `topcoat-blocks add all` for the full set. Preserve the registry used by older apps and check local edits before switching installers.

Import `crate::components::topcoat_gantt::Schedule` from the installed helper module. Choose `prompt_file_upload` for Prompt or `file_upload` for Upload.

## Choose the owner of each state change

- For reports, apply calendar dates and filters to authorized rows before deriving graph series and grid rows. Preserve date parameters across grid submissions. Use metrics for period comparisons, pivot for subtotals, sheet for editable formulas and report for print layouts.
- For chat, let prompt manage the input UI. Keep model requests and message IDs in the app. Associate a graph or grid with the answer it describes so switching branches restores the right data.
- For an IDE, connect files to code by stable file ID. Save codechange text before opening another file. Use diff for comparisons, editor for Markdown, tree for hierarchical selection, dock for tabs and layout for split panels. Route terminal commands and command palette selections through explicit app actions.
- For project planning, keep one task ID across kanban, gantt, timeline and flow. Map stable IDs to the dependency indices in Schedule when constructing the Gantt view. Validate dependency changes before updating the board. Use forms and upload for intake, notify for progress, map for locations and tour for onboarding.
- For creative work, keep whiteboard items separate from the viewport transform. Save boardchange snapshots and show exported SVGs alongside captioned video and audio in media.

## Compose a report

In a themed Topcoat app with UI and Tailwind, check existing components before copying source over edits.

```sh
topcoat-blocks add bar_chart data_grid
```

Inside a Topcoat page, derive both views from the same rows. This chart summarizes the entire input slice. If the chart should follow grid filters, apply shared filters upstream.

```rust
use crate::components::{
    bar_chart::bar_chart, chart::ChartSeries, data_grid::data_grid,
};
use topcoat::{router::parse_query_params, view::view};
use crate::components::topcoat_grid::{Column, Grid};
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

Use the [document review template](https://rustblocks.dev/review) for a working integration. Run `topcoat-blocks add pdf_viewer image_editor signature_pad`.

1. Serve CSS and deferred JS for each feature. Mount `crate::components::topcoat_pdf::{PDFJS, WORKER, WRITER}` as JavaScript at `/pdf/reader.mjs`, `/pdf/worker.mjs` and `/pdf/writer.mjs` respectively.
2. Dispatch `pdfopen` or `imageopen` with a local File in `detail`. Wait for `pdfopenend` before placement. Keep the files local unless the app explicitly supports upload.
3. Dispatch `signaturerequest` on the signature pad. Pass the PNG data URL from `signatureexport` or the edited canvas to `pdfstamp` on the viewer. The next page click places the mark.
4. Reopen the downloaded copy to verify page and placement. Export review notes separately. Marks are flattened, do not redact content and provide no identity verification.

## Collaborate on a board

Use the [workspace example](https://rustblocks.dev/workspace) to combine comments, presence, activity, kanban and notify. Enable the five matching Cargo features and install `comment_thread presence_bar activity_feed kanban_board notification_center` from the rust-blocks registry.

1. Anchor conversations to stable card IDs. Dispatch `commentselect` on selection. Persist `commentchange` operations by unique ID and replay with `commentapply`.
2. Use Presence with the default same-browser transport for tabs. For multiple browsers, set data-remote on the presence section before loading JS and forward `presencechange` to other sessions via `presenceapply`. Send editing state without draft text.
3. Derive `activityadd` and `notify` events from accepted changes. Use authenticated user IDs in production. The sample relay stores temporary events in one process and cannot guarantee persistence.
4. Verify two independent contexts see new tasks, moves, comments, mentions and cursor positions. Verify separate rooms stay isolated.

## Brand studio

[Open the template](https://rustblocks.dev/brand-studio). Pick a typeface and palette, preview a scheduled theme and export CSS or JSON.

Enable select, datepicker, color and install `topcoat-blocks add search_select date_picker color_picker`.

- select. Set multiple to false for a single selection. Handle selectsearch with the query string and dispatch selectoptions with an array of group and label objects for remote results. selectionchange returns the labels. Labels serve as unique keys.
- datepicker. Dates use ISO calendar strings and times use local wall time. Use block for blackout dates. A blocked day invalidates the whole range. Listen for datechange with start, end, time and valid. Resolve time zones in your app.
- color. Listen for colorchange with hex, rgb, hsl, gradient and contrast. Contrast compares the two solid endpoints using the W3C sRGB formula. Gradients require additional checks along the transition.

## Account center

[Open the template](https://rustblocks.dev/account-center). Preview provider sign-in, edit preferences and walk through setup. This demo does not authenticate users.

Enable auth, settings, onboarding and install `topcoat-blocks add auth_panel settings_panel onboarding_checklist`.

- auth. This is presentation only. It collects no passwords and grants no access. Handle authrequest to start your provider flow and authlogout to end the server session. Dispatch authstate with a display name only after your backend confirms a session. Preview mode simulates a local account.
- settings. Listen for settingssave with name, theme and digest. settingsreset restores the current saved draft. The demo keeps preferences in memory. Store only validated values in your application.
- onboarding. Steps unlock in order. Set the completed prefix with complete. Listen for onboardingchange with the number done and the next step. Save progress outside the component when needed.

## Traffic monitor

[Open the template](https://rustblocks.dev/traffic-monitor). Select a traffic reading to see capacity and the weekly trend for that time of day.

Enable heatmap, gauge, sparkline and install `topcoat-blocks add heat_map radial_gauge spark_line`.

- heatmap. Construct a rectangular matrix with row and column labels. Cells are keyboard buttons. Listen for heatselect with row, column and value. Values can be negative or constant.
- gauge. Use a finite minimum and maximum. Set a target within the range. Dispatch gaugeupdate with a number to change the reading. gaugechange reports the reading and whether it reached the threshold.
- sparkline. Use finite readings in time order. Listen for sparkpoint on hover or keyboard navigation. Replace the series with a sparkdata event carrying an array of numbers.

## Data lab

[Open the template](https://rustblocks.dev/data-lab). Generate typed sample data, filter and sort the records and inspect the resulting JSON.

Enable databuilder, query, inspector and install `topcoat-blocks add data_builder query_builder json_inspector`.

- databuilder. Use text, number and boolean columns with unique names. The seed determines the sample values. Listen for datasetready with an array of objects. The demo limits output to 500 rows and 12 columns.
- query. Dispatch querydata with a nonempty array of flat records. Listen for queryresult with the filtered records. Numeric comparisons ignore blank and nonnumeric cells. This component never executes SQL.
- inspector. Supply a JSON string or dispatch inspectdata with a JSON-compatible value. The demo limits input to 200000 characters and previews up to 2000 nodes at 50 levels. Listen for inspectselect with path and value.

## Publishing desk

[Open the template](https://rustblocks.dev/publishing-desk). Read an article, walk through a presentation and sketch a visual for the selected slide.

Enable markdown, slides, canvas and install `topcoat-blocks add markdown_reader slide_deck drawing_canvas`.

- markdown. Pass raw Markdown to Article. The Rust renderer uses topcoat-editor to escape raw HTML and retain image alt text. Never substitute an unfiltered HTML string. Heading navigation and source download use the deferred script.
- slides. Use Deck and add a title, body and private presenter reminder for each slide. Notes are part of the delivered page and are visible to anyone with access. Dispatch slidego with a zero-based index and listen for slidechange.
- canvas. Surface dimensions are in pixels, up to 4096 per side. Pointer positions scale to the backing canvas. Listen for canvaschange with the stroke count. Use canvasexport for the PNG data URL. Drawings remain in memory.

## Navigation

- [sidebar](https://rustblocks.dev/docs?library=sidebar) uses `side_nav`. Pass labels and panel descriptions to Sidebar::new. Listen for sectionchange on the root to connect selection to a router.
- [tabs](https://rustblocks.dev/docs?library=tabs) uses `tab_group`. Use Tabs::new with label and content pairs. Arrow keys activate the adjacent tab. Listen for tabchange to sync the selected index.
- [breadcrumbs](https://rustblocks.dev/docs?library=breadcrumbs) uses `breadcrumb_trail`. Use Trail::new for ordered labels. The current position emits trailchange. Map the index to application routes inside your own handler.

## AI interfaces

- [agent](https://rustblocks.dev/docs?library=agent) uses `agent_run`. Pass ordered task labels to AgentRun::new. Handle agentchange notifications in your application. This component simulates progress and never runs tools or contacts a model.
- [artifacts](https://rustblocks.dev/docs?library=artifacts) uses `artifact_viewer`. Use Artifacts::new with version names and plain text. Render untrusted text as text only. The comparison shows changes against the previous version.
- [reasoning](https://rustblocks.dev/docs?library=reasoning) uses `decision_log`. Supply authored explanations and evidence references intended for readers. Use public summaries only. Do not collect private model reasoning or hidden prompts.

## Commerce

- [pricing](https://rustblocks.dev/docs?library=pricing) uses `plan_picker`. Store prices in integer US cents. Use the planchange event for a selection and validate every price again on your server.
- [cart](https://rustblocks.dev/docs?library=cart) uses `shopping_cart`. Use US cents and quantities from zero through 99. Treat cartchange as a UI signal only. Recheck availability and totals on your server.
- [checkout](https://rustblocks.dev/docs?library=checkout) uses `checkout_review`. Provide the subtotal in US cents and delivery choices. No financial or personal information is collected. Send the selection to your application for server validation before starting a real checkout.

## Collaboration

- [inbox](https://rustblocks.dev/docs?library=inbox) uses `message_inbox`. Provide a subject, message body and unread flag. All state is local until your application handles inboxchange. Render only messages the current user may read.
- [mentions](https://rustblocks.dev/docs?library=mentions) uses `mention_input`. Supply unique handles without the leading at sign. Listen for the mention event. Resolve permissions and notification recipients in your application.
- [reactions](https://rustblocks.dev/docs?library=reactions) uses `reaction_bar`. Pass counts that include the current viewer. Persist reactionchange events by index with an authenticated user ID in your app.

## Overlays

- [modal](https://rustblocks.dev/docs?library=modal) uses `confirm_modal`. Build a Modal with a trigger, heading, body and action. Handle modalchange events with the result. Keep the native dialog focus behavior.
- [drawer](https://rustblocks.dev/docs?library=drawer) uses `side_drawer`. Build a Drawer with a trigger, heading, body and action. Handle drawerchange events with the result. Keep the native dialog focus behavior.
- [popover](https://rustblocks.dev/docs?library=popover) uses `action_popover`. Build a Popover with a trigger, heading, body and action. Handle popoverchange events with the result. Use a browser with the Popover API.
