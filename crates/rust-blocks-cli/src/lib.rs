use flate2::read::GzDecoder;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    env, fs,
    io::Write,
    path::{Component, Path},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "Rust Blocks
  rust-blocks init <directory>
  rust-blocks list
  rust-blocks add <library...|all>
  rust-blocks skills install <codex|claude|gemini> [library...|all]
  rust-blocks template <name> [directory]
  rust-blocks upgrade

Run add and upgrade in a Topcoat UI app. Skills install in the current directory.
Upgrade updates the `rust-blocks` lockfile entry and leaves editable sources alone.";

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

fn catalog() -> Result<Value> {
    Ok(serde_json::from_reader(GzDecoder::new(
        &include_bytes!("../catalog.json.gz")[..],
    ))?)
}

fn select<'a>(names: &[String], registry: &'a Value, skills: bool) -> Result<BTreeSet<&'a str>> {
    let map = registry.as_object().unwrap();
    if names.is_empty() || (names.len() == 1 && names[0] == "all") {
        return Ok(map.keys().map(String::as_str).collect());
    }
    names
        .iter()
        .map(|name| {
            let short = name.strip_prefix("topcoat-").unwrap_or(name);
            let key = if skills && name != "rust-blocks" {
                format!("topcoat-{short}")
            } else {
                short.to_owned()
            };
            map.get_key_value(&key)
                .map(|(k, _)| k.as_str())
                .ok_or_else(|| format!("Unknown library {name}. Run rust-blocks list.").into())
        })
        .collect()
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
    let keys = select(names, skills, true)?;
    directory(base)?;
    let dest = base.join("skills");
    directory(&dest)?;
    let mut plan = vec![];
    for key in keys {
        let dir = dest.join(key);
        if dir.symlink_metadata().is_ok() {
            directory(&dir)?
        }
        let file = dir.join("SKILL.md");
        let body = skills[key].as_str().unwrap();
        if let Ok(meta) = file.symlink_metadata() {
            if meta.is_file() && fs::read(&file)? == body.as_bytes() {
                continue;
            }
            return Err(format!("Refusing to replace {}", file.display()).into());
        }
        plan.push((file, body));
    }
    for (file, body) in plan {
        directory(file.parent().unwrap())?;
        fs::File::create_new(&file)?.write_all(body.as_bytes())?;
        println!("Installed {}", file.display());
    }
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
        .ok_or("Unknown template. Run rust-blocks list.")?;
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

fn execute(args: &[String], command: &str) -> Result<()> {
    let data = catalog()?;
    let registry = &data["registry"];
    let argv: Vec<_> = args.iter().map(String::as_str).collect();
    match argv.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{}", HELP.replace("rust-blocks ", &format!("{command} ")))
        }
        ["--version" | "-V"] => println!("{command} {}", env!("CARGO_PKG_VERSION")),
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
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        ["init", dir] => {
            if dir.starts_with('-') || Path::new(dir).symlink_metadata().is_ok() {
                return Err("Choose a new directory".into());
            }
            run(
                "topcoat",
                &[
                    "new",
                    dir,
                    "--minimal",
                    "--interaction",
                    "topcoat",
                    "--ui",
                    "--tailwind",
                    "--icons",
                    "iconify",
                    "--no-interactive",
                    "--no-git",
                ],
            )?;
        }
        ["template", name] => template(name, name, &data["templates"])?,
        ["template", name, dir] => template(name, dir, &data["templates"])?,
        ["skills", "install", client, ..] => install(client, &args[3..], &data["skills"])?,
        ["upgrade"] => run("cargo", &["update", "-p", "rust-blocks"])?,
        ["add", _, ..] => {
            let keys = select(&args[1..], registry, false)?;
            if !Path::new("components.toml").is_file() || !Path::new("Cargo.toml").is_file() {
                return Err(
                    "Run inside a Topcoat UI app with components.toml and Cargo.toml".into(),
                );
            }
            let features = if args[1] == "all" {
                "all".to_owned()
            } else {
                keys.iter().copied().collect::<Vec<_>>().join(",")
            };
            let mut command = vec!["ui", "add"];
            let reactive = keys.contains("graph") || keys.contains("prompt");
            let state = fs::read_to_string("components.toml")?;
            for key in keys {
                for c in registry[key].as_array().unwrap() {
                    let name = c.as_str().unwrap();
                    let path = format!("src/components/{name}.rs");
                    if Path::new(&path).symlink_metadata().is_ok() {
                        let section = format!("[registries.rust-blocks.components.{name}]");
                        if !state.lines().any(|line| line.trim() == section) {
                            return Err(format!(
                                "Existing component at {path} belongs to another source"
                            )
                            .into());
                        }
                        println!("Keeping {path}");
                    } else {
                        command.push(name);
                    }
                }
            }
            command.extend(["--registry", "rust-blocks"]);
            if reactive {
                run(
                    "cargo",
                    &["add", "topcoat", "--features", "runtime,icon-iconify"],
                )?;
            }
            run(
                "cargo",
                &["add", "rust-blocks@0.1.6", "--features", &features],
            )?;
            if command.len() > 4 {
                run("topcoat", &command)?;
            }
        }
        _ => return Err(HELP.replace("rust-blocks ", &format!("{command} ")).into()),
    }
    Ok(())
}

pub fn main_for(command: &str) {
    if let Err(err) = execute(&env::args().skip(1).collect::<Vec<_>>(), command) {
        eprintln!("{command}: {err}");
        std::process::exit(1)
    }
}
