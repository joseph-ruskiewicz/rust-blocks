use crate::components::context_meter::context_meter;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        context_meter(
            attrs: attributes! { class="max-w-sm" },
            used: 17920,
            limit: 32000
        )
    })
}
