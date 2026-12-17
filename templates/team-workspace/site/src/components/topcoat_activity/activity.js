document.querySelectorAll(".tb-activity").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const list = $(".events"),
    [actor, action] = root.querySelectorAll("select"),
    save = $("[data-export]"),
    records = new Map(),
    actions = [
      "Created",
      "Moved",
      "Commented",
      "Resolved",
      "Reopened",
      "Reacted",
    ];
  let filtered = [];
  for (const a of actions) action.add(new Option(a, a));
  function add(e) {
    if (
      !e ||
      !actions.includes(e.action) ||
      ![e.id, e.target, e.actor].every(
        (v) => typeof v === "string" && v.trim(),
      ) ||
      !Number.isSafeInteger(e.time) ||
      e.time < 0 ||
      e.time > 8640000000000000 ||
      records.has(e.id)
    )
      return;
    const { id, actor: person, action: verb, target, time } = e;
    records.set(id, { id, actor: person, action: verb, target, time });
    if (![...actor.options].some((o) => o.value === person))
      actor.add(new Option(person, person));
  }
  for (const n of list.children)
    add({ ...n.dataset, target: n.textContent, time: Number(n.dataset.time) });
  function render() {
    list.replaceChildren();
    let day = "";
    filtered = [...records.values()]
      .filter(
        (e) =>
          (!actor.value || e.actor === actor.value) &&
          (!action.value || e.action === action.value),
      )
      .sort((a, b) => b.time - a.time || a.id.localeCompare(b.id));
    for (const e of filtered) {
      const d = new Date(e.time),
        key = d.toLocaleDateString(undefined, { dateStyle: "long" });
      if (day !== key) {
        day = key;
        el(list, "h3", day);
      }
      const row = el(list, "article");
      el(row, "span", e.actor.slice(0, 2).toUpperCase());
      const text = el(row, "div");
      el(text, "b", e.actor);
      text.append(
        " " +
          e.action.toLowerCase() +
          (["Reacted"].includes(e.action)
            ? " to "
            : e.action === "Commented"
              ? " on "
              : " "),
      );
      el(text, "strong", e.target);
      el(
        row,
        "time",
        d.toLocaleTimeString(undefined, { timeStyle: "short" }),
      ).dateTime = d.toISOString();
    }
    if (!filtered.length) el(list, "p", "No matching activity.");
    $("output").textContent =
      filtered.length + " of " + records.size + " events";
    save.disabled = !filtered.length;
  }
  actor.onchange = action.onchange = render;
  root.addEventListener("activityadd", (e) => {
    add(e.detail);
    render();
  });
  save.onclick = () => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([JSON.stringify(filtered, null, 2)], {
        type: "application/json",
      }),
    );
    a.download = "activity.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  };
  render();
});
