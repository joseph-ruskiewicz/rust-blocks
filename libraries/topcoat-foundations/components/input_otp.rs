use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};
#[component]
pub async fn input_otp(
    cx: &Cx,
    label: &str,
    name: &str,
    #[default(6)] digits: u8,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <input
            class=(class!("tf-input_otp", attrs.remove("class")))
            type="text"
            inputmode="numeric"
            dir="ltr"
            autocomplete="one-time-code"
            name=(name)
            aria-label=(label)
            required=(true)
            maxlength=(digits.clamp(1, 12))
            pattern=(format!("[0-9]{{{}}}", digits.clamp(1, 12)))
            (attrs)
        >
    })
}
