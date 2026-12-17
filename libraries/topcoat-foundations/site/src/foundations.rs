use crate::components::topcoat_foundations::*;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{Child, View, attributes, component, view},
};

#[route(GET "./foundations.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./foundations.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

use crate::components::accordion::*;
use crate::components::alert::*;
use crate::components::alert_dialog::*;
use crate::components::aspect_ratio::*;
use crate::components::avatar::*;
use crate::components::badge::*;
use crate::components::breadcrumb::*;
use crate::components::button::*;
use crate::components::button_group::*;
use crate::components::card::*;
use crate::components::carousel::*;
use crate::components::checkbox::*;
use crate::components::collapsible::*;
use crate::components::context_menu::*;
use crate::components::dialog::*;
use crate::components::direction::*;
use crate::components::dropdown_menu::*;
use crate::components::empty::*;
use crate::components::field::*;
use crate::components::floating::FloatingSide;
use crate::components::hover_card::*;
use crate::components::input::*;
use crate::components::input_group::*;
use crate::components::input_otp::*;
use crate::components::item::*;
use crate::components::kbd::*;
use crate::components::label::*;
use crate::components::menubar::*;
use crate::components::navigation_menu::*;
use crate::components::pagination::*;
use crate::components::popover::*;
use crate::components::progress::*;
use crate::components::radio_group::*;
use crate::components::scroll_area::*;
use crate::components::select::*;
use crate::components::separator::*;
use crate::components::sheet::*;
use crate::components::sidebar::*;
use crate::components::skeleton::*;
use crate::components::slider::*;
use crate::components::spinner::*;
use crate::components::switch::*;
use crate::components::table::*;
use crate::components::tabs::*;
use crate::components::textarea::*;
use crate::components::toast::*;
use crate::components::toggle::*;
use crate::components::tooltip::*;
use crate::components::typography::*;

#[route(GET "./demo.css")]
async fn gallery_style(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("demo.css")))?)
}

#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
}

