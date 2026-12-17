document.querySelectorAll(".tb-metrics").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const select = $("select"),
    strip = $(".strip");
  function setup(items) {
    strip.replaceChildren();
    select.replaceChildren();
    const limit = items.length
      ? Math.min(...items.map((i) => Math.floor(i.values.length / 2)))
      : 0;
    for (const n of [...new Set([1, 3, 6, 12, limit])]
      .filter((n) => n > 0 && n <= limit)
      .sort((a, b) => a - b))
      el(
        select,
        "option",
        n === 1 ? "Last interval" : "Last " + n + " intervals",
      ).value = n;
    select.disabled = !limit;
    function draw() {
      strip.replaceChildren();
      const n = Number(select.value);
      for (const { name, target, values: v } of items) {
        const box = el(strip, "div");
        el(box, "strong", name);
        if (!n) {
          el(box, "p", "Need at least two values");
          continue;
        }
        const sum = (a) => a.reduce((x, y) => x + y, 0),
          cur = sum(v.slice(-n)),
          prev = sum(v.slice(-2 * n, -n)),
          pct = prev ? (100 * (cur - prev)) / Math.abs(prev) : null;
        el(box, "h3", fmt(cur));
        const trend = el(
          box,
          "span",
          pct === null
            ? "No baseline"
            : (pct > 0 ? "+" : "") + pct.toFixed(1) + "%",
        );
        trend.className = cur >= prev ? "up" : "down";
        el(box, "small", " vs " + fmt(prev));
        const svg = document.createElementNS(
            "http://www.w3.org/2000/svg",
            "svg",
          ),
          line = document.createElementNS(svg.namespaceURI, "polyline");
        svg.setAttribute("viewBox", "0 0 240 68");
        svg.setAttribute("role", "img");
        svg.setAttribute("aria-label", "History: " + v.join(", "));
        let lo = Infinity,
          hi = -Infinity;
        for (const x of v) {
          lo = Math.min(lo, x);
          hi = Math.max(hi, x);
        }
        line.setAttribute(
          "points",
          v
            .map((x, i) =>
              [
                3 + (234 * i) / (v.length - 1),
                64 - (60 * (x - lo)) / (hi - lo || 1),
              ].join(","),
            )
            .join(" "),
        );
        svg.append(line);
        box.append(svg);
        el(
          box,
          "div",
          "Target " +
            fmt(target * n) +
            " · " +
            (cur >= target * n ? "Met" : fmt(target * n - cur) + " short"),
        );
      }
    }
    select.onchange = draw;
    draw();
  }
  setup(
    [...strip.children].map((e) => ({
      name: e.dataset.name,
      target: Number(e.dataset.target),
      values: e.dataset.history ? e.dataset.history.split(",").map(Number) : [],
    })),
  );
  root.addEventListener("metricsdata", (e) => setup(e.detail));
});
