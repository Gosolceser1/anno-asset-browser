"""The 3D viewer's "Sound" menu: play an object's game sounds with the scene.

Sounds of game events that show no sequence (built, on fire, repaired) are
listed under "Play event sound" and heard once when picked.

The browser hands the viewer a loader (``sounds_1800.attach_viewer`` or
``sounds_117.attach_viewer``); the loader runs on a worker thread and returns
a ``sound_common.SoundSet``: timelines that play from the start (a building's
active loop) and cues heard at their time on the sequence clock (a door
opening, a hammer blow). Each kind has its own ``sound_output.StreamPlayer``
that follows the viewer's Play state: a scrub throws away the queued cues
without touching the ambience. Sound is off until the user turns it on; once on, later
viewers in the same session start with it on too.

Levels: the bank's node volumes are applied (actor-mixer chain) and, for
1800, the output bus chain from the Init bank (1800 fountain: -33 / -45 dB at
the nodes, +33 dB on its buses). No 3D attenuation is modelled, so the viewer
gain on top is a listening aid, not game data.
"""
from __future__ import annotations

import queue
import threading
import tkinter as tk
from tkinter import ttk

import popup_menu

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

# Each game suggests its own listening gain (SoundSet.gain_db): with the
# 1800 mixing buses applied, loud buildings peak above full scale at 0 dB,
# hence the cuts below it.
GAIN_CHOICES = ("-12 dB", "-6 dB", "0 dB", "+6 dB", "+12 dB", "+24 dB", "+36 dB", "+48 dB")
DEFAULT_GAIN = "0 dB"


def volume_name(place):
    """What the menu calls the gain at *place* of GAIN_CHOICES: 1 to 8."""
    end = {0: " (quietest)", len(GAIN_CHOICES) - 1: " (loudest)"}.get(place, "")
    return f"{place + 1}{end}"


POLL_MS = 100
CUE_MS = 50                            # how often the playback clock is published

# Session memory: the user's last on/off and gain choice (off at start).
# gain_chosen is False until the user picks a gain: the game's suggested
# listening gain may then replace the default when its sounds load.
_SESSION = {"enabled": False, "gain": DEFAULT_GAIN, "gain_chosen": False}


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


PLAY_ONCE = "Play once"
EXTRAS_AT = 2           # under Play sounds and Volume
NOTE_LETTERS = 60


def sentence(text):
    """*text* with a capital, its names left as they are."""
    return text[:1].upper() + text[1:]


def shortened(text):
    return text if len(text) <= NOTE_LETTERS else text[:NOTE_LETTERS - 1].rstrip(" ,") + "…"


def gain_factor(label):
    """Linear factor of a gain label such as "+24 dB"."""
    try:
        db = float(label.replace("dB", "").strip())
    except (AttributeError, ValueError):
        db = 0.0
    return 10.0 ** (db / 20.0)


