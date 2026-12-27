# IRONWAKE — Document de conception du jeu

> **Statut :** pré-production / fondations (M0), vertical slice (M1 partiel) et mode Survie + ramassages (M3 — code écrit, à compiler et valider en jeu)
> **Version du document :** 0.6 — décembre 2026
> **Documents liés :** [`02-architecture-technique.md`](02-architecture-technique.md) · [`03-plan-developpement.md`](03-plan-developpement.md)

Ce document décrit **ce qu'est IRONWAKE** : la vision, les règles de jeu, les valeurs d'équilibrage et le ressenti visé.
Les valeurs chiffrées reproduisent exactement celles du code (`crates/core/src/catalogue.rs`) et des fichiers de données (`Assets/game/data/weapons/*.weapon.ron`), vérifiées par un test automatique.
Quand ce document et le code diffèrent, le code fait foi ; il faut alors corriger le document.

---

## 1. Fiche d'identité

| Élément | Valeur |
|---|---|
| Titre de travail | **IRONWAKE** (nom de code des crates : `ironwake`, `ironwake-core`) |
| Genre | FPS rétro solo, tir par projectiles instantanés (hitscan), arène et vagues |
| Moteur | Bevy 0.20.1 (Rust, édition 2024) |
| Plateformes visées | Windows, Linux, macOS (desktop) ; 1280×720 par défaut, redimensionnable |
| Session type | 5 à 10 minutes (une « run » de survie) |
| Public | Joueurs de FPS rapides, amateurs de rétro low-poly, développeurs curieux |
| Inspirations (ressenti uniquement) | FPS d'arène des années 1990–2000 : vitesse, armes lisibles, feedback sec. Aucune reprise d'univers ni de contenu existant. |
| État actuel | Vertical slice + mode Survie : menu (SURVIE / ENTRAINEMENT / QUITTER) → chargement → arène blockout → 4 armes (visée ADS au clic droit) → cibles d'entraînement ou vagues d'ennemis → HUD → pause → écran de fin de partie (code M3 non encore compilé, voir doc 03) |
| Assets fournis | Retro Weapons Pack (4 armes, bras animés, FX, projectiles) + kit blockout — voir § 9 et doc 02 § 7 |

### Ce que le jeu est

- Un FPS nerveux, lisible et **immédiatement jouable** : on lance, on choisit un mode (SURVIE ou ENTRAINEMENT), on bouge et on tire en moins de cinq secondes.
- Un jeu **à armes à rôle clair** : chaque arme a une identité (précision, polyvalence, cadence, puissance courte portée).
- Un projet **pensé pour grandir** : règles pures testées, données hors code, assets convertis par un pipeline reproductible.

### Ce que le jeu n'est pas (à ce stade)

- Pas un jeu à monde ouvert, pas un jeu narratif.
- Pas un jeu multijoueur en M1–M6 (le coop est étudié en M7, voir doc 03).
- Pas un jeu compétitif : pas de classement, pas de matchmaking.

---

## 2. Vision et piliers de conception

### 2.1 Vision

> **« Entrer dans l'arène, comprendre la menace en une seconde, et répondre avec l'arme juste. »**

IRONWAKE mise sur trois sensations : **la vitesse contrôlée**, **la précision récompensée** et **le retour immédiat de chaque action**.

### 2.2 Les quatre piliers

| Pilier | Signification concrète | Traduction dans le projet |
|---|---|---|
| **1. Réactivité** | Le joueur agit, le jeu répond à la frame suivante. Pas de flottement, pas d'animation qui « mange » l'entrée. | Déplacement en pas fixe 64 Hz, caméra souris en `Update`, tir et rechargement pilotés par une machine à états sans attente superflue. |
| **2. Identité des armes** | Quatre armes, quatre rôles. Le joueur doit choisir en fonction de la distance et du rythme. | Quatre fiches d'équilibrage distinctes (cadence, dispersion, recul, chute de dégâts), voir § 5. |
| **3. Lisibilité et feedback** | Chaque tir touché se voit (viseur), s'entend (M4), se ressent (recul caméra, éclair de bouche). | Hitmarker orange/rouge, éclair de bouche, recul avec retour, HUD à gros chiffres, cibles qui tombent puis réapparaissent. |
| **4. Base qui évolue** | Ajouter une arme, un ennemi, une arène ne doit pas demander de réécrire le jeu. | Noyau `ironwake-core` sans Bevy et testé, plugins Bevy par domaine, données RON, arène blockout générée depuis une seule description. |

### 2.3 Anti-objectifs

- **Pas de « jank » assumé** : le rétro porte sur le style (low-poly, textures en 64–512 px, filtrage au plus proche), pas sur la précision des commandes.
- **Pas de surcharge** : le HUD montre quatre informations (vie, arme, munitions, viseur) et rien de plus.
- **Pas de fonctionnalité avant sa fondation** : le multijoueur, les ragdolls ou les shaders custom attendent que la boucle solo soit solide.

---

## 3. Boucle de jeu

### 3.1 Boucle moment par moment (2 à 10 secondes)

