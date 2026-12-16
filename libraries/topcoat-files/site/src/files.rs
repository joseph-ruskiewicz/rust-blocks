use crate::components::file_browser::file_browser;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_files::*;

#[route(GET "./files.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./files.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|v| v == "1");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>
                    "Topcoat Files · Virtual file explorer with breadcrumbs, previews and drag and drop"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/files/files.css">
                <script defer=(true) src="/files/files.js"></script>
                if !embedded
                    && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some()
                            || std::env::var_os("VERCEL_IPC_PATH").is_some()
                            || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/files" class="brand">
                                <span aria-hidden="true">"◩"</span>
                                "Topcoat Files"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-files"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    file_browser(
                        title: String::from("Project files"),
                        explorer: sample()
                    )
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Topcoat Blocks skill (ZIP)"</a>" · Extract into "<code>".agents/skills/"</code>" in your project."</p>
                                <p>
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add file_browser"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_files::CSS as a stylesheet and crate::components::topcoat_files::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-files/site/src/files.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Virtual file explorer with breadcrumbs, previews and drag and drop."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
            </body>
        </html>
    })
}

fn sample() -> Explorer {
    Explorer::new(vec![
 Entry::folder("src"),Entry::folder("docs"),Entry::folder("tests"),
 Entry::file("src/main.rs","fn main() {\n    println!(\"Hello, studio!\");\n}"),
 Entry::file("docs/setup.md","# Setup\n\nRun cargo test before sending changes."),
 Entry::file("tests/smoke.rs","#[test]\nfn smoke() { assert_eq!(2 + 2, 4); }"),
 Entry::file("Cargo.toml","[package]\nname = \"studio\"\nversion = \"0.1.0\""),
 Entry::file("README.md","# Studio\n\nA sample Rust workspace.\n\nDrag a file onto a folder or use the Move menu.")
 ]).unwrap()
}
