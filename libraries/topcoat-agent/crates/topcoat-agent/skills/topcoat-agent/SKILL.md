---
name: topcoat-agent
description: Track task progress with pause, resume and cancellation controls in Rust applications using topcoat-agent and Topcoat.
---

# topcoat-agent

Pass ordered task labels to AgentRun::new. Handle agentchange notifications in your application. This component simulates progress and never runs tools or contacts a model.

## Add the component

This example targets topcoat-agent 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-agent
topcoat ui add agent_run --registry topcoat-agent
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_agent::CSS` as a stylesheet and `topcoat_agent::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::agent_run::agent_run;
use topcoat_agent::*;
let data = AgentRun::new(&["Read project notes","Group action items","Draft a weekly update"]);
view! {
    agent_run(data: data)
}
```

## Check the integration

Pause a run, verify that progress stops and cancel without completing the remaining steps.

[Documentation and demo](https://rustblocks.dev/agent) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-agent)
