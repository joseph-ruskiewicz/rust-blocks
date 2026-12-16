---
description: Track setup steps, prerequisites and completion progress in Rust applications using topcoat-onboarding and Topcoat.
---

# topcoat-onboarding

Steps unlock in order. Set the completed prefix with complete. Listen for onboardingchange with the number done and the next step. Save progress outside the component when needed.

## Add the component

```sh
topcoat-blocks add onboarding_checklist
```

Serve `crate::components::topcoat_onboarding::CSS` as a stylesheet and `crate::components::topcoat_onboarding::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::onboarding_checklist::onboarding_checklist;
use crate::components::topcoat_onboarding::Checklist;
let checklist=Checklist::new(&["Create a profile","Invite a teammate"]);
view! {
    onboarding_checklist(data: checklist)
}
```

## Check the integration

Complete steps, reverse an earlier step and reset. Verify that later steps lock again.

[Documentation and demo](https://topcoat-blocks.dev/onboarding) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-onboarding)
