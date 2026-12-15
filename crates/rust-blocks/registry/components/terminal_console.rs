// From topcoat-terminal 0.1.0. Enable cargo feature terminal.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::terminal::Terminal;
#[component]
pub async fn terminal_console(cx: &Cx, title: String, terminal: Terminal) -> Result<impl View> {
    Ok(view! {
        <section class="tcsh" data-limit=(terminal.limit().to_string())>
            <div class="tcsh-top">
                <strong>(title)</strong>
                <button type="button">"Clear"</button>
            </div>
            <div class="tcsh-log" role="log" aria-label="Terminal output" tabindex="0">
                (terminal.transcript())
            </div>
            <form>
                <span aria-hidden="true">"❯"</span>
                <input
                    aria-label="Command"
                    autocomplete="off"
                    spellcheck="false"
                    autocapitalize="off"
                    placeholder="Enter a command"
                >
            </form>
        </section>
    })
}
