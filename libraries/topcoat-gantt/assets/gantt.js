document.querySelectorAll(".tb-gantt").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const initial = Array.from(root.querySelectorAll("i"), ({ dataset: d }) => ({
    name: d.name,
    start: +d.start,
    days: +d.days,
    progress: +d.progress,
    after: d.after ? d.after.split(",").map(Number) : [],
  }));
  let tasks = structuredClone(initial),
    active = 0;
  const inputs = [...root.querySelectorAll("input")],
    plot = $(".plot"),
    out = $("output");
  function choose(i) {
    active = i;
    const t = tasks[i];
    $(".edit strong").textContent = t.name;
    inputs.forEach((e, j) => (e.value = [t.start + 1, t.days, t.progress][j]));
    plot
      .querySelectorAll("button")
      .forEach((b, j) => b.setAttribute("aria-pressed", i === j));
    out.textContent = t.after.length
      ? "After " + t.after.map((id) => tasks[id].name).join(", ")
      : "Drag a bar or use the left and right arrow keys.";
  }
  function change(i, patch, focus = false) {
    const next = structuredClone(tasks);
    Object.assign(next[i], patch);
    for (const t of next) {
      for (const p of t.after)
        t.start = Math.max(t.start, next[p].start + next[p].days);
      if (t.start + t.days > 3650) {
        out.textContent = "This change exceeds 3,650 days.";
        return;
      }
    }
    tasks = next;
    active = i;
    draw();
    if (focus) plot.querySelectorAll("button")[i].focus();
    root.dispatchEvent(
      new CustomEvent("ganttchange", {
        bubbles: true,
        detail: structuredClone(tasks),
      }),
    );
  }
  function draw() {
    plot.replaceChildren();
    if (!tasks.length) {
      $(".edit").hidden = true;
      out.textContent = "No tasks";
      return;
    }
    const w = +$("select").value,
      step = w === 45 ? 1 : 7,
      n = tasks.reduce((x, t) => Math.max(x, t.start + t.days + 2), 16);
    plot.style.width = 164 + n * w + "px";
    plot.style.setProperty("--unit", w * step + "px");
    const h = el(plot, "div");
    el(h, "strong", "Task");
    for (let d = 0; d < n; d += step) {
      const tick = el(h, "span", step === 1 ? d + 1 : "Week " + (d / 7 + 1));
      tick.style.left = 164 + d * w + "px";
    }
    const lines = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    plot.append(lines);
    tasks.forEach((t, i) => {
      const row = el(plot, "div");
      el(row, "strong", t.name);
      const b = el(row, "button", t.days ? t.progress + "%" : "");
      b.type = "button";
      b.title = t.name + " · Day " + (t.start + 1) + " · " + t.days + " days";
      b.setAttribute("aria-label", b.title);
      b.style.left = 164 + t.start * w + "px";
      b.style.width = t.days ? Math.max(14, t.days * w - 4) + "px" : "17px";
      b.style.setProperty("--done", t.progress + "%");
      if (!t.days) b.className = "diamond";
      for (const p of t.after) {
        const from = tasks[p],
          x = 164 + (from.start + from.days) * w,
          y = 46 * (p + 1) + 23,
          dest = 164 + t.start * w;
        const line = document.createElementNS(lines.namespaceURI, "path");
        line.setAttribute(
          "d",
          "M" +
            (x - 6) +
            " " +
            y +
            " H" +
            x +
            " V" +
            (y + 23) +
            " H" +
            (dest + 8) +
            " V" +
            (46 * (i + 1) + 12),
        );
        lines.append(line);
      }
      b.onclick = () => choose(i);
      b.onkeydown = (e) => {
        if (["ArrowLeft", "ArrowRight"].includes(e.key)) {
          e.preventDefault();
          change(
            i,
            { start: Math.max(0, t.start + (e.key === "ArrowLeft" ? -1 : 1)) },
            true,
          );
        }
      };
      b.onpointerdown = (e) => {
        if (e.button !== 0) return;
        choose(i);
        b.setPointerCapture(e.pointerId);
        const origin = e.clientX;
        b.onpointermove = (v) =>
          (b.style.translate = v.clientX - origin + "px 0");
        b.onpointercancel = () => draw();
        b.onpointerup = (v) => {
          b.onpointermove = null;
          b.style.translate = "";
          const dx = Math.round((v.clientX - origin) / w);
          if (dx) change(i, { start: Math.max(0, t.start + dx) });
        };
      };
    });
    choose(active);
  }
  $(".edit button").onclick = () => {
    if (inputs.some((e) => !e.value || !e.reportValidity())) return;
    const [start, days, progress] = inputs.map((e) => +e.value);
    change(active, { start: start - 1, days, progress });
  };
  $(".tools button").onclick = () => {
    tasks = structuredClone(initial);
    active = 0;
    if (tasks.length) change(0, {});
  };
  $("select").onchange = draw;
  draw();
});
