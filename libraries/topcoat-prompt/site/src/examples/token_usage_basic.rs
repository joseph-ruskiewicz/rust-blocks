use crate::components::token_usage::token_usage;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        token_usage(
            attrs: attributes! { class="justify-center" },
            input: 1200,
            output: 350,
            cached: 800
        )
    })
}
