---
name: topcoat-onboarding
description: Track setup steps, prerequisites and completion progress in Rust applications using topcoat-onboarding and Topcoat.
---

# topcoat-onboarding

Steps unlock in order. Set the completed prefix with complete. Listen for onboardingchange with the number done and the next step. Save progress outside the component when needed.

## Add the component

This example targets topcoat-onboarding 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-onboarding
topcoat ui add onboarding_checklist --registry topcoat-onboarding
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_onboarding::CSS` as a stylesheet and `topcoat_onboarding::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::onboarding_checklist::onboarding_checklist;
use topcoat_onboarding::Checklist;
let checklist=Checklist::new(&["Create a profile","Invite a teammate"]);
view! {
    onboarding_checklist(data: checklist)
}
```

## Check the integration

Complete steps, reverse an earlier step and reset. Verify that later steps lock again.

[Documentation and demo](https://rustblocks.dev/onboarding) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-onboarding)
