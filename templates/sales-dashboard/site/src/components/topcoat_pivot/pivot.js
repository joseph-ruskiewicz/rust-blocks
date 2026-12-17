document.querySelectorAll(".tb-pivot").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  let rows = Array.from(root.querySelectorAll("i"), (i) => [
      i.dataset.x,
      i.dataset.y,
      Number(i.dataset.v),
    ]),
    axis = 0,
    drag;
  const fields = [...root.querySelectorAll("span")],
    labels = fields.map((f) => f.textContent),
    detail = $(".detail");
  function render() {
    fields.forEach((f, i) => (f.textContent = labels[i ^ axis]));
    const panel = $(".scroll");
    panel.replaceChildren();
    const table = el(panel, "table"),
      head = el(table, "tr");
    const keys = (i) => [...new Set(rows.map((r) => r[i]))].sort().concat(null),
      cols = keys(1 - axis);
    el(head, "th", labels[axis]);
    cols.forEach((c) => el(head, "th", c ?? "Total"));
    for (const x of keys(axis)) {
      const tr = el(table, "tr");
      el(tr, "th", x ?? "Total");
      for (const y of cols) {
        const group = rows.filter(
            (r) =>
              (x === null || r[axis] === x) &&
              (y === null || r[1 - axis] === y),
          ),
          td = el(tr, "td");
        if (!group.length) {
          td.textContent = "—";
          continue;
        }
        const sum = group.reduce((t, r) => t + r[2], 0),
          v = [sum, group.length, sum / group.length][
            $("select").selectedIndex
          ],
          b = el(td, "button", fmt(v));
        b.type = "button";
        b.onclick = () => {
          detail.replaceChildren();
          el(
            detail,
            "strong",
            group.length + " records · " + (x ?? "All") + " / " + (y ?? "All"),
          );
          group.forEach((r) =>
            el(detail, "div", r[0] + " / " + r[1] + " · " + fmt(r[2])),
          );
        };
      }
    }
    detail.textContent = "Select a value to see the source records.";
  }
  function swap() {
    axis = 1 - axis;
    render();
  }
  $(".tools button").onclick = swap;
  $("select").onchange = render;
  fields.forEach((f) => {
    f.ondragstart = (e) => {
      drag = f;
      e.dataTransfer.setData("text/plain", f.textContent);
    };
    f.ondragend = () => (drag = null);
    f.ondragover = (e) => e.preventDefault();
    f.ondrop = (e) => {
      e.preventDefault();
      if (drag && drag !== f) swap();
    };
  });
  root.addEventListener("pivotdata", (e) => {
    rows = e.detail;
    render();
  });
  render();
});
