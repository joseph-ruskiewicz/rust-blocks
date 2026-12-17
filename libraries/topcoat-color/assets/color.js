document.querySelectorAll(".tb-color").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const [ink, paper, hex, angle] = root.querySelectorAll("input"),
    rgb = (s) =>
      s
        .slice(1)
        .match(/../g)
        .map((v) => parseInt(v, 16)),
    lum = (s) =>
      rgb(s).reduce((n, v, i) => {
        const c = v / 255;
        return (
          n +
          [0.2126, 0.7152, 0.0722][i] *
            (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
        );
      }, 0);
  function update() {
    hex.value = ink.value;
    hex.setCustomValidity("");
    const [r, g, b] = rgb(hex.value).map((v) => v / 255),
      max = Math.max(r, g, b),
      min = Math.min(r, g, b),
      d = max - min,
      l = (max + min) / 2,
      s = d ? d / (1 - Math.abs(2 * l - 1)) : 0,
      h = d
        ? ((max === r
            ? (g - b) / d
            : max === g
              ? 2 + (b - r) / d
              : 4 + (r - g) / d) *
            60 +
            360) %
          360
        : 0;
    const a = lum(ink.value),
      z = lum(paper.value),
      contrast = (Math.max(a, z) + 0.05) / (Math.min(a, z) + 0.05),
      gradient =
        "linear-gradient(" +
        angle.value +
        "deg, " +
        hex.value +
        ", " +
        paper.value +
        ")";
    const detail = {
      hex: hex.value,
      paper: paper.value,
      rgb: "rgb(" + rgb(hex.value).join(", ") + ")",
      hsl:
        "hsl(" +
        Math.round(h) +
        ", " +
        Math.round(s * 100) +
        "%, " +
        Math.round(l * 100) +
        "%)",
      gradient,
      contrast,
    };
    $(".sample").style.background = paper.value;
    $(".sample").style.color = ink.value;
    $(".strip").style.background = gradient;
    $("output").textContent =
      contrast.toFixed(2) +
      ":1 · " +
      (contrast >= 4.5 ? "Pass" : "Fail") +
      " AA for normal text";
    $("code").textContent = [detail.hex, detail.rgb, detail.hsl, gradient].join(
      "\n",
    );
    root.dispatchEvent(
      new CustomEvent("colorchange", { bubbles: true, detail }),
    );
  }
  ink.oninput = paper.oninput = angle.oninput = update;
  hex.oninput = () => {
    if (/^#[0-9a-f]{6}$/i.test(hex.value)) {
      ink.value = hex.value;
      update();
    } else hex.setCustomValidity("Enter # and six hexadecimal digits");
  };
  const saved = new Set();
  function add(v) {
    if (saved.has(v)) return;
    saved.add(v);
    const b = el($(".swatches"), "button");
    b.type = "button";
    b.title = v;
    b.setAttribute("aria-label", v);
    b.style.background = v;
    b.onclick = () => {
      ink.value = v;
      update();
    };
  }
  $("button").onclick = () => add(ink.value);
  [ink.value, "#007668", "#aa382b", "#53215e", "#102639"].forEach(add);
  update();
});
