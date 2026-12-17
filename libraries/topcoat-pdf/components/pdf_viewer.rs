use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_pdf::*;
#[component]
pub async fn pdf_viewer(cx: &Cx, data: Document) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-pdf">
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
                    select(attrs: attributes! { aria-label="Annotation" },
                        <option>"Read"</option>
                        <option>"Note"</option>
                        <option>"Highlight"</option>
                    )
                    <button type="button" data-undo="">"Undo"</button>
                </div>
                <div class="sheet"><canvas aria-label="Current PDF page"></canvas></div>
                <div class="status" role="status">"Loading document…"</div>
            </section>
        },
    )
}
