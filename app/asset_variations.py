"""Which of an asset's looks a CFG is, and the patch that puts another there."""
from __future__ import annotations

LIST = "Object/Variations"
LABEL = "Variation"
# As the mod loader of both games reads it: the path starts below the asset.
PATCH = """<ModOp GUID="{guid}" Type="replace" Path="/Values/{list}/Item[{number}]/Filename">
  <Filename>{file}</Filename>
</ModOp>"""


def files(entry):
    """The CFG of every variation that *entry* lists itself, in its order, "" for
    one without: a patch of the entry cannot reach what it only inherits."""
    return tuple(entry.own_texts(LIST, "Filename"))


def lines(guid, variations, cfg):
    """The ``(label, text, what a click copies)`` of *cfg* among the *variations*
    of the asset *guid*; nothing when it is none of them."""
    known = [_same(file) for file in variations]
    if not cfg or _same(cfg) not in known:
        return ()
    at = known.index(_same(cfg))
    return ((LABEL, f"{at + 1} of {len(known)}",
             PATCH.format(guid=guid, list=LIST, number=at + 1, file=variations[at])),)


def _same(path):
    return path.replace("\\", "/").lower()
