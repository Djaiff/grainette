//! « Machine à futur » : avec ce que j'ai déjà épargné, si je mets X € de côté chaque
//! semaine pendant N mois, combien j'aurai, et combien les intérêts m'auront offert ?
//! On part de l'épargne actuelle (pot Épargner + objectifs en cours). Chaque mois : on
//! ajoute semaine × 52 / 12, puis les intérêts du mois au taux du parent.

use crate::views::{euros, layout};

/// Un mois de la simulation, en centimes (arrondis à l'affichage seulement).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Month {
    pub month: u32,
    /// Ce que l'enfant a mis elle-même (épargne de départ comprise).
    pub put: f64,
    /// Ce que les intérêts ont ajouté.
    pub interest: f64,
}

impl Month {
    pub fn total(&self) -> f64 {
        self.put + self.interest
    }
}

/// `net_ppm` : taux annuel net en millionièmes ; les intérêts sont versés chaque mois (taux / 12).
pub fn simulate(start_cents: i64, weekly_cents: i64, months: u32, net_ppm: i64) -> Vec<Month> {
    let deposit = weekly_cents as f64 * 52.0 / 12.0;
    let rate = net_ppm.max(0) as f64 / 12_000_000.0;
    let start = start_cents.max(0) as f64;
    let (mut put, mut balance) = (start, start);
    (1..=months)
        .map(|m| {
            put += deposit;
            balance += deposit;
            balance += balance * rate;
            Month { month: m, put, interest: balance - put }
        })
        .collect()
}

/// Environ six mois répartis jusqu'au dernier, pour les barres.
pub fn bar_months(months: u32) -> Vec<u32> {
    let n = months.min(6);
    let mut out: Vec<u32> = (1..=n).map(|i| (months * i).div_ceil(n)).collect();
    out.dedup();
    out
}

fn duration(m: u32) -> String {
    if m % 12 == 0 {
        let y = m / 12;
        format!("{y} an{}", if y > 1 { "s" } else { "" })
    } else {
        format!("{m} mois")
    }
}

fn cents(v: f64) -> i64 {
    v.round() as i64
}

fn bars(sim: &[Month]) -> String {
    let Some(last) = sim.last() else { return String::new() };
    let picks = bar_months(last.month);
    let max = last.total().max(1.0);
    let (w, h, top, bottom) = (320.0, 170.0, 18.0, 20.0);
    let slot = w / picks.len() as f64;
    let bw = (slot * 0.62).min(38.0);
    let scale = |v: f64| (h - top - bottom) * v / max;
    let base = h - bottom;
    let mut svg = String::new();
    for (i, m) in picks.iter().enumerate() {
        let mo = &sim[*m as usize - 1];
        let x = slot * i as f64 + (slot - bw) / 2.0;
        let hp = scale(mo.put);
        let hi = scale(mo.interest);
        // Le bleu en bas, le doré au-dessus, séparés par un filet de 2 px.
        let gap = if hi >= 1.0 { 2.0 } else { 0.0 };
        svg.push_str(&format!(
            r#"<g><title>Après {d} : {total}, dont {put} mis par toi et {int} d'intérêts</title>
<rect class="put" x="{x:.1}" y="{yp:.1}" width="{bw:.1}" height="{hp:.1}" rx="3"/>
<rect class="int" x="{x:.1}" y="{yi:.1}" width="{bw:.1}" height="{hi2:.1}" rx="3"/>
<text class="axis" x="{cx:.1}" y="{h}" text-anchor="middle">{d}</text></g>"#,
            d = duration(*m),
            total = euros(cents(mo.total())),
            put = euros(cents(mo.put)),
            int = euros(cents(mo.interest)),
            yp = base - hp,
            yi = base - hp - hi,
            hi2 = (hi - gap).max(0.0),
            cx = x + bw / 2.0,
        ));
        if i + 1 == picks.len() {
            svg.push_str(&format!(
                r#"<text class="val" x="{:.1}" y="{:.1}" text-anchor="middle">{}</text>"#,
                x + bw / 2.0,
                base - hp - hi - 5.0,
                euros(cents(mo.total()))
            ));
        }
    }
    format!(
        r#"<svg class="chart future" viewBox="0 0 {w} {h}" role="img" aria-label="Après {d} : {total}, dont {int} d'intérêts">
<line class="grid" x1="0" x2="{w}" y1="{base}" y2="{base}"/>{svg}</svg>"#,
        d = duration(last.month),
        total = euros(cents(last.total())),
        int = euros(cents(last.interest)),
    )
}

