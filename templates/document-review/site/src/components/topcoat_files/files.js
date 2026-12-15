(() => {
  "use strict";
  for (const root of document.querySelectorAll(".tfm")) {
    const $ = (s) => root.querySelector(s),
      list = $(".tfm-list"),
      crumbs = $(".tfm-path"),
      dest = $("select"),
      move = $(".tfm-bottom button"),
      status = $("output");
    const initial = [...list.children].map((el, id) => ({
      id,
      path: el.dataset.path,
      folder: el.dataset.folder === "true",
      text: el.querySelector("pre").textContent,
    }));
    const leaf = (p) => p.split("/").pop(),
      parent = (p) => p.slice(0, Math.max(0, p.lastIndexOf("/")));
    let items = [],
      current = "",
      selected = null,
      drag = null;
    function emit(type, detail) {
      root.dispatchEvent(new CustomEvent(type, { bubbles: true, detail }));
    }
    function button(title, handler) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = title;
      b.onclick = handler;
      return b;
    }
    function navigate(path) {
      current = path;
      selected = null;
      render();
    }
    function relocate(entry, folder) {
      if (!entry) return;
      const from = entry.path,
        to = (folder ? folder + "/" : "") + leaf(from);
      if (to === from) return;
      if (folder === from || folder.startsWith(from + "/")) {
        status.textContent = "Choose a different folder.";
        return;
      }
      if (items.some((i) => i.path === to)) {
        status.textContent = "That name already exists.";
        return;
      }
      for (const i of items)
        if (i.path === from || i.path.startsWith(from + "/"))
          i.path = to + i.path.slice(from.length);
      navigate(folder);
      status.textContent = "Moved " + leaf(to);
      emit("filemove", { from, to, id: entry.id });
    }
    function target(el, path) {
      el.ondragover = (e) => {
        if (drag) {
          e.preventDefault();
          el.classList.add("over");
        }
      };
      el.ondragleave = () => el.classList.remove("over");
      el.ondrop = (e) => {
        e.preventDefault();
        el.classList.remove("over");
        relocate(drag, path);
        drag = null;
      };
    }
    function render() {
      crumbs.replaceChildren();
      list.replaceChildren();
      dest.replaceChildren();
      const parts = current ? current.split("/") : [];
      for (let i = 0; i <= parts.length; i++) {
        const path = parts.slice(0, i).join("/"),
          b = button(i ? parts[i - 1] : "Root", () => navigate(path));
        if (i) crumbs.append(" / ");
        target(b, path);
        crumbs.append(b);
      }
      const visible = items
        .filter((i) => parent(i.path) === current)
        .sort(
          (a, b) =>
            Number(b.folder) - Number(a.folder) || a.path.localeCompare(b.path),
        );
      for (const item of visible) {
        const row = document.createElement("div");
        row.draggable = true;
        row.dataset.path = item.path;
        row.dataset.folder = item.folder;
        row.ondragstart = (e) => {
          drag = item;
          e.dataTransfer.setData("text/plain", item.path);
          e.dataTransfer.effectAllowed = "move";
        };
        row.ondragend = () => {
          drag = null;
          root
            .querySelectorAll(".over")
            .forEach((el) => el.classList.remove("over"));
        };
        if (item.folder) target(row, item.path);
        const select = button(leaf(item.path), () => {
          selected = item;
          update();
          if (!item.folder)
            emit("fileopen", { id: item.id, path: item.path, text: item.text });
        });
        row.append(select);
        if (item.folder) row.append(button("Open", () => navigate(item.path)));
        list.append(row);
      }
      if (!visible.length) list.textContent = "Empty folder";
      update();
    }
    function update() {
      for (const row of list.children)
        row.firstChild.setAttribute(
          "aria-pressed",
          String(row.dataset.path === selected?.path),
        );
      $(".tfm-preview strong").textContent = selected?.path || "Preview";
      $(".tfm-preview pre").textContent = selected
        ? selected.folder
          ? items.filter((i) => parent(i.path) === selected.path).length +
            " items"
          : selected.text
        : "Choose a file to preview it.";
      status.textContent = selected
        ? leaf(selected.path)
        : list.children.length + " items";
      dest.replaceChildren();
      for (const path of [
        "",
        ...items.filter((i) => i.folder).map((i) => i.path),
      ]) {
        if (
          path === current ||
          path === selected?.path ||
          (selected && path.startsWith(selected.path + "/"))
        )
          continue;
        dest.add(new Option(path || "Root", path));
      }
      move.disabled = dest.disabled = !selected || !dest.length;
    }
    move.onclick = () => relocate(selected, dest.value);
    function reset() {
      items = structuredClone(initial);
      navigate("");
    }
    $(".tfm-top button").onclick = () => {
      reset();
      emit("filereset", {});
    };
    root.addEventListener("fileupdate", (e) => {
      const item = items.find((i) => i.id === e.detail.id);
      if (item && !item.folder && typeof e.detail.text === "string") {
        item.text = e.detail.text;
        update();
      }
    });
    reset();
  }
})();
