# Topcoat Gantt

Plan tasks with dependencies, milestones and progress.

[Live demo and documentation](https://rustblocks.dev/gantt)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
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

Edit the registry component in crates/topcoat-gantt/registry/components. From site run `topcoat ui add gantt_chart --registry topcoat-gantt --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Agent skill](skills/topcoat-gantt/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-gantt.zip)
