"""Writes down every picture of a viewer, and marks what goes wrong in it.

A line of trace.jsonl for each picture: time, effect, phase, camera, light, dust, shadows, guns,
memory. A mark for a FREEZE (with where Python was), a JUMP in brightness (with the pictures
before and after it), a CHANGE of the light, an ERROR of Python or of OpenGL,
and for each thing that the graphics DRIVER says (driver_log).
"""
from __future__ import annotations

import collections
import json
import math
import os
import queue
import sys
import threading
import time
import traceback

from PIL import Image, ImageChops, ImageStat

import driver_log
import screen_times
import small_look
import window
from others import Others

NAMES = {"FREEZE": "froze", "JUMP": "brightness jumped", "CHANGE": "light changed",
         "ERROR": "ERROR", "DRIVER": "driver"}

FREEZE = 0.050          # seconds for one picture
JUMP = 2.5              # of 255, between two pictures that follow each other
LOOKS = 0.10            # seconds between two pictures that are looked at; 0: every one


class Sampler(threading.Thread):
    """Notes where the main thread is while a picture takes too long."""

    def __init__(self):
        super().__init__(name="tracing", daemon=True)
        self.main, self.since, self.found, self.stop = threading.get_ident(), None, [], False

    def run(self):
        while not self.stop:
            time.sleep(0.008)
            since = self.since
            if since is not None and time.perf_counter() - since > FREEZE:
                frame = sys._current_frames().get(self.main)
                if frame is not None:
                    self.found.append(" < ".join(
                        f"{os.path.basename(one.filename)}:{one.lineno} {one.name}"
                        for one in reversed(traceback.extract_stack(frame)[-6:])))
                    del self.found[:-400]


def watch(app, viewer, game, model, what, folder, looks=True, panel=True):
    """All there is for a test, in one call: the strip with the *game* ("1800" or "117"), the
    panel of numbers, and the Recorder that writes to *folder*, which is given back. Its
    ``stop()`` takes all away again and gives the lines that sum it up. *looks* False: no picture
    is looked at, *panel* False: no numbers; both cost time where the speed is measured."""
    banner = window.show(app, f"Anno {game}", model, what)
    found = Recorder(app, viewer, folder, looks, window.Panel(app, folder) if panel else None)
    found.effect, found.banner = what, banner
    return found


