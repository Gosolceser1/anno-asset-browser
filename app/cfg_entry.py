"""The entry of a CFG that places a part, as the file writes it: for the modder
who wants to find it there. Nothing is computed from these texts. The one fact
beside them, that a cloth blows by itself, is added by sail_steps_117."""
from __future__ import annotations

import functools
import re

import cfg_text
import object_links_117
import package_glb

# With its line ends, so that it can be searched for in the file.
POSITION = re.compile(r"<Position\.x>\s*([^<\s]+)\s*</Position\.x>\s*"
                      r"<Position\.y>\s*([^<\s]+)\s*</Position\.y>\s*"
                      r"<Position\.z>\s*([^<\s]+)\s*</Position\.z>", re.IGNORECASE)
INSIDE = re.compile(r"<(Transformer|Materials|Animations|Props)\b[^>]*>.*?</\1>",
                    re.IGNORECASE | re.DOTALL)
# Entries whose words are kept: a crowd shares a few files.
_KEPT_ENTRIES = 4096


def of(block, raised=None):
    """``{"name", "attached", "position", "text"}`` of the entry *block* while the
    condition bits *raised* are up, without what it does not give. One that
    several transforms place has no position of its own; that of an "attached"
    one (Anno 117) counts from the part it names."""
    return dict(_of(block or "", raised))


@functools.lru_cache(maxsize=_KEPT_ENTRIES)
def _of(block, raised):
    """``of``, shared by every caller: never hand it out uncopied."""
    found = {}
    name = cfg_text.cfg_field(INSIDE.sub("", block), "Name")
    if name:
        found["name"] = name
    attached = object_links_117.attached_to(block)
    if attached:
        found["attached"] = attached
    placing = package_glb.orientation_configs(block, raised)
    if placing is None:
        placing = [INSIDE.sub("", block)]
    placing = object_links_117.own_steps(placing)
    position = POSITION.search(placing[0]) if len(placing) == 1 else None
    if position:
        found["position"] = list(position.groups())
        found["text"] = "\n".join(position[0].split())
    return found


def within(entry, header, raised=None):
    """*entry* with the "container" that holds it, an Anno 1800 PROPCONTAINER
    whose own fields are *header*. Where only that one is moved, the entry's own
    position, all zeros, says nothing and is left out."""
    container = of(header, raised)
    if _at_origin(container):
        container = {key: text for key, text in container.items() if key == "name"}
    if not container:
        return entry
    kept = dict(entry, container=container)
    if "position" in container and _at_origin(entry):
        kept.pop("position", None)
        kept.pop("text", None)
    return kept


def _at_origin(entry):
    try:
        return not any(map(float, entry.get("position") or ()))
    except ValueError:
        return False


def by_placement(components):
    """placement index -> the entry that the CFG walk recorded for it."""
    return {component["placement_index"]: component["entry"] for component in components or ()
            if component.get("placement_index") and component.get("entry")}
