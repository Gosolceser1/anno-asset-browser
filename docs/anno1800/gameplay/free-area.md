# Anno 1800: free-area productivity (lumberjacks, hunters, tree planters)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Asset data layout, cross-referenced with the game data](#asset-data-layout-cross-referenced-with-the-game-data)
- [Worker count (`CreateWorker` 0x140d5f3c0)](#worker-count-createworker-0x140d5f3c0)
- [Simple worker (`TickWorkerSimple` 0x140d5f820)](#simple-worker-tickworkersimple-0x140d5f820)
- [The radius cap of 30](#the-radius-cap-of-30)
- [Area grid](#area-grid)
- [Productivity (`sub_140d5ca40`, end of the function)](#productivity-sub_140d5ca40-end-of-the-function)
- [Workers (`TickWorker` state machine)](#workers-tickworker-state-machine)
- [Tree props](#tree-props)
- [Raising the cap](#raising-the-cap)
- [Whole-exe audit of InfluenceRadius (2026-12-13)](#whole-exe-audit-of-influenceradius-2026-12-13)
<!-- contents: end -->

> **confirmed 2026-12-28 (job 100, installed exe raw `code`/`bytes`):** parser `0x1422474a0` and all field offsets/defaults; radius cap `min(int(InfluenceRadius),30)` and circular grid `dx²+dz²<=R²`, side `2R+1`, half-tile offset (`0x140ef9e40`); productivity tick `0x140d5ca40`: `area% = good*100/tiles`, `productivity = Min + (1-Min)*area%/needed%` (1 if area%≥needed%), target trees at `+0x20 = int(needed%)*InitializeForestMinTreeAreaPercent*tiles/10000` (`0x140d5dedc`); tile-change handler `0x140d5e180` and Prio checks; PlantPercent hash loop `0x140d5dc72..dd48`. New detail and `(c)/(d)` (CutTree/PlantTree, feedback, growth store) in `docs/shared/fixes/animation-and-feedback.md` "The lumberjack's trees, Anno 1800".

Decoded from Anno1800.exe in Binary Ninja (2026-12-13). Read-only; nothing was patched.
Game data: `data/config/export/main/asset/assets.xml`, `<FreeAreaProductivity>`.
The schema is in `properties-toolone.xml`; it gives no min/max, only "be careful with high values, this has impact on performance".

## Asset data layout, cross-referenced with the game data

The struct follows the order of the `<ValueDefinition>` list in `properties-toolone.xml`, with natural alignment:
- Float and Integer: 4 bytes.
- Choice (an enum): 4 bytes.
- Time: 8 bytes, in milliseconds.
- Boolean: 1 byte.
- FileName: a wide string.

Every offset the code uses lands on the field the schema order predicts. That makes the layout PROVEN, not guessed.

| Offset | Schema field (type) | What the exe does with it | Game data (assets.xml, 26 assets) |
|---|---|---|---|
| +0x10 | InfluenceRadius (Float) | radius, truncated to int, capped at 30; raw value used for the worker trip time | 9 ×13, 11 ×9, 3 ×2, 13, 15 |
| +0x14 | NeededAreaPercent (Float) | `sub_1422471d0`: + item or buff modifiers (effect 0x338) = needed% | 80 ×13, 30 (`TreePlanter_GGJ_TEST`); hunters and kilns: default |
| +0x18 | MinProductivityFactor (Float) | productivity floor, "if there is no free space" | never set; default |
| +0x1c | FreeAreaType (Choice) | tree kind for `CRegrowManager::PlantTree`; only the same type shares tiles | Hunter, Hunter2, Coconut, Camphor, Citrus, None |
| +0x20 | GrowingTime (Time, 8 bytes) | passed to `CRegrowManager::PlantTree` | never set; default |
| +0x28 | MaxWorkerAmount (Integer) | `sub_1422473b0` + modifiers; × productivity, rounded up = workers shown | 3 ×19, 2 ×5 |
| +0x2c | AdditionalWorkerForForestation (Integer) | added while trees < start threshold ("forestation phase") | 9 ×14, 3 ×6, 6 ×3, 4 |
| +0x30 | WorkerPause (Time) | wait after a trip; random start stagger | 10000 ×24 |
| +0x38 | InitializeForestMinTreeAreaPercent (Integer) | start threshold: `needed% × this × tiles / 10000` trees, stored at property +0x20 | 5 ×3, 0 ×2, 10 (Wanza); template FreeAreaBuilding_Arctic: 10 |
| +0x3c | CutTree (Boolean) | off: no `CRegrowManager::CutTree`; places AdditionalTreeProp instead | 0 ×11: hunters, tree planters, palm oil |
| +0x3d | CleanWrongTree (Boolean) | not read in the functions decoded so far | never set |
| +0x3e | PlantTree (Boolean) | off: `CWorldManager::RemoveTreesPermanent` instead of planting | never set (default on) |
| +0x3f | ShowCollectFeedback (Boolean) | the collect feedback when CutTree is off (`sub_140d613f0`) | 1 ×4: all CutTree=0 planters with a prop |
| +0x40 | WayTime (Time) | not read in the functions decoded so far | template FreeAreaBuilding: 10000 |
| +0x48 | AdditionalTreePropPercent (Integer) | seeded-random chance in `sub_140d61660` | 50 ×4 |
| +0x50 | AdditionalTreeProp (FileName) | prop placed at the tree (`sub_140d61660`) | basket_pile_v1.prp ×4, metal_barrel_blue_open_01.prp |

Consistency checks against the data:
- **CutTree:** every asset with `CutTree=0` and a prop also has `ShowCollectFeedback=1` and `AdditionalTreePropPercent=50`. This matches the code: no cutting, show the collect feedback, place the prop with a 50 % chance.
- **Hunters:** they have `CutTree=0`, no prop and their own FreeAreaType (Hunter, Hunter2). In code they never cut and only share tiles with other hunters.
- **Forestation phase:** the start threshold uses InitializeForestMinTreeAreaPercent, and CreateWorker adds AdditionalWorkerForForestation only while the tree count is below it. Both match the schema descriptions.
- **Defaults** for fields an asset omits (NeededAreaPercent for hunters, MinProductivityFactor, GrowingTime) are not in templates.xml. They come from the C++ constructor, which is not decoded yet.
- **Trip time:** the code reads the raw InfluenceRadius, not WayTime. The schema says WayTime is for "simulated workers"; that path (`TickWorkerSimple` or elsewhere) is not traced yet.

Property instance (CPropertyFreeAreaProductivity):
- +0x18: current productivity (float)
- +0x1c: tree count
- +0x20: target tree count
- +0x28: cached trip time
- +0x30: worker list (32-byte entries)
- +0x48: area grid
- +0x70 and +0x78: free-tile list
- +0x88: planted-tile list (12-byte entries)

## Worker count (`CreateWorker` 0x140d5f3c0)

```
workers = ceil(MaxWorkerAmount(+mods) * productivity)
if target trees > trees: workers += AdditionalWorkerForForestation
if no free tiles are queued: workers *= 2? (the list at +0x70 == +0x78 doubles the count; INFERRED) — **WRONG, 2026-12-29 (job 121): doubles when the free-tile list is NON-empty (`0x140d5f498`); see cloth-and-plants.md Job 121.**
worker i starts at now + 2000 ms * i + random(0..WorkerPause)
```

**First dispatch, confirmed 2027-01-01 by shows (Codex desktop, Astra, Extra High).**
The last line gives the earliest time the worker can leave. The clock starts here
when the game creates workers, which need not coincide with placing a building.
In `CreateWorker` at 0x140d5f3c0, for a new batch indexed from zero, the deadline
in milliseconds is
`creation clock + i × stagger + floor(random_word × (P + 1) / 2^32)`.
For zero P the random term is zero. The setting P is WorkerPause, read at
0x14224767f–0x14224768d into FreeAreaProductivity +0x30 (find the WorkerPause
string and `4D 8D 45 30`). The integer draw uses the low 32 bits of this time.
The instruction `41 81 C4 D0 07 00 00` at 0x140d5f750 adds 2000 ms after
each new worker. Find the loop after the CreateWorker text. At 0x140d5f6c5
through 0x140d5f6fd the game reads P, draws a delay in [0,P], stores the deadline at
worker +8 and initializes the state to zero. The clock comes from the current
context +0x518, otherwise the global time +100 ms (`48 83 C3 64`).

In TickWorker, 0x140d6056a through 0x140d605b3 compare that deadline with the same
clock and promote state 0 to 1 only when due and enabled. Find the deadline load
`4C 8B 4F 08` before the state switch and the write `C7 07 01 00 00 00`.
TickWorkerSimple handles state 1 on its own update. It can call the target picker
at 0x140d5f96a. The picker compares the target count with the current count
at 0x140d60c08 (`39 43 20 7E 7C`) and tests the tree map for an empty site
when below target. In the viewer `app/src/areas.rs` distinguishes new Build
sites from the established forest preview. The trigger relative to placement,
the exact tick spacing and initial world tree map remain UNKNOWN.

**From new ground to normal work, confirmed 2027-01-01 by shows (Codex desktop,
Astra, Extra High).** On the ordinary path without item bonuses or a world
override, `InitializeForestMinTreeAreaPercent` at +0x38 sets a threshold,
not a limit. Find its reader from that name at 0x142247696, after
`4D 8D 45 38`. At 0x140d5debe–0x140d5dedc (`F3 0F 2C C8 0F AF 4B 38`)
the threshold is the integer quotient of
`trunc(NeededAreaPercent) × InitializeForestMinTreeAreaPercent × circle tile count`
by 10000. This counts the full circle, including the building. The path through
0x140d5deb8 (`45 89 75 20`) can instead zero the threshold if setup +0x93
is set. That setup is absent from the viewer's scene.

CreateWorker rounds the product of worker count and productivity up at
0x140d5f453, takes at least zero, then adds AdditionalWorkerForForestation
(setting +0x2c, `41 03 4F 2C` at 0x140d5f46d) while below the threshold.
At 0x140d5f794 and 0x140d5f7d0 it clears worker +0x10 within the required
count and sets it on excess workers (`43 C6 44 08 10 01`). This stops new
dispatches for the extras. No clearing queue is supplied in the new-ground
preview. At or above the threshold, the picker branches at 0x140d60c0b
straight to 0x140d60c89, which returns the selected location. It no longer
checks for a tree there. At the destination, 0x140d60750 calls the tree map
(`E8 4B 38 B7 FF`). An empty eligible slot still admits planting. A tree
instead goes through the growing check at 0x140d60762 (`E8 69 5B B7 FF`).

In the viewer's `grove_1800.rs` the time origin is creation of the workers
on the scene animation clock. From their initial deadlines, an outbound trip
takes T = trunc(f32(f32(radius / speed) × milliseconds per second)) + overhead.
Find the division and multiplication after `F3 0F 10 40 10` at 0x140d613be.
`felling_1800.rs` reads these operands and the initial stagger from the exe.
At an empty slot, state 5 (`C7 07 05 00 00 00` at 0x140d607b3) waits
trunc(P / 2) ms. State 6 (`C7 07 06 00 00 00` at 0x140d60827) then permits
PlantTree. The call at 0x140d60187 (`E8 14 43 B7 FF`) supplies the GrowingTime
G and a zero sixth argument. The zero branch at 0x1408d47c0 (`74 1D`) uses
start = planting time − draw(0, trunc(G / 2)), duration = G + a second such
draw. Before planting, the tree is hidden. After planting its scale is
final size × clamp((now − start) / duration, 0, 1). The return takes T again,
followed by a rest drawn from the exe minimum through P.

**Preview limitations.** The session seed, choice among available slots,
overlap partition, absence of map trees and the half-hour schedule are show
choices. The viewer makes no claim to game tick alignment, saved-game replay
or planting clips. It shows the tree appearing and growing and schedules
the existing felling clips separately. After the schedule the last trees
continue to grow. The scene's optional `buildSeconds` stores elapsed preview
time. It does not describe an Anno save file.

## Simple worker (`TickWorkerSimple` 0x140d5f820)

1. Pick a tile: one queued in the free-tile list, otherwise `sub_140d60a00`; walk there (trip time below).
2. At a tree:
   - CutTree on: `CRegrowManager::CutTree`, then the collect visuals and sound (asset 0x970bfc); "no tree at {}/{}" if the tree is already gone.
   - CutTree off: place AdditionalTreeProp, with AdditionalTreePropPercent chance.
3. Back inside the radius:
   - PlantTree on: `CRegrowManager::PlantTree(x, z, FreeAreaType, …, +0x20)` on an empty tile in the bitmask.
   - PlantTree off: `CWorldManager::RemoveTreesPermanent` on that tile.

## The radius cap of 30

Every circle uses `min((int)InfluenceRadius, 30)`. The float is truncated, so 9.7 counts as 9.

| Address | Code | Where |
|---|---|---|
| 0x140d5ca25 | `b8 1e 00 00 00  mov eax, 0x1e` | getter `sub_140d5ca00`, 5 callers (below) |
| 0x140d5caeb / 0x140d5caf2 | `mov r12d,[data_145122018]` / `cmp eax,0x1e` | productivity tick `sub_140d5ca40` (inlined) |
| 0x140d5e68e | `41 b8 1e 00 00 00  mov r8d, 0x1e` | debug grid draw `UEU::vfunc17` (inlined) |
| 0x140d624cc / 0x140d624d2 | `mov ebx,[data_145122018]` / `cmp eax,0x1e` | neighbour overlap in `sub_140d61db0` (inlined) |
| 0x140d624ff / 0x140d62505 | `mov ecx,[data_145122018]` / `cmp eax,0x1e` | the same, the second operand |

`data_145122018` holds 30 and may be shared with unrelated code: replace the loads with `mov reg, imm32` + `nop` rather than editing the constant. The `cmp eax, imm8` sites can hold at most 127.

Getter callers:
- `TickWorker` 0x140d605ca: the worker's target must be within the radius.
- `TickWorkerSimple` 0x140d5ff93.
- `sub_140d61db0` 0x140d61ebc: builds the area bitmask.
- `UCI::vfunc2` 0x140d768ce: neighbour search, keeping buildings with distance <= query radius + their radius.
- `sub_140b273c0` 0x140b27481: the selection overlay. It reads component 0x304 and clamps the rectangle to the island bounds. So the circle drawn in game follows the getter. **[confirmed 2026-12-29 (parent own piece, Job 170): radius = `0x140d5ca00(comp772)` = min(int(InfluenceRadius),30), else ModuleOwner block +0x80; bounds `maxX=i[r11+0x6c]`, `maxZ=q[r11+0x6c]>>32`; tile rect max(0,int(x-R)) .. min(maxX,int(loX+2R)) (same Z), style 0, grid 309 centre `{r3+0x40,r3+0x48}` radius float(R).]**

## Area grid

- Built in `sub_140d61db0` and in the productivity tick: a bitmask of side 2R+1, one bit per tile inside the circle `dx² + dz² <= R²` (with a half-tile offset when the building centre is not on a whole tile). **WRONG, 2026-12-29: the other way round, the half is added when the coordinate IS whole, x and z each on its own; see job 119 in ANNO1800-OBJECT-STATE-MAP.md.**
- Fields on the property: +0x48 grid, +0x50 width, +0x54 height, +0x58 row stride (32-bit words), +0x60 bits.
- It is sized from R, so there is no fixed grid limit; the work per tick grows with R².
- A tile is left out when it lies within a neighbouring free-area building's circle (`r_other² >= distance²`) and that building was placed first. — **WRONG, 2026-12-29 (job 119): same-type overlapping areas share a tile as `1/(1+cover)`; a higher-Prio different FreeAreaType takes the tile (lower areas skips it); equal/lower-Prio different types do not interact; "placed first" is not the rule (`q[obj+0x28]` compare is stored but not read for the count); see ANNO1800-OBJECT-STATE-MAP.md Job 119.** It decides one thing, read 2026-12-29: on a shared tile only the building with the lowest id lays the `AdditionalTreeProp` (0x140d5d7da, 0x140d5da93). **Confirmed WRONG "placed first" 2026-12-30 (job 230):** observer `0x140d76890` lists same-type (`FreeAreaType` equal or own `0xffff`) any distance ≤ R1+R2, or different type with Prio_other > Prio_own; tick `0x140d5d76a` skips tile iff other Prio > own; short `0x140d5d9d0 t36 = v163 + 1/v162` gives `1/(1+cover)`.

## Productivity (`sub_140d5ca40`, end of the function)

```
area%   = S * 100 / tiles in circle   # S = sum 1/(1+cover) over free land cells, added before tree tests; WRONG old line was "good tiles * 100 / tiles in circle" if good meant tree count +0x1c (job 119, 2026-12-29)
needed% = NeededAreaPercent (+0x14) + additive modifiers (sub_1422471d0, item effect 0x338) + arg15
if area% >= needed%: productivity = 1.0
elif area% > 0:      productivity = Min + (1 - Min) * area% / needed%     (Min = +0x18)
else:                productivity = Min
```
At +0x20 the tick also stores `needed% * asset[+0x38] * tiles / 10000`, probably the target tree count (INFERRED).

**Job 230(a) confirmed 2026-12-30 (re-read `0x140d5ca40` short/bytes, observer `0x140d76890`, `0x14060...`):** the formula above is PROVEN: `area% = t52 = v48*100/float(v315)` at `0x140d5df04` (`v315` = N, cells inside circle counted before tile tests); `min` branch at `0x140d5df04..31`: `>= needed_eff` keeps initial 1.0 (`0x140d5cac0`), else `Min=f[asset+0x18]` and `Min + (1-Min)*area%/needed_eff` when `area%>0`, else `Min`; special zero at `0x140d5dee0..defb`: `target==0 && good-tree count==0 && PlantTree(+0x3e)==0` → productivity `0`; `needed_eff = f34(0x1422471d0) + arg5`. `w = 1/(1+cover)` (`0x140d5d9d0 t36 = v163 + 1/v162`; `v162` starts 1 and increments per covering same-type area at `0x140d5d7fd`), `S += w`, added for every accepted free tile regardless of tree kind (wrong-kind tree does not reduce `area%`; it only fails good-tree count and is queued for cleanup if `CleanWrongTree +0x3d` and `PlantTree +0x3e` are on, `0x140d5dca7..dcef`); tree path uses `0x1408d3fa0` existence and `0x140402460` type `<=19`. Pre-count checks: land record `0x140afded0`, tile flag bit 0 `0x140aff4a0`, island grids `+0x70` bit 1 and `+0x88` bit 0, preview exclusion `arg6`, any building overlapping tile box (`0x140cb2780` query at `0x140d5d44a`, non-empty → skip tile), **streets**: if street-map cell byte nonzero, 64-byte record `+0x34` bit 2 (`IsGroundDecal`, from setting `+0x5e` via `0x140c68160`/`0x140c68465`) must be 1 to stay free → normal streets count taken, ground-decal streets/quays stay free (`0x140d5d306..32c`); overlap: higher-Prio different type skips tile (`0x140d5d76a`), same type increments cover (`0x140d5d7fd`), component 338 effect byte `+0x28 & 0x10` suppresses the cover increment (`0x140d5d576 → 0x140d5d7f2`, effect meaning UNKNOWN). Filter observer: same `FreeAreaType` or other `Prio > own Prio` and distance ≤ sum radii (`0x140d76890`). Default `MinProductivityFactor` when omitted, effect `+0x28 & 0x10` owner, and card literal `240`/`188` remain UNKNOWN.

## Workers (`TickWorker` state machine)

| State | Meaning |
|---|---|
| 0 | idle |
| 2 | target picked. Aborted (8) if the target is outside the bitmask or farther than the capped radius. With no tree there, plant one (5: "worker starts planting a tree"); with a tree, cut it (3: "worker arrived at tree"). |
| 7 | back home; waits 2000 ms, scaled by `sub_141fa95d0` |
| 8 | reset; waits WorkerPause (+0x30) |

Trip time, `sub_140d61390`: `InfluenceRadius / 0.3 * 1000 + 2000` ms. This uses the raw, uncapped radius, so a radius above 30 makes workers slower without enlarging the area. Radius 30 gives 102 s.
>
> **Job 211, confirmed 2026-12-30:** trip formula `InfluenceRadius/0.3*1000+2000 ms` (raw radius; R9=31999, R11=38666, R13=45333); `AdditionalTreePropPercent` default 0 and `0x140d61660` returns for `<=0`; 19 buildings use 4 Woodcutter classes + 2 SA FruitCollector classes, `MaxWorkerAmount` 2/3 and `AdditionalWorkerForForestation` 3/4/6/9 per asset; worker timings/routes/sequences and cycle tie in `docs/shared/fixes/animation-and-feedback.md` "Job 211".

## Tree props

`sub_140d61660` places a tree with a seeded-random chance, using `arg4` percent (probably AdditionalTreePropPercent), a random turn and a ±0.25 tile offset.

## Raising the cap

All five sites must change together. If only the getter changes, the neighbour-overlap check still uses 30 and areas double-count.
- Prefer an in-memory patch to editing the exe file: Ubisoft Connect may verify files, and `.xtext` suggests a code protector.
- Not tested in game.

## Whole-exe audit of InfluenceRadius (2026-12-13)

Method: scanned every code section of the exe on disk (byte-identical to the Binary Ninja database) for:
- calls to the data getter `sub_14202a690`, which hard-codes component 0x304, so it only returns FreeAreaProductivity data;
- every read of field +0x10 after such a call.

The getter is called 44 times; 22 of those calls read +0x10. PROVEN by disassembly:

**16 reads clamp to 30**, all `cvttss2si r,[rax+0x10]; cmp r,30; cmovl`:

| Patch RVA | Area |
|---|---|
| 0x260775, 0x2607a6, 0x260bc2 | session-manager code |
| 0xb256c2, 0xb256f5 | build mode, next to BuildCost.cpp |
| 0xd5ca2c | the radius getter |
| 0xd5caf5, 0xd5d6d3, 0xd5d706 | productivity tick |
| 0xd5e276 | free-area function 0x140d5e249 |
| 0xd5e697 | debug grid |
| 0xd60aa8 | worker target-tile pick |
| 0xd624d5, 0xd62508 | area build and neighbour overlap |
| 0xef9f4e | function 0x140ef9e40 |
| 0xf5fc953 | in the `.text1` section |

The first patch had only 5 of these 16. `tools/dev/anno_radius.exe` (Rust, `rust/research/src/bin/anno_radius.rs`, 2026-12-26) patches all 16, as `tools/dev/anno1800_radius_uncap.py` did: `--check` only looks, `--undo` puts the limit back, `--file <Anno1800.exe>` compares the exe on the disk without the game. All 16 fit the installed exe of 2026-12-26; not tried yet with the game running.

**6 reads have no 30 cap:**
- 0x140d613be: worker trip time (raw float).
- 0x140a6ac24: a −r..r loop near GameToolOneDataHelper.cpp; no clamp.
- 0x1420460b1 and 0x14204617e: `CToolOneDataLoader::FinalizeLoad` stores the largest InfluenceRadius of all assets as a float at loader +0x1550 / +0x1554. Uncapped.
- 0x1422470f5: the data copy constructor.
- 0x1418cd109: stores `(int)radius` as one BYTE at +0x150 of a per-asset info record. The record is in a GUID-keyed map, in code next to `AI/Units/Squad.cpp`, so it is probably AI planning (INFERRED). A byte holds at most 255, or 127 if read as signed. Its readers are NOT found yet, so a limit above 127 or 255 is OPEN.

Not covered:
- code that reads the radius through a copy (for example loader +0x1550, or the byte record);
- any check outside the getter path.

### Follow-up (same day)

- **Area rectangle, PROVEN.** The `.text1` site is `sub_14f5fc8d0`, reached through the stub `0x140d61590` from `UEU::vfunc2`, which sets the component up.
  - It writes the area rectangle to property +0xac..+0xb8: position ± `min(radius, 30)`.
  - So without this patch the area stays 30 even when everything else is uncapped.
  - The function contains `data_1588ddb97 ^= …`, which looks like protector or integrity code. This is the riskiest patch site.
- **Loader maximum, PROVEN uncapped.** +0x1554 is read by `0x1402603c0` and `0x1407b19d0` (AreaObjectManager.cpp area) only to widen a search rectangle.
  - `0x1402603c0` then calls `0x140260610`, a capped site, as its per-building check.
  - After patching, the search box and the per-building check agree.
  - +0x1550 has no reader outside the loader.
- **AI byte copy, still OPEN.** No direct reader was found:
  - node offset +0x150 and value offset +0x138 were both scanned in AI code;
  - every hit was a stack variable;
  - the shared getter `0x142850f20` is folded code used by many classes.
  - Radius ≤ 127 is safe whatever the reader does.
- **0x140ef9e40, PROVEN.** Builds a circular tile mask:
  - asks the object for component 0x304;
  - sizes a grid of (2r+1) tiles × 1 or 4 samples (4 for modes 1–5);
  - marks the cells with dx² + dz² ≤ r²;
  - checks each cell against island data.
  - Call chain: 0x140ed9390 → 0x140ef82d0 → 0x140ef8720. What the mask is used for is not traced yet.
- **0x140b25610, PROVEN.** A build-placement check:
  - for each free-area building in a list, it tests whether the placed tile is within r tiles (distance² ≤ r·r);
  - for each hit it reads a flag (0x10) on component 0x152.
  - The two capped reads are the two factors of r².
- With these, all 16 capped sites have a known role. One question is still open: the AI byte copy (safe up to 127).

### Follow-up 2

Binary Ninja stopped answering mid-session, so this pass used the exe file and capstone. The bytes are identical to the database.

- **0x140d5e180 = tile-changed handler, PROVEN** (the 0x140d5e249 site is a chunk of it, found through the unwind table).
  - Arguments: (x, z, tree type as an int16, flag).
  - It compares the tree type with the asset's FreeAreaType (+0x1c, read as an int16).
  - Both types are checked against the region table at +0x1144 (12-byte entries, types 0..0x13).
  - It then converts the tile into area-local coordinates, `r − pos + tile`, and updates the area bitmask at property +0x60.
  - Caller: `0x1407f00a0` (class `QKE`, virtual method 2). It walks a list of 12-byte tile events and passes on only those inside the area rectangle +0xac..+0xb8, which the `.text1` site computes.
- **Circular-mask caller.** `QNM` virtual method 47 (`0x140793df0`) calls `0x140ed9390` on its sub-object at +0x98, which leads to 0x140ef82d0 → 0x140ef8720 → 0x140ef9e40.
  - The class names are obfuscated.
  - Nearby strings belong to the feedback-unit system (unitClass, forceSpawnGUID, hideRadius).
  - So it is probably the visual worker layer (INFERRED).
- **AI byte copy.** The record map is at owner +0x48 (`sub_1418c7c70` → `sub_1418ccad0`). No read of the record's +0x150 / +0x138 byte was found in AI code at any operand size, so it is still OPEN. It is probably read only through struct copies. Radius ≤ 127 is safe.

### Follow-up 3: AI byte copy, search exhausted

- **The map is written in one place only.** `sub_1418f2c60` (insert or find) has a single caller, `sub_1418ccad0`, the writer.
  - Any other user would have to inline the FNV-1a lookup.
  - In AI code (0x14187xxxx–0x1418cxxxx), three functions besides the writer inline FNV and touch +0x50/+0x60/+0x78: `0x141877e50`, `0x1418a5ac0`, `0x1418b5a80`.
  - None of them reads the radius byte. Their +0x150 / +0x138 accesses are qword fields of other maps and stack slots.
- **The shared getter `0x142850f20` is a dead end.** It is a folded "return byte at +0x150" whose address is taken in 6 places, all UI data bindings (`isVisible`, `ShowLogsDisabled`, `NoItemsVisible`, `Ally…`). None is for this record.
- **Result:** no reader of the AI radius byte was found anywhere in the exe. Either the value is unused, or it is read only after the whole record is copied, which static offset search cannot follow.
  - This matters only for radius > 127. Keep mod values ≤ 127 to stay safe either way.

### Follow-up 4: layout proven by the parser; defaults

**`BBGH::vfunc1` (0x1422474a0) is the XML parser** of the FreeAreaProductivity data class `BBGH`. It reads every field by name into its offset, which PROVES the full layout:

| Offset | Field |
|---|---|
| +0x10 | InfluenceRadius (f32) |
| +0x14 | NeededAreaPercent (f32) |
| +0x18 | MinProductivityFactor (f32) |
| +0x1c | FreeAreaType (i16) |
| +0x20 | GrowingTime (time, 8 bytes) |
| +0x28 | MaxWorkerAmount (i32) |
| +0x2c | AdditionalWorkerForForestation (i32) |
| +0x30 | WorkerPause (time) |
| +0x38 | InitializeForestMinTreeAreaPercent (i32) |
| +0x3c | CutTree (u8) |
| +0x3d | CleanWrongTree (u8) |
| +0x3e | PlantTree (u8) |
| +0x3f | ShowCollectFeedback (u8) |
| +0x40 | WayTime (time) |
| +0x48 | AdditionalTreePropPercent (i32) |
| +0x50 | AdditionalTreeProp (wide string) |
| +0x58 | HideGrassInRange (u8) **[Job 179, confirmed 2026-12-29: reader `0x1422474a0` tag `0x14224776c`; consumer `0x140d61db0` sets terrain prop-grid mask `+0x1b8` over circle R<=30, ground-cover scatter skips visible share <0.33; 3 assets set 0; see "Job 179".]** |

- FreeAreaType is an index into a 20-name table at `data_1452d1fb0`; "[NONE]" gives −1. An unknown name keeps the previous value.
- **The parser has no clamp. InfluenceRadius is stored exactly as written in the XML.** The 30 cap exists only in the 16 code sites.
- **The constructors set no defaults.** Both 0x142246fe0 and 0x1422477f0 only set the vtable and owner; 0x1422477f0 copies every field from another instance. So an asset's values are a copy of the default or parent data, overridden by its own XML.

**Defaults** (`properties.xml`, `<FreeAreaProductivity>`):

| Field | Default |
|---|---|
| NeededAreaPercent | 60 |
| FreeAreaType | Lumberjack |
| GrowingTime | 480000 ms (8 min) |
| InitializeForestMinTreeAreaPercent | 20 |
| CutTree, CleanWrongTree, PlantTree, HideGrassInRange | 1 |

Not in the defaults, so 0 unless an asset sets them (INFERRED from "copy of default data"):
- InfluenceRadius
- MinProductivityFactor (so the productivity floor is 0)
- MaxWorkerAmount
- AdditionalWorkerForForestation
- WorkerPause
- ShowCollectFeedback
- WayTime (template FreeAreaBuilding sets 10000)
- AdditionalTreePropPercent

Corrections to the earlier table:
- hunters and kilns get NeededAreaPercent 60 by default;
- PlantTree and CleanWrongTree are on unless an asset turns them off;
- the earlier InitializeForestMinTreeAreaPercent counts are asset overrides of the default 20.

### Follow-up 5: FreeAreaType names and the region Trees table

**FreeAreaType** is an index into the name table at `data_1452d1fb0`, PROVEN by reading it:

| Index | Name |
|---|---|
| 0 | None |
| 1 | Lumberjack |
| 2 | Hunter |
| 3 | Hunter2 |
| 4 | Coconut |
| 5 | Camphor |
| 6 | Citrus |
| 7 | LeafTrees |
| 8 | FirTrees |
| 9 | CypressTrees |
| 10–19 | Mod1 … Mod10 |

- "[NONE]" in XML gives −1.
- Mod1..Mod10 are unused slots reserved for mods.

**Region +0x1140 table = the Region asset's `Trees` array** (`BBOY::vfunc1`, 0x142364fd0, parses "RegionID", "Ambiente", "Trees"; `<DataSet>FreeAreaType</DataSet>`).
- One 12-byte entry per FreeAreaType:
  - +0x1140: GUID, the tree prop to plant;
  - +0x1144: Prio, where "trees with higher prio steal tiles from low prio tree farms";
  - +0x1148: PlantPercent, the "percent of grid that will be filled with trees".
- The free-area code indexes it as `type*12 + 0x1144` for Prio. The tile-change handler 0x140d5e180 skips the update when either the building's type or the tile's tree type has Prio ≠ 0.

Game data (4 regions, from assets.xml):
- Lumberjack, Hunter and Hunter2 share one tree GUID per region. PlantPercent is 80 in two regions, 50 in one and 40 in one.
>
> **Job 209, confirmed 2026-12-30:** hunter rows re-read against extracted `assets.xml`: 1010558 R11 Hunter W2 A9 P10000 CutTree0; Arctic 112667 R11 Hunter W2 A6 P10000 Init%5 CutTree0; 112673 R13 Hunter2 W2 A6 P10000 Init%5 CutTree0; 116034 R11 Hunter W2 A6 P10000 Init%5 CutTree0. Their `FactoryBase/FactoryOutputs` `CycleTime` 60/60/90/15 s are NOT read by hunter feedback code (hunters walk out on their own; see "Job 209" in `docs/shared/fixes/animation-and-feedback.md`).
- Coconut, Camphor and Citrus have Prio 1, 2 and 3, with PlantPercent 100 (Camphor 50 in one region). These are the only types with Prio.
- LeafTrees, FirTrees and CypressTrees have PlantPercent 60 down to 10 and no Prio.
- **No region has Mod1–Mod10 entries.** A mod that uses those types needs a Region `Trees` entry (tree GUID, PlantPercent), or nothing gets planted. INFERRED from GUID 0 / PlantPercent 0.

### Follow-up 6: how Prio and PlantPercent work (PROVEN by disassembly)

**PlantPercent**, in the area build of the productivity tick (0x140d5dc24):
- For each tile in the area:
  ```
  h = hash(seed*0xB0BF + (x<<16) + z) % 100    // Jenkins-style mix; seed = CGameSetup.GameSeed at [[0x1462d5b88]-8]+0x30+0x94 [Job 163, confirmed 2026-12-29]
  if PlantPercent == 100 or (PlantPercent > 0 and h < PlantPercent):
      set tile bit in the tree-slot bitmask (property +0x60)
  elif tile is free and PlantTree and CleanWrongTree:
      push the tile to the free-tile list (property +0x70)   // workers clear trees from these
  property +0x68 += 1                                         // tiles counted
  ```
- The tree pattern is deterministic: the same map seed and tile always give the same answer. With 80 %, about 4 in 5 tiles are tree slots; the rest are kept clear.

**Prio:**
- The productivity tick loads its own type's Prio (`type*12 + 0x1144`) and PlantPercent (+0x1148).
- A tile already owned by another type is counted only when that type is the same, or when the other Prio is not higher (`cmp eax,[rsp+0x70]; jle`).
- In the neighbour search (`UCI::vfunc2`, 0x140d7690e), a building of another type takes a tile only if its Prio is higher than the tile's (`cmp edx,[rbx+0x20]; jle skip`). FreeAreaType −1 (None) and the same type are always allowed.
- In-game data: Citrus (3) beats Camphor (2), which beats Coconut (1), which beats every Prio-0 type (lumberjack, hunter, trees). Higher-priority plantations take tiles from lumberjacks; lumberjacks never take tiles from them.

## Anno 1800 street occupancy in a working area

**PROVEN, confirmed 2027-01-01, files (Codex desktop, Astra, Extra High).**
The free-area scan in 0x140d5ca40 reads the street cell. A zero byte continues
at 0x140d5d332. Otherwise 0x140d5d308 indexes the street table with a 64-byte
stride (`8B CA 48 C1 E1 06`). The test at 0x140d5d315
(`0F B6 54 01 34 C0 EA 02 F6 D2 80 E2 01`) skips the tile at 0x140d5d32c
when bit 2 of record+0x34 is **clear**. A set bit passes this check only.
Other blockers may still exclude the tile.

Trace that bit from the IsGroundDecal string. Street reader 0x1420eb540
calls slot 3 at 0x1420eb572 (`FF 50 18`). In table 0x1452c16f0 this is
0x1420eb310. It copies the parent's byte at +0x5e at 0x1420eb3b6
(`0F B6 47 5E 88 43 5E`). Without a parent, 0x1420eb49f zeroes EDI
(`33 FF C6 43 10 00`) and 0x1420eb4f2 clears the eight bytes at +0x58
(`48 89 7B 58 48 89 7B 60`). **Correction, shows (Codex desktop, Astra, Extra High),
2027-01-01.** At 0x1420eb855 the code loads the IsGroundDecal name.
The call at 0x1420eb85f (`E8 2C C5 F8 FD`) reads it into +0x5e
(`4D 8D 46 5E`). Street record builder 0x140c68160 takes its
low bit at 0x140c68446 (`41 0F B6 46 5E 24 01`), shifts it twice while
adding railway and road flags, and stores the combined byte at 0x140c68465
(`88 55 2B`, record starts at rbp−9 per 0x140c68532).

`rust/files/src/quay_1800/streets.rs` exposes the result by GUID through
`Streets::blocks_work_area` for callers assembling the street tiles used
by `shared_ground::worked` and `areas::in_scene`. The reader merges asset
inheritance and checks the executable before using the absent-tag default.
Unknown GUIDs and unsupported flag values give no answer. Of 72 installed
street records, 34 block and 38 pass this gate. Roads 101308 and 101309,
railway 1010136 and crossing 1010165 block. Quay 100446 and rails under a
building 1010584 pass. Even the same CFG can block (117729) or pass (117730).
A street tile need not have cart traffic. This check does not establish
grass suppression, visible tree removal, street drawing or Anno 117 behaviour.
