use crate::components::spreadsheet::spreadsheet;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_sheet::*;

#[route(GET "./sheet.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from([crate::components::topcoat_select::JS, JS].join("\n;\n")))?)
}
#[route(GET "./sheet.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from([crate::components::topcoat_select::CSS, CSS].join("\n")))?)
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
                    "Topcoat Sheet · Editable spreadsheets with formulas and CSV import and export"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/sheet/sheet.css">
                <script defer=(true) src="/sheet/sheet.js"></script>
                if !embedded && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/sheet" class="brand">
                                <span aria-hidden="true">"▦"</span>
                                "Topcoat Sheet"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-sheet"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    spreadsheet(title: String::from("Studio budget"), sheet: budget())
                    <p class="hint">
                        "Change a quantity or rate to recalculate the budget. Shift-click to select a range. Imported files stay in this tab."
                    </p>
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
                                        "topcoat-blocks add spreadsheet"
                                    </code>
                                </pre>
                                <p>
                                    "Serve the CSS and deferred JS from topcoat_select before topcoat_sheet. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-sheet/site/src/sheet.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Editable spreadsheets with formulas and CSV import and export."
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
fn budget() -> Sheet {
    let rows = [
        [
            "Item",
            "Category",
            "Units",
            "Rate ($)",
            "Total ($)",
            "Paid ($)",
            "Due ($)",
        ],
        ["Location", "Space", "2", "850", "=C2*D2", "850", "=E2-F2"],
        ["Photography", "Crew", "3", "420", "=C3*D3", "700", "=E3-F3"],
        [
            "Lighting",
            "Equipment",
            "2",
            "180",
            "=C4*D4",
            "360",
            "=E4-F4",
        ],
        ["Styling", "Crew", "2", "350", "=C5*D5", "200", "=E5-F5"],
        ["Catering", "Meals", "16", "24", "=C6*D6", "0", "=E6-F6"],
        ["Retouching", "Post", "8", "55", "=C7*D7", "0", "=E7-F7"],
        ["Travel", "Transport", "4", "65", "=C8*D8", "120", "=E8-F8"],
        [
            "Total",
            "",
            "",
            "",
            "=SUM(E2:E8)",
            "=SUM(F2:F8)",
            "=SUM(G2:G8)",
        ],
        [""; 7],
        [""; 7],
        [""; 7],
    ];
    Sheet::new(
        rows.into_iter()
            .map(|r| r.map(String::from).to_vec())
            .collect(),
    )
    .unwrap()
}
