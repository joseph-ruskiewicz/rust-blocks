use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use super::topcoat_breadcrumbs::*;
#[component]
pub async fn breadcrumb_trail(cx: &Cx, data: Trail) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-breadcrumbs">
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
