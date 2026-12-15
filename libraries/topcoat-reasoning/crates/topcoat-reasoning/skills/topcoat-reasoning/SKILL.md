---
name: topcoat-reasoning
description: Show a reviewable decision summary with evidence and assumptions in Rust applications using topcoat-reasoning and Topcoat.
---

# topcoat-reasoning

Supply authored explanations and evidence references intended for readers. Use public summaries only. Do not collect private model reasoning or hidden prompts.

## Add the component

This example targets topcoat-reasoning 0.1.0. Check the app’s resolved version and copied source before adapting it. In a Topcoat 0.12 app with UI, Tailwind and a theme, run only the missing steps from the app directory.

```sh
cargo add topcoat-reasoning
topcoat ui add decision_log --registry topcoat-reasoning
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `topcoat_reasoning::CSS` as a stylesheet and `topcoat_reasoning::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::decision_log::decision_log;
use topcoat_reasoning::*;
let data = DecisionLog::new(&[("Decision","Add a second morning class."),("Evidence","Booking report shows 96% occupancy."),("Assumption","The instructor is available on Fridays.")]);
view! {
    decision_log(data: data)
}
```

## Check the integration

Filter entries by evidence and restore the entire record.

[Documentation and demo](https://rustblocks.dev/reasoning) · [Source](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-reasoning)
