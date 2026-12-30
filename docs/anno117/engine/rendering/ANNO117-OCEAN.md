# Anno 117 ocean engine map

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

The Anno 117 sea end to end: the two shipped effects (a deferred surface and a separate wave-spectrum simulation), the
constant blocks and entry points they declare, what `Anno117.exe` names, what is still unknown, and the viewer status.
Anno 117 only: no Anno 1800 address or behaviour is evidence here. The Anno 1800 water system is a different forward
path and has its own map (`docs/anno1800/engine/rendering/ANNO1800-WATER-ENGINE-MAP.md`).

Labels: **PROVEN** (shipped file or decoded byte/instruction), **INFERRED** (reason given), **UNKNOWN** (with what was
tried), **NOT FOUND**. Viewer status: EXACT / CLOSE / APPROXIMATE / MISSING / UNKNOWN.

**Evidence-base correction (2026-12-05; supersedes the 2026-11-30 "packed exe" note).** `Anno117.exe` is **not**
packed in the sense that note claimed: Binary Ninja's view (view_1, `tools/Anno117.exe.bndb`) is the same file at the
same addresses, and BN reads `CEngineSettings` at `0x14555f918`, the address the on-disk PE section table gives
(PROVEN 2026-12-05). The "BN" addresses that this map had before that day (`0x1451e4818..0x1451e4f90`) are the **Anno 1800**
addresses of the same strings; the byte search of both executables is
`research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`. The exe *is* protected at its entry and its
section names are non-standard (code also lives in `.rdata`/`.udata`; see `docs/anno117/engine/ANNO117-ENGINE-MAP.md`
§1-§2), but file, BN and instruction addresses are one address space. Byte-scan VAs are therefore valid when computed
with the PE section table; UTF-16 strings still have no BN string-index entry and are marked as such.

## Contents

