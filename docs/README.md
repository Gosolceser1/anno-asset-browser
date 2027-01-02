# Anno Asset Browser documentation

- **Start here** · [Download the browser](../README.md) · [Choose a game](shared/manual.md#get-it-and-start) · [Find an asset](shared/manual.md#find-something)
- **Inspect an asset** · [Explore its parts](shared/manual.md#inspect-individual-parts) · [Open a mod](shared/manual.md#mods-and-external-files) · [Export files](shared/manual.md#extract-convert-export)
- **Get help** · [Troubleshooting](shared/manual.md#if-something-goes-wrong) · [Keyboard shortcuts](shared/manual.md#keyboard) · [Release notes](../rust/app/CHANGELOG.md)
- **Develop and verify** · [Build from source](../tools/dev/README.md#build-the-browser) · [Test coverage and gaps](#what-works-and-what-still-needs-checking) · [Every file](#every-file)

## What works and what still needs checking

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.
The installed viewer is v0.0.20. This table includes work checked in
source and in test builds. A reader can be verified while the feature
that consumes its output is still missing.

| Topic | Evidence in this project | Still open |
|---|---|---|
| [Shows](shared/plans/show-effects-polish.md#starting-and-replaying-shows) | Starting, replaying and switching shots preserved a steady approach on two controls. | Additional models, manual camera moves and combined effects. |
| [Lighting and grid](shared/fixes/app-and-tools.md#lighting-profiles-and-ground-grid) | The clock, studio controls, profiles and grid shortcuts were checked across both games. | Windows display scaling and the last shadow region at High quality in Anno 117. |
| [Mouse selection](shared/fixes/app-and-tools.md#selecting-a-row-while-the-preview-loads) | A click on Wet Mud selects its 21 files. A deliberate three-row drag selects 71. | Mixed mouse buttons and capture loss in the 3D view. |
| [Portrait parts](shared/fixes/app-and-tools.md#portrait-parts-in-the-rust-viewer) | Ben Baalion separates into eight pieces. The Anno 1800 advisor control separates into 15. | Other portraits and nonbuilding props need individual checks. |
| [Noria water wheel](anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md#noria-visibility-before-particle-rendering) | The Anno 117 preview lets you choose wheel movement and channel position independently. | Automatic placement and the full water simulation. |
| [Celtic Cavalry](anno117/engine/resources/ANNO117-05-CONFIG.md#anno-117-celtic-cavalry-ornament-and-the-riders-untextured-material) | The mod assigns a plain white material to the rider. A local patch can reference the installed textures. | In-game testing of the patch and compatibility with other mods. |
| [Anno 1800 production](shared/fixes/ground-water-and-placement.md#dry-ground-and-road-access) | Toys reached storage by road for 15 of 15 producers in the diagram and 14 of 14 on dry ground. The dry preview omitted the Sand Mine. | Shore sites, queues, stock and individual direct deliveries. One warehouse circle cannot answer those questions. |
| [Islands and streets](shared/fixes/ground-water-and-placement.md#what-each-placement-check-can-establish) | [Two Toys island tests](shared/fixes/ground-water-and-placement.md#toys-on-two-new-world-islands) and [plant clearance](shared/fixes/ground-water-and-placement.md#plants-crossing-streets-and-tracks) are recorded separately. | Rotated shore and cliff sites, entrances, special slots and remaining vegetation intersections. |
| [Anno 117 farms](anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md#which-chains-omit-fields) | The menu survey identifies which chains omit fields. | Resolve the missing field owners and verify visible plots. |
| Graphics in [1800](anno1800/engine/runtime/ANNO1800-17-GRAPHICS-SETTINGS.md#feedback-quality-and-unit-counts) and [117](anno117/engine/runtime/ANNO117-ENGINE-SETTINGS.md#crowds-in-anno-117) | The settings survey covers both menus. Changing only the crowd level now refreshes the preview in the test build. | Actor selection, [117 distance profile selection](anno117/engine/runtime/ANNO117-ENGINE-SETTINGS.md#view-distance-in-anno-117), inactive controls and final rendering. |
| [Hospital airship](shared/fixes/rendering-and-materials.md#a-black-model-in-a-lit-scene) | Matched before and after views show the hull receiving light. | Driver warnings and other actors need separate checks. |
| [Sound and speech](shared/fixes/sound.md#anno-1800-portrait-speech-and-aarhant) | Aarhant has 255 recordings per checked language and 254 subtitle links. | One unverified text link, expression timing, device playback and the separate [object mix](shared/fixes/sound.md#object-sounds-of-anno-1800). |
| [Anno 117 mods](anno117/engine/resources/ANNO117-05-CONFIG.md#anno-117-cfg-patch-target-parser-failure-and-selector-results) | The corrected reader reaches the requested changes on the Egyptian decal and two Mausoleum files. [Shared reports](shared/manual.md#tools-and-messages) hide local source labels on either side of a comparison. | Wider mod compatibility, load order, relative paths and text inside mod files. |

Follow the [team queue](shared/plans/work-lists.md#current-checks-and-open-work-january-2) for reviews and release checks,
the [engine plan](shared/plans/engine-work-plan.md) for research questions and the
[migration table](shared/plans/python-to-rust.md) for remaining GUI comparisons.
Project instructions are in [AGENTS.md](../AGENTS.md) and [shared rules](#rules-sharedrules).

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
| [`AGENT_PRINCIPLES.md`](shared/rules/AGENT_PRINCIPLES.md) | Working rules for this folder and the general principles |
| [`PYTHON_AGENT_CLEAN_CODE_STANDARD.md`](shared/rules/PYTHON_AGENT_CLEAN_CODE_STANDARD.md) | Code standard for the Python that stays (the Blender add-on); new code is Rust |
| [`RULES.md`](shared/rules/RULES.md) | How a claim about the game exes is proven and quoted |

## Plans (`shared/plans/`)

| File | Holds |
|---|---|
| [`engine-work-plan.md`](shared/plans/engine-work-plan.md) | Research queue for the Codex file owners, evidence format (E), engine managers (M1 to M10) and decode plan (A to D) |
| [`mail.md`](shared/plans/mail.md) | Historical handoffs. The active team uses direct messages and records decisions in `work-lists.md`. |
| [`work-lists.md`](shared/plans/work-lists.md) | What each chat works on, what comes next, and how it is proven |
| [`python-to-rust.md`](shared/plans/python-to-rust.md) | Every Python file: done in Rust, partly, missing, not needed, or for Blender |
| [`rust/app/CHANGELOG.md`](../rust/app/CHANGELOG.md) (not in `docs/`) | Change log of the Rust program in `tools\bin`: per version what was added, changed, fixed, and how it was checked |
| [`showcase-video.md`](shared/plans/showcase-video.md) | Shot list of the Discord video of the exploded view |
| [`show-effects-polish.md`](shared/plans/show-effects-polish.md) | What to polish in the effects of the Show menu, and who does it |
| [`cut-of-picture.md`](shared/plans/cut-of-picture.md) | DONE 2026-12-28, kept as the record: how `rust/app/src/picture.rs` was cut into 12 files without changing what it does: the owner of each part and the order |

## Fixes and open issues, by topic (`shared/fixes/`)

| File | Holds |
|---|---|
| [`animation-and-feedback.md`](shared/fixes/animation-and-feedback.md) | Clips, sequences, skinning, bone links, feedback actors |
| [`app-and-tools.md`](shared/fixes/app-and-tools.md) | Asset list, search, viewer controls, scenes, logs, launchers, tests, refactoring |
| [`assets-and-packages.md`](shared/fixes/assets-and-packages.md) | Archive reading, file resolving, package building, states and variants, disk writes |
| [`blender-and-export.md`](shared/fixes/blender-and-export.md) | Blender add-on, round trips, GLB export, static renders |
| [`cloth-and-plants.md`](shared/fixes/cloth-and-plants.md) | Cloth, wind, plants and grass |
| [`ground-water-and-placement.md`](shared/fixes/ground-water-and-placement.md) | Terrain height, ground sheets, water, placement |
| [`particles-and-effects.md`](shared/fixes/particles-and-effects.md) | Fire, smoke, spray and other particles |
| [`performance.md`](shared/fixes/performance.md) | Load time, memory, caches, frame time |
| [`rendering-and-materials.md`](shared/fixes/rendering-and-materials.md) | Shaders, materials, textures, lighting, shadows, post effects |
| [`sound.md`](shared/fixes/sound.md) | Object, sequence and feedback sounds |

## Engine and game data, both games (`shared/engine/`)

| File | Holds |
|---|---|
| [`engine-managers.tsv`](shared/engine/engine-managers.tsv) | Every engine manager with address, evidence, status and next step |
| [`engine-readers.md`](shared/engine/engine-readers.md) | How values are read from the exes and shipped files at run time |
| [`feedback-actors-timing.md`](shared/engine/feedback-actors-timing.md) | Feedback actors: timing, movement, placement |
| [`game-data-scan.md`](shared/engine/game-data-scan.md) | Counts and rules measured over all shipped files |
| [`hand-written-values.md`](shared/engine/hand-written-values.md) | Typed values still in the code, and where each should come from |
| [`shaders-117-1800.md`](shared/engine/shaders-117-1800.md) | Shader IDs, effects and render passes of each game |
| [`blender-addon-unified.md`](shared/engine/blender-addon-unified.md) | The Blender add-on for both games |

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
| `ANNO<game>-PROPERTIES.tsv` | Every gameplay property of the game's `properties.xml` with the functions of the exe that take its name: tag, text, place, function, register, field, reader (an index written by a tool on 2026-12-28; a lead, read the code again before you cite it) |
| `REGISTER.tsv` | Every place in the game's program that our notes explain, one line an address: what the code does, what we use it for, what finds it again, whether it is confirmed and signed for that place, and what its note still lacks. Made by `anno_research <game> register`, never by hand |
| `ANNO<game>-SETTINGS.tsv` | Every setting of the game's settings files, one line a tag: what the game's own description says, how many assets use it, and which files of ours name it (12,056 tags of Anno 1800, 15,299 of Anno 117; written by `anno_research <game> settings` on 2026-12-31; an index, not a decode) |

- From a name to its code: search the word, then go to the function in Binary Ninja (key G, paste the address).
- From an unknown function to its meaning: search its address, `sub_143212c80` as `0x143212c80`, in all five files.
- Written by `tools/dev/anno_research.exe <game> names <folder>` in a second; run it again after a game update. Left
  out: numbers and texts of one or two letters, and names that only code reaches in another way than `lea` or a table.

## Engine maps

Brought here from IslandEditor-Old on 2026-12-25 and kept from now on in this folder only. Search them before you decode something: `grep -rn "<name or address>" docs/anno1800/engine docs/anno117/engine`. Some are larger than 1 MB, so search, do not read them whole. Lines marked as taken from old docs are leads until they are proven (`AGENTS.md` 3). Paths in them that start with `tools/`, `work/`, `research/` or `src/` mean the old project's folders, and so does a `docs/...` path that is not here (`IslandEditor-Old/Old docs/`). That is where a finding came from, not what to use: work only with `tools/Anno1800.exe` and `tools/Anno117.exe` of this project (`AGENTS.md` 7). The Anno 117 maps were made from an older build and say so at the top.

**The whole run in one list (2026-12-27):** each of the two engine maps begins with "The whole run, from start to finished picture": program start, archives, game data, window, engine, main loop with its jobs, session loading, one frame, shutdown; every row with function address, call address and the document that tells more (`anno117/engine/ANNO117-ENGINE-MAP.md`, 87 rows; `anno1800/engine/ANNO1800-ENGINE-MAP.md`, 81 rows). Start there before you search.

| Folder | Holds |
|---|---|
| [`anno1800/engine/ANNO1800-ENGINE-MAP.md`](anno1800/engine/ANNO1800-ENGINE-MAP.md) | Start for Anno 1800: systems, managers and how they hang together |
| `anno1800/engine/managers/` | Texture manager; `ANNO1800-OPTIMIZATION-MAP.md`: every system that makes the engine fast, beside our Rust program, and the notes of the developers (section 5) |
| `anno1800/engine/rendering/` | Animation, camera, decals, frame passes, lighting, materials and shaders, ocean addresses, post effects, props, renderer core, shadows, terrain, vegetation, water |
| `anno1800/engine/resources/` | Archives and FileDB, file types, models, meshes and skeletons (04), object configs, interface files, archive scan, reader inventory, sound, streaming, textures (05) |
| `anno1800/engine/runtime/` | AI, asset lists, diagnostics, engine settings, graphics settings (17), gameplay, input, jobs, load sequence, object state, Python scripting, render command queue, window |
| `anno1800/engine/world/` | Feedback, island data, island documents (07), sessions |
| [`anno117/engine/ANNO117-ENGINE-MAP.md`](anno117/engine/ANNO117-ENGINE-MAP.md) | Start for Anno 117 |
| `anno117/engine/managers/` | Every manager name in the exe; `ANNO117-OPTIMIZATION-MAP.md`: every system that makes the engine fast, beside our Rust program, the notes of the developers (section 7, full lists in `reports/developer-notes/`), and how older addresses move to the installed exe |
| `anno117/engine/rendering/` | Cloth, effect binding, ocean, sky cube, TAA (SMAA T2x); older: shaders (06), atmosphere (06), splat order (22), render core |
| `anno117/engine/resources/` | File types, model and texture resolvers; older: container (01), index (02), formats (03), config (05), prop descriptor (13), archive descriptors |
| `anno117/engine/runtime/` | Engine settings, object transformers (COLOR_TRANSFORM); older: the exe (07) |
| `anno117/engine/world/` | Older: islands (04), game data (12), Bezier paths |
| [`shared/engine/DECODED-FINDINGS.md`](shared/engine/DECODED-FINDINGS.md) | One row for each fact found in the old documents of both games |

### What carried over from IslandEditor

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.
The comparison covered 812 Markdown files in the four requested folders.
It used file names, headings and matching lines to find leads. A missing
text match can mean that a section moved or was rewritten. A matching
line does not validate an address or a game rule.

| Original folder | Files | Where to find the useful parts now |
|---|---:|---|
| `anno1800` | 44 | [1800 engine map](anno1800/engine/ANNO1800-ENGINE-MAP.md) and [black model diagnosis](shared/fixes/rendering-and-materials.md#a-black-model-in-a-lit-scene) |
| `anno117` | 10 | [117 engine map](anno117/engine/ANNO117-ENGINE-MAP.md), [model resolution](anno117/engine/resources/ANNO117-MODEL-RESOLVER.md) and [texture resolution](anno117/engine/resources/ANNO117-TEXTURE-RESOLVER.md). Check the installed build before using old locations. |
| `shared` | 3 | [Cross-game findings](shared/engine/DECODED-FINDINGS.md) and the resource history check in the black model diagnosis. The old viewer audits describe another implementation. |
| `Old docs` | 755 | [Placement controls](shared/fixes/ground-water-and-placement.md#what-each-placement-check-can-establish) and [the Egyptian decal test](anno117/engine/resources/ANNO117-05-CONFIG.md#anno-117-cfg-patch-target-parser-failure-and-selector-results). The archive includes superseded reports and earlier copies. |

## One game only

| File | Holds |
|---|---|
| [`anno1800/engine/data-loading-speed.md`](anno1800/engine/data-loading-speed.md) | How the Anno 1800 engine makes its data fast, its quality settings and limits |
| [`anno1800/engine/fire-incident.md`](anno1800/engine/fire-incident.md) | How a burning house is shown in Anno 1800: places, effects, growth |
| [`anno1800/gameplay/free-area.md`](anno1800/gameplay/free-area.md) | Free-area productivity (lumberjacks, hunters, tree planters) |
| [`anno117/engine/arrow-flight.md`](anno117/engine/arrow-flight.md) | How an arrow flies in Anno 117: speed, angle, curve, the archer's shot |
| [`anno117/engine/data-loading-speed.md`](anno117/engine/data-loading-speed.md) | How the Anno 117 engine makes its data fast, its quality settings and limits |
| [`anno117/engine/fire-incident.md`](anno117/engine/fire-incident.md) | How a burning house is shown in Anno 117: places, effects, growth |
| [`anno117/engine/runtime/ANNO117-SHIP-MODULES.md`](anno117/engine/runtime/ANNO117-SHIP-MODULES.md) | How Anno 117 sets up a ship's 8 module slots and its first modules (E45 `ships.rs`) |

## Audits (`shared/audits/`)

| File | Holds |
|---|---|
| [`architecture-audit.md`](shared/audits/architecture-audit.md) | `app/` structure, dependency graph and refactoring order of the Python app (2026-12-07 and 2026-12-20); sizes have grown since. Useful for what depends on what while it moves to Rust |

## Old names

`docs/bug-hunt-plan.md` was split on 2026-12-22 into the files under `shared/fixes/`, plus `shared/plans/engine-work-plan.md`, `shared/engine/engine-readers.md`, `shared/engine/hand-written-values.md` and the two `data-loading-speed.md` files. `docs/anno1800-free-area.md` is now `anno1800/gameplay/free-area.md`. Every other file kept its name and moved into a folder above. Taken out on 2026-12-25 as outdated: `shared/archive/` (two old work plans, two old test lists) and `shared/audits/root-audit.md`; see `shared/fixes/app-and-tools.md`, "What was taken out".

## Every file

This index, 132 other Markdown documents, nine tab-separated tables and seven
front-page pictures. Line counts help with searching long documents.

### Tables for lookup

| Scope | Files |
|---|---|
| Anno 1800 | [Properties](anno1800/engine/names/ANNO1800-PROPERTIES.tsv) · [Settings](anno1800/engine/names/ANNO1800-SETTINGS.tsv) · [Fields](anno1800/engine/names/FIELDS.tsv) · [Register](anno1800/engine/names/REGISTER.tsv) |
| Anno 117 | [Properties](anno117/engine/names/ANNO117-PROPERTIES.tsv) · [Settings](anno117/engine/names/ANNO117-SETTINGS.tsv) · [Fields](anno117/engine/names/FIELDS.tsv) · [Register](anno117/engine/names/REGISTER.tsv) |
| Both | [Engine managers](shared/engine/engine-managers.tsv) |

### Front-page pictures

- [Colosseum](pictures/hero-colosseum-whirlwind.jpg)
- [Baths](pictures/baths.jpg) · [Clipper](pictures/clipper.jpg) · [Iron Tower](pictures/iron-tower.jpg)
- [Lighthouse](pictures/lighthouse.jpg) · [Palace](pictures/palace.jpg) · [Skyscraper](pictures/skyscraper.jpg)

### `anno117/engine/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-ENGINE-MAP.md`](anno117/engine/ANNO117-ENGINE-MAP.md) | ANNO 117 — engine architecture and reconstruction map | 1,614 |
| [`arrow-flight.md`](anno117/engine/arrow-flight.md) | Anno 117: how an arrow flies | 133 |
| [`data-loading-speed.md`](anno117/engine/data-loading-speed.md) | Anno 117: how the engine makes its data fast | 2,229 |
| [`fire-incident.md`](anno117/engine/fire-incident.md) | Anno 117: how a fire incident is shown | 31 |

### `anno117/engine/managers/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-MANAGER-MAP.md`](anno117/engine/managers/ANNO117-MANAGER-MAP.md) | ANNO 117 — manager corpus and recovery plan (Anno117.exe) | 553 |
| [`ANNO117-OPTIMIZATION-MAP.md`](anno117/engine/managers/ANNO117-OPTIMIZATION-MAP.md) | Anno 117: optimization map (what makes the engine fast) | 2,131 |

### `anno117/engine/names/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-NAMES-CLASSES.md`](anno117/engine/names/ANNO117-NAMES-CLASSES.md) | ANNO 117: names in the exe, classes | 125 |
| [`ANNO117-NAMES-FILES.md`](anno117/engine/names/ANNO117-NAMES-FILES.md) | ANNO 117: names in the exe, files | 1,775 |
| [`ANNO117-NAMES-FUNCTIONS.md`](anno117/engine/names/ANNO117-NAMES-FUNCTIONS.md) | ANNO 117: names in the exe, functions | 4,485 |
| [`ANNO117-NAMES-MESSAGES.md`](anno117/engine/names/ANNO117-NAMES-MESSAGES.md) | ANNO 117: names in the exe, messages | 12,176 |
| [`ANNO117-NAMES-WORDS.md`](anno117/engine/names/ANNO117-NAMES-WORDS.md) | ANNO 117: names in the exe, words | 53,542 |

### `anno117/engine/rendering/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-06-ATMOSPHERE.md`](anno117/engine/rendering/ANNO117-06-ATMOSPHERE.md) | Anno 117 — physical atmosphere, sky and aerial perspective | 1,287 |
| [`ANNO117-06-SHADERS.md`](anno117/engine/rendering/ANNO117-06-SHADERS.md) | Anno 117 — shaders: what ships, how it is stored, what is recoverable | 2,753 |
| [`ANNO117-22-SPLAT-ORDER.md`](anno117/engine/rendering/ANNO117-22-SPLAT-ORDER.md) | Anno 117 exe — splat order, material-set default, header gate | 108 |
| [`ANNO117-ANIMATION-MAP.md`](anno117/engine/rendering/ANNO117-ANIMATION-MAP.md) | ENGINE-117-ANIMATION-MAP — Anno 117 animation config, transforms and clocks | 146 |
| [`ANNO117-CLOTH.md`](anno117/engine/rendering/ANNO117-CLOTH.md) | ANNO 117 — cloth (Anno117.exe + the 117 archive) | 321 |
| [`ANNO117-EFFECT-BINDING.md`](anno117/engine/rendering/ANNO117-EFFECT-BINDING.md) | Anno 117 - effect binding (.fxo root signatures, bindings, DXIL) | 556 |
| [`ANNO117-LAVA-RIVER-SHADING.md`](anno117/engine/rendering/ANNO117-LAVA-RIVER-SHADING.md) | Anno 117 — lava river PbrLighting (E16) | 73 |
| [`ANNO117-OCEAN.md`](anno117/engine/rendering/ANNO117-OCEAN.md) | Anno 117 ocean engine map | 718 |
| [`ANNO117-PLANT-WIND-DISTANCE.md`](anno117/engine/rendering/ANNO117-PLANT-WIND-DISTANCE.md) | Anno 117 — plant wind distance fade (E7) | 33 |
| [`ANNO117-RAYTRACE.md`](anno117/engine/rendering/ANNO117-RAYTRACE.md) | Anno 117 - ray tracing (MT_RAYTRACE and the ray-traced passes of MT_LIGHT) | 1,182 |
| [`ANNO117-RENDER-CORE.md`](anno117/engine/rendering/ANNO117-RENDER-CORE.md) | ENGINE-117-RENDER-CORE — the Anno 117 render frame, pass registry, culling, streaming and submission | 2,734 |
| [`ANNO117-SKY-CUBE.md`](anno117/engine/rendering/ANNO117-SKY-CUBE.md) | ANNO 117 — sky and reflection generation (Anno117.exe + the 117 archive) | 1,201 |
| [`ANNO117-TAA.md`](anno117/engine/rendering/ANNO117-TAA.md) | Anno 117 — TAA (Anti-Aliasing level 0: deferred shading + SMAA T2x temporal AA) | 508 |

### `anno117/engine/resources/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-01-CONTAINER.md`](anno117/engine/resources/ANNO117-01-CONTAINER.md) | Anno 117 — the RDA container, all 42 archives | 1,198 |
| [`ANNO117-02-INDEX.md`](anno117/engine/resources/ANNO117-02-INDEX.md) | Anno 117 — `maindata\file_h.db`, in full | 844 |
| [`ANNO117-03-FORMATS.md`](anno117/engine/resources/ANNO117-03-FORMATS.md) | Anno 117 — the shipped file formats | 445 |
| [`ANNO117-05-CONFIG.md`](anno117/engine/resources/ANNO117-05-CONFIG.md) | Anno 117 — the configuration tree | 1,298 |
| [`ANNO117-13-PROP-DESCRIPTOR.md`](anno117/engine/resources/ANNO117-13-PROP-DESCRIPTOR.md) | Anno 117 — the `.cfg` prop descriptor, field by field against Anno 1800 | 767 |
| [`ANNO117-FILE-TYPE-ENGINE-MAP.md`](anno117/engine/resources/ANNO117-FILE-TYPE-ENGINE-MAP.md) | ANNO 117 — file type → engine-code map (Anno117.exe) | 129 |
| [`ANNO117-MODEL-RESOLVER.md`](anno117/engine/resources/ANNO117-MODEL-RESOLVER.md) | ANNO 117 — model resolver (Anno117.exe) | 459 |
| [`ANNO117-RDA-DESCRIPTOR-CHAIN.md`](anno117/engine/resources/ANNO117-RDA-DESCRIPTOR-CHAIN.md) | Anno 117 — the `.rda` 32-byte descriptor chain, validated on all 42 archives | 484 |
| [`ANNO117-TEXTURE-RESOLVER.md`](anno117/engine/resources/ANNO117-TEXTURE-RESOLVER.md) | ANNO 117 — texture resolver (Anno117.exe) | 548 |

### `anno117/engine/runtime/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-07-EXECUTABLE.md`](anno117/engine/runtime/ANNO117-07-EXECUTABLE.md) | Anno 117 — the executable | 1,910 |
| [`ANNO117-COLOR-TRANSFORM.md`](anno117/engine/runtime/ANNO117-COLOR-TRANSFORM.md) | Anno 117 — COLOR_TRANSFORM (E41, answered) | 51 |
| [`ANNO117-COMPOSITE-UNIT-ACTOR.md`](anno117/engine/runtime/ANNO117-COMPOSITE-UNIT-ACTOR.md) | Anno 117 — CompositeUnitActor: how the soldiers of a troop stand (job 78, 2026-12-27, installed exe raw `code` + shipped files) | 27 |
| [`ANNO117-CREW-MODEL-CHOICE.md`](anno117/engine/runtime/ANNO117-CREW-MODEL-CHOICE.md) | Anno 117 — crew member's `Models` and `RelativeWeight` (E19, answered 2026-12-26) | 102 |
| [`ANNO117-ENGINE-SETTINGS.md`](anno117/engine/runtime/ANNO117-ENGINE-SETTINGS.md) | ANNO 117 — engine settings and quality appliers (Anno117.exe + the 117 archive) | 1,148 |
| [`ANNO117-OBJECT-CONDITION-BITS.md`](anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md) | Anno 117 — object render-condition bits (E1, in progress) | 8,550 |
| [`ANNO117-SHIP-MODULES.md`](anno117/engine/runtime/ANNO117-SHIP-MODULES.md) | Anno 117 — how a ship's module slots and first modules are set up (E45 `ships.rs`) | 107 |
| [`ANNO117-VOLCANO-PHASES.md`](anno117/engine/runtime/ANNO117-VOLCANO-PHASES.md) | Anno 117 — volcano phase effects (E17) | 106 |

### `anno117/engine/world/`

| File | Title | Lines |
|---|---|---|
| [`ANNO117-04-ISLANDS.md`](anno117/engine/world/ANNO117-04-ISLANDS.md) | Anno 117 — the island family | 594 |
| [`ANNO117-12-GAMEDATA.md`](anno117/engine/world/ANNO117-12-GAMEDATA.md) | Anno 117 — `gamedata.data`: the session-document schema | 739 |
| [`ANNO117-BEZIERPATH.md`](anno117/engine/world/ANNO117-BEZIERPATH.md) | BezierPath — Anno 117, decompiled | 573 |
| [`ANNO117-MAP-SEED.md`](anno117/engine/world/ANNO117-MAP-SEED.md) | Anno 117: the map seed and the random map generator | 85 |

### `anno1800/engine/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-ENGINE-MAP.md`](anno1800/engine/ANNO1800-ENGINE-MAP.md) | Anno 1800 engine architecture — reconstruction map | 1,642 |
| [`data-loading-speed.md`](anno1800/engine/data-loading-speed.md) | Anno 1800: how the engine makes its data fast | 681 |
| [`fire-incident.md`](anno1800/engine/fire-incident.md) | Anno 1800: how a fire incident is shown | 696 |

### `anno1800/engine/managers/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-MGR-TextureManager.md`](anno1800/engine/managers/ANNO1800-MGR-TextureManager.md) | Anno 1800 TextureManager (RTTI ZIH) | 1,121 |
| [`ANNO1800-OPTIMIZATION-MAP.md`](anno1800/engine/managers/ANNO1800-OPTIMIZATION-MAP.md) | Anno 1800: optimization map (what makes the engine fast) | 657 |

### `anno1800/engine/names/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-NAMES-CLASSES.md`](anno1800/engine/names/ANNO1800-NAMES-CLASSES.md) | ANNO 1800: names in the exe, classes | 173 |
| [`ANNO1800-NAMES-FILES.md`](anno1800/engine/names/ANNO1800-NAMES-FILES.md) | ANNO 1800: names in the exe, files | 2,708 |
| [`ANNO1800-NAMES-FUNCTIONS.md`](anno1800/engine/names/ANNO1800-NAMES-FUNCTIONS.md) | ANNO 1800: names in the exe, functions | 9,054 |
| [`ANNO1800-NAMES-MESSAGES.md`](anno1800/engine/names/ANNO1800-NAMES-MESSAGES.md) | ANNO 1800: names in the exe, messages | 18,301 |
| [`ANNO1800-NAMES-WORDS.md`](anno1800/engine/names/ANNO1800-NAMES-WORDS.md) | ANNO 1800: names in the exe, words | 47,137 |

### `anno1800/engine/rendering/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-ANIMATION-MAP.md`](anno1800/engine/rendering/ANNO1800-ANIMATION-MAP.md) | Anno 1800: animation map (started 2026-12-02) | 1,821 |
| [`ANNO1800-ANIMATION-SELECTION.md`](anno1800/engine/rendering/ANNO1800-ANIMATION-SELECTION.md) | Anno 1800 animation selection (which clip, when) — exe decode | 304 |
| [`ANNO1800-CAMERA-MAP.md`](anno1800/engine/rendering/ANNO1800-CAMERA-MAP.md) | Anno 1800 camera map | 422 |
| [`ANNO1800-DECAL-MAP.md`](anno1800/engine/rendering/ANNO1800-DECAL-MAP.md) | Anno 1800 decal map | 427 |
| [`ANNO1800-FRAME-PASS-MAP.md`](anno1800/engine/rendering/ANNO1800-FRAME-PASS-MAP.md) | Anno 1800 frame and pass map (CRenderEngine frame, passes, job system, D3D12 submission, render targets) | 389 |
| [`ANNO1800-LIGHTING-MAP.md`](anno1800/engine/rendering/ANNO1800-LIGHTING-MAP.md) | Anno 1800 lighting map (sun, ambient, cbPerFrame, sky, shadows, IBL, AO, post) | 1,103 |
| [`ANNO1800-MATERIALS-SHADERS-MAP.md`](anno1800/engine/rendering/ANNO1800-MATERIALS-SHADERS-MAP.md) | Anno 1800 materials and shaders map (materials, shader sources, .fxo effects, defines, shader manager, PSO) | 2,089 |
| [`ANNO1800-OCEAN-EXE-ADDRESS-INDEX.md`](anno1800/engine/rendering/ANNO1800-OCEAN-EXE-ADDRESS-INDEX.md) | Anno 1800 ocean water: exe address index | 288 |
| [`ANNO1800-POST-EFFECTS-MAP.md`](anno1800/engine/rendering/ANNO1800-POST-EFFECTS-MAP.md) | Anno 1800 post-effects map | 317 |
| [`ANNO1800-PROPS-MAP.md`](anno1800/engine/rendering/ANNO1800-PROPS-MAP.md) | Anno 1800 props rendering map | 608 |
| [`ANNO1800-RENDERER-CORE-MAP.md`](anno1800/engine/rendering/ANNO1800-RENDERER-CORE-MAP.md) | Anno 1800 renderer core map (rd3d engine, device, frame, submit) | 3,505 |
| [`ANNO1800-SHADOWS-MAP.md`](anno1800/engine/rendering/ANNO1800-SHADOWS-MAP.md) | Anno 1800 shadows map | 294 |
| [`ANNO1800-TERRAIN-MAP.md`](anno1800/engine/rendering/ANNO1800-TERRAIN-MAP.md) | Anno 1800 terrain engine map | 4,706 |
| [`ANNO1800-VEGETATION-MAP.md`](anno1800/engine/rendering/ANNO1800-VEGETATION-MAP.md) | Anno 1800 vegetation map (prop sets, ground-cover scatter, plant shading) | 354 |
| [`ANNO1800-WATER-ENGINE-MAP.md`](anno1800/engine/rendering/ANNO1800-WATER-ENGINE-MAP.md) | Anno 1800 water engine map | 12,419 |

### `anno1800/engine/resources/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-04-RDM-MESH-SKELETON.md`](anno1800/engine/resources/ANNO1800-04-RDM-MESH-SKELETON.md) | Anno 1800 — `.rdm` mesh and skeleton, `LowPolyData`, animation / skinning / cloth, prop model loading | 1,132 |
| [`ANNO1800-05-TEXTURES-DDS-PNG.md`](anno1800/engine/resources/ANNO1800-05-TEXTURES-DDS-PNG.md) | Anno 1800 — textures: DDS reader, shipped DDS formats, codec audit, texture upload | 1,241 |
| [`ANNO1800-ARCHIVE-FILEDB-MAP.md`](anno1800/engine/resources/ANNO1800-ARCHIVE-FILEDB-MAP.md) | Anno 1800 archive (RDA) and FileDB map | 454 |
| [`ANNO1800-FILE-TYPE-ENGINE-MAP.md`](anno1800/engine/resources/ANNO1800-FILE-TYPE-ENGINE-MAP.md) | Anno 1800 file types -> engine code map | 2,489 |
| [`ANNO1800-MODEL-MAP.md`](anno1800/engine/resources/ANNO1800-MODEL-MAP.md) | Anno 1800 model map (.prp / .cfg descriptors, material keys, .rdm meshes, LowPolyData) | 113 |
| [`ANNO1800-OBJECT-CONFIG-MAP.md`](anno1800/engine/resources/ANNO1800-OBJECT-CONFIG-MAP.md) | Anno 1800 object config map (.cfg / .prp / .brp) | 316 |
| [`ANNO1800-PHX-UI-MAP.md`](anno1800/engine/resources/ANNO1800-PHX-UI-MAP.md) | Anno 1800 PHX UI (Phoenix studio) file map | 82 |
| [`ANNO1800-RDA-SCAN.md`](anno1800/engine/resources/ANNO1800-RDA-SCAN.md) | Anno 1800: full RDA archive scan (2026-12-02) | 368 |
| [`ANNO1800-READER-INVENTORY.md`](anno1800/engine/resources/ANNO1800-READER-INVENTORY.md) | Anno 1800: engine reader inventory (2026-12-02) | 769 |
| [`ANNO1800-SOUND-MAP.md`](anno1800/engine/resources/ANNO1800-SOUND-MAP.md) | Anno 1800 Sound Map (Wwise banks and media) | 17 |
| [`ANNO1800-STREAMING-MAP.md`](anno1800/engine/resources/ANNO1800-STREAMING-MAP.md) | Anno 1800 island page streaming map | 131 |

### `anno1800/engine/runtime/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-17-GRAPHICS-SETTINGS.md`](anno1800/engine/runtime/ANNO1800-17-GRAPHICS-SETTINGS.md) | Anno 1800 — Graphics settings | 3,059 |
| [`ANNO1800-AI-PIPELINE-MAP.md`](anno1800/engine/runtime/ANNO1800-AI-PIPELINE-MAP.md) | Anno 1800 AI pipeline map | 200 |
| [`ANNO1800-ASSET-ENUM-MAP.md`](anno1800/engine/runtime/ANNO1800-ASSET-ENUM-MAP.md) | Anno 1800 asset enum map (DataSet enums: name tables, storage, value limits) | 33 |
| [`ANNO1800-ENGINE-DIAGNOSTICS.md`](anno1800/engine/runtime/ANNO1800-ENGINE-DIAGNOSTICS.md) | Anno 1800 engine diagnostics: what the original executable can tell us | 463 |
| [`ANNO1800-ENGINE-SETTINGS-MAP.md`](anno1800/engine/runtime/ANNO1800-ENGINE-SETTINGS-MAP.md) | Anno 1800 engine settings map (rd3d::CEngineSettings, enginesettings XML, quality tiers, LOD) | 952 |
| [`ANNO1800-GAMEPLAY-MAP.md`](anno1800/engine/runtime/ANNO1800-GAMEPLAY-MAP.md) | Anno 1800 gameplay map | 18 |
| [`ANNO1800-INPUT-MAP.md`](anno1800/engine/runtime/ANNO1800-INPUT-MAP.md) | Anno 1800 input map (input actions and key bindings) | 143 |
| [`ANNO1800-JOB-SYSTEM-MAP.md`](anno1800/engine/runtime/ANNO1800-JOB-SYSTEM-MAP.md) | Anno 1800 job system and frame map (engine task pool, frame loop) | 100 |
| [`ANNO1800-LOAD-SEQUENCE-MAP.md`](anno1800/engine/runtime/ANNO1800-LOAD-SEQUENCE-MAP.md) | Anno 1800 load sequence map (session loader, render command stream, island load) | 78 |
| [`ANNO1800-OBJECT-STATE-MAP.md`](anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md) | Anno 1800 object state map (conditions, sequences, placement gates) | 6,914 |
| [`ANNO1800-PYTHON-SCRIPTING-MAP.md`](anno1800/engine/runtime/ANNO1800-PYTHON-SCRIPTING-MAP.md) | Anno 1800 Python scripting map (script host and Anno1800.exe embedded pybind11 modules) | 166 |
| [`ANNO1800-RENDER-COMMAND-QUEUE-MAP.md`](anno1800/engine/runtime/ANNO1800-RENDER-COMMAND-QUEUE-MAP.md) | Anno 1800 render command queue map (rd3d::CRenderInterface / CMessageQueue, render message opcodes, terrain messages) | 62 |
| [`ANNO1800-WINDOW-MAP.md`](anno1800/engine/runtime/ANNO1800-WINDOW-MAP.md) | Anno 1800 window and swap chain — reconstruction map | 675 |

### `anno1800/engine/world/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-07-ISLAND-DOCUMENTS.md`](anno1800/engine/world/ANNO1800-07-ISLAND-DOCUMENTS.md) | Anno 1800 — island documents (`gamedata.data`, `rd3d.data`, session files) | 4,865 |
| [`ANNO1800-FEEDBACK-MAP.md`](anno1800/engine/world/ANNO1800-FEEDBACK-MAP.md) | Anno 1800 Feedback (.fc) Map | 900 |
| [`ANNO1800-ISLAND-DATA-MAP.md`](anno1800/engine/world/ANNO1800-ISLAND-DATA-MAP.md) | Anno 1800 island data map — what every island bundle ships, what the engine reads, what the viewer reads | 1,890 |
| [`ANNO1800-MAP-SEED.md`](anno1800/engine/world/ANNO1800-MAP-SEED.md) | Anno 1800: the map seed and the random map generator | 97 |
| [`ANNO1800-SESSION-MAP.md`](anno1800/engine/world/ANNO1800-SESSION-MAP.md) | Anno 1800 session map (a7te / a7tinfo / a7t) | 54 |

### `anno1800/gameplay/`

| File | Title | Lines |
|---|---|---|
| [`free-area.md`](anno1800/gameplay/free-area.md) | Anno 1800: free-area productivity (lumberjacks, hunters, tree planters) | 455 |

### `shared/`

| File | Title | Lines |
|---|---|---|
| [`manual.md`](shared/manual.md) | Anno Asset Browser: the manual | 1,330 |

### `shared/audits/`

| File | Title | Lines |
|---|---|---|
| [`architecture-audit.md`](shared/audits/architecture-audit.md) | Architecture audit — app/ (2026-12-07) | 156 |

### `shared/engine/`

| File | Title | Lines |
|---|---|---|
| [`ANNO1800-OWNER-COLOUR-LIST.md`](shared/engine/ANNO1800-OWNER-COLOUR-LIST.md) | Anno 1800 owner-colour list: index names and dye unpacking (E30, partly) | 151 |
| [`DECODED-FINDINGS.md`](shared/engine/DECODED-FINDINGS.md) | Anno 1800 / Anno 117 old-docs decodings — consolidated extraction | 119 |
| [`blender-addon-unified.md`](shared/engine/blender-addon-unified.md) | The Blender add-on for both games (Anno 1800 / Anno 117) | 183 |
| [`engine-readers.md`](shared/engine/engine-readers.md) | Engine readers (Anno 1800 + Anno 117) | 1,848 |
| [`feedback-actors-timing.md`](shared/engine/feedback-actors-timing.md) | Feedback actors: timing, movement and placement (Anno 1800 + Anno 117) | 2,091 |
| [`game-data-scan.md`](shared/engine/game-data-scan.md) | Whole-game data scan (2026-12-09) | 589 |
| [`hand-written-values.md`](shared/engine/hand-written-values.md) | Hand-written values still in the code (AGENT_PRINCIPLES 2.6 list) | 1,094 |
| [`light-colorgraph-defaults.md`](shared/engine/light-colorgraph-defaults.md) | LIGHT ColorGraph key defaults — Anno 1800 and Anno 117 | 42 |
| [`shaders-117-1800.md`](shared/engine/shaders-117-1800.md) | Anno engine shaders — Anno 117 and Anno 1800 | 287 |
| [`wiki-leads.md`](shared/engine/wiki-leads.md) | Leads from the community wikis (Anno 1800 and Anno 117): not proven, words and formulas to look for in the exes | 164 |

### `shared/fixes/`

| File | Title | Lines |
|---|---|---|
| [`animation-and-feedback.md`](shared/fixes/animation-and-feedback.md) | Animation and feedback actors (Anno 1800 + Anno 117) | 7,540 |
| [`app-and-tools.md`](shared/fixes/app-and-tools.md) | App, UI and tools (Anno 1800 + Anno 117) | 1,963 |
| [`assets-and-packages.md`](shared/fixes/assets-and-packages.md) | Assets, files and packages (Anno 1800 + Anno 117) | 2,991 |
| [`blender-and-export.md`](shared/fixes/blender-and-export.md) | Blender and export (Anno 1800 + Anno 117) | 609 |
| [`cloth-and-plants.md`](shared/fixes/cloth-and-plants.md) | Cloth, wind and plants (Anno 1800 + Anno 117) | 1,689 |
| [`ground-water-and-placement.md`](shared/fixes/ground-water-and-placement.md) | Ground, water and placement (Anno 1800 + Anno 117) | 5,124 |
| [`particles-and-effects.md`](shared/fixes/particles-and-effects.md) | Particles and effects (Anno 1800 + Anno 117) | 4,780 |
| [`performance.md`](shared/fixes/performance.md) | Performance (Anno 1800 + Anno 117) | 1,760 |
| [`rendering-and-materials.md`](shared/fixes/rendering-and-materials.md) | Rendering and materials (Anno 1800 + Anno 117) | 2,443 |
| [`sound.md`](shared/fixes/sound.md) | Sound (Anno 1800 + Anno 117) | 5,944 |

### `shared/plans/`

| File | Title | Lines |
|---|---|---|
| [`cut-of-picture.md`](shared/plans/cut-of-picture.md) | S6: the cut of `picture.rs` (3,017 lines, read whole on 2026-12-27, commit 68c746e) | 60 |
| [`engine-work-plan.md`](shared/plans/engine-work-plan.md) | Engine work plan (Anno 1800 + Anno 117) | 1,909 |
| [`mail.md`](shared/plans/mail.md) | Mail between the chats (both games) | 781 |
| [`python-to-rust.md`](shared/plans/python-to-rust.md) | What the Rust program still lacks: every Python file, one by one | 2,841 |
| [`show-effects-polish.md`](shared/plans/show-effects-polish.md) | Polishing the Show menu of the exploded view (Anno 117 and Anno 1800) | 2,377 |
| [`showcase-video.md`](shared/plans/showcase-video.md) | Showcase video of the exploded view (Anno 117 and Anno 1800) | 174 |
| [`work-lists.md`](shared/plans/work-lists.md) | The team's plan (both games) | 2,085 |

### `shared/rules/`

| File | Title | Lines |
|---|---|---|
| [`AGENT_PRINCIPLES.md`](shared/rules/AGENT_PRINCIPLES.md) | Anno Asset Browser: agent principles | 510 |
| [`PYTHON_AGENT_CLEAN_CODE_STANDARD.md`](shared/rules/PYTHON_AGENT_CLEAN_CODE_STANDARD.md) | Python Clean-Code Standard for Coding Agents | 232 |
| [`RULES.md`](shared/rules/RULES.md) | Decompiling rules — every claim must pass these | 84 |

<!-- every-file: end -->
