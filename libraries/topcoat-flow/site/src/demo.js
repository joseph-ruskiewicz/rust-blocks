document.querySelector("#reset").onclick = () => location.reload();
document.querySelector("#run").onclick = () =>
  document.querySelector("[data-flow]").dispatchEvent(new Event("flowrun"));
