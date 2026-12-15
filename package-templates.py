"""Bundle selected public examples as standalone workspaces without the docs UI."""
import io
from pathlib import Path
import re
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

# Pin public revisions so local experiments never enter downloadable archives.
STARTERS = [
    ("layout", "support-inbox", "45b383ac665d6c0a36c9b6b4318c5cf0bb7f938f",
     "Edit the sample tickets and panel renderer. Drafts and status changes reset on reload."),
    ("tree", "file-workspace", "22a4905bf0868725559ef69636982df50365ffb3",
     "Replace the sample file map and tree. The editor posts Markdown to the local preview route and keeps changes in memory."),
    ("calendar", "traffic-dashboard", "6c13144e2899c8548c1c2c0f93446cfe43420da5",
     "Replace the sample traffic generator with your own data source. The date range is stored in the query string."),
]


def application(source, name, title):
    if name == "calendar":
        source = source[:source.index('<article id="install">')] + source[source.index("</main>"):]
        source = source.replace('Topcoat Calendar · Date ranges', title)
        source = source.replace('Topcoat Calendar', title).replace('Date range picker', 'Traffic report')
        source = re.sub(r' +<link rel="canonical"[^>]+>| +<meta\s+name="description"[^>]+>| +<a href="#install".*?</a>', '', source)
    else:
        source = source[:source.index("let embedded =")] + source[source.index("Ok(view!"):]
        source = source[:source.index("<body ")] + "<body>\n                " + source[source.index("<main>"):]
        source = source[:source.index("if !embedded")] + source[source.index("</main>"):]
        source = re.sub(r"<title>.*?</title>", f'<title>"{title}"</title>', source, flags=re.S)
        source = source.replace("page, parse_query_params,", "page,")
        if name == "tree":
            source = source.replace("let q = parse_query_params", "let q = topcoat::router::parse_query_params")
    return source


def package(name, slug, revision, note):
    title = slug.replace("-", " ").title()
    archive = subprocess.check_output([
        "git", "-C", f"../topcoat-{name}", "archive", "--format=zip", revision,
        ".gitignore", "Cargo.toml", "Cargo.lock", "LICENSE", "crates", "site"
    ])
    readme = f"""# {title}

Use Rust stable and the Topcoat 0.12 CLI. The first build fetches dependencies and Tailwind.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=4000 cargo run --locked
```

Open http://127.0.0.1:4000/{name}. Start in site/src/{name}.rs.

{note}

Based on https://github.com/joseph-ruskiewicz/topcoat-{name}/tree/{revision}.
See LICENSE for the MIT license.
"""
    with ZipFile(io.BytesIO(archive)) as src, ZipFile(f"dist/{slug}.zip", "w") as out:
        for path in src.namelist() + ["README.md"]:
            if path.endswith("/") or path in {"site/src/notes.txt", "site/src/usage.txt"}:
                continue
            content = readme.encode() if path == "README.md" else src.read(path)
            if path == f"site/src/{name}.rs":
                content = application(content.decode(), name, title).encode()
            out.writestr(ZipInfo(f"{slug}/{path}"), content, compress_type=ZIP_DEFLATED)


def package_ide():
    root = Path("templates/studio-ide")
    paths = [
        "README.md", "Cargo.toml", "Cargo.lock", ".gitignore", "LICENSE",
        "site/Cargo.toml", "site/build.rs", "site/styles.css", "site/components.toml",
        "site/src/main.rs", "site/src/ide.rs", "site/src/components.rs",
        "site/src/bootstrap.js", "site/src/studio.js", "site/src/studio.css",
    ]
    paths += [f"site/src/components/{name}.rs" for name in (
        "dock_workspace", "terminal_console", "code_editor", "file_browser",
        "file_tree", "code_diff", "command_palette", "notification_center",
    )]
    with ZipFile("dist/studio-ide.zip", "w") as out:
        for name in paths:
            out.writestr(ZipInfo(f"studio-ide/{name}"), (root / name).read_bytes(),
                         compress_type=ZIP_DEFLATED)


