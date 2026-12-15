for (const root of document.querySelectorAll(".tmap")) {
  const area = root.querySelector(".tm-area"),
    svg = area.querySelector("svg"),
    pins = area.querySelector(".tm-pins"),
    out = area.querySelector("output");
  const pts = Array.from(root.querySelectorAll(".tm-list button"), (el, i) => ({
    el,
    i,
    label: el.firstElementChild.textContent,
    x: +el.dataset.x,
    y: +el.dataset.y,
  }));
  let zoom = 1,
    x = 540,
    y = 270,
    selected = -1,
    drag;
  function scale() {
    return (area.clientWidth / 1080) * zoom;
  }
  function render() {
    const w = area.clientWidth,
      h = area.clientHeight,
      s = scale();
    const bound = (n, max, r) =>
      Math.min(max + 25 / s - r, Math.max(r - 25 / s, n));
    x = bound(x, 1080, w / 2 / s);
    y = bound(y, 540, h / 2 / s);
    svg.style.width = 1080 * s + "px";
    svg.style.left = w / 2 - x * s + "px";
    svg.style.top = h / 2 - y * s + "px";
    pins.replaceChildren();
    const groups = [];
    for (const p of pts) {
      const a = w / 2 + (p.x - x) * s,
        b = h / 2 + (p.y - y) * s;
      if (a < 0 || a > w || b < 0 || b > h) continue;
      const group = groups.find((g) => Math.hypot(g.a - a, g.b - b) < 35);
      if (group) group.members.push(p);
      else groups.push({ a, b, members: [p] });
    }
    for (const { a, b, members } of groups) {
      const btn = document.createElement("button"),
        n = members.length,
        p = members[0];
      btn.type = "button";
      btn.style.left = a + "px";
      btn.style.top = b + "px";
      btn.classList.toggle(
        "active",
        members.some((m) => m.i === selected),
      );
      btn.title = members.map((m) => m.label).join(", ");
      btn.setAttribute("aria-label", btn.title);
      if (n > 1) btn.textContent = n;
      btn.onclick = () => {
        if (n === 1 || zoom === 16) {
          const next =
            members[(members.findIndex((m) => m.i === selected) + 1) % n];
          choose(next);
          next.el.focus({ preventScroll: true });
          next.el.scrollIntoView({ block: "nearest" });
        } else {
          x = p.x;
          y = p.y;
          change(2);
          area.focus({ preventScroll: true });
        }
      };
      pins.append(btn);
    }
  }
  function choose(p) {
    selected = p.i;
    x = p.x;
    y = p.y;
    zoom = Math.max(3, zoom);
    pts.forEach((q) => q.el.setAttribute("aria-pressed", String(q === p)));
    out.textContent = p.label + " · " + p.el.lastElementChild.textContent;
    render();
    root.dispatchEvent(
      new CustomEvent("mapselect", {
        bubbles: true,
        detail: { index: p.i, label: p.label },
      }),
    );
  }
  pts.forEach((p) => (p.el.onclick = () => choose(p)));
  function change(k) {
    zoom = Math.max(1, Math.min(16, k * zoom));
    render();
  }
  const [minus, plus, reset] = root.querySelectorAll(".tm-head button");
  minus.onclick = () => change(0.5);
  plus.onclick = () => change(2);
  reset.onclick = () => {
    selected = -1;
    zoom = 1;
    x = 540;
    y = 270;
    out.textContent = "All locations";
    pts.forEach((p) => p.el.setAttribute("aria-pressed", "false"));
    render();
  };
  area.onkeydown = (e) => {
    if (e.key === "+" || e.key === "=") change(2);
    else if (e.key === "-") change(0.5);
    else if (e.key.startsWith("Arrow")) {
      x +=
        (50 * ((e.key === "ArrowRight") - (e.key === "ArrowLeft"))) / scale();
      y += (50 * ((e.key === "ArrowDown") - (e.key === "ArrowUp"))) / scale();
      render();
    } else return;
    e.preventDefault();
  };
  area.onpointerdown = (e) => {
    if (e.target.closest("button,a") || e.button !== 0) return;
    drag = { x, y, a: e.clientX, b: e.clientY };
    area.setPointerCapture(e.pointerId);
  };
  area.onpointermove = (e) => {
    if (!drag) return;
    x = drag.x - (e.clientX - drag.a) / scale();
    y = drag.y - (e.clientY - drag.b) / scale();
    render();
  };
  area.onlostpointercapture = () => (drag = null);
  new ResizeObserver(() => {
    if (area.clientWidth) render();
  }).observe(area);
}
