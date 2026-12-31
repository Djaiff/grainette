//! Tests de l'application : codes, parcours de l'enfant, espace parent.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use argon2::{password_hash::CustomizedPasswordHasher, Argon2, Params};
use axum::{
    body::Body,
    extract::connect_info::MockConnectInfo,
    http::{header, HeaderMap, Request, StatusCode},
    Router,
};
use chrono::NaiveDate;
use tower::ServiceExt;

use crate::{app, auth, db, AppState};

const CHILD: &str = "1234";
const PARENT: &str = "parent-987";

fn cheap_hash(code: &str) -> String {
    Argon2::default()
        .hash_password_with_params(code.as_bytes(), b"selselselselsel1", Params::new(8, 1, 1, None).unwrap())
        .unwrap()
        .to_string()
}

fn day(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn state(protected: bool, today: &str) -> Arc<AppState> {
    let a = if protected {
        auth::Auth::new(Some(cheap_hash(CHILD)), Some(cheap_hash(PARENT))).unwrap()
    } else {
        auth::Auth::new(None, None).unwrap()
    };
    Arc::new(AppState { db: Mutex::new(db::open(":memory:").unwrap()), auth: a, today: Some(day(today)) })
}

fn router(st: Arc<AppState>) -> Router {
    app(st).layer(MockConnectInfo(SocketAddr::from(([192, 168, 1, 30], 5000))))
}

async fn send(r: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = r.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = axum::body::to_bytes(res.into_body(), 1 << 22).await.unwrap();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

fn get(uri: &str, cookie: &str) -> Request<Body> {
    Request::get(uri).header(header::COOKIE, cookie).body(Body::empty()).unwrap()
}

fn post(uri: &str, cookie: &str, form: &str) -> Request<Body> {
    Request::post(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(form.to_string()))
        .unwrap()
}

/// Se connecte et renvoie l'en-tête Cookie (une ou deux valeurs).
async fn login(r: &Router, code: &str) -> String {
    let (st, h, _) = send(r, post("/login", "", &format!("code={code}"))).await;
    assert_eq!(st, StatusCode::SEE_OTHER, "connexion avec {code}");
    h.get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string())
        .collect::<Vec<_>>()
        .join("; ")
}

fn location(h: &HeaderMap) -> &str {
    h.get(header::LOCATION).unwrap().to_str().unwrap()
}

#[tokio::test]
async fn codes_protect_the_app_and_the_parent_space() {
    let r = router(state(true, "2027-01-04"));
    let (st, h, _) = send(&r, get("/", "")).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/login"));
    assert_eq!(send(&r, get("/health", "")).await.0, StatusCode::OK);
    assert_eq!(send(&r, get("/static/app.css", "")).await.0, StatusCode::OK);

    let child = login(&r, CHILD).await;
    assert!(!child.contains(auth::PARENT_COOKIE));
    assert_eq!(send(&r, get("/", &child)).await.0, StatusCode::OK);
    // Le code enfant n'ouvre pas l'espace parent.
    let (st, h, _) = send(&r, get("/parent", &child)).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/parent/login"));
    let (st, _, _) = send(&r, post("/parent/login", &child, &format!("code={CHILD}"))).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _, _) = send(&r, post("/parent/verser", &child, "kind=cadeau&amount=100")).await;
    assert_eq!(st, StatusCode::SEE_OTHER);

    // Le code parent ouvre l'app et l'espace parent.
    let parent = login(&r, PARENT).await;
    assert!(parent.contains(auth::PARENT_COOKIE));
    assert_eq!(send(&r, get("/parent", &parent)).await.0, StatusCode::OK);
}

