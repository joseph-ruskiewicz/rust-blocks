---
name: topcoat-report
description: Build or debug printable paginated reports and browser PDF layouts in Rust apps using topcoat-report and Topcoat.
---

# topcoat-report

Supply the title and footer to Report::new. Chain line for label and value pairs. Set per_page with NonZeroUsize to change the default of 12. Use pages() for logical chunks and allow for wrapping when printing.

## Add the component

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then run the component command in a Topcoat UI app with Tailwind.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add print_report
```

The CLI copies editable Rust into `src/components/`. Preserve local changes when refreshing components. Serve `crate::components::topcoat_report::CSS` as a stylesheet and `crate::components::topcoat_report::JS` as a deferred script. Load both once per page.

## Page example

Use this inside a Topcoat handler with `cx` and the `view!` macro in scope. Handle errors from user input before rendering.

```rust
use crate::components::print_report::print_report;
use crate::components::topcoat_report::Report;
let report = Report::new("Sales", "June 2026").line("Online", "$42,300");
view! {
    print_report(data: report)
}
```

## Check the integration

Check 13 short rows produce two logical pages. Preview long labels in portrait and landscape with browser headers and footers disabled. Use the browser print dialog to save a PDF.

[Documentation and demo](https://rustblocks.dev/report) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-report)
