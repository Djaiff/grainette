//! Grainette : tirelire, objectifs d'épargne et petites leçons d'argent pour enfant.
//! Serveur web local (Axum), base SQLite, pages pensées pour le téléphone.

mod auth;
mod db;
mod ecb;
mod future;
mod invest;
mod lessons;
mod plant;
mod projects;
mod rng;
mod rockets;
mod views;

use std::{
    env,
    net::SocketAddr,
    sync::{Arc, Mutex},
};

use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use chrono::{Local, NaiveDate};
use rusqlite::Connection;
use serde::Deserialize;

pub struct AppState {
    db: Mutex<Connection>,
    auth: auth::Auth,
    /// Date du jour imposée (tests) ; sinon la date locale.
    today: Option<NaiveDate>,
}

pub type Shared = Arc<AppState>;

impl AppState {
    fn today(&self) -> NaiveDate {
        self.today.unwrap_or_else(|| Local::now().date_naive())
    }
    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|p| p.into_inner())
    }
}

struct AppError;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, "Erreur de la base de données").into_response()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("erreur SQLite : {e}");
        AppError
    }
}

type Page = Result<Response, AppError>;

fn html(s: String) -> Page {
    Ok(Html(s).into_response())
}

fn to(path: &str, msg: &str) -> Page {
    Ok(Redirect::to(&format!("{path}?m={msg}")).into_response())
}

#[derive(Deserialize)]
struct Msg {
    m: Option<String>,
}

/// Messages connus seulement (le texte affiché vient de views::notice).
fn msg(q: &Msg) -> Option<&str> {
    q.m.as_deref().filter(|m| m.len() < 20)
}

// ---------- Pages de l'enfant ----------

/// Versements automatiques et résultats des projets arrivés à échéance.
fn refresh(conn: &mut Connection, today: NaiveDate) -> rusqlite::Result<db::Settings> {
    db::catch_up(conn, today)?;
    let s = db::settings(conn, today)?;
    if !s.share_on {
        db::empty_share_pot(conn, today)?;
    }
    db::enforce_weekly_bet(conn, &s, today)?;
    projects::settle(conn, s.seed, today)?;
    Ok(s)
}

/// Leçon du jour : la première débloquée et pas encore réussie.
fn lesson_of_week(conn: &Connection, s: &db::Settings, today: NaiveDate) -> rusqlite::Result<Option<&'static lessons::Lesson>> {
    let unlocked = db::lessons_unlocked(s, today);
    let done = db::lessons_done(conn)?;
    Ok(lessons::LESSONS
        .iter()
        .take(unlocked.max(0) as usize)
        .find(|l| !done.iter().any(|(k, ok)| *k == l.id && *ok)))
}

async fn home(State(st): State<Shared>, Query(q): Query<Msg>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    let goals = db::goals(&conn)?;
    // Placements : fusées au prix du jour et mises en cours ; résultat depuis le début.
    let worth: i64 = rockets::views(&conn, s.seed, rockets::origin(s.start), today)?.iter().map(|v| v.worth).sum();
    let (put_in, taken_out) = rockets::traded(&conn)?;
    let (running, staked, returned) = projects::totals(&conn)?;
    html(views::home(views::Home {
        settings: &s,
        pots: db::pots(&conn)?,
        invested: worth + running,
        invest_result: (taken_out + worth - put_in) + (returned - staked),
        goals: &goals,
        month: db::month_summary(&conn, today)?,
        lesson: lesson_of_week(&conn, &s, today)?,
        bet_due: s.invest_on && s.bet_min > 0 && projects::bets_of_week(&conn, projects::week_of(today))?.is_empty(),
        msg: msg(&q),
    }))
}

async fn spend_page(State(st): State<Shared>, Query(q): Query<Msg>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    html(views::spend_page(db::pots(&conn)?, s.share_on, msg(&q)))
}

#[derive(Deserialize)]
struct SpendForm {
    amount: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    pot: String,
    #[serde(default)]
    tag: String,
}

fn clean(s: &str, max: usize) -> String {
    s.trim().chars().filter(|c| !c.is_control()).take(max).collect()
}

