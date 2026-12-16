# Topcoat Gantt

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Plan tasks with dependencies, milestones and progress.

[Live demo and documentation](https://topcoat-blocks.dev/gantt)

[![Topcoat Gantt demo](../../docs/screenshots/gantt.jpg)](https://topcoat-blocks.dev/gantt)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add gantt_chart
```

Import `crate::components::gantt_chart::gantt_chart`. Serve `crate::components::topcoat_gantt::CSS` as a stylesheet and `crate::components::topcoat_gantt::JS` as a deferred script. See the [demo routes](site/src/gantt.rs).

```rust
use crate::components::topcoat_gantt::{Schedule, Task};
let plan = Schedule::new(vec![
    Task::new("Design", 0, 3, 50, &[]),
    Task::new("Launch", 3, 0, 0, &[0]),
]).unwrap();
// Inside view!
gantt_chart(data: plan)
```

Use zero-based days and earlier task indices for finish-to-start dependencies. Zero duration marks a milestone. Drag a bar or use the arrow keys. A delayed task pushes successors forward. Moving it back preserves their slack. Listen for ganttchange to save the updated rows.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39511 cargo run --locked
```

Open http://127.0.0.1:39511/gantt. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p gantt-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/gantt.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
