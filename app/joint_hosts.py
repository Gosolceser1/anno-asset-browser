"""The model whose joint an effect, a light or a held file hangs on.

A BONELINK step names a MODEL entry of its own CFG and a joint. Both games work
out where that joint is with the model's whole placement, its scale too, and then
copy the joint's position and rotation alone; the entry keeps its own scale:

* Anno1800.exe: step 0x141c907f0 (writes +0x00..+0x1b of the entry's state, its
  scale at +0x1c is untouched), pose 0x141cac750;
* Anno117.exe (analysed copy): step 0x14a306d50 (writes the same bytes, the three
  scales at +0x1c stay), pose 0x1424b5880.

A joint's pose in the viewer holds the model's scale, so ``unscaled`` takes the
part the MODEL entry's own steps add out of what follows. The scale of everything
above the CFG is shared by both and stays.

Something hung on a model that is not drawn is not drawn either. The model's
update clears a mark before anything else and sets it only once the model is drawn
(1800 0x141caa610, bit 1 at +0x54; 117 0x1424b2fc0 and 0x1424bac30, bit 0x200000
at +0x50); the pose functions above ask for it, and without it the link counts as a
failed step (1800 0x141cca4a0, 117 0x1424d8420). ``undrawn`` and ``away`` say so for the package walk.

One CFG can stand in a package many times, each copy with joints of its own:
``Hosts`` finds the one an entry was placed with.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import cfg_text
import package_glb
import transform_steps

# Keeps the place of the model named by an entry until its joint is looked up.
WORLD = "hostWorld"
# What ``placement`` gives for a model that is not drawn.
NOT_DRAWN = 0


class Host(NamedTuple):
    """A MODEL entry as an entry of the same CFG finds it."""
    scale: tuple        # what its own steps scale it by, per axis
    world: list         # where it stands


def named(text, model, parent, timeline):
    """The Host of the *model*-th MODEL entry of the CFG *text*, which stands at
    *parent* and plays *timeline*; None when the CFG has no such entry."""
    models = cfg_text.config_blocks(cfg_text.cfg_section(text, "Models") or "", "MODEL")
    if not 0 <= model < len(models):
        return None
    raised = transform_steps.first_shown(models[model], timeline)
    own = package_glb.orient_matrix(models[model], raised)
    return Host(tuple(math.hypot(*own[axis * 4:axis * 4 + 3]) for axis in range(3)),
                [round(value, 4) for value in package_glb.place(parent, models[model], raised)])


def unscaled(host, own):
    """*own*, which follows a joint of *host*, without the host's own scale. A
    host shrunk to nothing leaves it as it is: nothing of it can be seen."""
    if host is None or min(host.scale) <= 0.0:
        return own
    x, y, z = (1.0 / scale for scale in host.scale)
    return package_glb.mul_mat4([x, 0.0, 0.0, 0.0, 0.0, y, 0.0, 0.0,
                                 0.0, 0.0, z, 0.0, 0.0, 0.0, 0.0, 1.0], own)


def undrawn(models, reasons, stance):
    """``{ModelID: why}`` of the MODEL entries that are not drawn: *models* gives
    each one's block, *reasons* why it hides by itself ("" when it does not).
    *stance(block)*: the bits a block stands under. A model hung on an undrawn one
    is among them."""
    found = {model: why for model, why in reasons.items() if why}
    waiting = {model for model in models if model not in found}
    while found:
        hung = {model: why for model in waiting
                if (why := away(models[model], found, stance))}
        if not hung:
            break
        found.update(hung)
        waiting -= hung.keys()
    return found


def away(block, hidden, stance):
    """Why the entry *block* is not drawn when *hidden* (undrawn) holds the model
    it hangs on, else ""."""
    link = transform_steps.bone_link(block, stance(block)) if hidden and block else None
    model = transform_steps.bone_fields(link)[0] if link is not None else None
    return f"hangs on model {model}, which is not drawn" if model in hidden else ""


class Hosts(dict):
    """``(cfg lower, ModelID) -> placement`` of the first copy of each model;
    ``copies`` holds ``[(placement, world)]`` of all of them, NOT_DRAWN for the
    placement of one that is hidden."""

    def __init__(self, first=(), instances=(), numbers=None, start=1, hidden=()):
        """*instances*, *numbers*: the package's placements and the ModelID of
        each, looked at from placement *start* on. *hidden*: ``(cfg lower,
        ModelID, world)`` of the models that are not drawn."""
        super().__init__(first)
        self.copies = {}
        for placed in range(start, len(instances) + 1):
            if placed in (numbers or {}):
                _rdm, owner, world, *_rest = instances[placed - 1]
                self.copies.setdefault((owner.lower(), numbers[placed]), []).append(
                    (placed, world))
        for cfg, model, world in hidden:
            self.copies.setdefault((cfg, model), []).append((NOT_DRAWN, world))
            self.setdefault((cfg, model), NOT_DRAWN)


def placement(hosts, key, world=None):
    """The placement of the model *key* in *hosts*: of its copies the one that
    stands at *world* (Host.world), else the first. NOT_DRAWN: that one is hidden;
    None: the package has no such model."""
    first = hosts.get(key)
    copies = getattr(hosts, "copies", {}).get(key, ())
    if first is None or world is None or len(copies) < 2:
        return first
    return min(copies, key=lambda copy: sum(
        abs(a - b) for a, b in zip(copy[1], world)))[0]
