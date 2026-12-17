use crate::components::code_diff::code_diff;
use crate::components::file_browser::file_browser;
use crate::components::file_upload::file_upload;
use crate::components::image_editor::image_editor;
use crate::components::markdown_editor::markdown_editor;
use crate::components::notification_center::notification_center;
use crate::components::pdf_viewer::pdf_viewer;
use crate::components::signature_pad::signature_pad;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, response::Response, route},
    tailwind,
    view::{View, view},
};
#[route(GET "./brief.pdf")]
async fn brief_pdf(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "application/pdf")
        .body(Body::from(include_bytes!("brief.pdf").as_slice()))?)
}
#[route(GET "./dunes.png")]
async fn dunes_png(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/png")
        .body(Body::from(include_bytes!("dunes.png").as_slice()))?)
}
#[route(GET "./review.js")]
async fn review_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_pdf::JS,
                crate::components::topcoat_image::JS,
                crate::components::topcoat_select::JS,
                crate::components::topcoat_signature::JS,
                crate::components::topcoat_files::JS,
                crate::components::topcoat_diff::JS,
                crate::components::topcoat_notify::JS,
                include_str!("review.js"),
            ]
            .join("\n;\n"),
        ))?)
}
#[route(GET "./review.css")]
async fn review_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_pdf::CSS,
                crate::components::topcoat_image::CSS,
                crate::components::topcoat_select::CSS,
                crate::components::topcoat_signature::CSS,
                crate::components::topcoat_files::CSS,
                crate::components::topcoat_upload::CSS,
                crate::components::topcoat_editor::CSS,
                crate::components::topcoat_diff::CSS,
                crate::components::topcoat_notify::CSS,
                include_str!("review.css"),
            ]
            .join("\n"),
        ))?)
}
use crate::components::topcoat_files::{Entry, Explorer};
use crate::components::topcoat_upload::{Format, Policy};
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let explorer = Explorer::new(vec![
        Entry::file("Artwork.md", "Confirm artwork credits and image rights."),
        Entry::file(
            "Production.md",
            "Verify print dimensions and delivery date.",
        ),
        Entry::file("Approval.md", "Record approval date and reviewer name."),
    ])
    .unwrap();
    let policy = Policy::new(
        25 * 1024 * 1024,
        1,
        vec![Format::Pdf, Format::Png, Format::Jpeg],
    )
    .unwrap();
    let draft = "# Review notes\n\n- Verify the final budget.\n";
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Document review · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/review/review.css">
                <script defer=(true) src="/review/review.js"></script>
            </head>
            <body>
                <header class="bar">
                    <a href="https://topcoat-blocks.dev/">"← Topcoat Blocks"</a>
                    <strong>"Document review"</strong>
                    <a href="https://topcoat-blocks.dev/document-review.zip">
                        "Download template ↓"
                    </a>
                </header>
                <main id="review">
                    <div class="desk">
                        <div class="viewer">
                            pdf_viewer(
                                data: crate::components::topcoat_pdf::Document::new(
                                    "Gallery proposal",
                                    "/review/brief.pdf",
                                )
                            )
                        </div>
                        <aside>
                            <nav aria-label="Review tools">
                                for (key, label) in [
                                    ("sign", "Signature"),
                                    ("photo", "Image"),
                                    ("notes", "Notes"),
                                    ("local", "Files"),
                                    ("activity", "Activity"),
                                ] {
                                    <button
                                        type="button"
                                        aria-controls=(key)
                                        aria-pressed=(if key == "sign" { "true" } else { "false" })
                                    >
                                        (label)
                                    </button>
                                }
                            </nav>
                            <div id="sign">
                                signature_pad(
                                    data: crate::components::topcoat_signature::Signature::new("Sign here")
                                )
                                <button class="place" id="place-sign" disabled=(true)>
                                    "Place signature"
                                </button>
                            </div>
                            <div id="photo" hidden=(true)>
                                image_editor(
                                    data: crate::components::topcoat_image::Picture::new(
                                        "Dunes",
                                        "/review/dunes.png",
                                    )
                                )
                                <button class="place" id="place-photo">
                                    "Place image"
                                </button>
                            </div>
                            <div id="notes" hidden=(true)>
                                markdown_editor(
                                    label: String::from("Review notes"),
                                    source: String::from(draft),
                                    endpoint: String::new()
                                )
                                <button class="place" id="compare">
                                    "Compare with initial draft"
                                </button>
                                <div id="changes" hidden=(true)>
                                    code_diff(
                                        title: String::from("Review notes"),
                                        diff: crate::components::topcoat_diff::Diff::new(draft, draft).unwrap(),
                                        editable: true
                                    )
                                </div>
                            </div>
                            <div id="local" hidden=(true)>
                                file_upload(
                                    title: String::from("Open a local file"),
                                    policy: policy,
                                    endpoint: String::new()
                                )
                                <p class="help">
                                    "Open a checklist to append it to your notes."
                                </p>
                                file_browser(
                                    title: String::from("Checklists"),
                                    explorer: explorer
                                )
                            </div>
                            <div id="activity" hidden=(true)>
                                notification_center(
                                    center: crate::components::topcoat_notify::Center::default()
                                )
                            </div>
                            <p id="tip" role="status">
                                "Draw or type a signature, then place it on the page."
                            </p>
                            <p class="help">
                                "Files stay in this browser. Save the PDF and download notes separately before leaving."
                            </p>
                            <a class="help" href="/pdf/licenses.txt">
                                "PDF.js and pdf-lib licenses"
                            </a>
                        </aside>
                    </div>
                </main>
            </body>
        </html>
    })
}