async fn spend(State(st): State<Shared>, Form(f): Form<SpendForm>) -> Page {
    let Some(amount) = views::parse_euros(&f.amount) else { return to("/depense", "montant") };
    let share_on = db::settings(&st.conn(), st.today())?.share_on;
    let pot = match db::Pot::parse(&f.pot) {
        Some(db::Pot::Partager) if share_on => db::Pot::Partager,
        _ => db::Pot::Depenser,
    };
    let Some(tag) = ["besoin", "envie"].into_iter().find(|t| *t == f.tag) else { return to("/depense", "tag") };
    let conn = st.conn();
    if amount > db::pot(&conn, pot)? {
        return to("/depense", "trop");
    }
    db::add_move_in(&conn, st.today(), "depense", amount, &clean(&f.label, 60), None, "enfant", pot, Some(tag))?;
    to("/", "depense")
}

async fn sort_page(State(st): State<Shared>, Query(q): Query<Msg>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    html(views::sort_page(db::pot(&conn, db::Pot::ARanger)?, s.split, s.share_on, msg(&q)))
}

#[derive(Deserialize)]
struct SortForm {
    #[serde(default)]
    all: String,
    #[serde(default)]
    depenser: String,
    #[serde(default)]
    epargner: String,
    #[serde(default)]
    partager: String,
}

/// Montant facultatif : vide ou 0 -> 0.
fn opt_euros(s: &str) -> Option<i64> {
    let t = s.trim();
    if t.is_empty() || t == "0" { Some(0) } else { views::parse_euros(t) }
}

async fn sort(State(st): State<Shared>, Form(f): Form<SortForm>) -> Page {
    let mut conn = st.conn();
    let share_on = db::settings(&conn, st.today())?.share_on;
    let available = db::pot(&conn, db::Pot::ARanger)?;
    let mut amounts = match f.all.as_str() {
        "depenser" => [available, 0, 0],
        "epargner" => [0, available, 0],
        _ => match (opt_euros(&f.depenser), opt_euros(&f.epargner), opt_euros(&f.partager)) {
            (Some(a), Some(b), Some(c)) => [a, b, c],
            _ => return to("/ranger", "montant"),
        },
    };
    if !share_on {
        amounts[2] = 0;
    }
    if amounts.iter().sum::<i64>() > available {
        return to("/ranger", "trop");
    }
    if !db::sort(&mut conn, st.today(), amounts)? {
        return to("/ranger", "montant");
    }
    to("/", "range")
}

async fn goals_page(State(st): State<Shared>, Query(q): Query<Msg>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    html(views::goals_page(&db::goals(&conn)?, &db::plans(&conn)?, db::pot(&conn, db::Pot::Epargner)?, &s, msg(&q)))
}

#[derive(Deserialize)]
struct NewPlan {
    amount: String,
    day: u32,
    #[serde(default)]
    target: String,
}

async fn plan_create(State(st): State<Shared>, Form(f): Form<NewPlan>) -> Page {
    let Some(amount) = views::parse_euros(&f.amount).filter(|a| *a <= 10_000) else { return to("/objectifs", "montant") };
    let goal = f.target.parse::<i64>().ok();
    let today = st.today();
    let mut conn = st.conn();
    if db::add_plan(&conn, today, amount, f.day, goal)?.is_none() {
        return to("/objectifs", "montant");
    }
    // Le virement du jour, si c'est le jour choisi.
    db::catch_up(&mut conn, today)?;
    to("/objectifs", "plan")
}

async fn plan_stop(State(st): State<Shared>, Path(id): Path<i64>) -> Page {
    db::stop_plan(&st.conn(), id, st.today())?;
    to("/objectifs", "planstop")
}

#[derive(Deserialize)]
struct NewGoal {
    name: String,
    #[serde(default)]
    icon: String,
    target: String,
}

