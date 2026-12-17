"""Check the exported Rust markup before a browser can repair malformed controls."""
from html.parser import HTMLParser
from pathlib import Path


class Controls(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.path = path
        self.containers = []
        self.selects = 0
        self.menus = 0
        self.feed(path.read_text())
        self.close()
        assert not self.containers, path

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag in ("select", "datalist"):
            self.containers.append(tag)
        if tag == "select":
            assert attrs.get("data-slot") == "select", self.path
            self.selects += 1
        if tag == "option":
            assert self.containers, f"Option outside its control in {self.path}"
        if tag == "details" and "tb-action-dropdown" in attrs.get("class", "").split():
            self.menus += 1

    def handle_endtag(self, tag):
        if tag in ("select", "datalist"):
            assert self.containers.pop() == tag, self.path


dist = Path("dist")
demos = (
    "activity artifacts canvas checkout databuilder datepicker files filters gantt image "
    "inbox metrics pdf pivot query report select settings signature"
)
for name in demos.split():
    assert Controls(dist / f"{name}-embed.html").selects, name
for name in ("account", "ide", "lab", "publisher", "review", "studio", "workspace"):
    assert Controls(dist / f"{name}.html").selects, name
for name in ("review", "sheet", "signature", "studio"):
    assert Controls(dist / f"{name}.html").menus, name
print("Verified Select and Dropdown markup in exported demos and templates")
