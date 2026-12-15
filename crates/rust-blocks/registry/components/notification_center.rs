// From topcoat-notify 0.1.0. Enable cargo feature notify.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::notify::Center;
#[component]
pub async fn notification_center(cx: &Cx, center: Center) -> Result<impl View> {
    Ok(view! {
        <section class="tn" aria-label="Notifications">
            <div class="tn-head">
                <h2>
                    "Inbox "
                    <span>(center.unread())</span>
                </h2>
                <button type="button">"Mark all as read"</button>
            </div>
            <div class="tn-tabs">
                <button type="button" aria-pressed="true">"All"</button>
                <button type="button" aria-pressed="false">"Unread"</button>
            </div>
            <div class="tn-items">
                for n in center.items() {
                    <div
                        data-id=(&n.id)
                        data-kind=(n.kind.as_str())
                        data-read=(n.read.to_string())
                    >
                        <button type="button">
                            <strong>(&n.title)</strong>
                            <span>(&n.message)</span>
                        </button>
                        <button type="button" aria-label="Dismiss">"×"</button>
                    </div>
                }
            </div>
            <p hidden=(true)>"You're all caught up."</p>
            <div class="tn-toasts" aria-live="polite" aria-relevant="additions text"></div>
        </section>
    })
}
