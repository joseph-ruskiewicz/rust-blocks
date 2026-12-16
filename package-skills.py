"""Package the public agent skills from the same checkouts as build-vercel.sh."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent
LIBRARIES = """
activity agent artifacts auth breadcrumbs calendar canvas cart checkout code
color command comments databuilder datepicker diff dock drawer editor files
filters flow forms gantt gauge graph grid heatmap image inbox
inspector kanban layout map markdown media mentions metrics modal notify
onboarding pdf pivot popover presence pricing prompt query reactions reasoning
report select settings sheet sidebar signature slides sparkline tabs terminal
timeline tour tree upload whiteboard
""".split()


def package(archive, skills):
    with ZipFile(archive, "w") as bundle:
        for name, content in skills.items():
            bundle.writestr(ZipInfo(f"{name}/SKILL.md"), content, ZIP_DEFLATED)


def main():
    output = ROOT / "dist/skills"
    output.mkdir(parents=True, exist_ok=True)
    repos = [ROOT] + [ROOT / "libraries" / f"topcoat-{key}" for key in LIBRARIES]
    skills = {}
    for repo in repos:
        name = "topcoat-blocks" if repo == ROOT else repo.name
        source = repo / "skills" / name / "SKILL.md"
        content = source.read_text(encoding="utf-8")
        if not content.startswith(f"---\nname: {name}\n"):
            raise ValueError(f"Incorrect skill name in {source}")
        skills[name] = content
    for name, content in skills.items():
        package(output / f"{name}.zip", {name: content})
        (output / name).mkdir(exist_ok=True)
        (output / name / "SKILL.md").write_bytes(content.encode())
    package(output / "all.zip", skills)
    catalog = "\n".join(f"{name} {sha256(content.encode()).hexdigest()}"
                        for name, content in skills.items())
    installer = (ROOT / "scripts/install.sh.in").read_text()
    (output.parent / "install.sh").write_text(installer.replace("@CATALOG@", catalog))


if __name__ == "__main__":
    main()
