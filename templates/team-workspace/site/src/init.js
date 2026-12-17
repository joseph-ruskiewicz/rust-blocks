const teamPresence = document.querySelector(".tb-presence");
teamPresence.dataset.remote = "";
teamPresence.dataset.surface = "board";
teamPresence.addEventListener("presencechange", (e) => {
  teamPresence.latest = e.detail;
});