```
   ┌──────────────────────────────────────────────────────────────────────┐
   │  OBSERVER   →   SE DÉPLACER   →   CHOISIR L'ARME   →   VISER / TIRER │
   │     ▲                                                      │         │
   │     └────────────  FEEDBACK (hitmarker, recul, cible)  ◄───┘         │
   │                        │                                             │
   │                        └── chargeur vide → SE METTRE À COUVERT /    │
   │                            RECHARGER (R)                             │
   └──────────────────────────────────────────────────────────────────────┘
```

- **Observer** : lire la position des cibles et le décor (piliers, caisses).
- **Se déplacer** : sprinter sur les lignes dégagées, s'accroupir pour stabiliser et réduire sa silhouette, sauter pour franchir un couvert bas.
- **Choisir l'arme** : pistolet pour la précision mobile, fusil pour la polyvalence, SMG pour la pression à courte portée, fusil à pompe pour un burst dévastateur au contact.
- **Tirer** : clic gauche ; le mode automatique permet de maintenir la gâchette.
- **Gérer le chargeur** : recharger avant le vide (R) ou subir le rechargement automatique après un « clic » à vide.
- **Lire le retour** : le viseur clignote orange sur une touche, rouge sur une élimination ; la caméra recule puis revient.

### 3.2 Boucle de mission (5 à 10 minutes) — cible M3

1. **Entrée** dans l'arène « Hangar 01 » (ou une variante).
2. **Vagues successives** d'ennemis de difficulté croissante (budget de points, voir § 6.4).
3. **Pauses courtes** entre les vagues (4 s de répit) : les ennemis éliminés lâchent parfois des munitions ou des soins, à ramasser au sol (voir § 6.5).
4. **Fin de run** : mort du joueur ou vague finale repoussée → **écran de résultats** (temps, éliminations, précision, dégâts encaissés, score).
5. **Rejouer** : relance immédiate depuis le même écran.

> **État actuel (M3, code écrit non compilé) :** vagues infinies (pas de vague finale), résultats affichés à la mort du joueur, ramassages de munitions et de soins lâchés par les ennemis (noyau testé, voir § 6.5) ; 4 s de répit entre vagues et 2 s avant la première.

### 3.3 Boucle méta (M5 et au-delà)

- Déblocage progressif de défis (précision, vitesse, sans dégâts) et de variantes d'armes.
- Aucun système de progression payante, aucune monétisation.

---

## 4. Le joueur

### 4.1 Paramètres de déplacement (contrôleur cinématique)

Le joueur est une boîte verticale (position = pieds). Les valeurs ci-dessous sont celles de `MoveConfig::default()` (`crates/core/src/movement.rs`) et s'appliquent en pas fixe de **1/64 s**.

| Paramètre | Valeur | Commentaire |
|---|---|---|
| Demi-largeur | 0,35 m | Boîte de 0,70 m de large |
| Hauteur debout | 1,80 m | |
| Hauteur accroupie | 1,15 m | Se baisser est immédiat ; se relever exige de la place au-dessus de la tête |
| Hauteur des yeux | hauteur − 0,16 m | 1,64 m debout, 0,99 m accroupi |
| Vitesse de marche | 5,2 m/s | Diagonale normalisée : pas de bonus de vitesse en biais |
| Vitesse de sprint | 7,4 m/s | Vers l'avant uniquement, sans strafe (inclinaison latérale < 0,5) |
| Vitesse accroupie | 2,6 m/s | |
| Accélération au sol | 70 m/s² | Accélération et freinage : arrêt complet en ~0,07 s |
| Accélération aérienne | 18 m/s² | Contrôle aérien limité mais présent |
| Gravité | 24 m/s² | Chute plus franche que la gravité réelle (ressenti arcade) |
| Vitesse de saut | 8,0 m/s | Hauteur maximale ≈ 1,27 m (assez pour les caisses de 0,60 m et le couvert central de 1,2 m ; pas pour les caisses de 1,5 m) |
| Vitesse de chute max | 60 m/s | |
| Multiplicateur d'arme | 0,90 à 1,00 | Appliqué aux trois vitesses (voir § 5) |

**Règles associées**

- Le joueur ne peut pas se déplacer à travers un bloc : la résolution se fait axe par axe (X, Y, Z) contre les boîtes du décor.
- **Pas encore d'escaliers ni de rampes** : les blocs bas de l'arène (caisses de 0,60 m, couvert central de 1,2 m) se franchissent au saut (hauteur maximale ≈ 1,27 m) ; les caisses de 1,5 m et 2,0 m ne se sautent pas. Les rampes et l'escalade exigent la physique de la phase M3/M6 (doc 03).
- En l'air, la gravité s'applique toujours ; toucher le sol remet `on_ground` à vrai et autorise un nouveau saut.

### 4.2 Visée et caméra

| Paramètre | Valeur | Source |
|---|---|---|
| Champ de vision | 75° **vertical** (≈ 102° horizontal en 16:9) | `UserSettings::fov_deg` |
| Sensibilité souris | 0,12° par pixel | `UserSettings::mouse_sensitivity` |
| Inversion Y | désactivée par défaut | `UserSettings::invert_y` |
| Tangage max | ±89° | `camera.rs` |
| Retour du recul | décroissance exponentielle, 7 par seconde | `camera.rs` |
| Plans de coupe | 0,05 m / 250 m | `player.rs` |

