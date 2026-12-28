# Developer tools

None of these is part of the program for the user. Run them from the project root. The `.exe` files
are built from `rust/`; the Python ones test the old Python window and go together with it.

| Script | Purpose |
|---|---|
| `verify_static_render.py` | Render sample packages through Blender and validate the PNG output. |
| `anno_research.exe` | Search a whole Anno exe (117 or 1800) or all archives of a game, built from `rust/research`. **First of all `both about <name, asset number or address>`** (about a second): what the settings files of both games say, with the defaults, who reads it in the exes, and what our notes and code say. `short <address>`: a whole function as short formulas, in half a second and about a tenth as long as `code` (`--bare`: without the lines on what it calls); read it first, and prove what you claim of a function with `code`. `formula <hex bytes>`: the same for instruction bytes that you type. `run <address> <values>`: a function of the game calculates with your numbers, to check a formula and never as a source of values. `twin`: the likely twin of a function in the other game, or in a newer build (`--other <exe>`); `pattern`: code by its bytes; `number`: where a constant stands and who takes it; `class`, `differ`: tables of functions, their family and where they differ; hits of `field`, `writers`, `global` and `refs` show their instruction. Then: strings and their users, references, who reads and writes fields, from a tag to its reader, whole readers with the classes inside, constants, tables of functions; every archive entry, the files the game sees, all tags; `addresses`: whether the decoded addresses in the Rust sources still fit both exes; `crosscheck`: our Rust code beside the shipped files and the exe (paths and names that are not there, tags that we never read, all readers); `where`: one tag in files, exe and our code. `<game> short <address>`: a whole function as short formulas, the map of it (what one cites comes from `code`); `<game> callers <address>`: who calls it, each call as a formula with what it hands over; `<game> field <offset>`: who reads or writes that place of a structure (all since 2026-12-27). Start it without words for help. Use it before a bridge scan. |
| `anno_research.exe 117 database` | Reads a saved Binary Ninja database as a file, without Binary Ninja running (since 2026-12-27): `tools/Anno117.exe.bndb`, or the file named behind it. Two seconds for 11 GB. Writes `tools/Anno117.exe.known`: where the functions begin in the newest saved state and the names that Binary Ninja did not make up (library functions, imports). `short` and `code` then show a function's name in their head and the names of what it calls. Run it again after the database was saved anew. Not in it: cross references and decompiled code. The source (`database.rs`, `known.rs` in `rust/research/src`) comes into the project with the main chat's next set of files. Since 14:35 it also writes `tools/Anno117.exe.carried`: 143,224 uses of 60,402 addresses outside a function that no instruction of that function names; `refs <address>` lists them as `carried` lines and `about` counts them (leads: confirm with `code`). `database weight [file]` tells what makes a database heavy. Both files in 7 seconds. Sources: `rust/research/src/database.rs`, `known.rs`, `states.rs`, `carried.rs`; the layout of the file: `tools/dev/binja/README.md`, "A saved database read as a file". |
| `anno_research.exe both sweep meshes`, `materials`, `cloth` `<game folder> <out.tsv>` | Our readers and the cloth with everything that a game ships: every .rdm read; every ShaderID with its effect, and entries that nobody draws; two seconds of wind on every cloth. Half a minute each. Replaces the three `audit_*` scripts above that count for the Python program. (In `rust/research` since 2026-12-26; in this folder with the next build.) |
| `anno_bench.exe` | For whoever works here, built from `rust/bench`; without words it tells all of its commands. `compare <a> <b> [--out <png>]`: how many pixels of two pictures differ and how much, exit code 1 when any do. `sheet <png> <a,b> [<c,d>]`: pictures side by side. `distances <exe> <game> <cfg> <folder> --switch "--still small"`: an object from many distances with and without a switch, each picture in its turn, compared at once. `tags <file>`: all tags of a FileDB file. `copy new, diff, sync, lost <folder>` and `copy into <folder> <name>`: a copy of `rust/` to work in, what others changed joined into it, and all your files into the project at once with a backup; nothing is written when somebody else has changed one of them. Each copy needs a `CARGO_TARGET_DIR` of its own, and so does a check of the project: with a shared one cargo takes parts of the other copy for new and shows errors that are not there. |
| `bn.exe`, `binja/` | Questions to the open Binary Ninja about the exes in `tools/`, built from `rust/binja`; read `binja/README.md` first. |

For the games and for Blender:

