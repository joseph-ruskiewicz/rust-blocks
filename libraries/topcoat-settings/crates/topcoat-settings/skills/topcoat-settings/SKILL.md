---
name: topcoat-settings
description: Edit grouped preferences and review unsaved changes in Rust applications using topcoat-settings and Topcoat.
---

# topcoat-settings

Listen for settingssave with name, theme and digest. settingsreset restores the current saved draft. The demo keeps preferences in memory. Store only validated values in your application.

## Add the component

This example targets topcoat-settings 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-settings
topcoat ui add settings_panel --registry topcoat-settings
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_settings::CSS` as a stylesheet and `topcoat_settings::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::settings_panel::settings_panel;
use topcoat_settings::Preferences;
let preferences=Preferences::new("Beacon Studio");
view! {
    settings_panel(data: preferences)
}
```

## Check the integration

Change groups, discard edits, validate blank names and inspect the save event.

[Documentation and demo](https://rustblocks.dev/settings) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-settings)
