# IRONWAKE — Plan de développement

> **Statut :** plan directeur — M0 livré (noyau testé, application à recompiler), M1 partiel, cœur de M3 écrit sans compilation (machine de développement trop modeste : voir § 15)
> **Version du document :** 0.6 — décembre 2026
> **Documents liés :** [`01-conception-jeu.md`](01-conception-jeu.md) · [`02-architecture-technique.md`](02-architecture-technique.md)

Ce document est la **feuille de route** d'IRONWAKE : ce qui est déjà fait (M0), ce qui vient ensuite (M1 à M6), dans quel ordre, avec quels critères d'acceptation, quels risques et quelles décisions actées.
Les estimations sont en **jours-idéaux** pour une personne (≈ 6 h de travail concentré, sans réunion ni aléas) : elles servent à comparer et prioriser, pas à promettre une date.

---

## 1. Synthèse

| Jalon | Objectif en une phrase | Estimation | Dépend de | Statut |
|---|---|---|---|---|
| **M0 — Fondations** | Un dépôt qui compile, se teste, se lance et pose toutes les frontières | — | — | **Livré** — 86 tests noyau verts ; application à recompiler (4 erreurs corrigées à la main après le dernier build, non relancé) |
| **M1 — Vertical slice consolidée** | Un entraînement libre agréable, fiable et rejouable | 3–5 j | M0 | **Partiel** : écran de chargement, rechargement à chaud et CI écrits ; run manuel, polices, tests headless et build release à faire |
| **M2 — Assets rétro intégrés** | Les armes, bras et FX du pack remplacent les blockouts | 6–9 j | M1 | **Partiel** : GLB des 4 armes (convertis via des sites web) branchés dans la vue d'arme, avec repli cubes ; bras, animations, icônes et kit blockout à faire |
| **M3 — Ennemis et Survie** | Des vagues d'ennemis crédibles, la mort et la relance | 10–14 j | M2 | **Code écrit, non compilé** : noyau testé (ennemis, vagues, navigation, ramassages) ; intégration Bevy à compiler et jouer |
| **M4 — Game feel et audio** | Ça sonne, ça pétille, ça répond : le jeu prend vie | 7–10 j | M3 | À faire — visée ADS déjà écrite avec M3 |
| **M5 — Progression et réglages** | Sauvegardes, options, défis, accessibilité | 5–7 j | M4 | À faire |
| **M6 — Contenu et finition** | 2ᵉ arène, équilibrage, performance, packaging | 8–12 j | M5 | À faire |
| **M7 — Coop (optionnel)** | Étude puis, si feu vert, multijoueur coopératif | 5 j d'étude + 20 j et plus | M6 | Optionnel |
| **M8 — Après lancement (optionnel)** | Contenu additionnel, modding | — | M7 ou M6 | Optionnel |
| **Total M1–M6** | | **39–57 j** | | |

