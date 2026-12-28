# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""Checked RDM4 subprocess conversion helpers, independent of Blender's API."""
from __future__ import annotations

import os
import subprocess
from pathlib import Path

try:
    from . import rdm_multimesh
except ImportError:  # imported outside the add-on package (tests)
    import rdm_multimesh


def _convert_meta_pieces(source, destination, convert_piece, target):
    """rdm4 exports only an RDM's first Meta record: split multi-Meta files,
    convert each piece with ``convert_piece(piece_path) -> glb`` and merge.
    Returns ``target`` or None when the RDM has a single Meta record."""
    data = Path(source).read_bytes()
    pieces = rdm_multimesh.split_meta_records(data)
    if len(pieces) <= 1:
        return None
    outputs, temps = [], []
    try:
        for index, piece in enumerate(pieces):
            piece_path = Path(destination) / f"{Path(source).stem}_meta{index}.rdm"
            piece_path.write_bytes(piece)
            temps.append(piece_path)
            try:
                glb = Path(convert_piece(piece_path))
            except RuntimeError:
                continue
            temps.append(glb)
            outputs.append(str(glb))
        if not outputs:
            raise RuntimeError(f"RDM4 converted none of the {len(pieces)} meshes in {source}")
        rdm_multimesh.merge_glbs(outputs, str(target))
    finally:
        for temp in temps:
            try:
                temp.unlink()
            except OSError:
                pass
    return Path(target)


def _convert_prepared_copy(source, destination, convert):
    """Convert a staged copy rdm4 can read, or None when the file needs none.

    rdm_multimesh.prepare_for_rdm4 drops an all-empty skeleton table (117
    Egypt ship_01) and re-lays out the 117 UI placeholders. The copy keeps
    the file name, so the GLB name is unchanged; the user's own file is
    never rewritten.
    """
    data = Path(source).read_bytes()
    patched = rdm_multimesh.prepare_for_rdm4(data)
    if patched is data:
        return None
    folder = Path(destination) / "_prepared"
    folder.mkdir(exist_ok=True)
    copy = folder / Path(source).name
    copy.write_bytes(patched)
    try:
        return convert(copy)
    finally:
        try:
            copy.unlink()
            folder.rmdir()
        except OSError:
            pass


def run_rdm4_to_glb(rdm4_path, model_path, output_dir, timeout=180, _split=True):
    """Convert one RDM to GLB in an existing staging directory."""
    converter = Path(rdm4_path)
    source = Path(model_path)
    destination = Path(output_dir)
    if not converter.is_file():
        raise FileNotFoundError(f"RDM4 converter not found: {converter}")
    if not source.is_file():
        raise FileNotFoundError(f"RDM model not found: {source}")
    if not destination.is_dir():
        raise FileNotFoundError(f"RDM4 staging directory does not exist: {destination}")

    if _split:
        converted = _convert_prepared_copy(
            source, destination,
            lambda copy: run_rdm4_to_glb(rdm4_path, copy, destination, timeout, True))
        if converted is not None:
            return converted
        merged = _convert_meta_pieces(
            source, destination,
            lambda piece: run_rdm4_to_glb(rdm4_path, piece, destination, timeout, False),
            destination / source.with_suffix(".glb").name)
        if merged is not None:
            return merged
    command = [
        str(converter), "--input", str(source), "-n", "--outdst", str(destination),
    ]
    creation = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
    try:
        result = subprocess.run(
            command, cwd=str(destination), capture_output=True, text=True,
            timeout=timeout, creationflags=creation)
    except subprocess.TimeoutExpired as exc:
        raise RuntimeError(
            f"RDM4 timed out after {timeout}s converting {source}") from exc
    except (OSError, subprocess.SubprocessError) as exc:
        raise RuntimeError(f"RDM4 could not convert {source}: {exc}") from exc

    generated = destination / source.with_suffix(".glb").name
    if result.returncode != 0 or not generated.is_file() or generated.stat().st_size == 0:
        detail = (result.stderr or result.stdout or "").strip()[-300:]
        raise RuntimeError(
            f"RDM4 failed to convert {source} (exit {result.returncode}): "
            f"{detail or 'output missing or empty'}")
    return generated


