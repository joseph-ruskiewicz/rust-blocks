// From topcoat-presence 0.1.0. Enable cargo feature presence.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::presence::*;
#[component]
pub async fn presence_bar(cx: &Cx, data: Room) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbpresence">
                <div class="tools" data-room=(&data.name)>
                    <strong>(&data.name)</strong>
                    <label>
                        "Name "
                        <input maxlength="25" value=(&data.user)>
                    </label>
                    <button type="button" data-leave="">"Leave"</button>
                </div>
                <div class="roster">
                    <div class="faces"></div>
                    <output></output>
                    <span class="editing"></span>
                </div>
                <div class="surface">
                    <div>
                        <b>"Move your cursor here"</b>
                        <p>"Open a second tab in this browser to see both cursors."</p>
                        <a href="" target="_blank" rel="noopener">
                            "Open another tab ↗"
                        </a>
                    </div>
                </div>
                <label class="practice">
                    "Try editing "
                    <input placeholder="Private draft">
                </label>
            </section>
        },
    )
}
