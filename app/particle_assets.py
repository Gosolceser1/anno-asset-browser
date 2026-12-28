"""Load the Anno 1800 particle effects a package's emitters name.

``load_emitters`` reads each running emitter's ``.rdp`` and the textures its
materials draw with, through callables the browser hands in, and logs which
effects load and which are skipped and why. Parsed effects and decoded
textures are cached by archive path, so a package with eight chimneys of the
same smoke reads it once. Both games load the same way; a 117 emitter also
loads its materials' colour ramps and 6-way light maps (particle_117).
"""
from __future__ import annotations

import threading
import weakref
from dataclasses import dataclass, field

import particle_117
import particle_lines
import particle_normal
import particle_playback
import particle_rdp
import particle_scene


@dataclass
class Emitter:
    """One running CFG particle entry with its effect and material textures."""
    record: dict
    effect: particle_rdp.Rdp
    # material index -> texture key (the resolved archive path)
    textures: dict = field(default_factory=dict)
    # Joint-hung entries: (palette slot, bind-pose world, lead); see follow_joints.
    follow: tuple | None = None
    game: str = "1800"
    # material index -> {map role: texture key}: particle_normal's, and particle_117's
    maps: dict = field(default_factory=dict)


@dataclass
class EffectSet:
    """What a package draws: its emitters and the textures they share."""
    emitters: list = field(default_factory=list)
    images: dict = field(default_factory=dict)      # texture key -> PIL RGBA
    game: str = "1800"
    clouds: list = field(default_factory=list)      # of dust that shades (dust_shade.view)
    ground: float | None = None     # the height of the ground their shade falls on

    def __bool__(self):
        return bool(self.emitters)


class EffectCache:
    """Parsed effects and decoded textures by archive path; thread-safe. A texture
    stays while an open package (EffectSet.images) uses it: in full size all of a
    game's would take over a gigabyte."""

    def __init__(self):
        self._lock = threading.Lock()
        self._effects = {}
        self._images = weakref.WeakValueDictionary()

    def effect(self, path, read_bytes):
        """``(Rdp or None, error)`` for an archive path."""
        with self._lock:
            if path in self._effects:
                return self._effects[path]
        data = read_bytes(path)
        if not data:
            result = (None, "file not in the archives")
        else:
            try:
                result = (particle_rdp.parse_rdp(data), "")
            except particle_rdp.RdpError as exc:
                result = (None, f"not a loadable .rdp: {exc}")
        with self._lock:
            self._effects[path] = result
        return result

    def image(self, key, decode):
        """*key*'s picture in the size it ships in, or None."""
        with self._lock:
            image = self._images.get(key)
        if image is None:
            image = decode(key)
            if image is not None:
                with self._lock:
                    self._images[key] = image
        return image


def effect_path(raw):
    """Archive key of a cfg's ``FileName``."""
    return (raw or "").replace("\\", "/").strip().lower()


def material_texture(effect, material):
    """The source path a material draws with: its flipbook when it plays one,
    else the effect's atlas (refraction has no flipbook)."""
    if material.movie_tex_path and not material.bends_scene:
        return effect_path(material.movie_tex_path)
    return effect_path(effect.texture_path)


def load_emitters(particles, *, read_bytes, resolve_texture, decode_texture,
                  cache=None, log=None, game="1800"):
    """An ``EffectSet`` for the planned particle records of a package.

    *read_bytes(path)* returns archive bytes (None when missing);
    *resolve_texture(source)* the shipped .dds key for a .psd/.tga source
    ("" when none); *decode_texture(key)* its RGBA image in full size or None.
    *game* picks how the effects are drawn ("1800" or "117").
    """
    cache = cache or EffectCache()
    log = log or (lambda *_a, **_k: None)
    game = str(game)
    result = EffectSet(game=game)
    for record in particles:
        run = record.get("run") or {}
        where = {"cfg": record.get("cfg"), "index": record.get("index"),
                 "file": record.get("file")}
        if run.get("mode") not in (particle_playback.RUN_OWN, particle_playback.RUN_CLIP):
            # Off by the game's own rule is no problem; a record without a plan is.
            log("effect skipped", reason=run.get("reason", "not planned"),
                level="INFO" if run.get("mode") == particle_playback.RUN_OFF else "WARN",
                **where)
            continue
        if "matrix" not in record:
            log("effect skipped", reason="no placement matrix", **where)
            continue
        path = effect_path(record.get("file"))
        if not path.endswith(".rdp"):
            log("effect skipped", reason="not an .rdp effect", **where)
            continue
        effect, error = cache.effect(path, read_bytes)
        if effect is None:
            log("effect skipped", reason=error, **where)
            continue
        if game == "117":
            particle_117.play_lit_sheets(effect)
        emitter = Emitter(record, effect, game=game)
        _attach_textures(emitter, result, cache, resolve_texture, decode_texture, log, where)
        if game == "117":
            _attach_117_maps(emitter, result, cache, resolve_texture, decode_texture, log, where)
        _attach_normals(emitter, result, cache, resolve_texture, decode_texture, log, where)
        if not emitter.textures:
            waves = not any(m.draws_colour or m.bends_scene for m in effect.materials)
            log("effect skipped", reason=(
                "only waves: drawn into the game's water surface" if waves
                else "no material draws with a loadable texture"), **where)
            continue
        result.emitters.append(emitter)
        if game in particle_scene.EFFECTS and (
                emitter.effect.has_lines or not record.get("bound", True)):
            particle_lines.exe_numbers(game)        # here, not in the first frame
        log("effect loaded", mode=run["mode"], run=run.get("reason"),
            particles=len(effect.starts), frames=effect.frame_count,
            seconds=round(effect.duration * record.get("timeScale", 1.0), 3),
            looped=effect.looped, materials=len(effect.materials),
            drawn=sorted(emitter.textures), **where)
    return result