def run_rdm4_skinned_to_glb(rdm4_path, model_path, output_dir, timeout=180,
                            _split=True, _target_name="model.glb"):
    """Convert one RDM to a skinned GLB used for animation merging."""
    converter = Path(rdm4_path)
    source = Path(model_path)
    destination = Path(output_dir)
    if not converter.is_file():
        raise FileNotFoundError(f"RDM4 converter not found: {converter}")
    if not source.is_file():
        raise FileNotFoundError(f"RDM model not found: {source}")
    if not destination.is_dir():
        raise FileNotFoundError(f"RDM4 staging directory does not exist: {destination}")
    target = destination / _target_name
    if _split:
        converted = _convert_prepared_copy(
            source, destination,
            lambda copy: run_rdm4_skinned_to_glb(
                rdm4_path, copy, destination, timeout, True, _target_name))
        if converted is not None:
            return converted
        counter = iter(range(1 << 30))
        merged = _convert_meta_pieces(
            source, destination,
            lambda piece: run_rdm4_skinned_to_glb(
                rdm4_path, piece, destination, timeout, False,
                f"{piece.stem}_{next(counter)}.glb"),
            target)
        if merged is not None:
            return merged
    command = [str(converter), "-i", str(source), "-s", "-o", str(target), "--force"]
    creation = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
    try:
        result = subprocess.run(
            command, cwd=str(destination), capture_output=True, text=True,
            timeout=timeout, creationflags=creation)
    except subprocess.TimeoutExpired as exc:
        raise RuntimeError(f"RDM4 timed out after {timeout}s converting {source}") from exc
    except (OSError, subprocess.SubprocessError) as exc:
        raise RuntimeError(f"RDM4 could not convert {source}: {exc}") from exc
    if result.returncode != 0 or not target.is_file() or target.stat().st_size == 0:
        detail = (result.stderr or result.stdout or "").strip()[-300:]
        raise RuntimeError(
            f"RDM4 failed to export the skeleton of {source} "
            f"(exit {result.returncode}): {detail or 'output missing or empty'}")
    return target


def run_rdm4_animation_to_glb(
        rdm4_path, model_path, animation_path, output_dir, timeout=180):
    """Convert one model/animation pair to RDM4's generic out.glb in staging."""
    converter = Path(rdm4_path)
    model = Path(model_path)
    animation = Path(animation_path)
    destination = Path(output_dir)
    if not converter.is_file():
        raise FileNotFoundError(f"RDM4 converter not found: {converter}")
    if not model.is_file():
        raise FileNotFoundError(f"RDM model not found: {model}")
    if not animation.is_file():
        raise FileNotFoundError(f"RDM animation not found: {animation}")
    if not destination.is_dir():
        raise FileNotFoundError(f"RDM4 staging directory does not exist: {destination}")

    command = [
        str(converter), "-i", str(model), "-sam", str(animation),
        "--force", "--outdst", str(destination),
    ]
    creation = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
    try:
        result = subprocess.run(
            command, cwd=str(destination), capture_output=True, text=True,
            timeout=timeout, creationflags=creation)
    except subprocess.TimeoutExpired as exc:
        raise RuntimeError(
            f"RDM4 timed out after {timeout}s converting animation {animation} "
            f"for {model}") from exc
    except (OSError, subprocess.SubprocessError) as exc:
        raise RuntimeError(
            f"RDM4 could not convert animation {animation} for {model}: {exc}") from exc

    generated = destination / "out.glb"
    if result.returncode != 0 or not generated.is_file() or generated.stat().st_size == 0:
        detail = (result.stderr or result.stdout or "").strip()[-300:]
        raise RuntimeError(
            f"RDM4 failed to convert animation {animation} for {model} "
            f"(exit {result.returncode}): {detail or 'output missing or empty'}")
    return generated
