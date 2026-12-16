use crate::components::media_gallery::media_gallery;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_media::*;

#[route(GET "./media.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./media.css")]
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
                    "Topcoat Media · Browse images, audio and video with captions and keyboard navigation"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/media/media.css">
                <script defer=(true) src="/media/media.js"></script>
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
                            <a href="/media" class="brand">
                                <span aria-hidden="true">"≡"</span>
                                "Topcoat Media"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-media"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <h1>"Studio collection"</h1>
                    media_gallery(data: sample())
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
                                        "topcoat-blocks add media_gallery"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_media::CSS as a stylesheet and crate::components::topcoat_media::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-media/site/src/media.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Browse images, audio and video with captions and keyboard navigation."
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

#[route(GET "./dunes.png")]
async fn dunes_png(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/png")
        .body(Body::from(include_bytes!("../media/dunes.png").as_slice()))?)
}
#[route(GET "./drift.webm")]
async fn drift_webm(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "video/webm")
        .body(Body::from(include_bytes!("../media/drift.webm").as_slice()))?)
}
#[route(GET "./bells.wav")]
async fn bells_wav(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "audio/wav")
        .body(Body::from(include_bytes!("../media/bells.wav").as_slice()))?)
}
#[route(GET "./drift.vtt")]
async fn drift_vtt(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/vtt")
        .body(Body::from(include_bytes!("../media/drift.vtt").as_slice()))?)
}
fn sample() -> Gallery {
    Gallery::new(vec![
        Item::new(
            Kind::Image,
            "Last light",
            "/media/dunes.png",
            "A pale sun hangs over layered coral and indigo dunes.",
        ),
        Item::new(
            Kind::Video,
            "Drift",
            "/media/drift.webm",
            "A six-second study of light and moving ridgelines. Silent video.",
        )
        .captions("/media/drift.vtt"),
        Item::new(
            Kind::Audio,
            "Glass bells",
            "/media/bells.wav",
            "Eight soft notes rise and fall over six seconds. Instrumental audio.",
        ),
    ])
}
