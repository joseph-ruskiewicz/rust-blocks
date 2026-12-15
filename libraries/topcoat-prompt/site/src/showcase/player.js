(() => {
  const root = document.querySelector('#showcase');
  const find = selector => root.querySelector(selector);
  const range = find('input[type=range]');
  const duration = Number(range.max);
  const viewport = find('.viewport');
  const thread = find('.thread');
  const play = find('#play');
  const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const chapters = [
    [0, 'Build AI chat in Rust.', 'Start with a prompt. Keep the conversation in your app.'],
    [4.8, 'Show the work.', 'Stream reasoning and follow a tool call as it runs.'],
    [11.8, 'Stream the answer.', 'Render Markdown and highlight Rust code as it arrives.'],
    [20, 'Plot the result.', 'Put a topcoat-graph chart right inside the answer.'],
    [27.8, 'Try another take.', 'Regenerate a reply and switch between versions.'],
  ];
  const clamp = n => Math.min(1, Math.max(0, n));
  const ease = n => n * n * (3 - 2 * n);
  const question = find('#question').textContent.trim();
  const code = find('#answer [data-slot="code-block"]');
  const chart = find('#graph');
  const count = find('#picker span[aria-hidden=true]');
  const plot = chart.querySelector('[data-chart="plot"] svg:has([data-chart="line"])');

  // Store the original runs once. Seeking backwards restores the same styled text.
  function stream(selector) {
    const walker = document.createTreeWalker(find(selector), NodeFilter.SHOW_TEXT);
    const runs = [];
    let size = 0;
    while (walker.nextNode()) {
      const node = walker.currentNode;
      runs.push({node, text: node.data, offset: size});
      size += node.length;
    }
    return fraction => {
      for (const {node, text, offset} of runs) {
        const part = text.slice(0, Math.max(0, Math.round(size * fraction) - offset));
        if (node.data !== part) node.data = part;
      }
    };
  }
  const thought = stream('#thought');
  const answer = stream('#answer p');
  const rust = stream('#answer pre code');
  const alternate = stream('#second p');
  const show = (selector, active) => {
    const el = find(selector);
    if (el.hidden === active) el.hidden = !active;
  };
  let lastChapter;
  function render(t) {
    const phase = (start, length) => clamp((t - start) / length);
    const chapter = chapters.findLast(([start]) => t >= start);
    if (lastChapter !== chapter) {
      find('h1').textContent = chapter[1];
      find('.caption p').textContent = chapter[2];
      lastChapter = chapter;
    }
    const enter = start => reduced ? Number(t >= start) : ease(phase(start, .45));
    find('.caption').style.opacity = enter(chapter[0] || -1);
    show('.stage', t < 35);
    show('.outro', t >= 35);
    find('.outro').style.opacity = enter(35);
    find('.stage').style.opacity = reduced ? 1 : 1 - ease(phase(34.55, .45));
    range.value = t;
    const stamp = '0:' + String(Math.floor(t)).padStart(2,'0') + ' / 0:40';
    if (find('output').value !== stamp) find('output').value = stamp;
    if (t >= 35) return;
    show('#welcome', t < 4.25);
    show('#compose', t < 4.25);
    const draft = question.slice(0, Math.ceil(question.length * phase(.45, 3.25)));
    if (find('#draft').textContent !== draft) find('#draft').textContent = draft;
    find('#compose button').style.transform = t >= 4 && t < 4.25 ? 'scale(.83)' : '';
    show('#question', t >= 4.25);
    show('#working', t >= 4.85 && t < 7.85);
    thought(phase(5, 2.35));
    show('#done', t >= 7.85);
    show('#running', t >= 8 && t < 10.1);
    show('#complete', t >= 10.1);
    find('#running details').open = t >= 8.35 && t < 10.1;
    find('#complete details').open = t >= 10.1 && t < 11.8;
    show('#answer', t >= 11.8);
    answer(phase(11.8, 2.75));
    code.hidden = t < 14.65;
    rust(phase(14.7, 4.1));
    show('#graph', t >= 20);
    const trace = phase(20.9, 3.5);
    // Clip the SVG as a whole. Non-scaling strokes use screen coordinates,
    // so a dash animation would break into segments on a wide plot.
    plot.style.clipPath = trace === 1 ? 'none' : 'inset(-10% ' + (100 - trace * 100) + '% -10% 0)';
    // Tall screens still have room for code above the chart.
    const space = viewport.clientHeight - (thread.offsetHeight - chart.offsetTop);
    find('#answer').style.opacity = space > 125 ? 1 : 1 - ease(phase(20.4, .6));
    const other = t >= 29.3 && t < 33.4;
    show('#first', t >= 20 && !other);
    find('#first').style.opacity = enter(24.5);
    show('#second', other);
    alternate(phase(29.3, 2.55));
    show('#actions', t >= 20);
    find('#actions').style.opacity = enter(25.2);
    show('#picker', t >= 29.3);
    const version = other ? '2 / 2' : '1 / 2';
    if (count.textContent !== version) count.textContent = version;
    find('#regen').classList.toggle('pressed', t >= 28.4 && t < 29.3);
    find('#picker button').classList.toggle('pressed', t >= 32.8 && t < 33.4);
    // Slide the chart into the conversation without losing the preceding code.
    const bottom = Math.max(0, thread.offsetHeight - viewport.clientHeight);
    const reveal = chart.hidden ? 0 : Math.min(bottom, thread.offsetHeight - chart.offsetTop - 12);
    viewport.scrollTop = bottom - reveal * (1 - (reduced ? 1 : ease(phase(20, .9))));
  }

  let position = 0, start = 0, frame = 0;
  function pause() {
    cancelAnimationFrame(frame);
    frame = 0;
    play.classList.remove('playing');
    play.setAttribute('aria-label', position >= duration ? 'Play again' : 'Play');
  }
  function tick(now) {
    position = Math.min(duration, Math.max(0, (now - start) / 1000));
    render(position);
    if (position >= duration) pause();
    else frame = requestAnimationFrame(tick);
  }
  function resume() {
    pause();
    if (position >= duration) position = 0;
    start = performance.now() - position * 1000;
    play.classList.add('playing');
    play.setAttribute('aria-label', 'Pause');
    frame = requestAnimationFrame(tick);
  }
  play.onclick = () => frame ? pause() : resume();
  find('#replay').onclick = () => { position = 0; resume(); };
  range.oninput = () => {
    position = Number(range.value);
    start = performance.now() - position * 1000;
    render(position);
    if (!frame || position >= duration) pause();
  };
  window.addEventListener('resize', () => render(position));
  render(0);
  if (!reduced) resume();
})();
