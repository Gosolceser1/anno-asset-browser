"""Anno 117 parts that are attached to another part (OBJECTLINK_TRANSFORM).

A link names a part of its own CFG by ``TargetType`` (FILE or MODEL) and
``TargetID``, its number among the parts of that kind. Anno117.exe (the analysed
copy) works in three steps:

* 0x14aa19fe0 reads the link, 0x14aa17510 looks its target up once: the number
  counts within the kind, in the CFG that holds the link (0x1424c9a90). A number
  past the end gives no target, and the link then does nothing.
* 0x1424c1930 runs the link. While its own Conditions let it, it runs the steps
  of the target that move it (0x14a349c20: ANIMATION, BONELINK, OBJECTLINK and
  ORIENTATION, in file order) on the attached part's own state. If the target has
  AdaptTerrainHeight, the state then gets the target's height above the ground
  (0x1423248f0, 0x1423240b0). The steps behind the link go on from there.
* It never hides the part, also when the target is hidden.

These are the target's own steps, not copies, and an ANIMATION adds the time of
the frame to its angle every time it runs (0x14231705f, 0x1423175f2). So it runs
once more in each frame for every part attached to it: the beam of food_cheese
turns at three times its RotationSpeed, as fast as the feet of the two men who
push it walk in their clip. Inside one frame the parts stand one such run apart,
which depends on the frame rate; the viewer shows them all at the same angle.

An entry with a link has no height of its own, target or not (0x1423257a0).

``expanded`` writes the target's steps in front of each link and calls the link
``FOLLOWED``, so that every module that runs steps sees plain ones. The borrowed
steps are marked: ``own_steps`` tells them from what the file says of the part.

Anno 1800's links are another rule (object_links_1800).
"""
from __future__ import annotations

import collections
import re

import cfg_text

GAME = "117"
LINK = "OBJECTLINK_TRANSFORM"
FOLLOWED = "FOLLOWEDLINK_TRANSFORM"
# The sections whose entries run steps, with the TargetType of those that a link
# can name.
SECTIONS = {"Models": "MODEL", "Clothes": "", "Decals": "", "Files": "FILE",
            "Particles": "", "Lights": ""}
ANIMATION, ORIENTATION = "ANIMATION_TRANSFORM", "ORIENTATION_TRANSFORM"
BONELINK = "BONELINK_TRANSFORM"
# The kinds 0x14a349c20 lets through: 0xe, 0x12, 0x13 and 0x14 of the name table
# at 0x146bd5ff0.
MOVING = (ANIMATION, BONELINK, LINK, ORIENTATION)
_BORROWED = "<Borrowed>1</Borrowed>"
_END = "</Config>"
_STEPS = re.compile(r"<Transformer>(.*?)</Transformer>", re.S | re.I)


def kind_of(config):
    return (cfg_text.cfg_field(config, "ConfigType") or "").strip().upper()


def target_of(link, parts):
    """The part that *link* names, ``(TargetType, number)`` of *parts* (those to
    their blocks), None without one."""
    target = ((cfg_text.cfg_field(link, "TargetType") or "").strip().upper(),
              (cfg_text.cfg_field(link, "TargetID") or "").strip())
    if not target[1].isdigit() or (target[0], int(target[1])) not in parts:
        return None
    return target[0], int(target[1])


def _runs_always(link):
    """No shipped link has Conditions of its own. One that had would need them on
    every step it stands for, so it is left as it is."""
    return not cfg_text.condition_bits(cfg_text.cfg_field(link, "Conditions"))


def _with(config, field):
    """*config* with one more *field* in it."""
    return config[:config.rindex(_END)] + field + _END


