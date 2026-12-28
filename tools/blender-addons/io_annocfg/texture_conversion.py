# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""DDS-to-PNG conversion into a bounded per-user cache."""
from __future__ import annotations

import hashlib
import logging
import os
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

try:
    from .file_ops import atomic_replace_file
    from .tool_paths import default_cfg_cache_path
except ImportError:
    from file_ops import atomic_replace_file
    from tool_paths import default_cfg_cache_path


log = logging.getLogger("AnnoTextureConversion")
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
TEXTURE_CACHE_LIMIT = 512 * 1024 * 1024


def _texture_cache_dir():
    return Path(default_cfg_cache_path()).expanduser().parent / "texture-cache-v1"


def _cache_path(source, texconv, cache_dir):
    source_stat = source.stat()
    tool_stat = texconv.stat()
    signature = (
        "dds-png-v1",
        os.path.normcase(os.path.realpath(source)),
        str(source_stat.st_size),
        str(source_stat.st_mtime_ns),
        os.path.normcase(os.path.realpath(texconv)),
        str(tool_stat.st_size),
        str(tool_stat.st_mtime_ns),
    )
    digest = hashlib.sha256("\0".join(signature).encode("utf-8", "replace")).hexdigest()
    return cache_dir / f"{digest}.png"


def _valid_png(path):
    try:
        if path.stat().st_size <= len(PNG_SIGNATURE):
            return False
        with path.open("rb") as fh:
            return fh.read(len(PNG_SIGNATURE)) == PNG_SIGNATURE
    except OSError:
        return False


def _trim_texture_cache(cache_dir, keep_path, limit=TEXTURE_CACHE_LIMIT):
    try:
        entries = []
        total = 0
        with os.scandir(cache_dir) as scan:
            for entry in scan:
                if not entry.is_file() or not entry.name.lower().endswith(".png"):
                    continue
                try:
                    stat = entry.stat()
                except OSError as exc:
                    log.warning("Could not stat converted texture cache entry %s: %s",
                                entry.path, exc)
                    continue
                entries.append((Path(entry.path), stat.st_mtime_ns, stat.st_size))
                total += stat.st_size
        for path, _modified, size in sorted(entries, key=lambda item: item[1]):
            if total <= limit:
                break
            if path == keep_path:
                continue
            try:
                path.unlink()
                total -= size
            except FileNotFoundError:
                continue
            except OSError as exc:
                log.warning("Could not evict converted texture cache entry %s: %s",
                            path, exc)
        if total > limit:
            log.warning("Converted texture cache remains over its %s-byte limit (%s bytes)",
                        limit, total)
    except OSError as exc:
        log.warning("Could not trim converted texture cache %s: %s", cache_dir, exc)


def pack_cached_image(image, path):
    """Keep Blender files portable when a user-cache PNG is later evicted."""
    if getattr(image, "packed_file", None) is not None:
        return True             # packing again would read the whole file again
    try:
        image.pack()
        return True
    except Exception as exc:  # noqa: BLE001 - packing is an optional Blender fallback
        log.warning("Could not pack cached Blender texture %s: %s", path, exc)
        return False


def cached_png_path(source_path, texconv_path, cache_dir=None):
    """Where ``convert_dds_to_png`` keeps this texture; None when it cannot be told."""
    try:
        return _cache_path(Path(source_path), Path(texconv_path),
                           Path(cache_dir) if cache_dir else _texture_cache_dir())
    except OSError:
        return None


def convert_ahead(source_paths, texconv_path, cache_dir=None):
    """Convert several textures at the same time, so that ``convert_dds_to_png``
    finds them ready. A failure is left for that call to report."""
    waiting = [source for source in dict.fromkeys(map(Path, source_paths))
               if source.is_file()
               and not _valid_png(cached_png_path(source, texconv_path, cache_dir) or source)]
    if len(waiting) < 2:
        return

    def convert(source):
        try:
            convert_dds_to_png(source, texconv_path, cache_dir)
        except (OSError, RuntimeError) as exc:
            log.debug("Texture %s was not converted ahead: %s", source, exc)

    with ThreadPoolExecutor(min(len(waiting), os.cpu_count() or 1)) as pool:
        list(pool.map(convert, waiting))


def convert_dds_to_png(source_path, texconv_path, cache_dir=None, timeout=60):
    """Return a cached PNG path without writing beside the source DDS."""
    source = Path(source_path)
    texconv = Path(texconv_path)
    if not source.is_file():
        raise FileNotFoundError(f"DDS texture not found: {source}")
    if not texconv.is_file():
        raise FileNotFoundError(f"texconv not found: {texconv}")
    cache_dir = Path(cache_dir) if cache_dir else _texture_cache_dir()
    target = _cache_path(source, texconv, cache_dir)
    if _valid_png(target):
        try:
            os.utime(target, None)
        except OSError as exc:
            log.warning("Could not refresh converted texture cache age for %s: %s",
                        target, exc)
        return target

    cache_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="anno-texconv-", dir=str(cache_dir)) as folder:
        staged = Path(folder)
        command = [
            str(texconv), "-ft", "PNG", "-sepalpha", "-y", "-o",
            str(staged), str(source),
        ]
        creation = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
        try:
            result = subprocess.run(
                command, cwd=str(staged), capture_output=True, text=True,
                timeout=timeout, creationflags=creation)
        except subprocess.TimeoutExpired as exc:
            raise RuntimeError(
                f"texconv timed out after {timeout}s converting {source}") from exc
        except (OSError, subprocess.SubprocessError) as exc:
            raise RuntimeError(f"texconv could not convert {source}: {exc}") from exc

        generated = staged / source.with_suffix(".png").name
        if result.returncode != 0 or not _valid_png(generated):
            detail = (result.stderr or result.stdout or "").strip()[-300:]
            raise RuntimeError(
                f"texconv failed for {source} (exit {result.returncode}): "
                f"{detail or 'PNG output missing or invalid'}")
        atomic_replace_file(generated, target)

    _trim_texture_cache(cache_dir, target)
    return target
