// From topcoat-diff 0.1.1. Enable cargo feature diff.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::diff::Diff;
#[component]
pub async fn code_diff(
    cx: &Cx,
    title: String,
    diff: Diff,
    #[default] editable: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tdf">
            <div class="tdf-head">
                <h1>(title)</h1>
                <div>
                    <button type="button" data-view="split" aria-pressed="true">
                        "Side by side"
                    </button>
                    <button type="button" data-view="unified" aria-pressed="false">
                        "Unified"
                    </button>
                    if editable {
                        <button type="button" data-edit="">"Edit text"</button>
                    }
                </div>
            </div>
            if editable {
                <form hidden=(true)>
                    <label>
                        "Before"
                        <textarea spellcheck="false"></textarea>
                    </label>
                    <label>
                        "After"
                        <textarea spellcheck="false"></textarea>
                    </label>
                    <div>
                        <button type="button" data-cancel="">"Cancel"</button>
                        <button type="submit">"Compare"</button>
                    </div>
                </form>
            }
            <div class="tdf-box">
                <div class="tdf-info">
                    <strong>"Changes"</strong>
                    <span class="tdf-add">
                        "+"
                        (diff.added())
                    </span>
                    <span class="tdf-remove">
                        "−"
                        (diff.removed())
                    </span>
                    <label>
                        <input type="checkbox">
                        " Changes only"
                    </label>
                    <button type="button" data-previous="" aria-label="Previous change">
                        "↑"
                    </button>
                    <button type="button" data-next="" aria-label="Next change">
                        "↓"
                    </button>
                </div>
                <div class="tdf-columns">
                    <span>"Before"</span>
                    <span>"After"</span>
                </div>
                <div class="tdf-lines" tabindex="0" aria-label="Code comparison">
                    for line in diff.lines() {
                        <div data-kind=(line.change.label())>
                            <code>(&line.text)</code>
                        </div>
                    }
                </div>
            </div>
            <p role="status"></p>
        </section>
    })
}
