for (const root of document.querySelectorAll(".tfb")) {
  const editor = root.querySelector(".tfb-editor"),
    cols = [...root.querySelectorAll("th")].map((th) => th.textContent);
  const rows = [...root.querySelectorAll("tbody tr")].map((el) => ({
    el,
    values: [...el.cells].map((cell) => cell.textContent),
  }));
  let query;
  function numeric(s) {
    const v = s.trim();
    return /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i.test(v) &&
      Number.isFinite(+v)
      ? +v
      : NaN;
  }
  function matches(q, row) {
    if (q.type === "all") return q.items.every((child) => matches(child, row));
    if (q.type === "any") return q.items.some((child) => matches(child, row));
    const a = row[q.column],
      b = q.value;
    if (a === undefined) return false;
    if (q.op === "above") return numeric(a) > numeric(b);
    if (q.op === "below") return numeric(a) < numeric(b);
    return q.op === "equals"
      ? a.toLowerCase() === b.toLowerCase()
      : a.toLowerCase().includes(b.toLowerCase());
  }
  function apply() {
    let count = 0;
    for (const { el, values } of rows) {
      el.hidden = !matches(query, values);
      if (!el.hidden) count++;
    }
    root.querySelector("output").textContent =
      count + " of " + rows.length + " results";
    root.dispatchEvent(
      new CustomEvent("filterschange", {
        bubbles: true,
        detail: { query: structuredClone(query), count },
      }),
    );
  }
  function button(text, action) {
    const el = document.createElement("button");
    el.type = "button";
    el.textContent = text;
    el.onclick = action;
    return el;
  }
  function select(label, options, value, change) {
    const el = root.querySelector("template[data-field]").content.firstElementChild.cloneNode(true);
    el.setAttribute("aria-label", label);
    for (const [id, name] of options) el.add(new Option(name, id));
    el.value = String(value);
    el.onchange = () => {
      change(el.value);
      apply();
    };
    return el;
  }
  function render(q, parent, level) {
    const box = document.createElement("div");
    const remove = button("×", () => {
      parent.items.splice(parent.items.indexOf(q), 1);
      box.remove();
      apply();
    });
    remove.setAttribute(
      "aria-label",
      q.type === "rule" ? "Remove rule" : "Remove group",
    );
    if (q.type === "rule") {
      box.className = "tfb-rule";
      const input = document.createElement("input");
      input.value = q.value;
      input.setAttribute("aria-label", "Value");
      input.oninput = () => {
        q.value = input.value;
        apply();
      };
      box.append(
        select(
          "Column",
          cols.map((v, i) => [i, v]),
          q.column,
          (v) => (q.column = +v),
        ),
        select(
          "Operator",
          [
            ["contains", "contains"],
            ["equals", "equals"],
            ["above", "greater than"],
            ["below", "less than"],
          ],
          q.op,
          (v) => (q.op = v),
        ),
        input,
        remove,
      );
    } else {
      box.className = "tfb-group";
      const head = document.createElement("div");
      head.className = "tfb-head";
      const rule = () => ({
        type: "rule",
        column: 0,
        op: "contains",
        value: "",
      });
      function add(item) {
        q.items.push(item);
        const node = render(item, q, level + 1);
        box.append(node);
        node.querySelector("input")?.focus();
        apply();
      }
      head.append(
        select(
          "Match",
          [
            ["all", "AND · all"],
            ["any", "OR · any"],
          ],
          q.type,
          (v) => (q.type = v),
        ),
        button("+ Rule", () => add(rule())),
      );
      if (level < 5)
        head.append(
          button("+ Group", () => add({ type: "any", items: [rule()] })),
        );
      if (parent) head.append(remove);
      box.append(head, ...q.items.map((item) => render(item, q, level + 1)));
    }
    return box;
  }
  function reset() {
    query = JSON.parse(root.dataset.query);
    if (query.type === "rule") query = { type: "all", items: [query] };
    editor.replaceChildren(render(query, null, 0));
    apply();
  }
  root.querySelector(".tfb-top button").onclick = reset;
  reset();
}
