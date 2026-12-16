---
name: topcoat-auth
description: Build a sign-in and account menu around your identity provider in Rust applications using topcoat-auth and Topcoat.
---

# topcoat-auth

This is presentation only. It collects no passwords and grants no access. Handle authrequest to start your provider flow and authlogout to end the server session. Dispatch authstate with a display name only after your backend confirms a session. Preview mode simulates a local account.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add auth_panel
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_auth::CSS` as a stylesheet and `crate::components::topcoat_auth::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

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

[Documentation and demo](https://rustblocks.dev/auth) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-auth)