class _Links:
    """The links of one CFG with the entries *blocks*, those that a link can name
    being *parts*."""

    def __init__(self, blocks, parts):
        self.parts = parts
        # {part: how often its steps run in a frame beside its own loop}
        self.runs = collections.Counter()
        for block in blocks:
            self._run(block, frozenset())

    def _run(self, block, seen):
        """Count what the links of *block* run in one frame."""
        for config in cfg_text.transform_configs(block):
            target = target_of(config, self.parts) if kind_of(config) == LINK else None
            if target is not None and target not in seen and _runs_always(config):
                self.runs[target] += 1
                self._run(self.parts[target], seen | {target})

    def _timed(self, config, part):
        """The step *config* of *part* with how often it runs in a frame."""
        if kind_of(config) != ANIMATION or not self.runs[part]:
            return config
        return _with(config, f"<Runs>{1 + self.runs[part]}</Runs>")

    def _steps_of(self, part, seen):
        """The moving steps of *part* for one that is attached to it. A ring of
        links would never end in the engine; it stops here at the first repeat."""
        if part is None or part in seen:
            return
        for config in cfg_text.transform_configs(self.parts[part]):
            if kind_of(config) == LINK:
                runs = self._worth(config, seen | {part})
            else:
                runs = [self._timed(config, part)] if kind_of(config) in MOVING else ()
            yield from (_with(step, _BORROWED) if _BORROWED not in step else step
                        for step in runs)

    def _worth(self, link, seen=frozenset()):
        """The steps *link* stands for, itself behind them."""
        if not _runs_always(link):
            yield link
            return
        target = target_of(link, self.parts)
        yield from self._steps_of(target, seen)
        followed = link.replace(LINK, FOLLOWED, 1)
        block = self.parts.get(target, "")
        if cfg_text.cfg_field(block, "AdaptTerrainHeight") == "1":
            import package_glb
            height = package_glb.measured_height(block)
            followed = _with(followed, f"<OwnHeight>{height!r}</OwnHeight>")
        yield followed

    def settled(self, block, part):
        """The entry *block*, named *part*, with its steps as they run."""
        found = _STEPS.search(block)
        steps = cfg_text.config_blocks(found.group(1)) if found else []
        placed = [run for step in steps for run in (
            self._worth(step) if kind_of(step) == LINK else [self._timed(step, part)])]
        if placed == steps:
            return block
        return block[:found.start(1)] + "\n".join(placed) + block[found.end(1):]


def _entries(text):
    """``(where it begins, (TargetType, number), block)`` of every entry of a CFG,
    in the order of the file."""
    found = []
    for section, kind in SECTIONS.items():
        inside = re.search(rf"<{section}>(.*?)</{section}>", text, re.S | re.I)
        at = inside.start(1) if inside else 0
        for number, block in enumerate(cfg_text.config_blocks(inside and inside.group(1))):
            at = text.index(block, at)
            found.append((at, (kind, number), block))
            at += len(block)
    return sorted(found)


def expanded(text):
    """*text* of a CFG with the steps every link stands for in front of it."""
    if not text or LINK not in text:
        return text
    entries = _entries(text)
    links = _Links([block for _at, _part, block in entries],
                   {part: block for _at, part, block in entries if part[0]})
    pieces, done = [], 0
    for at, part, block in entries:
        pieces += [text[done:at], links.settled(block, part)]
        done = at + len(block)
    return "".join([*pieces, text[done:]])


def attached_to(block):
    """``"MODEL 2"``, the part an entry of an expanded CFG is attached to, or "".
    A link of Anno 1800 names no such target, because it carries nothing along."""
    if FOLLOWED not in (block or ""):
        return ""
    link = next(config for config in cfg_text.transform_configs(block)
                if kind_of(config) == FOLLOWED and _BORROWED not in config)
    named = [(cfg_text.cfg_field(link, tag) or "").strip() for tag in ("TargetType", "TargetID")]
    return " ".join(named) if all(named) else ""


def own_steps(configs):
    """*configs* of an entry without those of the part it is attached to."""
    return [config for config in configs if _BORROWED not in config]


def ground_height(config):
    """How far above the ground the step *config* sets its part, None for one that
    does not: it does when it is a link to a part that stands on the ground."""
    height = cfg_text.cfg_field(config, "OwnHeight") if kind_of(config) == FOLLOWED else None
    return None if height is None else float(height)
