document.querySelectorAll(".tb-canvas").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const canvas = $("canvas"),
    ctx = canvas.getContext("2d"),
    [undo, redo, clear, save] = root.querySelectorAll("button"),
    tool = $("select"),
    [color, width] = root.querySelectorAll("input"),
    strokes = [],
    future = [];
  let current = null;
  function paint(s) {
    const [x, y] = s.points[0],
      [a, b] = s.points.at(-1);
    ctx.lineWidth = s.width;
    ctx.lineCap = ctx.lineJoin = "round";
    ctx.strokeStyle = s.tool === "Eraser" ? "white" : s.color;
    ctx.beginPath();
    if (s.tool === "Rectangle") ctx.rect(x, y, a - x, b - y);
    else if (s.tool === "Ellipse")
      ctx.ellipse(
        (x + a) / 2,
        (y + b) / 2,
        Math.abs(a - x) / 2,
        Math.abs(b - y) / 2,
        0,
        0,
        Math.PI * 2,
      );
    else {
      ctx.moveTo(x, y);
      if (s.tool === "Line") ctx.lineTo(a, b);
      else for (const [u, v] of s.points) ctx.lineTo(u, v);
    }
    ctx.stroke();
  }
  function draw() {
    ctx.fillStyle = "white";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    strokes.forEach(paint);
    if (current) paint(current);
  }
  function update() {
    draw();
    undo.disabled = clear.disabled = !strokes.length;
    redo.disabled = !future.length;
    $("output").textContent =
      canvas.width +
      " × " +
      canvas.height +
      " · " +
      strokes.length +
      " strokes";
    root.dispatchEvent(
      new CustomEvent("canvaschange", {
        detail: strokes.length,
        bubbles: true,
      }),
    );
  }
  const point = (e) => {
    const b = canvas.getBoundingClientRect();
    return [
      ((e.clientX - b.left) * canvas.width) / b.width,
      ((e.clientY - b.top) * canvas.height) / b.height,
    ];
  };
  canvas.onpointerdown = (e) => {
    if (current || e.button !== 0) return;
    canvas.setPointerCapture(e.pointerId);
    current = {
      id: e.pointerId,
      tool: tool.value,
      width: Number(width.value),
      color: color.value,
      points: [point(e)],
    };
    draw();
  };
  canvas.onpointermove = (e) => {
    if (current?.id === e.pointerId) {
      current.points.push(point(e));
      draw();
    }
  };
  canvas.onpointerup = (e) => {
    if (current?.id !== e.pointerId) return;
    current.points.push(point(e));
    strokes.push(current);
    current = null;
    future.length = 0;
    update();
  };
  canvas.onpointercancel = (e) => {
    if (current?.id === e.pointerId) {
      current = null;
      update();
    }
  };
  undo.onclick = () => {
    future.push(strokes.pop());
    update();
  };
  redo.onclick = () => {
    strokes.push(future.pop());
    update();
  };
  clear.onclick = () => {
    future.push(...strokes.splice(0).reverse());
    update();
  };
  save.onclick = () => {
    const a = document.createElement("a");
    a.href = canvas.toDataURL();
    a.download = "drawing.png";
    a.click();
    root.dispatchEvent(
      new CustomEvent("canvasexport", { detail: a.href, bubbles: true }),
    );
  };
  update();
});
