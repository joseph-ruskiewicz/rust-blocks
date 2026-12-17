use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_inbox::*;
#[component]
pub async fn message_inbox(cx: &Cx, data: Inbox) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-inbox">
                <div class="tools">
                    <input
                        type="search"
                        placeholder="Search inbox"
                        aria-label="Search inbox"
                    >
                    select(attrs: attributes! { aria-label="Mailbox" },
                        <option>"Inbox"</option>
                        <option>"Unread"</option>
                        <option>"Archived"</option>
                    )
                    <output></output>
                </div>
                for (title, text, unread) in data.messages.iter() {
                    <article data-new=(unread.to_string())>
                        <button type="button" class="subject">(title)</button>
                        <button type="button" class="archive">"Archive"</button>
                        <p hidden=(true)>(text)</p>
                    </article>
                }
            </section>
        },
    )
}
