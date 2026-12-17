use crate::components::{dropdown::dropdown, select::select};
use crate::components::search_select::search_select;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_select::*;

#[route(GET "./select.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./select.css")]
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
                    "Topcoat Select · Choose a value, run an action or search grouped options"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/select/select.css">
                <script defer=(true) src="/select/select.js"></script>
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
                            <a href="/select" class="brand">
                                <span aria-hidden="true">"▦"</span>
                                "Topcoat Select"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-select"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <h1>"Choose typefaces"</h1>
                    <div class="tb-type-demo">
                        <div class="tb-type-controls">
                            select(label: "Font weight".to_string(), name: "weight".to_string(),
                                selected: "400".to_string(),
                                options: vec![("400".into(), "Regular".into()), ("500".into(), "Medium".into()), ("700".into(), "Bold".into())])
                            dropdown(label: "Actions".to_string(),
                                actions: vec![("uppercase".into(), "Toggle uppercase".into()), ("reset".into(), "Reset preview".into())])
                        </div>
                        <p aria-live="polite">"The quick brown fox jumps over the lazy dog."</p>
                    </div>
                    search_select(data: sample())
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p>
                                    <a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">
                                        "Topcoat Blocks skill (ZIP)"
                                    </a>
                                    " · Extract into "
                                    <code>".agents/skills/"</code>
                                    " in your project."
                                </p>
                                <p>
                                    "For Select and Dropdown, install the GitHub build of " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then add the blocks you need."
                                </p>
                                <pre><code>"cargo install --git https://github.com/joseph-ruskiewicz/topcoat-blocks topcoat-blocks-cli --locked"</code></pre>
                                <pre>
                                    <code>
                                        "topcoat-blocks add select dropdown search_select"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_select::CSS as a stylesheet and crate::components::topcoat_select::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-select/site/src/select.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Choose a value, run an action or search grouped options."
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

fn sample() -> Choices {
    let mut c = Choices::new(true);
    for (g, l) in [
        ("Sans serif", "Arial"),
        ("Sans serif", "Verdana"),
        ("Serif", "Georgia"),
        ("Serif", "Times New Roman"),
        ("Monospace", "Courier New"),
        ("Monospace", "Menlo"),
    ] {
        c.add(g, l);
    }
    c
}