async fn new_goal(State(st): State<Shared>, Form(f): Form<NewGoal>) -> Page {
    let name = clean(&f.name, 40);
    if name.is_empty() {
        return to("/objectifs", "nom");
    }
    let Some(target) = views::parse_euros(&f.target) else { return to("/objectifs", "montant") };
    let icon = if views::ICONS.contains(&f.icon.as_str()) { f.icon.as_str() } else { views::ICONS[0] };
    db::add_goal(&st.conn(), &name, icon, target)?;
    to("/objectifs", "objectif")
}

#[derive(Deserialize)]
struct OptAmount {
    #[serde(default)]
    amount: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    target: String,
}

async fn goal_action(State(st): State<Shared>, Path((id, action)): Path<(i64, String)>, Form(f): Form<OptAmount>) -> Page {
    let today = st.today();
    let conn = st.conn();
    let Some(g) = db::goal(&conn, id)?.filter(|g| g.done_at.is_none()) else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    match action.as_str() {
        "epargne" | "retrait" => {
            let Some(amount) = views::parse_euros(&f.amount) else { return to("/objectifs", "montant") };
            let available = if action == "epargne" { db::pot(&conn, db::Pot::Epargner)? } else { g.saved };
            if amount > available {
                return to("/objectifs", "trop");
            }
            db::add_move(&conn, today, &action, amount, "", Some(id), "enfant")?;
            to("/objectifs", &action)
        }
        "achete" if g.saved >= g.target => {
            db::complete_goal(&conn, id, today)?;
            to("/objectifs", "achete")
        }
        "abandon" => {
            db::drop_goal(&conn, id, today)?;
            to("/objectifs", "abandon")
        }
        "modifier" => {
            let name = clean(&f.name, 40);
            if name.is_empty() {
                return to("/objectifs", "nom");
            }
            let Some(target) = views::parse_euros(&f.target) else { return to("/objectifs", "montant") };
            let icon = if views::ICONS.contains(&f.icon.as_str()) { f.icon.as_str() } else { g.icon.as_str() };
            db::update_goal(&conn, id, &name, icon, target)?;
            to("/objectifs", "modifie")
        }
        _ => Ok(StatusCode::BAD_REQUEST.into_response()),
    }
}

async fn lessons_page(State(st): State<Shared>) -> Page {
    let today = st.today();
    let conn = st.conn();
    let s = db::settings(&conn, today)?;
    html(views::lessons_page(db::lessons_unlocked(&s, today), &db::lessons_done(&conn)?, s.lessons_per_day))
}

/// Leçon par son identifiant, si elle est déjà débloquée (position dans l'ordre < nombre débloqué).
fn unlocked_lesson(st: &Shared, id: i64) -> Result<Option<&'static lessons::Lesson>, AppError> {
    let today = st.today();
    let s = db::settings(&st.conn(), today)?;
    let unlocked = db::lessons_unlocked(&s, today);
    Ok(lessons::by_id(id).filter(|(pos, _)| (*pos as i64) < unlocked).map(|(_, l)| l))
}

async fn lesson_page(State(st): State<Shared>, Path(id): Path<i64>) -> Page {
    let Some(l) = unlocked_lesson(&st, id)? else { return Ok(Redirect::to("/lecons").into_response()) };
    let left = tries_left(&st, l.id)?;
    html(views::lesson_page(l, None, left))
}

/// Essais qui restent aujourd'hui pour le quiz ; `None` : pas de limite (leçon déjà réussie).
fn tries_left(st: &Shared, lesson: i64) -> Result<Option<i64>, AppError> {
    let today = st.today();
    let conn = st.conn();
    if db::lesson_passed(&conn, lesson)? {
        return Ok(None);
    }
    let s = db::settings(&conn, today)?;
    Ok(Some((s.tries_per_day - db::lesson_tries(&conn, lesson, today)?).max(0)))
}

