(() => {
  const $ = (s) => document.querySelector(s),
    fire = (el, type, detail) =>
      el.dispatchEvent(new CustomEvent(type, { detail }));
  const prefs = $("#prefs"),
    label = $("#saved"),
    account = $(".tb-auth"),
    check = $(".tb-onboarding"),
    steps = check.querySelectorAll("input");
  const lock = () => {
    const locked = account.querySelector("[data-logout]").hidden;
    prefs.disabled = locked;
    $("#setup").hidden = locked;
    label.textContent = locked
      ? "Settings are locked. Nothing leaves this tab."
      : "Preview active. Save preferences to update the workspace.";
    if (locked) fire($(".tb-settings"), "settingsreset");
  };
  account.addEventListener("click", lock);
  lock();
  $(".tb-settings").addEventListener("settingssave", (e) => {
    const { name, digest, theme } = e.detail;
    $("#name").textContent = $("#team").textContent = name;
    $("#initial").textContent = name.slice(0, 1).toUpperCase();
    $("#digest").textContent =
      "Weekly digest " + (digest ? "enabled" : "disabled");
    $(".identity").classList.toggle(
      "light",
      theme === "Light" ||
        (theme === "System" &&
          !matchMedia("(prefers-color-scheme: dark)").matches),
    );
    label.textContent = "Saved in this tab · " + theme + " theme";
    if (!steps[0].checked) steps[0].click();
    if (!steps[1].checked) steps[1].click();
  });
  check.addEventListener(
    "onboardingchange",
    (e) =>
      (label.textContent = e.detail.next
        ? "Next · " + e.detail.next
        : "Setup complete"),
  );
})();
