---
name: topcoat-agent
description: Track task progress with pause, resume and cancellation controls in Rust applications using topcoat-agent and Topcoat.
---

# topcoat-agent

Pass ordered task labels to AgentRun::new. Handle agentchange notifications in your application. This component simulates progress and never runs tools or contacts a model.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add agent_run
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_agent::CSS` as a stylesheet and `crate::components::topcoat_agent::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::agent_run::agent_run;
use crate::components::topcoat_agent::*;
let data = AgentRun::new(&["Read project notes","Group action items","Draft a weekly update"]);
view! {
    agent_run(data: data)
}
```

## Check the integration

Pause a run, verify that progress stops and cancel without completing the remaining steps.

[Documentation and demo](https://rustblocks.dev/agent) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-agent)
