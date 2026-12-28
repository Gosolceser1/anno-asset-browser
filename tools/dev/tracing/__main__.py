"""python -m tools.dev.tracing <117|1800> <model> "<effect>" [more effects]

Opens the real program on the main screen, plays the effects of the Show menu, and records each
picture (recorder.py). It has the whole screen, or a quarter while other tests run (places.py).
--speed: numbers alone, no panel, no pictures looked at, and no other test beside it.
--app <folder>: another copy of app/. --out <folder>: default reports/tracing/<game>_<model>.
--sheet <seconds>: also a sheet of pictures so many seconds apart. --limit <seconds> for each.
"""
from __future__ import annotations

import argparse
import ctypes
import os
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
ROOT = HERE.parents[2]
PLACE = "1700x1100+60+60"       # before it is full screen


def pump(app, seconds):
    app.after(max(1, int(seconds * 1000)), app.quit)
    app.mainloop()


def open_program(game, folder, alone=False):
    """The App with all files of the *game* at its own place on the screen (places.py; *alone*:
    no other test beside it), without taking the keyboard away."""
    ctypes.windll.shcore.SetProcessDpiAwareness(1)
    import places
    place = places.take(alone)
    sys.setswitchinterval(0.0005)
    os.environ["ANNO_RDA_LOG_DIR"] = str(folder)
    sys.dont_write_bytecode = True
    import anno_rda_extract as core
    import anno_rda_gui
    import window
    anno_rda_gui.save_settings = lambda *_a, **_k: None
    # Its window opens on the main screen: moved there later it stood across both.
    saved = anno_rda_gui.load_settings
    anno_rda_gui.load_settings = lambda *a, **k: {
        **(saved(*a, **k) or {}), "geometry": PLACE, "zoomed": False}
    front = ctypes.windll.user32.GetForegroundWindow()
    app = anno_rda_gui.App(hidden=True)
    app.game = game
    install = core.Install.detect(game, None)
    app.install_path = install.root
    refs, readers = core.load_order(install, "index", lambda _m: None), {}

    def load(ref):
        reader = readers.setdefault(ref.name, core.Reader(path=ref.path, name=ref.name))
        return core.parse_rda(reader, ref.name)
    winner = core.merged_view(refs, load)[0]
    app.browser._scan_done(readers, winner, refs)
    pump(app, 2)
    app.attributes("-alpha", 0.0)
    app.geometry(PLACE)
    app.deiconify()
    place.fit(app)
    app.test_place = place      # as long as the app is there
    pump(app, 0.8)
    app.attributes("-alpha", 1.0)
    app._opening = False
    window.say_game(app, game)
    pump(app, 0.5)
    ctypes.windll.user32.SetForegroundWindow(front)
    print(f"window {app.winfo_width()}x{app.winfo_height()}+{app.winfo_rootx()}"
          f"+{app.winfo_rooty()}, main screen {app.winfo_screenwidth()}x"
          f"{app.winfo_screenheight()}", flush=True)
    return app


def open_model(app, name, whole):
    """The viewer of the CFG *name*; of a large one, *whole* seconds at most for all of it."""
    browser = app.browser
    found = [path for path in browser.entries
             if path.endswith(".cfg") and name in path.rsplit("/", 1)[-1]]
    path = min(found, key=lambda one: (not one.endswith(f"/{name}.cfg"), len(one)))
    browser.preview_token += 1
    browser.current_cfg_path, browser.mesh_viewer = path, None
    browser._load_cfg(browser.preview_token, path, *browser.entries[path])
    begun = time.time()
    while browser.mesh_viewer is None and time.time() - begun < 90:
        pump(app, 0.02)
    begun = time.time()
    while (getattr(browser.mesh_viewer.model, "first_stage", False) is True
           and time.time() - begun < whole):
        pump(app, 0.2)
    if not app.full_view:
        app.toggle_full_view()
        app.test_place.fit(app)     # that made it full screen
        pump(app, 1.5)
    return browser.mesh_viewer


def take_apart(app, viewer):
    """Switch the tool for pieces on and wait until the model is whole and at rest."""
    tool = viewer.exploded
    viewer.show_exploded.set(True)
    tool.shown()
    begun = time.time()
    while viewer.explosion is None and time.time() - begun < 90:
        pump(app, 0.05)
    pump(app, 2)
    begun = time.time()
    while time.time() - begun < 30 and (viewer.explosion.amount or viewer.explosion.target):
        if viewer.explosion.target and time.time() - begun > 6:
            tool.put_together()
        pump(app, 0.05)
    return tool


def sheet_of(pictures, path):
    from PIL import Image, ImageDraw
    if not pictures:
        return
    sheet = Image.new("RGB", (1920, 540 * ((len(pictures) + 1) // 2)))
    for number, (row, image) in enumerate(pictures):
        ImageDraw.Draw(image).text((6, 4), f"{row['t']:.1f} s {row['phase']} left {row['left']}",
                                   fill="yellow")
        sheet.paste(image, (number % 2 * 960, number // 2 * 540))
    sheet.save(path)


def play(app, tool, recorder, name, banner, apart, limit):
    """One effect from its order to two seconds after its end. The pictures for a sheet."""
    recorder.effect, taken, last = name, [], -1e9
    flew, done, begun = False, None, time.time()
    tool.shows.fly(name)
    while time.time() - begun < limit and (done is None or time.time() - done < 2.0):
        pump(app, 0.02)
        flight = recorder.viewer.explosion.flight
        flew = flew or flight is not None
        if flew and flight is None and done is None:
            done = time.time()
        if recorder.broken():
            print("the drawing stopped after an error", flush=True)
            break
        if banner is not None and recorder.rows:
            banner.say(recorder.rows[-1]["phase"])
            banner.at(recorder.viewer.explosion.flown / flight.seconds if flight else float(flew))
        if apart and recorder.kept and time.time() - last >= apart:
            row, image = recorder.kept[-1]
            taken.append((row, image.copy()))
            last = time.time()
    return taken


def main():
    asked = argparse.ArgumentParser(description=__doc__)
    asked.add_argument("game", choices=("117", "1800"))
    asked.add_argument("model")
    asked.add_argument("effects", nargs="+")
    asked.add_argument("--app", default=str(ROOT / "app"))
    asked.add_argument("--out")
    asked.add_argument("--speed", action="store_true")
    asked.add_argument("--sheet", type=float, default=0.0)
    asked.add_argument("--limit", type=float, default=90.0)
    asked.add_argument("--whole", type=float, default=60.0)
    given = asked.parse_args()
    sys.path.insert(1, given.app)
    out = Path(given.out or ROOT / "reports" / "tracing" / f"{given.game}_{given.model}").resolve()
    out.mkdir(parents=True, exist_ok=True)
    app = open_program(given.game, out, given.speed)
    import assembly
    import disassembly
    import recorder as recording
    viewer = open_model(app, given.model, given.whole)
    tool, names = take_apart(app, viewer), [*assembly.STYLES, *disassembly.STYLES]
    for wanted in given.effects:
        name = next(one for one in names if one.lower().startswith(wanted.lower()))
        folder = out / name.replace(":", "").replace(",", "").replace(" ", "_")
        record = recording.watch(app, viewer, given.game, given.model, name, str(folder),
                                 not given.speed, not given.speed)
        try:
            taken = play(app, tool, record, name, record.banner, given.sheet, given.limit)
        finally:
            said = record.stop()
        sheet_of(taken, folder / "sheet.png")
        print(f"== {name}: {folder}", *said, sep="\n", flush=True)
    app.destroy()


if __name__ == "__main__":
    main()
