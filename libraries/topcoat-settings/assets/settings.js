document.querySelectorAll(".tb-settings").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const [name, digest] = root.querySelectorAll("input"),
    theme = $("select"),
    save = $(".primary"),
    reset = $("[data-discard]"),
    read = () => ({
      name: name.value.trim(),
      theme: theme.value,
      digest: digest.checked,
    });
  let saved = read();
  function refresh() {
    const changed = JSON.stringify(read()) !== JSON.stringify(saved),
      valid = !!read().name;
    save.disabled = !valid || !changed;
    reset.disabled = !changed;
    reset.disabled = reset.disabled && name.value === saved.name;
    $("output").textContent = !valid
      ? "Enter a name"
      : changed
        ? "Unsaved changes"
        : "Saved";
  }
  const tabs = [...root.querySelectorAll(".sections button")];
  tabs.forEach(
    (b, i) =>
      (b.onclick = () =>
        tabs.forEach((t, k) => {
          t.setAttribute("aria-pressed", String(i === k));
          $(".panes").children[k].hidden = i !== k;
        })),
  );
  function discard() {
    name.value = saved.name;
    theme.value = saved.theme;
    digest.checked = saved.digest;
    refresh();
  }
  save.onclick = () => {
    saved = read();
    name.value = saved.name;
    refresh();
    root.dispatchEvent(
      new CustomEvent("settingssave", { detail: { ...saved }, bubbles: true }),
    );
  };
  reset.onclick = discard;
  root.addEventListener("settingsreset", discard);
  root.addEventListener("input", refresh);
  tabs[0].click();
  refresh();
});
