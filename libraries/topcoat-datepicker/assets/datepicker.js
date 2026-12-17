document.querySelectorAll(".tb-datepicker").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const [start, end, time] = root.querySelectorAll("input"),
    [mode, locale] = root.querySelectorAll("select"),
    blocked = $(".tools").dataset.blocked.split(",").filter(Boolean);
  const iso = (d) =>
    [
      d.getFullYear(),
      String(d.getMonth() + 1).padStart(2, "0"),
      String(d.getDate()).padStart(2, "0"),
    ].join("-");
  function update() {
    const range = mode.selectedIndex === 1;
    end.parentNode.hidden = !range;
    const a = start.value,
      b = range ? end.value : a;
    const error =
      !a || !b || !time.value
        ? "Choose a date and time"
        : b < a
          ? "End must follow start"
          : blocked.some((d) => d >= a && d <= b)
            ? "Unavailable date in selection"
            : "";
    const fmt = (d) =>
      new Date(d + "T12:00").toLocaleDateString(locale.value, {
        dateStyle: "long",
      });
    $("output").textContent =
      error || fmt(a) + (range ? " – " + fmt(b) : "") + " · " + time.value;
    start.setCustomValidity(error);
    root.dispatchEvent(
      new CustomEvent("datechange", {
        bubbles: true,
        detail: { start: a, end: b, time: time.value, valid: !error },
      }),
    );
  }
  $(".presets")
    .querySelectorAll("button")
    .forEach(
      (btn, i) =>
        (btn.onclick = () => {
          const d = new Date();
          d.setDate(
            d.getDate() +
              [0, 1, 7 - d.getDay() + 1][i] -
              (i === 2 && d.getDay() === 0 ? 7 : 0),
          );
          start.value = iso(d);
          if (i === 2) {
            mode.selectedIndex = 1;
            d.setDate(d.getDate() + 6);
          }
          end.value = iso(d);
          update();
        }),
    );
  root.addEventListener("input", update);
  $("p").textContent = blocked.length
    ? "Unavailable · " + blocked.join(", ")
    : "";
  $(".presets button").click();
});
