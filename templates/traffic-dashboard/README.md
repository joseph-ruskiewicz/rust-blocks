# Traffic Dashboard

Use Rust stable and the Topcoat 0.12 CLI. The first build fetches dependencies and Tailwind.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/calendar. Start in site/src/calendar.rs.

Replace the sample traffic generator with your own data source. The date range is stored in the query string.

Based on [topcoat-calendar](https://github.com/joseph-ruskiewicz/rust-blocks/tree/main/libraries/topcoat-calendar) (original revision `6c13144e2899c8548c1c2c0f93446cfe43420da5`).
See LICENSE for the MIT license.
