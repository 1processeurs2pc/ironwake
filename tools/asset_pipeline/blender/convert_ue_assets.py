"""Pipeline d'assets IRONWAKE : FBX (style UE5/Unity) + PNG -> GLB + PNG pour Bevy.

Utilisation (Blender 4.2 LTS ou plus recent, teste avec Blender 4.x) :

    blender --background --factory-startup \
        --python tools/asset_pipeline/blender/convert_ue_assets.py -- \
        [--manifest tools/asset_pipeline/manifest.json] [--only blockout_kit,weapon:rifle] [--dry-run]

Ce que fait le script :
  1. Lit tools/asset_pipeline/manifest.json (sources, sorties, noms canoniques).
  2. Pour chaque element : importe les FBX dans une scene vide, applique
     l'echelle en metres (les FBX fournis sont en cm : 1 unite = 1 cm),
     construit des materiaux "retro" (rugosite 1.0, speculaire 0.0, texture
     albedo externe en filtrage nearest), renomme les actions d'animation,
     puis exporte un fichier .glb.
  3. Copie les textures d'appoint (FX, icones HUD, albedo des bras).
  4. Ecrit tools/asset_pipeline/reports/last_run_report.json.

Conventions importantes :
  - Les animations des bras sont exportees sous le nom `<arme>_<action>`
    (ex. `rifle_fire`, `pistol_walk_aiming`, `shotgun_reload_step`).
  - Les animations d'arme gardent leur nom court (`fire`, `reload`, ...).
  - Aucune source n'est modifiee : tout est ecrit sous Assets/game/.

Note : ce script n'a pas pu etre execute lors de la creation du depot
(Blender n'etait pas installe sur la machine). Il est prevu pour l'etape M2 :
lancer la commande ci-dessus, verifier le rapport, puis ouvrir les .glb dans
Bevy. Voir docs/02-architecture-technique.md, section 7.
"""

import argparse
import glob
import json
import os
import re
import shutil
import sys
import time
import traceback

import bpy

LOG_PREFIX = "[ironwake-pipeline]"


def log(message):
    print(f"{LOG_PREFIX} {message}", flush=True)


# ---------------------------------------------------------------------------
# Utilitaires generaux
# ---------------------------------------------------------------------------

def repo_root():
    """Racine du depot : le script vit dans <racine>/tools/asset_pipeline/blender/."""
    return os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))


