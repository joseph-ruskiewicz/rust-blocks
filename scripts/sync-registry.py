"""Build the combined Topcoat registry from the 50 sibling repositories."""
from pathlib import Path
import json
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "crates/rust-blocks"
REGISTRY = PACKAGE / "registry"
HEADER = """[package]
name = "rust-blocks"
version = "0.1.6"
edition = "2024"
rust-version = "1.88"
description = "Optional Topcoat libraries and an editable component registry for Rust applications"
license = "MIT"
repository = "https://github.com/joseph-ruskiewicz/rust-blocks"
homepage = "https://rustblocks.dev"
documentation = "https://rustblocks.dev/rust-blocks"
keywords = ["topcoat", "components", "ui", "charts", "dashboard"]
categories = ["web-programming"]
include = ["src/**", "registry/**", "skills/**", "README.md", "LICENSE", "LICENSE-PROMPT"]

[package.metadata.topcoat-ui]
registry = "registry"

[features]
default = []
"""


def main():
    # The public skill catalog and package offer the same libraries.
    catalog = (ROOT / "package-skills.py").read_text()
    names = sorted(catalog.split('LIBRARIES = """')[1].split('"""')[0].split())
    features = ['all = [\n' + ''.join(f'    "{name}",\n' for name in names) + ']']
    deps = ['pulldown-cmark = { version = "0.13", optional = true, default-features = false, features = ["html"] }']
    lib = ['#![doc = include_str!("../README.md")]','#![forbid(unsafe_code)]',
           '#[cfg(feature = "prompt")]\n#[doc(hidden)]\npub use pulldown_cmark;']
    registry = ['version = 1']
    files = {}
    catalog = {}
    for name in names:
        catalog[name] = []
        crate = f"topcoat-{name}"
        repo = ROOT.parent / crate
        package = repo / "crates" / crate
        version = subprocess.check_output(
            ["cargo", "pkgid", "--offline", "-p", crate], cwd=repo, text=True
        ).strip().split("#")[-1].split("@")[-1]
        if not re.fullmatch(r"\d+\.\d+\.\d+", version):
            raise ValueError(f"Invalid version for {crate}: {version}")
        extra = ', "dep:pulldown-cmark"' if name == "prompt" else ""
        features.append(f'{name} = ["dep:{crate}"{extra}]')
        deps.append(f'{crate} = {{ version = "{version}", optional = true }}')
        lib.append(f'/// [{crate}](https://rustblocks.dev/{name})\n#[cfg(feature = "{name}")]\npub use topcoat_{name} as {name};')
        base = package if name == "prompt" else package / "registry"
        manifest = (base / "registry.toml").read_text()
        for section in re.split(r"(?m)^\[components\.", manifest)[1:]:
            component = section.split("]")[0]
            source = re.search(r'^source = "([^"]+)"', section, re.M)[1]
            code = (base / source).read_text()
            if name == "prompt" and component == "file_upload":
                component = "prompt_file_upload"
            catalog[name].append(component)
            if component in files:
                raise ValueError(f"Duplicate component: {component}")
            # Cargo only exposes direct dependencies to the consuming app.
            code = code.replace(f"topcoat_{name}::", f"rust_blocks::{name}::")
            if name == "prompt" and component == "markdown":
                code = code.replace("use pulldown_cmark::", "use rust_blocks::pulldown_cmark::")
                code = re.sub(r"/// \*\*This component needs.*\n/// .*\n", "/// Enable the prompt feature of rust-blocks.\n", code)
            files[component] = f"// From {crate} {version}. Enable cargo feature {name}.\n" + code
            section = section.replace(section.split("]")[0]+"]", component+"]", 1)
            registry.append("[components." + section.replace(source, f"components/{component}.rs").strip())
    skill = Path("skills/rust-blocks/SKILL.md")
    (PACKAGE / skill).parent.mkdir(parents=True, exist_ok=True)
    (PACKAGE / skill).write_bytes((ROOT / skill).read_bytes())
    (PACKAGE / "Cargo.toml").write_text(HEADER + "\n".join(features) + "\n\n[dependencies]\n" + "\n".join(deps) + "\n")
    (PACKAGE / "src/lib.rs").write_text("\n\n".join(lib) + "\n")
    (REGISTRY / "registry.toml").write_text("\n\n".join(registry) + "\n")
    for component, code in files.items():
        (REGISTRY / "components" / (component+".rs")).write_text(code)
    (ROOT / "static/registry.js").write_text("const registry = " + json.dumps(catalog, indent=2) + ";\n")
    print(f"Generated {len(files)} components for {len(names)} features")


if __name__ == "__main__":
    main()
