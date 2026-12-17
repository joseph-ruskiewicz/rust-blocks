use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A single verification field with one visual box per digit.
#[component]
pub async fn input_otp(
    cx: &Cx,
    label: &str,
    name: &str,
    #[default(6)] digits: u8,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let digits = digits.clamp(1, 12);
    Ok(view! {
        <span class="tf-otp" dir="ltr">
            <input
                class=(class!("tf-input_otp", attrs.remove("class")))
                type="text"
                inputmode="numeric"
                dir="ltr"
                autocomplete="one-time-code"
                name=(name)
                aria-label=(label)
                required=(true)
                maxlength=(digits)
                pattern=(format!("[0-9]{{{}}}", digits))
                (attrs)
            >
            <span class="tf-otp-boxes" aria-hidden="true" hidden=(true)>
                for _ in 0..digits {
                    <span></span>
                }
            </span>
        </span>
    })
}
