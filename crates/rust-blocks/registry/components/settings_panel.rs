// From topcoat-settings 0.1.0. Enable cargo feature settings.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::settings::*;
#[component]
pub async fn settings_panel(cx: &Cx, data: Preferences) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbsettings">
                <div class="tools">
                    <strong>"Preferences"</strong>
                    <output aria-live="polite"></output>
                </div>
                <div class="groups">
                    <div class="sections">
                        for section in ["General", "Appearance", "Notifications"] {
                            <button type="button">(section)</button>
                        }
                    </div>
                    <div class="panes">
                        <label>
                            "Workspace name"
                            <input
                                type="text"
                                maxlength="50"
                                required=(true)
                                value=(data.name)
                            >
                        </label>
                        <label>
                            "Theme"
                            <select>
                                for theme in ["System", "Light", "Dark"] {
                                    <option selected=(data.theme == theme)>(theme)</option>
                                }
                            </select>
                        </label>
                        <label>
                            <input type="checkbox" checked=(data.digest)>
                            " Weekly digest"
                        </label>
                    </div>
                </div>
                <div class="tools">
                    <button type="button" data-discard="">"Discard"</button>
                    <button type="button" class="primary">"Save changes"</button>
                </div>
            </section>
        },
    )
}
