(() => {
  const $ = (s) => document.querySelector(s),
    all = (s) => [...document.querySelectorAll(s)],
    fire = (el, type, detail) =>
      el.dispatchEvent(new CustomEvent(type, { detail }));
  const thread = $(".tb-comments"),
    presence = $(".tb-presence"),
    board = $(".tkb"),
    feed = $(".tb-activity"),
    inbox = $(".tn"),
    stage = $("#stage"),
    lanes = all(".tkb-lane"),
    dialog = $(".tkb dialog"),
    form = $(".tkb form"),
    fields = form.elements;
  const cards = new Map(),
    updates = new Map(),
    events = new Map();
  let selected = "21",
    dragging = null;
  const user = () => presence.latest.name,
    uid = () => crypto.randomUUID(),
    status = (s) => ($("#state").textContent = s);
  const refreshUser = () => (thread.dataset.author = user());
  refreshUser();
  const tab = (name) => {
    for (const button of all("#workspace nav button")) {
      const id = button.getAttribute("aria-controls");
      button.setAttribute("aria-pressed", String(name === id));
      document.getElementById(id).hidden = name !== id;
    }
  };
  for (const b of all("#workspace nav button"))
    b.onclick = () => tab(b.getAttribute("aria-controls"));
  function count() {
    const n = $(".tn h2 span").textContent;
    $("#count").textContent = n === "0" ? "" : n;
  }
  new MutationObserver(count).observe($(".tn h2 span"), { childList: true });
  count();
  function details() {
    const card = cards.get(selected);
    $("#subject").textContent = card.querySelector("strong").textContent;
    stage.selectedIndex = lanes.indexOf(card.closest(".tkb-lane"));
    for (const [key, c] of cards)
      c.setAttribute("aria-pressed", String(key === selected));
    for (const lane of lanes)
      lane.querySelector("h2 span").textContent =
        lane.querySelectorAll(".tkb-card").length;
  }
  function select(card) {
    selected = card.dataset.id;
    details();
    fire(thread, "commentselect", selected);
    tab("discussion");
    if (innerWidth < 930) $("aside").scrollIntoView({ block: "start" });
  }
  function attach(card) {
    cards.set(card.dataset.id, card);
    const label = card.querySelector(".tkb-tag").textContent;
    card.style.setProperty(
      "--tag",
      {
        Photo: "#844098",
        Design: "#176288",
        Editorial: "#086852",
        Production: "#954513",
      }[label] || "#42596d",
    );
    card.onclick = () => select(card);
    card.ondragstart = (e) => {
      dragging = card;
      e.dataTransfer.setData("text/plain", card.dataset.id);
    };
    card.ondragend = () => {
      dragging = null;
      lanes.forEach((l) => l.classList.remove("over"));
    };
    card.onkeydown = (e) => {
      if (!e.altKey || !["ArrowLeft", "ArrowRight"].includes(e.key)) return;
      e.preventDefault();
      move(
        card,
        lanes.indexOf(card.closest(".tkb-lane")) +
          (e.key === "ArrowLeft" ? -1 : 1),
      );
      card.focus();
    };
  }
  all(".tkb-card").forEach(attach);
  details();
  const model = $(".tkb-card").cloneNode(true);
  function place(op) {
    const old = updates.get(op.anchor);
    if (
      old &&
      (old.time > op.time || (old.time === op.time && old.id >= op.id))
    )
      return;
    updates.set(op.anchor, op);
    let card = cards.get(op.anchor);
    if (!card) {
      card = model.cloneNode(true);
      card.dataset.id = op.anchor;
      card.querySelector("small").textContent = "#" + op.anchor.slice(0, 5);
      card.querySelector("strong").textContent = op.title;
      card.querySelector(".tkb-tag").textContent = op.tag;
      card.querySelector(".tkb-meta span").textContent = op.owner;
      attach(card);
    }
    lanes[op.lane].querySelector(".tkb-list").append(card);
    details();
  }
  function apply(op, remote = false) {
    if (events.has(op.id)) return;
    events.set(op.id, op);
    const task = op.kind === "move" || op.kind === "create";
    if (task) place(op);
    else if (remote) fire(thread, "commentapply", op);
    const action =
      { move: "Moved", create: "Created", post: "Commented", react: "Reacted" }[
        op.kind
      ] || (op.value ? "Resolved" : "Reopened");
    const subject =
      cards.get(op.anchor)?.querySelector("strong").textContent ||
      "Task " + op.anchor.slice(0, 5);
    const target =
      subject +
      (op.kind === "move" ? " to " + lanes[op.lane].dataset.name : "");
    fire(feed, "activityadd", {
      id: op.id,
      actor: op.author,
      action,
      target,
      time: op.time,
    });
    const mentions =
      op.kind === "post" &&
      op.text
        .split(/[\s,.!?]+/)
        .some((s) => s.toLowerCase() === "@" + user().toLowerCase());
    if (remote || mentions)
      fire(inbox, "notify", {
        id: op.id,
        title: op.author + (mentions ? " mentioned you" : " · " + action),
        message: subject,
        kind: "info",
      });
    if (!remote && presence.latest.online) schedule();
  }
  function move(card, lane) {
    if (!lanes[lane] || lanes[lane].contains(card)) return;
    apply({
      kind: "move",
      id: uid(),
      anchor: card.dataset.id,
      time: Date.now(),
      author: user(),
      lane,
      title: card.querySelector("strong").textContent,
      owner: card.querySelector(".tkb-meta span").textContent,
      tag: card.querySelector(".tkb-tag").textContent,
    });
  }
  stage.onchange = () => move(cards.get(selected), stage.selectedIndex);
  $(".tkb [role=status]").textContent =
    "Select a card to discuss it. Drag between columns or use Alt + Left or Right.";
  $(".tkb [data-delete]").hidden = true;
  $(".tkb dialog h2").textContent = "New card";
  function create(i) {
    form.reset();
    fields.lane.selectedIndex = i;
    fields.owner.value = user();
    dialog.showModal();
  }
  $(".tkb [data-create]").onclick = () => create(0);
  $(".tkb [data-close]").onclick = () => dialog.close();
  lanes.forEach((lane, i) => {
    lane.querySelector("[data-add]").onclick = () => create(i);
    lane.ondragover = (e) => {
      if (dragging) {
        e.preventDefault();
        lane.classList.add("over");
      }
    };
    lane.ondragleave = () => lane.classList.remove("over");
    lane.ondrop = (e) => {
      e.preventDefault();
      lane.classList.remove("over");
      if (dragging) move(dragging, i);
    };
  });
  form.onsubmit = (e) => {
    e.preventDefault();
    const anchor = uid();
    apply({
      kind: "create",
      anchor,
      id: uid(),
      time: Date.now(),
      author: user(),
      lane: fields.lane.selectedIndex,
      title: fields.namedItem("title").value.trim(),
      tag: fields.tag.value.trim() || "Editorial",
      owner: fields.owner.value.trim() || user(),
    });
    dialog.close();
    select(cards.get(anchor));
  };
  thread.addEventListener("commentchange", (e) => apply(e.detail));
  $(".tb-comments textarea").onfocus = () =>
    fire(presence, "presenceedit", true);
  $(".tb-comments textarea").onblur = () =>
    fire(presence, "presenceedit", false);

  // A random URL fragment opts the session into sharing. Never send draft text.
  const invite = $("#invite"),
    link = $("#link");
  let room = /^[a-f0-9-]{36}$/.test(location.hash.slice(1))
      ? location.hash.slice(1)
      : "",
    known = new Set(),
    others = new Map(),
    running = false,
    timer,
    joined = false;
  function schedule(delay = 80) {
    if (!room || running) return;
    clearTimeout(timer);
    timer = setTimeout(sync, delay);
  }
  function reveal() {
    link.value = location.href;
    link.hidden = false;
    invite.textContent = "Copy link";
  }
  invite.onclick = async () => {
    if (!room) {
      room = uid();
      history.replaceState(null, "", "#" + room);
      schedule();
    }
    reveal();
    try {
      await navigator.clipboard.writeText(link.value);
      invite.textContent = "Copied";
      setTimeout(() => (invite.textContent = "Copy link"), 1500);
    } catch {
      link.select();
    }
  };
  presence.addEventListener("presencechange", () => {
    refreshUser();
    if (!presence.latest.online || !joined) schedule();
  });
  async function sync() {
    if (running || !room) return;
    running = true;
    let delay = 1300;
    try {
      const send = !presence.latest.online
        ? []
        : [...events.values()].filter((e) => !known.has(e.id)).slice(0, 10);
      const peer = presence.latest;
      const res = await fetch("/relay/sync", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          room,
          peer,
          send,
          known: [...events.keys()].slice(0, 200),
        }),
        signal: AbortSignal.timeout(8000),
      });
      if (!res.ok) throw Error();
      const result = await res.json();
      if (result.error) {
        status(result.error);
        delay = 5000;
        return;
      }
      known = new Set(result.known);
      for (const op of result.events.sort(
        (a, b) => a.time - b.time || a.id.localeCompare(b.id),
      ))
        apply(op, true);
      const next = new Map(result.peers.map((p) => [p.id, p]));
      for (const [id, p] of others)
        if (!next.has(id))
          fire(presence, "presenceapply", { ...p, online: false });
      for (const p of next.values()) fire(presence, "presenceapply", p);
      others = next;
      joined = peer.online;
      if (events.size > 200) {
        status("Room limit reached. Further edits are local.");
        delay = 5000;
      } else if (!peer.online) status("Offline");
      else if ([...events.keys()].some((k) => !known.has(k))) {
        status("Syncing");
        delay = 80;
      } else {
        status("Shared · temporary");
        delay = next.size > 1 ? 550 : 1500;
      }
    } catch {
      status("Disconnected · retrying");
      delay = 3500;
    } finally {
      running = false;
      if (presence.latest.online || joined) schedule(delay);
    }
  }
  if (room) {
    reveal();
    schedule();
  }
})();
