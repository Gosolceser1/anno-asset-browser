"""Who the people in the streets are, and whose house a house is, as the game's own
data has it.

A walker's files only say "residence_tier03_large_m". But assets.xml has the houses:
each names its CFG and the population that lives in it, and that has the name the
player reads: Artisans. The files of the houses and those of the people name the
tier the same way; which way is each game's own (asset_facts_117, _1800: ``HOMES``,
``home`` and ``person``).

Out of which houses the walkers come (SpawnBuildings) does not tell who they are:
artisans also come out of the engineers' houses.
"""
from __future__ import annotations

import posixpath
import re

import part_titles

CFG = re.compile(rb">\s*([^<>]+\.cfg)\s*<", re.IGNORECASE)
WHERE = "/inhabitants/"         # the folders of the people, in both games
HOUSES = "/buildings/"
BUILDS = {"lean", "muscular", "plus", "large", "small", "normal", "child"}
# What the files of all houses have in their names, whatever part they are.
OF_A_HOUSE = re.compile(r"(roman|celtic|egypt|residences?|res|colony|hacienda|tier|estate|skin"
                        r"|house|building[a-z]?|tier\d+|t\d+)", re.IGNORECASE)
SEX = {"m": "male", "f": "female"}      # as the games' own assets write it out


def of(reader, rules):
    """``((tier, population name, name of their house), ...)`` from an
    asset_facts.Reader. A tier whose houses do not agree on who lives there has no
    name; a house has the shortest of theirs: "Engineer Residence", and not
    "Engineer Skyscraper: Level 1"."""
    found, houses = {}, {}
    for guid in reader.having(f"<{posixpath.basename(rules.HOMES)}>".encode()):
        lives = reader.name_of(reader.entry(guid).value(rules.HOMES))
        for path in CFG.findall(reader.text_of(guid)) if lives else ():
            tier = rules.home(_plain(path.decode("utf-8", "replace")))
            if tier:
                found.setdefault(tier, set()).add(lives)
                houses.setdefault(tier, set()).add(reader.name_of(guid) or "")
    return tuple((tier, *names, min(filter(None, houses[tier]), key=len, default=""))
                 for tier, names in sorted(found.items()) if len(names) == 1)


def _plain(path):
    return path.strip().replace("\\", "/").lower()


class People:
    """Names the people of one game: *known* is what ``of`` found."""

    def __init__(self, known, rules):
        self._known = {tier: who for tier, who, _house in known}
        self._houses = {tier: house for tier, _who, house in known}
        self._rules = rules

    def house(self, path):
        """What a part of a house in the model file *path* is called: "Artista
        Residence", or "roof double" for more than its walls; "" when it is none."""
        path = _plain(path)
        name = self._houses.get(self._rules.home(path), "") if HOUSES in path else ""
        said = part_titles.words(posixpath.splitext(posixpath.basename(path))[0]).split()
        return name and (" ".join(word for word in said if not (
            OF_A_HOUSE.fullmatch(word) or word.replace("_", "").isdecimal())) or name)

    def title(self, path):
        """"Artisans, male, large with cane" for the model or CFG file *path* of a
        person, "" when it is none."""
        path = _plain(path)
        if WHERE not in path:
            return ""
        stem = posixpath.splitext(posixpath.basename(path))[0]
        tier, rest = self._rules.person(path)
        who = self._known.get(tier, "")
        said = part_titles.words(rest if who else stem).split()
        if not who and len(said) > 1 and said[-1] == "tier":    # "tourism_normal_f_tier07"
            said.pop()
        # "m_resident_buy_basket" is a thing that a man holds: only who has a name,
        # or is named "tourism_normal_f", is a person.
        sex = next((word for word in (said if who else said[-1:]) if word in SEX), "")
        said = " ".join(word for word in said if word != sex and not word.isdecimal())
        if not who:             # "tourism normal" is one of the tourism
            who, _space, build = said.rpartition(" ")
            if not (sex and who and build in BUILDS):
                return said if sex else ""      # basket_f is the basket of a woman
            return f"{who}, {SEX[sex]}, {build}"
        parts = who, SEX.get(sex, ""), said
        return ", ".join(filter(None, parts))
