//! Base SQLite : réglages, objectifs, mouvements d'argent, leçons faites.
//! Les montants sont en centimes d'euro.

use chrono::{Datelike, Duration, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension, Result};

pub fn open(path: &str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;

         CREATE TABLE IF NOT EXISTS settings (
             key   TEXT PRIMARY KEY,
             value TEXT NOT NULL
         );

         CREATE TABLE IF NOT EXISTS goals (
             id         INTEGER PRIMARY KEY,
             name       TEXT    NOT NULL,
             icon       TEXT    NOT NULL,
             target     INTEGER NOT NULL CHECK (target > 0),
             created_at TEXT    NOT NULL DEFAULT (date('now', 'localtime')),
             done_at    TEXT
         );

         CREATE TABLE IF NOT EXISTS lessons_done (
             lesson  INTEGER PRIMARY KEY,
             done_at TEXT    NOT NULL DEFAULT (date('now', 'localtime')),
             correct INTEGER NOT NULL
         );

         -- Essais au quiz d'une leçon pas encore réussie, par jour (limite réglée par le parent).
         CREATE TABLE IF NOT EXISTS lesson_tries (
             lesson INTEGER NOT NULL,
             day    TEXT    NOT NULL,
             tries  INTEGER NOT NULL CHECK (tries >= 0),
             PRIMARY KEY (lesson, day)
         );

         -- Plans d'épargne : chaque semaine, le jour choisi, un montant passe
         -- de « à ranger » (puis du pot Dépenser) vers le pot Épargner ou un objectif.
         CREATE TABLE IF NOT EXISTS savings_plans (
             id         INTEGER PRIMARY KEY,
             amount     INTEGER NOT NULL CHECK (amount > 0),
             weekday    INTEGER NOT NULL CHECK (weekday BETWEEN 1 AND 7),
             goal_id    INTEGER REFERENCES goals (id),
             created_at TEXT    NOT NULL,
             paid_until TEXT    NOT NULL,
             done       INTEGER NOT NULL DEFAULT 0,
             missed     INTEGER NOT NULL DEFAULT 0,
             stopped_at TEXT
         );",
    )?;
    migrate_moves(&conn)?;
    crate::projects::create_tables(&conn)?;
    Ok(conn)
}

/// Table des mouvements, version actuelle.
/// kind : poche (argent de poche), cadeau, depense, epargne (pot Épargner -> objectif),
/// retrait (objectif -> pot), interets (vers un objectif, ou vers le pot Épargner sans objectif),
/// achat (objectif atteint, dépensé), ajustement (correction par le parent, signée),
/// tri (de « à ranger » vers un pot), mise / gain (projets d'entreprises),
/// investi / recupere (fusées : `rocket`, `units` = parts achetées ou vendues).
/// pot : où l'argent entre ou sort (a_ranger, depenser, epargner, partager).
/// tag : besoin ou envie, pour les dépenses.
const MOVES: &str = "CREATE TABLE moves (
    id      INTEGER PRIMARY KEY,
    day     TEXT    NOT NULL DEFAULT (date('now', 'localtime')),
    kind    TEXT    NOT NULL CHECK (kind IN ('poche', 'cadeau', 'depense', 'epargne', 'retrait', 'interets', 'achat',
                                             'ajustement', 'tri', 'mise', 'gain', 'investi', 'recupere')),
    amount  INTEGER NOT NULL,
    label   TEXT    NOT NULL DEFAULT '',
    goal_id INTEGER REFERENCES goals (id),
    by      TEXT    NOT NULL DEFAULT 'enfant',
    pot     TEXT    NOT NULL DEFAULT 'epargner' CHECK (pot IN ('a_ranger', 'depenser', 'epargner', 'partager')),
    tag     TEXT    CHECK (tag IN ('besoin', 'envie')),
    rocket  INTEGER,
    units   REAL
)";

/// Crée la table des mouvements, ou met à jour celle d'une version précédente
/// (sans les pots) : tout l'argent existant va dans le pot Épargner.
fn migrate_moves(conn: &Connection) -> Result<()> {
    let sql: Option<String> =
        conn.query_row("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'moves'", [], |r| r.get(0)).optional()?;
    match sql {
        None => conn.execute_batch(MOVES),
        Some(sql) if sql.contains("rocket") => Ok(()),
        Some(_) => conn.execute_batch(&format!(
            "PRAGMA foreign_keys = OFF;
             BEGIN;
             ALTER TABLE moves RENAME TO moves_old;
             {MOVES};
             INSERT INTO moves (id, day, kind, amount, label, goal_id, by, pot)
                 SELECT id, day, kind, amount, label, goal_id, by, 'epargner' FROM moves_old;
             DROP TABLE moves_old;
             COMMIT;
             PRAGMA foreign_keys = ON;"
        )),
    }
}

// ---------- Réglages ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub child_name: String,
    /// Argent de poche versé chaque semaine (0 : aucun versement automatique).
    pub allowance: i64,
    /// Jour du versement, 1 = lundi … 7 = dimanche.
    pub allowance_day: u32,
    /// Taux suivi : celui de la BCE diminué des impôts (par défaut), ou un taux fixé par le parent.
    pub rate_bce: bool,
    /// Taux de dépôt de la BCE connu, en points de base (275 = 2,75 % par an), et sa date.
    pub bce_bp: i64,
    pub bce_day: String,
    /// Impôts retirés du taux de la BCE, en points de base (3140 = 31,4 %, flat tax 2026).
    pub tax_bp: i64,
    /// Taux annuel net choisi par le parent, en points de base (200 = 2 % par an).
    pub fixed_bp: i64,
    /// Premier jour d'utilisation : point de départ des leçons hebdomadaires.
    pub start: NaiveDate,
    /// Dernier versement d'argent de poche fait (ou date de départ des versements).
    pub allowance_paid_until: NaiveDate,
    /// Dernier mois (AAAA-MM) pour lequel les intérêts ont été versés.
    pub interest_paid_month: String,
    /// Leçons débloquées en plus par le parent.
    pub extra_lessons: i64,
    /// Départ du parcours des leçons (date de départ de l'app, ou de la dernière remise à zéro).
    pub lessons_start: NaiveDate,
    /// Nouvelles leçons débloquées chaque jour (réglage parent, 1 à 15).
    pub lessons_per_day: i64,
    /// Essais par jour au quiz d'une leçon pas encore réussie (réglage parent, 1 à 10).
    pub tries_per_day: i64,
    /// Graine de l'installation : fixe les projets et les prix des fusées.
    pub seed: u64,
    /// Onglet Investir activé par le parent.
    pub invest_on: bool,
    /// Répartition conseillée de l'argent reçu, en % : Dépenser, Épargner, Partager.
    /// Pot Partager fermé : sa part est comptée dans Épargner et vaut 0.
    pub split: [i64; 3],
    /// Pot Partager ouvert (réglage parent, fermé par défaut).
    pub share_on: bool,
    /// Mise obligatoire chaque semaine sur un projet, en centimes (0 : pas obligatoire).
    pub bet_min: i64,
}

