document.querySelectorAll(".tb-heatmap").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const cells = [...root.querySelectorAll("td button")],
    values = cells.map((b) => Number(b.textContent)),
    low = values.reduce((a, b) => Math.min(a, b), Infinity),
    high = values.reduce((a, b) => Math.max(a, b), -Infinity);
  $(".scale").textContent = "Low " + low + " · High " + high;
  cells.forEach((b, i) => {
    const row = b.closest("tr").firstElementChild.textContent,
      column = $("thead tr").children[b.parentElement.cellIndex].textContent,
      value = values[i],
      t = low === high ? 0.5 : (value - low) / (high - low);
    const lightness = 95 - t * 74;
    b.style.background = "hsl(171,55%," + lightness + "%)";
    // At this hue and saturation, black reaches 4.5:1 at 33% lightness.
    b.style.color = lightness < 33 ? "white" : "black";
    b.setAttribute("aria-label", [row, column, value].join(" "));
    b.setAttribute("aria-pressed", "false");
    b.onclick = () => {
      cells.forEach((c) => c.setAttribute("aria-pressed", String(c === b)));
      $("output").textContent = [row, column, value].join(" · ");
      root.dispatchEvent(
        new CustomEvent("heatselect", {
          bubbles: true,
          detail: { row, column, value },
        }),
      );
    };
  });
});
