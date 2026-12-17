"use strict";
for (const field of document.querySelectorAll(".tb-native-select select")) field.id = field.name;
const $ = (id) => document.getElementById(id);
const mode = location.pathname.split("/")[1].split(".")[0],
  docs = mode === "docs";
const display = (n) =>
  ({ databuilder: "Data builder", datepicker: "Date picker", pdf: "PDF" })[n] ||
  n[0].toUpperCase() + n.slice(1);
const presets = {
  Lagoon: ["#066961", "#ffffff", 12],
  Ember: ["#b43c0a", "#fff7ef", 6],
  Midnight: ["#75d9cb", "#16202e", 14],
  Orchard: ["#406524", "#f5faeb", 22],
};
let index,
  current,
  component,
  original,
  draft,
  tab = "html",
  timer,
  serial = 0,
  renderID;
const drafts = new Map();
async function read(url, json = false) {
  const r = await fetch(url);
  if (!r.ok) throw new Error("Could not load " + url);
  return json ? r.json() : r.text();
}
function filter() {
  const q = $("search")
    .value.trim()
    .toLowerCase()
    .replace(/^topcoat-/, "")
    .replaceAll("_", " ");
  const entries = Object.keys(registry).filter(
    (n) =>
      (docs || index[n].editable) &&
      [n, display(n), ...registry[n], index[n].summary]
        .join(" ")
        .replaceAll("_", " ")
        .toLowerCase()
        .includes(q),
  );
  $("matches").textContent =
    entries.length + " " + (docs ? "libraries" : "editable examples");
  $("catalog").replaceChildren();
  for (const n of entries) {
    const a = document.createElement("a");
    a.href = "/" + mode + "?library=" + n;
    a.textContent = display(n);
    if (n === current) a.setAttribute("aria-current", "page");
    a.onclick = (e) => {
      if (e.ctrlKey || e.metaKey || e.shiftKey) return;
      e.preventDefault();
      history.pushState(null, "", a.href);
      load().catch(fail);
    };
    $("catalog").append(a);
  }
  if (!entries.length)
    $("catalog").textContent = "No matches. Try another name.";
}
function commands() {
  const method = $("method").value;
  $("commands").textContent = method === "cli"
    ? "topcoat-blocks add " + component
    : "curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- " + method;
  $("copy").textContent = "Copy commands";
  for (const b of $("modules").children)
    b.setAttribute("aria-pressed", b.textContent === component);
}
function fail(error) {
  $("title").textContent = "Unable to load example";
  $("description").textContent = error.message;
}
async function load() {
  const id = ++serial;
  clearTimeout(timer);
  const key = new URLSearchParams(location.search).get("library");
  current =
    Object.hasOwn(index, key) && (docs || index[key].editable)
      ? key
      : docs
        ? "grid"
        : "heatmap";
  const item = index[current];
  document.body.className = mode;
  $("guide").hidden = $("studio").hidden = true;
  $("title").textContent = display(current);
  document.title = display(current) + " · " + display(mode) + " · Topcoat Blocks";
  $("breadcrumb").textContent = display(mode) + " / topcoat-" + current;
  $("description").textContent = item.summary;
  $("open").href = "/" + current;
  $("source").href = $("rust").href = "/code/" + item.source + ".html";
  for (const a of document.querySelectorAll("nav a")) {
    if (a.origin !== location.origin) continue;
    const target = a.pathname.slice(1);
    if (target === mode) a.setAttribute("aria-current", "page");
    if (target !== "templates")
      a.href =
        "/" +
        target +
        (target === "docs" || item.editable ? "?library=" + current : "");
  }
  filter();
  $("catalog")
    .querySelector("[aria-current]")
    ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  if (docs) {
    $("crate").href = "https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-" + current;
    $("skill").href = "/skills/topcoat-blocks/references/" + current + ".md";
    $("play").hidden = !item.editable;
    $("play").href = "/playground?library=" + current;
    const text = await read($("skill").href);
    if (id !== serial) return;
    $("usage").textContent =
      text.match(/^# [^\n]+\n+([\s\S]*?)(?:\n\n|$)/m)?.[1] || item.summary;
    const snippet = text.match(/\x60{3}rust\n([\s\S]*?)\x60{3}/)?.[1];
    $("snippet").hidden = !snippet;
    if (highlight) highlight($("snippet"), snippet || "", "rust");
    else $("snippet").textContent = snippet || "";
    $("modules").replaceChildren();
    for (const module of registry[current]) {
      const b = document.createElement("button");
      b.textContent = module;
      b.onclick = () => {
        component = module;
        commands();
      };
      $("modules").append(b);
    }
    component = registry[current][0];
    commands();
    $("guide").hidden = false;
  } else {
    const sample = await read("/samples/" + current + ".json", true);
    if (id !== serial) return;
    original = sample;
    draft = drafts.get(current) || { ...sample };
    drafts.set(current, draft);
    selectTab(tab);
    $("studio").hidden = false;
    render();
  }
}
let highlight;
const editor = $("editor"), paint = $("paint");
function syncScroll() {
  paint.scrollTop = editor.scrollTop;
  paint.scrollLeft = editor.scrollLeft;
}
function paintEditor() {
  if (!highlight) return;
  highlight(paint, editor.value + (editor.value.endsWith("\n") ? " " : ""), tab);
  editor.classList.add("painted");
  syncScroll();
}
editor.addEventListener("scroll", syncScroll);
new ResizeObserver(() => {
  paint.style.width = editor.clientWidth + "px";
  syncScroll();
}).observe(editor);
import("/highlight.js").then((syntax) => {
  highlight = syntax.highlight;
  if (docs) highlight($("snippet"), $("snippet").textContent, "rust");
  else paintEditor();
}).catch(() => {}); // Keep the plain textarea usable offline.

function selectTab(key) {
  tab = key;
  editor.value = draft[key];
  paintEditor();
  for (const b of document.querySelectorAll("[data-tab]"))
    b.setAttribute("aria-pressed", b.dataset.tab === key);
}
function lightness(hex) {
  return hex
    .slice(1)
    .match(/../g)
    .reduce((sum, p, i) => {
      const c = parseInt(p, 16) / 255;
      return (
        sum +
        [0.2126, 0.7152, 0.0722][i] *
          (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
      );
    }, 0);
}
function theme() {
  const ink = (color) => (lightness(color) > 0.179 ? "#000000" : "#ffffff");
  const a = $("accent").value,
    s = $("surface").value;
  return {
    "--rb-accent": a,
    "--rb-surface": s,
    "--rb-ink": ink(s),
    "--rb-on-accent": ink(a),
    "--rb-radius": $("radius").value + "px",
  };
}
function stylesheet() {
  return (
    ".rb-theme {\n" +
    Object.entries(theme())
      .map(([k, v]) => "  " + k + ": " + v + ";")
      .join("\n") +
    "\n" +
    `  background:var(--rb-surface); color:var(--rb-ink); accent-color:var(--rb-accent);
}
.rb-theme main>section,.rb-theme .tools,.rb-theme dialog,.rb-theme :is(input,textarea,select,button):not([style]) {
 background-color:var(--rb-surface); color:var(--rb-ink); border-color:color-mix(in srgb,var(--rb-ink) 23%,transparent); border-radius:var(--rb-radius)
}
.rb-theme main>section .tools {background:color-mix(in srgb,var(--rb-accent) 12%,var(--rb-surface))}
.rb-theme main :is(button.primary,button[aria-selected=true],button[aria-pressed=true]:not([style])){background:var(--rb-accent);color:var(--rb-on-accent)}
.rb-theme :focus-visible{outline:2px solid var(--rb-accent);outline-offset:2px}
.rb-theme main :is(h1,h2,strong,output,.scale){color:var(--rb-ink)}
`
  );
}
function page() {
  let markup = draft.html;
  for (const [url, data] of Object.entries(original.assets || {})) {
    markup = markup.replaceAll(url, data);
  }
  const escape = (s, tag) =>
    s.replace(new RegExp("</" + tag, "gi"), "<\\/" + tag);
  const guard =
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; media-src blob: data:; base-uri 'none'; form-action 'none'\">";
  return (
    "<!doctype html><html lang=en><meta charset=utf-8>" +
    guard +
    "<meta name=viewport content='width=device-width,initial-scale=1'><style>*{box-sizing:border-box}body{margin:0;padding:18px;font:15px system-ui}h1{font-size:20px;margin:0 0 16px}" +
    escape(draft.css, "style") +
    "\n" +
    stylesheet() +
    "</style><body class='embed rb-theme'><script>addEventListener('error',e=>parent.postMessage({id:'" +
    renderID +
    "',error:e.message},'*'))<\/script>" +
    markup +
    "<script>" +
    escape(draft.js, "script") +
    "<\/script></body></html>"
  );
}
function render() {
  if (!draft) return;
  clearTimeout(timer);
  renderID = crypto.randomUUID();
  $("status").textContent = "Preview updated";
  $("status").className = "";
  const l = lightness($("accent").value);
  $("contrast").textContent =
    "Button contrast " +
    Math.max(1.05 / (l + 0.05), (l + 0.05) / 0.05).toFixed(2) +
    ":1";
  try {
    sessionStorage.setItem(
      "rb-theme",
      JSON.stringify(
        ["preset", "accent", "surface", "radius"].map((id) => $(id).value),
      ),
    );
  } catch {}
  $("tokens").textContent = stylesheet();
  $("preview").srcdoc = page();
}
function preset() {
  const [a, s, r] = presets[$("preset").value];
  $("accent").value = a;
  $("surface").value = s;
  $("radius").value = r;
  render();
}
function save(content, ext) {
  const url = URL.createObjectURL(new Blob([content], { type: "text/plain" }));
  const a = document.createElement("a");
  a.download = "topcoat-" + current + "." + ext;
  a.href = url;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}
window.addEventListener("message", (e) => {
  if (
    e.source === $("preview").contentWindow &&
    e.data?.id === renderID &&
    typeof e.data.error === "string"
  ) {
    $("status").className = "error";
    $("status").textContent = e.data.error.slice(0, 250);
  }
});
$("search").oninput = () => {
  if (index) filter();
};
$("method").onchange = commands;
$("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText($("commands").textContent);
    $("copy").textContent = "Copied";
  } catch {
    getSelection().selectAllChildren($("commands"));
  }
};
for (const b of document.querySelectorAll("[data-tab]"))
  b.onclick = () => selectTab(b.dataset.tab);
$("editor").oninput = () => {
  draft[tab] = editor.value;
  paintEditor();
  clearTimeout(timer);
  $("status").textContent = "Pending changes";
  if ($("auto").checked) timer = setTimeout(render, 420);
};
$("auto").onchange = () => {
  clearTimeout(timer);
  if ($("auto").checked) render();
};
$("editor").onkeydown = (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
    e.preventDefault();
    render();
  }
};
$("reset").onclick = () => {
  if (
    Object.keys(original).some((k) => draft[k] !== original[k]) &&
    !confirm("Discard edits to this example?")
  )
    return;
  Object.assign(draft, original);
  selectTab(tab);
  render();
};
$("run").onclick = render;
$("preset").onchange = preset;
for (const key of ["accent", "surface", "radius"]) $(key).oninput = render;
$("palette").addEventListener("dropdownaction", ({ detail }) => {
  if (detail === "css") save(stylesheet(), "css");
  if (detail === "json") save(JSON.stringify(theme(), null, 2), "json");
  if (detail === "html") save(page(), "html");
});
window.onpopstate = () => load().catch(fail);
preset();
try {
  const values = JSON.parse(sessionStorage.getItem("rb-theme"));
  if (Array.isArray(values) && Object.hasOwn(presets, values[0]))
    ["preset", "accent", "surface", "radius"].forEach(
      (id, i) => ($(id).value = values[i]),
    );
} catch {}
read("/docs-index.json", true)
  .then((data) => {
    index = data;
    return load();
  })
  .catch(fail);
