"""Read the library sources shared by the demos and the offline CLI."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]


def load_catalog():
    registry = {}
    components = {}
    manifest = ["version = 1"]
    for library in sorted((ROOT / "libraries").glob("topcoat-*")):
        name = library.name.removeprefix("topcoat-")
        registry[name] = []
        text = (library / "registry.toml").read_text()
        for section in re.split(r"(?m)^\[components\.", text)[1:]:
            local = section.split("]", 1)[0]
            source = f"components/{local}.rs"
            if f'source = "{source}"' not in section:
                raise ValueError(f"Expected {source} in {library}")
            # Upload and Prompt each have a file_upload component.
            key = "prompt_file_upload" if (name, local) == ("prompt", "file_upload") else local
            if key in components:
                raise ValueError(f"Duplicate component: {key}")
            registry[name].append(key)
            components[key] = dict(library=name, source=(library / source).read_text())
            section = section.replace(local + "]", key + "]", 1)
            manifest.append("[components." + section.replace(source, f"components/{key}.rs").strip())
        if not registry[name]:
            raise ValueError(f"No components in {library}")
    return registry, components, "\n\n".join(manifest) + "\n"


def helper_files(library):
    # Existing apps store assets beside mod.rs. Keep installed paths and hashes stable.
    files = {}
    for directory in ("helpers", "assets"):
        for path in sorted((library / directory).glob("*")):
            if path.name.startswith("."):
                continue
            if path.name in files:
                raise ValueError(f"Duplicate helper or asset: {path}")
            text = path.read_bytes().decode()
            if directory == "helpers":
                text = re.sub(r'(include_(?:str|bytes)!\(")\.\./assets/', r'\1', text)
            files[path.name] = text
    return files
