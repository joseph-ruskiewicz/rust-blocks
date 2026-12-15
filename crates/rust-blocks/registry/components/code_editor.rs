// From topcoat-code 0.1.0. Enable cargo feature code.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::code::Document;
#[component]
pub async fn code_editor(cx: &Cx, document: Document) -> Result<impl View> {
    Ok(view! {
        <section class="tce">
            <div class="tce-head">
                <strong>(document.name)</strong>
                <button type="button">"Find & replace"</button>
            </div>
            <div class="tce-search" hidden=(true)>
                <input aria-label="Find text" placeholder="Find">
                <input aria-label="Replacement" placeholder="Replace with">
                <output></output>
                for label in ["Next", "Replace", "Replace all", "Close"] {
                    <button type="button">(label)</button>
                }
            </div>
            <div class="tce-stage">
                <pre class="tce-lines" aria-hidden="true"></pre>
                <pre class="tce-tokens" aria-hidden="true"></pre>
                <textarea
                    spellcheck="false"
                    autocorrect="off"
                    autocapitalize="off"
                    autocomplete="off"
                    aria-label="Source code"
                    wrap="off"
                >
                    (format!("\n{}", document.text))
                </textarea>
            </div>
            <div class="tce-foot">
                <span>(document.language.name())</span>
                <span></span>
            </div>
        </section>
    })
}
