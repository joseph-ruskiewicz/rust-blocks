use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn collapsible(
    cx: &Cx,
    title: &str,
    #[default] open: bool,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <details
            class=(class!("tf-collapsible", attrs.remove("class")))
            open=(open)
            (attrs)
        >
            <summary>(title)</summary>
            (child)
        </details>
    })
}
