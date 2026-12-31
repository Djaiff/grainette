//! Pages HTML (sans moteur de gabarits : HTML échappé à la main). Formulaires classiques,
//! pensés pour le téléphone : gros boutons, barre d'onglets en bas.

use chrono::Datelike;

use crate::db::{Goal, Move, Plan, Pot, Settings};
use crate::lessons::{Lesson, LESSONS};
use crate::plant;

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// 1234 -> « 12,34 € »
pub fn euros(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let c = cents.abs();
    if c % 100 == 0 {
        format!("{sign}{} €", c / 100)
    } else {
        format!("{sign}{},{:02} €", c / 100, c % 100)
    }
}

/// Montant saisi (« 2 », « 2,5 », « 2.50 € ») en centimes ; None si invalide ou nul.
pub fn parse_euros(s: &str) -> Option<i64> {
    let t: String = s.trim().trim_end_matches('€').trim().replace(',', ".").chars().filter(|c| !c.is_whitespace()).collect();
    let (int, frac) = match t.split_once('.') {
        Some((a, b)) => (a, b),
        None => (t.as_str(), ""),
    };
    if int.is_empty() && frac.is_empty() || frac.len() > 2 || !int.chars().chain(frac.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let euros: i64 = if int.is_empty() { 0 } else { int.parse().ok()? };
    let cents: i64 = if frac.is_empty() { 0 } else { format!("{frac:0<2}").parse().ok()? };
    let total = euros.checked_mul(100)?.checked_add(cents)?;
    (total > 0 && total <= 1_000_000).then_some(total)
}

/// Empreinte de la feuille de style et du script : change dès qu'ils changent, pour que le
/// téléphone ne garde pas une ancienne version en cache (ils sont gardés un jour).
pub fn assets_version() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a
        for b in include_str!("../assets/app.css").bytes().chain(include_str!("../assets/app.js").bytes()) {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
        format!("{h:016x}")
    })
}

pub const ICONS: &[&str] = &["🎁", "🚲", "📚", "🎮", "🧸", "🎨", "⚽", "🎧", "👟", "🐶", "🎢", "🎸", "📱", "🧩", "💝"];

fn head(title: &str) -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <meta name="color-scheme" content="light dark">
  <meta name="theme-color" content="#8fd3ff" media="(prefers-color-scheme: light)">
  <meta name="theme-color" content="#0f1d45" media="(prefers-color-scheme: dark)">
  <title>Grainette · {title}</title>
  <script>try{{var t=localStorage.getItem("grainette-theme");if(t)document.documentElement.setAttribute("data-theme",t)}}catch(e){{}}var h=new Date().getHours();document.documentElement.setAttribute("data-sky",h<6||h>=21?"night":h<9?"dawn":h>=18?"dusk":"day");</script>
  <link rel="stylesheet" href="/static/app.css?v={v}">
  <script src="/static/app.js?v={v}" defer></script>
</head>"##,
        title = esc(title),
        v = assets_version(),
    )
}

const TABS: &[(&str, &str, &str)] = &[
    ("/", "🏠", "Accueil"),
    ("/objectifs", "🎯", "Objectifs"),
    ("/investir", "📈", "Investir"),
    ("/lecons", "📚", "Leçons"),
    ("/historique", "🧾", "Historique"),
];

pub fn layout(title: &str, active: &str, body: &str) -> String {
    let tabs: String = TABS
        .iter()
        .map(|(href, icon, label)| {
            let cls = if *label == active { " class=\"active\" aria-current=\"page\"" } else { "" };
            format!("<a href=\"{href}\"{cls}><span class=\"ti\" aria-hidden=\"true\">{icon}</span><span>{label}</span></a>")
        })
        .collect();
    format!(
        r#"{head}
<body>
  <header class="top">
    <span class="stars" aria-hidden="true"></span>
    <a class="brand" href="/">🌱 Grainette</a>
    <button class="icon-btn" type="button" data-theme-toggle aria-label="Thème clair ou sombre" title="Thème clair ou sombre">🌗</button>
    <a class="icon-btn" href="/parent" aria-label="Espace parent" title="Espace parent">🔒</a>
    <form method="post" action="/deconnexion" class="logout"><button class="icon-btn" type="submit" aria-label="Se déconnecter" title="Se déconnecter">🚪</button></form>
  </header>
  <main data-page="{page}">
{body}
  </main>
  <nav class="tabbar">{tabs}</nav>
</body>
</html>"#,
        head = head(title),
        page = esc(active),
    )
}

pub fn notice(msg: Option<&str>) -> String {
    let text = match msg {
        Some("depense") => "C'est noté ! 👍",
        Some("epargne") => "Bravo, ta graine grandit ! 🌱",
        Some("retrait") => "L'argent est revenu dans ton pot Épargner.",
        Some("objectif") => "Nouvel objectif créé ! 🎯",
        Some("achete") => "Félicitations, tu as réussi ton objectif ! 🎉",
        Some("abandon") => "Objectif supprimé : l'argent est revenu dans ton pot Épargner.",
        Some("modifie") => "Objectif modifié. ✏️",
        Some("trop") => "Tu n'as pas assez d'argent pour ça.",
        Some("montant") => "Le montant n'est pas valide. Exemple : 2,50",
        Some("nom") => "Donne un nom à ton objectif.",
        Some("verse") => "Versement enregistré ✅ Il est arrivé dans « à ranger » : c'est elle qui le range ensuite dans ses pots.",
        Some("reglages") => "Réglages enregistrés.",
        Some("lecon") => "Une leçon de plus est débloquée.",
        Some("annule") => "Mouvement annulé.",
        Some("mise") => "C'est misé. Résultat à la date indiquée : patience !",
        Some("range") => "Ton argent est rangé dans tes pots. 👍",
        Some("tag") => "Dis-nous si c'était un besoin ou une envie.",
        Some("parjour") => "Choisis un nombre de leçons par jour entre 1 et 15.",
        Some("essais") => "Choisis un nombre d'essais par jour entre 1 et 10.",
        Some("reinit") => "Leçons remises à zéro : le parcours repart d'aujourd'hui. L'argent n'a pas bougé.",
        Some("reinitconfirm") => "Coche la case pour confirmer la remise à zéro des leçons.",
        Some("cent") => "La répartition doit faire 100 % en tout.",
        Some("plan") => "Plan d'épargne en place ! Il travaille pour toi chaque semaine. 📅",
        Some("planstop") => "Plan d'épargne arrêté.",
        Some("impossible") => "Impossible d'annuler : un pot ou un objectif passerait sous zéro.",
        Some("investi") => "C'est investi ! Ça peut monter ou descendre : patience.",
        Some("recupere") => "L'argent est revenu dans ton pot Épargner.",
        Some("pasautant") => "Ta fusée ne vaut pas autant.",
        Some("deja") => "Tu as déjà misé sur ce projet cette semaine.",
        _ => return String::new(),
    };
    let warn = matches!(msg, Some("trop" | "montant" | "nom" | "deja" | "parjour" | "essais" | "reinitconfirm" | "pasautant" | "tag" | "cent" | "impossible"));
    format!("<p class=\"notice{}\" role=\"status\">{}</p>", if warn { " warn" } else { "" }, text)
}

