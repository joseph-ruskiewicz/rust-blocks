document.querySelectorAll(".tb-agent").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  let count = Number($("ol").dataset.count),
    timer;
  const steps = root.querySelectorAll("li"),
    start = $(".primary"),
    stop = $(".stop");
  function set(state) {
    start.disabled = !steps.length;
    start.textContent =
      state === "Running"
        ? "Pause"
        : state === "Paused"
          ? "Resume"
          : state === "Ready"
            ? "Start"
            : "Restart";
    stop.disabled = !["Running", "Paused"].includes(state);
    steps.forEach((li, i) => li.classList.toggle("done", i < count));
    $("output").textContent = state + " · " + count + " / " + steps.length;
    root.dispatchEvent(
      new CustomEvent("agentchange", {
        bubbles: true,
        detail: { count, state },
      }),
    );
  }
  function halt(state) {
    clearInterval(timer);
    timer = null;
    set(state);
  }
  start.onclick = () => {
    if (timer) return halt("Paused");
    if (start.textContent === "Restart") count = 0;
    timer = setInterval(() => {
      count++;
      if (count >= steps.length) halt("Complete");
      else set("Running");
    }, 1000);
    set("Running");
  };
  stop.onclick = () => halt("Canceled");
  set(count === steps.length ? "Complete" : "Ready");
});
