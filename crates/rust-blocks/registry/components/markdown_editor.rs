// From topcoat-editor 0.1.1. Enable cargo feature editor.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn markdown_editor(
    cx: &Cx,
    label: String,
    source: String,
    endpoint: String,
    #[default] name: Option<String>,
) -> Result<impl View> {
    Ok(view! {
        <section class="ted" data-endpoint=(endpoint) aria-label=(&label)>
            <div class="ted-head">
                <h1>(&label)</h1>
                <div class="ted-modes" role="group" aria-label="Editor layout">
                    for mode in ["Write", "Split", "Preview"] {
                        <button
                            type="button"
                            data-mode=(mode)
                            aria-pressed=((mode == "Split").to_string())
                        >
                            (mode)
                        </button>
                    }
                </div>
            </div>
            <div class="ted-sheet">
                <div class="ted-tools" role="group" aria-label="Formatting">
                    for (key, title, text) in [
                        ("heading", "Heading", "H2"),
                        ("bold", "Bold", "B"),
                        ("italic", "Italic", "I"),
                        ("strike", "Strikethrough", "S"),
                        ("code", "Inline code", "<>"),
                        ("quote", "Quote", "“ ”"),
                        ("list", "Bullet list", "• List"),
                        ("task", "Task list", "☑ Task"),
                        ("link", "Insert link", "Link"),
                    ] {
                        <button
                            type="button"
                            data-format=(key)
                            title=(title)
                            aria-label=(title)
                        >
                            (text)
                        </button>
                    }
                    <button type="button" data-download="">"Download .md"</button>
                </div>
                <div class="ted-panels">
                    <label>
                        <span>"Markdown"</span>
                        <textarea
                            spellcheck="true"
                            name=(name.unwrap_or_else(|| "markdown".into()))
                        >
                            (source)
                        </textarea>
                    </label>
                    <section>
                        <span>"Preview"</span>
                        <div class="ted-output" tabindex="0"></div>
                    </section>
                </div>
                <footer>
                    <span role="status"></span>
                    <span class="ted-count"></span>
                </footer>
            </div>
        </section>
    })
}
