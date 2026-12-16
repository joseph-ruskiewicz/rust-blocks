---
name: topcoat-presence
description: Show online teammates, live cursors and editing status in Rust applications using topcoat-presence and Topcoat.
---

# topcoat-presence

Open a second tab to see a peer in the same browser. Set data-remote on the section before initialization for a custom transport. Forward presencechange details to peers and dispatch presenceapply on receipt. Positions are fractions of the surface. Peers expire after 12 seconds. Display names are not authenticated.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add presence_bar
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_presence::CSS` as a stylesheet and `crate::components::topcoat_presence::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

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

[Documentation and demo](https://rustblocks.dev/presence) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-presence)