fn get(conn: &Connection, key: &str) -> Result<Option<String>> {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()
}

fn set(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

fn month(d: NaiveDate) -> String {
    format!("{:04}-{:02}", d.year(), d.month())
}

/// Lit les réglages ; les crée avec des valeurs par défaut au premier lancement.
pub fn settings(conn: &Connection, today: NaiveDate) -> Result<Settings> {
    let date = |k: &str| -> Result<Option<NaiveDate>> {
        Ok(get(conn, k)?.and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok()))
    };
    let num = |k: &str, default: i64| -> Result<i64> { Ok(get(conn, k)?.and_then(|v| v.parse().ok()).unwrap_or(default)) };
    let start = match date("start")? {
        Some(d) => d,
        None => {
            set(conn, "start", &today.to_string())?;
            today
        }
    };
    let s = Settings {
        child_name: get(conn, "child_name")?.unwrap_or_default(),
        allowance: num("allowance", 0)?,
        allowance_day: num("allowance_day", 6)?.clamp(1, 7) as u32,
        rate_bce: get(conn, "rate_mode")?.as_deref() != Some("fixe"),
        bce_bp: num("bce_bp", crate::ecb::DEFAULT_BP)?,
        bce_day: get(conn, "bce_day")?.unwrap_or_else(|| crate::ecb::DEFAULT_DAY.into()),
        tax_bp: num("tax_bp", 3140)?.clamp(0, 10_000),
        fixed_bp: num("fixed_bp", 200)?.clamp(0, 2_000),
        start,
        allowance_paid_until: date("allowance_paid_until")?.unwrap_or(today),
        interest_paid_month: get(conn, "interest_paid_month")?.unwrap_or_else(|| month(today)),
        extra_lessons: num("extra_lessons", 0)?,
        lessons_start: date("lessons_start")?.unwrap_or(start),
        lessons_per_day: num("lessons_per_day", 3)?.clamp(1, 15),
        tries_per_day: num("tries_per_day", 3)?.clamp(1, 10),
        seed: match get(conn, "seed")?.and_then(|v| v.parse().ok()) {
            Some(v) => v,
            None => {
                let v = crate::rng::new_seed();
                set(conn, "seed", &v.to_string())?;
                v
            }
        },
        invest_on: num("invest_on", 1)? != 0,
        split: [num("split_depenser", 50)?, num("split_epargner", 40)?, num("split_partager", 10)?],
        share_on: num("share_on", 0)? != 0,
        bet_min: num("bet_min", 100)?.clamp(0, 10_000),
    };
    let s = if s.share_on { s } else { Settings { split: [s.split[0], s.split[1] + s.split[2], 0], ..s } };
    if get(conn, "allowance_paid_until")?.is_none() {
        set(conn, "allowance_paid_until", &s.allowance_paid_until.to_string())?;
    }
    if get(conn, "interest_paid_month")?.is_none() {
        set(conn, "interest_paid_month", &s.interest_paid_month)?;
    }
    Ok(s)
}

impl Settings {
    /// Taux annuel net versé, en millionièmes (18 865 = 1,8865 % par an). Jamais négatif.
    pub fn net_ppm(&self) -> i64 {
        let ppm = if self.rate_bce { self.bce_bp * (10_000 - self.tax_bp) / 100 } else { self.fixed_bp * 100 };
        ppm.max(0)
    }
}

/// Intérêts d'un mois sur une somme, au taux annuel net (arrondis au centime le plus proche).
pub fn monthly_interest(cents: i64, net_ppm: i64) -> i64 {
    if cents <= 0 || net_ppm <= 0 {
        return 0;
    }
    (cents as i128 * net_ppm as i128 * 2 + 12_000_000) as i64 / 24_000_000
}

pub fn save_settings(conn: &Connection, name: &str, allowance: i64, day: u32) -> Result<()> {
    set(conn, "child_name", name)?;
    set(conn, "allowance", &allowance.to_string())?;
    set(conn, "allowance_day", &day.to_string())?;
    Ok(())
}

/// Réglage du taux : BCE moins les impôts, ou taux fixe annuel.
pub fn save_rate(conn: &Connection, bce: bool, tax_bp: i64, fixed_bp: i64) -> Result<()> {
    set(conn, "rate_mode", if bce { "bce" } else { "fixe" })?;
    set(conn, "tax_bp", &tax_bp.clamp(0, 10_000).to_string())?;
    set(conn, "fixed_bp", &fixed_bp.clamp(0, 2_000).to_string())
}

/// Dernier taux lu à la BCE ; `bce_checked` évite de la réinterroger le même jour.
pub fn save_bce(conn: &Connection, day: NaiveDate, bp: i64) -> Result<()> {
    set(conn, "bce_bp", &bp.to_string())?;
    set(conn, "bce_day", &day.to_string())
}

pub fn bce_checked(conn: &Connection) -> Result<Option<String>> {
    get(conn, "bce_checked")
}

pub fn set_bce_checked(conn: &Connection, today: NaiveDate) -> Result<()> {
    set(conn, "bce_checked", &today.to_string())
}

pub fn save_split(conn: &Connection, split: [i64; 3]) -> Result<()> {
    set(conn, "split_depenser", &split[0].to_string())?;
    set(conn, "split_epargner", &split[1].to_string())?;
    set(conn, "split_partager", &split[2].to_string())
}

pub fn save_share_on(conn: &Connection, on: bool) -> Result<()> {
    set(conn, "share_on", if on { "1" } else { "0" })
}

/// Pot Partager fermé : ce qu'il contient passe dans Épargner. Renvoie le montant déplacé.
pub fn empty_share_pot(conn: &mut Connection, today: NaiveDate) -> Result<i64> {
    let tx = conn.transaction()?;
    let left = pot(&tx, Pot::Partager)?;
    if left > 0 {
        let day = today.to_string();
        tx.execute(
            "INSERT INTO moves (day, kind, amount, label, pot) VALUES (?1, 'tri', ?2, 'Pot Partager fermé', 'partager')",
            params![day, -left],
        )?;
        tx.execute(
            "INSERT INTO moves (day, kind, amount, label, pot) VALUES (?1, 'tri', ?2, 'Venu du pot Partager', 'epargner')",
            params![day, left],
        )?;
    }
    tx.commit()?;
    Ok(left.max(0))
}