| Script | Purpose |
|---|---|
| `../blender-scripts/studio_worlds_from_blender.py` | Writes `app/studio_worlds.py` and `app/studio_pictures/`; run by Blender. |
| `anno_radius.exe` (Rust; before: `anno1800_radius_uncap.py`, kept until the Rust one was tried in the running game) | Changes the free-area radius in the running game Anno 1800 (docs/anno1800/gameplay/free-area.md); no part of the app. |

Examples:

```powershell
python tools\dev\verify_static_render.py
```

Generated files go to `reports/` and `logs/` (both ignored by git).

## `verify_static_render.py` fixtures

The script exits 1 when a render FAILED, a corrupt input rendered, a bad PNG
passed the validator, or a GLB fixture is missing; it exits 0 only when every
check passed. It needs Blender and these four GLBs in `reports/`, which git
ignores, so a fresh clone has none of them:

| Fixture | Source |
|---|---|
| `scene-marker-e2e.glb` | Anno 117 `fire_basket_01_burning.cfg` package |
| `institution-01-package.glb` | Anno 117 `institution_01.cfg` package |
| `marsh-aurochs-package.glb` | Anno 117 marsh aurochs package; source CFG not recorded, most likely `data/base/graphics/celtic/buildings/production/marsh/aurochs/marsh_aurochs.cfg` |
| `anno1800-3rd-party-06-package.glb` | an Anno 1800 package from `data/graphics/buildings/3rd_party/3rd_party_06/`; which CFG there was used is not recorded |

All four are complete-package GLBs from the Asset Browser's package builder.
To regenerate one, open the CFG in the Asset Browser, press **Export GLB**
(complete package) and save it under the name above in `reports/`.

`tracing/`: plays effects of the Show menu in the real program and writes down every picture. `python -m tools.dev.tracing 117 celtic_townhall "Shelled"`; `--speed` for times alone, `--sheet 2` for a sheet of pictures 2 seconds apart, `--app <folder>` for another copy of `app/`. Marks: FREEZE (with the Python stack), JUMP in brightness (with the pictures before and after), CHANGE of the light, ERROR, DRIVER (what the graphics driver itself reports). Results in `reports/tracing/`. In a script of your own one call brings all of it, strip, panel and recording: `record = recorder.watch(app, viewer, "117", model, what, folder)`, at the end `record.stop()`.

The Rust program tests itself (`tools/bin/anno_asset_browser.exe`), with `--model "<game folder>" <cfg>` first:

- `--check <file.tga> --short [--show "<name>" <second>]`: one picture without a window, the OpenGL error, and the graphics driver's own warnings (`--driver` for those in the window). Add `--live 0` when it is about distance (simpler meshes, small parts left out, `--as-from`): without a step none of that acts.
- `--check --record <folder> --show "<name>"` (or `all`): a whole show without a window at 60 pictures a second; `trace.jsonl` has a line for each picture, `marks.txt` what was SLOW, each JUMP in brightness (with the pictures before and after it) and each ERROR.
- `--check` draws a stand-in unless `--model <folder of the game> <.cfg or .rdm>` names an object: two objects with the same picture mean that word was missing.
- With `--record ... --show ... --sheet <seconds between pictures>`: `--short` draws only what the sheet needs, `--from <second>` begins later, `--dots 3840x2160` gives wide pictures (a square one cuts off the sides): a film in 4K in a fraction of the time.
- `--views <yaw,pitch,zoom[,x,y,z]> ... [hunt]` with `--check --record <folder> --show "<name>" --limit <second> --dots 3840`: the state at that second from each of these places in 4K, `view_<n>.png` (yaw not negative: 350, not -10). `hunt` looks by itself for what hangs free in the air, writes it by name into `hanging.txt` and takes close-ups of it. People and animals are not in that list: look at them in the pictures.
- `--views` with `--check <file.tga> --short --second <n> --dots 3840` (no show): the same for an object as it stands. x,y,z count in sizes of the object from the middle of its ground, not in metres (`0,0.2,0`); `32m` instead of a zoom: so far away, always the same.
- `--check --times`: how fast it is at 4K.
- `--check <file.tga> --ways` (from v0.0.15; `rust/app/src/film_ways.rs`): plays every show of the open object to the end of its film, without drawing, and tells one line for each: the largest step of the film camera from one picture to the next (in sizes of the object) and its largest turn, the steps that are leaps (more than a quarter of the size or 20 degrees: a cut that is meant shows here too), how long the middle of the object is outside the picture, the fewest corners of its box in a picture, how long the camera stands in the box of a part as that rests, and whether it is home again. A place to look at, not a verdict: then `--views` at that second.
- `--check <file.tga> --sounds` (`rust/app/src/film_sounds.rs`): plays every show of the open object without a window and tells for each sound how often, from when and how loud it plays, how loud it is alone (`SILENT` under -50 dB), and `LATE` when it was told after its moment. How loud one sound is from 15 to 300 m: the ignored test `how_far_a_show_is_heard` of `anno_sound` (ANNO_GAMES, ANNO_SOUNDS=147816:987780395).
- `--test`: a window that keeps to its own part of the main screen: alone it has all of it, beside other tests a quarter, a fifth waits. `--test alone` waits until no other test is there and has the screen for itself. A test that crashes gives its place back.

