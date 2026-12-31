# Grainette 🌱

Grainette est une app d'éducation financière pour une enfant d'environ 10 ans. Elle sert
à apprendre en pratiquant, avec son propre argent : recevoir, ranger, dépenser, épargner
pour un objectif, voir les intérêts arriver, prendre un petit risque en investissant, et
comprendre le tout grâce à de courtes leçons.

## À quoi ça sert

- **Apprendre avec de vrais chiffres.** Grainette est le carnet de comptes de l'argent
  de poche de l'enfant. Les parents versent en vrai ce que l'app indique : argent de
  poche, intérêts, gains des projets. Ce qu'elle voit à l'écran est donc ce qu'elle a
  vraiment.
- **Rendre visibles des idées abstraites.** Une plante pousse avec chaque objectif
  d'épargne. La « machine à futur » montre l'effet boule de neige des intérêts. Les
  projets d'entreprises font sentir ce qu'est un risque, sans jamais cacher les pertes
  possibles.
- **Donner un cadre, sans surveiller.** L'enfant se sert de l'app seule, sur son
  téléphone. Le parent règle le cadre (argent de poche, taux, mises, leçons) depuis un
  espace protégé par un code.
- **Rester privé.** L'app tourne sur un PC de la maison et n'est visible que sur le
  réseau local. Il n'y a ni compte, ni publicité, ni pistage. Toutes les données restent
  dans un fichier SQLite sur ce PC.

## Comment l'argent circule

1. **L'argent arrive « à ranger »** : argent de poche versé automatiquement chaque
   semaine le jour choisi, cadeau ou versement du parent.
2. **L'enfant le range** entre deux pots, 💸 Dépenser et 🐷 Épargner, avec une
   répartition conseillée par le parent et un aperçu en direct. Un troisième pot,
   💝 Partager, peut être ouvert par le parent. Il est fermé par défaut.
3. **Elle dépense** depuis le pot Dépenser, et note chaque achat comme « besoin » ou
   « envie ».
4. **Elle épargne** dans le pot Épargner ou dans un objectif. Les **plans d'épargne**
   déplacent un montant chaque semaine, tout seuls.
5. **Son épargne rapporte des intérêts**, versés le 1er de chaque mois au taux réel de la
   BCE après impôts.
6. **Elle peut investir** une partie de son pot Épargner sur des projets ou des fusées.
   Elle doit miser au moins un petit montant chaque semaine.

Tout est enregistré dans l'**historique**. Un pot ne peut jamais passer sous zéro.

## Ce que fait l'enfant

### 🏠 Accueil

- Ce qu'il y a dans la tirelire, pot par pot, et le total avec les objectifs et les
  placements.
- **Mon jardin** : une plante par objectif, qui grandit avec l'épargne et fleurit quand
  l'objectif est atteint.
- La leçon du jour, la mise de la semaine à faire, la machine à futur, et le résumé du
  mois (reçu, dépensé, intérêts).

### 🎯 Objectifs et plans d'épargne

- Elle crée un objectif précis (« un vélo à 120 € »), y met de l'argent, le modifie ou le
  supprime. Une jauge montre l'avancement et le nombre de semaines restantes.
- Quand l'objectif est atteint, elle l'achète. Si elle avait mis plus que le prix, le
  surplus retourne dans son pot Épargner.
- **Plans d'épargne** : chaque semaine, le jour choisi, un montant passe tout seul vers le
  pot Épargner ou vers un objectif. L'argent est pris dans « à ranger », puis dans
  Dépenser. S'il n'y en a pas assez, la semaine est manquée. Le plan s'arrête quand
  l'objectif est atteint.

### 🔮 Machine à futur

Elle part de son épargne actuelle (pot Épargner et objectifs en cours) et montre, mois
après mois jusqu'à 3 ans, ce qu'elle aura en ajoutant un montant chaque semaine. Une
partie des barres montre ce que les intérêts lui auront offert.

### 📈 Investir

Les tirages sont faits par le serveur à partir d'une graine propre à l'installation. Ils
sont déterministes, donc impossibles à rejouer en rechargeant la page. Les gains et les
pertes comptent dans sa tirelire. Le risque et la perte possible sont toujours affichés
avant de miser, et il n'y a aucune mécanique de casino.