pub fn save_invest_on(conn: &Connection, on: bool) -> Result<()> {
    set(conn, "invest_on", if on { "1" } else { "0" })
}

pub fn save_bet_min(conn: &Connection, cents: i64) -> Result<()> {
    set(conn, "bet_min", &cents.clamp(0, 10_000).to_string())
}

/// Mise obligatoire : place les mises manquantes des semaines terminées (une seule fois par
/// semaine). La règle ne s'applique qu'à partir de la semaine où elle est vue pour la première fois.
pub fn enforce_weekly_bet(conn: &mut Connection, s: &Settings, today: NaiveDate) -> Result<()> {
    let current = crate::projects::week_of(today);
    let from = get(conn, "bet_rule_week")?.and_then(|v| v.parse::<i64>().ok()).unwrap_or(current);
    if s.invest_on && s.bet_min > 0 {
        crate::projects::enforce(conn, s.seed, today, from, s.bet_min)?;
    }
    set(conn, "bet_rule_week", &current.to_string())
}

pub fn save_lessons_per_day(conn: &Connection, n: i64) -> Result<()> {
    set(conn, "lessons_per_day", &n.clamp(1, 15).to_string())
}

pub fn save_tries_per_day(conn: &Connection, n: i64) -> Result<()> {
    set(conn, "tries_per_day", &n.clamp(1, 10).to_string())
}

pub fn unlock_next_lesson(conn: &Connection) -> Result<()> {
    let n: i64 = get(conn, "extra_lessons")?.and_then(|v| v.parse().ok()).unwrap_or(0);
    set(conn, "extra_lessons", &(n + 1).to_string())
}

// ---------- Versements automatiques ----------

/// Verse l'argent de poche des semaines écoulées et les intérêts des mois écoulés.
/// Idempotent : appelé au démarrage, à chaque page et toutes les heures.
/// Renvoie le nombre de versements faits.
pub fn catch_up(conn: &mut Connection, today: NaiveDate) -> Result<usize> {
    let s = settings(conn, today)?;
    let tx = conn.transaction()?;
    let mut n = 0;

    // Argent de poche : chaque jour J de la semaine, après la dernière date versée.
    let mut d = s.allowance_paid_until + Duration::days(1);
    while d <= today {
        if s.allowance > 0 && d.weekday().number_from_monday() == s.allowance_day {
            tx.execute(
                "INSERT INTO moves (day, kind, amount, label, by, pot) VALUES (?1, 'poche', ?2, 'Argent de poche', 'auto', 'a_ranger')",
                params![d.to_string(), s.allowance],
            )?;
            n += 1;
        }
        d += Duration::days(1);
    }
    set(&tx, "allowance_paid_until", &today.to_string())?;

    // Plans d'épargne, après l'argent de poche du même jour.
    n += run_plans(&tx, today)?;

    // Intérêts : le 1er de chaque mois, sur l'argent placé dans chaque objectif en cours.
    let mut m = NaiveDate::parse_from_str(&format!("{}-01", s.interest_paid_month), "%Y-%m-%d").unwrap_or(today);
    loop {
        let next = m.checked_add_months(chrono::Months::new(1)).unwrap_or(today);
        if next > today {
            break;
        }
        let ppm = s.net_ppm();
        if ppm > 0 {
            for g in goals_at(&tx, &(next - Duration::days(1)).to_string())? {
                if g.done_at.is_some() {
                    continue;
                }
                let gain = monthly_interest(g.saved, ppm);
                if gain > 0 {
                    tx.execute(
                        "INSERT INTO moves (day, kind, amount, label, goal_id, by) VALUES (?1, 'interets', ?2, ?3, ?4, 'auto')",
                        params![next.to_string(), gain, format!("Intérêts de {}", month_name(m)), g.id],
                    )?;
                    n += 1;
                }
            }
            let pot = pot_at(&tx, Pot::Epargner, &(next - Duration::days(1)).to_string())?;
            let gain = monthly_interest(pot, ppm);
            if gain > 0 {
                tx.execute(
                    "INSERT INTO moves (day, kind, amount, label, by, pot) VALUES (?1, 'interets', ?2, ?3, 'auto', 'epargner')",
                    params![next.to_string(), gain, format!("Intérêts de {} (pot Épargner)", month_name(m))],
                )?;
                n += 1;
            }
        }
        set(&tx, "interest_paid_month", &month(next))?;
        m = next;
    }
    tx.commit()?;
    Ok(n)
}

// ---------- Plans d'épargne ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub id: i64,
    pub amount: i64,
    /// 1 = lundi … 7 = dimanche.
    pub weekday: u32,
    /// Objectif visé ; sinon le pot Épargner.
    pub goal_id: Option<i64>,
    pub goal: Option<(String, String)>,
    /// Virements faits, et semaines manquées faute d'argent.
    pub done: i64,
    pub missed: i64,
}

/// Plans en cours.
pub fn plans(conn: &Connection) -> Result<Vec<Plan>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.amount, p.weekday, p.goal_id, g.icon, g.name, p.done, p.missed
         FROM savings_plans p LEFT JOIN goals g ON g.id = p.goal_id
         WHERE p.stopped_at IS NULL ORDER BY p.id",
    )?;
    let rows = stmt.query_map([], |r| {
        let icon: Option<String> = r.get(4)?;
        let name: Option<String> = r.get(5)?;
        Ok(Plan {
            id: r.get(0)?,
            amount: r.get(1)?,
            weekday: r.get::<_, i64>(2)? as u32,
            goal_id: r.get(3)?,
            goal: icon.zip(name),
            done: r.get(6)?,
            missed: r.get(7)?,
        })
    })?;
    rows.collect()
}

/// Nouveau plan ; le premier virement a lieu au prochain jour choisi (aujourd'hui compris).
/// Refusé (None) si l'objectif n'est pas en cours.
pub fn add_plan(conn: &Connection, today: NaiveDate, amount: i64, weekday: u32, goal_id: Option<i64>) -> Result<Option<i64>> {
    if amount <= 0 || !(1..=7).contains(&weekday) {
        return Ok(None);
    }
    if let Some(id) = goal_id {
        if goal(conn, id)?.is_none_or(|g| g.done_at.is_some()) {
            return Ok(None);
        }
    }
    conn.execute(
        "INSERT INTO savings_plans (amount, weekday, goal_id, created_at, paid_until) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![amount, weekday, goal_id, today.to_string(), (today - Duration::days(1)).to_string()],
    )?;
    Ok(Some(conn.last_insert_rowid()))
}

pub fn stop_plan(conn: &Connection, id: i64, today: NaiveDate) -> Result<()> {
    conn.execute("UPDATE savings_plans SET stopped_at = ?2 WHERE id = ?1 AND stopped_at IS NULL", params![id, today.to_string()])?;
    Ok(())
}

