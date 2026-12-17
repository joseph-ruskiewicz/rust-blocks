document.querySelectorAll(".tb-image").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const canvas = $("canvas"),
    file = $("[type=file]"),
    width = $("[type=number]"),
    filter = $("select"),
    rect = $(".crop"),
    info = $(".status"),
    heading = $("strong");
  let current,
    original,
    history = [],
    start,
    token = 0;
  const target = (w, h) => {
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    return c;
  };
  function draw() {
    const w = Number(width.value),
      h = current
        ? Math.max(1, Math.round((w * current.height) / current.width))
        : 0;
    $("[data-back]").disabled = !history.length;
    $("[data-turn]").disabled = !current;
    $("[data-export]").disabled = true;
    if (!current || !width.value || !width.validity.valid || h > 4096) {
      $("output").textContent = "Use 1–4096 px per side";
      return;
    }
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext("2d");
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(current, 0, 0, w, h);
    const effect = filter.selectedIndex;
    if (effect) {
      const pixels = ctx.getImageData(0, 0, w, h),
        d = pixels.data;
      for (let i = 0; i < d.length; i += 4) {
        const r = d[i],
          g = d[i + 1],
          b = d[i + 2],
          l = 0.299 * r + 0.587 * g + 0.114 * b;
        if (effect === 1) {
          d[i] = d[i + 1] = d[i + 2] = l;
        }
        if (effect === 2) {
          d[i] = 0.393 * r + 0.769 * g + 0.189 * b;
          d[i + 1] = 0.349 * r + 0.686 * g + 0.168 * b;
          d[i + 2] = 0.272 * r + 0.534 * g + 0.131 * b;
        }
        if (effect === 3) {
          d[i] = l + (r - l) * 1.5;
          d[i + 1] = l + (g - l) * 1.5;
          d[i + 2] = l + (b - l) * 1.5;
        }
      }
      ctx.putImageData(pixels, 0, 0);
    }
    $("output").textContent = w + " × " + h + " px";
    $("[data-export]").disabled = false;
  }
  function reset() {
    current = original;
    history = [];
    filter.selectedIndex = 0;
    if (current) width.value = current.width;
    draw();
  }
  async function open(src, title) {
    const id = ++token;
    try {
      const image = new Image();
      image.src = src;
      await image.decode();
      if (id !== token) return;
      const scale = Math.min(1, 4096 / Math.max(image.width, image.height));
      original = target(
        Math.max(1, Math.round(image.width * scale)),
        Math.max(1, Math.round(image.height * scale)),
      );
      original
        .getContext("2d")
        .drawImage(image, 0, 0, original.width, original.height);
      heading.textContent = title;
      info.textContent =
        "Drag across the preview to crop. Images fit within 4096 × 4096.";
      reset();
    } catch {
      info.textContent = "Unable to open this image.";
    }
  }
  function load(f) {
    if (
      !f ||
      !["image/png", "image/jpeg", "image/webp"].includes(f.type) ||
      f.size > 25 * 1024 * 1024
    ) {
      info.textContent = "Choose a PNG, JPEG or WebP up to 25 MiB.";
      return;
    }
    const url = URL.createObjectURL(f);
    open(url, f.name).finally(() => URL.revokeObjectURL(url));
  }
  file.onchange = () => {
    load(file.files[0]);
    file.value = "";
  };
  root.addEventListener("imageopen", (e) => load(e.detail));
  width.oninput = filter.onchange = draw;
  $("[data-reset]").onclick = reset;
  function change(c) {
    history.push(current);
    if (history.length > 5) history.shift();
    current = c;
    width.value = c.width;
    draw();
  }
  $("[data-turn]").onclick = () => {
    const c = target(current.height, current.width),
      ctx = c.getContext("2d");
    ctx.translate(c.width, 0);
    ctx.rotate(Math.PI / 2);
    ctx.drawImage(current, 0, 0);
    change(c);
  };
  $("[data-back]").onclick = () => {
    current = history.pop();
    width.value = current.width;
    draw();
  };
  function point(e) {
    const b = canvas.getBoundingClientRect(),
      unit = (v) => Math.min(1, Math.max(0, v));
    return [
      unit((e.clientX - b.left) / b.width),
      unit((e.clientY - b.top) / b.height),
    ];
  }
  canvas.onpointerdown = (e) => {
    if (!current || e.button !== 0 || !e.isPrimary) return;
    start = point(e);
    canvas.setPointerCapture(e.pointerId);
  };
  function box(e) {
    const [x, y] = point(e);
    return [
      Math.min(x, start[0]),
      Math.min(y, start[1]),
      Math.abs(x - start[0]),
      Math.abs(y - start[1]),
    ];
  }
  canvas.onpointermove = (e) => {
    if (!start) return;
    rect.hidden = false;
    box(e).forEach(
      (n, i) =>
        (rect.style[["left", "top", "width", "height"][i]] = n * 100 + "%"),
    );
  };
  canvas.onpointercancel = () => {
    start = null;
    rect.hidden = true;
  };
  canvas.onpointerup = (e) => {
    if (!start) return;
    const [x, y, w, h] = box(e).map((n, i) =>
      Math.round(n * (i % 2 ? current.height : current.width)),
    );
    canvas.onpointercancel();
    if (w < 2 || h < 2) return;
    const c = target(
      Math.min(w, current.width - x),
      Math.min(h, current.height - y),
    );
    c.getContext("2d").drawImage(current, -x, -y);
    change(c);
  };
  $("[data-export]").onclick = () => {
    const url = canvas.toDataURL("image/png");
    root.dispatchEvent(
      new CustomEvent("imageexport", { bubbles: true, detail: url }),
    );
    const a = document.createElement("a");
    a.href = url;
    a.download = "edited.png";
    a.click();
  };
  draw();
  if (heading.dataset.source) open(heading.dataset.source, heading.textContent);
});
