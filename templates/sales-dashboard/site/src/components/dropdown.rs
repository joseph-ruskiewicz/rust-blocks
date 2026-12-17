use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// A disclosure with action buttons. Listen for dropdownaction on this element or a parent.
#[component]
pub async fn dropdown(cx: &Cx, label: String, actions: Vec<(String, String)>) -> Result<impl View> {
    Ok(view! {
        <details class="tb-action-dropdown">
            <summary>(label)</summary>
            <div>
                for (value, text) in &actions {
                    <button type="button" data-action=(value)>(text)</button>
                }
            </div>
        </details>
    })
}
