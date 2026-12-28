"""The random number each placed model carries into its shader.

It picks the clothing colour of a MULTI_DYE material (Anno 117) and which of
the three window groups of cNightGlowMap is lit at night (both games).

The games take it from the memory address of the model object, scrambled by
four rounds of TEA (Anno 1800 0x141caa610, Anno 117 0x1424b4630 of the
analysed exe: CModelConfig::BuildInstanceData). An address means nothing
outside that run, so every number is as likely as any other and nothing in the
files says which one a model gets. Here each model draws its number once and
keeps it while the app runs, as a model does while it stands in the game.

Anno 1800 scrambles the address of a PROPCONTAINER the same way (0x141cbc9f0)
to decide whether a VariationEnabled one shows and which of its props.

How many numbers there are is read from each exe:

* 1800: the remainder of a division by three, compiled as a multiplication
  (0x141cab21a); model_base.fxh GetRandomValue.
* 117: the bits kept of it (``and ecx, 70h``); functions_model.fxh:129
  GetRandomValue shifts them down again.
"""
from __future__ import annotations

import copy
import random
import re

import engine_runtime

NIGHT_CHANNELS = 3      # cNightGlowMap is sampled as .rgb
_source = random.SystemRandom()
_LOD = re.compile(r"_lod\d+(?=[_.]|$)")
_kept = {}              # (game, place) -> what the scramble made of its address


def _count_1800(reader):
    factor = reader.immediate(0x141CAB21A, "b8", 4, "model random divisor")
    # A 32-bit value times this factor, 33 bits down, is the value divided.
    return None if not factor else round((1 << 33) / (factor & 0xFFFFFFFF))


def _count_117(reader):
    mask = reader.immediate(0x1424B59CA, "83e1", 1, "model random mask")
    return None if not mask else mask // (mask & -mask) + 1


_COUNTS = {"1800": _count_1800, "117": _count_117}


def count(game):
    """How many numbers a model of *game* can get; None when not readable."""
    read = _COUNTS.get(str(game))
    if read is None:
        return None
    return read(engine_runtime.open_reader(game, engine_runtime.installed_root(game)))


def scrambled(game, *place):
    """What the scramble makes of the address of the object at *place*: any
    32-bit number, the same each time while the app runs."""
    key = str(game), place
    if key not in _kept:
        # setdefault: two builds at once agree on the first.
        _kept.setdefault(key, _source.getrandbits(32))
    return _kept[key]


def number(game, *place):
    """The number of the model at *place*, or None when the game cannot be read."""
    numbers = count(game)
    return None if numbers is None else scrambled(game, *place) % numbers


def for_model(game, cfg_path, mesh):
    """The number of a mesh shown on its own."""
    return number(game, *model_place(cfg_path, mesh))


def model_place(cfg_path, mesh):
    """The place of a mesh shown on its own."""
    return cfg_path.lower(), _without_lod(mesh)


def _without_lod(mesh):
    """The levels of detail of a mesh are one model."""
    return _LOD.sub("", str(mesh).lower())


def _choice(material, number):
    """What *number* picks in *material*: annoRda values; {} when nothing."""
    info = (material.get("extras") or {}).get("annoRda")
    if number is None or not isinstance(info, dict):
        return {}
    choice = {}
    columns = info.get("multiDyeColumns")
    if columns:
        # model_common.fxh:989: round(fmod(number + entity, width)); a model
        # drawn on its own is entity 0.
        choice["multiDyeColors"] = columns[number % len(columns)]
    if "nightGlowTexture" in info:
        # 1800 model_common.fxh:478 the number itself, which is below three;
        # 117 :886 fmod(number, 3).
        choice["nightGlowChannel"] = number % NIGHT_CHANNELS
    return choice


def choose(materials, number):
    """Give one model's *materials* what its *number* picks."""
    for material in materials:
        choice = _choice(material, number)
        if choice:
            _take(material, choice)


def _take(material, choice):
    material["extras"]["annoRda"].update(choice)


