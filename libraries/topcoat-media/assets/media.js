document.querySelectorAll(".tb-media").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const stage = $(".stage"),
    buttons = [...root.querySelectorAll(".rail button")],
    prev = $("[data-prev]"),
    next = $("[data-next]"),
    caption = $(".caption");
  let current = +stage.dataset.index;
  function pause() {
    stage.querySelector("audio,video")?.pause();
  }
  function show(n) {
    pause();
    stage.replaceChildren();
    prev.disabled = next.disabled = buttons.length < 2;
    if (!buttons.length) {
      caption.textContent = "No media";
      return;
    }
    current = (n + buttons.length) % buttons.length;
    const button = buttons[current],
      { kind, src, description, captions } = button.dataset,
      title = button.querySelector("span").textContent;
    buttons.forEach((b, i) => b.setAttribute("aria-pressed", i === current));
    $("strong").textContent = title;
    $("output").textContent = fmt(current + 1) + " / " + fmt(buttons.length);
    caption.textContent = description;
    if (!["img", "audio", "video"].includes(kind)) return;
    if (kind === "audio") {
      const wave = el(stage, "div");
      wave.className = "sound";
      wave.setAttribute("aria-hidden", "true");
      for (let i = 0; i < 62; i++)
        el(wave, "i").style.height =
          8 + Math.abs(Math.sin(i * 0.19) * Math.cos(i * 1.27)) * 94 + "%";
    }
    const media = el(stage, kind);
    media.onerror = () => {
      if (media.isConnected)
        caption.textContent =
          "Unable to load " +
          title +
          ". Check the source and browser format support.";
    };
    if (kind === "img") media.alt = description;
    else {
      media.controls = true;
      media.preload = "metadata";
      media.setAttribute("aria-label", title);
      media.playsInline = true;
      if (kind === "video" && captions) {
        const track = el(media, "track");
        track.kind = "captions";
        track.label = "English";
        track.srclang = "en";
        track.default = true;
        track.src = captions;
      }
    }
    media.src = src;
    stage.dataset.index = String(current);
    root.dispatchEvent(
      new CustomEvent("mediachange", {
        bubbles: true,
        detail: { index: current, kind, src, title },
      }),
    );
  }
  prev.onclick = () => show(current - 1);
  next.onclick = () => show(current + 1);
  buttons.forEach((b, i) => (b.onclick = () => show(i)));
  root.onkeydown = (e) => {
    if (!e.target.closest("button") || !buttons.length) return;
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      e.preventDefault();
      show(current + (e.key === "ArrowRight" ? 1 : -1));
      buttons[current].focus();
    }
  };
  new IntersectionObserver((es) => {
    if (!es[0].isIntersecting) pause();
  }).observe(root);
  show(current);
});
