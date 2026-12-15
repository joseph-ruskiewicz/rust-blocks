# Rust Blocks

Choose from 50 Topcoat libraries using one Cargo dependency. Each library is also available as its own `topcoat-*` crate. The default feature set is empty.

## Install selected libraries

In a Topcoat 0.12 app with UI and Tailwind initialized, run

```sh
cargo add rust-blocks --features gantt,media
topcoat ui add gantt_chart media_gallery --registry rust-blocks
```

Use the Cargo name `rust-blocks` and the Rust import path `rust_blocks`.

```rust
# #[cfg(feature = "gantt")]
# {
use rust_blocks::gantt::{Schedule, Task};

let plan = Schedule::new(vec![
    Task::new("Design", 0, 3, 50, &[]),
    Task::new("Launch", 0, 0, 0, &[0]),
]).unwrap();
assert_eq!(plan.tasks()[1].start, 3);
# }
```

Import `crate::components::gantt_chart::gantt_chart` and use `gantt_chart(data: plan)` inside a Topcoat view. Serve `rust_blocks::gantt::CSS` and `rust_blocks::gantt::JS` on the page as a stylesheet and deferred script. Follow the individual library guides for any additional assets or server routes.

## Team collaboration

```sh
cargo add rust-blocks --features comments,presence,activity
topcoat ui add comment_thread presence_bar activity_feed --registry rust-blocks
```

The [team workspace](https://rustblocks.dev/workspace) connects these components to a board and an inbox. Use stable task IDs for discussions. The example relay is temporary and names are self-reported.

## Review documents

```sh
cargo add rust-blocks --features pdf,image,signature
topcoat ui add pdf_viewer image_editor signature_pad --registry rust-blocks
```

Serve each module’s CSS and JS. Expose `rust_blocks::pdf::{PDFJS, WORKER, WRITER}` as JavaScript at `/pdf/reader.mjs`, `/pdf/worker.mjs` and `/pdf/writer.mjs`, respectively. The [document review template](https://rustblocks.dev/review) shows how to place an image or visual signature on a PDF. Visual signatures do not authenticate the signer.

The package includes the integration guide at `skills/rust-blocks/SKILL.md`. [Download the skill](https://rustblocks.dev/skills/rust-blocks.zip) to install it in your project’s `.agents/skills/` directory.

## Enable everything

```sh
cargo add rust-blocks --features all
topcoat ui add gantt_chart drawing_board media_gallery --registry rust-blocks
```

The `all` feature enables every library. The Topcoat CLI copies only the components you request and their dependencies into `src/components`. The registry lists all 84 components regardless of enabled features. Enable the matching Cargo feature before using a component. Prompt and Editor include source-only views.

Prompt views that use icons require Topcoat’s `icon-iconify` feature in dependencies and build-dependencies. Stage Lucide icons in `build.rs` as shown in the [example build script](https://github.com/joseph-ruskiewicz/rust-blocks/blob/main/build.rs). Prompt’s Markdown renderer gets its parser through the `prompt` feature.

The Upload component is `file_upload`. Prompt’s attachment drop zone is `prompt_file_upload` and its function remains `file_upload`. The separate registries keep their original names.

## Features

Use any combination of `activity`, `auth`, `calendar`, `canvas`, `code`, `color`, `command`, `comments`, `databuilder`, `datepicker`, `diff`, `dock`, `editor`, `files`, `filters`, `flow`, `forms`, `gantt`, `gauge`, `graph`, `grid`, `heatmap`, `image`, `inspector`, `kanban`, `layout`, `map`, `markdown`, `media`, `metrics`, `notify`, `onboarding`, `pdf`, `pivot`, `presence`, `prompt`, `query`, `report`, `select`, `settings`, `sheet`, `signature`, `slides`, `sparkline`, `terminal`, `timeline`, `tour`, `tree`, `upload` and `whiteboard`.

## Existing projects

Keep your individual dependencies if your app already uses them. Components installed through a standalone registry import that crate directly. To migrate, preserve your edits, enable its feature and change the component imports from, for example, `topcoat_grid::Grid` to `rust_blocks::grid::Grid` before removing the original dependency.

[Component catalog and installation](https://rustblocks.dev/rust-blocks) · [Live examples](https://rustblocks.dev/#examples) · [Agent skills](https://rustblocks.dev/skills/all.zip)

MIT licensed.
