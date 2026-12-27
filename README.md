# IRONWAKE

FPS rétro en Rust construit avec [Bevy](https://bevyengine.org/) 0.20 (édition 2024).
Le joueur affronte des vagues d'ennemis dans une arène, avec quatre armes (pistolet, fusil, SMG, fusil à pompe), un mode Entraînement et un mode Survie.

> **État :** prototype en cours de développement. Le noyau de règles (`ironwake-core`) est testé (86 tests) ; l'application Bevy (`ironwake`) est écrite mais n'a pas encore été recompilée après les derniers ajouts (voir `docs/03-plan-developpement.md`, § 15). Le rendu n'a pas encore été validé en jeu.

## Prérequis

- Rust stable **1.97.1** ou plus récent (installé avec [rustup](https://rustup.rs/)).
- Windows ou Linux. Sous Linux, Bevy a besoin de paquets système :
  `sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev` (voir `.github/workflows/ci.yml`).
- Un GPU Vulkan ou DX12 pour jouer (le build, lui, n'en a pas besoin).

## Récupérer le dépôt sur un autre PC

Le dépôt est **public** : sur l'autre PC, aucun compte GitHub n'est nécessaire pour le cloner ou télécharger l'archive.

```bash
git clone https://github.com/1processeurs2pc/ironwake.git
cd ironwake
```

Sans Git, tu peux aussi télécharger une archive : page du dépôt → bouton **Code** → **Download ZIP**, puis décompresse le dossier.

## Commandes

Depuis la racine du dépôt :

```bash
cargo run -p ironwake --release   # jouer (release recommandé pour les performances)
cargo run -p ironwake             # jouer en debug
cargo test -p ironwake-core       # tests du noyau (rapides, sans GPU)
cargo check -p ironwake           # vérifier que l'application compile
cargo fmt --all -- --check        # formatage
```

Le premier build télécharge et compile Bevy : compter plusieurs minutes et plusieurs Go de disque.

## Structure

```
crates/core/   ironwake-core : règles de jeu pures (armes, ennemis, vagues, déplacement,
               collisions, navigation, ramassages), sans Bevy
crates/game/   ironwake : application Bevy (rendu, entrées, HUD, audio, vue d'arme)
Assets/game/   assets utilisés par le jeu (GLB des 4 armes, fiches RON des armes, …)
docs/          conception (01), architecture technique (02), plan de développement (03)
tools/         manifeste et script Blender du pipeline d'assets
```

## Assets

- `Assets/game/` est versionné : le jeu démarre avec ce dossier.
- `Assets/RetroWeaponsPack/` (pack d'art brut du fournisseur : ~710 Mo de FBX, `.blend` et textures) **n'est pas dans le dépôt** : trop lourd pour Git. Il ne sert qu'à relancer la conversion Blender (`tools/asset_pipeline/`). Pour l'avoir sur une autre machine, copie le dossier `Assets/RetroWeaponsPack/` depuis ce PC (ou son archive d'origine) au même endroit.
- Les GLB des armes (`pistol_01.glb`, `rifle_01.glb`, `smg_01.glb`, `shotgun_01.glb`) ont été convertis avec des sites en ligne puis normalisés (voir `docs/03-plan-developpement.md`, § 15). Ils n'ont pas encore d'animations.

## Documentation

- `docs/01-conception-jeu.md` — ce qu'est le jeu, les règles, l'équilibrage.
- `docs/02-architecture-technique.md` — comment le projet est construit.
- `docs/03-plan-developpement.md` — jalons, tâches, journal des modifications.

## Intégration continue

`.github/workflows/ci.yml` tourne à chaque push : formatage, clippy et tests du noyau, puis clippy et `cargo check` de l'application sous Windows et Linux. Les résultats sont dans l'onglet **Actions** du dépôt.