def _attach_textures(emitter, result, cache, resolve_texture, decode_texture, log, where):
    for k, material in enumerate(emitter.effect.materials):
        if not (material.draws_colour or material.bends_scene):
            log("effect material skipped", material=k,
                reason="wave/churn: drawn into the game's water surface", **where)
            continue
        if material.line_type and material.bends_scene:
            log("effect material skipped", material=k,
                reason="a stream that bends the scene: no shipped effect has one", **where)
            continue
        source = material_texture(emitter.effect, material)
        key = resolve_texture(source) if source else ""
        if not key:
            log("effect material skipped", material=k, texture=source,
                reason="texture not in the archives", **where)
            continue
        image = cache.image(key, decode_texture)
        if image is None:
            log("effect material skipped", material=k, texture=key,
                reason="texture did not decode", **where)
            continue
        result.images[key] = image
        emitter.textures[k] = key


def _attach_117_maps(emitter, result, cache, resolve_texture, decode_texture, log, where):
    """Each drawn material's colour ramps and 6-way light maps; a map that
    does not load is left out (the material then draws without it)."""
    for k in emitter.textures:
        maps = {}
        for role, source in particle_117.material_maps(emitter.effect.materials[k]).items():
            path = effect_path(source)
            key = resolve_texture(path)
            image = cache.image(key, decode_texture) if key else None
            if image is None:
                log("effect map skipped", material=k, role=role, texture=path,
                    reason="not in the archives" if not key else "did not decode", **where)
                continue
            result.images[key] = image
            maps[role] = key
        if ("rtbk" in maps) != ("lbtf" in maps):   # 6-way light needs both
            maps.pop("rtbk", None)
            maps.pop("lbtf", None)
        if maps:
            emitter.maps[k] = maps


def _attach_normals(emitter, result, cache, resolve_texture, decode_texture, log, where):
    """The normal map of each drawn material; without it the sprite is shaded as a ball,
    as in the games."""
    for k in emitter.textures:
        path = effect_path(particle_normal.source(emitter.effect, emitter.effect.materials[k]))
        if not path:
            continue
        key = resolve_texture(path)
        image = cache.image(key, decode_texture) if key else None
        if image is None:
            log("effect map skipped", material=k, role=particle_normal.ROLE, texture=path,
                reason="not in the archives" if not key else "did not decode", **where)
            continue
        result.images[key] = image
        emitter.maps.setdefault(k, {})[particle_normal.ROLE] = key


def follow_joints(effects, skin, skin_parts, log=None):
    """Pose each joint-hung emitter of *effects* with its host joint.

    An emitter whose record names ``joint = {"placement", "name"}``
    (particle_playback.hang_on_joints) stands at ``joint bind world * own``.
    The bind world is the inverse of the joint's inverse-bind matrix in the
    package rig (*skin*, a rdm_skin.CompositeRig, with *skin_parts* naming
    each rig's placement), the space the viewer skins in. The placement above
    the joint holds the package's X mirror (its pose is M * H * J), so the
    entry's own transform follows as it is written (M * H * J * E).
    Each frame the joint's skinning matrix carries that bind pose along
    (particle_playback.emitter_matrix).
    Emitters whose host is not in the rig are dropped with why.
    """
    from rdm_skin import joint_seat
    log = log or (lambda *_a, **_k: None)
    rigs = list(getattr(skin, "rigs", None) or ())
    kept = []
    for emitter in effects.emitters:
        joint = emitter.record.get("joint")
        if not joint:
            kept.append(emitter)
            continue
        where = {"cfg": emitter.record.get("cfg"), "index": emitter.record.get("index"),
                 "joint": joint.get("name")}
        part = next((number for number, info in enumerate(skin_parts or ())
                     if info.get("placement") == joint.get("placement")), None)
        if part is None or part >= len(rigs) or joint.get("name") not in rigs[part].names:
            held = "heldLink" in emitter.record or joint.get("carrier")
            log("held effect stays where it was placed" if held else "effect skipped",
                reason="host joint is not in the package rig (host placement has no skin)",
                placement=joint.get("placement"), **where)
            if held:
                kept.append(emitter)
            continue
        own = list(emitter.record.get("local") or emitter.record["matrix"])
        emitter.follow = joint_seat(skin, part, rigs[part].names.index(joint["name"]), own)
        log("effect follows joint", slot=emitter.follow.slot, **where)
        kept.append(emitter)
    effects.emitters = kept
    return effects
