# Documentation index (Anno Asset Browser)

Start here. The rules for agents are in `AGENTS.md` at the project root and in `docs/shared/rules/`.

The manual for users (every command, option and recipe) is `shared/manual.md`; the short front page is `README.md` at the project
root, with its picture in `pictures/`.

## Where to write

- **A fix, check or open issue** goes into the topic file under `shared/fixes/`. Each topic file has a contents list, then "Open issues", then one section per subject.
  - Add to the section that fits. A new section gets a short title with the date, and a line in the contents list.
  - A new open issue goes under "Open issues", starting with `- OPEN`.
  - When one is solved, move it to its section, start it with `- DONE (date, what solved it), was OPEN`, and never leave it in the list.
  - Point to another entry by file and section title, never by "above" or "next entry": entries move.
- **A number measured from the game files** goes into `shared/engine/game-data-scan.md`.
- **Something decoded for one game only** goes under `anno1800/` or `anno117/`.
- **Search first and update the existing file.** Make a new file only for a new subject.

## Rules (`shared/rules/`)

| File | Holds |
|---|---|
| `AGENT_PRINCIPLES.md` | Working rules for this folder and the general principles |
| `PYTHON_AGENT_CLEAN_CODE_STANDARD.md` | Code standard, applied after the tests pass |
| `RULES.md` | How a claim about the game exes is proven and quoted |

## Plans (`shared/plans/`)