#[component]
async fn sample(cx: &Cx, name: &str, #[default] core: bool, child: Child<'_>) -> Result<impl View> {
    let prefix = if core {
        "topcoat ui add"
    } else {
        "topcoat-blocks add"
    };
    let title = name.replace('_', " ");
    Ok(view! {
        <section class="fb-sample" id=(name)>
            <h3><a href=(format!("#{name}"))>(title)</a></h3>
            <div class="fb-preview">(child)</div>
            <button
                type="button"
                class="fb-copy"
                aria-label=(format!("Copy install command for {name}"))
            >
                <code>(format!("{prefix} {name}"))</code>
                <span>"Copy"</span>
            </button>
        </section>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|v| v == "1");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Foundations · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/foundations/foundations.css">
                <link rel="stylesheet" href="/foundations/demo.css">
                <script defer=(true) src="/foundations/foundations.js"></script>
                <script defer=(true) src="/foundations/demo.js"></script>
            </head>
            <body>
                <main class="fb-gallery">
                    if !embedded {
                        <nav>
                            <a href="/">"Topcoat Blocks"</a>
                            <a href="/docs?library=foundations">"Docs"</a>
                            <a href="/code/topcoat-foundations.html">"Source"</a>
                        </nav>
                        <h1>"Foundations"</h1>
                        <p>
                            "Try each control and copy its install command. Use the Topcoat CLI for built-ins and "
                            <a href="https://crates.io/crates/topcoat-blocks-cli">
                                "topcoat-blocks-cli"
                            </a>
                            " from GitHub for extensions. " <a href="/topcoat-blocks#cli">"CLI setup"</a>
                        </p>
                        <details>
                            <summary>"Install the agent skill"</summary>
                            <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Download skill ZIP"</a></p>
                        </details>
                        <div class="fb-tools">
                            <input
                                type="search"
                                placeholder="Find a component"
                                aria-label="Find a component"
                            >
                            <a href="#built-ins">"Topcoat UI · 34"</a>
                            <a href="#extensions">"Blocks · 15"</a>
                        </div>
                        <p hidden=(true) data-no-results="">
                            "No matching components."
                        </p>
                    }
                    <div id="extensions">
                        <h2>"Topcoat Blocks"</h2>
                        <div class="fb-grid">
                            sample(
                                name: "toast",
                                toast(trigger: "Show toast", message: "Draft saved")
                            )
                            sample(
                                name: "slider",
                                slider(label: "Volume", name: "volume", value: 65)
                            )
                            sample(
                                name: "input_group",
                                input_group(
                                    label: "Workspace address",
                                    <span>"https://"</span>
                                    <input aria-label="Workspace" placeholder="studio">
                                    <span>".dev"</span>
                                )
                            )
                            sample(
                                name: "button_group",
                                button_group(
                                    label: "Text alignment",
                                    for align in ["Left", "Center", "Right"] {
                                        <button
                                            type="button"
                                            aria-pressed=((align == "Left").to_string())
                                        >
                                            (align)
                                        </button>
                                    }
                                )
                            )
                            sample(
                                name: "input_otp",
                                input_otp(
                                    label: "Verification code",
                                    name: "code",
                                    attrs: attributes! { placeholder="000000" }
                                )
                            )
                            sample(
                                name: "collapsible",
                                collapsible(
                                    title: "Shipping options",
                                    <p>"Standard delivery takes 3–5 days."</p>
                                )
                            )
                            sample(
                                name: "context_menu",
                                context_menu(
                                    label: "Right-click or tap",
                                    actions: &["Open", "Duplicate", "Archive"]
                                )
                            )
                            sample(
                                name: "menubar",
                                menubar(
                                    label: "Document",
                                    menus: &[
                                        ("File", &["New", "Open", "Save"]),
                                        ("Edit", &["Cut", "Copy", "Paste"]),
                                    ]
                                )
                            )
                            sample(
                                name: "empty",
                                empty(
                                    title: "No drafts",
                                    description: "New drafts will appear here."
                                )
                            )
                            sample(
                                name: "item",
                                item(
                                    title: "Design brief",
                                    description: "Updated yesterday",
                                    <span>"PDF"</span>
                                )
                            )
                            sample(
                                name: "scroll_area",
                                scroll_area(
                                    label: "Recent versions",
                                    for i in (1..=12).rev() {
                                        <p>
                                            "Version "
                                            (i)
                                        </p>
                                    }
                                )
                            )
                            sample(
                                name: "carousel",
                                carousel(
                                    label: "Seasons",
                                    <div>"Spring"</div>
                                    <div>"Summer"</div>
                                    <div>"Autumn"</div>
                                    <div>"Winter"</div>
                                )
                            )
                            sample(
                                name: "aspect_ratio",
                                aspect_ratio(<span>"16 / 9"</span>)
                            )
                            sample(
                                name: "direction",
                                direction(
                                    rtl: true,
                                    <p lang="ar">"مرحباً بكم في توب كوت"</p>
                                )
                            )
                            sample(
                                name: "typography",
                                typography(
                                    <h3>"Release notes"</h3>
                                    <p>
                                        "Use "
                                        <code>"add"</code>
                                        " to install a component."
                                    </p>
                                )
                            )
                        </div>
                    </div>
                    if !embedded {
                        <div id="built-ins">
                            <h2>"Topcoat UI"</h2>
                            <div class="fb-grid">
                                sample(
                                    core: true,
                                    name: "accordion",
                                    accordion(
                                        accordion_item(
                                            accordion_trigger("How do I install?")
                                            accordion_content("Copy the command below.")
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "alert",
                                    alert(
                                        alert_title("All changes saved")
                                        alert_description("Your workspace is up to date.")
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "alert_dialog",
                                    <button type="button" data-open="">
                                        "Open alert dialog"
                                    </button>
                                    alert_dialog(
                                        open: false,
                                        attrs: attributes! { aria-label="Preview" },
                                        dialog_content(
                                            <p>"Preview"</p>
                                            <form method="dialog"><button>"Close"</button></form>
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "avatar",
                                    avatar(avatar_fallback("JR"))
                                )
                                sample(core: true, name: "badge", badge("Published"))
                                sample(
                                    core: true,
                                    name: "breadcrumb",
                                    breadcrumb(
                                        breadcrumb_list(
                                            breadcrumb_item(
                                                breadcrumb_link(attrs: attributes! { href="/" }, "Home")
                                            )
                                            breadcrumb_separator()
                                            breadcrumb_item(breadcrumb_page("Foundations"))
                                        )
                                    )
                                )
                                sample(core: true, name: "button", button("Save changes"))
                                sample(
                                    core: true,
                                    name: "card",
                                    card(
                                        card_header(
                                            card_title("Team plan")
                                            card_description("5 seats available")
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "checkbox",
                                    <label>
                                        checkbox()
                                        " Email updates"
                                    </label>
                                )
                                sample(
                                    core: true,
                                    name: "dialog",
                                    <button type="button" data-open="">"Open dialog"</button>
                                    dialog(
                                        open: false,
                                        attrs: attributes! { aria-label="Preview" },
                                        dialog_content(
                                            <p>"Preview"</p>
                                            <form method="dialog"><button>"Close"</button></form>
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "dropdown_menu",
                                    dropdown_menu(
                                        dropdown_menu_trigger(target: "actions", "Actions")
                                        dropdown_menu_content(
                                            id: "actions",
                                            dropdown_menu_item(close: Some("actions"), "Edit")
                                            dropdown_menu_item(close: Some("actions"), "Archive")
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "field",
                                    field(
                                        field_label(attrs: attributes! { for="email" }, "Email")
                                        input(
                                            attrs: attributes! { id="email" type="email" placeholder="you@example.com" }
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "floating",
                                    popover(
                                        popover_trigger(target: "above", "Open above")
                                        popover_content(
                                            id: "above",
                                            side: FloatingSide::Top,
                                            "Positioned with FloatingSide::Top"
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "hover_card",
                                    hover_card(
                                        <a href="/docs">"Topcoat Docs"</a>
                                        hover_card_content("Browse installation guides.")
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "input",
                                    input(
                                        attrs: attributes! { aria-label="Name" placeholder="Full name" }
                                    )
                                )
                                sample(core: true, name: "kbd", kbd(kbd_group("Ctrl + K")))
                                sample(
                                    core: true,
                                    name: "label",
                                    label(attrs: attributes! { for="updates" }, "Updates")
                                    checkbox(attrs: attributes! { id="updates" })
                                )
                                sample(
                                    core: true,
                                    name: "navigation_menu",
                                    navigation_menu(
                                        navigation_menu_list(
                                            navigation_menu_item(
                                                navigation_menu_link(
                                                    attrs: attributes! { href="/docs" },
                                                    "Docs"
                                                )
                                            )
                                            navigation_menu_item(
                                                navigation_menu_link(
                                                    attrs: attributes! { href="/templates" },
                                                    "Templates"
                                                )
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "pagination",
                                    pagination(
                                        pagination_content(
                                            pagination_item(
                                                pagination_link(
                                                    active: true,
                                                    attrs: attributes! { href="#extensions" },
                                                    "1"
                                                )
                                            )
                                            pagination_item(
                                                pagination_link(
                                                    attrs: attributes! { href="#built-ins" },
                                                    "2"
                                                )
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "popover",
                                    popover(
                                        popover_trigger(target: "help", "Show details")
                                        popover_content(id: "help", "Saved to your workspace.")
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "progress",
                                    progress(
                                        value: 62.0,
                                        attrs: attributes! { aria-label="Uploading" }
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "radio_group",
                                    radio_group(
                                        <label>
                                            radio_group_item(
                                                attrs: attributes! { name="plan" value="monthly" checked=(true) }
                                            )
                                            " Monthly"
                                        </label>
                                        <label>
                                            radio_group_item(
                                                attrs: attributes! { name="plan" value="annual" }
                                            )
                                            " Annual"
                                        </label>
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "select",
                                    select(
                                        attrs: attributes! { aria-label="Plan" },
                                        <option>"Starter"</option>
                                        <option>"Team"</option>
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "separator",
                                    <div class="w-full">
                                        "Projects"
                                        separator()
                                        "Archive"
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "sheet",
                                    <button type="button" data-open="">"Open sheet"</button>
                                    sheet(
                                        open: false,
                                        attrs: attributes! { aria-label="Preview" },
                                        sheet_content(
                                            <p>"Preview"</p>
                                            <form method="dialog"><button>"Close"</button></form>
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "sidebar",
                                    sidebar_provider(
                                        sidebar(
                                            collapsible: SidebarCollapsible::None,
                                            sidebar_content(
                                                <a href="/docs">"Documentation"</a>
                                                <a href="/templates">"Templates"</a>
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "skeleton",
                                    skeleton(attrs: attributes! { class="h-8 w-40" })
                                )
                                sample(core: true, name: "spinner", spinner())
                                sample(
                                    core: true,
                                    name: "switch",
                                    <label>
                                        switch()
                                        " Notifications"
                                    </label>
                                )
                                sample(
                                    core: true,
                                    name: "table",
                                    table(
                                        table_body(
                                            table_row(
                                                table_cell("Starter")
                                                table_cell("$0")
                                            )
                                            table_row(
                                                table_cell("Team")
                                                table_cell("$20")
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "tabs",
                                    tabs(
                                        tabs_list(
                                            tabs_trigger(
                                                active: true,
                                                attrs: attributes! { href="#extensions" },
                                                "Blocks"
                                            )
                                            tabs_trigger(
                                                attrs: attributes! { href="#built-ins" },
                                                "Topcoat UI"
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "textarea",
                                    textarea(
                                        attrs: attributes! { aria-label="Notes" placeholder="Write a note" }
                                    )
                                )
                                sample(core: true, name: "toggle", toggle("Bold"))
                                sample(
                                    core: true,
                                    name: "tooltip",
                                    tooltip(
                                        <button type="button">"Hover or focus"</button>
                                        tooltip_content("Quick tip")
                                    )
                                )
                            </div>
                        </div>
                    }
                    if !embedded {
                        if std::env::var_os("RUST_BLOCKS_EXPORT").is_some() {
                            <script defer=(true) src="/example-tabs.js"></script>
                        }
                    }
                </main>
            </body>
        </html>
    })
}