/// Phrase de résultat, selon qu'elle a déjà de l'épargne et qu'elle ajoute quelque chose.
fn sentence(start: i64, weekly: i64, months: u32, last: &Month) -> String {
    let (dur, total, int) = (duration(months), euros(cents(last.total())), euros(cents(last.interest)));
    let now = if start > 0 { format!("Aujourd'hui, tu as <b>{}</b> d'épargne. ", euros(start)) } else { String::new() };
    let plan = if weekly > 0 {
        format!("Si tu mets <b>{}</b> de côté chaque semaine pendant <b>{dur}</b>", euros(weekly))
    } else {
        format!("Si tu n'y touches pas pendant <b>{dur}</b>")
    };
    format!(r#"<p class="future-sum">{now}{plan}, tu auras <b>{total}</b>, dont <b class="gold">{int}</b> offerts par les intérêts.</p>"#)
}

pub fn page(start: i64, weekly: i64, months: u32, net_ppm: i64) -> String {
    let sim = simulate(start, weekly, months, net_ppm);
    let last = sim.last().copied().unwrap_or(Month { month: 0, put: 0.0, interest: 0.0 });
    let rate = crate::views::percent(net_ppm);
    let body = format!(
        r#"<p><a href="/objectifs">← Objectifs</a></p>
<h1>🔮 Machine à futur</h1>
<section class="card">
  <form method="get" action="/futur" class="form" data-autosubmit>
    <label for="semaine">Par semaine : <output for="semaine" data-out="euros">{weekly_s}</output></label>
    <input id="semaine" name="semaine" type="range" min="0" max="1000" step="50" value="{weekly}">
    <label for="mois">Pendant : <output for="mois" data-out="mois">{dur}</output></label>
    <input id="mois" name="mois" type="range" min="1" max="36" step="1" value="{months}">
    <noscript><button class="btn" type="submit">Calculer</button></noscript>
  </form>
</section>
<section class="card">
  {sentence}
  {bars}
  <p class="legend"><span class="sw put"></span> Bleu : ton épargne et ce que tu ajoutes. <span class="sw int"></span> Doré : ce que les intérêts ont ajouté.</p>
  <p class="muted small">Intérêts de {rate} par an sur le pot Épargner, versés chaque mois (un douzième à chaque fois). Plus tu attends, plus les intérêts grossissent : ils gagnent eux aussi des intérêts !</p>
</section>"#,
        weekly_s = euros(weekly),
        dur = duration(months),
        sentence = sentence(start, weekly, months, &last),
        bars = bars(&sim),
    );
    layout("Machine à futur", "Objectifs", &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_adds_monthly_savings_then_interest() {
        // 2 € par semaine = 8,67 € par mois ; 2 % par mois (24 % par an).
        let s = simulate(0, 200, 12, 240_000);
        assert_eq!(s.len(), 12);
        let m1 = s[0];
        assert!((m1.put - 866.667).abs() < 0.01);
        assert!((m1.interest - 17.333).abs() < 0.01);
        let last = s[11];
        assert!((last.put - 10_400.0).abs() < 0.01, "52 semaines × 2 €");
        // Somme d'une suite géométrique : d × (1+r) × ((1+r)^12 − 1) / r
        let expected = 866.6667 * 1.02 * (1.02f64.powi(12) - 1.0) / 0.02;
        assert!((last.total() - expected).abs() < 0.1, "{} {expected}", last.total());
        assert_eq!(cents(last.total()), 11_856);
        assert!(simulate(0, 200, 12, 0).iter().all(|m| m.interest == 0.0));
    }

    #[test]
    fn simulation_starts_from_current_savings() {
        // 50 € déjà épargnés, rien ajouté, 2 % par mois pendant 12 mois : 50 × 1,02^12.
        let s = simulate(5_000, 0, 12, 240_000);
        assert_eq!(cents(s[11].put), 5_000);
        assert_eq!(cents(s[11].total()), cents(5_000.0 * 1.02f64.powi(12)));
        assert_eq!(cents(s[11].total()), 6_341);
        // Avec un versement, l'épargne de départ s'ajoute à la simulation sans départ.
        let both = simulate(5_000, 200, 12, 240_000)[11].total();
        assert!((both - simulate(0, 200, 12, 240_000)[11].total() - s[11].total()).abs() < 0.01);
    }

    #[test]
    fn about_six_bars() {
        assert_eq!(bar_months(12), vec![2, 4, 6, 8, 10, 12]);
        assert_eq!(bar_months(36), vec![6, 12, 18, 24, 30, 36]);
        assert_eq!(bar_months(7), vec![2, 3, 4, 5, 6, 7]);
        assert_eq!(bar_months(3), vec![1, 2, 3]);
        assert_eq!(bar_months(1), vec![1]);
    }
}
