# Topcoat Notify

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Toasts, progress updates and a notification center.

[Live demo and documentation](https://topcoat-blocks.dev/notify)

[![Topcoat Notify demo](../../docs/screenshots/notify.jpg)](https://topcoat-blocks.dev/notify)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add notification_center
```

Import `crate::components::notification_center::notification_center`. Serve `crate::components::topcoat_notify::CSS` as a stylesheet and `crate::components::topcoat_notify::JS` as a deferred script. See the [demo routes](site/src/notify.rs).

```rust
use crate::components::topcoat_notify::{Center, Kind, Notice};

let mut inbox = Center::default();
inbox.push(Notice::new(
    "report", "Report ready", "Open downloads.", Kind::Success
)).unwrap();

// Inside view!
notification_center(center: inbox)
```

Send a CustomEvent named notify to .tn with detail containing id, title, message, kind (info, success, warning or error) and optional progress (0–100). Reuse the id to update a notice. Click a notice to toggle read status. The latest 50 notices stay in memory for this page. Listen for noticechange to save read and dismiss actions.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39473 cargo run --locked
```

Open http://127.0.0.1:39473/notify. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p notify-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/notify.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
