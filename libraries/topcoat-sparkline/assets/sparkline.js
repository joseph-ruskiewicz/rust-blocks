document.querySelectorAll(".tb-sparkline").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const chart = $(".chart"),
    canvas = el(chart, "canvas"),
    ctx = canvas.getContext("2d"),
    area = $("input");
  let values = chart.dataset.values.split(",").map(Number),
    index = values.length - 1;
  function draw() {
    const w = chart.clientWidth,
      h = chart.clientHeight;
    if (!w) return;
    canvas.width = w * 2;
    canvas.height = h * 2;
    ctx.scale(2, 2);
    const min = values.reduce((a, b) => Math.min(a, b)),
      max = values.reduce((a, b) => Math.max(a, b)),
      x = (i) => 8 + (i * (w - 16)) / (values.length - 1),
      y = (v) =>
        max === min ? h / 2 : h - 10 - ((v - min) * (h - 20)) / (max - min);
    ctx.beginPath();
    values.forEach((v, i) => ctx.lineTo(x(i), y(v)));
    const palette = getComputedStyle(root);
    ctx.strokeStyle = palette.getPropertyValue("--topcoat-accent").trim() || "#07766a";
    ctx.lineWidth = 2.5;
    ctx.stroke();
    if (area.checked) {
      ctx.lineTo(w - 8, h);
      ctx.lineTo(8, h);
      ctx.closePath();
      ctx.fillStyle = "#148e7c22";
      ctx.fill();
    }
    ctx.beginPath();
    ctx.arc(x(index), y(values[index]), 5, 0, Math.PI * 2);
    ctx.fillStyle = palette.getPropertyValue("--topcoat-ink").trim() || "#143c57";
    ctx.fill();
    chart.setAttribute("aria-valuemax", values.length);
    chart.setAttribute("aria-valuenow", index + 1);
    chart.setAttribute("aria-valuetext", fmt(values[index]));
    $("output").textContent =
      "Point " + (index + 1) + " · " + fmt(values[index]);
    $(".limits").textContent =
      "Low " +
      fmt(min) +
      " · High " +
      fmt(max) +
      " · Change " +
      fmt(values.at(-1) - values[0]);
  }
  function point(i) {
    index = Math.max(0, Math.min(values.length - 1, i));
    draw();
    root.dispatchEvent(
      new CustomEvent("sparkpoint", {
        bubbles: true,
        detail: { index, value: values[index] },
      }),
    );
  }
  chart.onpointermove = (e) =>
    point(
      Math.round(
        ((e.clientX - chart.getBoundingClientRect().left - 8) /
          (chart.clientWidth - 16)) *
          (values.length - 1),
      ),
    );
  chart.onkeydown = (e) => {
    const i = {
      Home: 0,
      End: values.length - 1,
      ArrowRight: index + 1,
      ArrowLeft: index - 1,
    }[e.key];
    if (Number.isFinite(i)) {
      e.preventDefault();
      point(i);
    }
  };
  root.addEventListener("sparkdata", (e) => {
    if (
      Array.isArray(e.detail) &&
      e.detail.length >= 2 &&
      e.detail.every(Number.isFinite)
    ) {
      values = e.detail.slice();
      point(values.length - 1);
    }
  });
  area.onchange = draw;
  new ResizeObserver(draw).observe(chart);
  draw();
});
