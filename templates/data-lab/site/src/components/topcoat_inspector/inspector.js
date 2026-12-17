document.querySelectorAll(".tb-inspector").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const src = $("textarea"),
    tree = $(".nodes"),
    search = $("input"),
    status = $("output"),
    copy = $("[data-copy]");
  let path = "";
  function draw() {
    const q = search.value.toLowerCase();
    tree.replaceChildren();
    copy.disabled = true;
    let value,
      count = 0,
      limited = false;
    if (src.value.length > 200000) {
      status.textContent = "Document too large";
      return;
    }
    try {
      value = JSON.parse(src.value);
    } catch {
      status.textContent = "Invalid JSON";
      return;
    }
    function walk(parent, key, v, p, depth) {
      if (depth > 50 || ++count > 2000) {
        limited = true;
        return false;
      }
      const obj = v !== null && typeof v === "object",
        text =
          key +
          " · " +
          (obj
            ? (Array.isArray(v) ? "Array" : "Object") +
              " (" +
              Object.keys(v).length +
              ")"
            : JSON.stringify(v)),
        node = el(parent, obj ? "details" : "div");
      if (obj) node.open = depth < 2 || !!q;
      const b = el(obj ? el(node, "summary") : node, "button", text);
      b.type = "button";
      b.onclick = (e) => {
        e.preventDefault();
        path = p;
        copy.disabled = false;
        status.textContent = "Pointer " + p;
        root.dispatchEvent(
          new CustomEvent("inspectselect", {
            bubbles: true,
            detail: { path, value: v },
          }),
        );
      };
      let hit = text.toLowerCase().includes(q);
      if (obj)
        for (const k of Object.keys(v)) {
          const next = p + "/" + k.replaceAll("~", "~0").replaceAll("/", "~1");
          if (walk(node, k, v[k], next, depth + 1)) hit = true;
          if (count > 2000) break;
        }
      node.hidden = !hit;
      return hit;
    }
    const hit = walk(tree, "Root", value, "", 0);
    status.textContent = limited
      ? "Preview limit reached"
      : hit
        ? "Select a value to copy its pointer"
        : "No matches";
  }
  copy.onclick = async () => {
    try {
      await navigator.clipboard.writeText(path);
      status.textContent = "Copied " + path;
    } catch {
      status.textContent = "Pointer " + path;
    }
  };
  root.oninput = draw;
  root.addEventListener("inspectdata", (e) => {
    try {
      src.value = JSON.stringify(e.detail, null, 2);
      search.value = "";
      draw();
    } catch {
      status.textContent = "Use a JSON-compatible value";
    }
  });
  draw();
});