/// Réponses du quiz : q0, q1, … (une par question).
async fn lesson_answer(State(st): State<Shared>, Path(id): Path<i64>, Form(f): Form<std::collections::HashMap<String, String>>) -> Page {
    let Some(l) = unlocked_lesson(&st, id)? else { return Ok(Redirect::to("/lecons").into_response()) };
    let mut answers = Vec::with_capacity(l.quiz.len());
    for (i, q) in l.quiz.iter().enumerate() {
        match f.get(&format!("q{i}")).and_then(|v| v.parse::<usize>().ok()).filter(|a| *a < q.choices.len()) {
            Some(a) => answers.push(a),
            None => return Ok(StatusCode::BAD_REQUEST.into_response()),
        }
    }
    let today = st.today();
    let conn = st.conn();
    // Leçon pas encore réussie : un nombre d'essais limité par jour (vérifié et compté
    // sous le même verrou de la base, donc pas d'essai en plus en envoyant deux fois).
    let left = if db::lesson_passed(&conn, l.id)? {
        None
    } else {
        let s = db::settings(&conn, today)?;
        let left = s.tries_per_day - db::lesson_tries(&conn, l.id, today)?;
        if left <= 0 {
            drop(conn);
            return html(views::lesson_page(l, None, Some(0)));
        }
        db::add_lesson_try(&conn, l.id, today)?;
        Some(left - 1)
    };
    let all_right = l.quiz.iter().zip(&answers).all(|(q, a)| q.answer == *a);
    db::mark_lesson(&conn, l.id, all_right)?;
    drop(conn);
    html(views::lesson_page(l, Some(&answers), if all_right { None } else { left }))
}

async fn invest_page(State(st): State<Shared>, Query(q): Query<Msg>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    let week = projects::week_of(today);
    let savings = db::pot(&conn, db::Pot::Epargner)?;
    let rockets = rockets::views(&conn, s.seed, rockets::origin(s.start), today)?;
    html(invest::page(invest::Invest {
        on: s.invest_on,
        today,
        savings,
        offers: &projects::offers(s.seed, week),
        this_week: &projects::bets_of_week(&conn, week)?,
        running: &projects::running(&conn)?,
        results: &projects::results(&conn, 6)?,
        rockets: invest::rockets_section(&rockets, savings),
        msg: msg(&q),
        bet_min: s.bet_min,
    }))
}

async fn project_bet(State(st): State<Shared>, Path(slot): Path<i64>, Form(f): Form<OptAmount>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    if !s.invest_on {
        return Ok(Redirect::to("/investir").into_response());
    }
    let Some(amount) = views::parse_euros(&f.amount) else { return to("/investir", "montant") };
    match projects::place(&mut conn, s.seed, today, slot, amount)? {
        Ok(()) => to("/investir", "mise"),
        Err(projects::BetError::NotEnough) => to("/investir", "trop"),
        Err(projects::BetError::AlreadyBet) => to("/investir", "deja"),
        Err(projects::BetError::Closed) => Ok(StatusCode::BAD_REQUEST.into_response()),
    }
}

#[derive(Deserialize)]
struct TradeForm {
    #[serde(default)]
    amount: String,
    #[serde(default)]
    all: String,
}

async fn rocket_trade(State(st): State<Shared>, Path((k, action)): Path<(usize, String)>, Form(f): Form<TradeForm>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    if !s.invest_on || k >= rockets::ROCKETS.len() {
        return Ok(Redirect::to("/investir").into_response());
    }
    let origin = rockets::origin(s.start);
    let back = format!("/investir#fusee{k}");
    let flash = |m: &str| Ok(Redirect::to(&format!("/investir?m={m}#fusee{k}")).into_response());
    match action.as_str() {
        "acheter" => {
            let Some(amount) = views::parse_euros(&f.amount) else { return flash("montant") };
            match rockets::buy(&mut conn, s.seed, origin, today, k, amount)? {
                Ok(()) => flash("investi"),
                Err(_) => flash("trop"),
            }
        }
        "recuperer" => {
            let amount = if f.all == "1" {
                None
            } else {
                match views::parse_euros(&f.amount) {
                    Some(a) => Some(a),
                    None => return flash("montant"),
                }
            };
            match rockets::sell(&mut conn, s.seed, origin, today, k, amount)? {
                Ok(_) => flash("recupere"),
                Err(_) => flash("pasautant"),
            }
        }
        _ => Ok(Redirect::to(&back).into_response()),
    }
}

