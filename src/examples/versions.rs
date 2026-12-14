use crate::components::{
    branch_picker::{
        branch_picker, branch_picker_count, branch_picker_next, branch_picker_previous,
    },
    copy_button::copy_button,
    message::{MessageRole, message, message_content},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

const ANSWERS: [&str; 3] = [
    "We cut the median response time from 420 ms to 130 ms by caching repeat searches.",
    "Search results now load 69% faster for the median request. Repeat searches use a shared cache.",
    "Repeat searches now use cached results, saving 290 ms per request at the median.",
];

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="flex flex-col gap-6 p-6">
            message(role:MessageRole::User,message_content("Write a release note about our new search cache."))
            <div aria-live="polite">
                #[key(i)]
                for (i,text) in ANSWERS.iter().enumerate() {
                    <div class="version" hidden=(i!=0)>
                        message(message_content((*text)))
                        <div class="mt-3 flex items-center gap-2">
                            branch_picker(
                                branch_picker_previous(attrs:attributes!{class="previous" disabled=(i==0)})
                                branch_picker_count(current:i+1,total:ANSWERS.len())
                                branch_picker_next(attrs:attributes!{class="next" disabled=(i+1==ANSWERS.len())})
                            )
                            copy_button(text:*text,label:"Copy answer")
                        </div>
                    </div>
                }
            </div>
        </div>
    })
}
