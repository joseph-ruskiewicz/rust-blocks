(() => {
  const $ = (s) => document.querySelector(s),
    fire = (el, type, detail) =>
      el.dispatchEvent(new CustomEvent(type, { detail }));
  const slides = $(".tb-slides"),
    reader = $(".tb-markdown"),
    cards = [...slides.querySelectorAll("article")],
    canvas = $(".tb-canvas canvas");
  let index = 0;
  function refresh() {
    $("#caption").textContent = "Slide " + (index + 1) + " artwork";
    $("#remove").disabled = !cards[index].querySelector("img");
  }
  slides.addEventListener("slidechange", (e) => {
    index = e.detail;
    refresh();
  });
  reader
    .querySelectorAll("nav button")
    .forEach((b, i) =>
      b.addEventListener("click", () => fire(slides, "slidego", i)),
    );
  $("#attach").onclick = () => {
    const card = cards[index],
      img = card.querySelector("img") || document.createElement("img");
    img.src = canvas.toDataURL();
    img.alt = "Sketch for " + card.querySelector("h2").textContent;
    card.append(img);
    refresh();
  };
  $("#remove").onclick = () => {
    cards[index].querySelector("img")?.remove();
    refresh();
  };
  refresh();
})();