pub fn login_page(error: Option<&str>, with_id: bool) -> String {
    code_page("Grainette", "/login", "Ton code secret", error, with_id)
}

pub fn parent_login(error: Option<&str>, with_id: bool) -> String {
    code_page("Espace parent", "/parent/login", "Code parent", error, with_id)
}

/// Écran de connexion ; `with_id` : un identifiant est demandé avant le code.
fn code_page(title: &str, action: &str, label: &str, error: Option<&str>, with_id: bool) -> String {
    let id_field = if with_id {
        r#"<label for="id">Ton identifiant</label>
      <input id="id" name="id" type="text" autocomplete="username" autocapitalize="off" autocorrect="off" spellcheck="false" enterkeyhint="next" required>
      "#
    } else {
        ""
    };
    let label = if with_id || action != "/login" { label.to_string() } else { format!("{label} (ou le code parent)") };
    let help = if with_id { "Tape ton identifiant et ton code, puis appuie sur « Entrer »." } else { "Tape ton code, puis appuie sur « Entrer »." };
    format!(
        r#"{head}
<body>
  <main class="login">
    <div class="login-plant">{plant}</div>
    <h1>{title}</h1>
    {err}
    <form method="post" action="{action}">
      {id_field}<label for="code">{label}</label>
      <input id="code" name="code" type="password" autocomplete="current-password" autocapitalize="off" autocorrect="off" spellcheck="false" enterkeyhint="go" required>
      <button class="btn btn-primary btn-big" type="submit">Entrer</button>
      <p class="muted small">{help}</p>
    </form>
    {back}
  </main>
</body>
</html>"#,
        head = head(title),
        plant = plant::svg(0.6, 90, "Une petite plante"),
        title = esc(title),
        label = esc(&label),
        err = error.map(|e| format!("<p class=\"err\">{}</p>", esc(e))).unwrap_or_default(),
        back = if action == "/parent/login" { "<p><a href=\"/\">← Retour</a></p>" } else { "" },
    )
}

// ---------- Accueil ----------

pub struct Home<'a> {
    pub settings: &'a Settings,
    /// Soldes des pots, dans l'ordre de Pot::ALL.
    pub pots: [i64; 4],
    /// Valeur des placements (fusées et mises en cours) et résultat depuis le début.
    pub invested: i64,
    pub invest_result: i64,
    pub goals: &'a [Goal],
    pub month: (i64, i64, i64),
    pub lesson: Option<&'a Lesson>,
    pub msg: Option<&'a str>,
    /// Mise obligatoire de la semaine pas encore faite.
    pub bet_due: bool,
}

fn active(goals: &[Goal]) -> impl Iterator<Item = &Goal> {
    goals.iter().filter(|g| g.done_at.is_none())
}

fn progress(g: &Goal) -> f64 {
    g.saved as f64 / g.target as f64
}

fn bar(p: f64) -> String {
    format!(
        r#"<div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="{v:.0}"><i style="width:{v:.1}%"></i></div>"#,
        v = (p.clamp(0.0, 1.0) * 100.0)
    )
}

/// « encore 4 semaines » d'après l'argent de poche, si on peut le dire.
fn weeks_left(g: &Goal, s: &Settings, plans: &[Plan]) -> String {
    let left = g.target - g.saved;
    let planned = crate::db::weekly_plans(plans, Some(g.id));
    if left <= 0 {
        "C'est bon, tu as tout ! 🎉".into()
    } else if planned > 0 {
        let w = (left + planned - 1) / planned;
        format!("Encore {} · environ {w} semaine{} avec ton plan d'épargne", euros(left), if w > 1 { "s" } else { "" })
    } else if s.allowance > 0 {
        let w = (left + s.allowance - 1) / s.allowance;
        format!("Encore {} · environ {w} semaine{} d'argent de poche", euros(left), if w > 1 { "s" } else { "" })
    } else {
        format!("Encore {}", euros(left))
    }
}

