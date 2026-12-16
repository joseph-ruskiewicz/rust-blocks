---
name: topcoat-comments
description: Anchor discussions to tasks with replies, mentions, reactions and resolution in Rust applications using topcoat-comments and Topcoat.
---

# topcoat-comments

Use one thread per anchor. Set data-author on the section to a display name. Listen for commentchange and replay its detail via commentapply on another instance. Send commentselect with a new anchor string to switch discussions. Authorize and persist changes on your server.

## Add the component

This example targets topcoat-comments 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-comments
topcoat ui add comment_thread --registry topcoat-comments
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_comments::CSS` as a stylesheet and `topcoat_comments::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::comment_thread::comment_thread;
use topcoat_comments::Thread;
let mut thread = Thread::new("Cover illustration");
thread.post(None, "Maya", "@Alex Review the crop?");
view! {
    comment_thread(data: thread)
}
```

## Check the integration

Post a mention, reply, react, resolve and reopen. Switch anchors and verify that threads remain separate.

[Documentation and demo](https://rustblocks.dev/comments) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-comments)
