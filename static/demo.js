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
$('form').onsubmit = event => {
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
