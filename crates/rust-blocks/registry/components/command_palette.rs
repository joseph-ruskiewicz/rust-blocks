// From topcoat-command 0.1.1. Enable cargo feature command.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::command::Palette;
#[component]
pub async fn command_palette(
    cx: &Cx,
    label: String,
    palette: Palette,
    #[default] expanded: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tcp" aria-label=(&label)>
            <button
                class="tcp-launch"
                type="button"
                aria-expanded=(expanded.to_string())
            >
                <span>(&label)</span>
                <kbd>"Ctrl / ⌘ K"</kbd>
            </button>
            <div class="tcp-panel" hidden=(!expanded)>
                <label>
                    <svg
                        width="21"
                        height="21"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                    >
                        <circle cx="10" cy="10" r="7"></circle>
                        <path d="M15 15l6 6"></path>
                    </svg>
                    <input
                        role="combobox"
                        aria-expanded="true"
                        aria-label="Search commands"
                        autocomplete="off"
                        placeholder="Search commands…"
                        spellcheck="false"
                    >
                    <button type="button" data-close="" aria-label="Close palette">
                        <kbd>"Esc"</kbd>
                    </button>
                </label>
                <div class="tcp-results" role="listbox" aria-label="Commands">
                    for cmd in palette.commands() {
                        <div
                            role="option"
                            aria-selected="false"
                            data-id=(&cmd.id)
                            data-key=(cmd
                                .shortcut
                                .map(|k| k.to_string().to_lowercase())
                                .unwrap_or_default())
                            data-words=(&cmd.keywords)
                        >
                            <span>(&cmd.group)</span>
                            <strong>(&cmd.label)</strong>
                            if let Some(key) = cmd.shortcut {
                                <kbd>
                                    (format!("Alt ⇧ {}", key.to_ascii_uppercase()))
                                </kbd>
                            }
                        </div>
                    }
                </div>
                <div class="tcp-foot">
                    <span role="status"></span>
                    <span>"↑ ↓ Move　↵ Run"</span>
                </div>
            </div>
        </section>
    })
}
