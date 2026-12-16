"""Run after package-templates.py and package-skills.py to pin offline assets."""
import gzip
import json
from pathlib import Path
from zipfile import ZipFile
from catalog import helper_files, load_catalog

root = Path(__file__).resolve().parents[1]
dist = root / "dist"
registry, components, manifest = load_catalog()
skill = root / "skills/topcoat-blocks"
skills = {"SKILL.md": (skill / "SKILL.md").read_text()}
for name in registry:
    path = f"references/{name}.md"
    skills[path] = (skill / path).read_text()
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
helpers = {}
licenses = {}
for name in registry:
    library = root / "libraries" / ("topcoat-" + name)
    licenses[name] = (library / "LICENSE").read_text()
    files = helper_files(library)
    if files:
        helpers[name] = files
payload = json.dumps(dict(registry=registry, skills=skills, templates=sorted(templates),
                          components=components, helpers=helpers, licenses=licenses,
                          manifest=manifest),sort_keys=True).encode()
(root/"crates/topcoat-blocks/catalog.json.gz").write_bytes(gzip.compress(payload,mtime=0))
(root/"crates/topcoat-blocks/templates.json.gz").write_bytes(
    gzip.compress(json.dumps(templates, sort_keys=True).encode(),mtime=0))
