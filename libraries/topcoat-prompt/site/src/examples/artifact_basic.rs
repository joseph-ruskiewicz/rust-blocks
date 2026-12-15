use crate::components::artifact::artifact;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        artifact(
            attrs: attributes! { class="max-w-lg" },
            title: "Release notes.md",
            open: true,
            <h3 class="font-semibold">"New in this release"</h3>
            <p>"Switch models, preview changes and track token usage."</p>
        )
    })
}
