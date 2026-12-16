---
description: Build a sign-in and account menu around your identity provider in Rust applications using topcoat-auth and Topcoat.
---

# topcoat-auth

This is presentation only. It collects no passwords and grants no access. Handle authrequest to start your provider flow and authlogout to end the server session. Dispatch authstate with a display name only after your backend confirms a session. Preview mode simulates a local account.

## Add the component

```sh
topcoat-blocks add auth_panel
```

Serve `crate::components::topcoat_auth::CSS` as a stylesheet and `crate::components::topcoat_auth::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::auth_panel::auth_panel;
use crate::components::topcoat_auth::Providers;
let providers=Providers::new(&["Company SSO","GitHub"]);
view! {
    auth_panel(data: providers)
}
```

## Check the integration

Verify failed and signed-in states and logout. Keep preview disabled in deployed applications and enforce authorization independently of the UI.

[Documentation and demo](https://topcoat-blocks.dev/auth) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-auth)
