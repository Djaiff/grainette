//! Investir, partie A : chaque lundi, quatre entreprises inventées présentent un projet
//! (une très prudente sans perte possible, une prudente, une équilibrée, une audacieuse).
//! Le parent peut rendre une mise obligatoire chaque semaine : sans mise le dimanche soir,
//! le minimum est placé sur le projet très prudent, qui ne peut pas faire perdre d'argent. L'enfant peut miser une fois par projet,
//! avec l'argent de sa tirelire ; l'argent est bloqué jusqu'au résultat (1, 2 ou 3 semaines).
//! Tout est calculé côté serveur, de façon déterministe (graine de l'installation, numéro de
//! semaine, emplacement) : impossible de rejouer un tirage. Argent fictif uniquement.

use chrono::{Duration, NaiveDate};
use rusqlite::{params, Connection, Result};

use crate::rng;

/// (nom, projet, histoire si réussi, histoire si raté)
pub const COMPANIES: &[(&str, &str, &str, &str)] = &[
    ("Les Glaces de la Plage", "ouvrir un kiosque à glaces au bord de la mer", "Un été très chaud : les files d'attente n'en finissaient pas !", "Un été pluvieux : presque personne n'a acheté de glaces."),
    ("Robo-Jardin", "fabriquer un petit robot qui arrose les plantes tout seul", "Les magasins de jardinage ont tout acheté en une semaine.", "Le robot arrosait aussi les salons… il a fallu tout rembourser."),
    ("Chaussettes Arc-en-ciel", "vendre des chaussettes dépareillées à la mode", "Les chaussettes sont devenues la folie de la récré.", "La mode est passée plus vite que prévu."),
    ("Le Bus à Livres", "transformer un vieux bus en bibliothèque qui roule", "Les villages ont adoré, les abonnements ont décollé.", "Le bus est tombé en panne et les réparations ont coûté cher."),
    ("Pixel Poney", "créer un jeu vidéo où l'on soigne des poneys", "Le jeu est arrivé en tête des téléchargements !", "Trop de bugs : les joueurs ont laissé de mauvaises notes."),
    ("Croc'Fruits", "préparer des goûters aux fruits secs pour l'école", "Les cantines ont passé de grosses commandes.", "Un concurrent a sorti la même chose, moins cher."),
    ("Trotti-Volt", "louer des trottinettes électriques en ville", "Les habitants les utilisent tous les jours.", "La ville a interdit les trottinettes sur les trottoirs."),
    ("La Tour à Salades", "faire pousser des salades dans une tour en ville", "Les restaurants du quartier sont devenus clients.", "Une panne d'éclairage a fait faner toute la récolte."),
    ("Cosmo-Slime", "vendre du slime qui brille dans le noir", "Une star d'internet en a parlé : rupture de stock !", "Le slime collait aux tapis… les parents n'ont pas aimé."),
    ("Soleil d'École", "installer des panneaux solaires sur les écoles", "Les écoles paient moins d'électricité et en redemandent.", "Les travaux ont pris beaucoup de retard."),
    ("Patins Express", "réparer les rollers et les patins en 1 heure", "Le bouche-à-oreille a fait venir plein de clients.", "Il y avait déjà trois ateliers dans la même rue."),
    ("Miaou Café", "ouvrir un salon de thé avec des chats", "Il faut réserver deux semaines à l'avance !", "Le loyer du local était bien trop cher."),
    ("Hop-Drone", "livrer des petits colis par drone", "Les livraisons rapides ont séduit les pharmacies.", "Le vent a fait tomber trop de colis."),
    ("Le Bocal Malin", "ouvrir une épicerie sans emballages", "Les clients viennent avec leurs bocaux, ça marche fort.", "Pas assez de clients dans ce quartier."),
    ("Kart'Éclair", "construire un circuit de karting électrique", "Les anniversaires au circuit ont fait le plein.", "Le chantier a coûté deux fois plus que prévu."),
    ("Les Crêpes de Lune", "lancer un camion de crêpes qui sort le soir", "Les festivals de l'été l'ont invité partout.", "Le camion n'a pas eu l'autorisation de s'installer."),
];

