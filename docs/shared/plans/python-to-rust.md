# What the Rust program still lacks: every Python file, one by one

Read on 2026-12-26, for the rule in `AGENTS.md` section 1 that no Python file goes before its Rust part is proven. Nothing was
run and nothing was deleted. **"Done in Rust" means: the code was found by reading. It is not the check "twice" that the user
asks for before a Python file goes.** The largest gaps (water, broken pieces, variants of Anno 117, owner colours, moved
texture places, sharpness of textures) were looked up a second time; the others were read once. A line is changed when its piece
is done.

| | Files |
|---|---|
| All `.py` files in `app/` and `tools/` | 648 |
| Done in Rust | 484 |
| Partly there: what is missing is named | 10 |
| Missing | 1 |
| Not needed any more | 83 |
| Run inside Blender: stay Python | 70 |

## Contents

- [Open issues](#open-issues)
- [What a user would notice, the largest first](#what-a-user-would-notice-the-largest-first)
- [Tried in the window (the check before the Python window may go)](#tried-in-the-window-the-check-before-the-python-window-may-go)
- [The window, compared by reading (second check, texts)](#the-window-compared-by-reading-second-check-texts)
- [The window, compared by reading (third check, what a click does)](#the-window-compared-by-reading-third-check-what-a-click-does)
- [The window, compared by reading (fourth check, limits and what a click changes; 2026-12-26, 17:43)](#the-window-compared-by-reading-fourth-check-limits-and-what-a-click-changes-2026-12-26-1743)
- [The second check, in the running window (since 2026-12-27, evening)](#the-second-check-in-the-running-window-since-2026-12-27-evening)
  - [The thirteen parts and what was seen of each (W8)](#the-thirteen-parts-and-what-was-seen-of-each-w8)
  - [Assets page (part 1)](#assets-page-part-1)
  - [Extract page, Tools and Output (parts 2 and 3)](#extract-page-tools-and-output-parts-2-and-3)
  - [Info and the small windows (part 5)](#info-and-the-small-windows-part-5)
  - [Bars, menus, keys, scenes, export, shows (parts 4, 6 to 12)](#bars-menus-keys-scenes-export-shows-parts-4-6-to-12)
  - [What ends a job](#what-ends-a-job)
  - [The Debug report, list by list (W3)](#the-debug-report-list-by-list-w3)
  - [Light settings, control by control (W4)](#light-settings-control-by-control-w4)
  - [The menu Light (W4)](#the-menu-light-w4)
  - [The menu View and its keys (W4)](#the-menu-view-and-its-keys-w4)
- [Light and graphics panels, control by control (2026-12-27, 03:45)](#light-and-graphics-panels-control-by-control-2026-12-27-0345)
- [3D view: menus and bars, entry by entry (2026-12-27, 03:50)](#3d-view-menus-and-bars-entry-by-entry-2026-12-27-0350)
- [3D view: the small windows, control by control (2026-12-27, 03:55)](#3d-view-the-small-windows-control-by-control-2026-12-27-0355)
- [The shows: menu and controls, entry by entry (2026-12-27, 04:05)](#the-shows-menu-and-controls-entry-by-entry-2026-12-27-0405)
- [Files that are no models: the previews, control by control (2026-12-27, 04:00)](#files-that-are-no-models-the-previews-control-by-control-2026-12-27-0400)
- [Extract page, control by control (2026-12-27)](#extract-page-control-by-control-2026-12-27)
- [Tools and Output pages, control by control (2026-12-27)](#tools-and-output-pages-control-by-control-2026-12-27)
- [The reports of the checks, line by line (2026-12-27)](#the-reports-of-the-checks-line-by-line-2026-12-27)
- [The Assets page, control by control (2026-12-27)](#the-assets-page-control-by-control-2026-12-27)
- [Archives, extraction, names, sounds, export: what is still Python only (2026-12-28, files chat)](#archives-extraction-names-sounds-export-what-is-still-python-only-2026-12-28-files-chat)
- [Getting files out: extract, export, Blender, control by control (2026-12-27)](#getting-files-out-extract-export-blender-control-by-control-2026-12-27)
  - [What differs, the largest first](#what-differs-the-largest-first)
  - [Extract](#extract)
  - [Only its pictures](#only-its-pictures)
  - [Export GLB…](#export-glb)
  - [Blender](#blender)
  - [A sound file](#a-sound-file)
  - [What an extraction leaves on the disk](#what-an-extraction-leaves-on-the-disk)
  - ["Files that patches replaced" (F8): the pages for the browser](#files-that-patches-replaced-f8-the-pages-for-the-browser)
  - [What moves: package_motion.py beside desk/motions.rs (second half of the Debug report)](#what-moves-package_motionpy-beside-deskmotionsrs-second-half-of-the-debug-report)
  - [The two reports line by line: package_debug.py, anim_debug.py, debug_tools.py beside desk/missing.rs, census.rs, health.rs](#the-two-reports-line-by-line-package_debugpy-anim_debugpy-debug_toolspy-beside-deskmissingrs-censusrs-healthrs)
- [The frame of the window: menus, status bar, dialogs, keys, what is kept (2026-12-27)](#the-frame-of-the-window-menus-status-bar-dialogs-keys-what-is-kept-2026-12-27)
  - [What differs, the largest first](#what-differs-the-largest-first-1)
  - [Menus](#menus)
  - [Status at the top right](#status-at-the-top-right)
  - [Start and switch of the game](#start-and-switch-of-the-game)
  - [Questions and boxes](#questions-and-boxes)
  - [Keys of the whole window](#keys-of-the-whole-window)
  - [What is kept between two starts](#what-is-kept-between-two-starts)
- [Tooltips, hints, scenes, favourites, drag and drop (2026-12-27)](#tooltips-hints-scenes-favourites-drag-and-drop-2026-12-27)
  - [What differs, the largest first](#what-differs-the-largest-first-2)
  - [Hints, word for word](#hints-word-for-word)
  - [Scenes](#scenes)
  - [Favourites and recent](#favourites-and-recent)
  - [Drag and drop](#drag-and-drop)
- [One voice: words that differ from Python on purpose (W14, 2026-12-28)](#one-voice-words-that-differ-from-python-on-purpose-w14-2026-12-28)
- [The list of keys and the settings (2026-12-27)](#the-list-of-keys-and-the-settings-2026-12-27)
  - [The differences, the largest first](#the-differences-the-largest-first)
  - [A. The rows of the list against what the keys do](#a-the-rows-of-the-list-against-what-the-keys-do)
  - [B. Keys that mean two things](#b-keys-that-mean-two-things)
  - [C. Keys inside panels and small windows, not listed in either](#c-keys-inside-panels-and-small-windows-not-listed-in-either)
  - [D. Settings](#d-settings)
- [The settings of the shaders, name by name (2026-12-26)](#the-settings-of-the-shaders-name-by-name-2026-12-26)
- [The start files (presets/, scripts/, launcher.*, anno-rda-gui.cmd)](#the-start-files-presets-scripts-launcher-anno-rda-guicmd)
- [The Python scripts under `tools/dev` (F50, 2026-12-29)](#the-python-scripts-under-toolsdev-f50-2026-12-29)
- [Missing (1)](#missing-1)
- [Partly there (10)](#partly-there-10)
  - [The words of app/anno_rda_extract.py, one by one (2026-12-27, 03:30)](#the-words-of-appanno_rda_extractpy-one-by-one-2026-12-27-0330)
- [Not needed any more (83)](#not-needed-any-more-83)
- [Run inside Blender: stay Python (70)](#run-inside-blender-stay-python-70)
- [Done in Rust, as far as read (484)](#done-in-rust-as-far-as-read-484)

## Open issues

Only what is open on 2026-12-28. What each is about stands in the section named.

**For the user to decide**

- "My own selection" with nothing in it starts the whole game (70 or 156 GB) without a question, in both programs ("Extract page, Tools and
  Output").
- Anno 2070 ("Partly there", "Archives,
  extraction, names, sounds, export").
- `studio_worlds_from_blender.py` runs inside Blender: whether it stays Python ("Missing", "What a user would
  notice").

**Not in Rust**

- The banner of the fixed onager (117), a water ray that goes on over the heights of the island (117), the spring of one light of a
  portrait (117) ("What a user would notice", 2, 3 and 5).
- The walk speed of each person and the sequences of each person's own .cfg in the Debug report ("The two reports line by line").
- The colours of the corners (`C4b`) in a GLB; the program says so ("Export GLB…").
- Particles that draw waves and foam into the water; Python has none either ("Partly there", `app/gl_particles.py`).

**Not seen in the second check**

- What needs a Blender that runs: Still picture and "Check the object in Blender" (both seen in the first look, 2026-12-26), Open in
  Blender, the add-on being added ("Blender").
- A tour cannot show: what Ctrl+K lists, the wheel with Shift, how a hint looks, a real mouse that drags
  files ("Assets page (part 1)", "Info and the small windows (part 5)").
- Whether Blender really comes to the front.

## What a user would notice, the largest first

1. **Light**: nothing known (cracks, lying dust, smoke and the bits of a broken building take or cast the sun's shadow, 2026-12-26).
2. **Cloth**: the banner of the fixed onager (117; what decides its place is protected code, `ANNO117-CLOTH.md` 4, 2026-12-26). The cloth of the onager where it stands as a gun is there (seen 2026-12-26); it goes through the throwing arm, as shipped: `roman/units/army/onager/onager.cfg` gives it one shape to hang on, `pole` (cylinder of radius 0.01), `onager_stationary.cfg` none, and neither one for the arm. Guns and archers wear the colour of the owner (`Figure::owner`; seen on the onager, 2026-12-26). Missing: the logo on the banner.
3. **Water**: done; Anno 117 mirrors the ground since 2026-12-26 (`render/src/mirror.rs`). Not there: a ray that finds nothing goes on over the island's heights in the game.
4. **Plants**: nothing known (the wind of Anno 117 fades from 30 to 100, 2026-12-26).
5. **What moves**: the spring of one light of a portrait (117), which feels for the ground below.
6. **People**: nothing known (they fade at nightfall, `fading.rs`, and grow from afar, `unit_scale.rs`; 2026-12-26).
7. **Effects**: nothing known (those on joints and people are drawn, 2026-12-26).
8. **Colours**: done; an owner's flag of Anno 1800 follows cloth.fx 591-611, picture looked at 2026-12-26.
9. **Extraction**: Anno 2070 (the user decides); a few switches left out on purpose (row `app/anno_rda_extract.py`).
10. `tools/blender-scripts/studio_worlds_from_blender.py` runs inside Blender: ask the user. (`film/encode.py` is `anno_film` in Rust since 2026-12-31.)
    The scripts under `tools/dev`, each with what took its place: "The Python scripts under `tools/dev` (F50)".
11. Gone from the project since 2026-12-26 (backup: `reports/tools-before-2026-12-26.zip`): `tools/audits/`, `tools/bake_sky_117.py`,
    `tools/dev/{audit_*,stage_blender_bundle,quietly}.py` and their tests. Their rows stay, to say what took their place.

## Tried in the window (the check before the Python window may go)

**Replaced since 2026-12-28 by "The second check, in the running window"; kept as it was written on 2026-12-26.** What it calls "waiting"
or "not tried" is only still open where "Open issues" names it.

Each was clicked in the running Rust program and looked at. This is the first look; the second one, beside the Python window, is
open for all of them. Popup menus follow the real mouse, so a script has to use the arrow keys and Enter in them.

- **2026-12-26, 06:30, Anno 117, theatre_01:** search and opening the first hit; the list with groups, numbers and little
  pictures; 3D view with people and shadows; a click on a part (outline, "Selected: ..."); right click (menu of the view); Info
  (build cost, upkeep, reach, hit points, region, GUID, template, variation); parts list (424 parts, choosing one, its details);
  View > Ground height and its slider (-2.6: the ground sinks, the walls below show); exploded view (E); the menus View, More, Light,
  Sound and the main menu, opened only; the pages Extract and Tools, looked at only; Images
  page (57 pictures of the theatre); Tools > More tools, Load order, Find a file, Test (its line in the status bar was glued
  together and called a warning a problem: mended).
- **2026-12-26, 09:50 to 10:10:** map files (.a7tinfo) as a tree of tags, in both games (Anno 1800: moderate_c_01, 874 lines,
  93 such files in the list); a click on a person; the exploded view on a card; "Check the object in Blender" from Find
  anything (117, coast_oysters).
- **2026-12-26, 10:15, "Check for missing Blender files…"** (not clicked: the same check without a window, `--ask named`), 200 .cfg
  files of Anno 117 beside Python: 5,509 names against 5,507. The two more are names that begin with `test_data` or the like;
  Python only sees `data` and `shared`. Rust also parts what the game does not ship either (494) from what is missing in the folder.
- **2026-12-26, 10:21, "Still picture (Blender)"** from Find anything: theatre_01 (117), 2560x1440 in about 23 s. The wall below was cut
  off: `render_model.py` looked at about 400 points of each part. The one in `tools/blender-scripts` takes all points now and puts
  the model in the middle; compared on an airship of Anno 1800. The copy of the Python program is as it was.
- **2026-12-26, 06:34, extraction** of a folder of Anno 117 by the page (62 files, 144.3 MiB, 0.6 s, verified, counted on the disk) and
  by its command line: trial, PNG, delete .dds, per archive, left out types, largest size, limit, keep, newer. A folder that is not
  there now gets a sentence.
- **2026-12-26, 06:50, extraction switches** by the command line, into a scratch folder, compared with what lies on the disk: `--json`,
  `--list`, `--files-from`, `--sample` (20 % twice the same 29 of 154 files, 100 % all), `--changed` (Anno 1800: 24 files looked up
  one by one; Anno 117: none in the folder tried), `--object` (torch, theatre, cultural_01), `--textures` (1800: 87, 22 and 5 MB; Anno
  117 ships one size only), `--stop-after`, `--islands`. Mended: a named file that the game does not have was passed over in silence;
  `--islands` took all 301 maps whatever `--limit` and `--sample` said; giving up after failed files was called "stopped by the user".
  `--stop-after 3` ended after 18, as those already being written are finished. Not tried: `--open`, which opens a window.
- **2026-12-26, 07:20, ceremonial ground** (Anno 117) in a picture: its standing stones were squashed into a plane, now they stand.
- **2026-12-26, 07:30, wheat field** (agriculture_01_field_09, Anno 1800) at seconds 2 and 4: no pixel changed before, 27,148 of 262,144 now.
- **2026-12-26, 06:35, Anno 1800:** list, search, agriculture_01_field (wheat) and the gunboat in the 3D view.
- **2026-12-26, 06:38, Anno 117:** More > Compare with another (its box, typing, Enter): theatre and tavern stand beside each other as a
  scene.
- **2026-12-26, 06:39:** the scene's Info (its objects as links); right click in the list (its menu, Scene > Arrange with places,
  turns, Line up, Snap); the main menu's Find anything (commands and objects).
- **2026-12-26, 07:30:** Debug report (its first line promised OK while the last one told of problems: mended); Wrap lines (the
  switch; no line was long enough to see it); Copy command without a command; the Images page, one picture large, "Find in the list". Building plot (soft ground around the plot; a tall base hides it, as at the theatre).
- **2026-12-26, 07:42:** a start without a kept game (the first installed one opens, with its last objects; Tools is ready); the scene
  file has the same layout as the one of Python (compared as text, not clicked).
- **2026-12-26, 09:03, Anno 117:** exploded view with a click on a part (its own card with material, size, textures and the file that
  places it; the grid lies under the opened pieces); all of Tools: Report for a bug (with the problems grouped), More tools, Audit
  descriptor chains (all archives ok, 0.1 s), Clear caches (scratch folder: 8 files); the page Extract. Find anything knows the menus
  and objects, not the page Tools: so does Python. Debug report by command line: heavy_06 (1800) tells both states, 21 people each.
- **2026-12-26, 19:59, by command line, Anno 1800:** checksums of an extracted object (57 files; a changed one is named), "Check for
  missing Blender files" (94 names, all there), the files inside a map (2 of `moderate_battlesite_01.a7m`), a folder that is no game,
  and writing into the folder of the game (refused).
- **Waiting for their turn** (click-throughs; none runs while the user has the program open): Full report; coloured messages of a job
  that failed; a ship with guns (1800); Ctrl+C of a texture; several files chosen at once; scene Load, Save and Extract; more than 8
  objects; Save log as. **Not tried yet:** no game installed at all; adding the add-on to Blender (that would change the user's Blender).

- **2026-12-26, 17:25, keys, by reading only:** each key that `app/anno_rda_gui.py` binds for the whole window has its line in the Rust
  list of keys. The same in both: F1 and F5 to F9 do nothing while one types; F5 to F9 do not start a second job ("A job is running;
  press Stop (Esc) first"); F11 without a model says so; Esc puts a hint away, then leaves the full screen, then stops the job. Rust lets
  go of a search or a selection first, so that Esc does not end a job by mistake.

## The window, compared by reading (second check, texts)

2026-12-26. A small program took every text out of the Python window (`app/anno_asset_browser.py`, `anno_rda_gui.py`,
`popup_menu.py` and what they open: 45 files) and looked for it word for word in the Rust sources; each one that is not there was
read in both. **What a click does was compared only where the table says so;** nothing here was clicked. Left out: names of ttk
styles, keys (compared earlier) and lines that only go into a log.

| Page | What was compared | Result |
|---|---|---|
| Menu ☰ | all 40 entries with their order, keys and lines between them | the same |
| More, beside the object | all 10 entries and the 5 of "Inspect" | the same |
| Extract ▾ | kind, four sizes of textures, PNG/JPG/BMP, three ways of alpha, "Delete the .dds files afterwards" | the same |
| List, right button | all entries, "Open the whole object (...)", "Copy archive name (...)", Scene | the same; Rust adds "Copy name" |
| List, when nothing is found | "Nothing found for", "Did you mean:", search all types, show all | the same. "... matches. Showing the first ..." is not there: the Rust list shows all of them |
| View | all entries with their keys (`viewer_menu.py`) | the same; what does not fit the object is grey, and Python left it out |
| Light | all entries | **"Night: ... more fires and lamps" was missing**: written, its row is in "Light and graphics panels". Rust adds "Graphics settings…" |
| Show | 45 names of film shots, the shows, holograms | the same; the tooltip is shorter |
| Card of a part | `clicked_facts.py`, `piece_card.py` (60 texts) | **"Wind: its own" of a sail (117) was missing**: written |
| Exploded view | 25 texts; Esc | **Esc did not let go of what was clicked**: written. "Esc puts this one back" stays away: Python never did that |
| Images, texture strip, one picture large | 28 texts | the same; no tooltips "Click to see it large" and "Click to copy" on the strip |
| Parts list, parts tree | 86 texts | the same; no tooltip on the tree **Window chat, 2026-12-27: Python has none on the tree either; its `parts_tree.TIP` is the hint of the button (`app/exploded_tool.py:301`), and Rust has the same words there (`desk/hint.rs`).** |
| Text pages, search in a text | 17 texts | the same, but "Not in the part shown" is "Not found" |
| Sound | 31 texts | the same words, and the same eight steps of loudness (-12 to +48 dB) |
| Scene, Arrange | 18 texts | the same; no line about the limits of parts and joints: those are limits of the Python viewer |
| Extract page | 40 texts that are seen | the same; ".a7m" without "(FileDBReader)", which the Rust program does not need, and one switch more: "Islands also as XML for Blender (large)" |
| Tools page | all rows, buttons and tooltips of its four cards | the same; the add-on's five states have shorter words |
| Info, asked questions, shortcuts, light settings, report box | 128 texts | the same |
| Tooltips of the bars | 23 texts | the same, or said in fewer words (`desk/hint.rs`); none for "Group a CFG with its models ..." |
| A file that cannot be shown | animation only, light only, no models, none shipped, no preview | there in other words (`nothing.rs`, `desk/texts.rs`). An object that only cuts a hole into the ground gets the general sentence |
| Debug report, Test, Report | written anew (`desk/missing.rs`, `motions.rs`, `health.rs`, `report.rs`) | not comparable word for word |
| Blender | "Still picture", "Open in Blender", "Set up add-on" | the same: the windows of both open the download page, neither installs Blender itself (read again 2026-12-26) |

## The window, compared by reading (third check, what a click does)

2026-12-26, by reading only: about 190 controls (asset page, 3D view, everything else), the Python handler against the Rust one. What
is not named here was found the same, or better in Rust. "Seen in the code" = read a second time by another reader; the rest was read
once. Nothing was clicked. A row is struck out here when it is mended.

**Later, 2026-12-27 and 2026-12-28:** the points that this section leaves open were read again in the code by the window chat, none is
open there; what was then seen in a window stands in "The second check, in the running window". A "Not seen yet" here is of 2026-12-26.

**Wrong, seen in the code**

| Nr | What | Where in Rust |
|---|---|---|
| ~~W1~~ | ~~A second job begins over a running one (Help > Test the app; Open in Blender of a saved scene; Open Blender project). The first can no longer be stopped~~ | `desk/job.rs` `starts` |
| ~~W2~~ | ~~Stop and "Stop it and close" do not end Blender: the window waits up to 15 minutes~~ | `blender.rs` `ends` |
| ~~W3~~ | ~~A picture or a sound chosen in the list does not become "the object": title, Extract, Info, Copy path and the right-click menu still mean the one before~~ | `desk/mod.rs` `shows` |
| ~~W4~~ | ~~"Extract selected" on a folded row takes its first file only, on a section nothing~~ | `desk/list.rs` `picked` |
| ~~W5~~ | ~~"Extract" with several chosen rows takes only the object on show, without a word~~ | `desk/extract.rs` `extracts_object` |
| ~~W6~~ | ~~Enter in the search opens the second hit, or stands on a title and opens nothing~~ | `desk/mod.rs`, `ENTER if writes` |
| ~~W7~~ | ~~After an object was opened from the list the keys of the view (F, 1/3/7, 2/4/6/8, +/-, Home, arrows) go to the list~~ | `desk/mod.rs` `presses` |
| ~~W8~~ | ~~Full screen cannot be left when no model is shown~~ | `desk/mod.rs` `fills_screen` |
| ~~W9~~ | ~~Esc stops a running job before it puts a part of the open model back~~ | `desk/mod.rs` |
| ~~W10~~ | ~~Two clicks on a title of the list open and shut it again~~ | `desk/list.rs` `press` |
| ~~W11~~ | ~~Reset window position does not ask how large the screen is~~ | `desk/mod.rs` `ResetWindow` |

**Mended on 2026-12-26, 15:10** (in the sources; 613 tests): W1 to W11, V4, A1 (Left and Right only), A2, A3, A4, A6, A7, A9, A10, A11, A12, A17
(only \), E1, E2, E3 (what opens a log or folder), E8, E11, E13, E14. Seen in a test window (Anno 117): W4, W6, W7
(F and 1), W10, A4 (opening), E8. By a test: W4, W10, A1. By files: E1 (`--ask glb` takes a scene, or a .rdm as third word: a scene of two
objects has all their parts at their places, one model alone has 1 part). **Not seen yet:** W1, W2, W3, W5, W8, W9, W11, A2, A3, A6, A7, A11, A12, V4, E2, E3,
E11, E13, E14, and E1 through Blender. Found meanwhile: "Show one model" did not know a .cfg of Anno 117 that is asked for under data/ and
loaded from shared/ (`plays::is_own_model`).

**Read a second time on 2026-12-27 by the window chat** (v0.0.12 with its hand-in one; the code only, nothing clicked): the mend stands in the
code for W2 (`blender.rs:147`), W3 (`desk/mod.rs` `shows`: `is_no_model` makes a picture or a sound the object), W4 and W10 (`desk/list.rs`, each
with a test), V1 (`picture.rs` `goes_on` keeps `rests`), V2 (`goes_to` asks where the piece of the open model is), V3 (`appears` asks
`wishes.filmed`), V5 (`.` without a choice sends Home), V6 (`desk/outline.rs`: an object of a scene counts as chosen), V7 (one picture back from
the start comes to the end of the loop), V8 (`opening.lifted()`), A1, A5, A8, A13, A14, A16, A18, E3 (`unless_busy`) and E15
(`desk/blender.rs:193`), V9 (`picture.rs` `places_hole`: the second click of a double click that placed the hole is taken),
V10 (`film_alone` hands `opening.arranged()` to the stage), A15 (`desk/checks.rs` `checks_object` asks `owner::of`) and A17
(`files/src/catalogue.rs` `Query::of`, `spellings`). Of the thirteen rows of the fourth check twelve stand in the code
(17:28; scenes, the pauses of slow pictures and the double click on a light slider each with a test), and "rows of the list not indented"
is how Rust is, no mend. **What A2, A3, A4, A6, A7, A9 to A12, A19, A20,
E2, E8, E11, E13 and E14 were is written nowhere any more** (struck out here, in no report): they cannot be checked again by their number;
a new difference there would be found by the tours of the asset page. The rest of what the report of 2026-12-27 could not tell,
read at 17:55 in the source of v0.0.13: the three faults of the command line (`desk/extract.rs:450` "the game has no such file",
`:398` " given up", and the islands heed limit and sample in `files/src/extract/islands.rs`), the four rows of "What moves"
(`desk/motions.rs`), each material in Report for a bug (`desk/health.rs`, with a test), "Wind: its own" (`desk/piece.rs:375`, the
same words as `app/clicked_facts.py:72`), the smallest window (seen later, tour x) all stand in the code; the parts tree has no tooltip in
either program, the hint is on its button in both. The list with file and line:
`%USERPROFILE%/.claude/projects/<project-key>/chats/window/notes/section5-reread.md`.

**The rest of the asset page, 2026-12-26, in the sources, 617 tests:** A1 (Shift+arrows, choosing by dragging), A5 ("Sections" off: each file
is a row of its own), A8 and A13 (beside the name: "Whole object (...)" for a lone .rdm, a chooser while one model is on show), A14 (no game: the
button "Choose the game folder…"), A15 (the report of a .rdm is about its .cfg), A16 (arrows, Home, End, Enter and Space on the picture cards;
Backspace leaves a picture, and the frame stands on its card), A17 (British and American spelling for loose files too), A18 (Shift and the mouse
wheel move the names sideways; Python has a scroll bar for it), A19, A20. By a test: A1, A5, A16. **Not seen in a window yet:** all of them.

**Second comparison by name, 2026-12-26, by a script over the code of both windows:** of the 161 texts of buttons, checks and menu lines in Python
159 stand word for word in Rust, and all 16 texts that stand in a tooltip call. The two others: "Show more" (the Rust list always shows every hit) and
"only files a patch added or replaced" (an old Extract dialog of `anno_asset_browser.py`; the Extract page says "Only patch changes" in both).
A text that is there does not prove what a click does.

**In the project since 2026-12-26, 16:49 (compiled, 294 unit tests passed; not clicked yet):** hints of shortened texts, mouse pointers, state marks of the Tools page, the page of one
picture; the still picture of Blender in the window with "Live 3D | Still picture"; a message after a GLB export; the tab "3D (effects)"; "Complete
Package (...)" and "Single model" for a lone .rdm; "Animation clip" with its length, tracks and rate; the details line for texts, sounds and pictures; "Shift+drag an asset to move it" below a scene.

**The texts of the card, the materials panel, the picture strip and the debug report, 2026-12-26, in the sources, 664 tests:** compared text by text.
Mended: "Attached to" on the card (Anno 117, from the entry's own OBJECTLINK_TRANSFORM), "Cloth" among the materials, "Scene asset" and "(not part of an
asset)" in the parts list, the reason "This object only cuts a hole in the terrain or the water (N cut-out triangles)", "SHA-1 manifest" (.sha1, .tsv, .txt)
as kind of file, and in the debug report the clip that each model plays and " hidden" at steps nobody sees. Not seen in a window yet. The picture strip had no
difference. **Other on purpose:** the parts list also gives Position and Turn of an object; "CFG", "Source", "RDM group", "CFG material" and "Cutout" are left
out (Python's own bookkeeping; the card says "Placed by"); the debug report has no marks DATA, ENGINE and STAND-IN and no "no asset walk speed", as this program has no
stand-in numbers, no trace number and duration, and no "looks like a jump" (Python gives it only for its older planner, never for the engine's records).

**Clicked through on the invisible desktop, 2026-12-26, 17:02 to 17:08, with the installed version three** (`--tour`): theatre_01 (117) with every command of
Show, Detail, Speed, Ground, View, Light, This object, Inspect and all buttons of the page (130 steps); its pictures (44 steps); heavy_06 (1800) with View,
Light, This object, all of Tools and Extract (46 steps). No fault of the window: the steps that went wrong were the tour's own (a menu that is
called "Studio light: City" by then, buttons of a page that was left). Seen right for the first time: Space, Esc, F11 with Esc in the 3D view. Left out: Quit, Open in Blender,
Still picture, Check in Blender, Save picture.
Found on the way: a .cfg that the installed game does not have (an old favorite) said "no triangles"; it says so now.

**Wrong or missing, read once**

- **V1 to V3, V5 to V12, E4 to E7, E9, E10, E12, E15 and E16 are mended in the sources since 2026-12-26, 16:07** (all tests passed; not clicked
  through yet). What they were:
- 3D view: V1 pause is lost with another sequence, state, ship, detail level, model or ground. V2 "Zoom to part" goes where the part is in the
  closed model. V3 holograms do not ask whether the film camera is on. V5 "." without a choice does not reset the camera. V6 "Show only" is grey for an object of a scene. V7 one picture back from the
  start stops there (Python: end of the loop). V8 Shift+drag beside the model does not take the lifted piece. V9 a double click that places a hole
  also selects. V10 camera shots of an open model do not know where its pieces are. V11 the finder of slow frames and the trace can be on together.
  V12 the hint on the time does not say frame and clip.
- Asset page: ~~A1 to A20~~, all done on 2026-12-26 (the paragraph "Mended on 2026-12-26"); not yet clicked through (2026-12-28: the page was, see "Assets page (part 1)").
- Elsewhere: E3 test, report and clearing caches are grey during a job. E4 messages come at the end of a job. E5 a job
  without a total has a still bar. E6 the title does not name the job. E7 two installs of one game: only one is listed. E9 Ctrl+B outside the asset page does nothing visible. E10 Copy last command knows extractions only. E12 Clear caches does not read again. E15 how Blender ended is not looked at. E16 Ctrl+Q, Ctrl+O while something is written act.

**Other on purpose, or for the user to decide:** the list stays open after a click (Python shut it); the whole details line stands
there (Python cut it and wrote "ⓘ N notes"); no "matched by name only", as this program never gives a mesh a texture by its name; the tab "Images" is there
also for an object without pictures, and says so; names from the start page leave the search alone; settings of the view stay from object to object; closing leaves Blender open; the answer of a check is seen from
its first line; jobs that have no line of their own leave "Copy last command" at the one before; Ctrl+F looks for something while a field is
written in.

**Settled on 2026-12-26, 17:15, by reading both:** another direction of the open model, and "put together", let go of what was clicked (both). Python's GLB
follows the state, the ground and the detail level that are picked in the view; Rust exported the object as it appears at first. Written, not tried yet:
the GLB and Blender's still picture follow all picks (sequence, state, ship, detail level, ground). "Open in Blender" and its check stay with the object as
the game has it, because what is saved there is compared with that; Python's picks went in there too: other on purpose. The details bar: "Other on purpose, or for the user to decide".

**In the project since 2026-12-26, 17:33** (compiled; 294 unit tests passed, before the two new steps of the tour were added; not clicked yet): the GLB
and the still picture follow the picks; a file that the installed game lacks is named as such; `--tour` can take a picture of every open window
(`look <file.png>`) and pull a slider (`slide <number> <share>`).

**Clicked through with version seven, 2026-12-26, 20:24 to 20:47** (`--tour`, invisible desktop, pictures looked at): list of assets with wheel, pull,
several, keys and right click; the smallest window on every page; Tools with "More tools"; Dependencies; card, parts and hologram without a film; Light
settings and Graphics settings of both games; a search without an answer; no game installed, then its folder chosen; high-contrast colours; one picture
large with 1:1, Fit and "Export images" (57 pictures of the theatre, 218.5 MiB); Copy command, trial run, Debug report. Two faults, mended (come with version
eight): in the smallest window with "More options" the box "Leave out" ran under "File types" (now the hint above gives way); a search without an answer
right after the game was changed kept "reading the game's files…" for good. The other steps marked WRONG were mistakes of the tours. Not finished, as memory
ran short: several files extracted, still picture and check by Blender (tour e), the search for pictures and sounds (tour c); waiting: s, j, y, z.
Later that evening (21:35 to 21:52): the smallest window again, nothing covers anything (tour x); parts tree, names cut and exploded, Source XML with its
search, F3 and Shift+F3 (tour s). One fault of the button Info, mended for version
nine: it stayed blue without room for the panel, and a click then forgot the wish (`sees_info` in `desk/mod.rs`; Python: `toggle_about`, `_place_about`). Waiting: j, y, z, and v, n, c, e with the newest build.

## The window, compared by reading (fourth check, limits and what a click changes; 2026-12-26, 17:43)

Read side by side: `scene_panel.py`, `scene_layout.py` and the scene commands with `scenes.rs`, `arrange.rs`, `files/src/scene.rs`;
`studio_controls.py` with `lighting.rs`; `used_files.py` with `used.rs`; `outliner_panel.py` with `outline.rs`; `quick_find.py` with
`find.rs`; `image_view.py` with `zoom.rs`. Of `exploded_tool.py` only the choices, the parts tree and the texts. The same but for these,
which are mended in the working copy (compiled but for the list of parts; only the scenes have a test that ran; clicked since: the tours of the paragraphs after this list):

- Scenes: a change that changes nothing was a step to undo; `shared/` and `data/` of Anno 117 were two objects.
- Light settings: a double click on a slider never came (the window's class did not ask Windows for it).
- List of parts: what a search found in a shut object of a scene stayed out of sight.
- Exploded view (`exploded_tool.py`, `parts_tree.py`, `exploded_labels.py`, `exploded_card.py`, `clicked_facts.py`, 18:20; camera, hand,
  names, card and rows are the same): the hint about Shift+drag only for pieces that hang loose; Hide lets a piece go that the hand
  holds; the view goes home when what stands alone changes; the left arrow on a shut row goes to the row that holds it; what the
  slicing plane or the hole cuts away has no name (`Shape::box_left`).
- Keys: F3 and Shift+F3 go through what the search in a text found; in a question the arrows, Shift+Tab and the space bar work.
- New, in neither window before (asked by the user): "Clear" beside "Recent" on the start page, for the open game only.
- The list of assets: a click on the small arrow of an object opens and shuts its files (Python: only a double click or the arrow keys);
  its rows are not indented. The list stays where it is when the wheel turns over the picture.

**Every window file read side by side** (2026-12-26, 19:47): no file of the window is left without a note in its row. The names of parts
were compared by a test: 236,664 names of both games, 15 texts each, no difference. Mended by this last round: another detail level or
state during a film keeps the user's own view, not the camera of the film; the report on slow pictures tries it without the people and
counts pauses between pictures as late; clearing the log clears the bottom line too.

## The second check, in the running window (since 2026-12-27, evening)

The other sections are the first check: both programs read side by side. Here each row was used in the running Rust window (a tour in a
window on no screen, `CHATS/window/tours`), and what it did is laid beside what the Python code says, read again the same day. The
Python window itself is never started. SAME: text and result agree; the last column says how it was seen. Numbers in brackets are lines
of the Python file named first in the row or before it.

### The thirteen parts and what was seen of each (W8)

Counted from the tables of the first check (the sections from "Light and graphics panels" on): each row is one button, menu
entry, text or number. Done before this list: the menus View and Light, the Light settings, the Debug report, the ends of the Blender jobs
(95 rows, in this section).

| Nr | Part | Rows | Where the first check has them | Second check |
|---|---|---|---|---|
| 1 | Assets page: list, search, filters, rows; favourites and recent | 46 | "The Assets page", "Favourites and recent" | the most used seen: "Assets page"; what is NOT SEEN is listed there |
| 2 | Extract page; right click > Extract; Only its pictures | 57 | "Extract page", "Extract", "Only its pictures" | the most seen: "Extract page, Tools and Output", with what is NOT SEEN |
| 3 | Tools and Output pages; the reports of the checks | 66 | "Tools and Output pages", "The reports of the checks" | the most seen: "Extract page, Tools and Output", with what is NOT SEEN |
| 4 | Pages for the browser; what an extraction leaves on the disk | 32 | "Files that patches replaced", "What an extraction leaves" | the most seen: "Bars, menus, keys ..." |
| 5 | Info and the small windows of the 3D view | 34 | "3D view: the small windows" | the most seen: "Info and the small windows", with what is NOT SEEN |
| 6 | Bars above and under the picture, More, Sound, right click | about 30 | "3D view: menus and bars", without View and Light | the most seen: "Bars, menus, keys ...", with what is NOT SEEN |
| 7 | Help and the frame: menus, status, start, questions, what is kept | 52 | "The frame of the window" | the most seen: "Bars, menus, keys ...", with what is NOT SEEN |
| 8 | Keys: of the window, in the list, in panels | 49 | "Keys of the whole window", A, B and C of "The list of keys" | the most seen: "Bars, menus, keys ...", with what is NOT SEEN |
| 9 | Settings, hints, scenes | 25 | "D. Settings", "Hints", "Scenes" | the most seen: "Bars, menus, keys ...", with what is NOT SEEN |
| 10 | Export GLB…, Blender, a sound file | 70 | the sections of that name | Export GLB… and a sound seen; what needs a Blender that runs cannot be seen in a tour |
| 11 | Graphics settings | about 10 | "Light and graphics panels" | the most seen: "Bars, menus, keys ...", with what is NOT SEEN |
| 12 | Shows: menu and controls | 28 | "The shows" (the shows themselves belong to `shows`) | the most seen: "Bars, menus, keys ...", with what is NOT SEEN |
| 13 | What moves, and the two reports line by line | 36 | the two sections of that name | seen: the two tables by reading, and the mended lines in the window (`r13_reports`, under them) |
| | **together** | **about 535** | | |

### Assets page (part 1)

Tours `a1_search` (Anno 1800, 50 steps), `a2_filters` (41) and `a3_search117` (Anno 117, 25), 2026-12-27
and 2026-12-28: no step wrong; what they wrote was laid beside the table "The Assets page, control by control". The table's rows hold, and:

| Control | What the tour showed | |
|---|---|---|
| Line above the search | Anno 1800 "25,149 assets · 197,763 files", Anno 117 "38,079 assets · 172,652 files"; "No matches" | SAME |
| Search: brackets and patterns (difference 1 there) | "institution 01 (diff)" 16 assets, the texture opens; `*theatre*_diff_0.dds` 37 | SAME now: mended since the first check |
| Search: words in any order, British and American | "gray" and "grey" the same 63, "theater" and "theatre" the same 96; "barley farm" 8 | SAME |
| Nothing found | "Nothing found for “barlei farm”", "Did you mean:", Barley Farm; for "barley farm" in Anno 1800, which has none: "Only some file types were searched.", "Search all file types" | SAME |
| Filters, Hide low-detail copies, File paths, Sections, Thumbnails | each turned once; without the hiding 38,130 assets · 207,116 files | SAME |
| Tooltips | × "Close asset list (Ctrl+B or Esc in empty search).": Python says "drawer" | SAME in sense |

| Several rows chosen with Shift, a section title among them (`a4_several`, 33 steps) | the title counts for all files of its section: "Extract selected (18)"; before it said 2 | WAS A FAULT, mended 2026-12-28 (6c6d53e) |
| Right click on a row: Copy name, Copy path, favorites, Show only this folder (`a5_menu_of_rows`, 34 steps) | "Folder: …/public/institution_01  ×", 1 asset · 24 files; "Filters (1)"; Clear filters | SAME |
| Right click on a title among several chosen rows (`a6_right_on_title`, Anno 117, 22 steps) | all stay chosen, "(18)", and the menu of the files comes; on a title alone "Collapse section" | WAS DIFFERENT, mended 2026-12-28 |

| Favorites, Recent and its Clear on the start page (`v2_ctrlk`, 25 steps, 0 wrong) | each game has its own; "The recent objects are forgotten; favorites stay" | SAME |
| Wheel, and rows pulled over with the mouse (`v1_rest`, 74 steps; one wrong, the tour's own: "Export images" stands there only after "Only its pictures") | nine rows for three notches; "Extract selected (17)" | SAME |

| Folder, Types and Archive with a value, typed and Enter (`f1_filters`, 51 steps; one wrong, the tour's own) | heavy_06: 1 asset; with dds 40 files, with data12.rda 6; "Filters (2)"; each emptied again: all 166,042 rows | SAME |

| Copy archive name (`c1_card`) | "Copied: data22.rda" | SAME |

| What was mended on 2026-12-27: "×8 (17)", the end of a long path, "Many matches: type more of the name, or select one.", the whole folder of a filter and name and folder of the game as hints, Space plays a sound (`w6_mended18`, `w6_mended117`, 48 steps each, 0 wrong, 2026-12-29) | each as written there; the sound of Anno 117 in `w7_glb117` (27 steps, 0 wrong) | SAME |

The rest of the table, 2026-12-29 (`ra_assets18`, `ra_assets117`, 0 wrong steps, both games):

| Control | What the tour showed | |
|---|---|---|
| Every kind in "All asset files", counted | Anno 1800: .cfg 6,129; .rdm 7,674; pictures 13,986 assets · 161,355 files; .prp 3,392; Config/Text 9,762; Everything 166,042. Anno 117: six kinds, no .prp, as it ships none | SAME |
| A kind of one's own in Types: `wem` | the box says "Custom"; 70,997 files in Anno 1800, 69,044 in Anno 117 | SAME |
| One letter, "a" | "Many matches: type more of the name, or select one." | SAME |
| Down, End, Home, Page Up and Down, Left, Right in the list | each goes where the table says; Left and Right shut and open a section | SAME |
| Favorites and Recent of two games | each game shows its own after a change to the other and back | SAME |
| A name that stands for several looks, "Poplar" (`rb_assets18`, 32 steps, 0 wrong) | one row; a click opens it into its 5 .cfg and 6 .ifo; another click on one of these opens that look | SAME |
| Island files, "moderate_c_01.a7m" (`rb_assets18`) | "Nothing found …", "Only some file types were searched."; "Search all file types" then finds 22 | SAME |
| Theme Light and Dark with the list open (`rb_assets18`) | both pictures were taken and looked at | SAME |

NOT SEEN: what Ctrl+K lists (a tour only tells that the box would open: it asks for a hand on it); the wheel with Shift.

### Extract page, Tools and Output (parts 2 and 3)

Tours of Anno 1800 (`e1_extract`: Anno 117), 2026-12-28, all with
0 wrong steps but one, which was the tour's own: `e1_extract` 41 steps, `e2_extracting` 38, `e3_choices` 31 (its one wrong step: "Verify
extracted files" is grey in a trial run, as in Python), `t1_tools` 28, `t2_reports` 31. Seen:

| Control | What the tour showed | |
|---|---|---|
| The four choices, More options, Folders, File types, Archives, Clear, + graphics … + interface | each once; the command line goes along | SAME |
| Existing files | "newer" gives `--newer`; "never": a second run writes 0 files | SAME |
| Convert textures; Profile | keep .dds, png, tga, jpg, bmp; (none) and the 14, each with its note | SAME |
| Trial run, then the real one with Verify | "verified … files are as in the game"; the page stays, with Details, Open folder and × | SAME |
| Files, Messages, Wrap lines, Save…, Clear on Output | each once | SAME |
| Profile sizes, Folder sizes | tables of 14 profiles and 39 folders | SAME |
| Load order, Test, Write, Clear caches, the four Open … | each answers | SAME |
| Check (F7), Compare with index, Audit descriptor chains | 38 archives; 441,372 paths, no difference; delta +0 | SAME |
| Find, Show, Presets, Show in Assets | 190 matches, the first 30 shown; the layers of assets.xml; the search in the list | SAME |
| Convert to png, Alpha "separate", Delete .dds after converting (`e4_converting`, 46 steps) | 50 of 50 pictures converted, 45 with an alpha of its own | SAME |
| Check… of a folder, Write and Verify checksums… (`e4_converting`) | "verified 50 files are as in the game", then what is missing | SAME |
| Anno 117 (`t3_tools117`, 36 steps): Check, Load order, Profiles, Compare with index, Audit, Find, Show, Test | 44 archives; 430,836 paths, no difference | SAME |

| Compare… (`t4_rest`, 51 steps, 0 wrong) | "new 0   gone 0   changed 0   the same 44", "clean: yes" | SAME |
| Report… (`t4_rest`) | asks where to, saves and opens the page; 38 archives with their numbers | SAME |
| Locate…, Set up add-on with Cancel (`t4_rest`) | "Saved: …", "Ready"; the box asks and nothing is copied. Any .exe is taken, in Python too | SAME |

Check for missing Blender files… of a folder with a .cfg (`f1_filters`, heavy_06): "54 files are missing in this folder:", 20 of them and "… 34 more". It counts
every mention, so one picture stands there several times; Python counts the same way (`cmd_blendercheck`). SAME.
A tour can start no real extraction that names no folder (`g1_guard`; 5c547d1).
For the user to decide: "My own selection" with nothing in it starts the whole game (70 or 156 GB) without a question, in both programs.

### Info and the small windows (part 5)

Tours `i1_info` (both games, 31 steps), `i2_texts` (34) and `i3_scene` (29), 2026-12-28. The one
step that did not work was the tour's own: "Undo" stands in the menu of a row as "Undo: Add to scene". Seen:

| Control | What the tour showed | |
|---|---|---|
| Info, Anno 1800 (heavy_06) and Anno 117 (tavern_01) | cost, upkeep, needs, makes, region, "Gets goods from" and the entry's lines, in the order of the table | SAME |
| Parts and materials: Search parts, ×, a click on Triangles | 54 parts; "No part matches"; sorted by number, with ▾ | SAME |
| Dependencies: groups, Find a file, the sum, Full report | 43 files · 121.0 MiB; "diff" leaves 2 files · 32.3 MiB; a report of 610 lines | SAME |
| Source XML: Find in this text, ‹ › | 3,574 lines; "1 of 134", on and back; the places are marked | SAME |
| Scene of two objects, Arrange scene, Info of a scene | "2 assets · 50,659 triangles · Shift+drag an asset to move it"; the window as in the table; both objects as links | SAME |

| Show only, Show all, H, Alt+H, Details and More (`i4_parts`, 46 steps) | the circles of the others go empty and full again; Details 8 lines, with More 66: every raw field of the material | SAME |
| "Undo: Add to scene", Clear (`i4_parts`) | back to "1 asset · 35,677 triangles"; "Scene cleared · Ctrl+Z brings it back" | SAME |

| A click in the exploded view (`c1_card`, 49 steps, 0 wrong; a saved picture was looked at) | the piece has a blue outline, a frame and its name; "Shift+drag pushes a piece aside · Esc puts this one back"; a double click opens it alone | SAME |
| Arrange scene, a change (`c1_card`) | x of the second object to 40, "Line up" puts both side by side again; the line at the bottom follows | SAME |
| Arrange scene, a number with a comma | Python keeps the number before; Rust takes the comma as a point, as Light settings do in both | BETTER IN RUST, 2026-12-28 |
| The card of a piece in the exploded view (`w9_left18`, `w9_left117`, 40 steps each, 0 wrong, 2026-12-30; the pictures were looked at) | its name, "part of" the object, its textures with their names, Texture, Size, Triangles, "Copy this material for a CFG", Model, Material, Placement; a texture that is not shipped says "not in the game's files" | seen in Rust; not held against Python's card line by line |

### Bars, menus, keys, scenes, export, shows (parts 4, 6 to 12)

Tours `b1_bars` (51 steps; two wrong ones were the tour's: "Play sounds" is taken from the open
menu) and `h1_frame` (57, 0 wrong), Anno 1800, 2026-12-28. Seen:

| Control | What the tour showed | |
|---|---|---|
| More: favorites on and off, Details bar, Show one model, Inspect | "… is now a favorite", "… is no longer a favorite"; 35,677 triangles · 54 textured materials | SAME |
| Images | eight cards with kind and size; 3D leads back | SAME |
| Alt+Left, Space, Left, Right; a lone model | the object before; "Single model", what needs a .cfg is grey | SAME |
| ☰ with its sub menus; the logs | the entries of the table; each log opens its own file | SAME |
| Keyboard shortcuts, What's new, About | as in the table | SAME, What's new ONLY IN RUST |
| Larger text, Ctrl+B, Ctrl+F, F11, Esc, Find installed games again | each did what it says | SAME |
| Sound (`b2_sound`, 26 steps, 0 wrong) | the switch, the volume from 1 to 8, then "Play once" with the object's lists | SAME |
| A link of Info: "Gets goods from" Furnace (`b2_sound`) | that building opens, and Info is about it | SAME |
| Keys (part 8; `k1_keys`, 75 steps; one wrong: the tour has no name for "?") | 5, G, W, R, L, O, C, E, T, Page Up and Down alone and with Ctrl, F11, Esc, F6, F9 did what the list says. 1 to 8, + and −, F, Home only move the camera, which a tour does not tell | SAME as far as seen |
| Export GLB… (part 10; `x1_export`, 33 steps, 0 wrong) | whole object 63 of 63 parts, one model, a lone .rdm, Anno 117 113 of 113 parts; the proposed names of the table; what is not in the file is told | SAME, MORE IN RUST as in the table |
| Scenes (part 9; `s1_scenes`) | Save, Clear, Load: both objects come back. Ctrl+Z in the search belongs to the text there, in both | SAME |
| A scene that cannot be read or written | the box named no file ("The file was not found."); Python names it | WAS DIFFERENT, mended 2026-12-28 |
| Every entry of Show, 50 of them (part 12; `m1_shows`, 82 steps, 0 wrong) | each begins in place of the one before; no way in: "This building is not open from above: there is no way in." How they look belongs to `shows` | SAME |
| Graphics settings (part 11; `m1_shows`) | opens with the game's own levels; what does nothing yet is grey. Not one of its levels was changed | SAME as far as seen |
| Graphics settings, every level of every row that does something (`q1_levels18`, `q1_levels117`), 2026-12-28 | Anno 1800: 8 rows, 41 changes, each level and back; Anno 117: its first page has no row that works here, the other two are done. Each was taken, the settings line follows, "Graphics Quality" goes to "Custom" when one of the others is changed; no message of a fault. How a level looks was not compared | ONLY IN RUST |
| Trace slow frames (`q1_levels18`, `q1_levels117`) | "Watching every frame. Switch it off again for the report", then "1775 pictures, 2 of them slow. MEASURE AGAIN: other programs took 59% of the processor …" and the path of the report | SAME |
| Build menu with icons: the wheel over them (`q2_icons_mouse`, Anno 1800) | Ornaments, Vegetation: four turns down show the rest of it, up again as before | ONLY IN RUST |
| Find what slows it down (`q1_levels18`) | each step with its per cent, "without: sun shadow", "without: drawing the people" …; and at its end the window "What slows it down" (`q3_slow18`, `q3_slow117`, 2026-12-28) | SAME |
| Build menu with icons: the right button on an icon (`q2_icons_mouse`, Anno 1800) | the menu of a row: Extract, Export GLB…, favorites, Add to scene, Copy path …; the Bakery opens | ONLY IN RUST |
| On the disk (part 4; `d1_disk`): `_manifest.tsv`, `_extract.log`, a second run, Stop | 94 files, new manifest, the log goes on; stopped after 632 files: each of the 632 is there with the size that the manifest says, no half file | SAME, Stop BETTER IN RUST |
| The pages of Report… (part 4), looked at in a browser, Anno 1800 | six numbers, 38 archives, 11 texts, 1 picture with its two circles; an archive opens over the page with its filter and "download CSV"; no broken picture. The bar of the newest archive leads nowhere (`#a33`: it stands under `#focus`), in Python too | SAME |
| The same pages of Anno 117 (`d3_pages117`), looked at in a browser, 2026-12-28 | six numbers, 44 archives, 32 texts, 24 pictures with their circles, none broken; "content diffs" and "visual diffs" open; the bar of the newest archive (`#a42`) leads nowhere here too | SAME |
| What is kept (part 9; `d2_settings`) | theme, larger text, details bar, folders, Save to and the choices of Extract stand in program.txt at once | SAME, table D |
| Hints of a filter and of the game, notes of the details bar | "Folder: data/… Click to show everything again."; name and folder of the game; "ⓘ 5 notes" with all of them | SAME now: the four that the first check mended are seen, but for the cut message |

| Read the manual, F1 (`rc_boxes18`, 2026-12-29) | both open docs/shared/manual.md of the project on GitHub; Python opened README.md beside it | DIFFERS on purpose |
| Quit (`rc_boxes18`) | the program ends by itself, code 0 | SAME |
| What was laid cannot be read (`rc_boxes18`: a layouts.txt that is no text) | the log says "NOT READ: what was laid (layouts.txt): …"; the modules can be laid all the same | ONLY IN RUST |
| A scene that cannot be written (`rc_boxes18`: a drive that is not there) | the box "The scene was not saved" with the path and the reason of Windows; the scene stays | SAME |
| A log that cannot be written (`rc_boxes18`, the run before it) | the box "The log was not saved" with the path and the reason | SAME |

**The main chat's tours that these replace** (their steps compared by a script, 2026-12-28): `d`, `g`, `j`, `n` wholly; `e`, `s`, `u`, `v`, `w` with
`v1_rest`, but for "Still picture" and "Check the object in Blender" (`e`, `v`), which need a Blender, and "Export images" (`v`). Not replaced: `a`, `b`, `c`, `f`, `h`, `i`, `info`, `k`,
`l`, `leak`, `m`, `o`, `p`, `p14`, `p15`, `q`, `r`, `v9`, `v12`, `v14`, `x`, `y`, `z`.

### What ends a job

One fault was behind five of these rows: a job was begun as "launch Blender", shown as "Launch Blender", and that
shown name was compared at its end, so nothing that hangs on the name ever happened.

| Control | Python | Seen in Rust | | How |
|---|---|---|---|---|
| Launch Blender, Stop while it works | nothing to stop there (`auto_blender_setup`, `anno_rda_gui.py` 3297) | the bottom line is empty 1, 3 and 8 s after Stop; Messages has one line | MENDED: it stayed at "Checking the Anno add-on…" | tour `w2_stop` |
| Launch Blender, the add-on is there | "Blender launched with the Anno add-on ready." (3382) | the same words | SAME, MENDED | tour `w2_opens` |
| Launch Blender, the add-on cannot be set up | box "Blender was not started", "Setting up the Anno add-on failed: …" (3389) | the same title and words | SAME, MENDED: no box came | tour `w2_boxes` |
| Launch Blender, Blender itself does not start | box "Blender did not start" (3492) | the title, by a unit test only | not seen in the window | test |
| Set up add-on, how it ended | box "The Blender add-on is ready" or "… was not set up" (3392) | "… was not set up" with the reason; none after Stop | SAME, MENDED: no box came. "is ready" not seen: the stand-in Blender enables nothing | tours `w2_boxes`, `w2_stop` |
| Export GLB…, how it ended | box "The model is exported", Open folder (`anno_asset_browser.py` 15272) | the same title, what is not in the file, [Open folder] [Close] | SAME, MENDED: no box came | tour `w2_boxes`, heavy_06, 63 of 63 parts |
| Only its pictures, how it ended | no box | no box | SAME | tour `w2_boxes` |
| Still picture (Blender) that failed | box "Blender could not render this" (15335) | the same line of code as above | not seen: needs a Blender that runs | reading |

### The Debug report, list by list (W3)

Six objects that fill as many lists as possible, opened from Inspect > Debug report and read whole in
Messages (tour `w3_lists`): gunboat, tunnel_entrance_02_03 and birdscat of Anno 1800; ornament_4x4_burial_mount_hill_01, ship_trireme_02 and
wreck_small_01 of Anno 117. To find them, 208 such reports of 207 objects of both games were read (`--ask object`). "Never filled": in none
of the 208. Python: `format_report` in `package_debug.py`; the numbers behind a name are how many lines each shows.

| List in Python | List in Rust | Seen in Rust | |
|---|---|---|---|
| the line at the top, OK or what is wrong | the same | "OK: every part was found…", "NEEDS A LOOK: 1 missing", "… 1 picture(s) that the game does not ship" | SAME |
| Unresolved/missing entries (20) | Missing (20) | trireme 1, wreck 15 with "×34" behind one that is asked for more often | SAME, other name |
| Placement anomalies (8) | Without a valid place (20) | never filled | not seen; a unit test has the text of a line **Window chat, 2026-12-30: seen in a tour, on a small mod with faults built for it: "Without a valid place: 1", "#2 heavy_06_part2_lod0.rdm (broken.cfg, entry 1): its size is zero".** |
| Unmapped shader IDs | Shaders without a name (20) | never filled | not seen **Window chat, 2026-12-30: seen in a tour, on a small mod with faults built for it: "Shaders without a name: 1 (drawn with the usual one)", 99999.** |
| Unresolved normal/metallic/rough/height refs (8) | Images that the game does not ship (20) | tunnel 1: the file, the mesh and its material | SAME; Rust names every kind of picture, not four |
| – | Not found for a material (20) | never filled | ONLY IN RUST, not seen |
| – | Materials without an image (20) | burial mount 1 | ONLY IN RUST |
| Hidden by the playing sequence (12) | Hidden while this plays, by name (12) | gunboat 3 (one of them ×6), trireme 8, each with its reason | SAME, other name |
| Skipped/limited entries (12): effects | Effects that are off, by name (12) | gunboat 14: twelve lines and "… 2 more" | SAME for effects that are off |
| Skipped/limited entries: ground pictures that draw nothing (`cOpacity 0`) | Known and not drawn yet (12) | birdscat 1, with the reason | MENDED: the picture's own log told it, the report did not |
| Skipped/limited entries: props that the dice did not pick | Props that the dice left out, by name (12) | restaurant_table_01 (Anno 1800) 6, residence_tier05_03_02 12; asked in a terminal the dice fall anew | SAME, other name |
| – | Put on it by the game (20): guns, soldiers, parts of ships, crowds, each file with its places | battle_cruiser (a skin) 3, roman_tower_01 16, roman_gate 20, kontor_01 1 | ONLY IN RUST |
| – | To know about them | the skin: whose guns it has; tower and gate: what the game hides out of combat | ONLY IN RUST |
| – | Not put on it | no example known: the airship platform stood here until `files` found that its empty list means none (6684fed) | ONLY IN RUST, not seen since |
| Skipped/limited entries: more parts or deeper files than its limit | – | – | not needed: Rust has no limit of parts |
| – | Lights that cannot be read, by name (12) | never filled | ONLY IN RUST, not seen |
| – | Cannot be read (20) | never filled | ONLY IN RUST. Seen 2026-12-30 in a tour with a broken object: "Cannot be read: 1" with the name of the file |
| – | Taken in place of a file that is not shipped | never filled | ONLY IN RUST, not seen; a unit test has it |
| – | Clips that do not fit | filled in 12 of the 208 reports; none of the six of the tour | ONLY IN RUST; its words come from the same report, not read in the window |
| – | Pictures that are almost black | filled on 2026-12-30 (`v2_moves18b`: 2 pictures) | ONLY IN RUST, seen |
| – | Very small pictures; In the colour of the owner | trireme 2 and 11, gunboat 5 | ONLY IN RUST |
| PRP materials with raw fields (8) | – | in the panel of a part: Details > More | another place |
| Materials preserving C4b (8) | – | – | MISSING IN RUST, as before: it only says what the GLB keeps |
| Sequences, Models, other .cfg files, people | the same | all five objects; people: burial mount 6 | SAME (the words: "The two reports line by line") |

### Light settings, control by control (W4)

`studio_controls.py`, heavy_06 of Anno 1800, tour `w4_panel`: after each step the tour told every
control of the panel with its value and whether it is grey. (SAME: what the named line of Python does.)

| Control | Python | Seen in Rust | |
|---|---|---|---|
| in the light of a game | all but the two upper boxes grey, the two lines of words (117) | the same nine controls grey, the same words | SAME |
| The object's own lamps | turns for the look on show (173) | off, on again; the rest does not move | SAME |
| The game's own light, off | the studio that was last on (179) | Light > Studio light goes to Forest, "Game day" loses its mark, all is usable, the words go | SAME |
| The game's own light, on again | back to the time of day | "Game day" has its mark, all is grey again | SAME |
| start values | 0°, 100 %, 0 %, 50 % | the same four | SAME |
| Direction, by the mouse | -180 to 180, the field goes with it (152) | a click at three quarters: 100° (not 90: the ends of the slider keep half a knob free) | SAME |
| Strength, by the mouse | 0 to 200 % | a click at a quarter: 44 % | SAME |
| Background, by the mouse | 0 to 100 % | a click at three quarters: 78 %; a double click puts it back to 0 % | SAME |
| Background blur, by the mouse | 0 to 100 % | a click at the left end: 0 % | SAME |
| double click on each slider | that value alone goes back (144) | Direction, Strength, Background and blur each back to its start value, the others stay | SAME |
| Direction typed: -200,5 | comma counts as a point, held at the end (160) | -180° | SAME |
| Strength typed: 350 | more than the slider has | 350 %, the knob at the right end | SAME |
| Background typed: abc | the value before comes back | 0 % | SAME |
| Background blur typed: 120 % | held at the end | 100 % | SAME |
| Right, Ctrl+Right on a slider | a step of 1, of 10 (Tk's own rule) | 0° to 1°, to 11° | SAME; the first check said "nothing": out of date |
| Home, End on a slider | to the ends | -180°, 180° | SAME; the same |
| Light stays in place when the view turns | turns (185) | off; Reset can be used then | SAME |
| Reset | all settings back, the two upper boxes stay (191), then grey (133) | the same, and "Light stays in place…" is on again | SAME |
| each look keeps its own two boxes | `scene_lights[mode]`, `scene_world[mode]` | Plain materials: both off; In-game look: both on again | SAME |
| Esc | shuts the panel (87) | shut | SAME |

### The menu Light (W4)

`fill_light` in `viewer_menu.py` (206), heavy_06 of Anno 1800 and the bakery of Anno 117, tour `w4_light`: every entry
used, all marks of the menu told before and after.

| Entry | Python | Seen in Rust | |
|---|---|---|---|
| In-game look, Plain materials | one of two; each look keeps its light | the mark moves; Plain goes to the studio, In-game back to the time of day it had | SAME |
| Game day, dawn, dusk, night | one of four | each takes the mark from the one before | SAME |
| Studio light, eight worlds | the same eight | the mark is inside, and the entry says "Studio light: Night" | SAME, and one reads it without opening the menu |
| Night: 1 more fires and lamps (bakery: 8) | `toggle_night` (3242): night, and back to day | the same; the number is of the object | SAME |
| Edge smoothing | a switch, on | off, on | SAME |
| V-sync | "V-sync, every picture equally long", until the program ends | ONE switch, "V-sync", as in both games; kept for the next start | DIFFERS on purpose |
| Depth blur and contact shadows | a switch, off | on, off | SAME |
| Light settings… | opens the panel | opens it | SAME |
| Fix Sun Position | – | on, off, on in both games | ONLY IN RUST |
| With electricity (Anno 1800) | – | Anno 1800: on, off. Anno 117: grey | ONLY IN RUST; MENDED: in Anno 117 it could be turned and did nothing |
| R | the other look (3884) | in-game, plain, in-game | SAME |
| L | the next light of all twelve (3891) | dawn, dusk, night, City, Courtyard | SAME |
| the line at night | "At night most people and animals stay home, as in the game" | the same, and it goes after a while | SAME |

### The menu View and its keys (W4)

`fill_view` (58), `_key` in `mesh_viewer.py` (3836), heavy_06 of Anno 1800, tour `w4_view`: every entry of the
menu told, its marks and what is grey; then each used by its key, or by the menu where it has none.

| Entry, key | Seen in Rust | |
|---|---|---|
| all entries, their order and keys | all entries of Python in its order; also "LOD 0" to "LOD 4" for this object | SAME |
| Perspective, 5 | off, on | SAME |
| Reset camera, F | the picture changes, no mark does | SAME; where the camera stands then was not measured |
| Detail level: LOD 1, Best | the mark moves; the object is read anew: 63 of 63 parts both times | SAME |
| Speed: 0.25x, 1x | the mark moves | SAME |
| Space | the button turns from pause to play, and back | SAME |
| One frame on, One frame back | the picture changes while paused | SAME |
| Ground grid: Off (G), Clear, Quiet | the mark moves among the three; G turns it off | SAME |
| Building plot | off, on | SAME |
| Ground height | its slider and "0.0" come below the picture, and go | SAME |
| Exploded view, E | Explode, slider, per cent, Layers, Turn, Show, Parts come, with the line on what a click does; and go | SAME |
| Exploded view shows: Names and lines, Facts, Dust and weight | each off, on | SAME |
| Exploded view shows: Film camera | off, on, together with "Film camera in the effects" of the menu Show | SAME: one switch in both programs |
| Exploded view shows: Parts tree | the tree comes with its parts and triangles (25,348 in all), and goes | SAME |
| Slicing plane and round hole, C | Slice, slider, Flip, From above come, and go | SAME |
| Zoom to, Hide, Show only the selected part, without a part | grey | SAME (Python: dimmed, and they do nothing) |
| the same three with a part | usable; the line says "Selected: Material #35 · heavy part" | SAME, the words too (`anno_asset_browser.py` 13237) |
| Hide, H | the dot of that part is empty, "Show all" can be used, the line is empty | SAME |
| Show all parts, Alt+H | the dot is full again, "Show all" is grey | SAME |
| Show only the selected part, / | nothing while no part is chosen; with one, the dots of all other parts are empty and "Show all" can be used | SAME (3858) |
| Parts and materials, N | the panel with 54 parts comes, and goes | SAME |
| Wireframe, W | on, off | SAME |
| Light and particle markers, O | "Yellow: 13 lights. Blue: 30 smoke, fire and other effects" over the picture | SAME, the words too (28) |
| Bones | "In orange: 725 bones" | SAME words; Python counts the bones of its one joined skeleton, not compared |
| Dummies, blockers and lights | "Lines of the .ifo file: 7 dummies, 1 bounding box, 1 mesh bounding box, 1 build blocker, …" | SAME, the words too (37) |
| Front and back of surfaces | on, off, with the note on blue, red and grey | SAME, the words too (47) |
| Walls seen from inside | off (with its note), on (without) | SAME, the words too (48) |
| Times over the picture | on, off | SAME; its numbers were not read |
| Save picture (PNG), F12 | "Saved …\heavy_06_20261227_204101.png", a file of 7.4 MB | SAME: folder, name (3699). A tour now writes below Temp, not into the pictures of the user |
| Copy picture, Ctrl+C | "Picture copied (3840 × 1914)" | SAME words (4468); a tour does not touch the clipboard |

Not seen in these three: the right click in the picture, and what each
light does to the picture (the renderer's own comparisons have that).

## Light and graphics panels, control by control (2026-12-27, 03:45)

Read side by side, nothing clicked: `studio_controls.py`, `studio_lighting.py`, the Light menu in `viewer_menu.py` with
`desk/lighting.rs`, `wishes.rs`, `desk/menus.rs`, `desk/graphics.rs`, `graphics.rs`.

**Light settings.** Each side has **four sliders**. The tour's "no such slider now" is right: its last line, `light 9 twice`, asks for
a ninth that neither window has.

| Python | Rust | Limits, start value (both, unless said) | Ends in | |
|---|---|---|---|---|
| The object's own lamps | the same | off with plain materials, on with the in-game look; kept for each look | `scene_lights` / `Shown.has_lamps`: lamps, their shadows and glows | SAME |
| The game's own light | the same | off with plain materials, on with the in-game look; kept for each look | `scene_world` / `Wishes.of_game`: light of the game or of a studio | SAME |
| Light stays in place when the view turns | the same | on; grey in the game's light | `to_picture` / `Studio.world_space` | SAME |
| Direction | the same | -180 to 180 degrees, 0 | `to_picture`: turns sky, sun and picture of the studio | SAME |
| Strength | the same | slider 0 to 200 %, typed also more; 100 % | sky and sun times it, `u_strength` of the picture behind | SAME |
| Background | the same | 0 to 100 %, 0 | `u_opacity` | SAME |
| Background blur | the same | 0 to 100 %, 50 % | `u_blur`, squared in both | SAME |
| the four fields | the same | Enter or leaving takes the number, a comma counts as a point, no number goes back | the same settings | SAME |
| double click on a slider | the same | that value goes back to its start value | the same settings | SAME |
| Reset | the same | grey while all is at its start value, and in the game's light | all settings, not the two upper boxes | SAME |
| "These are for studio light. ..." | the same | seen in the game's light | nothing | SAME |
| click beside the knob | jumps there | Python (Tk's own rule, `ttk/scale.tcl`): one step of 1 towards it, repeated while held. That is 1 degree for Direction, but 100 % for the others | the same settings | DIFFERS: Rust is better, keep |
| right or middle button on a slider | nothing | Python: jumps there, as the left one does in Rust | the same settings | DIFFERS: not needed |
| arrow keys, Ctrl+arrows, Home, End on a slider | nothing | Python: a step of 1, of 10, to the ends; the arrows are of use for Direction alone | the same settings | Out of date: they work, seen in the window on 2026-12-27 ("Light settings, control by control (W4)") |
| Tab | goes only through the four fields | Python: through boxes, sliders, fields and Reset; the space bar turns a box | nothing | DIFFERS; Mended 2026-12-27, in the main chat's build (359 tests of the window passed), seen in the window by the main chat's tour (150 %): three Tabs frame "The object's own lamps", Space unticks it: the same way as Python, with a frame |
| "Double-click: back to the usual value" | the same words | Python: a small window at the mouse; Rust: at the bottom of the panel | nothing | DIFFERS: place only **Written 2026-12-27 by the window chat (its hand-in one, 392 tests; not seen with a real mouse): a hint at the slider once the mouse rests on it, the line at the foot is gone.** |
| the settings when the light of a game was not read | - | Python: the forest at its start values. Rust: the forest with the values of the grey sliders | sky, sun, picture behind | DIFFERS: mended in the renderer's copy after version eleven, with a test; not compiled |

**Light menu.**

| Python | Rust | Start value | Ends in | |
|---|---|---|---|---|
| In-game look, Plain materials (R) | the same | In-game look | `shading_mode` / `Wishes.in_game` | SAME |
| Game day, dawn, dusk, night | the same | day | `game_world` / `Wishes.time` | SAME |
| Studio light: eight worlds | the same eight | Forest | `studio_world` / `Wishes.studio` | SAME |
| Night: ... more fires and lamps | the same | only where there are some | the game's night, and back to its day | SAME |
| Edge smoothing | the same | on | samples of the picture | SAME |
| V-sync, every picture equally long | the same | on | the swap of the pictures | DIFFERS: Rust keeps the choice for the next start, Python only until it is closed |
| Depth blur and contact shadows | the same | off | `post_fx` / `Wishes.blurred` | SAME |
| - | Time of day: 13:00…; The day goes on by itself | | the clock in Light settings (typed, pulled or with the arrows); a whole day takes 24 minutes, as in both games, and follows the speed; Pause and a show stop it | ONLY IN RUST |
| Light settings... | the same | | opens the panel | SAME |
| - | Graphics settings... | | opens the panel | ONLY IN RUST |

**W323 running daylight (CLOSE).** In both games,
`clock::Running::goes((Option<Which>, &Wishes), now: f64, stands: bool) -> Option<Time>`
takes real seconds since scene start. A step returns `Some(Time::At(ms))` in daylight
milliseconds from midnight. Feed that time back on the next frame. `None` leaves the light alone.
The viewer multiplies the change in whole elapsed milliseconds by the chosen integer speed
percentage and keeps the result in hundredths of a millisecond. For a step of S milliseconds
the threshold is 100 × S. At or above it, advance once by S, wrap at the game's day length,
subtract the threshold and retain at most one threshold of credit. Each game's executable
supplies S independently through `desk::speeds::tick_step`. A missing step reports NOT FOUND
and leaves the chosen time static. Fractional credit is a viewer control. At 10% speed,
1,000 frames of 1 ms earn 100 ms.

A speed change keeps credit. Pause and shows hold it, and the first resumed frame sets a new
real-time origin. A different requested time or game, a backwards running timestamp, a new
scene, disabling the day or losing the clock resets credit. The show timeline and its seeks
and restarts use their own `self.lived`. This daylight output wraps and cannot serve as elapsed
GAME time for animation. S323 still needs separate GAME and REAL routing. Engine pause activation,
alternate tick modes, protected mappings and UI clocks remain UNKNOWN here.

shows (Codex Astra, Extra High), 2027-01-01

**Graphics settings: all of it ONLY IN RUST.** Python has no such panel; it drew with the games' best levels, typed in. The rows come from
the menus of the game at run time, and start with the levels of its engine.ini. In Rust these do something:

| Row | Anno 1800 | Anno 117 |
|---|---|---|
| Graphics quality (preset), V-sync, view distance, shadow, lighting, anti-aliasing, texture | yes | yes |
| Water, Shader | yes | Water: no; Shader: the game has no such row |
| Object, Terrain, Feedback, window, resolution, gamma, frame limit, HDR, colour blindness, upscaling, made-up pictures, ray tracing | grey, with the reason, where the game has the row | the same |
| Post effects | grey, with its own reason | the game has no such row |
| Fix Sun Position | grey now ("Not built in this program"); works once `Wishes.fixed_sun` is in | the picture menus of this game have no such row |

Not checked: what each level does in the picture (that is in the optimization maps), the window itself, and the worlds of the studio number by
number (compared before, on 40 views).

## 3D view: menus and bars, entry by entry (2026-12-27, 03:50)

Read side by side, nothing clicked. Python: `viewer_menu.py` (View, Light, right click), `viewer_sound.py`, `mesh_viewer.py` (bar under the picture,
keys), `exploded_tool.py`, `exploded_shows.py`, `slice_tool.py`, `ground_control.py`, `anno_asset_browser.py` (More, bar above). Rust: `desk/menus.rs`,
`bars.rs`, `sounds.rs`, `hint.rs`, the keys and `does` in `desk/mod.rs`, `camera.rs`. `desk/views.rs`, `strip.rs`, `zoom.rs` and `look.rs` hold nothing of
these menus (pictures of the start page, small textures, the large picture, colours).

"Hidden" in these tables: Python leaves the entry out; Rust keeps it in its place, in grey. Light has its own table in "Light and graphics panels".

**View** (same order in both)

| Entry, key | Start | When it cannot be used: Python; Rust | Changes: Python; Rust | |
|---|---|---|---|---|
| Reset camera, F | | always there | `reset`; `ResetCamera` | SAME |
| Perspective, 5 | on | always there | `perspective`; `Sees::Perspective` | SAME |
| Detail level: Best, LOD 0.. | Best | hidden with fewer than two levels; grey | `on_lod`; `Level` | SAME |
| Speed: 0.1x 0.25x 0.5x 1x 2x | 1x | hidden without a skeleton that plays; always there | `anim_speed`; `Sees::Pace` | DIFFERS: also for water, smoke and cloth alone **Window chat, 2026-12-27: left as it is by the main chat's decision of today: in Rust the speed also slows water, smoke and cloth, so it is never without use.** **2026-12-28: the speeds of each game stand among them with their names, read from its files (`desk/speeds.rs`): 0.5, 1, 2, 5 in Anno 1800 and 1, 2, 5 in Anno 117.** |
| One frame back, on; Left, Right | | hidden; there, does nothing without a time line | `step_frames`; `Frame` | DIFFERS: not grey |
| Ground grid: Off (G), Quiet, Clear | Quiet, kept for the next start | always there | `ground_grid`; `Sees::Grid` | SAME |
| Building plot, in Ground grid | on, kept | left out without a plot in both | `show_plot`; `Sees::Plot` | SAME |
| Ground height | off | hidden where the ground cannot move; grey | `show_ground`; `HasGround` | SAME |
| Exploded view, E | off | hidden without a mesh; always there | `show_exploded`; `Exploded` | DIFFERS: not grey without a model |
| Exploded view shows: Names and lines, Facts, Dust and weight, Film camera, Parts tree | on, on, on, on, off | hidden without a mesh; always there | five variables; `Sees::Names, Facts, Dust, Filmed, Tree` | SAME |
| Slicing plane and round hole, C | off | hidden without a mesh; always there | `show_slice`; `Slicing` | DIFFERS: not grey without a model |
| Zoom to (.), Hide (H), Show only (/) the selected part | | grey without a chosen part in both | `frame_selected`, `hide_selected`, `isolate_selected`; `Part::Zoom, Hide, Alone` | SAME |
| Show all parts, Alt+H | | grey while nothing is hidden in both | `show_all_parts`; `Part::All` | SAME |
| Inspect: Parts and materials, N | off | always there | `show_outliner`; `Parts` | SAME |
| Inspect: Wireframe, W | off | always there | `wireframe`; `Sees::Wireframe` | SAME |
| Inspect: Light and particle markers, O | off | always there | `show_overlays`; `Sees::Signs` | SAME, with its note over the picture |
| Inspect: Bones | off | hidden without a skeleton; grey | `show_bones`; `Sees::Bones` | SAME, with its note |
| Inspect: Dummies, blockers and lights | off | hidden without an .ifo; grey | `show_ifo`; `Sees::Markers` | SAME, with its note |
| Inspect: Front and back of surfaces | off | always there | `face_orientation`; `Sees::Sides` | SAME, with its note |
| Inspect: Walls seen from inside | on | always there | `back_faces`; `Sees::Inside` | SAME, with its note |
| Inspect: Times over the picture, Trace slow frames, Find what slows it down | off, off | always there | `show_speed`, `trace_frames`, `find_bottleneck`; `Counts`, `Watches`, `FindsLimit` | SAME |
| Save picture (PNG), F12; Copy picture, Ctrl+C | | always there | `save_render`, `on_copy`; `SavePicture`, `CopyPicture` | SAME |

**More** (same order)

| Entry, key | When it is grey: Python; Rust | |
|---|---|---|
| Add to favorites / Remove from favorites, Ctrl+D | without a .cfg; without an object | DIFFERS: a lone .rdm can be starred **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): the line stands only for a .cfg (`desk/menus.rs` `of_cfg(star(now))`). Seen 2026-12-30 in a tour: the line is grey for a lone .rdm.** |
| Previous object, Alt+Left; Next object, Alt+Right | nothing before or after, in both | SAME |
| Compare with another… | without a .cfg; never | DIFFERS |
| Open in Blender | without a model or a saved project; without an object | DIFFERS: also for an object that only has effects |
| Export GLB… | without a .cfg or a model, so never for a .cfg; without an object | DIFFERS: Rust's export has nothing to write for an object with only effects |
| Still picture (Blender) | without Blender, rdm4 or a model; without an object (it then opens the download page) | DIFFERS on purpose |
| What Extract saves | never | SAME |
| Show one model | with fewer than two models, in both | SAME |
| Inspect: Dependencies, Source XML | without a .cfg; without an object | DIFFERS |
| Inspect: Debug report | never; without an object | DIFFERS |
| Inspect: List props inside props too, Details bar | never | SAME |

**Sound** (same order): Play sounds (off), Volume 1 (quietest) to 8 (loudest) at 3 until the game's own suits better, Play once (left out without such lists),
the line that says what goes on. SAME in texts, start values, decibels and the length of that line; on or off and the volume last until the program ends.

**Right click in the picture** (same order): SAME, the name of the part first, then Zoom to it, Hide it, Show only it; Reset camera where no part is; Show all parts
only while something is hidden; Parts and materials; Copy picture; Save picture.

**Bar above the picture**, from the left

| Part | Python | Rust | |
|---|---|---|---|
| Asset list, picture and name of the object | there | there | SAME |
| 3D, 3D (effects) | only where there is a model or an effect | always | DIFFERS: for the text of a lone file it is left out in both **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): no "3D" for a file that has neither a model nor an effect (`desk/bars.rs`). Seen in a tour: impact_brick.cfg keeps it; not seen: a file without both.** |
| Images | only with pictures | always; says so when there are none | DIFFERS on purpose ("Other on purpose, or for the user to decide") |
| Dependencies, Source XML | only while on show | the same | SAME |
| the one model on show | a choice, only while one is shown alone | the same | SAME |
| the object of a lone model, "Single model" | not in this bar | there | ONLY IN RUST |
| Live 3D / Still picture | at the right, only while the still picture is on show | beside the name, as long as there is such a picture | DIFFERS: Rust is better, one can go back to it |
| Info, More, Extract | there | there; "Export images" when only those are saved | SAME |

**Bar under the picture**

| Part | Python | Rust | |
|---|---|---|---|
| Play or pause, Space | only where something plays; comes later with clouds | always | DIFFERS **Window chat, 2026-12-27: written (hand-in two; 403 tests of the app pass, one for this): the button is there only where something plays (`plays_anything` in `desk/mod.rs`: `Model::has_motion`, the open model, the clouds of Anno 1800 in the game's own light, or what Space has stopped). OURS: the window takes the game's own light of Anno 1800 for drifting clouds and does not ask the light. Not seen in a window yet.** |
| time line, time | only with a skeleton that plays | where there is a loop; the time also says the speed when it is not 1x | DIFFERS: more in Rust |
| Animation, State, Ship | left out without a choice | the same | SAME, the same order |
| State: "As a ruin" (W7) | none | last in the list where the game leaves a ruin (95 objects of Anno 1800, 19 of Anno 117), grey elsewhere; an object without states has "Intact" and it. Anno 1800: the building falls down as its exe has it (models without `IgnoreRuinState` and props of containers gone, decals darker), what waits for the ruin's bit comes, its smoke, the sequence `default`, nobody there. Anno 117: the file that the asset names, its smoke, nobody there. `as_ruin.rs`; the exported GLB is the ruin too. NOT FOUND: whether guns leave a ruin of Anno 1800 (they stay), and which sequence Anno 117 starts (protected code) | ONLY IN RUST |
| Arrange… | for a scene | not in the bar; it is in the scene's entries of the list's right click | **MISSING IN RUST** in the bar. Replaced 2026-12-28: it is in the bar of a scene (`compares` in `desk/bars.rs`; pressed by tours `i3_scene`, `c1_card`) |
| Edited / Original, Changes | in that order | the same words, the other way round | DIFFERS: order |
| order of the tools, from the left | Arrange, Edited, Changes, Ground, Explode, Slice, Sound, Light, View, full screen, ? | Slice, Ground, Explode, Changes, Edited, Sound, Light, View, full screen, ? | DIFFERS: order |
| Ground: slider, height, back to 0 | the same | the same | SAME |
| Explode: slider, per cent, direction, Turn, Show, Parts | the same order | the same order | SAME |
| Slice: slider, Flip, what cuts | the same order | the same order | SAME |

**Show** (in the bar): Holograms (8), Assemble (13), Take apart (16), Camera (8) have the same names in the same order, compared by a script except Camera (by reading).
ONLY IN RUST: "Blueprints of the game" (2), "Bombed from an airship" (Anno 1800 alone), "A random show for each object I open".

**Keys of the picture:** 1 3 7 (Ctrl: the other side), 4 6 2 8, 5, + and -, Home and F, Space, Left and Right, H, Alt+H, /, ., N, E, T, C, G, W, R, L, O, PgUp and
PgDn with and without Ctrl, F12, Ctrl+C and Esc do the same. L goes through the four times of the game, then the eight studios, in both.

**What the next object keeps.** Python made a new view: only light, look, V-sync, grid, film camera and sound stayed. In Rust all of it stays (known, "for the
user to decide" in "third check"): so do speed, wireframe, markers, bones, front and back, walls from inside, perspective and the open exploded view. Slicing, pause and
Trace slow frames begin anew in both.

Not checked: nothing was clicked here, and the widths of the controls were not compared.

## 3D view: the small windows, control by control (2026-12-27, 03:55)

Read side by side, nothing clicked; the texts were also compared by a script. "SAME" is about texts, order, start values and what a click does.

**Arrange scene** (`scene_panel.py`; `desk/arrange.rs`)

| Control | Both | |
|---|---|---|
| Object, X (m), Z (m), Turn (°) | eight rows, more scroll; a name over 28 letters is cut, its hint has all of it | SAME |
| X, Z | steps of 1 m, up to 1000; no number: the value before stays | SAME |
| Turn | 0, 90, 180, 270 | SAME |
| × | "Remove ... (Ctrl+Z brings it back)" | SAME |
| Add object…, Line up, Snap to 1 m tiles (on), Close | the same order and hint | SAME |
| line at the bottom | "Shift+drag in the view moves an object too", then "The view follows in a few seconds…"; 0.7 s after the last change | SAME |

**Scene and Compare with another…** (`anno_asset_browser.py`; `desk/scenes.rs`)

| Part | Python | Rust | |
|---|---|---|---|
| the box to choose from | objects only, favorites and recent ones first, the same two foot lines | the same | SAME |
| Undo (50 steps), Save, Load, Clear and their messages | there | the same words | SAME |
| Save proposes a name | no | "scene" in the usual folder | ONLY IN RUST |
| a loaded scene of which nothing is in this game | opens an empty scene | "The scene has no object of ..." | DIFFERS: Rust is better |
| status line of a scene | objects, triangles, and "near the limit" from 80 % of the parts or joints on | only the hint "Shift+drag an asset to move it" | **MISSING IN RUST**; the two limits are those of the Python viewer Mended 2026-12-27 with a test, in the main chat's build since 2026-12-27 (341 tests of the window passed), not looked at in the window yet (`scene_told` in desk/mod.rs). **2026-12-30: no longer so. Rust has no limit of parts or joints that a scene could come near to, so the words were taken out again (`scene_told` in desk/mod.rs).** |

**Dependencies** (`used_files.py`; `desk/used.rs`, `texts.rs`, `inventory.rs`)

| Part | Python | Rust | |
|---|---|---|---|
| table: File, Size, Folder, Archive; groups, what is missing first | a group over 60 files starts shut | the same | SAME |
| Find a file (Ctrl+F), the sum beside it, Full report | there | the same | SAME |
| Ctrl+C | the chosen paths | the same | SAME |
| double click, Enter: a picture | large, Esc leads back | the same | SAME |
| double click, Enter: a model of the object | that model alone, the object stays open (as "Show one model") | opens the .rdm as an object of its own | DIFFERS Mended 2026-12-27 with a test, in the main chat's build since 2026-12-27 (341 tests of the window passed), seen 2026-12-30 in a tour: Enter on heavy_06_part1_lod0.rdm shows it alone, the factory stays open (`model_linked` in desk/mod.rs). |
| double click, Enter: any other file | finds it in the list | opens it | DIFFERS **Window chat, 2026-12-27: left as it is by the main chat's decision of today.** |
| Full report: summary, files, missing ones (40) | there | the same, and how many more | SAME |
| Full report: assets with their GUID | there | "Assets of the game that show these .cfg files" | SAME in content |
| Full report: placed parts | requested and found path, owner, GUID, position, rotation, scale, which of them the file says itself, place in the world, settings of the .prp | file, archive, owner and entry, position, rotation, scale | DIFFERS: less in Rust Mended 2026-12-27 with a test, in the main chat's build since 2026-12-27 (341 tests of the window passed), not looked at in the window yet (desk/inventory.rs). **Window chat, 2026-12-31: seen in a tour on heavy_06: 23 parts, each with file, archive, owner and entry, position, rotation, scale and the path asked for.** |
| Full report: "Package build status", "Package reference outcomes" | there | not there | **MISSING IN RUST** Mended 2026-12-27 with a test, in the main chat's build since 2026-12-27 (341 tests of the window passed), looked at in the window on 2026-12-30 (`w9_left18`, `w9_left117`: "complete" for heavy_06 and pasture_wool; an object with something missing was not looked at) (desk/inventory.rs; Python's numbers of its GLB conversion have nothing to count in Rust). |
| Full report: fallbacks that were not verified, or not used | there | not there: Rust takes no file by its name only | not needed |

**Source XML and other texts** (`text_page.py`, `text_find.py`, `text_preview.py`; `desk/texts.rs`, `script.rs`, `colored.rs`)

| Part | Both | |
|---|---|---|
| line numbers; file names under the mouse open with a click | the same rule, 4 pixels | SAME |
| right click: Open ..., Copy its path, Copy, Copy all of the text | | SAME |
| Find in this text, ‹ ›, "3 of 120", 2000 marked places | | SAME |
| colours of XML, shaders, Lua and Python | | SAME |
| number of lines, at the right | Python says "First n lines" where the text is cut; Rust the size and the lines | DIFFERS, small: Rust says it in the last line of the text **Written 2026-12-27 by the window chat (its hand-in one, 392 tests; seen in a tour on assets.xml: "First 25,420 lines" beside the size).** |

**Info, beside the picture** (`about_panel.py`, `asset_facts*.py`; `desk/about.rs`, `files/src/facts/`)

Width 270, not opened with less than 520 left for the picture, six buildings before "Show n more", a click on a line of the entry copies it: SAME. Lines, in this order:
- Anno 1800: Build cost, Upkeep, Needs, Makes, Fertility, Residents, Provides, Reach, Attractiveness, Modules, Storage, Upgrades to, Recipes, Attack, Hit points, Region, DLC. SAME.
- Anno 117: Build cost, Upkeep, Needs, Makes, Fertility, Residents, Effect, Reach, Modules, Aqueduct water, Storage, Hit points, Region. SAME.
- Both: Gets goods from, Sends goods to; GUID, Template, Asset name, Variation, Same CFG; "Skin of"; "Part of" and "Placed by" for a .cfg that only
  stands in other objects (`cfg_hosts.py`; `facts/hosts.rs`). SAME.
- ONLY IN RUST: what a scene holds, each object a click away.
- A lone .rdm, .prp, picture or sound has no lines of its own here, in either: the panel is about a .cfg.

**Parts and materials, N** (`outliner_panel.py`; `desk/outline.rs`, `titles.rs`)

| Part | Python | Rust | |
|---|---|---|---|
| "12 of 40 parts", Show only, Show all, Search parts, × | there | the same | SAME |
| Part, eye, Triangles; a click on a heading sorts, a second one ends it | there | the same | SAME |
| Gameplay markers with their boxes; the objects of a scene | there | the same | SAME |
| Details: the usual lines | Triangles, Material, Model, Shader, Texture, LOD, Alpha, Double-sided, Cloth | the same | SAME |
| Details, More | also CFG, Source, RDM group, CFG material and every raw field of the material | also Normal, Metal, Night glow, what the vertex colours are, files not in the game | DIFFERS: CFG, Source, RDM group, CFG material and the raw fields are **missing** Mended 2026-12-27 with a test, in the main chat's build since 2026-12-27 (341 tests of the window passed), seen 2026-12-30 in a tour: 66 lines for one part, the raw fields among them (`Row::all` in titles.rs, `Origin.written` in files/src/material.rs). |
| a line of Details | text to mark | a click copies it | DIFFERS **Written 2026-12-27 by the window chat (its hand-in one, 392 tests; seen in a tour): the Details are a field to read and to mark (`Field::Facts`), the wheel moves it.** |
| an object of a scene | materials, triangles | also its place and turn | ONLY IN RUST |

**Card of the open exploded view** (`exploded_card.py`, `clicked_facts.py`, `piece_card.py`; `desk/card.rs`, `piece.rs`): sections Asset, Model, Files, Material, Placement, their lines, what a click
copies, what gives way in a low window, and "The window is too low to open ... here.": SAME.

**Exploded view, slicing, ground, parts tree** (controls: "3D view: menus and bars"). Texts and hints are the same but for these of the exploded view that are nowhere in Rust: "The parts of this model could not
be found. The log says why.", "The parts are still being found. Try again in a moment.", "Still looking for a way in. Try again in a moment.", "The gun is on its way…". The last three belong to
Python's waiting; whether Rust ever has to wait there was not looked at. The first is a fault that the user should hear of. The parts tree has the same keys (arrows, Enter, space, H, Alt+H, /, E, F, T, Esc). **Window chat, 2026-12-27: "The gun is on its way…" is in Rust (`picture.rs`, `comes`). The two waits do not exist in Rust: the pieces and the way in are found while the object is read (`WaysIn::of`), so there is nothing to try again. The first sentence stays out (people chat, mail of 15:17): pieces are missing only where a model has no triangles or its numbers do not fit, and the program says that in its own words.**

**Time line** (`scrub_bar.py`; `clock.rs`, `desk/ring.rs`): how the time is written, the time over the mouse, the end at 0.999, and the keys Left, Right (a second, or a twentieth of a short one), Page Up, Page Down
(a tenth), Home, End: SAME.

**A picture seen large** (`image_view.py`; `desk/zoom.rs`, `images.rs`): wheel, drag, double click, 1:1, Fit, All R G B A (alpha only where it says something), size and per cent, ‹ › and Esc: SAME. Copying
a picture with alpha: Python gives a see-through PNG and a picture on white, for programs that take only that. Rust
gives the same two kinds, but its PNG is on white too: `Zoom::copied` makes every dot solid. DIFFERS. Mended 2026-12-27 with a test, in the main chat's build since 2026-12-27 (341 tests of the window passed), not looked at in the window yet (desk/zoom.rs).

**Over the picture:** no F key switches anything there, in either. "Times over the picture": pictures a second, time for each, card. Python adds its own time and that of each Rust library; Rust says "program" for all.
DIFFERS on purpose.

Not checked: nothing was clicked; the file kinds offered by the windows for Save and Load; the text of the reports "Trace slow frames" and "Find what slows it down" (section "The reports of the checks").

## The shows: menu and controls, entry by entry (2026-12-27, 04:05)

Read side by side, nothing clicked. Python: `exploded_shows.py`, `exploded_tool.py`, `film_camera.py`, `mesh_viewer.py` (`_key`), `hologram.py`, `assembly.py`, `disassembly.py`, `film_shots.py`. Rust: `desk/menus.rs`
(`shows`), `desk/bars.rs`, `desk/mod.rs`, `picture.rs` (`plays`, `films`, `opens`, `skips`), `show.rs`, `surprise.rs`, `effects/src`. The names were taken out of the sources of both by a script.

**The button "Show ▾"** stands in the bar of the exploded view in both, so only while that is open (E); no key opens it in either. Hint: SAME but for "Esc skips it.", ONLY IN RUST.

**The entries.** None has a key, none is ever grey, in both. They stand in this order in each group.

| Entry | Python | Rust | |
|---|---|---|---|
| Blueprints of the game: Planned, then built; Upgraded | none | `planned.rs` | ONLY IN RUST |
| Holograms (8): Hologram build-up, Blueprint from side to side, Glass cubes, Energy shield from the middle, Falling code from the top down, Faulty signal, Forged from glowing metal, Beamed in as golden dust | `play_hologram` | `appears` | SAME names and order |
| Assemble 1 to 13: From the middle outwards, From the outside in, Floor by floor from the sky, Raining down (tumbling), Growing out of the ground, Wave from one end to the other, Whirlwind, Orbit (docking one by one), Magnet (floating pieces snap in), Rebuilt from its ruin, Folding up like a pop-up card, Clockwork (screwed out of the ground), Explosion running backwards | `fly` | `plays` | SAME names and order |
| Assemble 14, 15: Out of an explosion, Blast after blast | none | `plays` | ONLY IN RUST |
| Take apart 1 to 16: Blown up, Blown up in slow motion, Shaken down by an earthquake, Lifted and slammed by gravity, Collapsing into a heap, Felled like a tree, Torn away by a storm, Carried off by a whirlwind, Losing its weight then crashing down, Into a black hole, Swallowed by the ground, Lifted off piece by piece, Blown up bullet time (once around it, flown through, under fire), Shelled from far away | `fly` | `plays` | SAME names and order |
| Take apart 17: Bombed from an airship | none | hidden for Anno 117, which has no airships | ONLY IN RUST |
| Camera (8): Into it and through it, Once around it (low), Up from the street to the roof, Slowly closer (from below), From high above down to the street, Away from close by, Straight from the front, Past it (sideways) | `film` | `films` | SAME names and order |
| Film camera in the effects | on; while the program runs | on; while the program runs | SAME: switched off during a show, the camera goes home in both; not kept for the next start in either |
| A random show for each object I open | none | on, kept (`show at opening`); also under View; a pile without repeats out of all holograms, blueprints and shows | ONLY IN RUST |

**What happens around a show**

| What | Python | Rust | |
|---|---|---|---|
| Esc during a show, exploded view open | one step back out of a part, or lets go of what was clicked; the show goes on | the same: **but the hint promises "Esc skips it"** | FAULT IN RUST, mended 2026-12-27 (`Scene::opens`: `Opens::Back` skips the show when nothing is open alone and nothing is clicked) |
| Esc during a show, exploded view closed (the random one) | none plays then | ends it, the model stands there whole | ONLY IN RUST |
| Space, the pause | what moves by itself stands, the pieces fly on | the same | SAME |
| Speed of the animation (the bar below) | that of people and machines, not of the show | the same | SAME |
| Slow motion inside a show | also slows people, smoke, flags and sounds | the same (`runs`) | SAME |
| Mouse drag, wheel or key for the view during a show | the camera is the user's at once, the show goes on | the same (`taken`) | SAME |
| The slider, a direction, a floor during a show | opens the model from where the pieces are | the same | SAME |
| Another show during a show | begins at once in place of the first | the same | SAME |
| E, the exploded view closed during a show | a hologram ends, an assembly or taking apart flies to its end | every show ends at once | DIFFERS **Window chat, 2026-12-27: mended by the people chat (its package five, in v0.0.13; read in `picture.rs` `opens`: "Shut during a show, that plays to its end with its film: only a hologram ends"). A tour of the window chat looks at it.** |
| The exploded view is open and pulled apart when a show is chosen | closes first | the same | SAME |
| The turntable | stops for a shot of Camera, goes on in the effects | the same | SAME |
| Sound | the building's sounds fall as pieces fade | the same (`heard.rs`); sounds of the shots, bombs and rocks themselves wait in the people chat's second package | SAME |
| What the bar shows during a show | nothing of its own | nothing of its own | SAME |
| Name of the show that plays | nowhere | "Show: ..." for the random one | ONLY IN RUST |
| What stays after it | the model whole, camera back where the user had it | the same | SAME |

**Messages**

| Text | Python | Rust | |
|---|---|---|---|
| "This building is not open from above: there is no way in." | Into it and through it | the same | SAME |
| "The parts are still being found. Try again in a moment." | the pieces are found after the opening | not needed: they are there with the first picture | gone on purpose |
| "Still looking for a way in. Try again in a moment." | while it looks | not needed: the way in is looked for at opening (`WaysIn::of`) | gone on purpose |
| "The gun is on its way…" | while the gun is still read; the picture goes on | none: a show with shots, chosen right after opening, holds the picture until the gun is read (`Battery::weapons`) | DIFFERS, mended 2026-12-27 (`Scene::asks_for`: the text for gun, airship and volcano; the show begins by itself) |

Not checked: nothing was clicked, and how long the picture was held for the gun was not measured. That the 37 shared shows look the same was compared earlier by numbers (`show-effects-polish.md`), not here. The
section "3D view: menus and bars" says "Assemble (13)" and "Take apart (16)": those are the shared ones; the running lists have 15, and 17 (Anno 117: 16).

## Files that are no models: the previews, control by control (2026-12-27, 04:00)

Read side by side, nothing clicked. File counts are those that the installed games see (`anno_research files`).

**Which page a file gets** (`_preview_selected_row`, `_load_binary`; `desk/mod.rs` `shows`, `texts.rs` `source`)
- Pictures, .wem, texts by ending, and whatever reads like a text: SAME. `.webp` is a picture in Python only, `.psd` in Rust only (one .webp in 1800, in its
  Python library): nothing to do. No TGA is shipped: the 779 names in the archives of 117 only mark deleted files.
- Binary tag files (.a7tinfo: 93 in 1800, 51 in 117; gamedata.data; some .prp): Rust shows their tree. Python shows bytes, and a .prp only with the program
  FileDBReader. ONLY IN RUST.
- .a7m, .a7t, fonts, videos (.bk2), sound banks (.bnk), .exr, .hdr: no preview in either, no island picture either. SAME, but for the page that says so:
  Python has "No preview for .x files", the size and a button "Show its bytes"; Rust writes the same words and the bytes at once. DIFFERS, one click less.

**A picture** (`image_view.py`; `desk/zoom.rs`, `images.rs`)
- All, R, G, B, A (A only when it says something), Fit, 1:1, wheel (1.25 a step, up to 32 times), drag, double click, ‹ ›, "3 of 28", the arrow keys, Esc and
  Backspace, "2048 × 2048 · 50 %", at most 4096 dots a side, the background, sharp squares from 2 times on: SAME.
- One chosen in the list whose name has a lod: Python shows the finest one that is shipped and says "showing x_lod0…"; Rust shows the one that was chosen. DIFFERS. **Window chat, 2026-12-27: left as it is by the main chat's decision of today: Rust shows the file that was chosen.**
- One that cannot be read: Python "No preview" and the reason; Rust "No picture of x could be read." without a reason. DIFFERS.
- Mip levels are not shown in either. Copying one with alpha: see "3D view: the small windows".

**W4 controls 41–80, Images and exit navigation, 2027-01-02**

Shows (Codex desktop, Astra, Extra High), delegated by Main. Compared source at
`1c8cf7af` after the first 40 controls ending at the Extract button. These rows
qualify the 2026-12-27 summaries for pictures and stills. Each verdict compares
the named code paths only. Close means the stated behavior agrees in source.
Neither UI ran for this comparison. Live checks and pixel comparisons remain open.

Python under `app/` uses B for `anno_asset_browser.py`, P for `picture_grid.py`
and I for `image_view.py`. Rust under `rust/app/src/desk/` uses M for `mod.rs`,
G for `images.rs`, Z for `zoom.rs` and R for `ring.rs`. Numbers denote source lines.

| W4 | Control | Source comparison | Verdict and remaining check |
|---|---|---|---|
| 41 | Images for a CFG | B6065 opens the bundle gallery. M4602 and M2415 request the active CFG through G follows. | Close. Cold read timing open. |
| 42 | Order by surface | B1715 and G sorted put color first within a surface. Python uses formatted names, Rust strips suffixes. | Partial. Compare twins. |
| 43 | Show kind menu | B6705 and G choice require more than eight images and at least two roles for an object. | Close. Check narrow bar. |
| 44 | All images | P22–32 and G shown, label fall back to All if the saved role is absent. | Close. Switch assets live. |
| 45 | Filter by map type | B6722 updates the role and clears the prior card. G chooses leaves the enlargement and resets scroll. | Close. Check retained focus. |
| 46 | Tab into cards | P49–62 makes the first card a tab stop. R goes_on treats all cards as one stop and remembers the last. | Close. Reverse Tab live. |
| 47 | Left on grid | P35 and G moved subtract one, clamping at the first item. | Close. Check row wrap. |
| 48 | Right on grid | P35 and G moved advance one, stopping on the final item. | Close. Check filtered list. |
| 49 | Up on grid | P35 and G moved subtract the column count when possible. | Close. Check resize. |
| 50 | Down on grid | P35 and G moved take the last card if the next row is too short. | Close. Check partial row. |
| 51 | Home on grid | P35 and G moved target the first card of the current row. | Close. Check after scrolling. |
| 52 | End on grid | P35 and G moved cap the row end at the last item. | Close. Check after filtering. |
| 53 | Enter on card | P60 and M5404 open the focused item. Rust uses Does::Image directly. | Close. Check clipped cards. |
| 54 | Space on card | P61 and M5404 open the card before normal playback shortcuts. | Close. Check paused 3D state. |
| 55 | Open large texture | B6752–6782 passes the exact path without LOD substitution. G opens requests the card file at WHOLE. | Close. Test duplicate names. |
| 56 | Previous image button | I63–69 uses B6741. G lay_foot and lay_alone wrap to the last visible card. | Close. Check filtered first. |
| 57 | Next image button | I63–69 and G lay_alone wrap to the first visible card. | Close. Check filtered last. |
| 58 | Left and Right enlarged | I68 binds the canvas. M1387 calls G beside for a visible image outside text entry. | Close. Check rapid repeats. |
| 59 | Position indicator | B6741 and G lay_alone count from one in filtered order and omit neighbors for a singleton. | Close. Pending reads open. |
| 60 | Find in asset list | B6773 calls _find_in_list. G lay_alone and M4708 use the current whole path unless opened from a part. | Partial. Check missing rows. |
| 61 | Fit | I18 and I136, Z fitted and Act::Fit use the smaller dimension ratio with a 4× ceiling. | Close. Resize live. |
| 62 | 1:1 | I151 and Z Act::One use source width divided by decoded width and zoom around the center. | Close. Verify reduced files. |
| 63 | Zoom in | I157 uses 1.25 per positive event. Z turns_wheel raises 1.25 to the notch count. | Differs. High-resolution wheel open. |
| 64 | Zoom out | I132 and Z zooms floor magnification at the lesser of Fit and 1. Both cap zoom at 32×. | Close. Check tiny images. |
| 65 | Pan | I167–174 and Z takes, drags store cursor offset. I31 and Z kept center small images and clamp large ones. | Close. Lost capture open. |
| 66 | Double-click image | I102 and M5715 issue Fit on the large picture. | Close. Test after a drag. |
| 67 | All channels | I113 and Z seen combine colors with the background unless alpha holds data. B1363 and G is_data classify by role. | Close. Pixel equality open. |
| 68 | R, G, B | I113 extracts the selected band. Z CHANNELS and seen select indices 0, 1, 2 and repeat each value as gray. | Close. Compare each band. |
| 69 | Alpha button | I38 and Z channels offer A only if some alpha differs from 255. | Close. Decoding differences open. |
| 70 | Channel after navigation | B14860 creates I104 on All. G hears calls Z another, which keeps the previous channel even when A disappears. | Differs. Test opaque target and copy. |
| 71 | Copy image | I128 and Z copied preserve alpha for ordinary All, flatten data maps and copy a single channel as opaque gray. | Close. Clipboard untested. |
| 72 | Dimensions and zoom | I206–207 and Z stands show source dimensions and scale percent by decoded width divided by source width. | Close. Check rounded values. |
| 73 | Esc from large image | I89 dismisses a tooltip before B6497. M1227 and M1366 also prioritize hints, then route to grid, table or model. | Partial. Full screen takes priority in Rust. |
| 74 | Backspace from large image | I94 shares the Esc callback. M1366 requires an enlarged item and bypasses the Esc-only hint check. | Differs. Test with hint visible. |
| 75 | Focus after return | B14771 centers the prior card if present. M1381 and G sees scroll just enough to reveal it. | Differs. Check off-screen rows. |
| 76 | Esc from gallery | Python global anno_rda_gui.py escape handles hints, full screen or Stop. R consumes_escape lets image focus pass Esc to M1366 for 3D. | Differs. Replay second Esc. |
| 77 | Alt+Left and Alt+Right over pictures | I69 and P62 let Alt pass to B3071. M1283 routes to Trails::goes in trail.rs before plain arrows. | Close. Check source replacement. |
| 78 | Blender render button | B5837 gates Still picture on render mode and tools. bars.rs:238–251 and M2334 offer a cached render for this asset. | Differs. Availability without cache open. |
| 79 | Inspect Blender render | B15152 fits a label. M1898 and G decode_still use the large image viewer with channels and zoom. | Differs. No Blender or color check. |
| 80 | Return to 3D | B5878 switches to orbit. bars.rs:241 and M4681 dismiss the overlay with Does::Model. Active 3D instead resets the camera. | Differs. Check pose and playback. |

**Later Rust checks for rows 55, 58, 70 and 76.** Main (Codex desktop,
GPT-6 family, effort unknown, user label Astra Extra High), 2027-01-02.
Opening a texture, stepping right and pressing Esc twice returned to 3D
in both games. The earlier build stayed in the gallery after the second
Esc. In row 70, `b399b242` now restores All when A is unavailable and
retains channels that are still available. See [image navigation tests](../fixes/app-and-tools.md#returning-from-a-texture-to-the-model).
These checks do not complete the two comparisons with Python.

**A sound** (`sound_view.py`; `desk/listen.rs`)
- Play and Pause, the line to click and drag in, position and length, from the start again after the end, "German · Mono · 48 kHz · Vorbis", "No sound output",
  full volume, no loop and no volume control: SAME.
- Space: Python's page has the keyboard at the Play button, so Space plays. In Rust Space is `Does::Play`, the pause of the 3D view: the sound does not play, and
  the next object can open standing still. DIFFERS, a fault. Mended 2026-12-27, in the main chat's copy, tested by 983 tests (eight parts of the program together), seen in the window on 2026-12-29 (`w6_mended18`): Space plays the sound.
- One that cannot be read: Python offers its bytes; Rust says "It cannot be played:" and the reason. DIFFERS, Rust says more.

**A text** (`text_preview.py`, `text_page.py`, `text_find.py`; `desk/readable.rs`, `texts.rs`, `rich.rs`)
- Binary fields as size and hex, those of a .fc as numbers, stepping in, a tab of two spaces, UTF-8 or the letters of Windows, line numbers, links, search: SAME.
- Both stop after 1,500,000 bytes. Python's last line also tells how large the file is, and the line below "first 1,500,000 bytes"; Rust "only its beginning". DIFFERS.
- Old Windows texts: dashes and curly quotes (bytes 80 to 9F) become invisible signs in Rust, `decoded` takes them as Latin-1. DIFFERS, small.
- One that cannot be read: "No text preview" and the reason; "This file cannot be read:" and the reason. The same in other words. **Window chat, 2026-12-27: left as it is by the main chat's decision of today.**

**Live 3D and Still picture** (`_start_cfg_package_preview`; `images.rs` `shows_still`)
- Both buttons and their hints: SAME. The finished picture: Python fits it into the page; Rust shows it as a large picture with zoom and channels. Rust better.

Not checked: how the pages look, the texts while Blender draws, and whether every picture is decoded alike.

## Extract page, control by control (2026-12-27)

By reading only; nothing was clicked, Python was not run. Python: `_build_extract_tab`, `_lay_out_extract`, `_build_extract_args`,
`_sync_option_states` in `app/anno_rda_gui.py`. Rust: `desk/extract_page.rs`, `extract.rs`, `command.rs`, `fields.rs`, as in the project at
03:36. "P" is Python, "R" Rust; one value stands for both. A start value is that of the first start; later both take what was kept.

| Control, Python name | Rust name | Start value | Grey when | Word of the command line | Result |
|---|---|---|---|---|---|
| Save to (field) | the same | the user's folder, then `AnnoRDA\1800` or `\117` | never | P `--out <folder>`; R the second word behind `--extract` | SAME |
| Browse… | the same | – | never | – | SAME; R begins in the folder that is set |
| Open | the same | – | never; without the folder both say so in the bar | – | SAME |
| Everything | the same | chosen | never | none | SAME |
| Only what patches changed | the same | – | never | P `--changed-only`; R `--changed` | SAME |
| Everything for Blender | the same | – | never | `--profile blender` | SAME |
| My own selection | the same | – | never | those of its card | SAME |
| The line below each of the four | the same words | shown; away with "My own selection" and "More options" together | – | – | DIFFERS 1 |
| Existing files | the same three | always (overwrite) | never | P `--overwrite never`, `newer`; R `--keep`, `--newer` | SAME |
| Convert textures | the same five | keep .dds | never | P `--convert-to <kind>`, and `--texconv` when set; R `--convert <kind>` | SAME |
| Alpha | the same three | none | nothing is converted | P `--convert-alpha`, not for none; R `--alpha`, for none too | SAME |
| Open the folder when done | the same | on | never | in neither line | SAME |
| Trial run (only count, save nothing) | the same | off | never | P `--dry-run`; R `--trial` | SAME |
| Verify extracted files | the same | off | trial run, or "Only what patches changed" | P `--verify-after`; R `--verify` | SAME; with "Only patch changes" neither compares, and both say so |
| Unpack .a7m islands (FileDBReader) | Unpack .a7m islands; Islands also as XML for Blender (large) | off, off | never; the second while the first is off | P `--unpack-a7m --filedb-reader`; R `--islands`, `--islands-xml` | DIFFERS on purpose: R needs no FileDBReader and asks for the XML by itself, as it takes several times the room of the map (2026-12-29) |
| Delete .dds after converting | the same | off | nothing is converted, or trial run | `--delete-dds` | SAME |
| List every file in the log | the same | off | never | P none (`--progress-files` is taken out of the line); R `--list` | DIFFERS on purpose: R lists in a trial run too, P does not |
| Profile | the same 14 and (none), the same notes | (none) | never | `--profile <name>` | SAME; folders, types and texts of all 14 compared by a script: no difference |
| The text below Profile | the same words | "Pick a ready-made profile, …" | – | – | DIFFERS 2 **Written 2026-12-27 by the window chat (its hand-in one, 392 tests): always shown, see 2.** |
| Add | the same | – | – | – | DIFFERS 3 |
| + graphics, + config, + shared (117), + interface | the same folders | – | never | as Folders | SAME |
| Folders (several lines) | the same | empty, kept for each game | never | P `--include`; R `--folder`, one for each line | DIFFERS 4 |
| Leave out (several lines) | the same | empty, kept for each game | never | P `--exclude`; R `--without`, one for each line | DIFFERS 4 |
| File types, grey example dds,cfg,rdm | the same | empty, one for both games | never | P `--ext a,b`; R `--type a --type b` | SAME |
| Leave out (types) | the same | empty, one for both games | never | P `--skip-ext`; R `--without-type` | SAME |
| Archives, grey example zz_patchfiles* | the same; the main chat's copy names one of the chosen game | empty, kept for each game | never | P `--archives`; R `--archive` | SAME |
| Only patch changes | the same | off | never | P `--changed-only`; R `--changed` | SAME |
| Clear | the same | – | never | – | SAME: the profile, all five fields and the switch |
| The command line | the same place | what is set, goes along while one writes | read only | P `python … extract --game … --game-dir …`; R `anno_asset_browser.exe --extract <game> <to>` | DIFFERS 5 |
| Copy command | the same | – | never | – | SAME |
| Start extraction / Start trial run | the same | – | a job runs | – | SAME |
| More options… / Fewer options | the same | shut, kept | never | – | SAME |
| "Set: …" beside it | the same words and order | empty | – | – | SAME |
| Profile sizes | the same | only with More options | a job runs | P `profiles --estimate`; R `--ask profiles` | SAME; R has a tooltip |
| Folder sizes | the same | only with More options | a job runs | P `sizes --depth 2 --top 30`; R `--ask sizes`, the same numbers | SAME; R has a tooltip |

**Order:** the same from left to right and from top to bottom, also where the card "More options" goes: right of the choices, or below them
beside "My own selection".

**What differs and is not on purpose**

1. A line that is too long for the card: Python breaks it, Rust cuts it off (`letters.cut` in `extract`). **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): the line is broken into as many lines as it needs (`desk/extract_page.rs`). Seen in a tour of the Extract page.**
2. When the window is low, Rust leaves the text below Profile out (`says.clear()` in `selection`); Python always shows it. **Written 2026-12-27 by the window chat (its hand-in one, 392 tests): `says.clear()` is gone, the text is always there. Seen on 2026-12-30 in the lowest window there is, 1598 x 964 inside (`w9_left18`): the text is there and all controls fit.**
3. Without a game Python shows no "Add"; Rust shows the word alone, without buttons.
4. A long line in the two boxes: Python keeps it on one line, Rust breaks it (`fields.rs`, LINES without ES_AUTOHSCROLL). What is extracted is
   the same.
5. In Python one can mark a part of the command line and move along in it; in Rust it is a drawn text, and one can only copy the whole.
6. No control: `before.rs` takes the settings of the Python program over, but not "Convert textures", "Alpha", "Delete .dds after converting",
   "Unpack .a7m islands" and whether More options is open. In the file: `convert`, `alpha`, `delete_dds`, `unpack_a7m` in `extract`, and
   `extract_more_options` beside it.

MISSING IN RUST: no control. ONLY IN RUST: no control.

## Tools and Output pages, control by control (2026-12-27)

By reading only; nothing was clicked, Python was not run. Python: `_build_tools_tab`, `_build_output_tab`, `start`, `_drain`, `_finished`,
`stop` in `app/anno_rda_gui.py`, `job_bar.py`, `status_line.py`, `plain_error.py`. Rust: `desk/pages.rs`, `checks.rs`, `asked.rs`, `patched.rs`,
`blender.rs`, `caches.rs`, `health.rs`, `extract_page.rs` (`output`), `extract.rs`, `job.rs`, `fields.rs`, `status.rs`, as in the project at 03:42.
"P" is Python, "R" Rust; one value stands for both. "Job": grey while a job runs. What the reports of the checks say line by line was not
compared here. The numbers behind DIFFERS are those of the list after the tables of this section.

**Tools**

| Control | Start value | Grey when | What a click starts | Result |
|---|---|---|---|---|
| Blender, rdm4, texconv, FileDBReader: text, Ready / Missing / Optional, the path as tooltip | what is found | – | – | SAME |
| Locate… (four) | – | never | P `_locate_tool`; R `locates` | SAME; P offers also "All files" as a kind, R begins in the folder of the one that was found **Written 2026-12-27 by the window chat (its hand-in one, 392 tests): the box lists the wanted program first (blender.exe, rdm4*.exe, texconv.exe, FileDBReader.exe), then Executable and All files.** |
| Line of the add-on | how it stands | – | – | SAME in 6 of 7 texts; P's "The add-on setup is missing" cannot come in R |
| Set up add-on | – | Job | P `setup_blender_addon`, R `sets_up_addon`; the same question first | DIFFERS 6 |
| Look again | – | never | P `refresh_tool_status`, R `looks_for_programs` | SAME; R has a tooltip |
| Launch Blender | – | Job | P `launch_blender_empty`, R `launches_blender` | DIFFERS 6 |
| The game's own files: Check (F7) | – | Job | P `check --deep 3`, R `--ask check 3`; without the switch no samples | SAME |
| Files that patches replaced: Report… (F8) | – | Job | P `overwrites`, R `reports_patched`; both ask where first, same name of the file | SAME |
| An extracted folder: Check… | – | Job | P `verify_extraction`, R `checks_folder` | SAME |
| Two extracted folders: Compare… | – | Job | P `compare_folders`, R `compares_folders`; the newer first | SAME |
| Check for missing Blender files… (More tools) | – | Job | P `check_blender`, R `checks_names` | SAME |
| Audit descriptor chains (More tools) | – | Job | P `check --chain`, R `--ask budget` | SAME |
| Write checksums… (More tools) | – | Job | P `hash_folder`, R `writes_sums`, not into the folder of the game | SAME |
| Verify checksums… (More tools) | – | Job | P `check_hash_folder`, R `verifies_sums`; asks for the file when it is not there | SAME |
| Also read sample files when checking the game files (More tools) | on, not kept | never | – | SAME |
| Test the app: Test | – | never | P `run_system_health_check`, R `tests_itself`; the answer on Output, below what stands there | SAME; own words for the title and the line at the top |
| Report for a bug: Write | – | never | P `write_diagnostics`, R `writes_report` | DIFFERS 4 |
| Open debug log, Open last asset trace, Open reports folder, Open cache folder (More tools) | – | never | the same file or folder | SAME; three tooltips have other words, on purpose |
| Clear caches (More tools) | – | never | P `clear_browser_cache`, R `clears_caches`; both say "Cleared … cache files (…)." | SAME |
| Load order, Profiles, Folder sizes, Compare with index (More tools) | – | Job | P `order`, `profiles`, `sizes`, `diff`; R `--ask order`, `profiles`, `sizes`, `index` | DIFFERS 1 for the last three |
| Find a file (field; Enter) | institution_01 | never | as Find | SAME |
| Find | – | Job | P `find … --limit 30 --layers`, R `finds_file` | DIFFERS 1 |
| Show in Assets | – | never | P `find_in_browser`, R `Task::InAssets` | SAME; without a game P asks for its folder, R opens the page |
| Show layers of (field; Enter) | the path of assets.xml of the game | never | as Show | SAME; a path from Presets goes along when the game is changed |
| Show | – | Job | P `stat`, R `shows_layers` | DIFFERS 1 |
| Presets: assets.xml, templates.xml, texts_english.xml | – | never | the path into the field | SAME, the same six paths |
| More tools… / Fewer tools | shut, kept | never | – | DIFFERS 5 |

**Order on Tools:** the same. Left "Blender and converters", below it "Look inside the archives"; right "Check files", below it "If something goes
wrong"; at the foot the line and More tools…. One thing is elsewhere: "Also read sample files…" is the last line inside the card "Check files" in P;
in R it stands under "If something goes wrong", outside of any card (DIFFERS 7).

**Output**

| Control or text | Start value | What it does | Result |
|---|---|---|---|
| Messages / Files | Messages | shows one of the two; a job chooses Files only when every file is to be listed | SAME; in a trial run R stays on Messages |
| Clear | – | empties both, the last command line, the line at the foot and the message at the top | SAME |
| Save… | – | P `save_log`, R `saves_log`: "Save log as", in `reports`, extract-1800.log or extract-117.log; empty: "The log is empty" | ONLY IN R: with Files open it saves the files; P always saves the messages |
| Wrap lines | off, not kept | breaks long lines in both | SAME; in R the text goes to its first line then |
| Find, field and Next, Enter | empty | the next place, from the start again after the last; the same two messages | SAME; Ctrl+F in both. ONLY IN R: F3, but see DIFFERS 3 |
| First line of a job | – | `$` and its command line, soft colour | SAME |
| Coloured lines | – | red: error, exception; warning colour: warning, warn | SAME; P also red for a Python traceback |
| Going along | – | each new line is to be seen | SAME while it runs; at the end R shows the first line when nothing was told before, P the last: on purpose |
| List of files | empty | archive, write or plan, size, path; the last 3,000 | SAME |
| Line at the foot | "Extractions and checks write here." | the end of the last job | DIFFERS 8 |
| Title of the window | – | "… — name of the job" while it runs | SAME |

**The progress line and the bar of Windows**

| Text or control | Result |
|---|---|
| Name of the job, first letter large, and "…" | SAME; P counts the seconds behind it: DIFFERS 2 |
| "Extract Bakery · 13 of 18 files · 72 % · 5 s left" | SAME for an extraction. ONLY IN R: checks show how far they are too |
| A piece that goes to and fro while the amount is not known | SAME |
| Stop, and Details for a job that writes files | SAME, also their order; "Stopping: …" SAME; what Stop does: DIFFERS 1 |
| Esc | SAME: a hint first, then full screen, then the job; not while a text field has the keys. R lets go of a chosen piece of the model before |
| End: "Done: ", "Stopped: ", "Ended with problems: ", "… did not finish: why", then files, size, seconds | SAME |
| Open folder, Details, × after an extraction; none after a job that is on Output already | SAME |
| "Log saved: name in folder", Show in folder, × ; "The file is no longer there" | SAME |
| The folder opens by itself when the switch is on and all went well | SAME |
| Bar of Windows: runs, how far, red after a failure nobody saw; the window calls after more than 10 s | SAME |
| Closing while a job runs: "A job is still running", Keep it running, Stop it and close | SAME |

**The message at the top while a job runs and after it:** empty when it begins; a second one says "A job is running; press Stop (Esc) first" in both;
goes after 8 seconds, stays while something is read; the same words mark a problem; errors of Windows have the same six plain sentences. SAME.

**What differs and is not on purpose**

1. Stop does nothing for five jobs: Profiles, Folder sizes, Compare with index, Find, Show. `counts` in `extract.rs`, `finds_file` and `shows_layers`
   in `checks.rs` and `beside` in `patched.rs` never look at `works`. The line says "Stopping: …" until the job is through, and then "Done: …" with
   the whole answer. Python ends the job at once and says "Stopped: …".
2. While the amount is not known Python counts: "Load order… 3 s". Rust shows only "Load order…" (`goes` in `job.rs` writes the text only with an amount).
3. F3 on Output works only while no field has the keys: after a click into the messages or into Find it does nothing (`mod.rs`: an entry gives all keys
   but Enter back). Python has no F3 there. **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): F3 finds the next one also while Find or the messages have the keys (`desk/mod.rs`, before the keys of a field are given back). Seen 2026-12-30 in a tour: Enter in Find goes to line 6 of the messages, F3 to line 27.**
4. Report for a bug: Python writes "report: path" into the messages and shows "Report saved: …" with Show in folder. Rust says the path only at the
   top right, for 8 seconds, and has no button. `saved("Report saved", …)` is there already and does it.
5. `before.rs` does not take over whether More tools is open (`show_expert_tools` in gui.json; here "more tools") nor List every file in the log
   (`stream_files`; "list every file").
6. Set up add-on and Launch Blender: Rust goes to Output and shows them as a job; Python stays on Tools and says "Checking the Anno add-on before
   opening Blender…" and "Blender launched with the Anno add-on ready." at the top. Stop does nothing for them (`sets_up` gets no `stop`); in Python
   they had no Stop.
7. "Also read sample files…" is outside of its card.
8. The line at the foot is empty in Python while a job runs; Rust says "Extractions and checks write here." then.

MISSING IN RUST: no control; one text, the seconds (2). ONLY IN RUST: F3, Save… for the list of files, the progress of the checks.

## The reports of the checks, line by line (2026-12-27)

By reading only; no check was run, so no two outputs were laid beside each other. Python: `cmd_order`, `cmd_check`, `run_verify`, `_verify_against`,
`cmd_diff`, `cmd_profiles`, `cmd_find`, `cmd_stat`, `cmd_blendercheck`, `cmd_hash`, `_hash_check`, `cmd_overwrites`, `cmd_sizes` in
`app/anno_rda_extract.py`, with the words that the buttons of the Tools page give them; `package_debug.py`, `anim_debug.py`; `system_health_check` and
`report` in `debug_tools.py`. Rust: `desk/report.rs`, `asked.rs`, `patched.rs`, `missing.rs`, `motions.rs`, `health.rs`, as in the project at 03:45.

**For all of them:** sizes have the same form (B, KiB, MiB, GiB, TiB; one digit behind the point), counts the same marks (1,234), tables the same rule
of dashes and columns. Both show 20 files of a kind (Find: 30). Python says "missing (first 20):", Rust "1,234 files are missing:" and at the end
"… 1,214 more". An archive that cannot be read: Python "warning: name: why" before the table, Rust "name: why" below it.

| Report | The same lines | Other words or numbers | Missing in Rust | Only in Rust |
|---|---|---|---|---|
| Load order | name of the game, install, table #, archive, size, blocks, entries, deleted, the sum | the sum begins with the entries and ends with the size; behind the name of the game no short name; blocks with marks | the line "order" with the place of the index file; the columns "listed" and "ver" | the bytes that belong to nothing |
| The game's own files | table archive, blocks, entries, deleted, sample, result; "all archives read cleanly and every sampled member matched"; "N archive(s) need attention"; the sum | "N anomalies" is "N bytes belong to nothing" | "checking N archive(s) for …"; column "ver" | which sample was wrong, by its name **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): the first line "checking N archive(s) for <game>" (`desk/asked.rs`) and "N blocks" in the sum (`totals` in `desk/report.rs`). The column "ver" is left out on purpose: Rust reads one version of the archives only. Seen in the window, 2026-12-28 (`t2_reports`: 38 archives of Anno 1800; `t3_tools117`: 44 of Anno 117).** |
| Audit descriptor chains | table archive, blocks, entries, data, dirs, delta, result; "N/N descriptor chains close (…)" | a wrong one is "FAIL" (P "delta"); delta without marks; with a fault still "36/38 descriptor chains close" (P "2 archive(s) failed the chain audit") | column "ver"; "N blocks, N entries" | – |
| Compare with index | every line | – | – | – |
| Profiles | title, table name, files, size, what | – | "use --profile blender for the add-on; …" (words for a terminal) | – |
| Folder sizes | every line | "(--top 0 for all)" behind "more folders" is gone | – | – |
| Find | "N match(es) for '…'", "showing the first 30", each file with "final" and its archives, "deleted", "tombstone" | nothing found: "a shorter part or a pattern" (P "a shorter substring or a glob") | "[everything]" behind the title | – **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): "[everything]" stands behind the title (`desk/report.rs`). Seen in the window, 2026-12-28 (`t2_reports`, `t3_tools117`, `t5_find`; also with nothing found).** |
| Show (layers) | the name, #, archive, state, offset, stored, size, date; "final: … from …", "final: deleted by …" | last column "made (UTC)", P "mtime"; the name as the archive writes it, P as it was typed; not there: "is not in any of the archives" (P with their number) | – | the rule of dashes |
| An extracted folder | – | all, see 3 | – (mended, 3 and 4) | files with the same size and other contents |
| Two extracted folders | "compare …", "     vs …" | "new 1   gone 2   changed 3   the same 4" (P "only here 1   only there 2   differing 3") | – (mended, 3 and 4) | how many are the same; other contents at the same size |
| Missing Blender files | "references", as "names of files", by kind; .ifo and .fc beside them; "… (from …)" | all words | names that the game does not ship are no fault in either; P explains them "(dev/dummy/source-only names; …)" | how many are missing is told in two groups also when both occur; P leaves the second out then **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): "names are absent from the shipped game too (dev, dummy or source-only names; …)" (`desk/report.rs`). Not looked at in the window.** |
| Write checksums | "hashed N files  size", the place of the list | – | – | "stopped; no list was written" |
| Verify checksums | – | "N files are as listed", then the kinds (P one line: listed, missing, extra, changed, unreadable; then a line for each file) | – (mended, 3 and 5) | how many are as listed |
| Files that patches replaced | every line from "what later archives replace" on | "the browser takes its time with it" (P "--html-limit N caps rows") | "scanning N archive(s) for …" | what could not be read |
| Debug report | "OK: …" or "NEEDS A LOOK: …", CFG, Sections, missing things with "×3", 20 of each | the paragraph "Debug report" of this section | the same place | triangles without normals, texture corners or an area |
| Test the app | "[OK] / [WARN] / [FAIL] part: detail" and "5/7 OK, 1 warning(s), 1 error(s)" | rdm4 not there: a warning (P an error) | the lines on Python itself, its scripts, the add-on that comes with it | each game that is installed (P only the one on show), the log, the line on where the archives are checked |
| Report for a bug | the test of the program, size of the window, what is in the window, the last 300 lines of the log | – | – (mended, 7) | the page, the choices, the kinds of problems with their counts, the last 40 problems |

**Debug report.** Python writes a text and a table for programs (.json) into `logs` and shows them in a window of their own; Rust writes on Output, and
Save… keeps it. Not in Rust: times and names of a trace (Trace, Generated, collected in, Sources), the raw fields of a .prp, materials with C4b, what
is hidden by name (told since: "The Debug report, list by list (W3)"). In the part on people: from where to where one walks, and the mark DATA / ENGINE / STAND-IN behind each step; the
latter on purpose (`motions.rs`, first lines). Triangles and people are counted without marks: "Triangles: 123456".

**What differs and matters**

1. Find with nothing found ends as "Done: Find asset" (`finds_most` in `asked.rs` says `true` always); Python ends as "Ended with problems".
2. Audit descriptor chains with a fault: the last line reads "36/38 descriptor chains close", as if all were well; Python says in red
   "2 archive(s) failed the chain audit" (`budget` in `report.rs`).
3. An extracted folder, Two extracted folders, Verify checksums: no line says whether all is well. Python ends with "clean: yes" or "clean: no".
   In Rust one has to see that no list follows, and the line at the foot says "Done" or "Ended with problems".
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window (`e4_converting`, `t4_rest`, 2026-12-28): all three end with "clean: yes" or "clean: no" (right for clean and for changed folders from a terminal).
4. An extracted folder: how many files the game has and how many are in the folder is not told; of a different file not its two sizes.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen on 2026-12-30 as the window writes it (`--ask folder 1800`, one file with a changed byte, one cut short): both numbers, both sizes, and "only the contents differ" where they are equal.
5. Verify checksums: how many files the list names is not told.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen on 2026-12-30 (`--ask verify-sums`: "listed 94 files, 92 are as listed"): it is told.
6. Load order: where the order comes from is not told, nor which archive the index does not name ("listed"). With the second bundle of the
   Optimizations chat the order is that of the index file, then the line is worth having. **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): `desk/report.rs` `order` writes the line "order" with the place of the index file and the column "listed". Seen in the window, 2026-12-28 (`t1_tools`, `t3_tools117`: file.db and file_h.db).**
7. Report for a bug: the version of Windows and the folder of the output are missing. Mended 2026-12-27, in the main chat's build (359 tests of the window passed), seen 2026-12-30 in a report written by a tour; also the version of the program and every material.
8. Numbers without marks: "delta" of the descriptor chains, "Triangles" of the Debug report.

`package_motion.py` and the pages in the browser that "Files that patches replaced" makes: compared 2026-12-27, tables at the end of "Getting files out".

## The Assets page, control by control (2026-12-27)

By reading only; nothing was clicked. Python: `app/anno_asset_browser.py` (the drawer from line 2735 on, `_filter_loaded`, `asset_query_matcher`,
`_populate`, `_format_list_row`, `_format_identity_row`, `_show_list_menu`, `_show_message`), `asset_search.py`, `drop_lists.py`, `quick_find.py`,
`recent_assets.py`, `favorite_assets.py`. Rust: `desk/mod.rs` (`lay_list`, `lists`, `lay_no_answer`, `asks_object`, `finds`), `list.rs`, `leads.rs`,
`filters.rs`, `find.rs`, `marked.rs`, `menus.rs`, `pages.rs`, `hint.rs`; `files/src/catalogue.rs`. What the checks of 2026-12-26 ("The window, compared by reading") found and
mended is not told again.

| Control | Python | Rust | |
|---|---|---|---|
| Line above the search | "6,444 assets · 9,120 files", "No matches", "N loading…" | the same; while it waits "reading the game's files…" | SAME |
| × beside it | closes the list; tooltip "Close asset drawer (Ctrl+B or Esc in empty search)." | closes it; tooltip "Show or hide the asset list (Ctrl+B)" | SAME |
| Search | grey "Search name or GUID", tooltip, answers 0.35 s after the last key | the same hint and tooltip; the list answers at each key, the first hit opens 0.35 s after the last | SAME |
| Enter in it | filters now, the first row opens | the first row opens | SAME |
| Arrow down in it | nothing | goes into the list | ONLY IN RUST |
| × of the search, Esc | empties it; Esc in an empty one closes the list | the same | SAME |
| What is found: things | words in any order, British and American, GUID of 3 to 10 digits, path, `*` and `?` | the same (`Query` in `catalogue.rs`) | SAME |
| What is found: loose files (textures, models …) | the same rules as for things | only words between spaces, `*` and `?`, each as it is typed | DIFFERS, 1 |
| Files of a thing found by its name | those of its folder that belong to it by name | all in its folder and below | DIFFERS, 2 |
| Order of the hits | best section first, best thing in it first, "Other files" last unless only they fit | the same | SAME |
| Kind of files | 7 choices; those that the game has no files of are left out; own types: "Custom (Ext)" | the same 7 and their types; "Custom" | SAME |
| Filters | "Filters (2)", the fields behind it; a button "Folder: …  ×" for each while they are shut | the same; the tooltip of the button lacks the whole path | DIFFERS, 5 |
| Folder, Archive | "(all folders)", "(all archives)"; offers with every word typed, 800 folders at most, data2 before data10, zz_ last | the same | SAME |
| Types | Enter applies | the same | SAME |
| Hide low-detail copies, File paths, Sections | on, off, on at the start | the same; "Sections" has another tooltip, see 6 | SAME |
| Sections off | without groups; each file is a row | the same | SAME |
| Thumbnails | the first 24 pictures; "No images", "The list holds no pictures." | the same | SAME |
| Clear filters | search and all of these as at the start | the same | SAME |
| Titles of sections | "▸ Food  · 12" | the same | SAME |
| Row of a thing | "▸ Barley Farm  ×3": the number of its .cfg files, no number of files | both: "×3" counts the looks the game's data gives it (`Lead.looks`), "(12)" all its files; an object that only lies in its folder opens under it and is no look | MORE IN RUST, 3, 10 |
| Row of a loose file | "DDS  name  · place"; "▸ …  (4)"; the folder in front when two read the same | the same; where that one folder does not tell them apart, the folder in which THOSE rows differ, at last the file's own name: no two rows of a section read the same | MORE IN RUST, 10 |
| Sound files (.wem) | their number, in the list, the search and the player | the name their makers gave them, then the number; found by both; the player has the name as heading and the number under it. A sound that no file of the game names keeps its number | ONLY IN RUST |
| Maps of an island | each tile a row of its own under "Other files" | a section "Island maps": an island a row, its tiles under it | ONLY IN RUST, 10 |
| Files under a thing | "↳ …", for a look shared with others "variation 2 · also Tropical Forest" | "variation 3 of 10 · also Small Palm Tree" | SAME in sense, 4 |
| A name that is too long | "…" at the edge | the same; Shift and the wheel move the names | SAME |
| Paths that are too long | "…" at the front, and a scroll bar | "…" at the front too; Shift and the wheel | SAME, 7 |
| Colours of the rows, pictures beside them | named, file of a thing, loose file, title; in three themes | the same kinds | SAME |
| "Show more" | after 1,000 rows | not needed: all rows are there | ONLY IN PYTHON |
| Keys | ↑ ↓ PgUp PgDn Home End, ← → out and in, Enter, Shift and Ctrl | the same | SAME |
| Click, double click | a title turns at one click, a thing at two; the list shuts after a pick | the same, also one click on the sign; the list stays (on purpose: "Other on purpose, or for the user to decide") | SAME |
| More than 1,000 hits | the start page, "N matches. Showing the first …" | nothing opens by itself, what was on show stays | DIFFERS, 8 |
| Right click on a title | "Expand section" or "Collapse section" | the same | SAME |
| Right click on a row | open the whole object, extract it, only the selected files, Export GLB…, favorite, Add to scene, Scene, only this folder, folder for Extract, copy path, copy archive name | the same in the same order; and "Copy name" | SAME |
| Extract selected | "(3)" counts the rows that are chosen | "(3)" counts the files that they stand for | DIFFERS, 9 |
| Game switch | at the top right, one line for each game | the same; two folders of one game stand apart | SAME |
| Start page | title, line, "Browse assets" while the list is shut, 4 Favorites with "· 3 more with Ctrl+K", 4 Recent | the same; "Clear" beside Recent (the user's wish) | SAME |
| Recent, Favorites | 8 kept for each game, after 5 s on show; a favorite is not told twice; Ctrl+D | the same; only .cfg files are kept as recent | SAME |
| No game found | "Choose the folder of Anno 117, 1800 or 2070 …", button | without 2070, which this program does not read | SAME |
| Nothing found | "Nothing found for “…”", "Did you mean:", "Search all file types", "Show all assets" | the same | SAME |
| Ctrl+K | favorites, 5 recent, 3 of the view, the commands; 10 rows, "Did you mean this?" | the same | SAME |

**What differs, the largest first**

1. **The search for loose files is weaker** (`all` in `leads.rs`). Python reads `_ - / . · … [ ] ( ) | ,` in the search as spaces, so one can type what
   a row shows: "Institution 01 (diff) [LOD2]" finds the texture. Rust looks for "(diff)" and "[lod2]" as they are, which no path has: nothing
   is found. Also there: a pattern as `*_diff_0.dds` is taken as words in any order, not as a pattern, and a pasted path need not begin at a folder
   ("roman/x" finds "old_roman/x" too). `Query` in `catalogue.rs` has all three rules already and could be asked for these files as well.
2. A thing that is found by its name brings all files in its folder and below, also those of other objects there; they stand under "Other files".
   Python adds only those whose name belongs to the thing (`asset_group_key`).
3. The number behind a thing: Python "×3" (its .cfg files), Rust "(12)" (all files that open under it). Rust tells more; "×3" is gone.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window on 2026-12-29 (`w6_mended18`, `w6_mended117`) ("×8 (17)"): both stand there.
4. A look that several things share does not say so: "variation 2 · also …".
   The looks and their order are data of each game: assets.xml, Values/Object/Variations/Item/Filename. Counted on 2026-12-27 with Python's
   index, shipped .cfg only (1800 / 117): assets with such a list 4830 / 2067, with several files 812 / 425; .cfg named by several assets
   1182 / 399, by things of another name or group 1107 / 342. That each .cfg stands under one thing only, with an extra row at others (68 rows
   under 22 things / 45 under 15), is a rule of the Python program, and its number begins at 0 where its own Info panel begins at 1. Rust keeps
   all files at every thing. The words for it ("variation 3 of 10 · also Small Palm Tree") and "×3" are there.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, not seen in the window. The
   numbers beside Python's: Anno 1800 3,438 the same, none other; Anno 117 1,875 the same, 48 only in Rust (12 assets; the 4 looked up have no list of their
   own but name another asset as their base).
5. The button of a filter in force shortens a long folder, and nothing tells the whole of it; Python has it in the tooltip.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window on 2026-12-29 (`w6_mended18`, `w6_mended117`): the hint has the whole value.
6. Python's tooltip of "Sections" is about the files under one row, Rust's about sections; Rust's fits the name better.
7. With "File paths" on, a path that is too long shows its start and "…"; Python shows its end, where the name of the file is.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window on 2026-12-29 (`w6_mended18`, `w6_mended117`): the end is shown.
8. With more than 1,000 hits no word tells why nothing opens; Python said "type more of the name, or select one".
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window on 2026-12-29 (`w6_mended18`, `w6_mended117`): the same words.
9. "Extract selected (N)" counts files, not rows. That is what is extracted: better so.
10. **The same row many times** (the user, 2026-12-27: "multiple copys of assets"). Counted by the main chat on the whole list: two thirds of all
    rows read exactly like another row (Anno 117: 85,538 of 124,824; Anno 1800: 61,655 of 93,907). Nearly all were the map tiles of the islands:
    every island has its own `tintmaps/0/12x11.dds`, `matalpha.dds` …, below `_gamedata/<island>`. Written 2026-12-27 by the window chat
    (`desk/leads.rs` `islands`, `tells_apart`; `desk/title.rs` `apart`; `desk/list.rs` `counted`), in its hand-in one, not yet in a build:
    an island is one row of the section "Island maps" with its tiles under it; rows that would still read the same get the folder in which
    they differ, at last the file's own name; "×N" counts only the looks of `Thing.files`. Checked with `no_two_rows_of_a_section_read_the_same`
    on both installed games (source of v0.0.11): Anno 1800 23,665 rows, 302 islands, 0 alike; Anno 117 37,535 rows, 146 islands, 0 alike; the
    whole list is made in 0.75 s and 1.0 s. Not seen in a window yet. The loose files of a folder that holds several things stood under the
    FIRST thing of that folder (the campaign's "Arena" had the files of the Colosseum). Written 2026-12-27 by the archives chat, handed in,
    not yet in a build: `named_by` (`files/src/extract/named.rs`) reads what each .cfg and .prp names, and a file goes to the thing that
    names it, a thing of the game before a loose object, the exact name before one without its number. Old list against new, file by file:
    none lost or doubled; 8,289 files of Anno 1800 and 1,921 of Anno 117 change their row, 1,557 and 616 rows are new ("Other files"),
    0 alike; made in 1.6 s and 2.0 s. The Arena shows 13 files, all its own. What nothing names goes by name and folder as before.

## Archives, extraction, names, sounds, export: what is still Python only (2026-12-28, files chat)

These 46 files of `app/`, sorted by what was done with them ("55" stood here until 2026-12-28: a wrong count, found by `checks`). "Compared" means that both programs, or their numbers, were run
against each other; "read" means side by side on 2026-12-26, and that is no proof.

| Area | Done and compared | Done, only read | Missing |
|---|---|---|---|
| Archives | `game_archive` (files of 430 `.cfg`), the pages of `anno_rda_extract` (both games whole) | `file_db`, `filedb_tree` | RDA of Anno 2070 (the user decides) |
| Extraction | `anno_rda_extract extract --deps` (ten objects: "The extraction, compared (F17)") | the other switches of the command line, `extract_folders`, `extract_options`, `result_folder`; seen in the window by the W8 tours | nothing: the maps as XML for the import of islands in Blender (`--filedb-reader`) are `--islands-xml` since 2026-12-29 |
| Names | `part_titles` (236,664 names), `exploded_names` | `near_names`, `people_names`, `sequence_names` | nothing |
| Sounds | what plays, for ten objects of each game (F18) | all 18: `sounds_*`, `sound_*`, `emitter_*`, `wwise_*`, `actor_sounds`, `sequence_sounds`, `viewer_sound` | nothing |
| Export | `package_glb` (six objects, places of 61,636 entries), `glb_animation` (1,173 clips), `material_params` (1,444 materials) | `rdm_glb`, `glb_materials`, `glb_accessors`, `dds_mips`, `dds_packed` | the colours of the corners (`C4b`), told in the file: no Blender script reads them |
| Blender | nothing | `blender_setup`, `blender_shader_rules`, `external_tools`; the runs are in `docs/shared/fixes/app-and-tools.md` | nothing; the scripts inside Blender stay Python |
| Not needed | | `index_store`, `glb_pieces`, `rust_names`, `sound_decode_worker`, `rdm_glb_colors` | |

Counted elsewhere in this file, not in the table:

- Scripts that run inside Blender and stay Python, each the same file as in `tools/blender-scripts`: `blender_check`, `blender_glb_images`,
  `blender_preview_utils`, `blender_project`, `blender_rock_stone`, `blender_viewport`. `glb_io` belongs to them (the Python program uses it
  too): reading and writing the container of a GLB, in Rust a part of `rust/export`. The list: "`app/`: `blender_check.py`, …" in this section.
- Of the window: `used_files`, `drop_lists`, `package_debug`, `package_motion`, each compared or read beside its Rust file by the window chat.
- Of the drawing: `package_parts`, a store so that Python converts a mesh once; no function of its own.

So of these 46 files no feature is missing but the two that wait for the user. That sentence says nothing about files named elsewhere. **The
sounds were weakest in proof; since 2026-12-28 they are compared by running both (F18, last section of `docs/shared/fixes/sound.md`).**

**The extraction, compared (F17).** Ten objects, five of each game, extracted with `app/anno_rda_extract.py extract --deps <cfg>` and with
`--extract <game> <to> --object <cfg>`, then file by file: name, size, SHA-1 (1800: `heavy_06`, `residence_tier02_01`, `agriculture_colony01_06`,
`food_colony01_03` of eoy21, `battle_cruiser_2070_01`; 117: `theatre_01`, `tavern_01`, `onager`, `resident_tier01_child_f_01`, `ship_hull_slots_04`).

- Of the 1,952 files that Python writes none is missing and none has another content.
- Seven objects are the same file for file. Three of 117 have more in Rust: 29, 179 and 6 files, the baked twins of the parts below `shared/` and the
  coarse pictures that only those name. Meant so: `files/src/extract/needs.rs` takes the twin too.
- `_manifest.tsv`: Python writes a file once for each archive that has it and lists each time; Rust writes the last one alone. Checked for the
  cruiser: 26 such lines, the last line of all 53 files is the same.
- Seconds, Python and Rust: 5.0 to 10.8 and 1.6 to 2.4 with most objects of 1800, 1.3 to 5.9 and 1.0 to 1.2 with 117. One run each.
- Python ran without its Rust libraries, so it did all itself. Not compared: other sizes of the pictures, whole folders. Pictures as PNG: "Extraction with pictures, compared (F20)".

**Checksums and the check of archives, compared (F19, 2026-12-28).** `heavy_06` (1800, 57 files) and `tavern_01` (117, 829 files) extracted, then
both programs over the same folder:

| | Anno 1800 | Anno 117 |
|---|---|---|
| list of checksums (`hash`; `write-sums`), line by line | the same 57 | the same 829 |
| each reads the list of the other one, folder whole | clean, both | clean, both |
| one file changed in one byte, one missing, one foreign: by checksums | the same three named, both | the same three named, both |
| the same folder against the game (`verify --manifest`; `folder --manifest`) | see "Mended" after this table | see "Mended" after this table |
| all archives, 3 files of each tried (`check --deep 3`; `check`) | 38, each number the same | 44, each number the same |
| a copy of an archive cut short, hurt in its list, hurt in its last block | the same verdict | the same verdict |

- **Mended:** against the game with `--manifest` Rust said nothing of a foreign file, and "clean: yes" when that was all. The list of written
  files also kept the foreign ones out (`extra`, `rust/files/src/inspect/trees.rs`).
- Better in Rust: it finds the changed file, Python compares sizes there. A file that the game has and that extraction did not write is
  "extra" in Python and not told in Rust.
- Neither finds changed bytes in a file that is not packed: the archives hold no checksum of it. Python ends with 2 where Rust ends with 1.
- Tried with `data5.rda`, `infotips.rda` and `file_browse_patterns.rda`, in a made-up game folder; the user's game was only read.

**Extraction with pictures, compared (F20, 2026-12-28).** The ten objects of F17, `--convert-to png` and `--convert png`; the second one of each
game also as TGA, JPG, BMP and with the two other choices for the alpha. texconv makes Python's pictures, `rust/export/src/images.rs` ours. So no
two files have the same bytes; compared pixel by pixel, all of them:

| | pictures | the same pixels | at most 1 of 255 apart | more |
|---|---|---|---|---|
| PNG, 1800, five objects | 77 | 73 | 4 | 0 |
| PNG, 117, five objects | 480 | 410 | 70 | 0 |
| TGA, `residence_tier02_01` and `tavern_01` | 175 | 151 | 24 | 0 |
| PNG, alpha multiplied in, the same two | 175 | 151 | 24 | 0 |
| BMP, the same two, after the mend | 175 | 151 | 24 | 0 |
| JPG, the same two | 175 | 151 | 0 | 24; of the 12 that were listed at most 12, on average below 1 |

- **Mended:** a BMP had no alpha and nobody said so; with "Delete the .dds files afterwards" it was gone. Now 32 bits where there is alpha.
- Alpha as a file of its own: the colours are the same, Python leaves the alpha in the picture and makes no file. On purpose, as before.
- Those 12 JPG are all heights (`…_height_0`); as PNG they are at most 1 apart. The other 12 were not looked at by name.
- What is not converted is the same byte for byte. Rust has more pictures of 117: the coarse ones and twins, as in F17.
- Seconds for the five objects as PNG: 1800 39.3 and 10.1, 117 31.3 and 8.9 (Python, Rust; one run).
- Not compared: whole folders, cubes and volumes (21 samples, point 5 under "Assets"), how a paint program opens the BMP.

## Getting files out: extract, export, Blender, control by control (2026-12-27)

By reading only; nothing was clicked, Python was not run, no exported file was compared. "P" is Python, "R" Rust; one value stands for both.
Python: `extract_deps` 15555, `extract_selected` 15594, `export_images` 15616, `export_glb` 6524, `open_in_blender` 13631, `_blender_save_path`
13810, `_spawn_blender_viewer` 13901, `_raise_viewer` 13966 in `app/anno_asset_browser.py`; `Journal` 1487 and `convert_dds_tree` 5582 in
`app/anno_rda_extract.py`; `blender_setup.py`, `sound_view.py`. Rust: `desk/{extract,export,pictures,blender,projects,listen}.rs`, `app/src/blender.rs`,
`export/src/images.rs`, `files/src/extract/`. Not repeated here: the page Extract, Tools and Output, the Assets page, the boxes (sections of their
own), the menu Sound (3D view).

### What differs, the largest first

1. **Blender's window.** Python looks for it for 20 s, puts it in front of everything and keeps it on top (`_raise_viewer`). Rust gives Blender
   leave to come forward by itself (`AllowSetForegroundWindow` in `shows`) and does nothing more. Whether it then does was not tried.
   Mended 2026-12-27, in the main chat's copy, tested by 983 tests (eight parts of the program together), not seen in the window: Blender's window is
   looked for and put in front, but not kept on top. With `blender-launcher.exe` the Blender beside it is started.
2. **The scene has another name.** "Open in Blender" of `x.cfg` saves to `x.blend` in Python and to `x_complete.blend` in Rust, because the name
   comes from the .glb (`hands_over`). So does the still picture, `x_complete.png`. A scene that Python saved is not counted: the first one of Rust
   stands beside it, not as `x-2`. Mended 2026-12-27, in the main chat's copy, tested by 983 tests (eight parts of the program together), not seen in the window: `x.blend`,
   and a picture gets a new name when there is one already.
3. **The log beside the files says less.** Python adds a line when it starts, for each archive what is in it, its oddities and how long it took, and
   the end. Rust adds two lines at the end only (the command line; written, deleted, skipped, failed). What was seen of each archive stands on the
   page Output and is not kept. After a crash Rust's log has nothing of that run. And a fault: when the folder of the game itself is chosen, the
   extraction is refused, but the two lines are written into `_extract.log` there all the same (`log` in `writes`).
   Mended 2026-12-27, in the main chat's copy, tested by 983 tests (eight parts of the program together), not seen in the window, tried from a
   terminal: a line for each archive as it ends (sum of the files as at the end), the last line when all is done. A folder of a game gets nothing:
   seven ways to write into a made-up one were refused, and it was unchanged. How long each archive took is not in it.
4. **A box after every GLB.** Rust always shows "The model is exported" with what is in it. Python does so only when something is missing or to be
   told; else the line at the bottom says "Model exported: … in …". The row "GLB is written" under "Questions and boxes" says SAME: true for
   the words, not for when it comes.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen on 2026-12-29 (`w7_glb117`): the box names what a GLB cannot hold; the line at the bottom, for an object that loses nothing, was not seen.
5. **MENDED 2026-12-27 (archives chat, comes with the package after v0.0.11), `flat` in `rust/export/src/any.rs`:** counted from the heads of all .dds of both games
   (117: 133,973, 1800: 186,637, older copies in it): cubes, volumes, arrays, halves, floats, BC6H and uneven sides become a picture of their first
   side or layer, as with texconv. 21 samples compared with it: 15 at most 1 of 255 apart; four on purpose (signed waves shown around grey, two; a
   picture marked sRGB is not made darker; one with alpha alone is grey and not black); `clump_map` differs in its unused blue, `blanks_2` in 44 pixels of
   broken blocks. 1,349 files of 117 (`matid`, `matalpha`: numbers of an island's ground) stay .dds and say why: texconv makes a white sheet of them. Before:
5. **A few textures cannot be converted.** Rust leaves cubes, volumes, arrays, BC5, BC6H and number formats as .dds, and names each one. Python's
   texconv makes a flat picture of them. In Anno 1800 that is about 30 of 160,000 (table in `ANNO1800-MGR-TextureManager.md`); not counted
   for Anno 117. **Window chat, 2026-12-27: point 4 of the open list: taken by the archives chat (mail of 15:14, `rust/export/src/images.rs`).**
6. A sound file: the button Play has the keyboard at once in Python, so Space plays. In Rust one presses Tab until the ring is on it.
   Mended 2026-12-27, in the main chat's copy, tested by 983 tests (eight parts of the program together), seen in the window on 2026-12-29 (`w6_mended18`, `w7_glb117`): Space plays the sound that is open.

### Extract

| Control or message | Python | Rust | |
|---|---|---|---|
| Extract, Extract the object: the question | "Extract …?", "With all models and textures it needs, into:", Extract, Other folder…, Cancel | the same | SAME |
| of a scene, of several objects | – | "Extract the N objects of the scene?", "Extract N objects?" | ONLY IN RUST |
| Nothing chosen | "select an object first" | "Select an object first" | SAME |
| Textures: full size, medium, small, every size | the same four | the same | SAME |
| Name of the job | "extract <name>" | the same | SAME |
| Before the files | "dependencies: N files from N cfg" | the same, and files that could not be read | MORE IN RUST |
| Extract selected | no question; "extract N selected files" | the same; N counts files, not rows (Assets page, 9) | SAME |
| Nothing selected | "select one or more files first" | "Select a file first" | DIFFERS in words **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): "Select one or more files first" (`desk/extract.rs`).** |
| At the end | opens the folder of the object, when the switch is on | the same | SAME |

### Only its pictures

| Control or message | Python | Rust | |
|---|---|---|---|
| What Extract saves: two kinds, PNG JPG BMP, three for alpha, "Delete the .dds files afterwards" | PNG, "Leave alpha out", off | the same words, order and start | SAME |
| Leave alpha out | texconv leaves it in the PNG | it is left out | DIFFERS on purpose |
| Alpha as a file of its own | texconv makes no such file | `…_alpha.png`, none when all of it is full | DIFFERS on purpose |
| Alpha multiplied in | in the picture | the same | SAME |
| Which pictures: a .cfg | those on show | all that the .cfg names | SAME for a whole object |
| a .rdm | what the .cfg beside it says, else by name | the same rules | SAME |
| a picture; nothing else known | itself; all .dds of the folder | the same | SAME |
| Nothing chosen | "select a file or a folder first" | the same words | SAME |
| No picture found | takes the folder | "no picture of the game belongs to it" for an object | DIFFERS on purpose |
| Where they lie | beside the .dds, in the folders of the game below Save to | the same | SAME |
| The .dds afterwards | stays, or goes once its picture is there | the same | SAME |
| At the end | "converted N DDS -> png (…)", ten that failed, then an error | "N of N pictures converted to PNG, size", ten that failed; the job "has problems" | SAME in sense |
| texconv is missing | the job ends with an error before it extracts | not needed | NOT NEEDED |

### Export GLB…

| Control or message | Python | Rust | |
|---|---|---|---|
| Without an object | "select an object with a 3D model first" | the same | SAME |
| Without rdm4 | box "rdm4 is needed to export" | not needed | NOT NEEDED |
| Dialog | "Export GLB model", Binary glTF | the same | SAME |
| Proposed name | `x_complete.glb`; `y.glb` for one model | the same | SAME |
| Proposed folder | the one that Windows remembers | Save to, or the first folder above that is there | DIFFERS **Written 2026-12-27 by the window chat (its hand-in one, 392 tests): where Windows remembers, "Save to" only the first time (`dialog::save_where_last`). Not tried: a tour answers the box itself.** |
| What is in it | the whole object, or the one model | the same as it is on show: state, sequence, ship, detail level, ground; also a scene | MORE IN RUST |
| While it runs | "exporting …"; cannot be stopped | a job with parts counted; Stop leaves no half file | MORE IN RUST |
| Done | "Model exported: … in …", a button that shows the file | the same; a box only when something is to be told | SAME, 4 |
| Something is missing | "Exported PARTIAL package (n/m parts placed, …)", "open Dependencies to inspect …" | "n of m parts, …", then "Not in the file:" with each by name | MORE IN RUST |
| Failed | "The model was not exported" and why | the same | SAME |

**What the file holds, field by field** (read side by side 2026-12-27: `package_glb.py`, `glb_materials.py`, `glb_animation.py`,
`rdm_glb.py` beside `rust/export/src`; and "Six objects written by both"). Largest difference first.

| Field | Python | Rust | |
|---|---|---|---|
| Movement of the joints | none: `merge_glb_instances` does not take the clips of the parts over | the first clip of the sequence on show, for each figure, with its start and its scale; one animation "sequence". It is in the file once: the games go round. Further clips of the sequence are told | MORE IN RUST |
| Parts that turn by themselves (wheels, sails of a mill) | only as `annoMotion` in the extras, which no Blender script reads | keys for what turns steadily; the rest is told | MORE IN RUST |
| Lamps | only as marks in the extras of the file | `KHR_lights_punctual`, as at night (`shines.rs`) | MORE IN RUST |
| A crowd (117) | one figure, its places in the extras | a figure at each place, in the pose with which its clip begins; told | MORE IN RUST |
| Pictures | the same sizes, up to 4,096; the maps of the game as they are beside the made ones; no names | the same sizes, equal ones once, named after the texture. Harbour 43 for 67, station 74 for 117; the files were 28 to 44 % smaller, the painter's the same; with the colours above 1 the harbour's is as large as Python's | DIFFERS |
| Colour of the owner, logo of a cloth | only the mask in the extras | worked into the colour picture | MORE IN RUST |
| Second places on the pictures | not there | `TEXCOORD_1` | MORE IN RUST |
| Tangents | the side is always +1 | the side of the file | MORE IN RUST |
| A colour above 1 (`cDiffuseColor`; 956 materials in 601 .cfg of 1800, 2,102 in 1,198 of 117, up to 3.4; the skin of children) | written as it is (2.44), which glTF does not allow; Blender takes it | cut at 1 until 2026-12-27: too dark. Now the picture has the rest; what gets brighter than white is white. A picture is there once for each brightness: `harbor_02` has the 4K picture of the props three times and grew from 103 to 142 MB | WAS WRONG IN RUST, mended |
| Skin, hair and clothes of 117 (`MULTI_DYE`) | colours and mask in the extras; only our Blender scripts dye | until 2026-12-27 the same; now the picture is dyed (`Wanted::Owned`, `dyes`), so every program shows it, and the extras do not name it again | MORE IN RUST |
| Roughness without a metal map | 1 | the gloss in the alpha of the normal map | MORE IN RUST |
| Both sides of a cloth | one side | both, as `cloth.fx` | MORE IN RUST |
| A picture film (`model_frame_cycle.fx`: 2 .cfg of 1800, 7 of 117; the painter, the glow worms) | the whole strip on the surface | the same until 2026-12-27; now the first picture (`KHR_texture_transform`), and told | BOTH WRONG, mended in Rust |
| Two maps of shade (1800, three `harbor_02`) | the separate one, on the first places | that of the metal map; the other one was left out without a word, now named in the extras and told. The game multiplies both (`functions_pbr.fxh`, `aoFactor *= separateAOSample`, on the second places): glTF has room for one | DIFFERS |
| What a GLB cannot show | not said | since 2026-12-27 counted by kind under "Not in the file:" (`unsaid.rs`): second layers, water, rooms behind windows, light at night, wind, sliding pictures, relief, layers of a ground | MORE IN RUST |
| Terrain and water cut-outs | in the file, unseen (`anno_cutout`, alpha 0) | left out | DIFFERS, meant so |
| Names of materials | their kind: `anno_pbr`, `anno_plant`, `anno_decal` ... | those of the .cfg; a prop has none, since 2026-12-27 that of its texture | DIFFERS, meant so |
| How leaves stay leaves after saving in Blender | by those names (`_CUTOUT_WORDS`) | the names of the .cfg say it seldom: a lone plant came back as whole sheets. Since 2026-12-27 `opened.rs` reads `annoRda.alphaMode` of the file | Mended |
| Names of nodes | `x.rdm` for each placed part; "Anno1800MirrorX" on top, for both games | `x` for each placed part; the object on top | DIFFERS |
| Extras of a node | placement number, .rdm, .cfg, and what Python's viewer needs | .rdm and .cfg | DIFFERS: no Blender script reads more |
| Extras of a material | `annoRda`: about 60 fields, most for Python's viewer | `annoRda`: what the Blender scripts read (alpha, splat, fade, stone); `anno`: effect, texture files, colour, sheen | DIFFERS, meant so |
| Colours of the corners (`C4b`: how much the wind moves a corner, how far it follows the ground) | as `_ANNO_C4B_n`, a name of our own that no program shows | not there; told (below) | MISSING IN RUST, told |
| Cloth in the wind | the cloth at rest | the same; counted under "Not in the file:" with wind and river | SAME, told |
| The ground below an object | each corner at its height on flat ground, and `annoGround`, `groundShare` in the extras for Python's viewer | each corner at its height on flat ground (`shapes::stood`); no extras | SAME in what one sees |
| Effects (particles, and the meshes that they throw) | only marks in the extras | "N effects of particles" is told | DIFFERS, told |
| Coarser models of an object | the finest only | the finest only | SAME |
| A file with only an animation | the mesh that it belongs to, without the movement | "it holds an animation, no model" (until 2026-12-27 the bare word AnimationOnly); the window says on what it plays | DIFFERS |
| Corners, triangles, joints, weights, ways back, transforms, sides (x turned round, both games) | | | SAME (compared on 2026-12-26, and in "Six objects written by both") |
| Alpha, opacity, both sides, normal, roughness, metal, day glow | | | SAME rules (compared on 2026-12-26). Rust says a glow above 1 with `KHR_materials_emissive_strength`; Python cuts it at 1 |

**Left out by Rust without a word** until 2026-12-27; now each is told under "Not in the file:" (985 tests, the six objects of "Six objects written by both" written again; seen there: 1 and 5,
the others only compiled; comes with the archives chat's package): 1. the colours of the corners (`Mesh::colors`); 2. lamps whose
numbers are NOT FOUND (`Parts::unread_lamps`); 3. lamps that light no surface but only their own glow (`shines::lamp`, `lights_surfaces`); 4. figures of a crowd with a
colour that `places` does not say (`Parts::tinted`); 5. cut-outs of ground and water (`Alpha::Cut` in `shape`); 6. a clip that the sequence names and the
game does not ship: the figure stands still (`playing`). Meant so and not told: what the sequence on show hides (`Parts::hidden`), and sounds.

**Six objects written by both** (`harbor_02`, `gun_boat`, `residence_tier01_estate01`, `painter_with_easel_ap` of 1800; `resident_tier01_child_f_01`,
`base_station_neutral_01` of 117): the box in the world is the same to a thousandth in all six. The triangles are the same (466 to 24,993) but for
the cut-outs (834 and 2) and for the figures that the game chooses by chance (harbour and station: other workers at the same places). Alpha
limits are the same for each part. Clips only in Rust: 1.7 to 46.7 s. Drawn by Blender from both files
(`render_model.py`): the gunboat of Python has no sails from behind (one side), a white roof and a grey flag, that of Rust the sails, the logo
and the blue of the owner; the child stands stiff in Python's and sweeps in Rust's, with the same light skin since the mend. Not compared: the dots
of the pictures; of the other four the look in Blender.

### Blender

| Control or message | Python | Rust | |
|---|---|---|---|
| Open in Blender, no Blender | "Blender or rdm4 is missing: set it on the Tools tab" | "Blender was not found" with Locate Blender…, the download page, Cancel | DIFFERS on purpose |
| While it is prepared | "preparing … for Blender…" | a job "open … in Blender"; Stop works | MORE IN RUST |
| What Blender gets | the .glb, the .cfg with its files, the add-on, settings of its own; the user's Blender stays as it is | the same; textures of every size, P those of full size | SAME |
| Started | "opened … in Blender · saves to …" | "Opened in Blender; it saves to …" | SAME in sense |
| Its window | in front, stays on top | may come forward by itself | DIFFERS 1 |
| Where it saves | `<Save to>\blender\1800` or `\117`, `-2`, `-3` when it is there | the same folder and numbers, another name | DIFFERS 2 |
| Blender ends with an error | "Blender stopped with an error: …. ☰ > Help > Write a report has the details", only while the object is on show | the same words, always | SAME |
| It did not start | "Blender did not start: …" | the job ends with an error and why | SAME in sense |
| When Blender ends | its folder in Temp is deleted | the same; those that were left there go after two days | MORE IN RUST |
| Open Blender project… | .anno-project.json or .blend | .blend; the project file beside it is read too | SAME |
| of the other game | "this project belongs to Anno …: choose that game first" | the same | SAME |
| not saved yet | "… no preview GLB yet (save it once in Blender) — Open in Blender reopens it" | the same start; it opens Blender at once | DIFFERS on purpose |
| the project file is damaged | opens without it and says so | the same | SAME |
| Open in Blender of a saved scene | "reopened … in Blender — Ctrl+S saves it and refreshes the preview here" | "Opened in Blender: …"; the hint about Ctrl+S is gone | DIFFERS in words **Written 2026-12-27 by the window chat (its hand-in one, 392 tests): "Reopened … in Blender: Ctrl+S saves it, and Open Blender project… shows it here again"; Rust does not take a saved scene again by itself, so it does not promise that.** |
| Set up add-on: the question | "Install the Anno add-on in Blender X?" | the same | SAME |
| Blender older than 4.2 | "Blender X is older than the bundled add-on's minimum 4.2; it was left unchanged. Use an existing supported Blender or update Blender yourself." | "Blender X is older than 4.2, which the add-on needs; it was left unchanged" | SAME in sense |
| version not known | goes on, then "could not determine Blender profile path" | "which version this Blender is, is not known" | SAME in sense |
| add-on files are missing | "bundled Anno add-on missing" | which folders are missing, every place where they were looked for, and where to put them (2026-12-28) | MORE IN RUST |
| copied, but not enabled | "add-on did not verify in Blender …" and its last lines | "the add-on was copied, but Blender did not enable it:" and its last six lines | SAME in sense |
| the end | "The Blender add-on is ready", "The Blender add-on was not set up" | the same | SAME |
| no Blender, then Locate | installs without the question | asks the question after it | DIFFERS on purpose |
| Launch Blender | the add-on is brought up to date first; "Blender was not started" and why | the same | SAME |
| Blender itself cannot be started | box "Blender did not start" | "Blender was not started" | DIFFERS in words **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): the box is titled "Blender did not start" (`desk/extract.rs` `hears_job`).** |
| Check the object in Blender | no control, a tool for the terminal; reports in `logs/blender-check` | in Find anything; the answer on Output, no report is kept | MORE IN RUST |

### A sound file

| Control or message | Python | Rust | |
|---|---|---|---|
| Play, Pause, the bar, the time | "▶  Play", "❚❚  Pause", a click or drag on the bar | the same | SAME |
| Its facts | "German · Mono · 48 kHz · Vorbis" | the same | SAME |
| At the end | stops; Play begins again | the same | SAME |
| No sound output | "No sound output" | the same | SAME |
| It cannot be read | the page without a preview | "It cannot be played: …" | DIFFERS on purpose |
| Space | plays | after Tab; mended, see 6 | SAME, seen on 2026-12-29 |
| Export | the .wem as it is, by Extract | the same; neither writes a WAV | SAME |

### What an extraction leaves on the disk

| File | Python | Rust | |
|---|---|---|---|
| The files | in the folders of the game below Save to | the same | SAME |
| `_manifest.tsv` | action, archive, path, size, mtime; new for each run | the same five; new for each run | SAME |
| after Stop | cut off where the program was ended | whole | BETTER IN RUST |
| a deleted file with "Only what patches changed" | archive "patches" | the archive that deletes it | MORE IN RUST |
| `_extract.log` | goes on from run to run, with the time | the same; a line for each archive, see 3 | SAME but for the time each took |
| `_a7m\<map>\` | the files inside; an .xml beside some with FileDBReader | the files inside; since 2026-12-29 also `rd3d.xml` and `gamedata.xml` with the switch "Islands also as XML for Blender (large)" | see "The maps as XML for Blender" in `docs/shared/fixes/assets-and-packages.md` |
| Pictures | beside the .dds, same name | the same | SAME |
| `_checksums.sha1` | only by Write checksums | the same | SAME |
| Half files after Stop | can stay (`….tmp`) | none | BETTER IN RUST |
| Trial run | nothing | nothing | SAME |

### "Files that patches replaced" (F8): the pages for the browser

By reading: `cmd_overwrites` 5237, `_ow_html` 4383, `_ow_svg_bars` 4307, `_ow_svg_live` 4353, `write_image_diffs` 4840, `write_content_diffs` 5099 in
`app/anno_rda_extract.py`; `export/src/patched/*`, `files/src/inspect/{changes,unified}.rs`, `desk/patched.rs`. Both write three files with the same
names: `overwrites-<number>.html`, `…-diffs.html`, `…-images.html`. **Then both were run on both installed games (2026-12-27) and the pages
compared piece by piece**, without the time: the main page (1,175,284 pieces for Anno 1800, 490,132 for 117) and the page of the texts (1,244 and
6,196) are the same. On the page of the pictures every word is the same, and so is each small picture without marks, dot by dot (1 of 1800, 26 of 117).
Where circles and numbers are, 0.4 to 4 % of the dots differ: Python paints them into the picture, Rust lays them over it. Not looked at in a browser.

| Part of the page | Python | Rust | |
|---|---|---|---|
| Title and head | "Anno overwrite report - <game>", "What later archives replace - <game>", "everything · generated <date, minutes>" | the same | SAME |
| Six numbers | archives, final files, overwritten files, replacement events, replaced bytes, deletions | the same | SAME |
| "jump to" | the newest archive, each archive that replaced or deleted, "content diffs (N)", "visual diffs (N)" when there are any | the same order | SAME |
| Per archive: new vs replaced content | bars, name, sizes, "N files · N deleted", a click opens the archive | the same | SAME |
| Patch impact: replaced bytes only; Live files after each archive | bars; a line with first, last and highest | the same | SAME |
| Where the churn is | 20 folders of two parts, most bytes first | the same | SAME |
| Most overwritten files | path, versions, first → last, total bytes, final size; 20, most versions first, then the largest | the same | SAME |
| Focus: <newest archive> | path, previous archive, old bytes, new bytes, delta; largest old one first; then what it deleted | the same; which archive is the newest: the same rule | SAME |
| Archive detail | expand all, collapse all; each archive in load order with its two tables | the same | SAME |
| The box of an archive | filter, "N / N rows", download CSV, Esc | the same script, letter by letter | SAME |
| Numbers | 1,234,567; +1,234 or -1,234; 1.5 MiB | the same | SAME |
| Trace, rows cut off, CSV file | only by words of the command line | none | LEFT OUT (no button uses them) |
| Content changes | up to 40 text files, largest first, at most 1 MB and 200 lines each, 2 lines around; four counts | the same limits, counts and colours; the search for equal lines is that of difflib | SAME |
| Visual changes: which | up to 24 pictures of at most 24 MB and 40 million points; first small changes, then whole pictures, then none | the same | SAME |
| Which can be read | those of Pillow; the rest counts as "decode failed" | also BC6H and floats, so fewer fail and others can be among the 24 | MORE IN RUST |
| The three pictures | old, new with red circles and numbers, difference | the same places by the same rule; circles, numbers and "whole image changed" are drawn by the browser over the picture, in its own letters | SAME in sense |
| Size of new and old differ | new one is brought to the size of the old | the same (Lanczos, as Pillow counts) | SAME |
| An archive cannot be read | a warning; the report goes on without it | the same since 2026-12-27 (main chat's copy; tried with two damaged archives from a terminal). The game opens with the rest and a line names the archive | SAME; three faults found after it are with the archives chat: a garbled size, two damaged archives, the only one with assets.xml |
| Stop | the job is ended; pages already written stay | nothing is written | MORE IN RUST |
| In the game's folder | refused | refused before it starts | SAME |
| The page on Output | table with share, sums, top folders, most overwritten, focus, "report …" | the same lines | SAME |
| Afterwards | opens in the browser | the same | SAME |

### What moves: `package_motion.py` beside `desk/motions.rs` (second half of the Debug report)

The row in "Done in Rust" said "the same". It was not: of the other .cfg files in an object Rust told less. Mended 2026-12-27, in the main chat's copy, tested by 983 tests (eight parts of the program together), not seen in the window,
tried from a terminal with the painter of 1800, once as it opens and once with sequence 1001.

| Line | Python | Rust | |
|---|---|---|---|
| "Package motion: …", "Trace: …", "Generated: … duration …", "Issues: N" | four lines | none; the report has one head | DIFFERS in words |
| "Problems: N" or "none found" | each once | "Problems of what moves: …"; the same one of several people is listed for each | DIFFERS **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): each problem once (`problems.retain` in `desk/motions.rs`).** |
| "sequence N picked in the viewer replaces the default" | when one was picked | asked, and what is missing is looked for with that one too | MENDED |
| "asset DefaultSequence -> sequence N" | a line of its own | the mark "<- ordered by the game's files" at the sequence; the order of the .fc comes first | DIFFERS on purpose |
| The .cfg itself: "plays sequence N" | what Python chose: work, then idle, then the first that loops | only what the files of the game order; else no mark | DIFFERS on purpose |
| Its sequences | id, name, loop or once, speed, length, clips, particles, sounds, condition bits | the same; "effects" for "particles"; the bits of each step beside each other, Python all in one number; at most 60, then "… N more" | SAME in sense |
| Its models | those with animations: how many, which clip, "not drawn", MISSING | all models, with the clip that plays, "not drawn", MISSING | MENDED |
| **The other .cfg files in it** (a wheel, a flag, a person's tool) | the same block for each: which sequence, all sequences, the clip of each model, its cloths | which sequence plays, all sequences, the clip of each model, how many cloths | MENDED |
| … "(feedback actor: plays the .fc's sequences)" | the mark | the people have a part of their own, with every step | MORE IN RUST |
| … a .cfg and its copy in `shared/` | once | by name, so both when both are in it | DIFFERS **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): one .cfg for both, as the game loads it (`game.loaded_cfg` in `seen` of `desk/motions.rs`).** |
| Problem: a clip is not in the archives | only the clip that plays | every clip of every model, also in the other .cfg files | MORE IN RUST |
| Problem: "has N animation(s) but sequence N plays none of them (stands still)" | each .cfg in it, only models that are drawn | each .cfg in it, only models that are drawn | MENDED |
| Problem: a .cfg cannot be read | "CFG unreadable" | the object itself: the report ends with why; another one: "it cannot be read" | SAME in sense |
| Cloths | number of each .cfg | one number for the whole object | DIFFERS **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): "Cloths in the wind: N in this .cfg, M in all". Seen in the window (`r13_reports`, `o3_farm18`, `o3_farm117`).** |

### The two reports line by line: `package_debug.py`, `anim_debug.py`, `debug_tools.py` beside `desk/missing.rs`, `census.rs`, `health.rs`

First half; the second one, what moves, is "What moves: `package_motion.py` ...". By reading only (2026-12-27, against the main chat's copy for v0.0.11).
The largest difference first. "Debug report" is about one object, "Report for a bug" about the program.

| Line | Python | Rust | |
|---|---|---|---|
| **Report for a bug: each material of the object on show** | triangles, size of the picture, normal and metal map, dye, mean brightness, alpha | only on the page of the parts, not in the report | MISSING. Mended 2026-12-27, in the main chat's build (359 tests of the window passed), not looked at in the window yet: a line for each of the first 200, with the facts of the parts list **Window chat, 2026-12-30: seen in a tour, on a small mod with faults built for it: "12 files, 12 materials, 23,602 triangles" and a line for each with its shader, alpha, pictures and colours.** |
| **Health of the model** (`model_health`), in the log and in Report for a bug | normals, texture corners, flat triangles; no picture; almost black picture (under 12 of 255); picture of 128 px or less; dye; clip without matching joints; a clip that tears the mesh | the first three, in the Debug report | PARTLY. No picture: Mended 2026-12-27, in the main chat's build (359 tests of the window passed), not looked at in the window yet (Debug report, "Materials without a picture"). Black, small, dye, clip and tearing: written 2026-12-27 (`desk/condition.rs`, with four tests), in the main chat's build too, seen 2026-12-30 in tours: a clip that tears the mesh ("Clips that do not fit"), triangles without an area; not seen: black, small, dye |
| Report for a bug: the head | Python, its program, Windows, folder, arguments, process, session, trace | the time | MISSING. Mended 2026-12-27, in the main chat's build (359 tests of the window passed), not looked at in the window yet: version of the program (renderer chat) and of Windows (optimizations chat); the rest is about Python **Window chat, 2026-12-30: seen in a tour, on a small mod with faults built for it: "Anno Asset Browser v0.0.19 diagnostics", "Windows 11 (10.0.26300)".** |
| Report for a bug: "output:" | the folder | – | MISSING. Mended 2026-12-27, in the main chat's build (359 tests of the window passed), not looked at in the window yet: "output:" (optimizations chat) **Window chat, 2026-12-30: seen in a tour, on a small mod with faults built for it: the line stands under that of Windows.** |
| Report for a bug: what is missing of the object | up to 100 rows of parts, 100 of the trace, 40 unresolved | "PARTIAL" or "missing" at the object, in the test of the program | MISSING; the Debug report of the object has them **Written 2026-12-27 by the window chat (its hand-in one, 392 tests; seen in a tour on heavy_06): "what is missing of the object on show:" with the first 100 lines of its Debug report, cut after 3 s for a very large object.** **Window chat, 2026-12-30: seen in a tour, on a small mod with faults built for it: the whole debug report of the object stands in it.** |
| Report for a bug: the driver | name, version, numbers of the last picture | name of the card and its OpenGL version, which holds the driver's number (row "3D view", `CARD` in `app/src/picture.rs`) | DIFFERS: the numbers of the last picture are missing; name and version are there **Window chat, 2026-12-27: written (hand-in two; with a test): a row "Pictures" with how many pictures the object on show had and what the last one and one on average cost the program (`speed.rs` `drawn`, one line in `picture.rs`). How busy the graphics card was is not in it: the program measures that only while the line over the view is on (`CardLoad` in `speed.rs`). Seen 2026-12-30 in a report written by a tour: "Pictures: 3,330 of the object on show; the app worked 1.8 ms for the last one".** |
| Report for a bug: rows shown, paths, readers, sizes of the caches, running process | a line each | files, archives and things of each game | DIFFERS **Written 2026-12-27 by the window chat (its hand-in one, 392 tests; seen in a tour): "running job:", "rows shown:", "cache: folder, N files, B bytes". No readers and no process number: this program has neither.** |
| Report for a bug: controls | the tree of Tk with sizes | each part with place, what it does, text | SAME in sense |
| Debug report: its first line | OK or NEEDS A LOOK with counts | the same; a problem of what moves counts too | MORE IN RUST |
| Debug report: a scan of lights and effects that failed | a problem | lamps that cannot be read are counted, not named | DIFFERS **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): "Lights that cannot be read: N" is a named problem with what it leaves out (`desk/missing.rs`). Their names stand in a part "Lights that cannot be read, by name" (17:56, hand-in two; not looked at in the window yet).** |
| Debug report: "Scene markers: lights=N particles=N" | both | only the effects | MISSING. Mended 2026-12-27, in the main chat's build (359 tests of the window passed), seen 2026-12-30 in a tour: "Lights, with those of the files in it: 13" |
| Debug report: "Placements", "unique models" | two numbers | by kind, and the different meshes | MORE IN RUST |
| Debug report: "Dependencies: name=N" | counts of the collector | – | MISSING; the page Dependencies tells them **Window chat, 2026-12-27: left as it is: Python's numbers are those of its GLB preview, which Rust has not; the Rust report tells placed, drawn and missing in lines of its own.** |
| Debug report: a part without a valid place | number, file, reason, position | file and entry | DIFFERS: no position **Window chat, 2026-12-27: written (hand-in one, in v0.0.13): the reason and the position of each such part (`desk/missing.rs`). Seen in a tour only for an object that has none.** |
| Debug report: shaders without a name | the numbers | the same | SAME |
| Debug report: textures that are not shipped | only normal, metal, rough, height; 8 of them | every kind of picture; 20 | MORE IN RUST |
| Debug report: what is missing | kind, name, how often, status | name, how often; also what only another sequence misses | MORE IN RUST, without kind and status |
| Debug report: hidden by the sequence, skipped on purpose | up to 12 names each | how many wait for a state, how many effects are off | DIFFERS: no names **Window chat, 2026-12-27: written at 17:56 (hand-in two; 403 tests of the app pass, one of them new): a part "Hidden while this plays, by name" with each entry once, its .cfg, its number and the reason, and a part "Effects that are off, by name"; at most 12 of each, as Python (`named` in `desk/missing.rs`, from `Parts.left_out` of the archives chat). Seen in the window, both games (`w10_hidden`, `v2_moves117b`).** |
| Debug report: raw fields of a .prp, materials with C4b | 8 each | – | MISSING; the fields stand at the material, "Details > More" |
| Debug report: files taken in place of others | – | "Taken in place of a file that is not shipped" | MORE IN RUST |
| Debug report: Trace, Generated, collected in, Sources, the .json | yes | – | LEFT OUT: they are about Python's own steps |
| People: head, "Problems", each state with its actors | `anim_debug.py` | `motions.rs` | SAME in sense, see "What moves: `package_motion.py` ..." |

**Seen in the window (W8, part 13; `r13_reports`, 20 steps, 0 wrong, 2026-12-28), heavy_06 (1800) and tavern_01 (117), both reports read whole:** the head with the
version of the program and of Windows, "output:", "Pictures" (2,097 of the object, 0.92 ms for the last), "running job:", "rows shown:", "cache:", the first
100 lines of the Debug report, and in that "Lights, with those of the files in it: 13", "Clips that do not fit: 1", "In the colour of the owner: 2" and "Cloths in the
wind: 0 in this .cfg, 0 in all". `w10_hidden`: "Shown here, in the game only in war: 1" (production_colony03_01) and "by the game's data hidden out of a fight: 16" (roman_tower_01; reworded 2026-12-28, as that rule is INFERRED from the name of the field), ONLY IN RUST.

**Both reports of a real object side by side (W8, 2026-12-28):** the Debug report of Python (written without a window) and ours, for heavy_06 (1800) and tavern_01 (117).

| Line | Python | Rust | |
|---|---|---|---|
| Verdict, sections of the .cfg (Models, Files, Decals ...) | "every placement resolved"; 6, 1, 1 / 2, 191, 2 | "every part was found"; the same numbers | SAME |
| Lights | 13 / 18 | 13 / 18 | SAME |
| Effects | 21 / 17 | 30 / 17 | 21 folds ten equal ones at one point into one; what Python draws is 30 as well: SAME |
| Sequences of the object: loop, length, clips, sounds, condition bits | 1000 and 3000 / one of 8.87 s | the same | SAME |
| What each model plays | parts 2, 5, 6 | the same three clips | SAME |
| People, state Work of heavy_06 | 21 at 21 places | 21 at the same places | who stands there is drawn by lot in both: 9 of 21 the same |
| People, tavern_01, shown and never shown | 90 + 21 = 111 | 82 + 29 = 111, the same number in each group | SAME; which ones stay away is drawn by lot in both |
| Placed | 63 / 104, with the people and what they hold | 23 / 7, the object alone; people have their own part | DIFFERS, on purpose |
| Hidden by the playing sequence | 133, all in the hands of people / 200: the 12 kinds it lists hang on a sequence of the people (184579073), it does not list 65 more | "Waiting for a state": 0 / 0, of the object alone | DIFFERS, on purpose |
| Triangles, clips that do not fit, colour of the owner | - | told | ONLY IN RUST |
| Walk speed of each person, the sequences of each person's own .cfg | told | - | MISSING IN RUST; Inspect tells the sequences when that person is opened |

Not checked: other objects than these two. "Write a report" has a line for each of
the 54 materials with its shader, pictures and triangles; three of them were read.

MISSING IN RUST: no control. What both write into a GLB: under "Export GLB…". Not checked: whether both write the same bytes into a JPG or TGA, and whether Blender really opens behind.

## The frame of the window: menus, status bar, dialogs, keys, what is kept (2026-12-27)

By reading only; nothing was clicked. Python: `app/anno_rda_gui.py` (`_build_menus` 1946, keys 933, `on_close` 2570, `fit_geometry` 398), `ask.py`,
`status_line.py`, `plain_error.py`, `shortcuts_dialog.py`, and the questions of `anno_asset_browser.py`. Rust: `desk/menus.rs`, `desk/mod.rs` (`takes`
860, `opens_any` 2124, `takes_folder` 2135, `closes` 4296), `ask.rs`, `status.rs`, `shortcuts.rs`, `placed.rs`, `extract.rs`, `blender.rs`, `scenes.rs`,
`before.rs`. The keys and windows of the 3D view are left out (another check has them).

### What differs, the largest first

1. **A game that cannot be read.** Python opens a box "The game files could not be read" with the reason (`anno_asset_browser.py:14842`). Rust says
   "… cannot be read: why" at the top right for 8 s, not in the warning colour (`status.rs` `PROBLEMS` has no "cannot"), and the line above the
   list stays at "reading the game's files…" for good (`desk/mod.rs:1999` and `2579`): it looks as if it still worked.
2. **A stop with an error.** Python shows a box, "The GUI stopped with an error.", the error and where the log is (`run_guarded`). In Rust only a
   start that fails has a box (`main.rs`, `window::warn`), without the place of the log. A panic is written into `debug.log`
   (`journal::starts`) and nothing found here shows it. What the user sees then was not tried.
3. **Six boxes are Windows' own** (`tells`, `desk/mod.rs:3569`: `MessageBoxW`): About, "The log was not saved", "The scene was not saved", "The scene was
   not opened", "This scene is for Anno …", "Some objects are missing". So they are light in the dark theme, the heading is the title of the box, and an
   error of Windows stays raw ("(os error 5)"), which `ask.rs` would put into plain words. `chooses(title, text, &["Close"])` would mend all six.
4. **`?` and `/` on other keyboards.** Python takes the letter (`<question>`), Rust the key 0xBF of a keyboard of the USA (`QUESTION`). Where `?`
   is on another key, as on a German one, it does not open the list. The menu entry does.
5. **What the first start takes over from Python** (`before.rs`): not the game folder that was chosen (`install`), the place and size of the window
   (`geometry`, `zoomed`), Details bar, Info, "More options", "More tools", the sections of the exploded card, and of the Extract page "convert",
   "alpha", "delete the .dds", "unpack islands". Counts only for somebody who starts the Rust program for the first time.
6. **Ctrl+F on Extract and Tools:** nothing in Python; Rust goes to the asset list. **Window chat, 2026-12-27: left as it is by the main chat's decision of today.**
7. **Small words:** the button of a notice is "OK" in Rust, "Close" in Python; "Load scene" and "Load Scene"; "Copy last command" answers
   "Copied: …" and not "Command copied". **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): the four boxes at the end of a job have "Close" (`desk/extract.rs` `hears_job`), the box that opens a scene is titled "Load Scene" (`desk/scenes.rs:329`). "command line copied" stays: left by the main chat's decision.**

### Menus

| Menu | Python | Rust | |
|---|---|---|---|
| ☰ (Alt+F) | Find anything…, Open output folder, Choose output folder…, Open Blender project…, four sub menus, Logs, Help, Quit | the same, in the same order, with the same keys beside them | SAME |
| Extract and check (Alt+R) | 13 entries, 3 groups | the same 13 | SAME |
| Games and programs | Choose game folder…, Find installed games again, Locate Blender, rdm4, texconv, FileDBReader | the same | SAME |
| Appearance (Alt+V) | Theme (Dark, Light, High contrast), Larger text, Reset window position | the same, and "A random show for each object I open" | ONE MORE IN RUST |
| Logs | 6 entries | the same 6 | SAME |
| Help (Alt+H) | Read the manual, Keyboard shortcuts, Test the app, Write a report, About | the same, and "What's new" | ONE MORE IN RUST |

There is no bar with File, Edit, Tools and Help in either program: all is behind ☰. No entry of Python is missing.

### Status at the top right

| | Python | Rust | |
|---|---|---|---|
| How long | 8 s; what ends with "…" or begins with loading, decoding, indexing, reading stays until the next | the same | SAME |
| Colour of a problem | eight words ("could not", "was not", "failed", …) | the same eight | SAME |
| Errors of Windows | six kinds in plain words | the same six and their words; numbers 5, 2, 3, 39, 112, 32, 33, 123, 206 in both | SAME |
| Another error | "… (error 995)" | "… (os error 995)" | DIFFERS, tiny **Window chat, 2026-12-27: in the code (joined v0.0.13, read again): "(error 995)", with a test (`desk/status.rs`).** |
| Reading the game | "Reading the game's files: 3 of 40…" | "… …" with the name of the game, no count | DIFFERS, small **Window chat, 2026-12-27: written (hand-in two): "Reading the files of <game>: 3 of 40 …" in the bottom line and "reading the game's files: 3 of 40…" in the list, between the first and the last archive as Python (`News::Reads` in `desk/mod.rs`, from `Game::anew_told` of the archives chat). Not seen in a window yet.** |
| A key while a job runs | "A job is running; press Stop (Esc) first" | the same | SAME |
| No output folder | "No output folder yet; the first extraction makes it" | the same | SAME |
| No log, no object opened | "No problems logged yet", "No asset trace yet: open an asset first" | "No problems logged yet", "Nothing is logged yet: open an object first" | SAME |
| Empty log, file gone, no favorite, scene cleared, undone | five sentences | the same five | SAME |

Compared are the messages of the window itself. Those of opening, drawing and Blender jobs come at other moments in Rust and were not matched one by one.

### Start and switch of the game

| | Python | Rust | |
|---|---|---|---|
| Which game opens | the folder of the last time, else the first that is there (Anno 117 first) | the game of the last time, else Anno 1800, then 117 | SAME after the first start |
| None found | page "No game found", "Choose the folder of Anno 117, 1800 or 2070 (the one with "maindata" in it).", button "Choose the game folder…" | the same page and button, without 2070 | SAME |
| Anno 2070 | in the list | never | left out (the program is for 1800 and 117) |
| A folder "maindata" itself | takes the one above | the same | SAME |
| Two folders of one game | both in the list, with the name of the folder | the same | SAME |
| A chosen folder that the launchers do not name | forgotten at the next start (`refresh_installs` compares it only with those found) | kept for each game ("folder of …") | BETTER IN RUST |

### Questions and boxes

| When | Heading, text, buttons in Python | Rust | |
|---|---|---|---|
| Not a game folder | "This is not a game folder", the path, "A game folder has a folder named "maindata" in it."; Choose another…, Cancel | the same | SAME |
| Game not known | "Which game is this?", "It was not recognised: …"; the three games, Cancel | the same with two games | SAME |
| No game, and a job is asked for | "No game folder is chosen yet", "It is the folder of the installed game."; Choose game folder…, Cancel | the same | SAME |
| No output folder | "No output folder is chosen yet"; Choose folder…, Cancel | never: an empty field means the usual folder | NOT NEEDED |
| Extract everything | "Extract everything?", "The whole game: this is very large and takes a while. Drive C: has … free.", "Into:"; Extract, Cancel | the same | SAME |
| Extract an object | "Extract …?", "With all models and textures it needs, into:"; Extract, Other folder…, Cancel | the same | SAME |
| Close while a job runs | "A job is still running", "… is not finished. Closing the app stops it."; Keep it running, Stop it and close | the same | SAME |
| Blender is missing | "Blender was not found", "This app does not install Blender itself."; Locate Blender…, Open the download page, Cancel | the same | SAME |
| Add-on | "Install the Anno add-on in …?", "Only the add-on is copied. Blender itself is not changed."; Install add-on, Cancel | the same | SAME |
| GLB is written | "The model is exported"; Open folder, Close | the same | SAME |
| Game cannot be read | "The game files could not be read" | no box | 1 |
| Log, scene: not saved or opened, other game, objects missing | five notices with Close | the same words in a box of Windows | 3 |
| About | "An unofficial fan tool. It reads the archives of Anno 117, 1800 and 2070 …" | the version first, 117 and 1800, where "What's new" is; a box of Windows | 3 |
| What's new | none | a window with the change log | ONLY IN RUST |
| Before overwriting a file | the save dialog of Windows asks; an extraction goes by "Existing files" | the same way | SAME |
| Before deleting | nothing is asked in either (clearing the caches, "delete the .dds") | the same | SAME |

Dialogs of Windows (folder, open, save): the titles are the same for the game folder, output folder, log, report of patched files, GLB, Blender project,
checksum file, the four programs and the folders of the checks. All have "All files" too. "Locate …" shows every .exe at once in Rust; Python shows the
wanted one first.

### Keys of the whole window

A key does nothing while one writes into a field, in both, but Ctrl+K, Alt+F, Alt+R, Alt+V (Rust: Alt+H too, when no model is on show).

| Key | Python | Rust | |
|---|---|---|---|
| Ctrl+K | Find anything, also while writing | the same | SAME |
| Ctrl+F | list of assets and its search; in a text its search; on Log the search there; else nothing | the same, but from Extract and Tools it goes to the list | 6 |
| Ctrl+B | list on and off | the same | SAME |
| Ctrl+O, Ctrl+Q | game folder, quit | the same | SAME |
| Ctrl+D | favorite | the same | SAME |
| Ctrl+Z | undo in a scene | the same | SAME |
| Ctrl+C | the picture | the picture; in the table of files the chosen paths | ONE MORE IN RUST |
| Alt+Left, Alt+Right | object before, after | the same | SAME |
| Alt+F, R, V, H | the four menus; H: with the keyboard in the 3D view all parts again | the same; H by whether a model is on show | SAME |
| F1 | manual | the same | SAME |
| ? | list of keys | the same on a keyboard of the USA | 4 |
| F5, F6, F7, F8, F9 | extract, trial run, check, patched files, folder sizes; not while a job runs | the same | SAME |
| F11 | full screen, "Open a 3D model first" | the same | SAME |
| F3, Shift+F3 | only in the window of a report | also in the log and in texts | MORE IN RUST |
| I | info about the object | the same | SAME |
| Esc | hint away, full screen off, else stop the job | hint, full screen, a picture shut, search emptied, a chosen part let go, then the job, then the show skipped | MORE IN RUST |
| Tab, Shift+Tab | from control to control | the same, with a ring around it | SAME |
| Enter in Find a file, Show the layers, search in the log | starts it | the same | SAME |

The window "Keyboard shortcuts" has the same five groups and words; Rust has two rows more ("Esc: Skip the show that plays", "C: Slicing plane").

### What is kept between two starts

Python: `gui.json`, written when it closes. Rust: `program.txt` in the same folder, each change at once, the Extract page when it closes.

| Key in gui.json | Rust | Taken over once from Python | |
|---|---|---|---|
| `install` | `folder of <game>`, `game` | no | 5 |
| `output` | `save to` (empty: the usual folder) | no, on purpose | SAME |
| `theme`, `large_text` | `theme`, `larger text`; without one, as Windows has its text | yes | SAME |
| `stream_files` | `list every file` | yes | SAME |
| `blender`, `rdm4`, `texconv`, `filedb` | the same names | yes | SAME |
| `geometry`, `zoomed` | `window`, `smaller window`; the same rule for a place off the screen | no | 5 |
| `recent`, `favorites` | the same, for each game | yes | SAME |
| `show_details`, `show_about` | `details bar`, `info` | no | 5 |
| `extract_more_options`, `show_expert_tools` | `more options`, `more tools` | no | 5 |
| `card_sections` | `card sections` | no | 5 |
| `extract`: mode, overwrite, profile, ext, skip_ext, verify, dry_run, open_after, changed_only, by_game | all kept | yes | SAME |
| `extract`: convert, alpha, delete_dds, unpack_a7m | all kept; besides them `maps as xml` | no | 5 |
| `controls_hint_shown` | none: how to turn and move stands in the Details bar and in the list of keys; not over the first model | no | belongs to the 3D view |
| `blender_addon` | none: it looks at the add-on itself (`addon` in `blender.rs`) | no | NOT NEEDED |
| `fc_converter` | nothing in `app/` was found that reads it | no | left over |

Only in Rust: v-sync, ground grid, building plot, show at opening, graphics settings of each game, only pictures and their format.
The open page is kept by neither: both begin on Assets. Smallest window: both 1080 × 680, less on a small screen (Python takes the free part of the
screen, Rust the whole). **Window chat, 2026-12-27: out of date, read in v0.0.13: Rust takes the free part too (`desk/mod.rs`, `bars::least_size(&info.free, dpi)`).**

Not checked: how each box looks on the screen, "Reset window position" while the window fills the screen, and the texts of jobs.

## Tooltips, hints, scenes, favourites, drag and drop (2026-12-27)

By reading, and by a script that looked for each text of a Python tooltip in `rust/app/src`; nothing was clicked. Python: `tooltip.py`, `one_line_label.py`,
`anno_rda_gui.py`, `anno_asset_browser.py` (`_bind_tooltips` 3494, `_add_scene_menu` 6653, `_show_message` 14344), `mesh_viewer.py`, `scene_panel.py`,
`scene_layout.py`, `recent_assets.py`. Rust: `desk/hint.rs`, `desk/mod.rs` (`shows_hint` 4030, `asks_object` 4259), `bars.rs`, `pages.rs`, `scenes.rs`,
`arrange.rs`, `marked.rs`, `pulling.rs`.

### What differs, the largest first

1. **A text that is cut cannot be read in Rust.** Windows cuts it with "…" (`ONE_LINE`, `system.rs:285`) and no hint has the rest. In Python the whole text
   comes under the mouse. It counts for the message at the top right (`bars::top`, the label `says`: a long error ends in "…"), both texts of the
   details bar (`bars::details` gives them no hint) and the note over the picture (`note.rs` `lay`: one line; Python breaks the line there).
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, not seen in the window: the message and the details
   bar have it as their hint, the note goes on in a second line.
2. **The notes of the details bar.** Python takes lines that begin with "note:", "visual caveat:", "material caveat:" or "visual warning:" out of the
   line, shows "ⓘ 2 notes" at its right and all of them under the mouse (`_format_preview_info_bar` 3580). Rust has no such label. Which notes
   an object has in Python and Rust does not tell anywhere was not followed.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window (`b1_bars`: "ⓘ 1 note", the note itself as its hint): "ⓘ 2 notes", all of them under the mouse. It counts what
   Rust itself says went wrong, not Python's four kinds of lines.
3. **The hint of a filter that is on** lacks its value: Python "{the whole folder or archive}" and below it "Click to show everything again.", Rust only the
   second line. The button itself shows only the last folders in both.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window on 2026-12-29 (`w6_mended18`, `w6_mended117`): the value stands in the hint.
4. **The hint of the choice of the game:** Python tells the name and the folder of the game once one was chosen there, Rust always "Game shown. Another
   folder: ☰ > Games and programs". Two folders of one game have the folder's name in the list in Rust.
   Mended 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, seen in the window on 2026-12-29 (`w6_mended18`, `w6_mended117`): the hint has name and folder.
5. **A hint goes when the mouse moves onto it** in Rust (it lets the mouse through, `NOT_ACTIVE`); in Python it stays while the mouse is on it. **Written 2026-12-27 by the window chat (its hand-in one, 392 tests; not seen with a real mouse, a tour has none): the hint takes the mouse, stays while it is on it, goes 150 ms after it left both, and at a click.**
6. **Words** ("Hints, word for word"): seven hints say it in other words.

More in Rust than in Python: "Clear" beside Recent; hints for the list of models, the sequences, the states, the ships, the time slider, the ground, the sound
menu and "Look again"; "Copy name" in the menu of the list.

### Hints, word for word

63 texts were looked for (hints, grey words, two names of menus): 54 are the same letter by letter, 9 are not in Rust. Two of the nine are messages and no hints (they name Blender, rdm4 and
FileDBReader as needed for a preview, which Rust does itself). The other seven:

| Control | Python | Rust |
|---|---|---|
| Asset list | "Toggle the in-window asset drawer (Ctrl+B). Closing returns full width to the preview." | "Show or hide the asset list (Ctrl+B)" |
| × of the list | "Close asset drawer (Ctrl+B or Esc in empty search)." | the same as Asset list; Esc is not named |
| Folder | two hints on one field: "Choose a detected folder path …" and "Type a part of the name, …" | one: "A folder with all below it. Type a part of the name, …" |
| Archive | also two; the first says that `data*.rda` is allowed | one, with the star: "A star stands for any letters: data*.rda" (main chat's copy) |
| Sections | "Group a CFG with its models, textures and companions under one row." | "Group the list by the sections of the game." |
| Open cache folder | "The local index and preview cache." | "What the program keeps to start faster." |
| Clear caches | "Clear archive indexes, material maps, … They are rebuilt when needed." | "Empty that folder. All in it is made again when it is needed." |

"Open reports folder" is "Saved HTML reports." in Python and "Saved reports." in Rust. The hint of Show has "Esc skips it." more in Rust. **Window chat, 2026-12-27: the hint of Show has Python's two sentences whole (`desk/hint.rs`), and "Esc skips it." because only Rust has that key. Left as they are: "Saved reports." (Rust writes text, no HTML) and no hint "Group a CFG with its models …" (the hint of Sections says what Rust's list does).**
Put together while the program runs, and the same: the name of the object (its file), Extract ("… in" and the folder), the buttons of the page Tools
("{name}: {button} (F7)"), the state of the four programs (its place or "Not found"), a short name in the start page and in "Arrange scene", "Remove … (Ctrl+Z
brings it back)", goods and textures of the card. The time of a clip: "Frame n of m" is the same; its second line has the name of the sequence and the number
of tracks in Rust, in Python also the seconds, the speed, the scale and "looped" or "once". **Window chat, 2026-12-27: written (hand-in two; with a test): the hint ends with " · sequence 3000 at 1.50x · scale 2.00 · looped" as Python's `_animation_label` (`bars::timed`, from `Plays.timing` of the people chat). Seen in the window, 2026-12-30, both games (`first_plain18`, `first_plain117`: "sequence 251691777 at 0.30x · scale 0.25 · looped").**

Grey words in empty fields: all seven are the same (Search name or GUID; dds,cfg,rdm; zz_patchfiles*; Search parts; Search: a key or what it does; Find in this
text (Ctrl+F); Find a file (Ctrl+F)). When: both after 0.5 s of rest, the next one at once within 0.6 s, with Tab too, away with Esc.

### Scenes

| What | Python | Rust | |
|---|---|---|---|
| Menu of the list | Add to scene (only a .cfg); Scene (n): Show, Arrange…, Save…, Load…, Clear, line, "Undo: …" Ctrl+Z | the same, in the same order | same |
| Without a scene | only Load…, and Undo when there is one | the same | same |
| Undo | 50 steps | 50 steps | same |
| A new object | 2 m right of the last one; without a footprint 8 m wide | the same numbers | same |
| Arrange scene | Object, X, Z, Turn; 8 rows, then it scrolls; names of 28 letters; ±1000 m; 0.7 s pause; Enter, Esc | the same | same |
| Its buttons | Add object…, Line up, Snap to 1 m tiles, Close | the same | same |
| Two of the same object | found by the copy that stands nearest | by its number in the scene | same |

### Favourites and recent

| What | Python | Rust | |
|---|---|---|---|
| Recent | 8 for each game, newest first, after 5 s on show | the same | same |
| When loading takes longer than 5 s | asked again, up to 12 times | the 5 s begin when it is shown | same for the user |
| Favourites | by name, no limit, Ctrl+D and the menus; not listed under Recent too | the same | same |
| Start page | 4 of each, "Favorites · n more with Ctrl+K" | the same | same |
| Take one off | only a favourite, with Ctrl+D | the same, and "Clear" for all of Recent | more in Rust |
| A scene, a Blender project | not kept | not kept, and it says what to do instead | more in Rust |

### Drag and drop

Neither window takes files from outside: no such call is in either (`DragAcceptFiles`, `WM_DROPFILES`, `IDropTarget`, tkinterdnd, windnd). Nothing can be
dragged out of the list in either. What can be pulled is inside the picture, with Shift: an object of a scene (a white line shows the ground it would take; less
than 0.25 m is no move; it ends on whole metres) and a part of a model that is taken apart. Both are the same in Rust. Not a difference, but a wish that
suggests itself: a scene file or a .blend dropped on the window could open.

Not checked: how the hints look, where they stand at the edge of a screen, and the hints of the window "Graphics".

## One voice: words that differ from Python on purpose (W14, 2026-12-28)

All texts of the window were read once in one list. "Object" is what is on show, "image" a file of the game on the page Images, "picture" what the view shows
or saves, "app" this program, "page" one of Assets, Extract and Tools. Three dots stand only where something is asked first. Hints are commands and end with a
full stop. Changed for that, and other than in Python:

| Where | Python | Rust |
|---|---|---|
| Start without a game | "Choose the game folder…" | "Choose game folder…", as in the menu |
| Extract page, Tools page | "More options…", "More tools…" | without the dots: they open on the same page and ask nothing |
| Menu, Tools page | "Profiles" | "Profile sizes", as on the Extract page |
| Tools page | "Report for a bug" | "Write a report", as in the menu |
| Tools page | "Open last asset trace" | "Open last object trace" |
| Extract, its menu | "Only its pictures" | "Only its images" (the kept setting has its old name) |
| Scene, bottom line | "2 assets · … · Shift+drag an asset to move it" | "2 objects · … · Shift+drag an object to move it" |
| Menu of a row | "Use this folder in the Extract tab" | "Use this folder on the Extract page" |
| Test the app | "health check: …" | "Test of the app: …" |
| Tools page, a converter that is not found | "Missing", in red | "Optional", in grey: the app itself works without any of the four (W12) |
| Open in Blender without rdm4 or texconv | refuses, sends to the Tools tab | opens the finished model and says what is missing (W12); also when only texconv is missing, as the add-on would then import the parts without textures |
| Help | the manual is the README beside the app | the manual's page on GitHub, "Report a problem", "Download the newest version" (W13) |
| The bar under the picture | Play or pause alone; one step only by the keys Left and Right | also a button for one step on, that holds there (W17) |
| The asset list | one list of all assets | also "Build menu": the region, its tiers and categories, and the production chains, as `anno_files::build_menu` reads them (W16) |
| Asset list | no build menu | "Build menu" shows it with the game's icons: tiers, what stands in them, and each chain as a graph with arrows; "List" has the same as rows, and a search too (W16) |
| The graph of a chain | none | each icon says how many of it one last building needs; Anno 1800: switches for silo or tractor barn, silo for fertilizer and electricity change the numbers; Anno 117 offers none and says why (W22, `desk/chain.rs`) |
| The card | nothing of the kind | "Materials": how many of them the game itself ships without a texture, in one colour (W23); "Productivity" under "Work area" (W21) |
| Info, card | nothing about the ground of a building | "Stands on", "Comes with", "Modules on" and "Work area" (W16) |
| View | nothing about what belongs to a building | also "Fields and modules" and "Work area and trees", grey with the reason where a building has none (W15, W18) |
| View | - | "Lay out its modules": the user lays them on the build grid of the game (Anno 1800: over the walls), which its rules allow or refuse (`anno_files::plot`; without a radius a module has to touch the building or one that does); R turns by a quarter, in Anno 117 by an eighth, and the grid turns too; "As I laid it out" shows that again; kept in `layouts.txt` beside the settings (W20) |
| Info | only the lines of the entry (GUID, Template, ...) are copied by a click | also the facts above them, as on the card (W19) |

## The list of keys and the settings (2026-12-27)

By reading only; nothing was pressed or clicked. Python: `shortcuts_dialog.py`, `anno_rda_gui.py` (binds from 935, `_hotkey`, `_locate_tool`,
`browse_install`, `refresh_installs`, `apply_theme`, `apply_fonts`, `reset_window`), `mesh_viewer.py` (`_key`, `_numpad_key`), `external_tools.py`,
`anno_asset_browser.py` (`find_blender`, `_list_sideways`). Rust, the main chat's working copy: `desk/shortcuts.rs`, `desk/mod.rs` (`takes`,
`seen_by`, `moves_or_turns`, `keys_of_…`), `camera.rs`, `lighting.rs`, `arrange.rs`, `paper.rs`, `popup.rs`, `find.rs`, `used.rs`, `desk/blender.rs`,
`blender.rs`, `placed.rs`, `installs.rs`. The keys of the whole window and what is kept stand in "The frame of the window".

### The differences, the largest first

"Mended": 2026-12-27, in the main chat's copy, tested by 359 tests of the window and 281 of the files part, not seen in the window.

1. **"/" stood for a place on the keyboard, not for the sign.** Rust took the key beside the right Shift. On a German keyboard that is "#", and
   Shift+7, which types "/", showed the model from the top. Python asks for the sign. Mended, as "?" was before.
2. **Keys that change what nobody sees.** In Rust 5, R, W, O, G, L and N worked also with a table, a text or nothing open: the next model came with a
   wireframe, and G was even kept for the next start. In Python they are keys of the 3D view alone. Mended: only while an object is open there.
3. **Eight things that work and stood in neither list.** 2, 4, 6, 8 turn a little; + and − go closer or away; Alt+R, Alt+V, Alt+H open their menus;
   F3 and Shift+F3 the next or previous find; Tab; Enter in the search opens the first one; Ctrl or Shift and a click choose several; ← → and
   Backspace in pictures. Mended: eight rows more, in the groups where one looks for them.
4. **A game folder that the user had to name was forgotten.** When a folder is not recognised both ask "Which game is this?"; at the next start
   both have forgotten it (Rust kept the folder, not the answer). Mended in Rust.
5. **Shift+F3 in the window of a report went forward**, as in Python; in a text it goes back. Mended.
6. **Two names in the list were not those of the menus**: "Parts and properties" is "Parts and materials" in the menu, "Plain or full shading" is
   "In-game look or plain materials". Mended.
7. **Shift and a digit** still turns the camera in Rust (Shift+1 as 1), Python does nothing. Left: on a French keyboard the digits need Shift.

### A. The rows of the list against what the keys do

| Row | What Rust does | Python | |
|---|---|---|---|
| Ctrl+K, ?, Ctrl+O, Alt+F, F1, Ctrl+Q | as listed | the same | SAME |
| F5 to F9 | as listed; while a job runs a line says so | the same | SAME |
| Esc: stop the job | after hint, full screen, pictures, search and chosen part | after hint and full screen | listed; MORE IN RUST |
| Esc: skip the show | as listed, when nothing else takes it | no such row | ONE MORE ROW |
| Home, F | as listed; after walking in the list by keys Home goes to its top | Home goes to the top while the list has the keyboard | SAME in effect |
| F11, F12, Space, ← →, Ctrl+C | as listed | the same | SAME |
| 1 3 7, with Ctrl | as listed; number pad too | the same | SAME |
| 5, G, W, R, L, O | as listed | the same | 2 |
| . | as listed; number pad too | the same | SAME |
| H, Alt+H | as listed; without a model Alt+H is the Help menu | the same, by where the keyboard is | SAME |
| / | as listed; number pad too | the same | 1 |
| N | as listed | the same | 2, 6 |
| E, C | as listed; nothing without a model | the same | SAME |
| T | as listed; nothing outside the exploded view | the same | SAME |
| PgUp PgDn, with Ctrl | as listed, in the exploded view | the same | SAME |
| Ctrl+F, Ctrl+B, Ctrl+D, I, Alt+← →, Ctrl+Z | as listed | the same | SAME |
| → ← in the list | open, close; then into the group, and back to what holds it | the same | SAME |

No listed key does nothing. The mouse rows (drag, right-drag, wheel, double-click, Shift+drag) were read less closely than the keys.

### B. Keys that mean two things

| Key | First | Second | Which one wins |
|---|---|---|---|
| ← → | group in the list | one frame; the picture before or after | the pictures, then the list if one walked in it last, then the frame |
| Home, PgUp, PgDn | the list | reset the view; next part | the list if one walked in it last |
| C | slicing plane | with Ctrl: copy the picture | Ctrl |
| F | reset the view | with Ctrl: search; with Alt: menu | Ctrl, Alt |
| H | hide the part | with Alt: all parts, or Help | by whether a model is on show |
| Space | play or pause | the button with the ring; the eye of a row | the button or row that has the keyboard |
| Esc | one step back | stop the job, skip the show | the step back, then the job, then the show |

### C. Keys inside panels and small windows, not listed in either

| Where | Rust | Python |
|---|---|---|
| Light panel | arrows, Home, End on the slider pressed last, further with Ctrl; Tab; Enter; Esc | the sliders of Tk; Esc |
| Arrange | ↑ ↓ a step; Tab; Enter; Esc | Enter; Esc |
| Report | Ctrl+F, Enter, Shift+Enter, F3, Esc (first empties the search) | the same |
| Find anything | ↑ ↓, Enter, Esc | the same |
| Menus | ↑ ↓ ← →, Home, End, Enter, Space, first letter, Esc, Alt, F10 | the same |
| List of keys | ↑ ↓ PgUp PgDn, Esc (first empties the search) | the same |
| Tree of parts | arrows, Enter alone, Space the eye | the same |

### D. Settings

Neither has one settings window: they stand in ☰ under Games and programs, Appearance, and on the Tools page.

| Control | Python | Rust | |
|---|---|---|---|
| Choose game folder… | takes `maindata` itself too; two questions: not a game folder, which game | the same, same words | 4 |
| Find installed games again | looks again; the one kept before is chosen | the same; what the user chose comes first | SAME |
| Locate Blender, rdm4, texconv, FileDBReader | kept at once; any program is taken, right or wrong | the same; begins in the folder of the one that was found | SAME |
| Where Blender is looked for | kept place, `BLENDER`, usual folders, PATH; "4.9" comes before "4.10" | the same places; the newest version first | BETTER IN RUST |
| Where rdm4, texconv are looked for | kept place, `RDM4`, `TEXCONV`, `tools/bin`, `tools`, editor extension for rdm4, PATH | the same, extensions of Cursor too | SAME |
| Where FileDBReader is looked for | kept place, `tools/bin`, `tools`, extensions, PATH; `FILEDB_READER` only when extracting | the same, `FILEDB_READER` always | SAME |
| A kept program that is gone | looks at the usual places without a word | the same | SAME |
| Theme: Dark, Light, High contrast | at once; dark without a choice | the same | SAME |
| Larger text | 1.18 times; without a choice as Windows has it | the same | SAME |
| Reset window position | middle of the main screen, 1520 × 960 at most | the same, and no longer over the whole screen | SAME |
| Show at opening | – | on, off | ONLY IN RUST |

Kept: Python writes theme and larger text when it closes, so a crash loses them; Rust writes each at once. Names and what is taken over: the table of this section.

Not checked: the number pad without Num Lock, keyboards other than those of the USA and Germany, and anything in the running window.

## The settings of the shaders, name by name (2026-12-26)

Compared: the 501 `u_` names that Python sets with the 609 names (settings, pictures, buffers, columns of the corners) that 102
shader files of `rust/render` declare; every one was looked up: who writes it in Rust, with which meaning. Then twelve objects of
both games were drawn (`ANNO_TELLS_UNSET=1` makes the program list what the card reads and nobody set): 132 programs, 419 names;
372 of them were set somewhere, 47 never. Only the differences:

| Names | What it is |
|---|---|
| `u_frame_seconds` | was missing: smoke and fires did not feel the blast of a show. Mended |
| the whole light in the shader that writes only the normals (Anno 117) | was read, with no map of the sun there yet (the driver warned). Cut out of that shader |
| `u_piece_ranges`, `_frames`, `_signs`, `_turns`, `_repeat`, `_position`, `_rotation`, `u_pieces_on` | never set, on purpose: here pieces fly on bones (`flying.rs`, `thrown.rs`) |
| `u_ground_offset` | never set, on purpose: a model is read again when its ground moves |
| `u_mr_packed` | never set, on purpose: only a foreign glTF has it |
| `u_debug_albedo` | Python's own diagnosis, not moved |
| `u_glow_map` | here the glow is read from the normal map, as the games do it (`u_glow_in_normal`) |
| `u_light_vp`, `u_shadow_bias` | set only where the sun has one map without parts (`sun.rs`), else by the pass that draws the map |
| `c...RW`, `o_...` (15) | pictures that a shader writes into; their places stand in its text |
| `u_has_ao`, `u_fade_range`, `u_has_alpha_fade`, `u_window_*`, `u_world_*`, `u_edge*`, `u_parallax*`, `u_material_blend*`, `u_ripple_*`, `u_wind_*` | set with the material or the plant that has it (`layered.rs`, `looks.rs`), 0 for all others |
| `u_pick*`, `u_plan*`, `u_slice_edge`, `u_ground_box`, `u_ground_corners`, `u_shift`, `u_side`, `u_water_caustic*` | set only while that is shown (picking, a plan, a cut, the corners of a plot, a trail, waves) |

## The start files (`presets/`, `scripts/`, `launcher.*`, `anno-rda-gui.cmd`)

Compared by reading, 2026-12-26. They only start Python, so they go together with it. What takes their place in
`tools/bin/anno_asset_browser.exe` (`<game>`: 117, 1800 or a folder); all of it is a button of the window too:

| File in `presets/windows` (the same in `linux`) | Rust |
|---|---|
| Extract Anno 117, Extract Anno 1800, Extract this game | `--extract <game> <folder>` |
| Extract for Blender (opens the window), Extract all Blender assets | the page Assets; `--extract <game> <folder> --profile blender` |
| Extract patch changes | `--extract <game> <folder> --changed` |
| Show load order, Show profiles, Show sizes | `--ask order`, `--ask profiles`, `--ask sizes <game> 2 30` |
| Find an asset, Inspect a path | `--ask find <game> <text>`, `--ask layers <game> <file>` |
| Check archives | `--ask check <game> 3` |
| Show overwrites | `--ask overwrites <game> <page.html>` |
| Verify extraction | `--ask folder <game> <folder> --report <file>` |
| Check Blender files | `--ask lost <game>` |

Not there: the numbered menu in a terminal (`console-menu`), the double click on a ready-made file, and Linux/macOS (the Rust
program is for Windows). `find-python.cmd` is not needed any more.

## The Python scripts under `tools/dev` (F50, 2026-12-29)

**Taken out on 2026-12-29:** the 13 of the advice below. `film/encode.py` and `anno1800_radius_uncap.py` are left (the first went on 2026-12-31: `anno_film`). Of the tests, `test_test_places.py`
went whole; `test_debug_summary.py` and `test_debug_traceability.py` keep what they test of `app/`. "Starts it": looked for in the sources of Rust and Python, the start files, the tests and `.claude/`.
No program, start file or hook starts any of them; the README of `tools/dev` and `AGENTS.md` (section 8, `python -m tools.dev.tracing`)
name them. All but the first, `anno1800_radius_uncap.py` and `debug_summary.py` drive the Python program and mean nothing without it.

| Script | What it does | Rust part today | Starts it | Left without it |
|---|---|---|---|---|
| `film/encode.py` | joins numbered pictures into one H.264 video, inside Blender | none | nobody, by hand | **in Rust since 2026-12-31**: `rust/export/src/bin/anno_film` (Media Foundation). The pictures come from `--record <folder> --sheet` |
| `film/film.py` | records the showcase of the Python window, with captions | pictures of any second: `--check --record --show` | nobody, by hand | captions over the pictures |
| `film/tile.py` | puts a test window into a free quarter of the screen | `app/src/test_place.rs` (`--test`) | `film/xvbase.py` | nothing |
| `film/xvbase.py` | opens the Python program for still pictures | `--check` | `film/film.py` | nothing |
| `tracing/__main__.py` | plays shows in the Python window and records them | `--check --record`, `--sheet`, `--limit`, `--speed` | nobody, by hand | nothing |
| `tracing/driver_log.py` | the messages of the graphics driver | `app/src/driver_log.rs` | `tracing/recorder.py` | nothing |
| `tracing/others.py` | how much of the processor other programs use | `app/src/others.rs` | `tracing/__main__.py` | nothing |
| `tracing/places.py` | gives each test its part of the screen | `app/src/test_place.rs`, the same locks | the others here; `tests/test_test_places.py` | nothing |
| `tracing/recorder.py` | writes down every picture and marks what goes wrong | `app/src/recorder.rs`; freezes of the window: `trace.rs` | `tracing/__main__.py` | nothing |
| `tracing/screen_times.py` | starts `anno_screen.exe` and listens to it | `rust/screen`, which ends by itself with `<window> <seconds>` | `tracing/`; by hand | nothing |
| `tracing/small_look.py` | small copies of the pictures | `recorder.rs` reads the picture itself | `tracing/recorder.py` | nothing |
| `tracing/window.py` | a strip and a panel over the test window | `--test` and the line of speeds (`speed.rs`) | `tracing/__main__.py` | nothing |
| `debug_summary.py` | the problems of the logs, each kind once | `desk/grouped.rs`, `desk/health.rs`; `--ask problems` | by hand; `tests/test_debug_summary.py` | `--json`, which nothing reads |
| `anno1800_radius_uncap.py` | takes the limit of 30 off the radius in the running game | `tools/dev/anno_radius.exe`, the same 16 places | nobody, by hand | nothing, but the Rust one was not tried in a running game |
| `verify_static_render.py` | checks the pictures that the Python program lets Blender make | the same test of a picture in `app/src/blender.rs` | nobody, by hand | its four test files lie in `reports/` only |

**Advice.** Can go with their two tests: the eight of `tracing/`, `film/tile.py`, `film/xvbase.py`, `film/film.py`, `debug_summary.py` and
`verify_static_render.py`; with them the names in `AGENTS.md` and `tools/dev/README.md`, and the remarks in `rust/app` that name the Python
file. Wait: `anno1800_radius_uncap.py`, until `anno_radius.exe` was used once in the running game. Done on 2026-12-31: `film/encode.py` is `anno_film`. It was the
only one that did something no Rust part did; Windows writes the video (Media Foundation), without a new crate.

## Missing (1)

| File | What it does |
|---|---|
| `tools/blender-scripts/studio_worlds_from_blender.py` | the generator of the studio worlds and pictures; runs inside Blender (bpy), so it can only be Python: ask the user |

## Partly there (10)

| File | Rust | What is missing |
|---|---|---|
| `app/cloud_shadow_1800.py` | files/src/cloud_shadow_1800.rs, app/src/cloudy.rs | nothing against Python, read side by side 2026-12-26: the dust of the shows, smoke, fires and the guns' smoke are one list and one draw (picture.rs, `particles.draw`), whose shader takes the clouds (particles.frag, `cloud_shadow`; numbers from `Cloudy::for_smoke`), as gl_particles.py does; earth.frag and scars.frag take them too. Seen 2026-12-27: `heavy_06.cfg` with the clouds' shadow on its smoke and without (`--still smoke`): 0.89 and 0.15 % of the dots differ in two views, at most 8 of 255; the same twice: 2 dots by 1. Bit 18 of +0x310, which leaves the clouds out, is UNKNOWN. Python has the drift of y and z swapped: 0x141e9e5c6 to 0x141e9e6b6 |
| `app/effect_only.py` | app/src/smoke.rs (`repeats`, `reach`), model.rs (`is_effect`), nothing.rs (`own_box`) | nothing: streams and trails count along their whole way since 2026-12-26 (compiled, not seen in a picture yet); a picture counts as a square of its longest side |
| `app/anno_asset_browser.py` | app/src/desk/{mod,list,leads,filters,find,menus,images,texts,readable,colored,owner,listen,sounds,about,card,used,tree,outline,missing,export,blender,projects,scenes,arrange,extract,pictures,marked,caches}.rs; app/src/{shelf,cast,model,figure,choice,plays,living}.rs; files/src/{catalogue,names,parts,mounts,ships,facts} | Binary tag files (.a7tinfo, .data, binary .prp) open as a tree since 2026-12-26 (desk/tagged.rs; seen in the window with one .a7tinfo of Anno 117, 457 lines; not tried: Anno 1800, gamedata.data; a binary .prp ships in neither game, all 3,405 are text; values in hex, as in FileDBReader's fctohex). Left out on purpose: the guesses by like names for animations (nothing.rs and motions.rs say what the .cfg files say) and the cache of still pictures. All texts of the window were compared by a script on 2026-12-26; open: trying each button in the window |
| `app/anno_rda_extract.py` | files/src/{archive,which,game,filedb}.rs; files/src/extract/*; files/src/inspect/*; export/src/{images.rs,patched/*}; app/src/desk/{command,asked,report,when,patched,checks,extract}.rs | Everything that a button or menu of the Python window starts is there. Of the words of the command line that no button uses, three are being built and one waits for the user: the table "The words of `app/anno_rda_extract.py`" below. **Open:** Anno 2070 / RDA V2.0 / XOR-encrypted blocks (--game 2070; asked the user); convert_island_xml/--filedb-reader (gamedata.data, rd3d.data to XML for the add-on's island import, by FileDBReader and its two schemas: neither is on this PC, so Python wrote none here either and it cannot be tried; the window shows both files as a tree); --json for the questions; a binary .prp is not followed for dependencies (none ships). **Since 2026-12-26, 19:55:** --folder, --without, --type, --without-type, --archive, --without-archive, --min-size, --max-size, --newer-than, --older-than, --files-from, --folders-from, --profile, --changed also for the questions `folder`, `sizes`, `find`; --drop is --strip-prefix, --keep-empty, --force is --force and --no-space-check; `--ask folder ... --quick --report <file> --manifest` (--manifest: only what that extraction wrote itself; tried: 315 files, one taken away is named); `profiles` says what each takes (--long). **Under other names:** --changed-by is --changed --archive, --pattern-file is --folders-from, --from-archive/--to-archive are --after/--until, --max-errors is --stop-after, --fail-fast is --stop-after 1, --tombstones ignore is --keep-deleted, --preserve-mtime is --keep-times, --unpack-a7m is --islands, --per-archive the same, info is `--ask info`, stat is `--ask layers` (--save: save-versions, --diff: versions), overwrites --trace is `--ask layers`, blendercheck without --dir is `--ask lost`. **Left out on purpose:** --jobs, --buffer, --progress, --quiet, --color, --no-cache, --texconv, -v (how Python worked); --strategy index (`--ask index` shows that both views are the same); --manifest/--no-manifest, --log/--no-log (both files are always written beside the extraction); hash --algo md5/sha256 (sha1 is what the page writes and reads); limits of the overwrite report (--focus, --csv, --no-html, --html-limit, --image-*, --diff-*: its page has all, with a download button) |
| `app/clicked_place.py` | app/src/naming/clicked.rs (`placement`: the nearest triangle, since 2026-12-26) | `_at_rest`: written on 2026-12-26 (`Clues::stands`, by the strongest joint of each triangle), its unit test passes. The card itself was seen in the window (theatre, 117: "Placed by theatre_01.cfg"), but not yet for a moving part that several entries share; read side by side on 2026-12-26: the same |
| `app/gl_gun_ground.py` | app/src/guns.rs; render/src/earth.rs, figure_shadow.rs | one of the two pictures under the harbour gun of 1800: harbor_06_ground_plane.rdm is drawn, the DECAL harbor_06_ground_connection (4.5 m wide) was left out by figure.rs. Mended, in the project since 2026-12-27 01:57, looked at from four sides |
| `app/gl_particles.py` | render/src/particles.rs | particles of the water, which Python leaves out too. They draw waves and foam into the water and not into the air: 1800: 7 of 307 effects have nothing else and 4 partly, 13 of 470 materials; 117: 15 of 417 and 4, 22 of 639. One would see the waves at the bow and the splash rings of ships, where there is water (`anno_research both sweep effects`, 2026-12-26). Fewer particles from afar (117) is in (`Afar`); seen 2026-12-27: smoke of `food_bakery` by day at 3840 x 3840 from about 10, 25 and 45 m, with and without (`--still afar`): 0.00, 0.81 (at most 88 of 255) and 0.29 % (at most 95) of the dots differ, the same twice 0.00 %; from 45 m the smoke is thinner with the rule. Sun and cloud shadow on smoke: in since 2026-12-26 07:33 |
| `app/particle_scene.py` | files/src/particle_rules.rs, app/src/smoke.rs | DistanceFade of Anno 117: in the sources on 2026-12-26 (`ParticleRules::fade`, read from the text of the shader; 10 materials; seen 2026-12-26: dust_falling_01.cfg, about 1.2 km across, is all but gone from as far as the viewer opens it, as the shader says beyond 500 m). Waves of air are built: `Kind::Bends` in render/src/particles.rs, shaders/bends.frag, drawn by picture.rs before the smoke; seen 2026-12-27 on the charcoal burner of 117, with and without |
| `app/rdm_skin.py` | files/src/skeleton.rs, app/src/figure.rs, moves.rs | nothing of _spring_step that is seen: one light of a portrait of Anno 117 (portrait_light_unrest_scene.cfg) has it. PROVEN 0x1423188f0: it feels for the ground with a ray (0x142318af6); without a world (0x142318ac2, 0x142318acf) **[Job 246, confirmed 2026-12-31 for Anno 117: ray/world checks/miss branch re-read; phase `phi - dot/SpringOffset` wrapped 2π (fmod `0x1451e0328`), twist -phi about normalized axis; axis identities down/X/Z INFERRED; config SpringEnabled +0x48, SpringMin +0x4c, SpringMax +0x50, SpringOffset +0x54; no velocity/dt; see rendering-and-materials.md Job 246]** or a hit (0x142318afd) its place stays, as in the viewer. UNKNOWN: whether the game has ground under a portrait; not built: the turn about its own z axis as it travels (0x142318d45 to 0x142318efd). What turns towards the camera is in files/src/turning.rs, lamps and effects on a turning part in app/src/figure/hook.rs. Since 2026-12-26 (steady colours: `Part::shade`, seen on the pennant of small_feedback_boat_06; colours on props, E42: rust/files/src/tone.rs, in the window and in a GLB; `Figure::colored`, `v_colored` of the scene shaders; Anno 1800 only): the colour that a COLOR_TRANSFORM gives a part (17 parts of Anno 1800: destruction_03.cfg, dm_propaganda_impact_01.cfg, dm_propaganda_impact_02.cfg, dropgood_parachute_supplies.cfg, dropgood_parachute_water.cfg, factory_04.cfg, factory_colony_01_05.cfg, projectile_bomb_01.cfg, projectile_cannon_modern_01.cfg, projectile_cannon_modern_small_01.cfg, projectile_howitzer_01.cfg, projectile_howitzer_02.cfg, projectile_howitzer_03.cfg, projectile_mortar_01.cfg, small_feedback_boat_06.cfg; none of Anno 117). Parts that wait for a state: 9 of 9 that change on 3 objects as in Python; an Anno 1800 mesh shows until its share is 0, in Python until 0.5 |
| `tools/dev/tracing/__main__.py` | app/src/main.rs (--show <name> [second], --check, --times) | nothing since `--speed` is there (2026-12-29: recorder.rs). Recording without a window since 2026-12-26: `--check --record <folder> --sheet <seconds> --limit <seconds> --show <name>` (recorder.rs, sheet.rs) |

### The words of `app/anno_rda_extract.py`, one by one (2026-12-27, 03:30)

Read from its argument parser (line 5882 on) beside `desk/command.rs`, `desk/asked.rs`, `files/src/extract` and `files/src/inspect`; nothing was
run. Left out: `--game 2070` (the user decides). 

**Commands.** extract: `--extract <game> <to>`; order, list: `--ask order`; info: `info`; profiles: `profiles`; find: `find`; stat: `layers`;
check: `check`; hash: `write-sums`, `verify-sums`; verify: `folder`; sizes, du: `sizes`; overwrites: `overwrites <to.html>`; diff: `index`;
blendercheck, blender-check: `named <folder>`, and `lost` for the whole game.

**There, by the same or another name**

| Python | Rust |
|---|---|
| `--version` | the same |
| `--game`, `--game-dir` | the word behind `--extract` or behind the question: 1800, 117 or a folder. It has to be said; Python looked for a game itself |
| `--order` index, name, numeric | the same for `--extract`; without the word still numeric, with the second bundle of the Optimizations chat as the game |
| `--json` | the same for `--extract`; for the questions: missing 1 |
| `--include`, `--pattern-file` | `--folder`, `--folders-from` |
| `--exclude` | `--without` |
| `--no-cache` | `--without filebrowsercache` (Python: the same thing in short) |
| `--profile`, once | the same; several: missing 2 |
| `--ext`, `--skip-ext` | `--type`, `--without-type` |
| `--min-size`, `--max-size`, `--newer-than`, `--older-than`, `--files-from` | the same |
| `--archives`, `--skip-archives` | `--archive`, `--without-archive` |
| `-o`, `--out` of extract | the second word behind `--extract`; it has to be said, so `-y`, `--yes` has nothing to ask |
| `--per-archive` | the same, as a switch: the folder is the one that is extracted into |
| `--changed-only` | `--changed` |
| `--changed-by` | `--changed --archive <name>` |
| `--strip-prefix` of extract, verify, sizes | `--drop` |
| `--from-archive`, `--to-archive` | `--after`, `--until` |
| `--dry-run` | `--trial` |
| `--limit` of extract, `--sample` | the same |
| `--overwrite never`, `--resume`; `--overwrite newer` | `--keep`; `--newer`; always is what it does without a word |
| `--tombstones delete`; `ignore` | what it does without a word; `--keep-deleted`; `report`: missing 3 |
| `--keep-empty` | the same |
| `--preserve-mtime` | `--keep-times` |
| `--unpack-a7m` | `--islands` (with the XML: `--islands-xml`), always into `_a7m`; another folder: missing 4 |
| `--convert-to` png, jpg, bmp, tga; `--convert-alpha`; `--delete-dds` | `--convert`; `--alpha`; the same (jpeg is jpg) |
| `--deps`; `--deps-quality` high, medium, low, all | `--object`; `--textures` full, medium, small, every |
| `--no-space-check`, `--force` | `--force` |
| `--max-errors`; `--fail-fast` | `--stop-after`; `--stop-after 1` |
| `--open` of extract | the same |
| `--verify-after` | `--verify` |
| `--list-profiles`; `--estimate`, `--long` of profiles | `--ask profiles`: always with the amounts and what each takes |
| `--counts` of order, list | always there |
| `--layers`, `--limit` of find | always there; the second word, `find <name> [most]` |
| `--save`, `--diff` of stat | `save-versions <file> <to>`; `versions <file>` |
| `-d`, `--dir` of stat | `--ask folder <game> <extracted> --file <name>` |
| `--dir` of blendercheck | `named <folder>` |
| `--deep`; `--chain` of check | `check [files of each]`; `budget` |
| `--check` of hash | `verify-sums <folder> <file>` |
| `--dir`, `--quick`, `--manifest`, `--report` of verify | `folder <extracted>`, and the same three; `--quick` compares the sizes too |
| `--against` with `--hash` | `folders <newer> <older>`: always every byte |
| `--depth`, `--top` of sizes | `sizes [depth] [most]` |
| `--estimate` of info | `sizes` with the same words for files |
| `--html`, `--trace`, `--content-diffs`, `--visual-diffs` of overwrites | the file behind `overwrites`; `layers <file>`; both always written |

**The ten that were missing, and what becomes of them** (agreed with the main chat, 2026-12-27; "being built" is not in the project yet)

| Nr. | Word | What it does | What becomes of it |
|---|---|---|---|
| 1 | `--json` for the questions | the answer for another program | not needed: only a program reads it |
| 2 | `--profile` several times, also `a,b` | the files of all of them together. In Rust the last one wins **without a word**: `--profile ui --profile islands` gives only islands | being built: they are joined |
| 3 | `--tombstones report` | names what a patch took away and leaves it in the folder; `--keep-deleted` leaves it and says nothing | not needed: `--trial` counts it |
| 4 | `--unpack-a7m <folder>` | the insides of the maps into another folder | not needed: move `_a7m` |
| 5 | `--filedb-reader` | gamedata.data and rd3d.data of the maps as XML for the import of islands in Blender | done 2026-12-29: `--islands-xml`, and a switch on the Extract page |
| 6 | the words for files with blendercheck, check, hash, info, overwrites, diff | the question only about some files or archives; Rust says no to them, except for `folder`, `sizes`, `find` | not needed: `named` for one object is `object <cfg>`, the others are about the whole game |
| 7 | `--list-installs` | all games of the series that it found | being built by the main chat |
| 8 | `--with-sidecar` of hash | sums also for `_a7m`; Rust leaves that folder out and does not say so | not needed; being built: a line that says so |
| 9 | `--quick`, `--report`, words for files with `--against` | two folders by names alone, the differences as a file, or only a part | not needed: the page Tools asks for all |
| 10 | `--report` of diff | where both views differ, as a file | not needed: they do not differ in either game |

**Not needed: how Python worked, or one fixed way in Rust.** `-q`, `--quiet`, `--color`, `--progress`, `--progress-files` (for the Python
window), `--jobs`, `--buffer`, `--texconv` (it lies in `tools/bin`), `-v`, `--verbose` (faults are always told); `--strategy index` and `--compare`
(both views are the same); `--manifest <file>`, `--no-manifest`, `--log`, `--no-log` of extract (always beside the files); `--algo`, `--out` of
hash (sha1, `_checksums.sha1`); `--out` of info (an extraction looks for room itself); `--limit` of the other commands (20 are named);
`--diff-lines`, `--diff-max` of stat (160 lines, 2 MB); of overwrites `--no-html`, `--open`, `--top`, `--focus`, `--csv`, `--html-limit`,
`--image-files`, `--image-max`, `--diff-files`, `--diff-lines`, `--diff-max` (the page has everything, with a download).

## Not needed any more (83)

| File | Why |
|---|---|
| `app/kept_programs.py` | kept one driver-made program in a file to save a quarter of a second at the start; the Rust window starts without that wait, and the driver keeps its programs itself |
| `tools/dev/film/film.py` | records a showcase video by driving the Python window; it goes with that window. The Rust program makes pictures of any second itself (`--check`, `--show`, `--second`) |
| `tools/dev/tracing/window.py` | strip and numbers over a test window of the Python program; it goes with that window. Rust: `--test` (app/src/test_place.rs) and the line of speeds (app/src/speed.rs) |
| `app/card_busy.py` | timing aid for frame_passes.py, needed because Python fed the card late; app/src/trace.rs times the card without it |
| `app/check_marks.py` | ttk element drawing; the Rust window draws its own controls (app/src/desk/part.rs) |
| `app/cloth_worker.py` | Python speed trick (cloth on a worker) |
| `app/columns.py` | Pillow speed trick for Python arithmetic |
| `app/compiled_mesh.py` | hands columns to the Rust DLL from Python |
| `app/crowd_reach.py` | speed trick for framing |
| `app/depth_groups.py` | GL batching speed trick; render/src/gather.rs batches in its own way |
| `app/figure_loading.py` | loader for Python figures; app/src/guns.rs and burn/troop.rs load their own |
| `app/figure_steps.py` | DLL wrapper |
| `app/first_picture.py` | speed preparation of the Python viewer |
| `app/first_stage.py` | shows the building before its people because Python loads crowds slowly |
| `app/first_tables.py` | read-ahead because Python reads the tables slowly |
| `app/gl_ahead.py` | speed trick for Python (records material settings ahead); Rust draws from render/src/table.rs |
| `app/gl_calls.py` | how Python calls the driver (GIL) |
| `app/gl_least_alpha.py` | speed trick only (solid shadow for textures that cut nothing); picture is the same |
| `app/gl_material_states.py` | speed trick for Python (send only changed settings); Rust: render/src/table.rs |
| `app/gl_particle_rows.py` | speed trick for Python (settings of all draws as one table) |
| `app/gl_surface.py` | Tk drawing help; the Rust window has its own surface |
| `app/gl_thin_layer.py` | speed trick only (dust clouds drawn smaller); Rust draws them full size |
| `app/glb_pieces.py` | memory trick for Python's viewer |
| `app/index_store.py` | Python cache of the archive index (packed/unpacked/suffixes); Rust opens the archives itself (files/src/game.rs) |
| `app/joined_triangles.py` | call into crowd boxes.rs/joined.rs plus Python fallback; app uses anno_crowd::boxes |
| `app/kept_corners.py` | speed trick for Python unpacking |
| `app/label_places.py` | ctypes wrapper of crowd/src/labels.rs; app/src/naming/beside.rs calls it directly; read side by side on 2026-12-26: the same |
| `app/lamp_steps.py` | DLL wrapper |
| `app/late_picture.py` | Tk helper: picture into a label when read; desk/icons.rs does it its own way |
| `app/mesh_corners.py` | speed helper for Python |
| `app/model_triangles.py` | Python vertex data structure |
| `app/moving_pieces.py` | Python wrapper that hands the exploded view to crowd motion.rs; rust/app drives it directly (opening.rs, moves.rs) |
| `app/named_surface.py` | wrapper of crowd names.rs; rust/app uses crowd/src/surface.rs |
| `app/one_line_label.py` | Tk label class; Rust cuts text itself (desk/look.rs cut, desk/outline.rs fit_middle) |
| `app/owner_steps.py` | speed wrapper of picture/src/owners.rs; rust/app moves lamps and effects with people by app/src/figure/hook.rs |
| `app/package_parts.py` | Python cache so a mesh is converted once |
| `app/particle_steps.py` | DLL wrapper |
| `app/parts_worker.py` | second Python process for speed |
| `app/passing_triangles.py` | speed/memory helper for Python loops over triangles |
| `app/piece_rows.py` | wrapper of crowd/src/rows.rs; app/src/moves.rs uses it directly |
| `app/pose_steps.py` | 10 Hz stepping, a Python speed trick |
| `app/pose_tables.py` | GPU posing tables for Python; rust/app poses on CPU threads |
| `app/quick_load.py` | handles Python's garbage collector |
| `app/rdm4_textures.py` | cache for rdm4's PNGs; export/src writes GLB itself |
| `app/rdm_multimesh.py` | works around rdm4; Rust reads all mesh records itself (rdm.rs) |
| `app/rust_billows.py` | calls the Rust libraries from Python |
| `app/rust_breaking.py` | calls the Rust libraries from Python |
| `app/rust_camera.py` | calls Rust from Python (note: inside flight is not reached in rust/app, see open_middle) |
| `app/rust_debris.py` | calls Rust from Python (note: effects/src/debris.rs is not used by rust/app; debris.py itself is another list) |
| `app/rust_effects.py` | calls the Rust libraries from Python |
| `app/rust_flight.py` | calls the Rust library from Python |
| `app/rust_library.py` | calls the Rust libraries from Python |
| `app/rust_names.py` | calls the Rust libraries from Python |
| `app/rust_png.py` | calls the Rust libraries from Python |
| `app/rust_shards.py` | calls the Rust libraries from Python |
| `app/rust_textures.py` | calls the Rust library from Python (files/src/bc7.rs) |
| `app/rust_through.py` | calls Rust from Python (note: look_for_way is never called by rust/app, so effects/src/through.rs is unused there) |
| `app/shared_geometry.py` | memory layout of the Python model; Rust has its own (app/src/model.rs, places.rs) |
| `app/shared_parts.py` | memory saving for Python conversion |
| `app/shipped_picture.py` | holds a DDS for the Python GL path; render/src/textures.rs loads them itself |
| `app/ships_1800.py` | catalogue.rs lists every asset under its own name, so ships are found (a "Ship static" entry may still be listed) |
| `app/sound_decode_worker.py` | not needed: Rust decodes on a thread of its own (sound/src/player.rs); read side by side 2026-12-26 |
| `app/target_size.py` | Tk style padding; Rust sizes its own controls |
| `app/thread_watch.py` | watches Python's threads for the Python frame trace |
| `app/tree_style.py` | ttk style of the lists; Rust draws its own |
| `app/triangle_blocks.py` | speed helper for Python search over triangles |
| `tools/__init__.py` | empty Python package marker |
| `tools/audits/__init__.py` | Python package marker |
| `tools/audits/audit_app_dependencies.py` | audits the Python app's own resolver (Python code) |
| `tools/audits/audit_common.py` | helper of the Python audits only; Rust has files/src/game.rs |
| `tools/audits/audit_package_rdm.py` | audits the Python package builder with rdm4; the Rust program reads .rdm itself |
| `tools/audits/audit_rdm_categories.py` | `anno_research both sweep meshes <game> <out.tsv>` (research/src/sweeps.rs) reads every shipped .rdm: 2026-12-26 117 52,496 and 1800 23,790, three cannot be read, none of which a .cfg names (reed_02.rdm of 117 is damaged; stadium_fence_lod4.rdm of dlc11 and rdm/weaving_machine_simple_idle_01.rdm are empty). Its groups of rdm4 failures are not needed |
| `tools/audits/crosscheck_code.py` | reads Python/C# source for the cross-check; research/src/proof.rs reads the Rust code for addresses |
| `tools/dev/audit_blender_bundle.py` | audit of the Python bundle staging code |
| `tools/dev/audit_cloth_1800.py` | `anno_research both sweep cloth <game> <out.tsv>` steps every cloth of a .cfg for two seconds in wind: 117 539 and 1800 1,236; what is held stays, except where a mast pushes it (79 and 296 meshes). 7 begin anew: a tent 3.12 times as large as its .rdm, as in the game |
| `tools/dev/audit_mesh_coverage.py` | `anno_research both sweep materials` counts every kind of entry that names a .rdm in all .cfg files and lists those that are not drawn: none in either game (MODEL, CLOTH, ANIMATION only). The kinds in .ifo files are not counted |
| `tools/dev/audit_shader_coverage.py` | `anno_research both sweep materials` counts every ShaderID with the effect that draws it, and lists those without one: none in either game (19,444 and 7,927 .cfg files) |
| `tools/dev/film/encode.py` | replaced on 2026-12-31 by `anno_film` (Rust, without Blender) |
| `tools/dev/film/tile.py` | places a Python test window; superseded by tracing/places.py |
| `tools/dev/film/xvbase.py` | opens the Python app for before/after stills; app/src/main.rs --check draws a picture without a window |
| `tools/dev/verify_static_render.py` | end-to-end audit of the Python still-picture render and its PNG validator |
| `tools/project_paths.py` | only finds the project root for the Python tools and app/debug_tools.py |
| `app/rdm_glb_colors.py` | only the Python viewer read these colours from a GLB; Blender does not |

## Run inside Blender: stay Python (70)

`app/`: `blender_check.py`, `blender_glb_images.py`, `blender_preview_utils.py`, `blender_project.py`, `blender_rock_stone.py`, `blender_viewport.py`, `debug_tools.py`, `glb_io.py`, `node_program.py`, `open_model.py`, `open_project.py`, `render_model.py`. `debug_tools.py` and `glb_io.py` also serve the Python program.
The Rust program takes them from **`tools/blender-scripts/`** since 2026-12-26, so nothing of it needs `app/` any more: the same
files, but `debug_tools.py` is a short one that only writes into the logs (the old one reached 536 files of `app/`). A change goes into
both places until the Python program is gone. Tried by hand in Blender 5.3.1 with a small GLB without textures: draw, open, save,
open again, check: no problems. "Check the object in Blender" of the Rust program ran with them at 09:56 on coast_oysters.cfg (117): 23 of 23 parts, 31 of 31 pictures, opened, saved, opened again and exported in 10.7 s. "Still picture (Blender)" ran too. Not tried from there: "Open in Blender", `open_project.py`, Anno 1800.
All keys of the window and of the 3D view compared by reading both programs (2026-12-26, 10:38; `anno_rda_gui.py`, `mesh_viewer.py` `_key` and `_numpad_key`, `scrub_bar.py`, `popup_menu.py` against `desk/mod.rs`, `camera.rs`, `ring.rs`, `popup.rs`): one was missing, Home (it resets the view as F does): added, compiled, not pressed yet. The keys in the grid of pictures: compared by reading on 2026-12-26 (`picture_grid.py` against `images.rs` `moved`, `ring.rs`): the same at every edge; Tab comes back to the card that was left since then.
The pictures of Blender's studio light lie in `rust/render/studio_pictures/` too.

`tools/blender-addons/io_annocfg/`: `__init__.py`, `anno_floats.py`, `anno_object_ui.py`, `anno_objects.py`, `clip_pose.py`, `export_state.py`, `fc_codec.py`, `feedback_enums.py`, `feedback_ui.py`, `file_ops.py`, `filedb_conversion.py`, `glb_animation.py`, `glb_io.py`, `helpstrings.py`, `island_maps.py`, `material.py`, `mesh_normals.py`, `model_copies.py`, `node_program.py`, `operator/cfg_operators.py`, `operator/fc_operators.py`, `operators.py`, `orientation_stack.py`, `prefs.py`, `rdm_animation.py`, `rdm_conversion.py`, `rdm_formats.py`, `rdm_multimesh.py`, `scene_waiting.py`, `section_markers.py`, `shaders/a8_decal_shader.py`, `shaders/a8_default_shader.py`, `shaders/cloth_shader.py`, `shaders/cutout_shader.py`, `shaders/decal_shader.py`, `shaders/default_shader.py`, `shaders/destruct_shader.py`, `shaders/game_rules.py`, `shaders/glass_shader.py`, `shaders/mine_cutout_shader.py`, `shaders/mockup_shader.py`, `shaders/prop_decal_shader.py`, `shaders/prop_decaldetail_shader.py`, `shaders/prop_grass_shader.py`, `shaders/prop_pbr_shader.py`, `shaders/prop_plant_shader.py`, `shaders/prop_terrain_shader.py`, `shaders/rock_stone.py`, `shaders/shader_base.py`, `shaders/shader_components.py`, `shaders/shader_node_templates.py`, `shaders/water_shader.py`, `simple_anno_feedback_encoding.py`, `texture_conversion.py`, `tool_paths.py`, `transform.py`, `utils.py`, `uv_transform.py`.

## Done in Rust, as far as read (484)

| File | Rust |
|---|---|
| `app/plant_wind_117.py` | app/src/swaying.rs (`Fades`), files/src/wind_pictures.rs: the wind fades out between the two distances that the game's shader names (`ANNO117-PLANT-WIND-DISTANCE.md`). A tree with and without wind from five distances (2026-12-26): 10.9, 1.7, 0.45, 0.11 and 0.03 % of the dots differ, so it dies away as the shader says |
| `app/day_fade.py` | files/src/gate.rs (Fade), app/src/smoke.rs, lamplight.rs, fading.rs, figure.rs; read side by side on 2026-12-26: the same. People at dawn, noon and night seen in 4K in both games (1800 `production_colony02_26`, 117 `theatre_01`), right. Parts that stand still and wait only for a time of the day fade where the file gives a FadeTime (`waits` in app/src/model.rs): by the same rule, no picture of one |
| `app/unit_scale.py` | app/src/unit_scale.rs; read side by side on 2026-12-26: the same. 67 sizes of people and animals in both games, 8 sizes of parts with a DISTANCESCALE_TRANSFORM (1800: 480 in 207 files, 117: 23 in 15) and 9 of objects themselves are the same as Python's; parts of somebody who walks by a test (`Figure::grows`). Seen in 4K from 0.5 to 115 m away in both games: they stand on the ground and grow from afar. Not looked at: an object mounted on another |
| `app/exploded_tool.py` | app/src/opening.rs, opened_frame.rs, picture.rs (read side by side on 2026-12-26 (frame and outline with their colours and when they are left out, the camera's six numbers, the hand over a name, the 40 ms of rest, back and forth, floors, all sentences). One sentence differed ("assets.xml does not name this file"), mended. Without a counterpart: "needs the graphics card", as this program always has it) |
| `app/exploded_motion.py` | crowd/src/motion/, opening/; app/src/opening.rs, carried.rs (read side by side on 2026-12-26 (all numbers, the step, the glide, floors rising and falling, turning over, a hand, guide lines, names, the boxes for the camera and the ground): the same. Read, not measured) |
| `app/gl_ambient_occlusion.py` | render/src/corner_shade.rs, hlsl.rs (read side by side 2026-12-26: a view without perspective has shade in Anno 1800 (`level`) and none in Anno 117, as in Python) |
| `app/gl_ambient_occlusion_1800.py` | render/src/corner_shade.rs, shaders/face_normals.glsl (read side by side 2026-12-26: the same five tests of what is left out, holes in the ground among them, `cutouts::bind`; only the mask of an opening hole is Rust's own) |
| `app/gl_viewer.py` | render/src/*.rs; app/src/shown.rs, picture.rs, camera.rs (Only the albedo view for diagnosis (`u_debug_albedo`). Not needed: `u_piece_*`, `u_mr_packed`, `u_ground_offset` (pieces fly on bones, no model is a foreign glTF, a model is read again when its ground moves). Every `uniform` was looked up again by a script on 2026-12-26; filtering at a slant (surface_rules.rs) and the sharper mip of 117 (scene.frag) are in) |
| `app/anno_rda_gui.py` | app/src/desk/{mod,bars,pages,menus,popup,look,extract,extract_page,job,report,checks,asked,blender,caches,health,find,shortcuts,ask,emblem,hint}.rs; app/src/{installs,kept,before,journal,taskbar,window}.rs (the Blender check writes its result, problems and warnings by name, to the messages, not into a folder of reports; write_dependency_report is not called by anything in Python either); read side by side on 2026-12-26: its texts, jobs, log, closing, settings: the same; three small differences mended |
| `app/cfg_text.py` | files/src/material.rs, templates.rs, sequence.rs, gate.rs, animation.rs, parts.rs, emitter.rs; read side by side on 2026-12-26: same; left out on purpose: without a sequence Python plays the first animation, the engine none. Numbers: rows of material_params and prop_assets |
| `app/lamp_rules_117.py` | files/src/lamp_light_117.rs, volume_rules.rs; render/src/volumes.rs (read side by side 2026-12-26: share, darkest lamp, colour without the upload's factor, ball or square, order, cones by picture. `lighthouse_egypt_01` by night looked at 2026-12-27: right; the small dark rings on its lit wall are the game's way of bending hot air, `particle_bindless.fx` 2053-2133. Area lamps, 94 of 6,683, stay out as in Python) |
| `app/package_glb.py` | files/src/parts.rs, links.rs, export/src/lib.rs (steps that turn a part only at times are told as left out: Python wrote them down for its own viewer only, in `annoMotion` and `annoGate`, which no Blender script reads); read side by side on 2026-12-26 and where 61,636 entries of both games stand compared: same, largest difference 1.3e-15; 20 files of 117 with broken names were not compared, nor the joints that things hang on |
| `tools/audits/crosscheck_data.py` | research/src/kinds.rs |
| `tools/audits/audit_readers.py` | research/src/crosscheck.rs (reads-, typed-), named.rs (managers), binja/src/classes.rs |
| `tools/audits/audit_crosscheck.py` | research/src/{crosscheck,sources,proof}.rs (`anno_research both crosscheck`, `where`, `addresses`) |
| `app/terrain_adapt.py` | files/src/{parts,ground}.rs; app/src/model.rs `stood`; in the export export/src/shapes.rs `stood`; read side by side on 2026-12-26: same |
| `app/actor_lamps.py` | app/src/figure/hook.rs, app/src/lamplight.rs (`stands`: grows with its owner); files/src/gate.rs (dusk); read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/gl_sun_shadow.py` | render/src/sun.rs, sun_parts.rs; shaders/scene.frag; for smoke: particles.rs (`Seen.shadow`) (read side by side 2026-12-26: same) |
| `app/lamp_grid.py` | render/src/lamps.rs, app/src/lamplight.rs; shadow maps of single lamps (117): lamp_shadows_117.rs (read side by side 2026-12-26: same) |
| `app/gl_probe_volume.py` | render/src/probes.rs, app/src/surround.rs (the formulas stand in scene.frag) (read side by side 2026-12-26: same) |
| `app/gl_screen_shadow_117.py` | render/src/contact_shade.rs (read side by side 2026-12-26: same) |
| `app/particle_shadow.py` | files/src/particle_shadow.rs, render/src/particles.rs (the dust of the shows takes none) (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/probe_rules_117.py` | files/src/probes/rules_117.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/probe_rules_1800.py` | files/src/probes/rules_1800.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/probe_scene.py` | files/src/probes/mod.rs (read side by side 2026-12-26: same) |
| `app/probe_shader_numbers.py` | files/src/probes/mod.rs (read side by side 2026-12-26: same) |
| `app/probe_volume.py` | files/src/probes/grid.rs, sum.rs (6 objects of both games: every byte as in Python) |
| `app/screen_shadow_117.py` | files/src/contact_shadow_117.rs, render/src/contact_shade.rs (read side by side 2026-12-26: same) |
| `app/banner_flaps.py` | app/src/hanging_sheets.rs, effects/src/air.rs `flaps` (56,058 corners and 400 moments compared: 6e-15) |
| `app/cloth.py` | cloth/src/{mesh,moving,solver}.rs, app/src/cloth/ (15 cloths compared after 3 s: 0.04 mm) |
| `app/cloth_117.py` | files/src/cloth/rules_117.rs, cloth/src/moving.rs (3 cloths compared: under 0.001 mm) |
| `app/cloth_1800.py` | files/src/cloth/rules_1800.rs, cloth/src/moving.rs (7 cloths compared: 0.04 mm) |
| `app/cloth_colliders.py` | files/src/cloth/collisions.rs, cloth/src/{moving,solver}.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/cloth_levels_1800.py` | files/src/cloth/mod.rs (Rules::limits); read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/cloth_refine.py` | cloth/src/refine.rs (same particles in all 10); read side by side on 2026-12-26: same |
| `app/cloth_rides.py` | app/src/cloth/mod.rs (`feels`; read side by side on 2026-12-26: the same numbers and steps) |
| `app/cloth_ropes.py` | files/src/cloth/ropes.rs, cloth/src/strips.rs (a washing line of 1800 and two sun sails of 117 compared and drawn) |
| `app/cloth_sharing_117.py` | app/src/cloth/woven.rs (`leaders`; read side by side on 2026-12-26: the same numbers and steps) |
| `app/cloth_solver.py` | cloth/src/solver.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/crowd_levels_117.py` | app/src/simpler.rs (Rules; Coliseum: 12 of 13 groups of the audience at level 4 from the usual camera, level 1 at 12 times the zoom, the finest at 40 times; read side by side with Python 2026-12-26: areas, distances, bias, missing levels, the areas a mesh brings and the camera without perspective are the same. On purpose otherwise: 117 measures the ball of the box in the .cfg, 0x142597a2a, where Python takes that of the mesh; an eighth of the people is looked at in each picture) |
| `app/gl_place_levels.py` | app/src/simpler.rs, `Renderer::takes` in render/src/renderer.rs (read side by side on 2026-12-26: the same are the corners by the number of their material, the joints moved by the first bone, triangles turned over for a mirrored person, one level for all places of a figure of an audience and one for each person who walks, everybody in the first picture and an eighth in each later one, the level kept while nobody sees them, a camera without perspective, the finest mesh where a texture is moved or turned. Mended: people were looked at again in turns while the picture stood still. On purpose otherwise: Python sorts the copies by level in a buffer, and asks an audience only after the camera has moved; `counts` was only for its tests. Only in Rust: riders and what hangs on somebody, the rule of Anno 1800 (`LODDistances` by the distance alone, 0x141cc1f90), simpler meshes in the shadow, the materials and files that each level has. Not compared in a picture with Python) |
| `app/effect_wind.py` | app/src/swaying.rs (`Gale`; read side by side on 2026-12-26: the same numbers and steps) |
| `app/gl_cloud_shadow_1800.py` | app/src/cloudy.rs, render/shaders/scene.frag (read side by side on 2026-12-26: the same numbers and steps, the shader word for word) |
| `app/sail_steps_117.py` | files/src/cloth/sails_117.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/viewer_cloth.py` | app/src/cloth/ (own thread); read side by side 2026-12-26: same; far cloth goes down a level as in the games, Python did not |
| `app/joint_carriers.py` | app/src/living.rs (`carriers`), carried.rs (`held`), smoke.rs, lamplight.rs; not yet compared with Python |
| `app/load_steps.py` | app/src/steps.rs, model.rs, desk/mod.rs; four steps, as the page is gone before the drawing; not yet seen in a window; read side by side on 2026-12-26: four steps for five, as the page is gone when the drawing begins |
| `app/window_interior_117.py` | files/src/layers.rs, render/src/looks.rs (read side by side 2026-12-26: same) |
| `app/terrain_stone_1800.py` | files/src/ground.rs, stone_text.rs, nodes/rocks.rs; OPEN: grit, tint, the normal of the ground (read side by side 2026-12-26: same) |
| `app/prop_colors_1800.py` | files/src/prop_colors.rs, app/src/model.rs; read side by side on 2026-12-26: same |
| `app/model_water_1800.py` | files/src/water.rs, daylight_1800.rs (read side by side 2026-12-26: same) |
| `app/gl_own_effects.py` | app/src/dusty.rs, burn/fire.rs; render/src/particles.rs (read side by side 2026-12-26: same); read side by side on 2026-12-26: same |
| `app/water_waves.py` | files/src/water.rs (read side by side 2026-12-26: same) |
| `app/water_ripples_117.py` | files/src/ripples_117.rs, render/src/ripples.rs (read side by side 2026-12-26: same; mended: the sharp filter of the slopes) |
| `app/water_reflections_1800.py` | files/src/mirror_rules.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/water_reflections_117.py` | files/src/mirror_rules.rs; OPEN: the ground is not mirrored (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/water_gradients_1800.py` | files/src/water.rs, render/src/waves.rs (read side by side 2026-12-26: same) |
| `app/texture_detail_117.py` | files/src/shaders.rs, render/src/looks.rs (read side by side 2026-12-26: same) (read side by side 2026-12-26: same) |
| `app/shader_rules.py` | files/src/surface_rules.rs, water.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/particle_trail.py` | files/src/trail_rules.rs, app/src/smoke.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/particle_lamps_117.py` | render/src/particle_lamps.rs (read side by side 2026-12-26: same; since then every lamp lights smoke with `ComplexLighting`, as in the game) |
| `app/parallax_rules.py` | files/src/surface_rules.rs, render/src/layered.rs (read side by side 2026-12-26: same) |
| `app/owner_colour.py` | files/src/owner_color.rs, render/src/looks.rs (read side by side 2026-12-26: same but for the rounding: Rust cuts off the low bits as both exes do) |
| `app/null_texture_1800.py` | files/src/material.rs (`samples_nothing`) (read side by side 2026-12-26: same) |
| `app/null_texture_117.py` | files/src/material.rs (`samples_nothing`) (read side by side 2026-12-26: same) |
| `app/light_volumes.py` | files/src/volume_rules.rs (read side by side 2026-12-26: same) |
| `app/lava_scene_117.py` | files/src/lava_117/, phases.rs (read side by side 2026-12-26: same) |
| `app/lava_rivers_117.py` | files/src/lava_117/ (read side by side 2026-12-26: same) |
| `app/lava_numbers_117.py` | files/src/lava_117/ (read side by side 2026-12-26: same) |
| `app/lava_glsl_117.py` | render/src/lava.rs (read side by side 2026-12-26: same) |
| `app/gl_water_reflections.py` | render/src/mirror.rs, renderer.rs (`Reflects`) (read side by side 2026-12-26: same) |
| `app/gl_particle_trail.py` | render/src/trail.rs, particles.rs; OPEN: no picture shows a real trail yet (read side by side 2026-12-26: same) |
| `app/gl_light_volumes.py` | render/src/volumes.rs (read side by side 2026-12-26: same) |
| `app/gl_lava_117.py` | render/src/lava.rs; more than Python: sky and lamps (E16; the game throws no shadow on lava) (read side by side 2026-12-26: same) |
| `app/gl_lamp_shadows_117.py` | files/src/lamp_shadow_117.rs, render/src/lamp_shadows_117.rs, lamp_plan_117.rs; more than Python: two maps a lamp (still, moving), as the game (read side by side 2026-12-26: same) |
| `app/lamp_shadow_glsl_117.py` | render/shaders/lamp_shadows_117.glsl (read side by side 2026-12-26: same) |
| `app/lamp_shadow_plan_117.py` | render/src/lamp_plan_117.rs (read side by side 2026-12-26: same) |
| `app/lamp_shadow_rules_117.py` | files/src/lamp_shadow_117.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/wave_settings_117.py` | files/src/ripples_117.rs, render/src/ripples.rs (read side by side 2026-12-26: same) |
| `app/exe_interpreter.py` | files/src/followed/ (2026-12-26: its only product, the 31 numbers of the lava of Anno 117, is the same) |
| `app/engine_sampler.py` | files/src/surface_rules.rs, render/src/textures.rs (read side by side 2026-12-26: same) |
| `app/crowd_start.py` | app/src/figure.rs (`opens_at`); read side by side 2026-12-26, same |
| `app/subjects.py` | effects/src/subjects.rs, app/src/ways_in.rs; read side by side 2026-12-26: same; only the best one is looked for, fires were passed by nobody |
| `app/same_piece.py` | app/src/same_piece.rs; read side by side 2026-12-26: same; among equally near triangles only the material shown can differ |
| `app/timetables.py` | app/src/figure.rs (`stands_later`), app/src/living.rs (`crowd`); read side by side 2026-12-26, same |
| `app/front_side.py` | app/src/front.rs, files/src/facing.rs, app/src/ways_in.rs; since 2026-12-27 the fronts come from each game's own marks (app-and-tools.md, "Objects open from their front"), no longer the Python rule |
| `app/gl_influences.py` | app/src/figure.rs (`more`), pieces.rs, shown.rs; read side by side 2026-12-26, same |
| `app/rubble_117.py` | app/src/rubble.rs; read side by side 2026-12-26, same |
| `app/rubble_1800.py` | app/src/rubble.rs; read side by side 2026-12-26, same |
| `app/single_things.py` | effects/src/chips.rs, app/src/rubble.rs; read side by side 2026-12-26, same |
| `app/clip_crossfade.py` | app/src/fades.rs; read side by side on 2026-12-26; clips that play together (1800 rises from 1/1024 over the span, 117 in 166 ms) are in app/src/together.rs; the hard cut in fades.rs is mended |
| `tools/audits/audit_games_apart.py` | research/src/apart.rs |
| `app/phase_effects_117.py` | files/src/phases.rs (its lava: `app/lava_scene_117.py`) (read side by side 2026-12-26: same); read side by side on 2026-12-26: differs on purpose, the files of an effect and their pauses are drawn by chance; Python showed the first |
| `app/variant_flags_117.py` | files/src/variants.rs (read side by side 2026-12-26: same) |
| `app/loose_things.py` | crowd/src/loose.rs, app/src/swings.rs; compared 2026-12-26: named numbers by script, same |
| `app/swaying.py` | crowd/src/sway.rs, app/src/swings.rs; read side by side 2026-12-26, same; compared 2026-12-26: every named number by script, same; the rules read |
| `app/open_middle.py` | effects/src/open_middle.rs, app/src/ways_in.rs; read side by side 2026-12-26, same |
| `app/ground_control.py` | app/src/desk/{bars,mod}.rs; app/src/plays.rs; read side by side on 2026-12-26: the same |
| `app/live_ground.py` | app/src/model.rs, picture.rs; read side by side on 2026-12-26: same |
| `app/ground_limits_117.py` | files/src/catalogue.rs falls; app/src/cast.rs, plays.rs; read side by side on 2026-12-26: same; the shipped files have 24 limits, none is 0 |
| `app/ifo_facts.py` | app/src/card_facts.rs; read side by side on 2026-12-26: the same |
| `app/object_files.py` | app/src/card_facts.rs; read side by side on 2026-12-26: the same |
| `app/clip_image.py` | app/src/saved.rs; read side by side on 2026-12-26: the same after a copy that Windows refuses is told |
| `app/exploded_card.py` | app/src/desk/card.rs; read side by side on 2026-12-26: the same |
| `app/fc_codec.py` | app/src/desk/readable.rs (write_fc: only the add-on uses it, with its own copy); read side by side on 2026-12-26: the same |
| `app/package_debug.py` | app/src/desk/missing.rs; app/src/nothing.rs; read side by side on 2026-12-26: the same questions, the Rust report in its own words; the reasons for an empty object are in nothing.rs |
| `app/package_motion.py` | app/src/desk/motions.rs; read line by line 2026-12-27; what it told less is mended in the main chat's copy; table "What moves" |
| `app/part_facts.py` | app/src/naming/clicked.rs; app/src/desk/piece.rs; app/src/card_facts.rs; read side by side on 2026-12-26: the same |
| `app/status_line.py` | app/src/desk/status.rs, bars.rs; read side by side on 2026-12-26: the same |
| `app/text_page.py` | app/src/desk/texts.rs, colored.rs, script.rs, menus.rs; read side by side on 2026-12-26: the same |
| `app/ui_fonts.py` | app/src/desk/look.rs, mod.rs; app/src/system.rs; read side by side on 2026-12-26: the same |
| `tools/dev/stage_blender_bundle.py` | app/src/desk/asked.rs (`--ask stage`), blender.rs stages() |
| `app/focus_ring.py` | app/src/desk/ring.rs; read side by side on 2026-12-26: the same |
| `app/open_history.py` | app/src/desk/trail.rs; read side by side on 2026-12-26: the same |
| `app/plain_error.py` | app/src/desk/status.rs; read side by side on 2026-12-26: the same |
| `app/plant_wind_1800.py` | app/src/swaying.rs, model.rs (`plants_that_move`), files/src/wind_pictures.rs (read side by side 2026-12-26: same; mended: a field of grass is coloured whole) |
| `app/scroll_page.py` | app/src/desk/pages.rs scrolled_tools (only Tools has it in Python, too); read side by side on 2026-12-26: the same |
| `app/drop_lists.py` | app/src/desk/popup.rs, filters.rs; read side by side on 2026-12-26: the same after a list opened on its choice (2026-12-26) |
| `app/image_view.py` | app/src/desk/zoom.rs, images.rs; read side by side on 2026-12-26: the same |
| `app/popup_menu.py` | app/src/desk/popup.rs; read side by side on 2026-12-26: the same |
| `app/report_dialog.py` | app/src/desk/paper.rs; read side by side on 2026-12-26: the same |
| `app/scrub_bar.py` | app/src/clock.rs, app/src/desk/{part,ring}.rs, mod.rs points; read side by side on 2026-12-26: the same |
| `app/about_panel.py` | app/src/desk/about.rs; read side by side on 2026-12-26: the same |
| `app/actor_effects.py` | app/src/smoke.rs, lamplight.rs, figure/hook.rs, living.rs; the effects of 105 objects of both games counted, those on joints all seen; read side by side with Python 2026-12-26, not run side by side: which effects there are in each part of a script, their merging, the clock and what is left of somebody who goes home are the same. An effect that no sequence starts runs through the whole script in both (smoke.rs `own_run`; `frame_draws` in particle_playback.py takes `elapsed` for it; an earlier note here said otherwise and was wrong) |
| `app/actor_sounds.py` | sound/src/cues.rs (of_script), app/src/plays.rs; read side by side 2026-12-26, same |
| `app/adrift.py` | crowd/src/turning.rs, motion.rs; read side by side 2026-12-26, same |
| `app/ambient_occlusion_117.py` | files/src/occlusion_117.rs, occlusion.rs; render/src/looks.rs (corner) (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/ambient_occlusion_1800.py` | files/src/occlusion_1800.rs, occlusion.rs; render/src/looks.rs (corner) (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/app_icon.py` | app/src/desk/emblem.rs; taskbar flash in app/src/desk/extract.rs; read side by side on 2026-12-26: the same |
| `app/archers_117.py` | app/src/burn/troop.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/arrow_flight_117.py` | app/src/burn/flight.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/artillery.py` | app/src/artillery.rs, guns.rs, figure.rs; render/src/earth.rs; read side by side 2026-12-26, same |
| `app/artillery_117.py` | app/src/artillery.rs, guns.rs, figure.rs; render/src/earth.rs; read side by side 2026-12-26, same |
| `app/artillery_1800.py` | app/src/artillery.rs, guns.rs, figure.rs; render/src/earth.rs; read side by side 2026-12-26, same |
| `app/artillery_assets.py` | app/src/artillery.rs, guns.rs, figure.rs; render/src/earth.rs; read side by side 2026-12-26, same |
| `app/ask.py` | app/src/desk/ask.rs; text questions are fields on the Tools page; read side by side on 2026-12-26: the same |
| `app/assembly.py` | effects/src/together.rs, groups.rs, rise.rs, weights.rs, scene.rs, coming/; used by app/src/show.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 800 plans, 0 differ |
| `app/assembly_ways.py` | effects/src/together.rs, groups.rs, rise.rs, weights.rs, scene.rs, coming/; used by app/src/show.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 800 plans, 0 differ |
| `app/asset_entries.py` | files/src/assets.rs (Python calls this same code); read side by side on 2026-12-26: same, both run this one code; Rust reads by bytes, where no letter is strange |
| `app/asset_facts.py` | files/src/facts/; app/src/desk/about.rs; app/src/naming/people.rs; read side by side on 2026-12-26: the same |
| `app/asset_facts_117.py` | files/src/facts/; app/src/desk/about.rs; app/src/naming/people.rs; read side by side on 2026-12-26: the same |
| `app/asset_facts_1800.py` | files/src/facts/; app/src/desk/about.rs; app/src/naming/people.rs; read side by side on 2026-12-26: the same |
| `app/asset_facts_shelf.py` | app/src/desk/about.rs (reads thread; the disk cache was for speed only); read side by side on 2026-12-26: the same |
| `app/asset_icons.py` | app/src/desk/icons.rs; read side by side on 2026-12-26: the same |
| `app/asset_search.py` | files/src/catalogue.rs; app/src/desk/leads.rs; read side by side on 2026-12-26: the same |
| `app/asset_variations.py` | files/src/facts/mod.rs; read side by side on 2026-12-26: the same |
| `app/audience_117.py` | files/src/audience.rs, mounts.rs; app/src/places.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/auto_hide_bar.py` | app/src/desk/rests.rs; read side by side on 2026-12-26: the same |
| `app/back_faces.py` | render/shaders/scene.vert, scene_skinned.vert (read side by side 2026-12-26: same) |
| `app/banding_1800.py` | files/src/banding.rs; app/src/daylight.rs; render/src/finish.rs (read side by side 2026-12-26: same) |
| `app/bar_rows.py` | app/src/desk/bars.rs; read side by side on 2026-12-26: the same |
| `app/billows.py` | effects/src/billows.rs, raised.rs; app/src/cloud.rs, dusty.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 3.6e-15 |
| `app/blender_setup.py` | app/src/blender.rs; app/src/desk/blender.rs; blender_sets_up.py (Blender installer part has no caller); read side by side on 2026-12-26: the same |
| `app/blender_shader_rules.py` | app/src/desk/blender.rs (sets the same variables); files/src/shaders.rs; files/src/nodes/rocks.rs; read side by side on 2026-12-26: the same |
| `app/bloom_117.py` | files/src/bloom_117.rs; render/src/bloom_117.rs (read side by side 2026-12-26: same) |
| `app/bloom_1800.py` | files/src/bloom_1800.rs; render/src/bloom_1800.rs (read side by side 2026-12-26: same) |
| `app/bottleneck.py` | app/src/limit.rs; app/src/desk/paper.rs; read side by side on 2026-12-26: the same parts; who works and where Python is has no twin, there is no Python |
| `app/building_floor_117.py` | files/src/people/floor.rs; read side by side 2026-12-26, same |
| `app/building_floor_1800.py` | files/src/people/floor.rs; read side by side 2026-12-26, same |
| `app/burn_bits.py` | app/src/burn/bits.rs; render/src/bits.rs; compared 2026-12-26: every named number by script, same; the rules read |
| `app/burn_edge.py` | app/src/burn/edge.rs; compared 2026-12-26: every named number by script, same; the rules read |
| `app/burn_loose.py` | app/src/burn/loose.rs; compared 2026-12-26: named numbers by script, same |
| `app/burn_points.py` | app/src/burn/points.rs; read side by side 2026-12-26, same |
| `app/camera_shakes_117.py` | files/src/shakes_117.rs; app/src/picture.rs; read side by side 2026-12-26: the same two shakes; Rust moves the camera with the game's own noise and curves |
| `app/card_clock.py` | app/src/trace.rs; read side by side on 2026-12-26: the same |
| `app/card_load.py` | app/src/speed.rs; read side by side on 2026-12-26: the same |
| `app/cfg_blocks.py` | app/src/desk/piece.rs; read side by side on 2026-12-26: the same |
| `app/cfg_entry.py` | app/src/desk/piece.rs; read side by side on 2026-12-26: the same |
| `app/cfg_hosts.py` | files/src/facts/hosts.rs, files/src/facts/mod.rs; read side by side on 2026-12-26: same |
| `app/cfg_twins.py` | files/src/facts/hosts.rs, files/src/game.rs (loaded_cfg) (read side by side 2026-12-26: same) |
| `app/clicked_facts.py` | app/src/naming/clicked.rs; app/src/desk/piece.rs; read side by side on 2026-12-26: the same |
| `app/clip_pose.py` | files/src/animation.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/clip_resample_117.py` | files/src/animation.rs, files/src/clip.rs (resampled); read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/collisions.py` | effects/src/collisions.rs, film.rs, rigid_bodies.rs; app/src/collider.rs, show.rs. Differs on purpose: the box of a chunk is drawn round what is in it (`filled`), as nothing may lie on the empty corner of a round roof; so a heap (the top of a hut) comes to rest elsewhere than in Python; read side by side 2026-12-26: every rule is there |
| `app/color_grade_117.py` | files/src/color_table_117.rs, color_table.rs (read side by side 2026-12-26: same, and all 10 shipped tables that both can read are the same bytes; 7 packed ones neither reads; Rust also mixes the second table by the hour) |
| `app/color_table_1800.py` | files/src/color_table_1800.rs, color_table.rs (read side by side 2026-12-26: same; all 12 shipped tables are the same bytes) |
| `app/corner_bones.py` | files/src/rdm.rs influences() (2026-12-26: every 23rd mesh of both games read by both, 3,715 meshes: joints and weights the same; how Python cuts them down for the GLB was not compared); read side by side on 2026-12-26: same rule: all weights count, their sum is made 1 (figure.rs `add_corners`, shapes.rs), a corner without any follows the first joint |
| `app/daytime.py` | files/src/clock.rs; files/src/gate.rs; app/src/daylight.rs (read side by side 2026-12-26: same) |
| `app/daytime_117.py` | files/src/daylight_117.rs (read side by side 2026-12-26: same) |
| `app/daytime_1800.py` | files/src/daylight_1800.rs (read side by side 2026-12-26: same) |
| `app/dds_mips.py` | render/src/dds.rs, textures.rs, unpacked.rs (read side by side 2026-12-26: same) |
| `app/dds_packed.py` | export/src/any.rs (read side by side 2026-12-26: same) |
| `app/decal_details_1800.py` | files/src/shaders.rs, parts.rs (read side by side 2026-12-26: same) |
| `app/disassembly.py` | effects/src/apart.rs, flight.rs, falling.rs, raised.rs, leaving/; app/src/show.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 640 plans, 5 differ where two answers are equally right |
| `app/disassembly_ways.py` | effects/src/apart.rs, flight.rs, falling.rs, raised.rs, leaving/; app/src/show.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 640 plans, 5 differ where two answers are equally right |
| `app/dust_cloud.py` | app/src/cloud.rs; compared 2026-12-26: named numbers and the shader's terms, same |
| `app/dust_colour.py` | app/src/colors.rs, dusty.rs (wall/name lookup served only debris); compared 2026-12-26: named numbers by script, same |
| `app/dust_trails.py` | effects/src/raised.rs, dust.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 3.6e-15 (6,000 clouds) |
| `app/effect_lookup.py` | files/src/shaders.rs; read side by side on 2026-12-26: same functions and addresses in both exes, same table of the prop types |
| `app/effect_pace.py` | effects/src/pace.rs, clock.rs; read side by side 2026-12-26, same |
| `app/emitter_index.py` | sound/src/index.rs; read side by side 2026-12-26, same |
| `app/emitter_player.py` | sound/src/library.rs; read side by side 2026-12-26, same; on purpose: sounds of an event play with the object's values, each owner has its own |
| `app/emitter_sounds.py` | sound/src/rules_1800.rs; read side by side 2026-12-26, same; Rust also gives the value of the cluster (0x140c50dce) |
| `app/emitter_sounds_117.py` | sound/src/rules_117.rs; read side by side 2026-12-26, same |
| `app/engine_runtime.py` | files/src/program.rs, code.rs, people/numbers.rs, animation.rs; sound/src/code.rs (2026-12-26: all 395 places in the exes that a file of app/ reads with its instruction bytes were looked up in the Rust code: 340 under the same address, 55 as part of a longer run that begins elsewhere; one, `parallel` of feedback_constants_1800.py, nobody reads, and Python does not use it either) |
| `app/entry_hint.py` | app/src/desk/fields.rs, mod.rs; read side by side on 2026-12-26: the same |
| `app/exe_instructions.py` | files/src/operands.rs, program.rs (located); sound/src/code.rs (read side by side 2026-12-26: same) |
| `app/exploded_focus.py` | app/src/picture.rs, opening.rs; app/src/desk/mod.rs; read side by side on 2026-12-26: the same |
| `app/exploded_hand.py` | app/src/hand.rs; crowd/src/motion/hand.rs; compared by numbers (4,285,238 numbers): 1.3e-15 |
| `app/exploded_layers.py` | crowd/src/opening/layers.rs; read side by side 2026-12-26, same |
| `app/exploded_layout.py` | crowd/src/opening/plan.rs, spread.rs; read side by side 2026-12-26, same |
| `app/exploded_names.py` | crowd/src/labels.rs (the extra name under the mouse: see exploded_hover); compared 2026-12-26: named numbers by script, same; read side by side on 2026-12-26: the same |
| `app/exploded_room.py` | app/src/naming/room.rs; read side by side on 2026-12-26: the same; read side by side 2026-12-26, same |
| `app/exploded_trays.py` | crowd/src/opening/trays.rs; read side by side 2026-12-26, same |
| `app/exploded_ways.py` | crowd/src/opening/spread.rs; read side by side 2026-12-26, same |
| `app/exr_image.py` | files/src/exr.rs (read side by side 2026-12-26: same) |
| `app/external_tools.py` | app/src/blender.rs found(); read side by side on 2026-12-26: the same |
| `app/extract_folders.py` | app/src/desk/extract.rs (keeps_selection, per game); read side by side on 2026-12-26: the same |
| `app/extract_options.py` | app/src/desk/extract.rs changed(), extract_page.rs; read side by side on 2026-12-26: the same after 'unpacks .a7m islands' was added |
| `app/eye_adaptation_117.py` | files/src/eye_117.rs; render/src/eye.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/falling.py` | effects/src/falling.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 2.6e-13 |
| `app/favorite_assets.py` | app/src/desk/marked.rs; read side by side on 2026-12-26: the same |
| `app/feedback_actors.py` | files/src/people/mod.rs, script.rs, track.rs, document.rs (superseded planner; same jobs); the .fc reader read side by side 2026-12-26, same; its old planner of steps is not used by either |
| `app/feedback_compile_117.py` | files/src/people/script.rs; read side by side 2026-12-26, same |
| `app/feedback_compile_1800.py` | files/src/people/script.rs; read side by side 2026-12-26, same |
| `app/feedback_constants_117.py` | files/src/people/numbers.rs; all addresses compared by a script 2026-12-26, same; the span of a cross-fade is in app/src/fades.rs |
| `app/feedback_constants_1800.py` | files/src/people/numbers.rs; all addresses compared by a script 2026-12-26, same; the span of a cross-fade is in app/src/fades.rs |
| `app/feedback_motion.py` | files/src/people/movement.rs; read side by side 2026-12-26, same |
| `app/feedback_random.py` | files/src/people/dice.rs; read side by side 2026-12-26, same |
| `app/feedback_random_117.py` | files/src/people/dice.rs; read side by side 2026-12-26, same |
| `app/feedback_random_1800.py` | files/src/people/dice.rs; read side by side 2026-12-26, same |
| `app/feedback_sources_117.py` | files/src/people/mod.rs, cast.rs, floor.rs; read side by side 2026-12-26, same |
| `app/feedback_sources_1800.py` | files/src/people/mod.rs, cast.rs, floor.rs; read side by side 2026-12-26, same |
| `app/feedback_spawn_117.py` | files/src/people/mod.rs, track.rs, together.rs; read side by side 2026-12-26, same |
| `app/feedback_spawn_1800.py` | files/src/people/mod.rs, track.rs, together.rs; read side by side 2026-12-26, same |
| `app/feedback_state_117.py` | files/src/people/assets.rs; read side by side 2026-12-26, same |
| `app/feedback_state_1800.py` | files/src/people/assets.rs; read side by side 2026-12-26, same |
| `app/feedback_timeline.py` | files/src/people/timeline.rs; read side by side 2026-12-26, same |
| `app/figures.py` | app/src/figure.rs, app/src/burn/crew.rs, troop.rs, volley.rs; read side by side 2026-12-26: same rules; people are posed at every picture, not in 30 steps a second |
| `app/file_db.py` | files/src/filedb.rs; read side by side on 2026-12-26: same layouts, padding, names and marks; of two children with one name `at` takes the last and `child` the first |
| `app/filedb_tree.py` | files/src/filedb.rs; read side by side on 2026-12-26: same nesting |
| `app/film_shots.py` | effects/src/shots.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 7.4e-13 |
| `app/floor_fronts.py` | crowd/src/opening/fronts.rs; read side by side 2026-12-26, same |
| `app/floor_order.py` | app/src/naming/called.rs; read side by side 2026-12-26, same |
| `app/floors_rise.py` | crowd/src/floors.rs; app/src/opening_shot.rs; read side by side 2026-12-26, same |
| `app/flown_through.py` | effects/src/space.rs, through.rs, flown.rs (used by film_camera.rs); compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 1.4e-14 |
| `app/frame_passes.py` | app/src/trace.rs (steps timed on processor and card); read side by side on 2026-12-26: the same |
| `app/frame_trace.py` | app/src/trace.rs; app/src/limit.rs; menu "Trace slow frames" (Python's per-function profile is Python only); read side by side on 2026-12-26: the same |
| `app/framing.py` | app/src/framing.rs; read side by side on 2026-12-26: the same |
| `app/gbuffer_effects_117.py` | files/src/gbuffer_117.rs (read side by side 2026-12-26: same) |
| `app/gl_ambient_occlusion_117.py` | render/src/corner_shade.rs (normals with decals) (read side by side 2026-12-26: same) |
| `app/gl_antialias.py` | render/src/finish.rs, plain.rs (read side by side 2026-12-26: same) |
| `app/gl_banding.py` | render/src/finish.rs; app/src/daylight.rs (read side by side 2026-12-26: same) |
| `app/gl_bloom.py` | render/src/bloom.rs, bloom_117.rs, bloom_1800.rs (read side by side 2026-12-26: same) |
| `app/gl_bundles.py` | render/src/table.rs, renderer.rs (many parts in one call) (read side by side 2026-12-26: same) |
| `app/gl_burn_bits.py` | render/src/bits.rs; app/src/burn/bits.rs; read side by side 2026-12-26, same |
| `app/gl_color_grade.py` | render/src/grade.rs (read side by side 2026-12-26: same) |
| `app/gl_copies.py` | render/src/renderer.rs, mesh.rs (Corners.copies) (read side by side 2026-12-26: same) |
| `app/gl_corners.py` | render/src/mesh.rs, gather.rs (first_like) (read side by side 2026-12-26: same) |
| `app/gl_depth_table.py` | render/src/table.rs (read side by side 2026-12-26: same) |
| `app/gl_exploded.py` | app/src/moves.rs; render/src/rounds.rs, renderer.rs; read side by side 2026-12-26: same rules; people are posed at every picture, not in 30 steps a second |
| `app/gl_figure_shadows.py` | render/src/figure_shadow.rs; read side by side 2026-12-26, rules and numbers the same |
| `app/gl_figures.py` | app/src/guns.rs (renderer_of, posed), burn/crew.rs; render/src/earth.rs, figure_shadow.rs (building shadow on figures: see scene_light); read side by side 2026-12-26: same rules; people are posed at every picture, not in 30 steps a second |
| `app/gl_ground_grid.py` | render/src/ground.rs, plain.rs (read side by side 2026-12-26: same) |
| `app/gl_hdr.py` | render/src/finish.rs, targets.rs, eye.rs (read side by side 2026-12-26: same) |
| `app/gl_material_table.py` | render/src/table.rs (read side by side 2026-12-26: same) |
| `app/gl_name_tags.py` | app/src/naming/tags.rs |
| `app/gl_outline.py` | render/src/renderer/marks.rs (read side by side 2026-12-26: same) |
| `app/gl_particle_normal.py` | render/src/particles.rs (u_bumped); files/src/effect_pictures.rs (read side by side 2026-12-26: same) |
| `app/gl_pose.py` | picture/src/figures.rs, app/src/figure.rs, render/src/bones.rs (posed on the processor); read side by side 2026-12-26: same rule, another way of drawing |
| `app/gl_programs.py` | render/src/early.rs (read side by side 2026-12-26: same) |
| `app/gl_readback.py` | render/src/eye.rs (read side by side 2026-12-26: same) |
| `app/gl_refraction.py` | render/src/particles.rs (bending kind), shaders/bends.frag (read side by side 2026-12-26: same) |
| `app/gl_shader_versions.py` | render/src/versions.rs, program.rs (read side by side 2026-12-26: same) |
| `app/gl_shadow_partitions.py` | render/src/sun_parts.rs, measure.rs, sun_fit.rs, split.rs (read side by side 2026-12-26: same) |
| `app/gl_sharpen.py` | render/src/sharpen.rs (read side by side 2026-12-26: same) |
| `app/gl_slice.py` | app/src/slicing.rs, slice_tool.rs; render/src/renderer.rs; read side by side 2026-12-26: same hole, loose bits and scan; bound in another way |
| `app/gl_studio_background.py` | render/src/behind.rs (read side by side 2026-12-26: same) |
| `app/gl_studio_blur.py` | render/src/behind.rs (read side by side 2026-12-26: same) |
| `app/gl_targets.py` | render/src/targets.rs (read side by side 2026-12-26: same) |
| `app/gl_uniforms.py` | render/src/program.rs (read side by side 2026-12-26: same) |
| `app/glb_accessors.py` | export/src/opened.rs (read side by side 2026-12-26: same but one thing: a list without data is all zeros in Python, and in Rust that part is left out; Blender was not seen to write one) |
| `app/glb_animation.py` | export/src/bones.rs, lib.rs (writes the clip itself); read side by side on 2026-12-26 and 1,173 clips of both games compared (1.6 million numbers): same, largest difference 2.5e-18 |
| `app/glow_strength.py` | files/src/daylight_117.rs, daylight_1800.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/goods_line.py` | app/src/desk/card.rs; read side by side on 2026-12-26: the same |
| `app/ground_grid.py` | render/src/ground.rs, app/src/model.rs, desk menus (read side by side 2026-12-26: same) |
| `app/gun_crew.py` | app/src/guns.rs, artillery.rs; effects/src/targets.rs; read side by side 2026-12-26, same |
| `app/gun_ground.py` | render/src/earth.rs, app/src/guns.rs; read side by side 2026-12-26, same |
| `app/gun_smoke.py` | app/src/guns.rs; read side by side 2026-12-26, same |
| `app/heaps.py` | effects/src/groups.rs, weights.rs, scene.rs; read side by side 2026-12-26, same |
| `app/held_people.py` | app/src/living.rs; read side by side 2026-12-26, same |
| `app/hitches.py` | app/src/trace.rs late() (causes by step, coarser; unevenness() measure not ported, diagnostic only); read side by side on 2026-12-26: the same |
| `app/hlsl_glsl.py` | files/src/nodes/source.rs; render/src/hlsl.rs (read side by side 2026-12-26: same) |
| `app/hlsl_nodes.py` | files/src/nodes/read.rs, work.rs, mod.rs (2026-12-26: the 3 programs for the stone of 1800, 434 steps, are the same as Python's) |
| `app/hologram.py` | crowd/src/hologram.rs; app/src/picture.rs; compared 2026-12-26: every named number by script, same; the rules read |
| `app/hologram_looks.py` | render/shaders/scene.frag (scan looks); compared 2026-12-26: every named number by script, same; the rules read |
| `app/ifo_markers.py` | files/src/markers.rs, app/src/ifo_lines.rs; read side by side on 2026-12-26: same |
| `app/inside_flight.py` | effects/src/inside.rs (used by film_camera.rs); compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 2.8e-13 |
| `app/job_bar.py` | app/src/desk/job.rs, app/src/desk/report.rs; read side by side on 2026-12-26: the same |
| `app/joint_hosts.py` | files/src/parts.rs; read side by side on 2026-12-26: same (`undrawn`, `hangs_on_undrawn`, `hosts`) |
| `app/joint_pose.py` | files/src/skeleton.rs, app/src/figure.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/lamp_rules_1800.py` | files/src/lamp_light.rs (read side by side 2026-12-26: same) |
| `app/large_texture.py` | app/src/desk/images.rs (enlarges), strip.rs; read side by side on 2026-12-26: the same after two mends: the picture before stays until the next is read, and one that cannot be read says so |
| `app/list_icons.py` | app/src/desk/list.rs, app/src/desk/icons.rs; read side by side on 2026-12-26: the same |
| `app/long_job.py` | app/src/desk/job.rs (stays_awake), app/src/taskbar.rs; read side by side on 2026-12-26: the same |
| `app/material_colour.py` | files/src/shaders.rs (linear) (read side by side 2026-12-26: same) |
| `app/material_params.py` | files/src/templates.rs, effects.rs, nodes/source.rs; read side by side on 2026-12-26: same rules; numbers of 279 materials of 1800 and 1,165 of 117 compared: all the same. How see-through 35 and 71 are (water, decal, glass, cloth, street) Python says one step later, in `glb_materials.py`, by the same rule |
| `app/mechanical_ways.py` | effects/src/coming/mechanical.rs; read side by side 2026-12-26, same |
| `app/model_parts.py` | crowd/src/cutting/*, crowd/src/boxes.rs; compared 2026-12-26: every named number by script, same; the rules read |
| `app/model_twins.py` | files/src/parts.rs (each entry keeps its own materials and clips); read side by side on 2026-12-26: the choice of models that share a mesh was missing in Rust, mended; names compared for 929 .cfg of both games, 42 differ only in text that is not drawn (4 looked at) |
| `app/moving_ground.py` | effects/src/ground.rs (the grid floor itself does not give way: app/src/picture.rs OPEN); read side by side 2026-12-26, same |
| `app/name_outline.py` | crowd/src/outline.rs (used by labels.rs); read side by side 2026-12-26, same |
| `app/name_tag.py` | app/src/naming/tags.rs; read side by side on 2026-12-26: the same |
| `app/near_names.py` | app/src/desk/near.rs; read side by side on 2026-12-26: the same |
| `app/night_people.py` | files/src/people/night.rs, app/src/figure.rs, app/src/fading.rs; read side by side 2026-12-26, same |
| `app/object_links_117.py` | files/src/links.rs, parts.rs (read side by side 2026-12-26: same) |
| `app/object_links_1800.py` | files/src/links.rs (read side by side 2026-12-26: same) |
| `app/occlusion_numbers.py` | files/src/occlusion.rs (read side by side 2026-12-26: same) |
| `app/opening_shot.py` | app/src/opening_shot.rs; read side by side 2026-12-26, same |
| `app/outliner_panel.py` | app/src/desk/outline.rs, app/src/titles.rs; read side by side on 2026-12-26: the same |
| `app/part_ground.py` | app/src/desk/piece.rs (on_a_slope); read side by side on 2026-12-26: the same |
| `app/part_rows.py` | app/src/naming/rows.rs; read side by side on 2026-12-26: the same |
| `app/part_titles.py` | app/src/naming/words.rs, app/src/titles.rs; read side by side on 2026-12-26: 236,664 names of both games (surfaces, titles, files, lands), 15 texts each, compared by a test: no difference |
| `app/particle_117.py` | files/src/effect_pictures.rs, render/src/particles.rs, render shaders (read side by side 2026-12-26: same for the choice of pictures and the sheets that play once; the light in the shader is with the row gl_particles; mended: light numbers read from the shipped shader, night glow by the light document, ramps looked up by the root) |
| `app/particle_assets.py` | files/src/effect_pictures.rs, app/src/shipped.rs, figure/hook.rs (read side by side 2026-12-26: same) |
| `app/particle_normal.py` | files/src/effect_pictures.rs, render particle shaders (read side by side 2026-12-26: same) |
| `app/particle_playback.py` | app/src/smoke.rs, figure/hook.rs, render/src/particles.rs, trail.rs (read side by side 2026-12-26: same for when an effect runs, its age, tint, place and order of the windows; mended: the 37 steps and the least alpha read from the exe, no film on what bends; not run side by side) |
| `app/particle_rdp.py` | files/src/rdp.rs (2026-12-26: every 5th effect of both games read by both, 144: ticks, sizes, colours and materials the same; the turns were not summed) |
| `app/particle_refraction.py` | files/src/bend_rules.rs (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/peeled_floors.py` | crowd/src/motion/opened.rs; read side by side 2026-12-26, same |
| `app/people_names.py` | app/src/naming/people.rs, files/src/facts/homes.rs; read side by side on 2026-12-26: the same |
| `app/picture_grid.py` | app/src/desk/images.rs; read side by side on 2026-12-26: the same |
| `app/piece_card.py` | app/src/desk/piece.rs; read side by side on 2026-12-26: the same |
| `app/piece_weights.py` | effects/src/weights.rs, gives.rs; read side by side 2026-12-26, same |
| `app/plumb_lines.py` | crowd/src/motion/named.rs; read side by side 2026-12-26, same |
| `app/product_links.py` | files/src/facts/links.rs; read side by side on 2026-12-26: the same |
| `app/project_diff.py` | app/src/project/changes.rs; read side by side on 2026-12-26: the same |
| `app/pushed_people.py` | effects/src/pushed.rs, app/src/show.rs, living.rs; read side by side 2026-12-26, same |
| `app/quick_find.py` | app/src/desk/find.rs; read side by side on 2026-12-26: the same |
| `app/rdm_animation.py` | files/src/clip.rs (2026-12-26: 205 clips of both games read by both: length, rate, places and times the same; the turns were not summed); read side by side on 2026-12-26 and 1,173 clips of both games compared (1.6 million numbers): same, largest difference 2.5e-18 |
| `app/rdm_glb.py` | files/src/rdm.rs, export/src/shapes.rs, any.rs; read side by side on 2026-12-26: same corners, triangles, weights and joints. Meant so: Rust keeps the side of the tangents (Python wrote +1 for its own viewer) and has the second places as TEXCOORD_1; colours of corners only the Python viewer read |
| `app/rdm_mesh.py` | files/src/rdm.rs (2026-12-26: every 23rd mesh of both games read by both, 3,715 meshes: places, normals, tangents, uvs, colours, weights, triangles, joints and materials the same); read side by side on 2026-12-26: same |
| `app/processor_load.py` | app/src/others.rs, app/src/trace.rs; read side by side on 2026-12-26: the same |
| `tools/dev/quietly.py` | research/src/bin/quietly.rs (tools/dev/quietly.exe) |
| `app/gl_limits.py` | app/src/card.rs; too few textures: the driver's own message is shown |
| `app/film_camera.py` | effects/src/film_camera.rs, shots.rs; app/src/ways_in.rs, show.rs, picture.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 7.4e-13 |
| `app/exploded_shows.py` | app/src/show.rs, ways_in.rs, picture.rs, swaying.rs (gale), debris.rs; read side by side on 2026-12-26: the same |
| `app/manner.py` | effects/src/manner.rs, stone.rs, app/src/thrown.rs; read side by side 2026-12-26, same |
| `app/manner_117.py` | app/src/thrown.rs; read side by side 2026-12-26, same |
| `app/manner_1800.py` | app/src/thrown.rs; read side by side 2026-12-26, same |
| `app/manners.py` | app/src/thrown.rs, shelf.rs; read side by side 2026-12-26, same |
| `app/small_feedback.py` | effects/src/small.rs, app/src/lamplight.rs, smoke.rs, dusty.rs; read side by side 2026-12-26, same |
| `app/moved_air.py` | effects/src/air.rs, app/src/show.rs (`blasts`), render/src/particles.rs (`waves`), scene.vert, scene.frag; read side by side 2026-12-26, same, the shaders too |
| `app/session_winds.py` | files/src/wind.rs, app/src/daylight.rs, swaying.rs, show.rs (read side by side 2026-12-26: same) |
| `app/gl_shots.py` | render/src/rings.rs, app/src/guns.rs, picture.rs; the slugs of a show without guns are left out: both games have guns; compared 2026-12-26: named numbers by script, same |
| `app/picked_up.py` | crowd/src/turning.rs, motion/picked.rs, motion/hand.rs; read side by side 2026-12-26, same |
| `app/exploded_hover.py` | app/src/hover.rs, naming/beside.rs; read side by side on 2026-12-26: the same |
| `app/thing_tracker.py` | app/src/follows.rs (each corner goes with its strongest joint only); read side by side 2026-12-26: differs only by that |
| `app/what_if.py` | app/src/limit.rs (without: drawing the people who walk); read side by side on 2026-12-26: the same |
| `app/weather.py` | files/src/wind.rs (`blown`) (read side by side 2026-12-26: same) |
| `app/cut_edges.py` | app/src/cuts.rs, shown.rs (`draw_cut`); read side by side 2026-12-26, same |
| `app/exploded_labels.py` | app/src/naming/, picture.rs (`depth_after`); crowd/src/labels.rs, surface.rs, motion/named.rs; compared 2026-12-26: named numbers by script, same; read side by side on 2026-12-26: the same |
| `app/dust_shade.py` | render/src/dust_shade.rs, dust_falls.frag; app/src/picture.rs; compared 2026-12-26: named numbers and the shader's terms, same |
| `app/gl_dust_shade.py` | render/src/dust_shade.rs, dust_falls.frag, dust_map.frag; compared 2026-12-26: named numbers and the shader's terms, same |
| `app/slice_plane.py` | app/src/slicing.rs, shown.rs (`cuts`), lamplight.rs, smoke.rs; `Shape::rest_of` for the lines; read side by side 2026-12-26, same |
| `app/parts_tree.py` | app/src/desk/tree.rs, naming/rows.rs, hover.rs; read side by side on 2026-12-26: the same |
| `app/floor_dust.py` | app/src/dusty.rs, debris.rs, landings; effects/src; compared by numbers on 2026-12-25 (30 shows, 323,002 clouds): only rounding differs; not how dust sinks (`lowered`) and clears the view |
| `app/debris.py` | effects/src/chips.rs, debris.rs, app/src/debris.rs; since 2026-12-26 the bits cast shadows (`Debris::poses`), read in the code; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 4.7e-7 |
| `app/gl_ground_marks.py` | render/src/scars.rs, shaders/scars.*; since 2026-12-26 the sun's shadow falls on them (`shadow_pcf` in scars.frag), read in the code; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/gl_figure_ground.py` | render/src/earth.rs; since 2026-12-26 the building's shadow falls on the earth (earth.frag), read in the code; read side by side 2026-12-26, rules and numbers the same |
| `app/scene_light.py` | app/src/shown.rs (lit); since 2026-12-26 the building's shadow falls on guns and archers (`Renderer::under`), read in the code; read side by side 2026-12-26, same terms, the clouds' shadow comes in too |
| `tools/dev/tracing/driver_log.py` | app/src/driver_log.rs (`--driver`; in every check) |
| `tools/dev/tracing/places.py` | app/src/test_place.rs (`--test`, `--test alone`); read side by side on 2026-12-26: the same |
| `tools/dev/tracing/others.py` | app/src/others.rs; read side by side on 2026-12-26: the same |
| `tools/dev/tracing/recorder.py` | app/src/recorder.rs (`--check --record <folder> --show "<name>"`): without a window; freezes of the window itself: trace.rs |
| `tools/dev/tracing/small_look.py` | app/src/recorder.rs reads the picture itself: nobody waits for it |
| `app/game_lighting.py` | files/src/daylight*.rs, atmosphere_117.rs, sky_cube_117.rs, clouds_117.rs (the clouds in the reflected sky, 2026-12-26); render/src/light.rs, sky_cubes.rs. Compared 2026-12-26 by the archives chat: 66 documents of 1800 the same to 1e-7. 117: the even light of the sky without clouds is that of `sky_117.json` to 1 to 4 % (5 documents, noon); with clouds 0.9 to 2.3 times it, and the game takes it with clouds (0x1425f13bb), which Python lacked. Documents without a needed tag (20 of 117, 9 of 1800: test, film, portrait) give no light and say so |
| `app/gl_figure_surface.py` | app/src/guns.rs, figure.rs with the scene shader; render/src/looks.rs (dyes) (read side by side 2026-12-26: same); read side by side on 2026-12-26: the shader of the scene itself draws them now |
| `app/gl_particle_lines.py` | render/src/particles.rs (streams), trail.rs; files/src/stream_rules.rs, trail_rules.rs (read side by side 2026-12-26: same) |
| `app/particle_lines.py` | files/src/stream_rules.rs, trail_rules.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/scene_markers.py` | files/src/lamps.rs, emitter.rs, parts.rs, lamp_light.rs; app/src/lamplight.rs, smoke.rs; render/src/volumes.rs (read side by side 2026-12-26: same) |
| `app/mesh_own_material.py` | files/src/lone.rs, used by app/src/model.rs; read side by side on 2026-12-26: same rule; two pictures of one name in different folders are told apart later, by the whole path |
| `app/cloth_ripples.py` | files/src/layers.rs; render/src/layered.rs; app/src/swaying.rs (`add_ripples`) (read side by side 2026-12-26: same) |
| `app/posed_extent.py` | app/src/swept.rs, choice.rs, framing.rs; read side by side 2026-12-26: differs on purpose, only the corners furthest out in 26 ways are moved |
| `app/triangle_census.py` | app/src/desk/census.rs (in the Debug report); read side by side on 2026-12-26: the same |
| `app/burn_fire.py` | app/src/burn/fire.rs, crew.rs; compared 2026-12-26: named numbers by script, same |
| `app/vertex_animation_117.py` | app/src/flying.rs, swept.rs, living.rs; read side by side 2026-12-26, same |
| `app/ground_marks.py` | effects/src/marks.rs, app/src/picture.rs (`left_lying`); read side by side 2026-12-26, same |
| `app/glb_materials.py` | export/src/looks.rs, pictures.rs, blends.rs (what Blender has to know); render/src/looks.rs. Read side by side 2026-12-26: same blends, normals, metal, shade, glow curve, palettes, places, opacity. Rust also colours the glow and draws the owner's colour in. Not in the GLB of Rust: numbers only the Python viewer read (wind, water, windows, cloth, tint of props); no Blender script and no part of the add-on names one of them (30 names searched one by one 2026-12-26); all nine that the scripts do read (`cutout`, `alphaMode`, `alphaCutoff`, `multiDyeColors`, `dyeMaskTexture`, `alphaFade`, `splat`, `terrainStone`, `annoRdaMirrorX`) are known to Rust, `cutout` by leaving those parts out. The least roughness of the shader was missing: mended, in the project since 2026-12-26 21:24; with it the lamps of an object (`KHR_lights_punctual`, export/src/shines.rs), which Python never wrote: those of 1800 are brighter than in the game, without flicker, glow in the air or area lamps |
| `tools/audits/exe_classes.py` | research/src/named.rs (classes, their tables, parts and parents) |
| `tools/audits/audit_all_dependencies.py` | files/src/inspect/named.rs (`lost`), `--ask lost "<game folder>"` |
| `app/prop_alpha_1800.py` | files/src/plants.rs (the rules), render/src/looks.rs (`material`), shaders/scene.frag (`hole_below`) (read side by side 2026-12-26: same) |
| `app/prop_assets.py` | files/src/parts.rs (meshes_of), material.rs (of_prop); binary .prp are not needed: none of the 3,405 shipped ones is binary, Anno 117 has none; read side by side on 2026-12-26: same; every 45th .cfg of both games walked by both: 1,039 props of 1800 at the same places with the same pictures (117 has none), the others are of containers that pick by chance |
| `app/uv_transform.py` | files/src/surface.rs, app/src/model.rs (map_places), figure.rs, export/src/looks.rs (read side by side 2026-12-26: same) |
| `app/transform_steps.py` | files/src/cfg.rs, parts.rs, links.rs; a mesh whose place changes with the state: none in the shipped .cfg of either game visibly does (helper, 2026-12-26); the water jet of the sky fountain (1800), an effect, does since then: places at 12 s and 46 s as in its file, printed by a test, not seen in a picture; read side by side on 2026-12-26: same (ORIENTATION, BONELINK, gates, what is drawn, the step on the ground, size by axis) |
| `app/screen_beat.py` | app/src/pace/beat.rs; read side by side on 2026-12-26: the same |
| `app/screen_pace.py` | app/src/pace/mod.rs, window.rs; read side by side on 2026-12-26: the same |
| `app/screen_refresh.py` | app/src/pace/refresh.rs; read side by side on 2026-12-26: the same |
| `tools/dev/tracing/screen_times.py` | screen/src/main.rs, numbers.rs (`anno_screen <window> <seconds>` ends by itself) |
| `app/anim_debug.py` | app/src/desk/motions.rs: all states, what each plays, walks and turns; the marks "stand-in" and "jump" were for numbers that Python assumed, Rust has none; read side by side on 2026-12-26: the same |
| `app/mesh_viewer.py` | app/src/{picture,camera,model,figure,choice,plays,living,places,wishes,slice_tool,slicing,trace,speed,nothing,smoke,holes}.rs, app/src/desk; render, effects, cloth, crowd. Left out: drawing without OpenGL; read side by side on 2026-12-26: camera, mouse, framing, saving a picture: the same |
| `app/model_places.py` | app/src/places.rs, dyes.rs; the palettes (plain pixels) are read by render/src/unpacked.rs `loose`; read side by side 2026-12-26: same rule, another way of drawing |
| `tools/dev/anno1800_radius_uncap.py` | research/src/bin/anno_radius.rs -> tools/dev/anno_radius.exe (2026-12-26: the 16 places and bytes are the same as in Python, all fit the installed exe; writing into the running game not tried yet) |
| `app/game_archive.py` | files/src/game.rs, archive.rs (every step of the search but the last two, which guess by a like name: left out on purpose, AGENTS.md section 2; what is not found is named as missing); read side by side on 2026-12-26: every step in the same order; the files of 430 .cfg looked up by both: one tent of 117 and the pictures of two materials (one in each game) only Python finds, by a like name in another folder |
| `app/model_random.py` | files/src/model_number.rs (windows), files/src/parts.rs (prop variations), app/src/dyes.rs, places.rs (read side by side on 2026-12-26: count, windows, chance and choice of a prop as in the exes; which number a model draws is chance in both, so pictures cannot be compared) |
| `app/spectators.py` | crowd/src/cutting/people.rs, app/src/living.rs (`crowd`; read side by side on 2026-12-26: the same steps. Different on purpose: people who are small beside their building go with what is under their feet also when they are 24 or fewer) |
| `app/shader_sources.py` | files/src/shaders.rs, surface.rs, nodes/source.rs, app/src/fading.rs; read side by side on 2026-12-26: same rules; numbers in the row of material_params |
| `tools/dev/debug_summary.py` | app/src/desk/{health,grouped}.rs, app/src/journal.rs, --ask problems (without --json, which nothing reads) |
| `app/prp_fields.py` | files/src/material.rs; app/src/titles.rs `vertex_colors` (2026-12-26). classify_fields is a hand-written list, left out on purpose; read side by side on 2026-12-26: `texture_switched_off` same (`Shaders::switches`); the words for the vertex colours are shorter |
| `app/kept_icons.py` | app/src/desk/views.rs, app/src/saved.rs (`keep`), app/src/desk/icons.rs; read side by side on 2026-12-26: views the same; the icon of last time is not kept, the Rust list is there before it is needed |
| `app/recent_assets.py` | app/src/desk/marked.rs; read side by side on 2026-12-26: the same |
| `app/region_ambients.py` | files/src/regions.rs; app/src/shelf.rs (read side by side 2026-12-26: same) |
| `app/result_folder.py` | app/src/desk/extract.rs (folder_of, /select); read side by side on 2026-12-26: the same |
| `app/riders.py` | effects/src/pushed.rs, crowd/src/drawings.rs, app/src/moves.rs; read side by side 2026-12-26: same, but who stands on the ground goes only with what stays (on purpose) |
| `app/rigid_bodies.py` | effects/src/rigid_bodies.rs, film.rs, app/src/collider.rs; the shader compared by a script 2026-12-26: every line of Python is in it, Rust adds flat slabs that tip, rods and small things |
| `app/scene_layout.py` | files/src/scene.rs, app/src/desk/scenes.rs; read side by side on 2026-12-26: the same |
| `app/scene_panel.py` | app/src/desk/arrange.rs; read side by side on 2026-12-26: the same |
| `app/seen_surface.py` | crowd/src/names.rs, surface.rs; read side by side 2026-12-26, same |
| `app/sequence_events.py` | files/src/people/assets.rs; read side by side 2026-12-26, same |
| `app/sequence_models.py` | files/src/sequence.rs, parts.rs, people/mod.rs; read side by side 2026-12-26, same |
| `app/sequence_names.py` | app/src/named.rs, plays.rs; read side by side on 2026-12-26: the same |
| `app/sequence_sounds.py` | sound/src/cues.rs, library.rs; read side by side 2026-12-26, same |
| `app/shader_defines.py` | values are read where used (files/src/shadow.rs and others); read side by side on 2026-12-26: its three numbers are read in Rust too: BRDF_SHADOW_RADIUS and BRDF_SHADOW_SAMPLES in shadow.rs, MAX_ANISOTROPY in surface_rules.rs (1800; for 117 Rust reads the samplers in the exe) |
| `app/shadow_glide.py` | render/src/split.rs; files/src/shadow_parts.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/shadow_partitions.py` | render/src/split.rs, sun_box.rs (read side by side 2026-12-26: same) |
| `app/shadow_partitions_117.py` | files/src/shadow_parts.rs; render/src/split.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/shadow_partitions_1800.py` | files/src/shadow_parts.rs; render/src/split.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/shadow_rules.py` | files/src/shadow.rs; render/src/sun_box.rs (read side by side 2026-12-26: same) (2026-12-26: the numbers that both read out of the installed games are the same) |
| `app/shaken_ways.py` | effects/src/leaving/shaken.rs, slammed.rs; read side by side 2026-12-26: same, but dust falls later before the house gives in, and what would hang over the ground falls (on purpose) |
| `app/shards.py` | effects/src/breaks.rs, cells.rs, chunks.rs, ruins.rs; crowd/src/drawings.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 3.6e-15 |
| `app/sharpen_117.py` | files/src/sharpen_117.rs (read side by side 2026-12-26: same) |
| `app/shell_ride.py` | effects/src/shell_ride.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 6.4e-14 |
| `app/shelling.py` | effects/src/barrage.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): part of the 640 plans |
| `app/ship_modules_117.py` | files/src/ships.rs, mounts.rs; read side by side on 2026-12-26: same; Rust also builds what a PrebuiltShip carries |
| `app/ship_placement_117.py` | files/src/ships.rs, mounts.rs; read side by side on 2026-12-26: same; Rust also builds what a PrebuiltShip carries |
| `app/shortcuts_dialog.py` | app/src/desk/shortcuts.rs; read side by side on 2026-12-26: the same |
| `app/shots.py` | effects/src/volley.rs, shots.rs, render/src/rings.rs; read side by side 2026-12-26, same |
| `app/slice_hole.py` | app/src/slicing.rs, burn/hole.rs; read side by side 2026-12-26, same |
| `app/slice_tool.py` | app/src/slice_tool.rs, picture.rs, burn/; read side by side on 2026-12-26: the tool, its texts, clicks and directions: the same; read side by side 2026-12-26, rules and numbers the same |
| `app/slow_motion.py` | effects/src/clock.rs; compared by numbers on 2026-12-25 (show-effects-polish.md, "The effects in Rust"): 2.4e-13 |
| `app/small_things.py` | crowd/src/cutting/things.rs, woven.rs, motion/alone.rs; read side by side 2026-12-26, same |
| `app/sound_common.py` | sound/src/library.rs, books.rs, media.rs; read side by side 2026-12-26, same; 128 clips are kept (Python 48), no file cache of the codebooks |
| `app/sound_output.py` | sound/src/timeline.rs, mixer.rs, output.rs, player.rs; read side by side 2026-12-26, same; on purpose: exact pitch without steps, sounds start on time and none is left out for a late decoding |
| `app/sound_random.py` | sound/src/chance.rs; read side by side 2026-12-26, same |
| `app/sound_random_117.py` | sound/src/rules_117.rs, chance.rs; read side by side 2026-12-26, same |
| `app/sound_random_1800.py` | sound/src/rules_1800.rs, chance.rs; read side by side 2026-12-26, same |
| `app/sound_view.py` | app/src/desk/listen.rs; read side by side on 2026-12-26: the same |
| `app/sounds_117.py` | sound/src/rules_117.rs, library.rs; read side by side on 2026-12-26: an asset with an empty template must take that of its base (962 assets of 117, other sounds for 8 .cfg); mended in Rust |
| `app/sounds_1800.py` | sound/src/rules_1800.rs, library.rs; read side by side 2026-12-26, same; on purpose: +6 dB (Python -6), as Rust gets quieter with the distance (ear.rs); region and time of day count |
| `app/speed_line.py` | app/src/speed.rs, app/src/desk/note.rs; read side by side on 2026-12-26: the same |
| `app/ssao_glsl.py` | render/src/hlsl.rs (read side by side 2026-12-26: same) |
| `app/ssao_shader_117.py` | render/src/hlsl.rs; shaders/occlusion_117.glsl (read side by side 2026-12-26: same) |
| `app/ssao_shader_1800.py` | render/src/hlsl.rs; shaders/occlusion_1800.glsl (read side by side 2026-12-26: same) |
| `app/standing_on.py` | crowd/src/ground.rs; read side by side 2026-12-26, same |
| `app/state_clock.py` | files/src/sequence.rs, gate.rs, app/src/clock.rs; compared 2026-12-26: named numbers by script, same |
| `app/story_cuts.py` | crowd/src/cutting/story_cuts.rs, faces.rs; compared 2026-12-26: every named number by script, same; the rules read |
| `app/strips.py` | crowd/src/cutting/strips.rs; read side by side 2026-12-26, same |
| `app/studio_controls.py` | app/src/desk/lighting.rs; read side by side on 2026-12-26: the same |
| `app/studio_lighting.py` | render/src/studio.rs; app/src/wishes.rs, desk/lighting.rs, shown.rs (seen) (read side by side 2026-12-26: same) |
| `app/studio_worlds.py` | render/src/studio_worlds.rs (read side by side 2026-12-26: same) |
| `app/surface_points.py` | crowd/src/surface.rs; read side by side 2026-12-26, same |
| `app/swept_away.py` | effects/src/sweep.rs, pushed.rs; read side by side 2026-12-26, same |
| `app/taking_part.py` | effects/src/taking_part.rs; read side by side 2026-12-26, same |
| `app/targets.py` | effects/src/targets.rs; read side by side 2026-12-26: same; Rust puts more points on large triangles |
| `app/terrain_stone_nodes.py` | files/src/nodes/rocks.rs, app/src/desk/blender.rs, export/src/looks.rs; read side by side on 2026-12-26: the same |
| `app/text_find.py` | app/src/desk/texts.rs; read side by side on 2026-12-26: the same |
| `app/text_preview.py` | app/src/desk/readable.rs; read side by side on 2026-12-26: the same |
| `app/texture_facts.py` | app/src/naming/clicked.rs, desk/piece.rs; read side by side on 2026-12-26: the same, but the mesh is measured as it stands when its movement begins, not at the moment of the click |
| `app/texture_strip.py` | app/src/desk/strip.rs; read side by side on 2026-12-26: the same |
| `app/thud.py` | effects/src/thud.rs; read side by side 2026-12-26: same for Anno 1800; Anno 117 has its own shake in camera_shake.rs |
| `app/title_bar.py` | app/src/desk/mod.rs (DwmSetWindowAttribute); read side by side on 2026-12-26: the same |
| `app/tooltip.py` | app/src/desk/hint.rs; read side by side on 2026-12-26: the same |
| `app/triangle_faces.py` | crowd/src/faces.rs; read side by side 2026-12-26, same |
| `app/troop_117.py` | app/src/burn/troop.rs; read side by side 2026-12-26, exe addresses and numbers compared, same |
| `app/tumbling.py` | crowd/src/turning.rs; read side by side 2026-12-26, same |
| `app/turntable.py` | app/src/opening.rs, app/src/desk/does.rs; read side by side on 2026-12-26: the same |
| `app/turret_mounts.py` | files/src/mounts.rs (read side by side 2026-12-26: same) |
| `app/used_files.py` | app/src/desk/used.rs; read side by side on 2026-12-26: the same |
| `app/view_state.py` | app/src/picture.rs (Before, Kept), opening.rs, choice.rs; read side by side on 2026-12-26: the same but for one: the user's own view now stays when a film runs |
| `app/viewer_menu.py` | app/src/desk/menus.rs; read side by side on 2026-12-26: the same |
| `app/viewer_sound.py` | app/src/desk/sounds.rs; read side by side on 2026-12-26: the same |
| `app/volley.py` | app/src/burn/volley.rs, crew.rs, troop.rs, flight.rs; read side by side 2026-12-26, rules and numbers the same |
| `app/way_home.py` | effects/src/home.rs; read side by side 2026-12-26, same |
| `app/weather_117.py` | files/src/wind.rs (read side by side 2026-12-26: same) |
| `app/weather_1800.py` | files/src/wind.rs (read side by side 2026-12-26: same) |
| `app/wwise_bank.py` | sound/src/bank.rs, bank_135.rs, bank_172.rs, bank_list.rs, tree.rs; read side by side 2026-12-26, same; on purpose: Rust also reads states, switches by value, curves by distance, all volumes of a bus and the quietest loudness |
| `app/wwise_curves.py` | sound/src/curves.rs; read side by side 2026-12-26, same; on purpose: a value that nobody sets has the one of the banks, Python left its curve out |
| `app/wwise_vorbis.py` | sound/src/vorbis.rs, books.rs, bits.rs, transform.rs; read side by side 2026-12-26, same; on purpose: of a packet that ends early the part already read is kept (Vorbis I), Python dropped it |
| `app/xml_indent.py` | app/src/desk/readable.rs; read side by side on 2026-12-26: the same |
| `tools/audits/audit_effects.py` | research/src/lacks.rs (effects and pictures that are named and not shipped). Not moved, not needed: the comparison of two Python readers, and why an effect never shows (needs the Python clocks) |
| `tools/audits/audit_sequences.py` | research/src/lacks.rs (numbers out of range, animations, meshes and joints). Not moved, not needed: the comparison of two Python readers, and clips that no .cfg names. Python also took a file of the same name from another folder; Rust does not, and neither does the game (ANNO117-01-CONTAINER.md, point 11): the flamingos and the crowned crane stand still |
| `tools/audits/crosscheck_exe.py` | research/src/{exe,named,tags,code,proof}.rs (names, code that loads them, instruction bytes) |
| `tools/audits/exe_readers.py` | research/src/{tags,fields,serializers,records}.rs (tag, schema, catalog give reader, names and field offsets) |
| `tools/bake_sky_117.py` | files/src/daylight_117.rs, files/src/atmosphere_117.rs (computed at run time; app/sky_117.json not needed by Rust) |
