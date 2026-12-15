# Topcoat Settings

Edit grouped preferences and review unsaved changes.

[Live demo and documentation](https://rustblocks.dev/settings)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add settings_panel
```

Import `crate::components::settings_panel::settings_panel`. Serve `crate::components::topcoat_settings::CSS` as a stylesheet and `crate::components::topcoat_settings::JS` as a deferred script. See the [demo routes](site/src/settings.rs).

```rust
use crate::components::topcoat_settings::Preferences;
let preferences=Preferences::new("Beacon Studio");
// Inside view!
settings_panel(data: preferences)
```

Listen for settingssave with name, theme and digest. settingsreset restores the current saved draft. The demo keeps preferences in memory. Store only validated values in your application.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39545 cargo run --locked
```

Open http://127.0.0.1:39545/settings. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-settings/registry/components. From site run `topcoat ui add settings_panel --registry topcoat-settings --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex settings`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-settings/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-settings.zip)
