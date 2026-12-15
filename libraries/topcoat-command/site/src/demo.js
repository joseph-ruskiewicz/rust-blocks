const desk = document.querySelector(".desk"),
  list = desk.querySelector("ul"),
  form = desk.querySelector("form"),
  input = form.querySelector("input"),
  status = desk.querySelector(".sample [role=status]");
const original = [...list.querySelectorAll("li")].map((li) => ({
  title: li.textContent,
  done: li.querySelector("input").checked,
}));
let tasks = structuredClone(original),
  hide = false;
const historyStack = [];
function save() {
  historyStack.push(structuredClone(tasks));
}
function render(msg) {
  list.replaceChildren();
  for (const t of tasks) {
    if (hide && t.done) continue;
    const li = document.createElement("li"),
      label = document.createElement("label"),
      box = document.createElement("input");
    box.type = "checkbox";
    box.checked = t.done;
    box.onchange = () => {
      save();
      t.done = box.checked;
      render("Checklist updated.");
    };
    label.append(box, t.title);
    li.append(label);
    list.append(li);
  }
  desk.querySelector(".count").textContent =
    tasks.filter((t) => t.done).length + " / " + tasks.length;
  if (msg) status.textContent = msg;
}
form.onsubmit = (e) => {
  e.preventDefault();
  if (!input.value.trim()) return;
  save();
  tasks.push({ title: input.value.trim(), done: false });
  input.value = "";
  form.hidden = true;
  render("Task added.");
};
desk.addEventListener("commandselect", (e) => {
  let msg;
  form.hidden = true;
  switch (e.detail.id) {
    case "new":
      form.hidden = false;
      input.focus();
      msg = "Enter a task name.";
      break;
    case "next": {
      const task = tasks.find((t) => !t.done);
      if (task) {
        save();
        task.done = true;
        msg = "Completed " + task.title;
      } else msg = "All tasks complete.";
      break;
    }
    case "undo":
      if (historyStack.length) {
        tasks = historyStack.pop();
        msg = "Change undone.";
      } else msg = "Nothing to undo.";
      break;
    case "theme":
      msg = desk.classList.toggle("night") ? "Dark mode on." : "Light mode on.";
      break;
    case "filter":
      hide = !hide;
      msg = hide ? "Completed tasks hidden." : "All tasks shown.";
      break;
    case "sort":
      save();
      tasks.sort((a, b) => a.title.localeCompare(b.title));
      msg = "Sorted by name.";
      break;
    case "export": {
      const a = document.createElement("a");
      a.download = "checklist.md";
      a.href = URL.createObjectURL(
        new Blob([
          tasks
            .map((t) => "- [" + (t.done ? "x" : " ") + "] " + t.title)
            .join("\n"),
        ]),
      );
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 2000);
      msg = "Checklist downloaded.";
      break;
    }
    case "reset":
      save();
      tasks = structuredClone(original);
      desk.classList.remove("night");
      hide = false;
      input.value = "";
      msg = "Sample restored.";
      break;
  }
  render(msg);
});
render();