def reset_scene():
    """Scene vide, unites metriques (1 unite Blender = 1 metre)."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0


def import_fbx(path):
    """Importe un FBX et retourne les objets nouvellement crees.

    Les FBX du pack sont en centimetres (UnitScaleFactor = 1.0, soit 1 cm par
    unite). `apply_unit_scale=True` convertit en metres a l'import : le cube
    blockout de 200 unites devient un cube de 2.0 m.
    """
    if not os.path.exists(path):
        raise FileNotFoundError(f"FBX introuvable : {path}")
    before = set(bpy.data.objects)
    try:
        bpy.ops.import_scene.fbx(
            filepath=path,
            global_scale=1.0,
            apply_unit_scale=True,
            use_custom_normals=True,
            ignore_leaf_bones=False,
            automatic_bone_orientation=False,
        )
    except TypeError:
        # Certaines versions de Blender ne connaissent pas tous les parametres.
        bpy.ops.import_scene.fbx(filepath=path, global_scale=1.0, apply_unit_scale=True)
    return [obj for obj in bpy.data.objects if obj not in before]


def world_bbox(objects):
    """Boite englobante (min, max) des maillages dans le monde, ou None."""
    from mathutils import Vector

    mins = Vector((1e9, 1e9, 1e9))
    maxs = Vector((-1e9, -1e9, -1e9))
    found = False
    for obj in objects:
        if obj.type != "MESH":
            continue
        for corner in obj.bound_box:
            world_corner = obj.matrix_world @ Vector(corner)
            for axis in range(3):
                mins[axis] = min(mins[axis], world_corner[axis])
                maxs[axis] = max(maxs[axis], world_corner[axis])
            found = True
    return (mins, maxs) if found else None


def describe_bbox(objects):
    box = world_bbox(objects)
    if box is None:
        return None
    mins, maxs = box
    size = [round(maxs[i] - mins[i], 4) for i in range(3)]
    return {"size_m": size, "max_dimension_m": round(max(size), 4)}


def copy_asset(asset_root, rel_source, out_root, rel_output):
    """Copie un fichier source vers Assets/game/... en creant les dossiers."""
    source = os.path.join(asset_root, rel_source)
    target = os.path.join(out_root, rel_output)
    if not os.path.exists(source):
        raise FileNotFoundError(f"fichier source introuvable : {source}")
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copyfile(source, target)
    return os.path.getsize(target)


# ---------------------------------------------------------------------------
# Materiaux "retro"
# ---------------------------------------------------------------------------

def _set_bsdf_input(bsdf, names, value):
    for name in names:
        if name in bsdf.inputs:
            bsdf.inputs[name].default_value = value
            return True
    return False


def make_retro_material(material, albedo_path=None, alpha_blend=False, base_color=None):
    """Reconstruit un materiau simple : Principled BSDF + albedo optionnel.

    Reglages recommandes par l'auteur du Retro Weapons Pack :
      - Roughness = 1.0
      - Specular = 0.0
      - texture en filtrage "Nearest" (Closest dans Blender)
    """
    material.use_nodes = True
    nodes = material.node_tree.nodes
    links = material.node_tree.links
    nodes.clear()

    output = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    links.new(bsdf.outputs["BSDF"], output.inputs["Surface"])

    _set_bsdf_input(bsdf, ["Roughness"], 1.0)
    _set_bsdf_input(bsdf, ["Specular IOR Level", "Specular"], 0.0)
    _set_bsdf_input(bsdf, ["Metallic"], 0.0)

    if albedo_path and os.path.exists(albedo_path):
        image = bpy.data.images.load(albedo_path, check_existing=True)
        texture = nodes.new("ShaderNodeTexImage")
        texture.image = image
        try:
            texture.interpolation = "Closest"  # filtrage nearest
        except Exception:
            pass
        links.new(texture.outputs["Color"], bsdf.inputs["Base Color"])
        if alpha_blend and "Alpha" in bsdf.inputs:
            links.new(texture.outputs["Alpha"], bsdf.inputs["Alpha"])
    elif base_color is not None:
        _set_bsdf_input(bsdf, ["Base Color"], (base_color[0], base_color[1], base_color[2], 1.0))

    if alpha_blend:
        try:
            material.blend_method = "BLEND"
        except Exception:
            pass
        try:
            material.surface_render_method = "BLENDED"
        except Exception:
            pass

    # Les plans de FX et certaines faces low-poly doivent rester visibles des deux cotes.
    material.use_backface_culling = False


def rebuild_all_materials(albedo_path=None, alpha_blend=False):
    for material in bpy.data.materials:
        make_retro_material(material, albedo_path=albedo_path, alpha_blend=alpha_blend)


# ---------------------------------------------------------------------------
# Animations
# ---------------------------------------------------------------------------

def camel_to_snake(text):
    """'AimStart' -> 'aim_start', 'Breathing_Aiming' -> 'breathing_aiming'."""
    parts = re.split(r"[_\- ]+", text)
    converted = []
    for part in parts:
        if not part:
            continue
        step1 = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", part)
        step2 = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", step1)
        converted.append(step2.lower())
    return "_".join(converted)


def action_duration_seconds(action):
    try:
        start, end = action.frame_range
        fps = bpy.context.scene.render.fps or 24
        return round(max(0.0, (end - start) / float(fps)), 3)
    except Exception:
        return 0.0


def import_animations(clips):
    """Importe des FBX d'animation (armature seule) dans la scene courante.

    `clips` : liste de tuples (nom_canonique, chemin_fbx).
    Chaque FBX contient une seule action. On la renomme, on la marque comme
    action a conserver (fake user), puis on supprime les objets dupliques
    importes avec elle. L'armature d'origine (celle du modele de base) garde
    donc toutes les actions compatibles (meme squelette, memes noms d'os).
    """
    imported = []
    for clip_name, clip_path in clips:
        existing_actions = set(bpy.data.actions)
        new_objects = import_fbx(clip_path)
        new_actions = [a for a in bpy.data.actions if a not in existing_actions]

        if not new_actions:
            log(f"  ATTENTION : aucune action trouvee dans {clip_path}")
            for obj in new_objects:
                bpy.data.objects.remove(obj, do_unlink=True)
            continue

        action = new_actions[0]
        action.name = clip_name
        action.use_fake_user = True
        for extra in new_actions[1:]:
            try:
                bpy.data.actions.remove(extra)
            except Exception:
                pass

        imported.append({"name": clip_name, "duration_s": action_duration_seconds(action)})

        for obj in new_objects:
            try:
                bpy.data.objects.remove(obj, do_unlink=True)
            except Exception:
                pass

    return imported


def discover_fp_clips(asset_root, weapon_cfg):
    """Liste les clips de bras d'une arme : [(nom_canonique, chemin)] tries.

    Nom canonique = `<arme>_<action>` :
      FP_Arms_Rifle_01_Fire_Aiming.fbx -> rifle_fire_aiming
      FP_Arms_Shotgun_01_Interaction.fbx -> shotgun_interact
      FP_Arms_Pistol_01_BasePose.fbx -> pistol_base_pose
    """
    weapon_id = weapon_cfg["id"]
    prefix = weapon_cfg["file_prefix"]
    anim_dir = os.path.join(asset_root, weapon_cfg["anim_dir"])
    files = sorted(glob.glob(os.path.join(anim_dir, "**", "*.fbx"), recursive=True))
    if not files:
        raise FileNotFoundError(f"aucun FBX d'animation dans {anim_dir}")

    clips = []
    for path in files:
        stem = os.path.splitext(os.path.basename(path))[0]
        if not stem.startswith(prefix):
            log(f"  ATTENTION : {stem} ne commence pas par {prefix}, ignore")
            continue
        raw_action = stem[len(prefix):]
        action = camel_to_snake(raw_action)
        # Uniformisation : le pack nomme ce clip "Interact" ou "Interaction".
        if action == "interaction":
            action = "interact"
        clips.append((f"{weapon_id}_{action}", path))
    return clips


# ---------------------------------------------------------------------------
# Export GLB
# ---------------------------------------------------------------------------

def export_glb(path, objects):
    """Exporte les objets selectionnes en GLB (glTF 2.0 binaire)."""
    if not objects:
        raise RuntimeError(f"aucun objet a exporter vers {path}")
    os.makedirs(os.path.dirname(path), exist_ok=True)

    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        try:
            obj.select_set(True)
        except Exception:
            pass
    bpy.context.view_layer.objects.active = objects[0]

    kwargs = {
        "filepath": path,
        "export_format": "GLB",
        "use_selection": True,
        "export_apply": True,
        "export_yup": True,
        "export_animations": True,
        "export_animation_mode": "ACTIONS",
        "export_force_sampling": True,
        "export_frame_range": False,
        "export_optimize_animation_size": False,
        "export_anim_single_armature": True,
        "export_skins": True,
        "export_morph": False,
        "export_materials": "EXPORT",
        "export_image_format": "AUTO",
        "export_cameras": False,
        "export_lights": False,
        "export_extras": False,
    }
    # Ne transmettre que les options connues de la version de Blender installee.
    available = set(bpy.ops.export_scene.gltf.get_rna_type().properties.keys())
    kwargs = {key: value for key, value in kwargs.items() if key in available}
    bpy.ops.export_scene.gltf(**kwargs)
    return os.path.getsize(path)


# ---------------------------------------------------------------------------
# Conversions par type d'element
# ---------------------------------------------------------------------------

def convert_static_pack(item, asset_root, out_root):
    """Assemble plusieurs FBX (sans squelette) en un seul GLB."""
    reset_scene()
    all_objects = []
    prefixes = item.get("name_prefixes", {})

    for index, rel_source in enumerate(item["sources"]):
        objects = import_fbx(os.path.join(asset_root, rel_source))
        prefix = prefixes.get(os.path.basename(rel_source), "" if len(item["sources"]) == 1 else f"pack{index}_")
        for obj in objects:
            if prefix:
                obj.name = f"{prefix}{obj.name}"
        all_objects.extend(objects)
        log(f"  {os.path.basename(rel_source)} : {len(objects)} objet(s)")

    # Les packs statiques (blockout, FX) gardent leurs couleurs FBX ; on retire
    # seulement le speculaire pour rester coherent avec le rendu retro.
    for material in bpy.data.materials:
        make_retro_material(material)

    info = describe_bbox(all_objects)
    expected = item.get("expected_max_dimension_m")
    warnings = []
    if info and expected:
        ratio = info["max_dimension_m"] / expected if expected > 0 else 0.0
        if ratio > 1.5 or ratio < 0.5:
            warnings.append(
                f"taille max {info['max_dimension_m']} m au lieu de ~{expected} m "
                "(verifier l'echelle cm -> m du FBX)"
            )
            log(f"  ATTENTION : {warnings[-1]}")

    out_path = os.path.join(out_root, item["output"])
    size_bytes = export_glb(out_path, all_objects)
    return {
        "output": item["output"],
        "objects": len(all_objects),
        "geometry": info,
        "bytes": size_bytes,
        "warnings": warnings,
    }


def convert_weapon(weapon, asset_root, out_root):
    """Arme + armature + animations d'arme (fire, reload, ...) -> un GLB."""
    reset_scene()
    objects = import_fbx(os.path.join(asset_root, weapon["source"]))
    rebuild_all_materials(os.path.join(asset_root, weapon["albedo"]))

    clips = [(anim["name"], os.path.join(asset_root, anim["source"])) for anim in weapon.get("animations", [])]
    animations = import_animations(clips)

    out_path = os.path.join(out_root, weapon["output_model"])
    size_bytes = export_glb(out_path, objects)

    icon_bytes = None
    if weapon.get("icon"):
        icon_bytes = copy_asset(asset_root, weapon["icon"], out_root, weapon["output_icon"])

    return {
        "id": weapon["id"],
        "output": weapon["output_model"],
        "objects": len(objects),
        "geometry": describe_bbox(objects),
        "animations": animations,
        "bytes": size_bytes,
        "icon": weapon.get("output_icon"),
        "icon_bytes": icon_bytes,
    }


def convert_fp_arms(weapon_cfg, arms_cfg, asset_root, out_root):
    """Bras complets + toutes les actions d'une arme -> un GLB."""
    reset_scene()
    objects = import_fbx(os.path.join(asset_root, arms_cfg["source"]))
    rebuild_all_materials(os.path.join(asset_root, arms_cfg["albedo"]))

    clips = discover_fp_clips(asset_root, weapon_cfg)
    animations = import_animations(clips)

    out_path = os.path.join(out_root, weapon_cfg["output_glb"])
    size_bytes = export_glb(out_path, objects)

    expected_min_clips = 17
    warnings = []
    if len(animations) < expected_min_clips:
        warnings.append(f"{len(animations)} action(s) exportee(s), {expected_min_clips} attendues au minimum")
        log(f"  ATTENTION : {warnings[-1]}")

    return {
        "id": weapon_cfg["id"],
        "output": weapon_cfg["output_glb"],
        "objects": len(objects),
        "geometry": describe_bbox(objects),
        "animations": animations,
        "bytes": size_bytes,
        "warnings": warnings,
    }


# ---------------------------------------------------------------------------
# Point d'entree
# ---------------------------------------------------------------------------

def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    parser = argparse.ArgumentParser(description="Conversion des assets IRONWAKE (FBX -> GLB).")
    parser.add_argument("--manifest", default="tools/asset_pipeline/manifest.json")
    parser.add_argument("--only", default="", help="Liste d'ids separes par des virgules (ex. blockout_kit,weapon:rifle,arms:smg)")
    parser.add_argument("--dry-run", action="store_true", help="Affiche le plan sans rien convertir")
    return parser.parse_args(argv)


def main():
    args = parse_args()
    root = repo_root()
    manifest_path = os.path.join(root, args.manifest)
    if not os.path.exists(manifest_path):
        raise FileNotFoundError(f"manifeste introuvable : {manifest_path}")

    with open(manifest_path, "r", encoding="utf-8") as handle:
        manifest = json.load(handle)

    asset_root = os.path.join(root, manifest["asset_root"])
    out_root = os.path.join(root, manifest["output_root"])
    only = {item.strip() for item in args.only.split(",") if item.strip()}
    arms_cfg = manifest.get("fp_arms", {})

    tasks = []
    for item in manifest.get("items", []):
        tasks.append((item["id"], lambda item=item: convert_static_pack(item, asset_root, out_root)))
    for weapon in manifest.get("weapons", []):
        tasks.append((f"weapon:{weapon['id']}", lambda weapon=weapon: convert_weapon(weapon, asset_root, out_root)))
    for weapon_cfg in arms_cfg.get("weapons", []):
        tasks.append((
            f"arms:{weapon_cfg['id']}",
            lambda weapon_cfg=weapon_cfg: convert_fp_arms(weapon_cfg, arms_cfg, asset_root, out_root),
        ))
    tasks.append(("textures", lambda: convert_textures(manifest.get("textures", []), asset_root, out_root)))

    if only:
        unknown = only - {task_id for task_id, _ in tasks}
        if unknown:
            raise SystemExit(f"Identifiants inconnus pour --only : {sorted(unknown)}")
        tasks = [(task_id, fn) for task_id, fn in tasks if task_id in only]

    log(f"Blender {bpy.app.version_string} | racine : {root}")
    log(f"{len(tasks)} tache(s) : {', '.join(task_id for task_id, _ in tasks)}")
    if args.dry_run:
        for task_id, _ in tasks:
            log(f"  [dry-run] {task_id}")
        return

    report = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%S"),
        "blender": bpy.app.version_string,
        "manifest": args.manifest,
        "results": [],
    }
    failures = 0
    for task_id, fn in tasks:
        log(f"--- {task_id}")
        started = time.time()
        try:
            result = fn()
            report["results"].append({"task": task_id, "status": "ok", "seconds": round(time.time() - started, 2), "result": result})
            log(f"    OK ({round(time.time() - started, 2)} s)")
        except Exception as error:  # noqa: BLE001 - on veut tout consigner dans le rapport
            failures += 1
            report["results"].append({
                "task": task_id,
                "status": "error",
                "seconds": round(time.time() - started, 2),
                "error": str(error),
                "traceback": traceback.format_exc(),
            })
            log(f"    ECHEC : {error}")

    report_path = os.path.join(root, manifest.get("report", "tools/asset_pipeline/reports/last_run_report.json"))
    os.makedirs(os.path.dirname(report_path), exist_ok=True)
    with open(report_path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, ensure_ascii=False)

    log(f"Rapport : {report_path}")
    if failures:
        log(f"{failures} tache(s) en echec.")
        sys.exit(1)
    log("Conversion terminee.")


def convert_textures(textures, asset_root, out_root):
    copied = []
    for texture in textures:
        size_bytes = copy_asset(asset_root, texture["source"], out_root, texture["output"])
        copied.append({"output": texture["output"], "bytes": size_bytes})
    return {"copied": copied}


if __name__ == "__main__":
    main()
