---
description: Show online teammates, live cursors and editing status in Rust applications using topcoat-presence and Topcoat.
---

# topcoat-presence

Open a second tab to see a peer in the same browser. Set data-remote on the section before initialization for a custom transport. Forward presencechange details to peers and dispatch presenceapply on receipt. Positions are fractions of the surface. Peers expire after 12 seconds. Display names are not authenticated.

## Add the component

```sh
topcoat-blocks add presence_bar
```

Serve `crate::components::topcoat_presence::CSS` as a stylesheet and `crate::components::topcoat_presence::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::presence_bar::presence_bar;
use crate::components::topcoat_presence::Room;
let room = Room::new("Launch room", "Mara");
view! {
    presence_bar(data: room)
}
```

## Check the integration

Check two sessions, cursor position, editing status, disconnect and timeout. Never transmit the text being edited.

[Documentation and demo](https://topcoat-blocks.dev/presence) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-presence)

## Collaborate on a board

Use the [workspace example](https://topcoat-blocks.dev/workspace) to combine comments, presence, activity, kanban and notify. Run `topcoat-blocks add comment_thread presence_bar activity_feed kanban_board notification_center`.

1. Anchor conversations to stable card IDs. Dispatch `commentselect` on selection. Persist `commentchange` operations by unique ID and replay with `commentapply`.
2. Use Presence with the default same-browser transport for tabs. For multiple browsers, set data-remote on the presence section before loading JS and forward `presencechange` to other sessions via `presenceapply`. Send editing state without draft text.
3. Derive `activityadd` and `notify` events from accepted changes. Use authenticated user IDs in production. The sample relay stores temporary events in one process and cannot guarantee persistence.
4. Verify two independent contexts see new tasks, moves, comments, mentions and cursor positions. Verify separate rooms stay isolated.