def choose_placed(merged, placed, choice_of=_choice, take=_take):
    """Give every placed model of a merged GLB its own choice. *placed*: pairs
    of a placement's node index and its number. Placements of one part share
    its meshes and materials; those that pick something else get a copy that
    points at the same geometry and textures. Returns the number of copies.
    *choice_of* a material and a number is what it picks, as a dict; *take*
    writes that into the material."""
    materials, meshes = merged["materials"], merged["meshes"]
    before = len(materials)
    varied, mesh_of = {}, {}

    def material_for(index, number):
        choice = choice_of(materials[index], number)
        if not choice:
            return index
        key = tuple(sorted((name, repr(value)) for name, value in choice.items()))
        made = varied.setdefault(index, {})
        if key not in made:
            if made:
                materials.append(copy.deepcopy(materials[index]))
                made[key] = len(materials) - 1
            else:
                made[key] = index
            take(materials[made[key]], choice)
        return made[key]

    def mesh_for(index, number):
        if (index, number) not in mesh_of:
            primitives = meshes[index]["primitives"]
            wanted = [material_for(primitive["material"], number)
                      if "material" in primitive else None for primitive in primitives]
            if all(new is None or new == primitive["material"]
                   for new, primitive in zip(wanted, primitives)):
                mesh_of[index, number] = index
            else:
                meshes.append(dict(meshes[index], primitives=[
                    primitive if new is None else dict(primitive, material=new)
                    for new, primitive in zip(wanted, primitives)]))
                mesh_of[index, number] = len(meshes) - 1
        return mesh_of[index, number]

    for root, number in placed:
        waiting = [root]
        while waiting:
            node = merged["nodes"][waiting.pop()]
            waiting.extend(node.get("children", ()))
            if "mesh" in node:
                node["mesh"] = mesh_for(node["mesh"], number)
    return len(materials) - before


def for_instances(game, cfg_path, instances, entries=None, people=None):
    """``{placement index: number}`` for a package's placed models."""
    if count(game) is None:
        return {}
    return {index: number(game, *place)
            for index, place in places(cfg_path, instances, entries, people)}


def places(cfg_path, instances, entries=None, people=None):
    """``(placement index, its place)`` of a package's placed models. The place
    of a model is its CFG, mesh and turn among equal ones, so a rebuild of the
    object (the ground moved, another level of detail) leaves every model its
    number. *entries*: the MODEL entry of placements whose mesh has several;
    *people*: which feedback actor a placement belongs to, whose models keep
    their numbers whoever else is there."""
    turns = {}
    for index, instance in enumerate(instances, 1):
        model = (str(instance[1]).lower(), _without_lod(instance[0]),
                 (entries or {}).get(index), (people or {}).get(index))
        turns[model] = turn = turns.get(model, 0) + 1
        yield index, (cfg_path.lower(), *model, turn)


class PropVariations:
    """Which prop of its VariationEnabled containers an Anno 1800 object shows,
    while one package is collected (0x141cbc9f0). One number decides both: its
    last two digits against VariationProbability, then its remainder by the
    number of props. Containers are independent of each other."""

    def __init__(self, cfg_path):
        self._cfg_path = cfg_path.lower()
        reader = engine_runtime.open_reader("1800", engine_runtime.installed_root("1800"))
        self._percent = reader.immediate(0x141CBCB69, "6bca", 1, "prop variation percent")
        # The container's constructor 0x141cbe660, for a file that names none.
        self._default = reader.immediate(0x141CBE708, "c7436c", 4, "VariationProbability default")
        self.restart()

    def restart(self):
        """The object is walked from its start (again)."""
        self._turns = {}
        self.person = None      # the feedback actor being walked

    def pick(self, owner_cfg, probability, props):
        """Position of the shown one of *props* props, or None for none.
        *probability*: None when the file has none."""
        if probability is None:
            probability = self._default or 0
        owner = self.person, owner_cfg.lower()
        self._turns[owner] = turn = self._turns.get(owner, 0) + 1
        roll = scrambled("1800", self._cfg_path, *owner, "container", turn)
        if not self._percent or not props or roll % self._percent >= probability:
            return None
        return roll % props
