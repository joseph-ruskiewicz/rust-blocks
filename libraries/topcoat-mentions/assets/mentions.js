document.querySelectorAll(".tb-mentions").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const field = $("textarea"),
    menu = $(".people"),
    people = [...root.querySelectorAll("button")];
  let found = [],
    i = 0,
    start = 0;
  function paint() {
    people.forEach((b) => {
      b.hidden = !found.includes(b);
      b.setAttribute("aria-pressed", b === found[i]);
    });
    menu.hidden = !found.length;
    $("output").textContent = found.length ? found[i].textContent : "";
  }
  function scan() {
    const end = field.selectionStart,
      m = field.value.slice(0, end).match(/(?:^|\s)(@\w*)$/);
    i = 0;
    found = m
      ? people.filter((b) => b.textContent.startsWith(m[1].toLowerCase()))
      : [];
    if (m) start = end - m[1].length;
    paint();
  }
  field.oninput = field.onclick = scan;
  people.forEach(
    (b) =>
      (b.onclick = () => {
        field.setRangeText(
          b.textContent + " ",
          start,
          field.selectionStart,
          "end",
        );
        field.focus();
        found = [];
        paint();
        field.dispatchEvent(new Event("input", { bubbles: true }));
        root.dispatchEvent(
          new CustomEvent("mention", {
            bubbles: true,
            detail: b.textContent.slice(1),
          }),
        );
      }),
  );
  field.onkeydown = (e) => {
    if (!found.length) return;
    if (e.key === "Escape") {
      found = [];
      paint();
    } else if (["ArrowDown", "ArrowUp", "Enter"].includes(e.key)) {
      e.preventDefault();
      if (e.key === "Enter") found[i].click();
      else {
        i =
          (i + (e.key === "ArrowDown" ? 1 : -1) + found.length) % found.length;
        paint();
      }
    }
  };
  field.onkeyup = (e) => {
    if (["ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key)) scan();
  };
});
