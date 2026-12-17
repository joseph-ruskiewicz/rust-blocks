document.querySelectorAll(".tb-onboarding").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const steps = [...root.querySelectorAll("input")],
    progress = $("progress");
  let n = Number($(".steps").dataset.done);
  function render(notify) {
    progress.max = steps.length || 1;
    progress.value = n;
    $("output").textContent =
      n === steps.length
        ? "Setup complete"
        : n + " of " + steps.length + " complete";
    steps.forEach((b, i) => {
      b.checked = i < n;
      b.disabled = i > n;
    });
    if (notify)
      root.dispatchEvent(
        new CustomEvent("onboardingchange", {
          bubbles: true,
          detail: {
            done: n,
            next: steps[n]?.parentElement.textContent || null,
          },
        }),
      );
  }
  steps.forEach(
    (b, i) =>
      (b.onchange = () => {
        n = b.checked ? i + 1 : i;
        render(true);
      }),
  );
  $("[data-reset]").onclick = () => {
    n = 0;
    render(true);
  };
  render(false);
});
