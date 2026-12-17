//! Render the same blocks for the static site and the local Topcoat server.
use crate::components::{code_block::code_block, dropdown::dropdown, select::select};
use topcoat::{
    Result,
    context::Cx,
    view::{ViewExt, view},
};

pub(crate) const CLIENTS: &[(&str, &str)] = &[
    ("--global", "Shared global skill"),
    ("codex", "Codex skill"),
    ("claude", "Claude Code skill"),
    ("agy", "Antigravity CLI (agy) skill"),
];

fn options(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|&(value, label)| (value.into(), label.into()))
        .collect()
}

async fn field(cx: &Cx, name: &str, label: &str, items: &[(&str, &str)]) -> Result<String> {
    let selected = items.first().map_or("", |item| item.0).to_owned();
    let name = name.to_owned();
    let label = label.to_owned();
    let options = options(items);
    Ok(view! {
        select(label: label, name: name, selected: selected, options: options)
    }
    .single()
    .await?
    .render(cx))
}

async fn method(cx: &Cx, name: &str, label: &str) -> Result<String> {
    let mut methods = vec![("cli", "Topcoat Blocks CLI")];
    methods.extend_from_slice(CLIENTS);
    field(cx, name, label, &methods).await
}

pub async fn docs(cx: &Cx) -> Result<String> {
    let presets = ["Lagoon", "Ember", "Midnight", "Orchard"].map(|s| (s, s));
    let actions = options(&[
        ("css", "Theme CSS"),
        ("json", "Theme JSON"),
        ("html", "Save HTML"),
    ]);
    let export = view! {
        dropdown(label: "Export".to_string(), actions: actions)
    }
    .single()
    .await?
    .render(cx);
    Ok(include_str!("../static/docs.html")
        .replace(
            "<!-- method -->",
            &method(cx, "method", "Installation method").await?,
        )
        .replace(
            "<!-- preset -->",
            &field(cx, "preset", "Preset", &presets).await?,
        )
        .replace("<!-- export -->", &export))
}

pub async fn installer(cx: &Cx) -> Result<String> {
    let category = field(
        cx,
        "category",
        "Library category",
        &[("", "All categories")],
    )
    .await?;
    Ok(include_str!("../static/topcoat-blocks.html")
        .replace("<!-- category -->", &category)
        .replace(
            "<!-- format -->",
            &method(cx, "format", "Command format").await?,
        ))
}

pub async fn code_script(cx: &Cx) -> Result<String> {
    let block = view! { code_block(code: "", highlight: false) }
        .single()
        .await?
        .render(cx);
    Ok(include_str!("../static/code-block.js")
        .replace(
            "<!-- block-styles -->",
            include_str!("../static/code-block.css"),
        )
        .replace(
            "<!-- code-block -->",
            &block
                .replace('\\', "\\\\")
                .replace('`', "\\`")
                .replace("${", "\\${"),
        ))
}

pub async fn examples(cx: &Cx) -> Result<String> {
    // Only static labels enter these JS templates. File names are added using Option in the browser.
    let client = field(cx, "client", "Skill client", CLIENTS).await?;
    let file = field(cx, "source", "Source file", &[]).await?;
    Ok(code_script(cx).await?
        + &include_str!("../static/example-tabs.js")
            .replace("<!-- client -->", &client)
            .replace("<!-- source -->", &file))
}
