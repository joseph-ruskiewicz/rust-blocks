use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn typography(
    cx: &Cx,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <article class=(class!("tf-typography", attrs.remove("class"))) (attrs)>
            (child)
        </article>
    })
}
