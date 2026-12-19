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
    // 850 ‰ -> 8,5 sur 10 : un dixième de « sur 10 » vaut 10 ‰.
    let t = (per_mille + 5) / 10;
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
    <p class="preview" aria-live="polite" hidden>Si ça marche, environ <b class="pos" data-win></b>.<br>{if_fail}</p>
    <p class="warning">{warning}</p>
    <button class="btn btn-primary btn-big" type="submit">Je mise</button>
  </form>
</details>"#,
            slot = o.slot,
            savings = euros(savings),
            gain = o.gain,
            loss = o.loss,
            max = savings,
            if_fail = if o.loss == 0 {
                "Si ça rate, tu récupères toute ta mise.".to_string()
            } else {
                "Si ça rate, jusqu'à <b class=\"neg\" data-lose></b>.".to_string()
            },
            warning = if o.loss == 0 {
                format!("🛡️ Les chances sont de {} sur 10. Ta mise est protégée : au pire, tu la récupères sans gain.", tenths(o.chance))
            } else {
                format!("⚠️ Les chances sont de {} sur 10. {WARNING}", tenths(o.chance))
            },
        ),
    };
    format!(
        r#"<article class="card offer">
  <div class="offer-head"><span class="big-icon">{icon}</span><div><h3>{name}</h3>{badge}</div></div>
  <p><b>Notre projet :</b> {pitch}.</p>
  <dl class="facts">
    <div><dt>Gain estimé</dt><dd class="pos">+{gain} %</dd></div>
    <div><dt>Perte possible</dt>{loss}</div>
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
        loss = if o.loss == 0 { "<dd class=\"pos\">aucune</dd>".to_string() } else { format!("<dd class=\"neg\">jusqu'à −{} %</dd>", o.loss) },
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
    /// Mise obligatoire chaque semaine, en centimes (0 : pas obligatoire).
    pub bet_min: i64,
}

/// Rappel de la mise obligatoire, tant qu'aucune mise n'est faite cette semaine.
pub fn bet_reminder(bet_min: i64, none_yet: bool) -> String {
    if bet_min <= 0 || !none_yet {
        return String::new();
    }
    format!(
        r#"<p class="must">📣 <b>Cette semaine, mise au moins {min} sur un projet.</b> Tu choisis lequel ! Le très prudent ne peut pas te faire perdre d'argent. Si tu n'as rien misé dimanche soir, Grainette misera {min} pour toi sur le projet très prudent.</p>"#,
        min = euros(bet_min)
    )
}

pub fn page(v: Invest) -> String {
    if !v.on {
        let body = "<h1>Investir</h1><section class=\"card\"><p>Cet espace est fermé pour l'instant. Demande à ton parent de l'ouvrir.</p></section>";
        return layout("Investir", "Investir", body);
    }
    // Du moins risqué au plus risqué.
    let mut offers: Vec<&Offer> = v.offers.iter().collect();
    offers.sort_by_key(|o| o.risk);
    let cards: String = offers
        .into_iter()
        .map(|o| offer_card(o, v.this_week.iter().find(|b| b.offer.slot == o.slot), v.savings))
        .collect();
    let monday = projects::monday(projects::week_of(v.today));
    let body = format!(
        r#"{notice}
<h1>Investir</h1>
<p class="muted">Argent fictif : c'est pour apprendre. Investir, c'est prendre un risque : plus on peut gagner, plus on peut perdre.</p>
<section class="projects">
  <h2>Les projets de la semaine</h2>
  <p class="muted small">Chaque lundi, quatre entreprises inventées te présentent un projet, du très prudent (tu ne peux pas perdre) à l'audacieux. Semaine du {monday}. Une mise par projet, avec l'argent de ton pot Épargner. L'argent est bloqué jusqu'au résultat.</p>
  {must}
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
        must = bet_reminder(v.bet_min, v.this_week.is_empty()),
        running = running_list(v.running),
        results = results_list(v.results),
        rockets = v.rockets,
    );
    layout("Investir", "Investir", &body)
}

