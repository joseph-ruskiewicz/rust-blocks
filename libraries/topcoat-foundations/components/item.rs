use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn item(
    cx: &Cx,
    title: &str,
    description: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-item", attrs.remove("class"))) (attrs)>
            <div>
                <strong>(title)</strong>
                <p>(description)</p>
            </div>
            (child)
        </div>
    })
}