pub const ICONS: &[&str] = &["🍦", "🤖", "🧦", "🚌", "🐴", "🍎", "🛴", "🥬", "🫧", "☀️", "⛸️", "🐱", "🚁", "🫙", "🏎️", "🥞"];

/// Profil de risque : 0 très prudent (sans perte), 1 prudent, 2 équilibré, 3 audacieux.
pub struct Profile {
    pub risk: i64,
    pub label: &'static str,
    pub gain_min: i64,
    pub gain_max: i64,
    pub loss: i64,
    /// Chance de réussite moyenne, en millièmes (850 = 8,5 sur 10).
    pub chance: i64,
    pub weeks: i64,
    pub lesson_win: &'static str,
    pub lesson_loss: &'static str,
}

/// Rangés par emplacement : les trois premiers gardent leur place d'avant (projets déjà misés),
/// le très prudent occupe l'emplacement 3. L'affichage les trie par risque.
pub const PROFILES: [Profile; 4] = [
    Profile {
        risk: 1,
        label: "Prudent",
        gain_min: 5,
        gain_max: 9,
        loss: 10,
        chance: 850,
        weeks: 1,
        lesson_win: "Un petit gain, presque sans risque : la patience paie doucement.",
        lesson_loss: "Même un projet prudent peut rater. Heureusement, la perte reste petite : c'est l'intérêt d'être prudent.",
    },
    Profile {
        risk: 2,
        label: "Équilibré",
        gain_min: 18,
        gain_max: 28,
        loss: 30,
        chance: 650,
        weeks: 2,
        lesson_win: "Un bon résultat. Rappelle-toi qu'il y avait quand même des chances de perdre.",
        lesson_loss: "Ça arrive environ une fois sur trois. Si tu avais misé sur plusieurs projets, cette perte serait compensée par les autres.",
    },
    Profile {
        risk: 3,
        label: "Audacieux",
        gain_min: 90,
        gain_max: 150,
        loss: 70,
        chance: 420,
        weeks: 3,
        lesson_win: "Un pari audacieux qui a payé ! Mais il ratera souvent : ne mise jamais plus que ce que tu acceptes de perdre.",
        lesson_loss: "Les projets audacieux ratent plus souvent qu'ils ne réussissent. C'est le prix des gros gains possibles : ce n'est pas une raison pour miser plus gros la prochaine fois.",
    },
    Profile {
        risk: 0,
        label: "Très prudent",
        gain_min: 1,
        gain_max: 3,
        loss: 0,
        chance: 900,
        weeks: 1,
        lesson_win: "Un tout petit gain, sans aucun risque de perte. Moins de risque, c'est aussi moins de gain.",
        lesson_loss: "Le projet n'a rien rapporté, mais ta mise était protégée : tu récupères tout. Pas de gain, pas de perte.",
    },
];

/// Emplacement du projet très prudent (celui de la mise automatique).
pub const SAFE_SLOT: i64 = 3;

pub fn profile(risk: i64) -> &'static Profile {
    PROFILES.iter().find(|p| p.risk == risk).unwrap_or(&PROFILES[0])
}

/// Projet proposé une semaine donnée.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub week: i64,
    pub slot: i64,
    pub company: usize,
    pub risk: i64,
    /// Gain estimé en %, perte possible en % (au plus), chance en millièmes.
    pub gain: i64,
    pub loss: i64,
    pub chance: i64,
    pub opens: NaiveDate,
    pub matures: NaiveDate,
}

impl Offer {
    pub fn name(&self) -> &'static str {
        COMPANIES[self.company].0
    }
    pub fn pitch(&self) -> &'static str {
        COMPANIES[self.company].1
    }
    pub fn icon(&self) -> &'static str {
        ICONS[self.company]
    }
}

/// Un lundi de référence : les semaines se comptent à partir de lui.
fn epoch() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 1, 1).unwrap() // lundi
}

pub fn week_of(day: NaiveDate) -> i64 {
    (day - epoch()).num_days().div_euclid(7)
}

