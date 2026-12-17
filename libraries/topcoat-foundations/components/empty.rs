use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn empty(
    cx: &Cx,
    title: &str,
    description: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-empty", attrs.remove("class"))) (attrs)>
            <strong>(title)</strong>
            <p>(description)</p>
            (child)
        </div>
    })
}