/// Fait les virements des plans jusqu'à aujourd'hui. L'argent vient d'abord de « à ranger »,
/// puis du pot Dépenser ; s'il n'y en a pas assez, la semaine est comptée comme manquée.
/// Un plan vers un objectif terminé ou abandonné s'arrête.
fn run_plans(tx: &Connection, today: NaiveDate) -> Result<usize> {
    let rows: Vec<(i64, i64, u32, Option<i64>, String)> = {
        let mut stmt = tx.prepare("SELECT id, amount, weekday, goal_id, paid_until FROM savings_plans WHERE stopped_at IS NULL ORDER BY id")?;
        let r = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as u32, r.get(3)?, r.get(4)?)))?;
        r.collect::<Result<_>>()?
    };
    let mut n = 0;
    for (id, amount, weekday, goal_id, paid_until) in rows {
        let Ok(mut d) = NaiveDate::parse_from_str(&paid_until, "%Y-%m-%d") else { continue };
        let target = match goal_id {
            Some(g) => match goal(tx, g)? {
                Some(goal) if goal.done_at.is_none() => Some(goal),
                _ => {
                    stop_plan(tx, id, today)?;
                    continue;
                }
            },
            None => None,
        };
        d += Duration::days(1);
        while d <= today {
            if d.weekday().number_from_monday() == weekday {
                let day = d.to_string();
                // Disponible ce jour-là et aujourd'hui (des dépenses ont pu suivre).
                let from_sort = pot_at(tx, Pot::ARanger, &day)?.min(pot(tx, Pot::ARanger)?).max(0).min(amount);
                let from_spend = pot_at(tx, Pot::Depenser, &day)?.min(pot(tx, Pot::Depenser)?).max(0).min(amount - from_sort);
                if from_sort + from_spend < amount {
                    tx.execute("UPDATE savings_plans SET missed = missed + 1 WHERE id = ?1", [id])?;
                } else {
                    for (p, a) in [(Pot::ARanger, from_sort), (Pot::Depenser, from_spend)] {
                        if a > 0 {
                            tx.execute(
                                "INSERT INTO moves (day, kind, amount, label, by, pot) VALUES (?1, 'tri', ?2, 'Plan d''épargne', 'auto', ?3)",
                                params![day, -a, p.key()],
                            )?;
                        }
                    }
                    tx.execute(
                        "INSERT INTO moves (day, kind, amount, label, by, pot) VALUES (?1, 'tri', ?2, 'Plan d''épargne', 'auto', 'epargner')",
                        params![day, amount],
                    )?;
                    if let Some(g) = &target {
                        tx.execute(
                            "INSERT INTO moves (day, kind, amount, label, goal_id, by, pot) VALUES (?1, 'epargne', ?2, ?3, ?4, 'auto', 'epargner')",
                            params![day, amount, format!("Plan d'épargne : {} {}", g.icon, g.name), g.id],
                        )?;
                    }
                    tx.execute("UPDATE savings_plans SET done = done + 1 WHERE id = ?1", [id])?;
                    n += 1;
                }
            }
            d += Duration::days(1);
        }
        tx.execute("UPDATE savings_plans SET paid_until = ?2 WHERE id = ?1", params![id, today.to_string()])?;
    }
    Ok(n)
}

/// Total mis de côté chaque semaine par les plans en cours (vers un objectif donné, ou tous).
pub fn weekly_plans(plans: &[Plan], goal_id: Option<i64>) -> i64 {
    plans.iter().filter(|p| goal_id.is_none() || p.goal_id == goal_id).map(|p| p.amount).sum()
}

pub fn month_name(d: NaiveDate) -> &'static str {
    [
        "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre",
        "novembre", "décembre",
    ][d.month0() as usize]
}

// ---------- Argent ----------

/// Les pots de la tirelire. L'argent reçu arrive dans « à ranger » ; l'enfant le répartit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pot {
    ARanger,
    Depenser,
    Epargner,
    Partager,
}

impl Pot {
    pub const ALL: [Pot; 4] = [Pot::ARanger, Pot::Depenser, Pot::Epargner, Pot::Partager];
    /// Les trois pots où l'on range.
    pub const SORTED: [Pot; 3] = [Pot::Depenser, Pot::Epargner, Pot::Partager];

    pub fn key(self) -> &'static str {
        match self {
            Pot::ARanger => "a_ranger",
            Pot::Depenser => "depenser",
            Pot::Epargner => "epargner",
            Pot::Partager => "partager",
        }
    }
    pub fn parse(s: &str) -> Option<Pot> {
        Pot::ALL.into_iter().find(|p| p.key() == s)
    }
    pub fn label(self) -> &'static str {
        match self {
            Pot::ARanger => "À ranger",
            Pot::Depenser => "Dépenser",
            Pot::Epargner => "Épargner",
            Pot::Partager => "Partager",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Pot::ARanger => "📥",
            Pot::Depenser => "🛍️",
            Pot::Epargner => "🐷",
            Pot::Partager => "💝",
        }
    }
}

/// Effet d'un mouvement sur son pot. Un rangement (tri) est une paire de mouvements signés
/// (sortie de « à ranger », entrée dans un pot) ; les intérêts sans objectif vont au pot Épargner.
const WALLET: &str = "CASE kind WHEN 'poche' THEN amount WHEN 'cadeau' THEN amount WHEN 'ajustement' THEN amount
                      WHEN 'tri' THEN amount WHEN 'interets' THEN (CASE WHEN goal_id IS NULL THEN amount ELSE 0 END)
                      WHEN 'mise' THEN -amount WHEN 'gain' THEN amount
                      WHEN 'investi' THEN -amount WHEN 'recupere' THEN amount
                      WHEN 'depense' THEN -amount WHEN 'epargne' THEN -amount WHEN 'retrait' THEN amount
                      ELSE 0 END";

fn pot_at(conn: &Connection, pot: Pot, until_day: &str) -> Result<i64> {
    conn.query_row(
        &format!("SELECT COALESCE(SUM({WALLET}), 0) FROM moves WHERE pot = ?1 AND day <= ?2"),
        params![pot.key(), until_day],
        |r| r.get(0),
    )
}

pub fn pot(conn: &Connection, pot: Pot) -> Result<i64> {
    pot_at(conn, pot, "9999-12-31")
}

/// Soldes des quatre pots, dans l'ordre de Pot::ALL.
pub fn pots(conn: &Connection) -> Result<[i64; 4]> {
    let mut out = [0; 4];
    for (i, p) in Pot::ALL.into_iter().enumerate() {
        out[i] = pot(conn, p)?;
    }
    Ok(out)
}

