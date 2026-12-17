document.querySelectorAll(".tb-pdf").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const canvas = $("canvas"),
    box = $(".sheet"),
    mode = $("select"),
    status = $(".status"),
    search = $("[type=search]"),
    heading = $("strong");
  const [prev, next, minus, plus] = root.querySelectorAll(".controls button");
  let doc,
    bytes,
    num = 1,
    zoom = 1,
    marks = [],
    pending = null,
    epoch = 0,
    renderId = 0,
    hit = null,
    busy = false,
    queryId = 0;
  const say = (t) => (status.textContent = t),
    emit = (type, detail) =>
      root.dispatchEvent(new CustomEvent(type, { bubbles: true, detail }));
  function buttons() {
    prev.disabled = !doc || num <= 1;
    next.disabled = !doc || num >= doc.numPages;
    minus.disabled = zoom <= 0.5;
    plus.disabled = zoom >= 2.5;
    $("[data-undo]").disabled = !marks.length;
    $("[data-save]").disabled = !doc || busy;
  }
  function overlay(ctx, m, w, h) {
    const size = w / 600;
    ctx.save();
    ctx.scale(size, size);
    let x = m.x * 600,
      y = (m.y * h) / size;
    if (m.image) {
      const width = Math.min(148, (175 * m.image.width) / m.image.height),
        height = Math.min(175, (width * m.image.height) / m.image.width);
      ctx.drawImage(
        m.image,
        Math.min(x, 600 - width),
        Math.min(y, h / size - height),
        width,
        height,
      );
    } else if (m.text) {
      ctx.font = "bold 14px system-ui";
      const width = Math.min(590, ctx.measureText(m.text).width + 18);
      x = Math.min(x, 600 - width);
      y = Math.min(y, h / size - 27);
      ctx.fillStyle = "#ffdc83";
      ctx.fillRect(x, y, width, 27);
      ctx.fillStyle = "#182c35";
      ctx.fillText(m.text, x + 8, y + 18, width - 16);
    } else {
      ctx.fillStyle = "#ffca0070";
      ctx.fillRect(Math.min(x, 480), Math.min(y, h / size - 17), 120, 17);
    }
    ctx.restore();
  }
  async function render() {
    if (!doc) return;
    const id = ++renderId;
    buttons();
    $("output").textContent =
      num + " / " + doc.numPages + " · " + Math.round(zoom * 100) + "%";
    try {
      const page = await doc.getPage(num),
        base = page.getViewport({ scale: 1 }),
        width = Math.max(160, Math.min(710, box.clientWidth - 40)) * zoom;
      const view = page.getViewport({
        scale: Math.min(
          (width * 1.6) / base.width,
          4096 / Math.max(base.width, base.height),
        ),
      });
      const tmp = document.createElement("canvas");
      tmp.width = view.width;
      tmp.height = view.height;
      const ctx = tmp.getContext("2d");
      await page.render({ canvasContext: ctx, viewport: view }).promise;
      if (id !== renderId) return;
      if (hit && hit.page === num) {
        ctx.fillStyle = "#ffd73380";
        const p = view.convertToViewportPoint(hit.x, hit.y);
        ctx.fillRect(
          p[0],
          p[1] - hit.h * view.scale,
          hit.w * view.scale,
          hit.h * view.scale * 1.2,
        );
      }
      for (const m of marks)
        if (m.page === num) overlay(ctx, m, tmp.width, tmp.height);
      canvas.width = tmp.width;
      canvas.height = tmp.height;
      canvas.style.width = width + "px";
      canvas.getContext("2d").drawImage(tmp, 0, 0);
      canvas.dataset.page = num;
      emit("pdfpage", { page: num, count: doc.numPages, marks: marks.length });
    } catch {
      if (id === renderId) say("Could not display this page.");
    }
  }
  async function open(file) {
    const job = ++epoch;
    queryId++;
    say("Opening PDF…");
    try {
      if (file.size > 25 * 1024 * 1024) throw Error();
      const data = new Uint8Array(await file.arrayBuffer());
      if (data.length > 25 * 1024 * 1024) throw Error();
      const pdf = await import("/pdf/reader.mjs");
      pdf.GlobalWorkerOptions.workerSrc = "/pdf/worker.mjs";
      const result = await pdf.getDocument({
        data: data.slice(),
        isEvalSupported: false,
        useWasm: false,
        disableFontFace: false,
        stopAtErrors: false,
        password: "",
      }).promise;
      if (job !== epoch) {
        result.destroy();
        return;
      }
      doc?.destroy();
      doc = result;
      bytes = data;
      num = zoom = 1;
      marks = [];
      pending = hit = null;
      mode.selectedIndex = 0;
      search.value = "";
      heading.textContent = file.name || heading.textContent;
      box.scrollTop = 0;
      say("Choose Note or Highlight, then click the page.");
      await render();
      emit("pdfopenend", { name: heading.textContent, pages: doc.numPages });
    } catch {
      if (job === epoch)
        say(
          "Cannot open this document. Choose an unencrypted PDF up to 25 MiB.",
        );
    }
  }
  function navigate(n) {
    if (!doc || n < 1 || n > doc.numPages) return;
    num = n;
    hit = null;
    box.scrollTop = 0;
    queryId++;
    render();
  }
  prev.onclick = () => navigate(num - 1);
  next.onclick = () => navigate(num + 1);
  minus.onclick = () => {
    zoom = Math.max(0.5, zoom - 0.25);
    render();
  };
  plus.onclick = () => {
    zoom = Math.min(2.5, zoom + 0.25);
    render();
  };
  const file = $("[type=file]");
  file.onchange = () => {
    if (file.files[0]) open(file.files[0]);
    file.value = "";
  };
  root.addEventListener("pdfopen", (e) => open(e.detail));
  root.addEventListener("pdfstamp", async (e) => {
    const img = new Image();
    img.src = e.detail;
    try {
      await img.decode();
      pending = img;
      mode.selectedIndex = 0;
      say("Click the page to place the mark.");
    } catch {
      say("Cannot load this mark.");
    }
  });
  mode.onchange = () => {
    pending = null;
    say(
      mode.value === "Read"
        ? "Reading"
        : "Click the page to add a " + mode.value.toLowerCase(),
    );
  };
  canvas.onclick = (e) => {
    if (
      !doc ||
      +canvas.dataset.page !== num ||
      (!pending && mode.value === "Read")
    )
      return;
    const b = canvas.getBoundingClientRect(),
      m = {
        page: num,
        x: (e.clientX - b.left) / b.width,
        y: (e.clientY - b.top) / b.height,
      };
    if (pending) {
      m.image = pending;
      pending = null;
    } else if (mode.value === "Note") {
      m.text = prompt("Page note")?.trim().slice(0, 120);
      if (!m.text) return;
    }
    marks.push(m);
    say("Added to page " + num);
    render();
  };
  $("[data-undo]").onclick = () => {
    const m = marks.pop();
    if (m) navigate(m.page);
  };
  async function find() {
    const q = search.value.trim().toLowerCase();
    if (!doc || !q) return;
    const id = ++queryId,
      found = [];
    say("Searching…");
    try {
      for (let i = 1; i <= doc.numPages; i++) {
        const page = await doc.getPage(i),
          text = await page.getTextContent();
        if (id !== queryId) return;
        for (const item of text.items)
          if (item.str?.toLowerCase().includes(q))
            found.push({
              page: i,
              x: item.transform[4],
              y: item.transform[5],
              w: item.width,
              h: item.height,
            });
      }
      if (!found.length) {
        hit = null;
        say("No matching text");
        render();
        return;
      }
      const index = hit?.q === q ? (hit.index + 1) % found.length : 0;
      hit = { ...found[index], index, q };
      num = hit.page;
      say(index + 1 + " of " + found.length + " matches");
      await render();
      const vp = (await doc.getPage(num)).getViewport({ scale: 1 });
      box.scrollTop =
        (vp.convertToViewportPoint(hit.x, hit.y)[1] / vp.height) *
          canvas.clientHeight -
        box.clientHeight / 2;
    } catch {
      if (id === queryId) say("Unable to search this PDF.");
    }
  }
  $("[data-find]").onclick = find;
  search.onkeydown = (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      find();
    }
  };
  $("[data-save]").onclick = async () => {
    if (!doc || busy) return;
    busy = true;
    buttons();
    const job = epoch,
      copy = bytes.slice(),
      list = marks.slice();
    try {
      const { PDFDocument, degrees } = await import("/pdf/writer.mjs"),
        out = await PDFDocument.load(copy);
      for (const number of new Set(list.map((m) => m.page))) {
        if (job !== epoch) return;
        const page = out.getPage(number - 1),
          v = (await doc.getPage(number)).getViewport({ scale: 1 });
        const c = document.createElement("canvas"),
          scale = 2000 / Math.max(v.width, v.height);
        c.width = v.width * scale;
        c.height = v.height * scale;
        for (const m of list)
          if (m.page === number)
            overlay(c.getContext("2d"), m, c.width, c.height);
        const img = await out.embedPng(c.toDataURL()),
          [x, y] = v.convertToPdfPoint(0, v.height);
        page.drawImage(img, {
          x,
          y,
          width: v.width / (v.userUnit || 1),
          height: v.height / (v.userUnit || 1),
          rotate: degrees(v.rotation),
        });
      }
      const data = await out.save();
      if (job !== epoch) return;
      const a = document.createElement("a");
      a.download = "reviewed.pdf";
      a.href = URL.createObjectURL(
        new Blob([data], { type: "application/pdf" }),
      );
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 5000);
      say("Downloaded reviewed.pdf");
      emit("pdfsaved", { marks: list.length });
    } catch {
      say("Could not export this PDF.");
    } finally {
      busy = false;
      buttons();
    }
  };
  buttons();
  new ResizeObserver(() => {
    if (box.clientWidth) render();
  }).observe(box);
  if (heading.dataset.source)
    fetch(heading.dataset.source)
      .then((r) => r.blob())
      .then((b) => {
        if (!epoch) open(b);
      })
      .catch(() => say("Unable to load the sample."));
  else say("Open a PDF to begin.");
});
