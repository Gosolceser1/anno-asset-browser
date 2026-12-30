# Anno 1800: optimization map (what makes the engine fast)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. The list](#1-the-list)
- [2. Read in the exe for this file](#2-read-in-the-exe-for-this-file)
- [3. What to build, by expected gain](#3-what-to-build-by-expected-gain)
- [4. The list against the exe](#4-the-list-against-the-exe)
- [5. What the developers wrote themselves (2026-12-25)](#5-what-the-developers-wrote-themselves-2026-12-25)
- [6. Far and small things: what we lack (2026-12-26)](#6-far-and-small-things-what-we-lack-2026-12-26)
- [A draw whose pipeline is not there yet is left out (PROVEN 2026-12-27)](#a-draw-whose-pipeline-is-not-there-yet-is-left-out-proven-2026-12-27)
- [LOD selector and quality tier: CEngineSettings consumed by models and props (job 30, PROVEN, 2026-12-27)](#lod-selector-and-quality-tier-cenginesettings-consumed-by-models-and-props-job-30-proven-2026-12-27)
- [Who casts a shadow, and with which holes (Claude, 2026-12-27, PROVEN)](#who-casts-a-shadow-and-with-which-holes-claude-2026-12-27-proven)
<!-- contents: end -->

Anno 1800 only. The numbered list of every system in `tools/Anno1800.exe` that makes data load, stay in memory or draw fast,
what our Rust program does in its place, and what to build first. Details of most systems are in
`docs/anno1800/engine/data-loading-speed.md` ("the notes" below); this file is the list, the check against the exe and the
comparison. Made 2026-12-25. No timing was measured in the game.

**How far each entry is proven.** PROVEN = read in the disassembly of the exe or in a shipped shader for this file. NOTES =
decoded earlier. 19 addresses of the notes were tried in the exe: 10 single instructions are the ones the notes describe, and 9
functions start where they say, so the notes are of this build. A number in this file is evidence, not something to type into
code: read it at its address or from the named file.

## 1. The list

### Loading

| No. | System | Where, and its limit | Proof | Our Rust program today |
| --- | --- | --- | --- | --- |
| 1 | One ready index of all files | `maindata/file.db`; deleted files refused at 0x140077148 | NOTES, instruction checked | reads the directory of every archive (1.5 s) |
| 2 | Small configs stand in the index itself | entry flag 4 | NOTES | read from the archives |
| 3 | Archives mapped whole into memory | NOTES, "Loading" | NOTES | opens the archive again for each group of reads |
| 4 | Own reading place for each read | NOTES, "Loading" | NOTES | own handle for each group |
| 5 | Archives without compression, in path order | no entry is packed | NOTES | reads in disk order on all cores |
| 6 | Loading in three stages | read thread, jobs, main thread; pump 0x141f77dd0 | NOTES, instruction checked | reads and unpacks on all cores |
| 7 | Limits for each kind of data | 3 taken over in a call (0x141e377b6), 5 finer textures under way | PROVEN (3), rest NOTES | none; all before the first picture |
| 8 | Loads can be cancelled | 0x141f781d0 | NOTES | not needed |
| 9 | Textures small first, finer later | files `_0`, `_1`, `_2`; 0x141ec1891; the switch and the steps: "How a texture and a mesh begin" below | PROVEN 2026-12-27 | reads the full size at once |
| 10 | Textures copied by a worker | up to 300 MiB (0x141d5acab) | NOTES, instruction checked | uploads on one thread |
| 11 | Config and baked companion together | `.cfg` with `.bfg` | NOTES | reads what it needs of both |
| 12 | Configs of buildings loaded ahead | `PreloadConfigs` | NOTES | none |
| 13 | Shaders and pipelines | shipped `.fxo`, `pso_cache.xml`; jobs (0x141d51b61) | NOTES, instruction checked | own few programs, built at start |

**How a texture and a mesh begin (PROVEN 2026-12-27, in the installed exe of Anno 1800).** Textures begin small, meshes do not.
> **[Job 221A, added 2026-12-30: confirmed 2026-12-30]** quality <2 test `0x141ec0f7b`, coarse from `_2` down, chosen level direct, `<5` upgrades `0x141deceb1`, budget `0x141decee8`, mesh all levels one loop finest-first `0x141e7f039`, flags `|0x60`. Exact refinement: coarse level is max-existing in `[chosen..2]`, not necessarily `_2`; flag 1 iff that level is coarser than chosen. See `docs/shared/fixes/animation-and-feedback.md`, "Job 221A".

- The switch: the start settings begin with 3 at +0xC8 (0x1400dcf12). `DisableTMMU` (bool, settings +0x35, default false) takes bit 1
  away (0x1400e2eb2, 0x1400e2eb8). `CopySettings` copies the block to render engine +8 (0x141c403c0), so it stands at
  `[0x1462d7748]+0xD0`. Bit 1 becomes the byte +0x50 of the texture manager (0x141ebb104 to 0x141ebb116); bit 0 is asked at 0x141ec1877.
  Both are on as shipped.
- Which textures: those with bit 0 and without bit 1 of the texture's +0x9C (0x141ec0f6c to 0x141ec0f72). The default description
  (0x141ebc9f0) sets bit 0 and clears bits 1 to 3 (0x141ebca33, 0x141ebca35). A path that begins with `data/ui/` loses bit 0
  (0x141ebd461 to 0x141ebd4b6, 0x141ebd4ef). A setter of bit 1: NOT FOUND.
- Only with the setting for textures at 0 or 1 (`[0x1462bc5e8]+0x180` below 2, 0x141ec0f7b); else the chosen file is read at once
  (0x141ec1750).
- The steps: one. First the coarsest file there is, from `_2` down (0x141ec1891), then the file of the chosen level itself, not the
  ones between: fewer than 5 under way (0x141deceb1) and only inside the memory budget (0x141dece80).
- Meshes: 0x141e7ee70 asks for all levels in one loop, from the finest that is allowed to the coarsest, finest first and all with the
  same priority (0x141e7ef80 to 0x141e7f09e, the request 0x141e7f039). There is no round with the coarsest alone, as Anno 117 has it.
- For us: a quick first look of Anno 1800 may have small textures (`_2`, else `_1`) on the full mesh, then the chosen textures in one
  step. A coarse mesh first is not this game's way. Written 2026-12-27 (`coarser::Small`, `app/src/model/coarse_first.rs`), not built or tested yet.

### Memory

| No. | System | Where, and its limit | Proof | Our Rust program today |
| --- | --- | --- | --- | --- |
| 14 | One object for each path | configs, meshes 0x141e7da50 | NOTES | DONE for meshes, materials and textures of one model |
| 15 | At most 500 new or removed objects in a call | 0x141e56adc | PROVEN (limit) | not needed for one object |
| 16 | Meshes go to the card as shipped, the copy is dropped | 0x141ed45d0; mostly 24 bytes a corner | NOTES | 32 or 64 bytes a corner, each placement written out again |
| 17 | Pools for small objects | NOTES, "Resources in memory" | NOTES | not needed |
| 18 | Scratch memory emptied in one step | 2 MiB blocks, 0x141c412f0 | NOTES | own allocations each picture |
| 19 | Upload rings that stay mapped | 0x141d69f15 | NOTES, instruction checked | buffers are given new data |
| 20 | Animations with few keys | shipped files | NOTES | same files |

### Drawing

| No. | System | Where, and its limit | Proof | Our Rust program today |
| --- | --- | --- | --- | --- |
| 21 | Tree of map cells (octree) | NOTES, "Frame and shipped files" | NOTES | none; one object |
| 22 | Far objects joined in each cell | decision 0x141d136d0 | PROVEN (the two distances) | not needed for one object |
| 23 | Five mesh levels by distance | props 0x141e50380, models 0x141cc1f90 | PROVEN | CLOSE: `rust/app/src/stills.rs`, off with `--still simpler` |
| 24 | Parts too small | 0x141cbf770 | PROVEN | CLOSE: `rust/app/src/tiny.rs`, off with `--still small`, see 2.2 |
| 25 | Draw lists made by jobs | preparation 50 models a job, at most 12 (0x141d9421b, 0x141d94227) | PROVEN (limits) | one thread |
| 26 | Draws sorted by material | 0x141f1dff0, 0x141f1e100 | PROVEN (order, tests) | order of the file; values set by name for each block |
| 27 | Equal parts as copies in one buffer | 0x141f1e100, 0x141f2a730; 16 bytes a copy | PROVEN, 2.3 | used for people of one figure and rubble only |
| 28 | Constants compared before they are sent | 0x141d5f4f0 | NOTES | textures compared; values not |
| 29 | Depth first, then only what is equal | pass 0x0b | NOTES | DONE for the model: `rust/render/src/renderer.rs`, off with `--still undepth` |
| 30 | Passes left out when there is nothing to do | 0x141c423d0 | NOTES | some passes are left out |
| 31 | Passes recorded by jobs | contexts made by 0x141c37c30 | NOTES | one thread |
| 32 | Number of sun shadow parts by the view | 0x141ea5510 | NOTES | DONE after this rule |
| 33 | Shadow parts sorted out on the card | `model_culler.fx` | PROVEN | each part draws all blocks again |
| 34 | Props tested on the card, shadows of all parts at once | `prop_visibility.fx`, 0x141f07920 | NOTES | drawn like any other part |
| 35 | Lamps in cells of the view, weak ones left out | 0x141e45020, 0x141e48f40 | NOTES | not there yet |
| 36 | Bones by jobs, only for what is seen | 0x141d94110, 0x141cab300, 0x141cab980 | PROVEN: jobs = count / 50 + 1, at most 12; as many bones as the present mesh level has (+0xc8, 0xa0 per level). NOTES: that only seen objects enter the list | all bones each picture |
| 37 | Cloth: one cost limit | 0x141d865a5 | NOTES | see `rust/cloth` |
| 38 | People step every 100 ms, mixed in between | 0x140d55c80 | NOTES | see `rust/crowd` |
| 39 | Waves about 30 times a second | 0x141ec5410 | NOTES | no water yet |
| 40 | Buffers rebuilt only when the picture size changes | 0x141eafe20, 0x141ebbe70 | NOTES | same |
| 41 | Quality settings that steer all this | settings at [0x1462bc5e8] | NOTES | read, not used by the renderer |

41 systems.

## 2. Read in the exe for this file

### 2.1 Mesh level (23)

**There are two of these functions (corrected 2026-12-25): 0x141e50380 is for PROPS only, 0x141cc1f90 for models.** Both compare
with the same limits.

Props: 0x141e50380, settings at [0x1462bc5e8]. Input: the squared distance (PROVEN: caller 0x141da7036 adds up three squares before it). It compares it with five rising limits from settings +0xd4 and takes the first that is larger; beyond the last it gives 5. +0x80 is the least level, +0x84 forces one when it is not negative.
With the first flag off, 5 becomes 4 (so the simplest mesh stays). With the flag on, +0x9c is the end of the view: beyond it 5, and
before it a fade that begins [0x14550df94] earlier. The size on the screen (xmm3) does not choose the level, but with the flag on a prop
smaller than settings +0xb8 gets 5 as well (0x141e5047b to 0x141e5048c; corrected 2026-12-26, this file said "the size plays no part").

- The flag is NOT bit 0 of +0x21 of the object's record (object +0x30), 0x141d82e3f and 0x141da7020. With that bit set the prop
  never vanishes by distance. The record is the prop file, the bit is its tag `AlwaysVisible` (PROVEN: reader 0x141f05280, 0x141f05464 to
  0x141f05484). 559 of 3,405 shipped `.prp` files have it on, mostly parts of quays.
- The same reader puts `Indestructible`, `ForceHighResShadow`, `ForceZPrePass` and `EnableReflection` into bits 1 to 4.
- Before the call the distance is multiplied by settings +0xbc (`PropFadeDistanceMultiplier`, 20 to 120); not for record +0x1c = 2 or 3, nor
  for bit 0x10 of object +0x78 (this one only in 0x141d82d40). For record +0x18 = 7 it is multiplied by [0x14550de54] instead.
- **What these are (PROVEN 2026-12-26).** Record +0x18 is the `Type` of the .prp, its place among the names at 0x1451f17f0 (0x141f052f8); 7 is
  `Decal Detail`. Record +0x1c is NOT the type but a kind by the path of the .prp: the first of the words at 0x1451f17c0 that the path has (grass,
  bushes, trees, rocks, quay, water; 6 = none; 0x141f06470). So 2 and 3 are **trees and rocks**, not Grass and Pebble as older notes say. Kind 4,
  quay, counts as endlessly large (0x141d82e28). Object +0x78 is `Flags` of the PROP entry in the .cfg, with bit 8 added (0x141cbc900).
- **Props on a building (PROVEN 2026-12-26):** 0x141cbcdb7 gives each prop of a PROPCONTAINER the squared distance of the object (+0x68), and
  0x141cbd250 calls 0x141d82d40 for each. So they count as farther than their building: at the highest ViewDistance (LOD distances 30 to 600,
  factor 20) they change their mesh at 6.7 to 45 m and are gone beyond 134 m, unless `AlwaysVisible` is set. Shipped: 52,253 PROP entries, of which
  47,361 are multiplied, 1,311 are trees, 647 rocks, 2,804 have the flag 16 and 129 name a .prp that is not there.
  Viewer: `rust/files/src/prop_distance_1800.rs`, off with `--still props`.

Models: 0x141cc1f90, called first in 0x141cbf770 (2.2), once for the whole `.cfg` object (PROVEN):

- Squared distance of the object (+0x68) against the five limits from settings +0xd4; least level +0x80, forced level +0x84, as above.
- That distance is the one by which people grow: 0x141ca6478 multiplies the same +0x68 by the factor of the camera (settings +0x6f8); the
  level takes +0x68 as it is. That value already holds the factor once: 0x141d14772 multiplies it in just before it is stored (0x141d14780). PROVEN 2026-12-26: the store is
  that +0x68, for it writes to +0x18 of the part that begins at object +0x50 (0x141ca61d0 gets this part and takes 0x50 off again,
  0x141ca64df). In the viewer: `rust/app/src/simpler.rs` (people, 2026-12-26).
- **Which mesh when a file lacks the chosen level (PROVEN 2026-12-26):** 0x141cabbd0 goes from the chosen level to finer ones until one
  is there (0x141cabc20 to 0x141cabc34; flag of a level: mesh +8 + level). Then it keeps between the finest level that the file has (mesh +0x350)
  and the coarsest (+0x351), both worked out at 0x141ed3880; so when nothing finer is there, the finest that is there is taken (403 of
  6,798 names in `maindata` begin at level 1 or later). Level 5 = the mesh is not drawn (0x141cab278).
- **Which material each part of a level has: `MaterialLODInfos` of a MODEL (PROVEN 2026-12-26).** A part of a level is what the mesh file calls
  the number of the material of a group (0x141ed4e60 puts the pair mesh, group under it, 0x141ed4f9f); it is NOT yet the material.
  The loader copies that number from the file as it is, by no name (record reader 0x144286700: 0x144286ac2 `8B 45 E8`, 0x144286ac5 `42 89 44 31 08`; PROVEN 2026-12-27).
  - Reader 0x141c99d40 (called by that of MODEL, 0x141cb04b0; name at 0x1451ea228): one row of bytes for each level goes to model +0x60..+0x68
    (0x141cf7570, `Indices` by 0x141c9be40). An empty row takes the list of the first one (0x141c99e97 to 0x141c99ea7).
  - Number of parts at the level (object +0x5c, bits 1 to 3): 0x141cab770 (slot +0x10 of 0x1451ee600), the length of the row (0x141cab795),
    without a table the number of materials (+0x48..+0x50). Material of a part: 0x141cab640, the byte `row[part]` (0x141cab68c), without a
    table the part's own number (0x141cab693), then the list at +0x48 (0x141cab6a5). The row is not checked against its length here. The
    draw entry 0x141f1e100 leaves out a part that the mesh does not have (0x141f1e19a).
  - Viewer: `rust/files/src/level_materials.rs`.
  - Counted over all `.cfg` (2026-12-26), levels of meshes that stand still: 25,563 have the materials of the finest, 378 others of the finest,
    9 one that only simpler meshes have, 76 have a part without a material.
- **Which files the levels are, and what stands in for one that is not shipped:**
  [ANNO1800-FILE-TYPE-ENGINE-MAP.md](../resources/ANNO1800-FILE-TYPE-ENGINE-MAP.md), "Which files are the levels of a mesh".
- **What hangs on an object (a rider, a held file) has no distance of its own (PROVEN 2026-12-26):** 0x141ca6577 to 0x141ca6590 copies
  +0x68, +0x6c and the fade +0x71 from the holder to each object in its list (+0xc8).
- End of the view at +0x9c with the same fade (0x141cc2060). **An object with bit 0x2000000 or 0x200000 (test 0x141cc1faa on +0x38 of its draw
  values) is excused from this fade.** The first bit comes from `RenderPropertyFlags` (2.2). A file in a file gets 0x200000 (2.2), the decal of a
  model too (below); no other writer of it was found. CORRECTED 2026-12-26 (this file said "it never vanishes by distance"): from the last of
  `LODDistances` on it has level 5 too (0x141cc2028, 0x141cc20c9), and that number is `ObjectViewDistance` in all ten shipped levels; and before all this
  the whole object is asked, which knows no flag (next but one).
- Then its models are left out when +0x6c is below settings +0xb8 (0x141cc20ce). +0x6c is the size of the whole object on the screen (PROVEN, 0x141d147c4
  to 0x141d147da: size x [0x14550ded8] / (distance x [0x14550d68c])), so no part that would pass the test of 2.2 is lost by it.
- **A whole object from far away (PROVEN 2026-12-26).** 0x141d12e10 and 0x141d131e0 ask 0x141d14520 for every object before it is drawn:
  - d = squared distance to its middle x (1 + up to a tenth, below) - squared half diagonal. In that ball it is 0 and nothing more is asked (0x141d14599).
  - d above +0x9c (`ObjectViewDistance` squared): the object is not drawn at all (0x141d14724). Above [0x14550d7c8] (0.8) of it: alpha = [0x14550de68]
    (255) x (d - end) / (0.8 end - end), cut to a whole number (0x141d14730 to 0x141d14763). At the best level it fades from 537 m on and is gone at 600.
    This is before d gets the factor of the camera (0x141d14772); 0x141cc1f90 above asks with it.
  - The smaller of this and what was there goes to object +0x71 (0x141d13105); the smaller of that and the alpha of its colour into the draw values of all
    its parts (0x141ca6236 to 0x141ca6257). What this alpha does in the picture: 2.2, "What fades".
  - No flag of the file is read. It starts below 255 only for objects that a "cluster" stands in for (0x141d136d0, `ClusterStartDistance`), if bit 0x40
    of object +0x70 is off (0x141d130af). Clusters: [data-loading-speed.md](../data-loading-speed.md); the viewer shows one object and has none.
  - Bit 0x40 (PROVEN 2026-12-26): 0x141cd3160 collects the objects of a cell for its cluster. One whose low-poly data (its file +0x150) has a bit of
    0x18 at +0x98 (0x141cd3224), or bit 0x20 and no mesh and a middle edge over [0x14550dc2c] (6 m, 0x141cd3272), goes into the list +0xb0 instead,
    and 0x141cd2b50 gives it the bit (0x141cd2c17): it is drawn on beside the cluster and no longer asked for its distance (0x141d130c9 to 0x141d130ce),
    until level 5 at the same distance. An object without that data is in neither (0x141cd3218) and is gone when the cluster stands in.
  - Only cells of the smallest size, 16 m (0x141d13732), have a cluster, and only for their first two lists (0x141d12f00). It is drawn up to
    `ClusterViewDistance`, 675 at the best level. So a small building is seen 75 m farther than a large one; in the viewer both end at 600.
- The level goes into the lowest three bits of object +0x44; 5 = not drawn.
- A third copy of the rule, 0x141cced50, serves DECALS (its list goes to the decal renderer [0x1462bc6e0]). It goes by distance, size and alpha of the WHOLE
  object (+0x68, +0x6c, +0x71: 0x141c9db12 to 0x141c9db61). The decal of a model gets bit 0x200000 when it is made (0x141c9cb63), so it has no fade
  here; with level 5, so from the last of `LODDistances` on or below the least size +0xb8, it is not drawn (0x141ccee84).
- **Shadows use the same level as the picture (PROVEN):** a model has one level (object +0x5c, bits 1 to 3), and the key of the copies takes
  it from there for every pass (0x141cab718). NOT PRESENT here: the coarser shadow level of Anno 117.
- **Map-coloured plants and a scene of several objects (job 19, PROVEN, installed exe, 2026-12-26):** neither
  the model level `0x141cc1f90` nor the prop level `0x141e50380` reads a material or tint flag; both choose by
  squared distance alone (`0x141cc1f90` compares the root object's `+0x68` with +0xD4 limits, +0x80 least/+0x84
  forced, +0x9C end and +0xB8 min size). So an Anno 1800 plant coloured by an island map gets the same simpler mesh;
  the tint is only the shader/map input (`prop_plant.fx`). The viewer skipped tinted materials because its `cut`
  cannot carry the per-corner map tint yet (`rust/app/src/model.rs has_simpler` early return; `tints()` only fills
  the finest corners) — a viewer gap, not an engine exception. For a scene: every placed object is its own kind-0xB
  node and gets its own `+0x68` in the visibility-tree update `0x141c5f980` (calls `0x141ca67e0` for the box and
  `0x141d14520` at `0x141c5fa44`), and `0x141cc1f90` walks from a part up its parents to that kind-0xB node and reads
  its `+0x68`; therefore each object of a scene chooses its level by its own distance, not one level for the scene.
- **Distance used by unit scales (both games, job 20, PROVEN, installed exe, 2026-12-26):** Anno 1800
  `0x141d14520` (called per placed object by `0x141c5f980` at `0x141c5fa44` with the box from `0x141ca67e0` and the
  bias `[config+0xB0]*[obj+0x94]`) hashes the truncated x and z of the box centre (`0x141d145a6..0x141d146d0`),
  takes its low 16 bits / 65535 = r in [0,1], and multiplies the squared distance to the box centre by
  `1 + 0.1*r` (`0x141d146d9..0x141d146f1`, constants 0x14550dfd0=65535, 0x14550d580=0.1), then subtracts the squared
  half-diagonal and clamps at 0 (`0x141d146f5..0x141d146f9`), then multiplies by view factor `[view+0x6F8]`
  (`0x141d14772`) and writes it to `[object+0x68]` (`0x141d14780`). So the place-on-island lengthening is 0-10%
  per box position and is already part of `+0x68` (the value both unit scales and model LOD use). For a walking
  person the object is updated each tick with its current box, so its distance is measured at its current box
  centre, not where it started; a held object or rider gets `+0x68/+0x6c` and the fade byte from its holder at
  `0x141ca6577..0x141ca6590`.

### 2.2 Parts too small (24)

0x141cbf770 goes through the parts of an object. On the screen = size x scale (+0x1c) x [0x14550ded8] / (distance x [0x14550d68c]);
below settings +0xb8 the part is left out, and it fades up to [0x14550d8c8] = 1.3 times that (0x141cbf93b to 0x141cbf98b). The picture
size is not in it.

What fades (PROVEN 2026-12-26, exe and shipped shader sources). With on = size on the screen and least = settings +0xb8: share =
(on - least) / (least x 1.3 - least), held to 0..1, times 255, cut to a whole number (0x141cbf954 to 0x141cbf96f). The smaller of it and the alpha
that is there goes into the top byte of the colour +0x24 of the draw values (0x141cbf973 to 0x141cbf98b), which is put back after the part
(0x141cbf9da). So it is the same alpha as that of a COLOR_TRANSFORM. The shaders use it so:

- Shadow of a model: `GetObjectColor(..).a` (model_footer.fxh:102) not 1 gives holes by `DitheredClip` (model_footer.fxh:190 to 199).
- Picture of a model: MIXED by this alpha (CORRECTED 2026-12-27; it said here that the alpha is not read and the part stays whole: wrong). PROVEN: 0x141caa610 packs the
  colour into instance +0x9c, four bits each (0x141cab20b). 0x141cab7b0 gets instance +0x48 (its +0x48 is the flags at +0x90, 0x141caa8de) and tests that alpha: only 0xF000 of
  0xF000 (0x141cab849 to 0x141cab857) stays in the solid passes; less gives pass bit 8, with bit 0x1000 of the object 0x28 (0x141cab88b to 0x141cab8a8): "Transparent Models". The
  shader multiplies by it: model_common.fxh:634 (`Alpha * ObjectColor.a`) and :645 (colour too); it is n / 15 (model_base.fxh:98), without gamma (functions.fxh:113).
  `sbModelAlpha` (model_common.fxh:686): ONE, INV_SRC_ALPHA, depth LESS_EQUAL and depth IS written. So everything below 15/15 (an alpha byte under 240) is see-through in 14 steps.
  Its shadow bit stays (0x141cab8e8), with the holes above.
- `model_cutout.fx`:187 dithers by twice (alpha - 0.5). The shaders of cloth and props were not followed here.
- **A cut-out is no visible surface.** `model_cutout.fx` and `model_volume_cutout.fx` mark where the ground is open (psCutOut, stencil). When it
  fades, the ground comes back in the pattern, at twice the speed: alpha = 2 x (alpha - 0.5). DATA (all graphics .cfg that name a "cutout", 5,221 files,
  590 cut-outs, longest edge, without the size in the .cfg): 509 are smaller than 5 m, the smallest 0.3 m. With the best level (6 pixels) one of
  0.5 m starts to fade at about 88 m and is gone at 114 m. In the viewer: CLOSE since 2026-12-26, off with `--still holes`: the piece of
  ground that belongs into each hole as a block of its own, drawn in the pattern (`holes.rs`, `tiny.rs`, `cutouts.rs`).

For the viewer: such a part of the usual shader needs holes in its shadow only; its picture is right as it is.

**Every part is asked, also one that moves (PROVEN 2026-12-27).** The loop over the parts (0x141cbf8d0 to 0x141cbf9e5) looks at the size alone; no sequence,
skeleton or joint is asked. A part of kind 0xA (the sequences) ends the loop. And of a whole object that is refused by its distance (2.1) nothing is asked at
all: 0x141d130fc leaves it off the list of what is seen, so its moving parts are gone with it. Viewer: the second since 2026-12-27
(`Shown::is_gone`); the first for what stands still only, for what moves OPEN.

**What grows with the distance counts as large as it is drawn (PROVEN 2026-12-27).** 0x141ca61d0 copies the draw values of the object (to [rsp+40h]),
multiplies the scale in the copy by the size of `unit_scales.xml` (0x141ca64c1 to 0x141ca64cb) and hands that copy to 0x141cbf770 (0x141ca6500), which
multiplies each part by it (+0x1c, 0x141cbf872). Viewer: `Tiny::grown`.

**It holds for people too (PROVEN, 2026-12-25).** A person is a placed object of its own:

- 0x140ed7710 orders the model (0x140ed7936 -> 0x141c587d0); 0x141e5d7f0 makes the object through 0x141e570d0 and 0x141e571b0.
- Case 0xB there takes it from the pool at +0x3708, whose maker 0x141f13770 builds the class with table 0x1451eeb28.
  A `.cfg` file has kind 0xB: its table 0x1451ee598 holds both the reader 0x141cc5e30 and the function that returns 0xB.
- 0x141ca61d0 draws the object and calls 0x141cbf770 at 0x141ca6500. The test takes the distance of that object (+0x68), so each
  person is tested alone, part by part. No exception for people was found.

**The model file can switch the test off (PROVEN).** The tag `RenderPropertyFlags` (reader 0x141cc5e30, `.cfg` +0x38, mask 0xF430E80)
goes into the object at +0xb0 (0x141ca3f70). With bit 0x2000000 the parts are never too small (0x141cbf7b3). 641 of
7,927 shipped `.cfg` files have it, mostly canals and ornaments. Below `units/` there are 7: three dead explorers, two riot groups, the
football and one fish. The files of ordinary people do not have it.

**Where the size of a part comes from (PROVEN).** Not from the file: the `.cfg` reader fills the list at +0x98 with 0x7f7fffff (never too
small). The function around 0x141cc71c0 then asks each part for its size (its function +0x60) and stores it; the largest goes to
+0xb0. With bit 0x2000000 all parts keep 0x7f7fffff. It is a full edge length, not a radius (earlier wording here):

| Class (table, function) | Size, each x factor |
| --- | --- |
| MODEL (0x1451ee458, 0x141cb1690) | largest edge of the mesh box (mesh = part +0xd0; min +0x354, max +0x360) x part +0x15c |
| FILE (kind 1, 0x141ca1be0) | that of the nested file |
| CLOTH (0x1451efdf0, 0x14f9168d0) | middle one of the three edges; box at (+0xe8) +0x94 to +0xa8 |
| PROPCONTAINER, INFERRED name (0x1451ede10, 0x141cbef60) | largest over its loaded children of 2 x largest half size |
| PARTICLE (0x1451ee3e8, 0x141cb6e90) | 2 x (largest of `Extents` (.rdp record +0x20) + `MaxScale` (+0x10) x [0x14550d8e8] x [0x14550d700]); infinite until loaded |
| DECAL (0x1451ef298, 0x141ca0180) | 2 x largest of Extents (+0xa0, +0xa4, +0xa8), at least [0x14550dbec] |
| LIGHT (0x1451ee738, 0x141ca3af0) | 2 x (+0x70) |
| COLLISION, INFERRED name (0x1451ef510), and table 0x1451f0258, no name found (0x141c906a0) | infinite |

- **A particle part that is too small is not drawn (PROVEN 2026-12-26).** Kind 5 (0x140401930) is made by case 0x141e57507 (0xE0 bytes, constructor
  0x141cb3a60, table 0x1451edea0). Its function +0x58 is 0x141cb49d0, which puts it on the list of what is drawn (0x141cb4d80). 0x141cbf770 calls it at
  0x141cbf9d7 and skips that for small parts. Tags of the record: reader 0x141edac80 (`MaxScale` 0x141edaf22, `Extents` 0x141edafdd). The alpha of the
  fade goes to the particles (0x141cb59d0). Viewer: `rust/files/src/effect_size.rs`, `Smoke::thins`, off with `--still effects`; not for effects on
  joints or people.
- Part +0x15c is 1 (0x141cafe0a); it becomes 2 only for the first MODEL of the file (0x141cc6be0 finds it, 0x141cb172a writes it).
  **Which one is the first (PROVEN, 2026-12-25):** the part list of ONE file (+0x80) is made group by group in the order of the names at
  0x1451ef7a8 (Files, Models, Clothes, PropContainers, Particles, Billboards, Decals, Lights, Collisions, Sequences; 0x141c97a0d), and
  inside a group in the order of the file. 0x141cc6be0 looks for the first of kind 2 (edx at 0x141cb171c). So it is the first `Config` in
  `Models`; props and decals never count. A nested file has its own first. If the mesh of the first is not loaded, that part is infinite
  (0x141cb16b0 leaves before the factor) and NO other part gets the 2.
- Mesh box: that of the finest level that is loaded, once all five are ready or absent (0x141ed3850, level +0xb0 and +0xbc). It comes from
  boundsMin and boundsMax of the `.rdm`. No sphere and no bones. A mesh, cloth or particle that is not loaded counts as infinite.
- Factor (0x141c9ba60): product over the part's transformations. ORIENTATION (kind 0x17): size of Scale +0x3c. DAMAGE (0x12): larger of
  StartScale +0x24, EndScale +0x28. DISTANCESCALE (0x1a): larger of ScaleStart +0x20, ScaleEnd +0x24. Others 1. One with conditions
  (count +0x18) counts at least 1.
- A part that is null or of another base class keeps 0x7f7fffff and does not count for +0xb0; all others count, not only models.

**A file in a file (PROVEN 2026-12-26).** A FILE that stands in an object has the class with table 0x1451ee900 (kind 1). The outer file asks its size as that
of any part (table above: the largest in it). Then its function +0x58, 0x141ca0d00, draws it:

- It runs its own transformations over the draw values (0x141ca0d50 to 0x141ca0d6d, function +0xD0 of each). ORIENTATION (0x141cb2c30) multiplies the scale
  at +0x1c by its `Scale` (0x141cb2e92, 0x141cb2e97). One that says no: the file is not drawn.
- With `AdaptTerrainHeight` (.cfg +0x94) the height of the ground is added (0x141ca0dca to 0x141ca0e11).
- Of the draw flags only those of the mask at .cfg +0x90 stay (the flags of the file inside and what goes with them, 0x141ca1670), and 0x2000000; 0x208000
  is added (0x141ca0e16 to 0x141ca0e34). So the bit 0x2000000 of the OUTER file holds for all files in it. And a file in a file does
  not fade a second time in 0x141cc1f90, for 0x200000 excuses it (2.1): it has the alpha of the outer one.
- Then it calls the inner file's +0x58 (0x141ca0e5d), and that is 0x141cbf770 again (table 0x1451edbe8). So each part of a nested file is asked by itself: its own size x
  the scale of all that is around it, at the distance of the whole object (it climbs to kind 0xB, 0x141cbf7f3 to 0x141cbf821). The same as in Anno 117.
- Viewer: the same, `rust/app/src/tiny.rs` (`size`), which was written so before it was proven.

**Each mesh level has a skeleton of its own (PROVEN 2026-12-27).** 0x141cabbd0 (0x141cad72b, 0x141cab314 call it) picks the level and writes it into bits 1 to 3 of
+0x5C. When it changed and the level has joints (level x 160 + 0x68, records of 24 bytes), 0x1423980a0 makes a new animation from the joints of that level
(level x 160 + 0x38; call at 0x141cabd35), 0x14239b620 hands the running clips over and 0x142398240 gives the old one back. 0x141cab980 reserves as many bones as the
level has (+0xC8), and 0x141cac500 fills them: 0x142399ea0 from the clips, then 0x14239b0d0 times the starting poses of the level (+0x98). So joints find their tracks
by name in each level anew, and its corners stand on its own starting poses. Anno 117 does the same: 0x142529a20 for each level (`ANNO117-OPTIMIZATION-MAP.md`).

DATA 2026-12-27, all shipped `_lod1` to `_lod4` with joints against their finest mesh (a joint counts when a corner is on it; "same" is within 0.001):

| | Anno 1800 | Anno 117 |
| --- | --- | --- |
| levels with joints | 1,500 | 1,185 |
| same joints, same starting poses | 1,218 | 1,072 |
| the same, but a helper above them has another name (`Dummy_LOD1`, `dummy01`) | 66 | 30 |
| another starting pose, the helper with another name or not | 168 | 83 |
| hang on others, or a corner is on a joint that the finest lacks | 48 | 0 |

Counted a second time the same day, with the archives of 1800 in the order of their numbers; the first count had them in the order of their text (`data10` before `data2`) and so
set some meshes against an older copy. It said 1.24 m for `cargo_carriage_06`: wrong, all its levels are the same. The largest differences in Anno 1800: `man_of_war_destruct` 1.78 m
(portraits up to 3.03); in Anno 117 `ship_01` of Egypt 1.51 m, and `weapon_02` of the Roman ships 118 (the unit of that file was not looked at).

**People are small, so this rule meets them early (DATA 2026-12-27).** They are not 1.8 m high: `production_generic_worker_01.cfg` (asset 1000127, a worker of
`heavy_04`) has a box of 0.73 x 0.64 x 0.60 m (`Extent` x 2). By the rule above, doubled as the first MODEL of its file, that is 10.0 px at 200 m and under the least of
12 from 167 m on, without what `unit_scales.xml` adds. So a worker that is gone at 200 m is right. INFERRED until the numbers of our own rule were printed: that the
box of the mesh is that of the file.

**Props in a PROPCONTAINER are asked twice (PROVEN 2026-12-26).** First the container as one part (table above; endless with a prop that says
`AlwaysVisible`, 0x141cbf014). Then each prop alone:

- 0x141cbce30 to 0x141cbceca write its size on the screen to prop +0x24: 540 x the longest edge of its box x the scale of the CONTAINER (draw values +0x1c,
  0x141cbce49) / (distance of the object x 0.3936). The scale of the PROP entry itself is not in it, nor `PropFadeDistanceMultiplier`.
- 0x141d82d40 hands it to 0x141e50380 (2.1): too small = not drawn, without a fade. Not with `AlwaysVisible`, and one of the kind quay counts as endless
  (0x141d82e28). DATA: 559 of 3,405 `.prp` say `AlwaysVisible`, among them all 472 with `quay` in their path.
- Viewer: `Farther::larger` in `rust/files/src/prop_distance_1800.rs`, off with `--still props`.

### 2.3 Drawing (26)

0x141f1dff0 finds the list of the pass (bits at +4 of a list, view number at +8), then goes through a sorted tree and calls one
function for each entry; it remembers the last effect. This answers "the function that draws the sorted models" in the notes. 0x141f1e100
is one entry: it binds the effect (0x141d95460; not ready = left out, 0x141f1e1be), then the two buffers, and draws.

**How equal parts become copies (PROVEN, 2026-12-25).** The lists are built anew for every picture, unlike in Anno 117.

- 0x141e0a2e0 goes through the visible objects of a view. Object interface at +0x48 (table 0x1451ee600): +0x18 pass mask of the object, +0x10
  number of parts at its level, +0x20 pass mask of a part, +8 (0x141cab640) its key.
- 0x141e22280 puts the key into a sorted tree and the object into the key's list (+0x40). Order of comparison:
  1. +2, 16 bits: model +0x10, only for pass kinds 2 and 3, else 0;
  2. +0, 16 bits: number of the part (material group);
  3. +4, 32 bits: shader variant (material +0x70 -> +0x28, slot +0x20);
  4. +8: the material (model list +0x48, through the table of the level, model +0x60);
  5. +0x10: the mesh (object +0xb0 if it has its own, else model +0xd0);
  6. +0x18: the mesh level.
- So every use of the same mesh with the same material is joined, also from different files. Anno 117 joins only the same model.
- Drawing: 0x141f2a730 draws the whole list at once, 16 bytes a copy: 12 bytes from object +0x9c, then the first matrix = (object +0x50 & 0xFFFFF)
  + offset of the part. 0x141f2a910 is the other way, at most 0x118 copies a draw. 0x141ed3e70 gives the draw.
- One mesh, many places, the end of the way (PROVEN, 2026-12-26): a copy is 16 bytes, object +0x9c to +0xa7 and the number of its first matrix
  (0x141f2a798 to 0x141f2a80d); the first matrix of the part is in the material group's record of the level (24 bytes each, 0x141f2a7de to 0x141f2a7f1).
  A list larger than what is left of the buffer is not drawn at all here (0x141f2a77f). The first copy goes to the shader as one number (+0x11b0,
  0x141f2a828 to 0x141f2a8c9). 0x141ed3e70 takes the group's first index and number of indices (12 bytes each, list +0x60) and draws them for all
  copies with one call (slot +0xb0, 0x141ed3f30).
- Unlike Anno 117 the lists are made anew for each picture and join equal meshes from different files. What our program has for copies and what is
  missing is the same for both games: `ANNO117-OPTIMIZATION-MAP.md`, 3.4, "Ours".

### 2.4 Sun shadows (33)

**The map is drawn anew for every picture (PROVEN, 2026-12-25).** Its memory stays, its content does not:

- The shadow pass group has vtable 0x1451fbbd8. Slot +0x18 (0x141dad3f0), called at 0x141c414d4, switches on the group of each
  part in the manager's list (+0x548 to +0x550) and sets the part counter +0x160 to 0. It has no test for "nothing changed".
- Slot +0x28 (0x141dad640) opens the one map (shadow manager +0x220) for each part: clear flags 6 for part 0
  (0x141dad6f2), 0 for the later parts (0x141dad7a0).
- 0x141db32d3 tests the flags with 6 and calls command list slot +0x80 = 0x141d3ae50, which passes `flags >> 1 & 3` (depth
  and stencil) to `ClearDepthStencilView` (0x141d3ae90).
- The runner 0x141c423d0 skips only groups that are off and steps whose renderer is not ready.
- The map is made at 0x141ea0755 and freed at 0x141ea0818.

**What goes into a part (PROVEN, `model_culler.fx`, csModelCull, shipped source):** an object whose depth range, made longer by
(1 + 1.2 x height of its lower edge above the ground) / how steeply the light falls, meets that of the part, and whose ball in the light's
picture meets the part. The depth in the light is clamped before, so it leaves nothing out. No least size and no map of cells: these are
of Anno 117 only. People are models like the others. The mesh level is that of the picture (0x141cab718).
Here: `rust/render/src/sun_sort.rs`, for both games; the picture is the same with and without it (heavy_06, 0.04 % of the pixels, single specks).

`model_culler.fx`: each object is tested on the card against each part, first the distance range, then a ball in the light's box.
What passes is added to the copies of its mesh with the number of the part in the two highest bits, so one draw holds the objects of
all parts. PROVEN in the exe (2026-12-27): 0x141ed5290 leaves unless the section is the last one in use (compare at 0x141ed5327), sorts once
(0x141ed6e90), sets one view of the whole map (0x141c8b740, 0x141c8b860) and goes once through the list (0x141ed53c0 to 0x141ed53da). The vertex shader
moves each copy into the place of its part, and `discard` keeps it there (model_footer.fxh:104-140, :167; the remark at :17 says that this is much faster than clip
distances). `ENABLE_MODEL_SHADOW_GPU_CULLING` is always given (0x141cb039b). Props do the same (0x141f07920). Cut-outs (0x141ed55c0), cloth
(0x141c826d0) and physics (0x141ee2ea0) have no such test: they are drawn for each part.
NOT PRESENT in this shader, unlike Anno 117: a least size, the map of 32 x 32 cells, places of a crowd.

**In the viewer:** which objects go into which part is as in the game. Each part is still drawn on its own, with its own viewport (`SunParts::draw`):
the same picture, more draws. OPEN: one draw for all parts, which both games do; build it once with the numbers of each game kept apart.
Expect little of it: the card leaves out here too what a part does not need (`sun_sort.comp`), so the triangles stay the same, and what goes are a few calls for each part. Not measured.

**Which files throw none (counted 2026-12-27):** 201 of the 7,927 shipped `.cfg` lack bit 7 (0x80) of `RenderPropertyFlags`: fish, markers, icons of the interface. None of them has a cloth and two have props,
so whether cloth asks for the bit, which is UNKNOWN, changes no shipped file.

## 3. What to build, by expected gain

INFERRED from reading `rust/app` and `rust/render`; no building of this game was counted or timed for this file.

1. **Copies and order (26, 27)**: each mesh stored once, equal ones as copies, sorted by program and material. Same picture.
2. **Sort out what each pass cannot see (33 and a view test)**, for the view and for each shadow part. Same picture.
3. **Keep shadows of what stands still.** Our own remedy: the game clears its sun shadow map and draws it anew for
   every picture (2.4).
4. **Mesh levels (23)**, with this game's distances from `anno_files::quality`.
5. **Parts too small (24)**: visible from far away. The user decided on 2026-12-25: "Yes, like the game" (2.2). For people
   the renderer helper asked again, as walking people could be gone in the opening view: they stay drawn until the user answers.
6. **Bones only for what is seen (36)**, and the large corners only for skinned parts.
7. **The ready index (1, 2)** instead of 1.5 s of reading directories, and **mapped archives (3)**.
8. **Packed corners (16)** and **textures small first (9)**: less memory, a sooner first picture.

## 4. The list against the exe

The two factories have 40 cases for managers (0x141c3dd70, `cmp eax, 0x27`) and 26 for renderers (0x141c3e920, `cmp eax, 0x19`):
PROVEN, counted by their limits.

- Managers with a known name and an entry above: command 31, texture 7 9 10, shader 13, constants 28, light 35, model 14 23 24, prop 34,
  cloth 37, config 11 12 15, the pool "LowPolyDataPoolCS" 22.
- Known name, nothing found that saves work: collision, undiscovered area, underwater, scene, session, material, post effects,
  particles. The notes read the particle manager only at its start.
- The other ids have no known name in `ANNO1800-ENGINE-MAP.md`, section 3 (UNKNOWN). The notes went through all 40 and 26 in
  their frame functions, so a limit that works in each frame would have been seen there, but not one deeper inside.
- Renderers with an entry: models, props, cloth, shadows. The notes name jobs for decals, physics, particles and border lines too (25).

Not explained yet: who sets bit 0x200000 on a model (2.1); the longer manager functions for terrain and vegetation; the entries marked NOTES were not read again.

## 5. What the developers wrote themselves (2026-12-25)

Their own notes in the shipped files of Anno 1800, in our words. Only the shared parts of the shaders (60 `.fxh`) are shipped as source;
of the shaders themselves there is only the built form. Complete lists, made by a program, in `reports/developer-notes/`:
`anno1800-shaders.tsv` (2,782 comments: file, line, kind, note, code beside it, function; 491 of them are AMD's own) and
`anno1800-exe-texts.tsv` (18,292 texts of the exe with address and the functions that use them, from `names/`). `anno1800-scripts.tsv` has the
139 comments of the 31 Lua files: camera flights and times of day, nothing on speed but the two benchmark files below. A note proves what its writer thought, not that it is faster on our cards: measure first.

| Place | What it says | Here (looked up in `rust/render`, nothing measured) |
| --- | --- | --- |
| `include/model_common.fxh:672`, `terrain.fxh:1988`, `prop_terrain_object.fxh:840` | First all depth, then the colours only where the depth is EQUAL: each dot is shaded once, which saves very much | Colours are drawn with LESS (`renderer.rs:631`), depth and normals before that only for the corner shade. Look whether that depth can serve the colours too |
| `include/model_footer.fxh:17` | Parts of the sun's map are cut with `discard` in the pixel shader, much faster than clip distances on NVIDIA and AMD | `depth.vert` and `depth_skinned.vert` write four clip distances for every corner |
| `include/functions_prop.fxh:5` | Small props are sorted into the shadow parts on the card | Every caster goes into every part |
| `include/functions_lighting_base.fxh:101` | Switches for corner shade, shadow and lamps must be fixed when the shader is built | `versions.rs` builds versions |
| `include/functions_pbr.fxh:194`, `terrain.fxh:1554` | The simple shader leaves out the dear parts of the light | One large `scene.frag` |
| `include/functions_damage.fxh:507` | If shadows are too slow: no noise at the edge of a hole in the shadow | The same can be left out in `depth.frag` |
| `include/functions_shadow.fxh:242` | Their own open point: read the four part borders at once | Look at how ours are sent |
| `include/functions_water.fxh:148` | Light patterns under water use the small waves only | Not checked |
| `include/prop_terrain_object.fxh:848` | No stencil together with `discard`: very dear on Intel HD cards | Not checked |
| `include/functions.fxh:34` | Fixed powers as multiplications | Look through our `pow` calls |

Texts in the exe (function = the one that uses the text; only 0x141df5940 was read in the code, the others are INFERRED from the text):

| Text at | Function | What it says or does |
| --- | --- | --- |
| 0x1452025c0, 0x1452025a0, 0x145202558 | 0x141df5940 | Makers' tool: makes a config smaller (equal props joined, nested configs put into the parent) and saves it |
| 0x1451f7240, 0x1451f7470, 0x1451f71f8 | 0x141d6a830, 0x141d397e0, 0x141d5bbb0 and others | A list for the card is too small: processor side, short-lived, lasting |
| 0x1451f8b00, 0x1451f91c8 | 0x141d60500, 0x141d66ee0 | The same for changing and fixed resources |
| 0x1452012e0 | 0x141dd6890 | A saved session has no coarse height map: it is made at loading, slowly |
| 0x1451f6960 | 0x141d1fea0 | The help for several graphics cards is off |
| 0x1451fede0, 0x1451feea0 | 0x141d98260, 0x141d985a0 | Particles: the buffer for single draws is full, a larger one is made; if that is not enough either: an error |
| 0x1451f7b58, 0x14520cd80, 0x14520ca20 | 0x141d454a0, 0x141eb3340, 0x141eb5670 | Pages: memory of the card, of each kind, and the meshes that take most |
| 0x14520c170 | 0x141eb23b0, 0x141eb27f0 | Page: triangles, corners and draws of each group |
| 0x14520ce10, 0x14520ce58 | 0x141eb3db0 | Page: time of a picture and the time spent waiting for the card |
| 0x14520c5c8, 0x14520bfc0, 0x14520bf90 | 0x141eb11b0 | Benchmark: writes picture, frame and present time of every picture, and the mean of each flight |

**The benchmark** is started by two shipped scripts. `data/script/benchmark/benchmark.lua` flies three camera ways, near, middle and far
(sequences 12, 13, 14), three times each, between `render.benchmarkSequenceStarted` and `benchmarkSequenceStopped`; two more ways are switched off
there. `bench.lua` is the older one: ways 0 to 9 with a mark at the start and end of each. A leftover: both stop one entry before
the end of their list, as `#playlist <= nextSequence` is asked before the start, so the last flight never runs (read, not run).

## 6. Far and small things: what we lack (2026-12-26)

What the game does with what is far away or small, and what `rust/` has. Looked up in our code by name on 2026-12-26; nothing was measured.

| Things | What the game does | Proof | Here |
| --- | --- | --- | --- |
| Parts of an object, people too | gone below the least size, with a fade | PROVEN, 2.2 | CLOSE since 2026-12-26: `rust/files/src/least_size.rs`, `rust/app/src/tiny.rs`, off with `--still small`; the fade and the size of nested files are missing, people are not asked, films and shows keep everything |
| A whole object | fades from 0.8 of the squared `ObjectViewDistance` on and is gone beyond it; a model is mixed by that alpha, in four bits (2.2, corrected 2026-12-27), its shadow has holes | PROVEN, 2.1 | there since 2026-12-26: `rust/files/src/whole_object_1800.rs`, `tiny.rs`, off with `--still whole`; the clusters, which show small buildings 75 m farther, are missing |
| Meshes of people | one level for the object, by the distance alone; nothing beyond the last one | PROVEN, 2.1 | there: `simpler.rs`; beyond the last one they keep the simplest mesh |
| Meshes of everything else | the same rule | PROVEN, 2.1 | there for what stands still: `stills.rs`, off with `--still simpler` |
| Shadows | each object is tested against each part of the map | 2.4 | `rust/render/src/sun_sort.rs` |
| Particles | no tags for it in the exe, unlike Anno 117; another way was not searched | NOT PRESENT (the tags) | nothing to build |
| Lamps | far or weak ones get darker, then they are left out | PROVEN, below | there: `lamp_afar.rs`, used by `lamplight.rs` |
| Cloth | above one cost limit every one goes down a level (0x141d865a5 to 0x141d865d4) | PROVEN | there: `rust/app/src/cloth/woven.rs` |

**Lamps (PROVEN, 0x141e48f40).** v = reach (+0xc) x F x fourth root of red + green + blue, divided by the larger of [0x14550d580] and
(distance - [0x14550dd38]). The brightness is multiplied by (v - [0x14550d4bc]) / [0x14550d578], held between 0 and [0x14550d868]; at 0
the lamp is not entered (0x141e45c79 to 0x141e45c93). F = [0x1462bc808] +0x6f4 (0x141e45bb3): tan(angle x [0x14550d700]) / tan([0x14550d678]) (0x141c7b882 to 0x141c7b8e6), the root of `Eye::factor`
in `unit_scale.rs`. The numbers differ from those of Anno 117, and there is no brake as there.

**Which archives there are, and which one has a file (PROVEN 2026-12-27).** The game does not look into the folder, sorts nothing and knows no patches: `maindata/file.db` tells all.
- The start 0x1400e0db0 loads `maindata/file.db` (name 0x1450551f8, taken at 0x1400e0e10; reader 0x14007d2a0, called at 0x1400e0e29). Without it the start ends (0x1400e0e6a).
- The list `ArchiveFiles` (name 0x145050550, taken at 0x1400839e2) goes into the vector +0x50 in the order of the file: 0x1400839c0, called at 0x14007decd (`E8 EE 5A 00 00`), asks for the entries one
  after the other, 0x28 bytes each (0x140083af0 to 0x140083b06: `4D 8B 06 4C 03 C3 48 8B CE E8 82 0E 00 00 48 83 C3 28 48 83 EF 01 75 E8`). No comparison, no sort.
- Then each archive is opened in that order (0x14007e402 to 0x14007e437, number r14 from 0 up, handle stored at 0x14007e42d).
- Of each file the index has one record, and its first number is that of the archive (`ArchiveFileIndex`, 0x14009f37a). A read takes it (0x14007f914 `4C 63 26`, movsxd r12, [rsi]) and goes to that
  archive (0x14007f948). So nothing is compared when a file is opened: who wins was decided when `file.db` was made.
- `maindata/{}{}.rda` (0x1450c5e18, in 0x140728380) only asks whether the archive of a spoken language is there. PROVEN: the first word is `AudioLanguage`, the second is always 0 (0x14072839c).
  It stands in asset 2001270 `GlobalBalancing`, `Languages`: 11 languages of 0x40 bytes from +0x508 on (reader 0x14225baf0, loop from 0x14225c7a3), the word at +0x10 of each (0x142258c51, 0x142258c4d
  `4D 8D 45 10`), and 0x1407283b2 takes it from there (+0x518). Several languages share one: Polish and Spanish say `en_us`. It is asked before a language is taken (0x140727d80, called at 0x140727ec8).

DATA, all archives against the index: 38 listed, the same 38 in the folder, data0 to data33, then de_de0, en_us0, fr_fr0, ru_ru0. Going through them in this order, the last one wins and a deleting entry
takes a file away: that gives the archive of the index for all 441,372 files, and the 2,482 others are marked as deleted there (flag 8). Our own order (`archive.rs` `open_all`) is the same.
data10 to data33 each replace files of earlier archives; data0 to data9 and the four languages replace and delete none. So the first game is data0 to data9.

## A draw whose pipeline is not there yet is left out (PROVEN 2026-12-27)

Anno 1800 alone; Anno 117 does it at 0x14237c3c4 to 0x14237c3df (its own map).

- A new entry of the pipeline cache begins with pipeline 0 and byte +0x54 = 0 (0x141d51a3d, 0x141d51a40). Made at once (0x141d51b53), the byte is 1 right after (0x141d51b5b). Else a job of 0x2a8 bytes is
  queued (0x141d51b61 to 0x141d51b99) and the entry goes back to the caller as it is.
- Which of the two: the last argument of 0x141d51900, byte +0x152 of the effect (0x141d4bf7f; 0: a job). Who writes that byte is UNKNOWN, so how often the game takes the job is too.
- Slot 5 of the table 0x1451f3a68 (0x141d4b4b0) sets the pipeline before a draw. It gives back 0 when there is no entry, byte +0x54 is 0 or the pipeline is 0 (0x141d4b4d7 to 0x141d4b4ee, to 0x141d4b5d4).
- Who asks then goes past the draw: read at six places, 0x141d1ab94, 0x141dd54c1, 0x141de7a84, 0x141e41f95, 0x141e4b924, 0x141ee3ec6 (18 places in the render engine call a slot 5 this way; not all are of this table).

In the viewer: `Renderer::waits` (render/src/renderer.rs). In the window the shade in corners and the smoothing over time come when the driver has them; a picture for a file waits for all.

## LOD selector and quality tier: CEngineSettings consumed by models and props (job 30, PROVEN, 2026-12-27)

Anno 1800 only. Re-read in the installed exe (SHA-256 `c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7`) and in the shipped files of data19.rda. Section 2.1/2.2 already lists the mesh-level rules; this section adds the exact quality-tier chain, the selector formulas with bytes, the prop-manager rules and the remaining viewer gaps. Corrections to older notes: the fade constant at `0x14550df94` is **10000.0** (`00 40 1c 46` = `0x461C4000`), not 9999.0; the `+0x9c` fade branch inside `0x141e50380` is never reached by prop callers (both pass fadeOut = NULL); `LODAreas`, `LODMinDistances`, `LODBias` are NOT PRESENT for Anno 1800 object/prop LOD.

### 1. `rd3d::CEngineSettings` (singleton `[0x1462bc5e8]`)

- Ctor `0x141c34cd0` (size `0x1b8`, allocated `0x141c3f804`; vtable `0x1451f1968` stored `0x141c34d67`; name `"CEngineSettings"` at `0x1451e3a70` stored at `0x141c34d58`; singleton stored `0x141c34fa2` `48 89 3d 3f 76 68 04`). It sets quality levels `+0x4c..+0x78` to `0x7fffffff` (qword at `+0x7c` writes `+0x7c=0x7fffffff` and `+0x80=0`; `0x141c34dc5`), `+0x84 = -1` (`0x141c34dcd`), `+0x88 = 100`, `+0x8c = 1.0`, calls `0x141c720f0` (`+0x90` defaults) and the appliers `0x14f8da980`, `0x14f8db090`, `0x14f8db900`, `0x14f8dc270`, `0x14f8dcd00`, `0x14f8dd560` (`0x141c35027..49`).

| Offset | Field | Proof |
| --- | --- | --- |
| `+0x40..+0x7f` | 64-byte applied quality block; `+0x4c..+0x7c` = 13 setting levels | `0x141c3579d` memcmp 0x40; copy `0x141c357d9/0x141c357e2`; per-setting stores `0x141c35953..0x141c35992` |
| `+0x4c..+0x7c` | Water, Lighting, Shadow, Terrain, Texture, Anti-Aliasing, SMAA, Shader, PostEffects, VSYNC, **Object (+0x74)**, **ViewDistance (+0x78)**, FSRUpscaling; max table `0x1451e3780` = `02 03 04 02 02 03 01 02 01 01 04 04 05`; AA special-capped at `0x141c357f6` | `0x141c357e5..382e`; names table `0x145f046a0` (old notes) |
| `+0x80` | LOD floor (uint): Object level 0/1/2/3/>=4 -> 2/1/0/0/0 | `0x14f8da980`: reads `+0x74` at `0x14f8da98b`; XOR stores: `0x3149df89^3149df8b=2` (`0x14f8daa4b`), `0xd3c14928^d3c14929=1` (`0x14f8daa1d`), else 0; `0x88`=50/60/70/85/100, `0x8c`=3.0/2.5/1.8/1.4/1.0; dirty bit `0x800` at `0x14f8daa80` |
| `+0x84` | forced mesh level (int): -1 = auto; if >=0 both selectors return it at once | ctor `0x141c34dcd`; writers `0x141c40f13` (from `[rdi+0x3f8]`, `0x141c40ce0`), `0x141c41a0d` (reset -1 in `0x141c412f0`), `0x141c465be` (command `0xa` handler `0x141c46150`) |
| `+0x90..+0xe7` | active tier record, 0x58 bytes (see table below) | copy `0x14f8db090` (thunk `0x141c35b60`); reader `0x141c72190` |
| `+0x90`, `+0x98`, `+0xa0`, `+0xa8` | ViewDistance, ObjectViewDistance, ClusterStartDistance, ClusterViewDistance (f32); squared copies at `+0x94`, `+0x9c`, `+0xa4`, `+0xac` | reader `0x141c72190`: reads at `0x141c721c2..0x141c7224a`; squares `0x141c723eb..0x141c72419` |
| `+0xb0`, `+0xb4` | TerrainCacheSizeFactor, DClusterCacheSizeFactor | `0x141c72211`, `0x141c72224` |
| `+0xb8` | MinimumObjectSizeInPixels (f32) | `0x141c72237`; string `0x1451e90c0` |
| `+0xbc` | PropFadeDistanceMultiplier (f32) | `0x141c7224a`; string `0x1451e90a0` |
| `+0xc0..+0xd0` | LODDistances LOD0..LOD4 (f32) | loop `0x141c7225c..0x141c72392`, format `LOD%d` `0x1451e3a80`, string `0x1451e90e8` |
| `+0xd4..+0xe4` | LOD0²..LOD4² (f32) | `0x141c72429` (`F3 41 0F 11 47 44`), `..0x141c72469`; squaring block guarded by `[arg2+0x91] != 0` (`0x141c723dc`) |
| `+0x198/+0x1a0/+0x1a8` | vector of up to 5 tier records, stride 0x58, filled from `<EngineSettings><ViewDistance><QualityLevel0..4>` | parser `0x141c352e0` (calls `0x141c72190` at `0x141c35416`); caller `0x141c35651` in `0x141c35560` = vtable slot 6 (`0x1451f1998`) |

- Embedded defaults before any copy, `0x141c720f0` (called from ctor `0x141c34df2`): ViewDistance 800 / 640000, ObjectViewDistance 800 / 640000, ClusterStart 200 / 40000, ClusterView 800 / 640000, TerrainCache 1.4, DCluster 1.0, MinimumObjectSizeInPixels 16, PropFadeDistanceMultiplier 0.01, LOD 20/60/140/200/400, squares 400/3600/19600/40000/160000. `+0x90` holds these until the first `ApplyAndClamp` copies a shipped tier (`+0x78` starts `0x7fffffff` -> unsigned copy skipped).
- `+0x180` = texture level inverted (2/1/0); `+0x16c` = terrain LOD bias (0/-0.15/-0.3), read only at `0x141de3bdc` in `0x141de3b60` — not object/prop LOD.

### 2. Quality tier: how the active record is chosen (PROVEN)

1. `engine.ini` (player's) and defaults: preset name `QualitySetting` (`0x1450ffad0`, read at `0x140a6f91e` -> `0x140a70370`; six names at `0x145e64f08` Low, Medium, High, VeryHigh, UltraHigh, Custom); default index 2 (High), bytes `c7 43 3c 02 00 00 00` at `0x140a6f254`. `0x140a6f930` loops six times over `0x140a70580` and reads/clamps the 13 levels of every preset against `0x1451e3780`.
2. Active 64-byte block -> `0x141c42600` -> `0x141c35770` (ApplyAndClamp): clamps 13 dwords at `arg2+0x0c..+0x3c` with the max table (AA special case), stores them at `settings+0x4c..+0x7c` (`0x141c35953..0x141c35992`), then calls `0x14f8da980` at `0x141c35995` (Object floor/percent/spacing) and `0x14f8db090` (thunk `0x141c35b60`) at `0x141c3599a` (ViewDistance tier copy). Host tick `0x1400e8640` calls `0x141c42600` at `0x1400e87ae` when the graphics block changes; `CRenderEngine::Create` `0x141c3f7b0` at `0x141c3f9f7`/`0x141c3fa0b`.
3. XML file: `CRenderEngine::Create` tests bit 1 of `[CRenderEngine+0xe5]` at `0x141c3f835` (`test cl,2`), selecting `data/config/engine/enginesettings/extended.xml` (`0x1451e4a60`) else `default.xml` (`0x1451e4ac0`). That bit is copied by `0x141c402e0` (`0x141c404cb`) from start-settings byte `+0xdd`, which `0x1400e2c9b` (`movzx eax,[rdx+140h]; add al,al; ... and al,2`) sets from `ExtendedCameraDistance` of `engine.ini` `[Gameplay - default values]` (key `0x1450ff818`, read `0x140a6fb91`). Both XMLs are shipped in data19.rda (default.xml 3863 B, extended.xml 3868 B, extracted and read 2026-12-27).
4. Tier copy `0x14f8db090`: `movsxd r10,[rcx+78h]` at `0x14f8db099`; count via XOR magic `0x1526a9f20 ^ 0x62708ba57127c26c` (`0x14f8db0b9..120`); `cmp r10,rdx; jae skip` (unsigned; negative also skips); else `imul rax,r10,0x58` copies 0x58 bytes from `vector[+0x78]` to `+0x90..+0xe7`; memcmp with old record sets dirty bit `0x2000` (`0x14f8db182`).
5. **Closed open question** (former `ANNO1800-ENGINE-SETTINGS-MAP`): the shipped LODDistances do reach the selector. ApplyAndClamp writes `settings+0x78` at `0x141c3598f` (`mov [rbx+78h],eax`) from the active block's `arg2+0x38`, then immediately calls `0x14f8db090` at `0x141c3599a`; the selectors read `+0x80`, `+0x84`, `+0x9c`, `+0xb8`, `+0xbc`, `+0xd4..+0xe4`.

Shipped tier values (read from both XMLs; LOD0..4 in metres; view/object/minpx/fade):

| Tier | default.xml LOD0..4 | extended.xml LOD0..4 | default ObjectView / MinPx / PropFade | extended ObjectView / MinPx / PropFade |
| --- | --- | --- | --- | --- |
| 0 | 0, 0, 40, 110, 375 | 0, 0, 40, 110, 450 | 375 / 12 / 120 | 450 / 12 / 120 |
| 1 | 0, 20, 40, 130, 425 | 0, 20, 40, 130, 525 | 425 / 12 / 50 | 525 / 12 / 50 |
| 2 | 20, 40, 70, 150, 450 | 20, 40, 70, 150, 650 | 450 / 10 / 30 | 650 / 10 / 30 |
| 3 | 20, 50, 90, 180, 525 | 20, 50, 90, 180, 800 | 525 / 8 / 20 | 800 / 8 / 20 |
| 4 | 30, 60, 100, 200, 600 | 30, 60, 100, 200, 1000 | 600 / 6 / 20 | 1000 / 6 / 20 |

- In all 10 shipped tiers `LOD4 == ObjectViewDistance` (data count). New-game default preset is index 2 High: ViewDistance 2, Object 2 -> default.xml tier 2 (or extended tier 2 when `ExtendedCameraDistance`).

### 3. The LOD rule and its model caller (PROVEN)

**No `LODAreas` / `LODMinDistances` / `LODBias` in Anno 1800.** `both about` reports neither tag in the shipped settings files and no exe string/reader; both selectors compare squared distance only. The only `LODBias` is terrain `+0x16c` (`0x141de3b60`), not used by models/props. Screen size is used only to cull/fade small things, never to choose a level.

**Prop selector `0x141e50380(settings, bAllowCull, d2, size, fadeOut)`** (called from `0x141d82e54` and `0x141da7036`):
1. Forced: `mov eax,[r9+84h]; test eax,eax; jns return` (`0x141e50397..3a0`).
2. Loop over five floats at `+0xd4` (`lea rax,[r9+0D4h]`, `0x141e503aa`): `comiss xmm0,xmm2; ja` (`0x141e503c4/3c7`) -> level = first i in 0..4 with `LOD_i^2 > d2`, else 5 (`0x141e503c0..d9`). Strict `>`: equality falls through to the next level.
3. Floor: `level = max(level, (int)+0x80)` (`cmp r11d,eax; cmovge eax,r11d`, `0x141e503dc..e6`).
4. If `bAllowCull == 0` and level == 5 -> 4 (`test r10b,r10b; jne; cmp eax,5; cmove eax,4`, `0x141e503ea..f6`).
5. Fade/cull branch only if `fadeOut != NULL && bAllowCull != 0` (`test r8,r8; je`, `test r10b,r10b; je`, `0x141e503f9..401`): if `d2 > +0x9c` -> `*fadeOut=0`, return 5 (`0x141e50403..2d`); else `t = +0x9c - 10000.0` (`subss xmm0,[0x14550df94]` = 0x461C4000, `0x141e50412`); if `d2 > t` -> `fade = 1 - clamp((d2-t)/(+0x9c-t),0,1)` (`0x141e5042e..59`); if `fade == 0` return 5 (`0x141e50465..76`). **Both prop callers pass `fadeOut = 0`**, so this branch never runs for props.
6. Min-size: if `level < 5 && bAllowCull != 0 && settings+0xb8 > size` (strict, `movss xmm0,[r9+0B8h]; comiss xmm0,xmm4; cmova eax,5`, `0x141e50477..8c`) -> 5.

**Model selector `0x141cc1f90(object, drawValues)`**, called once per object from `0x141cbf770` at `0x141cbf786`:
- Climbs the parent chain by vtable slot +8 until kind `0xB` and reads that owner's squared distance `+0x68` (`0x141cc1fe6..2007`). If `[object+0x10] == 0` it returns before storing.
- Same forced check (`0x141cc200c..15`), same strict `>` loop over `+0xd4` (`0x141cc2031..4a`), same floor (`0x141cc204d..57`).
- Fade pointer = local `1.0` unless draw flags `[rdx+0x38]` have bit `0x2000000` or `0x200000` (`test dword [rdx+38h],2200000h`, `0x141cc1faa`). Fade rule identical to the prop selector (`0x141cc205b..20c7`): gone `d2 > +0x9c`; else in `(+0x9c-10000, +0x9c]` factor = `1 - clamp((d2-(+0x9c-10000))/10000,0,1)`; factor 0 -> return 5. If factor != 1.0 it multiplies the alpha bytes of draw values `+0x24` and `+0x2c` by it (`0x141cc20f8..0x141cc2161`, `uint8 alpha = trunc(a/255*fade*255)`, constant 255 at `0x14550de68`).
- Min-size: if `level < 5 && settings+0xb8 > object+0x6c` (`comiss xmm0,[rbx+6Ch]; cmova eax,r10d`, `0x141cc20ce..db`) -> 5.
- Stores level 0..5 into the low 3 bits of `object+0x44`: `and dword [rdi+44h],0FFFFFFF8h; and eax,7; or [rdi+44h],eax` (`0x141cc20df/e3/e6`). One level for the whole object, not per part.

**Part size/fade in the same caller `0x141cbf770`** (`0x141cbf786..9e5`): per model part screen size = part size (`+0x98` list) × `540 / (sqrt(object+0x68) × 0.39362657) × drawScale(+0x1c)` (constants `0x14550ded8` = `00 00 07 44` = 540.0, `0x14550d68c` = `6c 89 c9 3e` = 0.39362657). Below `+0xb8` the part is skipped; between `+0xb8` and `1.3 × +0xb8` (`0x14550d8c8` = `66 66 a6 3f`) alpha = `clamp((screen-min)/(min*1.3-min),0,1)*255` lowers draw alpha byte `+0x24`. `RenderPropertyFlags` bit `0x2000000` excuses parts (`0x141cbf7b3`).

**Missing mesh level `0x141cabbd0`** (called from `0x141cab300` at `0x141cab314`, and `0x141cad710` at `0x141cad72b`): byte `+0x5c`: requested level in bits 4..6 (`(b>>4)&7`); if 5 return (not drawn); search downward from requested to 0 for the first existing level (`b[mesh+8+level] != 0`, `0x141cabc20..34`); if none, clamp into `[mesh+0x350, mesh+0x351]` (finest/coarsest existing) at `0x141cabc39..8e`. If the result differs from bits 1..3 and that level has skeleton data (`mesh + level*160 + 0x38 != 0`), bits 4..6 are copied into bits 1..3 (`0x141cabccb`) and joints/animation are rebuilt (`0x1423980a0`, `0x14239b620`, `0x142398240` at `0x141cabd35..53`). Draw `0x141caa610` reads `(b[+0x5c]>>1)&7` (`0x141caa6d6`); material row uses `(b[arg1+0x14]>>1)&7` (`0x141cab640/770`).

**Object squared distance and screen size `0x141d14520`** (called per placed object from `0x141c5f980` at `0x141c5fa44`): box half-extents `arg3` -> `h2 = sum of squares`; camera position `[0x1462bc808]+0x10/+0x14/+0x18`; `t6` = squared distance to box centre; if `h2 >= t6` distance = 0, else TEA-like hash of truncated x and z (constants `0x61c88647`/`0x9e3779b9` family, `0x141d145a6..f1`) -> `r = u16/65535 ([0x14550dfd0]) * 0.1 ([0x14550d580]) + 1`; `t20 = r * t6`. With fade enabled (`arg5`): if `t20-h2 > +0x9c` cull; fade starts at `0.8*+0x9c` (`0x14550d7c8` = `cd cc 4c 3f`, `0x141d1473b`), alpha = `trunc(clamp((t20-h2-+0x9c)/(0.8*+0x9c-+0x9c),0,1)*255)` (255 at `0x14550de68`), min with current alpha byte. Writes `object+0x68 = (t20-h2) * cameraFactor [0x1462bc808]+0x6f8` (`0x141d14772/80`) and `object+0x6c = size / (sqrt(object+0x68)*0.39362657) * 540`, or `FLT_MAX` when the size does not apply (`0x141d147da/f4`). So the distance fed to the LOD selector already includes the 0..10 % place hash, the half-diagonal subtraction and the camera view-distance factor.

### 4. Prop manager path, prop LOD, variation (PROVEN)

- `.prp` reader `0x141f05280`: record `+0x18` Type (default 9 at `0x141f052ed`; ASCII names table `0x1451f17f0` has 9 entries: SimplePBR, Plant, Grass, Pebble, Arctic, Decal, "", Decal Detail, Impostor; entry 7 = pointer `0x1451e8d38` "Decal Detail"); `+0x1c` kind (`0x141f06470`: 6 lowercase wide words at `0x1451f17c0`: 0 grass `0x1451e8d58`, 1 bushes `0x1451e8d48`, 2 trees `0x1451e8d78`, 3 rocks `0x1451e8d68`, 4 quay `0x1451e8d98`, 5 water `0x1451e8d88`, none = 6; first match wins); `+0x21` flags bits 0..4 = AlwaysVisible (`0x141f05464..84`), Indestructible, ForceHighResShadow, ForceZPrePass, EnableReflection (`0x141f0549c..5562`).
- Per-prop update `0x141d82d40` (callers: `0x141cbd250` -> `0x141cbd29c`, `0x141c62470` -> `0x141c625c0`, `0x141c9dab0` -> `0x141c9dca2`, `0x141c55b80` -> `0x141c55cd8`):
  - distance factor: Type == 7 ("Decal Detail") -> `d2 = inst+0x20 * 240.0` (`mulss xmm6,[0x14550de54]`, bytes `00 00 70 43`, `0x141d82e37`); else if `inst+0x78` bit `0x10` -> ×1; else if kind - 2 <= 1 (trees 2, rocks 3) -> ×1; else × `settings+0xbc` (PropFadeDistanceMultiplier) (`0x141d82e1d..2b`). If kind == 4 (quay), size = `FLT_MAX`, else `inst+0x24` (distance is still multiplied by `+0xbc` for quay).
  - calls `0x141e50380(settings, bAllowCull = !(record+0x21 & 1), d2, size, NULL)` at `0x141d82e54` (`0x141d82e3f` loads flags). If result < 5, searches downward for an existing mesh level (`b[mesh+8+level] != 0`) from result to 0; if one is found that level is taken, else result stays (`0x141d82e70..e98`).
  - Transition state in `inst+0x80`: bits 0..2 = previous/displayed level, bits 3..5 = target level. When target changes (`(inst+0x80>>3)&7` compared at `0x141d82ea1..ab`), a TEA-like hash of `inst+0x40/+0x48` gives `h % 600`, blended with `800.0` (`0x14550df00` at `0x141d83038`) by `clamp(sqrt(abs(inst+0x20-inst+0x8c)/inst+0x20)/0.6,0,1)` (`0x14550d74c`); the result is shifted into bits 10..21 (`and 3FFC00h`, `0x141d8304d..58`), new level to bits 3..5, old target to bits 0..2 (`0x141d8305a..6f`). Bits 6..9 pick the colour (`0x141d834bf`); bits 22..31 carry a 0..300 counter (`0x141d83077..83115`). Draw reads both levels: `0x141f08450` stores `inst+0x80 & 7` into `b[arg2]` (`0x141f0846a`) and `(inst+0x80>>3)&7` into `b[arg3]` (`0x141f08478`), so both are drawn while they differ.
- **How a prop changes its level over time (job 51, PROVEN 2026-12-27; it completes the line above).** The counter in bits 10..21 of
  `inst+0x80` counts milliseconds up to 800: each picture adds `[0x1462d7748]+0x3d4` (`0x141d830f3 03 CA`, cap 800 `0x141d830e5`), the time since
  the last picture (written at `0x141c44cfe`; divided by 1000 at `0x141c44d0c` it is the time in seconds, `+0x3dc`).
  - At a change of level the old target becomes the displayed level and the counter starts at `h % 600`, `h` from the place of the prop (x and z cut
    to whole metres), so neighbours change one after the other. The faster the distance changes, the nearer to 800 it starts: mixed by
    `clamp(sqrt(|d2 - d2 before| / d2) / 0.6, 0, 1)` (`0x141d82fc3` to `0x141d8304d`; `d2 before` = `+0x8c`, written at `0x141d831ea`).
  - Until 600 only the old level is seen; from 600 to 800 the share of the new one is `(counter - 600) / 200` (packer `0x141d83480`, at `0x141d83506`),
    and it goes to the shader as `data0.w`. So a change begins after 0 to 0.6 s and takes 0.2 s. At 800 the displayed level becomes the new one (`0x141d83110`).
  - In between both levels are drawn, each a pass of its own (`0x141f08450`; loop of two in `0x141f200c0`, `cPropFadeType` = number of the pass, `0x141f203d9`)
    with `DitheredClip(pixel, share, cPropFadeType > 0)` (functions.fxh:632): the new level where the pattern is below the share, the old one in
    the other pixels. No blending. The shadow map does the same (prop_plant.fx:857, prop_simple_pbr.fx:342).
  - Without a change over time, at once: a prop that was not updated in the picture before (`+0x84` against the picture number `+0x3e8`, `0x141d83092`)
    or that has no level yet (7). Going away altogether (level 5) runs the same way.
  - Bits 22..31 are another counter, 0 to 300 ms, up while bit `r14b` of the update is set and down otherwise (`0x141d8311b` to `0x141d83173`); over 300 it is
    `data3.z`, which only the shadow of a plant with `FADE_OUT_SHADOW` reads. UNKNOWN: what that bit is.
- **`ForceHighResShadow` (PROVEN by the code, 2026-12-27).** With the setting `+0x118` on, `0x141f08450` draws a prop one level simpler than chosen in the passes
  whose bit in the table `0x145202bb0` is `0x10` or more (`0x141f084d6`), if both simpler levels are shipped, but not a prop with this flag (`0x141f084e2`, 456 `.prp`).
  INFERRED from the name of the flag: those are the shadow passes. UNKNOWN: what sets `+0x118`.
- Fast cell/prop path `0x141da6d90` (called from `0x141da57b0`): same factor rule (Type 7 ×240; kinds 2..3 ×1; else × `+0xbc`; at `0x141da6ffa..7020`); calls `0x141e50380` with size = `FLT_MAX` (no min-size test) and writes the resolved level directly into bits 3..5 of `inst+0x80` (`0x141da706d/7087`), with no displayed/target transition.
- Prop screen size `0x141cbcc50` (table slot `0x1451edad0`, size loop `0x141cbce30..eca`): copies `object+0x68` to `inst+0x20` and `object+0x71` fade byte to `inst+0x29` (`0x141cbcdb7..`); computes `inst+0x24 = max(2 * box extent) * containerScale(+0x1c) / (sqrt(object+0x68) * 0.39362657) * 540` (`0x141cbceca`), skipping when `object+0x6c == FLT_MAX`. It does not include the prop's own scale or `PropFadeDistanceMultiplier`.
- `AlwaysVisible` (record bit 0): `bAllowCull = 0` -> level 5 becomes 4, min-size skipped, so such a prop stays on its coarsest existing level at any distance. Old count: 559 of 3,405 shipped `.prp`; all 472 `quay` ones.
- Variation is separate from LOD (`0x141cbc9f0`, called from `0x141cbcbb0` and `0x141cbe490`): `VariationEnabled` is container `+0x68` (reader `0x141cbea50`), `VariationProbability` is `+0x6c` (default 100). If disabled -> fixed selection; if enabled and probability > 0, a TEA-like hash of the container runtime address gives `value`; `value % 100 < probability` selects prop `value % count` into byte `+0x7e`, else -2 = none (`0x141cbcb74..97`). Shipped: `VariationEnabled` and `VariationProbability` each appear 9,248 times in 3,634 `.cfg` (1,560 enabled entries; probability 100 in 8,421); old count 773 CFGs with an enabled container. The chosen prop then follows the LOD rule above.

### 5. What the Rust viewer must do (checked in code 2026-12-27; no code edited)

Rule for parity: read active `ViewDistance` level from `engine.ini` presets (default High index 2), choose `default.xml` or `extended.xml` by `ExtendedCameraDistance`, take `LODDistances` (strict `>` squared), `ObjectViewDistance`, `MinimumObjectSizeInPixels`, `PropFadeDistanceMultiplier` from that tier; take the `+0x80` floor from Object level (2/1/0/0/0); per model object choose one level by `d2` (`+0x68`), apply floor, fade in the last 10000 squared metres and min-size at `+0x6c`, resolve missing levels to the next finer existing mesh; per prop multiply `d2` by its factor (240 Decal Detail, 1 for PROP Flags bit 0x10 or trees/rocks, else PropFadeDistanceMultiplier), use container-size screen size, quay as `FLT_MAX` size, AlwaysVisible -> no min-size and 5->4, resolve missing levels to the next finer existing mesh, and keep the displayed/target level state of `+0x80` if the transition is to be reproduced. `+0x84` is the engine's debug forced level (command `0xa`, sender NOT FOUND); the viewer's manual picker is its own preview control, not the game rule.

Already in the Rust code (read): `rust/files/src/quality/rules_1800.rs` reads presets/maxima/names/file path from the exe; `quality/mod.rs` reads both XMLs and `Choice` from `engine.ini`; `graphics.rs` calls `quality::takes`; `simpler.rs`/`stills.rs` implement the 1800 distance-only strict-`>` level and next-finer fallback; `whole_object_1800.rs` and `least_size.rs` read the 0.8 fade, 10000 last-metres constant and 1.3 min-size fade dynamically; `prop_distance_1800.rs` reads `.prp` type/AlwaysVisible, PROP flags bit 0x10 and the kind words/Decal-Detail 240 factor.

Gaps found in the Rust code (for the Claude chat; this section is the proof):
1. Object floor `+0x80` is not applied: no use of `quality::level(_, "Object")` / floor in the 1800 rule code; low/medium presets would still show LOD0/LOD1.
2. `Choice.is_camera_extended` / `far_reach` are parsed, but `Reach::of` (used by `simpler.rs`, `least_size.rs`, `whole_object_1800.rs`, `prop_distance_1800.rs`) always loads `default.xml`; `extended.xml` LODDistances/ObjectViewDistance are not used when the player has `ExtendedCameraDistance` set.
3. Prop transition state in `inst+0x80` (displayed bits 0..2, target bits 3..5, timer bits 10..21, ramp bits 22..31; draw `0x141f08450` reads both) is not implemented; `stills.rs` switches level immediately.
4. `prop_distance_1800.rs` uses `LODDistances[4]^2` as prop end instead of `+0x9c` ObjectViewDistance²; equal in all 10 shipped tiers, differs only if an XML is modified. Quay kind 4 `FLT_MAX` size special case is absent (no shipped difference with the old count that all shipped quay are AlwaysVisible).
5. The model's per-node requested/active level plumbing (`object+0x44` low 3 bits -> model node `+0x5c` bits 4..6 requested / bits 1..3 active) is implemented in the viewer by its own mapping, not by copying these fields; no action needed, but the engine writer that copies the selected object level into each model node's `+0x5c` bits 4..6 was not traced here.

Checked against the program (2026-12-27): the strict `>`, the next finer level and the clamp agree with 0x141cc1f90 and 0x141cabbd0.
- Gap 1 is real and stays: the floors 2 and 1 for Object 0 and 1 are kept masked in the exe (0x14f8daa12, 0x14f8daa40), and masked numbers are left out. Only
  the presets with Object 0 or 1 are concerned: up close they show finer meshes than the game.
- Gap 2 is real, mended in the second bundle (not installed yet): `Reach::of` takes `extended.xml` when the game's `ExtendedCameraDistance` is on. Best level: the
  whole object goes at 1000 m instead of 600.
- Gap 3 stays open: a prop changes its level at once here, the game takes time for it. Gap 4 makes no difference with the shipped files.

### 6. Left open / UNKNOWN

- Who copies the selected level from `object+0x44` low 3 bits into each model node's `+0x5c` bits 4..6 (requested) was not located; `0x141cabbd0` and `0x141caa610` show how bits 4..6 and 1..3 are used afterwards.
- Exact prop transition timer/fade semantics and the consumer of `+0x80` bits 10..31 (including the two-level draw conditions in `0x141f08450`'s callers) were not fully decoded; the bit layout and the 0..600 / 800 blend are proven, units/meaning of the timer are UNKNOWN.
- Sender of engine command `0xa` that sets `+0x84` is NOT FOUND (old whole-exe search; handler/writers above verified).
- Other readers of the same tier fields (`0x141cced50` decals, `0x141da44c0` street slot 12, `0x141da6d90` prop fast path) were only checked for the offset read sites in `global 0x1462bc5e8`; their full LOD code was not read again here beyond what is stated above.

## Who casts a shadow, and with which holes (Claude, 2026-12-27, PROVEN)

- **By the number of the material:** 0x141cab7b0 gives bit 2 to all but 2, 4, 5, 6, 7, 9, 14, 15 and 16, also to what one sees through; the shadow pass asks for it
  at 0x141ED6F77.
- **The file:** `RenderPropertyFlags` without bit 7: the object gets no part of the sun's map (0x2070; 0x141CA629B to 0x141CA631C). A file in a file keeps only the bits that
  its own flags have too (0x141ca0e16 to 0x141ca0e34; 0x141ca1670 adds 0x2070 to a mask with 0x80, table 0x145f246b0). An object attached to another has its own.
- **Holes:** psShadow (model_footer.fxh:180 to 187) asks the alpha of the diffuse texture alone against ALPHA_REF for every effect with a texture; cloth.fx (:773) against 0.1.
- *Viewer:* `rust/files/src/casters.rs`. `--still casts`: the old way. UNKNOWN: whether cloth and the props of a PROPCONTAINER ask the bit of their file.
