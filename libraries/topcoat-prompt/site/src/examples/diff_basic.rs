use crate::components::diff::diff;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        diff(
            attrs: attributes! { class="max-w-xl" },
            patch: "@@ -1 +1 @@\n-let retries = 1;\n+let retries = 3;"
        )
    })
}
