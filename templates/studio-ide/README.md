# Studio IDE

A Topcoat Blocks starter for a browser workspace. It uses Topcoat Dock, Code, Files, Terminal, Tree, Command, Diff and Notify. The sample files and commands live in memory. This template has no shell access, compiler or server-side file storage.

Install Rust stable and the Topcoat 0.12 CLI. From the unzipped folder run

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/ide. Try editing main.rs, select Changes and compare your draft with the last save. Ctrl+S or Command+S updates that baseline. Download file keeps a copy on your computer. Reloading discards drafts, moves and saves.

Use Ctrl+K or Command+K to open Commands. The terminal understands `ls`, `cat`, `open <path>`, `status`, `changes`, `save`, `clear` and `help`. Its commands operate on the demo files only.

## Customize

- Edit the sample project, tab groups, shortcuts and commands in `site/src/ide.rs`.
- The script in `site/src/bootstrap.js` reads the initial files. `site/src/studio.js` connects the components, keeps drafts keyed by ID and handles commands.
- Change the appearance in `site/src/studio.css`. The editable registry components are in `site/src/components`.

See the [live example](https://topcoat-blocks.dev/ide) and [library documentation](https://topcoat-blocks.dev/). MIT licensed.
