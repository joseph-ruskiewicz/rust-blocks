# topcoat-prompt

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

**28 AI chat components for [Topcoat](https://github.com/tokio-rs/topcoat), written in Rust.**
Stream Markdown, show tool calls, and let people switch between answers.
The Topcoat Blocks CLI copies the components you choose into your app as editable Rust source.
Your app manages the conversation and calls the model.

[Website](https://rustblocks.dev/prompt) ·
**[Watch the 40-second demo](https://rustblocks.dev/prompt/showcase)** ·
[Try the chat without an API key](https://rustblocks.dev/prompt/full/chat-app) ·
[Installation guide](https://rustblocks.dev/prompt/docs/installation) ·
[Browse examples](https://rustblocks.dev/prompt/blocks)

[![A chat streams a Rust cache lookup, then plots API response times with and without caching.](https://raw.githubusercontent.com/joseph-ruskiewicz/topcoat-blocks/main/libraries/topcoat-prompt/media/showcase.gif)](https://rustblocks.dev/prompt/showcase)

The demo uses simulated data. The chart comes from [the charts library](https://rustblocks.dev/graph).
[See how the chart fits into a reply](https://rustblocks.dev/prompt/blocks#block_chart_answer).

[![Topcoat Prompt demo](../../docs/screenshots/prompt.jpg)](https://rustblocks.dev/prompt)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) and run the component command in a themed Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add conversation message prompt_input
```

## Components

Each link opens a live example with Rust source, installation steps, and the component API.

| Use case | Components |
| --- | --- |
| Conversation | [`conversation`](https://rustblocks.dev/prompt/docs/conversation), [`message`](https://rustblocks.dev/prompt/docs/message), [`message_edit`](https://rustblocks.dev/prompt/docs/message_edit), [`branch_picker`](https://rustblocks.dev/prompt/docs/branch_picker), [`feedback_bar`](https://rustblocks.dev/prompt/docs/feedback_bar), [`system_message`](https://rustblocks.dev/prompt/docs/system_message) |
| Composer | [`prompt_input`](https://rustblocks.dev/prompt/docs/prompt_input), [`suggestion`](https://rustblocks.dev/prompt/docs/suggestion), [`model_selector`](https://rustblocks.dev/prompt/docs/model_selector), [`file_upload`](https://rustblocks.dev/prompt/docs/file_upload), [`attachment`](https://rustblocks.dev/prompt/docs/attachment) |
| Answer content | [`markdown`](https://rustblocks.dev/prompt/docs/markdown), [`code_block`](https://rustblocks.dev/prompt/docs/code_block), [`copy_button`](https://rustblocks.dev/prompt/docs/copy_button), [`image`](https://rustblocks.dev/prompt/docs/image), [`artifact`](https://rustblocks.dev/prompt/docs/artifact), [`diff`](https://rustblocks.dev/prompt/docs/diff), [`sources`](https://rustblocks.dev/prompt/docs/sources) |
| Reasoning and tools | [`reasoning`](https://rustblocks.dev/prompt/docs/reasoning), [`chain_of_thought`](https://rustblocks.dev/prompt/docs/chain_of_thought), [`steps`](https://rustblocks.dev/prompt/docs/steps), [`tool_call`](https://rustblocks.dev/prompt/docs/tool_call), [`tool_approval`](https://rustblocks.dev/prompt/docs/tool_approval) |
| Streaming status | [`loader`](https://rustblocks.dev/prompt/docs/loader), [`text_shimmer`](https://rustblocks.dev/prompt/docs/text_shimmer), [`thinking_bar`](https://rustblocks.dev/prompt/docs/thinking_bar) |
| Token counts | [`token_usage`](https://rustblocks.dev/prompt/docs/token_usage), [`context_meter`](https://rustblocks.dev/prompt/docs/context_meter) |

## Render a conversation

This example uses the three quick-start components plus `markdown`. If you installed
only the quick-start components, add Markdown first.

```sh
topcoat-blocks add markdown
```

Your app supplies `messages`, a `draft` signal, the current prompt `status`, and a
`send` procedure that returns whether it accepted the message. Set `disable_images: true`
to show image descriptions without fetching remote images.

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

## Try the demos

The [sample chat](https://rustblocks.dev/prompt/full/chat-app) uses a local fake model.
A Tokio task streams reasoning, tool calls, Markdown, and sources. Try stopping a reply,
regenerating it, or reloading while it streams.

The [live model demo](https://rustblocks.dev/prompt/full/live) uses your Anthropic or
OpenAI API key. The server holds the key in memory for your session and sends it only
to the provider you choose. **Your provider bills your account for the requests.**

The live demo allows five replies per turn and 256 KiB of conversation content per
session. You can switch between versions of the most recent reply until you send
another message.

## Development

The [docs site](https://rustblocks.dev/prompt/docs/introduction) installs all 28 components.
Run it locally with the fake API to test both providers without paid requests.

```sh
cd site
DEMO_FAKE_API=1 topcoat dev
```

The site renders each example from `site/src/examples/` and displays the same file as
source. It builds the API tables from the component signatures and doc comments.
`site/src/catalog.rs` drives navigation and [llms.txt](https://rustblocks.dev/prompt/llms.txt).

Edit the source in `components/`. List new components in
`registry.toml`. Run the demo tests after editing.

```sh
cargo test --locked -p prompt-demo
```

Tests check that the demo imports each registered source and that examples cover the public
API. Run `cargo test -p prompt-demo concurrent_fake_streams` to exercise 32 simultaneous streams
or `cargo bench -p prompt-demo --bench render` to benchmark Markdown and highlighting.

Build the optional Docker image from `libraries/` with `docker build -f topcoat-prompt/Dockerfile .` so Docker can read the shared workspace and lockfile.

## License

[MIT](https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-prompt/LICENSE).
This community project is independent of Topcoat and tokio-rs.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/prompt.md) · [Download skill ZIP](https://rustblocks.dev/skills/topcoat-blocks.zip)
