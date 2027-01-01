# ANNO 117 — sky and reflection generation (Anno117.exe + the 117 archive)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [0. The answer to the job's question](#0-the-answer-to-the-jobs-question)
- [1. The sky target: a 2D `rgba16f` texture, per-face fields — PROVEN (shipped source)](#1-the-sky-target-a-2d-rgba16f-texture-per-face-fields--proven-shipped-source)
- [2. The pass chain — PROVEN (technique list of `sky.fx`)](#2-the-pass-chain--proven-technique-list-of-skyfx)
- [3. What Anno117.exe says — PROVEN: the sky effect's resource binder](#3-what-anno117exe-says--proven-the-sky-effects-resource-binder)
- [4. UNKNOWN (tried)](#4-unknown-tried)
- [5. Viewer status](#5-viewer-status)
- [6. Next steps](#6-next-steps)
- [7. Reflected-cloud pass in the installed build (E12, in progress)](#7-reflected-cloud-pass-in-the-installed-build-e12-in-progress)
- [8. E12 points 1-4 answered (2026-12-26, installed exe)](#8-e12-points-1-4-answered-2026-12-26-installed-exe)
- [9. cbClouds writer and the atmosphere object (2026-12-26, installed exe)](#9-cbclouds-writer-and-the-atmosphere-object-2026-12-26-installed-exe)
- [10. MT_SKY manager (id 32): lifecycle, update triggers and what is baked vs dynamic (job 88, installed exe, 2026-12-27)](#10-mt_sky-manager-id-32-lifecycle-update-triggers-and-what-is-baked-vs-dynamic-job-88-installed-exe-2026-12-27)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

Game: **Anno 117 - Pax Romana**. Anno 117 only. Labels: **PROVEN** (shipped file or decoded
byte/string), **INFERRED**, **UNKNOWN** (with what was tried).


> **Evidence-base correction (2026-12-05; supersedes the 2026-11-30 "packed exe" note).** `Anno117.exe` is **not**
> packed in the sense that note claimed: Binary Ninja's view (view_1, `tools/Anno117.exe.bndb`) is the same file at
> the same addresses (BN reads `CEngineSettings` at `0x14555f918`, the address the PE section table gives). The quoted
> "BN" addresses in this note's 2026-11-30 correction (`0x1451e4db0`, `0x1451e4818`, …) are the **Anno 1800**
> addresses of those strings; proof in `research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`. The exe is
> protected at its entry and its section names are non-standard (see `docs/anno117/engine/ANNO117-ENGINE-MAP.md`
> §1-§2), but file, BN and instruction addresses are one address space, so byte-scan VAs computed with the PE section
> table are valid. UTF-16 strings have no BN string-index entry but can be read at their VAs.

## 0. The answer to the job's question

**`RTT_SKY_CUBEMAP` does NOT exist in Anno117.exe** — 0 occurrences (PROVEN by byte search of the shipped exe,
2026-12-05). The address `0x1451e4db0` quoted in the 2026-11-30 correction is that string's address in **Anno1800.exe**.
117's own render-target name block is `.udata` `0x145561c98..0x145562198`, 45 `RTT_*` strings (listed in
`ANNO117-OCEAN.md` §4); it contains no cubemap name. 117's sky resources are instead looked up by the effect's
parameter names — `cSkyTarget` `0x14559be70`, `cSkyTexture` `0x14559be80`, `cHDREnvMap`, `cPlanarClouds`,
`cAtmosphereTransmittanceTarget`, `cAtmosphereMultiscatTarget`, `cLightDataUAV` — through the name-keyed render
resource registry, §3.

What 117 ships instead is a **sky generation system** in `data/shaders/fx/sky.fx` (49,232 B): a 2D
rgba16f target filled per sky face by compute passes, plus atmospheric LUTs, SH irradiance and an HDR
reflection-map chain, with the sky *geometry* (moon, stars, northern lights) drawn into the deferred
G-buffer.

## 1. The sky target: a 2D `rgba16f` texture, per-face fields — PROVEN (shipped source)

```
RWTEX_FORMAT("rgba16f") RWTexture2D<float4> cSkyTarget;
TextureCube<float4>                        cSkyTexture;
Texture2D<float4>                          cHDREnvMap;
RWStructuredBuffer<LightData>              cLightDataUAV;
```

```
cbuffer cbSkyGen
{
    float3 cSkyFaceX;  uint cSkyFaceID;
    float3 cSkyFaceY;  float cSkyRoughness;
    float3 cSkyFaceDir; uint cSkyConvolveClearSky;
    float  cSkyStrength; uint cSkyNumBaseSamples; uint cSkyNumRoughBasedSamples; float cSkyMapRotationY;
    float3 cGroundColorAmbient; float cLightningBrightness; float cLightningTimeOfDay;
    float  cAuroraStrength; uint cNightSkyUseTexture; float cMinimumSkyLight;
};
```

So the generator writes **one 2D rgba16f target**; the face is selected by `cSkyFaceX`/`cSkyFaceY`/
`cSkyFaceDir` and `cSkyFaceID` rather than by a cube view. How the six faces are laid out in the 2D
target (an atlas, or one dispatch per face into a single-face target that is copied later) is
**UNKNOWN** — the shader alone does not say, and the creator was not found in the exe (§3).

## 2. The pass chain — PROVEN (technique list of `sky.fx`)

| technique | shader | role |
|---|---|---|
| `Moon` | vsMoon/psMoon | moon geometry into `RTT_DEFAULT_WITH_VELOCITY` |
| `CMoon` | vsCMoon | second moon pass, same target |
| `SkyBoxStars` | vsSkyBox/psSkyBox | stars into `RTT_DEFAULT_WITH_VELOCITY` |
| `NorthernLights` | psNorthernLights | aurora into `RTT_DEFAULT_WITH_VELOCITY` |
| `ComputeTransmittance` | `csComputeTransmittanceLUT` | atmosphere transmittance LUT |
| `ComputeMultiscat` | `csComputeMultiscatLUT` | multiple-scattering LUT (`ATMOSPHERE_MULTISCAT_SPHERE_SAMPLES` 64) |
| `ComputeAtmosphericLight` | `csComputeAtmosphericLight` | per-light atmosphere term |
| `ComputeSky` | `csComputeSky` | sky radiance into `cSkyTarget` (per face) |
| `ConvolveIrradianceSH` | `csConvolveSkyIrradianceSH` | SH irradiance (`CONVOLVE_SKY_IRRADIANCE_THREADGROUP_SIZE` 8) |
| `FilterReflection` | `csFilterReflection` | reflection-map filtering |
| `CreateReflectionMap` | `csCreateReflectionMapFromHDR` | reflection map from the HDR environment map |
| `AddReflectedClouds` | `csAddReflectedClouds` | reflected clouds |

The surface reflection for the sea in 117 therefore comes from this **HDR reflection-map chain**, not
from a small static sky cube. The exact target formats/sizes of the LUTs and the reflection map are set
by the exe's render-graph descriptors, which are **UNKNOWN** here (§4).

## 3. What Anno117.exe says — PROVEN: the sky effect's resource binder

Strings (ASCII, `.udata`; every VA read back in BN on 2026-12-05):

| name | VA | evidence |
|---|---|---|
| `cSkyTarget` | `0x14559be70` | RIP-relative load at insn `0x1425f04e3` in `sub_1425f02a0` |
| `cSkyTexture` | `0x14559be80` | RIP-relative load at insn `0x1425f0533` in `sub_1425f02a0` |
| `cAtmosphereTransmittanceTarget`, `cAtmosphereMultiscatTarget`, `cLightDataUAV`, `cHDREnvMap`, `cPlanarClouds` | not read yet as VAs (`sub_1425f02a0` loads them as immediates) | same function; names PROVEN from the decompiled body |
| `RTT_REFLECTION` | `0x145562198` | render-target name block; registration UNKNOWN |
| `RTT_SKY_CUBEMAP` | — | **NOT PRESENT** in Anno117.exe (0x1451e4db0 is its Anno 1800 address) |

The binding flow — PROVEN from `sub_1425ef030`/`sub_1425f02a0` (Pseudo C) with the reference sites confirmed by
`tools/annore/pe/pe_xrefs.py --all-sections`:

1. `sub_1425ef030(engine, renderer)` `0x1425ef030..0x1425ef3a6` gates on `renderer == *(engine+0xf8)` and
   `*(renderer+0x154) != 0`, looks up the 12-byte key **`cbAtmosphere`** (two immediates `0x70736f6d74416263` +
   `0x65726568`) in the renderer's string-keyed registry, then calls `sub_1425f02a0` twice (insns `0x1425ef357`,
   `0x1425ef381`).
2. `sub_1425f02a0(engine, renderer, out)` `0x1425f02a0..0x1425f0680` resolves each name through
   `sub_1424e8af0(renderer, name)` — a walk of the vectors at `renderer+0xc8..+0xd0`, each element's
   `+0x28..+0x30` vector, comparing the string length at object `+0x18` and then `memcmp` — then `sub_1424e8bd0`
   (a second source), then `sub_1425638e0(nullptr, name, type)` as the engine's fallback/default creator.
3. It writes the binding struct `out`: `+0x8` = the object keyed by the 8-byte constant `0x6e6547796b536263`
   (bytes `cbSkwGen`), `+0x10` = `cAtmosphereTransmittanceTarget` (type `0x1e`), `+0x18` =
   `cAtmosphereMultiscatTarget` (`0x1a`), `+0x20` = `cLightDataUAV` (`0xd`), `+0x30` = `cSkyTarget` (`0xa`),
   `+0x40` = `cSkyTexture` (`0xb`), `+0x38` = `cHDREnvMap` (`0xa`), `+0x28` = `cPlanarClouds` (`0xd`);
   `out[0]` is the AND of every lookup (the complete-binding flag that gates the pass).

UNKNOWN (with what is missing): the meaning of the type integers (resource-kind enum, INFERRED), what
`sub_1425638e0` creates (the engine fallback path, INFERRED), the target sizes/formats and the pass that consumes
`out` (its caller and the render-graph descriptor were not traced), and the `cbSkyGen`/`cbAtmosphere` constant
writers.

## 4. UNKNOWN (tried)

> **Status 2026-12-27 (job 88):** most of this section is answered in §8-§10; the remaining open points are
> listed in §10.8. The target sizes/mips are in §10.7 (TmpSkyTarget 128×128×6, 1 level; SkyCube/SkyCubeNoClouds
> 128×128×6, 5 levels; GenCubeMap 256×256×6, 8 levels; HDRILightBuffer 320×320), the cbSkyGen writers in §10.5
> and the HDR map source in §10.4/§10.7 (`EnvironmentMapPath`).

- the sky target's width/height/mip count and whether the six faces are an atlas (no `RT_SKY`-style
  string exists; the binder that looks `cSkyTarget` up is now traced, but not the creator that allocates it);
- the LUT and reflection-map formats/sizes (render-graph descriptors);
- `cbSkyGen` writer(s): which function fills the face vectors, `cSkyStrength`, the sample counts and the
  lightning/aurora fields;
- the `.fxo` variant defines of `sky.fx` (thread groups for `csComputeSky` and the convolve pass);
- the HDR environment map source (`cHDREnvMap`): which shipped/session asset it is.

## 5. Viewer status

**WRONG since, 2026-12-29 (read in our code):** the points here are about the old viewer. Today the sky of Anno 117 and the cube
that its surfaces mirror are worked out by `rust/files/src/daylight_117.rs`, `sky_cube_117.rs` and `finished_sky_117.rs`; what still differs: 10.8.

*(2026-12-27: §10 has the MT_SKY manager lifecycle, update triggers and the two reflection paths; see §10.8
for what the game does versus this viewer status.)*

- The viewer's `ShippedSkyCube` path is **Anno 1800 only** (`RT_SKY_CUBEMAP`, 64x64x6, 3 mips) and must
  not be applied to 117.
- 117 today renders through the 1800 sky/atmosphere path (the renderer prints
  `renderer: Anno 117 - Pax Romana declares Deferred117 … APPROXIMATE`). The 117 sky generation above is
  **MISSING**; the reflection-map chain has no viewer counterpart at all.
- The 117 `cSkyRenderTarget`-equivalent is this `cSkyTarget` 2D rgba16f texture — not a cube.

## 6. Next steps

1. Follow the binder one step further: `sub_1425638e0` (the fallback creator) and the registry insertion path for
   `cSkyTarget`/`cSkyTexture` — the target descriptor there gives the 2D sky target's size and mips (the
   `RWTEX_FORMAT` "rgba16f" is the format from the shader).
2. Find the caller of `sub_1425ef030` (the pass that consumes the binding struct) and read the render-graph
   descriptor that sets the target formats.
3. Find the `cbSkyGen` writer by scanning code refs to the `cSkyStrength`/`cSkyFaceX`-style strings (the
   same ASCII-name pattern the bind functions use).
4. Extract the 117 `sky.fx` `.fxo` variant for the compute thread-group defines.
5. Decode the reflection-map target (`CreateReflectionMap`) — that is what the 117 sea reflects.

## 7. Reflected-cloud pass in the installed build (E12, in progress)

Read on 2026-12-26 with `anno_research 117 code`; addresses are installed-exe addresses.

- The pass name is `AddReflectedClouds` (text `0x1455A0AE0`), used in **`0x1425F2EA0`**.
  That function is called only at `0x1425F135C` in **`0x1425F11B0`**.
- `0x1425F11B0` is a small state machine on `dword [rdi]`. Stage 4 (`cmp eax,4` at
  `0x1425F132D`) is the reflected-cloud face loop. It checks bit 18 of `dword [[0x14746F0C8]+0x220]`
  with `bt rax,12h` (`0x1425F133F`); if the bit is **set**, it skips the pass. Otherwise it also
  requires byte `[[0x14746F0C8]+0x3C0] != 0`, then reads the face number from `dword [rsi]` and calls
  `0x1425F2EA0` (`0x1425F135C`). It increments `[rsi]`, compares it with **6** (`0x1425F1363`), and
  loops until all six faces have been handled. So the pass is run once for each cube face, not once
  for a whole cube.
- `0x1425F2EA0` gets its three face-basis vectors from a six-entry table at **`0x145587C30`**, each
  entry 36 (`0x24`) bytes and `r9d` the face index (`lea rcx,[r15+r15*8]`, then `[rdx+rcx*4]` at
  `0x1425F2F7B..0x1425F2FC7`). The six triples, read from the executable, are:

  | Face (0-based) | Vector 1 | Vector 2 | Vector 3 |
  |---:|---|---|---|
  | 0 | (1, 0, 0) | (0, 0, -1) | (0, 1, 0) |
  | 1 | (-1, 0, 0) | (0, 0, 1) | (0, 1, 0) |
  | 2 | (0, 1, 0) | (1, 0, 0) | (0, 0, -1) |
  | 3 | (0, -1, 0) | (1, 0, 0) | (0, 0, 1) |
  | 4 | (0, 0, 1) | (1, 0, 0) | (0, 1, 0) |
  | 5 | (0, 0, -1) | (-1, 0, 0) | (0, 1, 0) |

  They are copied to `+0x260`, `+0x240` and `+0x250` of the pass object. It then writes
  `dword [+0x274] = 0x14` (`0x1425F2FCD`) and copies `dword [+0x2B0]` to `[+0x29C]`.
- The pass follows the named stage `ComputeSky` in the same state machine (stage 2 is
  `ComputeSky`, stage 3 is `ConvolveSpecularCube`/`ComputeAtmosphericLight`/`ConvolveSkyIrradiance`,
  stage 4 is `AddReflectedClouds`, stage 5 is another `ConvolveSpecularCube` + irradiance step).
  That answers **which pass** and **the six face directions**.

Still open for E12: the actual cube target's size and mip levels, and the per-texel ray sampling
counts. The face vectors and pass loop above do not give those. `0x1425F13F0` only resolves the
resource names (`cSkyTarget`, `cSkyTexture`, `cHDREnvMap`, ...); the fallback creator
`0x1425638E0` and the render-target descriptor still have to be read. *(2026-12-27: sizes, mips and
`cbSkyGen` writers are now in §10.5/§10.7; the fallback creator 0x1425638e0 itself was not opened.)*

### Shader reading for E12 (2026-12-26)

Read from the shipped `data/shaders/fx/sky.fx` (49,232 bytes in `shaders.rda`) after
`anno_research 117 files <maindata> sky.fx --out <scratch>`.

- **`csAddReflectedClouds`** (`sky.fx:1283-1401`) has `[numthreads(8,8,1)]` and writes
  **`cSkyTarget[dtID.xy].rgb`**; it is a 2D target, not a cube texture assignment. The CPU
  six-face loop above supplies `cSkyFaceX/Y/Dir` so each invocation fills one face.
- For each texel: `uv = 2 * ((dtID.xy + 0.5) / texDims) - 1`, then `uv.y *= -1`;
  `dir = normalize(cSkyFaceDir + uv.x*cSkyFaceX + uv.y*cSkyFaceY)`. If `dir.y <= 0.01` the shader
  returns without writing. Hence AddReflectedClouds only changes texels whose face ray is above
  the horizon; the other texels keep what the preceding pass left.
- For `dir.y > 0`, the cloud column length is
  `l = min((CLOUD_LAYER_UPPERBOUND - CLOUD_LAYER_LOWERBOUND) / dir.y, 5000)`. The ray starts at
  world position `(100, 1, 100)` (the xz is explicit "does not matter"). The per-texel sample
  count is the literal
  **`15 + floor(pow(1 - dir.y, 4) * 25)`** (lines 1339-1343), so 15 near the zenith through 40
  near the horizon, with the final partial-step division `stepLength = l / numSamples` in that
  loop. Below `dir.y = 0.01` there are zero cloud samples.
- The shader writes the composed colour only when the mean transmittance `avgTrans < 0.95`:
  `composed = avgTrans*cSkyTarget[dtID.xy].rgb + iv.Inscatter`; for `dir.y > 0.05` it raises the
  length to at least `cMinimumSkyLight`. It then overwrites the RGB and leaves alpha as it was.
- `csFilterReflection` (`sky.fx:1117-1157`) uses
  `numSamples = cSkyNumBaseSamples + cSkyNumRoughBasedSamples * cSkyRoughness` GGX/Hammersley
  samples per texel and samples `cSkyTexture` at `lod = 4 + cSkyRoughness * 6`; the numbers in
  `cbSkyGen` that fill the two sample fields, and the cube face size/level count, are not written
  in the shader.

So the **ray-per-texel part for AddReflectedClouds is proven from the shipped shader** (the
formula above). **Still open:** the cube/target dimension and mip count, the `cbSkyGen` sample
fields for the reflection filter, and the render-target views that assemble the six 2D face
results into `cSkyTexture`.

### Checked, and what is missing to build it (2026-12-26)

The state machine at `0x1425F11B0`, its two switches and the shader hold. Two points to add:

- Before the clouds the shader adds the air from the ground up to the layer in one step
  (`SampleAtmosphere(ray, l / 2)`), and after them the planar clouds (`IntegratePlanarClouds`).
- The number of steps is a whole number: the fraction is cut off.

**In the viewer's code since 2026-12-26** (`rust/files/src/clouds_117.rs`, `sky_cube_117.rs`), on the processor while a
light is loaded: the clear sky as a cube of 128 texels, the clouds over it, the even light from 64 x 64 places a side, and
the blurred cube with 5 levels. Level *k* has the roughness *k*/5 (`0x1425f1c88`) and 16 + 64 x roughness rays
(`0x1425f1c27`, `0x1425f1c45`; 1024 + 4096 only with the fourth argument, which the sky pass leaves at 0). Surfaces read
level 7 x roughness (`cPrefilteredSpecCubeSizeLog2`, the rounded log2 of the width, `0x142565ae3` to `0x142565b4c`): from
roughness 4/7 on all read the last one. CLOSE: the middle of the clouds' dome stands where the rays begin, not at the
camera, and beyond an edge of the cube the nearest texel is read. Of 101 light documents 80 have their weather map, 20
name none (the game binds a 1x1 texture named `Weather Map`; see §9.7), 1 names `cloud_generic_overcast_01`, which is not shipped (reported).

These were needed for it, each with the exe code that fills it or the file it comes from:

1. `SampleCloudDensity`, `CloudInscattering`, `CloudShadowMarch` (`functions_clouds.fxh:408-759`):
   `cCloudWeatherTexture`, `cCloudWeatherTextureBlend`, `cCloudBlendFactor`, `cCloudBaseNoise`,
   `cCloudErosionNoise`, `cCloudCurlNoise`, `cCloudTypes`, `cCloudAlbedo`, `cCloudCurlIntensity`,
   `cCloudCurlScroll`, `cCloudNoiseScroll`, and which `SampleCloudDensity` is compiled.
2. `cPlanarClouds` (its quads) and `cPlanarCloudAltitude`; `cMinimumSkyLight`.
3. What byte `[0x14746F0C8]+0x3C0` and bit 18 of `+0x220` stand for, and what they are by default.
4. Size and levels of the two cubes at `+0x18` and `+0x20` of the block at
   `[[0x14746F610]+0x3DC8]+0x3CE0`: where they are created; and the two sample counts of
   `csFilterReflection`.

## 8. E12 points 1-4 answered (2026-12-26, installed exe)

Read with `anno_research 117 code` and the shipped `fx/sky.fx`, `include/functions_clouds.fxh`,
`include/constants_clouds.fxh`. Addresses are installed-exe.

### 1. Cloud sampling in AddReflectedClouds

- **Compile-time bounds (PROVEN):** both `environment.fx` and `sky.fx` are compiled with
  `CLOUD_LAYER_LOWERBOUND = 0xBE = 190` and `CLOUD_LAYER_UPPERBOUND = 0x172 = 370`
  (`0x1425788b3..0x1425788e4` in `0x142578770` for environment.fx; `0x1425eec64..0x1425eec95` in
  `0x1425eec20` for sky.fx; both use `0x14243aa00` to push integer defines). `CLOUD_LAYER_THICKNESS`
  is 180, `CLOUD_LAYERSHAPE_DOME` is set (`constants_clouds.fxh:14-19`). environment.fx also gets
  `FOG_MIP_DOWNSCALE = 4`, `SNOW_CELL_SIZE`, `SNOW_CELL_EXTENDS`, `RAIN_CELL_SIZE`,
  `RAIN_CELL_EXTENDS`, a float define `2550` (`0x14632460c`), and `VOLUME_SAMPLE_SHADOWMAP` when
  `settings+0x188 != 0`.
- **Which overload is compiled/used:** `csAddReflectedClouds` (`sky.fx:1350-1355`) calls the 4-arg
  `SampleCloudDensity(worldPosition, lod, sampleHeight, detailed=false)` (`functions_clouds.fxh:408`).
  That blends the two weather maps: `SampleWeathermap(cCloudWeatherTexture, worldPosition, 0)` and,
  when `cCloudBlendFactor` is in `(0,1)`, `cCloudWeatherTextureBlend` at lod 3; densities are
  blended in log space with `RemapClamp(cCloudBlendFactor, 0.2,0.0,2,lod)` /
  `RemapClamp(cCloudBlendFactor, 0.8,1.0,2,lod)`. It then calls the 5-arg
  `SampleCloudDensity(weatherSample, worldPosition, lod, sampleHeight, detailed)` (`:437`):
  `cloudCoverage = weather.x`, `cloudTypeId = uint(min(weather.y, 0.999) * 6)`, `rain = weather.z`;
  returns 0 if `sampleHeight` outside `[0,1]` or coverage `< 0.0001`; scroll offsets come from
  `cCloudNoiseScroll`/`cCloudCurlScroll` (zero in this pass: `GetCloudScrollFactor()` returns 0 at
  `sky.fx:57`); curl noise needs `detailed && lod < 3` (not used here because `detailed=false`);
  samples `cCloudBaseNoise` (Texture3D), `cCloudTypes` (2D at `(sampleHeight, (type+0.5)/6)`),
  `cCloudErosionNoise` (Texture3D); params from the 6-row `GetCloudParams` table (`:78-98`); four
  `Remap` steps; `detailed=false` returns `saturate(density)` (no fine noise / DensityFactor).
  Weather UV: `(worldPosition.xz / cWeathermapScale) + 0.25`, y flipped (`:101-108`).
- **`CloudInscattering` (`:674-728`):** `directLight = PI * CLOUD_SKY_LIGHT`; `transmittanceToSun =
  exp(-extinctionToSun)`; three octaves `pow(transmittance, 1.0/0.75/0.40)` with weights
  0.5/0.5/0.06 normalised, `phaseFn *= 2`, clamped to `>= INVPI * lerp(0.02, 0.2, density)`; adds
  `0.25 * clearSkyAmbient * heightFactor`, `heightFactor = saturate(Remap(sampleHeight, 0, 0.6,
  0.2, 1))`; result `cCloudAlbedo * inscatter`.
- **`CloudShadowMarch` (`:759-846`):** called with `ignoreSSC = true` (`sky.fx:1355`), so the
  self-shadow-cache branch (`SSC_ENABLE`, `cSelfShadowCacheRO`) is skipped. It marches to the light
  (`-cLgtDirection`) with 6 taps: `0.1@0.1`, `0.9@1.0`, `4@5.0(lod+2)`, `5@10(lod+2)`,
  `15@20(lod+2)`, `20@30(lod+2)` (first three drop out with `CLOUD_DISABLE_DETAIL`). Each tap calls
  the 3-arg `SampleCloudDensity(worldPosition, lod)` (`:578`), i.e. `ComputeCloudSampleHeight`
  (dome) + 4-arg with `detailed = true`. So both overloads run in this pass: `detailed=false` for
  the main march, `detailed=true` for the shadow march. `CloudShadowMarchLongRange` (10 samples,
  lod 1) and the SSC path are used by other passes, not here.
- **cbClouds fields (`constants_clouds.fxh:38-55`):** `cRegionalWeatherMapParameters[4]`,
  `cNumRegionalWeatherMaps`, `cCloudCurlScroll`, `cCloudCurlIntensity`, `cCloudNoiseScroll`,
  `cFrustumPos`, `cWeatherScroll`, `cCloudDomeRadius`, `cCloudShadowIntensityDay/Ngt`,
  `cCloudBlendFactor`, `cCloudAlbedo`, `cPlanarCloudAltitude`; textures `cCloudBaseNoise`,
  `cCloudErosionNoise`, `cCloudCurlNoise`, `cCloudTypes`, `cCloudWeatherTexture(+Blend/Regional01-04/
  Mask01-04)`, `cSelfShadowCacheRO`, `cPlanarClouds`. **Exe binders (PROVEN):** `0x142573da0`
  (environment effect binder, names `cbClouds` `0x14559b0d8`, `cCloudBaseNoise`, `cCloudCurlNoise`,
  `cCloudErosionNoise`, `cCloudTypes`, `cCloudWeatherTexture*`, `cPlanarClouds`, `cSelfShadowCache*`;
  binds `cbClouds` at `0x1425741ad..0x1425741fa` from candidates `[env+0xc8]`, `[?+0x98]`,
  `[?+0xb0]`); `0x1424ff9b0` (environment update compute pass) resolves the same names.
  **ANSWERED in §9 (2026-12-26):** `0x142572480` writes the 0x90-byte `cbClouds` block at
  renderer `+0x4C0` and uploads it to the effect resource cached at renderer `+0x418`; the
  config sources are the environment sample struct embedded at `[[0x14746F610]+0x3DC8]+0x98`
  (the struct parsed by `0x1422f5d20`: `CloudAlbedo` env`+0x264`, `PlanarCloudAltitude` env`+0x270`,
  `CloudShadowIntensity` env`+0xA48`, `...Ngt` env`+0xA4C`, `WeatherMap` string env`+0x844`,
  `PlanarCloudsDir` string env`+0x944`). Note also that the shipped `sky.fx` sets at its top
  `CLOUD_CURL_DISABLE`, `CLOUD_DISABLE_DETAIL` and `CLOUD_SKY_LIGHT cLightBuffer[0].LgtDiffuse`
  (lines 1-3), which changes the cloud sampling path against the generic shader source.

### 2. cPlanarClouds, cPlanarCloudAltitude, cMinimumSkyLight

- **`cPlanarClouds` (PROVEN shader layout, `sky.fx:1210-1276`):** `ByteAddressBuffer`.
  `offsBufhdr = 0`: `uint nSets` at 0, `uint dataOffsets[2]` at +4 and +8.
  `offsSethdr = sizeof(PlanarCloudQuad) = 16`; per set (step 16): `uint tiled` (+0), scroll (+4,
  ignored for reflections), `float opacity` (+8), `uint nQuads` (+12). Quads are 16-byte
  `PlanarCloudQuad { uint PositionXZPacked; uint WidthHeightPacked; float Rotation; uint TexID; }`:
  x/z and width/height are two float16 packed in each uint; `Rotation` radians; `TexID` indexes a
  bindless texture sampled at lod 3; `cloudValue = opacity * tex.r`; if the rotated UV is in
  `[0,1]^2`, it integrates with `PLANAR_CLOUDS_STEP_LENGTH = 0.25`, `CloudInscattering(..., 0.0)`
  and the planar lighting HG phase 0.975/0.9. Bound by `0x1425f13f0` (sky binder, struct `+0x28`)
  and `0x1424ff9b0` / `0x142573da0`. **Resource side (PROVEN, 2026-12-26):** the binder
  `0x142573da0` caches the `cPlanarClouds` resource at renderer `+0x4B8` (`[rbx+0x498]` with
  `this = renderer+0x20`); the cloud pass `0x142572480` binds the resource held by the weather
  view object at `r15+0x140` (`[[0x1472E7260]+0x20]+0x90`, `0x142572659..0x142572670`).
  `cbPlanarCloudRootConstant` (`0x14558c708`) and `cQuadRayIDs` (`0x14558c5a0`) are resolved in
  `0x1424ff9b0`; shipped planar cloud textures are
  `data/base/graphics/library/ambient/planar_clouds/{roman_01,roman_02,egypt_01,cloud_t3_default_render}/quad*.dds`
  with no config file in that folder. The env path string is a wide string at env`+0x944`
  (`PlanarCloudsDir`). **ANSWERED in §9.6 (2026-12-26):** the resource is built by `0x142504a70`
  (`0x142505060` reads `{}/positions.txt`, `0x142504330` loads `{}/{}` textures, `0x142504870`
  uploads `CloudPlaneData`); no shipped archive has `positions.txt`, so the shipped quad count is 0.
- **`cPlanarCloudAltitude` (PROVEN):** `cbClouds` field; used as
  `planarAltitude = CLOUD_LAYER_UPPERBOUND + cPlanarCloudAltitude` (`sky.fx:1379`), i.e. added to
  370. Its config source is the key `PlanarCloudAltitude` read into env struct `+0x270`
  (`0x1422f68c5..0x1422f68e9`), same key name as the config text `0x145568b30`.
- **`cMinimumSkyLight` (PROVEN):** `cbSkyGen` field +0x5c (`sky.fx:47`), stored in the sky object's
  cbSkyGen block at `+0x29c`; the value is copied there from sky object `+0x2b0` by both pass
  dispatchers (`0x1425f2d0b mov ecx,[rdi+2B0h]; mov [rdi+29Ch],ecx` in `ComputeSky`; and
  `0x1425f2fcd..` in `AddReflectedClouds`; `0x1425f1a90` copies the same block). Source: the
  shipped config key **`MinimumSkyLight`**, parsed by `0x14af39210` (jmp from vtable thunk
  `0x1425f2460`) via `0x14042e8e0` into struct `+0x2b0`; its neighbours there are `StarStrength`
  (`+0x2a0`) and `AuroraChance` (`+0x2d0`). Use: `sky.fx:1393-1396` — when `dir.y > 0.05`, if
  `length(composed) < cMinimumSkyLight`, `composed *= cMinimumSkyLight / length(composed)`; also
  `sky.fx:919-921` (`iv.Inscatter *= cMinimumSkyLight / l`).

### 3. Byte `[0x14746F0C8]+0x3C0` and bit 18 of `+0x220`

- **`+0x3C0` = main-view flag (PROVEN):** set by `CRenderEngine::BeginFrame` and cleared at the end
  of every render frame (`data-loading-speed.md` line 279; clear at `0x1422b9790`
  `mov byte ptr [rdi+3C0h],0`; constructor `0x1422ac238` writes dword `0x100` at `+0x3C0`, so byte
  `+0x3c0 = 0` (not main view) and byte `+0x3c1 = 1` (first pass) at start). Default in a normal
  frame: 1 during the main view. Other views (portraits) run with 0.
- **`+0x220` is a 64-bit pending render-event/feature mask (PROVEN for structure; bit 18 answered in §9.5):**
  cleared in the context constructor (`0x1422ac25e mov qword ptr [rcx+220h],rbp` with rbp=0);
  `0x1422b7460` sets bit 17 (`or qword ptr [rcx+220h],20000h` at `0x1422b748a`) at BeginFrame and
  clears it at the end (`and qword ptr [r13+220h],0FFFFFFFFFFFDFFFFh` at `0x1422b7c9f`). Game code
  posts other bits through `0x1422cf3a0(rcx, edx, r8=mask)`, which does
  `or qword ptr [[0x14746F0C8]+220h], r8` at `0x1422cf46c` (callers: `0x142e1e130` bit 51,
  `0x143159c40` bit 16, `0x143c7c040` bit 35). Bit 18 (`0x40000`) is **not** set by any of those
  callers or by BeginFrame; its setter was not found in the writer scan, so what turns it on (the
  sky pass skips AddReflectedClouds when it is set, `0x1425f133f bt rax,12h; jb`) is **UNKNOWN**;
  by default it is 0 (cleared at construction), so the reflected-cloud pass runs on the main view
  unless that bit was set.

### 4. Two cubes, their creation, size and levels; csFilterReflection sample counts

- **Block:** the 0x3d88-byte object at `[0x14746F610]+0x3DC8` (its destructor `0x142474660` releases
  the five resources at `+0x3CE0/CE8/CF0/CF8/D00` through device slot `0x118`, `0x1424746f0`).
  The sky block starts at **`+0x3CE0`**: `+0x00` transmittance LUT, `+0x08` multiscatter LUT,
  `+0x10` `AtmosphericLightBuffer`, `+0x18` `SkyCube`, `+0x20` `SkyCubeNoClouds` (PROVEN: creation
  order in `0x142475e50` stores into `[rsi]`, `[rsi+8]`, `[rsi+0x10]`, `[rsi+0x18]`, `[rsi+0x20]`,
  and `0x1425f11b0` uses `+0x18`/`+0x20` as the cubes).
- **Created in `0x142475e50`** (called at `0x142474aca` from `0x142474a60`, only when `[rdi+0x98] != 0`
  and `[rdi+0x3CE0+0x10] == 0`). Descriptors (PROVEN constants in the code):
  - transmittance LUT (`+0x00`): 0x00400100 -> 256 x 64 (`mov dword [rsp+50h],400100h` at
    `0x142475eac`), format bytes `0B 1C`; multiscatter LUT (`+0x08`): 0x00200020 -> 32 x 32
    (`0x142476051`), format `0F 1C`; `AtmosphericLightBuffer` (`+0x10`): 0x140 x 0x140 = 320 x 320
    (`0x1424761bb`), created via `[0x1472E71F8]` at `0x14247624d`.
  - **`SkyCube` (`+0x18`) and `SkyCubeNoClouds` (`+0x20`) are both 128 x 128 x 6 faces with 5 mip
    levels** (corrected 2026-12-26: the levels are byte `+0xF`, from `mov dword ptr [rsp+3Ch],5000B1Ch` at
    `0x14247632c`; `TmpSkyTarget`, pass `+0x98`, is made at `0x1425eee4e` with `1000B1Ch`: same size, 1 level).
    Descriptor `0x00800080` (width 128, height 128), word `+6 = 6` (faces), bytes `+0xC/+0xD = 1C 0B`; first at
    `0x142476314` (name UTF-16 `SkyCube` at `0x145588da8`), second copied from `[rsp+50h]` at
    `0x1424764c2` (name `SkyCubeNoClouds` at `0x145588dc8`). Names/locations: `SkyCube` =
    `[block+0x18]`, `SkyCubeNoClouds` = `[block+0x20]`.
- **Who uses which (PROVEN, `0x1425f11b0`):** `ComputeSky` (`0x1425f2c30`) renders 6 faces into
  `[block+0x20]` (`SkyCubeNoClouds`); `ConvolveSpecularCube` stage 3 reads `[block+0x20]` into
  `[pass+0x98]`; `AddReflectedClouds` (`0x1425f2ea0`) renders 6 faces into `[block+0x18]`
  (`SkyCube`, the target whose `cSkyTarget` it reads and composes over); stage 5 convolves
  `[block+0x18]` and `ConvolveSkyIrradiance` writes `[block+0x10]`. (Which code copies
  `SkyCubeNoClouds` into `SkyCube` before stage 4, if the shader's `avgTrans * cSkyTarget` is to see
  the cloudless sky, is **OPEN**; the sky pass shows only these bindings.) *(2026-12-27: settled in
  §10.5 - stage 5 runs 0x1425f1a90 again from the same working cube TmpSkyTarget `manager+0x98`, which
  still holds the cloudless sky during stage 4; no SkyCubeNoClouds -> SkyCube copy exists.)*
- **Driver and state machine (PROVEN, 2026-12-26):** `0x1425f0c90` (effect-bind callback, table
  `0x1455965f0`) checks the dirty bytes `[block+0x3D08]`/`[block+0x3CDD]` and calls
  `0x1425f1050(pass, state*, face*, single_step)`, which runs `0x1425f11b0` either to completion
  (`r9b = 0`) or one state (`r9b = 1`), then transitions `block+0x3CF0/+0x3CF8/+0x3D00` to state
  `0x14` through RHI slots `0x1A0`/`0x1A8`; `0x1425f1050` also marks the three resources in use
  (`or dword [res+0x48],1`). Stage 4 runs `AddReflectedClouds` only when ctx bit 18 is clear and
  `[0x14746F0C8]+0x3C0 != 0`; `0x1425f2ea0` transitions `SkyCube` (`r8`) to state `5`, binds the
  face view and dispatches `0x1423157d0`. No copy `SkyCubeNoClouds -> SkyCube` exists in the whole
  chain (`0x1425f0c90`, `0x1425f1050`, `0x1425f11b0`, `0x1425f2c30`, `0x1425f2ea0`,
  `0x1425f1a90`, `0x1425f2070`, `0x1425f17e0`); the only writes to `block+0x3CF8` found are the
  creation `0x142476448` and the destructor `0x1424747da`. How `cSkyTarget` holds cloudless sky in
  stage 4 therefore stays OPEN.
- **`csFilterReflection` sample counts (PROVEN):** `cbSkyGen.cSkyNumBaseSamples` and
  `cSkyNumRoughBasedSamples` are written in `0x1425f1a90` (`ConvolveSpecularCube`) at
  `0x1425f1cfd`/`0x1425f1d04` into block `+0x274`/`+0x278` (`cbSkyGen` base `+0x240`). The 4th
  argument `r9b` (spilled at `[rsp+0xD8]`; `0x1425f1c2d`) selects: **normal = 16 (0x10) and 64
  (0x40)**; **high quality (`r9b = 1`) = 1024 (0x400) and 4096 (0x1000)**. The sky-generation chain
  `0x1425f11b0` calls it with `r9 = 0` (`0x1425f12c4`, `0x1425f1397`) -> 16 / 64; `CreateReflectionMap`
  (`0x1425f17e0`, called from `0x1425f0c90` at `0x1425f0e18`) calls it with `r9b = 1`
  (`0x1425f1a56..0x1425f1a62`) -> 1024 / 4096. In `csFilterReflection` this gives
  `numSamples = cSkyNumBaseSamples + cSkyNumRoughBasedSamples * cSkyRoughness` = 16 + 64r in the sky
  chain and 1024 + 4096r in the reflection map; `cSkyRoughness = mip / 6.0` is set at
  `0x1425f1c95` (`[r8+0x1c]`, `r8 = block+0x240`, mip loop `ebx` 1..mipCount of the source cube
  read from `[src+0x9F]` at `0x1425f1b01`).

### 5. Read again before building (2026-12-26): two things were still missing

The shader in points 1, 2 and 4 agrees with the shipped `sky.fx:1284-1401`. The clouds could not be drawn then, because
the viewer would have had to make up:

1. ~~**The values of `cbClouds` in a frame**~~ **ANSWERED in §9 (2026-12-26):** the writer is
   `0x142572480`; by the shader's packing rules `cCloudDomeRadius` is at +0x70,
   `cCloudBlendFactor` at +0x7c, `cCloudAlbedo` at +0x80 and `cPlanarCloudAltitude` at +0x8c.
2. **ANSWERED (renderer chat, 2026-12-26, installed exe):** `0x142504a70` makes the buffer: folder
   `data/base/graphics/library/ambient/planar_clouds/{}` (`0x14558c500`, used at `0x142504df8`), then `0x142505060` reads the
   quads from `{}/positions.txt` (`0x14558c578`), `0x142504330` the pictures (`{}/{}`), and the buffer `CloudPlaneData`
   gets 16 x (3 + quads of both sets) bytes (`0x142504ed7..0x142504ef5`). Before it reads, `0x142505060` sets the count to
   0 (`0x1425050f0`), and without the folder or the file it leaves at once (`0x14250510f`, `0x14250518c`). No archive of the
   game has a `positions.txt` (`files` over maindata: 0) and none lies loose in `data` or `mods`: **no flat clouds are drawn
   in the shipped game** (INFERRED from the empty list; not seen running). The reflected clouds are the volume clouds of
   `WeatherMap` alone. Before: the function that fills the buffer from the files of `PlanarCloudsDir`
   is still **OPEN**; the resource binding is `r15+0x140` (see §8 point 2).

Searched without a result: code in 0x142000000-0x142f00000 and 0x14a000000-0x14b200000 that touches +0x264 and +0x270
within 0x80 bytes. `0x14260e190` with `0x1423047c0` is a camera and a grid that follows it, not the clouds;
`0x1425ac9f0` and `0x1425bafe0` only multiply by fields with the same offsets. Not looked at closer: `0x1425c02c0`, which
writes four numbers to +0x264..+0x270 of one object (`0x1425c0bf2`).

**Two more points answered (renderer chat, 2026-12-26, installed exe):**

- How stage 4 gets the cloudless sky: `ComputeSky` draws into one working cube at pass `+0x98` (`0x1425f2d92`), stage 3 blurs
  it into `SkyCubeNoClouds`, and `AddReflectedClouds` binds and measures the same `+0x98` (`0x1425f3011`, `0x1425f3069`):
  it still holds the cloudless sky. Stage 5 blurs it into `SkyCube` and takes the even light of the sky from it with
  `cSkyConvolveClearSky` = 0 (`0x1425f13bb`), so **the clouds also change the diffuse light of the sky**. Stage 3 did the same
  with 1 (`0x1425f12fc`): that is `AmbientRadianceClearSH`, which only lights the clouds themselves.
- `cWeathermapScale` (cbPerFrame `+0x284`) = `+0x164` of the cloud renderer (`0x142565748`), 1250 by its constructor
  (`0x142570dd7`); `cCloudLayerHeight` (`+0x288`) = 208 (`0x142565755`).

## 9. cbClouds writer and the atmosphere object (2026-12-26, installed exe)

All addresses installed-exe (`anno_research 117 code/refs/readers/writers/field`). This answers
§5 point 1 and connects the `cbClouds` fields to their sources.

### 9.1 Two effects on the renderer, one binder

- `renderer = [0x1472E72E8]`, the 0x7E0-byte object built by `0x142570cd0` (called at
  `0x1422b5cf8`). Its `+0x20` subobject (vtable `0x145598bb8`) is the observer the shader manager
  calls for global effect resources: slot 1 `0x142573c90` (reset cache), slot 2 `0x142573da0`
  (bind), slot 0 destructor thunk.
- `renderer+0x288` and `renderer+0x290` are `CEffectFile*`. `0x142578770` builds environment.fx
  with the defines `SNOW_CELL_SIZE 10`, `SNOW_CELL_EXTENDS 30`, `RAIN_CELL_SIZE 8`,
  `RAIN_CELL_EXTENDS 30`, `FOG_MIP_DOWNSCALE 4`, `CLOUD_LAYER_LOWERBOUND 190`,
  `CLOUD_LAYER_UPPERBOUND 370` (`0x1425787f6..0x1425788e4`) and calls
  `CShaderManager::LoadEffectFile` (`0x1425deb40`, manager `[0x14746F5E8]`) with out
  `&renderer+0x288` and listener `renderer+0x20` (`0x14257893f..0x142578994`). In
  `0x142571620` the branch `0x1425719ea..0x142571a76` loads a second effect into
  `renderer+0x290` through the same `LoadEffectFile` with the include override string
  `data/shaders/include/constants_clouds.fxh` (`0x14559b520`) and `renderer+0x20` as listener.
- `0x142573da0` compares its `rdx` effect pointer with `[this+0x268]` (= renderer+0x288) for the
  first branch (`cbEnvironmentUpdate`, environment textures) and `[this+0x270]` (= renderer+0x290)
  for the second branch at `0x1425741a0` (`cbClouds`, cloud textures). In the second branch it
  looks up `"cbClouds"` (`0x14559b0d8`) in the effect's resource lists (`[effect+0xc8]`, then
  `+0x98`, `+0xb0`) at `0x1425741ad..0x1425741fd` and caches the result at renderer `+0x418`
  (`[this+0x3F8]`). The other cached cloud slots after the same shift by 0x20:
  `+0x450..+0x468` weather regional 01..04, `+0x470..+0x488` mask regional 01..04,
  `+0x490` self-shadow cache, `+0x4A0` transmittance, `+0x4A8` shadow weather, `+0x498`
  wetness, `+0x4B0` precipitation, `+0x4B8` `cPlanarClouds`.

### 9.2 Upload path of cbClouds (PROVEN)

- `0x142572480` (renderer vtable slot 14, table `0x145598b38`) is the cloud pass. It binds the
  cloud textures from the weather view object `r15 = [[0x1472E7260]+0x20]+0x90` (`r15+0x160`,
  `+0x150`, `+0x158`, `+0x140` for `cPlanarClouds`, `+0x1B0...`), then writes the 0x90-byte
  cbClouds image into renderer `+0x4C0` (`0x1425728dc..0x142572a2e`).
- At `0x142572a1f` it loads `rdi = [renderer+0x418]` (the cached `cbClouds` resource), tests
  `byte [rdi+0x141] & 1` (`0x142572a36`), and uploads through the resource's vtable:
  `[rdi]->[0x48](rdi, renderer+0x4C0, 0x90)` (bool; `0x142572a83..0x142572a99`),
  `[rdi]->[0x30](rdi, 0x90)` -> pointer (`0x142572aa4..0x142572ab2`), copies 5 ymm + xmm
  (0x90 bytes) to both the slot pointer `[rdi + idx*8 + 0x48]` (`idx = dword [cmd+8]`, `cmd =
  [[gs:58]+0x180]+0x10`) and that pointer (`0x142572abe..0x142572b2a`), then `[0x38]` and
  `[0x50]` (`0x142572b32..0x142572b44`).
  The 0x90 bytes match `constants_clouds.fxh` exactly (§8 point 1).

### 9.3 Field map (PROVEN)

| cbClouds field | off | source (address) |
| --- | --- | --- |
| `cRegionalWeatherMapParameters[4]` | +0x00 | 16-byte rects `r15+0x1D0+16*i` of valid regional maps (9.4) |
| `cNumRegionalWeatherMaps` | +0x40 | valid count written at renderer+0x500 (`0x14257271e`, `0x1425727fc`) |
| `cCloudCurlScroll.xy / .z` | +0x44/+0x48/+0x4C | renderer +0x144/+0x148 (vmovsd at `0x14257292c`, load `0x14257290c`) / +0x14C (`0x142572934`, load `0x142572926`) |
| `cCloudCurlIntensity` | +0x50 | renderer +0x16C (`0x142572920`, load `0x14257291a`; ctor 7.0 = `0x40E00000`) |
| `cCloudNoiseScroll.xy / .z` | +0x54/+0x58/+0x5C | renderer +0x138/+0x13C (vmovsd at `0x142572904`, load `0x1425728e2`) / +0x140 (`0x142572914`, load `0x1425728fe`) |
| `cFrustumPos.x/y` | +0x60/+0x64 | renderer +0xE8 (`0x142572950`, load `0x142572942`) / +0xF0 (`0x142572948`, load `0x14257293a`) |
| `cWeatherScroll.x/y` | +0x68/+0x6C | renderer +0x130 (`0x14257296c`, load `0x142572956`) / +0x134 (`0x142572964`, load `0x14257295c`) |
| `cCloudDomeRadius` | +0x70 | renderer +0x178 (`0x1425728f8`, load `0x1425728dc`; ctor 200000.0 = `0x48435000`) |
| `cCloudShadowIntensityDay` | +0x74 | atmosphere obj V +0xAE0 = env+0xA48 (`0x142572978`, load `0x142572972`) |
| `cCloudShadowIntensityNgt` | +0x78 | V +0xAE4 = env+0xA4C (`0x142572984`, load `0x14257297e`) |
| `cCloudBlendFactor` | +0x7C | computed, stored at `0x142572a2e` (`0x1425729b2..`), formula below |
| `cCloudAlbedo.xyz` | +0x80/+0x84/+0x88 | V +0x2FC/+0x300/+0x304 = env+0x264/+0x268/+0x26C (vmovsd at `0x142572992` from +0x2FC for .xy, dword `0x1425729a0` from +0x304 for .z) |
| `cPlanarCloudAltitude` | +0x8C | V +0x308 = env+0x270 (`0x1425729ac`, load `0x1425729a6`) |

- **Atmosphere object V (PROVEN):** `V = [[0x14746F610]+0x3DC8]` is the current view object,
  selected in `0x1422cb396`/`0x142561c37` (fallback `[0x14746F610]+0x40`), size 0x3D88 (deleter
  `0x1425d6b20`), destructor `0x1424746f0`; the sky block (`+0x3CE0`) is inside it. `V+0x40` is
  its clock. The environment sample struct is embedded at `V+0x98`, size 0xAA0 (copied to stack
  at `0x142474a7e..0x142474a90`); `0x142474a60` calls the evaluator `0x142518d90` with
  `rcx = V+0x50`, which calls the sample combine helpers `0x1422f4ec0` and `0x1422f5480`
  at `0x142518ff9..0x142519739`. The sample type is the
  one parsed by `0x1422f5d20`: `CloudAlbedo` env+0x264 (`0x1422f689c..0x1422f68c0`),
  `PlanarCloudAltitude` env+0x270 (`0x1422f68c5..0x1422f68e9`), `CloudShadowIntensity` env+0xA48
  (`0x1422f65e3..0x1422f6607`), `CloudShadowIntensityNgt` env+0xA4C (`0x1422f660c..0x1422f6630`),
  `WeatherMap` wide string env+0x844 (`0x1422f6b4d`), `PlanarCloudsDir` wide string env+0x944
  (`0x1422f6bba`, `0x1422f6c07`).
- **Renderer working fields (PROVEN):** ctor `0x142570cd0` sets +0x164 = 1250.0 (`0x449C4000`
  at `0x142570dd7`), +0x16C = 7.0, +0x170 = 0.75, +0x174 = 0.1, +0x178 = 200000.0
  (`0x142570d46..0x142570d64`).
  `0x142573450` (called at `0x142571f6c`) sets the wind-driven rates renderer+0x54/+0x58/+0x5C
  and +0x128/+0x12C. Update `0x142571f40` accumulates the scrolls with dt = V+0x40 - renderer+0x168
  (`0x142572265..0x142572410`): +0x130/+0x134 wrap mod 1250.0 (fmodf/divide, `0x1425722c7..0x142572339`),
  +0x138/+0x13C/+0x140 and +0x144/+0x148/+0x14C add dt * rates (0.1 at +0x174, 0.75 at +0x170,
  wind at renderer+0x54/+0x58, +0x128/+0x12C); `0x142577bc0` stores the camera/frustum position
  in renderer+0xE8..+0xFC from the argument struct (`rcx+8`, `rcx+0x10`) and writes the deltas
  to +0xF4/+0xF8/+0xFC; cbClouds takes +0xE8 (x) and +0xF0 (z).

### 9.4 Regional weather maps and blend factor (PROVEN)

- **Regional maps** (`0x1425726aa..0x142572811`, loop `i = 0..3`, `r15+0x190+8i` and `r15+0x1B0+8i`
  are texture objects): an entry is valid only if both texture pointers are non-null and both
  bytes `[tex+0xAC]` are non-zero. For a valid entry it copies the 16 bytes at
  `r15+0x1D0+16*i` to renderer `+0x4C0+16*count` (`0x142572792..0x142572799`, `cRegionalWeatherMapParameters[count]`),
  binds the two textures into renderer+0x450+8i and +0x470+8i, increments count
  (`[renderer+0x500]`, `0x1425727fc`). `cNumRegionalWeatherMaps = count`.
- **`cCloudBlendFactor`** (`0x1425729b2..0x142572a2e`, r15 = weather view object):
  - if `[r15+0x168] != 0` or `[r15+0x158] == 0`: 0;
  - else with `r8 = [r15+0x230]`, `rdx = [r15+0x238]`: if `rdx - r8 <= 0` then 1.0; else
    `clamp(((float)([V+0x2C] - r8)) / (float)(rdx - r8), 0, 1)`.

### 9.5 Bit 18 of `[0x14746F0C8]+0x220` (PROVEN writer, 2026-12-26)

- **Setter:** `0x1424287a0` (`GENERATE_IMPOSTOR_ATLASES`, label `0x145584b70`) executes
  `mov rax,[0x14746F0C8]; mov ecx,80040000h; or qword ptr [rax+220h],rcx` at
  `0x142428838..0x142428844`: it sets **bit 18 (`0x40000`) together with bit 31 (`0x80000000`)**.
  Before that it checks the impostor targets `RT_IMPOSTOR_DEPTH` (`0x14242880b`), `IMPOSTOR_ATLAS0/1`
  (`0x14242881b`), `ImpostorBakerScene` (`0x14242882b`), runs the bake and calls the render interface
  `BeginFrame` (`0x142428aba`) and `EndFrame` (`0x142428ad8`) for the nested frame.
- **Caller:** command handler `0x1422e5950`, invoked by the render-command replay `0x1422c0ae0` at
  `0x1422c516c` with the command item index in `edx` and the item pointer in `r8` (handler checks
  the entry's flags byte and `[item+0x44]` bit 9 at `0x1422e5981..0x1422e59a9`, then calls
  `0x1424287a0` at `0x1422e59e0`). `0x1424287a0` has no other caller.
- **Meaning for the sky pass:** while the impostor atlases are baked (nested frame) ctx bit 18 is
  set, so stage 4 of `0x1425f11b0` (`0x1425f133f bt rax,12h; jb`) skips `AddReflectedClouds`;
  outside that bake the bit is 0 (ctor clears `+0x220`, `0x1422ac25e`), so the reflected-cloud
  pass runs in the main view.
- **Clearing:** the unset counterpart of `0x1422cf3a0` is the thunk `0x1422cf4a0` -> `0x14a2220e0`
  (`and` of a mask into the same `+0x220`); callers pass other bits (`0x8000000000000`,
  `0x800000000`, `0x10000`). The command replay also has mask-set and mask-clear cases
  (`0x1422c0f5e` or with a qword from a command item, `0x1422c0fa1` and with `not item`); the
  exact clear of `0x80040000` was not located (UNKNOWN); the ctor default is 0.

### 9.6 Planar clouds: builder, `positions.txt`, textures, upload and fade (PROVEN, 2026-12-26) **[Job 199, confirmed 2026-12-29: weather loader 0x142504a70/fade 0x142506be0 do not read/write LUT fields (cloud/weather map textures/opacity only); see "Job 199".]**

All addresses installed-exe. Object P is the weather view object
`[[0x1472E7260]+0x20]+0x90` (renderer cloud pass r15). Its planar fields:
`P+0x40` = current set Q1 (`+0x00` vector of texture pointers, `+0x18` vector of 32-byte
texture names, `+0x30` vector of 16-byte quads, `+0x48` folder wide string, `+0x68` `uint nQuads`,
`+0x6C` `float opacity`, `+0x70` byte tiled, `+0x71` byte scroll; size 0x78);
`P+0xB8` = same layout old set Q2 (quads at `+0xE8`, path `+0x100`, `nQuads` at `+0x120`,
`opacity` at `+0x124`, saved tiled/scroll at `+0x128/+0x129`); `P+0x130/+0x138` = start/end
environment time of the fade (`[V+0x2C]` from `[[0x14746F610]+0x3DC8]`); `P+0x140` = the
`cPlanarClouds` resource.

- **Which command calls the loader.** Replay `0x1422c0ae0` has a 0x184-entry jump table at
  `0x1422c9218`; command id `0x11b` (case `0x1422c73d2`, call at `0x1422c741a`) calls thunk
  `0x1422ec670` -> `0x14a38c9d0`: it copies the 0xAA0-byte environment sample to view+0xB38 and,
  when its flag is 1, sends `WeatherMap` (env`+0x844`) and `PlanarCloudsDir` (env`+0x944`) with
  duration 0 to P. Command id `0x11c` (case `0x1422c7426`, call at `0x1422c74b4`) calls
  `0x1422ec810`: it validates the replay entry (byte `[ctx+0x1D8+index]` bit 5 clear and low 5
  bits = 0xA), calls `0x142518b60`, skips when `[0x14746F0C8]+0x3BC == 2`, applies `WeatherMap`
  (`0x142504110` when its flag is set, else `0x142503ef0`), builds a wide string from
  `PlanarCloudsDir` (`0x140391720`), and calls `0x142504a70(P, WeatherMap view, PlanarCloudsDir,
  duration)`. `0x1422ec810` also has callers `0x1422d9952` in `0x1422d97d0` (called by
  `0x142dcaa50`) and `0x1422ec670` is also called by `0x14a2c069a` in `0x14a2c0580`.
- **Loader `0x142504a70(P, rdx=WeatherMap view, r8=PlanarCloudsDir&, r9d=duration)`.** If the
  `PlanarCloudsDir` wide string is empty it converts the `WeatherMap` view and stores that into
  r8 (`0x142504ad7..0x142504b04`). It sets `P+0x130 = [V+0x2C]`, `P+0x138 = P+0x130 + r9d`.
  It releases Q2's textures (`0x142504800(P+0xB8)`), copies Q1 -> Q2 (`0x1403f3790`/`0x14038de70`/
  `0x14038fed0`, fields `0x142504c5d..0x142504c89`), resets Q1 via move from an empty record
  (`0x142503510`), and formats `data/base/graphics/library/ambient/planar_clouds/{}`
  (`0x14558c500`) into Q1+0x48 (`0x142504df5..0x142504e45`).
- **`positions.txt` parser `0x142505060(P, Q1)`.** If Q1+0x48 is empty it returns; it builds
  `{}/positions.txt` (`0x14558c578`), sets Q1+0x68 (`nQuads`) to 0 (`0x1425050f0`), checks the
  folder (`0x142505108` -> `0x1403da660`), opens the file (`0x1403dcc60`, whose failure text is
  `Failed to open file %ls`, call at `0x142505185`) and returns on failure. First line header:
  accepted when char0 is `y`/`n` and either char1 is `y` or char0 is `n` (otherwise warn at
  `0x1403882b0`/`0x1403882f0` and abort); sets `P+0xB0 = (char0=='y')` (tiled) and
  `P+0xB1 = (char1=='y')` (scroll) (`0x1425052d9..0x14250530e`). Each further non-empty line is
  comma-separated **6 fields**: `x, z, width, height, rotation, textureName`. `x` and `width`
  become the high 16 bits of `PositionXZPacked` / `WidthHeightPacked`, `z` and `height` the low
  16 bits, converted with `vcvtps2ph` (`0x14250598f` and `0x142505aba`); `rotation` is stored as
  float at quad`+8` (`0x142505b33`), `TexID` is left 0 (`0x142505b47`); the name string is pushed
  to Q1+0x18 vector (`0x142505bab`), the 16-byte quad to Q1+0x30 vector (`0x142505b74`), and
  Q1+0x68 incremented (`0x142505bcb`). All six fields must be non-empty, otherwise the line is
  ignored (warn `0x1403882b0`).
- **Texture loader `0x142504330(P, Q1)`.** Loops `i = 0 .. quadCount-1` (`quadCount =
  (Q1+0x38-Q1+0x30)>>4`), formats `{}/{}` (`0x1454c5978`) with Q1+0x48 and name Q1+0x18[i],
  loads the texture via `0x142603cb0([0x1472E7300], path, descriptor rsp+30: [0]=0, [4]=0x10000,
  [8]=0x207FFFF, [0xC]=0x1100, bytes [0x10]=0, [0x11]=0x5E, [0x12]=0x1E, [0x13]&=0xF0)`, gets
  a bindless id from `0x142402e10([0x1472E7300]+0x60, texture, 0x40, 0)` and writes it to
  quad`+0x0C` (`0x14250471e..0x14250472b`); pushes the texture pointer to Q1+0 vector.
- **Resource and upload.** Descriptor name is `CloudPlaneData` assembled from `0x14558c568`
  (`CloudPla`) + `0x14558c570` (`neData`) + word `0x14558c574` (`ta`) at `0x142504f31..0x142504f55`;
  descriptor size = `(new + old + 3) * 16` bytes (`0x142504ed7..0x142504ef5`, `[rsp+34]=4`,
  word `[rsp+38]=0x40`, word `[rsp+3B]=0x1E00`, byte `[rsp+3D]=0x1E`); creation call is
  `[0x1472E71F8]` vtable `+0xF0` at `0x142504f67`, stored to `P+0x140`; resource flags
  `[res+0x48] &= ~2` (`0x142504fb1`); upload calls `0x142504870(P)`.
- **`0x142504870` buffer layout** (matches `sky.fx:1210-1276`):
  `nSets = (Q1.nQuads != 0) + (Q2.nQuads != 0)`; dword 0 = `nSets`, dword 1 = `dataOffsets[0] =
  0x30`, dword 2 = `dataOffsets[1] = Q2.nQuads ? (Q1.nQuads + 3) * 16 : 0`, dword 3 = 0;
  set0 header at +0x10: tiled = Q1 byte +0x70, scroll = Q1 byte +0x71, opacity bits = Q1 float
  +0x6C, nQuads = Q1 dword +0x68; if Q2.nQuads != 0, set1 header at +0x20: tiled/scroll/nQuads
  are again read from Q1 (`P+0xB0/+0xB1/+0xA8`, not Q2 +0x128/+0x129/+0x120), opacity bits from
  Q2 `P+0x124`; then Q1 quads copied at +0x30, and if `nSets > 1` Q2 quads at +0x30 + Q1.nQuads*16.
  The CPU vector is `12 + 4*(new+old)` uint32s (`0x1425048cb..0x1425048df`), and the buffer is
  uploaded with render interface vtable `+0x138` (`0x1425049f1`, resource `P+0x140`, r9=data,
  size in `[rsp+20]`, flag 1 in `[rsp+28]`). The second-set header reuse is code as written.
- **Fade updater `0x142506be0(P)`** (called from `0x142479880` at `0x1424799bf`; that is called
  from `0x1425d8630` at `0x1425d8658` only when main-view byte `[0x14746F0C8]+0x3C0 != 0`). It
  first handles a pending weather asset at `P+0x248` (copies it to `P+0x158`, string +0x50 to
  `P+0x210`, calls `[P]+0x40`, clears `P+0x248`; creates the 0x100 `Weather Map` texture if
  missing). Then `t = (float)([V+0x2C] - P+0x130) / (float)(P+0x138 - P+0x130)`, clamped 0..1
  (`0x142506ca8..0x142506d0e`); writes `P+0xAC = t` (new opacity) and `P+0x124 = 1 - t` (old
  opacity). If the interval is 0 it sets `P+0xAC = 1.0`, `P+0x124 = 0` (`0x142506d1f..0x142506d29`).
  When `1 - t < 0.0001` (`0x146323b48`) it releases and clears Q2 (`0x142504800(P+0xB8)` +
  `0x142503510`, `0x142506d52..0x142506dac`); it then uploads if `P+0x140` exists
  (`0x142506edf..0x142506eeb`).
- **Shipped files:** `positions.txt` is absent from all 117 archives and loose install files
  (`anno_research 117 files <maindata> positions.txt`: 0; `planar_clouds` returns only 19 DDS
  entries including patch files). Thus in the shipped game `0x142505060` fails at the open, leaves
  `nQuads = 0`, `0x142504330` loads no textures, and the uploaded buffer has `nSets = 0`; no
  planar-cloud quad reaches the shader (INFERRED for running visuals, PROVEN for data/code path).

- **Clear counterparts (PROVEN command IDs, 2026-12-26):** replay `0x1422c0ae0` jump table entry
  `0x0d` (`0x1422c0f2c`, `or [ctx+0x220], qword [item]`) and `0x0e` (`0x1422c0f6c`,
  `not rax; and [ctx+0x220], rax`) are the posted-mask commands; helper `0x1422cf3a0` posts
  command `0x0d` into render interface `[ctx+0x190]+0x150` (or ORs `[0x14746F0C8]+0x220`
  directly when no command list, `0x1422cf465..0x1422cf46c`); the unset helper is
  `0x1422cf4a0` (jmp `0x14a2220e0`), which posts command `0x0e` (`0x14a222141`) and otherwise does
  `not rsi; and [ctx+0x220], rsi` directly (`0x14a2221b2..0x14a2221b5`). Its four callers pass other
  masks (`0x8000000000000`, `0x800000000`, `0x10000`); the poster of a clear for `0x80040000` was
  not found.

### 9.7 `WeatherMap` when a light document names none (job 29, 2026-12-26)

- **Reader (PROVEN, installed exe).** The AmbientArea Info parser `0x1422f5d20` reads the wide-string tag
  `"WeatherMap"` (`0x145568ab8`, length 0xA) with `0x1404004d0` at two sites (`0x1422f6b6e`, `0x1422f6f56`), each time into a
  pre-zeroed wide-string temp (`0x1422f6b33..0x1422f6b48`, `0x1422f6efb..0x1422f6f17`), then copies it with `0x1451e6510`
  to the environment sample `env+0x844` (`0x1422f6b94..0x1422f6b9b`; length capped to `2*len+2` at `0xFE` wide units,
  `0x1422f6b77..0x1422f6b8f`). When the tag is absent, `0x1404004d0` takes the missing branch `0x1404005bb` (calls
  `0x14042b640` with `edx=0` and returns without writing the out string), so `env+0x844` stays empty. The document has no
  cloud-coverage number: the cloud-related tags read by `0x1422f5d20` are only `CloudAlbedo` (env+0x264, a colour x/y/z,
  `0x1422f689c`), `PlanarCloudAltitude` (env+0x270, `0x1422f68c5`), `CloudShadowIntensity` / `CloudShadowIntensityNgt`
  (env+0xA48 / +0xA4C, shadow strength, `0x1422f65e3` / `0x1422f660c`), `WeatherMap` (env+0x844) and `PlanarCloudsDir`
  (env+0x944, `0x1422f6bba` / `0x1422f6f8b`). `CloudCoverage` and `CloudDensity` are in no settings or text file of the game;
  they appear only in the shaders.
- **Empty name: what plain code does (PROVEN).** Replay command `0x11c` -> `0x1422ec810` builds the string view of
  `env+0x844` and calls `0x142504110(P, &view, duration, flag)` when its flag byte is set, else `0x142503ef0`; `0x1422eda50`
  and P's virtual slot `+0x50` (`0x142507b10`) go the same two ways. `0x142503ef0` is `jmp 0x14ac39390` and `0x1425069a0`
  is `jmp 0x14ac3dbe0` (and `0x1422ec670` jumps `0x14a38c9d0`): all three targets lie at or above `0x1478ed000` (protected,
  not read; recorded and stop). `P = [[0x1472E7260]+0x20]+0x90` is the 0x2B0-byte weather object made by `0x142502de0`
  (vtable `0x14558f5c8`; its slots `+0x40` and `+0x48` are the no-op `0x140394bf0`).
  In `0x142504110`, a string length of 0 takes the branch at `0x142504161` (`cmp qword [rdi+8],0; je 0x1425042d9`):
  1. `0x1425042dc` calls `0x142506000(P)`: releases texture `P+0x150` through device `[0x1472E7300]` vtable `+0x118`
     (`0x142506006..0x14250601f`), sets `P+0x150 = 0` (`0x142506025`), and writes the frame counter `[[0x14746F0C8]+0x338]`
     into renderer `[0x1472E72E8]+0x150` (`0x142506030..0x142506044`).
  2. `0x1425042e1..0x1425042eee` sets `edx = r8d = 1` and calls `0x1425069a0(P, 1, 1)`. That wrapper jumps to protected
     `0x14ac3dbe0`, which uses the wide string `"Weather Map"` (`0x14558c270`, used at `0x14ac3dd25`).
  Plain code calls `0x1425069a0` in four places: P creation with `1 x 1` (`0x142479287..0x142479292`), full setup with
  `0x100 x 0x100` (`0x14247a553..0x14247a55e`), this empty-name branch with `1 x 1`, and the fade updater `0x142506be0`,
  which recreates it at `0x100 x 0x100` when a pending weather texture `P+0x248` arrives while `P+0x150` is null or its width
  word `+0x90` is below `0x100` (`0x142506c19..0x142506c41`). So an empty name does not unbind the weather texture: it
  replaces `P+0x150` by a 1x1 texture named `Weather Map`. The pixel content/format made by protected `0x14ac3dbe0` is
  **UNKNOWN** (not read).
- **What is bound to the shader (PROVEN).** In the cloud pass `0x142572480` (with `r15 = P`), `P+0x150` is bound to renderer
  slot `+0x440` for `cCloudWeatherTexture` (`0x1425725e1..0x142572615`; binder `0x142573da0` resolves
  `"cCloudWeatherTexture"` at `0x1425742d9` into `this+0x420` = renderer+0x440), and `P+0x158` is bound to renderer slot
  `+0x448` for `cCloudWeatherTextureBlend` (`0x142572618..0x14257264c`; binder name at `0x14257430c`, slot `this+0x428`).
  `P+0x150` is the accumulated render target: `0x142577fa0` ("UpdateWeatherMapInterpolated", shader `csBlendWeathermap`
  `environment.fx:5228..5263`) binds `P+0x158` as `cWeatherSrc` (renderer+0x3C0, binder `0x142573f09`) and `P+0x150` as
  `cWeatherTarget` (renderer+0x3C8, binder `0x142573f3c`) and lerps the target to the source by `cCloudWeatherBlendFactor`
  (`0x142507000..0x14250703c`, called from `0x142506f30`; binds at `0x142578046..0x1425780a9`). `P+0x158` is the texture
  loaded on the non-empty path (`0x142504110` loads it through `0x142603cb0` into `P+0x248` at `0x14250425c`;
  `0x142506be0` moves `P+0x248` to `P+0x158` at `0x142506c6f`); the empty-name branch does not clear `P+0x158`.
- **No second source for coverage (PROVEN, shipped shader).** `functions_clouds.fxh:410..429` (`SampleCloudDensity`)
  samples `cCloudWeatherTexture` (lod 0) and, when `cCloudBlendFactor > 0`, `cCloudWeatherTextureBlend` (lod 3, log-space
  blend); `SampleWeathermap` (`:363..374`) returns `float4(0)` when `weatherMap.r < 0.0001` at test LOD 5. The density
  function (`:437..552`) sets `cloudCoverage = weatherSample.x` and returns 0 when `cloudCoverage < 0.0001` (`:447..450`);
  only then do base noise (`cCloudBaseNoise`), height density (`cCloudTypes`) and erosion noise (`cCloudErosionNoise`) remap
  density, with `1.0 - cloudCoverage` as the threshold. Noise (base, erosion, curl, or the noise in `csBlendWeathermap`)
  never creates coverage from nothing; it only shapes density where the weather map's red channel is positive, and during
  a transition only mixes two weather maps. No document number supplies coverage.
- **Consequence for the 20 documents with no WeatherMap.** Their `env+0x844` is empty; the plain path releases `P+0x150`
  and binds the protected 1x1 `Weather Map` texture as `cCloudWeatherTexture`. "No clouds" is consistent with a zero texel
  and with `SampleWeatherMap`'s `r < 0.0001` early-out, but the 1x1 texture's fill is in protected code, so that last
  value stays INFERRED; what is proven is that the game binds this texture (not none) and that no other source gives
  coverage.

## 10. MT_SKY manager (id 32): lifecycle, update triggers and what is baked vs dynamic (job 88, installed exe, 2026-12-27)

All addresses are installed `Anno117.exe`. Nothing at or above `0x1478ed000` was read; such targets are
called protected and their contents are UNKNOWN. Cross-references: §4-§9 above;
`ANNO117-06-ATMOSPHERE.md` §7, §9, §10 (game hour -> renderer day, the ambient sample, the evaluator, the
shipped ambient documents).

### 10.1 Identity, factory, vtables and slots (PROVEN)

- **id 32 / MT_SKY:** common factory 0x1422b5600, case id 32: `0x1422b5c5b b9 d8 02 00 00` (mov ecx,02D8h),
  `0x1422b5c60 e8 8b 6f c6 02` (call 0x144f1cbf0, allocator) -> **728-byte (0x2D8) object**, then
  `0x1422b5c6c e8 3f 8c 33 00` (call 0x1425ee8b0). `0x1425ee8b0` is `E9 DB 78 94 08` ->
  protected ctor `0x14af36190` (defaults UNKNOWN). Global pointer **`[0x1472e7278]`** (destructor
  `0x1425eeb81` clears it).
- **Primary vtable `0x145596560`** (29 slots; discovered by `slots 0x145596560`) and **secondary vtable at
  +0x20 = `0x145596650`** (written by destructor `0x1425eeb9b`). Slots:

| slot (+off) | target | what it does |
|---|---|---|
| 0 (+0) | `0x1425eeb70` | destructor; clears global, restores base vtables `0x145597f38` / `0x145596650`; frees +0xf0, +0xe0, +0xb8, +0x70, +0x60, +0x30, +8 |
| 1, 2 (+8,+0x10) | `0x1403d4d70` | `B0 01 C3 CC` = `mov al,1; ret` (generic true) |
| 3 (+0x18) | `0x1425eec20` | load `sky.fx`, create TmpSkyTarget/TmpHDRITarget, load moon map, resolve global IDs (§10.3) |
| 4 (+0x20) | `0x1425ef240` | release resources +0x98, +0x50, unregister effect +0x118, free vectors/maps/lists (§10.3) |
| 5 (+0x28) | `0x140394bf0` | `ret` |
| 6 (+0x30) | `0x1425ef3d0` | returns `true` iff manager+0x118 && effect+0x155 && byte manager+0x120 (`48 8b 81 18 01 00 00 48 85 c0 74 15 80 b8 55 01 00 00 00 74 0c 80 b9 20 01 00 00 00 74 03 b0 01 c3 32 c0 c3`) |
| 7..16 (+0x38..+0x80) | `0x140394bf0` | `ret` |
| 17 (+0x88), 21 (+0xa8), 22 (+0xb0) | `0x140394c00` | `33 C0 C3` = `xor eax,eax; ret` |
| 18 (+0x90) | `0x1425f0c90` | **PRERENDER pass B** (§10.5) |
| 19 (+0x98), 20 (+0xa0) | `0x142392570`, `0x14238afc0` | generic vector helpers |
| 23 (+0xb8) | `0x140394bf0` | `ret` |
| 24 (+0xc0), 25 (+0xc8) | `0x14258a5b0`, `0x14258a610` | generic vector add / remove |
| 26 (+0xd0) | `0x1425f2460` -> protected `0x14af39210` | config parser thunk; existing §8.2: `MinimumSkyLight` -> manager+0x2b0 |
| 27 (+0xd8) | `0x1425ef940` -> protected `0x14af37f70` | UNKNOWN (protected) |
| 28 (+0xe0) | `0x14252d480` | generic release-and-delete helper |

- **Lifecycle calls** (engine `vtable+0x40` = `0x1422b9940`, §4.7 ANNO117-MANAGER-MAP): slots +0x50/+0x58/+0x60/+0x68.
  MT_SKY has only **+0x50 = `0x1425f0500`** (called every frame before PRERENDER; §10.4); +0x58/+0x60/+0x68 are
  `ret`. Pass A slots +0x70..+0x80 are `ret`; +0x88 is `0x140394c00` (`xor eax,eax; ret`); pass B +0x90 is
  `0x1425f0c90` (§10.5). POST_RENDER +0x98 and RESET +0xa0 are generic vector helpers (no work).
- **Secondary listener table:** ref `0x145596660` holds `0x1425f0180` (slots 1..3 of the +0x20 subobject; it
  resolves the sky effect parameter names including `cSkyBoxNight`, `cMoonMap`, `cAtmosphereTransmittanceTarget`,
  `cAtmosphereMultiscatTarget`, `cLightDataUAV`, `cSkyTarget`, `cSkyTexture`, `cHDREnvMap`, `cPlanarClouds` via
  `0x1425f13f0` at `0x1425f04a7`/`0x1425f04d1`).

### 10.2 Object layout (0x2D8 bytes; PROVEN, names marked where INFERRED)

| off | field | evidence |
|---|---|---|
| +0x20 | secondary vtable `0x145596650` | `0x1425eeb9b` |
| +0x28, +0x30 | cached SkyBoxPathNight texture and its wide-string key | `0x1425ef9e0` loads via `0x1425ef7c0`; name from V+0xdac = baseline env+0x274 |
| +0x50 | moon texture (`cMoonMap`) | slot 3 `0x1425ef60f`; bound at `0x1425efb19` |
| +0x98 | **TmpSkyTarget** working cube: 128x128x6 faces, level byte +0xF = 1 | desc `0x1425eee4e` (`800080h`,`60001h`,`5FFFFh`,`1000B1Ch`), stored `0x1425eef76` |
| +0xa0 | **TmpHDRITarget** working cube: 256x256x6 faces, 8 levels (desc bytes +A..F `05 00 1C 0B 00 08`) | desc built `0x1425eede6..0x1425eee23` + `0x1425eefc8`, stored `0x1425ef10e`; used as cSkyTarget by CreateReflectionMap 0x1425f1836 |
| +0xa8 | MT_CONSTANTS ID of `cPrefilteredSpecularCube` | `0x1425ef18b` (lookup `0x142564a30` on `[0x1472e72c8]`) |
| +0xb0 | MT_CONSTANTS ID of `cLightBuffer` | `0x1425ef1b5` |
| +0xb8/+0xc0/+0xc8 | vector of 0x48-byte HDR-reflection entries | allocated `0x1425f06dc`; loop `0x1425f0b49..0x1425f0c39` |
| +0xd0 | current HDR-reflection entry (or 0) | set `0x1425f0b24`; read `0x1425f0cef`, `0x142565ab8`, `0x1425effb2` |
| +0xd8 | map keyed by EnvironmentMapPath (0x1404af030 insert, 0x1404ab6e0 free) | `0x1425f07d2`; release `0x1425ef368` |
| +0xe0 | list head; slot 4 releases each item's +0x10 via device vt35 and frees list | `0x1425ef33c..0x1425ef361`, `0x1425ef32f..` |
| +0x118 | `CEffectFile*` sky.fx | LoadEffectFile out `arg1+0x118` at `0x1425eed30` |
| +0x120 | byte flag gating slot 6 and global binding; writer not in plain code (UNKNOWN) | `0x1425ef3e5`, `0x1425efa1a` |
| +0x128 | cbAtmosphere constant-buffer resource (164 bytes staged at +0x150) | `0x1425efdb9`, `0x1425efe42` |
| +0x130/+0x138/+0x140/+0x148 | binding wrappers: SkyBoxPathNight, cMoonMap, transmittance LUT, multiscat LUT | `0x1425efae5..0x1425efb80` |
| +0x150..+0x1f3 | cbAtmosphere 164-byte staging block | filled `0x1425efb83..0x1425efef0`, uploaded `0x1425efe42..0x1425eff92` |
| +0x1f8 | cbSkyGen binding record; first byte tested as ready (`cmp byte [rbx+1F8h],0` at `0x1425f0cc4`); written only by protected code (UNKNOWN) | passed to protected `0x14aa85090(res,+0x1f8)` at `0x1425f195e`, `0x1425f2a5b`, `0x1425f2daa`, `0x1425f2ff1` |
| +0x200 | cbSkyGen constant-buffer resource (96 bytes staged at +0x240) | ready bit `+0x141&1` tested `0x1425f223b`; upload `0x1425f2284..0x1425f22fd` |
| +0x208/+0x210/+0x218/+0x220/+0x228/+0x230/+0x238 | binding wrappers for transmittance target, multiscat target, cLightDataUAV, cPlanarClouds, cSkyTarget, cHDREnvMap, cSkyTexture | `0x1425f2500`, `0x1425f2760`, `0x1425f29b0`/`0x1425f2070`, `0x1425f2ea0`, `0x1425f2c30`/`0x1425f1a90`, `0x1425f17e0`, `0x1425f1a90`/`0x1425f2070` |
| +0x240..+0x29f | cbSkyGen staging (96 bytes): +0x240 FaceX, +0x24c FaceID, +0x250 FaceY, +0x258 Roughness, +0x260 FaceDir, +0x26c ClearSky, +0x270 Strength, +0x274 BaseSamples, +0x278 RoughSamples, +0x27c MapRotationY, +0x280 GroundColorAmbient, +0x28c LightningBrightness, +0x290 LightningTimeOfDay, +0x294 AuroraStrength, +0x298 NightSkyUseTexture, +0x29c MinimumSkyLight | layout `sky.fx` cbSkyGen; stores in §10.5 |
| +0x2a0, +0x2b0, +0x2d0 | config floats (previous doc: StarStrength +0x2a0, MinimumSkyLight +0x2b0, AuroraChance +0x2d0); +0x2b0 copied to cbSkyGen+0x29c; +0x2d0 used as ramp width in 0x1425f0500 | `0x1425f2d11`, `0x1425f2fdd`, `0x1425f0583` |
| +0x2b4 | byte flag enabling single-step mode | read `0x1425f0fcb`; writer not found (UNKNOWN) |
| +0x2b8, +0x2bc | update state dword, face counter dword | `0x1425f0f87..`, `0x1425f1013..` |
| +0x2c0 | last seen `V+0x3c80` renderer day | store `0x1425f103d` (`8b 88 80 3c 00 00 89 8b c0 02`) |
| +0x2c4 | smoothed aurora strength (0..); +0x2c8 raw aurora value or -1 | `0x1425f05ec..0x1425f060d`; consumed by NorthernLights in 0x142485e4c..6c |
| +0x2cc, +0x2d0 | override (if >=0 replaces +0x2c4); ramp width for +0x2c8 | `0x1425f0616..0x1425f0625`; `0x1425f0583..0x1425f05c8` |
| +0x2d4 | byte: moon texture fell back to `moon.png` (1) or phases file (0) | slot 3 `0x1425ef5a6` |
| +0x2d5 | byte switch gating SkyBoxPathNight binding | read `0x1425efa82`, `0x142485ddd`; writer not found (UNKNOWN) |

### 10.3 Slot 3 (load/build), slot 4 (release), slot 6 and slot 26/27 (PROVEN)

- **Slot 3 `0x1425eec20`** (called by device-life path):
  1. If manager+0x118 == 0: pushes defines `CLOUD_LAYER_LOWERBOUND=190`, `CLOUD_LAYER_UPPERBOUND=370` and float
     `2550` (`0x1425eec64..0x1425eecaf`, `0x14243aa00`/`0x14267fc00`), then `LoadEffectFile` (`0x1425deb40`,
     shader manager `[0x14746f5e8]`) for `data/shaders/fx/sky.fx` (`0x1455a0b20`) into manager+0x118, listener
     manager+0x20 (`0x1425eed30`).
  2. Creates **TmpSkyTarget** manager+0x98 (`0x1425eee4e..0x1425eef76`): font/desc words 128x128, faces 6,
     levels byte +0xF=1, name `TmpSkyTarget`; on failure clears resource byte +0xac and manager+0x98=0.
  3. Creates **TmpHDRITarget** manager+0xa0 (`0x1425eede6..0x1425ef10e`): 256x256, 6 faces, bytes +A..F
     `05 00 1C 0B 00 08`, name `TmpHDRITarget`.
  4. Loads moon texture into manager+0x50 (`0x1425ef400`): reads a date/time from protected `0x155c8a530`
     (value `0x144f25d48()/10000000`); formats `data/base/graphics/engine/sky/moon_phases/moon_{:04}.psd`
     with field +0xc minus 1, or falls back to `.../moon.png` when field +0xc is 4 or 32 and dword +0x14
     exceeds 2025; writes byte +0x2d4=1 for `moon.png`, 0 for the formatted file. Loads via `0x142603cb0`.
  5. Resolves `cPrefilteredSpecularCube` -> +0xa8 and `cLightBuffer` -> +0xb0 via `0x142564a30` on MT_CONSTANTS
     `[0x1472e72c8]`; returns 1.
- **Slot 4 `0x1425ef240`** (release): frees +0x98 through device `[0x1472e7300]` vt35, +0x50 same, unregisters
  manager+0x118 from the shader manager's effect list (decrements `[effect+0x148]` and removes listener pointer
  from `[effect+0x110..0x118]`), frees vector +0xb8..+0xc0 entries (`0x14267aba0` each), frees map +0xd8
  (`0x1404ab6e0`), releases each list item +0xe0 (+0x10 via device vt35) and frees it (`0x14267aa30`), frees
  vector +0x60 and sets +0x28=0.
- **Slot 6 `0x1425ef3d0`**: query: manager+0x118 != 0 && effect+0x155 != 0 && manager+0x120 != 0.
- **Slot 26 `0x1425f2460`**: `jmp protected 0x14af39210` (MinimumSkyLight parser; see §8.2/§10.2).
  **Slot 27 `0x1425ef940`**: `jmp protected 0x14af37f70` (UNKNOWN).

### 10.4 Lifecycle slot +0x50, `0x1425f0500`: per-frame aurora value and HDR reflection-entry cache (PROVEN)

Called before PRERENDER every frame. Two independent parts:

**A. Smoothed aurora strength for the "Sky Moon and Stars" pass (`0x1425f053d..0x1425f062e`)**
- Q = `[[0x1472e7260]+0x20]` (weather/session object; same Q as in the cloud code). If byte **Q+0xd6 != 3**:
  manager+0x2c4 = 0, manager+0x2c8 = -1.
- If Q+0xd6 == 3: if byte **V+0x3c84 != 0** (day flag from `0x142475780`; 0 = night) -> +0x2c8 = -1.
  Else if +0x2c8 == -1 and float +0x2d0 > 0: calls protected `0x144f4c270` (`E8 D9 BC 95 02` at
  `0x1425f0592`; goes to `0x155c6eeb0(V)`), let t = float(ret)/32767 (`0x14632468c`);
  `+0x2c8 = max(0, t - (1 - +0x2d0)) / +0x2d0` (`0x1425f059b..0x1425f05c8`). (+0x2d0 = ramp/chance width;
  previous doc named the neighbouring config field AuroraChance at +0x2d0.)
- Low-pass: `+0x2c4 = max(0, +0x2c8) * 0.01 + +0x2c4 * 0.99` (`0.01` at `0x146323810`, `0.99` at
  `0x146323c88`; `0x1425f05ec..0x1425f060d`). If +0x2cc >= 0, +0x2c4 = +0x2cc (`0x1425f0616..0x1425f0625`).
- **Consumer = the sky geometry pass "Sky Moon and Stars (after opaque)"** (registered in `0x1422aca10` at
  `0x1422ad9d2` as sub-pass 4, view 32, callback `0x1422aea60` -> `0x142485d40`):
  - gates on pending mask bit 9 of engine `[0x14746f0c8]+0x218` (`andn` at `0x142485d62`), sky effect
    `[[0x1472e7278]+0x118]` and `[effect+0x155]` (`0x142485d7e..0x142485d8b`), then takes
    `t1 = [[0x1472e7278]+0x118]` (sky.fx).
  - writes pass+0xb0 = byte manager+0x2d5 (`0x142485ddd`) and calls protected `0x14aa85090(pass+0x18,
    pass+0x10)` (`0x142485de7`).
  - runs sky.fx **technique 2 SkyBoxStars** (`0x1425b92f0(postRenderer, t1, 2, 0)` at `0x142485dff`), then
    **technique 0 Moon or technique 1 CMoon** depending on `byte [manager+0x2d4] != 0`
    (`0x142485e18..0x142485e26`).
  - if float **manager+0x2c4 > 0**: stores it into pass+0xac (`c5 fa 11 8f ac 00 00 00` at `0x142485e4c`),
    calls protected `0x14aa85090` again (`0x142485e54`) and runs sky.fx **technique 3 NorthernLights**
    (`0x1425b92f0(..., 3, 0)` at `0x142485e6c`). So manager+0x2c4 is the smoothed NorthernLights/aurora
    strength, +0x2d4 selects Moon vs CMoon, and +0x2d5 is passed to the pass (`pass+0xb0`). How pass+0xac
    reaches psNorthernLights is not traced here (UNKNOWN).

**B. HDR reflection-entry cache: `EnvironmentMapPath` -> GenCubeMap (`0x1425f062e..0x1425f0c5f`)**
- At start manager+0xd0 = 0. It requires baseline sample byte **V+0xb38 == 0** (`UseAtmosphere == 0`, 7-byte
  `cmp byte [r13+0B38h],r12b` at `0x1425f0643`) AND word **V+0xb3a != 0** (`EnvironmentMapPath` wide string
  non-empty, `cmp word [r13+0B3Ah],0` at `0x1425f0650`); otherwise skips to the purge loop.
- Key = (wide string at V+0xb3a = baseline env sample offset +0x02 `EnvironmentMapPath`; float at **V+0xc3c** =
  baseline env offset +0x104 `EnvironmentMapRotation`), compared against entries in vector +0xb8..+0xc0 with
  wide-string compare `0x1403ef8a0(entry+0x20, V+0xb3a)` and `vucomiss xmm0,[r13+0C3Ch]` at
  `0x1425f06bd`. If found, reuse; else allocate a 0x48-byte entry (`0x1425f06dc`):
  - entry+0: texture loaded with `0x142603cb0(device=[0x1472e7300], path=V+0xb3a, descriptor, 0)`
    (descriptor at `0x1425f0755`: `0, 0x10000, 0x7FFFF`, byte +0x11=0x5E, +0x12=0x1E); inserted in map +0xd8
    (`0x1425f07d2`).
  - entry+8: render target created with `0x142604710` -> protected `0x14af8edb0`, name `GenCubeMap`
    (UTF-16 at `0x1455a0d68`), descriptor 256x256, 6 faces, bytes +A..F `05 00 1C 0B 00 08` (8 levels),
    creation at `0x1425f08f6..0x1425f0927`; low bits `& ~2` cleared on +0x48.
  - entry+0x10: 320x320 (0x140) buffer named `HDRILightBuffer` (text `0x1455a0d58`), descriptor 0x120 /
    0x140x0x140 / 0x1E1E at `0x1425f07d7..0x1425f0854` via `[0x1472e71f8]` vt+0xF0; flags `& ~2`.
  - entry+0x18 = float V+0xc3c (rotation); +0x40 state dword=0; +0x44 frame stamp; +0x20 wide string copy.
  - vector+0xd8 map insert; vector +0xb8 push (`0x1425f0a97..0x1425f0acb`).
- Set manager+0xd0 = entry and entry+0x44 = frame counter `[[0x14746f0c8]+0x338]` (`0x1425f0b24..0x1425f0b38`).
- Purge loop (`0x1425f0b49..0x1425f0c39`): any entry with `entry+0x44 + 5 < frameCounter` is removed:
  target released via device vt35 (`0x1425f0baf..`), buffer released via `[0x1472e71f8]` vt34
  (`0x1425f0bdc..`), wide string freed (`0x140391480`), entry freed (`0x14272bba0`). So an entry survives
  5 frames after last use.

### 10.5 PRERENDER slot +0x90, `0x1425f0c90`: gates, the two reflection paths and the sky state machine (PROVEN)

**Gates** (`0x1425f0c96..0x1425f0cd8`): requires `[0x1472e7278]+0x118` effect != 0 and byte `[effect+0x155] != 0`
(`0x1425f0cb1`, `0x1425f0cbe`), byte **manager+0x1f8 != 0** (`cmp byte [rbx+1F8h],0` at `0x1425f0cc4`) and
byte **`[[0x1472e72e8]+0x410] != 0`** (`cmp byte [rax+410h],0` at `0x1425f0cd1`). Else returns.

**Path 1 - HDR entry build (`0x1425f0cde..0x1425f0ef8`)**
- If manager+0xd0 != 0, entries' texture (+0) != 0 and entry state +0x40 < 2:
  - Texture loading check (`0x1425f0d0e..0x1425f0d81`): uses texture flags +0xac (valid), +0xa8 current mip,
    +0xaa target mip (0xFF = all), +0xab pending, +0xa1 bit 0x40. If pending (valid and (a8 != 0 with
    aa==0xFF or a8 != aa) or ab != 0): if +0xa1&0x40 call `0x142402b20([0x1472e7300]+0x60, tex, 0, 0x200)`
    (streaming priority 512) and if state==0 set state=1.
  - If loaded (a8==0 or (aa!=0xFF and a8==aa), ab==0): entry state=2 and run the build in the same frame.
    State 2 means built: later frames skip (`cmp dword [rax+40h],2; jae` at `0x1425f0d04..0x1425f0d08`).
  - Build (`0x1425f0dde..0x1425f0eef`): mark entry+0x10 and +8 resources in use (`or dword [res+0x48],1`),
    call **`0x1425f17e0(manager, entry->texture, entry->target, entry->rotation)`** at `0x1425f0e17`
    = CreateReflectionMap; then `0x1425f2070(manager, target, entry->buffer, 0, 1.0)` at `0x1425f0e38` and
    `0x1425f2070(manager, target, entry->buffer, 1, 1.0)` at `0x1425f0e52` = two ConvolveSkyIrradiance passes
    (ClearSH and SH); RHI calls `[rax+0x1A8](buffer, 20, 0)` at `0x1425f0e99` (`FF 90 A8 01 00 00`) and
    `[rax+0x1A0](target, 20, -1, 0)` at `0x1425f0ed3` (`FF 90 A0 01 00 00`); clear in-use bits.
- **CreateReflectionMap `0x1425f17e0`:**
  - selects pass 10 (`0x1424e9790(t1,10)` at `0x1425f18c3`); working target is **manager+0xa0 TmpHDRITarget**
    (`t2 = [arg1+0xa0]` at `0x1425f1836`), binds `cHDREnvMap` wrapper +0x230 to entry texture (`0x1425f186c`)
    and `cSkyTarget` wrapper +0x228 to TmpHDRITarget face (`0x1425f194d`), sets cbSkyGen face basis
    (+0x240..+0x258, table `0x145587c30`) and **cSkyMapRotationY (+0x27c) = arg4** (`0x1425f1927`,
    bytes `c5 fa 11 b6 7c 02 00 00`), calls protected `0x14aa85090(manager+0x200, manager+0x1f8)` at
    `0x1425f195e`, dispatches 6 faces 8x8 groups using TmpHDRITarget width (+0x90); after the face loop calls
    `t2.vt23(t2)` (`0x1425f1a3e`) and **`0x1425f1a90(manager, TmpHDRITarget, GenCubeMap, 1)`** at `0x1425f1a62`
    (high quality: 1024/4096 samples). Shader `csCreateReflectionMapFromHDR` (`sky.fx:1176-1210`) samples a
    2D `cHDREnvMap` at equirect UV `atan2(z,x)/pi*0.5+0.5`, `asin(y)/pi+0.5`, x rotated by
    `frac(uv.x + cSkyMapRotationY)`, with a `pos.yz = -pos.yz` flip when `abs(cSkyFaceDir.y) > 0.5`.
  - **ConvolveSpecularCube `0x1425f1a90(src, dst, quality)`** (also used by physical path):
    - copies mip 0 face by face from src to dst with RHI `vt+0x178` (`FF 90 78 01 00 00` at `0x1425f1ba2`);
    - for mip 1..`byte [dst+0x9f]`-1: sets cbSkyGen cSkyRoughness `+0x25c = float(mip)/float(levels)`
      (`0x1425f1c95`), sets sample counts `+0x274/+0x278` = 16/64 or (quality!=0) 1024/4096
      (`0x1425f1cfd`/`0x1425f1d04`), binds `cSkyTexture` +0x238 to src (0x1425f1bdf), `cSkyTarget` +0x228
      to dst face+mip (`0x1425f1e0c`), selects pass 9 FilterReflection (`0x1424e9790(...,9)`), groups
      `(dstWidth>>mip +7)>>3`; finally transitions src to state 8 and clears work.
- **Path 2 - physical atmosphere sky rebuild (`0x1425f0ef8..0x1425f1043`)**
  - Requires byte **V+0x98 != 0** (`UseAtmosphere == 1`; `cmp byte [rcx+98h],0` at `0x1425f0f06`) AND
    manager+0xd0 == 0 (`0x1425f0f13`). Thus the two paths are mutually exclusive: `UseAtmosphere==1` uses
    the physical sky; `UseAtmosphere==0` + EnvironmentMapPath uses the HDR path; the shipped data has no
    other combination (see §10.7).
  - If engine picture kind `byte [[0x14746f0c8]+0x3bc] == 2` (`0x1425f0f2f`): if V+0x3d08 != 0 clear it
    (`0x1425f0f3a`) and run state 1 completely; else if V+0x3cdd != 0 run state 2; else return; call
    `0x1425f1050(manager, &state, &face=0, single_step=0)`.
  - Else (normal): if manager+0x2b8 == 0 read dirty flags: V+0x3d08 -> state=1, r8=0, clear V+0x3d08
    (`0x1425f0f94..0x1425f0fad`); else if V+0x3cdd != 0 -> state=2, r8=1 (`0x1425f0fb8`). If state==0, just
    store V+0x3c80 into manager+0x2c0 and return. Single-step decision (`0x1425f0fcb..0x1425f1010`):
    `single_step=1` iff manager byte +0x2b4 != 0 AND `abs(manager+0x2c0 - V+0x3c80) < 0.0005` (double
    constant at `0x146323bc0`; `vcomisd` + `jbe` at `0x1425f0ffb..0x1425f1003`) AND r8 != 0 (state was
    started by V+0x3cdd); else 0. Call `0x1425f1050` at `0x1425f1024`; store V+0x3c80 -> manager+0x2c0
    (`0x1425f1037..0x1425f103d`).
- **Driver `0x1425f1050`:** if state==0 return; marks V+0x3cf0, V+0x3cf8, V+0x3d00 resources in use
  (`or dword [res+0x48],1` at `0x1425f10bc..0x1425f10d2`); if single_step call `0x1425f11b0` once
  (`0x1425f10e4`), else if state > 2 clamp to 2 and loop `0x1425f11b0` until state==0 (`0x1425f1109`);
  transitions resources with RHI vt53/V+0x3cf0 state 20 (`0x1425f1129 FF 90 A8 01 00 00`), vt52/V+0x3cf8
  and V+0x3d00 state 20 (`0x1425f114e`, `0x1425f1171`, `FF 90 A0 01 00 00`), clears in-use bits
  (`0x1425f1183..0x1425f119e`).
- **State machine `0x1425f11b0` (states 1..5 on dword [state], face dword [face]):**
  1. (state==1, `0x1425f1223`): `0x1425f2500` ComputeTransmittanceLUT -> block+0x00 (binds +0x208) and
     `0x1425f2760` ComputeMultiscatLUT -> block+0x08 (binds +0x210); binds each with vt58; state++.
  2. (state==2, `0x1425f1276`): `0x1425f2c30` ComputeSky -> TmpSkyTarget manager+0x98, all 6 faces:
     face basis from table `0x145587c30` into cbSkyGen +0x240..+0x258; cbSkyGen +0x280..+0x288 =
     V+0x24c..0x254 (GroundColorAmbient); +0x29c = manager+0x2b0 (MinimumSkyLight); binds +0x228 to
     TmpSkyTarget face; protected `0x14aa85090(manager+0x200, manager+0x1f8)`; pass 7 ComputeSky; groups
     `(128+7)>>3`. state++ (`0x1425f1287..`).
  3. (state==3, `0x1425f1296`): binds block+0x20 SkyCubeNoClouds; `0x1425f1a90(manager, TmpSkyTarget,
     SkyCubeNoClouds, 0)` (copy + filter, 16/64 samples); `0x1425f29b0` ComputeAtmosphericLight -> writes
     cbSkyGen **+0x28c = V+0xb2c * [0x1472e72e8]+0x27c** (LightningStrength * lightning flash) and
     **+0x290 = V+0xb30 * same** (LightningTimeOfDay * flash) at `0x1425f2a07..0x1425f2a20`, binds +0x218,
     pass 6; `0x1425f2070(manager, SkyCubeNoClouds, block+0x10, 1, 1.0)` ConvolveSkyIrradiance
     (cSkyConvolveClearSky=1) -> LightData.AmbientRadianceClearSH; vt59(block+0x10); state++.
  4. (state==4, `0x1425f1330`): per face 0..5, only if bit 18 of `[0x14746f0c8]+0x220` is clear
     (`bt rax,12h` at `0x1425f133f`, `48 0f ba e0 12`) AND main-view byte `[0x14746f0c8]+0x3c0 != 0`
     (`0x1425f1346`): `0x1425f2ea0` AddReflectedClouds(manager, block, SkyCube, face): binds +0x228 to
     TmpSkyTarget face and +0x220 to P+0x140 cPlanarClouds (P=`[[0x1472e7260]+0x20]+0x90`), cbSkyGen
     +0x274=20, +0x29c = manager+0x2b0, pass 11, dispatches 8x8 groups; writes cloud-composited pixels
     back into TmpSkyTarget face. Face++ (`0x1425f1361`), at 6 state++ and face=0.
  5. (state==5, `0x1425f1371`): binds block+0x18 SkyCube; `0x1425f1a90(manager, TmpSkyTarget, SkyCube, 0)`
     (working cube now has clouds) -> SkyCube; `0x1425f2070(manager, SkyCube, block+0x10, 0, 1.0)`
     (cSkyConvolveClearSky=0) -> LightData.AmbientRadianceSH (clouds included); state=0, face=0
     (`0x1425f13d2`).
- **cbSkyGen writer summary (PROVEN):** `0x1425f2c30` sets FaceX/Y/Dir (per face), GroundColorAmbient, MinimumSkyLight;
  `0x1425f29b0` sets LightningBrightness +0x28c, LightningTimeOfDay +0x290; `0x1425f2ea0` sets BaseSamples +0x274=20,
  MinimumSkyLight +0x29c; `0x1425f1a90` sets FaceX/Y/Dir, Roughness +0x258, BaseSamples +0x274, RoughSamples +0x278;
  `0x1425f17e0` sets FaceX/Y/Dir, MapRotationY +0x27c; `0x1425f2070` sets FaceX/Y/Dir, ClearSky +0x26c
  (`41 89 b7 6c 02 00 00` at `0x1425f221d`), Strength +0x270 (`c5 fa 11 b7 ...` at `0x1425f2224`, arg5=1.0).
  `cAuroraStrength` +0x294 and `cNightSkyUseTexture` +0x298 are not written by any plain function traced (writer
  UNKNOWN; likely protected ctor/setup).

### 10.6 How the running game updates the sky over time (PROVEN; cross-refs ATMOSPHERE §10.6)

- **Time of day:** `CDaytimeManager` 0x14348bd00 -> 0x14348c9e0 / 0x14348c610 converts game hour to renderer
  day (`0x14f5fcc60`, shipped DayNightFeature 142671) and calls `0x1422d1700` (`0x14348c795`, `0x14348cb50`),
  which queues **render command 70 (0x46)** or calls `0x1422dfae0` directly (`0x1422d1878`). Command 0x46
  (`0x1422c23b0..0x1422c2473`) calls `0x1422dfae0`, which interpolates between two day fractions over the view
  clock window [start,end] (relative to V+0x38, current V+0x2c), wraps across midnight, clamps >= 0 and stores
  **V+0x3c80** (`0x1422dfc5b C5 FA 11 81 80 3C 00 00`). Command **0x45** (`0x1422c2324..0x1422c23ab`) calls
  `0x142474890` -> protected `0x14aa28ca0`, which clamps the input to [0,1] and stores V+0x3c80 directly.
  V+0x3c80 = 0.5 is noon; full details in ATMOSPHERE §10.6.
- **Per-frame sky evaluation (MT_SCENE vtable 0x145595f68 slot +0x78 = `0x1425d6c00`, arg1=[0x14746f610]):**
  calls `0x142474a60(V)` then copies day outputs to scene+0x3dd0.. and builds rotation tables. In `0x142474a60`:
  1. copies V+0x98 (0xAA0) to stack; calls evaluator `0x142518d90(V+0x50)`; `0x142475780(V)` (day/night
     flags; writes byte V+0x3c84, V+0x3c85, progress fields); `0x142474de0(V)` (sun/moon/light directions).
  2. compares the 0x90 bytes of the PhysicalAtmosphere block V+0x1bc with the pre-evaluation copy using
     `0x142475b50` (`0x142474add`); if changed sets **V+0x3d08 = 1** (`0x142474ae6 C6 87 08 3D 00 00 01`)
     -> MT_SKY runs state 1 (all stages 1..5, including LUTs).
  3. after `0x142474de0`, if any of the nine floats V+0x3cac..V+0x3ccc differs from the previous frame, sets
     **V+0x3cdd = 1** (`0x14247546d C6 83 DD 3C 00 00 01`) -> MT_SKY runs state 2 (stages 2..5: sky, clouds,
     SH). Elsewhere `0x142474b41` writes V+0x3cdd = 1 (`C6 87 DD 3C 00 00 01`) when the prior sun/moon data
     changed. `0x1425d6c00` also creates/updates the sky resources (`0x142475e50` when V+0x3c8 or block is
     missing) and sets V+0x3d08 when `0x142475b50` returns false.
  4. **V+0x3cdd is cleared every frame** by `0x1425d6f90` (`C6 81 DD 3C 00 00 00`, table 0x145596000 slot 0,
     the per-frame one-frame clear, EFFECT-BINDING §6.1a), so one change gives at most one rebuild pass.
- **Province / region / ambient change (ambient sample):**
  - Current view V = `[[0x14746f610]+0x3dc8]`; V+0x98 current sample (0xAA0), **V+0xb38 held/baseline sample**
    (0xAA0), **V+0x15d8 incoming/pending sample** (0xAA0).
  - Command **0x11c** handler `0x1422ec810` (`0x1422c74b4`, also `0x1422d9951`): calls
    **`0x142518b60(V, newSample, duration)`** (`0x1422ec88a`). `0x142518b60`: if a transition is active
    (`V+0x2030 > V+0x2c`), first blends incoming V+0x15d8 and baseline V+0xb38 at v1 = (V+0x2c -
    V+0x2028)/(V+0x2030 - V+0x2028) and copies the blend into baseline V+0xb38 (`0x142518c29..0x142518c74`);
    then sets V+0x2028 = V+0x2c and V+0x2030 = V+0x2c + duration **[Job 199, WRONG, 2026-12-29: actual transition start/end are V+0x2078/V+0x2080 (0x142518b60 arg is V+0x50); flags are V+0x35c8/V+0x35c9; see "Job 199".]** (`0x142518c9e`, `0x142518ca8`), copies the
    new 2720-byte sample into **V+0x15d8** (`0x142518cb8`, `E8 53 D8 CC 02` = `0x1451e6510`), and copies
    the sample's 6x0x88-byte block at +0x538 and fields +0x838/+0x840.
  - Evaluator `0x142518d90(V+0x50)` each frame (0x142518e09..): if transition progress v1 >= 1 copies
    V+0x15d8 -> V+0xb38 and V+0x98; if 0 < v1 < 1 blends V+0xb38 (1-v1) and V+0x15d8 (v1) into V+0x98
    (`0x142518fcb..0x142519034`); else uses V+0xb38. It then blends the loaded regional ambient records
    (vector V+0x80, distance to view position with RadiusInner/Outer at record+0xaa8/+0xaac, day/night
    weights +0x3578/+0x3579 and the 0.15..0.85 curve) **[Job 199, WRONG, 2026-12-29: flags are V+0x35c8/V+0x35c9 and are NOT day/night weights: handler 0x1422ec9e0 stages two extra ambient samples V+0x2088/V+0x2b28, camera-z smoothstep (0.15/0.425/0.575/0.85 vs Q+0xac..+0xb4) adds primary-only LUT paths weighted leftover*curve; 0x142518b60 arg V+0x50 copies sample into V+0x15d8; see "Job 199".]** into V+0x98 (`0x1425190ff..0x14251998c`).
  - Command **0x11b** handler `0x1422ec670` -> protected `0x14a38c9d0` (body protected/UNKNOWN; earlier note
    §9.6: copies the 0xAA0-byte environment sample into view+0xB38 and sends WeatherMap/PlanarCloudsDir with
    duration 0 to P). Plain-code proof only shows evaluator roles above; whether 0x11b writes V+0xb38 directly
    (immediate) or also V+0x98 is UNKNOWN.
  - Effect: when the blended sample changes the PhysicalAtmosphere block V+0x1bc first 0x90 bytes, V+0x3d08
    is set (full rebuild, including transmittance/multiscat/atmospheric light); changes to cloud fields
    (CloudAlbedo V+0x2FC, CloudShadowIntensity V+0xAE0/AE4, PlanarCloudAltitude V+0x308 = env+0x264/0xa48/a4c/0x270)
    and WeatherMap/PlanarCloudsDir reach cbClouds/0x142572480 and the cloud pass each frame.
- **Weather / clouds:**
  - Weather map/planar cloud resources are loaded by `0x142504a70` (command 0x11c calls it after
    0x142518b60; §9.6). The weather-map interpolation `0x142577fa0` sets **V+0x3cdd = 1** at `0x142578143`
    (`C6 81 DD 3C 00 00 01`) -> sky cube/SH rebuilt with the blended weather map.
  - When the environment/cloud effect resources rebind, `0x142573da0` sets **+0x3d08 = 1 for every context**
    in the list `[[0x14746f610]+0x28..+0x30]` at `0x142574187` (`C6 80 08 3D 00 00 01`) -> full rebuild.
  - `0x1425735f0` (called from environment renderer update `0x142571f40` at `0x142572427`) also sets
    V+0x3cdd = 1 at `0x142573a1d` and `0x142573b78` when lightning changes (below).
  - Protected `0x14aa1dbb1` also writes V+0x3d08=1 (UNKNOWN body).
  - **Clouds in reflections:** stage 4 AddReflectedClouds composites the volume clouds (and planar clouds
    if any; shipped quad count 0, §9.6) over the cloudless sky in TmpSkyTarget using
    cCloudWeatherTexture/cCloudWeatherTextureBlend and cCloudBlendFactor (cbClouds writer 0x142572480);
    stage 5 filters this clouded working cube into SkyCube and computes AmbientRadianceSH (with clouds,
    ClearSky=0). Stage 3 uses the cloudless SkyCubeNoClouds with ClearSky=1 -> AmbientRadianceClearSH
    (the light that illuminates the clouds themselves, §8). So surface reflection cube and diffuse ambient
    SH both include clouds; weather changes rebuild them via V+0x3cdd.
- **Lightning:** environment renderer `0x142570cd0` has lightning state fields (+0x18c interval, +0x190/+0x194
  delay range, +0x198 event id, +0x19c.. sub-strike schedule, +0x25c direction, +0x268 face selector,
  +0x26c/+0x270 schedule times, +0x278 ramp dir, +0x27c flash 0..1). Update `0x1425735f0` (called in
  `0x142571f40`) runs only if baseline ambient **V+0xb2c (env+0xa94 LightningStrength) > 0** or +0x27c != 0:
  when a strike is due it uses protected `0x155c6eeb0` (random) and protected `0x14adb3fd0` (direction
  helper), schedules the next strike, ramps `+0x27c` by `+0.08` (`0x1463238dc`) or `-0.008`
  (`0x1463237f8`), times `[V+0x34]`, clamped [0,1], flips ramp at >=1; plays event `renderer+0x198` through
  engine `[0x14746f0c8]+0x88` vt3 at `0x142573a6a`; and sets V+0x3cdd=1 at `0x142573b78` while flash changes.
  That flash value multiplies LightningStrength/LightningTimeOfDay into cbSkyGen (0x1425f2a07/20), so
  lightning brightens the sky/ambient SH and triggers sky rebuilds while it flashes. Separately the manager's
  +0x2c4 smoothed aurora value (§10.4A) feeds the NorthernLights technique in the "Sky Moon and Stars" pass,
  and Q+0xd6 == 3 is the weather state that enables it.

### 10.7 Global binding each frame; what is baked/static vs updated per frame (PROVEN)

- **MT_CONSTANTS frame path:** `0x14238c600` (slot +0xF0) calls `0x142564460` at `0x14238c627`; that calls
  **`0x1425ef9e0`** then cbPerFrame writer `0x142564bd0`.
- **`0x1425ef9e0` (per frame, every view):**
  1. If manager+0x120 != 0: SkyBoxPathNight texture: if baseline V+0xdac (env+0x274 wide string) non-empty,
     manager+0x2d5 != 0 and string != cached manager+0x30: copy string to +0x30 and load texture via
     `0x1425ef7c0` (FNV-1a name map at +0x58; loader 0x142603cb0, descriptor 3840/0xF00) -> manager+0x28.
     Bind +0x130 to manager+0x28, +0x138 to manager+0x50 (moon), +0x140 to V+0x3ce0 (transmittance LUT),
     +0x148 to V+0x3ce8 (multiscatter LUT). Fill cbAtmosphere block at +0x150 (164 bytes) from V+0x1bc block
     (all lengths / Scale, strengths * Scale; §ATMOSPHERE §2) and upload via resource +0x128 when
     `byte [res+0x141]&1` (`vt9/vt6/vt7/vt10` through +0x48.., `0x1425efdb9..0x1425eff9b`).
  2. **`cPrefilteredSpecularCube` global texture** (`ID manager+0xa8`): source is
     `manager+0xd0 ? entry+8 (GenCubeMap) : V+0x3cf8 (SkyCube)` (`0x1425effb2..0x1425effd2`), cube flag 255
     if `byte [tex+0x9a]==4`; bound through wrapper vt+0x10 at `0x1425f0002` (`FF 50 10`).
  3. **`cLightBuffer` global buffer** (`ID manager+0xb0`): source is `manager+0xd0 ? entry+0x10
     (HDRILightBuffer) : V+0x3cf0 (AtmosphericLightBuffer)`; bound at `0x1425f00e3` (`FF 50 10`) with
     r8b=3, r9=0.
  4. If `UseAtmosphere == 0` (byte V+0x98 == 0) and manager+0xd0 != 0: writes 12 bytes from V+0x1a0
     (env+0x108 **LightColor**) into entry+0x10 buffer at byte offsets **0x120** and **0x130** via RHI
     `[cmd]+0x138` (`0x1425f001a..0x1425f00b1`, `FF 90 38 01 00 00` twice) — matching `LightData.LgtDiffuse`
     and `LightData.LgtSky` (`constants.fxh`: ClearSH 9x16=0..0x8F, SH 9x16=0x90..0x11F, LgtDiffuse 0x120,
     LgtSky 0x130). In the atmosphere path those two are written by csComputeAtmosphericLight into the same
     buffer instead (`sky.fx:794-845`, `cLightDataUAV[0].LgtDiffuse/LgtSky`).
- **cbPerFrame `0x142564bd0`:** reflection LOD constant at **cbPerFrame+0xFC** (`0x142565b4c`): reads the
  current reflection cube's width: `[[0x1472e7278]+0xd0]+8` if an HDR entry exists, else
  `[[0x14746f610]+0x3dc8]+0x3cf8` (SkyCube) (`0x142565ab1..0x142565ad1`), reads word +0x90 (width), computes
  rounded log2 of width (`0x142565ae3..0x142565b4c`, constants 2.0 at 0x146324018, 0.5 round rule); if no
  resource width it writes the fallback xmm7 (value not decoded). It also writes cbPerFrame flag dword +0x124:
  weather byte Q+0xd6 == 3 sets bit 11 (`bts eax,0Bh` at `0x14256610d`), == 4 sets bit 12 (`bts eax,0Ch`
  at `0x14256616b`) (`0x142566076..0x142566175`); Q+0xd6 == 3 also requires Q+0x70 != 0 for a further flag
  bit 4 (`0x14256608b..0x1425660a6`).
- **Baked/static (computed once per key, not each frame):**
  - transmittance LUT, multiscatter LUT, AtmosphericLightBuffer + sky cubes/SH: computed only when MT_SKY's
    dirty flags start state 1/2 (V+0x3d08 / V+0x3cdd); state 2 for a +3cdd trigger can be spread one stage per
    frame only while byte manager+0x2b4 != 0 and |Δ V+0x3c80| < 0.0005; otherwise all remaining stages run in
    one PRERENDER call. Never recomputed simply because a frame is drawn.
  - HDR reflection path (non-atmosphere): texture + `GenCubeMap` (256x256x6, 8 levels) + `HDRILightBuffer`
    (320x320) built once when (EnvironmentMapPath, EnvironmentMapRotation) key appears and its streaming
    texture becomes ready; kept while key stays, purged after 5 unused frames. Not per frame.
  - global constant IDs (+0xa8/+0xb0), effect (+0x118), temp targets (+0x98/+0xa0), moon texture (+0x50)
    created once at slot 3.
- **Per-frame:** `0x1425f0500` (aurora smoothing + HDR entry lookup/keepalive/purge), MT_SCENE
  `0x1425d6c00` -> `0x142474a60` (ambient blend V+0x98, day/night flags, sun/moon directions, dirty flags),
  one-frame clear `0x1425d6f90` (+3cdd=0), cloud pass `0x142572480` -> cbClouds (weather scrolls/regional
  maps/blend factor), `0x1425ef9e0` global bindings + cbAtmosphere upload, cbPerFrame writer `0x142564bd0`,
  weather map blend `0x142577fa0` (sets +3cdd while blending), lightning scheduler `0x1425735f0`.
- **Shipped data (101 ambient XMLs, read 2026-12-27):** 47 have `<UseAtmosphere>0` and 46 of them a
  non-empty `<EnvironmentMapPath>` (corrected 2026-12-27: `portrait_light_eerie` has an empty one; portrait_light_*.xml, ui_modelviewer/ui_world_map*, senate_light_reiko*,
  worldmap etc; HDR paths under data/base/graphics/portrait/hdri/ and ui/3d_objects/world_map/maps/hdri/),
  38 of them non-zero `<EnvironmentMapRotation>`; the other 54 files are the atmospheric areas (52 say
  `<UseAtmosphere>1`, 2 omit it and fall back to the record default) and all 54 have an empty
  `<EnvironmentMapPath>`. The three region samples read (`amb_celtic_01`, `amb_roman_01`, `amb_egypt_01`)
  all have `UseAtmosphere 1`, empty `EnvironmentMapPath`, `EnvironmentMapRotation 0`, and their own
  `WeatherMap` (`.../cloud_unique/<region>/<region>_01.png`), so in normal play the game always uses the
  physical-sky path, and the HDR GenCubeMap path is the portrait/UI/modelviewer path.

### 10.8 Viewer impact and what remains UNKNOWN

- **Finished skies (`UseAtmosphere` 0), checked in the exe and written 2026-12-27** (`rust/files/src/finished_sky_117.rs`; in use since,
  confirmed 2026-12-29 in our code: `daylight_117.rs` reads it):
  - PROVEN: with the table of the six sides (`0x145587c30`: direction, x and y of each) the flip `pos.yz = -pos.yz` only puts the upper
    and lower side right. For all six sides the picture is read at `u = frac(atan2(z,x) * 0.1591 + 0.5 + rotation)`,
    `v = asin(-y) * 0.3183 + 0.5`: the top of the picture is the zenith. The numbers are read from `sky.fx` at run time.
  - The cube is 256 wide with 8 levels (`0x1425f08a9`), filtered with 1024 rays and 4096 times the roughness (`0x1425f1c22`). `LightColor`
    is the light on the ground (`0x1425f0013`).
  - INFERRED: slot 23 at `0x1425f1a3e` makes the smaller levels, each the mean of four (`generate_mips.fx`, `0x14239c600`). **[Job 246, confirmed 2026-12-31: call at `0x1425f1a3e` `FF 90 B8 00 00 00` is virtual slot 23 (`+0xB8`) of the `TmpHDRITarget` texture/render-target object (`manager+0xa0`, loaded `0x1425f1817`; refute fix: `0x1425f1836` is call CreateReflectionMap `0x1422aa8e0`), after 6 face draws and before `ConvolveSpecularCube` `0x1425f1a90`; target function/vtable NOT FOUND (allocator `0x14a686520` protected); mipper/`generate_mips.fx` link stays INFERRED; 1-level `TmpSkyTarget` path makes no `+0xB8` call; see `docs/shared/fixes/rendering-and-materials.md` Job 246.]**
  - 13 of the 47 documents are without `GroundColorAmbient` and 46 without `MoonLight`: neither may be asked for there.
  - `portrait_light_eerie` names no picture (10.7 says all 47 do). What the game shows then: UNKNOWN; the viewer works a sky out and says so.

- **Viewer impact (engine rules vs `rust/files/src/daylight_117.rs`, `rust/app/src/shelf.rs`,
  `rust/app/src/daylight.rs`):**
  - The game does **not** fix light/reflections at noon per region: V+0x3c80 follows the game clock through
    CDaytimeManager/command 0x46 (interpolated) or 0x45 (direct); each change of sun/moon directions sets
    V+0x3cdd and rebuilds sky + clouds + specular cube + SH; ambient-area (province/region) and weather
    changes set V+0x3d08 (full, including LUTs) or V+0x3cdd (weather map blend / lightning) and are blended
    over time by 0x142518b60/0x142518d90; clouds are included in SkyCube and in AmbientRadianceSH (only
    AmbientRadianceClearSH is cloudless, for lighting the clouds). The viewer today calls
    `Day::read(..., hour=None)` for the normal view -> `daylight_117::read` uses `fraction =
    at.unwrap_or(0.5)` = noon, and only `--light <doc> [0..1]` supplies another hour; it recomputes when a
    document is read, not on a running game update. Its `daylight_117.rs` already builds the clouded cube and
    blurred reflection (`whole`/`shining`) when a WeatherMap exists, but there is no separate
    AmbientRadianceClearSH, no dirty-flag reuse, no lightning scheduler, no aurora strength computation
    (`manager+0x2c4` from Q+0xd6==3 / V+0x3c84) and no single pass dispatching sky.fx Moon/CMoon/SkyBoxStars/
    NorthernLights as 0x142485d40 does, and no `UseAtmosphere==0` EnvironmentMapPath -> TmpHDRITarget ->
    GenCubeMap/HDRILightBuffer path (47/101 shipped ambient documents) (WRONG, 2026-12-29: that path is there, `finished_sky_117.rs`); `StaticLightDir` handling is also
    absent (ATMOSPHERE §10.6).
  - To follow the game: keep V+0x3c80 (renderer day) from the shipped DayNightFeature/0x14f5fcc60 mapping
    or a scene-time command; recompute sun/moon and rebuild SkyCube + SH on V+0x3cdd; rebuild LUTs + all on
    V+0x3d08; use AmbientRadianceClearSH for cloud lighting and AmbientRadianceSH for surfaces; for
    UseAtmosphere==0 + EnvironmentMapPath build the 256x256x6 cube from the equirect HDR with
    cSkyMapRotationY = EnvironmentMapRotation and fill LightData.LgtDiffuse/LgtSky with LightColor.
- **Residual UNKNOWN (no plain-code writer/reader found; protected = >=0x1478ed000 not read):**
  - Protected bodies: ctor 0x14af36190 (all defaults: +0x120, +0x1f8, +0x2a0, +0x2d0, +0x2cc, +0x2d4,
    +0x2d5, +0x2b4); slot 27 parser 0x14af37f70; 0x14aa85090 (cbSkyGen binding/uniform upload helper);
    0x155c6eeb0 (value/random source at 0x1425f0592 and 0x142573705/0x142573740); 0x14adb3fd0 (direction
    helper); 0x155c8a530 (date/time struct); 0x14af8edb0 via 0x142604710 (GenCubeMap creator); 0x14a38c9d0
    (command 0x11b body); 0x14aa28ca0 (command 0x45 direct write).
  - Writers not found in plain code: manager+0x120 byte, +0x1f8 byte, +0x2b4 byte, +0x2d0/+0x2a0 values,
    +0x2cc override, +0x2d5 byte, cbSkyGen +0x294/+0x298 fields; weather state Q+0xd6 writer and enum
    semantics (values 3 and 4 only observed in 0x1425f0500 / 0x142564bd0).
  - How pass+0xac (manager+0x2c4 aurora strength) and pass+0xb0 (manager+0x2d5) reach the shaders of the
    "Sky Moon and Stars" pass (`0x142485d40`) and what `0x14aa85090` does with pass+0x10/+0x18; what the
    vt23 call on TmpHDRITarget at 0x1425f1a3e is (mip generation or barrier; INFERRED) and RHI semantics **[Job 246, confirmed 2026-12-31: it is slot `+0xB8` of the texture object's vtable (not the sky manager's table); what the target does remains INFERRED/UNKNOWN]**
    of wrapper vt2/vt47/vt51..; exact behaviour for UseAtmosphere==0 with empty EnvironmentMapPath (none
    shipped; not traced). Sky geometry techniques 0-3 are dispatched from 0x142485d40 as now proven in §10.4A.
  - Whether command 0x11b writes V+0xb38 only (immediate) or also V+0x98 directly (protected body); the
    evaluator roles V+0xb38 (held), V+0x15d8 (incoming) are proven from plain code.

## Shadows of clouds on what stands below (D27 f)

Read by drawing (Opus 5.6, Medium), 2026-12-31, in today's shipped shaders and `Anno117.exe`. Waits: our light of Anno 117; one
sees patches of light and shade wander over a building, as Anno 1800 has them already (`cloudy.rs`).

- **From the light document:** `ShadowCutoffHeight`, `CloudShadowIntensity` (day), `CloudShadowIntensityNgt` (night), `WeatherMap`.
- **Map of what the sun sees** (`csVolumetricShadow`, environment.fx), for each texel of the shadow map: a ray from the top of the clouds
  along the sun down to what the shadow map has there. Steps: first s = min(4, way / 64), then each s + 0.02 * (way so far); a
  sample in each at a random share; until the way is done, 256 samples or a sum of 5. Clouds count only on the first
  (top - `ShadowCutoffHeight`) / sun height of the way. cloud = exp(-sum(step * `SampleCloudDensity`(place, level 0))), fog likewise.
- **Smoothed** (`csBlurTransmittanceMap`): along x, then y: 0.227027 * middle + 0.316216 * (at +-1.384615 texels) + 0.070270 * (at +-3.230769).
- **In the light** (`GetShadow`, functions_shadow.fxh): shadow *= lerp(least, 1, clear). least = lerp(1 - night, 1 - day, t), each at
  least 0; t = smooth(p / 0.2) * smooth((1 - p) / 0.2) with p the share of the day that is over (`cTimeOfDay.z`), 0 at night. clear =
  1 - (1 - cloud * fog) near the camera; over the last 200 m of `cShadowMaxDistance` the weather map alone takes over:
  LinearStep(0, 0.5, its red where the ray to the sun meets `cCloudLayerHeight`).
- **No cloud shadow** in the pass for portraits (`GCF_PORTRAIT_PASS`), and none while `GCF_CLOUDS` is off.
- **How the clouds move** (`0x142571f40`, each frame; the scrolls stand at +0x130 to +0x14c): weather = frac((weather * w + dt * v) / w), w the width of the weather map (+0x164),
  v the way of the wind along x and z (+0x128, +0x12c); base noise += dt * (v + (+0x174) * wind), up (+0x174) * dt; curl the same with +0x170.
- **The wind** (`0x142573450`): v = 2 * strength * (cos a, sin a) in tiles a second (`0x1425734f7`, `0x142573507`); a = the document's angle + the
  scheduler's (+0x4c), strength = (gust + 1) * `WindStrength` + the scheduler's (+0x40), kept in 0..4. Width w = 1250 (0x449c4000 at
  `0x142570dd7`), (+0x170) = 0.75, (+0x174) = 0.1 (`0x142570d50`, `0x142570d5a`).
- **Open:** what the scheduler (+0x40, +0x4c) gives on an ordinary day.
