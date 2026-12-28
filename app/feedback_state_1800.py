"""Which feedback state an Anno 1800 object normally shows, from its asset.

The engine (0x140d57080) asks for the Work loops while an object works and
for its asset's DefaultFeedbackSequence otherwise. What can work: a building
with one of the properties 0x140c0fe70 and 0x140d56ba1 look at, its modules
(0x14108b430) and the work area of a mine or river building (0x140c1dce0,
0x14026c1f0, 0x140d57260). That it does work right now (a factory produces, a
shipyard has a ship in its queue) is the viewer's assumption. The asset may
also force one actor (FeedbackController/DefaultActorVariation).
"""
from __future__ import annotations

import re
from dataclasses import dataclass

import feedback_actors

# The properties with a productivity (0x140c0fe70), and the two asked for by
# themselves (0x140d569a0). Names typed here: the exe tests their numbers and
# the table from number to name is not decoded yet.
_WORKING = ("Factory7", "Powerplant", "Monument", "HeatProvider", "BuffFactory",
            "Shipyard", "WorkforceConnector")
_MAX_PARENTS = 16

_CONTROLLER = re.compile(r"<FeedbackController>(.*?)</FeedbackController>", re.S)
_OWNER = re.compile(r"<ModuleOwner>(.*?)</ModuleOwner>", re.S)
_SLOT = re.compile(r"<Slot>(.*?)</Slot>", re.S)
_WORK_AREA = re.compile(r"<WorkArea>\s*(\d+)")
_MODULE = re.compile(r"<(?:ModuleGUID|AdditionalModule|Module)>\s*(\d+)")
_DEFAULT = re.compile(r"<DefaultFeedbackSequence>\s*(\w+)")
_FORCED = re.compile(r"<DefaultActorVariation>\s*(\d+)")


@dataclass(frozen=True)
class _Asset:
    template: str
    base: "int | None"
    default: str
    forced: int
    modules: tuple
    work_area: int


class StateTable:
    """Filled asset by asset in the pass over assets.xml, then asked."""

    tags = ("<FeedbackController>", "<ModuleOwner>", "<Slot>")     # all that add looks for

    def __init__(self):
        self.assets = {}
        self.working_templates = set()
        self.template_defaults = {}
        self.default = ""
        self._modules = None

    def add(self, guid, template, base, block):
        controller = _CONTROLLER.search(block)
        fields = controller.group(1) if controller else ""
        owner = _OWNER.search(block)
        slot = _SLOT.search(block)
        self.assets[guid] = _Asset(
            template, base, _first(_DEFAULT, fields), int(_first(_FORCED, fields) or 0),
            tuple(int(value) for value in _MODULE.findall(owner.group(1))) if owner else (),
            int(_first(_WORK_AREA, slot.group(1)) or 0) if slot else 0)

    def add_templates(self, blocks, properties):
        """*blocks*: ``(name, text)`` of templates.xml; *properties*: the text
        of properties.xml."""
        works = re.compile("<(?:" + "|".join(_WORKING) + r")(?:\s*/)?>")
        for name, block in blocks:
            if works.search(block):
                self.working_templates.add(name)
            self.template_defaults[name] = _first(_DEFAULT, block)
        self.default = _first(_DEFAULT, properties)

    def _chain(self, guid):
        """The asset and the assets it inherits from, nearest first."""
        for _step in range(_MAX_PARENTS):
            asset = self.assets.get(guid)
            if asset is None:
                return
            yield asset
            guid = asset.base

    def _inherited(self, guid, name):
        return next((value for asset in self._chain(guid) if (value := getattr(asset, name))),
                    None)

    def _works_itself(self, guid):
        return self._inherited(guid, "template") in self.working_templates

    def _default_state(self, guid):
        name = (self._inherited(guid, "default")
                or self.template_defaults.get(self._inherited(guid, "template"))
                or self.default)
        names = feedback_actors.SEQUENCE_TYPES
        return names.index(name) if name in names else feedback_actors.DEFAULT

    def _owned(self):
        """Modules and work areas of an owner that shows Work."""
        if self._modules is None:
            self._modules = {
                module for guid in self.assets
                for module in (*(self._inherited(guid, "modules") or ()),
                               self._inherited(guid, "work_area"))
                if self._works_itself(guid) or self._default_state(guid) == feedback_actors.WORK}
        return self._modules

    def state(self, guids, valid, accepted):
        """The state an object with one of the assets *guids* shows, as far
        as its .fc's ValidSequenceIDs *valid* allow; the bits of *accepted*
        are the states that need no permission."""
        for guid in guids:
            if self._works_itself(guid) or guid in self._owned():
                wanted = feedback_actors.WORK
            else:
                wanted = self._default_state(guid)
            if wanted != feedback_actors.DEFAULT and (
                    accepted >> wanted & 1 or wanted in valid):
                return wanted
        return feedback_actors.DEFAULT

    def forced_actor(self, guids):
        """DefaultActorVariation of the first asset that has one, else 0."""
        return next((forced for guid in guids
                     if (forced := self._inherited(guid, "forced"))), 0)


def _first(pattern, text):
    found = pattern.search(text)
    return found.group(1) if found else ""
