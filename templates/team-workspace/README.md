# Team workspace

[Live demo](https://rustblocks.dev/workspace) · [Rust Blocks](https://rustblocks.dev/)

Use Rust 1.99 or newer and Topcoat 0.12. From the extracted folder run

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/workspace. Set a display name such as Maya. Select a card to discuss it. Move a task by dragging, with Alt and an arrow key, or with the Move to menu. Create cards with New card.

## Try a shared room

1. Select Share room to send existing changes and future updates to an in-memory server. Copy the link to another browser and enter a second name such as Leo.
2. Move your cursor over the board. Post a comment with @Leo. Check the second browser’s Inbox, reply, then resolve or reopen the thread.
3. Use Activity to filter changes and export the visible events as JSON. That export doesn't contain the text of comments.

Before sharing, the board stays in memory in your tab. Shared rooms use a random URL fragment as a bearer token. Anyone with the link can read and edit the room. Use sample data only. Display names are self-reported. Only posted comments, task changes, presence and cursor positions are shared. The editor sends an editing flag while focused. Leave pauses sharing and Join resumes it, including queued changes.

The relay limits rooms to 12 participants and 200 changes. The process drops idle rooms after 20 minutes on the next request. A restart or a different server instance can lose shared state sooner. Open tabs resend missing events. Close all tabs to stop syncing. This demo uses polling. For production, replace the in-memory relay with authenticated access, durable shared storage and server-side authorization.

## Customize

The five editable components live under `site/src/components`. The template uses the Kanban markup and CSS with custom handlers for shared card creation and moves. Task IDs anchor comment threads. `init.js` chooses the board as the cursor surface before initializing Presence. `workspace.js` connects comment events to Activity and Notify. `relay.rs` serves POST /relay/sync. Serve over HTTPS or localhost for random IDs and clipboard access.

This example uses the individual crates. For an app using the combined registry, run

```sh
cargo add rust-blocks --features comments,presence,activity,kanban,notify
topcoat ui add comment_thread presence_bar activity_feed kanban_board notification_center --registry rust-blocks
```

Replace standalone imports such as `topcoat_comments::Thread` with `rust_blocks::comments::Thread`. Run `cargo test --locked` to check relay validation, deduplication and room isolation.
