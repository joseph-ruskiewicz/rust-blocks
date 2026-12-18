"""Run after package-templates.py and package-skills.py to pin offline assets."""
import gzip
from hashlib import sha256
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
# Retain old release fingerprints so the CLI can recognize pristine global
# installs without sending files anywhere or trusting a user-writable marker.
cli = root / "crates/topcoat-blocks"
history = cli / "src/skill-releases.txt"
digest = sha256(json.dumps(skills, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
if history.read_text().splitlines()[-1].split()[0] != digest:
    version = (cli / "Cargo.toml").read_text().split('version = "', 1)[1].split('"', 1)[0]
    with history.open("a") as out:
        out.write(f"{digest} {version}\n")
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
