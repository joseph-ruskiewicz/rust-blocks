import "./prism-extra.js";
import { extensions, mountSearchSelect } from "./search-select.js";
import { highlight } from "./highlight.js";

const languages = {
  plain: "Plain text",
  ada: "Ada",
  nasm: "Assembly (NASM)",
  bash: "Bash",
  basic: "BASIC",
  batch: "Batch",
  c: "C",
  csharp: "C#",
  cpp: "C++",
  clojure: "Clojure",
  cmake: "CMake",
  cobol: "COBOL",
  css: "CSS",
  csv: "CSV",
  d: "D",
  dart: "Dart",
  diff: "Diff",
  docker: "Dockerfile",
  elixir: "Elixir",
  erlang: "Erlang",
  fsharp: "F#",
  fortran: "Fortran",
  go: "Go",
  gradle: "Gradle",
  graphql: "GraphQL",
  groovy: "Groovy",
  handlebars: "Handlebars",
  haskell: "Haskell",
  hcl: "HCL / Terraform",
  html: "HTML",
  http: "HTTP",
  ini: "INI",
  java: "Java",
  js: "JavaScript",
  json: "JSON",
  json5: "JSON5",
  julia: "Julia",
  kotlin: "Kotlin",
  latex: "LaTeX",
  less: "Less",
  lisp: "Lisp",
  lua: "Lua",
  makefile: "Makefile",
  markdown: "Markdown",
  matlab: "MATLAB",
  mermaid: "Mermaid",
  nginx: "nginx",
  nim: "Nim",
  objectivec: "Objective-C",
  ocaml: "OCaml",
  pascal: "Pascal",
  perl: "Perl",
  php: "PHP",
  powershell: "PowerShell",
  protobuf: "Protocol Buffers",
  python: "Python",
  r: "R",
  jsx: "React JSX",
  tsx: "React TSX",
  regex: "Regular expression",
  ruby: "Ruby",
  rust: "Rust",
  sass: "Sass",
  scala: "Scala",
  scheme: "Scheme",
  scss: "SCSS",
  solidity: "Solidity",
  sql: "SQL",
  swift: "Swift",
  toml: "TOML",
  typescript: "TypeScript",
  vbnet: "VB.NET",
  wasm: "WebAssembly",
  xml: "XML",
  yaml: "YAML",
  zig: "Zig",
};

const aliases = new Map();
for (const [ext, id] of Object.entries(extensions))
  aliases.set(id, (aliases.get(id) || id) + " " + ext + " ." + ext);

const style = document.createElement("style");
style.textContent = `
.rb-language {position:relative;display:inline-block;max-width:100%;color:#243039;font:400 14px/1.4 system-ui,sans-serif}
.rb-language input {box-sizing:border-box;width:12rem;max-width:100%;padding:6px 28px 6px 10px;border:1px solid #ccd1d4;border-radius:6px;font:inherit;color:inherit;background:white;text-overflow:ellipsis}
.rb-language::after {content:"";position:absolute;right:12px;top:40%;width:6px;height:6px;border:solid currentColor;border-width:0 1.5px 1.5px 0;transform:rotate(45deg);pointer-events:none}
.rb-language:focus-within::after {display:none}
.rb-language input:focus {outline:2px solid #60abe5;outline-offset:1px;padding-right:8px}
.rb-language input::placeholder {color:inherit;opacity:.75}
.rb-language .options {box-sizing:border-box;position:fixed;inset:auto;margin:0;overflow:auto;overscroll-behavior:contain;background:white;color:inherit;border:1px solid #ccd1d4;border-radius:8px;padding:4px;box-shadow:0 6px 22px #0003;text-align:left;font:inherit}
.rb-language [role=option],.rb-language .options p {padding:7px 10px;border-radius:5px;cursor:pointer;margin:0}
.rb-language [aria-selected=true] {font-weight:700}
.rb-language .current,.rb-language [role=option]:hover {background:#e2eff5}
.rb-file .rb-language {color:#eef4f2}
.rb-file .rb-language :is(input,.options) {background:#25363e;border-color:#ffffff40}
.rb-file .rb-language :is(.current,[role=option]:hover) {background:#405967}
`;
document.head.append(style);

function positionList(input, list) {
  const rect = input.getBoundingClientRect();
  const width = Math.min(innerWidth - 16, Math.max(rect.width, 220));
  const below = innerHeight - rect.bottom;
  const above = below < 280 && rect.top > below;
  Object.assign(list.style, {
    width: width + "px",
    left: Math.max(8, Math.min(rect.left, innerWidth - width - 8)) + "px",
    maxHeight: Math.min(280, (above ? rect.top : below) - 12) + "px",
    top: above ? "auto" : rect.bottom + 4 + "px",
    bottom: above ? innerHeight - rect.top + 4 + "px" : "auto",
  });
}

// Keep the override with the source file when the panel switches files.
export function languagePicker(code, source = code) {
  const detected = source.dataset.language || "plain";
  const text = source.textContent;
  const root = document.createElement("span");
  root.className = "rb-language";
  root.innerHTML = `<input role="combobox" aria-label="Highlight language"
    aria-autocomplete="list" aria-expanded="false" placeholder="Search languages"
    autocomplete="off" spellcheck="false">
    <span class="options" role="listbox" popover="manual"></span>`;
  const input = root.querySelector("input");
  const list = root.querySelector(".options");
  const choices = new Map([["Auto (" + languages[detected] + ")", ""]]);
  for (const [id, name] of Object.entries(languages)) choices.set(name, id);
  for (const [label, id] of choices) {
    const item = document.createElement("span");
    item.textContent = label;
    item.dataset.aliases = aliases.get(id) || id;
    list.append(item);
    if (id === (source.dataset.override || "")) input.value = label;
  }
  const position = () => positionList(input, list);
  list.onbeforetoggle = (event) => {
    if (event.newState === "open") {
      position();
      window.addEventListener("resize", position);
      window.addEventListener("scroll", position, true);
    } else {
      window.removeEventListener("resize", position);
      window.removeEventListener("scroll", position, true);
    }
  };
  mountSearchSelect(root, true);
  root.addEventListener("selectionchange", (event) => {
    // Native selectionchange also bubbles from the text input.
    if (event.target !== root) return;
    source.dataset.override = choices.get(event.detail[0]);
    highlight(code, text, source.dataset.override || detected);
  });
  highlight(code, text, source.dataset.override || detected);
  return root;
}