class Recorder:
    """Of the MeshViewer *viewer* of *app*. ``looks`` False: numbers alone, for speed."""

    def __init__(self, app, viewer, folder, looks=True, panel=None):
        os.makedirs(folder, exist_ok=True)
        self.app, self.viewer, self.folder, self.looks = app, viewer, folder, looks
        self.panel, self.marks, self.rows, self.kept = panel, [], [], []
        self.effect, self._light, self._seen = "", None, 0.0
        self.banner, self._load, self._loads, self._card = None, None, 0.0, "-"
        self._file = open(os.path.join(folder, "trace.jsonl"), "w", encoding="utf-8")
        self._others, self._beside = Others(), "-"
        self._start = self._last = time.perf_counter()
        self._driver = driver_log.DriverLog(viewer._gl.gl)
        self._sampler, self._render = Sampler(), viewer._gl.render
        self._sampler.start()
        self._small, self._tray = small_look.SmallLooks(viewer._gl), queue.Queue()
        self._screen = screen_times.ScreenTimes(viewer.canvas.winfo_id())
        self._desk = threading.Thread(target=self._write, daemon=True)
        self._desk.start()
        viewer._gl.render = self._picture
        self._hook, self._tk_hook = sys.excepthook, app.report_callback_exception
        sys.excepthook = app.report_callback_exception = self._error

    # -- what is so in this picture ------------------------------------------------
    def state(self):
        viewer = self.viewer
        tool, shown = viewer.exploded, viewer.explosion
        flight = getattr(shown, "flight", None)
        home = flight.gone_home(shown.flown) if hasattr(flight, "gone_home") else 0.0
        phase = "rebuilding" if home else "effect" if flight else (
            "hologram" if getattr(tool.shows, "scan", None) is not None else "still")
        renderer, dust = viewer._gl, tool.dust
        light, lies = renderer.__dict__.get("_stands_in"), dust.lies_now()
        guns = getattr(getattr(tool.shows, "guns", None), "lies", None)
        inside = renderer.__dict__
        return {
            "effect": self.effect, "phase": phase,
            "flown": round(shown.flown, 3) if flight else None,
            "left": round(flight.seconds - shown.flown, 3) if flight else None,
            "yaw": round(viewer.yaw, 3), "pitch": round(viewer.pitch, 3),
            "zoom": round(viewer.zoom, 4), "pan": [round(one, 1) for one in viewer.pan],
            "game_light": bool(inside.get("game_lighting")),
            "sun": [round(one, 3) for one in light.colour] if light else None,
            "occlusion": bool(inside.get("_occlusion_tex")),
            "contact": bool(inside.get("_contact_tex")), "shadow": bool(inside.get("_sun_map")),
            "puffs": len(dust.puffs), "chips": len(dust.chips),
            "lying_dust": round(lies.dust[-1], 4) if lies else 0.0,
            "marks_on_ground": len(lies.marks) if lies else 0,
            "guns": round(guns.shown, 2) if guns else 0.0}

    # -- each picture --------------------------------------------------------------
    def _picture(self, *args, **kwargs):
        begun = self._sampler.since = time.perf_counter()
        given = self._render(*args, **kwargs)
        now = self._sampler.since = time.perf_counter()
        row = {"n": len(self.rows), "t": round(now - self._start, 4),
               "between_ms": round(1e3 * (now - self._last), 2),
               "draw_ms": round(1e3 * (now - begun), 2), **self.state()}
        self._last = now
        self._screen.gave(now)
        if row["draw_ms"] > 1e3 * FREEZE:
            self._mark("FREEZE", row, where=_most(self._sampler.found), ms=row["draw_ms"])
        elif row["between_ms"] > 1.2e3 * FREEZE and row["phase"] != "still":
            self._mark("FREEZE", row, where=_most(self._sampler.found), ms=row["between_ms"],
                       between_pictures=True)
        self._sampler.found.clear()
        light = {name: row[name] for name in ("game_light", "sun", "occlusion", "contact",
                                              "shadow")}
        if self._light not in (None, light):
            self._mark("CHANGE", row, before=self._light, after=light)
        self._light = light
        failed = self._gl_error()
        if failed:
            self._mark("ERROR", row, opengl=hex(failed))
        for kind, level, words in self._driver.take():
            self._mark("DRIVER", row, kind=kind, level=level, words=words)
        there = self._small.fetch()
        if there is not None:
            self._tray.put(there)
        asked = self.looks and now - self._seen >= LOOKS
        if asked:
            self._small.ask(row)
            self._seen = now
        self.rows.append(row)
        self._tray.put((row, asked))
        row["watching_ms"] = round(1e3 * (time.perf_counter() - now), 2)
        if self.panel is not None:
            self._tell(row)
        return given

    def _gl_error(self):
        ask = getattr(self.viewer._gl.gl, "glGetError", None)
        return ask() if ask else 0

    def _write(self):
        """Beside the drawing: (row, whether its small copy is still to come) and (row, copy)
        from the tray. A row is written when all is known of it; None ends it."""
        waiting = collections.deque()
        while True:
            thing = self._tray.get()
            if thing is not None and not isinstance(thing[1], bool):
                self._look(thing[0], small_look.picture(thing[1]))
                for one in waiting:
                    one[1] = one[1] and one[0] is not thing[0]
            elif thing is not None:
                waiting.append(list(thing))
            while waiting and (thing is None or not waiting[0][1]):
                self._file.write(json.dumps(waiting.popleft()[0]) + "\n")
            if thing is None:
                return

    def _look(self, row, small):
        row["mean"] = [round(one, 2) for one in ImageStat.Stat(small).mean]
        self.kept.append((row, small))
        del self.kept[:-40]
        if len(self.kept) > 1:
            before, (_row, other) = self.kept[-2][0], self.kept[-2]
            step = sum(row["mean"]) / 3.0 - sum(before["mean"]) / 3.0
            if abs(step) > JUMP:
                name = self._mark("JUMP", row, mean=[before["mean"], row["mean"]],
                                  phases=[before["phase"], row["phase"]])
                sheet = Image.new("RGB", (1920, 1080))
                seen = ImageChops.difference(other, small).point(lambda one: min(255, one * 4))
                for number, image in enumerate((other, small, seen)):
                    sheet.paste(image, (number % 2 * 960, number // 2 * 540))
                sheet.save(os.path.join(self.folder, f"{name}.png"))

    def _tell(self, row):
        panel, now = self.panel, time.perf_counter()
        if self._load is None:
            import card_load
            self._load, self._loads = card_load.CardLoad(), now
        elif now - self._loads > 1.0:
            share = (self._load.shares() or {}).get("3D")
            busy = "" if share is None else f"{share:.0%} busy"
            self._card = ", ".join(filter(None, (busy, self._screen.card))) or "-"
            self._loads, self._beside = now, f"{self._others.now():.0%} of the processor"
        count = {what: sum(mark["what"] == what for mark in self.marks) for what in NAMES}
        panel.errors = count["ERROR"]
        panel.jumps = [mark for mark in self.marks if mark["what"] == "JUMP"]
        last = [mark for mark in self.marks if mark["what"] != "DRIVER"][-1:]
        panel.frame(
            row["between_ms"], self._screen.seen, self._screen.why, phase=row["phase"],
            others=self._beside,
            left="-" if row["left"] is None else f"{row['left']:.1f} s",
            drawing=f"{row['draw_ms']:.1f} ms of it", card=self._card,
            camera=f"{math.degrees(row['yaw']) % 360:.0f} round, "
                   f"{math.degrees(row['pitch']):.0f} up, zoom {row['zoom']:.2f}",
            light="game" if row["game_light"] else "STUDIO",
            shadows=", ".join(name for name in ("shadow", "occlusion", "contact") if row[name])
                    or "NONE",
            dust=f"{row['lying_dust']:.2f} lies, {row['puffs']} clouds, {row['chips']} bits",
            freezes=count["FREEZE"], changes=count["CHANGE"], driver=f"{count['DRIVER']} said",
            last=" ".join(f"{NAMES[one['what']]} at {one['t']:.1f} s" for one in last) or "nothing")

    # -- marks ---------------------------------------------------------------------
    def _mark(self, what, row, **more):
        name = f"{what.lower()}_{len(self.marks):03d}"
        self.marks.append({"what": what, "name": name, "t": row["t"], "n": row["n"],
                           "phase": row["phase"], "flown": row["flown"], **more})
        return name

    def _error(self, *error):
        self.marks.append({"what": "ERROR", "name": "error", "t": round(
            time.perf_counter() - self._start, 3), "python": "".join(
                traceback.format_exception(*error))[-2500:]})

    def broken(self):
        """Whether Python failed and no picture has come for some seconds."""
        return (any("python" in mark for mark in self.marks)
                and time.perf_counter() - self._last > 4.0)

    def stop(self):
        """Take the strip and the panel away too; see ``close``."""
        said = self.close()
        for one in (self.banner, self.panel):
            if one is not None:
                one.gone()
        return said

    def close(self):
        """Put all back; the lines that sum it up."""
        self.viewer._gl.render, sys.excepthook = self._render, self._hook
        self.app.report_callback_exception, self._sampler.stop = self._tk_hook, True
        self._tray.put(None)
        self._desk.join()
        self._file.close()
        self.marks.sort(key=lambda mark: mark["t"])
        with open(os.path.join(self.folder, "marks.json"), "w", encoding="utf-8") as file:
            json.dump(self.marks, file, indent=1)
        shown = self._screen.close(self.folder)
        times = sorted(row["between_ms"] for row in self.rows[2:]) or [0.0]
        watching = sorted(row["watching_ms"] for row in self.rows) or [0.0]
        said = [f"{len(self.rows)} pictures, middle {times[len(times) // 2]:.1f} ms, "
                f"slowest {times[-1]:.0f} ms, {window._memory():.1f} GB, driver log "
                f"{'on' if self._driver.works else 'NOT THERE'}; the watching itself took "
                f"{watching[len(watching) // 2]:.1f} ms, at most {watching[-1]:.0f}", self._others.told(), *shown]
        for mark in self.marks:
            said.append("  " + " ".join(f"{name}={value}" for name, value in mark.items()
                                        if name != "name")[:1200])
        return said


def _most(stacks):
    """The three places that were found most often, each with its share."""
    return " | ".join(f"{count / len(stacks):.0%} {stack}" for stack, count in
                      collections.Counter(stacks).most_common(3))
