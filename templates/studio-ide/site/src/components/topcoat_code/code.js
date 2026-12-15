(() => {
  "use strict";
  for (const box of document.querySelectorAll(".tce")) {
    const el = box.querySelector("textarea"),
      paint = box.querySelector(".tce-tokens"),
      lines = box.querySelector(".tce-lines"),
      status = box.querySelector(".tce-foot span:last-child"),
      language = box.querySelector(".tce-foot span"),
      search = box.querySelector(".tce-search"),
      counter = search.querySelector("output");
    const [find, replacement] = search.querySelectorAll("input"),
      [next, replace, all, close] = search.querySelectorAll("button");
    function sync() {
      paint.scrollTop = lines.scrollTop = el.scrollTop;
      paint.scrollLeft = el.scrollLeft;
    }
    function cursor() {
      const before = el.value.slice(0, el.selectionStart).split("\n");
      status.textContent =
        "Ln " +
        before.length +
        "   Col " +
        (Array.from(before.at(-1)).length + 1);
    }
    function matches() {
      const hits = [];
      if (find.value)
        for (
          let i = 0;
          (i = el.value.indexOf(find.value, i)) !== -1;
          i += find.value.length
        )
          hits.push(i);
      counter.textContent = hits.length + " matches";
      next.disabled = replace.disabled = all.disabled = !hits.length;
      return hits;
    }
    function draw() {
      const text = el.value,
        n = text.split("\n").length;
      lines.textContent = Array.from({ length: n }, (_, i) => i + 1).join("\n");
      box.style.setProperty(
        "--gutter",
        Math.max(4, String(n).length + 2) + "ch",
      );
      const tokens = document.createDocumentFragment();
      let at = 0;
      if (language.textContent !== "Plain text" && text.length < 200000) {
        const re =
          /\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|"(?:\\.|[^"\\\n])*"|\b(?:let|fn|const|var|mut|pub|mod|use|struct|enum|impl|for|while|loop|in|match|if|else|return|true|false|function|export|import|async|await|new|class|from|self|type|as|move)\b|\b(?:\d+\.?\d*|[A-Z]\w*|[iu](?:8|16|32|64|size)|bool|str)\b|\b[a-z_]\w*!?(?=\()/g;
        for (const m of text.matchAll(re)) {
          tokens.append(text.slice(at, m.index));
          const t = document.createElement("span"),
            v = m[0];
          t.className = v.startsWith("/")
            ? "comment"
            : v.startsWith('"')
              ? "string"
              : text[m.index + v.length] === "("
                ? "call"
                : /^[A-Z0-9]/.test(v)
                  ? "value"
                  : "keyword";
          t.textContent = v;
          tokens.append(t);
          at = m.index + v.length;
        }
      }
      tokens.append(text.slice(at) + "\n");
      paint.replaceChildren(tokens);
      cursor();
      matches();
      sync();
    }
    function changed() {
      draw();
      box.dispatchEvent(
        new CustomEvent("codechange", {
          bubbles: true,
          detail: { text: el.value },
        }),
      );
    }
    function choose(i) {
      el.focus();
      el.setSelectionRange(i, i + find.value.length);
      const line = el.value.slice(0, i).split("\n").length;
      el.scrollTop = Math.max(
        0,
        line * parseFloat(getComputedStyle(el).lineHeight) -
          el.clientHeight / 2,
      );
      sync();
      cursor();
    }
    function advance() {
      const hits = matches();
      if (hits.length)
        choose(hits.find((i) => i >= el.selectionEnd) ?? hits[0]);
    }
    function open() {
      search.hidden = false;
      const selected = el.value.slice(el.selectionStart, el.selectionEnd);
      if (selected) find.value = selected;
      find.focus();
      find.select();
      matches();
    }
    box.querySelector(".tce-head button").onclick = open;
    close.onclick = () => {
      search.hidden = true;
      el.focus();
    };
    next.onclick = advance;
    replace.onclick = () => {
      if (!find.value) return;
      if (el.value.slice(el.selectionStart, el.selectionEnd) !== find.value)
        advance();
      if (el.value.slice(el.selectionStart, el.selectionEnd) !== find.value)
        return;
      el.setRangeText(
        replacement.value,
        el.selectionStart,
        el.selectionEnd,
        "end",
      );
      changed();
      advance();
    };
    all.onclick = () => {
      if (find.value) {
        el.value = el.value.split(find.value).join(replacement.value);
        changed();
      }
    };
    find.oninput = matches;
    find.onkeydown = (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        advance();
      }
    };
    box.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "f") {
        e.preventDefault();
        open();
      }
      if (e.key === "Escape" && !search.hidden) close.click();
    });
    el.onscroll = sync;
    el.oninput = changed;
    for (const event of ["keyup", "click", "select"])
      el.addEventListener(event, cursor);
    box.addEventListener("codeopen", (e) => {
      const { text, name } = e.detail;
      if (typeof text !== "string" || typeof name !== "string") return;
      el.value = text;
      el.setSelectionRange(0, 0);
      el.scrollTop = el.scrollLeft = 0;
      box.querySelector("strong").textContent = name;
      language.textContent = /\.rs$/i.test(name)
        ? "Rust"
        : /\.[mc]?js$/i.test(name)
          ? "JavaScript"
          : "Plain text";
      draw();
    });
    draw();
  }
})();
