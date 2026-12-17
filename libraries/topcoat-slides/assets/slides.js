document.querySelectorAll(".tb-slides").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const slides = [...root.querySelectorAll(".stage article")],
    prev = $("[data-prev]"),
    next = $("[data-next]"),
    notes = $("[data-notes]"),
    full = $("[data-full]");
  let index = 0,
    visible = false;
  function draw() {
    prev.disabled = index === 0;
    next.disabled = index >= slides.length - 1;
    notes.disabled = !slides.length || !!document.fullscreenElement;
    notes.setAttribute("aria-pressed", String(visible));
    $("strong").textContent = slides.length
      ? index + 1 + " / " + slides.length
      : "No slides";
    slides.forEach((s, i) => {
      s.hidden = i !== index;
      s.querySelector("aside").hidden = !visible;
    });
  }
  function go(i) {
    if (!Number.isInteger(i) || !slides[i]) return;
    index = i;
    draw();
    root.dispatchEvent(
      new CustomEvent("slidechange", { bubbles: true, detail: index }),
    );
  }
  prev.onclick = () => go(index - 1);
  next.onclick = () => go(index + 1);
  notes.onclick = () => {
    visible = !visible;
    draw();
  };
  root.addEventListener("slidego", (e) => go(e.detail));
  root.onkeydown = (e) => {
    const i = {
      ArrowLeft: index - 1,
      ArrowRight: index + 1,
      Home: 0,
      End: slides.length - 1,
    }[e.key];
    if (Number.isInteger(i)) {
      e.preventDefault();
      go(i);
    }
  };
  full.onclick = async () => {
    visible = false;
    draw();
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await root.requestFullscreen();
      $(".stage").focus();
    } catch {
      $("output").textContent =
        "Fullscreen unavailable here. Open the standalone demo.";
    }
  };
  document.addEventListener("fullscreenchange", () => {
    full.textContent = document.fullscreenElement === root ? "Exit" : "Present";
    draw();
  });
  draw();
});
