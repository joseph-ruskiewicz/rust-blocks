# topcoat-calendar

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

[Documentation and live demo](https://topcoat-blocks.dev/calendar)

A two-month date range picker for Topcoat. Choose two days in either order,
enter dates directly, or use Last 7 days, Last 30 days, Month to date or Last
month. The picker submits ordinary GET requests and works without JavaScript.

[![Topcoat Calendar demo](../../docs/screenshots/calendar.jpg)](https://topcoat-blocks.dev/calendar)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add date_range_picker
```

The component installs as editable Rust. The core library uses time::Date
and needs Rust 1.88+. Your app supplies today's date in its own time zone.

```rust
use std::collections::HashMap;
use topcoat::router::parse_query_params;
use crate::components::topcoat_calendar::Picker;
use crate::components::date_range_picker::date_range_picker;

// Inside a Topcoat page with a Date named today
let query = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
let picker = Picker::from_query(today, &query, 366);
let dates = picker.range;
let comparison = dates.previous().filter(|_| picker.compare);
view! { date_range_picker(state: picker) }
```

Both endpoints count. A seven-day range ending on January 3 starts December 28.
The previous period ends December 27 and has the same length. A pending first
click leaves the report unchanged until the second click. Invalid or oversized
ranges show an error and fall back to the last 30 days or the configured limit,
whichever is shorter. Use a positive limit.

The picker owns start, end, preset, compare, month, move, pick and pending.
For other forms on the page, carry start, end and compare forward as hidden
inputs. The demo's edited Grid component shows how.


## Run the demo

The demo imports the Rust files in [components/](components/) and [helpers/](helpers/) directly.

Use Rust 1.99+ and Topcoat CLI 0.12.x.
The demo also uses local chart and grid helpers. The picker works on its own.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39404 cargo run
```

Open http://127.0.0.1:39404/calendar to explore simulated daily visits in UTC.
The selected dates drive the line chart and data grid. Sorting, searching
and paging the grid preserve the report dates.

Run `cargo test --locked -p calendar-demo` from the workspace root for range and
month calculations.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/calendar.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
