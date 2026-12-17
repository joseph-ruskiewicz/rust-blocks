"""Publish per-module Rust references and standalone previews from the rendered gallery."""

import json
from pathlib import Path
import re
from textwrap import dedent


def foundation_examples():
    # The examples can contain arbitrary nested expressions. Use the closing
    # delimiter at the same indent as sample(), or the last one on a single line.
    source = Path("libraries/topcoat-foundations/site/src/foundations.rs").read_text()
    samples = {}
    pattern = r"^( +)sample\(([^\n]+\)$|.*?^\1\))"
    for _, call in re.findall(pattern, source, re.M | re.S):
        name, example = re.search(r'name: "(\w+)",(.*)', call[:-1], re.S).groups()
        samples[name] = dedent(example).strip()
    return samples


def export_modules(dist, registry, index):
    gallery = (dist / "foundations.html").read_text()
    head = gallery.split("</head>", 1)[0]
    # Keep the rendered control, including Topcoat's runtime bindings, without the
    # gallery's own links, installation controls or unrelated examples.
    controls = dict(
        re.findall(
            r'<section class="fb-sample" id="(\w+)">.*?</h3>(.*?)<button type="button" class="fb-copy"',
            gallery,
            re.S,
        )
    )
    samples = foundation_examples()
    total = 0
    for lib, ids in registry.items():
        base = Path("libraries") / ("topcoat-" + lib)
        site = base / "site/src"
        folder = dist / "modules" / lib
        folder.mkdir(parents=True, exist_ok=True)
        catalog = (
            (site / "catalog.rs").read_text() if lib in ("graph", "prompt") else ""
        )
        for key in ids + index[lib].get("builtins", []):
            local = "file_upload" if key == "prompt_file_upload" else key
            source = (
                (base if key in ids else site) / "components" / (local + ".rs")
            ).read_text()
            functions = re.findall(
                r"^pub (?:async )?fn \w+[^{};]*?(?=\s*\{)", source, re.M
            )
            reference = {
                "source": source,
                "api": functions,
                "description": index[lib]["summary"],
            }
            if catalog:
                doc = catalog.split(f'name: "{local}",', 1)[1].split(
                    "ComponentDoc {", 1
                )[0]
                reference["description"] = re.search(r'description: "([^"]+)"', doc)[1]
                examples = re.findall(r'example!\(\s*(\w+),\s*"([^"]+)"', doc)
                reference["examples"] = examples
                if examples:
                    reference["usage"] = (
                        site / "examples" / (examples[0][0] + ".rs")
                    ).read_text()
            if lib == "foundations":
                comments = re.search(
                    r"((?:///[^\n]*\n)+)(?:#\[[^\n]+\n)*pub async fn "
                    + re.escape(key)
                    + r"\(",
                    source,
                )
                reference["description"] = (
                    comments[1].splitlines()[0][3:].strip().replace("`", "")
                    if comments
                    else "Included with Topcoat UI."
                    if key not in ids
                    else "Part of the Foundations extensions."
                )
                reference["usage"] = samples[key]
                (folder / (key + ".html")).write_text(
                    head
                    + """<link rel="stylesheet" href="/dropdowns.css">
                    <style>body{margin:0}.fb-gallery{padding:0;display:grid;place-items:center;min-height:100vh}
                    .fb-sample{width:min(100%,420px);border:0}.fb-preview{min-height:0;flex-wrap:wrap;padding:12px}
                    </style></head><body><main class="fb-gallery">"""
                    + f'<section class="fb-sample" id="{key}">{controls[key]}</section></main></body></html>'
                )
            (folder / (key + ".json")).write_text(json.dumps(reference))
            total += 1
    print(f"Exported {total} module references")
