(() => {
  "use strict";
  const $ = (s) => document.querySelector(s);
  const pdf = $(".tb-pdf"),
    image = $(".tb-image"),
    pad = $(".tb-signature");
  const notes = $(".ted textarea"),
    initial = notes.value;
  const say = (text) => ($("#tip").textContent = text);
  const fire = (element, type, detail) =>
    element.dispatchEvent(new CustomEvent(type, { detail }));
  let seq = 0,
    marks = 0;
  function record(title, message) {
    fire($(".tn"), "notify", {
      id: String(++seq),
      title,
      message,
      kind: "success",
    });
    say(title + " · " + message);
  }
  const hints = {
    sign: "Draw or type a signature, then place it on the page.",
    photo: "Drag across the image to crop it before placing.",
    notes: "Download these notes separately from your PDF.",
    local: "Opening another PDF clears the current page marks.",
    activity: "This history lasts until you reload the page.",
  };
  const tabs = document.querySelectorAll("#review nav button");
  function show(key) {
    for (const b of tabs) {
      const id = b.getAttribute("aria-controls");
      b.setAttribute("aria-pressed", String(id === key));
      document.getElementById(id).hidden = id !== key;
    }
    say(hints[key]);
  }
  for (const b of tabs) b.onclick = () => show(b.getAttribute("aria-controls"));
  function stamp(data) {
    fire(pdf, "pdfstamp", data);
    say(
      "Click the page to place the mark. Choose a different annotation mode to cancel.",
    );
    $(".tb-pdf .sheet").scrollIntoView({ block: "nearest" });
  }
  pad.addEventListener(
    "signaturechange",
    (e) => ($("#place-sign").disabled = e.detail.empty),
  );

  pad.addEventListener("signatureexport", (e) => {
    if (placing) {
      placing = false;
      stamp(e.detail);
    }
  });
  let placing = false;
  $("#place-sign").onclick = () => {
    placing = true;
    fire(pad, "signaturerequest");
  };
  $("#place-photo").onclick = () => {
    if ($(".tb-image [data-export]").disabled)
      return say("Choose a valid image and size first.");
    stamp($(".tb-image canvas").toDataURL());
  };
  pdf.addEventListener("pdfopenend", (e) => {
    marks = 0;
    record("Opened " + e.detail.name, e.detail.pages + " pages");
    say(hints.sign);
  });
  pdf.addEventListener("pdfpage", (e) => {
    const m = e.detail.marks;
    if (m !== marks)
      record(m > marks ? "Mark placed" : "Mark removed", m + " in document");
    marks = m;
  });
  pdf.addEventListener("pdfsaved", (e) =>
    record("Saved PDF", e.detail.marks + " marks included"),
  );
  const input = $(".tup input"),
    drop = $(".tup-drop");
  input.multiple = false;
  $(".tup-drop h2").textContent = "Drop a PDF or image";
  $(".tup [data-choose]").textContent = "Choose file";
  $(".tup [data-choose]").onclick = () => input.click();
  function open(file) {
    if (!file) return;
    if (file.size > Number($(".tup").dataset.max))
      return say("Choose a file up to 25 MiB.");
    if (file.type === "application/pdf") {
      if (
        marks &&
        !confirm("Discard the current marks and open another document?")
      )
        return;
      fire(pdf, "pdfopen", file);
      show("sign");
    } else if (["image/png", "image/jpeg"].includes(file.type)) {
      show("photo");
      fire(image, "imageopen", file);
    } else say("Choose a PDF, PNG or JPEG.");
  }
  for (const picker of [input, $(".tb-pdf input[type=file]")]) {
    picker.onchange = () => {
      open(picker.files[0]);
      picker.value = "";
    };
  }
  drop.ondragover = (e) => e.preventDefault();
  drop.ondrop = (e) => {
    e.preventDefault();
    open(e.dataTransfer.files[0]);
  };
  $(".tfm").addEventListener("fileopen", (e) => {
    notes.value += "\n- " + e.detail.text + "\n";
    notes.oninput();
    show("notes");
    notes.focus();
  });
  notes.oninput = () => {
    $(".ted-count").textContent = notes.value.length + " characters";
    $("#changes").hidden = true;
  };
  notes.oninput();
  $(".ted [data-download]").onclick = () => {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(
      new Blob([notes.value], { type: "text/markdown" }),
    );
    link.download = "review.md";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 30000);
    record("Downloaded notes", "review.md");
  };
  $("#compare").onclick = () => {
    const form = $(".tdf form"),
      [before, after] = form.querySelectorAll("textarea");
    before.value = initial;
    after.value = notes.value;
    $("#changes").hidden = false;
    form.requestSubmit();
  };
})();
