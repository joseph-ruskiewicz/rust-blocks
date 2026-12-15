document.querySelectorAll(".ttl").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    all = (s) => [...root.querySelectorAll(s)],
    rows = all(".ttl-row"),
    grid = $(".ttl-grid"),
    axis = $(".ttl-dates"),
    lines = $(".ttl-lines"),
    status = $("[role=status]"),
    dlg = $("dialog"),
    form = $("form");
  const day = 86400000,
    parse = (s) => Date.parse(s + "T00:00:00Z") / day,
    iso = (d) => new Date(d * day).toISOString().slice(0, 10);
  const fmt = (d) =>
    new Date(d * day).toLocaleDateString("en-US", {
      timeZone: "UTC",
      month: "short",
      day: "numeric",
    });
  const base = rows.map((r) => ({
    id: +r.dataset.id,
    title: r.querySelector("strong").textContent,
    start: parse(r.dataset.start),
    days: +r.dataset.days,
    progress: +r.dataset.progress,
    dependencies: r.dataset.after ? r.dataset.after.split(",").map(Number) : [],
  }));
  if (!base.length) {
    status.textContent = "No tasks.";
    return;
  }
  let tasks = structuredClone(base),
    unit = 1,
    px,
    editing,
    drag;
  const index = new Map(tasks.map((t, i) => [t.id, i]));
  const order = tasks
    .map((_, i) => i)
    .sort((a, b) => tasks[a].start - tasks[b].start);
  const minStart = (t) =>
    Math.max(
      parse("0001-01-01"),
      ...t.dependencies.map((id) => {
        const p = tasks[index.get(id)];
        return p.start + p.days;
      }),
    );
  function draw() {
    const start = Math.min(...tasks.map((t) => t.start)),
      end = Math.max(...tasks.map((t) => t.start + t.days)),
      span = end - start;
    const step = Math.max(unit, Math.ceil(span / 120));
    px = Math.max(
      42 / step,
      ($(".ttl-scroll").clientWidth - $(".ttl-axis b").offsetWidth) / span,
    );
    grid.style.setProperty("--span", px * span + "px");
    grid.style.setProperty("--tick", px * step + "px");
    $(".ttl-summary").textContent =
      iso(start) +
      "  –  " +
      iso(end - 1) +
      "   ·   " +
      span +
      " days   ·   " +
      tasks.filter((t) => t.progress === 100).length +
      " of " +
      tasks.length +
      " complete";
    axis.replaceChildren();
    lines.replaceChildren();
    for (let d = start; d < end; d += step) {
      const label = document.createElement("span");
      label.textContent = step === 1 ? new Date(d * day).getUTCDate() : fmt(d);
      if (step === 1 && [0, 6].includes(new Date(d * day).getUTCDay()))
        label.className = "weekend";
      axis.append(label);
    }
    tasks.forEach((t, i) => {
      const row = rows[i],
        bar = row.querySelector(".ttl-bar"),
        x = (t.start - start) * px;
      row.querySelector("small").textContent =
        fmt(t.start) + " · " + t.days + "d";
      bar.style.left = x + 3 + "px";
      bar.style.width = Math.max(10, t.days * px - 6) + "px";
      bar.style.setProperty("--done", t.progress + "%");
      bar.dataset.state =
        t.progress === 100 ? "complete" : t.progress ? "started" : "planned";
      bar.querySelector("span").textContent = t.progress + "%";
      bar.title =
        t.title +
        " · " +
        iso(t.start) +
        " – " +
        iso(t.start + t.days - 1) +
        " · " +
        t.progress +
        "%";
      bar.setAttribute("aria-label", bar.title);
      for (const dep of t.dependencies) {
        const j = index.get(dep),
          p = tasks[j],
          from = (p.start - start + p.days) * px - 11,
          y = j * 62 + 31,
          v = i * 62 + 31,
          sign = Math.sign(v - y);
        const line = document.createElementNS(
          "http://www.w3.org/2000/svg",
          "path",
        );
        line.setAttribute(
          "d",
          `M${from} ${y} v${sign * 31} H${x - 6} V${v} h8 m-4 -4 l4 4 -4 4`,
        );
        lines.append(line);
      }
    });
  }
  function update(i, changes) {
    const old = structuredClone(tasks);
    if (i === null) tasks = structuredClone(base);
    else {
      Object.assign(tasks[i], changes);
      for (const j of order) {
        const t = tasks[j];
        t.start = Math.max(t.start, minStart(t));
        if (
          !Number.isFinite(t.start) ||
          t.start + t.days - 1 > parse("9999-12-31")
        ) {
          tasks = old;
          status.textContent = "Dates must stay within years 1–9999.";
          return;
        }
      }
    }
    draw();
    const shifted = tasks.filter(
      (t, j) => j !== i && old[j].start !== t.start,
    ).length;
    status.textContent =
      i === null
        ? "Original schedule restored."
        : tasks[i].title +
          " starts " +
          iso(tasks[i].start) +
          ". " +
          shifted +
          " dependent tasks shifted.";
    root.dispatchEvent(
      new CustomEvent("timelinechange", {
        bubbles: true,
        detail: {
          tasks: tasks.map((t) => ({
            ...t,
            dependencies: [...t.dependencies],
            start: iso(t.start),
          })),
        },
      }),
    );
  }
  function edit(i) {
    editing = i;
    const t = tasks[i],
      fields = form.elements;
    $("dialog h2").textContent = t.title;
    $("dialog p").textContent = t.dependencies.length
      ? "After " +
        t.dependencies.map((id) => tasks[index.get(id)].title).join(", ")
      : "No dependencies";
    fields.start.min = iso(minStart(t));
    fields.start.value = iso(t.start);
    fields.days.value = t.days;
    fields.progress.value = t.progress;
    dlg.showModal();
  }
  form.onsubmit = (e) => {
    e.preventDefault();
    const f = form.elements;
    dlg.close();
    update(editing, {
      start: parse(f.start.value),
      days: f.days.valueAsNumber,
      progress: f.progress.valueAsNumber,
    });
  };
  $("[data-cancel]").onclick = () => dlg.close();
  $("[data-reset]").onclick = () => update(null);
  all("[data-zoom]").forEach(
    (b) =>
      (b.onclick = () => {
        unit = b.dataset.zoom === "day" ? 1 : 7;
        all("[data-zoom]").forEach((btn) =>
          btn.setAttribute("aria-pressed", String(btn === b)),
        );
        draw();
      }),
  );
  rows.forEach((row, i) => {
    const bar = row.querySelector(".ttl-bar");
    row.querySelector(".ttl-name").onclick = () => edit(i);
    let suppress = false;
    bar.onclick = (e) => {
      if (!suppress || !e.detail) edit(i);
      suppress = false;
    };
    bar.onkeydown = (e) => {
      if (["ArrowLeft", "ArrowRight"].includes(e.key)) {
        e.preventDefault();
        update(i, {
          start:
            tasks[i].start +
            (e.key === "ArrowRight" ? 1 : -1) * (e.shiftKey ? 7 : 1),
        });
      }
    };
    bar.onpointerdown = (e) => {
      if (e.button !== 0 || !e.isPrimary) return;
      suppress = false;
      drag = { x: e.clientX, id: e.pointerId, delta: 0 };
      bar.setPointerCapture(e.pointerId);
    };
    bar.onpointermove = (e) => {
      if (drag?.id !== e.pointerId) return;
      drag.delta = Math.round((e.clientX - drag.x) / px);
      bar.style.transform = "translateX(" + drag.delta * px + "px)";
    };
    bar.onpointerup = (e) => {
      if (drag?.id !== e.pointerId) return;
      const delta = drag.delta;
      drag = null;
      bar.style.transform = "";
      if (delta) {
        suppress = true;
        update(i, { start: tasks[i].start + delta });
      }
    };
    bar.onpointercancel = () => {
      drag = null;
      bar.style.transform = "";
    };
  });
  new ResizeObserver(draw).observe($(".ttl-scroll"));
  draw();
});
