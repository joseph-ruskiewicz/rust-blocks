document.querySelectorAll(".tb-inbox").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const entries = [...root.querySelectorAll("article")];
  function refresh() {
    let count = 0;
    const mode = $("select").selectedIndex;
    entries.forEach((a) => {
      a.hidden =
        (mode === 2) !== (a.dataset.archive === "yes") ||
        (mode === 1 && a.dataset.new !== "true") ||
        !(
          a.querySelector(".subject").textContent +
          " " +
          a.querySelector("p").textContent
        )
          .toLowerCase()
          .includes($("input").value.toLowerCase());
      if (!a.hidden) count++;
    });
    $("output").textContent = count + " messages";
  }
  entries.forEach((a, index) => {
    const notify = () =>
      root.dispatchEvent(
        new CustomEvent("inboxchange", {
          bubbles: true,
          detail: {
            index,
            unread: a.dataset.new === "true",
            archived: a.dataset.archive === "yes",
          },
        }),
      );
    a.querySelector(".subject").onclick = () => {
      const p = a.querySelector("p");
      p.hidden = !p.hidden;
      a.dataset.new = "false";
      if (p.hidden) refresh();
      notify();
    };
    const b = a.querySelector(".archive");
    b.onclick = () => {
      a.dataset.archive = a.dataset.archive === "yes" ? "no" : "yes";
      b.textContent = a.dataset.archive === "yes" ? "Restore" : "Archive";
      refresh();
      notify();
    };
  });
  root.oninput = refresh;
  refresh();
});
