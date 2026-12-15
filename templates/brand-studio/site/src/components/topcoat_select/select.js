document.querySelectorAll(".rbselect").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const input = $("input"),
    list = $(".options"),
    tags = $(".tags"),
    many = $(".tools").dataset.many === "true",
    chosen = new Set(),
    prefix = "sel-" + crypto.randomUUID();
  let items = [...list.children].map((n) => ({
      group: n.dataset.group,
      label: n.textContent,
    })),
    index = 0;
  list.id = prefix;
  input.setAttribute("aria-controls", prefix);
  list.setAttribute("aria-multiselectable", String(many));
  const emit = (type, detail) =>
    root.dispatchEvent(new CustomEvent(type, { detail, bubbles: true }));
  function toggle(label) {
    if (chosen.has(label)) chosen.delete(label);
    else {
      if (!many) chosen.clear();
      chosen.add(label);
    }
    input.value = "";
    index = 0;
    render();
    emit("selectionchange", [...chosen]);
    if (!many) open(false);
  }
  function open(v) {
    list.hidden = !v;
    input.setAttribute("aria-expanded", String(v));
  }
  function render() {
    tags.replaceChildren();
    list.replaceChildren();
    input.removeAttribute("aria-activedescendant");
    for (const l of chosen) {
      const b = el(tags, "button", l + " ×");
      b.type = "button";
      b.onclick = () => toggle(l);
    }
    let group = null,
      i = 0;
    for (const { label, group: g } of items) {
      if (!label.toLowerCase().includes(input.value.toLowerCase())) continue;
      if (group !== g) {
        group = g;
        el(list, "b", g);
      }
      const b = el(list, "button", label);
      b.type = "button";
      b.tabIndex = -1;
      b.setAttribute("role", "option");
      b.id = prefix + "-" + i;
      b.setAttribute("aria-selected", String(chosen.has(label)));
      if (i++ === index) {
        b.className = "current";
        input.setAttribute("aria-activedescendant", b.id);
      }
      b.onclick = () => toggle(label);
    }
    if (!i) el(list, "p", "No matches");
    $("output").textContent = chosen.size + " selected";
  }
  input.onfocus = () => open(true);
  input.oninput = () => {
    index = 0;
    open(true);
    render();
    emit("selectsearch", input.value);
  };
  input.onkeydown = (e) => {
    const n = list.querySelectorAll("button").length;
    if (e.key === "Escape") open(false);
    if (e.key === "Enter") {
      e.preventDefault();
      if (list.hidden) open(true);
      else $(".current")?.click();
    }
    if (n && ["ArrowUp", "ArrowDown"].includes(e.key)) {
      e.preventDefault();
      open(true);
      index = (index + n + (e.key === "ArrowDown" ? 1 : -1)) % n;
      render();
      $(".current").scrollIntoView({ block: "nearest" });
    }
  };
  $("[data-clear]").onclick = () => {
    chosen.clear();
    input.value = "";
    index = 0;
    render();
    open(true);
    emit("selectionchange", []);
  };
  root.addEventListener("selectoptions", (e) => {
    if (Array.isArray(e.detail)) {
      items = e.detail.filter((o) => typeof o?.label === "string");
      index = 0;
      render();
    }
  });
  render();
});
