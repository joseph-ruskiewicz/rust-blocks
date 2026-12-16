# Topcoat Reasoning

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Show a reviewable decision summary with evidence and assumptions.

[Live demo and documentation](https://rustblocks.dev/reasoning)

[![Topcoat Reasoning demo](../../docs/screenshots/reasoning.jpg)](https://rustblocks.dev/reasoning)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add decision_log
```

Import `crate::components::decision_log::decision_log`. Serve `crate::components::topcoat_reasoning::CSS` as a stylesheet and `crate::components::topcoat_reasoning::JS` as a deferred script. See the [demo routes](site/src/reasoning.rs).

```rust
use crate::components::topcoat_reasoning::*;
let data = DecisionLog::new(&[("Decision","Add a second morning class."),("Evidence","Booking report shows 96% occupancy."),("Assumption","The instructor is available on Fridays.")]);
// Inside view!
decision_log(data: data)
```

Supply authored explanations and evidence references intended for readers. Use public summaries only. Do not collect private model reasoning or hidden prompts.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39646 cargo run --locked
```

Open http://127.0.0.1:39646/reasoning. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p reasoning-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex reasoning`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-reasoning/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-reasoning.zip)
