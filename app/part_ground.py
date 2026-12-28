"""What the clicked part does where the ground is not level, told from what the
package walk found out about it (live_ground, terrain_adapt)."""
from __future__ import annotations

import model_triangles
from clicked_facts import Line

LABEL = "On a slope"
DECAL = "lies on the ground"
KEEPS = "keeps the object's height"
STANDS = "moves with the ground below it"
BENDS = "bends to the ground"
PARTLY = "partly follows the ground"


def lines(model, material, places):
    """The Line about the part whose *material* was clicked, one of *places*
    (clicked_place.placements); none where the package tells nothing."""
    info = (getattr(model, "material_info", None) or {}).get(material) or {}
    if info.get("terrain_decal"):
        return (Line(LABEL, DECAL),)
    shares = getattr(model, "corner_grounds", None)
    if not shares:
        return ()
    every = set()
    for start, count, own in model.part_runs:
        if own in places:
            for its, first, last in model_triangles.between(model, start, start + count):
                if its == material:
                    every.update(shares[first * 3:last * 3])
    found = {round(share, 3) for share in every}
    if not found:
        return ()
    if found == {0.0}:
        return (Line(LABEL, KEEPS),)
    if found != {1.0}:
        return (Line(LABEL, PARTLY),)
    return (Line(LABEL, BENDS if info.get("terrain_adapt") else STANDS),)
