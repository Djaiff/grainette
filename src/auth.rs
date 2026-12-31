//! Accès : un code enfant (accès à l'app) et un code parent (réglages, versements).
//! Empreintes Argon2 lues dans l'environnement ou le fichier .env :
//! GRAINETTE_CODE_ENFANT, GRAINETTE_CODE_PARENT (`grainette code-enfant`, `grainette code-parent`).
//! En option, des identifiants GRAINETTE_ID_ENFANT et GRAINETTE_ID_PARENT : il faut alors
//! l'identifiant et le code qui vont ensemble (majuscules, accents et espaces autour ignorés).
//! Le code parent ouvre aussi l'app. La session parent dure 30 minutes, celle de l'app 90 jours.
//! Cinq codes faux depuis une même adresse la bloquent 15 minutes.

use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::Mutex,
    time::{Duration, Instant},
};

use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};
use axum::{
    extract::{ConnectInfo, Query, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use serde::Deserialize;

use crate::{views, Shared};

pub const COOKIE: &str = "grainette";
pub const PARENT_COOKIE: &str = "grainette_parent";
const APP_TTL: Duration = Duration::from_secs(90 * 24 * 3600);
const PARENT_TTL: Duration = Duration::from_secs(30 * 60);
pub const MAX_FAILURES: u32 = 5;
const FAILURE_WINDOW: Duration = Duration::from_secs(15 * 60);
const BLOCK: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Child,
    Parent,
}

#[derive(Default)]
struct Failures {
    count: u32,
    first: Option<Instant>,
    blocked_until: Option<Instant>,
}

pub struct Auth {
    child: Option<String>,
    parent: Option<String>,
    /// Identifiants (forme normalisée), demandés en plus des codes s'ils sont configurés.
    child_id: Option<String>,
    parent_id: Option<String>,
    sessions: Mutex<HashMap<String, Instant>>,
    parent_sessions: Mutex<HashMap<String, Instant>>,
    failures: Mutex<HashMap<IpAddr, Failures>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("générateur aléatoire du système");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hash_code(code: &str) -> String {
    Argon2::default().hash_password(code.as_bytes()).expect("calcul de l'empreinte").to_string()
}

fn verify(hash: &str, code: &str) -> bool {
    PasswordHash::new(hash).map(|h| Argon2::default().verify_password(code.as_bytes(), &h).is_ok()).unwrap_or(false)
}

fn check_hash(name: &str, h: Option<String>) -> Result<Option<String>, String> {
    let h = h.map(|h| h.trim().to_string()).filter(|h| !h.is_empty());
    if let Some(v) = &h {
        PasswordHash::new(v).map_err(|e| format!("{name} illisible ({e}) : régénère-le avec `grainette code-enfant` ou `code-parent`"))?;
    }
    Ok(h)
}

fn valid(map: &Mutex<HashMap<String, Instant>>, token: &str) -> bool {
    let mut m = lock(map);
    let now = Instant::now();
    m.retain(|_, exp| *exp > now);
    m.contains_key(token)
}

impl Auth {
    pub fn new(child: Option<String>, parent: Option<String>) -> Result<Self, String> {
        let child = check_hash("GRAINETTE_CODE_ENFANT", child)?;
        let parent = check_hash("GRAINETTE_CODE_PARENT", parent)?;
        if child.is_some() != parent.is_some() {
            return Err("il faut les deux codes (GRAINETTE_CODE_ENFANT et GRAINETTE_CODE_PARENT), ou aucun".into());
        }
        Ok(Auth {
            child,
            parent,
            child_id: None,
            parent_id: None,
            sessions: Mutex::default(),
            parent_sessions: Mutex::default(),
            failures: Mutex::default(),
        })
    }

    pub fn enabled(&self) -> bool {
        self.parent.is_some()
    }

    /// Ajoute les identifiants : les deux ou aucun, différents, et seulement avec des codes.
    pub fn with_ids(mut self, child_id: Option<String>, parent_id: Option<String>) -> Result<Self, String> {
        let child_id = child_id.map(|v| normalize_id(&v)).filter(|v| !v.is_empty());
        let parent_id = parent_id.map(|v| normalize_id(&v)).filter(|v| !v.is_empty());
        match (&child_id, &parent_id) {
            (None, None) => {}
            (Some(c), Some(p)) => {
                if c == p {
                    return Err("GRAINETTE_ID_ENFANT et GRAINETTE_ID_PARENT doivent être différents".into());
                }
                if !self.enabled() {
                    return Err("des identifiants sans codes ne servent à rien : configure aussi les codes".into());
                }
            }
            _ => return Err("il faut les deux identifiants (GRAINETTE_ID_ENFANT et GRAINETTE_ID_PARENT), ou aucun".into()),
        }
        self.child_id = child_id;
        self.parent_id = parent_id;
        Ok(self)
    }

    /// L'écran de connexion demande un identifiant.
    pub fn needs_id(&self) -> bool {
        self.parent_id.is_some()
    }

    pub fn blocked_for(&self, ip: IpAddr) -> Option<u64> {
        let until = lock(&self.failures).get(&ip)?.blocked_until?;
        until.checked_duration_since(Instant::now()).map(|d| d.as_secs().max(1))
    }

    fn record_failure(&self, ip: IpAddr) {
        let mut failures = lock(&self.failures);
        let now = Instant::now();
        let f = failures.entry(ip).or_default();
        if f.first.is_none_or(|t| now.duration_since(t) > FAILURE_WINDOW) || f.blocked_until.is_some() {
            *f = Failures { count: 0, first: Some(now), blocked_until: None };
        }
        f.count += 1;
        if f.count >= MAX_FAILURES {
            f.blocked_until = Some(now + BLOCK);
            eprintln!("connexion : {ip} bloquée {} min après {} échecs", BLOCK.as_secs() / 60, f.count);
        }
    }

    /// Rôle donné par l'identifiant et le code, s'ils vont ensemble.
    ///
    /// Les deux codes sont toujours vérifiés et les identifiants comparés en temps constant :
    /// la durée de la réponse ne dit pas si l'identifiant existe.
    fn check(&self, id: &str, code: &str) -> Option<Role> {
        let id = normalize_id(id);
        let id_ok = |wanted: &Option<String>| wanted.as_deref().is_none_or(|w| same(w.as_bytes(), id.as_bytes()));
        let parent_id = id_ok(&self.parent_id);
        let child_id = id_ok(&self.child_id);
        let parent_code = self.parent.as_deref().is_some_and(|h| verify(h, code));
        let child_code = self.child.as_deref().is_some_and(|h| verify(h, code));
        if parent_id && parent_code {
            Some(Role::Parent)
        } else if child_id && child_code {
            Some(Role::Child)
        } else {
            None
        }
    }

    pub fn has_app(&self, headers: &HeaderMap) -> bool {
        !self.enabled() || cookie_value(headers, COOKIE).is_some_and(|t| valid(&self.sessions, t))
    }

    pub fn is_parent(&self, headers: &HeaderMap) -> bool {
        !self.enabled() || cookie_value(headers, PARENT_COOKIE).is_some_and(|t| valid(&self.parent_sessions, t))
    }
}

fn cookie_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v)
}

