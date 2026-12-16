//! Public routes mounted at /graph on Topcoat Blocks.

mod blocks;
mod docs;

use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::{page, route},
    runtime::link,
    view::{View, attributes, view},
};

use crate::{
    GITHUB_URL, catalog,
    components::button::{ButtonSize, ButtonVariant, button_variants},
    shell,
};

/// The home page: what topcoat-graph is, and a live chart with its code.
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let example = &catalog::HOME_EXAMPLE;

    Ok(view! {
        <div class="flex flex-col gap-10">
            <div class="flex flex-col gap-5">
                <h1 class="text-3xl leading-9 font-[450] tracking-tight text-balance">
                    "Charts for Topcoat."
                    <br>
                    <span class="text-muted-foreground">
                        "Bar, line, area and pie, drawn on the server, readable without script."
                    </span>
                </h1>
                <div class="flex flex-wrap items-center gap-3">
                    link(
                        href: "/graph/docs/introduction",
                        attrs: attributes! {
                            class=(button_variants(
                                ButtonVariant::Primary,
                                ButtonSize::Md,
                            ))
                        },
                        "Get Started"
                    )
                    <a
                        href=(GITHUB_URL)
                        class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))
                    >
                        icon(data: iconify_icon!("lucide:github"))
                        "GitHub"
                    </a>
                </div>
            </div>
            shell::example_section(example: example, wide: true)
            shell::pager(path: "/graph")
        </div>
    })
}

/// A plain-text index of the docs for language models, generated from the catalog.
#[route(GET "./llms.txt")]
async fn llms_txt(cx: &Cx) -> Result<String> {
    Ok(catalog::llms_txt())
}
