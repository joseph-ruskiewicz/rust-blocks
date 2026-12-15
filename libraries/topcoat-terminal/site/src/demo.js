(() => {
  "use strict";
  const consoleRoot = document.querySelector(".tcsh");
  const write = (detail) =>
    consoleRoot.dispatchEvent(new CustomEvent("terminalwrite", { detail }));
  let timer;
  consoleRoot.addEventListener("terminalcommand", ({ detail: { command } }) => {
    if (command === "clear") {
      clearInterval(timer);
      consoleRoot.dispatchEvent(new Event("terminalclear"));
      return;
    }
    if (command === "help")
      return write("help   ls   build   colors   echo <text>   clear\n");
    if (command === "ls") return write("Cargo.toml   README.md   src/\n");
    if (command === "colors")
      return write(
        Array.from(
          { length: 7 },
          (_, i) => "\x1b[" + (31 + i) + "mColor " + (31 + i),
        ).join("  ") + "\x1b[0m\n",
      );
    if (command.startsWith("echo ")) return write(command.slice(5) + "\n");
    if (command === "build") {
      clearInterval(timer);
      let i = 0;
      const lines = [
        "\x1b[36mChecking\x1b[0m  workspace",
        "Compiling studio",
        "Bundling assets",
        "\x1b[32mFinished\x1b[0m   3 tasks complete",
      ];
      timer = setInterval(() => {
        write(lines[i++] + "\n");
        if (i === lines.length) clearInterval(timer);
      }, 300);
      return;
    }
    write("Unknown command. Type help.\n");
  });
  document.querySelectorAll(".examples button").forEach(
    (b) =>
      (b.onclick = () => {
        consoleRoot.querySelector("input").value = b.textContent;
        consoleRoot.querySelector("form").requestSubmit();
      }),
  );
})();