pub fn home(h: Home) -> String {
    let s = h.settings;
    let goals: Vec<&Goal> = active(h.goals).collect();
    let (saved, target): (i64, i64) = goals.iter().fold((0, 0), |(a, b), g| (a + g.saved.min(g.target), b + g.target));
    let p = if target > 0 { saved as f64 / target as f64 } else { 0.0 };
    let hello = if s.child_name.is_empty() { "Bonjour !".to_string() } else { format!("Bonjour {} !", esc(&s.child_name)) };
    let plant_caption = if goals.is_empty() {
        "Crée un objectif pour planter ta graine.".to_string()
    } else if p >= 1.0 {
        "Ta plante a fleuri ! 🌸".to_string()
    } else {
        format!("Tes objectifs sont remplis à {:.0} %.", p * 100.0)
    };
    let goals_html: String = goals
        .iter()
        .map(|g| {
            let p = progress(g);
            format!(
                r#"<a href="/objectifs#g{id}">{plant}<span class="tag"><b>{icon} {name}</b><small>{pct} %</small></span></a>"#,
                id = g.id,
                plant = plant::svg(p, 96, &format!("{} : {} sur {}", g.name, euros(g.saved), euros(g.target))),
                icon = esc(&g.icon),
                name = esc(&g.name),
                pct = (p.min(1.0) * 100.0).floor(),
            )
        })
        .collect();
    let lesson = match h.lesson {
        Some(l) => format!(
            r#"<a class="card lesson-card" href="/lecons/{n}"><span class="big-icon">{icon}</span><span><small>Leçon du jour</small><b>{title}</b></span></a>"#,
            n = l.id,
            icon = l.icon,
            title = esc(l.title),
        ),
        None => String::new(),
    };
    let (received, spent, interest) = h.month;
    let body = format!(
        r#"{notice}
<h1>{hello}</h1>
<section class="card wallet">
  <small>Dans ta tirelire</small>
  <div class="money">{wallet}</div>
  {to_sort}
  {pots}
  {total}
  <div class="actions">
    <a class="btn btn-big" href="/depense">💸 J'ai dépensé</a>
    <a class="btn btn-big btn-coral" href="/objectifs">🌱 Je mets de côté</a>
  </div>
</section>
<section class="garden-scene">
  <h2>Mon jardin</h2>
  <p class="caption">{plant_caption}</p>
  <div class="bed">{bed}</div>
</section>
{bet}{lesson}
<a class="card lesson-card" href="/futur"><span class="big-icon">🔮</span><span><small>Combien j'aurai plus tard ?</small><b>La machine à futur</b></span></a>
<section class="card">
  <h2>Ce mois-ci</h2>
  <div class="stats">
    <div class="stat"><b>{received}</b><span>reçu</span></div>
    <div class="stat"><b>{spent}</b><span>dépensé</span></div>
    <div class="stat"><b>{interest}</b><span>d'intérêts</span></div>
  </div>
</section>"#,
        notice = notice(h.msg),
        bet = if h.bet_due {
            format!(
                r#"<a class="card lesson-card must-card" href="/investir"><span class="big-icon">📣</span><span><small>À faire cette semaine</small><b>Miser au moins {} sur un projet</b></span></a>"#,
                euros(s.bet_min)
            )
        } else {
            String::new()
        },
        wallet = euros(h.pots.iter().sum()),
        to_sort = to_sort(h.pots[0]),
        total = total_line(h.pots.iter().sum(), goals.iter().map(|g| g.saved).sum(), h.invested, h.invest_result),
        pots = pots_grid(&h.pots, h.settings.share_on),
        bed = if goals.is_empty() {
            format!(r#"<a href="/objectifs">{}<span class="tag"><b>Planter une graine</b></span></a>"#, plant::svg(0.0, 96, &plant_caption))
        } else {
            goals_html
        },
        received = euros(received),
        spent = euros(spent),
        interest = euros(interest),
    );
    layout("Accueil", "Accueil", &body)
}

/// Tout ce qu'elle possède : pots, objectifs, placements (avec leur résultat).
fn total_line(pots: i64, goals: i64, invested: i64, result: i64) -> String {
    if goals == 0 && invested == 0 && result == 0 {
        return String::new();
    }
    let mut parts = Vec::new();
    if goals > 0 {
        parts.push(format!("🎯 objectifs {}", euros(goals)));
    }
    if invested > 0 || result != 0 {
        let r = match result {
            0 => String::new(),
            r if r > 0 => format!(" <span class=\"pos\">(+{} depuis le début)</span>", euros(r)),
            r => format!(" <span class=\"neg\">(−{} depuis le début)</span>", euros(-r)),
        };
        parts.push(format!("<a href=\"/investir\">📈 placements {}</a>{r}", euros(invested)));
    }
    format!(
        r#"<p class="total">En tout : <b>{}</b><br><small>{}</small></p>"#,
        euros(pots + goals + invested),
        parts.join(" · ")
    )
}

fn to_sort(amount: i64) -> String {
    if amount <= 0 {
        return String::new();
    }
    format!(r#"<a class="to-sort" href="/ranger">📥 <b>{}</b> à ranger dans tes pots →</a>"#, euros(amount))
}

/// Les pots côte à côte (Partager seulement s'il est ouvert).
pub fn pots_grid(pots: &[i64; 4], share_on: bool) -> String {
    let tiles: String = Pot::SORTED
        .iter()
        .zip(&pots[1..])
        .filter(|(p, _)| share_on || **p != Pot::Partager)
        .map(|(p, v)| format!(r#"<div class="pot"><span>{}</span><b>{}</b><small>{}</small></div>"#, p.icon(), euros(*v), p.label()))
        .collect();
    let class = if share_on { "pots" } else { "pots two" };
    format!("<div class=\"{class}\">{tiles}</div>")
}

pub fn spend_page(pots: [i64; 4], share_on: bool, msg: Option<&str>) -> String {
    let which = if share_on {
        format!(
            r#"<fieldset class="seg"><legend>Avec quel pot ?</legend>
      <label><input type="radio" name="pot" value="depenser" checked><span>🛍️ Dépenser<small>{dep}</small></span></label>
      <label><input type="radio" name="pot" value="partager"><span>💝 Partager<small>{par}</small></span></label>
    </fieldset>"#,
            dep = euros(pots[1]),
            par = euros(pots[3]),
        )
    } else {
        format!(r#"<input type="hidden" name="pot" value="depenser"><p class="muted">Dans ton pot 🛍️ Dépenser : <b>{}</b></p>"#, euros(pots[1]))
    };
    let tip = if share_on { " Le pot Partager sert aux cadeaux et aux dons." } else { "" };
    let body = format!(
        r#"{notice}
<h1>J'ai dépensé</h1>
<section class="card">
  <form method="post" action="/depense" class="form">
    {which}
    <label for="amount">Combien ?</label>
    <input id="amount" name="amount" inputmode="decimal" placeholder="2,50" required autofocus>
    <label for="label">Pour quoi ?</label>
    <input id="label" name="label" maxlength="60" placeholder="Des bonbons, un livre, un cadeau…">
    <fieldset class="seg"><legend>Besoin ou envie ?</legend>
      <label><input type="radio" name="tag" value="besoin" required><span>🧰 Besoin<small>je ne peux pas faire sans</small></span></label>
      <label><input type="radio" name="tag" value="envie"><span>✨ Envie<small>ça me fait plaisir</small></span></label>
    </fieldset>
    <button class="btn btn-primary btn-big" type="submit">C'est noté</button>
  </form>
  <p class="tip">💡 Une envie, ce n'est pas interdit ! C'est juste bien de savoir la reconnaître.{tip}</p>
</section>"#,
        notice = notice(msg),
    );
    layout("J'ai dépensé", "Accueil", &body)
}

// ---------- Ranger l'argent reçu ----------

/// Répartition conseillée d'un montant : Dépenser, Épargner, Partager (le reste va à Épargner).
pub fn split_amount(amount: i64, split: [i64; 3]) -> [i64; 3] {
    let dep = amount * split[0] / 100;
    let par = amount * split[2] / 100;
    [dep, amount - dep - par, par]
}

fn plain_euros(cents: i64) -> String {
    euros(cents).trim_end_matches(" €").to_string()
}

pub fn sort_page(available: i64, split: [i64; 3], share_on: bool, msg: Option<&str>) -> String {
    let form = if available <= 0 {
        "<p>Rien à ranger pour l'instant. Quand tu recevras de l'argent, il arrivera ici.</p>".to_string()
    } else {
        let a = split_amount(available, split);
        let inputs: String = Pot::SORTED
            .iter()
            .zip(a)
            .zip(split)
            .filter(|((p, _), _)| share_on || **p != Pot::Partager)
            .map(|((p, v), pct)| {
                format!(
                    r#"<div class="sort-row"><label for="s{k}">{icon} {label} <small class="muted">conseillé : {pct} %</small></label><input id="s{k}" name="{k}" inputmode="decimal" value="{v}" data-sort></div>"#,
                    k = p.key(),
                    icon = p.icon(),
                    label = p.label(),
                    v = plain_euros(v),
                )
            })
            .collect();
        format!(
            r#"<form method="post" action="/ranger" class="form" data-total="{available}">
  <p>Tu as <b>{amount}</b> à ranger. Voici la répartition conseillée par ton parent ; tu peux la changer.</p>
  {inputs}
  <p class="preview" data-rest aria-live="polite"></p>
  <button class="btn btn-primary btn-big" type="submit">Ranger comme ça</button>
  <div class="actions">
    <button class="btn" type="submit" name="all" value="depenser">Tout dans 🛍️ Dépenser</button>
    <button class="btn" type="submit" name="all" value="epargner">Tout dans 🐷 Épargner</button>
  </div>
</form>"#,
            amount = euros(available),
        )
    };
    let body = format!(
        r#"{notice}
<h1>Ranger mon argent</h1>
<section class="card">{form}</section>
<section class="card">
  <h2>À quoi servent les pots ?</h2>
  <ul class="plain">
    <li>🛍️ <b>Dépenser</b> : pour les petits plaisirs et les achats de tous les jours.</li>
    <li>🐷 <b>Épargner</b> : pour tes objectifs et pour investir. Il gagne des intérêts chaque mois.</li>
    {share}
  </ul>
</section>"#,
        notice = notice(msg),
        share = if share_on { "<li>💝 <b>Partager</b> : pour faire des cadeaux ou donner à une association.</li>" } else { "" },
    );
    layout("Ranger", "Accueil", &body)
}

/// Plans d'épargne : la liste, et le formulaire pour en créer un.
fn plans_section(goals: &[Goal], plans: &[Plan], s: &Settings) -> String {
    let list: String = plans
        .iter()
        .map(|p| {
            let to = match &p.goal {
                Some((icon, name)) => format!("{} {}", esc(icon), esc(name)),
                None => "🐷 pot Épargner".into(),
            };
            let missed = if p.missed > 0 {
                format!(" · <span class=\"neg\">{} semaine{} sans assez d'argent</span>", p.missed, if p.missed > 1 { "s" } else { "" })
            } else {
                String::new()
            };
            format!(
                r#"<li class="plan"><div><b>{amount}</b> chaque {day} → {to}<small class="muted"> · {done} fois déjà{missed}</small></div>
<form method="post" action="/plans/{id}/arreter"><button class="btn btn-ghost" type="submit">Arrêter</button></form></li>"#,
                amount = euros(p.amount),
                day = DAYS[(p.weekday.clamp(1, 7) - 1) as usize],
                done = p.done,
                id = p.id,
            )
        })
        .collect();
    let days: String = DAYS
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let v = i as u32 + 1;
            format!("<option value=\"{v}\"{}>{d}</option>", if v == s.allowance_day { " selected" } else { "" })
        })
        .collect();
    let targets: String = std::iter::once("<option value=\"\">🐷 Mon pot Épargner</option>".to_string())
        .chain(active(goals).map(|g| format!("<option value=\"{}\">{} {}</option>", g.id, esc(&g.icon), esc(&g.name))))
        .collect();
    let total = crate::db::weekly_plans(plans, None);
    let summary = if total > 0 {
        format!("<p>Tes plans mettent <b>{}</b> de côté chaque semaine, soit environ <b>{}</b> par an.</p>", euros(total), euros(total * 52))
    } else {
        "<p class=\"muted\">Un plan d'épargne met de l'argent de côté tout seul, chaque semaine. C'est ce que font les grands avec un virement automatique : on épargne d'abord, on dépense ensuite.</p>".into()
    };
    format!(
        r#"<section class="card" id="plans">
  <h2>📅 Mes plans d'épargne</h2>
  {summary}
  {list}
  <form method="post" action="/plans" class="form">
    <label for="pamount">Combien chaque semaine ?</label>
    <input id="pamount" name="amount" inputmode="decimal" required placeholder="1">
    <label for="pday">Quel jour ?</label>
    <select id="pday" name="day">{days}</select>
    <label for="ptarget">Pour quoi ?</label>
    <select id="ptarget" name="target">{targets}</select>
    <button class="btn btn-primary" type="submit">Mettre en place</button>
  </form>
  <p class="muted small">L'argent est pris dans « à ranger », puis dans ton pot Dépenser. S'il n'y en a pas assez, rien n'est pris cette semaine-là.</p>
</section>"#,
        list = if list.is_empty() { String::new() } else { format!("<ul class=\"plain plans\">{list}</ul>") },
    )
}

/// Taux en millionièmes affiché en pour cent, deux décimales au plus : 18 865 -> « 1,89 % ».
pub fn percent(ppm: i64) -> String {
    let s = format!("{:.2}", ppm as f64 / 10_000.0);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{} %", s.replace('.', ","))
}

// ---------- Objectifs ----------

pub fn goals_page(goals: &[Goal], plans: &[Plan], wallet: i64, s: &Settings, msg: Option<&str>) -> String {
    let mut html = format!(
        "{}<h1>Mes objectifs</h1><p class=\"muted\">🐷 Pot Épargner : <b>{}</b> · intérêts : {} par an sur le pot Épargner et tes objectifs, versés chaque mois</p>",
        notice(msg),
        euros(wallet),
        percent(s.net_ppm()),
    );
    for g in active(goals) {
        let p = progress(g);
        let reached = g.saved >= g.target;
        html.push_str(&format!(
            r#"<article class="card goal" id="g{id}">
  <div class="goal-head">{plant}<div><h2>{icon} {name}</h2><p class="money-sm">{saved} <small>sur {target}</small></p>{bar}<p class="muted small">{left}</p>{interest}</div></div>
  {done}
  <details{open}><summary>Mettre de côté, reprendre ou modifier</summary>
    <form method="post" action="/objectifs/{id}/epargne" class="inline">
      <input name="amount" inputmode="decimal" placeholder="Montant" required aria-label="Montant à mettre de côté">
      <button class="btn btn-primary" type="submit">Mettre de côté</button>
    </form>
    <form method="post" action="/objectifs/{id}/retrait" class="inline">
      <input name="amount" inputmode="decimal" placeholder="Montant" required aria-label="Montant à reprendre">
      <button class="btn" type="submit">Reprendre</button>
    </form>
    <details class="edit"><summary>✏️ Modifier l'objectif</summary>
      <form method="post" action="/objectifs/{id}/modifier" class="form">
        <label for="n{id}">Nom</label>
        <input id="n{id}" name="name" maxlength="40" required value="{name}">
        <label for="i{id}">Image</label>
        <select id="i{id}" name="icon">{icon_options}</select>
        <label for="t{id}">Prix</label>
        <input id="t{id}" name="target" inputmode="decimal" required value="{target_plain}">
        <button class="btn btn-primary" type="submit">Enregistrer</button>
      </form>
    </details>
    <form method="post" action="/objectifs/{id}/abandon" onsubmit="return confirm('Supprimer cet objectif ? L\'argent déjà mis reviendra dans ton pot Épargner.')">
      <button class="btn btn-ghost" type="submit">🗑️ Supprimer l'objectif</button>
    </form>
  </details>
</article>"#,
            id = g.id,
            plant = plant::svg(p, 64, ""),
            icon = esc(&g.icon),
            name = esc(&g.name),
            saved = euros(g.saved),
            target = euros(g.target),
            bar = bar(p),
            left = weeks_left(g, s, plans),
            icon_options = ICONS
                .iter()
                .map(|ic| format!("<option value=\"{ic}\"{}>{ic}</option>", if *ic == g.icon { " selected" } else { "" }))
                .collect::<String>(),
            target_plain = plain_euros(g.target),
            interest = if g.interest > 0 { format!("<p class=\"small pos\">🌱 {} gagnés en intérêts</p>", euros(g.interest)) } else { String::new() },
            done = if reached {
                format!(
                    r#"<form method="post" action="/objectifs/{}/achete"><button class="btn btn-primary btn-big" type="submit">🎉 Je l'ai acheté !</button></form>"#,
                    g.id
                )
            } else {
                String::new()
            },
            open = if wallet > 0 && !reached { " open" } else { "" },
        ));
    }
    let icons: String = ICONS
        .iter()
        .enumerate()
        .map(|(i, ic)| {
            format!(
                r#"<label class="icon-pick"><input type="radio" name="icon" value="{ic}"{c}><span>{ic}</span></label>"#,
                c = if i == 0 { " checked" } else { "" }
            )
        })
        .collect();
    html.push_str(&plans_section(goals, plans, s));
    html.push_str(&format!(
        r#"<section class="card">
  <h2>Nouvel objectif</h2>
  <form method="post" action="/objectifs" class="form">
    <label for="gname">Qu'est-ce que tu veux ?</label>
    <input id="gname" name="name" maxlength="40" required placeholder="Un vélo, un livre…">
    <fieldset class="icons"><legend>Choisis une image</legend>{icons}</fieldset>
    <label for="gtarget">Combien ça coûte ?</label>
    <input id="gtarget" name="target" inputmode="decimal" required placeholder="25">
    <button class="btn btn-primary btn-big" type="submit">Planter cette graine 🌱</button>
  </form>
</section>"#
    ));
    html.push_str(r#"<a class="card lesson-card" href="/futur"><span class="big-icon">🔮</span><span><small>Et si j'épargnais chaque semaine ?</small><b>La machine à futur</b></span></a>"#);
    let done: Vec<&Goal> = goals.iter().filter(|g| g.done_at.as_deref().is_some_and(|d| d != "abandonne")).collect();
    if !done.is_empty() {
        html.push_str("<section class=\"card\"><h2>Objectifs réussis 🏆</h2><ul class=\"plain\">");
        for g in done {
            html.push_str(&format!(
                "<li>{} {} <span class=\"muted\">· {} · le {}</span></li>",
                esc(&g.icon),
                esc(&g.name),
                euros(g.target),
                esc(&fr_date(g.done_at.as_deref().unwrap_or(""))),
            ));
        }
        html.push_str("</ul></section>");
    }
    layout("Objectifs", "Objectifs", &html)
}

/// AAAA-MM-JJ -> JJ/MM/AAAA
pub fn fr_date(d: &str) -> String {
    match (d.get(0..4), d.get(5..7), d.get(8..10)) {
        (Some(y), Some(m), Some(day)) => format!("{day}/{m}/{y}"),
        _ => d.to_string(),
    }
}

// ---------- Leçons ----------

/// Programmes dont s'inspire le parcours des leçons (affichés en bas de la page Leçons).
const SOURCES: &str = r#"<section class="card sources">
  <h2>📚 D'où viennent ces leçons ?</h2>
  <p class="muted small">Le parcours s'inspire de programmes d'éducation financière pour les 8-12 ans :</p>
  <ul class="small">
    <li><a href="https://www.banque-france.fr/fr/la-strategie-nationale-deducation-economique-budgetaire-et-financiere-educfi" target="_blank" rel="noopener">EDUCFI, la stratégie nationale d'éducation économique, budgétaire et financière (Banque de France)</a></li>
    <li><a href="https://themoneycharity.org.uk/media/Financial-Education-Planning-Framework-for-Primary.pdf" target="_blank" rel="noopener">Financial Education Planning Framework 3-11 ans (Young Money, Royaume-Uni)</a></li>
    <li><a href="https://www.financialeducatorscouncil.org/3rd-5th" target="_blank" rel="noopener">Repères 7-11 ans du Financial Educators Council (États-Unis)</a></li>
  </ul>
</section>"#;

pub fn lessons_page(unlocked: i64, done: &[(i64, bool)], per_day: i64) -> String {
    let intro = if per_day > 1 {
        format!("{per_day} nouvelles leçons chaque jour. Quelques minutes chacune !")
    } else {
        "Une nouvelle leçon chaque jour. Quelques minutes suffisent !".to_string()
    };
    let mut html = format!("<h1>Leçons</h1><p class=\"muted\">{intro}</p>");
    let mut part = "";
    for (i, l) in LESSONS.iter().enumerate() {
        let n = i as i64 + 1;
        if l.part != part {
            if !part.is_empty() {
                html.push_str("</ul>");
            }
            part = l.part;
            html.push_str(&format!("<h2 class=\"part\">{}</h2><ul class=\"lessons\">", esc(part)));
        }
        let id = l.id;
        let state = done.iter().find(|(k, _)| *k == id);
        if n <= unlocked {
            let mark = match state {
                Some((_, true)) => "<span class=\"badge ok\">✓ réussie</span>",
                Some((_, false)) => "<span class=\"badge\">à revoir</span>",
                None => "<span class=\"badge new\">nouvelle</span>",
            };
            html.push_str(&format!(
                r#"<li><a href="/lecons/{id}"><span class="big-icon">{icon}</span><span class="lt">{n}. {title}</span>{mark}</a></li>"#,
                icon = l.icon,
                title = esc(l.title),
            ));
        } else {
            let wait = if n <= unlocked + per_day {
                "demain".to_string()
            } else {
                "bientôt".into()
            };
            html.push_str(&format!(
                r#"<li class="locked"><span><span class="big-icon">🔒</span><span class="lt">{n}. {title}</span><span class="badge">{wait}</span></span></li>"#,
                title = esc(l.title),
            ));
        }
    }
    html.push_str("</ul>");
    html.push_str(SOURCES);
    layout("Leçons", "Leçons", &html)
}

/// Phrase sur les essais qui restent aujourd'hui (rien si la leçon est déjà réussie).
fn tries_line(left: Option<i64>) -> String {
    match left {
        None => String::new(),
        Some(1) => "<p class=\"muted\">Il te reste <b>1 essai</b> aujourd'hui : prends ton temps.</p>".into(),
        Some(n) => format!("<p class=\"muted\">Il te reste <b>{n} essais</b> aujourd'hui.</p>"),
    }
}

const NO_TRIES_LEFT: &str = r#"<h2>🌙 C'est fini pour aujourd'hui</h2>
<p>Tu as utilisé tous tes essais pour cette leçon. Reviens demain : relis la leçon tranquillement, et tu trouveras !</p>
<a class="btn btn-big" href="/lecons">Voir les leçons</a>"#;

/// Une leçon ; `answered` : réponses choisies (une par question), pour afficher la correction.
/// `left` : essais qui restent aujourd'hui (`None` : leçon déjà réussie, pas de limite).
pub fn lesson_page(l: &Lesson, answered: Option<&[usize]>, left: Option<i64>) -> String {
    let n = l.id;
    let text: String = l.text.iter().map(|p| format!("<p>{}</p>", esc(p))).collect();
    let several = l.quiz.len() > 1;
    let quiz = match answered {
        None if left == Some(0) => NO_TRIES_LEFT.to_string(),
        None => {
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0) ^ n as u64;
            let questions: String = l
                .quiz
                .iter()
                .enumerate()
                .map(|(k, q)| {
                    // Ordre des réponses tiré à chaque affichage : la valeur envoyée reste
                    // l'indice d'origine, seule la position à l'écran change.
                    let mut order: Vec<usize> = (0..q.choices.len()).collect();
                    for j in (1..order.len()).rev() {
                        let r = crate::rng::hash(&[seed, k as u64, j as u64]) as usize % (j + 1);
                        order.swap(j, r);
                    }
                    let choices: String = order
                        .into_iter()
                        .map(|i| (i, q.choices[i]))
                        .map(|(i, c)| format!(r#"<label class="choice"><input type="radio" name="q{k}" value="{i}" required><span>{}</span></label>"#, esc(c)))
                        .collect();
                    let num = if several { format!("{}/{} · ", k + 1, l.quiz.len()) } else { String::new() };
                    format!(r#"<fieldset class="question"><legend><h2>❓ {num}{}</h2></legend>{choices}</fieldset>"#, esc(q.question))
                })
                .collect();
            format!(r#"{tries}<form method="post" action="/lecons/{n}" class="quiz">{questions}<button class="btn btn-primary btn-big" type="submit">Valider</button></form>"#, tries = tries_line(left))
        }
        Some(answers) => {
            let all = l.quiz.iter().zip(answers).all(|(q, a)| q.answer == *a);
            let details: String = l
                .quiz
                .iter()
                .zip(answers)
                .map(|(q, a)| {
                    let ok = q.answer == *a;
                    if ok {
                        format!(
                            r#"<div class="result good"><p>✅ {question}</p><p><b>Réponse : {right}</b></p><p>{why}</p></div>"#,
                            question = esc(q.question),
                            right = esc(q.choices[q.answer]),
                            why = esc(q.explanation),
                        )
                    } else {
                        // Pas de correction tant que tout n'est pas juste : il faut chercher.
                        format!(
                            r#"<div class="result bad"><p>❌ {question}</p><p>Tu as répondu « {given} ». Ce n'est pas ça : relis la leçon et cherche encore.</p></div>"#,
                            question = esc(q.question),
                            given = esc(q.choices[*a]),
                        )
                    }
                })
                .collect();
            format!(
                r#"<h2>{title}</h2>{details}{retry}"#,
                title = if all {
                    "🎉 Bravo, tout est juste !".to_string()
                } else {
                    let good = l.quiz.iter().zip(answers).filter(|(q, a)| q.answer == **a).count();
                    format!("Pas tout à fait… {good} sur {} juste{}", l.quiz.len(), if good > 1 { "s" } else { "" })
                },
                retry = if all {
                    "<a class=\"btn btn-big\" href=\"/lecons\">Voir les leçons</a>".to_string()
                } else if left == Some(0) {
                    "<p><b>C'était ton dernier essai pour aujourd'hui.</b> Reviens demain : relis la leçon tranquillement, et tu trouveras !</p><a class=\"btn btn-big\" href=\"/lecons\">Voir les leçons</a>".to_string()
                } else {
                    format!("{}<a class=\"btn btn-big\" href=\"/lecons/{n}\">Réessayer</a>", tries_line(left))
                },
            )
        }
    };
    let body = format!(
        r#"<p><a href="/lecons">← Leçons</a></p>
<article class="card lesson">
  <div class="lesson-icon">{icon}</div>
  <h1>{title}</h1>
  {text}
  <p class="try">✏️ <b>À essayer :</b> {try_it}</p>
</article>
<section class="card">{quiz}</section>"#,
        icon = l.icon,
        title = esc(l.title),
        try_it = esc(l.try_it),
    );
    layout(l.title, "Leçons", &body)
}

// ---------- Historique ----------

fn kind_label(k: &str) -> &'static str {
    match k {
        "poche" => "Argent de poche",
        "cadeau" => "Cadeau",
        "depense" => "Dépense",
        "epargne" => "Mis de côté",
        "retrait" => "Repris",
        "interets" => "Intérêts",
        "achat" => "Objectif acheté",
        "ajustement" => "Correction",
        "tri" => "Rangement",
        "mise" => "Mise sur un projet",
        "gain" => "Résultat d'un projet",
        "investi" => "Investi dans une fusée",
        "recupere" => "Récupéré d'une fusée",
        _ => "?",
    }
}

/// Montant signé tel qu'il touche l'enfant : + pour ce qui arrive, - pour ce qui part.
fn signed(m: &Move) -> (String, &'static str) {
    match m.kind.as_str() {
        "poche" | "cadeau" | "interets" => (format!("+{}", euros(m.amount)), "pos"),
        "ajustement" if m.amount >= 0 => (format!("+{}", euros(m.amount)), "pos"),
        "gain" | "recupere" => (format!("+{}", euros(m.amount)), "pos"),
        "depense" | "achat" | "ajustement" | "mise" | "investi" => (format!("-{}", euros(m.amount.abs())), "neg"),
        _ => (euros(m.amount), "muted"),
    }
}

pub fn moves_list(moves: &[Move], deletable: bool) -> String {
    if moves.is_empty() {
        return "<p class=\"muted\">Rien pour l'instant.</p>".into();
    }
    let mut html = String::from("<ul class=\"moves\">");
    for m in moves {
        let (amount, cls) = signed(m);
        let what = if m.label.is_empty() { kind_label(&m.kind).to_string() } else { m.label.clone() };
        let pot = Pot::parse(&m.pot).map(|p| format!("{} {}", p.icon(), p.label())).unwrap_or_default();
        let sub = match (&m.goal, m.kind.as_str()) {
            (Some(g), "epargne" | "retrait" | "interets") => format!("{} · {}", kind_label(&m.kind), g),
            (_, "tri") => kind_label(&m.kind).to_string(),
            _ => format!("{} · {pot}", kind_label(&m.kind)),
        };
        let tag = match m.tag.as_deref() {
            Some("besoin") => " <span class=\"badge\">🧰 besoin</span>",
            Some("envie") => " <span class=\"badge\">✨ envie</span>",
            _ => "",
        };
        let deletable_kind = ["poche", "cadeau", "depense", "epargne", "retrait", "interets", "ajustement"].contains(&m.kind.as_str());
        let del = if deletable && deletable_kind {
            format!(
                r#"<form method="post" action="/parent/mouvements/{}/annuler" onsubmit="return confirm('Annuler ce mouvement ?')"><button class="btn btn-ghost btn-sm" type="submit">Annuler</button></form>"#,
                m.id
            )
        } else {
            String::new()
        };
        html.push_str(&format!(
            r#"<li><span><b>{what}{tag}</b><small>{day} · {sub}</small></span><span class="amt {cls}">{amount}</span>{del}</li>"#,
            what = esc(&what),
            day = esc(&fr_date(&m.day)),
            sub = esc(&sub),
        ));
    }
    html.push_str("</ul>");
    html
}

pub fn history_page(moves: &[Move]) -> String {
    let body = format!("<h1>Historique</h1><section class=\"card\">{}</section>", moves_list(moves, false));
    layout("Historique", "Historique", &body)
}

// ---------- Parent ----------

/// Prochain jour de versement automatique de l'argent de poche, s'il y en a un.
pub fn next_allowance(s: &Settings) -> Option<chrono::NaiveDate> {
    if s.allowance <= 0 {
        return None;
    }
    (1..=7)
        .map(|i| s.allowance_paid_until + chrono::Duration::days(i))
        .find(|d| d.weekday().number_from_monday() == s.allowance_day)
}

const DAYS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];

pub fn parent_page(s: &Settings, pots: [i64; 4], moves: &[Move], unlocked: i64, msg: Option<&str>) -> String {
    let days: String = DAYS
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let v = i as u32 + 1;
            format!("<option value=\"{v}\"{}>{d}</option>", if v == s.allowance_day { " selected" } else { "" })
        })
        .collect();
    let body = format!(
        r#"{notice}
<h1>Espace parent</h1>
<section class="card">
  <h2>Donner de l'argent</h2>
  <p class="muted">L'argent donné arrive dans « à ranger » ; c'est elle qui le répartit dans ses pots.</p>
  {pots}
  <form method="post" action="/parent/verser" class="form">
    <label for="kind">Type</label>
    <select id="kind" name="kind">
      <option value="cadeau">Cadeau</option>
      <option value="poche">Argent de poche (en plus)</option>
      <option value="ajustement">Correction (+ ou -)</option>
    </select>
    <label for="ppot">Pot (pour une correction seulement)</label>
    <select id="ppot" name="pot">{pot_options}</select>
    <label for="pamount">Montant (une correction peut être négative : -2,50)</label>
    <input id="pamount" name="amount" inputmode="decimal" required placeholder="10">
    <label for="plabel">Libellé</label>
    <input id="plabel" name="label" maxlength="60" placeholder="Anniversaire de Mamie">
    <button class="btn btn-primary btn-big" type="submit">Verser</button>
  </form>
</section>
<section class="card">
  <h2>Réglages</h2>
  <form method="post" action="/parent/reglages" class="form">
    <label for="name">Prénom</label>
    <input id="name" name="name" maxlength="30" value="{name}">
    <label for="allowance">Argent de poche chaque semaine (0 = aucun versement automatique)</label>
    <input id="allowance" name="allowance" inputmode="decimal" value="{allowance}">
    <label for="day">Versé le</label>
    <select id="day" name="day">{days}</select>
    {next_allowance}
    <button class="btn btn-primary btn-big" type="submit">Enregistrer</button>
  </form>
</section>
<section class="card">
  <h2>Intérêts</h2>
  <p>Taux versé : <b>{net} par an</b>, sur le pot Épargner et les objectifs, un douzième le 1er de chaque mois.</p>
  <form method="post" action="/parent/taux" class="form">
    <label class="check"><input type="radio" name="mode" value="bce"{bce_on}> Taux de dépôt de la BCE, net d'impôts : {bce} au {bce_day}, mis à jour chaque jour</label>
    <label for="tax">Impôts retirés du taux de la BCE, en % (flat tax 2026 : 31,4)</label>
    <input id="tax" name="tax" inputmode="decimal" value="{tax}">
    <label class="check"><input type="radio" name="mode" value="fixe"{fixed_on}> Taux fixe que je choisis</label>
    <label for="fixed">Taux fixe net, en % par an (0 à 20)</label>
    <input id="fixed" name="fixed" inputmode="decimal" value="{fixed}">
    <button class="btn" type="submit">Enregistrer</button>
  </form>
</section>
<section class="card">
  <h2>Répartition conseillée</h2>
  <p class="muted small">Proposée chaque fois qu'elle range l'argent reçu. Elle peut la changer.</p>
  <form method="post" action="/parent/repartition" class="form split">
    <label>🛍️ Dépenser (%)<input name="depenser" type="number" min="0" max="100" value="{s0}"></label>
    <label>🐷 Épargner (%)<input name="epargner" type="number" min="0" max="100" value="{s1}"></label>
    {share_split}
    <button class="btn" type="submit">Enregistrer</button>
  </form>
</section>
<section class="card">
  <h2>Pot Partager</h2>
  <form method="post" action="/parent/partager" class="form">
    <label class="check"><input type="checkbox" name="on" value="1"{share_on}> Pot 💝 Partager ouvert (cadeaux, dons)</label>
    <button class="btn" type="submit">Enregistrer</button>
  </form>
  <p class="muted small">Fermé : seulement Dépenser et Épargner. Ce qu'il contenait passe dans Épargner, et sa part de la répartition aussi.</p>
</section>
<section class="card">
  <h2>Investir</h2>
  <form method="post" action="/parent/investir" class="form">
    <label class="check"><input type="checkbox" name="on" value="1"{invest_on}> Onglet Investir ouvert (projets d'entreprises et fusées)</label>
    <label for="bet_min">Mise obligatoire chaque semaine, en euros (0 : pas obligatoire)</label>
    <input id="bet_min" name="bet_min" inputmode="decimal" value="{bet_min}">
    <button class="btn" type="submit">Enregistrer</button>
  </form>
  <p class="muted small">Chaque semaine, elle doit miser au moins ce montant sur l'un des quatre projets, au choix. Un projet très prudent, sans perte possible, est toujours proposé. Si elle n'a rien misé le dimanche soir, ce montant est placé automatiquement sur ce projet très prudent (ou ce qui reste dans son pot Épargner, si c'est moins).</p>
  <p class="muted small">Tout est fictif et calculé par l'app, sans possibilité de rejouer un tirage. Les gains et les pertes comptent dans sa tirelire : si elle gagne, c'est à vous d'honorer la différence en vrai argent ; si elle perd, la somme disparaît de la tirelire. Elle ne peut jamais miser plus que ce qu'elle a.</p>
</section>
<section class="card">
  <h2>Leçons</h2>
  <p class="muted">{unlocked} leçon(s) sur {total} débloquée(s). Les leçons pas encore faites s'accumulent d'un jour à l'autre.</p>
  <form method="post" action="/parent/lecons-par-jour" class="form">
    <label for="per_day">Nouvelles leçons par jour (1 à 15)</label>
    <input id="per_day" name="per_day" type="number" min="1" max="15" value="{per_day}">
    <button class="btn" type="submit">Enregistrer</button>
  </form>
  <form method="post" action="/parent/essais-par-jour" class="form">
    <label for="tries">Essais par jour pour réussir le quiz d'une leçon (1 à 10)</label>
    <input id="tries" name="tries" type="number" min="1" max="10" value="{tries}">
    <button class="btn" type="submit">Enregistrer</button>
  </form>
  <p class="muted small">Une leçon déjà réussie peut être refaite sans limite.</p>
  <form method="post" action="/parent/lecon"><button class="btn" type="submit">Débloquer la leçon suivante</button></form>
  <form method="post" action="/parent/lecons/reinitialiser" class="form">
    <label class="check"><input type="checkbox" name="sure" value="1" required> Effacer les leçons réussies et repartir de la leçon 1 (l'argent ne bouge pas)</label>
    <button class="btn" type="submit">Remettre les leçons à zéro</button>
  </form>
</section>
<section class="card">
  <h2>Derniers mouvements</h2>
  {moves}
</section>
<form method="post" action="/parent/quitter"><button class="btn btn-big" type="submit">Quitter l'espace parent</button></form>"#,
        notice = notice(msg),
        pots = format!("{}<p class=\"muted small\">À ranger : {}</p>", pots_grid(&pots, s.share_on), euros(pots[0])),
        pot_options = Pot::ALL.iter().map(|p| format!("<option value=\"{}\">{} {}</option>", p.key(), p.icon(), p.label())).collect::<String>(),
        s0 = s.split[0],
        s1 = s.split[1],
        share_split = if s.share_on {
            format!(r#"<label>💝 Partager (%)<input name="partager" type="number" min="0" max="100" value="{}"></label>"#, s.split[2])
        } else {
            String::new()
        },
        share_on = if s.share_on { " checked" } else { "" },
        name = esc(&s.child_name),
        allowance = euros(s.allowance).trim_end_matches(" €"),
        next_allowance = match next_allowance(s) {
            Some(d) => format!(
                "<p class=\"muted small\">Prochain versement automatique : {} {} ({}). Il n'est pas versé tout de suite : pour donner de l'argent maintenant, utilise « Donner de l'argent » plus haut.</p>",
                DAYS[d.weekday().num_days_from_monday() as usize],
                fr_date(&d.to_string()),
                euros(s.allowance)
            ),
            None => String::new(),
        },
        net = percent(s.net_ppm()),
        bce = percent(s.bce_bp * 100),
        bce_day = s.bce_day.split('-').rev().collect::<Vec<_>>().join("/"),
        bce_on = if s.rate_bce { " checked" } else { "" },
        fixed_on = if s.rate_bce { "" } else { " checked" },
        tax = percent(s.tax_bp * 100).trim_end_matches(" %"),
        fixed = percent(s.fixed_bp * 100).trim_end_matches(" %"),
        unlocked = unlocked.min(LESSONS.len() as i64),
        per_day = s.lessons_per_day,
        tries = s.tries_per_day,
        total = LESSONS.len(),
        moves = moves_list(moves, true),
        invest_on = if s.invest_on { " checked" } else { "" },
        bet_min = if s.bet_min > 0 { euros(s.bet_min).trim_end_matches(" €").to_string() } else { "0".into() },
    );
    layout("Parent", "", &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_round_trip() {
        assert_eq!(euros(1250), "12,50 €");
        assert_eq!(euros(500), "5 €");
        assert_eq!(euros(-5), "-0,05 €");
        assert_eq!(parse_euros("2,5"), Some(250));
        assert_eq!(parse_euros(" 12.05 € "), Some(1205));
        assert_eq!(parse_euros("3"), Some(300));
        assert_eq!(parse_euros(",5"), Some(50));
        assert_eq!(split_amount(1000, [50, 40, 10]), [500, 400, 100]);
        assert_eq!(split_amount(333, [50, 40, 10]), [166, 134, 33]);
        for bad in ["", "0", "-2", "1,234", "abc", "1e3", "99999999"] {
            assert_eq!(parse_euros(bad), None, "{bad}");
        }
    }
}