| File | Holds |
|---|---|
| `engine-work-plan.md` | DeepSeek's queue, only what our program needs, with the form of an answer (E), engine managers (M1 to M10) and the decode plan (A to D) |
| `mail.md` | Mail between the main chat and DeepSeek: one line per message, added at the end (the helpers use the app's own messages) |
| `work-lists.md` | What each chat works on, what comes next, and how it is proven |
| `python-to-rust.md` | Every Python file: done in Rust, partly, missing, not needed, or for Blender |
| `rust/app/CHANGELOG.md` (not in `docs/`) | Change log of the Rust program in `tools\bin`: per version what was added, changed, fixed, and how it was checked |
| `showcase-video.md` | Shot list of the Discord video of the exploded view |
| `show-effects-polish.md` | What to polish in the effects of the Show menu, and who does it |
| `cut-of-picture.md` | How `rust/app/src/picture.rs` is cut into 12 files without changing what it does: the owner of each part and the order |

## Fixes and open issues, by topic (`shared/fixes/`)

| File | Holds |
|---|---|
| `animation-and-feedback.md` | Clips, sequences, skinning, bone links, feedback actors |
| `app-and-tools.md` | Asset list, search, viewer controls, scenes, logs, launchers, tests, refactoring |
| `assets-and-packages.md` | Archive reading, file resolving, package building, states and variants, disk writes |
| `blender-and-export.md` | Blender add-on, round trips, GLB export, static renders |
| `cloth-and-plants.md` | Cloth, wind, plants and grass |
| `ground-water-and-placement.md` | Terrain height, ground sheets, water, placement |
| `particles-and-effects.md` | Fire, smoke, spray and other particles |
| `performance.md` | Load time, memory, caches, frame time |
| `rendering-and-materials.md` | Shaders, materials, textures, lighting, shadows, post effects |
| `sound.md` | Object, sequence and feedback sounds |

## Engine and game data, both games (`shared/engine/`)

| File | Holds |
|---|---|
| `engine-managers.tsv` | Every engine manager with address, evidence, status and next step |
| `engine-readers.md` | How values are read from the exes and shipped files at run time |
| `feedback-actors-timing.md` | Feedback actors: timing, movement, placement |
| `game-data-scan.md` | Counts and rules measured over all shipped files |
| `hand-written-values.md` | Typed values still in the code, and where each should come from |
| `shaders-117-1800.md` | Shader IDs, effects and render passes of each game |
| `blender-addon-unified.md` | The Blender add-on for both games |

## Names in the exes (`anno117/engine/names/`, `anno1800/engine/names/`)

All texts that the code of each exe uses, with their address and the functions that use them: the pink names of
Binary Ninja. Look here first when you search for something in an exe.

| File | Holds |
|---|---|
| `ANNO<game>-NAMES-FUNCTIONS.md` | Names of the game's own functions, as its logs have them |
| `ANNO<game>-NAMES-WORDS.md` | Tags of game files, settings, shader constants, fields |
| `ANNO<game>-NAMES-FILES.md` | Files that the code names |
| `ANNO<game>-NAMES-MESSAGES.md` | Errors, logs, labels |
| `ANNO<game>-NAMES-CLASSES.md` | The few classes whose names are not scrambled, with their function tables |

- From a name to its code: search the word, then go to the function in Binary Ninja (key G, paste the address).
- From an unknown function to its meaning: search its address, `sub_143212c80` as `0x143212c80`, in all five files.
- Written by `tools/dev/anno_research.exe <game> names <folder>` in a second; run it again after a game update. Left
  out: numbers and texts of one or two letters, and names that only code reaches in another way than `lea` or a table.

## Engine maps

Brought here from IslandEditor-Old on 2026-12-25 and kept from now on in this folder only. Search them before you decode something: `grep -rn "<name or address>" docs/anno1800/engine docs/anno117/engine`. Some are larger than 1 MB, so search, do not read them whole. Lines marked as taken from old docs are leads until they are proven (`AGENTS.md` 3). Paths in them that start with `tools/`, `work/`, `research/` or `src/` mean the old project's folders, and so does a `docs/...` path that is not here (`IslandEditor-Old/Old docs/`). That is where a finding came from, not what to use: work only with `tools/Anno1800.exe` and `tools/Anno117.exe` of this project (`AGENTS.md` 7). The Anno 117 maps were made from an older build and say so at the top.

**The whole run in one list (2026-12-27):** each of the two engine maps begins with "The whole run, from start to finished picture": program start, archives, game data, window, engine, main loop with its jobs, session loading, one frame, shutdown; every row with function address, call address and the document that tells more (`anno117/engine/ANNO117-ENGINE-MAP.md`, 87 rows; `anno1800/engine/ANNO1800-ENGINE-MAP.md`, 81 rows). Start there before you search.

| Folder | Holds |
|---|---|
| `anno1800/engine/ANNO1800-ENGINE-MAP.md` | Start for Anno 1800: systems, managers and how they hang together |
| `anno1800/engine/managers/` | Texture manager; `ANNO1800-OPTIMIZATION-MAP.md`: every system that makes the engine fast, beside our Rust program, and the notes of the developers (section 5) |
| `anno1800/engine/rendering/` | Animation, camera, decals, frame passes, lighting, materials and shaders, ocean addresses, post effects, props, renderer core, shadows, terrain, vegetation, water |
| `anno1800/engine/resources/` | Archives and FileDB, file types, models, meshes and skeletons (04), object configs, interface files, archive scan, reader inventory, sound, streaming, textures (05) |
| `anno1800/engine/runtime/` | AI, asset lists, diagnostics, engine settings, graphics settings (17), gameplay, input, jobs, load sequence, object state, Python scripting, render command queue, window |
| `anno1800/engine/world/` | Feedback, island data, island documents (07), sessions |
| `anno117/engine/ANNO117-ENGINE-MAP.md` | Start for Anno 117 |
| `anno117/engine/managers/` | Every manager name in the exe; `ANNO117-OPTIMIZATION-MAP.md`: every system that makes the engine fast, beside our Rust program, the notes of the developers (section 7, full lists in `reports/developer-notes/`), and how older addresses move to the installed exe |
| `anno117/engine/rendering/` | Cloth, effect binding, ocean, sky cube, TAA (SMAA T2x); older: shaders (06), atmosphere (06), splat order (22), render core |
| `anno117/engine/resources/` | File types, model and texture resolvers; older: container (01), index (02), formats (03), config (05), prop descriptor (13), archive descriptors |
| `anno117/engine/runtime/` | Engine settings, object transformers (COLOR_TRANSFORM); older: the exe (07) |
| `anno117/engine/world/` | Older: islands (04), game data (12), Bezier paths |
| `shared/engine/DECODED-FINDINGS.md` | One row for each fact found in the old documents of both games |

Left behind, because they are about the old viewer and not the games: the hard-code audits, viewer debugging, the runtime architecture plan, porting and mod notes.

## One game only

| File | Holds |
|---|---|
| `anno1800/engine/data-loading-speed.md` | How the Anno 1800 engine makes its data fast, its quality settings and limits |
| `anno1800/engine/fire-incident.md` | How a burning house is shown in Anno 1800: places, effects, growth |
| `anno1800/gameplay/free-area.md` | Free-area productivity (lumberjacks, hunters, tree planters) |
| `anno117/engine/arrow-flight.md` | How an arrow flies in Anno 117: speed, angle, curve, the archer's shot |
| `anno117/engine/data-loading-speed.md` | How the Anno 117 engine makes its data fast, its quality settings and limits |
| `anno117/engine/fire-incident.md` | How a burning house is shown in Anno 117: places, effects, growth |
| `anno117/engine/runtime/ANNO117-SHIP-MODULES.md` | How Anno 117 sets up a ship's 8 module slots and its first modules (E45 `ships.rs`) |

## Audits (`shared/audits/`)

| File | Holds |
|---|---|
| `architecture-audit.md` | `app/` structure, dependency graph and refactoring order of the Python app (2026-12-07 and 2026-12-20); sizes have grown since. Useful for what depends on what while it moves to Rust |

## Old names

`docs/bug-hunt-plan.md` was split on 2026-12-22 into the files under `shared/fixes/`, plus `shared/plans/engine-work-plan.md`, `shared/engine/engine-readers.md`, `shared/engine/hand-written-values.md` and the two `data-loading-speed.md` files. `docs/anno1800-free-area.md` is now `anno1800/gameplay/free-area.md`. Every other file kept its name and moved into a folder above. Taken out on 2026-12-25 as outdated: `shared/archive/` (two old work plans, two old test lists) and `shared/audits/root-audit.md`; see `shared/fixes/app-and-tools.md`, "What was taken out".
