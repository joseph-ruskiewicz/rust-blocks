# Topcoat Onboarding

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Track setup steps, prerequisites and completion progress.

[Live demo and documentation](https://rustblocks.dev/onboarding)

[![Topcoat Onboarding demo](../../docs/screenshots/onboarding.jpg)](https://rustblocks.dev/onboarding)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add onboarding_checklist
```

Import `crate::components::onboarding_checklist::onboarding_checklist`. Serve `crate::components::topcoat_onboarding::CSS` as a stylesheet and `crate::components::topcoat_onboarding::JS` as a deferred script. See the [demo routes](site/src/onboarding.rs).

```rust
use crate::components::topcoat_onboarding::Checklist;
let checklist=Checklist::new(&["Create a profile","Invite a teammate"]);
// Inside view!
onboarding_checklist(data: checklist)
```

Steps unlock in order. Set the completed prefix with complete. Listen for onboardingchange with the number done and the next step. Save progress outside the component when needed.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39546 cargo run --locked
```

Open http://127.0.0.1:39546/onboarding. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p onboarding-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex onboarding`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-onboarding/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-onboarding.zip)
