document.querySelectorAll(".tly").forEach((root) => {
  const work = root.querySelector(".tly-work"),
    initial = [...work.children],
    weights = initial.map((p) => +p.dataset.weight),
    hidden = initial.map((p) => p.hidden),
    switches = [...root.querySelectorAll("[data-switch]")];
  // Preserve proportions and give small integer ratios enough resolution for dragging.
  const scale = Math.max(
    1,
    Math.floor(10000 / weights.reduce((sum, n) => sum + n, 0)),
  );
  initial.forEach((panel, i) => {
    weights[i] *= scale;
    panel.dataset.weight = weights[i];
  });
  const visible = () => panels.filter((p) => !p.hidden);
  let panels = initial.slice(),
    drag;
  function notify() {
    root.dispatchEvent(
      new CustomEvent("layoutchange", {
        bubbles: true,
        detail: {
          panels: panels.map((p) => ({
            id: p.dataset.id,
            weight: +p.dataset.weight,
            collapsed: p.hidden,
          })),
        },
      }),
    );
  }
  function divider(a, b) {
    const bar = document.createElement("div");
    bar.className = "tly-divider";
    bar.tabIndex = 0;
    bar.setAttribute("role", "separator");
    bar.setAttribute(
      "aria-label",
      "Resize " + a.querySelector("strong").textContent,
    );
    const vertical = () => getComputedStyle(work).flexDirection === "column";
    function aria() {
      bar.setAttribute(
        "aria-orientation",
        vertical() ? "horizontal" : "vertical",
      );
      bar.setAttribute(
        "aria-valuenow",
        Math.round(
          (+a.dataset.weight * 100) / (+a.dataset.weight + +b.dataset.weight),
        ),
      );
    }
    bar.update = aria;
    let start;
    const coord = (e) => (vertical() ? e.clientY : e.clientX);
    function resize(
      delta,
      first = +a.dataset.weight,
      total = first + +b.dataset.weight,
    ) {
      const limit = Math.max(1, Math.ceil(total * 0.12), total - 65535);
      const n = Math.max(
        limit,
        Math.min(total - limit, Math.round(first + delta)),
      );
      a.dataset.weight = n;
      b.dataset.weight = total - n;
      a.style.flexGrow = n;
      b.style.flexGrow = total - n;
      work.querySelectorAll(".tly-divider").forEach((el) => el.update());
    }
    bar.onpointerdown = (e) => {
      if (e.button !== 0) return;
      const size = vertical() ? "offsetHeight" : "offsetWidth";
      start = {
        coord: coord(e),
        first: +a.dataset.weight,
        total: +a.dataset.weight + +b.dataset.weight,
        size: a[size] + b[size],
      };
      bar.setPointerCapture(e.pointerId);
    };
    bar.onpointermove = (e) => {
      if (start)
        resize(
          ((coord(e) - start.coord) * start.total) / start.size,
          start.first,
          start.total,
        );
    };
    bar.onlostpointercapture = () => {
      if (start) notify();
      start = null;
    };
    bar.onkeydown = (e) => {
      const dir = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[
        e.key
      ];
      if (!dir) return;
      e.preventDefault();
      resize(
        dir *
          Math.max(
            1,
            Math.round((+a.dataset.weight + +b.dataset.weight) * 0.04),
          ),
      );
      notify();
    };
    return bar;
  }
  function draw() {
    work.querySelectorAll(".tly-divider").forEach((d) => d.remove());
    const shown = visible();
    panels.forEach((p) => {
      const i = shown.indexOf(p);
      work.append(p);
      p.style.flexGrow = p.dataset.weight;
      p.querySelector("[data-prev]").disabled = i <= 0;
      p.querySelector("[data-next]").disabled = i === shown.length - 1;
      p.querySelector("[data-hide]").disabled = shown.length === 1;
      if (i >= 0 && i < shown.length - 1) work.append(divider(p, shown[i + 1]));
    });
    switches.forEach((b, i) => {
      b.setAttribute("aria-pressed", String(!initial[i].hidden));
      b.disabled = !initial[i].hidden && shown.length === 1;
    });
    work.querySelectorAll(".tly-divider").forEach((el) => el.update());
  }
  function move(p, target) {
    if (!target || target === p) return;
    const to = panels.indexOf(target);
    panels.splice(panels.indexOf(p), 1);
    panels.splice(to, 0, p);
    draw();
    notify();
  }
  root.addEventListener("click", (e) => {
    const b = e.target.closest(".tly-tools button,.tly-handle button");
    if (!b || !root.contains(b)) return;
    const p = b.closest(".tly-panel");
    if (b.hasAttribute("data-reset")) {
      panels = initial.slice();
      panels.forEach((p, i) => {
        p.hidden = hidden[i];
        p.dataset.weight = weights[i];
      });
    } else if (b.hasAttribute("data-switch") || b.hasAttribute("data-hide")) {
      const item = p || initial[switches.indexOf(b)];
      if (!item.hidden && visible().length === 1) return;
      item.hidden = !item.hidden;
      switches[initial.indexOf(item)].focus();
    } else {
      const shown = visible();
      move(p, shown[shown.indexOf(p) + (b.hasAttribute("data-prev") ? -1 : 1)]);
      if (b.disabled)
        p.querySelector(
          b.hasAttribute("data-prev") ? "[data-next]" : "[data-prev]",
        ).focus();
      else b.focus();
      return;
    }
    draw();
    notify();
  });
  work.ondragstart = (e) => {
    const handle = e.target.closest(".tly-handle");
    if (handle) {
      drag = handle.parentElement;
      e.dataTransfer.setData("text/plain", drag.dataset.id);
    }
  };
  work.ondragover = (e) => {
    if (drag) e.preventDefault();
  };
  work.ondrop = (e) => {
    if (drag) {
      e.preventDefault();
      move(drag, e.target.closest(".tly-panel"));
      drag = null;
    }
  };
  work.ondragend = () => (drag = null);
  draw();
  new ResizeObserver(() =>
    work.querySelectorAll(".tly-divider").forEach((el) => el.update()),
  ).observe(work);
});
