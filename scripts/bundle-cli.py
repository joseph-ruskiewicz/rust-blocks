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
payload = json.dumps(dict(registry=registry,skills=skills,templates=templates),sort_keys=True).encode()
(root/"crates/rust-blocks-cli/catalog.json.gz").write_bytes(gzip.compress(payload,mtime=0))
