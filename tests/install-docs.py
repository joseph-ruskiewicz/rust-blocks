"""Check public installation instructions against the component catalog."""
import json
from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
catalog = json.loads((root / "static/registry.js").read_text().split(" = ", 1)[1].strip().rstrip(";"))
cli = "https://crates.io/crates/topcoat-blocks-cli"
install = "cargo install topcoat-blocks-cli --locked"
legacy = re.compile(
    r"(?:crates\.io/crates/|docs\.rs/|cargo (?:add|install|update -p) |--registry )"
    r"(?:rust-blocks(?:-cli)?|topcoat-(?!cli\b|blocks-cli\b)[\w-]+)\b"
    r"|Legacy (?:individual crate|umbrella crate|Cargo registry)"
)


def check(path):
    text = path.read_text()
    bad = legacy.search(text)
    assert not bad, (path, bad.group())
    return text


for key, components in catalog.items():
    folder = root / "libraries" / ("topcoat-" + key)
    readme = check(folder / "README.md")
    assert not re.search(r"\buse (?:rust_blocks|topcoat_\w+)::", readme), key
    assert cli in readme and install in readme, key
    commands = re.findall(r"^topcoat-blocks add (.+)$", readme, re.M)
    assert commands and all(set(args.split()) <= set(components) for args in commands), key
    assert cli in check(folder / "skills" / folder.name / "SKILL.md"), key
    guide = folder / "site/src"
    if key == "graph":
        guide /= "guides.rs"
    elif key == "prompt":
        guide /= "docs/slug.rs"
    else:
        guide /= key + ".rs"
    assert cli in check(guide), guide

for path in [root / "README.md", *root.glob("crates/*/README.md"),
             root / "static/docs.html", root / "static/rust-blocks.html", root / "src/main.rs"]:
    assert cli in check(path), path
check(root / "static/book.js")
print(f"Checked installation docs for {len(catalog)} libraries")