#[derive(Deserialize)]
struct FutureQuery {
    semaine: Option<String>,
    mois: Option<String>,
}

async fn future_page(State(st): State<Shared>, Query(q): Query<FutureQuery>) -> Page {
    let conn = st.conn();
    let s = db::settings(&conn, st.today())?;
    // Point de départ : son épargne actuelle, pot Épargner et objectifs en cours.
    let start = db::pots(&conn)?[2] + db::goals(&conn)?.iter().filter(|g| g.done_at.is_none()).map(|g| g.saved).sum::<i64>();
    // Par défaut : ses plans d'épargne, sinon la part Épargner de son argent de poche, sinon 2 €.
    let planned = db::weekly_plans(&db::plans(&conn)?, None);
    let usual = if planned > 0 {
        planned
    } else if s.allowance > 0 {
        s.allowance * s.split[1] / 100
    } else {
        200
    };
    // Curseurs : 0 à 10 € par pas de 0,50 € ; 1 à 36 mois.
    let step = |v: i64| (v.clamp(0, 1000) + 25) / 50 * 50;
    let weekly = q.semaine.and_then(|v| v.parse::<i64>().ok()).map(step).unwrap_or_else(|| step(usual));
    let months = q.mois.and_then(|v| v.parse::<u32>().ok()).map(|v| v.clamp(1, 36)).unwrap_or(12);
    html(future::page(start, weekly, months, s.net_ppm()))
}

async fn history(State(st): State<Shared>) -> Page {
    html(views::history_page(&db::moves(&st.conn(), 200)?))
}

// ---------- Espace parent ----------

async fn parent_page(State(st): State<Shared>, Query(q): Query<Msg>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    let s = refresh(&mut conn, today)?;
    html(views::parent_page(&s, db::pots(&conn)?, &db::moves(&conn, 50)?, db::lessons_unlocked(&s, today), msg(&q)))
}

#[derive(Deserialize)]
struct Deposit {
    kind: String,
    amount: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    pot: String,
}

async fn parent_deposit(State(st): State<Shared>, Form(f): Form<Deposit>) -> Page {
    if !["cadeau", "poche", "ajustement"].contains(&f.kind.as_str()) {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    let raw = f.amount.trim();
    let (negative, raw) = match raw.strip_prefix('-') {
        Some(r) if f.kind == "ajustement" => (true, r),
        _ => (false, raw),
    };
    let Some(mut amount) = views::parse_euros(raw) else { return to("/parent", "montant") };
    let conn = st.conn();
    // L'argent donné arrive dans « à ranger » ; une correction vise un pot précis.
    let pot = if f.kind == "ajustement" { db::Pot::parse(&f.pot).unwrap_or(db::Pot::ARanger) } else { db::Pot::ARanger };
    if negative {
        if amount > db::pot(&conn, pot)? {
            return to("/parent", "trop");
        }
        amount = -amount;
    }
    db::add_move_in(&conn, st.today(), &f.kind, amount, &clean(&f.label, 60), None, "parent", pot, None)?;
    to("/parent", "verse")
}

#[derive(Deserialize)]
struct SettingsForm {
    name: String,
    allowance: String,
    day: u32,
}

#[derive(Deserialize)]
struct RateForm {
    #[serde(default)]
    mode: String,
    #[serde(default)]
    tax: String,
    #[serde(default)]
    fixed: String,
}

/// Pourcentage saisi (« 31,4 », « 2 % ») en points de base, s'il est entre 0 et `max` %.
fn percent_bp(s: &str, max: f64) -> Option<i64> {
    s.trim()
        .trim_end_matches('%')
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (0.0..=max).contains(v))
        .map(|v| (v * 100.0).round() as i64)
}

async fn parent_rate(State(st): State<Shared>, Form(f): Form<RateForm>) -> Page {
    let conn = st.conn();
    let s = db::settings(&conn, st.today())?;
    let bce = f.mode != "fixe";
    let tax = if f.tax.trim().is_empty() { Some(s.tax_bp) } else { percent_bp(&f.tax, 100.0) };
    let fixed = if f.fixed.trim().is_empty() { Some(s.fixed_bp) } else { percent_bp(&f.fixed, 20.0) };
    let (Some(tax), Some(fixed)) = (tax, fixed) else { return to("/parent", "montant") };
    db::save_rate(&conn, bce, tax, fixed)?;
    to("/parent", "reglages")
}