class ViewerSound:
    """Owns one viewer's sound menu, loader thread and player."""

    def __init__(self, viewer, bar, button_style):
        self.viewer = viewer
        self.loader = None
        self.reason = "Looking for sounds…"
        self.player = None
        self.cue_player = None
        self.clock = None                  # sequence_sounds.PlaybackClock
        self.rows = []
        self.notes = []
        self._loading = False
        self._results = queue.Queue()
        self._poll_after = None
        self._cue_after = None
        self._closed = False
        self._share = 1.0                  # of the building is there: see ``hush``
        viewer.sound_enabled = tk.BooleanVar(value=_SESSION["enabled"])
        viewer.sound_gain = tk.StringVar(value=_SESSION["gain"])
        self.button = ttk.Menubutton(bar, text="Sound ▾", style=button_style)
        menu = tk.Menu(self.button, tearoff=False)
        menu.add_checkbutton(label="Play sounds", variable=viewer.sound_enabled,
                             command=self._on_toggle)
        self.gain_menu = tk.Menu(menu, tearoff=False)
        for place, gain in enumerate(GAIN_CHOICES):
            self.gain_menu.add_radiobutton(label=volume_name(place), value=gain,
                                           variable=viewer.sound_gain, command=self._on_gain)
        menu.add_cascade(label="Volume", menu=self.gain_menu)
        self.extras_menu = tk.Menu(menu, tearoff=False)
        menu.add_separator()
        self.extra_player = None
        self._extra_results = queue.Queue()
        # Dimmed by colour: Windows draws truly disabled entries embossed.
        menu.add_command(label=self.reason)
        self.menu = menu
        self._paint_menu()
        self.button["menu"] = menu
        popup_menu.attach(self.button)
        self.button.pack(side="left", padx=(6, 0))
        self._play_trace = viewer.play.trace_add("write", lambda *_a: self._sync_running())

    @property
    def _status_index(self):
        """The note at the end of the menu."""
        return self.menu.index("end")

    def _paint_menu(self, colors=None):
        colors = colors if colors is not None else (getattr(self.viewer, "colors", None) or {})
        for menu in (self.menu, self.gain_menu, self.extras_menu):
            try:
                menu.configure(
                    background=colors.get("panel", "#161d26"),
                    foreground=colors.get("fg", "#d7dee8"),
                    activebackground=colors.get("accent", "#3d7ea6"),
                    activeforeground=colors.get("accent_fg", "#ffffff"),
                    disabledforeground=colors.get("soft", "#9fb3c8"),
                    selectcolor=colors.get("fg", "#d7dee8"),
                    borderwidth=1, relief="flat")
            except tk.TclError:
                pass
        try:
            self.menu.entryconfigure(
                self._status_index, foreground=colors.get("soft", "#9fb3c8"))
        except tk.TclError:
            pass

    def apply_theme(self, colors):
        self._paint_menu(colors)

    # -- state from the browser
    def set_source(self, loader, reason=""):
        self.loader = loader
        self.reason = ("They load when you turn them on" if loader
                       else sentence(reason or "no sounds"))
        self._set_status(self.reason)
        if self.viewer.sound_enabled.get():
            self._start()

    def _set_status(self, text):
        if self._closed:
            return
        try:
            self.menu.entryconfigure(self._status_index, label=shortened(text))
        except tk.TclError:
            pass

    # -- user actions
    def _on_toggle(self):
        enabled = bool(self.viewer.sound_enabled.get())
        _SESSION["enabled"] = enabled
        _dbg("sound", "viewer sound toggled", enabled=enabled)
        if enabled:
            self._start()
        else:
            self._sync_running()

    def _on_gain(self):
        label = self.viewer.sound_gain.get()
        _SESSION["gain"] = label
        _SESSION["gain_chosen"] = True
        self._set_volumes()

    def _volume(self):
        return gain_factor(self.viewer.sound_gain.get()) * self._share

    def _set_volumes(self):
        for player in self._players():
            player.set_volume(self._volume())

    def hush(self, share):
        """Only this *share* of the building, 0 to 1, is there now (an effect of the exploded
        view takes it away or brings it): as much is heard of it. The viewer's own choice."""
        if share != self._share:
            self._share = share
            self._set_volumes()

    def _apply_suggested_gain(self, gain_db):
        """Use the game's listening gain until the user picks one.

        Each game's loader measures its own (sounds_1800 / sounds_117
        SUGGESTED_GAIN_DB), so one default would not suit both.
        """
        if _SESSION["gain_chosen"]:
            return
        label = f"{gain_db:+.0f} dB" if gain_db else "0 dB"
        if label in GAIN_CHOICES:
            self.viewer.sound_gain.set(label)
            _SESSION["gain"] = label

    def _players(self):
        return [player for player in (self.player, self.cue_player) if player is not None]

    # -- sounds of game events
    def _show_extras(self, extras):
        """One menu entry per list the sequence does not play."""
        if self.extras_menu.index("end") is not None:
            self.extras_menu.delete(0, "end")
            self.menu.delete(PLAY_ONCE)
        for label, prepare in extras:
            self.extras_menu.add_command(
                label=label, command=lambda label=label, prepare=prepare:
                self._play_extra(label, prepare))
        if extras:
            self.menu.insert_cascade(EXTRAS_AT, label=PLAY_ONCE, menu=self.extras_menu)

    def _play_extra(self, label, prepare):
        """Decode the list off the UI thread, then play it once."""
        results = self._extra_results

        def work():
            try:
                results.put((label, prepare()))
            except Exception as exc:  # noqa: BLE001 - shown in the menu, logged
                _dbg("sound", "event sound failed", label=label, error=str(exc))
                results.put((label, []))

        threading.Thread(target=work, name="viewer-event-sound", daemon=True).start()
        self.viewer.after(POLL_MS, self._poll_extra)

    def _poll_extra(self):
        if self._closed:
            return
        try:
            label, events = self._extra_results.get_nowait()
        except queue.Empty:
            self.viewer.after(POLL_MS, self._poll_extra)
            return
        self._close_extra()
        if not events:
            self._set_status(f"{label}: nothing to play")
            return
        import sound_output
        self.extra_player = sound_output.StreamPlayer(
            sound_output.Mixer([event.timeline(0.0) for event in events],
                               volume=gain_factor(self.viewer.sound_gain.get())), label=label)
        self.extra_player.set_running(True)

    def _close_extra(self):
        player, self.extra_player = self.extra_player, None
        if player is not None:
            threading.Thread(target=player.close, name="viewer-sound-close",
                             daemon=True).start()

    def _wanted(self):
        return (not self._closed and bool(self.viewer.sound_enabled.get())
                and bool(self.viewer.play.get()))

    def _sync_running(self):
        if self._closed:
            return
        if self.player is not None:
            self.player.set_running(self._wanted())
        if self.cue_player is not None:
            if not self._wanted():
                self.cue_player.set_running(False)
            # The viewer sets its clock after Play changes: publish it next.
            self._schedule_cue_tick(1)

    # -- loading
    def _start(self):
        if self._players():
            self._sync_running()
            return
        if self.loader is None or self._loading:
            return
        self._loading = True
        self._set_status("Loading sounds…")
        loader = self.loader
        results = self._results

        def work():
            try:
                results.put(("ok", loader()))
            except Exception as exc:  # noqa: BLE001 - shown in the menu, logged
                if debug_tools is not None:
                    debug_tools.exception("sound", (type(exc), exc, exc.__traceback__),
                                          stage="viewer sound load")
                results.put(("error", f"{type(exc).__name__}: {exc}"
                             if type(exc).__name__ != "SoundUnavailable" else str(exc)))

        threading.Thread(target=work, name="viewer-sound-load", daemon=True).start()
        self._poll_after = self.viewer.after(POLL_MS, self._poll)

    def _poll(self):
        self._poll_after = None
        if self._closed:
            return
        try:
            kind, payload = self._results.get_nowait()
        except queue.Empty:
            self._poll_after = self.viewer.after(POLL_MS, self._poll)
            return
        self._loading = False
        if kind == "error":
            self._set_status(f"No sound: {payload}")
            return
        sound_set = payload
        self.rows, self.notes = sound_set.rows, sound_set.notes
        self._show_extras(sound_set.extras)
        if sound_set.is_empty():
            self._set_status("Nothing to play"
                             + (f": {self.notes[0]}" if self.notes else ""))
            return
        self._apply_suggested_gain(sound_set.gain_db)
        import sound_output
        volume = self._volume()
        names = ", ".join(row["name"] for row in sound_set.rows)
        if sound_set.ambient:
            self.player = sound_output.StreamPlayer(
                sound_output.Mixer(sound_set.ambient, volume=volume), label=names)
        if sound_set.cues and sound_set.events:
            import sequence_sounds
            self.clock = sequence_sounds.PlaybackClock()
            mixer = sound_output.Mixer([], volume=volume)
            self.cue_player = sound_output.StreamPlayer(
                mixer, label=f"cues: {names}",
                cues=sequence_sounds.CuePlayer(mixer, sound_set, self.clock))
        self._sync_running()
        self._set_status(
            f"{len(sound_set.rows)} sound{'' if len(sound_set.rows) == 1 else 's'}: {names}")
        _dbg("sound", "viewer sound playing", events=len(sound_set.rows), names=names,
             cues=len(sound_set.cues), notes=" | ".join(self.notes)[:400])
        self.viewer.after(1500, self._check_player)

    def _schedule_cue_tick(self, delay):
        if self._cue_after is not None:
            self.viewer.after_cancel(self._cue_after)
        self._cue_after = self.viewer.after(delay, self._cue_tick)

    def _cue_tick(self):
        """Tell the audio thread what the viewer's playback clock shows."""
        self._cue_after = None
        if self._closed:
            return
        clock = self.viewer.playback_clock() if self._wanted() else None
        if clock is not None:
            people = getattr(getattr(self.viewer, "model", None), "people", None)
            self.clock.publish(*clock, people.gone() if people is not None else frozenset())
        self.cue_player.set_running(clock is not None)
        if self._wanted():
            self._schedule_cue_tick(CUE_MS)

    def _check_player(self):
        failed = next((player.error for player in self._players() if player.error), "")
        if failed and not self._closed:
            self._set_status(f"The sound output failed: {failed}")

    def close(self):
        self._closed = True
        try:
            self.viewer.play.trace_remove("write", self._play_trace)
        except (tk.TclError, ValueError, AttributeError):
            pass
        for after_id in (self._poll_after, self._cue_after):
            if after_id is not None:
                try:
                    self.viewer.after_cancel(after_id)
                except tk.TclError:
                    pass
        self._poll_after = self._cue_after = None
        self._close_extra()
        players = self._players()
        self.player = self.cue_player = None
        for player in players:
            threading.Thread(target=player.close, name="viewer-sound-close",
                             daemon=True).start()
