// From topcoat-datepicker 0.1.0. Enable cargo feature datepicker.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::datepicker::*;
#[component]
pub async fn date_picker(cx: &Cx, data: Picker) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbdatepicker">
                <div class="tools" data-blocked=(data.blocked.join(","))>
                    <strong>(data.label)</strong>
                    <select aria-label="Mode">
                        <option>"Single date"</option>
                        <option>"Date range"</option>
                    </select>
                    <select aria-label="Locale">
                        for l in ["en-US", "en-GB", "fr-FR", "de-DE", "ja-JP", "es-ES"] {
                            <option>(l)</option>
                        }
                    </select>
                </div>
                <div class="fields">
                    <label>
                        "Start"
                        <input type="date">
                    </label>
                    <label hidden=(true)>
                        "End"
                        <input type="date">
                    </label>
                    <label>
                        "Time"
                        <input type="time" value="09:00">
                    </label>
                </div>
                <div class="presets">
                    for s in ["Today", "Tomorrow", "Next week"] {
                        <button type="button">(s)</button>
                    }
                </div>
                <output></output>
                <p></p>
            </section>
        },
    )
}
