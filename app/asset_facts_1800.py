"""The lines Anno 1800's assets.xml gives about an object (see asset_facts)."""
from __future__ import annotations

import posixpath
import re

from asset_facts import shown

FILES = ("data/config/export/main/asset/assets.xml",
         "data/config/export/main/asset/templates.xml",
         "data/config/export/main/asset/properties.xml",
         "data/config/gui/texts_english.xml")


HOMES = "Residence7/PopulationLevel7"      # who lives in a house
TIER = re.compile(r"/residen(?:ce|t)_(?:col(?:ony)?_?(\d+)_)?(?:hacienda_)?t(?:ier)?_?(\d+)"
                  r"(?=_)([^/]*)$")


def home(path):
    """The tier that a house's file *path* names, else one of the folders it is in:
    residence_colony01_tier03_01/rdm/residence_colony_tier_03_roof.rdm; or ""."""
    while path:
        tier = person(path)[0]
        if tier:
            return tier
        path = posixpath.dirname(path) if "/" in path.strip("/") else ""
    return ""


def person(path):
    """``(tier, the rest of the name)`` of a file named like the houses:
    residence_tier03_large_m_01, residence_colony_01_tier_01_normal_f_02."""
    found = TIER.search(posixpath.splitext(path)[0])
    return (f"{found[1] or ''}/{found[2]}", found[3]) if found else ("", path)


def name(entry):
    """Texts are filed under the asset's own number, or the one it points to."""
    return (entry.text(entry.own("Text/TextOverride")) or entry.text(entry.guid)
            or entry.text(entry.value("Text/TextOverride")))


# Which lists of an entry are amounts of goods: label -> (the list, the field of the good).
GOODS = {"Build cost": ("Cost/Costs", "Ingredient"),
         "Upkeep": ("Maintenance/Maintenances", "Product"),
         "Needs": ("FactoryBase/FactoryInputs", "Product"),
         "Makes": ("FactoryBase/FactoryOutputs", "Product")}


def lines(entry):
    yield "Build cost", entry.amounts(*GOODS["Build cost"])
    yield "Upkeep", entry.amounts(*GOODS["Upkeep"])
    made = entry.amounts(*GOODS["Makes"])
    yield "Needs", entry.amounts(*GOODS["Needs"])
    if made:
        yield "Makes", f"{made} every {shown(entry.number('FactoryBase/CycleTime'))} s"
    yield "Fertility", entry.name_of(entry.value("Factory7/NeededFertility"))
    level = entry.name_of(entry.value("Residence7/PopulationLevel7"))
    most = entry.number("Residence7/ResidentMax")
    if level:
        yield "Residents", f"up to {shown(most)} {level}" if most else level
    yield "Provides", entry.names("PublicService/PublicServiceOutputs", "Product")
    near = entry.number("PublicService/FullSatisfactionDistance")
    far = entry.number("PublicService/NoSatisfactionDistance")
    if near and far:
        yield "Reach", f"full up to {shown(near)}, none from {shown(far)}"
    beauty = entry.number("Culture/Attractiveness")
    yield "Attractiveness", f"{beauty:+,.10g}" if beauty else ""
    most = entry.number("ModuleOwner/ModuleLimits/Main/Limit")
    modules = entry.names("ModuleOwner/ConstructionOptions", "ModuleGUID")
    yield "Modules", f"up to {shown(most)}: {modules}" if most and modules else modules
    room = entry.number("Warehouse/WarehouseStorage/StorageMax")
    yield "Storage", shown(room) if room else ""
    yield "Upgrades to", entry.name_of(entry.value("Upgradable/NextGUID"))
    recipes = entry.linked("RecipeBuilding/RecipeList")
    yield "Recipes", recipes.names("RecipeList/Recipes", "Recipe") if recipes else ""
    damage, far = entry.number("Attacker/BaseDamage"), entry.number("Attacker/AttackRange")
    yield "Attack", f"{shown(damage)} damage, up to {shown(far)} away" if damage and far else ""
    health = entry.number("Attackable/MaximumHitPoints")
    yield "Hit points", shown(health) if health else ""
    yield "Region", ", ".join(entry.regions())
    yield "DLC", entry.name_of(entry.value("Locked/DLCDependency"))
