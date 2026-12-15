// From topcoat-forms 0.1.1. Enable cargo feature forms.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::forms::{Form, Kind};
#[component]
pub async fn form_wizard(
    cx: &Cx,
    title: String,
    form: Form,
    endpoint: String,
    #[default] documents: bool,
) -> Result<impl View> {
    Ok(view! {
        <form class="tfm" action=(endpoint) method="post" novalidate=(true)>
            <aside>
                <h1>(title)</h1>
                <ol>
                    for step in form.steps() {
                        <li>(&step.title)</li>
                    }
                    <li>"Review"</li>
                </ol>
            </aside>
            <div class="tfm-pane">
                for (i, step) in form.steps().iter().enumerate() {
                    <fieldset hidden=(i > 0)>
                        <legend>(&step.title)</legend>
                        for f in &step.fields {
                            <div
                                class="tfm-field"
                                data-key=(&f.key)
                                data-limit=(f.limit)
                                data-parent=(f
                                    .condition
                                    .as_ref()
                                    .map_or("", |c| c.0.as_str()))
                                data-value=(f
                                    .condition
                                    .as_ref()
                                    .map_or("", |c| c.1.as_str()))
                            >
                                <div class="tfm-row">
                                    <label>
                                        <span>
                                            (&f.label)
                                            if !f.required {
                                                " (optional)"
                                            }
                                        </span>
                                        if let Kind::Choice(items) = &f.kind {
                                            <select
                                                name=(format!("field_{}", f.key))
                                                required=(f.required)
                                            >
                                                <option value="">"Choose one"</option>
                                                for option in items {
                                                    <option value=(option)>(option)</option>
                                                }
                                            </select>
                                        } else {
                                            <input
                                                type=(f.kind.input_type())
                                                name=(format!("field_{}", f.key))
                                                required=(f.required)
                                                maxlength="160"
                                            >
                                        }
                                    </label>
                                </div>
                                if f.limit > 1 {
                                    <button type="button" data-add="">"+ Add another"</button>
                                }
                                <small role="alert"></small>
                            </div>
                        }
                        if documents && i + 1 == form.steps().len() {
                            <label>
                                "Documents (optional)"
                                <input type="file" multiple=(true)>
                                <small>
                                    "Local preview only. Files stay on this device."
                                </small>
                            </label>
                        }
                    </fieldset>
                }
                <fieldset hidden=(true)>
                    <legend>"Review"</legend>
                    <dl></dl>
                </fieldset>
                <p role="status"></p>
                <footer>
                    <button type="button" data-back="">"Back"</button>
                    <button type="submit">"Continue"</button>
                </footer>
            </div>
        </form>
    })
}
