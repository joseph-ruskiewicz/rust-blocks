use crate::components::slide_deck::slide_deck;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_slides::*;

#[route(GET "./slides.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./slides.css")]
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
                    "Topcoat Slides · Present slides with keyboard controls, speaker notes and fullscreen mode"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/slides/slides.css">
                <script defer=(true) src="/slides/slides.js"></script>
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
                            <a href="/slides" class="brand">
                                <span aria-hidden="true">"↗"</span>
                                "Topcoat Slides"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-slides"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <h1>"Present a slide deck"</h1>
                    slide_deck(data: sample())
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
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add slide_deck"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_slides::CSS as a stylesheet and crate::components::topcoat_slides::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-slides/site/src/slides.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Present slides with keyboard controls, speaker notes and fullscreen mode."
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

fn sample() -> Deck {
    let mut d = Deck::default();
    d.add(
        "At the water’s edge",
        "An exhibition of coastal photography",
        "Welcome the audience.",
    );
    d.add(
        "The collection",
        "18 photographers across five islands.",
        "Show the contact sheets.",
    );
    d.add(
        "Opening weekend",
        "Saturday at noon · Pier Gallery",
        "Invite questions.",
    );
    d
}