`tools/dev/keep_working.exe` (`rust/research/src/bin/keep_working`) is no command for a person: Claude Code asks it each time a chat wants to end its turn (`.claude/settings.json`, on the user's word, 2026-12-26). How it decides: the head of `docs/shared/plans/work-lists.md`. A chat without a `Chat:` line there is left alone. To switch it off, take the `Stop` part out of `.claude/settings.json`.

Several chats share this computer. `tools/dev/quietly.exe` gives each command its turn, in the order in which they came; one that lacks memory or wants to be alone lets the others go first for ten minutes, then it keeps them back, but only while somebody works and will give memory back (since 2026-12-26, 20:15); run it in the background, and it tells its chat when it is done:

- `quietly.exe build <command>`: builds, tests, checks. Four at once, while no viewer runs and at least 3 GB are free. While somebody makes a picture, or waits for the memory of those that work, a build begins only with 6 GB free; after ten minutes 3 are enough again, and the next picture comes only when the builds that this one kept waiting have begun. When nobody works, a picture that waits for memory holds nobody back. With less than 6 GB free the builds begin 40 seconds apart, so that each sees what the one before takes (both since 2026-12-26, 22:29). They get only the time of the processor that nobody else wants, on every core (measured 2026-12-26 beside Binary Ninja's analysis: half of the cores made them twice as slow). While the user has the program open they work on half of the cores, from the moment he opens it until he closes it (since 2026-12-27). So leave `nice` and `start /low` away, and give cargo `-j 4`: with `-j 1` or `-j 2` a single large crate is compiled by one or two threads.
- A `build` that draws on the graphics card waits as a `picture` does, by itself, and is not ended after 15 minutes: the viewer, `cargo run -p anno_app`, and tests of `anno_app`, `anno_render` and `anno_screen` with `--ignored` or `--include-ignored` (only those open a window for the card; a plain `cargo test -p anno_app` stays a build). It reads the words of the command, of `bash -c "..."` and of a `.sh` file; what a shell works out itself (`$EXE`) it cannot see: say `picture` there.
- `quietly.exe picture <command>`: the viewer without a window (`--check`), when only the picture counts and not the time it takes. One at a time, beside builds, with 4.5 GB free; ended like a look.
- `quietly.exe unseen <command>`: a window that nobody has to see. It opens on a desktop of its own, which is on no screen, and takes the turn of a picture. For tours of the window (below). Not for speed: that needs the real screen.
- `quietly.exe look <command>`: a window, a film or a measurement of speed. Alone and at full speed: it waits for the builds that run, and new ones wait for it. Needs 6 GB free. It is ended after 15 minutes of work.
- `quietly.exe <command>`: at low priority and on half of the cores without a turn, for something small.
- **Short of memory a job is held back, not ended** (user rule, 2026-12-27; all four kinds with a turn, builds too). With 2.2 GB free it all but stands still and takes no more; it goes on with 2.8 GB free, or after half a minute for a try, one held job at a time. Its line says `held back` and `goes on`; a look that was held says that its times do not count. One held job is ended only when 0.5 GB stay free for eight seconds, or when all held jobs stand for three minutes with less than 1.2 GB: exit code 75, ask again. So no chat needs a memory guard of its own that ends jobs.

A tour uses the window of the Rust program by itself and writes down what each control does: `tools/dev/quietly.exe unseen <exe> --tour <file>`. Give it settings of its own (`APPDATA` set to a scratch folder), so that the user's are not touched. One step a line in the file: `game Pax Romana` or `game 1800`, `open <file>`, `search <text>`, `choose <line>`, `press <text> [#n]`, `do <command> [@ <menu>]`, `each <menu>`, `each all`, `each part`, `each line`, `skip a; b` (never use these), `write <field> <text>`, `key [ctrl+][alt+][shift+]<name>`, `answer <button or path>`, `wait <seconds>`, `tells` (all that is in the window, each part with its hint; the time with the hint the resting mouse would get), `reads <field>` (the text of a field such as `Messages`, `Facts`, `InText`, a line each), `look <file.png>` (the window as it is drawn, and each further window of the program as `<name>_<n>.png`), `picture <name>`, `row <n> [menu]` (a click on that row of the list, or its menu), `sign <n>` (a click on the sign before the thing in that row), `pull <from> <to>` (the mouse held down from one row to another), `wheel list|picture [notches]`, `size <wide> <high>`, `slide <n> <0 to 1>` (the n-th slider), `light <n> [twice | 0 to 1]` (a slider of the light settings), `panel tells` | `panel press <box or button>` | `panel write <n> <text>` (the whole panel of the light settings, one box or button of it, or the field of the n-th slider; from v0.0.15), `stop <seconds>` (Stop is pressed so long after the next job began), `shut` (every window but the main one). After each step the tour says what changed; a step that cannot be done says WRONG. Skip what writes outside your scratch folder. "Save picture (PNG)" and F12 write below Temp on a tour (from v0.0.15; set `TEMP` and `TMP` to your scratch folder), before that into the pictures of the user: skip them there.

Each job leaves one line in `logs/quietly.log`: when it asked, which turn, how long it waited and worked, how it ended, whether it was held back or halved, the folder and the command. A job that is ended together with `quietly.exe` from outside leaves none. Over 1 MB the file begins anew (`quietly.log.1` keeps the last one).

The answer is the exit code of the command; 75: no turn, ask again: a picture keeps its place in the line for 90 minutes, a build or a look for 30 (who asks again stands at the end). A picture that waits says who has the turn and since when (`logs/quietly.turn`). A command that is ended gives its turn back. A file with the ending `.sh` is started with `bash` in front. The turns count only for what is started this way.
A recorded test tells how much other programs used.

Which tool for which question:

| Question | Tool |
| --- | --- |
| What jumped, froze or failed, and when? | `--check --record` (above) |
| What does the graphics driver say? | `--check --short`, or `--driver` in the window |
| Which drawing pass or thread is the slow one? | View > Inspect in the program (`rust/app/src/limit.rs`, `trace.rs`) |
| Why does this one picture look wrong: each draw call, texture, shader? | RenderDoc (installed; core profile only). For our own viewer's faults, never as a source of game values (AGENTS.md section 2) |
| Did a change alter a picture? | `anno_bench.exe compare` |
| Does the program keep memory, the card's memory, handles or threads, or open slower and slower? | `quietly.exe unseen anno_bench.exe leaks <exe> <new folder> --rounds 4`: the same objects round after round, a table (`told.txt`), exit code 1 over a limit. The program has to lie outside the project, else it writes into its logs. The run ends itself after `--minutes 14`, as a turn ends after 15, and tells what it has: some 80 openings with `--stay 3`, 100 with `--stay 1.1`. `samples.csv` grows while it runs |
| Which show leaves something behind in memory? | `quietly.exe unseen anno_bench.exe shows <exe> <new folder> <list>`: one object plays each show of the list three times (`<show> @ <menu>`, a line each), another object is opened after each time, and what is held there is compared with the time before. Memory goes up and down by some 60 MB from one time to the next, so the row `all` counts: after the last time against before the first. In a window that nobody sees a wait lasts about 2.6 times as long as it says: with `--stay 10` seven shows are the most for one run |
| Do the pictures reach the screen evenly? | `anno_screen.exe` (`rust/screen`), by itself in every `tracing/` test (all pictures in `screen.csv`); for any window: `python tools/dev/tracing/screen_times.py <window handle> <seconds>`. Needs no administrator rights: Windows tells it each change of the screen (desktop duplication); the sums are those of PresentMon |
| Where does compiled Rust spend its time? | the counters of `rust/bridge/src/spent.rs`; Tracy (not installed) for more |

`film/`: recorder of the showcase video (`film.py` takes the pictures in the real app, `encode.py` joins them into a video with Blender's Python).
