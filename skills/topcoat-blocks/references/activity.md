---
description: Group, filter and export a project activity history in Rust applications using topcoat-activity and Topcoat.
---

# topcoat-activity

Send activityadd with an id, actor, action, target and time in Unix milliseconds. Actions are Commented, Moved, Resolved, Reopened, Reacted or Created. Events group by local day. This view is not a tamper-proof audit log. Keep authoritative events on the server.

## Add the component

```sh
topcoat-blocks add activity_feed
```

Serve `crate::components::topcoat_activity::CSS` as a stylesheet and `crate::components::topcoat_activity::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::activity_feed::activity_feed;
use crate::components::topcoat_activity::{Feed,Action};
let mut feed=Feed::default();
feed.record("1","Maya",Action::Created,"Cover illustration",1797240000000);
view! {
    activity_feed(data: feed)
}
```

## Check the integration

Test filtering by actor and action, duplicate IDs, descending timestamps and exported JSON.

[Documentation and demo](https://topcoat-blocks.dev/activity) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-activity)
