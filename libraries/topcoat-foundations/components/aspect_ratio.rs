use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn aspect_ratio(
    cx: &Cx,
    #[default(16)] width: u32,
    #[default(9)] height: u32,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-aspect_ratio", attrs.remove("class")))
            style=(format!("aspect-ratio:{}/{}", width.max(1), height.max(1)))
            (attrs)
        >
            (child)
        </div>
    })
}
