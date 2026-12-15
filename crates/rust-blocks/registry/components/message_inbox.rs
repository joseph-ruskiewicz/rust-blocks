// From topcoat-inbox 0.1.0. Enable cargo feature inbox.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::inbox::*;
#[component]
pub async fn message_inbox(cx: &Cx, data: Inbox) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbinbox">
                <div class="tools">
                    <input
                        type="search"
                        placeholder="Search inbox"
                        aria-label="Search inbox"
                    >
                    <select aria-label="Mailbox">
                        <option>"Inbox"</option>
                        <option>"Unread"</option>
                        <option>"Archived"</option>
                    </select>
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
