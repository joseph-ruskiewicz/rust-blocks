use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use super::topcoat_datepicker::*;
#[component]
pub async fn date_picker(cx: &Cx, data: Picker) -> Result<impl View> {
    Ok(
        view! {
            <section class="tb-datepicker">
                <div class="tools" data-blocked=(data.blocked.join(","))>
                    <strong>(data.label)</strong>
                    select(attrs: attributes! { aria-label="Mode" },
                        <option>"Single date"</option>
                        <option>"Date range"</option>
                    )
                    select(attrs: attributes! { aria-label="Locale" },
                        for l in ["en-US", "en-GB", "fr-FR", "de-DE", "ja-JP", "es-ES"] {
                            <option>(l)</option>
                        }
                    )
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
