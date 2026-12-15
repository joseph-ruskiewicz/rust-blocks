for (const root of document.querySelectorAll(".tn")) {
  const list = root.querySelector(".tn-items"),
    toasts = root.querySelector(".tn-toasts"),
    tabs = root.querySelectorAll(".tn-tabs button"),
    all = root.querySelector(".tn-head button");
  let unreadOnly = false;
  function refresh() {
    let count = 0;
    for (const row of list.children) {
      const read = row.dataset.read === "true";
      row.hidden = read && unreadOnly;
      if (!read) count++;
      row.firstElementChild.setAttribute("aria-pressed", String(read));
      row.firstElementChild.title = read ? "Mark unread" : "Mark read";
      row.lastElementChild.setAttribute(
        "aria-label",
        "Dismiss " + row.querySelector("strong").textContent,
      );
    }
    root.querySelector("h2 span").textContent = count;
    all.disabled = !count;
    root.querySelector("p").hidden = Boolean(
      unreadOnly ? count : list.children.length,
    );
    tabs.forEach((t, i) =>
      t.setAttribute("aria-pressed", String(Boolean(i) === unreadOnly)),
    );
  }
  const find = (box, id) =>
    Array.from(box.children).find((r) => r.dataset.id === id);
  const changed = (id, action) =>
    root.dispatchEvent(
      new CustomEvent("noticechange", {
        bubbles: true,
        detail: { id, action },
      }),
    );
  tabs.forEach(
    (t, i) =>
      (t.onclick = () => {
        unreadOnly = Boolean(i);
        refresh();
      }),
  );
  all.onclick = () => {
    for (const row of list.children) row.dataset.read = "true";
    refresh();
    changed(null, "read-all");
  };
  list.onclick = (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    const row = btn.parentNode,
      id = row.dataset.id;
    let action = "dismiss";
    if (btn === row.lastElementChild) {
      row.remove();
      find(toasts, id)?.remove();
    } else {
      const read = row.dataset.read !== "true";
      row.dataset.read = String(read);
      action = read ? "read" : "unread";
    }
    refresh();
    changed(id, action);
  };
  function toast(row, pending) {
    const id = row.dataset.id;
    const t = find(toasts, id) || document.createElement("div");
    t.dataset.id = id;
    t.dataset.kind = row.dataset.kind;
    const body = document.createElement("div");
    for (const node of row.firstElementChild.children)
      body.append(node.cloneNode(true));
    const close = document.createElement("button");
    close.type = "button";
    close.textContent = "×";
    close.setAttribute("aria-label", "Close toast");
    close.onclick = () => t.remove();
    t.replaceChildren(body, close);
    if (!t.isConnected) toasts.prepend(t);
    while (toasts.children.length > 3) toasts.lastChild.remove();
    clearTimeout(t.timer);
    const expire = () => {
      clearTimeout(t.timer);
      if (!pending) t.timer = setTimeout(() => t.remove(), 5000);
    };
    t.onmouseenter = t.onfocusin = () => clearTimeout(t.timer);
    t.onmouseleave = t.onfocusout = () => {
      if (!t.matches(":hover,:focus-within")) expire();
    };
    if (!t.matches(":hover,:focus-within")) expire();
  }
  root.addEventListener("notify", (event) => {
    const {
      id,
      title,
      message = "",
      kind = "info",
      progress,
    } = event.detail || {};
    if (
      typeof id !== "string" ||
      !id.trim() ||
      typeof title !== "string" ||
      !title.trim()
    )
      return;
    const row = find(list, id) || document.createElement("div");
    row.dataset.id = id;
    row.dataset.kind = ["info", "success", "warning", "error"].includes(kind)
      ? kind
      : "info";
    row.dataset.read = "false";
    const btn = document.createElement("button"),
      close = document.createElement("button");
    btn.type = close.type = "button";
    close.textContent = "×";
    const heading = document.createElement("strong"),
      msg = document.createElement("span");
    heading.textContent = title;
    msg.textContent = message;
    btn.append(heading, msg);
    const pending = Number.isFinite(progress) && progress < 100;
    if (pending) {
      const bar = document.createElement("progress");
      bar.max = 100;
      bar.value = Math.max(0, progress);
      bar.setAttribute("aria-label", title);
      btn.append(bar);
    }
    row.replaceChildren(btn, close);
    list.prepend(row);
    if (list.children.length > 50) list.lastElementChild.remove();
    refresh();
    toast(row, pending);
  });
  refresh();
}
