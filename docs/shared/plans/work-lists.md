# The team's plan (both games)

Only the main chat changes this file (`AGENTS.md`, section 6). A helper reads its row and its jobs when it starts and after its
conversation was shortened; new jobs come by message from the main chat, which writes them here too. The lists of before the restart
of 2026-12-27 stand in the repository's first entry: `git show bb8a7e5:docs/shared/plans/work-lists.md`.

`[ ]` open, `[>]` being done, `[w]` waits for a job that runs or for another chat, `[?]` only the user can decide, `[x]` merged into
`main` and seen working (with its commit).

`CHATS` below stands for `C:/Users/vadim/.claude/projects/C--Users-vadim-Desktop-anno-rda-extract/chats`. The folders of the five chats
of before the restart lie there (`renderer`, `people`, `archives`, `optimizations`, `window`): read only, take what you need into your
own notes; the main chat deletes them when nobody needs them any more. The `window` helper takes the old `CHATS/window` over as its
own (its `notes`, `tools` and `tours`; `work` and `handin` there are old copies, not to be built or changed).

## Who owns what

One owner per file. A row that is wrong, or a file that should move, is one message to `main`. A file that is not named here belongs
to the owner of its crate or folder.

| Helper | Whole crates of `rust/` | In `rust/app/src` | Also |
|---|---|---|---|
| `main` (the lead: plans, merges, builds, installs; no feature code) | `bridge` | `check`, `main`, `usage`; `build.rs` of `rust/app` | `rust/Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `rust/app/Cargo.toml`, `rust/app/CHANGELOG.md`; `AGENTS.md`, `README.md`, `docs/README.md`, this file; `tools/bin` |
| `drawing` (what is drawn, the light, the water, the speed of the pictures and of opening) | `render` with its shaders, `picture`, `screen` | `bringing`, `camera`, `card`, `card_test`, `cloudy`, `daylight`, `dice`, `driver_log`, `dyes`, `early_pictures`, `framing`, `front`, `glide_film`, `graphics`, `grid`, `holes`, `joined`, `lamplight`, `limit`, `model`, `models_117`, `opening_times`, `others`, `places`, `shaders_test`, `shown`, `simpler`, `sky_ahead`, `slicing`, `small`, `smoke`, `speed`, `stand_in`, `stills`, `sun_goes`, `sun_sides_test`, `surround`, `swaying`, `swept`, `tiny`, `trace`, `unit_scale`; `pace/` | lent from `files`: `water.rs`, `water_shader.rs`, `on_water.rs`, `planet_water.rs`, `ripples_117.rs`, `looks.rs`, `cloth_sheen.rs`, `torn_cloth.rs`, `cloth_afar_117.rs` of `files/src`; `docs/<game>/engine/rendering/`; `docs/shared/fixes/performance.md` |
| `shows` (the Show menu, the film camera, what moves: people, cloth, pieces) | `effects`, `crowd`, `cloth` | `airship`, `artillery`, `burns`, `camera_shake`, `carried`, `cast`, `cloud`, `collider`, `colors`, `cuts`, `debris`, `dusty`, `explosions`, `fades`, `fading`, `figure`, `film_ways`, `flung`, `flying`, `follows`, `guns`, `hand`, `hanging`, `hanging_sheets`, `in_turn`, `living`, `moves`, `noises`, `opened_frame`, `opening`, `opening_shot`, `own_bits`, `panes`, `picture`, `pieces`, `planned`, `recorder`, `rubble`, `same_piece`, `settles`, `sheet`, `shipped`, `show`, `show_numbers`, `splashes`, `strips`, `surprise`, `swings`, `thrown`, `together`, `views`, `volcano`, `ways_in`; `burn/`, `cloth/`, `figure/` | lent from `files`: `files/src/cloth/`; `docs/shared/plans/show-effects-polish.md` |
| `files` (reads the games: archives, models, names, languages; sounds; export; Blender) | `files`, `sound`, `export`, `research` (since 2026-12-28, by main) | `blender`, `card_facts`, `film_sounds`, `heard`, `installs`, `language`, `named`, `nothing`, `plays`, `shelf`, `slow_sounds`, `sounding`, `titles`; `naming/`, `project/`; `blender_sets_up.py` | `tools/blender-addons`, `tools/blender-scripts` (not changed before the user decides); `docs/shared/fixes/sound.md` |
| `window` (the window, 1:1 with the Python one, and its double check) | none | `before`, `choice`, `clock`, `dialog`, `hover`, `ifo_lines`, `journal`, `kept`, `pulling`, `saved`, `signs`, `slice_tool`, `steps`, `system`, `taskbar`, `test_place`, `tour`, `window`, `wishes`; `desk/` | `docs/shared/plans/python-to-rust.md` |
| `checks` (reads every branch before it is merged, measures leaks and speed, keeps our tools; changes no file of the others) | `binja`, `binja-host`, `bench` | none | the sources of `tools/dev` and its `README.md`; the marks `confirmed <date>` and `WRONG` under an answer of DeepSeek that the main chat asks it to check |
| `deepseek` (OpenCode, in the main folder, not a session of the app; decodes in the two exes, writes only `.md`) | none | none | its answers in `docs/<game>/engine/` and `docs/shared/fixes/`, by its queue in `docs/shared/plans/engine-work-plan.md`; `docs/shared/plans/mail.md` |

**`rust/app/src/next_scene.rs`** (the threads that make the next object, D3) belongs to `drawing` (main, 2026-12-30).

**The patch finder** (Tools > "Patched files…" and the questions `overwrites`, `versions`, `layers`, `find` of `--ask`) belongs to `window` as a whole (main, 2026-12-31, job W39): `rust/export/src/patched/`, `rust/files/src/inspect/changes.rs` and `unified.rs`, `rust/files/src/extract/versions.rs`, and the new files W39 adds under `rust/files/src/inspect/`, beside its own `desk/patched.rs`, `desk/versions.rs` and `desk/asked.rs`. The module lines in `rust/files/src/inspect/mod.rs`, `rust/files/src/extract/mod.rs` and `rust/export/src/lib.rs` stay `files`' and ride as "Lines in others' files".

**Hub files.** `picture.rs` is cut by what it does (job S6, done; `cut-of-picture.md` has the table): in `picture/`, `thread.rs`, `mouse.rs` and `opened.rs` belong to `window`; `draws.rs`, `lines.rs`, `hour.rs` and `limit.rs` to `drawing`; the rest to `shows`. `main.rs`,
`check.rs` and `usage.rs` belong to `main`: your module line, your `--check` branch and your switch ride in your commit as "Lines in
others' files". The Python program `app/` is nobody's: it is not changed any more, only read.

## R1, for every helper: proper Rust (user, 2026-12-30)

Counted by main on 2026-12-30 on main 8107a01 (`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --offline
--keep-going -- -W clippy::correctness`; grep): 1,593 places not laid out by `rustfmt.toml`, 282 Clippy findings, about 1,770
unsafe places of which 50 carry a `SAFETY:` line, about 2,340 `unwrap()`. The rule: AGENTS.md section 1, "Proper Rust, measured".
Each owner, on its own files only, beside its other jobs, each step its own commit with nothing else in it:

1. **Layout**: right after you took main in and before new work, `cargo fmt` on your files; say in the commit that it changes
   no behaviour (the tests before and after). Not in the middle of a job that others wait for.
2. **Clippy**: your crates and folders to nothing. Findings by crate: app 111 (desk 20), files 95, render 19, research 18,
   sound 11, effects 8, binja 7, picture 3, export 3, crowd 3, bench 3, cloth 1. Real faults among them, first:
   `binja/src/state.rs:130`, `view.rs:12` and `:13` (public functions read through a raw pointer and are not `unsafe fn`; checks);
   `files/src/extract/island_xml.rs:346` (a test's `map(..unwrap()).count()` never runs the `unwrap`, so the test checks no
   number; files); six typed approximations of constants in tests (`sound/src/side.rs:319`, `:371`, `effects/src/plan_lines.rs:106`,
   `files/src/finished_sky_117.rs:221`, `files/src/plans.rs:345`: use `std::f32::consts`); `render/src/reach.rs:269` and `:363`
   (a fold that starts from an empty range: write it as a pair of numbers; drawing).
3. **Unsafe explained**: a `// SAFETY:` line above each block, most dangerous first: what crosses threads, what takes a length
   or pointer from a file of the game. By crate: app 570 (11 explained), render 485 (0), picture 151 (0), crowd 150 (1),
   binja 146 (0), effects 68 (0), research 63 (4), files 42 (1), screen 32 (14), cloth 23 (0), export 11 (6), sound 9 (8),
   bench 9 (5), binja-host 7 (0), bridge 6 (0). Where many blocks only call the graphics card, put them behind one safe function
   with one explanation (the Book 20.1: a safe abstraction) instead of a comment on each.
   **Left out (main, 2026-12-30, after shows' remark): files that only hold the calls from Python** go with the Python program.
   Counted in files with `no_mangle` or `extern "C" fn`: effects 68 of 68, cloth 23 of 23, screen 32 of 32, picture 147 of 151,
   crowd 105 of 150, files 38 of 42, render 74 of 485, binja 14 of 146 (binja's are Binary Ninja's own calls and stay in R1).
   What is left to explain: render about 411, app's own, binja 146, crowd 45, research 63, and a handful elsewhere.
4. **`unwrap()` where bad input is expected**: readers of game and mod files return the error (files 1,044, app 743, sound 88,
   research 86, export 80; most of them in tests, which stay).

`checks` counts the four numbers at every version and tells `main`, which writes them here; they may only fall.

## How a job is done

1. Read the job: its goal and what the user sees then, your files, what is NOT part of it, the leads, the check.
2. Do it in your worktree. Build from its `rust/` with `CARGO_TARGET_DIR` in your Temp scratch (`<scratch>/target`, the one build
   cache) and `--profile quick`; the release build is the main chat's (who measures speed and needs it says so in its commit). Heavy runs go through `C:/Users/vadim/Desktop/anno-rda-extract/tools/dev/quietly.exe`, one at a time, in the background.
3. Prove it with the check the job names. **No window on a screen:** only `--check` (no window) and `quietly.exe unseen` (a window on
   no screen), until the user allows windows again (he closed them himself on 2026-12-27, 18:48). A test that uses the graphics card
   runs as `quietly.exe picture`, never as `build`: it waits while the user's own program is open.
4. What is decoded already is a lead (`AGENTS.md`, section 3): read it again in today's exe or in the shipped files before you build on it.
5. Commit on your branch (`AGENTS.md`, section 6, "Handing in"), one message to `main` and the same to `checks` (job, branch, commit,
   one line), go on with the next job. `checks` answers both of you with `OK` or `BACK:`; what comes back is mended before the next job.
6. Programs are swapped in by the main chat only, after the merge: the user's program in `tools/bin` and our tools in `tools/dev`
   alike. What you build lies in your own `target` and is run from there.

## drawing

- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The Hippodrome: 24.9 ms a picture against 6.25 (corners in the sun's shadow).
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Assemble shows draw the model up to 22 times a picture: mend in renderer.rs without a change of looks.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") D13: the fields of Anno 117 that ship only their border: findings first. **[main, 2026-12-31, on drawing's word: pieces and fences are built; LEFT: count again the farms whose arrangement in the shipped cities has nothing to lay (the change log says 14, job 214 could not find where from), name them, find why their grids stay empty; before the fences are touched, compare job 260 (fence turns WRONG in our doc) with our code.]**
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Waves and foam drawn into water (126 emitters skipped); lights on people.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The Annoversary Rocket's firework above its platform; the lighthouse's glow; heavy_04 orange at night.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The count of parts one can see (files asked); D14 the rows of hand-written-values.md; the bar of the streets' picture test.

- [x] (main, 2026-12-31: on main 7a3840c with 2c50ccce; LEFT, job 261 with checks: Anno 117's loose blades, Anno 1800's grass of the map files; the soft edge round trees NOT FOUND) **D26 The ground in a building's radius is bare: no grass, no plants, only the flat green picture (user, 2026-12-30, picture
  of Anno 117's Apiary in v0.0.19: "empty field no grass no nothing just green terrain?").** Find first what the game itself puts
  on that ground, each game apart, and say it before building: (a) the terrain's own grass and small plants (which file of the
  region or island names them, how dense, which shader, how the wind moves them); (b) what belongs to the building's kind of work
  area (Anno 117 Beehive type of job 134: does the game set hives, flowers or anything into the free area, or does it only count
  free tiles?); (c) what our View > "Work area and trees" already sets (shows, c4fad8a) and why the Apiary got nothing. Then (a)
  is yours: the game's grass on the radius ground, read from the game's files, nothing typed; (b) goes to shows with one message.
  What is not decoded: one message to main for a job to DeepSeek (which file of ours waits, what one sees then). Check: the
  Apiary, a lumberjack and a pasture of each game, pictures from near, and the count of grass instances against the file's
  density worked out by hand. After D24's three speed cases.
  **It is decoded already (user, 2026-12-30: "read md files, I think we collected a lot on terrains"; main read them):** Anno 117:
  ANNO117-06-SHADERS.md "Job 205": two systems out of `prop_sets.xml`: (A) loose grass made on the graphics card from the
  island's terrain material map (first two layers with coverage >= 0.5 -> GroundType -> the prop set's `GrassMaterial`; density
  from the Object quality level and the node's level; formulas written out, shaders `generated_grass.fxh`, `functions_grass.fxh`);
  (B) small plants as scattered props on a six-sided grid, picked by hash and cumulative `Probability` per GroundType (0x14245f030),
  with butterflies on `Flowers` ground. A building's footprint, a street and a decal with `GenerateGrassOnDecal` hide them; a tree
  does not. checks read only one point of it again. Anno 1800: ANNO1800-VEGETATION-MAP.md, ANNO1800-PROPS-MAP.md "Grass / Pebble",
  ANNO1800-ISLAND-DATA-MAP.md "Grass occupancy grid", OBJECT-STATE-MAP "Job 179" (grass goes only with `HideGrassInRange`).
  So (a) is a build job on these leads, each read again first. Our radius ground has no island under it: which material layers
  and which prop set it takes must come from the region's ground the same way D20 chose its picture, and be said.
- [x] (main, 2026-12-31: on main 38c92d4; Anno 117's bends 79230413 with checks; LEFT: Anno 117's corner and half pieces, 30 of 41 files of a set, user's order of 2026-12-31) **D25 A laid street is drawn, both games (after D24's shader mend).** Anno 1800: a street tile is a decal of the style's
  atlas cell (insets 2.5/(cols*256), 0x141dc8010; cell = picture / StyleCols, picture % StyleCols, 0x141dcade0), props by
  `CfgFileName`, `HidePropsAfterBuilding`; "Job 227" (c). Anno 117: the pieces are .cfg models of the tile set, on the terrain;
  wedges at doors. Read each address again first. Input: files' F64 list of pieces. Check: pixels of 20 shapes against the atlas
  cell worked out by hand; both games apart.
- [ ] **D24 Speed, first of all (user, 2026-12-30: "performance agent needs to work on the performances badly").** Before every
  other job of yours. `checks` measures v0.0.19 (job C13) and hands you the list of the worst cases with numbers; you take them from
  the top: the slowest pictures (ms a picture, the 1 % worst), the longest stand-stills (opening, a show's start, taking a building
  into the hand, a scene of a whole chain), memory that grows. For each: where the time goes (measured, CPU and GPU apart), the mend
  the engine's way (section 2: what the games do to save time is decoded, not invented), and the number after. What lies in another
  helper's file: one message to its owner with the measurement. Check: the same tours as C13, before and after, both games; no
  picture changes (pixels compared). One commit a mend.
- [>] 2026-12-30, 17:30: D23 first (the user's bug of the first second; job 221 says how the games do it), then the yellow rim of the ground, D22 (the games' collapse shaders, for S31), D17 (colours for the style check; files' 8f04573 is on main), R1.
- [>] 2026-12-30: D14 to D16 and D18 merged (f95de47, 891af89, c647b9e: ground of the region in a work radius with a soft rim). Next: D19 ground round any building opened alone (a switch in View), D20 ground under "Build on one ground", D21 the night look of Anno 117's blueprint, D17 its part of the style check. Open questions from main: the pale glow at the ground's rim, the bare gaps in a drawn field of Anno 117 (job 214).

- [x] **D3 Mend the largest part that D2 found**, one mend a commit. The half-done "window stays alive" of the optimizations chat is **Done 2026-12-28: merged e1f980d (one step of the Hippodrome 0.9 s to 0.05 s, opens about 9 % sooner); a third mend (simpler meshes on all cores) waits for checks.**
  a lead (its base was v0.0.12), not code to lay on. Check: D2's table before and after; `checks`'s leak run shows no growth.
- [x] **D4 The water of an object as the game's shader draws it** (user: is it one water reused everywhere?). The differences are **Done 2026-12-28: merged e1f980d.**
  listed at the end of `ANNO117-OCEAN.md` (6) and of `ANNO1800-WATER-ENGINE-MAP.md` (4) under `docs/`. Mend them one by one, each game
  from its own shipped shader. Check: 4K pictures without a window of three waters a game, two sides each, with numbers read back
  from the picture. NOT part of it: the open sea under ships (the user has not decided).
- [x] **D5 The Hippodrome turns at 38 to 47 pictures a second** on the 160 Hz screen (renderer chat, 18:43, `performance.md`). Where
  the time of one picture goes (program and card, pass by pass), with `--turns`, no window on a screen; mend the largest part. Check:
  the numbers before and after, and `what_leaving_out_saves` in 4K too (never measured there).
- [x] **D6 V-sync is one switch now and was never seen in a window.** A tour on no screen that flips it and reads the line of the **Done 2026-12-28: merged ea2ce4d (on 160.0, off about 181 pictures a second, on no screen; a real screen not checked).**
  pace. The tour is yours; the menu (`desk/`) is `window`'s.
- [x] **D7 Your docs and notes, sorted (user, 2026-12-28: "make sure every notes and all docs are polished and orginized").**
  Goal: a reader finds in each of your docs what holds today without reading it whole. In each file of `docs/` that your jobs wrote
  into: a contents list at the top that matches the headings; "Open issues" first and only what is open; one date form
  (2026-12-28); what a later entry replaced says so at its place (never deleted, section 3); no "above", "below", "next entry".
  No decoded fact is reworded, no file moved or renamed (others point at the paths). Your `notes` folder as section 7 of AGENTS.md
  says: text only, named by subject, a `README.md`, the answered ones gone, pictures out. Beside your other jobs, a file a commit;
  needs no queue. Check: the list of files you went through, with what changed, in the commit. To `checks`, `main`.
- [x] D8 (2026-12-28): draw a building with its fields and modules where the game ships the layout (files' `Layouts::of`), both games. D9, after files' F33: the work area of a building as the game's grid, then the trees the data names in it. **Done 2026-12-28: D8 and D9 merged ea2ce4d. Open: the trees of Anno 117 (job 103 confirmed by checks), fields.rs:67 reads the layouts anew at each opening.**
- [x] D10 (2026-12-28): the light at any hour of the day, both games. **Done 2026-12-29: merged 83ffdfa (3cd0fcc); the running day's sky of Anno 117 is CLOSE.** D11: the games' own build grid (jobs 112, 113). **Done 2026-12-29: merged 83ffdfa (93f1241).** D12, the trees of Anno 117's work areas: **merged 83ffdfa.** D5 and D7: **merged 83ffdfa (b9933de, d8e49f8).**
- [>] `ahead.rs`: the shaders of each game built behind the start page (117's sheep farm 8.1 s to 1.0 s at the first opening); main's yes for `mod ahead;` given 2026-12-29, with three conditions (no slower first click, no memory that stays, said in the doc).
- [x] (main, 2026-12-31: the pieces and fences of a drawn field are decoded and built since 2a0ccdc, `rust/app/src/fields/`; the rest is the line "D13: the fields of Anno 117" above) D13 (2026-12-29): the fields of Anno 117 that are drawn as a border (33 of 45 buildings with modules): findings first, then what is read from the game.
- [ ] D14 (2026-12-29): your rows of `docs/shared/engine/hand-written-values.md`.
- [ ] Assemble shows draw the model up to 22 times a picture ("Lifted off": 4), which doubles the sun shadow's time (shows' count, checks' measurement on heavy_06): mend in `renderer.rs` without a change of looks.
- [x] D13 (drawn fields of Anno 117, fences and walls, 21 farms and pastures), shaders built ahead mended, Assemble shows draw only what shows. **Merged 2a0ccdc, 2026-12-29.**
- [x] D16 (2026-12-29; user: "lumberjack hut and other assets doesnt have real gameplay feedbacks"): trees fall and grow in both games (jobs 100, 121, 135 with checks' marks); with D15 and the slantwise rows of Anno 117 (692b8f1). **Merged f95de47, 2026-12-29 (db2eeb5).**
- [>] D18 (2026-12-29; user: "can we get some kind of a real game terrain for the lumberjack"; "terrain only for the radius ... same style like the building"): the game's ground of the region inside a building's work radius, edged like a building's own ground plate. The list first (ANNO1800-TERRAIN-MAP.md, the 117 islands doc), then a flat patch read from a shipped island; a cut of a real island is a later job.
- [ ] D17 (2026-12-29): diagnostic views for the style check (texel density, brightness outside the game's band, at night beside a game building); numbers from files' F53.
- [x] The first hologram's stutter: gone with 2a0ccdc, no code needed (54642b6).

- [ ] **Standing, drawing: the whole of both games' settings for your area, traced (user, 2026-12-31: "let helper use it all xml to trace it and get to decode engine").** Go through every property group of your area yourself (main's `notes/settings-defaults-1800.txt` and `-117.txt`, and the user's extracted settings, read only, his `_mods` folders left out); for each group: read by us (file), typed by us, or missing. What is missing and would be seen or heard goes to main as a decode ask in one message (which file of ours waits, what one sees then, the tags with their defaults as leads); main writes the job for DeepSeek. Beside your other jobs, a group or two with each report; nothing from the settings is typed into code.
- [ ] **D27 What the games' settings say and we do not draw (user, 2026-12-31: "keep tracing dont trace few"; your table `chats/drawing/notes/settings-gaps.md`).** After Hannah, the roads' commit, the Hippodrome, the grid (job 275) and the walls (job 267), in this order, each its own commit, each tag confirmed in the installed game and its reader read in the exe first: (a) a portrait's own light (with window's camera: Anno 1800 PortraitCameraAmbientConfig/AmbientName, Anno 117 PortraitLightSetup); (b) free space round a building: HidePropsRadius, DeletePropsRadius, RemoveGrass, for the grass and plants we draw; (c) Anno 117's door wedges (Street/PerSkinConfig/WedgeConfig, four files for each of 26 entries): the piece between street and door; (d) rain and snow from both sources, Season/VisualEffectConfiguration and WeatherPresets: first a count of what is shipped, then what needs decoding; (e) HasBorderRectOutline with the grid. Later: watered land, Anno 117's flood, grey colours in bad air. Check with files: quay height (HarbourBaseHeight, HarborBaseHeight). **Second part (your table, light, weather, water and quality files):** (f) after rain and snow, as a job of its own: the shadows of clouds in Anno 117 (CloudShadowIntensity by day and by night in nearly all its light files): light and shade wander over the building; rain and snow have three sources (light files with wetness, gusts, mist, puddles, lightning, snow drift; seasons; Anno 1800's WeatherPresets); the open sea's colour, depth and waves go with "waves and foam"; the sky picture, clouds and vignette of each light file: compare with what our sky draws; glowing ash of Anno 117 (UseAsh, AshGlow) with the volcano.

## shows

- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") S13: the clipper's flat sails (601b13d, OK by checks on 2026-12-28, never merged): again on today's main.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The games' own blueprints in the hologram shows (jobs 110, 111).
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Anno 1800's baked poses blended (job 192's corrected text).
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") People whole in "Blown up"; flags and canopies like glass in the storm; the whirlwind's dust.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Rails of a mine and water channels (job 197); a show played on a chain with streets.

- [x] (main, 2026-12-31: on main 08a07d2, `free_area`) **S37 Anno 117: hives, cages, nets and animals stand in the work area, and two workers go between them (user, 2026-12-30,
  the Apiary's empty radius; main read the game's files).** Ten buildings have a `FreeAreaConfig` row in their region's feedback
  asset: workers (2), things (5 to 8) with their .cfg, fixed places or not: the table in animation-and-feedback.md, "What Anno 117
  sets into a free work area". Read the rows at run time (files' work_area.rs gets the reader: ask files, or your yes-line there),
  set the things and send the workers with the game's own clips (events 203 to 207). Where the things stand and the timing are
  job 235 of DeepSeek: until it is answered and read again, build the reader and the units, and place nothing by a rule of ours
  (section 2: an INFERRED rule is a question for the exe). Anno 1800 apart: look whether it has the like, in its own files.
  Check: the Apiary shows 8 hives and 2 beekeepers; all ten buildings counted against the table.
- [x] (main, 2026-12-31: on main f047c2d and 05c50d40: carts on the streets of a chain; LEFT: trains, and what a cart does where a tile was taken away, job 269) **S36 Carts and trains drive on roads and rails (user, 2026-12-30: "that cart guy needs to carry on the road not on the empty
  space like a game"; "will train work").** Anno 1800: only `IsLogicRoad` tiles of the cart's `PathLayers`; the door tile; way time
  D_ms = trunc((2 + C)/v*1000) + 1000 with C = sum of int(12/SpeedFactor)/12 over the tiles, v = `TransporterSpeed`; loading wait;
  rails are Street 1010136 on layer Railway, the refinery 101331 sends its transporter 120025, oil harbours hold 3/4/5/7 trains
  (`TrainStation/MaxTrainCount`): "Job 227" (d), (f), (g). Anno 117: jobs 130 to 156 (door, way, speed, step). All read again
  first. In a chain scene the roads are laid by the game's own tool rule between door and warehouse (W37's function), carts only
  on them. Check: 0 cart steps off a road tile over all chains; way times against the formula by hand. After S35's overlaps.
- [x] (main, 2026-12-31: on main f047c2d: chains without overlap) **S35 In a whole chain every building that needs free land gets its own (user, 2026-12-30: "anything related to radius it
  cannot overlap", "we need those").** Anno 1800: the 28 `FreeAreaProductivity` assets (`InfluenceRadius`, `NeededAreaPercent`;
  `free-area.md`, read again first). Measure how many work areas overlap in today's chain scenes and each one's free share; place
  them so each reaches its threshold, radius from the asset; count again: none below it. Anno 117 only what job 230 (d) proves.
- [ ] **Standing, shows: the whole of both games' settings for your area, traced (user, 2026-12-31: "let helper use it all xml to trace it and get to decode engine").** Go through every property group of your area yourself (main's `notes/settings-defaults-1800.txt` and `-117.txt`, and the user's extracted settings, read only, his `_mods` folders left out); for each group: read by us (file), typed by us, or missing. What is missing and would be seen or heard goes to main as a decode ask in one message (which file of ours waits, what one sees then, the tags with their defaults as leads); main writes the job for DeepSeek. Beside your other jobs, a group or two with each report; nothing from the settings is typed into code.
- [ ] **S34 The people on a farm's fields are different from one another, as in the games (user, 2026-12-30: "on the farm fields
  feedbacks are incorrect. they look the same in the game all different").** Goal: on a field the hands differ as in the game: which
  unit of the class each one is (man, woman, clothes), which work it does, and when; not copies in step. First count what ours does
  on three farms a game: how many different models, how many different work sequences, and whether they play in step. Leads, to read
  again: `files/src/field_hands.rs` says a hand plays "one of `SuitableWorkSequences` by chance" (Anno 1800, 0x141869dc0) and that the
  class "lists the units"; so check how a unit of the class is drawn for each hand (the weights, the random source, per hand or per
  farm), whether each hand has its own clock and start time, and whether skins or colours vary on one model; Anno 117 by its own exe
  (events 7 and 2). Ask main for a decode job where the rule is not known. Files: yours; `field_hands.rs` is files' (a line with its
  yes). Check: the three counts before and after, both games, and one picture of a field a game. With S33. To `main`, `checks`.
- [ ] **S33 People and carts move as smoothly as in the games (user, 2026-12-30: "animations are rough from original game", asked
  which: "People and carts").** Goal: a walking person and a driving cart look as in the game: no steps that slide, no jerk at a
  turn or at a change of clip, no stepping in place. First MEASURE, then mend: in one scene with a cart and field hands, for 10
  seconds, per picture: the place of the unit (is the step even? jumps over 1.5 times the mean are counted), the clip's time against
  the distance walked (do the feet slide: distance per clip cycle against the game's own walking speed for that unit), the turn per
  picture at a bend, and what happens where one clip ends and the next begins. Then compare each with the engine's way, read again in
  each game's exe (leads: `street_units`, `way_times`, crowd's notes; a decode job from main where a rule is missing: how the engine
  ties a clip's speed to the walking speed, blends two clips, turns a unit at a bend, and moves it between its own ticks). Files:
  yours (crowd, the people's and carts' files in app). NOT part of it: the path itself (streets: DeepSeek's jobs 227 and 228).
  Check: the measured numbers before and after, both games; `checks` measures once on its own. To `main`, `checks`.
- [>] 2026-12-30, 17:30: S30 and S26 with checks; S28 hunters, S29 farm vehicles, S31 the games' own collapse (waits for D22), S32 carts 0.25 beside the middle read at run time; nothing in `surprise.rs` before the user's answer on D23; R1 without the calls from Python.
- [x] **S11 Your docs and notes, sorted (user, 2026-12-28: "make sure every notes and all docs are polished and orginized").** **Done 2026-12-29: 2ed8f32, c8293ab.**
  Goal: a reader finds in each of your docs what holds today without reading it whole. In each file of `docs/` that your jobs wrote
  into: a contents list at the top that matches the headings; "Open issues" first and only what is open; one date form
  (2026-12-28); what a later entry replaced says so at its place (never deleted, section 3); no "above", "below", "next entry".
  No decoded fact is reworded, no file moved or renamed (others point at the paths). Your `notes` folder as section 7 of AGENTS.md
  says: text only, named by subject, a `README.md`, the answered ones gone, pictures out. Beside your other jobs, a file a commit;
  needs no queue. Check: the list of files you went through, with what changed, in the commit. To `checks`, `main`.
- [w] S13 (2026-12-28): sails that the wind pushes: why the clipper's lower sails and stern sail stay flat; the mend after DeepSeek's job 99. **Ready 2026-12-28: 601b13d, OK by checks, tests alone pass; merged when checks has tested all branches together. Picture: reports/screenshots/shows/clipper_sails_full_and_taken_in_1800.png.**
- [x] S14 (2026-12-29): ships of Anno 117 set and take in their sails. **Merged f3ded6d (a80c77c); the game's waiting time is NOT FOUND (jobs 114, 118).** S15, the games' blueprints in the shows (dust, red hologram, glow, lamps): **merged 3ce4bf8 and cda2b7e.**
- [x] S16 (2026-12-29): a show flattens the clipper's sails (full under way without a show): why, and the mend. **Merged df46fa5.**
- [x] S17 (2026-12-29): a production chain as a scene (user: "you just have to folow chains"), findings and plan first: files' `whole_chain`, drawing's fields, the film camera following the good. **Plan and steps 1 to 4 built 2026-12-29; steps 3 and 4 wait for checks (b54fc2f).**
- [x] 40 effects on people that do not come in the first minute (1800: 17 of 189; 117: 23 of 317, all in the dlc02 hippodrome). **Solved 2026-12-29: nothing was wrong, they come later or only at night (particles-and-effects.md).**
- [w] S18 (c24df0d): the first sign of a show while the camera rides round. S17 step 3 (b6f8372: carts in a chain, both games; BACK from checks for the fixed 0.7 tiles a second) and step 4 (556b130: the camera rides with the carts; carts carry their load). Wait for files' and drawing's yes and for checks.
- [>] S19 (2026-12-29): the woodcutter who walks to the tree; Anno 1800 ready, waits for D16 on main; Anno 117 on job 150 with checks' marks; the way back is job 162.
- [w] S20 (177884f): the building in hand drawn as a second model, both games (1800 as the exe does; 117 the blueprint, CLOSE until job 173 is marked). Waits for files' and drawing's yes and for checks.
- [>] S21 workers and animals on a farm's fields (jobs 146, 147), S22 a cart at a building turned by 45 degrees (156), S23 117's building in hand by job 173, S24 setting a building down feels heavy.
- [>] 2026-12-30: S19, S23, S24, S25 merged 0138400. S27 a building taken away (74fa511; sound only Anno 1800, by files' word) waits for checks. Then in this order: S30 the rubble that reaches the card in one picture of 37 to 58 ms after each scene opens (in pieces, measured before and after, both games), S26, S28 hunters (job 209), S29. S22 put off until a scene holds a building of Anno 117 turned by 45 degrees (files F58).


## files

- [x] (main, 2026-12-31, 21:50; nothing for you to do) The files of the patch finder (`rust/export/src/patched/`, `rust/files/src/inspect/changes.rs`, `unified.rs`, `rust/files/src/extract/versions.rs`) went to `window` for its job W39 (user: "we need to enhance it our patcher finder"): leave them alone until it is merged. Your idea of a record of each asset for the next patch is its part (f); it will ask you for F61's reader of assets in a stream.
- [x] (main, 2026-12-31: done since v0.0.16, files' word; the rocket's box offers its 24.1 s, window's tour of 2026-12-31) (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") F31: an object's animation is the timelines of all its files.
- [ ] **Standing, files: the whole of both games' settings for your area, traced (user, 2026-12-31: "let helper use it all xml to trace it and get to decode engine").** Go through every property group of your area yourself (main's `notes/settings-defaults-1800.txt` and `-117.txt`, and the user's extracted settings, read only, his `_mods` folders left out); for each group: read by us (file), typed by us, or missing. What is missing and would be seen or heard goes to main as a decode ask in one message (which file of ours waits, what one sees then, the tags with their defaults as leads); main writes the job for DeepSeek. Beside your other jobs, a group or two with each report; nothing from the settings is typed into code.
- [ ] **F61 The research tool answers what an object really has and what a setting group is, in one question (user, 2026-12-31: "think do anno_research.exe needs to be enhance it ... make easier decoding for xml", then "start enhanceing it").** FIRST of your jobs: write it while your test job waits for its turn; build when the queue gives you a place. *Goal, and what one gets then:* nobody pulls leads by hand from a copy of the settings any more; a helper or DeepSeek asks the tool once and gets the installed game's own answer. Today's wrong leads came from exactly this gap (tried by main today: `about 38158` shows only the line with its GUID, not what the asset says; `about 500449` shows that texts_english.xml names it, not the text "No Warehouse in Range"; `about Walking` begins with quest texts that hold the word). Nothing changes in the viewer. *Parts:* (a) `anno_research <game> asset <number>`: the object as the game has it: name, template, base asset; then every property it carries and every tag in it with its value and WHERE the value comes from (the asset itself, its base asset, its template in templates.xml, the default of properties.xml); a tag whose value differs from the default is marked; a value that is another asset's number gets that asset's name and kind behind it, a text's number its English text, a choice its list of names. The order in which values are laid over each other is the one our program's own reader uses, named in the head of the output; where the game's own merge is not proven (lists: VectorElement, InheritedIndex, InheritanceMapV2) the entry is shown as written and marked, not merged. `--only <Property>` and `--changed` (only what differs from the default) keep it short. (b) `about <number>` begins with that head (name, kind, and for a text its English text), `about <Property>` with the property and leaves hits inside texts out unless `--all`. (c) `anno_research <game> property <Name>`: one row for each tag of the property: type, limits or names, default, the studio's sentence, how many assets say it and the three most common values, the function of the exe that takes it and the field it stores it in (what `about` prints today as `exe: ... takes ... -> [..]`), and whether our source names it; `--field 0x18` gives the tag that stands at that place. (d) `--brief` for `about`, `asset` and `property`: at most a dozen lines, no samples, for DeepSeek's small room. (e) `anno_research <game> copy <folder>`: holds a copy of the settings files (main's `tools/settings/anno<game>/`) against the installed game's: same, or which files differ, how many assets and tags only one side has, ten examples. (f) F60's table gets two more columns from (c): the taking function and the field. Say in your first report whether a further step is within reach: from a tag's field to the functions of its class that read it (candidates, marked so), with what `class` and `field` have. *Files:* `rust/research/src/` only (new files, `main.rs` for the help lines), its tests. *Not part of it:* decoding any reader; `short`, `code` and `run`; the viewer's crates; no crate from the internet. *Known (leads):* `meant.rs` has type, default, limits, names and the sentence; `settings.rs` finds where a name stands; the takers give function and field; `census` and `catalog` have all tags and all takers. *Check:* with both installed games, ten objects each: every value marked as the asset's own stands so in the game's assets.xml, every default so in properties.xml, every template value so in templates.xml, and the count of tags of a property equals the studio's own list; two cases from today must show both sides: Anno 117 MouseInfoLayerDirection (default BottomRight, the shipped asset TopLeft) and BridgeLengthMax (default 12, shipped 16); `asset` and `property` answer in under five seconds alone; `cargo check --workspace --all-targets --offline` passes. Hand in as two commits, (a) (b) (d) first so that main can install them early, then (c) (e) (f). *Result to:* main (installs `anno_research.exe` into tools/dev and tells the helpers and DeepSeek; write the lines for `tools/dev/README.md`, the DeepSeek block of AGENTS.md and the plan's fast loop into your commit message) and checks. **[main, 2026-12-31, a lead for (a): the program itself lays the values over each other. In Anno 1800 each class of a setting group has a function that first copies the base asset's block field by field and then lets the reader take the asset's own tags (for Walking: slot 3 of table `0x1452bff08`, `0x142126550`, asks the group of `q[q[arg1+8]+0x40]` and of that one's `+0x40`). Read it again; where it is proven, `asset` names that order as the game's own.]**
- [ ] **F62 From a setting to the code that uses it: the map of setting groups (user, 2026-12-31: "keep enhanceing it our anno_research.exe think really really hard").** After F61's first commit; Anno 1800 first. *Goal, and what one gets then:* the tool leads from a tag to its reader and to the place where the value is kept, and stops there; who then uses that place is searched by hand with `readers` and `field`, which fail below +0x80 (the plan, "How to find an answer quickly", step 4: "One small offset alone finds everything"). Both games hand a setting group out by its number, so the tool can list every place of the program that uses a setting and write the setting's name into the formulas. Jobs 281 to 285 of DeepSeek's queue are all this one question. Nothing changes in the viewer. *Parts:* (a) `anno_research <game> map`: built once for a build of the game (a job for the queue, minutes), kept beside the exe as `.known` and `.carried` are, made anew by itself when the exe changed. For each group: its number; its name and how that is proven (the group of the studio's list whose tags the reader takes, or the place where the exe pairs name and number); reader, class table, constructor, size; every tag's place with its width; the getters; and the consumers: each line of a function that reads [what a getter gave + a tag's place], with its kind (read, compared, calculated with, handed on to a call: then one call deeper). What the way cannot follow is counted by kind and printed (the block kept in a field of an object, copied whole, handed on twice): no silent gaps. (b) `anno_research <game> consumers <Property>[/<Tag>]`, also `--brief`: the functions with their lines, those first that our notes name; for a Choice the numbers of its names as the exe has them. (c) `short` and `code`: what a getter gives back carries the group's name, a read through it the tag's name with the offset kept beside it (`Walking.WindMinSlowdownFactor{+0x64}`), so what is cited is still proven with `code`; a part of an object asked by number gets that number's name if, and only if, it is proven that parts count with the same list; `--plain` gives the form of today. (d) `about <tag>` and `property <Name>` say "used in N functions" with the first three; F60's table gets that count in each row, and 0 is worded "read, then used nowhere this way sees", never "unused". (e) Each game by itself in its own exe: what is not proven for a game is not built for it, and the tool says so. *Known, Anno 1800 (leads: read by main on 2026-12-31 with `short`, `class`, `callers`, `schema` in the installed game; read each again before you build):* the lookup `0x14209ef50(asset+8, &out, &number)` is called from 973 functions; a typed getter stores the number and calls it (Walking: `0x142011190`, `home_8 = 367`, called from 71 functions; our notes name more: ModuleOwner 291 `0x14200c590`, 860 `0x14202fe90`, AreaPathConfig 387 `0x142012590`, 0x14B `0x14200ed90`); a consumer reads through what the getter gave (`0x140ddbc40`, in our notes the tick of CPropertyWalking: `r2 = 0x142011190(q[q[arg1+8]+0x18])`, then `f[r2+0x64]`, `f[r2+0x6c]`, `f[r2+0x68]`, `f[r2+0x70]`, which `schema 0x142126d40` names WindMinSlowdownFactor, WindMaxSpeedupFactor, WindSlowdownEffectOnTurningSpeed, WindSpeedupEffectOnTurningSpeed); the class of a group is a table of 9 slots (Walking `0x1452bff08`: slot 0 `0x142126510`, slot 1 the reader `0x142126d40` with 47 tags, slot 3 `0x142126550` copies from the base asset and calls the getter itself, slot 8 `0x1421279c0` allocates 168 bytes and copies every field with its width; constructor `0x1421264e0`; `class` finds 854 tables like it); the factory `0x141feb9b0` (34,528 bytes) chooses by the number, 0 to 925, one case for each group; a part of a placed object is asked by number too (`q[arg1+8].vt3(obj, 321, 1)` at `0x140ddbd0f`); the exe holds names of functions as texts (`rdgs::CPropertyWalking::OnFinishMoving`, the texts `Walking` at `0x1450dc220` and `No Property Walking` at `0x1450dc228`; who uses them was not read). *Known, Anno 117 (leads; the first two read by main the same day, the rest from our notes):* the lookup `0x142a91a10(asset+8, &out, &number)` is called from 1,102 functions; `0x143ad9d00` (33,497 bytes) pairs each group's name with its number (`0x140b8ff00(.., "Properties", ..)`, then one `0x143ae8d00(prev, "<Name>", &place)` for each: AudioTextPool, Position, Standard, Text, ...; our notes: Street is 424, `mov dword [rbp+5B4h],1A8h` at `0x143add07b`); getters stand in the protected part (`0x14c54cd10` for 424, `0x14c4ec090` for 346); readers are called directly, also from there (`0x14c256960` calls `0x1429b04e0`, the reader of MeshGraphBalancing/PerType, with `v8+0x10`; `short` reads it); parts of objects by number (857, 364, 338). DeepSeek's job 286 decodes this side: build Anno 117 when it is answered and you have read its addresses again. *Files:* `rust/research/src/` only, its tests. *Not part of it:* the viewer's crates; a consumer found is a place to read with `code`, never a source of a value. *Check:* Anno 1800: the four wind factors are found in `0x140ddbc40`; for ten tags whose consumer a finished job proved (take them from DeepSeek's answers 260 to 271 and from ModuleOwner) the map names that function, or says by which kind it was lost; printed counts: groups with a number, a name, a reader, a getter; tags with a consumer; what was not followed, by kind. `consumers` answers from the built map in under two seconds; `short --plain` gives byte for byte what `short` gives today (a test). The workspace check passes. *Result to:* main and checks; the new wording of the plan's step 4 ("From the field to the rule") in the commit message. **[main, 2026-12-31, 20:20, from a trial with today's tool: (g) the same group in the other game. `1800 twin 0x142126d40` (the reader of Walking) finds nothing in Anno 117 ("0.1 points ... only what is around it"), because `twin` goes by texts and numbers and a reader is told by the tags it takes. With the map of both games: `twin` of a reader, and `consumers --both`, name the group of the same name in the other game, its reader, and tag by tag the place in each game, with what only one game has. It shows two places side by side and claims nothing about what they do (section 6: each game is read in its own exe).]**
- [ ] **F63 The research tool: less waiting and less typing for each question (user, 2026-12-31, the same words).** After F62 for Anno 1800. *Goal:* a decode job asks the tool dozens of times, each question starts the program anew, and DeepSeek then cuts the answer down by hand. Measured by main on 2026-12-31 with other work running: `bytes` 0.8 to 1.1 s (the bare start), `short` 1.7 to 2.6 s, `class` 2.4 s, `about` 3.5 to 6.3 s, `callers` of a function with 71 callers 8.7 s. *Parts:* (a) many at once: `code`, `callers`, `about`, `asset`, `consumers` take several addresses or names in one start, as `short` does already; `@<file>` takes them from a file's lines; `--out <folder>` writes each answer into a file of its own (game and address in its name) and prints one line for each (address, size, its name from our notes or its own text, how many calls and texts): one keeps what one follows, not the dump. (b) an index of the settings files built once (tag to places, asset number to place), beside the tool's other side files, made anew when a file changed: `about` and `asset` in under a second. (c) `callers` from the map of F62, or from what it keeps. (d) `sign <address>`: the shortest run of bytes around that instruction which stands once in the exe, `??` for every relative address and call target, how it was proven to stand once, the texts and rare numbers of its function, and with `--other <exe>` whether it finds the same place in another build: the third thing AGENTS.md section 3 wants beside every address, made by hand today (the plan, step 7). (e) the `; notes:` beside a called function shows a piece of any note that names the address, often one about another place (seen by main: beside the allocator `0x1443d5968` a note on "vector ctor stride 88 count 2048", beside `0x14209ef50` one on asset 2002022): show a note only when it says what that function is, else the function's own name from a text it uses (`rdgs::CPropertyWalking::Goto`), else nothing. Count how many lines that changes. *Files:* `rust/research/src/` only. *Not part of it:* a server that stays running; any crate from the internet. *Check:* ten functions written with one start in under three seconds; `about` of a tag under one second, twice in a row, and right again after a settings file was touched; for twenty addresses of `docs/shared/engine/engine-readers.md` `sign` gives a pattern that `pattern` finds exactly once; the numbers of (e). *Result to:* main and checks. **[main, 2026-12-31, 20:20, from the same trial: (h) `readers` and `storers` find functions that use ALL of the offsets given, but only floats; `field` takes every width, but lists each offset by itself (`117 field 0x1a8 0x1ac 0x1b0`: 285,732 hits). Wanted: `readers --any 0x1a8 0x1ac 0x1b0`, functions that read all of them from one register in any width, each with its lines in the short form; that is how the three whole numbers of Anno 117's AutoStreetBlockConfig (35, 300, 2000 at +0x1a8, +0x1ac, +0x1b0 of the build mode's balancing, handed over at `0x142a83606`) would be looked for. (i) `about <tag>` names the field for Anno 117 (`NewWagonThreshold -> [arg1+0x24]`) and not for Anno 1800 (`0x142116950 takes NewWagonThreshold by 0x140090840`, the place +0x2c is missing): the same in both, from `schema`. (j) `short` of a large function is long (the factory `0x141feb9b0`: 3,170 lines, 91 KB; the planner `0x141c17090`: 813 lines): `short <function> --to <address>` shows only the lines that the value at that address is made of, back to the function's arguments, and `--from <address>` what is made of it.]** **[main, 2026-12-31, 20:30, more from the trial, now that the built tools go to other users: (k) the games are found as the program finds them. Today `rust/research/src/main.rs:269` looks only below `ProgramFiles(x86)/Steam/steamapps/common`; a game in another Steam library or from Ubisoft Connect is "not installed by Steam". The program's own way is `rust/app/src/installs.rs` and `system.rs` (window's and main's: ask before you move a line); one way for both, and the answer says where it looked. (l) a name that stands for a number: `about TrainTransporter` says "stands at 0x1452ce9f8, no code takes it by itself". It stands as entry 3 in the table of names at `0x1452d22a0`, which the reader `0x142116950` uses at `0x142116acb` and `0x142116b57` (read by main with `bytes` and `refs`), and datasets.xml has it as an item of the DataSet FeedbackTransporterType (Id 356). Wanted in `about <name>`: the table it stands in, its number there, the whole list with numbers, the reader that uses the table and the field it fills, and beside it what datasets.xml says, with a mark where the two differ. (m) no answer without words: `117 run 0x14a306d50 rcx=@a` ends with exit code 2 and prints nothing.]** **[main, 2026-12-31, 20:55: (n) what callers do with what a function hands back. `1800 global 0x1462d6770 0x10` finds nothing, because all 857 uses of that thing go through the function `0x140401a70()` that hands its pointer out (the one-click street's condition `i[0x140401a70() + 0x10] == 1` is such a use). Wanted: `callers <function> --uses [offset]`: of each caller the lines that use what came back: which fields of it are read, written, compared and with what, and a count of the values each field is compared with over all callers. (o) `differ` says "no table that code names" for a table taken from a note: it names what it wants then (a table as `class` lists them). (p) `formula` with bytes that read memory: `0f28c10f54050000000000c3` (an AND with a value behind the bytes) answers only `goto 0x14000100c`; it says then what it reads and that no such place is in the bytes.]**
- [ ] **F64 The research tool: who runs a function, and names that stay (user, 2026-12-31, the same words).** After F63. *Goal:* "when does it run and who drives it" is asked in almost every job and `callers` gives one step, none through a table; and what one job proved of a function, a slot or a field is prose in a doc, so the next `short` shows bare offsets again. *Parts:* (a) `up <address>` (`--depth`, default 4): the callers of the callers as a tree, each with its name; a function that only stands in tables is shown with its tables and slots and the functions that call through that slot of that family, marked as candidates; the tree ends where our notes name a manager's update or the frame loop. (b) a register that the tool reads and `short` uses: names of functions, of the slots of a family of classes and of the fields of a class, each with its proof address and the day it was confirmed (`this.movement{+0x30}`, `allocate(168)`); filled by itself from the texts that name functions, and by hand from a table under `docs/<game>/engine/names/` that DeepSeek may write. It is a new file in docs: send main the form first, and build when main said yes. (c) `confirm <doc.md>`: for every address a doc names: is it still the start of a function or inside one, do the texts the doc names beside it still stand there, does its pattern still match once; prints the lines to read again. It says that a place is still there, never what it does. (d) `rebase <old exe> <new exe>`, for the day a game is updated: every address of our Rust code and of the register in the new build, by its pattern, then by `twin`, with how sure; what was not found is listed. *Files:* `rust/research/src/` only. *Check:* `up` of `0x140ddbc40` reaches a function that our notes name; with ten names in the register `short` shows them and `--plain` does not; `confirm` on a doc with one address changed by hand names that line; `rebase` of an exe on itself finds every address where it was. *Result to:* main and checks.
- [ ] **F65 The research tool follows code that hides its jumps (main, 2026-12-31; user: "keep working on enhancements on tools"; waits: DeepSeek's job 15, blocked since 2026-12-26, and with it `rust/files/src/links.rs`, `cfg.rs`, `rust/app/src/artillery.rs`; one sees: the banner of Anno 117's onager where the game puts it).** After F62 for Anno 1800; part (c) after F64. *Goal:* `short` and `run` read a function whose jumps are worked out on the stack, so that a rule of the engine in such a function can be read as any other. *What main saw with today's tool:* `117 short` of the function that job 15 names gives 6 lines: it ends at the first `ret` and lists the rest as "NOT REACHED from its start" (15 instructions reached of 19,670 bytes). That `ret` is a jump: the code puts an address on the stack, takes a fixed number off it there and returns into it (`lea reg,[X]; xchg reg,[rsp]; sub qword [rsp],K; ret` goes to X - K), between instructions that only move the stack about (`sub r11,r11; add r11,[rsp]` is `r11 = [rsp]`). `run` does follow it: it came to the worked-out place and stopped 0xE2 bytes later with "it wants to write 0x7ffaafd50070, outside of the exe". *Parts:* (a) in `short`, `code` and `callers`: a `ret` whose address the function itself put on the stack as a number that can be worked out is a jump there; the stack moves around it fold away; what cannot be worked out is said with its address, as today. (b) `run --loose`: memory outside the exe and the thread's own block become rooms of their own, named in the answer with what was read and written there; a call into a library stays a stop. (c) `run --trace`: the path that ran, as short formulas without the stack moves: what it read of the rooms given (which offsets, in order), what it wrote, which conditions it met and which way each went, so that the other way can be tried with other numbers; `--limit` for its length. *Files:* `rust/research/src/` (yours). *Not part of it:* anything about a game's copy protection or licence checks; nothing of a game is changed, written or shipped; the running game is not touched. *Your tests* use bytes that you write yourself for the pattern above (`formula <bytes>` takes them), so nothing of Anno 117's protected part has to be read for them; the trial there is main's and DeepSeek's as long as your own check refuses reads there. *Check:* the tests; `short` of a function of your own bytes with three such jumps reads through all three; `run --trace` of it names the two conditions; the answers of ten ordinary functions are the same to the byte as before. *Result to:* main, which tries it on job 15's function and hands DeepSeek the new way.
- [ ] **F66 The research tool writes a formula out whole (main, 2026-12-31; user: "make sure the tool can catch real math and furmulas possible?", "deepseek still calculates manually"; waits: every decode job whose *Wanted* is a formula, and the rule "The engine's formulas are written out" of AGENTS.md; one sees: nothing in the program; the answers we build from carry whole formulas that nobody put together by hand).** After F62 for Anno 1800, before the small parts of F63. *What main saw on 2026-12-31 in `1800 short 0x141c17090` (the planner of a unit's movement, 813 lines):* the absolute value stands as `(v7 & nan)`, 11 times (an AND with the mask 0x7fffffff, read as a float); the C library's math stands as bare addresses in 24 lines: `0x144c0b370` the root, `0x14499a608` atan2, `0x144b9bb0c` the remainder, `0x144999cf0` the cosine (main proved each with `run`: 9, 2.25, 0 give 3, 1.5, 0; (1, 0) gives 1.5707964; (-7, 2π) gives -0.7168145; 0, π/3, π give 1, 0.5, -1); and a formula's terms stand in other blocks: `t13 = min(t12 * max(0.100000001, v8 * 0.00999999978), v13)` with `v8 = f[arg2 + 0x48]` 24 lines above and `v13 = sqrt(t6)`. Putting these together by hand is where DeepSeek's time goes: in eight hours of its thinking main counted 252 lines of hex sums and 198 of bytes turned into floats. *Parts:* (a) `whole <address of a line>`: the value worked out there as ONE formula down to its leaves: arguments, fields with offset and width, constants with the address they stand at, calls. Terms of other blocks are put in; where two ways meet, both with their condition (`cond ? a : b`, or as cases when that is longer than a line). Below it the legend: each leaf once, its type, the instruction that reads it, and for a field the tag where `schema` of a known reader names it (F62's table); then the conditions on the way to the line. What cannot be put in (a loop's running value, memory written through a pointer) is named as such, never guessed. (b) Math by its name: `abs(x)` for the AND with 0x7fffffff and `-x` for the XOR with 0x80000000 (both widths, SSE and AVX forms); the C library's functions found by what they give back for fixed numbers through `run` (sqrt, sin, cos, tan, asin, acos, atan, atan2 with the order of its arguments, fmod, pow, exp, log, floor, ceil, round), written `sqrt(...)`, `atan2(y, x)`, `fmod(a, b)` with the address behind; what is found once is kept beside the exe (as `database` keeps names), with the numbers that proved it; `lerp(a, b, t)`, `clamp(x, lo, hi)`, `length(...)` and `dot(...)` only where the code is exactly that. (c) Constants with their names, the number first: `6.28318548 (2π)`, π, π/2, π/4, π/180, 180/π, 1/60, 1/1000, 1/255. (d) `run` with a row of values: `xmm0=0..1/0.1` runs 11 steps and prints a table, so that a curve (an ease, a blend) is seen whole and can be held against ours. (e) A fixed set that the tool must reproduce, as a test that runs where the exes are and says how many it could not run: at least twelve formulas of both games, each held as its `whole` line and as numbers through `run`. Begin with the number of wagons (`0x141100838` in `0x141100520`: min(max wagons, max(1, load / max(1, threshold)))), the wrap of an angle (`0x141c173a4` to `0x141c173bd`: r = fmod(x, 2π); below 0: r + 2π, and 0 where that sum is 2π), `t13` and `t40` of the movement planner, and those that DeepSeek's answers of 2026-12-31 give as PROVEN (job 278 the weighted mean of PlacementScore, jobs 275 and 282), each read again before it goes in. A formula that `whole` cannot give is listed by name with its reason. *Files:* `rust/research/src/` (yours). *Not part of it:* values typed into our program (a formula from here is a lead until it is read in `code`); the games' files. *Check:* the tests of (e); main's seventeen trial questions (`chats/main/notes/research-trial.md`) answer the same as before where no math is named newly, and every new name is listed; `short 0x141c17090` has no `& nan` and none of the four bare addresses left. *Result to:* main, which installs it and teaches DeepSeek; checks reads it.
- **Order for files (main, 2026-12-31, the user's word puts the research tool first; changed the same day on files' proposals, all five accepted):** the rails, wagons, radius and panel commits as their tests pass; F61; the index of the exe kept beside it (F63 b and c, one file format with F62's map), so that no try of `map` reads the whole exe again; `sign` (F63 d), early because every address in our notes needs it; F62 for Anno 1800; the rest of F63; F62 for Anno 117: now only what lies outside the protected part (`0x142a91a10`, `0x143ad9d00`), the rest when the user has answered in files' own chat (its permission check refused reads there; another chat's word does not lift that); F60; F64 with `rebase` last. Accepted with it: in `short` a name only where the pointer comes straight from a getter in the same function, one handed on or kept in an object gets no name and is counted (a wrong name is worse than none); `confirm` words its answer "these bytes still stand here", never "right"; the map is made from the exe and never kept in the repository. The standing job rests until F62 is in.
- [ ] **F60 Every setting of both games in one table (user, 2026-12-31: "we have to collect all not just chains and productions or whatever").** `anno_research <game> settings` writes, from the installed game's own files (properties.xml, its type file, datasets.xml, templates.xml), one row for EVERY tag: its path, type, range, default, the game's own description, how many assets set it, the templates that carry it, and who names it in our source (file) or "nobody". Counted by main in the user's extracted settings: 6,209 tag names in Anno 1800, 3,439 in Anno 117; 4,427 and 2,258 stand in no helper's table, most of them quests, conditions, actions, trade, diplomacy, items, expeditions. The table goes to `docs/<game>/engine/names/` as a generated index, with a short head that groups the tags by area and says for each area: used by the viewer, wanted (job named), or no part of the viewer. Check: the row count equals the tag count of the game's own files; ten tags looked up by hand agree. Not part of it: decoding a reader. Result to main and checks. **[main, 2026-12-31: after F61; each row also carries the taking function of the exe and its field, from F61 (c).]**
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Blender: bumps upside down, the invented glow x10, corner colours in a GLB, the round-trip check that says OK when props are missing.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Sound: voice limits and echo sends (jobs 194, 244), 5.1/7.1.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") Rails of Anno 1800 by job 258; F4 the ice floe (facts only); the rows of the two Rust audits (F24).

- [x] (files, 2026-12-31: done in a36567d, 803c7d9, 6543741, 2e508b3, on main; the bar's words for a mod of settings are window's) **F65 Two mods of the user open to nothing in v0.0.19 (user, 2026-12-31, two pictures: "nope and nope and nothing works").
  FIRST, before F64.** (1) The mod with ModID-name "Natura Animalia" (Anno 117): the bar says "0 files · 1 list of changes · there
  is no .cfg in it to open" and the start page stays. A mod that only changes settings must end in something one sees: its
  changes laid over the game and the list opened on what it adds or changes (F61's reading is on main since v0.0.20: prove it on
  THIS mod, and where a mod adds nothing new, show what it changed, each row by name, and open the first changed object).
  (2) An object named "Railing edit 1" (Anno 117) opens with an empty 3D view: title, tabs and grid, no model, no message. Find the
  mod it comes from among the archives in the user's Downloads (read-only, each in its own empty folder, nothing run), find why
  nothing is drawn (no mesh named? a ground pattern with only a decal? a file the reader refuses?) and make it either draw or say
  in the bar what is missing: an empty view without a word is the fault (section 2: what is not drawn is counted and printed).
  Then run all mods in Downloads through `--check` and list for each: opened with picture, opened empty, refused, with the reason.
  **Main's run of his twelve mods in v0.0.19 (2026-12-30, 23:30; `--model <game folder> <mod folder> --check --short`, the share of
  the 512x512 picture that differs from its corner colour): six causes.** (a) Opacity 0 left out (mended on main by db9f700; prove
  each again): railing piece 0.0 %, Temple of Jupiter 0.0 %, the gambling house variation 1.8 % with "175 of 175 parts drawn", the
  Medici skin 1.2 % with "167 of 167". (b) The report says "N of N parts drawn" for parts nobody sees: a part left out counts as
  not drawn, with the reason. (c) Settings only, "there is no .cfg in it": Natura Animalia, Celtic Lumberjack Trees, Latium Rain.
  (d) A whole mod opens on its first small piece and not on its building: Temple of Jupiter opens the railing (0.34 by 0.04), the
  ornaments mod a piece of 0.32, the flagship mod one of 0.78: open what the mod's assets.xml adds as a building (its largest, or
  the first asset with a model), and list the rest. (e) A pack of mods in one archive (the community patch: 36 modinfo.json) reads
  as "0 files, 291 nowhere" and ends with an error: each folder with a modinfo.json is one mod. (f) A mod that needs another mod:
  Temple of Jupiter names 27 files of the ornaments mod's author folder, the flagship mod 28 nowhere: say which mod is missing
  (modinfo.json names what it needs) and take it when it lies beside. Opened with something to see: Governor's Palace skin 27 %,
  Aegyptian Architecture 11 %, quay patterns 17 % (one piece), flagship 17 %.
  Check: both of the user's cases as pictures; the table of all mods in the commit. Who: main, then the user.
- [x] (files, 2026-12-31: done in 5aa39b3 on main and ba38a92; rails wait for DeepSeek job 258; the pieces of a fan of Anno 117 NOT FOUND) **F64 A laid street knows its pieces, both games, each its own way (user, 2026-12-30: "roads cant build ... research it
  gamedata and engine"; main read the leads again on 2026-12-30).** One function a game: from the tiles (Anno 1800) or the way
  (Anno 117) of a street asset to the list of pieces with place, turn and file. Anno 1800: `DecalMapping` `*.txt.bin` = 512 bytes,
  256 neighbour masks x (picture, turn & 3), the eight neighbours from the exe's pair table 0x1451116f0, variation by the hash of
  the tile, `transition_tiles.txt`, picture -> cell of the style grid (`StyleRows`/`StyleCols`): ANNO1800-OBJECT-STATE-MAP.md, "Job
  227" (a) to (c); `quay_1800.rs` reads the table already: widen it to all 321 Street assets, rails (1010136, `railwaydecal`) too.
  Anno 117: no table; a mesh graph: the 26 endings `_straight.cfg` .. `_building_connector.cfg` (static table 0x1472ede30, filled by
  0x140344590; read by main today), piece kind 0x1423cfcd0, ending and turn 0x1423d5f50 / 0x1423d3c90 / 0x1423d5b90, the four
  `WedgeConfig` files at a building's door (0x142ee1330): ANNO117-OBJECT-CONDITION-BITS.md, "Job 201", "Job 169", "Job 178". Every
  address read again in today's exe before it is built on, with `confirmed` or `WRONG` at the place. Nothing typed: lengths 01, 02,
  05, 07, 10, 15, 20, 30, 40 come from the files of the folder. Check: for 20 shapes a game (straight, bend, T, X, end, 1x1,
  slanted in 117) the pieces against the rule worked out by hand; all shipped street assets give a piece for every case or are
  named. Then window's street tool and drawing's picture hang on it. Before F60's later steps.
- [x] (files, 2026-12-31: done in 803c7d9 and 6543741, on main) **F63 A work area that is shared costs output, as in Anno 1800 (user, 2026-12-30: "we need those").** What is decoded already
  (`docs/anno1800/gameplay/free-area.md`, reader 0x1422474a0: radius, `NeededAreaPercent`, `MinProductivityFactor`), read again in
  today's exe first. Then: for a timber yard, kiln, hunter and the other 28 `FreeAreaProductivity` assets in a scene or in "Build on
  one ground", the free share of its radius and the productivity that follows, as a number for the card (window's line with its yes)
  and for the chain's layout (shows). Two that overlap share the tiles as job 230 (a) says; until that is read again, say "shared
  tiles not counted yet". Anno 117 only after job 230 (d). Check: three buildings alone and two overlapping, numbers against the
  formula by hand; both games apart. After F61's quay area.
- [x] (files, 2026-12-31: CLOSED, not built: the lead was wrong, the tools of neither game set the bit with which an object takes its modules along; what becomes of the fields is UNKNOWN) **F62 A farm's fields go before its building (checks, 2026-12-30: both games take the fields away first when a farm's building is
  torn down; ours leaves them standing).** The games' way is the rule (AGENTS.md section 2). Read it again in each game's exe before
  building; in a scene and in "Build on one ground"; window's file by a line with its yes. Check: a tour in each game, the fields
  gone before the building. After F61's table.
- [x] (files, 2026-12-31: done in a9e1b2f, c239a1b, 3020e48, on main; left: the walls at a quay's edge) **F61 A mod that changes the game's settings is shown (user, 2026-12-30: "i have a mods im just wondering if its possible to
  visualize it. in our viever", then "Yes, give the job").** Two mods of the user's own for Anno 117, in his Downloads folder:
  `roman-quay-ground-patterns-130-5wqv.zip` (333 .cfg + 333 .bfg of quay tops in nine shapes for 37 patterns, an assets.xml with 7
  ModOps and 37 `PolygonObject` assets and one `ConstructionCategory`, texts in 12 languages, no pictures of its own: the 75 it names
  are the game's) and `celticlumberjacktrees-4tl6.zip` (only an assets.xml: 3 ModOps, two `merge`, naming 60 of the game's tree .cfg;
  planting chance 100 %). Read by main as lists only; read them as data, each unpacked in its own empty folder, nothing in them run.
  Goal, what the user sees: he opens the zip (v0.0.19's menu entry); the quay mod's 37 quays stand in the list with their names, and
  one opened shows a quay AREA in its pattern, laid from the nine shapes as the game lays it; the tree mod shows the Celtic
  lumberjack with its work area planted by the mod's list. And any other mod that only changes settings shows what it changes.
  Steps: 1. try both today and write down what opens and what not (no guessing). 2. apply a mod's assets.xml over the game's (the
  mod loader's ModOps: `add`, `addNextSibling`, `addPrevSibling`, `merge`, `replace`, `remove`, with `GUID`/`Path` and conditions;
  jakobharder.github.io/anno-mod-loader is the word on them); what is not understood is counted and named, never skipped silently.
  3. the mod's new assets in the list. 4. the quay area: how Anno 117 picks a top's shape for a tile of a polygon is the engine's
  rule; if our files do not have it yet, ask main for a decode job (which file waits, what one sees). 5. with shows: the lumberjack's
  trees from the changed settings (S26's tree list).
  Files: yours (`rust/files`, the mod reading in app that is yours); the window's list and shows' trees by "Lines in others' files"
  or a message to the owner. NOT part of it: Anno 1800's mods beyond what falls out of the same reader (say what does); writing
  mods; a mod reading outside its own folder or the game's files (never); the mod's options (`showQuayProps`) beyond their default.
  Check: both zips opened without a window (`--check`), one picture each looked at; the count of ModOps applied / not understood;
  the game's own objects unchanged without a mod (anno_research `apart` before and after). Result to `main` and `checks`.
  Order: after the farm with its modules and F60 step 0.
  **Widened by the user the same evening ("we have so many mods and everyone folows mod loader rules and game rules ... our viver
  needs to support all. possible?"):** the reader of step 2 is built for the mod loader's whole rule set, not for these two mods:
  every ModOp type, `Include`, `Condition`, `modinfo.json` (dependencies, load order, options at their defaults), several mods at
  once in their order. Measured, not claimed: a table "mod, ModOps, applied, not understood, files it brings, opened / failed" over
  a set of mods the user has downloaded himself (ask main for the folder; we download none), in `docs/shared/fixes/`. What a mod
  changes that the viewer has no picture for (prices, needs, texts of quests) is listed as "changes rules, nothing to see".
- [ ] (files, 2026-12-31: steps 0 to 6 done; LEFT: lines and trails, the hole a building cuts, the ways people walk and what they carry, depth on decals, a night part on a joint, a laid area and laid streets) **F60 Everything of an object in Blender (user, 2026-12-30, with "Greco gateway": "does blender supports all of it, if does make it fully ported ... plan it").**
  Goal: "Open in Blender" brings what the viewer shows: the line "Not in the file" gets shorter with every step until only what Blender
  cannot hold is left, each such thing named with its reason. Today's gateway (Anno 117): 41 of 41 parts, 36 materials, 32 pictures;
  NOT in the file: 25 effects of particles, 6 meshes with what the corners say of wind and ground, 1 material that wind moves.
  Files (all yours): `rust/export`, `rust/app/src/blender*.rs`, `rust/app/src/blender_sets_up.py`, `tools/blender-addons/`; the add-on
  stays Python (AGENTS.md section 1). NOT part of it: sending changed objects back into a game; a renderer that equals the game's (it
  stays CLOSE, and says so). Known, as leads: what is left out is counted in `rust/export/src/lib.rs` (lines 180, 313) and `unsaid.rs`
  (11 kinds); glTF has no word for most of it, so the data rides in the file's extras and as named vertex attributes and the add-on
  builds it in Blender. Formulas come from each game's shipped shader source, per game, never from the other one.
  Read first: `docs/shared/fixes/blender-and-export.md`, "What Blender's own source says we can lean on" (main, 2026-12-30): the
  importer makes a mesh attribute of every glTF attribute named `_...` by itself, writes extras as custom properties, and has hooks
  (`gather_import_mesh_after_hook`, `gather_import_node_after_hook`) our add-on can build in; every Geometry Nodes node the plan needs
  is in the source. A lead until step 0 has tried it in the installed Blender.
  Steps, each its own commit, in this order (the first decides the rest):
  0. **What the installed Blender can do, tried and not guessed:** one script run without a window in the installed Blender (5.3):
     named mesh attributes read by Geometry Nodes; a simulation zone that emits, moves and ends points; instances that face the
     camera with a picture cut into frames; a value driven by the frame number in a shader and in Geometry Nodes; displacement in the
     renderer of the viewport; speakers. A table in `docs/shared/fixes/blender-and-export.md`: works / works with a limit / does not.
  1. **The corners' data** (the 6 meshes): what each game's vertices say of wind and ground goes into the GLB as named attributes
     (not as colours that Blender would paint), and the add-on keeps them.
  2. **Wind** (plants, cloth, flags, the 1 material): a node group per game after that game's shader (`cloth.fx`, the plants' sway),
     fed by the attributes of step 1 and one wind direction and strength for the scene; the cloth of the gateway moves on Play.
  3. **Materials that move or change** (`unsaid.rs`): a picture that slides, a picture that changes, a second picture over the first,
     a second map of shade, light that glows at night (one switch "night" for the scene), water, rooms behind windows, depth by a
     map of heights, pieces that fly: each as a node group, or named as what Blender cannot show.
  4. **Particles** (the 25): our reader of the games' particle files gives emitters (where, how many, how long, speed, size, colour
     over life, the picture and its frames); the add-on builds each as a node system that plays on the timeline. First the gateway's
     fires and smoke, then every kind the games ship, counted: N of M kinds built, the others named.
  5. **All sequences and what comes and goes:** every clip as an action of its own, not only the first; what is there only at night
     or only in a state, in collections one can switch.
  6. **Sounds** as speakers where the object has them, if step 0 says they work.
  Check: for each step the gateway and two objects of Anno 1800 (one with cloth, one with smoke) opened in Blender without a window,
  one picture rendered at the viewer's camera and compared with the viewer's `--check` picture of the same moment in numbers
  (the share of pixels that differ, and where); the count in "Not in the file" before and after. Result to `main` and `checks`.
- [>] 2026-12-30, 17:30: a farm goes into a scene with its modules (window's yes is given); the count beside each finding of the style report; job 222 when checks has read it; R1 (files has most of the layout and Clippy findings, and the test in `island_xml.rs:346` that checks nothing).
- [>] 2026-12-30: F51 to F54 merged (b1db1c2, 74fdc1b: a mod never reads outside its folder or the game's files; `.lnk` of Anno 1800 NOT followed until the user says yes). F55 the style report on the games' own buildings (still about one remark for every two; name the measures), F56 its speed (24 s, then 8.5 s), F59 a real mod of Anno 1800: handed in, 631394c BACK for the stamp of the kept measurements. Then: neighbours of a mod's building (Vintner first), window's kit, F57 save and load of what is built, F58 a building of Anno 117 turned by 45 degrees.

- [w] **F4 The ice floe** (user, 17:40: "why ice flow is not properly rendering?"; `Ice Floes static`, GUID 100809, Template IceFloe,
  Variation 1 of 4). What the game's files say about it (its cfg, its variations, its first pictures, its material) and why ours
  looks wrong; `CHATS/renderer/notes/ice` has leads. Result: the finding in the fitting file of `docs/shared/fixes/` and a message to
  `main`. NO mend: the user decides whether it stays as shipped. Handed in 2026-12-27, 20:20 (commit 1e32163: shipped so, no
  change of the program); waits for `checks` and the merge.

- [x] **F22 A GLB as Python writes it.** Goal: "Export GLB" writes the same model as the Python program; the window's tours only
  cancel that dialog, so nobody has proven a written file. Ten objects of each game (the ten of F17), without a window: meshes,
  materials, textures, animation tracks and node names compared part by part; what ours writes more or less on purpose is listed
  with its reason. Files: `rust/export`, yours. Not part of it: Blender's import. Check: the table in `app-and-tools.md`. To `checks`, `main`.
- [x] **F23 The list fills without the higher peak.** F21 made the list faster and the peak of memory in Anno 1800 higher (1,075 ->
  1,130 to 1,180 MB). Goal: the F21 times with the old peak, or the reason why not, in numbers. Then the next large part of the 1.5 s
  after the settings in Anno 117, if it lies in your files. Check: old and new in turns, three rounds, time and peak. To `checks`, `main`.
- [x] **F24 Typed game values in your files.** `docs/shared/engine/hand-written-values.md` lists them (section 2 of AGENTS.md). Goal:
  each one in `rust/files`, `rust/sound`, `rust/export` is read from the game's files or exe at run time, or reports NOT FOUND; the
  list gets shorter by them. One game at a time, with `apart save` and `compare` before and after. Not part of it: values of the
  shows. Check: the list before and after, tests of both games. To `checks`, `main`.
- [x] **F25 The quay of Anno 1800, the two rests.** The triangle of ground at cut corners, and the tiles beside certain streets that
  should carry other pictures (job 85, confirmed with the turn against the clock). Read what is missing yourself in today's exe;
  hand a read over to the main chat only when it is more than a few minutes. Needs pictures: collect them into one queued job. To
  `checks`, `shows` (the quay in shows), `main`.
- [x] **F26 Your docs and notes, sorted (user, 2026-12-28: "make sure every notes and all docs are polished and orginized").**
  Goal: a reader finds in each of your docs what holds today without reading it whole. In each file of `docs/` that your jobs wrote
  into: a contents list at the top that matches the headings; "Open issues" first and only what is open; one date form
  (2026-12-28); what a later entry replaced says so at its place (never deleted, section 3); no "above", "below", "next entry".
  No decoded fact is reworded, no file moved or renamed (others point at the paths). Your `notes` folder as section 7 of AGENTS.md
  says: text only, named by subject, a `README.md`, the answered ones gone, pictures out. Beside your other jobs, a file a commit;
  needs no queue. Check: the list of files you went through, with what changed, in the commit. To `checks`, `main`.
- [x] (files, 2026-12-31: F27 def6575, F29 51cc48a, F28 b5f53fd, all on main) F27 finding the games, also from the folder above or inside (`def6575`, waits for `checks`); F29 find by the name on screen (`51cc48a`, waits for `checks`); F28 the showpieces of the front page read whole (done by `--ask object`, pictures open).
- [x] **F30 Buildings with what belongs to them (user, 2026-12-28: "everyfarm has farmfields and every building that have extensions ... are missing").** (a) what each `ModuleOwner` owns, both games apart; (b) layouts the game ships; (c) the rule of laying them only after DeepSeek's jobs 96 and 97 are confirmed. **Done 2026-12-28: readers merged (owners, layouts, saved games d4ad570, footprints bf271b4); drawn by D8.**
- [w] **F31 An object's animation is the timelines of all its files (user, 2026-12-28, the Anniversary Rocket: the box offers "Idle, Walk, Work" of 0.7 s, no firework).** (a) where `plays.rs` takes the list and the length from, and what the view does with a mounted file whose timeline is longer; (b) how many objects of each game get them from a mounted file; (c) the names for 1000, 2000, 3000 on what is no person. The rule itself: DeepSeek's job 98, built only when confirmed. **2026-12-28: mounted files play the object's sequence, both games (merged ea2ce4d); the bar's true length waits for checks (one line in model.rs, decided by main).**
- [x] F32 (2026-12-28): every mounted file is asked for the list and the sounds of its timeline. F33: a building's work area (tiles in its radius) and the trees its data names, both games. **Done 2026-12-28: F32, F33 merged df24e17.**
- [x] F34 (2026-12-28): the game's build menu as a tree from the game data (region, tier, category, buildings, icons), each game apart. **Done 2026-12-28: merged df24e17.**
- [x] F35 (2026-12-28): findings first: can the placed buildings and modules be read from a savegame of each game (the shipped ones first, then the player's own, read only, never changed), as `Layouts` gives them from stamps. **Done 2026-12-28: merged d4ad570 (33 saves read, none changed).**
- [x] F42, F43 (slanted grid; at work and at rest, both games), F44 (chain counts, `whole_chain`), F45 first part (Anno 2070's archives in Rust; **second part waits for the user's Anno 2070**), F46 (maps as XML for Blender, all 447), the "may this module stand here" call, `about` with the studio's definitions: **merged 2026-12-29, up to 26e5987.** F22 to F26: done and merged earlier (files, 2026-12-29).
- [w] F47 (work area's productivity, bbb8808), F48 (extra goods and power in the chains, 1800, 1c787c1), F49 (the add-on's division by zero, 9b2314d), F50 (the 15 Python scripts under `tools/dev`, c0d0626): handed in 2026-12-29, with `checks`.
- [?] Anno 117's silos in a chain need a read above `0x1478ed000` of the Anno 117 exe (how a BuildingBuff's ProductivityUpgrade and AdditionalOutput reach the farm): the user decides whether that part may be read.
- [w] **F51 (2026-12-29; user: "We need to add a Feature", a modder's file): the viewer opens what modders make, both games.** Steps 1 and 2 (1e26064: a folder from outside laid over the game; the modder's winery stands in four variants), step 3 (6ad23ea: a mod's lists of changes; 938 changes in Anno 1800, 169 in Anno 117). BACK from checks for two faults, two more from window; all four mended in the next commit, which also holds F52. Merged only as one piece.
- [>] F52: a zip opened as it is; `--ask mod`, the check for mod authors. Then the player's own lists of switched-off mods and options, .lnk of 1800.
- [ ] (files, 2026-12-31: done with F55, F56, F59; LEFT: people, particles and sounds for each tile; format and size of the pictures of a mod's props) F53 (user: "hey this visual thing doesnt match game style ... use this or that"): the style check, both games, each against its own buildings: Will not work, Stands out, Fits; only the mod's own files; detail levels and night glow as files and switches say; gloss only when its channel is read from each game's shader.


## window

- [ ] **W39 The patch finder says what a patch changed: by name, in every patch, by meaning, and in the settings (user, 2026-12-31: "we need to enhance it our patcher finder. currently its basic one. read it and enhance it", "continue working on patcher"; FIRST of your jobs, before the rest of W38).** *Goal, and what one sees then:* one asks the program "what did the patches change about the aqueduct" (the question a modder asked him: what did a patch change so that aqueducts no longer stand on water, and is there a way back) and gets the answer in a minute, on a page one can send on: every file of that name that a patch replaced, added or took away, in which patch and when it was made, what changed in each, said once in words where forty files got the same change, and what changed in the game's settings for those objects. Today the report cannot: main needed `find`, 47 times `versions` and a script of its own. *What main read in the code and saw in its run of 2026-12-31 (Anno 117; leads, read them again):* (1) `rust/export/src/patched/texts.rs`: only the newest archive (`latest`), 40 files with the most bytes first (`FILES`), 200 lines each (`LINES`), 1,000,000 bytes at most (`LARGEST`); what is left out is only counted. `images.rs`: 24 pictures of the newest archive. Of the 210 aqueduct files that patches replaced, the three pages named two. (2) The main page lists every replaced file and has a filter box and a CSV button; the lines that changed do not follow the filter. (3) No patch has a date on the page, though `layers` knows when each archive was made (zz_patchfiles_150: 2026-04-07; 301: 2026-11-18). (4) A file that a patch stores anew with the same bytes counts as replaced: 8 of the 47 aqueduct text files. (5) All 16 `.ifo` of the aqueduct's pieces differ in one line, the stamp `<VersionNumber>`; 14 of their `.cfg` got the same dozen material switches (`PUDDLES_ENABLED` and others) and lost the same four. Said once, that is the whole answer; line by line it is 1,100 lines. (6) `data/base/config/export/assets.xml` (46 MB) stands in ONE archive (config.rda, which an update writes anew: made 2026-11-27), so the PC has no older version and the report is silent on what a modder asks first; the file is also over every size limit of the report and of `versions` (2,000,000 bytes, 160 lines: two sets of limits for one thing). (7) Nothing says whether the game's program changed. (8) The three pages link each other by file name: renamed or sent alone the links break (the user zipped them to pass them on the same evening). No folder of the PC stands on them (main counted: none): keep it so. (9) The Python command had `--focus <archive>` and `--diff-lines`; the Rust twin fixed both. *Parts, in this order, each its own commit, each with a line for the change log:* **(a) Asked by name.** `--ask patched <game> <word> [patch]` and a field for the word in "Patched files…": for each patch, oldest first, with the date its archive was made: the files whose name holds the word that it replaced, added and took away, by kind (text, picture, model, sound, other); for the text files what changed (parts (c) and (d)); at the end one line for the settings (part (e)) or why nothing can be said. The same as a page. **(b) Every patch, not only the newest:** the page of texts and the page of pictures for any archive that replaces something (`overwrites <page> [archive | all]`; the newest stays what the F8 key makes), each patch with its date, its counts by kind and its largest folders. **(c) Nothing left out silently:** every replaced text file stands on the page with its counts of lines, most changed first, not largest first; what is not shown says why (too large, not text, the same bytes); the lines of each file are made when one asks for them (a page for each folder, or one small file each that the page opens), so that no page takes the browser minutes; one set of limits for the report and `versions`, and a word to lift them for one file. **(d) Said by meaning.** The games' own XML kinds (`.cfg`, `.ifo`, `.fc`, `.prp` and what else both games ship as XML: count the kinds first, in both games) are compared as trees: a change is a path with its old and new value (`Models/Model[2]/Materials/Material[0]/PUDDLES_ENABLED: none → 1`; for an `.ifo` which shape changed: BoundingBox, BuildBlocker, the other blockers, each dummy). Told apart and counted apart: stored anew with the same bytes; only a stamp (`VersionNumber`); only numbers that differ after the sixth digit; real changes. The same change in many files is said once, with the number of files and their names behind it. Which tags count as a stamp, and the sixth digit, are OURS and stand on the page. **(e) The settings, asset by asset.** Two versions of a settings file (assets.xml, templates.xml, properties, the texts; each game's own, found the way the program finds them now) are compared by asset number, read in a stream and never whole (AGENTS.md, point 3 of its head): assets added, taken away, changed; each change as its path with old and new value (`149792 Aqueduct Egyptian Aqueduct MinGround Main · Values/Building/TerrainType2: … → Coast;NormalLand`); sums by tag and by template ("TerrainType2 changed in 3 assets"); filtered by word, number or tag. The older version comes from (f), or from a file or folder one names: `--ask settings-changes <game> <older file or folder> [word]` (a modder's older copy, an older extraction). Files' F61 reads assets in a stream in the research tool (on its branch until it is merged): one reader, not two; ask files. **(f) A record for the next patch.** When the program meets a version of a settings file that it has not seen (the archive entry's size and date), it keeps a copy in its own data folder, packed with what the project has (no new crate), with the date; say first what that costs on disk for each version and game, show the sum on the page Tools and give a way to clear it. "Patched files" then says what the newest update changed in the settings, by (e). The record begins with the version that is installed at the first start after this part. The same record keeps, for each version, the list of the archives with size and date, and the game's program by size, version text and build stamp, as far as they can be read without a typed place. The copies are the studio's files: they stay on the PC and never go whole onto a page. **(g) A way back.** Where (e) knows the old value: "Write a mod that takes this back" writes a small mod for that game's mod loader (its own format, as our reader of mods reads it) into a folder the user names, never into the game's or his mods folder by itself; the proof is our own reader: the new settings with that mod give the old values. **(h) The game's program.** One line on the page: the program's version and build stamp, whether it changed since the record, and how many of the places our program reads in it were found and which were NOT FOUND (say first what exists for that today: the journal's lines, "Test the app"). **(i) Pages one can send:** all pages of a report in ONE folder with links that hold when the folder is moved or zipped, and "everything in one page" for a small answer such as (a); a test that no page holds a folder of this PC, a user name or a drive letter. *Files (yours for this job, by main, 2026-12-31; "Who owns what" says so):* `rust/export/src/patched/`, `rust/files/src/inspect/changes.rs` and `unified.rs`, `rust/files/src/extract/versions.rs`, new files for this job under `rust/files/src/inspect/`, and your `desk/patched.rs`, `desk/versions.rs`, `desk/asked.rs`, the dialog and the menu. Module lines in `rust/files/src/inspect/mod.rs`, `rust/files/src/extract/mod.rs` and `rust/export/src/lib.rs` ride as "Lines in others' files". *NOT part of it:* the reader of the archives itself; anything written into a game's folder or a mods folder; anything fetched from the internet; Anno 2070. Both games in every part, each with its own kinds of files and its own places (section 6 of AGENTS.md). *The check that proves it:* `--ask patched 117 aqueduct` answers in under a minute, from the installed game, what main found by hand (numbers of 2026-12-31 as leads, the test counts them itself): 843 names, 210 replaced, 47 of them text; patch 150: 16 `.ifo` with only the stamp, the material switches of the `.cfg` said once; patch 301: the box of the Egyptian water source moved, `UseAltWaterHeight` new in four files; 8 stored anew with the same bytes; the settings: "one version only, none older known: name one". The same question in Anno 1800 with a name of its own. (e) on two made-up settings files in a test, and on the installed file against a copy in which the test changed three values. The whole report of each game: its time and its peak memory, through `quietly picture --long`. Unit tests for the tree compare and the groups. *Result to:* main and checks, a commit for each part; after (a) one line to main at once, because the user waits for it. Subagents for the parts that do not need each other ((d), (e), (i)).
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The tree tool: planting and painting trees (Anno 117's planting by hand is ours and says so).
- [x] (main, 2026-12-31: on main 2348a69c, fa5efe76, e2897aea; window's word) (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") W35: the style check in the window.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The Animation box offers what the object itself has (after files' F31).
- [x] (main, 2026-12-31: window read the palace's pick again in the exe: the player steps through the six wings with the key for the next look, `0x140b2b050` and `0x140873aa0` with GuidVariationLists of asset 142880; wings, zoo enclosures and the copied rectangle are built (desk/plot.rs, homes.rs, town.rs); the card's three numbers are in 416e0612, with checks; one palace and one ministry is part (e) of the second W38) W34's rest: copy a rectangle, palace wings, zoo enclosures; the card's three numbers.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") W33 and W4: the rest of python-to-rust.md by tour; W11 docs and notes.

- [ ] **W38 The game's action sounds play at the action, not from a list (user, 2026-12-30, picture of the Sound menu with 31 rows
  of one building: "why do you give so many sounds if these sounds need to be tied with mouse actions when we build").** Each row
  of an asset's `SoundEmitter` belongs to something one does: `BLD_Build` at setting down (plays already), `BLD_BuildFail` where it
  may not stand, `BLD_MoveStart` / `BLD_MoveSuccess` at taking up and setting down again, `BLD_Rotate`, `BLD_Copy`, `BLD_Cancel`
  at putting it back, `BLD_Upgrade` / `BLD_Downgrade` / `BLD_UpgradeFailed`, `BLD_StreetWaypointAdd` / `Cancel` in the street tool
  (W37), `OBJ_Select` at a click on a building, `OBJ_ConnectedToStreet` when a road reaches its door, `OBJ_SelfDestroy` /
  `OBJ_RuinedByCombat` / `OBJ_Repairing` / `OBJ_Repaired` with the shows that break and mend. Wire each to its action in the build
  mode and the shows, each game by its own asset and its own names; when the engine plays which (who calls it) is read in the exe
  where the name does not say it (a job for DeepSeek through main if needed). The menu then holds only what has no action here:
  ambience and loops; the `MultiplayerBuildingSounds` (another player's actions) and `IncidentSounds` (fire, illness, tremor: we
  have no incidents) leave the list and stand under More > Inspect for who wants to hear one. Check: a tour that does each action
  and reads which sound was asked for, both games.
- [ ] **W37 Streets, rails and quays laid by pulling, as each game does (user, 2026-12-30).** The tool: Anno 1800 `CBuildModeStreet`
  (0x140b3a0f0): the way with one bend, which leg first (|dx| against |dz|), Shift for way points, plazas as a rectangle; "Job 227"
  (e) and "Job 168". Anno 117 `CBuildModeGraphBase<0>`: both bend orders, the slanted and the straight candidate, weights from **[Job 273 docs, 2026-12-31: "both bend orders" outdated wording: Job 228C notes one bend order per endpoint call (`ANNO117-OBJECT-CONDITION-BITS.md:7739`);]**
  `MeshGraphStyle`; "Job 169" (read again by checks 2026-12-29: the way is right). The menu's rows for every street asset of the
  region, the preview in the hand, cost by length, undo, taking away. The pieces come from files' F64 behind one function; until it
  is there the preview shows the tiles of the way only. Each game by its own rule, its own test. Replaces W36's "not built yet".
- [>] 2026-12-30, 17:30: its half of the gate of v0.0.19 (70 tours) FIRST; then 10ac06a with checks, the mend of the building missing after quick clicks (Anno 117), the tour step `firsts` for D23, the View switch for `--land`, S27's call, the half tile at 45 degrees (F58), R1.
- [>] 2026-12-30: W32 to W34 merged (f67a771, e0efe3a); W35 first part and the .zip from the menu merged f15438b. Next: files' new neighbours in (its two stop-gap filters out, the picture again), checks' three small points ("Done" where a mod has a fault), the click on a line of the report (after D17), the game's kit of a region, the calls of S24, S27 and D19.

- [ ] **Standing, window: the whole of both games' settings for your area, traced (user, 2026-12-31: "let helper use it all xml to trace it and get to decode engine").** Go through every property group of your area yourself (main's `notes/settings-defaults-1800.txt` and `-117.txt`, and the user's extracted settings, read only, his `_mods` folders left out); for each group: read by us (file), typed by us, or missing. What is missing and would be seen or heard goes to main as a decode ask in one message (which file of ours waits, what one sees then, the tags with their defaults as leads); main writes the job for DeepSeek. Beside your other jobs, a group or two with each report; nothing from the settings is typed into code.
- [ ] **W38 The build mode as the games' settings say (user, 2026-12-31: "keep tracing dont trace few"; your table `chats/window/notes/settings-tags-build-mode.tsv`).** In this order, each its own commit, each tag confirmed in the installed game and its reader in the exe first: (a) a place is refused where radii of one kind overlap, with the game's own text (files' `overlaps.rs`); (b) ColorConfig whole: the tools' colours on objects, the pull rectangle, the circle at the cursor, UpgradeGhostColor, DeleteGhostColor, instead of our five in `plot.rs`; (c) BuildToolModifierTexts and MouseCursor: the game's words and pointers for each tool and held key; (d) Anno 117 InvalidBuildReasonsFlyouts: the game's words why something may not stand there; (e) UniqueType/UniqueScope: only one such building; (f) Anno 1800 UseGhostMode: tall houses near the cursor turn see-through (reader lead `0x140b41fe0`); (g) StreetOverlayFeature and SelectionFeature colours; (h) Anno 1800 a street raised in place (UpgradeModeTarget), and the mark where something joins (RailwayConnectorHint, Anno 117 StreetConnectionIndicator); (i) DefaultBuildModeDragTypes with EnterHybridDragThreshold: a street by pull or by two clicks; (j) ModulesRequiredForFullProductivity on the card. Not part: the grid lines and outline (job 275, drawing), the one-click road (job 273), walls over cliffs and water (drawing, after job 267). Proof each: a tour that uses the tool, the text or colour read back.
- [ ] **W4 The double check of the Python window, next part** (user rule: the Python window is not deleted before every button, menu,
  text and number was checked twice). Go on in the table where it stops: the next 40 rows, each with what was compared and how.
- [ ] **W11 Your docs and notes, sorted (user, 2026-12-28: "make sure every notes and all docs are polished and orginized").**
  Goal: a reader finds in each of your docs what holds today without reading it whole. In each file of `docs/` that your jobs wrote
  into: a contents list at the top that matches the headings; "Open issues" first and only what is open; one date form
  (2026-12-28); what a later entry replaced says so at its place (never deleted, section 3); no "above", "below", "next entry".
  No decoded fact is reworded, no file moved or renamed (others point at the paths). Your `notes` folder as section 7 of AGENTS.md
  says: text only, named by subject, a `README.md`, the answered ones gone, pictures out. Beside your other jobs, a file a commit;
  needs no queue. Check: the list of files you went through, with what changed, in the commit. To `checks`, `main`.
- [x] W12 (2026-12-28): the first start of a stranger who unpacked the release zip: no game, one game, no Blender, no rdm4/texconv, old settings; what the window says in each case, and the mend. **Done: in v0.0.16.**
- [x] W13: Help has the manual, "Report a problem" (the issue form) and the releases page. **Done: in v0.0.16.**
- [x] W14: one voice in every menu, dialog, hint and message; a list first, then one commit. **Done: in v0.0.16; leftover texts merged b32ff35.**
- [w] After F31 and job 98: the Animation box offers what the object itself has, with its true length (the main chat writes the job then).
- [x] W15 (2026-12-28): a switch "with its fields and modules", greyed with a hint where no layout is shipped; never waits on the window's thread. **Done 2026-12-28: merged b32ff35, connected by W18 (ea2ce4d).**
- [x] W16 (2026-12-28): the game's build menu as a second way to browse; waits for files' F34. **Done 2026-12-28: merged d3f0960; the icon bar with the chain graph is being built.**
- [>] W17 (2026-12-28): the game's time bar: a one-step button, the time of day as a clock one can set, and a day that runs by itself at the game's pace. **2026-12-28: the one-step button merged b32ff35; the clock and the running day wait for drawing's D10; the speeds for files' reader b603d1e.**
- [x] W20 (2026-12-29): View > "Lay out its modules". **Merged f077f0e (97360c6) and 1f5ac17 (68e039b).** Second part (slanted pieces of 117, the games' grid while laying, touching) and W17's clock: on main's state as one hand-in, asked 2026-12-29, 01:30.
- [x] W25 (chain button, 49bc436), W26 and W30 (looks, GLB with fields, 3bcf937), W31 (every module of a farm gets its look, piers and pathways join; e13a468). **Merged 2026-12-29.**
- [w] W32 (2ac848e: Open from outside the game, the card's line, a mod's buildings in list and build menu), W33 part 1 (0c57cc1: the Assets page by tour), the map seed pages (7aa338f), "The build mode" in both state docs (264646d): with checks.
- [>] **W34 (2026-12-29; user: "currently we have just idea not a 1 to 1 feature"): the games' build mode.** Step 1 done (the list: 31 lines for Anno 1800, 30 for Anno 117). Step 2: a building in hand over the game's grid, turned, next look, placed, pulled, taken away. Rules behind jobs 166 to 174; 172 (the mouse pointer) is their root.
- [x] (main, 2026-12-31: on main 2348a69c, fa5efe76, e2897aea; window's word) W35: the style check in the window: stand it beside the game's, the card's report, copy the report, the region's kit.
- [ ] W33: the rest of `python-to-rust.md` by tour.


## checks

- [x] (main, 2026-12-31: never a merge: the test counted people who stand by chance; mended db4381b5, green three times on main (checks)) (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The red fence test: since which merge.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") C10: the hour-long run on today's main, both games: the gate of v0.0.20.
- [ ] (given 2026-12-31, 06:00; user: "what else on the list ... that you didnt added for agents") The three sound tests with their settings; R1's three numbers against v0.0.19; C11.

- [ ] **C16 What draws waits more than twice as long as it works (user, 2026-12-31: "keep working on enhancements on tools").** Before C15's (a) and (b); after the reads that a merge waits for. *Goal, and what the user gets:* a helper has its picture in a minute, not in seven, so every job with a picture in it is done sooner. *Measured by main* from the queue's record, 2026-12-27, 21:13 to 2026-12-31, 20:10 (95 hours, 2,695 jobs; `python -I <main's chat folder>/tools/queue_waits.py` prints it again): what draws (picture, unseen, look, long, a build that draws) worked 65.2 h and waited 149.2 h, while the two places were in use 34 % of the time. Pictures that worked under 30 s: 147 jobs, 0.6 h of work, 23.2 h of waiting, the median wait 425 s; 30 to 120 s: 197 jobs, 3.6 h of work, 29.4 h of waiting. One picture of 27 s waited 5,408 s, one of 15 s 4,536 s. 41.1 h of the waiting (28 %) passed beside a FREE place: 30.3 h of it while builds ran, 9.4 h while one drew and no build ran, 1.3 h while nothing of the queue ran. Behind a `look`: 5.2 h. By helper: shows 36.1 h, drawing 34.8, window 29.8, files 17.8, checks 17.2, main 13.5. *Parts:* (a) each line of the record also says the job's largest memory and its processor seconds (the job object of Windows counts both; read its page first), so the limits below come from numbers and not from a guess. (b) the shortest first: among those that wait for a place that draws, the one goes first whose same command took the least time before (the median of its last runs in the record; a command never seen counts as 60 s), and nobody waits longer than 15 minutes behind shorter ones; `status` (C15) shows the order and why. (c) what a second one that draws needs free: today 10 GB flat (`BESIDE_ONE_NEEDS`), and a build beside a picture 6 GB (`BESIDE_A_PICTURE`); set both from what (a) measured over a day, with the margin said; the 30 GB rule of the user stands. (d) a third place for what the record says is short (under 60 s), if the card and the memory allow it: proven with three small pictures at once against the same three alone: every picture the same to the byte, and the time of all three. *Files:* the sources of `quietly` (yours). *Not part of it:* more builds at once; ending or slowing a program the queue did not start; the rule that a `look` draws alone. *Known (leads):* `turns.rs` (`DRAW` 2, `BUILDS` 4), `main.rs` (`PICTURE_NEEDS` 4.5, `BESIDE_ONE_NEEDS` 10, `BESIDE_A_PICTURE` 6, `LOOK_NEEDS` 6, in GB); since 2026-12-31 `--long` has only the second place. *Check:* the tests of `quietly`; then `queue_waits.py` over the three days after the install: pictures that work under 120 s wait less than a third of today's median (400 s), nothing waits longer than before, and no picture of a test differs. *Result to:* main, which installs it with a backup and runs `queue_waits.py` again.
- [ ] **C15 `quietly` tells more: its help, who has the turns, and who takes the memory (user, 2026-12-31, the same words).** Small; part (c) first, beside your reads. *Goal:* a chat that waits knows why, and the lead sees a stall without asking five helpers. *Parts:* (a) `quietly.exe` without words, with `--help` or `-h` tells its kinds of turn in a dozen lines and starts nothing (2026-12-31, 19:55: files asked `--help`; the log says "did not start: program not found"). (b) `quietly.exe status`: who has each place (the chat by its worktree, the first words of the command, since when), who waits (since when, for which place), which jobs are held back, the free memory; and for a job that waits, how long the same command took before (the median from the log). (c) in the line of a job that is held back or waits for memory, in the log and in `status`: the three largest programs that are no job of the queue, each with name, process id, GB and since when (2026-12-31: a PowerShell of DeepSeek held 7.6 GB, the free memory fell to 0.8 GB, builds were held back and one long run was ended for memory, and only a search by hand found who it was). It names them and ends nothing. *Files:* the sources of `quietly` (yours). *Not part of it:* ending or slowing any program that the queue did not start. *Check:* a program of your own that takes 3 GB shows in the held job's line; `status` beside two jobs that run; `--help` leaves no line "did not start". *Result to:* main, which installs it with a backup; the lines for `tools/dev/README.md` in the commit message.
- [ ] **C17 The plug-in for Binary Ninja finds the tools folder where it lies (main, 2026-12-31; user the same day: "why you didnt upload fully tools folder to the github, other users will find it helpful").** Small, after C16 (b). `rust/binja/src/job.rs:64` (`TOOLS`) and `rust/binja-host/src/lib.rs:11` (`LIBRARY`) compile `CARGO_MANIFEST_DIR` into the two libraries: the built `anno_binja.dll` holds the project folder of the PC that built it (with the user's folder name in it, found by main in the installed one), works on no other PC, and built in a worktree it points at a folder without tools. Wanted: both find the folder at run time from where the loaded library lies (its own path, read the page of the Windows call first), with the error said when it is not there. Then main puts `bn.exe` and the plug-in into the download of the tools; until then they are left out. *Check:* the built library holds no path of the PC (`grep -a -c -i 'users'` gives 0), and `bn.exe` answers one question with Binary Ninja open, when the user has it open. *Result to:* main.
- [w] (main, 2026-12-31, 20:15: **main does this itself now**, so that C16 and C15 come sooner; the build settings are main's file. checks only reads main's table and says what it doubts) **C14 Where a helper's build spends its time, and the builds made faster (user, 2026-12-31: "keep enhancing it", of the tools in tools/dev; the same day: "why agents are so slow at reserching it all?").** After the reads that a merge waits for. *Goal, and what the user gets:* every helper answers sooner. The queue's own record since 2026-12-27, 21:14 (counted by main from `logs/quietly.log` and `quietly.log.1`): 1,741 builds, median 97 s, nine in ten under 432 s, the longest 2,517 s; 86.6 hours of building and 31.6 hours of waiting for a turn. On 2026-12-31 single builds of the program's tests worked 685 to 2,443 s. *Parts:* (a) measure, alone in the queue, with `cargo build --timings` (the Cargo Book, "Reporting build timings") the three commands that the log shows most, each twice: after one touched file of the crate, and after main was taken in: which crate takes how long, how long the linker takes, how many test programs are linked, the memory at the peak. (b) try one thing at a time, each measured the same way, and only what the books allow (read the page first and name it): a profile for tests that inherits `quick` with a lower opt-level for the crate compiled most, the crates it needs kept at 3 (the Cargo Book, "Profiles", overrides); a linker that ships with Rust (the rustc book, `-C linker`); `codegen-units` and `incremental` of that profile; whether `cargo clippy`, `cargo check` and `cargo test` of one helper can share more of what they compile. For each: seconds to compile, seconds the tests then take to run (a slower run eats the gain), memory. (c) the proposal to main as one table; main changes `rust/Cargo.toml`, you measure that branch once more before it is merged. *Not part of it:* the `release` profile and all that goes into `tools/bin`; a crate or program from the internet; more builds at once. *Known (leads):* `quick` inherits `release` with `lto = false`, 16 codegen units and `incremental`; `anno_app` is one program crate, so its tests compile all of it once more in test form; main measures the app's test build with `--timings` on 2026-12-31 and sends you the numbers. *Check:* the same three commands before and after in two helpers' worktrees, every test still passing, the numbers in the commit message. *Result to:* main. **[main, the same day: (d) measure also how much processor time Windows' own virus scanner (`MsMpEng`, 1.0 GB at 20:00 beside three `rustc`) takes while a build runs, with and without a build. Measure only: its settings are the user's, and main puts the number before him.]**

- [ ] **C13 Where v0.0.19 is slow, measured (user, 2026-12-30: "performance agent needs to work on the performances badly").** Now,
  before other reading. With `anno_bench` and tours, alone in the queue (`look`), both games: opening (small, large, Hippodrome,
  a mod), each kind of show, the build mode with a building in the hand and a pulled row, a whole chain as a scene with people and
  carts, a farm with fields, particles and cloth in wind. For each: ms a picture (mean, 1 % worst, the worst), stand-stills over
  50 ms with what ran then, CPU and GPU apart, memory at start and end. One table sorted by what the user feels most, to drawing
  (D24) and main; the owner named for each row. Then again after each of drawing's mends.
- [>] 2026-12-30, 17:30: read job 221 first (D23 builds on it), then shows a86e76f and 2005fa5, window 10ac06a; C12 thin against fat LTO; R1: its own crates (binja's three functions that must be `unsafe fn`), the rule in every read, the four numbers at every version; v0.0.17's memory level.
- [ ] **C6 DeepSeek's answers that a job waits for** (standing job, on the main chat's word). The main chat names the answer and
  the helper that waits. Read the instructions it cites again in today's exe (`anno_research.exe <game> code <address>`), write
  `confirmed <date>` or `WRONG, <date>: <what stands there>` under it in the doc, commit, and tell the helper and `main`.
- [ ] **C5 Read each helper's commits before they are merged** (standing job, beside C1 to C4: a report is read within the hour).
  When a helper reports a commit: `git diff main...<its branch>`: does it do what its message says, only in its own files, section 2, both games, is the proof real? The verdict
  to `main` and to the helper: `OK`, or `BACK:` with the reason.
- [ ] **C11 Your docs and notes, sorted (user, 2026-12-28: "make sure every notes and all docs are polished and orginized").**
  Goal: a reader finds in each of your docs what holds today without reading it whole. In each file of `docs/` that your jobs wrote
  into: a contents list at the top that matches the headings; "Open issues" first and only what is open; one date form
  (2026-12-28); what a later entry replaced says so at its place (never deleted, section 3); no "above", "below", "next entry".
  No decoded fact is reworded, no file moved or renamed (others point at the paths). Your `notes` folder as section 7 of AGENTS.md
  says: text only, named by subject, a `README.md`, the answered ones gone, pictures out. Beside your other jobs, a file a commit;
  needs no queue. Check: the list of files you went through, with what changed, in the commit. To `checks`, `main`.
- [x] C7 (2026-12-29): no show leaves memory behind (every show three times, the volcano twelve; a loss under about 10 MB a show would not be seen). C8: the speed table of the shows at 4K. **Merged with 1f950d3.**
- [ ] C10: the hour-long run, on the merged build that becomes v0.0.17.
- [x] C10 (an hour with shows: nothing grows), v0.0.16 against v0.0.17 (2,804 and 2,906 MB, not alone), quietly's own store of built shaders (1b9c4ce, installed), both Cigars chains (3.3 and 3.6 s, 3.0 and 3.2 GB; 8c6bc15). **Merged 2026-12-29.**
- [ ] An hour with Anno 117, large objects and a chain; v0.0.17's memory alone; the chain opened eight times; with carts.


## Main (the lead)
- [x] (main, 2026-12-31, 21:45) The user's question (not the project's): what a patch of Anno 117 changed so that aqueducts no longer stand on water. Run with the viewer's own questions: `overwrites` (three pages in `reports/`), `find aqueduct` (843 names, 210 replaced by a later archive) and `versions` on all 47 replaced text files. Found: patch 150 (made 2026-04-07) gave every piece of the Roman aqueduct a new `.cfg` (material switches) and `.ifo` (only the stamp: no shape changed); patch 301 (2026-11-18) moved the box of the Egyptian water source and added `UseAltWaterHeight` 0; 8 files stored anew, the same bytes. None of it says where an aqueduct may stand. That stands in assets.xml (`Building/TerrainType2`: 149792 Egyptian `Coast;NormalLand`; 19723 Roman and 29525 Celtic none, so the default `NormalLand`; no piece names `Water`), of which the PC has ONE version (config.rda, made 2026-11-27): what the patch changed there is INFERRED, not seen. NOT checked: an older assets.xml; the exe; a mod that adds `Water` (not tried in the game). Led to W39.
- [x] (main, 2026-12-31, 21:40) Merged on checks' OK: shows up to b8d5f332, window up to bf8ac508, drawing up to 1618cf1f (trial merges clean; `cargo check --workspace --all-targets --offline` at 2d5ee708: exit 0, no error). The change log has their lines. NOT run by main: the tests.
- [w] W39, the patch finder (user, 2026-12-31: "enhance it"): given to window together with the report's files. Waits for: window's commits, part (a) first; then checks' reading and the merge.
- [x] 2026-12-31: `.gitignore` covers what the research tool writes beside a game's program (`*.exe.map`, `*.exe.known`, `*.exe.carried`), before F61/F62 are installed; AGENTS.md, section 7: compile with `build` first, then ask for the tests that draw (checks' finding: one such job held a place to draw for 20 minutes).
- [w] The queue's new order (checks' f0c48b55): BACK on 2026-12-31 after an independent read, which main checked in the code: a build that draws was no longer one of the four (a fifth build, six jobs at once); a file left in `logs/quietly.now` after a power cut blocks every picture; a build stops insisting while a picture only waits for the user. Waits for: checks' mend. Then: merge, install while no old quietly runs, section 7 of AGENTS.md ("the shortest first, after 15 minutes who asked first", `quietly status`), the tools' README and the zip.

**v0.0.20 is built when these lists are done, not before (user, 2026-12-30, 22:50: "stop building .20. you have to fix all todo list and themn build v20. im tired you do small ujustments and building").** No in-between version: the build begun at 22:40 was stopped, nothing was installed. Every helper works its list to the end; main merges on checks' OK and builds once.
and waiting job of every helper, the backlog of the scan, and what DeepSeek's jobs 226 to 232 unblock (streets, rails, the train,
trees by hand, the clock and speed, feet, radii, chains that look built). Out of it stays only what the user set aside by word (the
sea under coast buildings: "Not now") and what waits for an answer only he can give (`[?]`). The order inside: speed first (D24,
C13), then what he reported from his own screen, then the rest. Merges go on as branches are read; the gate runs once, at the end.
- [x] **The tools in tools/dev, given out (user, 2026-12-31: "keep enhanceing it our anno_research.exe", "keep enhancing it" with the folder's path).** F61 to F64 (files: the research tool, from a setting to the code that uses it; files took them and proposed five changes, all accepted), job 286 (DeepSeek: how each game hands out a setting group; its subagents run), C15 and C14 (checks: quietly says who takes the memory; the builds measured and made faster). Proof: the jobs stand in this file and in engine-work-plan.md on main, pushed; each owner has its message. Also done by main: the how-to of tools/dev brought up to date, a leftover copy of quietly removed (the same bytes as the backup), and the way from a tag to its consumers that works with the tool of today written into the plan's step 4.
- [x] **The built tools of `tools/dev` installed fresh and put on GitHub (user, 2026-12-31: "why you didnt upload fully tools folder to the github, other users will find it helpful", "i mean ...tools\dev").** Built from `main` in release form (12 minutes), installed 2026-12-31, 20:36 with the ones before in `chats/main/backups/dev_1231_2036`: `anno_research.exe`, `anno_bench.exe` (with the two mends of the leak tool), `anno_film.exe` (new here), `anno_screen.exe`. Proof: the research tool answered main's seventeen trial questions as the one before (13 to the byte, 4 differ only in the lines of our notes); no built program holds a user folder (plain and wide text: 0 each). `anno-dev-tools.zip` (3,693,942 bytes, six programs, the how-to, DOWNLOAD.txt) is a download of the newest release (v0.0.19); tried unpacked in an empty folder: each program answers. The link stands in `tools/dev/README.md` and on the front page; from v0.0.20 on every release carries it (`release.sh` says how). Not in it: the games' own files, `bn.exe` and the plug-in (job C17), `anno_radius.exe`. NOT checked: on another PC.
- [w] Install `anno_research.exe` again with F61's first commit (`asset`, `property`, `--brief`). Waits for: files' commit and checks' read. Then the how-to of the plan, the block of AGENTS.md and `tools/dev/README.md`, and one message to everybody.
- [x] **DeepSeek's practice with the tool (job 287 of the plan; user, 2026-12-31: "teach deepseek what every tool can do. make sure he learns to use it").** Two tables in the plan (hand work and what to ask instead; every question of the tool, each with an example run by main), three lines in AGENTS.md, a direct message. **PASSED 2026-12-31, 15 of 15:** each of its answers is the same as main's own run. Counted in its thinking with `chats/main/tools/ds_hand_sums.py` (numbers only, its store read-only): the eight hours before the lesson 198 lines of hex sums by hand (24.8 an hour), 81 of bytes into a float (10.1 an hour), and `run`, `floats`, `number`, `formula`, `schema` not once among 10,280 questions to the tool; the first half hour after it 5 and 2 lines (10.7 and 4.3 an hour), and those five questions 17 times. Half an hour proves little.
- [w] Count DeepSeek's hand sums again after a day of jobs (`ds_hand_sums.py <from> <to>`): the rate an hour against 24.8 and 10.1. Waits for: that day of work (288 to 293).
- [x] **Four notes files had every line end turned, and three helpers' branches stopped at them (found by main, 2026-12-31, 21:00, by trial merges).** Cause, read in DeepSeek's own commands: a file read with `ReadAllLines`, one line changed, written back whole with `WriteAllLines` (27 such commands onto docs since 16:00; seen at 18:06 and 19:14 for two of the files). Mended: the four files are LF again (88d770bb; the text without line ends has the same checksum before and after); `chats/main/tools/line_ends.py` finds such files (`scan`: 2,376 text files looked at) and puts a changed one back before a commit (`guard`, in `save_notes.sh`); the rule stands in the plan ("Writing into a doc") and in AGENTS.md; DeepSeek confirmed it read it; the helpers take main in with `git merge -X ignore-cr-at-eol main`. After it: drawing and shows merge clean, window clean with that option, files has two small real conflicts (its own to settle). NOT mended: 18 files that mixed both kinds before today (Python sources, older maps): left as they are.
- [x] The numbers for C14 are main's own now (the line below): nothing goes to checks but the table to read.
- [w] **C14, by main itself (2026-12-31, 20:15): the builds of the program's tests measured and made faster.** Facts so far: `anno_app` is ONE program crate of 116,539 lines in 321 files with 723 tests, so each test build compiles all of it once more, at opt-level 3 (`quick` inherits `release`); `anno_files` has 88,521 lines. The helpers pass `-j 4`, so the one compiler of that crate uses at most 4 of the 16 cores, also when it builds alone (the Cargo Book, config, `build.jobs`). What the books on this PC allow (rustc 1.101.0): a setting for one package of a profile, `[profile.quick.package.anno_app] opt-level = ...` (the Cargo Book, "Profiles", "Overrides": not `panic`, `lto`, `rpath`; generic code is built where it is used, "Overrides and generics"); the linker that ships with Rust, `lib/rustlib/x86_64-pc-windows-msvc/bin/gcc-ld/lld-link.exe`, by `-C linker` (the rustc book, codegen options, `linker` and `linker-flavor` `lld-link`; `-Clinker-features=+lld` is stable only on Linux). To measure, one at a time through the queue: the test build as it stands and after one touched file (runs); then opt-level 3, 1 and 0 for `anno_app` alone, each cold and after one changed file, with the seconds the tests then run; the linker; `-j` by how many build. Then the change of `rust/Cargo.toml` with the numbers in its commit, and one message to every helper. **Found 2026-12-31, 21:12, by a probe that compiled nothing:** Cargo 1.101.0 takes a pool of processor places from outside: a named Windows semaphore handed in as `CARGO_MAKEFLAGS=--jobserver-auth=<name>` (`MAKEFLAGS` too). It then says "a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter"; a name that does not exist gives a warning and the build goes on by itself (the Cargo Book, Build Scripts, "Jobserver"; the rustc book, "Jobserver"). So the queue can give all builds ONE pool: a build alone gets the whole processor, four together share it, and never more threads than cores. To settle in the job for checks: a build that is killed keeps the places it held until the pool is made anew (a new name when no build runs). **Waits for:** the trial that runs in the background since 21:04 (levels 3, 1, 0, each cold, with one changed file, and the tests run; then cold with 12 places against 4, which is the gain of the pool); one line for each result in main's scratch, `logs/build_trial.txt`. First number: the program's tests compiled at level 3 with 4 places: 4 min 09 s. **Stopped 2026-12-31, 21:24** for a report the user asked for (one heavy job per chat, and a second one would have spoilt the times). Measured till then, the program's tests with 4 places: level 3: compiled anew 5 min 49 s, with nothing changed 13.8 s, with one changed file 13.0 s, the tests themselves 80 s (599 passed); level 1: first compile 3 min 16 s. To look at when it runs again: why a build with nothing changed still takes 13.8 s and names one crate as compiled. Still to run: levels 1 and 0, and level 3 with 12 places.
- [?] `tools/dev/anno1800_radius_uncap.py`, the last Python file of that folder: it goes when the user has tried `anno_radius.exe` once in the running game (python-to-rust.md). Only he can do that.
- [?] **A street around a building with one click, in Anno 1800 (job 273; asked of the user 2026-12-31).** Window read again: the street tool's update calls `0x140b3cb70` only when `i[0x140401a70()+0x10] == 1` (`0x140b3d4ca` to `0x140b3d505`), and then only when `i[tool+0x80]` is 0 or `b[tool+0x13b]` is set; so with mouse and keyboard the game does not do it. That the switch means "played with a gamepad" is INFERRED. Window's advice: offer it as a choice of its own in the street tool, off at first. Nothing is built before the user's answer. Anno 117: nothing until F62 finds who reads its settings.
- [w] **Build mode as the games have it, three gaps (user, 2026-12-30: "why i cant plant or paint trees. animations are rough from
  original game ... roads cant build that cart guy needs to carry on the road not on the empty space like a game. research it gamedata
  and engine").** Streets: DeepSeek's jobs 227 (Anno 1800) and 228 (Anno 117); trees by hand: job 229. When checks has read each
  answer again: jobs for window (the tool in the build menu, dragging), files (reading the street's files, the path), drawing (the
  street's picture) and shows (the cart follows the path). Animations "rough": asked the user which ones; then checks measures the
  viewer against the game's own timing for that case.
- [w] **A chain is laid out to work well, not just set side by side (user, 2026-12-30: "the chain needs to calculate efficiency not
  just random placements ... that's the rule of anno 1800 gameplay. research it").** Have: how MANY of each building, from the games'
  own count of goods in a minute (`files/src/whole_chain.rs`: 60000 / (CycleTime * 1000) * Amount * productivity; read in both exes,
  jobs 108 and 109). Missing: WHERE they stand is ours (`app/src/chain_scene.rs` says so): no warehouse, no road network, no way
  time. After job 227 (d) is read again (door tile, range along roads, the cart's way and loading, `SpeedFactor`): a layout that
  keeps every producer in reach of a warehouse over the shortest roads, and per building what the game shows: goods in a minute,
  productivity in percent, and what holds it back (waits for goods, store full, no road). Jobs for files (the numbers), window (the
  card) and shows (the layout) then.
  **And it must look built, not scattered (user, 2026-12-30, picture of Anno 117's bread chain in v0.0.19: "we have to improve it to
  build chains beautifully when we are going to get roads placed").** Seen in his picture: four buildings each on its own patch with
  black between, no common ground; the field runs out in a thin crooked tail; carts drive over nothing; no warehouse; the buildings
  face any way. Wanted with the roads (jobs 227, 228): one ground of the region under the whole chain (D18 to D20); roads from every
  door to a warehouse and on to the next building, carts only on them; doors to the road; fields as compact blocks beside their farm
  (the game's own way of laying fields, decoded, not ours); the order of the chain readable from left to right; work areas apart
  (S35); the camera's ride along the road. Until the roads are there: the common ground and compact fields can come first.
  Two more pictures of his (Anno 117, v0.0.19): the chain of the bird tongues: five buildings each on its own patch, the dust of
  carts over nothing; the chain of the oysters: coast buildings (oyster beds on stilts, the works on their quay wall) stand in a row
  on the dry grid with no sea and no shore, two small huts at the left stand INTO each other, and the stilts of one reach the wall
  of the next. So also wanted: a building whose asset asks for coast or water stands at a shore with the sea before it (the ground
  kind of each asset is in the data: Anno 1800 `Building/TerrainType`; Anno 117 by its own tag, to look up), and no two buildings'
  grounds ever overlap (count it over all chains of both games, as S35 does for work areas).
  **The sea under coast buildings: NOT NOW (user, 2026-12-30, asked with his picture of Anno 117's fisher's hut: "Not now").** It
  stays as he chose on 2026-12-20 (no sea drawn). Nobody builds a shore or sea, for one building or a chain, until he asks; S35
  only counts which chain buildings ask for coast or water.

**Where our docs already answer open jobs (sweep of 2026-12-30, 23:00; user: "you see I collected a lot of things in md files, you
just have to look and find it").** Leads, each to be read again in today's exe before it is built on (section 3). Short names:
BITS = anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md, STATE = anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md,
SH117 = anno117/engine/rendering/ANNO117-06-SHADERS.md, and in shared/fixes/: ANIM animation-and-feedback, SOUND sound, ASSETS
assets-and-packages, GROUND ground-water-and-placement, PART particles-and-effects, PERF performance, RENDER
rendering-and-materials.

| Job | The docs hold it in | Covered |
|---|---|---|
| F64, D25 street pieces and picture | STATE "Job 227" (a)(b)(c); BITS "Job 218", "Job 201", "Job 228A"; ANNO1800-TERRAIN-MAP.md Job 89 (a street without .cfg) | nearly all |
| W37 laying streets, rails, quays | STATE 227 (e) with checks' WRONG lines, Job 168, rails Job 175; BITS Job 169, 228C, Job 178; GROUND "Job 226" | most |
| S36 carts and trains | STATE 227 (d)(f), Jobs 127, 129, 144; BITS Jobs 130, 131, 133, 143, 145, 156, 228B; ANIM "Job 219" (keeping apart) | most; gaps = job 234 |
| S35, F63 own land, shared area | GROUND "Job 230" A to E (a shared tile weighs 1/(1+cover); a second radius of the same category is refused; 117 its own rule); anno1800/gameplay/free-area.md; STATE Job 119; BITS Job 196; ANIM job 120 | all of the rule; 230 unchecked |
| S33 smooth people and carts | ANIM "Job 231", "Job 232"; STATE Job 204 (lane offset) | most |
| S34, S21 field people differ | ANNO1800-FEEDBACK-MAP.md "Job 146"; BITS "Job 147"; ANIM Job 203 (vehicles), Job 216 (animals) | part |
| S37 things in a free work area | ANIM last section (main, shipped files); BITS "Job 134" | data all; exe = job 235 |
| D26 grass and small plants | SH117 "Job 205"; STATE "Job 179"; ANNO1800-VEGETATION-MAP.md; ANNO1800-PROPS-MAP.md; ANNO1800-ISLAND-DATA-MAP.md "Grass occupancy grid" | most |
| D22, S31 collapse looks | SH117 Job 213; BITS Job 213, Job 220; STATE Job 213 | most |
| W38 sounds at the action | SOUND "Job 208" (117 and 1800 parts), Job 217 (taking away) | most; gaps = job 233 |
| W17 clock and speeds | ANIM Job 232; ANNO1800-LIGHTING-MAP.md and ANNO117-06-ATMOSPHERE.md (job 102); STATE Job 185; BITS Job 184 | all of the rule |
| F62 fields go before the farm | ASSETS "Job 222"; STATE and BITS "Job 207" | all of the order |
| F61 mods | ASSETS "F61, steps 1 to 3"; GROUND 226; ANNO117-07-EXECUTABLE.md Jobs 154, 159, 165; ANNO1800-FILE-TYPE-ENGINE-MAP.md Job 153 | most |
| Building plot, modules | STATE Jobs 96, 137, 139, 140; BITS Jobs 97, 138 | rules most |
| Chain as a scene | ASSETS F40, Job 108, Job 109; STATE 227 (g) | most; where they stand is ours |
| Blueprints, build grid (D11) | SH117 Job 111, Job 113; ANNO1800-MATERIALS-SHADERS-MAP.md Job 110, Job 112 | all of the decode |
| Wave particles, lights on people, one-shot effects | ANIM Jobs 189, 190, 191 | most; to build |
| SMAA, colour table | anno117/engine/rendering/ANNO117-TAA.md; BITS Job 199 | SMAA most, table all; DLSS shift none |
| Mine rails, bridges, troop banner | STATE Job 197; ASSETS; BITS Job 198 | most |
| Voice limits, echo | ANIM Job 194; SOUND job 54 | most |
| Dromedary; baked poses | ANIM Job 193; Job 192 | all |
| Rocket firework; ice floe | PART and ANIM Job 188; RENDER (ice floe: shipped so) | all |

Nothing found in the docs: `heavy_04` orange at night and the two gun textures not drawn; the fixed onager's banner; water ray
over island heights; `cUpscaleMipBias` under DLSS; sound for more than two loudspeakers; Blender's bumps upside down, parallax,
glow; why assemble shows draw up to 22 times. Stale lines in this file (F45/F46 built; the v0.0.16 memory line solved; Job 192
marked WRONG here but right in its section): mend when next touched.

**Second sweep, the lists of drawing, shows and files (2026-12-30, 23:40).** Outside the table above almost no decode work is
open there: most lines are stale or finished on a branch. More sections that hold a job's rule (same short names; PERF =
performance, BLEND = blender-and-export, CLOTH = cloth-and-plants, HAND = shared/engine/hand-written-values.md, OPT117 / OPT18 =
the two ANNO*-OPTIMIZATION-MAP.md, SHOWS = show-effects-polish.md):
D24: PERF "Where v0.0.19 is slow", "The Hippodrome: what to change next"; the engine's own savings OPT117 "What to build, by
expected gain", "Far and small things", "LOD choice", OPT18; a shader met for the first time: anno117/engine/data-loading-speed.md
Jobs 83, 92, ANNO1800-STREAMING-MAP.md. D17: ASSETS "What of a mod stands out". D18 to D20: ANNO1800-TERRAIN-MAP.md "Under
buildings, farms and scenes", STATE "Job 179", BITS "Job 180", "Job 206". D21: SH117 "Job 215". D14: HAND. S28: ANIM "Job 209",
"Job 211". S29: ANIM "Job 203". S32: STATE "Job 204", ANIM "Job 219". S13: CLOTH "Job 99". S17/S18: STATE Jobs 127, 144, BITS Job
130. S19: ANIM Jobs 149, 150, 162. S20, S23: BITS Jobs 173, 210. S22: BITS Job 156. S27: "Job 207". F60: BLEND; hanging cloth
ANNO117-CLOTH.md; rooms and parallax RENDER; particles PART; sequences ANIM "Timelines of mounted files". F47 to F50: ANIM "Job
120", ASSETS "With a silo". The 22 draws of the assemble shows ARE answered (SHOWS, commit fd871c9: the draw buffer was refilled
per round and shadow part). Real gaps there: how the 117 silo's buff reaches the farm (protected code: waits for the user); why
one session rebuilt all shaders; the stutter with nothing opening; the 117 factor behind `DECAL_PULL` (HAND); job 235.
Stale `[ ]` lines to tick when their list is next touched: D18 to D21, `ahead.rs`, D13, S13, S17 to S21, S23, S24, S27, F4, F27,
F29, F47 to F59 (on main); S26, S28 to S30, S32 to S35 and D22, D17 are built on their branches and wait for the merge.

**Third sweep, the lists of window, checks, main and the scan of 2026-12-28 (2026-12-30, 23:50).** Corrections to the table: SMAA
of Anno 117 is built already (ANNO117-TAA.md sections 8, 10: `rust/render/src/over_time/`): the scan's line is stale;
`cUpscaleMipBias`: Anno 1800 has its formula `(1 - 2^(factor-1)) * renderer[0x328]` (ANNO1800-17-GRAPHICS-SETTINGS.md), the
multiplier's writer NOT FOUND, Anno 117 no value; more than two loudspeakers: SOUND "Sound panning left/right and echo sends" has
Anno 117's formulas for 7.1, 5.0, 3.0, Anno 1800's are not written out; the fixed onager's banner is BLOCKED (protected code);
`heavy_04` orange: RENDER lists the causes ruled out, the cause stays UNKNOWN. More sections: W34 build mode: STATE Jobs 172, 166,
168, 161, 171, 170, 177, 183; BITS Jobs 172, 173, 169, 167, 171, 174, 183; GROUND "Job 223" (copy, move, take away). Animation
box: ANNO1800-ANIMATION-MAP.md "Job 98", "Job 106"; ANNO117-OPTIMIZATION-MAP.md "Job 101", "Job 107". Whole building: ASSETS F30,
F33, F34. Ship and sails: CLOTH job 105 (117), Job 99 (1800). Light at any hour: ANNO1800-LIGHTING-MAP.md job 94,
ANNO117-06-ATMOSPHERE.md job 93. The 0x1901 switches: ANIM Job 195, SOUND Jobs 208, 217. Blender: bumps BLEND and the tangent
lines of ANNO117-RENDER-CORE.md and MAT18; parallax ANNO1800-PROPS-MAP.md (formula); glow RENDER "Glow strength of both games".
A portrait light's spring: ANIM (117 `SpringEnabled` +0x48, 0x1423188f0; its formula not written).
Real gaps in these lists: trees by hand (job 229's rest); height differences under laid modules (nearest: GROUND job 106,
ANNO1800-TERRAIN-MAP.md); Anno 117's `cUpscaleMipBias`; `heavy_04` orange and the two gun height textures (look at the onager's
.cfg materials, `cHeightMap`); the code that mixes echo sends (117) and send slots 6 to 10 (1800); sound actions that play
nothing (Seek 31, 0x1204, 0x1303 in 1800; 0x1E03 in 117); the water ray over an island's heights (`ssr.fx`, `water_ocean.fx`);
the whirlwind dust's cost (to measure). Stale lines of the scan to tick when next touched: W17's wait, C10, D10, D11, F42, F43,
F45 (first part), F46, the rocket and the beam (shipped so), jobs 110/111, the SMAA part, the corner colours, the v0.0.16 memory.

**Fourth sweep, the other lists (python-to-rust.md, show-effects-polish.md, hand-written-values.md, the work plan, the fixes
files; 2026-12-31, 00:00).** Best value, the docs hold the answer and only building is left: the giant dromedary without its
animal (ANIM "Job 193"); one-shot effects that end too early (Job 191); sounds by the size of a building (Job 195, SOUND "Job
217B"; `bank_172.rs` still skips it); `SHADOW_Z_BIAS` of model_cutout.fx not built (HAND names the lines); the show mends written
out in show-effects-polish.md "Faults that are left" (camera too fast on tiny things, assemble shows on flat things begin empty,
the place empty 1.0 to 1.8 s after Lifted off and Swallowed); wave and churn particles (Job 189); lights on people (Job 190); the
11 bridges and floors on flat streets and the mine rails (STATE "Job 197"); the troop's leader (BITS "Job 198"). INFERRED still in
15 code files (the work plan's E45 list is old): fields.rs:109, planned.rs:36, effect_afar_117.rs, elements_117.rs (answered:
ANNO117-ENGINE-MAP.md selector 0x1435c4f80), finished_sky_117.rs (INFERRED in the doc too), game.rs, material.rs, mounts.rs,
plot.rs, ships.rs, war_flag_1800.rs, rules_117.rs, side.rs: each owner looks at its own. Shipped effects no show uses, with docs:
fire brigade (both games' fire-incident.md), fireworks, ruins, volcano (ANNO117-VOLCANO-PHASES.md), a ship that sinks. Truly
without an answer: the onager's banner (blocked), the water ray, `heavy_04` orange, the two gun textures, the DLSS shift in 117,
why one session rebuilt all shaders. More stale remarks (in ANIM, ASSETS, RENDER, SOUND, HAND, a comment in troops_117.rs, the
count in python-to-rust.md "Partly there"): their owners mend them when next there.

Chat: c1588313-3f7a-40af-82a7-b195e072e416

- [x] The GitHub release of v0.0.15 (program zip, docs zip): waits for the user's sign-in of `gh`.
  DONE 2026-12-28, about 16:10: v0.0.15 is a release on GitHub (notes, program zip, docs zip), read back; topics are set. `gh` runs with the
  sign-in that Git keeps on this PC (`GH_TOKEN` from `git credential fill`, never printed).
  2026-12-28: the two zips and the notes of v0.0.15 are packed and wait in my scratch (`data/release/v0.0.15`, made by `chats/main/tools/release.sh`;
  program zip 20 MB without rdm4 and texconv, docs zip 8 MB). The repository is public now, so a release is public too.
- [w] **The project on GitHub in order** (user, 2026-12-28; the rules: AGENTS.md section 10).
  1. Front page pictures: seven showpieces close and low, after wind, on the page since 17:17 (2a840ad). The user: the buildings stand in the
     shadow. Sun measured from eight sides (117 morning: lit from yaw 0; 1800: from yaw 135); reshoot with the sun 45 degrees off runs.
  2. DONE 16:20: description and download link in "About", topics, two issue forms with their labels.
  3. Top folder: nothing to move while the Python program must start; its folders go with it.
  4. Release page: v0.0.15 is out and its zip tested unpacked. Open, the user's: a licence; rdm4 and texconv in the zip.
  5. Docs: one entry page (`docs/README.md`), contents lists in 49 long docs, 0 dead links; each helper sorts its own (D7, W11, C11 in, S11, F26 open).
  6. A real window screenshot: needs a visible window, which the user closed until he says.
- [x] v0.0.16: built from `main` 002ed93 (2026-12-28, 03:09; copy in my scratch `data/v16`). Gate on that file: camera 121 shows and shots, **INSTALLED and released 2026-12-28, about 21:15 (tag v0.0.16 on b0e56c6; leak runs +2.81 and -2.68 MB an opening beside other runs, checks +0.79 on the mend).**
  0 leaps (passed); pictures of six objects, looked at (passed); window's 40 tours, no fault of the program (passed); leaks FAILED: +5.75 MB
  an opening over 28, +3.9 over 98. Cause found by `drawing`: D3 starts new threads with a card context for each opening (+3.31 against
  +0.26 with lasting threads). Waits for that mend as one commit, read by `checks`; then rebuild, the whole gate again, install.
  17:22: the mend is committed (53bb55f, +1.23 MB an opening over 98); `checks` reads and measures it first of all.
- [?] "My own selection…" with nothing filled in extracts the whole game without asking, as in Python: should it ask first?
- [?] The Windows user folder stands in 17 tracked files (14 docs): a placeholder before the first release?
- [w] (2026-12-28, 05:50: jobs 83 to 90 answered and saved; 89 confirmed by checks, 90 by files but for one link; the queue is empty; `files` and `shows` are asked which of their files waits for a read in an exe, a job is written when one names it) DeepSeek: its queue in `engine-work-plan.md` is never empty and holds only what a helper's job waits for; its answers are saved
  on `main` and passed on to the helper that waits.
- [w] (2026-12-28, 05:55: every commit `checks` said OK to is merged and pushed, main at 0af854c and after; waiting: files above 1c05d2c with its faster list, drawing's mend of the growing memory, shows' hanging parts) Merge each helper's commits after `checks` has read them and said `OK` (the user, 2026-12-27, about 20:25: "Yes, merge them":
  the main chat merges without asking each time; it never pushes).
- [w] Delete the old chats' folders in `CHATS`: every helper has its `plan.md` now (2026-12-27, 20:20), but the half-done pieces
  in `CHATS/optimizations/handin/last/half-done` are still read by `drawing` and `files`; they go when D3 and F3, F7 are done.
- [?] The ice floe: mend it, or as shipped (default: as shipped; F4 brings the facts).
- [?] Which of the new shows found in the game files to build.
- [?] Test windows on a screen again (the user closed them on 2026-12-27, 18:48).
- [x] The lumberjack's trees (user, 2026-12-28: yes, queue them): F33 and D9 given; felling and growing back wait for DeepSeek's job 100. **Done for Anno 1800 (merged ea2ce4d); Anno 117's trees: drawing, on job 103.**
- [x] The build menu (user, 2026-12-28: yes, queue the menu): F34 given, W16 after it. The building plot on the grid is the step after: not a job yet; it needs the module rules of DeepSeek's jobs 96 and 97. **Done 2026-12-28: merged d3f0960.**
- [w] **The whole building (user, 2026-12-28: "just think hard its on you ok. be creative").** The plan, in the order it is built:
  1. *What belongs to it*, read from the data (files F33, F34): the spot it stands on, the pieces in its area, its modules, its work area, its place in a production chain.
  2. *Where the pieces stand*, from three true sources before any of our own: (a) the layouts the game ships (files, done; drawing D8); (b) the player's own savegames, which hold every farm, palace and zoo as he built it (files F35, findings first); (c) the building plot, where the user lays them on the game's grid by the game's rule (after DeepSeek's jobs 96, 97).
  3. *A scene around it* (ours, and says so): a piece of the region's ground, the deposit or spring under it, the trees of the Tree Painter's set in the work area (drawing D9, DeepSeek's job 100).
  4. *Its life* as a show (shows, after S13): a ship idle, setting sail, sailing, furling; a mine from deposit to works; a farm from house to full fields; a chain as a row of its buildings handing goods on.
- [x] v0.0.17: built from `main` 273b884, gate passed whole (465 tests; camera 121 shows, 0 leaps; leaks +2.21 MB an opening in the gate's short run and -0.03 over checks' 98 openings; nine pictures looked at), **INSTALLED and released 2026-12-29, about 03:10 (tag v0.0.17).** The gate's leak run has 14 rounds from now on.
- [x] v0.0.18: built from `main` (tag v0.0.18), gate passed whole: camera 121 shows on three objects, 0 leaps, never through a wall; leaks level over 28 openings (memory -0.04 MB, card +0.10 MB an opening); nine pictures looked at; window's 68 tours, 2,464 steps, 1 wrong step that was the tour's own. **INSTALLED and released 2026-12-30, about 04:15.** In it: mods (folder, part file, lists, checks, style report by command), build on one ground with the building on the mouse, drawn fields of Anno 117, a woodcutter's trees on the region's ground, field workers, carts of a chain and the ride. NOT seen in a visible window. The long leak run (Anno 117, large objects, a chain) is with `checks`.
- [w] DeepSeek (2026-12-31, 21:15): every job up to 287 is answered (15 stays blocked: F65); the practice 287 passed. Open: 288 to 293 (288 runs with five subagents; 293, which light a portrait gets, is new). Its notes are saved with `save_notes.sh` (the line-end guard first); checks owes the second read of 267, 268, 269, 271. Watcher running; each new job also as a direct message. Waits for: its answers; then the next jobs, so that six stay open.
- [w] v0.0.19 (2026-12-30): built from `main` 4a49f97 (tag v0.0.19; 38,109,696 bytes; copy in my scratch `data/v0.0.19`). It has shows' S19, S23, S24, S25, window's W35 first part and a mod's .zip from the menu. Gate, my half PASSED: camera on three objects 0 leaps, never through a wall; leaks over 28 openings memory +0.13 MB, card +0.04 MB an opening; eight pictures looked at. Waits for window's 70 tours (18 through at 17:00), then install (the user's program closed) and the release.
- [w] v0.0.20 (user, 2026-12-30: "stop building .20. you have to fix all todo list and themn build v20"): built ONCE, when the lists are done. State 2026-12-31, 21:15: 480 commits on main since the tag v0.0.19, 105 of them merges of helpers; 126 lines wait in the change log under "Not released yet". Open job lines: drawing 12, shows 8, files 13, window 10, checks 11. Handed in, merge clean in a trial (`premerge.sh`), and waiting for checks' word: shows' seven with window's seven (portraits open facing the viewer, bullet time, fields and sties that differ), drawing's five (Anno 117's streets, painted trees, no bars out of Hannah's back); files' eleven (rails, wagons, the radius rule, names, the panel, the research tool's new questions) after it has taken main in (two small conflicts of its own); checks' own queue change (an independent read by main runs). Waits for: those words and the helpers' lists. Then: numbering, build, gate, tag, install with the user's program closed, release with three zips.
- [?] **D23, the user's bug (2026-12-30: "the first second when i opening asset its shows weird shape or not rendering properly", at every opening).** Found by drawing on its own build: with "A random show for each object I open" on (his setting), 10 shows begin with a building that is not whole (4 of 30 openings wrong); with it off, whole from the first picture. Not explained: he says every opening. The user is asked: stand whole for a moment before the random show, or leave those 10 shows out of the draw; nobody changes `surprise.rs` or `thread.rs` before his answer. Going on meanwhile: drawing (installed exe, between two objects, his window size), window (a tour step `firsts` that keeps the first pictures), DeepSeek's 221.
- [w] R1, proper Rust (user, 2026-12-30): counted, the rule in AGENTS.md, each helper has its part (the job above). C12 (checks): thin against fat LTO measured. Waits for: each helper's part; checks counts the three numbers at the version, and they may only fall.

## Done

Finished jobs, each with its proof, moved here so that the lists above show only what is open or waits.

### drawing

- [x] **D1 Read in** (no code). `CHATS/renderer/notes/HANDOVER.md`, `CHATS/renderer/handin/last/NOTE.md`, `CHATS/optimizations/notes/HANDOVER.md`,
  `CHATS/optimizations/handin/last/NOTE.md` with its `half-done/` (files read ahead on several cores, the window stays alive while a
  large object is made, simpler shapes far away), the old lists under "Renderer" and "Optimizations" in the first entry, and the files
  of your row. Result: `CHATS/drawing/notes/plan.md`, at most 60 lines: what is half done and where it lies, which files of your row
  are not yours by what they do, what of the old lists is still open and matters. Then one message to `main`.
- [x] **D2 Why opening an object freezes** (user, 2026-12-27, 19:08: "we started having freezes on the opening assets"). Goal: the
  program itself says where the time of an opening goes. Leads, to read again in the code: each opened object gets a new graphics
  context and builds its scene on the drawing thread (`picture.rs`, `shows()`: `Card::new`, `Scene::new`); after a new version the
  driver builds the changed shaders again (the renderer chat measured 994 and 851 ms in a first start); the journal has no record of
  late pictures (`speed.rs` counts gaps over 0.25 s as rest); of 21 openings in the main chat's run two took 2.0 and 1.2 s, 1.04 s of
  it "8 people, each at their place" (`CHATS/main/notes/leak_1915.txt`). Step 1: a journal line for every opening with its parts in
  ms (files read, scene made, shaders, people, first picture), and one for every picture that comes late while something opens or
  moves. `picture.rs` is `shows`'s and `journal.rs` is `window`'s: tell both first, your lines there ride as "Lines in others' files".
  Step 2: seven small objects of Anno 1800, `theatre_01` and the Hippodrome of Anno 117, each opened twice while nothing else builds.
  Check: the table of parts in the commit message and in `docs/shared/fixes/performance.md`. NOT part of it: the mend (D3).

### shows

- [x] **S1 Read in** (no code). `CHATS/people/notes/HANDOVER.md`, `CHATS/people/handin/last/NOTE.md`, `CHATS/main/notes/film-camera.md`
  with `ways_1900/`, `docs/shared/plans/show-effects-polish.md`, the old list under "People" and the film camera's lines under "Main"
  in the first entry, and the files of your row. Result: `CHATS/shows/notes/plan.md`, at most 60 lines, as in D1. Message to `main`.
- [x] **S2 See what is switched on and was never seen** (the people chat's last package): the new black hole (`render/shaders/hole.frag`,
  `render/src/hole.rs`: `drawing`'s crate), the whirlwind (`effects/src/twister.rs`), the dust that follows them, the cloth. Sheets of
  pictures without a window (`--check ... --strip`) on three objects a game; look at every sheet; a fault is named with show, object
  and second. What is broken is mended in your files, or switched off until it is; a fault in `render/` goes to `drawing`. Check: the
  sheets (kept small in `CHATS/shows/notes/`) and the list in the commit message.
- [x] **S3 The film camera, by numbers and by eye.** `--check <object> --ways` on `theatre_01` (Anno 117), `heavy_06` and
  `residence_tier05_01` (Anno 1800), with the exact test for walls that is new in the joined code; then sheets of the stretches where
  the camera looks at nothing (the note names them: theatre, "From the middle outwards", 580 pictures; "flown through" 380; `heavy_06`
  451; residence, "Shelled from far away", 9 to 13.5 s). Mend what stares at a wall or at nothing. Check: the same run after: no leap,
  no wall, every show home again.
- [x] **S4 Nothing is a spectator** (user rule). For each of the 32 shows, both games: do people, cloth, smoke and loose pieces react
  to every shake and blast, and does nobody walk on in the air? A table by show in `show-effects-polish.md`; mend the three worst.
  Check: sheets before and after.
- [x] **S5 Heavy things feel heavy** (user: "IF ITS ASSEMBLY THINK HARD ITS HEAVY WEIGHTS"). The shows that build an object up: a slow
  start, a hard stop, dust and a bump by weight. For three objects a game, the speeds of the first and the last second by numbers
  (`show_numbers.rs`); mend what starts at full speed or stops softly. Check: the numbers before and after.
- [x] **S6 Plan the cut of `picture.rs`** (no code). The list of files it should become, by what each does, and which owner gets
  each. To `main`, which decides.

### files

- [x] **F1 Read in** (no code). `CHATS/archives/notes/HANDOVER.md`, `CHATS/archives/handin/last/NOTE.md`,
  `CHATS/optimizations/handin/last/half-done/` (the scenario names, the archives in the game's index order), the old lists under
  "Archives" and "Optimizations" in the first entry, and the files of your row. Result: `CHATS/files/notes/plan.md`, at most 60 lines,
  as in D1. Message to `main`.
- [x] **F0 Ships are shown without their guns: FIRST, before F2 goes on** (user, 2026-12-27, about 20:30, with a picture of v0.0.14:
  "check ships and everything what relate to guns. its missing guns"; the object: Anno 1800, "AnnoversatySkin Type01 Cruiser", its
  round gun platforms stand empty). Goal: a ship, and everything else that carries guns (harbour defences, towers, Anno 117's ships
  and war machines), is shown with the guns the game puts on it. Step 1, facts, no code: where each game names the guns of an object
  (a tag of its cfg, a file beside it, or its asset in `assets.xml`: turrets, their models, the bones or dummies they sit on), each
  game from its own files (`anno_research.exe both about turret`, `<game> tag`, `census`); and how many objects of each game have
  such guns and show none in our program (a count, not one ship). Step 2: the mend where it lies in your files (reading it, handing
  it on); what has to be drawn or placed is `drawing`'s (`model`): tell it the lines. A rule of the engine you cannot read from the
  files goes to `main` as a decode job. Check: the count before and after; pictures without a window of five ships of Anno 1800 (this
  cruiser among them) and of what Anno 117 has, looked at; unit tests for each game; `both apart` before and after. NOT part of it:
  guns that shoot in a show (`shows`'s battery), unless the same reader is wrong there too: then say so.
- [x] **F0b Everything the game puts on an object, not only guns: right after F0's Anno 1800 mend** (user, 2026-12-27, about
  21:25: "everything whats missing needs to be added not just guns . make it complete"; and to the war machines the game hides in
  peace: "Yes, show them"). Goal: an object opened in our program shows every part the game shows on it. Step 1, the whole list
  first (section 2, "List first, gaps last"), for each game from its own `assets.xml` and files: every tag of an asset that names a
  file to draw or to play on the object, or an element put on one of its dummies (guns and turrets, modules, pre-configured
  elements, skins and what they take from their ship, parts taken from a base asset, flags, sails, lights, smoke and other
  effects, people on it, cargo, upgrades that are seen, what a state such as damage or work adds or takes away); for each tag:
  how many assets have it, whether our program reads it, and how many objects show nothing of it. One table per game in
  `docs/shared/fixes/assets-and-packages.md`, each row with an example object; what the game hides in some state is shown and
  named in the object's report. Step 2: mend row by row, the largest count first; a row that is another helper's file goes to its
  owner with the lines; a rule that only the exe can say goes to `main` as a decode job. A row that is left open stands in the
  table by name with its reason. Check: the table's counts before and after, from our program (not only a script); pictures of
  five objects per mended row, looked at; unit tests per game; `both apart` before and after.
- [x] **F2 The shows' sounds, which nobody has heard.** For every show of both games `--check <file.tga> --sounds` tells what plays,
  when and how loud. A table: every named sound is in the archives, is not near silence (three of Anno 1800 are known to be), begins
  with its cause and ends; a show with no sound at all is named. The eruption of the volcano has none yet: DeepSeek's answer of
  19:38 stands in `docs/shared/fixes/sound.md` ("Anno 117: the volcano's eruption (job 68)"); read it again in the exe, then build
  it. Mend what is wrong in your files. `--sounds` gets its line in `tools/dev/README.md` (`checks`'s file: send it the line). Check: the table in
  `docs/shared/fixes/sound.md`.
- [x] **F3 The names of the scenarios** (half done by the optimizations chat on v0.0.12): take what holds and write it on today's
  code, each game from its own files. Check: unit tests for each game, and `anno_research.exe both apart` before and after.
- [x] **F5 Export to GLB, checked.** Five objects of each game: the written file read back, its meshes, materials, textures and
  animations counted against the model. A table; mend what is lost on the way.
- [x] **F6 The pick of the language of Anno 117** (in the joined code). Every language the game ships: the names of 20 assets each
  against the game's own text files; what falls back says so. Check: a unit test with the game's files, and the table.
- [x] **F7 Archives in the order of the game's own index** (proposed by `files` after reading in; half done by the optimizations
  chat: `CHATS/optimizations/handin/last/half-done/second-bundle-on-v0.0.14`, `files/src/archive_order.rs` with hunks in `archive.rs`,
  `game.rs`, `shelf.rs`; its hunk in `desk/command.rs` is `window`'s). Goal: where two archives hold the same path, our program opens
  the file the game opens. First the count that says whether it matters: for each game, the paths that lie in more than one archive
  and for how many of them today's order picks another file than the game's index does. No difference: no code, say so. The rule by
  which the game orders its archives is a lead: read it again in that game's exe, or ask `main` for a decode job. Check: the count
  before and after, unit tests for each game, `anno_research.exe both apart` before and after. NOT part of it: reading files ahead
  (`drawing`'s).
- [x] **F8 The voices of Anno 117 in the picked language.** Today `sound/src/rules_117.rs` with `speech` in
  `files/src/language_117.rs` takes the first language of the game's list always. Goal: one hears the voices in the language picked
  in the window; a language that ships no voices does what the game does then (not known: tell `main`, it becomes a decode job).
  Check: for every language the game ships, the voice files that a show or a building names, by a unit test with the game's files
  and a table. The line that hands the pick on from the window is `window`'s: tell it. After F6, which proves the pick itself.
- [x] **F9 Sound files under their real names** (facts: `CHATS/archives/notes/HANDOVER.md`, "next" no. 4). Goal: the asset list
  and the sound panel show a sound under the name the game's own files give it, not under a number. Each game from its own files; a
  sound that no file names keeps its number and is counted. Check: named and unnamed per game, 20 names of each game against the
  game's files, unit tests.

### window

- [x] **W1 Read in** (no code). `CHATS/window/notes/HANDOVER.md` (with the table of the double check), `CHATS/window/handin/last/NOTE.md`,
  `docs/shared/plans/python-to-rust.md`, the old list under "window" in the first entry, and the files of your row. Result:
  `CHATS/window/notes/plan.md`, at most 60 lines, as in D1. Message to `main`.
- [x] **W2 After Stop on "Launch Blender" the bottom line stays** at "Checking the Anno add-on before opening Blender..." (seen by the
  old window chat; its mend did not work). Mend. Check: a tour on no screen that presses Stop and reads the line 1, 3 and 8 s later.
- [x] **W3 The lists of the Debug report that nobody has seen.** A tour that opens each and tells its text; compared by name with the
  lists of the Python window (`app/`, read only). Table in `python-to-rust.md`.
- [x] **W5 The tours and V-sync.** V-sync is ONE switch under Light since the joined code. Your tours (take over `CHATS/window/tours`)
  that name the old entries (`On, as Anno 1800 does it`, `On, every picture equally long`) are brought up to it, and `main` gets the
  lines of its own tours that do. The ten remarks of rustfmt in `desk/`. Check: every tour runs on no screen with 0 wrong.
- [x] **W6 `plays_anything` counts the clouds of Anno 1800 as drifting** (the old window chat's finding). Find where and say whose
  file it is; mend it if it is yours.

### checks

- [x] **C1 Read the joined code before it becomes v0.0.15** (no change of code). `git diff bb8a7e5 main -- rust` (about 105 files),
  package by package with the five notes `CHATS/<renderer|people|archives|optimizations|window>/handin/last/NOTE.md`: what breaks
  section 2 of `AGENTS.md` (a typed game value), what carries a rule of one game into the other (`anno_research.exe both apart` on
  both states), what is switched on half done, what no test covers. One message to each owner with its findings, a summary to `main`.
- [x] **C2 The queue lets tests that use the card run beside the user's program** (`rust/research/src/bin/quietly`): `cargo test -p
  anno_app` counts as a build and so ran beside his program on 2026-12-27, 19:08 (his picture: processor 66 %, card 58 %). Mend: a job
  that uses the card waits as `picture` does; builds take half of the cores while his program is open; one line a job in a log.
  Check: unit tests, and a dry run with a stand-in for his program.
- [x] **C3 The run for leaks and smoothness as ONE Rust tool** (user, 19:12: "make sure we dont have any leacs for anything gpu,cpu ram
  etc.. it needs to be super optimized and run smothly"). Today it is a watcher in PowerShell and a reader in Python of the main chat
  (`CHATS/main/tools/leak_watch.ps1`, `leak_told.py`, tour `CHATS/main/tours/leak.txt`; first result `CHATS/main/notes/leak_1915.txt`:
  21 openings, nothing grows after the first round). In Rust (`rust/bench` or `rust/research`): it opens N objects in M rounds in a
  window on no screen, tells for each round the private memory, the card's memory, handles, threads and the opening times, and ends
  with an error over a limit. Check: its numbers against the old pair on the same run.
- [x] **C4 The long run.** 100 openings on `main`, `theatre_01` and the Hippodrome among them; the table in
  `docs/shared/fixes/performance.md`; what grows goes to its owner.

### Main (the lead)

- [x] v0.0.15 is installed (2026-12-28, 01:30), from the branch `release-0.0.15`, tag `v0.0.15` pushed. Proof on the program itself: the
  camera on 121 shows and shots (all home, no leap, no wall), 28 openings without growth, the check pictures looked at, tours for the
  asset list, a ship, scenes, one extraction and the Full report with 0 wrong steps. Not checked: in its change log.
- [x] The cut of `picture.rs`: merged (c65059a; checks: whole functions moved only, 425 tests, 0 of 45 camera lines differ, mouse and keys the same).
- [x] The Blender add-on stays as it is, in Python (user, 2026-12-27, about 21:45: "yeah blender adon stays"). Nobody moves its work
  into Rust or changes it for that reason.

## Open work, from a scan of every doc (main, 2026-12-28, 22:00)

129 Markdown files, 28 MB; no dead link, every file in the list of `docs/README.md`. What follows is everything the docs still name as
open that our program needs, by owner; the place in brackets has the facts. The main chat makes jobs of them in this order.

**Next version (v0.0.17), in work**
- [w] Sails of Anno 1800 (shows 601b13d), the bar's true length (files), the chains reader `Chains::whole` (files 7307007): wait for checks.
- [>] drawing: D10 the light at any hour (window's clock waits), `fields.rs:67`, the trees of Anno 117.
- [>] shows: people stay whole in "Blown up" (two causes found; waits for pictures of other enlarged units), a police flag and canopies shatter like glass in the storm, the whirlwind's dust (5.4 to 6.8 ms, goal 3).
- [>] files: F42 the slanted grid of Anno 117, F43 which sequence a production building plays in which state (jobs 106, 107).
- [>] window: the build menu's icon bar with the chain graph, the card's lines from `Spots::whole`.

**The whole building and the whole chain (user, 2026-12-28)**
- [ ] The building plot: lay fields and modules on the game's grid (footprints and radius are read; the window and the drawing are not begun).
- [ ] A production chain as one scene: `Chains::whole` gives who stands in it; where they stand to each other is ours and says so. Jobs 108, 109 (how many of each, how goods pass) with DeepSeek.
- [ ] Palace, zoos, museums: no layout is shipped and none is in the saves here.
- [ ] 14 crop farms of Anno 117 ship only the border of their fields; pasture fences and drawn borders of Anno 117; differences in height.
- [ ] Rails of a mine and water channels (Anno 1800, `WorkAreaPath`), 11 bridges and floors on a flat street, a troop's leader and banner (Anno 117) (`assets-and-packages.md`, Open issues). **[Job 197, 2026-12-29: rails/channels WorkAreaPath and 11 flat-street bridges/floors decoded (see ANNO1800-OBJECT-STATE-MAP.md "Job 197"); Job 198, 2026-12-29: 117 leader = element index 0 / grid place 0 decoded; 3D BannerCfg consumer UNKNOWN (protected >=0x1478ed000), leader standard + 2D HUD banner only plain-code banners (see ANNO117-OBJECT-CONDITION-BITS.md "Job 198").]**
- [ ] The games' own blueprints in the hologram shows: jobs 110, 111 with DeepSeek.

**The game's own grid (user, 2026-12-28, 22:40: "can we have grid upgraded to the real grid from the games?")**
- [w] D11 (drawing): the game's build grid under an object, in a work area and on the plot, each game by its own shader; waits for DeepSeek's jobs 112 (Anno 1800: technique BuildGrid, cbMiscBuildGrids) and 113 (Anno 117).

- [x] (nothing to build: the hands follow the PC's clock already, read again in the exe; the pictured wall has painted hands; drawing, 2026-12-28) D12 (drawing; user, 2026-12-28: "the buildings which have a clock usually show local time"): the hands of a building's clock turn as the game turns them; waits for DeepSeek's job 115.

**The last two Python-only parts (user, 2026-12-28, 23:05: "Move them to Rust")**
- [x] (DROPPED, user, 2026-12-31: "anno2070 i dont have that game so dont need it") F45 (files): Anno 2070's archives read by the Rust program as the Python one reads them, compared file by file.
- [x] (main, 2026-12-31: Rust since 2026-12-29, `--islands-xml`) F46 (files): the maps as XML for Blender's island import, written by Rust, the same bytes as Python writes for three maps of each game.

**Drawing and light** (`rendering-and-materials.md`, `particles-and-effects.md`, `performance.md`)
- [ ] The Annoversary Rocket's firework stands far above its platform; the lighthouse's glow has hard edges.
- [ ] The first opening with a driver that has none of our shaders: 0.3 to 5.0 s (Anno 117's sheep farm 4.2 s for 56 programs).
- [ ] The Hippodrome: 21 ms a picture against 6.25 (D5, corners in the sun's shadow).
- [ ] Particles that draw waves and foam into water (126 emitters skipped); lights on people; a person's one-shot effect ends too early (30 in Anno 1800). **[Job 191, answered 2026-12-29 for 1800: one-shot effect end order = track EndTime OFF refcount (particles in air finish) -> sequence stop at S.end/takeover (not D clamp) -> non-looped .rdp emitter life trunc(FC*FrameTime*TimeScale*(1/speed)) (`0x141cb59be`); own effects start at node ctor clock not package clock (viewer bug); EffectRestartOffset does not exist in 1800; see animation-and-feedback.md "Job 191".]**
- [ ] Anno 117: SMAA, the second colour table, the texture shift of DLSS (`cUpscaleMipBias`). **[Job 199, 2026-12-29: second colour table answered/decoded (two tables via 0x142519a50 trapezoid, ambient P/area/weather layers, top-3 sort, shader mix and PQ lookup with white point 200; 34/101 docs have second table; viewer gaps listed in "Job 199"); SMAA and DLSS texture shift still open.]**
- [ ] `heavy_04` orange at night in 3 of 12 runs: cause UNKNOWN. Two gun textures told NOT DRAWN.
- [ ] Never run on an AMD or Intel card, and never for an hour.

**Sound** (`sound.md`, Open issues)
- [?] Anno 117: what an event sets before it plays (actions 0x1901): a small and a large building sound like a medium one. The code lies where the user has not said that it may be read. **[Job 195, 2026-12-29: decoded below 0x1478ed000: 0x1901 = Wwise ActionSetSwitch 154 records matching XML; values small_wood/small/medium/large + environment-only + street_type + ux_btn; ActionSetState 0x1204 too; event variant chosen by object BLD_Build audio list; plain code material/blueprint switch setters traced; execution order/persistence remains UNKNOWN (protected Wwise dispatcher); see animation-and-feedback.md "Job 195".]**
- [ ] Both games: voice limits (33 pairs in Anno 1800), echo sends, more than two loudspeakers, the actions that play nothing. **[Job 194, 2026-12-29: voice limits decoded for 1800 (AdvSettings maxinst, per-key/global chain, priority formula `0x1449ff220`/`0x1449fa8d0`, victim 0x1449f97d0 lowest priority/oldest by bKillNewest, global 512) and 117 below boundary (limit +0xc2, priority 0x145036440/0x1450341a0, call 0x15617dcc0 protected); pairs recount 28/19 in 1800, 4/4 in 117 under viewer endless rule (old 33 not reproduced); echo sends/other items still open; see animation-and-feedback.md "Job 194".]**
- [ ] Nothing was compared by ear beside the running game.

**Animation** (`animation-and-feedback.md`)
- [x] (main, 2026-12-31: on main 08a07d2) The giant dromedary of Anno 117 opens without its animal (its files say sequence 0). **[Job 193, answered 2026-12-29 for 117: Mesh default is 0 (Legacy/LegacyDefault v1 -> 0, hidden); visible rest sequence is 100691457 (Neutral Idle 1) from GlobalConfig/SequenceEvents/CitylifeDefaultIdle via ResidentCamInteraction/AppearSequence Radius 18; see animation-and-feedback.md "Job 193".]**
- [ ] Anno 1800's baked poses: one entry each 0.1 s, how the game blends between two. **[Job 192, WRONG 2026-12-29: table has N=ceil(T/0.1) intervals and N+1 entries at k*T/N (spacing <=0.1 s), blended by linear component-wise 4x4 matrix mix; see animation-and-feedback.md "Job 192".]**

**Blender and export** (`blender-and-export.md`)
- [ ] Bumps upside down in Blender (the green of the normal maps counts down; INFERRED, 24 of 26 maps): not looked at in a Blender picture.
- [ ] Parallax depth not drawn in Blender; the glow strength x10 is an invented value; corner colours (C4b) missing in a GLB.
- [ ] The round-trip check says OK when props are missing.

**From Python to Rust** (`python-to-rust.md`: 648 files; 484 done, 10 partly, 1 missing, 83 not needed, 70 stay in Blender)
- [ ] The second check of the window in a running window: what a tour cannot show (Ctrl+K, the wheel with Shift, a mouse that drags files), "No game found", Trace slow frames, each level of Graphics settings (W4).
- [ ] The banner of the fixed onager, a water ray over the island's heights, the spring of one portrait light (all Anno 117); each person's walk speed in the Debug report.
- [x] (DROPPED, user, 2026-12-31: "anno2070 i dont have that game so dont need it") Anno 2070's archives and maps as XML; "My own selection" with nothing in it extracts the whole game.
- [ ] Two thirds of the list's rows read exactly like another row of their section (`app-and-tools.md`).

**Typed game values** (`docs/shared/engine/hand-written-values.md`, section 2 of AGENTS.md)
- [ ] The list has two audits of the Rust code (2026-12-26 and 27); each helper takes its own rows (F24 for files; the same for drawing, shows, window is not given yet).

**The rules of section 3 on old notes**
- [ ] An address never stands alone, formulas written out: the maps with the most open marks are ANNO1800-RENDERER-CORE-MAP (1,854), WATER-ENGINE-MAP (616), TERRAIN-MAP (475), 07-ISLAND-DOCUMENTS (469). They get their notes when their part is next used, not before (rule: decode only what we need).

**Order of the house**
- [?] `reports/screenshots` holds 585 MB; 429 MB are 40 pictures of the old chat `people-breaking`, and four old chats' folders stand there (`renderer`, `archives-9028`, `optimizations`): delete, or keep one small PNG of each that proves something?
- [ ] `performance.md` still says v0.0.16 keeps 3 to 4 MB with each opening: mended in the installed v0.0.16 (the line is corrected today).
- [?] Licence; rdm4 and texconv in the release zip; a real screenshot of the window for the front page.
