"""The lines Anno 117's assets.xml gives about an object (see asset_facts)."""
from __future__ import annotations

import posixpath
import re

from asset_facts import shown

FILES = ("data/base/config/export/assets.xml",
         "data/base/config/export/templates.xml",
         "data/base/config/export/properties.xml",
         "data/base/config/gui/texts_english.xml")


HOMES = "Residence7/PopulationLevel"       # who lives in a house
HOUSE = re.compile(r"^(.*?)/buildings/.*residences?_tier_?(\d+)_")
PERSON = re.compile(r"^(.*)/units/.*/resident_(tier\d+)_([^/]*)$")


def home(path):
    """The people and the tier that a house's file *path* names, "" without them:
    data/base/graphics/celtic/.../residence_tier02_estate01.cfg."""
    found = HOUSE.search(path)
    return f"{posixpath.basename(found[1])}/tier{found[2]}" if found else ""


def person(path):
    """``(people and tier, the rest of the name)`` of a resident's file:
    .../celtic/units/inhabitants/residents/.../resident_tier02_lean_m_01.cfg."""
    found = PERSON.search(posixpath.splitext(path)[0])
    return (f"{posixpath.basename(found[1])}/{found[2]}", found[3]) if found else ("", path)


def name(entry):
    """Each asset names the line of its text."""
    return entry.text(entry.value("Text/OasisId"))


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
    yield "Residents", entry.name_of(entry.value("Residence7/PopulationLevel"))
    effects = (entry.names("Building/FunctionalEffects", "FunctionalEffect")
               or entry.name_of(entry.value("PublicService/PublicServiceEffect")))
    yield "Effect", effects
    around = entry.number("EffectSource/RadiusDistance")
    along = entry.number("EffectSource/StreetDistance")
    if effects and around and along:
        yield "Reach", f"{shown(around)} around it, {shown(along)} along streets"
    most = entry.number("ModuleOwner/ModuleLimits/Main/Limit")
    modules = entry.names("ModuleOwner/ConstructionOptions", "ModuleGUID")
    yield "Modules", f"up to {shown(most)}: {modules}" if most and modules else modules
    water = entry.number("AqueductConsumer/AqueductConsumedWaterSupply")
    yield "Aqueduct water", shown(water) if water else ""
    room = entry.number("Warehouse/WarehouseStorage/StorageMax")
    yield "Storage", shown(room) if room else ""
    health = entry.number("Health/BaseHealth")
    yield "Hit points", shown(health) if health else ""
    yield "Region", ", ".join(entry.regions())
