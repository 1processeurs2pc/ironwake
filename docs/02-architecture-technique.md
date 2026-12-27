# IRONWAKE — Architecture technique

> **Statut :** fondations (M0), consolidation M1 partielle, cœur du jalon M3 (ennemis, vagues, navigation, ramassages) et début M2 (GLB des quatre armes dans la vue d'arme) — le code décrit existe dans le dépôt ; l'application n'a pas été recompilée après ces ajouts (voir doc 03 § 15)
> **Version du document :** 0.6 — décembre 2026
> **Documents liés :** [`01-conception-jeu.md`](01-conception-jeu.md) · [`03-plan-developpement.md`](03-plan-developpement.md)

Ce document décrit **comment le projet est construit** : organisation du workspace, rôle de chaque module, flux de données, format des données de jeu, pipeline des assets fournis (FBX « UE5 » → GLB Bevy), physique, rendu, tests et conventions.
Il est écrit pour qu'un développeur puisse ajouter une arme, un ennemi ou un niveau sans avoir à deviner où aller.

---

## 1. Vue d'ensemble

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│  Assets/ (sources brutes, fournies telles quelles)                               │
│   ├── RetroWeaponsPack/   (FBX, .blend, PNG — 731 Mo)                            │
│   └── BlockoutAssets/     (BasicBlockoutMeshes.fbx)                              │
└───────────────────────────────┬──────────────────────────────────────────────────┘
                                │  tools/asset_pipeline/blender/convert_ue_assets.py
                                │  (Blender headless, manifeste JSON, rapport)
                                ▼
┌──────────────────────────────────────────────────────────────────────────────────┐
│  Assets/game/ (assets runtime, chargés par Bevy)                                 │
│   ├── data/weapons/*.weapon.ron     ← équilibrage (source de vérité)             │
│   ├── models/…/*.glb               ← convertis par le pipeline (M2)              │
│   ├── textures/… , icons/… , audio/… , levels/… , shaders/…                      │
└───────────────────────────────┬──────────────────────────────────────────────────┘
                                │  AssetServer (AssetPlugin { file_path: "Assets" })
                                ▼
┌──────────────────────────────────────────────────────────────────────────────────┐
│  crates/game  (« ironwake ») — application Bevy 0.20.1                           │
│   app_state · input · assets · camera · player · level · weapons · combat …      │
│   Chaque module = un plugin Bevy. Les systèmes échangent par messages/resources. │
└───────────────────────────────┬──────────────────────────────────────────────────┘
                                │  dépendance de crate (aucune dépendance Bevy en retour)
                                ▼
┌──────────────────────────────────────────────────────────────────────────────────┐
│  crates/core  (« ironwake-core ») — règles pures, testables sans GPU             │
│   health · collision · rng · weapon · arsenal · catalogue · movement · level     │
│   enemy · nav · waves · pickups (M3)                                                 │
└──────────────────────────────────────────────────────────────────────────────────┘
```

### Principes d'architecture

1. **Noyau pur, application mince.** Toute règle qui peut être testée sans GPU (santé, tir, rechargement, déplacement, collisions, description de l'arène) vit dans `ironwake-core`, qui ne dépend ni de Bevy, ni du rendu, ni du système de fichiers. L'application Bevy traduit les entrées en intentions, appelle le noyau, puis affiche le résultat.
2. **Un domaine = un module = un plugin.** Chaque fichier de `crates/game/src/` possède son `Plugin` et peut être ajouté, retiré ou remplacé dans `lib.rs` sans toucher aux autres.
3. **Données hors code pour l'équilibrage.** Les caractéristiques des armes vivent dans `Assets/game/data/weapons/*.weapon.ron`. Le code ne contient qu'un repli identique, vérifié par test.
4. **États explicites, nettoyage automatique.** Le flux est `MainMenu → Loading → Playing`. Les entités d'un état portent `DespawnOnExit(état)` : rien ne fuit d'une partie à l'autre. La pause est une ressource (`Paused`), pas un état, pour ne pas détruire le monde.
5. **Communication par messages.** Les modules ne s'appellent pas entre eux : `weapons` émet `ShotsFired`, `combat` émet `HitConfirmed`, le HUD et les FX les consomment. Ajouter un abonné (audio, télémétrie) ne modifie pas l'émetteur.
6. **Une seule source de vérité par concept.** Exemple : l'arène blockout est décrite une fois dans `ironwake_core::level` ; le rendu instancie un cube par `Block`, la collision et les rayons utilisent `Block::aabb()`. Un mur ne peut pas être « traversable à l'œil ».
7. **Le déterminisme d'abord.** Générateur pseudo-aléatoire maison à graine fixe (`rng.rs`), pas de `rand` système dans la simulation, pas d'horloge murale dans les règles.

---

## 2. Stack et versions

| Composant | Version | Rôle / remarque |
|---|---|---|
| Rust | 1.99.0 installé ; MSRV déclaré **1.97.1** | Édition 2024 ; MSRV alignée sur Bevy 0.20.1 |
| Bevy | **0.20.1** (oct. 2026) | Features : `default` (2d, 3d, ui, audio) + `file_watcher` |
| glam | **0.33** | Aligné sur la version utilisée par `bevy_math 0.20.1` (0.33.12) : les `Vec3` du noyau et de Bevy sont le même type |
| serde | 1.0 (derive) | Sérialisation des données de jeu |
| ron | 0.12 | Format des fichiers de données (déjà en dépendance de développement de Bevy) |

Le build n'ajoute **aucune** autre dépendance. Cargo.lock est versionné (résolution `resolver = "3"`).

### Crates candidats pour la suite (versions constatées sur crates.io en décembre 2026, à revérifier avant ajout)

| Besoin | Crate | Version constatée | Jalon envisagé |
|---|---|---|---|
| Physique 3D (personnages, débris, ragdolls) | `avian3d` | 0.8.0 | M3 (alternative : `bevy_rapier3d` 0.37.0) |
| Entrées avancées (contexte, manettes, remappage) | `bevy_enhanced_input` | 0.27.2 | M5 (alternative : `leafwing-input-manager` 0.22.0) |
| Particules GPU | `bevy_hanabi` | 0.20.0 | M4 |
| Inspecteur en jeu | `bevy-inspector-egui` | 0.38.0 | M4 (dev) |
| Chargement d'écrans | `bevy_asset_loader` | 0.28.1 | M2 (optionnel, l'état `Loading` existe déjà) |
| Tweens (UI, caméra) | `bevy_tweening` | 0.17.0 | M4 |
| Audio avancé | `bevy_kira_audio` | 0.27.1 | M4 (optionnel, `bevy::audio` suffit pour démarrer) |
| Réseau coop | `lightyear` 0.31.0 ou `bevy_replicon` 0.45.11 | — | M7 (étude) |

> Règle : on n'ajoute une dépendance que lorsqu'une tâche du plan l'exige, et on la retire si elle ne sert plus. Vérifier la compatibilité avec Bevy 0.20.1 (catégorie « Supported Bevy versions » de Bevy Assets ou `Cargo.toml` du crate) avant de l'inscrire dans `[workspace.dependencies]`.

---

## 3. Arborescence du dépôt

```
.
├── Cargo.toml                       # workspace + profils + dépendances partagées
├── Cargo.lock                       # versions verrouillées
├── rustfmt.toml                     # édition 2024, largeur 100
├── .gitignore
├── .cargo/
│   └── config.toml                  # BEVY_ASSET_ROOT = racine du workspace (cargo run)
├── .github/
│   └── workflows/ci.yml             # CI : fmt, clippy, tests noyau, check app (Windows + Linux)
├── docs/
│   ├── 01-conception-jeu.md         # GDD (ce que le jeu est)
│   ├── 02-architecture-technique.md # ce document
│   └── 03-plan-developpement.md     # jalons, tâches, risques
├── crates/
│   ├── core/                        # crate « ironwake-core » (bibliothèque pure)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs               # modules + ré-exports publics
│   │       ├── health.rs            # PV, dégâts, soins (DamageResult)
│   │       ├── collision.rs         # Aabb, RayHit, ray_hit (slab)
│   │       ├── rng.rs               # xorshift64* déterministe, unit_disc()
│   │       ├── weapon.rs            # WeaponSpec, WeaponState, WeaponEvent, tick()
│   │       ├── arsenal.rs           # Arsenal : emplacements + arme active
│   │       ├── catalogue.rs         # fiches de repli des 4 armes + tests RON
│   │       ├── movement.rs          # MoveConfig, MoveState, MoveInput, step()
│   │       ├── level.rs             # Arena, Block, blockout_arena(), cibles
│   │       ├── enemy.rs             # EnemyKind, EnemySpec, EnemyBrain (M3)
│   │       ├── waves.rs             # WaveConfig, WaveDirector, WaveEvent (M3)
│   │       ├── nav.rs               # NavGrid (A*), lissage, slide_move (M3)
│   │       └── pickups.rs           # Pickup, DropTable, roll_drop, try_collect (M3)
│   └── game/                        # crate « ironwake » (binaire + bibliothèque)
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs              # App::new() : fenêtre, ImagePlugin nearest, AssetPlugin
│           ├── lib.rs               # IronwakePlugin : assemble tous les plugins
│           ├── app_state.rs         # AppState, GameMode, Paused, GameOver, conditions
│           ├── settings.rs          # UserSettings (sensibilité, FOV, volume…)
│           ├── input.rs             # PlayerIntent + lecture clavier/souris + curseur + pause
│           ├── assets.rs            # WeaponAsset, chargeur RON, WeaponCatalogue, état Loading
│           ├── camera.rs            # PlayerCamera, visée, recul, FOV, hauteur des yeux
│           ├── player.rs            # Player, MoveSpeedScale, spawn, pas fixe 64 Hz
│           ├── level.rs             # CurrentArena, rendu blockout, lumières, retro_material()
│           ├── weapons.rs           # WeaponLoadout, EquippedWeapon, tir, vue d'arme (GLB ou cubes)
│           ├── combat.rs            # Vitals, Hurtbox, tirs joueur/ennemis, mort du joueur
│           ├── enemies.rs           # cibles d'entraînement, ennemis (IA), NavGrids, EnemyAssets
│           ├── fx.rs                # éclair de bouche (PointLight temporaire)
│           ├── stats.rs             # RunStats : temps, éliminations, score, précision (M3)
│           ├── survival.rs          # mode Survie : directeur de vagues, apparitions (M3)
│           ├── pickups.rs           # ramassages : butin sur EnemyKilled, objets au sol, HUD (M3)
│           ├── audio.rs             # emplacement réservé (M4)
│           ├── save.rs              # emplacement réservé (M5)
│           └── ui/
│               ├── mod.rs           # UiPlugin
│               ├── theme.rs         # palette, menu_button(), style_buttons()
│               ├── main_menu.rs     # menu + observateurs SURVIE / ENTRAINEMENT / QUITTER
│               ├── loading.rs       # écran de chargement + astuce
│               ├── hud.rs           # HUD en jeu (viseur, vie, arme, vague, dégâts, ramassage)
│               ├── pause.rs         # superposition de pause + observateurs
│               └── game_over.rs     # écran « ELIMINE » + REJOUER / MENU
├── Assets/                          # racine des assets Bevy (voir § 11)
│   ├── BlockoutAssets/              # source brute : BasicBlockoutMeshes.fbx
│   ├── RetroWeaponsPack/            # source brute : armes, bras, FX, Readme.pdf
│   └── game/                        # assets runtime produits/utilisés par le jeu
│       ├── data/weapons/            # pistol/rifle/smg/shotgun.weapon.ron
│       ├── models/{weapons,arms,fx,props}/   # cibles des .glb convertis (M2)
│       ├── textures/{weapons,arms,fx}/       # textures copiées par le pipeline
│       ├── icons/                   # silhouettes HUD (M2)
│       ├── audio/  levels/  shaders/          # réservés
└── tools/
    └── asset_pipeline/
        ├── manifest.json            # sources → sorties, noms canoniques
        ├── blender/
        │   └── convert_ue_assets.py # conversion Blender headless (FBX → GLB)
        └── reports/                 # last_run_report.json (généré, ignoré par git)
```

> Les dossiers vides sont conservés par des fichiers `.gitkeep`.

### Conventions de nommage

| Objet | Convention | Exemple |
|---|---|---|
| Crates | `ironwake-core`, `ironwake` (dossiers `crates/core`, `crates/game`) | — |
| Fichiers Rust | `snake_case` | `app_state.rs`, `weapon.rs` |
| Modules / plugins | `XxxPlugin` dans le module `xxx` | `CombatPlugin` dans `combat.rs` |
| Composants / ressources | PascalCase descriptif (`PlayerIntent`, `WeaponLoadout`) | — |
| Messages | verbe au passé (`ShotsFired`, `HitConfirmed`) | — |
| Assets runtime | `snake_case`, ASCII, préfixe par catégorie | `pistol_01.glb`, `fp_arms_rifle.glb`, `weapon_pistol.png` |
| Données d'arme | `<id>.weapon.ron` | `rifle.weapon.ron` |
| Animations d'armes | noms courts | `fire`, `reload`, `reload_step` |
| Animations de bras | `<arme>_<action>` | `rifle_reload`, `shotgun_reload_step` |
| Textes affichés | ASCII sans accents (police par défaut) | `Echap : pause` |

---

## 4. Crate `ironwake-core` — le noyau

Dépendances : `glam` (maths) et `serde` (données). `ron` uniquement en `dev-dependencies` pour tester les fichiers de données. Aucune entrée/sortie, aucune horloge, aucun accès disque : tout est fonction pure ou méthode sur un état.

### 4.1 `health.rs`

```rust
pub struct Health { current: f32, max: f32 }
pub struct DamageResult { pub dealt: f32, pub killed: bool }
impl Health {
    pub fn new(max: f32) -> Self;
    pub fn current(&self) -> f32;  pub fn max(&self) -> f32;
    pub fn fraction(&self) -> f32; pub fn is_alive(&self) -> bool;
    pub fn apply_damage(&mut self, amount: f32) -> DamageResult; // dégâts bornés aux PV restants
    pub fn heal(&mut self, amount: f32) -> f32;                 // borné au maximum
    pub fn reset(&mut self); pub fn set_max(&mut self, max: f32);
}
```

Invariants : `0 ≤ current ≤ max`, `max ≥ 0` ; un coup sur une cible déjà morte renvoie `dealt = 0, killed = false` ; les dégâts négatifs sont ignorés.

### 4.2 `collision.rs`

```rust
pub struct Aabb { pub min: Vec3, pub max: Vec3 }
pub struct RayHit { pub distance: f32, pub normal: Vec3 }
impl Aabb {
    pub fn new(a: Vec3, b: Vec3) -> Self;                 // coins dans n'importe quel ordre
    pub fn from_center_half_extents(center: Vec3, half_extents: Vec3) -> Self;
    pub fn expanded(&self, amount: f32) -> Self;
    pub fn intersects(&self, other: &Aabb) -> bool;       // volume strictement positif
    pub fn contains_point(&self, point: Vec3) -> bool;
    pub fn ray_hit(&self, origin: Vec3, direction: Vec3, max_dist: f32) -> Option<RayHit>;
}
```

`ray_hit` utilise la méthode des dalles (slab) : robuste aux directions parallèles aux faces (composante nulle), distance bornée par `max_dist`, normale de la face touchée, `distance = 0` et normale nulle si l'origine est à l'intérieur.

### 4.3 `rng.rs`

`Rng` (xorshift64*) : `new(seed)` (graine 0 remplacée), `next_u32`, `next_f32` dans `[0, 1)`, `range_f32`, `unit_disc()` (échantillonnage polaire uniforme). Même graine ⇒ même séquence : les tests et les futurs replays sont reproductibles.

### 4.4 `weapon.rs` — cœur du gameplay

```rust
pub enum WeaponId { Pistol, Rifle, Smg, Shotgun }          // ALL, as_str(), slot(), from_data_name()
pub enum FireMode { Semi, Auto }
pub struct WeaponSpec { id, name, magazine_size, reserve_max, damage, pellets, rpm, reload_secs,
                        spread_deg, ads_spread_mult, recoil_pitch_deg, range_m, falloff_start_m,
                        fire_mode, move_speed_mult }
impl WeaponSpec { fire_interval(); damage_at(distance); spread_for_aim(aiming); }

pub struct TriggerState { pub held: bool, pub pressed: bool, pub reload_pressed: bool }
pub enum WeaponPhase { Ready, Cooldown { remaining }, Reloading { remaining } }
pub enum WeaponEvent { Fired, DryFire, ReloadStarted { duration }, ReloadFinished { magazine, reserve } }
pub struct WeaponState { magazine, reserve, phase }
impl WeaponState {
    pub fn new(spec: &WeaponSpec) -> Self;                  // chargeur plein, réserve max
    pub fn tick(&mut self, dt: f32, trigger: TriggerState, spec: &WeaponSpec) -> Vec<WeaponEvent>;
    pub fn reload_progress(&self, spec: &WeaponSpec) -> f32;
    pub fn can_reload(&self, spec: &WeaponSpec) -> bool;
    pub fn add_reserve(&mut self, amount: u32, spec: &WeaponSpec) -> u32;
}
```

Règles de `tick` (toutes testées) :

1. `Reloading` : le temps décroît ; à zéro, `min(chargeur manquant, réserve)` passe dans le chargeur, phase `Ready`, événement `ReloadFinished`. Aucun tir ni rechargement pendant cette phase.
2. `Cooldown` : décroît ; à zéro, phase `Ready`.
3. Demande de rechargement (`reload_pressed`) avec chargeur incomplet et réserve non vide ⇒ `ReloadStarted`.
4. Phase `Ready` uniquement : `Semi` tire sur `pressed`, `Auto` sur `held || pressed`.
5. Chargeur vide ⇒ `DryFire` puis rechargement automatique (`ReloadStarted`) si la réserve le permet.
6. Sinon : une munition en moins, `Fired`, phase `Cooldown` de `60 / rpm` secondes.

### 4.5 `arsenal.rs`

`Arsenal::new(&[WeaponSpec])` crée un `WeaponState` par emplacement (ordre de `WeaponId::ALL`), `current_index()`, `current()`, `current_mut()`, `slot(i)`, `switch_to(i) -> bool`. C'est lui qui porte l'inventaire ; `weapons.rs` ne fait que le piloter.

### 4.6 `catalogue.rs`

`pistol()`, `rifle()`, `smg()`, `shotgun()`, `builtin_specs()`, `builtin_spec(id)` : les fiches de repli (valeurs du doc 01 § 5.1). Un test lit les quatre fichiers `Assets/game/data/weapons/*.weapon.ron` avec `include_str!` et vérifie qu'ils sont **strictement égaux** au repli. Toute modification d'équilibrage doit donc toucher les deux — et le test le rappelle.

### 4.7 `movement.rs`

```rust
pub struct MoveConfig { radius, stand_height, crouch_height, eye_below_top,
                        walk_speed, sprint_speed, crouch_speed,
                        ground_accel, air_accel, gravity, jump_speed }
pub struct MoveState { position /* pieds */, velocity, height, on_ground, crouched }
pub struct MoveInput { forward, right, jump, crouch, sprint, yaw }
pub fn step(state: &mut MoveState, input: &MoveInput, config: &MoveConfig, colliders: &[Aabb], dt: f32);
```

Déroulé d'un pas (`dt` borné à 50 ms) :

1. **Posture** : accroupi ⇒ hauteur = `crouch_height` immédiatement ; se relever n'est accepté que si la boîte debout ne chevauche aucun collider (`can_stand`).
2. **Vitesse souhaitée** : `wish = forward·avant(yaw) + right·droite(yaw)`, normalisée si sa longueur dépasse 1 (pas de bonus en diagonale). Vitesse : accroupi, sinon sprint (avant seulement, peu de strafe), sinon marche.
3. **Accélération** : la vitesse horizontale se rapproche de `wish × vitesse` à `ground_accel` (au sol) ou `air_accel` (en l'air), sans dépassement.
4. **Saut et gravité** : saut seulement si `on_ground` ; gravité toujours appliquée, vitesse de chute bornée à 60 m/s.
5. **Intégration et collision axe par axe** (X, Y, Z) : chaque axe est avancé puis résolu contre chaque collider ; sur X/Z la position est repoussée hors du bloc et la vitesse de l'axe annulée ; sur Y, atterrissage (dessus) ou choc de tête (dessous).

Limites assumées en M1 : pas de pas d'escalier (step-up), pas de pentes, pas de corps dynamiques. Voir § 8 pour la trajectoire physique.

### 4.8 `level.rs`

```rust
pub enum BlockKind { Floor, Wall, Pillar, Crate }
pub struct Block { pub center: Vec3, pub half_extents: Vec3, pub kind: BlockKind }
pub struct Arena { pub blocks: Vec<Block>, pub spawn: Vec3, pub spawn_yaw: f32 }
pub fn blockout_arena() -> Arena;                 // Hangar 01 (doc 01 § 7)
pub fn target_positions() -> [Vec3; 3];           // (-7,0,-10), (0,0,-11), (7,0,-10)
```

`Arena::colliders()` convertit les blocs en `Aabb` ; `top_surface_at(x, z)` donne l'altitude du dessus de bloc le plus haut ; `point_inside_any_block(p)` sert aux tests.

### 4.9 `enemy.rs` (M3)

```rust
pub enum EnemyKind { Stalker, Shooter, Brute }             // ALL, as_str()
pub struct EnemySpec { kind, name, max_health, move_speed, damage, attack_range,
                       attack_windup_secs, attack_recover_secs, sight_range,
                       radius, height, ranged, projectile_speed, wave_cost, score }
