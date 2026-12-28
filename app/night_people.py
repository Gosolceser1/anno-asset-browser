"""Which people, animals and carts at a building stay out at night.

PROVEN in each game on its own, with the same result: Anno1800.exe 0x140ed4fb0,
Anno117.exe 0x143c2a420 with 0x142cfc6f0 (analysed copy), once per actor and tick.

* The building says who hides (FeedbackController/NightBehavior): everybody, some by
  lot, or nobody. An actor whose own asset has a setting (DayNightReaction/
  UnitNightBehavior) follows that instead; one that the .fc calls
  IsAlwaysVisibleActor is never asked.
* An actor's lot is the remainder of its memory address by 37, over 37. It is out
  while ``least + (1 - least) * day > lot``: *day* is the clock's (daytime.day_share),
  *least* the part that stays out all night (FeedbackSessionDescription; no shipped
  session gives another one than properties.xml). Where everybody hides, *least* is 0
  and *day* counts double.
* It comes and goes by 15 of 255 a tick; a tick is 100 ms of game time.

An address means nothing outside its run, so each person draws a lot here once and
keeps it while the app runs (model_random.scrambled).

Left out, as nothing in the viewer has them: a volcano or a threat that hides
people (117, +0x1fb of the area) and quests that overrule a building (117, +0x2a).
"""
from __future__ import annotations

import re
from typing import NamedTuple

import day_fade
import engine_runtime
import exe_instructions
import model_random

EXTRA = "annoNight"         # node extra of an actor's models: a Night as a list
_MAX_PARENTS = 16
_CONTROLLER = re.compile(r"<FeedbackController>(.*?)</FeedbackController>", re.S)
_BEHAVIOR = re.compile(r"<NightBehavior>\s*(\w+)")
_OWN = re.compile(r"<UnitNightBehavior>\s*(\w+)")
# The names in the order of the exes' own tables (1800 0x1452d0f30, 0x1452d1df8;
# 117 0x1456530f0): the code tests their numbers.
_HIDE_ALL, _HIDE_SOME = "HideAll", "HideRand"
_FOLLOWS, _AT_NIGHT, _BY_DAY = "Default", "OnlyShowAtNight", "OnlyShowAtDay"
_LEAST = {"1800": "NightPopulationFactorPersons",               # +0x14: 0x142239647
          "117": "NightPopulationFactorPersonsLocalFeedack"}    # +0x18: 0x14291aab0
# imul rax, rdx, parts; the step and what it stops at; the look ahead of one tick.
_WANTED = {
    "1800": {
        "parts": exe_instructions.Instruction(
            "0f57c948c1ea05486bc2??482bc87807", 0x140ED5121, "<10xB5x"),
        "step": exe_instructions.Instruction(
            "418d48??ba????????3bca0fb6c10f42d0", 0x140ED5182, "<3xBxI8x"),
        "tick": exe_instructions.Instruction(
            "488b9b080500004883c3??f30f107424700f1f00", 0x140D55D7C, "<10xB9x")},
    "117": {
        "parts": exe_instructions.Instruction(
            "49f7e0c5f857c048c1ea05486bc2??4c2bc07807", 0x142CFDE07, "<14xB5x"),
        "step": exe_instructions.Instruction(
            "8d46??4080c60f400fb6cebe????????3bc60f47ce", 0x143C2DD12, "<2xB9xI5x"),
        "tick": exe_instructions.Instruction(
            "488b9b080600004883c3??eb03488bdfc5fa10842490000000", 0x143723A28, "<10xB14x")}}
_CACHE = {}


class Numbers(NamedTuple):
    parts: int          # lots are whole numbers of these parts
    seconds: float      # how long a person takes to come or go


class Night(NamedTuple):
    """When one person is out."""
    above: float        # while the day's share is above this,
    inverted: bool      # or while it is not
    seconds: float

    def out(self, day):
        return (day > self.above) != self.inverted


def constants(game, install_root=None):
    """The Numbers of the installed exe, or None (reported once)."""
    if game not in _WANTED:
        return None
    root = engine_runtime.installed_root(game, install_root)
    if (game, root) not in _CACHE:
        found = exe_instructions.read_all(game, _WANTED[game], _not_found(game), root)
        _CACHE[game, root] = found and Numbers(
            found["parts"][0],
            found["step"][1] / found["step"][0] * found["tick"][0] / 1000.0)
    return _CACHE[game, root]


