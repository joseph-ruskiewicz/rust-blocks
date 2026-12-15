// From topcoat-pdf 0.1.0. Enable cargo feature pdf.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::pdf::*;
#[component]
pub async fn pdf_viewer(cx: &Cx, data: Document) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbpdf">
                <div class="tools">
                    <strong data-source=(data.url)>(data.title)</strong>
                    <label class="open">
                        "Open PDF"
                        <input type="file" accept="application/pdf,.pdf">
                    </label>
                    <button type="button" class="primary" data-save="">
                        "Save PDF"
                    </button>
                </div>
                <div class="tools controls">
                    for action in ["Previous", "Next", "−", "+"] {
                        <button type="button">(action)</button>
                    }
                    <output></output>
                    <input
                        type="search"
                        placeholder="Search text"
                        aria-label="Search text"
                    >
                    <button type="button" data-find="">"Find next"</button>
                    <select aria-label="Annotation">
                        <option>"Read"</option>
                        <option>"Note"</option>
                        <option>"Highlight"</option>
                    </select>
                    <button type="button" data-undo="">"Undo"</button>
                </div>
                <div class="sheet"><canvas aria-label="Current PDF page"></canvas></div>
                <div class="status" role="status">"Loading document…"</div>
            </section>
        },
    )
}
