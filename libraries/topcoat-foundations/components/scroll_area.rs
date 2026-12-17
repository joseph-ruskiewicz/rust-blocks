use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn scroll_area(
    cx: &Cx,
    label: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-scroll_area", attrs.remove("class")))
            tabindex="0"
            role="region"
            aria-label=(label)
            (attrs)
        >
            (child)
        </div>
    })
}
