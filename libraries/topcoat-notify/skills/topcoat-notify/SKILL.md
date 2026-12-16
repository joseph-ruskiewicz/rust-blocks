---
name: topcoat-notify
description: Build or debug toasts, progress notices and notification centers in Rust apps using topcoat-notify and Topcoat.
---

# topcoat-notify

Dispatch notify on .tn with id, title, message, kind and optional progress from 0 to 100. Reuse the same ID through completion. Persist noticechange actions if read state should outlive the page.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add notification_center
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_notify::CSS` as a stylesheet and `crate::components::topcoat_notify::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::notification_center::notification_center;
use crate::components::topcoat_notify::{Center, Kind, Notice};

let mut inbox = Center::default();
inbox.push(Notice::new(
    "report", "Report ready", "Open downloads.", Kind::Success
)).unwrap();

view! {
    notification_center(center: inbox)
}
```

## Check the integration

Send progress then success with one ID. Check only one notice remains and read and dismiss actions reach the app.

[Documentation and demo](https://rustblocks.dev/notify) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-notify)
