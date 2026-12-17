(() => {
  const gallery = document.querySelector(".fb-gallery");
  const search = gallery.querySelector("input[type=search]");
  if (search) {
    search.oninput = () => {
      const q = search.value.trim().toLowerCase().replace(/[ _-]+/g,"");
      for (const card of gallery.querySelectorAll(".fb-sample"))
        card.hidden = !card.id.replaceAll("_","").includes(q);
      for (const group of gallery.querySelectorAll("#extensions,#built-ins"))
        group.hidden = !group.querySelector(".fb-sample:not([hidden])");
      gallery.querySelector("[data-no-results]").hidden = !!gallery.querySelector(".fb-sample:not([hidden])");
    };
    for (const link of gallery.querySelectorAll(".fb-tools a"))
      link.onclick = () => { search.value = ""; search.oninput(); };
  }
  gallery.onclick = async e => {
    const copy = e.target.closest(".fb-copy");
    if (copy) {
      const status = copy.querySelector("span");
      try {
        await navigator.clipboard.writeText(copy.querySelector("code").textContent);
        status.textContent = "Copied";
      } catch {
        getSelection().selectAllChildren(copy.querySelector("code"));
        status.textContent = "Selected";
      }
      setTimeout(() => status.textContent = "Copy", 1600);
    }
    if (e.target.matches("[data-open]")) e.target.nextElementSibling.showModal();
    if (e.target.closest(".tf-button_group"))
      for (const b of gallery.querySelectorAll(".tf-button_group button"))
        b.setAttribute("aria-pressed",String(b === e.target));
  };
  gallery.addEventListener("menuaction", e => {
    let output = e.target.parentElement.querySelector("output");
    if (!output) {
      output = document.createElement("output");
      e.target.after(output);
    }
    output.textContent = e.detail.action + " selected";
  });
})();
