---
name: topcoat-presence
description: Show online teammates, live cursors and editing status in Rust applications using topcoat-presence and Topcoat.
---

# topcoat-presence

Open a second tab to see a peer in the same browser. Set data-remote on the section before initialization for a custom transport. Forward presencechange details to peers and dispatch presenceapply on receipt. Positions are fractions of the surface. Peers expire after 12 seconds. Display names are not authenticated.

## Add the component

This example targets topcoat-presence 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-presence
topcoat ui add presence_bar --registry topcoat-presence
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_presence::CSS` as a stylesheet and `topcoat_presence::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::presence_bar::presence_bar;
use topcoat_presence::Room;
let room = Room::new("Launch room", "Mara");
view! {
    presence_bar(data: room)
}
```

## Check the integration

Check two sessions, cursor position, editing status, disconnect and timeout. Never transmit the text being edited.

[Documentation and demo](https://rustblocks.dev/presence) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-presence)
