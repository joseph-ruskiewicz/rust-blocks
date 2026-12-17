document.querySelectorAll(".tb-query").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const [col, op, order] = root.querySelectorAll("select"),
    input = $("input"),
    head = $("thead tr"),
    body = $("tbody");
  let columns = [...head.children].map((n) => n.textContent),
    rows = [...body.children].map((r) =>
      Object.fromEntries(
        [...r.children].map((v, i) => [columns[i], v.textContent]),
      ),
    );
  function run() {
    const key = col.value,
      q = input.value.trim().toLowerCase(),
      result = rows.filter((r) => {
        if (!q) return true;
        const s = String(r[key] ?? "").toLowerCase();
        if (op.selectedIndex === 0) return s.includes(q);
        if (op.selectedIndex === 1) return s === q;
        if (!s.trim() || !Number.isFinite(+s) || !Number.isFinite(+q))
          return false;
        return op.selectedIndex === 2 ? +s > +q : +s < +q;
      });
    if (order.selectedIndex)
      result.sort((a, b) => {
        const x = String(a[key] ?? ""),
          y = String(b[key] ?? "");
        return (
          (order.selectedIndex === 1 ? 1 : -1) *
          (Number.isFinite(+x) && Number.isFinite(+y)
            ? +x - +y
            : x.localeCompare(y))
        );
      });
    body.replaceChildren();
    for (const r of result) {
      const tr = el(body, "tr");
      for (const c of columns) el(tr, "td", String(r[c] ?? ""));
    }
    $("output").textContent = result.length + " of " + rows.length + " rows";
    root.dispatchEvent(
      new CustomEvent("queryresult", { bubbles: true, detail: result }),
    );
  }
  function reset() {
    col.replaceChildren();
    head.replaceChildren();
    columns.forEach((c) => {
      col.add(new Option(c, c));
      el(head, "th", c);
    });
    input.value = "";
    op.selectedIndex = order.selectedIndex = 0;
    run();
  }
  root.addEventListener("querydata", (e) => {
    if (
      !Array.isArray(e.detail) ||
      !e.detail.length ||
      !e.detail.every((v) => v && typeof v === "object" && !Array.isArray(v))
    )
      return;
    rows = e.detail;
    columns = Object.keys(rows[0]);
    reset();
  });
  root.oninput = run;
  $("button").onclick = reset;
  reset();
});
