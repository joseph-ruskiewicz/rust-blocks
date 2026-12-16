---
description: Pick a single date or range with local times and presets in Rust applications using topcoat-datepicker and Topcoat.
---

# topcoat-datepicker

Dates use ISO calendar strings and times use local wall time. Use block for blackout dates. A blocked day invalidates the whole range. Listen for datechange with start, end, time and valid. Resolve time zones in your app.

## Add the component

```sh
topcoat-blocks add date_picker
```

Serve `crate::components::topcoat_datepicker::CSS` as a stylesheet and `crate::components::topcoat_datepicker::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::date_picker::date_picker;
use crate::components::topcoat_datepicker::Picker;
let mut picker=Picker::new("Publication date");
picker.block("2027-01-01");
view! {
    date_picker(data: picker)
}
```

## Check the integration

Test reversed ranges, blocked dates, a locale switch and a next-week preset.

[Documentation and demo](https://topcoat-blocks.dev/datepicker) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-datepicker)