/// Range l'argent de « à ranger » dans les trois pots (montants en centimes, dans l'ordre de Pot::SORTED).
/// Refuse (false) si c'est plus que ce qu'il y a à ranger.
pub fn sort(conn: &mut Connection, today: NaiveDate, amounts: [i64; 3]) -> Result<bool> {
    let total: i64 = amounts.iter().sum();
    let tx = conn.transaction()?;
    if amounts.iter().any(|a| *a < 0) || total <= 0 || total > pot(&tx, Pot::ARanger)? {
        return Ok(false);
    }
    let day = today.to_string();
    tx.execute(
        "INSERT INTO moves (day, kind, amount, label, pot) VALUES (?1, 'tri', ?2, 'Rangé dans les pots', 'a_ranger')",
        params![day, -total],
    )?;
    for (p, a) in Pot::SORTED.into_iter().zip(amounts) {
        if a > 0 {
            tx.execute(
                "INSERT INTO moves (day, kind, amount, label, pot) VALUES (?1, 'tri', ?2, ?3, ?4)",
                params![day, a, format!("Rangé dans {}", p.label()), p.key()],
            )?;
        }
    }
    tx.commit()?;
    Ok(true)
}
/// Effet d'un mouvement sur l'objectif lié.
const GOAL: &str = "CASE kind WHEN 'epargne' THEN amount WHEN 'interets' THEN amount
                    WHEN 'retrait' THEN -amount WHEN 'achat' THEN -amount ELSE 0 END";

/// Total des pots (sans les objectifs ni les placements). Sert aux tests.
#[cfg(test)]
pub fn wallet(conn: &Connection) -> Result<i64> {
    conn.query_row(&format!("SELECT COALESCE(SUM({WALLET}), 0) FROM moves"), [], |r| r.get(0))
}

#[derive(Debug, Clone)]
pub struct Goal {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub target: i64,
    pub saved: i64,
    pub interest: i64,
    pub done_at: Option<String>,
}

fn goals_at(conn: &Connection, until_day: &str) -> Result<Vec<Goal>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT g.id, g.name, g.icon, g.target,
                COALESCE((SELECT SUM({GOAL}) FROM moves m WHERE m.goal_id = g.id AND m.day <= ?1), 0),
                COALESCE((SELECT SUM(amount) FROM moves m WHERE m.goal_id = g.id AND kind = 'interets' AND m.day <= ?1), 0),
                g.done_at
         FROM goals g ORDER BY g.done_at IS NOT NULL, g.id"
    ))?;
    let rows = stmt.query_map([until_day], |r| {
        Ok(Goal {
            id: r.get(0)?,
            name: r.get(1)?,
            icon: r.get(2)?,
            target: r.get(3)?,
            saved: r.get(4)?,
            interest: r.get(5)?,
            done_at: r.get(6)?,
        })
    })?;
    rows.collect()
}

pub fn goals(conn: &Connection) -> Result<Vec<Goal>> {
    goals_at(conn, "9999-12-31")
}

pub fn goal(conn: &Connection, id: i64) -> Result<Option<Goal>> {
    Ok(goals(conn)?.into_iter().find(|g| g.id == id))
}

pub fn add_goal(conn: &Connection, name: &str, icon: &str, target: i64) -> Result<i64> {
    conn.execute("INSERT INTO goals (name, icon, target) VALUES (?1, ?2, ?3)", params![name, icon, target])?;
    Ok(conn.last_insert_rowid())
}

/// Change le nom, l'image ou le prix d'un objectif en cours (l'argent déjà mis reste).
pub fn update_goal(conn: &Connection, id: i64, name: &str, icon: &str, target: i64) -> Result<bool> {
    let n = conn.execute(
        "UPDATE goals SET name = ?2, icon = ?3, target = ?4 WHERE id = ?1 AND done_at IS NULL AND ?4 > 0",
        params![id, name, icon, target],
    )?;
    Ok(n == 1)
}

/// Objectif atteint et acheté : l'argent épargné sort de l'objectif.
pub fn complete_goal(conn: &Connection, id: i64, today: NaiveDate) -> Result<()> {
    if let Some(g) = goal(conn, id)? {
        // Seul le prix est dépensé ; ce qui dépasse (intérêts, prix baissé) revient dans le pot Épargner.
        let spent = g.saved.min(g.target);
        if g.saved > spent {
            add_move(conn, today, "retrait", g.saved - spent, &format!("Reste de {} {}", g.icon, g.name), Some(id), "enfant")?;
        }
        if spent > 0 {
            conn.execute(
                "INSERT INTO moves (day, kind, amount, label, goal_id) VALUES (?1, 'achat', ?2, ?3, ?4)",
                params![today.to_string(), spent, format!("{} {}", g.icon, g.name), id],
            )?;
        }
        conn.execute("UPDATE goals SET done_at = ?2 WHERE id = ?1", params![id, today.to_string()])?;
    }
    Ok(())
}

/// Abandon d'un objectif : l'argent revient dans la tirelire.
pub fn drop_goal(conn: &Connection, id: i64, today: NaiveDate) -> Result<()> {
    if let Some(g) = goal(conn, id)? {
        if g.saved > 0 {
            add_move(conn, today, "retrait", g.saved, &format!("{} {} abandonné", g.icon, g.name), Some(id), "enfant")?;
        }
        conn.execute("UPDATE goals SET done_at = 'abandonne' WHERE id = ?1", [id])?;
    }
    Ok(())
}

pub fn add_move(
    conn: &Connection,
    today: NaiveDate,
    kind: &str,
    amount: i64,
    label: &str,
    goal_id: Option<i64>,
    by: &str,
) -> Result<i64> {
    let pot = match kind {
        "poche" | "cadeau" => Pot::ARanger,
        "depense" => Pot::Depenser,
        _ => Pot::Epargner,
    };
    add_move_in(conn, today, kind, amount, label, goal_id, by, pot, None)
}

/// Mouvement dans un pot précis, avec l'étiquette besoin / envie pour une dépense.
#[allow(clippy::too_many_arguments)]
pub fn add_move_in(
    conn: &Connection,
    today: NaiveDate,
    kind: &str,
    amount: i64,
    label: &str,
    goal_id: Option<i64>,
    by: &str,
    pot: Pot,
    tag: Option<&str>,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO moves (day, kind, amount, label, goal_id, by, pot, tag) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![today.to_string(), kind, amount, label, goal_id, by, pot.key(), tag],
    )?;
    Ok(conn.last_insert_rowid())
}

#[derive(Debug, Clone)]
pub struct Move {
    pub id: i64,
    pub day: String,
    pub kind: String,
    pub amount: i64,
    pub label: String,
    pub goal: Option<String>,
    pub pot: String,
    pub tag: Option<String>,
}