**Jalon critique :** M2 (les assets fournis ne sont pas encore convertis — Blender n'était pas disponible lors de la création du dépôt). Tout le reste peut avancer en parallèle du blockout.

---

## 2. M0 — Fondations (livré)

### 2.1 Objectif

Poser des bases saines pour que chaque jalon suivant ajoute du contenu sans casser l'existant : workspace Rust, noyau de règles testé, application Bevy jouable en entraînement libre, données d'équilibrage hors code, pipeline d'assets prêt à l'emploi, documentation de référence.

### 2.2 Ce qui est livré

| Livrable | Détail | Emplacement |
|---|---|---|
| Workspace Rust | Crate `ironwake-core` (sans Bevy) + crate `ironwake` (Bevy 0.20.1), profils de build, `.cargo/config.toml` | `Cargo.toml`, `crates/` |
| Noyau de règles | Santé, AABB + rayons, RNG déterministe, armes (spec + machine à états), arsenal, catalogue, déplacement FPS, arène blockout | `crates/core/src/` |
| Tests du noyau | 86 tests unitaires (dont `enemy.rs`, `waves.rs`, `nav.rs`, `pickups.rs` ajoutés avec M3), dont la vérification que les fichiers RON égalent le repli intégré | `crates/core/src/*.rs` |
| Application Bevy | Fenêtre 1280×720, filtrage nearest, états `MainMenu → Loading → Playing`, pause en ressource, nettoyage par `DespawnOnExit` | `crates/game/src/main.rs`, `lib.rs`, `app_state.rs` |
| Menu, HUD, pause | Menu (SURVIE / ENTRAINEMENT / QUITTER), écran de chargement, HUD (viseur, vie, arme, munitions, rechargement, vague, flash de dégâts), pause, fin de partie | `crates/game/src/ui/` |
| Entrées | Clavier/souris → `PlayerIntent`, verrouillage du curseur, Échap = pause | `crates/game/src/input.rs` |
| Joueur | Contrôleur 64 Hz, caméra FPS (75° vertical, recul avec retour), accroupi, sprint, saut | `player.rs`, `camera.rs` |
| Arène blockout | Hangar 01 : 30 × 30 m, murs, 2 piliers, 5 caisses, éclairage, 3 cibles de 60 PV | `level.rs`, `enemies.rs` |
| Combat | 4 armes hitscan (pistolet, fusil, SMG, pompe), dispersion (réduite en visée ADS), chute de dégâts, recul, murs bloquants, cibles qui tombent et réapparaissent, ennemis (IA, vagues), dégâts au joueur, écran de fin de partie | `weapons.rs`, `combat.rs`, `enemies.rs`, `survival.rs`, `stats.rs` |
| Ramassages | En Survie, butin des ennemis (munitions / soins), objets au sol 25 s, ramassage automatique à 1,15 m, message au HUD | `pickups.rs`, `crates/core/src/pickups.rs` |
| Données | 4 fichiers `*.weapon.ron` + chargeur Bevy + repli + délai de sécurité | `Assets/game/data/weapons/`, `assets.rs` |
| FX | Éclair de bouche (lumière 55 ms), hitmarker | `fx.rs`, `ui/hud.rs` |
| Pipeline d'assets | Manifeste complet (2 packs, 4 armes, 4 jeux de bras, textures) + script Blender + rapport JSON | `tools/asset_pipeline/` |
| Documentation | 3 documents : conception, architecture, plan | `docs/` |
| Emplacements réservés | `audio.rs`, `save.rs`, dossiers `Assets/game/{models,textures,audio,levels,shaders}` | — |
| Intégration continue | Workflow GitHub Actions (fmt, clippy, tests noyau, check app Windows + Linux) — écrit, jamais exécuté | `.github/workflows/ci.yml` |

### 2.3 Critères d'acceptation de M0

| # | Critère | Vérification | État |
|---|---|---|---|
| 1 | Le workspace compile sans erreur (debug et release) | `cargo build -p ironwake` | **Non vérifié** : les dépendances Bevy sont compilées et en cache ; la crate `ironwake` a échoué sur 4 erreurs (`Activate` non importé), corrigées depuis à la main. Build non relancé (machine de 3,5 Go de RAM : demande explicite de ne plus compiler le jeu) |
| 2 | Les tests du noyau passent | `cargo test -p ironwake-core` | **Vérifié** : 86 passed, 0 failed (dernier passage) |
| 3 | Le jeu démarre sur le menu, « ENTRAINEMENT » mène à l'arène | Run manuel | **Non vérifié visuellement** (pas de session graphique lors de la création) |
| 4 | On peut se déplacer, viser, sauter, s'accroupir, sprinter sans traverser le décor | Run manuel | Non vérifié visuellement |
| 5 | Les 4 armes tirent, se rechargent, changent avec 1–4, touchent les cibles et les murs bloquent | Run manuel | Non vérifié visuellement |
| 6 | Échap met en pause, « REPRENDRE » relance, « RETOUR AU MENU » nettoie le monde | Run manuel | Non vérifié visuellement |
| 7 | Le script Blender est syntaxiquement valide et le manifeste est cohérent | `py_compile`, lecture JSON | Vérifié (exécution Blender : M2) |
| 8 | Mode Survie (M3) : vagues, ennemis, dégâts, mort, relance, résultats | Run manuel | **Non vérifié** (code écrit sans compilation ; noyau couvert par tests) |

> La première tâche de M1 est de faire ce run manuel et de consigner les résultats (et les corrections) dans le journal § 9.

### 2.4 Limites connues de M0 (assumées)

- **Rendu et interface non observés** : aucun écran n'a été regardé. Les ajouts M1/M3 (écran de chargement, mode Survie, écran de fin de partie, visée ADS, bandeau de vague) n'ont même pas été compilés : recompiler l'application est la première chose à faire (voir § 15).
- **Assets partiellement convertis** : les 4 armes ont un GLB (vue d'arme, repli cubes si le fichier manque) ; les bras, les animations, les FX, les icônes et le kit blockout ne sont pas convertis.
- **Équilibrage non joué** : les valeurs viennent de la durée des animations et d'un raisonnement, pas de sessions de jeu.
- **Pas de son**, pas de sauvegarde. Ennemis, dégâts au joueur et ramassages : code écrit en M3 (noyau testé), pas encore testé en jeu ; pas de séparation entre ennemis, pas d'animation d'attaque.
- **Pas d'escaliers/rampes**, pas de saut accroupi sous obstacle mobile, pas de recul latéral.
- **Police par défaut ASCII** : les textes affichés sont sans accents.
- **Chargement à chaud du catalogue** : modifier un `.weapon.ron` en cours de partie ne met pas à jour l'arsenal en cours (il faut relancer une partie).

---

## 3. M1 — Vertical slice consolidée (3–5 jours-idéaux)

### 3.1 Objectif

Transformer le prototype technique en **entraînement libre agréable et fiable** : premier run réel, corrections de ressenti, écran de chargement, rechargement à chaud des données, intégration continue, premier build release.

### 3.2 Tâches

| # | Tâche | Détail | Fichiers | Est. | État |
|---|---|---|---|---|---|
| 1.1 | Premier run manuel complet | Lancer `cargo run -p ironwake --release` (ou debug) ; dérouler la checklist § 12.3 ; noter chaque défaut (position de la vue d'arme, luminosité, tailles UI, vitesse, FOV) | — | 0,5 j | À faire (nécessite une compilation) |
| 1.2 | Réglages de ressenti | Ajuster `MoveConfig` (vitesses, accélération, saut), `UserSettings` (FOV, sensibilité), `VIEWMODEL_OFFSET`, palette et lumières. Un commit par thème de réglage, tests du noyau mis à jour si les constantes changent | `crates/core/src/movement.rs`, `settings.rs`, `weapons.rs`, `level.rs` | 1 j | À faire en jeu (aucune valeur modifiée à l'aveugle) |
| 1.3 | Vérifier la vue d'arme blockout | S'assurer que l'arme ne traverse pas les murs (réduire `near` ou déplacer la vue), que les 4 silhouettes sont distinctes, que le recul ne fait pas sortir l'arme de l'écran | `weapons.rs`, `camera.rs` | 0,5 j | À faire en jeu |
| 1.4 | Écran de chargement | Remplacer l'état `Loading` silencieux par une UI simple (« CHARGEMENT... » + astuce) affichée au moins une frame ; préparer l'affichage de la progression pour les GLB (M2) | `ui/mod.rs`, `ui/loading.rs` (nouveau), `assets.rs`, `main_menu.rs` | 0,5 j | **Fait** : `ui/loading.rs` (titre, barre décorative, 5 astuces en rotation), branché sur `OnEnter(Loading)` ; non compilé |
| 1.5 | Rechargement à chaud du catalogue | Système qui détecte `AssetEvent<WeaponAsset>::Modified` et met à jour `WeaponCatalogue` ; option : réinitialiser les `Arsenal` en vie | `assets.rs`, `weapons.rs` | 0,5 j | **Fait** : `apply_hot_reloaded_weapon_data` (`Added` / `LoadedWithDependencies` / `Modified`) ; le catalogue est mis à jour immédiatement (dégâts, cadence, dispersion, portée) ; les chargeurs et réserves en cours sont conservés tels quels ; non compilé |
| 1.6 | Police pixel + accents | Intégrer une police OFL à jeu de caractères français (ex. Silkscreen, Pixel Operator) dans `Assets/game/fonts/`, `TextFont { font: asset_server.load(...).into(), .. }` ; rétablir les accents dans les textes | `ui/*.rs`, `Assets/game/fonts/` | 0,5 j | À faire (fichier de police à fournir) |
| 1.7 | Intégration continue | Workflow GitHub Actions : fmt, clippy, tests core, check app (Windows + Linux) ; cache cargo | `.github/workflows/ci.yml` | 0,5 j | **Écrit, non exécuté** (2 jobs : `core`, `app`) |
| 1.8 | Tests d'intégration headless | Tests Bevy `MinimalPlugins` ou `App::new()` pour vérifier les transitions d'états et le chargement du catalogue avec un dossier de test | `crates/game/tests/` | 0,5 j | À faire (nécessite un build) |
| 1.9 | Build release + archive | `cargo build --release -p ironwake` ; script de packaging (binaire + `Assets/game` → `dist/ironwake-<os>.zip`) | `tools/package.*` | 0,5 j | À faire (nécessite un build) |

### 3.3 Critères d'acceptation

> **État au 27/12/2026 :** aucun de ces critères n'est encore vérifié (pas de run manuel depuis les ajouts ; compilation de l'application interrompue).

- La checklist manuelle § 12.3 passe intégralement à 60 images/s (HUD à jour, pas de blocage).
- Le jeu démarre en moins de 3 s jusqu'au menu et entre en partie en moins de 1 s.
- Modifier `rifle.weapon.ron` pendant que le menu est affiché change le nom de l'arme et ses munitions à la partie suivante (rechargement à chaud).
- `cargo fmt --check`, `cargo clippy --workspace --all-targets`, `cargo test -p ironwake-core` et `cargo check -p ironwake` passent en local et en CI.
- Une archive release se lance sur une machine sans Rust installé.

### 3.4 Risques spécifiques

| Risque | Parade |
|---|---|
| Le ressenti déçoit malgré des valeurs « justes » | Itérer par petites sessions de 10 min, ne changer qu'un paramètre à la fois, noter dans le journal |
| L'écran de chargement ralentit artificiellement l'entrée en jeu | Afficher l'écran au moins une frame seulement si le chargement dépasse 150 ms |
| La police pixel manque d'accents | Vérifier le jeu de caractères avant intégration ; sinon composer avec deux polices (fallback) |

---

## 4. M2 — Intégration des assets rétro (6–9 jours-idéaux)

### 4.1 Objectif

Remplacer les blockouts par les assets fournis, **sans casser le jeu si un asset manque** : GLB des 4 armes et des bras avec leurs animations, vues d'arme à l'écran, icônes HUD, kit blockout, textures FX disponibles.

### 4.2 Prérequis

- Blender 4.2 LTS ou plus récent installé et accessible en ligne de commande (`blender --version`).
- M1 terminé (écran de chargement, hot reload, premier run validé).

### 4.3 Tâches

| # | Tâche | Détail | Est. |
|---|---|---|---|
| 2.1 | Installer et lancer le pipeline | Option « A » : lancer `tools/asset_pipeline/blender/convert_ue_assets.py` tel quel, lire `reports/last_run_report.json`. Option « B » : ouvrir un `.blend` fourni dans Blender et exporter à la main en GLB pour comprendre les écarts (échelle, matériaux, actions) avant de corriger le script | 1 j |
| 2.2 | Corriger le script selon les résultats | Adapter aux noms d'entrées/actions de la version de Blender ; vérifier le nombre d'actions par GLB (17 ou 19 pour les bras) ; consigner dans le rapport | 0,5–1,5 j |
| 2.3 | Validation visuelle des GLB | Ouvrir chaque GLB (Blender ou visionneuse glTF) : échelle (cube 2 m, fusil 0,83 m), textures nearest, pas de reflets, hiérarchie d'os correcte | 0,5 j |
| 2.4 | Chargement des GLB dans `Loading` | `GameAssets` (resource) : handles `weapons[WeaponId] -> Option<Handle<WorldAsset>>`, `arms[...]`, `blockout_kit`, `fx_pack` ; suivre `LoadState` (chargé ou échoué) avec le même mécanisme que les RON ; écran de chargement avec progression | 1 j |
| 2.5 | Caméra de vue d'arme | Seconde caméra (ordre supérieur, `ClearColorConfig::None`, calque de rendu dédié, FOV ~55°) ou enfant de la caméra du joueur avec modèle réduit ; vérifier l'absence de traversée des murs et des mains qui clippent | 1 j |
| 2.6 | Vue d'arme statique par arme | Instancier le GLB de l'arme (+ bras en pose `base_pose`) sous la caméra de vue d'arme ; position/rotation par arme dans une table (`ViewmodelPose`) ; garder le fallback cubes si le GLB est absent — **partiel** : les 4 armes affichent leur GLB dans `weapons.rs` (`apply_glb_viewmodel`, constantes `PISTOL_GLB_OFFSET` / `RIFLE_GLB_OFFSET` / `SMG_GLB_OFFSET` / `SHOTGUN_GLB_OFFSET`, rotation -90° pour la pompe dont le canon pointe vers -X, repli cubes si le fichier manque, échec mémorisé dans `FailedViewmodelGlbs`), sans bras ni animations ; à compiler et régler au playtest | 0,5 j |
| 2.7 | Graphe d'animations des bras | `AnimationGraph` + transitions : locomotion (repos/marche/course/accroupi) ← → tirs, rechargement, changement d'arme, visée (préparée pour M4) ; table du doc 02 § 7.6 | 1,5–2 j |
| 2.8 | Animations d'arme | Jouer `fire`, `reload` (et `empty_magazine`, `reload_step/end` de la pompe) sur le `AnimationPlayer` du GLB d'arme, en synchronisation avec les bras | 1 j |
| 2.9 | Icônes HUD | Afficher `icons/weapon_<id>.png` (512 × 256, `ImageNode` avec `Nearest`) dans le HUD à côté du nom ou en bandeau d'armes | 0,5 j |
| 2.10 | Kit blockout (optionnel) | Instancier `blockout_kit.glb` pour les blocs ou conserver les cubes colorés ; dans les deux cas, les colliders restent `ironwake_core::level` | 0,5 j |
| 2.11 | Nettoyage | Retirer ou isoler le code de vue d'arme blockout derrière un booléen de secours ; mettre à jour doc 01 § 9 et doc 02 § 7.6 (état réel) | 0,5 j |

### 4.4 Critères d'acceptation

- Les 4 armes affichent leur modèle texturé (filtrage nearest, pas de brillance) avec une échelle crédible devant la caméra.
- Les bras jouent la locomotion (repos, marche, course, accroupi) et les tir/rechargements se déclenchent aux bons moments (durée de rechargement = animation).
- Changer d'arme (1–4) affiche le bon couple arme + bras et met à jour la vitesse de déplacement.
- Si un GLB est supprimé, le jeu démarre quand même et affiche la vue d'arme blockout pour cette arme (avertissement dans les logs).
- Le rapport du pipeline liste 4 armes × 3–4 animations, 4 jeux de bras × 17–19 animations, 2 packs, et zéro erreur.
- Les images par seconde restent ≥ 60 à 1280 × 720.

### 4.5 Risques spécifiques

| Risque | Probabilité | Impact | Parade |
|---|---|---|---|
| Le script Blender échoue sur la version installée (actions 4.4+, noms d'entrées) | Moyenne | Élevé | Tester d'abord sur `blockout_kit` et une arme ; s'appuyer sur l'option B (export manuel) pour comprendre ; garder le fallback blockout |
| Animations décalées entre bras et arme | Moyenne | Moyen | Caler les durées sur les clips de bras (déjà fait pour les rechargements) ; en M2, lire la durée réelle du clip pour info |
| Les FBX d'animation de bras contiennent une armature dupliquée qui écrase la scène | Moyenne | Moyen | Le script supprime les objets importés après avoir renommé l'action ; vérifier le nombre d'`AnimationPlayer` dans le GLB |
| Échelle ou orientation fausses après export (arme couchée, bras géants) | Faible | Moyen | Contrôle des boîtes englobantes dans le rapport ; table de pose par arme ajustable sans recompiler le GLB |
| Poids ou temps de chargement excessifs | Faible | Faible | Un GLB par arme ; ne charger le GLB des bras que pour l'arme équipée si nécessaire |

---

## 5. M3 — Ennemis et mode Survie (10–14 jours-idéaux)

### 5.1 Objectif

Passer de l'entraînement à une **vraie boucle de jeu** : ennemis qui voient, poursuivent et attaquent, vagues croissantes, dégâts subis, mort et relance immédiate.

> **État au 27/12/2026 :** le noyau M3 (`enemy.rs`, `waves.rs`, `nav.rs`, `pickups.rs`) est écrit et **testé** (86 tests verts, ramassages compris). L'intégration Bevy (Survie, ennemis, dégâts joueur, fin de partie, résultats, ramassages) est écrite **sans compilation** ; elle doit être compilée puis validée par la checklist § 12.3 dans les deux modes.

### 5.2 Tâches

| # | Tâche | Détail | Est. | État |
|---|---|---|---|---|
| 3.1 | Décision physique | Comparer Avian 0.8 et le statu quo cinématique sur un prototype jetable (une capsule qui pousse une caisse) ; trancher (ADR-006) | 1 j | **Tranché** : statu quo cinématique conservé (ADR-010) ; prototype Avian non réalisé |
| 3.2 | Intégration physique (si retenue) | Ajouter la dépendance, convertir les colliders de l'arène en colliders physiques, déplacer le joueur avec un contrôleur cinématique ou conserver `core::movement` | 1,5–2,5 j | Sans objet (statu quo) |
| 3.3 | Modèle d'ennemi (noyau) | `EnemyKind { Stalker, Shooter, Brute }` + `EnemySpec` (PV, vitesse, dégâts, portée, cadence, budget de vague) ; tests de cohérence | 0,5 j | **Fait et testé** (`core/src/enemy.rs`) |
| 3.4 | Entité ennemi | Composant `Enemy { kind, state, attack_timer, ... }`, `Vitals`, représentation visuelle (capsule blockout colorée par type en attendant des modèles) | 1 j | **Écrit, non compilé** : `Enemy`, `Hurtbox`, cuboïde coloré par archétype (`enemies.rs`) |
| 3.5 | Perception | Distance + ligne de vue (rayon contre `CurrentArena::colliders`) ; mémorisation de la dernière position connue | 0,5 j | **Écrit** : rayon yeux → yeux + mémoire de la dernière position (cerveau testé) ; non compilé |
| 3.6 | Navigation | Grille de 0,5 m dérivée des blocs (marchabilité, hauteur de saut), A*, lissage du chemin ; tests sur l'arène | 2 j | **Fait et testé** (`core/src/nav.rs`) ; pas de hauteur de saut (arène plate) |
| 3.7 | IA par archétype | Machine à états `Spawn → Chase → Attack → Recover → Dead` ; Rôdeur (mêlée), Tireur (projectiles lents), Colosse (charge) ; séparation entre ennemis | 2 j | **Écrit partiellement** : états `Idle/Chase/Windup/Recover/Dead` testés ; Tireur = tir hitscan (pas de projectile lent visible), Colosse = mêlée lourde (pas de charge), pas de séparation ; intégration non compilée |
| 3.8 | Dégâts au joueur | Attaques de mêlée (rayon/AABB), projectiles ennemis (entités ou rayons différés), application sur `Vitals` du joueur, feedback minimum (HUD), invulnérabilité après réapparition | 1 j | **Écrit, non compilé** : mêlée + tirs hitscan ennemis, `PlayerDamaged`, flash rouge au HUD ; pas d'invulnérabilité (pas de réapparition en cours de run) |
| 3.9 | Mort et relance | État de fin de run : superposition « ÉLIMINÉ » + boutons « REJOUER » (retour à `Loading` ou relance directe) et « MENU » ; nettoyage par états | 0,5 j | **Écrit, non compilé** : `GameOver`, `ui/game_over.rs`, REJOUER → `Loading` |
| 3.10 | Directeur de vagues | Budget de points croissant, plafond d'ennemis actifs, points d'apparition (doc 01 § 6.4), répit entre vagues, compteur de vague dans le HUD | 1,5 j | **Noyau fait et testé** (`core/src/waves.rs`) ; **app écrite** (`survival.rs`, bandeau HUD) ; non compilé |
| 3.11 | Ramassages | Munitions et soins lâchés par les ennemis (ou caisses périodiques) ; `WeaponState::add_reserve` déjà prêt ; soin via `Health::heal` | 1 j | **Fait** : noyau `core/src/pickups.rs` testé (tables de butin, `roll_drop`, `try_collect`, durée de vie 25 s, portée 1,15 m) ; app `game/src/pickups.rs` (butin sur `EnemyKilled`, objets au sol, HUD « MUNITIONS +n » / « SOIN +n ») ; non compilé |
| 3.12 | Écran de résultats (v1) | Temps, vagues atteintes, éliminations, précision (tirs touchés / tirs), boutons Rejouer / Menu | 0,5 j | **Écrit, non compilé** : `stats.rs` (temps, éliminations, score, précision) + écran `ELIMINE` |
| 3.13 | Tests & équilibrage | Tests noyau (vagues, dégâts, ciblage), sessions de jeu, ajustement des PV/dégâts/budgets | 1 j | **Partiel** : 37 tests noyau ajoutés (86 au total, verts) ; playtest impossible sans compilation |

### 5.3 Critères d'acceptation

> **État au 27/12/2026 :** aucun de ces critères n'est encore vérifié en jeu (code écrit sans compilation).

- Une run typique dure 3 à 8 minutes et comporte au moins 5 vagues avant la première défaite d'un joueur débutant.
- Les trois archétypes se distinguent au premier regard (couleur/taille) et par leur comportement (mêlée, distance, charge).
- Les ennemis ne traversent ni les murs ni les caisses ; ils ne s'empilent pas.
- Le joueur peut mourir, voir l'écran de fin et relancer en moins de 3 secondes, sans fuite de mémoire ni entité résiduelle (vérifier avec le compteur d'entités).
- Aucune régression de la checklist § 6.

### 5.4 Risques spécifiques

| Risque | Probabilité | Impact | Parade |
|---|---|---|---|
| Physique + contrôleur joueur = régressions de mouvement | Moyenne | Élevé | Garder les tests du noyau comme référence ; ne remplacer le backend que si le gain est démontré |
| IA bloquée dans le décor | Élevée | Moyen | Grille dérivée des mêmes blocs que la collision ; tests sur les 12 blocs ; télémétrie des blocages en mode dev |
| Difficulté mal calibrée | Élevée | Moyen | Directeur paramétrable (RON), journal local des runs, playtests courts et répétés |
| Scope creep (plus d'archétypes, boss, armes) | Moyenne | Moyen | Geler la liste à 3 archétypes pour M3 ; noter les idées dans le backlog M6/M8 |

---

## 6. M4 — Game feel et audio (7–10 jours-idéaux)

### 6.1 Objectif

Le jeu **sonne** et **répond** : audio complet, visée (ADS), rechargement par étapes de la pompe, particules et impacts, finitions du HUD.

### 6.2 Tâches

| # | Tâche | Détail | Est. |
|---|---|---|---|
| 4.1 | Banque de sons | Choisir/produire les sons (tirs × 4, culasse vide, rechargement start/step/end, impacts cible/mur, élimination, pas, saut, atterrissage, dégâts, ambiance, UI) ; les ranger dans `Assets/game/audio/{weapons,ui,fx,player}/` en OGG (WAV pour les très courts si besoin) ; documenter les licences | 1,5 j |
| 4.2 | Module audio | `audio.rs` : écouter `ShotsFired`, `HitConfirmed`, événements d'arme et de joueur ; volumes par famille × `master_volume` ; variations de hauteur (±3 %) ; spatialisation 3D pour les impacts/ennemis ; tests manuels | 1,5 j |
| 4.3 | Visée (ADS) | Clic droit maintenu : FOV × 0,8 (interpolation ~0,1 s), sensibilité × 0,7, dispersion × `ads_spread_mult`, vue d'arme recentrée ; transitions `aim_start` / `aim_end` (M2) ; ajouter `aiming` à `PlayerIntent` — **fait (sauf transitions d'animation), écrit sans compilation** | 1,5 j |
| 4.4 | Rechargement par étapes (pompe) | Nouvelle phase `WeaponPhase::ReloadingStep { loaded, timer }` + `TriggerState`/API (`tick` avec interruption par tir) ; 0,42 s + n × 0,67 s + 1,33 s ; tests noyau ; synchronisation `shotgun_reload_start/step/end` | 1,5 j |
| 4.5 | Effets de tir | Flash de bouche texturé (quad `additive` sur la caméra), traçante (ligne fine ou quad étiré, 40–80 ms), douille éjectée (mesh projectile), lumière d'éclair existante | 1 j |
| 4.6 | Impacts | Étincelles/débris sur cible et sur mur (`Wallhit_Debris`, `LowRes_Noise`), décalque ou flash court ; `bevy_hanabi` ou sprites/pool | 1 j |
| 4.7 | Recul et caméra | Ajouter un léger recul latéral aléatoire (déterministe), un « kick » de FOV (×1,015 sur 60 ms), une secousse à l'atterrissage ; option de désactivation (accessibilité) | 0,5 j |
| 4.8 | Post-traitement et finitions | Tonemapping (TonyMcMapface ou AgX), étalonnage léger, vignette ; vérifier le rendu rétro ; options de qualité (ombres) | 0,5 j |
| 4.9 | HUD enrichi | Compteur de vague, score, indicateur de rechargement par étapes, icône d'arme (PNG), animations de barre de vie, retour de dégâts | 0,5 j |
| 4.10 | Outils dev | `bevy-inspector-egui` derrière une feature `dev` ; raccourci F3 : position/vitesse/FPS/état d'animation | 0,5 j |

### 6.3 Critères d'acceptation

- Chaque action du joueur a un retour sonore et visuel en moins de 50 ms.
- La pompe se recharge balle par balle, s'interrompt si le joueur tire (le chargeur contient les balles déjà introduites), et les animations suivent.
- L'ADS réduit la dispersion de façon mesurable (test au stand de tir : impact moyen plus groupé).
- Aucun son ne sature ; le volume général est réglable ; couper le volume ne casse rien.
- 60 images/s conservées avec les effets actifs.

### 6.4 Risques spécifiques

| Risque | Probabilité | Impact | Parade |
|---|---|---|---|
| Trouver/produire des sons de qualité | Moyenne | Moyen | Utiliser des sons libres (CC0) et les créditer ; générer les sons courts par synthèse si besoin |
| Particules coûteuses ou instables | Faible | Moyen | Pool d'entités, sprites avant Hanabi ; mesurer avant/après |
| Rechargement par étapes = complexité d'états | Moyenne | Faible | Modéliser dans le noyau avec tests avant d'animer |

---

## 7. M5 — Progression, réglages et sauvegarde (5–7 jours-idéaux)

### 7.1 Objectif

Rendre le jeu **configurable et durable** : les réglages et la progression survivent au redémarrage, les menus se pilotent au clavier, le jeu est accessible.

### 7.2 Tâches

| # | Tâche | Détail | Est. |
|---|---|---|---|
| 5.1 | Sauvegarde des réglages | `save.rs` : sérialisation RON versionnée de `UserSettings` + statistiques ; dossier de configuration système ; lecture au démarrage, écriture à la sortie de l'écran de réglages ; gestion des fichiers absents/corrompus | 1 j |
| 5.2 | Écran de réglages | Sensibilité, FOV, inversion Y, volume, qualité (ombres, particules), plein écran/résolution ; sliders et cases (widgets `bevy::ui_widgets` ou Feathers) ; appliqué en direct (caméra, audio) | 1,5 j |
| 5.3 | Remappage des touches | Table de bindings dans les réglages (ou `bevy_enhanced_input`) ; affichage des touches réelles dans l'aide du HUD | 1,5 j |
| 5.4 | Navigation clavier des menus | Tab/Entrée/Échap dans les menus (TabNavigation, focus, `On<Activate>` au clavier) ; Échap ferme l'écran courant | 0,5 j |
| 5.5 | Progression et défis | Meilleur score, meilleure vague, statistiques cumulées ; défis (sans dégâts, pistolet seul, vitesse) avec suivi dans `save.rs` | 1 j |
| 5.6 | Accessibilité | Taille du HUD, contraste renforcé, réduction des secousses, maintien du clic ou touche pour tirer, durée d'invulnérabilité | 1 j |
| 5.7 | Écran de résultats v2 | Statistiques complètes, records battus, bouton Rejouer au clavier | 0,5 j |

### 7.3 Critères d'acceptation

- Modifier un réglage, quitter, relancer : le réglage est conservé.
- Un fichier de sauvegarde corrompu est ignoré sans plantage (avertissement + valeurs par défaut).
- Tous les menus sont utilisables sans souris.
- Les textes de l'interface suivent les réglages d'accessibilité.

---

## 8. M6 — Contenu et finition (8–12 jours-idéaux)

### 8.1 Objectif

Un jeu **complet et présentable** : deuxième arène, équilibrage final, performance, packaging.

### 8.2 Tâches

| # | Tâche | Détail | Est. |
|---|---|---|---|
| 6.1 | Arène « Hangar 02 » | 40 × 40 m, mezzanine, rampes ou escaliers (physique/step-up), 2 points de couvert supplémentaires ; si possible décrire l'arène en RON pour ne plus recompiler | 2–3 j |
| 6.2 | Choix de l'arène / rotation | Écran ou option de sélection, ou rotation aléatoire en mode Survie | 0,5 j |
| 6.3 | Équilibrage final | Passes de playtest (5–10 personnes), tableau de résultats, ajustements des armes, ennemis, budgets de vagues | 2 j |
| 6.4 | Performance | Mesures (temps par système, FPS, temps de chargement) ; profils `dev`/`release` ; optimisation des points chauds ; test sur machine modeste | 1,5 j |
| 6.5 | Packaging | Script de release Windows + Linux (binaire + `Assets/game` + licences + crédits) ; version dans la fenêtre et le menu ; test sur machine vierge | 1 j |
| 6.6 | Finitions visuelles et sonores | Derniers effets, écran de crédits (assets : Readme, polices OFL, sons), fond du menu | 1 j |
| 6.7 | Documentation joueur | Commandes, conseils, crédits (dans le menu et/ou fichier `CREDITS.txt` dans l'archive) | 0,5 j |
| 6.8 | Gel et vérification | Checklist complète, tests, audit du dépôt, tag de version | 0,5 j |

### 8.3 Critères d'acceptation (release v1.0)

- Les deux arènes sont jouables sans bug bloquant sur une session de 15 minutes.
- 60 images/s sur la machine de référence ; pas de fuite mémoire sur 5 runs consécutives.
- L'archive se lance sur une machine sans outil de développement.
- Tous les assets tiers sont crédités et leur licence vérifiée.
- La documentation (3 documents + crédits) reflète l'état final.

---

## 9. M7 (optionnel) — Coop 2–4 joueurs

Travail d'étude **avant** tout engagement :

1. **Étude (≈ 5 j)** : évaluer `lightyear` 0.31 (prédiction, réconciliation, topologie client-serveur) et `bevy_replicon` 0.45 (réplication autoritaire simple) ; prototyper un serveur dédié headless qui réutilise `ironwake-core` et une boucle fixe à 64 Hz ; mesurer la faisabilité d'une simulation déterministe (déjà favorisée par le noyau pur et le RNG à graine).
2. **Décision go / no-go** : le mode solo et la stabilité passent avant tout. Critères de go : latence acceptable < 80 ms sur LAN/VPN, charge de travail < 25 j, pas de régression solo.
3. **Si go (20 j et plus)** : autorité serveur, prédiction client du joueur local, réplication des ennemis et des vagues, gestion des connexions, tests à 2–4 joueurs.

---

## 10. Backlog transverse et idées (non planifiées)

| Idée | Valeur | Coût estimé | À envisager en |
|---|---|---|---|
| Recul latéral + motifs de dispersion par arme | Confort de visée | Faible | M4 |
| Hitbox par zone (tête ×2) | Skill ceiling | Moyen | M6 |
| Munitions par type et ramassages dédiés | Profondeur | Moyen | M4 |
| Écran de comparaison de scores | Rejouabilité | Faible | M5 |
| Mode « entraînement » avec cibles mobiles | Apprentissage | Faible | M4 |
| Exporter/importer des réglages | Partage | Faible | M5 |
| Éditeur de niveau RON + validation | Contenu | Élevé | M6 |
| Support manette | Accessibilité | Moyen | M5 |
| Traductions anglaise et autres | Audience | Faible | M6 |
| Télémétrie locale (journal CSV des runs) | Équilibrage | Faible | M3 |

---

## 11. Matrice des risques du projet

| Risque | Probabilité | Impact | Mitigation | Jalon |
|---|---|---|---|---|
| **Assets FBX non convertis / pipeline Blender à corriger** (script non exécuté à la création) | Élevée | Élevé | Fallback blockout systématique ; commencer M2 par le kit blockout et une arme ; rapport JSON détaillé ; export manuel possible depuis les `.blend` fournis | M2 |
| **Changements d'API Bevy** entre 0.20 et les versions suivantes | Élevée (récurrent) | Moyen | Version épinglée dans le workspace ; code d'accès aux API regroupé par module ; migrer à chaque version majeure avec le guide officiel, pas au milieu d'un jalon | Continu |
| **Temps de compilation Bevy** ralentit la boucle de développement | Moyenne | Moyen | Profil `dev` (code du jeu opt 1 ; dépendances opt 3 **sans info de débogage** pour économiser RAM et temps) ; garder `ironwake-core` sans Bevy pour tester en < 2 s ; limiter les tâches parallèles (`-j 2`) sur machine modeste ; envisager `dynamic_linking` en option dev ; CI avec cache | M1 |
| **Ressenti FPS décevant** (mouvement, armes, caméra) | Moyenne | Élevé | Playtests courts et fréquents dès M1 ; paramètres exposés dans RON ; ne jamais empiler deux changements de feel | M1, M6 |
| **Dérive du périmètre** (multijoueur, éditeur, nouvelles armes trop tôt) | Élevée | Moyen | Jalons gelés par écrit ; backlog « idées » ; critère go/no-go pour M7 | Continu |
| **Défauts d'équilibrage** | Élevée | Moyen | Valeurs hors code, journal des runs, playtests M3 et M6 | M3, M6 |
| **Collisions custom limitées** (pas de rampes ni d'escaliers) | Certaine | Faible en M1–M5 | Arène plate jusqu'à M6 ; décision physique prise en M3 | M3, M6 |
| **Pyramide de dépendances** (physique, audio, input, réseau) | Moyenne | Moyen | Une dépendance par tâche, versions vérifiées, aucun ajout « au cas où » | Continu |
| **Performance sur GPU modeste** | Faible | Moyen | Peu d'objets, un mesh cube, pas d'allocation par pas fixe ; mesurer en M6 ; options de qualité | M6 |
| **Licences des assets** | Faible | Faible | Readme du pack : usage perso/commercial libre sans attribution obligatoire ; consigner crédits et sources ; vérifier les polices (OFL) et sons (CC0) | M1, M6 |
| **Disponibilité du développeur** (projet solo) | Moyenne | Élevé | Jalons courts et livrables ; documentation à jour ; pas de dépendance à un service externe | Continu |

---

## 12. Stratégie de développement et de test

### 12.1 Boucle de travail

1. Choisir une tâche du jalon en cours (une seule à la fois).
2. Écrire ou adapter le test du noyau **avant** le comportement s'il vit dans `ironwake-core`.
3. Implémenter, formater, lancer `cargo test -p ironwake-core` puis `cargo check -p ironwake`.
4. Faire un run manuel si le rendu, les entrées ou l'UI changent (checklist § 12.3).
5. Mettre à jour la documentation si une valeur, un chemin ou un comportement change.
6. Commiter (un commit = une intention), cocher la tâche dans ce document, consigner les écarts dans le journal § 15.

### 12.2 Niveaux de test

| Niveau | Quand | Outil | Durée cible |
|---|---|---|---|
| Unitaire (noyau) | Chaque modification de règle | `cargo test -p ironwake-core` | < 5 s |
| Intégration headless (Bevy) | Transitions d'états, chargement, catalogue | `cargo test -p ironwake` (M1) | < 60 s |
| Run manuel | À chaque fin de tâche visible | Checklist § 12.3 | 5 min |
| Playtest | Fin de M3, M6 | Grille d'observation (temps de survie, arme utilisée, frustrations) | 15–30 min |

### 12.3 Checklist de run manuel (à cocher après chaque changement visible)

| # | Vérification | Attendu |
|---|---|---|
| 1 | Démarrage | Fenêtre « IRONWAKE » 1280×720, menu avec titre, deux boutons, fond sombre ; pas de message d'erreur rouge dans la console |
| 2 | Survol des boutons | Fond éclairci, bordure orange |
| 3 | « ENTRAINEMENT » | Passage rapide par l'écran de chargement, puis arène blockout avec HUD ; curseur masqué et verrouillé |
| 4 | Souris | La vue tourne sans à-coup ; impossible de dépasser ±89° vers le haut/bas |
| 5 | Déplacement | ZQSD/WASD : marche fluide ; diagonale pas plus rapide ; Shift : sprint vers l'avant ; Ctrl/C : accroupi (caméra plus basse, déplacement ralenti) ; Espace : saut ≈ 1,27 m, atterrissage net |
| 6 | Collisions | Impossible de traverser murs, piliers et caisses ; le couvert central (1,2 m) se franchit au saut, les caisses latérales (1,5 m) et hautes (2,0 m) non |
| 7 | Tir pistolet | Clic gauche : un tir par clic, éclair de bouche, léger recul ; clic maintenu : pas de rafale |
| 8 | Tir fusil | Clic maintenu : rafale ~10 coups/s ; recul cumulé puis retour |
| 9 | Tir SMG | Rafale plus rapide, plus dispersée |
| 10 | Tir pompe | Un coup par clic (8 plombs), fort recul ; à bout portant une cible tombe |
| 11 | Munitions | Le compteur décrémente ; « RECHARGEMENT... » apparaît pendant le rechargement ; le compteur passe à « chargeur / réserve » correct |
| 12 | Tir à vide | Rechargement automatique si réserve disponible ; sinon aucun tir |
| 13 | Cibles | Viseur clignote orange sur touche, rouge sur élimination ; la cible s'aplatit puis réapparaît après ~2,5 s avec 60 PV |
| 14 | Murs | Tirer sur un pilier ne touche pas une cible située derrière |
| 15 | Changement d'arme | 1–4 : la vue d'arme change (couleur/forme), la vitesse de déplacement s'adapte (fusil et pompe plus lents) |
| 16 | Pause | Échap : superposition « PAUSE », curseur visible ; le monde est figé ; « REPRENDRE » ou Échap relance ; « RETOUR AU MENU » revient au menu avec le curseur libéré |
| 17 | Retour au menu puis rejouer | Aucun reste d'ancienne partie (pas de double HUD, pas de double caméra, pas de double joueur) |
| 18 | « QUITTER » | Le jeu se ferme proprement |
| 19 | Performances | 60 images/s stables (vsync) ; pas de saccade à la première entrée en jeu |
| 20 | Survie | Bouton « SURVIE » : les vagues arrivent, les ennemis poursuivent et attaquent, le bandeau « VAGUE n   ELIMINES m » se met à jour ; à 0 PV, écran « ELIMINE » puis REJOUER relance une partie propre |
| 21 | Ramassages | En Survie, les ennemis lâchent parfois une boîte jaune (munitions) ou verte (soin) qui tourne ; au contact (< 1,15 m), elle disparaît avec « MUNITIONS +n » ou « SOIN +n », la réserve de l'arme équipée ou la vie augmente ; un objet ignoré disparaît après 25 s ; rien n'est consommé si la réserve ou la vie est pleine |

### 12.4 Définition de « terminé » (Definition of Done)

**Pour une tâche :**
- Le comportement demandé fonctionne (vérifié par test pour le noyau, par run manuel pour le visible).
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets` et les tests concernés passent.
- Aucun avertissement nouveau dans les logs au démarrage.
- La documentation (valeur, chemin, comportement) est à jour.
- Le code suit les conventions du doc 02 § 13 ; pas de code mort ni de `TODO` sans ticket.

**Pour un jalon :**
- Toutes les tâches du jalon sont cochées ou explicitement reportées avec justification.
- Les critères d'acceptation du jalon sont vérifiés et consignés.
- Une démonstration de 5 minutes est possible (checklist § 12.3 + spécificités du jalon).
- Le journal des décisions et le journal des modifications sont à jour.

---

## 13. Commandes utiles

```bash
# Jouer (depuis la racine du workspace)
cargo run -p ironwake

# Jouer en release (recommandé pour évaluer les performances)
cargo run -p ironwake --release

# Tests du noyau (rapides, sans GPU)
cargo test -p ironwake-core

# Vérifications
cargo check -p ironwake
cargo clippy --workspace --all-targets
cargo fmt --all -- --check

# Pipeline d'assets (Blender 4.2+ requis, M2)
blender --background --factory-startup \
  --python tools/asset_pipeline/blender/convert_ue_assets.py -- \
  --manifest tools/asset_pipeline/manifest.json

# Sortie du pipeline
#   Assets/game/models/**.glb, Assets/game/icons/*.png, Assets/game/textures/**
#   tools/asset_pipeline/reports/last_run_report.json
```

**Où trouver quoi :**

| Question | Réponse |
|---|---|
| Où régler l'équilibrage d'une arme ? | `Assets/game/data/weapons/<id>.weapon.ron` + `crates/core/src/catalogue.rs` (miroir testé) |
| Où régler le déplacement ? | `crates/core/src/movement.rs` (`MoveConfig::default`) |
| Où régler les ennemis ? | `crates/core/src/enemy.rs` (`stalker()`, `shooter()`, `brute()`) |
| Où régler les vagues ? | `crates/core/src/waves.rs` (`WaveConfig::default`) |
| Où régler le butin des ennemis ? | `crates/core/src/pickups.rs` (`drop_table`, `PICKUP_LIFETIME_SECS`, `PICKUP_COLLECT_RADIUS`) |
| Où régler l'arène ? | `crates/core/src/level.rs` (`blockout_arena`) |
| Où ajouter une touche ? | `crates/game/src/input.rs` |
| Où ajouter un effet visuel ? | `crates/game/src/fx.rs` (écoute `ShotsFired` / `HitConfirmed`) |
| Où ajouter un son ? | `crates/game/src/audio.rs` (M4) |
| Pourquoi mon asset n'est pas trouvé ? | Vérifier `Assets/game/...` (majuscule à `Assets`), `BEVY_ASSET_ROOT` et `.cargo/config.toml` — doc 02 § 11 |
| Comment ajouter une arme ? | Doc 02 § 6.3 |

---

## 14. Journal des décisions d'architecture (ADR)

| # | Décision | Raison | Conséquences | Statut |
|---|---|---|---|---|
| ADR-001 | **Noyau pur `ironwake-core` sans Bevy** | Tests en quelques secondes, règles réutilisables (serveur, outils), frontière claire | Duplication minimale de types ECS enveloppes (`Vitals`, `WeaponLoadout`) | Acceptée (M0) |
| ADR-002 | **Pause = ressource `Paused`, pas un état** | `DespawnOnExit(Playing)` détruirait le monde à chaque pause | Conditions `gameplay_active` sur tous les systèmes de jeu | Acceptée (M0) |
| ADR-003 | **Données d'armes en RON + chargeur Bevy + repli intégré identique testé** | Équilibrage hors code, rechargement à chaud, jeu robuste si fichier absent | Deux endroits à modifier, verrouillés par un test | Acceptée (M0) |
| ADR-004 | **Pipeline Blender headless FBX → GLB + manifeste JSON + rapport** | Bevy ne charge pas le FBX animé ; Blender lit les FBX et les `.blend` fournis ; reproductible | Dépendance à Blender pour régénérer les assets ; script à maintenir | Acceptée (M0), à valider en M2 |
| ADR-005 | **Racine des assets = `Assets/` existant, `BEVY_ASSET_ROOT` pour `cargo run`** | Respecte l'arborescence fournie (`Assets/RetroWeaponsPack`, `Assets/BlockoutAssets`) sans déplacement | Attention à la casse sur Linux/macOS ; ne pas embarquer les sources brutes dans les releases | Acceptée (M0) |
| ADR-006 | **Collision M1 = contrôleur cinématique AABB maison ; physique évaluée en M3** | Zéro dépendance, déterministe, testable ; permet d'avancer sans attendre | Pas de rampes/dynamiques avant M3/M6 | Acceptée (M0), à réviser en M3 |
| ADR-007 | **Vue d'arme procédurale (cubes) en M1, GLB en M2** | Permet de jouer et d'équilibrer sans attendre la conversion d'assets | Code de vue d'arme à remplacer/encapsuler en M2 | Acceptée (M0) |
| ADR-008 | **Tirs en `Update` (pas fixe 64 Hz pour le déplacement seulement)** | Réactivité de la gâchette (un clic semi ne doit pas être perdu entre deux pas fixes) | Deux pas de temps temporairement mêlés ; à unifier (pas fixe + tampon d'entrées) avant tout replay/netcode (M7) | Acceptée (M0), à réviser en M7 |
| ADR-009 | **Version épinglée Bevy 0.20.1, glam 0.33 aligné** | Reproductibilité ; `Vec3` partagé entre noyau et Bevy | Montée de version planifiée entre jalons, pas en cours de jalon | Acceptée (M0) |
| ADR-010 | **Ennemis cinématiques : cerveau pur + A* sur grille + `slide_move` (statu quo physique)** | Zéro dépendance, testable sans GPU, pas de risque de régression du mouvement | Pas de débris dynamiques ni de séparation physique avant M4+ ; ADR-006 confirmée | Acceptée (M3) |
| ADR-011 | **Mode de jeu en ressource `GameMode` (`Training` / `Survival`) plutôt qu'un état** | Même flux `MainMenu → Loading → Playing`, moins d'états à gérer ; `GameOver` est une ressource comme `Paused` | Conditions `gameplay_active` élargies à `!GameOver` ; `Survival` retiré en Entraînement | Acceptée (M3) |

---

## 15. Journal des modifications et des validations

| Date | Jalon | Modification / constat | Auteur |
|---|---|---|---|
| 2026-12-27 | M0 | Création du workspace, du noyau, de l'application Bevy, des données RON, du pipeline d'assets et des trois documents. Script Blender validé syntaxiquement uniquement (Blender absent). Run manuel du jeu non effectué à la livraison. | M0 |
| 2026-12-27 | M0/M1 | Build de l'application : dépendances Bevy compilées (en cache) ; la crate `ironwake` échoue sur 4 erreurs (`Activate` non importé dans `main_menu.rs` et `pause.rs`). Erreurs corrigées à la main ; build non relancé (machine modeste : 3,5 Go de RAM ; compilation du jeu interrompue à la demande). | M0/M1 |
| 2026-12-27 | M1 | Écran de chargement (`ui/loading.rs`), rechargement à chaud du catalogue (`assets.rs`), workflow CI écrit (`.github/workflows/ci.yml`, non exécuté). Vérifiés par lecture et `rustfmt` uniquement. | M1 |
| 2026-12-27 | M3 | Noyau : `enemy.rs` (3 archétypes + cerveau), `waves.rs` (directeur de vagues), `nav.rs` (grille, A*, lissage, glissement). `cargo test -p ironwake-core` : **77 passed, 0 failed**. | M3 |
| 2026-12-27 | M0/M1/M3 | Revue statique (sans build) : saut porté à 8,0 m/s (apex mesuré ≈ 1,27 m : le couvert central de 1,2 m devient franchissable, test noyau ajouté → **78 passed, 0 failed**) ; astuce de chargement sur la dispersion supprimée ; Tireur documenté en tir instantané ; `tick_waves` ne compte que les ennemis vivants ; `EnemyKilled { entity, score }` ; `NavGrids` conserve les `EnemySpec` ; `reset_session`/`reset_run_flags` fusionnés ; attributs clippy (`too_many_arguments`, `collapsible_if`). | M0/M1/M3 |
| 2026-12-27 | M3 | Ramassages : noyau `core/src/pickups.rs` (butin par archétype, `roll_drop`, `Pickup`, `try_collect`, 8 tests → **86 passed, 0 failed**) ; application `game/src/pickups.rs` (objets au sol sur `EnemyKilled`, ramassage automatique, message HUD), champs `kind`/`position` rétablis dans `EnemyKilled`. Écrit sans compiler. | M3 |
| 2026-12-27 | M3/M4 | Application (écrite sans compilation) : mode Survie (menu SURVIE/ENTRAINEMENT, `survival.rs`, `enemies.rs`, `stats.rs`), dégâts joueur, écran « ELIMINE » + relance, HUD vague + flash de dégâts, visée ADS (clic droit). `rustfmt` OK ; à compiler et tester. | M3/M4 |
| 2026-12-27 | M2 | Assets : conversion via le site web `almighty.you/fbx-to-glb` (2 modèles gratuits par jour, sans Blender) de `Pistol_01.fbx` et `Rifle_01.fbx` avec leurs textures → `Assets/game/models/weapons/pistol_01.glb` (4 maillages, 6 os, 1 texture, 0 animation) et `rifle_01.glb` (7 maillages, 10 os, 1 texture, 0 animation). Noms de textures attendus par les FBX notés dans `tools/asset_pipeline/manifest.json` (`fbx_texture_name`). SMG, pompe, bras, FX et kit blockout restent à convertir. | M2 |
| 2026-12-27 | M2 | Vue d'arme (`weapons.rs`) : pistolet et fusil affichent leur GLB (`WorldAssetRoot`, `GltfAssetLabel::Scene(0)`, sampler nearest forcé via `GltfLoaderSettings`) à la place des cubes ; repli sur les cubes tant que le GLB n'est pas chargé, s'il manque ou s'il est illisible (avertissement unique). SMG et fusil à pompe : cubes inchangés. `rustfmt` OK ; écrit sans compiler ; placement (`PISTOL_GLB_OFFSET`, `RIFLE_GLB_OFFSET`) à régler au playtest. | M2 |
| 2026-12-27 | M2 | Vue d'arme (`weapons.rs`) : ressource `FailedViewmodelGlbs` — un GLB dont le chargement a échoué est mémorisé. Au rééquipement, `sync_viewmodel` ne redemande pas le chargement et `apply_glb_viewmodel` ne rejournalise pas l'avertissement ; les cubes restent le repli. Mémoire conservée jusqu'au redémarrage du jeu. `rustfmt` OK ; écrit sans compiler. | M2 |
| 2026-12-27 | M2 | Assets : `almighty.you` bloqué (quota de 2 modèles gratuits par jour épuisé). Conversion de `SMG_01.fbx` et `Shotgun_01.fbx` (avec une copie renommée de l'albedo : `SmallSMG_Albedo.png`, `Shotgun_Albedo.png`) via le site web `mint.gg/fbx-to-glb` (réglage « Units in the file » = Centimeters, sinon modèle 100 fois trop grand ; FBX et texture sélectionnés ensemble). GLB vérifiés par lecture binaire : SMG = 6 maillages, 2 877 triangles, 6 peaux de 7 os, texture PNG 512 × 512 intégrée, 0,722 m de long, canon vers +X ; pompe = 5 maillages, 1 668 triangles, 5 peaux de 6 os, texture PNG 512 × 512 intégrée, 0,943 m de long, canon vers -X ; 0 animation dans les deux (les FBX modèle n'en contiennent pas ; les animations du pack sont dans des FBX séparés, armature seule). Animations testées à part : `mint.gg` conserve le clip `Slide` (1 canal, 2 clés, 1,0 s) de son échantillon `animated-triangle.fbx` ; `SupaVoxel` conserve le clip `Nod` (12 canaux, 2,04 s) de son échantillon ; les deux sites refusent `SMG_01_Fire.fbx` (armature sans maillage : « This file has no geometry to convert. » / « contains no geometry »). Matériau des deux GLB réécrit comme le pistolet et le fusil (chunk JSON seul : `doubleSided`, plus de `baseColorFactor` 0,604 ni de `KHR_materials_emissive_strength`) → `Assets/game/models/weapons/smg_01.glb` (639 016 o) et `shotgun_01.glb` (523 684 o). Non chargés dans Bevy (application non compilée). | M2 |
| 2026-12-27 | M2 | Vue d'arme (`weapons.rs`) : la SMG et le fusil à pompe affichent aussi leur GLB (`SMG_VIEWMODEL_GLB`, `SHOTGUN_VIEWMODEL_GLB`, `SMG_GLB_OFFSET`, `SHOTGUN_GLB_OFFSET`, fonctions `muzzle_plus_x_rotation` / `muzzle_minus_x_rotation` ; `GlbViewmodelSpec` et `PendingGlbViewmodel` portent la rotation) ; repli cubes et `FailedViewmodelGlbs` inchangés. `rustfmt` OK ; écrit sans compiler ; placements à régler au playtest. | M2 |

> À chaque fin de tâche notable : ajouter une ligne (date, jalon, fait, résultat des tests/run, éventuels réglages d'équilibrage avant/après).
