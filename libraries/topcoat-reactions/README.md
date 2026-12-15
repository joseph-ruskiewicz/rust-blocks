# Topcoat Reactions

Toggle named reactions and update counts for one viewer.

[Live demo and documentation](https://rustblocks.dev/reactions)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add reaction_bar
```

Import `crate::components::reaction_bar::reaction_bar`. Serve `crate::components::topcoat_reactions::CSS` as a stylesheet and `crate::components::topcoat_reactions::JS` as a deferred script. See the [demo routes](site/src/reactions.rs).

```rust
use crate::components::topcoat_reactions::*;
let data = Reactions{counts:vec![("Like".into(),8,false),("Celebrate".into(),3,true),("Helpful".into(),0,false)]};
// Inside view!
reaction_bar(data: data)
```

Pass counts that include the current viewer. Persist reactionchange events by index with an authenticated user ID in your app.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39652 cargo run --locked
```

Open http://127.0.0.1:39652/reactions. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-reactions/registry/components. From site run `topcoat ui add reaction_bar --registry topcoat-reactions --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the libraries workspace. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex reactions`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-reactions/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-reactions.zip)
