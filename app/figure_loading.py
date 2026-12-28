"""Builds a model of the open game beside the one on show (figures.Figure)."""
from __future__ import annotations

import copy

import feedback_timeline


def model(browser, path, sequence=None):
    """``(a browser of its own, the GlbModel)`` of the CFG *path* playing *sequence*.
    The own one keeps what loading notes down away from the asset on show."""
    from mesh_viewer import GlbModel
    own = copy.copy(browser)
    own.current_cfg_path = path
    own._sequence_choice = (path.lower(), sequence) if sequence is not None else None
    timelines = feedback_timeline.KeptTimelines()
    glb = own._build_cfg_package_glb(path, None, include_props=True, timelines=timelines)[0]
    return own, GlbModel(glb, asset_path=path, timelines=timelines)