- [Open issues](#open-issues)
- [1. What the engine ships](#1-what-the-engine-ships)
- [2. The surface: `water_ocean.fx`](#2-the-surface-water_oceanfx)
- [3. The simulation: `ocean_simulation.fx`](#3-the-simulation-ocean_simulationfx)
- [4. What `Anno117.exe` says](#4-what-anno117exe-says)
  - [4.1 Wave and churn particles, physical-wave and foam maps (job 1, 2026-12-26)](#41-wave-and-churn-particles-physical-wave-and-foam-maps-job-1-2026-12-26)
- [5. Open questions and searches](#5-open-questions-and-searches)
- [6. Viewer status](#6-viewer-status)
- [7. Next steps](#7-next-steps)
- [Pictures that float on the sea: `model_ocean_decal.fx` (ShaderID 26, 22 materials; 2026-12-27)](#pictures-that-float-on-the-sea-model_ocean_decalfx-shaderid-26-22-materials-2026-12-27)
- [Model water wind: starting heading, drift, state and shader reads (job 122, 2026-12-27, installed exe)](#model-water-wind-starting-heading-drift-state-and-shader-reads-job-122-2026-12-27-installed-exe)
- [Job 69: how the wind turns in Anno 117 (2026-12-27, installed exe, raw `code`; addresses < 0x1478ed000)](#job-69-how-the-wind-turns-in-anno-117-2026-12-27-installed-exe-raw-code-addresses--0x1478ed000)
- [Job 63 (c): does the wind reach the water? (2026-12-27, installed exe, plain code)](#job-63-c-does-the-wind-reach-the-water-2026-12-27-installed-exe-plain-code)
- [CWaterManager (MT_WATER) and the shared wave clock (job 123, 2026-12-27, installed exe + shipped data)](#cwatermanager-mt_water-and-the-shared-wave-clock-job-123-2026-12-27-installed-exe--shipped-data)
  - [1. Identity: MT_WATER = id 30 = `rd3d::CWaterManager` (PROVEN)](#1-identity-mt_water--id-30--rd3dcwatermanager-proven)
  - [2. Shared wave clock: `CWaterManager+0x64850` (PROVEN, rate 1.0 s/s)](#2-shared-wave-clock-cwatermanager0x64850-proven-rate-10-ss)
  - [3. `cbWater`: the 136-byte block at `water+0x64868` (PROVEN)](#3-cbwater-the-136-byte-block-at-water0x64868-proven)
  - [4. OceanSimulator (`water+0x4710`) and the water FFT simulation (PROVEN)](#4-oceansimulator-water0x4710-and-the-water-fft-simulation-proven)
  - [5. Shipped water parameters, textures and effects (PROVEN, shipped data + exe)](#5-shipped-water-parameters-textures-and-effects-proven-shipped-data--exe)
  - [6. Water passes: registration, order and gates (PROVEN; callbacks in installed exe)](#6-water-passes-registration-order-and-gates-proven-callbacks-in-installed-exe)
  - [7. Viewer status (read-only check of current Rust/Python code; gaps)](#7-viewer-status-read-only-check-of-current-rustpython-code-gaps)
  - [8. UNKNOWNs and protected targets (not inspected)](#8-unknowns-and-protected-targets-not-inspected)
  - [9. What an object's water lacks, and what an open sea would take (renderer chat, 2026-12-27; read, nothing built)](#9-what-an-objects-water-lacks-and-what-an-open-sea-would-take-renderer-chat-2026-12-27-read-nothing-built)
- [Model water: every shipped material beside our reader (window chat, 2026-12-27)](#model-water-every-shipped-material-beside-our-reader-window-chat-2026-12-27)
- [Model water: the shipped shader beside ours, line by line (renderer chat, 2026-12-27)](#model-water-the-shipped-shader-beside-ours-line-by-line-renderer-chat-2026-12-27)

## Open issues

- The sea itself (`water_ocean.fx`, `ocean_simulation.fx`) is not drawn. What it would take, 18 parts: "[9. What an object's water lacks](#9-what-an-objects-water-lacks-and-what-an-open-sea-would-take-renderer-chat-2026-12-27-read-nothing-built)".
  The user had the earlier stand-in removed (2026-12-20) and has not decided on a new one.
- The body of the surface pass is protected (`0x14a5db820`): UNKNOWN. The other UNKNOWN places of the water manager: "[8. UNKNOWNs and protected targets](#8-unknowns-and-protected-targets-not-inspected)".
- Object water: six differences between the shipped shader and ours, listed in "[Model water: the shipped shader beside ours](#model-water-the-shipped-shader-beside-ours-line-by-line-renderer-chat-2026-12-27)". Job D4.
- Object water: `BRDF_FLAG_DISABLE_GI` for the probes on water and glass was not looked at.
- Object water: what our reader gives for a number that a material leaves out was read, not counted over all 851 materials.
- Pictures that float on the sea (`model_ocean_decal.fx`) write no depth here; their place among the passes is UNKNOWN.
- From the older build and not asked again in the installed exe: the sections "Open questions and searches" and "Next steps".

## 1. What the engine ships

The viewer's 117 ocean gate says *"Anno 117 renders its sea with `ocean_simulation.fx`"* and marks it INFERRED. Both
files ship, and they are different systems:

- `data/shaders/fx/ocean_simulation.fx` (30,106 B) is the **wave-spectrum FFT simulation** (compute only, no surface
  pass), §3.
- `data/shaders/fx/water_ocean.fx` (49,737 B) is the **sea surface**: vertex + pixel passes that render into the
  deferred G-buffer with a velocity target, §2.

So the sea is `water_ocean.fx`; `ocean_simulation.fx` feeds it. The viewer text is corrected in §6.

Other water effects 117 ships (shipped-file PROVEN): `water_physical_waves.fx` 15,091 B, `water_reflection.fx` 2,142 B,
`water_cluster_flow.fx` 11,048 B, `local_water_area.fx` 2,543 B, `water_inland_water.fx` 86,455 B,
`water_effects.fx` 17,572 B, `model_water.fx` 33,949 B, `model_ocean_decal.fx` 10,912 B.

## 2. The surface: `water_ocean.fx`

PROVEN, from the shipped source. Per-call block (the only root descriptor block in the file):

```
root_descriptor_often_changed cbuffer cbOceanRenderingPerCall
{
    float4x4 cMtxOceanLocal;
    float4x4 cMtxOceanWorld;
    float3   cLocalEye;
};
```

Vertex input is **`float2 PositionOS : SV_Position`** — two floats per ocean vertex (a patch grid, no height/normal
payload). `vsOcean` outputs: `SV_Position`, `PhysWaveHeight`, `WaterDepth`, `PositionWS` (with choppy displacement),
`PositionWS2` (without), `PositionPS`, and a velocity lane — one packed `VELOCITY_TYPE` when
`ENABLE_VERTEX_SHADER_VELOCITIES` is defined, otherwise both `CurrPositionPS`/`LastPositionPS`.

Pixel outputs (deliberately matching the deferred G-buffer struct `PSOutRTTDefault`):

```
SV_Target0 Color   SV_Target1 Alpha   SV_Target2 Velocity
```

Techniques and their render targets (PROVEN, technique `RenderTarget =` lines):

| technique | render target |
|---|---|
| `PatchInner` | `RTT_DEFAULT_WITH_VELOCITY` |
| `PatchBoundary` | `RTT_DEFAULT_WITH_VELOCITY` |
| `MaskPatchInner` / `MaskPatchBoundary` | `RTT_REFLECTION_MASK` |
| `PatchInnerWireframe` / `PatchBoundaryWireframe` | `RTT_DEFAULT_WITH_VELOCITY` |
| `MaskPatchInnerWireframe` / `MaskPatchBoundaryWireframe` | `RTT_REFLECTION_MASK` |
| `OceanWetnessMask` | `RTT_WETNESS_MASK` |

The effect defines `ENABLE_SHADER_AA`, `FADE_OUT_UNDERWATER_UNDISCOVERED_TINTING` and `ENABLE_REFLECTION_MAP` in the
source head (per-variant defines are in the `.fxo`, not read here).

**Consequence for the viewer:** the 117 sea is a deferred pass writing colour + alpha + velocity, with a separate
reflection mask and a wetness mask. The viewer has no deferred G-buffer, no velocity target and no wetness pass, so the
117 sea is **MISSING** (the gate that suppresses the 1800 forward ocean on 117 data is correct but leaves no sea).

## 3. The simulation: `ocean_simulation.fx`

PROVEN, from the shipped source. Constant blocks:

```
root_descriptor cbuffer cbFFTPerCall
{
    uint  cThreadCount;
    uint  cOStride;
    uint  cIStride;
    uint  cPStride;
    float cPhaseBase;
};
cbuffer cbSpectrumConstants { uint cIsDy; };
```

The radix kernel is the 8-point butterfly with 1/8 and 3/8 twiddles (`COS_PI_4_16` = 0.7071067811865475,
`TWIDDLE_1_8` = (c, −c), `TWIDDLE_3_8` = (−c, −c)) over `groupshared float2 fftStorage[FFT_MAX_MAP_SIZE]`;
input/temp are array textures indexed `uint3(x, y, z)` (`cIFFTInput`, `cIFFTTemp`).

Entry points and group sizes (PROVEN, `[numthreads]` lines):

| entry | numthreads | technique |
|---|---|---|
| `csInitWaveSpectrum` | 16,16,1 | `InitWaveSpectrum` |
| `csUpdateWaveSpectrum` | 16,16,1 | `UpdateWaveSpectrumCS` |
| `csFFTRadix8Vertical` | 1, `FFT_MAX_MAP_SIZE`/8, 1 | `OceanWaveIFFTVertical` |
| `csFFTRadix8Horizontal` | `FFT_MAX_MAP_SIZE`, 1, 1 | `OceanWaveIFFTHorizontal` |
| `csFFTRadix2Vertical` | 1, `FFT_MAX_MAP_SIZE`, 1 | `OceanIDFTRadix2Vertical` |
| `csFFTRadix2Horizontal` | `FFT_MAX_MAP_SIZE`, 1, 1 | `OceanIDFTRadix2Horizontal` |
| `csOceanWaveGradients` | `FFT_GRADIENTS_THREAD_GROUPS`², 1 | `OceanWaveGradients` |
| `csOceanWaveHeightsWriteReadback` | 8,8,1 | `OceanWaveHeightsWriteReadback` |

`FFT_MAX_MAP_SIZE`, `FFT_GRADIENTS_THREAD_GROUPS` and the variant defines are compile-time values of the shipped
`.fxo`; they are **UNKNOWN** here. The next step is to hash the source, pick the 117 cache variant and dump its defines
with `FxoProbe`; the 1800 numbers are not copied in.

The engine has both a radix-8 and a radix-2 path (`OceanWaveIFFTVertical/Horizontal` vs
`OceanIDFTRadix2Vertical/Horizontal`) — two schedules exist in 117, unlike the single 8-radix schedule the 1800 chain
uses; which one runs for which map size is UNKNOWN.

## 4. What `Anno117.exe` says

The executable names all three effects as UTF-16 strings. UTF-16 has no BN string-index entry, so the noted
byte-scan VAs are not wrong because of packing — they are simply not BN-indexed. They are not repeated here until
each is re-read in BN.

The engine's render-target names are ASCII and **BN-readable in one block at `.udata` `0x145561c98..0x145562198`**
(45 `RTT_*` strings, PROVEN by byte search + BN read 2026-12-05): `RTT_SHADOW_VOLUME` `0x145561c98`, `RTT_SHADOW`
`0x145561cb0`, `RTT_NORMALS_WITHOUT_VELOCITY` `0x145561cc0`, `RTT_NORMALS` `0x145561ce0`, `RTT_WETNESS_MASK`
`0x145561cf0`, `RTT_DEFAULT_WITH_VELOCITY` `0x145561d08`, `RTT_DEFAULT_WITHOUT_DEPTH` `0x145561d28`,
`RTT_DEFAULT_DEPTH` `0x145561d48`, `RTT_DEFAULT` `0x145561d60`, `RTT_BACKBUFFER` `0x145561d70`,
`RTT_PARTICLES(_VOLUME/_DOWNSCALED)` `0x145561ed8..0x145561f10`, `RTT_SKIN*` `0x145561f20..0x145561f40`,
`RTT_MSAA_TRANSPARENCY*` `0x145561f50..0x145561f70`, `RTT_OUTLINE` `0x145561f88`, `RTT_LOCAL_SHADOW` `0x145561f98`,
`RTT_SMAA_*` `0x145561fb0..0x145561ff8`, `RTT_GI_SAMPLE` `0x145562010`, `RTT_EQUIRECTANGULAR_COLOR` `0x145562020`,
`RTT_PROP_DENSITY_MAP*` `0x145562040..0x145562060`, `RTT_TERRAIN_BAKE*` `0x145562078..0x1455620b0`,
`RTT_OCEAN_RAYTRACE_MASK` `0x1455620c8`, `RTT_WATER_REFLECTION` `0x1455620e0`, `RTT_OCEAN_FOAM` `0x1455620f8`,
`RTT_PHYSICAL_WAVES` `0x145562108`, `RTT_GUI` `0x145562120`, `RTT_POST_OUTPUT` `0x145562128`,
`RTT_POST_INTERMEDIATE` `0x145562138`, `RTT_DEFAULT_DEPTH_COPY` `0x145562150`, `RTT_DESATURATE_MASK` `0x145562168`,
`RTT_REFLECTION_MASK` `0x145562180`, `RTT_REFLECTION` `0x145562198`, `RTT_UNKNOWN` `0x1455628c8`.

**Correction:** the block `0x1451e4818..0x1451e4f90` that this map quoted before 2026-12-05 is the **Anno 1800** block (same strings,
different game). In particular `RTT_SKY_CUBEMAP` does **not** exist in Anno117.exe at all (0 occurrences,
`ANNO117-STRING-VA-CROSSCHECK.tsv`), and `RTT_DEFAULT_WITH_VELOCITY` **is** a 117 engine string (0x145561d08) — the
earlier note had both backwards. The 117 water shader's `RenderTarget = RTT_DEFAULT_WITH_VELOCITY` therefore names a
real 117 RTT; how the engine maps the name to a target and format is UNKNOWN (the registration code has not been
traced).

What that means for claims: the *shipped shaders* are PROVEN to exist and their contracts are PROVEN; the *engine
wiring* (loader, dispatch sizes, constant writers) is not yet traced.

### 4.1 Wave and churn particles, physical-wave and foam maps (job 1, 2026-12-26)

All addresses here are the installed `Anno117.exe` (see the build note at the top of this file). This is the 117 counterpart of
`ANNO1800-WATER-ENGINE-MAP.md` §6.3; the two games are decoded separately and their constants are not shared.

**Shipped data (PROVEN, archive census).** **[Job 189, confirmed 2026-12-29 in substance; corrected count below; see "Job 189".]** No building `.cfg` of Anno 117 contains a wave or churn particle. 88 active
shipped `.cfg` files reference one of the 8 active `.rdp` files containing `<WaveParticle>1<` or `<ChurnParticle>1<`: **[Job 189, WRONG/ambiguous, 2026-12-29: today 76 distinct `.cfg` for 8 active `.rdp` (79 pairs) + 13 distinct for 11 `_deprecated` `.rdp` = 88 total (93 pairs); see "Job 189".]**
`data/base/graphics/library/effects/water/rdp/ship_wave_01` (67 cfg), `impact_wave_mid_01` (1), `impact_wave_mid_02`
(0 cfg; shipped but unreferenced), `ocean_wave_huge_01` (1), `dlc01/.../churn_big_01` (5; `<ChurnParticle>`),
`dlc01/.../churn_small_01` (1; `<ChurnParticle>`), `dlc01/.../impact_wave_big_01` (1; `<WaveParticle>`),
`dlc03/.../egyptian_ship_wave_01` (3; `<WaveParticle>`). The only `.cfg` under a `buildings` path is
`data/base/graphics/roman/buildings/wonders/coliseum/events/naumachia/ship/celtic_voada_ship.cfg`, a ship config inside
the Coliseum event; the remaining categories are ships/units 64, wildlife 14, library effects 7, quest 2. An
additional 11 old files under `data/base/graphics/library/effects/_deprecated/particles/` mirror the Anno 1800 names
(`water_wave_ship_move_01_loop`, `water_splash_large_we_01`, etc.); the active 117 streams are the 8 above. So the
ship wake (`ship_wave_01` + churn in DLC01) comes from ship/unit configs; buildings and fountains have none, and
`model_water.fx` does not sample the physical-wave or foam maps (`+0xF0` and the foam map of this section).

**Settings, resources and formats (PROVEN).** The water quality applier `0x1422a92e0` writes `settings+0x154` =
0 / 1280 / 1280 / 1440 for levels 0..3 (and `+0x158` 16/32/64/128, `+0x14c` 0.5/0.5/0.5/1.0). Level 3 gives a
1440×1440 map; with `[0x14632392c] = 0.125 m/texel` its world side is `W = 0.125*Wtex` = 180 m (1280 gives 160 m;
level 0 has Wtex=0). `settings+0x15F` is the physical-waves switch; `0x14afb8640` adds the
`PHYSICAL_WAVES_ENABLED` define to `water_ocean.fx` when it is set (and the other effects are loaded by
`0x14260af20`/`0x14260d200`). `+0x15C` and `+0x15D` are the planar-reflection switches of `0x14260d200`.

The render/camera object at `[0x1472E72F8]` (TAA doc reaches its camera list at `+0x208`; the same object holds the
water maps of the next list) gets its resources lazily in `0x14260d200` → `0x14260d5e0`:
- `+0xF0` = RTT `RT_PHYSICAL_WAVES` (logical RTT id `0x11`, created via `0x1426053f0`); state map, two channels:
  shader `Texture2D<float2> cPhysicalWavesMap`, UAV `RWTEX_FORMAT("rg16f") cPhysWavesRT0`; channels x = current
  height, y = previous height.
- `+0xF8` = RTT `RT_OCEAN_FOAM` (id `0x12`); RGBA8 map: x = WaveFoam (FFT), y = PhysicalFoam, z = Churn, w unused;
  temp UAV `RWTEX_FORMAT("rgba8") cOceanFoamRT0`.
- `+0x100` = `WaterManager.PhysicalWaveTmp` and `+0x108` = `WaterManager.OceanFoamTmp`, both created by the protected
  helper `0x142604710` (`jmp 0x14af8edb0`) with width/height `settings+0x154`; formats match the two UAVs above.
- The shader contract (`water_physical_waves.fx:11-16`) is `Texture2D<float2> cPhysicalWavesMap`,
  `Texture2D cOceanFoamMap`, `RWTexture2D<float2> cPhysWavesRT0` (`rg16f`), `RWTexture2D<float4> cOceanFoamRT0`
  (`rgba8`). The exact RTT descriptor format dwords are not re-read here; the channel counts and 16/8-bit widths are
  PROVEN from the declarations and the copy pairing.

**Step gate, window and texel shift (PROVEN).**
- The step gate is `0x14260e190` (registered as a table pointer at `0x145595690`). It returns immediately unless the
  view/context byte `[0x14746F0C8]+0x3C0` is set. Otherwise it clears the flag `[renderer+0x21C]` and, if
  `settings+0x15F` is on, reads `now = [[0x14746F610]+0x3DC8]+0x2C` (integer milliseconds of the current view) and
  checks `[[0x1472E72E0]+0xBC] & 2` (forced step) or `now >= [renderer+0x218]` (next due time). On a step:
  `[renderer+0x21C] = 1`; if `now - scheduled >= 0xA5` (165 ms) `scheduled = now + 0x21`, else `scheduled += 0x21`
  until `scheduled > now` (`0x21` = 33 ms, ~30.3 Hz); at most one boolean step per frame.
- `0x14260bf80` (callback also reachable as vtable slot `0x1455956b0`) calls window update `0x14260fd40`, then
  writes per-frame constants. `0x14260fd40` returns unless `[renderer+0x21C]` is set, `+0xF0/+0xF8` resources exist
  and byte `+0x118` is set. It saves the old current window (`+0x24C` origin.x, `+0x250` origin.z, `+0x254` size)
  into the **previous window** `+0x230/+0x234/+0x238` (the first 16 bytes `+0x23C..+0x248` are a ray scratch copied
  to `+0x220..+0x22F`) and computes the new current window:
  - `Wtex = [settings+0x154]`, `W = Wtex * [0x14632392c] (0.125)`, stored in `+0x254`.
  - default centre `center.xz = eye.xz + 0.5*W*forward.xz` (camera fields in `[0x1472E7218]`; `0x14260ff37..0x14260ffdb`
    with `[0x146323af0] = 0.5`). If `eye.y > [0x146324270] = 5` and the normalized ray's y is
    `< [0x146324800] = -0.26` (`0x142610074..0x14261009b`), it calls the ray/plane intersection `0x14227d7f0` with
    plane y = 5 (`(0,1,0,-5)` built at `0x1426100cf..0x1426100f3`) and uses the hit's xz as centre.
  - `origin = floor((center - W/2) * [0x1463242f0] = 8) * 0.125 + [0x146323af0] = 0.5`
    (`0x142610108..0x1426101c9`, round-down `vroundss ... 1`); written to `+0x24C/+0x250`.
  - `cSettings1.xy`: if the old size `+0x238 == 0`, both are `-9999` (`0x1426101e5..0x142610204`, sentinel
    `-9999` at `[0x146324a28]`; the shader discards old contents when `cSettings1.x <= -5000`); otherwise
    `round_half_up((origin_new - origin_prev) / W_prev * Wtex)` (`0x14261020a..0x142610286`, nearest with
    fraction == 0.5 rounded up). `.zw = 1/Wtex` (`0x1426102b4..0x1426102c0`). This is different from 1800's floor and
    has a zero-size reset.
  - `cbWaterPhysicalWaves` at `[renderer+0x158]`: cSettings0 (`+0x158..+0x164`) = `(origin.x, origin.z, W, W)`;
    cSettings1 (`+0x168..+0x174`) = `(shift.x, shift.y, 1/Wtex, 1/Wtex)`.
- After the window update `0x14260bf80` writes the per-frame block at `[renderer+0x2C]`:
  `cPhysicalWaves` (`+0x2C..+0x38`) = current `(origin.x, origin.z, 1/W, 1/W)`;
  `cPhysicalWavesPrev` (`+0x3C..+0x48`) = previous `(origin.x, origin.z, 1/W_prev, 1/W_prev)`;
  `+0x4C` = water time `[renderer+0x1BC]`; `+0x50 = 0`; and binds the surface water maps.

**Passes 0x0d (Wave Particles, Churn Particles) and 0x19 (Physical Waves Simulation) (PROVEN).**
- Pass `0x0d` is registered at `0x1422ad061` ("Wave Particles", MT index `0x0e` = MT_PARTICLE) and `0x1422ad086`
  ("Churn Particles", MT_PARTICLE). Wave callback `0x1422ae560` = `mov edx,1; jmp 0x142634410`; Churn callback
  `0x1422ae570` = `jmp 0x142634060`. `0x142634060` first binds `[renderer+0xF8]` (`RT_OCEAN_FOAM`) through
  `0x14246f030`, then calls `0x142634410(pass, 2)`. `0x142634410` looks up the particle layer list in the particle
  manager `[0x1472E7288]` by type via `0x1425a3270` (type 1 wave, type 2 churn; it tests `[layer+0x155]` **[Job 189, WRONG, 2026-12-29: `+0x155` is the effect ready byte `[[0x1472e7288]+0x1e0]+0x155` (`0x142634496`), set by `0x1424e8bd0`; `+0x10` is `[pass+0x10]`; see "Job 189".]** and
  `[pass+0x10]`) and walks the list, issuing draws (particle renderer vtable `+0xC8`). The draw technique in
  `particle_bindless.fx` is `ParticleWave` (target `RTT_PHYSICAL_WAVES`) or `ParticleChurn` (target `RTT_OCEAN_FOAM`).
- Both use `sbWaveParticle`: ZEnable FALSE, CullMode NONE, ZWriteEnable FALSE, `ADDITIVE_ALPHA_BLEND_STATES`
  (SrcBlend SRC_ALPHA, DstBlend ONE, SrcBlendAlpha ZERO, DstBlendAlpha ONE). VS for `PT_WAVE`/`PT_CHURN`
  (`particle_bindless.fx:505-560, 915-925`) keeps the quad in the y=0 plane (`outPositionOffsetWS = (x,0,z)`),
  skips LOD/view-angle fade/colour boost/scattering, `output.Color = color * PerConfig.Color`, degenerates below
  alpha 0.01, and projects with `PositionPS.xy = mad((positionWS.xz - cPhysicalWavesPrev.xy) *
  cPhysicalWavesPrev.zw, (2,-2), (-1,1))`, `z = 0.5`, `w = 1`. It therefore writes in the **previous window**
  (`cPhysicalWavesPrev`), i.e. the texel frame of the RTT before the new step's shift. PS (`:2204-2305`): bindless
  atlas crop; `scale = sqrt(1 + max(0, cTimer.y - 1/30)*30)`; `psWaveParticle` computes
  `amount = 2.0 * texSample.x * Color.r * Color.a * scale`, `clip(amount - 1e-5)`, outputs
  `float4(0, amount, 0, 1)` (adds to physical map y = old height to inject the wave impulse);
  `psChurnParticle` computes `amount = 0.1 * texSample.x * Color.r * Color.a * scale`, outputs
  `float4(0, 0, amount, 1)` (adds to foam z = churn).
- Pass `0x19` is registered at `0x1422ad1b7` **[Job 189, WRONG, 2026-12-29: `0x1422ad1b7` is `lea rax,[name]`; call `0x1422b5170` is at `0x1422ad1d7`; see "Job 189".]** ("Physical Waves Simulation", MT index `0x1e` = MT_WATER);
  callback `0x1422ae610` loads `rcx = [0x1472E72F8]` and jumps to `0x14260ec30`. The compute callback checks
  `[renderer+0x21C]`, the pause/disable mask `([0x14746F0C8]+0x220 & 0x20000000000000) == 0`, weather
  `[0x1472E7260]+0x20` and `[[weather+0x20]+0x78]` non-null, resources `+0xF0/+0x100/+0xF8` non-null, view
  `[+0xA0]` non-null and `[view+0x155]`, and renderer byte `+0x118`. It binds the compute shader (slot offsets via the
  binder `0x14260f200`; the binder's r14 is base+0x20):

  | shader slot | shader variable | source |
  |---|---|---|
  | renderer `+0x128` | `cPhysicalWavesMap` (input) | `RT_PHYSICAL_WAVES+8` (`+0xF0`) |
  | `+0x130` | `cOceanFoamMap` (input) | `RT_OCEAN_FOAM+8` (`+0xF8`) |
  | `+0x138` | `cWaterFlowMap` (input) | `[[weather+0x20]+0x78]+0x88` (texture; `+0x9A==4` test) |
  | `+0x140` | `cPhysWavesRT0` (UAV, `rg16f`) | `PhysicalWaveTmp` (`+0x100`) |
  | `+0x148` | `cOceanFoamRT0` (UAV, `rgba8`) | `OceanFoamTmp` (`+0x108`) |
  | `+0x150` | `cDepthBuffer` | `[[0x1472E72F0]+0x560]+0x48` |

  It dispatches `ceil(settings+0x154 / 8)` groups per axis (`0x14260ee1d..0x14260ee26`; 160/180 groups at the two
  used sizes) with 8×8×1 threads (the literal 8s passed to `PHYSWAVES_THREAD_GROUPS_X/Y` at `0x14aface55`/
  `0x14aface70`; `water_physical_waves.fx` `[numthreads]`). After the dispatch it calls the thread-local command
  context (TLS `[gs:0x58] → +0x180 → +0x10`, vtable slot `+0x168`) twice: once with `RT_PHYSICAL_WAVES` (`+0xF0+8`)
  and `PhysicalWaveTmp` (`+0x100`), once with `RT_OCEAN_FOAM` (`+0xF8+8`) and `OceanFoamTmp` (`+0x108`). The compute
  writes only the two UAV temp maps and every surface shader reads the two RTTs, so the copy direction is
  **temp → RTT** (`PhysicalWaveTmp → RT_PHYSICAL_WAVES`, `OceanFoamTmp → RT_OCEAN_FOAM`) PROVEN by the UAV/SRV
  bindings; the slot's own function name is in the unresolved command-context layer (UNKNOWN name).
- `water_physical_waves.fx:35-260` (`csPhysicalWaves`) uses `texCoord = saturate((dtID+0.5)*cSettings1.zw)`,
  `pixelCoord = dtID + cSettings1.xy`, `posWSXZ = texCoord*cSettings0.zw + cSettings0.xy`, FFT displacement for the
  sampling position, `c2 = 64`, `acceleration = 64*(S+W+E+N - 4*cur)`, `dt = 1/(16 + coastHeightFac*64)` with
  `coastHeightFac = pow(1 - saturate(-terrainHeight/2),6) * waterInfo.Beach`, Verlet
  `wave.y = cur; wave.x = 1.99*cur - 0.99*old + 0.5*acceleration*dt*dt`; foam decays with snap:
  `foam.x = <0.06 ? 0 : foam.x*0.950` (FFT), `foam.y = <0.06 ? 0 : foam.y*0.915` (physical),
  `foam.z = <0.06 ? 0 : foam.z*0.900` (churn); normal/choppy offset `choppyOffset = (float2(E,N) - cur)*0.25` is
  used only for foam here (117 stores no normal map). It adds FFT/coast/contact/prop-visibility/shore source terms as
  in the 1800 compute (`water_physical_waves.fx` lines 100-260), then writes `cPhysWavesRT0 = float2(wave.x, wave.y)`
  (`rg16f`) and `cOceanFoamRT0 = foam` (`rgba8`). `LoadPhysicalWaves`/`LoadOceanFoam` return zero when
  `cSettings1.x <= -5000` or the texel is outside the map, which is the first-frame/reset case.

**How 117 mixes it into the sea, inland water and models (PROVEN).**
- `water_ocean.fx` (117) VS: `physWaveHeight = cPhysicalWavesMap0` sampled at
  `ComputePhysicalWavesTexCoords(positionWS)` (cbPerFrame `cPhysicalWaves`, `(posWS.xz - xy)*zw` with
  `RENDERTARGETCOORDS2D(..., false)`), `physWaveHeight = AbsPow(physWaveHeight, 0.8)*0.35`, added to
  `posLocal.y`; choppiness from `SamplePhysicalWavesChoppy` (`water_physical_waves` old-height y neighbors,
  `(E,N-cur)*0.25`) × 0.5 added to `posLocal.xz` (`water_ocean.fx:138-168`). PS: `SamplePhysicalWavesNormal` reads
  the **old height y** at 5 taps on `cPhysicalWavesMap0` with `normalModifier = 1.4` (`nx = 1.4*(W-E)`,
  `ny = 1.4*(S-N)`), turns it into `physicalNormalWS = (nx, sqrt(saturate(1-dot(nx,ny))), ny)`, and combines
  `normal = normalize(normal*2 + physicalNormalWS)` (`functions_water.fxh:1313-1350`, `water_ocean.fx:297-312`);
  the texcoord is jittered by ±0.001·noise3D in `AddPhysicalNormals`. `GetFoamInfo` samples `cOceanFoamMap` RGBA
  (`x WaveFoam, y PhysicalFoam, z Churn`), `isThereFoam = saturate(waterInfo.Foam + WaveFoam + PhysicalFoam +
  contactFoam)`; `BlendFoamColor` builds dynamic foam from WaveFoam/PhysicalFoam with fine/coarse static foam
  (`water_ocean.fx:277-415`). Churn (`z`) is used twice: `ComputeChurnScattering` (`functions_water.fxh:898-952`)
  ray-marches 4 steps × 0.05 m along the refraction direction, samples `cOceanFoamMap.z` with 3D `cChurnNoise`
  (remap 0.75..1, depth fade `smoothstep(-0.85, 0, y)`, density = noise·churn·yScale, optical depth 0.6/1.0 per
  step), adds `churn.Inscatter` to the diffuse part of the surface colour and adds
  `churn.FoamIntensity = 5*dot(inscatter, (0.33,0.34,0.33))` × fine static foam × noise to `finalFoam`.
- `water_inland_water.fx`: `ComputePhysicalWavesTexCoords(surface.PositionWS)`, `SamplePhysicalWavesNormal`,
  flow-direction reductor `saturate(dot(normalize(flow.Direction.xz), physNormal))` sqrt, then
  `combinedNormalWS.xz += physNormal * saturate(reductor * cIWPhysicalWaveIntensity)`; PHYSICAL foam from
  `cOceanFoamMap.y * cIWPhysicalWaveIntensity * surface.PhysicalFoamFactor` (lines 665-692, 1007-1021, 1077-1078)
  with the same `AbsPow(.,1.5)*fine.b + Pow3*fine.g + 0.1*AbsPow*fine.a` formula; it also calls
  `ComputeChurnScattering` (line 1190) when its path runs.
- `include/model_common.fxh` `ENABLE_ALIGNMENT_ON_OCEAN` (variant-dependent): for floating model vertices it
  samples `cPhysicalWavesMap0.x` at `ComputePhysicalWavesTexCoords(currPositionWS.xyz)`,
  `waterHeight = AbsPow(physicalWaves.x, 0.8)*0.35 + GetFFTWaveHeight(currPositionWS, camDist2D, depth, 1)`, then
  sets `currPositionWS.y = lastPositionWS.y = waterHeight` (`model_common.fxh:198-213`). This is the model-side
  coupling to the sea surface.
- `model_water.fx` (117) does **not** reference `cPhysicalWavesMap0`, `cOceanFoamMap`, `cPhysicalWaves` or
  `cChurnNoise`; it uses only the FFT `cWaveGradients`, the static foam texture `cWaterFoamMap` and noise
  (`model_water.fx:94-129, 490, 511-519`). The caustic comment "Let physical waves generate some caustics too"
  (line 174) still samples only FFT `cWaveGradients` in this shipped file.

**Viewer status (117).** The 117 sea itself is MISSING (no deferred G-buffer/velocity/wetness pass, §2). The
particle/simulation path decoded here is PROVEN in the exe/shaders but is not yet built; `model_water.fx` has no
access to the maps in the engine either. The copy slot name and the exact RTT descriptor dwords remain UNKNOWN,
as this section says at each.

## 5. Open questions and searches

Written 2026-12-05 for the older build. Section "CWaterManager (MT_WATER) and the shared wave clock" (2026-12-27, installed exe) names the passes of the
simulation and when they run.

- effect loader functions and the ocean patch grid constants;
- `.fxo` variant defines (`FFT_MAX_MAP_SIZE`, thread groups, velocity define) — needs the cache variant;
- `cbOceanRenderingPerCall` writers (`cMtxOceanLocal`, `cMtxOceanWorld`, `cLocalEye`) and the ocean grid size; the 117
  `RenderQualityOptions`/`CEngineSettings` analogue is the next anchor;
- whether the ocean simulation runs per frame or on demand (`csOceanWaveHeightsWriteReadback` suggests a debug/readback
  path).

## 6. Viewer status

- 117 sea surface: **MISSING** — no deferred G-buffer/velocity/wetness passes; the 1800 forward ocean is suppressed on
  117 data with `NF-OCEAN-117`.
- 117 ocean simulation: **MISSING** — the 1800 FFT chain is not applied to 117 (correct: it is a different schedule and
  a different effect).
- The viewer's `NF-OCEAN-117` message now needs the §1 correction: the sea is **`water_ocean.fx`**, the simulation is
  `ocean_simulation.fx`.

## 7. Next steps

1. Extract the 117 `ocean_simulation.fx` `.fxo` variant (source MD5 → `data/shaders/cache/`), read its defines with
   `FxoProbe` → `FFT_MAX_MAP_SIZE`, thread groups, whether radix-2 or radix-8 is compiled for the shipped map size.
2. Same for `water_ocean.fx` (117): which techniques compile, whether `ENABLE_VERTEX_SHADER_VELOCITIES` is on, and the
   vertex input layout.
3. Trace the effect loader: extend the scanner to follow a `lea blob_base` + immediate offset sequence, or search BN
   data variables in `.xtext` that reference the three strings.
4. Decode the `RTT_DEFAULT_WITH_VELOCITY` / `RTT_REFLECTION_MASK` / `RTT_WETNESS_MASK` registration and formats (the
   deferred G-buffer layout) — that is the prerequisite for ever drawing the 117 sea.

## Pictures that float on the sea: `model_ocean_decal.fx` (ShaderID 26, 22 materials; 2026-12-27)

- PROVEN, shipped shader: it is pulled toward the camera by 0.1 m, without cDepthBiasFactor (:61), and writes its depth in the pass of the normals and in the light (`ZWriteEnable TRUE`, :198, :219, :233).
- PROVEN: it throws no shadow in the sun (0x1424b5cb0 followed for number 26).
- In the viewer: the pull is written (`Pulls::ocean`, rust/files/src/nearer.rs), not compiled. OPEN: it writes no depth here, and its place among the passes is UNKNOWN; it is drawn with what one sees through (`Turn::Last`).

## Model water wind: starting heading, drift, state and shader reads (job 122, 2026-12-27, installed exe)

All addresses are the installed `Anno117.exe` (below `0x1478ed000` unless marked protected). **Protected** means the target is at or above `0x1478ed000`; it was not inspected and is recorded as **UNKNOWN**.

**Why the viewer has a constant starting direction (PROVEN).** The viewer's ripple wind comes from the environment renderer constructor `0x142570cd0` (factory case 35 at `0x1422b5cf8`; class vtable `0x145598ac8`; stored into global **`[0x1472e72e8]`** at `0x142571238 48 89 3D A9 60 D7 04`). The constructor initialises its wind direction to `(1.0, 0.0)`:
- `0x14257124f 48 C7 47 54 00 00 80 3F` (`q[+0x54] = 0x3F800000` → float `+0x54 = 1.0`, `+0x58 = 0.0`), `0x142571257 C7 47 44 CD CC 4C 3E` (`+0x44 = 0.2f`), `0x14257125e C7 47 48 CD CC CC 3E` (`+0x48 = 0.4f`), `0x142571265 48 C7 47 5C 00 00 80 3F` (`+0x5c = (1.0, 0.0)`), `0x14257126d 89 77 64` (`+0x64 = 0`), `0x142571270 48 C7 47 68 00 00 80 3F` (`+0x68 = (1.0, 0.0)`), and `q[+0x4c] = 0` (`+0x4c` heading, `+0x50` strength).
- That `(1.0, 0.0)` is only the environment renderer's *initial* direction; the game replaces it every frame from the live heading (`0x142573450`, in this section). **REPLACED 2026-12-27 for the viewer** ("Job 63 (c)": it takes the live wind now); as it was then: the viewer reads this constructor store: `app/wave_settings_117.py:78-85,144`, `app/water_ripples_117.py:217`, `rust/files/src/ripples_117.rs:89-94,119-125`, `rust/render/src/ripples.rs:72-73`, `rust/render/shaders/ripples_117_spectrum.frag:56-59` emit `const vec2 WIND = vec2(1.0, 0.0)`. Thus the viewer keeps the exe's initial direction for ever.

**Wind-feature settings (shipped data + reader, PROVEN).** WeatherFeature asset GUID **140832** (`assets.xml:233662`) has an empty `<WindFeature>` (`assets.xml:233665`); the values are the defaults in `properties.xml:4623-4628`: `WindIndicatorDecalCfg data/base/graphics/engine/feedback/wind_direction_decal.cfg`, `ChangeAfter_Min 600000`, `ChangeAfter_Max 1200000`, `BlendDuration 120000`, `MaxAngleChange 90` (degrees). Installed reader **`0x142bd3780`** takes them into `arg1` (the WindFeature data block): `WindIndicatorDecalCfg` → `+0x10` (`0x142bd37b8`), `ChangeAfter_Min` → `+0x18` (`0x142bd3821` call `0x14042ead0`), `ChangeAfter_Max` → `+0x20` (`0x142bd3847`), `BlendDuration` → `+0x28` (`0x142bd386d`), `MaxAngleChange` → `+0x30` float (`0x142bd3893` call `0x14042e8e0`).

**Wind scheduler object (PROVEN).** It is a 64-byte object at **`[manager+0xa8]`**; the manager is created by constructor **`0x142d36e90`** (344 B, factory type 175 via `0x142eae6c0` case 175 at `0x142eafac4` → call at `0x142eafad6`). The constructor allocates 0x40 bytes at `0x142d37307`, writes vtable **`0x1456c9b18`** at `0x142d3732e/35`, zeros `b[+0x28]` (`0x142d37338`), `q[+0x30]` (`0x142d3733c`), `q[+0x38]` (`0x142d37340`), and stores it at `manager+0xa8` (`0x142d3734b 48 89 86 A8 00 00 00`). Fields (all read/written by the three ticks below):
- `+0x10` qword blend start (ms) · `+0x18` qword blend end (ms) · `+0x20` float start angle (rad) · `+0x24` float target angle (rad) · `+0x28` byte blending flag · `+0x30` qword next-change time (ms) · `+0x38` float current angle (rad) · `+0x3c` float last sent angle (rad).
- Tick entry: manager vtable `0x1456d0c68` slot 51 (`+0x198`) = **`0x142d388e0`** calls, on `q[manager+0xa8]`: **`0x143bfc830`** (schedule), **`0x143bfca00`** (blend), **`0x143bfcbb0`** (send), at `0x142d388f0/0x142d388f8/0x142d38907`.
- The manager's static global pointer was not written in `0x142d36e90`; its registry location is UNKNOWN.

**Schedule a turn — `0x143bfc830` (PROVEN).**
1. `now` is read from the session clock (`q[gs:0x58]+0x1c0` → `+0x618`, fallback `[[0x1472e6600]+0x98]+0x64`; `0x143bfc837..0x143bfc8b4`). If `now < [obj+0x30]` it returns (`0x143bfc8b8..0x143bfc8cf`); when `now >= [obj+0x30]` it schedules a new turn (`0x143bfc8d5`).
2. Looks up asset **140832** (`mov edx,0x22620`; `0x143bfc8d5..0x143bfc8e7`) and gets its WindFeature block with **`0x142a01b50(asset)`** (`0x143bfc8fe`; returns the block read by `0x142bd3780`). Gets the RNG object from **`0x142d09730()`** (`0x143bfc90f`), state pointer `q[rng+0x48]` (`0x143bfc931`).
3. Reads `MaxAngleChange` (`[rbp+0x30]`, `0x143bfc91d`), `ChangeAfter_Max` (`+0x20`, `0x143bfc922`), `ChangeAfter_Min` (`+0x18`, `0x143bfc926`) and `BlendDuration` qword (`+0x28`, `0x143bfc945`); converts degrees with `vmulss xmm0,[0x146323838] = 0.0174532924` (`0x143bfc94f`).
4. **Wait**: `0x143bfc957` calls thunk `0x1404589b0` (`E9 5B AD E9 07` → protected **`0x1482f3710`**, UNKNOWN body) with `(state, min, max)`; result `r14d` = random integer in `[ChangeAfter_Min, ChangeAfter_Max]`. `next-change = now + r14` (`0x143bfc99b/0x143bfc9d4/0x143bfc9e0`). Exact PRNG/bounds formula UNKNOWN (protected).
5. **Angle change**: `0x143bfc96e` calls **`0x140458ad0(state, -maxrad, +maxrad)`**. `0x140458ad0` calls thunk `0x140458ba0` → protected `0x1482fa620(state)` (`0x140458b4e`, RNG advance, UNKNOWN) and computes `r = ((i[state + i[state]*4 + 8] * 0xF4241) >> 32) / 1000000`; returns `r * (hi-lo) + lo` (`0x140458b53..0x140458b84`; constants `0xF4241`, `1000000`). So the change is uniform in `[-MaxAngleChange, +MaxAngleChange]` with resolution 1e-6 after the protected advance.
6. Writes: `[obj+0x28]=1` (`0x143bfc981`), `[obj+0x20]=[obj+0x38]` (`0x143bfc992`), `[obj+0x10]=now` (`0x143bfc99f`), `[obj+0x18]=now+BlendDuration` (`0x143bfc9a7`), `[obj+0x24]=fmod(current+delta, 6.28318548)` wrapped to `[0,2π)` (`0x143bfc9ab..0x143bfc9e4`), `[obj+0x30]=now+wait` (`0x143bfc9e0`).
- Shipped effect at defaults: a turn every 10–20 min, up to ±90° each side, blended over 120 s.

**Blend the heading — `0x143bfca00` (PROVEN).** If `b[+0x28] == 0` returns (`0x143bfca06..0d`). `now` same clock. If `now >= [obj+0x18]`: `[obj+0x38] = [obj+0x24]` (target) and qword `[obj+0x10]` is zeroed (`0x143bfcb74/0x143bfcb90/0x143bfcb95`); else `share = clamp((now - start)/(end - start), 0, 1)` (`0x143bfcaff` region), `d = fmod(target - start, 2π)`, negative wraps to `[0,2π)`, `d >= π` becomes `d - 2π` (shorter way round), `angle = fmod(start + d*share, 2π)`, negative wraps to `[0,2π)`, stored at `[obj+0x38]` (`0x143bfcb19`, `0x143bfcb35`, `0x143bfcb61`).

**Send the heading — `0x143bfcbb0` (PROVEN).** If `arg2 == 0` and `|current(+0x38) - lastSent(+0x3c)| < 1e-6` returns (`0x143bfcbbc..0x143bfcbe5`). Otherwise takes world `0x140472030()`, current session time, calls `0x143182ee0` (→ protected `0x14e965c80`) or `0x142eb2480` on `q[world+0x68]`/`q[world+0x68]` buffer (`0x143bfcc43..0x143bfccfa`), then thunk **`0x1422d9cd0`** (`E9 1B 05 FF 07` → protected **`0x14a2ca1f0`**, UNKNOWN body) at `0x143bfcd1b` with the serialized key, the time window `now-100 .. now+100` and the two angles (`+0x38` current, `+0x3c` last sent); finally `[obj+0x3c] = [obj+0x38]` (`0x143bfcd4a`). The consumer of this keyframe is protected/UNKNOWN.

**Random heading at session start — UNKNOWN (protected).** The scheduler constructor zeroes `+0x38`/`+0x30`. Manager vtable `0x1456d0c68` slot 24 (`+0xc0`) = thunk `0x142d386c0` → protected **`0x14d6b31a0`** (session/weather apply; body UNKNOWN). The older analysed-copy note records the initial heading drawn uniformly over a full turn at `0x14d65f880`; in the installed exe that address lies inside protected function **`0x14d65cd38`** (21,784 B, ≥ `0x1478ed000`) — **UNKNOWN (protected)**, not inspected.

**Live wind state in the environment renderer — global `[0x1472e72e8]` (PROVEN).** Fields of the 2016-byte object (`0x142570cd0`, vtable `0x145598ac8`):
- `+0x3c` gust (float) · `+0x40` runtime strength add (float, starts 0) · `+0x44 = 0.2f` gust reach · `+0x48 = 0.4f` gust pace · `+0x4c` live heading angle (rad; starts 0; **only writer found is protected `0x14a399640` at `0x14a399767`**, which then calls `0x142573450` at `0x14a39976c`; body UNKNOWN) · `+0x50` strength (0..4) · `+0x54/+0x58` direction `(cos, sin)` · `+0x5c/+0x60` previous direction, `+0x64` previous strength, `+0x68/+0x6c` older direction, `+0x70` older strength (snapshots) · `+0x128/+0x12c` wind vector components `2*cos*S`, `2*sin*S`.
- Gust, computed in environment-renderer per-frame `0x142571f40` (slot 10, vtable `0x145598ac8+0x50 = 0x145598b18`): `V = [[0x14746f610]+0x3dc8]`; `t = fmod(float(i[V+0x2c]) / 50000, 125.663712 = 40π)` (`0x142572023..0x14257202b` call `0x1451e0328=fmodf`), `u = t * 100 * [env+0x48]` (`0x142572030`, `0x142572061`), `gust = sin(u - 0.5*sin(u)) * [env+0x44] * (0.5*sin(0.37)*sin(0.079) + 0.5)` (`0x14257206a..0x1425720ae`; constants 0.37 at `0x146323a5c`, 0.079 at `0x1463238d8`, 0.5 at `0x146323af0`), stored `[env+0x3c]`. Bit `0x4000000000` of `[[0x14746f0c8]+0x220]` zeroes the gust (`0x142572047..0x14257205f`). Range ±0.103 (older note).
- Direction and strength, `0x142573450` (called from slot 15 `0x142572b80` at `0x142572b8d`, and from protected `0x14a399640` at `0x14a39976c`): `theta = float[V+0x40c] + float[env+0x4c]` (`0x14257347c..484`); `[env+0x54] = cos(theta)`, `[env+0x58] = sin(theta)` (`0x14257348d..4b1`, helpers `0x1451dcec0`/`0x1451dd3c0`); `[env+0x50] = clamp((gust+1)*float[V+0x410] + float[env+0x40], 0, 4)` (`0x1425734a4..4ea`, 1 at `0x146323cb0`, 4 at `0x146324238`); `[env+0x128] = 2*cos*S`, `[env+0x12c] = 2*sin*S` (`0x1425734ef..507`); snapshots at `1000/float[V+0x2f8]` ms if `>0` else 5000 ms (`0x142573523..5c4`).
- `V+0x410` is the ambient sample's `WindStrength` (`V+0x98` sample + record `+0x378`; reader `0x1422f5d20` at `0x1422f6125` call `0x14042e8e0`). `V+0x40c` = sample + record **`+0x374`**, which `0x1422f5d20` does not write (no tag in the Info map) — its source is **UNKNOWN** (protected initialiser or runtime).
- cbPerFrame writer `0x142564bd0` (`0x1425656c6..`; its block starts at `arg1+0x80`, `ANNO117-EFFECT-BINDING.md` §6.5) copies `[env+0x50]`, `[env+0x54]`, `[env+0x58]` and `dt = float(V+0x34)*0.001`: at writer offsets `arg1+0x100/+0x104` = `cbPerFrame+0x80/+0x84` (`cAccumulatedWind`) `+= dir*strength*dt` (`0x1425656fc/714`), `arg1+0x108/+0x10c` = `cbPerFrame+0x88/+0x8c` (`cCurrWindDirection`, `0x1425656ce/6de`), `arg1+0x110` = `cbPerFrame+0x90` (`cLastWindDirection`; `0x1425656c6` region copies `d[arg1+0x110]=d[arg1+0x108]`), `arg1+0x118` = `cbPerFrame+0x98` (`cCurrWindStrength`), `arg1+0x11c` = `cbPerFrame+0x9c` (`cLastWindStrength`, old strength value, `0x1425656d6..6e6`). Bit `0x20000000000000` of `[[0x14746f0c8]+0x220]` resets `cAccumulatedWind` to 0, `cCurrWindDirection` to `(1,0)`, `cCurrWindStrength` to 1 (`0x14256572a..741`; writer offsets `arg1+0x100/+0x108/+0x118`). Shipped constants: `constants.fxh:89-93` (`cAccumulatedWind`, `cCurrWindDirection`, `cLastWindDirection`, `cCurrWindStrength`, `cLastWindStrength`), offsets computed from the cbPerFrame declaration: `+0x80`, `+0x88`, `+0x90`, `+0x98`, `+0x9c`; matches §6.5 (`cDepthBiasFactor +0x7c`).

**How the water shaders read wind and time (PROVEN, shipped sources).**
- **`model_water.fx`**: reads **no wind constant**. It uses `cTimer.x` only for foam noise scroll (`:121`, `cNoiseTex2` at `PositionWS.xz * cWaterTexScale * 0.1 + cTimer.x*0.01`), and `cWaveGradients` slice `NUM_OCEAN_BANDS - 1` (`= 3`, `NUM_OCEAN_BANDS=4` from `.fxo`, `ANNO117-06-SHADERS.md:423`) for caustics (`:146-185`, samples at `:153` and `:172`) and normals (`:490`, `:723`). So model water gets wind indirectly only through the FFT slopes `cWaveGradients`.
- **`ocean_simulation.fx`** produces `cWaveGradients`: `FFTWaveSpectrumParams` (`:26-41`) carries `WindSpeed` (U_10), `WindDirection`, `Fetch`, `OceanDepth`, `Directionality`, `PatchDim`, `MinKLength`, `MaxKLength`, `WaveSeed`, `ChoppyScale`; `csInitWaveSpectrum` uses `U = params.WindSpeed` (`:208`), `theta0 = atan2(params.WindDirection.x, params.WindDirection.y)` (`:214`), rotates wave vectors by `theta - theta0` (`:215-221`), builds `cH0`; `csUpdateWaveSpectrum` advances phase by `cOmega * cWaveTime` (`:265`). `cWaveTime` is in `cbWater` (`constants_water.fxh:49`; offset 0x80 in that block from the declaration order).
- Band table built in `0x14260af20` (4 entries, 12 B each): highest band (slice 3) at `0x14260b1d7`: `C7 02 00 00 F8 41` = `31.0f`, `C7 42 04 EC 51 98 3F` = `1.19f`, `C7 42 08 FF FF 7F 7F` = `FLT_MAX` → `PatchDim = 31 m`, `MinKLength = 1.19 rad/m`, `MaxKLength = FLT_MAX` (the values the viewer reads as `BAND`). `0x142353230` creates the GPU `SpectrumParams` structured buffer at OceanSimulator subobject `water+0x4710+0x38` (`0x145572d08`), `Gradients` array texture at `+0x40` (`0x145572d18`), `HtDx`/`HtDy`/`HtDz` at `+0x48/+0x50/+0x58`, `Omega` at `+0x80`; the `ocean_simulation.fx` effect instance is `water+0x98`; its only reader found is protected `0x14afb3499` in `0x14afb32d0` (≥ `0x1478ed000`). **Who fills `cSpectrumParams` (per-band `WindSpeed`/`WindDirection`) and uploads `cWaveTime`: resolved in job 63 (plain code) — `0x1423573b0` packs live `env+0x54/+0x58` and `0x142354700` writes `WindDirection` (+0x24/+0x28) and uploads the 384-byte buffer (`0x142354c03`); `WindSpeed` stays the ambient `<Water>` values; protected `0x14afa9dc0` ctor and `0x14afb32d0` remain UNKNOWN.** INFERRED: the direction comes from the live environment wind (`[0x1472e72e8]+0x54/+0x58` or the scheduler heading) because ambient `<Water>` has no direction tag, only `CoastalWaveWindSpeed`/`OffshoreWaveWindSpeed` etc.; the old note's feeder address `0x142356280` is stale in this build (it now falls in unrelated copy helper `0x1423560c0`).
- **`water_ocean.fx`**: `cTimer.x` at `:302-304` (noise jitter `cTimer.x*0.45`), `:364-365` (noise scroll `*0.06`/`*0.03`), `:971` (`sin(cTimer.x*0.5)` for plane level). Wind gust roughness at `:598` `ComputeGustIntensity(input.PositionWS)` → `functions_water.fxh:1409-1420` samples `cWindTex`/`cPerlinNoiseTex` at `positionWS.xz/513 - cAccumulatedWind/513` (and `*0.2`), i.e. it reads `cAccumulatedWind`, not `cCurrWindDirection` directly. Its wave heights/normals come from the FFT (`cWaveGradients`).
- **`water_inland_water.fx`**: `cTimer.x` at `:728`; `ComputeGustIntensity(..., scrollScale=1.5, windTexScale=1.5/513, ...)` at `:792` only under `EGYPT_INLAND_WATER`, again via `cAccumulatedWind`.
- Ambient example (`amb_roman_01.xml`, extracted): `WindStrength 1.111` (`:68`); `<Water>` `CoastalWaveFetch 16000`, `CoastalWaveWindSpeed 1`, `CoastalWaveChoppiness 1`, `CoastalWaveDirectionality 0.441`, `CoastalWaveOceanDepth 100`, `OffshoreWaveFetch 120000`, `OffshoreWaveWindSpeed 3`, `OffshoreWaveChoppiness 1`, `OffshoreWaveDirectionality 0.657`, `OffshoreWaveOceanDepth 100`, `OffshoreDistance 2`, `OffshoreTransitionDist 50`, `WaveSeed 35` (`:71-83`). The `<Water>` sub-reader `0x14a3bb7d0` is protected (UNKNOWN body); its offsets known from the tool: `CoastalWaveFetch` +0, `CoastalWaveWindSpeed` +4, `CoastalWaveOceanDepth` +0xc, `CoastalWaveDirectionality` +0x10, `WaveSeed` +0x40 (record block at +0x380 → V+0x418...).

**Viewer impact and what would make it match.** The viewer's small-wave spectrum (`rust/render/src/ripples.rs` + `ripples_117_spectrum.frag`, and the Python twin `app/water_ripples_117.py`) computes the FFT slopes of `model_water.fx` with a fixed `WIND = (1, 0)` and only varies `cWaveTime`; it therefore neither turns nor follows the game's gust/turn drift. The viewer already implements the turn rules (`rust/files/src/wind.rs`: `Turning::of_117` from `properties.xml`, first turn `(min+max)/2`, later waits `[ChangeAfter_Min, ChangeAfter_Max]`, ±`MaxAngleChange` blended over `BlendDuration`, own PRNG) for cloth/plants. What is still missing in the viewer for model water: feed that live angle's `(cos, sin)` as `WIND` into the ripple spectrum (and regenerate/redraw slopes when the heading changes), and note the game's first random heading (protected) and its protected RNG are not recoverable from plain code. `WaveSettings.wind_speed`/fetch/depth/directionality/seed and band 3 values are unaffected (ambient `<Water>`). The `start_seconds` value used by both viewers comes from the START pattern at `0x14afaa0f3`, which lies inside protected constructor `0x14afa9dc0` (≥ `0x1478ed000`) — not verified here (**UNKNOWN, protected**).

**Compared with the Rust viewer (renderer chat, 2026-12-27).** All of model_water.fx agrees (no wind in the shader, foam by `cTimer.x * 0.01`, the slopes of band 3) but for this: the viewer's slopes always run towards (1, 0). That the waves take the live wind was INFERRED in job 122; **job 63 proves it in plain code** (section "Job 63 (c)") (`0x1423573b0` → `0x142354700` writes `cSpectrumParams` `WindDirection` from `env+0x54/+0x58`). **REPLACED 2026-12-27:** built since then, see "Job 63 (c)". Until then the viewer's own: `rust/render/src/ripples.rs` + `ripples_117_spectrum.frag` still use fixed `(1,0)`.

**Recorded UNKNOWNs (protected targets ≥ `0x1478ed000`, not inspected).** `0x14d65cd38` (initial random heading; contains old site `0x14d65f880`), `0x14d6b31a0` (manager slot 24 via thunk `0x142d386c0`, weather/session apply), `0x14a399640` (writer of `env+0x4c` at `0x14a399767`, calls `0x142573450`), `0x1482f3710` (random integer wait `[ChangeAfter_Min, ChangeAfter_Max]`) and `0x1482fa620` (RNG state advance called from `0x140458ad0`), `0x14a2ca1f0` (send target via thunk `0x1422d9cd0` at `0x143bfcd1b`), `0x14a3bb7d0` (ambient `<Water>` sub-reader), `0x14afa9dc0` (water renderer ctor; contains `start_seconds` site `0x14afaa0f3`), `0x14afb32d0` (only reader of `water+0x98` ocean-simulation effect, at `0x14afb3499`), plus the writer of `cSpectrumParams`/`cWaveTime` in that protected water-renderer code, the source of `V+0x40c` (ambient record `+0x374`), and the manager registry pointer for factory type 175.

## Job 69: how the wind turns in Anno 117 (2026-12-27, installed exe, raw `code`; addresses < 0x1478ed000)

- **(a) Where the live wind lives.** Global pointer **`q[0x1472e72e8]`** → 2016-byte environment renderer/weather object (vtable `0x145598ac8`, ctor `0x142570cd0`, global store **`0x142571238 48 89 3D A9 60 D7 04 mov [1472E72E8h],rdi`**). Fields: `+0x3c` gust (float); `+0x40` runtime strength add; `+0x44 = 0.2f`, `+0x48 = 0.4f` (`0x142571257 3E4CCCCD`, `0x14257125e 3ECCCCCD`); `+0x4c` heading angle (rad); `+0x50` strength (0..4); `+0x54/+0x58` direction `(cos, sin)`; snapshots `+0x5c/+0x60` prev dir, `+0x64` prev strength, `+0x68/+0x6c` older dir, `+0x70` older strength, `+0x74` snapshot tick; `+0x128/+0x12c` wind vector components (`2*cos*S`, `2*sin*S`). Ctor bytes: `0x142571247 48 89 77 3C` zeroes `+0x3c/+0x40`; `0x14257124b 48 89 77 4C` zeroes `+0x4c/+0x50`; **`0x14257124f 48 C7 47 54 00 00 80 3F` sets `+0x54=1.0, +0x58=0.0` ((1,0))**; copies to prev/older dirs `0x142571265` etc. Ambient base inputs: `V = q[q[0x14746f610]+0x3dc8]`; `V+0x410` = ambient record `V+0x98+0x378`, tag **`WindStrength`** (reader `0x1422f5d20`, call `0x1422f6125`; shipped values differ by ambient area: `amb_roman_01.xml:68` 1.111, `amb_celtic_01.xml:67` 2.862131, `amb_roman_02.xml:37` 2.352945); `V+0x40c` = ambient `+0x374` angle offset: no tag (`WindAngle` absent) and no plain writer → **UNKNOWN (protected initialiser/runtime)**. `env+0x4c` heading: only plain-referenced writer is protected **`0x14a399640` at `0x14a399767`** (`vmovss [rcx+4Ch],xmm0`; body UNKNOWN). **Per-frame writer `0x142573450`** (called from `0x142572b80` slot 15 at `0x142572b8d`, and protected `0x14a399640` at `0x14a39976c`): `theta = float[V+0x40c] + float[env+0x4c]` (raw `0x14257347c`/`0x142573484`); `cos` (`0x1451dcec0`) / `sin` (`0x1451dd3c0`) at `0x14257348d/49a`; stores `+0x54` at `0x1425734ac C5 FA 11 7F 54`, `+0x58` at `0x1425734b1 C5 FA 11 47 58`; **strength `clamp((env+0x3c + 1)*float[V+0x410] + env+0x40, 0, 4)`** (`0x1425734a4..ea`, 1 at `0x146323cb0`, 4 at `0x146324238`) → `+0x50` at `0x1425734ea`; vectors `2*cos*S` at `0x1425734f7`, `2*sin*S` at `0x142573507`. Snapshot update only if `b[[0x14746f0c8]+0x3c0]!=0`, interval `1000/V+0x2f8` if >0 else 5000 (`0x14257351d..`).
  - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): `0x142573450` whole (angle, strength 0 to 4, the vectors, the copies for the blend), the start values at `0x142571247` to `0x142571265`.
  - **No longer UNKNOWN, 2026-12-27:** `0x14a399640` can be read with `short`. It takes two samples (time, angle), the share `clamp((now - t1) / (t2 - t1), 0, 1)`, 0 when the times are equal, turns along the shortest arc from the first to the second and writes the result, kept in 0 to 2 pi, to `env+0x4c` (`0x14a399767`); outside of t1 to t2 it changes nothing. Then it calls `0x142573450`.
- **Gust `0x142571f40` (slot 10, vtable base+0x50 = `0x145598b18`):** gated by `b[[0x14746f0c8]+0x3c0]!=0`; `t = fmod(float(int[V+0x2c]) / 50000, 125.663712)` (consts `0x1463246a8`=50000, `0x1463244bc`=40π); `u = t*100*env+0x48`; `gust = sin(u - 0.5*sin u) * env+0x44 * (0.5*sin(0.37)*sin(0.079) + 0.5)` (raw `0x14257206a..0ae`, consts 0.5 `0x146323af0`, 0.37 `0x146323a5c`, 0.079 `0x1463238d8`, 100 `0x146324498`) stored `+0x3c` at `0x1425720ae C5 FA 11 5B 3C` (range about ±0.103 at `env+0x44=0.2`); zeroed if bit `0x4000000000` of `[[0x14746f0c8]+0x220]` is set (`0x142572040`). Runtime add `env+0x40`: ctor 0; only plain writer **`0x1422ed740`** (`mov rax,[0x1472e72e8]; vmovss [rax+40h],xmm1; ret`), called from render-stream replay `0x1422c0ae0` case 302 at `0x1422c78d6` (a stream/replay command value, no timed formula).
  - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): the formula with all its numbers (`0x14257202b` to `0x1425720ae`).
- **(b) What changes it while the game runs.** **Scheduler object:** 64 bytes at `[manager+0xa8]`; manager ctor **`0x142d36e90`** (vtable `0x1456d0c68` at `0x142d36f8d`); scheduler ctor allocs 0x40 at `0x142d3730c`, vtable `0x1456c9b18` at `0x142d3732e/35`, zeros all fields (`xor r13d,r13d`; `+0x10`, +0x18, +0x20, +0x28 flag, +0x30, +0x38 current/last-sent 0) and stores `[rsi+0xa8]=rax` at `0x142d3734b`. **Tick:** manager vtable slot 51 (`+0x198` table `0x1456d0e00`) = **`0x142d388e0`**: loads `rbx=[rcx+0xa8]`, calls `0x143bfc830` (schedule), `0x143bfca00` (blend), then tail-jumps `0x143bfcbb0` (send, edx=0). Manager slot 24 (`+0xc0`) = `0x142d386c0` `E9 DB AA 97 0A` → protected **`0x14d6b31a0`** (**UNKNOWN** session apply/first heading). **WindFeature reader `0x142bd3780`** (asset 140832 WeatherFeature has empty `<WindFeature>`; defaults `properties.xml:4623-4628`): `WindIndicatorDecalCfg` `+0x10`, `ChangeAfter_Min` `+0x18` int default **600000** (`0x142bd3821`), `ChangeAfter_Max` `+0x20` int default **1200000** (`0x142bd3847`), `BlendDuration` `+0x28` qword default **120000** (`0x142bd386d`), `MaxAngleChange` `+0x30` float default **90** (`0x142bd3893`). **Old lead from 1800's tag names ("ChangeInterval 900000, ChangeIntervalRandomDeviation 300000, BlendInterval 120000, MaxDirectionChange 90") is WRONG for 117:** 117's names are `ChangeAfter_Min`/`ChangeAfter_Max`/`BlendDuration`/`MaxAngleChange` with defaults 600000/1200000/120000/90 (the 600000..1200000 range is the same 900000±300000 spread).
  - **Schedule `0x143bfc830`:** clock from TLS session (`q[gs:58][0x1c0]`: state `+0x2c`; state 8 uses `q[+0x618]`, states 5/6 fallback `q[[0x1472e6600]+0x98]+0x64`); returns if `now < [obj+0x30]` (`0x143bfc8b8..d5`). Asset lookup `140832` (`edx=0x22620`) at `0x143bfc8d5..e7`; WindFeature block via `0x142a01b50(asset)` at `0x143bfc8fe`; RNG object `0x142d09730()` at `0x143bfc90f`, state `q[rng+0x48]` at `0x143bfc931`. Loads `MaxAngleChange` `[rbp+0x30]` (`0x143bfc91d`), `ChangeAfter_Max` `[rbp+0x20]`, `ChangeAfter_Min` `[rbp+0x18]`, `BlendDuration` qword `[rbp+0x28]` (`0x143bfc945`); degrees→rad `vmulss xmm6,xmm0,[0x146323838]` (`0.0174532924`) at `0x143bfc94f`. **Wait:** `0x143bfc957 call 0x1404589b0` → `jmp protected 0x1482f3710` (UNKNOWN body) with `(state, min, max)`, result `r14d`. **Delta:** `0x143bfc96e call 0x140458ad0(state, -maxrad, +maxrad)`; `0x140458ad0` calls `0x140458ba0` → protected `0x1482fa620` (UNKNOWN RNG advance) then `rax=int[state]`, `ecx=[state+rax*4+8]`, `imul rax,rcx,0F4241h; shr rax,0x32; r=float(rax)/1000000.0f` (const `0x1463246ec`), returns `r*(hi-lo)+lo` (uniform). **Writes (raw):** `0x143bfc981 C6 46 28 01` blend active `+0x28=1`; `0x143bfc992` `+0x20=[+0x38]` start=current; `0x143bfc99f 48 89 5E 10` `q[+0x10]=now`; `0x143bfc9a7 48 89 46 18` `q[+0x18]=now+BlendDuration`; `0x143bfc997` target = current+delta; `0x143bfc9ab call 0x1451e0328` (`fmodf`, 2π at `0x1463242b8`) wrapped `[0,2π)` (`0x143bfc9b5..c8`); `0x143bfc9e4 C5 FA 11 46 24` → target `+0x24`; `0x143bfc9d4/9e0` `Q[+0x30]=now+wait`. Accumulation random walk (`target = current + uniform delta`), no ping-pong/clamp except wrap.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): whole function; defaults also in properties.xml (600000, 1200000, 120000, 90). **No longer UNKNOWN:** the wait `0x1482f3710` is an even draw of a whole number from Min to Max, both included.
  - **Blend `0x143bfca00`:** returns if `b[+0x28]==0`; if `now >= end (+0x18)` clears blend flag (only `+0x28` zeroed; `+0x10..+0x2f` come from stack copy) and sets `+0x38 = +0x24` — old wording "qword +0x10 is zeroed" is imprecise (`+0x10` is overwritten by the copied stack block, not zeroed); if end<=start same; else share `clamp((now-start)/(end-start),0,1)`, `d = wrap_shortest(target-start, 2π)` to `[-π,π)` (`0x146324188`=π), `angle=wrap(start+d*share,2π)`, store `+0x38` at `0x143bfcb61`.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe).
  - **Send `0x143bfcbb0`:** if arg2 != 0 copies `+0x38`→`+0x3c` (force), else returns if `|+0x38 - +0x3c| < 1e-6` (`0x146323764`, `0x143bfcbd1..e5`); world `0x140472030`; times `now-100`/`now+100`; key from serialized world buffer (`0x143182ee0` world+0x17d/+0x71 branch `0x143bfccdd` or `0x142eb2480(q[world+0x68],...,dword[0x145718b00])` `0x143bfccfa`); calls thunk `0x1422d9cd0` (`0x143bfcd1b`) → **protected `0x14a2ca1f0`** (UNKNOWN) with `rcx=q[0x14746f878]` (CRenderInterface), key, `now-100`, xmm3=`float[obj+0x3c]`, stack `[now+100, float[obj+0x38]]`; then `0x143bfcd4a 89 43 3C` `+0x3c=+0x38`. Writer of `env+0x4c` from this send is protected (`0x14a2ca1f0`/`0x14a399640`) → **UNKNOWN**; replay handler `0x1422c0ae0` case 303 at `0x1422c795d` calls `0x14a399640` (INFERRED bridge only). Scheduler send callers: manager tick `0x142d38907`; protected `0x14d6b31a0` at `0x14d6b3357`.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe). **No longer UNKNOWN:** the way from here to `env+0x4c` is PROVEN. `0x14a2ca1f0` writes command 303 (`0x14a2ca252`: FFF47D0Bh xor the number at 0x155ef9474 = 12Fh) with now-100, the last angle sent, now+100 and the angle of now; case 303 (`0x1422c795d`) hands them to `0x14a399640`, and `0x14a2ca38f` has a direct call to the same.
  - **Shipped effect:** turns every 10–20 minutes (`ChangeAfter_Min` 600000 .. `Max` 1200000 ms, wait drawn between), by up to ±90° (`MaxAngleChange`), blended over 120 s (`BlendDuration`) along the shortest arc; strength changes continuously only by the gust formula `±0.103` and the stream-driven `env+0x40` add, no strength scheduler.
- **(c) Readers (raw confirmed today):**
  - confirmed 2026-12-27 (`checks`): the reads at the addresses of this list stand there. What each reader does with them was not read again.
  - **Cloth:** **`0x142533410`** (called from cloth frame update `0x142534440` at `0x1425345bf`): reads dir `+0x54` at `0x14253379a`, `+0x58` at `0x14253379f`, strength `+0x50` at `0x1425337a4`; builds cloth force from wind dir/strength.
  - **Particles:** **`0x1424c4510`** (called from `0x1425a2440`): loads env global at `0x1424c4a66 48 8B 05 7B 28 E2 04`, reads `+0x58`/`+0x54` at `0x1424c4a6d/72`, strength `+0x50` at `0x1424c4c36`, adds camera-basis wind motion; also `0x1425a3c90` reads `+0x50` at `0x1425a4358` (entry wind factor `min(strength,2)`).
  - **Water:** **`0x1423573b0`** (water FFT spectrum): reads live dir `+0x54/+0x58` twice at `0x142357470/47a` and `0x1423574b2/4bc`, feeds `0x142354700` `WindDirection` (+0x24/+0x28 stores `0x1423548f4/8f8`) → water buffer `+0x4748`; **`0x1426093a0`** (water-manager table method): reads dir `+0x54/+0x58` at `0x142609422/427`, accumulates `dir * frame_ms/1000 * 0.02` (`1000` at `0x1463245bc`, `0.02` at `0x146323844`) into `+0x4118/+0x411c`, scaled copies ×0.55/×0.47/×1.70 into `+0x4128..+0x4134` (`0x14260948c..4dc`). Also `0x142318f60` (wind-vane alignment mode 2) reads dir at `0x14231912d/132`; `0x142564bd0` cbPerFrame writer reads `+0x50/+0x54/+0x58` at `0x142565699/69f/6a5`.
- **(d) Does the game turn it?** Yes: ctor sets `(1,0)` and strength 0; protected session apply draws the first random heading (`0x14d6b31a0`/`0x14d65cd38` UNKNOWN); scheduler then turns by uniform ±90° every 10–20 min (600000..1200000 ms), wraps mod 2π as a random walk, blends along shortest arc over 120 s, sends heading sample to render side, which writes `env+0x4c`, and per-frame `0x142573450` derives live `(cos,sin)`, strength and wind vectors. **Remaining UNKNOWN/protected:** `0x14d6b31a0`, `0x14d65cd38` (incl. `0x14d65f880`), `0x14a399640` writer of `env+0x4c`, `0x1482f3710` wait RNG body, `0x1482fa620` RNG advance, `0x14a2ca1f0` send target, `0x14e965c80`, source of `V+0x40c`; no plain bridge from scheduler send to `env+0x4c` (protected consumer). **Old job 122 / job 63 leads:** live env fields and scheduler addresses confirmed 2026-12-27 with the tag-name correction above (117 uses ChangeAfter_Min/Max, BlendDuration, MaxAngleChange) and the blend `+0x10` clarification; `env+0x4c` writer remains protected UNKNOWN.
  - **No longer UNKNOWN, 2026-12-27:** the start in `0x14d6b31a0`: first angle = even draw from 0 to 2 pi (`0x14d6b331e`), first turn after (Min + Max) / 2 = 900000 ms (`0x14d6b3346`, not drawn), then sent at once (`0x14d6b3357`). When `[arg2+10h]` is 6 it only sends the angle that is there. Still UNKNOWN: the source of `V+0x40c`.

## Job 63 (c): does the wind reach the water? (2026-12-27, installed exe, plain code)

**confirmed 2026-12-27 (renderer chat, with `code`):** `0x1423573b0` takes `[0x1472E72E8]`+0x54 and +0x58 (`0x142357470`, `0x14235747a`, again
`0x1423574b2`, `0x1423574bc`) into two records of 28 bytes and calls `0x142354700` every time, which writes them to +0x24 and +0x28 of
`FFTWaveSpectrumParams` (`0x1423548e8` to `0x1423548f8`). Built: `rust/render/src/ripples.rs`, `shaders/ripples_117_spectrum.frag`: the small waves
of pools and fountains run the way the scene's wind blows. Tested on the card for five directions (`small_waves_run_with_the_wind`: 0.020 to 0.024
texels along the wind in 4 ms, at most 0.003 aside).

All addresses below `0x1478ed000`; protected items marked UNKNOWN. `V = q[q[0x14746f610]+0x3dc8]`
(view object), `env = q[0x1472e72e8]` (environment renderer / live wind), `water = q[0x1472e72f8]`
(CWaterManager), `OceanSim = water+0x4710`.

- **`0x14260e040` (CWaterManager vtable slot 15 `+0x78`) copies 144 bytes from the view object, not the
  wind:** 32 B `V+0x418..0x437` → `water+0x178` (`0x14260e05c/064`), 32 B `V+0x438..0x457` →
  `water+0x198` (`0x14260e06c/074`), 32 B `V+0x458..0x477` → `water+0x1b8` (`0x14260e07c/084`), 32 B
  `V+0x478..0x497` → `water+0x1d8` (`0x14260e08c/094`), 16 B `V+0x498..0x4a7` → `water+0x1f8`
  (`0x14260e09c/0a4`). The ambient wind angle/strength `V+0x40c` (record `+0x374`) and `V+0x410`
  (record `+0x378` `WindStrength`) are **outside** (`V+0x418` starts at record `+0x380`, the `<Water>`
  block; ambient `<Water>` wind speeds `V+0x41c` → `water+0x17c` and `V+0x438` → `water+0x198` are
  inside). Rest of `0x14260e040` writes no water data; `0x14260e190`, `0x14260bf80`, `0x1426126c0` load
  no `[0x1472e72e8]` and copy no wind into water. The other water-module refs of `[0x1472e72e8]` are only
  `0x14235895b`/`0x142359c84` testing byte `[env+0x410]` (flag), no wind float.
- **`cSpectrumParams` / `FFTWaveSpectrumParams` — the live wind direction IS written in plain code:**
  - Pass "Water FFT simulation" callback `0x1423573b0` (thunk `0x1422ae5f0`, registered at
    `0x1422ad18d`): reads **`env+0x54` at `0x142357470` and `0x1423574b2`, `env+0x58` at `0x14235747a`
    and `0x1423574bc`** (loads at `0x142357469/4ab`), stores them at stack record offsets
    `0x142357475/47f` and `0x1423574b7/4c1`, next to the two 28-byte water records (`water+0x178` and
    `water+0x194`), and packs each with `0x1423bc030` size 28 at `0x14235748c` and `0x1423574ce`.
  - `0x142354700` (only caller `0x1423573b0` at `0x1423574fd`): copies the two 28-byte records into
    `OceanSim+0`, expands 2 inputs × 4 bands into the 8×48-byte `FFTWaveSpectrumParams` staging buffer —
    **`WindDirection.x` at `+0x24` from input `+0x14` (`0x1423548ef` load, store `0x1423548f4`) and
    `WindDirection.y` at `+0x28` from input `+0x18` (`0x1423548e8` load, store `0x1423548f8`)**;
    `WindSpeed` at `+0x04` from `+0x04` (ambient `<Water>` value, not live strength), `Fetch` at `+0x00`,
    `OceanDepth` at `+0x08`, `Directionality` at `+0x0c`, `ChoppyScale` at `+0x20`, band fields at
    `+0x10/+0x14/+0x18`, `WaveSeed` at `+0x1c` — and uploads 384 bytes via vt39 (`0x142354c03
    FF 90 38 01 00 00`) into the GPU buffer `OceanSim+0x38` = `water+0x4748` (vtable `0x145572d08`,
    created in `0x142353230`). No other plain writer of that buffer / fields was found; protected
    `0x14afa9dc0` writes the buffer pointer at `0x14afa9eee` (body UNKNOWN). `about cSpectrumParams` in
    the exe also shows only the bind helper `0x142358d20` (not a value writer).
  - `cWaveTime` (`water+0x64850`): plain writers only `0x14260e190` (`0x14260e631` adds `frame_ms/1000`,
    `0x14260e650` resets 200.0f on reset bit 53); `0x1426126c0` copies it to `cbWater+0x80`
    (`0x142612b21/b27`) and uploads 136 bytes (`0x142612b98`). Protected ctor `0x14afa9dc0` writes
    `0x64850` at `0x14afaa0f3`, body UNKNOWN.
- **Answer to "whether the small waves get the wind":** in the game, yes in plain code — the ocean
  spectrum parameters (`FFTWaveSpectrumParams` `WindDirection` at `+0x24/+0x28`) are fed each frame with
  the live wind direction `(cos(theta), sin(theta))` from `env+0x54/+0x58` (`theta = V+0x40c + env+0x4c`
  by `0x142573450`), and `cWaveTime` is advanced; the `model_water.fx` band-3 slopes/heights are the
  output of that spectrum. The viewer's own small-wave ripple spectrum
  (`rust/render/src/ripples.rs`, `ripples_117_spectrum.frag`) still uses the fixed `(1,0)` because it
  has not been wired to this yet (viewer gap, not an engine gap). Protected UNKNOWNs: `0x14afa9dc0`
  (CWaterManager ctor), `0x14afb32d0` (ocean pass reader), `0x14a3bb7d0` (ambient `<Water>` reader),
  writer of `V+0x40c` / `env+0x4c`.

## CWaterManager (MT_WATER) and the shared wave clock (job 123, 2026-12-27, installed exe + shipped data)

All addresses are the installed `Anno117.exe` (390,386,168 bytes, 2026-12-10 16:23). **Protected** = target ≥ `0x1478ed000`; it was not inspected and is recorded as **UNKNOWN**. Shipped files were extracted from this install's `maindata` (`data/shaders/fx/water_ocean.fx`, `ocean_simulation.fx`, `model_water.fx`, `water_physical_waves.fx`, `water_effects.fx`, `water_inland_water.fx`, `data/shaders/include/constants_water.fxh`, `constants.fxh`, `functions_water.fxh`).

### 1. Identity: MT_WATER = id 30 = `rd3d::CWaterManager` (PROVEN)

- **Factory:** common manager factory `0x1422b5600`, case 30 at `0x1422b5c1f`: `B9 40 4B 06 00` (`mov ecx, 0x64B40` = **412,480 bytes**), `E8 ..` allocator `0x144f1cbf0` (`0x1422b5c24`), `48 8B C8` (`0x1422b5c2d`), `E8 FB 4E 35 00` call `0x14260ab30` (`0x1422b5c30`), result returned in `rsi`. `0x14260ab30` = `E9 8B F2 99 08` **jmp protected `0x14afa9dc0`** (constructor; no unwind/body here, UNKNOWN). Engine stores the result in the manager array `[0x14746f0c8]+0x90+30*8 = +0x180` via the 49-id loop `0x1422b6310`.
- **Primary vtable `0x145595640`** (29 slots; `slots 0x145595640`): slot 0 `0x14260ae80` destructor; 3 (+0x18) `0x14260af20` load/init; 4 (+0x20) `0x14260bab0` release; 6 (+0x30) `0x14260bf10` ready query; 10 (+0x50) `0x14260e190` frame update/clock; 14 (+0x70) `0x14260bf80` pass A; 15 (+0x78) `0x14260e040` view water-config copy; 17 (+0x88) `0x140394c00`; 18 (+0x90) `0x14260e6a0` pass B (PRERENDER); 19 (+0x98) `0x142392570` pass C (generic helper walk, calls element method `vt4`); 20 (+0xa0) `0x14260dff0` pass D (helper walk calling `vt5` + clear/return `+0x21c`); 21 (+0xa8) `0x14260e7b0` → protected `0x14afb0ce0`; 22 (+0xb0) `0x14260e750` → protected `0x14afb0820`; 24 (+0xc0) `0x14258a5b0`; 25 (+0xc8) `0x14258a610`; 27 (+0xd8) `0x142612e80` (allocates 464 B, vtable `0x145572750`); 28 (+0xe0) `0x14252d480`. Slots 5,7–9,11–13,16,23,26 are `0x140394bf0` (`ret` stub).
- **Global pointer `[0x1472e72f8]`** (PROVEN): slot 0 `0x14260ae80` writes `48 C7 05 57 C4 CD 04 00 00 00 00` at `0x14260ae96` = `mov qword ptr [0x1472e72f8], 0` (RIP target `0x14260aea1+0x04cdc457`). The same address is loaded as the object with `+0x64850`, `+0x64830`, `+0x4710` etc. throughout MT_WATER code, so it is the CWaterManager instance. The protected ctor's store to this global is not read here.
- **Class name strings:** `rd3d::CWaterManager::CompressWaterInfoDataBC5` (0x1455a2cb0, used by `0x142611d40` at `0x142612184`) and `rd3d::CWaterManager::CompressWaterFlowDataBC1` (0x1455a2ce0, `0x142612280`) — same class table/profiler family.

### 2. Shared wave clock: `CWaterManager+0x64850` (PROVEN, rate 1.0 s/s)

- **Field:** `float water+0x64850` = the **one shared wave clock** (`cWaveTime` for all water: ocean spectrum, `model_water.fx` band-3 slopes/caustics and inland water). It is NOT the general `cbPerFrame.cTimer` and NOT 1800's 0.1 s/s clock.
- **Update (each frame, `0x14260e190`, vtable +0x50):**
  - `0x14260e5f7 48 8B 05 CA 0A E6 04` (`mov rax,[0x14746f0c8]`), `0x14260e5fe 80 B8 C0 03 00 00 00` (`cmp byte [rax+0x3c0],0`), `0x14260e605 74 53` — only when the main view flag `[0x14746f0c8]+0x3c0 != 0`.
  - `0x14260e607 48 8B 05 02 10 E6 04` (`mov rax,[0x14746f610]`), `0x14260e60e 48 8B 88 C8 3D 00 00` (`mov rcx,[rax+0x3dc8]` = view object), `0x14260e615 8B 41 34` (`mov eax,[rcx+0x34]` = unsigned frame delta ms), `0x14260e61c C4 E1 FA 2A C0` (`vcvtsi2ss`), `0x14260e621 C5 FA 5E 05 93 5F D1 03` (`vdivss xmm0,xmm0,[0x1463245bc]` = **1000.0f**, bytes `00 00 7A 44`), `0x14260e629 C5 FA 58 8B 50 48 06 00` (`vaddss xmm1,xmm0,[rbx+64850h]`), `0x14260e631 C5 FA 11 8B 50 48 06 00` (`vmovss [rbx+64850h],xmm1`). Formula: **`clock += frame_ms / 1000.0` → 1.0 wave-second per real second**.
  - **Reset:** `0x14260e637 48 8B 05 88 0A E6 04` loads `[0x14746f0c8]`; `0x14260e640 48 8B 88 20 02 00 00` loads `[rax+0x220]`; `0x14260e647 48 C1 E9 35` (`shr rcx,0x35` = bit 53 = mask `0x20000000000000`); `0x14260e64b F6 C1 01` (`test cl,1`); `0x14260e650 C7 83 50 48 06 00 00 00 48 43` = `mov dword [rbx+64850h], 0x43480000` (**200.0f**). Same bit 53 is the engine reset mask used by the physical-wave compute (`0x14260ec66`) and the wind writer (`0x14256572a`).
- **Running state:** the clock is advanced in the manager lifecycle slot (`+0x50`) before passes A–D, regardless of the physical-wave switch `settings+0x15f` (that switch only gates the step flag of the simulation). It is read in plain code only by `0x1426126c0` for `cbWater.cWaveTime` (`0x142612b15`) and written by `0x14260e190`; the protected ctor is another writer (not inspected; initial value UNKNOWN; the plain reset writes 200.0f, matching the value the viewer pattern at `0x14afaa0f3` reads — protected, UNKNOWN).
- **Compared with Anno 1800 (not carried over):** 1800's clock `0x141daa5b0` (vtable slot 9 at `0x1451fb848`) does `[this+0x40] += frameMs/1000 * 0.1` and is skipped while `[[0x1462d7748]+0x388] != 0` (`1800 short 0x141daa5b0`). 117 advances **1.0** per second, **10× faster than Anno 1800**; the same 117 clock feeds ocean FFT, coastal/offshore slopes, caustics and `model_water.fx`.
- **`water+0x64854`** (32-bit debug flag copied into `cbWater+0x4c` `cWaterInfoDebugMode`): non-protected writer `0x1422e9a17` (`mov [rax+64854h],edx`, in leaf function `0x1422e9a00`); the other writer is the protected constructor (value UNKNOWN, not inspected). The value is read by `0x1426126c0` at `0x142612924`/`0x14261292a`.
- **Correction to §4.1 (wave time vs caustics intensity):** the later paragraph that says `+0x4C = water time [renderer+0x1BC]` is wrong. `0x14260bf80` copies `[water+0x1bc]` to `water+0x4c`; `0x142564bd0` (cbPerFrame writer) copies `water+0x4c` to **`cbPerFrame+0x1e0` = `cCausticsIntensity`** (`0x142566214 8B 41 4C`, `0x142566217 89 87 E0 01 00 00`), and sets `water+0x50 = 0` (`0x14260c006 C7 43 50 00 00 00 00`) copied to **`cbPerFrame+0x1e4` = `cWaterShadowReflectionIntensity`** (`0x14256621d 8B 41 50`, `0x142566227 89 87 E4 01 00 00`; bytes at `0x1425661f3..0x14256622c`). `water+0x1bc` is the source of caustics intensity, not water time; its writer was not found in plain code (UNKNOWN, probably session/protected).

### 3. `cbWater`: the 136-byte block at `water+0x64868` (PROVEN)

- **Writer `0x1426126c0`**, called from pass A callback `0x14260bf80` at `0x14260bf91` (`41 B8 88 00 00 00` = 136 bytes at `0x142612b8c`). It first checks `b[water+0x64858] == 0` and returns immediately if zero (`0x1426126d5`; the byte is written from protected code — ready flag, INFERRED). It then fills the staging block at `B = water+0x64868` with the exact layout of `constants_water.fxh`'s `cbWater`:
  - `B+0x00` `cWaterCausticsOffset` (float4) = `(frac(t), 0, frac(t+0.5), 0.4)`, `t = frame_ms/1000 * 0.04` (`0.04f` at `0x14632387c`, `0.5f` at `0x146323af0`, `0.4f` at `0x146323a80`; code `0x142612819..0x142612954`); `frame_ms` = `[[0x14746f610]+0x3dc8]+0x2c`.
  - `B+0x10` `cScatterColor` = smoothed (`0x1451db860(..., 2.2f)`, `2.2f` at `0x146324080`) from `water+0x1e8/+0x1ec/+0x1f0` (`0x14261289d..8c9`, stores `0x14261293c/944`).
  - `B+0x1c` `cScatterStrength` = bits of `water+0x1f4` (`0x1426128fa`); `water+0x64854` goes to `B+0x4c` (`cWaterInfoDebugMode`).
  - `B+0x20..0x28` `cWaterColorDeep` = smoothed `water+0x1c0/+0x1c4/+0x1c8`; `B+0x2c` `cViewDepth` = `water+0x1e4`.
  - `B+0x30..0x38` `cWaterColorShallow` = smoothed `water+0x1cc/+0x1d0/+0x1d4`; `B+0x3c` `cAbsorptionShallow` = `water+0x1d8`.
  - `B+0x40/0x44` `cWaterInfoCoord.xy` = `1/float(i[weather+0x164])`, `1/float(i[weather+0x166])` where `weather = [[0x1472e7260]+0x20]+0x60` (zero if absent; `0x1426127c2..0x142612804`, stores at `0x14261294c/987`).
  - `B+0x48` `cShallowWaterDepth` = `water+0x1dc`; `B+0x4c` `cWaterInfoDebugMode` = `water+0x64854`; `B+0x50` `cAbsorptionSmoothness` = `water+0x1e0`.
  - `B+0x54..B+0x60` `cBand0..3PatchDims` = the first float (PatchDim) of the 4 records in the vector at `water+0x4728` (fallback to record 0 when fewer than 4; `0x142612997..0x142612a58`).
  - `B+0x64` `cOffshoreDistance` = `water+0x1b0`; `B+0x68` `cOffshoreTransitionDist` = `water+0x1b4`; `B+0x6c` `cWaveScatterScale0` = `water+0x1f8`; `B+0x70` `cWaveScatterScale1` = `water+0x1fc`.
  - `B+0x74` `cWetnessMaskDims` (uint2) = two calls on `t6 = [[0x1472e72a0]+0x130]+8` (`vt10`/`vt11`, stored `0x142612afb`); `B+0x7c` `cSpraySizeFactor` = `water+0x200`.
  - **`B+0x80` `cWaveTime` = `[0x1472e72f8]+0x64850`** (`0x142612b0e 48 8B 05 E3 47 CD 04` loads water manager, `0x142612b15 8B 88 50 48 06 00` reads `+0x64850`, `0x142612b27 89 8F E8 48 06 00` stores `water+0x648e8`).
  - `B+0x84` `cDebugFlags` = `water+0x204`.
- **Upload:** only if `b[q[water+0x64860]+0x141] & 1 != 0` (`0x142612b34`), i.e. the constant-buffer object at `water+0x64860` is ready. `0x142612b98 FF 50 48` calls its vtable +0x48 with `(water+0x64868, 136)`; `0x142612bae FF 50 30` gets the mapped pointer (`r13`), copies the 136 bytes (`0x142612be0..0x142612c29`), then calls vtable +0x38 and +0x50 (`0x142612c3a/43`). So **all water shaders that include `constants_water.fxh` see one shared `cbWater` with the shared wave clock at +0x80**. The protected reader `0x14afb3499` is not needed for this writer; the earlier note that the `cWaveTime` writer was protected is corrected.
- **cbPerFrame water fields (`0x142564bd0`, PROVEN):** `0x1425661f3 48 8B 0D FE 10 D8 04` (`mov rcx,[0x1472e72f8]`); `0x1425661fa C5 F8 10 41 2C` + `0x1425661ff C5 F8 11 87 C0 01 00 00` → `cbPerFrame+0x1c0 = water+0x2c` = **`cPhysicalWaves`** (16 B: origin.x, origin.z, 1/W, 1/W); `0x142566207/20c` → `cbPerFrame+0x1d0 = water+0x3c` = **`cPhysicalWavesPrev`** (16 B); offsets confirmed against `constants.fxh:175-185` (`cTerrainSize +0x180` … `cGrassQuality +0x1bc`, `cPhysicalWaves +0x1c0`, `cPhysicalWavesPrev +0x1d0`, `cCausticsIntensity +0x1e0`, `cWaterShadowReflectionIntensity +0x1e4`).
- **Physical-wave window in `0x14260bf80` (`0x14260bf9e..0x14260c006`):** current window origin `(water+0x24c, +0x250)`, W = `+0x254` → `water+0x2c..+0x38`; previous window `water+0x230/+0x234/+0x238` → `water+0x3c..+0x48`; `water+0x4c = [water+0x1bc]` (caustics); `water+0x50 = 0`. Window update itself `0x14260fd40` (called at `0x14260bf99`) writes the 32-byte `cbWaterPhysicalWaves` staging at `water+0x158..0x177` (`cSettings0`/`cSettings1` of `water_physical_waves.fx:20-24`) and uploads 32 bytes via vtable +0x48 (`0x142610372 vt9(..., +0x158, 32)`), copies to GPU at `0x14261039b/3a4`. `settings+0x15f` gates it; `settings+0x154` = map size (0/1280/1280/1440 per level; table in `ANNO117-ENGINE-SETTINGS.md`), `settings+0x15e` = water-effects switch, `settings+0x15c/+0x15d` = planar reflection switches.

### 4. OceanSimulator (`water+0x4710`) and the water FFT simulation (PROVEN)

- **Construction `0x142353230(water+0x4710, defines?, effect=water+0x98, ..., bands_vector)`** (called `0x14260b21a`):
  - `+0x00` vector of **2 × 28-byte** spectrum inputs (`i[+0xb8] = 2`); `+0x18` vector copying the **4 × 12-byte** band table `(PatchDim, MinKLength, MaxKLength)`; `+0x30` = `ocean_simulation.fx` effect pointer (alias `water+0x98` = `water+0x4740`); `+0x38` `SpectrumParams` structured buffer, size `4 bands × 2 × 3 × 16 = 384 bytes` (8 × 48-byte `FFTWaveSpectrumParams`); `+0x40` `Gradients` array texture (256×256×8, **6 mips**, RGBA16F per shader `cGradientOutput`; descriptor args `28,30,30,6` at `0x142353559`); `+0x48/+0x50/+0x58` `HtDx/HtDy/HtDz` (RG16F array, 1 mip); `+0x60/+0x68/+0x70` three single-channel input arrays (names at `0x145573484/88/8c`); `+0x78` array name `0x145572d24` (used as `cH0`/readback side in Update); `+0x80` `"Omega"` (R16F); `+0x88/+0x90/+0x98` `IFFTTempDx/Dy/Dz`; `+0xa0` `WaveHeightReadback` buffer. (`0x142353403..0x1423537e8`.)
  - **Defines (PROVEN):** `FFT_WRAPUP_THREAD_GROUPS = 32` (`0x14260afb2` call `0x14243aa00`, string `0x1455a23b8`), `FFT_GRADIENTS_THREAD_GROUPS = 16` (`0x14260afb7`/`0x14260afc6`, pushed by `0x1426847e0` using `0x1426b00f0`), `FFT_MAX_MAP_SIZE = 256` (`0x14260afcb`/`0x14260afda`, pushed by `0x142684950` using `0x1426b0170`). So the FFT grid is **256 × 256**, gradients dispatch **16 × 16 thread groups**; these are the `.fxo` compile-time values §3 left UNKNOWN.
  - **Band table (PROVEN, `0x14260af20` at `0x14260b0a9..0x14260b1eb`, immediates + constants):**
    | slice/band | PatchDim (m) | MinKLength (rad/m) | MaxKLength (rad/m) | immediates |
    |---|---|---|---|---|
    | 0 | 2521 (`0x146324608` = `00 90 1D 45`) | 0.0 | 0.13 (`0x146323938` = `B8 1E 05 3E`) | `0x14260b0af..` |
    | 1 | 1201 (`0x1463245D4` = `00 20 96 44`) | 0.13 | 0.20 (`0x1463239A4` = `CD CC 4C 3E`) | `0x14260b0e8..` |
    | 2 | 211 (`0x146324524` = `00 00 53 43`) | 0.20 | 1.19 (`0x146323D28` = `EC 51 98 3F`) | `0x14260b14f..` |
    | 3 | 31 (`0x146324400` = `00 00 F8 41`) | 1.19 | FLT_MAX `0x7F7FFFFF` (`0x146324744`) | `0x14260b1d7`: `C7 02 00 00 F8 41 C7 42 04 EC 51 98 3F C7 42 08 FF FF 7F 7F` |
  - **Two spectrum inputs, coastal/offshore:** `0x14260e040` (vtable +0x78) copies 144 bytes from the view object `[[0x14746f610]+0x3dc8]+0x418..+0x4a7` into `water+0x178..+0x207` (`y` 32-byte block copies at `0x14260e064/74/84/94`, 16 B at `0x14260e0a4`). The two 28-byte records used by `0x1423573b0` are at `water+0x178` and `water+0x194` (each 4 floats + 1 float + live wind direction from `[0x1472e72e8]+0x54/+0x58`, packed by `0x1423bc030` size 28 at `0x14235744f..0x1423574d4`). `0x142354700` expands them × 4 bands into the 8 × 48-byte `FFTWaveSpectrumParams`: record[0]=Fetch, [4]=WindSpeed, [8]=ChoppyScale, [0xc]=OceanDepth, [0x10]=Directionality, [0x14/+0x18]=WindDirection, +0x10/+0x14/+0x18=band PatchDim/MinK/MaxK, +0x1c=`i[water+0x1b8]` (WaveSeed; `0x1423574ec` reads `water+0x1b8` into arg4). Shader `functions_water.fxh:344-405`: sim0 (`FactorsSim0`, slices 0–3) is faded near shore, sim1 (`FactorsSim1`, slices 4–7) offshore, via `GetSimulationFade(coastDist)` and `cOffshoreDistance/cOffshoreTransitionDist`; mapping of records to ambient `<Water>` `CoastalWave*`/`OffshoreWave*` tags is INFERRED (ambient reader protected `0x14a3bb7d0`), record order 0/1 matches sim0/sim1 in `water_ocean.fx`.
- **Pass 0x19 "Water FFT simulation":** registered at call `0x1422ad18d` (`0x1422b5170(registry, 25, 30, 0x1422ae5f0, "Water FFT simulation"@0x145565430, 0)`). Callback thunk `0x1422ae5f0 E9 BB 8D 0A 00` → **`0x1423573b0`**. Gates (`0x1423573d5..0x142357443`): pass-instance bytes `+0x98` and `+0x10` non-zero, main view `[0x14746f0c8]+0x3c0`, session `[[0x1472e7260]+0x20]` and weather `[session+0x78]`, `water+0x64830` (water_ocean.fx) non-null and ready byte `+0x155`; `0x142354700` additionally requires `ocean_simulation.fx` `water+0x4740` non-null/ready. Dispatch sequence (all PROVEN):
  1. `0x1423545c0` binds ocean-sim buffers/textures to pass instance (`water+0x38`, `+0x78`, `+0x80`, `+0x48/+0x50/+0x58` etc).
  2. `0x142354700` **"Waves Init"**: copies the 2 records into `OceanSim+0`, builds the 8 × 48 B `SpectrumParams` (384 bytes = `v9 * 3 * 16`), uploads via `vt39(buffer=OceanSim+0x38, 0, data, 384, 1)` at `0x142354c03`, dispatches **technique 0 `InitWaveSpectrum`** with threads (16,16,8) (`0x142354c4e vt28(16,16,v9,0,0)`).
  3. `0x142357599..0x1423575f6`: binds `OceanSim+0x78`/`+0x80`, dispatches **technique 1 `UpdateWaveSpectrumCS`** with (16,16,t5) where `t5 = 4 bands × i[OceanSim+0xb8]=2 = 8` (`vt28(16,16,t5,0,0)` at `0x1423575f6`). Shader `csUpdateWaveSpectrum`: `omegaT = cOmega[dtID] * cWaveTime` (`ocean_simulation.fx:265`) then `cHtDx/cHtDy/cHtDz`.
  4. `0x142354d20` **"Waves IFFT Vertical" / "Waves IFFT Horizontal"**: for each of the three displacement inputs, `0x142353b70` dispatches **technique 6 `OceanIDFTRadix2Vertical`** with (256,1,8) (`0x142353c96 vt28(256,1,t3,0,0)`), then `0x142353ce0` dispatches **technique 7 `OceanIDFTRadix2Horizontal`** with (1,256,8) (`0x142353e21 vt28(1,256,t3,0,0)`), 3 + 3 dispatches; releases temp UAVs. **Radix-2 path is what runs; the radix-8 techniques `OceanWaveIFFTVertical/Horizontal` (4/5) are not dispatched here.**
  5. `0x142354f40` **"Waves Generate Gradient"**: binds `+0x60/+0x68/+0x70` inputs and `+0x40` Gradients output, dispatches **technique 2 `OceanWaveGradients`** with (16,16,8) groups (`0x142354f40` call at `0x142355123 vt28(16,16,t3,0,0)`).
  - `OceanWaveHeightsWriteReadback` (technique 3, `csOceanWaveHeightsWriteReadback` 8×8×1) is not dispatched in plain code; its use (probably readback/debug) is UNKNOWN.
- **Ocean mesh and draw helper (PROVEN except protected pass):**
  - `0x14260c0a0` (called at init `0x14260af4f` and from protected `0x14afb0820` via slot +0xb0 wrapper `0x14260e750`): reads `n = settings+0x158` (`0x14260c0f9`; 16/32/64/128 per quality table), builds `(n+1)^2` float2 unit-grid vertices (`0..n`, `8 B` each) and uploads them as `OceanVB` at `water+0x4708` (`q[0x1472e71f8].vt30` at `0x14260c1ec`), builds index buffer `OceanIB` at `water+0x4700` (`0x14260c770`) with LOD levels: LOD count at `water+0x28c`, LOD records at `water+0x2ac` stride 0x48 (index start/count, `0x14260c2f0..0x14260c7ba`). `settings+0x158` also sizes the per-cell LOD choice in `0x142610db0` (thresholds 1.999/3.999).
  - **Visible ocean patch list `water+0x46e8..+0x46f0`** (36-byte entries): built in lifecycle `0x14260e190` only when `((~i[[0x14746f0c8]+0x21c]) & i[[0x14746f0c8]+0x218] & 0x10) != 0` (`0x14260e297`). It clears the list (`0x14260e278`), loops camera records in `[0x1472e7218]` (count `+0x20`, vector `+0x40/+0x48`, stride `0x13e0` = 5088 B, field `+0xb4`), and calls `0x142611140(arg1, screenRect, cameraRecord, &out)`: recursive quadtree split of a screen rectangle while `0x142610900(...) > settings+0x150` (16.0) and rect side `> water+0x64b18` (`0x1426111ff..0x14261132b` → 4 recursive calls storing children at `+0x10..+0x1c`), visibility/occlusion test `0x1426103e0` (exact scene test not traced), LOD stored at rect `+0xc`, append record to `water+0x46e8/+0x46f0` (`0x142611451..0x142611497`, `y[ptr]=y[arg2]`, `i[ptr+0x20]=i[arg2+0x20]`, stride 36).
  - **Draw helper `0x142357a10(passInstance, &water+0x46e8, effect=water+0x64830, viewIndex, baseTechnique)`** (called from Ocean reflection mask pass at `0x142359ed3`/`eec` and from protected Ocean water rendering at `0x14a5dbaf6`/`b0c`): calls `0x1424e9790(effect, baseTechnique + ((b[water+0x28a] != 0 ? -1 : 0) & 4) + u8(viewIndex))` (`0x142357b10`) → technique = **base + viewIndex (+4 wireframe when `water+0x28a != 0`)**; for each 36-byte patch record with LOD `!= -1`, calls `0x142610db0` for cell LOD, computes matrices from globals `0x146bdad70..` and the camera record, writes the **140-byte `cbOceanRenderingPerCall`** staging at `passInstance+0xd0` (`cMtxOceanLocal` 64 B at +0xd0, `cMtxOceanWorld` 64 B at +0x110, `cLocalEye` 12 B at +0x150; offsets in `water_ocean.fx:35-40`), uploads 140 bytes with `v36.vt9(v36, pass+0xd0, 140, ...)` at `0x1423582ef` (`0x1423582ef FF 50 48`, then `vt6`/`vt7` copies at `0x14235833d..0x1423583af`), draws with `vt24` (`0x142358436`).

### 5. Shipped water parameters, textures and effects (PROVEN, shipped data + exe)

- **No shipped ocean wave-height texture in 117:** the sea spectrum is procedural (`ocean_simulation.fx` JONSWAP/TMA/Donelan-Banner, `cH0/cOmega -> cHtDx/cHtDy/cHtDz -> cGradientOutput`); the engine ships only `data/base/graphics/engine/water/caustics.dds`, `.../water/foam01.psd`, `.../environment/rainsplash2_bump.dds` loaded in `0x14260c8d0` (`0x14260c93a/9a8/cb30`, results `water+0xb0/+0xb8/+0xc0`) plus noise elsewhere. `model_water.fx` loads `data/base/graphics/engine/water/foam01.psd` and `noise01` (viewer paths). `cWaveGradients` is the runtime `Gradients` array (256² × 8 slices, 6 mips); `water_ocean.fx` samples slices 0–3 as `FactorsSim0[0..3]` and 4–7 as `FactorsSim1[0..3]` (`water_ocean.fx:225-233`); `model_water.fx:148-172,490,723` and `water_inland_water.fx:348,703` sample **slice 3 = sim0 (coastal) band 3** with `cBand3PatchDims`.
- **Effects loaded by CWaterManager `0x14260af20`:** ocean_simulation.fx → `water+0x98` (and `OceanSim+0x30` = `water+0x4740`); the water_ocean.fx effect is `water+0x64830` (its loader target `0x14afb8640` via thunk `0x142612c60` at `0x14260b3c8` is protected/UNKNOWN; the path `water_ocean.fx` and `PHYSICAL_WAVES_ENABLED` define are from the names table/earlier §4.1, not read here; techniques 2/3/8/0.. confirm it is the ocean-surface effect); `constants_water.fxh` → `water+0x64838` via `0x1425deb40` (`0x14260b3f8..0x14260b448`); water_effects.fx → `water+0x64840` with `NUM_WATER_EFFECTS_UPDATE_THREADS=8`, `NUM_PARTICLES_PER_CELL=8` (`0x14260b4da..0x14260b573`); local_water_area.fx → `water+0x64848` with `MAX_LOCAL_WATER_AREA_COUNT` (`0x14260b5e5..0x14260b66c`); the physical-waves effect is `water+0xa0` used in pass `0x14260ec30` (technique 0 `tPhysicalWavesSimulation`; its loader target `0x14aface10` called at `0x14260af7f` and the path `water_physical_waves.fx` are from the names table, body protected/UNKNOWN). The purpose of the separate `constants_water.fxh` "effect" object `+0x64838` is INFERRED: shared cbWater definition/ready gate (its `+0x155` is checked by `0x14260bf10` alongside `+0x64830/+0x64840/+0x64858`).
- **Shared named shader slots cached in the manager (`0x142564a30([0x1472e72c8], name)` at `0x14260b240..0x14260b371`):** `water+0x58` `cWaterInfoMapRG`, `+0x60` `cWaterInfoMapBA`, `+0x68` `cPhysicalWavesMap0`, `+0x70` `cOceanFoamMap`, `+0x78` `cWaveDx`, `+0x80` `cWaveDy`, `+0x88` `cWaveDz`, `+0x90` `cWaveGradients`; `water+0x28` flag = all found. `0x14260b3a0..3ba` sets it. `0x1426114d0` (called at Pass A `0x14260bf89`) feeds weather textures/flow/depth into the manager's binding slots (`water+0x58/+0x60/+0x68/+0x70/+0x78/+0x80/+0x88/+0x90` etc.).
- **Physical-wave resources:** `water+0xf0` RTT `RT_PHYSICAL_WAVES` (id 0x11, `0x14260d7d2`), `+0xf8` RTT `RT_OCEAN_FOAM` (id 0x12, `0x14260d81f`), `+0x100/+0x108` temp maps `WaterManager.PhysicalWaveTmp`/`WaterManager.OceanFoamTmp` created via helper `0x14af8edb0` at `0x14260d96f/0x14260da2e` with size `settings+0x154` (`0x14260d68c`); `settings+0x14c` planar reflection target scale recorded into `water_reflection.fx` targets (`0x14260d308/383`). Pass 0x19 Physical Waves (`0x14260ec30` in `0x14260ec30..0x14260efd2`) gates on `water+0x21c` step flag, bit 53 reset == 0, session/weather, maps `+0xf0/+0x100/+0xf8`, effect `water+0xa0` ready, `water+0x118` byte; binds `+0x128` RT_PHYSICAL_WAVES, `+0x130` RT_OCEAN_FOAM, `+0x138` flow map (`[weather+0x78]+0x88`), `+0x140` PhysicalWaveTmp, `+0x148` OceanFoamTmp, `+0x150` depth; dispatches `ceil(settings+0x154/8)` groups per axis, `vt28(t2,t2,1,0,0)` at `0x14260eea1`, then `vt45` copies temp→RTT (`0x14260ef2e`, `0x14260efa7`). Step gate `0x14260e190`: clears/raises `water+0x21c`; forced step = `[0x1472e72e0]+0xbc & 2`; due time `water+0x218` compared with `[[0x14746f610]+0x3dc8]+0x2c` ms; schedule `now+33 ms` (0x21) after gap ≥165 ms (0xA5), otherwise advance by 33 ms steps (`0x14260e1f9..0x14260e262`, constants 0x21/165/1000 in code). Step flag is returned/cleared by pass D `0x14260dff0`.

### 6. Water passes: registration, order and gates (PROVEN; callbacks in installed exe)

Registration calls are to `0x1422b5170(registry, passId, MT_id, callback, name, flags)` inside `0x1422aca10` (`MT_WATER = 30 = 0x1e`):

| pass id / name | reg. call | callback → body | gates | effect / technique |
|---|---|---|---|---|
| `0x0e` **Render Ocean Wetness Mask** | `0x1422acfc5` (14,30,`0x1422ae510`, name `0x145565550`, flags 0) | `0x1422ae510 E9 5B BA 0A 00` → `0x142359f70` | main view; session/weather; `[[0x1472e72a0]+0x130]` non-null; `water+0x64830` ready; `water+0x64858 != 0`; bind `0x14246f030(..., v5,0,0,arg4)` | `water_ocean.fx` **technique 8 `OceanWetnessMask`** (technique number `BA 08 00 00 00` at `0x14235a084`, call `0x1424e9790(v3,8)` at `0x14235a08c`, `vt22(4,0)` at `0x14235a0c1`) → `RTT_WETNESS_MASK` |
| `0x02` **Ocean reflection mask** (before Deferred Shading) | `0x1422ad626` (2,30,`0x1422ae800`, name `0x145565f98`, flags 8) | `0x1422ae800 E9 1B B4 0A 00` → `0x142359c20` | weather+0x78; `(settings+0x1f3 != 0 or [0x1472e7280]+0xe9c != 0)`; env `+0x410 != 0`; `water+0x64858 != 0`; patch list non-empty; `water+0x64830` ready; `water+0x4700/+0x4708`; pass flags `+0xc0/+0x98`; weather flow `+0x78+0x88`; pass slots `+0x1c0/+0x1c8`; command context | binds flow map + depth; calls **`0x142357a10(pass, water+0x46e8, water+0x64830, 0, 2)`** and **`(..., 1, 2)`** (`0x142359ed3/0x142359eec`) → `water_ocean.fx` **MaskPatchInner/MaskPatchBoundary** (2/3, or 6/7 wireframe) into `RTT_REFLECTION_MASK` |
| `0x14` **Ocean water rendering** | `0x1422adad4` (20,30,`0x1422aeb00`, name `0x145566308`, flags 2) | `0x1422aeb00 E9 BB 8B 0A 00` → `0x1423576c0 E9 5B 41 28 08` **jmp protected `0x14a5db820`** | body protected (UNKNOWN); non-protected `0x142357a10` called from protected body at `0x14a5dbaf6`/`0x14a5dbb0c` | `water_ocean.fx` surface (`PatchInner`/`PatchBoundary` 0/1 or 4/5 wireframe — base technique passed by protected caller not read; INFERRED 0 from technique table) → `RTT_DEFAULT_WITH_VELOCITY`; 140-byte `cbOceanRenderingPerCall` filled in `0x142357a10` |
| `0x19` **Water FFT simulation** | `0x1422ad18d` (25,30,`0x1422ae5f0`, name `0x145565430`, flags 0) | `0x1422ae5f0 E9 BB 8D 0A 00` → `0x1423573b0` | as in "4. OceanSimulator": pass flags `+0x98/+0x10`, main view, session/weather, `water+0x64830` ready, `water+0x4740` (ocean effect) ready | `ocean_simulation.fx` techniques **0** Init (16,16,8), **1** Update (16,16,8), **6/7** radix-2 vertical/horizontal (256,1,8)/(1,256,8) ×3, **2** Gradients (16,16,8) |
| `0x19` **Physical Waves Simulation** | `0x1422ad1d7` (25,30,`0x1422ae610`, name `0x1455653f0`, flags 0) | `0x1422ae610 48 8B 0D E1 8C 03 05` (loads `[0x1472e72f8]`) `E9 14 06 36 00` → `0x14260ec30` | step flag `water+0x21c`, bit 53 reset==0, session/weather, `+0xf0/+0x100/+0xf8`, effect `+0xa0` ready, `water+0x118` byte | `water_physical_waves.fx` **technique 0 `tPhysicalWavesSimulation`**, `ceil(settings+0x154/8)²` groups, 8×8×1, temp→RTT copy |
| `0x05` **Update Water Effects** | `0x1422adbe6` (5,30,`0x1422aeb70`, name `0x145566258`, flags 0) | `0x1422aeb70 E9 FB 99 0A 00` → `0x142358570` | main view; `(~engine+0x21c)&engine+0x218&0x10`; `settings+0x15e != 0`; pass `+0x98`; weather flow/depth; `water+0x64840` ready; pass `+0x160`; depth `[[0x1472e72f0]+0x560]+0x48`; `water+0x278/+0x280` | binds `arg1+0x170..0x1a8`; `water_effects.fx` **technique 0 `WaterEffectsLaunchSpray`**, **technique 1 `WaterEffectsUpdateSpray`** (`0x1423587b9`/`0x142358844`), compute grid from `water+0x64b10` dims (`0x1423157d0(..., [water+0x64b10], 0x800000008)`) |
| `0x05` **Render Water Effects** | `0x1422adc29` (5,30,`0x1422aeb80`, name `0x145566240`, flags 0) | `0x1422aeb80 E9 7B 9D 0A 00` → `0x142358900` | `b[water+0x288] != 0`; `(~engine+0x21c)&engine+0x218&0x10`; main view; `settings+0x15e`; env+0x410; pass `+0x98`; weather flow; pass `+0x160`; `water+0x64840` ready; `water+0x278/+0x280`; `[0x1472e7240]+0x58` | binds `arg1+0x1a0/188/190/198/1a8/180`; `water_effects.fx` **technique 2 `WaterEffectsRender`**; cell loop `((water+0x64b10>>32) * i[water+0x64b10])` with `vt26(..., v16*16)` (`0x142358cc0`) |
| `0x0d` Wave Particles / Churn Particles (MT_PARTICLE) | `0x1422ad081`/`0x1422ad0a6` | `0x1422ae560`→`0x142634410(pass,1)`; `0x1422ae570`→`0x142634060` | particle layers of type 1/2 | write `water+0xf0` RT_PHYSICAL_WAVES / `+0xf8` RT_OCEAN_FOAM (`particle_bindless.fx` ParticleWave/ParticleChurn); feeds pass 0x19 physical waves |

- **Order:** pass `0x02` Ocean reflection mask runs before `Raytrace Reflections` and `Deferred Shading`; pass `0x05` chain has Render Inland Waters, …, Transparent Light Volumes, **Update Water Effects**, Copy Default Depth, **Render Water Effects**, …; pass `0x0e` has Render Inland Wetness Mask, **Render Ocean Wetness Mask**, Apply Wetness Deferred; pass `0x14` Ocean water rendering runs after Copy Default Color/Depth and before pass `0x05` Render Inland Waters (per `ANNO117-RENDER-CORE.md` §1.2 and the hot-air order, lines 239-272); pass `0x19` order is Update GPU Particles, **Water FFT simulation**, Compute River Waves Gradient, **Physical Waves Simulation**, Prepare Tiled Deferred Shading, Raytrace AO/GI. Manager slots: lifecycle `+0x50` (`0x14260e190`) runs before pass A `+0x70` (`0x14260bf80`), which runs before pass B `+0x90` (`0x14260e6a0`, GUI water-info preview only when `water+0x258 != 0`), pass C `+0x98` (`0x142392570`), pass D `+0xa0` (`0x14260dff0`).
- **Pass A `0x14260bf80` in detail:** calls `0x1426114d0` (binds weather flow/depth textures to manager slots), `0x1426126c0` (cbWater update/upload), `0x14260fd40` (physical-wave window + cbWaterPhysicalWaves upload), then builds `water+0x2c..+0x50` for cbPerFrame (above) and binds surface maps via `water+0x64b20.vt2` (weather flow map `[weather+0x60]+0x120`) and `water+0x64b28.vt2` (depth `[[0x1472e72f0]+0x598]+0x48` with slot 1), `0x14260c051/0x14260c090`.
- **Pass C `0x142392570`** is a generic manager helper walk calling element method `vt4` over the vector at `this+8..+0x10`; **pass D `0x14260dff0`** walks the same vector calling element method `vt5` and returns `b[this+0x21c]` after zeroing it (`0x14260e02e/0x14260e03e`).

### 7. Viewer status (read-only check of current Rust/Python code; gaps)

- **Current 117 small waves / model water (pools, basins, fountains):** `rust/files/src/ripples_117.rs` reads `WaveSettings`: ambient `<Water>` **CoastalWave*** tags only (fetch, wind_speed, directionality, ocean_depth, seed), band-3 constants from `0x14260b1d7` (31, 1.19, FLT_MAX), grid `256` from `0x14235325c`, `6` from `0x142353544`, `band = NUM_OCEAN_BANDS -1 = 3` from the shipped `.fxo` define, `start = 200.0f` via the pattern at protected `0x14afaa0f3` (protected, not re-verified here), wind `(1,0)` from constructor `0x14257124f`. `rust/render/src/ripples.rs` + shaders `ripples_117_spectrum.frag`, `ripples_117_waves.frag`, `ripples_117_turns.frag`, `ripples_117_slopes.frag` run an FFT of **only band 3 of sim0**, with `u_seconds = self.start + lived` (`ripples.rs:183`; `app/water_ripples_117.py:255` uses `start_seconds + seconds`). `rust/app/src/shown.rs:1638-1657` passes `lived` (show seconds) to `Ripples::lay` and `u_time`; `scene.frag` samples `u_water_waves` at `(position.xz * u_water_small_scale, slice 0)`.
- **Wave speed check (corrects the job premise):** the current 117 viewer runs the ripples at **1.0 wave-second per show second** plus start 200 s, which **matches** 117's `clock += frame_ms/1000` and reset 200.0f. It does **not** use Anno 1800's wave clock for 117: 1800's `WaveClock` (rate `1000/divisor*rate` = `0.1` s/s from `0x141daa5b0`) is applied only by `rust/render/src/waves.rs:129` to 1800's shipped wave volume; `BASE_WATER_SPEED = 0.1` in `scene.frag:401` / `app/gl_viewer.py:778` / shipped `model_water.fx:31` is the **flow-map scroll** constant in `GetFlowParameters` (`cTimer.x * flowSpeed * 0.1 * 10`), not the wave clock. What is **MISSING** in the viewer's clock: the reset on `[0x14746f0c8]+0x220` bit 53, the main-view-only advance (`+0x3c0`), and the true session start if the protected pattern fails (NF, no start substituted). The 117 viewer also still uses fixed `WIND = (1,0)` (job 122), and computes only Band 3 / Sim 0 (coastal), no Sim 1 (offshore), no bands 0–2, no 3-component displacement FFT (`HtDx/HtDy/HtDz`), no fold alpha, no `cOceanFoamMap`/`cPhysicalWavesMap0`, and no physical-wave simulation (the engine itself dispatches the radix-2 FFT, so the viewer's radix-2 port matches that choice).
- **Ocean surface and sea around ships:** `app/sea_surface.py` was deleted on 2026-12-20 (`docs/shared/fixes/ground-water-and-placement.md:62`: "the viewer no longer draws a sea around ships or coastal buildings"); neither Python nor Rust (`rust/app`, `rust/render`) has any `water_ocean.fx` / ocean plane / physical-wave pass. So the "sea shown around ships is a simple stand-in" is historical; **current sea around ships is MISSING**. The Rust viewer only builds `Ripples` when `model.waters.is_117 && wet > 0` (`shown.rs:339`) and binds it to `u_water_waves`; there is no pass for Ocean water rendering (0x14), Ocean reflection mask (0x02), Render Ocean Wetness Mask (0x0e), Water FFT simulation (0x19), Physical Waves Simulation (0x19), Update/Render Water Effects (0x05), or the ocean mesh/grid (`OceanVB/IB`, 36-byte patch list). `model_water.fx` materials in 117 therefore show only the viewer's single-band FFT approximation; the engine's `water_ocean.fx` ocean surface, physical waves, foam, wetness, water effects and ocean-reflection/wetness passes are **MISSING** in the viewer (`water_inland_water.fx` is only used by the separate 117 lava-river port in `rust/render/src/lava.rs`, not as the engine's inland-water pass, which has its own `MT_INLANDWATER` manager id 31 and is outside this job).

### 8. UNKNOWNs and protected targets (not inspected)

- Protected (`>= 0x1478ed000`): `0x14afa9dc0` (CWaterManager ctor; global registration store and initial `+0x64850` not read here), `0x14afb8640` (water_ocean.fx load, PHYSICAL_WAVES_ENABLED define), `0x14aface10` (water_physical_waves.fx load), `0x14afb32d0` (resource/binding setup; body UNKNOWN), `0x14afb2530`, `0x14afb0ce0`, `0x14afb0820` (wrapper slot +0xb0), `0x14a5db820` (Ocean water rendering pass body; only its two calls to `0x142357a10` at `0x14a5dbaf6/0x14a5dbb0c` are visible in the non-protected helper's caller list), `0x14afb3499` (reader of `water+0x98`), `0x14a3bb7d0` (ambient `<Water>` sub-reader, job 122).
- Plain-code UNKNOWNs: writer of `water+0x1bc` (source of `cbWater+0x4c`/cbPerFrame+0x1e0 `cCausticsIntensity`), writer/meaning of `water+0x288`, `water+0x498` etc where not tied to a proven field; class/name of the per-pass instance `arg1` passed to pass callbacks (fields `+0x98`, `+0x10`, `+0xa0`, `+0x160`, `+0x170..` are proven used, class is not); where `OceanWaveHeightsWriteReadback` (technique 3) or radix-8 techniques 4/5 are dispatched; whether `0x142354700` "Waves Init" is re-dispatched every frame (no dirty flag was seen in the callback path); exact mapping of every ambient `<Water>` tag to the 144-byte view block copied at `0x14260e040` (INFERRED from counts/order and shader `GetSimulationFade`); purpose of the `constants_water.fxh` effect object `+0x64838` (INFERRED shared cbWater/ready); full matrix math of `0x142357a10` (globals `0x146bdad70..`, base technique passed by protected Ocean water rendering caller); viewer's `start_seconds` value beyond the protected pattern at `0x14afaa0f3`; actual 117 session-start wave time and live wind in the viewer remain protected/INFERRED.

### 9. What an object's water lacks, and what an open sea would take (renderer chat, 2026-12-27; read, nothing built)

Counted in the shipped text with the remarks taken out: `model_water.fx` reads **one** number of `cbWater`, `cBand3PatchDims`, and
one picture of the manager, slice 3 of `cWaveGradients`. Both are followed (`ripples_117.rs`). Not followed:
- (followed since the renderer's last hand-in of 2026-12-27, see Job 63 (c)) the live heading of the wind; it was fixed at (1,0).
- the start of the clock again at 200 s when a session begins, and its stand-still outside the main view: nothing to see.

An open sea, 18 parts (P: a part of it is there, for the one band of the coast): 1 start of the spectrum (P), 2 spectrum of the moment (P),
3 transform in two ways (P), 4 slopes (P), 5 grid with its levels, 6 list of patches, 7 surface `PatchInner`/`PatchBoundary`,
8 numbers of `cbWater`, 9 maps of the island (info, flow, distance to the coast), 10 areas of local colour, 11 bent view, absorption and
caustics, 12 mask for the mirror, 13 mirrored scene, 14 physical waves and foam, 15 wave and churn particles, 16 spray moved, 17 spray
drawn, 18 wetness mask. Hindrances: the body of the surface pass is protected (`0x14a5db820`); part 9 belongs to an island, and what the
game takes without one is UNKNOWN. The user had the earlier stand-in for the sea removed (2026-12-20): ask before a new one.

## Model water: every shipped material beside our reader (window chat, 2026-12-27)

Counted in the installed game's files and read in today's exe; nothing here was measured in a picture.

- **Game data.** 851 materials of the class `[ModelWater]` (`ShaderID` 7) in 552 of the 19,444 `.cfg` files. They differ: `cAbsorption`
  70 values, `cFlowNormalIntensity` 73, `cWaterDepthFade` 69, `cWaterTexScale` 67, `cWaterDistortion` 67, `cScattering` 61,
  `cWaterFoam` 61, `cSmallWaveTexScale` 58, `cFlowSpeed` 48, `cGlossinessFactor` 41; 13 flow maps, 17 normal maps.
  `USE_SMALL_WAVE_TEXTURE` 519 on, `NORMAL_ENABLED` 378 on, `FLOW_MAP_ENABLED` 290 on, `DIFFUSE_ENABLED` 247 on,
  `FLIPBOOK_ENABLED` 200 on (films of 80, 64 and 7 pictures), `cAlphaBlendsOpaque` 0 in 206, `DETAIL_MAP_ENABLED` 6 on,
  `VERTEX_COLOR_FOAM` never on.
- **Shipped shader.** `data/shaders/materials/model_water.fxm` names 13 fields and 4 switches; `model_water.fx` also uses
  `cDiffuseColor`, `cGlossinessFactor` and the film's six numbers. `Water::of` and `Film::of` in
  `rust/files/src/layers.rs` read all of them; the colour and the gloss come through `rust/render/src/looks.rs`.
- **Exe, confirmed 2026-12-27** with `anno_research 117 code`: `0x14260c9a1` `48 8D 05` lea rax
  "data/base/graphics/engine/water/foam01.psd"; `0x142563700` `48 8D 15` lea rdx
  "data/base/graphics/engine/noise/noise01.png". The two places `rust/files/src/water.rs` reads at run time.
- **Tags of these materials that our code does not read:** `PUDDLES_ENABLED` (on in 467; puddles in rain,
  `functions_wetness.fxh`, and our program has no rain), `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION` (on in 23; open as
  B6 of the plan). `SHEEN_ENABLED` is on in 28, and `model_water.fx` has no sheen: left out on purpose in `looks.rs`.
- **Not checked here:** `scene.frag` line by line beside the shipped shader, the small waves (`ripples_117.rs`), any picture.

## Model water: the shipped shader beside ours, line by line (renderer chat, 2026-12-27)

Read whole: `model_water.fx` and what it includes, beside `rust/render/shaders/scene.frag` (v0.0.14; line numbers of that version), and all
**1,240 compiled variants** in `shaders.rda` (`data/shaders/cache/windx12/…_fad4fb276d59a16e_….fxo`, FileDB v3 with DXIL inside), taken apart with the
game's own `Bin/Win64/dxcompiler.dll` (`dxil.py` in the tools of the renderer chat). Mended 2026-12-28 (D4).

| Field or step | shipped line | our line | |
|---|---|---|---|
| `cWaterTexScale` | model_water.fx:406 | scene.frag:2414 | same |
| `cFlowSpeed`, flow map, two phases (0.1, 10, 0.5, 2) | :430–442, functions_water.fxh | :2408–2441 | same |
| `cFlowNormalIntensity`, blue of the flow map as strength | :428–440 | :2407–2412 | same |
| small waves `cSmallWaveTexScale`, at world x and z | :482–492 | :2447–2452 | same; they run with the live wind since the hand-in of 2026-12-27 (`ripples.rs`) |
| `cWaterDistortion`: bent view, 8 places, mirrored sampler | :212–266 | :485–498 | same |
| `cAbsorption`, `cScattering`, `cDiffuseColor` (^1/2.2) | :273–290 | :2517–2527 | same |
| `cWaterFoam`, noise01, foam01, at texture coordinates | :111–127 | :2528–2547 | same |
| `cGlossinessFactor`; roughness 0.05 to 0.15 at 3 to 20 m | :547, :571–572 | :2498, :2969–2972 | same |
| Fresnel 0.04 with roughness | :576–580 | :2973 | same |
| `cAlphaBlendsOpaque`, `cOpaqueAlpha` | :460–476 | :2435–2436 | same |
| film (`FLIPBOOK_ENABLED`, 6 numbers) | :408–425, :448 | :2418–2432 | same |
| detail pictures (`DETAIL_MAP_ENABLED`, 6 materials) | :522–534 | :2474–2495 | same |
| caustics, formula and curve | :130–190 | :546–571, :2947–2959 | same but for the sun's direction and the edge of the shadow, see 1 and 2 |
| mirror on the water | :372–400 | :2960, :2986 | same |
| depth is not written | :784 `ZWriteEnable = FALSE` | `mixed_depth.rs`, `renderer.rs` `draw_mixed` | same |
| numbers that a material leaves out | defaults of the `.fxm` | `templates.rs` `Fields::value` | the shader's own default, by reading; a count over all 851 is still to be made (`looks.rs` `water()` would hand on 0.0 for a None) |

**Different, mended on 2026-12-28 (`drawing`, D4); shipped lines and the exe read again that day, confirmed 2026-12-28:**
1: `daylight_117.rs` `at()` gives `uncapped_sun` and `water_sun`, the 0.5 is read from `functions_water.fxh`; shine and caustics take `u_water_sun`.
2: `water_shadow` in `scene.frag`, 8 and 10 read by `water_shader.rs`. 3: `shaders.rs`, `brdfInput.Flags` with `BRDF_FLAG_DISABLE_AO` (water, glass, ghost).
4: `solid_mirror`; CLOSE: also for foam behind another water, where the game asks for `cReflectTransparentDepth`. 5: shadow 1.0 for the solid parts.
6: `nudged` in `scene.vert` and `scene_skinned.vert`: the game adds 0.000001 to a number that is n / distance, with n = 0.5 m (`0x14ae9695f`), so the water lies nearer by at
most 0.000002 of its distance.

**What was different:**

1. **The sun's direction on water.** Shine (:586) and caustics (:147, :156, :176) take `GetWaterSunDirectionWS()` (functions_water.fxh:1251):
   `-normalize(cLgtDirectionUncapped + cLgtDirection * 0.5)`; with a bound light the fixed direction (1, 0, 1.8) of the view, 1.4 raised. Ours takes the capped
   light alone (`sun` at scene.frag:2976, `sun * game` at :2957), and `rust/files/src/daylight_117.rs` gives `water_sun` and `uncapped_sun` as that light too.
   Exe, read with `code` on 2026-12-27 in `0x142474de0`: +0x3CD0 (uncapped) is by day the sun's own direction (`0x1424750db C5 FB 11 83 D0 3C 00 00`, from
   [rbp+50h]), at night the moon's (`0x1424750f6`, the same number as +0x3CB8 at `0x1424750ba`); the switch is the byte +0x3C84 (`0x142475089`). +0x3CC4
   (capped) comes from `0x1424755c0` by day and `0x1424756a0` at night (stored at `0x14247514a`). Lights with fixed directions: both are the sun if it is
   above the horizon, else the moon (`0x142474ee7` to `0x142474f0d`). *Mend:* give both directions in `daylight_117.rs`, read the 0.5 from the shipped text
   as `daylight_1800.rs` does, and take `u_water_sun` in both places.
2. **The edge of the shadow on water.** :584, and :302 for the ground under the caustics: `psShadow2Obj(8, 10, …)`: the middle and 9 rows of
   `cShadowSampleOffsets` times **8** texels. Compiled: a loop of 9 with `fmul …, 8.0` and the sum times 0.1, in all 1,240 variants. Ours:
   `shadow_pcf(v_world, u_shadow_radius)` at :2939 and :2954 with the 1.5 texels and 6 places of solid things: our edge is 5.3 times narrower.
3. **No shade in corners on foam, leaves and other solid parts of water.** `brdfInput.Flags` has `BRDF_FLAG_DISABLE_AO` (:553), and no compiled variant
   has a picture of that shade. Ours gives it (`rust/files/src/occlusion.rs`, `takes`: only `DISABLE_SSAO_SAMPLING` is asked). The same flag has to be asked
   of `model_glass.fx`.
4. **The solid parts mirror too.** `SampleSpecular` (functions_lighting_base.fxh:647–693) puts `cReflectMap` in the place of the sky there, where
   `cReflectTransparentDepth` lies behind. Compiled: the picture is read twice, once for the water, once behind that depth for the solid part. Ours: water only.
5. **The solid parts get no shadow of the sun (PROVEN).** `functions_lighting_base.fxh` is included before `BRDF_SHADOW` is defined, so
   `SampleShadowMap` gives 1.0. Compiled: the pixel shader asks `cShadowMap` once (540 variants) or twice (the 700 with small waves), always as in 2,
   and never with the edge of solid things. Lamps do shine there and have shadows (`cLocalShadowAtlas`, 496 variants). Ours darkens foam and leaves in the shade.
6. **A nudge against flicker** where two waters lie on each other: `output.Position.z += 0.000001 * rand` (:367, depth from 1 near to 0 far). Not in our
   `scene.vert` and `depth.vert`.

**Left out, by name:** the level of aqueducts (`ENABLE_SPLINE_WATER_FLOW`), `ApplyUndiscovered`, ray traced mirrors, puddles (rain), `VERTEX_COLOR_FOAM`
(never on), shadows of clouds (the game hands 1.0 to its water). **Still to check:** the tint `diffuse * input.Color.rgb` of the solid part (ours takes the
picture alone); 4K pictures of three waters whose numbers differ most.
