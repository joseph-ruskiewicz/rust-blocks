use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_modal::*;
#[component]
pub async fn confirm_modal(cx: &Cx, data: Modal) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-modal">
                <div class="tools">
                    <strong>(data.title.clone())</strong>
                    <button type="button" class="launch" aria-expanded="false">(data.trigger)</button>
                </div>
                <output aria-live="polite"></output>
                <dialog class="panel" aria-label=(data.title.clone())>
                    <h2>(data.title)</h2>
                    <p>(data.body)</p>
                    <button type="button" class="cancel">"Close"</button>
                    <button type="button" class="primary">(data.action)</button>
                </dialog>
            </section>
        },
    )
}
