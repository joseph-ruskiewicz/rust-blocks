for (const root of document.querySelectorAll(".ttour")) {
  const start = root.querySelector(".ttour-start"),
    dialog = root.querySelector("dialog"),
    card = dialog.querySelector(".ttour-card"),
    ring = dialog.querySelector(".ttour-focus"),
    status = root.querySelector(".ttour-status");
  const [skip, back, next] = dialog.querySelectorAll("button");
  let steps = [],
    i = 0;
  const emit = (state) =>
    root.dispatchEvent(
      new CustomEvent("tourchange", {
        bubbles: true,
        detail: { state, index: i, target: steps[i].id },
      }),
    );
  function position() {
    if (!dialog.open) return;
    const target = steps[i].el;
    if (!target.isConnected || !target.getClientRects().length) {
      stop("skipped");
      return;
    }
    const b = target.getBoundingClientRect(),
      w = card.offsetWidth,
      h = card.offsetHeight;
    Object.assign(ring.style, {
      left: b.left - 4 + "px",
      top: b.top - 4 + "px",
      width: b.width + 8 + "px",
      height: b.height + 8 + "px",
    });
    let x = b.left + (b.width - w) / 2,
      y = b.bottom + 20;
    if (b.right + w + 32 <= innerWidth) {
      x = b.right + 20;
      y = b.top;
    } else if (b.left > w + 32) {
      x = b.left - w - 20;
      y = b.top;
    } else if (y + h + 12 > innerHeight) y = b.top - h - 20;
    card.style.left = Math.max(12, Math.min(innerWidth - w - 12, x)) + "px";
    card.style.top = Math.max(12, Math.min(innerHeight - h - 12, y)) + "px";
  }
  function show(n) {
    i = n;
    const step = steps[i];
    card.querySelector("small").textContent =
      "STEP " + (i + 1) + " OF " + steps.length;
    card.querySelector("h2").textContent = step.title;
    card.querySelector("p").textContent = step.text;
    back.disabled = !i;
    next.textContent = i === steps.length - 1 ? "Finish" : "Next";
    step.el.scrollIntoView({ block: "center", behavior: "instant" });
    position();
    if (dialog.open) {
      next.focus({ preventScroll: true });
      emit("step");
    }
  }
  function stop(state) {
    if (!dialog.open) return;
    dialog.close();
    window.removeEventListener("scroll", position, true);
    window.removeEventListener("resize", position);
    start.focus({ preventScroll: true });
    emit(state);
  }
  start.onclick = () => {
    steps = Array.from(root.querySelectorAll("li"), (li) => ({
      id: li.dataset.target,
      el: document.getElementById(li.dataset.target),
      title: li.firstElementChild.textContent,
      text: li.lastElementChild.textContent,
    })).filter(
      (s) =>
        s.el?.getClientRects().length &&
        getComputedStyle(s.el).visibility !== "hidden",
    );
    status.textContent = steps.length ? "" : "No visible steps.";
    if (!steps.length) return;
    dialog.showModal();
    window.addEventListener("scroll", position, true);
    window.addEventListener("resize", position);
    show(0);
  };
  skip.onclick = () => stop("skipped");
  back.onclick = () => {
    if (i) show(i - 1);
  };
  next.onclick = () =>
    i + 1 === steps.length ? stop("finished") : show(i + 1);
  dialog.oncancel = (e) => {
    e.preventDefault();
    stop("skipped");
  };
  dialog.onkeydown = (e) => {
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      e.preventDefault();
      (e.key === "ArrowRight" ? next : back).click();
    }
  };
}
