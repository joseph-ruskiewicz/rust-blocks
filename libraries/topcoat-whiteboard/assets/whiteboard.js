document.querySelectorAll(".tb-whiteboard").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const paper = $(".paper"),
    ns = "http://www.w3.org/2000/svg",
    svg = (tag, attrs = {}) => {
      const e = document.createElementNS(ns, tag);
      for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
      return e;
    },
    canvas = svg("svg", { width: "100%", height: "100%" }),
    layer = svg("g");
  canvas.append(layer);
  paper.append(canvas);
  let items = Array.from(root.querySelectorAll("i"), (e, i) => ({
      kind: "Note",
      x: +e.dataset.x,
      y: +e.dataset.y,
      text: e.textContent,
      color: ["#a5e8df", "#ffe091", "#c7d5ff"][i % 3],
    })),
    tool = "Move",
    z = 1,
    x = 0,
    y = 0,
    gesture = null;
  const undo = [],
    redo = [],
    tools = [...root.querySelectorAll("[data-tool]")];
  function mode(t) {
    tool = t;
    tools.forEach((b) => b.setAttribute("aria-pressed", b.dataset.tool === t));
    paper.style.cursor =
      t === "Pan" ? "grab" : t === "Move" ? "default" : "crosshair";
  }
  tools.forEach((b) => (b.onclick = () => mode(b.dataset.tool)));
  mode(tool);
  function transform() {
    layer.setAttribute(
      "transform",
      "translate(" + x + " " + y + ") scale(" + z + ")",
    );
    $("output").textContent = Math.round(z * 100) + "%";
    paper.style.backgroundPosition = x + "px " + y + "px";
    paper.style.backgroundSize = 22 * z + "px " + 22 * z + "px";
  }
  function paint() {
    layer.replaceChildren();
    items.forEach((a, i) => {
      const g = svg("g", {
        "data-item": i,
        transform: "translate(" + a.x + " " + a.y + ")",
      });
      layer.append(g);
      if (a.kind === "Note") {
        const lines = a.text.match(/[\s\S]{1,20}/g) || [""];
        g.append(
          svg("rect", {
            width: 210,
            height: Math.max(110, 36 + lines.length * 21),
            rx: 5,
            fill: a.color,
          }),
        );
        lines.forEach((s, j) => {
          const label = svg("text", {
            x: 15,
            y: 34 + j * 21,
            fill: "#16283a",
            "font-family": "system-ui",
            "font-size": 15,
            "font-weight": 550,
          });
          label.textContent = s;
          g.append(label);
        });
      } else if (a.kind === "Pen")
        g.append(
          svg("polyline", {
            points: a.points.join(" "),
            stroke: a.color,
            "stroke-width": 4,
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            fill: "none",
          }),
        );
      else
        g.append(
          svg("rect", {
            width: a.w,
            height: a.h,
            stroke: a.color,
            "stroke-width": 3,
            fill: a.color,
            "fill-opacity": 0.08,
            rx: 5,
          }),
        );
    });
    $("[data-undo]").disabled = !undo.length;
    $("[data-redo]").disabled = !redo.length;
  }
  function commit(old) {
    undo.push(old);
    if (undo.length > 60) undo.shift();
    redo.length = 0;
    emit();
  }
  function emit() {
    paint();
    root.dispatchEvent(
      new CustomEvent("boardchange", {
        bubbles: true,
        detail: structuredClone(items),
      }),
    );
  }
  function history(from, to) {
    if (gesture || !from.length) return;
    to.push(items);
    items = from.pop();
    emit();
  }
  $("[data-undo]").onclick = () => history(undo, redo);
  $("[data-redo]").onclick = () => history(redo, undo);
  function bounds() {
    const b = layer.getBBox();
    return { x: b.x - 24, y: b.y - 24, w: b.width + 48, h: b.height + 48 };
  }
  function fit() {
    if (!paper.clientWidth) return;
    const b = bounds();
    z = Math.min(1.2, paper.clientWidth / b.w, paper.clientHeight / b.h);
    x = (paper.clientWidth - b.w * z) / 2 - b.x * z;
    y = (paper.clientHeight - b.h * z) / 2 - b.y * z;
    transform();
  }
  function zoom(f, u = paper.clientWidth / 2, v = paper.clientHeight / 2) {
    const n = Math.min(5, Math.max(0.1, z * f));
    x = u - ((u - x) * n) / z;
    y = v - ((v - y) * n) / z;
    z = n;
    transform();
  }
  $("[data-fit]").onclick = fit;
  $('[aria-label="Zoom in"]').onclick = () => zoom(1.25);
  $('[aria-label="Zoom out"]').onclick = () => zoom(0.8);
  paper.onwheel = (e) => {
    e.preventDefault();
    const r = paper.getBoundingClientRect();
    zoom(Math.exp(-e.deltaY * 0.001), e.clientX - r.left, e.clientY - r.top);
  };
  const index = (e) => e.target.closest("[data-item]")?.dataset.item;
  let lastTap;
  function editNote(n) {
    if (tool !== "Move" || n?.kind !== "Note") return;
    const text = prompt("Edit note", n.text);
    if (text?.trim()) {
      const before = structuredClone(items);
      n.text = text.trim().slice(0, 240);
      commit(before);
    }
  }
  paper.onpointerdown = (e) => {
    if (gesture || e.button !== 0) return;
    paper.focus({ preventScroll: true });
    const id = index(e),
      r = paper.getBoundingClientRect(),
      u = (e.clientX - r.left - x) / z,
      v = (e.clientY - r.top - y) / z,
      old = structuredClone(items);
    if (tool === "Erase") {
      if (id != null) {
        items.splice(+id, 1);
        commit(old);
      }
      return;
    }
    if (tool === "Note") {
      const s = prompt("New note");
      if (s?.trim()) {
        items.push({
          kind: tool,
          x: u,
          y: v,
          text: s.trim().slice(0, 240),
          color: "#ffe091",
        });
        commit(old);
        mode("Move");
      }
      return;
    }
    let obj = items[id],
      kind = tool;
    if (kind === "Move" && !obj) kind = "Pan";
    if (kind === "Pen" || kind === "Box") {
      obj = {
        kind,
        x: u,
        y: v,
        w: 0,
        h: 0,
        color: $("input").value,
        points: [[0, 0]],
      };
      items.push(obj);
    }
    gesture = {
      id: e.pointerId,
      obj,
      kind,
      old,
      u,
      v,
      x,
      y,
      startX: e.clientX,
      startY: e.clientY,
      a: obj?.x,
      b: obj?.y,
    };
    paper.setPointerCapture(e.pointerId);
  };
  paper.onpointermove = (e) => {
    const g = gesture;
    if (!g || g.id !== e.pointerId) return;
    const dx = (e.clientX - g.startX) / z,
      dy = (e.clientY - g.startY) / z,
      o = g.obj;
    if (g.kind === "Pan") {
      x = g.x + dx * z;
      y = g.y + dy * z;
      transform();
      return;
    }
    if (g.kind === "Move") {
      o.x = g.a + dx;
      o.y = g.b + dy;
    }
    if (g.kind === "Box") {
      o.x = g.u + Math.min(dx, 0);
      o.y = g.v + Math.min(dy, 0);
      o.w = Math.abs(dx);
      o.h = Math.abs(dy);
    }
    if (g.kind === "Pen") o.points.push([dx, dy]);
    paint();
  };
  paper.onpointerup = paper.onpointercancel = (e) => {
    const g = gesture;
    if (!g || g.id !== e.pointerId) return;
    gesture = null;
    if (g.kind === "Pan") return;
    if (
      g.kind === "Move" &&
      e.type === "pointerup" &&
      Math.hypot(e.clientX - g.startX, e.clientY - g.startY) < 4
    ) {
      g.obj.x = g.a;
      g.obj.y = g.b;
      if (lastTap?.obj === g.obj && e.timeStamp - lastTap.time < 500) {
        lastTap = null;
        editNote(g.obj);
      } else lastTap = { obj: g.obj, time: e.timeStamp };
      paint();
      return;
    }
    if (
      e.type === "pointercancel" ||
      (g.startX === e.clientX && g.startY === e.clientY)
    ) {
      items = g.old;
      paint();
    } else commit(g.old);
  };
  $("[data-save]").onclick = () => {
    const b = bounds(),
      pic = svg("svg", {
        viewBox: [b.x, b.y, b.w, b.h].join(" "),
        width: b.w,
        height: b.h,
      }),
      copy = layer.cloneNode(true);
    copy.removeAttribute("transform");
    pic.append(copy);
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([new XMLSerializer().serializeToString(pic)], {
        type: "image/svg+xml",
      }),
    );
    a.download = "board.svg";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 2000);
  };
  paint();
  fit();
  new ResizeObserver(() => {
    if (paper.clientWidth && x === 0 && y === 0) fit();
  }).observe(paper);
});
