document.querySelectorAll(".tb-pricing").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const plans = [...root.querySelectorAll("button")],
    money = new Intl.NumberFormat("en-US", {
      style: "currency",
      currency: "USD",
    });
  let active = 0;
  function update() {
    const annual = $("input").checked;
    plans.forEach((b, i) => {
      const cents = Number(annual ? b.dataset.year : b.dataset.month);
      b.querySelector("span").textContent =
        money.format(cents / 100) + (annual ? " / year" : " / month");
      b.setAttribute("aria-pressed", active === i);
      if (active === i) {
        $("output").textContent =
          b.querySelector("strong").textContent +
          " · " +
          money.format(cents / 100) +
          " due";
        root.dispatchEvent(
          new CustomEvent("planchange", {
            bubbles: true,
            detail: { i, cents, annual },
          }),
        );
      }
    });
  }
  plans.forEach(
    (b, i) =>
      (b.onclick = () => {
        active = i;
        update();
      }),
  );
  $("input").onchange = update;
  update();
});
