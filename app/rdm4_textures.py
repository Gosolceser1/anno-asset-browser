"""Reuse rdm4's own texture PNGs instead of re-encoding them per part.

rdm4 spends nearly all of a textured conversion turning each ``-t`` DDS into
a PNG (Heavy 06 part 1: 2058 ms with its 4096x4096 diffuse, 73 ms without),
and a package's parts share their textures. What rdm4 adds for ``-t`` is
regular (checked against rdm4-bin on 1-4 texture parts, with fewer and more
textures than materials and with a repeated texture):

* only the first ``n = min(textures, materials)`` textures are used;
* image ``i`` is the PNG of texture ``i``, its bytes depend on that file
  alone, and its buffer view (padded length) follows the geometry bytes in
  order;
* texture ``i`` is ``{"sampler": i, "source": i}``, sampler ``i`` is
  ``{"wrapS": 10497, "wrapT": 10497}``;
* material ``i`` gains ``baseColorTexture {"index": i, "texCoord": 0}``.

``run_with_cached_textures`` runs the full command the first time and keeps
the image bytes rdm4 wrote, keyed by the texture file's sha1. When every
texture of a later call is known, it runs rdm4 without ``-t`` and adds those
bytes by the rules above. Anything unexpected runs the original command.
"""
from __future__ import annotations

import hashlib
import os
import threading
from collections import OrderedDict

import glb_io

# Bytes of cached PNGs kept for the process (big diffuse maps are ~32 MB).
CACHE_LIMIT = 768 * 1024 * 1024
# How long a part waits for another worker encoding the same texture.
PENDING_WAIT_SECONDS = 120.0
_REPEAT_SAMPLER = {"wrapS": 10497, "wrapT": 10497}


class PngCache:
    """Thread-safe least-recently-used map of texture key -> picture bytes."""

    def __init__(self, limit=CACHE_LIMIT):
        self.limit = limit
        self.size = 0
        self.items = OrderedDict()
        self.lock = threading.Lock()
        self.pending = {}          # key -> Event of the call producing it

    def claim(self, keys):
        """Mark the *keys* nobody has or is producing as this call's to
        produce; returns ``(claimed, events of keys others produce)``."""
        claimed, waits = [], []
        with self.lock:
            for key in keys:
                if key in self.items:
                    continue
                event = self.pending.get(key)
                if event is None:
                    self.pending[key] = threading.Event()
                    claimed.append(key)
                else:
                    waits.append(event)
        return claimed, waits

    def release(self, keys):
        with self.lock:
            for key in keys:
                event = self.pending.pop(key, None)
                if event is not None:
                    event.set()

    def fetch(self, key, make):
        """The bytes of *key*, made by ``make()`` when nobody has them yet;
        callers that ask at the same time wait for the first one's."""
        data = self.get(key)
        if data is not None:
            return data
        claimed, waits = self.claim([key])
        try:
            for event in waits:
                event.wait(PENDING_WAIT_SECONDS)
            data = self.get(key)
            if data is None:
                data = make()
                self.put(key, data)
            return data
        finally:
            self.release(claimed)

    def clear(self):
        with self.lock:
            self.items.clear()
            self.size = 0

    def get(self, key):
        with self.lock:
            data = self.items.get(key)
            if data is not None:
                self.items.move_to_end(key)
            return data

    def put(self, key, data):
        with self.lock:
            if key in self.items or len(data) > self.limit:
                return
            self.items[key] = data
            self.size += len(data)
            while self.size > self.limit:
                _key, old = self.items.popitem(last=False)
                self.size -= len(old)


CACHE = PngCache()


def split_textures(command):
    """``(command without -t pairs, texture paths in order)``."""
    base, textures = [], []
    index = 0
    while index < len(command):
        if command[index] == "-t" and index + 1 < len(command):
            textures.append(command[index + 1])
            index += 2
            continue
        base.append(command[index])
        index += 1
    return base, textures


def _output(command):
    try:
        return command[command.index("-o") + 1]
    except (ValueError, IndexError):
        return ""


def _tool_stamp(command):
    try:
        stat = os.stat(command[0])
        return f"{os.path.normcase(os.path.abspath(command[0]))}:{stat.st_size}:{stat.st_mtime_ns}"
    except (OSError, IndexError):
        return ""


def texture_keys(command, textures):
    """One cache key per texture file: rdm4's identity and the file's sha1.
    None when the tool or a file cannot be read."""
    stamp = _tool_stamp(command)
    if not stamp:
        return None
    keys = []
    for path in textures:
        try:
            with open(path, "rb") as fh:
                keys.append(stamp + ":" + hashlib.sha1(fh.read()).hexdigest())
        except OSError:
            return None
    return keys


def harvest(glb_path, keys, cache):
    """Keep the PNGs rdm4 wrote for *keys*; returns how many were kept. Only
    a layout that follows the rules in the module docstring is harvested."""
    glb = glb_io.read_glb_file(glb_path)
    doc, binary = glb.doc, bytes(glb.binary)
    images = doc.get("images") or []
    count = min(len(keys), len(doc.get("materials") or []))
    if len(images) != count or not _follows_rules(doc, count):
        return 0
    views = doc.get("bufferViews") or []
    for key, image in zip(keys, images):
        view = views[image["bufferView"]]
        start = view.get("byteOffset", 0)
        cache.put(key, binary[start:start + view["byteLength"]])
    return count


