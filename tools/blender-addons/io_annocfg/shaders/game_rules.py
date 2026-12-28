"""Shader rules of the installed game for the material preview.

The app reads them from the game (``app/blender_shader_rules.py``) and hands
them over in the environment. Without the app the preview does without them.
"""
import json
import logging
import os

ALPHA_TEST_ENV = "ANNO_RDA_ALPHA_TEST"
COLOR_GAMMA_ENV = "ANNO_RDA_COLOR_GAMMA"
log = logging.getLogger("GameRules")


def alpha_limit(shader_id):
    """Alpha below this is cut off by the effect of ``shader_id``; 0.0 = no cut."""
    try:
        return float(json.loads(os.environ.get(ALPHA_TEST_ENV) or "{}").get(str(shader_id), 0.0))
    except (AttributeError, TypeError, ValueError) as exc:
        log.warning("%s is unreadable (%s): transparent parts stay soft", ALPHA_TEST_ENV, exc)
        return 0.0


def color_gamma():
    """Power that turns a material colour of the CFG linear, or None."""
    text = os.environ.get(COLOR_GAMMA_ENV, "")
    try:
        return float(text)
    except ValueError:
        log.warning("%s is not set (%r): material colours stay as the CFG has them",
                    COLOR_GAMMA_ENV, text)
        return None
