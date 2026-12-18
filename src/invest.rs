//! Page « Investir » : projets d'entreprises de la semaine (et fusées, plus bas).
//! Toujours montrer le risque avant de miser, jamais de mécanique de casino :
//! pas de séries, pas de « rejoue pour te refaire », pas de gros chiffres clignotants.

use chrono::NaiveDate;

use crate::projects::{self, Bet, Offer};
use crate::views::{esc, euros, fr_date, layout, notice};

pub const WARNING: &str =
    "Une estimation n'est pas une promesse ! Ne mise que de l'argent que tu acceptes de perdre.";

/// 850 -> « 8,5 »
pub fn tenths(per_mille: i64) -> String {
    let t = (per_mille + 50) / 100;
    if t % 10 == 0 { format!("{}", t / 10) } else { format!("{},{}", t / 10, t % 10) }
}

pub fn risk_badge(risk: i64) -> String {
    let p = projects::profile(risk);
    let dots = "●".repeat(risk as usize) + &"○".repeat(3 - risk as usize);
    format!("<span class=\"risk r{risk}\" title=\"Niveau de risque {risk} sur 3\">{} <span aria-hidden=\"true\">{dots}</span></span>", p.label)
}

/// Dix ronds : les chances de réussite, à voir d'un coup d'œil.
fn chance_dots(per_mille: i64) -> String {
    let full = ((per_mille + 50) / 100) as usize; // arrondi au rond le plus proche
    let dots: String = (0..10).map(|i| if i < full { "<i class=\"y\"></i>" } else { "<i></i>" }).collect();
    format!("<span class=\"dots\" aria-hidden=\"true\">{dots}</span>")
}

fn weeks(n: i64) -> String {
    format!("{n} semaine{}", if n > 1 { "s" } else { "" })
}

fn offer_card(o: &Offer, bet: Option<&Bet>, savings: i64) -> String {
    let p = projects::profile(o.risk);
    let action = match bet {
        Some(b) => format!(
            "<p class=\"placed\">✅ Tu as misé <b>{}</b>. Résultat le {}.</p>",
            euros(b.amount),
            fr_date(&o.matures.to_string())
        ),
        None if savings <= 0 => "<p class=\"muted small\">Il te faut de l'argent dans ton pot Épargner pour miser.</p>".to_string(),
        None => format!(
            r#"<details><summary>Miser sur ce projet</summary>
  <form method="post" action="/investir/projets/{slot}" class="form bet">
    <label for="stake{slot}">Combien veux-tu miser ? (tu as {savings})</label>
    <input id="stake{slot}" name="amount" inputmode="decimal" required placeholder="2" data-gain="{gain}" data-loss="{loss}" data-max="{max}">
    <p class="neg small" data-over hidden>C'est plus que ce que tu as.</p>
    <p class="preview" aria-live="polite" hidden>Si ça marche, environ <b class="pos" data-win></b>.<br>Si ça rate, jusqu'à <b class="neg" data-lose></b>.</p>
    <p class="warning">⚠️ Les chances sont de {chance} sur 10. {warning}</p>
    <button class="btn btn-primary btn-big" type="submit">Je mise</button>
  </form>
</details>"#,
            slot = o.slot,
            savings = euros(savings),
            gain = o.gain,
            loss = o.loss,
            max = savings,
            chance = tenths(o.chance),
            warning = WARNING,
        ),
    };
    format!(
        r#"<article class="card offer">
  <div class="offer-head"><span class="big-icon">{icon}</span><div><h3>{name}</h3>{badge}</div></div>
  <p><b>Notre projet :</b> {pitch}.</p>
  <dl class="facts">
    <div><dt>Gain estimé</dt><dd class="pos">+{gain} %</dd></div>
    <div><dt>Perte possible</dt><dd class="neg">jusqu'à −{loss} %</dd></div>
    <div><dt>Chances de réussite</dt><dd>{chance} sur 10 {dots}</dd></div>
    <div><dt>Résultat</dt><dd>dans {weeks}, le {day}</dd></div>
  </dl>
  {action}
</article>"#,
        icon = o.icon(),
        name = esc(o.name()),
        badge = risk_badge(o.risk),
        pitch = esc(o.pitch()),
        gain = o.gain,
        loss = o.loss,
        chance = tenths(o.chance),
        dots = chance_dots(o.chance),
        weeks = weeks(p.weeks),
        day = fr_date(&o.matures.to_string()),
    )
}

