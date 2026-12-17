document.querySelectorAll(".tb-sidebar").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const toggle = $(".tools button");
  toggle.onclick = () => {
    let small = root.classList.toggle("compact");
    toggle.textContent = small ? "Expand" : "Collapse";
    toggle.setAttribute("aria-expanded", !small);
  };
  const items = [...root.querySelectorAll("nav button")];
  items.forEach(
    (b, i) =>
      (b.onclick = () => {
        items.forEach((x) => x.setAttribute("aria-pressed", x === b));
        $("h2").textContent = b.getAttribute("aria-label");
        $("p").textContent = b.dataset.text;
        root.dispatchEvent(
          new CustomEvent("sectionchange", { bubbles: true, detail: i }),
        );
      }),
  );
  items.find((b) => b.ariaPressed === "true")?.click();
});