pub fn monday(week: i64) -> NaiveDate {
    epoch() + Duration::days(week * 7)
}

/// Les quatre projets d'une semaine, toujours les mêmes pour une graine et une semaine.
pub fn offers(seed: u64, week: i64) -> [Offer; 4] {
    let w = week as u64;
    // Quatre entreprises différentes.
    let mut picked: Vec<usize> = Vec::with_capacity(4);
    for slot in 0..4u64 {
        let mut i = (rng::hash(&[seed, 1, w, slot]) % COMPANIES.len() as u64) as usize;
        while picked.contains(&i) {
            i = (i + 1) % COMPANIES.len();
        }
        picked.push(i);
    }
    let opens = monday(week);
    std::array::from_fn(|slot| {
        let p = &PROFILES[slot];
        let s = slot as u64;
        let gain = p.gain_min + (rng::hash(&[seed, 2, w, s]) % (p.gain_max - p.gain_min + 1) as u64) as i64;
        // Chance ± 0,5 sur 10, par pas de 0,1.
        let chance = p.chance - 50 + (rng::hash(&[seed, 3, w, s]) % 11) as i64 * 10;
        Offer {
            week,
            slot: slot as i64,
            company: picked[slot],
            risk: p.risk,
            gain,
            loss: p.loss,
            chance,
            opens,
            matures: opens + Duration::days(7 * p.weeks),
        }
    })
}

/// Issue d'une mise, fixée par la graine et le projet : (réussi, montant rendu).
pub fn outcome(seed: u64, o: &Offer, stake: i64) -> (bool, i64) {
    let (w, s) = (o.week as u64, o.slot as u64);
    let success = rng::unit(&[seed, 4, w, s]) * 1000.0 < o.chance as f64;
    let f = rng::unit(&[seed, 5, w, s]);
    let back = if success {
        let factor = 0.7 + 0.6 * f;
        stake + (stake as f64 * o.gain as f64 / 100.0 * factor).round() as i64
    } else {
        let factor = 0.5 + 0.5 * f;
        stake - (stake as f64 * o.loss as f64 / 100.0 * factor).round() as i64
    };
    (success, back.max(0))
}

pub fn create_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS bets (
             id       INTEGER PRIMARY KEY,
             week     INTEGER NOT NULL,
             slot     INTEGER NOT NULL,
             company  INTEGER NOT NULL,
             risk     INTEGER NOT NULL,
             gain     INTEGER NOT NULL,
             loss     INTEGER NOT NULL,
             chance   INTEGER NOT NULL,
             day      TEXT    NOT NULL,
             matures  TEXT    NOT NULL,
             amount   INTEGER NOT NULL CHECK (amount > 0),
             success  INTEGER,
             payout   INTEGER,
             UNIQUE (week, slot)
         );",
    )
}

#[derive(Debug, Clone)]
pub struct Bet {
    pub id: i64,
    pub offer: Offer,
    pub day: String,
    pub amount: i64,
    pub success: Option<bool>,
    pub payout: Option<i64>,
}

fn row(r: &rusqlite::Row) -> Result<Bet> {
    let week: i64 = r.get(1)?;
    let matures: String = r.get(9)?;
    Ok(Bet {
        id: r.get(0)?,
        offer: Offer {
            week,
            slot: r.get(2)?,
            company: (r.get::<_, i64>(3)? as usize).min(COMPANIES.len() - 1),
            risk: r.get(4)?,
            gain: r.get(5)?,
            loss: r.get(6)?,
            chance: r.get(7)?,
            opens: monday(week),
            matures: NaiveDate::parse_from_str(&matures, "%Y-%m-%d").unwrap_or(monday(week)),
        },
        day: r.get(8)?,
        amount: r.get(10)?,
        success: r.get::<_, Option<i64>>(11)?.map(|v| v != 0),
        payout: r.get(12)?,
    })
}

const COLS: &str = "id, week, slot, company, risk, gain, loss, chance, day, matures, amount, success, payout";