fn running_list(bets: &[Bet]) -> String {
    if bets.is_empty() {
        return "<p class=\"muted\">Aucune mise en cours.</p>".into();
    }
    let items: String = bets
        .iter()
        .map(|b| {
            format!(
                "<li><span><b>{icon} {name}</b><small>{badge} · misé le {placed} · résultat le {day}</small></span><span class=\"amt\">{amount}</span></li>",
                icon = b.offer.icon(),
                name = esc(b.offer.name()),
                badge = projects::profile(b.offer.risk).label,
                day = fr_date(&b.offer.matures.to_string()),
                placed = fr_date(&b.day),
                amount = euros(b.amount),
            )
        })
        .collect();
    format!("<ul class=\"moves\">{items}</ul>")
}

/// Texte d'un résultat : histoire de l'entreprise et « Ce qu'on retient ».
pub fn result_text(b: &Bet) -> (bool, &'static str, &'static str) {
    let ok = b.success.unwrap_or(false);
    let c = projects::COMPANIES[b.offer.company];
    let p = projects::profile(b.offer.risk);
    if ok { (true, c.2, p.lesson_win) } else { (false, c.3, p.lesson_loss) }
}

fn results_list(bets: &[Bet]) -> String {
    if bets.is_empty() {
        return "<p class=\"muted\">Pas encore de résultat. Le premier arrive une semaine après ta première mise.</p>".into();
    }
    bets.iter()
        .map(|b| {
            let (ok, story, lesson) = result_text(b);
            let back = b.payout.unwrap_or(0);
            let diff = back - b.amount;
            format!(
                r#"<article class="outcome {cls}">
  <p><b>{icon} {name}</b> <span class="muted small">· {badge} · le {day}</span></p>
  <p>{title} {story}</p>
  <p>Tu avais misé {amount}, tu as récupéré <b>{back}</b> ({diff}).</p>
  <p class="retiens"><b>Ce qu'on retient :</b> {lesson}</p>
</article>"#,
                cls = if ok { "good" } else { "bad" },
                icon = b.offer.icon(),
                name = esc(b.offer.name()),
                badge = projects::profile(b.offer.risk).label,
                day = fr_date(&b.offer.matures.to_string()),
                title = if ok { "Le projet a réussi." } else { "Le projet a raté." },
                story = esc(story),
                amount = euros(b.amount),
                back = euros(back),
                diff = if diff >= 0 { format!("<span class=\"pos\">+{}</span>", euros(diff)) } else { format!("<span class=\"neg\">−{}</span>", euros(-diff)) },
                lesson = esc(lesson),
            )
        })
        .collect()
}

pub struct Invest<'a> {
    pub on: bool,
    pub today: NaiveDate,
    pub savings: i64,
    pub offers: &'a [Offer],
    pub this_week: &'a [Bet],
    pub running: &'a [Bet],
    pub results: &'a [Bet],
    pub rockets: String,
    pub msg: Option<&'a str>,
}

pub fn page(v: Invest) -> String {
    if !v.on {
        let body = "<h1>Investir</h1><section class=\"card\"><p>Cet espace est fermé pour l'instant. Demande à ton parent de l'ouvrir.</p></section>";
        return layout("Investir", "Investir", body);
    }
    let cards: String = v
        .offers
        .iter()
        .map(|o| offer_card(o, v.this_week.iter().find(|b| b.offer.slot == o.slot), v.savings))
        .collect();
    let monday = projects::monday(projects::week_of(v.today));
    let body = format!(
        r#"{notice}
<h1>Investir</h1>
<p class="muted">Argent fictif : c'est pour apprendre. Investir, c'est prendre un risque : plus on peut gagner, plus on peut perdre.</p>
<section>
  <h2>Les projets de la semaine</h2>
  <p class="muted small">Chaque lundi, trois entreprises inventées te présentent un projet. Semaine du {monday}. Une mise par projet, avec l'argent de ton pot Épargner. L'argent est bloqué jusqu'au résultat.</p>
  {cards}
</section>
<section class="card">
  <h2>Mes mises en cours</h2>
  {running}
</section>
<section class="card">
  <h2>Les résultats</h2>
  {results}
</section>
{rockets}"#,
        notice = notice(v.msg),
        monday = fr_date(&monday.to_string()),
        running = running_list(v.running),
        results = results_list(v.results),
        rockets = v.rockets,
    );
    layout("Investir", "Investir", &body)
}
