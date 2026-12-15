// From topcoat-timeline 0.1.1. Enable cargo feature timeline.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::timeline::Schedule;
#[component]
pub async fn project_timeline(cx: &Cx, title: String, schedule: Schedule) -> Result<impl View> {
    Ok(view! {
        <section class="ttl">
            <div class="ttl-head">
                <h1>(title)</h1>
                <div>
                    <button type="button" data-zoom="day" aria-pressed="true">
                        "Days"
                    </button>
                    <button type="button" data-zoom="week" aria-pressed="false">
                        "Weeks"
                    </button>
                    <button type="button" data-reset="">"Reset"</button>
                </div>
            </div>
            <div class="ttl-summary"></div>
            <div class="ttl-scroll" tabindex="0" aria-label="Project schedule">
                <div class="ttl-grid">
                    <div class="ttl-axis">
                        <b>"Task"</b>
                        <div class="ttl-dates"></div>
                    </div>
                    <svg class="ttl-lines" aria-hidden="true"></svg>
                    for t in schedule.tasks() {
                        <div
                            class="ttl-row"
                            data-id=(t.id)
                            data-start=(t.start.to_string())
                            data-days=(t.days)
                            data-progress=(t.progress)
                            data-after=(t
                                .dependencies
                                .iter()
                                .map(u32::to_string)
                                .collect::<Vec<_>>()
                                .join(","))
                        >
                            <button class="ttl-name" type="button">
                                <strong>(&t.title)</strong>
                                <small>
                                    (t.start.to_string())
                                    " · "
                                    (t.days)
                                    "d"
                                </small>
                            </button>
                            <div class="ttl-track">
                                <button
                                    type="button"
                                    class="ttl-bar"
                                    aria-label=(format!("Edit {}", t.title))
                                >
                                    <span>
                                        (t.progress)
                                        "%"
                                    </span>
                                </button>
                            </div>
                        </div>
                    }
                </div>
            </div>
            <p role="status">
                "Drag a bar or use the arrow keys to shift dates. Select a task to edit dates and progress."
            </p>
            <dialog>
                <form>
                    <h2></h2>
                    <p></p>
                    <label>
                        "Start date"
                        <input
                            name="start"
                            type="date"
                            required=(true)
                            min="0001-01-01"
                            max="9999-12-31"
                        >
                    </label>
                    <label>
                        "Duration in days"
                        <input
                            type="number"
                            name="days"
                            required=(true)
                            min="1"
                            max="65535"
                        >
                    </label>
                    <label>
                        "Progress (%)"
                        <input
                            name="progress"
                            type="number"
                            required=(true)
                            min="0"
                            max="100"
                        >
                    </label>
                    <div>
                        <button type="button" data-cancel="">"Cancel"</button>
                        <button type="submit">"Save task"</button>
                    </div>
                </form>
            </dialog>
        </section>
    })
}
