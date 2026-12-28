"""What a part of an exploded model is called: plain words made of its file's
name, and the object's own name for what is its main file."""
from __future__ import annotations

import re

# 01, v2, var01, v02a, 00xx: which one of several; and how it was made.
SAYS_NOTHING = re.compile(r"(?:v|var|lod)?\d*(?:[a-e]|x+)?|\d+diff?|\d+k|daynight|lp|new|mesh",
                          re.IGNORECASE)
JOINED = re.compile(r"(?<=[a-z])[A-Z][a-z]+")       # dirtyCanal
NUMBERED = re.compile(r"(?<=[a-z]{2})(?<!tier)\d+$", re.IGNORECASE)   # detail01, not tier04, t2
MAP = re.compile(r"[_ ](diff?|norm|metal|mask)([_ ]v?\d+)*$", re.IGNORECASE)     # of a texture
# Names that a modelling program or the game's tools gave: they say nothing.
AUTOMATIC = re.compile(r"#|\bdefault\b|^material[0-9a-f]*$"
                       r"|material(\s*\d+)?$|^(main|batch|(un)?even|tiling( move)?"
                       r"|(wtr[ _])?lambert|standard|cut ?out)\d*$"
                       r"|terrain adapt$|^atlas$"
                       # glb_materials calls a material without a name after its shader.
                       r"|^anno[_ ]",
                       re.IGNORECASE)
# Words of a material's name that tell the shader what to do, not what it shows.
TOOLS_NUMBER = re.compile(r"(?=.*\d)[0-9a-f]{3}", re.IGNORECASE)     # 37f
COUNTED = re.compile(r"^\d+\s+-\s+")       # "02 - wood": the modelling program counts
FOR_THE_SHADER = {"wtr", "wctout", "grss", "dcl", "pbr", "prlx", "ut", "glw", "wrpl",
                  "plnt", "trn", "tint", "mat", "cropped", "atlas"}     # many things in one


MADE_AS = {"texture", "kit", "set"}       # last word: "box texture" is a box


def words(name):
    """"tree_moderate_var01_01" reads "tree moderate"; a name of numbers alone
    stays as it is."""
    name = JOINED.sub(lambda word: f" {word[0].lower()}", name)
    kept = [NUMBERED.sub("", part) for part in re.split(r"[_\s]+", name)
            if not SAYS_NOTHING.fullmatch(part)]
    return " ".join(kept) or name


def headline(name):
    """*name* as the title of an object the game does not name: "residence
    tier04" reads "Residence tier 4"."""
    name = re.sub(r"\btier0*(\d+)\b", r"tier \1", name)
    return name[:1].upper() + name[1:]


def plain(name):
    """*name* without a letter before it, the shader's words and a word said
    twice in a row; "Roof" reads "roof" like the other names."""
    kept = []
    for word in name.split():
        word = word.lower() if word.istitle() else word
        if word.lower() not in FOR_THE_SHADER and [word] != kept[-1:]:
            kept.append(word)
    if len(kept) > 1 and len(kept[0]) == 1:     # T_wall, M_wall, g_hedge: which one, or its kind
        kept.pop(0)
    if [word.lower() for word in kept[-3:]] == ["adjust", "to", "terrain"]:
        kept = kept[:-2]
    if len(kept) > 1 and kept[-1].lower() == "adjust":      # to the ground, or "no adjust"
        kept = kept[:-2] if kept[-2].lower() == "no" and len(kept) > 2 else kept[:-1]
    if len(kept) > 1 and TOOLS_NUMBER.fullmatch(kept[-1]):
        kept.pop()
    if len(kept) > 1 and kept[-1].lower() in MADE_AS:
        kept.pop()
    if len(kept) > 1 and len(kept[-1]) == 1:    # "tree beech g": which one
        kept.pop()
    if kept in (["wooden"], ["woodens"]):
        kept = ["wood"]
    return " ".join(kept)


SAYS_WHICH_ONE = re.compile(r"main|batch|building[a-z]?", re.IGNORECASE)  # of its own meshes


