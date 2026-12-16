"""Publish one Topcoat Blocks skill with local, on-demand library guides."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent


def main():
    source = ROOT / "skills/topcoat-blocks"
    libraries = sorted(p.parent.name.removeprefix("topcoat-")
                       for p in (ROOT / "libraries").glob("topcoat-*/registry.toml"))
    refs = [f"references/{key}.md" for key in libraries]
    guide = (source / "SKILL.md").read_text()
    if not guide.startswith("---\nname: topcoat-blocks\n"):
        raise ValueError("Incorrect skill name")
    if not refs or any(f"]({ref})" not in guide for ref in refs):
        raise ValueError("Missing library links in topcoat-blocks/SKILL.md")
    files = ["SKILL.md", *refs]
    output = ROOT / "dist/skills"
    dest = output / source.name
    (dest / "references").mkdir(parents=True, exist_ok=True)
    archive = output / "topcoat-blocks.zip"
    with ZipFile(archive, "w") as bundle:
        for name in files:
            content = (source / name).read_bytes()
            bundle.writestr(ZipInfo(f"topcoat-blocks/{name}"), content, ZIP_DEFLATED)
            (dest / name).write_bytes(content)
    # Keep the existing bundle URL working for bookmarked downloads.
    (output / "all.zip").write_bytes(archive.read_bytes())
    installer = (ROOT / "scripts/install.sh.in").read_text()
    installer = installer.replace("@CHECKSUM@", sha256(archive.read_bytes()).hexdigest())
    (output.parent / "install.sh").write_text(installer.replace("@LIBRARIES@", " ".join(libraries)))


if __name__ == "__main__":
    main()
