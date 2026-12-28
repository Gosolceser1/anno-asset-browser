# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""Safe file operations for Blender add-on exports."""
from __future__ import annotations

import io
import os
import shutil
import tempfile
from pathlib import Path


def _write_atomically(destination, write_staged):
    destination = Path(destination)
    if not destination.parent.is_dir():
        raise FileNotFoundError(f"output directory does not exist: {destination.parent}")

    fd, stage_name = tempfile.mkstemp(
        prefix=f".{destination.name}.", suffix=".tmp", dir=str(destination.parent))
    os.close(fd)
    stage = Path(stage_name)
    try:
        write_staged(stage)
        os.replace(stage, destination)
    except BaseException:
        try:
            stage.unlink(missing_ok=True)
        except OSError:
            pass
        raise
    return destination


def atomic_write_bytes(data, destination):
    """Atomically publish bytes while preserving an existing destination on failure."""
    return _write_atomically(destination, lambda stage: stage.write_bytes(data))


def atomic_write_text(text, destination, encoding=None):
    """Atomically publish text using the requested or platform-default encoding."""
    def write_staged(stage):
        with stage.open("w", encoding=encoding) as fh:
            fh.write(text)

    return _write_atomically(destination, write_staged)


def atomic_write_xml(tree, destination, **kwargs):
    """Serialize an ElementTree with its existing options, then atomically publish it."""
    buffer = io.BytesIO()
    tree.write(buffer, **kwargs)
    return atomic_write_bytes(buffer.getvalue(), destination)


def atomic_replace_file(source, destination):
    """Replace destination only after a complete copy of source is staged beside it."""
    source = Path(source)
    destination = Path(destination)
    if not source.is_file():
        raise FileNotFoundError(f"generated output does not exist: {source}")
    if source.stat().st_size == 0:
        raise ValueError(f"generated output is empty: {source}")
    if not destination.parent.is_dir():
        raise FileNotFoundError(f"output directory does not exist: {destination.parent}")

    fd, stage_name = tempfile.mkstemp(
        prefix=f".{destination.name}.", suffix=".tmp", dir=str(destination.parent))
    os.close(fd)
    stage = Path(stage_name)
    try:
        shutil.copyfile(source, stage)
        os.replace(stage, destination)
    except BaseException:
        try:
            stage.unlink(missing_ok=True)
        except OSError:
            pass
        raise
    return destination


def export_file_atomically(destination, export_to_staging):
    """Run an exporter in a private temp folder, then publish only its completed file."""
    destination = Path(destination)
    if not destination.parent.is_dir():
        raise FileNotFoundError(f"output directory does not exist: {destination.parent}")

    with tempfile.TemporaryDirectory(prefix="anno-export-") as folder:
        staged = Path(folder) / destination.name
        export_to_staging(staged)
        return atomic_replace_file(staged, destination)
