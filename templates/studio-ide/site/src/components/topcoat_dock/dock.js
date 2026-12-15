document.querySelectorAll(".tdk").forEach((root, index) => {
  const body = root.querySelector(".tdk-body"),
    grip = body.querySelector(".tdk-grip"),
    groups = [...body.children].filter((e) => e.matches(".tdk-group"));
  const tabs = (g) => [...g.firstElementChild.children];
  const active = (g) => tabs(g).find((t) => t.ariaSelected === "true");
  const start = groups.map(tabs),
    panels = new Map(),
    initial = +grip.getAttribute("aria-valuenow");
  const mobile = matchMedia("(max-width:700px)");
  let dragging = null;
  const report = () =>
    root.dispatchEvent(
      new CustomEvent("dockchange", {
        bubbles: true,
        detail: {
          groups: groups.map((g) => tabs(g).map((t) => t.dataset.key)),
          active: groups.map((g) => active(g)?.dataset.key ?? null),
          split: +grip.getAttribute("aria-valuenow"),
        },
      }),
    );
  function show(g, chosen) {
    const list = tabs(g);
    for (const t of list) {
      t.ariaSelected = String(chosen === t);
      t.tabIndex = chosen === t ? 0 : -1;
      panels.get(t).hidden = t !== chosen;
    }
    g.lastElementChild.disabled = !list.length;
    g.lastElementChild.previousElementSibling.hidden = !!list.length;
  }
  function place(t, g, before) {
    if (!t || t === before) return;
    const from = t.parentNode.parentNode;
    g.firstElementChild.insertBefore(t, before || null);
    if (from !== g) {
      g.insertBefore(panels.get(t), g.lastElementChild.previousElementSibling);
      show(from, active(from) || tabs(from)[0]);
    }
    show(g, t);
    t.focus();
    report();
  }
  groups.forEach((g, i) => {
    const contents = [...g.querySelectorAll(":scope > [role=tabpanel]")];
    start[i].forEach((tab, j) => {
      const panel = contents[j],
        id = ["dock", index, i, j].join("-");
      panels.set(tab, panel);
      tab.id = id;
      panel.id = id + "-panel";
      tab.setAttribute("aria-controls", panel.id);
      panel.setAttribute("aria-labelledby", id);
      tab.onclick = () => {
        show(tab.parentNode.parentNode, tab);
        report();
      };
      tab.onkeydown = (e) => {
        const list = tabs(tab.parentNode.parentNode),
          n = list.indexOf(tab);
        const at = {
          Home: 0,
          End: list.length - 1,
          ArrowLeft: (n + list.length - 1) % list.length,
          ArrowRight: (n + 1) % list.length,
        }[e.key];
        if (typeof at === "number") {
          e.preventDefault();
          list[at].focus();
          list[at].click();
        }
      };
      tab.ondragstart = (e) => {
        dragging = tab;
        e.dataTransfer.setData("text/plain", tab.dataset.key);
        e.dataTransfer.effectAllowed = "move";
      };
      tab.ondragend = () => {
        dragging = null;
        groups.forEach((group) => group.classList.remove("over"));
      };
    });
    g.lastElementChild.onclick = () => place(active(g), groups[1 - i]);
    g.ondragover = (e) => {
      if (dragging) {
        e.preventDefault();
        groups.forEach((group) => group.classList.toggle("over", group === g));
      }
    };
    g.ondrop = (e) => {
      if (!dragging) return;
      e.preventDefault();
      const target = e.target.closest("[role=tab]");
      place(
        dragging,
        g,
        target?.parentNode === g.firstElementChild ? target : null,
      );
      dragging = null;
      g.classList.remove("over");
    };
    show(g, start[i][0]);
  });
  function resize(value) {
    value = Math.max(20, Math.min(80, Math.round(value)));
    body.style.setProperty("--split", value + "%");
    grip.setAttribute("aria-valuenow", value);
    report();
  }
  function orientation() {
    grip.setAttribute(
      "aria-orientation",
      mobile.matches ? "horizontal" : "vertical",
    );
  }
  mobile.addEventListener("change", orientation);
  orientation();
  grip.onpointerdown = (e) => grip.setPointerCapture(e.pointerId);
  grip.onpointermove = (e) => {
    if (grip.hasPointerCapture(e.pointerId)) {
      const b = body.getBoundingClientRect();
      resize(
        100 *
          (mobile.matches
            ? (e.clientY - b.top) / b.height
            : (e.clientX - b.left) / b.width),
      );
    }
  };
  grip.onkeydown = (e) => {
    if (["ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown"].includes(e.key)) {
      e.preventDefault();
      resize(
        +grip.getAttribute("aria-valuenow") +
          (["ArrowUp", "ArrowLeft"].includes(e.key) ? -5 : 5),
      );
    }
  };
  root.querySelector(".tdk-top button").onclick = () => {
    groups.forEach((g, i) => {
      for (const t of start[i]) {
        g.firstElementChild.append(t);
        g.insertBefore(
          panels.get(t),
          g.lastElementChild.previousElementSibling,
        );
      }
    });
    groups.forEach((g, i) => show(g, start[i][0]));
    resize(initial);
  };
});
