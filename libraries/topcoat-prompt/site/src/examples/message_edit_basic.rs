use crate::components::message_edit::message_edit;
use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, signal},
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let draft = signal(cx, || "Explain this function.".to_owned());
    let saved = signal(cx, || "None".to_owned());
    Ok(view! {
        <div class="grid w-full gap-2">
            message_edit(
                text: "Explain this function.",
                attrs: attributes! {
                    @submit=$(|e: Event| {
                        e.prevent_default();
                        saved.set(draft.get());
                    })
                },
                input_attrs: attributes! { @input=$(|e: Event| draft.set(e.target.value)) },
                cancel_attrs: attributes! {
                    @click=$(|_e: Event| draft.set("Explain this function.".to_owned()))
                }
            )
            <p class="text-sm">
                "Last submission: "
                $(saved.get())
            </p>
        </div>
    })
}
