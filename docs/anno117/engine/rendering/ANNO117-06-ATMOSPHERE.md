# Anno 117 — physical atmosphere, sky and aerial perspective

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. The model](#1-the-model)
- [2. Document → constant mapping (proven)](#2-document--constant-mapping-proven)
- [3. Precomputation (computed, not loaded)](#3-precomputation-computed-not-loaded)
- [4. Light scale](#4-light-scale)
- [5. What is left out (and printed)](#5-what-is-left-out-and-printed)
- [6. Measured (2026-11-14)](#6-measured-2026-11-14)
- [7. DayNightFeature and `GameDaytimeToRendererDaytimeMapInfo` (installed exe, 2026-12-26)](#7-daynightfeature-and-gamedaytimetorendererdaytimemapinfo-installed-exe-2026-12-26)
- [8. DAYNIGHT_TRANSFORM random offset, fade and TimeSlice (117 installed exe, 2026-12-26)](#8-daynight_transform-random-offset-fade-and-timeslice-117-installed-exe-2026-12-26)
- [9. Which side of a building the sun lights (installed exe, 2026-12-27)](#9-which-side-of-a-building-the-sun-lights-installed-exe-2026-12-27)
- [10. MT_AMBIENT (id 23), the ambient document reader, AOIntensity and time of day (installed exe, 2026-12-27)](#10-mt_ambient-id-23-the-ambient-document-reader-aointensity-and-time-of-day-installed-exe-2026-12-27)
- [The step of the day (job 93, Anno 117, 2026-12-28, installed exe raw `code`/`short`)](#the-step-of-the-day-job-93-anno-117-2026-12-28-installed-exe-raw-codeshort)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/files/src/daylight_117.rs`, `rust/files/src/sky_cube_117.rs`.

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> Brought over on 2026-12-25 from `IslandEditor-Old/Old docs/anno117/06-ATMOSPHERE.md`. Older than the engine maps: a lead, to be proven in the exe or the shipped files before it is used.

Status: implemented for the sun+sky path and for the aerial perspective of every surface.
Moon, star light, the distant-scatter boost, the minimum-sky clamp, the sun disc and the sky's SH
convolution remain unimplemented and are printed by `PhysicalAtmosphere.Report()` on every run.

Code:

| layer | file |
|---|---|
| model, document mapping, LUTs (CPU), report | `src\IslandEditor.Viewer\Environment\PhysicalAtmosphere.cs`, `.Document.cs` |
| GPU port (both halves) | `src\IslandEditor.Viewer\Shaders\PhysicalAtmosphere.hlsl` |
| DXC compile (+ the multisampled depth variant) | `src\IslandEditor.Viewer\Passes\PhysicalAtmosphereShader.cs` |
| sky pass | `src\IslandEditor.Viewer\Passes\PhysicalSkyPass.cs` |
| aerial perspective | `src\IslandEditor.Viewer\Passes\AerialPerspectivePass.cs` |
| LUT upload | `src\IslandEditor.Viewer\Passes\LutUpload.cs` |

Wiring: `Dx12Viewer.PostEffects.CreateSky` → `CreatePhysicalSky` (117 branch, chosen by the document
carrying `<PhysicalAtmosphere>`, never by the profile); `Dx12Viewer.Frame.RecordFrame` draws the sky
after the opaque phase (engine sub-pass "Sky (after opaque)") and the aerial perspective after the
MSAA resolve, before eye adaptation; `Dx12Viewer.Reflection.RecordReflectionPass` also draws the sky
into `RT_REFLECTION_MAP_COLOR` so the sea reflects the sky instead of 1800's neutral scattering.

## 1. The model

`include/functions_atmosphere.fxh:127-189` `SampleAtmosphere` — Rayleigh, Mie and ozone single
scattering, with the sun's transmittance from the transmittance LUT and the multi-scatter term from
the multi-scatter LUT. Two consumers:

| consumer | shipped code | port |
|---|---|---|
| sky | `fx/sky.fx:853-927` `csComputeSky` | `PhysicalSkyPS` |
| every surface | `fx/environment.fx:3180-3194` `ComputeAtmosphereEnd` | `AerialPerspectivePS` |

`csComputeSky` integrates from `r = cAtmosphereRadiusBottom + GROUND_HEIGHT` (ground, `:791`) along
the view direction; `ComputeAtmosphereEnd` integrates from `r0 = cAtmosphereRadiusBottom + ro.y` to
the pixel's depth. Both use `IntegrateStep` (`functions_volumetric.fxh:75-105`) with
`BETTER_SCATTER_INTEGRATION`.

The sun's light is `cAtmosphereSunIrradiance * LookupTransmittanceToSun(rd, muSd)`
(`functions_atmosphere.fxh:153-157`); the phases are
`3(1+ν²)/16π` (Rayleigh, `:67`) and `ComputeHGPhase(cAtmosphereMieG, ν)` (`:116-121`).

## 2. Document → constant mapping (proven)

`<PhysicalAtmosphere>` is read by the per-element (de)serializer **`0x1422f1ab0`** (728 B): each
element's name is a `LEA` of a shipped string and each target a `LEA [RBX+0xNN]`, so the block's
layout is read off the instructions.

| element | target | element | target |
|---|---|---|---|
| `SunIrradiance` | `+0x08` | `RayleighScaleHeight` | `+0x44` |
| `SunStrength` | `+0x14` | `RayleighStrength` | `+0x48` |
| `GroundAlbedo` | `+0x18` | `OzoneStrength` | `+0x58` |
| `MieScaleHeight` | `+0x2c` | `Scale` | `+0x64` |
| `MieG` | `+0x30` | `NearFadeDist` | `+0x68` |
| `MieStrength` | `+0x34` | `CustomScattering` | `+0x6c` |
| `RayleighScattering` | `+0x38` | `CustomHeight` | `+0x78` |
| | | `CustomAbsorption` | `+0x7c` |
| | | `CustomWidth` | `+0x88` |
| | | `CustomStrength` | `+0x8c` |

The block's constructor **`0x1422f19d0`** stores the defaults for the slots no element writes:
`RadiusBottom` 6,360,000 m (`+0x00`), `RadiusTop` 6,420,000 m (`+0x04`), ozone absorption
(0.65, 1.88, 0.085) (`+0x4c..+0x54`; the standard ozone cross-sections × 1e3, and the three floats
immediately before `<OzoneStrength>`, mirroring `cbAtmosphere`'s declaration), ozone peak 15,000 m /
width 25,000 m (`+0x5c/+0x60`; 15,000 = 0.25 × (RadiusTop − RadiusBottom), exactly the shader's
comment at `functions_atmosphere.fxh:84`), and Mie scattering/absorption 4.0/0.4 (`+0x24/+0x28`,
ratio 0.1).

The mapping of the block onto `cbAtmosphere` (`constants_atmosphere.fxh:30-68`) is **positional and
INFERRED**: the engine's CPU fill of that shared cbuffer was not traced. Each side is shipped
(the document field, or the exe's constructor default), so no value is invented.

INFERRED: `cAtmosphereSunIrradiance = <SunIrradiance> × <SunStrength>`. The block carries both and
the shader has one member; the shader multiplies it by the scattering and never by a strength of its
own, so the product is the only reading that consumes both.

`<Scale>` is applied in the `cbAtmosphere` fill below (`+0x64`, `[rbp+0x220]`). **`<NearFadeDist>` is used (E44,
PROVEN in the installed exe, 2026-12-26):**
- The block sits at `+0x1bc` of the view object `[[0x14746f610]+0x3dc8]` (0x1425ef9e0 sets
  `rbp = [[0x14746f610]+0x3dc8]` and reads the block at `rbp+0x1bc`; its `Scale` is `rbp+0x220`, so
  `NearFadeDist` = `rbp+0x224`).
- The environment/sky renderer object (vtable `0x145598ac8`, subobject `0x145598bb8`, constructor
  `0x142570cd0` called from `0x1422b5600`; loads `data/shaders/fx/environment.fx` at `0x142578994`)
  carries the seven `cbEnvironment` scatter-fade fields consecutively at `+0x2f8..+0x310`
  (`environment.fx:175-183` / cbuffer `+0x78..+0x90`). Constructor defaults (`0x142570e76..0x142570eb2`):
  `+0x2f8` 0.35 (`cScatterFadeSunY`), `+0x2fc` 0.1 (`SunYBlend`), `+0x300` -0.4 (`RayY`), `+0x304` 0.2
  (`RayYBlend`), `+0x308` 0.05 (`MinScatter`), `+0x30c` 100.0 (`cScatterFadeScatterDist`), `+0x310` 40.0
  (`ScatterBlendDist`). The two fields before them are `+0x2f0` 10000.0 and `+0x2f4` 2, matching
  `cVolumetricMaxDistance` and `cShadowCutoffHeight` (`cbEnvironment +0x70/+0x74`).
- The renderer's per-frame update `0x142571f40` (for a presented frame, byte `[ctx+0x3c0] != 0`) copies it
  every frame: `0x142571ff8..0x14257200e` loads `[[0x14746f610]+0x3dc8]+0x224` and stores it at
  `[env+0x30c]`, overwriting the 100.0 default with the document's `NearFadeDist`. Of the seven, only
  `+0x30c` is ever written after the constructor (no other writer found).
- Effect: `environment.fx:3083-3122` `AtmosphereScatteringFactor` uses `minScatterUntilDist =
  cScatterFadeScatterDist - 0.5*ScatterBlendDist` and `maxScatterFromDist = cScatterFadeScatterDist +
  0.5*ScatterBlendDist` for `scatterDist = LinearStep(min, max, distXZ)`, the fade between near-only
  scattering and full scattering by horizontal distance from the camera. So `NearFadeDist` is the
  horizontal distance in metres at which distant air reaches full scattering; only the haze of far
  things changes (the distant-scatter band stays `cAtmosphereDistantScatter*`).

### The fill of cbAtmosphere (installed Anno117.exe, 2026-12-25)

PROVEN, and it settles what is INFERRED or NOT APPLIED in section 2: `0x1425efb83` to `0x1425efd93` write `cbAtmosphere`
(at `rsi+0x150`) from the block of a document (at `rbp+0x1bc`).

* Every length is divided by `Scale` (`+0x64`, `[rbp+0x220]`): both radii, all scale heights, the ozone's and the custom
  layer's height and width. Every strength is multiplied by it: Mie, Rayleigh, ozone, custom layer.
* `cAtmosphereSunIrradiance` = `SunIrradiance` x `SunStrength` (`0x1425efb83` to `0x1425efbb3`).
* `cAtmosphereOzonePeak` = `+0x60` / Scale (`0x1425efcf3`), 25,000 m; `cAtmosphereOzoneWidth` = `+0x5c` / Scale
  (`0x1425efcdb`), 15,000 m. Section 2 has the two the other way round.
* The defaults are written at `0x14a3bbd9e` (the constructor in this build); the block's reader is `0x1422f4070`.

The Scale matters to the shaders: `IntegrateStep` leaves out steps with an extinction under 0.00001 per unit, and
`csComputeSky` starts with steps of 10 units. In metres nearly all of the upper air would be left out.

## 3. Precomputation (computed, not loaded)

The engine creates the transmittance and multi-scatter LUTs at run time (`fx/sky.fx:556-606`,
`:647-776`); no shipped file carries a texel. The viewer computes both on the CPU from the same
document with the same algorithms and uploads them as `R32G32B32A32_FLOAT` textures:

* transmittance 256×64 (256 optical-depth steps per texel);
* multi-scatter 32×32 (64 Hammersley directions × 8-32 ray steps, geometric series `l2/(1-fms)`).

Both sizes are **viewer choices** — no shipped file states the engine's. `MultiscatUVFromRMuS`
(`functions_atmosphere.fxh:264-272`) normalises by the transmittance LUT's dimensions even though it
addresses the multi-scatter LUT; this port normalises each LUT by its own size and prints the
deviation.

## 4. Light scale

`<LightColor>`/π stays the sun's `cLgtDiffuse` (see `Environment/AmbientSettings.cs`
`SunDiffuseShare`). The shipped path instead derives that light from the atmosphere —
`sky.fx:810-824` `cLightBuffer[0].LgtDiffuse = 1/π · transmittance · cAtmosphereSunIrradiance ·
sunStrength` — which for `amb_celtic_01` is (4.259, 3.893, 3.469) against the document's
(1.336, 1.145, 1.018). The model's transmittance is used inside the sky and the aerial perspective,
where it belongs physically; switching the surface light would change every island's exposure, and
the exe's transfer of the field into `cLightBuffer[0]` was not read, so the measured mapping wins
and the difference is printed.

## 5. What is left out (and printed)

* `cAtmosphereMoonStrength`/`cAtmosphereMoonScatterFactor` and the `ASF_MOON` path
  (`functions_atmosphere.fxh:108-122`, `159-178`): the viewer has no moon light; `cDayNight.w` is
  0, which is the factor that would gate the term.
* `ATMOSPHERE_STAR_LIGHT` / the night sky box.
* `cAtmosphereDistantScatter*` (`fx/environment.fx:3112-3119`).
* `cMinimumSkyLight` (`cbSkyGen`, `fx/sky.fx:47`) — a sky-generation parameter in no shipped
  document, so the minimum-brightness clamp (`:916-923`) is skipped.
* The sun disc (`AddSunDiskLight`, `fx/environment.fx:3198-3223`) and the sky's SH convolution
  (`ConvolveSkyIrradiance`, `fx/sky.fx:944-1156`), so `AmbientRadianceSH` still has no producer.
* `<AmbientLightFactorOcean>` (117 water ambient) — no consumer in this build's water shader.

## 6. Measured (2026-11-14)

`celtic_island_medium_01`, `amb_celtic_01.xml`, 640×360 and 1280×720, `--scene-time 100`:

| | 640×360 | 1280×720 |
|---|---|---|
| frame mean (whole) | (77.7, 79.4, 78.0), luma 78.9 | (77.7, 79.5, 78.0), luma 79.0 |
| top band mean (sky/sea above the island) | (79.6, 86.4, 91.6) | (79.6, 86.4, 91.6) |
| island pixels, luma | 74.8 → 77.5 (same snapshot, edits reverted/not) | 74.83 → 77.47, mean abs delta 2.64 |
| non-clear | 100 % (was 87 %) | 100 % (was 54 %) |
| MD5 (repo `bin\Debug` build, 15:46) | `106206E0CF6871220484B855B8D6482B` | `8FDC4569462262F438164192B44DD79F` |
| MD5 (my edits only, same snapshot) | | new `5E03AE52FAF0BF7A2CE0AB630DBB29E9`, reverted `53F3EB2FAB3DA2FC251AB8DA1D0ADE41` |

`<LightColor>` is (4.197, 3.597, 3.198) and the model's horizon in-scatter is (1.10, 1.37, 1.74)
linear — a blue-white horizon well below the sun's radiance, which is the expected ratio for single
scattering.

The island's own pixels move by +3.6 % (mean abs delta 2.64 of 255) and that is the aerial
perspective: `PhysicalAtmosphere.Aerial` prints transmittance 0.986/0.983/0.978 and in-scatter
0.015/0.022/0.038 over 300 m, i.e. the air between the eye and the far side of the island, which is
what the model implies at this scale. Nothing else in the island's shading changed.

The visible background of the default framing (`--pitch 0.875`, i.e. 34-66° down) is the **sea**, not
the sky: the ocean is unbounded and covers the whole frame, and before this work it shaded to black
because the water's stand-in for the sky cube is 1800's scattering function with a neutral
`cbScattering`. With the sky in `RT_REFLECTION_MAP_COLOR` and the aerial-perspective pass over the
result, that region is now the sky's own radiance. At `--pitch 0.45` the sky itself is visible and
fills the frame above the horizon ((97.7, 122.2, 159.4) in the top band, MD5
`9A327E3B3CD63A73E624C21DBCE5841D`).

Two more islands, 640×360: `celtic_island_3rdparty_trader_01` (81.0 mean luma, `F6306A6773B614B0B2B03F00D1345863`),
`celtic_island_deco_08` (78.4, `7D75432DEC6DB21DA09B8459B2C08273`),
`celtic_island_large_01` (79.9, `B1178D2C9CBCF17982401BBDDB6D887F`).
`celtic_island_campaign_deco_01` names `pbr_wetlands_rain_light_cold_02.xml`, which this build does
not resolve (its own loader reports the same for the water plane), so that island has no sky, no sea
and no document — unchanged by this work and reported as a document-resolution gap.

1800 neutrality, `campaign_moderate_player01_01` 1280×720 `--scene-time 100 --no-props`, both builds
`--no-incremental` from one snapshot (`%TEMP%\opencode\neutral-{new,rev}`): MD5
`6FC06C5BD0809ADE3919E683C7BED9B2` both ways.

Diagnostic A/B arms (not rendering options, each prints what it replaced):
`ISLAND_117_SUN_STRENGTH`, `ISLAND_117_MIE_STRENGTH`. `15 → 30` moves the frame mean 78.9 → 96.0
(MD5 `2A83D242F302EBF597F0C76D547E04A0`); `MieStrength 1e-5 → 1e-3` drives the sun's transmittance to
~0 and the frame mean to 59.5 (MD5 `F6795FD4CC0F03EE21D4C3575F4D8939`), which also shows the aerial
perspective reaching the terrain (island luma 80.5 → 59.4).

## 7. DayNightFeature and `GameDaytimeToRendererDaytimeMapInfo` (installed exe, 2026-12-26)

The symbol is used at `0x142b31d50` (the `DayNightFeature` reader) and `0x14cdc5c00` (its second
table/default reader). `anno_research 117 schema 0x142b31d50` gives the element names and offsets:
`DefaultStartTime` at +0x10; `FixTimes` with `Time`, `Icon`, `InfoTip`; `DayCycleDuration` at +0x48;
`NightTimespans` (`BeginSunrise`, `EndSunrise`, `BeginSunset`, `EndSunset`); `SunriseBackground` +0x60,
`DayBackground` +0x64, `SunsetBackground` +0x68, `NightBackground` +0x6c; and the six numbers of
`GameDaytimeToRendererDaytimeMapInfo` at **+0x70..+0x84**, in this order:

| field | offset |
|---|---:|
| GametimeSunriseStart | +0x70 |
| GametimeSunriseEnd | +0x74 |
| GametimeSunsetStart | +0x78 |
| GametimeSunsetEnd | +0x7c |
| RendertimeSunriseStart | +0x80 |
| RenderertimeSunsetStart | +0x84 |

The code at `0x142b320a2..0x142b320e0` copies the six values one by one into `r12+0x70..0x84` from
either a parent at `r15+0x70` or the fallback returned by `0x142b31860`; if the tag is present it then
calls the field reader `0x14cdc3e50` (`0x142b31760`). `TimeInterpolationFactor` follows at +0x88.

**Runtime init.** `0x14f600290` looks up the `DayNightFeature` asset by GUID `22D4Fh` (142671; the same
GUID as in the shipped 117 `assets.xml`) through `[0x14746F648]`, calls `0x1429fffd0` for the runtime
record, and fills CDaytimeManager: `[mgr+0x48] = 24 / (DayCycleDuration / 100)` (`0x14f6002c4`..`0x14f6002f9`;
the signed magic `0A3D70A3D70A3D70Bh` is the division by 100), `[mgr+0x44] = DefaultStartTime`
(`0x14f60032e`), and the six map values `[feature+0x70..+0x84]` into `[mgr+0x54..+0x68]`
(`0x14f6002fe..0x14f60032b`). `0x14f600290` is called at `0x14348c1e1` from `0x14348c1e0`.

**Game hour -> renderer day (`0x14f5fcc60`, through the 6-byte jump `0x14348c0c0` **[Job 184, WRONG, 2026-12-29: it is a 5-byte near jmp at `0x14348c0c0`: `E9 9B 0B 17 0C` (`jmp 0x14f5fcc60`); `about` shows 7 bytes only because `8A CC mov cl,ah` follows at `0x14348c0c5`; see ANNO117-OBJECT-CONDITION-BITS.md "Job 184".]**, called at
`0x14348bfb4` inside the `CDaytimeManager` setter `0x14348bd00`).** With a..d =
GametimeSunriseStart/End, GametimeSunsetStart/End and rs/ss = RendertimeSunriseStart,
RenderertimeSunsetStart (the six floats now at `mgr+0x54..0x68`), input `t` in xmm1:

| game hour t | from | to |
|---|---:|---:|
| t < a | 0 | rs |
| a <= t <= b | rs | rs + b - a |
| b < t <= c | rs + b - a | ss |
| c < t <= d | ss | ss + d - c |
| t > d | ss + d - c | 24 |

For each segment `u = clamp((t - start) / (end - start), 0, 1)`; the result is
`fmod((1-u)*from + u*to, 24)`, plus 24 if negative, then divided by **24**. So the function returns a
normalized renderer day in [0,1), not hours. **[Job 184, confirmed 2026-12-29: map table/formula/branch addresses `0x14f5fcc60..0x14f5fcd79` confirmed; see "Job 184".]** Branch addresses: t < a at `0x14f5fcc85`; a..b at
`0x14f5fcc9d..0x14f5fccbb`; b..c at `0x14f5fccc1..0x14f5fcce0`; c..d at `0x14f5fcce7..0x14f5fcd0e`;
else `0x14f5fcd10..0x14f5fcd22`; interpolation and wrap `0x14f5fcd26..0x14f5fcd75`.

**Shipped 117 values** (`assets.xml`, asset 142671 `DayNightFeature`, read 2026-12-26): **[Job 184, confirmed 2026-12-29: values and hour-13 check (`11.5/24=0.4791667`) confirmed; hour 23 -> 22/24=0.9166667; see "Job 184".]**
DefaultStartTime 18; DayCycleDuration 1,440,000; GametimeSunriseStart/End 6/8; GametimeSunsetStart/End
18/21; RendertimeSunriseStart 6; RenderertimeSunsetStart 15; TimeInterpolationFactor 4. So game hour
13 lies in [8,18]: u = (13-8)/(18-8)=0.5, renderer hour = 8 + 0.5*(15-8)=11.5, and the function returns
11.5/24 = 0.4791667. This is the 117 counterpart of the Anno 1800 rule in
`docs/anno1800/engine/rendering/ANNO1800-WATER-ENGINE-MAP.md`, but every value above was read in
Anno 117's own exe and `assets.xml`.

**Period, progress and daylight (`0x14348c290`).** **[Job 184, confirmed 2026-12-29: spans/arms/table/defaults `1, 0.5f, 1.0f` at `0x14348c2bf/2cd/2d8` confirmed; calling convention corrected at line 284-285 above; see "Job 184".]** The reader writes `NightTimespans` at `+0x50..+0x5c`;
`0x142b31630` shows the order: BeginSunrise +0x50 (s0), EndSunrise +0x54 (s1), BeginSunset +0x58 (s2),
EndSunset +0x5c (s3). `0x14348c290` (called from `0x14348bd00` at `0x14348be38`/`0x14348be54`) takes
the manager and hour `H` and returns three outputs: a word period, a float progress and a float daylight. **[Job 184, WRONG calling convention, 2026-12-29: it takes no manager argument (rcx not read); `xmm0`=hour H, `rdx`=&period word, `r8`=&progress f32, `r9`=&daylight f32; it looks up asset 142671 itself via `[0x14746F648]`; outputs written through pointers, no return value. Also called at `0x14348bd80`, `0x14348ba7e`, `0x14f5f1804`, `0x14f5f197a` besides `0x14348be38/54`; see "Job 184".]**
At `0x14348c305..0x14348c43f` each of s0, s1, s2, s3 and H is wrapped into [0,24) with `fmodf(…,24)`;
s1, s2, s3 get +24 when below s0, and H gets +24 when below s0. Then:

| condition | period | progress | daylight |
|---|---:|---|---:|
| H < s1 | 0 (Sunrise) | `(H-s0)/(s1-s0)` | progress |
| s1 <= H < s2 | 1 (Day) | `(H-s1)/(s2-s1)` | 1 |
| s2 <= H < s3 | 2 (Sunset) | `(H-s2)/(s3-s2)` | `1-progress` |
| s3 <= H <= s0+24 | 3 (Night) | `(H-s3)/(s0+24-s3)` | 0 |

Checked in the exe by Claude, 2026-12-26: the table is right; when the asset is missing the answers stay 1 (Day), 0.5 and 1 (`0x14348c2bf` to `0x14348c2d8`).
Each progress is clamped to [0,1] **[Job 184, confirmed 2026-12-29; s0..s3 = 2.4, 7.2, 19.8, 22.8 confirmed; see "Job 184".]** (`0x14348c460..0x14348c464`, and same in each arm). The shipped 117
asset 142671 (checked in `data/base/config/export/assets.xml`) gives BeginSunset 19.8 and EndSunset 22.8
and names no BeginSunrise/EndSunrise. What an asset does not say comes from the defaults of its properties:
`properties.xml`, DefaultValues/DayNightFeature/NightTimespans, has BeginSunrise 2.4 and EndSunrise 7.2 (line 4522;
the group is the one that this property stands in, not one of animals only). So s0..s3 = 2.4, 7.2, 19.8, 22.8:
Night until 2.4, Sunrise to 7.2, Day to 19.8, Sunset to 22.8 (corrected 2026-12-26; an earlier version said that there
is no Sunrise). The shipped 1800 asset 142671 and its `properties.xml` say the same four; 1800 FixTimes are Dawn 5.68, Day 13, Dusk 21 and its DayCycleDuration/map are 1,440,000 and
6/8/18/21, 6/15, all checked in `data/config/export/main/asset/assets.xml`.

## 8. DAYNIGHT_TRANSFORM random offset, fade and TimeSlice (117 installed exe, 2026-12-26)

- **Reader** `0x14a4c9370` (called through vtable thunk `0x142327b20`): `Conditions` at transform
  `+0x18`, `FadeTime` float at `+0x20`, `ApplyRandomOffset` byte at `+0x24`, `TimeSlice` byte at
  `+0x25`.
- **Runtime** `0x142327820` (called at `0x14232772e` by `0x1423276f0` and at `0x142327a10` by
  `0x142327a00`). Input wrapper `rcx`; transform object `r11 = [rcx+0x10]`.
  - `ApplyRandomOffset` (`cmp byte [r11+0x24],0` at `0x14232783a`, `je 0x142327898`):
    `rax = [rcx+8]` (owner pointer), `id = dword [rax+8]`; `id &= 0x3ff`
    (`0x142327853`); convert to float, divide by `571.299988` (`0x14632458C`), floor with
    `vroundss xmm1,xmm1(0),xmm2,1` and subtract to get `frac` (`0x14232787a..0x14232788c`),
    multiply by `0.0500000007` (`0x14632388C`) -> `rand` in `[0, 0.05)`; if the byte is 0,
    `rand = 0`. So the id is **not** the transform but `[[wrapper+8]+8]`, the same two-pointer
    owner chain as 1800 (`0x141C9C457..0x141C9C49C` uses the same constants).
  - `TimeSlice` switch (`movzx eax,byte [r11+0x25]` at `0x1423278b1`, jump table `0x1423279e8`,
    cases 0..5 at `0x1423278da/8f0/8fe/90c/922/930`; >5 keeps r8b=1): cases 0 and 3 test
    `envTime >= 1 - rand` (`env+0x3C9C` and `env+0x3C94`, `env=[[0x14746F610]+0x3DC8]`), cases
    1/2/4/5 test `envTime > rand` (`+0x3C9C/+0x3C98/+0x3C94/+0x3C90`).
  - `FadeTime`/fade tail (`0x142327944..0x1423279e4`): `FadeTime = [r11+0x20]`, progress
    `[wrapper+0x20]`, frame counter `[ctx+0x338]`, `dt = [env+0x34]/1000.0`
    (`0x1463245BC`), moving progress to 1 or 0 by `dt / FadeTime` and writing the last frame to
    wrapper`+0x24`. The same routine is the 117 gate family named in E9; its transform width
    is that of `ApplyRandomOffset` and `TimeSlice`.

## 9. Which side of a building the sun lights (installed exe, 2026-12-27)

The older note's address of the sun's turn (0x1422AFFA0) is of an older build; today it is 0x142475490.

- The scene's flags at +0x28, bit 2, choose (PROVEN: 0x142475515 and 0x14247525e). The words "Fix Sun Position" and an
  option `FixSunPosition` (0x14442b390) are there, and the game writes `LightBoundToCamera` into its `engine.ini`, but
  that name is no plain text in the exe. The bit reaches the shaders as `GCF_BOUND_LIGHT` (0x142565bab puts it into the
  flags at +0x124), whose remark in functions_water.fxh calls it "light-bound-to-camera". That the option sets the
  bit is INFERRED; the default is UNKNOWN.
- Bit clear: the sun's and moon's way is turned by `CamYRotOffset2 + 3π/4` (0x14247551f, 0x142475527). That is what
  `daylight_117.rs` does.
- Bit set: that turn is left out, and the light (+0x3cc4) and a second vector (+0x3cd0) are turned by `atan2 of the
  camera - atan2 of the light + CamYRotOffset2` (+0x288; 0x142475278 to 0x14247535b). So `3π/4` is the camera's standard
  direction, and the light keeps one side of the camera at every hour. The sun's and moon's own directions (+0x3cac,
  +0x3cb8) are not turned so. 0x1425845d0 copies them, the turned light and the bit itself (`(flags >> 1) & 1`, to
  +0x98) into its own object, and 0x142564bd0 hands them on: `cLgtDirection` and `cLgtDirectionUncapped` turned,
  `cSunDirection` and `cMoonDirection` as they are. sky.fx:453 lights the sky by `cSunDirection` and, for the moon, by
  `cLgtDirectionUncapped`. So by day the sky stands still while the light goes with the camera, and at the angle that
  has neither `CamYRotOffset2` nor `3π/4`; by night its moonlight goes along (PROVEN).
- Water then takes its light from the right of the camera, as in Anno 1800 but read from this game's own shader
  (`GetWaterSunDirectionWS`).
- `CamYRotOffset2`: amb_celtic_01 55 degrees (a wall that faces the camera gets 0.57 of the light), amb_egypt_01 114 and
  amb_roman_01 -140 (such a wall gets none). So binding the sun does not light the fronts of Rome and Egypt.

**A placed object's turn (PROVEN).** One angle in radians, a float at object +0xa8, beside its place at +0x9c..+0xa4
(`SetPositionAndDirection` 0x143384300; stored at 0x143383d6e). 0x142266620 makes one of eight directions of it,
in steps of 45 degrees. How it becomes the object's matrix was not followed.

**In our program:** as the table in `docs/anno1800/engine/rendering/ANNO1800-LIGHTING-MAP.md`, section I, with one
difference: this game's sky pictures are not turned out of the sun (`light.rs::sky_turn` gives none), so a quarter turn
has to be put in there too.

"Fix Sun Position" is in the project since v0.0.10 (2026-12-27), in the same places as for Anno
1800. Not exact: at dusk, when sun and moon both light the sky, ours turns whole with the one that is the light, and the
clouds in the mirrored sky were lit from the unturned light. What a quarter turn leaves out, and the sea, stand there too.

## 10. MT_AMBIENT (id 23), the ambient document reader, AOIntensity and time of day (installed exe, 2026-12-27)

All addresses are the installed `Anno117.exe`. Nothing at or above `0x1478ed000` was read; such callers/callees are
named as protected and their contents are UNKNOWN.

### 10.1 MT_AMBIENT manager (id 23) — PROVEN

It is **not** the `amb_*.xml` document holder (the old row's "link between manager and reader" is withdrawn):

- **Factory:** common factory `0x1422b5600`; id `0x17` (23) is the case at `0x1422b58a9`. The jump table at
  `0x1422b6244` has entry 23 at `0x1422b62a0` = `A9 58 2B 02` (image offset `0x022b58a9`). The case allocates
  `0x70` bytes (`0x1422b58a9 B9 70 00 00 00`, `call 0x144f1cbf0`) and initializes inline: `+8/+0x10/+0x18 = 0`
  (helper vector), primary vtable `0x14558f320` at `+0` (`0x1422b58c3 48 8D 0D 56 9A 2D 03`), secondary vtable
  `0x14558f2e8` at `+0x20` (`0x1422b58cd 48 8D 0D 14 9A 2D 03`), global **`0x1472e7208`** = object
  (`0x1422b58d8 48 89 05 29 19 03 05`), `+0x28/+0x30 = 0`, word `+0x38 = 0`, `+0x40..+0x5f = 0`,
  `+0x60..+0x6f = 0`.
- **Vtable `0x14558f320` (29 slots):** slot 0 `0x142525f70` destructor (clears global `0x1472e7208`, restores base
  vtable `0x145597f38` and secondary `0x14558f2e8`, destroys vector `+8`); slot 4 (`+0x20`) `0x142525fd0` →
  `0x142526020` releases the eight GPU handles at `+0x28`, `+0x30`, `+0x40`, `+0x48`, `+0x50`, `+0x58`, `+0x60`,
  `+0x68` through device singleton `[0x1472e7300]` (device vtable `+0x138` for `+0x28`, `+0x118` for the rest:
  `0x142526042 FF 90 38 01 00 00` vs `0x14252605f FF 90 18 01 00 00`); slot 18
  (`+0x90`) `0x142525fe0` is the shared PRERENDER helper walk (walks vector `+8..+0x10`, calls element vtable `+0x18`;
  empty at construction); slots 19/20 (`+0x98/+0xa0`) are generic vector destructor helpers `0x142392570` / `0x14238afc0`;
  slots 24/25 (`+0xc0/+0xc8`) generic vector add/remove `0x14258a5b0` / `0x14258a610`; all other slots are `ret`
  (`0x140394bf0`: `C2 00 00`) or `xor eax,eax; ret` (`0x140394c00`: `33 C0 C3`).
- **What plain code does with it:** `refs 0x1472e7208` has only 4 sites: the factory store, the destructor clear
  (`0x142525f81`), and the two render-command leaves below. The resource slot **`+0x30`** holds a lazily loaded
  cubemap texture:
  - Render command **292 (`0x124`)** at `0x1422c76a0` calls leaf `0x1422eceb0` (`E9 7B 92 23 00` → `0x142526130`).
    `0x142526167` tests `[manager+0x30] != 0`; the function builds a 128-byte DDS header (magic `0x20534444`,
    256×256, values at `0x142526256..0x1425262d3`), opens `data/base/graphics/effects/sky/dynamic_cubemap.dds`
    (string `0x14558daf0`), locks/writes 6 faces × 8 mip levels through texture vtable slots 21/22
    (`0x1425263ec..0x142526453`), and closes the file stream.
  - Render command **293 (`0x125`)** at `0x1422c76af` calls leaf `0x1422ecec0` → `0x1425264d0(manager, ...)`: if byte
    `[manager+0x38]` is 0, releases `[manager+0x30]` (`0x1425264f6 device vt+0x118`), loads
    `dynamic_cubemap.dds` with `0x142603cb0(device, path, desc, 3)` (`0x142526569`) into `[manager+0x30]`
    (`0x14252656e 48 89 43 30`) and sets `[manager+0x38] = 1` (`0x142526572 C6 43 38 01`).
  - The shipped `maindata` holds no `dynamic_cubemap.dds` (`117 files ... dynamic_cubemap` = 0). What sets the other
    handles (`+0x28`, `+0x40..+0x68`) is **UNKNOWN** (no writer found in plain code); `+0x28` is released through a
    different device slot than `+0x30..+0x68`.

### 10.2 The ambient document loading chain — PROVEN

- **Folder scan `0x142420500`** (called from `0x142dca858` in `0x142dca820`, slot 0 of the data table
  `0x1456e62e0`): builds `data/base/config/engine/ambientsettings/` (`0x145584530`, `0x142420538`), wildcard
  `%ls/*.xml` (`0x1455845d0`, `0x1424205f4`), lists files with `0x1482ef4b0` (protected, not read), and calls
  `0x1424207e0` per file (`0x142420638`). With arg2 true it also scans `test_data/base/ambientsettings/`
  (`0x145584590`, `0x142420664`, call at `0x142420736`).
- **One document `0x1424207e0`:** parses root `AmbientArea` (`0x1455845e8`), reads `Name` (`0x14543f9a8`), allocates
  a **0xAB0-byte record** (`0x14242128f B9 B0 0A 00 00`, `0x142421294 call 0x144f1cbf0`), calls the jump thunk
  `0x14244fd50` (`E9 ...` → protected `0x14a986a70`; record initialization, not read), inserts the returned record
  pointer into the map at loader `+0x40` (`0x1424212b4/0x1424212b9`), then calls thunk `0x1422f7100` (5-byte jump
  `E9 5B 2F 0D 08` → protected `0x14a3ca060`) with `(record, XML node)` (`0x1424212c3`). That protected wrapper
  calls the Info reader **`0x1422f5d20(record, node)`** (sole call site `0x14a3ca0a4` in `0x14a3ca060`).
  Tag metadata for the protected wrapper: it reads `Info`, `Position`, `RadiusInner` (`0x14042e8e0` into
  `record+0xaa8`), `RadiusOuter` (`record+0xaac`) — the wrapper body was not read (protected).
- **Record layout:** `0xAB0` bytes = the `0xAA0`-byte environment sample (`record+0x00..+0xa9f`; all Info fields read by
  `0x1422f5d20`) plus `Position.x/+0xaa0`, `Position.y/+0xaa4` (qword), `RadiusInner/+0xaa8`, `RadiusOuter/+0xaac`
  (proven by the weight evaluator `0x142518d90` at `0x142519153..0x1425191d4` and by `0x1422ece60` writing
  `[record+0xAA0]` qword; `0x142519153` reads `[sample+0xaa0]`, `[+0xaa4]`, `[+0xaa8]`, `[+0xaac]`).
- **Shipped files (101):** `AOIntensity` 100, `SunAO` 101, `SpecOcclusionIntensity` 100, `MinSunElevation` 100,
  `MaxSunElevation` 100, `StaticLightDir` 100, `SunDirection` 100, `MoonDirection` 100, `Position`/`RadiusInner`/
  `RadiusOuter` 101 each, `WindStrength` 101, `Exposure` 100, `UseAtmosphere` 99, `AmbientLightFactor` 97,
  `AmbientLightFactorOcean` 70, `BloomThreshold` 10. `AOIntensity` values: 36× `0.8`, 14× `1` + 10× `1.000000`,
  13× `0.999` + 12× `0.999000`, 4× `0.648` + 2× `0.648000`, 4× `0.801` + 2× `0.801000`, 2× `0.800000`, 1× `0.747000`,
  and 1 file missing it: `bob_sreenshots_back.xml` (the sole legacy-shaped file). Samples: `amb_roman_01`/`amb_egypt_01`
  AO 0.8, `amb_celtic_01` 0.999; Min/MaxSunElevation -0.2/0.644444, StaticLightDir 0, Position (0,0), radii 50/100.
- **Defaults:** the field readers only overwrite the destination when the tag exists (`0x14042e8e0` missing path
  `0x14042ea59 call 0x14042b640(v2,0)` and return; `0x1404fbe60` missing path `0x1404fbf4b`; `0x140400350`
  missing path `0x140400487`). The record's initial defaults come from the protected initializer
  `0x14244fd50` → `0x14a986a70` and are **UNKNOWN** here (not read). One default is proven elsewhere:
  `BloomThreshold` missing keeps 2.0 (`0x14a3be180`, `shared/fixes/rendering-and-materials.md`, the bloom section).
  When `PhysicalAtmosphere` is absent, `0x1422f5d20` copies the default block from protected `0x14a3bbd70`
  (`0x1422f60ba..0x1422f60f5`); defaults of its fields are documented in §2 (constructor address in protected code).

### 10.3 Reader `0x1422f5d20` — tag → field map (PROVEN; `short` dump of the whole function)

Calling convention: `arg1` = 0xAB0 record, `arg2` = XML node. Four value readers do the actual stores:
bool/byte `0x140400350`; colour/float3 `0x1404fbe60`; float `0x14042e8e0`; wide string `0x1404004d0` copied with
`0x1451e6510` into 0xFE-byte buffers (length cap 254 bytes: `t = len*2+2; min(t,254)`).

**Weather fields of the same reader, the seasons, the volcano `EnvironmentEffectType2`, `globals.xml` weather, the weather map and what moves clouds/fog/lightning/wind over time (2026-12-30):** `docs/shared/fixes/particles-and-effects.md` heading `## Job 225` (Anno 117 section, below `0x1478ed000` only; old leads marked there).

| tag | offset in record | reader / note |
|---|---:|---|
| `StaticLightDir` | +0x1c8 | bool `0x140400350` (bytes at `0x1422f5d54..0x1422f5d7b`) |
| `UseAtmosphere` | +0x00 | bool |
| `SunDirection` | +0x1cc | colour/vec3 `0x1404fbe60` |
| `LightColor` | +0x108 | colour/vec3 |
| `MoonDirection` | +0x1d8 | colour/vec3 |
| `MoonLight` | +0x114 | colour/vec3 |
| `MoonSkyStrength` | +0x120 | float |
| `EnvironmentMapPath` | +0x02 | wide string |
| `EnvironmentMapRotation` | +0x104 | float |
| `MinSunElevation` | +0x1e4 | float |
| `MaxSunElevation` | +0x1e8 | float |
| `CamYRotOffset` | +0x1ec | float |
| `CamYRotOffset2` | +0x1f0 | float |
| `SunAO` | +0x1f4 | float |
| **`AOIntensity`** | **+0x1f8** | float (`0x1422f5f20` tag ptr, `0x1422f5f25` len 0x0B, `0x1422f5f2e 4C 8D 86 F8 01 00 00`, `0x1422f5f3d call 0x14042e8e0`) |
| `SpecOcclusionIntensity` | +0x1fc | float |
| `AmbientLightFactor` | +0x1c0 | float |
| `AmbientLightFactorOcean` | +0x1c4 | float |
| `GroundColorAmbient` | +0x1b4 | colour/vec3 |
| `PhysicalAtmosphere` | +0x124 | sub-reader `0x1422f4070`, 0x80-byte block (absent: default copy, above) |
| `WindStrength` | +0x378 | float |
| `RainParticles` | +0x37c | bool |
| `RainWetness` | +0x37d | bool |
| `Water` | +0x380 | protected sub-reader `0x14a3bb7d0` (not read; water block) |
| `PostBlur` | +0x410 | float |
| `Exposure` | +0x414 | float |
| `ToneMappingEnabled` | +0x418 | bool |
| `ToneMappingMaxLinear` | +0x41c | float |
| `ToneMappingWhite` | +0x420 | float |
| `BloomThreshold` | +0x424 | float |
| `BloomBrightness` | +0x428 | float |
| `GlowBrightness` | +0x42c | float |
| `NightGlowBrightness` | +0x430 | float |
| `RainGust` | +0x200 | float |
| `Snow` | +0x204 | float |
| `SnowInfo` | +0x208 | sub-reader `0x1422f4720` |
| `SnowDrift` | +0x240 | sub-reader `0x1422f48f0` |
| `CloudAlbedo` | +0x264 | colour/vec3 |
| `PlanarCloudAltitude` | +0x270 | float |
| `SkyBoxPathNight` | +0x274 | wide string |
| `TempVignettePath` | +0x434 | wide string |
| `TempVignetteMode` | +0x534 | int `0x140402180` |
| `LUTTexturePath` | +0x538 | wide string | **[Job 199, confirmed 2026-12-29: 0x1422f5d20 reads LUTTexturePath at 0x1422f698e/69d8 and LUTTextureTwoPath at 0x1422f6a02/6a4e; see "Job 199".]**
| `LUTTextureTwoPath` | +0x638 | wide string |
| `WeatherMap` | +0x844 | wide string |
| `PlanarCloudsDir` | +0x944 | wide string |
| `ShadowCutoffHeight` | +0xa44 | float |
| `CloudShadowIntensity` | +0xa48 | float |
| `CloudShadowIntensityNgt` | +0xa4c | float |
| `MinWetness` | +0xa50 | float |
| `MaxTerrainGrassGlossiness` | +0xa54 | float |
| `MaxTerrainNonGrassGlossiness` | +0xa58 | float |
| `PuddleColor` | +0xa5c | colour/vec3 |
| `PuddleAlpha` | +0xa68 | float |
| `UndiscoveredColor` | +0xa6c | colour/vec3 |
| `UndiscoveredBaseColorDarkening` | +0xa78 | float |
| `UndiscoveredNoiseLowFrequency` | +0xa7c | float |
| `UndiscoveredNoiseLowAmplitude` | +0xa80 | float |
| `UndiscoveredNoiseHighFrequency` | +0xa84 | float |
| `UndiscoveredNoiseHighAmplitude` | +0xa88 | float |
| `UndiscoveredHeight` | +0xa8c | float |
| `UndiscoveredBaseDensity` | +0xa90 | float |
| `LightningStrength` | +0xa94 | float |
| `LightningTimeOfDay` | +0xa98 | float |

`BloomBias` is not a tag read by this reader; it is not in the exe's ambient tag list and is ignored.

### 10.4 From records to the view's environment sample — PROVEN

- Current view object **`V = [[0x14746f610] + 0x3dc8]`** (size `0x3D88`, fallback `[0x14746f610]+0x40`; `0x1422c07e0`
  writes it at `0x1422c0928` and `0x1422c09d9`; same V as §2 and SKY-CUBE). The **environment sample** is embedded at
  `V+0x98`, size `0xAA0`: its layout is exactly the first `0xAA0` bytes of the 0xAB0 record (so record offset `X`
  is `V+0x98+X`; e.g. `AOIntensity` record `+0x1f8` = `V+0x290`, `SunAO` `+0x1f4` = `V+0x28c`,
  `MinSunElevation` `+0x1e4` = `V+0x27c`, `MaxSunElevation` `+0x1e8` = `V+0x280`, `CamYRotOffset2` `+0x1f0` =
  `V+0x288`, `StaticLightDir` `+0x1c8` = `V+0x260`, `SunDirection` `+0x1cc` = `V+0x264`, `MoonDirection` `+0x1d8` =
  `V+0x270`, `PhysicalAtmosphere` `+0x124` = `V+0x1bc`).
- **Scene per-frame slot `+0x78`** of vtable `0x145595f68` = **`0x1425d6c00`** (arg1 = `[0x14746f610]`): calls
  `0x142474a60(V)` at `0x1425d6c51`, then copies V's time/day outputs into scene fields `+0x3dd0..+0x3dec`
  (`0x1425d6c56..0x1425d6ccd`) and builds sin/cos tables at `+0x3df0..+0x3e6c` (`0x1425d6cd5..0x1425d6f2a`).
- **`0x142474a60(V)`:** copies `V+0x98` to stack (`0x142474a7e..0x142474a90`, `r8d=0xAA0`), calls the blend evaluator
  **`0x142518d90`** with `rcx = V+0x50` (`0x142474a95..0x142474a99`), calls `0x142475780(V)` (day/night classification)
  and `0x142474de0(V)` (sun/moon directions), creates/updates the sky resources (`0x142475e50` etc, §4) and updates the
  LUT record list via `0x142519a50`.
- **Blend evaluator `0x142518d90`:** its arg1 is `V+0x50`, so output sample at `arg1+0x48` = `V+0x98`; helper vector
  at `arg1+0x30` = `V+0x80` holds pointers to loaded area records (records have `Position`/radii at `+0xaa0..+0xaac`).
  It computes each record's weight from horizontal distance `d` to the view position: `w = 1` for `d <= RadiusInner`,
  `w = 1 - clamp((d - RadiusInner)/(RadiusOuter - RadiusInner), 0, 1)` up to `RadiusOuter`, 0 beyond
  (`0x142519153..0x1425191d4`; sum normalized at `0x1425192c1..0x1425192f3`); it scales/blends samples with
  `0x1422f4ec0` (weighted copy) and `0x1422f5480` (combine) and writes the result to `V+0x98` (`0x14251930e..0x142519320`).
  A transition branch (`0x142518e09..0x142519034`) uses the frame clock `V+0x2c`, start/end `V+0x2028/0x2030` **[Job 199, WRONG, 2026-12-29: 0x142518d90 receives V+0x50, so start/end are V+0x2078/V+0x2080 (output V+0x98, samples V+0xb38/V+0x15d8 correct); see "Job 199".]** and the two
  staged samples, and outputs the blended sample; `0x142519a50` gets `(manager, sample, weight)` and pushes the LUT
  paths (`+0x538`, `+0x638`) with time-of-day weight `w(t)` (see `docs/shared/engine/shaders-117-1800.md`).
  *Correction:* the old row's "weights 0x142518900" is inside the installed function `0x142518740`, called from
  `0x142517ff0` at `0x142518311` (`0x142517ff0` itself is called from protected `0x14ae2ef50` at `0x14ae2effe`); this
  pair maintains a spatial tree of ambient entries with device texture handles; it is a helper, not the sample blend.

### 10.5 AOIntensity, SunAO, SpecOcclusionIntensity — consumers (PROVEN)

- **cbPerFrame writer `0x142564bd0`** (called from `0x142564460` at `0x14256447b`):
  - `0x1425653a1 48 8B 8B C8 3D 00 00` loads `rcx = [scene+0x3dc8]` (= V); then
    - `0x1425653a8 8B 81 8C 02 00 00` / `0x1425653ae 89 47 70`: `V+0x28c` (SunAO) → cbPerFrame **`+0x70` `cSunAO`**;
    - `0x1425653b1 8B 81 90 02 00 00` / `0x1425653b7 89 47 74`: `V+0x290` (AOIntensity) → cbPerFrame **`+0x74` `cAOIntensity`**;
    - `0x1425653ba 8B 81 94 02 00 00` / `0x1425653c0 89 47 78`: `V+0x294` (SpecOcclusionIntensity) →
      cbPerFrame **`+0x78` `cSOIntensity`** (`cSOIntensity` is zeroed when byte `[rcx+0x1e7]` is set, at
      `0x1425662fb..0x142566304`; see EFFECT-BINDING §6.5).
- **Shipped shaders:** `data/shaders/include/constants.fxh:81-83` declares `cSunAO`, `cAOIntensity`, `cSOIntensity` in
  `cbPerFrame`. `data/shaders/include/functions_lighting_base.fxh`:
  - `CombineOcclusionFactors(a,b)` (`:1247-1254`) = `lerp(min(a,b), a*b, 0.5)`.
  - `SampleAmbientOcclusion` (`:1353-1387`): `lsao` from `SampleLSAO`; `ssao = saturate(TEXELFETCH2D(cSSAOTex, ..., 0).r)`;
    `aoFactor = CombineOcclusionFactors(inputAO, ssao)`; `aoFactor = CombineOcclusionFactors(aoFactor, lsao)`;
    **`aoFactor = lerp(1.0, aoFactor, cAOIntensity)` (`:1385`)**; `SampleAmbientOcclusion` is called at `:496`.
  - `:258` `sunAOFactor = lerp(1.0, aoFactor, half(cSunAO))`; `:1437` `so = lerp(1.0, so, cSOIntensity)` in
    `SampleSpecularOcclusion` (with `soFromAO = 0.5 + 0.5*ao`).
  - `data/shaders/fx/ambient_ssao.fx` is the SSAO producer (`cSSAOTex`) and never reads `cAOIntensity` (the only two
    117 shader files that name `cAOIntensity` are `constants.fxh` and `functions_lighting_base.fxh`).
- **Viewer (Rust, today):** already reads `<AOIntensity>` (`rust/files/src/daylight_117.rs:173` →
  `Daylight.occlusion` → `rust/render/src/light.rs:137` `u_ao_intensity` → `rust/render/shaders/scene.frag:184-189`,
  `mix(1.0, combined_occlusion(both, large), u_ao_intensity)`), so the old "AOIntensity ignored" state is no longer
  true in the Rust viewer. The SSAO pass (`rust/render/src/corner_shade.rs`, shipped `ambient_ssao.fx`) correctly does
  not use it; the intensity is applied at the lighting combine, as the shader shows.

### 10.6 Time of day — where it comes from and what it feeds (PROVEN)

- **Game clock:** `CDaytimeManager`/`DayNightFeature` asset 142671 maps game hour → renderer day fraction with
  `0x14f5fcc60` (§7). `0x14348c610` computes the new and previous renderer fractions (`0x14348c757`, `0x14348c770`,
  `call 0x14f5fcc60`) and calls **`0x1422d1700`** at `0x14348c795`; `0x14348c9e0` does the same at `0x14348cb50`.
- **Render command 70:** `0x1422d1700` posts command 70 into the view's command stream (`vt6(stream, 70)` at
  `0x1422d1762`) with the two day fractions and two frame timestamps; with no stream it calls `0x1422dfae0` directly at [WRONG wording, 2026-12-28 (job 93): they are two **game-clock millisecond tokens 100 ms apart** (clock+0x98+0x64 with end = start+0x64 at `0x14348cb27`, or session `C+0x618`), not frame timestamps; see "The step of the day" at the end of this file]
  `0x1422d1878`. The stream dispatcher `0x1422c0ae0` case 70 (`0x1422c23b0..0x1422c2473`) calls
  `0x1422dfae0(context, actorIndex, start, from, end, to)`. `0x1422dfae0` computes the progress `v2` over
  `[start, end]` against the view clock `V+0x2c` and `V+0x38` (`0x1422dfb4d..0x1422dfbb5`), interpolates `from`→`to`
  with `fmod` wrap when the difference is at least 0.5 (crossing midnight; `0x1422dfbc7..0x1422dfc53`), clamps ≥ 0,
  and stores **`V+0x3c80`** (`0x1422dfc5b C5 FA 11 81 80 3C 00 00`). `V+0x3c80` is the renderer time of day:
  `0..1`, **0.5 = noon** (the direction math below puts the sun highest at 0.5).
- **Day/night classification `0x142475780(V)`** (called at `0x142474aa1` from `0x142474a60`): reads `t = V+0x3c80`,
  `Min = V+0x27c` (record +0x1e4), `Max = V+0x280` (record +0x1e8):
  - `Min >= 0`: always day; `Max <= 0`: always night (`0x1424757b8..0x142475849`);
  - else (`0x14247584e..0x1424758c5`): `low = asin(Min)`, `high = asin(Max)` (engine computes via
    `0x1451e2dc8 = acos` of Min/Max and `0x1451e2ff4 = asin` (double); `0x14247585a..0x142475896`), sunrise fraction
    **`t4 = 0.25 + asin(2*(-low)/(high-low) - 1)/(2π)`** (`t4 = f32(...)` at `0x1424758ae`), day flag
    `t4 <= t <= 1 - t4` (`0x1424758b2..0x1424758cd`), night flag = `!day` (`0x1424758d9`). It then writes
    `DayProgress`/`NightProgress` (`V+0x3c88`, `V+0x3c8c`) and the day/night ratios/values (`V+0x3c90`, `V+0x3c94`,
    `V+0x3c98`, `V+0x3c9c`) with 0.1-wide linear ramps (`0.100000001` at `0x1463238f4`; `0x1424758ed..0x142475b1a`).
    For `amb_roman_01` (Min -0.2, Max 0.644444): `low=-0.20136`, `high=0.7004` rad, `t4≈0.1567` (sunrise ≈03:46,
    sunset ≈20:14).
- **Sun/moon directions `0x142474de0(V)`** (called at `0x142474aa9`): if `StaticLightDir V+0x260 != 0`, copies the
  file's `SunDirection V+0x264` and `MoonDirection V+0x270` (`0x142474ea5..0x142474ee7`); otherwise with
  `lift = 0.5 + 0.5*sin((t - 0.25)*2π)` (equivalently `0.5 - 0.5*cos(2πt)`) it computes sun height
  `h = asin(Min) + (asin(Max) - asin(Min))*lift` and azimuth `2πt` for the sun, and the moon with azimuth `π - 2πt`
  and height between `asin(-0.8)` and `asin(0.6)` (`0x142474f66..0x1424750c2`), converts them with `0x142475490`
  (direction `(cos(h)cos(az), sin(h), cos(h)sin(az))`, turned by `CamYRotOffset2 + 3π/4` when flags `+0x28` bit 2 is
  clear — §9; heights clamped `max(-1, ...)`), and stores the light directions at `V+0x3cac` (sun), `V+0x3cb8`
  (moon), `V+0x3cc4` (light) etc. (§9 has the turning and camera-bound-light rule.)
- **Into cbPerFrame:** `0x1425d6c00` copies `V+0x3c80` → scene `+0x3dd0`, `V+0x3c84` (day byte, zero-extended) →
  `+0x3dd4`, `V+0x3c88` → `+0x3dd8`, `V+0x3c8c` → `+0x3ddc`, and `V+0x3c90/0x3c98/0x3c94/0x3c9c` →
  `+0x3de0/+0x3de4/+0x3de8/+0x3dec` (`0x1425d6c56..0x1425d6ccd`). Then `0x142564bd0` copies:
  `0x142565387 C5 F8 10 83 D0 3D 00 00` (scene +0x3dd0) → `0x14256538f C5 F8 11 47 20` (cbPerFrame **`+0x20`
  `cTimeOfDay`**), and scene +0x3de0 (`0x142565394`) → cbPerFrame **`+0x30` `cDayNight`** (`0x14256539c`).
  It also computes the sin/cos rotation tables at scene `+0x3df0..+0x3e6c` from `t` (`0x1425d6cd5..0x1425d6f2a`).
- **Shader consumers:** `constants.fxh:66-67` declares `cTimeOfDay` (x = time 0..1, 0.5 noon; y = IsDay; z =
  DayProgress; w = NightProgress) and `cDayNight` (x = day ratio; y = night ratio; z = day value; w = night value).
  Uses: `sky.fx:206` (`timeOfDay = cTimeOfDay.x`), `sky.fx:464` stars, `sky.fx:813-814` sun/moon strength from
  `cDayNight.z/w`, `sky.fx:840`; `environment.fx:1685-1686` fog fade by `cTimeOfDay.x`, `:812` night darkening by
  `cDayNight.x`; `functions_atmosphere.fxh:72` moon scatter gate `LinearStep(0.0, 0.2, cDayNight.w)`;
  `functions_shadow.fxh:189-190` `isDay`/`dayProgress`; `gbuffer.fxh:305/322` night glow from `cDayNight.x`;
  `functions_lighting_base.fxh:248` icon visibility from `cTimeOfDay.x`; `pathtrace.fx:873-874`; `posteffect_mirage.fx:225`;
  `functions_tech_art.fxh:20`.
- **Viewer (Rust, today):** `rust/app/src/shelf.rs:212-230`: the normal view (`light_alone`, no `--light`) calls
  `Day::read(..., hour=None)` → `daylight_117::read(game, name, None)` → `fraction = at.unwrap_or(0.5)` = **noon
  fixed** (`rust/files/src/daylight_117.rs:147`). Only `--light <document> [0..1]` supplies another hour. The clock
  from asset 142671 is read (`rust/files/src/clock.rs`) for named Dawn/Dusk/Night variants of the UI, but no running
  clock/`DayCycleDuration` drives the main light, and `<StaticLightDir>1` documents would still get the computed sun
  instead of the stored `SunDirection`/`MoonDirection` (unimplemented). *Checked 2026-12-27:* 62 of the 100
  documents have `<StaticLightDir>1` (portraits, campaign scenes, world map), none of them a region's own light, so only
  `--light` and the portrait lights meet them. Written with a test for the version after eleven (`daylight_117.rs`
  `from_file`, `shining_of`), not compiled yet: both directions as the file has them (0x142474eaf..0x142474ed9), the moon
  only when the sun is not above the horizon (0x142474ee7).

### 10.7 What remains UNKNOWN

- Content of the protected glue (`>= 0x1478ed000`): `0x14a3ca060` (root `Info`/`Position`/`Radius*` wrapper that calls
  the Info reader), `0x14a986a70` (record initializer/defaults), `0x14a3bbd70` (default PhysicalAtmosphere template),
  `0x14a3bb7d0` (Water sub-reader), `0x1482ef4b0` (file browser), the protected callers `0x14ae2ef50` and the other
  protected writers of V+0x3c80 (`0x14a320872`, `0x14aa1d9c0` constant 0.5, `0x14aa28cb0`).
- Numeric defaults of the 0xAB0 record for tags missing from a file (all come from the protected initializer; only
  `BloomThreshold` 2.0 is documented from another pass). The one shipped file that misses `AOIntensity` is the legacy
  `bob_sreenshots_back.xml`, so its runtime value cannot be computed from plain code.
- What writes/uses the seven other GPU handles of the MT_AMBIENT manager (`+0x28`, `+0x40..+0x68`); only release
  (`0x142526020`) and `+0x30` load/dump are proven. Whether any shipped script posts commands 292/293 in normal play
  was not searched; the manager has no per-frame work besides the shared empty-vector walk.
- Full semantics of the spatial tree helper `0x142518740`/`0x142517ff0` (called from protected code) and where the
  active-area vector `V+0x80` is filled; the blend weight formula in `0x142518d90` itself is proven.

## The step of the day (job 93, Anno 117, 2026-12-28, installed exe raw `code`/`short`)

**Built so (D10, 2026-12-28): the light at any hour, `Time::At(ms)` of `rust/app/src/wishes.rs`,** thousandths of a second since
midnight on the game's clock. `rust/app/src/daylight.rs`: hour = ms / 1000 / `Clock::day` * 24; part of the day = `Clock::light(hour)`; the light of that
part is worked out as for the named times (`Kept::at`).

- The named times on that clock: Night 0, Dawn 360,000 (6 h), Day 720,000 (12 h), Dusk 1,080,000 (18 h). At Dawn, Dusk and Night the
  light is the same as that of the named time in every number; the picture of 0 against Night: 0.19 % of the pixels differ, by 1 of 255.
- Over the whole day of `amb_roman_01` in steps of 100 ms the sun's colour moves by at most 0.022 a step. The way to the light jumps
  twice a day, first at 225,700 ms (3.76 h): there the light that shines changes from the moon to the sun, as in the game
  (`cLgtDirection`, the byte +0x3C84, `0x142475089`).
  Nobody sees it: the moon's light is 0.0001 then and the sun's 0.01 (noon is above 1).
- **Ours, CLOSE:** the sky of a running day. Working one out takes about a tenth of a second, so a helper works out the sky half an hour of
  the clock ahead, and the card goes over to it (`rust/app/src/sky_ahead.rs`, `RunningSky`). A clock that stands gets its own exact sky.

- **Answer:** a step of the day is **100 milliseconds (0.1 s)** — PROVEN in today's Anno 117 exe. The "INFERRED: milliseconds" of `ANNO117-ENGINE-MAP.md` §8.7 is now PROVEN, and the end token is `0x14348cb27 lea rsi,[rbx+64h]` (not `0x14348cb17`, which is `vmovaps xmm1,xmm2`).
- confirmed 2026-12-28 (`checks`), read again in the installed exe. What settles the unit is `0x142fb5017 vmulsd xmm0,xmm1,[0x146324250]` (1000) in `0x142fb4fd0`, which tells the time of the game's clock: it takes the seconds that have gone by since a reading of the computer's counter, times 1000, and adds them to the clock (`0x142fb5039..51`), so the clock counts thousandths of a second. Read too: the comparison in `0x1422dfae0` (gives the renderer its hour between two steps: `0x1422dfb4d..7c`), the job of the window that writes the time it compares (`0x14046e2bb..e6`), the 100 to the end of a step (`0x14348cb27`), the length of the day by 100 (`0x14f6002cc..f9`), the number of steps (`0x14348bf04..30`). Our program uses it in `rust/files/src/hours_117.rs`: how fast the light of the day goes on. Not read again: which state of a session takes which start (`0x14348cb03..13`).
- **(a) Where the time compared with those 100 comes from, and its unit.**
  - **Handler `0x1422dfae0`** (render command 70; called directly from `0x1422d1700` at `0x1422d1878` and from command replay `0x1422c0ae0` at `0x1422c2473`): `0x1422dfb3d 4D 8B 80 C8 3D 00 00 mov r8,[r8+3DC8h]` loads `V = [[0x14746f610]+0x3dc8]` (current view; base load `0x1422dfae7 mov r8,[14746F610h]`, and `0x1422dfb47 jne 0x1422dfc6e` requires the selected view == V); `0x1422dfb4d 45 2B 48 38 sub r9d,[r8+38h]` and `0x1422dfb55 41 2B 50 38 sub edx,[r8+38h]` subtract the qword base `V+0x38` from the low 32 bits of both posted tokens; **`0x1422dfb59 45 8B 40 2C mov r8d,[r8+2Ch]`** reads `now = dword[V+0x2c]`; `0x1422dfb70..b7c` compare it with start/end, then `(now-start)/(end-start)` is computed and **`V+0x3c80`** (renderer day fraction, 0..1, 0.5 noon) stored at `0x1422dfc5b`. *What it does:* interpolates the renderer time of day between two hours over a window of game-clock milliseconds. *Viewer use:* the running light of the view (`rust/files/src/clock.rs`, `hours_117.rs`, `daylight_117.rs`; today the viewer normally fixes noon, §10.6). `rust/files/src/hours_117.rs` reads the `0x64` immediate from `0x14348cb13` with the byte pattern `488b99980000004883c3??c5f828ca498bce` at `0x14348CB0C` and divides it by `THOUSANDTHS = 1000.0` to get a step of 0.1 s; its old comment "INFERRED: thousandths of a second" is now PROVEN. *Finds it again:* that pattern at `0x14348CB0C`, the 1000.0 constant `0x146324250` in `0x142fb55e2`, render command opcode `46h` (70) at `0x1422d175a BA 46 00 00 00`, and the handler's `mov r8d,[r8+2Ch]` / `vmovss [rcx+3C80h]`.
  - **`V+0x2c`/`V+0x38` come from the game clock in ms** (`CGameClock [0x1472e6600]`), filled by window job `0x14046e1d0`: `0x14046e2a2 mov rcx,[1472E6600h]`, `0x14046e2a9 call 0x142fb4fd0` (returns plain `clock+0x68` at `0x142fb505f mov rax,[rcx+68h]` only when `byte[clock+0x1F0]==0` — `0x142fb4fda cmp byte [rcx+1F0h],0` / `0x142fb4fe7 je 0x142fb505f`; otherwise a real-time compensated value `clock+0x68 - [clock+0x1E0] + max(0, trunc(dt_s*1000) - [clock+0x1E8] - 100)` via `0x142fb5039..5051`), `0x14046e2b5 48 83 C1 40 add rcx,40h` (view `V0`), `0x14046e2d1 78 09 js 0x14046e2dc` / `0x14046e2d3 48 81 FA 90 01 00 00 cmp rdx,190h` / `0x14046e2e3 49 8B D4 mov rdx,r12` (delta = clock_ms − old − [V+0x38]; if delta <0 or >400 ms re-base `V+0x38 = clock_ms − old` and delta=0; net `V+0x2c = clock_ms − V+0x38` while delta in [0,400]), `0x14046e2df 48 89 41 38 mov [rcx+38h],rax`, **`0x14046e2ea 89 41 2C mov [rcx+2Ch],eax`**. The clock value is **accumulated ms**: game loop `0x140469b00` computes the fixed step `1000 / i[clock+0xb8]` at `0x14046a00a BA E8 03 00 00 mov eax,3E8h / F7 F1 div eax,ecx` and adds it to `q[clock+0x68]` at `0x14046a628`; `CGameClock::NextGameTick 0x142fb5580` converts seconds ×1000 (`0x142fb55e2 vmulsd xmm0,xmm1,[0x146324250]` = 1000.0) and adds **`0x64` = 100 ms** to `q[clock+0x98]` at **`0x142fb59c3 49 83 86 98 00 00 00 64 add qword ptr [r14+98h],64h`**; tick condition `0x142fb52e0`: `0x142fb5405 mov r8,[rdi+68h]`, `0x142fb5414 add rax,64h`, `0x142fb5418 cmp rax,r8`. So the compared `now` is the **game clock in milliseconds** (not raw frame time, not a setting); raw frame ms (`clock+0x48`) only feeds the speed-scaled step (`+0x50`) first. *Finds it again:* `CGameClock+0x68`, the immediate `64h` at `0x142fb59c3`, the 1000.0 double at `0x146324250`.
  - **The posted tokens (`0x14348c9e0`)** choose the same ms clock: `0x14348cb03 mov rbx,[rbx+618h]` (TLS-slot object `[gs:58]->[+0x1C0]` field `+0x618` for states != 5/6; primed from `[[0x1472e6618]-8+0x270]`), `0x14348cb0c mov rbx,[rcx+98h]` (clock+0x98 for states 5/6), `0x14348cb13 48 83 C3 64 add rbx,64h` (start = base + 100; for the C path with flag5=0 it is skipped via `0x14348cb0a EB 0B jmp 0x14348cb17`), `0x14348cb17 C5 F8 28 CA vmovaps xmm1,xmm2` (the next instruction, NOT an add), **`0x14348cb27 48 8D 73 64 lea rsi,[rbx+64h]`** (end token = start + 100 ms), `0x14348cb48 mov r9,rbx` (start token), `0x14348cb50 call 0x1422d1700` (posts command 70). In normal play arg5=0 (`0x14046e486 C6 44 24 20 00 mov byte ptr [rsp+20h],0`): states !=5/6 give `slotObj+0x618` with **no** +100 (`0x14348cb0a EB 0B jmp 0x14348cb17`), state 5/6 or null gives `clock+0x98+0x64`; with flag5=1 the slot path adds 0x64 once and the clock path adds 0x64 twice (`clock+0x98+0xC8`). Start→end is always exactly `0x64` = 100 ms; the handler uses the low 32 bits (wrap). *Viewer use:* the time window of one hour-change step; *finds it again:* the tokens passed to command 70 (`46h`) and `lea rsi,[rbx+64h]`.
- **(b) By what the length of the day from the clock asset is divided, before it is used.**
  - **By 100:** runtime init `0x14f600290` (called from `0x14348c1e0` at `0x14348c1e1`) looks up asset **142671 `DayNightFeature`** (`0x14f600299 BA 4F 2D 02 00 mov edx,22D4Fh`, lookup `0x14f6002b7`), divides `qword[r8+0x48]` **`DayCycleDuration`** by 100 with the signed magic `0x14f6002cc 48 B8 0B D7 A3 70 3D 0A D7 A3 mov rax,0A3D70A3D70A3D70Bh` / `0x14f6002d6 49 F7 68 48 imul qword ptr [r8+48h]` / `0x14f6002de add rdx,[r8+48h]` / `0x14f6002e2 sar rdx,6` (`0x14f6002e9/ed` sign fix), loads `24.0` at `0x14f6002c4` (`vmovss xmm0,[0x146324398]`), `0x14f6002f5 C5 FA 5E C1 vdivss xmm0,xmm0,xmm1`, and stores the rate **`[mgr+0x48] = 24 / (DayCycleDuration / 100)`** at `0x14f6002f9 C5 FA 11 43 48 vmovss [rbx+48h],xmm0`. Auto-advance slot 11 `0x14f5f18a0` adds the rate to the current hour (`0x14f5f1935 vmovss xmm0,[rdi+48h]`, `0x14f5f193a vaddss xmm0,xmm0,[rdi+44h]`, wrap24 `0x14348ae30`). Shipped asset 142671: `DayCycleDuration 1440000` → 1,440,000 / 100 = **14,400 ticks of 100 ms** (24 h / 14,400 = 0.00166667 h per 100 ms tick). *What it does:* turns the authored day length into hours per 100 ms game tick. *Viewer use:* day speed of the running light (`rust/files/src/hours_117.rs` / `clock.rs`). *Finds it again:* asset GUID `22D4Fh`, constant `24.0` at `0x146324398`, magic `0A3D70A3D70A3D70Bh`, `vmovss [rbx+48h]`.
  - **Transition step count:** setter `0x14348bd00` computes `N = max(1, trunc(|delta_hours| * TimeInterpolationFactor [+0x88]))` (`0x14348bf04 C5 C2 59 80 88 00 00 00 vmulss xmm0,xmm7,[rax+88h]`, `0x14348bf0c vcvttss2si eax,xmm0`, `0x14348bf10..1b mov ecx,1 / cmp eax,ecx / cmovl eax,ecx`), `step_hours = delta / N` (`0x14348bf22 C5 CA 5E D0 vdivss xmm2,xmm6,xmm0`), stores `mgr+0x7c = step` (`0x14348bf2b vmovss [rdi+7Ch],xmm2`) and `mgr+0x74 = N` (`0x14348bf30 mov [rdi+74h],eax`), then posts the 100 ms window via `0x14348bf58 call 0x14348c9e0`. Per-frame slot 12 `0x14348b880` (Real_Sync; `0x14348b8bf xor edi,edi` → flag5=0) advances one step per frame: `0x14348b956 vmovss xmm6,[rsi+78h]`, `0x14348b963 vaddss xmm0,xmm6,[rsi+7Ch]`, `0x14348b968 call 0x14348ae30` (wrap24), `0x14348b993 call 0x14348c9e0`. Shipped asset 142671 has `TimeInterpolationFactor 4`: a 6 h change = 24 steps × 100 ms = 2.4 s. *Viewer use:* how fast the light of the day goes on; *finds it again:* tag `TimeInterpolationFactor` (`record+0x88`), tags `DayCycleDuration` (`+0x48`), and the steps above.
- **(c) One sentence:** a step of the day is **100 milliseconds** — the 100 compared in `0x1422dfae0` is a 100 ms window of the game clock (`CGameClock+0x98` / view `V+0x2c`, both in ms), and `DayCycleDuration` is divided by 100 into 100 ms ticks.
- **Left over / not read:** plain-code writer/initial value of the TLS-slot object's `+0x618` (slot `[gs:58]->[+0x1C0]`, primed from `[[0x1472e6618]-8+0x270]`, not CGameClock; only a zero store at `0x141a34386` was seen; helpers `0x142fb5180`/`0x142fb6280` show it is the same ms base as `clock+0x98+0x64`); time writer for views other than default `V0`; exact enum names of session states 5/6/8; whether any caller other than Real_Sync/Lua posts command 70.
- **Old places marked (2026-12-28, job 93):** `ANNO117-ENGINE-MAP.md` §8.7 line "INFERRED: milliseconds" now **PROVEN**; its "an end 100 later (0x14348cb13, 0x14348cb17)" is **WRONG in part** (end token is `0x14348cb27 lea rsi,[rbx+64h]`; `0x14348cb17` is `vmovaps xmm1,xmm2`); `ANNO117-06-ATMOSPHERE.md` §10.6 "two frame timestamps" marked **WRONG wording**: two game-clock ms tokens 100 ms apart; §7 `24 / (DayCycleDuration / 100)` confirmed.

### Job 102 (Anno 117): the game's speeds — (a) factor, writer and numbers; (b) pause and one step (2026-12-28, installed exe raw `code`/`short`, 2 subagents, key bytes re-read)

confirmed 2026-12-28 by `files`, read again in today's exe: the formula 0x14046a03e to 0x14046a083, the step of 100 ms 0x142fb59c3, the three tags into +0x7C, +0x80, +0x84 (0x142940935, 0x142940959, 0x142940980), the normal speed from +0x7C (0x142e2e846) and the call for states 3 and 4 (0x142e2e85d to 0x142e2e876). NOT read again: 0x14e0a12c0 and all else of the protected area, so the limits and which state takes which factor; the messages, the pause and the one step. Used in `rust/files/src/speeds.rs` (`Speeds::read`).

- **(a) Clock and factor fields:** `CGameClock` at global `q[0x1472e6600]` (ctor `0x140464290`); **`f[clock+0xB0]` = game-speed multiplier** (dimensionless game ms per real ms; ctor `0x140464992 41 C7 87 B0 00 00 00 00 00 80 3F` sets 1.0f), **`f[clock+0xB4]` = second online multiplier** (`+0xB4=1.0f` and `+0xB8=0` at `0x14046499d`; stays 1.0 unless online; formula proven below), `i[clock+0xB8]` fixed-step rate (0 normally; nonzero → `1000/i[+0xB8]` ms, factors bypassed), `b[clock+0x1F8]` half-speed debug flag (ctor 0 at `0x140464a45`; writer of 1 UNKNOWN). Other clock fields: `q[+0x48]` raw frame ms, `q[+0x50]` scaled step ms, `q[+0x58]` clamped step ms, `q[+0x68]` game-clock ms, `q[+0x98]` tick quantum ms, `i[+0xA8]` tick count, `q[+0x1C0]/[+0x1C8]/[+0x1D0]` pause timers.
- **Where applied (formula, ms):** game loop `0x140469b00`: `raw_ms = q[+0x48] = trunc((timer_now_s − timer_last_s)*1000.0) − q[+0x40]` (`0x14046a03e..052`, `1000.0` at `0x146324250`); if `i[+0xB8] != 0` `q[+0x50] = 1000 / i[+0xB8]`, else **`q[+0x50] = trunc_i64( float64(raw_ms) * f[+0xB0] * f[+0xB4] )`** (`0x14046a05f C4 C1 7A 59 86 B0 00 00 00 vmulss xmm0,xmm0,[r14+0B0h]`; `0x14046a068 C4 C1 7A 59 8E B4 00 00 00 vmulss xmm1,xmm0,[r14+0B4h]`; `0x14046a071 vcvttss2si rcx,xmm1`; `0x14046a083 4A 89 0C 28 mov [rax+r13],rcx` with r13=0x50). Tick gate `0x142fb52e0`: type 1 tick iff **`q[+0x98] + 100 <= q[+0x68] + q[+0x50]`** (`0x142fb5405 4C 8B 47 68; 0x142fb5409 48 8B 87 98 00 00 00; 0x142fb5410 4C 03 47 50; 0x142fb5414 48 83 C0 64; 0x142fb5418 49 3B C0; 0x142fb541d 0F 8D 2E 01 00 00` → return 0, `b[+0xAC]=1`). Tick `CGameClock::NextGameTick 0x142fb5580` adds **100 ms** to `q[+0x98]` (`0x142fb59c3 49 83 86 98 00 00 00 64`) and increments `i[+0xA8]` (`0x142fb59cb 41 FF 86 A8 00 00 00`). Clamp/add `0x14046a5dc..634`: `q[+0x58] = max(0, min(q[+0x50], q[+0x98] − q[+0x68] + 100))`; `q[+0x68] += q[+0x58]` (`0x14046a628 49 01 46 68`). **Sustained tick rate = `min(passes/s, 10 * f[+0xB0] * f[+0xB4])` ticks/s** (100 ms game time per tick; one tick max per pass, excess dropped).
- **(a) Shipped numbers, Anno 117's own:** `assets.xml` lines 233297–233299, asset **140416 `GameSpeedFeature`**: **`NormalGameSpeedFactor 1`** → `+0x7C` (`reader 0x1429406e0`: `0x142940935 4D 8D 44 24 7C`), **`FastGameSpeedFactor 2`** → `+0x80` (`0x142940959`), **`FastestGameSpeedFactor 5`** → `+0x84` (`0x142940980`). Factor clamped **`[0.1f, f[feature+0x84]]` = `[0.1, 5.0]` shipped** (`0.100000001` at `0x1463238f4`; store `0x14e0a162f C5 FA 11 83 B0 00 00 00 movss [rbx+0B0h],xmm0`). **Plain/Normal = 1.0** (`0.5` if `b[+0x1F8]!=0`), **Fast = 2.0**, **Faster/Fastest = 5.0** (do not carry 1800 values; 117 table is data tags, not float table). State enum (`0x1456e08b8`): `0 PausePlayable`, `1 Slowdown (Deleted)`, `2 Normal`, `3 Fast`, `4 Fastest`, `5 PauseFull`.
- **(a) Writer chain from speed buttons/menu:** `CPauseManager` at `q[0x1472e6608]-8` (or `[0x1472E6608]-8`), fields `+0x40` requested speed, `+0x44` applied speed, `+0x48` last running speed, `+0x60` byte one-tick unpause flag. Lua bindings `0x144417010` (class `"CPauseManager"`, namespace `"rdgs"`): `IncreaseGameSpeed` `0x144417a70` reads applied `+0x44`: `0→2`, `2→3`, `3→4`; `DecreaseGameSpeed` `0x144417bf0`: `4→3`, `3→2`, `2→0`; `FastForward` `0x1444180e0` → 3; `TripleFastForward` `0x144418200` → 4; `Played` `0x144417fc0` → 2 `Normal`; `Paused`/`PausedInMenu` `0x144417d70` → 5 `PauseFull`; `Continued` `0x144417e90` → saved last speed `+0x48`; `UnpauseForOneTick` `0x144418320` → (b). Helpers append 4-byte state to session event buffer: state 2 `0x14dbef920` (`0x14dbef967 C7 44 24 30 02 00 00 00`), 3 `0x142e2dd40` (`0x142e2dd87 ... 03`), 4 `0x14dbf0f80` (`0x14dbf0fc7..fd3`), 0 `0x14dbe4280` (`0x24b48d48 − [0x1540ce60c]` = 0), 5 `0x142e2db40` (`0x142e2db87 ... 05`), last speed `0x14dbec1c0` (`i[+0x48]`). Event dispatcher `0x143d1ded0` at `0x143d1f319` → `0x144127c20` reads 4-byte state at `0x144127df5..e02` and calls `CPauseManager::RequestGameSpeed 0x142e2d1b0`; RequestGameSpeed validates (`0x142e2d140 → 0x14dbe2b50`; rejected values map 0→0, 5→0, else 2 at `0x142e2d5cf..5e0`; restriction mask `0x25` bits 0,2,5 at `0x14dbe2b86/8b`), writes **`i[CPauseManager+0x40] = validated state`** at `0x142e2d969 45 89 77 40`. Loop `0x140469b00` compares `i[+0x40]` vs `i[+0x44]` (`0x14046a267 44 8B 49 44; 0x14046a26b 44 8B 41 40`), updates `+0x48` last playing speed, calls **`ApplyGameSpeed 0x142e2e470`** at `0x14046a2a7`. ApplyGameSpeed writes applied **`i[+0x44]`** (`0x142e2e7c3 41 89 76 44`), resets base factor to `b[clock+0x1F8] ? 0.5 : f[feature+0x7C]` via `0x14e0a15d0` (`0x142e2e833 cmp byte [rbx+1F8h],0; 0x142e2e83c 0.5; 0x142e2e846 f[+0x7C]`), and for state 3/4 overrides via `0x14e0a12c0(clock, state)` (`0x142e2e85d 83 EE 03; 0x142e2e867 BA 04...; 0x142e2e876 call 0x142fb5cb0`). Shipped shortcuts: asset `2001271 ShortcutConfig` commands `Pause:IncreaseGameSpeed()`/`Pause:DecreaseGameSpeed()` (assets.xml lines 1484253/1484239); balancing gamepad `Y+DpadLeft/Right` → Decrease/IncreaseGameSpeed. Other writers: `SetGameSpeed` Lua `0x1442460d0 → 0x14e0a12c0` bypasses CPauseManager; cheat `0x143cbde40` writes factor directly; `ToggleAsSlowAsPossible 0x144245b90` only toggles debug flag.
- **(b) Pause:** pause is a speed enum state in `CPauseManager` (`q[0x1472e6608]-8`), **not** time scale 0 and not `clock+0x1F0`; applied speed is **0 `PausePlayable` or 5 `PauseFull`**. `ApplyGameSpeed` still writes base factor (1.0 or 0.5), pause states do not zero `+0xB0`. Tick gate `0x142fb52e0`: reads `i[+0x44]` at `0x142fb53d9 8B 46 44`, compares 0 / 5 (`0x142fb53d9..53e7`), branches `0x142fb5493..54d1`: **pause mode 2** when `q[clock+0x1C0] <= int(real_elapsed_ms)` (`0x142fb54c3..54d6`), else 0. `NextGameTick 0x142fb5580` mode 2 does **not** advance `q[+0x98]` or `i[+0xA8]` (they are incremented only in normal tick `0x142fb59c3/cb`); it sets **`q[+0x1C0] = real_ms + 100`** (`0x142fb5744`), `q[+0x1C8] += 100` (`0x142fb574c`), logs "Do pause tick" (`0x1456ef900` region strings); only speed 0 (`PausePlayable`) passes arg3=1, adding `min(real_elapsed,100)` to `+0x88` and setting `+0x80`; speed 5 (`PauseFull`) skips that. Main loop `0x140469b00` still advances game clock `+0x68` by `max(0, min(+0x50, +0x98 − +0x68 + 100))`, so `+0x68` freezes at `≤ +0x98 + 100` ms; view clock `V+0x2C` (from `clock+0x68` via `0x142fb4fd0`) and animation/sequence timing using it stop. `CDaytimeManager` auto-advance tick stop on pause is INFERRED from stopped 100 ms tick (its per-frame transition step `0x14348b880` is separate and not gated by CPauseManager).
  confirmed 2026-12-28 by `checks`, read again in today's exe: the gate of a step (0x142fb5405 to 0x142fb541d), the pause states 0 and 5
  in it (0x142fb53d9 to 0x142fb53e7), the flag of the one step (0x142e2e37f). NOT read again: the rest of (b).
- **(b) One step:** script/UI `UnpauseForOneTick 0x144418320` calls **`0x142e2dec0`**: posts two messages on the session queue: **`0x121E546D` RequestGameSpeed** payload `i[CPauseManager+0x48]` (last running speed) (`0x142e2dee6 8B 59 48; 0x142e2def0 41 B8 6D 54 1E 12`; data written `0x142e2df0c/df1a`), then **`0x1D5F064E` UnpauseForOneTick** no payload (`0x142e2df3c 41 B8 4E 06 5F 1D; 0x142e2df45`). Handlers in dispatcher `0x143d1f2f2`/`0x143d1f2f9` (`3d 6d 54 1e 12` / `3d 4e 06 5f 1d`) → `0x144127c20`/`0x144127ec0`; `UnpauseForOneTick 0x142e2e190` sets **`byte[CPauseManager+0x60] = 1`** (`0x142e2e37f/0x142e2e385 c6 47 60 01/c6 41 60 01`), logging target tick `clock+0xA8+1`. Next main-loop pass `0x14046a257..261` sees `byte[+0x60]` (`80 79 60 00`), clears it (`c6 41 60 00`), calls `0x142e2dbc0 → 0x14dbe4280(M)` which posts RequestGameSpeed(**0 = PausePlayable**) (`0x24B48D48 − [0x1540CE60C]` = 0, bytes at `0x1540CE60C` = `0x24B48D48`). After the last-speed request is applied one normal 100 ms tick runs; the speed-0 request then returns to pause and saves the last speed back in `+0x48`. **One step therefore resumes into speed 0 `PausePlayable` (not necessarily the original pause kind 5) for one 100 ms tick, then pauses again at the last running speed.**
- *Viewer:* 117 speeds: factor from asset 140416 `Normal/Fast/FastestGameSpeedFactor` = 1/2/5, clamped [0.1, Fastest], applied to real delta before 100 ms tick gate; sustained ticks/s `min(passes/s, 10*factor)`; pause state 0/5 diverts to mode 2, freezes game clock at ≤+0x98+100 ms and hence view clock and day/sequence timing; one step sets `+0x60`, posts last speed + UnpauseForOneTick, then speed 0 after one tick. *Finds it again:* `0x14046a05f/68/83`, `0x142fb5405..541d`, `0x142fb59c3/cb`, `0x142e2e7c3`, `0x142e2d969`, `0x142fb53d9`, `0x142fb5744/74c`, `0x142e2dee6/ef0/f3c`, `0x142e2e37f/385`, `0x14046a257..261`, `0x142e2e833..876`, `0x14e0a162f`. *Left over:* writer of `b[clock+0x1F8]`; what `i[X+0x78]` in online second factor is (formula `m=1.0 if i[X+0x78]<=1 else (i[X+0x78]-1)*1.05` at `0x142e0fa06..fa29`); validity `0x14dbf9340`/predicate `0x1437a7660` semantics; `q[0x156a81a30]`; exact message-pump pass alignment for one-step; UI Lua/button XML not opened (C++ bindings and shortcut config proven).

**Job 232 (2026-12-30) on the Job 102 lines 676-684 above:** confirmed at today's bytes: clock pointer/constructor behavior (`0x140464290` registers option names at its start and constructs the clock at `0x140464960..a45`; bytes `0x140464992/99d/a45`), field roles, main-loop formula `0x140469b00`, gate `q[+0x98]+100 <= q[+0x68]+q[+0x50]` (`0x142fb5405..5423`: `74 06 je` ticks on equality, `0F 8D ... jge` returns 0 and sets `b[+0xAC]=1`), `NextGameTick 0x142fb5580` adds 100 ms and increments `+0xA8` (`0x142fb59c3/cb`), pause states 0/5 (`0x142fb53d9..53e7`), `+0x1C0/+0x1C8` (`0x142fb5744/74b`), `ApplyGameSpeed` `+0x44`/`+0x7C`/0.5 flag and state 3/4 branch (`0x142e2e7c3`, `0x142e2e833..876`), enum `0x1456e08b8`, second factor formula `0x142e0f8c0` (`0x142e0fa0c..fa29`). Protected/UNKNOWN 2026-12-30: claims in lines 679/683 resting on code at or above `0x1478ed000` (`0x14dbe2b50` validator mask `0x25`, `0x14e0a162f` clamp, bodies of `0x14dbef920`/`0x14dbf0f80`/`0x14dbe4280`/`0x14dbec1c0`, `0x14e0a15d0`/`0x14e0a12c0` mapping, `SetGameSpeed` -> `0x14e0a12c0`) were not read under the job boundary; the same `[0.1, f[+0x84]]` clamp is proven below boundary in `0x142fb5e40`; one-step after protected `0x14dbe4280` is not proven. **Also corrected in old lines 677/680 (job 232 refute2 #3/#5):** old line 677 "float64" is WRONG — 0x14046a05f/068/071 are float32 multiplies (`vmulss`/`vcvttss2si`); old line 680 "Do pause tick" string address 0x1456ef900 is WRONG — it is at 0x1456f7080 while 0x1456ef900 is "Game Speed changing from {} to {} in Step {}"; +0x1C8+=100 instruction starts 0x142fb574b (not 74c); arg3!=0 formula is q[+0x88] += min(real_ms−q[+0x80],100), q[+0x80]=real_ms (0x142fb5762..5784). Full job 232 section: docs/shared/fixes/animation-and-feedback.md.

## Job 312 — Anno 117: does it rain in a light that does not name `RainParticles`? (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagents a/b/c/refuter read 2027-01-01 (deepseek's subagent, not read again by deepseek where say so); parent merged. Protected addresses (>= 0x1478ed000) marked (protected part).

### Short answers

- **(a) Constructor read again (helper a):** Environment/AmbientArea record is 0xAB0 bytes (0xAA0 fields + tail); constructor `0x14a3bded0` **(protected part)** at `0x14a3be037` executes `66 C7 81 7C 03 00 00 01 01` = `mov word ptr [rcx+0x37c], 0101h`: low byte `+0x37c` = **`RainParticles` = 1 (true, default)** and high byte `+0x37d` = `RainWetness` = 1. Loader `0x1424207e0` allocates `0xAB0` (`0x144f1cbf0`), calls initializer `0x14244fd50` → `0x14a986a70` **(protected part)** → thunk `0x1422f4a20` (`E9 AB 94 0C 08` jmp) → `0x14a3bded0`, then parses `<Info>` via `0x14a3ca060` **(protected part)** → reader `0x1422f5d20`. Tag `RainParticles` (text `0x1455682f8`) is read at `0x1422f613f lea r8,[rsi+0x37c]` and `0x1422f6151 call 0x140400350` (bool). Missing tag: `0x140400487` logs (via `0x14042b640` edx=0) without writing the byte, so the constructor's default **1 stays**. Present tag overwrites with parsed bool (0→0, nonzero→1).
- **(b) Who reads the field and the whole rain condition (helper b):** Only two readers below the boundary: rain draw pass `0x1425013a0` at `0x1425013c7` (`cmp byte ptr [rdx+0x414], 0`; record+0x37c sample is `V+0x98+0x37c = V+0x414` with `V=[[0x14746f610]+0x3dc8]`) and disable-flags builder `0x142573320` at `0x142573414` (`cmp byte ptr [rcx+0x414], 0`, sets bit `0x100` in `env+0x550` when 0; `V+0x415` sets bit `0x80`). Pass runs iff `(byte[V+0x414] != 0 || float[env+0x38] != 0)` AND the remaining gates in `0x1425013a0`: `engine+0x3c0`, `env+0x740`, `pass+0x28`, bit 9 of `~i[engine+0x21c] & i[engine+0x218]`, bit 51 of `q[engine+0x220]` clear, `0x1424fea90(pass)` resources, `q[env+0x288]` + `+0x155 != 0`, device pointer, weather object `[[0x1472e7260]+0x20]+0x90` with `q[+0x150] != 0`; then draws 1024 groups (`RainParticle`) and 65,536 points (`Rain`). Shader-side drop check (`gsRain`: `clamp(z + cRainAddDensity, 0, 1)`, drop drawn below `count × strength`, per drawing's lead) is not re-read. No region/season check in these functions; writer of `env+0x38` and of `cRainAddDensity`, consumer of `EnableWeatherEffects` (Lua enum registrar `0x143abc180` only) are **UNKNOWN**.
- **(c) Shipped lights (helper c):** 101 light XMLs in `config.rda` `ambientsettings/`: **30 name `<RainParticles>`** (25 = 1, 5 = 0, line 69 of each); **71 omit it** (effective 1 by default). Effective gate: **96 lights true, 5 false** (the five explicit 0). Count with rain strength > 0 is **UNKNOWN** (needs WeatherMap DDS blue-channel check: 81 non-empty WeatherMap paths, 21 distinct images, 19 empty + 1 absent; `gsRain` `environment.fx:1095-1113` `saturate(z + cRainAddDensity)`, `z` = blue where red > 0). Three lights without tag: `amb_celtic_01.xml` (WeatherMap `celtic_01.png` L163, RainGust 0.176471 L112), `amb_default_01.xml` (`cloud_t3_01.png` L112, RainGust 0 L82), `portrait_light_day.xml` (`cloud_t3_01.png` L108, RainGust 0 L78) — gate TRUE through constructor default 1; drop visibility depends on unchecked blue/cRainAddDensity. (The known lead "25 that say so" is refined: 30 name the tag, 25 of them 1; 71 omit.) 
- **(d) Refuter (helper refuter):** The absent-tag rain reading is **not refuted**: `0x14a3be037` sets `+0x37c`/`+0x37d` to 1, reader `0x1422f5d20` maps `RainParticles` to `+0x37c` via `0x140400350` (`0x1422f613f`/`0x1422f6151`), missing-tag path only logs (`0x14042b640` edx=0) and leaves 1. The real ambient consumer of the blended byte (`+0x37c` shifts inside the blended block; `V+0x414` is what the rain pass checks) and any second condition (rain strength, WeatherMap rain channel, session flags) are **UNKNOWN**; no shortest counter-proof found.
- **(e) Bottom line (parent):** In Anno 117's light documents the rain gate is on for 96 of 101 lights — every light that omits `RainParticles` (71) plus the 25 that set it 1 — and off only in the 5 that set it 0; whether drops actually draw further requires the rain pass gates (byte `V+0x414` or `env+0x38`, engine/weather/device gates) and the shader's weather-map blue/strength condition, whose writers and counts are still UNKNOWN. So **yes, it can rain in far more lights than the 30 that name `RainParticles`**, because absent means 1 by constructor, not 0; but do not claim a specific light rains until the WeatherMap blue-channel/strength condition is checked.

### Details

- File paths: `data/base/config/engine/ambientsettings/amb_roman_02.xml:106` etc. use normal light XMLs; loader `0x1424207e0` runs constructor then `<Info>` reader, so a missing `<Info>` or missing `RainParticles` keeps 1.
- Pass `0x1425013a0` `cmp byte ptr [rdx+0x414],0`; disable builder `0x142573320` `cmp byte ptr [rcx+0x414],0`; sample copy/blend shifts: record `+0x37c` → current sample `V+0x414`; refuter notes "only two readers found below `0x1478ed000`".

## Job 311 — Anno 117: five settings of a light that our program does not use yet (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagents snow/lightning/moon/skyboxnight/tempvignette read 2027-01-01 (deepseek's subagent, not read again by deepseek where say so); parent merged. Protected addresses (>= 0x1478ed000) marked (protected part).

### Short answers

- **SnowDrift:**
  - **(a)** Ambient reader `0x1422f5d20` reads `SnowDrift` (`0x1455681f8`) at `0x1422f64d1` / `0x1422f6532` into record `+0x240` via sub-reader `0x1422f48f0` (294 B; fills 0x24-byte sub-record `+0x240..+0x263`): `Intensity` `+0x240` (`0x145539f38`, float), `Scale` `+0x244` (`0x145513cb4`), `Color` float3 `+0x248` (`0x145528df8`), `Stretch` `+0x254` (`0x1455579b0`), `Speed` `+0x258` (`0x14556809c`), `ShadowIntensity` `+0x25c` (`0x145568010`), `SwitchSpeed` `+0x260` (`0x145568000`); absent leaves defaults from protected ctor `0x14a3bded0` (`Intensity 0`, `Scale 0.3`, `Color (0.95,0.97,1.0)`, `Stretch 0.35`, `Speed 0.18`, `ShadowIntensity 0.2`, `SwitchSpeed 0.5`; written `0x14a3bdfc8..0x14a3be00e`).
  - **(b)** Weighted sample copy `0x1422f4ec0` multiplies the 9 floats by weight (`0x1422f52f9..0x1422f5393`); combine `0x1422f5480` adds fieldwise (`0x1422f5abe..0x1422f5afe`); active sample sits at `V+0x98+0x240 = V+0x2d8..0x2f8`. Shipped shader uses fields `cSnowdriftIntensity`, `cSnowdriftColor`, `SampleWindBlendedDriftTextures`: slope mask `normalReduce=LinearStep(lowerSlopeLimit,0.97,terrainNormal.y)` with `lowerSlopeLimit=lerp(0.7,0.4,saturate(dot(terrainNormal.xz,cCurrWindDirection)))`; shadow reduction (`Egypt` `1-cSnowdriftShadowReduction*shadowed`); height fade `intensity *= LinearStep(1.0,0.0,posWS.y-terrainHeight)`; `drift=SampleWindBlendedDriftTextures(posWS+parallax)`; `intensity *= saturate(drift*cSnowdriftIntensity)`; `driftColor=cSnowdriftColor*cLightBuffer[0].LgtDiffuse`; `color=float4(driftColor.rgb*intensity, shadow*(1-intensity))` (premultiplied full-screen pass). Per-frame renderer/cbuffer field writer of these values is UNKNOWN (still tracing; the shader formulas above are read).
  - **(c)** Two shipped lights: `data/base/config/engine/ambientsettings/amb_egypt_01.xml` line 134: Color 0.4196078,0.4196078,0.4196078; Intensity 0.684; ShadowIntensity 0.153; Stretch 0.57; Speed 0.108; Scale 0.1; SwitchSpeed (line). `amb_roman_01.xml` line 133: Color 0.66,0.79,0.94; Intensity 0; ShadowIntensity 0.15; Stretch 0.57; Speed 0.03; Scale 0.1. (`bob_sreenshots_front.xml:133` sets all defaults.)
- **LightningStrength:**
  - **(a)** Reader `0x1422f5d20` reads tag `LightningStrength` (`0x145568b70`) → float record `+0xa94` (`0x1422f686e call 0x14042e8e0`); default **0.0f** from protected ctor `0x14a3bded0` (`0x14a3be2cb` qword `0x41200000` at `+0xa90` covers `+0xa94=0`).
  - **(b)** Weight-blended by `0x1422f4ec0` (`0x1422f543b` covers `+0xa8c..+0xa98`) and `0x1422f5480` (`0x1422f5cb6/cbe/cc6`), evaluated per frame by `0x142518d90`; feeds lightning ramp `0x1425735f0` and cbSkyGen writer `0x1425f29b0`: `cbSkyGen.cLightningBrightness (+0x28c) = LightningStrength_active * flash`, `cLightningTimeOfDay (+0x290) = LightningTimeOfDay_active * flash`; in shipped `sky.fx` (`cbSkyGen` lines 43-44) `csComputeAtmosphericLight` (lines 831-835) adds `cLightningBrightness * lerp(1, length(diffuseLight), cLightningTimeOfDay)` to `LgtDiffuse`/`LgtSky`.
  - **(c)** `amb_roman_02.xml:106` = `0.15` (companion `LightningTimeOfDay 0.999` line 107); `amb_egypt_01.xml:167` = `0`.
- **MoonSkyStrength:**
  - **(a)** Reader `0x1422f5d20` reads `MoonSkyStrength` (`0x145568330`) → float record `+0x120` via `0x14042e8e0` (only if present); default **0.17f** (`0x3E2E147B`) at protected ctor `0x14a3bded0` (`0x14a3bdf09`); sample field `V+0x1b8`; blended linearly by `0x1422f4ec0`/`0x1422f5480`.
  - **(b)** Change of `V+0x1b8` sets `V+0x3cdd=1` at `0x142474b41`; `0x1425efda7` copies `V+0x1b8` → `cbAtmosphere+0x6c` = shipped `cAtmosphereMoonScatterFactor` (`constants_atmosphere.fxh:56`). Shader: `sky.fx:842` (`csComputeAtmosphericLight`) multiplies whole `diffuseLight`→`LgtSky` cloud light when `cDayNight.w>0` (not `LgtDiffuse`); `environment.fx:3133` (`ComputeAtmosphereRange`) squares `LinearStep(0,0.2,cDayNight.w)` in `ray.MoonStrength`; `environment.fx:3621` (`IntegrateAtmosphere`); `csComputeSky` does not use it.
  - **(c)** `amb_egypt_01.xml` line 34 = `0.198`; `amb_roman_01.xml` line 34 = `0.17`.
- **SkyBoxPathNight:**
  - **(a)** Reader `0x1422f5d20` reads `SkyBoxPathNight` text `0x145568ae0` via wide-string reader `0x1404004d0` (site `0x1422f6a71`, call `0x1422f6a93`) and copies (cap 254 bytes via `0x1451e6510` at `0x1422f6ac4`) into record `+0x274`; view fields baseline `V+0xdac`, current `V+0x30c`; absent tag → empty wide string.
  - **(b)** Carried verbatim by `0x1422f4ec0` (`0x1422f4efc`, 2720-byte memcpy) through `0x142518b60`/`0x142518d90`; sole plain-code consumer per-frame binding `0x1425ef9e0` (called at `0x142564469`): gated by `manager+0x120 != 0` (set by `0x1425f0180`), reload when baseline `V+0xdac` non-empty, `manager+0x2d5 != 0` and cached key differs; load via `0x1425ef7c0` (FNV-1a cache + `0x142603cb0` LoadTexture, descriptor 3840/0xF00) into `manager+0x28`, bind via wrapper `manager+0x130` (`0x1425efae5 FF 50 10`) with cube flag 0xFF if `tex+0x9a==4`. Shader `sky.fx` lines 460-461 `psSkyBox` samples `cSkyBoxNight` (via `RotateNightSky`) when `cNightSkyUseTexture` (`cbSkyGen+0x298`), multiplied by `cAtmosphereStarLight`, else `StarNightColor`; technique `SkyBoxStars` line 1471 (draw launcher `0x142485dff` INFERRED from doc). Writers of `manager+0x2d5` and `cbSkyGen+0x298` NOT FOUND in plain code (UNKNOWN, likely protected part).
  - **(c)** `amb_roman_01.xml` line 175 → `data\base\graphics\library\ambient\sky\skybox_night.dds` (`UseAtmosphere 1`); `ui_world_map.xml` line 126 → `...\skybox_earth2048_01_night.dds` (`UseAtmosphere 0`).
- **Temperature vignette (`TempVignettePath` + `TempVignetteMode`):**
  - **(a)** Reader `0x1422f5d20` fills `TempVignettePath` → `+0x434` (256-byte inline wide-string buffer, copy capped `min(len*2+2,254)` via `0x1451e6510`) and `TempVignetteMode` → `+0x534` (int via `0x140402180`, fallback 0); defaults from protected ctor `0x14a3bded0`: mode 0, path buffer zeroed (empty).
  - **(b)** Whole-record blend/copy only (`0x1422f4ec0`/`0x1422f5480` memcpy 2720 B); **no per-field consumer of `+0x434`/`+0x534` found in exe (UNKNOWN)**. Post-effect chain found: `default.pfx` → `vignette.pfx` (`shade(".../posteffect_vignette.fx", cVignetteMode)`), shipped shader techniques 0..6 (Default, Ice, Heat, Rain, Smog, Solar, Hack) with `cVignetteTexture`/`cVignetteAlpha` formulas, constant-name binder `0x1425ba230`, init `0x1425b96d0`.
  - **(c)** Installed 117 ambient files (101 total): **all 101 have empty `TempVignettePath`** (modes 0:48, 1:3, 2:50); `amb_egypt_01.xml` path empty/mode 2; `amb_celtic_01.xml` path empty/mode 1; no 117 light sets a non-empty path.
- **(d) Bottom line for drawing (one sentence each, parent):** SnowDrift: blend its 7 fields into the environment sample and draw the full-screen snowdrift mask with `cSnowdriftIntensity`/`cSnowdriftColor` and slope/shadow/height reductions as `sample * cSnowdriftIntensity` over `cLightBuffer[0].LgtDiffuse`; LightningStrength: multiply the lightning flash ramp by `LightningStrength_active` into `cbSkyGen.cLightningBrightness` and use `cLightningTimeOfDay` as the lerp to sky light; MoonSkyStrength: copy the blended value to `cbAtmosphere.cAtmosphereMoonScatterFactor` and apply it as the shader's night-sky scatter scale; SkyBoxPathNight: load the baseline night cubemap through the manager cache and bind it as `cSkyBoxNight` with `cNightSkyUseTexture`, else use the procedural `StarNightColor`; TempVignette: load `TempVignettePath`/`Mode` into the post-process vignette (`posteffect_vignette.fx`, techniques Default/Ice/Heat/Rain/Smog/Solar/Hack) with `cVignetteTexture`/`cVignetteAlpha`, or skip when path empty (all shipped 117 lights empty).

## Job 317 — Anno 117: ash and snow that stay lying (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagent pieces a+refuter and b+c read 2027-01-01 (`deepseek's subagent, not read again by deepseek` where not re-read); parent merged.

**Short answer:** Anno 117 has an AshDensity-driven lying-ash path: the shipped shader's `AshStrength`/`AddAsh` (`functions_wetness.fxh:317-396`) consumes the global `cbPerFrame` `cAsh*` block, and the volcano phase data supplies `AshDensity` (`EnvironmentEffectType2` Id 1; reader `0x142bcbc10`). Separately, Anno 117 ships ambient `SnowDrift` records and `environment.fx` declares `cSnowdrift*`, defines `psSnowDrift`, and has `SnowDrift` techniques whose shader reprojects screen pixels to world positions and applies terrain/intensity masks. This proves shipped data and shader source exist, not that an executable pass activates or binds them: SnowDrift live pass binding and constant writers remain UNKNOWN. D317 stays AshDensity-only; SnowDrift is unresolved, separate scope. The light's `Snow`/`SnowInfo` inputs feed falling flakes, not `cAshStrength`; absence of Anno 1800's `functions_snow.fxh`/`mSnow`/`cSnowDensity` symbols in the 117 source set does not rule out SnowDrift.

**WRONG, 2027-01-01 by main (Codex Astra, Extra High):** the former “only lying cover is Ash” and “117 ships no lying-snow material” conclusion is wrong; see the corrected scope above and the main SnowDrift recheck below.

**WRONG, 2027-01-01 by main (Codex Astra, Extra High):** the former claim that the phase-time → `cAshStrength` formula was NOT found is superseded by the Job 317 addendum, which documents a phase-time spline. Main rechecked the writer chain, but did not revalidate the complete curve-builder/interpolator formula in this pass.

Legend for `(a)` setting and state over time:
- **WRONG, 2027-01-01 by main (Codex Astra, Extra High):** the heading “No light setting gives lying snow” is too broad: the separate ambient `SnowDrift` block is shipped in Anno 117. The narrower finding below remains: light `Snow` (asset `+0x204`) and `SnowInfo` (`+0x208`) feed falling flakes, not `cAshStrength`. They are read by `0x142571f40` (environment renderer per-frame update, vtable slot 10 `0x145598b18`, object `[0x1472e72e8]`) at `0x142572149..0x142572192`: `s = clamp(Snow + weatherAdd, 0, 1)`; `w_k = clamp((s - 0.25*k) * 4, 0, 1)` for k=0..3 → four `cWeatherVisibilities` flake layers; `cSnowTimer = frac(cSnowTimer + dt_seconds * windStrength * 0.01)` (`0x142572111`, dt from frame clock `V+0x40`). `UseAsh` (`SnowInfo` field, 12 of 37 assets = 1) only switches falling-flake textures via `EF_ASH_SNOW` bit 5 (`environment.fx:132`, `psSnow` `:776-788` `cAshTex0..2`, glow `cAshGlowChance`/`cAshGlowBrighntess`). SnowDrift's live pass remains UNKNOWN; see the main recheck below.
- **WRONG, 2027-01-01 by main (Codex Astra, Extra High):** the heading “The lying cover setting is volcano AshDensity” must not imply this is the only lying-cover path. `AshDensity` is the input for the distinct ash-cover path; SnowDrift is also shipped, but its runtime use remains UNKNOWN (see the main recheck below). The AshDensity reader, fields and three shipped volcano records follow.
  - Dataset `EnvironmentEffectType2` (Id 2658) fields `FoliageDensity` 0, `AshDensity` 1, `RainDensity` 2 (`datasets.xml:4245-4261`). Reader `0x142bcbc10` (1542 B, called from `0x142bcc300` at `0x142bccad1`, stored `+0x70`; name string `0x14564fc40`): `IsActive +0x0`, `FadeStartEffectStrength +0x4`, `FadeEndEffectStrength +0x8`, `MaximumValue +0xc`, `AdditionalStrengthPoints` vector (sub-reader `0x142bcbac0`: `Strength`, `AtPhasePercentage +0x4`, `UseAbsoluteTime +0x8`, `AtPhaseTime +0x10`). Shipped volcano phases (`117 about AshDensity`, assets.xml): 144837 "Phase 2 - Eruption" line 1555334 IsActive 1, FadeEnd 0.4, Max 1, points AtPhaseTime 330000 (omitted = 0) → 480000 = 0.4; 145212 "Phase 3 - Winter" line 1555559 FadeStart 0.4, FadeEnd 1, Max 1, point strength 1 at 420000 ms; 145213 "Phase 4 - Bloom" line 1555753 FadeStart 1, Max 1, point AtPhaseTime 60000 (omitted = 0). Only 3 AshDensity blocks in shipped files, all volcano. **Confirmed 2027-01-01 by drawing (Codex Astra, Extra High) against installed data/current exe: the three 117 records, their listed field values, and the tag-reader field names; the numeric dataset IDs in this sentence were not rechecked.**
- **Runtime value path:** `E = [0x1472e72e8]` (environment renderer) holds 21 floats `E+0x6ec..0x73f`; cbPerFrame writer `0x14256447b` (`0x142564bd0`, 6905 B) copies them verbatim every frame: `0x142566666` ymm0 `[E+0x6ec]` → `[rdi+0x340]` (cb+0x340..0x35f); `0x142566676/67e` ymm1 `[E+0x70c]` → `[rdi+0x360]`; `0x142566686/68e` xmm0 `[E+0x72c]` → `[rdi+0x380]`; `0x142566696/69c` eax `[E+0x73c]` → `[rdi+0x390]` (bytes in helper). Offset map `env = 0x6ec + (cb - 0x340)`; cbPerFrame layout derived from `constants.fxh:61-280`, anchored on `cGlobalFlags` 0xa4 and `cExposure` 0x150: `cAshAlbedo0 0x340`, `cAshStrength 0x34c`, `cAshAlbedo1 0x350`, `cAshNormalStrength 0x35c`, `cAshHeightmapFactor 0x360`, `cAshHeightmapMidlevel 0x364`, `cAshScale 0x368`, `cAshNoiseFactor 0x36c`, `cAshNoiseOffset 0x370`, `cAshNormalYNone 0x374`, `cAshNormalYFull 0x378`, `cAshGloss 0x37c`, `cAshNoiseRoughness 0x380`, `cAshDistort 0x384`, `cAshAlbedoNoiseFreq 0x388`, `cAshAlbedoMax 0x38c`, `cAshAlbedoDistort 0x390`. **The source-range copy was rechecked 2027-01-01 by drawing (Codex Astra, Extra High); the named destination-offset map above was not reconciled in this pass.**
- **WRONG, 2027-01-01 by drawing (Codex Astra, Extra High):** the specific claim that the writer of `env+0x6f8` (`cAshStrength`) was NOT FOUND in plain code, that its evaluator was likely protected, and that `env+0x6f8 ← AshDensity` was only INFERRED. Current code shows the type-indexed curve path ending in a write to weather `+0x2ac`, then the environment update copies that field to `+0x6f8` (or writes zero at its gate). This corrects the writer claim only; the source of the other `cAsh*` constants and the old `.fxo` LocalDefines sweep were not rechecked and remain UNKNOWN/not revalidated.

How the shader puts the cover on `(b)` (shipped 117 source, proven):
- `functions_wetness.fxh:317-369` `float4 AshStrength(positionWS, normalWS, height)`:
  - `pos = cAshScale * positionWS`; `pos.xz += cAshDistort * (SamplePerlinNoise(pos.xz + (-0.2,0.935)).x, SamplePerlinNoise(pos.zx - (-0.2,0.935)).x)`; `maxd = max(MaxComponent(|ddx(pos)|), MaxComponent(|ddy(pos)|))`; `detail = min(0.5*log2(0.5/maxd), 8)`; `ash3 = 5 * FbmGradPerlin(pos.xz / 16, detail, 0.5*cAshNoiseRoughness, lacr=4, true)`; `ash = float4(ash3.x, 0, ash3.y, ash3.z)`.
  - `fac = cAshNoiseFactor * LinearStep(cAshNormalYNone, cAshNormalYFull, normalWS.y) * max(1 - cAshHeightmapFactor*height, 0)` — normal's height (`normalWS.y`) and optional height map; the mask is procedural Perlin/Fbm noise (no mask texture).
  - `ash *= fac; ash.w = saturate(ash.w + fac*cAshNoiseOffset); ash *= cAshStrength; ash *= LinearStep(0, 1, positionWS.y); ash.w = min(ash.w, 0.95)` (none at/below sea level 0, full above y=1; weight 0..0.95).
- `functions_wetness.fxh:373-396` `AddAsh`: early-out `if (cAshStrength <= 0.0001) return`; `#ifdef MODEL_STREET ash.w = min(0.9*ash.w - 0.1, 0.62)`; `off = cAshAlbedoDistort * SamplePerlinNoise(cAshAlbedoNoiseFreq*positionWS.xz).xy`; `ashAlbedo = lerp(cAshAlbedo0, cAshAlbedo1, LinearStep(0.6,1,ash.w) * SamplePerlinNoise(cAshAlbedoNoiseFreq*positionWS.xz + off).r)`; `albedo = lerp(albedo, ashAlbedo, LinearStep(0, cAshAlbedoMax, ash.w))`; `ashNormal = normalize(cAshNormalStrength*ash.xyz + float3(0,1,0))`; `normalWS = normalize(lerp(normalWS, ashNormal, LinearStep(0.5,1,ash.w)))`; `gloss = lerp(gloss, cAshGloss, ash.w)`.
- Height map input (`functions_pbr.fxh:347-366`, inside `#if !defined(DISABLE_ASH) && NUM_BONES_PER_VERTEX == 0`, `if (cAshStrength > 0)`): if `HEIGHT_MAP_ENABLED && !ENABLE_SPLINE_RENDERING`, `height = heightMap.sample(TexCoord).r - cAshHeightmapMidlevel`, else 0; then `AddAsh(...)`. Other callers pass height 0. `terrain.fxh:1013-1017` displacement and `:1829` normal are inside comments (inactive); live is `terrain.fxh:1836 AddAsh(..., 0.0)`.
- `water_inland_water.fx:1080-1081`: `foam *= 0.1 + 0.9 * LinearStep(0.8, 0.2, cAshStrength)` (river foam reduced; no albedo cover on water).
- `cAshTex0..2` (`environment.fx:276-278`, sampled `:776-784` in `psSnow`) belong to falling snow/ash particles + glow (`EF_ASH_SNOW` bit 5), not the cover.
- Materials that take it `(c)`: PBR models through `functions_pbr.fxh:347-366` (`model_pbr.fxh`/`psModelPBRCommon`, `model_vat2/3.fx` non-skinned, `model_street.fx` with `MODEL_STREET` clamp, `model_skin/hair` only if `NUM_BONES_PER_VERTEX == 0`, `model_decal.fx`/`decal_pbr.fx`/`misc*.fx`/`debug.fx` by source); terrain (`terrain.fxh:1836`); generated grass (`generated_grass.fxh:632-638`); distance cluster (`distance_cluster.fx:362`); inland water foam only. Do not take: `model_icon.fx` (`#define DISABLE_ASH` line 11); skinned/boned (`NUM_BONES_PER_VERTEX != 0`); spline-rendered height map disabled (`!ENABLE_SPLINE_RENDERING`); pure water/ocean/sky/particles/post/GUI; `decal_terrain.fx` (no AddAsh). Per-file check of `model_water.fx`, `model_glass.fx`, `model_tree*.fx`, `model_plant.fx`, `model_grass.fx` and compiled `.fxo` LocalDefines UNKNOWN/not done.

Refuter (a): the specific expectation that light `Snow`/`SnowInfo` supplies lying white/grey cover is WRONG: today's reader and shader code show those inputs feed falling flakes, not `cAshStrength`. Anno 117 also ships separate SnowDrift data and shader source; its runtime binding remains UNKNOWN. The absence of Anno 1800's `functions_snow.fxh`, `mSnow` and `cSnowDensity` from the 117 source set is symbol-specific and does not refute SnowDrift. The AshDensity-driven ash-cover path exists, but this refuter does not establish it as the only lying-cover path. Snow-coloured volcanic winter comes from `cAshAlbedo0/1` values (source of those values UNKNOWN). Old lead `particles-and-effects.md:2916-2917` (mSnow + functions_snow.fxh) is Anno 1800 only (WRONG/absent in 117); `0x1422f5d20` Snow→+0x204 and `UseAsh` confirmed today; `about AshDensity` reader/fields/3 blocks confirmed 2027-01-01.

**WRONG, 2027-01-01 by main (Codex Astra, Extra High):** the narrow refutation of `Snow`/`SnowInfo` as the source of lying cover still stands, as does the symbol-specific absence above. The broader conclusion that Ash is Anno 117's only lying cover is wrong; the installed data and shader source include SnowDrift, while its live pass and constant writers remain UNKNOWN.

Bottom line for drawing: the shipped shader path consumes `cAshStrength` for its cover calculation. **WRONG, 2027-01-01 by drawing (Codex Astra, Extra High):** the old statement that phase-time strength was pending because its writer was not found. The writer path is now identified above; the detailed curve-builder/interpolator formulas were not fully revalidated in this pass. The viewer implementation remains blocked on the files-owned input contract in the drawing recheck below.

### Job 317 addendum — writer of cAshStrength and phase-time spline (2027-01-01)

**Phase timer and fraction below, confirmed in part 2027-01-01 by drawing
(Codex Astra, Extra High).** The normal and fade equations apply after successful lookups.
The second lookup can also fail and force the normal equation. See D317 phase source
and transition input below. The complete timer and spline remain unverified here.

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper 317_c read 2027-01-01 (deepseek's subagent, not read again by deepseek). **Wanted (a) is now answered as a memoryless cubic spline of phase time (no `dt` rate):**
- **Writer of `E+0x6f8` (`cAshStrength`):** slot 10 `0x142571f40` at `0x142571ff7` `mov dword ptr [rbx+6F8h],eax` (`89 83 F8 06 00 00`), `eax = dword ptr [weather+0x2ac]` loaded at `0x142571fe2` (`8B 80 AC 02 00 00`) from `weather = q[scene+0x90]`, `scene = q[q[0x1472e7260]+0x20]`; if gate `b[q[0x14746f0c8]+0x3c0]==0` (`0x142571f80`) writes 0 at `0x14257246d` (`C7 83 F8 06 00 00 00 00 00 00`). Ctor `0x142570cd0` initialises ash block `+0x6ec..+0x73f` with defaults (`+0x6f8` high dword of `q[arg1+0x6f4]=0x3d7df3b6` at `0x1425710ea` → 0.0f; values: +0x6ec 0.062, +0x6f0 0.062, +0x6f4 0.062, +0x6f8 0.0, +0x6fc 0.09, +0x700 0.113, +0x704 0.125, +0x708 0.2, +0x70c 2.0, +0x710 0.5, +0x714 0.1, +0x718 0.668, +0x71c 0.41, +0x720 0.53, +0x724 0.82, +0x728 0.3, +0x72c 0.5, +0x730 0.06, +0x734 0.017, +0x738 0.75, +0x73c 1.4; `E = q[0x1472e72e8]`, vtable `0x145598ac8`, stored at `0x142571238`). Per frame `E+0x6f8 = (gate != 0 && q[world+0x20] != 0) ? float[q[q[q[world+0x20]+0x90]+0x2ac]] : 0`.
- **Writer of `weather+0x2ac`:** `0x1422ed9e0` at `0x1422eda3c` (`f[q[v1+0x90]+0x2ac] = strength`); scene selection `v1 = q[q[0x1472e7260]+0x28]` for arg3==−1, else `q[CRenderInterface+0x1c0 + arg3*8]` if index valid and update flag `&0x20==0` and kind `&0x1f==14` (`CRenderInterface = q[0x14746f878]`); reached from `CVolcanoEruptionManager` via `0x142d33620 → 0x1422ed9e0` direct/command 307 (`0x1422c0ae0` case 307 at `0x1422c7a2c`). Weather object ctor `0x142502de0` (0x2B0 B, `+0x2ac=0` at `0x142502fc5`). Identity scene-list entry `arg3` with `q[world+0x20]` INFERRED (same layout; main scene likely 0).
- **Phase timer and fraction (per tick, ms from session clock `q[q[0x1472e6600]+0x98]+0x64` or state kind 8 `q[state+0x618]`):** `0x142d2ec50` (called by slot 51 `0x142d349e0`): `PhaseTime(+0xf0) = PhaseTimeModifier(+0xd8) − PhaseStartTimestamp(+0xc8) + v1`; `VFXTime(+0x100) = PhaseTime + VFXOffset(+0xf8)`; if `0x142d35a50` first phase of config equals current (Roman first phase 145352 Phase 0 Inactive) refresh `PhaseStartTimestamp = v1`; phase end `PhaseEndTime(+0xe0)` from Duration block (`BaseDuration +0x10`, + rand(MinAdded +0x18, MaxAdded +0x20), overtime flags +0x28/+0x29, FirstBaseDuration +0x2a/+0x30/+0x38; reader `0x142bcbd0`); shipped durations Eruption 480000 + rand(0,120000), Winter 3000000 + rand(0,600000), Bloom 3600000 + rand(900000,1800000) + template AddOvertimeToAccumulatedOvertime=1; `FadeInNextPhaseWhenTimeLeft` F = `q[phase+0x148]` (template 10000 ms; 144837 overrides 20000). Fraction `0x142d2bbe0` (slot 14): if game active/DLC; `F=q[phase+0x148]`, `R = PhaseEndTime − F`; if `R<=0 or F<=0` t=0; else if `PhaseEndTime − VFXTime > F` **t = VFXTime / (PhaseEndTime − F)** (normal); else **t = (VFXTime − (PhaseEndTime − F)) / F** (last F ms fade window).
- **Spline evaluation:** `0x142d33620(manager, t, currentPhaseGuid)` loops type 0 FoliageDensity / 1 AshDensity / 2 RainDensity (`EnvironmentEffect` at `phase+0xd0+type*0x28`): if `b[+0x0] IsActive`: `M = f[+0xc] MaximumValue`; `out = 0x144de3620(curve = manager+0x240+type*0x50, &out_pair, t)`; **`strength = clamp(M * out.y, 0, M)`** (`0x142d336f5..370b`) → `0x142d33150(type 1 → 0x1422ed9e0)`. Curve point format 28 B (`+0x4 ch0(x)`, `+0x8 ch1(y)`, offsets at +0xc/+0x10 bw, +0x14/+0x18 fw); tangent scale 1/6 (`0x144de34ec 0x3e2aaaab`); `0x144de3620` finds left/right by `xq=t*maxX`, `u=(xq−left.x)/(right.x−left.x)`, `a=(1−u)²; t5=u*3a; t6=a(1−u); t7=u²·3(1−u); t8=u³`; `out = (left + left.fwd)*t5 + t6*left + (right + right.bwd)*t7 + t8*right` (cubic Hermite/Bezier, central difference tangents `(next−prev)*1/6`). **No dt/rate growth or melting exists** (NOT FOUND; 1800 weather density is different, not 117).
  **WRONG as a literal algorithm**, Drawing (Codex desktop, Astra, Extra High),
  2027-01-02. Search uses accumulated keys, distinct from X. The scale is
  at least one. See D317 interpolation below for the finite-input formula.
  The last absence claim was not established by this recheck.
- **Curve builders:** normal `0x142d33a00` (called at StartPhase `0x142d30eb8`): reset curve; first `(0, FadeStartEffectStrength)`; AdditionalStrengthPoints (24-B `Strength +0, AtPhasePercentage +4, UseAbsoluteTime +8, AtPhaseTime +0x10`): UseAbsoluteTime!=0 → skip if `AtPhaseTime >= PhaseEndTime`, else x=`AtPhaseTime/PhaseEndTime`, y=Strength; else require 0≤AtPhasePercentage≤1 and 0≤Strength≤1 → x=AtPhasePercentage; sort ascending x, add; last `(1, FadeEndEffectStrength)`; boundary tangent rewrite if previous phase: xdiff=`−prev.F/max(E−prev.F,1)`, ydiff=`prev.FadeEnd(type)−cur.FadeStart(type)`, norm → first `+0xc=nx,+0x10=ny`, last `+0x14=1,+0x18=0` (stored; evaluator uses left.fwd/right.bwd inside [0,1]). Fade curve `0x142d33760` (last F ms): two points `(0, cur.FadeEnd)` → `(1, next.FadeStart)`; boundary tangent from next first AdditionalStrengthPoint (`baseX=AtPhasePercentage/F, baseY=Strength`) or else `baseX=(next.BaseDuration−F)/F, baseY=next.FadeEnd`; dy=baseY−y1, dx=baseX, normalized → first `+0xc=−1,+0x10=0`, last `+0x14=tx,+0x18=ty`; then at phase end rebuild normal curves (`0x142d34aa7..aac`).
- **Shipped AshDensity phase curves (`tools/settings/anno117/assets.xml`, confirmed 2027-01-01):** 144837 Phase 2 Eruption IsActive 1 FadeEnd 0.4 Max 1 FadeStart 0; points (0,0), (330000/E,0), (480000/E,0.4), (1,0.4), E=480000±rand(0..120000), F=20000 → strength 0 until 330000 ms, grows 0→0.4 by min(480000,E) (cubic Hermite), holds 0.4, last F blends 0.4→0.4 constant. 145212 Phase 3 Winter FadeStart 0.4 FadeEnd 1 Max 1, point (420000/E,1), E=3,000,000+rand(0..600000), F=10000 → curve (0,0.4),(420000/E,1),(1,1): 0.4→1 over first 420000 ms, holds 1, last 10 ms blend 1→1. 145213 Phase 4 Bloom FadeStart 1 FadeEnd 0 Max 1, point (60000/E,0), E=3,600,000+rand(900000..1800000), F=10000 → melts 1→0 over first 60000 ms / E then 0. 145352 Inactive/144831 Prelude have no AshDensity block (IsActive 0 → no update; slot 48 `0x142d2ba90` zeroes strengths when scheduler inactive). Numeric examples E=480000: VFXTime 330000 → t=330000/460000=0.71739, point x=0.6875 y=0; VFXTime 480000 → fade t=1 → 0.4; VFXTime 470000 → t=0.5 → 0.4; 0..~328000 → 0. For 145212 E=3,000,000 at VFXTime=420000: t=420000/2990000=0.14047, point x=0.14 y=1 → 1. CVolcanoEruptionManager vtable `0x1456d0aa8` (slots 14 `0x142d2bbe0`, 48 `0x142d2ba90`, 51 `0x142d349e0`, 54 `0x142d2b7e0`, 22 serializer `0x142d34ad0` with field names PhaseStartTimestamp +0xc8, PhaseTimeModifier +0xd8, PhaseEndTime +0xe0, PhaseTime +0xf0, VFXOffset +0xf8, VFXTime +0x100, AccumulatedOvertime +0x108, CurrentPhase +0xc0, SchedulerIsActive +0xbc); curve array 3×0x50 B at manager+0x240 (index 0/1/2 = Foliage/Ash/Rain). Protected: clock getter `0x14e09ecd0` via `0x142fb5230` (protected part, obfuscated), queue index `0x14e965c80` via `0x143182ee0` (protected part), weather scene alloc `0x14af04bd0` (protected part). INFERRED: scene-list arg3 identity with `q[world+0x20]`; tangent fallback when norm==0 in `0x142d33760`; last call float argument in builders. UNKNOWN: exact gameplay trigger leaving Inactive first phase.

### Drawing recheck — Job 317 dependencies (2027-01-01)

drawing (Codex Astra, Extra High), 2027-01-01. This confirms only the dependencies stated below; the rest of the earlier DeepSeek answer remains an unverified lead.

- **Installed data and reader — confirmed.** `both about AshDensity` on the installed games reports no Anno 1800 entry and three Anno 117 `VolcanoPhase` records (144837, 145212, 145213), with the values listed above. It identifies `0x142bcbc10` as the reader of `AshDensity`; its job is to parse `IsActive`, fade values, `MaximumValue`, and `AdditionalStrengthPoints`. Our Rust viewer has no consumer for this record. Find it again by the `AshDensity` and child-field strings in the installed assets and by the reader's tag strings; verify with `both about AshDensity`.
- **Runtime writer — confirmed in today's executable.** The current `short` map identifies `0x142d33620` as the type-indexed curve evaluator and type 1 as `AshDensity`; raw code calls the evaluator at `0x142d336f0` and dispatches at `0x142d3371f` to `0x142d33150`. That dispatcher calls `0x1422ed9e0` at `0x142d3343a`; raw `0x1422eda3c C5 FA 11 88 AC 02 00 00` stores the supplied float to the selected weather record `+0x2ac`. Our viewer uses none of this. Re-find the chain by those call instructions and the store bytes; the curve-builder and interpolation formulas were not fully revalidated here.
- **Environment-to-shader copy — confirmed as a source-range copy.** Vtable slot 10 at `0x145598b18` is `0x142571f40`; raw `0x142571fe2 8B 80 AC 02 00 00` reads the weather record `+0x2ac`, `0x142571ff7 89 83 F8 06 00 00` writes it to the update object's `+0x6f8`, and `0x14257246d C7 83 F8 06 00 00 00 00 00 00` writes zero on the gated path. Per-frame writer `0x142564bd0` copies the global source range `+0x6ec`, `+0x70c`, `+0x72c`, and `+0x73c`; raw load/store sites are `0x142566666/66e`, `0x142566676/67e`, `0x142566686/68e`, and `0x142566696/69c`. The viewer uses none of these writes today. Find them by the shown byte patterns; the destination-base/constant-buffer offset mapping above was not reconciled in this pass.
- **Shipped shader path — confirmed from installed `shaders.rda`.** `data/shaders/include/functions_wetness.fxh` (18,122 bytes) defines `AshStrength` and `AddAsh`; `terrain.fxh:1836` calls `AddAsh` on terrain. `constants.fxh` declares the `cAsh*` fields. `rust/render` has no ash shader implementation. Re-find after an update by these archive paths and symbol names; this confirms the terrain shader path, not complete material/pass coverage.
- **Files-owned runtime contract — missing.** `rust/files/src/phases.rs::Phase::of` reads phase sequence, start, duration, ambient and lava fields; `Effect::of` reads `VisualEffectConfig`. Neither exposes `EnvironmentSettings/EnvironmentEffect/AshDensity`, and `rust/files/src` contains no `AshDensity`/`EnvironmentEffect` reader. The needed contract is the per-phase `IsActive`, `FadeStartEffectStrength`, `FadeEndEffectStrength`, `MaximumValue`, and `AdditionalStrengthPoints/Item/{Strength,AtPhasePercentage,UseAbsoluteTime,AtPhaseTime}`. Request that reader contract from `files`/`main`; do not duplicate parsing or guess defaults.
- **Main recheck — files contract gap.** main (Codex Astra, Extra High), 2027-01-01: installed
  `both about AshDensity` again reports no Anno 1800 entry and three Anno 117 `VolcanoPhase`
  records. Current `117 short 0x142bcbc10` and raw `code` confirm the XML reader reads
  `IsActive` at `+0x0`, `FadeStartEffectStrength` at `+0x4`, `FadeEndEffectStrength` at
  `+0x8`, `MaximumValue` at `+0xC`, and `AdditionalStrengthPoints` into the vector beginning
  at `+0x10`; its item reader `0x142bcbac0` reads `Strength` at `+0`, `AtPhasePercentage`
  at `+4`, `UseAbsoluteTime` at `+8`, and `AtPhaseTime` at `+0x10`. Current
`rust/files/src/phases.rs::Phase::of` reads phase sequence/start/duration/ambients/lava
  and also phase GUID/name; `Effect::of` reads the `VisualEffectConfig` payload. Current source
  search finds no `AshDensity` or `EnvironmentEffect` reader; `anno_research` reports no Rust
  consumer. Find this again with `both about AshDensity` and the named reader strings/calls. This
  confirms the input gap only; the engine phase-curve formula and rendering pass remain
  unverified by this recheck.
- **Revalidation update, 2027-01-01 by main (Codex Astra, Extra High):** the earlier no-lying-snow assertion is now checked and overbroad/WRONG; see “Main recheck — SnowDrift evidence correction.” Still not revalidated: other `cAsh*` writers, complete cbuffer offsets, the detailed phase-duration/fade formulas, and full material coverage. No viewer run; no drawing implementation until the files-owned input contract exists.

### Main recheck — SnowDrift evidence correction (2027-01-01)

main (Codex Astra, Extra High), 2027-01-01.

- **Installed data and reader — PROVEN.** `both about SnowDrift` reports Anno 117 ambient records containing `SnowDrift`. In today's installed `Anno117.exe`, `0x1422f64d1` (`48 8D 05 20 1D 27 03`) loads the `"SnowDrift"` tag at `0x1455681f8`; `0x1422f653c` (`E8 AF E3 FF FF`) calls child reader `0x1422f48f0` into the light record at `+0x240`. That child reads `Color`, `Intensity`, `ShadowIntensity`, `Stretch`, `Speed`, `Scale` and `SwitchSpeed`. *What it does:* reads each ambient area's SnowDrift values. *Viewer:* no Rust consumer (`both about` reports none). *Find it again:* the `SnowDrift` tag and child-field strings, plus the tag-load and child-call bytes above.
- **Shipped shader and texture — PROVEN.** Today's installed archive search finds `data/base/graphics/engine/environment/snowdrift.dds` in `graphics_engine.rda`. The 273 `.fx`/`.fxh` sources extracted from Anno 117 include `data/shaders/fx/environment.fx`: it declares `cSnowdriftIntensity` and `cSnowdriftTexture` (lines 211 and 300), defines `psSnowDrift` (2626), and declares `SnowDrift` and `SnowDriftEgypt` techniques (5685–5711). A full search of those sources finds no `functions_snow.fxh`, `mSnow` or `cSnowDensity`; that is a symbol-specific absence, not evidence against SnowDrift. *Viewer:* no SnowDrift consumer. *Find it again:* the archive paths and `cSnowdrift*`, `psSnowDrift`, `SnowDrift` symbols.
- **Runtime use — UNKNOWN.** This recheck proves shipped ambient inputs and shader source only. Which executable pass binds or activates the techniques, its constant-buffer writers and inputs, and the activation conditions were not traced. Do not implement SnowDrift under D317 or claim it is active; keep D317 AshDensity-only and SnowDrift as separate unresolved scope.


### D317 — Anno 117 ash records before sequence selection

drawing (Codex Astra, Extra High), confirmed 2027-01-01. This qualifies both “omitted = 0”
entries above. Zero is the initial point strength. Inheritance can change that input.

1. **PROVEN, installed data.** Reproduce with `both about AshDensity`,
   `117 about PhaseSequence` and `117 files <maindata> /assets.xml /properties.xml --out <scratch>`.
   Stream config.rda's data/base/config/export/assets.xml. The only PhaseSequence
   tags are at lines 1555210 and 1555280 (Prelude 144831 and Eruption 144837).
   AshDensity is at 1555334, 1555559 and 1555753 (Eruption 144837, Winter 145212,
   Bloom 145213). Of four points, two omit Strength and all omit AtPhasePercentage.
   Eruption omits the start strength and Bloom the end strength. No VectorElement
   or InheritedIndex occurs in these three phase records. The exported properties.xml
   gives PhaseSequence Action Legacy and Info LegacyDefault at 10659, with no
   EnvironmentEffect or AdditionalStrengthPoints element in that file.
2. **PROVEN, initial state.** Find EnvironmentSettings in phase reader
   0x142bcf1b0. At 0x142bcfe63..0x142bcfec5 it selects the source phase's
   settings at +0x88 or calls 0x142bcd590 for the default, copies settings and
   passes the source to 0x142bcc300. The default initializer calls 0x142bccd20
   at 0x142bcd609 (E8 12 F7 FF FF). The loop starts at the first fade field
   +0x4c, advances 0x28 bytes and runs three times (48 83 C3 28 83 FF 03).
   Its first-initialization branch at 0x142bcce87..0x142bcceb9 clears the vector,
   active byte and all three floats. These are initial values only. The separate
   ContainerValues / EnvironmentEffect reader 0x142bcd090 can populate the
   shared defaults. It clears and reads the point at 0x142bcd405..0x142bcd41b
   and resets the effect and reads it at 0x142bcd4a0..0x142bcd4c2.
3. **PROVEN, override order.** Find AshDensity in 0x142bcc300. At
   0x142bcca36..0x142bccad1 the source is the supplied settings +0x70 when present.
   The active byte, start, end, maximum and point vector are seeded before the tag
   test. The call E8 3A F1 FF FF reads overrides into destination +0x70.
   The float helper 0x14042e8e0 used by the effect and point readers exits the
   XML lookup on missing node or exhausted siblings via 0x14042ea59 without
   writing the destination (48 8B 5B 30 48 85 DB 75 D9).
4. **PROVEN, point source.** Find VectorElement and InheritedIndex in
   0x142bcbc10. The clear at 0x142bcbd13 is conditional. For an inherited
   index i with source vector [begin,end), the bounds check at 0x142bcc09d
   uses unsigned i < (end − begin) / 24. The source is begin + 24 × i bytes.
   Missing vector metadata, index −1 or absent parent selects the default point.
   An out-of-range index calls 0x142bcbb80 for that same static point.
   Its initialization at 0x142bcc1d7..0x142bcc1ee writes zero strength,
   percentage, absolute-time flag and time. Both append paths (inline and
   0x142bead20 on growth) copy those four fields from the selected source
   before E8 A0 F9 FF FF at 0x142bcc11b calls 0x142bcbac0 to read overrides.

**Viewer MISSING.** None of these rules is used by `rust/files/src/phases.rs` in
this tree. Collect ash inputs by phase GUID before Phase::of requires an explicit
sequence and a resolved number. Otherwise Winter and Bloom disappear before
Phases::playing can look anything up. **UNKNOWN** here are the effective runtime
parent for each phase, any further template or mod overrides, all vector merge modes,
the complete curve calculation and the material pass. No viewer or build run.
Update by Drawing (Codex desktop, Astra, Extra High), 2027-01-01. For the
three installed phase inputs, see D317 effective owner below.

### D317 phase source and transition input, Anno 117

drawing (Codex Astra, Extra High), 2027-01-01. Installed Anno117.exe, 390386168 bytes,
2026-12-10. PROVEN for the following reader and fraction branches only.

1. The phase reader at `0x142bcf1b0` calls `0x142bd1a00` at `0x142bcf1f5`
   (`E8 06 28 00 00`) to select a source property. With A = q[reader + 8],
   it tests B = q[A + 0x40] then, on a missing property, C = q[B + 0x40].
   A null pointer ends the chain. The getter `0x142a2ce90` searches property
   1053 (`B8 1D 04 00 00`, word store at `0x142a2ceaf`). Calls at
   `0x142bd1a41` and `0x142bd1a6b` probe B and C. The first successful
   candidate is queried again at `0x142bd1a80`. No third ancestor is tried
   by this helper. Find it via the reader's first direct call following slot 3.
2. At `0x142bcfe6f` the source is the selected property +0x88, otherwise
   `0x142bcfe78` takes the default. The EnvironmentSettings call at
   `0x142bcfec5` hands this source and destination phase +0x88 to
   `0x142bcc300`. Find FadeInNextPhaseWhenTimeLeft at `0x142bccc6e`.
   `4D 8D 86 C0 00 00 00` at `0x142bccc83` passes settings +0xc0
   (phase +0x148) to the time reader at `0x142bccc92`. Installed config.rda
   templates.xml:26394 supplies 10000 ms. The only explicit override in assets.xml
   is 20000 ms for 144837 at line 1555351. The five VolcanoPhase records have
   no explicit BaseAsset tag. The actual targets of the +0x40 links are UNKNOWN.
3. Find the fraction in `0x142d2bbe0` via `48 8B A8 48 01 00 00 48 8B B7 E0 00 00 00`
   (one hit at `0x142d2bd46`). Let F be the first phase's +0x148 time,
   E manager +0xe0, V manager +0x100, all signed 64-bit ms. Set R = E − F.
   Once the update reaches `0x142d2bd04`, a failed gate or first lookup,
   R ≤ 0 or F ≤ 0 gives t = 0. Otherwise the manager looks up the phase again.
   If either part of this second lookup fails (`74 46` at `0x142d2bd73`,
   `74 39` at `0x142d2bd80`), or E − V exceeds that second phase's F
   (`7F 22` at `0x142d2bd97`), t = float(V) / float(R). Otherwise
   t = float(V − R) / float(F). Both divisions are single precision,
   unclamped before the curve call at `0x142d2bde1` (`E8 3A 78 00 00`).
   Example with successful, stable lookups and E set to the Eruption base
   duration 480000 ms for illustration only, F = 20000 ms. At V = 230000,
   460000, 470000 ms the fractions are 0.5, 0 and 0.5 respectively.

**Viewer MISSING.** No use in rust/files/src/phases.rs yet. Phase start for
playing an animation cannot substitute for the phase transition input used by
the ash curve. Duration randomization, the upstream gate semantics, curve
selection at the transition, effective inheritance and the draw pass remain UNKNOWN here.

**D317 parent selection, drawing (Codex desktop, Codex Astra, Extra High),
confirmed 2027-01-01.** PROVEN for the installed executable. This narrows the
owner of the links in steps 1 and 2. The user label is recorded above.

1. Find the phase constructor `0x142bceb90` by the unique sequence
   `48 89 51 08 48 8D 05 83 4D AD 02 48 89 01` at `0x142bceba2`.
   It stores argument 2 at phase +8 and table `0x1456a3930` at +0.
   In the property factory `0x1429c8720`, the object whose +8 store is
   queried at `0x1429c8748` is saved at `0x1429c8739` and passed as that
   owner at `0x1429d0f80..0x1429d0f86` after allocating 0x268 bytes.
   The other direct caller, table slot 8 at `0x142bd1aa0`, forwards its
   own second argument at `0x142bd1aaa..0x142bd1ac5`. The table slot
   offset +0x40 and the owner link at +0x40 belong to different objects.
2. Slot 1 calls slot 3 at `0x142bcf1ef`. In slot 3 (`0x142bcedb0`),
   `E8 3E 2C 00 00` at `0x142bcedbd` calls the source selector above.
   A null result branches away at `0x142bcedc8`. On success the settings
   copy at `0x142bcee89..0x142bcee97` passes destination phase +0x88
   and source phase +0x88. Slot 1 then queries the selector **again**
   at `0x142bcf1f5`. This second result controls the settings source
   at `0x142bcfe63..0x142bcfe7d` and the override call at `0x142bcfec5`.
3. **No parent proof from BaseAsset.** The only two direct references to
   that string at `0x145640360` pass destinations +0x14 between PhaseNumber
   and UpgradeTarget (`0x14270c979..0x14270c99e`) and +8 after DummyName
   (`0x142a7b20d..0x142a7b231`). Neither establishes which owner is
   linked at +0x40. This search does not exclude other lookup methods.

**Viewer MISSING.** Before resolving an omitted strength in rust/files/src/phases.rs
for rust/render, identify the writer of the factory owner's +0x40 pointer and
the property 1053 registration on each candidate at read time, including
the case of no match. Those targets remain UNKNOWN for Eruption, Winter and
Bloom. No new archive extraction, live phase or material pass check.

### D317 effective owner and omitted strengths for the three shipped ash phases

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01. PROVEN for the
unmodified export path below. This resolves the +0x40 writer and property 1053
question above for the successful XML load. The runtime property object used
as a parent is independent of which phase previously ran in the simulation.

1. **Defaults owner D.** Find the loader by `data/base/config/export/properties.xml`
   and `templates.xml` at `0x142a3292d` and `0x142a3293f`. It saves data B
   at loader+0x40 (`0x142a327c3`). At `0x142a326d0–6eb` it constructs D at
   B+0x148 with a null parent and vtable `0x145687a00`. At `0x142a3272c`
   (`49 89 B6 A8 01 00 00`) it saves D at B+0x1a8, i.e. template map+0x18.
   See [kind 0 dispatch](../data-loading-speed.md) for the path to D's slot 1.
   In the protected part `0x14c8c140d–143c` loops over keys 0 to 1056, calls
   the property factory with D and that key and inserts the result at D+8.
   Find `Properties` just after `81 FE 21 04 00 00 7C D2`. The call at
   `0x14c8c1474` (protected part) enters `0x142a308e0`, which routes
   `DefaultContainerValues` at `0x142a3099d` and `DefaultValues` at
   `0x142a309e8`. These are different input trees.
2. **Why 1053.** In `0x1429d2100` the name map at `0x1472eef20` is filled
   from `0x14568f7e0` (load at `0x1429d2163`). The ordinal starts at zero,
   is stored at map node+0x40 and advances once per 16-byte entry up to
   `cmp esi,421h` (`0x1429d2151/0x1429d21dd/0x1429d2389–23a0`).
   `117 text VolcanoPhase` finds the 12-byte name at `0x14563f1e0`.
   Table row 1053 at `0x1456939b0` points there. The factory at
   `0x1429c8720` first looks up a property at owner+8. On a miss it uses
   RVA table `0x1429d1070` (`8B 8C 82 70 10 9D 02` at `0x1429c87ac`).
   Entry 1053 at `0x1429d20e4` has bytes `72 0f 9d 02` and selects the
   0x268-byte phase allocation at `0x1429d0f72`. The constructor at
   `0x142bceb90` receives this owner at `0x1429d0f86` and sets phase+8.
   The tables' node+0x40 and the owner's +0x40 are different fields.
3. **Template T.** The Templates reader calls `0x142a30e90` with B+0x190
   at `0x142a2e936`. The recursive call at `0x142a30f77` preserves the map.
   At `0x142a30fac–fc3` the constructor takes map+0x18's D and copy flag
   zero. The store `48 89 71 40` at `0x1429c76df` sets T+0x40 to D
   **before** the copy-flag check at `0x1429c774c–74f`. The vtable
   `0x1456879b0` slot 1 reads Name and Properties (`0x142a30c7e–cca`)
   using `0x1429d24d0`. In this reader the found ordinal at `0x1429d25f7`
   goes into the factory at `0x1429d2601`. The returned pointer goes into
   the owner's map at `0x1429d261d–622` before reading the node via slot 1
   at `0x1429d2656`. Installed templates.xml lines 26385–26399 declare
   VolcanoPhase in Properties, with only FadeInNextPhaseWhenTimeLeft = 10000
   under EnvironmentSettings. At `0x142a31117` the named map node receives T.
4. **Phase asset A.** In `0x142a2d5f0` find Template before BaseAssetGUID.
   The map search at `0x142a2d682` returns the node's +0x40 (`0x142a30e6d`).
   A hit jumps at `0x142a2d699` past base lookup. The call at `0x142a2d923`
   builds A with T and copy flag 1, using the same +0x40 store. During the
   property copy, `0x1429c7c10–c33` passes A to slot 8, then inserts the copy
   under the original ordinal. For the phase this is `0x142bd1aa0` in table
   `0x1456a3930`, which forwards A to the phase constructor. The Values call
   at `0x142a2d98d` uses `0x145687af0` slot 1, the same overlay reader as T.
   Thus the first 1053 lookup at `0x142bd1a41` finds T's phase for A and
   D's phase for T. The second probe is unnecessary in these cases. The
   getter at `0x142a2cea3–eb8` loads `B8 1D 04 00 00` and searches owner+8.
5. **Ash defaults.** Confirmed the constructor, settings and missing-float
   paths above. D's constructor initializes phase+0x88 at `0x142bcebfd`.
   Find `BA 28 00 00 00 41 B8 03 00 00 00` at `0x142bcc2db`. It makes
   three 0x28-byte records with `0x142bcbbf0` (zero scalar fields and empty
   vector) and runs the shared initializer at `0x142bcc2ef`. In the defaults
   registrar `0x1429da511–534` uses the same VolcanoPhase name row. The
   EnvironmentSettings gate at `0x142bce6d9–0x142bce70a` and EnvironmentEffect gate
   at `0x142bcd383–3a7` must be reached for a shared effect override.
   Installed properties.xml lines 10657–10695 have neither environment
   subtree under VolcanoPhase. The template does not override ash either.
   In `0x142bcf1b0`, the selection at `0x142bcf1f5` supplies parent+0x88 at
   `0x142bcfe6f`, copied before the XML overlay. At `0x142bcca36–ad1`,
   `0x145659a30` selects the name AshDensity. Missing floats retain the
   seeded values. With no VectorElement, `0x142bcbe2a` takes the default
   point branch. Both append routes at `0x142bcc0e8–0x142bcc10b` initialize the
   point before `0x142bcc11b` reads its fields. Thus an omitted strength
   in these **installed inputs** resolves to zero. There is no general
   instruction to turn a missing field into zero.

Reproduce with `117 asset <GUID> --only VolcanoPhase` for each row plus the
installed export templates and properties. Times below are raw file values.
All three are active with maximum 1. All points use absolute time and omit
AtPhasePercentage. A star marks a resolved omission in the ash inputs.

| Phase | Start | End | (AtPhaseTime, Strength) | FadeInNextPhaseWhenTimeLeft |
|---|---:|---:|---|---:|
| Eruption 144837 | 0\* | 0.4 | (330000, 0\*), (480000, 0.4) | 20000 own |
| Winter 145212 | 0.4 | 1 | (420000, 1) | 10000 template |
| Bloom 145213 | 1 | 0\* | (60000, 0\*) | 10000 template |

**Viewer MISSING.** These addresses are not used by `rust/files/src/phases.rs`.
Keep authored omissions distinguishable through overlay resolution, identify
ash by GUID before the sequence check and scope the reader to EnvironmentEffect
then AshDensity. For example Bloom's next point with percentage 0.08 belongs
to RainDensity. UNKNOWN for mods, other vector modes, active phase pairing,
curve and pass integration. No live or visual claim.

### D317 curve inputs and transition order, Anno 117

drawing (Codex Astra, Extra High), 2027-01-01. **Confirmed in part** for the curve
builders in the Job 317 addendum. Installed build as above. Each byte pattern
below matched once. These inputs are missing from the viewer's volcano path
in rust/files/src/phases.rs. They determine when ash reaches each strength.

1. **PROVEN, update branch.** After its gates and phase lookup, the manager
   update `0x142d349e0` computes D = E − V in signed ms at `0x142d34a75..0x142d34a7c`.
   Find `80 BF 30 03 00 00 00 75 18 48 3B 98 48 01 00 00` at `0x142d34a83`.
   When byte +0x330 is zero and D ≤ F, set it to 1 and call the fade builder
   at `0x142d34a9f`. Then, independently, if D ≤ 0, call the ordinary builder
   at `0x142d34aac` and clear the byte. Both calls can occur on one update if
   time skips past the boundary. At E = 480000, F = 20000, V = 460000 ms,
   an initially clear flag takes the fade branch only.
2. **PROVEN, ordinary points.** Find `48 8B 47 0C 49 8B 8F E0 00 00 00 48 3B C1`
   at `0x142d33bc6` in `0x142d33a00`. A point with the absolute flag set
   skips on signed time A ≥ E (`7D 64`). Otherwise the appended pair is
   (float(A) / float(E), strength), even if outside the percentage branch's
   range. The denominator is the full phase time E, not R. With E set to
   144837's base 480000 ms, the 330000 ms point gives x = 0.6875 and the
   480000 ms point is excluded. The alternate branch `0x142d33c01..0x142d33c20`
   accepts percentage and strength only if both are ordered and within [0,1],
   then appends them in that order at `0x142d33c35`.
3. **WRONG if simplified to exact real arithmetic.** The fade builder
   `0x142d33760` gets a second phase identifier from `0x142d2fc90` at
   `0x142d337a8`. For the second phase's nonempty point list, the tangent
   calculation uses its first percentage divided by float(F) and its strength
   as (u,y), without checking UseAbsoluteTime (`0x142d338b5..0x142d338de`).
   For an empty list it uses (float(second phase duration field +0x10 − F)
   / float(F), second end strength). Find `C4 C1 72 58 D1 C4 41 6A 5C C1 C5 FA 5C FF`
   at `0x142d338e2`. In single precision dx = (u + 1) − 1 and
   dy = y − second start strength. With L = sqrt(dx² + dy²), use
   (dx × (1/L), dy × (1/L)) if L > 0 and (0,0) otherwise
   (`0x142d33907..0x142d3392a`). Preserve the two rounded operations on u.

**UNKNOWN** here are the second identifier's selection rules, ordering relative
to the fraction evaluation, the actual duration used on each run, final curve
interpolation and live drawing. No viewer run.

### D317 second identifier for an Anno 117 fade

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-02. The
selection below resolves the identifier question above. It is conditional on
the region, current phase and manager flag. It does not identify a live pair.

1. **Installed inputs.** Asset 144830 in config.rda assets.xml lines
   1556330–1556356 has one ConfigPerRegion item, Roman, VolcanoAsset 144835.
   Its Phases list in file order is 145352 Inactive, 144831 Prelude,
   144837 Eruption, 145212 Winter, 145213 Bloom. Only Prelude and Eruption
   explicitly set PhaseGUIDAfterAbortion, both to Inactive (1555255, 1555396).
   Find the region list by ConfigPerRegion at `0x142bca548`. Its reader
   `0x142bca500` calls `0x142bc8310` on the new 0xb0-byte item at
   `0x142bca948–a955`. Region goes to the first word (`0x142bc83b9`),
   VolcanoAsset to +4 (`0x142bc83d3–83e3`). The ordinary Phases append at
   `0x142bc8718–8763` advances the end by four and reads Phase to end − 4
   (`4D 8B 44 24 18 49 83 E8 04`). The item holds start/end at +0x10/+0x18.

2. **Region.** The query at `0x142d2fca7` calls `0x142d2df30`. Find
   `BA BE 35 02 00 48 8B 01 FF 50 18` at `0x142d2df3d` for the lookup of
   144830, then property getter `0x142a2cfd0` (ordinal 1054, `B8 1E 04 00 00`).
   `0x142d2df5d–df66` obtains a word from `0x140b93ba0` (GetRegionGUID path,
   result field +0x10 at `0x140b93be5`) and a flag from `0x142d35520`.
   For initialized global G, take P = q[G − 8 + 0x298]. The flag is false
   for null P or zero q[P + 0xe0]. Otherwise the index is
   `(q[P + 0xd0] − 1) & q[P + 0xd8]`. Read the indexed pointer from the
   pointer array at P +0xc8. Test its target's dword +8 against 3728, 3729,
   87356 or 87355 (`0x142d35546–558f`, find `81 F9 90 0E 00 00`).
   The meaning of those four IDs is UNKNOWN. The scan at
   `0x142d2df6b–dfad` takes the first entry whose word matches the query or
   whose word equals 1 while the flag is set. It rejects that entry when
   VolcanoAsset is zero. It does not make a second pass for an exact match.

3. **Next ID.** The fade builder reads current ID from manager +0xc0
   (`0x142d33776`), resolves it and calls `0x142d2fc90` at `0x142d337a8`
   (`E8 E3 C4 FF FF 85 C0`). Missing region record or empty phase list
   returns zero. For a nonempty list, find the **first** match for current
   (`0x142d2fcc4–fcdd`). With N = (end − start) / 4, take its index +1
   when less than N and index 0 on a miss or wrap (`0x142d2fce1–fd08`).
   With manager byte +0x128 clear (`40 38 B5 28 01 00 00` at
   `0x142d2fd12`), return that candidate. Thus for the installed Roman
   order Eruption leads to Winter, Winter to Bloom and Bloom to Inactive.

   When set, `0x142d2fd22–fd44` resolves the **candidate**, gets its phase
   via `0x142a2ce90` and uses phase +0x20c if nonzero, otherwise the
   candidate. The tag PhaseGUIDAfterAbortion leads to this field through
   `0x142bd0c37–0c5e` (`4D 8D 85 0C 02 00 00`). For current Prelude this
   looks up Eruption's override and gives Inactive. A missing candidate
   property is not a proven fallback. The builder skips the lookup of a
   zero result at `0x142d337ad–37af`.

**Viewer MISSING.** `rust/files/src/phases.rs` only collects VolcanoAsset
from that balancing record. Preserve region list order and all GUIDs before
sequence filtering. The flag writer, exact session activation, transition
timing relative to evaluation, curve interpolation and drawing remain UNKNOWN.
Static proof only. An offline call stopped at the uninitialized asset service
in `0x142d2df42`, before its virtual lookup.

### D317 abort flag before the next Anno 117 phase

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-02. This
resolves the flag writer above for the phase-switch path with valid records.

1. **Installed data.** Of the five phases listed above, only Prelude
   explicitly sets CanAbortAfterThisPhase = 1, AbortValue = 0.7,
   AbortModifier = 0.2 and NextPhaseDurationReductionModifier = 0.55
   (config.rda assets.xml around line 1555255). Its own PhaseGUIDAfterAbortion
   and Eruption's are both 145352. Find these tag names together in
   `0x142bcf1b0`. Their destinations in order of the four names above
   are +0x201, +0x204, +0x208 and +0x210 at `0x142bd0bce`, `0x142bd0bfa`,
   `0x142bd0c23` and `0x142bd0c78`. The GUID is +0x20c as above.
2. **Order.** The initializer clears +0x128 at `0x142d2b0bd`
   (`C6 83 28 01 00 00 00`). In `0x142d304a0` the phase-switch path
   stores the current GUID at +0xc0 (`0x142d306ad`, `0x142d306fb`),
   clears +0x128 at `0x142d3072f`, then calls the flag writer
   `0x142d2e8a0` at `0x142d30941` **before** calling the next-ID
   query at `0x142d3094c`. Find `E8 5A DF FF FF 4D 8B F4 48 8B CE`.
3. **Decision.** The tests at `0x142d2e901–e93e` skip the decision when
   manager byte +0xbd is nonzero, current GUID is zero or its phase
   +0x201 is zero. The keyed state at manager +0x110 is queried for
   the **current** GUID. On an end match its first float A is set to
   zero (`0x142d2e9aa–e9c3`). The lookup uses `0x142d59270`, identified
   by the calls just before the threshold and increment. Compare
   `float(AbortValue − A) > U` at `0x142d2e9e6–e9fe`
   (`C5 F8 2F F0 76 7D`). Equal and unordered comparisons fail.
   No probability clamp precedes this test.
4. **Sample.** The state pointer comes from +0x48 of the result at
   `0x142d2e968–e976`. The call at `0x142d2e9f5` passes limits 0 and 1
   to `0x140458ad0`. After the state update call at `0x140458b4e`,
   let S be the unsigned 32-bit word at state +8 + 4 × index, with
   signed index at state +0. `0x140458b53–8b84` computes
   `U = float((uint64(S) × 1000001) >> 32) / 1000000.0f` for these
   limits (find `48 69 C1 41 42 0F 00 48 C1 E8 20`). The endpoints
   are included. The updater and initial seed are outside this proof.
5. **Effects.** Success adds AbortModifier to A in single precision.
   For nonzero **current phase's** +0x20c, increment that GUID's state
   dword +4 and store the current +0x210 clamped to [0,1] at state +8
   (`0x142d2ea00–ea68`, finite inputs). Set +0x128 even if the GUID
   is zero (`0x142d2ea6d`, `C6 83 28 01 00 00 01`). Failure clears
   +0x128 and A and, with a resolved nonzero override GUID, its state
   +4 and +8 (`0x142d2ea80–eae8`). The subsequent query instead reads
   the **candidate's** +0x20c. Thus on the installed Roman path, from
   Prelude with A = 0 and other gates open, U below the stored 0.7
   redirects Eruption to Inactive. Otherwise Eruption stays selected.

**Viewer MISSING.** `rust/files/src/phases.rs` lacks this state. Do not
infer a selected ash transition from a sequence alone. The +0xbd gate's
origin, complete state lifetime, seed, runtime session, duration modifier
consumer, interpolation and render pass remain UNKNOWN. Static proof only.

### D317 quest gate and two clocks in Anno 117

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-02. This
identifies the +0xbd gate above and distinguishes a phase change from a
preview of the next phase's visual effect.

1. **Manager serialization.** Search for IsPausedViaQuests and
   AbortEruptionAfterThisPhase in `0x142d34ad0`. The address arguments at
   `0x142d34b82` and `0x142d34f3b` bind them to +0xbd and +0x128. Both use
   the same helper at `0x142d34baf` and `0x142d34f68`. SchedulerIsActive
   is the separate byte +0xbc (`0x142d34b3e`). Their initial word at
   `0x142d2b052` is zero (`66 C7 83 BC 00 00 00 00 00`). AbortModifier
   at `0x142d34ee5–4f24` names the manager's +0x110 state, distinct from
   the phase's scalar AbortModifier. The +0xbd test in the flag writer
   thus bypasses the abort decision while paused via quests. Who sets
   the pause during a session is UNKNOWN.
2. **Clock inputs.** The same serializer binds PhaseStartTimestamp +0xc8,
   PhaseTime +0xf0, PhaseEndTime +0xe0, VFXOffset +0xf8, VFXTime +0x100
   and PhaseTimeModifier +0xd8 (calls `0x142d34bf0`, `0x142d34d92`,
   `0x142d34dd6`, `0x142d34fac`, `0x142d34ff0`, `0x142d3525a` in that order).
   The normal update passes zero as argument 2 at `0x142d34a0d–4a19`.
   In `0x142d2ec50`, a clear +0xbc skips the clock writes, **not** the
   later phase check. For an active scheduler, with T the thread state
   from `0x142d2ec8f`, use the session qword +0x98 plus 100 ms if T
   is null or its kind (+0x2c) is 5 or 6. Otherwise use q[T +0x618]
   (`0x142d2ec97–ecc4`, find `48 8B 9B 18 06 00 00`). The older kind-8
   description is incomplete. Call the result now.
3. **Update.** `0x142d35a50` checks global G = q[0x14746ed10] is neither
   0 nor 8 and word[q[G +0x50] +0xb0] is nonzero before querying the
   regional list (`0x142d35a79`). If nonempty and the first entry equals
   CurrentPhase, set PhaseStartTimestamp = now at `0x142d2ecd4`. Then
   `0x142d2ecdb–ecfa` computes, in signed milliseconds,
   `PhaseTime = PhaseTimeModifier − PhaseStartTimestamp + now` and
   `VFXTime = PhaseTime + VFXOffset`. The visual countdown above subtracts
   VFXTime at `0x142d34a7c` (`48 2B 9F 00 01 00 00`).
4. **Change.** With a region record, the branch at `0x142d2ed19–ed38`
   takes the phase change when argument 2 is nonzero or when
   `PhaseTime > PhaseEndTime` and the helper returns true. The comparison
   is strict (`7E 04`). The helper `0x142d2eed0` returns true for a clear
   phase +0x1fa (`0x142d2ef0c–ef13`, `0x142d2f10d`), named by
   AwaitIncidentsAndFestivalsFinished at `0x142bd0b0c–0b21`. Its active
   incident and festival checks remain UNKNOWN. With abort set, the
   successful lookup at `0x142d2ed4a–ed79` sends **current** +0x20c to
   StartPhase (find OnVolcanoPhaseChanged). With abort clear,
   `0x142d2ed86–ed90` sends the next-ID helper's result. The fade lookup
   above can use the **candidate's** override. Both installed overrides
   happen to agree. Do not assume they agree for mods.

**Viewer MISSING.** `rust/files/src/phases.rs` would need both times and
the scheduler state. At equal times with zero VFXOffset, the ordinary
phase-end comparison is false even though the visual countdown has reached
zero. Other transitions, live state and callback ordering remain unverified.

### D317 interpolation of an assembled Anno 117 ash curve

Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-02. For valid
finite inputs, each operation below is single precision.

1. **Keys.** The ordinary and fade builders call the same pair at
   `0x142d33d7b–3d83` and `0x142d33972–397a`. First `0x144de3970`
   walks 28-byte records. At `0x144de39b3–39cd` (find `C4 81 72 5C 44 08 E8`),
   store K[0] = X[0], K[i] = (X[i] − X[i−1]) + K[i−1]. K is at +0,
   X at +4, Y at +8. Cancelling the terms can change rounding.
   Then `0x144de3890` starts S at 1 and uses S = max(X[i], S) at
   `0x144de3910–391b`, writing curve +0x48. This is separate from K.
2. **Lookup.** At `0x142d336f0` (`E8 2B FF 0A 02`) the active effect
   calls `0x144de3620` with curve at manager +0x240 + 80 × effect index.
   Count is (end at +0x10 − start at +8) / 28. Empty returns (0,0),
   one point returns its (X,Y) (`0x144de3654–3676`, `0x144de3878`).
   Otherwise q = t × S. The reverse scan at `0x144de3693` takes the
   last K ≤ q as L. The forward scan at `0x144de36c0` takes the first
   K ≥ q as R. Outside the ordered range take the nearer endpoint
   (`0x144de3836–3877`). For equal keys u = 0, otherwise
   u = (q − K[L]) / (K[R] − K[L]) at `0x144de3732–373c`. At a repeated
   exact key this selects the last matching record's pair.
3. **Both channels.** At `0x144de3740–380b`, v = 1 − u, a = v × v,
   b = u × u. Weights in accumulation order are A = (u × 3) × a,
   B = a × v, C = (b × 3) × v, D = b × u. For each coordinate P,
   return `(((P[L] + forward[L]) × A + B × P[L]) + (P[R] + back[R]) × C) + D × P[R]`.
   Forward offsets are +0x14/+0x18, back +0xc/+0x10. This evaluates Y
   directly in u, without solving for a parameter using the returned X.
   For an ordinary interior point the helper `0x144de3a10` uses adjacent
   differences before multiplying by the scale at curve +0
   (`0x144de3a82–3b19`). For example forward X is
   `((X[i] − X[i−1]) + (X[i+1] − X[i])) × scale`. Reset at
   `0x144de34ec` sets scale to rounded 1/6 (`41 C7 00 AB AA 2A 3E`).
4. **Output.** For nonnegative MaximumValue M, `0x142d336f5–370b`
   clamps M × returned Y to [0,M]. The call at `0x142d3371f` enters
   `0x142d33150`, where index 1 branches to `0x142d33342`. The call to
   `0x1422ed9e0` at `0x142d3343a` is conditional. A nonzero pointer
   at the `0x142d3338a` test can take the other path. This alone does
   not prove drawing.

**Offline check.** Two synthetic records, K = 0,2, (X,Y) = (0.125,0.25)
and (0.875,0.75), zero handles and S = 2 to distinguish lookup keys
from coordinates. Seven direct evaluator calls for t = −0.25, 0, 0.25,
0.5, 0.75, 1, 1.25 returned Y = 0.25, 0.25, 0.328125, 0.5, 0.671875,
0.75, 0.75. This tests the evaluator in isolation. No shipped curve or
renderer was simulated. `rust/files/src/phases.rs` lacks this effect data.
Endpoint edits in the builders, cache consumers, dispatch and final pass
remain separate questions.
