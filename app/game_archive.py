"""The loaded game's archive view: which archive holds each file, and reading it.

``GameArchive`` owns what the asset browser, the package builder and the
Blender staging all share: the winning entry per path, the open archive
readers, and the resolution of CFG references to files that really ship
(``pick_ref``). It holds no Tk state, so tests and tools can build one from a
plain ``{path: (archive, entry)}`` dict instead of a half-built browser.
"""
from __future__ import annotations

import posixpath
import re
import threading

import anno_rda_extract as core

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics, mirrors anno_asset_browser
    debug_tools = None


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _dbg_exception(tag, exc, **fields):
    if debug_tools is not None:
        debug_tools.exception(tag, (type(exc), exc, exc.__traceback__), **fields)
    else:
        _dbg(tag, "exception", error=f"{type(exc).__name__}: {exc}", **fields)


# Safety cap on a CFG entry decoded as text. It was 4_000_000, which cut the
# 4,084,953 B 117 poi_naukratis_03_heroncomplex.cfg and lost its trailing
# <Lights> (27 lights); the largest shipped CFG is that one (1800: 1.5 MB).
CFG_TEXT_LIMIT = 64_000_000
# Texts kept in memory, in characters: a crowd asks for each of its few CFGs
# hundreds of times (117 hippodrome_stage_2: 92 files, 3,039 times). A longer
# file than KEPT_TEXT (assets.xml) is read anew.
KEPT_TEXT = 4_500_000
KEPT_TEXTS = 48_000_000


def close_archive_reader(reader, *, action, archive="", path=""):
    """Close one archive reader; a failure is logged, never raised."""
    try:
        reader.close()
    except Exception as exc:  # noqa: BLE001 - cleanup must not mask the scan result
        _dbg_exception(
            "scan", exc, action=action,
            archive=archive or getattr(reader, "name", ""), path=path)


# --- path rules used when a CFG names a file that does not ship as named ---

_GENERIC_PATH_DIRS = {"data", "shared", "base", "graphics", "library", "props",
                      "buildings", "units", "environment",
                      "maps", "rdm", "anim", "anims"}

_SKIN_ROOT = re.compile(r"^(data|shared)/([^/]+)/graphics/skins/[^/]+/(.+)$")

_SOURCE_TEXTURE_EXTS = ("psd", "tga", "png", "jpg")

# Prefixed/renamed variants (garden03_x000_v1.bfg for x000_v1.fbx).
# A model reference never takes a .bfg: it is the CFG's FileDB companion (117
# ships 19,469 beside 19,444 CFGs), not a mesh, and the app cannot draw it. A
# name match to one turned 32 missing models (14 117 gardens, 9 1800 monument
# cranes, ...) into "UNSUPPORTED BFG" instead of missing or the real mesh.
_TOKEN_EXTENSIONS = {
    "rdm": ("rdm",),
    "fbx": ("rdm", "fbx"),
    "bfg": ("bfg", "rdm"),
    "cfg": ("cfg",),
    "prp": ("prp",),
    "brp": ("brp",),
}


def known_dependency_companion(target, requested_ext, picked):
    """The rule name for a format/quality substitution the game workflow documents, else ""."""
    target_stem = posixpath.splitext(target.lower())[0]
    picked_stem, picked_ext = posixpath.splitext(picked.lower())
    if (requested_ext in {"psd", "tga", "png", "bmp", "jpg", "jpeg", "tif", "tiff"}
            and picked_ext == ".dds"
            and picked_stem in {target_stem, *(target_stem + f"_{i}" for i in range(4))}):
        return "texture format/quality companion"
    if (requested_ext == "fbx" and picked_ext in {".rdm", ".bfg"}
            and picked_stem in {target_stem, target_stem + "_0"}):
        return "model format companion"
    return ""


def skin_base_paths(path):
    """Base-game paths a ship/building skin texture falls back to.

    ``data/base/graphics/skins/skin_07_celtic/roman/units/...`` only ships the
    textures the skin changes; everything else is the unskinned original.
    """
    match = _SKIN_ROOT.match(path.lower())
    if not match:
        return []
    _root, pack, rest = match.groups()
    out = [f"data/{pack}/graphics/{rest}"]
    if pack != "base":
        out.append(f"data/base/graphics/{rest}")
    return out


