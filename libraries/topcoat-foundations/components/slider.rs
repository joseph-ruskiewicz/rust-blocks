use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};
#[component]
pub async fn slider(
    cx: &Cx,
    label: &str,
    name: &str,
    value: i32,
    #[default(0)] min: i32,
    #[default(100)] max: i32,
    #[default(1)] step: u32,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <label class="tf-slider">
            <span>(label)</span>
            <output>(value.clamp(min, max.max(min)))</output>
            <input
                type="range"
                name=(name)
                min=(min)
                max=(max.max(min))
                step=(step.max(1))
                value=(value)
                class=(class!("tf-range", attrs.remove("class")))
                (attrs)
            >
        </label>
    })
}
