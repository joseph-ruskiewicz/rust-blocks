document.querySelectorAll(".rbheatmap").forEach((root) => {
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
    b.style.background = "hsl(171,55%," + (95 - t * 74) + "%)";
    b.style.color = t > 0.58 ? "white" : "#092f2c";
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
