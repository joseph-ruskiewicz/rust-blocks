// From topcoat-inspector 0.1.0. Enable cargo feature inspector.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::inspector::*;
#[component]
pub async fn json_inspector(cx: &Cx, data: Document) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbinspector">
                <div class="tools">
                    <strong>"JSON"</strong>
                    <input
                        type="search"
                        placeholder="Search keys and values"
                        aria-label="Search keys and values"
                    >
                    <button type="button" data-copy="">"Copy path"</button>
                </div>
                <div class="panes">
                    <textarea maxlength="200000" aria-label="JSON source">
                        (data.source)
                    </textarea>
                    <div class="nodes"></div>
                </div>
                <output aria-live="polite"></output>
            </section>
        },
    )
}
