//! Investir, partie B : trois « fusées », un marché inventé avec un prix par jour.
//! Le prix suit un chemin aléatoire fixé par la graine de l'installation : le même jour
//! donne toujours le même prix, côté serveur, sans que l'enfant puisse rien y changer.
//! Les parts sont achetées avec le pot Épargner et revendues vers lui.

use chrono::{Duration, NaiveDate};
use rusqlite::{params, Connection, Result};

use crate::db::{self, Pot};
use crate::rng;

pub struct Rocket {
    pub name: &'static str,
    pub icon: &'static str,
    pub risk: i64,
    /// Tendance et agitation par jour (0.00025 = 0,025 %).
    pub drift: f64,
    pub vol: f64,
    /// Probabilité d'un saut par jour (Supernova seulement).
    pub jump: f64,
    pub pitch: &'static str,
    pub bad_month: &'static str,
}

pub const ROCKETS: [Rocket; 3] = [
    Rocket {
        name: "Tortue",
        icon: "🐢",
        risk: 1,
        drift: 0.00025,
        vol: 0.004,
        jump: 0.0,
        pitch: "Lente mais tranquille : elle monte doucement et bouge peu.",
        bad_month: "environ 2 %",
    },
    Rocket {
        name: "Comète",
        icon: "☄️",
        risk: 2,
        drift: 0.0005,
        vol: 0.014,
        jump: 0.0,
        pitch: "Plus rapide, mais elle monte et descend souvent.",
        bad_month: "environ 10 %",
    },
    Rocket {
        name: "Supernova",
        icon: "💥",
        risk: 3,
        drift: 0.0009,
        vol: 0.035,
        jump: 0.02,
        pitch: "Très agitée : elle peut faire des bonds énormes, dans un sens comme dans l'autre.",
        bad_month: "la moitié, voire plus",
    },
];

pub const START_PRICE: f64 = 100.0;
pub const FLOOR: f64 = 5.0;
/// Jours d'historique avant le premier jour d'utilisation.
pub const HISTORY_DAYS: i64 = 90;

fn epoch() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
}

/// Premier jour du marché : 90 jours avant le départ de l'app.
pub fn origin(start: NaiveDate) -> NaiveDate {
    start - Duration::days(HISTORY_DAYS)
}

/// Variation d'un jour donné pour une fusée (indépendante des autres jours).
fn daily_return(seed: u64, rocket: usize, day: NaiveDate) -> f64 {
    let r = &ROCKETS[rocket];
    let i = (day - epoch()).num_days() as u64;
    let k = rocket as u64;
    let mut ret = r.drift + r.vol * rng::normal(&[seed, 10, k, i]);
    if r.jump > 0.0 && rng::unit(&[seed, 11, k, i]) < r.jump {
        let size = 0.18 + 0.02 * rng::unit(&[seed, 12, k, i]);
        ret += if rng::unit(&[seed, 13, k, i]) < 0.5 { size } else { -size };
    }
    ret.max(-0.95)
}

/// Prix de chaque jour, de `origin` (100) jusqu'à `until` inclus.
pub fn prices(seed: u64, rocket: usize, origin: NaiveDate, until: NaiveDate) -> Vec<(NaiveDate, f64)> {
    let mut out = Vec::with_capacity((until - origin).num_days().max(0) as usize + 1);
    let mut p = START_PRICE;
    let mut d = origin;
    out.push((d, p));
    while d < until {
        d += Duration::days(1);
        p = (p * (1.0 + daily_return(seed, rocket, d))).max(FLOOR);
        out.push((d, p));
    }
    out
}

pub fn price(seed: u64, rocket: usize, origin: NaiveDate, day: NaiveDate) -> f64 {
    prices(seed, rocket, origin, day).last().map(|x| x.1).unwrap_or(START_PRICE)
}

/// Parts détenues et somme investie restante (coût moyen) d'une fusée.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Holding {
    pub units: f64,
    /// « J'ai mis » : ce qui reste de l'argent investi, en centimes.
    pub basis: i64,
}

