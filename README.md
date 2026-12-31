# Grainette 🌱

## À quoi ça sert

Grainette est une app d'éducation financière pour un enfant de 8 à 12 ans. Elle remplace
la tirelire et l'enveloppe d'argent de poche par une vraie petite banque familiale, sur le
téléphone ou l'ordinateur :

- l'argent de poche arrive chaque semaine, et c'est l'enfant qui le range dans ses pots ;
- elle épargne pour des objectifs concrets, et voit sa plante pousser ;
- son épargne rapporte de vrais intérêts, payés par les parents au taux de la BCE ;
- elle apprend le risque en misant de l'argent fictif sur des projets d'entreprises
  inventées ;
- et elle suit un parcours de leçons courtes, avec des quiz.

Le but : qu'elle prenne elle-même de petites décisions d'argent, qu'elle en voie les
conséquences, et qu'elle comprenne pourquoi. Les parents gardent la main sur les réglages
dans un espace protégé par un code.

L'app tourne sur un PC de la maison et se consulte depuis le réseau local. Les données
restent dans un fichier SQLite sur ce PC.

## Comment ça marche, côté enfant

- **Accueil** : ce qu'il y a dans la tirelire (pots Dépenser et Épargner), le jardin de ses
  objectifs, la leçon du jour, le bilan du mois (reçu, dépensé, intérêts) et, s'il y a lieu,
  le rappel de la mise de la semaine.
- **Pots** : l'argent reçu arrive dans « à ranger ». Elle le répartit entre Dépenser et
  Épargner (le parent conseille une répartition, qu'elle peut changer), ou met tout dans un
  seul pot. Un troisième pot, Partager (cadeaux, dons), peut être ouvert par le parent ; il
  est fermé par défaut. Chaque dépense est notée « besoin » ou « envie ».
- **Objectifs** : elle choisit ce qu'elle veut (un livre, un vélo…), y met de l'argent du pot
  Épargner, voit la jauge monter et le nombre de semaines restantes. La plante grandit et
  fleurit quand l'objectif est atteint. À l'achat, seul le prix est dépensé ; le surplus
  revient dans Épargner. Un objectif peut être modifié ou supprimé.
- **Plans d'épargne** : chaque semaine, le jour choisi, un montant passe tout seul vers
  Épargner ou un objectif (pris dans « à ranger », puis dans Dépenser ; la semaine est
  manquée s'il n'y a pas assez). Elle les crée et les arrête depuis Objectifs.
- **Intérêts** : le pot Épargner et les objectifs rapportent des intérêts, versés le 1er de
  chaque mois (un douzième du taux annuel). Par défaut, c'est le taux de dépôt de la BCE
  moins la flat tax (31,4 %) : par exemple 2,50 % × (1 − 0,314) ≈ 1,72 % par an.
- **Machine à futur** : à partir de son épargne actuelle, elle voit ce qu'elle aura dans 1 à
  36 mois en ajoutant X € par semaine, avec la part apportée par les intérêts.
- **Investir** (argent fictif, tirages calculés par le serveur, impossibles à rejouer) :
  - chaque lundi, quatre entreprises inventées présentent un projet : très prudent (aucune
    perte possible), prudent, équilibré et audacieux. Pour chacun : gain estimé, perte
    possible et chances sur 10. Une mise par projet, prise dans Épargner et bloquée 1 à
    3 semaines, puis le résultat et « Ce qu'on retient » ;
  - **mise obligatoire** (réglable par le parent, 1 € par défaut) : chaque semaine, elle doit
    miser au moins ce montant sur le projet de son choix. Un rappel s'affiche tant que ce
    n'est pas fait. Si la semaine se termine sans mise, Grainette place le minimum (ou ce
    qui reste dans Épargner, si c'est moins) sur le projet très prudent, daté du dimanche ;
  - trois fusées (Tortue, Comète, Supernova) dont le prix change chaque jour, avec leur
    courbe sur 30 jours, à acheter et revendre.

  Les gains et les pertes comptent dans sa tirelire : si elle gagne, les parents honorent la
  différence en vrai argent.
- **Leçons** : 22 leçons courtes en parcours (les bases, investir et risquer, bien acheter,
  faire grandir son argent, éviter les pièges, l'argent dans le monde, puis un niveau 2 :
  prix caché d'un choix, moyens de paiement, garder une trace, arnaques, monnaies, impôts,
  imprévus et assurance). Trois nouvelles se débloquent chaque jour (réglable), et celles
  qu'elle n'a pas faites s'accumulent. Chaque leçon a une chose à essayer et cinq questions
  à quatre choix, souvent des calculs en plusieurs étapes. Les réponses sont mélangées à
  chaque affichage ; il faut tout juste pour réussir, et la bonne réponse n'est jamais
  donnée après une erreur. Une leçon pas encore réussie permet **3 essais par jour**
  (réglable) ; ensuite, « Reviens demain ». Une leçon réussie se refait sans limite. Les
  sources du parcours (EDUCFI de la Banque de France, cadre 3-11 ans de Young Money,
  repères du Financial Educators Council) sont affichées en bas de la page Leçons.
- **Historique** de tous les mouvements, avec le pot et « besoin / envie ».
- **Se déconnecter** : le bouton 🚪 en haut ferme la session de l'app et celle du parent.

L'interface s'adapte à la taille de l'écran : une colonne sur le téléphone, et sur un grand
écran un menu sur le côté avec le contenu en colonnes, sans défilement horizontal. Thème
clair ou sombre au choix (🌗).

## Comment ça marche, côté parent (🔒, code parent)

- Verser un cadeau ou de l'argent de poche en plus (il arrive dans « à ranger »), ou corriger
  un pot (montant négatif possible).
- Régler le prénom, l'argent de poche hebdomadaire (versé automatiquement le jour choisi :
  la page indique la date du prochain versement) et la répartition conseillée entre les pots.