def specific_dirs(path):
    """The folders of *path* that say something about the asset (not data/, graphics/, dlcNN/...)."""
    return {part for part in path.split("/")[:-1]
            if part and part not in _GENERIC_PATH_DIRS
            and not re.fullmatch(r"c?dlc\d+", part)}


def closest_path_candidate(target, candidates):
    """The one candidate sharing the most specific folders with ``target``;
    "" when none shares any or the best is tied. Obsolete ``_old`` copies lose."""
    target_low = target.lower()
    wanted = specific_dirs(target_low)
    target_pack = target_low.split("/")[1] if target_low.count("/") > 1 else ""
    target_is_skin = "/skins/" in target_low
    scored = []
    for key in candidates:
        low = key.lower()
        score = len(wanted & specific_dirs(low))
        if "/_old/" in low:
            score -= 0.5
        if "/skins/" in low and not target_is_skin:
            # A skin only overrides the base look; the base copy is the asset.
            score -= 0.5
        if target_pack and low.count("/") > 1 and low.split("/")[1] == target_pack:
            score += 0.25  # same base/dlc pack as the reference
        scored.append((score, key))
    if not scored:
        return ""
    best = max(score for score, _key in scored)
    winners = [key for score, key in scored if score == best]
    return winners[0] if best > 0 and len(winners) == 1 else ""


def collapse_root_twins(keys):
    """One path per file: Anno 117 ships many files under both data/ and
    shared/; those twins are the same asset, not competing candidates."""
    chosen = {}
    for key in keys:
        low = key.lower()
        twin = low.split("/", 1)[1] if low.startswith(("data/", "shared/")) else low
        best = chosen.get(twin)
        if best is None or (best.lower().startswith("shared/") and low.startswith("data/")):
            chosen[twin] = key
    return list(chosen.values())


def is_engine_dev_path(path):
    """data/dev and data/dummy hold the engine's internal test assets, which never ship."""
    low = path.lower().replace("\\", "/")
    return low.startswith(("data/dev/", "data/dummy/", "shared/dev/", "shared/dummy/"))


def is_compiled_texture_twin(target, picked):
    """True when *picked* is the compiled ``<stem>_0.dds`` the game ships for a source texture."""
    target = (target or "").replace("\\", "/").lower()
    picked = (picked or "").replace("\\", "/").lower()
    stem, ext = posixpath.splitext(target)
    return (ext in (".psd", ".tga", ".png", ".dds")
            and picked == stem + "_0.dds")


def _root_aliases(low):
    """117 / 1800 spell the graphics root three ways; the other spellings of *low*."""
    aliases = []
    if low.startswith("data/graphics/"):
        aliases.append(low.replace("data/graphics/", "data/base/graphics/", 1))
        aliases.append(low.replace("data/graphics/", "shared/base/graphics/", 1))
    if low.startswith("data/base/graphics/"):
        aliases.append(low.replace("data/base/graphics/", "shared/base/graphics/", 1))
    return aliases


# 117 culture folders under data/<pack>/graphics/.  Mixed-culture buildings
# (roman_celtic, roman_egypt) name textures that ship only in the parent
# culture's folder at the same sub-path (whole-game scan: 7 rescued, 45 agree
# with the name guess, none differ).
_117_CULTURE_FOLDERS = ("roman", "celtic", "roman_celtic", "egypt", "roman_egypt")


def sibling_culture_paths(low):
    """*low* with its culture folder swapped for each other 117 culture."""
    parts = low.split("/")
    for index, segment in enumerate(parts[:4]):
        if segment in _117_CULTURE_FOLDERS:
            return ["/".join(parts[:index] + [other] + parts[index + 1:])
                    for other in _117_CULTURE_FOLDERS if other != segment]
    return []


def _companion_extensions(ext):
    """Extensions to try, in order, when *ext* itself does not ship."""
    if ext in _SOURCE_TEXTURE_EXTS:
        return ["dds", "png", "tga", "psd"]
    if ext == "fbx":
        return ["rdm", "fbx"]
    if ext == "rdm":
        return ["rdm"]
    return [ext, "prp", "brp", "cfg", "bfg", "rdm", "dds", "png"]