/// Relit le taux de la BCE une fois par jour, si l'app le suit. Sans réseau, rien ne change.
async fn sync_bce(st: Shared, today: NaiveDate) {
    {
        let conn = st.conn();
        let Ok(s) = db::settings(&conn, today) else { return };
        if !s.rate_bce || db::bce_checked(&conn).ok().flatten().as_deref() == Some(today.to_string().as_str()) {
            return;
        }
    }
    match tokio::task::spawn_blocking(ecb::fetch).await {
        Ok(Ok((day, bp))) => {
            let conn = st.conn();
            if let Err(e) = db::save_bce(&conn, day, bp).and_then(|_| db::set_bce_checked(&conn, today)) {
                eprintln!("taux BCE : {e}");
            }
        }
        Ok(Err(e)) => eprintln!("taux BCE non mis à jour : {e}"),
        Err(e) => eprintln!("taux BCE : {e}"),
    }
}

async fn parent_settings(State(st): State<Shared>, Form(f): Form<SettingsForm>) -> Page {
    let a = f.allowance.trim().trim_end_matches('€').trim();
    let allowance = if a.is_empty() || a == "0" { Some(0) } else { views::parse_euros(a) };
    let Some(allowance) = allowance else { return to("/parent", "montant") };
    let conn = st.conn();
    db::settings(&conn, st.today())?;
    db::save_settings(&conn, &clean(&f.name, 30), allowance, f.day.clamp(1, 7))?;
    to("/parent", "reglages")
}

#[derive(Deserialize)]
struct Toggle {
    #[serde(default)]
    on: Option<String>,
}

#[derive(Deserialize)]
struct InvestForm {
    #[serde(default)]
    on: Option<String>,
    /// Mise minimum obligatoire chaque semaine, en euros (vide ou 0 : pas obligatoire).
    #[serde(default)]
    bet_min: Option<String>,
}

async fn parent_invest(State(st): State<Shared>, Form(f): Form<InvestForm>) -> Page {
    let conn = st.conn();
    db::settings(&conn, st.today())?;
    db::save_invest_on(&conn, f.on.is_some())?;
    if let Some(v) = f.bet_min.as_deref() {
        let v = v.trim();
        let cents = if v.is_empty() { Some(0) } else { views::parse_euros(v).or_else(|| (v == "0").then_some(0)) };
        match cents {
            Some(c) if (0..=10_000).contains(&c) => db::save_bet_min(&conn, c)?,
            _ => return to("/parent", "montant"),
        }
    }
    to("/parent", "reglages")
}

#[derive(Deserialize)]
struct SplitForm {
    depenser: i64,
    epargner: i64,
    #[serde(default)]
    partager: i64,
}

async fn parent_share(State(st): State<Shared>, Form(f): Form<Toggle>) -> Page {
    let today = st.today();
    let mut conn = st.conn();
    db::settings(&conn, today)?;
    db::save_share_on(&conn, f.on.is_some())?;
    if f.on.is_none() {
        db::empty_share_pot(&mut conn, today)?;
    }
    to("/parent", "reglages")
}

async fn parent_split(State(st): State<Shared>, Form(f): Form<SplitForm>) -> Page {
    let split = [f.depenser, f.epargner, f.partager];
    if split.iter().any(|v| !(0..=100).contains(v)) || split.iter().sum::<i64>() != 100 {
        return to("/parent", "cent");
    }
    let conn = st.conn();
    db::settings(&conn, st.today())?;
    db::save_split(&conn, split)?;
    to("/parent", "reglages")
}

#[derive(Deserialize)]
struct ResetForm {
    #[serde(default)]
    sure: String,
}

