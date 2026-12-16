---
name: topcoat-timeline
description: Build or debug Gantt timelines with task dependencies and rescheduling in Rust apps using topcoat-timeline and Topcoat.
---

# topcoat-timeline

Use stable task IDs in .after and calendar days for duration. Apply Schedule::reschedule for changes and reconcile timelinechange detail.tasks using ISO dates. Earlier starts can preserve slack.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add project_timeline
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_timeline::CSS` as a stylesheet and `crate::components::topcoat_timeline::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::project_timeline::project_timeline;
use crate::components::topcoat_timeline::{Date, Month, Schedule, Task};

let start = Date::from_calendar_date(2027, Month::April, 5).unwrap();
let schedule = Schedule::new(vec![
    Task::new(1, "Design", start, 3).progress(80),
    Task::new(2, "Build", start, 5).after(1)
]).unwrap();

view! {
    project_timeline(title: String::from("Plan"),
        schedule: schedule)
}
```

## Check the integration

Schedule across a weekend and delay a predecessor. Verify dependents start no earlier than the day after it finishes.

[Documentation and demo](https://rustblocks.dev/timeline) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-timeline)