// ---------- Fusées ----------

/// +1,2 % / −0,4 %
pub fn pct(x: f64) -> String {
    let v = (x * 1000.0).round() / 10.0;
    let s = format!("{:.1}", v.abs()).replace('.', ",");
    if v > 0.0 {
        format!("<span class=\"pos\">+{s} %</span>")
    } else if v < 0.0 {
        format!("<span class=\"neg\">−{s} %</span>")
    } else {
        format!("{s} %")
    }
}

fn price_str(p: f64) -> String {
    format!("{p:.2}").replace('.', ",")
}

/// Courbe des 30 derniers jours, en SVG (pas de bibliothèque). Survol : le prix du jour.
pub fn chart(points: &[(NaiveDate, f64)]) -> String {
    let (w, h, left, top, bottom) = (320.0, 120.0, 44.0, 8.0, 18.0);
    let lo = points.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    let hi = points.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    let span = if hi - lo < 1e-9 { 1.0 } else { hi - lo };
    let n = points.len().max(2) as f64 - 1.0;
    let x = |i: usize| left + (w - left - 4.0) * i as f64 / n;
    let y = |p: f64| top + (h - top - bottom) * (1.0 - (p - lo) / span);
    let line: String = points.iter().enumerate().map(|(i, p)| format!("{:.1},{:.1} ", x(i), y(p.1))).collect();
    let hits: String = points
        .iter()
        .enumerate()
        .map(|(i, (d, p))| {
            format!(
                r#"<circle class="hit" cx="{:.1}" cy="{:.1}" r="7"><title>{} : {}</title></circle>"#,
                x(i),
                y(*p),
                fr_date(&d.to_string()).get(0..5).unwrap_or(""),
                price_str(*p)
            )
        })
        .collect();
    let last = points.last().map(|p| p.1).unwrap_or(lo);
    format!(
        r#"<svg class="chart" viewBox="0 0 {w} {h}" role="img" aria-label="Prix sur 30 jours : de {first} à {last_s}, entre {lo_s} et {hi_s}">
  <line class="grid" x1="{left}" x2="{w}" y1="{yhi:.1}" y2="{yhi:.1}"/><line class="grid" x1="{left}" x2="{w}" y1="{ylo:.1}" y2="{ylo:.1}"/>
  <text class="axis" x="{lx}" y="{yhi_t:.1}" text-anchor="end">{hi_s}</text><text class="axis" x="{lx}" y="{ylo_t:.1}" text-anchor="end">{lo_s}</text>
  <text class="axis" x="{left}" y="{h}" >il y a 30 jours</text><text class="axis" x="{w}" y="{h}" text-anchor="end">aujourd'hui</text>
  <polyline class="line" points="{line}"/>
  <circle class="end" cx="{ex:.1}" cy="{ey:.1}" r="4"/>
  {hits}
</svg>"#,
        first = price_str(points.first().map(|p| p.1).unwrap_or(lo)),
        last_s = price_str(last),
        lo_s = price_str(lo),
        hi_s = price_str(hi),
        yhi = y(hi),
        ylo = y(lo),
        yhi_t = y(hi) + 4.0,
        ylo_t = y(lo) + 4.0,
        lx = left - 6.0,
        ex = x(points.len().saturating_sub(1)),
        ey = y(last),
    )
}

pub const SELL_WARNING: &str =
    "Vendre quand ça baisse rend la perte définitive. Certains investisseurs préfèrent attendre que ça remonte… sans garantie.";

