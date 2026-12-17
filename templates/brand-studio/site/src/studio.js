(() => {
  const $ = (s) => document.querySelector(s),
    fire = (el, type, detail) =>
      el.dispatchEvent(new CustomEvent(type, { detail }));
  const preview = $("#proof"),
    size = $("#size"),
    reverse = $("#reverse"),
    color = $(".tb-color"),
    picker = $(".tb-datepicker"),
    select = $(".tb-select");
  let font = "Georgia",
    palette,
    date,
    job;
  const draft = () => ({
    font,
    size: +size.value,
    ink: reverse.checked ? palette.paper : palette.hex,
    paper: reverse.checked ? palette.hex : palette.paper,
    gradient: palette.gradient,
  });
  function display(t) {
    preview.style.setProperty("--ink", t.ink);
    preview.style.setProperty("--paper", t.paper);
    preview.style.setProperty("--wash", t.gradient);
    preview.style.setProperty("--face", t.font);
    preview.style.setProperty("--size", t.size + "px");
  }
  const draw = () => display(draft());
  color.addEventListener("colorchange", (e) => {
    palette = e.detail;
    draw();
  });
  color.querySelector("input").dispatchEvent(new Event("input"));
  select.addEventListener("selectionchange", (e) => {
    if (!Array.isArray(e.detail)) return;
    font = e.detail[0] || "Georgia";
    draw();
  });
  select.querySelectorAll(".options button")[2].click();
  size.oninput = reverse.oninput = draw;
  picker.addEventListener("datechange", (e) => {
    date = e.detail;
  });
  picker
    .querySelector("input")
    .dispatchEvent(new Event("input", { bubbles: true }));
  const status = (s) => ($("#status").textContent = s);
  function stop() {
    clearInterval(job);
    $("#cancel").disabled = true;
  }
  $("#cancel").onclick = () => {
    stop();
    draw();
    status("Schedule cancelled");
  };
  function load(t) {
    const controls = color.querySelectorAll("input");
    controls[0].value = t.ink;
    controls[1].value = t.paper;
    reverse.checked = false;
    size.value = t.size;
    controls[3].value = parseInt(t.gradient.split("(")[1]);
    controls[3].dispatchEvent(new Event("input"));
    select.querySelector("[data-clear]").click();
    [...select.querySelectorAll(".options button")]
      .find((b) => b.textContent === t.font)
      ?.click();
    font = t.font;
    draw();
  }
  $("#schedule").onclick = () => {
    const start = Date.parse(date.start + "T" + date.time),
      end =
        date.end !== date.start ? Date.parse(date.end + "T" + date.time) : null;
    if (!date.valid || !Number.isFinite(start) || start <= Date.now()) {
      status("Choose a valid future start in Publication schedule.");
      $("#publication").open = true;
      return;
    }
    stop();
    const theme = draft();
    let prior = null;
    $("#cancel").disabled = false;
    status(
      "Scheduled for " +
        new Date(start).toLocaleString() +
        " · Keep this tab open.",
    );
    job = setInterval(() => {
      if (!prior && Date.now() >= start) {
        prior = draft();
        load(theme);
        status("Scheduled theme applied");
        if (!end) stop();
      }
      if (end && prior && Date.now() >= end) {
        load(prior);
        stop();
        status("Previous theme restored");
      }
    }, 500);
  };
  $(".bar .tb-action-dropdown").addEventListener("dropdownaction", ({ detail: ext }) => {
    if (ext !== "css" && ext !== "json") return;
    const t = draft(),
      data =
        ext === "json"
          ? JSON.stringify(t, null, 2)
          : ":root {\n  --ink: " +
            t.ink +
            ";\n  --paper: " +
            t.paper +
            ";\n  --font: " +
            JSON.stringify(t.font) +
            ";\n  --display-size: " +
            t.size +
            "px;\n  --gradient: " +
            t.gradient +
            ";\n}\n";
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([data], {
        type: ext === "json" ? "application/json" : "text/css",
      }),
    );
    a.download = "theme." + ext;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  });
})();
