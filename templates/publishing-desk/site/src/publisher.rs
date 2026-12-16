use crate::components::drawing_canvas::drawing_canvas;
use crate::components::markdown_reader::markdown_reader;
use crate::components::slide_deck::slide_deck;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, view},
};
fn demo_markdown() -> crate::components::topcoat_markdown::Article {
    use crate::components::topcoat_markdown::*;
    Article::new(
        "# Field notes\n\nA short guide to **coastal light**.\n\n## Morning\n\n- Watch the water\n- Check the tide\n\n## Evening\n\n> Bring a tripod and a warm jacket.\n\n[Read more](https://topcoat-blocks.dev)",
    )
}

fn demo_slides() -> crate::components::topcoat_slides::Deck {
    use crate::components::topcoat_slides::*;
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

fn demo_canvas() -> crate::components::topcoat_canvas::Surface {
    use crate::components::topcoat_canvas::*;
    Surface::new(1200, 480).unwrap()
}

#[route(GET "./publisher.js")]
async fn publisher_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_markdown::JS,
                crate::components::topcoat_slides::JS,
                crate::components::topcoat_canvas::JS,
                include_str!("publisher.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./publisher.css")]
async fn publisher_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_markdown::CSS,
                crate::components::topcoat_slides::CSS,
                crate::components::topcoat_canvas::CSS,
                include_str!("publisher.css"),
            ]
            .join("\n"),
        ))?)
}
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Publishing desk · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/publisher/publisher.css">
                <script defer=(true) src="/publisher/publisher.js"></script>
            </head>
            <body>
                <header class="mast">
                    <a href="https://topcoat-blocks.dev/">"← Topcoat Blocks"</a>
                    <strong>"Publishing desk"</strong>
                    <a href="https://topcoat-blocks.dev/publishing-desk.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="demo">
                    <div class="work">
                        <div class="stack">
                            <h1>"Publishing desk"</h1>
                            <p class="hint">
                                "Select a heading in the outline to move to the matching slide."
                            </p>
                            markdown_reader(data: demo_markdown())
                        </div>
                        <div class="stack">
                            slide_deck(data: demo_slides())
                            <div class="bar">
                                <b id="caption">"Slide 1 artwork"</b>
                                <button id="attach">"Use drawing on slide"</button>
                                <button id="remove">"Remove artwork"</button>
                            </div>
                            drawing_canvas(data: demo_canvas())
                            <p class="hint">
                                "Each slide can keep a copy of your drawing. Save PNG before closing the tab."
                            </p>
                        </div>
                    </div>
                </main>
            </body>
        </html>
    })
}