def _not_found(game):
    def report(name, **fields):
        engine_runtime._log("feedback", f"Anno {game} night rule {name} NOT FOUND; all "
                            "people stay out", level="WARN", code="NF-NIGHT-PEOPLE",
                            name=name, **fields)
    return report


class _Entry(NamedTuple):
    """What an asset or a template says itself; "" where it says nothing."""
    template: str
    base: "int | None"
    behavior: str
    own: str


class Table:
    """The night settings of one game, filled in the pass over its assets.xml."""

    tags = ("<NightBehavior>", "<UnitNightBehavior>")       # all that add looks for

    def __init__(self, game):
        self.game = str(game)
        self._assets, self._templates = {}, {}
        self._default = _entry("", None, "")
        self._least = None

    def add(self, guid, template, base, block):
        self._assets[guid] = _entry(template, base, block)

    def add_templates(self, blocks, properties):
        """*blocks*: ``(name, text)`` of templates.xml; *properties*: the text
        of properties.xml."""
        self._templates = {name: _entry(name, None, block) for name, block in blocks}
        self._default = _entry("", None, properties)
        least = re.search(rf"<{_LEAST[self.game]}>\s*([0-9.]+)", properties)
        self._least = float(least.group(1)) if least else None

    def _value(self, guid, name):
        """What the asset, one it inherits from, their template or the default says."""
        template = ""
        for _step in range(_MAX_PARENTS):
            asset = self._assets.get(guid)
            if asset is None:
                break
            if getattr(asset, name):
                return getattr(asset, name)
            template = template or asset.template
            guid = asset.base
        return (getattr(self._templates.get(template), name, "")
                or getattr(self._default, name))

    def night(self, owner, unit, lot):
        """The Night of a person with the asset *unit* at a building with the asset
        *owner* (None: no asset names it, which leaves the default); None for one that
        is always out. *lot*: any number, which stands for its address."""
        numbers = constants(self.game)
        if numbers is None or self._least is None:
            return None
        share = lot % numbers.parts / numbers.parts
        own = self._value(unit, "own")
        if own not in ("", _FOLLOWS):
            return (Night(share / 2.0, own == _AT_NIGHT, numbers.seconds)
                    if own in (_AT_NIGHT, _BY_DAY) else None)
        behavior = self._value(owner, "behavior")
        if behavior == _HIDE_ALL:
            return Night(share / 2.0, False, numbers.seconds)
        if behavior == _HIDE_SOME and share >= self._least:
            return Night((share - self._least) / (1.0 - self._least), False, numbers.seconds)
        return None

    def lot(self, *place):
        """The number of the person at *place*, the same while the app runs."""
        return model_random.scrambled(self.game, "night", *place)


def _entry(template, base, block):
    controller = _CONTROLLER.search(block) if "<NightBehavior>" in block else None
    return _Entry(template, base, _first(_BEHAVIOR, controller.group(1)) if controller else "",
                  _first(_OWN, block) if "<UnitNightBehavior>" in block else "")


def _first(pattern, text):
    found = pattern.search(text)
    return found.group(1) if found else ""


def of_extras(extras):
    """The Night a package node (or an effect's script) carries, or None."""
    stored = extras.get(EXTRA)
    return Night(*stored) if stored else None


class People:
    """The people of a model: *nights* has a Night, or None for always, for each part."""

    def __init__(self, nights):
        self._nights = nights
        self._runs = {night: day_fade.DayRun(night.seconds) for night in {*nights} - {None}}

    def out(self, day):
        """``{Night: 0 to 1}``: how much of them there is to see at the *day*'s share."""
        return {night: run.step(night.out(day)) for night, run in self._runs.items()}

    def gone(self):
        """The Nights of those who cannot be seen now, and so not be heard either."""
        return frozenset(night for night, run in self._runs.items() if run.share == 0.0)

    def note(self, day):
        """What to tell the user about those who are at home; "" while nobody is."""
        out = sum(night is None or night.out(day) for night in self._nights)
        if out == len(self._nights):
            return ""
        who = "all" if not out else "most" if out * 2 < len(self._nights) else "some"
        return f"At night {who} people and animals stay home, as in the game"
