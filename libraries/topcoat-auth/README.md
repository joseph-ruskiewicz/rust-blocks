# Topcoat Auth

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Build a sign-in and account menu around your identity provider.

[Live demo and documentation](https://rustblocks.dev/auth)

[![Topcoat Auth demo](../../docs/screenshots/auth.jpg)](https://rustblocks.dev/auth)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add auth_panel
```

Import `crate::components::auth_panel::auth_panel`. Serve `crate::components::topcoat_auth::CSS` as a stylesheet and `crate::components::topcoat_auth::JS` as a deferred script. See the [demo routes](site/src/auth.rs).

```rust
use crate::components::topcoat_auth::Providers;
let providers=Providers::new(&["Company SSO","GitHub"]);
// Inside view!
auth_panel(data: providers)
```

This is presentation only. It collects no passwords and grants no access. Handle authrequest to start your provider flow and authlogout to end the server session. Dispatch authstate with a display name only after your backend confirms a session. Preview mode simulates a local account.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39544 cargo run --locked
```

Open http://127.0.0.1:39544/auth. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p auth-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex auth`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-auth/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-auth.zip)