pub fn moves(conn: &Connection, limit: i64) -> Result<Vec<Move>> {
    let mut stmt = conn.prepare(
        "SELECT m.id, m.day, m.kind, m.amount, m.label, g.icon || ' ' || g.name, m.pot, m.tag
         FROM moves m LEFT JOIN goals g ON g.id = m.goal_id
         WHERE NOT (m.kind = 'tri' AND m.amount < 0)
         ORDER BY m.day DESC, m.id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |r| {
        Ok(Move {
            id: r.get(0)?,
            day: r.get(1)?,
            kind: r.get(2)?,
            amount: r.get(3)?,
            label: r.get(4)?,
            goal: r.get(5)?,
            pot: r.get(6)?,
            tag: r.get(7)?,
        })
    })?;
    rows.collect()
}

/// Le parent annule un mouvement saisi par erreur. Pas les achats d'objectifs, les rangements,
/// les mises ni les placements (ils vont par paires), et jamais si un pot ou un objectif
/// passait sous zéro.
pub fn delete_move(conn: &mut Connection, id: i64) -> Result<bool> {
    let tx = conn.transaction()?;
    let n = tx.execute(
        "DELETE FROM moves WHERE id = ?1 AND kind IN ('poche', 'cadeau', 'depense', 'epargne', 'retrait', 'interets', 'ajustement')",
        [id],
    )?;
    let negative = pots(&tx)?.iter().any(|v| *v < 0) || goals(&tx)?.iter().any(|g| g.saved < 0);
    if n != 1 || negative {
        return Ok(false); // annulé : la transaction n'est pas validée
    }
    tx.commit()?;
    Ok(true)
}

/// Total dépensé et reçu ce mois-ci.
pub fn month_summary(conn: &Connection, today: NaiveDate) -> Result<(i64, i64, i64)> {
    conn.query_row(
        "SELECT COALESCE(SUM(CASE WHEN kind IN ('poche', 'cadeau') THEN amount END), 0),
                COALESCE(SUM(CASE WHEN kind = 'depense' THEN amount END), 0),
                COALESCE(SUM(CASE WHEN kind = 'interets' THEN amount END), 0)
         FROM moves WHERE substr(day, 1, 7) = ?1",
        [month(today)],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
}

// ---------- Leçons ----------

pub fn lessons_done(conn: &Connection) -> Result<Vec<(i64, bool)>> {
    let mut stmt = conn.prepare("SELECT lesson, correct FROM lessons_done ORDER BY lesson")?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? != 0)))?;
    rows.collect()
}

pub fn mark_lesson(conn: &Connection, lesson: i64, correct: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO lessons_done (lesson, correct) VALUES (?1, ?2)
         ON CONFLICT (lesson) DO UPDATE SET correct = MAX(correct, excluded.correct)",
        params![lesson, correct as i64],
    )?;
    Ok(())
}

/// Remet le parcours des leçons à zéro : leçons réussies, essais du jour, leçons débloquées
/// en plus, et le parcours repart d'aujourd'hui. L'argent, les objectifs et les plans ne bougent pas.
pub fn reset_lessons(conn: &mut Connection, today: NaiveDate) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM lessons_done", [])?;
    tx.execute("DELETE FROM lesson_tries", [])?;
    set(&tx, "extra_lessons", "0")?;
    set(&tx, "lessons_start", &today.to_string())?;
    tx.commit()
}

/// Leçon déjà réussie au moins une fois ?
pub fn lesson_passed(conn: &Connection, lesson: i64) -> Result<bool> {
    Ok(conn
        .query_row("SELECT correct FROM lessons_done WHERE lesson = ?1", [lesson], |r| r.get::<_, i64>(0))
        .optional()?
        .is_some_and(|c| c != 0))
}

/// Essais déjà utilisés aujourd'hui pour cette leçon.
pub fn lesson_tries(conn: &Connection, lesson: i64, day: NaiveDate) -> Result<i64> {
    Ok(conn
        .query_row("SELECT tries FROM lesson_tries WHERE lesson = ?1 AND day = ?2", params![lesson, day.to_string()], |r| r.get(0))
        .optional()?
        .unwrap_or(0))
}

/// Compte un essai pour aujourd'hui.
pub fn add_lesson_try(conn: &Connection, lesson: i64, day: NaiveDate) -> Result<()> {
    conn.execute(
        "INSERT INTO lesson_tries (lesson, day, tries) VALUES (?1, ?2, 1)
         ON CONFLICT (lesson, day) DO UPDATE SET tries = tries + 1",
        params![lesson, day.to_string()],
    )?;
    Ok(())
}

