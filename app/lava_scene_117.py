"""Which lava rivers a model shows, and when their lava runs (Anno 117).

Two assets have them: a volcano (VolcanoEruptionManagerBalancing's VolcanoAsset),
which shows the rivers of its own island where they lie around it, and a River
asset, whose rivers are all there is to see of it.

When the lava runs follows the data of the volcano's phase that plays the shown
sequence: LavaConfig with FadesInLava starts it FadeStartTime into the phase
(INFERRED: the code that fills cLavaTimer is not decoded; its comment in
constants.fxh says "Timer since lava start/stop in seconds. Negative if
stopped"). Under any other sequence it has long stopped, and only the rivers
marked as lasting show, by the shader's own rule. A River asset has no phase:
the viewer shows its lava as it is once all of it has flowed out.
"""
from __future__ import annotations

import lava_numbers_117
import lava_rivers_117
from gl_lava_117 import LavaScene

NOTE = "lava rivers of the volcano's island, as after they have flowed out"
_LONG_AGO = -1.0e6      # seconds: stopped so long that nothing of it is left


class Finder:
    """Finds the scenes of one loaded game; islands and numbers are read once."""

    def __init__(self, islands, read_bytes, read_text, tables):
        self._paths, self._read_bytes, self._read_text = islands, read_bytes, read_text
        self._tables = tables
        self._islands = None
        self._numbers = None

    def scene(self, guids, sequence_name, log):
        """The LavaScene for the asset *guids* a CFG belongs to, or None (logged)."""
        flags = lava_rivers_117.read_flags(self._read_text)
        if flags is None:
            log("flowing lava not drawn", level="WARN", reason="river flags NOT FOUND")
            return None
        if self._numbers is None:
            self._numbers = lava_numbers_117.load(self._read_text, log)
        if self._numbers is None:
            return None             # reported
        if self._islands is None:
            self._islands = tuple(lava_rivers_117.find_islands(
                self._paths, self._read_bytes, self._tables.rivers, self._tables.volcanoes,
                flags))
            for island in self._islands:
                log("island with lava rivers", island=island.path, rivers=len(island.rivers))
        volcanoes = guids & self._tables.volcanoes
        for island in self._islands:
            place = next((island.places[guid] for guid in volcanoes if guid in island.places),
                         None)
            if place is not None:
                return self._around(island, place, sequence_name, flags, log)
        if volcanoes or not self._islands:
            log("flowing lava not drawn", level="WARN", reason="no island has its lava rivers")
            return None
        island = self._islands[0]
        reach = max(lava_rivers_117.length(river) + river.offset for river in island.rivers)
        # Twice the time the last front needs: all of it has long arrived.
        started = 2.0 * reach / self._numbers.fields["cLavaSpreadSpeed"]
        longest = max(island.rivers, key=lava_rivers_117.length)
        # The asset's splash plays at the scene's zero: on the lava, near the sea.
        shore = min((place for place, _width, _speeds in longest.points[1:-1]),
                    key=lambda place: place[1], default=longest.points[0][0])
        log("lava rivers shown", island=island.path, rivers=len(island.rivers),
            reason="a River asset")
        return self._made(island, flags, shore, started)

    def _around(self, island, place, sequence_name, flags, log):
        origin, turned = place
        if any(turned[:3]):
            log("flowing lava not drawn", level="WARN", reason="its volcano stands turned",
                orientation=turned)
            return None
        _guid, phase = self._tables.playing(sequence_name) or (0, None)
        runs = phase is not None and phase.lava is not None
        started = phase.start - phase.lava if runs else _LONG_AGO
        log("lava rivers shown", island=island.path, rivers=len(island.rivers),
            sequence=sequence_name, phase=phase.name if phase else "",
            lava_seconds=started if runs else "not running: lasting rivers only")
        return self._made(island, flags, origin, started)

    def _made(self, island, flags, origin, started):
        return LavaScene(island.rivers, island.terrain, flags, self._numbers, origin,
                         started, self._read_text)


def box(scene):
    """``{"center", "extent"}`` around the rivers of *scene*."""
    places = [(scene.origin[0] - place[0], place[1] - scene.origin[1],
               place[2] - scene.origin[2])
              for river in scene.rivers for place, _width, _speeds in river.points]
    lows, highs = ([limit(axis) for axis in zip(*places)] for limit in (min, max))
    return {"center": [(low + high) / 2.0 for low, high in zip(lows, highs)],
            "extent": [(high - low) / 2.0 for low, high in zip(lows, highs)]}