- **Les projets de la semaine** : chaque lundi, quatre entreprises inventées présentent
  un projet, du moins au plus risqué. Chaque projet affiche son gain estimé, sa perte
  possible et ses chances sur 10.

  | Projet       | Gain estimé | Perte possible | Chances | Durée     |
  |--------------|-------------|----------------|---------|-----------|
  | Très prudent | 1 à 3 %     | aucune         | ~9/10   | 1 semaine |
  | Prudent      | 5 à 9 %     | jusqu'à 10 %   | ~8,5/10 | 1 semaine |
  | Équilibré    | 18 à 28 %   | jusqu'à 30 %   | ~6,5/10 | 2 semaines |
  | Audacieux    | 90 à 150 %  | jusqu'à 70 %   | ~4/10   | 3 semaines |

  Elle peut faire une mise par projet, prise sur son pot Épargner. L'argent reste bloqué
  jusqu'au résultat. Elle découvre alors l'histoire de l'entreprise et une phrase « Ce
  qu'on retient ».
- **Mise obligatoire** : chaque semaine, elle doit miser au moins un montant fixé par le
  parent (1 € par défaut) sur le projet de son choix. Un rappel s'affiche tant qu'elle ne
  l'a pas fait. Si elle n'a rien misé le dimanche soir, l'app place ce montant sur le
  projet très prudent, qui ne peut pas lui faire perdre d'argent.
- **Les fusées** : trois placements inventés (Tortue, Comète, Supernova), plus ou moins
  agités. Leur prix change chaque jour et s'affiche avec une courbe sur 30 jours. Elle
  peut acheter et revendre, et voit « J'ai mis / Ça vaut / Résultat ».

### 📚 Leçons

- 22 leçons courtes, en parcours : les bases, investir et risquer, bien acheter, faire
  grandir son argent, éviter les pièges et l'argent dans le monde. Un niveau 2 aborde le
  prix caché d'un choix, les moyens de paiement, garder une trace, les arnaques, les
  monnaies, les impôts, les imprévus et l'assurance.
- De nouvelles leçons se débloquent chaque jour, 3 par défaut, et le parent peut changer
  ce nombre.
- Chaque leçon contient quelques paragraphes, une chose à essayer dans la vraie vie et
  cinq questions à quatre choix, souvent des calculs en plusieurs étapes.
- Il faut tout juste pour réussir. L'ordre des réponses change à chaque essai. Après une
  erreur, l'app dit quelles questions sont fausses, sans donner la bonne réponse. Le
  nombre d'essais par leçon et par jour est limité.
