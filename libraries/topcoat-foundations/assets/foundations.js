(() => {
  const all = (selector, root = document) => [...root.querySelectorAll(selector)];
  for (const root of all(".tf-toast")) {
    const panel = root.querySelector("[role=status] > div");
    const trigger = root.querySelector("[data-show-toast]");
    const showLabel = trigger.textContent;
    let timer;
    function dismiss() {
      clearTimeout(timer);
      trigger.textContent = showLabel;
      if (panel.contains(document.activeElement)) trigger.focus();
      panel.hidden = true;
    }
    function schedule() {
      clearTimeout(timer);
      if (!panel.hidden && +root.dataset.duration && !panel.matches(":hover, :focus-within"))
        timer = setTimeout(dismiss, +root.dataset.duration);
    }
    trigger.onclick = () => {
      if (!panel.hidden) return dismiss();
      panel.hidden = false;
      trigger.textContent = "Hide toast";
      schedule();
    };
    document.addEventListener("click", event => {
      if (!panel.hidden && !panel.contains(event.target) && !trigger.contains(event.target))
        dismiss();
    }, true);
    document.addEventListener("keydown", event => {
      if (event.key === "Escape" && !event.defaultPrevented && !panel.hidden) dismiss();
    });
    panel.querySelector("button").onclick = dismiss;
    panel.onmouseenter = panel.onfocusin = () => clearTimeout(timer);
    panel.onmouseleave = panel.onfocusout = () => queueMicrotask(schedule);
  }
  for (const input of all(".tf-range")) {
    const sync = () => input.parentElement.querySelector("output").value = input.value;
    input.addEventListener("input", sync);
    input.form?.addEventListener("reset", () => requestAnimationFrame(sync));
    sync();
  }
  for (const input of all(".tf-input_otp")) {
    input.addEventListener("input", () => {
      if (/\D/.test(input.value)) input.value = input.value.replace(/\D/g, "");
    });
    input.addEventListener("paste", e => {
      e.preventDefault();
      input.value = e.clipboardData.getData("text").replace(/\D/g, "").slice(0,input.maxLength);
      input.dispatchEvent(new Event("input", { bubbles:true }));
    });
  }
  for (const root of all(".tf-carousel")) {
    const slides = [...root.querySelector("[data-slides]").children];
    const controls = root.querySelector("[data-controls]");
    controls.hidden = slides.length < 2;
    if (!slides.length) continue;
    let index = 0;
    function move(step) {
      index = (index + step + slides.length) % slides.length;
      slides.forEach((slide,i) => slide.hidden = i !== index);
      controls.querySelector("span").textContent = (index+1) + " / " + slides.length;
    }
    for (const button of all("[data-step]", controls))
      button.onclick = () => move(Number(button.dataset.step));
    controls.onkeydown = e => {
      if (["ArrowLeft","ArrowRight"].includes(e.key)) {
        e.preventDefault();
        move((e.key === "ArrowRight" ? 1 : -1) * (getComputedStyle(root).direction === "rtl" ? -1 : 1));
      }
    };
    move(0);
  }
  for (const root of all(".tf-menubar,.tf-context_menu")) {
    const triggers = all("[aria-haspopup=menu]",root);
    const bar = root.matches(".tf-menubar");
    for (const [i,trigger] of triggers.entries()) {
      const menu = trigger.nextElementSibling;
      const items = [...menu.children];
      const opened = () => menu.matches(":popover-open");
      function open(event, last = false) {
        if (!items.length) return;
        if (!opened()) menu.showPopover();
        const rect = trigger.getBoundingClientRect();
        const pointer = event?.type === "contextmenu" && event.button === 2;
        const x = pointer ? event.clientX : rect.left;
        const y = pointer ? event.clientY : rect.bottom;
        menu.style.left = Math.max(0,Math.min(x,innerWidth-menu.offsetWidth)) + "px";
        menu.style.top = Math.max(0,Math.min(y,innerHeight-menu.offsetHeight)) + "px";
        items.at(last ? -1 : 0).focus();
      }
      menu.ontoggle = () => trigger.setAttribute("aria-expanded", String(opened()));
      trigger.onclick = e => opened() ? menu.hidePopover() : open(e);
      if (!bar) trigger.oncontextmenu = e => { e.preventDefault(); open(e); };
      trigger.onfocus = () => {
        if (bar) triggers.forEach(t => t.tabIndex = t === trigger ? 0 : -1);
      };
      trigger.onkeydown = menu.onkeydown = e => {
        const k = e.key;
        const inside = menu.contains(e.target);
        if (k === "Escape" && opened()) {
          menu.hidePopover();
          trigger.focus();
        } else if (k === "Tab") {
          if (opened()) { menu.hidePopover(); trigger.focus(); }
          return;
        } else if (bar && ["ArrowLeft","ArrowRight"].includes(k)) {
          const delta = (k === "ArrowRight" ? 1 : -1) * (getComputedStyle(root).direction === "rtl" ? -1 : 1);
          const next = triggers.at((i+delta)%triggers.length);
          next.focus();
          if (inside) next.click();
        } else if (k === "Home" || k === "End") {
          (inside ? items : triggers).at(k === "Home" ? 0 : -1)?.focus();
        } else if (k === "ArrowDown" || k === "ArrowUp") {
          if (inside) items.at((items.indexOf(e.target)+(k==="ArrowDown"?1:-1))%items.length).focus();
          else open(e,k === "ArrowUp");
        } else return;
        e.preventDefault();
      };
      for (const item of items) item.onclick = () => {
        menu.hidePopover();
        trigger.focus();
        root.dispatchEvent(new CustomEvent("menuaction", {
          bubbles:true, detail:{ menu:trigger.textContent, action:item.textContent }
        }));
      };
    }
  }
})();
