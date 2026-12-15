document.querySelectorAll(".tup").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    pick = $("input"),
    drop = $(".tup-drop"),
    list = $("ol"),
    send = $("[data-send]"),
    clear = $("[data-clear]"),
    status = $("[role=status]"),
    max = Number(root.dataset.max),
    limit = Number(root.dataset.count);
  const entries = [];
  let sample = 0;
  function update(message) {
    const done = entries.filter((e) => e.state === "Complete").length;
    const active = entries.some((e) => e.xhr);
    send.disabled =
      active ||
      !entries.some((e) => ["Ready", "Failed", "Cancelled"].includes(e.state));
    clear.disabled = !entries.length || active;
    status.textContent =
      message ||
      (entries.length
        ? done +
          " of " +
          entries.length +
          " complete · " +
          limit +
          " files maximum"
        : "No files selected.");
    root.dispatchEvent(
      new CustomEvent("uploadchange", {
        bubbles: true,
        detail: {
          files: entries.map(({ file, state, percent }) => ({
            name: file.name,
            size: file.size,
            state,
            percent,
          })),
        },
      }),
    );
  }
  function paint(e, state, percent = 0) {
    e.state = state;
    e.percent = percent;
    e.row.dataset.state = state;
    e.row.querySelector("progress").value = percent;
    e.row.querySelector("small").textContent =
      (e.file.size / 1024).toFixed(1) +
      " KiB · " +
      state +
      (e.xhr ? " " + percent + "%" : "");
    e.row.querySelector("button").textContent = e.xhr ? "Cancel" : "Remove";
  }
  function remove(e) {
    if (e.xhr) {
      e.xhr.abort();
      return;
    }
    const i = entries.indexOf(e);
    if (i < 0) return;
    entries.splice(i, 1);
    e.row.remove();
    if (e.url) URL.revokeObjectURL(e.url);
    update();
  }
  function add(files) {
    let message;
    for (const file of files) {
      if (entries.length >= limit) {
        message = "Queue full. Remove a file first.";
        break;
      }
      if (!file.size || file.size > max) {
        message =
          file.name + ": " + (!file.size ? "Empty file." : "File too large.");
        continue;
      }
      if (!pick.accept.split(",").includes(file.type)) {
        message = file.name + ": Unsupported type.";
        continue;
      }
      if (
        entries.some(
          (e) =>
            e.file.name === file.name &&
            e.file.size === file.size &&
            e.file.lastModified === file.lastModified,
        )
      ) {
        message = "That file is already in the queue.";
        continue;
      }
      const row = document.createElement("li"),
        e = { file, row };
      row.innerHTML =
        '<span class="tup-thumbnail"></span><div><strong></strong><small></small><progress max="100"></progress></div><button type="button"></button>';
      row.querySelector("strong").textContent = file.name;
      row.querySelector("progress").setAttribute("aria-label", file.name);
      const thumb = row.firstElementChild;
      if (["image/png", "image/jpeg"].includes(file.type)) {
        const img = new Image();
        img.alt = "";
        e.url = URL.createObjectURL(file);
        img.src = e.url;
        thumb.append(img);
      } else
        thumb.textContent = file.type === "application/pdf" ? "PDF" : "TXT";
      row.querySelector("button").onclick = () => remove(e);
      entries.push(e);
      list.append(row);
      paint(e, "Ready");
    }
    update(message);
  }
  function upload(e) {
    return new Promise((resolve) => {
      const xhr = (e.xhr = new XMLHttpRequest());
      function end(state) {
        if (e.xhr !== xhr) return;
        e.xhr = null;
        paint(e, state, state === "Complete" ? 100 : 0);
        update();
        resolve();
      }
      xhr.upload.onprogress = (ev) => {
        if (e.xhr === xhr && ev.lengthComputable) {
          paint(e, "Sending", Math.round((ev.loaded * 100) / ev.total));
          update();
        }
      };
      xhr.onabort = () => end("Cancelled");
      xhr.onerror = xhr.ontimeout = () => end("Failed");
      xhr.onload = () =>
        end(
          xhr.status >= 200 && xhr.status < 300
            ? "Complete"
            : xhr.status === 413 || xhr.status === 422
              ? "Rejected"
              : "Failed",
        );
      try {
        const endpoint = new URL(root.dataset.endpoint, location.href);
        if (endpoint.origin !== location.origin) throw Error();
        xhr.open("POST", endpoint);
        xhr.timeout = 60000;
        xhr.setRequestHeader("Content-Type", "application/octet-stream");
        paint(e, "Sending");
        update();
        xhr.send(e.file);
      } catch {
        end("Failed");
      }
    });
  }
  $("[data-choose]").onclick = () => pick.click();
  pick.onchange = () => {
    add(pick.files);
    pick.value = "";
  };
  const example = $("[data-sample]");
  if (example)
    example.onclick = () =>
      add([
        new File(
          ["Project notes\n".repeat(512)],
          "notes-" + ++sample + ".txt",
          { type: "text/plain" },
        ),
      ]);
  drop.ondragover = (e) => {
    e.preventDefault();
    drop.classList.add("over");
  };
  drop.ondragleave = () => drop.classList.remove("over");
  drop.ondrop = (e) => {
    e.preventDefault();
    drop.classList.remove("over");
    add(e.dataTransfer.files);
  };
  clear.onclick = () => entries.slice().forEach(remove);
  send.onclick = async () => {
    for (const e of entries.filter((e) =>
      ["Ready", "Failed", "Cancelled"].includes(e.state),
    )) {
      if (entries.includes(e)) await upload(e);
    }
  };
});