def _of_one(name):
    """The words of *name* without a plural or possessive s: "governor villa left wing"
    is in the object "governors villa"."""
    return [word.replace("'", "").removesuffix("s") for word in name.lower().split()]


def without_object(name, own_names):
    """*name* without the object's own names at its start: in the object
    "Institution Roman Fire", "institution roman fire walls" are "walls", and
    "main base" is the "base"."""
    said = _without_its_words(name.split(), own_names)
    for own in sorted((_of_one(own) for own in own_names), key=len, reverse=True):
        if own and _of_one(" ".join(said[:len(own)])) == own:
            said = said[len(own):]
    if said and SAYS_WHICH_ONE.fullmatch(said[0]):
        said = said[1:]
    return " ".join(_without_its_words(said, own_names))


# Names of a floor that say nothing of it, and those of what a building stands on.
ANYTHING = {"unique", "props", "prop", "details", "detail", "decal", "decals",
            "complete", "part", "parts", "tier", "autumn", "anno"}
BENEATH = {"base", "socket", "foundation", "ground", "yard"}


def fits_anything(name):
    """Whether *name*, like "props", tells nothing of what bears it."""
    return not set(name.lower().split()) - ANYTHING


def suits_floor(name, number):
    """If *name*, of a material, can name the floor with this *number* from the
    ground up: the socket's stone on an upper floor does not make it the socket, and
    the lowest one is not the ground that it stands on."""
    said = set(name.lower().split())
    return bool(said - ANYTHING) and not (said & BENEATH if number else said <= {"ground", "yard"})


LIKE_THIS = 3           # names that start alike: two may well be of two kinds of roof


def shared_start(names):
    """The words that all of *names* start with: in the temple of Vulcan the "epona
    walls", "epona roof" and "epona socket" were made for another one."""
    kinds = {tuple(name.split()) for name in names if name}
    if len(kinds) < LIKE_THIS:
        return ""
    shortest = min(map(len, kinds))
    count = next((at for at in range(shortest) if len({kind[at] for kind in kinds}) > 1), shortest)
    return " ".join(next(iter(kinds))[:min(count, shortest - 1)])


def _without_its_words(said, own_names):
    """*said* without the words at its start that the object's names have in
    another order or number: in "residence colony02 tier02" the "residence tier2
    roof" is the "roof". One such word alone may well be what it is made of."""
    known = {_unnumbered(word) for own in own_names for word in own.split()}
    count = next((number for number, word in enumerate(said)
                  if _unnumbered(word) not in known), len(said))
    if count < 2:
        return said
    rest = said[count:]
    return [] if all(len(_unnumbered(word)) < 2 for word in rest) else rest


def _unnumbered(word):
    return word.lower().rstrip("0123456789")


# A material called like this tells its colour or its map: the texture says more.
ONLY_LOOKS = {"diff", "norm", "metal", "mask", "light", "dark", "bright", "white", "black",
              "grey", "gray", "beige", "brown", "red", "green", "blue", "yellow", "orange"}


def surface(material, texture):
    """What a surface is called: after its *material*, or after the file name of
    its *texture* where the material's name says nothing."""
    material = MAP.sub("", COUNTED.sub("", material))
    said = plain(words(material)) if material and not AUTOMATIC.search(material) else ""
    if said and not said.isdecimal() and not AUTOMATIC.search(said) and not (
            texture and set(said.split()) <= ONLY_LOOKS):
        return said
    called = plain(words(MAP.sub("", texture))) if texture else said
    return "" if AUTOMATIC.search(called) else called


def as_in_the_file(material, texture):
    """The name of a surface as the files write it, for one that ``surface`` has no words
    of its own for: of the *material*, or of the *texture* where a tool gave that one or
    it is a number alone."""
    if material and not material.isdecimal() and not AUTOMATIC.search(
            COUNTED.sub("", material.replace("_", " "))):
        return MAP.sub("", material)
    return MAP.sub("", texture)


