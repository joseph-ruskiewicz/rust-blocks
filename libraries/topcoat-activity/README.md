# Topcoat Activity

Group, filter and export a project activity history.

[Live demo and documentation](https://rustblocks.dev/activity)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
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

Edit the registry component in crates/topcoat-activity/registry/components. From site run `topcoat ui add activity_feed --registry topcoat-activity --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the checkout. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Agent skill](skills/topcoat-activity/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-activity.zip)
