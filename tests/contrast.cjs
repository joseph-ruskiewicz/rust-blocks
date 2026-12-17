// Run inside the sandbox with Playwright. Resolve CSS colors (including
// color-mix) in the browser, then composite each layer over its ancestors.
module.exports = function lowContrastText(root) {
  const ctx = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const colors = new Map();
  function rgba(color) {
    if (!colors.has(color)) {
      ctx.clearRect(0, 0, 1, 1);
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 1, 1);
      colors.set(color, Array.from(ctx.getImageData(0, 0, 1, 1).data, n => n / 255));
    }
    return colors.get(color);
  }
  function over(front, back) {
    const alpha = front[3] + back[3] * (1 - front[3]);
    if (!alpha) return back;
    const weight = front[3] / alpha;
    return [...front.slice(0, 3).map((v, i) => v * weight + back[i] * (1 - weight)), alpha];
  }
  function luminance(color) {
    const [r, g, b] = color.map(v =>
      v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4
    );
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  const failures = [];
  for (const el of root.querySelectorAll("*")) {
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    if (el.matches("option,script,style")) continue;
    const text = Array.from(el.childNodes)
      .filter(node => node.nodeType === Node.TEXT_NODE)
      .map(node => node.textContent).join("").trim();
    const placeholder = el.matches(":placeholder-shown") && el.placeholder;
    const signature = el.matches('.tb-signature .surface[data-empty="true"]');
    if (!text && !signature && !el.matches("select,textarea,input:is([type=text],[type=search],[type=date],[type=time],[type=number],:not([type]))")) continue;
    const style = getComputedStyle(el, placeholder ? "::placeholder" : signature ? "::after" : null);
    let fg = rgba(el instanceof SVGElement ? style.fill : style.color);
    if (!fg[3]) continue; // Transparent editor overlay, tokens checked separately.
    if (placeholder || signature) fg = [...fg.slice(0, 3), fg[3] * style.opacity];
    let bg = [0, 0, 0, 0];
    // Whiteboard labels sit on a sibling rectangle in the same SVG group.
    const rect = el instanceof SVGTextElement && el.parentElement.querySelector("rect");
    if (rect) bg = rgba(getComputedStyle(rect).fill);
    // Gantt labels can cross both solid stops of the progress gradient.
    const stops = el.matches(".tb-gantt .plot button:not(.diamond)") &&
      style.backgroundImage.match(/rgb\([^)]+\)/g);
    if (stops) {
      for (const stop of stops) check(fg, rgba(stop));
      continue;
    }
    for (let node = el; node; node = node.parentElement) {
      const css = getComputedStyle(node);
      const layer = rgba(css.backgroundColor);
      fg = over(fg, node === el ? over(bg, layer) : layer);
      bg = over(bg, layer);
      fg[3] *= css.opacity;
      bg[3] *= css.opacity;
    }
    check(fg, bg);
    function check(fg, bg) {
      const a = luminance(fg), b = luminance(bg);
      const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      if (ratio < 4.5) failures.push([el.localName, (text || placeholder || el.value || style.content).slice(0, 48), ratio.toFixed(2)]);
    }
  }
  return failures;
};
