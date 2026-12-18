// Grainette : thème clair/sombre et aperçus en direct. Pas de dépendance.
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

  // « 2,5 » ou « 2.50 € » -> centimes ; NaN si invalide.
  function cents(v) {
    var t = String(v).replace(/€/g, "").replace(/\s/g, "").replace(",", ".");
    if (!/^\d*(\.\d{0,2})?$/.test(t) || t === "" || t === ".") return NaN;
    return Math.round(parseFloat(t) * 100);
  }
  function euros(c) {
    var s = (c / 100).toFixed(2).replace(".", ",");
    return s.replace(/,00$/, "") + " €";
  }
  window.grainette = { cents: cents, euros: euros };

  // Projets : « si ça marche, environ +X € ; si ça rate, jusqu'à −Y € ».
  document.addEventListener("input", function (e) {
    var input = e.target;
    if (!input.matches || !input.matches("input[data-gain]")) return;
    var form = input.form, box = form.querySelector(".preview");
    var c = cents(input.value);
    if (!(c > 0)) { box.hidden = true; return; }
    var gain = Math.round(c * Number(input.dataset.gain) / 100);
    var loss = Math.round(c * Number(input.dataset.loss) / 100);
    form.querySelector("[data-win]").textContent = "+" + euros(gain);
    form.querySelector("[data-lose]").textContent = "−" + euros(loss);
    box.hidden = false;
    var over = form.querySelector("[data-over]");
    if (over) over.hidden = !(c > Number(input.dataset.max));
  });
})();
