document.querySelectorAll(".tb-gauge").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const [slider, input] = root.querySelectorAll("input"),
    min = Number(slider.min),
    max = Number(slider.max),
    angle = (v) => (270 * (v - min)) / (max - min);
  function update() {
    if (!input.value || !input.validity.valid) {
      $("output").textContent = "Check threshold";
      return;
    }
    const value = Number(slider.value),
      target = Number(input.value),
      high = value >= target;
    $(".dial").style.background =
      "conic-gradient(from 225deg," +
      (high ? "#b5411b" : "#057d78") +
      " " +
      angle(value) +
      "deg,#e0e9e9 0 270deg,transparent 0)";
    $(".dial").style.setProperty("--limit", angle(target) - 135 + "deg");
    $(".dial b").textContent = fmt(value);
    $(".dial small").textContent = fmt(min) + " – " + fmt(max);
    $("output").textContent = high
      ? "At or above threshold"
      : "Below threshold";
    root.dispatchEvent(
      new CustomEvent("gaugechange", {
        bubbles: true,
        detail: { value, target, high },
      }),
    );
  }
  root.oninput = update;
  root.addEventListener("gaugeupdate", (e) => {
    if (Number.isFinite(e.detail)) {
      slider.value = e.detail;
      update();
    }
  });
  update();
});
