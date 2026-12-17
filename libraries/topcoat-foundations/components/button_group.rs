use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn button_group(
    cx: &Cx,
    label: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-button_group", attrs.remove("class")))
            role="group"
            aria-label=(label)
            (attrs)
        >
            (child)
        </div>
    })
}
