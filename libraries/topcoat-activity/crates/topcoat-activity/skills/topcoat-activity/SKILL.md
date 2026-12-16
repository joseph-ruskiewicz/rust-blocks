---
name: topcoat-activity
description: Group, filter and export a project activity history in Rust applications using topcoat-activity and Topcoat.
---

# topcoat-activity

Send activityadd with an id, actor, action, target and time in Unix milliseconds. Actions are Commented, Moved, Resolved, Reopened, Reacted or Created. Events group by local day. This view is not a tamper-proof audit log. Keep authoritative events on the server.

## Add the component

This example targets topcoat-activity 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-activity
topcoat ui add activity_feed --registry topcoat-activity
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_activity::CSS` as a stylesheet and `topcoat_activity::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::activity_feed::activity_feed;
use topcoat_activity::{Feed,Action};
let mut feed=Feed::default();
feed.record("1","Maya",Action::Created,"Cover illustration",1797240000000);
view! {
    activity_feed(data: feed)
}
```

## Check the integration

Test filtering by actor and action, duplicate IDs, descending timestamps and exported JSON.

[Documentation and demo](https://rustblocks.dev/activity) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-activity)
