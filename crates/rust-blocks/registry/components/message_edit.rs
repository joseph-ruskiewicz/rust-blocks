// From topcoat-prompt 0.3.1. Enable cargo feature prompt.
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// An editable prompt with save and cancel actions controlled by your app.
#[component]
pub async fn message_edit(
    cx: &Cx,
    /// Original message.
    text: &str,
    /// Textarea attributes, including input handlers.
    #[default]
    input_attrs: Attributes,
    /// Cancel button attributes.
    #[default]
    cancel_attrs: Attributes,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <form
            data-slot="message-edit"
            class=(class!(
                "grid w-full gap-2 rounded-xl border border-border p-3 text-sm",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <textarea
                aria-label="Edit message"
                name="message"
                required=(true)
                rows="3"
                class="w-full resize-y bg-transparent focus-visible:ring-2 focus-visible:ring-ring"
                (input_attrs)
            >
                (text)
            </textarea>
            <div class="flex justify-end gap-2">
                <button
                    type="reset"
                    class="rounded-lg px-3 py-1.5 hover:bg-muted"
                    (cancel_attrs)
                >
                    "Cancel"
                </button>
                <button
                    type="submit"
                    class="rounded-lg bg-primary px-3 py-1.5 text-primary-foreground"
                >
                    "Save and resend"
                </button>
            </div>
        </form>
    })
}
