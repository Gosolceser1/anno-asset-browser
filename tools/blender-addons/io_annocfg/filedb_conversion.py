# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""FileDBReader conversion helpers that stage outputs away from source assets."""
from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path


def is_text_prp(prop_path):
    """Is this PRP plain text, as all 3,405 of Anno 1800 are, and not a FileDB document?"""
    with open(prop_path, "rb") as file:
        return file.read(64).lstrip(b"\xef\xbb\xbf \t\r\n").startswith(b"<")


def convert_prp_to_xml(filedb_reader, prop_path, output_dir, timeout=60):
    """Decode one PRP in a private folder and return its generated XML path."""
    converter = Path(filedb_reader)
    source = Path(prop_path)
    destination = Path(output_dir)
    if not converter.is_file():
        raise FileNotFoundError(f"FileDBReader not found: {converter}")
    if not source.is_file():
        raise FileNotFoundError(f"PRP file not found: {source}")
    if not destination.is_dir():
        raise FileNotFoundError(f"PRP staging directory does not exist: {destination}")

    staged_prop = destination / source.name
    shutil.copyfile(source, staged_prop)
    command = [str(converter), "fctohex", "-y", "-f", str(staged_prop)]
    creation = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
    try:
        result = subprocess.run(
            command, cwd=str(destination), capture_output=True, text=True,
            timeout=timeout, creationflags=creation)
    except subprocess.TimeoutExpired as exc:
        raise RuntimeError(
            f"FileDBReader timed out after {timeout}s decoding {source}") from exc
    except (OSError, subprocess.SubprocessError) as exc:
        raise RuntimeError(f"FileDBReader could not decode {source}: {exc}") from exc

    generated = staged_prop.with_suffix(".xml")
    if result.returncode != 0 or not generated.is_file() or generated.stat().st_size == 0:
        detail = (result.stderr or result.stdout or "").strip()[-300:]
        raise RuntimeError(
            f"FileDBReader failed to decode {source} (exit {result.returncode}): "
            f"{detail or 'output missing or empty'}")
    return generated
