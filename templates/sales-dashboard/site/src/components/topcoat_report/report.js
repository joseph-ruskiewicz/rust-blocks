document.querySelectorAll(".tb-report").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const meta = $("[data-title]"),
    paper = $("select"),
    orientation = $("select:last-of-type"),
    size = $("input"),
    sheets = $(".sheets");
  let rows = [...meta.children].map((n) => [n.dataset.label, n.dataset.value]);
  function draw() {
    const n = Math.max(1, Math.min(12, Math.floor(+size.value) || 1)),
      count = Math.max(1, Math.ceil(rows.length / n));
    sheets.replaceChildren();
    sheets.classList.toggle("wide", orientation.selectedIndex === 1);
    sheets.classList.toggle("letter", paper.selectedIndex === 1);
    for (let i = 0; i < count; i++) {
      const page = el(sheets, "div");
      page.className = "sheet";
      el(page, "h3", meta.dataset.title);
      const t = el(page, "table");
      for (const [label, value] of rows.slice(i * n, i * n + n)) {
        const tr = el(t, "tr");
        el(tr, "td", label);
        el(tr, "td", value);
      }
      const f = el(page, "div", meta.dataset.footer);
      el(f, "span", fmt(i + 1) + " / " + fmt(count));
    }
  }
  root.onchange = () => {
    size.value = Math.max(1, Math.min(12, Math.floor(+size.value) || 1));
    draw();
  };
  $("button").onclick = () => {
    const frame = el(root, "iframe");
    frame.style.cssText =
      "position:fixed;width:1px;height:1px;bottom:0;border:0";
    frame.title = "Print report";
    const d = frame.contentDocument;
    d.title = meta.dataset.title;
    el(
      d.head,
      "style",
      "@page{size:" +
        paper.value +
        " " +
        orientation.value.toLowerCase() +
        ";margin:14mm}body{margin:0;font:11pt system-ui;color:#143438}.sheet{break-after:page}.sheet:last-child{break-after:auto}h3{font-size:20pt;border-bottom:2pt solid;padding-bottom:5mm}table{width:100%;border-collapse:collapse}td{padding:2mm;border-bottom:1px solid #ccc;overflow-wrap:anywhere}td:last-child{text-align:right}tr{break-inside:avoid}.sheet>div{margin-top:6mm}span{float:right}",
    );
    d.body.append(sheets.cloneNode(true));
    frame.contentWindow.onafterprint = () =>
      setTimeout(() => frame.remove(), 0);
    frame.contentWindow.print();
  };
  root.addEventListener("reportdata", (e) => {
    rows = e.detail;
    draw();
  });
  draw();
});