/// Leçons débloquées : `lessons_per_day` dès le premier jour, autant chaque jour suivant
/// (celles qu'elle n'a pas faites s'accumulent), plus celles débloquées par le parent.
pub fn lessons_unlocked(s: &Settings, today: NaiveDate) -> i64 {
    ((today - s.lessons_start).num_days().max(0) + 1) * s.lessons_per_day + s.extra_lessons
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn savings_plans_move_money_every_week() {
        let mut c = open(":memory:").unwrap();
        settings(&c, d("2027-01-04")).unwrap();
        save_rate(&c, false, 0, 0).unwrap(); // sans intérêts, pour des comptes ronds
        save_settings(&c, "Léa", 500, 6).unwrap(); // 5 € le samedi
        let velo = add_goal(&c, "Vélo", "🚲", 10_000).unwrap();
        // Lundi 4 : 2 € le samedi vers le vélo, 1 € le dimanche vers le pot Épargner.
        add_plan(&c, d("2027-01-04"), 200, 6, Some(velo)).unwrap().unwrap();
        let pot_plan = add_plan(&c, d("2027-01-04"), 100, 7, None).unwrap().unwrap();
        assert!(add_plan(&c, d("2027-01-04"), 100, 8, None).unwrap().is_none());
        assert!(add_plan(&c, d("2027-01-04"), 100, 6, Some(999)).unwrap().is_none());

        // Samedi 9 : 5 € arrivent, 2 € partent vers le vélo ; dimanche 10 : 1 € vers Épargner.
        catch_up(&mut c, d("2027-01-10")).unwrap();
        assert_eq!(pots(&c).unwrap(), [200, 0, 100, 0]);
        assert_eq!(goal(&c, velo).unwrap().unwrap().saved, 200);
        catch_up(&mut c, d("2027-01-10")).unwrap();
        assert_eq!(goal(&c, velo).unwrap().unwrap().saved, 200, "une seule fois par semaine");

        // Elle range ses 2 € dans Dépenser et les dépense : la semaine suivante,
        // c'est le nouvel argent de poche qui paie les deux plans.
        sort(&mut c, d("2027-01-11"), [200, 0, 0]).unwrap();
        add_move(&c, d("2027-01-12"), "depense", 200, "Livre", None, "enfant").unwrap();
        catch_up(&mut c, d("2027-01-17")).unwrap();
        assert_eq!(goal(&c, velo).unwrap().unwrap().saved, 400);
        assert_eq!(pots(&c).unwrap(), [200, 0, 200, 0], "samedi 16 : 5 − 2 = 3 € ; dimanche : 1 € de plus");
        let p = plans(&c).unwrap();
        assert_eq!((p[0].done, p[1].done, p[1].missed), (2, 2, 0));

        // Plus rien nulle part : semaine manquée.
        sort(&mut c, d("2027-01-18"), [200, 0, 0]).unwrap();
        add_move(&c, d("2027-01-18"), "depense", 200, "Jeu", None, "enfant").unwrap();
        save_settings(&c, "Léa", 0, 6).unwrap();
        catch_up(&mut c, d("2027-01-24")).unwrap();
        let p = plans(&c).unwrap();
        assert_eq!((p[0].missed, p[1].missed), (1, 1));

        // Objectif abandonné : son plan s'arrête ; un plan arrêté ne verse plus rien.
        drop_goal(&c, velo, d("2027-01-25")).unwrap();
        stop_plan(&c, pot_plan, d("2027-01-25")).unwrap();
        catch_up(&mut c, d("2027-02-07")).unwrap();
        assert!(plans(&c).unwrap().is_empty());
        assert_eq!(weekly_plans(&[], None), 0);
    }

    #[test]
    fn rate_follows_the_ecb_net_of_tax_by_default() {
        let c = open(":memory:").unwrap();
        let s = settings(&c, d("2027-01-04")).unwrap();
        assert!(s.rate_bce);
        assert_eq!((s.bce_bp, s.tax_bp), (275, 3140));
        // 2,75 % × (1 − 31,4 %) = 1,8865 % par an.
        assert_eq!(s.net_ppm(), 18_865);
        // 30 € pendant un mois : 30 × 1,8865 % / 12 = 4,7 centimes -> 5.
        assert_eq!(monthly_interest(3_000, s.net_ppm()), 5);
        assert_eq!(monthly_interest(100, s.net_ppm()), 0);
        save_bce(&c, d("2027-03-01"), 200).unwrap();
        save_rate(&c, true, 0, 0).unwrap();
        assert_eq!(settings(&c, d("2027-03-01")).unwrap().net_ppm(), 20_000, "sans impôts : le taux brut");
        save_bce(&c, d("2027-03-01"), -50).unwrap();
        assert_eq!(settings(&c, d("2027-03-01")).unwrap().net_ppm(), 0, "jamais d'intérêts négatifs");
        save_rate(&c, false, 3140, 150).unwrap();
        assert_eq!(settings(&c, d("2027-03-01")).unwrap().net_ppm(), 15_000);
    }

    #[test]
    fn allowance_and_interest_catch_up_once() {
        let mut c = open(":memory:").unwrap();
        // Départ un lundi 2027-01-04 ; argent de poche 5 € le samedi ; taux fixe 12 % par an (1 % par mois).
        settings(&c, d("2027-01-04")).unwrap();
        save_settings(&c, "Léa", 500, 6).unwrap();
        save_rate(&c, false, 3140, 1200).unwrap();
        assert_eq!(catch_up(&mut c, d("2027-01-04")).unwrap(), 0);
        assert_eq!(catch_up(&mut c, d("2027-01-16")).unwrap(), 2); // samedis 9 et 16
        assert_eq!(catch_up(&mut c, d("2027-01-16")).unwrap(), 0);
        assert_eq!(wallet(&c).unwrap(), 1000);

        let g = add_goal(&c, "Vélo", "🚲", 10_000).unwrap();
        add_move(&c, d("2027-01-20"), "epargne", 800, "", Some(g), "enfant").unwrap();
        add_move(&c, d("2027-01-21"), "depense", 150, "Bonbons", None, "enfant").unwrap();
        assert_eq!(wallet(&c).unwrap(), 50);

        // 1er février : 1 % de 8 € = 8 centimes ; plus les samedis 23 et 30 janvier.
        assert_eq!(catch_up(&mut c, d("2027-02-01")).unwrap(), 3);
        let g1 = goal(&c, g).unwrap().unwrap();
        assert_eq!((g1.saved, g1.interest), (808, 8));
        assert_eq!(wallet(&c).unwrap(), 1050);

        // Deux mois d'absence : les deux mois d'intérêts sont versés, composés.
        catch_up(&mut c, d("2027-04-01")).unwrap();
        let g2 = goal(&c, g).unwrap().unwrap();
        assert_eq!(g2.saved, 808 + 8 + 8);

        complete_goal(&c, g, d("2027-04-02")).unwrap();
        let g3 = goal(&c, g).unwrap().unwrap();
        assert_eq!(g3.saved, 0);
        assert!(g3.done_at.is_some());
        let (_, spent, _) = month_summary(&c, d("2027-01-31")).unwrap();
        assert_eq!(spent, 150);
    }

    #[test]
    fn dropping_a_goal_gives_the_money_back() {
        let c = open(":memory:").unwrap();
        settings(&c, d("2027-01-04")).unwrap();
        add_move(&c, d("2027-01-04"), "cadeau", 2000, "Mamie", None, "parent").unwrap();
        let g = add_goal(&c, "Livre", "📚", 1500).unwrap();
        add_move(&c, d("2027-01-05"), "epargne", 1200, "", Some(g), "enfant").unwrap();
        assert_eq!(wallet(&c).unwrap(), 800);
        drop_goal(&c, g, d("2027-01-06")).unwrap();
        assert_eq!(wallet(&c).unwrap(), 2000);
    }

    #[test]
    fn pots_sort_spend_and_never_go_negative() {
        let mut c = open(":memory:").unwrap();
        let s = settings(&c, d("2027-01-04")).unwrap();
        assert!(!s.share_on, "pot Partager fermé par défaut");
        assert_eq!(s.split, [50, 50, 0], "sa part va dans Épargner");
        save_share_on(&c, true).unwrap();
        assert_eq!(settings(&c, d("2027-01-04")).unwrap().split, [50, 40, 10]);
        add_move(&c, d("2027-01-04"), "cadeau", 1000, "Mamie", None, "parent").unwrap();
        assert_eq!(pots(&c).unwrap(), [1000, 0, 0, 0]);
        assert!(!sort(&mut c, d("2027-01-04"), [600, 400, 100]).unwrap(), "plus que ce qu'il y a");
        assert!(!sort(&mut c, d("2027-01-04"), [-100, 200, 0]).unwrap());
        assert!(sort(&mut c, d("2027-01-04"), [500, 400, 0]).unwrap());
        assert_eq!(pots(&c).unwrap(), [100, 500, 400, 0]);
        assert_eq!(wallet(&c).unwrap(), 1000, "ranger ne change pas le total");
        add_move_in(&c, d("2027-01-05"), "depense", 300, "Livre", None, "enfant", Pot::Depenser, Some("envie")).unwrap();
        assert_eq!(pot(&c, Pot::Depenser).unwrap(), 200);
        let m = &moves(&c, 10).unwrap()[0];
        assert_eq!((m.pot.as_str(), m.tag.as_deref()), ("depenser", Some("envie")));
        assert!(moves(&c, 10).unwrap().iter().all(|m| !(m.kind == "tri" && m.amount < 0)));

        // Annuler le cadeau rendrait des pots négatifs : refusé.
        let gift = moves(&c, 10).unwrap().into_iter().find(|m| m.kind == "cadeau").unwrap();
        assert!(!delete_move(&mut c, gift.id).unwrap());
        assert_eq!(wallet(&c).unwrap(), 700);
    }

    #[test]
    fn savings_pot_earns_monthly_interest() {
        let mut c = open(":memory:").unwrap();
        settings(&c, d("2027-01-04")).unwrap();
        add_move(&c, d("2027-01-04"), "cadeau", 1000, "", None, "parent").unwrap();
        sort(&mut c, d("2027-01-04"), [0, 1000, 0]).unwrap();
        catch_up(&mut c, d("2027-02-01")).unwrap();
        // Taux BCE net par défaut : 10 € × 1,8865 % / 12 = 1,6 centime -> 2.
        assert_eq!(pot(&c, Pot::Epargner).unwrap(), 1002);
        catch_up(&mut c, d("2027-03-15")).unwrap();
        assert_eq!(pot(&c, Pot::Epargner).unwrap(), 1004);
    }

    #[test]
    fn old_databases_move_their_money_to_savings() {
        let path = std::env::temp_dir().join(format!("grainette-migration-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE moves (id INTEGER PRIMARY KEY, day TEXT NOT NULL, kind TEXT NOT NULL CHECK (kind IN
                     ('poche', 'cadeau', 'depense', 'epargne', 'retrait', 'interets', 'achat', 'ajustement')),
                     amount INTEGER NOT NULL, label TEXT NOT NULL DEFAULT '', goal_id INTEGER, by TEXT NOT NULL DEFAULT 'enfant');
                 INSERT INTO moves (day, kind, amount) VALUES ('2027-01-02', 'cadeau', 1500), ('2027-01-03', 'depense', 250);",
            )
            .unwrap();
        }
        let c = open(path.to_str().unwrap()).unwrap();
        assert_eq!(pots(&c).unwrap(), [0, 0, 1250, 0]);
        assert_eq!(moves(&c, 10).unwrap().len(), 2);
        drop(c);
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
    }

    #[test]
    fn lessons_unlock_daily() {
        let c = open(":memory:").unwrap();
        let s = settings(&c, d("2027-01-04")).unwrap();
        assert_eq!(s.lessons_per_day, 3, "3 par jour par défaut");
        assert_eq!(lessons_unlocked(&s, d("2027-01-04")), 3);
        assert_eq!(lessons_unlocked(&s, d("2027-01-05")), 6);
        unlock_next_lesson(&c).unwrap();
        let s = settings(&c, d("2027-01-04")).unwrap();
        assert_eq!(lessons_unlocked(&s, d("2027-01-04")), 4);
        save_lessons_per_day(&c, 1).unwrap();
        let s = settings(&c, d("2027-01-04")).unwrap();
        assert_eq!(lessons_unlocked(&s, d("2027-01-04")), 2);
        assert_eq!(lessons_unlocked(&s, d("2027-01-11")), 9);
        save_lessons_per_day(&c, 99).unwrap();
        assert_eq!(settings(&c, d("2027-01-04")).unwrap().lessons_per_day, 15);
    }

    #[test]
    fn resetting_lessons_keeps_the_money() {
        let mut c = open(":memory:").unwrap();
        settings(&c, d("2027-01-04")).unwrap();
        add_move(&c, d("2027-01-04"), "cadeau", 1000, "", None, "parent").unwrap();
        sort(&mut c, d("2027-01-04"), [0, 1000, 0]).unwrap();
        mark_lesson(&c, 1, true).unwrap();
        add_lesson_try(&c, 2, d("2027-01-10")).unwrap();
        unlock_next_lesson(&c).unwrap();
        let s = settings(&c, d("2027-01-10")).unwrap();
        assert_eq!(lessons_unlocked(&s, d("2027-01-10")), 7 * 3 + 1);
        reset_lessons(&mut c, d("2027-01-10")).unwrap();
        let s = settings(&c, d("2027-01-10")).unwrap();
        assert_eq!(lessons_unlocked(&s, d("2027-01-10")), 3, "comme le premier jour");
        assert_eq!(s.start, d("2027-01-04"), "la date de départ de l'app ne bouge pas");
        assert!(lessons_done(&c).unwrap().is_empty());
        assert_eq!(lesson_tries(&c, 2, d("2027-01-10")).unwrap(), 0);
        assert_eq!(pot(&c, Pot::Epargner).unwrap(), 1000);
        assert_eq!(moves(&c, 10).unwrap().len(), 2);
    }

    #[test]
    fn lesson_tries_count_per_day() {
        let c = open(":memory:").unwrap();
        assert_eq!(settings(&c, d("2027-01-04")).unwrap().tries_per_day, 3, "3 essais par défaut");
        for _ in 0..3 {
            add_lesson_try(&c, 7, d("2027-01-04")).unwrap();
        }
        add_lesson_try(&c, 8, d("2027-01-04")).unwrap();
        assert_eq!(lesson_tries(&c, 7, d("2027-01-04")).unwrap(), 3);
        assert_eq!(lesson_tries(&c, 8, d("2027-01-04")).unwrap(), 1, "chaque leçon a son compteur");
        assert_eq!(lesson_tries(&c, 7, d("2027-01-05")).unwrap(), 0, "un nouveau jour repart de zéro");
        assert!(!lesson_passed(&c, 7).unwrap());
        mark_lesson(&c, 7, true).unwrap();
        assert!(lesson_passed(&c, 7).unwrap());
        save_tries_per_day(&c, 0).unwrap();
        assert_eq!(settings(&c, d("2027-01-04")).unwrap().tries_per_day, 1);
        save_tries_per_day(&c, 50).unwrap();
        assert_eq!(settings(&c, d("2027-01-04")).unwrap().tries_per_day, 10);
    }
}
