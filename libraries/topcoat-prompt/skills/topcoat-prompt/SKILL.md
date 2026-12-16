---
name: topcoat-prompt
description: Build or debug AI conversations, streamed Markdown, tool calls and answer branches in Rust apps using topcoat-prompt and Topcoat.
---

# topcoat-prompt

Use conversation and message for history, prompt_input for drafts, tool_call for tool state and branch_picker for alternatives. Install optional parts by component name. Keep model calls and stream state in the app. Update the active answer as chunks arrive.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add conversation message prompt_input
topcoat-blocks add markdown
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Enable icon-iconify and stage Lucide icons in build.rs. Import the installed component functions and Topcoat view and attributes macros. Supply messages with role and text, a draft signal, prompt status and an async send procedure returning acceptance.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
view! {
    conversation(
        conversation_content(
            for entry in messages {
                message(
                    role: entry.role,
                    message_content(markdown(source: &entry.text, disable_images: true))
                )
            }
        )
    )
    prompt_input(
        attrs: attributes! {
            @submit=$(async |e: Event| {
                e.prevent_default();
                let accepted = send(draft.get()).await;
                if accepted {
                    draft.set("".to_owned());
                }
            })
        },
        prompt_input_textarea(
            attrs: attributes! {
                :value=$(draft.get())
                @input=$(|e: Event| draft.set(e.target.value))
            }
        )
        prompt_input_toolbar(
            prompt_input_tools()
            prompt_input_submit(status: status, disabled: $(draft.get().trim().is_empty()))
        )
    )
}
```

## Check the integration

Reject a send and confirm the draft remains. Stop a stream, switch branches and verify late chunks stay with the original answer.

[Documentation and demo](https://rustblocks.dev/prompt) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-prompt)
