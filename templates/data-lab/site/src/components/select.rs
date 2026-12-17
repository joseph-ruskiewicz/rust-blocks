use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, component, view},
};

/// Choose a form value. Supply value/label pairs or render native options as children.
/// Without a visible label, provide an enclosing label or an aria-label in attrs.
#[component]
pub async fn select(
    cx: &Cx,
    #[default] label: String,
    #[default] name: String,
    #[default] selected: String,
    #[default] options: Vec<(String, String)>,
    #[default] attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    let control = view! {
        <select data-slot="select" name=((!name.is_empty()).then_some(name)) (attrs)>
            for (value, text) in &options {
                <option value=(value) selected=(value == &selected)>(text)</option>
            }
            (child)
        </select>
    };
    Ok(view! {
        if label.is_empty() {
            (control)
        } else {
            <label class="tb-native-select">
                <span>(label)</span>
                (control)
            </label>
        }
    })
}
