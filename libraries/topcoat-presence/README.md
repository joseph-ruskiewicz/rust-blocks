# Topcoat Presence

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Show online teammates, live cursors and editing status.

[Live demo and documentation](https://topcoat-blocks.dev/presence)

[![Topcoat Presence demo](../../docs/screenshots/presence.jpg)](https://topcoat-blocks.dev/presence)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add presence_bar
```

Import `crate::components::presence_bar::presence_bar`. Serve `crate::components::topcoat_presence::CSS` as a stylesheet and `crate::components::topcoat_presence::JS` as a deferred script. See the [demo routes](site/src/presence.rs).

```rust
use crate::components::topcoat_presence::Room;
let room = Room::new("Launch room", "Mara");
// Inside view!
presence_bar(data: room)
```

Open a second tab to see a peer in the same browser. Set data-remote on the section before initialization for a custom transport. Forward presencechange details to peers and dispatch presenceapply on receipt. Positions are fractions of the surface. Peers expire after 12 seconds. Display names are not authenticated.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39532 cargo run --locked
```

Open http://127.0.0.1:39532/presence. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p presence-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/presence.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
