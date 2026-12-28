"""Which options of the Extract tab differ from their usual setting.

They are put away under More options, so the tab names the changed ones beside
that button: a hidden option must not surprise anyone.
"""
from __future__ import annotations


def changed_options(*, overwrite, convert, alpha, delete_dds, verify, unpack_a7m, dry_run):
    """Short names of the options that change what an extraction writes."""
    names = []
    if dry_run:
        names.append("trial run, saves nothing")
    if overwrite.startswith("never"):
        names.append("keeps existing files")
    elif overwrite.startswith("newer"):
        names.append("replaces only older files")
    if convert != "keep .dds":
        names.append(f"textures to {convert}")
        if alpha != "none":
            names.append(f"alpha {alpha}")
        if delete_dds:
            names.append("deletes .dds")
    if unpack_a7m:
        names.append("unpacks .a7m islands")
    if verify and not dry_run:
        names.append("verifies files")
    return names


def summary(names):
    return "Set: " + " · ".join(names) if names else ""
