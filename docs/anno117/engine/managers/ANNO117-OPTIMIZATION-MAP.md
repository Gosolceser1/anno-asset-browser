# Anno 117: optimization map (what makes the engine fast)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. Addresses of older documents](#1-addresses-of-older-documents)
- [2. The list](#2-the-list)
- [3. Read in the installed exe for this file](#3-read-in-the-installed-exe-for-this-file)
- [4. The Hippodrome, counted](#4-the-hippodrome-counted)
- [5. What to build, by expected gain](#5-what-to-build-by-expected-gain)
- [6. The list against the exe](#6-the-list-against-the-exe)
- [7. What the developers wrote themselves (2026-12-25)](#7-what-the-developers-wrote-themselves-2026-12-25)
- [8. Far and small things: what we lack (2026-12-26)](#8-far-and-small-things-what-we-lack-2026-12-26)
- [8. LOD choice by screen area (job 125, installed exe and shipped files, 2026-12-27)](#8-lod-choice-by-screen-area-job-125-installed-exe-and-shipped-files-2026-12-27)
- [Who casts a shadow, and with which holes (Claude, 2026-12-27, PROVEN)](#who-casts-a-shadow-and-with-which-holes-claude-2026-12-27-proven)
<!-- contents: end -->

Anno 117 only. The numbered list of every system in `tools/Anno117.exe` that makes data load, stay in memory or draw fast,
what our Rust program does in its place, and what to build first. Details of most systems are in
`docs/anno117/engine/data-loading-speed.md` ("the notes" below); this file is the list, the check against the installed exe
and the comparison. Made 2026-12-25. No timing was measured in the game.

**How far each entry is proven.** PROVEN = read in the disassembly of the installed exe or in a shipped shader for this
file. NOTES = decoded earlier in the older exe; for this file only checked that a function starts at the moved address, or
not checked at all where no address is given. A number in this file is evidence, not something to type into code: read it
at its address or from the named file.

## 1. Addresses of older documents

The older 117 documents name addresses of the build before the installed one. PROVEN for the named spans: of 69 function
addresses tried, 67 stand at a function start after this shift.

| Old address | Add |
| --- | --- |
| 0x1422a8590 to 0x1423931f0 | 0x1130 |
| 0x1423feee0 to 0x1426459d0 | 0x1150 |
| 0x143211530 | 0x1750 |
| 0x14ec69a70 | 0x24fd0 |

Between 0x1423931f0 and 0x1423feee0 the shift changes at a place that was not looked for. Not found with these shifts:
0x14041a510 and 0x14223def0. Everything in 0x14a..., and all other areas, is unchecked. Addresses below are of the
**installed** exe unless "old" stands before them.

## 2. The list

### Loading

| No. | System | Where, and its limit | Proof | Our Rust program today |
| --- | --- | --- | --- | --- |
| 1 | One ready index of all files | `maindata/file_h.db`, 454,149 paths, one winner each | NOTES | reads the directory of every archive (0.4 s) |
| 2 | Archives without compression | no entry is packed | NOTES | same files, same gain |
| 3 | Own archive handle for each thread | NOTES, "Loading" | NOTES | opens the archive again for each group of reads |
| 4 | One file thread with priorities | `CFileIO` | NOTES | reads on all cores in disk order; no priorities |
| 5 | Texture requests | four priorities; at most 150 MiB under way (test 0x142392963, given back 0x1423945b5) | PROVEN (the two tests), rest NOTES | reads all textures at full size at once |
| 6 | Uploads in rounds | 0x142394320 (old 0x1423931f0), 20 MiB stay free (0x142394387) | PROVEN (limit) | uploads all before the first picture |
| 7 | Size of a texture without opening it | `imageinfos.dat` | NOTES | reads the file |
| 8 | Simpler ready-made copies of objects | `shared/` instead of `data/` | NOTES | DONE: `Game::loaded_cfg` |
| 9 | Baked companion of a config | `.bfg` | NOTES | reads places and colours from it |
| 10 | Shaders and pipelines | shipped `.fxo`, `pso_cache`; made by jobs (0x142385220), a draw without its pipeline is left out | NOTES | own few programs, built at start |
| 11 | Ready listings of folders | `filebrowsercache` | INFERRED, reader NOT FOUND | not needed |
| 12 | Kinds of worker threads | NOTES, "Loading" | NOTES | `game.all` takes all cores |
| 13 | A time budget for work that can wait | 7 ms a picture, engine constructor 0x1422ac0c0 | NOTES | none; loading ends before the first picture |
| 14 | New objects in small portions | switched off in the shipped engine.ini | NOTES | not needed |

### Memory

| No. | System | Where, and its limit | Proof | Our Rust program today |
| --- | --- | --- | --- | --- |
| 15 | Finer mesh levels are a cache | budget compare 0x14259a507 | PROVEN (compare), rest NOTES | loads the finest level only |
| 16 | All meshes in a few large buffers | 32 MiB pages for corners (0x1425957b3), 16 MiB for indices | PROVEN (32 MiB), rest NOTES | one buffer, but each placement is written out again |
| 17 | Freed pieces wait before they are used again | 0x14246ab10 | NOTES | not needed for one object |
| 18 | Meshes go to the card as shipped | mostly 20 or 24 bytes a corner, 16-bit indices | NOTES | 32 or 64 bytes a corner, 32-bit indices |
| 19 | The copy in main memory is dropped after the upload | 0x1426229c0 | NOTES | keeps it |
| 20 | One object for each path | configs, meshes, textures, animations | NOTES | DONE for meshes, materials and textures of one model |
| 21 | Animations counted and released | NOTES, "Resources in memory" | NOTES | not needed for one object |
| 22 | Rest pose stored once for each mesh | 0x142529a20 | NOTES | bones are worked out for each figure |
| 23 | Heaps by size, closed up a little at a time | stop at 4 MiB (0x14235ab4a) | PROVEN (limit) | left to the driver |
| 24 | Pools for small records | NOTES, "Resources in memory" | NOTES | not needed |
| 25 | Textures by need | budget 0x142400030, the card notes what it needs 0x142403410, finest sizes left out 0x142608070 | PROVEN, below | the level of Texture: built (`fewer_sizes_117.rs`); by need: not |

### Drawing

| No. | System | Where, and its limit | Proof | Our Rust program today |
| --- | --- | --- | --- | --- |
| 26 | Draws sorted by pipeline, then material | 0x142625ea0 | PROVEN | `rust/render/src/table.rs`: one table of looks on the card, many draws in one command; a new command only where the program or a setting of the pass changes |
| 27 | Equal parts as copies; crowds as places | 0x1426264b0, 0x1426269c0, 0x142626c90 | PROVEN | used for people of one figure and rubble only; still parts are written out again for each place: left out on purpose (2026-12-26). By a count over the Hippodrome 46 of its 390 still parts repeat another one, 38 000 of 1.76 million corners, about 2.4 MB |
| 28 | Parts too far or too small | 0x1423506b0, called at 0x14234e899; other views 0x142350ca0 | PROVEN | `tiny.rs` for parts, `models_117.rs` for models and for the whole object; one object alone, not its distance limit; off with `--still small` |
| 29 | Five mesh levels | 0x1424b60c0, 0x1424bccc0, 0x1424bc960, 0x142597ee0 | PROVEN | CLOSE: `simpler.rs` (people, crowds), `stills.rs` (what stands still); off with `--still simpler`. Machines and what hangs on joints keep the finest |
| 30 | Far objects joined on each map tile | decision 0x1423513b0, building 0x14234d9d0 (tests 0x14234da23, 0x14234da74) | PROVEN (decision, tests) | not needed for one object |
| 31 | Depth first, then only what is equal | `Model (G-Buffer)` registered at 0x1422acdd9 | NOTES | DONE for the model: `rust/render/src/renderer.rs`, off with `--still undepth` |
| 32 | Steps left out when there is nothing to do | runner 0x1422bab00 | NOTES | some passes are left out |
| 33 | Draw lists recorded by four jobs | 0x1422ba720 | PROVEN | one thread |
| 34 | Number of sun shadow parts by the view | 0x1425e5680 | NOTES | DONE after this rule |
| 35 | Shadow parts sorted out on the card, drawn in one pass | `model_culler.fx`, `functions_shadow_cull.fxh`; least size 0x1422a7f6e | PROVEN | DONE in part: `rust/render/src/sun_sort.rs` sorts on the card what each part draws (the least size is left out; WRONG, 2026-12-27: "no building is under it", see 3.5 point 2); the parts are drawn one after the other, not in one pass |
| 36 | Lamp shadows kept from picture to picture | 0x14247e000 | PROVEN, 3.6 | `rust/render/src/lamp_shadows_117.rs`, `reach.rs`: Hippodrome at night, 4K: 10.5 -> about 4 ms on the card |
| 37 | Lamps in cells of the view | 0x142583130, 0x14251a530 | NOTES | DONE, CLOSE: `rust/render/src/lamps.rs`: the cells cut the box around the lamps, not the view, as many as the game has; a pixel asks only the lamps of its cell, a lamp that moves far is asked everywhere. Same light |
| 38 | Scattered props thinned, tested on the card | 0x142458310, 0x14245b610, `prop_visibility.fx` | PROVEN, 3.7 | not needed for one object |
| 39 | Terrain in pages; what it hides | 0x142644e20, 0x142646b20 | NOTES | not needed for one object |
| 40 | Bones made on the card | 0x142529320, 0x142526580, 0x142527ac0, 0x1426254e0 | PROVEN, see 3.4 | `poses.rs`, only with `--poses`: it gained nothing |
| 41 | Cloth: one cost limit, shared simulations | NOTES, "First stage of the frame" 2 | NOTES | see `rust/cloth` |
| 42 | Particles thinned with the distance | config reader 0x1424c7070 | NOTES | all particles |
| 43 | People step every 100 ms, mixed in between | old 0x143720020 | NOTES | see `rust/crowd` |
| 44 | Waves about 30 times a second | mark near 0x14260e24a | NOTES | no water yet |
| 45 | Sky, probes and side pictures only when something changed | NOTES, "Work around the drawing steps" | NOTES | shadows are kept while nothing changes, see section 5 |
| 46 | Upscaling | old 0x1426536f0 | NOTES | none |
| 47 | Quality settings that steer all this | level reader 0x1422f72d0, copied by 0x1422a96c0 | PROVEN (reader), rest NOTES | read, not used by the renderer |

47 systems.

Textures by need, entry 25 (PROVEN in the installed exe, 2026-12-26, found by the name `CTextureStreaming::UpdateEngineSettings`):
- **Budget, `0x142400030`:** by the level of Texture (`+0x1e8`; 0, 1, 2) 1,536, 650 or 500 MiB (`0x142400175` to `0x14240019d`, manager `+0x148`). Two switches of the manager lower it: `+0x16dc`
  = 1 by 150 MiB, = 2 by 250 MiB or, if that leaves less, to no less than half (`0x1424001b2` to `0x1424001db`). With `+0x16db` set and `+0x16dc` 0, and a number of the card
  (`[0x14746f2d0]+0x128`, INFERRED: its memory) over 8 GiB, a tenth, a 20th or a 40th of what is over is added (`0x1424001e2` to `0x142400245`).
  **WRONG for mode 2**, Drawing (Codex desktop, Astra, Extra High), 2027-01-02.
  The unsigned conditional move takes the **smaller** of half and base minus 250 MiB.
  The extra allowance also requires device byte +0x161 zero. See
  [Texture in Anno 117](../runtime/ANNO117-ENGINE-SETTINGS.md#texture-in-anno-117)
  for the confirmed branch, inputs and Rust test.
- **What a texture gets, `0x1424007c0`:** the card notes how fine it needed it (buffer emptied by `0x142403410`); the level kept moves by at most 5, 4 or 3 to the finer
  (`+0x16c8`) and 2, 3 or 4 to the coarser side (`+0x16cc`) at once and never under 0 (`0x142400a2f` to `0x142400a62`), by the same level of Texture. With `+0x16d8` the wish is
  smoothed over `+0x16d4` pictures (`0x142400994`).
- **Over the budget, `0x1424013d0`** (`0x1424014b4`): it goes round all textures from where it stopped and takes away finer sizes from those not
  wanted for some time (`0x142401973`), as many steps as `+0x16cc`, not beyond size 5, 6 or 7 (`+0x16d0`), and none of 4 KiB or less (`0x142401946`).
- **Never loaded at all, `0x142608070`** (called at `0x1426039ce` and `0x1426041fc`, whole function read 2026-12-26). It writes two numbers of a texture: `+0xaa`, the finest
  size that may ever be loaded, and `+0xa9`, the coarsest it may fall back to. `0x1424035e0`, which works out a size for the streaming, refuses every size but 0 outside the two (`0x142403611` to `0x14240362f`).
  **WRONG call starts**, Drawing (Codex desktop, Astra, Extra High), 2027-01-02.
  The direct calls start one byte earlier at `0x1426039cd` and `0x1426041fb`.
  Find them through the `_lod4_` limiter linked above.
  1. The level of Texture gives how many sizes are to stay out: 2 at low, 1 at medium, 0 from high on (`0x1422aa857` to `0x1422aa889`, `+0x1e8`).
  2. The last size that may be the first one is byte 17 of the texture's record in `imageinfos.dat` (`0x14260808f`). Without a record (`0x142285290`): how often width and
     height can be halved and still are whole blocks of four (`0x142285da0`), at most the number of sizes less one, and 0 for a name that does not end in `_0.dds`
     (`0x142285915`). For stacks of pictures at most 4 (`0x14260810b`).
  3. Out stay the smaller of 1 and 2, but no less than the texture's own least number (bits 1 and 2 of `+0xa3`, `0x1426081b9`). One less with bit 8 of `+0xa3`, which comes from
     flag 0x40000000 of the record (`0x14260415b`): 0 of 151,975 shipped records have it.
  4. Kind 9 keeps its finest size (`0x142608197`). Kind 4 with `_lod4_` in its name too (`0x1426081ae`); the level says there only how coarse it may get: level number + 1
     (`0x14260817e`). (Corrected 2026-12-26: it was written here that it loses one more size.)
  - Pictures of materials are kind 4 with the own least number 0: `0x1424b1a90` -> `0x142614740` -> `0x14afcca60` -> `0x1426045e0` (`0x1426046af`, `0x1426046e7`).
  - The seven pictures of the material of an effect are kind 0x11 with the own least number 0: `0x142632400` (four times 0x1100 beside `and ..., 0F0h`, `0x142632533` to
    `0x142632a9f`, and `0x142603c40`). So 1 to 3 hold for them as well.
  - The record in `imageinfos.dat`, 32 bytes: key = 64-bit FNV-1a over the path in small letters, one byte a letter; at 8 kind, width, height; at 12 depth, sizes, pictures, flag; at 16
    format; at 17 the last size. The number at 17 is what the rule in 2 gives for all but the sRGB pictures in BC7: 12,270 of their 14,570 records stop earlier, at 2 or 3.
- **With which size a texture begins (PROVEN in the installed exe, 2026-12-27): with a coarse one.** `0x142603cb0` makes the texture. It takes byte `+0x1730` of the manager (`0x142603e9c`) and holds it to
  the coarsest size `+0xa9` of the texture (`0x142604200` to `0x14260420f`); the smaller one is the present size `+0xa8` (`0x14260422a`), and width, height and number of sizes are made for it (`0x1426042a4` on).
  - That byte is `+0x16d0` of the streaming, which begins at `+0x60` of the manager (`0x1426036d3` hands `arg1 + 0x60` to `0x142400030`): 5, 6 or 7 when 0, 1 or 2 sizes are to stay out
    (`0x142400273`, `0x14240027a`, `0x142400281`, written at `0x1424002a0`).
  - `+0xa9` is the last size of number 2 above only when bit 0x40 of `+0xa1` is set, else it is the finest (`0x1426081fd` to `0x142608203`). Pictures of materials have the bit (`0x1426046e5` `0C 5E`).
  - So a picture of 2048 x 2048 begins as 64 x 64, a thousandth of its bytes, and the finer sizes come by need. Together with the coarsest mesh (`ANNO117-01-CONTAINER.md`, 7) that is what one sees first.
- Ours: `fewer_sizes_117.rs` leaves the same sizes out of the pictures of materials and of effects. Nothing by need yet; those of the clouds, the terrain and the sky stay whole.
  One model has never been measured against the budget.

How the whole map goes through one picture (PROVEN in the installed exe, 2026-12-26; pseudo code of three functions sent by the user):
- **The map is a tree of squares**, 0x1C bytes for each: bit 0 = something stands in it, the number above bit 2 = its first of four children
  (0x3fffffff = none), its box behind them (`0x142350382`, `0x142350526` to `0x142350569`).
- **`0x142350210` walks it for up to three views in one go** (sets of planes at view `+0`, `+0x60`, `+0xC0`; test `0x14227e280`). Outside of all: the square and
  everything below it is skipped with that one test (`0x1423504e9`). Wholly inside: `0x14234e7c0` takes the whole branch without a further test of planes, only
  the distance test `0x1423506b0` for each square with something in it (`0x14234e898`). On the edge: `0x142350ca0`, then its four children. Which of
  the two other views are the shadow and which something else: not read.
- **The test `0x14227e280` (PROVEN)**: a box against up to 32 planes, chosen by a mask. 0 = outside of one of them, ends at once (`0x14227e3b4`); 1 = wholly
  inside of all; 2 = across one. It also gives back a mask of ONLY those it lies across (`0x14227e37f`), and the children are tested against no others:
  the deeper in the tree, the fewer planes. With none left the answer of the parent holds without a test (`0x142350399`, `0x1423503e4`, `0x14235043d`).
- **After the walk only changes go on (PROVEN)**: `0x14234ff80` compares bit 7 with bit 6 of each object in the squares of three lists (`+0x80`, `+0x98`, `+0x170`).
  Where they are the same nothing happens; else bit 6 is set to bit 7 and the object goes into the list `+0x188` (bit 7 on) or `+0x1a0` (off). Bit 7 = seen now
  (taken away when the square is gone, see below), bit 6 = as last reported. This and `0x14234f3d0` run only while bit 0 of `+0x268` is off.
- **The squares are remembered from picture to picture (PROVEN)**, in two lists: wholly inside (`+0x80`) and on the edge (`+0x98`); beside each square one byte
  with the answers for the three views, two bits each (`+0xb0`, `+0xc8`; 0x55 = inside in all, 0xaa = on the edge in all). Bit 1 of a square = it is in a list.
  1. BEFORE the walk `0x14234ea70` tests the remembered squares again and notes which change: from inside to the edge (`+0x110`), from the edge to inside
     (`+0x128`), gone (`+0xe0`, `+0x140`).
  2. The walk adds only squares that are in no list yet: `+0xf8` (from `0x14234e7c0`) and `+0x158` (from `0x142350210`).
  3. AFTER it `0x14234f3d0` carries that out: new ones in, the others from list to list, gone ones out. A square that is gone loses bit 1 and all its objects
     lose bit 7, and it goes into `+0x170`, so that `0x14234ff80` reports them once more. Nothing is joined there.
- **Joined far tiles are built in rations (PROVEN, `0x14234d9d0` and `0x142351b00`)**: not more than 20 for each call (`0x14234da74`, `0x142351da1`; one counter
  for both lists). First the wanted squares (`+0x278`), sorted by the square of the distance from their middle to a point of the view (`0x142351cff`, sorted
  by `0x1423b9390`; nearest first is INFERRED), then a second list (`+0x290`). A square is built only when all its objects and those of its children are ready
  (`0x14234cb80` -> `0x14a5bea40`), by `0x142352290`. Both lists are emptied after each call; what was left out must be asked for again.
  Building goes on while the memory used + 2 MB is below setting `+0xec` * 30 MB (`0x14234da0e`), OR fewer than 85 of 100 places are taken (`0x14234da23` to
  `0x14234da40`); setting `+0x1ef` switches all of it.
  `0x142352290` itself (pseudo code sent by the user) joins nothing: each square has 0x18 bytes at `+0x38` (bit 0 = asked for, `+8` = one mesh, `+0x10` = the
  one in work). With one in work it does nothing. Else it takes an empty one of 0xE0 bytes from a store of used ones, makes room for 32 parts of 64 bytes,
  lets `0x14abf73a0` collect the parts and hands it to a queue (`0x14b0643a0`, manager `+0x200`, state 3). With no parts it gives it back (state 2) and frees
  `+8` too. INFERRED: `+8` is the mesh that is shown until the new one is ready. Not read: who works through the queue.
- **`0x1422ba720` runs the drawing steps**: it sorts them (`0x142337920`), starts FOUR jobs (`0x140420f40`, numbers at `+0x2a0`, each with a list of its own from
  `+0x240`), does a share itself with list 0 (slot `+0x10`) and waits for all four (`0x140420b80`). Then it goes through the steps in order; what is marked
  at `+0xa` runs here only if there were no jobs (`0x1422bab00`). Without jobs (`+0x2a0` = -1, or bit 0 of `+0x81`) it does everything itself. This proves entry 33.
- `0x14259b990` does no work for a picture: it looks up the buffers of the models by name when a shader was loaded (`cModelEntities`, `cModelConfigDatas`,
  `cModelGPUCulledInstanceData`, `cInputObjects`, `cOutputObjects`, `cDrawArgs`). `0x14259b0d0` names `ModelGPUCull_*`, `0x14259c3f0` is
  `Model Shadow GPU Culling` (caller `0x1425970b0`), both in 3.5.

## 3. Read in the installed exe for this file

### 3.1 Settings of a ViewDistance level (47)

0x1422f72d0 reads one level of `enginesettings/default.xml` or `extended.xml`; the record stands in the settings from +0xc8.
The settings are at [0x1472e71b0]. Behind three distances the reader stores their square (0x1422f76c3 to 0x1422f76e2).

| Settings | Tag |
| --- | --- |
| +0xd0, squared +0xd4 | `ObjectViewDistance` |
| +0xd8, squared +0xdc | `ClusterStartDistance` |
| +0xe0, squared +0xe4 | `ClusterViewDistance` |
| +0xf0 | `MinimumObjectSizeInPixels` |
| +0xf8 | `FadeDistanceMultiplier` |
| +0xfc | `LODBias` |
| +0x100 to +0x110 | `LODDistances`, `LOD0` to `LOD4` |

**The whole file (PROVEN, 0x1422a8530).** Everything stands inside `EngineSettings` / `ViewDistance` (name behind the pointer 0x146bdb280):

- `LODAreas`, `LOD0` to `LOD4`: stored as they are, table [settings +0x208]. 0x1426231c0 copies the five into each mesh level when it is made;
  then the mesh file's own list (file data +0x110 to +0x118) replaces as many as it holds. So these are the areas of 3.3.
- `LODMinDistances`, `LOD0` to `LOD4`: stored squared (0x1422a88b1), table [settings +0x220]. A missing one counts as 0.
- `QualityLevel0` and so on, at most five: records of 0x74 bytes at [settings +0x238]. Their number is fixed before the file is read.
  0x1422f72d0 reads one record (reached through 0x1423378d0 too). The chosen one is copied to +0xc8 (0x1422a9729).

**+0xf4 (record +0x2c), the least area in pixels of a mesh, is in no file (PROVEN, 2026-12-25).** Neither function above has a tag for it.
Its value is the one the record starts with, written by its constructor 0x1422f7220: read it from the instruction at 0x1422f7253 (the
number is its last four bytes). The other fields have their starting values there too; they hold when a tag is missing.

### 3.2 Parts too far or too small (28)

- 0x1423506b0 walks the entries of one node of the object tree. An entry is a WHOLE placed object (a building, a person), not
  a part of it (corrected 2026-12-25). Input: squared distance and mask.
- Too far: distance squared against +0xd4. It fades from [0x146323be0] times that value (on the squared numbers). It holds for every
  entry that comes this far (what leaves earlier does so at 0x1423508dc); bit 0x2000000 is not read here and excuses nothing.
- That distance (0x14252ff40) runs from the camera (view +8, +0xc, +0x10) to the nearest point of the object's box, squared, x view +0x698
  x (1 + r x [0x1463238f4]). r = 16 bit mix of the whole numbers of x and z / [0x1463246b8]: each place has a slightly different
  limit, so neighbours do not vanish together.
- Too small: size / (distance x [0x146323a78]) x [0x146324588] below +0xf0. It fades up to [0x146323d40] times +0xf0.
  The picture size is not in it, so the rule means pixels of a picture 1080 high.
- Each share x 255 is cut to a whole number (0x1423509f3, 0x142350a58), and the smaller of the two and the alpha before counts
  (0x1423509f7, 0x142350a5c): they are not multiplied (read again 2026-12-26).
- What stays goes into lists by kind (+0x1d0 and +0x1e8, 0x30 bytes a kind).
- An audience: the notes say that one box round all its places is used here (INFERRED there), so a stand is not dropped while
  it is large on the screen.
- **The alpha and distance bytes on the visibility node (job 22, PROVEN, installed exe, 2026-12-26).**
  The 0x28-byte record written by `0x1423506B0` / `0x142350CA0` is the visibility-node record: `+0x23` is the 8-bit alpha
  (`0x142350A8E`, `0x1423511A9`), `+0x24` the distance squared (`0x142350A82`). The same fields are initialised on the
  0xE0-byte distance-cluster node (vtable `0x14558FFD0`, constructor `0x142352290`; slot 1 `0x1424AB610` writes dword
  `+0x20 = 0xFF000001`, i.e. `+0x23 = 0xFF`, and `+0x24 = 0`, at `0x1424AB625..0x1424AB628`). `0x1423513B0` writes
  `+0x23` of a square's cluster node (`[square+0x38]` entries, `+8` = the node, `0x142351542..0x14235157A`) from
  `0x14252FD30` (view `ClusterStartDistance`/`ClusterViewDistance`, fade between them and `[0x146323B98] = 0.7`);
  `0x1423506B0` writes `+0x23` from the object alpha and the distance fade (`0x1423509D5..0x142350A65`).
  - **Object reader → `+0x77` (PROVEN).** `0x1424ADCF0` at `0x1424ADF3E` `0F B6 87 B3 00 00 00`
    (`movzx eax, byte ptr [rdi+0B3h]`; object `+0x90` is the visibility node, so node `+0x23` = object
    `+0xB3`). `0x1424ADF4C` `C1 E9 18` (`shr ecx,18h`) and `0x1424ADF4F` `3A C8` (`cmp cl,al`) /
    `0x1424ADF5B` `0F 43 C8` (`cmovae ecx,eax`) keep `min(record colour alpha, node+0x23)`;
    `0x1424ADF73` `89 45 E3` writes it back to record `+0x2C`, `0x1424ADF76..80` copy record+0x20..0x40
    into record#2 after that store, and `0x1424ADF88` calls `0x1424CA3E0(obj, record, ctx)`.
    `0x1424CA3E0` copies the record to the object's 72-byte draw values at `obj+0x48..+0x90`
    (`0x1424CA41C` `C5 FC 10 4E 20` `vmovups ymm1,[r14+20h]`, `0x1424CA42D` `C5 FC 11 4E 68`
    `vmovups [rsi+68h],ymm1`): record `+0x2C` lands at `obj+0x74`, its top byte is **`obj+0x77`**.
    The same record copy goes to child scene-node slot `+0x40` (`0x1424CA653`, `0x1424CA6EB`).
    So **yes**, the visibility alpha is the `+0x77` object alpha: cloth's frame update reads it at
    `0x14ACC87F6` `0F B6 43 77` (`movzx eax, byte ptr [rbx+77h]`).
  - **Model (PROVEN).** MODEL scene-node class `0x145591018` slot `+0x40` = `0x1424B45F0` copies the
    record and calls `0x1424B4110`; `0x1424B4279` `8B 4D 2C` (`mov ecx,[rbp+2Ch]`) reads the clamped
    colour; alpha is `>>24 /255` (`0x1424B42A3..0x1424B42E2`); `0x1424B42E2` `C5 78 2F C1`
    `vcomiss xmm8,xmm1` / `0x1424B42EC` `0F 83 DB 02 00 00` (`jae 0x1424B45CD`) drops the part when
    alpha <= 0. The packed ARGB is re-quantised at `0x1424B4337..0x1424B4391`; its top 4 bits enter
    `perFrameData.x` bits 22..25: `0x1424B4543` `41 C1 EF 1C` (`shr r15d,1Ch`), `0x1424B4589`
    `41 C1 E7 16` (`shl r15d,16h`), `0x1424B458D` `41 0B C7` (`or eax,r15d`), stored at
    `0x1424B45C2` `48 89 43 48` (`mov [rbx+48h],rax`, node+0x48 = perFrameData.x). Shader:
    `model_base.fxh:438` `UnpackModelAlpha(perFrameData)` = `((perFrameData.x >> 22) & 0xf) / 15.0`
    → `model_common.fxh:121` `output.Color.a = UnpackModelAlpha(perFrameData)` → pixel
    `input.Color.a` → `DitheredClip(input.Position.xy, input.Color.a, true)` (`model_common.fxh:600`,
    `:692`; `functions.fxh:1033` `clip(alpha - frac(determinant(...)))`). `model_cutout.fx` also
    dithers the same alpha in `psCutOut` (`saturate(alpha - 0.5) * 2`).
  - **Cloth (PROVEN).** CLOTH scene-node class `0x14556D990` slot `+0x40` = `0x14231AB10` copies the
    record and calls `0x14231C680`; `0x14231C934` `44 8B 7E 2C` (`mov r15d,[rsi+2Ch]`) reads
    record+0x2C, alpha `>>24` at `0x14231C93B` (`C1 E8 18`), multiplied by `0x14231C490`'s distance
    share (`0x14231C961`) and sail `[rbx+0x100]` (`0x14231C99C`), rounded at `0x14231C9DA..0x14231CA07`,
    compressed into cloth `+0xE4` at `0x14231CB9D` (`89 BB E4 00 00 00`) with its top 3 bits at bits
    13..15 (`0x14231CB40` `C1 E7 0F`, `0x14231CB50` `03 FF`). Per frame `0x14ACC85C0` reads obj+0x77
    at `0x14ACC87F6`, multiplies by the size share (`0x14ACC87B0`/`88`/`16`), the distance share
    `0x14231C490` and sail (`0x14ACC881A`), clears `cloth+0xE4` bits 13..15 (`0x14ACC8828`
    `81 A7 E4 00 00 00 FF 1F FF FF`) and writes `(byte & 0xE0) << 8` at `0x14ACC8842..0x14ACC884B`.
    `0x14A53B167` copies `cloth+0xE4..+0xF0` into `cbCloth`; shader `cloth.fx:43`
    `GetObjectColor(clothConstant).a = ((clothConstant.x >> 13) & 7) / 7.0` → objectColor alpha →
    `GetClothForwardShading` `output.a` (`cloth.fx:642`), transparent premultiply (`:749-750`),
    reflection/shadow `DitheredClip` (`:769`, `:822/:848`).
  - **Cluster (PROVEN).** The 0xE0-byte distance-cluster node's `+0x23` (written at `0x14235157A`)
    is read in the Distance Cluster draw `0x1424E2620` (entered by all four pass thunks
    `0x1422AE4B0`, `0x1422AE4E0`, `0x1422AE6A0`, `0x1422AE9D0`) at `0x1424E2880`
    `0F B6 43 23` (`movzx eax, byte ptr [rbx+23h]`); converted `/255` at `0x1424E2884..0x1424E288C`
    (`xmm6 = 255` at `0x1424E27BD`) and stored at `0x1424E2890` `vmovss [r12+44h],xmm1` =
    `cbDistanceCluster.cClusterAlpha` (block base `r12+0x38`: position at +0x38..+0x40, alpha at
    +0x44, scale at +0x48..+0x50). Shader `distance_cluster.fx:40` `float cClusterAlpha`, `:382`
    `alpha = diffAlphaSample.a * cClusterAlpha`, `DitheredClip` at `:443` and `:488` (and
    `BlueNoiseSoftwareAlphaToCoverage` at `:485`).
  - **Other parts and copies (PROVEN).** Parent `+0xB3` is copied to held/attached children at
    `0x1424AF4BB` `0F B6 8F B3 00 00 00` → `0x1424AF4C2` `88 8A B3 00 00 00` (with `+0xB4`).
    DECAL scene node (`0x14556CD68`, slot `+0x40` `0x142328730` → `0x14232A090`) reads record+0x2C at
    `0x14232A18B` `44 8B 06` (`rsi = rbx+0x2C`; flags bit 0x20 scales all channels by 0.8 and writes
    back at `0x14232A245`), unpacks RGBA to floats at `0x14232A2BC..0x14232A2D4` and stores the float4
    at `[r14+0x14]` (`0x14232A3D5`, decal draw record). PARTICLE scene node (`0x1455907F8` slot
    `+0x40` `0x1424C5010` → `0x1424C52E0`) reads record+0x2C at `0x1424C5504`, scales its alpha by
    the fade at `0x1424C551A..0x1424C552A` and copies the 72-byte record into particle node `+0x44`
    at `0x1424C55A6..0x1424C55BB` (alpha at node `+0x70`). LIGHT (`0x14232E340` → `0x14232F890`)
    forces RGB white (`0x14232F962` `or dword [rdi+2Ch],0FFFFFFh`, alpha kept) and reads it at
    `0x14232FCAC`; COLLISION `0x14231E0D0` does the same at `0x14231E154`. The Build TLAS step
    (ray tracing, not visible fade) reads a 0x30-byte entry `+0x23` at `0x1425D01AC`
    `0F B6 44 FE 23` and packs it into its output record `+0x3C` low byte at `0x1425D01BD..0x1425D01C1`.

**From the tree to these entries (PROVEN, 2026-12-26).** A node has 28 bytes: its first word (bit 0: it has entries; from bit 2 on the number
of the first of four children, 0x3fffffff: none), then two points of three numbers (+4 and +0x10).

- 0x142350210 goes through the tree with a stack of its own. It gives the two points of a node to 0x14227e280, up to three times: for the
  sets at view +0, +0x60 and +0xc0, each with a mask that goes on to the children (0x1423503b5, 0x142350404, 0x142350460). If all
  three answer 0, the branch ends there (0x1423504de).
- Answer 1 for the first set, and for the other two unless view +0x1a8 or +0x1a4 is 0: 0x14234e7c0 takes the whole branch, without another
  test against the view; only distance and size (0x1423506b0) remain. Else the entries of the node go through 0x142350ca0.
- PROVEN (2026-12-26): the sets are planes, and answer 1 means wholly inside; 0x14227e280 is described after the list in section 2.
- For the viewer: this leaves out whole placed objects. NOT FOUND here is a test for parts of one object: a building that is in the picture
  is drawn whole, at its level (3.1). So of the 8 ms of the Hippodrome's model nothing can be left out by this rule while all of it is in
  the picture; only people outside it could be.

**A single walking person is tested alone, with its own box (PROVEN, 2026-12-25).** The way:

- The body maker 0x143c311e0 orders one model per person (0x143c313f8 -> 0x1422d1a50) with the kind number 6 (0x143c313e5).
- 0x1422e0cd6 makes the placed object; 0x14255c187 stores the kind in the top 7 bits of its +0x118.
- When it is shown, 0x14255c680 puts it into the object tree with its own middle, half size and size (0x14255c96f ->
  0x142351e50). The size is that of the model file (+0xb8) times the object's scale.
- 0x142351e50 gives an entry flag 4 only when the kind is 0x1f (0x142351f20). Flag 4 is what excuses an entry from the
  "too small" test (0x142350985). Of the 48 orders through 0x1422d1a50 none gives 0x1f as a fixed number; three were not
  read (0x143ca4e04, 0x143ca4ed1, 0x14375bc33: the number is in a register).
- The size test also needs the first field of the tree to be 1 (0x14235097b). A scene has two trees (0x142478e80): +0x48 with 0
  and +0x50 with 1. 0x14255c680 puts placed objects into +0x50 (0x14255c84c), so they are tested.
- So people of a building disappear when they are too small, besides their own fade by distance (43).

**A second size test, inside an object (PROVEN, 2026-12-25).** 0x1424ca3e0 goes through the parts of a model file and asks
0x142326ea0 for each: size of the part (`.cfg` +0xa0) x largest of three scales x [0x146324588] / (distance x [0x146323a78]),
the same least size +0xf0. Children of kind 2 (MODEL) and 6 (LIGHT) are not tested here (0x1424ca5d7, 0x1424ca5f6).
The distance is that of the whole object at the top, also for the parts of a nested file: 0x1424ca520 goes up to it, 0x1424ca545 takes its +0xb4, and the factor is worked out
once before the parts (0x1424ca58d, 0x1424ca5a3; PROVEN 2026-12-26).

- **Which box and where the distance is written (job 28, PROVEN, installed exe, 2026-12-26).** The distance of the second size test is
  the current box of the **placed object** (the first node up the parent chain whose slot +8 returns 9), not the part's position and not a box of a nested file:
  - Climb: `0x1424ca3e0` starts at `rbx = rsi` and calls slot `+8` (`0x1424ca520` `48 8B 03`, `0x1424ca526` `FF 50 08`); it stops when the answer is 9
    (`0x1424ca529` `83 F8 09`, `0x1424ca52c 74 0E`), else goes to parent `[rbx+8]` (`0x1424ca52e` `48 8B 5B 08`, `0x1424ca535 75 E9`); with no such node it
    leaves without any size test at all (`0x1424ca537` `jmp 0x1424ca70a`).
  - Factor: it reads that node's `+0xB4` at `0x1424ca545` (`C5 FA 10 8B B4 00 00 00`), takes `vsqrtss xmm0,xmm1,xmm1` at `0x1424ca568`, multiplies by
    `[0x146323a78]` = 0.393626571 at `0x1424ca577`, divides `[0x146324588]` = 540 by it at `0x1424ca58d`, and multiplies by the largest of three floats in
    the 72-byte draw transform passed as the record: record `+0x1C`, `+0x20`, `+0x24` (`0x1424ca591`..`0x1424ca5a3`). These three are the scale x/y/z of that
    transform (node `+0xD4/+0xD8/+0xDC`; constructor `0x1426992a0` sets 1,1,1 from `0x1454cfaf0` at `0x14269935e`..`0x142699374`). The record is the copy
    grown by `0x1422f7770` at `0x1424adf33` inside `0x1424adcf0`, with the same `+0xB4` as its distance. So
    `factor = 540 * max(scale) / (sqrt(+0xB4) * 0.393626571)`, and `0x142326ea0` tests `part size * factor` against
    `MinimumObjectSizeInPixels` (`[0x1472E71B0]+0xF0`, `0x142326ef4`..`0x142326f0b`).
  - Writer of `+0xB4`: `0x1422E33A0` takes the object `[manager+0x1C0][index]`, gets its box through `0x1424AE200` (`0x1422e34a3`) and the distance
    through `0x14252FF40` (`0x1422e34e7`; result held in `xmm6`, `0x1422e34f3`), and stores it at `[rbx+0xB4]` at `0x1422e3653`
    (`C5 FA 11 B3 B4 00 00 00`). Held/attached objects (list `parent+0x120`) copy the holder's `+0xB4` in `0x1424AF320`: load at `0x1424af4ae`
    (`8B 87 B4 00 00 00` `mov eax,[rdi+0B4h]`) and store at `0x1424af4cb` (`89 82 B4 00 00 00` `mov [rdx+0B4h],eax`), beside the alpha `+0xB3` copy at
    `0x1424af4bb`/`0x1424af4c2`. Constructor `0x1426992a0` zeroes `+0xB4` at `0x1426992fa`. So a held `.cfg` uses its holder's distance; every other
    placed object its own current box distance (as in job 20 above).
  - Nested file: a nested `.cfg` gets a **kind 0** config and a nested file-root scene node of class `0x145590e20`, whose slot `+8` = `0x140394c00`
    (`33 C0 C3`, returns 0) does not stop the climb; the FILE scene node (`0x14556bfb0`, slot `+8` = `0x1403d4d80` `B8 01 00 00 00 C3`, returns 1) does not
    stop it either. The placed object is class `0x1455913e0`, slot `+8` = `0x14050c810` (`B8 09 00 00 00 C3`, returns 9), created from kind 9 through
    `0x142557140` table entry 9 (`0x142557177`, pool `manager+0x6DA0` -> `0x142698730` -> constructor `0x1426992a0`, vtable written `0x14269930a`). The nested
    class is created from kind 0 through table entry 0 (`0x1425571d5` of table `0x142557588`, pool `manager+0x6DD8` -> `0x142698550` -> `0x1426ad750` ->
    `0x1424c9ef0`, vtable written `0x1424c9ef7`..`0x1424c9efe`) and has no `+0xB4` (its constructor stops at `+0x70`). Why the nested config is kind 0:
    FILE slot `+0x18` `0x14232d330` calls `0x142557d40` with stack arg 5 = 1 (`0x14232d353` `C6 44 24 20 01`); at `0x14255827c` (`cmp byte [rbp+0x110],0`;
    `[rbp+0x110]` is that arg) that path looks in map `manager+0xE0` and allocates a config with `xor edx,edx` (`0x1425582b4`..`0x1425582bd`, via
    `0x142559e30`), putting it in `+0xE0` when its slot +8 is not 9 (`0x14255833a`). FILE slot `+0x40` `0x14232c850` gets the nested config from FILE config
    `+0x80` (`0x14232c7cb`), reads its slot `+8` (`0x14232c7dd`), creates the nested root with `0x142557600` (`0x14232c7ef`), stores it in FILE node `+0x30`
    (`0x14232c7f4`), and at draw passes the record to `[FILE node+0x30]` slot `+0x40` (`0x14232c9f1`..`0x14232ca0e`). In the nested root's `0x1424ca3e0`,
    `rsi+0x18`/`rsi+0x20` are the nested file's own parts and `r13 = [rsi+0x10]` its own config, so `0x142326ea0` reads the part sizes from the nested
    config's `[rcx+0xA0]` array (`0x142326ea4`..`0x142326eab`, value at `0x142326eee`) and tests them with the same factor of the **outer** placed node:
    `+0xB4` is the outer object's.
    **CORRECTED by Claude, 2026-12-26 (PROVEN): the scale is not the outer object's alone.** Before the hand-over the FILE node gives the record to each of its
    transforms (list +0x20, count +0x28, slot +0xE8: `0x14232c8b0`..`0x14232c8cd`). That of ORIENTATION (class 0x145590970, slot +8 returns 0x14, slot +0xE8 =
    `0x1424c2f80` -> `0x14ab712d0`) multiplies the record's +0x1C, +0x20 and +0x24 by its Scale (+0x3c times +0x40, +0x44, +0x48; `0x14ab713c9`,
    `0x14ab7146e`..`0x14ab7148c`). So the scales of all FILE entries around a part count, as in `tiny.rs`. Thus a part of a nested file takes its own size from its own `.cfg`, but **not its own box for the distance**;
    the distance is the outer placed object's box. The FILE part in the outer file is tested too, in the second loop of the outer `0x1424ca3e0`
    (`0x1424ca670`..`0x1424ca6ae`, before `0x14232c850` draws it), with the outer config's part size for that FILE part (the nested file's whole size, +0x88 of
    class `0x14556bf18` = `0x14232d870`).

- **No fade here (PROVEN 2026-12-26; corrected, this file said "the same fade").** 0x142326ea0 writes the faded alpha to [rsp+0xD0] (0x1424ca600), nobody
  reads it, and the part is drawn with the unchanged values (0x1424ca61a). A part comes and goes at once. In Anno 1800 it fades.
- CLOTH fades (PROVEN 2026-12-26; corrected, this file said "LIGHT": the class is `CClothManager`, name used in its maker 0x14acbb4f0). 0x14acc85c0 goes
  through all cloths (+0x248 to +0x250) and asks 0x142326ea0 for each. Too small = not entered. Else opacity = alpha of the object (+0x77) x
  share by size / 255 ([0x146324540]) x share by distance x how far a sail is let down (+0x100). It is rounded to 8 bits, its top 3 bits go into bits
  13 to 15 of +0xe4 (0x14acc8828 to 0x14acc884b), and the cloth goes on the list +0x1d8 (0x14231ab80). Reader: `fx/cloth.fx:43`,
  `(clothConstant.x >> 13) & 7`, over 7: eight steps.
  - Share by distance (0x14231c490): v = view +0x694 x `ObjectViewDistance` (+0xd0). 1 up to max([0x146324530], v x [0x146323a80]), 0 from
    max([0x146324554], v x [0x146323b40]), straight between. The distance is that of the cloth itself (+0xd0 to +0xd8). That is the place of its own transform (0x14231c8d5).
    Values in the installed exe: 250, 0.4, 350, 0.6. Below 0.000001 (0x14acc8822) it is not entered in the list.
  - Sail (0x14231acd0, the reader of the list): state at +0xf4: 0 down, 1 taken in, 3 on the way in, else on the way out; time over [0x1463245f4] ms.
  - To the card: 0x14a53b167 copies the four numbers at +0xe4 into `cbCloth`, 16 cloths a call. The draw is chosen by the bits of the pass (0x14a43d504,
    lists at +0x70 and +0x88 of the manager).
  - The lists are filled by one job per pass (0x142541f50 -> 0x142538fc0): it asks each cloth for its passes (+0xe0) and each of its meshes for the way it is
    drawn (0x14a4905c0 by the table 0x14556d960).
  - UNKNOWN, and left so: 0x14a4905c0 is copy-protected code, which we do not take apart. So it is open whether a cloth with less than 7 of 7 is drawn by `ClothTransparent`. With the solid ways only its shadow and its
    mirror image get holes (`DitheredClip`, `fx/cloth.fx:769` and `:848`).
  - The states of the sail and its fold: docs/shared/fixes/cloth-and-plants.md. The viewer draws no share by size or distance yet: a cloth goes at once.
- MODEL: goes with the whole object, or by its area on the screen (3.3, level 5).
- DECAL has a second test, 0x1424def40 (PROVEN 2026-12-26, corrected: the distance is that of the object, not its own: 0x142328941 copies
  the object's +0xb4 to +0x2c). Size = max([0x146324238], largest edge of its upright box; half of it at +0x5c to +0x64, 0x1424de14e). Out when that is
  below the same least size +0xf0, or beyond `ObjectViewDistance` (squared, +0xd4). In the last [0x146324660] of squared metres before that it fades
  (0x1424df090), but not with bit 0x1000 at +0x70. CORRECTED 2026-12-26: this size can be below the one of the first test (a thin decal that lies
  askew: down to 0.58 of it), so both tests count. Neither this function nor its callers (0x14abdd910, 0x14add8540) read the bit 0x2000000: a decal
  of a file with that bit has only this second test. Viewer: both, `rust/files/src/part_size.rs`.
- Viewer: `rust/app/src/models_117.rs`, `rust/files/src/least_area_117.rs`; other parts `tiny.rs`; off with `--still small`.

- The model file can switch it off: the tag `RenderPropertyFlags` (reader 0x1424d4c90, `.cfg` +0x3c, mask 0x5e030680) goes into
  the object at +0xfc (0x1424abb40, 0x1424addba), is copied with its draw values (0x1424adcf0) and tested at 0x1424ca4e6:
  bit 0x2000000 = no size test. 333 of 19,444 shipped `.cfg` files have it; below `units/` mostly sails, and the town crier.
- **It spares from this one size test and from nothing else (PROVEN 2026-12-26).** These do not read it: the limit of the whole object, the way
  of a cloth (0x14231c490), the second test of a decal (0x1424def40), and the level of a mesh, so also "nothing" by its area (0x1424b60c0,
  0x1424bccc0). So the sails of a ship are gone from 350 m or more like any cloth.
- **The bit of the OUTER file holds for all files in it, that of a file inside for nothing (PROVEN 2026-12-26).** 0x14232c850 hands on
  ((its +0x88 | 0x80001000) & flags of the outer one) | 0x1000 (0x14232c9c6 to 0x14232c9e4). +0x88 is written when the file is loaded, 0x14232d550:
  0x0200f90f, less bit 0, 2 or 1 when the flags of the file inside (+0x3c) lack bit 7, 17 or 9. 0x2000000 is always in it. The same in Anno 1800.
- The two tests run one after the other: what passes the first is put on a list (0x142350b3a to 0x142350bbc), and the update of
  that list (0x1425d7990 -> 0x142322800 -> 0x1424adcf0) runs the second. An object that fails the first never gets there by this way.
- The sizes are not in the file: the `.cfg` reader fills +0xa0 with 0x7f7fffff. 0x14abb6500 then asks each part for its size
  (its function +0x88) and stores it; the largest goes to +0xb8, which is the size of the whole object in the first test.
- **How that number gets to the first test (PROVEN 2026-12-27).** 0x14255c680 loads +0xb8 of the model file (0x14255c816, 0x14255c824), multiplies it by the
  largest of the three scales of the object (+0xd4, +0xd8, +0xdc; 0x14255c838 to 0x14255c848) unless its third argument has bit 0x200 (0x14255c82e), and hands it to
  0x142351e50 as the seventh argument (0x14255c96f). That stores it at +0x18 of the entry (0x142351fe7), and 0x1423506b0 reads it there (0x1423509a3).
  Neither the movement of a part nor `MeshRadius` or `Extent` of the `.cfg` is in it: a part that moves counts like one that stands still. The other
  callers of 0x142351e50 (0x14234ce97, 0x14234df1e, 0x14245d039, 0x14245fd13, 0x14ada5aab) were not followed.
  Two of the other callers of 0x142351e50 give another size, twice the largest half edge of the box of the placed object: 0x14245cea0 (0x14245d00d)
  and 0x14245f030 (0x14245fce5). They belong to what lies scattered on the ground (0x142458310, row 38) and to its butterflies
  (`butterfly_swarm_large_01.cfg` 0x1455885f0). INFERRED from their callers: no ship or building comes that way.
- With bit 0x2000000 it stores 0x7f7fffff for each model (0x14abb65ed), so +0xb8 is as large too: a file with the bit passes BOTH
  size tests. The "too far" limit above does not depend on the bit.

**The size of a part (PROVEN, 2026-12-25).** It is a full edge length, not a radius (earlier wording here). Function +0x88 by class:

Kinds (function +8): FILE 1, MODEL 2, CLOTH 3, PARTICLE 4, DECAL 5, LIGHT 6, COLLISION 7.

| Class (table, function) | Size, each x factor |
| --- | --- |
| MODEL (0x145591108, 0x14ab4f970) | largest edge of the mesh box (mesh = part +0x150; min +0x30, max +0x3c) x part +0x188 |
| FILE (0x14556bf18, 0x14232d870) | that of the nested file |
| CLOTH (0x14556d878, 0x14a49f040) | (largest edge + middle edge) x [0x146323af0]; box at (+0xc8) +0xac to +0xc0 |
| PARTICLE (0x145590760, 0x14ab87830) | 2 x largest of (half size +0x24, +0x28, +0x2c, each + [+0x14] x [0x146323da0] x [0x146323af0]) of record +0xa0 |
| DECAL (0x14556bd40, 0x14a4defa0) | 2 x largest of +0x98, +0x9c, +0xa0, at least [0x146324238] |
| LIGHT (0x14556c3c0, 0x14a501280) | 2 x (+0xa4), its `Range` (the reader 0x1423311c0 writes it at 0x142331410) |
| COLLISION (0x14556c668, 0x14231ec10) | infinite: a file with one never fails the first size test |

- PARTICLE: record +0x14 is `MaxScale` (0x14262da3d), +0x24 `Extents` (PROVEN 2026-12-26). Viewer: `rust/files/src/effect_size.rs`, `Smoke::thins`, off
  with `--still effects`; not for effects on joints or people. They do not fade (above).
- Part +0x188 is 1 (0x14ab4200c); it becomes 2 only for the first MODEL of the file (0x1424d5980 finds it, 0x14ab4f9da writes it).
  **Which one is the first (PROVEN, 2026-12-25):** the part list of ONE file (+0x88) is made group by group in the order of the names at
  0x146bdaec8 (Files, Models, Clothes, Particles, Decals, Lights, Collisions, Sequences; 0x142320a0d). `PropContainers` comes after them:
  each prop becomes a nested FILE part (name at 0x146bdafe8, 0x142321816). Then the list is sorted by kind (0x142321d06). 0x1424d5980 looks for the
  first of kind 2 (0x14ab4f9cb). So it is the first `Config` in `Models`; props and decals never count. A nested file has its own first.
  If the mesh of the first is not loaded, that part is infinite (0x14ab4f983, 0x14ab4f989 leave before the factor) and NO other gets the 2.
  Limit: the sort keeps the order of the file only up to 32 parts (0x142339f45); above that (at most 878 of 19,444 `.cfg`) another model
  can come first. Not worked out.
- Mesh box: that of the finest level that is loaded (0x1425984c0 copies level +0x70 and +0x7c, 0x14259856e to 0x142598593). No sphere and
  no bones. UNKNOWN: who fills level +0x70 and +0x7c from the file. INFERRED: a mesh that is not there counts as infinite.
- Factor (0x142326710 -> 0x14a4be910): product over the part's transformations. ORIENTATION (kind 0x14): size of Scale +0x3c x largest of
  +0x40, +0x44, +0x48. DAMAGE (0x0f): larger of StartScale +0x24, EndScale +0x28. DISTANCESCALE (0x17): larger of ScaleStart +0x20,
  ScaleEnd +0x24. Others 1. One with conditions (count +0x18) counts at least 1.
- A part that is null or of another base class keeps 0x7f7fffff and does not count for +0xb8; all others count.
  Those are the seven kinds above and nobody else: nine classes derive from the asked base class (0x14705dd38), these and two
  abstract ones (tables 0x14556ca08 and 0x14556cb90, whose function +0x88 only stops the program). An effect whose file is not loaded is
  endless too (0x14ab8783e, 0x14ab87844). So an object of lamps and smoke alone has a size and goes as a whole (PROVEN 2026-12-27).
  Counted over the 12,793 `.cfg` files that the game loads, all parts at once: in 413 the largest solid part is under 5 and a light or an effect is larger
  (most of them people, then lamps and carts), 41 more are 5 or larger without it, 227 have nothing solid (133 of those under 5), 644 are endless anyway.
  Example worked out for ViewDistance 4: `library/props/lamps/fire_basket_02_daynight.cfg` counts 0.28 without its light and 2.0 with it: gone from 32, or from 229.
- **People are small, and a file of nothing but people goes as a whole (worked out by this rule, 2026-12-27; not compared with a picture of the game).** A resident is 0.41 to
  0.42 long in the unit of the game, not about 1.8. `grammaticus_crowd_01.cfg` is one object with 25 models of its own; its first one, `resident_tier04_muscular_m_01`, counts twice:
  0.833. Looked at from 97.7 with a camera factor of 1.052 that makes 11.1 dots of the 12 that ViewDistance 4 asks for: the crowd is gone. Whole at 60, thinner at 80. This is no fault of ours.

### 3.3 Mesh level (29)

- 0x1424b60c0. Input: area on the screen, squared distance, picture size. Output 0 to 4, or 5 = not drawn.
- It goes through all five levels and keeps the last that fits. Level i fits when the area is below the mesh's own area
  [i - 1] and the squared distance is above table [settings +0x220][i - 1] x bias x bias. PROVEN: the table holds squares: tag
  `LODMinDistances`, `LOD0` to `LOD4` in `EngineSettings` / `ViewDistance`, each multiplied by itself at 0x1422a88b1 (reader 0x1422a8530).
- Level 5 (nothing) comes first when area x width x height x [0x1463239d4] is below +0xf4, but only for a mesh that is not bent along
  a line: its field +0x38 is empty (0x1424b614a). **What that field is (PROVEN 2026-12-27): the line, `SplineInstanceData` of the shipped
  constants_model.fxh.** 0x1424b5780 writes the 48 bytes that the card gets of a mesh, `ModelInstanceData` there: place +0 (from mesh +0x60),
  `SplineData` +0xc, rotation +0x20 (mesh +0x70), scale +0x28 (mesh +0x78). `SplineData` comes from this field: the number of the line in 24 bits and
  its marks above them (0x1424b5843 to 0x1424b5870), and all ones without it (0x1424b582b). 0x1424b5060 to 0x1424b50f2 compares its two ends with
  the marked piece of the map (`cSplineHighlightGrid`). 0x1424b59e0 makes every mesh without one (0x1424b5c77).
- So everything else is asked by its area, whether it stands or moves; no look at a skeleton or a sequence was found in it.
- +0xb8 of the settings forces a level; byte +0x1705 of the model manager [0x1472e7308] is the least level.
- 0x1424bccc0 takes another level that is loaded when the wanted one is not.
- **By which place and size (PROVEN, installed build, 2026-12-26):** 0x142597ee0 goes through a table with one row for each mesh: middle
  (model manager +0x15c0, +0x15d8, +0x15f0) and radius (+0x1608). 0x1425976f0 fills it: a mesh has its own PLACE (+0x60, not the middle of its box:
  0x142597921 to 0x142597979) and half the diagonal of its own box x its scale (0x14259797d to 0x1425979d8; box 0x1424c1ce0). Only a mesh on a line (+0x38, above)
  has middle and half size (0x1424ae200) of the box of the nearest `.cfg` object (kind 9) above it (0x142597a2a to 0x142597ae1). 0x1424bd290 writes the same two
  anew when a mesh has moved, and leaves out those on a line (0x1424bd390 to 0x1424bd535).
  CORRECTED 2026-12-27: the viewer took that field for the skeleton, and gave people the box of their file (`figure.rs`, `simpler.rs`).
- **How much of the picture that ball covers (PROVEN, installed build, 2026-12-27):** its middle in view space with z as an absolute value
  (0x1425981d0), then 0x14242e2a0 makes the rectangle around it: the whole picture when radius squared is above x² + z² (0x14242e2fb) or
  y² + z² (0x14242e32a); it is cut only at the near plane (0x14242e37a), NOT at the edges of the picture. Area = both sides multiplied x
  `LODBias` (+0xfc; 0x1425981f6 to 0x142598219). The squared distance goes from the camera to the place of the mesh (0x142598225 to
  0x14259824d). A mesh is asked again only when the area or the distance leaves the range that it had (+0x1620, +0x1638, +0x1650, +0x1668;
  0x142598240 to 0x14259827f). A ball that reaches the camera (0x142598288) means level 0 (0x1424b6248), but the test "too small"
  (0x1424b6158) comes before that. The same ball counts for both.
- **Two ways of a mesh into the picture (PROVEN, installed build, 2026-12-27).** 0x14a4b0260 chooses for each seen object in each picture:
  1. *It stays in the list:* the table above. 0x1424bc760 enters each mesh once (0x1424bc7ba -> 0x1425976f0), not while bit 7 of the object's
     +0x118 is up (0x1424bc78e). What stands still goes this way.
  2. *It is drawn anew* (0x14a4b0493 -> 0x1424adcf0 -> 0x1424ca3e0 -> 0x1424b45f0 -> 0x1424b4700): the level comes from 0x1424bc960
     (0x1424b4744), by the place of the mesh (0x1424bc9f6) and the size of its box; with level 5 it ends there (0x1424b4751). This way is taken
     when byte +0x7d1d of the object manager [0x1472e72d0] is 0 (0x14a4b02f9), with bit 0 or 1 at +0xc of the item (0x14a4b02ff, 0x14a4b0310),
     with 0x40 at the object's +0x118 (0x14a4b0326), while it is not all loaded (+0x44 & 0x200, 0x14a4b0333), or with +0xf0 & 0x20001c
     (0x14a4b0340). The byte is raised in 0x1425564a0 (0x1425566b3) for the game's own picture, unless one of the test switches
     0x460806B203A46 at [0x14746f0c8] +0x220 is on; a normal run has none of them.
  - Who raises the 0x40 on an ordinary object: a file that ANOTHER file holds and that plays a sequence (0x1424ceed0 at 0x1424cf126, and
    0x1424cec30 at 0x1424cedcc in each picture). A sequence is handed to all held files first (0x1424ce47e), then to the object's own.
    0x1424adcf0 takes the bit away before it asks again (0x1424addcb). Also what is lit up, being built or chosen: 0x1424b4110 raises it for a mesh
    whose kind of look (+0x6c) is not the usual 0x15 or whose draw values have +0x38 & 0x221A7FA0 (0x1424b4418 to 0x1424b4451), and while one of
    the changes of 0x1424bb7b0 goes on (0x1424b448a). Another kind of look needs bit 4 at +0x44 of the draw values and a colour with an alpha
    (0x1424bbf4c to 0x1424bbf61); an object that nobody marked has neither.
  - **What that means for a crowd (a MODEL with places in the `.bfg`):** 0x1424c1ce0 gives the box around ALL its places when its last argument is
    0, and with 1 the middle of that box with the size of ONE figure. The list asks with 0 (0x1425978cf), the other way with 1 (0x1424bca6b),
    and so does a mesh of the list that has moved (0x1424bd3b7). So the spectators of a stand, whose file is held by the building and plays,
    count as one figure where their group stands; a crowd that is an object of its own (the crowds of the quests) counts as the whole box.
    Limit of the viewer: a held crowd is one figure there also while nothing that the building holds plays a sequence; the game would take its
    whole box then. NOT CHECKED: whether a shipped building with a crowd is ever so.
    Viewer: `places.rs` `half`, used by `simpler.rs` and `models_117.rs`.
- **Riders and others who hang on something:** each held `.cfg` is such an object, with a matrix and a box of its own (0x1424af320 makes the
  matrix, then walks into it by 0x1424adcf0, 0x1424af573). So its mesh level goes by its OWN place and box. Only the distance by which people
  grow, +0xb4, is copied from the holder (0x1424af4ae to 0x1424af4cb). In Anno 1800 the level goes by the holder.

**Which material each part of a level has: `MaterialLODInfos` of a MODEL (PROVEN, installed exe, 2026-12-26).** A part of a level is what the
mesh file calls the number of the material of a group (0x14242a8b0, 0x14242a9b7); it is NOT yet the material.
- Reader 0x14a4b2540 (called by 0x142323ef0, slot 7 of table 0x14556cb90; name at 0x145569d70): one row for each level goes to +0x58..+0x60
  (0x14233a240). A row that is empty takes the list of the first one (0x14a4b26ba to 0x14a4b26d9).
- 0x142322c60 gives the row of a level (object +0x54, bits 28 to 30); out of range = none.
- 0x142627de0 makes the draw values of an object: as many parts as the row is long (0x142627ef7), without a table as many as there are
  materials (+0x40..+0x48, 0x142627efe). Material = `row[part]` (0x142627f33), without a table the part's own number (0x142627f3a). A number
  that is not in the list of materials: that part is not drawn (0x142627f51 to 0x142627f65). A part that the mesh does not have has 0
  indices (0x1426280ab); a part of the mesh beyond the row is never asked for.
- So a simpler mesh can have materials of its own (often one picture for the whole house). Viewer: `rust/files/src/level_materials.rs`.
- **The names of the slots in the mesh file are not compared in this step** (0x142627de0 takes only the number, +8 of a group in the file).
  Example: `public_roman_forum_fountain_fence.rdm` names its slots floor, wall, trims, statue04, socket, cutout, water, props. Of the 12 `.cfg` with
  "forum" or "fountain" in their path that use it, 10 list their materials in that order. Two do not (`shared/base/graphics/roman_celtic/buildings/public/forum/forum_01.cfg`,
  `.../ornaments/cultural/ornament_2x3_fountain_01.cfg`; found named in no settings file): there slot 7, the stone props, gets the water by its
  place, with us too (2026-12-27). **The loader does not change the number either (PROVEN, installed exe, 2026-12-27; job 52).** Mesh record reader 0x144dd7180: each group of 28 bytes
  becomes 12, and +8 is copied as it is (0x144dd75f4 `8B 45 E8`, 0x144dd75f7 `43 89 44 14 08`; 0x144dd4920 before it only turns the byte order).
  After loading, 0x14aff6f80 (called by InitLOD 0x1426218b0 at 0x142621963) sorts the groups by that number (0x14aff70bd) and asks the list of the slot names
  (+0x98 to +0xa0) only for its length (0x14aff6fe2). No name is compared on this way.
- The reader 0x142323ef0 is that of three classes: MODEL 0x1424be5c0 (table entry 0x145591140), CLOTH 0x14231d090 (0x14556d8b0) and DECAL
  0x14232afa0 (0x14556bd78).
- Counted over all loaded `.cfg` (2026-12-26), levels of meshes that stand still: 33,326 have the materials of the finest, 4,907 others of the
  finest, 3,502 one that only simpler meshes have, 34 have a part without a material.

**Which files the levels are, and what stands in for one that is not shipped:** [ANNO117-MODEL-RESOLVER.md](../resources/ANNO117-MODEL-RESOLVER.md), 2.

**The size of `unit_scales.xml` comes first (PROVEN, installed build, 2026-12-26).** 0x1424adcf0 copies the object's matrix, 0x1424adf33
makes the copy larger by the rule 0x1422f7770 (body 0x14a3d4550) with the distance at object +0xb4, and 0x1424adf99 hands the copy to
0x1424af320 for the object's parts. The entry of the table is the number at file data +0x144, 0x50 bytes each, from [0x1472e72d0] +0x7cc0
+0x40. The other caller, 0x14232c32f, is the step DISTANCESCALE of one part; it does nothing when that number is 0 or more.
**What grows with the distance also counts as large as it is drawn (PROVEN, installed build, 2026-12-27; it stood here as INFERRED):** the changed matrix
goes to the object's own parts by 0x1424ca3e0 (0x1424adf88) and to the files it holds by 0x1424af320 (0x1424adf99). The size test of the parts takes
the largest of its scales +0x1c, +0x20, +0x24 (0x1424ca591 to 0x1424ca5a3), and the ball of a mesh the place +0x60 and the scales +0x78, +0x7c,
+0x80 of the mesh (0x1424bd290, 0x1424bcaba), which are the changed ones. Viewer: `Tiny::grown`, `Look::grown`, `Living::grown`.

**How `+0xB4` is made and why an object is up to 10% farther (job 20, PROVEN, installed exe, 2026-12-26).** The per-object update
`0x1422E33A0` (called from `0x1422C0AE0`/`0x1422D2100`/`0x1424287A0`) gets the current box ball of the placed object through
`0x1424AE200` (`[rbx+0x10]` config, `0x1422E34A3`), then calls `0x14252FF40` and stores its return at `+0xB4` (`0x1422E3653`).
`0x14252FF40`: camera comes from the view entry at `[0x1472E7218]` index `+0x20` (position `+8/+0xC/+0x10`, factor `+0x698`); its
nearest-point distance is `sum(max(|camera - middle| - half_size, 0)^2)` (same nearest-point-of-box form as `unit_scale.rs far`), then
× `[view+0x698]` × `(1 + 0.1*r)` where `r = (low 16 bits of the integer mix of truncated middle x and z) / 65535`
(`0x14252FF6D..0x14253013A`; constants 0x1463238f4=0.1, 0x1463246b8=65535), returning at `0x14253016A..0x142530177`.
So the measured origin is the object's **current** box middle (world matrix; for a walking person it moves each tick), not its start; a
held or attached object copies `+0xB4` from its holder at `0x1424AF4AE..0x1424AF4CB` (0x1424AF320). The 0-10% lengthening is this
hash of the box middle's x,z, the same per-place rule as 1800's `0x141d14520`, and is already in the distance that the unit-scale rule
`0x1422F7770` (body `0x14A3D4550`, protected) receives at `0x1424ADF33`; it is not a separate island setting.

### 3.4 Drawing (26, 27)

- 0x142625ea0: for each pass a list of pipelines, in it a list of materials, in it meshes. The pipeline is set once. The root
  signature is set only when its pointer differs. The material is one number, sent only when it changes.
- 0x1426264b0: for each mesh its five level slots. An empty slot costs one compare (0x142626594). A slot has the list of its
  copies, 16 bytes each. For pass bits 0x10, 0x20, 0x2000, 0x4000, 0x10000, 0x20000 and 0x400000 the copies are
  put into a second list first (0x142338a30) and SORTED there by the address of their object (0x142685170). It is no filter, as this
  file said before.
- The bits by name (PROVEN: 0x1422aca10 registers each starter function with its name, the starter puts the bit in edx). Order of the
  passes: `ANNO117-RENDER-CORE.md`.

  | Bit | Pass | Bit | Pass |
  | --- | --- | --- | --- |
  | 0x1 | Model Depth (G-Buffer) | 0x800 | Model (forward) |
  | 0x2 | Model (G-Buffer) | 0x1000 | Model before decals (forward) |
  | 0x4 | Model Water Cutout (G-Buffer) | 0x2000, sorted | Model decals (forward) |
  | 0x8 | Model before decals (G-Buffer) | 0x4000, sorted | Model Streets (forward) |
  | 0x10, sorted | Model decals (G-Buffer) | 0x8000 | Model Shadow |
  | 0x20, sorted | Model Streets (G-Buffer) | 0x10000, sorted | Transparent Models before Water |
  | 0x40 | Model (Forward PreZ) | 0x20000, sorted | Transparent Models |
  | 0x80 | Model before decals (Forward PreZ) | 0x40000 | Model Reflection |
  | 0x100 | Model decals before decals (Forward PreZ) | 0x80000 | CutOut |
  | 0x200 | Model decals (Forward PreZ) | 0x100000 | Terrain Shadow |
  | 0x400 | Model Streets (Forward PreZ) | 0x200000 | Transparent object Reflection mask |

  0x400000 (sorted) is "Render Model Outline Mask" (0x1422aec00 -> 0x142624f80). So the sorted ones are decals, streets, see-through
  things and the outline mask. The others may be drawn in any order.

- **Which material goes into which pass (PROVEN, 0x1424b5cb0, jump table 0x1424b603c by ShaderID 2 to 32, 2026-12-26).** **[Job 206, confirmed 2026-12-30: registration order `0x1422aca10` and pass selection `0x1424dd6f0` re-read; ShaderID 6 branch `0x1424b5e2d` uses `settings+0x13c`, `+0x75` bit 0x20, `+0x76` bit 1; exact `+0x76`/`+0x5e` struct mapping remains a lead; see ANNO117-06-SHADERS.md "Job 206".]** What is drawn without depth has:
  6 -> "Model decals" (0x10 / 0x2200), or with bit 0 at +0x76 of the material (`RENDER_BEFORE_DECALS`, reader 0x1424b2f50) "Model decals before decals"
  (8 / 0x1100, at 0x1424b5ec6); 19 -> "Model Streets" (0x20 / 0x4400, at 0x1424b5ee0); 2, 9, 26 -> "Transparent Models" (0x20000); 4, 5 -> 0x180000; 7 ->
  0x220000. 8, 18, 20, 24: solid and 0x48000, or "before decals", or see-through with bit 20h of +0x75. 11, 12, 14: see-through or solid. 21, 22, 23, 25, 27:
  solid. 28 to 32: solid or 0x20000. 3, 10, 13, 15, 16, 17: none.
- **The ground pictures of a DECAL (PROVEN, 2026-12-26).** 0x1424dd6f0 (its table: 0x14558ff10) says in which passes one is drawn: "Decals before Streets" (1 or
  14h) or "Decals after Streets" (2 or 28h) by `test byte ptr [r8+9],1` (0x1424dd755); which of the two numbers, settings +0x13c says. The bit is written by 0x14256b230 (0x14256b489,
  0x14256b48d) from its fourth value; its only caller 0x14a4d3050 is protected code, so that this value is the tag `OnStreets` (+0xB4, reader
  0x14232afa0) is INFERRED from the name of the pass and from Anno 1800, where it is proven. Type 1 -> "Vehicle Track Decals" (0x40, 0x1424dd73a). Types by the
  table 0x1455916f8: 0 Terrain, 1 Vehicle, 2 Terrain-Baked. Order of all: before decals, Decals before Streets, Model Streets, Decals after
  Streets, Model decals, cloth, Distance Cluster, Vehicle Track Decals, then water and see-through things.
- **Of two ground pictures of one pass the one that stands first in the file lies on top (2026-12-27).** PROVEN: the key is the address of the material, then
  `((type * 2 | OnStreets) << 2 | [+10h] & 3) << 3` (0x1424dd6b0); the job 0x1426771b0 sorts by it, rising (0x142677359, 0x142677361). Materials come from
  a stack of 64, each 98h bytes, put on in rising order (0x142692fb0), the last one taken (0x14258f7b8). So the material made first is drawn last. PROVEN: a material is made inside the reader of its own MATERIAL entry (0x14ab326b0, 0x14ab327bc -> 0x1424b1460 -> 0x14258f630), so in the order of the f **[Job 250, confirmed 2026-12-31: 64×0x98 pool alloc 9736 B, ascending push, last pop, index `+0x90=((end-begin)>>3)-1` at `0x14258f7df` (creation order 0,1,…); "first made highest address" proven within one fresh 64-block; across refill blocks INFERRED/UNKNOWN; see `docs/shared/fixes/particles-and-effects.md` Job 250]**ile. INFERRED, for what is left of it:
  that they are made in the order of the file, out of one fresh block. The files: `forum_01.cfg` has the flower mosaic of 4.8 m before the mosaic of 8 m whose
  middle is only filling; so do `forum_01_skin_01`, `forum_02_skin_01`, `coliseum_ruins_01`, `roman_river_blocker_01`; `military_armor.cfg` and
  `heavy_iron.cfg` have the large one first. In the latter the small one is a forgotten square of 1 m with `default_model_diffuse`: this rule would hide it (the pictures of the building are the same in every dot, so nothing of it was seen before either). `roman_celtic/.../military_armor.cfg` (4K pictures, 2026-12-27) shows bare earth in the yard by this rule and no paving: its earth stands first and is opaque there, both have OnStreets 0, while the `roman` file has the paving in the later pass (OnStreets 1). Not compared with the running game. Viewer: `Turn::first_on_top` in `files/src/material.rs`, not installed yet.
- **Ground pictures lie under all ordinary models (PROVEN by the order of registration in 0x1422aca10, 2026-12-27).** G-Buffer: Terrain Depth, CutOut, Model Depth, Terrain,
  Model before decals (0x1422acb55), Decals before Streets (0x1422acb74), Model Streets (0x1422acba7), Decals after Streets (0x1422acbc6), Grass, and only then Model
  (0x1422acdd6), Model Water Cutout, Model decals (0x1422ace26), Cloth, Distance Cluster. So the 0.2 m by which decal_pbr.fx:396 pulls a picture to the camera win
  against the terrain and models with `RENDER_BEFORE_DECALS`; an ordinary model draws over it afterwards. That needs pictures without a depth of their own:
  sbDecalDeferred (decal_pbr.fx:751) and sbModelStreets (model_street.fx:262) have ZWriteEnable FALSE. sbDecalDeferredPreZ (:770) writes one, with the velocity;
  bit 0x100 of 0x1424dd6f0, set when +0x74 is not -1, is INFERRED to be its pass (pictures on something that moves). Not looked at: the forward way, where
  TerrainDecalForward writes a depth in a second pass (:924). The metres are multiplied with cDepthBiasFactor, 1.0 in the ordinary view
  (`ANNO117-EFFECT-BINDING.md` 6.5), and divided by how much the camera looks down (`functions.fxh:1457`). *Viewer (in the project since v0.0.10):* `Renderer::ground_first`,
  `files/src/nearer.rs`.
- Counted over all 19,444 `.cfg`: 4,311 DECAL (Terrain 1: 3,153, 0: 1,006; Terrain-Baked 1: 74, 0: 47; Vehicle 1: 31); `RENDER_BEFORE_DECALS` is on in 579 of
  65,306 materials that name it (553 of ShaderID 6, 26 of 8); ShaderID 19: 423 materials, 32 files have one and a DECAL. 316 files have a DECAL and a plate or
  street part; in 56 of them a plate comes first. *Viewer:* `Turn` in `rust/files/src/material.rs`.
- `Model Shadow` is the pass that takes the other way (0x1422ae72b sets byte +0x120), see the next point.
- Buffers are bound once for each mesh group, then 0x1426269c0 draws it. Number of copies = copies x places
  (`imul` 0x142626b71 and 0x142626c4d). Places = list +0x120 to +0x128 of the config, 64 bytes each (0x142626536), else 1.
- 0x142626c90 is the other way, taken when byte +0x120 of the pass is set: draws whose number the card decides (PROVEN). For each valid
  copy it writes 64 bytes (`ModelCullObject` of `model_culler.fx`): the copy's draw values (+0x44, +0x48, +0x4c), the box of the mesh
  record (+0x7c and +0x88; WRONG, 2026-12-27: "of the group, wider by material +0x18c when material +0x164 is not 0": +0x164 and +0x18c are of the model's config, a
  crowd's places and its reach, see 3.5 point 2), number of the draw, place in the output,
  `EntityCount`, `VolumePartition`. Then one indirect draw per group and level, 20 bytes each (0x1426270eb).
- `VolumePartition` is 0 unless settings +0x188 is on; then +0x18a means all objects and +0x189 those of config kind 4 and 6. All start
  as 0 (0x1422a7f78). 0 means: not drawn into the last shadow part when that one is for fog light. **Exact rule (PROVEN, installed exe,
  2026-12-26):** in 0x142626c90 `r12d` is 0 during the test (zeroed at 0x142626d06; incremented only per written copy at 0x142626f9a), so
  `cmp byte [settings+0x18A],r12b` and `[+0x189],r12b` (0x142626e89..0x142626ea4) are plain non-zero tests, not a copy index.
  `VolumePartition = (settings+0x188 != 0) && (settings+0x18a != 0 || (settings+0x189 != 0 && kind==4 || kind==6))`, where kind is
  config +0x38: 4 = trees, 6 = rocks (names from the path, see 3.3 / data-loading-speed). Thus Shadow level 0/1 (+0x188=0): 0 for all and
  no extra fog part; level 2 (+0x188=1,+0x189=1,+0x18a=0): 1 only for trees and rocks, 0 for every other object; levels 3/4
  (+0x188=1,+0x189=1,+0x18a=1): 1 for every object. At levels 2-4 one more part is counted (0x1425e581f/0x1425e5829): max parts 2/2/4/5/5;
  `model_culler.fx:203` skips objects with partition 0 only in that last (volumetric/fog light) part.

  **Correction, 2027-01-02, Drawing (Codex desktop, GPT-6, effort unknown,
  user label Astra Extra High).** WRONG above for the ordinary maximum and
  the grouping of kind 6. The increment precedes the clamp (`0x1425e5829–583c`,
  find `3B C8 44 0F 47 F0`), so the maxima are 2/2/3/4/4. The zero in r12d
  is copied from r9d. The +0x189 branch requires that byte for **both** 4
  and 6. The kind comes from a node found by walking links. See
  [Shadow, which object qualifies](../runtime/ANNO117-ENGINE-SETTINGS.md#shadow--input-0x60-written-by-0x14a1ebad0-protected-part)
  for the current tests, byte patterns and viewer gap at High.

**How equal parts become copies (PROVEN, 2026-12-25).** The lists are kept from picture to picture; only changes are entered.

- One list per pass, 24 of them: model manager [0x1472e7308] +0xe40, 0x48 bytes each. 0x142627de0 enters an object: for each material of
  its level (table of the level: 0x142322c60) and each pass of that material (bits from 0x1424b5cb0).
- Three nested tables, found by a hash of an address (0x1426855a0, 0x1426858d0, 0x142685b30):
  1. the shader variant for that pass: (material +0x60) +0x40, 0x18 bytes each, first field;
  2. the material's object (material +0x60);
  3. the MODEL of the file (object +0x10). So only the same part of the same `.cfg` is joined, not every use of the same mesh.
- Below it five level slots of 0x40 bytes. A slot holds the copies (+0x18, their number +0x30) and the numbers of the mesh's material
  groups (+0x38 to +0x40, each once).
- A copy is 16 bytes: the object and the number of its "valid" bit (bits at manager +0xdf8). The draw skips a copy whose bit is off
  (0x142626a01). -1 = always valid; those come from list +0x15a0 and the others from +0x1588 (0x1425965a0).
- Change of level: 0x1424b6290 -> 0x142597e20 clears the old bit, takes a new one and orders one new entry in +0x1588. The old copy
  stays, invalid. Level 5 gets no new entry.
- At the end of a picture (0x142596fb0 -> 0x142627630) one job per pass (0x142627d40 -> 0x1426281d0) throws out the copies whose bit is off;
  after that the freed bits may be used again. An empty group is kept for 100 pictures (0x14262828f) before it is deleted.
- New entries are worked off in jobs of 500 (0x1426279c0), each into its own tables, which 0x142629310 then joins.
- INFERRED: 0x1424b9630 with manager [0x1472e7270] is the separate list for ray tracing (texts beside it).
- For us: group by pass, shader variant, material, model, level; keep the groups; touch them only on a change.

**One mesh, many places: the whole way (2026-12-26; instructions read in the installed exe unless said otherwise).**

1. File: the mesh is kept once for each path (table manager +0x7d8, 0x14259743c), first only its coarsest level (0x14ae686d4; `ANNO117-01-CONTAINER.md`, 7).
2. Card: corners and indices of all meshes lie in a few shared buffers (pages of 32 MiB, 0x1425957b3). A material group of a level is 12 bytes
   {first index, number of indices, ..} in the list +0x60 (0x142626ad4, 0x142626af4).
3. Place: an object has no corners of its own, only three numbers: +0x44, +0x48, +0x4c. The shader takes from them the key of the row in
   `cInstanceDataBuffer` (`UnpackModelInstanceDataKey`, `model_culler.fx`), where its matrix is.
4. List: the tables above; an entry is made when the object appears or changes its level, not for every picture.
5. Picture, 0x1426269c0: each valid copy writes 16 bytes into the buffer of the pass (+0x100, counter +0x10c): +0x48, +0x4c, then +0x44 / 2 with
   its lowest bit turned over as the highest (0x142626a22 to 0x142626a65), then 0.
6. Draw: two numbers go to the shader, the first copy and the number of the material (+0x168) (0x142626b29 to 0x142626b65); then one call for the
   group: number of indices, copies x places, first index (0x142626b83 to 0x142626bae). Shadows: 3.5.

**Ours, read in `rust/render` and `rust/app` on the same day.** The table of looks and many draws in one command are there (`table.rs`), so fewer draws
gain little for the processor. What copies would save is corners on the card, memory, and the work of writing each place out while an object is opened.

- There already: a block with copies (`scene::Block::copies`, one row of four numbers each: joint .. place), its look by the row (`Rows`), one
  draw for all (`Command::copies`), each copy a thing of its own for the sorting (`reach.rs`).
- Missing: `Model::add` writes the corners of each place in world space; it would have to keep the mesh once and give a matrix for each place.
  CORRECTED (2026-12-26, read in `scene_skinned.vert`): the row of a copy can do that already. Its first number shifts the
  bones, so each copy can have a matrix of its own (`bone`), and its fourth names a place that has turn and size (`to_place`);
  the third is its piece in the exploded view. The shaders need no change for it.
  `rust/render` would need a small one (not built, see row 27): `Alike::sort` counts a copy as anywhere, and `Round` knows a block by its first corner. The
  corners of each place stay in the program, as clicking, breaking and the exploded view read them: only the card saves.
- In the way, as they are kept for each corner or triangle of a place: `tints` (colour by a map), `sways` (wind), holes and `cuts`, logos,
  `runs` (which part a triangle is of: choosing, breaking, exploded view, slices), `Alike::sort` (a block with copies may be anywhere, so decals
  that lie on each other may not be joined). These have to stay written out, or need a number for each copy.
- Looks that differ from place to place (lit windows, palette colour, shade of a prop) split a group, as another material does in the game.

**Shadows use a coarser mesh (PROVEN, 2026-12-25).** Way of entry by jobs, 0x142628ee0 (0x142627de0, with one level for all passes, is
used only when byte +0x3bc of [0x14746f0c8] is 2 = an off-screen render-target scene picture, PROVEN 2026-12-26, see 3.4 "Switch 1"):

- The object is entered twice: for `Model Shadow` (mask 0x8000) with level + shadow step, for all other passes (mask 0xff7fff) with level +
  picture step. Neither goes beyond the coarsest level the mesh has (its first word, bits 3 to 5).
- PROVEN: the config kind (+0x38) is a word in the path of the .cfg, set by 0x14abb0b80 (words 0x14556deb0, tree words 0x14556de70):
  1 marshveg, 2 grass, 3 bushes, 4 trees, 5 a tree with a tree word, 8 plants. So only plants cast a coarser shadow, never a building.
- Object of config kind (+0x38) 1 to 5 or 8: shadow step = [0x1472e7250] +0x837c, copied from settings +0x164 (0x14aecd3c2); picture step =
  +0x8378. Read settings +0x164 from the instruction 0x1422a7f28 (its last four bytes); no file or menu that changes it was found.
  +0x8378 starts as 0 (0x14aecc87f) and nothing that changes it was found.
- Other kinds: shadow step = [0x14746f5e0] +0x220 (the constructor sets it to 0, 0x14af2f5d4), picture step 0.
- Read a second time in the pseudo code that the user sent (0x142628ee0, 0x14abb0b80, 0x14a1ebad0; 2026-12-26), all as written here: word number 5
  (an empty one) is skipped and is given to trees with a tree word; the first word found counts; the step by the level of Shadow is 2, 2, 1, 1, 1.
- Whose kind counts (PROVEN, 2026-12-26): from the drawn part itself up its parents (+8) to the FIRST whose virtual slot +8 returns 9 or 0
  (0x142628f20 to 0x142628f42); of that one the config at +0x10, and its +0x38 (0x142628f52, 0x142628f5f). None, or no config: 0x14262903a.
- Which classes return 0 and 9 (PROVEN, installed exe): the file-root scene-node classes: `0x145590e20` slot +8 = `0x140394c00`
  (`xor eax,eax; ret`) and `0x1455913e0` slot +8 = `0x14050c810` (`mov eax,9; ret`). The FILE scene-node class `0x14556bfb0`
  slot +8 = `0x1403d4d80` returns 1 and does not stop the climb.
- A file inside another goes by its OWN kind (PROVEN, installed exe): FILE config +0x18 slot (`0x14232d330`) loads the config
  named by FileName (`+0x60`) through `0x142557d40` into `+0x80`; on load `0x14abb0b80` sets that nested config's `+0x38`
  from the nested .cfg path. `0x14232c7a0` makes the nested scene node with `0x142557600(manager, nested kind, nested config,
  parent = FILE node)` and stores it at FILE scene node `+0x30`. A part inside the nested file climbs to that nested file-root
  scene node (slot +8 returns 0 or 9) before the outer FILE node, so `0x142628ee0` reads the nested config's own `+0x38`.
- In the viewer (`rust/app/src/stills.rs`): each part takes the step of its own .cfg or .prp. Checked again in the exe: the three slots, FILE's
  0x14232c7a0 and 0x14232d330.

**How a part gets into the drawing lists: 0x142628720 (PROVEN from its code, installed exe, 2026-12-26; pseudo code sent by the user).** The one function
through which 0x142628ee0 enters an object. Inputs: the object, the mask of passes, the level.

1. An object without a model (+0x10) is not entered (0x142628758).
2. Per part of that level: its passes = 0x1424b5cb0 (object, level, part) AND the mask that was handed in (0x142628851). 0x142628ee0 hands in 0x8000
   (Model Shadow) with the shadow level and 0xff7fff with the picture level when the two differ (0x142629002, 0x142629016), else 0xffffff once (0x14262902a).
   So only Model Shadow gets the coarser mesh, `CutOut Shadow` does not.
3. The material of the part: the table of the level gives its number (0x1426288a5), the list at model +0x40 the material; without one, or without a
   shader (+0x60, there +0x78), nothing is drawn (0x1426288ce, 0x1426288ea).
4. For each of 24 passes that is on (0x142628900 to 0x142628e74): 0x14259b720 turns the pass bit into the number of the shader variant. The group is
   looked for by shader variant, then shader, then model (three tables, key FNV-1a), then the level (0x40 bytes each).
5. The group has the parts (+0x38, sorted), the objects (+0x18, 16 bytes each) and a counter (+0x30). When group and part are there, the entry goes into
   the next place already made (0x142628c45); else everything missing is made and the object put at the end (0x142628c5f to 0x142628e41).
6. +0x50 of a group is the size of one entry: 0x142627490 takes the length of the corner numbers of that part in 4 bytes, times 2 (0x1426274d3 to
   0x1426274e0). Its sum per pass is kept (0x142628c51, 0x142628e27). INFERRED: triangles or bytes to draw; who reads the sum was not looked up.

What this means for us: the state of a part is not asked here; it is in the flags of the object. Parts of one level, material and model are drawn as one
group in every pass, which the viewer does by its table of draws.

**Bones (40; PROVEN, 2026-12-25).** 0x142529320 moves the clips on (0x142528350), and sends the lists to the card. The lists are made by
0x142526580: every figure of the present session, with NO test whether it is in the picture. A figure is left out only when its entry
(0x30 bytes) has -1 at +0x28 or no bone slot at +0x24 (0xfffffff). It costs the processor 32 bytes per figure (0x142527c62) and 16 per
bone and clip (0x142527cb6). The card then runs two steps, in groups of 32 (0x1426258cd, 0x14262594f).

**The whole pass `animation.fx` (PROVEN 2026-12-26, installed exe and shipped source).** Step "Compute Animations", number 0x10, is entered by
0x1422aca10 (0x1422aca2e to 0x1422aca51) with 0x1422ae250, which jumps to 0x1426254e0. A = the animation manager [0x1472e71f0],
M = [0x1472e7308]. In order:

1. Nothing is done when the shader was not made (+0x10), or when there are no samples (A+0x8ac), no figures (A+0x8a8) and no places to
   invalidate (M+0xd60..0xd68, 16 bytes each) (0x142625506 to 0x142625530).
2. The buffers are bound (0x14262556e to 0x1426256aa). Slots of the shader object, named by its constructor 0x142625a70:

   | Buffer | Slot | From |
   |---|---|---|
   | `cKeyFrames` | +0x20 | A+0x140: frames of all clips, 16 bytes a joint (ANNO117-01-CONTAINER.md, 11) |
   | `cBlendCommands` | +0x28 | A+0x890: 32 bytes a figure |
   | `cSamplingCommands` | +0x30 | A+0x860: 16 bytes a joint and clip |
   | `cSamples` | +0x38 | A+0x830: made on the card |
   | `cSkeletons` | +0x40 | A+0x800: 16 bytes a joint: rest pose, and how far back the parent is |
   | `cCurrBoneMatrices` | +0x48 | M+0xd80 [M+0xd78] |
   | `cLastBoneMatrices` | +0x50 | M+0xd80 [M+0xd78 xor 1]: the two change places |
   | `cStompLocations` | +0x58 | M+0xd90 |

3. `cbAnimationCommands`, 12 bytes (0x1426256b5 to 0x1426256de): A+0x8a8 figures, A+0x8ac samples, count of places to invalidate.
4. Both matrix buffers are made writable (state 5, 0x1426257e6 and 0x1426257fe).
5. Technique 2, `StompMatrices`: (places + 31) / 32 groups. Left out when byte +0x3bc of [0x14746f0c8] is 2, or there are none.
6. Technique 0, `SampleCurves`: (samples + 31) / 32 groups (0x14262591c), then a barrier on `cSamples` (0x142625938).
7. Technique 1, `BlendBones`: (figures + 31) / 32 groups (0x1426259b9), then a barrier on `cCurrBoneMatrices` (0x142625a01). 6 and 7 are left out
   when byte +0x155 of [A+0x70] is 0 (UNKNOWN what it is).
8. Both matrix buffers become readable again (state 0x14, 0x142625a19 and 0x142625a36).

What the processor writes (0x142527ac0, for each figure entry E). A blend command: clips E+8, first joint E+0x20, joints E+0x2c, first
matrix E+0x24, first sample from the counter A+0x7f8 (0x142527af7), number of the object E+0x28, two zeros. A sample for each clip and joint:
first key = joint's track x frames of the clip + first frame of the clip (0x142527db9), or 0xffffffff for a joint without a track; number of
the sample; weight; place in the clip in frames. One empty sample stands in for a figure whose clip is missing.
Place = the time played, less whole rounds, divided by the length of a frame in ms (clip +0x18); after the last round it stays at the
end (0x142528539 to 0x14252858e, kept at +0x100 of the channels, sent to +8, `FrameIndex`). The weight is at +0xd0 and goes to +0xc.

For the viewer: no test for being in the picture; the order is samples, blend, chain of parents, rest pose. OpenGL 4.3 has all it needs
(compute shaders and storage buffers).
**The list at M+0xd60, its pool, and both switches (PROVEN 2026-12-26, installed exe and shipped source).**

*What the list is and where it goes.* M+0xd60..+0xd68..+0xd70 is a vector of 16-byte records `{uint Offset; uint Size; uint64 pad = 0}`
(pushed with 0x1424395a0; empty after the manager's constructor 0x142594710 at 0x142594b10..0x142594b1e). M+0xd90 is the GPU structured
buffer bound as `cStompLocations` (slot +0x58). 0x142596c90 sizes it by 0x14259ad80 (count rounded up to a multiple of 0x400 records,
at least 0x400, 16 bytes each: descriptor words 0x14259ada8..0x14259adcb; rebuilt only when capacity < count) and, while the list is not
empty, uploads the CPU vector to it: device vtable +0x138 with rdx = M+0xd90, r8d = 0, r9 = M+0xd60, bytes = (end - begin) & ~0xF, stack
[rsp+20] = bytes, [rsp+28] = 1 (0x142596cfa..0x142596d2d), then barrier +0x1D8 on M+0xd90 (0x142596d33..0x142596d43).
`csStompMatrices` (animation.fx:320-333) writes `FLT_NAN` into `cLastBoneMatrices[Offset + i]._m00` for each record; `GetLastBoneMatrix`
(functions_skinning.fxh:83-104) tests `isnan(boneMtx._m00)` and returns the current matrix instead: zero movement for those bones in the
first picture after a slot was handed out, moved or taken away. **[Job 288, confirmed 2026-12-31: lines 83-104 in today's installed functions_skinning.fxh; the `isnan` test at 96-101 returns `GetCurrBoneMatrix` (not a weight-sum-0 guard); portraits skip `lastWorldMtx` at model_common.fxh:130-134 via `GCF_PORTRAIT_PASS`.]** The list is empty at the start of a picture and cleared at its end by
0x142596fb0 (0x142597035..0x142597056: end = begin), the same end-of-picture method that drops the old draw copies above.

For the viewer: the renderer chat builds the smoothing over several pictures now (2026-12-26), which asks where a corner was before; then this
list matters: joints without a last matrix count as not moved for one picture. Checked again on 2026-12-26: the sending (0x142596cfa), the clearing (0x14259704f), and that with picture kind 2
(`cmp byte [rax+3BCh],2`, 0x142596edc) nothing is given as the last joints (0x142596eed).

*Who gives the slots and fills the list.* The bone-matrix ranges come from the pool at M+0x80: 0x1422f9d30(pool, &pair, count) returns
`{uint token; uint offset}` (offset = first matrix, the second dword of the pair) and 0x14259aa80(handle) gives it back. A model object
keeps its handle in the qword at +0x40/+0x44: +0x40 = token, +0x44 bit 0 = holds a slot, bits 1..28 = offset (0x0FFFFFFF = none;
0x1424bc6e2..0x1424bc705). The list is filled at three places, all in this model-object code:

1. 0x1424b67b0 (called by the mesh-level change 0x1424b6290 at 0x1424b6567; 0x1424b6290 is called from 0x1424bc830, 0x1424bccc0 and
   0x1424bd810): only when the kind-9 .cfg object found through the +8 chain has `[object+0x118] & 0x30 == 0x20` (0x1424b684a..0x1424b6854)
   and the two levels' bone counts (`level+0x88`) differ. It frees the old handle (0x1424b6890 -> 0x14259aa80), takes a run the size of
   the new level's bones (0x1424b68b0 -> 0x1422f9d30), pushes `{offset, bones}` at 0x1424b68d5, stores the new handle in +0x40/+0x44
   (0x1424b68ee, 0x1424b68f3), and if model id +0x30 has a clip channel in A+0x98..+0xa0 (0x248 bytes an entry) orders work 2 in A+0x7e0
   (0x1424b69bc).
2. 0x1424bc460 (called by 0x1424bc430 = model vtable slot 0x1455910c8; by the message handler 0x1424b8650 on message 0x44 at
   0x1424b86e6; and when a mesh goes, 0x142666e30 at 0x142666f50): needs +0x44 bit 0; takes the level bone count (`level+0x88`, level
   index = smaller of `(object+0x54 >> 28) & 7` and `(word[levelArray] >> 9) & 7`, both < 5; `levelArray` = `[[object+0x10]+0x150]`),
   takes a new run (0x1424bc515), pushes `{new offset, bones}` at 0x1424bc53c, writes the new handle into +0x40/+0x44 and sets bit
   0x800000 of +0x50 (0x1424bc54f..0x1424bc57f), orders work 0 in A+0x7e0 (0x1424bc5d0), then, if the level selected by
   `(object+0x54 >> 28) & 7` exists, has +0x18 != 0 and the offset is not 0x0fffffff, pushes a second record `{offset, [level+0x88]}`
   with the same offset at 0x1424bc63d.
3. The matching give-back 0x1424bc650 (message 0x44 at 0x1424b8667, 0x1424bc720 at 0x1424bc749, mesh gone 0x142666f38) orders work 1 in
   A+0x7e0, calls 0x1425ce1a0 for +0x5c & 0xffffff when it is not 0xffffff, frees the handle (0x1424bc6fa -> 0x14259aa80) and sets the
   offset in +0x44 to 0x0fffffff.

- 0x1424b8650 is the model object's message handler (vtable slot 0x1455910a8): message id at +2. Id 0x44 gives the bone slot back
  (0x1424bc650), calls 0x1424bb740, the base handler 0x1423258c0, then loops the sub-objects `[+0x20]` count `[+0x28]` calling their
  vtable +0x90 with the message (0x1424b86c0), calls 0x1424bb490, then takes a new slot (0x1424bc460). Ids 0x52, 0x53, 0x54 and 0x55
  only set bit 0x800000 of +0x50 (0x1424b869c). 0x1424bc720 is vtable slot 0x1455910d0: releases the index in +0x18 & 0xffffff through
  0x142562430, marks it 0xffffff, gives the slot back and calls 0x1424bc830. Who sends message 0x44 and who calls those two virtual
  slots is still UNKNOWN (no direct call sites).

*Who reads the last joints.* `cLastBoneMatrixBuffer` is declared in constants_skinning.fxh:19 (the second of the pair M+0xd80
[M+0xd78 xor 1], bound for the model shaders at M+0x1718 by 0x142596c90; the current buffer goes to M+0x1710):

- functions_skinning.fxh `GetLastBoneMatrix`: per bone by `GetBoneMatrixInternal` with the same weights as the current matrix; the index
  comes from `perFrameData.z` (`UnpackLastBoneMtxIndex`, model_base.fxh:487; 0xFFFFFFF = none -> current; NaN `_m00` -> current). **[Job 288, confirmed 2026-12-31: today's `functions_skinning.fxh` `GetLastBoneMatrix` 83-104, `GetBoneMatrixInternal` 108-196; weight sum/divide at 122/124 has no zero-sum guard; see animation-and-feedback.md ## Job 288.]**
  Called from model_common.fxh:133 (model_pbr.fxh -> model_pbr.fx and the fx that include model_common: model_vat2/vat3, glass, hair,
  skin, street, water, decal, ocean_decal, icon, decal_pbr; skipped when `GCF_PORTRAIT_PASS` is set: lastWorldMtx stays 0),
  model_lowpoly.fx:74, model_tech_artist_footer.fxh:53 (model_tech_artist_01..04, example) -> `lastPositionWS`/`lastNormalWS`, the
  movement vector of the pixel between two pictures. model_culler.fx, model_cutout.fx and model_frame_cycle.fx include
  functions_skinning.fxh but call only the current-matrix functions.
- ghost.fx `GetLastBoneMatrixGhost` (98-115, reads the buffer directly, one bone, no NaN test) at 1564 in `vsCollapseExplode`.
- functions_raytrace_model.fxh `GetBoneMatrices` (121-161): `prevMtx` summed from `cLastBoneMatrixBuffer[boneOffset+index]` (no NaN
  test; no bone sets prev = curr), for the ray-tracing fx that include it: pathtrace, process_mesh, raytrace_ao/gi/mesh_build/
  reflections/test.

*Switch 1, `[0x14746f0c8]+0x3bc` = kind of picture (PROVEN).* Byte. Written by PrepareNextFramePass 0x1422b85c0 (0x1422b85d9:
`mov [rbx+0x3bc], dl`) from the argument of BeginFrame 0x1422cb300, and set back to 0 at the end of the picture in 0x1422b9220
(0x1422b988b; EndFrame 0x1422cb690). Values seen:

- 1 = the game's own picture: recorded by the game frame builder 0x14046e630 (0x14046ec66..0x14046ec72, r8b = 1) through 0x1422cf1b0
  (command stream, replayed by 0x1422c0ae0 -> 0x1422cb4b0 -> 0x1422cb300).
- 2 = an off-screen render-target scene: 0x140b3faf0 (method +0x18 of interface table 0x1454cfa08, set up in 0x1492e2d30
  "RenderTargetSceneCreate") -> 0x1492ed480, r8b = 2, index `[this+0x130]`, name `scene_rtt_{}` (0x1492ef0e0); same command stream.
- 0 = the direct BeginFrame of 0x1424287a0 ("GENERATE_IMPOSTOR_ATLASES", edx = 0 at 0x142428ab1..0x142428aba).

With 2 the animation picture avoids history: StompMatrices is left out (0x14262580e), the model side binds no last-bone buffer
(0x142596eed sets rbx = 0 for binding object M+0x1718) and does not swap M+0xd78 (0x142596497..0x14259649e, inside 0x142596370), the
ambient grading takes one LUT (E26), TAA takes its alpha variant, and the shadow side uses one level for all passes (3.4 above). That is
why a render-target picture can leave the shared bone buffers alone: its newly taken slots are not stamped into the last buffer and the
current/last pair is not turned.

*Switch 2, `[effect+0x155]` = the effect's passes are prepared (PROVEN).* A+0x70 is the animation.fx effect object (the animation
manager constructor 0x14ac82280 zeroes +0x70 at 0x14ac8233b and registers itself at [0x1472e71f0] at 0x14ac82556); its technique
vector sits at +0x38..+0x40. 0x1424e9790(effect, technique) selects technique n on device+0x1B0 only when none is selected and the
technique has passes (+0x30..+0x38); 0x1424e9870 activates pass 0 of the selected technique on device+0x1B8 (its vtable +0x28), and
0x1424e9950 ends it; 0x1424e9830 clears device+0x1B0. PrepareEffect 0x1424e8bd0: if +0x155 == 0, calls vtable +0x20 of every pass
(technique+0x30..+0x38) of every technique (+0x38..+0x40) and stops on the first false (leaving +0x155 = 0); then calls vtable +0x20
of each item of effect+0x110..+0x118 and sets +0x155 = 1 (0x1424e8c71). It is cleared at 0x1423b3ecf (0x1423b3e50) and 0x1423baf8b
(0x1423baf30) (with +0x157 = 0, before the effect is rebuilt), swapped between two effect states by 0x1424e7dc0 (from 0x1425e2030),
and copied whole by 0x14276c910. Callers of 0x1424e8bd0: 0x1423b3e50, 0x1423baf30, 0x1425d9ab0, 0x1425e1150 (load: 0x1424e88f0
"INITIALIZE_EFFECT_FILE"; if +0x155 stays 0 the effect goes to the retry list at +0x208; 0x1425e1150 is called from 0x1425e1000,
0x1425e1740, 0x1425e2030, 0x1426b2960). So before the effect's passes have been built (start-up, after a rebuild/reset) SampleCurves
and BlendBones are skipped; both test the byte independently (0x1426258d9, 0x14262596f), and StompMatrices is not gated by it.

#### 3.4.1 MT_ANIMATION clip advance, sampling commands and cross-clip blending (job 110, 2026-12-27): PROVEN in the installed Anno 117 exe
Build: `Anno117.exe`, 390,386,168 bytes, 2026-12-10 16:23. Addresses below are installed-exe addresses and were read with `short`/`code`/`bytes`/`callers`/`refs`/`slots`. Code at `>= 0x1478ed000` is protected and was not read; its callers/contracts are recorded as UNKNOWN below. This block completes and corrects the earlier notes in this section: A+0x8a8 counts blend records (not figures), A+0x8ac counts sampling commands (clip x bone), and `0x142527e20` is called only on the expiry gate F+0x88, not at clip start; the earlier field mapping of "What the processor writes" (E+0x20 FirstBone, E+0x24 FirstResultIndex) is confirmed by the instruction bytes. A 0x30-byte queued clip request (ctx+0x30, built by 0x14252b0d0) and a 0x30-byte blend record (F+0x1e8 / F+0x200 lists, read by 0x142527ac0) are different layouts of the same size; the text below calls the request Q where needed.

**Manager, vtable and per-frame order.** A = `[0x1472e71f0]`; A's vtable is `0x14558f1f8` (constructor 0x14ac82280 writes it at 0x14ac82323 and registers A at 0x14ac82556). `slots 0x14558f1f8`: slot 15 (`+0x78`) = `0x1425292c0`; slot 18 (`+0x90`) = `0x142529320` (update; no direct caller, one table ref at `0x14558f288`). Pass step "Compute Animations" (0x10) is `0x1426254e0` through `0x1422ae250` from `0x1422aca10` as already recorded. Order in one picture:
1. `EndFrame` 0x1422cb690 -> 0x1425d7990 (tail jump at 0x1425d7d97) -> **0x14252b3c0**. With rdi = A, it uploads the pending cKeyFrames records (A+0x6D8 -> A+0x140, existing 3.4 text and ANNO117-01-CONTAINER.md §11), then loops the context objects in A+0x80..+0x88 (0x14252b5ed..63c): each record in context+0x30..+0x38 (0x30 bytes each) is applied by **0x1425271a0** (call at 0x14252b619), and the record vector is emptied (`[ctx+0x38]=[ctx+0x30]`, 0x14252b627..631). Then it calls **0x142527530** (0x14252b641) to drain the queue at A+0x7e0..+0x7e8 (24-byte commands, type in +0x14: 0 undo, 1 clear/update, 2 call 0x1425277d0) and posts work on the job at A+0x898 (`0x140420f40`, 0x14252b646..662).
2. Update slot 18 **0x142529320**: waits for that job (`0x140420b80(q[0x1472e65d0], i[A+0x898])`, 0x142529341), calls clip advance **0x142528350(A)** (0x142529349), ensures the GPU buffers and uploads the per-context command vectors (below), and returns.
3. Slot 15 **0x1425292c0** resets one picture's counters and command vectors: `xchg eax,[A+0x7f8]` / `xchg eax,[A+0x8a8]` / `xchg edx,[A+0x8ac]` with 0 (0x1425292c4/2cc/2d2: `87 81 f8 07 00 00`, `87 81 a8 08 00 00`, `87 91 ac 08 00 00`) and for each context object at A+0x80..+0x88 sets `[ctx+8]=[ctx]` and `[ctx+0x20]=[ctx+0x18]` (0x1425292f0..315). No direct call exists; the only reference is vtable slot 15 (`0x14558f270`); which code calls it is not recorded (indirect call).
4. Pass **0x1426254e0** binds `cKeyFrames` A+0x140, `cBlendCommands` A+0x890, `cSamplingCommands` A+0x860, `cSkeletons` A+0x800, `cSamples` A+0x830, current/last matrices M+0xd80[M+0xd78] / [M+0xd78 xor 1], `cStompLocations` M+0xd90 (0x1426255cb..6aa), fills `cbAnimationCommands` with `[shader+0x60]=A+0x8a8` (blend commands), `[+0x64]=A+0x8ac` (sampling commands), `[+0x68]=(M+0xd68-M+0xd60)>>4` (stomp records) (0x1426256b5/6c7/6de; `mov [arg1+60h],eax` etc.), runs SampleCurves/BlendBones/StompMatrices as existing text. `cSamples` A+0x830 is `RWStructuredBuffer<GPUSample>` of 32-byte records {Weight f32, Translation f32x3, Rotation f32x4} (animation.fx:58-63), not 16 bytes.

**Figure entry F (0x248 bytes, vector A+0x98..+0xa0).** Found by `0x142526f10` by matching dword `[F+0]` with dword `[[[0x14746f610]+0x3dc8]+0]`; only that one figure is advanced per view. Proven fields used here:

| F + | type | meaning (writer/reader) |
|---|---|---|
| +0x04 | i32 | last update time in ms; advance computes `dt = now - [F+4]` and stores `now` (0x1425283c5..cd) |
| +0x10..+0x18 | vector<i32> | per slot: lane/channel id when active, -1 when free (written 0x142527376 from request R+4; tested 0x142528454/4e0/4e5) |
| +0x28..+0x30 | vector<12 B> | per slot time state `{f32 speed; f32 frac; i32 wholeMs}` (0x1425273ad..3b2, 0x1425283f0..446) |
| +0x40 | vector<i32> | per slot loop limit (request R+0x20; 0 = infinite) (0x1425273d1) |
| +0x58 | vector<i32> | per slot clip period in ms = `C+0x1c & 0x7fffffff` (0x1425273d4..3e8) |
| +0x70..+0x78 | vector<20 B> | per slot weight `{f32 own; f32 from; f32 to; i32 beginMs; i32 endMs}` (0x1425273c1..404) |
| +0x88 | vector<i32> | per slot expiry time in ms; -1 = none; advance calls 0x142527e20 when `now >= [F+0x88][slot]` (0x14252845a..46c; written -1 at 0x14252742b, fade end at 0x1424783a0/3a7, cut "now" at 0x142528333) |
| +0xa0 | vector<i32> | per slot index into A+0x7c8 table (24-byte entry with vector<int32> per-bone track index); from 0x1422fc920(A+0x728, A+0xf0, R+8, R+0x10) at 0x142527335..41d |
| +0xb8..+0xc0 | vector<8 B> | per slot clip handle (qword from request R+0x10 = ANIMATION+0x60) used as index into A+0x648 (32-byte clip info) and A+0x660 (8-byte {key base, track stride}) (0x142527459..45d, 0x1425284f2..519, 0x142527cca..cf9) |
| +0xd0 | vector<f32> | per slot normalized weight written by 0x142528020 (0x142528135..1ae) and read into SamplingCommand.Weight (0x142527d20..27) |
| +0xe8 | vector<u8> | per slot byte R+0x2c (0 normal) (0x142527447..44c) |
| +0x100 | vector<f32> | per slot `FrameIndex` (key-frame position f32) (0x14252858e, 0x14252749a) |
| +0x130 | i32 | count of lanes/channels checked against request R+4 / model handle high dword |
| +0x1e8..+0x1f0, +0x200..+0x208 | vectors of 0x30 B records | blend records emitted as BlendCommands by 0x142526580 (skip `[R+0x28]==-1`); 0x142528020 normalizes weights only for the list at +0x200..+0x208 (see UNKNOWN below) |

**Clip request record Q (0x30 bytes; different layout from the 0x30-byte blend record R in the next block; this block calls the request R).** `0x14252b0d0(lodIndex, figureHandleQword, rdmDataPtr, clipHandleQword, startMs, blendMs, loops, speed, weightScale)` (called at 0x142477d7e..0x142478039) checks `clipHandle < (A+0x650-A+0x648)>>5`, `rdmDataPtr != 0`, `clipInfo[C+0x1c] < 0` (bit 31 set = ready), finds the figure and checks `channel < F+0x130`; it takes a slot id from the ticket ring (`lock xadd [F+0x244],1`; slot id from ring F+0x220/+0x228/+0x230 if ticket < F+0x238, else `lock xadd [F+0x240],1`; no cap/eviction) and pushes R into the TLS context object's `+0x30` vector (0x14252b1ac..0x14252b27b; object from 0x142526e30(A), TLS gs:[58h]+0x200, 0x48 bytes: `+0x00` vector<BlendCommand 32 B>, `+0x18` vector<SamplingCommand 16 B>, `+0x30` vector<R 0x30 B>, registered at A+0x80..+0x88). R layout (proven from 0x14252b1ff..254 stores and 0x1425271a0 reads): `+0x00 u32 slot id; +0x04 u32 lane/channel (arg2.y); +0x08 u64 rdmDataPtr (model level +0x18; skeletons at +0xb0 read by 0x1422fc920); +0x10 u64 clip handle (ANIMATION+0x60); +0x18 u32 startMs; +0x1c u32 blendLenMs; +0x20 u32 loops; +0x24 f32 speed; +0x28 f32 weightScale; +0x2c u32 0`. It returns -1 if the checks fail (clip not started). Consumer **0x1425271a0** (called by EndFrame 0x14252b3c0) writes, for slot = R[0]:
- `[F+0x10][slot] = R+4` (0x142527376); state `[F+0x28][slot]`: speed = R+0x24, frac = 0, whole = `trunc(max(now - R+0x18, 0) * speed)` (`now` = dword [[0x14746f610]+0x3dc8]+0x2c; 0x142527379..3b2; `vmovsd` stores speed+0 and 0.0 at +0x3ad, `mov [..+8],edx` at 0x1425273b2); `[F+0x40][slot] = R+0x20` (0x1425273d1); `[F+0x58][slot] = C+0x1c & 0x7fffffff` (`mov edx,[rbp+1ch]; btr edx,1fh; mov [rax+rcx*4],edx`, 0x1425273d4..3e8);
- weight `[F+0x70][slot] = {own = R+0x28, from = 0.0, to = 1.0, begin = edx = max(R+0x18, now), end = begin + R+0x1c}` (`vmovups` at 0x1425273f6 stores own/from/to/begin, `mov [rax+rcx*4+10h],r9d` at 0x142527404 stores end);
- `[F+0x88][slot] = -1` (expiry none; ebx=-1 at 0x14252721f, stored 0x14252742b); `[F+0xa0][slot] = 0x1422fc920(...)` (0x14252741d); `[F+0xd0][slot]` initial 1.0 if lane-type value `[rsp+0xf8] == 0` else 0.0 (`vpcmpeqd/vblendvps`, 0x142527409..438); `[F+0xe8][slot] = R+0x2c` (0x14252744c); `[F+0xb8][slot] = qword R+0x10` (0x142527459..45d); `[F+0x100][slot] = float(0x142527fc0(F,slot)) / float(C+0x18)` (0x14252746b..49a).

**Clip time advance 0x142528350(A).** PROVEN:
1. `now = dword [[[0x14746f610]+0x3dc8]+0x2c]` (0x142528396..3c5: `mov rax,[14746F610h]; mov rcx,[rax+3DC8h]; mov esi,[rcx+2Ch]`); `dt = now - [F+4]` (`sub eax,[rbx+4]`, 0x1425283ca); `[F+4] = now` (0x1425283cd). `dt` is the 32-bit millisecond difference (`sub eax`; zero-extended into rax before `vcvtsi2ss`; normal forward dt is positive).
2. For each slot i of count `(F+0x18-F+0x10)>>2`, state pointer `S = [F+0x28]+i*12`:
   - `x = float(dt) * [S+0]` (`vcvtsi2ss` 0x1425283e9, `vmulss xmm2,xmm4,[rdx+r8*4]` 0x1425283ff);
   - `fl = floor(x)` (`vroundss xmm1,xmm1,xmm2,1`, 0x142528405; imm8=1 rounds down); `rem = x - fl` (`vsubss xmm0,xmm2,xmm1`, 0x14252840b); `carry = rem + [S+4]` (`vaddss xmm3,xmm0,[rdx+r8*4+4]`, 0x14252840f);
   - `whole += trunc(x) + trunc(carry)` (`vcvttss2si rax,xmm2` 0x142528416; `vcvttss2si rcx,xmm3` 0x14252841b; `add ecx,eax` 0x142528420; `add [rdx+r8*4+8],ecx` 0x142528422);
   - `[S+4] = carry - floor(carry)` (`vaddss` chain 0x142528427..435: `vroundss xmm1,xmm1,xmm3,1` at 0x14252842f, `vsubss xmm2,xmm3,xmm1` 0x142528435, `vmovss [rax+r8*4+4],xmm2` 0x142528439).
   For `dt >= 0` this is a fixed-point ms accumulator: `whole + frac` increases by `dt * speed` (ms, since `dt` is ms and `speed` is dimensionless; `whole` is whole ms and `frac` is fractional ms). `speed = sequence speed / ANIMATION.Scale` (see start below).
3. Expiry call: for each slot with `[F+0x10][i] != -1` and `now >=u [F+0x88][i]` (unsigned `cmp esi,[rax+rcx*4]; jb skip`, 0x142528450..471), call **0x142527e20(i, F, i)** (0x142528466..46c). 0x142527e20 is `jmp 0x14ac7f800` (protected); what it does is UNKNOWN. Since `[F+0x88] = -1` on start, normal clips are never called here until a fade-out/cut/release sets the expiry; the condition is exactly the expiry test, not a start test.
4. Weight normalization: walk records in `[F+0x200]..[F+0x208]` (`(end-begin)/48`; 0x14252847a..4b6) and call **0x142528020(record, F)**.
5. FrameIndex per slot with `[F+0x10][i] != -1` (0x1425284e0..59d):
   - clip handle `h = qword [F+0xb8 + i*8]`; if `h < (A+0x650-A+0x648)>>5`, `C = A+0x648 + h*32`, else skip (0x1425284eb..519). `stepMs = C+0x18` (0x142528527: `mov edi,[rcx+18h]`).
   - `period = [F+0x58][i]` (clip length ms); if `period == 0`, `framePos = 0`; else compute quotient/remainder of `[F+0x28+i*12+8] /u period` (`div eax,r9d`, 0x14252855e); with `loops = [F+0x40][i]`, if `loops != 0` and quotient `>=u loops`, `framePos = period` (clamp at end); else `framePos = remainder` (0x142528561..56b).
   - `[F+0x100][i] = float(framePos) / float(stepMs)` (0x142528571: `vcvtsi2ss xmm1,xmm1,rax`; 0x142528585: `vcvtsi2ss xmm0,xmm0,rdi`; 0x14252858a `vdivss xmm1,xmm1,xmm0`; `vmovss [rax+r8*4],xmm1` 0x14252858e; rax = [F+0x100] at 0x14252857a).
   So `FrameIndex` is in key-frame units (an integer key position plus fraction), not normalized 0..1.

**Key-frame table and step (100 ms default).** `0x1422fbf40` reads the animation file and produces the clip info in `A+0x648` (32 bytes per entry; called `C` here). PROVEN instructions:
- animation length `t3 = dword [first animation +0x18]` (ms; 0x1422fbffd `mov t3,[...]`, 0x1422fbfd?). `t4 = u8(int(max(0x1451e49ac(float(t3)/100 * 0.5), 0)))` (0x1422fbff5 `vmulss xmm0,xmm1,[0x146323af0]; call 0x1451e49ac; vmaxss; vcvttss2si`, 0x1422fbff5..00a). `stepMs = (1 << min(arg8, t4)) * 100` (0x1422fc012 `movzx eax,byte [rbp+7Fh]` = arg8; 0x1422fc025 `shlx eax,ecx,eax` ecx=1; 0x1422fc02a `imul ecx,eax,64h` = `6b c8 64`, bytes at 0x1422fc02a; 0x1422fc02d `mov [rbp+5Fh],ecx`). `framesPerTrack = (stepMs + t3 - 1)/stepMs + 1` (0x1422fc030 `lea eax,[rcx-1]; add eax,r14d; div eax,ecx; inc eax`; 0x1422fc038..03a). `0x144984ce0(&tracks, rdm, stepMs, framesPerTrack)` resamples every track (call at 0x1422fc04c). Then `C+0x18 = stepMs` (`mov [rsi+18h],eax` 0x1422fc0fe from `[rbp+5Fh]` 0x1422fc0fb) and `C+0x1c = lengthMs | 0x80000000` (`bts r14d,1Fh; mov [rsi+1Ch],r14d` 0x1422fc101..106). So bit 31 of C+0x1c is the "clip ready" bit checked at 0x14252b12b, and low 31 bits are the clip length in ms. At loading `arg8 = 0` (existing ANNO117-01-CONTAINER.md §11; not re-read here) => **step = 100 ms**, the `6b c8 64` instruction read by our `Animations::open` at 0x1422fc02a. The resampled keys are 16 bytes per joint per frame (`CompressedKey`: packed quaternion 2x u32 + half-float translation XY / Z, animation.fx:48-54), uploaded per EndFrame to cKeyFrames A+0x140 (existing §11). `A+0x660` is a vector of 8-byte `{u32 keyBase; u32 trackStride}` entries per clip handle; `A+0x7c8` is a vector of 24-byte entries `{int32* perBoneTrack; begin; end}` indexed through `[F+0xa0][slot]`. In 0x142527ac0: `pair = A+0x660[F+0xb8[slot]]`, `trackMap = A+0x7c8[F+0xa0[slot]]`; for bone `b`, `t10 = trackMap[b]`; `FirstKeyFrame = (t10 == -1) ? 0xffffffff : t10*pair.trackStride + pair.keyBase` (0x142527d3a..d71, 0x142527d02..d07, 0x142527db9/0x142527dc0). The shader indexes `cKeyFrames[FirstKeyFrame + (int)FrameIndex]` and `[(int)FrameIndex+1]` with `t=frac(FrameIndex)` (animation.fx:139-145), normalizes each quaternion, lerps translation and `normalize(lerp(q0,q1,t))` without a dot test (loader 0x144dd8eb0 flipped adjacent keys as already documented in §11), and stores `GPUSample{Weight=command.Weight, Translation, Rotation}` at `cSamples[ResultIndex]` (animation.fx:176-185).

**Weights and cross-clip blending (PROVEN).** *(confirmed 2026-12-31, Job 294, deepseek (DeepSeek V4.1 Flash, Max); read by deepseek's subagent, not read again by deepseek: `0x142528230`, `0x142528020`, 166 fallback and `0x142478080` hold; corrections: `W` begin/end are **i32** not float; `[S+0x30]/[S+0x32]` are **u16**; third-sequence "normalized together" is INFERRED; `P+0x118` is written by starter with 0 / -400/-1000 offset / remaining-time offset, not the clock start; see docs/shared/fixes/animation-and-feedback.md ## Job 294)*
- Weight record `W = F+0x70 + slot*20`: `{own [W+0], from [W+4], to [W+8], begin [W+0xc], end [W+0x10]}` (20 bytes). **0x142528230(dummy, F, slot)** computes the line share: `now = dword [[[0x14746f610]+0x3dc8]+0x2c]` (0x142528280), `s = float(now - begin) / float(end - begin)` (0x142528283..29c: `sub eax,[r9+r8*4+0Ch]`, `sub eax,[r9+r8*4+10h]`, `vdivss xmm3,xmm1,xmm0`), `v = (1-s)*from + s*to` (`vmulss` 0x1425282a0 and 0x1425282ab, `vaddss` 0x1425282b6), `clamp01(v)` (`vxorps xmm0; vmaxss xmm0,xmm0,xmm3; vminss xmm0,xmm0,xmm4` with 0 and 1 at 0x1425282b2..2be; 1.0 at 0x146323cb0). Result in xmm0 (no own weight).
- **0x142528020(record, F)** normalizes one blend group: `n = [record+8]` = NumInstances; slots `[record+0x10][0..n-1]`; if `n==0` return; allocates temp `n*4`; for each slot `raw[j] = 0x142528230(F, slot) * ownWeight(slot)` (`vmulss xmm0,xmm0,[rax+rcx*4]`, rax=[F+0x70], rcx=slot*5, 0x1425280b3..0c8), sums into `xmm6`; `divisor = max(sum, 1e-4f)` (`vmaxss xmm3,xmm6,[0x14632378c]` at 0x1425280d1; value `9.99999975e-05` at 0x14632378c); stores `[F+0xd0][slot] = raw/divisor` (`vdivss` at 0x14252812e/145/162/181/1a3; store `[r9+rcx*4]` at 0x142528135/14d/169/188/1ae; r9=[F+0xd0]). For `sum >= 1e-4` shares sum to 1; for smaller sums they sum to `sum/1e-4`.
- **New clip start event 0x142477cf0** (called from sequence tick 0x1424777d0; element state arg2 with `[arg2+0x10]` = type-0 track element `{StartTime +8, EndTime +0xc, ModelID +0x10, AnimationID +0x14, overlapEnd +0x18}`): resolves model `0x1424cabe0(layer,2,ModelID)`, animation entry `anim = animationList[AnimationID]`, `clipHandle = q[anim+0x60]` (r13 at 0x142477d75). If `anim.Scale [anim+0x5c] == 0` return false (`vucomiss` 0x142477ddf..de6). `loops = LoopCount [anim+0x58]`; if 0 and sequence not Looped (`byte [config+0x58] == 0`, config = [seq+0x18]) then loops = 1 (0x142477df4..e04). `seqSpeed = f[seq+0x34]`; `startMs = trunc(float(eventTime)/seqSpeed) + [seq+0x28]` (0x142477d7e..dae: `vcvtsi2ss xmm0,rax`; `vdivss xmm1,xmm0,xmm3`; `vcvttss2si r12,xmm1`; `add r12d,[rsi+28h]`); `speed = seqSpeed / anim.Scale` (0x142477dd2 `vmovss xmm1,[rcx+5Ch]`; 0x142477e20 `vdivss xmm2,xmm3,xmm1`); `weightScale = f[seq+0x38]` (0x142477f8a); `overlap = trunc((u32(element+0x18) - u32(element+8)) * seqSpeed)` (`vmovss/vcvtsi2ss` 0x142477da2..dbb, `vsubss` 0x142477dca, `vmulss` 0x142477dce, `vcvttss2si rdi,xmm2` 0x142477ddf). `element+0x18` is set at config load by 0x1424d8a6f..a8c: `max(previous same-ModelID element EndTime [prev+0xc], own StartTime [r14+8])`, or own StartTime when first (`mov [r14+18h],ecx` 0x1424d8a7f / `mov eax,[r14+8]; mov [r14+18h],eax` 0x1424d8a8c..a90).
- **Blend-in duration selection** (0x142477e24..f94):
  1. If the model's figure handle `q[model+0x30]` has high dword `-1`, no existing-clip test is done (jump 0x142477f84); else find figure F by low dword in A+0x98, require channel `< [F+0x130]`, read `v3 = [F+0x1b8][channel]`, group record = vector base `q[F + (v3&3)*24 + 0x1d0] + (v3>>2)*48`, and test `[record+8]` (NumInstances) > 0 (`cmp dword [rax+rcx*8+8],0; jbe 0x142477f84`, 0x142477f79..f7e). If >0 (another clip already runs in that group), **overwrite blend length with the 16-bit word `[seq+0x30]`** (`movzx edi,word ptr [rsi+30h]`, 0x142477f80). Otherwise blend length stays `overlap`.
  2. If blend length is 0, set **166 ms**: `test edi,edi; mov eax,0A6h; cmove edi,eax` (0x142477f88..f94: `85 FF`, `B8 A6 00 00 00` at 0x142477f8f, `0F 44 F8` at 0x142477f94).
  3. Calls `0x14252b0d0(lodIndex, q[model+0x30], levelDataPtr, clipHandle, startMs, blendMs, loops, speed, weightScale)` at 0x142478039 (`call 0x14252b0d0`; args put on stack at 0x14247801a..036).
- **Where the run-node words +0x30 / +0x32 come from** (sequence start, PROVEN): 0x1424ce3e0(object, seqId, startTime, speed, bool, arg6, spanArg7) calls `0x1424cf1a0(object, startTimeProcessed, bool, spanArg7)` at 0x1424ce4ce and `0x1424ceed0(object, config, arg3, speedFactor, 1.0f, bool, arg6, spanArg7)` at 0x1424ce50b. `0x1424ceed0` builds a new run node (`+0x18` config, `+0x20` SequenceID, `+0x24` flags, `+0x28` start, `+0x2c=0x7ffffffe`, `+0x34 = speedFactor * config[+0x50]`, `+0x38` weight scale, `+0x3c=0`, `+0x40=-1.0f`, `+0x44=0`, `+0x48=-1`, `+0x4c=0`): `[node+0x32] = 0` (`mov word ptr [rdi+32h],r14w`, 0x1424cf031: `66 44 89 77 32`) and **`[node+0x30] = min(spanArg7, 0xFFFF)`** (`mov ecx,0FFFFh` 0x1424ceff7; `mov eax,[rsp+98h]` 0x1424cf016; `cmp eax,ecx; cmovae ax,cx` 0x1424cf02d; `mov word ptr [rdi+30h],ax` 0x1424cf03a: `66 89 47 30`). `0x1424cf1a0` walks active run nodes (flag bit 0 at +0x24): if the new start `v8 < [node+0x2c]` it truncates `[node+0x2c] = v8` and sets **`[node+0x32] = min(spanArg7, 0xFFFF)`** (`movzx eax,r13w; cmovae ax,cx; mov word ptr [rbx+32h],ax`, 0x1424cf235..23d: `41 0F B7 C5`, `66 0F 43 C1`, `66 89 43 32`). So `[seq+0x30]` and `[seq+0x32]` are both the sequence start's blend span argument (clamped 16-bit), zero if the caller passed 0. `0x1424ce720` also writes `0xA6` (166) directly to `[node+0x32]` when cutting child sequences (`mov word ptr [rax+32h],0A6h` at 0x1424ce775: `66 C7 40 32 A6 00`, with `[node+0x2c]=now+arg3` 0x1424ce771). Existing runtime doc: current-object component default `CurrentSequenceBlendTime = 166`; feedback script command builder has the same immediate at `0x143c31146` (`C7 44 24 38 A6 00 00 00`, in 0x143c310?? before `call 0x1422d3500` at 0x143c31161). So 166 ms is the code fallback/normal default, not the only possible span.
- **Job 65 (2026-12-27): start of a looped sequence of an object — 117 has NO random start draw (PROVEN, installed exe):** Idle handler `0x14375ee90` sets `CurrentSequenceStartTime` (block `+0x10`, default 0 at `0x14375e6ef`) to 0 (`0x14375eeed` loads zero default `0x145751c78`, `0x14375eef4` calls setter `0x14375e690`); sender `0x1437632c0` adds clock base (`0x143763357`); receiver `0x1422e4080` at `0x1422e410d` calls `0x1424ce3e0`; `0x1424ce3e0` calls `0x1424cf340` (config lookup) and `0x1424ceed0` at `0x1424ce50b`; `0x1424ceed0` calls **`0x142477170(run, start)` at `0x1424cefec`** and stores the i32 result at `[run+0x28]` at **`0x1424cf007 89 6F 28`**. None of `0x1424ce3e0/0x1424cf1a0/0x1424cf340/0x1424ceed0/0x142477170/0x1424ce540` calls a random helper (`0x1404589b0` int, `0x140458ad0` float absent). `0x142477170`: start `> now` or `> 0` returned unchanged (`0x1424771c6/1cb`); else `period = double(duration [config+0x4c] ms) / double(max(speed [run+0x34], 1e-6))` (`0x1424771d3..1f1`), `fmod(now - start, period)` at **`0x14247720f call 0x1451e4220`** (fmod), looped byte `[config+0x58]` at `0x142477214`, result `now - trunc(fmod(...))` at `0x14247722a..235`. So default start 0 becomes `now - trunc(fmod(now, length_ms/speed))` (**ms, i32**): deterministic session-clock phase, identical for copies started on the same clock, recomputed at **every sequence start**; no generator (session/object/seed) and no per-object random phase. A serialized positive/future `CurrentSequenceStartTime` is used unchanged. Sibling `0x1424ce540` same math; protected callers `0x14a34a3d0`, `0x14a34bc50`, `0x14a350a50`, setter callers `0x150085680`, `0x150091830` UNKNOWN. **[2026-12-31: addresses at/above `0x1478ed000` including `0x14a34a3d0` are **NOT READ (above the line)** — nobody reads there; any trail to them stops with NOT FOUND.]** Lead: Anno 1800 re-read 2026-12-27 (job 65) in `ANNO1800-ANIMATION-SELECTION.md` §5 (`0x141069e2e`/`0x141069e3c`/`0x141069e6e`, `0x141fa95cf` integer draw, looped start = clock+100-draw). Viewer (`rust/app/src/artillery.rs`): the viewer cannot reproduce Anno 117's session-clock phase with its own 1.7 s choice — the game gives every copy of one row the same phase; no per-gun offset exists in the exe. **Confirmed 2026-12-27 (job 67):** the no-random-draw chain and `0x142477170`'s two branches hold. **WRONG, 2026-12-27 (job 67):** the start does not arrive as 0 and the result is not `now - trunc(fmod(now, length))` for the default feedback start: sender `0x1437632c0` sends `clock+0x68 - C+0x608 - 0x64 + block+0x10` (`0x14376331e..357`), receiver `0x1422e4080` subtracts `V+0x38` (`0x1422e40f7..410d`), so with default `block+0x10 = 0` the result is `V+0x2c - C+0x608 - 100` (about +3,599,900 ms > 0, kept unchanged at `0x142477248`), not the fmod way; if the arrived start is <= 0 the wrap uses `now - start = C+0x608 + 100`, not `now`. The phase is still a common session-clock phase (see job 67 below), but anchored to the fixed-tick clock `C+0x608`, not to `now` and not only for copies started on the same clock. **[WRONG, 2026-12-31 (Job 263 follow-up, protected part read): user word 22:50 allows reads at/above 0x1478ed000; 0x14a34a3d0 read (protected part): receiver of command 144/0x90, start=clamp(now+offset,0), slot/flag checks, object+0x44 bit9 -> direct 0x1424ce3e0 else queue 0x142333dc0 (replay 0x1423495f0); 0x1424cf340 returns 0 for 1000 -> no run node/clip started, active runs cut/faded span 166 ms, layer+0x40=0; link to 0x1424ce3e0 confirmed. See docs/shared/fixes/animation-and-feedback.md Job 263 follow-up.]**
- **Job 67 (2026-12-27): the gap in job 65 — sign and source of the sequence start (PROVEN in the installed exe; plain code, addresses from `code`):**
  - **(a) The four clock fields.** All four are milliseconds.
    - `q[0x1472e6600]+0x68`: accumulated game-clock ms. Clock ctor `0x140464290` stores the clock in the global (`0x1404648e4`) and zeroes `+0x68` (`0x140464960 49 89 77 68`). Only plain-code writer: loop pass `0x140469b00` at `0x14046a628 49 01 46 68 add qword [r14+68h],rax`, adding `q[+0x58]`, the clamped step `max(0, min(q[+0x50], q[+0x98] - q[+0x68] + 100))` (`0x14046a5dc..5fc`; 0x64 = 100 ms; fixed-rate branch `i[+0xb8]!=0` bypasses the clamp). `q[+0x98]` gets `+0x64` once per fixed game tick in `0x142fb5580` at `0x142fb59c3`.
    - `q[t1+0x608]` with `t1 = C = q[q:thread[88]]` (raw `gs:[58h] -> [rax] -> [rcx+0x1c0]`, `0x143763301..31e`): qword ms on the current session-slot object `C`. `0x142df4100` installs `C` as `q[[0x1472e6618]-8 +0x270]` and in TLS `+0x1c0` (and `C+0x18` at `+0x188`) only when `i[C+0x2c]` is 5 or 6 (`0x142df4132..41c5`). Plain-code writer: `CGameClock::NextGameTick 0x142fb5580` at `0x142fb5ba0 48 83 81 08 06 00 00 64 add qword [rcx+608h],64h`, +100 ms per normal tick (arg2==1 path) while `i[C+0x2c]` is 5 or 6 (`0x142fb5b8e..5b9e`), with tick counter `i[C+0x610]++` (`0x142fb5ba8`); the same tick adds `0x64` to `clock+0x98` (`0x142fb59c3`). Initial value of `C+0x608` is not written in plain code (UNKNOWN; object is created with the game session). (`C+0x618` is the other qword time used by the weather scheduler `0x143bfc830` when state != 5/6, otherwise `clock+0x98+0x64`; `0x14348c9e0` same.)
    - `view+0x38` (`V = q[q[0x14746f610]+0x3dc8]`; default `V0 = [0x14746f610]+0x40`): qword ms base of the view clock. Window job `0x14046e1d0` calls `0x142fb4fd0(clock,&home)` at `0x14046e2a9` (normal return = `clock+0x68`, `0x142fb5068`), computes `rdx = home - i[V0+0x2c] - q[V0+0x38]`; if `<0` or `>400` (`0x190`) it sets `q[V0+0x38] = home - i[V0+0x2c]` (`0x14046e2dc..2df`). `CPauseManager::ApplyGameSpeed 0x142e2e470` at `0x142e2e7c7..80b` clears `b[clock+0x1f0]` and re-bases `q[V0+0x38] = q[clock+0x68] - i[V0+0x2c]`. View ctor `0x14aa1d9c0` at `0x14aa1dc41` sets initial `q[V+0x38] = -0x36EE80` (-3,600,000 ms) (plain code above the old 0x1478ed000 line; `code` is clean).
    - `view+0x2c`: dword ms view clock now. View ctor `0x14aa1d9c0` at `0x14aa1dc32` sets initial `i[V+0x2c] = 0x36EE80` (3,600,000 ms = 1 h) and `q[V+0x30] = 3,600,000`. Window job `0x14046e1d0` at `0x14046e2e6..2ea` writes `i[V0+0x2c] = old + dt` (dt = `home - old - base`, or 0 after a re-base), keeping the invariant `V+0x2c = 0x142fb4fd0(clock) - V+0x38` = `clock+0x68 - V+0x38` in normal running (`0x14046a634`; `0x142fb4fd0` has a real-time correction when `b[clock+0x1f0]!=0`). For views other than the default one no plain-code time writer was found (UNKNOWN).
    - Therefore the arrived start is `(clock+0x68 - C+0x608 - 0x64 + block+0x10) - V+0x38 = V+0x2c - C+0x608 - 0x64 + block+0x10`. For the default (`block+0x10 = 0`, `V = V0`) this is about `3,600,000 - 100 = +3,599,900 ms` plus the small `clock+0x68 - C+0x608` lag (the view clock starts at +1 h, `C+0x608` is the 100 ms tick count of the same game): positive, so `0x142477170` returns it unchanged at `0x142477248` (the `>0` test `0x1424771cb`), not the fmod branch. Only a non-default view (unknown init) or a negative serialized `CurrentSequenceStartTime` can arrive <= 0.
  - **(b) Rule in one line.** A default looped sequence (start field 0) begins at `V+0x2c - C+0x608 - 100 ms`, i.e. its phase is the **last whole period of the global session/game clock `C+0x608` (+100 ms)**, not the moment the object starts it: all copies with the same animation/period have the same phase at any instant, whatever time each object starts (apart from a <=400 ms view-clock re-base and the 100 ms tick granularity). If an arrived start is <= 0, `0x142477170` wraps it to `V+0x2c - trunc(fmod(C+0x608 + 100 - blockOffset, period))` (`0x1424771cd..22f`; fmod `0x14247720f`, result `ebx - trunc` `0x14247722f`), the same global clock phase modulo the period.
  - **(c) Callers of `0x1424ce3e0` that can hand in start <= 0.**
    - `0x1422e2c60` (render-stream replay `0x1422c0ae0` at `0x1422c4106`): looks up a slot object of tag `(t2 & 0x1f) == 2` (`0x1422e2cab`) and starts the child objects in its lists `+0x68..+0x70` and `+0x80..+0x88` with start `arg4 - V+0x38` (`0x1422e2d20..d3d/d7b`); the command start token can be 0 or <= view base, hence <= 0.
    - `0x1423495f0` (one-record function in table `0x14556a998`): replays a queued/ direct start request `{+0x10 target object, +0x18 seqId, +0x20 start, +0x28 speed, +0x2c arg6, +0x30 arg7}`; passes `q[+0x20] - V+0x38` (`0x142349648`), or queues `0x142333dc0` when target `+0x44` bit 9 is clear. Kind: any object of a play request (feedback/animation object); raw start 0/unset or <= view base arrives <= 0.
    - `0x1423d0900` (from stream replay handler `0x1422cd1e0` at `0x1422cd3d5`, and `0x1423d466a`): walks layer vector `+0x48..+0x50` of a sequence-request object and starts each child object `q[node+0x30]` (type-1 nodes with an animation player) with seqId `i[+0x90]`, start qword `q[+0x98]`, speed `f[+0xa0]`, flag `b[+0xac]` (`0x1423d0970..a17`); the replay handler makes command time view-relative (`arg4 - V+0x38` at `0x1422cd360`), stored start is passed unchanged (0/negative when unset or <= base).
    - `0x14248b7f0` (same replay handler at `0x1422cd31a`, and `0x14248d42a`): same layer walk for object `q[v2]` (vector `+0x40..+0x48`, start qword `+0x78`, speed `f[+0x80]`, seqId `i[+0x84]`, flag `b[+0x8c]`); command time made view-relative at `0x1422cd2f9` (`arg4 - V+0x38`), stored start passed unchanged.
    - `0x1424d0df0` (called from `0x1422dff60` and `0x14255fa20`): not a fresh start: on events (arg3==2, word 72; or arg3==8, words 187/191) it finds the existing active run node (`i[run+0x2c]==0x7ffffffe && q[run+0x18]`, `0x1424d0f10..f37`, `0x1424d1020..1045`) and re-issues its sequence with the stored start `i[run+0x28]` and speed `f[run+0x34]` (`flag=0, arg6=-1, span=166`; calls `0x1424d0f94` and `0x1424d108b`); kind: scene/object animation player's child nodes (vt1()==8). Start is whatever that run stored earlier (<= 0 only if the run itself was wrapped/aligned).
    - So the fresh <= 0 starts come from command-replay paths when a play request carries start 0/unset or <= view base (`0x1422e2c60`, `0x1423495f0`, `0x1423d0900`, `0x14248b7f0`), while `0x1424d0df0` reuses a run's stored start; the feedback sender `0x1437632c0` with `block+0x10 = 0` is about +3.6 M ms and positive.
- **Fade-out / stop 0x142478080(S, state, flag)** (S = run node; state has `[state+0xc]` = old slot id, `[state+4]` = event end time; caller 0x14aa393d0 is protected -> UNKNOWN, this function's body is plain):
  - Resolves model/anim as above (ModelID `[element+0x10]`, AnimationID `[element+0x14]`, anim pointer r10).
  - `flag != 0`: immediate cut: if the model has a figure handle (`q[model+0x30]`; `cmp dword [rax+0x30],0 / cmp dword [rax+0x34],-1` at 0x142478129..133) and state slot id `[state+0xc]` != -1, resolves the figure in A+0x98 and checks slot/lane bounds, then calls **0x1425282d0(F, slot)** at 0x1424781f7: it sets `from=0, to=0, begin=now, end=now` and `[F+0x88][slot] = now` (0x142528319..33e: `mov [W+4],0; mov [W+8],0; mov [W+0xc],now; mov [W+0x10],now; mov [F+0x88..],now`), leaves own weight; then clears state slot id (`mov dword [rdi],-1` 0x1424781fe).
  - `flag == 0`: fade-out: `eventEndAbs = [state+4] + [S+0x28]`; `seqEndAbs = [S+0x2c]`; `clippedEnd = min(eventEndAbs, seqEndAbs)` (`cmp ecx,eax; cmovae esi,eax` 0x14247821a..21e); `span = word [S+0x32]`, if 0 -> 166 (`movzx edx,word [rbx+32h]` 0x142478216; `test dx,dx; jne; mov edx,0A6h` 0x142478221..226: `66 85 D2`, `75 05`, `BA A6 00 00 00`). **Cut to 0 ms** (`xor ebx,ebx; cmovb edx,ebx` / `cmove edx,ebx`, 0x14247822b..245) when: (a) `anim.LoopCount [anim+0x58] > 0` and `seqEndAbs < eventEndAbs` (0x14247822d..235: `cmp dword [r10+58h],ebx; jbe; cmp eax,ecx; cmovb edx,ebx`; note: this is ANIMATION.LoopCount, not model+0x38 as the older note at line 642 says); or (b) sequence is not looped (`byte [config+0x58] == 0`) and `clippedEnd - [S+0x28] == dword [config+0x4c]` (0x142478238..245: `cmp byte [rbp+58h],bl; jne; mov eax,esi; sub eax,r9d; cmp eax,[rbp+4Ch]; cmove edx,ebx`). `begin = max(clippedEnd, time)` where `time` is eax from `call 0x1422abb90` at 0x14247824b (thunk to protected 0x14a200460; exact meaning UNKNOWN, used here as now/time; `cmp esi,eax; cmovb esi,eax` 0x142478253..255); `end = begin + span` (`lea r15d,[rsi+rdx]` 0x14247825c). Old slot weight becomes `{ownWeight unchanged, from = 0x142528230(F, slot) (current line share), to = 0, begin = rsi, end = r15d}` (writes at 0x142478381 `vmovss [rax+rcx*4+4],xmm0`, 0x14247838b `mov [..+8],ebx(0)`, 0x142478393 `mov [..+0Ch],esi`, 0x14247839b `mov [..+10h],r15d`; rax=[F+0x70], rcx=slot*5) and `[F+0x88][slot] = r15d` (0x1424783a0..3a7); state slot cleared (`mov [rdi],-1` 0x1424783ab). The old clip keeps advancing and fading until its expiry time; it is not deleted at its EndTime.
  - Model release path 0x14252b2b0 calls 0x1425282d0(F, slot) for every slot of the lane group (0x14252b390..3a6), i.e. the immediate cut above.
- **At a clip's end (summary):** a clip whose event stops runs on while fading (line from current share to 0 over `[S+0x32]` or 166 ms) and is expired only when `now >= F+0x88` (0x142527e20 protected); a span of 0 / immediate cut also sets expiry = now; a clip looped infinitely (loops=0) wraps on `period`, a finite loop count clamps its frame position at `period` (last key) and stays there. There is no removal at EndTime before the fade expires.

**Blend and sampling commands: exact fill and upload (PROVEN).** Here R is the 0x30-byte blend record (not the queued clip request above). 0x142526580(A) (vtable 0x14558f120) finds the current view's figure by 0x142526f10 and, for each 0x30-byte record R in `[F+0x1e8]..[F+0x1f0]` then `[F+0x200]..[F+0x208]` with `[R+0x28] != -1`, calls **0x142527ac0(A, F, R)** (calls at 0x14252663f and 0x142526696). R fields read by 0x142527ac0: `R+0x08 = NumInstances` (r13d/t2), `R+0x10 = pointer to u32 slot ids[NumInstances]`, `R+0x20 = FirstBone` (skeleton row in cSkeletons), `R+0x24 = FirstResultIndex` (bone-matrix slot offset; checked `< 0x0FFFFFFF` at 0x142527bf0..f8), `R+0x28 = ModelInstanceKey`, `R+0x2c = NumBones` (home_20). Per record:
1. `n = NumInstances * NumBones` (r12d); `old = lock xadd [A+0x7f8], n` (`0x142527af0 44 0F AF E0; 0x142527af4 41 8B DC; 0x142527af7 F0 0F C1 99 F8 07 00 00`); after xadd ebx = old = FirstSampleIndex; A+0x7f8 = sample result counter.
2. `ctx = 0x142526e30(A)` (TLS gs:[58h]+0x200 context object, created/registered in A+0x80..+0x88 if absent; 0x48 bytes: +0 vector<BlendCommand 32 B>, +0x18 vector<SamplingCommand 16 B>, +0x30 vector<R 0x30 B>).
3. Grow `ctx+0x18` sampling-command vector by n elements (16 B each), filled with resize filler `{FirstKeyFrame=0, ResultIndex=old, FrameIndex=0, Weight=1.0}` (`vmovss [rbp-30h],0; vmovss [rbp-2Ch],1.0; mov [rbp-38h],0; mov [rbp-34h],ebx`, 0x142527b6e..b96; overwritten for valid clips below).
4. Append one **BlendCommand** 32 B to `ctx+0x00` (0x142527c2b..c70: writes 32 bytes from `[rbp-38h]` with `vmovups` at 0x142527c5e / `add [r14+8],0x20` 0x142527c62), then `lock inc dword ptr [A+0x8a8]` (0x142527c79: `F0 41 FF 80 A8 08 00 00`). Field mapping to struct order (animation.fx:16-25), proven by the stores into the 32-byte stack copy at `[rbp-38h]` before the `vmovups [rdx],ymm0` at 0x142527c5e: `+0x00 NumInstances = r13d = [R+8]` (`mov [rbp-38h],r13d` 0x142527c4f); `+0x04 FirstBone = [R+0x20]` (`mov eax,[rsi+20h]` 0x142527c32, `mov [rbp-34h],eax` 0x142527c35); `+0x08 NumBones = [R+0x2c]` (`8B 46 2C; 89 45 D0` 0x142527c38..3b); `+0x0c FirstResultIndex = [R+0x24]` (loaded at 0x142527bf0 `8B 46 24`, stored `89 45 D4` at 0x142527c2f); `+0x10 FirstSampleIndex = ebx = old A+0x7f8` (`89 5D D8` 0x142527c4c); `+0x14 ModelInstanceKey = [R+0x28]` (`8B 46 28; 89 45 DC` 0x142527c3e..41); `+0x18..0x1f Pad = 0` (`mov qword [rbp-20h],0` 0x142527c44). This matches line 712 above (E+0x20 FirstBone, E+0x24 FirstResultIndex).
5. For each clip `j = 0..NumInstances-1` (`r10` loop 0x142527cb0..dfe): `slot = u32[R+0x10][j]` (0x142527cb0..cbe); `lock add [A+0x8ac], NumBones` (0x142527cc2: `F0 45 01 A0 AC 08 00 00`); `pair = A+0x660[ qword F+0xb8[slot] ]` (bounds check, 0x142527cca..cf9; pair `{r11d keyBase, r14d treeStride}` at 0x142527d02..d07); `trackMap = A+0x7c8[ u32 F+0xa0[slot] ]` with bounds `(A+0x7d0-A+0x7c8)/24` (`imul 2AAAAAAAAAAAAAABh`, 0x142527d3a..d71); require `pair != 0`, `trackMap != 0`, `(trackMap.end-trackMap.begin)>>2 == NumBones`, `NumBones != 0xffffffff`, `NumBones != 0` (0x142527d71..d95). If all pass, for each bone `i=0..NumBones-1`: `t10 = i32 [trackMap.begin + i*4]` (0x142527da0..da3); `FirstKeyFrame = (t10 == 0xffffffff) ? 0xffffffff : t10*r14d + r11d` (0x142527daf..dbd, 0x142527dc0..dc3); `ResultIndex = old + j*NumBones + i` (eax = esi + ebx at 0x142527dc0, stored +4 at 0x142527dc8); `FrameIndex = f[F+0x100 + slot*4]` (loaded 0x142527d14..1b `vmovss xmm1,[rax+rsi*4]`, stored at +8 0x142527da9), `Weight = f[F+0xd0 + slot*4]` (loaded 0x142527d20..27 `vmovss xmm0,[rax+rsi*4]`, stored at +0xc 0x142527dcc) into the 16-byte SamplingCommand at `ctx.sampling[oldCount + j*NumBones + i]` (`rdi = vector.begin + (oldCount + ...)*16`, 0x142527cb0/cb6..cba, 0x142527da9..dd7). If a clip fails the pair/track checks, its NumBones entries are left at the resize filler (edge case; its effect is UNKNOWN). `A+0x8ac` was incremented by NumBones for every clip regardless of the checks.
6. After all records: A+0x8a8 = number of BlendCommands (= number of 0x30-byte records processed, not necessarily figures), A+0x8ac = number of SamplingCommands = Sum NumInstances*NumBones, A+0x7f8 = number of GPUSamples = same Sum (each increment in step 1 equals product, and step 5 adds NumBones per clip).

**Update 0x142529320: buffers and uploads (PROVEN).**
- cBlendCommands A+0x890: count `A+0x8a8`; capacity from `[q[A+0x890]+0x50] >> 5` (0x14252935d..371); if count > capacity call **0x142526810(A, count)** (0x14252937d; 0x142526810 is `jmp 0x14ac7b230`, protected target, body UNKNOWN). The buffer's descriptor name is `AnimationManager.BlendCommands` at 0x14558d8b0 (bytes).
- cSamplingCommands A+0x860: count `A+0x8ac` passed to **0x1425266c0** (0x142529382..38c). If count > capacity A+0x868: releases old A+0x860 via `[0x1472e71f8]` vtable +0x34 (`0x14252670b..71d`), allocates `count*16` bytes with descriptor `{flags/misc 0x18000010, stride 16, size count*16, name "AnimationManager.SamplingCommands" @0x14558dac0}` (call via device+0xf0 at 0x142526752..79d), stores A+0x860, capacity A+0x868 = count (0x1425267dd). Never shrinks.
- cSamples A+0x830: count `A+0x7f8` passed to **0x142526960** (0x142529391..39b). If count > capacity A+0x838: releases old A+0x830 (0x14252699c..9bc), allocates `count*32` bytes with descriptor `{0x18000110, stride 32, size count*32, name "AnimationManager.SampleResults" @0x14558d890}` (0x1425269dc..a53), stores A+0x830, capacity A+0x838 = count (0x142526a93). Never shrinks.
- Upload loop over context objects in A+0x80..+0x88 (0x142529400..483): `blendBytes = (ctx.blendEnd - ctx.blendBegin) & ~0x1F` (0x142529412..419; `rbp`), `samplingBytes = (ctx.samplingEnd - ctx.samplingBegin) & ~0xF` (0x142529403..40f; `ebx`); if blendBytes != 0 calls render-context vtable **+0x138** with `(ctx, resource A+0x890, destByteOffset r14d, src ctx.blendBegin, size blendBytes, 1)` (`call qword ptr [rax+138h]`, 0x14252943b; stack [rsp+20]=size, [rsp+28]=1); if samplingBytes != 0 calls the same slot with `(ctx, resource A+0x860, destByteOffset r15d, src ctx.samplingBegin, size samplingBytes, 1)` (0x14252946b); offsets advance `r14d += blendBytes`, `r15d += samplingBytes` (0x142529476..479), so multiple context objects' commands are concatenated from offset 0 in the two GPU buffers.

**What differs from the Anno 1800 rule and from the viewer today.**
- Anno 1800 (docs ANNO1800-ANIMATION-MAP.md, installed-exe addresses there): tracks advance `time += (frame-prev)*speed`, `f=clamp((frame-blendStart)/blendLength,0,1)`, `weight=((1-f)*from+f*to)*weightScale`; a new track starts with `from=1/1024`, `to=1.0` (floor 1/1024), an old track fades out to `to=1/1024` over `word S+0x2A` from `weight/weightScale` and is removed when its end frame passes; multiple tracks are mixed on the **CPU** (sampler 0x142398f80/build 0x142399ea0: per-bone weighted sum with shortest-arc sign against the accumulated quaternion, divided by the total weight there); no GPU compute pass. 117 instead: new clip starts at **from=0.0, to=1.0** and fades old clip to **to=0.0**; weights are **normalized per 0x30-byte record** by `max(sum, 1e-4)` on the CPU into `SamplingCommand.Weight` (F+0xd0), and the GPU BlendBones accumulates the already-normalized weighted rotation/translation with a sign flip against the accumulated rotation and `QuaternionToMatrix` normalizes once (scale fixed 1.0); one `SamplingCommand` per clip*bone and one `BlendCommand` per record; key sampling is on the GPU from 16-byte compressed keys resampled at 100 ms*2^k (default 100 ms at load), and the time state is a ms fixed-point accumulator on the CPU (whole/frac) that wraps on `period` or clamps at `period` when `loops` is reached.
- Blend duration in 117 is **not always 166 ms**: (a) new clip when no other clip is in that lane group uses `overlap = trunc((element+0x18 - StartTime) * seqSpeed)`, fallback 166 ms if 0; (b) new clip when another clip already runs (`record+8 > 0`) uses run-node word `[seq+0x30]` (sequence start's spanArg7 clamped 0xFFFF; fallback 166 ms if 0), ignoring `overlap`; (c) old clip fade-out uses run-node word `[seq+0x32]` (same spanArg7 / 166 ms fallback if 0), with **cut to 0 ms** when `LoopCount>0 && seqEnd<eventEnd` or `not Looped && clippedEnd-seqStart == config duration [config+0x4c]`; (d) immediate stop/release uses from=0,to=0,begin=end=now; (e) 166 ms (`0xA6`) is the coded fallback at 0x142477f8f and 0x142478226, the object's `CurrentSequenceBlendTime` default, and the feedback command immediate at 0x143c31146. Anno 1800 uses the overlap/fallback word `S+0x28` for start and `S+0x2A` for fade without the 117 "other clip running -> +0x30" override.
- Viewer today (files read only): `rust/app/src/together.rs` for 117 reads only the two 166 ms fallback immediates (0x142477f8f, 0x142478226; `is_by_tracks=false`) and uses 166 ms for both rise and fall, normalizing all clips of a model as shares of their sum; `fades.rs` also uses a fixed 166 ms span (read at 0x143c31146) for sequence takeover with floor 0. `rust/files/src/animation.rs` + `clip.rs` resample at 100 ms (the `6b c8 64` step and limit-byte 0 check), matching the default 100 ms key table, and `figure.rs::within` implements modulo/clamp by loops/scale. Missing in the viewer versus this rule: the `overlap` blend-in when no clip runs in the group; the run-node words +0x30 / +0x32 (and their cut-to-0 cases); the `max(sum, 1e-4)` normalization (viewer divides by plain sum; differs only when sum < 1e-4 or multi-group); own weight scale `[seq+0x38]` if not 1.0; the distinct per-lane-group record structure and expiry behavior.

**Checked with.** A 5200 ms clip with default step 100 ms: `framesPerTrack = (100 + 5200 - 1)/100 + 1 = 53`; elapsed 5150 ms -> `whole % 5200 = 5150`, `FrameIndex = 51.5` (keys 51/52, t=0.5); with `loops=1` at 5200 ms -> `whole/5200 >= 1` -> `framePos = 5200`, `FrameIndex = 52.0` (last key, t=0). The shipped goat example in this section (5200 ms + 2000 ms at speed 1, fallback 166 ms) gives the weights already listed there (shares A/B 0.5/0.5 at 83 ms; 0.8/0.2 at 2083 ms; A=1 at >=2166 ms), with the correction that the 2000 ms clip's fade-out span is `[seq+0x32]` (default 0 -> 166 ms) and its expiry F+0x88 is set to `begin+166`, not EndTime. No new shipped-file sweep was run for this block.

**Left over (UNKNOWN):**
- `0x142527e20` -> protected `0x14ac7f800` (body; what expiry actually clears/frees). Only the call condition `now >= [F+0x88][slot]` and the protected jump are proven.
- `0x142526810` -> protected `0x14ac7b230` (BlendCommands buffer (re)allocation body; called when `A+0x8a8 > [buf+0x50]>>5`), `0x142526f80` -> protected `0x14ac7f430` (figure lookup from model handle), `0x14a3e1f00` (called by 0x1422fc320; clip allocation/append into A+0x648/A+0x140), `0x14aa393d0` (caller of 0x142478080), `0x14a200460` via `0x1422abb90` (time value used for fade begin; exact source UNKNOWN).
- How records in the F+0x1e8..+0x1f0 list get their slots' normalized weights: `0x142528020` is proven only for the F+0x200..+0x208 list, although 0x142526580 emits BlendCommands for both; whether that list shares slots from F+0x200 records or is legacy/secondary was not traced.
- Resize filler content for a clip/bone that fails the A+0x660/A+0x7c8 checks (`{0, old, 0, 1.0}`); its actual effect when such a record is emitted is UNKNOWN.
- What sets manager `+0x588` (the k limit for step 100*2^k) after loading, and whether the limit ever differs from 0 in play (NOT TRACED; loading passes 0 per existing §11). What `0x1424ce3e0`'s spanArg7 callers pass besides the runtime object's default 166 and the feedback script's 166 was not traced.
- `0x1424ce3e0`/`0x1424cf1a0`/`0x1424ceed0` sequence-start caller chain is beyond the animation manager (only the run-node word writes are proven here).
- NaN in 0x142528230 when `end == begin` (span 0 / immediate cut): the SSE `vmaxss/vminss` sequence at 0x1425282ba..2be returns 1.0 on NaN in this operand order; the same-frame expiry gate normally removes/cuts the slot, so the practical effect of the NaN path was not checked in play.

**Checked in the installed exe by the people chat, 2026-12-27: clip advance, frame, shares and the cut HOLD.** Read again: `0x142528350`, `0x142528020`, `0x142528230`, `0x1422fbf40` (`6B C8 64` at `0x1422fc02a`), the spans in `0x142477cf0` (`0F B7 7E 30` at `0x142477f80`, `B8 A6 00 00 00 | 0F 44 F8` at `0x142477f8f`) and in `0x142478080`: `41 39 5A 58 | 76 05 | 3B C1 | 0F 42 D3` at `0x14247822d` (LoopCount above 0 and replaced before its end: 0 ms), `38 5D 58 | 75 0B | 8B C6 | 41 2B C1 | 3B 45 4C | 0F 44 D3` at `0x142478238` (not looped and ended exactly at its length: 0 ms). Not read again: the command and buffer uploads, `0x1424ceed0` beyond its two stores.
What follows for our files:
- `fades.rs` has the second cut, **not the first**: a clip with a LoopCount that is replaced early has to go at once. Shipped: 432 of 237,902 ANIMATION entries of 117 have one. Open, to be built per game (Anno 1800 has the same test on its own proof, ANNO1800-ANIMATION-MAP.md 4.3.1).
- The blend-in by `overlap` when no other clip runs cannot be seen: the share of a clip that is alone is `w / max(w, 0.0001)`, which is 1 within the first picture. Nothing to build; the same for the `max(sum, 1e-4)`.
- Step, wrap and stop at the last frame are as in `clip.rs` and `figure.rs::within`.

#### 3.4.2 Job 101 (Anno 117): how a sequence runs through the files mounted on an object (2026-12-28, installed `Anno117.exe` raw `code`/`short`/`bytes` + shipped files)

confirmed 2026-12-28 by `files`, read again in today's exe: in (a) 0x1424ce3e0 and 0x1424cf340 (a mounted file without the number starts nothing), in (b) the length at 0x1424d877b to 0x1424d8884 and the clock 0x142476c10; beside them the setup 0x1424ce130 and the draw test 0x1424b41db. Used in `rust/files/src/sequence.rs` (`Sequences::handed`), `parts.rs` (`Walk::hands`) and `rust/app/src/plays.rs` (`longest`). Not read again: (c), (d), the fade of what is cut.

**Boundary:** installed `Anno117.exe` (390,386,168 B); code at `>= 0x1478ed000` (protected `.code`) was not read; anything behind a jump there is UNKNOWN (named below). The same four letters as Anno 1800 job 98, proven independently in 117.

### (a) `0x1424ce3e0` and the FILE children (PROVEN, raw `code`/`short` verified)

- **Function `0x1424ce3e0(player, seqId, startMs, speed, flag, arg6, arg7)`** (351 B; callers incl. `0x1422e2c60`, `0x1422e4080`, `0x1423495f0`, `0x1423d0900`, `0x14248b7f0`, `0x1424d0df0`, `0x1425564a0`; alternate wrapper `0x1424ce540` also calls `0x1424cf340`/`0x1424ceed0`). `player` is a scene-node layer with child vector at `+0x18 .. +0x18 + i[+0x20]*8` and run list head at `+0x28`.
- **Step 1 — FILE children are recursed first with the same arguments:** loop `0x1424ce404/425/42d..496` over the child pointers `q[player+0x18 + i*8]`; for each nonnull child whose `vt1()` (`0x1424ce44e FF 50 08; cmp eax,1`) is **1** (FILE node) and whose nested layer `q[child+0x30]` is nonnull (`0x1424ce456 mov rcx,[rdi+30h]; test rcx,rcx`), calls itself at `0x1424ce47e call 0x1424ce3e0(q[child+0x30], seqId, start, speed, flag, arg6, arg7)` with the same arguments (`0x1424ce466..47e`: `[rsp+30]=arg6`, `[rsp+28]=arg7`, `r8=speed`, `edx=seqId`, byte `[rsp+20]=flag`, `xmm3=speed`) and ORs the child's result into `sil` (`0x1424ce483 or sil,al`). Other child kinds are skipped.
- **Step 2 — takeover / truncation of the player's running sequences (`0x1424cf1a0`):** after the FILE recursion, `v10 = (arg6 == -1) ? arg3 (startMs) : i[q[q[0x14746f610]+0x3dc8]+0x2c]` (view clock now ms; `0x1424ce4a0 41 83 FF FF cmp r15d,0FFFFFFFFh; 0x1424ce4a6..b9`); calls `0x1424cf1a0(player, v10, u8(flag), arg7)` at `0x1424ce4ce`. `0x1424cf1a0` (415 B): computes `now` from layer bit `0x1000` (`0x1424cf1c0..e2`); walks active runs at `player+0x28` (`0x1424cf1ed/207`): if its flag byte `arg3 != 0`, adjusts the new start for that run via `0x142477170(run, start)` (`0x1424cf215`, loop-phase alignment: returns start unchanged if `start > now` or `start > 0`; else computes `period = i[config+0x4c] / max(run.speed, 1e-6)`, `r = fmod(now - start, period)`, if not looped and `r > period` adds period, returns `now - trunc(r)` or 0); then if run active (`b[run+0x24] & 1`) and new start `<u i[run+0x2c]` (current end limit), sets **`i[run+0x2c] = newStart`** and **`w[run+0x32] = min(arg4 (fade ms), 0xFFFF)`** (`0x1424cf228..23d`: `89 [v10+2Ch]`, `w[v10+32h]`); runs whose `run+0x48 != -1` stay, otherwise if `now >= endLimit + fadeWord` they are freed immediately (`0x1424cf245..2f4`, `0x14aa2d250` protected called at `0x1424cf292`). So new start cuts existing runs at the new time with fade.
- **Step 3 — only the last matching SEQUENCE child is started:** `0x1424ce4d8 call 0x1424cf340(player, seqId)` (133 B). `0x1424cf340`: takes config pointer `q[player+0x10]`; walks vector `[config+0x88 .. +0x90]` from the last index `((end-begin)>>3)-1` down to 0 (`0x1424cf35f..377`, `0x1424cf3a7 sub v2,1; jns`); for each node: null → return 0; **`vt1()==8` (SEQUENCE) else return 0 immediately** (`0x1424cf396 FF 50 08; 0x1424cf399 83 F8 08; 0x1424cf39c 75 0B jne 0x1424cf3a9` — it stops at the first non-SEQUENCE, does not skip it, so only the trailing contiguous SEQUENCE children are searched); match if `i[node+0x48] == seqId` (`0x1424cf39e 39 6B 48 cmp [rbx+48h],ebp; je 0x1424cf3c0`); returns first match from the end, else 0 (`0x1424cf3a9 33 C0 xor`). No id-0 / first-sequence fallback.
- **Step 4:** if match, `0x1424ce50b call 0x1424ceed0(player, seqConfig, startMs, speed, weight=1.0f, flagByte, phaseId, spanMs)` (`0x1424ce4e2 vmovss xmm0,[0x146323cb0]=1.0f`) creates one run node; if no match it returns the OR of child results and starts nothing. `0x1424ceed0` guard: `qword[seqConfig+0x20] == 0` (no tracks) returns false without allocating (`0x1424ceee0 48 83 7A 20 00; 0x1424ceef8 0F 84 84 02 00 00 je`); `phaseId == -1` uses `startMs`; `phaseId != -1` scans the active ring `[layer+0x28]` for a run whose config `i[+0x48]` equals phaseId, and if found phase-aligns `start = now − trunc(float((i64(newDur)*progress)/oldDur) / (speed * newConfig.Speed))` with `progress = trunc(f[oldRun+0x44]) + trunc(float(i[V+0x34]) * f[oldRun+0x34])` (`V=q[[0x14746f610]+0x3dc8]`, `now=i[V+0x2c]`, `oldDur=i[oldConfig+0x4c]`, `newDur=i[newConfig+0x4c]`; `0x1424cf085..0ea`), or **start = 0 if no matching active run** (`0x1424cef44 49 8B EE` with `r14=0`); if `flagByte != 0` the start goes through `0x142477170(run, start)` (`0x1424cefdc..0x1424cefec`) which keeps start when `start > now` or `start > 0`, else returns `now − trunc(fmod(now − start, period))` with `period = duration / max(run.speed, 1e-6f)`, or 0 when the result is 0 (`0x142477170`). Run node fields set by `0x1424ceed0` (`+0x10` layer, `+0x18` config, `+0x20` SequenceID, `+0x24` flags bit0 active init 1, `+0x28` start, `+0x2c` end limit 0x7FFFFFFE, `+0x30` blend word, `+0x32` fade word 0, `+0x34` speed = caller speed × config.Speed, `+0x38` weight scale 1.0, `+0x3c` local 0, `+0x40` prev local -1.0, `+0x44` wrapped 0, `+0x48` last ms -1, `+0x4c` loop 0, `+0x50` event list; inserts into ring `[layer+0x28]` and sets bit 0x40 of placed object `+0x118`). Either way `0x1424ce527 mov dword [r14+40h],0` (`41 C7 46 40 00 00 00 00`) resets the player layer's effect clock.
- **Sibling `0x1424ce540`** (478 B): same FILE recursion (calls itself at `0x1424ce616`), takeover `0x1424cf1a0` with fade span hard-coded **166 ms** (`0x1424ce65e`), two `0x1424cf340` lookups (`0x1424ce668` for arg3, `0x1424ce67a` for arg6) and starts each found id via `0x1424ceed0` with span 166 (`0x1424ce6ab`, `0x1424ce6dd`); only callers are protected or itself. **Layers' runtime children** are built by `0x1424ca0d0` from config children `[config+0x88..+0x90]`: creates each node with `0x142557140([0x1472e72d0], kind, child, layer)` (kind 1 FILE: 64 B pool `+0x6ea0`, vtable `0x14556bfb0`, slot 1 getter `0x1403d4d80` returns 1; kind 8 SEQUENCE: config vtable `0x1455901f8`, slot 1 `0x1404c5340` returns 8; ConfigType name table `0x146bdafe0`: index 1 "FILE" `0x14544c0b0`, index 8 "SEQUENCE" `0x145569cd8`), stores it in layer array `[layer+0x18 + i*8]` (`0x1424ca1e2 48 89 04 D1`), calls slot +0x30, then resets counters `0x1424ce130`; a FILE node's slot +0x40 (`0x14232c850`) creates the nested file root with `0x142557600` and stores it at **FILE node `+0x30`** (`0x14232c7f4 48 89 43 30`) — that is the layer `0x1424ce3e0` recurses into.
- **Answer in one line:** the start recurses first into every FILE child layer with the same id/start/speed/flag/arg6/arg7; a FILE child without that id still gets its currently running sequences truncated/faded at the new start time by the takeover `0x1424cf1a0`, finds no matching SEQUENCE in `0x1424cf340`, starts nothing, and does not fall back to another id; at top level no matching sequence id likewise starts no run (only cut running ones).

### (b) Where the length comes from, what `Looped` does, and the clock per mounted file (PROVEN, raw `code`/`short` verified; old sound.md job 128 confirmed)

- **Length = largest `EndTime` over all TrackElements of all Tracks, in ms, stored `i[config+0x4c]` (u32/i32).** Sequence config finalizer `0x1424d8740` (1249 B; called when a config is built from `0x1424d73f5`, `0x1424d778c`, `0x1424d797f`, `0x1424d7a95`, `0x1424d947c`) resets `i[arg1+0x4c] = 0` (`0x1424d877b C7 46 4C 00 00 00 00`), clears ordered map `config+0x28` and set `config+0x38` (`0x1424d8763..76`), walks every Track vector (`config+0x18` tree) and every non-null element `e`: inserts into start-time map (`0x1424d87d9..8874`) and updates **`i[config+0x4c] = max(i[config+0x4c], i[e+0x0c])`** (`0x1424d8879 41 8B 4E 0C mov ecx,[r14+0Ch]; 0x1424d887d 39 4E 4C cmp [rsi+4Ch],ecx; 0x1424d8880 0F 43 4E 4C cmovae ecx,[rsi+4Ch]; 0x1424d8884 89 4E 4C mov [rsi+4Ch],ecx`). All element types count (including type 3 EndTime); type-3 elements are additionally inserted into the pointer set `config+0x38` (`0x1424d888d FF 50 08; cmp eax,3; jne 0x1424d8956`, insert `0x1424d894d`); overlapEnd `e+0x18` only for type 0 (`0x1424d8a00..90`). A zero duration makes the start scheduler `0x142477260` return at once (`0x14247729f`).
- **Running clock per run node `R` — `0x142476c10(R, ctx, maskPtr, outChanged)` (922 B, called from `0x1424cec30` at `0x1424cec8e`):**
  1. `now` ms = `layer+0x44 & 0x1000` ? `i[[0x14746f0c8]+0x320]` : `i[q[q[0x14746f610]+0x3dc8]+0x2c]` (`0x142476c4b..7b`); return if `now <u i[R+0x28]` (start) or `now < i[R+0x48]` (last ms) (`0x142476c81/c8d`).
  2. First tick (`i[R+0x48] == -1`): `i[R+0x48] = i[R+0x28]`; if layer flag bit `0x800` calls protected `0x14aa3e430` via wrapper `0x1424786c0` (`0x142476cb9..ccb`).
  3. `delta = float(now) - float(lastMs)`; `step = delta * f[R+0x34]` (speed = caller speed × config.Speed); `local = step + f[R+0x3c]`, stored `f[R+0x3c]` (`0x142476cef..fd`).
  4. End bit1 of `b[R+0x24]`: set if already set or `local >= float(u32[i[config+0x4c]])` (`0x142476d02..26`).
  5. If `config+0x58 (Looped) == 0`: `local = min(local, float(duration) - 0.001f)` (`0x142476d29 44 0F B6 76 58 movzx r14d,[rsi+58h]`; `0x142476d33 test; 0x142476d38 vsubss xmm0,xmm1,[0x1463237a4]=0.001f`; `0x142476d40 vminss`; `0x142476d44 vmovss [rdi+3Ch],xmm3`). If Looped != 0 raw `local` keeps growing.
  6. If `duration > 0`: `f[R+0x44] = fmodf(local, duration)` (`0x142476d53 vdivss xmm2,xmm3,xmm1; 0x142476d5b vcvttss2si rbp,xmm2` loop index; `0x142476d60 call 0x1451e0328 fmodf`; `0x142476d71 vmovss [rdi+44h],xmm1`; `0x142476d76 mov [rdi+4Ch],ebp`). For duration <= 0 both wrapped time and loop index = 0 (`0x142476d6b`).
  7. RestartEffects branch (see (d)); then if `step > 0` and `now < i[R+0x2c]` end limit and (`loopIndex == 0` or `Looped != 0`) and (`step != 0` or first tick): calls start scheduler `0x142477260(R)` at `0x142476f11` then active-event tick `0x1424777d0(R, maskPtr, outChanged)` at `0x142476f24`; otherwise calls only `0x1424777d0` at `0x142476f39`.
  8. At `now >= i[R+0x2c]`: calls protected `0x14aa2f540(R,0)` and `0x14aa429a0(R)` (`0x142476f48..50`), clears flag bit0 and sets bit1, `f[R+0x40]=f[R+0x3c]`, `i[R+0x48]=now`; `0x1424cec30` removes runs whose flag bit0 is cleared, calls protected `0x14aa2d250(R)` (`0x1424cecd2..d6`) and frees the node (`0x1424cd5...`/`0x1424cf...` pool).
- **Separate field / consequences of `Looped`:** type-0 `e+0x18` overlapEnd = `max(previous same-ModelID element EndTime, own StartTime)` (first = StartTime), computed only by `0x1424d8a6f..90` for blending, not duration (`0x1424d8a6f..90`: `mov eax,[r8+28h]...`). `Looped 0`: raw clamps at `D-0.001`; loop index 0; events fire once; type-0 clip with `Animation.LoopCount==0` starts with `loops=1` (`0x142477df4..e04`); clip end fade cut to 0 if `clippedEnd-runStart == D`, else span `word[run+0x32]` or 166 ms (`0x142478080` `0xA6`). `Looped 1`: raw unbounded; `wrapped=fmodf(raw,D)` in `[0,D)`; loop index increments; events repeat at `StartTime + D*loop`/`EndTime + D*loop`; type-0 clip `LoopCount==0` stays `loops=0` (infinite wrap); no plain consumer of flag bit1 (ended) found; one-shot natural end sets bit1 but does not clear bit0. Shipped: 30,327 `ConfigType SEQUENCE` in 19,444 `.cfg` (3,258 files carry 30,327 RestartEffects/DisableEffects and 33,304 `Looped` elements incl. type-3); sample `institution_01.cfg` line 2818 Looped 1 / line 2824 EndTime 13333 ms; common EndTimes 13333 (2305), 600 (1484), 7000 (1245), 10000 (1131).
- **Per mounted file, not one clock for the whole object:** the run list lives at each layer/player `+0x28`; `0x1424cec30(layer, ctx, ctx+0x3c, out)` ticks every run of that one layer; each FILE child layer (created from FILE node `+0x30` and reached by `0x1424ce3e0` recursion; FILE node slot `+0x40` `0x14232c850` calls `[child+0x30]` slot `+0x40` at `0x14232ca0e FF 50 40`, ticking nested layer) has its own runs, own effect timer `+0x40`, own flags `+0x44`, and its own `0x1424ca3e0` layer tick (the root object's and every nested file's root call `0x1424ca3e0` per picture; `0x1424adcf0` calls it at `0x1424adf88`). **No separate wall clock per file:** all layers read the same ms clock (view clock normally; layers with `+0x44 & 0x1000` use `[0x14746f0c8]+0x320`, e.g. construct-dust spawn sets bit 0x1000 at `0x1424d2486`), while **each run node owns its clock state** (start, lastMs, raw, wrapped, loop index, speed, stop limit, fade span). Different D/Looped/Speed → different loop index/wrapped; same start/last frame → in step. *Viewer:* length `max EndTime` (ms) per sequence, own local clock per layer/FILE child, wrap per `Looped`, clamp for non-looped. *Finds it again:* `0x1424d877b`, `0x1424d8879..8884`, `0x142476d29..d76`, `0x1424cec8e`, `0x142477df4..e04` (loops=1).

### (c) TrackElement types and what each does (PROVEN, raw `code`/`short` verified in today's exe)

- **Common element record and factory:** Track reader `0x1424d7ca0` reads `TrackID` (`0x1424d7da6`) and appends parsed elements to track vector node `+0x28` (`0x1424d85e6..601`). Factory `0x1424d8120` reads `<Type>` (default 4 at `0x1424d8242`), switches 0..3 (`0x1424d83c0 test r12d,r12d`; `je` branches to 0/1/2/other; Type 4/other skipped at `0x1424d85ba`), allocates from per-type pools of `[0x1472e72d0]`, initialises defaults, then calls type tag reader via vt3 (`0x1424d85cc call qword ptr [rax+18h]`). Type 0 clip vtable `0x1455880b8` (`0x1424d858e`), fields ModelID `+0x10`, AnimationID `+0x14` (zeroed `0x1424d8591`), overlapEnd `+0x18`; tag reader `0x14aa2a130` (`ModelID`→`+0x10` at `0x14aa2a169`, `AnimationID`→`+0x14` at `0x14aa2a192`). Type 1 particle vtable `0x145588128` (`0x1424d8524`), ParticleID `+0x10` zeroed `0x1424d8527`, reader `0x14aa2c7e0` (`ParticleID`→`+0x10` `0x14aa2c819`). Type 2 condition vtable `0x1455880f0` (`0x1424d84b7`), Condition mask `+0x10` zeroed `0x1424d84ba`, reader `0x14aa2b260` (`Condition`→`+0x10` `0x14aa2b299`). Type 3 sound vtable `0x145587d48` (`0x1424d8430`), fields GUID `+0x10`, Looped `+0x14`, ModelID `+0x18`, SkeletonID `+0x1c`, BoneID `+0x20`; defaults `q[+8]=0` Start/End, `i[+0x10]=0`, `b[+0x14]=0`, `q[+0x18]=-1`, `i[+0x20]=-1` (`0x1424d8428..449`); reader `0x14aa4bef0` (`0x14aa4bf00 call 0x142478d50`; `GUID`→`+0x10` `0x14aa4bf29`; `Looped` bool→`+0x14` `0x14aa4bf52`; `ModelID`→`+0x18` `0x14aa4bf7b`; `SkeletonID`→`+0x1c` `0x14aa4bfa4`; `BoneID`→`+0x20` `0x14aa4bfcd`). Vtable slot 1 (`[e.vt]+8`) pure kind getter: `0x140394c00` 0, `0x1403d4d80 B8 01 00 00 00 C3` 1, `0x1404c2a80 B8 02 00 00 00 C3` 2, `0x1404c2290 B8 03 00 00 00 C3` 3. Common base reader `0x142478d50` reads `StartTime` → `+0x08` (`0x145588e00`, default 0, call `0x14042dec0` at `0x142478d84`) and `EndTime` → `+0x0c` (`0x145588e18`, default 0, `0x142478dad`), both i32 ms. **At parse a Type-0 element with StartTime == EndTime is discarded** (`0x1424d85d4 8B 43 08 39 43 0C 75 0A`; freed via `0x14255b8a0` at `0x1424d85df`, not pushed). Sequence load `0x1424d8740` computes overlapEnd `e+0x18 = max(previous same-ModelID element EndTime, own StartTime)` for Type 0 only (`0x1424d8a6f..90`). No LoopCount/Scale on element records (those are ANIMATION entries for Type 0).
- **Start scheduler `0x142477260(run)`** (942 B, called by clock `0x142476c10` at `0x142476f11`): `dur = u32[config+0x4c]`, return at once if 0 (`0x14247729f`); `prev = f[run+0x3c]`, `wrapped = f[run+0x44]`, `loop = i[run+0x4c]`, `prevWrapped = fmodf(prev, dur)` (`0x1424772bb call 0x1451e0328`). **Loop-wrap branch** (`trunc(prev/dur) < loop`, `0x1424772dc`): threshold `int(max(wrapped,prevWrapped))`; for elements with `StartTime > threshold` and `StartTime == EndTime` (`0x142477341 cmp`), builds event `{startAbs=StartTime+dur*loop, endAbs=EndTime+dur*loop, kind=8, id=-1, element}` (`0x142477347..36f`) and calls thunk `0x142477610 E9 5B D6 5B 08 jmp 0x14aa34c70` (`0x14247737d`); if it returns true allocates 56-byte record via `0x144f1cbf0` and appends to circular ring `run+0x50` (`0x142477391..3d4`, count `run+0x58`). **Normal branch** (`0x142477441..`): starts at first map entry with `StartTime > int(prevWrapped)`, iterates while `wrapped >= float(StartTime)`; `startAbs=StartTime+dur*loop`, `endAbs=EndTime+dur*loop`; skips if `float(startAbs) < prevWrapped` or `raw < float(startAbs)`; builds event `{startAbs,endAbs,kind=0,id=-1,element}` and calls `0x14aa34c70`; accepted → appends same record. **Every element type is scheduled once per loop at `StartTime + dur*loop`**; zero-length tail gets `kind=8`; `Looped 0` loop index stays 0 (once); `Looped 1` re-arms every period D. Record layout 56 B: payload at `+0x10`: `StartTimeAbs i32 +0x10`, `EndTimeAbs i32 +0x14`, state dword `+0x18` (initial 0 or 8; bit0=started, bit1=ended, bit2=4 paused, bit3=8), `+0x1c=-1`, element pointer `+0x20`, context `+0x28..+0x37` (`kind i32 +0x28`, `node ptr +0x30`).
- **Event acceptance dispatcher `0x14aa34c70(run, &event)`** (457 B, readable in today's exe; old "protected >=0x1478ed000" boundary note is wrong/outdated): calls `e.vt1()` (`0x14aa34c8c FF 50 08`); **type 0** → `0x14aa34d46` resolves model node via `0x1424cabe0(layer,2,ModelID)`; if clip `+0x58==0` and event kind==0 goes to shared gate `0x14aa34db1`, else returns `local < EndAbs`; **type 1** → `0x14aa34cd3` resolves particle node `0x1424cabe0(layer,4,ParticleID)`; node/effect missing → returns true; effect looped `b[effect+0xC]!=0` (`0x14aa34d0f 80 79 0C 00 0F 85 ...`) → shared gate; non-looped effect → true only if `local < EndAbs`; **type 2** → `0x14aa34c9f je 0x14aa34dff` returns true unconditionally; **type 3** → `0x14aa34cb2 80 7A 14 00` if `Looped != 0` returns true (no action here), else tail-jumps `0x142478550` → `0x14aa3afb0(run, element)`; type ≥4 returns false. **Shared gate `0x14aa34db1`:** constant `[0x1566bb11c]^0x872B4DC0 = 0` (bytes at `0x1566bb11c` `c0 4d 2b 87`): if `loop > 0` or `local >= EndAbs`, accepts only when `run+0x40 == -1.0` (first tick); on accept sets record `state |= 2` (`0x14aa34df5 83 4B 08 02`) and `EndAbs = 0x7ffffffe` (`0x14aa34df9 C7 01 FE FF FF 7F`) so the event never ends at its EndTime (looped effect / looping clip runs until run end).
- **Active-event tick `0x1424777d0(run, maskPtr, outChanged)`**: walks ring `run+0x50`; for `raw < EndTimeAbs` and state bit0 clear: calls `e.vt1()` (`0x14247784f FF 50 08`); **0** → `0x142477935` calls `0x142477cf0(run, record+0x10)` clip start, true sets bit0 (`0x142477949 83 4B 18 01`); **1** → `0x142477894` particle start (below), true sets bit0; **2** → `0x142477875` calls `0x1424779f0(run, record+0x10, maskPtr, outChanged)` then jumps `0x142477949` sets bit0; **3/other** → `0x142477862 jne 0x14247794d` skip, no action, bit0 stays clear. End path (`raw >= EndTimeAbs`, `0x14247799e..`): if state bit1 clear: if bit0 set calls thunk `0x142477c00 E9 CB 17 5C 08 jmp 0x14aa393d0(run, record+0x10, outChanged, 0)` (`0x1424779bc`), then unlinks/frees record and decrements `run+0x58` (`run+0x60` vector sources are separate, see Type 3). `0x1424777d0` also calls `0x1424779f0` on already-started active records (started branch `0x14247798a`) for per-tick weight/pause/condition work; `0x1424779f0` type switches by vt1: type 0 weight update (`0x1424783e0`, writes `f[model+0x70+idx*20]=run+0x38` at `0x142477bdb`), type 1 pause/resume (below), type 2 OR condition mask (below), type 3 returns true (no action, `0x142477a30 je 0x142477be1`).
- **Type 0 — MODEL clip:** start `0x142477cf0(run, record+0x10)` resolves model node `0x1424cabe0(layer,2,ModelID)` (`0x142477d36`), checks AnimationID in `[config+0xd0..+0xd8]` list, requires ANIMATION `Scale +0x5c != 0` (`0x142477de6 0F 84 6F 02 00 00`), `LoopCount +0x58 == 0` with sequence `Looped == 0` becomes 1 (`0x142477df4..e04`), resolves LOD `[config+0x150 + index*8 + 8]` / RDM `[LOD+0x18]`, calls clip start `0x14252b0d0(lodIndex, [node+0x30], rdmData, anim+0x60, startMs, blendMs, loops, speed, weightScale)` at `0x142478039`; on success calls `0x142478a80(record+0x28)` (`0x142478052`) which increments MODEL node byte `+0x6E` if `<0xFF` (`0x142478a8d..a98`) and returns true. End handler `0x14aa393d0` (`0x14aa393e4 mov eax,[rdx+18h]` = context kind): **kind 2 (MODEL) decrements `node+0x6E`** (`0x14aa39401..0b: movzx eax,[rcx+6Eh]; test; dec al; mov [rcx+6Eh],al` at `0x14aa39409`), kind 1 (particle) decrements `node+0xC8` (`0x14aa39410..23` and calls `0x1424c6470`). Then type switch: type 0 calls fade-out **`0x142478080`** (`0x14aa394bc call 0x142478080`), which resolves ModelID/AnimationID, sets old slot weight `{from=current line share 0x142528230, to=0, begin, end=begin+span}`, writes expiry `[F+0x88][slot]=end`, clears record slot `-1`; span = word `[run+0x32]` or 166 ms (`0x142478226`, constant `0xA6`), cut to 0 when `anim.LoopCount>0 && seqEndAbs<eventEndAbs` or when sequence/loop ends (`0x14247822d..245`); `0x14aa393d0` type 0 also handles immediate cut flag. Old job 46 "UNKNOWN whether `+0x6E` lowers at clip end" is resolved: it lowers at `0x14aa39409`. (Type 0 element with Start==End never exists, above.)
- **Type 1 — PARTICLE:** start `0x142477894`: sets `*changed=1` (`0x142477898 41 C6 07 01`), resolves particle node `r8=0x1424cabe0(layer,4,i[element+0x10])` (`0x1424778b1..ba`), null → false; stores context `{kind=1, node}` at `record+0x28/+0x30` (`0x1424778c7..8e4`); if node counter byte `+0xC8` (for kind!=2; kind2 uses `+0x6E`; `0x1424778e9 83 7B 28 02 0F 45 C8`) is 0 and run speed `f[run+0x34] > 0`, calls `0x1424c4ea0(node, max(trunc(f[run+0x44])-StartTime,0), speed)` at `0x142477910` (wrapper `0x14ab80ab0`: sets `node+0x34 = 1.0/speed` `0x14ab80ac3`; if effect `[config+0xa0]` non-null and effect `+0xC == 0` non-looped: picks clock by parent node `+0x44 & 0x1000` (`0x14ab80ade`) and stores `node+0x30 = now_ms - elapsed_ms` (`0x14ab80af6`/`0x14ab80b0e`), so particle effect back-dates by `max(0, wrapped_local - StartTime)` and time-scales by `1/speed`); if `run+0x34 > 0` calls `0x142478a80(context)` at `0x142477924` incrementing `node+0xC8` if `<0xFF` (`0x142478aac..b0`) and clock-rebasing `0x1424c6470` (`0x142478ab9`), else sets `state |= 4` paused (`0x14247792d 83 4B 18 04`); success sets bit0 (`0x142477949`). Pause/resume in `0x1424779f0` type-1 branch (`0x142477a4b F6 47 24 04` = run flag bit2 speed changed): if new speed `run+0x34 == 0` and state bit2 clear → `0x142478ad0(record+0x28)` at `0x142477a70` decrements `node+0xC8` (`0x142478afe 88 88 C8 00 00 00`) and calls `0x1424c6470`; sets state bit2, changed=1; if speed > 0 and state bit2 set → `0x142478a80(record+0x28)` at `0x142477a9a` increments `+0xC8`, clears bit2, changed=1. `0x1424c6470(node)` clock rebase: if `+0xC8==0` return; if `==0xFF` writes `+0x34=1.0f` (`0x1424c6486`); reciprocal/recompute `+0x34`; if effect exists and non-looped re-anchors `node+0x30` using same two-clock rule (`0x1424c6508/651a`). End `0x14aa393d0` (if record bit0 set): kind1 decrements `node+0xC8` + `0x1424c6470`; type1 branch sets `*changed=1` (`0x14aa39465 C6 07 01`), checks `[node+counter] > 0` else re-resolves particle node via `0x1424cabe0(layer,4,ParticleID)` (`0x14aa394a1`) and returns true if found. If its `.rdp` effect is looped (`effect+0xC != 0`), dispatcher shared gate sets `state |= 2` and `EndAbs=0x7ffffffe`, so its EndTime stop is suppressed and it is switched off only at run end (`0x14aa2f540` calls `0x14aa393d0` on active events); a non-looped effect is accepted only when `local < EndAbs` at crossing and stops at EndTime.
- **Type 2 — CONDITION:** on start frame `0x142477875` calls `0x1424779f0(run, record+0x10, maskPtr, outChanged)` with `maskPtr = context+0x3c` (passed from layer tick `0x1424ca3e0`: `0x1424ca401 4C 8D 42 3C lea r8,[rdx+3Ch]` → `0x1424cec30` → clock); Type-2 branch `0x142477a3d..44`: `rax=element; ecx=i[rax+0x10]; 0x142477a44 09 0E or dword ptr [rsi],ecx` (`rsi=arg3=maskPtr`) and returns true (`0x142477be1 mov al,1`), caller sets state bit0; **also called on every already-started active tick** at `0x142477997` (started branch `0x14247798a`), same OR. After ticking, `0x1424ca3e0` copies the 72-byte record to layer `+0x48..+0x90` (`0x1424ca417/41c/42d`), so conditions field `+0x3c` lands at **`layer+0x84`** (base record read from `obj+0xb8/+0xd8/+0xf8` in `0x1424adcf0` at `0x1424add22/2a/37`). End handler `0x14aa393d0` type 2 returns true without touching the mask (`0x14aa3945e B0 01`); run-end `0x14aa2f540` calls same no-op. **No sequence code clears the mask bits**; they stay in `layer+0x84` (and object draw record) until an external mask write; whether another system clears `layer+0x84` in the same frame after the clock tick is UNKNOWN.
- **Type 3 — WWISE SOUND (117's own mechanism):** source records vector `run+0x60` (24-byte records): built on layer activation by **`0x14aa3e430`** (called from wrapper `0x1424786c0` in clock first tick if `layer+0x44 & 0x800` at `0x142476ccb`, and from layer enable **`0x1424ceb10`** at `0x1424ceb33` which loops all runs, sets `layer+0x44 |= 0x800` at `0x1424ceb4a 81 4F 44 00 08 00 00` and recurses into kind-1 child layers; layer disable **`0x1424ceba0`** loops runs calling `0x14aa429a0(run)` at `0x1424cebc3` and clears bit 0x800 at `0x1424cebda 81 67 44 00 F7 FF FF`). If `run+0x60` empty and interface `q[[0x14746f0c8]+0x88]` non-null (`0x14aa3e467`), it iterates ordered set `config+0x38` (all type-3 elements, built at `0x1424d8893 cmp eax,3`), de-duplicates by (ModelID,SkeletonID,BoneID), writes record: `+0x00` qword model node ptr = `0x1424cabe0(layer,2,ModelID)` if `layer && ModelID!=-1` else 0 (`0x14aa3e5d0/5e5`), `+0x08 ModelID`, `+0x0c SkeletonID`, `+0x10 BoneID` (`0x14aa3e5ec/f2/f8`); calls sound interface slot 1 (`0x14aa3e626 41 FF D1`) with `(record, tokenId = i[q[0x1472e7260]+0x20]+0x18` else -1); **if `element+0x14 (Looped) != 0` calls `0x142478550` → `0x14aa3afb0(run, element)` once at activation** (`0x14aa3e629 80 7F 14 00; 0x14aa3e635 E8 16 9F A3 F7`). **Start one sound `0x14aa3afb0(run, element)`** (361 B): finds matching source record via `0x142478a10`→`0x14aa43510` comparing `record +8/+0xc/+0x10` against `element +0x18/+0x1c/+0x20` (none → false, crossing not queued); **late rule:** `lateness = int(f[run+0x44]) - element.StartTime` (`0x14aa3b008 C5 FA 2C 57 44 2B 56 08`); if `max(lateness,0) > 100 ms` (`0x14aa3b008?` compare `0x64` / `0x14aa3b005 83 F9 64 76 0A`) and `b[element+0x14] == 0` (non-looped) → returns true but **drops sound** (`0x14aa3b00e 80 7A 14 00 0F 84 ... je`); if `run+0x10` layer non-null, walks parent chain to `vt1()==9` node and reads position `node+0xb8` (x,y 8 B) + `node+0xc0` (z 4 B) (`0x14aa3b079/85`), calls interface **slot 6** (`0x14aa3b0b9 41 FF D2`) with `(source_record, tokenId, &pos, 1)`; then always calls interface **slot 3** (`0x14aa3b0ef 41 FF D2`) with `(GUID=element+0x10, source_record, tokenId, 0)`, returns true. **Looped type-3 is not started per loop** (dispatcher returns true without `0x14aa3afb0`); it starts once at activation; **non-looped** type-3 calls `0x14aa3afb0` at every StartTime crossing each loop from `0x14aa34c70`; its tick record does nothing and never sets started bit, so EndTime removes record without calling stop. **Per-frame position update** in clock loop `run+0x60` after step>0 (`0x142476dd4..ec2`): if interface non-null, per record: `record+0` model ptr ==0 → position from context `[arg2]` 8 B + `[arg2+8]` 4 B (`0x142476e2f/e35`); else if `[model+0x38]!=0` walks to kind9 node and reads `+0x100` (8 B) + `+0x108` (4 B) (`0x142476e67/e75`); else reads `model+0x60` (8 B) + `model+0x68` (`0x142476e7d`); calls interface slot 6 at `0x142476ec2` with `(record, tokenId, &pos, 0)`. **Run end limit:** `0x14aa2f540(run,0)` (via `0x142477090` at `0x142476f48`) calls `0x14aa393d0` on every active event (`0x14aa2f570`), then interface **slot 5** per source record (`0x14aa2f5d7/5fa`) with `(record, tokenId)`, then clears ring (`0x1424ce610 call 0x142495ba0`); `0x14aa429a0(run)` (via `0x142478950` at `0x142476f50`) calls interface **slot 2** per source record (`0x14aa42a03/2d`) and clears vector; run removal `0x14aa2d250` (`0x1424cecd6` → wrapper `0x142476ba0`) calls `0x14aa2f540(run,1)` then `0x14aa429a0(run)`. **Sound interface identity:** `[0x14746f0c8]+0x88` = `CSoundInterfaceImpl` (120 B, vtable **`0x14571d4d0`**, string `"CSoundInterfaceImpl::m_WriteBufferCriticalSection"` at `0x14571d598`; created in `0x142ff5ab0`, stored `0x142ff5da2 4C 89 B0 88 00 00 00`; also `CSoundManager+0x140`), write-buffer queue (critical section `+0x40`, double-buffer index `i[+0x38]`, each queued record 0x30 B): slot1 `0x14325f840`→`0x14ede8ac0` command type 0 (`+4 tokenId, +8 source_record`); slot2 `0x14325f8f0`→`0x14eded100` type 1 (`+4 tokenId, +8 source` `0x14eded167`); slot3 `0x14325f9a0`→`0x14edf2360` type 2 (`+4 tokenId, +8 source, +0x10 GUID, +0x14 0` `0x14edf23d4/de`; returns if GUID==0); slot4 type 3; slot5 `0x14325fb60`→`0x14edf2490` type 4 (`+4 tokenId, +8 source`); slot6 `0x14325fc10`→`0x14edf3240` type 5 (`+4 tokenId, +8 source, +0x20 x,y, +0x28 z` `0x14edf32cc/d6/db`; skips when `arg5==0 && b[this+0x50]!=0`); slot7/8 type 6/7. **Consumer of these command types** (type 2 → Wwise PostEvent, type 4/1 stop/release, type 5 position) lies in obfuscated code (`0x14a430c91`, `0x150e668e1`, `0x151df7762`, `0x154a11676`) — **UNKNOWN**, names inferred from call sites; enqueue bytes proven. Shipped counts (job 128 confirmed): 2,977 type-3 elements in 338 `.cfg`: Looped 0 2,713, Looped 1 264; Start==End 708; 9/9/30 nonzero ModelID/SkeletonID/BoneID; example `roman_harbor_crane_large_01.cfg` sequence 100691457 (Looped 1) `GUID 37756 Start=End=0 Looped=0 BoneID=1`, `fire_burst_01.cfg` `GUID 41895 Start=0 End=1 Looped=0 ModelID=693 SkeletonID=3107782656 BoneID=192`. Viewer `rust/files/src/sequence.rs` reads only GUID/StartTime/Looped; lacks EndTime/ModelID/SkeletonID/BoneID, 100 ms late drop for non-looped, looped once-at-activation vs non-looped per-loop, position updates, and stop at run end.
- **Viewer / find again:** element factory `0x1424d8120` (`0x1424d83c0` type switch), base reader `0x142478d50`, type vtables/readers listed, scheduler `0x142477260` (`0x14247737d`/`0x1424774a0`), dispatcher `0x14aa34c70` (`0x14aa34c8c`/`0x14aa34cb2`), tick `0x1424777d0` (`0x14247784f`/`0x142477862`), handler `0x1424779f0` (`0x142477a44` OR condition, `0x142477a4b`), particle start `0x142477894`/`0x1424c4ea0`→`0x14ab80ab0`, counters `0x142478a80`/`0x142478ad0`/`0x1424c6470`, end `0x14aa393d0` (`0x14aa39409` model counter dec, `0x14aa394bc` fade), sound source build `0x14aa3e430`, sound start `0x14aa3afb0` (`0x14aa3b005`/`0x14aa3b0ef`), interface vtable `0x14571d4d0` slots `0x14325f840..0x14325fc10`, layer enable/disable `0x1424ceb10`/`0x1424ceba0`.
- **Left over / UNKNOWN:** consumer of `CSoundInterfaceImpl` command types 0..7 in obfuscated code; tokenId source `[0x1472e7260]+0x20 → +0x18`; `this+0x50` guard writer; kind of `vt1()==9` node not named (holds `+0xb8` position start and `+0x100/+0x108` per frame); whether another system clears `layer+0x84` conditions after tick; old job 46 protected boundary claim corrected (0x14aa... readable today).
**Own piece (d) — `RestartEffects` and `DisableEffects` (PROVEN; independent subagent pieces (a)-(c) follow below):**

- **SEQUENCE config block (0x60 B), reader `0x14abb9400` (wrapper `0x1424d7400` slot 0 of table `0x145590230`):** reads `SequenceID` -> `+0x48` (`0x14abb9424`, tag `0x14558a9d0`), `Speed` -> `+0x50` (`0x14abb944d`, `0x14556809c`), `EffectRestartOffset` -> `+0x54` int32 ms (`0x14abb9473`, `0x14558a9b8`), `Looped` -> `+0x58` bool (`0x14abb94a2`, `0x145588e0c`), **`DisableEffects` -> `+0x59` bool** (`0x14abb94cb`, tag `0x14558a9a8`), **`RestartEffects` -> `+0x5a` bool** (`0x14abb94f4`, tag `0x14558a9e0`). Defaults constructor `0x1424d72e0` (table `0x145590228`): `q[+0x50] = 0x3F800000` (`0x1424d73c3`: Speed 1.0f, offset 0), `word[+0x58] = 0x0001` (`0x1424d73cb`: Looped 1, DisableEffects 0), `b[+0x5a] = 0` (`0x1424d73bb`, RestartEffects 0). Shipped: 30,327 SEQUENCE entries in 3,258 `.cfg`; `RestartEffects 1` in 505, `DisableEffects 1` in 529, `EffectRestartOffset 1` in 4 (else 0).
- **Run node R / layer L:** run node created by `0x1424ceed0` (fields in sound.md job 128, confirmed): `q[R+0x10]` = layer object, `q[R+0x18]` = sequence config, `f[R+0x34]` = speed (`callerSpeed * config.Speed`), `f[R+0x3c]` = raw local time ms, `f[R+0x44]` = wrapped local time = `fmodf(local, duration)`, `i[R+0x4c]` = loop index `int(local/duration)`. Layer object L (scene node): `i[L+0x40]` = effect clock (ms, advanced each frame by view delta `i[q[q[0x14746f610]+0x3dc8]+0x34]`; the view's frame delta ms, cf. `dt=[env+0x34]/1000` in `ANNO117-06-ATMOSPHERE.md`), `i[L+0x44]` flags (bit 10 = `0x400` "effects disabled"), `q[L+0x28]` = head of active run list; `0x1424ca3e0` is the layer tick (called from `0x1424adcf0` at `0x1424adf88` and table slots `0x145590e60`/`0x145591420`), `0x1424ca890` the recursive effect-node tick (called from `0x1424adcf0` at `0x1424add74` and itself at `0x1424ca8fc`).
- **`RestartEffects` — resets the layer's effect clock on a looped run when wrapped local time equals `EffectRestartOffset`.** In clock `0x142476c10(run, ...)` (called per run per picture from `0x1424cec30` at `0x1424cec8e`): after storing wrapped local time (`0x142476d71 vmovss [rdi+44h],xmm1`) and loop index (`0x142476d76 mov [rdi+4Ch],ebp`), it loads `effectRestartOffset = float(u32(config+0x54))` (`0x142476d79 mov eax,[rsi+54h]`, convert `0x142476d85`) and tests `offset >= max(wrapped, 0)` and `wrapped >= offset` (`0x142476d90 vcomiss xmm2,xmm0; 0x142476d94 jb; 0x142476d96 vcomiss xmm1,xmm2; 0x142476d9a jb`; true -> `0x142476d9c mov al,1`), i.e. `wrapped == float(EffectRestartOffset)` and not NaN. If **`config+0x5a (RestartEffects) != 0`** (`0x142476da2 80 7E 5A 00 cmp byte ptr [rsi+5Ah],0; je 0x142476dca`), **`config+0x58 (Looped) != 0`** (`0x142476d29 44 0F B6 76 58 movzx r14d,[rsi+58h]`; `0x142476da8 45 84 F6 test r14b,r14b; je`), and the equality test true (`0x142476dad 84 C0 test al,al; je`), then:
  ```
  i[L+0x40] = trunc( (f[R+0x44] − float(u32(config+0x54))) / f[R+0x34] + 0.5 )
  ```
  (`0x142476db1 vsubss xmm0,xmm1,xmm2`; `0x142476db5 vdivss xmm1,xmm0,[rdi+34h]`; `0x142476dba vaddss xmm1,xmm1,[0x146323af0]=0.5`; `0x142476dc2 vcvttss2si rax,xmm1`; `0x142476dc7 89 43 40 mov [rbx+40h],eax`, rbx = layer). When the guard holds the expression is exactly 0.5, truncated to **0**, so the layer effect clock is restarted at 0 at that wrapped local time every loop (e.g., shipped `EffectRestartOffset 0` at loop start; equality is exact float equality, no tolerance). Otherwise this branch does nothing.
- **`DisableEffects` — freezes the layer's effect clock while any started active run asks for it.** In run updater `0x1424cec30(layer, ctx, ctx+0x3c, outBool)`: entry clears layer flag bit 10 (`0x1424cec43 81 61 44 FF FB FF FF and dword ptr [rcx+44h],0FFFFFBFFh`); walks active runs (flags `b[R+0x24] & 1`, `0x1424cec97 je` removal path; active branch `0x1424ced21`), skips if run layer null, or `(i[R+0x28] >= now)` (`0x1424ced53 39 4F 28 cmp [rdi+28h],ecx; 0x1424ced56 73 1E jae 0x1424ced76`; `now = layer bit 0x1000 ? i[[0x14746f0c8]+0x320] : i[[[0x14746f610]+0x3dc8]+0x2c]`, `0x1424ced25..53`), then tests **`b[config+0x59] != 0`** (`0x1424ced58 48 8B 47 18 mov rax,[rdi+18h]`; `0x1424ced5c 44 38 78 59 cmp byte ptr [rax+59h],r15b`; `0x1424ced60 74 14 je`). If set and layer bit 0x400 not already set (`0x1424ced62 8B 43 44 mov eax,[rbx+44h]; 0x1424ced65 0F BA E0 0A bt eax,0Ah; jb`), sets it (`0x1424ced6b 0F BA E8 0A bts eax,0Ah`; `0x1424ced73 89 43 44 mov [rbx+44h],eax`) and writes 1 to caller out byte (`0x1424ced6f 41 C6 06 01 mov byte ptr [r14],1`). Thus while any started active run has `DisableEffects=1`, `L+0x44 & 0x400` is set; when none is active it is cleared at entry each frame.
- **Consumers of bit 0x400 (both skip advancing `i[L+0x40]`):**
  - `0x1424ca3e0`: `0x1424ca410 F7 46 44 00 04 00 00 test dword ptr [rsi+44h],400h; 0x1424ca43a 75 14 jne 0x1424ca450`; only if clear: `0x1424ca43c mov rax,[14746F610h]; 0x1424ca443 mov rcx,[rax+3DC8h]; 0x1424ca44a mov eax,[rcx+34h]; 0x1424ca44d 01 46 40 add [rsi+40h],eax`. Bit set -> layer effect clock frozen.
  - `0x1424ca890`: same `0x1424ca894 F7 41 44 00 04 00 00 test dword ptr [rcx+44h],400h; 0x1424ca89b 75 14 jne 0x1424ca8b1`; only if clear `0x1424ca8a4..ae` adds `i[view+0x34]` to `[rcx+40h]`.
  - The run clock `0x142476c10` does not read `config+0x59`; sequence time/loop/events still advance with `DisableEffects` (only layer effect clock frozen). No shader `EffectsEnabled` field/clear was found in the 117 path (unlike 1800); whether shader side reads `L+0x40` is UNKNOWN.
- **Start reset beside it:** a new sequence start `0x1424ce3e0` zeros `i[L+0x40]` at `0x1424ce527` (`41 C7 46 40 00 00 00 00 mov dword ptr [r14+40h],0`) after starting own/child runs.
- *Viewer:* for 117 layers: `effectClock += frameDeltaMs` only when no active started run in the layer has `DisableEffects`; with `RestartEffects` on a looped run and wrapped local time == `EffectRestartOffset`, set `effectClock = 0`; sequence time/events unaffected. *Finds it again:* tags `DisableEffects`/`RestartEffects`, `0x142476da2` (`cmp byte ptr [rsi+5Ah],0`), `0x142476dc7` (`mov [rbx+40h],eax`), `0x1424ced5c` (`cmp byte ptr [rax+59h]`), `0x1424ca410`/`0x1424ca894` (`test dword ptr [..+44h],400h`). *Left over:* consumer of the out byte at 0x1424ced6f beyond this layer tick; shader/effect use of `L+0x40` not traced.

#### 3.4.3 Job 107 (Anno 117): which sequence a production building plays in which state (2026-12-28, installed `Anno117.exe` raw `short`/`code` verified + subagent 107A, own checks 21:09-21:15)

confirmed 2026-12-28 by `checks`, read again in today's exe: a factory does not work at a productivity of 0 or less (0x143725312 to
0x14372531e); the chooser 0x143725930 asks for event 0x44 + working (0x143725c5a) and keeps or pauses as the asset says; the modules
(0x14372644c to 0x143726561: one that works by itself is left out, one with its own feedback chooses itself). NOT read again: which
sequence an event stands for (0x14497a740), the second loop, and all of (b).
confirmed 2026-12-28 by `files`, read again in today's exe: the test whether it works (0x143724df0, the productivity 0x143725312 to 0x14372531e), the pick (0x143725930: the pause 0x1437259a2, the event 68 + working 0x143725c53, `UpdateMeshSequence` 0x143725db2, what is in hand 0x143725dca to 0x143725f85). For the table: 0x010F004F and 0x0106004E (0x143726099, 0x1437260f3) have the parts of a sequence in another order; that they mean 251691777 and 100696577 comes from 0x1547fdb80, which was not read again. NOT read again: how the pick is applied (0x143726370), the `.fc` part, 0x14ff35f00 and all else of the protected area. Used in `rust/files/src/opens_117.rs` (what an object opens with) and `rust/files/src/people/` (`People::at_work_117`).

**Short answer.** Chain in one line: component tick `0x1433c55b0` → FeedbackController update `0x143723bf0` → pending
countdown `0x143726370` apply, or flag `+0x3a` / cooldown expiry `0x1437253f0` re-evaluate → working test `0x143724df0`
(`working = 1` iff it returns 0) → chooser `0x143725930(ctrl, working)` plans a Mesh packed sequence + feedback type →
apply `0x143726370` calls `0x14375e900` (Mesh component 403) and `0x143724ce0` (feedback `.fc` track) + ModuleOwner
propagation. For a production building the decisive test is **`f[Factory7+0x1c8] > 0`** (`CurrentProductivity`).
Working=1 plays Mesh event **69** `MeshFeedbackWork` (packed `0x0F008301` = **251691777** "Work Neutral 1", fallback
Default **3000**) and feedback type **1 Work** (`FeedbackSequenceIDs[1]` = **1**); working=0 plays event **68**
`MeshFeedbackIdle` (packed `0x06006E01` = **100691457** "Neutral Idle 1") and type = asset `DefaultFeedbackSequence`
(default `0` Default; 5 assets override: Work ×4, Riot ×1). Exceptions: Recruitment progress → event 70; Monument →
hardcoded `0x010F004F` = 251691777 type 1; Warehouse → hardcoded `0x0106004E` = 100696577 "Neutral Negative 1" type 5;
`PauseMeshSequence` pauses the mesh sequence (`0x1422d3dd0`); `UpdateMeshSequence == 0` keeps the previous Mesh command.

##### (a) The function that picks the sequence, and the table

1. **Update `0x143723bf0` (663 B, vtable slot 4 of FeedbackController vtable `0x1457520b0`; only caller component tick
   `0x1433c55b0` at `0x1433c5618` over manager controller vector `+0x28..+0x30`).** *What it does:* per-tick driver of
   the feedback controller. (1) pending: if `b[ctrl+0x39]` then `i[ctrl+0x20] -= 1`; when `<= 0` → `0x143726370(ctrl)`
   then `b[+0x39]=0` (`0x143723c0b..c1b`) — state change delayed by countdown returned from protected
   `0x14ff35f00(ctrl)` (body UNKNOWN). (2) if `b[ctrl+0x3a]`: `0x1437253f0(ctrl)` then clear (`0x143723c1f..c2d`).
   (3) cooldown: if `b[ctrl+0x58] != 0`, compare `q[ctrl+0x50]` with now (`thread+0x1c0` state 8 → `q[+0x618]`; else
   `q[[0x1472e6600]+0x98]+0x64` ms); if `q[+0x50] < now` (or expiry) → `b[+0x58]=0` and `0x1437253f0(ctrl)`
   (`0x143723c3b..cc1`). (4) track interaction (`track+0x59 != 0`, `b[ctrl+0x48]==0`, `0x143723360(ctrl,5)`,
   `0x1437269a0(ctrl)`) clears `track+0x5a`, restarts sequence with random offset etc. (`0x143723cf3..e6e`, UI-hover
   branch partly UNKNOWN). *Viewer:* not used. *Finds again:* vtable `0x1457520b0` slot 4; calls `0x1437253f0`,
   `0x143726370`; constants `0x7fffffffffffffff`, `0x17ae9`/`0xd303`.
2. **Re-evaluate `0x1437253f0` (293 B; 35 callers).** Gates `q[ctrl+8]` host, `q[ctrl+0x30]` track, `b[host+0xb4]&1`.
   `r1 = 0x143724df0(ctrl, &byte)` at `0x143725452` (1 = feedback suppressed, 0 = ok; `byte` 0 when ok). If host has
   no `MonumentEventBuilding` (348), `b[ctrl+0x38] == byte` and `r1 == 0`: call protected `0x14ff357a0(ctrl, byte==0)`;
   when `byte == 0` and `i[ctrl+0x18] CurrentSequence == -1`: `seq = i16(w[0x1429f9d10(host+0x20)+0x10])` (asset
   `DefaultFeedbackSequence`), set `i[ctrl+0x18]=seq`, `0x150c52cf0(track)`, `0x143724d80(ctrl, seq, time, 0)`
   (`0x143725485..4ea`). Always ends `0x143725930(ctrl, u8(r1) ^ 1)` (`0x1437254fa`) → `working = 1` iff test returns 0.
   *What it does:* recomputes "is this building working?" and feeds the flag to the chooser. *Viewer:* not used.
   *Finds again:* 35 callers, call `0x143724df0` at `0x143725452`, call `0x143725930` at `0x1437254fa`.
3. **Working test `0x143724df0(ctrl, &byte)` (1523 B; 3 callers `0x1437234f0`, `0x143724630`, `0x1437253f0`).** Starts
   `b[arg2]=1` (`0x143724e0c C6 02 01`), clears to 0 at `0x143725212` (`41 C6 04 24 00`); checks in order
   (`0x143724e1f..0x1437253d6`):
   1. cooldown (`b[ctrl+0x58] != 0` and `q[ctrl+0x50] >= now`) → 1;
   2. Residence7 (868) `i[+0x24] == 3` → 1; Health (386) ruin (`0x1429f8cd0` → `b[+0x39] != 0`) → 1;
   3. IncidentInfectable (881) `b[cfg+0x18]==0 && q[comp+0x68]==0` → 1;
   4. Pausable (410) / Recruitment (351) / Unit (385) / Threatable (365) / TileConnector (364) / AqueductDistributor
      (359) / AqueductConsumer (358)+PublicService (867) (`0x143724f66..0x143725210`): Recruitment without Unit with
      asset `b[0x14c4f8280(host+0x20)+0x60]==0` → 1; Pausable `b[+0x10]&0x10` with asset `b[v2+0x19]!=0` or
      `b[v2+0x1a]` and `0x1432ecb60(0x14f1f0bf0(host))` → 1; AqueductDistributor with `(i[Pausable+0x10]&0x100)!=0` → 1;
      AqueductConsumer `u16(0x142c911d0)==2` and protected `0x14d349b90 != 0` → 1; Unit flags `b[+0x1e8]`, `b[+0x5c]`,
      Threatable `i[+0x10]`/`b[+0x18]`, asset `b[v2+0x1d]`/`b[v2+0x1e]` → 1; TileConnector `b[+0x88]&4` with Pausable
      tests 12 indices against 12-bit mask `i[Pausable+0x10+(idx>>5)*4]` (`0x1437251e0..210`);
   5. `b[arg2]=0` (`0x143725212`); RepairCrane (350) empty list `q[+0x10]==q[+0x18]` → 1;
   6. **Factory7 (854) — production state check** (`0x14372524d..0x14372531e`): `r25 = host.vt2(854,1)`; if 0, look up
      work-area object (`0x140a9c1b0`, `0x14f1eb3c0(host,&id)`, `0x143176430(...,1)`, compare id with `q[q[host+0x80]]`)
      and take its Factory7. If found: `0x143725312 C5 F8 57 C0 vxorps xmm0,xmm0,xmm0`; `0x143725316 C5 F8 2F 80 C8 01
      00 00 vcomiss xmm0,[rax+1C8h]`; `0x14372531e 0F 83 1E FC FF FF jae 0x143724f42` → return 1 if `f[factory7+0x1c8] <= 0`.
      **Working for a production building requires `CurrentProductivity > 0`** (float at `CPropertyFactory7+0x1c8`).
   7. RaceTrack (372): `q[+0x88]==0` or `i[q[+0x88]+0x10]` outside 2..6 → 1; object info `0x1429fb250(host+0x20)` word
      `+0x10 == 25` plus global `[0x14746ed58]` check → 1 (`0x143725368..3d6`).
   *What it does:* binary switch "feedback enabled + building works"; for factories equality with
   `CurrentProductivity > 0`. *Viewer:* not used. *Finds again:* `0x14372531e` bytes `C5 F8 57 C0 ... 0F 83`, offset
   `+0x1c8`, property ids 350/351/354/356/359/358/364/365/372/385/386/399/410/854/867/868/881; getter of property 854
   `0x143715c90` `B8 56 03 00 00 C3`.
4. **Choose planned state `0x143725930(ctrl, working)` (2198 B; 4 callers).** `r1 = 0x1429f9d10(host+0x20)` (asset config);
   null → return. If `b[r1+0x12]` **PauseMeshSequence** != 0 → `0x1422d3dd0(...)` at `0x143725a7f` and return (pauses
   mesh sequence; no plan; shipped never set). Default feedback type **`v3 = working ? 1 : w[r1+0x10]`**
   (`0x143725a91..a98`; 1 = Work; `w[r1+0x10]` = `DefaultFeedbackSequence`, properties default `Default` = 0; 5 shipped
   assets override: Work ×4, Riot ×1 — assets 3621 Colosseum, 37178 Celtic Theater, 182854 Egypt Canal Well). **Mesh
   sequence:** `0x14497a740(&s_238, event = 0x44 + working, ...)` at `0x143725c93` — working=0 → event **68**
   `MeshFeedbackIdle`; working=1 → event **69** `MeshFeedbackWork`; resolver reads GlobalConfig asset 2001270
   `SequenceEvents` (232 records, choices filtered by whether the object's CFG contains the sequence via
   `0x1438efb60`→`0x143395220`, then event Default). Event 68 → choice `{Neutral, Idle, v1}` packed `0x06006E01` =
   100691457 "Neutral Idle 1" (no Default); event 69 → choice `{Work, Neutral, v1}` `0x0F008301` = 251691777 "Work
   Neutral 1", Default `{LegacyWork, v1}` = 3000; event 70 `MeshFeedbackRectruitmentProgress` `{Work, Neutral}` =
   251691777, Default `{Neutral, Idle}` = 100691457 (event data from job 101 notes, not re-read here). If
   `b[r1+0x13]` **UpdateMeshSequence** == 0 (shipped default 1; 0 on RepairCrane/MilitaryTower templates) keep previous
   command `i[ctrl+0x24]`, type `v3` (`0x143725db2..db8`). Else overrides (`0x143725dc1..0x14372610f`): Recruitment
   (351) exists and (`working != 0` or progress `(f[max]-f[min])/f[max] > 0`) → `0x14497a740(..., 70, ...)` at
   `0x143725f85`; MonumentEventBuilding (348) exists and its RaceTrack-check call returns 0 → hardcoded packed
   **`0x010F004F` = 251691777** Work Neutral 1, type **1** (`0x143726099`/`0x1437260a9`); Warehouse (871) exists and
   `0x143039950(...) != 0` → hardcoded **`0x0106004E` = 100696577** Neutral Negative 1, type **5** (`0x1437260f3`);
   else event struct, type `v3`. Plans only on change: if `w[ctrl+0x28] != type` or `0x1547fdb80(ctrl+0x24) !=
   0x1547fdb80(new)` or `b[ctrl+0x39]==0` → `b[+0x39]=1`, `i[+0x20]=0x14ff35f00(ctrl)` (protected delay), `w[+0x28]=type`,
   `i[+0x24]=packed` (`0x14372613a..150`). *Viewer:* not used (`rust/app/src/plays.rs` `Names::preferred` picks its own
   "Work action range else Neutral Idle 1"); *finds again:* `movzx edx,byte [rbp+188h]; add dx,44h` before call
   `0x14497a740`, hardcoded `0x010F004F`/`0x0106004E`, tags `DefaultFeedbackSequence`, `UpdateMeshSequence`,
   `PauseMeshSequence` (strings `0x142908396`/`0x1429083bc`).
5. **Apply planned state `0x143726370` (1297 B; only caller `0x143723bf0`).** `plannedType = w[ctrl+0x28]`; `(v5,v6) =
   (1, plannedType)` when asset config `0x1429f9d10(host+0x20)` has `b[+0x1b] != 0` else `(0, plannedType)`; feeds
   `0x143724ce0(ctrl, type, flag=v5)`. **Mesh (403):** if `b[ctrl+0x26] != -1`, `w[ctrl+0x24] != 0xffff`,
   `b[ctrl+0x27] != 0`, host Mesh present → `0x14375e900(mesh, i[ctrl+0x24], 1)` at `0x143726426` → `0x14375e970`
   rejects action 0xFF/info 0xFFFF/variant 0, verifies CFG has sequence (`0x143395220`), writes `IdleSequenceID` via
   `0x14375e7d0`, and if Current numeric id == old Idle (or speed changed) starts via `0x14375e230` → protected
   `0x150085680` → `CurrentSequenceID` `0x14375e550` → Mesh sender `0x1437632c0` (message 0x8F) → receiver `0x1422e4080`
   → `0x1424ce3e0(objectLayer, seqId, ...)` (job 101 sequence starter). **Feedback track:** `0x143724ce0` at
   `0x143726435`. **ModuleOwner (346) propagation** at `0x143726449..58d` and work-area loop `0x1437265a4..7de`: see
   (c). Then `b[ctrl+0x39]=0` and thread-local `[thread+0x1f0]`/`[+0x1c0]` bookkeeping (`0x143726808..86a`).
6. **Type -> SequenceID table `0x143724ce0(ctrl, type, flag)` (157 B).** If `u16(arg2) > 8` or `q[ctrl+0x30]` (track)
   null → return (`0x143724d1d..d26`). If `u8(arg3) != 0` → `0x150c52cf0(track)` (protected). `time =
   (q[thread+0x1c0] != 0) ? q[[thread+0x1c0]+0x608] + 0x64 : 0` (`0x143724d46..d53`). **`seqId = i32[ q[0x14746f618] +
   i16(arg2)*4 + 0xb8 ]`** (`0x143724d60`). `q[0x14746f618]` = GlobalBalancing object (asset **2001270**); field
   `FeedbackSequenceIDs` read by GlobalConfig reader `0x14294bf00`: loop 9 entries, name table `0x14565a170` = `[0]
   Default (0x145441810), [1] Work (0x145650128), [2] LowProductivity (0x145650108), [3] Cheer (0x14565038c), [4]
   Boosted (0x145557d60), [5] Riot, [6] RiotSpecial01, [7] RiotSpecial02 (0x145650118), [8] RiotSpecial03
   (0x1456501b8)`; stored at `+0xb8 + idx*4` (9 i32 = `+0xb8..+0xdc`; zeroed copy `0x14294c9d6..e0`, XML read
   `0x14042afd0` → `+0xb8+idx*4` at `0x14294ca82`/`0x14294caf6`). Shipped properties.xml `DefaultValues/GlobalConfig/
   FeedbackSequenceIDs` line 3383: `Work 1, LowProductivity 2, Cheer 3, Boosted 4, Riot 5, RiotSpecial01 6,
   RiotSpecial02 7, RiotSpecial03 8` (no `Default` element; entry 0 stays 0 — INFERRED from zeroed copy; entries 1..8
   equal enum values in shipped properties; no asset overrides it). `0x143724d80(ctrl, seqId, time, 0)` (31 B): if
   `q[ctrl+0x30]` non-null, `b[ctrl+0x38]` `IsFeedbackEnabled != 0`, protected `0x150c4afd0(track, seqId)` accepts →
   `track.vt16(track, seqId, time, flag)`, stores `i[ctrl+0x18] = seqId` (`CurrentSequence`), `q[ctrl+0x10] = time`
   (`SequenceStartTime`). *Viewer:* not used today.

**Complete state -> SequenceID table (Anno 117):**

| state / source | value | SequenceID / result |
|---|---|---|
| Feedback type 0 Default (asset `DefaultFeedbackSequence` default, or not working with default) | 0 | `i32[GB+0xb8]` = 0 shipped (no sequence id 0; DEFAULT) |
| type 1 Work (working=1) | 1 | `i32[GB+0xbc]` = **1** |
| type 2 LowProductivity | 2 | `i32[GB+0xc0]` = **2** |
| type 3 Cheer | 3 | `i32[GB+0xc4]` = **3** |
| type 4 Boosted | 4 | `i32[GB+0xc8]` = **4** |
| type 5 Riot (incl. Warehouse override) | 5 | `i32[GB+0xcc]` = **5** |
| type 6 RiotSpecial01 | 6 | `i32[GB+0xd0]` = **6** |
| type 7 RiotSpecial02 | 7 | `i32[GB+0xd4]` = **7** |
| type 8 RiotSpecial03 | 8 | `i32[GB+0xd8]` = **8** |
| Mesh working=1 (event 69) | packed `0x0F008301` | **251691777** Work Neutral 1 (fallback Default **3000**) |
| Mesh working=0 (event 68) | packed `0x06006E01` | **100691457** Neutral Idle 1 |
| Mesh Recruitment progress (event 70) | packed `0x0F008301` / `0x06006E01` | 251691777 / Default 100691457 |
| Mesh Monument override | `0x010F004F` | **251691777**, feedback type 1 |
| Mesh Warehouse override | `0x0106004E` | **100696577** Neutral Negative 1, feedback type 5 |

*Finds again (whole job):* global `[0x14746f618]+0xb8+i*4`; string `"FeedbackSequenceIDs"` (`0x14567d9e8`);
tags `DefaultFeedbackSequence`, `PauseMeshSequence`, `UpdateMeshSequence`; constants `0x010F004F`, `0x0106004E`;
`0x44 + working` before call `0x14497a740`; working test `0x143725312..31e` with offset `+0x1c8`.

##### (b) The states themselves, their storage, writers and switches

1. **Feedback/sequence state = binary working** (0x143724df0 above): working=1 → Mesh event 69 (Work Neutral 1),
   feedback type 1 Work; working=0 → Mesh event 68 (Neutral Idle 1), feedback type = asset `DefaultFeedbackSequence`
   (default 0; 5 assets override). Switched by `0x1437253f0` (flag `+0x3a`, cooldown expiry, many gameplay callers),
   applied after delay `0x14ff35f00` by `0x143726370`; switch conditions are the working-test list in (a)3; decisive for a
   production building is `CPropertyFactory7+0x1c8` (`CurrentProductivity > 0`) together with Pausable pause bits / other
   component checks.
2. **Factory7 runtime state** (`CPropertyFactory7`, property 854, vtable `0x14572cec0`; asset config reader for asset
   tags `0x1429049a0`: RawResourceType, NeededFertility, IsAgriculture, MinFarmfieldProductivity; tick slot 26 =
   `0x143717df0`):
   - **`+0x1c8` f32 `CurrentProductivity`** — the value read by the working test. Saved/loaded under tag
     `CurrentProductivity` by serializer `0x14fee3a10` via `0x1403f8090(..., arg1+0x1c8, -1)` (`0x14fee3b92`; `about
     CurrentProductivity` confirms `-> [arg1+0x1c8]`). Computed each tick by protected `0x14ff29fd0(arg1, 0)` called
     from `0x143717df0` at `0x143717e25` — **body UNKNOWN** (obfuscated; 1933 instructions; reads `+0x138`, `+0x1bc`,
  **WRONG, 2026-12-28 (job 109):** the call site is not `0x143717e25`; `0x143717e25` calls wrapper `0x143720210`, and
  `0x14ff29fd0` is reached through `0x1437203d0` at `0x143717e2f` (`0x143717e1d` calls `0x14371fea0`). reads `+0x138`, `+0x1bc`,
     `+0x1c4`, `+0x1c8`, `+0x1d8`, `+0x1e0`, `+0x1f0`; writes `+0x1c8`).
   - **`+0x1c4` f32 target/max productivity** — computed every tick in `0x14ff28e80` (449 B, called at `0x143717e1d`) at
  (**WRONG, 2026-12-28 (job 109):** `0x143717e1d` calls `0x14371fea0`; `0x14ff28e80` is called through wrapper
  `0x143720210` from `0x143717e25`.) at
     `0x14ff28f6e`: **`f[+0x1c4] = max(0, (f[+0x1c0] + f[+0x1b0]) * f[+0x1b4] * f[+0x1b8])`**, where `f[+0x1b0] =
     0x1437198d0(arg1)` (base productivity), `f[+0x1b4] = 0x1437197d0(arg1)` (factor), `f[+0x1b8]` = property 857
     `f[+0x18]` if present (else 1, or -1 when host `b[+0xb4]&1` clear), `f[+0x1bc]` = property 860 `f[+0x68]` (else 1).
     On change (`t1 != t4`) calls property 859 (`0x150030920`) and sets `i[+0x130] = ceil(max(1, f[+0x1c4]))`,
     `b[+0x134] = 1`. Units INFERRED: dimensionless productivity factor; `CurrentProductivity` used as multiplier of
     100 ms per 100 ms tick below.
   - **`+0x138` bool production cycle active** — written **1** by OnProductionStart `0x14371fa40` at `0x14371fe2e`;
     written **0** by OnProductionFinish `0x143720470` at `0x143720726`. Start gate `0x14371f990` (called each tick at
     `0x143717ea0`): requires `b[+0x138]==0`, `b[+0x1da]==0`, `b[+0x1d8]==0`, `b[+0x1ed]==0`, `0x1437199c0(arg1,..)==0`,
     and (`i[+0x2c] != 0` or no PublicService 867) → then calls `0x14371fa40`. Host gate: `b[host+0xb4]&1` and
     `b[+0x1f0]==0` (`0x143717e04..e11`).
   - **`+0x13c` f32 remaining cycle time (ms)** — set by OnProductionStart `0x14371fe42`: `f[+0x13c] =
     float(q[+0x1d0])` (cycle length; relation to asset `FactoryBase/CycleTime` (reader `0x142905170` stores `CycleTime`
     at asset block `+0x48`, properties default 30 = 30 s) is INFERRED, both in ms). Each tick `0x143717df0` at
     `0x143717e47..e90`: if `b[+0x138]!=0` and `|f[+0x1c8]| > 1e-6` (`0x146323764`): **`f[+0x13c] -= f[+0x1c8] * 100`**
     (100 from `0x146324498`; per 100 ms tick); if result `<= 0` → `0x143720470` OnProductionFinish. OnProductionStart
     also sets `i[+0x1bc]=0`, sets bit 2 of `b[property857+0x1c]`, calls `0x14fb86330(property347)`, and before
     starting subtracts `int(float(q[+0x1d0]) / max(1, f[+0x1c4]*f[+0x1bc]*f[+0x1e0]))` from a balance at `q[+0x20]`
     (`0x14371fd09..fd4c`, correction `0x143b2c720`).
   - **`+0x1e4/+0x1e5/+0x1e8` low-productivity warning timer** (slot 25 `0x143717ce0`, 265 B): `v1 = (b[+0x138]!=0 &&
     f[+0x1c8]>0)`; if `b[+0x1e5]==0` and `v1==0`: `f[+0x1e8] += arg2 * 0.001` (arg2 ms, 0.001 at `0x1463237a4`) until
     `>= 20` s (`0x146324384`) → `b[+0x1e4]=1` (calls property 339 → `0x143705ad0`; reset branch `0x143717d4c`).
   - **Pausable (410) `+0x10` 12-bit pause-reason mask** (CPropertyPausable vtable `0x145729df0`) — setter
     `0x143623c10(pausable, index 0..11, on)` at `0x143623c7c..d2b`: `i[+0x10] = on ? (i[+0x10] | (1<<idx)) : (i[+0x10]
     & ~(1<<idx))`; index >= 12 returns; logs/propagates via `0x14366cae0`/`0x14366d000`. Used by working test bits
     `0x10`/`0x100` and 12-index TileConnector mask; used by the named state function below (bit0 pause, bit1
     workforce).
   - **8 named states: status function `0x143607ab0(ctrl)` (1468 B; 13 callers, e.g. `0x143608200` CPropertyMonument
     slot 13, `0x1436078a0` slot 25, `0x143606be0` "is waiting" = state 1/2/6, `0x1441374c0`, `0x1445548d0`,
     `0x140b0dd60`, `0x140b99490`, `0x1410924b0/b90/f10`, `0x1441374c0`).** Returns i32 `-1` or state `0..7`; names
     table `0x145657200` (8 string pointers, selected `i16(state)*8 + 0x145657200` at `0x14360842b`, key text
     `"ConstructionState"` `0x145543e88`): **0 NotAffordable (`0x145653fa8`), 1 NotStarted (`0x1454bc2d0`), 2
     Interrupted (`0x145653fb8`), 3 OutOfWorkforce (`0x145653f80`), 4 WaitingForResources (`0x145653f90`), 5 Processing
     (`0x145653f58`), 6 WaitingForOrders (`0x145653f68`), 7 Completed (`0x1454ba758`)**. Decision tree
     (`0x143607ae9..0x143608041`): `r1 = host.vt2(854,1)` Factory7 null → -1; `r2 = 0x14c4eed50(host asset)` (property
     347 block; fields `+0x18`, `+0x20`; name UNKNOWN); `i[r2+0x18] == 0` → **7 Completed** (`0x143607b24..b2b`);
     `i[ctrl+0x20] < i[r2+0x20]` → **6 WaitingForOrders** (`0x143607b30..b3e`); `r3 = host.vt2(410,1)` Pausable: if
     `r3 == 0` or `(b[r3+0x10]&1)==0`: if `r3 != 0` and `(b[r3+0x10]&2)!=0` → **3 OutOfWorkforce**; else **`!(0 >=
     f[factory+0x1c8]) + 4`**: `CurrentProductivity <= 0` → **4 WaitingForResources**, `> 0` → **5 Processing**
     (`0x143607fff..0x143608041`); if `(b[r3+0x10]&1)!=0` (pause bit 0): `f4 = 0x14fb82080(ctrl)`; if `f4 > 0` → **2
     Interrupted** (`0x143607b6c..b79`, `0x143607fed`); else if `q[factory+0x168] != q[factory+0x170]` → **1
     NotStarted**; else if `b[ctrl+0x30] != 0` → **2 Interrupted**; else runs a production feasibility simulation over
     asset 142880 (`0x22e20`) recipes (uses `100` at `0x146323498` to scale factor, reads recipe items;
     `0x143607bad..0x143608016`) → **0 NotAffordable** or **1 NotStarted**. *What it does:* the game's named
     production/construction status used by UI/conditions (the state vocabulary of a production building; not the
     sequence picker itself, which uses the binary working test).
   - *Viewer:* none of these factory fields/states is used in `rust/files` (`facts/mod.rs` parses asset `factorybase`
     only, not runtime state).

##### (c) What a module (a field, a pump) plays with its owner (own piece of job 107; raw `short` at 21:12-21:15)

Apply `0x143726370` propagates the owner's planned state to two sets of children after its own Mesh/feedback start:
**ModuleOwner (property 346) modules** at `0x143726449..58d` and a **work-area object loop** `0x1437265a4..7de`:

1. **ModuleOwner (346) propagation `0x143726449..58d`.** `r3 = host.vt2(346, 1)`; if null or its vector `q[r3+0x10] ==
   q[r3+0x18]` skip. For each module entry (`0x143726490..594`): resolve module object `0x143176430(..., 33)` at
   `0x1437264e2`; if null skip (`0x1437264ed`); read asset config `0x14c4e5490(q[module+0x20])` at `0x1437264f7` (null
   skip). Then:
   - **Skip if it has Factory7 (854)** (`0x143726517: r8 = module.vt2(854,1); if r8 != 0 goto skip` at `0x14372651d`).
     A module that is itself a production component keeps its own state/chooser.
   - **Skip if no Mesh (403)** (`0x14372652d..536`).
   - **Has FeedbackController (399)** (`0x14372654a` `r10 = module.vt2(399,1)`): recurse **`0x143725930(r10, v8 == 1)`**
     at `0x143726561` — the module's FeedbackController runs the same chooser with `working = (owner's flag == 1)`,
     so it picks its own DefaultFeedbackSequence/overrides/events using the owner's working bit.
   - **No FeedbackController, Mesh present:** if `u8(ctrl+0x26) != -1` (`0x14372656c`), `u16(ctrl+0x24) != 0xffff`
     (`0x143726572`), and `(u16(ctrl+0x26) & 0xff00) != 0` (`0x14372657d`), call **`0x14375e900(moduleMesh,
     ctrl+0x24 packed sequence, 1)`** at `0x143726588` — the Mesh-only module plays the **owner's packed Mesh
     sequence** (same `0x0F008301` Work Neutral 1 / `0x06006E01` Neutral Idle 1 etc. the owner got).
   *Meaning for a field/pump:* in 117 a module without its own Factory7/FeedbackController simply mirrors the owner's
   packed Mesh sequence; one with a FeedbackController re-runs the chooser on the owner's working flag; one with its own
   Factory7 (an independent production component) is skipped and follows its own `0x143723bf0`/`0x143724df0` chain.
   *Viewer:* not used. *Finds again:* calls at `0x143726561` (`0x143725930`) and `0x143726588` (`0x14375e900`); property
   ids 346/854/403/399; `0x14c4e5490` at `0x1437264f7`.
2. **Second work-area loop `0x1437265a4..7de` (partly UNKNOWN).** After the module loop: `0x140bc4a20()`,
   `0x140a9c1b0()`, `q[q[v9+8]+0x80]` id, `0x140bdbb20(r11+0x48, &id)`, `0x14338cbe0(q[area+0x320], id)` produce objects
   (`0x1437265a4..641`); per object `0x143176430(0x140a9c1b0(), q[obj+0x1c], 1)` (`0x14372667d`), compare instance id
   `0x1437266df`, asset config `0x14c4fb490(q[obj+0x20])` (`0x1437266ee`), then per candidate it calls
   `0x14375e970(mesh, packed, time, ..., 1.0f)` and `0x143724ce0(childCtrl, type, 0)` (calls at `0x1437267de` is the
   second caller of `0x143724ce0`). *Exact object filter of this loop is partly UNKNOWN* (only calls/guards listed).
3. **Summary for the viewer builder (Anno 117):** on a production building take `working = f[Factory7+0x1c8] > 0`
   (`0x143724df0`); working plays Mesh event 69 packed `0x0F008301` = 251691777 ("Work Neutral 1", fallback 3000) and
   feedback type 1 → `FeedbackSequenceIDs[1]` = 1; not working plays event 68 packed `0x06006E01` = 100691457
   ("Neutral Idle 1") and type = asset `DefaultFeedbackSequence` (0). Shipyard/Recruitment/Monument/Warehouse
   overrides and `PauseMeshSequence`/`UpdateMeshSequence` as in (a)4. A module with Factory7 is independent; a module
   with FeedbackController re-runs the chooser; a Mesh-only module shows the owner's packed sequence; work-area
   objects get the same via `0x14375e970`/`0x143724ce0`. *Not checked:* no game frame observed;
   `rust/app/src/plays.rs` still picks its own "Work action range else Neutral Idle 1" today (viewer change not done
   by DeepSeek); event-68/69/70 data and `CurrentProductivity` body (protected) remain UNKNOWN.

##### UNKNOWN (job 107)

- Protected/obfuscated bodies: `0x14ff29fd0` (actual `CurrentProductivity` computation combining workforce/inputs/
  paused — key formula NOT readable), `0x14ff35f00` (state-change delay), `0x14ff357a0`, `0x150c4afd0`, `0x150c52cf0`,
  `0x14863d240`, `0x1547fdb80` (packed→numeric SequenceID builder, from job 101 notes), `0x150085680` (mesh apply).
- Name of property 347 block (`0x14c4eed50`) UNKNOWN; exact pause index meanings 2..11 of Pausable `+0x10` UNKNOWN
  (only bits 0/1 proven through state names; 0x10/0x100 through working test).
- `SequenceEvents` values 68/69/70 (100691457, 251691777, 3000, 100696577) and event table layout come from job 101
  notes, not re-read in this job; `FeedbackSequenceIDs` values 1..8 re-read in properties.xml and reader `0x14294bf00`.
- The second child-propagation loop `0x1437265a4..0x1437267de` is only partly followed (filter via `0x140bc4a20`/
  `0x14338cbe0`/`0x143176430`).
- 1800: `0x140d52cc0` reports work-area path; link from pump/field to work-area object in 117 not fully named.

### 3.5 Sun shadows (35)

`model_culler.fx`, one job on the card for all shadow parts:

1. Each object is tested against each part: distance range of the part, ball in the light's box, and a map of 32 x 32 cells
   that says where the picture can receive a shadow (`IsInShadowPartition`).
2. An object below `cShadowCullSize` dots of the map is left out in that part.
   PROVEN way of this number: 0x1422a7f6e writes it to settings +0x184; 0x1425e2dee copies it to the shadow manager +0x1fc;
   0x1425e560e and the store at 0x1425e562d put it at +0x10 of `cbShadow`. The older documents had the number without its place.
   Read again in the installed exe on 2026-12-26: its last four bytes are 00 00 80 44, 1024 dots (32 x 32) of the whole box of the object.
   WRONG, 2026-12-27: "a building is one object and always larger, so nothing of it is left out". Read again in the installed exe and in the shipped
   `model_culler.fx` (renderer chat): **the size is asked of each MESH RECORD, not of the building.** `0x142626c90` (called at `0x1426268bb`) writes one entry of
   64 bytes for each valid copy of each material group of each mesh record, with the box of the whole mesh record (+0x7c smallest, +0x88 largest).
   `csModelCull`: `areaPx = areaLS * cShadowMapSize.x * cShadowMapSize.y / 4.0`, `areaLS = 4 * extentsLS.x * extentsLS.y` (`functions_shadow_cull.fxh`:73, the box of
   the 8 corners in the part's clip space), and `isSmall = areaPx < cShadowCullSize`: half the width times half the height of the box in the part, times the
   dots of the WHOLE map; in a part that has a quarter of the map that is 16 x 16 real dots. 1024.0 = `0x1422a7f6e C7 87 84 01 00 00 00 00 80 44`; no quality
   level changes it (INFERRED, no other writer was found).
   **A crowd is ONE entry (PROVEN):** the third argument of `0x142626c90` is the model's CONFIG: +0x164 = how many places are kept for it (written at `0x14ab656ca`),
   and then the box is wider on all sides by +0x18c, the distance of the farthest place from the crowd's middle (`0x14ab66ebe C5 FA 11 83 8C 01 00 00` in `0x14ab66e50`,
   called at `0x1424c2720`). So an audience keeps its shadow at any distance; what loses it from far away are single people and small things: of the
   Hippodrome's 6,077 people about 700, at most a tenth of all corners. Anno 1800 has NO least size (`csModelCull` there does not ask).
   Not built: at most a tenth of the work, and the rest of the sun's shadow comes first. How it is to be built: the renderer's handover note, `chats/renderer/notes/HANDOVER.md`.
3. What passes is added to the copies of its mesh, with the number of the part in the two highest bits. An audience adds all
   its places at once (`EntityCount`).
4. So **all parts are drawn in one pass into one map**: the vertex shader moves each copy into the square of its part and cuts
   it at the edge (`TransformToShadowPartitionPosition` works out the distances; the pixel shader cuts with `discard`, 7.1).

**How the engine starts it (PROVEN, `0x14259c3f0`, pseudo code sent by the user, 2026-12-26):** every picture it sends two lists to the card, the objects (64 bytes
each, `+0x17e0`) and the draws (16 bytes each, `+0x17f8`), and binds six buffers (`+0x17a0` to `+0x17c8`) and three numbers: objects, draws and one byte of the
shadow manager (`+0x1750`; INFERRED: the number of parts). Then two compute passes: number 0 over the draws, number 2 over the objects, 512 to a group
(`0x1424fe000` divides and rounds up). The two results are then made ready for drawing. If a list is empty or larger than its buffer, nothing is sorted.
Ours: `rust/render/src/sun_sort.rs`, for each part of the one object. WRONG, 2026-12-28: "the 32 x 32 cells of point 1 are not there yet": they are, in `rust/render/src/shadow_cells.rs`.
**The two passes, confirmed 2026-12-28 in the shipped `model_culler.fx` of Anno 117, and the same in that of Anno 1800:** `csModelCullInit` writes one draw of 20 bytes for each batch (all copies of a mesh with one
material) with `InstanceCount` 0. `csModelCull` tests each copy against each part; one that stays does `n = InterlockedAdd(InstanceCount, EntityCount)` (Anno 1800: + 1) and writes its row to
`BatchOutputStartOffset + n / EntityCount`. So the copies that are left are ONE draw. Ours draws each copy that is left by itself: joined as in the game it was tried and gained nothing (`docs/shared/fixes/performance.md`, D5).

**The map of 32 x 32 cells (PROVEN in the shipped shaders, 2026-12-26: `fx/shadow.fx` `csMarkShadowRegions`, `include/functions_shadow_cull.fxh`):**
- One map for all parts together: a part has the cells of its place in the sun map (`PartitionSize`, `PartitionOffset`). A cell is one number, a depth.
- Filled from the depth picture of the camera: each dot that shows something is moved into the light of EVERY used part, and its cell keeps the SMALLEST
  depth in the light (`InterlockedMin`; the sign bit is turned over so that floats sort as whole numbers). Empty dots are left out.
- Asked for each object and part after the test of distance and of the ball: the cells under its box in the light. If one of them is filled and its depth is
  smaller than the largest depth of the box (`< boxMaxLS.z`), the object is drawn into that part; if none, it is not.
- So it needs the depth picture of this picture before the sun map is drawn. On Intel cards a cell only says filled or not.
- Beside it the shadow manager (`0x1425e2da0`) makes `ShadowInfo0` and `ShadowInfo1`, 4 records of 208 bytes each: two matrices, box, distance, range, place.
- `+0x248` is `ShadowCutout` (`0x1425e4d74`, `0x1425e4dda`): "stencil-less cutouts" for the sun map (`constants_shadow.fxh`), one bit for each dot.
  INFERRED: so that the ground casts no shadow into its own holes; without a ground that casts we do not need it.

**How the map is opened (PROVEN, `0x142469940`, pseudo code sent by the user, 2026-12-26):** kinds 6 and 0xb of the pass (`+0x8`) draw into the whole map
at once, so all parts share one opening. Any other kind takes one part: number `+0xd0`, records of 92 bytes at manager `+0x570`, whose floats `+0`, `+8`,
`+0x10` and `+0x14`, multiplied by the width and height of the map, give its rectangle (place and size, INFERRED from the order). A number that is
not in the list, or no map (`+0x228`), and nothing is drawn. Only kind 6 empties `ShadowCutout`, once before the drawing.

**One depth for all of it (PROVEN in the shipped `fx/shadow.fx`, order in the installed exe, 2026-12-26).** The models' depth is drawn once from the camera
in a picture, with the normals ("Model Depth (G-Buffer)", "Model (G-Buffer)"). `cDepthTexture` of the sun's analysis (`csReduceZ`, `csReduceLightBounds`,
`csMarkShadowRegions`) is "This frame's depth pre-pass result", with the shifted camera (`CAMERA_JITTERED`); light goes only where the depth is EQUAL.
Every fourth dot takes `cDepthTexAfterTransparent` instead: the LAST picture's depth with see-through things, at half size (`csCopyDepthAfterTransparent`).
How surfaces moved is written in the same pass (`GBuffer.Dst3`, velocity). The runner 0x1422bab00 takes the records of a pass from the first to the last.
Ours drew that depth three times (sun, corners, light). Written in `rust/render` (`Renderer::lays`, `Laid`; `--still twice` = as before);
in the program since 2026-12-26, times in `docs/shared/fixes/performance.md`. Differs from the game: our depth with see-through things is this picture's, drawn on top of the same depth, at full size; with edges of
several samples a dot the light still draws a depth of its own; movement is a pass of its own over what moved.

**The room for it (PROVEN, `0x14259b0d0`, pseudo code sent by the user, 2026-12-26):** it makes the four buffers new: `ModelGPUCull_Input` (8 MiB, 64 bytes each:
131,072 objects), `_InputDrawArgs` (128 KiB, 16 bytes each: 8,192 draws), `_Output` (8 MiB, 16 bytes each: 524,288, so each object in all 4 parts) and
`_DrawArgs` (160 KiB, 20 bytes for each of the 8,192 draws). The limits lie at `+0x1754` and `+0x1758`; over them nothing is sorted (`0x14259c3f0`).
So "ModelGPUCull" is this sorting of the SHADOW and nothing else: `model_culler.fx` has three techniques (init, clear, cull) and the last goes only over the
shadow parts. A sorting of models for the main picture on the card was NOT FOUND there; that picture is sorted by the processor (squares, see above).

**The map is drawn anew for every picture (PROVEN, installed exe, 2026-12-25).** Its memory stays, its content does not:

- Pass groups 6 (terrain), 7 to 10 (parts) and 11 (models) are one class, vtable 0x145588408 (jump table 0x1422ba3c8).
- Every picture 0x1422b93f7 calls slot +0x18 (0x142469840) of each group in the list. Groups 6 and 11 switch themselves on
  without a condition (0x142469918), groups 7 to 10 once per part (0x1424698c4), if there is a map and byte +0xb8 is set.
- Slot +0x28 (0x142469940) opens the map (shadow manager +0x228): clear flags 6 for group 6 only (0x142469b1c), else 0.
- 0x14246f451 tests the flags with 6 and calls the clear of the depth (command list slot +0x80, depth from texture +0xa4).
- The step runner 0x1422bab00 has no test for "nothing changed". The map is made at 0x1425e4cf5 and freed at 0x1425e52d3.
- Lamp shadows are another matter: they are kept (3.6).
- What `IsInShadowPartition` leaves out: a thing beside the part, or outside its distance range. Its depth in the light is clamped to
  0..1 before the test (`csObj2ShadowSDSM`, `LinearStep`), so nothing is left out for being before or behind the map.
- The second texture, manager +0x248, that group 6 empties at 0x142469b4c and 0x142469b77, is `ShadowCutout` (see above).

### 3.6 Lamp shadows (36)

PROVEN in the installed exe on 2026-12-26. Manager: constructor 0x142589b06, the plan at +0x50. Plan of a picture 0x14247e000, decision for a
lamp 0x14247d860, drawing 0x142480df0, the lists of what is drawn 0x142484bc0 and 0x142485740.

**Is a tile drawn again in every picture? No: a lamp has two tiles in the one atlas** (record of 0x98 bytes: +0x50 what stands still,
+0x70 what moves). The shader looks into both and multiplies (`ShadowStatic`, `ShadowDynamic`, functions_lighting_base.fxh:991, 1174).

- **Still:** kept. It is old when the lamp has moved or turned by more than 0.0001 (0x14232fa1c, mark at 0x142330b9e). `AnimateOffset` does
  not count: it sways only in the light that goes to the card (0x1423307a0, one caller, 0x142585109). At most 8 squares a picture are
  drawn again (+0xfc, 0x14247e33e), sorted by how far the level is off and by importance.
- **Moving:** only for a lamp whose importance is over 0.8 (+0xe0), for at most 4 lamps with 12 squares together (+0xe8, +0xe4,
  0x14247dbac), and only while something that moves is in the box around its reach (0x14247dc60); else the tile is given back
  (0x14247dd48). It is drawn in each picture.
- **A lamp that moves itself** (it hangs on a node that moves, 0x14247d8ee) has one tile with both, among those 4.
- **Importance** = reach / (0.04 x way beyond the reach + 1) x **how much of its light is in the picture** (0x14247f660, called at
  0x14247e139): for a lamp to all sides the product over the six planes of the picture of smoothstep((distance / reach + 1) / 1.5); for
  a cone the mean of four rays along its edge. So a lamp out of the picture has no tile.
- **A tile fades in and out (PROVEN 2026-12-26):** 0x1424849e0, share x share x (3 - 2 x share) of 500 ms; still +0xec/+0xf0, moving +0xf4/+0xf8, all
  written at 0x142589b6d to 0x142589b8b. The shader mixes with it (`slot.Fade`, functions_lighting_base.fxh:965). A tile taken anew starts at 0
  (0x14247de35, 0x14247db33) and comes (state 1: 0x14247de5e, 0x14247db5a). Who is not wanted any more (level 3 or more, out of the picture, over the
  budget) goes (state 2: 0x14247d7fe) and keeps the tile until the share is 0 (0x14247d81e); who no longer casts loses it at once (0x14247d7f6).
  Wanted again on the way, it comes back from where it is (0x14247db62). Another level keeps the share. When nothing
  moves in the reach any more, the tile of what moves is given back at once (0x14247dd78). For a view with a number of its own ([view] is not -1) it is whole at once.
- **Which lamps are in the plan:** all on the list of the picture. `0x142584ec0` works out a lamp for the card; where it gives 0, `0x142583130` takes the lamp off the list and
  its two tiles with it (`0x142583252` -> `0x1424802b0`). That is so when nothing of its object is seen (`0x142585093`, `0x142585095`). A lamp that is only dark, red + green +
  blue under 0.0001 (`0x1425850df` to `0x1425850fb`), gives 1 (`0x1425868ba`): not sent, but still in the plan with its shadow. The dimming by distance (`0x14ac5c750`)
  comes later and for the card alone.

**What goes into a tile** (0x142485740, last argument 0: what moves, 1: what stands still, 2: all):

- Objects that are loaded (bit 9 of +0x44) and whose type casts (0x80 at type +0x3c); of these the parts with bit 21 of +0x50, that are in the
  reach. No least size and no distance of their own.
- A part moves when its model has animations (+0xd0 is not +0xd8) or it hangs on a node of the kinds 14, 18, 19, 21, 22 or 23
  (0xec4000 at 0x142325868). This is asked of the kind, not of what it does at that moment.
- People: no test that leaves them out was found; by the rule above they are in the tiles of what moves, so only 4 lamps can show
  their shadows. The bit 1 of object +0x118, which the list of moving objects asks for at 0x14247dc74 (in 0x14247d860, not inside
  0x14247f660), is set/cleared by 0x1424adb10: loaded (`[+0x44]&0x200`), not `[+0xF0]&0x40`, and either `[+0xE4]&0xFF000000` or
  (`[+0xF0]&0x2A1A7FA0` and `[+0xEC]&0xFF000000`). Exact instructions and the complete producer in `data-loading-speed.md`
  "Lamp brake 0x14251dd80 and the +0x118 bit 1".
- **Level of the mesh:** the one that the picture shows at that moment (bits 28 to 30 of part +0x54, 0x142481503); 5 and more: not
  drawn. Not the coarser one of the sun's shadow (3.4).

**Here** (`rust/render/src/lamp_shadows_117.rs`, `lamp_seen_117.rs`, `reach.rs`): the same two maps, budgets and importance. CLOSE: a part
counts as moving from the first picture in which it moves; a tile that only changes its size is drawn at once, without waiting its turn; plants in the wind keep the
shadow they had, as their nodes do not move.

### 3.7 Scattered props thinned (38), PROVEN in the installed exe, 2026-12-26

Old-build addresses are +0x150 of these. Details and instruction bytes: `data-loading-speed.md` item 4;
the Object factor in `ANNO117-ENGINE-SETTINGS.md` 3c.

- The session's 0x520-byte prop helper (`0x142456d70`, stored at `[session+0x70]`) is called each frame by
  `0x1425d8450` -> `0x142458310` (`0x1425d8574`). It computes one threshold
  `floor([[own+0x10]+0x20] * settings[0xBC] / 100)` (`0x14245837b..0x14245839a`, `settings = [0x1472E71B0]`) and
  walks its scattered-prop lists with `0x14245b610`.
- `0x14245b610` keeps a prop (returns 0) or drops it (1). Kind at `[prop+0x38]` (E46): the mask `0x33C` (kinds 2 grass,
  3 bushes, 4 trees, 5 special trees, 8 plants, 9 water) is thinned; all other kinds stay.
- Hash rule: whole x and z (`trunc` of the two floats at the position pointer) -> a 32-bit mix -> `% 101`
  (`0x14245b857..0x14245b869`). Dropped when `threshold == 0` or `hash % 101 > threshold`; keep share
  `(threshold + 1) / 101`.
- Trees (kinds 4, 5) first: the bit grid at own+0x1F8 (width +0x200, height +0x204, stride +0x208, data +0x210) keeps
  the first tree of each cell regardless of the threshold and sets its bit; only a later tree in a set cell goes to
  the hash rule. `own+0x517` turns this off, is only read (`0x14245b6b7`) and never written (constructor zeroes the
  dword at +0x516); rule always on. These bits are the CPU occupancy marks, not the hide flags of `prop_visibility.fx`.
- Only the island's own scattered props are in the lists (own+0x2F0): filled solely by `0x14245aa10` from the island
  data's list object (`[data+0x198]`) through the four async island-load callbacks under `0x14247c100`; building
  `.cfg` props never enter it.
- What the card does with the same idea is in the shipped `data/shaders/fx/prop_visibility.fx`:
  **[Job 205, confirmed 2026-12-30: extended with full upload `0x14245fee0`, partial `0x1425c52f0`, per-frame trigger `0x1425d8630` from waiting list `0x1425d7410`, cmd 173 record path `0x1422d6c90` -> `0x1422e6640` -> `0x142459b10` -> `0x14245d110`, packer `0x1424a52c0`, grass tile free `0x142573120`/`0x142572d50`, textures `0x14245e0c0`; shader PVA mapping raw 7->6, 8->7; see ANNO117-06-SHADERS.md "Job 205".]** `csPropVisibilityUpdate` (line 99) sets `PVA_HIDE`/`PVA_BLOCK` bits per subtile into the two r32ui textures
  `cRWPropVisibilityHideTex` and `cRWPropVisibilityBlockTex` from a list of `PropVisibilityUpdate` records; the
  instance names `PropVisibilityHide_%d` / `PropVisibilityBlock_%d` are made at `0x14245e0c0`. The renderer side
  (`0x1425c44b0`, `0x1425c2cc0`) binds them; not followed further here.

## 4. The Hippodrome, counted

Counted with our own readers in Rust (`anno_files`), on `hippodrome.cfg` as shipped, with the people of its `.fc`, no
sequence chosen. The main session's figures (1,644 parts, 14,612 waiting) differ by one each.

| | Now | Possible |
| --- | --- | --- |
| Parts | 1,645 (14,613 wait for a state) | 117 different meshes |
| Corners written | 3,066,054 | 1,467,361 when each mesh is stored once |
| Draws in each pass | 4,293 | 569 as copies (same mesh, group and material list) |
| Triangles in each pass | 3,022,866 | two meshes hold 955,076 of them |

What 28, 29 and a view test would leave, at the highest level of `default.xml`. An estimate: a ball round each part, a cone
round the picture, every part treated alone. No picture was made.

| Camera distance | Outside | Too small | Draws | Triangles |
| --- | --- | --- | --- | --- |
| 156 m (how our program opens it) | 0 | 1,592 | 132 | 1,121,243 |
| 90 m | 0 | 1,488 | 275 | 1,150,647 |
| 45 m | 31 | 1,165 | 860 | 1,393,651 |
| 22 m | 351 | 686 | 1,561 | 1,681,498 |

### What the game saves in its model and lamp passes and ours does not yet (2026-12-26, by reading)

| The game | Ours | What it could save |
|---|---|---|
| Models are drawn once from the camera; depth, normals, colour, gloss and velocity go out together (G-buffer), the light is worked out afterwards for each dot | twice: `Renderer::lays` (depth and normals), then the light with depth EQUAL; what moved a third time (`Renderer::movement`) | the corners of all models once or twice; UNKNOWN until the passes are timed by night |
| The lit scene has 4 bytes a dot (R11G11B10F) | 8, as its alpha says how much of the background is covered | nothing: measured 2026-12-27, `theatre_01` by day at 3840x2160, in a row: 8.38 and 8.47 ms with 4 bytes, 8.64 with 8; not built |
| The normals' picture belongs to the G-buffer | a pass of its own that already writes normals: it could write velocity too | the third drawing |

Built already: lamps in cells, the sun's shadow in parts sorted on the card, one depth, smaller pictures of the glow, lamps' maps of what stands still kept.
INFERRED: which of the three is worth the most. The times decide, not this table.

### Formats of the pictures (PROVEN in the installed exe, 2026-12-26)

The byte of a format counts from the table of names `0x14556e9e0` (8 bytes each). BloomMips, LensFlare and LensFlareTmp are all made with `0x22` =
R11G11B10F (`0x142582bcb`): half the bytes of ours, built (`bloom_117.rs` `is_small`). RT_HDR_SCREEN is `0x1C` = R16G16B16A16F (`0x1422b81f3`), and
RT_POST_OUT too (`0x1425b8892`). The picture that everything is lit into, RT_DEFAULT, is `0x22` = R11G11B10F as well (`0x1425bc7b6`, maker
`0x1425bc600`), 4 bytes a dot. Ours were two of R16G16B16A16F, 16 bytes; since 2026-12-26 the second, which only says where water and smoke are, has one byte
(`Target::marked`), so 9. The first keeps its alpha, which says how much of the background is covered. NOT BUILT: R11G11B10F for it too, with the cover
beside it (about ten shaders read that alpha): a trial of 2026-12-27 saved nothing that can be measured (the table above).

## 5. What to build, by expected gain

The order is INFERRED from the counts above and from reading `rust/app` and `rust/render`; nobody has measured yet how the
41 ms of a Hippodrome picture split up. Measure the passes first.

1. **Copies and order (26, 27).** Store each mesh once, draw equal ones as copies, sort by program and material, send the
   material as one number. 4,293 draws become about 569 in each pass, half of the corners go. Same picture.
2. **Sort out what each pass cannot see (35, and the view test).** Every pass draws every block now: measuring, up to four shadow
   parts, normals, main. Test each part against the view and against each shadow part; the one-pass shadow map of 3.5 is the
   next step. Same picture, except for the least size.
3. **Keep shadows of what stands still.** A new pose counts as a change (`Renderer::pose`), so all shadow parts are made again
   for each picture. This is our own remedy: the game clears its sun shadow map and draws
   it anew for every picture (3.5).
4. **Mesh levels (29)**, with the numbers from `anno_files::quality`. Large meshes stay fine near by, so the gain is in people and
   small parts.
5. **Parts too small (28).** Saves most from far away, but visibly removes small parts and single people. The user decided on
   2026-12-25: "Yes, like the game". For people the renderer helper asked again, as walking people could be gone in the
   opening view: they stay drawn until the user answers.
6. **Bones (22, 40).** Give only skinned parts the large corners; now one moving part turns all corners into 64 bytes.
7. **Packed corners and 16-bit indices (18)**: 20 or 24 bytes instead of 32 or 64.
8. **Textures by need (5, 25)** and the **ready index (1)**: shorter loading and less memory, no gain in the picture time.

## 6. The list against the exe

The manager table is at 0x14556e630 in the installed exe (0x145569390 in the older one): 49 names, counted (PROVEN).

- Have an entry above: COMMAND 33, BUFFER 16 17 23, TEXTURE 5 6 25, SHADER 10, MATERIAL 13 26, SHADOW 34 35, PARTICLE 42,
  MODEL 15 26 to 29, PROP 38, CLOTH 41, CONFIG 8 9 20 24, TERRAIN 39, WATER 44, SKY 45, PROBEGRID 45, DISTANCECLUSTER 30,
  LIGHT 37, LOCALSHADOW 36, ANIMATION 21 22 40, POSTEFFECT 46, SSAO 45, ENVIRONMENT 45.
- The notes name a small limit of their own, not worth an entry: PHYSICS, BORDERLINE, GHOST, MISC, GUI, SESSION, RAYTRACE,
  UNDISCOVERED, SPLINE, SPRITE, INLANDWATER, SCENE, GRADIENT_CIRCLE.
- The notes name nothing that saves work: STATISTICS, CONSTANTS, CAMERA, COLLISION, DEBUG, AMBIENT, PATHTRACE, PHOENIX, POLYGON.
- No case in either factory (NOTES): STREET, HOUDINI, SIMPLYGON, PROTOTYPE.

The game's own tools to measure speed (2026-12-25; PROVEN in the installed exe and its files where nothing else is said; none was run):

- **Benchmark: works.** Started from its scene (`BenchmarkSceneObject`) or with `/benchmark` on the command line (0x140467f27; a value names
  the script, without one it is `data/script/benchmark/benchmark.lua`: 7.4). The scripts are in `data/script/benchmark/`: `benchmark.lua` measures loading a saved game, a change of
  province and 14 camera flights, each between `StartBenchmarkRun` (0x1441e78a0) and `StopBenchmarkRun` (0x1441e79d0), and only after the assets
  are there. `benchmark_ext.lua` adds the volcano and the hippodrome.
  Results (0x1439e71f0): AverageFPS, Top5FPS, Low5FPS, GPUBound, the same three for the game logic, RenderScore, CPUScore, IOScore, FinalScore,
  and all graphics settings. Kept in `History.bench` (0x143284730). How the scores are worked out: NOT READ.
- **Values while the game runs: works, if somebody listens.** 0x14327de30, once for each frame (0x14046e3c7): `FPS` (1,000,000 through the mean frame
  time, so that is in microseconds), `GPUMemoryMBytes`, `WaitForGPUTimeMicroseconds`, `IsGPUBound`, `IsVSyncOn`. It leaves at once when the receiver
  is missing or off (byte +0x70). The numbers come from [0x14746f0c8] +0x388. **Writer found 2026-12-26 (E38, PROVEN):**
  0x1422b8330(rcx = ctx), called once per presented frame by EndFrame 0x1422cb690 -> 0x1422b9220 at `0x1422b979a`
  (PRESENT path, after the call byte `[ctx+0x3c0]` is cleared). Block layout and writes:
  - `ctx+0x388` (qword): frame time in microseconds. 0x142243b60 returns the TLS timer `0x1474b3b10`; when its byte +8 is 0,
    `[0x14534beb8]` (tick count in ms) x 1000; else QueryPerformanceCounter -> `[0x14534beb0]` x 1,000,000 / `[timer+0x10]`
    (frequency). `r14` = now µs (0x1422b8344..0x1422b8380); `[ctx+0x388] = now - [ctx+0x348]` (0x1422b83ac); at the end
    `[ctx+0x348] = now` (0x1422b85ac).
  - `ctx+0x390` (qword): `[[0x1472e72e0]+0xb0]` (0x1422b8393..0x1422b83c6), the last wait-for-GPU time; the only reader of that field.
  - `ctx+0x398` (qword): GPU memory bytes, summed at 0x1422b83bf..0x1422b84bb: `[[0x14746f2c8]+0x3e0]` + the 2 qwords
    `+0x3d0..+0x3e0` + a ring sum over `[+0x388]..[+0x390]` entries of array `[+0x378]` masked by `[+0x380]`, each `entry+0x40`
    + an int from `[[+0x328]]`/`[[+0x328]+8]` (+0x14 or +0x3c).
  - `ctx+0x3a0` (dword): divisor from renderer `[0x1472e72f0]+0x52c`: 0 -> 1; 1 -> 1 unless bytes of `[+0x78]+0x67/+0x68`
    are set, then `[0x14746f348] ? 1 : [0x14746f320]`; 2 -> `[[+0x80]+0x60]`; 3 -> 2 when `[[+0x88]+0x3d/+0x3f]` are set and
    `+0x40` is clear, else 1 (0x1422b84c7..0x1422b8589).
  - `ctx+0x3a4` (byte, IsGPUBound): `[ctx+0x390] >= 0x1f4` (500) (0x1422b857e..0x1422b8592).
  - `ctx+0x3a5` (byte, IsVSyncOn): `[settings [0x1472e71b0]+0x70] != 0` (0x1422b8598..0x1422b85a6).
  Reporter 0x14327de30 reads the 32 bytes at `[0x14746f0c8]+0x388` with `vmovups ymm2` (`0x14327de93`): count = max(1, +0x3a0);
  `FPS = 1e6 / (q0/count)` (`0x14327deda..0x14327df4b`); `GPUMemoryMBytes = q2 * 2^-20` (`0x14327df4f..0x14327df91`);
  `WaitForGPUTimeMicroseconds = q1 * 2^-20 / 1e6 / count` (`0x14327df8b..0x14327dffb`); IsGPUBound/IsVSyncOn from bytes
  +0x3a4/+0x3a5 if non-zero (`0x14327dfba..0x14327e0a9`). The constructor `0x142570cd0` stores 50.0 at +0x388 (0x142570fb3)
  as the initial value only.
- **Table of frame times: works in the renderer.** `rd3d::CStatisticsManager` (0x1472e72d8). 0x1425f67e0 writes `Benchmarks/benchmark_*.csv` with time,
  frame time and present time of every frame. 0x1425f7900 writes least, most, mean and spread of both, and how many frames keep 60 and 30 FPS. Both are
  reached only by commands to the renderer (0x1422c906c, 0x1422c912c); who sends those: UNKNOWN.
- **Picture of the shader cost: in the list.** `DEBUG_OVERLAY_SHADER_PROFILER` and `DEBUG_OVERLAY_PARTICLE_OVERDRAW` are two of the renderer's overlays
  (0x1425b5f90). Most of these pictures are compiled out: 7.3.
- **Empty in the shipped game.** `StartAutoProfiler`, `StopAutoProfiler` and `ToggleGearPerfProfiler` are one function, 0x14438cc60, that looks up the
  session and returns. The same with `StartPerformanceTracking`, `StopPerformanceTracking` and `WritePerformanceTracking` (0x144418be0). So
  `perf_island_survey.lua`, which flies over every island and records between those, runs but records nothing. The memory page (0x142ded410) only
  says that `MEMORY_VISUALIZER` is missing in this build.

Not explained yet:

- who writes the shadow step [0x14746f5e0] +0x220 (3.4);
- who fills the box of a mesh level from its file (3.2); object field +0x38 (3.3);
- entries marked NOTES were not read again in the installed exe;
- what goes into the tree with 0 in its first field (3.2); the second shadow texture (3.5);
- buildings that hide other buildings: a test for that is NOT FOUND (only terrain and water, 39).

## 7. What the developers wrote themselves (2026-12-25)

Their own notes in the shipped files of Anno 117 and the texts in the installed exe, in our words. Complete lists, made from the
files by a program, to be searched and not read whole, in `reports/developer-notes/`:

| List | Lines | What |
| --- | --- | --- |
| `anno117-shaders.tsv` | about 13,800 | every comment of 119 `.fx` and 154 `.fxh`: file, line, kind, note, code beside it, function |
| `anno117-scripts.tsv` | about 20,900 | the same for 2,544 Lua files and 2 settings files; most are descriptions of the script functions |
| `anno117-speed.tsv` | 243 | those of both that speak of speed |
| `anno117-exe-texts.tsv` | 12,167 | texts of several words in the exe: address, functions that use it, text (from `names/`) |

A shader has no exe address: its place is file and line (`data/shaders/...`). The kind was given by words in the note, so it can be
wrong. A note proves what its writer thought, not what the game does or that it is faster on our cards: measure first.

### 7.1 Notes that can help our program

"Here" was looked up in `rust/render`, `rust/effects` and `rust/app` on 2026-12-25; nothing was measured or built.

| Place | What it says | Here |
| --- | --- | --- |
| `include/model_base.fxh:42` | Parts of the sun's map are cut with `discard` in the pixel shader; much faster than clip distances on NVIDIA and AMD | `depth.vert` and `depth_skinned.vert` write four clip distances (4 to 7) for every corner. Try without them while no cut, story or floor is on |
| `fx/cloth.fx:1045`, `fx/distance_cluster.fx:573`, `fx/deferred_shading.fx:786` | Colours are drawn only where the depth is EQUAL to that of the depth pass: each dot is shaded once | Colours are drawn with LESS (`renderer.rs:631`). Look whether the depth of the corner shade can serve them too |
| `fx/model_culler.fx:194` | An object under `cShadowCullSize` dots of the shadow map is left out, for each part by itself | Not here: the rule counts whole objects, and no building is that small. Each part takes only what is in it (`sun_sort.rs`) |
| `include/functions_shadow_cull.fxh:10` | Two tests for each part (distance and box), each leaves out much, together more | Not here |
| `fx/distance_cluster.fx:525` | Decals are not drawn into the shadow map | Done: `gather::casters` leaves out all that blends |
| `include/model_pbr.fxh:93` | The depth pass hands on only what it needs from the corner shader | Own small shader, `depth.vert`; how many values it hands on was not counted |
| `include/functions_pbr.fxh:43`, `:48`, `fx/cloth.fx:628`, `:633` | Simple materials go without corner shade, reflections, shadow and lamps; see-through ones without corner shade and reflections | One large `scene.frag` for all; which parts see-through materials skip was not checked |
| `include/functions_lighting_base.fxh:121` | Such switches must be fixed when the shader is built, not asked for each picture dot: the branches cost much | `versions.rs` builds versions; `scene.frag` still has 19 places with `discard` to look through |
| `fx/deferred_shading.fx:393`, `:500` | The picture is cut into tiles by what they need; cheap shaders for most, the large one only for the rest | Not here, needs another way of drawing |
| `fx/prototype_visibility_buffer.fx:14` | Tried: writing a far depth instead of `discard`. 30 % slower on an RTX 3070 | Do not try it |
| `include/functions.fxh:46` | Fixed powers as multiplications; the newer compiler does not do that by itself | Look through the `pow` calls of our shaders |
| `include/functions_shadow.fxh:233` | Their own open point: read the four part borders at once, not one by one | Look at how ours are sent |
| `include/functions_damage.fxh:567` | If shadows are too slow: leave the noise at the edge of a hole out of the shadow | For our own holes and breaking: the same can be left out in `depth.frag` |
| `include/functions_shader_profiling.fxh:8` | Measuring inside a pixel shader makes it slow, as it stops the early depth test | Measure whole passes with timers, as `trace.rs` does |
| `fx/particle_bindless.fx:780` | Far particles get fewer and fade out between two distances | Not found here; for dust and smoke of large shows |
| `include/functions_particles.fxh:80` | The right light for particles is dear; it is on only when wanted | Not checked |
| `fx/environment.fx:31`, `:5056` | Shadow in fog is costly; they shrink and blur the map first | Only when fog comes |
| `include/functions_clouds.fxh:337` | Weather maps by region were switched off: over 10 ms | Do not build it |
| `fx/ssr.fx:709` | One step size decides the cost of the reflections | Only when such reflections come |
| `fx/water_ocean.fx:171` | Soft edges of water by coverage made the depth test fail and cost much in DirectX 12; switched off | Do not copy it |
| `include/terrain.fxh:92`, `:93` | Ground: back sides and what is outside the view are dropped before it is made finer | Only when terrain comes |

### 7.2 Hint texts in the exe

| Text at | Function | What it says or does |
| --- | --- | --- |
| 0x145584670, 0x145584650 | 0x1424192b0 | Makers' tool `rd3d::OptimizeCfg`: makes a config smaller and saves it. Only caller 0x1424d66e0 |
| 0x145584630 | 0x142419000 | The same tool: a nested file config was put into its parent |
| 0x145584940 | 0x142418440 | The same tool: transformers one after another joined into one |
| 0x145584970, 0x1455849b8 | 0x1424189a0 | The same tool: useless transformers removed; the one that hides is moved to the top, so it is asked first |
| 0x1455a0ea0 | 0x1425ebba0 | Makers' tool: coarser meshes were made |
| 0x145572ba0 | 0x142395610 and five more | Warning: a list for the card is too small, make it larger (processor side) |
| 0x145572c70, 0x145573218 | 0x14235d1f0 and others, 0x1423732c0 | The same for the short-lived and the lasting list on the card |
| 0x145572c10, 0x145580e30 | 0x14a6a7460, 0x1423a2030 | The same for offsets and fixed resources |
| 0x1455803e0 | 0x14238a090 | A spare buffer had to be made in the middle of a picture; the text asks the engine team to find out why |
| 0x145573820 | 0x142361590 | The shared buffer for sending textures was full in this picture |
| 0x145580170 | 0x14238e780 | Too many kinds of material parts for the fixed table |
| 0x14557f790 | 0x14237cdb0 | A shader wants a corner value that the mesh does not have |
| 0x145583a88 | 0x142401c30 | Page: which size of each texture is loaded |
| 0x14559dc80, 0x1455a28a8 | 0x14259c3f0, 0x1426014f0 | Names of the two jobs that sort shadows on the card, objects and ground |
| 0x145566790 | 0x1422b8bf0 | Loading: all that is needed first is there |
| 0x145449a78 | 0x1404a3300 | Page: memory used by the game's shared logic |
| 0x14574a8f0 | 0x14365e120 | Page: working out all combinations is slow, close it |
| 0x1456d7b08 | 0x142d21140 | Page of the bridges: share of places that may be dear |
| 0x1456ed730 | 0x142ded410 | Memory page: empty, needs another build |
| 0x145778c50, 0x145778f50 | 0x143c44390, 0x143c42240 | Pages: memory of units and of resident people, with a limit |

The function of a text is the one that uses it. Read in the code: 0x1424192b0, 0x1425ebba0, 0x14238a090, 0x142401c30, 0x142d21140,
0x14365e120, 0x142ded410, 0x1404a3300. The others are INFERRED from the text alone.

**What it means for us:** the hints of 7.1 for shadows (small casters, casters outside a part, clip distances) belong to point 2 of
section 5.

**Joining transformers: counted on 2026-12-25, not worth building.** Of all 19,444 .cfg of Anno 117 (168,882 transformers) 394 orientation
transformers follow another one, only 86 with the same conditions; the one that hides is not first in 12 files. The shipped files look as if
the tool had been run on them (INFERRED). `hippodrome.cfg` with all files in it: 2,489 files placed, 4,820 transformers, 0 to join, 310 orientations that
change nothing. Our `cfg.rs` joins each chain into one place while it loads, and nothing of it is left for a picture; the places of all
its different files take 6 ms, once, of about 50 ms to find all parts. (333 ms the first time: 274 of them are `game.shaders()`, once per game, which `shelf.rs` reads while the game opens.) Reading of the tool in the exe: not done, as nothing depends on it.

### 7.3 The names with `DEBUG_` (2026-12-25)

They are switches of the makers, no hints: each shows one step of the picture alone. 0x1425b5f90 (slot +0x20 of the table 0x145597048)
gives the 21 names and numbers of `DEBUG_OVERLAY_*` to the script side; the shaders compare `cDebugOverlay` with that number.

| Names | What they show |
| --- | --- |
| ALBEDO, GLOSS, METAL, NORMAL, VERTEX_COLORS | what the textures and corners give, before any light |
| MATERIAL_AO, AO, SO, SELF_SHADOW, SSS | shade in corners from the texture, all of it, that for reflections, shadow, fine shadow near edges |
| AMBIENT, BLOOM, REFLECTION_RATE, RAYTRACED_GI, RAYTRACED_REFLECTIONS | light from around, glow, how finely reflections are worked out, traced light and reflections |
| BASE_COLOR_EXTREME | textures that are too dark (blue) or too bright (red); BASE_COLOR_OCCLUDED: colour times corner shade |
| **PARTICLE_OVERDRAW** | speed: how many particles lie over each other at each dot (`fx/particle_bindless.fx:2041`) |
| **SHADER_PROFILER** | speed: meant to show what the shader costs at each dot (`include/functions_shader_profiling.fxh`) |
| NONE, DEBUG | nothing; free for tests |

- **Compiled out in the shipped sources (PROVEN):** `WriteDebugOverlay` and `IncrementOverlayValue` (`include/constants.fxh:293`, `:303`) do nothing
  without `DEBUG_OVERLAY_ENABLED`. No shipped shader source sets it and the text is not in the exe. So all rows but VERTEX_COLORS and
  SHADER_PROFILER stay empty, also the one for particles.
- Those two are left out with `RENDERENGINE_LEAN`, which 0x1425d9eb0 sets when byte +0x307 of its object is on (0x1425da475). The constructor
  turns it on (0x1425d94e9) and no other write to that offset was found near it, so they are left out too (INFERRED: a write by copy is not excluded). The profiler reads a clock only on Vulkan (`ReadClock` gives 0 otherwise),
  so on DirectX 12 it measures nothing.
- `DEBUG_ZENABLE`, `_ALPHABLEND`, `_LIT`, `_NOCULL`, `_NOWATERCLIP`, `_WIDE_LINE_ENABLED`, `_INSTANCING_ENABLED`: versions of `debug.fx`, for the
  lines and boxes of the makers. 0x142567590 picks them by bits (1, 2, 4, 8, 0x20). `NOCULL` means both sides of a face, no speed trick.
- `debug_overdraw.fx` (0x1425e0390) is named in the exe but NOT PRESENT in the archives; `debug_post.fx` is there.
- `debug_ini.lua` (0x14462f2d0, a message about log categories): NOT PRESENT in the archives.

### 7.4 What still works in the shipped game (2026-12-25; read in the exe, not run)

**Start options.** 0x140466f70 registers 23 names, 0x140467870 compares the command line with that list, 0x140467b50 carries them out. All
23 are in both, so none is taken out of the shipped build. (Accepted is proven; the effect only where the table says so.)

| Option | What the code does |
| --- | --- |
| `/benchmark [script]` | makes the benchmark object ([0x14746ed48]) if it is missing and stores the script at +0x60, flag +0xa0 (0x1432832c0); without a value `benchmark.lua` |
| `/continuebenchmark` | makes the same object and calls 0x143283330, which also runs for a left `Benchmark_*.bench.inprogress` (0x143280af0) |
| `/nointro`, `/nopreload` | set one byte each in the same settings object (+0x10, +0x11). What is not preloaded: NOT READ |
| `/windowsize`, `/windowpos` | two numbers into +0x74 and +0x68, with a flag each |
| `/loadinitfile` | keeps a file name at 0x146be95c8; `/loadsavegame` a saved game |
| `/precompiledshadercheck` | byte +0x65; by its name a check of the finished shaders. Its reader: NOT READ |
| `/crashtest`, `/manualdesync` | tests of the makers; not useful here |
| the other 12 | content packs, test folders, `/checksum`, `/pipe`, `/restrictplaytime`, two for Bloomberg |

**Useful for speed: the benchmark.** It gives frame rate, worst and best 5 %, whether the card is the limit, and scores (section 6).

**The makers' window (ImGui): code is there, cannot say that it opens.** 0x14250ec50 runs each frame but leaves at once unless byte +0x3c0 of
[0x14746f0c8] and byte +0xa8 of its own object are on. Who sets them: UNKNOWN. Its layouts folder is `data/dev/config/engine/imgui_layouts/`.

### 7.5 Fewer and smaller particles from far away (2026-12-25; PROVEN in exe, shader and shipped files)

- **Tags.** Six, each with a semicolon inside its name, in the exe and in the files alike: `<WorstLoDDistance;>`. Reader 0x1424c7070.

| Tag | Offset | Without the tag (reset 0x14ab83860) | Shipped files |
| --- | --- | --- | --- |
| `DistanceScaleStartDistance;` | +0x104 | 10 | 12,702 entries, 5 kinds, 12,668 of them 10 |
| `DistanceScaleStartScale;` | +0x108 | 1 | 13 kinds, 12,580 of them 1 |
| `DistanceScaleEndDistance;` | +0x10c | 100, scrambled: [0x15295e2e0] xor 0x41eebe4a | 7 kinds, 12,667 of them 100 |
| `DistanceScaleEndScale;` | +0x110 | 1 | 13 kinds, 12,490 of them 1 |
| `WorstLoDDistance;` | +0x114 | 40 | 6,754 entries: 40 (6,744), 100, 50, 500 |
| `WorstLoDDensity;` | +0x118 | 0.3 | 0.3 (6,711), and 0 to 0.6 |

  Counted in all 12,723 `PARTICLE` entries; 5,969 name no WorstLoD, so for these the exe decides.
- **Packing** (0x1425a4d89, in 0x1425a44d0): distance cut to a whole number and to 255 at most (so 500 becomes 255), density between 0 and 1,
  times 255, cut. Then `0x8A00007F | distance << 16 | density << 8`: the near distance is always 10 m, the size at the far end always 127 / 255 x 2.
  With bit 0x2000000 at +0x88 of the object that has the effect, the field is 0xffffffff and nothing is left out. That bit is the
  `.cfg` tag `RenderPropertyFlags` bit 25 (PROVEN, E39, 2026-12-26):
  - The object is the PARTICLE part node (size 0xD0, vtable 0x1455907f8, made in 0x1424c3fc0, freed in 0x1424c40a0;
    `+0x8` parent in the scene tree, `+0x10` its PARTICLE config, `+0x88` flags). 0x1425a4de5 reads it in `r8` of
    0x1425a32e0 (`0x1425a2440` -> `0x1425a32e0` -> 0x1425a44d0). `0x1424c52e0` copies the nearest kind 9/0 ancestor's
    0x48-byte block `[ancestor+0x48..+0x8f]` into part `+0x44..+0x8b` (`0x1424c55be vmovsd [rbx+84h]`), so part `+0x88`
    = ancestor `+0x8c`; 0x1424c55f0 does the same.
  - The `.cfg` node (vtable 0x145590e20) gets `RenderPropertyFlags` from its config: 0x1424adcf0 with flag bit 8 (0x1424addba)
    takes `[config+0x3c] & 0x5e030680` into node `+0xfc` (`0x1424addda..0x1424addf2`). During the view clean-up
    (0x1425d7990 at 0x1425d7c1f -> 0x1424b0150 with `edx` = record dword +8) when `edx & 2`, 0x1424b0150 gives
    node `+0x8c` = `([node+0x8c] ^ [node+0xfc]) & 0x7fffffff ^ [node+0x8c]` = `[node+0xfc]` keeping bit 31
    (0x1424b02f4..0x1424b0310), then calls every child's vtable +0xC8 with `edx = [node+0xfc] & 0x7fffffff`
    (0x1424b0330..0x1424b0338). For the PARTICLE part that slot is 0x1424aba20 (28 bytes): `[part+0x88] =
    (old ^ edx) & 0x7fffffff ^ old`, i.e. the same flags (keeps bit 31). 0x1424ca9e0 is the same setter on the node
    (slot 0xC8 of 0x145590e20) and propagates the same way.
  - Therefore any PARTICLE part under a `.cfg` whose `RenderPropertyFlags` carries bit 0x2000000 (333 of 19,444 shipped `.cfg`,
    e.g. sails, town crier) has +0x88 bit 0x2000000 and its emitters get 0xffffffff (no particle thinning). The bit is a
    file tag value, not a code constant.
- **Shader** (`fx/particle_bindless.fx` 758 to 827): distance from the camera to the middle of the effect, ten steps from near to far. A particle is left
  out when (1 + `wang_hash`(its number)) mod 255 is above the share of the next step; number 0 always stays. Size: the share of the step before,
  times the DistanceScale, which goes evenly. Waves and churns (`PT_WAVE`, `PT_CHURN`) are never thinned.
- **Anno 1800:** the names are NOT PRESENT in its exe.

## 8. Far and small things: what we lack (2026-12-26)

What the game does with what is far away or small, and what `rust/` has. Looked up in our code by name on 2026-12-26; nothing was measured.

| Things | What the game does | Proof | Here |
| --- | --- | --- | --- |
| Whole objects | gone beyond `ObjectViewDistance`, with a fade; gone below the least size | PROVEN, 3.2 | in the source since 2026-12-26 (`whole_object_117.rs`, drawn by `tiny.rs`), off with `--still whole`; single people stay, the user has not decided |
| Parts of an object | gone below the least size, at once; bit 0x2000000 excuses a file | PROVEN, 3.2 | CLOSE since 2026-12-26: `rust/files/src/least_size.rs`, `rust/app/src/tiny.rs`, off with `--still small`; `models_117.rs` for models (by area, or with the whole object); parts do not fade in this game; nested files are asked part by part, each by its own size; people by their own distance; films and shows keep everything |
| Meshes of people | five levels by area and distance; the area times `LODBias` (0x1424bcc48, handed to 0x1424bccc0) | PROVEN, 3.3 | there: `simpler.rs` |
| Meshes of everything else | the same five levels | PROVEN, 3.3 | there for what stands still: `stills.rs`, off with `--still simpler` |
| People | fade out between `ClipDistanceMin` and `ClipDistanceMax`, by the distance of the building | PROVEN, `docs/shared/engine/feedback-actors-timing.md` | built 2026-12-26 (`rust/files/src/people/reach.rs`), by the user's rule "the engine's way"; off with `--still people` |
| Shadows | coarser meshes; what is under `cShadowCullSize` dots is left out for each part | PROVEN, 3.4 and 3.5 | each part takes only what is in it (`rust/render/src/sun_sort.rs`); plants cast with the coarser mesh of their file (`stills.rs`, `plant_shadows_117.rs`); `cShadowCullSize` is not built: it counts whole objects, and no building is that small |
| Particles | fewer and of another size from far away | PROVEN, 7.5 | far ones are left out since 2026-12-26 (`docs/shared/fixes/performance.md`) |
| Lamps | far or weak ones get darker, then they are left out | PROVEN, below | there: `lamp_afar.rs`, used by `lamplight.rs` |
| Cloth | coarser when all together cost too much | limit used in `rust/app/src/cloth/woven.rs` | there |
| Cloth | gone by its own distance | PROVEN, 3.2 (0x14231c490) | there since v0.0.9: `cloth_afar_117.rs`; while it is half gone it is whole here, and its shadow has no holes yet (`ANNO117-CLOTH.md`, job 48) |
| Cloth | coarser by its own distance, waits when out of view | NOTES | **missing** |

**What the lamp rule does here (2026-12-26).** [0x1463245c8] is 1024, so a lamp of a building is dimmed only from about a kilometre on: it saves
nothing in our view. Written all the same (`rust/files/src/lamp_afar.rs`).

**Lamps (PROVEN in the installed exe, 0x14251af30).** For each lamp a value v; brightness times (v - [0x1463238f4]) / [0x146323c28], held between 0
and [0x146323cb0]; at 0 the lamp is not entered in the list (0x14251b15b to 0x14251b178). v = reach (+0xc) x fourth root of red + green + blue (+0x10) x F x B x
[0x1463245c8], divided by the larger of [0x1463238f4] and (distance - [0x1463243f0]): 0x14ac5c750 for a round lamp (called through 0x14251e070),
written out at 0x14251b46c to 0x14251b4bc for a cone, there without B (0x14251b46c takes only F; that its first factor is the reach is INFERRED).

- F = view +0x694, tan(angle x [0x146323af0]) / tan([0x146323a60]) (0x142307711 to 0x1423077c4). Its square is `Eye::factor` in `unit_scale.rs`.
  Installed code: `0x142307711` loads the view's `+0xACh` (the camera angle), `0x142307719` multiplies it by the
  float `0.5` at `0x146323af0`, `0x142307724` calls `0x1451ddac0` with it; `0x14230772d` loads the float `0.375`
  at `0x146323a60`, `0x142307735` calls the same function; `0x1423077b7 vdivss xmm1,xmm6,xmm0`,
  `0x1423077c4 vmovss [rbx+694h],xmm1`, and `0x1423077cc vmulss xmm1,xmm1,xmm1` /
  `0x1423077d0 vmovss [rbx+698h],xmm1` store the square. Readers of `+0x694` in the installed exe:
  `0x1422e33a0` (`0x1422e35da`), `0x14231c490` (`0x14231c507`), `0x1424c67e0` (`0x1424c6a5b`) and
  `0x14251af30` (`0x14251b00c`, the lamps above). Shader side (`data/shaders/include/constants.fxh:19-41`):
  `struct CameraData` has five `float4` (CamPosition +0x00, CamLookAt +0x10, CamDirection +0x20, ProjDesc
  +0x30, FOV +0x40) followed by 12 `float4x4`, size 0x350; its comment defines `FOV.w` as FOVDistanceScale.
  `cCameraBuffer` is `StructuredBuffer<CameraData>` (`constants.fxh:327`), so `FOV.w` is camera record +0x4c.
  The copy into that buffer (**PROVEN**, 2026-12-26): `0x14252dce0` fills the views and calls `0x14252e330`, which
  writes one record of 0x350 for each (`0x14252f8bd imul rdx,rdx,350h`). With rbx = view + 0x1c (`0x14252e3db`),
  `0x14252e498 vmovss xmm0,[rbx+678h]` reads the view's `+0x694` and `0x14252e59c vmovss [r14+rsi+4Ch],xmm0` stores it
  as `FOV.w`. Beside it: +0x40 the angle, +0x44 one over it, +0x48 tan(angle x 0.5) (`0x14252e4ad`).
- B = a brake for point and spot lamps, kept from picture to picture (+0x3d10, updated by 0x14251dd80; 0x14251dd80 returns void): it multiplies the
  lamp worth in 0x14ac5c750 (both calls through 0x14251e070 at 0x14251b156 and 0x14251b276), not in the 100-byte area loop at 0x14251b46c.
  Fullness = max(point_count/6000, cell_entries/131072); k = 1.01..2.0 for fullness <= 0.8 (B rises and stays at 1.0), k = 0.99..0.5 above 0.8;
  B = clamp(B*k, 0.001, 1.0); initial B = 1.0 (constructor 0x14aa1d9c0). Exact instructions and arithmetic in `data-loading-speed.md`
  "Lamp brake 0x14251dd80 and the +0x118 bit 1" (PROVEN, not INFERRED).

**Held models and running clips (jobs 3 and 13, solved, 2026-12-26; installed exe).**

- **Clip advance `0x142528350` (PROVEN).** `rcx` = animation manager (global `[0x1472E71F0]`), figure entries at `[rcx+0x98]..[rcx+0xA0]`, stride `0x248` (`imul 0x248`). It first calls `0x142526f10`, which finds the figure entry whose dword `[entry+0]` equals `[ [[0x14746F610]+0x3DC8] + 0 ]` (the local context's first dword), scanning the figure vector and returning `-1` if none; `0x142528350` only works on that one figure (and returns when the index >= count). Per figure: `dt = [context+0x2c] - [fig+4]` (`[fig+4]` = last time), stored back; per clip slot i (count = `([fig+0x18]-[fig+0x10])>>2`), the 12-byte state at `[fig+0x28]+i*12` is advanced: whole frames added to `[+8]`, fractional part kept at `[+4]` using `vroundss`; then for each slot with `[fig+0x10][i] != -1` (has clip) and current time `[context+0x2c] >= [fig+0x88][i]`, it calls `0x142527e20(fig, i)` (`0x142528450..0x142528471`). After that it walks the 0x30-byte records in `[fig+0x200]..[fig+0x208]` via `0x142528020`, and computes the per-clip frame position `[fig+0x100]+i*4 = floor? frames / frameMs` from `[fig+0x58][i]` (duration/period) and `[fig+0x40][i]` (`0x1425284e0..0x14252858e`; the value is `frames / [fig+?]` clamped) — the `FrameIndex` sent to the card.
- **Clip start/update `0x142527e20` (PROTECTED WALL).** The function is `jmp 0x14ac7f800` (scrambled code); its body cannot be read plainly; note the address if the build exposes the target later. The caller contract is as above (figure, clip index).
- **From one movement to the next (PROVEN 2026-12-26, installed exe).** Each clip of a figure (0x248 bytes in the vector
  at manager +0x98) has 20 bytes in the array at +0x70: its own weight, from, to, begin and end (milliseconds of the game clock).
  A new clip gets from 0, to 1, end = begin + span (`0x142527364`, `0x1425273c1` to `0x142527404`). The share at a moment is a
  straight line, `clamp01(from * (1 - s) + to * s)` with s = (now - begin) / (end - begin) (`0x142528230`), times its own weight,
  divided by max(sum of the group, 0.0001) (`0x1425280a0` to `0x1425281b4`). The one that is replaced gets from = its share now,
  to = 0 and the same kind of span (`0x14247836d` to `0x1424783a0`); it runs on meanwhile, because every clip is
  advanced alike (`0x1425283f0`). The span is the word at +0x32 of the player, 166 ms when that is 0 (`0x142478226`); people of
  the feedback scripts pass 166 (`0x143c31146`). It is 0, a cut, when a clip that plays a counted number of times, or does not repeat, stops
  at its own end (`0x14247822d` to `0x142478245`). `rust/app/src/fades.rs` does this.
- **Several clips of one sequence (PROVEN 2026-12-26, installed exe).** Each track element of type 0 starts its own clip
  (`0x142477cf0`): begin = begin of the sequence + StartTime / speed (`0x142477d94` to `0x142477dae`), loops = LoopCount, 1 when that is 0
  and the sequence is not looped (`0x142477df4`), speed = speed of the sequence / Scale (`0x142477e20`), not started when Scale is 0.
  It rises over (element +0x18 - StartTime) * speed (`0x142477dca`); once other clips run on the figure, over the word at +0x30 of the player instead
  (`0x142477f80`); over 166 ms when that is 0 (`0x142477f8f`). Element +0x18 = max(EndTime of the element before it with the same ModelID, own
  StartTime), counted when the file was read (`0x1424d8a6f` to `0x1424d8a90`). At its EndTime it runs on and falls to nothing over the span of the line
  above. All that run are mixed as shares of their sum; there is no "last one wins". Difference to Anno 1800: there the overlap of the tracks always counts, and
  a clip goes at once at its EndTime.
  - **How a joint is mixed (PROVEN in shipped `data/shaders/fx/animation.fx` and CPU command builder `0x142527ac0`, installed data).**
    The CPU writes one `SamplingCommand {FirstKeyFrame, ResultIndex, FrameIndex, Weight}` (16 bytes) per clip and
    bone and one `BlendCommand {NumInstances, FirstBone, NumBones, FirstResultIndex, FirstSampleIndex, ModelInstanceKey}`
    (32 bytes) per figure record (`0x142526580` -> `0x142527ac0`; weight `fig+0xD0[slot]` after normalisation by
    max(sum, 1e-4), frame index `fig+0x100[slot]` = frame number / clip frame duration). `csSampleCurves` samples
    each command: `FrameIndex = (int) + frac`; `FirstKeyFrame == 0xFFFFFFFF` means this clip has no track for that
    joint and yields identity quaternion `(0,0,0,1)` and zero translation, **with the clip's Weight still sent**.
    Otherwise two resampled keys (16-byte compressed length) are uncompressed, normalised, linearly interpolated
    (`normalize(lerp(q0, q1, frac))`) and translation lerped; no dot test here (the clip loader already aligned
    neighbouring keys). `csBlendBones` -> `BlendBones`: per bone, `rotation = identity if NumInstances == 0 else 0`,
    `translation = 0`; for each clip in the record, `sampleRotation` and `sampleTranslation` are weighted by
    `cSamples[...].Weight`; if `dot(sampleRotation, rotation) < 0` all four `sampleRotation` components are negated
    (shortest arc against the **accumulated** rotation); then `rotation += w*q`, `translation += w*t`. The matrix is
    `MatrixTransformation(translation, rotation, scale=(1,1,1))`: `QuaternionToMatrix` calls `normalize(rotation)`
    once more, and **scale is fixed 1.0** (no size track). Parent: `parentOffset = cSkeletons[bone].TranslationZParent >> 16`;
    if nonzero `transform = MUL(transform, parentMatrix)` else `transform = MUL(transform, worldMtx)` (identity when
    `GetStoreAnimationsInOS` is set); then when `NumInstances != 0` `transform = MUL(initPosInv, transform)` with
    `initPosInv` the inverse rest frame from `cSkeletons` (skipped when `NumInstances == 0`).
    Consequently: a joint named by one clip only (single clip or all other clips send no track -> identity local)
    takes that clip's local pose when the other weights are zero; if another clip sends identity for it, the blend is
    weighted between that clip's pose and identity (local translation 0, identity rotation, i.e. the parent frame
    after hierarchy), not a rigid fallback. A record with `NumInstances == 0` uses identity local per bone.
  - **Counts, groups, tags and defaults.** The figure's per-clip arrays are resized to `fig+0x240` by
    `0x142526fe0` in `0x14252b3c0` (called from `0x1425d7990`). `0x14252b0d0` hands out a slot: ticket
    `fig+0x244++`; if the ticket is below the ring capacity `fig+0x238` it takes the slot id from the ring at
    `fig+0x220/+0x228/+0x230`, else `fig+0x240++` (a new slot id; no cap or eviction in the readable code; every
    record's clip list is normalised as a whole group, so more clips only rescale all shares). The clip lookup
    `0x142526f80` and the clip start/update `0x142527e20` are protected jumps (`0x14ac7f430`, `0x14ac7f800`, both
    >= `0x1478ed000`): not read; what they do inside is UNKNOWN. Tags read below the protected line: SEQUENCE
    layout from the non-protected property handlers `0x1424d90a0` / `0x1424d8c30`: `SequenceID +0x48`, `Speed +0x50`,
    `EffectRestartOffset +0x54`, `Looped +0x58`, `DisableEffects +0x59`, `RestartEffects +0x5A`; runtime node ctor
    `0x142476ae0` defaults speed `+0x34 = 1.0`, weight scale `+0x38 = 1.0`, flags `+0x24 = 0x02`, `+0x20 = -1`,
    `+0x48 = -1`, `+0x4C = 0`; fallback word `+0x30` is not set by the ctor and its zero gives 166 ms (`0x142477f8f`).
    Track/TrackElement/Type tags are read by `0x1424d7ca0` / `0x1424d8120` (confirmed 2026-12-28, job 101: reader `0x14abb9400` fields `SequenceID +0x48`, `Speed +0x50`, `EffectRestartOffset +0x54`, `Looped +0x58`, `DisableEffects +0x59`, `RestartEffects +0x5A` and constructor `0x1424d72e0` defaults read again); type-0 `StartTime +0x08`, `EndTime +0x0C`
    by `0x142478d50`, `ModelID +0x10`, `AnimationID +0x14` in `0x142477cf0`; ANIMATION runtime reads `LoopCount +0x58`,
    `Scale +0x5C`, clip data `+0x60` in `0x142477cf0` (Scale 0 -> clip not started; LoopCount 0 with Looped 0 -> 1).
    The SEQUENCE/ANIMATION/type-0 readers and resets (`0x14abb9400`, `0x14a467500`, `0x14aa2a130`) are protected, so
    the .cfg defaults of `Looped`, `Speed`, `DisableEffects`, `RestartEffects`, `SequenceID`, `FileName`, `LoopCount`,
    `Scale`, `StartTime`, `EndTime`, `ModelID`, `AnimationID` were **not read** here (unknown; not taken from data).
  - **Shipped example with hand weights:** `data/base/graphics/library/wildlife/_old/goat_african/goat_male_02.cfg`,
    sequence 1060 (`Speed 1`, `Looped 1`): ModelID 0 has Track 1 `AnimationID 2` (`goat_idle_01.rdm`) `[0,5200]`
    and Track 2 `AnimationID 3` (`goat_idle_02.rdm`) `[0,2000]`, both Scale 1.0, LoopCount 0. Both start together;
    element 1 (first for Model 0) has `element+0x18 = 0`, element 2 has `max(5200,0) = 5200`, but because clip 1
    is already running the runtime player word `+0x30 = 0` selects the 166 ms fallback for both, and at clip 2's
    EndTime 2000 it fades from its current share to 0 over the 166 ms fallback (`0x14247822d..0x142478245`).
    At local `t = 83 ms`: raw A = 83/166 = 0.5, raw B = 0.5, sum = 1 -> shares A = 0.5, B = 0.5. At `t = 2083 ms`
    (83 ms after clip 2 ended at 2000): A raw = 1; B fades 0.5 -> 0 so raw B = 0.25; sum = 1.25 -> shares
    A = 1/1.25 = 0.8, B = 0.25/1.25 = 0.2. At `t >= 2166 ms` B = 0, A = 1.0 (until its EndTime 5200).
    Translation mixes linearly with these shares; the quaternion is the weighted sum with sign flips against the
    accumulated rotation, normalised by `QuaternionToMatrix`.
- **Animation manager global `0x1472E71F0` and figure vector.** The constructor is `0x142528cf0` (tab at `0x14558f1f8`); `0x142526580` (vtable callback `0x14558f120`) walks the figure found by `0x142526f10`: for each 0x30-byte record in `[fig+0x1E8]..[fig+0x1F0]` and `[fig+0x200]..[fig+0x208]` whose `+0x28 != -1` it calls `0x142527ac0` (blend/sample command, §3.4).
- **Ask by the model code.** `0x1424b69d0` (model draw/transform update) calls `0x14252a220` with the animation manager at `0x1424b7006` (after `0x1424b6fdd`), which locates the local figure through `0x142526f10` and reads the record list at `fig+0x118` through `0x1422faf20`; it returns false (`0x1424b700f`) when that ask fails, otherwise the model transform math continues. `0x1424bc460` / `0x1424bc650` read/write the model's bone-matrix slot handle (`+0x44`, bit 0 = holds slot, offset in bits 1..28) and query `0x14254b380` / `0x14259aa80`; `0x1424b67b0` moves the slot while the model level changes.
- **Skeleton registration from a model LOD (`CModelObject::InitLOD` `0x1426218b0`, PROVEN; correction).** The function carries the string `rd3d::CModelObject::InitLOD` (`0x1426219c2`). At `0x142621b6c` it calls `0x142529a20` with the LOD's RDM/model data `[rbx+0x18]` (rbx = level object `[model+level*8+8]`). `0x142529a20` builds the **GPU skeleton rows** from the RDM skeleton's 0x58-byte joints (translation/rotation with w negated/parent) into 0x10-byte rows at animation manager `[0x1472E71F0]+0x818` (count at `+0x80C`, index at `+0x810`); it hashes the skeleton name (FNV-1a 64) and stores `{first row, joint count}` in the unordered map at `+0xB0` (`0x142529d93..0x142529db2`), pool list at `+0x80`. This is the skeleton-row builder; it is **not** the 0x248-stride figure vector (matches `ANNO117-01-CONTAINER.md` §10: 0x142529a20 = GPU skeleton rows).
- **The 0x248 figure entries and model binding (PROVEN).** Figure entries live at `[0x1472E71F0]+0x98..+0xA0`, stride `0x248`, key dword at `+0`; destroyed by `0x14253b330 -> 0x14252a160`. Vectors inside a figure: `+0x10` clip-slot ids (dwords), `+0x28` 12-byte weight/time per slot, `+0x40`, `+0x58`, `+0x70`, `+0x88` times, `+0xA0`, `+0xB8`, `+0xD0`, `+0xE8`, `+0x100` per-clip FrameIndex floats, `+0x118` structure with event/clip ranges and list at `+0x218`, count at `+0x130`.
  - A `CModelObject` keeps a figure key at `+0x30`. On a mesh-level change message (handlers `0x1424b8650`, `0x142666e30`, ids 0x52..0x55) `0x1424bb740` releases the old figure: if byte `[obj+0x44]&1` it calls `0x14252b2b0(key, clipIndex)` and `0x14252aee0(key, clipIndex)` — the latter finds the figure by key and sets `[fig+0x10][i] = -1`, `[fig+0x88][i] = -1` and removes the entry from the list at `fig+0x218` (`0x14252afe0..0x14252b01a`) — then stores sentinel `[0x1455915f0]` into `[obj+0x30]`. `0x1424bb490` re-binds: hashes/looks up a name hash table, calls `0x14252ac80(key, ...)` which looks up the figure by key and updates the structure at `fig+0x118` / writes the returned key into `[obj+0x30]` (`0x1424bb6e4..0x1424bb6fc`). `0x1424bc650` tests the bone-matrix slot handle (`+0x44` bit 0) and `0x1424bc460` takes a new slot; `0x1424bd810` calls `0x14252b2b0`. These are mesh-level-change handlers, not the draw-list path.
  - `0x142527530` drains a queue at `[animmgr+0x7E0]..[+0x7E8]` of command records (`+0` figure key, `+4` slot, `+0x14` type 0/1/2) and applies them to the matching figure (type 1 calls `0x1425277d0`); it clears/updates slots at `fig+0x118..` (e.g. `0x14252764b..0x142527688`).
- **Held models: the clip-use counter (job 13, PROVEN in the installed exe; older-build addresses in the first job 3 note are stale).** The rule is the same shape as Anno 1800, but the counter is a byte in the MODEL node itself:
  - **Which field puts a MODEL into a sequence:** a type-0 `TrackElement` of the playing SEQUENCE names `<ModelID>` (`+0x10`), `<AnimationID>` (`+0x14`), StartTime `+0x08`, EndTime `+0x0C`; the sequence's event evaluator resolves it through `0x1424cabe0(layer, 2, ModelID)` (see `0x142477cf0` at `0x142477d31..d36`, and `0x1424779f0` at `0x142477adc..aeb`) and starts the clip on that model node. There is no per-model sequence-id field.
  - **Counter byte:** MODEL nodes (type 2) use byte `+0x6E`; the other counted node kind (type 4, particle) uses byte `+0xC8`, with the same arithmetic (`0x1424ce316..35d`, `0x142478a8d..b0`, `0x142478add..afe`).
  - **Reset/setup `0x1424ce130`:** called from `0x1424ca0d0` (at `0x1424ca226`) and `0x1424cd9f0` (tail at `0x1424cdb70`), which build the list of nodes named by the CFG's sequence track elements (`0x1424ca0d0`: `0x1424ca181..1ef`). `0x1424ce130` walks the layer's nodes: for type 2 it reads `[rdi+0x6E]`; if the node is in the named list (`cl != 0`) it writes `0` (`0x1424ce322`), otherwise it writes `0xFF` if not already (`0x1424ce328..32c`). Type 4 does the same to `+0xC8` (`0x1424ce337..35d`). So a model named by **any** sequence of the CFG starts at `0`; a model no sequence names stays `0xFF` and is always drawn (e.g. 117 `worker_lean_m_01` model 1, the smith's hammer, has no clip and shows by its `VISIBILITY_TRANSFORM` alone).
  - **Constructor/reset `0x1424b59e0` / `0x1424b36a0`:** `0x1424b59e0` sets `[rbx+0x6E] = 0xFF` at `0x1424b5c9d`; `0x1424b36a0` sets `[rdi+0x6E] = 0xFF` if it was not already at `0x1424b3845..384b`.
  - **+1 on clip start (`0x142478a80`):** for kind 2 loads `cl = [rax+0x6E]`, if `< 0xFF` increments and stores (`0x142478a8d..a98`); kind != 2 does the same at `[rax+0xC8]` (`0x142478aa2..ab0`, notify `0x1424c6470`). Called from the type-0 clip start path `0x142477cf0` at `0x142478053`, and from the event paths `0x1424777d0` at `0x142477925` and `0x1424779f0` at `0x142477a9b`.
  - **-1 on clip stop (`0x142478ad0`):** loads `cl = [rax+0x6E]`; if non-zero decrements and stores (`0x142478add..ae7`); kind != 2 does `+0xC8` (`0x142478af1..afe`). Called from `0x1424779f0` at `0x142477a71`.
  - **Draw test (`0x1424b4110`, called by the model node vfunc `0x1424b45f0` at `0x1424b462c` and by `0x1424bd290` at `0x1424bd36c`):** at `0x1424b41db` `cmp byte [rbx+0x6E],0; seta r9b`, then calls `0x142325120(node, state, 0, r9b)` at `0x1424b41ed`. `0x142325120` returns false at `0x1423251be` when `[node+0x18] & 0x2000000` is set (`0x14232513a..14f`), when `r9b == 0` (count 0, `0x142325151..154`), or when the config's condition mask (`[node+0x10]+0x30`) is non-zero and misses the state's mask (`state+0x40`, `0x142325156..164`). On false, `0x1424b4110` aborts (`0x1424b41f3 je 0x1424b45cd`), so the node is not drawn. (The older 117 build's `0x1424b2fc0` draw test is `0x1424b4110` in the installed build; `0x1424ccfe0`, `0x142477930`, `0x142477980` in old notes are now `0x1424ce130`, `0x142478a80`, `0x142478ad0`.)
  - **What happens before, during, after, or without a clip:** before a clip's StartTime the counter is `0` -> hidden; the type-0 clip start increments -> drawn; when the clip stops the decrement returns it to `0` -> hidden again (if another clip of the same model is still active the count stays > 0). A sequence with no type-0 element naming that model leaves its count `0` -> hidden for that whole sequence. A model no sequence of the CFG names keeps `0xFF` -> always drawn.
- **Held nested FILE entries in 117 (PROVEN, job 13):** many 117 held tools are not MODELs of the person's CFG but `Files` entries, e.g. `data/base/graphics/celtic/units/inhabitants/production/field_worker/field_worker_basket_lean_f_01.cfg` holds `basket_02.cfg` with `BONELINK_TRANSFORM (ModelID 0, SkeletonID 0, BoneHash 734730020)` and `VISIBILITY_TRANSFORM <Conditions>67108864</Conditions>` (`Irrigated`), while `field_worker_shovel_lean_f_01.cfg` has two FILE entries with `Conditions 1048608` (`0x100020`) and `1048640` (`0x100040`). The field that says in which sequence such an entry is shown is the `Conditions` mask of its `VISIBILITY_TRANSFORM` (`+0x18`; job 7/11). A sequence's type-2 `TrackElement` ORs its `<Condition>` value into the object's condition mask in `0x1424779f0` (`0x142477a3d..a44: mov eax,[rbx+10h]; mov ecx,[rax+10h]; or dword [rsi], ecx`), and the visibility transform test rejects the entry when `[record+0x3C] & Conditions == 0` (job 11, `0x14abba111`). Thus in a sequence that raises no matching bit the held FILE is hidden for the whole sequence; if it does, it shows attached to the bone (faded by AnimationTime/AnimationMode when the bit toggles).
- **Still open in 117 (not part of the hidden-entry rule):** what `[fig+0]` compared in `0x142526f10` is (its value comes from the local context object's first dword `[[0x14746F610]+0x3DC8]+0`), and what the protected `0x142527e20` does internally.

**Which archives there are, and which one has a file (PROVEN 2026-12-27).** The game does not look into the folder, sorts nothing and knows no patches (`patchfiles` is in no text of the exe): `maindata/file_h.db`
tells all.
- `CGameClient::InitRDAFileSystem` 0x140463850 loads `maindata/file_h.db` (name 0x145442de8, taken at 0x1404638c9); its reader is 0x1403dbb80.
- The list `ArchiveFiles` (name 0x14543f080, taken at 0x1403dbd00) goes into the vector +0xd0 in the order of the file: 0x1403dbd32 -> 0x1403e2720 -> 0x1480f6e00, one entry after the other, 0x28 bytes each
  (0x1480f6e90 to 0x1480f6ed5; the step `48 83 C7 28 48 83 ED 01 75 B9` at 0x1480f6ecd). No comparison, no sort.
- Then each archive gets its stream in that order (from 0x1403dbf84 on; name of number esi at 0x1403dbf9a).
- Of each file the index has one record; its byte +0x14 is the number of the archive (`ArchiveFileIndex`, 0x1403fc0d7). A read takes it (0x1403ddb9f `45 0F B6 66 14`) and goes to the stream with that number
  (0x1403ddbd2 `4E 8B 2C E0`). Who wins was decided when `file_h.db` was made.
- `maindata/{}{}.rda` (0x1456ed590, in 0x142dec610) only asks whether the archive of a spoken language is there. PROVEN: the first word is `AudioLanguage`, the second is always 0 (0x142dec66e).
  It stands in asset 51206 `LanguageConfig`, `Languages`: 12 languages of 0x50 bytes from +0x10 on (reader 0x14c1721d0), the word at +0x18 of each (0x142995d99 `4C 8D 47 18`, "AudioLanguage" 0x145646f70),
  and 0x142dec69a takes it from there (+0x28). The data name en_us (8 languages), de_de, fr_fr, ru_ru and zh_cn; there is no `ru_ru0.rda` in the folder, so the answer for that one is no.

DATA, all archives against the index: 44 listed, the same 44 in the folder. In the order of the list, with the last one winning and deleting entries taking files away, all 430,836 files have the archive of
the index, and the 1,984 others are marked as deleted there (flag 8). Our own order (`archive.rs` `open_all`) differs from the list (`file_browse_patterns` is last there, `graphics_roman_celtic` before
`graphics_roman`), but no file gets another archive by it. All ten `zz_patchfiles` replace files of earlier archives; none of the other 34 does.

## 8. LOD choice by screen area (job 125, installed exe and shipped files, 2026-12-27)

All addresses are of the installed `Anno117.exe` (SHA-256 `4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`). PROVEN unless marked. This closes the old lead of
`data-loading-speed.md` line 121: old selector `0x1424b4f70` + shift `0x1150` = installed **`0x1424b60c0`**; old caller `0x1424bbb70` = **`0x1424bccc0`**; old area function `0x14242d150` = **`0x14242e2a0`**.
It confirms §3.1 and §3.3 and adds the exact instruction bytes, tie-breaking, the cache of 0x142597ee0, the status of `FadeDistanceMultiplier` / `LODDistances`, and the viewer gaps.

### 8.1 Settings object, fields and shipped values

**The object is `[0x1472e71b0]`, not in `[0x14746f...]`.** `0x1422b64a4` allocates 600 bytes (0x258) and `0x1422b64b1` calls constructor
`0x1422a7d10`, which writes the name `"CEngineSettings"@0x1455648f0` (`0x1422a7da6`) and stores `this` into `[0x1472e71b0]` at `0x1422a80d7`
(`48 89 3D D2 F0 03 05`). The `[0x14746f...]` pointers are other objects: `[0x14746f0c8]` is `CRenderEngine` (`+0x35c` forced LOD level,
`+0x220` test switches), `[0x1472e7210]` is the device/display object (its vtable slot `+0xD0` gives picture width and height), `[0x1472e7218]`
the view list, `[0x1472e7308]` the model manager. `0x1422badd0` chooses `data/base/config/engine/enginesettings/default.xml` or `extended.xml`
(renderer byte `+0x81` bit 2); `0x1422a8530` (file reader, called by `0x1422a8c50` <- `0x14a59bc30`) reads the whole `EngineSettings/ViewDistance`.

The per-level fields are the last 0x74-byte quality record, copied to `settings+0xc8` by `0x1422a96c0` when the ViewDistance index (`+0x78`)
changes; its constructor is `0x1422f7220` called on `settings+0xc8` at `0x1422a7ebe` and on each record at `0x1422a81b0`/`0x1422a8278`.
Records live at `[settings+0x238]`, up to 5 (`cmp r12d,5`, `0x1422a8918`), named `"QualityLevel%d"@0x1455648a8` (`0x1422a89c4`).
Reader of one record: `0x1422f72d0`, called at `0x1422a8a6b`.

| Field (settings offset) | Tag, reader and store | Default (ctor) | Shipped `default.xml` (levels 0..4) | Shipped `extended.xml` difference |
| --- | --- | --- | --- | --- |
| `+0x208` pointer, 5 floats `LODAreas[0..4]` | `"LODAreas"@0x1455648d0` (`4C 8D 3D FE C2 2B 03` at `0x1422a85cb`), lookup `0x1422a85eb`, each LOD0..4 read by `0x14042e8e0` at `0x1422a8652`, stored as-is | vector empty (filled from file) | 0.25 / 0.057 / 0.015 / 0.0045 / 0 | same |
| `+0x220` pointer, 5 floats `LODMinDistances` squared | `"LODMinDistances"@0x1455648b8` (`0x1422a86df`), lookup `0x1422a86ff`; each value squared `vmulss xmm0,xmm6,xmm6` at `0x1422a88b1` (`C5 CA 59 C6`), stored at `0x1422a88ca` (`C5 FA 11 04 07`) | vector empty | 0 / 5 / 10 / 15 / 20 -> squares 0 / 25 / 100 / 225 / 400 | 5 / 10 / 15 / 20 / 30 -> 25 / 100 / 225 / 400 / 900 |
| `+0xf4` float, least mesh area in pixels | no tag, no file field | 25.0 at record `+0x2c`: `0x1422f7253 C7 41 2C 00 00 C8 41` | 25.0 | 25.0 |
| `+0xf8` float `FadeDistanceMultiplier` | `"FadeDistanceMultiplier"@0x1455689a0`, `0x1422f72d0` stores to record `+0x30`: `0x1422f740a 4C 8D 47 30`, call `0x1422f7416` | 0.01 at record `+0x30`: `0x1422f725a C7 41 30 0A D7 23 3C` | 120 / 50 / 30 / 20 / 20 | same |
| `+0xfc` float `LODBias` | `"LODBias"@0x145568998` (`0x1422f741b`), record `+0x34`: `0x1422f7430 4C 8D 47 34`, call `0x1422f743c` | not written by `0x1422f7220` | 0.18 / 0.5 / 1.0 / 1.5 / 2.5 | same |
| `+0x100..+0x110` `LODDistances[0..4]` (record `+0x38..+0x48`, squares at `+0x114..+0x124`) | `"LODDistances"@0x145568e40` | 20 / 60 / 140 / 200 / 400 | read from file | distances differ |
| `+0xb8` int, forced LOD level | none | -1 at `0x1422a7e92` (`C7 87 B8 00 00 00 FF FF FF FF`) | written each BeginFrame from renderer `+0x35c` when >= 0 (`0x1422b8dc0 8B 8E 5C 03 00 00`, `0x1422b8dca 48 8B 05 DF E3 02 05`, `0x1422b8dd1 89 88 B8 00 00 00`); reset to -1 at EndFrame `0x1422b9866`/`0x1422b9877` (`C7 80 B8 00 00 00 FF FF FF FF`); renderer `+0x35c` is written at `0x1422c0ee1` (`89 88 5C 03 00 00`) from an int argument in the big command/event handler `0x1422c0ae0` | -1 in normal play | -1 in normal play |

- `0x1422a96c0` compares the whole 0x74-byte record (so it touches `+0xf8` and `+0x100..` only as bytes). `anno_research 117 global 0x1472E71B0 0xf8`
  returns **0 readers** for `FadeDistanceMultiplier`; `global ... 0x100` and `0x110` also return **0 readers** for `LODDistances`. So no consumer of
  either setting was found below the protected line through the global pointer (UNKNOWN: a copy passed as argument or protected code).
- Shipped XML verified from `maindata`: `config.rda` holds `data/base/config/engine/enginesettings/default.xml` (4,386 B) and `extended.xml` (4,393 B); values above read from the files themselves.
- Other defaults from `0x1422f7220`: record `+0` 8000.0 (squared `+4`), `+8` 2000.0 (`+0xc`), `+0x10` 200.0 (`+0x14`), `+0x18` 800.0 (`+0x1c`), `+0x20` 0.7, `+0x24` 1.0, `+0x28` 16.0. Constructor also `+0xb4 = 0`, `+0xbc = 100`, `+0xc0 = 1.0`, `+0xc4 = 0`.

### 8.2 Selector `0x1424b60c0` (458 bytes; only caller `0x1424bccc0` at `0x1424bcd26`)

Inputs: `rcx` = MODEL scene node; `xmm1` = biased screen area (`NDC rectangle area * LODBias`); `xmm2` = squared distance camera to sphere centre;
`r9b` = 1 when the sphere reaches the camera plane (`radius > |view z|`). Output `eax` = level 0..4 or 5 (not drawn). Reads (bytes):
`0x1424b60d3 48 8B 05 2E 12 E3 04` (`[0x1472e7308]`), `0x1424b60de 48 8B 3D CB 10 E3 04` (`[0x1472e71b0]`), `0x1424b60f5 48 8B 0D 14 11 E3 04`
(`[0x1472e7210]`), `0x1424b6100 0F B6 A8 05 17 00 00` (`ebp = byte [modelManager+0x1705]`, least level; ctor zeroes word `0x1704` at `0x142594e91`,
`66 C7 86 04 17 00 00 00 00`, and no writer was found).

1. **Picture size and not-drawn threshold.** Calls `[0x1472e7210].vt+0xD0(&w, &h)` (`0x1424b6120 FF 90 D0 00 00 00`, outputs at `rsp+0x90`, `rsp+0x98`),
   `quarter = float(h * w) * 0.25` (`0x1424b6126`/`0x1424b612d` `imul`, `vmulss xmm0,xmm0,[0x1463239d4]` = 0.25 at `0x1424b613e`).
   If `[node+0x38] == 0` (mesh not on a spline) and `settings+0xf4 > quarter * area`: return **5** (`0x1424b614a 4C 39 73 38`, `0x1424b614e 75 12`,
   `0x1424b6150 C5 FA 10 87 F4 00 00 00`, `0x1424b6158 C5 F8 2F C1`, `0x1424b615c 0F 87 FF 00 00 00` -> `0x1424b6261 B8 05 00 00 00`).
   So drawn iff `0.25 * W * H * ndcRectArea * LODBias >= 25.0` (spline meshes skip this test). This early return skips the forced/floor/`r9b` rules.
   `[node+0x10] == 0` or `[config+0x150] == 0` also returns 5 (`0x1424b6169`, `0x1424b6179`).
2. **LODAreas table.** `M = [config+0x150]`; `idx = (word[M] >> 3) & 7` (`0x1424b617f 0F B7 01`, `0x1424b6182 66 C1 E8 03`, `0x1424b6186 83 E0 07`);
   if `idx < 5` (`0x1424b6189 83 F8 05`) `r9 = [M + idx*8 + 8]` (`0x1424b61b5 4C 8B 4C C1 08`, the coarsest level record), else `r9 = 0` and the loop
   does nothing. The five floats at `r9+0..+0x10` are the level record's `LODAreas` (global copied at load, then overridden by the RDM's own +0x1c list;
   see 01-CONTAINER point 10 and §3.3).
3. **Loop i = 0..4** (`edx`), `bias = settings+0xfc` (`0x1424b61db C5 FA 10 8F FC 00 00 00`):
   - i = 0: area threshold `xmm3 = +inf` (`0x1424b61c7` from `0x146324748`), distance threshold base `xmm0 = bias * 0` = 0.
   - i >= 1: `xmm0 = bias * table[0x220][i-1]` (`0x1424b61ff 49 8B 82 20 02 00 00`, `0x1424b6209 C5 F2 59 44 88 FC`);
     `xmm3 = LODAreas[min(i-1,4)]` (`0x1424b621c C4 C1 7A 10 1C 89`). Note `LODAreas[4]` is never read by this loop (i-1 = 0..3).
   - Accept candidate i iff **`area < xmm3`** (`0x1424b6222 C5 F8 2F DE`, `0x1424b622a 76 0F jbe` skips; equality fails) **and**
     **`dist^2 > (xmm0 * bias) = bias^2 * LODMinDistancesSq[i-1]`** (`0x1424b6226 C5 FA 59 D1`, `0x1424b622c C5 F8 2F FA`, `0x1424b6230 77 06 ja`);
     if the distance test fails and a level was already chosen (`r8d != 5`, `0x1424b6232`), the previous (finer) level stays. i = 0 is accepted
     unconditionally (`r8d == 5` falls through to `0x1424b6238 44 8B C2`). **Last (highest) i that passes wins; ties go to the finer level.**
4. **Post rules** (after the loop): `eax = settings+0xb8` (`0x1424b6242 8B 87 B8 00 00 00`); if `r9b == 1` set `r8d = 0` (`0x1424b6248 40 80 FE 01`,
   `0x1424b624c 45 0F 44 C6`); if `eax >= 0` set `r8d = eax` (`0x1424b6250 85 C0`, `0x1424b6252 44 0F 49 C0 cmovns`; forced beats `r9b`);
   then `result = max(ebp, r8d)` (`0x1424b6256 8B C5`, `0x1424b625b 41 0F 42 C0 cmovb`). Normally `+0xb8 = -1` and `+0x1705 = 0`.
   With `r9 = 0` (idx >= 5) the loop leaves 5, and only the `r9b`/forced/floor rules can turn it into 0..4.

### 8.3 Inputs: sphere, view/projection, area and distance (both call sites)

**Path B, drawn anew:** `0x1424b4700` calls `0x1424bc960` at `0x1424b4744`; that calls `0x1424bccc0` at `0x1424bcc57` (`E8 64 00 00 00`), which calls
the selector. `0x1424bc960`:
- Spline mesh (`[node+0x38] != 0`): climbs to the parent config whose slot +8 returns 9, gets box middle/half through `0x1424ae200`; radius =
  length of half (no scale); else `0x1424c1ce0([node+0x10], &mid, &half, 1)` (`0x1424bca76 E8 65 52 00 00`: one-figure box for a crowd places MODEL,
  mesh box otherwise), half multiplied by node scales `+0x78/+0x7c/+0x80` (`0x1424bcaba C5 F2 59 4F 78`), radius `sqrt(half.x^2+half.y^2+half.z^2)`
  (`0x1424bcb0e..`). Centre is node place `+0x60..+0x68` (three floats).
- View record: `Vlist = [0x1472e7218]` (`0x1424bc980 48 8B 15 91 A8 E2 04`); index `[Vlist+0x20]`, array `[Vlist+0x40]..[Vlist+0x48]`, stride
  `0x13E0` (5088) (`0x1424bc996..9f6`); camera position `V+8/+0xc/+0x10`, view matrix columns at `V+0xd0..+0x108`, near/limit `V+0xb0`,
  projection matrix `V+0x190`.
- View-space centre (`0x1424bcb37..0x1424bcbce`): `Xv = p.x*[V+0xD0] + p.y*[V+0xE0] + p.z*[V+0xF0] + [V+0x100]`;
  `Yv = p.x*[V+0xD4] + p.y*[V+0xE4] + p.z*[V+0xF4] + [V+0x104]`;
  `Zv = |p.x*[V+0xD8] + p.y*[V+0xE8] + p.z*[V+0xF8] + [V+0x108]|` (`vandps` abs mask `0x1424bcb89` with `[0x146327710]`).
- Rectangle: `0x14242e2a0(rect, V+0x190, V+0xb0, &(Xv,Yv,Zv), radius)` (`0x1424bcbf6 E8 A5 16 F7 FF`). Early full screen if `r^2 > x^2+z^2` or
  `r^2 > y^2+z^2` (`0x14242e315`, `0x14242e32f` -> `0x14242e723..0x14242e737` writes -1, +1, -1, +1); otherwise cone/rectangle in NDC, clipped
  only at the near plane (`V+0xb0`); NDC `[-1,1]^2`, whole screen = 4.
- Area and distance (`0x1424bcc05..0x1424bcc57`): `area = (rect.a - rect.b) * (rect.c - rect.d) * [settings+0xfc]`
  (`0x1424bcc44 C5 DA 59 C3`, `0x1424bcc48 C5 FA 59 8B FC 00 00 00`); `dist^2 = (cam - world_place)^2` (three `vsubss`/`vmulss`/`vaddss`);
  `r9b = (radius > |Zv|)` (`0x1424bcc40 C5 78 2F D6`, `0x1424bcc50 41 0F 97 C1 seta`). All in 32-bit float.

**Path A, static mesh table:** `0x1425d7990` -> `0x142597ee0`. Table rows 0x18 bytes at `[modelManager+0x16a0]`, count `[+0x1698]`; arrays
+0x15c0/+0x15d8/+0x15f0 = world middle x/y/z, +0x1608 = radius, +0x1680 = active-row bit array, filled by `0x1425976f0` (mesh own place `+0x60` and
half box diagonal x scales, or for a spline the kind-9 box). Each frame it transforms the centre with the same view fields (`0x142598137..1e5`),
calls `0x14242e2a0` at `0x1425981f1` (`E8 AA 60 E9 FF`), multiplies the NDC area by `LODBias` at `0x142598219` (`C4 C1 7A 59 E3`),
`dist^2 = |camera - world place|^2` (`0x142598225..0x14259824d`), `r9b = radius > |Zv|` (`0x142598288..0x142598290 41 0F 97 C1`), and calls
`0x1424bccc0` at `0x142598298` (`E8 23 4A F2 FF`).

**Per-mesh cache (no hysteresis in the selector itself; `shared/fixes/rendering-and-materials.md` "no hysteresis" is true for `0x1424b60c0`, not
for the skip in front of it).** In `0x142597ee0` the call is skipped while `lo_area < area < hi_area` and `lo_d < dist^2 < hi_d` (open intervals:
`0x142598251 73 2E jae call`, `0x14259825f 73 20`, `0x142598271 73 0E`, `0x14259827f 72 23 jb skip`); bounds are arrays `+0x1620`, `+0x1638`,
`+0x1650`, `+0x1668`, written by `0x1424bccc0` at `0x1424bd1e3..0x1424bd211` (`+0x1620 = xmm9`, `+0x1638 = xmm8`, `+0x1650 = xmm6`, `+0x1668 = xmm7`).
For a drawn level the area interval is the bin `[LODAreas[v], LODAreas[v-1]]` with the lower bound raised to `max(LODAreas[v], 4*25/(W*H))`
(`0x1424bd017`/`0x1424bd068`/`0x1424bd0d7` `vmaxss xmm9,xmm11,xmm9`; `xmm11 = 4/(W*H)*settings+0xf4`, `0x1424bcea6..0x1424bcec2` with `0x1422b5430`
returning `W*H`); the distance interval is the raw `LODMinDistancesSq` bin `[table[i-1], table[i]]`. For "not drawn" (level 5) the bounds are
area `[0, minArea]`, distance `[0, inf]` (`0x1424bd0e0..0x1424bd0f1`). Equality re-asks. When the selected level differs from the displayed level
and the selected level's existence bit is set (`[M+2]` bit r1, `0x1424bd151..0x1424bd15e`), all four bounds are set to -1 (`0x1424bd160` from
`0x14632489c`) to force a re-ask.
- **Observation (PROVEN code, INFERRED consequence):** the cached distance bounds store the raw squared table (unbiased), while the selector compares
  `dist^2 > bias^2 * table`. With shipped `LODBias != 1` the biased thresholds lie inside a raw bin (e.g. bias 0.18: 0.81, 3.24, 7.29 inside raw bin
  (0, 25)), so a cached mesh could keep its level while the distance crosses a biased threshold inside one raw bin unless another path resets the
  cache (0x1424bd290 / 0x142598340 touch the table; not fully traced). UNKNOWN whether this is intended; the viewer recomputes each frame.

### 8.4 What the wrapper `0x1424bccc0` does with the result (fallback, bits, notifications)

Only caller of the selector. Bytes: `0x1424bcd26 E8 95 93 FF FF`; returns void, updates node state.
- If wanted == 5 (`0x1424bcd31 3C 05`): chosen = 5, no level-record search.
- If `M` or `byte [M+3] != 0` (coarsest initial level still loading): chosen = 5 (`0x1424bcd5b 45 38 68 03`, `0x1424bcd5f 0F 85 A1 00 00 00` -> `0x1424bce06 BF 05 00 00 00`).
- Clamps wanted into `[word[M] & 7, (word[M] >> 3) & 7]` = `[finest, coarsest]` existing level (`0x1424bcd65 41 0F B6 10`, `0x1424bcd69 80 E2 07`,
  `0x1424bcd79 41 0F B6 00`, `0x1424bcd7d C0 E8 03`, `0x1424bcd80 24 07`, `0x1424bcd8d 45 0F 43 CA`); if >= 5 -> chosen = 5 (`0x1424bcd91 41 80 F9 05`).
- Else walks **upward (coarser)** to `(word>>3)&7` for the first level record `[M + level*8 + 8]` that is non-null, has loaded bit 31 of `[rec+0x94]`
  (`0x1424bcdad 8B 82 94 00 00 00`, `0x1424bcdb3 C1 E8 1F`) and RDM data `[rec+0x18] != 0` (`0x1424bcdba 4C 39 6A 18`); none -> chosen = 5.
- If selected (`r12b`) != displayed level `ebx = (node+0x54 >> 28) & 7` and `node+0x50 & 0x100000` is set (`0x1424bce2f 44 3B E3`,
  `0x1424bce34 41 F7 47 50 00 00 10 00`; bit 20 is set by the draw test `0x1424b4110` at `0x1424b45c8 89 4B 50`, which stores `t6 | 0x100000` into `[node+0x50]`):
  call `0x1424b6290(node, displayed, chosen_loaded, wanted)` at `0x1424bce4c E8 3F 94 FF FF`, then write chosen_loaded into bits 28..30:
  `0x1424bce51 8B CE`, `0x1424bce53 C1 E1 1C` (`chosen << 28`), `0x1424bce56 41 33 4F 54`, `0x1424bce5a 81 E1 00 00 00 70`, `0x1424bce60 41 31 4F 54`.
  `0x1424b6290` updates the draw-list group (`0x142597e20`: clears old valid bit, takes a new one, orders entry) and scans downward to request the
  next finer existing level through `0x142599e50` (`0x1424b6428`), bounded by `manager+0x1705` and the model word's bits 6-11
  (`0x1424b62fc` reads `+0x1705`; 01-CONTAINER point 7: bits 6-8 = first, bits 9-11 = last/coarsest requested level).
- Range cache update at `0x1424bd177..0x1424bd211` (index `node+0x50 & 0xfffff`, bit in `manager+0x1680`).

### 8.5 Model data selected, and what is NOT part of this choice

- **Model mesh data `M = [config+0x150]`:** `word[M]` bits 0-2 = finest existing level, bits 3-5 = coarsest existing level (also selects the level
  record whose `LODAreas` the selector reads); bits 6-8 / 9-11 = loader request range (01-CONTAINER point 7); `byte[M+2]` bits 0..4 = which LOD files
  exist (`0x142599ea1` checks it before loading; `0x1424bd151`); `byte[M+3]` != 0 = coarsest still loading (`0x1424bcd5b`; cleared at `0x14259850b`
  when the completed level equals `(word>>9)&7`). Level records: `[M + level*8 + 8]`, 0x98 bytes each: `+0x00..+0x13` five LODAreas floats
  (`0x1426231c0` copies `settings+0x208[0..4]` at `0x1426231e0..1f6`, then overwrites first n from RDM's own +0x1c list), `+0x18` RDM pointer,
  `+0x70..` box, `+0x94` bit 31 loaded. Drawn level comes from `node+0x54` bits 28..30; draw lists (0x142627de0/0x142628720) keep a 0x40-byte slot
  per level. `0x1424b60c0`/`0x1424bccc0` read no distance-cluster or terrain-cluster data; the `ClusterStartDistance`/`ClusterViewDistance`
  fields belong to the separate distance-cluster system (`0x1423513b0`/`0x14252fd30`), and `LODDistances` is not read here (above).
- **Object fields:** `node+0x10` config, `+0x38` spline, `+0x50` bits 0..19 mesh-table slot, bit 20 enables level change (`0x1424b45c8`),
  `+0x54` bits 28..30 displayed level, `+0x60..+0x68` place, `+0x78/+0x7c/+0x80` scale. Manager table `[0x1472e7308]`: `+0x15c0/+0x15d8/+0x15f0`,
  `+0x1608`, `+0x1620/+0x1638/+0x1650/+0x1668`, `+0x1680`, `+0x1698`, `+0x16a0`, `+0x1705` (floor, default 0).
- **Distance/area fades outside the selector (PROVEN, 0x1423506b0):** whole-object visibility fade uses `ObjectViewDistance` (+0xd4): gone if
  `d^2 > settings+0xd4` (`0x1423509c4`), alpha fades from `0.8 * settings+0xd4` to `settings+0xd4` (`constant 0x146323be0 = 0.8`, `0x1423509d3..a04`);
  too-small fade compares pixel size `t = size / (sqrt(d^2) * 0.393626571) * 540` against `settings+0xf0` (`MinimumObjectSizeInPixels`): gone if
  `settings+0xf0 > t`, fades between `settings+0xf0` and `1.25 * settings+0xf0` (`0x142350a29..a69`, constants `0x146323a78 = 0.393626571`,
  `0x146324588 = 540`, `0x146323d40 = 1.25`). Second per-part test `0x142326ea0` uses the same `+0xf0` and `540/0.393626571` with no fade.
  **None of these multiplies `FadeDistanceMultiplier` (+0xf8).**

> **[Job 221, added 2026-12-30 below `0x1478ed000`]** §8.3-8.5 re-read and confirmed for selector/wrapper conditions, `byte[M+3]` gate/clear, `+0x94` bit31 + `+0x18` ready test, level record fields (+0x98 B), `b[M+2]` existence bits, `node+0x54` bits 28..30 displayed, `node+0x50` bits 0..19 / bit 20, and `+0xd58/+0xd5c/+0xdac/+0x1705` roles; failure clear `0x14259a498` added. Writer of `+0x1705` and protected setters of model word bits / `byte[M+3]` stay UNKNOWN. See `docs/shared/fixes/animation-and-feedback.md`, "Job 221" Anno 117 piece.

### 8.6 Viewer status and what is needed for the same choice

Already present (read in `rust/`): `simpler::Rules::level` (`rust/app/src/simpler.rs`: `area = area(...) * bias`, `fits = areas[i] > area &&
far > distances[i] * bias`, highest fitting i -> `who.from(i+1)`) matches the selector algebra with `distances` in metres and strict comparisons;
`LeastArea::is_seen` (`rust/files/src/least_area_117.rs`, reads exe `0x1422f7253` 25.0 and `0x1424b613e` -> `0x1463239d4` 0.25) implements
`area*bias*dots*0.25 >= 25`; `rust/files/src/quality/mod.rs` parses `lodbias`, `lodareas`, `lodmindistances` (raw metres), `loddistances`,
`fadedistancemultiplier` from `default/extended.xml`; `Meshes::read/still` resets to global `rules.areas` each level then applies `rdm::own_areas`
of the last (coarsest) loaded level; `stills.rs`, `figure.rs`, `models_117.rs` use these for what stands still, people/crowds and model hiding.

Gaps to match the installed engine exactly:
1. **`simpler::area` is an approximation** (`4 r^2 proj[0] proj[5] * sqrt((x^2+z^2-r^2)(y^2+z^2-r^2)) / (z^2-r^2)^2` with `Inf` only when
   `r > |z|`). It omits `0x14242e2a0`'s full-screen cases `r^2 > x^2+z^2` or `r^2 > y^2+z^2` (off-axis sphere spanning the screen gives
   `sqrt` of a negative product = NaN in the viewer: comparisons fail -> finest level, and `LeastArea::is_seen(NaN)` hides the model) and its
   near-plane clip with `V+0xb0` and full projection matrix `V+0x190`. Implement the sphere-rectangle of `0x14242e2a0` (NDC area, whole screen 4).
2. **Spline exception:** engine skips the area-not-drawn test when `node+0x38 != 0`; viewer `Models::looked_at` applies `LeastArea` to every ball (the viewer needs the spline flag of the part to skip it).
3. **Post rules:** settings+0xb8 forced level (renderer+0x35c) and manager+0x1705 floor are not applied; default -1/0 makes them invisible in
   normal play. `r9b` (radius > |z|) forces level 0 explicitly in engine (viewer's Inf area reaches finest only through threshold failure).
4. **Fallback / not drawn:** engine clamps wanted to `[finest,coarsest]`, searches only upward for a loaded level with RDM data, and draws
   nothing (5) if none is loaded, while the coarsest flag `M+3` is set, or if the wanted level is 5; viewer loads all shipped levels eagerly and
   `Meshes::from` searches coarser then falls back to finest instead of returning nothing; no level 5.
5. **Per-level areas:** viewer already uses the coarsest loaded level's RDM override like engine's coarsest level record (`(word>>3)&7`); keep
   this (do not take the finest level's own list).
6. **Cache:** viewer need not copy the open-interval cache (it recomputes each frame); copying it would inherit the raw-distance-bin vs
   `bias^2` observation of 8.3.
7. **FadeDistanceMultiplier / LODDistances:** no consumer found in installed 117 exe through the global; nothing to implement for mesh LOD
   choice. The XML fields may stay parsed for settings display.

**Checked against the program (2026-12-27), gap by gap.** No gap below changes a picture today:
- 1 is none. `simpler::area` multiplies `(x^2 + room)(y^2 + room)` with `room = z^2 - r^2`, and returns before that when `room <= 0`: no root of a negative number,
  no NaN. Against the tangent rectangle of `0x14242e2a0`, worked out from its short form for 200,000 balls before the eye with a plain projection: largest relative
  difference 3.2e-13. When the ball reaches the plane of the eye, both take the finest level. The clip at the near plane runs only then (`arg5 > z`), too.
- 2: no `.cfg` lays a mesh along a spline (`rust/files/src/sides.rs`), so the exception has nothing to work on here.
- 3 and 7: nothing to build, as said there. 4: all levels are loaded before the first picture, so "none is loaded" does not come up.
- Asked again 2026-12-27, 14:46 (main chat), now against the exe's own function (`anno_research 117 run 0x14242e2a0`), 660 balls: 300 before the eye differ by at most
  1.1e-4 (32 bits there, 64 here; a ball of 0.1 m, 280 m away); 300 that cross the plane of the eye cover 3,314 or more (4 is all), none is NaN, none falls below the 25 dots;
  60 around the eye give 4. Ours says "all of it" for the last two kinds, so they are drawn, and with the finest mesh, as `r9b` does (`0x1424b624c`).
- 2 again: `node+0x38` is only filled for what is laid along a line of the map; `0x1424b59e0` makes every mesh without one. 3 again: `+0xb8` is written by a command
  (`0x1422c0f1f`), from the renderer's own `+0x35c` (`0x1422b8dd1`, only when it is 0 or more) and as -1 (`0x1422b9877`); `+0x1705` has four readers and no writer.
- 4 is the same rule: the wanted level is cut to the finest and coarsest there are, then the next coarser one (`0x1424bcd65` to `0x1424bcdc5`), as `Meshes::from` does. It never falls
  back to the finest unless that is the only one. Both rules stand as tests in `simpler.rs`.
- "The app always shows full detail" (the queue's words for job 125) is no longer so: what stands still and people both take their level by this rule.

### 8.7 Residual UNKNOWNs (below the protected line `0x1478ed000` not inspected)

- Writer of `modelManager+0x1705` (least level): no writer found (`global 0x1472e7308 0x1705` lists 4 readers only; ctor zeroes word `+0x1704`).
- Which command/event at `0x1422c0ee1` sets renderer `+0x35c` (forced LOD level) and its user-facing trigger; UNKNOWN.
- Consumer of `FadeDistanceMultiplier` (`settings+0xf8`) and `LODDistances` (`settings+0x100..+0x110`): NOT FOUND via `[0x1472e71b0]`
  (0 hits); possibly read through a settings copy passed as argument or protected code; UNKNOWN.
- Protected code `>= 0x1478ed000` that sets the model word bits 0-2 / 3-5, byte `M+3`, existence bits `M+2`, LOD file names
  (`0x14ae67bc0`, `0x14ae68680`, `0x14aff67e0`, etc.): UNKNOWN here (see MODEL-RESOLVER §8.6).
- Whether `[0x1472e7210]` slot +0xD0 returns the backbuffer/viewport or a fixed display size: PROVEN only that both `0x1424b60c0` and
  `0x1422b5430` use its two dwords as picture width and height (product = pixels). Use the current output size in the viewer.
- Exact 32-bit float rounding at boundary equalities in `0x14242e2a0`; consequence of the raw-distance-bin cache when `LODBias != 1` (INFERRED above).

## Who casts a shadow, and with which holes (Claude, 2026-12-27, PROVEN)

- **Sun, by the number of the material.** 0x1424b5cb0 gives bit 0x8000 ("Model Shadow": starter 0x1422ae720, `mov edx,8000h` at 0x1422ae726), also to what one sees
  through, for 8, 11, 12, 18, 20, 22, 23, 24, 25, 27 and 28 to 32. None: 0 to 7, 9, 10, 13 to 17, 19, 26. Grass (21) only when byte [[0x1472E7308]+0xDA4]
  is not 0 (0x1424B5E6D); the constructor clears it (0x142594B2C) and no code that sets it was found.
- **The file.** `RenderPropertyFlags` without bit 7: nothing in it casts (0x1424ADDF4 to 0x1424ADE02), and nothing in the files below it: each hands its bits on
  ANDed with its own (0x14232c9c6 to 0x14232c9e4).
- **Lamps go another way.** 0x142485740 leaves out files without that bit (0x142485789) and takes parts of the kind MODEL only (0x1424857ec) and those of files
  (0x1424859a7): no cloth, no DECAL. It does not ask the number of the material. 0x1424812b0 draws with the tenth step of the effect (0x142481365, 0x14248148D),
  `ModelLocalShadow` (model_footer.fxh:492). So water, plates, streets, icons and grass stop a lamp's light. Without that step: model_frame_cycle, the cut-outs, cloth.
- **Holes.** Sun (psShadow, model_footer.fxh:247 to 267): the alpha of the diffuse texture alone against MATERIAL_ALPHA_REF, for every effect with a texture; trees and plants
  against their own `cShadowAlphaRef` (0.3 if the file says none; model_common.fxm:620). Lamps (:425 to 448): always MATERIAL_ALPHA_REF. Cloth: 0.1 (cloth.fx psClothShadow).
- *Viewer:* `rust/files/src/casters.rs` follows 0x1424b5cb0 itself for every number; `Caster` in `rust/render/src/scene.rs`. `--still casts`: the old way.
- UNKNOWN: whether cloth asks the bit of its file.
