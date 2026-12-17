document.querySelectorAll(".tb-artifacts").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const select = $("select"),
    compare = $("input"),
    files = root.querySelectorAll("pre");
  function update() {
    const i = select.selectedIndex;
    compare.disabled = i < 1;
    files.forEach((p, j) => {
      p.hidden = j !== i && !(compare.checked && j === i - 1);
      p.classList.toggle("old", j < i);
    });
  }
  root.onchange = update;
  update();
  $("button").onclick = () => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([files[select.selectedIndex].textContent], {
        type: "text/plain",
      }),
    );
    a.download = "revision-" + (select.selectedIndex + 1) + ".txt";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 2000);
  };
});
