document.querySelectorAll(".tb-breadcrumbs").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const links = [...root.querySelectorAll("nav button")];
  let active = links.length - 1;
  const more = el($("nav"), "button", "…");
  more.setAttribute("aria-label", "Show full path");
  links[0]?.after(more);
  function show(i, full = false) {
    active = i;
    more.hidden = i < 3 || full;
    links.forEach((b, j) => {
      b.hidden = j > i || (!more.hidden && j > 0 && j < i - 1);
      if (i === j) b.setAttribute("aria-current", "page");
      else b.removeAttribute("aria-current");
    });
    $("p").textContent = links
      .slice(0, i + 1)
      .map((b) => b.textContent)
      .join(" / ");
    root.dispatchEvent(
      new CustomEvent("trailchange", { bubbles: true, detail: i }),
    );
  }
  links.forEach((b, i) => (b.onclick = () => show(i)));
  more.onclick = () => {
    show(active, true);
    links[1].focus();
  };
  $(".restore").onclick = () => show(links.length - 1);
  show(active);
});
