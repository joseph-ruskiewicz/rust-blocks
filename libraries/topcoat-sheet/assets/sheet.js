document.querySelectorAll(".tsh").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    table = $("table"),
    formula = $(".tsh-formula input"),
    status = $("[role=status]"),
    file = $("[type=file]");
  const original = [...table.tBodies[0].rows].map((row) =>
    [...row.querySelectorAll("td")].map((td) => td.textContent),
  );
  let rows = structuredClone(original),
    cells,
    values,
    anchor = [0, 0],
    cursor = [0, 0],
    drag = false,
    history = [];
  const letter = (i) => String.fromCharCode(65 + i),
    address = ([r, c]) => letter(c) + (r + 1),
    cell = () => cells[cursor[0]][cursor[1]];
  function fail(msg = "#ERROR!") {
    throw Error(msg);
  }
  function calculate() {
    const memo = new Map(),
      stack = new Set();
    function read(r, c) {
      const key = r * 26 + c;
      if (rows[r]?.[c] === undefined) fail("#REF!");
      if (stack.has(key)) fail("#CYCLE!");
      if (stack.size > 150) fail("#DEPTH!");
      if (memo.has(key)) return memo.get(key);
      const raw = rows[r][c],
        v = raw.trim();
      if (!v.startsWith("="))
        return v !== "" && Number.isFinite(Number(v)) ? Number(v) : raw;
      stack.add(key);
      try {
        if (v.length > 2048) fail();
        const source = v.slice(1).toUpperCase(),
          tokens = source.match(/[A-Z]+\d*|\d+(?:\.\d*)?|\.\d+|[^\s]/g) || [];
        let i = 0;
        function eat(t) {
          if (tokens[i] === t) {
            i++;
            return true;
          }
          return false;
        }
        function ref(t) {
          if (!/^[A-Z][1-9]\d*$/.test(t)) fail("#REF!");
          return [Number(t.slice(1)) - 1, t.charCodeAt(0) - 65];
        }
        function atom() {
          if (eat("-")) return -atom();
          if (eat("+")) return atom();
          if (eat("(")) {
            const x = sum();
            if (!eat(")")) fail();
            return x;
          }
          const t = tokens[i++];
          if (["SUM", "AVERAGE", "MIN", "MAX", "COUNT"].includes(t)) {
            if (!eat("(")) fail();
            const [a, b] = ref(tokens[i++]);
            if (!eat(":")) fail();
            const [y, z] = ref(tokens[i++]);
            if (!eat(")")) fail();
            if (
              a >= rows.length ||
              y >= rows.length ||
              b >= rows[0].length ||
              z >= rows[0].length
            )
              fail("#REF!");
            const nums = [];
            for (let row = Math.min(a, y); row <= Math.max(a, y); row++)
              for (let col = Math.min(b, z); col <= Math.max(b, z); col++) {
                const x = read(row, col);
                if (typeof x === "number") nums.push(x);
              }
            if (t === "COUNT") return nums.length;
            if (!nums.length && t === "AVERAGE") fail("#DIV/0!");
            if (!nums.length) return 0;
            if (t === "MIN") return Math.min(...nums);
            if (t === "MAX") return Math.max(...nums);
            return (
              nums.reduce((a, b) => a + b, 0) /
              (t === "AVERAGE" ? nums.length : 1)
            );
          }
          if (Number.isFinite(Number(t))) return Number(t);
          const x = read(...ref(t));
          if (x === "") return 0;
          if (typeof x !== "number") fail("#VALUE!");
          return x;
        }
        function product() {
          let n = atom();
          while (true) {
            if (eat("*")) n *= atom();
            else if (eat("/")) {
              const d = atom();
              if (!d) fail("#DIV/0!");
              n /= d;
            } else return n;
          }
        }
        function sum() {
          let n = product();
          while (true) {
            if (eat("+")) n += product();
            else if (eat("-")) n -= product();
            else return n;
          }
        }
        const result = sum();
        if (i !== tokens.length || !Number.isFinite(result)) fail();
        memo.set(key, result);
        return result;
      } finally {
        stack.delete(key);
      }
    }
    return rows.map((row, r) =>
      row.map((_, c) => {
        try {
          return read(r, c);
        } catch (e) {
          return e.message.startsWith("#") ? e.message : "#ERROR!";
        }
      }),
    );
  }
  function bounds() {
    return [
      Math.min(anchor[0], cursor[0]),
      Math.min(anchor[1], cursor[1]),
      Math.max(anchor[0], cursor[0]),
      Math.max(anchor[1], cursor[1]),
    ];
  }
  function select(r, c, extend = false, focus = true) {
    r = Math.max(0, Math.min(r, rows.length - 1));
    c = Math.max(0, Math.min(c, rows[0].length - 1));
    cursor = [r, c];
    if (!extend) anchor = cursor;
    const [a, b, y, z] = bounds();
    root.querySelectorAll(".chosen").forEach((td) => {
      td.classList.remove("chosen", "active");
      td.tabIndex = -1;
    });
    let sum = 0;
    for (let i = a; i <= y; i++)
      for (let j = b; j <= z; j++) {
        cells[i][j].classList.add("chosen");
        if (typeof values[i][j] === "number") sum += values[i][j];
      }
    cell().classList.add("active");
    cell().tabIndex = 0;
    if (focus) cell().focus({ preventScroll: drag });
    $("output").textContent = address(cursor);
    formula.value = rows[r][c];
    status.textContent =
      a === y && b === z
        ? rows.length + " rows · " + rows[0].length + " columns"
        : address([a, b]) +
          ":" +
          address([y, z]) +
          " · Sum " +
          Number(sum.toPrecision(12));
  }
  function render(focus = true) {
    values = calculate();
    table.style.minWidth = 48 + rows[0].length * 138 + "px";
    const head = table.tHead.rows[0];
    head.replaceChildren(document.createElement("th"));
    for (let c = 0; c < rows[0].length; c++) {
      const th = document.createElement("th");
      th.scope = "col";
      th.textContent = letter(c);
      head.append(th);
    }
    const body = table.tBodies[0];
    body.replaceChildren();
    cells = values.map((row, r) => {
      const tr = body.insertRow(),
        th = document.createElement("th");
      th.scope = "row";
      th.textContent = r + 1;
      tr.append(th);
      return row.map((v, c) => {
        const td = tr.insertCell();
        td.tabIndex = -1;
        td.dataset.cell = address([r, c]);
        td.setAttribute("aria-label", td.dataset.cell + " " + v);
        td.textContent =
          typeof v === "number" ? String(Number(v.toPrecision(12))) : v;
        if (typeof v === "number") td.className = "numeric";
        if (rows[r][c].startsWith("=")) td.classList.add("computed");
        return td;
      });
    });
    $("[data-do=undo]").disabled = !history.length;
    select(...cursor, false, focus);
  }
  function change(next, remember = true) {
    if (remember) history.push(rows);
    if (history.length > 20) history.shift();
    rows = next;
    render();
    root.dispatchEvent(
      new CustomEvent("sheetchange", {
        bubbles: true,
        detail: { rows: structuredClone(rows) },
      }),
    );
  }
  function put(block) {
    const [r, c] = cursor,
      h = r + block.length,
      w = c + Math.max(...block.map((row) => row.length));
    if (h > 500 || w > 26) {
      status.textContent = "Limit exceeded. Use up to 500 rows and 26 columns.";
      return;
    }
    const next = structuredClone(rows);
    while (next.length < h) next.push([]);
    const width = Math.max(w, rows[0].length);
    next.forEach((row) => {
      while (row.length < width) row.push("");
    });
    block.forEach((row, i) => row.forEach((v, j) => (next[r + i][c + j] = v)));
    change(next);
  }
  function commit() {
    if (formula.value !== rows[cursor[0]][cursor[1]]) put([[formula.value]]);
    else cell().focus();
  }
  formula.onkeydown = (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      commit();
    }
    if (e.key === "Escape") {
      formula.value = rows[cursor[0]][cursor[1]];
      cell().focus();
    }
  };
  formula.onchange = commit;
  table.onpointerdown = (e) => {
    const td = e.target.closest("td");
    if (!td || e.button !== 0) return;
    const r = td.parentElement.sectionRowIndex,
      c = td.cellIndex - 1;
    formula.blur();
    drag = e.pointerType === "mouse";
    select(r, c, e.shiftKey);
  };
  table.onpointerover = (e) => {
    const td = e.target.closest("td");
    if (drag && td && e.buttons === 1)
      select(td.parentElement.sectionRowIndex, td.cellIndex - 1, true);
  };
  window.addEventListener("pointerup", () => (drag = false));
  table.ondblclick = () => {
    formula.focus();
    formula.select();
  };
  table.onkeydown = (e) => {
    const [r, c] = cursor;
    if (e.ctrlKey || e.metaKey) {
      if (e.key === "z") {
        e.preventDefault();
        $("[data-do=undo]").click();
      }
      return;
    }
    const delta = {
      ArrowLeft: [0, -1],
      ArrowRight: [0, 1],
      ArrowUp: [-1, 0],
      ArrowDown: [1, 0],
      Enter: [1, 0],
    }[e.key];
    if (delta) select(r + delta[0], c + delta[1], e.shiftKey);
    else if (e.key === "F2") {
      formula.focus();
      formula.select();
    } else if (e.key === "Delete" || e.key === "Backspace") {
      const [a, b, y, z] = bounds(),
        next = structuredClone(rows);
      for (let i = a; i <= y; i++) next[i].fill("", b, z + 1);
      change(next);
    } else if (e.key.length === 1 && !e.altKey) {
      formula.focus();
      formula.value = e.key;
    } else return;
    e.preventDefault();
  };
  function serialize(matrix, sep) {
    return matrix
      .map((row) =>
        row
          .map((v) => {
            const s = String(v);
            return s.includes(sep) || /["\n\r]/.test(s)
              ? '"' + s.replaceAll('"', '""') + '"'
              : s;
          })
          .join(sep),
      )
      .join("\r\n");
  }
  function parse(text, sep) {
    if (text.length > 2_000_000) fail("File too large.");
    text = text
      .replace(/^\uFEFF/, "")
      .replace(/\r\n?/g, "\n")
      .replace(/\n$/, "");
    let result = [],
      row = [],
      part = "",
      quoted = false,
      closed = false;
    for (let i = 0; i <= text.length; i++) {
      const ch = text[i];
      if (quoted) {
        if (ch === '"') {
          if (text[i + 1] === '"') {
            part += '"';
            i++;
          } else {
            quoted = false;
            closed = true;
          }
        } else if (ch === undefined) fail("Unclosed quote.");
        else part += ch;
      } else if (ch === sep || ch === "\n" || ch === undefined) {
        row.push(part);
        part = "";
        closed = false;
        if (row.length > 26) fail("Maximum 26 columns.");
        if (ch !== sep) {
          result.push(row);
          row = [];
          if (result.length > 500) fail("Maximum 500 rows.");
        }
      } else if (closed) fail("Unexpected text after quote.");
      else if (ch === '"' && !part) quoted = true;
      else part += ch;
    }
    return result;
  }
  table.oncopy = (e) => {
    const [a, b, y, z] = bounds();
    e.preventDefault();
    e.clipboardData.setData(
      "text/plain",
      serialize(
        values.slice(a, y + 1).map((row) => row.slice(b, z + 1)),
        "\t",
      ),
    );
  };
  table.onpaste = (e) => {
    e.preventDefault();
    try {
      const block = parse(e.clipboardData.getData("text/plain"), "\t");
      cursor = bounds().slice(0, 2);
      put(block);
    } catch (err) {
      status.textContent = err.message;
    }
  };
  file.onchange = async () => {
    const f = file.files[0];
    if (!f) return;
    try {
      if (f.size > 2_000_000) fail("Maximum file size is 2 MB.");
      const next = parse(await f.text(), ","),
        width = Math.max(...next.map((r) => r.length));
      next.forEach((row) => {
        while (row.length < width) row.push("");
      });
      cursor = [0, 0];
      change(next);
    } catch (err) {
      status.textContent = err.message;
    } finally {
      file.value = "";
    }
  };
  root.onclick = (e) => {
    const action = e.target.dataset.do;
    if (action === "undo" && history.length) {
      change(history.pop(), false);
    }
    if (action === "reset") {
      cursor = [0, 0];
      change(structuredClone(original));
    }
    if (action === "row") {
      if (rows.length === 500) {
        status.textContent = "Maximum 500 rows.";
        return;
      }
      cursor = [rows.length, 0];
      put([[""]]);
    }
    if (action === "column") {
      if (rows[0].length === 26) {
        status.textContent = "Maximum 26 columns.";
        return;
      }
      cursor = [0, rows[0].length];
      put([[""]]);
    }
  };
  root.addEventListener("dropdownaction", ({ detail: action }) => {
    if (action === "import") file.click();
    if (action === "export") {
      const safe = values.map((row) =>
        row.map((v) =>
          typeof v === "string" && /^\s*[=+\-@]/.test(v) ? "'" + v : v,
        ),
      );
      const url = URL.createObjectURL(
          new Blob([serialize(safe, ",")], { type: "text/csv;charset=utf-8" }),
        ),
        link = document.createElement("a");
      link.href = url;
      link.download = "sheet.csv";
      link.click();
      setTimeout(() => URL.revokeObjectURL(url), 2000);
    }
  });
  render(false);
});
