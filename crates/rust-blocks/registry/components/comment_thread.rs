// From topcoat-comments 0.1.0. Enable cargo feature comments.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::comments::*;
#[component]
pub async fn comment_thread(cx: &Cx, data: Thread) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbcomments">
                <div class="tools" data-closed=(data.resolved.to_string())>
                    <strong>(&data.anchor)</strong>
                    <button type="button" data-resolve="">"Resolve"</button>
                </div>
                <div class="posts" aria-live="polite">
                    for c in data.comments() {
                        <div
                            data-id=(c.id.to_string())
                            data-parent=(c
                                .parent
                                .map(|v| v.to_string())
                                .unwrap_or_default())
                        >
                            <b>(&c.author)</b>
                            <p>(&c.text)</p>
                        </div>
                    }
                </div>
                <div class="compose">
                    <button type="button" data-cancel="" hidden=(true)></button>
                    <textarea
                        maxlength="2000"
                        aria-label="Comment"
                        placeholder="Write a comment or mention @someone"
                    ></textarea>
                    <div>
                        <span role="status"></span>
                        <button type="button" class="primary" data-post="">
                            "Post comment"
                        </button>
                    </div>
                </div>
            </section>
        },
    )
}
