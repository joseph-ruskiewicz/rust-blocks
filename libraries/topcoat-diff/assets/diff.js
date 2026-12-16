document.querySelectorAll(".tdf").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    lines = $(".tdf-lines"),
    form = $("form"),
    status = $("[role=status]"),
    filter = $("input[type=checkbox]");
  let data = [...lines.children].map((el) => ({
    kind: el.dataset.kind,
    text: el.textContent,
  }));
  let before = data
      .filter((l) => l.kind !== "added")
      .map((l) => l.text)
      .join("\n"),
    after = data
      .filter((l) => l.kind !== "removed")
      .map((l) => l.text)
      .join("\n");
  let mode = "split",
    hunks = [],
    current = -1;
  function compare(old, updated) {
    const split = (s) =>
      s ? s.replaceAll("\r\n", "\n").split("\n", 1501) : [];
    const a = split(old),
      b = split(updated),
      n = a.length,
      m = b.length,
      w = m + 1;
    if (n > 1500 || m > 1500) return null;
    const lengths = new Uint16Array((n + 1) * w);
    for (let i = n - 1; i >= 0; i--)
      for (let j = m - 1; j >= 0; j--) {
        const k = i * w + j;
        lengths[k] =
          a[i] === b[j]
            ? 1 + lengths[k + w + 1]
            : Math.max(lengths[k + w], lengths[k + 1]);
      }
    const result = [];
    let i = 0,
      j = 0;
    while (i < n || j < m) {
      const k = i * w + j;
      if (i < n && j < m && a[i] === b[j]) {
        result.push({ kind: "same", text: a[i++] });
        j++;
      } else if (i < n && (j === m || lengths[k + w] >= lengths[k + 1]))
        result.push({ kind: "removed", text: a[i++] });
      else result.push({ kind: "added", text: b[j++] });
    }
    return result;
  }
  function node(tag, text, cls) {
    const el = document.createElement(tag);
    el.className = cls || "";
    el.textContent = text;
    return el;
  }
  function color(code, text) {
    if (text.length > 4000) {
      code.textContent = text;
      return;
    }
    const re =
      /(\/\/.*)|("(?:\\.|[^"\\])*")|\b(pub|fn|struct|enum|use|let|mut|if|else|for|in|while|return|impl|match|self|const|mod|true|false)\b|\b([A-Z]\w*|[iu](?:8|16|32|64|128)|usize|bool|str)\b|\b(\d+)\b/g;
    let pos = 0;
    for (const m of text.matchAll(re)) {
      code.append(
        text.slice(pos, m.index),
        node(
          "span",
          m[0],
          m[1]
            ? "comment"
            : m[2]
              ? "string"
              : m[3]
                ? "keyword"
                : m[4]
                  ? "type"
                  : "number",
        ),
      );
      pos = m.index + m[0].length;
    }
    code.append(text.slice(pos));
  }
  function cell(line, other) {
    if (!line) return node("div", "", "tdf-blank");
    const el = node("div", "", "tdf-cell " + line.kind);
    if (mode === "unified" || line.kind !== "added")
      el.append(node("small", line.old || ""));
    if (mode === "unified" || line.kind === "added") {
      if (mode === "unified" || line.kind !== "same")
        el.append(node("small", line.new || ""));
    }
    el.append(
      node(
        "b",
        line.kind === "added" ? "+" : line.kind === "removed" ? "−" : " ",
      ),
    );
    const code = node("code", "");
    if (other && line.kind !== "same") {
      const a = Array.from(line.text),
        b = Array.from(other.text);
      let l = 0,
        r = 0;
      while (l < Math.min(a.length, b.length) && a[l] === b[l]) l++;
      while (
        r < Math.min(a.length, b.length) - l &&
        a[a.length - 1 - r] === b[b.length - 1 - r]
      )
        r++;
      color(code, a.slice(0, l).join(""));
      code.append(node("mark", a.slice(l, a.length - r).join("")));
      color(code, a.slice(a.length - r).join(""));
    } else color(code, line.text);
    el.append(code);
    return el;
  }
  function render() {
    lines.replaceChildren();
    hunks = [];
    current = -1;
    root.dataset.mode = mode;
    const split = mode === "split";
    $(".tdf-columns").hidden = !split;
    let old = 0,
      next = 0;
    for (const l of data) {
      l.old = l.kind !== "added" ? ++old : null;
      l.new = l.kind !== "removed" ? ++next : null;
    }
    const adds = data.filter((l) => l.kind === "added").length,
      removes = data.filter((l) => l.kind === "removed").length;
    $(".tdf-add").textContent = "+" + adds;
    $(".tdf-remove").textContent = "−" + removes;
    function row(a, b) {
      const r = node("div", "", "tdf-row");
      if (split) r.append(cell(a, b), cell(b, a));
      else r.append(cell(a, b));
      lines.append(r);
      return r;
    }
    for (let i = 0; i < data.length; ) {
      if (data[i].kind === "same") {
        if (!filter.checked) {
          const r = row(data[i], data[i]);
          if (split) r.lastChild.firstChild.textContent = data[i].new;
        }
        i++;
        continue;
      }
      const left = [],
        right = [];
      while (i < data.length && data[i].kind !== "same") {
        const l = data[i++];
        (l.kind === "added" ? right : left).push(l);
      }
      let first;
      if (split) {
        for (let j = 0; j < Math.max(left.length, right.length); j++) {
          const r = row(left[j], right[j]);
          first ??= r;
        }
      } else
        for (const l of [...left, ...right]) {
          const r = row(l);
          first ??= r;
        }
      hunks.push(first);
    }
    if (!lines.children.length)
      lines.append(
        node("p", data.length ? "No differences." : "Both sides are empty."),
      );
    status.textContent = hunks.length
      ? hunks.length + (hunks.length === 1 ? " change group" : " change groups")
      : "No differences.";
    $("[data-next]").disabled = $("[data-previous]").disabled = !hunks.length;
    lines.scrollTop = 0;
  }
  function go(dir) {
    hunks[current]?.classList.remove("focused");
    current =
      current < 0
        ? dir === 1
          ? 0
          : hunks.length - 1
        : (current + dir + hunks.length) % hunks.length;
    const el = hunks[current];
    el.classList.add("focused");
    lines.scrollTop = el.offsetTop - 48;
    status.textContent = "Change " + (current + 1) + " of " + hunks.length;
  }
  $("[data-next]").onclick = () => go(1);
  $("[data-previous]").onclick = () => go(-1);
  filter.onchange = render;
  root.querySelectorAll("[data-view]").forEach(
    (b) =>
      (b.onclick = () => {
        mode = b.dataset.view;
        root
          .querySelectorAll("[data-view]")
          .forEach((el) => el.setAttribute("aria-pressed", String(el === b)));
        render();
      }),
  );
  if (form) {
    const [left, right] = form.querySelectorAll("textarea");
    function close() {
      form.hidden = true;
      $(".tdf-box").hidden = false;
      render();
    }
    $("[data-edit]").onclick = () => {
      if (!form.hidden) {
        left.focus();
        return;
      }
      left.value = before;
      right.value = after;
      form.hidden = false;
      $(".tdf-box").hidden = true;
      left.focus();
      status.textContent = "Up to 1,500 lines per side.";
    };
    $("[data-cancel]").onclick = close;
    form.onsubmit = (e) => {
      e.preventDefault();
      const result = compare(left.value, right.value);
      if (!result) {
        status.textContent = "Shorten each side to 1,500 lines or fewer.";
        return;
      }
      before = left.value;
      after = right.value;
      data = result;
      close();
      root.dispatchEvent(
        new CustomEvent("diffchange", {
          bubbles: true,
          detail: { before, after },
        }),
      );
    };
  }
  render();
});
