use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// A labeled native form control. Each pair contains the submitted value and display label.
#[component]
pub async fn select(
    cx: &Cx,
    label: String,
    name: String,
    selected: String,
    options: Vec<(String, String)>,
) -> Result<impl View> {
    Ok(view! {
        <label class="tb-native-select">
            <span>(label)</span>
            <select name=(name)>
                for (value, text) in &options {
                    <option value=(value) selected=(value == &selected)>(text)</option>
                }
            </select>
        </label>
    })
}