- Le parcours s'inspire de trois programmes, cités en bas de la page Leçons :
  [EDUCFI (Banque de France)](https://www.banque-france.fr/fr/la-strategie-nationale-deducation-economique-budgetaire-et-financiere-educfi),
  le [cadre 3-11 ans de Young Money](https://themoneycharity.org.uk/media/Financial-Education-Planning-Framework-for-Primary.pdf)
  et les [repères 7-11 ans du Financial Educators Council](https://www.financialeducatorscouncil.org/3rd-5th).

### 🧾 Historique

L'historique liste tous les mouvements, avec le pot concerné et « besoin / envie » pour
les dépenses.

## Ce que fait le parent (🔒 code parent)

- **Verser** un cadeau ou de l'argent en plus, qui arrive « à ranger ». Il peut aussi
  corriger un pot, avec un montant négatif possible.
- **Annuler** un mouvement saisi par erreur. C'est refusé si cela ferait passer un pot
  sous zéro.
- **Régler** :
  - le prénom ;
  - l'argent de poche hebdomadaire et son jour de versement ;
  - la répartition conseillée entre les pots ;
  - l'ouverture du pot Partager. Une fois fermé, son contenu passe dans Épargner.
- **Choisir le taux d'intérêt** :
  - Soit le taux de dépôt de la BCE moins les impôts, ce qui est le choix par défaut.
    L'impôt retenu est la flat tax de 31,4 % (modifiable). En décembre 2026, cela donne
    2,75 % × (1 − 31,4 %) = 1,89 % par an, dont un douzième est versé chaque mois.
  - Soit un taux fixe annuel.
  - Le taux de la BCE est relu une fois par jour sur l'API publique
    `data-api.ecb.europa.eu`. C'est la seule connexion sortante de l'app. Sans réseau, le
    dernier taux connu reste utilisé.
- **Investir** : ouvrir ou fermer l'onglet, et fixer la mise obligatoire de la semaine
  (0 pour la désactiver). Si l'enfant gagne, c'est au parent de verser la différence en
  vrai argent. Si elle perd, la somme disparaît de la tirelire.
- **Leçons** : régler le nombre de leçons débloquées par jour (1 à 15) et le nombre
  d'essais par jour. Il peut aussi débloquer la leçon suivante sans attendre, ou remettre
  les leçons à zéro.

Si des identifiants sont configurés, l'écran de connexion demande l'identifiant puis le
code, et il faut les deux qui vont ensemble : le code parent avec l'identifiant de
l'enfant est refusé. Les majuscules, les accents et les espaces autour ne comptent pas.
L'espace parent se referme seul après 30 minutes. Cinq codes faux bloquent l'accès
15 minutes. Le bouton 🚪 déconnecte l'enfant et le parent.

## Le design

L'app suit le thème « jardin enchanté » :
- un ciel qui change avec l'heure (aube, jour, crépuscule, nuit) ;
- des collines ;
- des plantes qui se balancent ;
- les polices Baloo 2 et Nunito, hébergées dans l'app.

Sur téléphone, une barre d'onglets s'affiche en bas. Sur un écran large, un menu latéral
apparaît et les pages passent en colonnes, sans défilement horizontal. Sur le téléphone,
« Ajouter à l'écran d'accueil » en fait une icône comme une vraie app.

## Démarrer

```sh
cargo run --release -- code-enfant   # copier la ligne affichée dans .env
cargo run --release -- code-parent   # idem
echo "GRAINETTE_ID_ENFANT=emma" >> .env        # identifiants (facultatifs, les deux ou aucun)
echo "GRAINETTE_ID_PARENT=papa" >> .env
echo "GRAINETTE_BIND=0.0.0.0:8090" >> .env
cargo run --release                  # http://<IP du PC>:8090
```

Sans codes, l'app n'écoute que sur 127.0.0.1, c'est-à-dire seulement depuis ce PC. Autres
réglages possibles dans `.env` : `GRAINETTE_DB`, le chemin de la base, qui vaut
`grainette.db` par défaut.

Sous WSL2 en réseau « mirrored », il faut autoriser le port 8090 dans le pare-feu
Windows. En PowerShell administrateur :

```powershell
New-NetFirewallHyperVRule -Name grainette-8090 -DisplayName "grainette 8090" -Direction Inbound -VMCreatorId '{40E0AC32-46A5-438A-A0B2-2B479E8F2E90}' -Protocol TCP -LocalPorts 8090 -Action Allow
New-NetFirewallRule -DisplayName "grainette 8090" -Direction Inbound -Protocol TCP -LocalPort 8090 -Action Allow -Profile Private
```

## Technique

- **Pile** :
  - Rust, avec Axum et Tokio.
  - SQLite, intégré via rusqlite.
  - Des pages HTML générées par le serveur, avec un peu de JavaScript pour les aperçus
    en direct.
  - Aucun CDN : polices, CSS et JS sont intégrés au binaire.
- **Données** : les montants sont en centimes. Chaque mouvement est une ligne d'un
  journal (`moves`), et les soldes des pots en sont la somme. Les tâches automatiques
  (argent de poche, plans, intérêts, mise obligatoire, résultats des projets) peuvent
  être relancées sans risque de double versement. Elles tournent à chaque page et toutes
  les heures.
- **Code** (`src/`) :
  - `main.rs` : routes et tâches de fond ;
  - `db.rs` : base, réglages, pots, objectifs, plans, intérêts ;
  - `views.rs` : pages HTML ;
  - `lessons.rs` : le parcours de leçons ;
  - `projects.rs` et `rockets.rs` : les deux façons d'investir, avec `invest.rs` pour leur
    page ;
  - `rng.rs` : tirages déterministes ;
  - `ecb.rs` : taux de la BCE ;
  - `future.rs` : la machine à futur ;
  - `plant.rs` : la plante en SVG ;
  - `auth.rs` : codes et sessions.
- **Tests** : `cargo test`.