- La souris est **verrouillée et masquée** en jeu ; Échap la libère et met la partie en pause.
- La caméra est une enfant du joueur : le joueur porte le lacet (rotation Y), la caméra porte le tangage (rotation X) et le recul.

### 4.3 Santé et mort

| Élément | Valeur M1 | Évolution prévue |
|---|---|---|
| Vie du joueur | 100 PV | Soins au sol en M3 |
| Régénération | aucune | À trancher au playtest (M3) |
| Mort | implémentée en Survie (code écrit, M3) : à 0 PV, écran « ELIMINE » (vague, éliminations, score, temps, précision), boutons REJOUER / MENU ; en Entraînement, aucun ennemi ne peut blesser le joueur | Écran de fin de run, relance immédiate |
| Invulnérabilité après réapparition | — (pas de réapparition en cours de run : REJOUER relance une partie neuve) | 1,5 s si une réapparition est ajoutée (M4+) |

---

## 5. Les armes

### 5.1 Tableau comparatif (valeurs de référence)

| Arme | Emplacement | Chargeur / réserve | Dégâts | Projectiles | Cadence | Intervalle | Rechargement | Dispersion | Dispersion visée | Recul / tir | Portée | Chute dès | Mode | Vitesse |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **P-12 Sidearm** (pistolet) | 1 | 12 / 60 | 26 | 1 | 360 tr/min | 0,167 s | 1,5 s | 0,9° | ×0,50 | 2,2° | 40 m | 18 m | Semi | ×1,00 |
| **AR-7 Vanguard** (fusil) | 2 | 30 / 150 | 24 | 1 | 600 tr/min | 0,100 s | 3,3 s | 0,7° | ×0,35 | 1,3° | 70 m | 35 m | Auto | ×0,92 |
| **K-9 Wasp** (SMG) | 3 | 32 / 160 | 15 | 1 | 850 tr/min | 0,071 s | 2,75 s | 1,6° | ×0,60 | 0,9° | 30 m | 12 m | Auto | ×0,97 |
| **M-4 Breaker** (fusil à pompe) | 4 | 6 / 30 | 9 × 8 plombs | 8 | 75 tr/min | 0,800 s | 3,2 s | 4,0° | ×0,80 | 5,0° | 18 m | 6 m | Semi | ×0,90 |

Notes de lecture :