fn cookie(name: &str, token: &str, ttl: Duration) -> String {
    format!("{name}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}", ttl.as_secs())
}

/// Garde de toutes les routes.
pub async fn guard(State(state): State<Shared>, req: Request, next: Next) -> Response {
    let path = req.uri().path();
    if path == "/health" || path == "/login" || path.starts_with("/static/") {
        return next.run(req).await;
    }
    let auth = &state.auth;
    if !auth.has_app(req.headers()) {
        if req.headers().contains_key("hx-request") {
            return (StatusCode::UNAUTHORIZED, [("HX-Redirect", "/login")]).into_response();
        }
        return Redirect::to("/login").into_response();
    }
    if path.starts_with("/parent") && path != "/parent/login" && !auth.is_parent(req.headers()) {
        if req.headers().contains_key("hx-request") {
            return (StatusCode::UNAUTHORIZED, [("HX-Redirect", "/parent/login")]).into_response();
        }
        // Un formulaire envoyé après la fin de la session parent n'est pas enregistré : le dire.
        if req.method() == axum::http::Method::POST {
            return Redirect::to("/parent/login?expire=1").into_response();
        }
        return Redirect::to("/parent/login").into_response();
    }
    next.run(req).await
}

#[derive(Deserialize)]
pub struct CodeForm {
    #[serde(default)]
    id: String,
    code: String,
}

