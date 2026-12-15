// Progressive enhancement for one server-rendered grid per page.
(() => {
  const selector = 'form[data-slot="data-grid"]';
  const target = '[data-grid-region]';
  const widths = new Map();
  let pending, timer;

  function resizeControls(form) {
    const table = form.querySelector('table');
    const headers = [...table.querySelectorAll('th')];
    function setWidth(th, value) {
      const width = Math.max(64, Math.min(800, Math.round(value)));
      widths.set(th.dataset.col, width);
      const sizes = headers.map(h => widths.get(h.dataset.col) ?? h.offsetWidth);
      table.style.tableLayout = 'fixed';
      table.style.width = sizes.reduce((a,b) => a+b, 0) + 'px';
      headers.forEach((h,i) => h.style.width = sizes[i] + 'px');
      th.querySelector('[role=separator]').setAttribute('aria-valuenow', width);
      table.querySelectorAll('td').forEach(td => td.style.overflow = 'hidden');
    }

    for (const th of headers.filter(h => h.hasAttribute('data-col'))) {
      th.style.position = 'relative';
      const handle = document.createElement('span');
      handle.tabIndex = 0;
      handle.setAttribute('role', 'separator');
      handle.setAttribute('aria-label', 'Resize ' + th.querySelector('button').firstChild.textContent.trim());
      handle.setAttribute('aria-orientation', 'vertical');
      handle.setAttribute('aria-valuemin', 64);
      handle.setAttribute('aria-valuemax', 800);
      handle.setAttribute('aria-valuenow', th.offsetWidth);
      handle.style.cssText = 'position:absolute;right:0;top:15%;height:70%;width:12px;cursor:col-resize;touch-action:none;border-right:2px solid currentColor';
      th.append(handle);
      handle.onkeydown = e => {
        if (!['ArrowLeft','ArrowRight'].includes(e.key)) return;
        e.preventDefault();
        setWidth(th, th.offsetWidth + (e.key === 'ArrowLeft' ? -16 : 16));
      };
      handle.onpointerdown = e => {
        const start = th.offsetWidth - e.clientX;
        handle.setPointerCapture(e.pointerId);
        handle.onpointermove = event => setWidth(th, start + event.clientX);
        handle.onlostpointercapture = () => handle.onpointermove = null;
      };
      if (widths.has(th.dataset.col)) setWidth(th, widths.get(th.dataset.col));
    }
  }

  function enhance(form) {
    if (!form) return;
    form.querySelectorAll('[data-manual]').forEach(button => button.hidden = true);
    resizeControls(form);
    const search = form.querySelector('[name=q]');
    const region = form.closest(target) || form;
    function cancel() {
      clearTimeout(timer);
      pending?.abort();
      form.removeAttribute('aria-busy');
    }

    async function update(button, keepPage = false) {
      cancel();
      const data = new FormData(form);
      if (button?.name) data.set(button.name, button.value);
      if (keepPage) data.set('page', form.dataset.page);
      const url = new URL(location.href);
      url.search = new URLSearchParams(data);
      const request = pending = new AbortController();
      form.setAttribute('aria-busy', 'true');
      try {
        const response = await fetch(url, {signal: request.signal});
        if (!response.ok || response.redirected) throw Error();
        const doc = new DOMParser().parseFromString(await response.text(), 'text/html');
        if (request.signal.aborted || !form.isConnected) return;
        const next = doc.querySelector(region === form ? selector : target);
        if (!next?.matches(selector) && !next?.querySelector(selector)) throw Error();
        const active = document.activeElement;
        const cursor = search.selectionStart;
        const scroll = form.querySelector('table').parentElement.scrollLeft;
        const open = form.querySelector('details')?.open;
        region.replaceWith(next);
        const fresh = document.querySelector(selector);
        if (open && fresh.querySelector('details')) fresh.querySelector('details').open = true;
        enhance(fresh);
        fresh.querySelector('table').parentElement.scrollLeft = scroll;
        if (active?.name) {
          const control = [...fresh.elements].find(el => el.name === active.name &&
            (el.name !== 'order' || el.closest('th').dataset.col === active.closest('th').dataset.col) &&
            (el.name !== 'page' || el.textContent === active.textContent));
          control?.focus({preventScroll:true});
          if (active === search) control?.setSelectionRange(cursor,cursor);
        }
        history.replaceState(null, '', url);
      } catch {
        if (!request.signal.aborted) location.assign(url);
      }
    }
    search.addEventListener('input', () => {
      cancel();
      timer = setTimeout(() => update(), 220);
    });
    form.addEventListener('change', e => {
      if (e.target !== search) update(null, e.target.type === 'checkbox');
    });
    form.addEventListener('submit', e => {
      if (e.submitter?.hasAttribute('formaction')) return;
      e.preventDefault();
      update(e.submitter);
    });
  }
  enhance(document.querySelector(selector));
})();
