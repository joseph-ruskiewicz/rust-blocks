(() => {
  const $ = (s) => document.querySelector(s),
    fire = (el, type, detail) =>
      el.dispatchEvent(new CustomEvent(type, { detail }));
  const heat = $(".tb-heatmap"),
    gauge = $(".tb-gauge"),
    line = $(".tb-sparkline");
  gauge.addEventListener("gaugechange", (e) => {
    const { value, high } = e.detail;
    $("#decision").textContent =
      (high ? "Check staffing" : "Within target") +
      " · " +
      Math.round(100 - value) +
      " places left";
    $(".summary").classList.toggle("hot", high);
  });
  heat.addEventListener("heatselect", (e) => {
    const { row, column, value } = e.detail;
    $("#slot").textContent = column + " · " + row;
    const tr = heat.querySelector('[aria-pressed="true"]').closest("tr");
    line.querySelector("strong").textContent = row + " · Weekly trend";
    fire(gauge, "gaugeupdate", value);
    fire(
      line,
      "sparkdata",
      [...tr.querySelectorAll("button")].map((b) => Number(b.textContent)),
    );
  });
  heat.querySelectorAll("td button")[9].click();
})();
