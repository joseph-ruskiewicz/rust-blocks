---
name: topcoat-inbox
description: Search messages, filter unread conversations and archive threads in Rust applications using topcoat-inbox and Topcoat.
---

# topcoat-inbox

Provide a subject, message body and unread flag. All state is local until your application handles inboxchange. Render only messages the current user may read.

## Add the component

This example targets topcoat-inbox 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-inbox
topcoat ui add message_inbox --registry topcoat-inbox
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_inbox::CSS` as a stylesheet and `topcoat_inbox::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::message_inbox::message_inbox;
use topcoat_inbox::*;
let data = Inbox{messages:vec![("Design review".into(),"Can we move the review to Thursday?".into(),true),("Weekly report".into(),"Traffic is up 8% this week.".into(),false),("Artwork".into(),"Your prints are ready.".into(),true)]};
view! {
    message_inbox(data: data)
}
```

## Check the integration

Check search, changing the unread filter and restoring an archived message.

[Documentation and demo](https://rustblocks.dev/inbox) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-inbox)
