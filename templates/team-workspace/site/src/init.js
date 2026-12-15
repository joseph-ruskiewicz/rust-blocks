const teamPresence = document.querySelector(".rbpresence");
teamPresence.dataset.remote = "";
teamPresence.dataset.surface = "board";
teamPresence.addEventListener("presencechange", (e) => {
  teamPresence.latest = e.detail;
});