class GameArchive:
    """The loaded game's files: ``entries`` maps a lower-case path to ``(archive, entry)``.

    ``game_source`` returns the current game id ("117", "1800", "2070"); it is
    a callable because the GUI can switch game while the browser lives on.
    """

    def __init__(self, entries=None, *, archive_paths=None, readers=None,
                 game_source=None):
        self.entries = entries if entries is not None else {}
        self.archive_paths = archive_paths if archive_paths is not None else {}
        self.readers = readers if readers is not None else {}
        self.read_lock = threading.Lock()
        self.game_source = game_source or (lambda: "")
        self.pick_cache = {}
        self.pick_resolution = {}
        self.basename_index = None
        self.basename_rows = []
        self._material_schema = None
        self._schema_lock = threading.Lock()
        self._texts = {}            # path -> (its entry, its text)
        self._text_size = 0

    # --- lifecycle ---

    def replace(self, entries, readers, archive_paths):
        """Swap in a new scan's entries and readers, closing the previous readers."""
        with self.read_lock:
            self._close_readers_locked("close previous scan reader")
            self.readers = readers
            self.entries = entries
        self.archive_paths = archive_paths
        self._material_schema = None
        self.clear_resolution_cache()

    def unload(self):
        """Forget every entry and close the readers (game switched or index invalidated)."""
        with self.read_lock:
            self._close_readers_locked("close reader on invalidation")
            self.readers = {}
            self.entries = {}
        self._material_schema = None
        self.clear_resolution_cache()

    def material_schema(self, install_root=None):
        """The shipped material parameter schema of this archive, cached.

        117 ships ``data/shaders/materials/*.fxm``; 1800 declares its material
        blocks in ``data/shaders/**/*.fx`` (ANTLR grammar, C-preprocessed).
        Both are the engine's material interface (types, defaults, min/max,
        defines) read from the shipped archive files; other games get an empty
        schema until their own reader exists, and no defaults are substituted.
        Whoever asks while it is read waits for it.
        """
        schema = self._material_schema
        if schema is None:
            with self._schema_lock:
                schema = self._material_schema
                if schema is None:
                    entries = self.entries
                    schema = self._read_material_schema(entries, install_root)
                    if entries is self.entries:     # else another game is open by now
                        self._material_schema = schema
        return schema

    def _read_material_schema(self, entries, install_root):
        import material_params
        game = str(self.game_source() or "")
        if game == "117" and entries:
            return material_params.load_schema(entries, self.read_entry)
        if game == "1800" and entries:
            return material_params.load_fx_schema(
                entries, self.read_entry, game="1800", install_root=install_root)
        return material_params.MaterialSchema()

    def close_readers(self, action="close reader"):
        """Close the open archive files; entries stay, readers reopen on the next read."""
        with self.read_lock:
            self._close_readers_locked(action)

    def _close_readers_locked(self, action):
        for archive, reader in self.readers.items():
            close_archive_reader(reader, action=action, archive=archive,
                                 path=getattr(reader, "path", ""))
        self.readers.clear()

    def clear_resolution_cache(self):
        """Drop cached reference picks and texts; needed whenever ``entries`` changes."""
        self._texts, self._text_size = {}, 0
        self.basename_index = None
        self.basename_rows = []
        self.pick_cache = {}
        self.pick_resolution = {}

    # --- reading ---

    def reader_for(self, archive):
        """The open reader of *archive*, opening it on first use. Call with ``read_lock`` held."""
        reader = self.readers.get(archive)
        if reader is None:
            path = self.archive_paths.get(archive)
            if not path:
                raise FileNotFoundError(f"archive {archive} is not loaded")
            reader = core.Reader(path=path, name=archive)
            self.readers[archive] = reader
        return reader

    def read_bytes(self, archive, entry):
        with self.read_lock:
            reader = self.reader_for(archive)
        # Outside the lock: a dozen threads load one building (core.Reader).
        return core.entry_bytes(reader, entry)

    def read_entry(self, path):
        """Text of the file at *path* (up to CFG_TEXT_LIMIT bytes), or "" when missing/unreadable."""
        path = path.lower()
        pair = self.entries.get(path)
        if not pair:
            return ""
        kept = self._texts.get(path)
        if kept is not None and kept[0] is pair:
            return kept[1]
        archive, entry = pair
        try:
            data = self.read_bytes(archive, entry)
            if len(data) > CFG_TEXT_LIMIT:
                _dbg("archive", "cfg text truncated at the safety cap", level="WARN",
                     path=path, size=len(data), cap=CFG_TEXT_LIMIT)
            text = data[:CFG_TEXT_LIMIT].decode("utf-8", "replace")
        except Exception as exc:  # noqa: BLE001 - a bad entry must not stop the caller's walk
            _dbg_exception("archive", exc, path=path, archive=archive,
                           action="read/decode cfg entry")
            return ""
        if len(text) <= KEPT_TEXT:
            with self.read_lock:
                if self._text_size + len(text) > KEPT_TEXTS:
                    self._texts, self._text_size = {}, 0
                self._texts[path] = pair, text
                self._text_size += len(text)
        return text

    def best_lod(self, path):
        """Highest-detail LOD that exists for a path, in the game's numbering.

        1800/117 count down from ``lod0`` (best); 2070 counts up. The current
        file is a candidate too: a path that already names ``lod0`` must not be
        downgraded to ``lod1`` just because that file also exists.
        """
        match = re.search(r"lod([0-4])", path, re.IGNORECASE)
        if not match:
            return path
        levels = range(4, -1, -1) if self.game_source() == "2070" else range(4)
        for level in levels:
            candidate = f"{path[:match.start()]}lod{level}{path[match.end():]}"
            if candidate.lower() in self.entries:
                return candidate
        return path

    def engine_cfg_path(self, cfg_path):
        """Anno 117 loads a baked shared/ CFG in place of its data/ source when present."""
        path = posixpath.normpath(cfg_path.replace("\\", "/")).lower()
        if self.game_source() != "117" or not path.startswith("data/"):
            return cfg_path
        shared = "shared/" + path[len("data/"):]
        return shared if shared in self.entries else cfg_path

    # --- reference resolution ---

    def pick_ref(self, target, ext, with_confidence=False):
        """Resolve a cfg reference, allowing 1800 .prp/.brp and .cfg/.bfg twins.

        Returns the shipped path ("" when none), or ``(path, reason)`` with
        *with_confidence*; *reason* is "" for an exact match and names the
        fallback rule otherwise.
        """
        key = (target, ext)
        if key not in self.pick_cache:
            self.pick_resolution[key] = ""
            self.pick_cache[key] = self._pick_ref_uncached(target, ext)
        result = (self.pick_cache[key], self.pick_resolution.get(key, ""))
        return result if with_confidence else result[0]

    def pick_relocated(self, target, ext):
        """The shipped file of the same name in another folder, or "".

        A CFG can keep naming the artist's folder after the build moved the
        file (117 animations: ``lean/combat`` -> ``normal/cavalry``). This is
        the basename rule of the fallback chain on its own: an unambiguous
        match, or the one in the closest folder, never a looser guess.
        """
        return self._pick_by_basename(target, ext) or ""

    def leaf_index(self):
        """Basename -> keys, plus (key, basename) rows; built once per loaded index."""
        if self.basename_index is None:
            index = {}
            rows = []
            for key in self.entries:
                base = posixpath.basename(key)
                index.setdefault(base, []).append(key)
                rows.append((key, base))
            self.basename_rows = rows
            self.basename_index = index
        return self.basename_index

    def _mark_unverified_pick(self, target, ext, picked, reason):
        if picked.replace("\\", "/").strip("/").lower() == (
                target.replace("\\", "/").strip("/").lower()):
            # A slash style or case difference found the file itself; the
            # reference is exact, not a fallback guess (deps reports and the
            # log used to flag 300 real animation references this way).
            return picked
        if is_compiled_texture_twin(target, picked):
            # CFGs name the artist's source (.psd/.tga); the game ships the
            # compiled <stem>_0.dds beside it. That is the engine's own
            # mapping, not a guess: no "unverified" mark, INFO not WARN.
            _dbg("deps", "texture source resolved to compiled _0.dds", orig=target,
                 picked=picked, level="INFO")
            return picked
        self.pick_resolution[(target, ext)] = reason
        _dbg("deps", "fallback marked unverified", orig=target, picked=picked,
             reason=reason)
        return picked

    def _pick(self, candidate, ext):
        return core._deps_pick(self.entries, candidate, ext, "high")

    def _pick_ref_uncached(self, target, ext):
        picked = self._pick(target, ext)
        if picked:
            return self._accept_direct_pick(target, ext, picked)
        if is_engine_dev_path(target):
            # Guessing a same-named file for an engine test asset loads the wrong thing.
            return ""
        for rule in (self._pick_space_free_name,
                     self._pick_by_root_alias, self._pick_by_suffix_companion,
                     self._pick_texture_quality_companion, self._pick_lod_companion,
                     self._pick_skin_base, self._pick_sibling_culture,
                     self._pick_by_basename,
                     self._pick_by_name_token):
            picked = rule(target, ext)
            if picked is not None:
                return picked
        return ""

    def _accept_direct_pick(self, target, ext, picked):
        companion = known_dependency_companion(target, ext, picked)
        if companion:
            if debug_tools is not None and debug_tools.is_verbose():
                # Routine (name.tga -> name_0.dds): one line per texture
                # reference would flood the log; only with --debug.
                _dbg("deps", "known companion resolved", orig=target,
                     picked=picked, rule=companion)
            return picked
        if picked.lower() != target.lower():
            return self._mark_unverified_pick(
                target, ext, picked, "extension/quality candidate")
        return picked

    # Each rule returns the picked path, "" to stop with no match, or None to try the next rule.

    def _pick_space_free_name(self, target, ext):
        # Artists' names can hold spaces ("red mud_diff.psd", "egypt_material
        # _49_statue_06_diff.tga"); the build ships them as red_mud_diff_0.dds
        # and egypt_material_49_..._0.dds: a space becomes "_", or goes when
        # an underscore already sits next to it.
        folder, _sep, name = target.rpartition("/")
        if " " not in name:
            # Only the file name is rewritten: a space in a folder (1800
            # "cdlc12_for data/maps") would hand pick_ref the same path again.
            return None
        shipped = re.sub(r" *_ *", "_", name).replace(" ", "_")
        candidate = f"{folder}/{shipped}" if folder else shipped
        picked = self.pick_ref(candidate, ext)
        if picked:
            return self._mark_unverified_pick(target, ext, picked, "space in source name")
        return None

    def _pick_by_root_alias(self, target, ext):
        exts = _companion_extensions(ext)
        for alias in _root_aliases(target.lower()):
            for alt in exts:
                picked = self._pick(alias.rsplit(".", 1)[0] + "." + alt, alt)
                if picked:
                    return self._mark_unverified_pick(target, ext, picked, "root path alias")
        return None

    def _pick_by_suffix_companion(self, target, ext):
        stem = target.rsplit(".", 1)[0]
        for alt in _companion_extensions(ext):
            if alt == ext:
                continue
            picked = self._pick(f"{stem}.{alt}", alt)
            if picked:
                return self._mark_unverified_pick(target, ext, picked, "suffix companion")
        return None

    def _pick_texture_quality_companion(self, target, ext):
        # Source textures ship as <stem>_0.dds.
        if ext not in _SOURCE_TEXTURE_EXTS:
            return None
        stem = target.rsplit(".", 1)[0]
        for candidate in (stem + "_0.dds", stem + ".dds"):
            picked = self._pick(candidate, "dds")
            if picked:
                return self._mark_unverified_pick(
                    target, ext, picked, "texture quality companion")
        return None

    def _pick_lod_companion(self, target, ext):
        # Missing a specific LOD: use the shipped LOD twin.
        if ext not in ("rdm", "fbx"):
            return None
        stem = target.rsplit(".", 1)[0]
        folder, name = posixpath.split(stem)
        named = re.search(r"_lod([0-4])$", stem, re.IGNORECASE)
        if named:
            # A named LOD that does not ship: the nearest shipped level of the
            # same mesh (1800 fortress_square_01_02: CFGs name lod0, the game
            # ships lod1..lod4).
            wanted = int(named.group(1))
            base = stem[:named.start()]
            stem, name = base, posixpath.basename(base)
            levels = sorted(range(5), key=lambda level: (abs(level - wanted), level))
        else:
            levels = range(5)
        candidates = [f"{stem}_lod{level}.rdm" for level in levels]
        # Meshes ship in the model's rdm/ folder; a reference may leave it
        # out (117 animal_handler_group: donkey/donkey_01.rdm is shipped as
        # donkey/rdm/donkey_01_lod0.rdm).
        if posixpath.basename(folder).lower() != "rdm":
            in_rdm = posixpath.join(folder, "rdm", name)
            candidates += [f"{in_rdm}.rdm"] + [f"{in_rdm}_lod{level}.rdm" for level in range(5)]
        for candidate in candidates:
            picked = self._pick(candidate, "rdm")
            if picked:
                return self._mark_unverified_pick(target, ext, picked, "LOD companion")
        return None

    def _pick_skin_base(self, target, ext):
        # A skin ships only the textures it changes: use the unskinned original.
        for base_path in skin_base_paths(target.lower()):
            picked = self.pick_ref(base_path, ext)
            if picked:
                return self._mark_unverified_pick(
                    target, ext, picked, "skin falls back to base texture")
        return None

    def _pick_sibling_culture(self, target, ext):
        # 117 only: the same sub-path under another culture folder, when
        # exactly one culture ships it (never a guess between two).
        if str(self.game_source()) != "117":
            return None
        found = {}
        for candidate in sibling_culture_paths(target.lower()):
            stem = candidate.rsplit(".", 1)[0]
            for alt in [ext] + [e for e in _companion_extensions(ext) if e != ext]:
                picked = self._pick(f"{stem}.{alt}", alt)
                if not picked and alt == "dds":
                    picked = self._pick(f"{stem}_0.dds", "dds")
                if picked:
                    found[picked.lower()] = picked
                    break
        if len(found) == 1:
            return self._mark_unverified_pick(
                target, ext, next(iter(found.values())), "sibling culture folder")
        return None

    def _pick_by_basename(self, target, ext):
        # The same filename relocated between 117/1800 trees.
        low = target.lower()
        leaf = posixpath.basename(low)
        leaves = [leaf]
        if ext in _SOURCE_TEXTURE_EXTS:
            # Source textures ship converted: name_0.dds / name.dds.
            leaf_stem = leaf.rsplit(".", 1)[0]
            leaves = [leaf_stem + "_0.dds", leaf_stem + ".dds", leaf]
        index = self.leaf_index()
        per_folder = {}
        for key in collapse_root_twins(
                [key for name in leaves for key in index.get(name, [])]):
            # name_0.dds and name.dds side by side are one texture, not two.
            per_folder.setdefault(posixpath.dirname(key.lower()), key)
        candidates = list(per_folder.values())
        if len(candidates) > 1:
            closest = closest_path_candidate(low, candidates)
            if closest:
                picked = self._pick(closest, closest.rsplit(".", 1)[-1])
                if picked:
                    return self._mark_unverified_pick(
                        target, ext, picked, "closest-folder basename match")
            self.pick_resolution[(target, ext)] = "ambiguous basename match"
            _dbg("deps", "ambiguous basename fallback", orig=target,
                 candidates=len(candidates))
        elif len(candidates) == 1:
            candidate = candidates[0]
            picked = self._pick(candidate, candidate.rsplit(".", 1)[-1])
            if picked:
                return self._mark_unverified_pick(
                    target, ext, picked, "unique basename match")
        return None

    def _pick_by_name_token(self, target, ext):
        allowed_extensions = _TOKEN_EXTENSIONS.get(ext)
        if not allowed_extensions:
            return ""
        low = target.lower()
        stem_name = posixpath.basename(target.rsplit(".", 1)[0].lower())
        wanted = tuple("." + e for e in allowed_extensions)
        target_dirs = specific_dirs(low)
        self.leaf_index()
        matches = []
        for key, base in self.basename_rows:
            if not base.endswith(wanted):
                continue
            base_stem = base.rsplit(".", 1)[0]
            # Whole-token match only: a prefixed rename (roman_wall_painting_02
            # for wall_painting_02), never a mid-word hit.
            if base_stem == stem_name or base_stem.endswith("_" + stem_name):
                matches.append(key)
        # Only shared specific folders count as evidence; data/base/graphics
        # and friends are common to everything. A renamed file (extra prefix)
        # needs that evidence; only an exact same-name file may be a pure relocation.
        scored = [(len(target_dirs & specific_dirs(key.lower())), key)
                  for key in collapse_root_twins(matches)]
        scored = [(score, key) for score, key in scored
                  if score or posixpath.basename(key.lower()).rsplit(".", 1)[0] == stem_name]
        if not scored:
            return ""
        best_score = max(score for score, _key in scored)
        if len(scored) > 1 and best_score == 0:
            self.pick_resolution[(target, ext)] = "ambiguous name-token match"
            _dbg("deps", "name token fallback has no folder evidence", orig=target,
                 candidates=len(scored))
            return ""
        best_keys = [key for score, key in scored if score == best_score]
        if len(best_keys) != 1:
            self.pick_resolution[(target, ext)] = "ambiguous name-token match"
            _dbg("deps", "ambiguous name token fallback", orig=target,
                 candidates=len(best_keys), directory_score=best_score)
            return ""
        picked = self._pick(best_keys[0], best_keys[0].rsplit(".", 1)[-1])
        if picked:
            return self._mark_unverified_pick(target, ext, picked, "unique name-token match")
        return ""
