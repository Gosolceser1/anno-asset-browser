# ANNO 117 — engine settings and quality appliers (Anno117.exe + the 117 archive)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. The settings documents — PROVEN, and a different schema from 1800](#1-the-settings-documents--proven-and-a-different-schema-from-1800)
- [2. The settings object in Anno117.exe — PROVEN anchors, layout UNKNOWN](#2-the-settings-object-in-anno117exe--proven-anchors-layout-unknown)
- [3. Viewer status — PROVEN by the run log](#3-viewer-status--proven-by-the-run-log)
- [3b. The Options screen and engine.ini (2026-12-26)](#3b-the-options-screen-and-engineini-2026-12-26)
- [3c. What each graphics level changes — installed exe (2026-12-26)](#3c-what-each-graphics-level-changes--installed-exe-2026-12-26)
- [4. UNKNOWN (tried)](#4-unknown-tried)
- [5. Next steps](#5-next-steps)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> **Address provenance (2026-11-30 correction).** The shipped Anno117.exe is **packed**: its on-disk
> section table maps data at addresses that differ from the image Binary Ninja analyzes (view_1). Code
> instruction addresses from the raw scan resolved to real BN functions, but *data* addresses did not, so
> every string/global address in this note is now taken from **BN**, and UTF-16 strings (which BN does not
> index) are marked as such instead of carrying a byte-scan address. `tools/annore/bn/bn_string_addr.py`
> (new) prints exact BN string addresses.


Game: **Anno 117 - Pax Romana**. Anno 117 only. Labels: **PROVEN**, **INFERRED**, **UNKNOWN**.

## 1. The settings documents — PROVEN, and a different schema from 1800

117 ships both ladders under the `data/base/` content root (the 117 layout:

```
4,386 B  data/base/config/engine/enginesettings/default.xml
4,393 B  data/base/config/engine/enginesettings/extended.xml
```

The structure is **not** Anno 1800's (evidence: the shipped file, read 2026-11-30):

```
<EngineSettings><ViewDistance>
  <LODAreas>        <LOD0>0.250000</LOD0> <LOD1>0.057000</LOD1> <LOD2>0.015000</LOD2> <LOD3>0.004500</LOD3> <LOD4>0.000000</LOD4> </LODAreas>
  <LODMinDistances> <LOD0>0.000000</LOD0> <LOD1>5.000000</LOD1> <LOD2>10.000000</LOD2> <LOD3>15.000000</LOD3> <LOD4>20.000000</LOD4> </LODMinDistances>
  <QualityLevel0>
    <ViewDistance>450</ViewDistance> <ObjectViewDistance>375</ObjectViewDistance>
    <ClusterStartDistance>180</ClusterStartDistance> <ClusterViewDistance>400</ClusterViewDistance>
    <TerrainCacheSizeFactor>1.05</TerrainCacheSizeFactor> <DClusterCacheSizeFactor>1.2</DClusterCacheSizeFactor>
    <MinimumObjectSizeInPixels>16</MinimumObjectSizeInPixels>
    <FadeDistanceMultiplier>120</FadeDistanceMultiplier>
    <LODBias>0.180000</LODBias>
    <LODDistances> <LOD0>0</LOD0> <LOD1>0</LOD1> <LOD2>40</LOD2> … </LODDistances>
  </QualityLevel0>
  … QualityLevel1..4
```

117-only fields (all PROVEN present in the file, absent from the 1800 default.xml):

- **`LODAreas`** — LOD screen-area fractions `0.25 / 0.057 / 0.015 / 0.0045 / 0`, global (not per tier);
- **`LODMinDistances`** — `0 / 5 / 10 / 15 / 20` world metres, global;
- **`FadeDistanceMultiplier`** — 117's name for the per-tier prop fade multiplier (1800's key is
  `PropFadeDistanceMultiplier`);
- **`LODBias`** — per tier (`0.18` at level 0).

The per-tier keys that 117 shares with 1800 (`ViewDistance`, `ObjectViewDistance`,
`ClusterStartDistance`, `ClusterViewDistance`, `TerrainCacheSizeFactor`, `DClusterCacheSizeFactor`,
`MinimumObjectSizeInPixels`, `LODDistances`) carry **different values** (e.g. min object size 16/15/14/
13/12 px, 1800's file starts at 12).

## 2. The settings object in Anno117.exe — PROVEN anchors, layout UNKNOWN

| item | evidence |
|---|---|
| `CEngineSettings` name (ASCII, **`0x14555f918`**; `0x1451e3a70` is the **Anno 1800** address, see `ANNO117-STRING-VA-CROSSCHECK.tsv`) | assigned by the object **constructor `sub_1422a6be0`** (`0x1422a6be0..0x1422a6d60`): stores vtable `.?AVzWrprKlRgxUJmSrueegNVsnN::vftable`, builds a std::string at `+0x8` and copies `"CEngineSettings"` into it (`lea rdx,[0x14555f918]` at `0x1422a6c6c`), then initialises containers at `+0x28`/`+0x30` — **PROVEN**. The object is **0x258 bytes** (`operator new(0x258)` in `sub_1422b51e0`, the only caller), which is itself called from the device/adapter setup `sub_140465bb0` (see `ANNO117-ENGINE-MAP.md` §2). The earlier note's "destructor `sub_1422a6c60`" was a mid-function address of this constructor — corrected |
| `TextureQuality` (ASCII, **`0x1456a3938`**) | three occurrences (settings key, JSON schema); two code refs: insn `0x142beb7ea` in `sub_142bead30`, insn `0x1439e4434` in `sub_1439e3b80` — the quality option accessor lives there; which one maps the option to a level is UNKNOWN |
| JSON field schema in the image | ASCII JSON read from the shipped file: `{"name":"TerrainQuality","type":"int","isOptional":true}, {"name":"TextureQuality","type":"int","isOptional":true}, {"name":"TimeInAutoPilot",…}, …` alphabetically ordered, with `"type":"int|string|long"` and `isOptional` — PROVEN text; **no code reference found** (it is parsed/looked up by name at runtime) |

`TerrainQuality` and `TextureQuality` being `int` optional fields in that schema is the only evidence
found about their type; the actual level arithmetic (e.g. 2 − option as in 1800's applier) is **UNKNOWN**
for 117 — no applier function was identified.

**WRONG for Texture**, Drawing (Codex desktop, Astra, Extra High), 2027-01-02.
The former labels are outdated. See [Texture in Anno 117](#texture-in-anno-117)
for the current setter and consumers, superseding item 1 of section 5.

## 3. Viewer status — PROVEN by the run log

`EngineQualitySettings` (viewer) parses the shared keys and prints the 117 ladder correctly for them.
From the 117 run (island `celtic_island_3rdparty_trader_01`, 2026-11-30):

```
quality  Low       view 450 obj 375 cluster 180/400  dcluster 1.2  terrain 1.05  minpx 16  fade×?  LOD 0/0/40/110/375
quality  Medium    view 500 obj 425 cluster 200/450  dcluster 1.3  terrain 1.15  minpx 15  fade×?  LOD 0/20/40/130/425
…
```

- **`fade×?`** — the viewer looks for `PropFadeDistanceMultiplier`; 117 names the field
  `FadeDistanceMultiplier`, so the per-tier prop fade multiplier is **not read** for 117 (status
  **MISSING** for that field).
- `LODBias`, `LODAreas`, `LODMinDistances` are not parsed at all (the viewer's `LOD bias -0.3` line is a
  viewer value, not the shipped `0.18`) — **MISSING**.
- The document path does resolve: the viewer printed the 117 tier values, so the profile's
  `config/engine/enginesettings/default.xml` is prefixed correctly for the 117 `data/base/` layout.

**WRONG for current Rust**, Drawing (Codex desktop, Astra, Extra High), 2027-01-01.
Both MISSING parser statements above describe the earlier viewer. See
[View Distance in Anno 117](#view-distance-in-anno-117) for the active consumer.

## 3b. The Options screen and engine.ini (2026-12-26)

From the user's own screens of the game, beside the user's engine.ini. Only the pairs that were seen; the other numbers are open.

| On the screen | Shown | In engine.ini |
|---|---|---|
| Texture Quality | High | Custom.Texture 2 |
| Lighting Quality | Very High | Custom.Lighting 3 |
| Shadow Quality | Ultra High | Custom.Shadow 4 |
| Water Quality | Very High | Custom.Water 3 |
| Object Quality | Ultra High | Custom.Object 4 |
| View Distance | Ultra High | Custom.ViewDistance 4 |
| Terrain Quality | High | Custom.Terrain 2 |
| Raytracing | High (GI+Reflections) | Custom.Raytracing 3 |
| Crowds (Low to Ultra High) | Ultra High | Custom.FeedbackQualityLevel 4 |
| Upscaling (Off, DLSS, XeSS, FSR) | NVIDIA DLSS | Upscaling.Upscaling 1 |
| DLSS Super Resolution (Ultra Performance to Quality, DLAA) | Quality | Upscaling.DLSS 3 |
| DLSS Model (CNN, Transformer) | CNN (Legacy) | Upscaling.DLSSModel 0 |
| DLSS Ray Reconstruction | Off | Upscaling.DLSSRayReconstruction 0 |
| Frame Generation / DLSS Frame Generation | DLSS / 2x | FrameGen.FrameGeneration 1 / DLSSFrameGenMode 3 |
| NVIDIA Reflex Low Latency | On | FrameGen.Reflex 1 |

Anti-Aliasing is grey and says TAA while DLSS is on; the file has AA 0. The 120 pictures a second on these screens include the
made ones of 2x: it is no measure for a viewer that draws each picture itself in full size.

## 3c. What each graphics level changes — installed exe (2026-12-26)

Read in the installed `Anno117.exe` (SHA-256 `4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`).
Every address in this section is of that build. The same numbers were read earlier in the analysed build
(`data-loading-speed.md`, "Quality settings and limits"); the mapping functions below are complete, including fields
the earlier note did not name. **PROVEN** from the instructions unless marked.

### From a chosen level to the renderer's values

- `rd3d::CRenderEngine::UpdateEngineSettings` (`0x1422baed0`) calls `0x1422a9320`, which jumps to `0x14a1e3be0`.
  `0x14a1e3be0` copies the new settings over the renderer's live settings (`[0x1472e71b0]`), compares old and new
  per group, sets changed-group bits in `+0x250`, and at `0x14a1e3e18` calls `0x1422aa410`. `0x1422baed0` then
  gives the changed-group mask to the manager slots `+0xa8` and `+0xb0`.
- `0x1422aa410` (1,221 bytes) writes derived values for Object (`+0x74`), AA (`+0x6c`), Raytracing (`+0x7c`),
  Water (`+0x58`) and Texture (`+0x68`). It calls `0x1422a96c0` for ViewDistance (`+0x78`),
  `0x1422a9ae0` -> `0x14a1e7bf0` for Lighting (`+0x5c`), `0x1422a9f20` -> `0x14a1ebad0` for Shadow (`+0x60`) and
  `0x1422aa1e0` -> `0x14a1ed400` for Terrain (`+0x64`).
- The raw level bytes of the live settings block are `+0x58` Water, `+0x5c` Lighting, `+0x60` Shadow, `+0x64`
  Terrain, `+0x68` Texture, `+0x6c` AA, `+0x74` Object, `+0x78` ViewDistance and `+0x7c` Raytracing. All field
  offsets in this section are of that block.
- The shadow manager receives its whole copy at `0x1425e2da0`: settings `+0x160` -> manager `+0x1d8` (`0x1425e2dd6`),
  `+0x180` -> `+0x1f8` (`0x1425e2de6`) and qword `+0x190` -> `+0x208` (`0x1425e2df6`).

### Shadow — input `+0x60`; written by `0x14a1ebad0` (protected part)

Every level also writes word `+0x160 = 1` (bytes `+0x160 = 1`, `+0x161 = 0`), dword `+0x174 = 0`, and
float `+0x178 = 0.25`.

| Shadow level | `+0x16c` / `+0x170` map | `+0x17c` parts at most | `+0x180` reach | `+0x164` LOD step | `+0x168` word | `+0x188` bytes | `+0x194` |
|---:|---:|---:|---:|---:|---:|---|---:|
| 0 | 2048 | 2 | 200 | 2 | `0000` | `00 00 00 00` | 0 |
| 1 | 2560 | 2 | 250 | 2 | `0001` | `00 00 00 00` | 1 |
| 2 | 3072 | 3 | 300 | 1 | `0101` | `01 01 00 01` | 1 |
| 3 | 4096 | 4 | 400 | 1 | `0101` | `01 01 01 01` | 1 |
| 4 | 5120 | 4 | 500 | 1 | `0101` | `01 01 01 01` | 1 |

- `+0x16c` and `+0x170` are both written with the same map-size number (`0x14a1ebc2e` / `0x14a1ebc35`).
  `+0x17c` is the maximum number of sun-shadow parts and `+0x180` their reach. `+0x164` is the shadow LOD offset
  for config kinds 1 to 5 and 8 (plants); other kinds keep offset 0. `+0x188` is the volume master byte and
  `+0x189` those of config kinds 4 and 6 (`ANNO117-OPTIMIZATION-MAP.md`, "VolumePartition"); the earlier note
  names `+0x18a` for all objects, and `+0x188` as the fog-part switch; `+0x18b` and `+0x168` are not named here.
  The fog-part read is now also seen in the installed code: at `0x1425e581f` `cmp byte ptr [r15+0x200],0`
  tests the copied byte (settings `+0x188` in manager `+0x1f8..`) and `0x1425e5829 inc ecx` adds one part when
  the count is at least two.
  In `0x142626c90`, with `+0x188` set, `0x142626e76` computes `al = (config kind +0x38 == 4 || == 6)`, then
  `0x142626e89..0x142626ea4` sets `VolumePartition = 1` when `+0x18a != 0` or (`+0x189 != 0` and `al == 1`).
  `r12b` is 0 there (r12d zeroed at `0x142626d06`, incremented only per written copy at `0x142626f9a`), so the
  compares are plain non-zero tests, not the record counter. Per Shadow level: 0 and 1 (`+0x188=0`): partition 0 for
  all, no extra fog part; level 2 (`+0x188=1,+0x189=1,+0x18a=0`): partition 1 only for trees (4) and rocks (6);
  levels 3 and 4 (`+0x188=1,+0x189=1,+0x18a=1`): partition 1 for all objects. Max shadow parts are then 2/2/4/5/5
  (the extra part is counted at `0x1425e5829` when `+0x188=1`). In the shipped
  `data/shaders/fx/model_culler.fx:203`: `if (!obj.VolumePartition && cShadowVolumetricCascade &&
  i == cUsedShadowPartitions - 1 && i != 0) continue;` — zero leaves the object out of the last shadow part.

**WRONG maximum counts above**, Drawing (Codex desktop, Astra, Extra High),
2027-01-02. The ordinary limits **including** the extra part are **2/2/3/4/4**.
The increment comes before the clamp. Confirmed on the current Anno 117 build.

1. `0x14a1e3d76–3d79` (protected part, `8B 47 20 89 43 60`) copies input
   +0x20 to +0x60. The protected part Shadow writer in this heading reads
   it at `0x14a1ebb09` (protected part, `8B 51 60`). Its paired map writes
   above are in the protected part. Offline runs with each level 0 to 4 in
   +0x60 reproduced the five rows, including map edges, reach and +0x188 bytes.
2. `0x1425e2dd6–2dee` copies 32 bytes at settings +0x160 to manager
   +0x1d8, then 16 bytes from +0x180 to +0x1f8. Thus manager +0x1f0
   is the 0.25 step, +0x1f4 the row maximum M and +0x200 the volume flag.
   Find `C5 FC 11 81 D8 01 00 00`. The count starts at one. If renderer
   byte +0x3bc differs from one, `0x1425e56ea–56f1` skips the calculation.
   Otherwise for the nonnegative input X in xmm0 at `0x1425e5802`, take
   N = ceil(X / step). Increment N if N ≥ 2 and the volume flag is set.
   Then take min(max(1,N), M) at `0x1425e582b–583c` (unsigned compare,
   `3B C8 44 0F 47 F0`). For example, N = 3 on level 2 becomes 4 then 3.
   At `0x1425e5840–5856` nonzero global dword `0x14746f5c0` replaces this
   result, then a set manager byte +0x968 forces M. Their origins and the
   upstream calculation of X were not checked here.
3. Confirmed the +0x188 gate and kinds 4/6 branch above. At `0x142626d06`
   r12d receives r9d, cleared at `0x142626cec`. Search for the paired +0x18a
   and +0x189 tests at `0x142626e89–6e99`. The installed shader in
   shaders.rda still checks VolumePartition on line 203.
4. **Viewer.** `split.rs::count` applies the ordinary clamp. At level 2
   `split.rs::is_drawn` excludes the entire last part when count exceeds
   one, and `sun_parts.rs` skips its draw callback. The kinds 4/6 exception
   is MISSING there. Six tests across `shadow_parts` and `plant_shadows_117`
   passed, including installed level rows and the other-game guard. No
   GPU visibility or override parity claim.

**Which object qualifies for the last part.** Confirmed 2027-01-02 by Drawing
(Codex desktop, GPT-6, effort unknown, user label Astra Extra High). The earlier
“zeroed at `0x142626d06`” is imprecise. That instruction copies the zero as
described in point 3. The kind test needs a specific node in a chain.

- In the model copy builder, `0x142626e3d–e4e` starts the flag at zero and skips
  classification when settings byte +0x188 is clear. Otherwise the pointer at
  [rbp+0x57] starts the walk. At `0x142626e52–e74` stop when the virtual call
  at slot +8 returns 9, or a second call returns 0. Otherwise follow the node's
  pointer at +8 and repeat for a non-null link. No safe null fallback is
  established. Find `FF 50 08 83 F8 09 74 16` and `48 8B 5B 08 48 85 DB 75 DC`.
- At `0x142626e76–eb1`, K is the dword at that node +0x38
  (`8B 43 38 83 F8 06 74 09 83 F8 04`). For nonzero settings bytes denoted
  by B, the flag is `B188 && (B18a || (B189 && (K == 4 || K == 6)))`.
  Both kinds require B189 on the selective branch. The copy loop stores
  the flag at `0x142626f5c` (`44 89 45 9B`). Installed `shaders.rda`,
  `data/shaders/fx/model_culler.fx:203–205`, confirms the skip above.
  A set flag passes this particular test only. Other culling tests still apply.
- **Viewer gap.** Graphics → Shadow Quality → High (`Shadow` index 2, English
  labels from Shows' installed menu survey, row 20). `desk/graphics.rs` reloads
  this option. `daylight.rs` reads `Cut`, but `files/src/shadow_parts.rs` keeps
  only bytes +0x188 and +0x18a in `Last`. With game lighting, `shown.rs` calls
  `Renderer::cast_parts`. At this level `split.rs::is_drawn` prevents
  `sun_parts.rs::draw` from submitting **any** casters for part 1 of 2 or
  part 2 of 3 (zero based). A single part still draws. Studio lighting uses
  `Renderer::cast` and bypasses this decision. Changing Lighting quality
  does not supply the missing kind.
- Six CPU tests passed in `anno_files` (`shadow_parts`, `plant_shadows_117`,
  including installed levels in both games). Anno 117 level 2 returned map
  edge 3072, maximum 3, whole last part true and takes-all false. **UNKNOWN**
  how to resolve that node for each viewer draw, including mounted objects,
  or whether the earlier tree/rock names cover every instance. No file-name
  or material classification follows from the walk. Per-caster submission,
  the complete upload path and a visible GPU difference remain unverified.

- `+0x194 = 1` from level 1 up is the switch of the screen-space/contact shadows (the earlier note's "every
  Shadow level but the lowest").
- Level-4 evidence: `0x14a1ebb64 mov r8d,1400h` (5120), `0x14a1ebb6a` writes float `43FA0000h` (500) to
  `+0x180`; `0x14a1ebb4a` writes `+0x188 = 01010101h`; the map is stored at `0x14a1ebc2e`.

### Object — input `+0x74`; written by `0x1422aa410`

| Object level | `+0xbc` int, scattered props kept % | `+0xc0` float, GPU prop spacing | `+0xc4` byte, smaller particle target |
|---:|---:|---:|---:|
| 0 | 50 | 3.0 | 1 |
| 1 | 60 | 2.5 | 1 |
| 2 | 70 | 1.8 | 1 |
| 3 | 85 | 1.4 | 0 |
| 4 | 100 | 1.0 | 0 |

- `+0xbc` is the percentage kept of the thinnable prop kinds (grass, bushes, trees, plants, water); `+0xc0` is the
  spacing factor of GPU-generated props (larger: fewer); `+0xc4 = 1` draws particles into a target of factor 0.5
  instead of 1 (INFERRED: half width and height). These meanings are from the earlier decode; the writes and
  numbers above are re-read in the installed exe (`0x1422aa44d` loads 1.0, `0x1422aa455 mov edx,64h` for level 4).
- **The second reader of the Object level is `0x143c2abd0` in the installed exe (PROVEN, 2026-12-26).** The older
  note's address `0x143c27560` is of the analysed build: in the installed exe it lies inside `0x143c26f80` (the
  effect-move function) and does not read the settings. The new function copies the five floats at `0x146326cb0`
  (`0.3, 0.5, 0.75, 0.85`; `0x143c2acae`) and `1.0` from `0x146323cb0` (`0x143c2acbc`) to the stack (`[rsp+0x68]` ..
  `[rsp+0x78]`), reads the active preset object `[0x1472E6638]`:
  - `0x143c2acd1 movsxd rcx,dword ptr [r8+44h]` (preset number 0 to 5), `imul rdx,rcx,1Ch`, then
    `0x143c2acd9 movzx ecx,byte ptr [rdx+r8+4Fh]` = record byte `+0x4F` = `+0x48 + 7` = Object level; clamped to 5
    (`0x143c2acdf..0x143c2aceb`).
  - At `0x143c2afb4..0x143c2affa`: `esi = min(ebp, esi)` (two counts, see below), then
    `xmm1 = float(esi) * table[ObjectLevel]`, rounded to a whole number (round nearest, ties away: `vroundps` and the
    0.5 test at `0x143c2afd9..0x143c2afeb`), and at least 1 when `ebp > 0` (`0x143c2afef..0x143c2affa`). The result is
    passed as the count argument `[rsp+20h]` to `0x143c2b170` (`0x143c2b017`).
  - What it multiplies: the number of effects placed on matching dummies for one entry of an effect list.
    `0x143c2abd0` walks 0x50-byte entries (`r14`, `[r14+0x1C]`/`+0x20` least/most, `+0x24` ScaleWithObjectSize,
    `+0x18` word): the least grows with the object area / 9 when `+0x24` is set (`0x143c2adb5..0x143c2addb`), a random
    count between least and most is drawn (`0x143c2ade8`), then `esi` is the number of matching dummies (name and the
    orientation test against `0.707` at `0x143c2af72`), capped by the drawn count. The scaled number is handed to
    `0x143c2b170`; what it did not place (`sub esi, eax` at `0x143c2b01c`) goes to `0x143c2b7a0`. An entry whose word
    `+0x18` is 1 skips the dummy matching and the factor and calls `0x143c2b7a0` with the full count
    (`0x143c2adf2..0x143c2b023`). So at Object level 0 only 30 % (rounded, at least 1) of the matching dummies get
    these effects; at level 4 all of them.
  - Callers of `0x143c2abd0` (all installed): `0x1437370e0` (called by
    `rdgs::CPropertyIncidentInfectable::TryStartInfection` `0x1437348d0`; calls at `0x1437371ce`, `0x143737337`) =
    the fires of an incident; `0x1437b6e70` (from `0x143736230`, the incident state with the texts "Active Infection",
    "Stop Infection") = the same for a running infection; `0x143731d40` (from `0x14372ccf0`); `0x143701aa0` (from
    `0x143701f40`); `0x143da0c30` (from `0x143d9ec20`); `0x143e654e0` (from `0x143e65470`); and
    `0x143e20bf0` = `rdgs::CParadeFeedbackHandler::AddPropsToBuilding` (0x143e20c9b; called for
    `events::BuildingDecorationAddedEvent`), where the same count rule limits the decoration props of a parade.
  - Left over: what `0x143c2b170` and `0x143c2b7a0` place in each of their two branches was not read further; the
    functions `0x143701aa0`, `0x143731d40`, `0x143da0c30`, `0x143e654e0` have no name in the exe and were not followed
    up.

### Object Quality in the installed Anno 117 build

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
PROVEN for the following operands and branches. The Object table above matches all five
renderer cases. The last two output fields affect separate passes. The percentage is
an input to a threshold, not the fraction guaranteed to survive.

1. **Selection and change notification.** See [Crowds](#crowds-in-anno-117) for
   the preset reader. Record byte 7 is Object. The stores from `0x14ecbeb03`
   through `0x14ecbeb8a` (protected part, switch in the Crowds section) give 0, 1, 2, 3, 4,
   then 2 for initial Custom. The renderer update calls the jump at `0x1422a9320`
   from `0x1422bb216` (`E8 05 E1 FE FF`). In the protected part,
   `0x14a1e3cab–3cb3` compares incoming +0x34 to live +0x74 and ORs 0x400 into
   live +0x250 if different. At `0x14a1e3d94–3d9d` (protected part), input
   dwords +0x34/+0x38 become live +0x74/+0x78. At `0x14a1e3e18` (protected part)
   the call enters the writer above. Its branch at `0x1422aa42b–4d9` sets
   +0xbc, +0xc0 and +0xc4. The last case also handles inputs outside 0–3.
   At `0x1422aa4fe–514` any changed result, including an unordered float
   comparison, can set 0x400 again. **Correction to the overview** (Drawing,
   Codex desktop, Astra, Extra High, 2027-01-01). When reached and R12B bit 0
   is set (`41 F6 C4 01` at `0x1422bb2b3`), two loops visit 49 manager slots
   each. The calls at `0x1422bb2eb/0x1422bb30f` use virtual +0xa8 then +0xb0
   on non-null managers and OR the returns into EBX. This does not establish
   that the changed mask is passed as an argument to either slot.
2. **Scattered props.** Find `0F AF 88 BC 00 00 00` at `0x142458389`.
   With A the page, M the pointer at A+0x10 and P the live +0xbc value,
   `T = u32(u32[M+0x20] × P) / 100` with unsigned integer division. Both
   `0x14245846e` and `0x142458611` pass T as argument 4 to `0x14245b610`.
   There `0x14245b639–647` tests `(1 << kind) & 0x33c` with kind at prop+0x38.
   A clear test keeps the prop. Kinds 4 and 5 can be kept before thinning.
   The bit grid at A+0x210 and A+0x517 switch at `0x14245b661–710` matter.
   On the hash branch use X,Z truncated from the floats at position +0,+8.
   The wrapping unsigned 32-bit operations at `0x14245b723–854`, with XOR
   written ^ and logical right shifts, reduce to

   ```
   repeat 4 times in order
       X += (Z*16 - 0x5cbece94) ^ ((Z >> 5) - 0x37fec15c) ^ (Z - 0x61c88647)
       Z += (X*16 - 0x526f8883) ^ ((X >> 5) + 0x7e95761e) ^ (X - 0x61c88647)
   ```

   At `0x14245b857–875`, reject if T = 0 or (Z mod 101) > T. A return of 1
   skips the build branch. One installed `117 run 0x14245b610` check with
   `rcx=@a rdx=@b r8=@c r9=0,70,100 b+0=1:f32 b+8=2:f32 c+0x38=2:i32`
   returned 1, 0, 0. This is separate from the following grid. No direct
   viewer application verified for T.
3. **Generated props.** Find `GenerateDynamicProps` at `0x1425c70b9`.
   The call at `0x14245edcd` passes the layer as argument 7, skipping a
   nonpositive radius or empty entry span at `0x14245ed90–da2`. The three
   layers advance by 0x30 to 0x90 at `0x14245efdf–fed`. At
   `0x1425c72de–7345` the multiplier V starts at 1 and becomes f32[M+0x24]
   when the pointer M at argument 3 +0x10 exists. With C the live +0xc0,
   the f32 calculations and writes through `0x1425c7470` are

   ```
   radius = (C × layer.Radius) × V                  output +0x2dc
   dx = radius + radius                            output +0x2e8
   dz = ((sqrt(3) × 0.5) × dx) × 0.75             output +0x2ec
   count = ceil((rectMax − rectMin) / (dx,dz)) + 1 output +0x2e0, per axis
   limits = (ThresholdMin, ThresholdMax) / 255     output +0x2f0, +0x2f4
   ```

   The installed `data/base/config/engine/prop_sets.xml` lines 1319–1381
   give ls_heartlands_01 Large, Medium and Small (radius, min, max) as
   (1,100,255), (0.5,50,150), (0.5,0,255). The installed
   `data/shaders/fx/prop_generate.fx` lines 283–337 guard thread indices
   by count. For each nonnegative axis take u = rectMin / spacing and
   start = uint(u) − 1 only for positive exact integers, otherwise uint(u).
   With row = startZ + threadZ, x = startX × dx + radius + (row odd ? radius : 0)
   + threadX × dx and z = startZ × dz + radius + threadZ × dz. Then
   x += (Rand(x,z) − 0.5) × radius, z += (Rand(z,updated x) − 0.5) × radius.
   Reject points outside [rectMin, rectMax). Radius also enters terrain slope
   sampling (lines 383–386). In `files/src/small_plants.rs`, OF_117 reads only
   the highest case at `0x1422aa455` (`BA 64 00 00 00 C7 83 C0 00 00 00`).
   Layer reach lacks V. The points loop expands a range on both sides in f64.
   `app/src/land.rs` calls that path, so matching type names alone cannot
   enable Object Quality. UNKNOWN source and lifetime of M+0x20/+0x24.
4. **Particle targets.** Find `RT_PARTICLE_DEPTH` at `0x1425a5555`. In
   `0x1425a54cb–5518` both descriptor factors start at 1 and change to 0.5
   when +0xc4 is set. The second pair at `0x1425a5605–60d` also receives 0.5
   on this path. At `0x1425a46aa–6d2` the selector becomes 9 plus bit 6
   of the byte at RBX+0xc when the flag is set or R13D = 6, otherwise 7
   plus that bit. Additional tests at `0x1426341c1` and `0x14263452a` skip
   branches when clear (find the live pointer then `80 B8 C4 00 00 00 00`
   or `44 0F B6 A0 C4 00 00 00`). UNKNOWN final target dimensions, formats
   and complete pass dispatch. No viewer binding demonstrated.
5. **Effect counts.** The old `0x143c27560` falls inside a different routine.
   Find the current reader by `42 0F B6 4C 02 4F` at `0x143c2acd9`.
   The five floats and scaling above are confirmed at `0x143c2acae–acc4`
   and `0x143c2afb4–affa` for valid levels. **Correction** (Drawing, Codex
   desktop, Astra, Extra High, 2027-01-01). With entry word +0x18 equal
   to 1, `0x143c2adf2–df7` skips straight to the second call with the
   original count. Otherwise the first call at `0x143c2b017` gets the
   scaled count (even zero matches can request one if the drawn count is
   positive). The check at `0x143c2b6e1` compares progress with that count.
   Subtract the returned number, then `0x143c2b01e–023` **skips** the
   second call for word zero. Only a nonzero word can forward a remainder to
   `0x143c2b03f`. Its callee tests for zero at `0x143c2b7be–7c8`. UNKNOWN
   remaining placement branches, emitted identities and out-of-range index 5.
   No Rust consumer of this separate level demonstrated.

Viewer status MISSING as a selectable 117 Object control in `app/src/desk/graphics.rs`.
Before wiring it, resolve both multipliers, refresh cached land and effect allocations
and verify particle targets. No mixed-game extrapolation or visual equivalence claimed.

### Lighting — input `+0x5c`; written by `0x14a1e7bf0` (protected part)

The two tables are the same function and the same call: the first is the numeric/SSAO record, the second the
switches. A dash means that branch does not write the field; the constructor `0x1422a7d10` values are given in
brackets where they differ.

| Lighting level | `+0x148` SHADER_AA_SAMPLES | `+0x198` SSAO on | `+0x19c` float | `+0x1c8` | `+0x1cc` | `+0x1d0` | `+0x1d4` | `+0x1d8` | `+0x200` |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 1 | 0 | — [2.0] | — [8] | — [4] | — [4] | — [1] | — [1] | — [0] |
| 1 | 2 | 1 | — [2.0] | 6 | 2 | 2 | 2 | 0 | — [0] |
| 2 | 4 | 1 | 4.0 | 8 | 4 | 4 | 2 | 1 | 1 |
| 3 | 4 | 1 | 4.0 | 8 | 4 | 4 | 1 | 1 | 0 |

The old notes name the `+0x1c8..+0x1d8` numbers as SSAO directions, steps, kernel/blur and an adaptive flag
(level 3: 8 directions, 4 steps, kernel 4; level 2 the same; level 1: 6 / 2 / 2), and `+0x19c` as the radius
input (4.0 at levels 2 and 3).

**Who reads the numbers of Lighting and Texture (PROVEN, installed exe, 2026-12-26).** The settings are the object that `[0x1472E71B0]` points to
(made by 0x1422a7d10, stored at 0x1422a80d7). Another object, `[0x1472E7298]` (made by 0x14adcab70, stored at 0x14adcadbe), has fields at the same offsets:
0x142566255 reads that one, so it says nothing about the settings.

- `+0x1d4` divides the size of the **shade in corners**. 0x1425f5530: across = (width - 1 + n) / n, down the same way, and (own + 3) >> 2 for the 16 slices. The
  buffer cbSSAOGlobal is filled for that smaller size (0x1423d7e30 gets +60h of the pass, its +8 and +0Ch). With n above 1 the shader gets the word
  SSAO_USE_DOWNSAMPLING, and always SSAO_DOWNSAMPLE_FACTOR = n (0x1425f63ed); at the end one more pass, "SSAO Upsample" (csAOUpsample, 0x1423d70bc), makes it as
  large as the picture. So it has full size at level 3 and half size at levels 1 and 2. Also read at 0x1425f5dfa, 0x14af4ad03 (thread groups) and 0x1423d69c0.
- `+0x200` is the size of the **mirror of the water** as a shift: 0x1425231b7 copies it to +1B0h of the pass, 0x142525979 to +15Ch, the sixth number of cbSSR
  (`ssr.fx`), cSSRDownscale. Full size at level 3, half size at level 2; levels 1 and 0 have no mirror (`+0x1fc`).
- `+0x1e8` (level of **Texture**: 0 at the best, then 1 and 2; written at 0x1422aa857) goes to the streaming of textures, 0x142400030
  (`rd3d::CTextureStreaming::UpdateEngineSettings`). What may lie in memory: 1536, 650 or 500 MiB; on a card with more than 8 GiB besides (memory - 8 GiB) / 10, 20
  or 40. Three small numbers follow it: +16C8h = 5, 4, 3 and +16CCh = 2, 3, 4 limit how many sizes finer and coarser than its place a texture may get in one
  step (0x142400a2f), and while memory is short every texture above 4 KiB gets coarser by up to +16CCh sizes, but not beyond size +16D0h = 5, 6, 7 (0x142401987).
  With upscaling on, it also moves the sharpness: (log2(drawn / shown) - (1 - 0.5 * level)) * [+524h] (0x142564f9f, 0x142565022). **[Job 245, confirmed 2026-12-31: this is the K=3 branch of cbPerFrame writer `0x142564bd0` (`q[R+0x88]`); K=4 has the same formula with ratio `i[R+0x3f4]/i[R+0x3fc]` (refute fix); `cUpscaleMipBias` at `cbPerFrame+0x5c` (constants.fxh:74), writer stores `f[arg1+0xdc]` at `0x14256508e`; K=1 adds `+1e-5`, K=2 drops level term; see rendering-and-materials.md Job 245.]** So the level opens **no smaller
  files**, unlike in Anno 1800.

**Qualification**, Drawing (Codex desktop, Astra, Extra High), 2027-01-02.
The extra allowance has three further gates. See [Texture in Anno 117](#texture-in-anno-117)
for the mode 2 correction and mip limits within a file.

| Lighting level | `+0x140..143` bytes | `+0x143` pass | `+0x144` | `+0x145` | `+0x1ec` | `+0x1ed` | `+0x1ee` | `+0x1fc` |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | `1 0 0 0` | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| 1 | `1 0 0 1` | 1 | 0 | 1 | 0 | 0 | 0 | 0 |
| 2 | `1 1 0 1` | 1 | 0 | 1 | 0 | 0 | 0 | 1 |
| 3 | `1 1 1 1` | 1 | 1 | 0 | 1 | 0 | 1 | 1 |

- In `0x142583590` the bytes select shader definitions through `0x1425daf20` and `0x1425dade0`:
  `+0x141 = 1` adds `ENABLE_LOCAL_SHADOWS`, `+0x144 = 1` adds `SHADOW_VOLUME_DAMAGE`, `+0x1fc = 1` adds
  `ENABLE_SSR`, `+0x1f3 = 1` adds `ENABLE_RAYTRACED_REFLECTIONS`, `+0x1f4 = 1` adds `ENABLE_RTAO`,
  `+0x1f5 = 1` adds `ENABLE_RTGI`. `+0x148` is `SHADER_AA_SAMPLES`. In `0x1425bddc0` a **zero** byte adds the
  `DISABLE_...` definition: `+0x1ec = 0` adds `DISABLE_LSAO_SAMPLING`, `+0x1ee = 0` adds
  `DISABLE_LSSO_SAMPLING`, and `+0x1ed = 0` adds `DISABLE_GLOBAL_ILLUMINATION_PROBES` (it is 0 at every
  Lighting level). `+0x140` is 1 at every level, so `DISABLE_CLUSTERED_SHADING` is removed at every level.
- `+0x143` is 0 only at level 0; it switches the pass the earlier note calls the bloom/lens-flare downsample and
  rebuild (`0x1425879f0` there, **INFERRED**).
- `+0x145` is 1 at levels 0, 1 and 2 and 0 at level 3. It is also set to 0 whenever the AA level (`+0x6c`) is not 0.
  The earlier note identifies it as the env manager's temporal fog/cloud mask (`EF_TEMPORAL_ACCUM_FOG`).
- If AA is off (`+0x6c = 0`), `+0x148` is forced to 1 after the level branch. The user's `AA 0` therefore makes
  all four Lighting levels use `SHADER_AA_SAMPLES = 1`.
- Lower levels do not write every field: in particular `+0x144` is only written by level 3, and `+0x19c`, `+0x1c8`,
  `+0x1cc`, `+0x1d0`, `+0x1d8`, `+0x200` are left alone by level 0. Whether another step resets them when the
  player lowers a level was not traced.

**Lighting recheck, Drawing (Codex desktop, Astra, Extra High), 2027-01-02.**
Confirmed the numeric level writes above. **WRONG** to treat every switch
in the second table as a write or to call AA 0 off. The latter is the
single-sample path with temporal AA in the viewer. The table describes the
branch before overrides with initially clear switch bytes.

1. In the protected part, `0x14a1e3d70–3d73` copies input +0x1c to +0x5c
   (`8B 47 1C 89 43 5C`). The protected part Lighting writer above tests
   zero, then subtracts one and branches for the other three levels at
   `0x14a1e7c44–7ca2` (protected part, `45 85 C0 0F 84 F5 00 00 00`).
   The constructor zeroes bytes +0x140 through +0x145 at `0x1422a7ed3–7edd`
   and sets +0x19c to 2 at `0x1422a7fa4` (`C7 87 9C 01 00 00 00 00 00 40`).
   Levels 0 and 1 write a word at +0x140 and a byte at +0x143, leaving
   +0x142 untouched. Levels 2 and 3 write all four bytes. Only 3 writes
   +0x144. Levels 0 and 1 leave +0x19c and +0x200 untouched.
2. `0x14a1e7d88–7dc1` (protected part, find `83 79 6C 00 75 0C`)
   sets +0x148 to 1 when +0x6c is zero, otherwise clears +0x145. If
   +0x1f0 is nonzero, clear +0x1ec and +0x1ee and, only if +0x1f3
   is also nonzero, clear +0x1fc. The shader setup reads +0x141, +0x1fc
   and +0x144 at `0x142583849`, `0x1425838f9` and `0x142583b95`
   (byte loads from the settings pointer in `0x142583590`). Macro
   output and permutations were not independently checked here.
3. The size consumer `0x1425f555e–5587` (find `45 8B 81 D4 01 00 00`)
   uses integer `(dimension − 1 + n) / n`, then `(result + 3) >> 2`,
   with n from +0x1d4. Offline runs of the Lighting writer with +0x6c
   set to 2 gave +0x148 = 1/2/4/4, +0x198 = 0/1/1/1 and n = unchanged/2/2/1.
4. **Viewer.** Seven tests in `anno_files` modules `occlusion`,
   `smooth_shine`, `mirror_rules` and `lamp_shadow_117` passed, including
   installed inputs. The two cross-game level tests exercised all four
   117 levels. Rust selected radius 2/2/4/4, mirrors and local shadows
   at levels 2 and 3, positive probe strength only at 3 and one shine sample
   at AA 0. These independently selected rows do not verify preservation
   of previous settings across changes. No GPU, history or ray-tracing
   equivalence was tested. No viewer implementation of the +0x142/+0x144
   state transitions was established.

### Anti-Aliasing — input `+0x6c` (PROVEN, 2026-12-26)

0x1422aa52e turns level 0 into `+0x13d` = 1 (deferred: surfaces first, one light for each pixel; the menu calls it TAA) and levels 1, 2, 3 into `+0x13c` = 1
(forward) with `+0x13e` = 1, 2, 3. When bit 7 of `+0x250` says that it changed, 0x1422bb248 hands `+0x13e` to slot 44 of the render device (`[0x1472E7210]`,
table 0x145571c50): 0x14236b9c0 takes the record of that number from the list at +70h of the device, and its +20h is the number of samples (+294h). Slot 43,
0x14236b8b0, fills that list with 1, 2, 4 and 8, without asking the card. So the levels are TAA, 2x, 4x and 8x MSAA, as the menu says. Slot 42 (more than one
sample) adds MSAA_ENABLED to the shaders (0x1425da1d5).

### Raytracing — input `+0x7c`; written by `0x1422aa410` at `0x1422aa5ca`

| Raytracing level | `+0x1f0` | `+0x1f1` | `+0x1f2` | `+0x1f3` reflections | `+0x1f4` RTAO | `+0x1f5` RTGI | `+0x1f8` dword |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 | 0 | 0 | — [0] |
| 1 | 1 | 0 | 0 | 0 | 0 | 1 | 1 |
| 2 | 1 | 0 | 0 | 0 | 0 | 1 | 2 |
| 3 | 1 | 1 | 1 | 1 | 0 | 1 | 3 |
| 4 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |

- `+0x1f0` is the master ray-tracing byte (1 for levels 1 to 4). `+0x1f1` and `+0x1f2` are 1 at levels 3 and 4
  (0 at 0 to 2). The earlier note identifies level 4 as the path tracer (`0x1425a9930` in that build); the
  bytes that make level 4 different in the installed writer are then `+0x1f3 = 0`, `+0x1f5 = 0`, `+0x1f8 = 0`.
  `+0x1f3` is
  `ENABLE_RAYTRACED_REFLECTIONS`, `+0x1f4` `ENABLE_RTAO` and `+0x1f5` `ENABLE_RTGI` (`0x142583590`).
  `+0x1f4` is 0 at every level: no preset turns RTAO on.
- `+0x1f8` is the value of the shipped shader define **`RTGI_QUALITY`**. `0x14251e667` loads the dword and
  stores it in its ray-trace info at `+0x10`; `0x14251f184` hands `+0x10` to `0x14253fa90`, which at
  `0x14254e7fe` builds the string `RTGI_QUALITY` and appends the number (`0x14254e80d..0x14254e81a`). In the
  shipped `data/shaders/fx/raytrace_gi.fx` lines 15–57: `1` uses `RT_MODEL_AVERAGE_ALBEDO`, `RT_NO_SECONDARY`,
  distance 8, force-opaque; `2` shades the sun and emissive, secondary trace divisor 2, distance 8, river;
  `3` shades the sun, point and spot lights and emissive, traces decals/cloth/river, secondary trace divisor 1,
  distance 24; `0` (level 4 / path tracing in the writer) selects none of those three blocks. So Raytracing
  levels 1, 2 and 3 are RTGI qualities 1, 2 and 3; level 4 drops RTGI (`+0x1f5 = 0`) and its quality is 0.
- Level 3 therefore is RTGI + traced reflections; levels 1 and 2 are RTGI only; level 4 turns RTGI and traced
  reflections off; the earlier note calls it path tracing. 3b measured only `Raytracing 3` = High
  (GI+Reflections); the screen names of the other numeric levels are not in that table.
- After the ray block, the Lighting function applies the overlaps: if `+0x1f0 != 0` (any level 1–4) it clears
  `+0x1ec` and `+0x1ee`, i.e. LSAO and LSSO sampling are disabled while ray tracing is used. If `+0x1f3 != 0`
  (level 3) it also clears `+0x1fc`, so `ENABLE_SSR` is off. This was the earlier note's "ray tracing instead
  of the baked lookups"; with the installed code the exact conditions are those two tests.

### Who reads each number (asked of the installed exe, 2026-12-26)

All places that take the settings through their global pointer: `anno_research 117 global 0x1472E71B0 <offset>` for every offset. It follows the register
only for 400 bytes behind the load, so a place that got the pointer as an argument is missing, and one behind a call can be a false hit: look at the code
before you use a row. Copies of whole blocks are left out.

| field | read at | written at (beside the levels) |
|---|---|---|
| `+0x50` | 0x1422bb357 (in 0x1422baed0), 0x14a1e3c48 (in 0x14a1e3be0) |  |
| `+0x54` | 0x14a1e3c50 (in 0x14a1e3be0) |  |
| `+0x58` | 0x1424df9fc (in 0x1424df920) |  |
| `+0x60` | 0x1422c0087 (in 0x1422bf5e0), 0x1422c0191 (in 0x1422bf5e0) |  |
| `+0x70` | 0x1422b859f (in 0x1422b8330), 0x1422bb272 (in 0x1422baed0), 0x1422c019b (in 0x1422bf5e0), 0x1423693b0 (in 0x1423690c0) |  |
| `+0x74` | 0x142572d01 (in 0x142572cd0), 0x14257507e (in 0x142574d90), 0x1425c39df (in 0x1425c2cc0), 0x14aecd34c (in 0x14aecd330) |  |
| `+0x7c` | 0x142408985 (in 0x142408960), 0x14240d07c (in 0x14240cf50), 0x142584135 (in 0x1425840d0), 0x1425aab26 (in 0x1425aaa80), 0x1425d6676 (in 0x1425d6610) |  |
| `+0x80` | 0x1422b54e4 (in 0x1422b54b0), 0x1422b5584 (in 0x1422b5550), 0x1422bc6f0 (in 0x1422bc600), 0x1422c0091 (in 0x1422bf5e0), 0x142303f7c (in 0x142303ee0), 0x14231512a (in 0x1423150f0), 0x14235bf57 (in 0x14235bf10), 0x14240db9f (in 0x14240db80), 0x142468b83 (in 0x142468ae0), 0x14246f82c (in 0x14246f6b0), 0x14246f98f (in 0x14246f6b0), 0x14246fbfb (in 0x14246fbc0), 0x14246fd2b (in 0x14246fbc0), 0x1424838e3 (in 0x1424836d0), 0x14251ed4c (in 0x14251ed20), 0x142520a06 (in 0x1425203c0), 0x142522857 (in 0x142522820), 0x1425253ee (in 0x142525300), 0x142564d5d (in 0x142564bd0), 0x142564e13 (in 0x142564bd0), 0x14258284f (in 0x1425827a0), 0x142582a02 (in 0x1425827a0), 0x1425a73d5 (in 0x1425a7320), 0x1425b4dfa, 0x1425b4e57, 0x1425b5134 (in 0x1425b50d0), 0x1425b7ce9 (in 0x1425b7ca0), 0x1425b8ced (in 0x1425b8cd0), 0x1425e5f0f (in 0x1425e5e50), 0x142602bdf (in 0x142602b20), 0x142602c9c (in 0x142602b20), 0x14260e0cb (in 0x14260e040), 0x142644ac5 (in 0x142644a80), 0x142644bf0 (in 0x142644bb0), 0x142644e6b (in 0x142644e20), 0x14264506d (in 0x142644e20), 0x142645446 (in 0x1426452c0), 0x1426470ee (in 0x142647080), 0x1426474fd (in 0x1426474a0), 0x142648fe8 (in 0x142648d60), 0x1426491b4 (in 0x142649160), 0x1426493e4 (in 0x142649160), 0x14264963d (in 0x1426494b0), 0x1426498b7 (in 0x142649880), 0x14264d9e0 (in 0x14264d960), 0x14264dd06 (in 0x14264d960), 0x14264de3d (in 0x14264d960), 0x14264deca (in 0x14264d960), 0x14264e333 (in 0x14264e0d0), 0x14264e95e (in 0x14264e610), 0x142652b40 (in 0x142652b10), 0x1426547a2 (in 0x142654790), 0x14265484b (in 0x142654840), 0x142654a20 (in 0x142654a10), 0x14a4628a4 (in 0x14a462870), 0x14af33926 (in 0x14af33880), 0x14afb2564 (in 0x14afb2530) |  |
| `+0x84` | 0x14240d036 (in 0x14240cf50) |  |
| `+0x88` | 0x14240d042 (in 0x14240cf50) |  |
| `+0x8c` | 0x14240d050 (in 0x14240cf50) |  |
| `+0x90` | 0x14240850b (in 0x142407b70), 0x14adf1952 |  |
| `+0x92` | 0x14adf195f |  |
| `+0x94` | 0x14240898b (in 0x142408960), 0x14240d082 (in 0x14240cf50), 0x14251e6e1 (in 0x14251e640), 0x1425651e9 (in 0x142564bd0), 0x142583f33 (in 0x142583d30), 0x1425aaadc (in 0x1425aaa80), 0x14adf197d |  |
| `+0x96` | 0x14adf19c2 |  |
| `+0x98` | 0x142369b43 (in 0x142369af0), 0x14236d6fb (in 0x14236d6e0), 0x14adf1993 |  |
| `+0x9a` | 0x14adf19b3 |  |
| `+0x9c` | 0x142369b5b (in 0x142369af0), 0x14236d713 (in 0x14236d6e0) |  |
| `+0xa0` | 0x1422c009e (in 0x1422bf5e0), 0x142369bc1 (in 0x142369af0), 0x14236d76c (in 0x14236d6e0) |  |
| `+0xa4` | 0x142366a23 (in 0x1423669e0), 0x142366a41 (in 0x1423669e0), 0x142369452 (in 0x1423690c0), 0x14240cf79 (in 0x14240cf50) |  |
| `+0xa8` | 0x142369472 (in 0x1423690c0), 0x14240cf90 (in 0x14240cf50), 0x14240d144 (in 0x14240cf50), 0x14240e64b |  |
| `+0xac` | 0x14240cffd (in 0x14240cf50), 0x14240d150 (in 0x14240cf50), 0x14240e62b |  |
| `+0xb0` | 0x1422c00ab (in 0x1422bf5e0), 0x14240a35d (in 0x14240a2a0), 0x14240d00b (in 0x14240cf50), 0x14240d15e (in 0x14240cf50) |  |
| `+0xb4` | 0x14259572a (in 0x1425956f0), 0x14259d377 (in 0x14259d330), 0x14259d3e1 (in 0x14259d3d0) |  |
| `+0xb8` | 0x1424b6242 (in 0x1424b60c0), 0x1424df011 (in 0x1424def40), 0x1426265ba (in 0x1426264b0) | 0x1422b8dd1, 0x1422b9877, 0x1422c0f1f, 0x1425c8330 |
| `+0xbc` | 0x142458389 (in 0x142458310) |  |
| `+0xc0` | 0x1425c7315 (in 0x1425c7080) |  |
| `+0xc4` | 0x1425a46aa (in 0x1425a44d0), 0x1425a54ec (in 0x1425a5360), 0x1426341c1 (in 0x142634120), 0x14263452a (in 0x142634410) |  |
| `+0xc8` | 0x1422c1580 (in 0x1422c0ae0), 0x142304888 (in 0x1423047c0), 0x14a2f3b1d (in 0x14a2f3b00) |  |
| `+0xd0` | 0x14231c516 (in 0x14231c490), 0x14234b469 (in 0x14234b1f0), 0x142352df3 (in 0x142352d10), 0x142465154 (in 0x142465080), 0x1424c6a15 (in 0x1424c67e0) |  |
| `+0xd4` | 0x1422e34fb (in 0x1422e33a0), 0x1423509b8 (in 0x1423506b0), 0x1423510d8 (in 0x142350ca0), 0x1424df05f (in 0x1424def40) |  |
| `+0xd8` | 0x14abf3ac2 (in 0x14abf38c0) |  |
| `+0xdc` | 0x142351477 (in 0x1423513b0), 0x14252fd8b (in 0x14252fd30) |  |
| `+0xe0` | 0x142352dfb (in 0x142352d10) |  |
| `+0xe4` | 0x1423514d2 (in 0x1423513b0), 0x14252fd97 (in 0x14252fd30) |  |
| `+0xe8` | 0x1423f1d6d (in 0x1423f1cf0), 0x1425ff0b0 (in 0x1425ff000) |  |
| `+0xec` | 0x14234da06 (in 0x14234d9d0), 0x142351b2b (in 0x142351b00), 0x14ae03e4d (in 0x14ae03e20) |  |
| `+0xf0` | 0x1422e35f6 (in 0x1422e33a0), 0x142326eff (in 0x142326ea0), 0x142350a1d (in 0x1423506b0), 0x14235113d (in 0x142350ca0), 0x142465166 (in 0x142465080), 0x1424df0e3 (in 0x1424def40), 0x14abf3ade (in 0x14abf38c0) |  |
| `+0xf4` | 0x1424b6150 (in 0x1424b60c0), 0x1424bcec2 (in 0x1424bccc0) |  |
| `+0xfc` | 0x1424b61db (in 0x1424b60c0), 0x1424bcc48 (in 0x1424bc960), 0x1425980be (in 0x142597ee0) |  |
| `+0x114` | 0x1424df026 (in 0x1424def40) |  |
| `+0x13c` | 0x1422b4367, 0x1422b4397, 0x1422b43c7, 0x1422b43f7, 0x1422b44a7, 0x1422b44d7, 0x1422b4525, 0x1422babfe (in 0x1422bab00), 0x14240d27c (in 0x14240d1d0), 0x142465a61 (in 0x142465080), 0x1424b5d7d (in 0x1424b5cb0), 0x1424dd720, 0x14251e670 (in 0x14251e640), 0x1425204bf (in 0x1425203c0), 0x142520cb5 (in 0x142520bc0), 0x142525338 (in 0x142525300), 0x14257f9a3 (in 0x14257f970), 0x1425a77b9 (in 0x1425a7550), 0x1425a77f7 (in 0x1425a7550), 0x1425a7852 (in 0x1425a7550), 0x1425a788c (in 0x1425a7550), 0x1425a93ba (in 0x1425a9210), 0x1425a93f5 (in 0x1425a9210), 0x1425a95ac (in 0x1425a9210), 0x1425a95f5 (in 0x1425a9210), 0x1425a9b97 (in 0x1425a9210), 0x1425a9bd2 (in 0x1425a9210), 0x1425aab2d (in 0x1425aaa80), 0x1425b310a (in 0x1425b30d0), 0x1425b385f (in 0x1425b37d0), 0x1425b3f16 (in 0x1425b3b90), 0x1425bbe21 (in 0x1425bbde0), 0x1425bc031 (in 0x1425bbff0), 0x1425bc241 (in 0x1425bc200), 0x1425bc441 (in 0x1425bc400), 0x1425bc63c (in 0x1425bc600), 0x1425bc82c (in 0x1425bc7f0), 0x1425da274 (in 0x1425d9eb0), 0x14264dd49 (in 0x14264d960), 0x14264e1c6 (in 0x14264e0d0), 0x14264e709 (in 0x14264e610), 0x142651e94 (in 0x142651d40), 0x1426772a0 (in 0x1426771b0), 0x14a4905d3, 0x14aa097f0 (in 0x14aa097e0), 0x14af3391d (in 0x14af33880) |  |
| `+0x13d` | 0x14252ddd2 (in 0x14252dce0), 0x142648d84 (in 0x142648d60), 0x1426523f1 (in 0x1426523d0), 0x142654f39 (in 0x142654ed0) |  |
| `+0x13e` | 0x1422bb248 (in 0x1422baed0), 0x1424650ae (in 0x142465080), 0x14251e80c (in 0x14251e640), 0x14251eeeb (in 0x14251ed20), 0x14251f1a7 (in 0x14251f0d0), 0x142584350 (in 0x1425840d0) |  |
| `+0x140` | 0x142585183 (in 0x142584ec0), 0x1425854b3 (in 0x142584ec0), 0x1425863a6 (in 0x142584ec0), 0x1425866cf (in 0x142584ec0), 0x142586756 (in 0x142584ec0), 0x1425867b4 (in 0x142584ec0), 0x14ae5a5b8 (in 0x14ae5a560) |  |
| `+0x141` | 0x142583849 (in 0x142583590), 0x14ae5a57f (in 0x14ae5a560) |  |
| `+0x143` | 0x142588b87 (in 0x142588b40) |  |
| `+0x144` | 0x142583b95 (in 0x142583590) |  |
| `+0x145` | 0x142571bea (in 0x142571620), 0x142572d2e (in 0x142572cd0) |  |
| `+0x148` | 0x1425da112 (in 0x1425d9eb0) |  |
| `+0x14c` | 0x14260d308 (in 0x14260d200), 0x14260d383 (in 0x14260d200) |  |
| `+0x150` | 0x1426111ff (in 0x142611140) |  |
| `+0x154` | 0x14260d61a (in 0x14260d5e0), 0x14260ee1d (in 0x14260ec30), 0x1426101ea (in 0x14260fd40) |  |
| `+0x158` | 0x142357c37 (in 0x142357a10), 0x14260c0ce (in 0x14260c0a0), 0x142610f04 (in 0x142610db0) |  |
| `+0x15c` | 0x1423f0589 (in 0x1423f0510), 0x1425d7267 (in 0x1425d7180), 0x14260d238 (in 0x14260d200) |  |
| `+0x15d` | 0x1422e3671 (in 0x1422e33a0), 0x142350902 (in 0x1423506b0), 0x142350fe3 (in 0x142350ca0), 0x1425d7270 (in 0x1425d7180), 0x14260d241 (in 0x14260d200) |  |
| `+0x15e` | 0x1423585ac (in 0x142358570), 0x14235894e (in 0x142358900) |  |
| `+0x15f` | 0x14260d22a (in 0x14260d200), 0x14260e1f2 (in 0x14260e190), 0x14afb86c8 (in 0x14afb8640) |  |
| `+0x160` | 0x1425e2dd6 (in 0x1425e2da0), 0x14af33894 (in 0x14af33880) |  |
| `+0x164` | 0x1425c3c41 (in 0x1425c2cc0), 0x14aecd3c2 (in 0x14aecd330) |  |
| `+0x168` | 0x1423f0645 (in 0x1423f0510), 0x1423f2590 (in 0x1423f2580) |  |
| `+0x169` | 0x1422ae6a7 |  |
| `+0x180` | 0x1425e2de6 (in 0x1425e2da0), 0x1425e3e62 (in 0x1425e3d70), 0x1425e4619 (in 0x1425e3d70), 0x14af338a4 (in 0x14af33880) |  |
| `+0x188` | 0x14257890a (in 0x142578770), 0x142626e45 (in 0x142626c90) |  |
| `+0x189` | 0x142626e92 (in 0x142626c90) |  |
| `+0x18a` | 0x142626e89 (in 0x142626c90) |  |
| `+0x190` | 0x1425e2df6 (in 0x1425e2da0), 0x14af338b4 (in 0x14af33880) |  |
| `+0x194` | 0x142481e12 (in 0x142481b60), 0x142481eac (in 0x142481e80), 0x142565ef9 (in 0x142564bd0), 0x1425e3851 (in 0x1425e3830), 0x14af338ff (in 0x14af33880) |  |
| `+0x198` | 0x1423d68ee (in 0x1423d68d0), 0x14256542e (in 0x142564bd0), 0x1425f5661 (in 0x1425f5630) |  |
| `+0x19c` | 0x1423d7f95 (in 0x1423d7e30) |  |
| `+0x1a4` | 0x1423d8048 (in 0x1423d7e30) |  |
| `+0x1a8` | 0x14adf18b0 | 0x14adf194b |
| `+0x1c0` | 0x1423d7fe0 (in 0x1423d7e30) |  |
| `+0x1c4` | 0x1423d8020 (in 0x1423d7e30) |  |
| `+0x1c8` | 0x1423d7b39 (in 0x1423d7aa0), 0x1425f6398 (in 0x1425f61b0) |  |
| `+0x1cc` | 0x1425f63a8 (in 0x1425f61b0) |  |
| `+0x1d0` | 0x1425f63b8 (in 0x1425f61b0) |  |
| `+0x1d4` | 0x1423d69c0 (in 0x1423d68d0), 0x1425f5561 (in 0x1425f5530), 0x1425f55de (in 0x1425f5530), 0x1425f5dfb (in 0x1425f5a50), 0x14af4ad03 (in 0x14af4abf0) |  |
| `+0x1d8` | 0x1423d7f8e (in 0x1423d7e30) |  |
| `+0x1dc` | 0x1423f1dc3 (in 0x1423f1cf0), 0x1425ff05c (in 0x1425ff000) |  |
| `+0x1e0` | 0x1425ff055 (in 0x1425ff000) |  |
| `+0x1e3` | 0x142600022 (in 0x142600000) |  |
| `+0x1e4` | 0x1423f9cac (in 0x1423f9c80), 0x1425ff827 (in 0x1425ff770) |  |
| `+0x1e5` | 0x1423ecc90 (in 0x1423ecc60), 0x1425ff86e (in 0x1425ff770), 0x1425ff8b3 (in 0x1425ff770) |  |
| `+0x1e6` | 0x1423e1e10 (in 0x1423e1d30), 0x1423e9fce (in 0x1423e9f10), 0x1423ecce1 (in 0x1423ecc60), 0x1423f0582 (in 0x1423f0510), 0x1423f5d63 (in 0x1423f5a30), 0x1423f6da4 (in 0x1423f6d30), 0x1423f9175 (in 0x1423f8470), 0x1425f8864, 0x1425ff0f5 (in 0x1425ff000), 0x1425ff8da (in 0x1425ff770), 0x1425ff933 (in 0x1425ff770), 0x1425ff967 (in 0x1425ff770), 0x14a8667a0 (in 0x14a866730), 0x14af72ddd (in 0x14af72c90) |  |
| `+0x1e8` | 0x142400058 (in 0x142400030), 0x142608130 (in 0x142608070) |  |
| `+0x1ec` | 0x14245398e (in 0x1424538a0), 0x14245621e (in 0x1424561e0), 0x1424d6052 (in 0x1424d6030), 0x1425654b0 (in 0x142564bd0), 0x1425bd96a (in 0x1425bd950), 0x1425be12c (in 0x1425bddc0), 0x14aebc6cf (in 0x14aebc660) |  |
| `+0x1ed` | 0x142456379 (in 0x1424561e0), 0x1424d6049 (in 0x1424d6030), 0x1425654ca (in 0x142564bd0), 0x1425bde07 (in 0x1425bddc0), 0x14aebc6c4 (in 0x14aebc660) |  |
| `+0x1ee` | 0x1425bd975 (in 0x1425bd950), 0x1425be39e (in 0x1425bddc0) |  |
| `+0x1ef` | 0x14234d9f2 (in 0x14234d9d0), 0x1423513d0 (in 0x1423513b0), 0x142351b17 (in 0x142351b00), 0x1423522d6 (in 0x142352290), 0x1424b04cf (in 0x1424b04a0), 0x1424d547e (in 0x1424d50f0), 0x1424d632c (in 0x1424d6310), 0x14256de90 (in 0x14256de80), 0x14256e0c0 (in 0x14256e0b0), 0x14abad7e4 (in 0x14abad7c0), 0x14adea361 (in 0x14adea340), 0x14adf1850 (in 0x14adf1840), 0x14adf21b5 (in 0x14adf2170), 0x14adf7c5e (in 0x14adf7c40), 0x14adfff55 (in 0x14adfff30) |  |
| `+0x1f0` | 0x1425c8246 (in 0x1425c8200), 0x1425c8d99 (in 0x1425c8d70), 0x1425d6648 (in 0x1425d6610), 0x14aed10c4 (in 0x14aed1080) |  |
| `+0x1f1` | 0x1425d6655 (in 0x1425d6610) |  |
| `+0x1f2` | 0x1425d6662 (in 0x1425d6610) |  |
| `+0x1f3` | 0x142359c73 (in 0x142359c20), 0x14251e6f9 (in 0x14251e640), 0x142520bef (in 0x142520bc0), 0x142582b0c (in 0x1425827a0), 0x142583992 (in 0x142583590), 0x142583e73 (in 0x142583d30), 0x14258413b (in 0x1425840d0) |  |
| `+0x1f4` | 0x1423d6923 (in 0x1423d68d0), 0x1425203f2 (in 0x1425203c0), 0x142565413 (in 0x142564bd0), 0x142582965 (in 0x1425827a0), 0x142583a4f (in 0x142583590), 0x142583db2 (in 0x142583d30) |  |
| `+0x1f5` | 0x1423d6930 (in 0x1423d68d0), 0x14251e733 (in 0x14251e640), 0x14251e7e5 (in 0x14251e640), 0x14251ee25 (in 0x14251ed20), 0x14251f1e0 (in 0x14251f0d0), 0x1425203fb (in 0x1425203c0), 0x142520436 (in 0x1425203c0), 0x14256541c (in 0x142564bd0), 0x14258296e (in 0x1425827a0), 0x142583afa (in 0x142583590), 0x142583dbb (in 0x142583d30) |  |
| `+0x1f8` | 0x14251e667 (in 0x14251e640) |  |
| `+0x1fc` | 0x1425838f9 (in 0x142583590), 0x142584144 (in 0x1425840d0), 0x14258415e (in 0x1425840d0), 0x1425b8cfa (in 0x1425b8cd0) |  |
| `+0x200` | 0x1425231b7 (in 0x1425230a0) |  |
| `+0x208` | 0x1426231e0 (in 0x1426231c0) |  |
| `+0x220` | 0x1424b61ff (in 0x1424b60c0), 0x1424bd040 (in 0x1424bccc0), 0x1424bd0b3 (in 0x1424bccc0) |  |
| `+0x250` | 0x1422bb23f (in 0x1422baed0), 0x1422bb266 (in 0x1422baed0), 0x1422bb290 (in 0x1422baed0), 0x142398c33 (in 0x142398c00), 0x142566c67, 0x142572ce0 (in 0x142572cd0), 0x142572cf5 (in 0x142572cd0), 0x142572d1e (in 0x142572cd0), 0x14259d3a9 (in 0x14259d330), 0x1425aad19, 0x1425da063 (in 0x1425d9eb0), 0x1425da1e9 (in 0x1425d9eb0), 0x1426036c2 (in 0x142603690), 0x14adf7c4e (in 0x14adf7c40), 0x14ae2fe8b (in 0x14ae2fe80), 0x14ae3e4db (in 0x14ae3e4d0), 0x14ae6aefd (in 0x14ae6aee0), 0x14aebc67b (in 0x14aebc660), 0x14aecd340 (in 0x14aecd330), 0x14aed1094 (in 0x14aed1080), 0x14af338c4 (in 0x14af33880), 0x14af338e4 (in 0x14af33880), 0x14af4e050 (in 0x14af4e040), 0x14af57660 (in 0x14af57650), 0x14af576ba (in 0x14af57650), 0x14afb0830 (in 0x14afb0820), 0x14afb085d (in 0x14afb0820) | 0x14a1e3bfe |
| `+0x254` | 0x14a1e3c62 (in 0x14a1e3be0) |  |

### Water and Terrain — what each level writes and who reads it (3e, DeepSeek, 2026-12-26, installed exe)

**Water — input `+0x58`, written inside `0x1422aa410` at `0x1422aa724..0x1422aa7c8`.** All four levels write the whole
block. Old values are saved at `0x1422aa716` (xmm2 = `+0x14C..+0x15B`, ecx = `+0x15C..+0x15F`) and compared at
`0x1422aa7c8..0x1422aa835`; any change sets bit 2 of `+0x250` (`0x1422aa847 or dword [rbx+250h],2`).

| field | level 0 | level 1 | level 2 | level 3 | written at |
|---|---:|---:|---:|---:|---|
| `+0x14C` float, planar reflection target scale | 0.5 | 0.5 | 0.5 | 1.0 | `0x1422aa7ac` (0.5), `0x1422aa74b` (1.0) |
| `+0x150` float | 16.0 | 16.0 | 16.0 | 16.0 | `0x1422aa724` (`41800000h`, every call) |
| `+0x154` dword | 0 | 1280 (`0x500`) | 1280 (`0x500`) | 1440 (`0x5A0`) | `0x1422aa7a6`, `0x1422aa781`, `0x1422aa76b`, `0x1422aa755` |
| `+0x158` dword | 16 (`0x10`) | 32 (`0x20`) | 64 (`0x40`) | 128 (`0x80`) | `0x1422aa799` (qword `+0x158 = 0x10`, `+0x15C = 0`), `0x1422aa78d`, `0x1422aa775`, `0x1422aa75f` |
| `+0x15C..+0x15F` bytes | 0 0 0 0 | 1 1 1 1 | 1 1 1 1 | 1 1 1 1 | `0x1422aa735` (`01010101h` when level != 0); level 0 keeps the qword zero of `0x1422aa799` |

Then `0x1422aa7bf` clears the word at `+0x15C` (both bytes `+0x15C` and `+0x15D` = 0) when renderer byte `+0x1F3`
(`ENABLE_RAYTRACED_REFLECTIONS`, Raytracing level 3) is set (`cmp byte [rbx+1F3h],sil`; `mov word [rbx+15Ch],si`).
The earlier note's "Ray tracing level 3 switches `+0x15C` off" is this word write; `+0x15E`/`+0x15F` stay 1.

Readers (from the "Who reads each number" table above; role read in the function around each site):

- `+0x14C`: `0x14260d200` at `0x14260d308` and `0x14260d383` stores it twice into the water reflection target record
  (`data/shaders/fx/water_reflection.fx`, `RT_REFLECTION_MAP_DEPTH`, `P_COLOR`, `P_DEPTH`): the size factor of the
  planar reflection targets.
- `+0x150`: `0x142611140` at `0x1426111ff` compares a screen-derived float (`min(w,1920) * min(h,1080)` fed through
  `0x142610900`) against it (`vcomiss xmm0, xmm8; jbe skip`) — a minimum-size threshold. **The branch after it (main chat,
  2026-12-26, PROVEN):** the square is divided into four of half its side (0x142611225 to 0x14261132c, the function calls itself
  four times; the numbers of the four go into the square at +0x10 to +0x1C), as long as it is larger than this on the screen AND
  its side is larger than `[ocean+0x64B18]` (0x142611217). So the ocean is a tree of squares, finer near the camera.
- `+0x154`: `0x14260d5e0` at `0x14260d61a` (called from `0x14260d200` only when `+0x15F != 0`): loads it into `r14d` and
  builds the `WaterManager.PhysicalWaveTmp` / `WaterManager.OceanFoamTmp` resources. Size of the physical-wave / foam
  maps (units not followed further). Other readers `0x14260ee1d`, `0x1426101ea` open.
- `+0x158`: `0x14260c0a0` (`OceanVB`/`OceanIB`) at `0x14260c0ce`: `n = value`, allocates `(n + 1)^2 * 8` bytes
  (`0x14260c0d5..0x14260c0f9`) and builds an `(n+1)`-by-`(n+1)` ocean grid. So the ocean mesh is 17, 33, 65 or 129
  cells a side. Other readers `0x142610db0`, `0x142357a10` open.
- `+0x15C` and `+0x15D`: `0x14260d200` at `0x14260d238..0x14260d248` builds the planar reflection target only when at
  least one of the two bytes is non-zero (so not at level 0, and not with Raytracing level 3). `0x1425d7180` at
  `0x1425d7267..0x1425d727d` sets dword `+0x1A4` of the object at `[rbx+0x20]` to `0x3F` when either is non-zero (and the
  device check `[0x1472E7210]` slot +8 is true). `0x1422e33a0` at `0x1422e3671` chooses id `0x0F` instead of `0x0B`
  (`cmovne edi,ecx`) when `+0x15D` is non-zero. `0x1423506b0` (`0x142350902`) and `0x142350ca0` (`0x142350fe3`, the cull
  of parts too far or too small) switch a flag (`cmovne esi,ebx`) when `+0x15D` is non-zero and object `+0x1A4` is not 0.
  `0x1423f0510` at `0x1423f0589` is another reader (not decoded).
- `+0x15E`: read at `0x1423585ac` (`0x142358570`) and `0x14235894e` (`0x142358900`), gated by renderer byte `+0x3C0`
  and bit `0x10` of `~[ctx+0x21C] & [ctx+0x218]`; the pass is not named in the code (no strings) and stays open.
- `+0x15F`: `0x14260d200` at `0x14260d22a` calls `0x14260d5e0` (physical wave and foam step) when it is 1.
  `0x14afb8640` at `0x14afb86c8` adds the shader define `PHYSICAL_WAVES_ENABLED` to `data/shaders/fx/water_ocean.fx`
  when it is 1. `0x14260e1f2` (`0x14260e190`) reads it too (open).
- `0x1424df920` (named in the queue as a Water reader) is only the settings printout: it walks the 10 level names at
  `0x146bdb240` and prints `" %hs: %d"` with `[settings+0x58+i*4]` (`0x1424df9fc`), nothing more.

**Terrain — input `+0x64`, written by `0x14a1ed400` (called from `0x1422aa1e0` after Shadow, `0x1422aa852`).**

| field | level 0 | level 1 | level 2 | level 3 | written at |
|---|---:|---:|---:|---:|---|
| `+0x1DC` float (mip / density bias) | 0.0 | -0.15 | -0.3 | -0.5 | `0x14a1ed50f` (0), `0x14a1ed4c4`, `0x14a1ed45d`, `0x14a1ed447` |
| `+0x1E0` word after the apply (dword before doubling) | 300 (`0x02000096`) | 300 (`0x03010096`) | 360 (`0x050200B4`) | 600 (`0x0802012C`) | constants at `0x14a1ed436..0x14a1ed506`; low word doubled at `0x14a1ed53c` |
| `+0x1E2` byte | 0 | 1 | 2 | 2 | high bytes of the same dword stores |
| `+0x1E3` byte | 2 | 3 | 5 | 8 | high bytes of the same dword stores |
| `+0x1E4` byte | `(old & C1) | 01` | `(old & C9) | 09` | `(old & D0) | 10` | `(old & D0) | 10` | `0x14a1ed4d0..4ef`, `4a8`, `47c` |
| `+0x1E5` byte | 0 | 0 | 0xC0 | 0xC0 | `0x14a1ed4e0/521`, `4b1/521`, `485/528` (final `& 0xC0`) |
| `+0x1E6` byte | `(old & CC) | 4C` | `(old & CE) | 4E` | `(old & EE) | 6F` | `(old & EE) | 6F` | `0x14a1ed4d7..519`, `493..4b8..519`, `467..519` |

- Level 0 writes `[+0x1E0] = dword [0x1566bb118] - 0x2F4CFF6A` (today `0x314D0000 - 0x2F4CFF6A = 0x02000096`); level 3
  writes `[0x1495796ac] + 0xD6B9290B` (today `0x3148D821 + 0xD6B9290B = 0x0802012C` mod 2^32). The low word is then
  doubled (`add r10w,r10w`): 150→300, 180→360, 300→600.
- Constructor `0x1422a7d10` (`0x1422a8038..0x1422a8065`): `+0x1DC = -0.3`, `+0x1E0` dword `0x050200C8` (word 200, byte
  +0x1E2 = 2, +0x1E3 = 5), `+0x1E4 &= 0xC0`, `+0x1E5 = 0xC0`, `+0x1E6 = (old & 0xBF) | 0x3F`. On a zeroed object the
  first apply therefore gives `+0x1E4 = 01/09/10/10`, `+0x1E5 = 00/00/C0/C0`, `+0x1E6 = 4C/4E/6F/6F`.
- Change detection compares the old qword `+0x1DC..+0x1E3`, the old dword `+0x1E4..+0x1E7` bit-wise
  (`0x14a1ed519..0x14a1ed629`); any change sets bit `0x20` of `+0x250` (`0x14a1ed62e or dword [rcx+250h],20h`).

Readers:

- `+0x1DC` and `+0x1E0` in `0x1425ff000` (`0x1425ff055..0x1425ff0d9`): number of layers of `BakedTerrainTexArray%hs`
  = `clamp(round(4^(-(bias + q)) * word[0x1E0] * float[settings+0xE8]), 80, 2048)`, where `bias = settings+0x1DC` and
  `q` comes from renderer byte `[0x14746F0C8]+0x3BD`: `+1.5` if it is >= 2, `+0.75` if it is 1, else 0
  (`0x1425ff064..0x1425ff0d9`; `powf` at `0x1425ff09e`, constants `80 = 0x50`, `2048 = 0x800`). Then
  `0x1425ff0f5 test byte [settings+0x1E6],10h` picks texture format id `0x2E` instead of `0x24` (bit 4 of `+0x1E6`,
  which the Terrain applier clears at every level — its writer is still UNKNOWN).
- `+0x1DC` in `0x1423f1cf0` (`0x1423f1dc3`): the other baked-terrain size: asks the renderer twice (slot `+0xD0`) for
  two whole numbers (`w`, `h`), `cap = float[settings+0xE8] * 2304000` (`0x146324700`), shrinks `h` by
  `sqrt(cap / (w*h))` when `w*h > cap`, `m = min(h, 1200)`, `base = 512 / m`; then `bias = settings+0x1DC + q` (same
  `q` from byte `+0x3BD`), result = `powf(2.0, -bias) * base`. So `+0x1DC` is a mip bias: factor `2^(-bias)`.
- `+0x1E2`: no reader found through the global pointer in the settings table; not traced.
- `+0x1E3` in `0x142600000` (`0x142600022`): stored into dword `[this+0x590]` (the work count of the update), or
  `0x270F` (9999) when byte `[this+0x5C4] != 0` (`0x142600029..0x142600031`). The function then walks the terrain
  list (`this+0x378..+0x380`), adds 1000 to `[obj+0x64]` and keeps a priority-sorted work list (`0x14260003b..`).
- `+0x1E4` in `0x1425ff827`: `(byte >> 3) & 7` is passed as the value of the shader define `TERRAIN_BAKED_TEX_SIZE`
  (`0x1425ff817 lea rdx,"TERRAIN_BAKED_TEX_SIZE"`, `0x1425ff83e call 0x142683610`): 0 at level 0, 1 at level 1, 2 at
  levels 2 and 3. The other reader `0x1423f9cac` is not decoded.
- `+0x1E5` in `0x1425ff770` (the terrain baked shader define builder, strings `TERRAIN_BAKED_TEX_SIZE`,
  `BUMP_ENABLED`, `NORMAL_ENABLED`, `PARALLAX_ENABLED`, `SELF_SHADOWING_ENABLED`, `TINT_MAP_ENABLED`, `GRIT_ENABLED`,
  `CAVITY_MAP_ENBLED`, ...): bit 6 (`0x1425ff86e test byte [rsi+1E5h],40h`) adds `BUMP_ENABLED` (levels 2, 3);
  bit 7 is tested as signed (`0x1425ff8b3 cmp byte [rsi+1E5h],0; jge skip`) and adds `PARALLAX_ENABLED` when negative
  (levels 2, 3), if layer byte `[rbx+35F]` is set and the device flag (`[0x1472E7210]` slot `+0x108`) is true.
  Layer bytes `[rbx+35D..0x365]` are the per-material switches, not settings.
- `+0x1E6` in the same function: bit 0 (`0x1425ff8da`) adds `SELF_SHADOWING_ENABLED` (levels 2, 3; needs layer byte
  `0x360`), bit 1 (`0x1425ff933`) adds `CAVITY_MAP_ENBLED` (levels 1, 2, 3; needs layer byte `0x363`), bit 3
  (`0x1425ff967`) adds `MATERIAL_DISPLACEMENT_MAPPING_ENABLED` (all levels; needs layer byte `0x365`). The byte is also
  read at `0x1425ff0f5` (bit 4, copy format) and at the many sites of the settings table (`0x1423e1e10`, `0x1423e9fce`,
  `0x1423ecce1`, `0x1423f0582`, `0x1423f5d63`, `0x1423f6da4`, `0x1423f9175`, `0x1425f8864`, `0x1425ff0f5`,
  `0x1425ff8da`, `0x1425ff933`, `0x1425ff967`, `0x14a8667a0`, `0x14af72ddd`); the rest are not decoded here.
- Still open for 3e: `+0x154` exact unit/use inside `0x14260d5e0`, `+0x15E`'s pass,
  `+0x1E2`'s reader, the writer of `+0x1E6` bit 4, and the readers named above as "open".

### What the viewer currently uses (source check, 2026-12-26)

The window "Graphics settings" (`rust/app/src/graphics.rs`, `desk/graphics.rs`) starts with what `engine.ini` says and keeps changes in the
program's own settings; the game's file is never written. Each reader asks `anno_files::quality::level(game, name)`; without one the best counts.

- **View Distance:** `quality::Reach::now` (`simpler.rs`, `least_size.rs`). `extended.xml` is not used.
- **Shadow** (table read again in the raw code by a second reader): `shadow_parts.rs` takes size, parts, reach and the four bytes at +0x188. The first, +0x188, is
  `cShadowVolumetricCascade`: settings +180h..+18Fh are copied to +1F8h..+207h of the shadow manager (0x1425e2de6), and with +200h one part more is counted
  (0x1425e581f). +0x18a lets everything into that last part (0x142626e89); with only +0x189, trees (kind 4) and rocks (kind 6) are drawn into it
  (PROVEN 2026-12-26; exact rule under "Shadow" above). The viewer currently draws nothing into it then when only +0x189 is set. The one-box fallback `SunMap` keeps its own 2048 map.
- **Lighting** (table read again too, it is right; besides, 0x14a1e7d8e sets +0x148 to 1 when Anti-Aliasing, +0x6c, is 0): counts, radius and the switch of the
  shade in corners (`occlusion_117.rs`), the mirror of the water and its size (`mirror_rules.rs`), probes (`probes/rules_117.rs`), shadows of lamps
  (`lamp_shadow_117.rs`), how many normals a pixel takes so that small highlights stay calm (+0x148, `smooth_shine.rs`: 1, 2, 4, 4, and 1 with TAA; for the
  effects that define ENABLE_SHADER_AA: model_pbr, decal_pbr, glass, hair, skin, trees, terrain). Shade and mirror have the size of the level (above); at half size the game swaps the pixels that take the nearest and the farthest
  depth in every picture (cFrameCounter) and smooths over several pictures, here they stay. OPEN: +0x143 to +0x145 change nothing here.
- **Anti-Aliasing:** 2, 4 and 8 samples (`samples.rs`). TAA (level 0) is built: `taa_117.rs`, `over_time/` and `movement.rs`,
  see section 10 of ANNO117-TAA.md.
  Decoded 2026-12-26: AA 0 is deferred shading + SMAA T2x (`data/shaders/fx/smaa.fx`, 2 subsamples, ±0.25 px alternating jitter, resolve 50–100% old sample, history 90% at rest and clipped/rejected by depth range, velocity, contrast and stencil 0x20) — full addresses and rules in `docs/anno117/engine/rendering/ANNO117-TAA.md`.
- **Texture:** nothing to do: this program keeps all textures of an object whole, as the game does while it has the memory.
  **WRONG for current Rust**, Drawing (Codex desktop, Astra, Extra High), 2027-01-02.
  The installed prop test below demonstrates mip removal.
- **Object, Terrain, Water, Raytracing:** nothing yet; the window says so.

## 4. UNKNOWN (tried)

- `CEngineSettings` constructor and object layout (the destructor's +0x30/+0x38 pointers are the only
  field evidence);
- which tier value feeds the 117 ocean simulation (the quality appliers are now in 3c; `0x1422aa410` writes water
  `+0x14c`, `+0x154`, `+0x158`, `+0x15c`, but the consumer was not followed here);
- `extended.xml`'s selector for 117 (1800's `ExtendedCameraDistance`/`ExtendedCameraDistanceEnabled`
  keys: neither found in the 117 settings documents);
- whether the JSON schema at `0x1456b4743` is the save/profile schema or the settings object's own
  serialization (both plausible; no code ref).
- the meanings of shadow `+0x168` and `+0x18b`; and whether switching a level down resets fields that its branch
  does not write (3c).

## 5. Next steps

1. Decompile `sub_142bead30` / `sub_1439e3b80` around the `TextureQuality` references and name the
   option → level mapping.
2. The quality appliers are answered in 3c (`0x1422aa410`, `0x14a1e7bf0`, `0x14a1ebad0`, `0x14a1ed400`).
   Still open: the `CEngineSettings` constructor/layout and the ocean consumer named in 4.
3. Teach the viewer's parser the 117 key names (`FadeDistanceMultiplier`, `LODBias`, `LODAreas`,
   `LODMinDistances`) — a code change for after this note is reviewed, not part of the note job.

The parser request in item 3 is superseded for Rust, confirmed by Drawing
(Codex desktop, Astra, Extra High), 2027-01-01.

## Texture in Anno 117

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-02.

1. **Control.** The current TextureQuality references at `0x142beceba`
   (return name) and `0x1439e7aa4` (pass name beside a word set to 15)
   are labels. Search for the literal next to TerrainQuality. The viewer
   enables Texture in `desk/graphics.rs`. The option copy at
   `0x14a1e3d82–3d85` (protected part, `8B 47 28 89 43 68`) transfers
   input +0x28 to live +0x68. The applier `0x1422aa410` clears ESI at
   `0x1422aa5d5`, then `0x1422aa857–a89b` (`8B 4B 68 8B 93 E8 01 00 00`)
   writes wanted = 2 for level 0, 1 for level 1, 0 otherwise to +0x1e8.
   A change ORs 0x40 into the flags at `0x1422aa8a4`.

2. **Streaming.** Find rd3d::CTextureStreaming::UpdateEngineSettings in
   `0x142400030`. The read at `0x142400058` selects index i = min(unsigned
   wanted, 2) in the normal path. The base byte budget B is
   `[1536,650,500][i] << 20` (`0x142400175–019d`). Manager mode +0x16dc
   equal to 1 gives B − 150 MiB. Mode 2 gives **min(B − 250 MiB, B/2)**,
   hence 768, 325 or 250 MiB. See the compare and unsigned conditional move
   at `0x1424001cb–01ce` (`48 3B C1 48 0F 42 C8`). Other modes keep B at
   this step. Only with mode 0, manager +0x16db nonzero, device byte +0x161
   zero and device qword M at +0x128 above 8 GiB, add
   `floor((M − 8 GiB) / [10,20,40][i])` (`0x1424001e2–0245`).
   The result goes to manager +0x148. The writes at `0x14240024c–02a0`
   also select +0x16c8 = [5,4,3][i], +0x16cc = [2,3,4][i] and
   +0x16d0 = [5,6,7][i]. Mode sources and device memory meaning are UNKNOWN
   here. These budgets are not applied by the Rust mip cutter.

3. **Image limits.** `0x142608070` has direct calls at `0x1426039cd` and
   `0x1426041fb`. Search for the wide string `_lod4_` next to the load of
   live +0x1e8. The incoming metadata byte +9 is limit L, zero on no pointer.
   With byte 255, the branch at `0x142608098–80ff` uses the low byte of
   `(u32[metadata+4] >> 14) − 1` and, for table entries above 1, also caps
   it by the block calculation. For valid 2D blocks the last consecutive
   halving where both shifted dimensions remain divisible by four is used,
   capped by the input limit. In `0x142285da0` find the width check
   `F6 C1 06`, then the paired shifts and low-two-bit tests. Offline
   `run` with widths 32, 256, 12, height 16, depth 1, dimensions 2 and
   limit 5 returned 2, 2, 0.

   At `0x142608102–8197`, if image byte +0x9e ≥ 2, cap L at 4. If kind
   +0x9d is 4 and the name contains `_lod4_`, cap L at wanted + 1 and set
   request R = 0. Kind 9 also sets R = 0. Otherwise R = wanted.
   With F = byte +0xa3, compute D = min(L, max(R, (F >> 1) & 3)).
   Decrement D if positive and F has bit 3 set. Write D at +0xaa and
   either L (when +0xa1 has bit 6) or D at +0xa9. Return L
   (`0x1426081b1–8213`, stores `88 96 AA 00 00 00 88 8E A9 00 00 00`).
   The material request uses 0x400 at `0x1426046e7` before calling
   `0x142603cb0`. Seven calls from `0x142632400` use 0x1100. The descriptor
   goes to +0x90 at `0x142603e66`, putting these kinds at +0x9d.
   Metadata flag 0x40000000 at `0x14260415b` can set F bit 3 at
   `0x142604178–4188`. The flag is on metadata, not an unconditional
   quality adjustment.

4. **Viewer coverage.** Installed config.rda contains
   `data/base/config/engine/imageinfos.dat` (4,863,200 bytes).
   `fewer_sizes_117.rs` uses byte 17 of each 32-byte file record,
   not byte 9 from the beginning of the file record. The mapping to the
   in-memory metadata was not independently retraced. Rust cuts eligible
   block DDS data through `early_pictures::cut` in `model.rs` and
   `shipped.rs`, keeping the name exception regardless of kind.
   `cargo test -p anno_files --lib fewer_sizes_117::tests -- --include-ignored`
   with both games passed all three tests. The 1800 guard returned no rule
   at all three levels. At the lowest 117 level, 531 installed library prop
   images ending in `_0.dds` lost mips, five kept all. All 536 table limits
   matched the dimension calculation. No live residency, GPU output, full
   kind coverage, upscaling or visual equivalence claim.

## View Distance in Anno 117

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01. Scope is the
installed XML, preset application and the mesh branch below. No settings were written.

1. **Profile.** The three direct calls of `0x1422badd0` pass a byte. At
   `0x1422b64c0–64d3` startup/reload passes `(renderer[0x81] >> 2) & 1`.
   The command handler at `0x1422c0e83–0ea4` takes a payload byte and the setter
   at `0x142e23e6b–3e83` takes its second argument. Both compare with that bit
   and call on change. The selector clears bit 2, ORs in the byte shifted left
   two, and tests the **incoming byte** at `0x1422bae2a` (`84 C0 48 0F 44 D1`).
   Zero chooses `data/base/config/engine/enginesettings/default.xml`, otherwise
   `extended.xml` in the same folder. Search for both filenames together.
   The call at `0x1422bae3f` passes the selection to `0x1422a8350`. The link
   through that jump to the XML parser remains UNKNOWN.

   The same setter first compares against the byte at stored settings +0x40
   (`0x142e23dad–3db4`) and writes it at `0x142e23ecc–3ed3` (`40 88 78 40`).
   The JSON reader takes its third argument from owner +8 on the path
   `0x143211f6c–1f7b` and passes that argument +0x38 as the destination named
   `ExtendedCameraDistance` at `0x143212e6f–2e73`. These offsets agree. The
   startup transfer from persisted settings to renderer bit 2 remains UNKNOWN.

2. **Parser.** The call at `0x1422a8d24` enters `0x1422a8530`. Search for
   `EngineSettings`, `LODAreas`, `LODMinDistances`, `QualityLevel%d` in order.
   For indices 0 through 4 the area table at +0x208 receives the float
   (`0x1422a8618–8652`), the table at +0x220 receives the minimum distance
   **squared** (`0x1422a88b1–88ca`, `C5 CA 59 C6`). Installed areas are
   0.25 / 0.057 / 0.015 / 0.0045 / 0 in both profiles. Squared minima are
   0 / 25 / 100 / 225 / 400 by default and 25 / 100 / 225 / 400 / 900 extended.

   `0x1422a89d9–89dd` addresses the tier at `base(+0x238) + 116 × level`.
   `0x1422a8a6b` passes this record to `0x1422f72d0`. Its eight direct float
   reads start at **ObjectViewDistance** (+8), then ClusterStartDistance (+0x10),
   ClusterViewDistance (+0x18), TerrainCacheSizeFactor (+0x20),
   DClusterCacheSizeFactor (+0x24), MinimumObjectSizeInPixels (+0x28),
   FadeDistanceMultiplier (+0x30), LODBias (+0x34). LODDistances starts at
   +0x38. When reader byte +0x91 is nonzero, `0x1422f76a8–7728` writes
   `record[k+4] = record[k]²` for byte offsets k = 0, 8, 16, 24, then
   `record[0x4c + 4i] = record[0x38 + 4i]²` for i = 0 through 4.
   **UNKNOWN** who supplies the first field after construction. The initializer
   `0x1422f7220` writes 8000 there (`C7 01 00 00 FA 45`). This reader has no
   direct XML read of the per-tier ViewDistance scalar into +0. Neither the
   constructor number nor the file's scalar establishes the actual far plane.

3. **Active level.** The applier calls `0x1422a96c0` at `0x1422aa521`.
   It sign-extends live level +0x78 and compares unsigned against the count
   `(end(+0x240) − base(+0x238)) / 116`. Out of range skips the copy
   (`0x1422a971a–971d`, `4C 3B D2 73 4F`). Otherwise `0x1422a971f–9767`
   copies that entire record to live +0xc8. The comparison is numeric.
   The 29 `vucomiss` sites at `0x1422a9777–9ac1` route any unordered or
   unequal pair to `0x1422a9ac9`, ORing +0x250 with 0x800. An invalid index
   leaves the previous record in place. This distinction matters for malformed
   data. No invalid installed tier was observed.

4. **Mesh choice.** At `0x1424bcc44–cc57` the product of two projected spans
   is multiplied by live +0xfc (LODBias, anchor `C5 FA 59 8B FC 00 00 00`)
   and passed to `0x1424bccc0`. Its call at `0x1424bcd26` reaches
   `0x1424b60c0`. On the five-step loop with area table present
   (`0x1424b61c1–6240`), candidate starts at 5. For step 0 use area limit
   infinity and distance limit zero. For steps i = 1 through 4 use area
   limit `table[i−1]` and distance limit `(bias × squaredMinimum[i−1]) × bias`
   in that order (`0x1424b6209`, `0x1424b6226`). Replace candidate with i
   when area limit exceeds the incoming area and either the squared-distance
   input exceeds the limit or candidate is still 5. This is the loop result
   before overrides. It does not establish every pass or visibility rule.

**Viewer.** `rust/app/src/desk/graphics.rs` enables ViewDistance. The Rust
`quality::Reach::read` parser accepts all four formerly missing fields and
requires the XML ViewDistance float. `Reach::of` selects default.xml and
`Reach::now` falls back to the last level on absent or out-of-range selection.
The separate `Quality` reader stores both profiles. No application call to
`distances(levels, is_camera_extended)` was found. `simpler.rs` compares linear
length with minimum × bias. For positive finite shipped values these have the
same mathematical ordering as squared comparisons. Rounding at boundaries,
profile propagation, remaining consumers and final image parity are unverified.

## Crowds in Anno 117

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
PROVEN below by the installed executable and `117 asset 2002022 --only FeedbackParametersGlobal`.
The actor test, population factor and memory limits are separate CPU paths. None is a shader knob.

| Level | Preset | Actor threshold (f32, rounded here) | Unit count factor |
|---|---|---:|---:|
| 0 | Low | 0.2 | 0.3 |
| 1 | Medium | 0.6 | 0.6 |
| 2 | High | 1 | 1 |
| 3 | VeryHigh | 1 | 1.2 |
| 4 | UltraHigh | 1 | 1.5 |

1. **Selection.** Find `QualitySetting` in the reader at `0x143212c80`. The name pointers at
   `0x145445520` loaded at `0x143212eb7` give the five names above then Custom. The matching index
   goes to `settings+0x44` at `0x143212f93`. The call at `0x143212fda` enters the Custom reader.
   Find `FeedbackQualityLevel` at `0x143213c1c`. The integer branch at `0x143213cb3–cb5`
   (`8B 08 89 8D EC 00 00 00`) copies the dword into `settings+0xec` separately from the other
   byte levels. The same name at `0x1432a5edf` pairs with record+0x18 at `0x1432a5ef3`.
   Both consumers below load S from `[0x1472e6638]` and read
   `L = i32[S + 0x60 + 28 * i32[S+0x44]]`. Custom is index 5.
2. **Preset construction.** In the protected part, `0x14ecbea40` zeroes EDI and copies the
   incoming R8 byte into R9B. If zero it writes initial index 2 at `0x14ecbeabb` (protected part).
   If nonzero it skips writing Custom at `0x14ecbead5` (protected part). Find the switch by
   `41 83 F8 05 0F 84` then the six RVA entries at `0x143212a24`. In the protected part,
   the stores at `0x14ecbeb0e/0x14ecbeb2a/0x14ecbeb97/0x14ecbeb5d/0x14ecbeb7a/0x14ecbeb97` in case order set the trailing dword to
   0, 1, 2, 3, 4, 2. The last value initializes Custom before overrides. The cursor there
   starts two bytes into each record and advances 0x1c. Used by `files/src/quality/rules_117.rs`
   for presets, with Custom input handled in `quality/mod.rs`.
3. **Individual actors.** Find `48 63 42 44 48 6B C8 1C 48 63 44 11 60` at `0x143c2d4b4`
   in `0x143c2d470`. With `[0x14746ec58]` equal to 0 or 8, or L outside 0 through 2
   (unsigned comparison), the index is 2. Otherwise use L. Loads at `0x143c2d4cc/0x143c2d4d8/0x143c2d50e`
   supply 0.200000003, 0.600000024 and 1. The indexed read is at `0x143c2d52a`.
   For `byte[actor+0xa4] & 5 != 0` this test is bypassed (`41 F6 84 24 A4 00 00 00 05`
   at `0x143c2d6e2`). Otherwise take the unsigned result of the call at `0x143c2d6f5`,
   shift right 8, convert to f32, multiply by 2⁻²⁴ (load at `0x143c2d553`) and add zero.
   Only a result strictly above the threshold skips the actor (`0x143c2d70f–713`, JA).
   Rust `files/src/people/mod.rs` applies the threshold after CreateChance and count,
   excluding main and always-visible actors. UNKNOWN exact correspondence of random streams.
4. **Population table.** Installed Feedback Parameters Global 2002022 supplies the five
   `UnitCountFactorByQualitySetting` items in order, overriding an empty default. Relocate
   the reader by that name at `0x14290a238` and `UnitCountFactor` at `0x14290a621`.
   The vector starts at +0x3f0. Each item is read into end (+0x3f8) minus four at
   `0x14290a636–649`. The asset lookup (`BA 66 8C 1E 00` at `0x142cfd361`) feeds
   the copy at `0x142cfd406`. In the protected part, `0x150cd4854–4864` clears
   the destination, `0x150cd487c–48f7` copies four-byte entries in order and
   `0x150cd4913–4923` appends them to the runtime vector at +0x6408. Find by
   `49 8D 8D 08 64 00 00`. The getter `0x143c48e40` (find its display caller below)
   returns 1 for the same 0/8 sentinel, L < 0 or L >= (end at +0x6410 minus start at
   +0x6408) / 4. Otherwise `0x143c48e8a` returns f32[start + 4×L], called F below.
   Rust `files/src/field_hands.rs` uses the data and fallback. In
   `app/src/field_workers.rs::who_comes`, Anno 117 cycles the expanded list to
   `trunc(f32(sum of counts) × F)` entries. This is a consumer of the factor in Rust,
   not proof that every engine caller is a farm.
5. **Memory limits.** `MemoryLimitsConfig` at `0x14290a6c9` leads to eight records
   at +0x408 with 20-byte stride (`0x14290a70f–72d`, count at `0x14290a7b1`).
   `0x14290a7a6` calls the reader whose first field is `Limit` at `0x142908e38–58`.
   `UseMemoryLimits` at `0x14290a86b–880` selects +0x4a8, copied to runtime +0x6420
   at `0x142cfd429–430`. The installed value is 1. The named limits are NoLimit −1
   (template), Tourists 40, Productions 1500, ProductionsNonScaling 100, Inhabitants
   3000, Vehicles 750, Farmfields 750 and Event 1000. In the protected part, one
   **inline** consumer at `0x14d598890` (find `80 B8 20 64 00 00 00`) requires
   manager+0x330 nonzero. Its limit gate requires a pointer at manager+0x50, that
   object's +0x6420 byte and manager+0xb0 byte nonzero. In the protected part,
   `0x14d5989e9–0x14d598b14` iterates eight rows of 2002022, producing successive dwords
   starting at output+8. Gate off writes zero. Gate on repeats the F lookup inline
   and multiplies each signed limit by F in f32. At `0x14d598ad8–0x14d598b06` (protected
   part), take absolute magnitude, round to nearest even, add 1 if magnitude minus
   rounded equals +0.5, restore sign and truncate to integer. Thus half ties here
   go away from zero. This stage does not special-case −1. UNKNOWN subsequent
   treatment of negative limits and gating in a running session. No viewer limit
   implementation established here.

### Eight direct callers of the population getter

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
Re-find with `117 callers 0x143c48e40` and the display text below. These are the direct
call sites reported by that query and verified with `code`. No direct integration
of these addresses in Rust. Counts below are engine operands, not measured screen counts.

1. `0x143c36276` after virtual +0xa8 succeeds. Replace R15D with
   `trunc(f32(R15D) × F)` at `0x143c3627f–288`. Otherwise skip this scaling.
2. `0x143c401c4` converts F to double and formats it with `%.1f` beside
   `QualityLevel - Unit Count Factor:`. This is diagnostic output.
3. `0x143d41458` selects F if virtual +0xa8 succeeds, else 1. Call the result D.
   `0x143d41551–558` passes D to virtual +0xc8. In the nonempty branch,
   `0x143d416a7–0x143d41733` takes n = trunc(f32(qword at +0x70) / D), asks a helper
   with −n and n, then writes RBX + trunc((f32(qword at +0x60) / D) × k + 300
   + f32(helper result)) at +0x18. k is 1 when the byte at stack+0x20 equals
   R14D and 2 otherwise. The alternative branch increments +0x10 and, upon
   reaching +0x78, uses RBX + trunc(f32(qword at +0x68) / D). Time unit UNKNOWN.
4. `0x143d422da–2e6` passes F directly as the second argument to virtual +0xc8.
   Concrete targets and all their downstream owners remain UNKNOWN.
5. `0x143d55991` with a manager and N ≥ 10 uses F, otherwise 1. N is the result
   of the call at `0x143d5597b`. At `0x143d5599a–9f6` add
   `trunc(((f32(entries) × f32(N)) × (1 − f32 at +0x4c)) × selected factor)`
   to R14D. Entries are the span from +0x18 to +0x20 divided by 24.
6. `0x143d55d7f` applies the same manager and N ≥ 10 test after `0x143d55d6a`.
   For a matching row, `0x143d55e6b–eac` returns whether f32(N) × selected factor
   exceeds f32((end at +0x10 minus start at +8) / 8). No row returns true.
7. `0x143e1ca4c` supplies F when a manager exists. `0x143e1ca55–a61` stores
   trunc(300 × selected factor) at +0xb4. Adjacent +0xb8 gets unscaled 300.
8. `0x14d5a1fb8–0x14d5a1fe6` (protected part) passes F or a fallback 1 through a stack
   record at +0x40. Final record consumer UNKNOWN.

### Viewer implications

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
`files/src/options_menu.rs` maps Feedback to FeedbackQualityLevel. `app/src/graphics.rs`
already has a street_life path for level lookup, Custom writes and viewer persistence.
`app/src/desk/graphics.rs` omits Feedback from DOES and from the set of actions
that refresh the view. This explains the disabled row independently of Ultra High.
A viewer change needs to propagate the chosen level before rebuilding people and field
workers, including existing scenes, and invalidate allocations that used the previous
level. Check all five choices with fixed inputs, transitions back to a preset, actual
group permissions, memory limits and changes in both directions. Merely increasing
a shader density would miss these CPU effects. UNKNOWN complete virtual dispatch,
all other inlined uses, population renewal and visible parity. No UI or runtime change.

## Anno 117 mouse shortcuts and camera commands

Drawing (Codex desktop, user label Astra Extra High, runtime GPT-6 family, effort
unknown), confirmed 2027-01-02. PROVEN for shipped defaults, reader instructions
and command polling only. All executable locations below are unused by the viewer.
Recheck with `anno_research 117 copy` against installed assets and datasets, then
`short` and `code` at the named text references. No conclusions for Anno 1800.

1. **Session shortcut data.** In assets.xml, ShortcutConfig 2001271 lists
   Left, Middle and Right under InvalidMouseButtonBindings (1486164) and
   MouseInput under DefaultMouseAssetName. All eight MouseButtonType elements
   occur as four alternative bindings in both schemes.

| Mouse alternative | Command | Modern / Legacy key | assets.xml mouse lines |
|---|---|---|---|
| Shift + X2 | Copy, Target:ToggleTargetMode(2001043) | C / C | 1484588, 1484595 |
| Shift + X1 | Demolish, Target:ToggleTargetMode(2001044) | X / D | 1484704, 1484711 |
| X1 | Scripts:StartBuild(8541) | R / S | 1484792, 1484798 |
| X2 | Scripts:StartBuild(3087) | H / H | 1484843, 1484849 |

2. **Button mask.** datasets.xml:8252 gives MouseButtonType 2486 in order
   Left 0, Middle 1, Right 2, X1 3, X2 4. Find the input reader at
   `0x142825460` via the successive KeyType and MouseButtonType references.
   On the latter's present branch it clears destination +0x10 at `0x142825591`
   and splits on semicolons. At `0x142825873` it calls the token resolver,
   skips result −1 and checks unsigned range below 5. For accepted ordinal n,
   `0x14282588c–0x1428258a6` does
   `dword[dest+0x10+4*(n>>5)] |= 1u32 << (n & 31)`.
   Thus ordinals 3 and 4 give masks 8 and 16. Resolver registration and the
   invalid-binding list's enforcement in remapping remain UNKNOWN.
3. **Gesture display data.** MouseAction 2487 (datasets.xml:4145) gives Click 0,
   DragFrame 1 and Pan 2. MouseActionConfig 68647 (assets.xml:1486239–1486305)
   supplies Icon and Key for each of those actions on Left, Middle and Right,
   then MouseMove and WheelScroll. Find `0x142719f80` via Action, MouseMove
   and WheelScroll together. It calls the same entry reader `0x1427190a0`
   (Icon text reference) at `0x14271a291` with the MouseMove destination
   +0x100 and `0x14271a342` with WheelScroll +0x110. This display matrix
   does not select the active gesture. Installed texts_english.xml instructs
   players to rotate a pending object with middle mouse (−6917227552003701259)
   and scroll construction categories with the wheel over that menu
   (−6902235070362036184). These are contextual instructions only.
4. **Camera command consumer.** ShortcutConfig (1484267–1484402, 1486066)
   gives the defaults below. Locate `0x143158b60` by the eleven command
   strings from `camera.panUp()` to `camera.panSkipDrag()`. The poll clears
   the output at `0x143158b82–0x143158b94` before its gates. On the command
   path it queries `0x142e3c500` with the command name and context at
   input +0x744. Each term below is one if that query returns nonzero in AL,
   zero otherwise. Opposing active commands cancel. These are signed steps
   per poll in [−1,1], with a separate final byte.

| Output relative to argument 2 | Formula | Modern / Legacy | Writes in command order |
|---|---|---|---|
| +4 | panDown − panUp | W,S and Up,Down / Up,Down | `0x143158c7a`, `0x143158cb1` |
| +0 | panRight − panLeft | A,D and Left,Right / Left,Right | `0x143158ce8`, `0x143158d1e` |
| +0xc | rotateRight − rotateLeft | Q,E / Z,X | `0x143158d54`, `0x143158d8b` |
| +0x10 | rotateDown − rotateUp | no explicit keys in these rows | `0x143158dc2`, `0x143158df9` |
| +8 | zoomOut − zoomIn | Plus,Minus / PageUp,PageDown | `0x143158e30`, `0x143158e67` |
| +0x14 | panSkipDrag result byte | Space / Space (CameraMaxSpeed) | `0x143158e9a` |

   One direct consumer at `0x143c74490` calls that poll into stack +0x40
   and immediately loads the two pan integers (find the call followed by
   `8B 4C 24 40 8B 44 24 44`). CameraDragSensitivity, CameraScrollSensitivity
   and CameraKeyboardSensitivity each have AccountSettingFloat.ValueFloat 1
   (assets.xml:1483499 onward). Their scale, direction and interaction with
   raw deltas and these commands are UNKNOWN.

**Viewer gap.** rust/app/src/camera.rs owns left-drag orbit, other drag pan
and exponential zoom by wheel notches. picture/mouse.rs handles placement
and clicks separately. Before changing those paths, trace raw press, release,
capture, double click, drag threshold and wheel routing by active mode, the
selected profile and remaps, and conversion into camera motion. No live event,
camera-speed equivalence or viewer behavior change is claimed.
