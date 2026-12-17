document.querySelectorAll(".tb-markdown").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const nav = $("nav"),
    source = $(".original"),
    toggle = $("[data-source]");
  for (const h of root.querySelectorAll("article :is(h1,h2,h3)")) {
    const b = el(nav, "button", h.textContent);
    b.type = "button";
    b.onclick = () => {
      h.tabIndex = -1;
      h.focus({ preventScroll: true });
      h.scrollIntoView({ block: "nearest" });
      for (const t of nav.children)
        t.setAttribute("aria-current", String(t === b));
    };
  }
  nav.hidden = !nav.children.length;
  toggle.onclick = () => {
    source.hidden = !source.hidden;
    $(".reading").hidden = !source.hidden;
    toggle.textContent = source.hidden ? "View source" : "Read article";
  };
  $("[data-save]").onclick = () => {
    const a = document.createElement("a");
    a.download = "article.md";
    a.href = URL.createObjectURL(
      new Blob([source.textContent], { type: "text/markdown" }),
    );
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  };
});
