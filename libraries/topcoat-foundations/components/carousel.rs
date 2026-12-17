use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn carousel(
    cx: &Cx,
    label: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            class=(class!("tf-carousel", attrs.remove("class")))
            aria-label=(label)
            aria-roledescription="carousel"
            (attrs)
        >
            <div data-slides="">(child)</div>
            <div data-controls="">
                <button type="button" data-step="-1">"Previous"</button>
                <span aria-live="polite"></span>
                <button type="button" data-step="1">"Next"</button>
            </div>
        </section>
    })
}
