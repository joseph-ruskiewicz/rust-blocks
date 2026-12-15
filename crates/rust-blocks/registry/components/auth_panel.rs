// From topcoat-auth 0.1.0. Enable cargo feature auth.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::auth::*;
#[component]
pub async fn auth_panel(cx: &Cx, data: Providers) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbauth">
                <div class="tools" data-preview=(data.preview.to_string())>
                    <strong>"Account"</strong>
                    if data.preview {
                        <span>"Local preview · No real sign-in"</span>
                    }
                </div>
                <div class="account">
                    <h2>"Welcome back"</h2>
                    <div class="providers">
                        for n in data.names {
                            <button type="button" data-provider=(&n)>
                                "Continue with "
                                (&n)
                            </button>
                        }
                    </div>
                    <button type="button" data-logout="" hidden=(true)>
                        "Sign out"
                    </button>
                    <output aria-live="polite"></output>
                </div>
            </section>
        },
    )
}
