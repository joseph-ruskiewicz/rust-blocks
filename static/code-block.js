// The server renders the same Topcoat Code Block used for static commands.
// Dynamic panels bind the clipboard to the live code, not the template's empty text.
(() => {
  if (window.TopcoatCode) return;
  const template = document.createElement("template");
  template.innerHTML = `<!-- code-block -->`;
  const base = template.content.firstElementChild;
  base.classList.add("tb-snippet");
  const header = base.firstElementChild;
  const button = header.querySelector("button");
  const icons = button.querySelectorAll("svg");
  // Discard the template's signal bindings before inserting any clones into the page.
  header.replaceChildren(header.firstElementChild, document.createElement("button"));
  const action = header.lastElementChild;
  action.type = "button";
  action.append(...icons);
  const style = document.createElement("style");
  style.textContent = `<!-- block-styles -->`;
  document.head.append(style);

  async function colorize(code, language) {
    const text = code.textContent;
    try {
      if (language === "sh") await import("/prism-extra.js");
      const syntax = await import("/highlight.js");
      if (code.textContent === text) syntax.highlight(code, text, language);
    } catch {
      // Leave the original text available for copying if syntax assets fail.
    }
  }

  function create(text, language = "sh", highlight = true) {
    const block = base.cloneNode(true);
    const head = block.firstElementChild;
    const copy = head.lastElementChild;
    const code = block.querySelector("code");
    code.parentElement.tabIndex = 0;
    code.textContent = text;
    head.firstElementChild.textContent = language;
    let timer;
    function status(label) {
      clearTimeout(timer);
      copy.title = label;
      copy.setAttribute("aria-label", label);
      if (label !== "Copy code") timer = setTimeout(() => status("Copy code"), 1800);
    }
    status("Copy code");
    copy.onclick = async () => {
      const value = code.textContent;
      try {
        await navigator.clipboard.writeText(value);
        if (code.textContent === value) status("Copied");
      } catch {
        getSelection().selectAllChildren(code);
        status("Selected for copying");
      }
    };
    new MutationObserver(() => status("Copy code")).observe(code, {childList:true});
    if (highlight && text) colorize(code, language);
    return block;
  }

  function upgrade(pre, language, highlight = false) {
    const original = pre.querySelector("code") || pre;
    const block = create(original.textContent, language, highlight);
    const code = block.querySelector("code");
    if (original.id) code.id = original.id;
    if (original.dataset.language) code.dataset.language = original.dataset.language;
    pre.replaceWith(block);
    return block;
  }
  window.TopcoatCode = { create, upgrade, colorize };
})();
