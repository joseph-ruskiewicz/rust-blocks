document.querySelectorAll(".tb-drawer").forEach((root) => {
  const $ = (s) => root.querySelector(s),
    el = (parent, tag, text = "") => {
      const n = document.createElement(tag);
      n.textContent = text;
      parent.append(n);
      return n;
    },
    fmt = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

  const open = $(".launch"),
    panel = $(".panel"),
    cancel = $(".cancel");
  let result = "Dismissed";
  panel.id = "panel-" + Math.random().toString(36).slice(2);
  open.setAttribute("aria-controls", panel.id);
  open.setAttribute("aria-haspopup", "dialog");
  open.onclick = () => {
    result = "Dismissed";
    panel.showModal();
    open.ariaExpanded = "true";
    cancel.focus();
  };
  function finish() {
    open.ariaExpanded = "false";
    $("output").textContent = result;
    open.focus();
    root.dispatchEvent(
      new CustomEvent("drawerchange", { bubbles: true, detail: result }),
    );
  }
  panel.onclose = finish;
  const hide = () => panel.close();
  cancel.onclick = hide;
  $(".primary").onclick = () => {
    result = $(".primary").textContent;
    hide();
  };
});
