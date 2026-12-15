use crate::components::tool_approval::tool_approval;
use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, signal},
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let decision = signal(cx, String::new);
    Ok(view! {
        <div class="w-full">
            <div :hidden=$(decision.get() != "")>
                tool_approval(
                    description: "Allow the assistant to search the component catalog?",
                    approve_attrs: attributes! {
                        @click=$(|e: Event| decision.set(e.current_target.value))
                    },
                    reject_attrs: attributes! {
                        @click=$(|e: Event| decision.set(e.current_target.value))
                    }
                )
            </div>
            <output :value=$(decision.get())></output>
        </div>
    })
}
