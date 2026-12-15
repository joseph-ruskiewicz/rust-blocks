"""Package the public agent skills from the same checkouts as build-vercel.sh."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent
LIBRARIES = """
activity auth calendar canvas code color command comments databuilder datepicker
diff dock editor files filters flow forms gantt gauge graph
grid heatmap image inspector kanban layout map markdown media metrics
notify onboarding pdf pivot presence prompt query report select settings
sheet signature slides sparkline terminal timeline tour tree upload whiteboard
""".split()


def package(archive, skills):
    with ZipFile(archive, "w") as bundle:
        for name, content in skills.items():
            bundle.writestr(ZipInfo(f"{name}/SKILL.md"), content, ZIP_DEFLATED)


def main():
    output = ROOT / "dist/skills"
    output.mkdir(parents=True, exist_ok=True)
    repos = [ROOT] + [ROOT.parent / f"topcoat-{key}" for key in LIBRARIES]
    skills = {}
    for repo in repos:
        name = "rust-blocks" if repo == ROOT else repo.name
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
