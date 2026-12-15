// From topcoat-drawer 0.1.0. Enable cargo feature drawer.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::drawer::*;
#[component]
pub async fn side_drawer(cx: &Cx, data: Drawer) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbdrawer">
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
