# Grainette 🌱

Une app pour apprendre à gérer son argent, pensée pour une enfant de 10 ans et pour le
téléphone : une tirelire, des objectifs d'épargne qui font pousser une plante, et une
petite leçon par semaine avec un quiz.

## Ce que fait l'enfant

- **Tirelire** : voit son argent, note ce qu'elle dépense (« besoin ou envie ? »).
- **Objectifs** : choisit ce qu'elle veut (un vélo, un livre…), met de l'argent de côté,
  voit la jauge monter et le nombre de semaines restantes. Sa plante grandit et fleurit
  quand l'objectif est atteint. L'argent mis de côté rapporte des **intérêts** chaque mois.
- **Leçons** : 12 leçons courtes, une nouvelle chaque semaine : d'où vient l'argent,
  besoin ou envie, épargne, objectif, comparer les prix, publicité, intérêts, effet boule
  de neige, partager son argent, emprunter, argent dans les jeux et arnaques, entreprises
  et actions. Chaque leçon a une chose à essayer et une question.
- **Historique** de tous les mouvements.

## Ce que fait le parent (🔒, code parent)

- Verser un cadeau, de l'argent de poche en plus, ou corriger (montant négatif).
- Régler le prénom, l'argent de poche hebdomadaire (versé automatiquement le jour choisi)
  et le taux d'intérêt mensuel (versé le 1er du mois, sur l'argent des objectifs).
- Débloquer la leçon suivante sans attendre, annuler un mouvement saisi par erreur.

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
