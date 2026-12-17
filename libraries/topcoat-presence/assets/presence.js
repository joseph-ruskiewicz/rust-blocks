document.querySelectorAll(".tb-presence").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const id = crypto.randomUUID(),
    field = $(".tools input"),
    leave = $("[data-leave]"),
    faces = $(".faces"),
    surface = document.getElementById(root.dataset.surface) || $(".surface"),
    peers = new Map(),
    room = $(".tools").dataset.room;
  const channel =
    !root.hasAttribute("data-remote") && typeof BroadcastChannel !== "undefined"
      ? new BroadcastChannel("tb-presence:" + room)
      : null;
  let online = true,
    x = null,
    y = null,
    editing = false,
    last = 0;
  field.value = field.value || "Guest " + id.slice(0, 4);
  root.dataset.peer = id;
  const name = () => field.value.trim() || "Guest " + id.slice(0, 4);
  function render() {
    faces.replaceChildren();
    const editors = [];
    const show = (key, label, busy) => {
      const face = el(faces, "span", label.slice(0, 2).toUpperCase());
      face.style.backgroundColor = color(key);
      face.title = label;
      face.setAttribute("aria-label", label);
      if (busy) editors.push(label);
    };
    if (online) show(id, name(), editing);
    for (const [key, p] of peers) show(key, p.name, p.editing);
    $("output").textContent = online ? peers.size + 1 + " online" : "Offline";
    $(".editing").textContent = editors.length
      ? editors.join(", ") +
        (editors.length === 1 ? " is" : " are") +
        " editing"
      : "";
  }
  const color = (k) =>
    ["#175b87", "#a73d48", "#7055ad", "#08745c", "#92550d"][
      k.charCodeAt(0) % 5
    ];
  function remove(key) {
    peers.get(key)?.cursor?.remove();
    peers.delete(key);
    render();
  }
  function receive(p) {
    if (
      !online ||
      !p ||
      typeof p.id !== "string" ||
      !p.id ||
      p.id === id ||
      typeof p.name !== "string" ||
      p.name.length > 25
    )
      return;
    if (!p.online) {
      remove(p.id);
      return;
    }
    const old = peers.get(p.id);
    if (!old && peers.size >= 48) return;
    const cursor = old?.cursor || el(surface, "div");
    cursor.className = "tb-peer";
    cursor.textContent = p.name;
    cursor.style.backgroundColor = color(p.id);
    cursor.hidden = ![p.x, p.y].every(
      (v) => Number.isFinite(v) && v >= 0 && v <= 1,
    );
    if (!cursor.hidden) {
      cursor.style.left = p.x * 100 + "%";
      cursor.style.top = p.y * 100 + "%";
      cursor.style.transform = p.x > 0.7 ? "translateX(-100%)" : "";
    }
    peers.set(p.id, { ...p, cursor, seen: Date.now() });
    if (!old || old.name !== p.name || old.editing !== p.editing) render();
    if (!old && channel) send();
  }
  function send() {
    const detail = { id, name: name(), online, x, y, editing };
    channel?.postMessage(detail);
    root.dispatchEvent(
      new CustomEvent("presencechange", { bubbles: true, detail }),
    );
  }
  if (channel) channel.onmessage = (e) => receive(e.data);
  root.addEventListener("presenceapply", (e) => receive(e.detail));
  field.oninput = () => {
    render();
    send();
  };
  surface.addEventListener("pointermove", (e) => {
    if (!online) return;
    const b = surface.getBoundingClientRect();
    x = (e.clientX - b.left) / b.width;
    y = (e.clientY - b.top) / b.height;
    if (Date.now() - last > 48) {
      last = Date.now();
      send();
    }
  });
  surface.addEventListener("pointerleave", () => {
    x = y = null;
    if (online) send();
  });
  function edit(v) {
    editing = online && v;
    render();
    send();
  }
  $(".practice input").onfocus = () => edit(true);
  $(".practice input").onblur = () => edit(false);
  root.addEventListener("presenceedit", (e) => edit(!!e.detail));
  function toggle(v) {
    online = v;
    leave.textContent = v ? "Leave" : "Join";
    if (!v) {
      for (const key of peers.keys()) remove(key);
      x = y = null;
      editing = false;
    }
    render();
    send();
  }
  leave.onclick = () => toggle(!online);
  let resume = false;
  window.addEventListener("pagehide", () => {
    resume = online;
    toggle(false);
  });
  window.addEventListener("pageshow", () => {
    if (resume) toggle(true);
  });
  const timer = setInterval(() => {
    if (!root.isConnected) {
      channel?.close();
      clearInterval(timer);
      return;
    }
    for (const [key, p] of peers) if (Date.now() - p.seen >= 12000) remove(key);
    if (online) send();
  }, 2000);
  render();
  send();
});