#[tokio::test]
async fn repeated_wrong_codes_block_the_address() {
    let r = router(state(true, "2027-01-04"));
    for _ in 0..auth::MAX_FAILURES {
        let (st, _, _) = send(&r, post("/login", "", "code=0000")).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let (st, h, body) = send(&r, post("/login", "", &format!("code={CHILD}"))).await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
    assert!(h.get(header::SET_COOKIE).is_none());
    assert!(body.contains("Trop d"));
}

#[tokio::test]
async fn a_child_saves_spends_and_reaches_a_goal() {
    let st = state(false, "2027-01-04");
    let r = router(st.clone());
    send(&r, post("/parent/partager", "", "on=1")).await;
    // Le parent verse un cadeau de 20 € et règle les intérêts.
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=20&label=Mamie")).await;
    let (_, h, _) = send(&r, post("/parent/reglages", "", "name=L%C3%A9a&allowance=5&day=6&interest=2")).await;
    assert_eq!(location(&h), "/parent?m=reglages");
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(home.contains("Bonjour Léa") && home.contains("20 €") && home.contains("à ranger"));

    // Elle range ses 20 € : la répartition conseillée est proposée, elle la change.
    let (_, _, page) = send(&r, get("/ranger", "")).await;
    assert!(page.contains("value=\"10\"") && page.contains("value=\"8\"") && page.contains("value=\"2\""));
    let (_, h, _) = send(&r, post("/ranger", "", "depenser=10&epargner=15&partager=0")).await;
    assert_eq!(location(&h), "/ranger?m=trop");
    let (_, h, _) = send(&r, post("/ranger", "", "depenser=5&epargner=15&partager=")).await;
    assert_eq!(location(&h), "/?m=range");
    assert_eq!(db::pots(&st.conn()).unwrap(), [0, 500, 1500, 0]);

    // Dépense trop grosse refusée, besoin ou envie obligatoire, puis dépense normale.
    let (_, h, _) = send(&r, post("/depense", "", "amount=6&label=Jeu&tag=envie")).await;
    assert_eq!(location(&h), "/depense?m=trop");
    let (_, h, _) = send(&r, post("/depense", "", "amount=2&label=Jeu")).await;
    assert_eq!(location(&h), "/depense?m=tag");
    send(&r, post("/depense", "", "amount=2%2C50&label=Bonbons&pot=depenser&tag=envie")).await;

    // Objectif : 15 €, on y met 15 €, on l'achète.
    let (_, h, _) = send(&r, post("/objectifs", "", "name=Livre&icon=%F0%9F%93%9A&target=15")).await;
    assert_eq!(location(&h), "/objectifs?m=objectif");
    let (_, h, _) = send(&r, post("/objectifs/1/epargne", "", "amount=18")).await;
    assert_eq!(location(&h), "/objectifs?m=trop", "15 € seulement dans le pot Épargner");
    send(&r, post("/objectifs/1/epargne", "", "amount=15")).await;
    let (_, _, page) = send(&r, get("/objectifs", "")).await;
    assert!(page.contains("Je l&#39;ai acheté") || page.contains("Je l'ai acheté"));
    let (_, h, _) = send(&r, post("/objectifs/1/achete", "", "")).await;
    assert_eq!(location(&h), "/objectifs?m=achete");
    let (_, _, page) = send(&r, get("/objectifs", "")).await;
    assert!(page.contains("Objectifs réussis"));
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(home.contains("2,50 €"), "il reste 20 - 2,50 - 15 = 2,50 €");

    let (_, _, hist) = send(&r, get("/historique", "")).await;
    assert!(hist.contains("Bonbons") && hist.contains("-2,50 €") && hist.contains("Mamie") && hist.contains("✨ envie"));
}

#[tokio::test]
async fn lessons_unlock_and_quiz() {
    let r = router(state(false, "2027-01-04"));
    let (_, _, list) = send(&r, get("/lecons", "")).await;
    assert!(list.contains("3 nouvelles leçons chaque jour") && list.contains("demain"));
    assert_eq!(send(&r, get("/lecons/3", "")).await.0, StatusCode::OK, "3 leçons dès le premier jour");
    // Le parent passe à une leçon par jour pour la suite du test.
    send(&r, post("/parent/lecons-par-jour", "", "per_day=1")).await;
    let (_, _, list) = send(&r, get("/lecons", "")).await;
    assert!(list.contains("nouvelle") && list.contains("Une nouvelle leçon chaque jour"));
    // Leçon 2 verrouillée.
    let (st, h, _) = send(&r, get("/lecons/2", "")).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/lecons"));
    let (_, _, bad) = send(&r, post("/lecons/1", "", "q0=0&q1=0&q2=0&q3=1&q4=0")).await;
    assert!(bad.contains("Pas tout à fait"));
    let (_, _, good) = send(&r, post("/lecons/1", "", "q0=0&q1=0&q2=0&q3=1&q4=1")).await;
    assert!(good.contains("Bravo"));
    let (_, _, list) = send(&r, get("/lecons", "")).await;
    assert!(list.contains("réussie"));
    // Le parent débloque la suivante.
    send(&r, post("/parent/lecon", "", "")).await;
    assert_eq!(send(&r, get("/lecons/2", "")).await.0, StatusCode::OK);

    // Les leçons sur le risque viennent après la 4e : identifiant 13, cinquième position.
    for _ in 0..3 {
        send(&r, post("/parent/lecon", "", "")).await;
    }
    let (st, _, page) = send(&r, get("/lecons/13", "")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(page.contains("Plus on peut gagner, plus on peut perdre") && page.contains("1/5 · "));
    assert_eq!(send(&r, get("/lecons/5", "")).await.0, StatusCode::SEE_OTHER, "pas encore débloquée");
    assert_eq!(send(&r, post("/lecons/13", "", "q0=1&q1=1&q2=1&q3=0")).await.0, StatusCode::BAD_REQUEST);
    let (_, _, bad) = send(&r, post("/lecons/13", "", "q0=1&q1=1&q2=1&q3=0&q4=0")).await;
    assert!(bad.contains("Pas tout à fait… 4 sur 5 justes") && bad.contains("✅") && bad.contains("❌"));
    assert!(!bad.contains("9,60"), "pas de correction tant que tout n'est pas juste");
    let (_, _, good) = send(&r, post("/lecons/13", "", "q0=1&q1=1&q2=1&q3=0&q4=2")).await;
    assert!(good.contains("Bravo"));
    let (_, _, list) = send(&r, get("/lecons", "")).await;
    assert!(list.contains("href=\"/lecons/13\"") && list.contains("5. Investir"));
}

#[tokio::test]
async fn parent_can_correct_and_cancel() {
    let st = state(false, "2027-01-04");
    let r = router(st.clone());
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=10")).await;
    let (_, h, _) = send(&r, post("/parent/verser", "", "kind=ajustement&amount=-3&pot=a_ranger")).await;
    assert_eq!(location(&h), "/parent?m=verse");
    assert_eq!(db::wallet(&st.conn()).unwrap(), 700);
    let (_, h, _) = send(&r, post("/parent/verser", "", "kind=cadeau&amount=-3")).await;
    assert_eq!(location(&h), "/parent?m=montant", "pas de cadeau négatif");
    send(&r, post("/parent/mouvements/2/annuler", "", "")).await;
    assert_eq!(db::wallet(&st.conn()).unwrap(), 1000);
    let (_, h, _) = send(&r, post("/parent/taux", "", "mode=fixe&fixed=50")).await;
    assert_eq!(location(&h), "/parent?m=montant", "taux fixe plafonné à 20 % par an");
    let (_, h, _) = send(&r, post("/parent/taux", "", "mode=fixe&fixed=1,5&tax=31,4")).await;
    assert_eq!(location(&h), "/parent?m=reglages");
    assert_eq!(db::settings(&st.conn(), day("2027-01-04")).unwrap().net_ppm(), 15_000);
    let (_, _, page) = send(&r, get("/parent", "")).await;
    assert!(page.contains("<b>1,5 % par an</b>") && page.contains("value=\"fixe\" checked"), "{page}");
    send(&r, post("/parent/taux", "", "mode=bce&tax=31,4&fixed=1,5")).await;
    let (_, _, page) = send(&r, get("/parent", "")).await;
    assert!(page.contains("<b>1,89 % par an</b>") && page.contains("2,75 % au 23/12/2026"), "{page}");
    send(&r, post("/parent/partager", "", "on=1")).await;
    let (_, h, _) = send(&r, post("/parent/repartition", "", "depenser=50&epargner=40&partager=20")).await;
    assert_eq!(location(&h), "/parent?m=cent");
    send(&r, post("/parent/repartition", "", "depenser=30&epargner=60&partager=10")).await;
    assert_eq!(db::settings(&st.conn(), day("2027-01-04")).unwrap().split, [30, 60, 10]);
}

#[test]
fn both_codes_or_none() {
    assert!(auth::Auth::new(Some(cheap_hash("1234")), None).is_err());
    assert!(auth::Auth::new(Some("pas une empreinte".into()), Some(cheap_hash("x"))).is_err());
}

#[tokio::test]
async fn investing_in_a_weekly_project() {
    // Mercredi 6 janvier 2027 ; résultat du projet prudent le lundi 11.
    let st = state(false, "2027-01-06");
    let r = router(st.clone());
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=10&label=Mamie")).await;
    send(&r, post("/ranger", "", "all=epargner")).await;
    let (_, _, page) = send(&r, get("/investir", "")).await;
    assert!(page.contains("Les projets de la semaine") && page.contains("Notre projet"));
    assert!(page.contains("Une estimation n'est pas une promesse"));
    assert_eq!(page.matches("action=\"/investir/projets/").count(), 4);
    assert!(page.contains("Très prudent") && page.contains("Ta mise est protégée"));
    assert!(page.contains("Cette semaine, mise au moins 1 €"), "mise obligatoire par défaut");
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(home.contains("Miser au moins 1 € sur un projet"));

    let (_, h, _) = send(&r, post("/investir/projets/0", "", "amount=20")).await;
    assert_eq!(location(&h), "/investir?m=trop");
    let (_, h, _) = send(&r, post("/investir/projets/0", "", "amount=4")).await;
    assert_eq!(location(&h), "/investir?m=mise");
    let (_, h, _) = send(&r, post("/investir/projets/0", "", "amount=1")).await;
    assert_eq!(location(&h), "/investir?m=deja");
    let (st_code, _, _) = send(&r, post("/investir/projets/7", "", "amount=1")).await;
    assert_eq!(st_code, StatusCode::BAD_REQUEST);
    assert_eq!(db::wallet(&st.conn()).unwrap(), 600);
    let (_, _, page) = send(&r, get("/investir", "")).await;
    assert!(page.contains("Tu as misé <b>4 €</b>") && !page.contains("Cette semaine, mise au moins"));
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(!home.contains("Miser au moins"));

    // Le parent règle le minimum à 2,50 €, puis le retire.
    send(&r, post("/parent/investir", "", "on=1&bet_min=2,50")).await;
    assert_eq!(db::settings(&st.conn(), st.today()).unwrap().bet_min, 250);
    let (_, h, _) = send(&r, post("/parent/investir", "", "on=1&bet_min=abc")).await;
    assert_eq!(location(&h), "/parent?m=montant");
    send(&r, post("/parent/investir", "", "on=1&bet_min=0")).await;
    assert_eq!(db::settings(&st.conn(), st.today()).unwrap().bet_min, 0);

    // Le parent ferme l'onglet : plus de mise possible.
    send(&r, post("/parent/investir", "", "")).await;
    let (_, _, page) = send(&r, get("/investir", "")).await;
    assert!(page.contains("fermé"));
    let (_, h, _) = send(&r, post("/investir/projets/1", "", "amount=1")).await;
    assert_eq!(location(&h), "/investir");
}

#[tokio::test]
async fn rockets_buy_and_sell() {
    let st = state(false, "2027-01-04");
    let r = router(st.clone());
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=10")).await;
    send(&r, post("/ranger", "", "all=epargner")).await;
    let (_, _, page) = send(&r, get("/investir", "")).await;
    assert_eq!(page.matches("<svg class=\"chart\"").count(), 3);
    assert!(page.contains("la moitié, voire plus") && page.contains("ne mets pas tout dans la même fusée"));

    let (_, h, _) = send(&r, post("/investir/fusees/0/acheter", "", "amount=11")).await;
    assert_eq!(location(&h), "/investir?m=trop#fusee0");
    let (_, h, _) = send(&r, post("/investir/fusees/0/acheter", "", "amount=6")).await;
    assert_eq!(location(&h), "/investir?m=investi#fusee0");
    let (_, _, page) = send(&r, get("/investir", "")).await;
    assert!(page.contains("J&#39;ai mis") || page.contains("J'ai mis"));
    let (_, h, _) = send(&r, post("/investir/fusees/0/recuperer", "", "amount=7")).await;
    assert_eq!(location(&h), "/investir?m=pasautant#fusee0");
    let (_, h, _) = send(&r, post("/investir/fusees/0/recuperer", "", "all=1")).await;
    assert_eq!(location(&h), "/investir?m=recupere#fusee0");
    assert_eq!(db::pot(&st.conn(), db::Pot::Epargner).unwrap(), 1000, "même jour, même prix");
    let (_, _, hist) = send(&r, get("/historique", "")).await;
    assert!(hist.contains("Investi dans une fusée") && hist.contains("🐢 Tortue"));

    // Le total de l'accueil compte les placements.
    send(&r, post("/investir/fusees/1/acheter", "", "amount=3")).await;
    send(&r, post("/investir/projets/0", "", "amount=2")).await;
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(home.contains("En tout : <b>10 €</b>") && home.contains("placements 5 €"), "{home}");
}

#[tokio::test]
async fn future_machine() {
    let r = router(state(false, "2027-01-04"));
    let (_, _, page) = send(&r, get("/futur", "")).await;
    assert!(page.contains("tu auras"), "{page}");
    assert!(page.contains("<b>2 €</b>") && page.contains("<b>1 an</b>") && page.contains("105,07 €"));
    assert_eq!(page.matches("class=\"put\"").count(), 6);
    let (_, _, page) = send(&r, get("/futur?semaine=99999&mois=0", "")).await;
    assert!(page.contains("<b>10 €</b>") && page.contains("<b>1 mois</b>"));
    assert!(!page.contains("Aujourd&#39;hui") && !page.contains("Aujourd'hui"));

    // Avec 15 € dans Épargner et 5 € d'argent de poche (50 % à épargner = 2,50 €) :
    // la simulation part de son épargne, et « rien ajouté » reste possible.
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=15")).await;
    send(&r, post("/ranger", "", "depenser=0&epargner=15&partager=0")).await;
    send(&r, post("/parent/reglages", "", "name=L%C3%A9a&allowance=5&day=6&interest=2")).await;
    let (_, _, page) = send(&r, get("/futur", "")).await;
    assert!(page.contains("<b>15 €</b> d") && page.contains("<b>2,50 €</b> de côté"), "{page}");
    let (_, _, page) = send(&r, get("/futur?semaine=0&mois=12", "")).await;
    assert!(page.contains("n&#39;y touches pas") || page.contains("n'y touches pas"), "{page}");
    assert!(page.contains("15,29 €") && page.contains("1,89 % par an"), "15 € × (1 + 1,8865 % / 12)^12 : {page}");
}

#[tokio::test]
async fn login_page_has_a_visible_enter_button_and_a_full_keyboard() {
    let r = router(state(true, "2027-01-04"));
    let child = login(&r, CHILD).await;
    for path in ["/login", "/parent/login"] {
        let (_, _, page) = send(&r, get(path, if path == "/login" { "" } else { &child })).await;
        assert!(page.contains(r#"<button class="btn btn-primary btn-big" type="submit">Entrer</button>"#), "{path}");
        assert!(page.contains("name=\"code\"") && page.contains("enterkeyhint=\"go\""), "{path}");
        // Le code parent peut contenir des lettres : pas de clavier uniquement numérique.
        assert!(!page.contains("inputmode=\"numeric\""), "{path}");
    }
}

#[tokio::test]
async fn an_expired_parent_session_says_nothing_was_saved() {
    let st = state(true, "2026-12-18"); // un vendredi
    let r = router(st.clone());
    let child = login(&r, CHILD).await;
    // Formulaire de versement envoyé sans session parent (expirée) : pas enregistré, et on le dit.
    let (_, h, _) = send(&r, post("/parent/verser", &child, "kind=cadeau&amount=10")).await;
    assert_eq!(location(&h), "/parent/login?expire=1");
    let (_, _, page) = send(&r, get("/parent/login?expire=1", &child)).await;
    assert!(page.contains("rien n&#39;a été enregistré"));
    assert_eq!(db::pots(&st.conn()).unwrap(), [0, 0, 0, 0]);

    // Avec le code parent, le versement passe et arrive « à ranger ».
    let parent = login(&r, PARENT).await;
    let (_, h, _) = send(&r, post("/parent/verser", &parent, "kind=cadeau&amount=10%2C50&label=Test")).await;
    assert_eq!(location(&h), "/parent?m=verse");
    assert_eq!(db::pots(&st.conn()).unwrap(), [1050, 0, 0, 0]);
    let (_, _, page) = send(&r, get("/parent?m=verse", &parent)).await;
    assert!(page.contains("Versement enregistré"));

    // L'argent de poche n'est versé que le jour choisi : la page le dit.
    send(&r, post("/parent/reglages", &parent, "name=R&allowance=1&day=6&interest=2")).await;
    let (_, _, page) = send(&r, get("/parent", &parent)).await;
    assert!(page.contains("Prochain versement automatique : samedi 19/12/2026 (1 €)"), "{page}");
}

#[tokio::test]
async fn lessons_per_day_needs_the_parent_and_a_valid_number() {
    let st = state(true, "2026-12-18");
    let r = router(st.clone());
    let child = login(&r, CHILD).await;
    let (_, h, _) = send(&r, post("/parent/lecons-par-jour", &child, "per_day=15")).await;
    assert_eq!(location(&h), "/parent/login?expire=1", "pas sans le code parent");
    let parent = login(&r, PARENT).await;
    for bad in ["0", "16", "abc", "3%3Bdrop"] {
        let (_, h, _) = send(&r, post("/parent/lecons-par-jour", &parent, &format!("per_day={bad}"))).await;
        assert_eq!(location(&h), "/parent?m=parjour", "{bad}");
    }
    assert_eq!(db::settings(&st.conn(), day("2026-12-18")).unwrap().lessons_per_day, 3);
    send(&r, post("/parent/lecons-par-jour", &parent, "per_day=5")).await;
    assert_eq!(db::settings(&st.conn(), day("2026-12-18")).unwrap().lessons_per_day, 5);
}

#[tokio::test]
async fn share_pot_closed_by_default_and_reopenable() {
    let st = state(false, "2027-01-04");
    let r = router(st.clone());
    // Fermé : deux pots, rien à ranger dans Partager, la dépense va dans Dépenser.
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=10")).await;
    let (_, _, page) = send(&r, get("/ranger", "")).await;
    assert!(!page.contains("name=\"partager\"") && !page.contains("💝"), "{page}");
    send(&r, post("/ranger", "", "depenser=5&epargner=3&partager=2")).await;
    assert_eq!(db::pots(&st.conn()).unwrap(), [200, 500, 300, 0], "les 2 € de Partager restent à ranger");
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(home.contains("class=\"pots two\"") && !home.contains("Partager"));
    let (_, _, page) = send(&r, get("/depense", "")).await;
    assert!(!page.contains("value=\"partager\""));
    send(&r, post("/depense", "", "amount=1&label=Bonbons&tag=envie&pot=partager")).await;
    assert_eq!(db::pots(&st.conn()).unwrap()[1], 400);

    // Rouvert par le parent : trois pots ; refermé : ce qu'il contient passe dans Épargner.
    send(&r, post("/parent/partager", "", "on=1")).await;
    send(&r, post("/ranger", "", "depenser=0&epargner=0&partager=2")).await;
    assert_eq!(db::pots(&st.conn()).unwrap(), [0, 400, 300, 200]);
    let (_, _, home) = send(&r, get("/", "")).await;
    assert!(home.contains("Partager") && !home.contains("pots two"));
    send(&r, post("/parent/partager", "", "")).await;
    assert_eq!(db::pots(&st.conn()).unwrap(), [0, 400, 500, 0]);
    let (_, _, hist) = send(&r, get("/historique", "")).await;
    assert!(hist.contains("Venu du pot Partager"), "{hist}");
}

#[tokio::test]
async fn child_sets_up_a_savings_plan() {
    let st = state(false, "2027-01-09"); // un samedi
    let r = router(st.clone());
    send(&r, post("/parent/taux", "", "mode=fixe&fixed=0")).await;
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=10")).await;
    send(&r, post("/objectifs", "", "name=V%C3%A9lo&icon=%F0%9F%9A%B2&target=50")).await;
    let (_, _, page) = send(&r, get("/objectifs", "")).await;
    assert!(page.contains("Mes plans d&#39;épargne") || page.contains("Mes plans d'épargne"));
    assert!(page.contains("<option value=\"1\">🚲 Vélo</option>"), "{page}");
    // 2 € chaque samedi pour le vélo : c'est aujourd'hui, le premier virement est fait.
    let (_, h, _) = send(&r, post("/plans", "", "amount=2&day=6&target=1")).await;
    assert_eq!(location(&h), "/objectifs?m=plan");
    let (_, _, page) = send(&r, get("/objectifs", "")).await;
    assert!(page.contains("<b>2 €</b> chaque samedi → 🚲 Vélo") && page.contains("1 fois déjà"), "{page}");
    assert!(page.contains("2 € sur 50 €") || page.contains("2 € <small>sur 50 €"), "{page}");
    assert!(page.contains("environ 24 semaines avec ton plan d&#39;épargne") || page.contains("environ 24 semaines avec ton plan d'épargne"), "{page}");
    // La machine à futur prend les plans comme montant par semaine.
    let (_, _, fut) = send(&r, get("/futur", "")).await;
    assert!(fut.contains("<b>2 €</b> de côté"), "{fut}");
    // Montant invalide, jour invalide, objectif inconnu : refusés.
    for form in ["amount=0&day=6", "amount=2&day=9", "amount=2&day=6&target=42", "amount=500&day=6"] {
        let (_, h, _) = send(&r, post("/plans", "", form)).await;
        assert_eq!(location(&h), "/objectifs?m=montant", "{form}");
    }
    // Arrêter le plan.
    let (_, h, _) = send(&r, post("/plans/1/arreter", "", "")).await;
    assert_eq!(location(&h), "/objectifs?m=planstop");
    assert!(db::plans(&st.conn()).unwrap().is_empty());
}

#[tokio::test]
async fn child_edits_and_deletes_a_goal() {
    let st = state(false, "2027-01-04");
    let r = router(st.clone());
    send(&r, post("/parent/verser", "", "kind=cadeau&amount=10")).await;
    send(&r, post("/ranger", "", "all=epargner")).await;
    send(&r, post("/objectifs", "", "name=V%C3%A9lo&icon=%F0%9F%9A%B2&target=50")).await;
    send(&r, post("/objectifs/1/epargne", "", "amount=6")).await;
    let (_, _, page) = send(&r, get("/objectifs", "")).await;
    assert!(page.contains("Modifier l&#39;objectif") || page.contains("Modifier l'objectif"));
    assert!(page.contains("value=\"Vélo\"") && page.contains("<option value=\"🚲\" selected>"), "{page}");

    // Nouveau nom, nouvelle image, prix plus bas : l'argent déjà mis reste.
    let (_, h, _) = send(&r, post("/objectifs/1/modifier", "", "name=Rollers&icon=%F0%9F%91%9F&target=5")).await;
    assert_eq!(location(&h), "/objectifs?m=modifie");
    let g = db::goal(&st.conn(), 1).unwrap().unwrap();
    assert_eq!((g.name.as_str(), g.icon.as_str(), g.target, g.saved), ("Rollers", "👟", 500, 600));
    let (_, _, page) = send(&r, get("/objectifs", "")).await;
    assert!(page.contains("Je l&#39;ai acheté") || page.contains("Je l'ai acheté"), "objectif atteint avec le nouveau prix");
    // Acheté à 5 € avec 6 € mis : seul le prix part, 1 € revient dans le pot Épargner.
    send(&r, post("/objectifs", "", "name=Livre&target=5")).await;
    send(&r, post("/objectifs/2/epargne", "", "amount=4")).await;
    send(&r, post("/objectifs/2/modifier", "", "name=Livre&target=3")).await;
    send(&r, post("/objectifs/2/achete", "", "")).await;
    assert_eq!(db::pot(&st.conn(), db::Pot::Epargner).unwrap(), 100);

    // Champs invalides refusés, image inconnue ignorée.
    let (_, h, _) = send(&r, post("/objectifs/1/modifier", "", "name=&target=5")).await;
    assert_eq!(location(&h), "/objectifs?m=nom");
    let (_, h, _) = send(&r, post("/objectifs/1/modifier", "", "name=Rollers&target=0")).await;
    assert_eq!(location(&h), "/objectifs?m=montant");
    send(&r, post("/objectifs/1/modifier", "", "name=Rollers&icon=x&target=40")).await;
    assert_eq!(db::goal(&st.conn(), 1).unwrap().unwrap().icon, "👟");

    // Supprimer : l'argent revient dans le pot Épargner.
    let (_, h, _) = send(&r, post("/objectifs/1/abandon", "", "")).await;
    assert_eq!(location(&h), "/objectifs?m=abandon");
    assert_eq!(db::pot(&st.conn(), db::Pot::Epargner).unwrap(), 700, "6 € reviennent ; 3 € dépensés pour le livre");
    let (st2, _, _) = send(&r, post("/objectifs/1/modifier", "", "name=X&target=5")).await;
    assert_eq!(st2, StatusCode::NOT_FOUND, "un objectif supprimé ne se modifie plus");
}

#[tokio::test]
async fn pages_link_assets_by_content_hash() {
    let r = router(state(false, "2027-01-04"));
    let (_, _, page) = send(&r, get("/", "")).await;
    let v = crate::views::assets_version();
    assert_eq!(v.len(), 16);
    assert!(page.contains(&format!("/static/app.css?v={v}")) && page.contains(&format!("/static/app.js?v={v}")));
}

#[tokio::test]
async fn logout_closes_the_app_and_parent_sessions() {
    let r = router(state(true, "2027-01-04"));
    let both = login(&r, PARENT).await;
    let (_, _, home) = send(&r, get("/", &both)).await;
    assert!(home.contains("action=\"/deconnexion\"") && home.contains("Se déconnecter"));
    let (st, h, _) = send(&r, post("/deconnexion", &both, "")).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/login"));
    let cleared: Vec<_> = h.get_all(header::SET_COOKIE).iter().map(|v| v.to_str().unwrap().to_string()).collect();
    assert_eq!(cleared.len(), 2);
    assert!(cleared.iter().all(|c| c.contains("Max-Age=0")), "{cleared:?}");
    // Les anciens jetons ne marchent plus, même renvoyés tels quels.
    let (st, h, _) = send(&r, get("/", &both)).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/login"));
    let (st, h, _) = send(&r, get("/parent", &both)).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    assert!(location(&h).contains("login"));
}

#[tokio::test]
async fn lesson_quiz_tries_are_limited_per_day() {
    let st = state(false, "2027-01-04");
    let r = router(st.clone());
    let wrong = "q0=0&q1=0&q2=0&q3=1&q4=0";
    let right = "q0=0&q1=0&q2=0&q3=1&q4=1";
    let (_, _, page) = send(&r, get("/lecons/1", "")).await;
    assert!(page.contains("Il te reste <b>3 essais</b> aujourd'hui"), "{page}");
    let (_, _, bad) = send(&r, post("/lecons/1", "", wrong)).await;
    assert!(bad.contains("Pas tout à fait") && bad.contains("Il te reste <b>2 essais</b>"));
    send(&r, post("/lecons/1", "", wrong)).await;
    let (_, _, last) = send(&r, post("/lecons/1", "", wrong)).await;
    assert!(last.contains("C'était ton dernier essai pour aujourd'hui") && !last.contains("Réessayer"));
    // Limite atteinte : plus de quiz, et même une bonne réponse n'est pas comptée.
    let (_, _, page) = send(&r, get("/lecons/1", "")).await;
    assert!(page.contains("Reviens demain") && !page.contains("<form method=\"post\" action=\"/lecons/1\""));
    let (_, _, late) = send(&r, post("/lecons/1", "", right)).await;
    assert!(late.contains("Reviens demain") && !late.contains("Bravo"));
    assert!(db::lessons_done(&st.conn()).unwrap().iter().all(|(_, ok)| !ok));
    // Une autre leçon a ses propres essais.
    let (_, _, other) = send(&r, get("/lecons/2", "")).await;
    assert!(other.contains("Il te reste <b>3 essais</b>"));
    // Leçon réussie : on peut la refaire sans limite.
    let (_, _, good) = send(&r, post("/lecons/2", "", "q0=1&q1=2&q2=1&q3=2&q4=2")).await;
    assert!(good.contains("Bravo"), "{good}");
    for _ in 0..5 {
        let (_, _, again) = send(&r, post("/lecons/2", "", "q0=0&q1=0&q2=0&q3=0&q4=0")).await;
        assert!(again.contains("Pas tout à fait") && !again.contains("essai"));
    }
    let (_, _, page) = send(&r, get("/lecons/2", "")).await;
    assert!(page.contains("<form method=\"post\" action=\"/lecons/2\"") && !page.contains("Il te reste"));
}

#[tokio::test]
async fn parent_sets_tries_and_resets_lessons() {
    let st = state(true, "2027-01-04");
    let r = router(st.clone());
    let child = login(&r, CHILD).await;
    let (_, h, _) = send(&r, post("/parent/essais-par-jour", &child, "tries=10")).await;
    assert_eq!(location(&h), "/parent/login?expire=1", "pas sans le code parent");
    let (_, h, _) = send(&r, post("/parent/lecons/reinitialiser", &child, "sure=1")).await;
    assert_eq!(location(&h), "/parent/login?expire=1", "pas sans le code parent");
    let parent = login(&r, PARENT).await;
    for bad in ["0", "11", "abc"] {
        let (_, h, _) = send(&r, post("/parent/essais-par-jour", &parent, &format!("tries={bad}"))).await;
        assert_eq!(location(&h), "/parent?m=essais", "{bad}");
    }
    send(&r, post("/parent/essais-par-jour", &parent, "tries=1")).await;
    send(&r, post("/lecons/1", &child, "q0=0&q1=0&q2=0&q3=1&q4=0")).await;
    let (_, _, page) = send(&r, get("/lecons/1", &child)).await;
    assert!(page.contains("Reviens demain"), "1 essai par jour");
    send(&r, post("/lecons/2", &child, "q0=1&q1=2&q2=1&q3=2&q4=2")).await;
    assert_eq!(db::lessons_done(&st.conn()).unwrap().len(), 2);
    // Sans la case cochée, rien ne bouge.
    let (_, h, _) = send(&r, post("/parent/lecons/reinitialiser", &parent, "")).await;
    assert_eq!(location(&h), "/parent?m=reinitconfirm");
    assert_eq!(db::lessons_done(&st.conn()).unwrap().len(), 2);
    let (_, h, _) = send(&r, post("/parent/lecons/reinitialiser", &parent, "sure=1")).await;
    assert_eq!(location(&h), "/parent?m=reinit");
    assert!(db::lessons_done(&st.conn()).unwrap().is_empty());
    let (_, _, page) = send(&r, get("/lecons/1", &child)).await;
    assert!(page.contains("Il te reste <b>1 essai</b>"), "les essais du jour repartent aussi");
}

#[tokio::test]
async fn identifiers_go_with_their_code() {
    let a = auth::Auth::new(Some(cheap_hash(CHILD)), Some(cheap_hash(PARENT)))
        .unwrap()
        .with_ids(Some("Raphaëlle".into()), Some(" Papa ".into()))
        .unwrap();
    let r = router(Arc::new(AppState { db: Mutex::new(db::open(":memory:").unwrap()), auth: a, today: Some(day("2027-01-04")) }));
    let (_, _, page) = send(&r, get("/login", "")).await;
    assert!(page.contains("Ton identifiant") && page.contains("autocomplete=\"username\""));

    // Bon code, mauvais identifiant (ou celui de l'autre rôle) : refusé.
    for form in [format!("id=inconnu&code={CHILD}"), format!("id=papa&code={CHILD}"), format!("code={CHILD}")] {
        let (st, _, body) = send(&r, post("/login", "", &form)).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED, "{form}");
        assert!(body.contains("Identifiant ou code incorrect"));
    }
    // Majuscules, accents et espaces ne comptent pas.
    let (st, h, _) = send(&r, post("/login", "", &format!("id=RAPHAELLE&code={CHILD}"))).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/"));
    let child = h.get(header::SET_COOKIE).unwrap().to_str().unwrap().split(';').next().unwrap().to_string();
    let (st, h, _) = send(&r, post("/login", "", &format!("id=papa&code={PARENT}"))).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/"));
    assert_eq!(h.get_all(header::SET_COOKIE).iter().count(), 2, "le parent ouvre aussi l'espace parent");

    // Espace parent : seulement l'identifiant et le code du parent.
    let (_, _, page) = send(&r, get("/parent/login", &child)).await;
    assert!(page.contains("Ton identifiant"));
    let (st, _, _) = send(&r, post("/parent/login", &child, &format!("id=raphaelle&code={PARENT}"))).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, h, _) = send(&r, post("/parent/login", &child, &format!("id=Papa&code={PARENT}"))).await;
    assert_eq!((st, location(&h)), (StatusCode::SEE_OTHER, "/parent"));

    // Configuration incomplète ou incohérente : refusée au démarrage.
    let codes = || auth::Auth::new(Some(cheap_hash(CHILD)), Some(cheap_hash(PARENT))).unwrap();
    assert!(codes().with_ids(Some("a".into()), None).is_err());
    assert!(codes().with_ids(Some("Léa".into()), Some("lea".into())).is_err());
    assert!(auth::Auth::new(None, None).unwrap().with_ids(Some("a".into()), Some("b".into())).is_err());
    assert!(!codes().with_ids(None, None).unwrap().needs_id());
}
