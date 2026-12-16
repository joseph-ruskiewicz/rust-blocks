"""Verify the local skill, offline CLI, ZIP and optional published installation pages."""
import gzip
import json
import re
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from sys import argv
from urllib.request import urlopen
from zipfile import ZipFile

root = Path("skills/topcoat-blocks")
catalog = json.loads(gzip.decompress(Path("crates/topcoat-blocks/catalog.json.gz").read_bytes()))
refs = {f"references/{key}.md" for key in catalog["registry"]}
files = {"SKILL.md", *refs}
guide = (root / "SKILL.md").read_text()
assert set(re.findall(r"\]\((references/[^)]+)\)", guide)) == refs
assert set(catalog["skills"]) == files
assert not list(Path("libraries").glob("*/skills/*/SKILL.md"))
archive = Path("dist/skills/topcoat-blocks.zip")
assert archive.read_bytes() == Path("dist/skills/all.zip").read_bytes()
with ZipFile(archive) as bundle:
    assert sorted(bundle.namelist()) == sorted("topcoat-blocks/" + path for path in files)
    for name in files:
        body = (root / name).read_bytes()
        assert body == bundle.read("topcoat-blocks/" + name)
        assert body == catalog["skills"][name].encode()
        assert body == (Path("dist") / root / name).read_bytes()

if len(argv) > 1:
    def read(path):
        with urlopen(argv[1].rstrip("/") + path, timeout=30) as response:
            return response.read()

    def check(slug):
        route = "/" + slug
        if slug in {"graph", "prompt"}:
            route += "/docs/installation"
        assert b"/skills/topcoat-blocks.zip" in read(route), route

    assert read("/skills/topcoat-blocks.zip") == archive.read_bytes()
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(check, ["", *catalog["registry"]]))
print(f"Verified one Topcoat Blocks skill with {len(refs)} references.")
