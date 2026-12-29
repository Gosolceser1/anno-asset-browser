# Anno 1800 ocean water: exe address index

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. Effect files (UTF-16 path strings in `.xtext`)](#1-effect-files-utf-16-path-strings-in-xtext)
- [2. Render passes and phases](#2-render-passes-and-phases)
- [3. Water manager, objects and globals](#3-water-manager-objects-and-globals)
- [4. Functions](#4-functions)
- [5. Constants the viewer reads live (`EngineConstant`)](#5-constants-the-viewer-reads-live-engineconstant)
- [6. Shader constant blocks (by name in the shipped bytecode)](#6-shader-constant-blocks-by-name-in-the-shipped-bytecode)
- [7. Open (no address yet)](#7-open-no-address-yet)
- [8. Migrated findings (from Old docs)](#8-migrated-findings-from-old-docs)
<!-- contents: end -->

A one-page lookup for the ocean in `Anno1800.exe` (image base `0x140000000`; Binary Ninja may show
`0x140001000+off` after its rebase display change — the value is the same). Use it when you already know what you are
looking for; the evidence, the rules and the viewer status are in the companion map
**`ANNO1800-WATER-ENGINE-MAP.md`**. Status words: **PROVEN** = read in the exe; **EXACT** = the viewer reads it from
the exe at run time.

A decoded number is an address to read at run time, never a value to type into code (project rule: read with
`EngineConstant.Float/Immediate/WideString/LeaString` or `GameExecutable.Anno1800.Read`, with the instruction bytes
checked).

## 1. Effect files (UTF-16 path strings in `.xtext`)

| Address | Effect | Used for | Map section |
|---|---|---|---|
| `0x145200b38` | `data/shaders/fx/water_ocean.fx` | ocean surface (`WaterFFT_TriStrip` / `WaterFFT_TriList`), FFT compute chain, OceanGradients | §5, §6.1 |
| `0x14520df70` | `data\shaders\fx\physical_waves.fx` | surf simulation `csPhysicalWaves` | §6.3 |
| `0x145200900` | `data/shaders/fx/generate_mips.fx` | gradient-map mip chain | §6.2 |
| `0x14520dfc0` | `water_reflection.fx` | planar reflection blur | §7.4 |
| `0x1452004d0` | `water_effects.fx` | `Render Water Effects` | §9 |
| `0x14520abf0` | `water_cluster_flow.fx` | river flow maps (shares the water blocks) | §8.3 |
| `0x1451fd990` | `water_inland_water.fx` | rivers/lakes | §8 |
| `0x1451eae48` | `model_water.fx` | object water (ShaderID 7) | §2.9 |

## 2. Render passes and phases

`AddRenderPass` `sub_141c3d9f0(ctx, phase, renderer, name)`; registration `RenderPasses_Register` `sub_141c389b0`.

| Pass name | Phase | Renderer id | Map section |
|---|---|---:|---|
| `Underwater` | 2 (opaque) | 0x16 | §11 |
| `Copy Default` (scene colour/depth copy the ocean refracts) | 2 | 0xc | §10.7 |
| `Render Inland Waters` | 3 (transparent) | 9 | §8 |
| `Render Water Effects` | 3 | 8 | §9 |
| `Ocean water rendering` | 0x10 (ocean) | 8 | §5 |
| `Water FFT simulation` | 0x12 (compute) | 8 | §6.1 |
| `Physical waves simulation` | 0x12 | 8 | §6.3 |

The planar reflection is a separate view (view 8): five passes `Model`/`Prop`/`Terrain`/`Cloth`/`Particle Reflection`
registered in `sub_141c389b0` (`0x141c38cc9..`). The reflection view runs before the ocean surface samples its targets.

## 3. Water manager, objects and globals

| Address | What | Map section |
|---|---|---|
| `[0x1462bc740]+8` | world terrain/water manager (`+0x90` water-mask grid levels, `+0xc0` underwater object) | §5.2, §11 |
| watermgr `+0x4680` | ocean parameter block `P[]` (defaults `sub_141d157b0`, `.rdata` `0x14550f780` / `0x14550f7e0`, init block `0x14550f820` via `sub_141ec2550`) | §4.2 |
| watermgr `+0x140` | copy of the ambient `<Water>` block | §2.2 |
| watermgr `+0x1f8` / `+0x1fc` | surf parity / max level | §6.3 |
| watermgr `+0x200` | patch index sets, `24 · ((((level·3+L)·3+R)·3+B)·3+T)` | §5.1 |
| watermgr `+0xd0` / `+0xd8` | surf state buffer pairs | §6.3 |
| `[0x1462bc5e8]` | `CEngineSettings` (`+0x100` ocean split threshold, `+0xf5` surf enabled, `+0x119` shadows, `+0xec/+0xed/+0xf0` reflection) | §7.1 |
| `[0x1462bc808]` | camera (`+0x144` far plane, `+0x318` inverse view-projection) | §10.4 |
| `[0x1462bc7d0]+0x4d60` | game state (`+0x34` game clock ms, `+0x4cf0` render time, `+0xbc8` wind base angle, `+0xbcc` wind strength) | §10.1, §10.3 |
| `[0x1462bc7c8]` | weather object (wind `+0x24` angle offset, `+0x28` strength, `+0x2c/+0x30` direction) | §10.3 |
| `[0x1462bc748]` | reflection object (`+0x17c` mirror plane, `+0xc8` combined target wrapper, `+0xe0` TEMP) | §7.1 |
| `[0x1462bc658]` | ocean object (`+0x40` wave clock, `+0x44` debug mode) | §4.3, §6.4 |
| `[0x1462bc5f0]+0x120..0x178` | engine null texture views (binder case `0x141d4307a`, created by `sub_141d54590`) | §11.3 |

## 4. Functions

### 4.1 Ocean update, patches and culling

| Function | Does | Map section |
|---|---|---|
| `sub_141ec4e80` | per-frame ocean update: root patch (size, origin, far), calls the cascade and the surf window | §5.1 |
| `sub_141ec7a50` | patch quadtree build (viewport width/height `context+0x118/+0x11c`) | §5.1 |
| `sub_141ec71b0` | split error over sample table `0x145206bcc` | §5.1 |
| `sub_141ec6e50` | patch cull: 9 points vs water-mask grid + island bitset, then view box `sub_141fb4b90` | §5.2 |
| `sub_141e42170` | node water-grid level `log2(clamp(pow2, 8, 128)) − 3` (De Bruijn table `0x1451f5790`) | §5.1 |
| `sub_141ec76d0` / `sub_141ec75e0` | patch seams / neighbour descent (tolerances `[0x14550d84c]` 0.999, `[0x14550da44]` 1.999, `[0x14550dbe8]` 3.999) | §5.1 |
| `sub_141ec29b0`, `sub_141ec6cb0`, `sub_141ec6530` | OceanIB index sets: inner strip, stitched edge list | §5.1 |
| `sub_141d1a460` → `sub_141d1aa10` | ocean draw: technique 0 `WaterFFT_TriStrip`, then 1 `WaterFFT_TriList` (calls `0x141d1a9b8` / `0x141d1a9cb`) | §5.1, §7.5 |

### 4.2 Simulation, gradients and surf

| Function | Does | Map section |
|---|---|---|
| `sub_141d14ae0` | FFT dispatch schedule (records at `0x141d14c25 + 0x1f·k`) | §6.1 |
| `sub_141d1a1b0` → `sub_141d185b0` | gradient maps each frame (0x20 × 0x20 groups) + mips (`or eax,6` at `0x141d1623a`) | §6.2 |
| `sub_141ec5e50` | surf window + `cbWaterPhysicalWaves` (`cSettings0/1`), every frame | §6.3 |
| `sub_141ec5410` | surf step gate (`[0x14550d508]` 1/30 s / N, N = `[[0x1462bc5e0]+0x70]`, set 1 at `0x141cd0df4`) | §6.3 |
| `sub_141ec5540` | `csPhysicalWaves` dispatch on step frames, `(N+7)/8` groups | §6.3 |
| `sub_141daa5b0` | wave clock `+0x40 += ms / [0x14550df10] · [0x14550d580]` (skipped while `[[0x1462d7748]+0x388]` paused) | §6.4 |
| `sub_141d18260`, `sub_141d17630` | `cbHeightMapInit` from the ambient block (amplitude × `[0x14550d410]`, seed × 10 at `0x141d1836d`, minSize `[0x14550f82c]`) | §4.2 |

### 4.3 Constant writers

| Function | Does | Map section |
|---|---|---|
| `sub_141daaf70` (`0x141dab2a0..`) | `cbOceanFFT` + `cbWater` writer (caustics, colours pow 2.2, `cWaterInfoCoord`, uvOffset imm32 `0x141dab2f8`) | §4.2, §4.3 |
| `sub_141daa620` | ocean shader loader: `PATCH_BLEND_BEGIN` `[0x14550dd64]` (35) at `0x141daa8e5`, END `[0x14550de88]` (320) at `0x141daa923` | §6.4 |
| `sub_141d19b80`, `sub_141dbf970` | water-mask grid build / world refresh (threshold `[0x14550d4f0]` 0.1, half step `[0x14550d700]`, no-island height `[0x14550e26c]` −12) | §5.2 |
| `sub_141d18d70`, `sub_141d19000`, `sub_141d193b0` | session `WaterInfos` / `WaterFlow` grids: size, per-island paste, upload | §2.5 |
| `sub_141e73650`, `sub_141e73f10` | weather ctor / live wind (clamp `[0x14550d580]` 0.1 .. `[0x14550dbec]` 4.0) | §10.3 |
| `sub_141c68670`, `sub_1468c6cf0` | wind direction interpolation (render command 0x109) / `WeatherFeature` GUID 140832 | §10.3 |
| `sub_141ea0830` | shadow sample offsets the ocean reads (`cShadowSampleOffsets`) | §10.7 |

### 4.4 Reflection and underwater

| Function | Does | Map section |
|---|---|---|
| `sub_141c7b950`, `sub_141fb0d50` (+ instruction `0x141ec2448`) | reflection: mirror camera/near plane, oblique projection (camera flag `+0x6d8` bit 0, plane `+0x6dc`), mirror-plane store | §7.2 |
| `sub_141dac940` | reflection blur (`water_reflection.fx`) | §7.4 |
| `sub_141dabfc0` / `sub_141dacfc0` | reflection render pass / gate | §7.3 |
| `sub_141d1bc80`, `sub_141d1a460` | ocean binder handles / direct reflection target bind | §7.5 |
| `sub_141da71d0`, `sub_1408947c0` | underwater pass 33 gate (session mask bit 13) | §11.1 |
| `sub_141d54590`, `sub_141d42eb0` | null texture views / ZGZ texture binder | §11.3 |

### 4.5 Inland water

| Function | Does | Map section |
|---|---|---|
| `sub_141e42910` | packs river/lake render objects into `cbInlandWater`; pass-major draw | §4.5, §8.2 |
| `sub_141e42270` / `sub_141e42360` | inland draw by type (lakes, rivers, swamps) / SSR pass | §8.2, §8.4 |
| `sub_141e42f30`, `sub_141e41340` | flow clusters / cluster texture, `ExpandFlow` + `Dilate` | §8.3 |
| `sub_141e3fff0`, `sub_141e3f440` | river strip builder / lake triangulation | §8.5 |
| `sub_141e771a0`, `sub_141f28cd0` | visible-list build and RenderOrder sort | §8.2 |

## 5. Constants the viewer reads live (`EngineConstant`)

| Address | Name | Map section |
|---|---|---|
| `[0x145e64ec4]` | ocean world translation Y (viewer reads it live; consumer not covered by the map) | — |
| `[0x14550d4f0]`, `[0x14550d700]`, `[0x14550e26c]` | water grid threshold, half step, no-island height | §5.2 |
| `[0x14550d84c]`, `[0x14550da44]`, `[0x14550dbe8]` | seam tolerances | §5.1 |
| `[0x14550d508]` | surf step seconds (1/30) | §6.3 |
| `[0x14550d5ac]`, `[0x14550dc14]`, `[0x14550dc80]`, `[0x14550e0e4]`, `[0x14550d868]` | surf metres/texel, plane height, snap scale, ray Y limit, numerator | §6.3 |
| `[0x14550d580]`, `[0x14550df10]` | wave time rate (0.1), ms per second (1000) | §6.4 |
| `[0x14550d580]`, `[0x14550dbec]` | wind strength min / max | §10.3 |
| `0x141d1623a` | gradient mip levels (imm8) | §6.2 |
| `0x141d54605`, `0x141d5460e`, `0x141d54668`, `0x141d54661` | null view format, mapping, dimension, slot | §11.3 |

## 6. Shader constant blocks (by name in the shipped bytecode)

`cbOceanFFT`, `cbOceanFFTPerCall` (per patch: origin, `cUVBase`), `cbHeightMapInit`, `cbWater`,
`cbWaterPhysicalWaves`, `cbPerFrame` (`+0xf8/+0xfc` wind dir, `+0x100` strength), `cbCamera`, `cbScattering`,
`cbShadow`, `cbPerContext`.

Textures: `cLargeWaveDisplacementMap`, `cLarge/SmallWaveGradientMap`, `cPhysicalWavesMap0/1`,
`cReflectionColorMap/DepthMap`, `cColorBufferCopy`, `cDepthBufferCopy`, `cShadowMap`, `cSkyRenderTarget`,
`cUnderwaterHeightMap`, `cUndiscoveredMask`, `cPropBlurredVisibilityTex`, `cBlueNoiseTex`, `cNoiseTex2/3D`,
`cPerlinNoiseTex`, `cCloudBoxDense/Sparse`.

## 7. Open (no address yet)

- Ambient document choice per session/region; north/south split.
- `cWaterQuality` writer (pollution gameplay).
- Underwater object generator / `cUnderwaterHeightMap` build schedule.
- Island placement matrix setter (`+0x44..+0x58`) — resolved to `IslandTransform_Build` / `WorldIslandMap_AddIsland`
  (see map §2.5.3); the remaining open part is the session-space application.
- Which viewport is active when the ocean builder runs in scaled/cropped modes.
- Object/prop/cloth/particle reflection draw path and the CW/CCW state-block selector.

## 8. Migrated findings (from Old docs)

Merged from the old documentation. Labels are the old docs' labels; `LEAD (old doc, unconfirmed)` and `SUSPECT
(capture)` entries are leads to confirm in the exe, never values to type in. Every literal below is an address to read
at run time.

### 8.1 Ocean simulation object and static float tables

- Simulation object = water manager `+0x4680`, alloc 0x20220 B at `0x141ec261b`; ctor `sub_141d157b0(obj,&a,&b,&c)`
  called at `0x141ec2633` by `sub_141ec2550` (vtable slot at `0x1452067e0`), which loads seven static float tables;
  `sub_141daaf70` reads them as `sim[0..23]` — **PROVEN** — src: Old ANNO1800-20-EXE-MAP-TOOLING.md:567;
  ENGINE-CONSTANTS.md:11-15,42-44; WATER-CONSTANTS-TRACE.md:16.
  - **Conflicting leads (from Old docs):** WATER-CONSTANTS-TRACE.md:16 names `DAT_1462bc748` as the water manager +
    0x4680 sim object; §3 above keeps `[0x1462bc748]` = reflection object.
- Ctor immediates `0x141d157f2..0x141d1588c` (24 u32 slots) are defaults overwritten by the caller's args (copied at
  `0x141d15981..0x141d159bc`); layout check only — **PROVEN** — src: Old ANNO1800-20-EXE-MAP-TOOLING.md:588;
  ENGINE-CONSTANTS.md:70-74; WATER-CONSTANTS-TRACE.md:16.
- Static table addresses (`tools/annore/engine_constants.py`, per-value build guard, 48/48 PASS):
  `sim[0]` patchScale/cOceanPatchLength `0x14550f780`; `sim[1]` cDisplacementScale `0x14550f784`; `sim[2]` cChoppyScale
  `0x14550f788`; `sim[3]` cPerlinSize `0x14550f78c`; `sim[4]` perlin movement speed `0x14550f7e0`; `sim[5..7]`
  cPerlinAmplitude `0x14550f7e4..ec`; `sim[8..10]` cPerlinGradient `0x14550f1f0..f8`; `sim[11..13]` cPerlinOctave
  `0x14550f1fc` / `0x14550d610` / `0x14550d894`; `sim[14..18]` wave set A (&b: amp/len/steep/speed `0x14550f830..3c`,
  slot4 int `mov [rbp-9]` at `0x141ec25f1`); `sim[19..23]` wave set B (&c: `0x14550f820..2c`, slot4 int at `0x141ec2603`)
  — **PROVEN (exe bytes)** — src: Old ANNO1800-20-EXE-MAP-TOOLING.md:575; ENGINE-CONSTANTS.md:46-61,120;
  WATER-CONSTANTS-TRACE.md:3,20.
- Sim float layout (byte offsets in the sim object): `0x00` sim[0] cOceanPatchLength, `0x04` sim[1] cDisplacementScale,
  `0x08` sim[2] cChoppyScale, `0x0c` sim[3] cPerlinSize, `0x10` sim[4] perlin speed, `0x14` sim[5..7] cPerlinAmplitude,
  `0x20` sim[8..10] cPerlinGradient, `0x2c` sim[11..13] cPerlinOctave, `0x38` sim[14..18] wave set A (&b), `0x4c`
  sim[19..23] wave set B (&c). Old doc default values (4096, 0.00390625, 1.4, 2.6, 0.3, 35/39/46, 2/2.2/2.6,
  0.45/0.23/1.09, 0.33/250/1/1000/0, 0.35/900/0.3/1000/13) are exe literals to read at run time, never to type —
  **PROVEN (instruction-read)** — src: Old WATER-CONSTANTS-TRACE.md:20.
- Wave-set slot4 is an integer (count or seed); meaning **NOT FOUND** — src: Old ENGINE-CONSTANTS.md:63-66.
- Patch length is code (the static table), not the ambient `WaveSize` — **PROVEN (old doc)** — src: Old
  ENGINE-DATA-VS-CODE.md:89,123-124.
- VA to file offset: `.text` raw −0xA00, `.rdata` −0x1600; renderer `+0x40` clock, `cUVBase`, `cLocalEye` are per-frame
  (not statically loadable) — **LEAD (old doc, unconfirmed)** — src: Old ANNO1800-20-EXE-MAP-TOOLING.md:590.

### 8.2 `cbOceanFFT` (`sub_141daaf70`, 0x48 B from renderer `+0xa0`, renderer `[0x1462bc658]`, jmp from `0x141ec54fb`)

- `+0xa0` cPerlinAmplitude = sim[5..7]; `+0xac` cTexelLengthX2 = 2·sim[0]/512; `+0xb0` cPerlinOctave; `+0xbc` cUVScale =
  1/(sim[1]·sim[0]); `+0xc0` cPerlinGradient; `+0xcc` cPerlinSize = sim[3]; `+0xd0` cUVOffset imm `0x3a800000`; `+0xd4`
  cWaveTime = renderer `+0x40`; `+0xd8` cChoppyScale = sim[2]; `+0xdc` cGridLen = 512/sim[0]; `+0xe0` cDisplacementScale
  = sim[1]; `+0xe4` cWaterInfoDebugMode = renderer `+0x44` — **PROVEN stores / INFERRED names** (by position vs
  `constants_water.fxh:28-42`) — src: Old WATER-CONSTANTS-TRACE.md:34; formulas also ANNO1800-20-EXE-MAP-TOOLING.md:590,
  ENGINE-CONSTANTS.md:87-94 (LEAD).
- Literal leads: cUVOffset `0x3a800000` at `0x141dab2f2` (§4.3 cites imm32 `0x141dab2f8`); cTexelLengthX2 at
  `0x141dab2c1`; perlin values at `0x141dab340..0x141dab37b`; cOceanPatchLength `0x45800000`, cWaveMinSize `0x447a0000`
  — **LEAD (old doc, unconfirmed)** — src: Old EXE-DATA-CROSSREF-2026-11-12.md:42-50. Capture values of cUVScale,
  cDisplacementScale, cChoppyScale — **SUSPECT (capture)**, not evidence — src: same :44,46,49.
- Old contradictions: WATER-WEATHER-PLAN step 7 says cUVScale/cUVOffset stores unrecovered (**UNKNOWN**, superseded by
  the stores above) — src: Old WATER-WEATHER-PLAN.md:535; RENDER-GAPS-2026-11-10.md:83 listed producers of
  cUVScale/cUVOffset, cDisplacementScale, cWaveTime as unknown (dated before the trace).

### 8.3 `cbHeightMapInit`, `cbOceanFFTPerCall`, per-frame refresh

- `sub_141d18260` stores `0x141d18343..0x141d18372`: cOceanPatchLength = sim[0]; cWaveAmplitude = sim[0x13]·`[0x322bcc77
  float]`; cWaveWindSpeed = sim[0x14]; cWaveWindDamping = sim[0x15]; cWaveMinSize = sim[0x16]; cWaveSeed = sim[0x17]·10;
  wave set A presumably the other layer — **PROVEN stores / INFERRED names, layer branch** — src: Old
  WATER-CONSTANTS-TRACE.md:59.
- `sub_141d1aa10` `cbOceanFFTPerCall` (0x9c B from this+0x88), cascade entry stride 0x24 (c0,c1 world xz, c2 size, c3
  LOD): s = c2/(settings `+0xfc` >> c3); `+0x88` cMtxOceanLocal = identity `0x145e64e90` x,z·s, y 0; `+0xc8`
  cMtxOceanWorld translate (c0,0,c1); `+0x108` cUVBase = (c0,c1)/(sim[1]·sim[0])·sim[3]; `+0x110` cPerlinMovement =
  clock·(−1,0)·sim[4]; `+0x118` cLocalEye = origin through inverse (`sub_141fb2000`) of matrix at `[0x1462bc808]+0x158`
  — **PROVEN** — src: Old WATER-CONSTANTS-TRACE.md:67.
- Draw: layer 0 `vtbl[0xa8](p[1]+2, p[2], p[0], 0)`, layer 1 `(p[4]·3, p[5], p[3], 0)`; cascade entries from
  `sub_141ec76d0` — **PROVEN / UNKNOWN** — src: Old WATER-CONSTANTS-TRACE.md:78.
- `sub_141ec4e80` (vtable slot `0x145206808`) compare-copies, dirty flag sim `+0x68`: mgr `+0x140`→sim `+0x4c`
  cWaveAmplitude; `+0x144`→`+0x08` cChoppyScale; `+0x148`→`+0x50` cWaveWindSpeed; `+0x14c`→`+0x54` cWaveWindDamping;
  `+0x150` (int)→`+0x5c` cWaveSeed; `[0x1462bc7c8]+0x2c,+0x30`→`+0x60` wind; sim[0], sim[0x16] not refreshed —
  **PROVEN** — src: Old WATER-CONSTANTS-TRACE.md:83.
- Manager `+0x13c..+0x178` matches ambient `<Water>` order: `+0x13c` WindStrength (CAmbientSettings `+0xb2c`), `+0x140`
  WaveAmplitude, `+0x144` WaveChoppiness, `+0x148` WaveSize, `+0x14c` WindDamping, `+0x150` WaveSeed, `+0x154`
  ViewDepth, `+0x158` LightDepth, `+0x15c` Absorption, `+0x160` CausticsIntensity, `+0x164..16c` deep, `+0x170..178`
  shallow colour; writer NOT FOUND — **INFERRED** — src: Old WATER-CONSTANTS-TRACE.md:96. If it holds, WaveSize feeds
  cWaveWindSpeed, not patch length (contradicting old ENGINE-WATER.md §5.2) — src: :99.
  - **Conflicting leads (from Old docs):** §3 above says the ambient copy starts at `+0x140`; the old trace starts it
    at `+0x13c` (WindStrength).
- Writer scan for CAmbientSettings `+0xb2c..+0xb38`: `sub_141c704e0` (adds two sets `+0xb2c..+0xb6c`), `sub_141c70b20`
  (XML name→field), `0x141c52174` (stack var in ProcessRenderMessage); not an absence claim — **NOT FOUND** — src: :114.
- Proposed live check: `*(0x1462bc748)+0x13c..+0x178` vs `*(*(0x1462bc7d0)+0x4d60)+0x1048+0xb2c..` — **LEAD** — src: :110.
- Dead end: `sub_141e4ddd0` at `0x141e4e8cc..` copies 4x4 matrices — **PROVEN (negative)** — src: :108.

### 8.4 `cbWater` (0x38 B from renderer `+0x58`, `sub_141daaf70`)

- cWaterCausticsOffset = fract(t·0.04), fract(0), fract(t·0.04+0.5), fract(0.4), t = `[[0x1462bc7d0]+0x4d60+0x34]`/1000;
  cWaterColorDeep/Shallow = pow(mgr `+0x164..16c` / `+0x170..178`, 2.2); cWaterInfoCoord = 1/`[tex+8]`, 1/`[tex+0xc]`,
  tex = `[[[0x1462bc740]+8]+0x80]`; fract assumes `0x144c0af48` = floor (unverified) — **INFERRED** (size/order vs
  `constants_water.fxh:16-24`) — src: Old WATER-CONSTANTS-TRACE.md:102.

### 8.5 Water quality and patch grid

- Tier applier `0x14f8dc270` reads settings `+0x4c` (max 2); `+0xf0` reflection scale 0.5/0.5/1.0 (0.5 XOR-stored
  `0x1526a9f50 ^ 0x6486882a`, 1.0 literal at `0x14f8dc2bd`); `+0x100` = 16.0 all tiers (`0x1526a9f3e ^ 0xb0b148ff`) —
  **PROVEN** — src: Old ENGINE-READERS-CATALOG.md:1894-1900. Live `+0xf0` 1.0 at 3840x2160 — **SUSPECT (capture)** — :1902.
- `sub_141ec29b0` patch grid: n = settings `+0xfc` (32/64/128 by tier), (n+1)²·8 B `P2f` (col,row) grid, format name via
  `sub_14004f460`; levels = log2(n) at `+0x1fc` — **PROVEN** — src: :1924-1941. Strip indices 2n²+2n (2,112 / 8,320 /
  33,024); capture 8320/8190 ⇒ tier 1 — **SUSPECT (capture)** — :1943-1952.
- Per-level index count table near `0x141ec2c1x` (address imprecise) — **PROVEN** — src: :1957-1964 (values to be read
  from the exe).
- Other tiers: shadow writes 2048..5120 at `+0x108` (no reader; CShadowManager map 2048² from ctor); SSAO preset
  `+0x154/+0x158/+0x15c` — **LEAD** — src: :1917-1920.
- Pass handlers ocean `sub_141d1aa10` (via `sub_141d1a460`), FFT `sub_141d1a1b0`, inland `sub_141e42360` — already in §4;
  src: Old ENGINE-READERS-CATALOG.md:1781-1791.

### 8.6 Ambient, surf factory and misc addresses

- `sub_141c70b20` ambient serializer; `0x141c71383`/`0x141c713b6` WindStrength/WaveAmplitude lea; `sub_141c3dd70`
  factory (class 0x21 = surf); `sub_141d1d0b0`/`sub_141d378e0` factory wrappers; surf vtable `0x145206678`; base vtable
  `0x145207908`; descriptor block `0x1451fa278`; `sub_141ec1df0`, `1e80`, `5850`, `58c0`, `1f10`, `1fa0`, `24e0`, `2550`,
  `4c30`, `4440`, `25e0`; `0x148036020` 1/2016; `0x141d18dd4`/`0x141d18ed3` water-info/flow fills; `0x141dab309` uvScale;
  binders `sub_141def130`, `sub_141de6020` — **PROVEN** (details in the WATER map) — src: Old
  DECOMP-WAVES-2026-11-23.md:146-232,347-366,526-533.
- `sub_141d14ae0` radix/dispatch table `0x141d14c25..0x141d14cd5`: identity **UNKNOWN** — src: Old
  EXE-DATA-CROSSREF-2026-11-12.md:52.
- `water_ocean.fx` samples 20 textures, 11 compute techniques; shipped chain 29 dispatches; `cWaveHeightsFFT` has no
  surface consumer — **LEAD** — src: Old RUNTIME-DELIVERY.md:89-90,141.
- Open: cWaterQuality; 192 variants per water shader vs tier; textures for cWaterFoamMap, cNoiseTex3D, cNoiseTex2,
  cWaterRippleBumpMap; two unnamed `.fxo` (2,940 B, 2,116 B) = csOceanGradients / csOceanFFTWrapUp by bindings —
  **UNKNOWN / INFERRED** — src: Old WATER-CONSTANTS-TRACE.md:120.
