const $ = selector => document.querySelector(selector);
const samples = [...document.querySelectorAll('.dataset')];
const prompts = [...document.querySelectorAll('.prompts button')];
const modes = [...document.querySelectorAll('.toggle button')];
let selected = 0, mode = 0, timer;

function chartType(index) {
  mode = index;
  modes.forEach((button,i) => button.setAttribute('aria-pressed', i === mode));
  for (const sample of samples) {
    [...sample.children].forEach((plot,i) => plot.hidden = i !== mode);
  }
}

function show(index, question, animate = true) {
  clearTimeout(timer);
  selected = index;
  const {name,summary} = samples[index].dataset;
  $('#question').textContent = question || samples[index].dataset.question;
  $('#metric').textContent = 'Daily ' + (index === 2 ? name : name.toLowerCase());
  prompts.forEach((button,i) => button.setAttribute('aria-pressed', index === i));
  samples.forEach((sample,i) => sample.hidden = index !== i);
  const finish = () => {
    $('#answer').textContent = summary.replace(/\d{4,}/g, n => Number(n).toLocaleString('en-US'));
    $('#graph').style.visibility = 'visible';
  };
  if (animate && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    $('#answer').textContent = 'Comparing monthly totals…';
    $('#graph').style.visibility = 'hidden';
    timer = setTimeout(finish, 480);
  } else finish();
}

prompts.forEach((button,i) => button.onclick = () => show(i));
modes.forEach((button,i) => button.onclick = () => chartType(i));
$('#play').onclick = () => show(selected, $('#question').textContent);
const input = $('textarea');
input.oninput = () => input.setCustomValidity('');
$('#prompt form').onsubmit = event => {
  event.preventDefault();
  const text = input.value.trim();
  const metric = [/download|install/i,/sign[ -]?up|registration/i,/error|failure/i].findIndex(re => re.test(text));
  const type = [/\barea/i,/\bbar/i,/\bline/i].findIndex(re => re.test(text));
  if (metric < 0 && type < 0) {
    input.setCustomValidity('Try downloads, signups or API errors. You can also ask for bars, lines or an area chart.');
    input.reportValidity();
    return;
  }
  if (type >= 0) chartType(type);
  show(metric >= 0 ? metric : selected, text);
  input.value = '';
  $('#prompt').scrollIntoView({block:'nearest'});
};
show(0, null, false);
$('#theme').onclick=()=>{
  const dark=document.documentElement.classList.toggle('dark');
  $('#theme').setAttribute('aria-pressed',dark);
};
$('#copy').onclick=async()=>{
  try{
    await navigator.clipboard.writeText($('#start pre').textContent);
    $('#copy').textContent='Copied';
  }catch{
    window.getSelection().selectAllChildren($('#start pre'));
    $('#copy').textContent='Selected';
  }
  setTimeout(()=>$('#copy').textContent='Copy',1800);
};

const choices = [...document.querySelectorAll('.choices button')];
for (const choice of choices) {
  choice.onclick = () => {
    for (const button of choices) {
      button.setAttribute('aria-pressed', button === choice);
      document.getElementById(button.getAttribute('aria-controls')).hidden = button !== choice;
    }
  };
}
const versions = [...document.querySelectorAll('.version')];
versions.forEach((version,index) => {
  for (const [direction,delta] of [['next',1],['previous',-1]]) {
    version.querySelector('.'+direction).onclick = () => {
      const target = versions[index+delta];
      if (!target) return;
      version.hidden = true;
      target.hidden = false;
      const focus = target.querySelector('.'+direction+':enabled') || target.querySelector('button:enabled');
      focus.focus({preventScroll:true});
    };
  }
});

// Static hosting has no query handler. Use the rows rendered by topcoat-grid.
function setupMetrics(form) {
  const body = form.querySelector('tbody');
  const rows = [...body.rows];
  const headers = [...form.querySelectorAll('th[data-col]')];
  const keys = headers.map(h => h.dataset.col);
  const month = form.elements.filter_month;
  const search = form.elements.q;
  const [previous, next] = form.querySelectorAll('button[name=page]:not([data-manual])');
  const status = form.querySelector('[aria-live]');
  const pageSize = 6;
  let page = 1, sort = -1, direction = 1, results;

  form.querySelectorAll('[data-manual]').forEach(el => el.hidden = true);
  month.options[0].textContent = 'Both months';
  const empty = body.insertRow();
  empty.insertCell().textContent = 'No matching days. Try another search or month.';

  function render() {
    const term = search.value.trim().toLowerCase();
    results = rows.filter(row =>
      (!month.value || row.cells[keys.indexOf('month')].textContent === month.value) &&
      [...row.cells].some(cell => cell.textContent.toLowerCase().includes(term)));
    if (sort !== -1) {
      results.sort((a,b) => direction * a.cells[sort].textContent.localeCompare(
        b.cells[sort].textContent, 'en', {numeric:true}));
    }
    headers.forEach((header,i) => {
      if (i === sort) header.setAttribute('aria-sort', direction > 0 ? 'ascending' : 'descending');
      else header.removeAttribute('aria-sort');
      header.querySelector('span').textContent = i !== sort ? '↕' : direction > 0 ? '↑' : '↓';
      header.hidden = form.elements['show_' + keys[i]]?.checked === false;
    });
    const pages = Math.max(1, Math.ceil(results.length / pageSize));
    page = Math.max(1, Math.min(page, pages));
    const visible = results.slice((page-1)*pageSize, page*pageSize);
    visible.forEach(row => headers.forEach((h,i) => row.cells[i].hidden = h.hidden));
    empty.cells[0].colSpan = headers.filter(h => !h.hidden).length;
    body.replaceChildren(...(visible.length ? visible : [empty]));
    status.textContent = results.length + (results.length === 1 ? ' day' : ' days') + ' · Page ' + page + ' of ' + pages;
    previous.disabled = page === 1;
    next.disabled = page === pages;
    $('#csv').disabled = !results.length;
  }

  form.onsubmit = e => {
    e.preventDefault();
    const button = e.submitter;
    if (button?.name === 'order') {
      const index = headers.indexOf(button.closest('th'));
      direction = index === sort ? -direction : 1;
      sort = index;
      page = 1;
    } else if (button === next) page++;
    else if (button === previous) page--;
    render();
  };
  search.oninput = month.onchange = () => { page = 1; render(); };
  form.querySelector('details').onchange = () => {
    if (headers[sort] && !form.elements['show_' + keys[sort]]?.checked && sort !== 0) sort = -1;
    render();
  };
  $('#csv').onclick = () => {
    const labels = headers.map(h => h.querySelector('button').firstChild.textContent.trim());
    const data = results.map(row => [...row.cells].map(c => c.textContent));
    const csv = [labels, ...data].map(row => row.filter((_,i) => !headers[i].hidden)
      .map(value => '"' + value.replaceAll('"','""') + '"').join(',')).join('\r\n');
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([csv], {type:'text/csv;charset=utf-8'}));
    link.download = 'daily-metrics.csv';
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };
  render();
}
setupMetrics($('#grid form'));
