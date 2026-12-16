---
name: topcoat-datepicker
description: Pick a single date or range with local times and presets in Rust applications using topcoat-datepicker and Topcoat.
---

# topcoat-datepicker

Dates use ISO calendar strings and times use local wall time. Use block for blackout dates. A blocked day invalidates the whole range. Listen for datechange with start, end, time and valid. Resolve time zones in your app.

## Add the component

This example targets topcoat-datepicker 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-datepicker
topcoat ui add date_picker --registry topcoat-datepicker
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_datepicker::CSS` as a stylesheet and `topcoat_datepicker::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::date_picker::date_picker;
use topcoat_datepicker::Picker;
let mut picker=Picker::new("Publication date");
picker.block("2027-01-01");
view! {
    date_picker(data: picker)
}
```

## Check the integration

Test reversed ranges, blocked dates, a locale switch and a next-week preset.

[Documentation and demo](https://rustblocks.dev/datepicker) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-datepicker)
