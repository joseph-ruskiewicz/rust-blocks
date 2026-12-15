// From topcoat-files 0.1.0. Enable cargo feature files.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::files::Explorer;
#[component]
pub async fn file_browser(cx: &Cx, title: String, explorer: Explorer) -> Result<impl View> {
    Ok(view! {
        <section class="tfm">
            <div class="tfm-top">
                <h1>(title)</h1>
                <button type="button">"Reset"</button>
            </div>
            <div class="tfm-path" aria-label="Breadcrumbs"></div>
            <div class="tfm-content">
                <div class="tfm-list">
                    for entry in explorer.entries() {
                        <div
                            data-path=(&entry.path)
                            data-folder=(entry.text.is_none().to_string())
                        >
                            <span>(&entry.path)</span>
                            <pre>(entry.text.as_deref().unwrap_or(""))</pre>
                        </div>
                    }
                </div>
                <div class="tfm-preview">
                    <strong>"Preview"</strong>
                    <pre>"Choose a file to preview it."</pre>
                </div>
            </div>
            <div class="tfm-bottom">
                <output aria-live="polite"></output>
                <select aria-label="Destination folder"></select>
                <button type="button">"Move"</button>
            </div>
        </section>
    })
}
