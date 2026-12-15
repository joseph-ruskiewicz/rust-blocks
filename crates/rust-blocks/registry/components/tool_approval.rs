// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A request to approve or reject a proposed tool call before it runs.
#[component]
pub async fn tool_approval(
    cx: &Cx,
    /// The action and its consequences.
    description: &str,
    /// Approve button attributes. Validate permission on the server.
    #[default]
    approve_attrs: Attributes,
    /// Reject button attributes.
    #[default]
    reject_attrs: Attributes,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            role="group"
            aria-label="Tool approval"
            data-slot="tool-approval"
            class=(class!(
                "grid w-full gap-3 rounded-lg border border-border p-4 text-sm",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <p>(description)</p>
            <div class="flex justify-end gap-2">
                <button
                    type="button"
                    value="Rejected"
                    class="rounded-lg border border-border px-3 py-1.5 hover:bg-muted"
                    (reject_attrs)
                >
                    "Reject"
                </button>
                <button
                    type="button"
                    value="Approved"
                    class="rounded-lg bg-primary px-3 py-1.5 text-primary-foreground"
                    (approve_attrs)
                >
                    "Approve"
                </button>
            </div>
        </div>
    })
}
