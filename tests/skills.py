"""Verify the public skill archives and their links on each installation page."""
from concurrent.futures import ThreadPoolExecutor
from io import BytesIO
from pathlib import Path
from sys import argv
from urllib.request import urlopen
from zipfile import ZipFile

base = (argv[1] if len(argv) > 1 else "https://rustblocks.dev").rstrip("/")


def read(path):
    with urlopen(base + path, timeout=30) as response:
        return response.read()


def check(name):
    path = "/skills/" + name + ".zip"
    payload = read(path)
    assert payload == Path("dist" + path).read_bytes(), path
    filename = name + "/SKILL.md"
    with ZipFile(BytesIO(payload)) as archive:
        assert archive.namelist() == [filename]
        assert archive.read(filename) == skills[filename]
    slug = name.removeprefix("topcoat-")
    if name != "topcoat-blocks":
        route = "/" + slug
        if slug in {"graph", "prompt"}:
            route += "/docs/installation"
        assert path.encode() in read(route), route


if __name__ == "__main__":
    assert b"/skills/all.zip" in read("/")
    bundle = read("/skills/all.zip")
    assert bundle == Path("dist/skills/all.zip").read_bytes()
    with ZipFile(BytesIO(bundle)) as archive:
        skills = {path: archive.read(path) for path in archive.namelist()}
    assert len(skills) == 66
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(check, [path.split("/")[0] for path in skills]))
    print("Verified the bundle, 66 skill archives and all installation links.")