/// Remise à zéro des leçons (espace parent), seulement si la case de confirmation est cochée.
async fn parent_reset_lessons(State(st): State<Shared>, Form(f): Form<ResetForm>) -> Page {
    if f.sure != "1" {
        return to("/parent", "reinitconfirm");
    }
    let mut conn = st.conn();
    db::settings(&conn, st.today())?;
    db::reset_lessons(&mut conn, st.today())?;
    to("/parent", "reinit")
}

#[derive(Deserialize)]
struct TriesForm {
    tries: String,
}

async fn parent_tries_per_day(State(st): State<Shared>, Form(f): Form<TriesForm>) -> Page {
    let Some(n) = f.tries.trim().parse::<i64>().ok().filter(|n| (1..=10).contains(n)) else {
        return to("/parent", "essais");
    };
    let conn = st.conn();
    db::settings(&conn, st.today())?;
    db::save_tries_per_day(&conn, n)?;
    to("/parent", "reglages")
}

#[derive(Deserialize)]
struct PerDayForm {
    per_day: String,
}

async fn parent_lessons_per_day(State(st): State<Shared>, Form(f): Form<PerDayForm>) -> Page {
    let Some(n) = f.per_day.trim().parse::<i64>().ok().filter(|n| (1..=15).contains(n)) else {
        return to("/parent", "parjour");
    };
    let conn = st.conn();
    db::settings(&conn, st.today())?;
    db::save_lessons_per_day(&conn, n)?;
    to("/parent", "reglages")
}

async fn parent_unlock(State(st): State<Shared>) -> Page {
    db::unlock_next_lesson(&st.conn())?;
    to("/parent", "lecon")
}

async fn parent_cancel_move(State(st): State<Shared>, Path(id): Path<i64>) -> Page {
    if db::delete_move(&mut st.conn(), id)? {
        to("/parent", "annule")
    } else {
        to("/parent", "impossible")
    }
}

// ---------- Fichiers statiques ----------

fn asset(content_type: &'static str, body: &'static str) -> Response {
    ([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, "public, max-age=86400")], body).into_response()
}

async fn static_css() -> Response {
    asset("text/css; charset=utf-8", include_str!("../assets/app.css"))
}

async fn static_js() -> Response {
    asset("text/javascript; charset=utf-8", include_str!("../assets/app.js"))
}

async fn font_baloo() -> Response {
    ([(header::CONTENT_TYPE, "font/woff2"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], &include_bytes!("../assets/fonts/baloo2.woff2")[..]).into_response()
}

async fn font_nunito() -> Response {
    ([(header::CONTENT_TYPE, "font/woff2"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], &include_bytes!("../assets/fonts/nunito.woff2")[..]).into_response()
}

async fn health() -> &'static str {
    "ok"
}

fn app(state: Shared) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/depense", get(spend_page).post(spend))
        .route("/ranger", get(sort_page).post(sort))
        .route("/objectifs", get(goals_page).post(new_goal))
        .route("/objectifs/{id}/{action}", post(goal_action))
        .route("/lecons", get(lessons_page))
        .route("/lecons/{n}", get(lesson_page).post(lesson_answer))
        .route("/historique", get(history))
        .route("/futur", get(future_page))
        .route("/plans", post(plan_create))
        .route("/plans/{id}/arreter", post(plan_stop))
        .route("/investir", get(invest_page))
        .route("/investir/projets/{slot}", post(project_bet))
        .route("/investir/fusees/{k}/{action}", post(rocket_trade))
        .route("/parent/investir", post(parent_invest))
        .route("/parent/partager", post(parent_share))
        .route("/parent/repartition", post(parent_split))
        .route("/parent", get(parent_page))
        .route("/parent/login", get(auth::parent_login_page).post(auth::parent_login))
        .route("/parent/quitter", post(auth::parent_logout))
        .route("/deconnexion", post(auth::logout))
        .route("/parent/verser", post(parent_deposit))
        .route("/parent/reglages", post(parent_settings))
        .route("/parent/taux", post(parent_rate))
        .route("/parent/lecon", post(parent_unlock))
        .route("/parent/lecons-par-jour", post(parent_lessons_per_day))
        .route("/parent/essais-par-jour", post(parent_tries_per_day))
        .route("/parent/lecons/reinitialiser", post(parent_reset_lessons))
        .route("/parent/mouvements/{id}/annuler", post(parent_cancel_move))
        .route("/login", get(auth::login_page).post(auth::login))
        .route("/static/app.css", get(static_css))
        .route("/static/app.js", get(static_js))
        .route("/static/baloo2.woff2", get(font_baloo))
        .route("/static/nunito.woff2", get(font_nunito))
        .route("/health", get(health))
        .layer(axum::middleware::from_fn_with_state(state.clone(), auth::guard))
        .with_state(state)
}

