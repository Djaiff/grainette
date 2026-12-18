// Grainette : bascule du thème clair/sombre. Pas de dépendance.
(function () {
  "use strict";
  var root = document.documentElement;
  function dark() {
    var t = root.getAttribute("data-theme");
    if (t) return t === "dark";
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
  }
  document.addEventListener("click", function (e) {
    if (!e.target.closest("[data-theme-toggle]")) return;
    var next = dark() ? "light" : "dark";
    root.setAttribute("data-theme", next);
    try { localStorage.setItem("grainette-theme", next); } catch (_) {}
  });
})();
