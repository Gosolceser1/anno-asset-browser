#!/usr/bin/env python3
"""Graphical front-end for anno_rda_extract.py (Tkinter, Windows/Linux/macOS).

It only builds command lines and shows their output; all reading and writing
stays in anno_rda_extract.py. Run it with:  python3 anno_rda_gui.py
"""
from __future__ import annotations

import datetime
import os
import sys
import traceback

# Start-up guard. The Windows launcher runs this file with pythonw, which has
# no console, so a failure before the main window is up would otherwise leave
# no trace. Everything here uses only os/sys/traceback/datetime so it still
# works when the rest of the app cannot be imported.
MIN_PYTHON = (3, 10)  # README "Requirements"
STARTUP_TITLE = "Anno Asset Browser - start-up failed"
STARTUP_LOG_NAME = "startup-error.log"
_APP_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def python_version_problem(version_info=None):
    """Why this Python is too old for the GUI, or "" when it is new enough."""
    version_info = sys.version_info if version_info is None else version_info
    if tuple(version_info[:2]) >= MIN_PYTHON:
        return ""
    found = ".".join(str(part) for part in version_info[:3])
    needed = ".".join(str(part) for part in MIN_PYTHON)
    return (f"Python {needed} or newer is required; this is Python {found} "
            f"({sys.executable}). Install a current Python 3 from python.org.")


def startup_log_dir():
    """The app's log folder: debug_tools.LOG_DIR when debug_tools imports,
    otherwise <root>/logs. Returns (folder, note about a failed import or "")."""
    try:
        import debug_tools as log_module
    except Exception as exc:  # noqa: BLE001 - reported in the start-up log
        note = f"debug_tools could not be imported ({type(exc).__name__}: {exc})"
        return os.path.join(_APP_ROOT, "logs"), note
    return log_module.LOG_DIR, ""


def write_startup_log(message, details, log_dir):
    """Append one failure record; returns (log path or "", write error or "")."""
    path = os.path.join(log_dir, STARTUP_LOG_NAME)
    stamp = datetime.datetime.now().isoformat(timespec="seconds")
    record = (f"=== {stamp}  {message}\n"
              f"python: {sys.version.split()[0]} ({sys.executable})\n"
              f"argv: {sys.argv}\n{details}\n")
    try:
        os.makedirs(log_dir, exist_ok=True)
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(record)
    except OSError as exc:
        return "", f"could not write {path}: {exc}"
    return path, ""


def show_startup_error(title, text):
    """Show the error: Tk dialog, else Windows MessageBoxW, always stderr.
    Returns how it was shown ("tk", "win32" or "stderr")."""
    print(f"{title}\n{text}", file=sys.stderr)
    try:
        import tkinter
        from tkinter import messagebox as tk_messagebox
        root = tkinter.Tk()
        root.withdraw()
        try:
            tk_messagebox.showerror(title, text, parent=root)
        finally:
            root.destroy()
        return "tk"
    except Exception as tk_exc:  # noqa: BLE001 - ImportError or TclError (no Tk/display)
        print(f"Tk dialog unavailable: {type(tk_exc).__name__}: {tk_exc}", file=sys.stderr)
    if sys.platform != "win32":
        return "stderr"
    try:
        import ctypes
        ctypes.windll.user32.MessageBoxW(None, text, title, 0x10)  # MB_ICONERROR
        return "win32"
    except (ImportError, AttributeError, OSError) as win_exc:
        print(f"Windows message box unavailable: {type(win_exc).__name__}: {win_exc}",
              file=sys.stderr)
    return "stderr"


def report_startup_failure(message, exc_info=None, log_dir=None, show=show_startup_error):
    """Log a start-up failure (with traceback) and show it with the log path.
    Returns the log path, or "" when the log could not be written."""
    details = "".join(traceback.format_exception(*exc_info)) if exc_info else "(no traceback)"
    if log_dir is None:
        log_dir, note = startup_log_dir()
        if note:
            details = f"{details}\nnote: {note}"
    path, write_error = write_startup_log(message, details, log_dir)
    if exc_info:
        message = f"{message}\n\n{exc_info[0].__name__}: {exc_info[1]}"
    where = f"Details were written to:\n{path}" if path else f"No log was written: {write_error}"
    show(STARTUP_TITLE, f"{message}\n\n{where}")
    return path


def _show_startup_error_on_stderr(title, text):
    print(f"{title}\n{text}", file=sys.stderr)
    return "stderr"


# Dialogs only when started as the program; an importer (tests, tools) gets stderr.
_STARTUP_SHOW = show_startup_error if __name__ == "__main__" else _show_startup_error_on_stderr

_VERSION_PROBLEM = python_version_problem()
if _VERSION_PROBLEM:
    report_startup_failure(_VERSION_PROBLEM, show=_STARTUP_SHOW)
    raise SystemExit(1)

try:
    import tkinter as tk
    import tkinter.font as tkfont
    from tkinter import filedialog, ttk
except ImportError:
    report_startup_failure(
        "Tkinter is not available in this Python. On Windows, re-run the Python installer "
        "and enable 'tcl/tk and IDLE'; on Linux install the python3-tk package.",
        sys.exc_info(), show=_STARTUP_SHOW)
    raise SystemExit(1)

import json
import queue
import re
import shlex
import shutil
import subprocess
import threading
import time
import webbrowser

import app_icon
import extract_options
import job_bar
from scroll_page import ScrollPage
import long_job
import result_folder
import check_marks
import drop_lists
import target_size
import quick_find
import ask
import popup_menu
from focus_ring import FocusRing
import title_bar
from entry_hint import EntryHint
import extract_folders
from shortcuts_dialog import show_shortcuts
from tkinter import font as tkfont

from ui_fonts import larger_text_wanted, sized, use_console_font
import tooltip
from tooltip import ToolTip

try:
    import anno_rda_extract as core
    import debug_tools
    from external_tools import no_window_flags
except Exception:  # noqa: BLE001 - any failure here stops start-up; it is reported
    report_startup_failure("The app modules (anno_rda_extract.py, debug_tools.py, "
                           "external_tools.py) could not be imported.",
                           sys.exc_info(), show=_STARTUP_SHOW)
    raise SystemExit(1)

try:
    import blender_setup
except Exception:  # noqa: BLE001 - optional setup helper
    blender_setup = None

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
REPORTS = os.path.join(ROOT, "reports")
TOOL = os.path.join(HERE, "anno_rda_extract.py")
TITLE = "Anno Asset Browser"

# Inspect Path presets per game: 117 keeps its export xml one level up and
# under data/base/, 1800 under data/config/export/main/asset/.
INSPECT_PRESETS = {
    "117": (("assets.xml", "data/base/config/export/assets.xml"),
            ("templates.xml", "data/base/config/export/templates.xml"),
            ("texts_english.xml", "data/base/config/gui/texts_english.xml")),
    "1800": (("assets.xml", "data/config/export/main/asset/assets.xml"),
             ("templates.xml", "data/config/export/main/asset/templates.xml"),
             ("texts_english.xml", "data/config/gui/texts_english.xml")),
}
INSPECT_PRESETS["2070"] = INSPECT_PRESETS["1800"]
GUI_ONLY_FLAGS = {"--progress-files"}


def shell_command(args):
    """The job as a command line that runs when pasted into a terminal.

    Console python (the GUI runs under pythonw.exe, which prints nothing), the
    absolute script path, native quoting (cmd/PowerShell on Windows), and none of
    the GUI's progress-protocol flags.
    """
    exe = sys.executable
    if os.path.basename(exe).lower() == "pythonw.exe":
        console = os.path.join(os.path.dirname(exe), "python.exe")
        if os.path.isfile(console):
            exe = console
    shown = []
    skip_next = False
    for arg in args:
        if skip_next:
            skip_next = False
            continue
        if arg == "--progress":
            skip_next = True
            continue
        if arg not in GUI_ONLY_FLAGS:
            shown.append(arg)
    parts = [exe, TOOL, *shown]
    return subprocess.list2cmdline(parts) if os.name == "nt" else shlex.join(parts)


def _is_text_input(widget):
    """Entry/Text/Combobox (or a combobox popdown list): keys typed there are theirs.
    Not the asset list: it takes no text."""
    if ".popdown" in str(widget):       # tkinter hands these over as a name
        return True
    try:
        cls = widget.winfo_class()
    except (AttributeError, tk.TclError):
        return False
    return cls in ("Entry", "TEntry", "Text", "TCombobox", "Spinbox", "TSpinbox")

BG = "#1c2026"
MENU_BAR = "#222427"
PANEL = "#242930"
HEADER = "#2b3038"
INPUT = "#171c23"
FG = "#dce2e9"
SOFT = "#a4aebc"
ACCENT = "#2f6198"
SELECTED = "#304d6c"
BORDER = "#373e48"
HOVER = "#41454d"
DIS_BG = "#1e2329"
DIS_FG = "#6b7480"
ACCENT_FG = "#ffffff"
ACCENT_HOVER = "#3a72ae"
LOG_BG = "#171c23"

THEMES = {
    "dark": {"bg": "#1c2026", "menu_bar": "#222427", "panel": "#242930",
             "header": "#2b3038", "input": "#171c23", "fg": "#dce2e9",
             "soft": "#a4aebc", "accent": "#2f6198", "selected": "#304d6c",
             "border": "#373e48", "hover": "#41454d", "dis_bg": "#1e2329",
             "dis_fg": "#747e8c", "accent_fg": "#ffffff",
             "accent_hover": "#3a72ae", "log_bg": "#171c23",
             "ok": "#5fb978", "err": "#e07070", "warn": "#d8a45c"},
    "light": {"bg": "#e9ecf0", "menu_bar": "#e4e7eb", "panel": "#f6f7f9",
              "header": "#e1e5ea", "input": "#ffffff", "fg": "#1d2228",
              "soft": "#56606d", "accent": "#2563a8", "selected": "#cadff6",
              "border": "#c9cfd7", "hover": "#dde3ea", "dis_bg": "#eef1f5",
              "dis_fg": "#8a94a0", "accent_fg": "#ffffff",
              "accent_hover": "#2f70b8", "log_bg": "#ffffff",
              "ok": "#1e7a3d", "err": "#b83232", "warn": "#8c580d"},
    "contrast": {"bg": "#000000", "menu_bar": "#0b0b0b", "panel": "#0b0b0b",
                 "header": "#161616", "input": "#000000", "fg": "#ffffff",
                 "soft": "#e6e6e6", "accent": "#ffbf00", "selected": "#806000",
                 "border": "#666666", "hover": "#222222", "dis_bg": "#111111",
                 "dis_fg": "#888888", "accent_fg": "#000000",
                 "accent_hover": "#ffd24d", "log_bg": "#000000",
                 "ok": "#5fff87", "err": "#ff5f5f", "warn": "#ffbf00"},
}


def use_theme(name):
    """Set the module palette; widgets created later read these globals."""
    global BG, MENU_BAR, PANEL, HEADER, INPUT, FG, SOFT, ACCENT, SELECTED
    global BORDER, HOVER, DIS_BG, DIS_FG, ACCENT_FG, ACCENT_HOVER, LOG_BG
    colors = THEMES.get(name, THEMES["dark"])
    BG = colors["bg"]
    MENU_BAR = colors["menu_bar"]
    PANEL = colors["panel"]
    HEADER = colors["header"]
    INPUT = colors["input"]
    FG = colors["fg"]
    SOFT = colors["soft"]
    ACCENT = colors["accent"]
    SELECTED = colors["selected"]
    BORDER = colors["border"]
    HOVER = colors["hover"]
    DIS_BG = colors["dis_bg"]
    DIS_FG = colors["dis_fg"]
    ACCENT_FG = colors["accent_fg"]
    ACCENT_HOVER = colors["accent_hover"]
    LOG_BG = colors["log_bg"]
    return colors


def settings_path():
    if os.name == "nt":
        base = os.environ.get("APPDATA") or os.path.expanduser("~")
    else:
        base = os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    return os.path.join(base, "anno-rda-extract", "gui.json")


def load_settings():
    try:
        with open(settings_path(), encoding="utf-8") as fh:
            data = json.load(fh)
        return data if isinstance(data, dict) else {}
    except FileNotFoundError:
        return {}
    except (OSError, ValueError) as exc:
        debug_tools.log("settings", "load failed", path=settings_path(),
                        error=f"{type(exc).__name__}: {exc}")
        return {}


def save_settings(data):
    path = settings_path()
    # Written beside it and swapped in: a crash halfway left a file that could
    # not be read, and every setting was back at its default.
    fresh = f"{path}.{os.getpid()}.new"
    try:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(fresh, "w", encoding="utf-8") as fh:
            json.dump(data, fh, indent=2)
        os.replace(fresh, path)
    except (OSError, TypeError, ValueError) as exc:
        try:
            os.remove(fresh)
        except OSError:
            pass
        debug_tools.log("settings", "save failed", path=path, error=str(exc))


def monitor_work_areas():
    """[(x, y, w, h)] usable areas, primary first when the platform exposes them."""
    if os.name == "nt":
        try:
            import ctypes
            from ctypes import wintypes

            class RECT(ctypes.Structure):
                _fields_ = [("left", ctypes.c_long), ("top", ctypes.c_long),
                            ("right", ctypes.c_long), ("bottom", ctypes.c_long)]

            class MONITORINFO(ctypes.Structure):
                _fields_ = [("cbSize", wintypes.DWORD), ("rcMonitor", RECT),
                            ("rcWork", RECT), ("dwFlags", wintypes.DWORD)]

            areas = []
            proc = ctypes.WINFUNCTYPE(ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p,
                                      ctypes.POINTER(RECT), ctypes.c_void_p)
            user32 = ctypes.windll.user32
            user32.GetMonitorInfoW.argtypes = [ctypes.c_void_p, ctypes.POINTER(MONITORINFO)]
            user32.GetMonitorInfoW.restype = wintypes.BOOL

            def callback(hmonitor, _hdc, _rect, _data):
                info = MONITORINFO()
                info.cbSize = ctypes.sizeof(MONITORINFO)
                if user32.GetMonitorInfoW(ctypes.c_void_p(hmonitor), ctypes.byref(info)):
                    work = info.rcWork
                    areas.append((work.left, work.top, work.right - work.left,
                                  work.bottom - work.top))
                return 1

            user32.EnumDisplayMonitors(0, 0, proc(callback), 0)
            if areas:
                return areas
        except Exception as exc:  # noqa: BLE001 - fall back to Tk's screen query
            debug_tools.log("gui", "Windows monitor work-area query failed",
                            error=f"{type(exc).__name__}: {exc}")
    width = 1920
    height = 1080
    try:
        width = int(tk._default_root.winfo_screenwidth()) if tk._default_root else 1920
        height = int(tk._default_root.winfo_screenheight()) if tk._default_root else 1080
    except Exception as exc:  # noqa: BLE001 - use conservative default dimensions
        debug_tools.log("gui", "Tk screen-size query failed",
                        error=f"{type(exc).__name__}: {exc}")
    return [(0, 0, width, height)]


def parse_geometry(text):
    if not isinstance(text, str):
        return None
    match = re.match(r"^(\d+)x(\d+)\+(-?\d+)\+(-?\d+)$", text.strip())
    if not match:
        return None
    return tuple(int(match.group(i)) for i in (1, 2, 3, 4))