def package_review():
    root = Path("templates/document-review")
    paths = [
        "THIRD-PARTY.txt",
        "README.md", "Cargo.toml", "Cargo.lock", ".gitignore", "LICENSE",
        "site/Cargo.toml", "site/build.rs", "site/styles.css", "site/components.toml",
        "site/src/main.rs", "site/src/review.rs", "site/src/components.rs",
        "site/src/pdf.rs", "site/src/review.js", "site/src/review.css",
        "site/src/brief.pdf", "site/src/dunes.png",
    ]
    paths += [f"site/src/components/{name}.rs" for name in (
        "pdf_viewer", "image_editor", "signature_pad", "file_browser",
        "file_upload", "code_diff", "markdown_editor", "notification_center",
    )]
    with ZipFile("dist/document-review.zip", "w") as out:
        for name in paths:
            out.writestr(ZipInfo(f"document-review/{name}"), (root / name).read_bytes(),
                         compress_type=ZIP_DEFLATED)


def package_workspace():
    root = Path("templates/team-workspace")
    paths = [
        "README.md", "Cargo.toml", "Cargo.lock", ".gitignore", "LICENSE",
        "site/Cargo.toml", "site/build.rs", "site/styles.css", "site/components.toml",
        "site/src/main.rs", "site/src/workspace.rs", "site/src/components.rs",
        "site/src/relay.rs", "site/src/workspace.js", "site/src/workspace.css",
        "site/src/init.js",
    ]
    paths += [f"site/src/components/{name}.rs" for name in (
        "comment_thread", "presence_bar", "activity_feed",
        "kanban_board", "notification_center",
    )]
    with ZipFile("dist/team-workspace.zip", "w") as out:
        for name in paths:
            out.writestr(ZipInfo(f"team-workspace/{name}"), (root / name).read_bytes(),
                         compress_type=ZIP_DEFLATED)


def package_dashboard():
    root = Path("templates/sales-dashboard")
    paths = [
        "README.md", "Cargo.toml", "Cargo.lock", ".gitignore", "LICENSE",
        "site/Cargo.toml", "site/build.rs", "site/styles.css", "site/components.toml",
        "site/src/main.rs", "site/src/dashboard.rs", "site/src/components.rs",
    ]
    paths += [f"site/src/components/{name}.rs" for name in (
        "pivot_table", "metric_strip", "print_report", "filter_builder",
        "spreadsheet", "data_grid", "date_range_picker", "line_chart",
        "chart", "chart_axis", "chart_tooltip", "chart_legend",
    )]
    with ZipFile("dist/sales-dashboard.zip", "w") as out:
        for name in paths:
            out.writestr(ZipInfo(f"sales-dashboard/{name}"), (root / name).read_bytes(),
                         compress_type=ZIP_DEFLATED)


def package_apps():
    for line in Path("templates/apps.txt").read_text().splitlines():
        slug, mod = line.split()
        root = Path("templates") / slug
        paths = [
            "README.md", "Cargo.toml", "Cargo.lock", ".gitignore", "LICENSE",
            "site/Cargo.toml", "site/build.rs", "site/styles.css", "site/components.toml",
            "site/src/main.rs", "site/src/components.rs",
            *(f"site/src/{mod}.{ext}" for ext in ("rs", "css", "js")),
        ]
        for row in (root / "site/src/components.rs").read_text().splitlines():
            if row.startswith("pub mod "):
                paths.append(f"site/src/components/{row[8:-1]}.rs")
        with ZipFile(f"dist/{slug}.zip", "w") as out:
            for name in paths:
                out.writestr(ZipInfo(f"{slug}/{name}"), (root / name).read_bytes(),
                             compress_type=ZIP_DEFLATED)


if __name__ == "__main__":
    package_apps()
    for starter in STARTERS:
        package(*starter)
    package_ide()
    package_dashboard()
    package_review()
    package_workspace()
