# Anno 117 — TAA (Anti-Aliasing level 0: deferred shading + SMAA T2x temporal AA)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. What "Anti-Aliasing 0" is](#1-what-anti-aliasing-0-is)
- [2. Entry points](#2-entry-points)
- [3. Shader and defines](#3-shader-and-defines)
- [4. Render targets and textures created by the SMAA manager](#4-render-targets-and-textures-created-by-the-smaa-manager)
- [5. The passes (shader data flow, PROVEN from `smaa.fx`)](#5-the-passes-shader-data-flow-proven-from-smaafx)
- [6. Jitter — the list of shifts and who writes it into the matrix](#6-jitter--the-list-of-shifts-and-who-writes-it-into-the-matrix)
- [7. How much history is kept and what drops it](#7-how-much-history-is-kept-and-what-drops-it)
- [8. Place of the pass and what the viewer does](#8-place-of-the-pass-and-what-the-viewer-does)
- [9. Open / not decoded](#9-open--not-decoded)
- [10. The passes as the viewer builds them](#10-the-passes-as-the-viewer-builds-them)
- [11. CPostEffectManager and SMAA: owner, constants, subsamples and cut-out edges (job 105, 2026-12-27, installed exe + shipped `smaa.fx`)](#11-cposteffectmanager-and-smaa-owner-constants-subsamples-and-cut-out-edges-job-105-2026-12-27-installed-exe--shipped-smaafx)
<!-- contents: end -->

Read from the installed `Anno117.exe` (2026-12-10, same file as the game) with `anno_research 117 code`,
`bytes`, `refs`, `writers` and the shipped shader `data/shaders/fx/smaa.fx` (2814 lines, extracted
from the archives). Date: 2026-12-26. Every address here is a run-time address of the installed exe.
Labels: **PROVEN** = instructions or shipped shader text; **INFERRED** = said in the finding text.

## 1. What "Anti-Aliasing 0" is

- **PROVEN** `0x1422aa52e` (settings apply, `0x1422aa410`): Anti-Aliasing input `+0x6c` = 0 sets
  `settings+0x13d = 1` (deferred shading), levels 1, 2, 3 set `+0x13c = 1` (forward) and
  `+0x13e = 1, 2, 3` (MSAA samples) — see `ANNO117-ENGINE-SETTINGS.md` §"Anti-Aliasing". The menu
  calls level 0 **TAA**. With upscaling on (DLSS/XeSS/FSR) the menu greys the row to TAA.
- **PROVEN** the TAA itself is **SMAA T2x temporal** from `data/shaders/fx/smaa.fx`, compiled with
  `TAAPATTERN_MSAA2X` (two subsamples per pixel, see §3), invoked by the two render passes
  `Antialiasing (Default)` and `Antialiasing (Portrait)` (pass id `0x1a`, MT slot `MT_POSTEFFECT`,
  `0x26`). It is **not** a separate TAA shader. `path trace` jitter is a separate manager (§6.3).
- **PROVEN** the whole SMAA/TAA path is off when:
  - `settings+0x13d == 0` (i.e. AA level 1–3, hardware MSAA), checked at `0x1426523f1` and
    `0x142652bae`/`0x142652c8f` through the copied byte `smaa+0xd0`;
  - upscaling is on: `settings+0x80 != 0` (in `0x1422b54b0`/`0x1422b5550` this turns on picking the
    internal render size from the upscaler record `renderer+0x4e8`), checked at `0x142652baa`
    (`test ebp,ebp; jne` skips the pass) and at `0x142648fe8` (RT_SMAA_SAMPLES1 not created);
  - the view is not the main view: `[0x14746F0C8]+0x3c0 == 0` (checked at `0x14252dd98`,
    `0x142652bb7`, `0x142652c82`); the Portrait pass is the mirror case (`+0x3c0 == 0`).

## 2. Entry points

Globals used below: `settings = [0x1472E71B0]`, `renderer = [0x1472E72F0]`,
`ctx = [0x14746F0C8]` (per-view/frame context, holds frame counter `+0x338`), `device = [0x1472E7210]`,
`cameraList = [0x1472E72F8]`, path-trace manager `pt = [0x1472E7280]`.
SMAA manager sits at **`renderer+0x868`** (passed as `rcx` to `0x142648d60` / `0x142649160`; the AA
pass handler uses `rdi = renderer+0x868` at `0x142652b8c`).

| What | Address | Notes (PROVEN) |
|---|---|---|
| Pass registration "Antialiasing (Default)" | `0x1422adecb..0x1422adeeb` in `0x1422aca10` | name `0x145566088`, pass id `dl=0x1A`, `r8b=0x26`, callback `0x1422aecb0` |
| Pass registration "Antialiasing (Portrait)" | `0x1422adef0..` in `0x1422aca10` | name `0x145566070`, pass id `0x1A`, `r8b=0x26`, callback `0x1422aecc0` |
| Default handler | `0x1422aecb0` → jmp `0x142652b10` | 304 bytes |
| Portrait handler | `0x1422aecc0` → jmp `0x142652c40` | 305 bytes |
| SMAA init (renderer create) | `0x142648d60`, called at `0x1425b50fd` from `0x1425b50d0` with `rcx=renderer+0x868` | loads shader + LUTs, creates static RTs |
| SMAA per-frame update | `0x142649160`, called at `0x1425b63de` from `0x1425b62f0` on the first pass of the frame | toggles subsample §7, refreshes RTs |
| Shared pass body | `0x1426523d0` (407 lines) | binds SMAA inputs/outputs, called from the handlers |
| Wrapper for `renderer+0xcb0 != 0` | `0x142651d40` (407 lines) | binds ~25 texture slots, calls `0x1426523d0`, queues the last sub-passes |

Pass body `0x142652b10` (Default) in instruction order:

1. `[pass+0x20] != 0` (pass enabled), `[smaa+8]->+0x155 != 0`, `settings+0x80 == 0`,
   `smaa+0xd0 != 0` (= `settings+0x13d`), `ctx+0x3c0 != 0`, then:
2. `renderer+0xcb0 == 0` (`0x142652bbc cmp byte ptr [rdx+0CB0h],bpl`; `bpl = settings+0x80 = 0`):
   only if `ctx+0x3bc == 2` (`0x142652bd2`) call `0x1426523d0(pass, renderer+0x560, r8=0, r9=1)` and
   copy the SMAA result texture pair `[smaa+0xc8]` (array at `smaa+0x68`) into `[renderer+0x560]+8`
   through `[device-table+0x160]`.
3. otherwise call `0x142651d40(pass, renderer+0x560)`. `renderer+0xcb0` is set to 1 by the renderer
   constructor (`0x1425b3fd0`, `mov byte ptr [rbx+0CB0h],1`).

Portrait `0x142652c40`: same guards with `ctx+0x3c0 == 0`, binds the result as target, calls
`0x1426523d0(pass, renderer+0x560, 0, 1)`, then copies `[smaa+0xc8]` slot into the output through
`[device+0x160]` (`0x142652d56`). Pass flags from the registry and the pass order in the frame:
`ANNO117-RENDER-CORE.md` §1.4 (`0x1a` Antialiasing, `0x1c` Pre Upscale/Upscale, `0x1d` Post Upscale /
Post Effects).

## 3. Shader and defines

- **PROVEN** `0x142648d60` loads `"data/shaders/fx/smaa.fx"` (`0x1455a4810`) through
  `CShaderManager::LoadEffectFile` (`0x1425deb40`, manager `[0x14746F5E8]`, call at `0x142648eb6`).
  The define vector built at `0x142648da1..0x142648e43` (calls `0x14243aa00` value / `0x14243c250`
  flag):

  | define | value | push |
  |---|---|---|
  | `MAX_LIVESEARCHDIST` | 8 | value `0x142648da1`, push `0x142648dac` |
  | `MAX_BAKEDSEARCHDIST` | 8 | value `0x142648dbc`, push `0x142648dc7` |
  | `NUM_BAKEDPATTERNS` | 4 | value `0x142648dd7`, push `0x142648de2` |
  | `NUM_BAKEDEDGETYPES` | 4 | value `0x142648df2`, push `0x142648dfd` |
  | `TAAPATTERN_MSAA2X` | flag | `0x142648e0d` |
  | `NUM_BAKEDSUBSAMPLES` | 2 | value `0x142648e1d`, push `0x142648e28` |
  | `NAN_CHECK` | flag | `0x142648e38` |

- **PROVEN** `TAAPATTERN_MSAA2X` in `smaa.fx:2581` gives the two temporal sample offsets used by the
  baked LUT: `offset = (+0.25, -0.25) + (-0.5, +0.5) * indexSample`, i.e. index 0 = `(+0.25, -0.25)`,
  index 1 = `(-0.25, +0.25)` pixels. Sub-sample index in the weights shader is
  `subsample = cFrameCounter % cNumSubsamples` (`smaa.fx:1624`). `NUM_BAKEDSUBSAMPLES = 2` and the
  comment in `csSMAAResolve` ("we currently only use 2 subsamples") confirm 2.
- **PROVEN** LUT textures loaded into `smaa+0xb0` and `smaa+0xb8` by `0x142603cb0`:
  `data/base/graphics/engine/smaa/areas.dds` (`0x1455a4840`, `0x142648f3e..0x142648f68`, flags `0x28`)
  and `data/base/graphics/engine/smaa/areas2x.dds` (`0x14559f370`, `0x142648f9f..0x142648fc9`, flags
  `0x2a`). `SMAA_BakeLUT` / `psSMAABakeLUT` (`smaa.fx:2516`, target `RTT_SMAA_PRECALCULATION`) is the
  offline bake of those two textures.
- Shader resources (`smaa.fx:24-60`): `cAreaLUT`, `cEdgeTextureRO/RW`, `cWeightsTextureRO/RW`,
  `cColorBufferRO`, `cAlphaCopyRO`, `cEdgeSampleList/Counter`, `cCurrSamplesRW/r11g11b10f`,
  `cAlphaBufferRW/r8`, `cCurrVSDepthRW/r16f`, `cResolvedColorRW/r11g11b10f`,
  `cResolvedAlphaRW/r16f`, `cDilatedMaxDepthRW/r16f`, `cResultRW/r11g11b10f`, `cResultDepthRW/r16f`,
  `cFinalTarget`, `cCopyResult*`, `cDepthBuffer`, `cStencilBuffer`, `cVelocity`,
  `cDilatedMaxDepthRO`, `cCurrSamples`, `cLastSamples`, `cResolvedColorRO`, `cResolvedAlphaRO`,
  `cFeedback`, `cFeedbackDepthRO`, `cLastVSDepthRO`, `cCompVSDepthRO`, `cFiltered`,
  `cViewportCropFactor`, cbuffer `MLAAConfiguration { cSrcDims; cDstDims; cNumSubsamples; }`.

## 4. Render targets and textures created by the SMAA manager

All created/resized by `0x142649160` on the first pass (`ctx+0x3c1 != 0`) from the internal render
size `0x1422b54b0` × `0x1422b5550` (PROVEN: calls at `0x142647508/0x14264750f`,
`0x1426479f9/0x142647a05`, `0x1426521ed/0x1426521f4`).

| RT name (string in exe) | Created in | Format (shader `RWTEX_FORMAT`) | Use |
|---|---|---|---|
| `RT_SMAA_EDGES` | `0x1426474a0` (`0x1455a4ce0`) | `rgba8` (`0x142647533..`) | edge detection output + sample list |
| `RT_SMAA_WEIGHTS` | `0x1426476f0` (`0x1455a4d00`) | `rgba8` | MLAA blend weights |
| `RT_SMAA_RESULT`, `RT_SMAA_FEEDBACK`, `RT_SMAA_RESULT_DEPTH`, `RT_SMAA_FEEDBACK_DEPTH` | `0x142647920` (`0x1455a4d20/dc0/de8/e18`) | color `r11g11b10f`, depth `r16f` | temporal filter output / history pair (§7) |
| `Dilated Max Depth` | `0x142648160` (`0x1455a4e48`) | `r16f` | dilated max depth for resolve |
| `SMAA_VSDepth0/1/2` | `0x142648390` (`0x1455a4d40/d60/d80`) | `r16f` | 3-frame view-space depth ring (`MtxDepthProjection` is "two frames ago") |
| `SMAA_AlphaCopy` | `0x1426489e0` (`0x1455a4da0`) | `r8` | alpha copy for portrait/respectAlpha |
| `RT_SMAA_SAMPLES0` | `0x1426494b0` (`0x142648fd3`, always at init) | `r11g11b10f` | current-blend sample, subsample slot 0 |
| `RT_SMAA_SAMPLES1`, `RT_SMAA_RESOLUTION`, `RT_SMAA_RESOLUTION_ALPHA` | `0x142649880` (`0x142648ff4`; only if `smaa+0xd0 != 0` and `settings+0x80 == 0`) | `r11g11b10f` / `r16f` | subsample slot 1 + resolved color/alpha |

The feedback/result and depth-ring slots are held in the renderer: arrays at `renderer+0x8b8` (three
slots: `SMAA_VSDepth0..2`) and `renderer+0x8d0` (two slots: feedback pair), selected by indices
`renderer+0x934` and `renderer+0x930` at `0x142651da8` and `0x142651de8` (`lea ecx,[rdx-1]` /
`cmovae` picks the other slot — ping-pong). The SMAA manager also keeps the current subsample number
at `smaa+0xc8`.

## 5. The passes (shader data flow, PROVEN from `smaa.fx`)

The effect file lists these compute techniques in this order (`smaa.fx:2722-2812`):
`SMAA_EdgeDetection` (`csSMAAEdges(false)`), `SMAA_EdgeDetectionAndDilation` (`csSMAAEdges(true)`),
`SMAA_DepthDilation` (`csSMAADilate()`), `SMAA_Weights` (`csSMAACalcWeights`),
`SMAA_BlendingNoAlpha` / `SMAA_BlendingWithAlpha` (`csSMAABlend(false/true)`),
`SMAA_SubsampleResolve` (`csSMAAResolve(CAMERA_JITTERED)`), `SMAA_TemporalFilter`
(`csSMAAFilter(CAMERA_MAIN)`), `SMAA_BakeLUT` (`psSMAABakeLUT`).

Frame flow:

1. **Scene with jitter** (§6): the scene color, depth and velocity are rendered at the internal
   resolution with the JITTERED camera (`CAMERA_JITTERED`). Velocity shaders unjitter both ends with
   `MtxJitterInv` / `MtxJitterInvPrev` (`functions_reprojection.fxh:29-34`).
2. **Edges** (`csSMAAEdges`, `smaa.fx:374`): reads color/depth, writes `RT_SMAA_EDGES`; packs edge
   sample locations into `cEdgeSampleList` / `cEdgeSampleCounter` (used by weights).
3. **Depth dilation** (`csSMAADilate`, `smaa.fx:480`): dilates max depth into
   `Dilated Max Depth` (read by resolve as `cDilatedMaxDepthRO`).
4. **Weights** (`csSMAACalcWeights`, `smaa.fx:1608`): one thread per edge sample, picks the baked
   LUT column with `subsample = cFrameCounter % cNumSubsamples` and reads `cAreaLUT` (areas.dds /
   areas2x.dds) → `RT_SMAA_WEIGHTS`; LUT offsets are the two `TAAPATTERN_MSAA2X` positions.
5. **Blending** (`csSMAABlend`, `smaa.fx:1767`): reads `RT_SMAA_WEIGHTS` + scene color (+ alpha with
   `cAlphaCopyRO` for the WithAlpha variant), blends along the stronger direction ("only blend most
   impactful direction") and writes `cCurrSamplesRW` (`RT_SMAA_SAMPLES0/1`, depending on the
   subsample index) and `cAlphaBufferRW` → `RT_SMAA_RESOLUTION_ALPHA`.
6. **Subsample resolve** (`SMAA_SubsampleResolve`, `csSMAAResolve(CAMERA_JITTERED)`, `smaa.fx:1863`):
   combines this subsample with `cLastSamples` (the other temporal sample, fetched at the velocity
   reprojection of the dilated max-depth pixel) and with the 3-frame depth ring (`cLastVSDepthRO`,
   `cCompVSDepthRO`; `MtxDepthProjection` projects two frames back), writes `RT_SMAA_RESOLUTION`
   (color) and `+RESOLUTION_ALPHA` and current view-space depth (`cCurrVSDepthRW`).
7. **Temporal filter** (`SMAA_TemporalFilter`, `csSMAAFilter(CAMERA_MAIN)`, `smaa.fx:2412`): loads an
   8×8-workgroup neighbourhood (min/max depth + closest velocity in groupshared memory, `smaa.fx:2319`),
   reads `RT_SMAA_RESOLUTION`, `RT_SMAA_RESOLUTION_ALPHA`, `RT_SMAA_FEEDBACK` (history),
   `RT_SMAA_FEEDBACK_DEPTH`, `cCurrVSDepthRW`, `cVelocity`, `cDepthBuffer`, `cStencilBuffer`, clips
   history and blends; writes `cResultRW` + `cResultDepthRW` (`RT_SMAA_RESULT`, `_DEPTH`) and the
   result is presented/copied (`[device+0x160]` in the handler) and becomes next frame's
   `RT_SMAA_FEEDBACK` / `_DEPTH` by the slot ping-pong (`renderer+0x930/0x934`).

The host queues sub-passes through the command list `[renderer+0x870]` (helper `0x1424e9790`, checks
index < vector count): `0x1426523d0` queues slots `0/1`, `3`, `4/5` and a `[device+0xe0]` dispatch
(`0x142652a17`), `0x142651d40` queues slots `6`, `7` and the `[device+0x170]/[0x178]` barrier
(`0x142652370/0x142652397`). That the numbers are the technique indices is **INFERRED** from their
order in the effect file; the numeric order `0/1, 2, 3, 4/5, 6, 7` matches the eight compute
techniques above. `r8d`/`r9b` arguments to `0x1426523d0`: Default normal path `r8=1, r9=0`
(`0x14265220d`), the `ctx+0x3bc==2` path and Portrait `r8=0, r9=1` (selects the alpha variant).

## 6. Jitter — the list of shifts and who writes it into the matrix

### 6.1 TAA (no upscaler)

- **PROVEN** the shift list is a 2-entry table of `float2` pixels at `0x14556dc48`:
  `00 00 80 BE 00 00 80 3E | 00 00 80 3E 00 00 80 BE` = slot 0 `(-0.25, +0.25)`,
  slot 1 `(+0.25, -0.25)`. It is the only ±0.25 pair in the exe besides the smaa.fx LUT offsets
  (byte scan: file offsets `0x556d048`, `0x556d050`, `0x5598c3c`). It is the same pair as the
  `TAAPATTERN_MSAA2X` bake offsets (sign of Y flipped by the projection convention).
- **PROVEN** who selects it: in `0x14252dce0` (camera update for one view) at `0x14252df4c`:
  `mov eax,dword ptr [rdx+338h]; and eax,1; lea rcx,[0x14556dc48]` → `[rbx+0E08h]` = X =
  `entry[slot].x`, `[rbx+0E0Ch]` = Y = `entry[slot].y` (`0x14252df59..0x14252df6d`).
  `[ctx+0x338]` is the frame counter, incremented once per frame at `0x1422b978a`
  (`FF 87 38 03 00 00 inc dword ptr [rdi+338h]` in `0x1422b9220`): the shift alternates every frame.
- **PROVEN** where the fields live: the camera list at `[0x1472E72F8]+0x208` holds records of
  `0x13E0` bytes selected by view index `[0x1472E7218]+0x20` (`0x14252dd28 imul rbx,r8,13E0h`).
  A record holds three `0x6A0`-byte cameras: 0 = `CAMERA_MAIN` (offset 0), 1 = `CAMERA_REFLECTION`
  (`+0x6A0`), 2 = `CAMERA_JITTERED` (`+0xD40` = r14 at `0x14252dd49`). `r14+0xC8` / `r14+0xCC`
  (i.e. record `+0xE08` / `+0xE0C`) are the jitter pixel offsets of the JITTERED camera. The camera
  upload `0x14252e330` (called at `0x14252dfba`) packs the three cameras into a `0x9F0`-byte buffer
  (3 × `0x350` = the `CameraData` layout of `constants.fxh:19-41`, selected by `cCameraBuffer[id]`,
  `CAMERA_MAIN=0, CAMERA_REFLECTION=1, CAMERA_JITTERED=2`; the reflection copy negates X at
  `0x14252e454..0x14252e466`).
- **PROVEN** who writes it into the matrix: `0x1423047c0` (called for each of the three cameras at
  `0x14252df82/0x14252df92/0x14252dfa2`) reads the pixel offsets at `0x142304e3a` / `0x142304e52`:
  `jx = 2 * cam[0xC8] / width`, `jy = 2 * cam[0xCC] / height` (`width`/`height` from `0x1422b5470` →
  0x1425b4e50, the internal render size: `0x142304e4b vaddss xmm2,xmm0,xmm0`, `vdivss xmm5,xmm2,xmm1`)
  and folds them into the projection matrices it builds (`0x142304f50..0x1423056xx`, e.g.
  `0x142304f5c vmulss xmm1,xmm7,[rbp+170h]`, `0x142304f8d vmulss xmm0,xmm7,[rbp+178h]`). The
  shaders undo the shift with `cCameraBuffer[CAMERA_JITTERED].MtxJitterInv`:
  `UnjitterTexCoords` (`functions_reprojection.fxh:195-214`) computes
  `jitterX = MtxJitterInv[3][0] * width/2`, `jitterY = MtxJitterInv[3][1] * height/2` and returns
  `texCoord - ddx(texCoord)*jitterX + ddy(texCoord)*jitterY`; velocity uses `MtxJitterInv` and
  `MtxJitterInvPrev` (`functions_reprojection.fxh:29-34,58-63`). `UnjitterTexCoords` is disabled for
  forward shading and when `GCF_USE_UPSCALING` is set.
- **PROVEN** guards around the write (`0x14252dcf0..0x14252de19`): jitter is only written when
  `ctx+0x3c0 != 0` (main view, `0x14252dd98`), `ctx+0x220` bit 53 is 0 (`0x14252dda5 shr rax,35h;
  test al,1; jne` — the upscaling flag checked elsewhere), `settings+0x13d != 0`,
  `renderer+0x938 != 0`, `renderer+0xcb0 != 0`, and the path-trace manager `pt` is null or idle
  (`pt+0xEAC == -1`). `pt+0xEAC` is a sample counter (-1 at construction `0x1422b6084`).
  **PROVEN (main chat, 2026-12-26), what sets `renderer+0x938` in normal play:** it is the smoothing's own byte `smaa+0xd0`,
  because the SMAA manager begins at `renderer+0x868`. `0x142648d60` writes it once, when it is made, from `settings+0x13d`
  (`0x142648d84 movzx edx,[rax+13Dh]`, `0x142648d8b mov [rcx+0D0h],dl`): 1 with Anti-Aliasing 0. The other writer is the
  path-trace accumulation tick (`0x1425a7a92`, `mov [rax+938h],cl` from `pt+0xEB4`); the renderer's constructor zeroes it at
  `0x1425b3edc`. For the same reason `renderer+0x930` / `+0x934` are `smaa+0xc8` / `+0xcc`. `renderer+0xcb0` is set to 1 by the renderer
  constructor at `0x1425b3fd0` and not written elsewhere in the renderer code found.

### 6.2 With upscaling (settings+0x80 != 0)

The AA pass returns early (`0x142652baa`) and `0x14252df17` calls `0x14240c120(renderer+0x68,
&out)` instead of the fixed table. `0x14240c120` switches on `[rcx+0x480]` with `rcx = renderer+0x68`
= **`renderer+0x4e8`** (upscaler record kind):
- 1 and 2 build a Halton(2,3) pair from `index = (frame % count) + 1` with counts in the upscaler
  records (`[renderer+0x78]+0x34` for 1 and `[renderer+0x80]+0x2c` for 2), returning
  `(h2 - 0.5, -(h3 - 0.5))` (`0x14240c37f` and `0x14240c29a`);
- 3 calls `0x1423d6820(index, 3)` then `0x1423d6820(index, 2)` with
  `index = (frame % [renderer+0x420]) + 1` (`[rcx+0x3b8]` with `rcx = renderer+0x68`), stores
  `(base3 - 0.5, -(base2 - 0.5))`; if `renderer+0x42c == 0` (`[rcx+0x3c4]`) or the count is 0 →
  `(0,0)` (`0x14240c165`);
- 4 calls the external callback `[0x14534c530]` with `index = frame % count`
  (`record = [renderer+0x88]`, requires `[record+0x38] != 0`, `count = [record+0x28]`) and returns
  `(x, -y)` (`0x14240c1ec`);
- anything else → `(0,0)`.

Mode 4 being the DLSS jitter callback is **INFERRED**; the other upscalers in the menu are XeSS and
FSR and which of 1–3 is which is **OPEN**. The result goes into the same `cam[0xC8/0xCC]` fields and
matrices. `ctx+0x338` (frame counter) is read with `div` at `0x14240c19c/0x14240c23c/0x14240c2bb/0x14240c3a0`.

### 6.3 Not TAA: the path-tracer jitter (different manager)

With `pt = [0x1472E7280]` active (`pt+0xEAC != -1`) `0x14252dce0` writes a path-tracing accumulation
jitter into the same fields (`[r14+0xC8h]` at `0x14252ded0`, `[r14+0xE0C]` at `0x14252df0c`):
`EA4=16`, `EB0=3` from the constructor (`0x1422b607a..0x1422b608f`): inner index `EA8` 0..15
(row = `EA8/4`, col = `EA8%4`), outer `EAC` 0..`EB0²-1` (9) with `(q, r) = (EAC/3, EAC%3)`; the
formula is `X = -((row/4 - 0.5)/3 + (q/3 - 0.5))`, `Y = (col/4 - 0.5)/3 + (r/3 - 0.5)`
(`0x14252de53..0x14252df0c`); `0x1425a7550` (the pass `Path Tracing Screenshot Accumulation`,
`0x1422aee10` jmp) advances the counters — 16 frames per stratum, 9 strata = 144 frames per cycle.
This is path tracing (MT_PATHTRACE), **not** the TAA of Anti-Aliasing 0; listed so the same offsets
are not mistaken for TAA.

## 7. How much history is kept and what drops it

### 7.1 Sub-sample resolve (`csSMAAResolve`, `smaa.fx:1863`)

- `weight = 1.0` (current sample only) when `reprojectionDist > 2.0` pixels
  (`distance(prevPositionIndex, dtID)`), or `lastDepthVS == 0.0`, or the current stencil has
  `NO_TEMPORAL_RESOLUTION_STENCIL_REF` (0x20, `defines.fxh:90`).
- else `weight = saturate(0.5 + depthDist)`, `depthDist = abs(maxDepthVS - projCompDepthVS) * distScale`,
  `distScale = max(1.0, 7.75 - 0.95 * maxDepthVS)`, `projCompDepthVS = MtxDepthProjection` of the
  current pixel's `(positionPS.xy, compDepthVS)` (depth two frames ago) — so at subpixel motion with
  matching depth it keeps 50% of `cLastSamples`, more the larger the depth difference.
- `cResolvedColorRW = lerp(lastSample, currSample, weight)` (`smaa.fx:1942-1951`).
- Stencil overlay rule: 9-neighbour `Union` of stencil flags `0x20|0x10`
  (`NO_TEMPORAL_RESOLUTION` | `NO_POST_COLORIZATION`) → stored depth set to 0 (`overlayReject`);
  centre bit `0x20` → `maxDepthVS = 0` (`alwaysReject`). A stored depth of 0 makes the next frame
  reject (`lastDepthVS == 0 → weight 1`).

### 7.2 Temporal filter (`csSMAAFilter`, `smaa.fx:2412`)

- Velocity in texels `velocityTexels = abs(0.5 * resolvedVelocity * texSize)`,
  `maxVelocityTexel = max(x, y)`;
  `lerpParam = saturate(0.1 + smoothstep(0.0, 27.5, maxVelocityTexel))` (`MAX_REPROJECTION_DISTANCE
  = 27.5`, `functions_reprojection.fxh:6`). **`lerpParam` is the new frame's weight**: at rest 0.1 →
  **90% of the old picture is kept**; it rises with velocity and reaches 1.0 at ≥ 27.5 texels.
- `lerpParam = 1.0` (old picture dropped) when: previous UV invalid (`!IsValidTexcoord`), or
  `depthRangeRejection && !resolvedIsInfinite`, or `forcedRejection`:
  - `currDepthRangeVS.x = near / info.maxZ`, `.y = near / info.minZ` (`DepthToViewZInf`,
    `functions.fxh:748`), `depthRangeRejection = (currDepthRangeVS.x - lastDepthVS) > 0.13 *
    currDepthRangeVS.y` (`lastDepthVS = cFeedbackDepthRO[prevPositionIndex]`);
  - `resolvedIsInfinite = (info.minZ == 0.0)`;
  - `forcedRejection = (resolvedAlpha == 0.0 && currAlpha != 0.0)` (cursor case: comment in
    `smaa.fx:2449-2451`; `currAlpha = cCurrVSDepthRW[threadUV*texSize]`, `resolvedAlpha =
    cResolvedAlphaRO[texelIndex]`).
- **If `lerpParam > 0.9`** (`smaa.fx:2475-2479`): old picture is discarded completely and the output
  is a 9-tap Gaussian blur of the current samples at the unjittered coordinate
  (`SampleTextureGaussWeightedRGB`, `smaa.fx:2190`: centre 1/2, edges 3/32, corners 1/32). This hides
  jitter when several frames reject history.
- **Otherwise history is clipped** (`ClipHistory`, `smaa.fx:2023`): 3×3 taps around the current
  texel in YCoCg, variance-based AABB `mean ± aabbScale * stddev` over 9 samples (`COLOURCLIP_VARIANCE_BASED`,
  `smaa.fx:12`), `aabbScale = 0.75` (or **1.75** when the resolved stencil has bit `0x20`), then
  `YCoCgClip` moves history onto the segment to the current colour; history is sampled with
  `SampleBicubicCombined(cFeedback, texSize, prevPositionTS, true)` (`functions.fxh:1663`).
- Contrast tracking: `contrastDiff = saturate(|CalcLocalContrast(resolved) - CalcLocalContrast(history)|)`
  (`CalcLocalContrast` = max−min YCoCg luma over 3×3, `smaa.fx:2248`), `contrastFactor = 0` if
  stencil bit `0x20` else 1, then `lerpParam = lerp(lerpParam, 0.02, contrastDiff * contrastFactor)` —
  where local contrast changed, the new frame's weight is pulled down to 0.02 (98% old) to calm the
  clipped result.
- Final: `result = lerp(lastFragment, resolvedFragment, lerpParam)` (`smaa.fx:2510`).
  `NAN_CHECK`: if either input has a NaN, result = `(0.1, 0.1, 0.1)` (`NanCheckColour`,
  `smaa.fx:2284`).
- `depthRangeRejection`/`lastDepthVS` is why `cResultDepthRW` is written with `currDepthRangeVS.x`
  and fed back as `cFeedbackDepthRO` (`smaa.fx:2436,2489`).

### 7.3 Host-side history / subsample

`smaa+0xc8` (current subsample index, used for the result slot selection and the `[smaa+0xc8]`
texture pair) is updated in `0x142649160` at `0x1426491ad..0x142649214` (first pass of frame):
- `settings+0x80 != 0` (upscaling) → `smaa+0xc8 = 0`;
- else if `[ctx+0x3c1] == 0` (not first pass) → keep only if `renderer+0x938 != 0`, else 0;
- else if `renderer+0x938 == 0` → 0;
- else `smaa+0xc8 = (smaa+0xc8 - 1) & 1` (toggle 0↔1; `0x1426491f6 dec eax; and eax,1`) and
  `smaa+0xcc = (smaa+0xcc + 1 <= 2) ? smaa+0xcc + 1 : 0` (a mod-3 counter, `0x1426491df..0x1426491f0`).
So subsample 0 is used after a reset (upscaling, not first pass, or `renderer+0x938 == 0`), otherwise
the two subsamples alternate every frame.

## 8. Place of the pass and what the viewer does

- **Pass position:** registered as pass id `0x1a` (`Antialiasing (Default)` and `(Portrait)`,
  `MT_POSTEFFECT`) in `0x1422aca10`; the render-core frame table (`ANNO117-RENDER-CORE.md` §1.4) has
  `0x19 Prepare Tiled Deferred Shading`, `0x1a Antialiasing`, `0x1b Local lights shadow`,
  `0x1c Pre Upscale / Upscale`, `0x1d Post Upscale / Post Effects`. The handler uses the internal
  render size (`0x1422b54b0/0x1422b5550`) and exits when upscaling is on, so TAA runs on the
  internal-resolution scene **before** the upscale and post stages. The SMAA manager's per-frame
  update (`0x142649160`) runs once in the frame's first pass (`ctx+0x3c1`, `0x1425b62f0`).
- **Viewer (`rust/`):** built, see section 10; `samples.rs` handles MSAA 2/4/8 (see `ANNO117-ENGINE-SETTINGS.md` §"Anti-Aliasing").
  What a 1:1 viewer must do: render the main view with the alternating (`(-0.25,+0.25)` /
  `(+0.25,-0.25)` pixel) projection jitter via `MtxJitterInv`, and run the SMAA T2x chain with the
  resolve weight and the temporal filter rules above (or the upscaler's jitter/history when
  upscaling is on).

## 9. Open / not decoded

- (answered: `renderer+0x938` is `smaa+0xd0`, see 6.1.)
- (answered: `MtxJitterInv` lies at `0x2D0` of `CameraData`, see 10.1.)
- Which upscaler kind (`renderer+0x4e8` = 1, 2, 3) is XeSS and which FSR in `0x14240c120`.
- The exact mapping of the host command slots `0/1, 3, 4/5, 6, 7` to technique names (order in
  `smaa.fx` matches, see §5).
- Which code sets/fills the `MLAAConfiguration` cbuffer (`cNumSubsamples`, `cSrcDims`, `cDstDims`)
  and how `RTT_SMAA_PRECALCULATION` is baked at startup was not followed in the exe.

## 10. The passes as the viewer builds them

Code: `rust/files/src/taa_117.rs` (numbers of the exe), `rust/render/src/over_time/` (the shipped `smaa.fx`, spelled as
GLSL at run time), `rust/render/src/movement.rs`, `rust/app/src/picture.rs`. On only in the game's light at level 0.

### 10.1 Found in the exe for it (PROVEN)

- The two shifts: table `0x14556dc48` = (-0.25, +0.25), (+0.25, -0.25) pixels, read at `0x14252df4c`
  (`8b 82 38 03 00 00 48 8d 0d .. 83 e0 01`: counter of the pictures & 1). `0x142304e3a`-`0x142304fec` adds
  2 x shift / size to x and y of the clip space.
- Numbers of the effect: `MAX_LIVESEARCHDIST` 8 (`0x142648da1`), `MAX_BAKEDSEARCHDIST` 8 (`0x142648dbc`),
  `NUM_BAKEDPATTERNS` 4 (`0x142648dd7`), `NUM_BAKEDEDGETYPES` 4 (`0x142648df2`), `NUM_BAKEDSUBSAMPLES` 2
  (`0x142648e1d`).
- `CameraData` (0x350 bytes, upload `0x14252e330`): View 0x50, Proj 0x90, ProjInv 0xD0, ViewPrev 0x110, ProjPrev 0x150,
  MotionBlur 0x190, ViewProjTex 0x1D0, ViewUnmirrored 0x210, ViewProjUnmirrored 0x250, MtxDepthProjection 0x290,
  MtxJitterInv 0x2D0, JitterInvPrev 0x310.
- `MtxDepthProjection` = inverse(view of two pictures ago) x view of now (`0x142303df0`, `0x142307448`-`0x142307709`).
- `areas2x.dds` (64 x 128, two channels) is the bound area table (`0x1426523d0`, smaa+0xb8).
- Stencil `0x20` is set by all see-through states (glass, water, hair, see-through cloth).

### 10.2 The list

1. Shift: the projection of the scene and of its corner shade; not that of the sun's map.
2. Movement: where each surface was minus where it is, both without the shift; marks what is seen through.
3. Gathering: light, depth, movement, mark, cover; turned so that the first row is on top.
4. `csSMAAEdges` with the greatest depth around each pixel.
5. `csSMAACalcWeights` with `areas2x.dds`.
6. `csSMAABlend`.
7. `csSMAAResolve`: this picture with the one before.
8. `csSMAAFilter`: with what came out before.
9. Back into the rows of the viewer; then glow, colours and sharpening as before.

### 10.3 Not the same as the game

- OURS: the cover of the scene goes the same ways as its light, because the viewer has an empty background.
- OURS: the pictures that the passes work in are made one by one, a picture of the screen each, when a model opens or the
  window gets another size; until then nothing is smoothed. All at once took 170 to 260 ms at 3840 x 2160.
- OURS: when a pass cannot be built, the card's own smoothing takes over and the log says why.
- OURS: a scene that stands still is drawn 64 times and then rests; the game never rests.
- The list of edges (`cEdgeSampleList`) is not made: every pixel is looked at, those without an edge get 0. Same result.
- LEFT OUT: the pass for portraits; upscaling.
- CLOSE: movement of the camera alone for cloth whose corners the processor moves, flowing lava, guns, debris, archers,
  particles and rolling textures.

- Found in films of every picture (2026-12-27): while an hour glides, `forgets_before` threw the last pictures away with each
  picture, because the light was another one, and the whole picture trembled by 0.7 to 1.0 pixel (640 x 640,
  food_bakery, dusk and dawn). The game does not forget for a new light: `csSMAAFilter` clips the old colours to those of
  now. Mended in `rust/app/src/picture.rs`; a light that changes at once still starts afresh. Filmed again: 0.04 pixel at most.
- As shipped: where the filter rejects the past (`lerpParam > 0.9`) it reads this picture at `MUL(p, MtxJitterInv)`, which is
  p - shift, while what belongs to p lies at p + shift. So a pixel that rejects in several pictures one after the other moves
  by twice the shift instead of none (smaa.fx:2445-2446, :2476). INFERRED from the shader and the name of the matrix; the
  measured 0.7 to 1.0 pixel fits. It stays as shipped.

### 10.4 Measured (2026-12-26, RTX 4090, 3840 x 2160, theatre_01 by day, one run before and two after)

One picture after the other: 6.3 ms with the 8 samples of the card, 7.3 and 7.5 ms with this. The passes: 0.3 ms more of
the program, 1.0 ms more of the card. Longest picture while it opens: 183 ms before, 144 ms after.

## 11. CPostEffectManager and SMAA: owner, constants, subsamples and cut-out edges (job 105, 2026-12-27, installed exe + shipped `smaa.fx`)

### 11.1 The object that owns SMAA

- **PROVEN** `[0x1472e72f0]` (called `renderer` in §§1-10) is the engine manager `MT_POSTEFFECT`,
  class `CPostEffectManager`, manager id `0x26`, object size `0xff0` (`ANNO117-MANAGER-MAP.md`).
  Constructor `0x1425b3b90`, vtables stored at `0x1425b3cee..`: primary `0x145596fc0`, `+0x20 = 0x1455970b0`,
  `+0x60 = 0x1455971a0`, `+0x550 = 0x145597168`; the constructor writes the singleton at `0x1425b42a5`
  (`48 89 1d 44 30 d3 04` = `mov [0x1472e72f0], rbx`).
- **PROVEN** the SMAA manager is an inline sub-object at **`renderer+0x868`** (vtable **`0x1455947c8`**,
  stored at `0x1425b3e34`: `48 89 83 68 08 00 00`). Its init `0x142648d60` is called once by the renderer's
  init `0x1425b50d0` at `0x1425b50fd`; its per-frame update `0x142649160` is called from `0x1425b62f0`
  at `0x1425b63de` (both in `§2`).
- **PROVEN** target fields of the sub-object (see `§4` for the create functions and formats):
  `+0x08` effect-file handle (from `LoadEffectFile` at `0x142648eb6`); `+0x18` `RT_SMAA_EDGES`;
  `+0x20` `RT_SMAA_WEIGHTS`; `+0x28..+0x40` result/feedback pair (`0x142647920`);
  `+0x48` `SMAA_AlphaCopy` (`0x1426489e0`); `+0x50..+0x60` depth ring (`0x142648390`);
  `+0x68` `RT_SMAA_SAMPLES0`; `+0x70..+0x98` the targets made by `0x142649880`
  (`RT_SMAA_SAMPLES1`, `RT_SMAA_RESOLUTION`, `RT_SMAA_RESOLUTION_ALPHA` and the pair arrays);
  `+0xa0` edge-sample list buffer (`internal W * internal H * 4` bytes, created with device `vt30`
  in `0x142649160` at `0x142649360`, released with `vt39` at `0x1426492c7`);
  `+0xa8` edge-sample counter buffer; `+0xb0` `areas.dds`, `+0xb8` `areas2x.dds`;
  `+0xc0/+0xc4` cached source width/height; `+0xc8` current subsample (0/1); `+0xcc` mod-3 depth-ring
  counter; `+0xd0` copy of `settings+0x13d`.
- **PROVEN** `0x1426494b0` first calls `0x142649f40` (releases `+0x18`, `+0x20`, `+0x68`), then creates
  `RT_SMAA_SAMPLES0` at `+0x68` and the counter buffer at `+0xa8`, and caches the source dimensions from
  `[+0x68]`'s resource record: width `u16` at `+0x70` and height `u16` at `+0x72` (after the `+0x50`
  record base, i.e. `+0x50+0x20/+0x22`) into `+0xc0/+0xc4` (`0x1426496f2..0x14264974b`).
  `0x142649880` runs at init only when `+0xd0 != 0` and `settings+0x80 == 0`.

### 11.2 `MLAAConfiguration` — the writer of the SMAA constant buffer (answers §9)

The 20-byte SMAA constant blob is built in **`0x1426523d0`** (the shared pass body `pass, renderer+0x560,
r8d = twoSubsamples, r9b = respectAlpha`) at `pass+0x148..+0x15c` and sent through the pass/effect
interface (vtable slot `+0x48`, 20 bytes = `0x14`) at `0x1426525ec/0x1426525f8`:

| offset | smaa.fx `cbuffer MLAAConfiguration` (`smaa.fx:64-68`) | value (PROVEN) |
|---|---|---|
| `+0x148` | `uint2 cSrcDims` | width/height (`u16`) of the current scene-colour target `q[[renderer+0x560]+8]` read at record `+0x70/+0x72` (`0x142652519..0x142652546`; fallback target `[[renderer+0x560]+0x48]` when `+8` is null) |
| `+0x150` | `uint2 cDstDims` | width/height (`u16`) of `q[smaa+0x18]` (`RT_SMAA_EDGES`) read at `+0x90/+0x92` (`0x14265247b`, `0x142652551..0x142652559`); equals the internal SMAA target size (same as `cSrcDims` at internal resolution) |
| `+0x158` | `uint cNumSubsamples` | `(r8d != 0) + 1` (`setne al; inc eax` at `0x14265258e..0x1426525a0`): **2** on the normal main path, **1** on the portrait / special path |

- **PROVEN call sites and arguments:**
  - normal main path `0x142651d40` → `0x1426523d0(pass, renderer+0x560, 1, 0)` at `0x14265220f`:
    `cNumSubsamples = 2`, area LUT `smaa+0xb8` (`areas2x.dds`, the `r8d != 0` branch at `0x1426524b9..0x1426524ce`),
    pre-multiply alpha blending variant off.
  - special shortcut `renderer+0xcb0 == 0 && ctx+0x3bc == 2` in the Default handler → `0x1426523d0(pass,
    renderer+0x560, 0, 1)` at `0x142652be8` and the Portrait handler `0x142652c40` → `0x1426523d0(pass,
    renderer+0x560, 0, 1)` at `0x142652d27`: `cNumSubsamples = 1`, area LUT `smaa+0xb0` (`areas.dds`),
    `respectAlpha` on (`csSMAABlend` blends `cAlphaCopyRO`, `smaa.fx:1831-1854`).
- So `cFrameCounter % cNumSubsamples` in `csSMAACalcWeights` (`smaa.fx:1624`) alternates 0/1 on the main
  path and is always 0 for the portrait path; the main path uses the 2x area table. No special cut-out
  branch exists in this constant setup.
- `renderer+0xcb0` is 1 from the constructor (`0x1425b3fd0`: `c6 83 b0 0c 00 00 01` =
  `mov byte [rbx+0xcb0], 1`), so the Default handler normally takes `0x142651d40`.

### 11.3 Cut-out leaves and fences: what the engine does (and what the viewer still differs in)

- **PROVEN (shader)** `csSMAAEdges` (`smaa.fx:374-474`) detects edges from **colour luma only**: BT.2020
  weights `(0.2627, 0.6780, 0.0593)` applied to `LinearToHDR10(...)`, contrasts to left/top 1 and 2 texels,
  candidate when `testContrasts > PARAM_THRESHOLD` (`0.1f`, `smaa.fx:98`) and `> 0.5 * maxContrast` of the
  2-texel neighbourhood (`smaa.fx:423-443`). It reads **no alpha, no depth and no stencil**; depth/stencil
  enter only depth dilation, subsample resolve and the temporal filter, and `cAlphaCopyRO` only in
  `csSMAABlend(respectAlpha=true)` (portrait path).
- **PROVEN (shipped shaders)** At AA level 0 (`MSAA_ENABLED` is not defined, `WRITE_MSAA_COVERAGE_MASK` is
  off, so no A2C), cut-out trees/plants/grass and other `USE_ALPHA_REF` effects test alpha in the **deferred
  depth prepass** with `AlphaTest(smoothstep(0.0, 0.9, diffuseAlpha), MATERIAL_ALPHA_REF)`
  (`functions.fxh:198-201` = `clip(alpha - alphaRef)`; `model_common.fxh:594-595`). `MATERIAL_ALPHA_REF =
  0.3` for 117 is compiled into the `.fxo` defines (`ANNO117-06-SHADERS.md`), giving an effective diffuse
  alpha threshold of about **0.32699** (`3t^2 - 2t^3 = 0.3`, `t = alpha/0.9`). `diffuseAlpha` has already had
  `ComputeCameraAngleDependentAlpha` subtracted (vanish start 0.30, end 0.10, scaled by `leafMask`,
  `functions_vegetation.fxh:28-47`, called at `model_common.fxh:578/660`). The final deferred shading pass
  skips the alpha test when `ENABLE_DEFERRED_DEPTH_PREPASS` is defined (`model_common.fxh:686-687`).
  `ENABLE_USE_ALPHA_DITHERING` (`model_common.fxh:598-600/690-692`) dithers only the **object fade alpha**
  `input.Color.a` via `DitheredClip` (2×2 pattern from `screenPos.x*0.4 - screenPos.y*0.9`, `functions.fxh:1033-1041`),
  not the texture cut-out alpha; `model_tree.fx:45-48` even keeps `ALPHA_TO_COVERAGE_ENABLED` disabled under
  MSAA because of forest flicker. So the cut-out silhouette itself is a hard 1-bit alpha test; the game's
  smooth leaf/fence edges come from SMAA T2x (jittered scene + colour-luma edge detection + blend + 2-subsample
  resolve + temporal filter), not from a dedicated cut-out filter.
- **Viewer status (2026-12-27, read-only):** `rust/files/src/taa_117.rs` and `rust/render/src/over_time/`
  already implement the shipped `smaa.fx` chain (§10), so the old remark in `docs/shared/engine/shaders-117-1800.md`
  ("SMAA for 117: multisampling stands in") is superseded. Remaining gaps relative to the engine:
  1. the gaps already listed in §10.3 (empty-background cover, 64-frame rest, no edge sample list — same
     result, portrait/upscaling left out, no `RTT_SMAA_PRECALCULATION` bake);
  2. the viewer's cut-out depth prepass uses a **linear** `a < u_alpha_cutoff` test
     (`rust/render/shaders/depth.frag:129-131`, `scene.frag:970-975`, cutoff read from compiled
     `MATERIAL_ALPHA_REF` = 0.3 in `rust/files/src/shaders.rs:605-617`) instead of the game's
     `smoothstep(0.0, 0.9, a) >= 0.3` test (effective cutoff ≈ 0.327, so viewer cut-out edges are slightly
     thicker at low alpha);
  3. `cSrcDims`/`cDstDims` are both the same internal size in the viewer; the game fills them from two
     separate targets (`renderer+0x560+8` scene colour and `smaa+0x18` `RT_SMAA_EDGES`), so a differing
     source/target resolution would change `convFactor` in `csSMAABlend` (`smaa.fx:1788`).
- **Residual UNKNOWNs:** the protected callers touching SMAA targets at `0x149914116` (`0x1426494b0`,
  `0x142649880`) and `0x151c6f06e`/`0x1547c638a` (≥ `0x1478ed000`) are UNKNOWN and were not read; which code
  bakes `RTT_SMAA_PRECALCULATION` at startup is still UNKNOWN; the full layout of the `renderer+0x560`
  target bundle (who writes `+8`, `+0x10`, `+0x48` per pass) is outside this job.
