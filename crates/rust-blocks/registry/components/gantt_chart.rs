// From topcoat-gantt 0.1.0. Enable cargo feature gantt.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::gantt::*;
#[component]
pub async fn gantt_chart(cx: &Cx, data: Schedule) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbgantt">
                <div class="tools">
                    <strong>"Project plan"</strong>
                    <select aria-label="Zoom">
                        <option value="45">"Days"</option>
                        <option value="16">"Weeks"</option>
                    </select>
                    <button type="button">"Reset"</button>
                </div>
                <div hidden=(true)>
                    for task in data.tasks() {
                        <i
                            data-name=(&task.name)
                            data-start=(task.start.to_string())
                            data-days=(task.days.to_string())
                            data-progress=(task.progress.to_string())
                            data-after=(task
                                .after
                                .iter()
                                .map(usize::to_string)
                                .collect::<Vec<_>>()
                                .join(","))
                        ></i>
                    }
                </div>
                <div class="scroll"><div class="plot"></div></div>
                <div class="tools edit">
                    <strong></strong>
                    <label>
                        "Start day "
                        <input type="number" min="1" max="3651">
                    </label>
                    <label>
                        "Days "
                        <input type="number" min="0" max="3650">
                    </label>
                    <label>
                        "Done % "
                        <input type="number" min="0" max="100">
                    </label>
                    <button class="primary" type="button">"Apply"</button>
                </div>
                <output aria-live="polite"></output>
            </section>
        },
    )
}
