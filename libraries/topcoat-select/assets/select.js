function mountSearchSelect(root, compact = false) {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    };

  const input = $("input"),
    list = $(".options"),
    tags = $(".tags"),
    many = !compact && $(".tools").dataset.many === "true",
    chosen = new Set(compact ? [input.value] : []),
    prefix = "sel-" + crypto.randomUUID();
  let items = [...list.children].map((n) => ({
      group: n.dataset.group,
      aliases: n.dataset.aliases?.split(" "),
      label: n.textContent,
    })),
    index = 0;
  list.id = prefix;
  input.setAttribute("aria-controls", prefix);
  list.setAttribute("aria-multiselectable", String(many));
  const emit = (type, detail) =>
    root.dispatchEvent(new CustomEvent(type, { detail, bubbles: true }));
  function toggle(label) {
    if (!compact && chosen.has(label)) chosen.delete(label);
    else {
      if (!many) chosen.clear();
      chosen.add(label);
    }
    input.value = "";
    index = 0;
    if (!compact) render();
    emit("selectionchange", [...chosen]);
    if (!many) open(false);
  }
  function open(v, query = "") {
    if (compact) {
      if (v === list.matches(":popover-open")) return;
      if (v) {
        input.value = query;
        index = 0;
        render();
        list.showPopover();
      } else {
        list.hidePopover();
        input.value = [...chosen][0];
        if (input === document.activeElement) input.select();
        input.removeAttribute("aria-activedescendant");
      }
    } else list.hidden = !v;
    input.setAttribute("aria-expanded", String(v));
  }
  function render() {
    tags?.replaceChildren();
    list.replaceChildren();
    input.removeAttribute("aria-activedescendant");
    for (const l of compact ? [] : chosen) {
      const b = el(tags, "button", l + " ×");
      b.type = "button";
      b.onclick = () => toggle(l);
    }
    let group = null,
      i = 0;
    const query = input.value.trim().toLowerCase();
    const matches = items.filter(({ label, aliases }) =>
      label.toLowerCase().includes(query) || aliases?.includes(query)
    );
    if (compact && query) {
      const rank = ({ label, aliases }) => {
        const name = label.toLowerCase();
        if (name === query || aliases?.includes(query)) return 0;
        return name.startsWith(query) ? 1 : 2;
      };
      matches.sort((a, b) => rank(a) - rank(b));
    }
    for (const { label, group: g } of matches) {
      if (group !== g) {
        group = g;
        if (g) el(list, "b", g);
      }
      const b = el(list, compact ? "div" : "button", label);
      if (!compact) b.type = "button";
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
    if (!compact) $("output").textContent = chosen.size + " selected";
  }
  input.onfocus = () => open(true);
  if (compact) {
    input.onclick = () => open(true);
    input.onblur = () => open(false);
    list.onmousedown = (e) => e.preventDefault();
  }
  input.oninput = () => {
    index = 0;
    open(true, input.value);
    render();
    emit("selectsearch", input.value);
  };
  input.onkeydown = (e) => {
    if (e.isComposing) return;
    if (e.key === "Escape") {
      e.preventDefault();
      open(false);
    }
    if (e.key === "Enter") {
      e.preventDefault();
      if (input.getAttribute("aria-expanded") === "false") open(true);
      else $(".current")?.click();
    }
    if (["ArrowUp", "ArrowDown"].includes(e.key)) {
      e.preventDefault();
      open(true);
      const n = list.querySelectorAll('[role="option"]').length;
      if (!n) return;
      index = (index + n + (e.key === "ArrowDown" ? 1 : -1)) % n;
      render();
      $(".current").scrollIntoView({ block: "nearest" });
    }
  };
  if (compact) return;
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
}

// The deferred block script mounts the server-rendered controls.
// The code viewer imports this file as a module and mounts controls on demand.
if (document.currentScript)
  document.querySelectorAll(".rbselect").forEach(root => mountSearchSelect(root));
