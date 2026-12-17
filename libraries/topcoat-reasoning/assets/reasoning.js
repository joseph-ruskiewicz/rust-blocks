document.querySelectorAll(".tb-reasoning").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const entries = root.querySelectorAll("details"),
    btn = $("button");
  $("input").oninput = () => {
    let count = 0;
    for (const e of entries) {
      e.hidden = !e.textContent
        .toLowerCase()
        .includes($("input").value.toLowerCase());
      if (!e.hidden) count++;
    }
    $("output").textContent = count + " entries";
  };
  $("input").oninput();
  btn.onclick = () => {
    const open = btn.textContent === "Expand all";
    entries.forEach((d) => (d.open = open));
    btn.textContent = open ? "Collapse all" : "Expand all";
  };
});
