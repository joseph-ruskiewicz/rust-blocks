# Topcoat Activity

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Group, filter and export a project activity history.

[Live demo and documentation](https://topcoat-blocks.dev/activity)

[![Topcoat Activity demo](../../docs/screenshots/activity.jpg)](https://topcoat-blocks.dev/activity)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add activity_feed
```

Import `crate::components::activity_feed::activity_feed`. Serve `crate::components::topcoat_activity::CSS` as a stylesheet and `crate::components::topcoat_activity::JS` as a deferred script. See the [demo routes](site/src/activity.rs).

```rust
use crate::components::topcoat_activity::{Feed,Action};
let mut feed=Feed::default();
feed.record("1","Maya",Action::Created,"Cover illustration",1797240000000);
// Inside view!
activity_feed(data: feed)
```

Send activityadd with an id, actor, action, target and time in Unix milliseconds. Actions are Commented, Moved, Resolved, Reopened, Reacted or Created. Events group by local day. This view is not a tamper-proof audit log. Keep authoritative events on the server.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39533 cargo run --locked
```

Open http://127.0.0.1:39533/activity. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p activity-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/activity.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