- Choisir le taux d'intérêt : celui de la BCE moins les impôts (31,4 % par défaut,
  modifiable), relu chaque jour sur l'API publique de la BCE (`data-api.ecb.europa.eu`,
  seule connexion sortante de l'app ; sans réseau, le dernier taux connu reste utilisé), ou
  un taux fixe annuel.
- Ouvrir ou fermer le pot Partager (fermé : son contenu passe dans Épargner) et l'onglet
  Investir ; régler la mise obligatoire de la semaine (0 pour la désactiver).
- Leçons : nombre de nouvelles leçons par jour (1 à 15, 3 par défaut), nombre d'essais par
  jour pour réussir un quiz (1 à 10, 3 par défaut), débloquer la leçon suivante sans
  attendre, ou remettre tout le parcours à zéro (case à cocher ; l'argent ne bouge pas).
- Annuler un mouvement saisi par erreur (refusé s'il ferait passer un pot sous zéro).

Si des identifiants sont configurés, les écrans de connexion demandent l'identifiant puis le
code, et il faut les deux qui vont ensemble : le code parent avec l'identifiant de l'enfant
est refusé. Les majuscules, les accents et les espaces autour ne comptent pas. Que
l'identifiant ou le code soit faux, le message est le même (« Identifiant ou code
incorrect »).

L'espace parent se referme seul après 30 minutes ; une action envoyée après ce délai n'est
pas enregistrée, et la page le dit. La session de l'app dure 90 jours sur un appareil. Cinq
codes faux depuis une même adresse la bloquent 15 minutes.

## Installer et démarrer

```sh
cargo build --release
./target/release/grainette code-enfant   # demande le code et affiche une ligne à copier dans .env
./target/release/grainette code-parent   # idem pour le code parent
echo "GRAINETTE_ID_ENFANT=emma" >> .env      # identifiants (facultatifs : les deux ou aucun)
echo "GRAINETTE_ID_PARENT=papa" >> .env
echo "GRAINETTE_BIND=0.0.0.0:8090" >> .env
./target/release/grainette               # puis http://<IP du PC>:8090
```

Le fichier `.env` ne contient que des empreintes des codes (Argon2), jamais les codes
eux-mêmes ; les identifiants, eux, y sont en clair. Il n'est pas versionné ; gardez-le lisible par vous seul (`chmod 600 .env`).

Variables reconnues (dans `.env` ou l'environnement) :

| Variable | Rôle | Par défaut |
|---|---|---|
| `GRAINETTE_CODE_ENFANT` | empreinte du code de l'enfant | aucune |
| `GRAINETTE_CODE_PARENT` | empreinte du code parent | aucune |
| `GRAINETTE_ID_ENFANT` | identifiant de l'enfant (avec le suivant, ou aucun) | aucun |
| `GRAINETTE_ID_PARENT` | identifiant du parent, différent de celui de l'enfant | aucun |
| `GRAINETTE_BIND` | adresse et port d'écoute | `127.0.0.1:8090` |
| `GRAINETTE_DB` | fichier de la base SQLite | `grainette.db` |
| `GRAINETTE_ENV_FILE` | fichier de configuration à lire | `.env` |

Sans codes, l'app refuse d'écouter ailleurs que sur 127.0.0.1 (ce PC). Sur le téléphone,
« Ajouter à l'écran d'accueil » en fait une icône comme une vraie app.

Sous WSL2 en réseau « mirrored », autoriser le port 8090 dans le pare-feu Windows, en
PowerShell administrateur :

```powershell
New-NetFirewallHyperVRule -Name grainette-8090 -DisplayName "grainette 8090" -Direction Inbound -VMCreatorId '{40E0AC32-46A5-438A-A0B2-2B479E8F2E90}' -Protocol TCP -LocalPorts 8090 -Action Allow
New-NetFirewallRule -DisplayName "grainette 8090" -Direction Inbound -Protocol TCP -LocalPort 8090 -Action Allow -Profile Private
```

## Sauvegarder

Toutes les données sont dans `grainette.db` (et ses fichiers `-wal` / `-shm` quand l'app
tourne). Pour une copie fiable pendant que l'app tourne, utilisez la sauvegarde de SQLite
(`sqlite3 grainette.db ".backup copie.db"`, ou l'API `backup` de Python) plutôt qu'une simple
copie du fichier. Les bases et les copies ne sont pas versionnées (`sauvegardes/` et `*.bak`
sont ignorés par git).

## Technique

Rust (Axum), SQLite (rusqlite, mode WAL), pages HTML générées par le serveur, un peu de
JavaScript pour les aperçus. Aucun CDN : les polices (Baloo 2 et Nunito, licence OFL) sont
servies par l'app, et la feuille de style est versionnée par empreinte pour que les
navigateurs prennent toujours la dernière. Montants en centimes. Tirages déterministes
(graine de l'installation et numéro de semaine), réglés une seule fois côté serveur.
Tests : `cargo test`.
