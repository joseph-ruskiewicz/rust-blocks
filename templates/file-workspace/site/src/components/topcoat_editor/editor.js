document.querySelectorAll(".ted").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    input = $("textarea"),
    output = $(".ted-output"),
    status = $("[role=status]");
  let timer,
    controller,
    revision = 0;
  function refresh() {
    const text = input.value,
      rev = ++revision;
    clearTimeout(timer);
    controller?.abort();
    const words = text.trim() ? text.trim().split(/\s+/).length : 0;
    $(".ted-count").textContent =
      words +
      (words === 1 ? " word" : " words") +
      " · " +
      Array.from(text).length +
      " characters";
    status.textContent = "Rendering…";
    timer = setTimeout(async () => {
      controller = new AbortController();
      try {
        const res = await fetch(root.dataset.endpoint, {
          method: "POST",
          body: text,
          signal: controller.signal,
          redirect: "error",
          mode: "same-origin",
        });
        if (!res.ok) throw Error(res.status);
        const html = await res.text();
        if (rev !== revision) return;
        // The endpoint must use topcoat_editor::render. Never insert raw input.
        output.innerHTML = html;
        status.textContent = "Preview up to date";
      } catch (e) {
        if (rev === revision) {
          output.replaceChildren();
          status.textContent =
            e.message === "413"
              ? "Draft exceeds the preview size limit."
              : "Preview unavailable. You can still download your draft.";
        }
      }
    }, 220);
  }
  function layout(mode) {
    root.dataset.layout = mode;
    root
      .querySelectorAll("[data-mode]")
      .forEach((el) =>
        el.setAttribute("aria-pressed", String(el.dataset.mode === mode)),
      );
    root
      .querySelectorAll("[data-format]")
      .forEach((el) => (el.disabled = mode === "Preview"));
  }
  function format(key) {
    let start = input.selectionStart,
      end = input.selectionEnd;
    const prefix = { heading: "## ", quote: "> ", list: "- ", task: "- [ ] " }[
      key
    ];
    let text = input.value.slice(start, end);
    if (prefix) {
      start = input.value.lastIndexOf("\n", start - 1) + 1;
      text = input.value.slice(start, end);
      const lines = text.split("\n"),
        remove = lines.every((s) => s.startsWith(prefix));
      const result = lines
        .map((line) => (remove ? line.slice(prefix.length) : prefix + line))
        .join("\n");
      input.setRangeText(result, start, end, "end");
    } else {
      const mark = {
        bold: "**",
        italic: "*",
        strike: "~~",
        code: "`",
        link: "[",
      }[key];
      const close = key === "link" ? "](https://)" : mark;
      if (
        key !== "link" &&
        start >= mark.length &&
        input.value.slice(start - mark.length, start) === mark &&
        input.value.slice(end, end + mark.length) === mark
      ) {
        input.setRangeText(
          text,
          start - mark.length,
          end + mark.length,
          "select",
        );
      } else {
        text = text || "text";
        input.setRangeText(mark + text + close, start, end);
        const pos = start + mark.length;
        if (key === "link")
          input.setSelectionRange(
            pos + text.length + 2,
            pos + text.length + 10,
          );
        else input.setSelectionRange(pos, pos + text.length);
      }
    }
    input.focus();
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }
  root.onclick = (e) => {
    const { format: key, mode, download } = e.target.dataset;
    if (mode) layout(mode);
    if (key) format(key);
    if (download !== undefined) {
      const a = document.createElement("a");
      a.download = $("h1").textContent.replace(/\.md$/i, "") + ".md";
      a.href = URL.createObjectURL(
        new Blob([input.value], { type: "text/markdown;charset=utf-8" }),
      );
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    }
  };
  input.onkeydown = (e) => {
    const key = { b: "bold", i: "italic", k: "link" }[e.key.toLowerCase()];
    if ((e.ctrlKey || e.metaKey) && key) {
      e.preventDefault();
      format(key);
    }
  };
  input.oninput = () => {
    refresh();
    root.dispatchEvent(
      new CustomEvent("editorchange", {
        bubbles: true,
        detail: { source: input.value },
      }),
    );
  };
  layout(root.clientWidth < 700 ? "Write" : "Split");
  refresh();
});
