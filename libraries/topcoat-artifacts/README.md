# Topcoat Artifacts

Inspect, compare and download versioned text artifacts.

[Live demo and documentation](https://rustblocks.dev/artifacts)

## Install

In a Topcoat UI app, run the [Topcoat Blocks CLI](../../crates/topcoat-blocks).

```sh
topcoat-blocks add artifact_viewer
```

Import `crate::components::artifact_viewer::artifact_viewer`. Serve `crate::components::topcoat_artifacts::CSS` as a stylesheet and `crate::components::topcoat_artifacts::JS` as a deferred script. See the [demo routes](site/src/artifacts.rs).

```rust
use crate::components::topcoat_artifacts::*;
let data = Artifacts::new(&[("Draft 1","New chart types are available."),("Draft 2","Explore three new chart types.\nStart with the weekly dashboard.")],1).unwrap();
// Inside view!
artifact_viewer(data: data)
```

Use Artifacts::new with version names and plain text. Render untrusted text as text only. The comparison shows changes against the previous version.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39645 cargo run --locked
```

Open http://127.0.0.1:39645/artifacts. Add ?embed=1 to hide navigation and docs.

## Development

Edit the registry component in crates/topcoat-artifacts/registry/components. From site run `topcoat ui add artifact_viewer --registry topcoat-artifacts --overwrite` to update the demo copy.

Run `cargo test --workspace --locked` from the libraries workspace. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

Install the project skill with `curl -fsSL https://rustblocks.dev/install.sh | sh -s -- codex artifacts`. Use `claude` or `gemini` for those clients.

[Agent skill](skills/topcoat-artifacts/SKILL.md) · [Download ZIP](https://rustblocks.dev/skills/topcoat-artifacts.zip)