pub fn builtin_enemy_spec(kind) -> EnemySpec;  pub fn builtin_enemy_specs() -> [EnemySpec; 3];

pub enum EnemyActivity { Idle, Chase, Windup { remaining }, Recover { remaining }, Dead }
pub enum EnemyIntent { Move(Vec3), Attack }
pub struct EnemyBrain { activity, last_known_target }
impl EnemyBrain {
    pub fn new() -> Self;  pub fn activity(&self);  pub fn last_known_target(&self);
    pub fn is_dead(&self);  pub fn kill(&mut self);
    pub fn tick(&mut self, dt, spec: &EnemySpec, position: Vec3, target: Vec3,
                has_line_of_sight: bool) -> Vec<EnemyIntent>;
}
```

| Archétype | PV | Vitesse | Dégâts | Portée | Préparation | Récupération | Coût | Score | Boîte (l × h) |
|---|---|---|---|---|---|---|---|---|---|
| Rôdeur (`stalker`) | 60 | 4,8 m/s | 12 (mêlée) | 1,7 m | 0,35 s | 0,65 s | 1 | 10 | 0,8 × 1,8 m |
| Tireur (`shooter`) | 45 | 2,7 m/s | 9 (tir instantané) | 15 m | 0,55 s | 1,20 s | 2 | 15 | 0,8 × 1,8 m |
| Colosse (`brute`) | 260 | 2,0 m/s | 28 (mêlée) | 2,3 m | 0,75 s | 1,25 s | 4 | 40 | 1,3 × 2,4 m |

Le Tireur tire en **hitscan instantané** (message `EnemyShotFired` émis au moment du coup dans `tick_enemies`, résolu dans la même image par `resolve_enemy_shots`, bloqué par le décor). Le champ `projectile_speed` (24 m/s) est conservé dans `EnemySpec` pour un futur projectile visible (M4).

Règles du cerveau (`tick`, toutes testées) : la cible est perçue si `has_line_of_sight` et distance horizontale ≤ `sight_range` ; en vue et à portée (`attack_range`) ⇒ `Windup` (immobile) puis `Attack` si la cible est encore valide (mêlée : distance ≤ `attack_range + 0,35 m` ; tir : toujours en vue), puis `Recover` ; sans vue ⇒ poursuite de la dernière position connue (arrivée à 0,35 m) puis `Idle` ; `Dead` ⇒ aucune intention.

### 4.10 `waves.rs` (M3)

```rust
pub struct WaveConfig { start_delay_secs, breather_secs, spawn_interval_secs,
                        base_budget, budget_growth, max_active }
