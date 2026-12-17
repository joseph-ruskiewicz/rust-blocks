(() => {
  const $ = (s) => document.querySelector(s),
    fire = (el, type, detail) =>
      el.dispatchEvent(new CustomEvent(type, { detail }));
  const builder = $(".tb-databuilder"),
    query = $(".tb-query"),
    inspector = $(".tb-inspector");
  let results = [];
  builder.addEventListener("datasetready", (e) => {
    fire(query, "querydata", e.detail);
  });
  query.addEventListener("queryresult", (e) => {
    results = e.detail;
    fire(inspector, "inspectdata", results);
    $("#download").disabled = !results.length;
  });
  builder
    .querySelector("input")
    .dispatchEvent(new Event("input", { bubbles: true }));
  $("#download").onclick = () => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([JSON.stringify(results, null, 2)], {
        type: "application/json",
      }),
    );
    a.download = "results.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  };
})();
