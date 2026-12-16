"""Run after package-templates.py and package-skills.py to pin offline assets."""
import gzip
import json
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
dist = root / "dist"
registry = json.loads((root/"static/registry.js").read_text().split(" = ",1)[1].strip().rstrip(";"))
skills = {p.parent.name:p.read_text() for p in (dist/"skills").glob("*/SKILL.md")}
assert set(skills) == {"rust-blocks"} | {"topcoat-"+key for key in registry}
templates = {}
for slug in sorted(["traffic-dashboard","support-inbox","file-workspace","sales-dashboard",
                    "document-review","team-workspace","studio-ide"] +
                   [line.split()[0] for line in (root/"templates/apps.txt").read_text().splitlines()]):
    files = {}
    with ZipFile(dist/(slug+".zip")) as archive:
        for entry in archive.infolist():
            if entry.is_dir():
                continue
            assert entry.filename.startswith(slug+"/")
            name = entry.filename[len(slug)+1:]
            assert not set(name.split("/")) & {"", ".", ".."} and "\\" not in name
            data = archive.read(entry)
            try:
                files[name] = data.decode()
            except UnicodeDecodeError:
                files[name] = list(data)
    assert "Cargo.toml" in files
    templates[slug] = files
# Package ordinary Rust modules and their include_str! assets. The installed
# application only needs Topcoat and any third-party dependencies of these modules.
base = root / "crates/rust-blocks/registry"
components = {}
helpers = {}
licenses = {}
for name, modules in registry.items():
    repo = root / "libraries" / ("topcoat-" + name)
    licenses[name] = (repo / "LICENSE").read_text()
    for module in modules:
        source = (base / "components" / (module + ".rs")).read_text().split("\n", 1)[1]
        source = source.replace("rust_blocks::pulldown_cmark::", "pulldown_cmark::")
        source = source.replace("/// Enable the prompt feature of rust-blocks.\n", "")
        source = source.replace(f"rust_blocks::{name}::", f"super::topcoat_{name}::")
        assert "rust_blocks::" not in source
        components[module] = dict(library=name, source=source)
    if name == "prompt":
        continue
    files = {}
    for path in sorted((repo / "crates" / repo.name / "src").iterdir()):
        if path.name.startswith("."):
            continue
        text = path.read_text()
        if path.suffix == ".rs":
            text = text.replace("crate::", f"crate::components::topcoat_{name}::")
            text = text.replace("topcoat_editor::", "super::topcoat_editor::")
            # The local geometry doctest imports its package. Apps use the copied module.
            text = text.replace("use topcoat_graph::", "use crate::components::topcoat_graph::")
        files["mod.rs" if path.name == "lib.rs" else path.name] = text
    if name == "pdf":
        files["mod.rs"] = files["mod.rs"].replace("../vendor/", "")
        for asset in (repo / "crates" / repo.name / "vendor").iterdir():
            if asset.is_file() and not asset.name.startswith("."):
                files[asset.name] = asset.read_bytes().decode()
    helpers[name] = files
payload = json.dumps(dict(registry=registry, skills=skills, templates=sorted(templates),
                          components=components, helpers=helpers, licenses=licenses,
                          manifest=(base/"registry.toml").read_text()),sort_keys=True).encode()
(root/"crates/topcoat-blocks/catalog.json.gz").write_bytes(gzip.compress(payload,mtime=0))
(root/"crates/topcoat-blocks/templates.json.gz").write_bytes(
    gzip.compress(json.dumps(templates, sort_keys=True).encode(),mtime=0))