// défaut : 2.0 s, 4.0 s, 0.9 s, 3, 2, 10
pub enum WavePhase { Breather { remaining }, Spawning { remaining_budget, spawn_timer }, Clearing }
pub enum WaveEvent { WaveStarted { wave, budget }, SpawnRequested { kind, wave }, WaveCleared { wave } }
pub struct WaveDirector { config, rng, wave, phase, kills }
impl WaveDirector {
    pub fn new(config: WaveConfig, seed: u64) -> Self;
    pub fn tick(&mut self, dt: f32, alive: usize) -> Vec<WaveEvent>;
    pub fn register_kill(&mut self);  // + wave(), phase(), kills(), config()
}
```

- Budget de la vague *n* : `base_budget + budget_growth × (n − 1)` (3, 5, 7, …).
- `Spawning` demande au plus une apparition par pas, au rythme de `spawn_interval_secs`, seulement si `alive < max_active` ; l'archétype est tiré uniformément parmi ceux abordables (coût ≤ budget restant) avec le `Rng` à graine ; le budget est toujours dépensable en entier (le Rôdeur coûte 1).
- Budget épuisé ⇒ `Clearing` ; `alive == 0` ⇒ `WaveCleared` + `Breather(breather_secs)`.

### 4.11 `nav.rs` (M3)

```rust
pub struct NavGrid { … }                     // grille de 0,5 m dérivée du sol de l'arène
impl NavGrid {
    pub fn from_arena(arena: &Arena, agent_radius: f32, agent_height: f32) -> Self;
    pub fn find_path(&self, start: Vec3, goal: Vec3) -> Option<Vec<Vec3>>;
    pub fn has_clear_line(&self, from: Vec3, to: Vec3) -> bool;
    pub fn is_walkable_world(&self, point: Vec3) -> bool;
    pub fn nearest_walkable(&self, col, row, max_rings) -> Option<(usize, usize)>;
    pub fn cell_center(&self, col, row) -> Vec3;  // + cols(), rows(), cell_size(), walkable_count(), is_empty()
}
pub fn slide_move(position: Vec3, delta: Vec3, half_extents: Vec3, colliders: &[Aabb]) -> Vec3;
```

- Une cellule est marchable si la boîte de l'agent (rayon, hauteur) centrée sur la cellule, posée sur le sol, ne chevauche aucun collider de l'arène (60 × 60 cellules pour Hangar 01).
- A* à 8 directions, coût 1 / √2, heuristique octile, **sans coupe de coin** (les deux cellules cardinales doivent être libres pour un pas diagonal). Départ et arrivée sont rattachés à la cellule marchable la plus proche (6 anneaux = 3 m) ; le chemin est lissé par « ficelle tendue » (`has_clear_line` échantillonne tous les 12,5 cm).
- `slide_move` déplace une boîte axe par axe (X puis Z) contre les colliders, avec une marge de dégagement de 1 mm (`SEPARATION_SKIN`) pour ne pas rester collé par erreur d'arrondi.

### 4.12 `pickups.rs` (M3)

```rust
pub const PICKUP_LIFETIME_SECS: f32 = 25.0;
pub const PICKUP_COLLECT_RADIUS: f32 = 1.15;
pub enum PickupKind { Ammo { magazines: u32 }, Health { amount: f32 } }
pub struct DropTable { health_chance, health_amount, ammo_chance, ammo_magazines }
pub struct Pickup { … }   // kind(), position(), time_left(), tick(dt) -> bool, is_in_reach(pieds)
pub enum CollectedGain { Ammo(u32), Health(f32) }
pub enum CollectOutcome { TooFar, NoEffect, Collected(CollectedGain) }
pub fn drop_table(kind: EnemyKind) -> DropTable;
pub fn roll_drop(kind: EnemyKind, rng: &mut Rng) -> Option<PickupKind>;
pub fn try_collect(pickup: &Pickup, player_feet: Vec3, health: &mut Health,
                   weapon: &mut WeaponState, spec: &WeaponSpec) -> CollectOutcome;
```

- **Butin** : un tirage `rng.next_f32()` par élimination ; `r < health_chance` ⇒ soin, `r < health_chance + ammo_chance` ⇒ munitions, sinon rien. Tables : Rôdeur 5 % / 15 PV et 25 % / 1 chargeur ; Tireur 8 % / 15 PV et 34 % / 1 chargeur ; Colosse 25 % / 25 PV et 45 % / 2 chargeurs.
- **Ramassage** : portée horizontale de 1,15 m (la hauteur est ignorée : sauter au-dessus d'un objet le ramasse) ; `Health` ⇒ `Health::heal` (borné au maximum) ; `Ammo` ⇒ `WeaponState::add_reserve(magazines × spec.magazine_size)` (borné à `reserve_max`, arme équipée au moment du ramassage). Effet nul (`NoEffect`) ⇒ l'objet reste au sol ; `Collected` ⇒ l'objet est consommé.
- **Durée de vie** : 25 s ; `tick(dt)` retourne vrai à l'expiration (`dt` négatif ignoré).

---

## 5. Crate `ironwake` — l'application Bevy

### 5.1 Composition (`lib.rs`)

`IronwakePlugin` enregistre : `AppState`, `Paused`, `GameOver`, `GameMode`, `UserSettings`, puis les plugins `GameAssetsPlugin`, `InputPlugin`, `CameraPlugin`, `LevelPlugin`, `PlayerPlugin`, `WeaponPlugin`, `CombatPlugin`, `EnemyPlugin`, `FxPlugin`, `UiPlugin`, `AudioPlugin`, `SavePlugin`, et un second groupe `StatsPlugin`, `SurvivalPlugin`, `PickupPlugin`. Il ajoute aussi `reset_run_flags` (remise à zéro de la pause et de la fin de partie, enregistré sur `OnEnter(MainMenu)` et `OnEnter(Loading)`) et deux journaux sur `OnEnter`.

`main.rs` configure `DefaultPlugins` : fenêtre 1280×720 « IRONWAKE » (vsync), `ImagePlugin::default_nearest()`, `AssetPlugin { file_path: "Assets" }`.

### 5.2 Cycle de vie des états

```
                 clic « SURVIE » / « ENTRAINEMENT »    assets RON résolus (ou 5 s max)
  ┌───────────┐ ───────────────► ┌───────────┐ ─────────────────────────────► ┌───────────┐
  │ MainMenu  │                  │  Loading  │                                │  Playing  │
  └───────────┘ ◄─────────────── └───────────┘ ◄───────────────────────────── └───────────┘
                   (plus tard)          « RETOUR AU MENU » (depuis Pause)       │     ▲
                                                                                 ▼     │
                                                                          Paused(true) / Paused(false)  (Echap)
```

| État / ressource | Rôle | Entités liées |
|---|---|---|
| `AppState::MainMenu` | Caméra 2D, UI du menu | `DespawnOnExit(MainMenu)` sur la caméra et l'UI |
| `AppState::Loading` | Affiche l'écran de chargement ; attend la résolution des 4 fichiers `*.weapon.ron` (chargés ou en échec) ou 5 s ; remplit le catalogue ; passe à `Playing` | Écran `ui/loading.rs` avec `DespawnOnExit(Loading)` |
| `AppState::Playing` | Partie : arène, joueur, caméra 3D, armes, cibles (Entraînement) ou vagues d'ennemis (Survie), HUD | `DespawnOnExit(Playing)` sur toutes les entités de jeu |
| `Paused(bool)` | Fige la simulation sans quitter `Playing` | Superposition de pause créée/détruite par `ui/pause.rs` |
| `GameMode` | Mode choisi au menu : `Training` (défaut) ou `Survival` | Lu par `enemies.rs` (cibles), `survival.rs` (directeur de vagues) |
| `GameOver(bool)` | Fin de run (joueur éliminé) : fige la simulation comme la pause | Superposition `ui/game_over.rs` ; remis à `false` sur `Loading` et `MainMenu` |

Conditions de système (`app_state.rs`) :

- `gameplay_active` : `AppState::Playing` **et** `!Paused` **et** `!GameOver`. C'est la condition de tous les systèmes de jeu (entrées, visée, déplacement fixe, armes, combat, ennemis, vagues, FX, statistiques).
- `gameplay_inactive` : son inverse, pour vider `PlayerIntent`.
- `survival_mode` / `training_mode` : testent `GameMode` (cibles d'entraînement en `Training` uniquement).

> **Pourquoi la pause n'est pas un état ?** `DespawnOnExit(Playing)` réagit à *toute* sortie de `Playing`. Un état `Paused` détruirait le monde, le joueur, les armes et le HUD à chaque pause. La ressource `Paused` évite ce piège et laisse le monde gelé visible derrière la superposition.

### 5.3 Tableau des plugins, systèmes et schedules

| Module | Plugin | Schedule | Systèmes (ordre d'exécution) | Rôle |
|---|---|---|---|---|
| `assets.rs` | `GameAssetsPlugin` | `Startup` | `request_weapon_data` | Demande les 4 `*.weapon.ron` au démarrage |
| | | `OnEnter(Loading)` | `begin_loading` | Arme le chronomètre de sécurité (5 s) |
| | | `Update` + `in_state(Loading)` | `finish_loading` | Résout les handles, remplit `WeaponCatalogue`, passe à `Playing` |
| | | `Update` | `apply_hot_reloaded_weapon_data` | Applique `AssetEvent<WeaponAsset>` au catalogue (rechargement à chaud) |
| `input.rs` | `InputPlugin` | `Update` + `gameplay_active` | `gather_gameplay_input` | Remplit `PlayerIntent` (clavier, souris, clic droit = visée ADS, sensibilité ×0,7 en visée) |
| | | `Update` + `gameplay_inactive` | `clear_intent_when_inactive` | Remet `PlayerIntent` à zéro |
| | | `Update` | `toggle_pause`, `update_cursor_grab` (chaînés) | Échap bascule `Paused` (sauf en fin de partie) ; verrouille/libère le curseur (visible aussi en fin de partie) |
| `camera.rs` | `CameraPlugin` | `Update` + `gameplay_active` | `apply_look`, `sync_camera_eye_height`, `apply_fov` | Lacet/tangage, recul et son retour, hauteur des yeux, FOV glissant (×0,8 en visée ADS) |
| `level.rs` | `LevelPlugin` | `OnEnter(Playing)` | `spawn_arena` | Soleil, appoint, ambiance, cubes blockout |
| `player.rs` | `PlayerPlugin` | `OnEnter(Playing)` | `spawn_player` | Entité joueur + caméra enfant + chargement de l'arsenal |
| | | `FixedUpdate` + `gameplay_active` | `move_player` | Appelle `ironwake_core::movement::step` (64 Hz) |
| | | `Update` + `gameplay_active` | `sync_player_rotation` | Rotation Y du joueur = lacet |
| `weapons.rs` | `WeaponPlugin` | `OnEnter(Playing)` | `equip_starting_weapon` | Repart sur le pistolet |
| | | `Update` + `gameplay_active` | `switch_weapon` → `sync_viewmodel` → `apply_glb_viewmodel` → `animate_viewmodel` → `tick_weapons` (chaînés) | Touches 1–4 ; reconstruction de la vue d'arme et de la vitesse ; remplacement des cubes par le GLB de l'arme ou repli cubes ; recentrage ADS ; tick de la machine à états ; `ShotsFired` ; recul ; comptage des projectiles tirés |
| `combat.rs` | `CombatPlugin` | `Update` + `gameplay_active` | `resolve_shots`, `resolve_enemy_shots`, `tick_dummy_respawn`, `check_player_death` | Rayons contre décor et cibles (`Hurtbox`), `HitConfirmed`, `EnemyKilled`, projectiles ennemis bloqués par le décor, `PlayerDamaged`, détection de la mort du joueur |
| `enemies.rs` | `EnemyPlugin` | `Startup` | `build_nav_grids` | Grilles de navigation des 3 archétypes depuis `CurrentArena` |
| | | `OnEnter(Playing)` | `prepare_enemy_assets`, `spawn_training_dummies` (si `Training`) | Maillages/matériaux des ennemis ; 3 cibles de 60 PV en Entraînement |
| | | `Update` | `apply_enemy_kills` | Détruit les ennemis éliminés (`EnemyKilled`) |
| | | `Update` + `gameplay_active` | `tick_enemies` | Perception, cerveau, A*, glissement, attaques (`EnemyShotFired`, `PlayerDamaged`) |
| `fx.rs` | `FxPlugin` | `OnEnter(Playing)` | `spawn_muzzle_light` (après `player::spawn_player`) | Lumière d'éclair de bouche enfant de la caméra |
| | | `Update` + `gameplay_active` | `trigger_muzzle_flash` → `decay_muzzle_flash` | Allume puis éteint en 55 ms |
| `ui/mod.rs` | `UiPlugin` | `OnEnter(MainMenu)` / `OnEnter(Loading)` / `OnEnter(Playing)` | `spawn_main_menu` / `spawn_loading_screen` / `spawn_hud` | Construit l'interface |
| | | `Update` | `update_hud`, `update_crosshair` (`gameplay_active`), `update_reload_hint`, `update_wave_hud`, `update_damage_flash`, `update_pickup_hint`, `sync_pause_overlay`, `sync_game_over_overlay`, `style_buttons` | Met à jour textes, barre, viseur, bandeau de vague, flash de dégâts, message de ramassage, pause, fin de partie, survol des boutons |
| `stats.rs` | `StatsPlugin` | `OnEnter(Loading)` | `reset_stats` | Remet `RunStats` à zéro |
| | | `Update` + `gameplay_active` | `tick_playtime`, `count_kills` | Temps de jeu, éliminations et score (`EnemyKilled`) |
| `survival.rs` | `SurvivalPlugin` | `OnEnter(Playing)` | `prepare_survival` | Crée `Survival` (directeur de vagues) en Survie, le retire en Entraînement |
| | | `Update` + `gameplay_active` | `tick_waves` | `WaveDirector::tick` → `WaveStarted`, `SpawnRequested` (`spawn_enemy`), `WaveCleared` |
| `pickups.rs` | `PickupPlugin` | `OnEnter(Loading)` | `reset_pickup_rng` | Remet le générateur de butin à sa graine fixe |
| | | `Update` | `spawn_drops_from_kills` | Lit `EnemyKilled`, tire le butin (`roll_drop`), pose l'objet au sol (16 max, visuel blockout émissif) |
| | | `Update` + `gameplay_active` | `tick_pickups` | Vieillissement, rotation, `try_collect` → effet + `PickupCollected` ; destruction si ramassé ou expiré |
| `audio.rs` | `AudioPlugin` | — | — | Emplacement réservé (M4) |
| `save.rs` | `SavePlugin` | — | — | Emplacement réservé (M5) |

### 5.4 Une frame dans `Playing` (hors pause)

```
PreUpdate      Bevy : événements clavier/souris, AccumulatedMouseMotion
FixedUpdate    move_player (0..n fois à 64 Hz) : PlayerIntent + yaw → core::movement::step → Transform
Update         gather_gameplay_input : clavier/souris → PlayerIntent (clic droit = visée)
               apply_look, sync_camera_eye_height, apply_fov : visée, recul, yeux, FOV (ADS ×0,8)
               switch_weapon → sync_viewmodel → apply_glb_viewmodel → animate_viewmodel → tick_weapons : GLB ou cubes, WeaponState.tick → ShotsFired, recul
               tick_waves (Survie) : WaveDirector.tick → SpawnRequested → spawn_enemy
               tick_enemies : cerveau + A* + slide_move + attaques → EnemyShotFired / PlayerDamaged
               resolve_shots : ShotsFired → décor/cibles (Hurtbox) → Vitals → HitConfirmed / EnemyKilled
               spawn_drops_from_kills : EnemyKilled → roll_drop → objet au sol (butin)
               tick_pickups : vie des objets, try_collect → soin / réserve de l'arme → PickupCollected
               resolve_enemy_shots : EnemyShotFired → décor/joueur → PlayerDamaged ; check_player_death → GameOver
               tick_dummy_respawn, fx (éclair), stats, HUD (textes, vague, viseur, dégâts, ramassage), pause, fin de partie
