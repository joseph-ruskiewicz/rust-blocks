# Topcoat Timeline

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Interactive Gantt charts with task dependencies.

[Live demo and documentation](https://topcoat-blocks.dev/timeline)

[![Topcoat Timeline demo](../../docs/screenshots/timeline.jpg)](https://topcoat-blocks.dev/timeline)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add project_timeline
```

Import `crate::components::project_timeline::project_timeline`. Serve `crate::components::topcoat_timeline::CSS` as a stylesheet and `crate::components::topcoat_timeline::JS` as a deferred script. See the [demo routes](site/src/timeline.rs).

```rust
use crate::components::topcoat_timeline::{Date, Month, Schedule, Task};

let start = Date::from_calendar_date(2027, Month::April, 5).unwrap();
let schedule = Schedule::new(vec![
    Task::new(1, "Design", start, 3).progress(80),
    Task::new(2, "Build", start, 5).after(1)
]).unwrap();

// Inside view!
project_timeline(title: String::from("Plan"),
    schedule: schedule)
```

Task durations include weekends. Dependencies use the day after a predecessor finishes. Moving work earlier preserves slack. Schedule::reschedule updates dependent dates and rejects invalid changes. Listen for timelinechange to read event.detail.tasks with ISO dates. Reset restores the sample schedule.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39442 cargo run --locked
```

Open http://127.0.0.1:39442/timeline. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p timeline-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/timeline.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
