import "./prism-extra.js";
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

// Keep the override with the source file when the panel switches files.
export function languagePicker(code, source = code) {
  const detected = source.dataset.language || "plain";
  const text = source.textContent;
  const select = document.createElement("select");
  select.setAttribute("aria-label", "Highlight language");
  select.add(new Option(`Auto (${languages[detected]})`, ""));
  for (const [id, name] of Object.entries(languages))
    select.add(new Option(name, id));
  select.value = source.dataset.override || "";
  select.onchange = () => {
    source.dataset.override = select.value;
    highlight(code, text, select.value || detected);
  };
  select.onchange();
  return select;
}