/// Égalité en temps constant (pour une même longueur) : sans sortie anticipée.
fn same(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diff |= (a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0)) as usize;
    }
    diff == 0
}

/// « Raphaëlle » et « raphaelle » sont le même identifiant.
pub fn normalize_id(v: &str) -> String {
    v.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

fn blocked_message(secs: u64) -> String {
    format!("Trop d'essais. Réessaie dans {} min.", secs.div_ceil(60))
}

/// Vérifie le code (blocage, Argon2 hors du fil principal). Ok(rôle) ou Err(réponse d'erreur).
async fn try_code(state: &Shared, ip: IpAddr, id: String, code: String, parent_page: bool) -> Result<Role, Response> {
    let with_id = state.auth.needs_id();
    let page = |msg: &str| if parent_page { views::parent_login(Some(msg), with_id) } else { views::login_page(Some(msg), with_id) };
    if let Some(secs) = state.auth.blocked_for(ip) {
        return Err((StatusCode::TOO_MANY_REQUESTS, Html(page(&blocked_message(secs)))).into_response());
    }
    let st = state.clone();
    let role = tokio::task::spawn_blocking(move || st.auth.check(&id, &code)).await.ok().flatten();
    let wanted = if parent_page { role.filter(|r| *r == Role::Parent) } else { role };
    match wanted {
        Some(r) => {
            lock(&state.auth.failures).remove(&ip);
            Ok(r)
        }
        None => {
            state.auth.record_failure(ip);
            let msg = match state.auth.blocked_for(ip) {
                Some(secs) => blocked_message(secs),
                None if with_id => "Identifiant ou code incorrect.".to_string(),
                None => "Code incorrect.".to_string(),
            };
            Err((StatusCode::UNAUTHORIZED, Html(page(&msg))).into_response())
        }
    }
}

pub async fn login_page(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if state.auth.has_app(&headers) {
        return Redirect::to("/").into_response();
    }
    Html(views::login_page(None, state.auth.needs_id())).into_response()
}

pub async fn login(
    State(state): State<Shared>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Form(form): Form<CodeForm>,
) -> Response {
    if !state.auth.enabled() {
        return Redirect::to("/").into_response();
    }
    let role = match try_code(&state, peer.ip(), form.id, form.code, false).await {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    let token = random_token();
    lock(&state.auth.sessions).insert(token.clone(), Instant::now() + APP_TTL);
    let mut res = (StatusCode::SEE_OTHER, [(header::LOCATION, "/")]).into_response();
    let h = res.headers_mut();
    h.append(header::SET_COOKIE, cookie(COOKIE, &token, APP_TTL).parse().unwrap());
    if role == Role::Parent {
        let pt = random_token();
        lock(&state.auth.parent_sessions).insert(pt.clone(), Instant::now() + PARENT_TTL);
        h.append(header::SET_COOKIE, cookie(PARENT_COOKIE, &pt, PARENT_TTL).parse().unwrap());
    }
    res
}

#[derive(Deserialize)]
pub struct Expired {
    expire: Option<String>,
}

pub const EXPIRED: &str =
    "Ta session parent a expiré (30 minutes) : rien n'a été enregistré. Entre ton code parent, puis refais l'opération.";

pub async fn parent_login_page(State(state): State<Shared>, Query(q): Query<Expired>, headers: HeaderMap) -> Response {
    if state.auth.is_parent(&headers) {
        return Redirect::to("/parent").into_response();
    }
    Html(views::parent_login(q.expire.is_some().then_some(EXPIRED), state.auth.needs_id())).into_response()
}

pub async fn parent_login(
    State(state): State<Shared>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Form(form): Form<CodeForm>,
) -> Response {
    if !state.auth.enabled() {
        return Redirect::to("/parent").into_response();
    }
    if let Err(resp) = try_code(&state, peer.ip(), form.id, form.code, true).await {
        return resp;
    }
    let pt = random_token();
    lock(&state.auth.parent_sessions).insert(pt.clone(), Instant::now() + PARENT_TTL);
    (StatusCode::SEE_OTHER, [(header::SET_COOKIE, cookie(PARENT_COOKIE, &pt, PARENT_TTL)), (header::LOCATION, "/parent".into())])
        .into_response()
}

/// Se déconnecter : ferme la session de l'app et celle du parent, retour à l'écran du code.
pub async fn logout(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if let Some(t) = cookie_value(&headers, COOKIE) {
        lock(&state.auth.sessions).remove(t);
    }
    if let Some(t) = cookie_value(&headers, PARENT_COOKIE) {
        lock(&state.auth.parent_sessions).remove(t);
    }
    let to = if state.auth.enabled() { "/login" } else { "/" };
    let mut h = HeaderMap::new();
    h.append(header::SET_COOKIE, cookie(COOKIE, "", Duration::ZERO).parse().unwrap());
    h.append(header::SET_COOKIE, cookie(PARENT_COOKIE, "", Duration::ZERO).parse().unwrap());
    h.insert(header::LOCATION, to.parse().unwrap());
    (StatusCode::SEE_OTHER, h).into_response()
}

/// Quitte le mode parent (la session de l'app reste ouverte).
pub async fn parent_logout(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if let Some(t) = cookie_value(&headers, PARENT_COOKIE) {
        lock(&state.auth.parent_sessions).remove(t);
    }
    (StatusCode::SEE_OTHER, [(header::SET_COOKIE, cookie(PARENT_COOKIE, "", Duration::ZERO)), (header::LOCATION, "/".into())])
        .into_response()
}

/// Réglages lus dans l'environnement, puis dans le fichier .env (sans écraser l'environnement).
pub struct Settings {
    dotenv: HashMap<String, String>,
}

impl Settings {
    pub fn load() -> Self {
        let path = std::env::var("GRAINETTE_ENV_FILE").unwrap_or_else(|_| ".env".into());
        Settings { dotenv: parse_dotenv(&std::fs::read_to_string(path).unwrap_or_default()) }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        std::env::var(key).ok().filter(|v| !v.is_empty()).or_else(|| self.dotenv.get(key).cloned())
    }
}

pub fn parse_dotenv(text: &str) -> HashMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| {
            let k = k.trim().trim_start_matches("export ").trim().to_string();
            let v = v.trim();
            let v = v
                .strip_prefix('\'')
                .and_then(|v| v.strip_suffix('\''))
                .or_else(|| v.strip_prefix('"').and_then(|v| v.strip_suffix('"')))
                .unwrap_or(v);
            (k, v.to_string())
        })
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

/// Lit un code sans l'afficher (terminal), deux fois.
pub fn prompt_code(label: &str, min_len: usize) -> Result<String, String> {
    use std::io::{BufRead, Write};
    let stty = |arg: &str| {
        let _ = std::process::Command::new("stty").arg(arg).stdin(std::process::Stdio::inherit()).status();
    };
    let read = |label: &str| -> Result<String, String> {
        eprint!("{label}");
        std::io::stderr().flush().ok();
        stty("-echo");
        let mut line = String::new();
        let res = std::io::stdin().lock().read_line(&mut line);
        stty("echo");
        eprintln!();
        res.map_err(|e| e.to_string())?;
        Ok(line.trim_end_matches(['\r', '\n']).to_string())
    };
    let first = read(&format!("{label} : "))?;
    if first.chars().count() < min_len {
        return Err(format!("{min_len} caractères minimum"));
    }
    if read("Encore une fois : ")? != first {
        return Err("les deux saisies diffèrent".into());
    }
    Ok(first)
}

#[cfg(test)]
mod same_tests {
    #[test]
    fn same_compares_whole_values() {
        assert!(super::same(b"papa", b"papa"));
        assert!(!super::same(b"papa", b"pap"));
        assert!(!super::same(b"pap", b"papa"));
        assert!(!super::same(b"papa", b"papi"));
        assert!(super::same(b"", b""));
    }
}
