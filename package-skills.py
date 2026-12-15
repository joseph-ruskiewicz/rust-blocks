"""Package the public agent skills from the same checkouts as build-vercel.sh."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent
LIBRARIES = """
activity calendar code command comments diff dock editor files filters flow forms gantt graph grid image kanban
layout map media metrics notify pdf pivot presence prompt report sheet signature terminal timeline tour tree upload whiteboard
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
    package(output / "all.zip", skills)


if __name__ == "__main__":
    main()