def _follows_rules(doc, count):
    textures = doc.get("textures") or []
    samplers = doc.get("samplers") or []
    if len(textures) != count or len(samplers) != count:
        return False
    for index in range(count):
        image = doc["images"][index]
        if image.get("mimeType") != "image/png" or not isinstance(image.get("bufferView"), int):
            return False
        if textures[index] != {"sampler": index, "source": index}:
            return False
        if samplers[index] != _REPEAT_SAMPLER:
            return False
        bound = (doc["materials"][index].get("pbrMetallicRoughness") or {}).get("baseColorTexture")
        if bound != {"index": index, "texCoord": 0}:
            return False
    return True


def attach(glb_path, pngs):
    """Add *pngs* to rdm4's untextured output at *glb_path* as rdm4 does for
    ``-t``. Returns False (file untouched) if the output is not untextured."""
    glb = glb_io.read_glb_file(glb_path)
    doc, binary = glb.doc, bytearray(glb.binary)
    materials = doc.get("materials") or []
    if doc.get("images") or doc.get("textures") or doc.get("samplers"):
        return False
    count = min(len(pngs), len(materials))
    if count == 0:
        return True
    views = doc.setdefault("bufferViews", [])
    if len(binary) % 4:
        return False
    doc["images"], doc["textures"], doc["samplers"] = [], [], []
    for index, png in enumerate(pngs[:count]):
        views.append({"buffer": 0, "byteLength": len(png), "byteOffset": len(binary)})
        binary.extend(png)
        doc["images"].append({"bufferView": len(views) - 1, "mimeType": "image/png"})
        doc["textures"].append({"sampler": index, "source": index})
        doc["samplers"].append(dict(_REPEAT_SAMPLER))
        pbr = materials[index].setdefault("pbrMetallicRoughness", {})
        pbr["baseColorTexture"] = {"index": index, "texCoord": 0}
    doc["buffers"][0]["byteLength"] = len(binary)
    chunks, total = glb_io.encode_glb_chunks(doc, bytes(binary))
    glb_io.write_glb_chunks(glb_path, chunks, total)
    return True


def run_with_cached_textures(command, runner, cache=CACHE, log=None):
    """``runner(command)``'s result, with ``-t`` PNGs taken from *cache* when
    every texture of *command* is in it (see the module docstring)."""
    base, textures = split_textures(command)
    output = _output(command)
    keys = texture_keys(command, textures) if textures and output else None
    if not keys:
        return runner(command)
    claimed, waits = cache.claim(keys)
    if not claimed:
        # Another worker is encoding what is missing: wait for its PNGs
        # rather than encode the same texture again.
        for event in waits:
            event.wait(PENDING_WAIT_SECONDS)
    try:
        return _convert(command, base, output, keys, runner, cache, log)
    finally:
        cache.release(claimed)


ENCODE_WORKERS = min(6, os.cpu_count() or 2)


def _encode_missing(command, base, output, keys, runner, cache, log):
    """Have rdm4 encode each texture not in *cache* on its own, in parallel.

    rdm4 encodes its ``-t`` textures one after another (117
    residence_tier03_estate01: 33 textures, 6.5 s; its mesh alone 0.02 s).
    A texture's PNG depends on that file alone (module docstring), so one
    rdm4 run per texture, bound to material 0, yields the same bytes; the
    caller then attaches them as for a fully cached call.
    """
    _base, textures = split_textures(command)
    missing = {}
    for key, texture in zip(keys, textures):
        if cache.get(key) is None:
            missing.setdefault(key, texture)
    if len(missing) < 2:
        return

    def encode(item):
        number, (key, texture) = item
        single = f"{output}.tex{number}.glb"
        cmd = list(base)
        cmd[cmd.index("-o") + 1] = single
        cmd += ["-t", texture]
        try:
            result = runner(cmd)
            if getattr(result, "returncode", 1) == 0 and os.path.isfile(single):
                harvest(single, [key], cache)
        except (OSError, ValueError, KeyError, IndexError, TypeError):
            pass
        finally:
            try:
                os.remove(single)
            except OSError:
                pass

    import concurrent.futures
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=min(ENCODE_WORKERS, len(missing)),
            thread_name_prefix="rdm4-texture") as pool:
        list(pool.map(encode, enumerate(missing.items())))
    if log is not None:
        log("rdm4", "textures encoded in parallel", output=output, textures=len(missing),
            cached=sum(1 for key in missing if cache.get(key) is not None))


def _convert(command, base, output, keys, runner, cache, log):
    if "-o" in base:
        _encode_missing(command, base, output, keys, runner, cache, log)
    pngs = [cache.get(key) for key in keys]
    if all(png is not None for png in pngs):
        result = runner(base)
        try:
            if getattr(result, "returncode", 1) == 0 and attach(output, pngs):
                if log is not None:
                    log("rdm4", "textures attached from cache", output=output,
                        textures=len(pngs))
                return result
        except (OSError, ValueError, KeyError, IndexError, TypeError) as exc:
            if log is not None:
                log("rdm4", "cached texture attach failed; converting with textures",
                    output=output, error=f"{type(exc).__name__}: {exc}")
    result = runner(command)
    if getattr(result, "returncode", 1) == 0 and os.path.isfile(output):
        try:
            harvest(output, keys, cache)
        except (OSError, ValueError, KeyError, IndexError, TypeError):
            pass
    return result
