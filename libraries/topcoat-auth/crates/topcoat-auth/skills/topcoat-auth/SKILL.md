---
name: topcoat-auth
description: Build a sign-in and account menu around your identity provider in Rust applications using topcoat-auth and Topcoat.
---

# topcoat-auth

This is presentation only. It collects no passwords and grants no access. Handle authrequest to start your provider flow and authlogout to end the server session. Dispatch authstate with a display name only after your backend confirms a session. Preview mode simulates a local account.

## Add the component

This example targets topcoat-auth 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-auth
topcoat ui add auth_panel --registry topcoat-auth
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_auth::CSS` as a stylesheet and `topcoat_auth::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::auth_panel::auth_panel;
use topcoat_auth::Providers;
let providers=Providers::new(&["Company SSO","GitHub"]);
view! {
    auth_panel(data: providers)
}
```

## Check the integration

Verify failed and signed-in states and logout. Keep preview disabled in deployed applications and enforce authorization independently of the UI.

[Documentation and demo](https://rustblocks.dev/auth) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-auth)