pub fn holdings(conn: &Connection) -> Result<[Holding; 3]> {
    let mut out = [Holding::default(); 3];
    let mut stmt = conn.prepare(
        "SELECT kind, amount, rocket, units FROM moves WHERE kind IN ('investi', 'recupere') ORDER BY day, id",
    )?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, f64>(3)?)))?;
    for row in rows {
        let (kind, amount, rocket, units) = row?;
        let Some(h) = out.get_mut(rocket as usize) else { continue };
        if kind == "investi" {
            h.units += units;
            h.basis += amount;
        } else {
            let share = if h.units > 0.0 { (units / h.units).min(1.0) } else { 1.0 };
            h.basis -= (h.basis as f64 * share).round() as i64;
            h.units = (h.units - units).max(0.0);
            if h.units < 1e-9 {
                h.units = 0.0;
                h.basis = 0;
            }
        }
    }
    Ok(out)
}

/// Total investi et total récupéré dans les fusées, depuis le début.
pub fn traded(conn: &Connection) -> Result<(i64, i64)> {
    conn.query_row(
        "SELECT COALESCE(SUM(CASE WHEN kind = 'investi' THEN amount END), 0),
                COALESCE(SUM(CASE WHEN kind = 'recupere' THEN amount END), 0)
         FROM moves WHERE kind IN ('investi', 'recupere')",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
}

/// Valeur en centimes de parts à un prix donné.
pub fn value(units: f64, price: f64) -> i64 {
    (units * price * 100.0).round() as i64
}

#[derive(Debug, PartialEq)]
pub enum TradeError {
    NotEnough,
}

/// Achète pour `amount` centimes de parts au prix du jour, avec le pot Épargner.
pub fn buy(conn: &mut Connection, seed: u64, origin: NaiveDate, today: NaiveDate, rocket: usize, amount: i64) -> Result<std::result::Result<(), TradeError>> {
    let tx = conn.transaction()?;
    if rocket >= ROCKETS.len() || amount <= 0 || amount > db::pot(&tx, Pot::Epargner)? {
        return Ok(Err(TradeError::NotEnough));
    }
    let p = price(seed, rocket, origin, today);
    tx.execute(
        "INSERT INTO moves (day, kind, amount, label, pot, rocket, units) VALUES (?1, 'investi', ?2, ?3, 'epargner', ?4, ?5)",
        params![today.to_string(), amount, format!("{} {}", ROCKETS[rocket].icon, ROCKETS[rocket].name), rocket as i64, amount as f64 / 100.0 / p],
    )?;
    tx.commit()?;
    Ok(Ok(()))
}

/// Revend pour `amount` centimes (ou tout si None) au prix du jour, vers le pot Épargner.
/// Renvoie le montant récupéré.
pub fn sell(conn: &mut Connection, seed: u64, origin: NaiveDate, today: NaiveDate, rocket: usize, amount: Option<i64>) -> Result<std::result::Result<i64, TradeError>> {
    let tx = conn.transaction()?;
    let Some(h) = holdings(&tx)?.get(rocket).copied() else { return Ok(Err(TradeError::NotEnough)) };
    let p = price(seed, rocket, origin, today);
    let worth = value(h.units, p);
    let (units, cents) = match amount {
        None => (h.units, worth),
        Some(a) if a <= 0 || a > worth => return Ok(Err(TradeError::NotEnough)),
        // Presque tout : on vend tout, pour ne pas laisser de miettes.
        Some(a) if worth - a < 1 => (h.units, worth),
        Some(a) => (a as f64 / 100.0 / p, a),
    };
    if h.units <= 0.0 || cents <= 0 {
        return Ok(Err(TradeError::NotEnough));
    }
    tx.execute(
        "INSERT INTO moves (day, kind, amount, label, pot, rocket, units) VALUES (?1, 'recupere', ?2, ?3, 'epargner', ?4, ?5)",
        params![today.to_string(), cents, format!("{} {}", ROCKETS[rocket].icon, ROCKETS[rocket].name), rocket as i64, units],
    )?;
    tx.commit()?;
    Ok(Ok(cents))
}

/// Ce qu'il faut pour afficher une fusée.
pub struct View {
    pub rocket: usize,
    pub last30: Vec<(NaiveDate, f64)>,
    pub price: f64,
    pub day_change: f64,
    pub month_change: f64,
    pub holding: Holding,
    pub worth: i64,
}

pub fn views(conn: &Connection, seed: u64, origin: NaiveDate, today: NaiveDate) -> Result<Vec<View>> {
    let held = holdings(conn)?;
    Ok((0..ROCKETS.len())
        .map(|k| {
            let all = prices(seed, k, origin, today);
            let n = all.len();
            let last30 = all[n.saturating_sub(31)..].to_vec();
            let price = all[n - 1].1;
            let yesterday = all[n.saturating_sub(2)].1;
            let month_ago = last30[0].1;
            View {
                rocket: k,
                price,
                day_change: price / yesterday - 1.0,
                month_change: price / month_ago - 1.0,
                last30,
                holding: held[k],
                worth: value(held[k].units, price),
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn prices_are_deterministic_and_behave_like_their_profile() {
        let o = d("2026-10-01");
        let end = o + Duration::days(3000);
        let a = prices(5, 2, o, end);
        assert_eq!(a, prices(5, 2, o, end));
        assert_eq!(a[0].1, START_PRICE);
        assert!(a.iter().all(|(_, p)| *p >= FLOOR));
        // Le prix d'un jour ne dépend pas de la date de fin.
        assert_eq!(price(5, 1, o, o + Duration::days(40)), prices(5, 1, o, end)[40].1);

        // Agitation quotidienne observée, proche de celle annoncée (hors sauts).
        for (k, r) in ROCKETS.iter().enumerate() {
            let rets: Vec<f64> = (1..3000).map(|i| daily_return(5, k, o + Duration::days(i))).filter(|x| x.abs() < 0.15).collect();
            let m = rets.iter().sum::<f64>() / rets.len() as f64;
            let sd = (rets.iter().map(|x| (x - m).powi(2)).sum::<f64>() / rets.len() as f64).sqrt();
            assert!((sd / r.vol - 1.0).abs() < 0.1, "{} : {sd}", r.name);
        }
        let jumps = (1..3000).filter(|i| daily_return(5, 2, o + Duration::days(*i)).abs() > 0.15).count();
        assert!((30..=95).contains(&jumps), "sauts de Supernova : {jumps}");
        assert_ne!(price(5, 0, o, end), price(6, 0, o, end));
    }

    #[test]
    fn buying_and_selling_rockets() {
        let mut c = db::open(":memory:").unwrap();
        let o = d("2026-10-01");
        let t1 = d("2027-01-04");
        db::add_move(&c, t1, "cadeau", 2000, "", None, "parent").unwrap();
        db::sort(&mut c, t1, [0, 2000, 0]).unwrap();
        assert_eq!(buy(&mut c, 3, o, t1, 1, 2500).unwrap(), Err(TradeError::NotEnough));
        assert_eq!(buy(&mut c, 3, o, t1, 1, 1500).unwrap(), Ok(()));
        assert_eq!(db::pot(&c, Pot::Epargner).unwrap(), 500);
        let h = holdings(&c).unwrap()[1];
        assert_eq!(h.basis, 1500);
        assert_eq!(value(h.units, price(3, 1, o, t1)), 1500);

        // Trente jours plus tard : on revend la moitié de ce que ça vaut.
        let t2 = t1 + Duration::days(30);
        let worth = value(h.units, price(3, 1, o, t2));
        assert_eq!(sell(&mut c, 3, o, t2, 1, Some(worth + 1)).unwrap(), Err(TradeError::NotEnough));
        assert_eq!(sell(&mut c, 3, o, t2, 1, Some(worth / 2)).unwrap(), Ok(worth / 2));
        let h2 = holdings(&c).unwrap()[1];
        assert!((h2.basis - 750).abs() <= 1, "la moitié de la mise reste : {}", h2.basis);
        // Puis tout.
        let back = sell(&mut c, 3, o, t2, 1, None).unwrap().unwrap();
        assert!((back - (worth - worth / 2)).abs() <= 1);
        assert_eq!(holdings(&c).unwrap()[1], Holding::default());
        assert_eq!(sell(&mut c, 3, o, t2, 1, None).unwrap(), Err(TradeError::NotEnough));
        assert_eq!(db::pot(&c, Pot::Epargner).unwrap(), 500 + worth / 2 + back);
        assert!(db::pots(&c).unwrap().iter().all(|v| *v >= 0));
    }
}
