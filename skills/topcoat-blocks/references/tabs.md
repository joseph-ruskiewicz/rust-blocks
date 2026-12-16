---
description: Switch accessible panels with arrow keys and Home or End in Rust applications using topcoat-tabs and Topcoat.
---

# topcoat-tabs

Use Tabs::new with label and content pairs. Arrow keys activate the adjacent tab. Listen for tabchange to sync the selected index.

## Add the component

```sh
topcoat-blocks add tab_group
```

Serve `crate::components::topcoat_tabs::CSS` as a stylesheet and `crate::components::topcoat_tabs::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::tab_group::tab_group;
use crate::components::topcoat_tabs::*;
let data = Tabs::new(&[("Summary","Launch the fall collection"),("Tasks","Finish product photography"),("Notes","Review samples on Tuesday")],0).unwrap();
view! {
    tab_group(data: data)
}
```

## Check the integration

Check wrapping focus, a single visible panel and independent tab groups.

[Documentation and demo](https://topcoat-blocks.dev/tabs) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tabs)
