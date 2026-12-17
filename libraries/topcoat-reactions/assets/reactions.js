document.querySelectorAll(".tb-reactions").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  root.querySelectorAll("button").forEach(
    (b, index) =>
      (b.onclick = () => {
        let active = b.ariaPressed !== "true";
        const node = b.querySelector("b"),
          count = Number(node.textContent) + (active ? 1 : -1);
        if (count < 0 || count > 4294967295) return;
        node.textContent = count;
        b.setAttribute("aria-pressed", active);
        $("output").textContent = active
          ? "Reaction added"
          : "Reaction removed";
        root.dispatchEvent(
          new CustomEvent("reactionchange", {
            bubbles: true,
            detail: { index, active, count },
          }),
        );
      }),
  );
});
