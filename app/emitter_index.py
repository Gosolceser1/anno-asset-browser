"""The sound lists of game objects, as assets.xml gives them (both games).

An asset's ``SoundEmitter`` holds named lists of Audio asset GUIDs. A list an
asset lacks comes from the asset it is based on (``BaseAssetGUID``), then from
its template, then from properties.xml. A list it has, even an empty one, takes the
place of that one, and an item can keep one of its sounds by number (117 0x14283d2a0,
1800 0x1420dcee8).

The functions read an index: ``{"emitters": {guid: {list name: [item]}},
"base": {guid: base guid}, "template_of": {guid: template name},
"templates": {name: {"emitters": ...}}, "defaults": {"emitters": ...}}``.
"""
from __future__ import annotations


def _int(text):
    try:
        return int((text or "").strip())
    except ValueError:
        return None


def emitter_lists(values):
    """``{list name: [item]}`` of a Values block's SoundEmitter, an item as
    ``_item`` gives it; a list inside a group is named "group/list"
    (VehicleSounds/MovementStart)."""
    lists = {}
    emitter = values.find("SoundEmitter")
    for group in emitter if emitter is not None else ():
        for name, node in [(group.tag, group),
                           *((f"{group.tag}/{sub.tag}", sub) for sub in group
                             if sub.tag != "Item")]:
            items = node.findall("Item")
            if items or not len(node):
                lists[name] = [_item(item) for item in items]
    return lists


def _item(item):
    """The audio GUID of a list's <Item>, ``(N,)`` for the sound of the inherited
    item N, None without either."""
    sound = _int(item.findtext("Sound"))
    number = _int(item.findtext("VectorElement/InheritedIndex"))
    return (number,) if sound is None and number is not None else sound


def lineage(index, guid):
    """*guid* and the assets it is based on, nearest first."""
    seen = []
    while guid is not None and guid not in seen:
        seen.append(guid)
        guid = index["base"].get(guid)
    return seen


def template_of(index, guid):
    """What the template of *guid* gives ({} when unknown)."""
    names = index.get("template_of", {})
    name = next((names[one] for one in lineage(index, guid) if one in names), None)
    return index.get("templates", {}).get(name, {})


def _inherited(index, guid):
    return (template_of(index, guid), index.get("defaults", {}))


def emitter_sounds(index, guid, kind):
    """Audio GUIDs of *kind* for *guid*, and the asset or "template" that
    lists them."""
    levels = [(index["emitters"].get(one, {}), one) for one in lineage(index, guid)]
    levels += [(source.get("emitters", {}), "template") for source in _inherited(index, guid)]
    sounds, owner = [], None
    for lists, one in reversed(levels):
        if kind in lists:
            sounds, owner = [_sound(item, sounds) for item in lists[kind]], one
    sounds = [sound for sound in sounds if sound]
    return sounds, owner if sounds else None


def _sound(item, inherited):
    """The audio GUID of *item* over the *inherited* list."""
    if not isinstance(item, tuple):
        return item
    number, = item
    return inherited[number] if 0 <= number < len(inherited) else None


def emitter_kinds(index, guid):
    """Every list of *guid* with a sound in it, its own first."""
    found = dict.fromkeys(kind for one in lineage(index, guid)
                          for kind in index["emitters"].get(one, ()))
    for source in _inherited(index, guid):
        found.update(dict.fromkeys(source.get("emitters", ())))
    return [kind for kind in found if emitter_sounds(index, guid, kind)[0]]
