document.querySelectorAll(".rbdatabuilder").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const schema = $(".schema"),
    [count, seed] = root.querySelectorAll("input"),
    save = $(".primary"),
    add = $("[data-add]");
  let rows = [];
  function field(name, kind) {
    const line = el(schema, "div"),
      input = el(line, "input"),
      type = el(line, "select"),
      del = el(line, "button", "Remove");
    input.setAttribute("aria-label", "Column name");
    input.maxLength = 48;
    input.value = name;
    type.setAttribute("aria-label", "Type");
    for (const k of ["text", "number", "boolean"]) type.add(new Option(k, k));
    type.value = kind;
    del.type = "button";
    del.onclick = () => {
      line.remove();
      draw();
    };
  }
  for (const n of [...schema.children]) {
    field(n.textContent, n.dataset.kind);
    n.remove();
  }
  function draw() {
    const fields = [...schema.children].map((line) => [
        line.children[0].value.trim(),
        line.children[1].value,
      ]),
      names = fields.map((f) => f[0]);
    add.disabled = fields.length >= 12;
    save.disabled = true;
    $("thead").replaceChildren();
    $("tbody").replaceChildren();
    rows = [];
    if (
      !names.length ||
      names.includes("") ||
      new Set(names).size !== names.length ||
      ![count, seed].every((i) => i.value && i.validity.valid)
    ) {
      $("output").textContent =
        "Use unique names, 1–500 rows and a seed from 0–99999.";
      return;
    }
    const head = el($("thead"), "tr");
    names.forEach((n) => el(head, "th", n));
    for (let i = 0; i < Number(count.value); i++) {
      const tr = el($("tbody"), "tr");
      rows.push(
        Object.fromEntries(
          fields.map(([name, type], j) => {
            const v = (Number(seed.value) * 31 + i * 137 + j * 73) % 1000,
              val =
                type === "number"
                  ? v
                  : type === "boolean"
                    ? v % 2 === 0
                    : name + " " + (v + 1);
            el(tr, "td", String(val));
            return [name, val];
          }),
        ),
      );
    }
    save.disabled = false;
    $("output").textContent =
      rows.length + " rows · " + fields.length + " columns";
    root.dispatchEvent(
      new CustomEvent("datasetready", { bubbles: true, detail: rows }),
    );
  }
  add.onclick = () => {
    field("Field" + (schema.children.length + 1), "text");
    draw();
  };
  root.oninput = draw;
  save.onclick = () => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([JSON.stringify(rows, null, 2)], { type: "application/json" }),
    );
    a.download = "dataset.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  };
  draw();
});
