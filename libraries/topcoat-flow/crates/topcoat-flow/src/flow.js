(() => {
  function init(root) {
    if (root.hasAttribute("data-ready")) return;
    const $ = (selector) => root.querySelector(selector);
    const stage = $(".tf-stage"),
      world = $(".tf-world"),
      links = $(".tf-links"),
      map = $(".tf-map"),
      message = $(".tf-status");
    const hint = message.textContent,
      editable = root.dataset.readonly !== "true";
    const nodes = new Map(
      [...root.querySelectorAll(".tf-node")].map((n) => [n.dataset.id, n]),
    );
    const edges = () => Array.from(links.children);
    const svg = (tag) =>
      document.createElementNS("http://www.w3.org/2000/svg", tag);
    let scale = 1,
      x = 0,
      y = 0,
      selected,
      pending,
      drag,
      serial = 0,
      run = 0;
    const title = (n) => n.querySelector("strong").textContent;
    const position = (n, a, b) => {
      n.style.left = Math.round(a) + "px";
      n.style.top = Math.round(b) + "px";
    };
    function wire(edge) {
      const a = nodes.get(edge.dataset.from),
        b = nodes.get(edge.dataset.to);
      const u = a.offsetLeft + 204,
        v = a.offsetTop + 42,
        w = b.offsetLeft,
        z = b.offsetTop + 42,
        k = Math.max(48, Math.floor(Math.abs(w - u) / 2));
      edge.setAttribute(
        "d",
        `M${u} ${v} C${u + k} ${v} ${w - k} ${z} ${w} ${z}`,
      );
      edge.setAttribute("aria-label", title(a) + " to " + title(b));
    }
    function bounds() {
      let l = Infinity,
        t = Infinity,
        r = -Infinity,
        b = -Infinity;
      for (const n of nodes.values()) {
        l = Math.min(l, n.offsetLeft);
        t = Math.min(t, n.offsetTop);
        r = Math.max(r, n.offsetLeft + 204);
        b = Math.max(b, n.offsetTop + 84);
      }
      return nodes.size ? [l, t, r, b] : [0, 0, 204, 84];
    }
    function minimap() {
      if (!map.clientWidth) return;
      const [l, t, r, b] = bounds();
      map.setAttribute(
        "viewBox",
        [l - 60, t - 60, r - l + 120, b - t + 120].join(" "),
      );
      map.replaceChildren();
      function rect(left, top, width, height, fill) {
        const item = svg("rect");
        for (const [name, value] of Object.entries({
          x: left,
          y: top,
          width,
          height,
          fill,
          rx: 14,
        }))
          item.setAttribute(name, value);
        map.append(item);
        return item;
      }
      for (const n of nodes.values())
        rect(
          n.offsetLeft,
          n.offsetTop,
          204,
          84,
          n === selected ? "#008265" : "#94aaa5",
        );
      const viewport = rect(
        -x / scale,
        -y / scale,
        stage.clientWidth / scale,
        stage.clientHeight / scale,
        "#00826512",
      );
      viewport.setAttribute("stroke", "#008265");
      viewport.setAttribute("stroke-width", 9);
    }
    function camera() {
      world.style.transform = `translate(${x}px,${y}px) scale(${scale})`;
      stage.style.backgroundPosition = x + "px " + y + "px";
      stage.style.backgroundSize = 19 * scale + "px " + 19 * scale + "px";
      $("output").textContent = Math.round(scale * 100) + "%";
      minimap();
    }
    function fit(initial = false) {
      const [l, t, r, b] = bounds(),
        w = stage.clientWidth,
        h = stage.clientHeight - 42;
      scale = Math.max(
        0.01,
        Math.min(1, (w - 54) / (r - l), (h - 52) / (b - t)),
      );
      if (initial && scale < 0.7) {
        scale = 0.85;
        x = 28 - l * scale;
      } else {
        x = (w - scale * (l + r)) / 2;
      }
      y = (h - scale * (t + b)) / 2;
      camera();
    }
    function zoom(f, u = stage.clientWidth / 2, v = stage.clientHeight / 2) {
      const s = Math.max(0.15, Math.min(2.5, scale * f));
      x = u - ((u - x) * s) / scale;
      y = v - ((v - y) * s) / scale;
      scale = s;
      camera();
    }
    map.onclick = (e) => {
      const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(
        map.getScreenCTM().inverse(),
      );
      x = stage.clientWidth / 2 - p.x * scale;
      y = stage.clientHeight / 2 - p.y * scale;
      camera();
    };
    stage.addEventListener(
      "wheel",
      (e) => {
        e.preventDefault();
        const box = stage.getBoundingClientRect();
        zoom(
          Math.exp(-e.deltaY * 0.002),
          e.clientX - box.left,
          e.clientY - box.top,
        );
      },
      { passive: false },
    );
    // Each column waits until every incoming dependency has been placed.
    function layers() {
      const remaining = new Set(nodes.keys()),
        result = [];
      const all = edges();
      while (remaining.size) {
        const waiting = new Set(
          all
            .filter((e) => remaining.has(e.dataset.from))
            .map((e) => e.dataset.to),
        );
        const ready = Array.from(remaining).filter((id) => !waiting.has(id));
        if (!ready.length) return null;
        result.push(ready);
        for (const id of ready) remaining.delete(id);
      }
      return result;
    }
    function select(item) {
      selected?.classList.remove("picked");
      selected = item;
      item?.classList.add("picked");
      pending?.querySelector(".tf-out").classList.remove("pending");
      pending = null;
      if (editable) $('[data-action="delete"]').disabled = !item;
      message.textContent = item
        ? (item.dataset.id ? title(item) : item.getAttribute("aria-label")) +
          " selected"
        : hint;
      minimap();
    }
    function status(n, value) {
      n.dataset.status = value;
      const dot = n.querySelector(".tf-dot");
      dot.title = value;
      dot.firstElementChild.textContent = value;
    }
    function clearRun() {
      run++;
      for (const n of nodes.values()) status(n, "Idle");
      edges().forEach((e) => e.classList.remove("active"));
    }
    function change(structure = false) {
      if (structure) clearRun();
      edges().forEach(wire);
      minimap();
      $(".tf-count").textContent =
        nodes.size + " steps · " + links.children.length + " links";
      root.dispatchEvent(
        new CustomEvent("flowchange", {
          bubbles: true,
          detail: {
            nodes: Array.from(nodes, ([id, n]) => ({
              id,
              title: title(n),
              detail: n.querySelector("small").textContent,
              x: n.offsetLeft,
              y: n.offsetTop,
              status: n.dataset.status,
            })),
            edges: edges().map((e) => ({
              from: e.dataset.from,
              to: e.dataset.to,
            })),
          },
        }),
      );
    }
    function remove() {
      if (!editable || !selected) return;
      const id = selected.dataset.id;
      if (id) {
        nodes.delete(id);
        for (const edge of edges())
          if (edge.dataset.from === id || edge.dataset.to === id) edge.remove();
      }
      selected.remove();
      select(null);
      change(true);
      message.textContent = "Removed " + (id ? "step" : "link");
    }
    function add() {
      const name = window.prompt("Step name", "New step")?.trim();
      if (!name) return;
      let id;
      do {
        id = "step-" + ++serial;
      } while (nodes.has(id));
      const n = document.createElement("div");
      n.className = "tf-node";
      n.dataset.id = id;
      n.innerHTML =
        '<button type="button" class="tf-in"></button><button type="button" class="tf-body"><span class="tf-icon" aria-hidden="true">◇</span><span class="tf-copy"><strong></strong><small>Custom step</small></span><span class="tf-dot"><span></span></span></button><button type="button" class="tf-out"></button>';
      n.querySelector("strong").textContent = name;
      n.querySelector(".tf-in").setAttribute(
        "aria-label",
        "Connect to " + name,
      );
      n.querySelector(".tf-out").setAttribute(
        "aria-label",
        "Connect from " + name,
      );
      let a = (stage.clientWidth / 2 - x) / scale - 102,
        b = (stage.clientHeight / 2 - y) / scale - 42;
      while (
        Array.from(nodes.values()).some(
          (other) =>
            Math.abs(other.offsetLeft - a) < 228 &&
            Math.abs(other.offsetTop - b) < 100,
        )
      )
        b += 112;
      position(n, a, b);
      world.append(n);
      nodes.set(id, n);
      select(n);
      change(true);
      fit();
    }
    function connect(n) {
      if (!pending) {
        message.textContent = "Choose a right port first.";
        return;
      }
      const from = pending.dataset.id,
        to = n.dataset.id;
      select(null);
      if (edges().some((e) => e.dataset.from === from && e.dataset.to === to)) {
        message.textContent = "That link already exists.";
        return;
      }
      const edge = svg("path");
      edge.dataset.from = from;
      edge.dataset.to = to;
      edge.setAttribute("tabindex", 0);
      edge.setAttribute("role", "button");
      links.append(edge);
      if (!layers()) {
        edge.remove();
        message.textContent = "That link would create a cycle.";
        return;
      }
      change(true);
      select(edge);
      message.textContent = "Connected " + edge.getAttribute("aria-label");
    }
    root.addEventListener("click", (e) => {
      const action = e.target.closest("[data-action]")?.dataset.action;
      if (action === "fit") fit();
      if (action === "in") zoom(1.2);
      if (action === "out") zoom(1 / 1.2);
      if (!editable) return;
      if (action === "delete") remove();
      if (action === "add") add();
      if (action === "layout") {
        const columns = layers(),
          height = Math.max(0, ...columns.map((c) => c.length));
        columns.forEach((col, i) =>
          col.forEach((id, j) =>
            position(
              nodes.get(id),
              284 * i,
              148 * j + 74 * (height - col.length),
            ),
          ),
        );
        fit();
        change();
      }
      const n = e.target.closest(".tf-node");
      if (e.target.matches(".tf-out")) {
        select(n);
        pending = n;
        e.target.classList.add("pending");
        message.textContent = "Choose a left port to connect from " + title(n);
      } else if (e.target.matches(".tf-in")) connect(n);
    });
    stage.onpointerdown = (e) => {
      if (e.button !== 0 || drag || e.target.closest(".tf-in,.tf-out")) return;
      const n = e.target.closest(".tf-node"),
        edge = e.target.closest(".tf-links path");
      select(n || edge);
      if (edge) return;
      const moving = editable && n;
      drag = {
        id: e.pointerId,
        n: moving,
        u: e.clientX,
        v: e.clientY,
        a: moving ? n.offsetLeft : x,
        b: moving ? n.offsetTop : y,
      };
      stage.setPointerCapture(e.pointerId);
    };
    stage.onpointermove = (e) => {
      if (drag?.id !== e.pointerId) return;
      const { u, v, a, b, n } = drag,
        dx = e.clientX - u,
        dy = e.clientY - v;
      if (n) {
        position(n, a + dx / scale, b + dy / scale);
        edges().forEach(wire);
        minimap();
        drag.changed = true;
      } else {
        x = a + dx;
        y = b + dy;
        camera();
      }
    };
    stage.onlostpointercapture = () => {
      if (drag?.changed) change();
      drag = null;
    };
    root.addEventListener("keydown", (e) => {
      if (e.key === "Escape") select(null);
      if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault();
        remove();
      }
      const n = e.target.closest(".tf-node"),
        edge = e.target.closest(".tf-links path");
      if ((e.key === "Enter" || e.key === " ") && edge) {
        e.preventDefault();
        select(edge);
      }
      if (!n || !editable || !e.target.closest(".tf-body")) return;
      const delta = {
        ArrowUp: [0, -1],
        ArrowDown: [0, 1],
        ArrowRight: [1, 0],
        ArrowLeft: [-1, 0],
      }[e.key];
      if (delta) {
        e.preventDefault();
        select(n);
        position(n, n.offsetLeft + delta[0] * 8, n.offsetTop + delta[1] * 8);
        change();
      }
      if (e.key === "Enter" || e.key === " ") select(n);
    });
    stage.onfocusin = (e) => {
      if (!e.target.matches(":focus-visible")) return;
      const a = e.target.getBoundingClientRect(),
        b = stage.getBoundingClientRect();
      if (
        a.left < b.left ||
        a.right > b.right ||
        a.top < b.top ||
        a.bottom > b.bottom
      ) {
        x += (b.left + b.right - a.left - a.right) / 2;
        y += (b.top + b.bottom - a.top - a.bottom) / 2;
        camera();
      }
    };
    root.addEventListener("flowrun", async () => {
      clearRun();
      const token = run;
      if (!nodes.size) {
        message.textContent = "Add a step first.";
        return;
      }
      for (const col of layers()) {
        message.textContent =
          "Simulating " + col.map((id) => title(nodes.get(id))).join(", ");
        col.forEach((id) => status(nodes.get(id), "Running"));
        await new Promise((resolve) => setTimeout(resolve, 700));
        if (token !== run) return;
        col.forEach((id) => status(nodes.get(id), "Complete"));
        edges()
          .filter((e) => col.includes(e.dataset.from))
          .forEach((e) => e.classList.add("active"));
      }
      message.textContent =
        "Simulation complete. All " + nodes.size + " steps passed.";
    });
    root.dataset.ready = "";
    new ResizeObserver(() => fit(true)).observe(stage);
    new ResizeObserver(() =>
      root.style.setProperty("--footer", message.offsetHeight + "px"),
    ).observe(message);
    fit(true);
  }
  document.querySelectorAll("[data-flow]").forEach(init);
})();
