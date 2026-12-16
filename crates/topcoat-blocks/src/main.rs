mod blocks;
use flate2::read::GzDecoder;
use serde_json::Value;
use std::{
    env, fs,
    io::Write,
    path::{Component, Path},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "Topcoat Blocks
  topcoat-blocks list
  topcoat-blocks add <component...|all>
  topcoat-blocks update <component...|all>
  topcoat-blocks remove <component...|all>
  topcoat-blocks skills install <codex|claude|gemini>
  topcoat-blocks template <name> [directory]

Create an app with topcoat new. Run component commands in a Topcoat UI app.
Install one project skill with local references for all libraries.
Use topcoat-<library> for a whole group. Component names accept hyphens or underscores.";

fn run(tool: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(tool)
        .args(args)
        .status()
        .map_err(|e| format!("Cannot run {tool}: {e}"))?;
    if !status.success() {
        return Err(format!("{tool} failed ({status})").into());
    }
    Ok(())
}

fn catalog(bytes: &[u8]) -> Result<Value> {
    Ok(serde_json::from_reader(GzDecoder::new(bytes))?)
}

fn directory(path: &Path) -> Result<()> {
    if let Ok(meta) = path.symlink_metadata() {
        if !meta.is_dir() {
            return Err(format!("Expected a real directory at {}", path.display()).into());
        }
    } else {
        fs::create_dir(path)?
    }
    Ok(())
}

fn install(client: &str, names: &[String], skills: &Value) -> Result<()> {
    let base = Path::new(match client {
        "codex" => ".agents",
        "claude" => ".claude",
        "gemini" => ".gemini",
        _ => return Err("Choose codex, claude or gemini".into()),
    });
    // Older clients may supply library names. Every install now includes the full skill.
    for name in names {
        let short = name.strip_prefix("topcoat-").unwrap_or(name);
        if !matches!(
            name.as_str(),
            "all" | "blocks" | "topcoat-blocks" | "rust-blocks"
        ) && skills[format!("references/{short}.md")].is_null()
        {
            return Err(format!("Unknown library {name}. Run the list command.").into());
        }
    }
    let dest = base.join("skills/topcoat-blocks");
    for path in [base, &base.join("skills"), &dest, &dest.join("references")] {
        directory(path)?;
    }
    let mut plan = vec![];
    for (key, content) in skills.as_object().ok_or("Invalid skill catalog")? {
        let file = dest.join(key);
        let body = content.as_str().ok_or("Invalid skill file")?;
        if let Ok(meta) = file.symlink_metadata() {
            if meta.is_file() && fs::read(&file)? == body.as_bytes() {
                continue;
            }
            return Err(format!("Refusing to replace {}", file.display()).into());
        }
        plan.push((file, body));
    }
    for (file, body) in plan {
        fs::File::create_new(&file)?.write_all(body.as_bytes())?;
    }
    println!("Topcoat Blocks skill ready at {}", dest.display());
    Ok(())
}

fn template(name: &str, dest: &str, templates: &Value) -> Result<()> {
    let name = if name == "dashboard" {
        "traffic-dashboard"
    } else {
        name
    };
    let files = templates[name]
        .as_object()
        .ok_or("Unknown template. Run the list command.")?;
    let root = Path::new(dest);
    fs::create_dir(root).map_err(|e| format!("Cannot create {dest}: {e}"))?;
    for (relative, value) in files {
        if !Path::new(relative)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        {
            return Err("Invalid template path".into());
        }
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut out = fs::File::create_new(path)?;
        if let Some(text) = value.as_str() {
            out.write_all(text.as_bytes())?
        } else {
            out.write_all(&serde_json::from_value::<Vec<u8>>(value.clone())?)?
        }
    }
    println!("Created {dest}. See {dest}/README.md for run instructions.");
    Ok(())
}

fn execute(args: &[String]) -> Result<()> {
    let argv: Vec<_> = args.iter().map(String::as_str).collect();
    match argv.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            return Ok(());
        }
        ["--version" | "-V"] => {
            println!("topcoat-blocks {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => {}
    }
    if matches!(argv.first(), Some(&"template")) {
        let templates = catalog(include_bytes!("../templates.json.gz"))?;
        return match argv.as_slice() {
            ["template", name] => template(name, name, &templates),
            ["template", name, dir] => template(name, dir, &templates),
            _ => Err(HELP.into()),
        };
    }
    let data = catalog(include_bytes!("../catalog.json.gz"))?;
    let registry = &data["registry"];
    match argv.as_slice() {
        ["list"] => {
            for (name, components) in registry.as_object().unwrap() {
                println!(
                    "{name:16} {}",
                    components
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            println!(
                "Templates: {}",
                data["templates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        ["skills", "install", client, ..] => install(client, &args[3..], &data["skills"])?,
        [action @ ("add" | "update" | "remove"), _, ..] => {
            blocks::apply(action, &args[1..], &data)?
        }
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn main() {
    if let Err(err) = execute(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("topcoat-blocks: {err}");
        std::process::exit(1)
    }
}
