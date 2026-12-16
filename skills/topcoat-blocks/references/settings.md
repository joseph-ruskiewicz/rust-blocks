---
description: Edit grouped preferences and review unsaved changes in Rust applications using topcoat-settings and Topcoat.
---

# topcoat-settings

Listen for settingssave with name, theme and digest. settingsreset restores the current saved draft. The demo keeps preferences in memory. Store only validated values in your application.

## Add the component

```sh
topcoat-blocks add settings_panel
```

Serve `crate::components::topcoat_settings::CSS` as a stylesheet and `crate::components::topcoat_settings::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::settings_panel::settings_panel;
use crate::components::topcoat_settings::Preferences;
let preferences=Preferences::new("Beacon Studio");
view! {
    settings_panel(data: preferences)
}
```

## Check the integration

Change groups, discard edits, validate blank names and inspect the save event.

[Documentation and demo](https://topcoat-blocks.dev/settings) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-settings)