PostUpdate     Bevy : propagation des Transform, visibilité, UI (layout, texte, rendu)
```

### 5.5 Flux d'un tir (diagramme de séquence)

```
Input        Camera         Weapons            Core(WeaponState)   Combat          HUD / FX
  │ clic G       │              │                     │                │               │
  ├─ intent ────►│              │                     │                │               │
  │              ├─ yaw/pitch   │                     │                │               │
  │              │              ├─ tick(dt, trigger) ─►│                │               │
  │              │              │◄─ [Fired] ──────────┤                │               │
  │              │◄─ recul ─────┤                     │                │               │
  │              ├─ camera GlobTransform ─┐            │                │               │
  │              │              │◄─ dirs (RNG disque) ┤                │               │
  │              │              ├─ ShotsFired ─────────────────────────►│               │
  │              │              │                     │   ray_hit décor│               │
  │              │              │                     │   ray_hit cibles│              │
  │              │              │                     │   damage_at(d) │               │
  │              │              │                     │   Vitals.apply │               │
  │              │              │                     ├─ HitConfirmed ────────────────►│ viseur
  │              │              │                     │                │               │
  │              │              │◄────────── ShotsFired (lecture indépendante) ───────┤ éclair
```

Points importants :

- `ShotsFired` transporte **une direction par projectile** (1 balle ou 8 plombs) ; la dispersion est calculée dans `weapons.rs` avec le `Rng` du joueur, la chute de dégâts dans `combat.rs` via `WeaponSpec::damage_at`.
- `combat.rs` compare la distance du décor (`arena.colliders`) et celle de chaque cible vivante : **seule la cible la plus proche avant le décor** est touchée. Un mur bloque donc réellement les tirs.
- `weapons.rs` lit `GlobalTransform` de la caméra (position/orientation de la frame précédente, propagée en `PostUpdate`) : un décalage d'une frame est imperceptible pour un tir, et cela évite de recalculer la matrice caméra à la main.
- La vue d'arme (`Viewmodel`) est un enfant de la caméra ; elle est reconstruite quand `EquippedWeapon.dirty` est vrai, et `MoveSpeedScale` est mis à jour au même moment. Pour les quatre armes, le GLB remplace les cubes dès que sa scène est chargée (`apply_glb_viewmodel`) ; sinon les cubes restent.

### 5.6 Détail des modules clés

#### `input.rs`
- Un seul endroit mappe les touches : `W/S/A/D` (ou flèches) pour le déplacement, `Espace` saut, `Ctrl gauche`/`C` accroupi, `Shift gauche` sprint, `R` recharger, `1–4` armes, `Échap` pause, clic gauche tirer.
- `look_degrees = (delta.x, delta.y × inversion) × sensibilité`.
- Le curseur est verrouillé (`CursorGrabMode::Locked`, invisible) uniquement quand `state == Playing && !paused` ; `CursorLock` évite d'écrire `CursorOptions` à chaque frame.
- Ajouter une touche = modifier `gather_gameplay_input` (et, en M5, une table de bindings remappables).

#### `assets.rs`
- `WeaponAsset(pub WeaponSpec)` implémente `Asset` ; `WeaponAssetLoader` (extension composée `weapon.ron`) lit le fichier via `Reader` asynchrone et parse avec `ron::de::from_bytes`. Erreurs : `WeaponAssetLoaderError::{Io, Ron}` (implémente `std::error::Error`).
- `WeaponCatalogue` démarre avec les 4 fiches de repli ; chaque asset chargé remplace l'entrée correspondante. `get(id)` est infaillible par construction.
- `finish_loading` considère un handle résolu s'il est `is_loaded` **ou** si `load_state == LoadState::Failed(_)` (fichier absent ou invalide) ; au-delà de 5 s, il continue quand même. En cas d'échec, un avertissement est journalisé et le repli reste en place. Le jeu ne reste donc jamais bloqué sur l'écran de chargement.
- Rechargement à chaud : `apply_hot_reloaded_weapon_data` écoute `AssetEvent<WeaponAsset>` ; `Added` / `LoadedWithDependencies` alimentent le catalogue au chargement, `Modified` met à jour l'entrée et journalise « rechargées à chaud ». Le catalogue est lu à chaque image : dégâts, cadence, dispersion, portée et nom changent immédiatement ; les chargeurs et réserves en cours (`Arsenal`) sont conservés tels quels (un chargeur peut alors dépasser le nouveau `magazine_size`).

#### `weapons.rs`
- `WeaponLoadout { arsenal: Arsenal, rng: Rng }` (composant du joueur, créé dans `player.rs` à partir du catalogue).
- `EquippedWeapon { id, dirty }` (ressource) : `switch_weapon` et `equip_starting_weapon` la marquent sale ; `sync_viewmodel` applique alors le multiplicateur de vitesse et reconstruit la vue d'arme.
- `tick_weapons` : `dt` borné à 0,1 s ; appelle `WeaponState::tick` ; sur `Fired`, calcule les directions (`spread_direction` : disque unité × tan(demi-angle) dans le repère de la caméra), écrit `ShotsFired`, ajoute le recul (`player.recoil_pitch += recoil_pitch_deg`).
- Vue d'arme : racine `Viewmodel` (enfant de la caméra, position `(0.22, -0.17, -0.28)`) + cubes `CubeViewmodel` (4 à 6 `Mesh3d`/`MeshMaterial3d`, couleur d'accent par arme). Pour les quatre armes, `sync_viewmodel` demande la scène 0 du GLB (`GltfAssetLabel::Scene(0)`, `Handle<WorldAsset>`, sampler nearest forcé via `GltfLoaderSettings`) et pose `PendingGlbViewmodel` sur la racine ; `apply_glb_viewmodel` attend `AssetServer::is_loaded`, retire les cubes et ajoute un `WorldAssetRoot(handle)` enfant (rotation +90° autour de Y pour le pistolet, le fusil et la SMG dont le canon pointe vers +X ; -90° pour le fusil à pompe dont le canon pointe vers -X ; décalage `PISTOL_GLB_OFFSET` / `RIFLE_GLB_OFFSET` / `SMG_GLB_OFFSET` / `SHOTGUN_GLB_OFFSET`). Si le chargement échoue (`LoadState::Failed`), les cubes restent, un `warn!` est journalisé et le chemin est mémorisé dans la ressource `FailedViewmodelGlbs` (pour toute la durée de la session : il faut un nouveau lancement pour réessayer) : un rééquipement ne relance ni le chargement ni l'avertissement.
- Visée (ADS, clic droit) : `animate_viewmodel` fait glisser la racine `Viewmodel` vers `(0.0, -0.125, -0.24)` (et revient) avec `1 − exp(−14·dt)` ; `tick_weapons` utilise `spec.spread_for_aim(intent.aiming)` ; chaque `Fired` ajoute `spec.pellets` à `RunStats.pellets_fired`.

#### `camera.rs`
- `apply_look` : `yaw -= dx`, `pitch = clamp(pitch - dy, ±89°)` ; `recoil_pitch` décroît exponentiellement (`exp(-7·dt)`) ; rotation caméra = `Quat::from_rotation_x(pitch + recoil_pitch)`, bornée à ±102°.
- `sync_camera_eye_height` : translation locale `(0, hauteur − 0.16, 0)`.
- `apply_fov` : fait glisser le FOV vertical vers `UserSettings::fov_deg` au repos, `fov_deg × 0,8` en visée (clic droit), avec `1 − exp(−14·dt)` (≈ 0,1 s). La sensibilité souris est multipliée par 0,7 en visée (`input.rs`).

#### `combat.rs`
- `Vitals(pub Health)` : composant enveloppant le type du noyau (`Deref`/`DerefMut`).
- `Hurtbox { half_extents, center }` : boîte touchable par les tirs ; `center` est le décalage local (centre pour les cibles d'entraînement, `(0, hauteur/2, 0)` pour les ennemis, dont la translation est aux pieds).
- `resolve_shots` : pour chaque projectile du joueur, distance du mur le plus proche, puis cible vivante la plus proche avant ce mur (cible d'entraînement ou ennemi) ; applique `spec.damage_at(distance)` ; émet `HitConfirmed { target, killed, point }` ; incrémente `RunStats.pellets_hit` ; sur élimination : `EnemyKilled` pour un ennemi, aplatissement + minuterie de 2,5 s pour une cible.
- `EnemyShotFired { origin, direction, damage, range }` : résolu par `resolve_enemy_shots` — mur le plus proche, puis boîte du joueur (`radius`, `state.height`) ; applique les dégâts et émet `PlayerDamaged { amount }`.
- `check_player_death` : dès que le `Vitals` du joueur n'est plus vivant, passe `GameOver(true)`.
- Messages enregistrés par `CombatPlugin` : `ShotsFired`, `HitConfirmed`, `EnemyShotFired`, `PlayerDamaged` (plus `EnemyKilled`, enregistré par `EnemyPlugin`).

#### `enemies.rs`
- `TargetDummy { half_extents, dead, respawn_timer }` : boîte 0,8 × 1,8 × 0,8 m, 60 PV, réapparition 2,5 s ; morte, elle est aplatie (`scale.y = 0.08`). Créées en mode `Training` uniquement.
- `Enemy { kind, brain, path, path_index, repath_timer, last_goal, facing_yaw }` : racine à la position des pieds ; un enfant porte `Mesh3d`/`MeshMaterial3d` (cuboid `2·radius × height × 2·radius`, décalé de `height/2`). `Hurtbox` et `Vitals` sont sur la racine.
- `NavGrids { grids: [NavGrid; 3], specs: [EnemySpec; 3] }` : une grille et les caractéristiques de chaque archétype, construites au `Startup` depuis `CurrentArena` (`spec(kind)` évite toute allocation par image). `EnemyAssets { meshes, materials }` : un maillage et un matériau émissif par archétype (Rôdeur rouge, Tireur jaune, Colosse bleu), recréés à chaque `OnEnter(Playing)`.
- `spawn_enemy(commands, assets, kind, position)` : utilisée par `survival.rs`.
- `EnemyKilled { entity, kind, position, score }` : message émis par `combat.rs` ; `apply_enemy_kills` détruit l'entité, `stats.rs` compte l'élimination et le score, `pickups.rs` tire le butin à `position`.
- `tick_enemies` (à chaque frame de jeu) : pour chaque ennemi vivant — ligne de vue par rayon (yeux de l'ennemi → yeux du joueur, bloquée par les colliders), `EnemyBrain::tick`, puis :
  - `Move` : calcul A* (`find_path`) si le minuteur de recalcul (0,35 s) est écoulé, si le chemin est vide ou si la destination a bougé de plus d'1 m ; suit les points de passage (atteints à 0,3 m) ; vitesse `spec.move_speed` ; déplacement par `slide_move` contre les colliders ; orientation Y vers la direction.
  - `Attack` : Tireur ⇒ `EnemyShotFired` vers le torse du joueur (tir instantané, résolu dans la même image par `resolve_enemy_shots`) ; mêlée ⇒ si la distance horizontale ≤ `attack_range + 0,35 m`, applique `spec.damage` au `Vitals` du joueur et émet `PlayerDamaged`.
- Limites M3 : pas de séparation entre ennemis, pas de physique dynamique, pas d'animation d'attaque visible (le télégraphe est la durée `attack_windup_secs`).

#### `fx.rs`
- Lumière ponctuelle enfant de la caméra à `(0.22, -0.10, -0.75)`, intensité 0 au repos ; chaque `ShotsFired` met `energy = 1.0`, puis l'intensité décroît linéairement sur 55 ms (pic 350 000 lm, portée 14 m, sans ombres).

#### `stats.rs` et `survival.rs`
- `RunStats { time_secs, kills, score, wave_reached, pellets_fired, pellets_hit }` : remis à zéro à chaque `Loading` ; temps accumulé hors pause et hors fin de partie ; éliminations et score comptés sur `EnemyKilled` ; `accuracy()`, `accuracy_percent()`, `formatted_time()`.
- `Survival { director: WaveDirector, spawn_counter }` : inséré par `prepare_survival` à l'entrée en `Playing` si `GameMode::Survival`, retiré sinon. `tick_waves` appelle `director.tick(dt, alive)` (`alive` ne compte que les ennemis vivants, pas ceux tués dans l'image en attente de destruction) et traite `WaveStarted` (met `wave_reached` à jour), `SpawnRequested` (emplacement choisi parmi 7 candidats, marchable pour l'archétype et à ≥ 7 m du joueur, sinon repli) et `WaveCleared`.

#### `pickups.rs`
- `WorldPickup(Pickup)` : entité au sol (`Mesh3d` + `MeshMaterial3d` : boîte jaune 0,32 × 0,20 × 0,22 m pour les munitions, boîte verte 0,26 × 0,26 × 0,26 m pour les soins, centre à 0,35 m au-dessus du sol, matériau émissif, rotation 2,2 rad/s), `DespawnOnExit(Playing)`.
- `PickupRng(Rng)` : graine `PICKUP_SEED` = `0x1_5EED_D20F`, remise à zéro sur `OnEnter(Loading)`. `PickupCollected { kind, gain }` : message émis au ramassage, consommé par `ui/hud.rs`.
- `spawn_drops_from_kills` : un objet au plus par `EnemyKilled` (`roll_drop(event.kind, …)`), posé à `event.position` ; plafond `MAX_ACTIVE_PICKUPS` = 16 objets au sol (au-delà, le butin n'est pas lâché).
- `tick_pickups` : `Pickup::tick` (expiration → despawn), rotation, puis `try_collect(&pickup, pieds du joueur, &mut vitals.0, loadout.arsenal.current_mut(), spec de l'arme équipée)` ; `Collected(gain)` → despawn + `PickupCollected { kind, gain }` ; `TooFar` ou `NoEffect` → l'objet reste au sol.
- Limite M3 : le butin est lâché à la position de l'ennemi sans vérifier qu'elle est marchable (les ennemis vivants le sont), et il n'y a pas de son de ramassage (M4).

#### `ui/`
- `theme.rs` : palette + `menu_button(label)` (bundle `Button`, `ActivateOnPress`, `Hovered::default()`, `Node`, `BackgroundColor`, `BorderColor::all`, `children![Text…]`) + `style_buttons` (réagit à `Changed<Hovered>`).
- `main_menu.rs` : caméra 2D + colonne centrée ; trois boutons `SURVIE` (`GameMode::Survival`), `ENTRAINEMENT` (`GameMode::Training`) et `QUITTER` ; les deux premiers passent par `Loading`. Observateurs via `bevy::ui_widgets::observe` et `On<Activate>` (type `Activate` importé de `bevy::ui_widgets`). Quitter : `commands.write_message(AppExit::Success)`.
- `loading.rs` : écran sombre « CHARGEMENT... », barre décorative et astuce choisie par `temps écoulé % 5` ; `DespawnOnExit(Loading)`.
- `hud.rs` : un nœud racine plein écran sans fond, marqueurs `Crosshair`, `AmmoText`, `WeaponNameText`, `HealthText`, `HealthBarFill`, `ReloadHint`, `WaveLabel`/`WaveText`, `DamageFlash`, `PickupHint`/`PickupHintText`. `update_hud` lit `WeaponLoadout`, `Vitals` et le catalogue ; `update_crosshair` consomme `HitConfirmed` (orange 120 ms, rouge 220 ms pour une élimination) ; `update_reload_hint` bascule `Node.display` ; `update_wave_hud` affiche « VAGUE n   ELIMINES m » dès que `wave_reached > 0` (Survie) ; `update_damage_flash` consomme `PlayerDamaged` et fait décroître un voile rouge (opacité max 0,38) ; `update_pickup_hint` consomme `PickupCollected` et affiche « MUNITIONS +n » ou « SOIN +n » pendant 1,4 s.
- `pause.rs` : `sync_pause_overlay` réagit à `paused.is_changed()` ; la superposition porte `GlobalZIndex(50)` et ses boutons `observe(resume_game)` / `observe(return_to_menu)`. Quitter la pause vers le menu passe par `NextState(MainMenu)` ; `reset_run_flags` remet `Paused(false)` et la superposition est détruite.
- `game_over.rs` : `sync_game_over_overlay` réagit à `GameOver` ; superposition `GlobalZIndex(60)` avec « ELIMINE », cinq lignes de statistiques (`RunStats`) et boutons `REJOUER` (→ `Loading`) / `MENU` (→ `MainMenu`) ; `DespawnOnExit(Playing)`.

---

## 6. Données et équilibrage

### 6.1 Format `*.weapon.ron`

Chemin : `Assets/game/data/weapons/<id>.weapon.ron` (chargé sous `game/data/weapons/<id>.weapon.ron`). Exemple (`rifle.weapon.ron`) :

```ron
(
    id: rifle,
    name: "AR-7 Vanguard",
    magazine_size: 30,
    reserve_max: 150,
    damage: 24.0,
    pellets: 1,
    rpm: 600.0,
    reload_secs: 3.3,
    spread_deg: 0.7,
    ads_spread_mult: 0.35,
    recoil_pitch_deg: 1.3,
    range_m: 70.0,
    falloff_start_m: 35.0,
    fire_mode: auto,
    move_speed_mult: 0.92,
)
```

> **Syntaxe RON 0.12** : les variantes d'énumération s'écrivent sans guillemets (`id: rifle`, `fire_mode: semi`) — le désérialiseur attend un identifiant, pas une chaîne. Les nombres flottants gardent leur `.0` (`24.0`).

| Champ | Type | Contrainte (test `specs_are_internally_coherent`) |
|---|---|---|
| `id` | `pistol` \| `rifle` \| `smg` \| `shotgun` (identifiant) | doit correspondre au nom du fichier |
| `name` | texte | affiché dans le HUD (ASCII) |
| `magazine_size` | entier > 0 | |
| `reserve_max` | entier | ≥ `magazine_size` |
| `damage` | flottant > 0 | dégâts par projectile |
| `pellets` | entier ≥ 1 | |
| `rpm` | flottant > 0 | cadence |
| `reload_secs` | flottant > 0 | calé sur l'animation des bras |
| `spread_deg` | flottant ≥ 0 | demi-angle du cône |
| `ads_spread_mult` | `(0, 1]` | |
| `recoil_pitch_deg` | flottant ≥ 0 | |
| `range_m` | flottant | > `falloff_start_m` |
| `falloff_start_m` | flottant ≥ 0 | |
| `fire_mode` | `semi` \| `auto` (identifiant) | |
| `move_speed_mult` | `(0, 1]` | |

### 6.2 Procédure « modifier l'équilibrage d'une arme »

1. Modifier `Assets/game/data/weapons/<id>.weapon.ron`.
2. Reporter la même valeur dans `crates/core/src/catalogue.rs`.
3. Mettre à jour le tableau du doc 01 § 5.1.
4. Lancer `cargo test -p ironwake-core` : le test `ron_data_files_match_builtin_fallback` échoue si les deux versions divergent, les tests d'équilibrage (`specs_are_internally_coherent`) si une contrainte est violée.
5. Noter le changement (valeur avant/après, raison) dans le journal du doc 03.

### 6.3 Procédure « ajouter une arme »

1. `ironwake_core::weapon::WeaponId` : ajouter la variante, `ALL`, `slot()`, `as_str()` ; adapter `catalogue.rs` et les tests d'ordre.
2. Créer `Assets/game/data/weapons/<id>.weapon.ron`.
3. `assets::request_weapon_data` charge déjà tous les `WeaponId::ALL`.
4. `weapons.rs` : ajouter la couleur d'accent et les pièces de la vue d'arme blockout (ou l'entrée GLB en M2).
5. Convertir les assets correspondants via le manifeste (`tools/asset_pipeline/manifest.json`).
6. Mettre à jour doc 01 § 5, le HUD n'a rien à changer (il lit le catalogue).

---

## 7. Assets et pipeline UE5 → Bevy

### 7.1 Pourquoi convertir

Bevy 0.20 ne charge pas le FBX de manière native pour les maillages animés : ses formats natifs sont **glTF 2.0** (`.gltf`/`.glb`, avec squelettes et animations), PNG/KTX2 pour les images, OGG/WAV/MP3 pour l'audio.
Les assets fournis sont marqués « optimisés pour Unreal Engine 5 et Unity » (Readme) mais sont des **FBX 7.4 (2014/2015) + PNG + fichiers Blender** standard, sans fonctionnalité propriétaire : Blender les importe directement, et son exporteur glTF produit des `.glb` que Bevy charge sans code spécifique. Les fichiers `.blend` fournis servent de référence/retouche aux artistes.

### 7.2 Analyse des assets fournis (mesurée sur les fichiers)

**Format commun :** FBX binaire version **7400**, `UpAxis = 1` (Y vers le haut), `UnitScaleFactor = 1.0` ⇒ **1 unité = 1 cm** ; les nœuds maillages portent une rotation locale `(-90°, 0, 0)` (convention d'export Blender). Blender, avec `apply_unit_scale=True`, restitue donc des objets en mètres (le cube blockout de 200 × 200 × 200 devient 2 × 2 × 2 m).

#### Armes (`Assets/RetroWeaponsPack/Guns/`)

| Arme | FBX | Taille | Os (armature) | Maillages | Dimensions (cm → m) | Texture albedo | Animations d'arme (durée) |
|---|---|---|---|---|---|---|---|
| Pistolet | `Pistol_01/FbxFiles/Pistol_01.fbx` | 110 Ko | 5 : Main, Slide, Hammer, Trigger, Magazine | 4 : Main, Slide, Hammer, Trigger | 22,4 × 3,2 × 13,5 cm → **0,22 m** de long | 390 × 390 RGBA | BasePose, EmptyMagazine, Fire (0,12 s), Reload (1,42 s) |
| Fusil | `Rifle_01/Fbx_Files/Rifle_01.fbx` | 294 Ko | 9 : Main, Trigger, ChargeHandle, EjectionCover, RearSight, FrontSight, DustCover, FrontAssistAssembly, Magazine | 8 | 83,0 × 8,0 × 20,8 cm → **0,83 m** | 512 × 512 RGB | BasePose, Fire (0,12 s), Reload (3,42 s) |
| SMG | `SMG_01/Fbx_Files/SMG_01.fbx` | 155 Ko | 7 : Main, Magazine, Trigger, Knob, Stock, Silencer, EjectionCover | 6 | 72,2 × 5,1 × 18,3 cm → **0,72 m** de long | 512 × 512 RGB | BasePose, Fire (0,12 s), Reload (2,29 s) |
| Fusil à pompe | `Shotgun_01/FbxFiles/Shotgun_01.fbx` | 116 Ko | 6 : Main, Trigger, MagazineLoadingPort, BulletInChamber, Forearm, LoadingPort | 5 | 94,3 × 4,6 × 16,8 cm → **0,94 m** de long | 512 × 512 RGB | BasePose, Fire (0,96 s), ReloadStep (0,92 s), ReloadEnd (0,92 s) |

- Chaque arme a un matériau unique (`Pistol_01_MI`, `Rifle_01_MI`, `SMG_01_MI`, `Shotgun_01_MI`) et une image intégrée au FBX (nœud `Video`) en plus de la texture externe : **on utilise l'externe**, l'intégrée est ignorée.
- Les quatre GLB d'armes portent le même matériau rétro : `doubleSided`, `metallicFactor` 0, pas de facteur de couleur (texture à pleine luminosité), rugosité par défaut (1,0), émissif nul, aucune extension. Les sorties de `mint.gg` (SMG, pompe) portaient la couleur diffuse 0,8 du FBX (`baseColorFactor` 0,604), une rugosité calculée depuis le FBX et `KHR_materials_emissive_strength` : le chunk JSON de `smg_01.glb` et `shotgun_01.glb` a été réécrit pour les aligner sur le pistolet et le fusil (données binaires inchangées).
- `*_AdditionalMeshes.fbx` : chargeurs détachés (3 variantes par arme : séparé, plein, une balle) — utiles en M4 pour le rechargement animé.
- `*_silhouette.png` (512 × 256 RGBA) : icônes HUD prêtes à l'emploi.
- `Guns/AdditionalMeshes/Projectiles/FbxFile/Projectiles.fbx` : 8 maillages (9 mm, 5,56 mm, chevrotine : balle, douille, projectile) + `Projectiles_Albedo.png` (512 × 512).

#### Bras première personne (`Assets/RetroWeaponsPack/FP_Arms/`)

| Élément | Détail |
|---|---|
| `FP_Arms.fbx` | 1 maillage `FPS_Arms_Mesh` (≈ 1,60 m de long, deux bras), **63 os** (racine, `ctrl_HandIK_l`, `ctrl_pole_elbow_l`, `camera`, `spine`, `shoulder/lowerArm/hand_l`, doigts des deux mains…), 271 Ko |
| Texture | `FPS_Arms_Albedo.png` 256 × 256 RGB |
| Animations | 70 fichiers FBX, un par clip, contenant **l'armature seule** (63 os, 192 courbes de transformation, 576 canaux) |

Inventaire des clips de bras (4 armes) :

| Catégorie | Nombre par arme | Clips (nom source) | Durées relevées |
|---|---|---|---|
| `Cycles/` (boucles) | 7 | Breathing, Breathing_Aiming, Breathing_Crouching, Run, Walk, Walk_Aiming, Walk_Crouching | Respiration : 8,29 s (pistolet, SMG), 4,96 s (fusil), 6,62 s (pompe) ; marche : 1,21 s (pistolet, fusil) / 1,62 s (SMG, pompe) ; course : 0,79–1,00 s |
| `OneTimeAnimations/` | 4 (6 pour la pompe) | Fire, Fire_Aiming, Interact (pompe : Interaction), Reload ; pompe : ReloadStart, ReloadStep, ReloadEnd | Fire : 0,46–1,00 s ; Reload : pistolet 1,50 s, fusil 3,29 s, SMG 2,75 s ; pompe : start 0,42 s, step 0,67 s, end 1,33 s |
| `Poses/` | 2 | AimPose, BasePose | 0,04 s (pose fixe) à 0,92 s |
| `TransitionAnimations/` | 4 | AimStart, AimEnd, Draw, Hide | 0,25–1,50 s |

Total : **70 clips** (3 × 17 + 1 × 19). Les durées de rechargement du gameplay (pistolet 1,5 s, fusil 3,3 s, SMG 2,75 s, pompe 3,2 s = 0,42 + 6 × 0,67 + 1,33 = 5,77 s en pas-à-pas, 3,2 s en global M1) sont calées sur ces clips.

#### Blockout (`Assets/BlockoutAssets/BasicBlockoutMeshes.fbx`, 41 Ko)

| Modèle | Géométrie | Taille après conversion | Usage |
|---|---|---|---|
| `Blockout_Cube` | 8 sommets, 6 faces | 2 × 2 × 2 m | Murs, caisses, piliers |
| `Capsule` | 514 sommets, 544 faces | 1 × 2 × 1 m (base à y = 0) | Proxy de personnage / cible |
| `Blockout_Plane_Centered` | 4 sommets | 2 × 2 m centré | Sol |
| `Blockout_Plane` | 4 sommets | 2 × 2 m (coin à l'origine) | Murs / sols à carreler |

Matériau `Blockout_MI` gris clair. Le jeu M1 n'en dépend pas (blocs procéduraux), mais le kit converti servira en M2 pour un rendu blockout texturé.

#### FX (`Assets/RetroWeaponsPack/FX/`, `Readme.pdf`)

| Élément | Détail |
|---|---|
| `Meshes/ParticleBasePlane.fbx`, `Smoke_Mesh.fbx` (sphère 1 m × échelle 100 → 2 m), `Wallhit_Debris.fbx` (3 débris de ~20 cm) | Maillages de FX |
| `Textures/MuzzleFlash.png` (64 × 64 RGBA), `LowRes_Noise.png` (64 × 64 RGBA) | Flash de bouche et bruit |
| Readme | Usage personnel et commercial libre, **sans attribution obligatoire** (appréciée) ; matériaux recommandés : roughness 1.0, specular 0.0 ; textures en filtrage « Nearest », compression minimale |

**Volumétrie :** 731 Mo au total, dominés par les fichiers `.blend` et `.blend1` (sources d'artiste) et les 70 FBX d'animation de bras (0,8 à 4 Mo chacun). Les assets runtime convertis n'en représenteront qu'une petite fraction.

### 7.3 Règles de conversion

| Règle | Valeur | Raison |
|---|---|---|
| Échelle | cm → m (`apply_unit_scale=True` à l'import Blender) | Bevy/glTF : 1 unité = 1 m ; cube blockout = 2,00 m, pistolet ≈ 0,22 m, fusil ≈ 0,83 m |
| Axes | Y vers le haut (glTF natif) | Blender convertit Z-up → Y-up à l'export |
| Transformations | Appliquées (`export_apply=True`) | Évite les échelles 0,01 ou rotations −90° résiduelles dans la scène |
| Matériaux | Principled BSDF : Roughness 1.0, Specular 0.0, Metallic 0.0, albedo externe en filtrage `Closest` | Recommandations du Readme du pack + rendu rétro |
| Images | Externes uniquement (pas les `Video` intégrées) | Fichiers maîtrisés, plus légers, remplaçables |
| Animations | Mode `ACTIONS` (une animation glTF par action Blender), échantillonnage forcé | Bevy attend des clips nommés dans le GLB |
| Noms | ASCII `snake_case`, voir § 7.4 | Stabilité des références dans le code |
| Unité d'export | Un GLB par arme, un GLB de bras par arme, un GLB pour les FX/props, un GLB pour le kit blockout | Chargement ciblé, fichiers de taille raisonnable |

### 7.4 Noms canoniques des animations

**Armes** (dans `models/weapons/<arme>_01.glb`) : `base_pose`, `empty_magazine` (pistolet), `fire`, `reload`, `reload_step` et `reload_end` (pompe).

**Bras** (dans `models/arms/fp_arms_<arme>.glb`) : `<arme>_<action>` où `<action>` est le nom du fichier source sans le préfixe `FP_Arms_<Arme>_`, converti en `snake_case`, avec `Interaction` → `interact`.

| Fichier source (exemple fusil) | Nom dans le GLB |
|---|---|
| `Cycles/FP_Arms_Rifle_01_Breathing.fbx` | `rifle_breathing` |
| `Cycles/FP_Arms_Rifle_01_Breathing_Aiming.fbx` | `rifle_breathing_aiming` |
| `Cycles/FP_Arms_Rifle_01_Breathing_Crouching.fbx` | `rifle_breathing_crouching` |
| `Cycles/FP_Arms_Rifle_01_Run.fbx` | `rifle_run` |
| `Cycles/FP_Arms_Rifle_01_Walk.fbx` | `rifle_walk` |
| `Cycles/FP_Arms_Rifle_01_Walk_Aiming.fbx` | `rifle_walk_aiming` |
| `Cycles/FP_Arms_Rifle_01_Walk_Crouching.fbx` | `rifle_walk_crouching` |
| `OneTimeAnimations/FP_Arms_Rifle_01_Fire.fbx` | `rifle_fire` |
| `OneTimeAnimations/FP_Arms_Rifle_01_Fire_Aiming.fbx` | `rifle_fire_aiming` |
| `OneTimeAnimations/FP_Arms_Rifle_01_Interact.fbx` | `rifle_interact` |
| `OneTimeAnimations/FP_Arms_Rifle_01_Reload.fbx` | `rifle_reload` |
| `Poses/FP_Arms_Rifle_01_AimPose.fbx` | `rifle_aim_pose` |
| `Poses/FP_Arms_Rifle_01_BasePose.fbx` | `rifle_base_pose` |
| `TransitionAnimations/FP_Arms_Rifle_01_AimStart.fbx` | `rifle_aim_start` |
| `TransitionAnimations/FP_Arms_Rifle_01_AimEnd.fbx` | `rifle_aim_end` |
| `TransitionAnimations/FP_Arms_Rifle_01_Draw.fbx` | `rifle_draw` |
| `TransitionAnimations/FP_Arms_Rifle_01_Hide.fbx` | `rifle_hide` |

(La pompe ajoute `shotgun_reload_start`, `shotgun_reload_step`, `shotgun_reload_end` et nomme `shotgun_interact` son clip `Interaction`.)

### 7.5 Exécution du pipeline

Prérequis : **Blender 4.2 LTS ou plus récent** (testé uniquement pour la syntaxe Python lors de la création du dépôt : Blender n'était pas installé sur la machine de développement).

```bash
# Tout convertir (environ 2 à 5 minutes selon la machine)
blender --background --factory-startup \
  --python tools/asset_pipeline/blender/convert_ue_assets.py -- \
  --manifest tools/asset_pipeline/manifest.json

# Convertir seulement certaines cibles
blender --background --factory-startup \
  --python tools/asset_pipeline/blender/convert_ue_assets.py -- \
  --only blockout_kit,weapon:rifle,arms:rifle

# Voir le plan sans rien écrire
blender --background --factory-startup \
  --python tools/asset_pipeline/blender/convert_ue_assets.py -- --dry-run
```

Le script :

1. lit `tools/asset_pipeline/manifest.json` (sources, sorties, noms canoniques, préfixes) ;
2. pour chaque cible : repart d'une scène vide, importe les FBX, reconstruit les matériaux rétro, importe les animations (renommées, `use_fake_user`, objets dupliqués supprimés), vérifie la taille de la boîte englobante, exporte en `.glb` avec `export_animation_mode = "ACTIONS"` ;
3. copie les textures d'appoint (FX, icônes HUD, albedo des bras) ;
4. écrit `tools/asset_pipeline/reports/last_run_report.json` (statut, durées, nombre d'objets, animations avec durées, avertissements).

**Sorties attendues :** (déjà présents, convertis avec les sites web `https://almighty.you/fbx-to-glb` pour le pistolet et le fusil, puis `https://mint.gg/fbx-to-glb` pour la SMG et le fusil à pompe, sans animations : `models/weapons/pistol_01.glb`, `rifle_01.glb`, `smg_01.glb` et `shotgun_01.glb` ; les noms de textures attendus par les FBX sont dans `fbx_texture_name`, et le convertisseur en ligne exige une copie de l'albedo renommée ainsi)

```
Assets/game/models/weapons/pistol_01.glb        + icons/weapon_pistol.png
Assets/game/models/weapons/rifle_01.glb         + icons/weapon_rifle.png
Assets/game/models/weapons/smg_01.glb           + icons/weapon_smg.png
Assets/game/models/weapons/shotgun_01.glb       + icons/weapon_shotgun.png
Assets/game/models/arms/fp_arms_pistol.glb      (17 animations pistol_*)
Assets/game/models/arms/fp_arms_rifle.glb       (17 animations rifle_*)
Assets/game/models/arms/fp_arms_smg.glb         (17 animations smg_*)
Assets/game/models/arms/fp_arms_shotgun.glb     (19 animations shotgun_*)
Assets/game/models/fx/fx_and_props.glb
Assets/game/models/props/blockout_kit.glb
Assets/game/textures/{fx,arms}/…
```

**Contrôles après conversion (obligatoires) :**

| Contrôle | Attendu | Si échec |
|---|---|---|
| Taille max du kit blockout | ≈ 2,0 m | Vérifier `apply_unit_scale` / `UnitScaleFactor` du FBX |
| Longueur du fusil | ≈ 0,83 m | Idem |
| Longueur de la SMG | ≈ 0,72 m | Idem |
| Longueur du fusil à pompe | ≈ 0,94 m | Idem |
| Nombre et noms des animations de bras | 17 (19 pour la pompe), préfixés `<arme>_` | Vérifier le rapport JSON et le préfixe des fichiers |
| Squellette des bras | 63 os, un seul `AnimationPlayer` par GLB | Vérifier que les armatures dupliquées sont bien supprimées |
| Rendu dans Bevy | Textures nettes (nearest), pas de reflets brillants | Vérifier le matériau Principled (Specular 0, Roughness 1) |
| Poids | Chaque GLB < 15 Mo (indicatif) | Réduire les clips de pose ou la précision d'échantillonnage |

**Dépannage connu :** selon la version de Blender, l'API des actions (4.4+ : actions à emplacements) ou les noms d'entrées du Principled BSDF (`Specular` vs `Specular IOR Level`) changent ; le script tolère les deux. Si l'exporteur ignore une action, vérifier qu'elle est bien marquée `use_fake_user` et que la case « Exporter toutes les actions » (mode ACTIONS) est active dans les options d'export. Consigner tout écart dans le doc 03 (risques).

### 7.6 Intégration dans Bevy (étape M2)

1. **Chargement d'un GLB** : `asset_server.load(GltfAssetLabel::Scene(0).from_asset("game/models/weapons/rifle_01.glb"))` puis `commands.spawn(WorldAssetRoot(handle))` (API Bevy 0.20 : `SceneRoot` n'existe plus ; le handle est un `Handle<WorldAsset>`). **Fait pour le pistolet et le fusil** dans `weapons.rs` (`sync_viewmodel`, `apply_glb_viewmodel`, chargement à la demande avec repli cubes et échec mémorisé) ; reste à faire : préchargement dans `Loading` pour les autres assets, bras et animations.
2. **Vue d'arme** : créer une **seconde caméra** dédiée à la vue d'arme (même fenêtre, ordre supérieur, `ClearColorConfig::None`, FOV ~55°) avec un calque de rendu dédié pour que l'arme ne traverse jamais les murs ; la caméra du monde rend l'arène et le HUD. Alternative simple pour M2 : enfant de la caméra du joueur avec un `near` très proche et un modèle réduit à 80 %.
3. **Animations** : créer un `AnimationGraph` à partir des clips du `AnimationPlayer` du GLB (les noms ci-dessus servent de clés), définir les transitions (boucles de locomotion ← → tirs/rechargements) ; les événements de gameplay (`WeaponEvent`, vitesse issue de `MoveState`) choisissent l'état d'animation.
4. **Table de correspondance gameplay → animation de bras :**

   | État / événement | Animation de bras |
   |---|---|
   | Immobile, visée basse | `<arme>_breathing` |
   | Marche | `<arme>_walk` |
   | Course | `<arme>_run` |
   | Accroupi (immobile / marche) | `<arme>_breathing_crouching` / `<arme>_walk_crouching` |
   | Visée (M4) | `<arme>_breathing_aiming`, `<arme>_walk_aiming`, transitions `aim_start` / `aim_end` |
   | Tir | `<arme>_fire` (ou `fire_aiming`) en couche superposée, sans couper la locomotion |
   | Rechargement | `<arme>_reload` (pompe : `reload_start`, `reload_step` × n, `reload_end`) |
   | Changement d'arme | `<arme>_draw` / `<arme>_hide` |
   | Interagir (M3+) | `<arme>_interact` |

5. **Sons d'arme** : les clips `fire` / `reload` de l'arme (armature de l'arme elle-même : culasse, chargeur) sont prévus pour être joués sur le GLB `*_01.glb` en parallèle des bras. En M4, synchroniser les deux `AnimationPlayer` (même durée de rechargement).
6. **Icônes HUD** : `icons/weapon_<id>.png` (512 × 256) affichées dans l'emplacement d'arme ou l'écran de sélection.
7. **Blockout kit** : remplacer les cubes procéduraux de `level.rs` par des instances de `blockout_kit.glb` (mêmes centres/demi-tailles) ou conserver les cubes colorés (le blockout procédural est déjà lisible et sans coût de chargement). Les colliders restent ceux de `ironwake_core::level`.
8. **FX** : `fx_and_props.glb` + `textures/fx/*.png` pour les flashs, impacts et particules (M4, avec `bevy_hanabi` ou des sprites simples).
9. **Validation** : le fallback blockout de la vue d'arme reste en place tant qu'un GLB n'est pas déclaré disponible ; passer d'un mode à l'autre se fait par un booléen de `GameAssets` (M2), sans casser le jeu si les fichiers manquent.

> **Point de vigilance API :** Bevy fait évoluer son API d'animation à chaque version (graphes, transitions, slots). Au moment de M2, s'appuyer sur les exemples `examples/animation/animation_graph.rs` et `examples/gltf/load_gltf.rs` de la version installée avant d'écrire le code d'animation.

---

## 8. Physique et collisions

| Aspect | Actuel (M3) | Cible M4+ |
|---|---|---|
| Déplacement du joueur | Contrôleur cinématique maison (`ironwake_core::movement`) contre des `Aabb` | Avian 0.8 (ou Rapier 0.37) : capsule + `KinematicCharacterController` / corps rigide, ou conservation du contrôleur maison |
| Tirs | Rayons `Aabb::ray_hit` (décor, cibles, ennemis ; joueur pour les tirs ennemis) | Idem ; les tirs restent des rayons (hitscan) |
| Ennemis | Cinématiques : cerveau pur (`core::enemy`), A* sur grille (`core::nav`), glissement `slide_move` | Personnages physiques + séparation, ou conservation du cinématique |
| Objets dynamiques | Aucun | Caisses poussables, débris, douilles, grenades (si ajoutées) |
| Ragdolls | Aucun | Optionnel M4/M6 |

**Décision M3 :** le contrôleur cinématique maison est conservé pour le joueur **et** les ennemis (cerveau + A* + `slide_move`), ce qui évite toute régression de mouvement. Avian/Rapier reste à l'étude pour les objets dynamiques et débris (M4+).

**Critères de choix pour M3 :**

- **Avian 0.8** : ECS pur, développement actif, bonne intégration Bevy ; API à apprendre.
- **Rapier 0.37** (`bevy_rapier3d`) : très mature, documentation abondante, dépendance à rapier.
- **Rester maison** si les ennemis sont des capsules cinématiques : zéro dépendance, zéro risque de régression, mais pas de débris physiques.

**Stratégie de migration sans réécriture :** `PlayerIntent`, `MoveConfig`, `MoveState`, `Arena::colliders()` et les messages restent les mêmes. Seul le corps de `move_player` (et éventuellement `core::movement`) change de backend. Les tests du noyau restent la référence de comportement (vitesse, saut, blocage par un mur).

---

## 9. Rendu

| Sujet | M1 | Notes / suite |
|---|---|---|
| Filtrage des textures | `ImagePlugin::default_nearest()` ; GLB : `GltfLoaderSettings` (`override_sampler = true`, `ImageSamplerDescriptor::nearest()`) | Rendu pixel-perfect, cohérent avec le pack |
| Matériaux | `StandardMaterial` : `perceptual_roughness = 1.0`, `reflectance = 0.0` | Recommandations du Readme ; émission pour piliers et cibles |
| Éclairage | `DirectionalLight` (9 000 lx, ombres), `PointLight` chaud (6 × 10⁶ lm, portée 40 m), `GlobalAmbientLight` (220) | Réglages à ajuster au playtest |
| Ombres | `shadow_maps_enabled: true` sur le soleil uniquement | Carte d'ombre par défaut (1024) ; 4096 si nécessaire |
| Blockout | 1 cube unité partagé, mis à l'échelle par bloc | 12 objets, 4 matériaux |
| Caméra | `Camera3d`, FOV vertical 75° (60° en visée ADS, transition ≈ 0,1 s), near 0.05, far 250 | `Hdr` non activé pour l'instant |
| Post-traitement | Aucun | Tonemapping et étalonnage M4 ; pixel-perfect via rendu basse résolution optionnel (M4) |
| Vue d'arme | Cubes procéduraux enfants de la caméra, recentrés en visée (ADS) | Remplacée par les GLB + caméra dédiée en M2 |

**Objectifs de performance (non mesurés à ce stade) :** 60 images/s à 1280 × 720 sur GPU intégré récent ; moins de 16 ms par frame en jeu ; démarrage jusqu'au menu < 3 s ; entrée en partie < 1 s (hors premier chargement des GLB).

**Leviers prévus :** instanciation des blocs et des débris, un seul maillage cube, pas d'allocation dans le pas fixe (les colliders sont pré-calculés dans `CurrentArena`), messages Bevy plutôt que callbacks, pool d'entités pour projectiles/particules (M4).

---

## 10. Interface (Bevy UI 0.20)

- **Widgets** : `bevy::ui_widgets::{Button, ActivateOnPress, Activate, observe}`. `Button` est « headless » (comportement seul) ; le style vient de `Node`, `BackgroundColor`, `BorderColor`. `Hovered` (`bevy::picking::hover`) suit le survol via le backend de picking.
- **Observateurs** : `observe(system)` attache un observateur à l'entité bouton ; l'événement `Activate` déclenche l'action (`NextState`, `Paused`, `AppExit`). Pas de système global qui scrute tous les boutons.
- **Helpers** : `px(…)`, `percent(…)`, `UiRect::all(px(…))`, `BorderRadius::all(….)`, `FontSize::Px(…)`.
- **Caméras et UI** : dans `MainMenu`, une `Camera2d` dédiée rend l'interface (aucune caméra 3D n'existe). Dans `Playing`, la caméra 3D du joueur est l'unique caméra et sert de caméra UI par défaut (HUD, pause). Ne jamais laisser deux caméras actives se disputer l'écran.
- **Nettoyage** : `DespawnOnExit` sur le nœud racine du HUD, l'écran de chargement (`Loading`), la caméra 2D et le menu (`MainMenu`), la superposition de fin de partie (`Playing`) ; la superposition de pause est gérée à la main par `sync_pause_overlay` (réagit à `Paused`), celle de fin de partie par `sync_game_over_overlay` (réagit à `GameOver`, `GlobalZIndex(60)`).
- **Texte** : `Text::new`, `TextFont { font_size: FontSize::Px(..), .. }`, `TextColor`, mutation par `**text = format!(…)`. Police par défaut = ASCII seulement ⇒ textes sans accents. Police pixel OFL à intégrer (M2/M5).
- **Limites connues de M1** : pas de navigation clavier complète dans les menus (Tab/Entrée), pas de mise à l'échelle responsive autre que `percent`, pas d'écran de réglages.

---

## 11. Racine des assets, configuration, sauvegarde

- Bevy résout `file_path` relativement à : `BEVY_ASSET_ROOT` s'il est défini, sinon `CARGO_MANIFEST_DIR` (au moment de la compilation), sinon le dossier de l'exécutable.
- `crates/game/src/main.rs` fixe `AssetPlugin { file_path: "Assets" }`. Le dossier existant `Assets/` (majuscule) est donc la racine, ce qui correspond à l'arborescence fournie (`Assets/BlockoutAssets`, `Assets/RetroWeaponsPack`). Sur Windows la casse est indifférente ; sur Linux/macOS, `Assets` doit rester avec une majuscule.
- `.cargo/config.toml` définit `BEVY_ASSET_ROOT = { value = ".", relative = true }` : lancé depuis n'importe quel dossier du workspace avec `cargo run -p ironwake`, Bevy cherche `<workspace>/Assets`.
- **Ne pas déplacer les dossiers sources** : `Assets/RetroWeaponsPack` et `Assets/BlockoutAssets` restent en place. Seul `Assets/game/` est produit/utilisé à l'exécution.
- **Distribution** : copier l'exécutable et le dossier `Assets/game` (renommé `Assets/` à côté de l'exécutable) ; ne pas embarquer les sources brutes (731 Mo) ni `tools/`. L'écran `Loading` tolère l'absence de fichiers (repli) mais les modèles manquants ne s'afficheront pas.
- **Sauvegarde (M5)** : `save.rs` persistera `UserSettings` et la progression dans un RON versionné, dans le dossier de configuration du système (`dirs` ou variable d'environnement). En M1, les réglages sont des valeurs par défaut en mémoire.

---

## 12. Tests et qualité

### 12.1 Ce qui est testé automatiquement

`cargo test -p ironwake-core` exécute **86 tests** unitaires rapides (aucun GPU, aucune dépendance à Bevy ; dernier résultat : 86 passed, 0 failed) :

| Module | Exemples de tests |
|---|---|
| `health` | dégâts et élimination, cible déjà morte, dégâts négatifs, soins bornés, réinitialisation |
| `collision` | ordre des coins, chevauchement strict, rayon sur la face la plus proche, `max_dist`, rayon parallèle, origine à l'intérieur, rayon diagonal |
| `rng` | reproductibilité, graine nulle, bornes de `next_f32`, échantillonnage du disque |
| `weapon` | semi (une pression = un tir), cadence automatique sur 1 s, rechargement complet/partiel, chargeur plein, tir à vide + rechargement auto, chute des dégâts, dispersion en visée, réserve bornée |
| `arsenal` | emplacement initial, changement d'emplacement, erreurs d'index |
| `catalogue` | ordre des emplacements, cohérence interne des 4 fiches, **fichiers RON = repli intégré** |
| `movement` | chute et repos au sol, marche vers −Z, mur infranchissable, saut (hauteur ≈ 1,27 m) et atterrissage, couvert central de 1,2 m franchi au saut (caisses de 1,5 m non), pas de double saut, accroupi (hauteur et vitesse), plafond bas, sprint, diagonale sans bonus, `dt` nul/négatif |
| `level` | composition de l'arène, altitude du sol, apparition dégagée, cibles sur sol libre, enceinte fermée par les murs, point d'apparition hors bloc |
| `enemy` | cohérence des 3 archétypes, poursuite, préparation → attaque → récupération, annulation d'un coup de mêlée hors portée, tir annulé sans ligne de vue, poursuite de la dernière position connue, cible hors de portée de vue, cerveau mort |
| `waves` | budget par vague, délai de départ, budget dépensé à l'intervalle prévu, plafond d'actifs, répit entre vagues, reproductibilité par graine, présence des 3 archétypes |
| `nav` | grille de Hangar 01, arène vide, chemin vers les 3 cibles, contournement du couvert central et d'un pilier, pièce fermée inatteignable, rattachement d'un point dans un obstacle, glissement sans encastrement |
| `pickups` | cohérence des tables de butin, fréquences de tirage sur 40 000 essais, reproductibilité par graine, expiration après 25 s (`dt` négatif ignoré), portée horizontale seule, ramassage hors portée sans effet, munitions (1 ou 2 chargeurs, borné à la réserve, sans effet si pleine), soins bornés aux PV max |

Côté `ironwake`, quelques petits tests unitaires existent (`settings::tests::defaults_are_usable`, `stats::tests` × 3) ; ils n'ont **pas** été exécutés faute de compilation de l'application. Le reste (ECS, rendu) relève des tests d'intégration headless (M1, à faire) et de la checklist manuelle.

### 12.2 Ce qui n'est pas testé automatiquement

- Le rendu, l'interface et les entrées réelles (vérification manuelle, checklist du doc 03 § 12.3).
- Le script Blender (non exécuté à la création du dépôt ; validation par le rapport JSON en M2).
- Le ressenti (playtest humain).

### 12.3 Commandes de vérification

```bash
cargo test -p ironwake-core          # tests du noyau (rapides)
cargo check -p ironwake              # vérification de types de l'application
cargo build -p ironwake              # compilation binaire
cargo clippy --workspace --all-targets
cargo fmt --all -- --check
```

### 12.4 Intégration continue (workflow écrit, non exécuté)

Le fichier `.github/workflows/ci.yml` définit deux jobs : `core` (format, clippy `ironwake-core`, tests du noyau) et `app` (clippy + `cargo check -p ironwake` sur `windows-latest` et `ubuntu-latest`, avec les paquets système Linux : `libasound2-dev`, `libudev-dev`, `libwayland-dev`, `libxkbcommon-dev`). Il n'a encore jamais tourné ; le premier passage servira aussi de compilation de référence de l'application.

---

## 13. Conventions de code et de travail

- **Langue** : code (identifiants) en anglais, commentaires, documentation et messages d'interface en français (ASCII pour les textes affichés).
- **Formatage** : `rustfmt` (édition 2024, largeur 100). `cargo fmt --all` avant chaque commit.
- **Lints** : `cargo clippy --workspace --all-targets` sans avertissement avant de fusionner. Pas de `unsafe` en M1.
- **Documentation** : chaque module commence par `//!` (but, responsabilités, liens) ; les types publics du noyau ont un doc-comment.
- **Erreurs** : pas de `panic!`/`unwrap` hors invariants démontrés (ex. `WeaponCatalogue::get` sur un `WeaponId` toujours présent) ; les erreurs d'asset sont journalisées et dégradées proprement.
- **Tests** : un test par règle du noyau ; nommer les tests en anglais (`snake_case`), messages d'échec en français.
- **Messages ECS** : `#[derive(Message)]` + `app.add_message::<T>()` ; les messages décrivent un fait passé.
- **Ordre des systèmes** : chaîner explicitement (`chain()`) quand l'ordre compte (entrées → arme → combat) ; sinon laisser Bevy paralléliser.
- **Git** : une branche par jalon (`m2-assets`), commits petits et atomiques, message à l'impératif (≤ 72 caractères pour la première ligne, corps expliquant le pourquoi). Ne pas committer `target/`, les rapports générés ni les `.blend1`.
- **Assets** : ne jamais modifier les dossiers sources ; toute transformation passe par `tools/asset_pipeline` et se retrouve dans `Assets/game/`.

---

## 14. Évolutivité : points d'extension

| Besoin | Où intervenir | Ce qui ne doit pas changer |
|---|---|---|
| Nouvelle arme | `WeaponId`, `catalogue.rs`, RON, vue d'arme, manifeste | Le HUD, `combat.rs`, `combat.rs` (lit le catalogue) |
| Nouvel ennemi | `core::enemy` (`EnemyKind`, `EnemySpec` + `builtin_enemy_spec`), `enemies.rs` (visuel, indice `kind_index`), `core::waves` (coût) | `EnemyBrain`, `NavGrid`, `ShotsFired`/`HitConfirmed` |
| Nouvelle arène | `ironwake_core::level` (remplacer `blockout_arena()` par un chargement RON) | `CurrentArena`, `level.rs` (rendu générique des `Block`) |
| Nouveau mode | `GameMode` (variante) + module dédié (modèle : `survival.rs`) + entrée au menu | `AppState`, `gameplay_active`, le noyau |
| Physique | `player.rs::move_player`, `combat.rs` | `PlayerIntent`, `MoveConfig`, les tests du noyau |
| Audio | `audio.rs` : écouter `ShotsFired`, `HitConfirmed`, `WeaponEvent` | Aucun module existant |
| Réseau | Séparer un serveur autoritaire réutilisant `ironwake-core` | Le noyau (déjà sans Bevy, déterministe) |

La règle d'or : **le noyau ne connaît pas Bevy ; l'application ne connaît pas les détails des assets ; les assets ne contiennent pas de logique.** Tant que ces trois frontières tiennent, le projet reste modulaire.
