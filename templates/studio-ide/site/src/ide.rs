use crate::components::{
    code_diff::code_diff,
    code_editor::code_editor,
    command_palette::command_palette,
    dock_workspace::{Renderer, dock_workspace},
    file_browser::file_browser,
    file_tree::file_tree,
    notification_center::notification_center,
    terminal_console::terminal_console,
};
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{Child, View, view},
};
use crate::components::topcoat_code::Document;
use crate::components::topcoat_command::{Command, Palette};
use crate::components::topcoat_diff::Diff;
use crate::components::topcoat_dock::{Tab, Workspace};
use crate::components::topcoat_files::{Entry, Explorer};
use crate::components::topcoat_notify::Center;
use crate::components::topcoat_terminal::Terminal;
use crate::components::topcoat_tree::{Node, Tree};

#[route(GET "./studio.js")]
async fn script(cx: &Cx) -> Result<Response> {
    let js = [
        include_str!("bootstrap.js"),
        crate::components::topcoat_dock::JS,
        crate::components::topcoat_terminal::JS,
        crate::components::topcoat_code::JS,
        crate::components::topcoat_files::JS,
        crate::components::topcoat_tree::JS,
        crate::components::topcoat_diff::JS,
        crate::components::topcoat_command::JS,
        crate::components::topcoat_notify::JS,
        include_str!("studio.js"),
    ]
    .join("\n;\n");
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(js))?)
}

#[route(GET "./studio.css")]
async fn css(cx: &Cx) -> Result<Response> {
    let css = [
        crate::components::topcoat_dock::CSS,
        crate::components::topcoat_terminal::CSS,
        crate::components::topcoat_code::CSS,
        crate::components::topcoat_files::CSS,
        crate::components::topcoat_tree::CSS,
        crate::components::topcoat_diff::CSS,
        crate::components::topcoat_command::CSS,
        crate::components::topcoat_notify::CSS,
        include_str!("studio.css"),
    ]
    .join("\n");
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(css))?)
}
const MAIN: &str = r#"// Studio · Track the print run
fn remaining(total: u32, sold: u32) -> u32 {
    total.saturating_sub(sold)
}

fn main() {
    let copies = remaining(250, 86);
    println!("Copies left: {copies}");
}"#;

const MANIFEST: &str = r#"[package]
name = "studio"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "studio"
path = "main.rs""#;

fn files() -> Explorer {
    Explorer::new(vec![
        Entry::file("main.rs", MAIN),
        Entry::file("Cargo.toml", MANIFEST),
        Entry::file(
            "README.md",
            "# Studio\n\nTrack the remaining inventory of a print edition.",
        ),
        Entry::folder("docs"),
        Entry::file(
            "docs/notes.md",
            "## Release notes\n\nCheck the print count before shipping.",
        ),
    ])
    .unwrap()
}

fn pins() -> Tree {
    Tree::new(vec![
        Node::folder(10, None, "Project"),
        Node::file(1, Some(10), "main.rs"),
        Node::file(2, Some(10), "Cargo.toml"),
        Node::folder(11, None, "Notes"),
        Node::file(3, Some(11), "README.md"),
        Node::file(5, Some(11), "Release notes"),
    ])
    .unwrap()
}

fn panel<'a>(cx: &'a Cx, tab: &'a Tab) -> Child<'a> {
    Child::new(view! {
        if tab.id == "edit" {
            code_editor(document: Document::new("main.rs", MAIN))
        } else if tab.id == "changes" {
            code_diff(
                title: String::from("Changes"),
                diff: Diff::new(MAIN, MAIN).unwrap(),
                editable: true
            )
        } else if tab.id == "files" {
            file_browser(title: String::from("Project files"), explorer: files())
        } else if tab.id == "pins" {
            file_tree(label: String::from("Quick links"), tree: pins())
        } else {
            notification_center(center: Center::default())
        }
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let layout = Workspace::new(
        vec![Tab::new("files", "Files"), Tab::new("pins", "Shortcuts")],
        vec![
            Tab::new("edit", "Editor"),
            Tab::new("changes", "Changes"),
            Tab::new("log", "Activity"),
        ],
        32,
    )
    .unwrap();
    let commands = Palette::new(vec![
        Command::new("save", "Save current file", "File"),
        Command::new("download", "Download current file", "File"),
        Command::new("changes", "Review changes", "View"),
        Command::new("edit", "Open editor", "View"),
        Command::new("files", "Browse files", "View"),
        Command::new("terminal", "Focus terminal", "View"),
    ])
    .unwrap();
    let mut term = Terminal::new(300);
    term.push("\x1b[32mReady\x1b[0m   Virtual workspace · type help for commands");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>"Studio IDE · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/ide/studio.css">
                <script defer=(true) src="/ide/studio.js"></script>
            </head>
            <body>
                <main id="studio">
                    <header class="studio-bar">
                        <a href="https://topcoat-blocks.dev/templates">"← Topcoat Blocks"</a>
                        <strong>"Studio IDE"</strong>
                        command_palette(
                            label: String::from("Commands"),
                            palette: commands,
                            expanded: false
                        )
                        <button type="button" id="save">"Save"</button>
                        <button type="button" id="download">"Download file"</button>
                    </header>
                    <div class="studio-meta">
                        <span id="filename">"main.rs"</span>
                        <span id="state" role="status">"Saved in memory"</span>
                    </div>
                    dock_workspace(
                        title: String::from("Workspace"),
                        workspace: layout,
                        render_panel: panel as Renderer
                    )
                    terminal_console(
                        title: String::from("Terminal · simulated"),
                        terminal: term
                    )
                    <footer>
                        <span>
                            "Edits and saves last until reload. Download a file to keep it."
                        </span>
                        <a href="https://topcoat-blocks.dev/code/studio-ide.html">
                            "View code ↗"
                        </a>
                        <a href="https://topcoat-blocks.dev/studio-ide.zip">
                            "Template ZIP ↓"
                        </a>
                    </footer>
                </main>
            </body>
        </html>
    })
}
