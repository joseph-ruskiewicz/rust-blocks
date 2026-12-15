use crate::components::model_selector::model_selector;
use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, signal},
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let model = signal(cx, || "Small".to_owned());
    Ok(view! {
        model_selector(
            label: "Choose a model",
            attrs: attributes! { @change=$(|e: Event| model.set(e.target.value)) },
            <optgroup label="Local">
                <option value="Small">"Small"</option>
                <option value="Large">"Large"</option>
            </optgroup>
            <optgroup label="Cloud"><option value="Fast">"Fast"</option></optgroup>
        )
        <output class="ml-3 text-sm" :value=$(model.get())></output>
    })
}