fn rocket_card(v: &crate::rockets::View, savings: i64) -> String {
    let r = &crate::rockets::ROCKETS[v.rocket];
    let k = v.rocket;
    let h = v.holding;
    let mine = if h.units > 0.0 {
        let diff = v.worth - h.basis;
        let res = if diff >= 0 { format!("<span class=\"pos\">+{}</span>", euros(diff)) } else { format!("<span class=\"neg\">−{}</span>", euros(-diff)) };
        format!(
            r#"<dl class="facts mine">
    <div><dt>J'ai mis</dt><dd>{basis}</dd></div>
    <div><dt>Ça vaut</dt><dd>{worth}</dd></div>
    <div><dt>Résultat</dt><dd>{res}</dd></div>
  </dl>
  <details><summary>Récupérer de l'argent</summary>
    {warn}
    <form method="post" action="/investir/fusees/{k}/recuperer" class="inline">
      <input name="amount" inputmode="decimal" placeholder="Montant" aria-label="Montant à récupérer">
      <button class="btn" type="submit">Récupérer</button>
    </form>
    <form method="post" action="/investir/fusees/{k}/recuperer"><input type="hidden" name="all" value="1"><button class="btn btn-ghost" type="submit">Tout récupérer ({worth})</button></form>
  </details>"#,
            basis = euros(h.basis),
            worth = euros(v.worth),
            warn = if diff < 0 { format!("<p class=\"warning\">⚠️ {SELL_WARNING}</p>") } else { String::new() },
        )
    } else {
        String::new()
    };
    let invest = if savings > 0 {
        format!(
            r#"<details><summary>Investir dans {name}</summary>
    <p class="warning">⚠️ Sur un mauvais mois, cette fusée peut perdre {bad}. N'investis que de l'argent dont tu n'as pas besoin bientôt, et ne mets pas tout dans la même fusée.</p>
    <form method="post" action="/investir/fusees/{k}/acheter" class="inline">
      <input name="amount" inputmode="decimal" required placeholder="Montant" aria-label="Montant à investir">
      <button class="btn btn-primary" type="submit">Investir</button>
    </form>
    <p class="muted small">Tu as {savings} dans ton pot Épargner.</p>
  </details>"#,
            name = r.name,
            bad = r.bad_month,
            savings = euros(savings),
        )
    } else {
        String::new()
    };
    format!(
        r#"<article class="card rocket" id="fusee{k}">
  <div class="offer-head"><span class="big-icon">{icon}</span><div><h3>{name}</h3>{badge}</div><div class="price"><b>{price}</b><small>{day} aujourd'hui</small></div></div>
  <p class="muted small">{pitch}</p>
  {chart}
  <p class="small">Sur 30 jours : {month}</p>
  {mine}
  {invest}
</article>"#,
        icon = r.icon,
        name = r.name,
        badge = risk_badge(r.risk),
        price = price_str(v.price),
        day = pct(v.day_change),
        pitch = r.pitch,
        chart = chart(&v.last30),
        month = pct(v.month_change),
    )
}

pub fn rockets_section(views: &[crate::rockets::View], savings: i64) -> String {
    let cards: String = views.iter().map(|v| rocket_card(v, savings)).collect();
    let (basis, worth) = views.iter().fold((0, 0), |(b, w), v| (b + v.holding.basis, w + v.worth));
    let summary = if basis > 0 {
        let diff = worth - basis;
        format!(
            "<p>Dans tes fusées : <b>{}</b> pour {} investis ({}).</p>",
            euros(worth),
            euros(basis),
            if diff >= 0 { format!("<span class=\"pos\">+{}</span>", euros(diff)) } else { format!("<span class=\"neg\">−{}</span>", euros(-diff)) }
        )
    } else {
        String::new()
    };
    format!(
        r#"<section>
  <h2>Les fusées</h2>
  <p class="muted small">Trois fusées d'un marché inventé. Leur prix change chaque jour, tout seul : personne ne peut le prévoir. Sur quelques jours, c'est le hasard ; sur longtemps, elles ont tendance à monter… sans garantie.</p>
  {summary}
  {cards}
</section>"#
    )
}

#[cfg(test)]
mod chance_tests {
    #[test]
    fn chances_read_out_of_ten() {
        assert_eq!(super::tenths(900), "9");
        assert_eq!(super::tenths(850), "8,5");
        assert_eq!(super::tenths(424), "4,2");
    }
}
