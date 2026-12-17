document.querySelectorAll(".tb-cart").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const money = (n) => "$" + (n / 100).toFixed(2);
  function update() {
    let total = 0,
      valid = true;
    for (const row of root.querySelectorAll(".item")) {
      let input = row.querySelector("input");
      if (!input.value || !input.validity.valid) {
        valid = false;
        row.querySelector("span").textContent = "—";
        continue;
      }
      const n = Number(input.value) * Number(row.dataset.price);
      row.querySelector("span").textContent = money(n);
      total += n;
    }
    $("output").textContent = valid
      ? "Subtotal " + money(total)
      : "Check quantities";
    root.dispatchEvent(
      new CustomEvent("cartchange", {
        bubbles: true,
        detail: valid ? total : null,
      }),
    );
  }
  root.oninput = update;
  root.querySelectorAll("button").forEach(
    (b) =>
      (b.onclick = () => {
        b.closest(".item").remove();
        update();
      }),
  );
  update();
});