pub fn bets_of_week(conn: &Connection, week: i64) -> Result<Vec<Bet>> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM bets WHERE week = ?1"))?;
    let rows = stmt.query_map([week], row)?;
    rows.collect()
}

pub fn running(conn: &Connection) -> Result<Vec<Bet>> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM bets WHERE payout IS NULL ORDER BY matures, id"))?;
    let rows = stmt.query_map([], row)?;
    rows.collect()
}

pub fn results(conn: &Connection, limit: i64) -> Result<Vec<Bet>> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM bets WHERE payout IS NOT NULL ORDER BY matures DESC, id DESC LIMIT ?1"))?;
    let rows = stmt.query_map([limit], row)?;
    rows.collect()
}

/// (mises en cours, misé au total sur les projets terminés, rendu au total)
pub fn totals(conn: &Connection) -> Result<(i64, i64, i64)> {
    conn.query_row(
        "SELECT COALESCE(SUM(CASE WHEN payout IS NULL THEN amount END), 0),
                COALESCE(SUM(CASE WHEN payout IS NOT NULL THEN amount END), 0),
                COALESCE(SUM(payout), 0)
         FROM bets",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
}

#[derive(Debug, PartialEq)]
pub enum BetError {
    Closed,
    AlreadyBet,
    NotEnough,
}

/// Mise sur un projet de la semaine en cours. L'argent sort de la tirelire.
pub fn place(conn: &mut Connection, seed: u64, today: NaiveDate, slot: i64, amount: i64) -> Result<std::result::Result<(), BetError>> {
    let week = week_of(today);
    let Some(o) = offers(seed, week).into_iter().find(|o| o.slot == slot) else { return Ok(Err(BetError::Closed)) };
    let tx = conn.transaction()?;
    let already: bool = tx.prepare("SELECT 1 FROM bets WHERE week = ?1 AND slot = ?2")?.exists(params![week, slot])?;
    if already {
        return Ok(Err(BetError::AlreadyBet));
    }
    if amount <= 0 || amount > crate::db::pot(&tx, crate::db::Pot::Epargner)? {
        return Ok(Err(BetError::NotEnough));
    }
    tx.execute(
        &format!("INSERT INTO bets ({COLS}) VALUES (NULL, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, NULL, NULL)"),
        params![week, slot, o.company as i64, o.risk, o.gain, o.loss, o.chance, today.to_string(), o.matures.to_string(), amount],
    )?;
    tx.execute(
        "INSERT INTO moves (day, kind, amount, label, by) VALUES (?1, 'mise', ?2, ?3, 'enfant')",
        params![today.to_string(), amount, format!("Mise sur {}", o.name())],
    )?;
    tx.commit()?;
    Ok(Ok(()))
}

/// Mise obligatoire : pour chaque semaine terminée depuis `from_week` sans aucune mise,
/// place `min` (ou ce qu'il reste dans Épargner, si c'est moins) sur le projet très prudent,
/// le dimanche de cette semaine. Renvoie le nombre de mises placées.
pub fn enforce(conn: &mut Connection, seed: u64, today: NaiveDate, from_week: i64, min: i64) -> Result<usize> {
    let current = week_of(today);
    let mut placed = 0;
    // Au plus 8 semaines en arrière, si l'app n'a pas été ouverte depuis longtemps.
    for week in from_week.max(current - 8)..current {
        let tx = conn.transaction()?;
        let any: bool = tx.prepare("SELECT 1 FROM bets WHERE week = ?1")?.exists([week])?;
        let amount = min.min(crate::db::pot(&tx, crate::db::Pot::Epargner)?);
        if !any && amount > 0 {
            let o = &offers(seed, week)[SAFE_SLOT as usize];
            let sunday = monday(week) + Duration::days(6);
            tx.execute(
                &format!("INSERT INTO bets ({COLS}) VALUES (NULL, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, NULL, NULL)"),
                params![week, o.slot, o.company as i64, o.risk, o.gain, o.loss, o.chance, sunday.to_string(), o.matures.to_string(), amount],
            )?;
            tx.execute(
                "INSERT INTO moves (day, kind, amount, label, by) VALUES (?1, 'mise', ?2, ?3, 'auto')",
                params![sunday.to_string(), amount, format!("Mise obligatoire sur {} (placée automatiquement)", o.name())],
            )?;
            placed += 1;
        }
        tx.commit()?;
    }
    Ok(placed)
}

/// Règle les mises arrivées à échéance (une seule fois chacune). Renvoie le nombre réglé.
pub fn settle(conn: &mut Connection, seed: u64, today: NaiveDate) -> Result<usize> {
    let tx = conn.transaction()?;
    let due: Vec<Bet> = {
        let mut stmt = tx.prepare(&format!("SELECT {COLS} FROM bets WHERE payout IS NULL AND matures <= ?1"))?;
        let rows = stmt.query_map([today.to_string()], row)?;
        rows.collect::<Result<_>>()?
    };
    for b in &due {
        let (success, back) = outcome(seed, &b.offer, b.amount);
        let n = tx.execute(
            "UPDATE bets SET success = ?2, payout = ?3 WHERE id = ?1 AND payout IS NULL",
            params![b.id, success as i64, back],
        )?;
        if n == 1 && back > 0 {
            tx.execute(
                "INSERT INTO moves (day, kind, amount, label, by) VALUES (?1, 'gain', ?2, ?3, 'auto')",
                params![
                    b.offer.matures.to_string(),
                    back,
                    format!("{} : projet {}", b.offer.name(), if success { "réussi" } else { "raté" })
                ],
            )?;
        }
    }
    tx.commit()?;
    Ok(due.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn weekly_offers_are_deterministic_and_follow_profiles() {
        for week in 0..200 {
            let a = offers(42, week);
            assert_eq!(a, offers(42, week));
            let mut companies: Vec<usize> = a.iter().map(|o| o.company).collect();
            companies.sort();
            companies.dedup();
            assert_eq!(companies.len(), 4, "quatre entreprises différentes");
            for (o, p) in a.iter().zip(PROFILES.iter()) {
                assert!((p.gain_min..=p.gain_max).contains(&o.gain));
                assert!((p.chance - 50..=p.chance + 50).contains(&o.chance));
                assert_eq!((o.matures - o.opens).num_days(), 7 * p.weeks);
            }
        }
        assert_ne!(offers(42, 10), offers(43, 10));
        assert_eq!(monday(week_of(d("2027-01-07"))), d("2027-01-04"));
        assert_eq!(monday(week_of(d("2027-01-04"))), d("2027-01-04"));
    }

    #[test]
    fn outcomes_match_the_announced_odds_and_bounds() {
        let mut wins = [0u32; 4];
        let n = 4000;
        for seed in 0..n {
            for o in offers(seed, 5) {
                let (ok, back) = outcome(seed, &o, 1000);
                if ok {
                    wins[o.slot as usize] += 1;
                    let gain = back - 1000;
                    assert!(gain as f64 >= 1000.0 * o.gain as f64 / 100.0 * 0.7 - 1.0);
                    assert!(gain as f64 <= 1000.0 * o.gain as f64 / 100.0 * 1.3 + 1.0);
                } else {
                    let loss = 1000 - back;
                    assert!(loss as f64 >= 1000.0 * o.loss as f64 / 100.0 * 0.5 - 1.0);
                    assert!(loss <= 1000 * o.loss / 100 + 1);
                }
            }
        }
        for (k, p) in PROFILES.iter().enumerate() {
            let rate = wins[k] as f64 / n as f64;
            assert!((rate - p.chance as f64 / 1000.0).abs() < 0.04, "{} : {rate}", p.label);
        }
    }

    #[test]
    fn the_safe_project_never_loses() {
        for seed in 0..2000 {
            let o = &offers(seed, 9)[SAFE_SLOT as usize];
            assert_eq!((o.risk, o.loss), (0, 0));
            let (_, back) = outcome(seed, o, 500);
            assert!(back >= 500, "jamais moins que la mise");
        }
    }

    #[test]
    fn a_missed_week_gets_the_minimum_on_the_safe_project() {
        let mut c = db::open(":memory:").unwrap();
        db::add_move(&c, d("2027-01-04"), "cadeau", 250, "", None, "parent").unwrap();
        db::sort(&mut c, d("2027-01-04"), [0, 250, 0]).unwrap();
        let w = week_of(d("2027-01-04"));
        // Semaine en cours : rien n'est forcé.
        assert_eq!(enforce(&mut c, 7, d("2027-01-08"), w, 100).unwrap(), 0);
        // Lundi suivant : la semaine passée sans mise reçoit 1 € sur le très prudent, datée du dimanche.
        assert_eq!(enforce(&mut c, 7, d("2027-01-11"), w, 100).unwrap(), 1);
        let b = &bets_of_week(&c, w).unwrap()[0];
        assert_eq!((b.offer.slot, b.offer.risk, b.amount, b.day.as_str()), (SAFE_SLOT, 0, 100, "2027-01-10"));
        assert_eq!(db::pot(&c, db::Pot::Epargner).unwrap(), 150);
        assert_eq!(enforce(&mut c, 7, d("2027-01-11"), w, 100).unwrap(), 0, "une seule fois");
        // Une semaine où elle a misé elle-même : rien de plus.
        assert_eq!(place(&mut c, 7, d("2027-01-12"), 2, 50).unwrap(), Ok(()));
        assert_eq!(enforce(&mut c, 7, d("2027-01-18"), w + 1, 100).unwrap(), 0);
        // Pas assez dans Épargner : on mise ce qu'il reste ; pot vide : rien.
        assert_eq!(enforce(&mut c, 7, d("2027-01-25"), w + 2, 500).unwrap(), 1);
        assert_eq!(bets_of_week(&c, w + 2).unwrap()[0].amount, 100);
        assert_eq!(enforce(&mut c, 7, d("2027-02-01"), w + 3, 100).unwrap(), 0);
        assert!(db::pot(&c, db::Pot::Epargner).unwrap() >= 0);
    }

    #[test]
    fn bets_are_paid_once_and_never_overdraw() {
        let mut c = db::open(":memory:").unwrap();
        db::add_move(&c, d("2027-01-04"), "cadeau", 1000, "", None, "parent").unwrap();
        assert_eq!(place(&mut c, 7, d("2027-01-04"), 0, 100).unwrap(), Err(BetError::NotEnough), "pas encore rangé");
        db::sort(&mut c, d("2027-01-04"), [0, 1000, 0]).unwrap();
        let today = d("2027-01-06");
        assert_eq!(place(&mut c, 7, today, 0, 1500).unwrap(), Err(BetError::NotEnough));
        assert_eq!(place(&mut c, 7, today, 0, 600).unwrap(), Ok(()));
        assert_eq!(place(&mut c, 7, today, 0, 100).unwrap(), Err(BetError::AlreadyBet));
        assert_eq!(place(&mut c, 7, today, 2, 500).unwrap(), Err(BetError::NotEnough));
        assert_eq!(place(&mut c, 7, today, 2, 400).unwrap(), Ok(()));
        assert_eq!(db::wallet(&c).unwrap(), 0);
        assert_eq!(running(&c).unwrap().len(), 2);

        // Une semaine plus tard : seul le projet prudent arrive à échéance.
        assert_eq!(settle(&mut c, 7, d("2027-01-11")).unwrap(), 1);
        assert_eq!(settle(&mut c, 7, d("2027-01-11")).unwrap(), 0, "pas de double règlement");
        let prudent = &results(&c, 6).unwrap()[0];
        let (ok, back) = outcome(7, &prudent.offer, 600);
        assert_eq!((prudent.success, prudent.payout), (Some(ok), Some(back)));
        assert_eq!(db::wallet(&c).unwrap(), back);

        assert_eq!(settle(&mut c, 7, d("2027-01-25")).unwrap(), 1);
        let (running_now, staked, returned) = totals(&c).unwrap();
        assert_eq!((running_now, staked), (0, 1000));
        assert_eq!(db::wallet(&c).unwrap(), returned);
        assert!(db::wallet(&c).unwrap() >= 0);
    }
}