def fit_geometry(saved, areas, min_w=1100, min_h=720, want_w=1520, want_h=960):
    """Return a sane geometry on the primary monitor, clamped to the screen."""
    if not areas:
        areas = [(0, 0, 1920, 1080)]
    ax, ay, aw, ah = areas[0]
    parsed = parse_geometry(saved)
    max_w = max(900, aw - 80)  # room for the window frame so it never spills
    max_h = max(640, ah - 80)  # onto a neighbouring monitor
    min_w = min(min_w, max_w)
    min_h = min(min_h, max_h)

    if parsed and (parsed[0] > aw - 80 or parsed[1] > ah - 80):
        parsed = None  # a saved maximized size: fall back to a centred window
    if parsed:
        width, height, x, y = parsed
        width = min(max(min_w, width), max_w)
        height = min(max(min_h, height), max_h)
        x = ax + min(max(8, x - ax), max(8, aw - width - 24))
        y = ay + min(max(0, y - ay), max(0, ah - height - 48))
        return f"{width}x{height}+{x}+{y}"

    width = min(max(min_w, want_w), max_w)
    height = min(max(min_h, want_h), max_h)
    x = ax + max(0, (aw - width) // 2)
    y = ay + max(0, (ah - height) // 2)
    return f"{width}x{height}+{x}+{y}"


def human_bytes(n):
    for unit in ("B", "KiB", "MiB", "GiB", "TiB"):
        if abs(n) < 1024 or unit == "TiB":
            return f"{n:.0f} {unit}" if unit == "B" else f"{n:.1f} {unit}"
        n /= 1024
    return f"{n:.1f} TiB"


def discover_installs():
    """[(game, path)] from Steam/Ubisoft/Epic or ANNO*_DIR."""
    seen = set()
    rows = []
    try:
        candidates = list(core._candidate_game_dirs())
    except Exception as exc:  # noqa: BLE001
        debug_tools.exception("install", (type(exc), exc, exc.__traceback__),
                              action="discover installs")
        candidates = []
    for path in candidates:
        real = os.path.normcase(os.path.realpath(path))
        if real in seen:
            continue
        seen.add(real)
        maindata = os.path.join(path, "maindata")
        try:
            game = core.Install._guess_game(maindata)
        except core.ExtractError as exc:
            debug_tools.log("install", "skipping unidentified install",
                            path=path, error=str(exc))
            continue
        except Exception as exc:  # noqa: BLE001
            debug_tools.exception("install", (type(exc), exc, exc.__traceback__),
                                  action="identify install", path=path)
            continue
        rows.append((game, os.path.abspath(path)))
    return rows


class App(tk.Tk):
    def __init__(self, hidden=False):
        """*hidden*: stay unseen until ``open_window``; building the window
        would show it small, empty and with a white title bar."""
        super().__init__()
        self._opening = hidden
        if hidden:
            self.withdraw()
        self.tooltip_class = ToolTip
        self.debug_path = debug_tools.start(verbose="--debug" in sys.argv)
        debug_tools.install_tk_handler(self)
        debug_tools.log("gui", "init", screen=f"{self.winfo_screenwidth()}x{self.winfo_screenheight()}")
        self.title(TITLE)
        self.settings = load_settings()
        self.theme = self.settings.get("theme") if self.settings.get("theme") in THEMES else "dark"
        self.large_text = bool(self.settings.get("large_text", larger_text_wanted()))
        self.stream_files = bool(self.settings.get("stream_files", False))
        self.texconv_path = self.settings.get("texconv", "")
        self.blender_path = self.settings.get("blender", "")
        self.rdm4_path = self.settings.get("rdm4", "")
        self.filedb_path = self.settings.get("filedb", "")
        self.colors = use_theme(self.theme)
        self._apply_listbox_options()
        drop_lists.install(self)

        self._areas = monitor_work_areas()
        self.geometry(fit_geometry(self.settings.get("geometry"), self._areas))
        primary = self._areas[0] if self._areas else (0, 0, 1920, 1080)
        self.minsize(min(1080, max(800, primary[2] - 80)),
                     min(680, max(520, primary[3] - 80)))
        self.configure(bg=BG)

        self.installs = []
        self.install_path = None
        self.saved_install = self.settings.get("install") or ""
        self.game = "117"
        self._job_problem = ""      # what the running job said went wrong
        self.proc = None
        self._addon_setup_in_progress = False
        self.reader = None
        self.queue = queue.Queue()
        self.buttons = []
        self.last_command = ""
        self._text_widgets = []
        self._tooltips = []
        self._hairlines = []
        self._workspace_buttons = {}
        self._font_sizes = {}
        use_console_font()
        app_icon.use(self)
        self._taskbar = long_job.TaskbarButton(self)
        self.bind_class("Toplevel", "<Map>", self._on_window_shown, add="+")
        for name in ("TkDefaultFont", "TkTextFont", "TkMenuFont", "TkHeadingFont", "TkFixedFont"):
            try:
                self._font_sizes[name] = tkfont.nametofont(name).cget("size")
            except tk.TclError:
                pass
        self._scale = 1.0
        self._style()
        self._build()
        self.out_var.set(self.settings.get("output") or "")
        self.refresh_installs()
        self.apply_fonts()
        self.refresh_tool_status()
        self._drain_id = self.after(80, self._drain)
        self._titlebar_after_id = self.after(120, self.theme_titlebar)
        self.protocol("WM_DELETE_WINDOW", self.on_close)

    def open_window(self):
        """Show the window at its last size, laid out before any work starts.

        The archive scan's timer used to run before the new size was handled:
        for seconds the start screen stood where the small window's middle was.
        """
        self.withdraw()
        self._see_through(True)
        if self.settings.get("zoomed", True) or not parse_geometry(self.settings.get("geometry")):
            try:
                self.state("zoomed")
            except tk.TclError:
                self.deiconify()
                try:
                    self.attributes("-zoomed", True)
                except tk.TclError:
                    pass
        else:
            self.deiconify()
        self.theme_titlebar()
        self._settle_layout()
        self._see_through(False)
        self._opening = False
        self.after(50, self.on_tab_changed)

    def _see_through(self, on):
        """Windows only takes a title bar's colour once the window is up, and
        the start screen is drawn after that: up, but not to be seen yet."""
        try:
            self.attributes("-alpha", 0.0 if on else 1.0)
        except tk.TclError:
            pass

    def _settle_layout(self, seconds=1.0):
        """Handle the waiting window events and redraws, but no timers."""
        import _tkinter
        flags = _tkinter.WINDOW_EVENTS | _tkinter.IDLE_EVENTS | _tkinter.DONT_WAIT
        end = time.monotonic() + seconds
        while time.monotonic() < end and self.tk.dooneevent(flags):
            pass

    def _apply_listbox_options(self):
        self.option_add("*TCombobox*Listbox.background", PANEL)
        self.option_add("*TCombobox*Listbox.foreground", FG)
        self.option_add("*TCombobox*Listbox.selectBackground", ACCENT)
        self.option_add("*TCombobox*Listbox.selectForeground", ACCENT_FG)
        self.option_add("*TCombobox*Listbox.borderWidth", 1)
        self.option_add("*Menu.background", PANEL)
        self.option_add("*Menu.foreground", FG)
        self.option_add("*Menu.activeBackground", ACCENT)
        self.option_add("*Menu.activeForeground", ACCENT_FG)
        self.option_add("*Menu.disabledForeground", DIS_FG)
        self.option_add("*Menu.selectColor", ACCENT_HOVER)
        self.option_add("*Menu.borderWidth", 1)
        self.option_add("*Menu.activeBorderWidth", 0)
        self.option_add("*Menu.relief", "solid")

    # ---------------------------------------------------------------- styling
    def _style(self):
        style = ttk.Style(self)
        try:
            style.theme_use("clam")
        except tk.TclError:
            pass
        style.configure(".", background=BG, foreground=FG, fieldbackground=INPUT,
                        bordercolor=BORDER, lightcolor=BORDER, darkcolor=BORDER)
        style.configure("TFrame", background=BG)
        style.configure("MenuBar.TFrame", background=MENU_BAR)
        style.configure("Panel.TFrame", background=PANEL)
        style.configure("Strip.TFrame", background=PANEL)
        style.configure("Header.TFrame", background=MENU_BAR)
        style.configure("SegWrap.TFrame", background=BORDER)
        style.configure("Card.TFrame", background=PANEL, bordercolor=BORDER, relief="solid", borderwidth=1)
        style.configure("TLabel", background=BG, foreground=FG)
        style.configure("MenuBar.TLabel", background=MENU_BAR, foreground=FG)
        style.configure("MenuBarSoft.TLabel", background=MENU_BAR, foreground=SOFT)
        style.configure("MenuBarWarn.TLabel", background=MENU_BAR,
                        foreground=self.colors.get("warn", "#d8a45c"))
        style.configure("Panel.TLabel", background=PANEL, foreground=FG)
        style.map("Panel.TLabel", foreground=[("disabled", DIS_FG)],
                  background=[("disabled", PANEL)])
        style.configure("Soft.TLabel", background=BG, foreground=SOFT)
        style.configure("PanelSoft.TLabel", background=PANEL, foreground=SOFT)
        style.configure("Strip.TLabel", background=PANEL, foreground=FG)
        style.configure("StripSoft.TLabel", background=PANEL, foreground=SOFT)
        style.configure("StripTitle.TLabel", background=PANEL, foreground=FG,
                        font=sized("TkDefaultFont", int(round(10 * self._scale)), "bold"))
        style.configure("Brand.TLabel", background=MENU_BAR, foreground=FG,
                        font=sized("TkDefaultFont", int(round(10 * self._scale)), "bold"))
        style.configure("PaneHeading.TLabel", background=PANEL, foreground=FG,
                        font=sized("TkDefaultFont", int(round(9 * self._scale)), "bold"))
        ok_col = self.colors.get("ok", "#5fb978")
        err_col = self.colors.get("err", "#e07070")
        warn_col = self.colors.get("warn", "#d8a45c")
        style.configure("BadgeOk.TLabel", background=PANEL, foreground=ok_col,
                        font=sized("TkDefaultFont", int(round(9 * self._scale)), "bold"))
        style.configure("BadgeErr.TLabel", background=PANEL, foreground=err_col,
                        font=sized("TkDefaultFont", int(round(9 * self._scale)), "bold"))
        style.configure("BadgeWarn.TLabel", background=PANEL, foreground=warn_col,
                        font=sized("TkDefaultFont", int(round(9 * self._scale)), "bold"))
        style.configure("BadgeAccent.TLabel", background=PANEL, foreground=ACCENT_HOVER,
                        font=sized("TkDefaultFont", int(round(9 * self._scale)), "bold"))
        style.configure("BadgeSoft.TLabel", background=PANEL, foreground=SOFT)
        style.configure("Head.TLabel", background=BG, foreground=FG,
                        font=sized("TkDefaultFont", int(round(14 * self._scale)), "bold"))
        style.configure("Title.TLabel", background=BG, foreground=FG,
                        font=sized("TkDefaultFont", int(round(11 * self._scale)), "bold"))
        style.configure("TLabelframe", background=BG, foreground=FG,
                        bordercolor=BORDER, lightcolor=BORDER, darkcolor=BORDER)
        style.configure("TLabelframe.Label", background=BG, foreground=SOFT,
                        font=sized("TkDefaultFont", int(round(9 * self._scale)), "bold"))
        style.configure("TButton", background=HEADER, foreground=FG, padding=(9, 3), borderwidth=1,
                        bordercolor=BORDER, relief="flat")
        style.map("TButton", background=[("active", HOVER), ("disabled", DIS_BG)],
                  foreground=[("disabled", DIS_FG)],
                  bordercolor=[("disabled", DIS_BG)])
        style.configure("Compact.TButton", background=HEADER, foreground=FG,
                        padding=(8, 3), borderwidth=1, bordercolor=BORDER, relief="flat")
        style.map("Compact.TButton", background=[("active", HOVER), ("disabled", DIS_BG)],
                  foreground=[("disabled", DIS_FG)],
                  bordercolor=[("disabled", DIS_BG)])
        style.configure("Tile.TButton", background=BG, foreground=FG, padding=4,
                        borderwidth=1, bordercolor=BORDER, relief="flat", anchor="center")
        style.map("Tile.TButton", background=[("active", HOVER)],
                  bordercolor=[("active", ACCENT)])
        style.configure("Accent.TButton", background=ACCENT, foreground=ACCENT_FG,
                        padding=(10, 3), borderwidth=0, relief="flat")
        style.map("Accent.TButton",
                  background=[("active", ACCENT_HOVER), ("disabled", DIS_BG)],
                  foreground=[("disabled", DIS_FG)])
        style.configure("CompactAccent.TButton", background=ACCENT, foreground=ACCENT_FG,
                        padding=(9, 3), borderwidth=0, relief="flat")
        style.map("CompactAccent.TButton",
                  background=[("active", ACCENT_HOVER), ("disabled", DIS_BG)],
                  foreground=[("disabled", DIS_FG)])
        # A panel's button while the panel is open: not another main action.
        style.configure("CompactOn.TButton", background=SELECTED, foreground=FG,
                        padding=(8, 3), borderwidth=1, bordercolor=ACCENT, relief="flat")
        style.map("CompactOn.TButton", background=[("active", HOVER), ("disabled", DIS_BG)],
                  foreground=[("disabled", DIS_FG)])
        style.configure("Seg.TButton", background=INPUT, foreground=SOFT,
                        padding=(8, 3), borderwidth=0, relief="flat")
        style.map("Seg.TButton",
                  background=[("active", HOVER), ("disabled", DIS_BG)],
                  foreground=[("active", FG), ("disabled", DIS_FG)])
        style.configure("SegActive.TButton", background=ACCENT, foreground=ACCENT_FG,
                        padding=(8, 3), borderwidth=0, relief="flat")
        style.map("SegActive.TButton",
                  background=[("active", ACCENT_HOVER), ("disabled", DIS_BG)],
                  foreground=[("active", ACCENT_FG), ("disabled", DIS_FG)])
        style.configure("Flat.TButton", background=MENU_BAR, foreground=SOFT,
                        padding=(7, 2), borderwidth=0, relief="flat")
        style.map("Flat.TButton",
                  background=[("active", HOVER), ("disabled", MENU_BAR)],
                  foreground=[("active", FG), ("disabled", DIS_FG)])
        style.configure("TEntry", fieldbackground=INPUT, foreground=FG,
                        insertcolor=FG, padding=(5, 3), bordercolor=BORDER,
                        lightcolor=BORDER, darkcolor=BORDER)
        # clam fills the four corners of a disabled entry with its light grey.
        style.map("TEntry", bordercolor=[("focus", ACCENT)],
                  background=[("disabled", BORDER)],
                  fieldbackground=[("disabled", DIS_BG), ("readonly", INPUT)],
                  foreground=[("disabled", DIS_FG), ("readonly", SOFT)],
                  lightcolor=[("focus", ACCENT)], darkcolor=[("focus", ACCENT)])
        style.configure("TCombobox", fieldbackground=INPUT, background=HEADER,
                        foreground=FG, arrowcolor=SOFT, padding=(5, 2),
                        bordercolor=BORDER, lightcolor=BORDER, darkcolor=BORDER)
        style.map("TCombobox",
                  fieldbackground=[("readonly", INPUT), ("disabled", DIS_BG)],
                  foreground=[("readonly", FG), ("disabled", DIS_FG)],
                  selectbackground=[("readonly", INPUT)],
                  selectforeground=[("readonly", FG)],
                  bordercolor=[("focus", ACCENT), ("active", HOVER), ("disabled", DIS_BG)],
                  lightcolor=[("focus", ACCENT)],
                  darkcolor=[("focus", ACCENT)],
                  arrowcolor=[("active", FG), ("disabled", DIS_FG)])
        style.configure("TSpinbox", fieldbackground=INPUT, background=HEADER,
                        foreground=FG, arrowcolor=SOFT, insertcolor=FG, padding=(5, 2),
                        bordercolor=BORDER, lightcolor=BORDER, darkcolor=BORDER)
        style.map("TSpinbox",
                  fieldbackground=[("disabled", DIS_BG)],
                  foreground=[("disabled", DIS_FG)],
                  bordercolor=[("focus", ACCENT), ("active", HOVER), ("disabled", DIS_BG)],
                  lightcolor=[("focus", ACCENT)],
                  darkcolor=[("focus", ACCENT)],
                  arrowcolor=[("active", FG), ("disabled", DIS_FG)])
        style.configure("TCheckbutton", background=BG, foreground=FG)
        style.map("TCheckbutton", background=[("active", BG)])
        style.configure("Panel.TCheckbutton", background=PANEL, foreground=FG)
        style.map("Panel.TCheckbutton", background=[("active", PANEL)])
        style.configure("MenuBar.TCheckbutton", background=MENU_BAR, foreground=SOFT,
                        padding=(4, 2))
        style.map("MenuBar.TCheckbutton", background=[("active", MENU_BAR)],
                  foreground=[("active", FG)])
        style.configure("TRadiobutton", background=BG, foreground=FG)
        style.map("TRadiobutton", background=[("active", BG)])
        style.configure("Panel.TRadiobutton", background=PANEL, foreground=FG)
        style.map("Panel.TRadiobutton", background=[("active", PANEL)])
        line = tkfont.nametofont("TkDefaultFont").metrics("linespace")
        check_marks.apply(self, style, check_marks.Look(
            size=round(line * 0.8), fill=INPUT, line=SOFT, accent=ACCENT, mark=ACCENT_FG,
            off_fill=DIS_BG, off_mark=DIS_FG, track=SOFT, off_track=BORDER), gap=line // 3)
        drop_lists.style_arrow(self, style, round(line * 0.7), SOFT, FG, DIS_FG)
        style.configure("Horizontal.TProgressbar", background=ACCENT,
                        troughcolor=INPUT, bordercolor=BORDER, lightcolor=ACCENT, darkcolor=ACCENT)
        style.configure("TSeparator", background=BORDER)
        # Drawn by check_marks; the bars under the view have the menu bar's colour.
        for name, back in (("Horizontal.TScale", MENU_BAR), ("Panel.Horizontal.TScale", PANEL)):
            style.configure(name, background=back)
            style.map(name, background=[("active", back), ("disabled", back)])
        style.configure("Vertical.TScale", background=ACCENT, troughcolor=INPUT,
                        bordercolor=BORDER, lightcolor=BORDER, darkcolor=BORDER,
                        sliderlength=14, sliderthickness=10, gripcount=0)
        style.map("Vertical.TScale",
                  background=[("active", ACCENT_HOVER), ("disabled", DIS_BG)],
                  troughcolor=[("disabled", MENU_BAR)])
        style.configure("TMenubutton", background=MENU_BAR, foreground=SOFT,
                        padding=(8, 2), borderwidth=0, arrowcolor=SOFT)
        style.map("TMenubutton", background=[("active", HOVER)], foreground=[("active", FG)])
        style.configure("Menu.TButton", background=MENU_BAR, foreground=SOFT,
                        padding=(7, 2), borderwidth=0, relief="flat")
        style.map("Menu.TButton", background=[("active", HOVER)],
                  foreground=[("active", FG)])
        style.configure("Chip.TButton", background=INPUT, foreground=FG,
                        padding=(8, 2), borderwidth=1, bordercolor=BORDER, relief="flat")
        style.map("Chip.TButton", background=[("active", HOVER)],
                  foreground=[("active", FG)])
        # clam makes every button at least 11 characters wide, which spread the
        # bars out and crushed the game list in a small window.
        for name in ("Menu", "Flat", "Seg", "SegActive", "Compact", "CompactOn", "Chip"):
            style.configure(f"{name}.TButton", width=0)
        style.configure("TNotebook", background=BG, bordercolor=BORDER, tabmargins=(0, 2, 0, 0))
        style.configure("TNotebook.Tab", background=PANEL, foreground=SOFT,
                        padding=(11, 5), borderwidth=0)
        style.map("TNotebook.Tab",
                  background=[("selected", SELECTED), ("active", HOVER)],
                  foreground=[("selected", FG), ("active", FG)],
                  expand=[("selected", (0, 0, 0, 0))])
        style.layout("Hidden.TNotebook", [("Notebook.client", {"sticky": "nswe"})])
        style.layout("Hidden.TNotebook.Tab", [])
        style.configure("Hidden.TNotebook", background=BG, borderwidth=0, padding=0,
                        tabmargins=(0, 0, 0, 0))
        for side, sticky in (("Vertical", "ns"), ("Horizontal", "ew")):
            # The default theme's thumb: clam's has a notch in the middle.
            thumb = f"Flat.{side}.Scrollbar.thumb"
            if thumb not in style.element_names():
                style.element_create(thumb, "from", "default")
            style.layout(f"{side}.TScrollbar", [
                (f"{side}.Scrollbar.trough", {"sticky": sticky, "children": [
                    (thumb, {"expand": "1", "sticky": "nswe"})]})])
        style.configure("TScrollbar", background=BORDER, troughcolor=BG,
                        bordercolor=BG, darkcolor=BG, lightcolor=BG,
                        relief="flat", borderwidth=0, width=max(9, round(self.winfo_fpixels("1i") / 10)),
                        arrowsize=max(9, round(self.winfo_fpixels("1i") / 10)))
        # ttk disables a scrollbar while everything is visible.
        style.map("TScrollbar", background=[
            ("disabled", BG), ("pressed", ACCENT), ("active", SOFT)])
        style.configure("EntryHint.TLabel", background=INPUT, foreground=DIS_FG)
        # Larger text would otherwise get the boxed emoji for pause.
        style.configure("Symbol.Flat.TButton",
                        font=("Segoe UI Symbol", int(round(9 * self._scale))))
        target_size.ensure(self, style)

    def _hairline(self, parent, orient="horizontal"):
        if orient == "vertical":
            line = tk.Frame(parent, width=1, bg=BORDER, bd=0, highlightthickness=0)
        else:
            line = tk.Frame(parent, height=1, bg=BORDER, bd=0, highlightthickness=0)
        self._hairlines.append(line)
        return line

    def _tip(self, widget, text):
        tip = ToolTip(widget, text, self.colors)
        self._tooltips.append(tip)
        return tip

    def _on_output_var_changed(self, *_args):
        self._on_extract_mode_change()

    def _sync_workspace_tabs(self):
        try:
            current = str(self.notebook.select())
        except tk.TclError:
            return
        for tab_id, btn in self._workspace_buttons.items():
            try:
                if tab_id == current and not btn.winfo_manager():
                    btn.pack(side="left", padx=(1, 0))      # the Log, once it was opened
                btn.configure(style="SegActive.TButton" if tab_id == current else "Seg.TButton")
            except tk.TclError:
                pass

    def _select_workspace(self, widget):
        try:
            self.notebook.select(widget)
        except tk.TclError:
            return
        self._sync_workspace_tabs()

    # ---------------------------------------------------------------- UI construction
    def _build(self):
        outer = ttk.Frame(self, padding=0)
        self._main_outer = outer
        outer.pack(fill="both", expand=True)
        outer.columnconfigure(0, weight=1)
        outer.rowconfigure(2, weight=1)

        # Shared options used across tabs
        self.out_var = tk.StringVar()
        self.open_after = tk.BooleanVar(value=True)
        self.deep_check = tk.BooleanVar(value=True)
        self.files_var = tk.BooleanVar(value=self.stream_files)
        self.dry_var = tk.BooleanVar(value=False)

        # ---- Single compact editor-grade top bar (~32 px) ----
        topbar = ttk.Frame(outer, style="MenuBar.TFrame", padding=(6, 3))
        topbar.grid(row=0, column=0, sticky="ew")
        self.menubar = topbar
        self.menu_strip = ttk.Frame(topbar, style="MenuBar.TFrame")
        self.menu_strip.pack(side="left")

        self._hairline(topbar, "vertical").pack(side="left", fill="y", padx=(6, 8), pady=2)

        # Segmented workspace switcher right beside menus (like anno-editor's bar)
        self._ws_strip = ttk.Frame(topbar, style="SegWrap.TFrame", padding=1)
        self._ws_strip.pack(side="left")

        # Right: the game, and beside it the status text. The status takes the
        # free space and cuts its text to it (full text in the tooltip), so a
        # message never moves the rest.
        from status_line import StatusLine
        game_wrap = ttk.Frame(topbar, style="MenuBar.TFrame")
        game_wrap.pack(side="right", padx=(6, 2))
        self.install_box = ttk.Combobox(game_wrap, state="readonly", values=[], width=21)
        self.install_box.pack(side="left")
        self.install_box.bind("<<ComboboxSelected>>", self.on_install)
        self._install_tip = self._tip(self.install_box, "Game shown. Another folder: ☰ > Games and programs")
        status_wrap = ttk.Frame(topbar, style="MenuBar.TFrame")
        status_wrap.pack(side="right", padx=(12, 8), fill="x", expand=True)
        self.status = StatusLine(status_wrap, text="", style="MenuBarSoft.TLabel", anchor="e")
        self.status.pack(side="right", fill="x", expand=True)
        self.status.follow_width()
        self.status.tooltip = self._tip(self.status, "")

        self._topbar_line = self._hairline(outer, "horizontal")
        self._topbar_line.grid(row=1, column=0, sticky="ew")
        self.full_view = False

        # ---- Main Workspace Host (zero tab-bar chrome; switched from top bar) ----
        notebook = ttk.Notebook(outer, style="Hidden.TNotebook")
        notebook.grid(row=2, column=0, sticky="nsew")
        self.notebook = notebook

        self.browser = None
        self.custom_panel = None
        workspaces = []
        try:
            from anno_asset_browser import AssetBrowser
            self.browser = AssetBrowser(notebook, self)
            notebook.add(self.browser, text="Assets")
            workspaces.append((self.browser, "Assets"))
        except Exception as exc:  # noqa: BLE001
            debug_tools.exception("gui", (type(exc), exc, exc.__traceback__),
                                  stage="create Asset Browser")
            print(f"asset browser unavailable: {exc}", file=sys.stderr)

        self.extract_tab = self._build_extract_tab(notebook)
        notebook.add(self.extract_tab, text="Extract")
        workspaces.append((self.extract_tab, "Extract"))

        self.tools_tab = self._build_tools_tab(notebook)
        notebook.add(self.tools_tab, text="Tools")
        workspaces.append((self.tools_tab, "Tools"))

        self.output_tab = self._build_output_tab(notebook)
        notebook.add(self.output_tab, text="Log")
        workspaces.append((self.output_tab, "Log"))

        for idx, (widget, label) in enumerate(workspaces):
            btn = ttk.Button(
                self._ws_strip, text=label, style="Seg.TButton",
                command=lambda w=widget: self._select_workspace(w))
            if widget is not self.output_tab:       # _sync_workspace_tabs shows it when used
                btn.pack(side="left", padx=(0 if idx == 0 else 1, 0))
            self._workspace_buttons[str(widget)] = btn

        self.out_var.trace_add("write", self._on_output_var_changed)
        notebook.select(0)
        self._sync_workspace_tabs()
        notebook.bind("<<NotebookTabChanged>>", self.on_tab_changed)

        # ---- On-demand Global Job Footer (hidden when idle so viewport gets full height) ----
        self._job_divider = self._hairline(outer, "horizontal")
        self._job_divider.grid(row=3, column=0, sticky="ew")
        self._job_divider.grid_remove()

        self.job_bar = job_bar.JobBar(
            outer, self.stop, self.open_job_folder,
            lambda: self._select_workspace(self.output_tab), self.show_saved_file)
        self.job_bar.grid(row=4, column=0, sticky="ew")
        self.job_bar.grid_remove()
        self.job_bar.bind("<Unmap>", lambda _event: self._job_divider.grid_remove())
        self.job_bar.bind("<Map>", lambda _event: self._job_divider.grid())

        self._build_menus(self.menu_strip)

        for sequence, action in (
            ("<F5>", self.extract_all), ("<F6>", self.dry_run),
            ("<F7>", self.check_archives), ("<F8>", self.overwrites),
            ("<F9>", self.show_sizes), ("<F1>", self.open_readme),
            ("<question>", self.show_shortcuts),
            ("<Control-f>", self._focus_find), ("<Control-F>", self._focus_find),
            ("<Control-b>", self.browse_assets), ("<Control-B>", self.browse_assets),
            ("<Control-o>", self.browse_install), ("<Control-O>", self.browse_install),
            ("<Control-d>", self.toggle_favorite), ("<Control-D>", self.toggle_favorite),
            ("<Control-z>", lambda: self.browser.undo_scene_change()),
            ("<Control-Z>", lambda: self.browser.undo_scene_change()),
            ("<Control-c>", lambda: self.browser.copy_picture()),
            ("<Control-C>", lambda: self.browser.copy_picture()),
            ("<Alt-Left>", lambda: self.browser.go_through(-1)),
            ("<Alt-Right>", lambda: self.browser.go_through(1)),
            ("<Control-q>", self.on_close), ("<Control-Q>", self.on_close),
            ("<KeyPress-i>", lambda: self.browser.toggle_about()),
            ("<Escape>", self.escape), ("<F11>", self.toggle_full_view),
        ):
            self.bind_all(sequence, lambda event, f=action: self._hotkey(event, f))
        self._focus_ring = FocusRing(self, lambda: self.colors["fg"])
        self._failure_unseen = False
        self.bind("<FocusIn>", self._job_seen, add="+")
        # Also while typing: there Tk would delete the rest of the line instead.
        for where in ("all", "TEntry", "Entry", "TCombobox", "TSpinbox", "Text"):
            for sequence in ("<Control-k>", "<Control-K>"):
                self.bind_class(where, sequence, self.find_anything)
        # Warm the persisted asset index in the background so the first Assets
        # click does not pay the cache-load/filter cost. Cold indexes are not
        # parsed during startup.
        self._prewarm_after_id = self.after(1200, self._prewarm_assets)

    def _prewarm_assets(self):
        if "--smoke" in sys.argv:
            return
        browser = getattr(self, "browser", None)
        if (browser is None or browser.loaded or browser.scanning
                or not getattr(self, "install_path", "")):
            return
        try:
            if browser.has_cached_index():
                debug_tools.log("gui", "asset index prewarm")
                browser.scan()
        except Exception as exc:  # noqa: BLE001
            debug_tools.exception(
                "gui", (type(exc), exc, exc.__traceback__),
                action="prewarm asset index")

    def _section_card(self, parent, title, badge_text=""):
        """Anno Editor-style elevated surface card with crisp section heading and 1px hairline."""
        outer = ttk.Frame(parent, style="Card.TFrame")
        outer.columnconfigure(0, weight=1)
        outer.rowconfigure(2, weight=1)
        head = ttk.Frame(outer, style="Panel.TFrame", padding=(10, 6))
        head.grid(row=0, column=0, sticky="ew")
        ttk.Label(head, text=title, style="PaneHeading.TLabel").pack(side="left")
        badge = None
        if badge_text is not None and badge_text != "":
            badge = ttk.Label(head, text=badge_text, style="BadgeSoft.TLabel")
            badge.pack(side="right")
        self._hairline(outer, "horizontal").grid(row=1, column=0, sticky="ew")
        body = ttk.Frame(outer, style="Panel.TFrame", padding=(10, 8))
        body.grid(row=2, column=0, sticky="nsew")
        if badge is not None:
            return outer, body, badge
        return outer, body

    def _build_extract_tab(self, parent):
        tab = ttk.Frame(parent, padding=0)
        tab.columnconfigure(0, weight=1)
        tab.rowconfigure(2, weight=1)

        # ---- Top Output Folder Strip ----
        out_strip = ttk.Frame(tab, style="Strip.TFrame", padding=(10, 5))
        out_strip.grid(row=0, column=0, sticky="ew")
        out_strip.columnconfigure(1, weight=1)
        ttk.Label(out_strip, text="Save to", style="StripSoft.TLabel").grid(
            row=0, column=0, sticky="w", padx=(0, 8))
        self.out_entry = ttk.Entry(out_strip, textvariable=self.out_var)
        self.out_entry.grid(row=0, column=1, sticky="ew")
        ttk.Button(out_strip, text="Browse…", style="Compact.TButton", command=self.browse_out).grid(
            row=0, column=2, padx=(6, 0))
        ttk.Button(out_strip, text="Open", style="Compact.TButton", command=self.open_output).grid(
            row=0, column=3, padx=(4, 0))
        self._hairline(tab, "horizontal").grid(row=1, column=0, sticky="ew")

        # ---- Main 2-column card workspace ----
        body = ttk.Frame(tab, padding=(10, 10))
        body.grid(row=2, column=0, sticky="nsew")
        body.columnconfigure(0, weight=1, uniform="extcol")
        body.columnconfigure(1, weight=1, uniform="extcol")
        body.rowconfigure(0, weight=1)
        self._extract_columns = body

        left_col = ttk.Frame(body)
        left_col.grid(row=0, column=0, sticky="nsew", padx=(0, 6))
        left_col.columnconfigure(0, weight=1)
        left_col.rowconfigure(1, weight=1)

        right_col = ttk.Frame(body)
        right_col.grid(row=0, column=1, sticky="nsew", padx=(6, 0))
        right_col.columnconfigure(0, weight=1)
        right_col.rowconfigure(0, weight=1)

        # ---- Left Card 1: Extraction Preset ----
        mode_card, mode_box = self._section_card(left_col, "What to extract")
        mode_card.grid(row=0, column=0, sticky="ew")
        mode_box.columnconfigure(0, weight=1)

        self.extract_mode_var = tk.StringVar(value="all")
        modes = [
            ("all", "Everything",
             "The whole game with all patches applied. Very large."),
            ("changes", "Only what patches changed",
             "Files that patches added or replaced."),
            ("blender", "Everything for Blender",
             "All models, textures, props and effects the Blender add-on reads. Large."),
            ("custom", "My own selection",
             "Choose folders, file types or a ready-made profile."),
        ]
        self._extract_mode_descs = []
        for idx, (val, title, desc) in enumerate(modes):
            rb = ttk.Radiobutton(
                mode_box, text=title, value=val, variable=self.extract_mode_var,
                style="Panel.TRadiobutton", command=self._on_extract_mode_change)
            rb.grid(row=idx * 2, column=0, sticky="w", pady=(0 if idx == 0 else 4, 0))
            dl = ttk.Label(
                mode_box, text=desc, style="PanelSoft.TLabel",
                wraplength=460, justify="left")
            dl.grid(row=idx * 2 + 1, column=0, sticky="ew", padx=(22, 0), pady=(0, 2))
            self._extract_mode_descs.append(dl)

        def _wrap_mode_descs(event=None):
            w = max(240, (getattr(event, "width", 0) or mode_box.winfo_width()) - 42)
            for lbl in self._extract_mode_descs:
                try:
                    lbl.configure(wraplength=w)
                except tk.TclError:
                    pass

        mode_box.bind("<Configure>", _wrap_mode_descs)

        # ---- Left Card 2: Write & Post-Processing Options ----
        opt_card, opt_box = self._section_card(body, "More options")
        opt_box.columnconfigure(1, weight=1)

        self.overwrite_var = tk.StringVar(value="always")
        self.convert_to_var = tk.StringVar(value="keep .dds")
        self.convert_alpha_var = tk.StringVar(value="none")
        self.delete_dds_var = tk.BooleanVar(value=False)
        self.verify_after_var = tk.BooleanVar(value=False)
        self.unpack_a7m_var = tk.BooleanVar(value=False)

        ttk.Label(opt_box, text="Existing files", style="PanelSoft.TLabel").grid(
            row=0, column=0, sticky="w", pady=4, padx=(0, 10))
        ow_combo = ttk.Combobox(
            opt_box, textvariable=self.overwrite_var, state="readonly",
            values=["always (overwrite)", "never (skip existing / resume)", "newer (if archive is newer)"])
        ow_combo.current(0)
        ow_combo.grid(row=0, column=1, columnspan=2, sticky="ew", pady=4)
        ow_combo.bind("<<ComboboxSelected>>", lambda _e: self._on_extract_mode_change())

        ttk.Label(opt_box, text="Convert textures", style="PanelSoft.TLabel").grid(
            row=1, column=0, sticky="w", pady=4, padx=(0, 10))
        conv_combo = ttk.Combobox(
            opt_box, textvariable=self.convert_to_var, state="readonly",
            values=["keep .dds", "png", "tga", "jpg", "bmp"])
        conv_combo.grid(row=1, column=1, sticky="ew", pady=4)
        conv_combo.bind("<<ComboboxSelected>>", lambda _e: self._on_extract_mode_change())

        alpha_frame = ttk.Frame(opt_box, style="Panel.TFrame")
        alpha_frame.grid(row=1, column=2, sticky="e", padx=(10, 0), pady=4)
        ttk.Label(alpha_frame, text="Alpha", style="PanelSoft.TLabel").pack(side="left", padx=(0, 6))
        alpha_combo = ttk.Combobox(
            alpha_frame, textvariable=self.convert_alpha_var, state="readonly", width=11,
            values=["none", "separate", "premultiply"])
        alpha_combo.pack(side="left")
        alpha_combo.bind("<<ComboboxSelected>>", lambda _e: self._on_extract_mode_change())
        self._option_widgets = {"alpha": alpha_combo}

        checks = ttk.Frame(opt_box, style="Panel.TFrame")
        checks.grid(row=2, column=0, columnspan=3, sticky="ew", pady=(8, 0))
        checks.columnconfigure(0, weight=1)
        checks.columnconfigure(1, weight=1)
        for ci, (text, var) in enumerate((
            ("Open the folder when done", self.open_after),
            ("Trial run (only count, save nothing)", self.dry_var),
            ("Verify extracted files", self.verify_after_var),
            ("Unpack .a7m islands (FileDBReader)", self.unpack_a7m_var),
            ("Delete .dds after converting", self.delete_dds_var),
            ("List every file in the log", self.files_var),
        )):
            check = ttk.Checkbutton(
                checks, text=text, variable=var, style="Panel.TCheckbutton",
                command=self._on_extract_mode_change)
            check.grid(row=ci // 2, column=ci % 2, sticky="w", padx=(0, 8), pady=2)
            if var is self.delete_dds_var:
                self._option_widgets["delete_dds"] = check
            elif var is self.verify_after_var:
                self._option_widgets["verify"] = check

        # ---- Right Card: Custom Filters ----
        custom_card, custom_box = self._section_card(right_col, "My own selection")
        custom_card.grid(row=0, column=0, sticky="nsew")
        custom_box.columnconfigure(1, weight=1)
        custom_box.rowconfigure(3, weight=2)
        custom_box.rowconfigure(4, weight=1)

        ttk.Label(custom_box, text="Profile", style="PanelSoft.TLabel").grid(
            row=0, column=0, sticky="w", pady=3, padx=(0, 10))
        self.profile_var = tk.StringVar(value="(none)")
        prof_combo = ttk.Combobox(
            custom_box, textvariable=self.profile_var, state="readonly",
            values=["(none)", *core.PROFILE_ORDER])
        drop_lists.explain(prof_combo, drop_lists.profile_notes(core.PROFILES))
        prof_combo.grid(row=0, column=1, sticky="ew", pady=3)
        prof_combo.bind("<<ComboboxSelected>>", self._on_profile_pick)

        self.profile_desc_label = ttk.Label(
            custom_box, text="Pick a ready-made profile, or name folders (one per line) and file types below.",
            style="PanelSoft.TLabel", wraplength=440)
        self.profile_desc_label.grid(row=1, column=0, columnspan=2, sticky="w", pady=(0, 6))

        quick_dirs = ttk.Frame(custom_box, style="Panel.TFrame")
        quick_dirs.grid(row=2, column=0, columnspan=2, sticky="ew", pady=(0, 6))
        self._quick_dirs = quick_dirs
        self._fill_quick_dirs()

        ttk.Label(custom_box, text="Folders", style="PanelSoft.TLabel").grid(
            row=3, column=0, sticky="nw", pady=4, padx=(0, 10))
        inc_wrap = ttk.Frame(custom_box, style="Panel.TFrame")
        inc_wrap.grid(row=3, column=1, sticky="nsew", pady=4)
        inc_wrap.columnconfigure(0, weight=1)
        inc_wrap.rowconfigure(0, weight=1)
        self.include_text = tk.Text(
            inc_wrap, height=2, width=28, bg=INPUT, fg=FG, insertbackground=FG,
            borderwidth=0, highlightthickness=1, highlightbackground=BORDER,
            highlightcolor=ACCENT, font="TkFixedFont", wrap="none",
            selectbackground=SELECTED, selectforeground=FG)
        self.include_text.grid(row=0, column=0, sticky="nsew")
        inc_sb = ttk.Scrollbar(inc_wrap, orient="vertical", command=self.include_text.yview)
        inc_sb.grid(row=0, column=1, sticky="ns")
        self.include_text.configure(yscrollcommand=inc_sb.set)
        self.include_text.bind("<KeyRelease>", lambda _e: self._touch_custom())
        self._text_widgets.append(self.include_text)

        ttk.Label(custom_box, text="Leave out", style="PanelSoft.TLabel").grid(
            row=4, column=0, sticky="nw", pady=4, padx=(0, 10))
        exc_wrap = ttk.Frame(custom_box, style="Panel.TFrame")
        exc_wrap.grid(row=4, column=1, sticky="nsew", pady=4)
        exc_wrap.columnconfigure(0, weight=1)
        exc_wrap.rowconfigure(0, weight=1)
        self.exclude_text = tk.Text(
            exc_wrap, height=2, width=32, bg=INPUT, fg=FG, insertbackground=FG,
            borderwidth=0, highlightthickness=1, highlightbackground=BORDER,
            highlightcolor=ACCENT, font="TkFixedFont", wrap="none",
            selectbackground=SELECTED, selectforeground=FG)
        self.exclude_text.grid(row=0, column=0, sticky="nsew")
        exc_sb = ttk.Scrollbar(exc_wrap, orient="vertical", command=self.exclude_text.yview)
        exc_sb.grid(row=0, column=1, sticky="ns")
        self.exclude_text.configure(yscrollcommand=exc_sb.set)
        self.exclude_text.bind("<KeyRelease>", lambda _e: self._touch_custom())
        self._text_widgets.append(self.exclude_text)

        filters_row = ttk.Frame(custom_box, style="Panel.TFrame")
        filters_row.grid(row=5, column=0, columnspan=2, sticky="ew", pady=(6, 0))
        filters_row.columnconfigure(1, weight=1)
        filters_row.columnconfigure(3, weight=1)
        ttk.Label(filters_row, text="File types", style="PanelSoft.TLabel").grid(row=0, column=0, sticky="w")
        self.custom_ext_var = tk.StringVar()
        ext_e = ttk.Entry(filters_row, textvariable=self.custom_ext_var)
        ext_e.grid(row=0, column=1, sticky="ew", padx=(6, 10))
        EntryHint(ext_e, self.custom_ext_var, "dds,cfg,rdm")
        ext_e.bind("<KeyRelease>", lambda _e: self._touch_custom())
        ttk.Label(filters_row, text="Leave out", style="PanelSoft.TLabel").grid(row=0, column=2, sticky="w")
        self.custom_skip_ext_var = tk.StringVar()
        sext_e = ttk.Entry(filters_row, textvariable=self.custom_skip_ext_var)
        sext_e.grid(row=0, column=3, sticky="ew", padx=(6, 0))
        sext_e.bind("<KeyRelease>", lambda _e: self._touch_custom())

        filters_row2 = ttk.Frame(custom_box, style="Panel.TFrame")
        filters_row2.grid(row=6, column=0, columnspan=2, sticky="ew", pady=(6, 0))
        filters_row2.columnconfigure(1, weight=1)
        ttk.Label(filters_row2, text="Archives", style="PanelSoft.TLabel").grid(row=0, column=0, sticky="w")
        self.custom_archive_var = tk.StringVar()
        arch_e = ttk.Entry(filters_row2, textvariable=self.custom_archive_var)
        arch_e.grid(row=0, column=1, sticky="ew", padx=(6, 10))
        EntryHint(arch_e, self.custom_archive_var, "zz_patchfiles*")
        arch_e.bind("<KeyRelease>", lambda _e: self._touch_custom())
        self.custom_changed_var = tk.BooleanVar(value=False)
        ttk.Checkbutton(
            filters_row2, text="Only patch changes", style="Panel.TCheckbutton",
            variable=self.custom_changed_var,
            command=self._touch_custom).grid(row=0, column=2, sticky="e")

        custom_foot = ttk.Frame(custom_box, style="Panel.TFrame")
        custom_foot.grid(row=7, column=0, columnspan=2, sticky="ew", pady=(8, 0))
        ttk.Button(custom_foot, text="Clear", style="Compact.TButton",
                   command=self._clear_custom_filters).pack(side="right")

        # ---- Bottom Command & Launch Strip ----
        self._hairline(tab, "horizontal").grid(row=3, column=0, sticky="ew")
        action_strip = ttk.Frame(tab, style="Strip.TFrame", padding=(10, 7))
        action_strip.grid(row=4, column=0, sticky="ew")
        action_strip.columnconfigure(0, weight=1)

        cmd_row = ttk.Frame(action_strip, style="Strip.TFrame")
        cmd_row.grid(row=0, column=0, sticky="ew")
        cmd_row.columnconfigure(0, weight=1)
        self._extract_cards = (left_col, right_col, opt_card, cmd_row)
        self.cmd_preview_var = tk.StringVar()
        cmd_entry = ttk.Entry(cmd_row, textvariable=self.cmd_preview_var, state="readonly")
        cmd_entry.grid(row=0, column=0, sticky="ew", padx=(0, 6))
        ttk.Button(cmd_row, text="Copy command", style="Compact.TButton",
                   command=self.copy_extract_preview).grid(row=0, column=1)

        btns = ttk.Frame(action_strip, style="Strip.TFrame")
        btns.grid(row=1, column=0, sticky="ew")
        self.start_button = ttk.Button(
            btns, text="Start extraction", command=self.run_selected_extract,
            style="CompactAccent.TButton")
        self.start_button.pack(side="left")
        self.buttons.append(self.start_button)
        self.show_more_options = tk.BooleanVar(
            value=bool(self.settings.get("extract_more_options")))
        self.more_options_button = ttk.Button(
            btns, style="Compact.TButton", command=self._toggle_more_options)
        self.more_options_button.pack(side="left", padx=(6, 0))
        self.more_options_note = ttk.Label(btns, text="", style="StripSoft.TLabel")
        self.more_options_note.pack(side="left", padx=(10, 0))
        # Reports, not part of an extraction: at the right, with More options.
        self._size_reports = ttk.Frame(btns, style="Strip.TFrame")
        for text, command in (("Profile sizes", self.show_profiles),
                              ("Folder sizes", self.show_sizes)):
            button = ttk.Button(
                self._size_reports, text=text, style="Compact.TButton", command=command)
            button.pack(side="left", padx=(6, 0))
            self.buttons.append(button)
        self.extract_mode_var.trace_add("write", lambda *_args: self._lay_out_extract())

        self._restore_extract_settings()
        self._custom_snap = self._custom_snapshot()
        self._on_extract_mode_change()
        self._lay_out_extract()
        return tab

    def _toggle_more_options(self):
        shown = not self.show_more_options.get()
        self.show_more_options.set(shown)
        self.settings["extract_more_options"] = shown
        self._lay_out_extract()

    def _lay_out_extract(self):
        """Filters only for "My own selection", the rest only with More options."""
        choices, filters, options, command = self._extract_cards
        custom = self.extract_mode_var.get() == "custom"
        more = self.show_more_options.get()
        choices.grid(row=0, column=0, sticky="nsew", padx=0,
                     columnspan=1 if custom or more else 2)
        if custom:
            filters.grid(row=0, column=1, rowspan=2, sticky="nsew", padx=(8, 0))
        else:
            filters.grid_remove()
        if not more:
            options.grid_remove()
        elif custom:        # beside the filters there is only room below the choices
            options.grid(row=1, column=0, sticky="nsew", padx=0, pady=(8, 0))
        else:
            options.grid(row=0, column=1, sticky="new", padx=(8, 0), pady=0)
        self._extract_columns.rowconfigure(0, weight=0 if custom and more else 1)
        self._extract_columns.rowconfigure(1, weight=1 if custom and more else 0)
        for label in self._extract_mode_descs:
            if custom and more:
                label.grid_remove()
            else:
                label.grid()
        if more:
            command.grid(row=0, column=0, sticky="ew", pady=(0, 6))
            self._size_reports.pack(side="right")
        else:
            command.grid_remove()
            self._size_reports.pack_forget()
        self.more_options_button.configure(
            text="Fewer options" if more else "More options…")
        self._note_changed_options()

    def _note_changed_options(self):
        """Name the options in force while their card is put away."""
        if not hasattr(self, "more_options_note"):
            return
        names = () if self.show_more_options.get() else extract_options.changed_options(
            overwrite=self.overwrite_var.get(), convert=self.convert_to_var.get(),
            alpha=self.convert_alpha_var.get(), delete_dds=self.delete_dds_var.get(),
            verify=self.verify_after_var.get(), unpack_a7m=self.unpack_a7m_var.get(),
            dry_run=self.dry_var.get())
        self.more_options_note.configure(text=extract_options.summary(names))

    # Extract-tab choices kept between sessions (settings.json "extract").
    _EXTRACT_VARS = (
        ("mode", "extract_mode_var"), ("overwrite", "overwrite_var"),
        ("convert", "convert_to_var"), ("alpha", "convert_alpha_var"),
        ("delete_dds", "delete_dds_var"), ("verify", "verify_after_var"),
        ("unpack_a7m", "unpack_a7m_var"), ("dry_run", "dry_var"),
        ("open_after", "open_after"), ("profile", "profile_var"),
        ("ext", "custom_ext_var"), ("skip_ext", "custom_skip_ext_var"),
        ("archives", "custom_archive_var"), ("changed_only", "custom_changed_var"),
    )

    def _extract_settings(self):
        data = {key: getattr(self, attr).get() for key, attr in self._EXTRACT_VARS
                if hasattr(self, attr)}
        if hasattr(self, "include_text"):
            data["by_game"] = self._game_filters.to_save(self.game)
        return data

    def _read_game_filters(self):
        return {"include": self.include_text.get("1.0", "end-1c"),
                "exclude": self.exclude_text.get("1.0", "end-1c"),
                "archives": self.custom_archive_var.get()}

    def _write_game_filters(self, fields):
        for key, widget in (("include", self.include_text), ("exclude", self.exclude_text)):
            widget.delete("1.0", "end")
            widget.insert("1.0", fields[key])
        self.custom_archive_var.set(fields["archives"])

    def _fill_quick_dirs(self):
        """The folder buttons of the game on show."""
        for old in self._quick_dirs.winfo_children():
            old.destroy()
        folders = extract_folders.FOLDERS.get(self.game, ())
        if folders:
            ttk.Label(self._quick_dirs, text="Add", style="PanelSoft.TLabel").pack(
                side="left", padx=(0, 6))
        for label, prefix in folders:
            ttk.Button(
                self._quick_dirs, text=f"+ {label}", style="Compact.TButton",
                command=lambda p=prefix: self._append_include_prefix(p),
            ).pack(side="left", padx=(0, 4))

    def _restore_extract_settings(self):
        self._game_filters = extract_folders.PerGame(
            self._read_game_filters, self._write_game_filters)
        saved = self.settings.get("extract")
        if not isinstance(saved, dict):
            return
        for key, attr in self._EXTRACT_VARS:
            if key in saved and hasattr(self, attr):
                try:
                    getattr(self, attr).set(saved[key])
                except (tk.TclError, ValueError, TypeError):
                    debug_tools.log("gui", "saved extract setting ignored", key=key,
                                    value=repr(saved[key])[:80])
        for key, widget in (("include", "include_text"), ("exclude", "exclude_text")):
            if isinstance(saved.get(key), str) and hasattr(self, widget):
                getattr(self, widget).delete("1.0", "end")
                getattr(self, widget).insert("1.0", saved[key])
        self._game_filters.restore(saved.get("by_game"), self.game)
        name = self.profile_var.get()
        if name in core.PROFILES:
            self.profile_desc_label.configure(text=f"{name}: {core.PROFILES[name].summary()}")

    def _on_profile_pick(self, _event=None):
        self.extract_mode_var.set("custom")
        name = self.profile_var.get()
        if name in core.PROFILES:
            self.profile_desc_label.configure(text=f"{name}: {core.PROFILES[name].summary()}")
        else:
            self.profile_desc_label.configure(
                text="Pick a ready-made profile, or name folders (one per line) and file types below.")
        self._on_extract_mode_change()

    def _append_include_prefix(self, prefix):
        self.extract_mode_var.set("custom")
        existing = [ln.strip() for ln in self.include_text.get("1.0", "end").splitlines() if ln.strip()]
        if prefix not in existing:
            if existing:
                self.include_text.insert("end", "\n" + prefix)
            else:
                self.include_text.insert("1.0", prefix)
        self._on_extract_mode_change()

    def _custom_snapshot(self):
        return (self.include_text.get("1.0", "end"), self.exclude_text.get("1.0", "end"),
                self.custom_ext_var.get(), self.custom_skip_ext_var.get(),
                self.custom_archive_var.get(), bool(self.custom_changed_var.get()))

    def _touch_custom(self):
        """Edits switch to Custom; Tab, arrows or Ctrl+C in a filter field do not."""
        snapshot = self._custom_snapshot()
        if snapshot == getattr(self, "_custom_snap", None):
            return
        self._custom_snap = snapshot
        self.extract_mode_var.set("custom")
        self._on_extract_mode_change()

    def _hotkey(self, event, action):
        """Global shortcuts, except where the key belongs to a text field.

        Esc in a search box or an open combobox list must not stop a job, and F5
        while typing must not start one."""
        if _is_text_input(getattr(event, "widget", None)):
            return None
        if self.proc is not None and action in (
                self.extract_all, self.dry_run, self.check_archives, self.overwrites,
                self.show_sizes):
            self.status.configure(text="a job is running; press Stop (Esc) first")
            return "break"
        action()
        return "break"

    def escape(self):
        """Esc puts a hint away or leaves full screen first; otherwise it stops
        a running job."""
        if tooltip.dismiss():
            return
        if self.full_view:
            self.toggle_full_view()
        else:
            self.stop()

    def toggle_full_view(self):
        """Full screen with only the 3D view and its player bar, and back."""
        browser = self.browser
        if not self.full_view and (
                browser is None or browser.mesh_viewer is None
                or self.notebook.select() != str(browser)):
            self.status.configure(text="open a 3D model first")
            return
        self.full_view = not self.full_view
        for widget in (self.menubar, self._topbar_line):
            if self.full_view:
                widget.grid_remove()
            else:
                widget.grid()
        browser.set_full_view(self.full_view)
        try:
            self.attributes("-fullscreen", self.full_view)
        except tk.TclError as exc:
            debug_tools.log("gui", "full screen unavailable", error=str(exc))

    def _default_out(self):
        return os.path.join(os.path.expanduser("~"), "AnnoRDA", self.game)

    def _build_extract_args(self, mode=None, dry=None):
        """CLI args for the Extract tab's settings; *mode*/*dry* override the tab's."""
        out = self.out_var.get().strip() or self._default_out()
        mode = mode or self.extract_mode_var.get()
        dry = self.dry_var.get() if dry is None else dry
        args = [*self.game_args(), "--out", out]
        if mode == "changes":
            args.append("--changed-only")
        elif mode == "blender":
            args += ["--profile", "blender"]
        elif mode == "custom":
            profile = self.profile_var.get()
            if profile and profile != "(none)":
                args += ["--profile", profile]
            for widget, flag in ((self.include_text, "--include"), (self.exclude_text, "--exclude")):
                for line in widget.get("1.0", "end").splitlines():
                    line = line.strip()
                    if line:
                        args += [flag, line]
            if self.custom_ext_var.get().strip():
                args += ["--ext", self.custom_ext_var.get().strip()]
            if self.custom_skip_ext_var.get().strip():
                args += ["--skip-ext", self.custom_skip_ext_var.get().strip()]
            if self.custom_archive_var.get().strip():
                args += ["--archives", self.custom_archive_var.get().strip()]
            if self.custom_changed_var.get():
                args.append("--changed-only")

        ow_text = self.overwrite_var.get()
        if ow_text.startswith("never"):
            args += ["--overwrite", "never"]
        elif ow_text.startswith("newer"):
            args += ["--overwrite", "newer"]

        conv = self.convert_to_var.get()
        if conv in ("png", "tga", "jpg", "bmp"):
            args += ["--convert-to", conv]
            if self.convert_alpha_var.get() != "none":
                args += ["--convert-alpha", self.convert_alpha_var.get()]
            if self.delete_dds_var.get():
                args.append("--delete-dds")
            if getattr(self, "texconv_path", ""):
                args += ["--texconv", self.texconv_path]

        if self.unpack_a7m_var.get():
            args.append("--unpack-a7m")
            fdb = getattr(self, "filedb_path", "") or "auto"
            args += ["--filedb-reader", fdb]
        if dry:
            args.append("--dry-run")
        else:
            if self.verify_after_var.get():
                args.append("--verify-after")
            args += ["--progress", "json", *self.file_args()]
        return args, out

    def _sync_option_states(self):
        """Grey out options the current settings ignore."""
        widgets = getattr(self, "_option_widgets", {})
        if not widgets:
            return
        converting = self.convert_to_var.get() != "keep .dds"
        dry = self.dry_var.get()
        states = {
            "alpha": converting, "delete_dds": converting and not dry,
            "verify": not dry and self.extract_mode_var.get() != "changes",
        }
        for key, enabled in states.items():
            widget = widgets.get(key)
            if widget is None:
                continue
            try:
                if key == "alpha":
                    widget.configure(state="readonly" if enabled else "disabled")
                else:
                    widget.state(["!disabled"] if enabled else ["disabled"])
            except tk.TclError:
                pass

    def _on_extract_mode_change(self):
        self._sync_option_states()
        self._note_changed_options()
        if hasattr(self, "start_button"):
            if self.dry_var.get():
                self.start_button.configure(text="Start trial run")
            else:
                self.start_button.configure(text="Start extraction")
        if hasattr(self, "cmd_preview_var"):
            try:
                args, _ = self._build_extract_args()
                self.cmd_preview_var.set(shell_command(args))
            except Exception as exc:  # noqa: BLE001
                debug_tools.exception(
                    "gui", (type(exc), exc, exc.__traceback__),
                    action="refresh extract command preview")
                self.cmd_preview_var.set("command preview unavailable")

    def copy_extract_preview(self):
        # A filter pasted with the mouse sends no key event: read the fields now.
        self._touch_custom()
        self._on_extract_mode_change()
        cmd = self.cmd_preview_var.get().strip() if hasattr(self, "cmd_preview_var") else ""
        if cmd:
            self.clipboard_clear()
            self.clipboard_append(cmd)
            self.status.configure(text="Command line copied")

    def _clear_custom_filters(self):
        self.profile_var.set("(none)")
        self.profile_desc_label.configure(
            text="Pick a ready-made profile, or name folders (one per line) and file types below.")
        self.include_text.delete("1.0", "end")
        self.exclude_text.delete("1.0", "end")
        self.custom_ext_var.set("")
        self.custom_skip_ext_var.set("")
        self.custom_archive_var.set("")
        self.custom_changed_var.set(False)
        self._custom_snap = self._custom_snapshot()
        self._on_extract_mode_change()

    def _inspect_presets(self, game=None):
        return INSPECT_PRESETS.get(game or self.game, INSPECT_PRESETS["117"])

    def _sync_inspect_presets(self, prev_game):
        """A preset path left in Inspect Path follows the game switch."""
        if not hasattr(self, "stat_var") or prev_game == self.game:
            return
        old = dict((path, i) for i, (_l, path) in enumerate(self._inspect_presets(prev_game)))
        index = old.get(self.stat_var.get().strip())
        if index is not None:
            self.stat_var.set(self._inspect_presets()[index][1])

    def _build_tools_tab(self, parent):
        tab = ttk.Frame(parent, padding=10)
        tab.columnconfigure(0, weight=1)
        tab.rowconfigure(0, weight=1)
        self.tools_page = ScrollPage(tab)
        self.tools_page.grid(row=0, column=0, sticky="nsew")
        page = self.tools_page.inside
        page.columnconfigure(0, weight=1, uniform="toolcol")
        page.columnconfigure(1, weight=1, uniform="toolcol")
        left, right = ttk.Frame(page), ttk.Frame(page)
        for column, frame in enumerate((left, right)):
            frame.grid(row=0, column=column, sticky="new",
                       padx=(0, 6) if column == 0 else (6, 0))
            frame.columnconfigure(0, weight=1)

        # ---- Archives (More tools) ----
        inspect_card, inspect_box = self._section_card(left, "Look inside the archives")
        inspect_box.columnconfigure(1, weight=1)

        quick_row = ttk.Frame(inspect_box, style="Panel.TFrame")
        quick_row.grid(row=0, column=0, columnspan=4, sticky="ew", pady=(0, 10))
        for label, cmd, tip in (
            ("Load order", self.show_order,
             "Show archive load order and live/deleted counts from the game index."),
            ("Profiles", self.show_profiles,
             "Show named selection profiles with estimated file counts and sizes."),
            ("Folder sizes", self.show_sizes,
             "Show largest folders and files in the merged archive view."),
            ("Compare with index", self.run_diff,
             "Compare layered load order against the game index path by path."),
        ):
            b = ttk.Button(quick_row, text=label, style="Compact.TButton", command=cmd)
            b.pack(side="left", padx=(0, 5))
            self._tip(b, tip)
            self.buttons.append(b)

        ttk.Label(inspect_box, text="Find a file", style="PanelSoft.TLabel").grid(
            row=1, column=0, sticky="w", padx=(0, 8), pady=4)
        self.find_var = tk.StringVar(value="institution_01")
        find_entry = ttk.Entry(inspect_box, textvariable=self.find_var)
        find_entry.grid(row=1, column=1, sticky="ew", pady=4)
        find_entry.bind("<Return>", lambda _e: self.find_asset_inline())
        find_btn = ttk.Button(
            inspect_box, text="Find", style="Compact.TButton",
            command=self.find_asset_inline)
        find_btn.grid(row=1, column=2, padx=(5, 0), pady=4)
        self.buttons.append(find_btn)
        br_btn = ttk.Button(
            inspect_box, text="Show in Assets", style="Compact.TButton",
            command=self.find_in_browser)
        br_btn.grid(row=1, column=3, padx=(4, 0), pady=4)
        self._tip(br_btn, "Open this search query in the visual Asset Browser.")

        ttk.Label(inspect_box, text="Show layers of", style="PanelSoft.TLabel").grid(
            row=2, column=0, sticky="w", padx=(0, 8), pady=4)
        self.stat_var = tk.StringVar(value=self._inspect_presets()[0][1])
        stat_entry = ttk.Entry(inspect_box, textvariable=self.stat_var)
        stat_entry.grid(row=2, column=1, columnspan=2, sticky="ew", pady=4)
        stat_entry.bind("<Return>", lambda _e: self.inspect_path_inline())
        stat_btn = ttk.Button(
            inspect_box, text="Show", style="Compact.TButton",
            command=self.inspect_path_inline)
        stat_btn.grid(row=2, column=3, padx=(4, 0), pady=4)
        self.buttons.append(stat_btn)

        presets_row = ttk.Frame(inspect_box, style="Panel.TFrame")
        presets_row.grid(row=3, column=0, columnspan=4, sticky="ew", pady=(6, 0))
        ttk.Label(presets_row, text="Presets:", style="PanelSoft.TLabel").pack(side="left", padx=(0, 6))
        for index, (label, _vpath) in enumerate(self._inspect_presets()):
            ttk.Button(
                presets_row, text=label, style="Compact.TButton",
                command=lambda i=index: self.stat_var.set(self._inspect_presets()[i][1]),
            ).pack(side="left", padx=(0, 5))

        # ---- Bottom-Left: Verification, Integrity & Patch Reports ----
        verify_card, verify_box = self._section_card(right, "Check files")
        verify_card.grid(row=0, column=0, sticky="ew")
        verify_box.columnconfigure(0, weight=1, uniform="vcol")
        verify_box.columnconfigure(1, weight=1, uniform="vcol")

        self._expert_tools = [inspect_card]
        self._tool_buttons(verify_box, (
            ("The game's own files", "Complete and readable? Nothing is extracted.",
             "Check", self.check_archives, "F7"),
            ("Files that patches replaced", "A report with pictures of before and after.",
             "Report…", self.overwrites, "F8"),
            ("An extracted folder", "Is it the same as the installed game?",
             "Check…", self.verify_extraction, ""),
            ("Two extracted folders", "What is new, changed or gone between them?",
             "Compare…", self.compare_folders, ""),
        ), (
            ("Check for missing Blender files…", self.check_blender,
             "Has every .cfg of an extracted folder the files it names?"),
            ("Audit descriptor chains", self.audit_chains,
             "Audit the 32-byte descriptor chain and byte budget across archives."),
            ("Write checksums…", self.hash_folder,
             "Create _checksums.sha1 in an extracted folder."),
            ("Verify checksums…", self.check_hash_folder,
             "Verify an extracted folder against its _checksums.sha1 file."),
        ))
        deep = ttk.Checkbutton(
            verify_box, text="Also read sample files when checking the game files",
            style="Panel.TCheckbutton", variable=self.deep_check)
        deep.grid(row=9, column=0, columnspan=2, sticky="w", pady=(8, 0))
        self._expert_tools.append(deep)

        # ---- Top-Right: External Tools & Blender Add-on ----
        tools_card, tools_box = self._section_card(left, "Blender and converters")
        tools_card.grid(row=0, column=0, sticky="ew")
        tools_box.columnconfigure(1, weight=1)

        self.tool_labels = {}
        self.tool_badges = {}
        self._tool_tips = {}
        tool_rows = [
            ("blender", "Blender", self.locate_blender),
            ("rdm4", "rdm4", self.locate_rdm4),
            ("texconv", "texconv", self.locate_texconv),
            ("filedb", "FileDBReader", self.locate_filedb),
        ]
        for idx, (key, label, cmd) in enumerate(tool_rows):
            ttk.Label(tools_box, text=label, style="Panel.TLabel").grid(
                row=idx, column=0, sticky="w", padx=(0, 10), pady=4)
            val_lbl = ttk.Label(tools_box, text="detecting…", style="PanelSoft.TLabel", anchor="w")
            val_lbl.grid(row=idx, column=1, sticky="ew", pady=4)
            self.tool_labels[key] = val_lbl
            badge = ttk.Label(tools_box, text="…", style="PanelSoft.TLabel")
            self._tool_tips[key] = self._tip(badge, "")     # its place on the disk
            badge.grid(row=idx, column=2, padx=(8, 6), pady=4)
            self.tool_badges[key] = badge
            ttk.Button(tools_box, text="Locate…", style="Compact.TButton", command=cmd).grid(
                row=idx, column=3, pady=4)

        addon_row = ttk.Frame(tools_box, style="Panel.TFrame")
        addon_row.grid(row=len(tool_rows), column=0, columnspan=4, sticky="ew", pady=(10, 0))
        self.addon_status_label = ttk.Label(
            addon_row, text="Blender add-on: checking…", style="PanelSoft.TLabel")
        self.addon_status_label.pack(side="left")

        addon_btns = ttk.Frame(tools_box, style="Panel.TFrame")
        addon_btns.grid(row=len(tool_rows) + 1, column=0, columnspan=4, sticky="ew", pady=(8, 0))
        addon_btn = ttk.Button(
            addon_btns, text="Set up add-on",
            command=self.setup_blender_addon, style="CompactAccent.TButton")
        addon_btn.pack(side="left")
        self.addon_setup_button = addon_btn
        self.buttons.append(addon_btn)
        ttk.Button(
            addon_btns, text="Look again", style="Compact.TButton",
            command=self.refresh_tool_status).pack(side="left", padx=(6, 0))
        self.launch_blender_button = ttk.Button(
            addon_btns, text="Launch Blender", style="Compact.TButton",
            command=self.launch_blender_empty)
        self.launch_blender_button.pack(side="right")
        self.buttons.append(self.launch_blender_button)

        # ---- Bottom-Right: Folders, Cache & Diagnostics ----
        maint_card, maint_box = self._section_card(right, "If something goes wrong")
        maint_card.grid(row=1, column=0, sticky="ew", pady=(12, 0))
        self._tool_buttons(maint_box, (
            ("Test the app", "Its programs, the game's files, 3D view and sound.",
             "Test", self.run_system_health_check, ""),
            ("Report for a bug", "Saves what is needed to find the fault.",
             "Write", self.write_diagnostics, ""),
        ), (
            ("Open debug log", self.open_debug_log, "Open logs/debug.log."),
            ("Open last asset trace", self.open_last_trace,
             "The last opened asset's trace: problems first, then every step."),
            ("Open reports folder", self.open_reports_folder, "Saved HTML reports."),
            ("Open cache folder", self.open_cache_folder,
             "The local index and preview cache."),
            ("Clear caches", self.clear_browser_cache,
             "Clear archive indexes, material maps, converted previews and the pictures of the start "
             "screen. They are rebuilt when needed."),
        ), lock=False)

        self._hairline(tab, "horizontal").grid(row=1, column=0, sticky="ew", pady=(8, 8))
        self.show_expert_tools = tk.BooleanVar(value=bool(self.settings.get("show_expert_tools")))
        self.expert_tools_button = ttk.Button(
            tab, style="Compact.TButton", command=self._toggle_expert_tools)
        self.expert_tools_button.grid(row=2, column=0, sticky="w")
        inspect_card.grid(row=1, column=0, sticky="ew", pady=(12, 0))
        self._lay_out_tools()
        return tab

    def _tool_buttons(self, box, usual, expert, lock=True):
        """*usual*: ``(name, what it does, button, command, key)``, a line each;
        *expert*: ``(label, command, tip)`` in two columns, only with More tools.
        *lock*: greyed out while a job runs."""
        box.columnconfigure(0, weight=1, uniform="tools")
        box.columnconfigure(1, weight=1, uniform="tools")
        rows = ttk.Frame(box, style="Panel.TFrame")
        rows.grid(row=0, column=0, columnspan=2, sticky="ew")
        rows.columnconfigure(0, weight=1)
        for index, (name, does, label, command, key) in enumerate(usual):
            words = ttk.Frame(rows, style="Panel.TFrame")
            words.grid(row=index, column=0, sticky="ew", pady=5)
            ttk.Label(words, text=name, style="Panel.TLabel").pack(anchor="w")
            line = ttk.Label(words, text=does, style="PanelSoft.TLabel", justify="left")
            line.pack(anchor="w")
            words.bind("<Configure>",
                       lambda event, label=line: label.configure(wraplength=event.width))
            button = ttk.Button(rows, text=label, style="Compact.TButton", command=command)
            button.grid(row=index, column=1, sticky="ew", padx=(12, 0))
            self._tip(button, f"{name}: {label.rstrip('…').lower()}" + (f" ({key})" if key else ""))
            if lock:
                self.buttons.append(button)
        for index, (label, command, tip) in enumerate(expert):
            row, column = divmod(index, 2)
            button = ttk.Button(box, text=label, style="Compact.TButton", command=command)
            button.grid(row=row + 1, column=column, sticky="ew", pady=3,
                        padx=(0, 4) if column == 0 else (4, 0))
            self._tip(button, tip)
            if lock:
                self.buttons.append(button)
            self._expert_tools.append(button)

    def _toggle_expert_tools(self):
        shown = not self.show_expert_tools.get()
        self.show_expert_tools.set(shown)
        self.settings["show_expert_tools"] = shown
        self._lay_out_tools()

    def _lay_out_tools(self):
        shown = self.show_expert_tools.get()
        for widget in self._expert_tools:
            if shown:
                widget.grid()
            else:
                widget.grid_remove()
        self.expert_tools_button.configure(text="Fewer tools" if shown else "More tools…")

    def _select_output_page(self, index):
        try:
            self.output_notebook.select(index)
        except tk.TclError:
            return
        self._sync_output_tabs()

    def _sync_output_tabs(self):
        try:
            current = self.output_notebook.index("current")
        except tk.TclError:
            return
        for idx, btn in getattr(self, "_output_tab_buttons", {}).items():
            try:
                btn.configure(style="SegActive.TButton" if idx == current else "Seg.TButton")
            except tk.TclError:
                pass

    def _build_output_tab(self, parent):
        tab = ttk.Frame(parent, padding=0)
        tab.columnconfigure(0, weight=1)
        tab.rowconfigure(2, weight=1)

        # ---- Single 32px Strip: Console/Stream switcher + Actions + Find ----
        bar = ttk.Frame(tab, style="Strip.TFrame", padding=(8, 4))
        bar.grid(row=0, column=0, sticky="ew")

        seg_wrap = ttk.Frame(bar, style="SegWrap.TFrame", padding=1)
        seg_wrap.pack(side="left", padx=(0, 10))
        self._output_tab_buttons = {}
        for idx, title in enumerate(("Messages", "Files")):
            btn = ttk.Button(
                seg_wrap, text=title,
                style="SegActive.TButton" if idx == 0 else "Seg.TButton",
                command=lambda i=idx: self._select_output_page(i))
            btn.pack(side="left", padx=(0 if idx == 0 else 1, 0))
            self._output_tab_buttons[idx] = btn

        ttk.Button(bar, text="Clear", style="Compact.TButton", command=self.clear_log).pack(side="left")
        ttk.Button(bar, text="Save…", style="Compact.TButton",
                   command=self.save_log).pack(side="left", padx=(5, 0))
        self.log_wrap_var = tk.BooleanVar(value=False)
        ttk.Checkbutton(
            bar, text="Wrap lines", style="Panel.TCheckbutton",
            variable=self.log_wrap_var, command=self._toggle_log_wrap
        ).pack(side="left", padx=(10, 0))

        self.log_find_var = tk.StringVar()
        search_frame = ttk.Frame(bar, style="Strip.TFrame")
        search_frame.pack(side="right")
        ttk.Label(search_frame, text="Find", style="StripSoft.TLabel").pack(side="left", padx=(0, 6))
        log_search = ttk.Entry(search_frame, textvariable=self.log_find_var, width=22)
        log_search.pack(side="left")
        self.log_search_entry = log_search
        log_search.bind("<Return>", lambda _e: self.find_in_log())
        ttk.Button(search_frame, text="Next", style="Compact.TButton",
                   command=self.find_in_log).pack(side="left", padx=(5, 0))

        self._hairline(tab, "horizontal").grid(row=1, column=0, sticky="ew")

        self.output_notebook = ttk.Notebook(tab, style="Hidden.TNotebook")
        self.output_notebook.grid(row=2, column=0, sticky="nsew")

        def make_text_page(title):
            frame = ttk.Frame(self.output_notebook)
            frame.columnconfigure(0, weight=1)
            frame.rowconfigure(0, weight=1)
            widget = tk.Text(
                frame, bg=LOG_BG, fg=FG, insertbackground=FG,
                font="TkFixedFont", wrap="none", borderwidth=0,
                highlightthickness=0, padx=10, pady=8, height=10, state="disabled",
                selectbackground=SELECTED, selectforeground=FG)
            widget.grid(row=0, column=0, sticky="nsew")
            yscroll = ttk.Scrollbar(frame, orient="vertical", command=widget.yview)
            yscroll.grid(row=0, column=1, sticky="ns")
            xscroll = ttk.Scrollbar(frame, orient="horizontal", command=widget.xview)
            xscroll.grid(row=1, column=0, sticky="ew")
            widget.configure(yscrollcommand=yscroll.set, xscrollcommand=xscroll.set)
            self.output_notebook.add(frame, text=title)
            self._text_widgets.append(widget)
            return widget

        self.log = make_text_page("Messages")
        self.files_text = make_text_page("Files")
        for page in (self.log, self.files_text):    # read only, yet Tab scrolls there
            page.configure(takefocus=1)
            page.ringed = True
        self._style_log_tags()
        self.output_notebook.bind("<<NotebookTabChanged>>", lambda _e: self._sync_output_tabs())

        self._hairline(tab, "horizontal").grid(row=3, column=0, sticky="ew")
        summary_bar = ttk.Frame(tab, style="MenuBar.TFrame", padding=(8, 3))
        summary_bar.grid(row=4, column=0, sticky="ew")
        self.output_summary_label = ttk.Label(
            summary_bar,
            text="Extractions and checks write here.",
            style="MenuBarSoft.TLabel", anchor="w")
        self.output_summary_label.pack(side="left", fill="x", expand=True)
        return tab

    def _build_menus(self, menubar):
        """Everything that is not needed all the time, behind one button."""
        menu = tk.Menu(self, tearoff=0)
        menu.add_command(label="Find anything…", command=self.find_anything, accelerator="Ctrl+K")
        menu.add_separator()
        menu.add_command(label="Open output folder", command=self.open_output)
        menu.add_command(label="Choose output folder…", command=self.browse_out)
        menu.add_command(label="Open Blender project…", command=self.open_blender_project)
        menu.add_separator()

        run_menu = tk.Menu(menu, tearoff=0)
        # The names of the Extract and Tools tabs, in their order.
        for entry in (
            ("Extract everything", self.extract_all, "F5"),
            ("Extract what patches changed", self.extract_changes, ""),
            ("Extract everything for Blender", self.extract_blender_all, ""),
            ("My own selection…", self.custom_extraction, ""),
            ("Trial run", self.dry_run, "F6"),
            None,
            ("Check the game files", self.check_archives, "F7"),
            ("Check an extraction…", self.verify_extraction, ""),
            ("Patched files…", self.overwrites, "F8"),
            ("Check the object in Blender", self.run_blender_check, ""),
            None,
            ("Folder sizes", self.show_sizes, "F9"),
            ("Load order", self.show_order, ""),
            ("Profiles", self.show_profiles, ""),
            ("Audit descriptor chains", self.audit_chains, ""),
        ):
            if entry is None:
                run_menu.add_separator()
                continue
            label, command, accelerator = entry
            run_menu.add_command(label=label, command=command, accelerator=accelerator)
        menu.add_cascade(label="Extract and check", menu=run_menu)

        programs_menu = tk.Menu(menu, tearoff=0)
        programs_menu.add_command(label="Choose game folder…", command=self.browse_install,
                                  accelerator="Ctrl+O")
        programs_menu.add_command(label="Find installed games again", command=self.refresh_installs)
        programs_menu.add_separator()
        programs_menu.add_command(label="Locate Blender…", command=self.locate_blender)
        programs_menu.add_command(label="Locate rdm4…", command=self.locate_rdm4)
        programs_menu.add_command(label="Locate texconv…", command=self.locate_texconv)
        programs_menu.add_command(label="Locate FileDBReader…", command=self.locate_filedb)
        menu.add_cascade(label="Games and programs", menu=programs_menu)

        view_menu = tk.Menu(menu, tearoff=0)
        self.theme_var = tk.StringVar(value=self.theme)
        theme_menu = tk.Menu(view_menu, tearoff=0)
        for name, label in (("dark", "Dark"), ("light", "Light"), ("contrast", "High contrast")):
            theme_menu.add_radiobutton(
                label=label, value=name, variable=self.theme_var,
                command=lambda n=name: self.apply_theme(n))
        view_menu.add_cascade(label="Theme", menu=theme_menu)
        self.large_var = tk.BooleanVar(value=self.large_text)
        view_menu.add_checkbutton(label="Larger text", variable=self.large_var,
                                  command=self.apply_fonts)
        view_menu.add_separator()
        view_menu.add_command(label="Reset window position", command=self.reset_window)
        menu.add_cascade(label="Appearance", menu=view_menu)

        help_menu = tk.Menu(menu, tearoff=0)
        help_menu.add_command(label="Read the manual", command=self.open_readme, accelerator="F1")
        help_menu.add_command(label="Keyboard shortcuts", command=self.show_shortcuts,
                              accelerator="?")
        help_menu.add_separator()
        help_menu.add_command(label="Test the app", command=self.run_system_health_check)
        help_menu.add_command(label="Write a report", command=self.write_diagnostics)
        help_menu.add_separator()
        help_menu.add_command(label="About", command=self.about)

        log_menu = tk.Menu(menu, tearoff=0)
        log_menu.add_command(label="Extractions and checks",
                             command=lambda: self._select_workspace(self.output_tab))
        log_menu.add_command(label="Copy last command", command=self.copy_command)
        log_menu.add_separator()
        log_menu.add_command(label="Warnings and errors", command=self.open_problems_log)
        log_menu.add_command(label="Everything (debug log)", command=self.open_debug_log)
        log_menu.add_command(label="The last opened object", command=self.open_last_trace)
        log_menu.add_command(label="Folder of all objects opened", command=self.open_trace_folder)
        menu.add_cascade(label="Logs", menu=log_menu)
        menu.add_cascade(label="Help", menu=help_menu)
        menu.add_separator()
        menu.add_command(label="Quit", command=self.on_close, accelerator="Ctrl+Q")

        self.menu = menu
        self.menu_objects = {"File": menu, "Run": run_menu, "View": view_menu, "Help": help_menu}
        self.menu_button = ttk.Button(
            menubar, text="☰", width=3, style="Menu.TButton",
            command=lambda: self.open_menu("File"))
        self.menu_button.pack(side="left", padx=(2, 0), pady=1)
        self._tip(self.menu_button, "Menu: output folder, extraction, programs, appearance, help (Alt+F)")
        for letter, title in (("f", "File"), ("r", "Run"), ("v", "View"), ("h", "Help")):
            self.bind_all(f"<Alt-{letter}>", lambda _e, name=title: self.open_menu(name))
            self.bind_all(f"<Alt-{letter.upper()}>", lambda _e, name=title: self.open_menu(name))
        self.paint_menu(menu)

    @staticmethod
    def _format_install_labels(installs):
        counts = {}
        for game, _path in installs:
            counts[game] = counts.get(game, 0) + 1
        labels = []
        for game, path in installs:
            title = core.GAME_LABELS.get(game, game)
            if counts.get(game, 0) > 1:
                leaf = os.path.basename(os.path.normpath(path))
                labels.append(f"{title} ({leaf})")
            else:
                labels.append(title)
        return labels

    # ---------------------------------------------------------------- installs
    def refresh_installs(self):
        self.installs = discover_installs()
        labels = self._format_install_labels(self.installs)
        self.install_box["values"] = labels
        if self.installs:
            index = 0
            if self.saved_install:
                saved = os.path.normcase(os.path.realpath(self.saved_install))
                for position, (_, path) in enumerate(self.installs):
                    if os.path.normcase(os.path.realpath(path)) == saved:
                        index = position
                        break
            else:
                for position, (game, _) in enumerate(self.installs):
                    if game == self.game:
                        index = position
                        break
            self.install_box.current(index)
            self.on_install()
        else:
            self.install_box.set("No game found")
            if getattr(self, "browser", None) is not None:
                self.browser.show_no_game()

    def on_install(self, _event=None):
        index = self.install_box.current()
        if 0 <= index < len(self.installs):
            prev_game = self.game
            self.game, self.install_path = self.installs[index]
            tip = getattr(self, "_install_tip", None)
            if tip is not None:
                tip.text = f"{core.GAME_LABELS.get(self.game, self.game)}\n{self.install_path}"
            cur_out = self.out_var.get().strip()
            prev_default = os.path.join(os.path.expanduser("~"), "AnnoRDA", prev_game)
            if not cur_out or (os.path.normcase(os.path.normpath(cur_out))
                               == os.path.normcase(os.path.normpath(prev_default))):
                self.out_var.set(os.path.join(os.path.expanduser("~"), "AnnoRDA", self.game))
            self._sync_inspect_presets(prev_game)
            if hasattr(self, "_game_filters"):
                self._game_filters.switch(prev_game, self.game)
                self._custom_snap = self._custom_snapshot()
                self._fill_quick_dirs()
            browser = getattr(self, "browser", None)
            if browser is not None:
                browser.invalidate()
                # Switching game must actually reload that game's index.
                try:
                    if self.notebook.select() == str(browser):
                        self.status.configure(text="indexing…")
                        if getattr(self, "_rescan_after_id", None):
                            try:
                                self.after_cancel(self._rescan_after_id)
                            except tk.TclError:
                                pass
                        self._rescan_after_id = self.after(100, browser.scan)
                except tk.TclError as exc:
                    # Window closing; the browser is invalidated and rescans when shown.
                    debug_tools.log("gui", "rescan after game switch not scheduled",
                                    error=str(exc))
            self._on_extract_mode_change()
            debug_tools.log("gui", "game switched", game=self.game,
                            install=self.install_path)

    def browse_install(self):
        path = filedialog.askdirectory(title="Game folder (the folder that contains maindata)")
        if not path:
            return
        if os.path.basename(os.path.normpath(path)).lower() == "maindata" and os.path.isdir(path):
            path = os.path.dirname(os.path.normpath(path))
        maindata = os.path.join(path, "maindata")
        if not os.path.isdir(maindata):
            if ask.choose(
                    self, "This is not a game folder",
                    f"{path}\n\nA game folder has a folder named \"maindata\" in it.",
                    (("Choose another…", True), ask.CANCEL)):
                self.browse_install()
            return
        abs_path = os.path.abspath(path)
        real_new = os.path.normcase(os.path.realpath(abs_path))
        for idx, (_g, existing) in enumerate(self.installs):
            if os.path.normcase(os.path.realpath(existing)) == real_new:
                self.install_box.current(idx)
                self.on_install()
                return
        try:
            game = core.Install._guess_game(maindata)
        except core.ExtractError as exc:
            game = ask.choose(
                self, "Which game is this?", f"{abs_path}\n\nIt was not recognised: {exc}",
                (*((label, key) for key, label in core.GAME_LABELS.items()), ask.CANCEL))
            if game is None:
                return
        self.installs.append((game, abs_path))
        self.install_box["values"] = self._format_install_labels(self.installs)
        self.install_box.current(len(self.installs) - 1)
        self.on_install()

    def browse_out(self):
        path = filedialog.askdirectory(title="Extract into…")
        if path:
            self.out_var.set(path)

    # ---------------------------------------------------------------- helpers
    def game_args(self):
        args = ["--game", self.game]
        if self.install_path:
            args += ["--game-dir", self.install_path]
        return args

    def need_install(self):
        if not self.install_path:
            if ask.choose(self, "No game folder is chosen yet",
                          "It is the folder of the installed game.",
                          (("Choose game folder…", True), ask.CANCEL)):
                self.browse_install()
        return bool(self.install_path)

    def file_args(self):
        return ["--progress-files"] if self.files_var.get() else []

    def need_out(self):
        """The output folder; an empty field takes the default the CLI preview shows."""
        value = self.out_var.get().strip()
        if not value:
            value = self._default_out()
            self.out_var.set(value)
        return value

    def start(self, args, title, out_dir=None, action=None, trace_id=None, show=()):
        """*show*: the game paths this is about; their folder opens at the end."""
        if self.proc is not None:
            self.status.configure(text="A job is running; press Stop (Esc) first")
            return
        trace_id = trace_id or debug_tools.new_trace("job")
        self._active_job_trace = trace_id
        debug_tools.log("extract", "start", trace_id=trace_id, title=title,
                        args=args, out_dir=out_dir or "")
        self.log.configure(state="normal")
        self.log.delete("1.0", "end")
        self.last_command = shell_command(args)
        self.log.insert("end", f"$ {self.last_command}\n\n", "log_cmd")
        self.log.configure(state="disabled")
        self.title(f"{TITLE} — {title}")
        self.status.configure(text="")
        self._job_name = title[:1].upper() + title[1:]
        self._stopped = False
        self._job_problem = ""
        self._last_done = 0
        self._last_bytes = 0
        self._last_rate = 0
        self._total = 0
        self.files_text.configure(state="normal")
        self.files_text.delete("1.0", "end")
        self.files_text.configure(state="disabled")

        # An extraction leaves the user where they are: the job bar tells how it
        # goes. The other jobs answer in the log. Its Files page only when every
        # file is listed.
        if out_dir is None:
            self.notebook.select(self.output_tab)
        if "--progress-files" in args:
            self.output_notebook.select(1)
        else:
            self.output_notebook.select(0)

        self.job_bar.begin(self._job_name, details=out_dir is not None)
        long_job.keep_awake(True)
        self._taskbar.state(long_job.UNKNOWN)
        self._started = time.time()
        if getattr(self, "_tick_id", None):
            self.after_cancel(self._tick_id)
        self._tick_id = self.after(500, self._tick)
        self._last_title = title
        if hasattr(self, "output_summary_label"):
            self.output_summary_label.configure(text="")
        for button in self.buttons:
            button.configure(state="disabled")
        self._out_dir = out_dir
        self._show_paths = show
        creation = no_window_flags()
        try:
            self.proc = subprocess.Popen(
                [sys.executable, TOOL, *args], cwd=ROOT, text=True, bufsize=1,
                encoding="utf-8", errors="replace",
                env={**os.environ, "PYTHONIOENCODING": "utf-8"},
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, creationflags=creation)
        except OSError as exc:
            self.proc = None
            self.queue.put(("line", f"Could not start job: {exc}"))
            self.queue.put(("done", -1))
            return

        def reader():
            try:
                for line in self.proc.stdout:
                    line = line.rstrip("\n")
                    if line.startswith("{"):
                        try:
                            event = json.loads(line)
                        except ValueError:
                            event = None
                        if event and event.get("event") == "file":
                            self.queue.put(("file", event))
                            continue
                    self.queue.put(("line", line))
            finally:
                code = self.proc.wait()
                self.queue.put(("done", code))

        self.reader = threading.Thread(target=reader, daemon=True)
        self.reader.start()

    def _drain(self):
        self._drain_id = None
        try:
            if not self.winfo_exists():
                return
        except tk.TclError:
            return
        files = []
        try:
            while True:
                kind, value = self.queue.get_nowait()
                if kind == "file":
                    files.append(value)
                    continue
                if kind == "call":
                    try:
                        value()
                    except Exception as exc:
                        traceback.print_exc()
                        try:
                            debug_tools.exception(
                                "gui", (type(exc), exc, exc.__traceback__),
                                stage="queued UI callback")
                        except Exception:  # noqa: BLE001 - diagnostics must not break the loop
                            pass
                    continue
                if kind == "line":
                    if value.startswith("{"):
                        try:
                            event = json.loads(value)
                        except ValueError:
                            event = None
                        if event and event.get("event") == "progress":
                            self._progress(event)
                            continue
                    self._job_problem = job_bar.problem_in(value) or self._job_problem
                    self.log.configure(state="normal")
                    self.log.insert("end", value + "\n", *self._log_line_tag(value))
                    self.log.see("end")
                    self.log.configure(state="disabled")
                else:
                    self._finished(value)
        except queue.Empty:
            pass
        if files:
            self._append_files(files)
        if not getattr(self, "_closing", False):
            try:
                self._drain_id = self.after(80, self._drain)
            except tk.TclError:
                self._drain_id = None

    def _append_files(self, events):
        lines = []
        for event in events:
            archive = event.get("archive") or "?"
            path = event.get("path") or "?"
            action = event.get("action") or "?"
            size = int(event.get("size") or 0)
            lines.append(f"{archive:<20} {action:<6} {human_bytes(size):>9}  {path}")
        self.files_text.configure(state="normal")
        self.files_text.insert("end", "\n".join(lines) + "\n")
        total = int(self.files_text.index("end-1c").split(".")[0])
        if total > 3000:
            self.files_text.delete("1.0", f"{total - 3000}.0")
        self.files_text.see("end")
        self.files_text.configure(state="disabled")

    def _progress(self, event):
        done = int(event.get("done") or 0)
        total = int(event.get("total") or 0)
        nbytes = int(event.get("bytes") or 0)
        rate = int(event.get("rate") or 0)
        eta = int(event.get("eta") or 0)
        self._last_done = done
        self._last_bytes = nbytes
        self._last_rate = rate
        if total:
            self._total = total
            self.job_bar.advance(min(100.0, 100.0 * done / total))
            self._taskbar.share(min(100.0, 100.0 * done / total))
        self.job_bar.say(job_bar.progress_text(self._job_name, done, total, eta))

    def _finished(self, code):
        self.proc = None
        long_job.keep_awake(False)
        self._taskbar.state(long_job.NO_PROGRESS)
        if getattr(self, "_tick_id", None):
            self.after_cancel(self._tick_id)
            self._tick_id = None
        for button in self.buttons:
            button.configure(state="normal")
        self.title(TITLE)
        elapsed = max(0.0, time.time() - getattr(self, "_started", time.time()))
        summary_label = getattr(self, "_last_title", "job")
        if debug_tools is not None:
            debug_tools.log(
                "extract", "job finished", trace_id=getattr(self, "_active_job_trace", ""),
                title=summary_label, exit_code=code,
                elapsed_s=round(elapsed, 2), files=getattr(self, "_last_done", 0),
                bytes=getattr(self, "_last_bytes", 0),
                rate=getattr(self, "_last_rate", 0))
        stats = (f" · {self._last_done:,} files · {human_bytes(self._last_bytes)}"
                 if self._last_done else "")
        text = job_bar.end_text(self._job_name, code, self._stopped,
                                f"{stats} · {elapsed:.1f} s", self._job_problem)
        self.output_summary_label.configure(text=text)
        folder = getattr(self, "_out_dir", None)
        if folder is None:              # the log is open and tells the same
            self.job_bar.end(text, False)
            self.job_bar.grid_remove()
        else:
            self.job_bar.end(text, os.path.isdir(folder))
            if code == 0 and self.open_after.get():
                self.open_job_folder()
        if elapsed > 10 and self.focus_displayof() is None:
            app_icon.call_attention(self)
            if code and not self._stopped:      # red until the window is used
                self._taskbar.share(100)
                self._taskbar.state(long_job.ERROR)
                self._failure_unseen = True

    def _job_seen(self, _event=None):
        if not self._failure_unseen:
            return
        self._failure_unseen = False
        if self.proc is None:
            self._taskbar.state(long_job.NO_PROGRESS)

    def file_saved(self, path, what="Saved"):
        """Say where a file went, with a button that shows it. A running job
        keeps its line."""
        self._saved_file = os.path.abspath(path)
        text = f"{what}: {os.path.basename(path)} in {os.path.dirname(self._saved_file)}"
        if self.proc is not None:
            self.status.configure(text=text)
        else:
            self.job_bar.saved(text)

    def show_saved_file(self):
        if not result_folder.show_file(self._saved_file):
            self.job_bar.grid_remove()
            self.status.configure(text="The file is no longer there")

    def open_job_folder(self):
        if self._out_dir and os.path.isdir(self._out_dir):
            core._open_path(result_folder.folder_of(self._out_dir, self._show_paths))

    @staticmethod
    def _terminate_job_tree(proc):
        """Stop the job and what it started (texconv, FileDBReader batches)."""
        if os.name == "nt":
            try:
                subprocess.run(["taskkill", "/PID", str(proc.pid), "/T", "/F"],
                               capture_output=True, timeout=15,
                               creationflags=no_window_flags())
                return
            except (OSError, subprocess.SubprocessError):
                pass
        try:
            proc.terminate()
        except OSError:
            pass

    def stop(self):
        if self.proc is not None:
            if debug_tools is not None:
                debug_tools.log("extract", "stop requested",
                                trace_id=getattr(self, "_active_job_trace", ""),
                                title=getattr(self, "_last_title", "job"),
                                pid=getattr(self.proc, "pid", None))
            self._stopped = True
            self._terminate_job_tree(self.proc)
            self.job_bar.say(f"Stopping: {self._job_name}…")

    def write_dependency_report(self):
        browser = getattr(self, "browser", None)
        if browser is None or not browser.current_cfg_path:
            self.log.configure(state="normal")
            self.log.insert("end", "dependency report: no cfg selected\n")
            self.log.configure(state="disabled")
            return
        target = browser.write_dependency_report()
        self.log.configure(state="normal")
        self.log.insert("end", f"dependency report: {target}\n")
        self.log.see("end")
        self.log.configure(state="disabled")
        self.status.configure(text="dependency report written")

    def open_debug_log(self):
        if os.path.isfile(self.debug_path):
            core._open_path(self.debug_path)

    def _asset_browser(self):
        browser = getattr(self, "browser", None)
        if browser is None:
            self.browse_assets()
            browser = getattr(self, "browser", None)
        return browser

    def open_blender_project(self):
        browser = self._asset_browser()
        if browser is not None:
            browser.open_blender_project()

    def run_blender_check(self):
        """Background-Blender round trip of the selected asset (open, edit, save, reopen, export)."""
        browser = self._asset_browser()
        if browser is None:
            return
        path = getattr(browser, "current_cfg_path", "") or ""
        if not path:
            if hasattr(self, "status"):
                self.status.configure(text="select an asset (.cfg) first")
            return
        report = []

        def work():
            results = browser.blender_round_trip_check(
                [path], on_line=lambda text: self.after(0, lambda t=text: browser.status_var.set(t)))
            report.extend(results)
            folder = os.path.join(debug_tools.LOG_DIR, "blender-check")
            self.after(0, lambda: browser.status_var.set(
                ("Blender round trip OK" if results and results[0].get("ok") else
                 "Blender round trip FAILED: " + "; ".join((results[0].get("problems") if results else ["no result"])[:2]))
                + f" — reports in {folder}"))

        threading.Thread(target=work, daemon=True).start()

    def open_problems_log(self):
        path = getattr(debug_tools, "PROBLEMS_PATH", "")
        if path and os.path.isfile(path):
            core._open_path(path)
        else:
            self.status.configure(text="no problems logged yet")

    def open_last_trace(self):
        """The newest per-asset trace: problems first, then the timeline."""
        written = debug_tools.write_capture() if hasattr(debug_tools, "write_capture") else ""
        folder = getattr(debug_tools, "TRACE_DIR", "")
        traces = (sorted(os.path.join(folder, name) for name in os.listdir(folder)
                         if name.endswith(".txt"))
                  if folder and os.path.isdir(folder) else [])
        target = written or (traces[-1] if traces else "")
        if target:
            core._open_path(target)
        else:
            self.status.configure(text="no asset trace yet: open an asset first")

    def open_trace_folder(self):
        folder = getattr(debug_tools, "TRACE_DIR", "")
        if folder:
            os.makedirs(folder, exist_ok=True)
            core._open_path(folder)

    def write_diagnostics(self):
        path = debug_tools.report(self, getattr(self, "browser", None))
        self.log.configure(state="normal")
        self.log.insert("end", f"report: {path}\n")
        self.log.see("end")
        self.log.configure(state="disabled")
        self.file_saved(path, "Report saved")

    def run_system_health_check(self):
        """Run debug_tools.system_health_check and print every component status to Log."""
        result = debug_tools.system_health_check(self, getattr(self, "browser", None))
        debug_tools.log("health", "system check", summary=result["summary"],
                        errors=len(result["errors"]), warnings=len(result["warnings"]))
        self.log.configure(state="normal")
        self.log.insert("end", f"\n=== System & Load Health Check: {result['summary']} ===\n")
        for row in result["checks"]:
            self.log.insert(
                "end", f"  [{row['status']}] {row['component']}: {row['detail']}\n")
        self.log.see("end")
        self.log.configure(state="disabled")
        self.status.configure(text=f"health check: {result['summary']}")
        self._select_workspace(self.output_tab)     # the answer is there
        return result

    def destroy(self):
        self._closing = True
        browser = getattr(self, "browser", None)
        if browser is not None:
            try:
                browser._cancel_timers()
            except Exception:  # noqa: BLE001
                pass
        for timer in ("_tick_id", "_drain_id", "_titlebar_after_id",
                      "_prewarm_after_id", "_rescan_after_id"):
            job = getattr(self, timer, None)
            if job:
                try:
                    self.after_cancel(job)
                except tk.TclError:
                    pass
                setattr(self, timer, None)
        super().destroy()

    def on_close(self):
        if self.proc is not None and not ask.choose(
                self, "A job is still running",
                f"{self._job_name} is not finished. Closing the app stops it.",
                (("Keep it running", None), ("Stop it and close", True))):
            return
        if self.full_view:
            self.toggle_full_view()     # the window's own size is saved
        debug_tools.log("gui", "close", geometry=self.geometry())
        if hasattr(debug_tools, "write_capture"):
            try:
                debug_tools.write_capture()  # keep the trace of the asset open at close
            except Exception as exc:  # noqa: BLE001 - closing must not be blocked
                debug_tools.log("gui", "close-time trace not written",
                                error=f"{type(exc).__name__}: {exc}")
        if self.proc is not None:
            try:
                self._terminate_job_tree(self.proc)
            except OSError:
                pass
        browser = getattr(self, "browser", None)
        if browser is not None:
            try:
                browser.stop_viewer()
                browser.cleanup_tmp()
            except Exception as exc:  # noqa: BLE001
                debug_tools.exception("gui", (type(exc), exc, exc.__traceback__),
                                      action="close Asset Browser")
        if getattr(self, "_tick_id", None):
            try:
                self.after_cancel(self._tick_id)
            except tk.TclError:
                pass
        for timer in ("_drain_id",):
            if getattr(self, timer, None):
                try:
                    self.after_cancel(getattr(self, timer))
                except tk.TclError:
                    pass
                setattr(self, timer, None)
        self._save_current_settings()
        self.destroy()

    def _save_current_settings(self):
        save_settings({
            **self.settings,
            "install": self.install_path or "",
            "output": self.out_var.get().strip() if hasattr(self, "out_var") else "",
            "theme": self.theme,
            "large_text": self.large_text,
            "stream_files": self.files_var.get() if hasattr(self, "files_var") else False,
            "extract": self._extract_settings(),
            "texconv": self.texconv_path,
            "blender": self.blender_path,
            "rdm4": self.rdm4_path,
            "filedb": self.filedb_path,
            "geometry": self._normal_geometry(),
            "zoomed": self._is_zoomed(),
        })

    # ---------------------------------------------------------------- theme/text/status
    def _tick(self):
        if self.proc is not None:
            if not self._total and not self._stopped:
                self.job_bar.say(f"{self._job_name}… {time.time() - self._started:.0f} s")
            self._tick_id = self.after(500, self._tick)

    def paint_menu(self, menu):
        try:
            menu.configure(background=PANEL, foreground=FG, activebackground=ACCENT,
                           activeforeground=ACCENT_FG, selectcolor=FG,
                           borderwidth=1, relief="flat")
        except tk.TclError:
            pass
        try:
            last = menu.index("end")
        except tk.TclError:
            return
        if last is None:
            return
        for position in range(last + 1):
            try:
                if menu.type(position) == "cascade":
                    submenu = menu.nametowidget(menu.entrycget(position, "menu"))
                    self.paint_menu(submenu)
            except (tk.TclError, KeyError):
                pass

    def _on_window_shown(self, event):
        """Every extra window gets the theme's title bar and first opens over the
        app: Windows may put it anywhere. Hover labels are left alone."""
        window = event.widget
        if not isinstance(window, tk.Toplevel) or window.overrideredirect():
            return
        self.theme_titlebar(window)
        if getattr(window, "_shown_once", False):
            return
        window._shown_once = True
        width, height = window.winfo_width(), window.winfo_height()
        x, y = window.winfo_rootx() - self.winfo_rootx(), window.winfo_rooty() - self.winfo_rooty()
        if (x < 0 or y < 0 or x + width > self.winfo_width()
                or y + height > self.winfo_height()):
            window.geometry(f"+{self.winfo_rootx() + (self.winfo_width() - width) // 2}"
                            f"+{self.winfo_rooty() + max(0, (self.winfo_height() - height) // 2)}")

    def theme_titlebar(self, window=None):
        try:
            title_bar.set_dark(window or self, self.theme != "light")
        except Exception as exc:  # noqa: BLE001 - optional DWM styling
            if not getattr(self, "_titlebar_theme_error_logged", False):
                self._titlebar_theme_error_logged = True
                debug_tools.log(
                    "gui", "Windows title-bar theme unavailable",
                    error=f"{type(exc).__name__}: {exc}")

    def apply_theme(self, name):
        if name not in THEMES:
            return
        self.theme = name
        self.colors = use_theme(name)
        self.configure(bg=BG)
        self._apply_listbox_options()
        self._style()
        for widget in self._text_widgets:
            is_log = widget in (getattr(self, "log", None), getattr(self, "files_text", None))
            bg_col = LOG_BG if is_log else INPUT
            try:
                cfg = {
                    "bg": bg_col,
                    "fg": FG,
                    "insertbackground": FG,
                    "selectbackground": SELECTED if not is_log else ACCENT,
                    "selectforeground": FG if not is_log else ACCENT_FG,
                }
                if not is_log:
                    cfg["highlightbackground"] = BORDER
                    cfg["highlightcolor"] = ACCENT
                widget.configure(**cfg)
            except tk.TclError:
                pass
        for line in getattr(self, "_hairlines", ()):
            try:
                line.configure(bg=BORDER)
            except tk.TclError:
                pass
        for tip in getattr(self, "_tooltips", ()):
            tip.colors = self.colors
        if hasattr(self, "_style_log_tags"):
            self._style_log_tags()
        if getattr(self, "browser", None) is not None:
            self.browser.apply_theme(self.colors)
        if hasattr(self, "menu"):
            self.paint_menu(self.menu)
        if hasattr(self, "theme_var"):
            self.theme_var.set(name)
        self.theme_titlebar()

    def apply_fonts(self):
        self.large_text = bool(self.large_var.get()) if hasattr(self, "large_var") else self.large_text
        self._scale = 1.18 if self.large_text else 1.0
        for name, size in self._font_sizes.items():
            try:
                base = int(size) if isinstance(size, int) and size > 0 else 10
                tkfont.nametofont(name).configure(
                    size=max(8, int(round(base * self._scale))))
            except tk.TclError:
                continue
        self._style()
        # One-line labels cut their text by font width: cut again now.
        for label in (getattr(self, "status", None),
                      getattr(getattr(self, "browser", None), "action_hint", None)):
            if hasattr(label, "refit"):
                label.refit()

    def clear_log(self):
        self.log.configure(state="normal")
        self.log.delete("1.0", "end")
        self.log.configure(state="disabled")
        self.files_text.configure(state="normal")
        self.files_text.delete("1.0", "end")
        self.files_text.configure(state="disabled")
        self.last_command = ""
        if hasattr(self, "output_summary_label"):
            self.output_summary_label.configure(
                text="Extractions and checks write here.")
        self.status.configure(text="")

    def save_log(self):
        text = self.log.get("1.0", "end-1c")
        if not text.strip():
            self.status.configure(text="The log is empty")
            return
        os.makedirs(REPORTS, exist_ok=True)
        path = filedialog.asksaveasfilename(
            title="Save log as", defaultextension=".log",
            initialdir=REPORTS, initialfile=f"extract-{self.game}.log",
            filetypes=[("Log files", "*.log *.txt"), ("All files", "*")], parent=self)
        if not path:
            return
        try:
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(text + "\n")
            self.file_saved(path, "Log saved")
        except OSError as exc:
            ask.tell(self, "The log was not saved", str(exc))

    def _style_log_tags(self):
        warn = self.colors.get("warn", "#d8a45c")
        err = self.colors.get("err", "#e07070")
        for widget in (getattr(self, "log", None), getattr(self, "files_text", None)):
            if widget is None:
                continue
            try:
                widget.tag_configure("log_cmd", foreground=SOFT)
                widget.tag_configure("log_warn", foreground=warn)
                widget.tag_configure("log_err", foreground=err)
            except tk.TclError:
                pass

    @staticmethod
    def _log_line_tag(line):
        text = str(line or "")
        low = text.lower()
        if "error" in low or "traceback (most recent call last)" in low or "exception" in low:
            return ("log_err",)
        if "warning" in low or " warn " in low or low.startswith("warn"):
            return ("log_warn",)
        return ()

    def _toggle_log_wrap(self):
        mode = "word" if self.log_wrap_var.get() else "none"
        for widget in (getattr(self, "log", None), getattr(self, "files_text", None)):
            if widget is not None:
                try:
                    widget.configure(wrap=mode)
                except tk.TclError:
                    pass

    def find_in_log(self):
        query = self.log_find_var.get().strip() if hasattr(self, "log_find_var") else ""
        if not query:
            return
        widget = self.files_text if self.output_notebook.index("current") == 1 else self.log
        widget.tag_remove("search_hit", "1.0", "end")
        widget.tag_configure("search_hit", background=ACCENT, foreground=ACCENT_FG)
        cur = getattr(widget, "_last_find_pos", "1.0")
        pos = widget.search(query, cur, nocase=True, stopindex="end")
        if not pos and cur != "1.0":
            pos = widget.search(query, "1.0", nocase=True, stopindex="end")
        if not pos:
            self.status.configure(text=f"no match for '{query}' in log")
            return
        end_pos = f"{pos}+{len(query)}c"
        widget.tag_add("search_hit", pos, end_pos)
        widget.see(pos)
        widget._last_find_pos = end_pos
        self.status.configure(text=f"found '{query}' at line {pos.split('.')[0]}")

    def copy_command(self):
        if not self.last_command:
            self.status.configure(text="no command yet")
            return
        self.clipboard_clear()
        self.clipboard_append(self.last_command)
        self.status.configure(text="command copied")

    def toggle_favorite(self):
        self.browser.toggle_favorite()

    def find_anything(self, _event=None):
        """Ctrl+K: any object of the game and any command of the menu."""
        last = getattr(self, "_quick_find", None)
        if last is not None and last.winfo_exists():
            return "break"
        commands = [entry for entry in quick_find.menu_entries(self.menu)
                    if entry.name != "Find anything…"]
        browser = getattr(self, "browser", None)
        assets, recent, viewing, starred = [], [], [], []
        if browser is not None and self.install_path:
            def entry(path, name, where):
                return quick_find.Entry(
                    name, where, lambda: browser.open_asset(path, name), path=path)
            assets = [entry(*row) for row in browser.named_assets()]
            recent = [entry(path, name, "Recent")
                      for path, name in browser._recent()]
            starred = [entry(path, name, "Favorite")
                       for path, name in browser._favorites()]
            viewing = [found for title, menu in browser.viewer_menus()
                       for found in quick_find.menu_entries(
                           menu, title, dim=self.colors.get("dis_fg", ""))]
            commands += quick_find.menu_entries(browser.asset_menu, "This object")
        self._quick_find = quick_find.QuickFind(
            self, self.colors, assets + viewing + commands,
            first=starred + recent[:5] + viewing[:3] + commands,
            icon=browser.give_icon if browser is not None else None)
        return "break"

    def open_menu(self, title):
        button = getattr(self, "menu_button", None)
        menu = getattr(self, "menu_objects", {}).get(title)
        if button is None or menu is None:
            return
        try:
            popup_menu.show_below(button, menu)
        except tk.TclError:
            pass

    def _is_zoomed(self):
        try:
            return self.state() == "zoomed"
        except tk.TclError:
            return False

    def _normal_geometry(self):
        """Geometry to restore next time; a maximized size is never saved."""
        if self._is_zoomed():
            return self.settings.get("geometry") if parse_geometry(
                self.settings.get("geometry")) else None
        return self.geometry()

    def reset_window(self):
        self._areas = monitor_work_areas()
        self.geometry(fit_geometry(None, self._areas))
        self.update_idletasks()
        self.lift()

    def show_shortcuts(self):
        show_shortcuts(self, self.colors)

    def _focus_find(self, _event=None):
        """Ctrl+F: focus the asset search box (opening the drawer) or log find."""
        try:
            current = str(self.notebook.select())
        except (AttributeError, tk.TclError):
            return None
        browser = getattr(self, "browser", None)
        if browser is not None and current == str(browser):
            if browser.find_in_text():
                return "break"
            try:
                if not getattr(browser, "asset_drawer_open", False):
                    browser.open_asset_drawer()
                entry = getattr(browser, "search_entry", None)
                if entry is not None:
                    entry.focus_set()
                    try:
                        entry.select_range(0, "end")
                    except tk.TclError:
                        pass
            except tk.TclError:
                pass
            return "break"
        if current == str(getattr(self, "output_tab", None)):
            entry = getattr(self, "log_search_entry", None)
            if entry is not None:
                try:
                    entry.focus_set()
                    entry.select_range(0, "end")
                except tk.TclError:
                    pass
            return "break"
        return None

    # ---------------------------------------------------------------- tab & action dispatch
    def on_tab_changed(self, _event=None):
        try:
            current = self.notebook.select()
        except tk.TclError:
            return
        if hasattr(self, "_sync_workspace_tabs"):
            self._sync_workspace_tabs()
        if self.browser is None:
            return
        if str(current) == str(self.browser):
            # Unpacking the stored index holds everything up for half a second:
            # not before the start screen stands.
            if not getattr(self, "_opening", False):
                self.browser.ensure_scan()
        elif getattr(self.browser, "asset_drawer_open", False):
            # Keep the preview full-width when the user returns to this workspace.
            self.browser.close_asset_drawer()

    def browse_assets(self):
        if not self.need_install():
            return
        if getattr(self, "browser", None) is None:
            ask.tell(self, "The asset browser did not start",
                     "Tools > Write a report collects what is needed to find out why.")
            return
        self.notebook.select(self.browser)
        self.browser.ensure_scan()
        # Leaving the browser closes its drawer (on_tab_changed), so an open
        # drawer means Ctrl+B is the toggle-off shortcut.
        if getattr(self.browser, "asset_drawer_open", False):
            self.browser.close_asset_drawer()
        else:
            self.browser.open_asset_drawer()

    def show_custom(self, include=""):
        self.extract_mode_var.set("custom")
        if include:
            self.include_text.delete("1.0", "end")
            self.include_text.insert("1.0", include)
        self.notebook.select(self.extract_tab)

    def custom_extraction(self):
        if not self.need_install():
            return
        self.show_custom()

    def run_selected_extract(self):
        if not (self.need_install() and self.need_out()):
            return
        args, out = self._build_extract_args()
        mode = self.extract_mode_var.get()
        labels = {
            "all": "extract everything",
            "changes": "extract what patches changed",
            "blender": "extract everything for Blender",
            "custom": "extract my own selection",
        }
        title = ("trial run · " if self.dry_var.get() else "") + labels.get(mode, "extraction")
        self.start(args, title, None if self.dry_var.get() else out)

    def _start_extract_mode(self, mode, title, dry=False, confirm=False):
        """Run one Extract mode with the tab's write options (overwrite, DDS, verify…)."""
        if not (self.need_install() and self.need_out()):
            return
        args, out = self._build_extract_args(mode=mode, dry=dry)
        if confirm and not ask.choose(
                self, f"{title[:1].upper()}{title[1:]}?", f"The whole game: this is very large and takes a while.{_free_space(out)}"
                f"\n\nInto:\n{out}",
                (("Extract", True), ask.CANCEL)):
            return
        self.start(args, title, None if dry else out)

    def extract_all(self):
        self._start_extract_mode("all", "extract everything", confirm=True)

    def extract_blender_all(self):
        self._start_extract_mode("blender", "all Blender object assets")

    def extract_changes(self):
        self._start_extract_mode("changes", "patch changes")

    def dry_run(self):
        self._start_extract_mode("all", "trial run", dry=True)

    def show_order(self):
        if not self.need_install():
            return
        self.start(["order", *self.game_args(), "--counts"], "load order")

    def show_profiles(self):
        if not self.need_install():
            return
        self.start(["profiles", *self.game_args(), "--estimate"], "profiles")

    def show_sizes(self):
        if not self.need_install():
            return
        self.start(["sizes", *self.game_args(), "--depth", "2", "--top", "30"], "folder sizes")

    def check_archives(self):
        if not self.need_install():
            return
        args = ["check", *self.game_args()]
        if self.deep_check.get():
            args += ["--deep", "3"]
        self.start(args, "archive check")

    def audit_chains(self):
        if not self.need_install():
            return
        self.start(["check", *self.game_args(), "--chain"], "descriptor chains")

    def find_asset_inline(self):
        if not self.need_install():
            return
        pattern = self.find_var.get().strip()
        if not pattern:
            self.status.configure(text="Enter a name to find first")
            return
        self.start(["find", *self.game_args(), pattern, "--limit", "30", "--layers"], "find asset")

    def inspect_path_inline(self):
        if not self.need_install():
            return
        path = self.stat_var.get().strip()
        if not path:
            self.status.configure(text="Enter the path of a game file first")
            return
        self.start(["stat", *self.game_args(), path], "inspect path")

    def find_asset(self):
        if not self.need_install():
            return
        pattern = ask.text(
            self, "Find a file in the archives", "Part of its name, for example island_deco.",
            "Find")
        if pattern:
            self.find_var.set(pattern)
            self.find_asset_inline()

    def inspect_path(self):
        if not self.need_install():
            return
        path = ask.text(
            self, "Show the layers of a file",
            "Its path in the game, for example data/base/config/export/main/asset/assets.xml.",
            "Show")
        if path:
            self.stat_var.set(path)
            self.inspect_path_inline()

    def overwrites(self):
        if not self.need_install():
            return
        os.makedirs(REPORTS, exist_ok=True)
        default = os.path.join(REPORTS, f"overwrites-{self.game}.html")
        path = filedialog.asksaveasfilename(
            title="Save the overwrite report as", defaultextension=".html",
            initialfile=os.path.basename(default), initialdir=REPORTS,
            filetypes=[("HTML report", "*.html")])
        if not path:
            return
        self.start(["overwrites", *self.game_args(), "--focus", "latest",
                    "--content-diffs", "--visual-diffs", "--html", path, "--open"],
                   "overwrite report")

    def verify_extraction(self):
        if not self.need_install():
            return
        initial = self.out_var.get().strip()
        folder = filedialog.askdirectory(
            title="Folder to verify",
            initialdir=initial if initial and os.path.isdir(initial) else None)
        if not folder:
            return
        self.start(["verify", *self.game_args(), "--dir", folder], "verify")

    def find_in_browser(self):
        if not self.need_install():
            return
        if getattr(self, "browser", None) is None:
            return
        query = self.find_var.get().strip()
        if query:
            self.browser.search_var.set(query)
        self.notebook.select(self.browser)
        self.browser.ensure_scan()
        self.browser.open_asset_drawer()
        if self.browser.loaded:
            self.browser.scan()

    def run_diff(self):
        if not self.need_install():
            return
        self.start(["diff", *self.game_args()], "layered vs index diff")

    def compare_folders(self):
        initial = self.out_var.get().strip()
        newer = filedialog.askdirectory(
            title="Newer extracted folder to check",
            initialdir=initial if initial and os.path.isdir(initial) else None,
            parent=self)
        if not newer:
            return
        older = filedialog.askdirectory(title="Older extracted folder to compare against", parent=self)
        if not older:
            return
        self.start(["verify", *self.game_args(), "--dir", newer, "--against", older],
                   "compare extracted folders")

    def hash_folder(self):
        initial = self.out_var.get().strip()
        folder = filedialog.askdirectory(
            title="Folder to write _checksums.sha1 in",
            initialdir=initial if initial and os.path.isdir(initial) else None,
            parent=self)
        if not folder:
            return
        self.start(["hash", folder], "write SHA-1 checksums")

    def check_hash_folder(self):
        initial = self.out_var.get().strip()
        folder = filedialog.askdirectory(
            title="Extracted folder containing _checksums.sha1",
            initialdir=initial if initial and os.path.isdir(initial) else None,
            parent=self)
        if not folder:
            return
        manifest = os.path.join(folder, "_checksums.sha1")
        if not os.path.isfile(manifest):
            manifest = filedialog.askopenfilename(
                title="Select checksum file", initialdir=folder,
                filetypes=[("SHA-1 manifest", "*.sha1 *.tsv *.txt"), ("All files", "*")],
                parent=self)
            if not manifest:
                return
        self.start(["hash", folder, "--check", manifest], "verify SHA-1 checksums")

    def check_blender(self):
        if not self.need_install():
            return
        initial = self.out_var.get().strip()
        folder = filedialog.askdirectory(
            title="Blender extraction to check",
            initialdir=initial if initial and os.path.isdir(initial) else None)
        if not folder:
            return
        self.start(["blendercheck", *self.game_args(), "--dir", folder], "Blender check")

    # ---------------------------------------------------------------- external tools & blender addon
    def refresh_tool_status(self, probe_addon=False):
        try:
            from anno_asset_browser import (
                find_blender, find_filedb, find_rdm4, find_texconv,
            )
        except Exception as exc:  # noqa: BLE001
            debug_tools.exception("tools", (type(exc), exc, exc.__traceback__),
                                  action="refresh tool status")
            return
        blender = find_blender(self.blender_path)
        rdm4 = find_rdm4(self.rdm4_path)
        texconv = find_texconv(self.texconv_path)
        filedb = find_filedb(self.filedb_path)

        if getattr(self, "browser", None) is not None:
            self.browser.blender = blender
            self.browser.rdm4 = rdm4
            self.browser.texconv = texconv
            self.browser.filedb = filedb

        if hasattr(self, "tool_labels"):
            tool_values = {
                "blender": (blender, os.path.basename(os.path.dirname(blender or ""))),
                "rdm4": (rdm4, "For models"),
                "texconv": (texconv, "For textures"),
                "filedb": (filedb, ".prp, .a7m"),
            }
            for key, (raw_path, shown) in tool_values.items():
                if key not in self.tool_labels:
                    continue
                self.tool_labels[key].configure(text=shown)
                tip = getattr(self, "_tool_tips", {}).get(key)
                if tip is not None:
                    tip.text = raw_path or "Not found"
        if hasattr(self, "tool_badges"):
            self.tool_badges["blender"].configure(
                text="Ready" if blender else "Missing",
                style="BadgeOk.TLabel" if blender else "BadgeErr.TLabel")
            self.tool_badges["rdm4"].configure(
                text="Ready" if rdm4 else "Missing",
                style="BadgeOk.TLabel" if rdm4 else "BadgeErr.TLabel")
            self.tool_badges["texconv"].configure(
                text="Ready" if texconv else "Missing",
                style="BadgeOk.TLabel" if texconv else "BadgeErr.TLabel")
            self.tool_badges["filedb"].configure(
                text="Ready" if filedb else "Optional",
                style="BadgeOk.TLabel" if filedb else "BadgeSoft.TLabel")

        if hasattr(self, "addon_status_label"):
            if not blender:
                if (sys.platform.startswith("win")
                        or sys.platform.startswith("linux")):
                    msg = "Launch Blender offers the download page"
                else:
                    msg = "Use Locate… to choose Blender"
                self.addon_status_label.configure(text=msg, style="BadgeWarn.TLabel")
            elif blender_setup is None:
                self.addon_status_label.configure(
                    text="The add-on setup is missing", style="BadgeSoft.TLabel")
            else:
                def check():
                    app_dir = os.path.dirname(os.path.abspath(__file__))
                    status, _target = blender_setup.addon_status(
                        blender, app_dir, probe=probe_addon)
                    version = blender_setup.version_from_path(blender)
                    suffix = f" for Blender {version}" if version else ""
                    if status == "current":
                        msg = f"Add-on up to date{suffix}"
                        badge_style = "BadgeOk.TLabel"
                    elif status == "outdated":
                        msg = "Add-on is updated when Blender starts"
                        badge_style = "BadgeWarn.TLabel"
                    elif status == "not-installed":
                        msg = "Add-on is added when Blender starts"
                        badge_style = "BadgeWarn.TLabel"
                    elif status == "source-missing":
                        msg = "The app's add-on files are missing"
                        badge_style = "BadgeErr.TLabel"
                    elif status == "unreadable":
                        msg = "Add-on cannot be checked: use Set up add-on"
                        badge_style = "BadgeErr.TLabel"
                    else:
                        msg = "Add-on is checked when Blender starts"
                        badge_style = "BadgeSoft.TLabel"
                    if probe_addon:
                        self._safe_after(
                            lambda m=msg, s=badge_style: self.addon_status_label.configure(text=m, style=s))
                    else:
                        try:
                            self.addon_status_label.configure(text=msg, style=badge_style)
                        except tk.TclError:
                            pass

                if probe_addon:
                    threading.Thread(target=check, daemon=True).start()
                else:
                    check()

    def _safe_after(self, callback):
        # Tk must only be touched from the main thread; worker threads hand
        # callbacks to the queue that _drain runs on the main loop.
        self.queue.put(("call", callback))

    def _set_addon_setup_busy(self, busy):
        for name in ("addon_setup_button", "launch_blender_button"):
            button = getattr(self, name, None)
            if button is not None:
                try:
                    button.configure(
                        state="disabled" if busy or self.proc is not None else "normal")
                except tk.TclError:
                    pass

    def auto_blender_setup(self, force=False, on_ready=None):
        if blender_setup is None:
            if on_ready:
                ask.tell(self, "The Blender add-on cannot be set up",
                         "The file blender_setup.py of this app is missing or damaged.")
            return
        if self.proc is not None:
            self.status.configure(text="A job is running; start Blender when it is done")
            return
        if self._addon_setup_in_progress:
            return
        try:
            from anno_asset_browser import find_blender
            blender = find_blender(self.blender_path)
        except Exception as exc:  # noqa: BLE001
            debug_tools.exception("blender", (type(exc), exc, exc.__traceback__),
                                  stage="locate executable")
            blender = ""
        if not blender:
            if not (force or on_ready):
                return
            answer = ask.choose(
                self, "Blender was not found",
                "This app does not install Blender itself.",
                (("Locate Blender…", "locate"), ("Open the download page", "download"),
                 ask.CANCEL))
            if answer is None:
                return
            if answer == "locate":
                self.locate_blender()
                blender = find_blender(self.blender_path)
                if not blender:
                    return
            else:
                webbrowser.open("https://www.blender.org/download/")
                return
        if not blender:
            return

        app_dir = os.path.dirname(os.path.abspath(__file__))
        self._addon_setup_in_progress = True
        self._set_addon_setup_busy(True)
        if on_ready:
            self.status.configure(
                text="Checking the Anno add-on before opening Blender…")
        if hasattr(self, "addon_status_label"):
            self.addon_status_label.configure(
                text="Blender add-on: checking bundle; will update if needed…")

        rda_dir = self.out_var.get().strip() if hasattr(self, "out_var") else ""

        def work():
            selected_blender = blender
            version = blender_setup.version_from_path(blender) if blender else ""
            try:
                try:
                    ok, message = blender_setup.ensure_current(
                        selected_blender, app_dir,
                        log=lambda line: debug_tools.log("blender", line),
                        force=force,
                        rda_folder=rda_dir)
                except Exception as exc:  # noqa: BLE001
                    ok, message = False, str(exc)

                def finish_setup():
                    self._addon_setup_in_progress = False
                    self._set_addon_setup_busy(False)
                    if selected_blender:
                        self.blender_path = selected_blender
                        self.settings["blender"] = selected_blender
                    if ok:
                        if version:
                            self.settings["blender_addon"] = version
                    else:
                        debug_tools.log(
                            "blender", "add-on setup failed", path=selected_blender,
                            version=version, error=message)
                    if selected_blender:
                        self._save_current_settings()
                    self.refresh_tool_status(probe_addon=bool(selected_blender))
                    if on_ready:
                        if ok:
                            launched = bool(on_ready(selected_blender))
                            if launched:
                                self.status.configure(
                                    text=("Blender launched with the Anno add-on ready."
                                          if ok else
                                          "Blender launched; Anno add-on setup needs attention."))
                            if not ok and launched:
                                ask.tell(self, "Blender runs without the Anno add-on",
                                         f"The add-on could not be enabled: {message}")
                        else:
                            ask.tell(self, "Blender was not started",
                                     f"Setting up the Anno add-on failed: {message}")
                    elif force:
                        ask.tell(self, "The Blender add-on is ready" if ok
                                 else "The Blender add-on was not set up", str(message))

                self._safe_after(finish_setup)
            except blender_setup.BlenderInstallCancelled:
                message = "Blender installation cancelled"
                selected_blender = ""

                def finish_cancelled():
                    self._addon_setup_in_progress = False
                    self._set_addon_setup_busy(False)
                    self.status.configure(text=message)

                self._safe_after(finish_cancelled)
            except Exception as exc:  # noqa: BLE001
                debug_tools.exception(
                    "blender", (type(exc), exc, exc.__traceback__),
                    stage="automatic Blender/add-on setup",
                    path=selected_blender, force=force)

                def finish_failure(message=str(exc)):
                    self._addon_setup_in_progress = False
                    self._set_addon_setup_busy(False)
                    if hasattr(self, "addon_status_label"):
                        self.addon_status_label.configure(
                            text="Blender setup failed (see debug log)")
                    if force or on_ready:
                        ask.tell(self, "The Blender add-on was not set up", message)

                self._safe_after(finish_failure)

        threading.Thread(target=work, daemon=True).start()

    def setup_blender_addon(self):
        from anno_asset_browser import find_blender
        blender = find_blender(self.blender_path)
        if blender:
            version = blender_setup.version_from_path(blender) if blender_setup else ""
            label = f"Blender {version}" if version else "the detected Blender"
            if not ask.choose(
                    self, f"Install the Anno add-on in {label}?",
                    f"{blender}\n\nOnly the add-on is copied. Blender itself is not changed.",
                    (("Install add-on", True), ask.CANCEL)):
                return
        self.auto_blender_setup(force=True)

    def _locate_tool(self, attr, setting_key, title, filetypes):
        path = filedialog.askopenfilename(title=title, filetypes=filetypes, parent=self)
        if not path:
            return
        setattr(self, attr, path)
        self.settings[setting_key] = path
        self._save_current_settings()
        self.refresh_tool_status()
        self._on_extract_mode_change()
        self.status.configure(text=f"Saved: {path}")

    def locate_texconv(self):
        self._locate_tool(
            "texconv_path", "texconv", "Locate texconv.exe",
            [("texconv", "texconv.exe"), ("Executable", "*.exe"), ("All files", "*")])

    def locate_blender(self):
        self._locate_tool(
            "blender_path", "blender", "Locate blender.exe",
            [("Blender", "blender.exe"), ("Executable", "*.exe"), ("All files", "*")])

    def locate_rdm4(self):
        self._locate_tool(
            "rdm4_path", "rdm4", "Locate rdm4-bin.exe",
            [("rdm4", "rdm4*.exe"), ("Executable", "*.exe"), ("All files", "*")])

    def locate_filedb(self):
        self._locate_tool(
            "filedb_path", "filedb", "Locate FileDBReader.exe",
            [("FileDBReader", "FileDBReader.exe"), ("Executable", "*.exe"), ("All files", "*")])

    def open_readme(self):
        path = os.path.join(ROOT, "README.md")
        if os.path.isfile(path):
            core._open_path(path)

    def launch_blender_empty(self):
        """Bring the Anno add-on up to date, then open Blender (as the Tools status says)."""
        if blender_setup is None:
            from anno_asset_browser import find_blender
            blender = find_blender(self.blender_path)
            if blender:
                self._popen_blender(blender)
            return
        self.auto_blender_setup(on_ready=self._popen_blender)

    def _popen_blender(self, blender):
        try:
            subprocess.Popen([blender])
            return True
        except OSError as exc:
            debug_tools.exception(
                "blender", (type(exc), exc, exc.__traceback__),
                action="launch Blender", path=blender)
            ask.tell(self, "Blender did not start", str(exc))
            return False

    def open_reports_folder(self):
        os.makedirs(REPORTS, exist_ok=True)
        core._open_path(REPORTS)

    def open_cache_folder(self):
        try:
            from anno_asset_browser import _cache_folder
            folder = _cache_folder()
        except Exception as exc:  # noqa: BLE001
            debug_tools.exception("cache", (type(exc), exc, exc.__traceback__),
                                  action="open cache folder")
            folder = ""
        if folder:
            core._open_path(folder)

    def clear_browser_cache(self):
        try:
            from anno_asset_browser import _cache_folder
            folder = _cache_folder()
        except Exception:  # noqa: BLE001
            folder = ""
        if not folder or not os.path.isdir(folder):
            return
        removed = 0
        removed_bytes = 0
        for name in os.listdir(folder):
            if name.endswith((".pkl", ".json")):
                try:
                    path = os.path.join(folder, name)
                    size = os.path.getsize(path)
                    os.remove(path)
                    removed += 1
                    removed_bytes += size
                except OSError as exc:
                    debug_tools.log("cache", "could not remove cache file",
                                    path=path, error=str(exc))
        import kept_icons
        pictures, picture_bytes = kept_icons.clear(folder)
        removed += pictures
        removed_bytes += picture_bytes
        converted = os.path.join(folder, "rdm-glb-v2")
        if os.path.isdir(converted):
            try:
                # Part GLBs older versions cached here (the viewer now converts
                # in memory); still cleared so they do not linger.
                images = os.path.join(converted, "images")
                names = [os.path.join(converted, name) for name in os.listdir(converted)
                         if name.lower().endswith((".glb", ".slim"))]
                if os.path.isdir(images):
                    names += [os.path.join(images, name) for name in os.listdir(images)]
                for path in names:
                    try:
                        size = os.path.getsize(path)
                        os.remove(path)
                        removed += 1
                        removed_bytes += size
                    except OSError as exc:
                        debug_tools.log("cache", "could not remove converted cache file",
                                        path=path, error=str(exc))
                if os.path.isdir(images):
                    os.rmdir(images)
                os.rmdir(converted)
            except OSError as exc:
                debug_tools.log("cache", "converted cache directory not empty",
                                path=converted, error=str(exc))
        if getattr(self, "browser", None) is not None:
            self.browser.invalidate()
        detail = f"Cleared {removed} cache files ({human_bytes(removed_bytes)})."
        if debug_tools is not None:
            debug_tools.log("cache", "browser caches cleared",
                            files=removed, bytes=removed_bytes)
        self.status.configure(text=detail)

    def open_output(self):
        out = self.out_var.get().strip()
        if out and os.path.isdir(out):
            core._open_path(out)
        else:
            self.status.configure(text="No output folder yet; the first extraction makes it")

    def about(self):
        ask.tell(self, "Anno Asset Browser",
                 "An unofficial fan tool. It reads the archives of Anno 117, 1800 and 2070 "
                 "in the order the game loads them.")


def _free_space(folder):
    """" Drive C: has ... free." for the drive of *folder*, which need not exist;
    "" when Windows does not tell."""
    drive = os.path.splitdrive(os.path.abspath(folder))[0]
    try:
        free = shutil.disk_usage(drive + os.sep).free
    except OSError:
        return ""
    return f" Drive {drive or os.sep} has {core.human(free)} free."


def enable_dpi():
    """Make Tk use real pixels on scaled Windows desktops."""
    if os.name != "nt":
        return
    try:
        import ctypes
        ctypes.windll.shcore.SetProcessDpiAwareness(1)
    except Exception as exc:
        try:
            import ctypes
            ctypes.windll.user32.SetProcessDPIAware()
        except Exception as fallback_exc:
            debug_tools.log("gui", "DPI awareness unavailable",
                            primary_error=f"{type(exc).__name__}: {exc}",
                            fallback_error=f"{type(fallback_exc).__name__}: {fallback_exc}")


def main():
    if any(arg in ("-h", "--help") for arg in sys.argv[1:]):
        print("Anno Asset Browser - graphical front-end\n\n"
              "Usage: python3 anno_rda_gui.py\n\n"
              "It runs anno_rda_extract.py and shows its output. See README.md for the CLI.\n"
              "Options: --browse  (open the asset browser), "
              "--smoke FILE  (open, save a screenshot, close; for automated checks)")
        return 0
    enable_dpi()
    if "--smoke" in sys.argv:
        app = App()
        app.lift()
        try:
            app.attributes("-topmost", True)
        except tk.TclError:
            pass
        target = sys.argv[sys.argv.index("--smoke") + 1] if len(sys.argv) > 2 else ""

        def snap():
            app.update_idletasks()
            app.update()
            if target:
                try:
                    from PIL import ImageGrab
                    bbox = (app.winfo_rootx(), app.winfo_rooty(),
                            app.winfo_rootx() + app.winfo_width(),
                            app.winfo_rooty() + app.winfo_height())
                    ImageGrab.grab(bbox=bbox).save(target)
                except Exception as exc:
                    print(f"smoke screenshot failed: {exc}", file=sys.stderr)
            app.destroy()

        app.after(2200, snap)
        app.mainloop()
        return 0
    app_icon.own_taskbar_button()
    # The window waits this long for its turn beside a busy thread, once per
    # small step; at Python's 5 ms it froze for seconds after the start.
    sys.setswitchinterval(0.0005)
    app = App(hidden=True)
    app.open_window()
    if "--browse" in sys.argv[1:]:
        app.after(300, app.browse_assets)
    app.mainloop()
    return 0


def run_guarded(entry=main, show=show_startup_error):
    """Run the GUI; an exception escaping it (App() construction included) is
    logged and shown instead of vanishing under pythonw. Returns the exit code."""
    try:
        return entry()
    except Exception:  # noqa: BLE001 - top-level boundary; reported, then exit 1
        report_startup_failure("The GUI stopped with an error.", sys.exc_info(), show=show)
        return 1


if __name__ == "__main__":
    # --smoke is for unattended checks: a modal dialog there would hang them.
    raise SystemExit(run_guarded(show=_show_startup_error_on_stderr
                                 if "--smoke" in sys.argv else show_startup_error))
