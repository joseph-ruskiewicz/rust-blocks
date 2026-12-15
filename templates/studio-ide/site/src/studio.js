(() => {
  "use strict";
  const $ = (s) => document.querySelector(s),
    code = $(".tce"),
    browser = $(".tfm"),
    term = $(".tcsh");
  const fire = (element, type, detail) =>
    element.dispatchEvent(new CustomEvent(type, { detail }));
  let active = studioEntries[0],
    sequence = 0;
  function note(title, message) {
    $("#state").textContent = title;
    fire($(".tn"), "notify", {
      id: String(sequence++),
      title,
      message,
      kind: "success",
    });
  }
  function focusTab(key) {
    $('.tdk-tabs [data-key="' + key + '"]').click();
  }
  function state() {
    $("#filename").textContent = active.path;
    $("#state").textContent =
      active.text === active.saved ? "Saved in memory" : "Unsaved changes";
  }
  function review() {
    const form = $(".tdf form"),
      [before, after] = form.querySelectorAll("textarea");
    before.value = active.saved;
    after.value = active.text;
    form.requestSubmit();
    $(".tdf-head h1").textContent = active.path;
  }
  function update(file) {
    fire(browser, "fileupdate", { id: file.id, text: file.text });
  }
  function openFile(file) {
    if (!file || file.folder) return;
    active = file;
    focusTab("edit");
    fire(code, "codeopen", { name: file.path, text: file.text });
    state();
    review();
  }
  document.addEventListener("fileopen", (e) =>
    openFile(studioEntries[e.detail.id]),
  );
  document.addEventListener("treeopen", (e) =>
    openFile(studioEntries[Number(e.detail.id) - 1]),
  );
  document.addEventListener("filemove", ({ detail: { from, to } }) => {
    for (const file of studioEntries)
      if (file.path === from || file.path.startsWith(from + "/"))
        file.path = to + file.path.slice(from.length);
    code.querySelector("strong").textContent = active.path;
    state();
    note("Moved to " + to, from);
  });
  document.addEventListener("filereset", () => {
    for (const file of studioEntries) {
      file.path = file.original;
      if (!file.folder) update(file);
    }
    code.querySelector("strong").textContent = active.path;
    state();
    note("Paths restored", "Your edits are still here.");
  });
  let timer;
  document.addEventListener("codechange", (e) => {
    active.text = e.detail.text;
    update(active);
    state();
    clearTimeout(timer);
    timer = setTimeout(review, 180);
  });
  document.addEventListener("dockchange", (e) => {
    if (e.detail.active.includes("changes")) review();
  });
  function save() {
    active.saved = active.text;
    review();
    note("Saved in memory", active.path);
  }
  function download() {
    const url = URL.createObjectURL(
        new Blob([active.text], { type: "text/plain" }),
      ),
      a = document.createElement("a");
    a.href = url;
    a.download = active.path.split("/").pop();
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
    note("Downloaded file", active.path);
  }
  $("#save").onclick = save;
  $("#download").onclick = download;
  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key === "s") {
      e.preventDefault();
      save();
    }
  });
  const actions = {
    save,
    download,
    edit: () => focusTab("edit"),
    changes: () => focusTab("changes"),
    files: () => focusTab("files"),
    terminal: () => term.querySelector("input").focus(),
  };
  document.addEventListener("commandselect", (e) => actions[e.detail.id]?.());
  const print = (line) => fire(term, "terminalwrite", line + "\n");
  term.addEventListener("terminalcommand", (e) => {
    const cmd = e.detail.command;
    if (cmd === "clear") return fire(term, "terminalclear");
    if (cmd === "ls")
      return print(
        studioEntries
          .filter((i) => !i.folder)
          .map((i) => i.path)
          .join("   "),
      );
    if (cmd === "cat") return print(active.text.replace(/\x1b/g, ""));
    if (cmd === "status")
      return print(
        studioEntries
          .filter((i) => i.text !== i.saved)
          .map((i) => "Modified " + i.path)
          .join("\n") || "No unsaved changes",
      );
    if (cmd.startsWith("open ")) {
      const item = studioEntries.find(
        (i) => !i.folder && i.path === cmd.slice(5),
      );
      if (item) {
        openFile(item);
        return print("Opened " + item.path);
      }
      return print("File not found.");
    }
    if (cmd === "save" || cmd === "changes") {
      actions[cmd]();
      return print(
        cmd === "save" ? "Saved " + active.path : "Comparing " + active.path,
      );
    }
    print("Commands: ls, open <path>, cat, status, changes, save, clear");
  });
})();
