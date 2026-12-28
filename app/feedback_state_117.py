"""Which feedback state an Anno 117 object normally shows, from its asset.

Decision 0x143724df0, plan 0x143725930 (installed Anno117.exe; the analysed
copy has them 0x3880 lower). Unlike Anno 1800, every
object counts as working unless the program finds a reason against it: a race
track outside a race and a music hall whose music player is off show their
DefaultFeedbackSequence. An .fc that does not list Work keeps the default
(gate 0x143724d80). That a factory produces, a shipyard has an order
and a repair crane (0x143725217) has a ship is the viewer's assumption.
"""
from __future__ import annotations

import re
from dataclasses import dataclass

import feedback_actors

_MAX_PARENTS = 16
_CONTROLLER = re.compile(r"<FeedbackController>(.*?)</FeedbackController>", re.S)
_DEFAULT = re.compile(r"<DefaultFeedbackSequence>\s*(\w+)")
_PAUSE = re.compile(r"<PauseMeshSequence>\s*(\w+)")
_GUI_TYPE = re.compile(r"<GUIType>\s*(\w+)")
_CONFIG = re.compile(r"<GlobalConfig>.*</GlobalConfig>", re.S)
_EVENTS = "<SequenceEvents>"


@dataclass(frozen=True)
class _Entry:
    """What an asset or a template says itself; "" where it says nothing."""
    template: str
    base: "int | None"
    default: str
    pause: str
    gui_type: str
    properties: frozenset


class StateTable:
    """Filled asset by asset in the pass over assets.xml, then asked.

    *names*: feedback_constants_117.constants(), or None when NOT FOUND.
    """

    def __init__(self, names):
        self.names = names
        self.assets, self.templates = {}, {}
        self.default = ""
        self.config = ""            # the GlobalConfig with the SequenceEvents
        wanted = ([names.race_track, names.monument_event, names.movement_feedback]
                  if names else [])
        # All that add looks for: an asset without any of them says nothing.
        self.tags = ("<FeedbackController>", "<GUIType>", _EVENTS,
                     *(f"<{name}" for name in wanted))
        self._properties = re.compile(r"<(" + "|".join(wanted) + r")\s*/?>")

    def _entry(self, template, base, block):
        controller = _CONTROLLER.search(block)
        fields = controller.group(1) if controller else ""
        found = frozenset(self._properties.findall(block)) if self.names else frozenset()
        return _Entry(template, base, _first(_DEFAULT, fields), _first(_PAUSE, fields),
                      _first(_GUI_TYPE, block), found)

    def add(self, guid, template, base, block):
        self.assets[guid] = self._entry(template, base, block)
        config = _CONFIG.search(block) if _EVENTS in block else None
        if config and _EVENTS in config.group(0):
            self.config = config.group(0)

    def add_templates(self, blocks, properties):
        """*blocks*: ``(name, text)`` of templates.xml; *properties*: the text
        of properties.xml."""
        for name, block in blocks:
            self.templates[name] = self._entry(name, None, block)
        self.default = _first(_DEFAULT, properties)

    def _chain(self, guid):
        """The asset, the assets it inherits from and their template."""
        template = ""
        for _step in range(_MAX_PARENTS):
            asset = self.assets.get(guid)
            if asset is None:
                break
            yield asset
            template = template or asset.template
            guid = asset.base
        if template in self.templates:
            yield self.templates[template]

    def _value(self, guid, name):
        return next((value for entry in self._chain(guid) if (value := getattr(entry, name))), "")

    def has(self, guid, name):
        """Does the object have the property *name*?"""
        return any(name in entry.properties for entry in self._chain(guid))

    def _default_state(self, guid):
        name = self._value(guid, "default") or self.default
        names = feedback_actors.SEQUENCE_TYPES
        return names.index(name) if name in names else feedback_actors.DEFAULT

    def _planned(self, guid):
        names = self.names
        if self._value(guid, "pause") == "1":
            return self._default_state(guid)        # only its own model changes
        if self.has(guid, names.race_track):
            return self._default_state(guid)
        if self.has(guid, names.monument_event):
            return feedback_actors.WORK
        if self._value(guid, "gui_type") == names.music_hall:
            return self._default_state(guid)
        return feedback_actors.WORK

    def state(self, guids, valid, accepted):
        """The state an object with one of the assets *guids* shows, as far
        as its .fc's ValidSequenceIDs *valid* allow; the bits of *accepted*
        are the states that need no permission."""
        def allowed(state):
            return accepted >> state & 1 or state in valid

        wanted = [self._planned(guid) for guid in guids] or [feedback_actors.WORK]
        wanted += [self._default_state(guid) for guid in guids]
        shown = [state for state in wanted if state != feedback_actors.DEFAULT and allowed(state)]
        return shown[0] if shown else feedback_actors.DEFAULT


def _first(pattern, text):
    found = pattern.search(text)
    return found.group(1) if found else ""
