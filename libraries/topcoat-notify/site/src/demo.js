const send = (detail) =>
  document
    .querySelector(".tn")
    .dispatchEvent(new CustomEvent("notify", { detail }));
const examples = [
  ["Changes saved", "Your draft is up to date."],
  ["New comment", "Mira left a note on your draft."],
  ["Connection unstable", "Your changes are queued."],
  ["Upload failed", "Check the file size and try again."],
];
let sequence = 0;
document
  .querySelectorAll(".composer div button")
  .forEach(
    (button, i) =>
      (button.onclick = () =>
        send({
          id: "sample" + sequence++,
          kind: button.textContent.toLowerCase(),
          title: examples[i][0],
          message: examples[i][1],
        })),
  );
document.querySelector("#export").onclick = (e) => {
  const button = e.currentTarget;
  button.disabled = true;
  let progress = 0;
  const update = () =>
    send({
      id: "export",
      progress,
      kind: progress === 100 ? "success" : "info",
      title: progress === 100 ? "Export complete" : "Exporting report",
      message: "report.csv · " + progress + "%",
    });
  update();
  const timer = setInterval(() => {
    progress += 10;
    update();
    if (progress === 100) {
      clearInterval(timer);
      button.disabled = false;
    }
  }, 300);
};
