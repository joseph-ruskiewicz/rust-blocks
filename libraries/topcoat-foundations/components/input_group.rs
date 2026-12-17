use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn input_group(
    cx: &Cx,
    label: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-input_group", attrs.remove("class")))
            role="group"
            aria-label=(label)
            (attrs)
        >
            (child)
        </div>
    })
}
