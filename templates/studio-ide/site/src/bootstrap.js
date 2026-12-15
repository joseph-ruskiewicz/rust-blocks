// Read the server-rendered entries before the file browser builds its list.
const studioEntries = Array.from(
  document.querySelectorAll(".tfm-list > [data-path]"),
  (node, id) => {
    const text = node.querySelector("pre").textContent;
    return {
      id,
      original: node.dataset.path,
      path: node.dataset.path,
      folder: node.dataset.folder === "true",
      text,
      saved: text,
    };
  },
);
