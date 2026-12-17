use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn direction(
    cx: &Cx,
    #[default] rtl: bool,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-direction", attrs.remove("class")))
            dir=(if rtl { "rtl" } else { "ltr" })
            (attrs)
        >
            (child)
        </div>
    })
}
