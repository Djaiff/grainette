# Grainette 🌱

Une app pour apprendre à gérer son argent, pensée pour une enfant de 10 ans et pour le
téléphone : une tirelire, des objectifs d'épargne qui font pousser une plante, et une
petites leçons chaque jour avec un quiz.

## Ce que fait l'enfant

- **Pots** : l'argent reçu arrive « à ranger » ; elle le répartit entre Dépenser et
  Épargner (répartition conseillée par le parent, modifiable, aperçu en direct), ou met
  tout dans un seul pot. Le parent peut ouvrir un troisième pot, Partager (cadeaux, dons) ;
  il est fermé par défaut. Chaque dépense est notée « besoin » ou « envie ».
- **Objectifs** : choisit ce qu'elle veut (un vélo, un livre…), y met de l'argent du pot
  Épargner, voit la jauge monter et le nombre de semaines restantes. Sa plante grandit et
  fleurit quand l'objectif est atteint. Le pot Épargner et les objectifs rapportent des
  **intérêts** : par défaut le taux de dépôt de la BCE net de la flat tax (2,75 % − 31,4 %
  = 1,89 % par an en décembre 2026), un douzième versé le 1er de chaque mois.
- **Plans d'épargne** : chaque semaine, le jour choisi, un montant passe tout seul vers
  le pot Épargner ou un objectif (pris dans « à ranger », puis dans Dépenser ; semaine
  manquée s'il n'y a pas assez). Elle les crée et les arrête depuis Objectifs ; les
  semaines restantes et la machine à futur en tiennent compte.
- **Machine à futur** : part de son épargne actuelle (pot Épargner et objectifs) et montre,
  mois après mois jusqu'à 3 ans, ce qu'elle aura en ajoutant X € par semaine (ou rien), avec
  la part offerte par les intérêts (barres bleu / doré).
- **Investir** (argent fictif, tiré côté serveur, impossible à rejouer) :
  - chaque lundi, trois entreprises inventées (prudente, équilibrée, audacieuse) présentent
    un projet avec gain estimé, perte possible et chances sur 10. Une mise par projet,
    prise sur le pot Épargner, bloquée 1 à 3 semaines ; puis le résultat, l'histoire de
    l'entreprise et « Ce qu'on retient » ;
  - trois fusées (Tortue, Comète, Supernova) dont le prix change chaque jour, avec leur
    courbe sur 30 jours, « J'ai mis / Ça vaut / Résultat », achat et revente.
  Les risques et les pertes possibles sont toujours affichés avant de miser.
- **Leçons** : 22 leçons courtes en parcours (les bases, investir et risquer, bien acheter,
  faire grandir son argent, éviter les pièges, l'argent dans le monde, puis un niveau 2 :
  prix caché d'un choix, moyens de paiement, garder une trace, arnaques, monnaies,
  impôts, imprévus et assurance), trois nouvelles chaque jour (réglable). Chaque leçon a
  une chose à essayer et cinq questions à quatre choix, souvent des calculs en plusieurs
  étapes. Les réponses sont mélangées à chaque essai, il faut tout juste pour réussir,
  et la correction des erreurs n'est donnée qu'une fois la leçon réussie. Parcours inspiré
  d'EDUCFI (Banque de France), du cadre 3-11 ans de Young Money et des repères du
  Financial Educators Council.
- **Historique** de tous les mouvements, avec le pot et « besoin / envie ».

## Ce que fait le parent (🔒, code parent)

- Verser un cadeau ou de l'argent de poche en plus (il arrive « à ranger »), ou corriger
  un pot (montant négatif possible).
- Régler le prénom, l'argent de poche hebdomadaire (versé automatiquement le jour choisi)
  et la répartition conseillée entre les pots.
- Choisir le taux d'intérêt : celui de la BCE moins les impôts (31,4 % par défaut,
  modifiable), relu chaque jour sur l'API publique de la BCE
  (`data-api.ecb.europa.eu`, seule connexion sortante de l'app ; sans réseau, le dernier
  taux connu reste utilisé), ou un taux fixe annuel.
- Ouvrir ou fermer le pot Partager (fermé : son contenu passe dans Épargner) et l'onglet Investir. Les gains et les pertes comptent dans sa tirelire :
  si elle gagne, au parent d'honorer la différence en vrai argent.
- Choisir combien de leçons se débloquent chaque jour (1 à 15, 3 par défaut), débloquer la leçon suivante sans attendre, annuler un mouvement saisi par erreur (refusé
  s'il ferait passer un pot sous zéro).

L'espace parent se referme seul après 30 minutes. Cinq codes faux bloquent 15 minutes.

## Démarrer

```sh
cargo run --release -- code-enfant   # copier la ligne affichée dans .env
cargo run --release -- code-parent   # idem
echo "GRAINETTE_BIND=0.0.0.0:8090" >> .env
cargo run --release                  # http://<IP du PC>:8090
```

Sans codes, l'app n'écoute que sur 127.0.0.1 (ce PC). Sur le téléphone, « Ajouter à
l'écran d'accueil » en fait une icône comme une vraie app.

Sous WSL2 en réseau « mirrored » (comme fourmi), autoriser le port 8090 dans le
pare-feu Windows, en PowerShell administrateur :

```powershell
New-NetFirewallHyperVRule -Name grainette-8090 -DisplayName "grainette 8090" -Direction Inbound -VMCreatorId '{40E0AC32-46A5-438A-A0B2-2B479E8F2E90}' -Protocol TCP -LocalPorts 8090 -Action Allow
New-NetFirewallRule -DisplayName "grainette 8090" -Direction Inbound -Protocol TCP -LocalPort 8090 -Action Allow -Profile Private
```

## Technique

Rust (Axum), SQLite, pages HTML générées par le serveur, sans dépendance externe ni
CDN. Montants en centimes. Tests : `cargo test`.
