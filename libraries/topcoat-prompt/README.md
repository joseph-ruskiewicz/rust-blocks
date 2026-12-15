# topcoat-prompt

Install editable components with the [Topcoat Blocks CLI](../../crates/topcoat-blocks). Use `topcoat-blocks add message prompt_input` in your app. The crate-based instructions below cover existing projects.

[![crates.io](https://img.shields.io/crates/v/topcoat-prompt.svg)](https://crates.io/crates/topcoat-prompt)
[![Documentation](https://img.shields.io/badge/docs-live_examples-087e75.svg)](https://rustblocks.dev/prompt/docs/introduction)
[![CI](https://github.com/joseph-ruskiewicz/topcoat-prompt/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/joseph-ruskiewicz/topcoat-prompt/actions/workflows/ci.yml)
[![MIT license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/joseph-ruskiewicz/topcoat-prompt/blob/main/LICENSE)

**28 AI chat components for [Topcoat](https://github.com/tokio-rs/topcoat), written in Rust.**
Stream Markdown, show tool calls, and let people switch between answers.
The Topcoat CLI copies the components you choose into your app as editable Rust source.
Your app manages the conversation and calls the model.

[Website](https://rustblocks.dev/prompt) ·
**[Watch the 40-second demo](https://rustblocks.dev/prompt/showcase)** ·
[Try the chat without an API key](https://rustblocks.dev/prompt/full/chat-app) ·
[Installation guide](https://rustblocks.dev/prompt/docs/installation) ·
[Browse examples](https://rustblocks.dev/prompt/blocks)

[![A chat streams a Rust cache lookup, then plots API response times with and without caching.](https://raw.githubusercontent.com/joseph-ruskiewicz/topcoat-prompt/main/media/showcase.gif)](https://rustblocks.dev/prompt/showcase)

The demo uses simulated data. The chart comes from [topcoat-graph](https://crates.io/crates/topcoat-graph).
[See how the chart fits into a reply](https://rustblocks.dev/prompt/blocks#block_chart_answer).

## Install from crates.io

[topcoat-prompt on crates.io](https://crates.io/crates/topcoat-prompt)

In a Topcoat app with a theme, Tailwind, and Lucide icons already set up, run these commands.

```sh
cargo add topcoat-prompt
topcoat ui add conversation message prompt_input --registry topcoat-prompt
```

The CLI installs the components and their built-in dependencies under `src/components/`.
They use your theme’s light and dark colors. Keep `topcoat-prompt` as a direct dependency
so the CLI can find the registry. The registry itself adds no runtime code.

[See a working conversation with a prompt input](https://rustblocks.dev/prompt/blocks#block_conversation_prompt_input).

### Setting up a new app

The examples use Rust 1.99 or later and Topcoat 0.12.1. From your app’s root, install
the CLI if needed, then add the dependencies and initialize the neutral theme.

```sh
cargo install topcoat-cli --version 0.12.1 --locked
cargo add topcoat --features ui,tailwind,icon-iconify
cargo add topcoat --build --no-default-features --features tailwind,icon-iconify
topcoat ui init --theme neutral
```

Build the stylesheet and stage the Lucide icons in `build.rs`.

```rust
fn main() {
    topcoat::tailwind::BuildConfig::new()
        .input("styles.css")
        .render()
        .unwrap();
    topcoat::icon::iconify::BuildConfig::new()
        .icon_set("lucide")
        .stage()
        .unwrap();
}
```

Run the [quick start](#quick-start) commands to install the three chat components.
To install all 28 instead, include the Markdown renderer.

```sh
cargo add topcoat-prompt
cargo add pulldown-cmark --no-default-features --features html
topcoat ui add --all --registry topcoat-prompt
```

### Install from a local checkout

If you’re editing the library, clone [topcoat-prompt](https://github.com/joseph-ruskiewicz/topcoat-prompt) beside your app. From your app directory, use the local crate instead.

```sh
cargo add --path ../topcoat-prompt/crates/topcoat-prompt
topcoat ui add conversation message prompt_input --registry topcoat-prompt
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
cargo add pulldown-cmark --no-default-features --features html
topcoat ui add markdown --registry topcoat-prompt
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

Edit the source in `crates/topcoat-prompt/src/components/`. List new components in
`crates/topcoat-prompt/registry.toml`. After editing, reinstall the component in the site.
This example refreshes `message` from the workspace root.

```sh
(cd site && topcoat ui add message --registry topcoat-prompt --overwrite)
cargo test --workspace
```

Tests check that installed sources match the registry and that examples cover the public
API. Run `cargo test -p site concurrent_fake_streams` to exercise 32 simultaneous streams
or `cargo bench -p site --bench render` to benchmark Markdown and highlighting.

The registry files sit outside the crate’s module tree, so format them separately.

```sh
rustfmt --edition 2024 crates/topcoat-prompt/src/components/*.rs
(cd crates/topcoat-prompt && topcoat fmt)
```

## License

[MIT](https://github.com/joseph-ruskiewicz/topcoat-prompt/blob/main/LICENSE).
This community project is independent of Topcoat and tokio-rs.
