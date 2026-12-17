document.querySelectorAll(".tb-comments").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const list = $(".posts"),
    box = $("textarea"),
    title = $("strong"),
    status = $("[role=status]"),
    cancel = $("[data-cancel]"),
    post = $("[data-post]"),
    resolve = $("[data-resolve]");
  let anchor = title.textContent,
    reply = "",
    closed = false;
  const records = new Map(),
    drafts = new Map(),
    who = () => root.dataset.author || "You";
  let seq = 0;
  for (const item of list.children) {
    const id = item.dataset.id;
    records.set(id, {
      id,
      anchor,
      kind: "post",
      author: item.querySelector("b").textContent,
      text: item.querySelector("p").textContent,
      parent: item.dataset.parent,
      time: seq++,
    });
  }
  if ($(".tools").dataset.closed === "true")
    records.set("closed", {
      id: "closed",
      anchor,
      kind: "resolve",
      value: true,
      time: seq++,
    });
  function send(props) {
    const op = {
      id: crypto.randomUUID(),
      anchor,
      author: who(),
      time: Date.now(),
      ...props,
    };
    apply(op);
    root.dispatchEvent(
      new CustomEvent("commentchange", { bubbles: true, detail: op }),
    );
  }
  function apply(op) {
    if (
      !op ||
      typeof op.id !== "string" ||
      !op.id ||
      records.has(op.id) ||
      typeof op.anchor !== "string" ||
      !op.anchor.trim() ||
      !Number.isSafeInteger(op.time) ||
      typeof op.author !== "string" ||
      !op.author.trim() ||
      op.author.length > 80 ||
      !["post", "resolve", "react"].includes(op.kind)
    )
      return;
    if (
      op.kind === "post" &&
      (typeof op.text !== "string" || !op.text.trim() || op.text.length > 2000)
    )
      return;
    records.set(op.id, { ...op });
    if (op.anchor === anchor) draw();
  }
  function compose() {
    post.disabled = closed || !box.value.trim();
    box.disabled = closed;
    cancel.hidden = !reply || closed;
    cancel.textContent = reply
      ? "Replying to " + records.get(reply).author + " · Cancel"
      : "";
    post.textContent = reply ? "Post reply" : "Post comment";
  }
  function draw() {
    const ops = [...records.values()]
        .filter((o) => o.anchor === anchor)
        .sort((a, b) => a.time - b.time || a.id.localeCompare(b.id)),
      rows = new Map(),
      likes = new Map();
    closed = false;
    list.replaceChildren();
    title.textContent = anchor;
    for (const o of ops) {
      if (o.kind === "resolve") closed = o.value === true;
      if (o.kind === "react") {
        if (!likes.has(o.target)) likes.set(o.target, new Set());
        const set = likes.get(o.target);
        o.value ? set.add(o.author) : set.delete(o.author);
      }
      if (o.kind === "post") {
        const row = document.createElement("article");
        rows.set(o.id, row);
        el(row, "b", o.author);
        const body = el(row, "p");
        for (const part of o.text.split(/(@[\w-]+)/g))
          if (part.startsWith("@") && part.length > 1) el(body, "mark", part);
          else body.append(part);
      }
    }
    for (const [id, row] of rows) {
      const parent = rows.get(records.get(id).parent);
      if (parent && parent !== row && !row.contains(parent)) parent.append(row);
      else list.append(row);
      const set = likes.get(id) || new Set(),
        liked = set.has(who());
      const button = (text, fn) => {
        const b = el(row, "button", text);
        b.type = "button";
        b.onclick = fn;
        return b;
      };
      const like = button("Like · " + set.size, () =>
        send({ kind: "react", target: id, value: !liked }),
      );
      like.setAttribute("aria-pressed", String(liked));
      like.title = [...set].join(", ");
      if (!closed)
        button("Reply", () => {
          reply = id;
          compose();
          box.focus();
        });
    }
    if (!rows.size) el(list, "p", "No comments yet.");
    resolve.textContent = closed ? "Reopen" : "Resolve";
    status.textContent = closed
      ? "Resolved"
      : rows.size === 1
        ? "1 comment"
        : rows.size + " comments";
    compose();
  }
  box.oninput = compose;
  cancel.onclick = () => {
    reply = "";
    compose();
  };
  resolve.onclick = () => send({ kind: "resolve", value: !closed });
  post.onclick = () => {
    if (post.disabled) return;
    const text = box.value.trim(),
      parent = reply;
    box.value = "";
    reply = "";
    send({ kind: "post", parent, text });
    list.scrollTop = list.scrollHeight;
  };
  box.onkeydown = (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key === "Enter") post.click();
  };
  root.addEventListener("commentapply", (e) => apply(e.detail));
  root.addEventListener("commentselect", (e) => {
    if (typeof e.detail !== "string" || !e.detail.trim()) return;
    drafts.set(anchor, box.value);
    anchor = e.detail;
    box.value = drafts.get(anchor) || "";
    reply = "";
    draw();
  });
  draw();
});
