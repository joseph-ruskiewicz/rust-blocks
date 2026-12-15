// From topcoat-breadcrumbs 0.1.0. Enable cargo feature breadcrumbs.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::breadcrumbs::*;
#[component]
pub async fn breadcrumb_trail(cx: &Cx, data: Trail) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbbreadcrumbs">
                <nav class="tools" aria-label="Breadcrumb">
                    for name in data.labels.iter() {
                        <button type="button">(name)</button>
                    }
                </nav>
                <p></p>
                <button type="button" class="restore">"Restore path"</button>
            </section>
        },
    )
}