def title(file, own_file, own_name=""):
    """What the part of the model *file* is called in the object whose CFG is
    named *own_file* and which the game calls *own_name* ("" when it does not)."""
    if own_name and own_file.lower().startswith(re.sub(r"_\d+$", "", file.lower()) + "_"):
        return own_name         # residence_tier03_01 in residence_tier03_estate01
    own_name = own_name or words(own_file)
    if not own_file or not file.lower().startswith(own_file.lower()):
        said, own = words(file), words(own_file) + " "
        # 3rd_party_shipwreck_cloth in 3rd_party_03_shipwreck
        return said[len(own):] if said.lower().startswith(own.lower()) else said
    rest = file[len(own_file):].strip("_")
    if not rest:
        return own_name
    if rest.replace("_", "").isdecimal():       # quay_system_04_02 in quay_system
        return f"{own_name} {'-'.join(str(int(part)) for part in rest.split('_') if part)}"
    return words(rest)


KITS = re.compile(r"props?", re.IGNORECASE)     # a set of small things to place
OF_A_KIT = re.compile(r"system|\d+x\d+", re.IGNORECASE)     # and which size of it


def out_of_kit(name):
    """*name* of a prop without the kit it is from: "park prop tree" is a "tree".
    A name with nothing behind the kit stays, "gargoyle prop" as "gargoyle"."""
    said = name.split()
    at = next((at for at, word in enumerate(said) if KITS.fullmatch(word)), None)
    if at is None:
        return name
    rest = [word for word in said[at + 1:] if not OF_A_KIT.fullmatch(word)]
    if rest and not fits_anything(" ".join(rest)):
        return " ".join(rest)
    return " ".join(said[:at]) if at and at == len(said) - 1 else name


def on(title, places):
    """"on roof of Pub" for the thing *title* on *places*, the nearest first; without
    those that the words before them say already. Without a *title* the nearest is always there."""
    said, kept = title, []
    for place in filter(None, places):
        if place not in said and (not said or said not in place):
            kept.append(place)
            said = f"{said} {place}"
    return kept and "on " + " of ".join(kept) or ""


OBJECTS = "/buildings/"         # the folders of the objects, in both games
PEOPLE = "/inhabitants/"        # and of who walks there


def without_folder(name, path):
    """*name* of the model file *path* without what only repeats a folder it is in:
    of another object ("production colony linen" is that one's "linen"), of a kind of
    people ("production"), or of a kind of props that has more than one word."""
    said, path = name.split(), path.replace("\\", "/")
    folders = [words(folder).split() for folder in path.split("/")[:-1] if folder != "rdm"]
    for near, folder in enumerate(reversed(folders)):
        count = next((at for at, pair in enumerate(zip(said, folder)) if pair[0] != pair[1]),
                     min(len(said), len(folder)))
        whole = count == len(folder) and (
            PEOPLE in path or (OBJECTS in path and near == 0 and count > 1))
        kind = 1 < count < len(folder) and OBJECTS not in path      # building_deco_plants
        if count < len(said) and (whole or kind):
            return " ".join(said[count:])
    return name


LANDS_1800 = re.compile(r"moderate|colony\d*", re.IGNORECASE)     # of Anno 1800's names


def without_land(name):
    """*name* of Anno 1800 without the land at its end: a "tree moderate" is a tree."""
    said = name.split()
    while len(said) > 1 and LANDS_1800.fullmatch(said[-1]):
        said.pop()
    return " ".join(said)


def nearly(name, own_names):
    """Whether *name* is one of *own_names* with one letter wrong: the Town Hall's
    material is called "tawn hall" in the game's files."""
    name = name.lower()
    return any(len(own) == len(name) and sum(a != b for a, b in zip(own.lower(), name)) == 1
               and not any(a != b and (a + b).isdecimal() for a, b in zip(own, name))
               for own in own_names if len(own) > 4)


def without_region(name, region):
    """*name* without the words of the *region* whose object it is in: all that is in
    an Egyptian one is "egypt something"."""
    said = name.split()
    while len(said) > 1 and said[0].lower() in region:
        said.pop(0)
    return " ".join(said)
