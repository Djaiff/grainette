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
    var lose = form.querySelector("[data-lose]");
    if (lose) lose.textContent = "−" + euros(loss);
    box.hidden = false;
    var over = form.querySelector("[data-over]");
    if (over) over.hidden = !(c > Number(input.dataset.max));
  });

  // Ranger : « reste à ranger » en direct.
  function sortPreview(form) {
    var total = Number(form.dataset.total), sum = 0, bad = false;
    form.querySelectorAll("input[data-sort]").forEach(function (i) {
      var v = i.value.trim() === "" ? 0 : cents(i.value);
      if (isNaN(v)) bad = true; else sum += v;
    });
    var out = form.querySelector("[data-rest]");
    if (bad) out.textContent = "Un des montants n'est pas valide. Exemple : 2,50";
    else if (sum > total) out.textContent = "C'est " + euros(sum - total) + " de trop.";
    else if (sum < total) out.textContent = "Il restera " + euros(total - sum) + " à ranger plus tard.";
    else out.textContent = "Tout est réparti : " + euros(total) + ".";
  }
  document.addEventListener("input", function (e) {
    if (e.target.matches && e.target.matches("input[data-sort]")) sortPreview(e.target.form);
  });
  // Machine à futur : valeurs des curseurs en direct, calcul au lâcher.
  document.addEventListener("input", function (e) {
    var i = e.target;
    if (!i.closest || !i.closest("form[data-autosubmit]")) return;
    var out = i.form.querySelector('output[for="' + i.id + '"]');
    if (!out) return;
    var v = Number(i.value);
    out.textContent = out.dataset.out === "euros" ? euros(v)
      : v % 12 === 0 ? (v / 12) + (v === 12 ? " an" : " ans") : v + " mois";
  });
  document.addEventListener("change", function (e) {
    var f = e.target.closest && e.target.closest("form[data-autosubmit]");
    if (f) f.submit();
  });
  document.addEventListener("DOMContentLoaded", function () {
    document.querySelectorAll("form[data-total]").forEach(sortPreview);
  });
})();
