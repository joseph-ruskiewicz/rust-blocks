---
name: topcoat-gantt
description: Plan tasks with dependencies, milestones and progress in Rust applications using topcoat-gantt and Topcoat.
---

# topcoat-gantt

Use zero-based days and earlier task indices for finish-to-start dependencies. Zero duration marks a milestone. Drag a bar or use the arrow keys. A delayed task pushes successors forward. Moving it back preserves their slack. Listen for ganttchange to save the updated rows.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add gantt_chart
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_gantt::CSS` as a stylesheet and `crate::components::topcoat_gantt::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::gantt_chart::gantt_chart;
use crate::components::topcoat_gantt::{Schedule, Task};
let plan = Schedule::new(vec![
    Task::new("Design", 0, 3, 50, &[]),
    Task::new("Launch", 3, 0, 0, &[0]),
]).unwrap();
view! {
    gantt_chart(data: plan)
}
```

## Check the integration

Delay a predecessor, verify the dependent tasks move, then reset. Check that independent tasks keep their start dates.

[Documentation and demo](https://rustblocks.dev/gantt) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-gantt)
