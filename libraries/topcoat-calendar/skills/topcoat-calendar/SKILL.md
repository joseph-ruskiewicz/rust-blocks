---
name: topcoat-calendar
description: Build or debug date range pickers, presets and comparison periods in Rust apps using topcoat-calendar and Topcoat.
---

# topcoat-calendar

Supply today in the reporting time zone. Filter the report with picker.range, keeping both endpoints. The first click sets a pending date. Carry start, end and compare through other GET forms.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add date_range_picker
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Supply today as a time::Date in the reporting time zone. Use a positive maximum range length.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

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

## Check the integration

Pick January 3 then December 28. Check that the previous seven days end December 27. Try a range over the configured limit and surface the picker error.

[Documentation and demo](https://rustblocks.dev/calendar) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-calendar)
