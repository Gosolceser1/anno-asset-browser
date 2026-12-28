"""Where an Anno 1800 ship or harbour mounts its turrets.

Turrets are not in the object's CFG: assets.xml lists them under
``Attacker/Turrets/Item/TurretCfg`` and the object's ``.ifo`` holds one
``turret_<n>`` dummy per item (1800 battle_cruiser: 3 items, dummies
turret_0..2). The engine groups ``.ifo`` dummies by name with trailing digits
and ``_`` stripped and looks the group up by that name (docs:
ANNO1800-FILE-TYPE-ENGINE-MAP.md, ".ifo Dummy: storage and consumers",
sub_140cac880 / sub_140cace80). Pairing the i-th TurretCfg with the i-th
dummy of the "turret" group is INFERRED from the data: item and dummy counts
agree on the shipped ships.
"""
import re

import ifo_markers

TURRET_GROUP = "turret"


def dummy_group(name):
    """The engine's group key: *name* with trailing digits and ``_`` cut."""
    return re.sub(r"[0-9_]+$", "", name or "").lower()


def turret_dummies(ifo_text):
    """``turret`` group dummies of an IFO, in file order, unmirrored."""
    boxes = ifo_markers.parse_ifo(ifo_text)["boxes"]
    return [box for box in boxes
            if box["kind"] == "Dummy" and dummy_group(box["name"]) == TURRET_GROUP]


def placement_block(dummy):
    """A CFG-style ORIENTATION block for package_glb.orient_matrix."""
    x, y, z = dummy["pos"]
    qx, qy, qz, qw = dummy["rot"]
    return (f"<Position.x>{x!r}</Position.x><Position.y>{y!r}</Position.y>"
            f"<Position.z>{z!r}</Position.z><Rotation.x>{qx!r}</Rotation.x>"
            f"<Rotation.y>{qy!r}</Rotation.y><Rotation.z>{qz!r}</Rotation.z>"
            f"<Rotation.w>{qw!r}</Rotation.w>")


def asset_turrets(cfg_path, records):
    """The TurretCfg list of *cfg_path*'s asset records. Several assets may
    share one CFG with different turrets (1800 battle_cruiser.cfg: the battle
    cruiser's own 3 x battle_cruiser_turret_01, and a campaign ship's pyro
    turrets): the list with most turrets in the CFG's own folder wins, then
    the first record."""
    folder = cfg_path.lower().rsplit("/", 1)[0] + "/"
    lists = [tuple(record.get("turrets") or ()) for record in records or ()]
    lists = [turrets for turrets in lists if turrets]
    if not lists:
        return ()
    return max(lists, key=lambda turrets: sum(t.startswith(folder) for t in turrets))


def mounts(ifo_text, turret_cfgs):
    """``[(turret cfg, placement block, dummy name)]``: the i-th TurretCfg
    on the i-th turret dummy. Items past the last dummy are left out."""
    dummies = turret_dummies(ifo_text) if turret_cfgs else []
    return [(cfg, placement_block(dummy), dummy["name"])
            for cfg, dummy in zip(turret_cfgs, dummies)]
