"""Anno 1800 parts that are linked to a MODEL (OBJECTLINK_TRANSFORM).

Such a link does not carry its part along. Anno1800.exe reads the number of a
MODEL of the same CFG from ``ModelID`` (0x14f920a60), looks it up once
(0x141c90740) and runs the steps of kind 0x1d of that MODEL on the part's own
state (0x141cb28d0). 0x1d is UNEVENTERRAIN_TRANSFORM in the name table at
0x145f047c0. So the part is set on the ground where its MODEL is, and that is
all; a number that names no MODEL does nothing. The link never hides its part.

Of the 226 shipped links 81 name a MODEL that stands on the ground.

Anno 117's links are another rule (object_links_117).
"""
from __future__ import annotations

import re

import cfg_text

GAME = "1800"
LINK = "OBJECTLINK_TRANSFORM"
FOLLOWED = "FOLLOWEDLINK_TRANSFORM"
GROUND = "UNEVENTERRAIN_TRANSFORM"
_LINK = re.compile(rf"<Config>(?:(?!</?Config>).)*<ConfigType>\s*{LINK}\s*</ConfigType>"
                   r"(?:(?!</?Config>).)*</Config>", re.S)


def target_of(link, models):
    """The block of the MODEL *link* names, None without one."""
    number = (cfg_text.cfg_field(link, "ModelID") or "").strip()
    return models[int(number)] if number.isdigit() and int(number) < len(models) else None


def _worth(link, models):
    """*link*, followed, and the steps it stands for. No shipped link has
    Conditions of its own; one that had is left as it is."""
    if cfg_text.condition_bits(cfg_text.cfg_field(link, "Conditions")):
        return link
    steps = [config for config in cfg_text.transform_configs(target_of(link, models) or "")
             if (cfg_text.cfg_field(config, "ConfigType") or "").strip().upper() == GROUND]
    return "".join([link.replace(LINK, FOLLOWED, 1), *steps])


def expanded(text):
    """*text* of a CFG with the steps every link stands for behind it."""
    if not text or LINK not in text:
        return text
    models = cfg_text.config_blocks(cfg_text.cfg_section(text, "Models") or "")
    return _LINK.sub(lambda found: _worth(found[0], models), text)
