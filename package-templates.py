"""Package self-contained demo workspaces without build artifacts or local settings."""
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

# Only ship the public app entry points and the files installed by Topcoat Blocks.
APPS = {
    "traffic-dashboard": ["calendar.rs"],
    "support-inbox": ["layout.rs", "demo.js"],
    "file-workspace": ["tree.rs", "project.js"],
    "sales-dashboard": ["dashboard.rs"],
    "studio-ide": ["ide.rs", "bootstrap.js", "studio.js", "studio.css"],
    "document-review": ["review.rs", "pdf.rs", "review.js", "review.css", "brief.pdf", "dunes.png"],
    "team-workspace": ["workspace.rs", "relay.rs", "workspace.js", "workspace.css", "init.js"],
}
for row in Path("templates/apps.txt").read_text().splitlines():
    slug, module = row.split()
    APPS[slug] = [f"{module}.{ext}" for ext in ("rs", "css", "js")]


def package(slug, sources):
    root = Path("templates") / slug
    files = ["README.md", "Cargo.toml", "Cargo.lock", ".gitignore", "LICENSE",
             "site/Cargo.toml", "site/build.rs", "site/styles.css", "site/components.toml",
             "site/topcoat-blocks.json", "site/src/main.rs", "site/src/components.rs"]
    if slug == "document-review":
        files.append("THIRD-PARTY.txt")
    files.extend("site/src/" + source for source in sources)
    state = json.loads((root / "site/topcoat-blocks.json").read_text())
    for path in state["hashes"]:
        if Path(path).is_absolute() or ".." in Path(path).parts:
            raise ValueError(path)
        files.append("site/src/components/" + path)
    with ZipFile(f"dist/{slug}.zip", "w") as archive:
        for name in sorted(files):
            file = root / name
            if not file.resolve().is_relative_to(root.resolve()):
                raise ValueError(file)
            archive.writestr(ZipInfo(f"{slug}/{name}"), file.read_bytes(), ZIP_DEFLATED)


if __name__ == "__main__":
    Path("dist").mkdir(exist_ok=True)
    for slug, sources in APPS.items():
        package(slug, sources)