- **Dégâts** : par projectile. Le fusil à pompe inflige 8 × 9 = 72 dégâts si tous les plombs touchent (une cible d'entraînement a 60 PV : un tir au contact suffit).
- **Chute de dégâts** : pleins jusqu'à « Chute dès », puis linéaires jusqu'à 50 % à la portée maximale, au-delà desquels le projectile n'existe plus. Exemple fusil : 24 à 35 m → 18 à 70 m → 12 au-delà.
- **Dispersion** : cône de demi-angle en degrés (échantillonnage uniforme dans un disque). La colonne « Dispersion visée » est le multiplicateur appliqué quand la visée (clic droit maintenu) est active : la visée est implémentée (FOV ×0,8, sensibilité ×0,7, vue d'arme recentrée).
- **Recul** : ajouté au tangage à chaque tir, puis ramené vers zéro (7/s). Le pistolet monte de 2,2° par tir, le fusil à pompe de 5,0°.
- **Vitesse** : multiplicateur appliqué à la marche, au sprint et au déplacement accroupi quand l'arme est équipée.
- **Rechargement** : un rechargement en cours bloque le tir ; tirer à vide déclenche un rechargement automatique si la réserve contient des munitions. Les munitions en trop ne sont pas « perdues » : seule la quantité nécessaire est puisée dans la réserve.

### 5.2 Rôle et ressenti de chaque arme

#### P-12 Sidearm — le pistolet fiable
- **Rôle** : arme de mobilité et de précision. Vitesse pleine (×1,00), cadence modérée (semi), faible recul, recharge rapide (1,5 s).
- **Quand l'utiliser** : cibles à moyenne distance, finir une cible à 1 PV, se déplacer vite entre deux couverts.
- **Ressenti visé** : « clic net, montée légère, remise en joue rapide ».
- **Assets** : `Pistol_01.fbx` (5 os : Main, Slide, Hammer, Trigger, Magazine), animation de rechargement de 1,42 s ; clip de bras `pistol_reload` de 1,50 s → la durée de rechargement du jeu (1,5 s) est calée sur l'animation des bras.

#### AR-7 Vanguard — le fusil polyvalent
- **Rôle** : arme de référence à moyenne et longue portée. 600 tr/min, dispersion faible, bonne portée (70 m), recul modéré.
- **Quand l'utiliser** : la majorité du temps ; gère les cibles lointaines (cibles du fond de l'arène à 20 m) et les rafales contrôlées.
- **Ressenti visé** : « rafale lisible, montée régulière, récompense le contrôle de la gâchette ».
- **Assets** : `Rifle_01.fbx` (9 os), `rifle_reload` 3,29 s → rechargement 3,3 s ; `rifle_fire` 0,46 s (plus long que l'intervalle de 0,10 s : la vue d'arme devra superposer l'animation de tir sans bloquer la cadence, voir doc 02 § 7.6).

#### K-9 Wasp — le SMG agressif
- **Rôle** : pression à courte portée. 850 tr/min, 32 balles, mais dispersion élevée (1,6°) et chute rapide (dès 12 m).
- **Quand l'utiliser** : dans les 10 premiers mètres, contre les groupes (M3), en mouvement.
- **Ressenti visé** : « arrosoir contrôlable, ça pique de près, ça s'essouffle de loin ».
- **Assets** : `SMG_01.fbx` (7 os : Main, Magazine, Trigger, Knob, Stock, Silencer, EjectionCover), `smg_reload` 2,29 s, `smg_fire` 0,12 s. Le rechargement de jeu est fixé à 2,75 s pour correspondre à l'animation des bras (`smg_reload` 2,75 s).

#### M-4 Breaker — le fusil à pompe
- **Rôle** : burst dévastateur au contact, punitif à distance. 8 plombs, 72 dégâts au contact, cadence lente (0,8 s), recul fort (5°), recharge longue.
- **Quand l'utiliser** : coin de caisse, entrée de couloir, finir un ennemi proche ou « Colosse » (M3).
- **Ressenti visé** : « boum, la cible tombe, on recule, on repompe ».
- **Assets** : `Shotgun_01.fbx` (6 os), `shotgun_fire` 0,96 s ; rechargement **balle par balle** dans les assets (bras : `shotgun_reload_start` 0,42 s, `shotgun_reload_step` 0,67 s, `shotgun_reload_end` 1,33 s ; arme : `ReloadStep`, `ReloadEnd`). En M1 : rechargement global simplifié de 3,2 s. En M4 : rechargement par étapes (0,42 s + 1 × 0,67 s par balle + 1,33 s), interruptible en tirant.

### 5.3 Équilibrage : intentions et leviers

| Intention | Levier principal | Où l'ajuster |
|---|---|---|
| Le pistolet reste utile même avec le fusil | Rechargement court, précision en mouvement, vitesse ×1,00 | `pistol.weapon.ron` |
| Le fusil ne domine pas partout | Recul cumulé, dispersion, rechargement long (3,3 s) | `rifle.weapon.ron` |
| La SMG récompense l'agressivité | Dégâts faibles par balle, chute rapide, cadence élevée | `smg.weapon.ron` |
| Le fusil à pompe reste un choix risqué | Cadence 0,8 s, 6 coups, portée réelle ~10 m | `shotgun.weapon.ron` |
| Les munitions créent de la tension | Réserves = 3 à 5 chargeurs ; ramassages en M3 | `reserve_max` + table de butin |

**Méthode** : toute modification d'équilibrage se fait dans les fichiers RON (source de vérité), puis dans `crates/core/src/catalogue.rs` et le test `ron_data_files_match_builtin_fallback` garantit qu'ils restent identiques. On note la modification et la raison dans le journal du doc 03.

### 5.4 Évolutions prévues des armes

| Fonctionnalité | Jalon | Détail |
|---|---|---|
| Visée (ADS) | M4 (implémentée partiellement) | **Fait** : clic droit maintenu ⇒ FOV ×0,8 (transition ≈ 0,1 s), sensibilité ×0,7, dispersion × multiplicateur ADS, vue d'arme recentrée. **Reste** : transitions `aim_start` / `aim_end` des bras (M2/M4) |
| Rechargement par étapes | M4 | Fusil à pompe uniquement : état `ReloadingStep` dans le noyau |
| Munitions par type | M4 | `AmmoType` (9 mm, 5,56, cartouches) ; en M3, les boîtes de munitions sont universelles (chargeurs de l'arme équipée, voir § 6.5) |
| Armes supplémentaires | M6 | Nouvelle entrée `WeaponId`, nouvelle fiche RON, nouveaux clips ; le reste du code ne change pas |
| Alt-fire | M8 (option) | Non prévu dans le noyau M1 |

---

## 6. Ennemis et combat (M3 — code écrit, à valider en jeu)

### 6.1 Cibles d'entraînement (mode Entraînement)

| Élément | Valeur | Source |
|---|---|---|
| Nombre | 3 | `ironwake_core::level::target_positions()` |
| Positions | (−7, 0, −10), (0, 0, −11), (7, 0, −10) | idem |
| Taille | boîte 0,8 × 1,8 × 0,8 m | `enemies.rs` |
| Vie | 60 PV | `enemies.rs` |
| Réapparition | 2,5 s après élimination | `enemies.rs` |
| Comportement | immobiles ; à terre (aplaties) quand elles sont mortes | `combat.rs` |
| Rendu | orange émissif (`srgb(0.95, 0.45, 0.10)` + émission) | `enemies.rs` |

Les tirs sont bloqués par le décor : une cible derrière un pilier ou une caisse ne peut pas être touchée.
Ces cibles n'existent qu'en mode **Entraînement**. En mode **Survie**, elles sont remplacées par les ennemis du § 6.2 (aucune cible fixe).

### 6.2 Archétypes (implémentés)

| Ennemi | Rôle | Vie | Vitesse | Dégâts | Portée | Préparation / récupération | Coût de vague | Score |
|---|---|---|---|---|---|---|---|---|
| **Rôdeur** (`stalker`) | Mêlée rapide, force le déplacement | 60 | 4,8 m/s | 12 / coup | 1,7 m | 0,35 s / 0,65 s | 1 | 10 |
| **Tireur** (`shooter`) | Pression à distance | 45 | 2,7 m/s | 9 / tir instantané | 15 m | 0,55 s / 1,20 s | 2 | 15 |
| **Colosse** (`brute`) | Mur de vie, teste la puissance de feu | 260 | 2,0 m/s | 28 / coup | 2,3 m | 0,75 s / 1,25 s | 4 | 40 |

Source : `crates/core/src/enemy.rs` (`builtin_enemy_specs`, cohérence vérifiée par test). Boîtes : Rôdeur et Tireur 0,8 × 1,8 m, Colosse 1,3 × 2,4 m. Couleurs blockout (`enemies.rs`) : Rôdeur rouge, Tireur jaune, Colosse bleu. Portée de vue : 40 m pour les trois. Le Tireur tire en instantané (hitscan, bloqué par le décor) : le champ `projectile_speed` (24 m/s) du noyau est réservé à un futur projectile visible (M4).

### 6.3 Intelligence artificielle (implémentée)

- **Machine à états** par ennemi (`EnemyBrain`, noyau testé) : `Idle` (repos ou trace perdue) → `Chase` (poursuite) → `Windup` (préparation, immobile) → `Recover` (récupération, immobile) → `Dead` ; la cible est perçue à portée de vue (40 m) et avec ligne de vue.
- **Perception** : distance horizontale + ligne de vue (rayon entre les yeux de l'ennemi et ceux du joueur contre les colliders de l'arène) ; sans vue, l'ennemi rejoint la dernière position connue puis revient au repos.
- **Déplacement** : grille de navigation dérivée des blocs blockout (cellules de 0,5 m, une grille par archétype selon rayon et hauteur), A* à 8 directions sans coupe de coin, chemin lissé, glissement contre les colliders (`slide_move`).
- **Séparation** : non implémentée dans cette première version (les ennemis peuvent se superposer brièvement).
- **Physique** : non retenue pour l'instant (ADR-006) : ennemis cinématiques ; Avian/Rapier reste à l'étude pour les débris et objets dynamiques (M4+).

### 6.4 Directeur de vagues (implémenté)

- **Budget de points** : la vague *n* dispose de `3 + 2·(n − 1)` points (3, 5, 7, …) ; Rôdeur = 1, Tireur = 2, Colosse = 4 (`WaveConfig::default`, `crates/core/src/waves.rs`).
- **Flux** : 10 ennemis actifs au maximum ; une apparition au plus toutes les 0,9 s.
- **Points d'apparition** : 7 emplacements candidats (`crates/game/src/survival.rs`), choisis de préférence à au moins 7 m du joueur et toujours sur une cellule marchable de l'archétype.
- **Rythme** : 2 s avant la première vague, 4 s de répit entre deux vagues ; annonce sonore et visuelle en M4.

### 6.5 Ramassages (M3 — noyau testé, application non compilée)

Chaque ennemi éliminé en Survie peut lâcher **un objet au plus**, à l'endroit de sa mort : une boîte de munitions (jaune) ou une trousse de soin (verte). Un seul tirage aléatoire par élimination (`crates/core/src/pickups.rs`, graine fixe pour la reproductibilité).

| Ennemi | Chance de soin | Soin | Chance de munitions | Munitions | Chance totale |
|---|---|---|---|---|---|
| Rôdeur | 5 % | 15 PV | 25 % | 1 chargeur | 30 % |
| Tireur | 8 % | 15 PV | 34 % | 1 chargeur | 42 % |
| Colosse | 25 % | 25 PV | 45 % | 2 chargeurs | 70 % |

- **Munitions** : ajoutées à la réserve de **l'arme équipée** au moment du ramassage : 1 chargeur = `magazine_size` cartouches (12 pistolet, 30 fusil, 32 SMG, 6 pompe), sans dépasser `reserve_max`. La boîte n'est consommée que si au moins une cartouche est ajoutée.
- **Soin** : rend les PV indiqués sans dépasser 100 ; la trousse reste au sol si le joueur est déjà au maximum.
- **Ramassage** : automatique au passage, à moins de 1,15 m horizontalement (sauter au-dessus suffit) ; la santé et la réserve de l'arme changent immédiatement, le HUD affiche « MUNITIONS +n » ou « SOIN +n » pendant 1,4 s.
- **Disparition** : un objet non ramassé disparaît après 25 s ; 16 objets au maximum au sol (les butins suivants ne sont pas lâchés).
- **Rôle** : obligent le joueur à quitter le couvert pour aller chercher de quoi tenir la vague suivante ; les munitions récompensent l'usage de l'arme active.

---

## 7. Niveau : l'arène « Hangar 01 »

### 7.1 Plan (vue de dessus, −Z en haut)

L'arène est entièrement décrite dans `ironwake_core::level::blockout_arena()`. Le rendu et la collision utilisent la même liste de blocs : impossible qu'un mur visuel ne bloque pas.

```
                  z = -15  (mur nord, face intérieure)
     ┌───────────────────────────────────────────────────┐
     │                                                   │
     │     [C]             [C]             [C]           │   C = cible d'entraînement
     │    -7,-10           0,-11           7,-10        │
     │                                                   │
     │          █                   █                    │   █ = pilier 1×4×1 m
     │        -5,-5                5,-5                  │
     │                                                   │
     │                    ▄▄▄▄▄                          │   ▄ = couvert central 2×1,2×1 m
     │                     0,0                           │
     │                                                   │
     │   ████                                  ████      │   ████ = caisse 3×1,5×2 m
     │  -9,4                                   9,4       │
     │                                                   │
     │  ███                                 ███          │   ███ = caisse 2×2×1 m
     │ -6,9                                 6,9          │
     │                     ★                             │   ★ = apparition joueur (0, 0, 10), regard −Z
     └───────────────────────────────────────────────────┘
                  z = +15  (mur sud, face intérieure)
```

### 7.2 Dimensions et blocs

| Élément | Nombre | Taille (L × H × P) | Position (centre) | Rôle |
|---|---|---|---|---|
| Sol | 1 | 30 × 0,5 × 30 m (dessus à y = 0) | (0 ; −0,25 ; 0) | Surface de jeu |
| Murs | 4 | 32 × 5 × 1 m (ou 1 × 5 × 32) | ±15,5 m | Périmètre infranchissable |
| Piliers | 2 | 1 × 4 × 1 m | (±5 ; 2 ; −5) | Couverts hauts, cassent les lignes de tir |
| Couvert central | 1 | 2 × 1,2 × 1 m | (0 ; 0,6 ; 0) | Couvert bas, franchissable au saut |
| Caisses latérales | 2 | 3 × 1,5 × 2 m | (±9 ; 0,75 ; 4) | Couverts de flanc |
| Caisses arrière | 2 | 2 × 2 × 1 m | (±6 ; 1 ; 9) | Protègent l'apparition |
| Apparition joueur | 1 | — | (0 ; 0 ; 10), lacet 0 (regarde −Z) | Point de départ |

### 7.3 Intentions de level design

- **Ligne de vue longue** : de l'apparition (z = 10) jusqu'aux cibles (z = −10 à −11), soit 20–21 m — le fusil exprime sa portée, le pistolet reste viable, la SMG montre ses limites.
- **Deux piliers** à z = −5 obligent à choisir un couloir (gauche, centre, droite) pour approcher.
- **Couvert central** : permet de recharger à couvert ou de sauter par-dessus.
- **Caisses arrière** : coin sûr relatif ; le joueur peut s'y adosser pour recharger.
- **Symétrie** : lecture immédiate, mémorisation rapide, bon terrain d'entraînement pour l'IA.

### 7.4 Évolutions du niveau

| Jalon | Évolution |
|---|---|
| M2 | Remplacer les cubes procéduraux par le kit blockout converti (`blockout_kit.glb`) tout en gardant les mêmes `Aabb` |
| M3 | Points d'apparition ennemis (7 candidats), grille de navigation dérivée des blocs — **fait** |
| M6 | Hangar 02 : rampes, mezzanine, 40 × 40 m ; nécessite rampes/escaliers (physique ou step-up) |

---

## 8. Interface (HUD) et feedback

### 8.1 Éléments du HUD en jeu

| Élément | Emplacement | Contenu | Source |
|---|---|---|---|
| Viseur | Centre | `+` (34 px) ; orange sur touche, rouge sur élimination | `ui/hud.rs` |
| Indicateur de rechargement | Sous le viseur | « RECHARGEMENT... » visible pendant le rechargement | `ui/hud.rs` |
| Vie | Bas gauche | « VIE 100 » + barre horizontale (220 × 10 px) | `ui/hud.rs` |
| Arme | Bas droite | Nom de l'arme (18 px, gris clair) | `ui/hud.rs` |
| Munitions | Bas droite | « chargeur / réserve » en 34 px | `ui/hud.rs` |
| Aide | Bas centre | « Echap : pause » (13 px) | `ui/hud.rs` |
| Bandeau de vague | Haut centre | « VAGUE n   ELIMINES m » (20 px, visible en Survie dès la vague 1) | `ui/hud.rs` |
| Flash de dégâts | Plein écran | Voile rouge bref (opacité ≤ 0,38) quand le joueur est touché | `ui/hud.rs` |
| Message de ramassage | Bas centre, au-dessus de l'aide | « MUNITIONS +n » ou « SOIN +n » (18 px, vert clair, 1,4 s) | `ui/hud.rs` |

### 8.2 Écrans

| Écran | Contenu | Notes |
|---|---|---|
| **Menu principal** | Titre « IRONWAKE » (92 px, orange), sous-titre, boutons **SURVIE**, **ENTRAINEMENT** et **QUITTER**, rappel des commandes | Caméra 2D dédiée, fond sombre uni |
| **Chargement** | « CHARGEMENT... », barre décorative, une astuce parmi 5 (rotation par temps écoulé) | `ui/loading.rs` ; le chargement des 4 fichiers RON est quasi instantané (délai de sécurité 5 s) |
| **Pause** | Superposition sombre, titre « PAUSE », boutons **REPRENDRE** et **RETOUR AU MENU**, rappel « Echap : reprendre » | Le monde reste en place, gelé ; le curseur est libéré |
| **Fin de partie (Survie)** | Superposition « ELIMINE », 5 lignes (vague atteinte, éliminations, score, temps, précision), boutons **REJOUER** et **MENU** | `ui/game_over.rs` ; le monde est gelé, le curseur est libéré ; REJOUER repasse par `Loading` |

> **Note police :** Bevy embarque une police par défaut limitée à l'ASCII. Les textes affichés à l'écran sont donc volontairement sans accents (« Echap », « retro »). Une police pixel avec jeu de caractères français complet (licence OFL) sera intégrée en M2/M5.

### 8.3 Retour (feedback) par action

| Action | Retour immédiat (M1) | Retour prévu (M4) |
|---|---|---|
| Tir | Éclair de bouche (lumière 350 000 lm, 55 ms), recul caméra, son à venir | Flash de bouche texturé, traçante, son par arme, douille éjectée |
| Touche une cible | Viseur clignotant orange (120 ms) | Son d'impact, étincelles/débris, chiffre de dégâts optionnel |
| Élimine une cible | Viseur rouge (220 ms) ; cible d'entraînement aplatie puis réapparue (2,5 s) ; ennemi détruit et compté (score, éliminations) | Son de confirmation, particules de destruction |
| Rechargement | Texte « RECHARGEMENT... », munitions mises à jour à la fin | Sons start/step/end, animation des bras et de l'arme |
| Touche un mur | Aucun (le mur bloque le tir) | Impact, débris (`Wallhit_Debris`) |
| Dégâts reçus | Voile rouge bref (flash de dégâts), vie en baisse dans le HUD ; à 0 PV : écran « ELIMINE » | Direction de l'attaque, son |
| Ramassage | Boîte qui tourne au sol (jaune = munitions, verte = soin) ; message « MUNITIONS +n » / « SOIN +n » (1,4 s) ; vie et munitions du HUD mises à jour | Son de ramassage |
| Changement d'arme | Vue d'arme remplacée (GLB des 4 armes ; cubes en repli), vitesse ajustée | Animation `draw` / `hide` |

### 8.4 Règles de lisibilité

- Quatre informations maximum à l'écran ; pas de minimap, pas de journal de combat en M1.
- Contraste fort texte/fond (texte clair sur fond sombre, accent orange réservé aux actions importantes).
- Le viseur ne masque jamais la cible : un simple `+` fin, sans fond.
- Les retours sont **court et secs** : 120 ms pour une touche, 55 ms pour l'éclair de bouche.

---

## 9. Direction artistique et audio

### 9.1 Direction artistique

| Aspect | Choix | Mise en œuvre |
|---|---|---|
| Style | Rétro low-poly, formes nettes, couleurs franches | Assets fournis (textures 64–512 px) + blockout coloré |
| Filtrage des textures | **Plus proche voisin** (nearest) | `ImagePlugin::default_nearest()` dans `main.rs` ; samplers des GLB forcés en nearest au chargement (`GltfLoaderSettings`) |
| Matériaux | Mats : rugosité 1,0, spéculaire 0,0 | `retro_material()` + recommandations du Readme du pack |
| Éclairage de l'arène | Soleil froid avec ombres + appoint chaud + ambiance bleutée | `level.rs` |
| Post-traitement | Aucun en M1 | Tonemapping et étalonnage en M4 |

### 9.2 Palette

| Rôle | Couleur | Valeur |
|---|---|---|
| Fond du menu | Bleu nuit presque noir | `srgb(0.045, 0.050, 0.070)` |
| Accent principal | Orange rétro | `srgb(1.00, 0.55, 0.12)` |
| Accent clair | Orange pastel | `srgb(1.00, 0.72, 0.30)` |
| Texte | Blanc bleuté | `srgb(0.92, 0.94, 0.98)` |
| Texte secondaire | Gris bleuté | `srgb(0.60, 0.64, 0.74)` |
| Alerte / élimination | Rouge | `srgb(1.00, 0.28, 0.24)` |
| Sol | Anthracite | `srgb(0.10, 0.11, 0.14)` |
| Murs | Bleu-gris | `srgb(0.15, 0.17, 0.24)` |
| Piliers | Sarcelle + émission | `srgb(0.08, 0.30, 0.34)` + émission `(0.0, 0.05, 0.06)` |
| Caisses | Orange terre cuite | `srgb(0.62, 0.34, 0.12)` |
| Cibles | Orange émissif | `srgb(0.95, 0.45, 0.10)` + émission `(0.55, 0.18, 0.02)` |
| Accent des cubes de vue d'arme | Pistolet cyan, fusil vert, SMG jaune, pompe rouge (cubes affichés en attendant le GLB ou en repli s'il manque) | `weapons.rs` |

### 9.3 Vue d'arme

- **Quatre armes** : modèle GLB converti du pack (`Assets/game/models/weapons/pistol_01.glb`, `rifle_01.glb`, `smg_01.glb`, `shotgun_01.glb`, texture intégrée), affiché à la place des cubes sous la caméra. Échelle réelle (0,224 m pour le pistolet, 0,83 m pour le fusil, 0,72 m pour la SMG, 0,94 m pour la pompe), canon vers l'avant (le canon de la pompe pointe vers -X dans son GLB : rotation inverse). Les modèles n'ont pas encore d'animations : seule la position change (visée ADS, recul de la caméra). Le placement fin se règle au playtest (`PISTOL_GLB_OFFSET`, `RIFLE_GLB_OFFSET`, `SMG_GLB_OFFSET`, `SHOTGUN_GLB_OFFSET` dans `weapons.rs`).
- **Cubes** : chaque arme garde son assemblage de 4 à 6 cubes (corps, canon, chargeur, crosse, poignée) avec une couleur d'accent par arme (cyan, vert, jaune, rouge). Les cubes sont affichés en attendant la fin du chargement du GLB ou si le GLB manque.
- **Repli** : si le GLB d'une arme manque ou est illisible, la vue d'arme garde ses cubes et journalise un avertissement ; l'échec est mémorisé jusqu'au redémarrage du jeu, donc un rééquipement ne relance ni le chargement ni l'avertissement (un fichier remis en place n'est réessayé qu'au lancement suivant).

### 9.4 Direction audio (M4)

| Famille | Exemples | Règles |
|---|---|---|
| Armes | Tir pistolet (sec), fusil (craquement), SMG (mitraille), pompe (détonation), culasse vide (clic) | Un son par arme, variations de hauteur aléatoires ±3 % |
| Mécanique | Rechargement (start / step / end), changement d'arme (draw / hide) | Synchronisé sur les événements d'arme et les animations |
| Impacts | Impact sur cible (métal), impact mural (béton), élimination | Déclenché par `HitConfirmed` |
| Joueur | Pas (béton), saut, atterrissage, dégâts | Volume lié à la vitesse |
| Ambiance | Nappe industrielle du hangar, bourdonnement de néons | Boucle de 30–60 s, mixée bas |
| Interface | Survol, clic, pause | Très courts (< 100 ms) |

- Volume général : `UserSettings::master_volume` (0,8 par défaut).
- Format cible : OGG Vorbis (décodé par Bevy) ; WAV pour les sons courts si le budget mémoire le permet.

---

## 10. Progression, modes et portée

### 10.1 Modes

| Mode | Contenu | Jalon |
|---|---|---|
| **Entraînement libre** | Arène Hangar 01, 4 armes, 3 cibles réapparaissant (bouton ENTRAINEMENT) | M1 (actuel) |
| **Survie** | Vagues d'ennemis (3 archétypes), dégâts subis, mort, ramassages de munitions et de soins, écran de résultats (vague, éliminations, score, temps, précision), relance immédiate (bouton SURVIE) | M3 (code écrit) ; annonces de vague en M4 |
| **Défis** | Modificateurs (sans dégâts, pistolet seul, chrono) et déblocages cosmétiques | M6 |
| **Coop 2–4 joueurs** | Optionnel, étude dédiée | M7 (hors périmètre initial) |

### 10.2 Périmètre par jalon (résumé)

| Périmètre | Contenu |
|---|---|
| **M0 (fait)** | Fondations : workspace, noyau testé (86 tests), application Bevy (entraînement libre), HUD, pause, données RON, docs, pipeline d'assets préparé |
| **M1** | Consolidation du vertical slice : réglages du ressenti, écran de chargement, persistance des réglages, build release |
| **M2** | Assets rétro intégrés : GLB des 4 armes et des bras, animations, blockout kit, icônes HUD — **en cours** : GLB des 4 armes affichés dans la vue d'arme (code écrit, non compilé) ; bras, animations, icônes et kit restent à faire |
| **M3** | Ennemis et mode Survie : IA, vagues, dégâts joueur, mort/relance, écran de résultats, ramassages de munitions et de soins (code écrit, non compilé) ; physique dynamique reportée |
| **M4** | Game feel : audio, ADS, rechargement par étapes, particules, écran de résultats |
| **M5** | Progression : défis, réglages complets, accessibilité, sauvegarde versionnée |
| **M6** | Contenu et finition : deuxième arène, équilibrage final, performance, packaging |

Le détail (tâches, critères d'acceptation, estimations, risques) est dans [`03-plan-developpement.md`](03-plan-developpement.md).

### 10.3 Hors périmètre assumé

- Monde ouvert, campagne narrative, cinématiques.
- Économie, boutique, monétisation.
- Éditeur de niveaux intégré (les niveaux sont des données Rust/RON ; un éditeur viendra seulement si le besoin est démontré).
- Support mobile et console (le code reste portable, mais ce n'est pas une cible).

---

## 11. Glossaire

| Terme | Définition |
|---|---|
| **ADS** (aim down sights) | Visée en épaulant l'arme : FOV réduit, dispersion réduite. |
| **AABB** | *Axis-Aligned Bounding Box* : boîte alignée sur les axes, utilisée pour les collisions et les rayons. |
| **Blockout** | Maquette en formes simples (cubes, plans) servant à valider le gameplay avant les assets finaux. |
| **Core** | Crate `ironwake-core` : règles de jeu pures, sans Bevy ni rendu. |
| **ECS** | *Entity Component System* : architecture de Bevy (entités, composants, systèmes). |
| **GLB** | glTF 2.0 binaire : format natif de Bevy pour les maillages, squelettes et animations. |
| **Hitmarker** | Retour visuel (ici le viseur qui clignote) confirmant qu'un tir a touché. |
| **Hitscan** | Tir instantané résolu par un rayon, sans projectile physique. |
| **Message** | Événement global Bevy (`#[derive(Message)]`) lu et écrit par plusieurs systèmes. |
| **Plugin** | Unité d'organisation Bevy qui regroupe composants, ressources et systèmes d'un domaine. |
| **Sprint / runs** | Voyage dans le dépôt : une série de commits liée à un jalon. |
