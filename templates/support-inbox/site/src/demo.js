const tickets = [...document.querySelectorAll(".ticket")];
tickets.forEach(
  (b, i) =>
    (b.onclick = () => {
      tickets.forEach((t) => t.setAttribute("aria-pressed", String(t === b)));
      document
        .querySelectorAll("[data-detail]")
        .forEach((s) => (s.hidden = +s.dataset.detail !== i));
    }),
);
document.querySelectorAll(".resolve").forEach(
  (button, i) =>
    (button.onclick = () => {
      const done = button.getAttribute("aria-pressed") !== "true";
      button.setAttribute("aria-pressed", String(done));
      button.textContent = done ? "Reopen" : "Mark resolved";
      document.querySelectorAll(".state")[i].textContent = done
        ? "Resolved"
        : "Open";
      tickets[i].classList.toggle("done", done);
    }),
);
