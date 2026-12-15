// From topcoat-popover 0.1.0. Enable cargo feature popover.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::popover::*;
#[component]
pub async fn action_popover(cx: &Cx, data: Popover) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbpopover">
                <div class="tools">
                    <strong>(data.title.clone())</strong>
                    <button type="button" class="launch" aria-expanded="false">(data.trigger)</button>
                </div>
                <output aria-live="polite"></output>
                <div
                    popover="auto"
                    role="dialog"
                    class="panel"
                    aria-label=(data.title.clone())
                >
                    <h2>(data.title)</h2>
                    <p>(data.body)</p>
                    <button type="button" class="cancel">"Close"</button>
                    <button type="button" class="primary">(data.action)</button>
                </div>
            </section>
        },
    )
}
