use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};
#[component]
pub async fn toast(
    cx: &Cx,
    trigger: &str,
    message: &str,
    #[default(5000)] duration_ms: u32,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-toast", attrs.remove("class")))
            data-duration=(duration_ms)
            (attrs)
        >
            <button type="button" data-show-toast="">(trigger)</button>
            <div role="status" aria-atomic="true">
                <div hidden=(true)>
                    <span>(message)</span>
                    <button type="button" aria-label="Dismiss">"×"</button>
                </div>
            </div>
        </div>
    })
}