fn main() {
    match env::args().nth(1).as_deref() {
        None => serve(),
        Some(which @ ("code-enfant" | "code-parent")) => {
            let (label, var, min) = if which == "code-enfant" {
                ("Code de l'enfant (4 chiffres ou plus)", "GRAINETTE_CODE_ENFANT", 4)
            } else {
                ("Code parent (6 caractères ou plus)", "GRAINETTE_CODE_PARENT", 6)
            };
            match auth::prompt_code(label, min) {
                // Entre apostrophes : le $ de l'empreinte n'est pas interprété.
                Ok(code) => println!("{var}='{}'", auth::hash_code(&code)),
                Err(e) => {
                    eprintln!("Code refusé : {e}");
                    std::process::exit(1)
                }
            }
        }
        Some(_) => {
            eprintln!(
                "Usage : grainette [code-enfant | code-parent]\n\
                 \x20 sans argument  démarre le serveur\n\
                 \x20 code-enfant    affiche la ligne GRAINETTE_CODE_ENFANT à mettre dans .env\n\
                 \x20 code-parent    affiche la ligne GRAINETTE_CODE_PARENT à mettre dans .env"
            );
            std::process::exit(2)
        }
    }
}

#[tokio::main]
async fn serve() {
    let settings = auth::Settings::load();
    let db_path = settings.get("GRAINETTE_DB").unwrap_or_else(|| "grainette.db".into());
    let addr: SocketAddr = settings
        .get("GRAINETTE_BIND")
        .unwrap_or_else(|| "127.0.0.1:8090".into())
        .parse()
        .expect("GRAINETTE_BIND invalide");
    let auth = auth::Auth::new(settings.get("GRAINETTE_CODE_ENFANT"), settings.get("GRAINETTE_CODE_PARENT"))
        .and_then(|a| a.with_ids(settings.get("GRAINETTE_ID_ENFANT"), settings.get("GRAINETTE_ID_PARENT")))
        .unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1)
        });
    if !addr.ip().is_loopback() && !auth.enabled() {
        eprintln!(
            "Refus de démarrer : l'app serait joignable depuis le réseau ({addr}) sans code.\n\
             Mets GRAINETTE_CODE_ENFANT et GRAINETTE_CODE_PARENT dans .env (`grainette code-enfant`, `grainette code-parent`),\n\
             ou garde GRAINETTE_BIND sur 127.0.0.1."
        );
        std::process::exit(1)
    }
    if !auth.enabled() {
        eprintln!("Attention : pas de codes, l'app est ouverte en mode parent (accès local seulement).");
    }
    let mut conn = db::open(&db_path).expect("ouverture de la base SQLite");
    refresh(&mut conn, Local::now().date_naive()).expect("versements automatiques");
    let state = Arc::new(AppState { db: Mutex::new(conn), auth, today: None });

    // Versements automatiques toutes les heures, même si personne n'ouvre l'app.
    let bg = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            let today = Local::now().date_naive();
            // Taux de la BCE d'abord, pour que les intérêts du 1er du mois l'utilisent.
            sync_bce(bg.clone(), today).await;
            if let Err(e) = refresh(&mut bg.conn(), today) {
                eprintln!("versements automatiques : {e}");
            }
        }
    });

    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    println!("Grainette écoute sur http://{addr} (base : {db_path})");
    axum::serve(listener, app(state).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("serveur");
}

#[cfg(test)]
mod tests;
