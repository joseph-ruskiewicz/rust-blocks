document.querySelectorAll(".tb-signature").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const surface = $(".surface"),
    name = $("input"),
    ink = $("select"),
    draw = $("[data-draw]"),
    type = $("[data-type]"),
    ns = "http://www.w3.org/2000/svg";
  const node = (tag, attrs) => {
    const n = document.createElementNS(ns, tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
    return n;
  };
  const svg = node("svg", {
    viewBox: "0 0 720 230",
    width: 720,
    height: 230,
    role: "img",
    "aria-label": "Signature preview",
  });
  surface.append(svg);
  let typed = !!name.value,
    lines = [],
    pointer = null;
  function update() {
    svg.replaceChildren();
    name.hidden = !typed;
    draw.setAttribute("aria-pressed", !typed);
    type.setAttribute("aria-pressed", typed);
    const empty = typed ? !name.value.trim() : !lines.length;
    for (const s of ["[data-clear]", "[data-action=png]", "[data-action=svg]"])
      $(s).disabled = empty;
    $("[data-undo]").disabled = typed || !lines.length;
    if (typed) {
      const t = node("text", {
        x: 360,
        y: 152,
        fill: ink.value,
        "text-anchor": "middle",
        "font-size": 94,
        "font-style": "italic",
        "font-family": "Georgia,serif",
      });
      t.textContent = name.value.trim();
      svg.append(t);
      const w = t.getComputedTextLength();
      if (w > 660) t.setAttribute("font-size", (94 * 660) / w);
    } else
      for (const line of lines) {
        const stroke = node("polyline", {
          points: line.join(" "),
          stroke: ink.value,
          fill: "none",
          "stroke-width": 4,
          "stroke-linecap": "round",
          "stroke-linejoin": "round",
        });
        svg.append(stroke);
      }
    surface.dataset.empty = empty;
    surface.style.touchAction = typed ? "auto" : "none";
    root.dispatchEvent(
      new CustomEvent("signaturechange", {
        bubbles: true,
        detail: { empty, typed },
      }),
    );
  }
  draw.onclick = () => {
    typed = false;
    update();
  };
  type.onclick = () => {
    typed = true;
    update();
    name.focus();
  };
  name.oninput = ink.onchange = update;
  $("[data-clear]").onclick = () => {
    pointer = null;
    lines = [];
    name.value = "";
    update();
  };
  $("[data-undo]").onclick = () => {
    lines.pop();
    update();
  };
  const point = (e) => {
    const b = svg.getBoundingClientRect();
    return [
      Math.round(
        Math.min(1, Math.max(0, (e.clientX - b.left) / b.width)) * 720,
      ),
      Math.round(
        Math.min(1, Math.max(0, (e.clientY - b.top) / b.height)) * 230,
      ),
    ];
  };
  svg.onpointerdown = (e) => {
    if (typed || e.button !== 0 || pointer !== null) return;
    pointer = e.pointerId;
    svg.setPointerCapture(pointer);
    const p = point(e);
    lines.push([p, p]);
    update();
  };
  svg.onpointermove = (e) => {
    if (e.pointerId !== pointer || typed || !lines.length) return;
    const line = lines[lines.length - 1];
    line.push(point(e));
    svg.lastChild.setAttribute("points", line.join(" "));
  };
  svg.onpointercancel = svg.onpointerup = (e) => {
    if (pointer === e.pointerId) {
      pointer = null;
      update();
    }
  };
  function download(url, ext) {
    const a = document.createElement("a");
    a.href = url;
    a.download = "signature." + ext;
    a.click();
  }
  const source = () =>
    URL.createObjectURL(
      new Blob([new XMLSerializer().serializeToString(svg)], {
        type: "image/svg+xml;charset=utf-8",
      }),
    );
  function saveSvg() {
    const url = source();
    download(url, "svg");
    setTimeout(() => URL.revokeObjectURL(url), 3000);
  }
  async function png(save) {
    if (surface.dataset.empty === "true") return;
    const url = source();
    try {
      const image = new Image();
      image.src = url;
      await image.decode();
      const c = document.createElement("canvas");
      c.width = 1440;
      c.height = 460;
      c.getContext("2d").drawImage(image, 0, 0, 1440, 460);
      const data = c.toDataURL("image/png");
      root.dispatchEvent(
        new CustomEvent("signatureexport", { bubbles: true, detail: data }),
      );
      if (save) download(data, "png");
    } finally {
      URL.revokeObjectURL(url);
    }
  }
  root.addEventListener("dropdownaction", ({ detail }) => {
    if (surface.dataset.empty === "true") return;
    if (detail === "png") png(true);
    if (detail === "svg") saveSvg();
  });
  root.addEventListener("signaturerequest", () => png(false));
  update();
});
