use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_artifacts::*;
#[component]
pub async fn artifact_viewer(cx: &Cx, data: Artifacts) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-artifacts">
                <div class="tools">
                    <strong>"Revisions"</strong>
                    select(attrs: attributes! { aria-label="Revision" },
                        for (i, (name, _)) in data.items.iter().enumerate() {
                            <option selected=(i == data.active)>(name)</option>
                        }
                    )
                    <label>
                        <input type="checkbox">
                        "Compare"
                    </label>
                    <button type="button">"Save text"</button>
                </div>
                <div class="sheets">
                    for (_, text) in data.items.iter() {
                        <pre>(text)</pre>
                    }
                </div>
            </section>
        },
    )
}
