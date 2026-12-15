document.querySelectorAll(".tkb").forEach((board) => {
  const lanes = Array.from(board.querySelectorAll(".tkb-lane")),
    dialog = board.querySelector("dialog"),
    form = dialog.querySelector("form"),
    controls = form.elements,
    status = board.querySelector("[role=status]"),
    error = dialog.querySelector("[role=alert]");
  const list = (lane) => lane.querySelector(".tkb-list"),
    cards = (lane) => Array.from(list(lane).children);
  let current,
    dragging,
    serial = 0n;
  function read(card) {
    return {
      id: card.dataset.id,
      label: card.querySelector(".tkb-tag").textContent,
      title: card.querySelector("strong").textContent,
      owner: card.querySelector(".tkb-meta span").textContent,
    };
  }
  function paint(card) {
    const id = BigInt(card.dataset.id);
    if (id > serial) serial = id;
    const text = read(card).label;
    card.style.setProperty(
      "--tag",
      {
        Design: "#8049b0",
        Engineering: "#2358ab",
        QA: "#aa5414",
        Content: "#047365",
      }[text] || "#53616f",
    );
  }
  board.querySelectorAll(".tkb-card").forEach(paint);
  function changed(msg) {
    status.textContent = msg;
    const columns = lanes.map((lane) => {
      const { name, limit } = lane.dataset,
        items = cards(lane).map(read);
      lane.querySelector("h2 span").textContent =
        items.length + (limit ? "/" + limit : "");
      return { name, limit: limit ? Number(limit) : null, cards: items };
    });
    board.dispatchEvent(
      new CustomEvent("boardchange", { bubbles: true, detail: { columns } }),
    );
  }
  function full(lane, card) {
    return (
      lane.dataset.limit !== "" &&
      !lane.contains(card) &&
      cards(lane).length >= Number(lane.dataset.limit)
    );
  }
  function move(card, lane, before) {
    if (full(lane, card)) {
      status.textContent = lane.dataset.name + " is full.";
      return;
    }
    list(lane).insertBefore(card, before || null);
    changed("Moved to " + lane.dataset.name + ".");
    card.focus();
  }
  function open(card, lane) {
    current = card;
    error.textContent = "";
    const data = card ? read(card) : { title: "", label: "", owner: "" };
    controls.namedItem("title").value = data.title;
    controls.tag.value = data.label;
    controls.owner.value = data.owner;
    controls.lane.selectedIndex = lanes.indexOf(lane);
    dialog.querySelector("[data-delete]").hidden = !card;
    dialog.showModal();
    controls.namedItem("title").focus();
  }
  board.onclick = (e) => {
    const card = e.target.closest(".tkb-card");
    if (card) open(card, card.closest(".tkb-lane"));
    if (e.target.matches("[data-add],[data-create]"))
      open(null, e.target.closest(".tkb-lane") || lanes[0]);
    if (e.target.matches("[data-close]")) dialog.close();
    if (e.target.matches("[data-delete]") && current) {
      current.remove();
      dialog.close();
      changed("Card deleted.");
    }
  };
  form.onsubmit = (e) => {
    e.preventDefault();
    const lane = lanes[controls.lane.selectedIndex];
    if (full(lane, current)) {
      error.textContent = "This column is full. Choose another column.";
      return;
    }
    if (!current) {
      current = document.createElement("button");
      current.type = "button";
      current.className = "tkb-card";
      current.draggable = true;
      current.dataset.id = String(++serial);
      current.innerHTML =
        '<span class="tkb-tag"></span><strong></strong><span class="tkb-meta"><small></small><span></span></span>';
      current.querySelector("small").textContent = "#" + serial;
    }
    current.querySelector("strong").textContent = controls
      .namedItem("title")
      .value.trim();
    current.querySelector(".tkb-tag").textContent = controls.tag.value.trim();
    current.querySelector(".tkb-meta span").textContent =
      controls.owner.value.trim();
    if (!lane.contains(current)) list(lane).append(current);
    paint(current);
    dialog.close();
    current.focus();
    changed("Card saved.");
  };
  board.onkeydown = (e) => {
    const card = e.target.closest(".tkb-card");
    if (!card || !e.altKey || !e.key.startsWith("Arrow")) return;
    e.preventDefault();
    const lane = card.closest(".tkb-lane"),
      i = lanes.indexOf(lane);
    if (e.key === "ArrowUp" && card.previousElementSibling)
      move(card, lane, card.previousElementSibling);
    if (e.key === "ArrowDown" && card.nextElementSibling)
      move(card, lane, card.nextElementSibling.nextElementSibling);
    if (e.key === "ArrowLeft" && i > 0) move(card, lanes[i - 1]);
    if (e.key === "ArrowRight" && i < lanes.length - 1)
      move(card, lanes[i + 1]);
  };
  board.ondragstart = (e) => {
    dragging = e.target.closest(".tkb-card");
    if (!dragging) return;
    e.dataTransfer.setData("text/plain", dragging.dataset.id);
    dragging.classList.add("moving");
  };
  function clear() {
    board
      .querySelectorAll(".over,.before")
      .forEach((el) => el.classList.remove("over", "before"));
  }
  function target(lane, y) {
    return cards(lane).find(
      (c) =>
        c !== dragging &&
        y < c.getBoundingClientRect().top + c.offsetHeight / 2,
    );
  }
  board.ondragover = (e) => {
    const lane = e.target.closest(".tkb-lane");
    if (!dragging || !lane) return;
    e.preventDefault();
    clear();
    lane.classList.add("over");
    target(lane, e.clientY)?.classList.add("before");
  };
  board.ondrop = (e) => {
    const lane = e.target.closest(".tkb-lane");
    if (!dragging || !lane) return;
    e.preventDefault();
    move(dragging, lane, target(lane, e.clientY));
  };
  board.ondragend = () => {
    clear();
    dragging?.classList.remove("moving");
    dragging = null;
  };
});
