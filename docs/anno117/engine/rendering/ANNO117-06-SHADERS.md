# Anno 117 — shaders: what ships, how it is stored, what is recoverable

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [0. Method, sample sizes, reproduction](#0-method-sample-sizes-reproduction)
- [1. `shaders.rda`](#1-shadersrda)
- [2. HLSL source **does** ship — 296 files](#2-hlsl-source-does-ship--296-files)
- [3. `.fxo` — a FileDB v3 effect document](#3-fxo--a-filedb-v3-effect-document)
- [4. Anno 1800 vs Anno 117 — same framing, different schema and different bytecode](#4-anno-1800-vs-anno-117--same-framing-different-schema-and-different-bytecode)
- [5. DXIL vs DXBC — 420,737 blobs, all DXIL](#5-dxil-vs-dxbc--420737-blobs-all-dxil)
- [6. Effect identity: the path hash chain, and what the exe knows](#6-effect-identity-the-path-hash-chain-and-what-the-exe-knows)
- [7. Shader-adjacent data in the other archives](#7-shader-adjacent-data-in-the-other-archives)
- [8. `shaders-117.csv`](#8-shaders-117csv)
- [9. What is not established](#9-what-is-not-established)
- [10. Evidence index](#10-evidence-index)
- [Appendix A — ten define tables, verbatim](#appendix-a--ten-define-tables-verbatim)
- [11. Deliverables and the five findings that matter](#11-deliverables-and-the-five-findings-that-matter)
- [The ghost effect: a building that is planned, built or upgraded (Claude, 2026-12-26)](#the-ghost-effect-a-building-that-is-planned-built-or-upgraded-claude-2026-12-26)
- [Which sides of a material are drawn (Claude, 2026-12-27, PROVEN)](#which-sides-of-a-material-are-drawn-claude-2026-12-27-proven)
- [12. MT_SHADER / CShaderManager (installed exe, 2026-12-27, job 115)](#12-mt_shader--cshadermanager-installed-exe-2026-12-27-job-115)
- [13. MT_DECAL / terrain: terrain-baked decals (ShaderID 2, decal_terrain.fx), installed exe + shipped data (job 94, 2026-12-27)](#13-mt_decal--terrain-terrain-baked-decals-shaderid-2-decal_terrainfx-installed-exe--shipped-data-job-94-2026-12-27)
- [Job 113 (Anno 117, 2026-12-28, installed exe raw `short`/`code`/`bytes`/`about` + shipped `misc.fx`): the build grid pass (BuildGrid/BuildGridInactive) and GridHighlight — PROVEN unless marked](#job-113-anno-117-2026-12-28-installed-exe-raw-shortcodebytesabout--shipped-miscfx-the-build-grid-pass-buildgridbuildgridinactive-and-gridhighlight--proven-unless-marked)
- [Job 117 (Anno 117, cut-down, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `misc.fx`/`properties.xml`/`assets.xml`/`templates.xml`): who raises GridHighlight and with which place; who gives tile styles 4..11 — PROVEN unless marked](#job-117-anno-117-cut-down-2026-12-29-installed-exe-raw-shortcodebytesabout--shipped-miscfxpropertiesxmlassetsxmltemplatesxml-who-raises-gridhighlight-and-with-which-place-who-gives-tile-styles-411--proven-unless-marked)
- [Job 125 (Anno 117, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `ghost.fx`/`constants_ghost.fxh`/`functions_model.fxh`/`assets.xml`): the look of an object in the player's hand while it is placed — PROVEN unless marked](#job-125-anno-117-2026-12-29-installed-exe-raw-shortcodebytesabout--shipped-ghostfxconstants_ghostfxhfunctions_modelfxhassetsxml-the-look-of-an-object-in-the-players-hand-while-it-is-placed--proven-unless-marked)
- [Job 206 — Anno 117: how the ground plate of a building fades into the terrain (2026-12-30; installed `Anno117.exe` raw `about`/`text`/`short`/`code`/`bytes` + shipped 117 `.fx`/`.fxh`/`.fxm`/`.cfg` extracted with `files`; all code read below `0x1478ed000`; protected parts named, not read)](#job-206--anno-117-how-the-ground-plate-of-a-building-fades-into-the-terrain-2026-12-30-installed-anno117exe-raw-abouttextshortcodebytes--shipped-117-fxfxhfxmcfg-extracted-with-files-all-code-read-below-0x1478ed000-protected-parts-named-not-read)
- [Job 205 — Anno 117: the loose grass and small plants inside a work radius and round a building (2026-12-30, installed `Anno117.exe` raw `short`/`code`/`bytes`/`callers`/`refs`/`field`/`text` + shipped `prop_sets.xml`, `environment.fx`, `generated_grass.fxh`, `functions_grass.fxh`, `shared_grass.fxh`, `constants_grass.fxh`, `prop_visibility.fx`, `prop_generate.fx`, `functions_prop.fxh`, `functions_terrain_internal.fxh`, `model_plant.fx`/`model_grass.fx`, decal cfgs; PROVEN unless marked; no game run; no code ≥ `0x1478ed000` read)](#job-205--anno-117-the-loose-grass-and-small-plants-inside-a-work-radius-and-round-a-building-2026-12-30-installed-anno117exe-raw-shortcodebytescallersrefsfieldtext--shipped-prop_setsxml-environmentfx-generated_grassfxh-functions_grassfxh-shared_grassfxh-constants_grassfxh-prop_visibilityfx-prop_generatefx-functions_propfxh-functions_terrain_internalfxh-model_plantfxmodel_grassfx-decal-cfgs-proven-unless-marked-no-game-run-no-code--0x1478ed000-read)
- [Job 210 — Anno 117: the building in hand's look — shader and shipped-data side (2026-12-30, installed `Anno117.exe` below `0x1478ed000` + shipped `ghost.fx`/`constants_ghost.fxh`/`misc.fx`/`assets.xml`/`properties.xml`; subagent 210B; parent raw-verified shipped `ghost.fx` lines 33/331/354/356/366/369/378/2295/2313/2731/2763/2775 and `InvalidObjectBaseColor`/`BorderThickness` in assets.xml) — PROVEN unless marked; no game frame](#job-210--anno-117-the-building-in-hands-look--shader-and-shipped-data-side-2026-12-30-installed-anno117exe-below-0x1478ed000--shipped-ghostfxconstants_ghostfxhmiscfxassetsxmlpropertiesxml-subagent-210b-parent-raw-verified-shipped-ghostfx-lines-3333135435636636937822952313273127632775-and-invalidobjectbasecolorborderthickness-in-assetsxml--proven-unless-marked-no-game-frame)
- [Job 215 — Anno 117: how bright a blueprint is at night (2026-12-30, installed `Anno117.exe` build 390 below `0x1478ed000` raw `about`/`short`/`bytes` + shipped `ghost.fx`, `functions.fxh`, `functions_eye_adaptation.fxh`, `functions_undiscovered.fxh`, `defines.fxh`, `tonemap.fxh`, `posteffect_tonemap.fx`, `posteffect_resolve_darken.fx`, `posteffect_colorgrade.fx`, `composite.fx`, `eye_adaptation.fx`, `constants_eye_adaptation.fxh`, `constants_posteffect.fxh`, `default.pfx`, `globals.xml`, `amb_roman_01.xml`/`amb_egypt_01.xml`/`amb_celtic_01.xml`; parent own work; parent raw-verified every exe address and byte in the table): how bright a blueprint is at night — PROVEN unless marked; static only, no game frame observed.](#job-215--anno-117-how-bright-a-blueprint-is-at-night-2026-12-30-installed-anno117exe-build-390-below-0x1478ed000-raw-aboutshortbytes--shipped-ghostfx-functionsfxh-functions_eye_adaptationfxh-functions_undiscoveredfxh-definesfxh-tonemapfxh-posteffect_tonemapfx-posteffect_resolve_darkenfx-posteffect_colorgradefx-compositefx-eye_adaptationfx-constants_eye_adaptationfxh-constants_posteffectfxh-defaultpfx-globalsxml-amb_roman_01xmlamb_egypt_01xmlamb_celtic_01xml-parent-own-work-parent-raw-verified-every-exe-address-and-byte-in-the-table-how-bright-a-blueprint-is-at-night--proven-unless-marked-static-only-no-game-frame-observed)
- [Job 213 — Anno 117 collapse look in `ghost.fx` (shipped source, 2026-12-30; all addresses below `0x1478ed000`)](#job-213--anno-117-collapse-look-in-ghostfx-shipped-source-2026-12-30-all-addresses-below-0x1478ed000)
<!-- contents: end -->

> Brought over on 2026-12-25 from `IslandEditor-Old/Old docs/anno117/06-SHADERS.md`. Older than the engine maps: a lead, to be proven in the exe or the shipped files before it is used.

Game: 117        Topic: shaders
Status: current
Last verified: 2026-11-07 (mtime)
Supersedes: -        Superseded by: -

Read-only survey. Nothing under the install was written, and no reader in `src/` or `tools/` was
changed: the 1800 `FileDB` reader and `ShaderAudit` were used **as they are** and both work on 117's
compiled effects unchanged (§3.7).

Install: `C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana`, measured 2026-11-07.
Scratch: `%TEMP%\opencode\anno117\shaders\`.

This document extends `README.md`, `FORMAT-SURVEY.md` and `03-FORMATS.md`; the `.fxo` container is
the same FileDB v3 document family already proven in `docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md` §1.5, and that
framing is **not** re-derived here — it is cited and then verified byte-for-byte on 117.

---

## 0. Method, sample sizes, reproduction

| claim | how it was measured | sample |
|---|---|---|
| archive size, entry count, stored/plain bytes | `RdaConsole info <game> shaders.rda` | 1/1 archive |
| full entry list, extension histogram, directory tree | own mmap walk of the archive's 4 directory blocks (`rda_dir.py`) | **34,915/34,915 entries** |
| `.fxo` document head, footer, DXBC/DXIL presence, `GlobalDefines` block | own mmap pass over every entry (`full_scan.py`) | **34,619/34,619 `.fxo`** |
| full document walk (dictionaries, tree, techniques, passes, shaders, bytecode parts) | `fxo_scan.py`, validated against the footer | **60/60 `.fxo`** (60 of 34,619 = 0.17 %, stratified by size over the whole range) |
| define table per sample | same walk, plus `ShaderAudit --file --dump` as an independent reader | 60, of which 10 are printed in Appendix A |
| HLSL source | all 296 source files extracted and parsed (`src_analysis.py`) | **296/296** |
| 1800 comparison | `RdaConsole info`/`find`/`read` on the 1800 install, own walker on 5 extracted 1800 `.fxo` | 56,832 census + 5 structural samples |
| engine literals | chunked byte scan of `Anno117.exe`, 396,163,064 B, ASCII **and** UTF-16LE | whole file |
| `graphics_engine.rda` | `RdaConsole info` + own directory walk | 177/177 entries |

Scratch scripts (all read-only, none imported by the product): `rda_dir.py`, `hist.py`,
`extract.py`, `fxo_scan.py`, `scan_all.py`, `full_scan.py`, `src_analysis.py`, `cmp_src.py`,
`groups.py`, `make_csv.py`, `exe_scan.py`, `exe_strings.py`. Raw results: `shaders_dir.tsv`
(34,915 rows), `full_scan.json`, `fxo_scan.json` (60 full walks), `appendix.txt`.

Reproduce the headline numbers:

```powershell
$rda = "tools\RdaConsole\bin\Release\net10.0\RdaConsole.exe"
$g   = "C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana"
& $rda info $g shaders.rda
python -I %TEMP%\opencode\anno117\shaders\rda_dir.py "$g\maindata\shaders.rda" dirs.tsv
python -I %TEMP%\opencode\anno117\shaders\full_scan.py "$g\maindata\shaders.rda" dirs.tsv full.json
$sa  = "tools\ShaderAudit\bin\Release\net10.0\ShaderAudit.exe"
& $sa --file <one extracted .fxo> --dump dump1      # 117 effect read by the 1800 FileDB reader
```

---

## 1. `shaders.rda`

### 1.1 Archive facts

```
shaders.rda       34,915 entries  14,316,078,447 stored  14,316,078,447 plain
```
(`RdaConsole info`, 2026-11-07.)

* File length **14,370,849,780 B**. `stored == plain` for every entry, so **nothing is compressed**:
  an entry's bytes are `[offset, offset+plain)` verbatim.
* Overhead = 14,370,849,780 − 14,316,078,447 = **54,771,333 B**. It is not a header: the 792-byte
  header is followed by a 1,256-byte gap (the first entry starts at **0x800 = 2048**), and **every
  entry offset is a multiple of 2048** (34,915/34,915 entries; 17,438 are also multiples of 4096).
  So the overhead is 4 × 32-byte block descriptors + per-entry 2048-byte alignment padding, not a
  packed directory.
* This is the **only** archive that carries `data/shaders/*`: a full `RdaConsole list <game> "" --all`
  walk of all 42 archives produced 34,915 `data/shaders/` paths and every one of them resolved to
  `maindata\shaders.rda` (§7.3).

### 1.2 Directory: 4 blocks, chain ends at EOF

| # | block offset | flags | entries | stored | `next` |
|---:|---|---:|---:|---:|---:|
| 1 | `0x3584470F8` (14,365,782,264) | 0 | 34,619 | 19,386,640 | `0x358698CAE` |
| 2 | `0x358698CAE` (14,368,214,190) | 0 | 119 | 66,640 | `0x3588FF5BE` |
| 3 | `0x3588FF5BE` (14,370,731,454) | 0 | 154 | 86,240 | `0x35891C3D4` |
| 4 | `0x35891C3D4` (14,370,849,748) | 0 | 23 | 12,880 | `0x35891C3F4` = file length |

The last `next` equals the file length exactly, so the chain terminator is "pointer == EOF" and
block 4's 32-byte descriptor is the last 32 bytes of the file. All four blocks have `flags = 0`
(not compressed, not encrypted, no tombstones).

The four entry counts (34,619 / 119 / 154 / 23) equal the four extension counts in §1.3 exactly.
**INFERRED:** one block per file kind — `.fxo`, `.fx`, `.fxh`, `.fxm`. (Not proven: the walk does not
record which block an entry came from.)

### 1.3 Extension histogram (all 34,915 entries)

| ext | files | plain bytes | share | first byte evidence |
|---|---:|---:|---:|---|
| `.fxo` | 34,619 | 14,311,498,432 | 99.972 % | FileDB v3 effect document (§3) |
| `.fxh` | 154 | 2,272,970 | 0.016 % | UTF-8 HLSL |
| `.fx` | 119 | 2,229,761 | 0.016 % | UTF-8 HLSL |
| `.fxm` | 23 | 77,284 | 0.001 % | UTF-8 material-parameter DSL (§2.4) |
| **total** | **34,915** | **14,316,078,447** | | |

There is **no** `.h`, `.cso`, `.dxil`, `.fxb`, `.spv`, `.pdb` or `.blob` in this archive — or
anywhere in the install. Scan: the engine's own index (`format_audit.py --profile 117`, 429,641 live
records, 51 extensions) lists exactly five shader-adjacent extensions: `.fxo` 34,619,
`.fxh` 154, `.fx`, 119, `.fxm` 23 and `.pfx` 11 (particle definitions, not shaders — §7.2).
The two scans agree file-for-file: `.fxo` 34,619 / 14,311,498,432 B in both.

### 1.4 Path tree under `data/shaders/`

```
data/shaders/cache/windx12/     34,619 .fxo
data/shaders/fx/                   119 .fx
data/shaders/include/              154 .fxh
data/shaders/materials/             23 .fxm
```

One level deeper, every `.fxo` name has the shape

```
<16 hex>_<16 hex>_<16 hex>_<16 hex>.fxo
```

and the first two components are **constant across all 34,619 files**:

| component | distinct values | note |
|---|---:|---|
| c1 | 1 | `0fa819bac1ecb3c2` in 34,619/34,619 |
| c2 | 1 | `a5e40bf2745d8052` in 34,619/34,619 |
| c3 | 114 | effect group; 20 … 15,839 variants each |
| c4 | 34,619 | unique per file |

So the informative part of the path is `c3` (114 values) and `c4` (one per variant). `windx12` names
the DX12 cache; 1800 uses `data/shaders/cache/` with **three 32-hex** components and no subdirectory
(§4).

---

## 2. HLSL source **does** ship — 296 files

The 1800 install is often described as shipping "compiled `.fxo` only". That is wrong for both
games, and the correction matters for any 117 work: **both installs ship the HLSL**.

| | Anno 1800 (`data1.rda`) | Anno 117 (`shaders.rda`) |
|---|---:|---:|
| `.fxo` | 56,832 / 9,202,344,272 B | 34,619 / 14,311,498,432 B |
| `.fx` | 89 / 1,357,107 B | **119 / 2,229,761 B** |
| `.fxh` | 67 / 927,294 B | **154 / 2,272,970 B** |
| `.fxb` | 12 / 92,576 B (`data/shaders/binaries/`) | — |
| `.fxm` | — | **23 / 77,284 B** (`data/shaders/materials/`) |

(1800 numbers: `RdaConsole find <1800> "data/shaders/*"`, 57,000 entries / 9,204,721,249 B; the
`.fxo` count and byte total reproduce the earlier census exactly — 56,832 / 9,202,344,272 — and the
89 + 67 = 156 files / 2,284,401 B reproduce `docs/anno1800/ANNO1800-06-SHADERS-FXO.md` §0.)

All 296 117 source files were extracted and parsed. 2,229,761 + 2,272,970 + 77,284 = 4,580,015 B of
text, i.e. **0.032 %** of the archive by size, against 14.3 GB of compiled bytecode.

### 2.1 The 119 effects, grouped by subsystem

| subsystem | n | effects |
|---|---:|---|
| model (props, buildings, characters) | 27 | `model_culler`, `model_cutout`, `model_data_updater`, `model_decal`, `model_frame_cycle`, `model_glass`, `model_grass`, `model_hair`, `model_icon`, `model_lowpoly`, `model_pbr`, `model_plant`, `model_skin`, `model_street`, `model_tech_artist_01..04`, `model_tech_artist_example`, `model_tree`, `model_tree_experimental`, `model_vat2`, `model_vat3`, `model_volume_cutout`, `model_water`, `prop_generate`, `prop_visibility` |
| post-process / display | 26 | `composite`, `copy`, `desaturation`, `fsr3upscaler`, `gradient_circle`, `misc_cubic2equi`, `outlines`, `overlay`, 16 × `posteffect_*`, `smaa`, `upscaling` |
| water | 9 | `local_water_area`, `model_ocean_decal`, `ocean_simulation`, `water_cluster_flow`, `water_effects`, `water_inland_water`, `water_ocean`, `water_physical_waves`, `water_reflection` |
| ray tracing | 8 | `pathtrace`, `probe_gi`, `raytrace_ao`, `raytrace_ao_denoise`, `raytrace_gi`, `raytrace_mesh_build`, `raytrace_reflections`, `raytrace_test` |
| terrain | 7 | `terrain`, `terrain_baking`, `terrain_britannia`, `terrain_compress`, `terrain_dawn`, `terrain_shadow_cull`, `model_terrain` |
| shadow / light | 4 | `light`, `local_update_mask_blur`, `screen_space_shadows`, `shadow` |
| gui / text | 4 | `gui_font`, `gui_icon`, `imgui`, `phoenix_gui` |
| particles / vfx | 3 | `ghost`, `gpu_particles`, `particle_bindless` |
| sky / atmosphere | 2 | `environment`, `sky` |
| animation / VAT | 2 | `animation`, `spline_data_updater` |
| debug / prototype / misc | 15 | `debug`, `debug_post`, `depth_occlusion`, `distance_cluster`, `distance_cluster_atlas_packer`, `misc`, `misc_arrow`, `prototype_draw_indirect`, `prototype_gpu_performance`, `prototype_mesh_shader`, `prototype_visibility_buffer`, `sb_clear`, `texturefeedback`, `undiscovered`, `undiscovered_compute` |
| lighting / decals / misc core | 12 | `ambient_ssao`, `borderline`, `cloth`, `decal_generate_detail`, `decal_pbr`, `decal_terrain`, `deferred_shading`, `eye_adaptation`, `generate_mips`, `process_mesh`, `skin_blur`, `ssr` |

vs 1800: 59 of the 89 1800 `.fx` names survive (58 of them edited — only 1 of the 59 has the same
byte size), 30 are gone (`prop_plant`, `prop_terrain`, `prop_simple_pbr`, `posteffect_aa_bloom`,
`posteffect_godrays`, `model_impostor`, `underwater*`, `terrain_africa/arctic`, …) and 60 are new
(`raytrace_*`, `pathtrace`, `smaa`, `fsr3upscaler`, `model_vat2/3`, `model_skin`, `ocean_simulation`,
`deferred_shading`, `gpu_particles`, …). The `.fxh` set grew from 67 to 154 (52 shared, 102 new —
mostly AMD FidelityFX FSR3 and ray-tracing headers; 15 1800 headers were dropped, e.g.
`functions_sky.fxh`, `functions_scattering.fxh`, `intrinsics_gl.fxh`).

### 2.2 Source integrity

| measurement | value |
|---|---:|
| `.fx` files declaring at least one `technique` | 114 of 119 |
| `technique` declarations | 612 |
| `pass` declarations | 594 |
| distinct `#define` names across all 296 files | 1,735 |
| distinct `#include` targets | 198 |
| `#include` targets **not** resolvable inside the archive | 5 |

The 5 unresolvable includes are `ffx_a.h` (×6), `ffx_fsr1.h` (×3), `ffx_cas.h` (×2),
`ffx_core_glsl.fxh` (×1) and `../include/intrinsics_gl.fxh` (×1), pulled by **5 files**:
`amd_ffx_a.fxh`, `amd_ffx_cas.fxh`, `amd_ffx_fsr1.fxh`, `ffx_core.fxh` and `test_driver.fxh`. Only the
`.fxh` variants of the FidelityFX headers ship, and `intrinsics_gl.fxh` was dropped in 117. So **the
shipped source set is not fully self-contained**: those 5 files cannot be preprocessed from the
archive alone. Everything else resolves (193 of 198 include targets).

### 2.3 The define table is *not* in the source

The engine's per-variant `#define` table lives in the `.fxo` (§3.6), not in the HLSL:

* 46 distinct names appear in `GlobalDefines` across **all 34,619** `.fxo`;
* **42 of those 46 are `#define`d in none of the 296 shipped source files**;
* the 4 that are — `DISABLE_GLOBAL_ILLUMINATION_PROBES`, `DISABLE_SSAO_SAMPLING`,
  `ENABLE_TERRAFORM`, `SHADER_AA_SAMPLES` — are the ones a header also sets a default for
  (`defines.fxh` / `constants*.fxh`), so their shipped source value is a fallback, not the variant's.

So the value of a define such as `SHADER_AA_SAMPLES=4` or `NUM_BONES_PER_VERTEX=3` exists **only** in
the compiled effect (and in the exe that builds the table, as 1800's
`docs/anno1800/ANNO1800-06-SHADERS-FXO.md` established). Any viewer that needs the resolved define
set must read it from the `.fxo`.

### 2.4 `.fxm` — material parameter declarations (new in 117)

`data/shaders/materials/*.fxm` is UTF-8 text in a small DSL, 198 … 28,692 B. Example,
`model_glass.fxm` (284 B, first lines):

```
material ModelGlass
{
	section Common
	{
		float cGlassReflectivity
		{
			name	= "Reflectivity",
			min		= 0.0,
			max		= 1.0,
			default	= 0.1
		}
	}
}
```

It declares the *material parameter interface* (name, min, max, default) for a material class — it is
not a shader and contains no bytecode. 1800 shipped 12 `.fxb` binaries in `data/shaders/binaries/`
instead; 117 replaced that with 23 text `.fxm`. The exe carries the literals
`data/shaders/materials/` and `data/shaders/materials/*.fxm` (UTF-16, §6.3).

---

## 3. `.fxo` — a FileDB v3 effect document

### 3.1 No magic; the head is a constant record triple

There is **no** magic string and no header. The first bytes are the first three FileDB records:

```
00000000: 00 00 00 00 02 00 00 00     size=0, id=2  -> tag EffectFile
00000008: 00 00 00 00 03 00 00 00     size=0, id=3  -> tag GlobalDefines
00000010: 00 00 00 00 01 00 00 00     size=0, id=1  -> tag None (first define entry)
```

Measured on **34,619/34,619** `.fxo`: the first 24 bytes are
`000000000200000000000000030000000000000001000000` and the last 8 bytes are
`08000000fdffffff`. That pair is the usable sniff test for a 117 `.fxo` (the 1800 file has the same
24-byte head, §4, so it does **not** distinguish the two games).

There is **no version field** either. `READER-FILEDB` §1.3 proves the layout is selected by the
footer sentinel (`0xFFFFFFFD` → the v3 shape, `0xFFFFFFFE` → the 16-byte variant), and 117 carries
`0xFFFFFFFD` in 34,619/34,619 files — the constant `08000000fdffffff` tail is that check. So "which
version is this" is answered by the footer, never by a header word.

### 3.2 Record framing (cited, then verified)

`docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md` §1.5 (`FUN_140098930`):

```
record := u32 size ; u16 id ; u16 0 ; value[size] padded up to a multiple of 8
next   = off + 8 + ((size + 7) & ~7)
id == 0            -> end of the current level
id in 1 .. 0x7FFF  -> tag (opens a level)
id in 0x8000..     -> attribute (value is `size` bytes)
```

Verified on 117 at byte level. A define with a 25-character name and a 10-character value:

```
0x7E8  00 00 00 00 01 00 00 00                     tag None (define entry)
0x7F0  1a 00 00 00 01 80 00 00                     attr size=26, id=0x8001 (Name)
0x7F8  49 4e 56 41 4c 49 44 5f 42 49 4e 44 4c 45 53 53 5f 54 45 58 5f 49 4e 44 45 58 00 00
0x818  0a 00 00 00 02 80 00 00                     attr size=10, id=0x8002 (Value)
0x820  34 32 39 34 39 36 37 32 39 35 00 00 00 00 00 00   "4294967295" padded to 16
```

So the value field is **size-prefixed, not fixed-width**. (`tools/shaderprep/fxo_defines.py` reads a
fixed 16-byte value field; that works for every value shipped in 117 — the longest is 10 characters —
but it is a simplification, and a >16-character value would be mis-read.) A define with no value has
no Value record at all: `FUSION12` is a name record immediately followed by `id=0`.

### 3.3 Footer (24 bytes) — identical to 1800

Last 24 bytes of every sampled 117 `.fxo`:

| off | field | 117 value | 1800 value |
|---|---|---|---|
| `-0x18` | reserved | 0 | 0 |
| `-0x14` | node count (tags + attributes + root) | varies | varies |
| `-0x10` | tag-table offset | varies | varies |
| `-0x0C` | attribute-table offset | varies | varies |
| `-0x08` | UNKNOWN (`READER-FILEDB` §1.3) | **8** | 8 |
| `-0x04` | sentinel | `0xFFFFFFFD` | `0xFFFFFFFD` |

For 117 the footer node count is **exactly** `tags + attributes + 1` — 60/60 sampled documents, and
the walk consumes the body byte-for-byte, ending precisely on the tag-table offset. That is a
structural validation, not a "the file opened" check:

```
e.g. 0fa819…_022e0fb8…fxo   tags 951 + attrs 1582 + 1 = 2534 = footer nodeCount
                            walk end = 58176 = footer tagTable
```

For 1800 the same check passes on 2 of 5 samples and is *off* on 3 (footer count higher by 6, 10 and
102 while the walk still ends exactly on the tag table). Cause **UNKNOWN**; it does not affect 117.

### 3.4 The two dictionaries — and why ids must never be hardcoded

The document ends with two dictionaries (`u32 count; u16 id[count]; char name[count][]`). They are
**document-local**: ids are assigned in first-use order, so the same numeric id means different
things in different files.

| | 1800 (1 sample) | 117 (60 samples) |
|---|---:|---:|
| tag names | 15 | **42** (union) |
| attribute names | 13 | **48** (union) |
| dictionary size, most common | 15 / 13 | 42 tags / 44 attrs (58 of 60 files) |
| distinct tag dictionaries among samples | — | **8** (same 42 names, different ids) |
| distinct attribute dictionaries among samples | — | **11** |

Measured id drift across the 60 samples:

| name | ids seen |
|---|---|
| `Name` | `0x8001` in 60/60 |
| `Value` | `0x8002` in 60/60 |
| `Type` | `0x8003` ×49, `0x8004` ×10, `0x8007` ×1 |
| `SourceHash` | `0x8004` ×49, `0x8005` ×8, `0x8006` ×2 |
| `ByteCode` | `0x8006` ×49, `0x8007` ×8, `0x8008` ×2 |

`Name`/`Value` happen to be stable only because they are the first two attributes ever interned.
**Bind by name, never by id** — exactly the rule `README.md` already states for the 117 index, and it
applies to `.fxo` too. `0x8000` is the anonymous/"None" attribute id (used, e.g., for the vertex-layout
name string, §3.5).

Tag names present in 117 and absent in 1800 (all DX12):

`RootSignature`, `RootConstants`, `DescriptorTables`, `Ranges`, `Entries`, `BindlessTables`,
`BindlessDescriptorTableTypes`, `ShaderBinding`, `ShaderDefines`, `Passes`, `StateBlocks`,
`ConstantBuffers`, `ConstantsSRV`, `ConstantsUAV`, `GlobalsSRV`, `GlobalsUAV`, `VertexLayout`,
`UsedVertexLayoutElements`, `Elements`, `RenderTargets0..7`, `States`.

Tag names present in 1800 and absent in 117: the **per-stage** nodes `VertexShader`, `PixelShader`,
`HullShader`, `DomainShader`, `GeometryShader`, `ComputeShader` and their `…Buffers`/`…SRVs`/`…UAVs`
companions, plus `SamplerStateBlocks`. 117 collapsed them into one `Shaders` node with a stage field.

New attribute names in 117 include `ByteCode`, `ByteCodeHash`, `SourceHash` as explicit ids,
`ResourceState`, `Visibility`, `RootSignatureName`, `RootFlags`, `NumDescriptors`, `EntryOffset`,
`ResourceDimension`, `ArraySize`, `GroupID`, `NextType`, `RangeType`, `Topology`,
`UseStaticSamplers`, `UniformParameterValues`, `StateBlockName0..4`, and two leaked C++ member names:
**`m_Type`** and **`m_UseMaterialIndexRootConstant`**.

### 3.5 Tree shape (one sample, all 60 identical in shape)

```
EffectFile
├─ GlobalDefines/<None>[Name, Value]       39…43 defines, in the order the engine adds them
├─ LocalDefines/<None>[Name, Value]        0…N per-variant defines (the effect's own)
├─ GlobalConstantBuffers/<None>/Constants/<None>/Desc/GlobalBinding
├─ LocalConstantBuffers/<None>/Constants/<None>/Desc/GlobalBinding
├─ GlobalResourceConstants/<None>/Desc/GlobalBinding
├─ LocalResourceConstants/<None>/Desc/GlobalBinding
├─ TemplateConstantBuffers/<None>/Constants/<None>/Desc/GlobalBinding
├─ RenderStateBlocks/<None>/States           render/sampler/depth state blocks
├─ Shaders/<None>[Name, Type, SourceHash, ByteCodeHash, ByteCode]    ← the compiled blobs
└─ Techniques/<None>                          exactly one, unnamed, no attributes
   └─ Passes/<None>
      ├─ RootSignature[RootFlags, GlobalTableIndex, UseStaticSamplers]
      │   ├─ RootConstants, DescriptorTables/<None>/<None>/Entries, Ranges
      │   └─ BindlessTables
      ├─ VertexLayout[0x8000 = layout name]   e.g. "P4f_T4f_T4f_T4f_C1c_I1d"
      ├─ UsedVertexLayoutElements/Elements
      ├─ ShaderDefines, Shaders (bindings, no bytecode)
      ├─ StateBlocks, States
      ├─ ConstantBuffers, ConstantsSRV, ConstantsUAV, GlobalsSRV, GlobalsUAV
      └─ RenderTargets0 … RenderTargets7
```

Per-60-sample totals: **1 technique per file** (60/60), **1 … 25 passes** (535 passes total), and
**535 each** of `RootSignature`, `VertexLayout`, `ShaderDefines`, `BindlessTables`,
`DescriptorTables` and `RenderTargets0..7` — i.e. every pass carries its own DX12 root signature,
vertex layout and eight render-target slots.

Two consequences:

* **The technique is anonymous.** In 1800 the technique node carries `Name` ("PlantShadow") and
  `Topology`; in 117 the technique node has **no attributes at all** and `Topology` moved to the
  pass/state level. So a 117 `.fxo` does **not** name its effect or its technique anywhere.
* Only 4 distinct `VertexLayout` name strings occur across the 60 samples (`DebugVtx`,
  `P4f_T4f_T4f_T4f_C1c_I1d`, `DecalVertex`, `P2f`); the actual per-pass element list is under
  `UsedVertexLayoutElements/Elements`.

### 3.6 `GlobalDefines` — parsed in 34,619 of 34,619 files

The block sits immediately after the 24-byte document head, so it can be read without walking the
whole document. Every one of the 34,619 files has it and parses:

| measurement | value |
|---|---:|
| files with a `GlobalDefines` block | **34,619 / 34,619** |
| defines per file (global only) | 39 … 43 |
| distinct global **names** | **46** |
| distinct global `(name, value)` pairs | **48** |
| names present in all 34,619 files | 36 |
| names only some files set | 10 |
| distinct define-name **sequences** | 20 |

Always present in all 34,619 files (36 names): `CAMERA_JITTERED=2`, `CAMERA_MAIN=0`,
`CAMERA_REFLECTION=1`, the 21 `DEBUG_OVERLAY_*` enum values (0 … 31), `DEFAULT_HDR_WHITEPOINT=200`, **[Job 199, confirmed 2026-12-29 in compiled 3312-B fxo define bytes; not in .fxh text today; see "Job 199".]**
`DISABLE_GLOBAL_ILLUMINATION_PROBES`, `ENABLE_TERRAFORM=1`, `FUSION12`,
`INVALID_BINDLESS_TEX_INDEX=4294967295`, `MATERIAL_ALPHA_REF=0.3`, `NUM_OCEAN_BANDS=4`,
`RD_FX_VERSION=0_218`, `RENDERENGINE_LEAN=1`, `SHADER_AA_SAMPLES`, `SHADOW_VOLUME_DAMAGE`,
`VELOCITY_TYPE=float2`.

The 10 that only some files set (count out of 34,619):

| name | files | value |
|---|---:|---|
| `USING_DEFERRED_SHADING` | 17,310 | `1` |
| `USING_FORWARD_SHADING` | 17,309 | `1` |
| `MSAA_ENABLED` | 17,309 | `1` |
| `DISABLE_LSAO_SAMPLING` | 31,157 | — (no value record) |
| `DISABLE_LSSO_SAMPLING` | 31,157 | — |
| `DISABLE_SSAO_SAMPLING` | 10,385 | — |
| `ENABLE_RTGI` | 20,771 | — |
| `ENABLE_SSR` | 10,386 | — |
| `ENABLE_RAYTRACED_REFLECTIONS` | 10,386 | — |
| `ENABLE_LOCAL_SHADOWS` | 13,848 | — |

`USING_DEFERRED_SHADING` and `USING_FORWARD_SHADING` are exactly complementary (17,310 + 17,309 =
34,619), so every file names its shading path. **Ten** of the 46 names have no `Value` record at all
(the `#ifdef`-style switches): the seven `DISABLE_*`/`ENABLE_*` rows above plus
`DISABLE_GLOBAL_ILLUMINATION_PROBES`, `FUSION12` and `SHADOW_VOLUME_DAMAGE`.

Only **one** global define varies in *value* across the population — `SHADER_AA_SAMPLES` is `1` in
22,502 files, `2` in 5,193 and `4` in 6,924. Everything else is a constant string.

`LocalDefines` is the per-variant half and is where the material switches live. Measured on the 60
fully-walked files only: **92 distinct names**, 0 … 32 per file, including `DIFFUSE_ENABLED`,
`NORMAL_ENABLED`, `PARALLAX_MAPPING_ENABLED`, `PUDDLES_ENABLED`, `SELF_SHADOWING_ENABLED`,
`HEIGHT_MAP_ENABLED`, `METALLIC_TEX_ENABLED`, `DOUBLE_SIDED`, `NUM_BONES_PER_VERTEX`,
`MULTI_DYE_CHANNEL_COUNT`, `VERTEX_COLORED_TERRAIN_ADAPTION`, `cUseTerrainTinting`,
`FARM_FIELD_WIND`, `VOLUME_DAMAGE_EFFECT`, `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION`,
`DEBUG_TOPOLOGY`, `ENABLE_SPLINE_RENDERING`, `SKINNING_ENABLED` and 34 names ending `_PARAMETERS`
(23 of them `*_MATERIAL_PARAMETERS`). Its population-wide distribution is **not** measured here
(§9) — the head-only pass reads `GlobalDefines` because that block comes first.

Ten full define tables (global then local) are in **Appendix A**.

### 3.7 The 1800 reader parses 117 effects unchanged

`ShaderAudit --file <117 .fxo> --dump <dir>` — which calls `EffectFile.Read` →
`FileDbDocument.Read(…, GameProfiles.Anno1800.FileDb, …)` — decoded a 117 file and dumped
`effect.txt` plus one `.dxbc`/`.asm` per shader:

```
59,248 B  3 shader(s), 13,128 B bytecode, 49 define(s)
  disassembled 3/3 with fxc/dxc
```

An independent reader (`fxo_scan.py`) and the repo's reader agree on the same 60 files: define counts
and shader counts match exactly (60/60), and `dxc -dumpbin` disassembles every blob. The reader works
because it selects `Name`/`Value`/`ByteCode`/`SourceHash` **by name**; a reader that hardcoded the
1800 ids would read garbage (see §3.4).

---

## 4. Anno 1800 vs Anno 117 — same framing, different schema and different bytecode

Byte comparison, 5 × 1800 `.fxo` (1,976 / 125,272 / 158,624 / 882,408 B + one 4,472 B) against the
60 × 117 samples:

| property | Anno 1800 | Anno 117 | same? |
|---|---|---|---|
| first 24 bytes | `000000000200000000000000030000000000000001000000` | identical | **yes**, 5/5 vs 34,619/34,619 |
| last 8 bytes | `08000000fdffffff` | identical | **yes** |
| footer shape | 24 B, sentinel `-3`, reserved 0, unknown 8 | identical | **yes** |
| define encoding | `size,id 0x8001,name` + `size,id 0x8002,value`, pad to 8 | identical | **yes** |
| tag dictionary | 15 names, no DX12 nodes | 42 names incl. root signature / passes / RT0-7 | **no** |
| attribute dictionary | 13 names | 48 names | **no** |
| technique node | `Name` + `Topology` | no attributes; `Topology` per pass | **no** |
| shader node | `Name, Type, SourceHash, ByteCodeSize, ByteCode` (+`NextType` for vs→ps pairs) | `Name, Type, SourceHash, ByteCodeHash, ByteCode` | **no** |
| stage encoding | `Type`: 0 = vs, 4 = ps (sampled) | `Type`: 0 = vs, 3 = gs, 6 = ps, 7 = cs | **no** |
| bytecode container | `DXBC` with parts `RDEF ISGN OSGN SHEX STAT` (fxc, DX11) | `DXBC` with parts `SFI0 ISG1 OSG1 PSV0 STAT ILDN HASH DXIL` (dxc, DX12) | **no** |
| cache path | `data/shaders/cache/<32hex>_<32hex>_<32hex>.fxo` | `data/shaders/cache/windx12/<16hex>_<16hex>_<16hex>_<16hex>.fxo` | **no** |
| size range (whole population) | 1,976 … 882,408 B (median 158,624) | 3,312 … 1,351,672 B (median 471,088) | — |
| files | 56,832 | 34,619 | — |

The `.fxo` in 117 is therefore the **same document family, evolved**: identical framing, footer and
define encoding; a rewritten DX12 node schema; and DXIL instead of DXBC-SHEX. A 1800 reader can open
it (proven, §3.7) but a 1800 *schema* consumer (anything that walks `EffectFile/VertexShader/…`) sees
nothing, because those nodes no longer exist.

---

## 5. DXIL vs DXBC — 420,737 blobs, all DXIL

Bytecode container test on every `.fxo` in the archive (34,619 files, 14,311,498,432 B scanned):

| measurement | value |
|---|---:|
| files containing the `DXBC` container magic `44 58 42 43` | 34,259 |
| files containing neither `DXBC` nor `DXIL` | **360** |
| files containing `DXBC` but no `DXIL` part | **0** |
| `DXBC` occurrences (= shader blobs) | **420,737** |
| `DXIL` occurrences | 1,262,211 = 3 × 420,737 |
| blobs per file | 2 … 64 (mode 13/14) |
| mean blob size | 34,015 B |

So: **no DXBC-SHEX bytecode ships in 117.** Every blob is a standard `DXBC` container whose part
table ends in `DXIL` (parts: `SFI0`, `ISG1`, `OSG1`, `PSV0`, `STAT`, `ILDN`, `HASH`, `DXIL`),
i.e. DXIL compiled by `dxc`. 754/754 blobs in the 60 fully-parsed samples have exactly that part set,
and the 420,737 figure is cross-checked: for all 60 samples the `DXBC` occurrence count equals the
number of `EffectFile/Shaders` nodes exactly (60/60).

The 360 no-bytecode files are **one effect group** (`c3 = 43046152cf266875`), 3,464 … 6,184 B each,
39-43 defines, and no passes at all — a compile target that ships the define/technique shell without
shaders (the `model_tech_artist_*` template family is the obvious candidate, **INFERRED**).

Shader stage, from the `Type` attribute of `EffectFile/Shaders/<None>` (754 blobs, 60 files):
`0` = vertex (352), `3` = geometry (22), `6` = pixel (375), `7` = compute (5). Confirmed against the
blob names (`vs…`/`gs…`/`ps…`/`cs…` prefixes agree with every one of the 754). 76 distinct entry-point
names occur in the sample (`vsModel` 78×, `vsShadow`/`psShadow`/`vsLocalShadow`/`psLocalShadow` 46×,
`vsGhost` 44×, `psModelTransparent` 39×, …). Note `ps = 6`, not 1800's `4` — the enum gained at
least one stage in between (**INFERRED**: a mesh-shader slot, since `prototype_mesh_shader.fx` ships;
not proven).

---

## 6. Effect identity: the path hash chain, and what the exe knows

### 6.1 The `.fxo` does not name itself

No `Name` attribute on `EffectFile` (60/60), no technique name (§3.5), and the path carries only
hashes. The only human-readable identity inside a `.fxo` is the **entry-point names** of its shaders.

### 6.2 Hashes that do **not** explain the path (negative results, all tested)

Tested against 119 shipped `.fx` paths and 273 source files:

| hypothesis | result |
|---|---|
| `c3` = FNV-1a64 of `data/shaders/fx/<name>.fx` | WRONG, 2026-12-27 ("0 of 119 match"): each byte has to be taken as signed (a byte above 127 spreads its sign over the 64 bits), then 96 of 119 match, see section 12.4 |
| `SourceHash` = FNV-1a64 / md5[:8] / sha1[:8] of the source file bytes | 0 of 1,001 stored hashes match |
| `ByteCodeHash` = FNV-1a64 / md5[:8] / sha1[:8] of the `ByteCode` bytes | 0 of 3 tested match |
| `c1`/`c2` = FNV-1a64 of `"windx12"`, `"0_218"`, `"data/shaders/cache"`, `"DXIL"`, … | no match |

So `c1`, `c2`, `SourceHash` and `ByteCodeHash` are **UNKNOWN algorithms**. **`c3` is known (PROVEN in the shipped files, confirmed 2026-12-27 by the renderer chat):** FNV-1a64
(start `cbf29ce484222325`, times `100000001b3`) over the bytes of the shipped `<name>.fx` as they stand in the archive, each byte as a signed one. 96 of the 119 texts of
`data/shaders/fx` give a value that is there (`model_water.fx` = `fad4fb276d59a16e`, 1,240 files; `model_culler.fx` = `9b5ec90fccd91542`, 20; `shadow.fx` = `389694173e6d5655`, 20;
`water_ocean.fx` = `cb9263e71b682d6c`, 40); 23 texts have no compiled file, 18 of the 114 values belong to no text of that folder. So one finds the compiled files of an effect by
its text. **They can be read:** each holds DXBC parts with DXIL, and the game's own `Bin/Win64/dxcompiler.dll` gives them back as text (`IDxcCompiler::Disassemble`;
`dxil.py` in `chats/renderer/tools`). A picture is told by its `createHandle` line. That settles which branch of a text is really compiled.

`c3` is also
useful as an *effect group key*: 114 values for 34,619 variants, with 21 groups of ≥100 variants and
83 of <30 (the largest group, `7e72196e0cf6acf3`, has 15,839 variants — consistent with a
material-parameter matrix over `model_common`-style effects, **INFERRED**).

`c1`/`c2` being constant over all 34,619 files means the cache key is *not* per-effect: **INFERRED**
they are a build/compiler stamp (e.g. engine version + `RD_FX_VERSION=0_218`), but no candidate hash
was found.

### 6.3 What the engine registers (396,163,064 B scan of `Anno117.exe`)

The exe contains **118 distinct UTF-16 `data/shaders…` literals**:

| literal kind | n | note |
|---|---:|---|
| `data/shaders/fx/<effect>.fx` | 93 | the effects the engine names in code |
| `data/shaders/fx/*.fx` | 1 | glob for the same directory |
| `data/shaders/include/<name>.fxh` | 18 | all `constants*.fxh` — the define-bearing headers |
| directory literals | 6 | `data/shaders/`, `…/cache/`, `…/fx/`, `…/include/`, `…/materials/`, `…/materials/*.fxm` |

26 shipped `.fx` have **no** registered path literal: **15 of them are `posteffect_*`** (`posteffect_fsr`
is the only registered one), plus `debug_post`, `imgui`, `misc_cubic2equi`, `overlay`, `probe_gi`, the
four `prototype_*`, `raytrace_ao_denoise` and `raytrace_test`. Separately, the exe holds three *bare*
wide names without a path — `posteffect_fsr.fx`, `posteffect_kuwahara_filter.fx`,
`posteffect_photomode.fx` — and a wide `posteffect.fxh`, a file that **does not ship** (the archive has
`posteffect_blur.fxh` and `posteffect_dof_blur.fxh` instead), i.e. a dangling literal.
The `prototype_*`/`raytrace_test` set is dev/test code (**INFERRED**); where the other 15 post-effect
names are bound is **UNKNOWN** — checked and excluded: the exe's wide literals,
`data/base/config/engine/enginesettings/default.xml` (LOD/view distance only, no shader names) and
every `.xml` under `data/base/config/engine/` (only `ambientsettings/*` + `enginesettings/*` exist).

The exe does **not** contain the string `windx12` (0 ASCII, 0 UTF-16), nor `shaders/cache` as ASCII
(1 UTF-16 occurrence at `0x56005CA`), nor `.fxo` as ASCII (2 UTF-16). So the cache directory name is
composed at run time rather than stored — **INFERRED** from the absence, bounded by a full scan of the
396,163,064-byte image for both encodings.

`DXIL` appears 467× as ASCII in the exe (dxc/DXIL runtime strings) and 0× as UTF-16.

---

## 7. Shader-adjacent data in the other archives

### 7.1 `graphics_engine.rda` — effect **assets**, no pipeline state

```
graphics_engine.rda       177 entries      85,073,690 stored      85,073,690 plain
```

All 177 paths are under `data/base/graphics/engine/` (own directory walk, 177/177):

| ext | files | bytes |
|---|---:|---:|
| `.dds` | 119 | 84,610,016 |
| `.cfg` | 16 | 66,583 |
| `.ifo` | 16 | 20,601 |
| `.bfg` | 16 | 6,904 |
| `.rdm` | 8 | 104,805 |
| `.exr` | 1 | 262,987 |
| `.rdp` | 1 | 1,794 |

It carries the **textures and props for engine effects** — `engine/water/` (`foam01`, `duckweed`,
`waves_small_y`, `particles_spray2/3`), `engine/decals/decal_atlas_01_{diff,norm,metal}_0`,
`engine/sky/moon/{lroc_color_poles_2k,ldem_4_8bit}`, `engine/sky/moon_phases/moon_0`. There is **no**
`.fxo`, `.fx`, `.fxh`, `.fxm`, root signature, pipeline state object or effect manifest in it
(extension census over all 177 entries).

`graphics_engine.rda` is also invisible to `RdaConsole list --all`: its paths collide with the same
`data/base/graphics/engine/...` paths in the graphics archives and the merged `RdaFileSystem` keeps one
entry per path (429,288 listed rows vs 429,641 live index records = 353 shadowed paths). Its directory
had to be read from the archive itself, not from the merged view.

### 7.2 `.pfx` — particle definitions (not shaders)

11 `.pfx` files, all in `config.rda` (scan: all 42 archives via the merged list + the index census).
The exe references them as wide literals `posteffects/*.pfx` and `posteffects/default.pfx`. They are
particle-effect documents consumed by `gpu_particles.fx`/`particle_bindless.fx`; they contain no
shader code.

### 7.3 Everything else

* No archive other than `shaders.rda` contains a `data/shaders/` path (34,915/34,915 resolved to
  `shaders.rda`).
* No `.cso`, `.dxil`, `.h`, `.fxb`, `.spv` or shader-cache binary exists anywhere in the 429,641 live
  index records.

---

## 8. `shaders-117.csv`

34,915 rows, one per entry of `shaders.rda`, sorted by path:

| column | meaning |
|---|---|
| `path` | the archive path, exactly as stored |
| `extension` | lower-case extension |
| `bytes` | plain (uncompressed) size — equals the stored size, nothing is compressed |
| `magic` | `.fxo` → first 8 bytes `0000000002000000` (FileDB record: size 0, id 2 = `EffectFile`); sources → `text` |
| `variant` | `.fxo` → `DXIL` (blob has the `DXIL` part) or `none` (no bytecode); `.fx` → `HLSL effect`; `.fxh` → `HLSL include`; `.fxm` → `material parameters` |
| `has_defines` | `.fxo` → `yes(N)`, N = `GlobalDefines` entries read from the file head (all 34,619 rows); sources → `src(N)`, N = `#define` lines |
| `notes` | `.fxo` → `dxbc=<n>` for every row, plus `parsed: defines=… passes=… techniques=… blobs=…` for the 60 fully-walked files, plus `no bytecode` for the 360 |

Coverage of the CSV, stated plainly: `magic`, `bytes`, `variant` and `has_defines` are measured on
**34,619/34,619** `.fxo`; `passes`/`techniques`/blob detail is measured on **60/34,619** (0.17 %) and
those rows say `head-parsed only` where only the head was read.

---

## 9. What is not established

| question | status |
|---|---|
| what `c1`, `c2`, `c4` hash (`c3`: solved, 2026-12-27, the hash of the `.fx` text, so which `.fxo` is which effect is known: see 12.4 and the table in 6.2) | **UNKNOWN** — FNV-1a64 (UTF-8 path and file bytes), md5[:8] (LE and BE), sha1[:8] and a list of literal candidates were all tested, 0 matches (§6.2) |
| what `SourceHash` / `ByteCodeHash` hash | **UNKNOWN** — not the source bytes, not the bytecode bytes |
| where the 15 unregistered `posteffect_*` effects are bound | **UNKNOWN** — not in the exe literals, not in `enginesettings/*.xml` |
| why 1800's footer node count exceeds `tags+attrs+1` in 3 of 5 samples | **UNKNOWN**; 117 is exact (60/60) |
| the `Type` enum's full range (is there a mesh-shader value between 4 and 6?) | **INFERRED** from `prototype_mesh_shader.fx`; not proven |
| whether the 4 directory blocks map 1:1 to the 4 extensions | **INFERRED** from exact count equality |
| how `LocalDefines` vary across the population | measured only on the 60 full walks (92 distinct local names), not on 34,619 |
| whether the 360 bytecode-free `.fxo` are the `model_tech_artist_*` family | **INFERRED** |
| how the engine decides which `.fxo` to load for a draw (the cache-key algorithm) | **UNKNOWN**; would need Ghidra on `Anno117.exe` |
| whether `RD_FX_VERSION=0_218` gates the cache | **UNKNOWN** |

---

## 10. Evidence index

| claim | source |
|---|---|
| 34,915 entries / 14,316,078,447 B / no compression | `RdaConsole info <117> shaders.rda` |
| file length 14,370,849,780 B, 4 blocks, offsets, `next` chain to EOF, every entry 2048-aligned | own header/block walk (`rda_dir.py`) + raw `hex` at `0x310` and the last 32 B |
| extension histogram, path tree | `shaders_dir.tsv` (34,915 rows) |
| `.fxo` head/footer constants 34,619/34,619 | `full_scan.py` (whole archive) |
| `GlobalDefines` in 34,619/34,619, 39…43 defines, 46 names, 20 sequences | `full_scan.py` head parse |
| record framing, define encoding, dictionary contents, tree, techniques/passes | `fxo_scan.py` on 60 files + `dump1\effect.txt` from `ShaderAudit` |
| 420,737 blobs, all DXIL, 360 empty | `full_scan.py` (`DXBC`/`DXIL` counts) cross-checked on 60/60 against parsed shader nodes |
| stage `Type` values | 754 blob names vs `Type` in `fxo_scan.json` |
| 1800 census 56,832 / 9,202,344,272, and 89 + 67 + 12 sources | `RdaConsole info/find <1800> data1.rda`, `find "data/shaders/*"` |
| 1800 framing/DXBC comparison | `fxo1800/s1..s4.fxo`, `a.fxo` walked with the same tool |
| source counts, techniques, passes, includes, defines | `src_analysis.py`, `cmp_src.py` over the 296 extracted files |
| 118 wide `data/shaders` literals, 467 `DXIL`, 0 `windx12` | `exe_scan.py`, `exe_strings.py` over all 396,163,064 B |
| `graphics_engine.rda` 177 entries / extension census | `RdaConsole info` + `ge_dir.tsv` |
| 11 `.pfx` in `config.rda` | merged list over 42 archives + `format_audit.py --profile 117` |

---

## Appendix A — ten define tables, verbatim

Sampled at ranks 0, 6, 12, 18, 24, 30, 36, 42, 48 and 59 of the size-sorted 60-file sample (3,312 B …
1,351,672 B). Each list is the document's defines **in document order**: `GlobalDefines` always comes
first (39 … 43 entries), so everything after those is `LocalDefines`. `NAME=value` means a Value
record was present; a bare `NAME` means the define has no value record.

### 0fa819bac1ecb3c2_a5e40bf2745d8052_4cad09f0d3009088_113630e9f1acc2fc.fxo
3312 B, effect key 4cad09f0d3009088, 0 shader(s), 0 pass(es), 39 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES ENABLE_LOCAL_SHADOWS ENABLE_SSR ENABLE_TERRAFORM=1 FUSION12 INVALID_BINDLESS_TEX_INDEX=4294967295
    MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1 SHADER_AA_SAMPLES=1 SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1
    VELOCITY_TYPE=float2

### 0fa819bac1ecb3c2_a5e40bf2745d8052_aa572802d8ff27c1_7487af017e74f95f.fxo
97784 B, effect key aa572802d8ff27c1, 2 shader(s), 1 pass(es), 45 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES ENABLE_LOCAL_SHADOWS ENABLE_SSR ENABLE_TERRAFORM=1 FUSION12 INVALID_BINDLESS_TEX_INDEX=4294967295
    MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1 SHADER_AA_SAMPLES=1 SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1
    VELOCITY_TYPE=float2 DEBUG_ZENABLE DEBUG_ALPHABLEND DEBUG_LIT DEBUG_NOWATERCLIP DEBUG_INSTANCING_ENABLED DEBUG_TOPOLOGY=LineList

### 0fa819bac1ecb3c2_a5e40bf2745d8052_64fbb9aa2f9d9b66_aa6874fcdfe2f964.fxo
270200 B, effect key 64fbb9aa2f9d9b66, 8 shader(s), 10 pass(es), 62 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING DISABLE_SSAO_SAMPLING ENABLE_RAYTRACED_REFLECTIONS ENABLE_RTGI
    ENABLE_TERRAFORM=1 FUSION12 INVALID_BINDLESS_TEX_INDEX=4294967295 MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1
    SHADER_AA_SAMPLES=1 SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1 VELOCITY_TYPE=float2 ENABLE_SPLINE_RENDERING NUM_BONES_PER_VERTEX=0
    ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_OPACITY_MATERIAL_PARAMETERS ENABLE_SHEEN_MATERIAL_PARAMETERS
    ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS
    ENABLE_TERRAIN_ADAPTION_PARAMETERS ENABLE_WORLD_SPACE_TILING_PARAMETERS ENABLE_SPLAT_MAP_PARAMETERS METALLIC_TEX_ENABLED DIFFUSE_ENABLED
    PUDDLES_ENABLED NORMAL_ENABLED PARALLAX_MAPPING_ENABLED SELF_SHADOWING_ENABLED RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION SPLAT_RED_ENABLED

### 0fa819bac1ecb3c2_a5e40bf2745d8052_96a9334de9ea137e_18fef1fb5b0a9e11.fxo
399512 B, effect key 96a9334de9ea137e, 10 shader(s), 10 pass(es), 62 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING ENABLE_RTGI ENABLE_TERRAFORM=1 FUSION12
    INVALID_BINDLESS_TEX_INDEX=4294967295 MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1 SHADER_AA_SAMPLES=1
    SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1 VELOCITY_TYPE=float2 VOLUME_DAMAGE_EFFECT NUM_BONES_PER_VERTEX=0
    ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_OPACITY_MATERIAL_PARAMETERS ENABLE_SHEEN_MATERIAL_PARAMETERS
    ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS
    ENABLE_ALPHA_TEXTURE_PARAMETERS ENABLE_TERRAIN_ADAPTION_PARAMETERS ENABLE_DAMAGE_PARAMETERS ENABLE_WORLD_SPACE_TILING_PARAMETERS
    ENABLE_RENDER_BEFORE_DECALS_MATERIAL_PARAMETERS ENABLE_TEXTURE_ATLAS_PARAMETERS ENABLE_GBUFFER_BLENDING_PARAMETERS DIFFUSE_ENABLED PUDDLES_ENABLED
    NORMAL_ENABLED HEIGHT_MAP_ENABLED PARALLAX_MAPPING_ENABLED SELF_SHADOWING_ENABLED

### 0fa819bac1ecb3c2_a5e40bf2745d8052_7e72196e0cf6acf3_241b2a11bd594093.fxo
458976 B, effect key 7e72196e0cf6acf3, 14 shader(s), 10 pass(es), 66 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING ENABLE_TERRAFORM=1 FUSION12 INVALID_BINDLESS_TEX_INDEX=4294967295
    MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1 SHADER_AA_SAMPLES=1 SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1
    VELOCITY_TYPE=float2 NUM_BONES_PER_VERTEX=0 ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS
    ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_WATER_CUTOUT_MATERIAL_PARAMETERS ENABLE_WIND_RIPPLES_MATERIAL_PARAMETERS
    ENABLE_TEXTURE_SCROLLING_MATERIAL_PARAMETERS ENABLE_DYE_MASK_MATERIAL_PARAMETERS ENABLE_SHEEN_MATERIAL_PARAMETERS
    ENABLE_MATERIAL_BLEND_MATERIAL_PARAMETERS ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS ENABLE_MODEL_GLOW_MATERIAL_PARAMETERS
    ENABLE_NIGHT_GLOW_MATERIAL_PARAMETERS ENABLE_WINDOW_INTERIOR_PARAMETERS ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS
    ENABLE_RENDER_BEFORE_DECALS_MATERIAL_PARAMETERS ENABLE_BACKFACE_MATERIAL_PARAMETERS ENABLE_TERRAIN_ADAPTION_PARAMETERS ENABLE_DAMAGE_PARAMETERS
    ENABLE_WORLD_SPACE_TILING_PARAMETERS METALLIC_TEX_ENABLED DIFFUSE_ENABLED PUDDLES_ENABLED NORMAL_ENABLED DYE_MASK_ENABLED MULTI_DYE_CHANNEL_COUNT=1
    PARALLAX_MAPPING_ENABLED

### 0fa819bac1ecb3c2_a5e40bf2745d8052_7e72196e0cf6acf3_b83d119af14e45b2.fxo
471880 B, effect key 7e72196e0cf6acf3, 13 shader(s), 10 pass(es), 71 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING DISABLE_SSAO_SAMPLING ENABLE_RTGI ENABLE_TERRAFORM=1 FUSION12
    INVALID_BINDLESS_TEX_INDEX=4294967295 MATERIAL_ALPHA_REF=0.3 MSAA_ENABLED=1 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1
    SHADER_AA_SAMPLES=1 SHADOW_VOLUME_DAMAGE USING_FORWARD_SHADING=1 VELOCITY_TYPE=float2 NUM_BONES_PER_VERTEX=0 ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS
    ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_WATER_CUTOUT_MATERIAL_PARAMETERS
    ENABLE_WIND_RIPPLES_MATERIAL_PARAMETERS ENABLE_TEXTURE_SCROLLING_MATERIAL_PARAMETERS ENABLE_DYE_MASK_MATERIAL_PARAMETERS
    ENABLE_SHEEN_MATERIAL_PARAMETERS ENABLE_MATERIAL_BLEND_MATERIAL_PARAMETERS ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS
    ENABLE_MODEL_GLOW_MATERIAL_PARAMETERS ENABLE_NIGHT_GLOW_MATERIAL_PARAMETERS ENABLE_WINDOW_INTERIOR_PARAMETERS
    ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS ENABLE_RENDER_BEFORE_DECALS_MATERIAL_PARAMETERS ENABLE_BACKFACE_MATERIAL_PARAMETERS
    ENABLE_TERRAIN_ADAPTION_PARAMETERS ENABLE_DAMAGE_PARAMETERS ENABLE_WORLD_SPACE_TILING_PARAMETERS METALLIC_TEX_ENABLED DIFFUSE_ENABLED PUDDLES_ENABLED
    NORMAL_ENABLED MULTI_DYE_CHANNEL_COUNT=1 HEIGHT_MAP_ENABLED PARALLAX_MAPPING_ENABLED SELF_SHADOWING_ENABLED RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION

### 0fa819bac1ecb3c2_a5e40bf2745d8052_7e72196e0cf6acf3_471ae55568c85ca4.fxo
484272 B, effect key 7e72196e0cf6acf3, 13 shader(s), 10 pass(es), 71 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING ENABLE_LOCAL_SHADOWS ENABLE_RTGI ENABLE_SSR ENABLE_TERRAFORM=1 FUSION12
    INVALID_BINDLESS_TEX_INDEX=4294967295 MATERIAL_ALPHA_REF=0.3 MSAA_ENABLED=1 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1
    SHADER_AA_SAMPLES=4 SHADOW_VOLUME_DAMAGE USING_FORWARD_SHADING=1 VELOCITY_TYPE=float2 NUM_BONES_PER_VERTEX=3 ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS
    ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_WATER_CUTOUT_MATERIAL_PARAMETERS
    ENABLE_WIND_RIPPLES_MATERIAL_PARAMETERS ENABLE_TEXTURE_SCROLLING_MATERIAL_PARAMETERS ENABLE_DYE_MASK_MATERIAL_PARAMETERS
    ENABLE_SHEEN_MATERIAL_PARAMETERS ENABLE_MATERIAL_BLEND_MATERIAL_PARAMETERS ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS
    ENABLE_MODEL_GLOW_MATERIAL_PARAMETERS ENABLE_NIGHT_GLOW_MATERIAL_PARAMETERS ENABLE_WINDOW_INTERIOR_PARAMETERS
    ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS ENABLE_RENDER_BEFORE_DECALS_MATERIAL_PARAMETERS ENABLE_BACKFACE_MATERIAL_PARAMETERS
    ENABLE_TERRAIN_ADAPTION_PARAMETERS ENABLE_DAMAGE_PARAMETERS ENABLE_WORLD_SPACE_TILING_PARAMETERS METALLIC_TEX_ENABLED DIFFUSE_ENABLED PUDDLES_ENABLED
    NORMAL_ENABLED DYE_MASK_ENABLED MULTI_DYE_ENABLED MULTI_DYE_CHANNEL_COUNT=1 PARALLAX_MAPPING_ENABLED

### 0fa819bac1ecb3c2_a5e40bf2745d8052_7e72196e0cf6acf3_8b966f4ad38438ac.fxo
494752 B, effect key 7e72196e0cf6acf3, 14 shader(s), 10 pass(es), 71 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING ENABLE_LOCAL_SHADOWS ENABLE_SSR ENABLE_TERRAFORM=1 FUSION12
    INVALID_BINDLESS_TEX_INDEX=4294967295 MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1 SHADER_AA_SAMPLES=1
    SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1 VELOCITY_TYPE=float2 ENABLE_SPLINE_RENDERING NUM_BONES_PER_VERTEX=0 ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS
    ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_WATER_CUTOUT_MATERIAL_PARAMETERS
    ENABLE_WIND_RIPPLES_MATERIAL_PARAMETERS ENABLE_TEXTURE_SCROLLING_MATERIAL_PARAMETERS ENABLE_DYE_MASK_MATERIAL_PARAMETERS
    ENABLE_SHEEN_MATERIAL_PARAMETERS ENABLE_MATERIAL_BLEND_MATERIAL_PARAMETERS ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS
    ENABLE_MODEL_GLOW_MATERIAL_PARAMETERS ENABLE_NIGHT_GLOW_MATERIAL_PARAMETERS ENABLE_WINDOW_INTERIOR_PARAMETERS
    ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS ENABLE_RENDER_BEFORE_DECALS_MATERIAL_PARAMETERS ENABLE_BACKFACE_MATERIAL_PARAMETERS
    ENABLE_TERRAIN_ADAPTION_PARAMETERS ENABLE_DAMAGE_PARAMETERS ENABLE_WORLD_SPACE_TILING_PARAMETERS METALLIC_TEX_ENABLED DIFFUSE_ENABLED PUDDLES_ENABLED
    NORMAL_ENABLED MULTI_DYE_CHANNEL_COUNT=1 PARALLAX_MAPPING_ENABLED VERTEX_COLORED_TERRAIN_ADAPTION VERTEX_COLORED_LOCAL_PIVOTS ENABLE_UV_TRANSFORM

### 0fa819bac1ecb3c2_a5e40bf2745d8052_917c923c0c8949a1_27bf0318f0e4451f.fxo
504784 B, effect key 917c923c0c8949a1, 14 shader(s), 10 pass(es), 57 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES ENABLE_LOCAL_SHADOWS ENABLE_SSR ENABLE_TERRAFORM=1 FUSION12 INVALID_BINDLESS_TEX_INDEX=4294967295
    MATERIAL_ALPHA_REF=0.3 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1 SHADER_AA_SAMPLES=1 SHADOW_VOLUME_DAMAGE USING_DEFERRED_SHADING=1
    VELOCITY_TYPE=float2 NUM_BONES_PER_VERTEX=0 ENABLE_NORMAL_MATERIAL_PARAMETERS ENABLE_ALIGN_TO_TERRAIN_NORMAL_MATERIAL_PARAMETERS
    ENABLE_FARM_FIELD_MATERIAL_PARAMETERS ENABLE_BACKFACE_MATERIAL_PARAMETERS ENABLE_SHADOW_ALPHA_REF_MATERIAL_PARAMETERS
    ENABLE_CAM_DEPEND_ALPHA_MATERIAL_PARAMETERS ENABLE_SUN_LIT_SPOT_MATERIAL_PARAMETERS ENABLE_TERRAIN_ADAPTION_PARAMETERS
    ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS ENABLE_SHEEN_MATERIAL_PARAMETERS DIFFUSE_ENABLED PUDDLES_ENABLED NORMAL_ENABLED
    VERTEX_COLORED_TERRAIN_ADAPTION VERTEX_COLORED_LOCAL_PIVOTS cUseTerrainTinting FARM_FIELD_WIND

### 0fa819bac1ecb3c2_a5e40bf2745d8052_a52fef47b161e5a9_10b8a8125a247937.fxo
1351672 B, effect key a52fef47b161e5a9, 64 shader(s), 25 pass(es), 45 define(s)
    CAMERA_JITTERED=2 CAMERA_MAIN=0 CAMERA_REFLECTION=1 DEBUG_OVERLAY_ALBEDO=11 DEBUG_OVERLAY_AMBIENT=22 DEBUG_OVERLAY_AO=17
    DEBUG_OVERLAY_BASE_COLOR_EXTREME=24 DEBUG_OVERLAY_BASE_COLOR_OCCLUDED=25 DEBUG_OVERLAY_BLOOM=27 DEBUG_OVERLAY_DEBUG=31 DEBUG_OVERLAY_GLOSS=12
    DEBUG_OVERLAY_MATERIAL_AO=16 DEBUG_OVERLAY_METAL=13 DEBUG_OVERLAY_NONE=0 DEBUG_OVERLAY_NORMAL=14 DEBUG_OVERLAY_PARTICLE_OVERDRAW=29
    DEBUG_OVERLAY_RAYTRACED_GI=20 DEBUG_OVERLAY_RAYTRACED_REFLECTIONS=21 DEBUG_OVERLAY_REFLECTION_RATE=23 DEBUG_OVERLAY_SELF_SHADOW=15
    DEBUG_OVERLAY_SHADER_PROFILER=9 DEBUG_OVERLAY_SO=18 DEBUG_OVERLAY_SSS=7 DEBUG_OVERLAY_VERTEX_COLORS=8 DEFAULT_HDR_WHITEPOINT=200
    DISABLE_GLOBAL_ILLUMINATION_PROBES DISABLE_LSAO_SAMPLING DISABLE_LSSO_SAMPLING ENABLE_LOCAL_SHADOWS ENABLE_RTGI ENABLE_SSR ENABLE_TERRAFORM=1 FUSION12
    INVALID_BINDLESS_TEX_INDEX=4294967295 MATERIAL_ALPHA_REF=0.3 MSAA_ENABLED=1 NUM_OCEAN_BANDS=4 RD_FX_VERSION=0_218 RENDERENGINE_LEAN=1
    SHADER_AA_SAMPLES=4 SHADOW_VOLUME_DAMAGE USING_FORWARD_SHADING=1 VELOCITY_TYPE=float2 SKINNING_ENABLED ENABLE_SPLINE_RENDERING



---

## 11. Deliverables and the five findings that matter

**Deliverables**

| file | content |
|---|---|
| `docs/anno117/engine/rendering/ANNO117-06-SHADERS.md` | this document |
| `docs/anno117/shaders-117.csv` | 34,915 rows — one per entry of `shaders.rda`, with per-file `magic`, `variant`, `has_defines` and `notes` |

**1. HLSL source ships — 296 files, and the define table does not.** 119 `.fx` + 154 `.fxh` +
23 `.fxm` (4,580,015 B) are readable text in `shaders.rda`. 42 of the 46 `GlobalDefines` names the
compiled effects carry are `#define`d nowhere in that source, so the resolved per-variant define set
exists only in the `.fxo` (§2.3, §3.6).

**2. The 117 `.fxo` is the 1800 FileDB v3 effect document with a rewritten DX12 schema — and the
1800 reader opens it unchanged.** Identical first 24 bytes, identical 24-byte footer, identical
define-record encoding, byte-verified on 34,619/34,619 (head/footer) and 60/60 (full walk, footer
node count exact). What changed is the schema (42 tags / 48 attributes vs 15 / 13), the technique
node (now anonymous, `Topology` moved to the pass) and the bytecode (DXIL) (§3, §4, §3.7).

**3. Every one of the 420,737 shader blobs is DXIL, and no DXBC-SHEX ships.** 34,259 `.fxo` carry
the `DXBC` container with a `DXIL` part; 0 files carry `SHEX`; 360 files (one effect group) carry no
bytecode at all. Stage enum: 0 = vs, 3 = gs, 6 = ps, 7 = cs — note `ps = 6`, not 1800's `4` (§5).

**4. Attribute ids are document-local — bind by name.** `Name`/`Value` are `0x8001`/`0x8002` in
60/60 only because they are interned first; `Type`, `SourceHash` and `ByteCode` each move between
`0x8003`/`0x8006` and `0x8008` depending on the file, and 11 distinct attribute dictionaries occur in
60 files. This is the same rule the 117 index already forced (§3.4).

**5. The effect identity is not recoverable from the data alone.** The `.fxo` names neither effect nor
technique; the path is a 4-component hash chain whose first two components are constant over all
34,619 files and whose remaining two do not match FNV-1a64, md5 or sha1 of the path, the source or
the bytecode. The exe registers 93 effect paths explicitly and 26 are registered elsewhere or not at
all — so mapping a `.fxo` back to `terrain`/`water`/… needs the engine's cache-key code (§6).

**Unresolved (full list in §9).** The cache-key hashes (`c1`–`c4`, `SourceHash`, `ByteCodeHash`);
where the 15 unregistered `posteffect_*` effects are bound; the full `Type` enum; the population-wide
`LocalDefines` distribution; why 1800's footer node count differs from `tags+attrs+1` in 3 of 5
samples; and how the engine selects an `.fxo` for a draw (needs Ghidra on `Anno117.exe`).

## The ghost effect: a building that is planned, built or upgraded (Claude, 2026-12-26)

All PROVEN in the installed `Anno117.exe` and the shipped `ghost.fx`, unless a line says otherwise.

- **Techniques** (passes 0x14250a960): 0 GhostSolid, 1 GhostLines, 2 ConstructionSolid, 3 its shadow, 4 its lines, 5 Outline,
  6 ObscuredHighlight, 7 Unlock, 8 SimpleOutline, 9 Quest, 10 CoSelect, 11 Hover, 12 Underwater, 13 Collapse,
  14 Holographic, 15 its lines, 16 Upgrade, 17 its shadow, 18 BluePrintBody, 19 BluePrintConstruction, 20 BluePrintLines,
  21 BluePrintLinesConstruction, 22 Upgradeable, 23 MovingHighlight, 24 Overlay.
- **Kind of a ghost object** (+0x6C) -> techniques (0x14257adb0): 0 solid and lines, 1 construction and its shadow, 2 none,
  0xB and 0xC collapse, 0xD holographic and lines, 0xE upgrade and its shadow, 0xF BluePrintBody and lines,
  0x10 BluePrintConstruction and its lines, 0x11 upgradeable, 0x12 moving, 0x13 overlay. **[Job 223, confirmed 2026-12-30: 0x14257adb0 case 18: mov r9d,23 at 0x14257aeff, append call 0x14257af10 (technique 23 GhostMovingHighlight); preview state 10 writes kind 18 at 0x1424bbd1f; see "Job 223".]**
- **Which kind**: 0x1424bbd80 without a running state (flags = record +0x38: bit 19 -> 0xF, the model itself is not drawn),
  0x1424bb7b0 with one (2 being built: a plan 0x10, else 1 in 0xFFFFFFFF; 3: a plan 0xF that fades; 7: 0xE).
- **Lamps of a plan** (PROVEN, 2026-12-29): `0x14232f890` is the update of a LIGHT entry of a `.cfg`, called for each picture with the record of
  the object. `0x14232f8a3` leaves the lamp out when record +0x38 has one of the bits `0x800a0`. A plan has bit 19: its lamps are off. (Anno 1800
  tests `0xc00a0`, proven there on its own.) **[Job 190, confirmed 2026-12-29: 117 test 0x14232f8a3 F7 42 38 A0 00 08 00 (bits 5,7,19), jne 0x14232f8b6; 1800 mask 0xC00A0 bits 5,7,18,19; wrapper 0x14232e340 calls update only when state+0x44 & 4; see "Job 190".]** Our program: `Plans::tint` in `rust/app/src/planned.rs`; until 2026-12-29 the lamps of a plan shone.
- **Colour of a placed plan**: 0xFFFFFFFF, written by 0x142f53861 and 0x142f53869; bit 19 by 0x142f5382f. BlueprintColor of
  asset 140577 belongs to the mesh graphs (reader 0x142aa17c0). **Correction 2026-12-28 (job 111, raw `code`):** `0x142f5382f`
  only loads the constant `80000h`; the actual bit-19 selector is `b[arg1+0x14] != 0` -> `0x142f5384a mov [rbp-48h],esi`
  (record base `rbp-0x80`, flags at record `+0x38`), plus bit31 `0x80000000` ORed at `0x142f539bf` when `b[arg1+4]!=0`
  (colour path BlueprintColor `0x142f5388d..0x142f539c9`); `0x142f53861` writes qword `-1` to record `+0x2C..+0x33` and
  `0x142f53869` dword `-1` to record `+0x34`. **Old "bit 19 by 0x142f5382f" is WRONG in detail; confirmed with this
  correction.**
  asset 140577 belongs to the mesh graphs (reader 0x142aa17c0).
- **How long** (reader 0x1429afa90 of Mesh, milliseconds): state 2 gets ConstructionEffectDuration (+0x28, usual 600;
  read at 0x14375f4f4, sent at 0x14375f5d7), state 7, the upgrade, ChangeGUIDEffectDuration (+0x40, usual 850; read at
  0x14375f979, sent at 0x14375fa4d). A length of 0: no effect. State 6 is the collapse (table 0x1424bbd54).
- **When not**: kind 1 and kind 0xE need bit 0 of +0x193 (0x1424bb891, 0x1424bbd0b). 0x1424c13b0 sets it and takes it away
  when a material of the object has SPLAT_MAP_ENABLED 1 (115 shipped materials). A plan does not ask for it. Anno 1800 has
  no such rule (its exe does not have the name).
- **Numbers for the shader** (0x14257aff0): as in Anno 1800, proven here on their own: kind 2 gets 1 - time, 0xB and 0xC
  1.5 x time.
- **Lines** (0x142509f10, 0x142509090): sqrt(4e-6) (0x14250a125), 0.95 (0x14250a12d), 1.0472 (0x142509455); ShaderID 4 to 7
  and 26 have none (0x142509128).
- The shader switches AO, GI and mirrored rays off and multiplies all by GetUnshadedExposureFactor (1 / cExposureBuffer[6]).
- **Does one look into a planned house?** Yes, PROVEN from the entry of the pass (2026-12-26). The frame has three ghost
  passes: "Ghost Shadows" (0x1422ae6e0: techniques 3 and 0x11), "Ghost Opaque" (0x1422ae9f0: only 0xD, the collapse) and "Ghost
  Transparent" (registered at 0x1422adc51, 0x1422aeb90 -> 0x14250a960). BluePrintBody (0x12) is asked for in the last one alone, so
  no pass before it lays its depth. Its state block sbGhostSolid has ZWriteEnable FALSE. Each technique has a list (0x1472e72a8
  +0x118 + 16 x technique), a sorted tree filled by 0x14257af80 and walked from its start by 0x14250aa90; the key (compared at
  0x142687c58, c64, c6f) is the shader in use, the mesh and the number of its part. No distance is in it and triangles are not
  sorted. So a wall that is drawn later covers one in front of it. The first part of the key is an address in memory: which
  shader comes first differs from one start of the game to the next. The viewer draws the parts in the order of the file,
  which is the order of the engine wherever two parts share a shader.
- **GhostHolographic (kind 0xD): NOT FOUND as used.** No instruction of the forms `mov byte ptr [reg+6Ch],0Dh` is in the exe; the
  writers 0x1424bbd80, 0x1424bb7b0 and 0x1424b4700 write other kinds. No text file of the game but `ghost.fx` names it. Not proven: a kind
  that comes in through a register from elsewhere. So the viewer draws no building with it.
- `blueprintfill` and `blueprinthatching` are loaded in 0x1425634e0; no text of `ghost.fx` or its includes uses them.
- Viewer: the same files as in ANNO1800-MATERIALS-SHADERS-MAP.md, and the same is missing.
>
> **Job 215, 2026-12-30 (confirmed in today's exe and shipped `ghost.fx`/`tonemap.fxh`/`default.pfx`, see "Job 215" at the end of this file):** `GetUnshadedExposureFactor` is `1/cExposureBuffer[6]` (if `GCF_EYE_ADAPT`) and blueprint body/lines are **not** laid on afterwards: they blend into `RTT_DEFAULT` in the Ghost Transparent pass (pass 0x05; `0x1422aeb90`→`0x14250a960` ids include 18,20; Ghost Opaque `0x1422ae9f0` only id 13) and pass through ResolveDarken (`cDarkeningFactor` — 0.4 while a build grid exists), ColorGrade, Tonemap (`×cExposureBuffer[0]`, `×cExposure` ambient, `FixLows` 0.1/0.7, `ApproxACES`, `FixBanding`) and final `ExactLinearToGamma`. `[0]`/`[6]` cancel in steady state while `1 ≤ raw ≤ 12`; static ambient exposure (Roman/Celtic 0.55, Egypt 0.28) and the tone curve always apply. `psDiffuse`/`psGhostLines` formulas confirmed (see Job 210 and Job 215).

**D319 pass-registration re-read, confirmed 2027-01-01 by drawing (Codex Astra, Extra High):** installed
`0x1422aca10` registers Ghost Shadows (`0x1422ae6e0`) for pass ids 7-10,
Ghost Opaque (`0x1422ae9f0`) for pass 4 and Ghost Transparent
(`0x1422aeb90`) for pass 5. The shadow callback gates on `[arg1+0x10]`
and dispatches techniques 3 and 17; opaque dispatches 13; transparent enters
`0x14250a960`, whose list includes techniques 18 and 20. Shipped `ghost.fx`
makes `BluePrintBody` technique 18 call `psDiffuse` (`:2731-2742`,
`:1749-1786`): it multiplies texture alpha by `ghostColor.a`, clips at 0.01
and leaves its RGB tint line commented out (`:1757-1763`). This is static
registration/callback and source evidence, not a live frame or a complete
pass resource/state decode. *Viewer:* no engine pass binding;
`rust/render/src/planned.rs` uses its own GLSL. W319's state/action inputs
remain missing; no viewer run was made. *Finds again:* pass-name strings and
registration calls in `0x1422aca10`, callback addresses above, and the two
shipped shader paths.

### Job 111 (Anno 117), own piece (b): shader path, constants, writers and formulas of blueprint and ghost looks (re-read 2026-12-28, installed exe raw `short`/`code` + shipped shaders extracted today)

confirmed 2026-12-28 by `checks`, read again in the shipped `ghost.fx` and `functions.fxh` of Anno 117: `psDiffuse`, `psGhostLines` with
(true, false, 6.0, 0.0, 0.25), `GhostFlash`, `ConstructionDeform`, the two state blocks (the body writes no depth here, in Anno 1800 it
does); in the exe the white colour and bit 19 (0x142f5382f to 0x142f53869). NOT read again: the writer 0x14257aff0, `psGhostSolid`.
WRONG, 2026-12-28: `rust/files/src/plans.rs` does not read the tags of Anno 1800 for Anno 117; it reads the white from 0x142f53869.

**The golden glow of what is built or upgraded, as our program draws it (S15, 2026-12-28; read again that day in the shipped `ghost.fx`
and `functions_lighting_base.fxh` of Anno 117).** `texLumi = 0.2 + 0.8 * dot(picture, 0.33)` takes the picture **in linear light**
(`SAMPLE_BINDLESS_TEXTURE2D_UPSCALED_SRGB` in `psDiffuseHighlight` and `psUpgrade`), and the light only adds
`Glow.rgb * Glow.a * cGlowBrightness` (`functions_lighting_base.fxh:308`): nothing is taken from the surface. Anno 1800 does both the
other way. Our program: `render/shaders/scene.frag` (`planned_effect`), Show > "Blueprints of the game"; until 2026-12-28 it took the stored
picture here too, and the glow was too strong on all but white walls. How Anno 117 shows an object in the hand while one places it is
UNKNOWN: our show has none of it there, and nothing stands in for it. — **Updated 2026-12-29 (job 125): partly proven — preview `0x143505b00`, tint driver `0x143508d70` (status 0..4, blueprint flag), base colour `ColorConfig 140577 BuildColors.<Region>.InvalidObjectBaseColor[mode]` (0xC8C0504D etc.) with 750 ms pulse for status 0..3, record bit31+colour override → node+0x8c → GhostParam3.x, kinds 0 (GhostSolid+Lines) / 15 (BluePrintBody+Lines) / 21; writer of `Mesh+0x2d bit1` (kind 0 selector) is protected/UNKNOWN, see Job 125 at file end.**

**Re-read of the section "The ghost effect" (2026-12-26):** the technique list 0..24 (`ghost.fx`), kind->techniques `0x14257adb0`, the
kind rules of `0x1424bbd80`/`0x1424bb7b0`, the 0xFFFFFFFF plan colour, the durations, the line thresholds and the
"Ghost Transparent only" rule are confirmed today; additions and exact shader formulas follow.

- **Shipped files (extracted today):** `data/shaders/fx/ghost.fx` (94,971 B, `shaders.rda`),
  `data/shaders/include/constants_ghost.fxh` (1,063 B, `shaders.rda`); `GhostFlash` is defined in
  `data/shaders/include/functions.fxh` (95,829 B, `shaders.rda`).
- **Constants (`constants_ghost.fxh`, PROVEN shipped source, 117's own layout):** `shared root_constant cbuffer
  cbGhostIndexData { uint cParamBaseOffset; uint cDiffuseTexIndex; }` (NOT 1800's fixed 4-instance `cbGhost`) plus
  `bindless StructuredBuffer<GhostParams> cGhostShaderParams`; `struct GhostParams { float4 GhostParam0..3; }`. Getters
  in `ghost.fx` lines 26-38: `GhostParam0.xyz` box centre, `.w` current time; `GhostParam1.xyz` box extents, `.w` last
  time; `GhostParam2.xyz` effect direction, `.w` object Y position (terrain height adaption); `GhostParam3.x` colour
  (R8G8B8A8 via `UintToColor`), `.y` = bits: `0x3FFFFF` instance data key, bit 22 `GetGhostNoTerrainAdapt`, bit 23
  `GetDeformToTerrainHeight`, bit 24 `GetGhostIsSkinned`; `.z` = uint constant index; `.w` = last-index flag (bit 31
  ignored, `GetGhostLastIndex`). `GetGhostColor = UintToColor(asuint(GhostParam3.x))`.
- **Writer of the numbers for the shader `0x14257aff0` (2745 B, 5 parts, only caller `0x142579b80` at `0x142579eb7`;
  raw `short` checked):** fills the 4 `float4` per instance. Time formula (`0x14257b0dc..0x14257b1a4`):
  `t = (i[renderClock+0x320] - i[renderClock+0x324] - r10) / float(r11)` where `renderClock =
  q[0x14746f0c8]`; clamp to `[0,1]`; if technique `arg5 == 18` skip the clamp; if `arg5 == 2` → `1 - t`; if
  `arg5 == 11` or `12` → `1.5 * t` (`0x14257b154..188`; constants `1.5` at `0x146323dcc`); the box/rotation part
  `0x14257b8b0..0x14257ba93` uses object transform scale `0.6` (`0x146323b40`; `mesh+0x5c` centre, `+0x60/+0x64/+0x68`
  half extents), matrix helper `0x1426bacd0`, object height `i[obj+0x74]` into GhostParam2.w (`0x14257ba35`), masked
  index `0x1463246e4` = `0x7FFFF`. *Meaning:* packs every ghost instance's box, time, direction, height, colour and
  flags for the bindless `GhostParams` buffer. *Viewer:* not used (viewer `rust/render/src/planned.rs` uses its own
  GLSL). *Finds again:* calls at `0x142579eb7`, time block `0x14257b0dc..1a4`, store block `0x14257b648..ba93` (see
  `short`), constants `1.5`/`0.6`/`0.5`/`-1`/`524287`.
- **D319 writer-colour re-read, confirmed 2027-01-01 by drawing (Codex Astra, Extra High):**
  installed `0x14257aff0` loads the default packed word from `node+0x8c`
  (`0x14257b06c 8B 86 8C 00 00 00`) and keeps it in its local
  (`0x14257b081`). For a technique-group byte `g` with
  `g <= 18 && ((0x75C06 >> g) & 1) != 0` (`0x14257b1d4..1e6`), it replaces
  that word from `[r9+0x30]` at `0x14257b467 41 8B 41 30`; the selected word
  is stored at `GhostParams+0x30` by `0x14257b588 C4 C1 7A 11 47 30`.
  Manager `0x142579b80` supplies the technique group from table
  `0x14558f550` and calls the writer at `0x142579eb7`. That table maps
  technique ids 0/1 to group 0 and ids 18/20 to group 15; neither group
  selects the alternate source, so those build/blueprint techniques use
  `node+0x8c`. At `0x142579eb7` the manager passes `v92` as writer arg4.
  The manager routine is a table entry at `0x145597d58` slot 0; `callers`
  finds no direct code call to it, and `short` leaves its incoming `farg4`
  unresolved. Therefore the source of the writer's alternate `[r9+0x30]`
  input remains **UNKNOWN**.
  This confirms the renderer's color-word route, not a window action/status
  mapping or selected-building tint. *Viewer:* not used. *Finds again:*
  the manager call and table (`callers`/`refs`/`slots`), writer bytes above,
  group-table bytes at `0x14558f550`, and `GetGhostColor` in shipped `ghost.fx`.
- **Colour and plan bit, writer `0x142f53780` (1160 B; raw `code` checked at `0x142f53822..870`):** for a placed plan
  the request is built with `s_cc/s_c4 = -1` (`0x142f53861 48 C7 45 AC FF FF FF FF`, `0x142f53869 C7 45 B4 FF FF FF
  FF` = colour **0xFFFFFFFF**, alpha 1.0), flag bit 19 set by `0x142f5382f B8 00 00 08 00 mov eax,80000h` +
  `cmovne esi,eax` (`0x142f53834`), stored at `0x142f5384a`. *Shipped 117:* `about BlueprintColor` shows only
  ColorConfig asset 140577 > `MeshGraphColors > EdgeOutlineColors > BlueprintColor` = -1 (White; all vision modes),
  read by `0x142aa17c0` into `arg1+8` (for the mesh-graph edge outline colour, not the plan ghost); 117's ColorConfig
  has no `BlueprintColorPerRegion` (`about` confirms NO BlueprintColor in 117 properties beyond that item) — the plan
  ghost colour is the constant 0xFFFFFFFF above. *Meaning:* placed blueprint white, alpha 1; bit 19 marks a plan.
  *Viewer:* not used for the ghost; `rust/files/src/plans.rs` is shared code reading 1800 tags. *Finds again:* bytes
  `B8 00 00 08 00 ... 0F 45 F0`, `48 C7 45 AC FF..`, `C7 45 B4 FF..`, `about BlueprintColor`.
- **Blueprint shader path (`ghost.fx`, raw source):**
  - `BluePrintBody`: `vsGhost(0.0,0.0,0.0,VS_GHOST_NONE)` + `psDiffuse()`, state `sbGhostSolid` (117: `ZFunc
    GREATER_EQUAL`, `ZWriteEnable FALSE`, `ColorWriteEnable 0xf`, premultiplied blend; old note confirmed). `psDiffuse`
    (117): `diffuse = SAMPLE_BINDLESS_TEXTURE2D_UPSCALED_SRGB(cDiffuseTexIndex, TexCoord)`; `alpha = diffuse.a *
    ghostColor.a`; `clip(alpha - 0.01)`; `PbrLighting` with `BRDF_FLAG_DISABLE_GI | BRDF_FLAG_DISABLE_AO |
    BRDF_FLAG_DISABLE_REFLECTIONS`, Albedo `diffuse.rgb`, Gloss 0.1, Metallic 0; again the `ghostColor.rgb` tint line
    is commented out in the shipped source, so body RGB = the building's own diffuse lighting and only alpha comes
    from the ghost colour; `output.a = alpha`; premultiply `rgb *= GetUnshadedExposureFactor() * output.a`;
    `PackRTTDefault`. `BluePrintConstruction`: same with `VS_GHOST_CONSTRUCT_DEFORM`.
  - `BluePrintLines` / `BluePrintLinesConstruction`: topology LineList, `PassthroughDefines = DISABLE_TEXTURE_FEEDBACK`,
    `vsGhost(0.0004,0.0,0.0,VS_GHOST_NONE)` or `VS_GHOST_CONSTRUCT_DEFORM`, `gsGhostLines2(3.5)`,
    `psGhostLines(true,false,6.0,0.0,0.25)`; state `sbGhostLines2` (117: `ZFunc GREATER`, `ZWriteEnable TRUE`, premult).
  - **Line formula (same `psGhostLines`/`gsGhostLines2`/`GhostFlash` as 1800, checked in 117 source):** colour =
    ghost colour; `a = ghostColor.a * 0.25`; `clip(a - 0.01)`; `rgb = ghostColor.rgb * 6.0`; moving flash
    `GhostFlash(PositionWS) = AbsPow(sin((x+y+z)*0.1 + cTimer.x*0.8)*0.5 + 0.5, 200.0)` (verified today in 117
    `functions.fxh`); `rgb += flash * ghostColor.rgb * 8.0`; cloud noise `GetCloudNoise = (sin(t+x*2.0)*0.5+0.5) *
    (sin(t+y*1.17)*0.5+0.5)`, `rgb *= cloudNoise*0.5+0.5`; sparkle intensity 0.0 for BluePrint (sparkle off);
    `constructionFading = false`; premultiply `rgb *= GetUnshadedExposureFactor() * a`; `PackRTTDefault`. Line width:
    `camDistanceWS = 6.0 + AbsPow(|pos0-camPos|, 0.7)`;
    `sizeFactor = camDistanceWS * tanFOV / (REFERENCE_VIEWPORT_HEIGHT * cUpscaleFactor)`;
    `thickness = 3.5 * sizeFactor`; quad corners ±orthogonal*thickness ±0.5*lineDir*thickness.
- **Placing/selection ghost shader (`GhostSolid` etc.):** `GhostSolid` p0 `vsGhost(0,0,0,NONE)` + `psGhostDepth(false)`
  (state `sbGhostDepth`: ZWrite true, colour write 0), p1 `vsGhost(0.000005,0,0,NONE)` +
  `psGhostSolid(GetGhostColor(input.InstanceID), 0.2, false, true, false, 0.0, 0.0, false)` (117 arg order: minAlpha
  0.2, applyRimFactorToColorInsteadOfAlpha false, addNoiseToRim true, addGrid false, freq 0.0, brightness 0.0,
  alphaTest false); state `sbGhostSolid`. Formula of 117 `psGhostSolid`: `output = color`; `rgb *= 2`; `edge = 1 -
  dot(normalize(cam-pos), normalize(normal))`; `rim = Pow4(edge)`; `rim = rim*(1-minAlpha)+minAlpha`; if
  `addNoiseToRim`: `rim *= GetCloudNoise(PositionScaledOS)*0.05+0.03`; `ghostColor = GetGhostColor`; if
  `applyRimFactorToColorInsteadOfAlpha`: `a *= ghostColor.a; rgb *= rim` else `a *= ghostColor.a * rim`; if `addGrid`:
  grid formula (same as 1800, below); `rgb = ApplyUndiscovered(rgb, posWS)`; premultiply `rgb *=
  GetUnshadedExposureFactor() * a`; `PackRTTDefault`. `GhostHolographic` uses
  `psGhostSolid(color, 0.75, false, true, true, 3.0, 1.0, false)` (cloud noise + grid); `GhostLocked`/`GhostUnlock`
  add grid 16.0/0.1*n.y. **Outline techniques:** `GhostOutline` (and `GhostSimpleOutline`/`GhostQuestOutline`/...):
  depth-only `psGhostDepth(true)` with `sbOutlineMarkStencil`, then stencil outline passes `gsGhostOutline(0.0004,
  2.5)` with `psGhostOutline(float4(color.rgb, 0.9), 2.0, OUTLINE_ADD_FLASH|OUTLINE_ALPHA_TEST)` and width 5.0 alpha
  0.1; `GhostLocked`/`GhostUnlock` add a construction pass `psGhostConstruct(float4(0.3,0.4,0.5,1.0), 4.0, true,
  (0,1,0))`; `BluePrint` kinds use body+lines only.
- **Pattern (grid/sparkle) formula in 117 `psGhostSolid` when `addGrid = true` (PROVEN shipped source, same as 1800):**
  `lineWidth = fwidth(dot(PositionScaledOS, (1,1,1)))`;
  `grid = AbsPow(|frac(PositionScaledOS*2)*2 - 1|, (1/lineWidth,1/lineWidth,1/lineWidth))`;
  `rgb += dot(grid, (1,1,1)) * 5 * ghostColor.rgb`;
  `gridIntensity = saturate(sin(dot(PositionScaledOS.yz,1) , dot(PositionScaledOS.xy,1)) + cTimer.x)`;
  `sparkleGrid = AbsPow(|frac(PositionScaledOS.xz*2.0/gridSparkleFrequency)*2 - 1|, (3*gridSparkleFrequency)^2)`;
  `sparkle = sparkleGrid * grid.xz * AbsPow(gridIntensity, 10)`;
  `rgb += ghostColor.rgb * 500 * gridSparkleBrightness * dot(sparkle, (1,1))`.
  `GetCloudNoise = (sin(cTimer.x + p.x*2.00)*0.5+0.5) * (sin(cTimer.x + p.y*1.17)*0.5+0.5)` (`ghost.fx` lines
  157-163). `blueprintfill.png`/`blueprinthatching.png`: loaded in generic shader-resource loader `0x1425634e0`
  (2910 B, loads `constants.fxh`, `noise_tex_3_16.png`, etc.; raw `short` checked); no string of `ghost.fx` or its
  includes uses them (old note line 974 confirmed; their consumer remains UNKNOWN).
- **Building-site deform in `vsGhost` (`VS_GHOST_CONSTRUCT_DEFORM`, used by `GhostConstructionSolid` and
  `BluePrintConstruction`; PROVEN shipped source 117 `ghost.fx` `ConstructionDeform` + `TriangleWave` in
  `functions.fxh` today):** if `flags & 1` after world transform:
  - `extents = GhostParam1.xyz`; `rawGradient = saturate((positionWS.y - GhostParam2.w) / (extents.y * 1.8))`;
  - if `positionWS.y > GhostParam2.w`: `time = saturate(GetCurrGhostTime(i) * 2.0)`;
    `strength = 0.25 + max(max(extents.x, extents.z), extents.y) * 0.25`;
    `TriangleWave(x) = abs(frac(x - 0.5) * 2 - 1)` (verified in 117 `functions.fxh` line 1096);
    `positionWS.y -= Pow2(TriangleWave(time)) * 0.4 * strength * rawGradient` (same as `AbsPow(...,2.0)` in 1800).
  - Dip maximum `0.4 * strength * rawGradient` at `t = 0.25`, zero at `t >= 0.5`; no XZ wobble (commented out).
- **Technique order and kinds (confirmed raw):** technique list order in `0x14250a960` (297 B, only caller
  `0x1422aeb90`): calls `0x14250aa90` for ids 6,0,1,7,5,8,9,10,12,11,14,15,16,18,20,19,21,22,2,23,24 (Ghost
  Transparent; 18 BluePrintBody, 20 BluePrintLines, 19 BluePrintConstruction, 21 BluePrintLinesConstruction).
  Kind->techniques `0x14257adb0` (456 B) branches 0,1,3..19, 2 none. Kind writer `0x1424bbd80` (625 B): record
  `+0x38` bit 19 (`>> 19 & 1`) → `b[obj+0x6c] = 15` (`0x1424bbdb0`), bit 25 → 19, bit 29 → 19 with `+0x50 |= 0x200000`,
  exact tests at `0x1424bbda2..bbf0`. `GhostHolographic` kind 0xD still NOT FOUND as written (old note confirmed).
- **UNKNOWN (b):** consumer of `blueprintfill`/`blueprinthatching`; exact meaning of each GhostParam3.y high bit
  beyond the shader getters; whether the `.fxo` of BluePrintBody differs from source; the small remainder of the
  2745-byte writer's box rotation not written out term by term (own `short` only partially read).

### Job 111 (Anno 117), letters (a) and (c): state flags, placing ghost, building site (2026-12-28, installed `Anno117.exe` raw `code`/`short`/`about` + shipped `assets.xml`/`ghost.fx`; subagent 111A + own raw checks)

confirmed 2026-12-28 by `checks`, read again in today's exe: the usual state 0x47 (0x14337a0aa), 0x66 for a blueprint (0x1431516ff to
0x14315170d), bit 5 to bit 19 of the draw record (0x14375b2e2 to 0x14375b347), bit 3 to bit 17 (0x14375b28f to 0x14375b2a1), the kinds 15
(0x1424bbda2 to 0x1424bbdb0) and 16 (0x1424bb871 to 0x1424bb87b), the usual 600 ms.
To be read rightly: "skipped for blueprints" (0x14375f5e3) is only what follows it, the effect of a .cfg and the light of the grid. The
wobble of the model is sent before it (0x14375f5d7), so a blueprint that is placed wobbles too, as in Anno 1800.
NOT read again: the monuments, the preview's own look (UNKNOWN in the text as well).

#### (a) Which flag/state marks a blueprint and a placing ghost, who sets it

- **State word `CGameObject +0xB4` ("StateBits"), 32-bit bitmask (PROVEN raw):** `CGameObject::Create 0x14337a010` sets
  default `0x14337a0aa C7 81 B4 00 00 00 47 00 00 00 mov dword [rcx+0B4h],47h` = **0x47** (GameLogic 1 | Visible 2 |
  BuildBlockPrediction 4 | AllowSelectable 64); `0x14337a1c0 41 89 85 B4 00 00 00` stores arg10 initial StateBits
  passed from factory `0x14e35edf0` (thunk `0x14306c600`) -> `0x14e35e1d0` -> `0x14e92ad90`. `CGameObject::ChangeState
  0x14337f830` reads old `[rsi+0B4h]` at `0x14337f8b9 44 8B BE B4 00 00 00` and stores new at `0x14337f8c0 89 9E B4 00 00
  00`; if old had bit 5 (`0x20`) and new has not (`0x14337fa48 test r15b,20h`), it fires
  `BlueprintStateChangedEvent` (`0x14572f768`); `Obj::Destruct 0x143380230` fires the same for destroyed objects with bit5
  set and bit0 clear. Bit meanings registered for scripts in `0x144064d00` (`STATE_*` names via `0x1415e8ec0`):
  GameLogic=1, Visible=2, BuildBlockPrediction=4, **BuildMode=8**, Transit=16, **Blueprint=32 (0x20)**,
  AllowSelectable=64, TemporaryDisabled=128; composites `STATE_DEFAULT=71` (0x47, `0x14406558f`),
  `STATE_DEFAULT_BLUEPRINT=102` (0x66, `0x14406550c/522`), `STATE_ALL=127` (`0x14406560d`); saved as string
  `"StateBits"` by serializer `0x14337c220` (`0x1403f78e0` at `0x14337cb44`, 9 bytes; both save/load).
  *Viewer:* not used (no Rust code reads `+0xB4`). *Finds again:* `"StateBits"` `0x145730170`, `"STATE_BLUEPRINT"`
  `0x1457b18c8`, `"STATE_BUILDMODE"` `0x1457b1950`, bytes `C7 81 B4 00 00 00 47 00 00 00`, `89 9E B4 00 00 00`.
- **Blueprint (`+0xB4` bit 5 = 0x20):** `CBuildModeManager::BuildGameObject 0x143150c30` sets state **0x66** for a blueprint
  else **0x47**: `0x1431516ff B9 66 00 00 00 mov ecx,66h`; `0x143151704 41 B8 47 00 00 00 mov r8d,47h`; `0x14315170a 40 84
  FF test dil,dil`; `0x14315170d 44 0F 45 C1 cmovne r8d,ecx` (our raw `code` read at `0x1431516f7..718`); flag source
  `0x14314ad40` builds arg8 = `((arg4^1)+1)<<5 | arg5 | 0x80` (`0x14314ae97..ed2`, call `0x14314aeff`), so arg4=1 ->
  **0x20** (blueprint), arg4=0 -> 0x40 (bit6 blocks blueprint); "auto blueprint" may set the local flag when arg8 bit6 is
  clear after cost check (`0x1431514ce..157f`, log string `"auto blueprint"` `0x14570bcc8`). Blueprint creation fires
  `BlueprintBuiltEvent` (`0x14570bcf8`) at `0x143151948`. *Meaning:* a placed blueprint object is created with
  `Visible|BuildBlockPrediction|Blueprint|AllowSelectable` (0x66) instead of 0x47. *Viewer:* not used. *Finds again:*
  bytes `B9 66 00 00 00 41 B8 47 00 00 00 40 84 FF 44 0F 45 C1`.
- **Render-record flag for blueprint:** `0x14375b1c0(hostNode, *flags, *colour1, *colour2)` (called from record builder
  `0x15006e7c0` at `0x15006e8db`): `0x14375b2e2 8B 88 B4 00 00 00 mov ecx,[rax+0B4h]`; `0x14375b2e8 C1 E9 05 shr ecx,5`;
  `0x14375b2eb F6 C1 01 test cl,1`; `0x14375b2ee 75 53 jne 0x14375b343`; `0x14375b343 0F BA EA 13 bts edx,13h`; `0x14375b347
  89 17 mov [rdi],edx` -> **draw record `+0x38` bit 19 = 0x80000**. Scene-node record copied at `0x1424abe00` (conditions
  `+0x3C`, flags `+0x38`). What it does: `0x1424b4110` passes the record to `0x1424bbd80` (no running visual state) /
  `0x1424bb7b0` (with a visual state):
  - no visual state: test bit19 at `0x1424bbda6 jae 0x1424bbdba`; `0x1424bbdb0 41 C6 41 6C 0F mov byte [r9+6Ch],0Fh` ->
    ghost **kind 15** (BluePrintBody 18 + BluePrintLines 20 from `0x14257adb0`);
  - visual state 2: `0x1424bb871 41 F7 40 38 00 00 08 00 test dword [r8+38h],80000h`; `0x1424bb87b b[arg1+0x6C]=16`
    (BluePrintConstruction 19 + BluePrintLinesConstruction 21);
  - visual state 3: `0x1424bb8af test [r8+38h],80000h` -> `0x1424bb8cf C6 43 6C 0F mov byte [rbx+6Ch],0Fh` + alpha of
    both colours times `(1 - t)` (`0x1424bb904/0x1424bb932`). *Viewer:* not used in Rust today. *Finds again:* bytes above
    and kinds `41 C6 41 6C 0F` / `C6 43 6C 0E` (kind 14 on state 7).
- **Placing ghost (`+0xB4` bit 3 = 0x08, `STATE_BUILDMODE`):** preview object `0x143505b00` (called from ghost validation
  `0x143502da0`/`0x143505080`, `0x14351b640`) creates with StateBits **8** (`0x143505e39 C7 44 24 38 08 00 00 00 mov
  dword [rsp+38h],8`; `0x143505e68 call 0x14306c600`), show/hide via state 8 or 10 (`0x143506168 8D 14 55 08 00 00 00 lea
  edx,[rdx*2+8h]`, `0x143506175 call 0x14337f830`; 10 = Visible+BuildMode); placement finalization / pipette `0x14351b640`
  creates objects with **0x0A** (`0x14351becd C7 44 24 38 0A 00 00 00`; `0x14351befd call 0x14306c600`). The placing object is
  `rdgs::CBuildModeObject` (vtable `0x145740910`, building id `+8`, direction `+0x28/+0x29` set by `0x1434fd070`, job 42 not
  re-read here). *Render-record flag:* `0x14375b28f 8B 88 B4 00 00 00 mov ecx,[rax+0B4h]`; `0x14375b295 C1 E9 03 shr
  ecx,3`; `0x14375b298 F6 C1 01 test cl,1`; `0x14375b29b 74 06 je`; `0x14375b29d 0F BA EA 11 bts edx,11h`; `0x14375b2a1 89
  17 mov [rdi],edx` -> **draw record `+0x38` bit 17 = 0x20000**.
- **What record flag 0x20000 does:** `0x1424b4418..0x1424b4451` tests `record+0x38 & 0x221A7FA0` (bits
  {5,7,8,9,10,11,12,13,14,17,19,20,25,29}) and ORs **`[node+0x118] |= 0x40`** (`0x1424b4451 83 8F 18 01 00 00 40 or
  dword [rdi+118h],40h`; same at `0x1424b448a` during a visual-state change) -> the object is drawn through the dynamic
  "drawn anew" path (`0x14a4b0493 -> 0x1424adcf0 -> 0x1424b45f0`). Note `0x1424bbd80` has **no branch on 0x20000**; kind 0
  (`GhostSolid` + `GhostLines`) is selected only when record bit 7 (`0x80`) is set (`0x1424bbd8e` tests sign of byte
  `+0x38`; `0x1424bbd90/98` sets kind 0), and record bit 7 is emitted at `0x14375b275..b2b9` from scene/config byte
  `+0x2D & 2`. **UNKNOWN (a):** exact ghost.fx look a BuildMode preview object gets (StateBits bit3 -> record flag 0x20000
  is proven, but kind/record-bit-7 path for it and ghost-manager `0x142579b80`/`0x14257aff0` constant path not traced);
  exact instruction upgrading a finished monument phase to `UpgradeTarget`. — **Updated 2026-12-29 (job 125): preview look driven by `0x143508d70` (via `0x1435066e0`): status 0..4 from error mask writes CPropertyMesh state+0x48 colour override (base `BuildColors.<Region>.InvalidObjectBaseColor[mode]`; 1/2/3 pulse 750 ms sine; 4 resets sentinel 0x00FF00FF); blueprint flag sets `Mesh+0x2d bit3` → record bit19 → kind 15 BluePrintBody+Lines; record bit7 (`Mesh+0x2d & 2`) → kind 0 GhostSolid+Lines; else kind 21 normal model; kind 0/15 clear node+0x50 bit21 so no solid model draw list; ghost-manager `0x142579b80`/`0x14257aff0` path traced (GhostParam3.x = node+0x8c). Writer of `Mesh+0x2d bit1` protected/UNKNOWN; see Job 125 at file end. Old "record bit7 from scene/config +0x2D" corrected: host is CPropertyMesh (403), `+0x2d & 2`.**
- **Old leads marked:** `0x1424bbd80` bit19->0xF and `0x1424bb7b0` running-state kinds 2/3/7 -> 0x10/0xF/0xE confirmed raw
  at `0x1424bbda6/bb0`, `0x1424bb871/87b`, `0x1424bb8af/8cf`, `0x1424bb898/89e`, `0x1424bbd12/d14`; `0x1424c13b0
  SPLAT_MAP_ENABLED` rule not re-read (lead); old `0x142f5382f` wording corrected where it stood.

#### (c) What a building site shows while it is built (models, sequence, order) **[Job 182, 2026-12-29: confirmed with corrections/additions below; full answer in ANNO117-OBJECT-CONDITION-BITS.md "Job 182".]**

- **Ordinary buildings have no separate site asset/model:** **[Job 182, confirmed 2026-12-29; see "Job 182".]** the building's own `.cfg` model is drawn; no scaffold asset
  is spawned. `DelayedConstruction` exists only on 3 RepairCrane assets (38383, 41581, 179571; templates.xml line 6945,
  default `ConstructionDelay 60000`, reader `0x14cdfdae0` -> block `+0x10`), runtime not traced (UNKNOWN).
- **Construction effect start:** Mesh component (403) `0x14375f470` **[Job 182, confirmed 2026-12-29: thunk `0x1422d43a0` -> protected `0x14a27b610`; state 2 sent at `0x14375f5d7` before blueprint skip at `0x14375f5ee`; see "Job 182".]** (via `0x14375f350(mesh,0)`, called from `0x143387d90` at
  `0x143387ddc`, `0x143655a00` at `0x143655b6d`, `0x14e936b90` at `0x14e936d57`, `0x142d16300` with arg2=0):
  - duration from Mesh `+0x28` **ConstructionEffectDuration** (`0x14375f4e9 je 0x14375f4f4` -> `0x14375f4f4 48 83 C0 28 add
    rax,28h`; properties.xml line 2376 default **600 ms**; reader `0x1429afa90`; 131 assets set 0 — PositionMarkers and 2
    quest objects); scale from Mesh `+0x50` **ConstructionEffectScale** **[Job 182, clarify 2026-12-29: `ConstructionEffectScale` is passed only to the optional ConstructionEffectCfg spawn `0x14a259670` at `0x14375f743`; state-2 effect call takes duration, delay, transform only; see "Job 182".]** (properties.xml line 2380 default 1);
  - `0x14375f5d7 E8 C4 4D B7 FE call 0x1422d43a0` -> thunk to protected `0x14a27b610(world, thread, objectId, lowbits 2,
    transform, duration, arg4, 0xFFFFFFFF)` sends the model construction effect (body protected; old note calls it visual
    state 2);
  - **skipped for blueprints:** **[Job 182, confirmed 2026-12-29: state 2 is sent before this test; blueprints still get state 2/wobble/dust, only ConstructionEffectCfg/GridHighlightEffect skipped; see "Job 182".]** `0x14375f5e3 8B 87 B4 00 00 00 mov eax,[rdi+0B4h]; C1 E8 05 shr eax,5; A8 01 test al,1;
    0x14375f5ee 0F 85 ... jne 0x14375f914` (our raw `short` at `0x14375f5ee`);
  - optional `ConstructionEffectCfg` (Mesh `+0x48`) spawn `0x14375f743 call 0x1422d1c80` -> protected `0x14a259670` is
    reached only if Mesh `+0x48` present and non-empty (`0x14375f604`: `q[v2+0x48]` non-null, `w[...] != 0`); **0 shipped
    assets set `ConstructionEffectCfg`** (0 in assets/templates/properties; definition only), so shipped buildings take only
    the state effect; that block would resolve a sequence ID via `0x1547fdb80(0x146c657b4)` (`0x14375f6d3`; bytes at
    `0x146c657b4`: `00 00 00 01 1c 00 00 01 01 00 00 01 00 00 80 3f`; protected builder). Grid highlight `0x14375f74c`
    needs Mesh `+0x56` `GridHighlightEffect`; only 1 shipped asset sets it (113762 FishShoal Kraken; no building).
- **What is drawn while building** **[Job 182, confirmed 2026-12-29 plus additions: state-2 expiry at `clock >= start+len` (`0x1424d3110`); non-blueprint state 3 fades record colour alpha `(1−t)`; collapse sink/tilt/alpha formulas in "Job 182".]** (running-state record `state`: id `+0x18`, start `+0x1C`, length `+0x2C`; reader
  `0x1424bb7b0`): `t = clamp((float(i[0x14746f0c8]+0x320) - float(i[state+0x1C])) / float(u32(i[state+0x2C])), 0, 1)`
  (`0x1424bb82f..843`; range 0..1). State **2 (being built):** if not blueprint (bit19 clear) and `b[hostcfg+0x193] & 1`
  (`0x1424bb898`), ghost **kind 1** (`0x1424bb89e C6 43 6C 01`), colour2 = 0xFFFFFFFF (`0x1424bb8a2 i[arg3+34h] = -1`),
  techniques {2 `ConstructionSolid`, 3 `ConstructionShadow`} from `0x14257adb0`; if blueprint bit19 -> kind 16
  {19 BluePrintConstruction, 21 BluePrintLinesConstruction}. If `+0x193` bit0 clear -> no ghost effect (kind stays 21);
  old note says `0x1424c13b0` clears it for materials with `SPLAT_MAP_ENABLED 1` (INFERRED, not re-read today). State **7
  (upgrade/ChangeGUID):** `0x1424bbd12` tests `+0x193 & 1` -> `0x1424bbd14 C6 43 6C 0E mov byte [rbx+6Ch],0Eh` = **kind
  14** {16 Upgrade, 17 UpgradeShadow}; duration Mesh `+0x40` **ChangeGUIDEffectDuration** (`0x14375f950` reads
  `q[r1+0x40]` at `0x14375f977`; properties.xml line 2379 default **850 ms**; send at `0x14375fa4d` from old note, not
  re-read). Other state looks: state 3 kind 15 alpha fade `(1-t)`; state 4 kind 10 {7}; states 5/6 collapse kind 11/12
  (`b[arg1+0x88]&0x7f00` selects; `0x1424bba0b`); state 10 kind 18 moving highlight (`0x1424bbd1f`). Kind->techniques
  pairs from `0x14257adb0`: 0->{0,1}, 1->{2,3}, 2->none, 3->{5}, 4->{8}, 5->{9}, 6->{10}, 7->{11}, 8->{12}, 9->{6},
  10->{7}, 11/12->{13}, 13->{14,15}, 14->{16,17}, 15->{18,20}, 16->{19,21}, 17->{22}, 18->{23}, 19->{24}, >19 none. The
  vertex shader wobble for the being-built look is `ConstructionDeform` in own (b) above.
>
> **Job 213, 2026-12-30 (confirmed/corrected from shipped `ghost.fx`, see "Job 213" at the end of this file):** `GhostCollapse` = technique 13, one opaque pass `sbNoCull`, `vsCollapseExplode`/`psCollapseExplode`, no shadow pass; collapse shader time `= 1.5·clamp((clock−start)/duration,0,1)` (group 11, constant 1.5 `0x146323dcc`), dissolve `clip(n − AbsPow(saturate(t−1)·2,0.3)·1.01)` starts at 2/3 duration and clips all at end; `CollapseAnimate`, `CollapseDissolveApproximate`, `CollapseInteriorMapping`, `sbCollapseOutlinedMarkStencil` are unused by shipped 117 techniques; no `CollapseOutlined` in 117. **WRONG:** old "technique 2 GhostParam0.w = 1−t" inversion (technique 2 = t; collapse = 1.5t); tilt fields are record X/Z coordinates (`+0/+8`), not extents.
- **Sequence while building:** no special construction animation sequence shipped. Mesh/DefaultSequence is applied by
  protected `0x150091830` (INFERRED; default Neutral Idle 1 = **100691457** from properties.xml DefaultValues Mesh/
  DefaultSequence); FeedbackController 399 picks event 68 (working=0 -> 100691457 "Neutral Idle 1") or 69 (working=1 ->
  251691777 "Work Neutral 1") with working test `Factory7+0x1C8 > 0` (job 107); an under-construction production building
  therefore plays Neutral Idle 1 (or its `DefaultFeedbackSequence` override) until it works.
- **Order:** object created with StateBits (blueprint 0x66 or normal 0x47; placement finalization 0x0A) **[Job 182, WRONG detail, 2026-12-29: `0x0A` objects created by `0x14351b640` at `0x14351befd` are build-mode preview instances, not the permanent building; permanent object is `BuildGameObject 0x143150c30` with `0x66`/`0x47` (state choice at `0x1431516ff..70d`), effect starts via `0x143151dc5 -> 0x143178430 -> 0x14e936b90 -> 0x14375f350` at `0x14e936d57` (or `0x143387d90` at `0x143387ddc`); see "Job 182".]** -> if not blueprint
  and it becomes GameLogic, construction effect starts (state 2 / kind 1 for 600 ms default, model wobbles by
  `ConstructionDeform` in `ghost.fx`) -> normal draw; upgrade uses state 7 / kind 14 for 850 ms default.
- **Monument "building sites" (the real shipped construction sites):** **[Job 182, confirmed 2026-12-29: 0x1436072e0/icon/event/Colosseum chain/cfg counts confirmed; other monument details still Job 111 leads; see "Job 182".]** 11 Monument assets, all with
  `Object/Variations/Filename` -> stage `.cfg`; stage cfgs contain hundreds of FILE entries (props/scaffolding/decor stage
  models) and exactly two SEQUENCE blocks: **100691457 "Neutral Idle 1"** and **251691777 "Work Neutral 1"** (Speed 1,
  Looped 1, EffectRestartOffset 0, one TrackElement Type 2, Start 0, End 600, Condition 32 for Idle / 64 for Work):
  - Colosseum: `36908` "Monument Colosseum Phase 0" (PhaseNumber 2, MicrophaseCount 30, UpgradeTarget `36911`,
    `coliseum_stage_0.cfg`, 3 MODEL/471 FILE/2 SEQ) -> `36911` Phase 1 (30, ->`36912`, `coliseum_stage_1.cfg`, 2/283/2) ->
    `36912` Phase 2 (30, ->`3621`, `coliseum_stage_2.cfg`, 3/180/2) -> `3621` "Wonder Roman Colosseum"
    (`MonumentEventBuilding`, `coliseum_*.cfg`, `HasMeshFeedback=1`, `DefaultFeedbackSequence=Work`).
  - Campaign Colosseum: `97847` Phase 0 (30, ->97848) -> `97848` Phase 1 (30, ->97849) -> `97849` Phase 2 (30, ->3621);
    `97850` "Phase 1.5 Collapsed" (PhaseNumber 3, MicrophaseCount 5, UpgradeTarget 97849, `coliseum_ruins_02.cfg`).
  - Hippodrome: `153790` Phase 0 (30, ->153791, `hippodrome_stage_0.cfg`, 2/344/2) -> `153791` (40, ->153792) -> `153792`
    (50, ->153793) -> `153793` (60, ->152714) -> `152714` "Wonder Roman Hippodrome" (`HippodromeBuilding`,
    `hippodrome.cfg`, `HasMeshFeedback=1`).
  - `CPropertyMonument` reader `0x14270c910` stores PhaseNumber `+0x10`, UpgradeTarget `+0x18`, MicrophaseCount `+0x20`
    (block via property 347 getter `0x14c4eed50` / `0x1429f5c10`); each phase asset is a Factory (e.g. 36908 `FactoryBase`:
    inputs 5x2174 / 10x2178 / 5x2171 per cycle, storage 150/300/150, `CycleTime 60`) ticked by Factory7 `0x143717df0`.
    On production finish `CPropertyMonument::OnProductionFinish 0x1436072e0` (called from `0x143720470` at
    `0x1437210c0`): `0x143607309 FF 43 20 inc dword [rbx+20h]` (`FinishedMicrophases`); `0x14360732e call 0x1429f5c10 ->
    0x14c4eed50` gets property 347 block; `0x14360733f mov ecx,[rax+20h]`; `0x143607342 39 4B 20 cmp [rbx+20h],ecx`;
    `0x143607345 7C 53 jl 0x14360739a`; at completion sets InfoLayer icon **2001768 "MonumentFinalizable"** (`0x14ff9df30`
    call at `0x14360736d`, assets.xml line 1451272) and calls `0x143608d90` (`0x143607395`); at count == MicrophaseCount
    builds/fires `MonumentConstructionUpdateEvent` (`0x1457465c8`) at `0x1436074da`. When the phase asset changes, handler
    `0x1436062b0` (state 4) resets `FinishedMicrophases = 0` (`0x143606395`/`0x14360668b`), clears the InfoLayer icon
    (`0x14fcb5050`), fires the same event. Order: stage 0 cfg -> (30/40/... production cycles + player finalizes completed
    phase) -> stage 1 -> stage 2 -> (stage 3) -> finished asset; each newly placed/upgraded object also runs the ordinary
    600 ms construction effect and the next-phase change runs the 850 ms upgrade effect; sequence plays idle 100691457 or
    work 251691777 by FeedbackController.
- **Old leads checked:** `ConstructionEffectDuration +0x28 read 0x14375f4f4, sent 0x14375f5d7` confirmed raw; `+0x40 read
  in 0x14375f950 at 0x14375f977` confirmed, send at `0x14375fa4d` not re-read (INFERRED); `+0x193 & 1` tests confirmed at
  `0x1424bb898`/`0x1424bbd12`; `0x1424c13b0 SPLAT_MAP_ENABLED` and shader-number `0x14257aff0` not re-read here (b
  above).
- **UNKNOWN (c):** protected bodies `0x14a27b610`, `0x14a259670`, `0x1547fdb80`, `0x150091830` (sequence on show,
  INFERRED); which look BuildMode preview gets (see (a)); exact instruction upgrading a finished monument phase to
  `UpgradeTarget`; `DelayedConstruction` runtime; whether stage cfg FILE entries contain scaffolding models beyond counts;
  type-2 TrackElement Condition 32/64 semantics (job 101 notes).
- **Viewer use today (a)/(c):** none of StateBits `+0xB4`, record flags bits 17/19, ghost kinds `+0x6C`, Monument stage
  chains/microphases are read in Rust; `rust/files/src/plans.rs` reads plan colour/edge constants/durations and
  `rust/render/src/planned.rs` has own `u_plan` looks Plan/PlanComes/Built/Upgraded shaders (`ConstructionDeform` in
  `scene.vert`); `rust/app/src/planned.rs:177` logs NOT DRAWN blueprint noise. **Finds again:** strings `StateBits`,
  `STATE_BLUEPRINT`, `STATE_BUILDMODE`, `BlueprintStateChangedEvent`, `BlueprintBuiltEvent`, `auto blueprint`,
  `MonumentConstructionUpdateEvent`; bytes listed above; property names `ConstructionEffectDuration`,
  `ConstructionEffectScale`, `ChangeGUIDEffectDuration`, `ConstructionEffectCfg`, `GridHighlightEffect`,
  `MicrophaseCount`/`PhaseNumber`/`UpgradeTarget`.

## Which sides of a material are drawn (Claude, 2026-12-27, PROVEN)

- **A state that names no `CullMode` hides the back.** `0x142384390` (called at `0x14237f308`) begins with the default at `0x146bf6684`, `0x1F` (loaded at
  `0x142384464`). `0x1424ef4d0` gives this number to "CCW" (name `0x14558b278` at `0x1424f07a2`, number at `0x1424f07bf`), and the table `0x1455713e0` makes 1 of it
  (NONE is 0, CW is 2). The front is clockwise on the screen.
- **In the picture** (every technique that draws into RTT_DEFAULT or RTT_NORMALS, all shipped effects followed as a compiler reads them, with `USING_DEFERRED_SHADING`,
  which the exe sets at `0x1425da43f`): the back is hidden. Both sides are drawn of `cloth.fx`, always, and of a material with `DOUBLE_SIDED` 1 in `model_grass`,
  `model_hair`, `model_pbr`, `model_plant`, `model_tree`, `model_tree_experimental`, `model_vat2` and `model_vat3`. So glass, water, decals and streets show their
  front alone. `CullMode = NONE` in the wall decals, streets and ocean decals stands behind `ENABLE_SPLINE_RENDERING`, which the exe sets for what is laid along a line
  (`0x142345fe0`, `0x14250a420`); no .cfg names it. `model_cutout.fx` and `model_volume_cutout.fx`, which only cut, have no single answer.
- **In the map of the sun's shadow** (RTT_SHADOW): the back is hidden too, so what looks away from the sun casts no shadow. Exceptions: `cloth.fx` (`:1084`), and with
  `DOUBLE_SIDED` every `model_*` effect (`sbModelShadow`, `model_footer.fxh:453`).
- **In the maps of the lamps' shadows** (RTT_LOCAL_SHADOW) both sides are drawn: `sbModelLocalShadow`, `model_footer.fxh:465`. The remark there: lamps can stand inside.
- The tag `DoubleSided` (without the line) of a .cfg belongs to area lamps, not to materials.
- **Viewer:** `rust/files/src/sides.rs` reads the number and its name from the exe and follows the sources when the program starts (`Shaders::fronts`), instead of a typed
  list. "Walls seen from inside" (on by default) shows both sides of everything in the picture all the same. `--still backs` lets all cast with both sides.

## 12. MT_SHADER / CShaderManager (installed exe, 2026-12-27, job 115)

All addresses are the installed `Anno117.exe` (390,386,168 B); **PROVEN** unless marked. Code targets at or above `0x1478ed000` are recorded as **UNKNOWN** (protected range; not used as evidence here). Shipped counts are from the current install's `maindata/shaders.rda` (14,346,384,372 B, 34,579 `.fxo`, 119 `.fx`, 154 `.fxh`, 23 `.fxm`): the 34,619 / `a5e40bf2745d8052` numbers in §1 and §6 are from the older 2026-11-07 archive.

### 12.1 Identity, factory, vtables, globals

- **Factory (PROVEN):** device factory `0x14235a470` (engine vtable `0x1455726c0` slot `+0x30`) case 4 at `0x14235a695`: `b9 20 0a 00 00` (`mov ecx,0xa20`), `e8 51 25 bc 02` (alloc `0x144f1cbf0`), `e8 d4 5e 03 00` (call ctor `0x142390580`). Size **0xa20 (2592)**; engine stores it at `[0x14746f0c8]+0x90+4*8 = engine+0xb0`.
- **Base class `CShaderManager`:** name string `0x14559f670` (`"CShaderManager"`); constructor `0x1425d8f40` (1480 B). Final vtables: primary **`0x145596058`** (40 slots), secondary at `+0x20` **`0x1455961a0`** (base ctor stores them at `0x1425d9078..0x1425d9090`).
- **Backend class `rcpfrqCXHszVzRPQZhylTuD`:** constructor `0x142390580` (429 B): `e8 a1 89 24 00` calls base ctor at `0x14239059a`; stores primary vtable **`0x145570688`** (`lea rax,[0x145570688]` at `0x1423905a0`) and secondary `+0x20` **`0x145570d50`** (`0x1423905aa`); constructs member at `+0x310` by `call 0x14a5fe9c0` at `0x1423905ba` (**UNKNOWN** target). Vtable slots are the backend table below. (The older-build addresses `0x145591758`, `0x14556b668`, ctors `0x1425d7df0` / `0x14238f450` in `ANNO117-MANAGER-MAP.md` are not the installed ones.)
- **No `CShaderManagerFS`:** no such text, name-table row or class was found in the installed exe or game data (**NOT PRESENT**; searched `both about`, names tables, strings). The split helpers are `CShaderIncludes`, `CShaderFiles`, `CPSOCreatorFS`, `CEffectFilePassFS`, `CMaterialManagerFS`.
- **Globals:** `0x14746f5e8` = base `CShaderManager*`, stored at `0x1425d9334` (`48 89 35 ad 62 e9 04`) and cleared in base dtor `0x1425d9566`; every `LoadEffectFile` caller and `CheckForPrecompiledShaders` uses it. `0x14746f2a0` = backend `CShaderManager*`, stored at `0x14239070d` (`48 89 1d 8c eb 0d 05`), cleared in backend dtor `0x142390759`; read by material/pipeline/constant code (e.g. `0x14238f504` in `CMaterialManagerFS::BuildMaterialStructures`).

### 12.2 Object layout

**Base subobject (0x000..0x30f; 0x310 B):**

| Offset | Kind / contents | Proof / use |
|---|---|---|
| `+0x000` | vtable `0x145596058` | base ctor `0x1425d9078..` |
| `+0x008..+0x018` | `vector<helper*>` inherited manager base; released by slots `+0x98`/`+0xa0` (`0x142392570` / `0x14238afc0`) | base ctor, `0x1425d8f69..` |
| `+0x020` | secondary vtable `0x1455961a0` | base ctor |
| `+0x028` | `std::wstring` name `"CShaderManager"` (len `+0x38`, cap `+0x40`) | `0x1425d9001` copies `0x14559f670` |
| `+0x048` | 72-byte map/tree sentinel alloc; purpose **UNKNOWN** | base ctor `0x1425d8fb3` |
| `+0x050`, `+0x058` | zeroed scalars/pointers; purpose **UNKNOWN** | base ctor |
| `+0x060` | **`CShaderIncludes*`**: vtable `0x145587f10`, name at `0x145588b88`; map tree `+0x40`; `+0x48`/`+0x50` header hash fields (`+0x50` = c2) | base ctor `0x1425d9340..`, `0x1425d942c..`, `0x1425d93bb` |
| `+0x068` | **`CShaderFiles*`**: vtable `0x145587f90`, name at `0x145588b78`; map `+0x40` key source basename → c3 hash; `+0x48`/`+0x50`; slot `+0x78` = `0x142470da0`, slot `+0x50` = `0x1424714f0` file-read callback | base ctor `0x1425d9485..`; `0x1425db160`; `0x1424714f0` |
| `+0x070` | **global-define vector object** (vtable `0x145588090`): vector at `+0x08..+0x18` of 0x40-byte records `{wstring name +0x00, wstring value +0x20}`; rebuilt by `UpdateEngineSettings` | base ctor `0x1425d94c5`; dtor `0x142470610` loops `+0x40`; base `UpdateEngineSettings` |
| `+0x078` | root folder `std::wstring` (exe folder from `GetModuleFileNameW` IAT `0x14534bed0` at `0x1425db7e6`) | InitDirectories `0x1425db7b0` |
| `+0x098` | cache folder `std::wstring` = `<root>/data/shaders/cache/` + `"WinDX12"` (string `0x145585288`, global `0x146bdb608`) | `0x1425dc632..0x1425dc6f6` |
| `+0x0d8..+0x198` | seven `std::wstring` dirs: `+0xd8 errors`, `+0xf8 precompiled`, `+0x118 preprocessed`, `+0x138 debug`, `+0x158 binaries`, `+0x178 sources`, `+0x198 crashdumps` | `0x1425dc4bd..0x1425dc553`; strings `0x1455a0720`, `0x1455a0730`, `0x1455a0888`, `0x1455a08a8`, `0x1455a08b8`, `0x1455a08d0`, `0x1455a07f0` |
| `+0x1b8`, `+0x1d0` | two vectors (0x18 B headers) used by debug reload; elements 0x10 B at `+0x1b8`; purpose of `+0x1d0` **UNKNOWN** | `0x1425e1740`, dtor `0x1425d9624..` |
| `+0x1e8` | **effect cache** `std::map<key, CEffectFile*>` (sentinel alloc 72; value at node `+0x40`) | `0x1425deb40`; base ctor `0x1425d9201..` |
| `+0x1f8` | `std::set<CEffectFile*>` (sentinel alloc 40, comparator by pointer) of effects being loaded/queued | base ctor `0x1425d9231..`; `0x1425e1077..` |
| `+0x208` | `vector<CEffectFile*>` retry list (0x18 B) | `0x1425e11bd`; `0x1423922f0`; `0x142392470` |
| `+0x220` | `vector<request 0x20 B>` queued file loads (0x18 B) | `0x1425deb40` `0x1425df606`; drained at `0x1425e1000`; cleared by `0x1425d9960` at `0x1425d9985` |
| `+0x238` | 4×u64-key hash set #1 (precompiled check): count `+0x238`, table `+0x240`, key vector `+0x250`, mask `+0x268`, shift `+0x270` | ctor `0x14267a940`; `CheckForPrecompiledShaders 0x1425e0390` |
| `+0x278` | 4×u64-key hash set #2 (files found in `precompiled` dir): buckets `+0x290`, mask `+0x2a8`, count `+0x288` | ctor `0x14267a940`; `0x1425de200` |
| `+0x2b8`, `+0x2d8` | two 0x20-byte `std::string` (SSO len 9): `"anno8main"` (bytes `0x14559f680`), `"localhost"` (`0x145452a18`); purpose **UNKNOWN** (debug compile/reload?) | base ctor `0x1425d92b5..0x1425d9316` |
| `+0x2f8..+0x309` | `+0x2f8` dword `0x1FA0` (8096), `+0x2fc` word 0, `+0x300` qword 0, flags `+0x304..+0x309` (below) | base ctor `0x1425d9317..0x1425d932b`; `b[+0x307]=1` at `0x1425d94e9` |

Flags: `+0x304` = "defines changed" (set to 1 by each define add helper e.g. `0x1425daa77`, `0x1425dae1d`; read in `CRenderEngine::UpdateEngineSettings` at `0x1422bb32d`); `+0x305` = wait/hold flag (set with `+0x306` by `w[+0x305]=0x0101` at `0x1422bb336`; cleared by base slot `+0x50` `0x1425d9a70` when `+0x220` empty, `+0x200==0`, `+0x208` empty); `+0x306` = reload/validate wait (base slot `+0x80` `0x1425d9ab0`); `+0x307` = add `RENDERENGINE_LEAN` if absent (default 1, `0x1425da47c..0x1425da58b`); `w[+0x308]=0x0100` at ctor `0x1425d932b` (purpose **UNKNOWN**).

**Backend additions (`0x310..0xa1f`, 0x710 B):**

| Offset | Contents / proof |
|---|---|
| `+0x310..+0x5ef` | embedded member constructed by `0x14a5fe9c0` (`0x1423905ba`, **UNKNOWN** target; 0x2e0 B). |
| `+0x5f0` | pipeline/PSO manager pointer: read by slot `+0x90` (`0x142390eb0` passes it to `0x142385220`), destroyed via `0x142384f40` in slot `+0x28` (`0x142390c10`); who assigns it **UNKNOWN**. |
| `+0x5f8..+0x608` | `vector<CEffectFile*>` waiting pipelines (`0x142390eb0`: advance via `0x1423b3e50`, clear via `0x1423b8320`; `0x1423922f0` removes an effect; `0x142392470` clears). |
| `+0x610..+0x648` | dword `0x1f` at `+0x610`; sentinel alloc 72 at `+0x618`; vector of 16 pointers (alloc 128) at `+0x628..+0x638`; `+0x640=7`, `+0x648=8`; internal queue, purpose **UNKNOWN**. |
| `+0x650..+0x98f` | 832-byte zeroed array (13×0x40) cleared at `0x1423906c0`; purpose **UNKNOWN**. |
| `+0x990`, `+0x9b0`, `+0x9d0` | three zeroed 8-float blocks; `+0x9f0..+0xa18` zeroed qwords (`+0x9f8` read by constant manager `0x14238c600`); purpose **UNKNOWN**. |

### 12.3 Slots that matter

Base `0x145596058`: `+0x00` `0x1425d9510` → **destructor `0x1425d9550`** (clears `[0x14746f5e8]` at `0x1425d9566`, destroys maps `+0x1e8`/`+0x1f8`, vectors `+0x1b8`/`+0x1d0`/`+0x208`/`+0x220`, hash sets `+0x238`/`+0x278`, dirs, `+0x60`/`+0x68`/`+0x70`, then manager base dtor); `+0x10` `0x1425d96e0` → `0x14af05b70` (**UNKNOWN**); `+0x50` `0x1425d9a70` clears `+0x305` when lists empty; `+0x80` `0x1425d9ab0` if `+0x306` set: when `+0x200==0` clears `+0x306` and calls `0x1425e14d0`, else walks cached effects and for paths lacking `"gui"` sets word `[effect+0x154]=0` (`0x1425d9b2a..0x1425d9b35`); then drains queued requests via `0x1425e1000(arg1, [engine+0x7c])` (`0x1425d9bbe`) and retries `+0x208` effects with `0x1424e8bd0` (`0x1425d9bd9`); `+0x88` `0x1425d9c30` → `0x14af07bd0` (**UNKNOWN**); `+0xa8` **`0x1425d9eb0` base `UpdateEngineSettings`**; `+0xb0` `ret 1`.

Backend `0x145570688`: `+0x00` **`0x142390730` destructor** (clears `[0x14746f2a0]` at `0x142390759`, destroys member `+0x310` with `0x144f1cf14`, calls base dtor `0x1425d9550` at `0x1423907c3`, optional free); `+0x10` `0x142390840` **init wrapper** (`0x1425db7b0` InitDirectories, `0x1425dc950` include scan, `0x1425dd320` source scan, `0x1425ddc70`, `0x1425de200` precompiled scan, `0x1423729d0(+0x310)`, `0x14a606570(+0x310)` **UNKNOWN**); `+0x18` `0x142390bd0` → `0x14a658fb0` (**UNKNOWN**); `+0x20` `0x142390bf0` and `+0x28` `0x142390c10` reset/free (the latter frees `+0x5f0` via `0x142384f40` at `0x142390d0e`); `+0x50`/`+0x80`/`+0x88` same base helpers / `0x1425d9c30` → `0x14af07bd0` (**UNKNOWN**); **`+0x90` `0x142390eb0` PRERENDER** (calls helper vtable `+0x18` on `+8` vector, advances `+0x5f8` with `0x1423b3e50`, starts pipeline jobs `0x142385220(q[+0x5f0])` max 16/call and 3×`[engine+0x7c]` active, and when all lists empty and `[engine+0x320]-[+0xb8] >= 30000 ms` and `0x1424dfc20()!=1` starts the pso cache save job via `0x140420f40` at `0x14239101f`); `+0x98`/`+0xa0` shared vector release `0x142392570`/`0x14238afc0`; `+0xa8` `0x142391050` → `0x14a65c730` (**UNKNOWN**; this is the backend override called as vtable slot 21 by `CRenderEngine::UpdateEngineSettings`); `+0xc0/+0xc8` helper add/remove `0x14258a5b0`/`0x14258a610`; `+0x108` `0x142391580` alloc 152; `+0x118` `0x142391630` walks cached effects; `+0x128` `0x1423922f0` **release effect** (removes from `+0x208` and `+0x5f8`, clears `+0x157`, waits job `i[[+0x5f0]+0xc0]` via `0x140420b80`); `+0x138` `0x142392470` clears `+0x208` and marks/clears `+0x5f8`; `+0xd8` `ret 1`; slots `+0xe8..+0x120` mostly thunks into **UNKNOWN** targets (`0x14a662cd0`, `0x14a666a70`, `0x14a668380`, `0x14a66c680`, `0x14a677020`, `0x14a67a390`).
(Note: in the installed exe `0x142390730` is the destructor, not the kind-map helper noted under that address in `ANNO117-EFFECT-BINDING.md` §2 for an older build; root-signature internals are not re-decoded here.)

### 12.4 Directories, effect cache, precompiled `.fxo` and the four-hash file key

**Startup (`InitDirectories 0x1425db7b0`, 4506 B):** gets module path with `GetModuleFileNameW` (IAT call at `0x1425db7e6`), normalises it to the root folder `+0x78`, builds the `.wstring` directories listed in 12.2 (`errors`, `precompiled`, `preprocessed`, `debug`, `binaries`, `sources`, `crashdumps`, using `0x1403957b0` and `0x1403a93d0`), and sets `+0x98` = `<root>/data/shaders/cache/` + `WinDX12` (`0x1425dc675..0x1425dc6f6`; `WinDX12` = `0x145585288`, pointer global `0x146bdb608`). The backend init wrapper then:
- `0x1425dc950` scans `data/shaders/include` for `*.fxh`/`.fxh` (`0x1455a00e0`, `0x14543fef8`) into `CShaderIncludes` (`+0x60`); `+0x50` is the include-set value used as hash component c2.
- `0x1425dd320` calls `CShaderFiles` slot `+0x78` at `0x1425dd35a`, lower-cases and slash-normalises a directory path (`0x1425dd4c3..0x1425dd4f0`), then scans `*.fx` (`0x1455a0030`) through `0x142470de0` / `0x142471090` / `0x1424714f0`. For each `.fx` file the read callback `0x1424a6af0` computes **FNV-1a64 of the source bytes with signed chars** (`0x1424a6b50`: `movsx rcx, byte [rsi+rbx]; xor rax,rcx; imul rax,rdx` with offset `0xcbf29ce484222325`, prime `0x100000001b3`, loop bytes `0x1424a6b4d..0x1424a6b62`) and stores it under the file's basename in the `CShaderFiles` map. That value is hash component **c3**.
- `0x1425de200` scans `precompiled` for `*.fxo` (`.fxo` literal `0x1455a0748` at `0x1425de271`), parses the four 16-hex components of each filename into four u64 (`0x1425db6b0`, hex digit table `0x145441580`), and indexes them in the hash set at `+0x278..+0x2a8`.
- `CheckForPrecompiledShaders 0x1425e0390` is called once at startup from `0x1422b6310` at `0x1422b71de`. It builds a local set of a fixed 18-name exception list at `0x1425e0790..0x1425e0adc` (`debug_overdraw.fx` `0x1455a0128`, `debug_post.fx`, `misc_cubic2equi.fx`, `model_glass.fx`, `model_tree_experimental.fx`, `model_vat3.fx`, `overlay.fx`, `pathtrace.fx`, `posteffect_kuwahara_filter.fx`, `posteffect_photomode.fx`, `probe_gi.fx`, `process_mesh.fx`, `prototype_gpu_performance.fx`, `prototype_mesh_shader.fx`, `prototype_visibility_buffer.fx`, `raytrace_ao.fx`, `raytrace_ao_denoise.fx`, `raytrace_test.fx`), prepares the check table from fields `+0x238..+0x270` and the current hash components c1 (`[0x14746f5d8]+0x1c0`) and c2 (`CShaderIncludes+0x50`) (`0x1425e03c7..0x1425e045e`), walks all keys in `CShaderFiles`, skips the exception names, and for the others logs via logger `0x1403d5d50` level 7: `"No precompiled shader for file {} (hash: {:016x})\n"` (`0x1455a03a0`, len 50) at `0x1425e0d52..0x1425e0def`.

**Lookup/load (`LoadEffectFile 0x1425deb40`, 3519 B; named `CShaderManager::LoadEffectFile` in names table, string `0x1455a01a0`):**
1. Argument roles: `rcx` manager, `rdx` out `CEffectFile*&`, `r8` effect path (`std::wstring`, e.g. `data/shaders/fx/smaa.fx`), `r9` local define vector (`vector` of 0x40-byte `{name,value}` records), stack `arg5` include-override string (default `0x14543b5b5`, empty), `arg6` load-now flag, `arg7` listener interface, `arg8` flag, `arg9` context. `s_2d8 = ([0x14746f0c8]+0x3c5 == 0) ? u8(arg6) : 1` (`0x1425deb86..0x1425deb97`): while engine `+0x3c5` is set by `UpdateEngineSettings`, loads run "at once".
2. Include override copied to `s_2a8`; effect path normalised via call `0x1425dea00` (tail target `0x14af21410`, **UNKNOWN** ≥ threshold) into `s_2c8`; extension/dir stripped with `0x144f211c0`/`0x140392c50` to the effect basename; cache key built by `0x1424980c0` as `basename|override|name=value;name2=value2...` from `arg4` (0x1425decf7..0x1425df0a3) and searched in the `std::map` at `+0x1e8` (`0x1425deff0..0x1425df08b`, node value `+0x40`). Hit → returns the existing `CEffectFile*`, increments its `+0x148` refcount and appends/notifies listener (`0x1425df0c5..0x1425df189`).
3. Miss → allocates `CEffectFile` with `0x1425de8c0` (`new(352)` = 0x160 B; fields: path wstring `+0x00`, global defines vector `+0x68`, local defines vector `+0x80`, listener vector `+0x110..+0x120`, include override wstring `+0x128`, refcount qword `+0x148`, flags `+0x154`/`+0x155` ready, `+0x156` synchronous/at-once flag, `+0x157` waiting, `+0x158` failed-shaders, `+0x159..+0x15f`), fills path `+0x00` (0x1425df1db), include override `+0x128` (`0x1425df216`), copies manager global defines (`[manager+0x70]` vector) into `+0x68` (`0x1425df316`) and caller local defines `arg4` into `+0x80` (`0x1425df349`), sets `+0x156`, inserts into `+0x1e8` cache and pointer set `+0x1f8` (`0x1425df228..0x1425df2d1`, `0x1425df473..0x1425df4d1`).
4. Path choice: unless `engine+0x81 & 8` (`0x1425df3c4`), calls `0x1425e01a0(manager, effect, &wstring)` (tail target `0x14af27f00`, **UNKNOWN**): if true selects the returned path with kind 2 (precompiled `.fxo`), else keeps normalised path with kind 1 (source `.fx`/fallback) (`0x1425df3d7..0x1425df3ed`). If `engine+0x81 & 8` (or false) it goes straight to kind 1.
5. Read: if synchronous (`s_2d8 != 0`) it calls `0x1403ab250` immediately (callback descriptor `0x14543f490`) at `0x1425df5b6`; otherwise pushes a 0x20-byte request (path kind + context) onto `vector +0x220` and starts the job via `0x1426698f0` at `0x1425df6e1`. `s_2d8` is stored into `+0x156` at `0x1425df765`.
6. Completion `0x1425e1150` (from `0x1425e1000` at most `[engine+0x7c]` = 64 requests/frame within engine `+0x3a8`/`+0x3b0` 7 ms budget, `0x1425e104e..`): calls `0x1424e88f0(effect, kind, ...)` and `0x1424e8bd0(effect)` (sets ready `+0x155`); if not ready adds effect to retry list `+0x208` (`0x1425e11bd`); if kind==2 and `+0x158` (failed shaders) set calls `ShowPrecompiledShaderErrorMessage 0x1425e21a0` (`0x1425e11e4`); calls listener callbacks `vt1`/`vt2` (`0x1425e120c..0x1425e1222`); then (unless `engine+0x81 & 8` or kind==2) computes the 4-hash key with `0x1425db330`, looks up/inserts the precompiled hash sets `+0x240..+0x268` / `+0x278..+0x2a8`, builds the file name with thunk `0x1425db4f0` (target `0x14af1aa00` **UNKNOWN**) from base dir `+0xf8` and the hash quadruple (`0x1425e1381`), and calls `0x1424e9e30(effect, &name)` (`0x1425e138e`).
- **Effect failure log:** lambda_4 `0x1425df990` logs `"Loading effect file {} failed\n"` (`0x1455a0050`, len 30) via logger `0x1403d5d50`; called from read-failure callback `0x1426b6d40` at `0x1426b6d6a`.
- **Failed shaders:** `ShowPrecompiledShaderErrorMessage 0x1425e21a0` formats wide `L"Effect file contains failed shaders"` (`0x14559fde0`, len 35) and for each failed shader `L"{} ({}) for material {} from asset {}"` (`0x14559fe30`), reading shader nodes from the effect tree and context struct (`arg4` fields); used for precompiled effects with `+0x158` set.

**The four-hash `.fxo` name (PROVEN in `0x1425db330`, 437 B):** writes four qwords to `arg3`:

| Part | Source in installed exe | Current shipped value |
|---|---|---|
| c1 | `q[q[0x14746f5d8]+0x1c0]` (`mov rax,[0x14746f5d8]; mov rcx,[rax+0x1c0]` at `0x1425db44c..0x1425db453`; `0x14746f5d8` = `CMaterialManager*` from ctor `0x14258b299`; `+0x1c0` initialised 0 at `0x14258b181`; setter not found below `0x1478ed000` → **UNKNOWN**) | constant `0fa819bac1ecb3c2` in all 34,579 `.fxo` names |
| c2 | `q[q[manager+0x60]+0x50]` (`0x1425db45e..0x1425db46b`; `CShaderIncludes` object; value built by include scan `0x1425dc950`, algorithm not traced below threshold → **UNKNOWN**) | constant `e2581e12708572d9` in all 34,579 names |
| c3 | `0x1425db160`: strips path/ext of the effect path, looks up basename in `CShaderFiles` map → value from `0x1424a6af0` = **FNV-1a64(signed bytes of .fx source)** | `debug aa572802d8ff27c1`, `ghost a52fef47b161e5a9`, `model_decal 96a9334de9ea137e`, `model_pbr 7e72196e0cf6acf3`, `model_plant 917c923c0c8949a1`, `model_street 64fbb9aa2f9d9b66`; `model_skin e99fcd04a3796a85`, `model_hair 205347d3879b1f74`, `cloth a9d555fc774837e9`, `skin_blur 44ff790d7c8f6e50` (all computed from current `.fx` bytes and each present in the archive) |
| c4 | FNV-1a64 (same constants, signed chars; loop `0x1425db3f3..0x1425db413`) of the key string built by **`0x142470a30`**: `<effect basename without ext>\|<include override>\|<global defines joined by ';', each NAME=VALUE>\|<local defines joined by ';', each NAME=VALUE>`; a flag without value is written as `NAME=` (`0x142470a30` lines `0x142470b3a..0x142470cba`) | verified: `debug` + empty override + its 39 global + 6 local defines (e.g. `DEBUG_ZENABLE=`) gives string length 1080 and FNV `7487af017e74f95f` = the shipped file `..._aa572802d8ff27c1_7487af017e74f95f.fxo` |

Filename format: format string in data `0x1455a0760` = `{}{:016x}_{:016x}_{:016x}_{:016x}{}`, extension literal `0x1455a0748` = `.fxo`; thunk `0x1425db4f0` called from `0x1425e1381` (implementation target `0x14af1aa00`, **UNKNOWN** ≥ threshold). Shipped layout matches: `data/shaders/cache/windx12/0fa819bac1ecb3c2_e2581e12708572d9_<c3>_<c4>.fxo`. Current archive statistics: 34,579 `.fxo` in 114 c3 groups; `model_pbr` 15,800, `model_skin` 120, `model_hair` 160, `cloth` 260, `skin_blur` 20 variants; 96 of 119 `.fx` sources have a shipped `.fxo` group; 23 do not (`debug_post`, `misc_cubic2equi`, `model_glass`, `model_tech_artist_01..04`, `model_tech_artist_example`, `model_tree_experimental`, `model_vat3`, `overlay`, `pathtrace`, `posteffect_kuwahara_filter`, `posteffect_photomode`, `probe_gi`, `process_mesh`, `prototype_draw_indirect`, `prototype_gpu_performance`, `prototype_mesh_shader`, `prototype_visibility_buffer`, `raytrace_ao`, `raytrace_ao_denoise`, `raytrace_test`).

**From `CEffectFile` to pipeline objects:** parse/prepare is `0x1424e88f0` / `0x1424e8bd0` (sets ready flag `+0x155`; reads effect fields `+0x38..+0x40`, `+0x110..+0x118`). Pipeline creation is CPSOCreatorFS: `rd3d::CPSOCreatorFS::Execute 0x1423878f0` (writes pipeline handle to `q[record+8]` and sets ready byte `record+0x15 = 1` at `0x142387980` / `0x1423879e2`; record has kind `+0x48`: 1 graphics → `0x142385480`, 0 compute → `0x144996b10`, 2 ray tracing → `0x144997030`; cache field `+0xc8`), helpers `CEffectFilePassFS::CreatePipelineStateObjects 0x14237d720`, `CreateVertexBinding 0x14237cdb0`, `CreateRaytracingPipelineStateObject 0x14237e2f0`, `CreateShaderTableDesc 0x14237e9a0`, `CEffectFileShaderFS::Compile 0x142382cd0`, `CEffectFilePass::Create 0x1424faf40`, `CShaderCompilerDXC::Compile 0x1423aa6f0` (names table `ANNO117-NAMES-FUNCTIONS.md`); the per-frame start of up to 16 pipeline jobs is `0x142385220` from slot `+0x90`. Root-signature/binding internals remain in `ANNO117-EFFECT-BINDING.md`.

### 12.5 UpdateEngineSettings, reset/release

- **Engine call:** `rd3d::CRenderEngine::UpdateEngineSettings 0x1422baed0` calls every manager's `vtable+0xa8` (`ff 90 a8 00 00 00` at `0x1422bb2eb`) and `vtable+0xb0` (`ff 90 b0 00 00 00` at `0x1422bb30f`); sets `byte[engine+0x3c5]=1` at `0x1422bb230` and back to 0 at `0x1422bb3ab`; if any returned true or `byte[[0x14746f5e8]+0x304] != 0`, sets word `[[0x14746f5e8]+0x305] = 0x0101` at `0x1422bb336` (both wait flags on).
- **Base `UpdateEngineSettings 0x1425d9eb0` (2959 B):** reconciles the global define vector `manager+0x70` against current settings: checks existing names with `0x142470760(q[arg1+0x70]+8, &name)` and adds/removes entries via helpers `0x1425daa40`/`0x1425daac0`/`0x1425dabd0`/`0x1425dade0` (each sets `b[manager+0x304]=1` when changed, e.g. `0x1425daa77`, `0x1425dae1d`). Proven names added: `MSAA_ENABLED` (`0x14559f708`, `0x1425da242`), `USING_FORWARD_SHADING` (`0x14559f690`, `0x1425da365`), `USING_DEFERRED_SHADING` (`0x14559f718`, `0x1425da44a`), `RENDERENGINE_LEAN` (`0x14559f6a8`, gated by `+0x307`, `0x1425da58b`), `VELOCITY_TYPE`=`float2` (`0x1455a06c8`, `0x14557eb98`, `0x1425da806..`). (The complete 36 always + optionable global define set is measured from `.fxo` in §3.6.)
- **Reload/revalidate:** `0x1425e14d0` (called from slot `+0x80` `0x1425d9ab0` when `+0x306` set and pipeline queue `+0x200==0`) sets `w[+0x304]=0x0100` (`+0x305=1`), calls `0x1425e1000(-1)`, walks cached effects calling `0x1424e8410` and listener vt3/vt1, and re-loads effects whose path contains `"gui"`, `"constants"` or `"copy.fx"` (or whose `+0x156` is set) with load-now forced via `LoadEffectFile` at `0x1425e169c`. Separately, while `+0x200 != 0` the slot `+0x80` path clears word `[effect+0x154]=0` for cached effects whose path lacks `"gui"` (`0x1425d9b35`).
- **Release:** base dtor `0x1425d9550` clears `[0x14746f5e8]`, frees every effect in cache `+0x1e8` (`0x1425d9754..0x1425d9803`: calls `0x1424e8370`, destroys effect fields `+0x128,+0x110,+0xf8,+0xe0,+0xc8,+0xb0,+0x98,+0x80,+0x68,+0x50,+0x38,+0x20`, frees), frees the tree `+0x1e8`, set `+0x1f8`, vectors `+0x208`/`+0x220`, hash sets `+0x238`/`+0x278`, dirs, `+0x60`/`+0x68`/`+0x70`, strings `+0x2d8,+0x2b8,+0x198..+0x98,+0x78`; backend dtor `0x142390730` clears `[0x14746f2a0]`, destroys `+0x310`, calls base dtor. Slot `+0x28` `0x142390c10` is the separate cleanup/reset path (releases `+0x5f0` via `0x142384f40`, destroys lists).

### 12.6 Materials: which effect names and variants are requested (cloth, hair, skin)

- **CShaderManager knows no material names or ShaderIDs.** Its input is an effect path + include override + local define vector (12.4); the effect basename resolves c3 and the define lists resolve c4.
- **ShaderID→effect tables (data in installed exe):** MODEL table `0x146bf6700..0x146bf6958` (25 records of 0x18 B: `u32 id`, pad, `char* name`, `wchar_t* path`); record id `0x0b` at `0x146bf67c0` = name `"Portrait Skin"` (`0x14558a040`) → `L"data/shaders/fx/model_skin.fx"` (`0x14558a050`); record id `0x0c` at `0x146bf67d8` = name `"Portrait Hair"` (`0x14558a138`) → `L"data/shaders/fx/model_hair.fx"` (`0x14558a000`). DECAL table `0x146bf63f0` (ids 1,2). The table bytes prove these entries; the reader function `0x14ab4e9b0` is ≥ `0x1478ed000` (**UNKNOWN**). Existing counts in `docs/shared/engine/shaders-117-1800.md`: skin 98 materials/50 CFGs, hair 45/36.
- **Cloth:** Clothes class has a constant path stub: `0x1422abd10` = `48 8d 05 09 8e 2b 03 c3` (`lea rax,[0x145564b20]; ret`) returning `L"data/shaders/fx/cloth.fx"` (uses 754 materials/403 CFGs per `shaders-117-1800.md`); CH cloth materials ignore `ShaderID`.
- **Skin blur effect is loaded by CModelManager, not by the material:** model manager vtable `0x145597720` slot `+0x18` = `0x1425956f0`; at `0x142595e0b` it calls `0x14259caf0`. `0x14259caf0` pushes `L"data/shaders/fx/skin_blur.fx"` (`0x14559dd10`, len 28; `0x14259cb60` copies it) and calls `LoadEffectFile` at `0x14259cbb5`: manager `[0x14746f5e8]`, out = `modelManager+0x1828`, defines = 0 (no local defines), include override = empty `0x14543b5b5`, load-now = 0 (async), listener = `modelManager+0x60`, context = stack. The same function creates helper textures/material constants at `+0x1830`, `+0x1838`, `+0x1840` via texture manager `0x1426053f0` (`0x14259ce7b`..). Shipped `skin_blur.fx` has 20 `.fxo` variants (c3 `44ff790d7c8f6e50`).
- **Material blueprints (`.fxm`, 23 files, parsed by `CMaterialManager::ParseMaterialBlueprint` `0x14258bd00` / `0x14258e710`):**
  - `model_skin.fxm` (1,105 B): `material ModelSkin`, section Skin: `cTranslucency` default 0.05 (max 0.2), `cTranslucencyColor` default (1.0, 0.2, 0.1), `cSkinBlurRadius` default 0.2 (max 1.0; "metal texture used as a skin-exclude mask"), `cSkinBlurColor` default (1.0, 0.5, 0.05).
  - `model_hair.fxm` (1,628 B): `material ModelHair`, section Hair: `cSpecAnisotropy` 0, `cPrimarySpecGloss` 1, `cSecondarySpecGloss` 1, `cSpecularMix` 0.5, `cSpecularDistance` 0.2.
  - `cloth.fxm` (5,208 B): `material Cloth`, Common: `DIFFUSE_ENABLED` false, `NORMAL_ENABLED` false, `METALLIC_TEX_ENABLED` false, `cDiffuseColor` default 1, `cGlossinessFactor` 0.5, plus cloth options (rim etc.).
- **`model_skin.fx` (current 16,165 B) — material refs and passes:** declares `MaterialRef ModelCommon[ENABLE_NORMAL_MATERIAL_PARAMETERS, ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS, ENABLE_SHEEN_MATERIAL_PARAMETERS]` and `MaterialRef ModelSkin` (lines 13-21); also `#define SPLIT_PBR_LIGHTING_RESULT`, `BRDF_AO`, `BRDF_SHADOW`, `DISABLE_GLOBAL_ILLUMINATION_PROBES`, `DISABLE_SSAO_SAMPLING` (lines 2-11). Techniques (lines 423-507): `DepthPrepass` (forward only, psSkinForwardPreZ → `RTT_NORMALS`), `ModelDeferred` (`RTT_NORMALS`, psSkinDeferred writes GBuffer normal/gloss/velocity with albedo=1; comment: actual lighting in `ModelTransparent`), `ModelForward` empty, `ModelTransparent` (`RTT_DEFAULT`, `sbModelSkin` ZFunc EQUAL, **psSkin**), `ModelReflection`/`ModelSSR`/`ModelOutline` empty, **`ModelSkin`** (`RTT_SKIN`, `sbModelSkinMask` writes stencil `SKIN_BLUR_STENCIL_REF`, **psSkinMask** outputs MRT `Diffuse` = lit diffuse+translucency and `Params` = float4(cSkinBlurColor, cSkinBlurRadius)).
  - **The two-stage skin path (PROVEN):** `DefaultOpaque` (group 2) registers `"Model Skin"` at `0x1422ad76c`: `0x1422b5170(arg1, 2, 15, 0x1422ae930, "Model Skin" 0x145565ed8, 0)`. Callback `0x1422ae930` → `0x142624ea0`: guards `modelManager+0x1830 != 0` and `b[[0x1472e7308]+0x1848] != 0`, prepares pass `0x14246f030(modelManager+0x1830, 7, 0, arg4)`, draws model lists with `0x142625ea0(arg1, 0x800000)`, then calls **`FinalizeSkinBlur 0x142627190`** (`0x142624f6d`). `FinalizeSkinBlur`: requires effect `[0x1472e7308]+0x1828 != 0`, ready byte `+0x155 != 0`, `arg1+0xa0 != 0`, and `+0x1830/+0x1838/+0x1840 != 0` (`0x1426271c0..`); runs two full-screen passes of `skin_blur.fx` (pass index 0 = SkinBlurX, then 1 = SkinBlurY) via `0x14246f030` / `0x1424e9790` / `0x1424e9870`, binding `[0x1830]+8/+0x10/+0x48` textures at slots `arg1+0x88/+0x90/+0x98` and drawing with `vtable+0x22(4,0)`. RTT_SKIN MRT targets `skinDiff`, `skinParams`, `skinDepth`, `skinBlurTemp`, `skinBlurResult` are created in `0x1422aee20` (names `0x145566a50/a40/a30/a20/a10`, e.g. `0x1422b1515`, `0x1422b2371`).
  - **Shading formulas:** `psSkin()` (lines 263-294) = `SkinShading` + `SampleSkinBlur(input.Position.xy, depth)` + `PbrLighting`: `lit = max(0, pbrResult.Specular); lit += lerp(blurredDiffuse, pbrResult.Diffuse, skinExcludeMask)` (line 278); output premultiplied alpha, packed RTT_DEFAULT. `SkinShading` (lines 69-181): albedo from diffuse × `cDiffuseColor` × input colour; normal map with `SHADER_AA_SAMPLES`; gloss; `metallic=0`, AO = metal sample alpha, `skinExcludeMask = metallicSample.r` (line 153) **[Job 187, confirmed 2026-12-29: `model_skin.fx:150-153`; see "Job 187".]**; `AddSheenToAlbedo` always applied (lines 161-166); no metallic. `SampleSkinBlur` (197-249): with `MSAA_ENABLED` 5-tap depth-weighted bilateral (`GetDepthWeight` `AbsPow(1-|d-c|/max, 64)` lines 185-193), else `TEXELFETCH2D(cSkinBlurTex, screenPos, 0).rgb` (line 247; `cSkinBlurTex` declared in `constants.fxh:435`, `TX_SRV_REG34`). `GetSkinTranslucency` (37-65): shadow-based thickness `Pow2(GetShadow(BRDF_SHADOW_RADIUS*6,16,...,0))`; normal masks `saturate(dot(n,L)+0.3)` for vertex normal and normal map, lerp by `thickness*0.3`; `sssMask=thickness*normalMask`; `sssColor = cTranslucency * cLightBuffer[0].LgtDiffuse * AbsPow(cTranslucencyColor, 1+(1-thickness)*8)`; returns `sssMask*sssColor`.
  - **`skin_blur.fx` (current 6,604 B):** techniques `SkinBlurX` (lines 181-193) / `SkinBlurY` (195-207), state `sbSkinBlur` (stencil `SKIN_BLUR_STENCIL_REF`, lines 160-178), `SeparableSkinBlur` (50-134): reads `cSrcTexDiff/cSrcTexDepth/cSrcTexParams` by `TexelFetch`; `materialBlurColor=params.rgb`, `materialBlurRadius=params.a`; depth factor `1/posVS.z`, FOV factor `1/cCameraBuffer[CAMERA_MAIN].FOV.z`, screen factor `cBackBufferSize.y/1080`, `BASE_BLUR_DISTANCE=50`, `KERNEL_RADIUS=8` (17 taps), interleaved-gradient-noise rotation, weight `Pow2(1-|i|/(R+1))` × depth weight (lines 50-127).
- **`model_hair.fx` (current 4,647 B):** `#define BRDF_HAIR` unconditional (line 33); includes `functions_pbr.fxh` and `model_common.fxh`; only `ModelTransparent` has a pass (lines 137-154, `RTT_DEFAULT`, `psHairTransparent` → `psPbrDefaultForward(..., SHADER_COMPLEXITY_TRANSPARENT, ...)`, state `sbModelHair` or `sbModelHairAlpha` with alpha blend and stencil clearing `SKIN_BLUR_STENCIL_REF`, lines 78-117); all other techniques empty. `functions_pbr.fxh:545-573` under `BRDF_HAIR` builds tangent frame from per-pixel normal and sets `brdfInput.Hair.SpecAnisotropy = MATERIAL_CONSTANT(ModelHair, cSpecAnisotropy)` (or 0 without `NORMAL_ENABLED`); `functions_pbr_lighting.fxh:272+` is the two anisotropic specular lobes path using the `ModelHair` constants. Shipped group c3 `205347d3879b1f74`, 160 `.fxo` variants.
- **`cloth.fx` (current 39,220 B):** techniques `ClothDeferred` (1105), `ClothForward` (1121), `ClothForwardPreZ` (1137), `ClothTransparent` (1154), `ClothReflection` (1168), `ClothShadow` (1183), `ClothLine` (1198); defines `BRDF_SHADOW` (17), `DISABLE_SSAO_SAMPLING` (20); `GetDamage` (177) darkens/holes from `clothConstant`; `LOGO_ATLAS_ENABLED` paths (251, 352, 380, 487, 662); `LOGO_ATLAS`/rim sheen `cRimColor,cRimIntensity` (543-556 per `rendering-and-materials.md`); options/defines from `cloth.fxm` and `constants_cloth.fxh`. Shipped group c3 `a9d555fc774837e9`, 260 `.fxo` variants.
- **Material manager boundary (`CMaterialManager`, device factory case 5 at `0x14235a73a`, alloc 8048 = `0x1f70`, ctor `0x14258aef0`):** sets global `q[0x14746f5d8]=arg1` at `0x14258b299`, vtables `0x145570808` / `+0x20 0x145570910` / `+0x240 0x1455707d0`; `+0x1c0=0` at `0x14258b181`. Readable methods: `CollectFromAllEffectFiles 0x14258d950` scans `data/shaders/fx/` / `*.fx` through `[0x14746f5e8]+0x78`; `CollectMaterialComponents 0x14258c9f0`; `GetMaterialThreadSafe 0x14258f630` normalises the requested path via thunk `0x1425dea00`→`0x14af21410` (**UNKNOWN**), hashes it with FNV-1a64 and caches material structures by hash (`+0xf8/+0x108` map), releases/creates material objects; `ParseMaterialBlueprint 0x14258bd00` reads the `.fxm` files; `CMaterialManagerFS::CreateBindlessMaterialTables 0x14238dcb0` and `BuildMaterialStructures 0x14238e780` read backend shader manager `[0x14746f2a0]` (e.g. `0x14238f504`) and allocate GPU material data via `0x14a5dfd20` (**UNKNOWN**). **No direct call from the material manager to `CShaderManager::LoadEffectFile` was found below `0x1478ed000`** (the 64 caller functions / 88 call sites of `0x1425deb40` contain none in the material range `0x14258...` except unrelated misc manager `0x142591200`); material-manager vtable targets at `0x14a64da30`, `0x14a650780`, `0x14a653d80`, `0x14a656c40` and calls `0x14ae639a0`, `0x14ae64a60`, `0x14afc6da0` are ≥ `0x1478ed000` → **UNKNOWN**. Hence the exact local-define assembly per material (which turns a material's settings into the variant key c4) is **UNKNOWN** here; the shipped variant groups for skin (120), hair (160), cloth (260), skin_blur (20) and the blueprint/default values above are proven.

### 12.7 Viewer status (what stands in today)

- **WRONG since, 2026-12-28 (read in our code):** the point about hair and skin. Both are drawn now: the two shines along the hair (`hair_shine` in `scene.frag`,
  numbers by `rust/files/src/material.rs` `Hair`) and the blurred soft light of skin (`rust/render/src/skin.rs`, `rust/files/src/skin_117.rs`).
- `rust/files/src/shaders.rs` reads the installed exe's ShaderID→effect tables (MODEL/DECAL/CLOTH with checked instruction bytes) and parses `.fx/.fxh` for switches/traits (e.g. `model_skin.fx` sheen comes last, `material.rs:37`; `shaders.rs:962` list of effects that are not always-mixed includes `cloth model_hair ... model_skin`); `rust/files/src/material.rs` sets the effect path, cloth `cRimColor/cRimIntensity`, cloth damage/tears, sheen etc.
- Rendering uses one hand-written GLSL (`rust/render/shaders/scene.frag`) with four kinds only (`rust/render/src/scene.rs`: `Model, Water, Glass, Decal`; `u_kind` 0..3). It has no `model_hair` `BRDF_HAIR` two-lobe anisotropic specular, no `model_skin`/`skin_blur` two-stage skin (RTT_SKIN Diffuse+Params, SkinBlurX/Y separable blur, `cSkinBlurTex` sampling, `cTranslucency`/`cTranslucencyColor`), and cloth only has its special rim sheen, damage darkening/holes and ripple (no separate compiled-effect path). That is the open line: the game's compiled skin/hair/cloth effects are replaced by the viewer's own PBR, so faces have no soft skin look.

### 12.8 UNKNOWN / NOT FOUND

- **UNKNOWN (all ≥ `0x1478ed000`):** `0x14a5fe9c0` (backend `+0x310` member), `0x14af05b70`, `0x14a658fb0`, `0x14af07bd0`, `0x14a65c730` (backend `+0xa8` override), `0x14af21410` (path normalise), `0x14af27f00` (precompiled lookup), `0x14af1aa00` (file-name formatter), `0x14ac2d300` (hash map hash), `0x14b0481d0`, `0x14aa11df0`, `0x14aa114f0`, `0x14a1b5fa0`, `0x14aab9d50`, `0x14a606570`, `0x14a662cd0/0x14a666a70/0x14a668380/0x14a66c680/0x14a677020/0x14a67a390`, `0x14a64da30`, `0x14a650780`, `0x14a653d80`, `0x14a656c40`, `0x14ae639a0`, `0x14ae64a60`, `0x14afc6da0`, `0x14a5dfd20`, `0x14afd0580`, `0x1481d7650` (called from `0x1424980c0`, also reached via `0x142470a30`) and other targets listed above. Exact internals of these are not decoded here.
- **c1 setter** (writer of nonzero `CMaterialManager+0x1c0`) not found below `0x1478ed000`; runtime value UNKNOWN; shipped constant `0fa819bac1ecb3c2`.
- **c2 hash algorithm** (how `CShaderIncludes+0x50` is accumulated over `.fxh`/`.fx` files) not traced below `0x1478ed000`; shipped constant `e2581e12708572d9`.
- **Material→`LoadEffectFile` call site and per-material local define list** (how a CFG material's settings become the exact define vector passed as `arg4`) UNKNOWN (protected/forbidden targets above). Blueprint defaults and shipped variant groups are known; the exact rule tying CFG material fields to a specific c4 `.fxo` is not decoded.
- **Base/backend field purposes:** `+0x048`, `+0x050`, `+0x058`, `+0x060` map +0x48?, `+0x1d0`, `+0x2b8/+0x2d8` strings (`anno8main`, `localhost`), `+0x2f8..+0x309` beyond the flags cited, backend `+0x310..+0x5ef`, `+0x5f0` initialiser, `+0x610..+0x648`, `+0x650..+0x98f`, `+0x990..+0xa18`.
- **pso_cache** disk file save/load format and path job not traced here (only the `+0x90` trigger `0x14239101f` via `0x140420f40` is visible; `pso_cache` textures/reads in older notes are leads).
- The `ShowPrecompiledShaderErrorMessage` context struct (`arg4`) layout beyond the string fields read at `0x1425e221c..0x1425e239b` is UNKNOWN.
- **CShaderManagerFS: NOT PRESENT** (searched exe texts, names tables, RTTI strings).

## 13. MT_DECAL / terrain: terrain-baked decals (ShaderID 2, decal_terrain.fx), installed exe + shipped data (job 94, 2026-12-27)

All addresses are the installed `Anno117.exe` below `0x1478ed000`; targets at or above that threshold are listed in 13.9 as **UNKNOWN** and were not inspected. Everything is **PROVEN** unless marked INFERRED/UNKNOWN. Shipped files are from the current `Anno 117 - Pax Romana\maindata` (`decal_terrain.fx` 6,639 B, `terrain_baking.fx` 74,643 B, `terrain.fxh` 107,814 B).

### 13.1 What it is and which class bakes it

- **`decal_terrain.fx` is not a live decal shader.** Its own header says "THIS SHADER IS USED ONLY FOR VISUALIZATION IN BobNet!" (`decal_terrain.fx:45,93,177`; only techniques `TerrainDecalDeferredPreZ`/`TerrainDecalDeferred` at :175-205; all other `TerrainDecal*` techniques are empty :207-229). `CDecalManager` itself requests only `"data/shaders/fx/decal_pbr.fx"` into `+0x1d0` (`0x142569971` → `GetMaterialThreadSafe 0x14258f630`); the DECAL ShaderID table record 2 still points to `data/shaders/fx/decal_terrain.fx` (`0x146bf6418`, §12.6).
- **Baker class:** **`rd3d::CTerrainTextureBaker`** (names `0x1455830c0` `BakeCoarseAlbedoTexture` = `0x1423f3ae0`, `0x1455834d8` `CreateResources` = `0x1423f8470`, `0x145583690` `GenerateGranularityTexture` = `0x1423f6f30`).
  - Allocated `new(752)` (`0x2f0` bytes) inside **`CTerrainManager`** (`[0x1472e7248]`, stored `48 89 35 EA E1 CE 04` at `0x1425f9057` in ctor `0x1425f8930`), vtable **`0x1455868c8`** (data: slot0 `0x1423f30d0`, +8 `0x1423f4d50`, +0x10 `0x1423f4da0`, +0x18 `0x140394bf0`).
  - Created by the MT_TERRAIN vtable `0x145595300` slot +0x18 = **`0x1425f9630`**: `r11 = alloc(752)` at `0x1425f9925`, vtable written `0x1425f9938`, stored `q[manager+0x170] = r11` at `0x1425f9a29`; loads `data/shaders/fx/terrain_baking.fx` into `baker+8` via **`0x1423f38d0`** (`0x1423f3991` path string `0x145582f60` → `LoadEffectFile 0x1425deb40`), then calls **`CreateResources 0x1423f8470(baker)`** at `0x1425f9a3b`.
  - Slot +0x10 **`0x1423f4da0`** resolves the terrain_baking effect's cbuffers/textures by name from the effect (see 13.5).
- **Old-address map (re-found in installed build):** the notes' cfg reader `0x1423f6d70` is now **`0x1423f7ec0`** (`0x1423f6d70` lies inside `0x1423f6d30`, a terrain texture-bind/draw helper); old "collect" `0x1423f6450` is now **`0x1423f75a0`** (grid query into map) + **`0x1423f7800`** (sort + list build); old "draw" `0x1423f68d0` is now **`0x1423f7a20`** (`0x1423f6830` is the `GENERATE_NORMAL_MAP` compute dispatch). `terrain_baking.fx` is loaded at `0x1423f3991` in `0x1423f38d0` (old `0x1423f3985`/`0x1423f2835`).

### 13.2 The DECAL terrain material reader `0x1423f7ec0` (1441 B; called from `0x1423f77af` in `0x1423f75a0`)

Signature `0x1423f7ec0(baker, node+0x40, material*)` (entry pointer `p = node+0x28`, so `arg2 = p+0x18`). Helper **`0x142618150(component, &name)`** searches the material component's parameter records (stride `0x30`, value bytes `+8`, type dword `+0x20` at the matched record) by constant-name string; `arg3+0x78` is the effect-path string, `arg3+8` the component.

| Shipped material field | Reader site / bytes | Type accepted | Stored in decal entry (relative to `p`, pointer passed to `0x1423f7a20`) | Default if record/type absent |
|---|---|---|---|---|
| effect basename == `L"decal_terrain.fx"` (`0x145583730`, 16 wchar) | compare loop `0x1423f7f04..0x1423f7f2e`; hit `80 4B 40 01` (`or byte [rbx+40h],1`) at `0x1423f7f38`; miss `80 63 40 FE` (`and byte [rbx+40h],0FEh`) at `0x1423f8455` | string `arg3+0x78` | `p+0x58` bit 0 ("is decal_terrain") | 0 (other effects skipped) |
| `GLOSS_TEX_ENABLED` (`0x145583758`) | lookup `0x1423f7faa`; if type==0 and value byte !=0: `41 80 CF 02` (`or r15b,2`) at `0x1423f8001`, `44 88 7B 3C` at `0x1423f8005` | bool (type 0, byte `+8`) | flags byte `p+0x54` bit 1 (`0x02`) | off |
| `HEIGHT_MAP_ENABLED` (`0x145583770`) | lookup `0x1423f8025`; if type==0 and value byte !=0: `C6 43 3C 01` at `0x1423f8084`, `r15b=1` | bool (type 0) | flags byte `p+0x54` bit 0 (`0x01`) | off |
| `cDiffuseColor` (`0x145583798`) | lookup `0x1423f80b8`; type 8, floats `+8/+c/+10`; stores `0x1423f811a` (`[rbx+20h]`), `0x1423f811f` (`[rbx+28h]`) | color (8, 12 B) | `p+0x38..0x43` (3 floats) | `(1,1,1)` (`0x146323cb0`) |
| `cDiffuseOpacity` (`0x145583788`) | lookup `0x1423f8148`; type 4; store `0x1423f8190` (`[rbx+2Ch]`) | float (4) | `p+0x44` | **0** (xmm6 zero `0x1423f8128`; `.fxm` default is 1.0 but reader fallback is 0) |
| `cGlossinessFactor` (`0x1455837c0`) | lookup `0x1423f81b5`; type 4; store `0x1423f81fd` (`[rbx+30h]`) | float (4) | `p+0x48` | 0 |
| `cDisplacementFloor` (`0x1455837a8`) | lookup `0x1423f8222`; type 4; store `0x1423f826a` (`[rbx+34h]`) | float (4) | `p+0x4c` | 0 (`.fxm` default -0.2; all 146 CFGs set it) |
| `cDisplacementCeil` (`0x1455837e8`) | lookup `0x1423f828f`; type 4; store `0x1423f82d1` (`[rbx+38h]`) | float (4) | `p+0x50` | 0 (`.fxm` default 0.2; all 146 CFGs set it) |
| `cModelDiffTex` (`0x14556a450`) | lookup `0x1423f82ff`; type 10 or 11..13 (`cmp type,10; je; sub 0xb; cmp 2`); `48 89 43 08` at `0x1423f834f` | texture (10..13), qword at `+8` | `p+0x20` | null |
| `cGlossTex` (`0x1455837d8`) | lookup `0x1423f8373`; type 10..13; `48 89 43 10` at `0x1423f83c3` | texture | `p+0x28` | null |
| `cHeightMap` (`0x145583468`) | lookup `0x1423f83e7`; type 10..13; `4C 89 7B 18` at `0x1423f8444` | texture | `p+0x30` | null |

- Flags byte is initialised to 0 (`88 53 3C` at `0x1423f7f58`, `dl=0` left by the 16-word compare loop); HEIGHT is tested before GLOSS (`jne 0x1423f800e` at `0x1423f7f6d`, then back to `0x1423f7f7d`), so both on gives `0x03`. `TDB_BAKE_ICE_SNOW 0x4` is declared in `terrain_baking.fx:26` but never set by this reader (no writer found; UNKNOWN if anywhere else).
- Other entry fields: `p+0x18` = material pointer (`4C 89 02` at `0x1423f7ecb` writes `arg3` to `node+0x40`); `p+0x00..+0x10` = vector of draw-item pointers (begin/end/cap), filled at 13.4.

### 13.3 Shipped data (146 ShaderID 2 DECAL materials)

Earlier counts (confirmed by `anno_research both about` on the installed 117 files): **146 materials** in **146 `.cfg`** have ShaderID 2 in `<Decals>`; all 146 set `cDiffuseOpacity`, `cDisplacementFloor`, `cDisplacementCeil`, `GLOSS_TEX_ENABLED` and carry the `TerrainDecal` block (each tag has 146 uses in 146 files).

- `cDiffuseOpacity`: **0 in 73**, 1 in 43, 0.012195 in 6, 0.6 in 6, 0.80337083 in 4, 0.3 in 3, 0.8 in 3, 0.505837 in 2, +6 others (so 73 are colour-less: opacity 0 → only height/gloss can be baked).
- `cDisplacementFloor`: 0 in 77, -0.2 in 22, 0.011130539 in 11, -0.1 in 8, -0.227488 in 8, 0.13986 in 8, -0.113744 in 6, -0.264591 in 2, +3 others.
- `cDisplacementCeil`: 0 in 54, 0.2 in 22, 0.08 in 20, 0.1 in 8, 0.20979 in 8, 0.05 in 6, 0.103896104 in 6, -0.085308 in 4, +8 others.
- `GLOSS_TEX_ENABLED`: 0 in 136, **1 in 10** (the 3 cliffcave decals with `cliffcave_decal_01_*_spec.psd`, river_weeds gloss, 3 sulfur spec maps and 3 more; `cGlossTex` global text counts: `default_diffuse.png` 107, etc.).
- `HEIGHT_MAP_ENABLED` count among the 146 was **not** counted separately (tag also appears in 15,281 other cfg files); examples below show both 1 and 0.

Examples (all `<Common [TerrainDecal]>`, ShaderID 2):
- `data/cdlc03/graphics/roman/buildings/ornaments/mountain_statue_01/medusa_albion_01.cfg`: `Type` (decal) `Terrain`; `HEIGHT_MAP_ENABLED 1`, `cHeightMap .../granite_blocks/maps/mountain_celtic_granite_blocks_ground_decal_height.tga`, floor 0, ceil 0, color (1,1,1), opacity 0, factor 1, GLOSS 0, `cGlossTex default_diffuse.png`.
- `data/base/graphics/celtic/buildings/production/mountain/base_stations/base_station_neutral_01.cfg`: `Type Terrain`; `HEIGHT_MAP_ENABLED 0`, cHeightMap present, floor -0.2, ceil 0.2, color (1.3,1.3,1.3), opacity 0, factor 1, GLOSS 0.
- `data/base/graphics/library/environment/props/decals/cliffcave/cliffcave_decal_01_b.cfg`: `Type Terrain-Baked`; `HEIGHT_MAP_ENABLED 1`, cHeightMap, floor 0, **ceil -1**, opacity 0.8, factor 1, **GLOSS 1**, cGlossTex `cliffcave_decal_01_b_spec.psd`.
- `data/base/graphics/library/environment/props/decals/cracks/crack_decal_01.cfg`: `Type Terrain-Baked`; `HEIGHT_MAP_ENABLED 1`, cHeightMap `library/effects/default_height.png`, floor -0.2, ceil 0.2, opacity 0.6, factor 0.2, GLOSS 0.

### 13.4 Collection, sort and decal draw into the bake targets

1. **Which decals:** `0x1423f75a0(baker, 1)` and `(baker, 0)` (called `0x1423f5fb6/5fc0` in `0x1423f5a30`) query the session object grid `[[0x1472e7260]+0x20]`, slot `u8(arg2)*8+0x48` via **`0x14a5c08d0` (protected, UNKNOWN)**, then walk the result (`q[obj+0x28]` → context; checks `b[context+8] == 2` at `0x1423f76a0` — DECAL `Type` index 2 = `Terrain-Baked` per table `0x1455916f8`, RENDER-CORE §11.2/11.3), take material `q[obj+0x30]`, insert into map `baker+0x298` keyed by an index, allocate `0x88`-byte node at `0x1423f7749`, call reader `0x1423f7ec0`. Purpose of the two grid slots (`arg2` 1 and 0) is **UNKNOWN** (INFERRED: OnStreets before/after order).
2. **Only `decal_terrain.fx` is pushed:** after the reader, `f6 41 58 01` (`test byte [rcx+58h],1`) at `0x1423f77bd`; if set, `0x1423f77c7` calls `0x1403f38e0(entry, &item)` (vector push) appending the draw item to `entry+0x00..+0x10`. So non-`decal_terrain` materials stay out of the draw list.
3. **Sort/list:** `0x1423f7800(baker)` walks map `+0x298`; for each entry sorts its item vector with **`0x14243c530`** (comparator reads float `item+0x54`: `vmovss xmm0,[rax+54h]; vcomiss xmm0,[rbx+54h]` at `0x14243c62d/632`; meaning of `item+0x54` **UNKNOWN**) and appends the entry pointer to vector `baker+0x2a8`. No decal_terrain-specific order besides this sort was found.
4. **Pass `BAKE_DECALS`** (`0x1423f5a30`, `0x1423f6039` scope string `0x145583718`): if list `+0x2a8` is non-empty and effect `baker+8` ready, `0x1424e9790(q[baker+8], 9)` at `0x1423f6068` selects technique index **9 = `TerrainBakeDecal`** of `terrain_baking.fx` (0-based order: 0..8 splat/grit, 9 BakeDecal, 10 NormalFromHeight, 11 GranularityFromHeight, 12 GenerateMip, 13..17 Compress*, 18 CoarseAlbedo); loop per slice calls `0x1424e9870` and for each entry **`0x1423f7a20(baker, entry)`** (`0x1423f60cb`). End `0x1424e9950` / `0x1424e9830`.
5. **`0x1423f7a20` (per material)** — guard `test byte [rdx+58h],1; je skip` (`f6 42 58 01` at `0x1423f7a2d`) → only `decal_terrain.fx`. It fills the 108-byte **`cbTerrainBakingDecal`** staging at `baker+0x178..0x1e3`:
   - `baker+0x178..0x1b7` = 16-float world matrix `cTrnDecalWorldMtx`, copied per draw item from `itemobj+0x30` → node `+0x64..+0xa3` (node `+0x60` = uniform scale, used below);
   - `baker+0x1b8` = `movzx eax, byte [rdx+54h]` (`0x1423f7a57`), `89 81 B8 01 00 00` (`0x1423f7a5b`) → `cTrnDecalMaterialFlags` (HEIGHT 1, GLOSS 2);
   - `baker+0x1bc,+0x1c0,+0x1c4` = `cTrnDecalDiffuseColor` (`vmovsd` at `0x1423f7a66`, dword at `0x1423f7a79`);
   - `baker+0x1c8,+0x1cc` = `cTrnDecalNodePosIS` from `baker+0x2c0` (`vmovsd` `0x1423f7a9d`, computed in `0x1423f3150` from tile/node bounds);
   - `baker+0x1d0` = `cTrnDecalNodeSizeIS` from `baker+0x2e8` (`0x1423f7a97`);
   - `baker+0x1d4` = `cTrnDecalDiffuseOpacity` (`0x1423f7a82`); `+0x1d8` = `cTrnDecalGlossinessFactor` (`0x1423f7a8b`);
   - `baker+0x1dc` = `cTrnDecalDisplFloor` = `p+0x4c * node+0x60` (`vmovss [rbx+1DCh],xmm1` `c5 fa 11 8b dc 01 00 00` at `0x1423f7bbb`); `+0x1e0` = `cTrnDecalDisplCeil` = `p+0x50 * node+0x60` (`0x1423f7bce`) — the decal's displacement bounds are multiplied by the placed decal scale.
   - Per item: `41 b8 6c 00 00 00` (`mov r8d,0x6c` = 108 B) at `0x1423f7cfb`, `call [rax+48h]` at `0x1423f7d07` uploads the 108-byte cbuffer (3 calls vt2 bind textures; then item draw and `vt22(4,0,...)`).
   - **Texture binds (name map from `0x1423f4da0`):** `baker+0x20` = `cDiffuseTexture` (`"cDiffuseTexture"` `0x145583148` → +0x20); `baker+0x28` = `cHeightTexture` (`0x145583138` → +0x28); `baker+0x30` = `cSpecTexture` (`0x145583168` → +0x30); `baker+0x90` = `cNormalFromHeightDstTex` (`0x145582d28` → +0x90); `baker+0x68` = `cMipGenHeightTexture`; `+0x70` cMipGenGlossTexture; `+0x78` cMipGenNormalTexture; `+0x98` cGranularityFromHeightDstTex; etc. In `0x1423f7a20`: `0x1423f7aba` binds `p+0x20` (cModelDiffTex) → `baker+0x20` (`cDiffuseTexture`); `0x1423f7ad8` binds `p+0x28` (cGlossTex) → `baker+0x30` (`cSpecTexture`); `0x1423f7af6` binds `p+0x30` (cHeightMap) → `baker+0x28` (`cHeightTexture`).
   - End of `0x1423f7a20`: `test byte [r15+54h],1; cmp qword [r15+30h],0` (`41 f6 47 54 01` `0x1423f7e1c`, `0x1423f7e23`) → `mov [rbx+2ECh],al` (`0x1423f7e30`): sets `baker+0x2ec = 1` iff a drawn decal has `TDB_BAKE_HEIGHT` **and** a non-null `cHeightMap`.
6. **Normal regeneration:** after `BAKE_DECALS`, `if b[baker+0x2ec] != 0` (`je` at `0x1423f6211`) → `0x1423f6216` calls **`0x1423f6830(baker)`**, scope `GENERATE_NORMAL_MAP` (`0x145582e90`): binds `baker+0x28` (`cHeightTexture`) ← `q[q[baker+0x220]+0x10]` and `baker+0x90` (`cNormalFromHeightDstTex`) ← `q[q[baker+0x220]+0x20]` (`0x1423f68ae`, `0x1423f68ce`), `0x1424e9790(q[baker+8], 10)` at `0x1423f692a` = technique **10 `TerrainNormalFromHeight`**, dispatch via `call [rax+0E0h]` at `0x1423f6975` with `r1>>4, r2>>4, 1`. `0x1423f6830` was also called once at `0x1423f5ea3` (after the splat phase) and is called again here only when a height-changing decal ran.
7. **Resources:** `CreateResources 0x1423f8470` makes the four-target bake RTT via `0x1426053f0` (`0x1423f8aa8/8aad`) from descriptors named `TerrainBakingDiff` (`0x145583478`), `TerrainBakingHeight` (`0x1455834c0`), `TerrainBakingGloss` (`0x1455834a8`), `TerrainBakingNormal` (`0x145583508`), stored at `baker+0x220`; a second RTT at `+0x228` (`0x1423f8c16`), `TerrainBakingHeight_Mip%d` names, compress pipelines `TerrainBaking_Compress_%hs` (`0x1455835b8`), and `TerrainBakingGranularity` (`0x1455835f0`, stored `+0x270` at `0x1423f94c0`). After the bake, `0x1423f69d0` (scope `GENERATE_MIP`, runs `0x14246f030(arg2, 1, 0, ...)`) and `0x1423f6f30` (`GenerateGranularityTexture`, technique 11 via `0x1424e9790(q[baker+8], 11)` at `0x1423f713f`, binds `cGranularityFromHeightDstTex` ← `+0x270`) run; `0x1423f73e0` copies/binds the 4 bake results against `CTerrainManager+0xc0..` slots (`vt47`). The final compression/upload into `cBaked*TexArray` slices is only partly read (UNKNOWN details in 13.9).

### 13.5 Shader formulas: how a terrain-baked decal changes colour, gloss, height and ground normals

- **`terrain_baking.fx` `cbTerrainBakingDecal`** (`:74-85`, 108 B) matches 13.4 offsets exactly. `cbTerrainBaking` (`:41-71`) has `cTrnBakedTexelSizeWS` at `+0x9c`: filled in `0x1423f3150` staging `baker+0xb8`; `f[baker+0x154] = f[baker+0x2e8] * 0.001953125` (`c5 fa 11 be 54 01 00 00` at `0x1423f36c6`, constant `0x1463237b0` = 1/512), where `baker+0x2e8` = tile extent `float(node[+0xac] << nodeLevelBits) * f[node+0xb0]` (`0x1423f33b2`).
- **`psBakeDecal`** (`terrain_baking.fx:883-932`, MRT `Color0..2`):
  - `diff = saturate(tex2D(cDiffuseTexture).rgb * cTrnDecalDiffuseColor)`; `alpha = diffuseSample.a`.
  - `if (flags & TDB_BAKE_HEIGHT /*1*/)`: `height = cHeightTexture.r; height = lerp(cTrnDecalDisplFloor, cTrnDecalDisplCeil, height); height = LinearStep(-2.0, +2.0, height); height = height*2-1` (`GROUND_MAT_REF_DISPLACEMENT_MIN/MAX = -/+2.0`, `functions_terrain.fxh:33-34`); else height stays 0.5 → maps to 0 (neutral). **Reads `cHeightTexture.r`**, not a separate displacement texture.
  - `if (flags & TDB_BAKE_GLOSS /*2*/) gloss = saturate(cSpecTexture.r * cGlossinessFactor); else gloss = saturate(cGlossinessFactor)`.
  - `diffAlpha = alpha * cTrnDecalDiffuseOpacity`; `heightAlpha = (flags & TDB_BAKE_HEIGHT) ? alpha : 0`; `glossAlpha = alpha`.
  - Outputs: `Color0 = (diff.rgb, diffAlpha)`, `Color1 = (height.rrr, heightAlpha)` (signed format), `Color2 = (gloss.rgb, glossAlpha)`.
- **Blend state `sbTerrainDecalBaking`** (`:1725-1744`): `CullMode NONE`, `IndependentBlendEnable=TRUE`, `ColorWriteEnable[0..2]=0x7` (RGB only), `[3]=0`; `ZEnable=FALSE`, `ZWriteEnable=FALSE`; RT0..2 use `STANDARD_ALPHA_BLEND_STATES_RT(i)` = `SrcBlend SRC_ALPHA, DstBlend INV_SRC_ALPHA, BlendOp ADD, SrcBlendAlpha INV_DST_ALPHA, DstBlendAlpha ONE` (`defines.fxh:534`). So **height is alpha-blended over the ground height with weight = diffuse texture alpha** (not multiplied by `cDiffuseOpacity`; opacity 0 height stamps still deform the ground, while RT0 colour gets alpha 0). Full ground splats wrote height signed in `Color1` (`psBakeSplat :573-582`: same `linear floor/ceil → LinearStep(-2,2) → *2-1`), bulk path `psBakeSplatsBulk :729-731`.
  - **No depth test/bias in the bake** (`ZEnable/ZWriteEnable FALSE`). Depth bias belongs to the live `decal_pbr` path only; `decal_terrain.fx` has no depth-bias constant.
- **Normal map from baked height — `csGenerateNormalFromHeight`** (`terrain_baking.fx:985-1065`, `[numthreads(16,16,1)]`, 3-tap version `USE_3_TAP_NORMAL_GEN`):
  - `h0 = cHeightTexture[t0].r`, `hx = [t0+(-1,0)].r`, `hz = [t0+(0,-1)].r`; each `h = lerp(-2.0, +2.0, h*0.5+0.5)` (comment: source is SNORM); `dx = (cTrnBakedTexelSizeWS, hx-h0, 0)`, `dz = (0, hz-h0, cTrnBakedTexelSizeWS)`, `n = normalize(cross(dz, dx)).xzy`; `cNormalFromHeightDstTex[xy] = float4(n*0.5+0.5, 1)` (`:1064`, RGBA8 target).
- **How the ground uses them (`terrain.fxh` / `functions_terrain.fxh`):**
  - `cBakedHeightTexArray` / `cBakedNormalTexArray` / `cBakedDiffTexArray` / `cBakedSpecTexArray` / `cBakedGranularityTexArray` (`constants_terrain.fxh:73-77`), selected by `cTrnBakedTexArrayIndex` (`cbTerrainNode`).
  - **Normals:** `terrain.fxh:1317` under `NORMAL_ENABLED`: `normalSampleTS = cBakedNormalTexArray[texCoord]*2-1`; combined at `:1351` (`NORMAL_ENABLED && BUMP_ENABLED`) and transformed to world at `:1378` `normalWS = normalize(MUL(normalTS, tangentMtx))`. (`BUMP_ENABLED` alternatively samples 4 `cBakedHeightTexArray` taps at `:1330-1335`; but `terrain.fxh:109` always `#undef BUMP_ENABLED` — "Height-to-normal map conversion is performed during baking instead".)
  - **Geometry displacement:** `functions_terrain.fxh:800-820` `SampleMaterialDisplacement(...)`: `h = cBakedHeightTexArray[texCoord, cTrnBakedTexArrayIndex, USED_DISPLACEMENT_HEIGHT_MIP(=2)].r; h = lerp(-2.0, 2.0, h); displace = vertexNormalWS * h`. Used under `MATERIAL_DISPLACEMENT_MAPPING_ENABLED` in `terrain.fxh:760-766` (`dsTerrainInternal`? terrain domain shading at `:1007-1020`), shadow VS `:2256-2262`, shadow DS `:2369-2373`. So in 117 decal height shifts ground vertices up to ±2 m along the normal along with its baked normal.
  - **Which defines the exe sets:** in 117's terrain define builder **`0x1425ff770`** (called from `0x1425f9630` at `0x1425fa1c5`): always `TERRAIN_BAKED_TEX_SIZE` (`0x1425ff822`, `0x1455a10d0`; value via `0x142683610`); `BUMP_ENABLED` (`0x1455a1010`) only if setting `[[0x1472e71b0]+0x1e5] & 0x40` and device feature (`0x1425ff875..887`); `NORMAL_ENABLED` (`0x145583f18`) if terrain manager byte `+0x35e` (`0x1425ff893..8a5`); `MATERIAL_DISPLACEMENT_MAPPING_ENABLED` (`0x1455a11b8`) if manager byte `+0x365` and setting `+0x1e6 & 8` (`0x1425ff96e..974` → helper `0x142683ac0`, also called by `0x1425ff770`; the name string is added unconditionally by the helper `0x1426afa70`).
- **`cDeformation` / `cDisplacementTex` / decal normal texture: NOT PRESENT** in Anno 117's `data/shaders/` sources, `ANNO117-NAMES-WORDS.md`, or exe texts (`anno_research 117 text` 0 found; `both about cDeformation`: no text/code in 117). The only height source of a terrain-baked decal is the material's `cHeightMap` (`cHeightTexture` in the bake), the only normal is the generated `TerrainBakingNormal`/`cBakedNormalTexArray`, and no decal mask texture is uploaded to the terrain shader.

### 13.6 Viewer today (read-only audit, no code changed)

- **Rust:** `rust/render/src/looks.rs:61` maps `decal_terrain.fx` to `Kind::Decal` (rendered with `u_kind=3` in `scene.frag`); `rust/files/src/parts.rs:45-48` builds a flat square (−1..1 x/z, same UV orientation as `vsDecal` in `decal_terrain.fx`). `rust/render/src/looks.rs:82` uses `cDiffuseColor` clamped per channel to ≤1 (`_ if effect == "decal_terrain.fx" => own.color.map(|part| part.min(1.0))`) and factor alpha = `own.opacity` (`cDiffuseOpacity`), blended (`mode 2`). `looks.rs:336` + `files/src/surface_rules.rs:26-60` clamp `decal_terrain.fx` textures to edge (`paving_ends`, derived from the bake's `cDiffuseTexture` text). The decal is drawn as a live pulled quad (`renderer.rs:43` `DECAL_PULL`, polygon offset; `scene.frag:1568` `u_kind==3 ? v_opacity : 1`).
- **Missing in Rust:** nothing reads `cDisplacementFloor`, `cDisplacementCeil`, `cGlossinessFactor`, `GLOSS_TEX_ENABLED` or `cGlossTex` for ShaderID 2 (grep across `rust/`). `rust/files/src/layers.rs:255` reads `HEIGHT_MAP_ENABLED` + `cHeightMap`, but `needs_height()` (`:64-71`) is true only for `PARALLAX_MAPPING_ENABLED`/second texture/alpha fade/decal_pbr edge; shipped terrain decals have none of those, so the height map is not even loaded and never deforms ground height/normal/gloss. Colour formula detail: game does `saturate(tex.rgb * cDiffuseColor)` (colour may exceed 1, e.g. 1.3 in base_station), viewer clamps colour before multiplying. No terrain node system / ground bake exists, so the ±2 m height and generated normal cannot appear; this is the open gap of job 94.
- **Python:** `app/glb_materials.py:910-924` handles `decal_terrain.fx` as a BLEND decal with `baseColorFactor = [clamp(linear(min(1,c))), opacity]` and comment naming `terrain_baking.fx:881-925`; `app/cfg_text.py` stores `height_map_enabled`/`height_map` generically but no displacement/gloss/no bake for decals; `app/ambient_occlusion_117.py:80-90` treats decals as blending into normals via gbuffer effects. Python also draws them as planes, no terrain bake.
- **Typed values:** `decal_terrain.fx` already listed in `docs/shared/engine/hand-written-values.md` (`looks.rs`, `app/src/model.rs` `PAVING`); this job adds no typed viewer value.

### 13.6b What of it one can see in the viewer (Claude, renderer helper, 2026-12-27: all 146 `.cfg` counted, shader sources read, no picture made)

- **Drawn today:** all 146 as flat ground pictures, colour x `cDiffuseColor` with `cDiffuseOpacity`. 73 have opacity 0, 6 more 0.012 (work areas and base stations of mines and others): they show nothing, and the game too gives the ground no colour there, only gloss and, in 54 of the 73, height.
- **Where they are:** 67 have a colour that one can see. 65 of those are single decorations of the islands (cracks, sulfur, paths, ivy, dunes, sea floor) that no other `.cfg` names. One building carries one itself: `celtic_mountain_silver_ore.cfg` of roman_celtic (in `data` and `shared`). The armour workshops have none: their ground pictures are ShaderID 1 (`decal_pbr.fx`).
- **`HEIGHT_MAP_ENABLED` is 1 in 125 of 146.** With colour, a real height picture and two different bounds: 59, all of them decorations. The silver mine has it 0, so the game bakes no relief there. **Not built:** the ground of the viewer is no landscape, and no building would look different.
- **Correction to 13.6:** `cGlossinessFactor` is read (`surface.rs`, `has_gloss_factor`). **But a fault is there:** `psBakeDecal` begins with gloss 1.0 (`terrain_baking.fx:887`) and multiplies it by the factor (`:922`; `decal_terrain.fx:103`, `:110`). `shaders.rs` `is_glossy_bare` accepts no `*` and says no, so the shader begins with 0 and the picture is dull. It concerns the 136 without a gloss picture; 57 of them (`crack_decal_01`: 0.2; silver mine: 1) have a colour and a factor above 0. Given to the archives helper, who builds the gloss picture of the other 10. **Mended 2026-12-27, waits for the hand-in** (`is_glossy_bare`: a source that begins with `float gloss = 1.0` and multiplies by the factor counts too). Seen in 4K, before and after: the silver mine's ground changes most (at most 41 of 255), the weeds 33, `crack_decal_01` hardly (11; its factor is 0.2). Anno 1800 has the same lines in its own `decal_terrain.fx:229, 245`, but all 67 of its materials bring a normal picture with gloss, so nothing changes there.
- Colour: the game clamps `texture x cDiffuseColor`, ours clamps the colour first. Of those with a colour only the sea floor pictures are above 1 (1.013): at most 1.3 % brighter in the game.

### 13.6c Glow and the light of the base colour (2026-12-27; shipped sources and exe; the compiled `.fxo` were not read)

- **At most 1 (PROVEN).** `gbuffer.fxh:184` writes `Glow` into the alpha of `Dst2`. `RT_GBUFFER_2_GLOSS` is made in `0x1425bc200` with the engine's format 5 (`0x1425bc370`). The table
  `0x14558dee0` (a u32 for each format) turns 5 into 28 = `R8G8B8A8_UNORM`, 7 into 29 (its sRGB form, `RT_GBUFFER_1_ALBEDO`), 33 into 24 = `R10G10B10A2_UNORM` (`RT_GBUFFER_0_NORMALS`);
  its reader `0x142426f70` hands the entry to `GetDisplayModeList` (`0x14242718e`).
- **The glow does not lower the base colour.** Albedo and Glow go side by side into the light (`deferred_shading.fx:201-202`, `functions_lighting_base.fxh:220` and `:308`). `Albedo *= 1.0 -
  saturate(glowCol.a)` stands only in remarks (`pathtrace.fx:3219`, `functions_raytrace_model.fxh:896`); searched by text in all shipped `.fx` and `.fxh`, twice (materials and renderer helper).
  The remark in `functions_lighting_base.fxh:306` ("reduced accordingly upfront") is not followed by any code there. Anno 1800 does lower it (`functions_lighting_base.fxh:178` of 1800).
- Viewer: `scene.frag` lowered it for both games; for 117 taken out. It concerns up to 891 materials with `GLOW_ENABLED` in 766 `.cfg`.

### 13.7 Residual UNKNOWNs (job 94)

- **Protected (>= `0x1478ed000`), not inspected:** `0x14a5c08d0` (session grid query for placed decals in `0x1423f75a0`), `0x14a90d400` (tree walk branch in `0x1423f7800`), `0x14a8eb890` (effect resource binding in `0x1423f6830`/`0x1423f69d0`), `0x14a8775c0` (texture descriptor copy in CreateResources), `0x14af8edb0` (RTT creation helper in CreateResources), `0x14a832f60` (in `0x142600ee0`), `0x14a86b090`, `0x14a87f6d0`, `0x14af57650` (caller of `0x1423f3ae0`/`0x1423f8470`/`0x1423f38d0`), `0x14af680a0` (job release in `0x1423f72c0`), `0x14a9f61d0`, `0x14a5fe9c0` etc. Also `([0x1472e7248]+0x1a8)` protected update lane.
- **Not traced below threshold:** how each `TerrainBaking*` RTT target is copied/compressed into the `cBaked*TexArray` slices (`0x1423f73e0` calls context slots 11/12 and `vt47`; final copy/compress scheduling UNKNOWN), exact DXGI format enums in `0x1423f8470` (`s_334..`, shader comments call `Color1` signed/SNORM and `cNormalFromHeightDstTex` rgba8), why two grid slots `+0x48/+0x50` are queried (`arg2` 1 and 0), what `item+0x54` means in the sort, how `baker+0x298` key index is assigned beyond the plain code read, and whether `CDecalManager` also submits live render objects for the 146 ShaderID 2 decals (its only material is `decal_pbr.fx`; config placement 0x14a4d3050 is protected).
- **Count not computed:** number of the 146 materials with `HEIGHT_MAP_ENABLED=1` (global census includes all model materials); `.cfg` value distributions above are complete for the 146 per `anno_research both about`. `TDB_BAKE_ICE_SNOW` (4) has no writer in the reader read here.
- **Not cross-checked:** Anno 1800 terrain baking was not touched (separate game/exe; no rule reused).

## Job 113 (Anno 117, 2026-12-28, installed exe raw `short`/`code`/`bytes`/`about` + shipped `misc.fx`): the build grid pass (BuildGrid/BuildGridInactive) and GridHighlight — PROVEN unless marked

confirmed 2026-12-28 by `checks`, read again in today's exe: the two float4 of a grid (0x14261c12c to 0x14261c175), gamma 2.2
(0x1426202c6 to 0x142620354, 0x14262050c to 0x142620532), both thicknesses / 1080 and `cIsDiagonal` (0x14262055d to 0x142620583), 2864
bytes (0x142620673), side * side * 4 points (0x142620778), the colours of the styles from asset 140577 (0x1434f31e3, 0x1434f3334,
0x1434f33a1), the darkening 0.4 (0x14ae666be) while a grid is there and else 1 (0x1425bb0a3 to 0x1425bb0dc); in the shipped `misc.fx`
of Anno 117: `vsBuildGrid` with its neighbours, which edges are drawn, `psBuildGrid`, the state block `sbBuildGrid`. A border stands here
also between two tiles of different style, in Anno 1800 only at the edge of the circle. The thickness counts in clip space here too:
what 3.0 and 1.0 mean in pixels stands at job 112, but for Anno 117 no default of the record is known. NOT read again: when the grid
is sent (0x1434f70d0), the picture of each style (0x1422f0230), the format of the tile texture, and all of GridHighlight. — **Updated 2026-12-29 (job 117 cut-down): when the grid is sent (gates, commands 350/352/353/354/355/356, grid A `+0x448` diagonal `v21` vs grid B `+0x44c` straight white), GridHighlight (writer `0x1422f0a20` from case 359, list `misc+0xf0`, life/draw pass 4 `0x14261e710`), 0x1431524d0=`b[obj+0x898]|b[obj+0x899]`, `+0x410` terrain-miss counter ≤10000, and that nobody in readable x86 gives styles 4..11 to BuildGrid tiles (`0x1434f5c20` returns only {0,1,2,3,13,14}; grid B only 13/14) are now PROVEN in the Job 117 section below; sender of command 359 stays UNKNOWN.**

**Lead checked (2026-12-28).** Plan *Known* "account setting BuildGrid (asset 21334) read at 0x143abc180" → **WRONG, 2026-12-28**: in Anno 117 `0x143abc180` (4850 B; called at `0x143ace419` inside the startup VM/Lua registration `0x143acd230`) is a VM binding/registration function; there is no `[r15+0x3e]` store and the renderer never reads the setting. It binds the name `BuildGrid` (string 0x1455838f8) to script/VM index 14 (`mov ecx,0Eh; mov [rbp+38h],cx; lea r8,[rbp+38h]; lea rdx,[0x1455838f8 "BuildGrid"]; call 0x143ae8a90` at `0x143abca15..`); same class: `BuildGridDisplay` 0x1439eb4a0, `BuildGridEnabled` 0x144430420, `DefaultBuildGridEnabled` 0x144402140. Shipped: `assets.xml` line 1483421 asset 21334 "AccountSettings" > Settings > `BuildGrid` (template AccountSettingInt); `datasets.xml` line 23888. Whether game scripts suppress grid render objects when the setting is off is script-side → **UNKNOWN** (no C++ literal read; only `0x143abc180` takes the string). **Job 104 lead "straight and slanted grid"** confirmed in this pass: grid record byte `+0x18` = `cIsDiagonal` (cb +0xB20) selects the drawn border edges (`misc.fx:840`: `!cIsDiagonal` draws edge i=1, `cIsDiagonal` draws i=0 and i=2); which of the build-mode object's two grids (+0x448/+0x44c) is straight or slanted is still **UNKNOWN**. **Viewer use: not used today** (no reference to `misc.fx`, `BuildGrid`, `cbMiscBuildGrids`, `GridHighlight` in `rust/`).

### (a) Entry, passes, when it runs, place among passes

- **Manager.** `MT_MISC` (manager id 34 of the 49-entry manager array at `engine+0x90`, engine global `0x14746f0c8`): global pointer **`0x1472e72c0`**, class vtable **`0x1455984e8`** (29 slots), factory `0x142590e70` → ctor `0x14ae665a0` (sets `q[0x1472e72c0]` at `0x14ae6677e`). Init slot +0x18 = `0x142591200` (4732 B; creates effects/buffers); per-frame update slot +0x60 (index 12) = `0x142592640`; slot 27 (+0xd8) = `0x142593620` (creates the 7520-byte per-pass shader-binding object, vtable `0x145595a38`). *What it does:* owns the misc effects (`misc_fx` at +0xe8, `misc_arrow.fx` at +0xc0), `BuildGridVB` (+0x1b8), `BuildGridStagingTex` (+0x1c0), `ScreenDarkeningFactor` float (+0x1b0, default 0.4f at `0x14ae666be`, bytes `c7 81 b0 01 00 00 cd cc cc 3e`), lists `+0x200` styles, `+0x218` active grids, `+0x230` inactive grids, `+0xf0` GridHighlight records. *Viewer:* not used. *Finds again:* string `"MT_MISC"` 0x145567458 / label table 0x1455cf9b0, vtable 0x1455984e8, global 0x1472e72c0.
- **Pass registration:** `0x1422aca10` (called from `0x1422b6310` at `0x1422b6d81`) registers at `0x1422ade0d` (call `0x1422b5170`): **pass id 5**, MT slot 0x22 = 34, name **"Misc (Arrows etc.)"** (string 0x1455660f0), thunk **`0x1422aec50`** (bytes `e9 bb df 36 00` = jmp `0x14261cc10`), flags 0. Companion pass 4 "Opaque Arrows (e.g. under-water)" (name 0x145565d38, registered `0x1422ada24` call `0x1422ada44`) thunk `0x1422aea90` has the same bit-24 guard and calls `0x14261ead0`, `0x14261e240`, tail `0x14261e710` (GridHighlight technique 0). *Finds again:* name strings, bytes `41 B0 22 B2 05 48 8B CB E8`, thunk `e9 bb df 36 00`.
- **Pass body `0x14261cc10`** (263 B): guard bytes `48 8B 05 AB 24 E5 04` … `8B 90 1C 02 00 00; F7 D2; 23 90 18 02 00 00; 0F BA E2 18; 0F 83 …` = runs only when **bit 24 of `engine[0x218] & ~engine[0x21c]`** is set (same gate as pass 4; writer of the bit UNKNOWN). Order: `0x14261cc4c call 0x14261f5f0` (misc.fx technique 9 DecalOutline); then if any of `misc+0x150/+0x168/+0x180/+0x198` non-empty: `0x14261cc9c 0x14261f7b0` and `0x14261ccad/ccbe/cccf/cce0 0x14261f1b0(..., ways 3/4/5/6)` (TerrainLine variants); then **`0x14261cce8 call 0x1426200f0`** = BuildGrid/BuildGridInactive; then `0x14261ccf0 0x14261d710` (arrows/wirelines group), `0x14261ccf8 0x14261edc0` (Route technique 2). *Finds again:* guard bytes `0F BA E2 18 0F 83` + `enter`, call sequence to `0x1426200f0`.
- **BuildGrid entry `0x1426200f0`** (3798 B; prologue `48 89 4C 24 08 55 56 41 55 48 8D AC 24 A0 F4 FF FF 48 81 EC 60 0C 00 00 48 8B 35 B1 71 CC 04` = `mov rsi,[0x1472e72c0]` at `0x142620108`): guards (1) active list `misc+0x218..0x220` or inactive `misc+0x230..0x238` non-empty, (2) `misc+0xe8` (misc.fx) non-null and ready byte `b[+0x155]!=0`, (3) binding `b[arg1+0x1200]!=0` (cbMiscBuildGrids and cBuildGridTileTex resolved), (4) `misc+0x1b8` BuildGridVB non-null. **Technique 7 BuildGrid** for the active list (`0x14262047f 0x1424e9790(effect,7)`; pass start `0x1426204d2 0x1424e9870`): per grid fills the cbuffer, uploads 2864 B, binds its tile texture and draws `ctx.vtable[0xb8](P²·4, 0, 1, 0)` (`FF 90 B8 00 00 00`, `r9d=1` at `0x142620778..0x142620797`). **Technique 8 BuildGridInactive** for the inactive list (`0x1426208a0 0x1424e9790(effect,8)`; pass start `0x1426208e2`): batches of ≤64 records (`0x142620906 cmp eax,40h`), upload 2864 B, draw `ctx.vtable[0xb8](maxSide²·4, 0, batchCount, 0)` at `0x142620eda`/`0x142620e00`. Technique numbers are source order in 117 `misc.fx` (0 GridHighlight, 1 WireLine, 2 Route, 3–6 TerrainLine variants, **7 BuildGrid**, **8 BuildGridInactive**, 9 DecalOutline; `misc.fx:1256, 1279, 1295, 1311, 1326, 1341, 1356, 1371, 1387, 1403`). *Finds again:* bytes `48 8B 35 B1 71 CC 04`, `edx=7/8` calls to `0x1424e9790`, `FF 90 B8 00 00 00`, `B9 01 00 00 00`.
- **When grids exist — build mode only.** `0x1434f70d0` (called from `0x14314bda0` at `0x14314bf9f`; vtable `0x145716230`) sends both grids every update: grid B `obj+0x44c` from tile list `obj+0x430..+0x438` via `0x1422dbf00(world,7,i[obj+0x44c], obj+0x91c, i[obj+0x924], f[obj+0x924]*0.5, f[obj+0x924]-1)` → `0x1422dc330` clear → `0x1422dc1c0(obj+0x430, count)` 12-byte style entries → `0x1422dc0d0(world,7,i[obj+0x44c])` register unconditionally; grid A `obj+0x448` from tile list `obj+0x418..+0x420` (`0x1434f8731..87bf`, centre/radius `obj+0x48c` etc.), registered only if `b[stack]==0 && i[obj+0x410] <= 10000 (0x2710) && 0x1431524d0(v)==0` (meaning of the three conditions UNKNOWN). Senders use lane 7 of world `0x14746f878` (handlers `0x1422f06a0`, `0x1422f09b0`, `0x1422f0850`, `0x1422f07d0`; command 354 = 0x162 queued when no queue). **`0x1422f07d0`** (124 B, called at `0x1422dc187` and `0x1422c8be1`): looks up render object index `arg2` in registry `q[arg1+0x1c0]`, type byte `q[arg1+0x1d8]` must have bit 0x20 clear and low 5 bits **17** (`if (t2 & 0x20) != 0 skip; if (t2 & 0x1f) != 17 skip`), object non-null; if `b[obj+0x30] != 0` pushes to `misc+0x218` (`0x1422f0831 call 0x1403f38e0`), else `misc+0x230` (`0x1422f0842`). *What it does:* turns the build-mode grid objects into drawn grids (active technique 7, inactive technique 8). *Viewer:* not used. *Finds again:* calls `0x1422dbf00`/`0x1422dc330`/`0x1422dc1c0`/`0x1422dc0d0` in `0x1434f70d0`, offsets `+0x448/+0x44c/+0x418/+0x430/+0x410`, type test `(t2 & 0x1f) != 17` in `0x1422f07d0`.
- **Screen darkening** (post): `0x1425bafe0` at `0x1425bb0a3..0x1425bb0dc` sets `f[postRenderer+0xe80] = ScreenDarkeningFactor`: `misc+0x1b0` if active list `misc+0x218..+0x220` or inactive list `misc+0x230..+0x238` is non-empty, else `1.0`; default `misc+0x1b0 = 0.4f` at `0x14ae666be` (`cd cc cc 3e`). Consumed via stencil bit `CIRCLE_INTERSECTION_AREA_REF = 0x40` (`defines.fxh:91`); the shader comment `misc.fx:1202-1203` names `posteffect_aa_bloom.fx`, but a file with that name was not found in the 117 maindata search (0 files for `posteffect_aa`), so the 117 post shader that reads `f[postRenderer+0xe80]` was not traced → **UNKNOWN** (setter proven). *Finds again:* `0x1425bafe0`, `+0xe80` store, constant 0.4f at `0x14ae666be`.

### (b) Every field of `cbMiscBuildGrids` (117): writer, numbers, formulas

- **Layout** (shipped 117 `misc.fx:70-84`; **2,864 B = 0xB30**, uploaded by `0x1426200f0` via `vt9(..., arg1+0x1218, 2864)` at `0x142620673` and `0x142620e00`): `+0x000 cBuildGridInstanceData[128]` (2048 B), `+0x800 cBuildGridStyles[48]` (768 B, 3 float4 per style, 16 styles max), `+0xB00 cBuildGridBorderColor`, `+0xB10 cBuildGridBorderThickness`, `+0xB14 cBuildGridLineThickness`, `+0xB18 cBuildGridTexOffset` uint2, **`+0xB20 cIsDiagonal` uint**, `+0xB24 uint3 _Padding0` (16 B more than 1800). Staging starts at binding+0x1218 (border colour +0x1D18 = 0x1218+0xB00, thickness +0x1D28/+0x1D2C, texOffset +0x1D30, diagonal +0x1D38, scratch vector +0x1D48). `0x14261cd20` sets valid byte `+0x1200`, cbMiscBuildGrids binding `+0x1208`, cBuildGridTileTex binding `+0x1210`. *Finds again:* `cbMiscBuildGrids` name built from two immediates at `0x14261d3a4` `"cbMiscBu"` + `0x14261d3b5` `"ildGrids"`, size `2864` copies, binding offsets.
- **Instance data** (writer helper `0x14261c0d0` at `0x142620593`, active copied to +0x1218; inactive branch `0x142620940..0x142620d91` batched and copied `0x1451e6510(v60+0x1218, q[arg1+0x1d48], count*2*16)` at `0x142620d91`): same encoding as 1800 from record fields centre `cx=obj+0x1c`, `cy=obj+0x20`, radius `r=obj+0x24`, fadeStart `obj+0x28`, fadeEnd `obj+0x2c`: `[0] = ( float(int(cx-r)), float(int(cy-r)), cx-float(int(cx-r)), cy-float(int(cy-r)) )`; `[1] = ( r, P, fadeStart, fadeEnd )`, **`P = -int(r * -2) + 1 = int(2r)+1`** (radius clamped `min(256, r)` at `0x1422f07aa`, constant 256 at `0x146324548`). `cBuildGridTexOffset` (`0x1426205b0..60f`): `(mod(int(cx-r), P), mod(int(cy-r), P))` with positive correction for negative remainders (`(P + (int(cx-r) % P)) % P`), stored +0x1D30. *What it does:* packs origin/relative centre/radius/tile side/fade and the tile-texture wrap offset. *Finds again:* helper `0x14261c0d0`, call at `0x142620593`, `idiv` bytes at `0x1426205b0..60f`.
- **Style table** (from `misc+0x200` vector of **64-byte** records; count `(q[+0x208]-q[+0x200]) >> 6` at `0x14262028b`; max 16, `0x1422f03fa..0411` rejects more): for style `i`: `cBuildGridStyles[3i+0] = (pow(r,2.2), pow(g,2.2), pow(b,2.2), a)` from rec+0/+4/+8/+0xc (fill, `0x1426202c6..37d`); `[3i+1]` same from rec+0x10..+0x1c (border); `[3i+2] = ( (byte rec+0x20 != 0) ? 1 : 0, as_float(bindlessId1), as_float(bindlessId2), rec+0x24 uvScale )` (`0x142620387..418`), bindless ids from `q[rec+0x30]+0x194` / `q[rec+0x38]+0x194` or `-1` (`INVALID_BINDLESS_TEX_INDEX`). Gamma = `0x1451db860(c, 2.2)` (2.2 at `0x146324080`). **Style list builder `0x1422f0230`** (777 B; callers command handler `0x1422c0ae0` at `0x1422c8a1a` and `0x1434f3100` at `0x1434f3594`): allocates `arg3` × 64 B records (`0x140391590(arg3*64)` at `0x1422f0276`), fills each via `0x142338730`, resolves two texture render indices per style: render object index at record fields `-0x18`/`-0x14`, type byte `[objlist+0x1d8]` bit 0x20 clear and low5 == **5**, object ptr stored at `-0x10`/`-8`, bindless id created `0x142402e10([0x1472e7300]+0x60, tex, 16, 0)` (`0x1422f03b0`). **Where the style values come from:** `0x1434f3100` (1357 B; callers `0x14314c150`, `0x14314ede0`, `0x1434f9e00`, `0x14f8f9eb0`) reads **ColorConfig asset 140577** (`q[0x14746f648].vt3(..., 140577, 0)` at `0x1434f31e3`) and builds the style records, then calls `0x1422f0230` at `0x1434f3594`; exact mapping of its intermediate 720-byte buffer and the meaning of each style index (valid/invalid/range etc.) is UNKNOWN (settled 2026-12-29: part (e)). *Viewer:* not used. *Finds again:* `0x1422f0230`, `140577` immediate in `0x1434f3100`, count `/64` at `0x14262028b`, gamma 2.2 constant.
- **Border colour / thicknesses / diagonal** (active branch in `0x1426200f0`, record `t13`): `cBuildGridBorderColor` at +0x1D18 = `(pow(f[+0],2.2), pow(f[+4],2.2), pow(f[+8],2.2), f[+0xc])` (`0x14262050c..54a`, gamma 2.2); `cBuildGridBorderThickness` +0x1D28 = `f[+0x10] / 1080` (`0x14262055d`, constant 1080 at `0x1463245cc`); `cBuildGridLineThickness` +0x1D2C = `f[+0x14] / 1080`; `cIsDiagonal` +0x1D38 = zero-extended `b[+0x18]` (`0x142620583`). Grid record fields: `+0..+0xc` border colour RGBA, `+0x10` border thickness (px at 1080), `+0x14` line thickness, `+0x18` isDiagonal, `+0x1c/+0x20` centre XZ (tiles), `+0x24` radius (tiles), `+0x28/+0x2c` fadeStart/fadeEnd, `+0x30` active byte, `+0x38` per-grid tile texture (stored by `0x14afd98e0`: `d[+0x1c]=d[arg2]`, `f[+0x24]=r`, `f[+0x28]=fadeStart`, `f[+0x2c]=fadeEnd`, `b[+0x30]=active`, `q[+0x38]=tex`). Defaults of the 117 grid record were not decoded → **UNKNOWN**. *Finds again:* offsets read at `0x14262050c..583`; stores in `0x14afd98e0`.
- **Fade by distance** (117 PS `misc.fx:919-969`): after texture composite and colour multiply: if `FadeEnd > 0`: `d = length(CenterToPos)`; if `FadeStart - FadeEnd == 0`: `Color.a *= (d > FadeStart ? 0 : 1)`; else `Color.a *= LinearStep(FadeEnd, FadeStart, d) = saturate((d - FadeEnd)/(FadeStart - FadeEnd))`. GS zeros FadeStart/FadeEnd unless `cBuildGridStyles[3s+2].x > 0` (style fade flag). *Finds again:* `misc.fx:950-964`.

### (c) Geometry, textures, blend, shaders (117; differences from Anno 1800 marked)

- **One point per (tile, subtile), 4 subtiles per tile:** `#define BUILD_GRID_NUM_SUB_TILES 4` (`misc.fx:20`), `Topology = PointList`, `VertexLayout = BuildGridVertex` (string 0x145567978, data 0x146bf63c0; VS input `float2 Position` + `float SubtileId`, stride 12 B). *What it does:* each point is one triangular subtile of a tile; every subtile has its own style byte and borders. *Finds again:* structs/layout in 117 `misc.fx`, `BUILD_GRID_NUM_SUB_TILES`, layout strings.
- **`BuildGridVB`** (`misc+0x1b8`, created in init `0x142591200` at `0x142591e46..0x1425920e8`): alloc `0xC0C057` B (`B9 57 C0 C0 00` at `0x142591e46`), used `0xC0C030` B = 12,632,112 B (end pointer `0x142591ee5`), stride **12** at `0x142592050` (`C7 44 24 74 0C 00 00 00`), descriptor flags `0x0E020004` at `0x142592087`, name `BuildGridVB` 0x14559d090, device create call `0x1425920e5`, stored misc+0x1b8 (`0x1425920e8`). Content loop `0x142591f00..0x142592043`: for `r = 0..512`, for `subtile = 0..3`: emit `(j, r, subtile)` for `j = 0..r-1` (`0x142591f30`), then `(r, j, subtile)` for `j = r down to 0` (`0x142591fd0`) — 12 B each (float x, float y, float subtileId); total `4 × 513² = 1,052,676` vertices. The first `(2R+1)² × 4` vertices contain the square `[0..2R]²` for all 4 subtiles; the draw uses prefix `vertexCount = P²·4`, `P = int(2r)+1`, radius clamped `min(256, r)` at `0x1422f07aa` (256 at `0x146324548`). *Finds again:* allocation `B9 57 C0 C0 00`, loop calls `0x142591f30`/`0x142591fd0`, stride 12, name string.
- **VS `vsBuildGrid`** (`misc.fx:716-772`): same instance fields (`index = instanceID*2`, origin/center/radius/fsize/fadeStart/fadeEnd) and `size = uint(fsize)`; `TestSubtile(uint2 position, uint subtileId, center, radius)` (circle tested on the **tile**: `length(float2(position.xy) + float2(0.5,0.5) - center) <= radius`; the subtile-corner variant is `#if false`, `misc.fx:662-676`); `CalcTexCoords(position, subtile, size) = ((position + cBuildGridTexOffset) % size) * uint2(4,1) + uint2(subtile,0)` (`misc.fx:680-683`); `style = int(TEXELFETCH2D(cBuildGridTileTex, CalcTexCoords(...), 0))`; `GET_TEXTURE2D_SIZE(cBuildGridTileTex, gridSize)`; 3 neighbours per subtile from `tileNeighbours[subtile*3 + 0..2]` (12 `uint3` entries, `misc.fx:696-712`); neighbour texel coordinate out of gridSize skipped (`any >= gridSize`); `neighborStyle = TEXELFETCH2D(...)`; `borders |= 1<<i` if `neighborStyle != style` **or** `!TestSubtile(neighborTile, neighborSubtile, center, radius)`. Outputs `SubtileId`.
- **GS `gsBuildGrid(drawBorders)`** (`misc.fx:776-915`; `MaxOutputVertices(18)`): discard when `Style < 0`; styleIndex = Style*3; fillColor/borderColor/fadeOut as in 1800 plus `uvScale = cBuildGridStyles[3s+2].w`; `subtileCornerOffsets[5] = (1,0,0),(1,0,1),(0,0,1),(0,0,0),(1,0,0)` (`misc.fx:654-660`); corners of the subtile triangle: `(0.5,0,0.5)`, `subtileCornerOffsets[SubtileId]`, `subtileCornerOffsets[SubtileId+1]`; `position.y = max(0, SampleTerrainHeightMap(position, true))`; world→clip via `cCameraBuffer[CAMERA_JITTERED].MtxView` then `.MtxProj` (1800: `cMtxViewProj`); **zBias `PositionPS.z += 0.02`** on every border and fill vertex (1800 has no explicit zBias in GS). If `drawBorders`: for i = 0..2: `isOuterBorder = (Borders & (1<<i)) && (cBuildGridBorderColor.a != 0)`; **edge selection** `if (!isOuterBorder && ((!cIsDiagonal && (i == 0 || i == 2)) || (cIsDiagonal && (i == 1)))) continue;` → straight grid (`cIsDiagonal = 0`) draws only edge i=1, diagonal grid (`cIsDiagonal = 1`) draws edges i=0 and i=2; colour = `isOuterBorder ? cBuildGridBorderColor : borderColor`; skip alpha 0; `thickness = (isOuterBorder ? cBuildGridBorderThickness : cBuildGridLineThickness) / cUpscaleFactor`; edge corners `j=(i+1)%3`; `dir = normalize(pos1.xy - pos0.xy)`, `normal = float2(dir.y, -dir.x)`, `offset = normal * pos.w * thickness`; outer quad `pos1 - offset1, pos1 + offset1, pos0 - offset0, pos0 + offset0` (centred), inner line `pos1, pos1 + offset1, pos0, pos0 + offset0` (one-sided); 4 border vertices appended, then a **NaN separator vertex** `float4(FLT_NAN, FLT_NAN, FLT_NAN, FLT_NAN)` (`misc.fx:887-889`) splits the triangle strip. Fill: 3 triangle vertices with `Color = fillColor`, `IsBorder = 0`, `StyleIndex = styleIndex`, `UV = cornerPositionsWS[i] * uvScale`; border vertices have `IsBorder = 1`. `RestartStrip()`.
- **PS `psBuildGrid`** (`misc.fx:919-969`): `Color = (0,0,0,0)`; `UV = UnjitterTexCoords(UV)`; `tex1Id = asuint(cBuildGridStyles[StyleIndex+2].y)`, `tex2Id = ...z`; for each texture id in order if `IsBorder == 0 && id != INVALID_BINDLESS_TEX_INDEX`: `s = SAMPLE_BINDLESS_TEXTURE2D_UPSCALED_NONUNIFORM(id, cLinearWrapSampler, UV)`; `Color.rgb = Color.rgb*(1-s.a) + s.rgb*s.a`; `Color.a = s.a + Color.a*(1-s.a)`; if `IsBorder == 1 || (both ids invalid)` `Color = (1,1,1,1)`; `Color *= input.Color`; fade (above); `Color.rgb *= GetUnshadedExposureFactor()` (`functions_eye_adaptation.fxh:10`: `1.0` unless global `GCF_EYE_ADAPT`, else `1/cExposureBuffer[6]`); `PackRTTDefault(output)`. `UnjitterTexCoords` (`functions_reprojection.fxh:195`): if deferred && !upscaling, `uv - ddx(uv)*jitterX + ddy(uv)*jitterY`, jitter = `cCameraBuffer[CAMERA_JITTERED].MtxJitterInv[3][0..1] * renderSize/2`. **1800 has no per-style textures and no subtiles**: 1800 `BuildGridTileTex` is D×D (one style per tile) and the PS samples no fill texture.
- **Textures:** (1) **`cBuildGridTileTex`** per-grid, created by `0x14afd98e0` (424 B, called from `0x14261b920`; string `BuildGridTileTex` 0x1455a2a08 at `0x14afd999f`): desc dims **width `D*4`**, **height `D`** (`t3 = -int(farg3 * -2) + 1 = int(2r)+1`, `s_58 = t3*4`, `s_56 = t3` at `0x14afd99ab..b0`), descriptor `s_54 = 0x10001`, `s_50 = 0x2FFFF`, `s_4c = 0x1000D0F`, bytes `s_48=0, s_47=(0xde)|0x5e, s_46=30, s_45=0xf0`, created `0x14afd99fa call 0x14af8edb0(q[0x1472e7300], &s_58, &s_38, 0, 0)`, stored record+0x38 (`0x14afd99ff`); fields stored by `0x14afd98e0`: `d[+0x1c]=d[arg2]` (centre), `f[+0x24]=r`, `f[+0x28]=fadeStart`, `f[+0x2c]=fadeEnd`, `b[+0x30]=active`, `q[+0x40]=0`, `b[+0x48]=0`; if active (`arg6 != 0`) creates the texture else `q[+0x38]=0`; one `uint` per (tile, subtile) = style index. Exact DXGI format **UNKNOWN** (descriptor fields `0x2FFFF`/`0x1000D0F` not mapped; `Texture2D<uint>` implies single-channel uint, R32_UINT inferred). (2) **`BuildGridStagingTex`** (`misc+0x1c0`, created init `0x142591200` at `0x1425921bb..2f6`): dims **2052 × 513** (`dword 0x2010804` = width 0x804 = 4×513, height 0x201), same descriptor fields, name 0x14559d0a0 (`0x140391720`), texture creation `0x142592202..20b`, stored `misc+0x1c0` at `0x1425922f6`, added to manager list `0x142592284`; CPU staging mapped by `0x14261bac0` (called per grid from update `0x142592640` at `0x142592773`): maps staging (`vt21` at `0x14261bdb1`/unmap `vt22` `0x14261be3f`) and the grid's tile tex (`vt21` `0x14261bf41`/`vt22` `0x14261bf78`), scrolls/duplicates rects with `0x14afdc3c0`, fills 4 subtile style bytes per tile from the object's 8×8-tile hash-map pages (`+0x90`, 256 B pages via `0x14261c2d0`, lookup `0x14261c190`); 12-byte style records `{int x, int y, byte subtile, byte style}` arrive via handler `0x1422f0850`; `0x14261c2d0` writes `b[row*arg5 + col*4 + subtile + arg4] = style`. (3) Per-style fill textures: up to 2 bindless textures per style (`cBuildGridStyles[3i+2].y/.z`), sampled only for fill with `cLinearWrapSampler`, `SAMPLE_BINDLESS_TEXTURE2D_UPSCALED_NONUNIFORM` (= bindless `Texture2D` + `cUpscaleMipBias`), UV = `cornerPositionsWS * uvScale` through `UnjitterTexCoords`. *Viewer:* not used. *Finds again:* strings `BuildGridTileTex` 0x1455a2a08, `BuildGridStagingTex` 0x14559d0a0, `0x14afd98e0`, `0x14261bac0`, `0x1425921bb`, descriptor `0x2010804`.
- **Blend / depth / stencil states** (`misc.fx:1194-1228`):
  - `sbBuildGrid` (technique BuildGrid): **`CullMode = NONE`**, **`ZEnable = TRUE`**, `ZWriteEnable = FALSE` (1800 has no CullMode line and `ZEnable = FALSE`); `RTT_DEFAULT_STANDARD_ALPHA_BLEND_STATES` (`defines.fxh:599`: `IndependentBlendEnable=TRUE; AlphaBlendEnable[0]=TRUE; SrcBlend[0]=SRC_ALPHA; DstBlend[0]=INV_SRC_ALPHA; SrcBlendAlpha[0]=INV_DST_ALPHA; DstBlendAlpha[0]=ONE; AlphaBlendEnable[1]=TRUE; SrcBlend[1]=INV_DST_COLOR; DstBlend[1]=ONE;`); `StencilEnable=TRUE; StencilFail=KEEP; StencilZFail=KEEP; StencilPass=REPLACE; StencilFunc=ALWAYS; StencilRef=StencilMask=StencilWriteMask = CIRCLE_INTERSECTION_AREA_REF = 0x40` (`defines.fxh:91`; 1800 = 0x20).
  - `sbBuildGridInactive`: `ZEnable=FALSE`, `ZWriteEnable=FALSE`, `ColorWriteEnable=FALSE`; no blend state; `StencilEnable=TRUE`, fail/zfail KEEP, pass REPLACE, `StencilFunc=NOT_EQUAL`, ref/mask/writemask 0x40; GS `gsBuildGrid(false)`.
  - Unlisted fields (depth func etc.) = engine default → UNKNOWN. Screen darkening: same stencil mechanism as 1800 (`posteffect_aa_bloom.fx` comment); 117 setter `0x1425bafe0` above (post shader read not traced).
- **GridHighlight (117; technique 0, `misc.fx:1256-1277`, 2 passes pGridFlash/pGridHighlight):** same 80 B `cbMisc` = 5 float4 `cGridHighlightConstants[5]`, same hardcoded colours (flash `float3(0.4, 0.6, 1.0)` width 1.0, highlight `float3(0.45, 0.65, 1.0)`), **drawn in pass 4 "Opaque Arrows (e.g. under-water)"** by `0x14261e710` (947 B, called at `0x1422aeac9` in thunk `0x1422aea90`): list `misc+0xf0` of 16-byte entries `{posXZ.x, posXZ.z, scale, progress}`, batches of ≤5 copied to arg1+0x28 via `0x1451e6510` (`0x14261e8c4`), technique 0 (`0x14261e82d 0x1424e9790(effect,0)`), 4-vertex quad per instance; progress update in `0x142592640` at `0x1425926e7`: `progress += float(u32(i[engine+0x324])) / 2500` (engine global `0x14746f0c8`, constant 2500 at `0x146324604`), entries > 1 removed (`0x142592708..717`); writer `0x1422f0a20` (111 B, called only from command handler `0x1422c0ae0` at `0x1422c8d0c`) appends `{f[arg2], f[arg2+8], farg3, 0}` to `misc+0xf0` (vector grow `0x140391cb0`). Shader differences from 1800: VS projects with `cCameraBuffer[CAMERA_JITTERED].MtxView` then `.MtxProj`; `psGridFlash` and `psGridHighlight` output `rgb = ... * inColor` (no `0.25 + cDayNight.x * 0.75` factor), then `rgb *= GetUnshadedExposureFactor()`, `PackRTTDefault(output)`; `Pow2`/`Pow3`/`Pow5` helpers replace `AbsPow` on saturate values. `sbGridHighlight` 117 = `ZEnable TRUE, ZWriteEnable FALSE`, `RTT_DEFAULT_ADDITIVE_ALPHA_BLEND_STATES` plus stencil replace `NO_POST_COLORIZATION_STENCIL_REF | NO_TEMPORAL_RESOLUTION_STENCIL_REF` (comment: prevent post-effect colour adjustment; 1800 has the stencil lines commented out). All other formulas of `vsGridFlash`, `psGridFlash`, `vsGridHighlight`, `psGridHighlight` are identical to Job 112 (d) with those substitutions. *Viewer:* not used. *Finds again:* 117 `misc.fx` techniques/functions, `0x14261e710`, `0x1425926e7`, `0x1422f0a20` and its call site, `0x146324604`.
- **Other misc sub-passes in 117 pass 5** (not BuildGrid, for orientation): `0x14261f5f0` (444 B, called at `0x14261cc4c`) technique 9 DecalOutline (when `misc+0x268` count non-zero, `misc+0xe8` ready, `misc+0x260` VB non-null, dispatches `0x1424e9790(obj,9)` and draws `vt22`); `0x14261f1b0` (1088 B) line/TerrainLine handlers for lists `misc+0x150/+0x168/+0x180/+0x198` (stride 0x48) ways 3..6: clips segments via `0x14afde3f0` (599 B; direction/len/`0x14227d6b0` edge tests against table `0x145595920`, parameter range 0..1) and projects highlight rect corners in `0x14261f7b0` (1767 B, 5088-byte records at `[0x1472e7218]`), wrapper `0x14261fea0` (351 B); colours gamma 2.2 (`0x1451db860`), uploads 68 B to cbMisc at `0x14261f47c`; `0x14261d710` arrows/wirelines; `0x14261edc0` Route technique 2 (`0x14261ee69 0x1424e9790(v3,2)`). *Viewer:* not used.

### (e) Which style is which, and how large the grid is — confirmed 2026-12-29 (drawing, today's exe and files)

Our program: `rust/files/src/build_grid.rs` reads all of it, `rust/render/src/build_grid.rs` draws it; one sees it under every object (View > Ground grid > As in the game).

- **The number of a style is its place in the list**, as the reader 0x142a9e6d0 takes the names from the table of pointers at 0x1456a2400 (15 names; 40 bytes a style: five fills, five lines).
  0 Blocked_Invisible, 1 Default, 2 Irrigated_Land, 3 IrrigationMissing, 4 FreeAreaUsed, 5 FreeAreaUsedForest, 6 FreeAreaUsedMeadow, 7 FreeAreaUsed_Irrigated, 8 FreeAreaUsed_IrrigationMissing,
  9 Trees, 10 TreesNotUsable, 11 Meadow, 12 Blocked_Visible, 13 IrrigatedLandPrediction, 14 IrrigatedLandFuture. 0x1434f5c20 gives a tile 0, 1, 2, 3, 13 or 14, and 12 comes under an object that
  may not stand there; who gives 4 to 11 is NOT FOUND.
- **Colours** are in ColorConfig > BuildColors > region (Roman, Celtic, Egyptian; 1288 bytes each), each five times for the kinds of sight (index `i[0x14746f640]`; a new game has `None`). A usual tile:
  fill 1011508051, line -2101691718 (0xAARRGGBB). Into the buffer: `light = (part / 255) ^ 2.2` for red, green, blue.
- **Widths**, 0x1434f7984: the line is `BorderThickness` (0.5), the edge `BorderThickness + BorderThickness`; `GridExtensionLinesThickness` is of other lines. Both are divided by 1080.
- **The radius**, 0x1434f48e0, in tiles: `min(20, max(width, depth) + 10)` (`add eax,10; mov ecx,20` at 0x1434f5057), without a building 10 (0x1434f4c94), into +0x484. The radius of a free area, `min(20, radius)`,
  stands apart in +0x488 (0x1434f4c3a) and does not change how far the grid goes. Three later places write +0x484 again, and our program does none of them: 0x1434f51db and 0x1434f52b7 (10 or 100 tiles, by what
  0x1436cab10 finds near the place; what it looks for is not read) and 0x1434f5598 (only asset 117653, "MultiCopyDummy": at most 50, by the larger side of what +0x450 holds).
- **What is sent**, 0x1434f8685: `radius = that - 1`, `start = 0.5 * radius`, `end = radius`: here all is counted from the smaller radius, in Anno 1800 only the end.
- **Straight or slanted** (`cIsDiagonal`): the player's setting (byte 0x4b of what 0x142d68990 gives), when the object may stand slanted. Straight: the outer side of each quarter; slanted: its other two.

**Two places in the picture.** While one lays modules (`Scene::builds_on`, for the window's building plot) the lines come after the solid things and ask for the depth, as in the game (`ZEnable = TRUE`), so
walls hide them; in Anno 1800 they do not. The grid that is always there (View > Ground grid) lies behind the model: the game has no such view, this one is ours.

What our program does not do as the game: the pull of 0.02 towards the camera (`PositionPS.z += 0.02`) is left out, for how much it is hangs on the near plane of the game's camera, NOT FOUND (its name is found, drawing (Opus 5.6, Medium), 2027-01-01: `RenderEngine/Camera/NearClip` of the program's own `engine.ini`, read by 0x143212c80, the reader of that file, into `+0x16c` of the settings, with the angle of view at `+0x168` and `FarClip` at `+0x170`; the file of this PC says 0.5, 0.7854 and 1000; what holds without the file is NOT FOUND); the ground is flat; the tiles that a building works
on keep our own colour, since no style is given for them. Still not read: who raises GridHighlight and with which place (job 117).


> **Job 210, 2026-12-30 (confirmed/corrected in today's exe and shipped `misc.fx`/`assets.xml`, see "Job 210"):** BuildGrid technique 7 math and cbuffer 2864 B layout confirmed; fill/border RGB gamma 2.2, thickness `/1080`; Egyptian BorderColor `0xFFEBEBEB`/BorderThickness 0.65 vs Roman/Celtic `0xCCEBEBEB`/0.5; grid B radius `R`, fadeStart `0.5R`, fadeEnd `R−1`; border-rect style blocks 0x50 B with 0x4C style; new per-frame footprint border command 233 (`0x1432934e0`→`0x143287210`→`0x14328f0e0`→`0x1422d8930`, `Blocked_Visible.LineColor[mode]` + `BorderThicknessWS` 0.15, shader above boundary UNKNOWN).
## Job 117 (Anno 117, cut-down, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `misc.fx`/`properties.xml`/`assets.xml`/`templates.xml`): who raises GridHighlight and with which place; who gives tile styles 4..11 — PROVEN unless marked

confirmed 2026-12-29 by `checks`, read again in today's exe: the entry {x, z, scale, 0} (0x1422f0a3f to 0x1422f0a76) with one direct
caller (0x1422c8d0c); its age by the picture's ms / 2500, gone above 1 (0x1425926e7, 0x1425926ee); the three conditions of the slanted
grid (0x1434f7815 to 0x1434f7820); the colour (0.1, 0.6, 0.1, 1), 3, 1 and 0 when no region gives one (0x1434f786f to 0x1434f788c);
the style selector returns only 0, 1, 2, 3, 13 and 14 (0x1434f5e19 to 0x1434f5ecb), and 12 is written outside it (0x1434f82bc). NOT
read again: the gates before the lists, what makes the selector choose each number, the name table, the colours, all of grid B, and
the search for a sender of command 359, so "UNKNOWN who sends it" stands as DeepSeek's word.

**Short answer (cut-down).** (1) GridHighlight list `misc+0xf0..+0xf8` (16-byte entries `{float posX, float posZ, float scale, float progress}`): **only writer `0x1422f0a20`** (111 B), called **only** from command dispatcher `0x1422c0ae0` at `0x1422c8d0c` = **case 359** of lane-7 renderer commands; payload `(pos.x,pos.z,scale)` deserialised by `0x142332ec0`/`0x142332e00` (`f[home_18]`). `0x1422f0a20` appends at the **back** of the vector (`q[misc+0xf8]` write + `+= 0x10`; grow `0x140391cb0` only when full), `progress = 0.0f`; no scale/position check. **Who sends command 359 (gameplay trigger): UNKNOWN** — full byte-pattern search for `BA 67 01 00 00` (`mov edx,167h`) finds 38 functions, none a lane-7 sender; others (`B9/41B8.. 67 01 00 00`, stores) none; inferred protected/VM-bound or non-x86 path. (2) Entry lifetime: `0x142592640` per-frame update `progress += float(u32(i[engine+0x324])) / 2500.0` (`0x146324604` = 2500; `engine` `0x14746f0c8`), keep iff `!(progress > 1.0)`, else swap-remove with last (`0x1425926e7..71d`). Drawn pass 4 "Opaque Arrows (e.g. under-water)" callback `0x1422aea90` at `0x1422aeac9` tail → `0x14261e710` (947 B): technique 0 (`0x14261e82d`), batch `min(remaining, 5)` (`0x14261e8c4`), upload **80 B** (`0x14261e91f`, `cbMisc` 5×float4 `cGridHighlightConstants[5]`), 4-vertex quad per instance (`vt23(4,0,count,0,0)` at `0x14261e9ea`), guard bit 24 of `engine[0x218] & ~engine[0x21c]` (`0x1422aeab2`), list non-empty, `misc+0xe8` ready, `b[misc.fx+0x155]!=0`, binding `b[arg1+0x10]!=0`. (3) **Styles 4..11**: in readable x86 **nobody gives styles 4..11 to a BuildGrid tile**. Tile-style bytes into type-17 grid objects are written only by `0x1422f0850` (handler of lane-7 command **355**; rejects `style >= 16` at `0x1422f08d3`), called from dispatcher `0x1422c8c21` and sender helper `0x1422dc1c0` at `0x1422dc2ed`; `0x1422dc1c0` is called only from `0x1434f70d0` (grid B `+0x44c` at `0x1434f8654`; grid A `+0x448` at `0x1434f8789`). Grid B only produces styles **13/14**; grid A style selector `0x1434f5c20` returns only **{0,1,2,3,13,14}** (else `0x1434f70d0` maps invalid terrain to 12 `Blocked_Visible` when `dil==0`). Styles 4..11 (`FreeAreaUsed`, `FreeAreaUsedForest`, `FreeAreaUsedMeadow`, `FreeAreaUsed_Irrigated`, `FreeAreaUsed_IrrigationMissing`, `Trees`, `TreesNotUsable`, `Meadow`) are parsed from ColorConfig 140577 into `cbMiscBuildGridStyles` (15 style slots, names table `0x1456a2400`, 40 B each) but no readable sender emits them; shader could draw them if a command 355 carried them (scripts/protected path → UNKNOWN). Work-area tiles/radius are therefore not drawn by BuildGrid in readable 117 code; ColorConfig also parses a 10-entry `GradientRadius` table (region `+0x2d4`, 56 B each, names `0x145658b50`); its likely consumer is pass-5 "**Gradient Circles**" (manager 48 `0x30`, callback `0x1422aec40`, registration `0x1422addc8..adde8`, name `0x145566108`) immediately before Misc (INFERRED; not read). **[Job 174, answered/confirmed 2026-12-29: consumer is pass-5 Gradient Circles manager `0x1472e72b8` (`0x1422b5600` case 48, callback `0x1422aec40` -> `0x14250b5b0`, shader `gradient_circle.fx`); descriptors built by `0x143186870` from ColorConfig 140577 region block `+0x2d4 + type*56 + mode*4`; registration `0x1422addc8..adde8` confirmed; see ANNO117-OBJECT-CONDITION-BITS.md "Job 174".]** **Viewer today:** not used (`about` "Our code (rust): nothing" for `BuildGrid`/`GridHighlight`; no `misc.fx`/`cbMiscBuildGrids` reference in `rust/`).

### (a) When the build grid is sent, straight vs slanted (new facts; complements Job 113)

- **Build-mode manager** class vtable `0x145716230` (update slot 0 `0x14314bda0`, slot 13 `0x14314c150`, init `0x14314b790` → `0x14e8490f0` → `0x14f8f9eb0`); build-mode object `manager+0xe8`; ctor `0x1434f2c00`→`0x14f8ed0c0` (`0x14f8ed209 qword [obj+0x448] = -1`, `+0x418/+0x430` vectors zeroed `0x14f8ed1df..1f4`, `+0x410=0`). `0x14314bda0` calls `0x1434f70d0(q[manager+0xe8], arg2)` at `0x14314bf9f` every frame.
- **Grid objects** created in `0x14f8f9eb0` (called from `0x1434f4150`←`0x14e8490f0`←`0x14314b790`; also `0x14f8fa121`, `0x14fe526fa`): always calls `0x1434f3100(buildObj)` (style table cmd 349/direct); `0x148221270(world+0x50)` → `+0x448` (grid A) and second → `+0x44c` (grid B); command **350** ×2 (`0x14a2d8a90` wrapper `0x1422dbae0`) creates grid records (params 20.0, 10.0, 19.0 at `0x14f8f9fa9`/`0x14f8fa026`); command **352** (`0x14a2de170` wrapper `0x1422dbdc0`) to grid B with white `(1,1,1,1)`, border 1.5, line 1.0, diagonal 0 (`0x14f8fa02b..05e`; constants `0x1463273a0 all(1)`, `0x146323cb0 1.0`, `0x146323dcc 1.5`). Grid B stays straight white 1.5/1.0.
- **Gates of `0x1434f70d0`** (all must pass before lists): (1) `u16(0x14d310160(q[q[0x14746ede0]-8 +0x78])) != 2` (`0x1434f74e8..4f1`; returns `w[asset+0x10] <= 2 ? w[+0x10] : 0xffff`; meaning of 0/1/2 INFERRED); (2) selected building asset resolves non-null (r22 `0x14746f648.vt3(v7)`, r23 `0x14c4fb490(r22)`, r24 `0x14c4e5490(q[r23+8])`); (3) `0x142d68990()` non-null and `b[+0x48]!=0` (session+0x488 guarded by `0x1403f1d90(1,13)`); (4) `0x140b256b0()` non-null. Then `0x14e86bfb0(r26)`, thread slot `+0x1d0 |= 2`, ghost `0x1434f48e0(obj,...,&ghost,cfg)` fills placement state (`f[+0x488]=radius`, `+0x48c/+0x490` centre, `+0x8f8` building asset, flags `+0x900..+0x904`, `+0x928`, `+0x898/+0x899`, `+0x499..+0x49d`).
- **Per frame grid A**: command **352** at `0x1434f79c6` with border colour `BuildColors.<Region>.BorderColor[mode]` (`asset data +(region+1)*1288 +0x1c`, /255, `0x1434f7904..797f`), border thickness `2 * f[region+0x18]` (`BorderThickness`, `0x1434f7984..9998`), line thickness `f[region+0x18]`, diagonal byte `v21` (`0x1434f79a0`); fallback colour `(0.1,0.6,0.1,1)` (`0x146326e60`), border 3.0, line 1.0, diagonal 0 (`0x1434f786f..88c`); cmd 348 (darken) lane 7 with `1.0f` (`xmm10` from `0x146323cb0`, `0x1434f79cb..79e0`). **`v21` (slanted flag, code PROVEN, names INFERRED):** `1` iff `b[playerObj+0x4b] != 0` AND `u8(v19) != 0` AND `u16(0x14d310160(manager+0x78)) != 1` (`0x1434f7815..782a`); `v19 = u8(r28)`, `r28 = q[obj+0x68] ? 0x14f1bbc20(q[obj+0x68]) : t25.vt41(t25)` (`t25 = q[q[obj+0x450]+0x70]`); `0x14f1bbc20` computes direction sector 0..7 from `f[obj+0xa8]` via `0x142266620` (pi/8, pi/4) returning a table byte (INFERRED 45° orientation flag); `b[player+0x4b]` INFERRED player diagonal-build permission. When `v21=1`: cmd 352 writes grid record `+0x18=1`; `0x142620583` zero-extends to `cbMiscBuildGrids.cIsDiagonal +0xB20`; `misc.fx` GS draws edges i=0,2 instead of i=1.
- **Grid B per frame** (`0x1434f859e`): if list `obj+0x430` non-empty: cmd 348 lane 5 `1.0f` (`0x1434f85a4..b9`); cmd **353** `0x1422dbf00(world,7, id=+0x44c, centre=obj+0x91c, i[obj+0x924], f[obj+0x924]*0.5, f[obj+0x924]-1)` (`0x1434f85fc`); cmd **356** clear `0x1422dc330` (`0x1434f8614`); cmd **355** `0x1422dc1c0(..., q[obj+0x430], count)` (`0x1434f8654`); cmd **354** register `0x1422dc0d0` unconditionally (`0x1434f866c`). Cmd 353 handler `0x1422f06a0` calls `0x14afd98e0(..., active=u8(arg7))`; sender appends trailing byte 1 (`0x1422dc02d`) → active=1; inactive list `misc+0x230` (tech 8) only gets entries when registry object `b[+0x30]==0` (cmd 354 handler `0x1422f07d0`).
- **Grid A per frame** (`0x1434f867f`): if list `obj+0x418` non-empty: radius/tile scale from `f[obj+0x484]-1`, `0x140b5e120()`/`0x14ca97680()` (`0x1434f8692..86fc`: if `i[ctrl+0x10]!=1` radius=`f[obj+0x484]-1`, half=0.5; else if `0x14ca97680()` non-null and `w[obj+0x480]==1` radius *= `f[r47+0x14]`, half=`f[r47+0x10]`); cmd 353 to `+0x448` centre `obj+0x48c` (`0x1434f8731`); cmd 356 (`0x1434f8749`); cmd 355 (`0x1434f8789`); then `if b[stack]!=0 || i[obj+0x410] > 10000 (0x2710) || 0x1431524d0(obj)!=0` skip cmd 354, else cmd 354 (`0x1434f87bf`). `b[stack]` = placement-changed/new flag (`0x1434f774b..7758`); `0x1431524d0(obj)` returns `b[obj+0x898] | b[obj+0x899]` (`0x1431524d7..4e7`); `obj+0x410` counter incremented in `0x1434f96a0` (`0x1434f9813 inc dword [rdi+410h]; 0x1434f9819 cmp ...,2710h`) on terrain-cache lookup miss, reset to 0 at `0x1434f7dbd` each update.
- **Tile styles in misc**: cmd 355 handler `0x1422f0850` writes `{x=i[+0], y=i[+4], subtile=b[+8], style=b[+9]}` (12 B; rejects `style>=16`) into 8×8 hash pages (`+0x90`) via `0x14261c190`/`0x14261c2d0`; `0x14261bac0` (called from `0x142592640` at `0x142592773`) maps staging tex (2052×513) and copies each grid's tile tex (D×4 by D, created `0x14afd98e0`, name `BuildGridTileTex`, format fields `0x10001`/`0x2FFFF`/`0x100D0F`).
- **Screen darkening:** handler `0x1422f0210` (case 348) sets `f[misc+0x1b0] = f[arg2]`; sender `0x14a2d6ed0` (wrapper `0x1422db9d0`) also writes `f[misc+0x1b0]` directly when no queue; ctor `0x14ae666be` writes `0.4f`; `0x1425bb0a3..0dc` sets `f[post+0xe80] = (active list non-empty ? misc+0x1b0 : (inactive list non-empty ? misc+0x1b0 : 1.0))`; grid B and A send `1.0f` via cmd 348 (`0x1434f79e0`, `0x1434f85b9`).

### (b) Styles and colours (brief; styles 4..11 focus)

- **Style numbering (PROVEN):** ColorConfig 140577 parser `0x142a9e6d0` (1404 B) reads `GridTileDescription` children by the 15-entry name table `0x1456a2400` (loop `v3 = 0..14`, `0x142a9e8e7 if v13+1 <u 15`): 0 `Blocked_Invisible` (`0x1456a7d88`; absent in XML, default BSS block `0x1474c1fe0`), 1 `Default` (`0x145441810`), 2 `Irrigated_Land`, 3 `IrrigationMissing`, 4 `FreeAreaUsed`, 5 `FreeAreaUsedForest`, 6 `FreeAreaUsedMeadow`, 7 `FreeAreaUsed_Irrigated`, 8 `FreeAreaUsed_IrrigationMissing`, 9 `Trees`, 10 `TreesNotUsable`, 11 `Meadow`, 12 `Blocked_Visible`, 13 `IrrigatedLandPrediction`, 14 `IrrigatedLandFuture`. Each slot 40 B in region block (`FillColor[5]` `+0..+0x13`, `LineColor[5]` `+0x14..+0x27`; slot base `+0x30 + i*40`, block `+0x30..+0x288`; blocks: Meta data+0x4d8, Roman +0x9e0, Celtic +0xee8, Egyptian +0x13f0). `0x1434f3100` sends 15 styles as 48-byte records (cmd 349) to `0x1422f0230`, which builds 64-B records in `misc+0x200` and `0x1426200f0` uploads 15 into `cBuildGridStyles` (max 16).
- **Style selector grid A `0x1434f5c20` (684 B)** returns only `0,1,2,3,13,14`: `0` if terrain-region check fails (`if u8(v1)!=0 return 0`); `13`/`14` from irrigation flags (`0x1434f5a40` fills `b[+a2..a5]`); `b[+a5]!=0 && b[+a4]!=0` → 13 (`0x1434f7c63..c96`); `b[+a3]!=0 && b[+a2]!=0` → 14; inside `0x1434f5c20`: `13` if `obj+0x903 && home_d && b[r8+4]` (`0x1434f5e59`), `14` if `obj+0x902 && home_b && home_a` (`0x1434f5e79`); `2` (`Irrigated_Land`) if `obj+0x901 && home_9 && b[r8]!=0` (`0x1434f5e3b`→`0x1434f5eb5`), or if `obj+0x904 && q[obj+0x8f8] && 0x14304d0f0(q[obj+0x8f8], tile)` (`0x1434f5eac`); `3` (`IrrigationMissing`) if `obj+0x900 && home_9 && b[r8]==0` (`0x1434f5e93`); `1` fallthrough (`0x1434f5ecb`). In `0x1434f70d0`: `if (dil==0 && al==0) style=12` (`0x1434f82b9 mov r13b,0Ch`), else style=al; tile record written `{x=(i[v123]<<3)>>3, y=(i[v123+4]<<3)>>3, subtile=(i[v123+4]>>29), style=r13b}` at `0x1434f8470..8477`.
- **Grid B** (`0x1434f7b42..7cab`): scans cells `i[obj+0x90c]..i[obj+0x914]` × `i[obj+0x908]..i[obj+0x910]` inside radius `sqrt(2)+f[obj+0x924]`, calls `0x1434f5a40`; only 13/14 reach the list, else skipped.
- **Style 12 extras:** fill texture from `GridTileBlockedVisible` region block `+0x288` texture string, `+0x290` UVScale (copied to style-12 record `+0x24` at `0x1434f33ea`), `+0x294` BorderThicknessWS; `0x1434f3100` registers texture `0x14a231b40(world, threadId, id, textureString, 0, 0)` at `0x1434f344d`, render id `0x1434f3456`; `0x1422f0230` resolves type-5 objects to bindless ids (`0x142402e10(...,16,0)`). Shipped defaults `properties.xml` `ColorConfig.BuildColors.GridTileBlockedVisible`: Texture `data/ui/4k/base/_test/test_effect_blockedtiles_seamless_64.png`, UVScale 0.2, BorderThicknessWS 0.15; asset 140577 sets UVScale 1 for all three regions (no Texture override → default, INFERRED merge).
- **Colours:** fill/line from `ColorConfig BuildColors.<Roman|Celtic|Egyptian>.GridTileDescription.<name>` **[Job 173, confirmed 2026-12-29: style selector/Blocked_Visible 12 at `0x1434f82b9`, grid radius, colours, `ValidBorderRectColor +0x298` and `InvalidBorderRectColor +0x2ac` re-read and hold; see "Job 173".]** (5 accessibility modes selected by `i[0x14746f640]`, divide 255; gamma 2.2 in `0x1426200f0` at `0x1426202c6..37d` fill and `0x14262050c..54a` border). Example Roman: Default fill `1011508051`, line `-2101691718`; Blocked_Visible fill/line `-5552570` (None), `-16731905` (Deut), `-7722013` (Prot); FreeAreaUsed fill `1691801302`, line `-8355712`. Grid border colour = `BuildColors.<Region>.BorderColor` (e.g. Roman `-856953877`), thickness `BorderThickness` 0.5 ×2 border / ×1 line; `GridExtensionLinesColor` `-1762923541` + `GridExtensionLinesThickness` 1.5 separate (block `+0x00/+0x14`). Other region offsets: `+0x298 ValidBorderRectColor`, `+0x2ac InvalidBorderRectColor` (Roman None `-1595180997`), `+0x2c0 InvalidObjectBaseColor` (`-926920627`), `+0x2d4..+0x504 GradientRadius`, `+0x504 GradientErrorConeDegrees`. GridHighlight colours are effect constants in `misc.fx:1267,1275` (`psGridFlash(float3(0.4,0.6,1.0),1.0)`, `psGridHighlight(float3(0.45,0.65,1.0))`), height 4.9 VS, `z -= 0.001`, `sbGridHighlight`: `ZEnable=TRUE, ZWriteEnable=FALSE`, `RTT_DEFAULT_ADDITIVE_ALPHA_BLEND_STATES`, stencil REPLACE ref `NO_POST_COLORIZATION_STENCIL_REF | NO_TEMPORAL_RESOLUTION_STENCIL_REF` = `0x10|0x20 = 0x30`.
- **Style table reload sources:** `0x1434f3100` callers: `0x14314c150` (slot 13; also resets ghost `0x1434f3650(buildObj,0)`, reads asset 142880), `0x14314ede0` (reload after state change), `0x1434f9e00` (callback ids 80850/80851 `0x13bd2/0x13bd3`), `0x14f8f9eb0` (init/create); mode `i[0x14746f640]` BSS.

### Whole formulas

- **GridHighlight life:** `progress_{t+1} = progress_t + float(u32(engine[0x324])) / 2500.0`; keep iff `progress_{t+1} <= 1.0` (`!(t1 > 1)`); initial `progress=0.0`; batch `n = min(5, entries_left)`; 16 B per entry; 5 entries × 16 B = 80 B.
- **Build-grid style colour:** `styleIndex = style` (0..14, `<16` else dropped); `fill.rgb = pow(fillRGBA_srgb.rgb, 2.2)` (`0x1426202c6..37d`), `fill.a = a`; `border.rgb = pow(border_srgb.rgb, 2.2)`, `border.a = a` (`0x14262050c..54a`); pixel `Color = input.Color * textureComposite`; fade: if `FadeEnd>0`: `d = length(CenterToPos)`; if `FadeStart==FadeEnd`: `alpha *= (d>FadeStart ? 0 : 1)`; else `alpha *= saturate((d-FadeEnd)/(FadeStart-FadeEnd))` (`misc.fx:950-964`); `rgb *= GetUnshadedExposureFactor()`.
- **Grid border thickness:** `cBuildGridBorderThickness = f[record+0x10] / 1080.0`, `cBuildGridLineThickness = f[record+0x14] / 1080.0` (`0x14262055d..`, 1080 at `0x1463245cc`); GS multiplies by clip-space `pos.w / cUpscaleFactor`. Grid A: `border = 2 * BorderThickness`, `line = BorderThickness`; fallback 3.0/1.0; grid B fixed 1.5/1.0.
- **Tile instance packing `0x14261c0d0`:** `origin = (float(int(cx-r)), float(int(cy-r)))`, `frac = (cx - int(cx-r), cy - int(cy-r))`, `P = int(2r)+1 = -int(r * -2)+1` (radius clamped `min(256, r)`), `[0]=(origin, frac)`, `[1]=(r, P, fadeStart, fadeEnd)`, `TexOffset = ((P + mod(int(cx-r), P)) % P, (P + mod(int(cy-r), P)) % P)`.
- **Style selection (grid A):** `s = 0x1434f5c20(...)`; `style = (dil != 0 || s != 0) ? s : 12`.
- **Diagonal:** `cIsDiagonal = (b[player+0x4b] != 0) AND (u8(diagFlag(obj/building)) != 0) AND (u16(mode(manager+0x78)) != 1)`; grid B always 0.

### Address / byte table (what · viewer today · finds again)

| addr / bytes | what code does | viewer today | finds again |
|---|---|---|---|
| `0x1422f0a20` 111 B | appends 16-B `{x,z,scale,0}` to `misc+0xf0` at back (grow `0x140391cb0`); `progress=0` | not used | stores `f[arg2]`, `f[arg2+8]`, `farg3`, `i[+0xc]=0`, `+0x10` advance |
| `0x1422c8d0c` call in `0x1422c0ae0` | case 359 of lane-7 command switch calls `0x1422f0a20`; payload helpers `0x142332ec0` (pos) / `0x142332e00` (scale) | not used | jump table 349..359; call at `0x1422c8d0c` (`e8 0f 7d 02 00` bytes at `0x1422c8d08`) |
| `0x1422c89f2` | case 348 → `0x1422f0210` sets `misc+0x1b0 = f[arg2]` | not used | case 348; `mov [q[0x1472e72c0]+1b0h]` at `0x1422f021b` |
| `0x1425926e7..71d` | progress `+= u32(engine[0x324])/2500`; remove if `>1` (swap with last) | not used | 2500 imm `0x146324604`; engine `0x14746f0c8`; `f[..+0xc]` |
| `0x14261e710` 947 B | GridHighlight draw: list check, tech 0 at `0x14261e82d`, batch ≤5 at `0x14261e8c4`, 80 B upload `0x14261e91f`, draw `vt23(4,0,count,0,0)` | not used | `0x14261e736` list checks; immediates 5/80; tech 0 call |
| `0x14261cc10` 263 B | pass-5 body: guard bit24 `0x14261cc32`; order `f5f0`→`f7b0/f1b0(3..6)`→`200f0` BuildGrid→`d710`→`edc0` Route | not used | thunk bytes `0x1422aec50 e9 bb df 36 00` |
| `0x1422ada24..ada44` | pass 4 register: name `0x145565d38`, callback `0x1422aea90`, mgr 34 (`r8b=22h`), pass 4 (`dl=4`), call `0x1422b5170` | not used | `lea rax,[0x145565d38]`, `r8b=22h`, `dl=4` |
| `0x1422aeab2` | pass-4 bit-24 gate `engine[0x218]&~engine[0x21c]` bit 24 | not used | bytes `8B 90 1C 02 00 00 F7 D2 23 90 18 02 00 00` + `>>24` |
| `0x1422aea90` 68 B | pass-4 body: `0x14261ead0`→`0x14261e240`→`0x14261e710` at `0x1422aeac9` | not used | calls at `0x1422aeab4/abc/ac9` |
| `0x1422added..ade0d` | pass 5 register "Misc (Arrows etc.)" `0x1455660f0`, `0x1422aec50`, mgr 34, pass 5 | not used | `dl=5`, `r8b=22h`, name |
| `0x1422addc8..adde8` | pass 5 "Gradient Circles" mgr 48 (`0x30`), callback `0x1422aec40` before Misc | not used | name `0x145566108`, `r8b=30h` |
| `0x142a9e6d0` 1404 B | parses `BuildColors.<Region>` into 0x508-B block: 15 `GridTileDescription` slots (`0x142a9e8e7 <u 15`), names table `0x1456a2400`, Fill/Line 20 B (`0x142a9e7f9/80c`) | not used | calls `0x142a9e210` (`FillColor`/`LineColor`), table loop |
| `0x1456a2400` 15 ptrs | style name table (Blocked_Invisible … IrrigatedLandFuture); strings e.g. `0x1456a7d88`, `0x145441810` | not used | 15 qwords |
| `0x1434f3100` 1357 B | reads ColorConfig 140577 (`vt3(...,140577,0)` at `0x1434f31e3`), region `(GetRegionGUID+1)*1288` + mode, builds 15×48-B styles, cmd 349 (direct `0x1422f0230` at `0x1434f3594`), style-12 tex/uvScale (`0x1434f33db..3456`) | not used | imm `140577`; `imul rcx,rax,142h`; `/64` at `0x14262028b` |
| `0x1434f5c20` 684 B | style selector grid A; returns only 0,1,2,3,13,14 | not used | returns `al=0` `0x1434f5e19`, 13/14 `0x1434f5e59/5e79`, 2 `0x1434f5eb5`, 3 `0x1434f5e93`, 1 `0x1434f5ecb` |
| `0x1434f5a40` 468 B | fills irrigation flags `b[arg2+a2..a5]`, reads `obj+0x900/+0x901/+0x903/+0x928/+0x40/+0x44` | not used | calls `0x142c9c140`/`0x142c9c190`, `0x14304d0f0` |
| `0x1434f96a0` 454 B | terrain lookup cache; increments `obj+0x410`, caps `2710h` at `0x1434f9819` | not used | `inc dword [rdi+410h]`, `cmp ...,2710h` |
| `0x1431524d0` 24 B | returns `b[obj+0x898] \| b[obj+0x899]` | not used | bytes `0x1431524d7..e7` |
| `0x1434f70d0` 6120 B | build-mode per-frame update: gates, cmd 352 grid A (`0x1434f79c6`), 348 lane 7 (`0x1434f79e0`), grid B (`0x1434f85fc/8614/8654/866c`), grid A (`0x1434f8731/8749/8789/87bf`) | not used | calls `0x1422dbf00/dc330/dc1c0/dc0d0`, `0x14a2de170`, offsets `+0x448/+0x44c/+0x418/+0x430/+0x410` |
| `0x14a2de170` 321 B | cmd 352 sender (wrapper `0x1422dbdc0`): serialize grid id + 0x1c-B struct | not used | `vt6(t2,352)` `BA 60 01 00 00` at `0x14a2de1d3`; `0x14a3ac8b0` copies 0x1c B |
| `0x14a2d6ed0` 265 B | cmd 348 sender (wrapper `0x1422db9d0`): sets `misc+0x1b0` | not used | `vt6,348` and store `+0x1b0` |
| `0x14f8f9eb0` 785 B | creates 2 grid ids (`+0x448/+0x44c`), cmds 350 ×2, 352 grid B (white 1.5/1.0/straight), callbacks | not used | `i[arg1+0x448]`, `i[arg1+0x44c]`, `0x148221270`, constants `0x1463273a0`/`0x146323dcc` |
| `0x14f8ed0c0` 436 B | build-mode ctor: zero lists, `qword[+0x448]=-1`, `+0x450=arg2`, calls `0x1434f9910(+0x480)` | not used | `mov qword [rcx+448h], -1` at `0x14f8ed209` |
| `0x14314bda0` 944 B | manager update slot 0 calls `0x1434f70d0(q[arg1+0xe8], arg2)` at `0x14314bf9f` | not used | vtable `0x145716230` slot 0 |
| `0x1422f06a0` 299 B | cmd 353 handler: updates/creates grid record via `0x14afd98e0(v3, centre, min(256,farg4), fadeStart, fadeEnd, active)`; `min(256)` at `0x1422f07aa` | not used | call `0x1422f07aa`; `256` `0x146324548` |
| `0x1422f0850` 352 B | cmd 355 handler: writes 12-B `{x,y,subtile,style}` into 8×8 pages (style byte `+9`, reject `>=16` at `0x1422f08d3`) | not used | `b[v1]>=16`; `0x14261c190`/`0x14b06c0d0` |
| `0x1422f07d0` 124 B | cmd 354 handler: active list `misc+0x218` if `b[+0x30]!=0` else inactive `misc+0x230` | not used | `0x1422f0828`, `0x1422f0842` |
| `0x1426200f0` 3798 B | BuildGrid entry: guards; tech 7 active (`0x14262047f`), tech 8 inactive (`0x1426208a0`); uploads 2864 B `+0x1218`; style fill/border gamma 2.2; thickness `/1080`; `cIsDiagonal` from `b[rec+0x18]` at `0x142620583` | not used | `48 8B 35 B1 71 CC 04` (`mov rsi,[0x1472e72c0]`), `mov edx,7/8`, `vdivss 1080` |

**Leads confirmed / WRONG (2026-12-29):** Job 113 "when the grid is sent" now PROVEN (gates and per-frame commands above); "all of GridHighlight" now PROVEN (writer/case 359/life/draw); "which of `+0x448/+0x44c` is straight/slanted" PROVEN: `+0x448` grid A gets per-frame 352 with `diagonal=v21` (can be slanted), `+0x44c` grid B gets one 352 at creation with diagonal 0 (always straight, white 1.5/1.0); `0x1431524d0` = `b[obj+0x898] | b[obj+0x899]`; `+0x410` = terrain-miss counter threshold 10000; Job 113 "AccountSetting BuildGrid 0x143abc180 VM binding, renderer never reads it" stands (not re-read this pass); "styles from ColorConfig 140577 via `0x1422f0230` from `0x1434f3100`" confirmed plus exact 15-name order from table `0x1456a2400`; **new: nobody in readable x86 gives styles 4..11 to BuildGrid tiles** (`0x1434f5c20` returns only {0,1,2,3,13,14}, grid B only 13/14). **UNKNOWN:** sender of command 359 (who triggers GridHighlight, gameplay condition); gameplay meaning of diagonal gate fields `b[player+0x4b]`, `v19` source, `u16(0x14d310160(...))` 0/1/2; `dil` flag that keeps style 0 instead of 12 and who sets `+0x898/+0x899`; runtime defaults of BSS block `0x1474c1fe0`; exact DXGI format of `BuildGridTileTex` (descriptor `0x10001/0x2FFFF/0x100D0F`); reader/effect of `GradientRadius` (likely pass-5 Gradient Circles, not traced); **[Job 174, answered 2026-12-29: reader/consumer proven: 0x143186870 builds 112-B GradientCircleDesc from ColorConfig 140577 BuildColors.<Region>.GradientRadius[type][mode]; drawn by pass-5 manager 0x1472e72b8 / 0x14250b5b0 via gradient_circle.fx; see "Job 174".]** script/protected path that could send cmd 355 with styles 4..11; whether scripts suppress the grid when AccountSetting `BuildGrid` is off.


> **Job 210, 2026-12-30 (confirmed/corrected, see "Job 210"):** ColorConfig 140577 has only Roman/Celtic/Egyptian; Egyptian BorderColor `0xFFEBEBEB`/BorderThickness 0.65 vs Roman/Celtic `0xCCEBEBEB`/0.5; grid B radius `R`, fadeStart `0.5R`, fadeEnd `R−1`; border-rect style records 0x4C bytes in 0x50 blocks at `CBuildModeObject+0xF8+0x50k`; `InvalidObjectBaseColor` values identical across the three regions (None/Trit/HighContrast `0xC8C0504D`, Deut `0xC80084FF`, Prot `0xC88A2BE3`).
## Job 125 (Anno 117, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `ghost.fx`/`constants_ghost.fxh`/`functions_model.fxh`/`assets.xml`): the look of an object in the player's hand while it is placed — PROVEN unless marked

**Read again by `checks` in today's exe, confirmed 2026-12-29:** the driver `0x143508d70` whole (both flags, the base colour of asset 140577 with
its index, the pulse of 750 ms, the colours of status 0 to 4); its call at `0x143506709`; the packing `0x1500794c0` with the sentinel; in
`0x14375b1c0` how `+0x2d & 2`, `+0x2e & 4`, `+0x2d & 8` and the override become the record's bits 7, 24, 19 and 31; the choice of the kind
`0x1424bbd80` (0, 15, and back to 21 when `record+0x44` has no bit 2 or the colour no alpha); `0x1424b4630` (kinds 0 and 15 leave the normal list).
Added: bit 19 also comes from the object's own data (`0x14375b2e2`: bit 5 of `+0xB4`), without the blueprint flag. **Not read again, so leads:**
how the errors become the status 0 to 4, the callers, `0x14257aff0`, everything about `ghost.fx`, and the colours in assets.xml.

**Short answer.** (a) Every placement preview is a real `CGameObject` (StateBits 8/10, `0x143505b00`) whose CPropertyMesh (component 403) is steered by **`0x143508d70(obj, blueprintFlag, status, tileLists)`** (called via `0x1435066e0`). **[Job 173, confirmed 2026-12-29: preview `0x143505b00` StateBits 8/10, `0x143508d70` tint driver, status 0..4, 750 ms pulse, `InvalidObjectBaseColor` values, `0x14375b1c0` record flags, `0x1424bbd80` kinds 0/15/21, `node+0x50 bit21` clear, `ghost.fx` formulas re-read and hold; see ANNO117-OBJECT-CONDITION-BITS.md "Job 173".]** Two independent inputs: a **blueprint flag** (`arg2`) setting `Mesh+0x2d bit3` → record bit 19 → ghost kind **15** = **BluePrintBody (18) + BluePrintLines (20)**; and a **status 0..4** from the placement error mask (0 refused, 1/2/3 warning variants, 4 allowed). Status 0..3 writes a colour override into CPropertyMesh visual state `+0x48`, which `0x14375b1c0` turns into record flag bit 31 + colour1=colour2; status 4 clears the override to sentinel `0x00FF00FF` (colours stay `0xFFFFFFFF`, bit31 clear). Kind selection `0x1424bbd80`: record bit 7 (`0x80`, from `Mesh+0x2d & 2`) → kind **0** = **GhostSolid (0) + GhostLines (1)**; record bit 19 → kind **15**; otherwise kind stays **21** (no ghost.fx at all). `0x143508d70` never touches `Mesh+0x2d bit1`; no readable-code writer of that bit exists (CPropertyMesh class slots 2/3 `0x145751c48+0x10/+0x18` are protected `0x14d31b720`/`0x14d31c290`). So a plain refused/warning preview gets its red/pulsing look via kind 0 (GhostSolid+GhostLines in override colour) **only if** that ghost bit is set (INFERRED; same design as Anno 1800 `comp+0x28 & 0x40`); with blueprint flag it is kind 15 in same colour; allowed clears colour (white `0xFFFFFFFF`) and is kind 0 white or kind 21 plain model depending on that unknown bit. Exact writer of `Mesh+0x2d bit1` stays **UNKNOWN** (protected). (b) Base colour for status 0..3 is **not** a code constant: `ColorConfig` asset **140577** > `BuildColors.<Region>.InvalidObjectBaseColor[mode]` (`+0x798 + (region*322 + mode)*4`, region 0 Meta/1 Roman/2 Celtic/3 Egyptian from `0x142eb2600`, mode 0..4 from `i[0x14746f640]`): None/Tritanopia/HighContrast `-926920627` = **0xC8C0504D** (A 0.784, R 0.753, G 0.314, B 0.302 — red), Deuteranopia `-939490049` = 0xC80084FF, Protanopia `-930468893` = 0xC88A2BE3 (same all three regions). Status 0 uses it as is; 1/2/3 replace G,B (1 also R) by a 750 ms sine pulse (formulas below). Then record → node+0x8c → GhostParam3.x; shaders use it (`BluePrintLines` RGB ×6 etc; `BluePrintBody` only alpha; `GhostSolid` RGB ×2 with rim; `GhostLines` RGB ×2 with sparkle/cloud). No literal colour constants exist besides default white `0xFFFFFFFF` and magenta sentinel `0x00FF00FF`. (c) No opaque/solid building model is drawn under kind 0/15: `0x1424bbd80` clears `node+0x50 bit21 (0x200000)` for kind 0 and 15 (`0x1424bbd90`/`0x1424bbda8`) and only default kind 21 sets it (`0x1424bbf13 bts ecx,15h`); `0x1424b45f0` uses that bit to put the node on the normal draw list (`0x1424b46b2`) vs ghost-request path. For **GhostSolid** the mesh only lays depth (`sbGhostDepth`, colour write off) and draws a rim-lit body of light (no texture); for **BluePrintBody** the building's own mesh/diffuse texture is drawn translucent (alpha = tex.a·colour.a, no RGB tint, `sbGhostSolid` ZWrite off, no earlier depth pass — Ghost Transparent pass only). GhostLines are drawn after body (`sbGhostLines2`, ZWrite on). If preview is kind 21 (unknown ghost bit not set) the solid model is drawn normally and no ghost.fx technique is used. **Viewer today:** `rust/files/src/plans.rs:41–43,153` keeps `held=None` for Anno 117; `rust/app/src/planned.rs:54,148,213` only plays `Look::Held` when `rules.held.is_some()` (never 117); `rust/render/src/planned.rs:21–22` `Look::Held` is Anno 1800's GhostSolid+GhostLines only. Nothing reads `InvalidObjectBaseColor`, `0x143508d70`, kinds 0/15 for placing, or the 750 ms pulse.

### (a) Driver and kind/technique selection

- **Preview object** `0x143505b00` (1882 B; called from `0x143502da0`, `0x143505080`, `0x14351b640`): real object via factory `0x14e35edf0` with StateBits **8** (`0x143505e39 C7 44 24 38 08 00 00 00`, bytes at `0x143505e35`: `89 44 24 40 c7 44 24 38 08 00 00 00 c5 fa 11 74`), shown as state 10 (Visible|BuildMode) or 8 via `0x14337f830(obj,(u8(r13)^1)*2+8,0)` at `0x143506175`; Mesh component 403 gets `0x150074f60(mesh,1)` at `0x143505fad` (sets `Mesh+0x2c bit3`, ghost/fade state 4; calls `0x1500668f0(mesh,0)` record rebuild → `0x14375b1c0` → `0x15006e7c0`, `0x143705ad0(comp339,1)` and component 733 branch). Record flag 0x20000 from StateBits bit3 (`0x14375b295 C1 E9 03 F6 C1 01 74 06 0F BA EA 11 89 17`) → `0x1424b4110` mask `0x221a7fa0` hits → `node+0x118 |= 0x40` drawn-anew path `0x1425d7990` → `0x1424b4700`.
- **`0x1435066e0(obj, blueprintFlag, status, buildObj+0x238, …)` (686 B)** → `0x143508d70` at `0x143506709` (`e8 62 26 00 00` = call 0x143508d70); callers `0x143502da0` (0x1435044bc), `0x143505080` (0x143505625/0x143505655: `r3` = preview object, `b[arg2]` = placement-record blueprint byte), `0x14351b640` (0x14351c35b: `b[v14+0x18]`).
- **Status enum 0..4 from error mask** (inline in `0x143502da0` at `0x1435043d6..0x14350449d`; packed into `0x14f92da30(&flags)` at `0x143505607`, `0x14351c346`, `0x14351d7a9`; obfuscated 11417 B function `0x14f92cca7`, returns same enum):
  - `0` refused: any hard error bit (bits 4,0x40,0x20,8,9,11,12,13,0x10,18,14,15,16,17,8,20,21,22,23; or bit1 0x2 without bit10) → `v125=0` (`0x143504498`);
  - `2`: bit1 (0x2) AND bit10 (0x400) set (`0x1435043d6..dc`);
  - `1`: no hard error, bit10 (0x400) or bit31 (sign) set (`0x143504471..48d`);
  - `3`: no hard error, bit19 (0x80000) set (`0x14350447b..485`);
  - `4`: allowed (no error bits, `0x143504485`).
- **`0x143508d70` (1062 B) effects:** **[Job 242, confirmed 2026-12-31 + refute fix: called via `0x1435066e0` (held preview; sites `0x143506709`/`0x14350689b`) and from copy/stamp finalization `0x14351b640` (direct call `0x14351d7b8`; `0x14351c35b` calls wrapper `0x1435066e0`); NOT called by `0x143150c30` auto-blueprint commit (`0x14375b1c0` defaults colours -1 = white; `0x14375b1c0` bit 5 → record bit 19 → `0x1424bbd80` kind 15 → `0x14257adb0` techniques 18 then 20; colour override requires `Mesh+0x2e` bit 3 and `visualState+0x48 != 0x00FF00FF`, setter UNKNOWN/protected). Refute fix: shader body names/formulas (BluePrintBody/BluePrintLines, untinted/alpha, lines white) are from Job 210 check 2026-12-30, NOT re-read today; see ground-water-and-placement.md Job 242.]**
  - `arg2` blueprint flag → `Mesh+0x2d` bit3: `0x143508e0d 0F B6 50 2D` … `0x143508e2c 88 50 2D` `b=(b&0xF7)|arg2*8` (bytes at `0x143508e0a`: `c0 74 29 0f b6 50 2d 0f b6 ca c0 e9`); if changed `0x14375abc0→0x1500668f0(host,1)`. In `0x14375b1c0` (`0x14375b2f7` tests `+0x2d&8`, `0x14375b343–347 bts edx,13h`) → record flag **bit 19 = 0x80000** → `0x1424bbd80` (`0x1424bbda2/da6 bb ecx,13h; 0x1424bbdb0 41 C6 41 6C 0F`) → **kind 15** → `0x14257adb0` kind 15 appends technique **18 BluePrintBody** and **20 BluePrintLines**.
  - `status == 0` → `Mesh+0x2e` bit2 (0x04): `0x143508e80 41 0F B6 4E 2E` … `0x143508e9e cmp al,dl` / `0x143508ea2 80 E1 FB` … `0x143508eac 41 88 4E 2E` (bytes at `0x143508e7c`: `50 54 26 fd 41 0f b6 4e 2e 85 f6 c5 fa 58 05 21`). In `0x14375b1c0` (`0x14375b2bb f6 43 2e 04`, `0x14375b2c1 0f ba ea 18`, `0x14375b2c5 89 17`) → record flag **bit 24 = 0x1000000** (= NoTerrainAdapt: model `Data.y bit7` `GetNoTerrainAdapt` `functions_model.fxh:140`; ghost `GhostParam3.y bit22` `0x14257b55a–569`). Not a look selector.
  - status 0..3 colour override: float4 → `0x1500794c0` (`0x14375c9b0`, call at `0x14350904c e8 5f 39 25` → 0x14375c9b0? bytes verify `0x14350904c`) writes `CPropertyMesh visualState+0x48` (0xAARRGGBB) and refreshes record (`0x1500668f0(comp,1)`); status 4: `0x143508fa4 call 0x14375ca60→0x15007d550` resets `state+0x48 = 0x00FF00FF`; before it, if component **448 (0x1C0)** exists (`0x143508f7c BA C0 01 00 00` … `FF 50 10`) calls `0x140bc4a20` + `0x142d17420(obj,obj,1)` (`0x143508f9c`) which calls `0x150074f60(mesh,1)`, `0x14375c720(mesh, ColorConfig+0x344 colour, 1, 0)`, sets `Mesh+0x2c` bit5, `Mesh+0x32=0xFF`, state → `0x1500668f0`.
  - rects appended by `0x1431b0180(v8*24 + buildObj+0x238, &rect)` at `0x143509161` (bytes verify `0x143509161 e8 1a 70 ca ff` → 0x1431b0180): four 16-byte-rect vectors, index **0** allowed straight, **1** colour-override (status 0..3) straight, **2** allowed slanted, **3** override slanted (`v4 = 1` if status 0..3; slanted test at `0x1435090a7`).
- **`0x14375b1c0` → record flags:** `0x14375b2af F6 43 2D 02 test [rbx+2Dh],2` (bytes at `0x14375b2ab`: `ea 0f 89 17 f6 43 2d 02 74 06 0f ba`) → `0x14375b2b5 0F BA EA 07 89 17 bts edx,7` = **record bit 7 (0x80)**; override colour present (`state+0x48 != 0xff00ff`, `+0x2e&8`): `0x14375b3e6 81 0F 00 00 00 80 or dword [rdi],80000000h` (bytes at `0x14375b3e2`: `48 48 74 38 81 0f 00 00 00 80 48 8b`) (**bit 31**) + `0x14375b3ec..41b` copies `state+0x48` into colour1 and colour2; default colours `-1` = `0xFFFFFFFF`. Other fields: bit17 from StateBits>>3, bit19 from StateBits>>5, bit6 0x40 unless `(Mesh+0x2c&0x28)==0x28` and Visible, bit15 0x8000 (`+0x2d&0x10`), bit24 0x1000000 (`+0x2e&4`), bit27 0x8000000 (`+0x2c&0x40`), bit18 0x40000 (`+0x2c&0x10`), bit12 0x1000, bit10 0x400.
- **`0x1424bbd80(node, record, &colour1)` (625 B):** `0x1424bbd8e 79 12 jns` (bit7 of record+0x38) → `0x1424bbd98 b[node+0x6c]=0` (**kind 0**), clears node+0x50 bit21 (`0x1424bbd90 and [r9+50h],0FFDFFFFFh`); else `0x1424bbda2/da6` bit19 → `0x1424bbdb0 b=0Fh` (**kind 15**), clears bit21; default kind stays 21 (set at `0x1424b412d b[arg1+0x6c]=21`), sets bit21 at `0x1424bbf13 bts ecx,15h` (bytes `0x1424bbf0f`: `41 8b 49 50 0f ba e9 15`); after kind: `0x1424bbf4c f6 42 44 04 test byte [rdx+44h],4` / `0x1424bbf57..f61` (`record+0x37`, colour2 alpha) force kind 21 if record draw flag bit2 clear or colour alpha 0. No test of record bit 24 or 31 chooses a kind.
- **After kind:** `0x1424b441b 89 83 8C 00 00 00` node+0x8c = record+0x34 (colour2); `0x1424b4429..4451`: kind != 21 or record flags & `0x221A7FA0` → `or dword [rdi+118h],40h` (drawn anew) → `0x1424b4700`; there if kind != 21 → `0x14257a8d0` → `0x14257adb0` kind→techniques (0→{0,1}, 15→{18,20}) → `0x14257af80` appends 40-B instance (node ptr first) → ghost manager `0x142579b80` → `0x14257aff0` packs GhostParams.
- **Colour into shader:** `0x14257aff0`: `0x14257b06c 8B 86 8C 00 00 00 mov eax,[rsi+8Ch]` (bytes at `0x14257b064`: `c5 78 29 a0 58 ff ff ff 8b 86 8c 00`) → `0x14257b588 C4 C1 7A 11 47 30 vmovss [r15+30h],xmm0` (bytes at `0x14257b584`: `41 89 47 3c c4 c1 7a 11 47 30`) = **GhostParam3.x** (`GetGhostColor(instanceID)=UintToColor(GhostParam3.x)`). For kinds in mask `0x75C06` (bits 1,2,10,11,12,14,16,17,18 — not 0, not 15) colour is taken from `i[r9+0x30]` (`0x14257b467`).
- **Shipped `ghost.fx` (117, read today):** `BluePrintBody` line 2731: `sbGhostSolid`, `vsGhost(0,0,0,NONE)`, `psDiffuse()` (line 1749: sRGB diffuse, `alpha=diffuse.a*ghostColor.a`, `clip(alpha-0.01)`, RGB not tinted (`//diffuse.rgb *=`), `PbrLighting` albedo=diffuse.rgb gloss 0.1 metal 0, premultiply); `BluePrintLines` line 2763: LineList, `vsGhost(0.0004,0,0,NONE)`, `gsGhostLines2(3.5)`, `psGhostLines(true,false,6.0,0.0,0.25)` (line 2775), `sbGhostLines2`. `GhostSolid` line 2278: p0 `sbGhostDepth`+`psGhostDepth(false)`; p1 `sbGhostSolid`+`psGhostSolid(GetGhostColor,0.2,false,true,false,0,0,false)` (line 331: rgb=color*2; edge=1−dot(normalize(cam−pos),normalize(n)); rim=Pow4(edge); rim=rim*(1−minAlpha)+minAlpha (0.2); rim*=cloud*0.05+0.03; a*=color.a*rim; premultiply). `GhostLines` line 2301: `psGhostLines(false,false,2.0,1.0,1.0)` (117 differs from BluePrint/Anno 1800: no flash, glow 2, sparkle 1, alpha 1): a=colour.a, clip(a−0.01), rgb=colour.rgb*2; sparkle=|frac(0.1t+phase)*2−1|^32·amp, rgb*=1+sparkle*128; cloud*0.5+0.5; premultiply. `psGhostLines` also has `GhostFlash(PositionWS)=AbsPow(sin((x+y+z)*0.1+t*0.8)*0.5+0.5,200)` (addFlash only) and `GetCloudNoise=(sin(t+x*2)*0.5+0.5)*(sin(t+y*1.17)*0.5+0.5)`. Technique order/registration from job 111 unchanged.
- **ColorConfig readers used by ghost/build colours:** `0x142aa6190` (5835 B full ColorConfig: TextColors, SlotGhostColor, QuestOutlineColor, ItemRarityColors, BuildColors `0x142a9e6d0`, SelectionCircleColors, MeshGraphColors `0x142aa2080`/`0x142aa2910`→`0x142aa17c0`, ColorBlindnessNames) and `0x142aa50c0` (1583 B TextColors/SlotGhostColor). `0x142aa17c0` (433 B) MeshGraphColors EdgeTintColors: `BlueprintColor +8`, `InvalidColor +0x1c`, `DestroyColor +0x30`, `UpgradeColor +0x44`, `MoveColor +0x58`, `CopyColor +0x6c`, `DowngradeColor +0x80`, `SkinHoverColor +0x94`, `SkinSelectionColor +0xa8` (not the placing ghost; used for mesh graph edges). BuildColors region block fields from job 117 parser: `+0x298 ValidBorderRectColor`, `+0x2ac InvalidBorderRectColor`, `+0x2c0 InvalidObjectBaseColor` (e.g. Roman InvalidObjectBaseColor None = -926920627).

**WRONG, 2027-01-01 by drawing (Codex Astra, Extra High):** the `0x75C06` statement in
the preceding **Colour into shader** bullet indexed the technique-group byte,
not the ghost kind or technique id. The writer tests
`((0x75C06 >> group) & 1) != 0` and uses `[entry+0x30] when a matching entry exists` on that branch;
groups 0 and 15 (techniques 0/1 and 18/20) use the default `node+0x8c`.
The alternate colour comes from a list entry. See the D319 correction below and the earlier
writer-colour re-read above.

### (b) Colours, constants, formulas whole

**D319 correction — WRONG, 2027-01-01 by drawing (Codex Astra, Extra High).** Earlier
references to the fourth argument as the alternate colour pointer confuse an
incoming scalar with a later use of register r9. Installed Anno117.exe, 390386168
bytes, 2026-12-10. Both search patterns below have one hit.

1. **PROVEN.** The only direct caller of `0x14257aff0` is `0x142579b80`.
   Find `44 8B 4B 34 4C 8B C6 49 8B 96 C8 02 00 00` at `0x142579e93`.
   At `0x142579ea1` it masks the dword at record +0x34 with 0x7fff and
   passes that integer as argument four at `0x142579eb7`. The writer saves
   only its low dword at `0x14257aff3`.
2. **PROVEN, alternate branch.** Starting with the node loaded from argument
   three at `0x14257b00f`, the code at `0x14257b1ec..0x14257b205` follows
   +8 links until virtual slot 1 returns 9. It assumes this succeeds. The list
   head is that object's address +0x30. Find `4C 8B 0B 4C 3B CB 74 14` at
   `0x14257b213`. This overwrites r9 with the first entry. Follow each
   entry's +0 link until the head or a zero dword at entry +0x10. An empty
   list, exhausted list or null selected entry goes to `0x14257b22f`, away
   from the alternate load. The group mask alone does not select this colour.
3. **PROVEN, selected entry.** The intervening call at `0x14257b430`
   (`E8 9B F8 13 00`) invokes `0x1426bacd0`, which calls `0x142349dc0`
   at `0x1426badec`. Neither writes r9 in this build. The alternate dword
   at `0x14257b467` (`41 8B 41 30`) therefore comes from entry +0x30.
   It is staged at `0x14257b470`. This corrects the source references below.

**Viewer MISSING.** No use in rust/render for this branch. The entry producer,
meaning of the zero discriminator, no-match techniques, activation and final
material pass remain UNKNOWN. No viewer run.

**D319 follow-up, drawing (Codex Astra, Extra High), confirmed 2027-01-01.**
One PROVEN producer of the matching record in Anno 117 is the visual-state
writer. This narrows the preceding UNKNOWN. The constructor at `0x1426992a0`
installs table `0x1455913e0` at `0x1426992ec..30a` (find
`48 8D 05 ED 80 EF 02`). Slot 1 points to `0x14050c810`, which returns 9
(`B8 09 00 00 00 C3`). This class satisfies the ancestor test above.

1. Find the writer `0x1424d2030` by the unique sequence
   `8B 85 D8 00 00 00 89 47 30 48 85 FF` at `0x1424d2212`.
   For node argument 1 it scans the circular list at node +0x30
   (`0x1424d20c2..20df`). It unlinks the first entry with dword +0x10
   equal to zero and clears its two links (`0x1424d20e3..20f5`).
2. On taking a record from the pool (`0x1424d2159..217c`), both paths
   set dword +0x10 to zero. A null next pointer is already zero and the
   other path clears eax. The state is a separate byte at +0x18 copied
   from argument 2 (`0x1424d209e`, `0x1424d21e4`). Thus the test at
   `0x14257b220` accepts this record type regardless of that state byte.
3. The initial all-ones dword at +0x30 (`0x1424d2196`) is overwritten
   unconditionally with the low 32 bits of argument 6 (`0x1424d2212..2218`).
   The record goes at the front (`0x1424d2220..2230`). If this is the
   ancestor and no intervening change occurs, this is the dword read at
   `0x14257b467`. One direct caller, `0x142349570`, passes node pointer
   +8, state byte +0x10 and colour dword +0x28 of its input record
   (`0x142349574..95a6`, find `8B 42 28 89 44 24 28` before the call).

Viewer MISSING in rust/render. UNKNOWN which upstream request activates
the ghost branch, how each caller chooses the colour, intervening updates,
other producers and final pass. No constant tint follows from the pool
initializer. No viewer or other-game change.

**D319 request producer, drawing (Codex Astra, Extra High), confirmed 2027-01-01.**
PROVEN for a valid node reaching the dispatch in `0x14a358850` (protected
part). Find `8B 84 24 B0 00 00 00 89 44 24 60 48 89 4C 24 40` at
`0x14a358936` (protected part, one hit). Both paths take the low dword of
argument 7, at rsp +0xb0 following the 0x78 stack allocation.

1. If bit 9 of node dword +0x44 is set (load at +0x54 from function
   start, shift/test/branch at +0x63), the direct path passes it as
   argument 6 to the visual-state writer above (`0x14a3588e0..8f6`,
   protected part).
2. With that bit clear, the block passed as argument 3 to `0x142334a00`
   starts at rsp + (dword at `0x14e7e2c1c` XOR 0x294d244c), or rsp +0x40
   in this file (protected part, `0x14a358907..913`, bytes 0c 24 4d 29).
   Node goes at +0, colour at +0x20 (rsp +0x60). Call at `0x14a358951`
   (protected part). This proves the file calculation only.
3. Find the single `48 8D 05 E7 5D 23 03 48 89 44 24 30` at
   `0x142334b62`. The builder takes argument 3 (`0x142334a23`), adds
   table `0x14556a950` in front and copies 32 then 8 bytes, placing
   colour at request +0x28 (`0x142334b6e..b7f`). Its call at
   `0x142334bbe` copies the request again via `0x1423495b0` (same table,
   payload +8, last 8 bytes +0x28). Slot 2 is the caller `0x142349570`
   above, confirmed at `0x142349594..95a6`. If invoked, it passes that
   colour to the same writer.

Viewer MISSING in rust/render. UNKNOWN which upstream action chooses argument
7, queue execution and timing, and whether the resulting entry survives
until the alternate draw. The dispatch bit alone cannot establish activation.

- **Base colour (ColorConfig 140577):** `0x143508eb8 mov rcx,[0x14746f648]; 0x143508ebf BA 21 25 02 00 mov edx,22521h; vt3; 0x142a05890→0x14c5fc950` = values block `r8`; region `r3=0x142eb2600()` → `w[r3+0x10]`; mode `i[0x14746f640]`; `0x143508f0a 8B 8C 90 98 07 00 00 mov ecx,[rax+rdx*4+798h]` (bytes at `0x143508f06`: `03 48 03 d1 8b 8c 90 98 07 00 00 8b c1 c1`) with `rdx = region*0x142 (322) + mode`. Because region blocks are 0x508 bytes at +0x4d8 (Meta), +0x9e0 (Roman), +0xee8 (Celtic), +0x13f0 (Egyptian), `+0x798 + region*0x508 + mode*4` = **`BuildColors.<Region> + 0x2c0 + 4*mode` = `InvalidObjectBaseColor[mode]`**. Mode order (0 None, 1 Deuteranopia, 2 Protanopia, 3 Tritanopia, 4 HighContrast). Shipped values (identical Meta/Roman/Celtic/Egyptian, `ColorMode Accessibility`):
  - None, Tritanopia, HighContrast: `-926920627` = **`0xC8C0504D`** → A=200/255=0.7843, R=192/255=0.7529, G=80/255=0.3137, B=77/255=0.3020 (red).
  - Deuteranopia: `-939490049` = **`0xC80084FF`** → A 0.784, R 0, G 0.518, B 1.0.
  - Protanopia: `-930468893` = **`0xC88A2BE3`** → A 0.784, R 0.541, G 0.169, B 0.890.
  - Channel unpack `0x143508f0a..f55`: R=byte2/255, G=byte1/255, B=byte0/255, A=byte3/255; 255 at `0x146324540`.
- **Timer & pulse (`0x143508e36..e9a`):** `t = qword [0x14534beb8]()` (imported tick, ms); `t mod 750` (`mov eax,0x57619F1; mul r8d; shr edx,4; imul ecx,edx,0x2EE; sub`; 750 at `0x1463245a0`); `f = sin(((t mod 750)/750 − 0.5) × 6.28318548)` (2π at `0x1463242b8`, `sin` `0x14076e2d0`); `u = (f+1)/2 = xmm6` (`0x143508e87/e9a`); range f∈[−1,1], u∈[0,1]. 0.5 at `0x146323af0`, 1 at `0x146323cb0`, 0.75 at `0x146323bbc`, 0.2 at `0x1463239a4`, 0.4 at `0x146323a80`.
- **Per-status colour (RGBA floats, `0x143508f59..0x14350904c`):**
  - **0 refused** (`0x143509028`): `(R, G, B, A)` = config colour as is.
  - **1** (`0x143508ffa`): `(0.75 − 0.5u, 0.75 − 0.5u, 0.75 − 0.5u, A)` = `0.75 − (f+1)×0.25`, range 0.25..0.75.
  - **2** (`0x143508fdc`): `(R, 0.75 − 0.5u, 0.75 − 0.5u, A)`.
  - **3** (`0x143508fae`): `(R, 0.4 + 0.2u, 0.4 + 0.2u, A)` = `0.4 + (f+1)×0.1`, range 0.4..0.6.
  - **4 allowed**: no colour set; `0x15007d550` (via `0x14375ca60`, `0x143508fa4`) writes `state+0x48 = 0x00FF00FF` sentinel; record colours stay `0xFFFFFFFF`.
- **Packing & write (`0x1500794c0`, via `0x14375c9b0` at `0x14350904c`):** `w = (trunc(255·a)<<24) | (trunc(255·r)<<16) | (trunc(255·g)<<8) | trunc(255·b)` (trunc each, `vcvttss2si`; 255 at `0x146324540`); if `w == 0x00FF00FF` → `w = 0x00FF00FE`; compare with `state+0x48`, if different store and call `0x1500668f0(comp,1)`.
- **Record flags carried:** bit31 + colour1=colour2 = `w` (`0x14375b3e6..41b`); bit19 from blueprint (`0x14375b2ee..347`); bit7 from `Mesh+0x2d&2` (`0x14375b2af..b9`); bit24 from `Mesh+0x2e&4` (`0x14375b2bb..c5`, status 0 only). Node colour2 at `node+0x8c` (`0x1424b441b`) is the default GhostParam3.x source for groups 0/15 (`0x14257b06c`/`0x14257b588`); other technique groups may use the writer's `[entry+0x30]` (D319 correction above, matching entry required) path (`0x14257b467`). GhostParam3.y bit22 = `(node+0x88>>2)&0x400000` = record bit24 (`0x14257b55a..569`), key low 22 bits.
- **Shader use of colour:** `BluePrintBody`: only `ghostColor.a` (alpha); RGB unused (tint line commented out). `BluePrintLines`: `a=colour.a×0.25`, `rgb=colour.rgb×6`, `+ flash×colour.rgb×8` (flash true here), ×cloud noise, sparkle off. `GhostSolid`: `rgb=colour.rgb×2`, `a=output.a×colour.a×rim`, premultiplied. `GhostLines`: `a=colour.a`, `rgb=colour.rgb×2×(1+sparkle×128)×cloud`.

### (c) Is the building model itself drawn under it?

- **Kind 0 and kind 15 clear `node+0x50 bit21 (0x200000)`** (`0x1424bbd90`, `0x1424bbda8`); default kind 21 sets it (`0x1424bbf13 bts ecx,15h`). `0x1424b45f0` at `0x1424b4630 test dword [rbx+50h],200000h` (bytes at `0x1424b462c`: `e0 fa ff ff f7 43 50 00 00 20`): bit21 set → normal draw list (`0x1424b46b2`), bit21 clear & kind 21 → other list + callback `0x1424b46e0`. So for kind 0/15 node is not in normal model draw list; only ghost.fx draws it.
- **GhostSolid (kind 0):** p0 (`sbGhostDepth`) renders mesh depth-only (no colour, ZWrite on); p1 (`psGhostSolid`, `sbGhostSolid`: ZFunc GREATER_EQUAL, ZWriteEnable FALSE, premultiplied) draws only rim-lit body of light (`colour.rgb×2`, rim Pow4 + cloud); no diffuse texture sampled — silhouette glow, no solid model behind.
- **BluePrintBody (kind 15):** draws building's own mesh triangles with diffuse texture (`psDiffuse`), translucent (`alpha = diffuse.a × ghostColor.a`, clip 0.01), RGB untinted, premultiplied, `sbGhostSolid` ZWrite FALSE, ZFunc GREATER_EQUAL; only in Ghost Transparent pass so no earlier depth pass and no solid model underneath; a wall drawn later covers one in front (job 111). `BluePrintLines` (`gsGhostLines2(3.5)`, `sbGhostLines2` ZFunc GREATER/ZWrite TRUE) draws edges after/with depth.
- **Kind 21 (no ghost technique):** model drawn normally (normal instance/model path, `0x1424b5780` builds ModelInstanceData regardless) with normal colours; no ghost.fx technique. If preview `Mesh+0x2d & 2` ghost bit set, allowed (status 4) yields kind 0 with white `0xFFFFFFFF` (rim body of light, no model texture) instead — UNKNOWN which of the two.

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What it does | Viewer today | Finds again |
|---|---|---|---|
| `0x143508d70` (1062 B) | Placement tint: blueprint bit3 on `Mesh+0x2d`, refused bit2 on `Mesh+0x2e`, status colour 0..3 → `state+0x48`, status 4 reset, tile rect lists | not used | `about 0x143508d70`; 750 `0x1463245a0`, 6.28318548 `0x1463242b8`, 0.75 `0x146323bbc` |
| `0x143508e0d 0F B6 50 2D` … `0x143508e2c 88 50 2D` | `Mesh+0x2d bit3 = (arg2)` (blueprint) | not used | bytes `0x143508e0a…`, `0x1500668f0` call |
| `0x143508e80 41 0F B6 4E 2E` … `0x143508eac 41 88 4E 2E` | `Mesh+0x2e bit2 = (status==0)` (refused) | not used | bytes `0x143508e7c…` |
| `0x143508ebf BA 21 25 02 00`; `0x143508f0a 8B 8C 90 98 07 00 00` | ColorConfig 140577 base colour `[r8+(region*322+mode)*4+0x798]` = `BuildColors.<Region>.InvalidObjectBaseColor[mode]` | not used | asset 140577, `0x142eb2600`, `i[0x14746f640]` |
| `0x143508fa4 E8 B7 3A 25 00` / `0x14350904c E8 5F 39 25 00` (bytes at `0x143509048`: `40 88 7d d0 e8 5f 39 25`) | reset override (`0x15007d550`) vs set colour (`0x1500794c0`) | not used | thunks `0x14375ca60`/`0x14375c9b0` |
| `0x143509161 E8 1A 70 CA FF` | `0x1431b0180(buildObj+0x238 + idx*24, &rect)`: tile-rect vectors 0/1/2/3 = allowed straight / refused straight / allowed slanted / refused slanted | not used | bytes; slanted test `0x1435090a7` |
| `0x14375b2af F6 43 2D 02`; `0x14375b2b5 0F BA EA 07 89 17` | `Mesh+0x2d & 2` → record flag bit 7 (`0x80`) | not used | bytes |
| `0x14375b2bb F6 43 2E 04`; `0x14375b2c1 0F BA EA 18 89 17` | `Mesh+0x2e & 4` → record flag bit 24 (`0x1000000`, NoTerrainAdapt) | not used | bytes |
| `0x14375b3e6 81 0F 00 00 00 80`; `0x14375b3ec..41b` | override colour → record flag bit31 + colour1=colour2 | not used | bytes `0x14375b3e2…` |
| `0x1424bbd8e 79 12`; `0x1424bbd98 41 C6 41 6C 00`; `0x1424bbda2/da6`; `0x1424bbdb0 41 C6 41 6C 0F` | kind 0 when record bit7; kind 15 when bit19; else 21 | not used | bytes |
| `0x1424bbf4c F6 42 44 04`; `0x1424bbf57 48 83 C2 34 80 7A 03 00` | needs record+0x44 bit2 and colour2 alpha ≠ 0, else kind forced 21 | not used | bytes |
| `0x1424bbf13 0F BA E9 15` | default kind sets `node+0x50 bit21` = normal model list (`0x1424b4630 test [rbx+50h],200000h`) | not used | bytes `0x1424bbf0f…`, `0x1424b462c…` |
| `0x1424b441b 89 83 8C 00 00 00` | node+0x8c = record+0x34 (colour2) | not used | bytes |
| `0x14257adb0` (456 B) | kind→techniques: 0→{0,1}, 15→{18,20}; 16→{19,21}; 14→{16,17}; 19→{24} | not used | `0x14257aebf–aed9` |
| `0x14257b06c 8B 86 8C 00 00 00`; `0x14257b467 41 8B 41 30`; `0x14257b588 C4 C1 7A 11 47 30` | Default GhostParam3.x = `i[node+0x8c]`; selected technique groups replace it from `[entry+0x30]` (D319 correction above, matching entry required) when `((0x75C06 >> group) & 1) != 0` | not used | bytes; group input from `0x142579b80`/`0x14558f550`; entry producer UNKNOWN |
| `0x14257b55a 8B 86 88 00 00 00 … C1 E8 02` | GhostParam3.y bit22 = record/node bit24 (NoTerrainAdapt) | not used | bytes |
| `ghost.fx` 2278/2301/2731/2763, 331/630/1749 | GhostSolid(0)/GhostLines(1)/BluePrintBody(18)/BluePrintLines(20) techniques and shaders | not used | shipped `data/shaders/fx/ghost.fx`, `constants_ghost.fxh` |

**Shipped files checked:** `ghost.fx` (94,971 B), `constants_ghost.fxh` (1,063 B), `functions_model.fxh`, `model_common.fxh`, `model_pbr.fxh`, `functions_pbr.fxh`, `assets.xml` ColorConfig asset 140577 lines 182326–184100 (`BuildColors.<Region>.InvalidObjectBaseColor` lines 183068/183572/184076). Viewer today: `plans.rs` keeps `held=None` for Anno 117; no `InvalidObjectBaseColor`/`0x143508d70`/kinds 0,15/750 ms pulse read.

**UNKNOWN:** writer of `CPropertyMesh+0x2d bit1 (0x02)` (record bit 7 → kind 0) not in readable code; `c6??2d000000` writers only in protected region ≥0x1478ed000; CPropertyMesh class slots 2/3 (`0x145751c48+0x10/+0x18`) jump to protected `0x14d31b720`/`0x14d31c290`; so whether plain allowed placement is kind 0 white or kind 21 normal model, and whether plain refused gets kind 0, depends on that protected setter (INFERRED same role as Anno 1800 `comp+0x28 & 0x40`, refused = red kind 0, allowed = plain model). Consumer of four tile-rect vectors at BuildMode+0x238 (probably BuildGrid/other pass) **[Job 173, ANSWERED 2026-12-29: consumed by slot 11 handler `0x1434fc110` — four calls to `0x1422da870` at `0x1434fc56c/5fc/68c/71c`, lane-7 command 330 -> `0x14a3a2f30` render object type 13 — with style records `CBuildModeObject+0xFC/+0x14C/+0x19C/+0x1EC` from ColorConfig 140577 `ValidBorderRectColor`/`InvalidBorderRectColor`; see ANNO117-OBJECT-CONDITION-BITS.md "Job 173".]**  full meaning of `0x1435043d6..` mask bits; status solver `0x14f92da30` body (obfuscated; only inline twin readable); protected body of `0x150076710`; whether `.cfg` `RenderPropertyFlags` can set record bits 8..14 on preview (would change kind); exact display of status 1/2/3 in game (no frame checked); whether anything else draws model in Ghost Opaque/Transparent passes for kind 0/15.

**Leads confirmed / WRONG (2026-12-29):** job 111 StateBits 8/10 `0x143505e39`/`0x143506175` confirmed; record bit19→kind15 `0x1424bbda2..db0` confirmed; record bit7→kind0 `0x1424bbd8e..d9d` confirmed; record bit17 `0x14375b295` confirmed; `0x1424b4429..4451` `[node+0x118]|=0x40` confirmed; kind→techniques `0x14257adb0` confirmed; `0x1424bb7b0` running-state kinds 16/15/14 confirmed; BluePrintBody/Lines formulas confirmed in shipped `ghost.fx`; `0x1424bbd80` no 0x20000 branch confirmed. Old "colour of a placing ghost / kind 0 for refused in 117 UNKNOWN" now partly proven: colour from ColorConfig 140577 `BuildColors.<Region>.InvalidObjectBaseColor[mode]` via `0x143508d70` (status 0), 750 ms pulse for 1/2/3; kind 0 needs `Mesh+0x2d & 2` (writer protected/UNKNOWN); blueprint path kind 15 proven. **WRONG old wording:** "0x143508d70 colours only blueprint" — no, it colours by status 0..4 for all placements; blueprint is only `arg2` → `Mesh+0x2d bit3` → kind 15. "Refused is only BuildGrid style 12/1" — no, preview object colour is separate and proven above (tile rect vectors separate). "0x14375b1c0 bit7 comes from scene/config +0x2D" — corrected: host is CPropertyMesh (component 403), `+0x2d & 2`; writer not readable code.


> **[Job 210, 2026-12-30: re-read in shipped `ghost.fx`/`constants_ghost.fxh`/`misc.fx`/`assets.xml`/`properties.xml` and today's `Anno117.exe` below `0x1478ed000`, see "Job 210" at the end of this file.]**
> - **confirmed 2026-12-30 with corrections:** `ghost.fx` techniques 0/1/18/20 and call arguments (`ghost.fx:2295/2313/2775`), `GetGhostColor = UintToColor(asuint(GhostParam3.x))` (`ghost.fx:33`, `functions.fxh:257-265`), all four shader formulas. Corrections/additions: `psGhostSolid` alpha is **`A² · rimFactor`** (`out.a = A` then `*= ghostColor.a * rimFactor`, `ghost.fx:378`), `rimFactor = (Pow4(1−dot(normalize(cam−pos),normalize(N)))·0.8+0.2)·(GetCloudNoise(PositionScaledOS)·0.05+0.03)`; `rgb = 2·colour.rgb · ApplyUndiscovered · exposure · A_out`; `BluePrintBody` alpha `diffuse.a·A`, RGB untinted, premultiplied `×exposure×alpha`. `gsGhostLines2(3.5)` thickness `3.5·(6+AbsPow(dist,0.7))·tanFOV/(1080·cUpscaleFactor)`. States as listed above.
> - **WRONG, 2026-12-30:** ColorConfig 140577 has **no `<Meta>` block** in asset; block 0 Meta copied from default block `0x1474c1fe0` (zeros); `InvalidObjectBaseColor` identical in all three XML regions; **Egyptian** BorderColor `0xFFEBEBEB`, BorderThickness **0.65** (Roman/Celtic `0xCCEBEBEB`, 0.5) and different Irrigated_Land; border-rect style records are **0x4C bytes in 0x50 blocks** at `CBuildModeObject+0xF8+0x50k` (not 72/0x50-byte style); Egyptian grid A border 1.3 px / line 0.65 px at 1080; grid B radius/fade `R, 0.5R, R−1` vs grid A `R−1, 0.5(R−1), R−1`; **new** per-frame footprint border via command 233 `Blocked_Visible.LineColor[mode]` + `BorderThicknessWS` 0.15 (shader above boundary UNKNOWN); type-13 border rect shader above boundary UNKNOWN.
## Job 206 — Anno 117: how the ground plate of a building fades into the terrain (2026-12-30; installed `Anno117.exe` raw `about`/`text`/`short`/`code`/`bytes` + shipped 117 `.fx`/`.fxh`/`.fxm`/`.cfg` extracted with `files`; all code read below `0x1478ed000`; protected parts named, not read)


> **Checks, confirmed 2026-12-30** (shipped `shaders.rda`, today's `Anno117.exe`): `FadeDecalBorder`, both fades of `decal_pbr.fx` (the one by
> alpha, the one at the border with and without a height map, 0.06 in the shader), `SmoothMin` in `functions.fxh:2313`, the fade by `cAlphaTex` in
> `functions_pbr.fxh:243-256`, the blend states of `sbDecalDeferred`; the order in `0x1422aca10` (Terrain, Model before decals, Decals before
> Streets, Model Streets, Decals after Streets, Grass); `0x1424dd6f0`: bit 0 of `[ctx+9]` (OnStreets) SET gives after (2, forward 0x28), not set
> before (1, forward 0x14). Not read again: who fills the constants, the counts in the shipped files.

**Short answer.** A building plate ends in one of three shipped ways:
1. **DECAL ShaderID 1 → `decal_pbr.fx`** (`CDecalManager` ctor `0x142569730` requests `data/shaders/fx/decal_pbr.fx@0x14556a570`, store `+0x1d0`; DECAL table `0x146bf63f0` id 1 → `0x14556a570`, id 2 → `0x14556a510 decal_terrain.fx`). Base alpha `A_base = cOpacity · ObjectColor.a · Diffuse.a` (`FORCE_ALPHA_BLEND` `:6`; `functions_pbr.fxh:238,418-425`; `ObjectColor.a = round(rec[+0x20]·255)/255 · AgeFade` from instance row0.r packed ARGB; `Diffuse.a` = `cModelDiffTex` alpha at `TexCoord` after world tiling). Edge multiplier `α_edge` from `ModelDecal`/`AdjustDecalToGrid` (`model_decal.fxm:60-142` defaults: `cEnableBorderFadeout` false, `cExperimentalEnableAlphaBasedFade` false, `cFadeOutDiastance` 0.2, `cHeightMapFadeoutThreshold` 0.45, `cHeightMapFadeoutFalloff` 0.1, `cExperimentalAlphaFadeoutBorderDistance` 0.25, `cExperimentalAlphaFadeoutFadeDistance` 0.1, `cNoDecalCutoffInOutlineShader` false, `cExperimentalAlphaFadeoutMinAlpha` false unused, debug view false):
   - `cExperimentalEnableAlphaBasedFade` first (`decal_pbr.fx:533-566`): `extents = unpack row0.g (x=low16/256, y=high16/256)`; `grid=floor(extents·2−0.001)` (diagonal: `floor(grid/0.7071067812+0.5)·0.7071067812`); `q=((grid·0.5+b)−|uv_orig·2−1|·extents)/f`; `m=SmoothMin(q.x,q.y,0.2)=min−0.2·h²`, `h=max(0.8−|q.x−q.y|,0)/0.8`; `α_edge=SmoothStep(saturate(m))=m²(3−2m)`.
   - else `cEnableBorderFadeout` (`:567-582`, `FadeDecalBorder :154-173`): `fadeDist=cFadeOutDiastance+0.0001`; `grid=floor(extents·2−0.001)` (diagonal adjusted); if `any(grid<=1.5)` `fadeAlpha=1`; else `fadeAlpha=saturate(1−max(dist−grid·0.5)/fadeDist)`. With `HEIGHT_MAP_ENABLED`: `H=tex2D(cHeightMap,cLinearWrapSampler,OriginalTexCoord).r`; `H'=H−(1−fadeAlpha)·cHeightMapFadeoutFalloff`; `α_edge=(fadeAlpha>=1)?1:LinearStep(cHeightMapFadeoutThreshold, threshold+0.06, H')=saturate((H'−threshold)/0.06)` (`0.06` literal `:578`). Else `α_edge=SmoothStep(fadeAlpha)=fadeAlpha²(3−2fadeAlpha)`.
   - **`A_final = A_base · α_edge`**. Outline `psDecalOutline :704-746`: unless `cNoDecalCutoffInOutlineShader`, border-only `fadeAlpha<0.99` discards (`:717-721`).
   - Blend with terrain: deferred G-buffer alpha blend (`PackGBufferAlphaBlend`, `gbuffer.fxh:146-153,214-226`; `sbDecalDeferred:751-768` ZWrite off ZFunc GREATER_EQUAL, ColorWriteEnable RT0..2 0x7 RT3 0, `STANDARD_ALPHA_BLEND_STATES_RT(0..3)` = SRC_ALPHA/INV_SRC_ALPHA); forward `psDecalForward:653-678` writes lit rgb + alpha with `RTT_DEFAULT_STANDARD_ALPHA_BLEND_STATES`. `decal_pbr.fx` does **not** include `ENABLE_ALPHA_TEXTURE_PARAMETERS` (`:57-70`), so its `ALPHA_TEXTURE_ENABLED` block compiles out.
2. **Ground plate as model ShaderID 6 → `model_decal.fx` with `RENDER_BEFORE_DECALS=1`** (e.g. `dirt_ground_01x01_v1.cfg`, `mosaic_.../ground_01x01.cfg`): `FORCE_ALPHA_BLEND` (`:2`); `MaterialRef ModelCommon` includes `ENABLE_ALPHA_TEXTURE_PARAMETERS` (`:35`); alpha fade in `functions_pbr.fxh:243-256`: `g=tex2D(cAlphaTex,cLinearWrapSampler,vertexTexCoord).g`; if `HEIGHT_MAP_ENABLED && HEIGHTMAP_BASED_ALPHA_BLENDING`: `H=Remap(tex2D(cHeightMap,cLinearWrapSampler,TexCoord).r, cHeightmapLowestPoint (0.40), cHeightmapHighestPoint (1.0), 0, 1) − (1−g)`, `α_tex=(g>=1)?1:LinearStep(0,0.06,H)=saturate(H/0.06)`; else `α_tex=SmoothStep(g)=g²(3−2g)`. `A = cOpacity · ObjectColor.a · Diffuse.a · α_tex` (`functions_pbr.fxh:238,418-425`; `model_base.fxh:59`); deferred G-buffer alpha blend `sbModelDecalsDeferred` (`:207-226`, SRC_ALPHA/INV_SRC_ALPHA, RT0..2 RGB only, ZWrite off); forward premultiplied `sbModelDecalsForward` (`:253-265`); vertex depth bias 0.01/0.2 via `ApplyCameraAngleDepthBias` (`:68-70`).
3. **Terrain-Baked DECAL ShaderID 2 → `decal_terrain.fx`, baked `terrain_baking.fx psBakeDecal :883-931`**: `diffAlpha = diffuseSample.a · cTrnDecalDiffuseOpacity`; `heightAlpha = (TDB_BAKE_HEIGHT)?alpha:0`; `glossAlpha=alpha`; no border fade.

**Who fills constants.** Shaders read `cModelDecal[cMaterialComponentIndices[cGlobalMaterialIndex].ModelDecalIndex].<name>` (`constants_material.fxh:34,54,57-58`). Defaults `model_decal.fxm:60-142` / `model_common.fxm:44-50,115-126,196-202,249-265,276-303`; cfg groups `<AdjustDecalToGrid [ModelDecal]>` / `<Common [ModelCommon]>` / `<AlphaTexture [ModelCommon]>` applied by `0x1424b2900` (handler table `0x145591570` slot 10 from `0x1424b1f70`) → `0x142613fb0` → `0x1426140b0`/`0x142618770` → `0x142614f00` → `0x14238fee0` (colour pow 2.2, `0x1451db860`) / `0x1423901b0` (DefineFlags) → `0x142390390` staging → `0x14238db10` upload/bind (`0x14261b590`/`0x1424703d0`/`0x14238e1f0`). Named fast reader `0x1424b2f50` reads `cOpacity`/`DIFFUSE_ENABLED`/`HEIGHT_MAP_ENABLED`/`RENDER_BEFORE_DECALS` etc. via `0x142618150` (records stride 288) into state bits (`+0x5e` bit0 for RENDER_BEFORE_DECALS) but not AdjustDecalToGrid/alpha-texture constants. Names are not exe strings (`about`: no exe string). Instance row0 by `0x1424deb00` (used `0x1424dd032`/`0x1424dd3b6`/`0x1436d0b45`): `row0.r` ARGB (`A=round(rec[+0x20]·255)`, rgb `round(rec[+0x14..1c]·0.5·255)`), `row0.g` 8.8 extents from `rec[+0x54]` (double) low16 / `rec[+0x5c]` (float) high16, `row0.b = obj[+0x6c]` minHeight, `row0.a = (clamp(rec[+0x30],0,255)<<8) | uint8(clamp((60−obj[+0x68])·0.0625,0,1)·255)` (low byte displacement/parallax fade only). Config reader `0x14232afa0` reads `Type`→+0x70 table `0x1455916f8`, `Name`+0x78, `Extents.x/.y/.z`+0x98/a0, `TexCoords`+0xa4..b0, `OnStreets`+0xb4 (`0x14232b221`), `FadeDuration`+0xb8, details, `GenerateGrassOnDecal`+0x108. Protected caller `0x14abda7e0` / `0x14a4d3050` transfers cfg→runtime record (UNKNOWN).

**Draw order (`0x1422aca10`).** Group 15 G-buffer: Terrain Depth `0x1422acac9` → CutOut `0x1422acaf3` → Model Depth `0x1422acb1d` → Terrain `0x1422acb45` → Model before decals `0x1422acb6f` (`RENDER_BEFORE_DECALS` model_decal plates) → Decals before Streets `0x1422acb97` → Model Streets `0x1422acbc1` → Decals after Streets `0x1422acbe9` → Grass `0x1422acc11`; group 14: Model (G-Buffer) `0x1422acdf9` → … → Model decals `0x1422ace49` → Cloth → Distance Cluster. Decal pass selection `0x1424dd6f0`: `OnStreets` bit0 `[ctx+9]` → pass 2/0x28 (after) else 1/0x14 (before); forward `settings+0x13c` switches 2→0x28, 1→0x14; Vehicle 0x40/0x140; `obj+0x74!=-1` OR 0x100. Model pass bits `0x1424b5cb0` ShaderID 6 branch `0x1424b5e2d` (`+0x75` bit 0x20 → 0x68000; else `(+0x76&1)` selects 4224/8 or 4352/8 | 0x48000). Decals G-buffer-blend over terrain/plates (SRC_ALPHA/INV_SRC_ALPHA, RGB only, no depth write, depth bias 0.2 m×cDepthBiasFactor in `decal_pbr.fx:396-406` or 0.01/0.2 m in `model_decal.fx:68-70`), ordinary models draw later.

**Address / byte table (what does · viewer · finds again).** Every read address below `< 0x1478ed000`.

| Address · bytes / pattern | What code does in the engine | Viewer use | Finds again after update |
|---|---|---|---|
| `0x142569730` (`0x142569963 48 8d 15 03 0c 00 03`, `0x142569971 e8 aa 7d e2 fd`, `0x142569983 48 89 87 d0 01 00 00`) | CDecalManager ctor: loads `"data/shaders/fx/decal_pbr.fx"@0x14556a570` via `0x140391720` and `GetMaterialThreadSafe 0x14258f630` (`0x14256997e`), stores material at `+0x1d0`. Called from table/vtable slot 3 (`0x145598d88`). | viewer draws decals with own shader; reads shipped `decal_pbr.fx` | path string `0x14556a570`; call `0x140391720`; store `+0x1d0`; `117 text "decal_pbr.fx"` |
| `0x146bf63f0` (bytes `01 00 00 00 00 00 00 00 58 a5 56 45 01 00 00 00 70 a5 56 45 01 00 00 00`; next `02 ... 00 a5 56 45 ... 10 a5 56 45`) | DECAL ShaderID table: record 1 id=1, name ptr `0x14556a558`, path ptr `0x14556a570` (`data/shaders/fx/decal_pbr.fx`); record 2 id=2, name `0x14556a500`, path `0x14556a510` (`decal_terrain.fx`). Used at `0x14232ade7`/`0x14232ae02` (table `0x14232ade0`), `0x14232ae55` (`0x14232ae30`), protected `0x14a4da2af` (not read). | viewer picks effect by cfg ShaderID/material | table `0x146bf63f0`, 24-byte records, path strings `0x14556a570`/`0x14556a510` |
| `0x14232afa0` (start `48 89 5c 24 18 48 89 74 24 20 48 89 54 24 10 48`) | DECAL config reader: gates on protected `0x14a4b2540`; reads `Type` into 3-entry table `0x1455916f8` (`Terrain`,`Vehicle`,`Terrain-Baked`) stored `+0x70`; `Name`→`+0x78`; `Extents.x/.y/.z`→`+0x98/+0x9c/+0xa0`; `TexCoords.x..w`→`+0xa4..b0`; `OnStreets`→`+0xb4`; `FadeDuration`→`+0xb8`; `HasDetails`/`DetailMeshEmpty`→`+0xbc/+0xbd`; detail fields→`+0xc0..+0xe8`; `GenerateGrassOnDecal`→`+0x108`. | `rust/files/src/parts.rs:1530-1581` reads DECAL node Extents/Type (own Rust cfg parser) | tags `"Extents.x"@0x14556a098`, `"OnStreets"@0x14556a3d8`, `"GenerateGrassOnDecal"@0x14556a3c0`; type table `0x1455916f8` |
| `0x1424deb00` (start `48 8b c4 48 89 58 08 48 89 70 10 57 48 83 ec 60`) | Decal instance builder: packs row0 (ARGB from `rec[+0x14..0x1c]`·0.5·255 and alpha `rec[+0x20]`·255; extents 8.8 from `rec[+0x54]` (double) low16 and `rec[+0x5c]` (float) high16 in row0.g; `row0.b = obj[+0x6c]` minHeight; `row0.a` = `(clamp(rec[+0x30])<<8) | uint8(clamp((60−obj[+0x68])·0.0625,0,1)·255)`); rows 1..3 matrix from `obj+0x80` (type 0) / `+0x84` (type 2) or static defaults; row4 metadata. Used at `0x1424dd032` (in `0x1424dcf40`, called from protected `0x14abda7e0`), `0x1424dd3b6` (in `0x1424dd190`, same protected caller), `0x1436d0b45` (in `0x1436d0a90` → protected `0x14fd5e580`). | viewer supplies decal extents/colour/alpha itself; not used directly | call sites; constants 60 `0x146324468`, 0.0625 `0x1463238b0`, 255 `0x146324540`, 256 `0x146324548`; stores at `0x1424ded0f`/`0x1424ded1d` |
| `0x1424dd6f0` (start `4c 8b 41 30 4c 8b c9 4d 85 c0 74 70 c4 c1 7a 10`; `0x1424dd755 41 f6 40 09 01 0f 45 d0`) | Decal pass selection: 0 if no context/material; type 1 (Vehicle) → `0x40`/`0x140`; else `(byte[ctx+9]&1)` OnStreets picks before (`1`/`0x14` forward) or after (`2`/`0x28` forward) streets; OR `0x100` if `obj+0x74 != -1`. | `Turn` in `rust/files/src/material.rs:229-235` (OnStreets → OverStreets) | table `0x14558ff10`; bytes `41 f6 40 09 01`; settings `+0x13c` |
| `0x1424b5cb0` | Model material pass-bits selector: reads ShaderID `material+0x68`, flags `+0x75/+0x76/+0x84/+0x88`; ShaderID 6 branch `0x1424b5e2d`: `0x68000` if bit 0x20 of `+0x75`; else `((byte[+0x76] & 1) != 0 ? v22 : v17) | 0x48000` with `v17 = t4 ? 4352 : 8`, `v22 = t4 ? 4224 : 8`, `t4 = byte[settings+0x13c] != 0`; ShaderID 8/5 special-cased; returns bit mask. | `Turn` in `rust/files/src/material.rs:263-273` follows pass order (`RENDER_BEFORE_DECALS` → BeforeDecals) | jump table `0x1424b603c`, bytes at `0x1424b5e2d`; caller `0x142628851`/`0x142627f1c` |
| `0x1422aca10` (calls `0x1422b5170`: `0x1422acac9 e8 a2 86 00 00`, `0x1422acb1d e8 4e 86 00 00`, `0x1422acb45 e8 26 86 00 00`, `0x1422acb6f e8 fc 85 00 00`, `0x1422acb97 e8 d4 85 00 00`, `0x1422acbc1 e8 aa 85 00 00`, `0x1422acbe9 e8 82 85 00 00`, `0x1422ace49 e8 22 83 00 00`) | Registers 162 render passes/steps in order: G-buffer Terrain Depth→CutOut→Model Depth→Terrain→Model before decals→Decals before Streets→Model Streets→Decals after Streets→Grass; later group Model→…→Model decals; forward PreZ and forward variants; outline mask. | `Turn` order (`rust/files/src/material.rs:213-274`), `Renderer::ground_first` order | pass names `"Model before decals (G-Buffer)"@0x145565248`, `"Decals before Streets (G-Buffer)"@0x145565220`, `"Decals after Streets (G-Buffer)"@0x1455651e0`; call target `0x1422b5170` |
| `0x1424b2f50` (start `48 8b c4 55 53 41 57 48 8b ec 48 83 ec 60 48 8b`) | Fast material-state reader: uses `0x142618150` to find parameter indices of `cOpacity`, `DIFFUSE_ENABLED`, `cModelDiffTex`, `NORMAL_ENABLED`, `cModelNormalTex`, `GLOW_ENABLED`, `HEIGHT_MAP_ENABLED`, `cTexScrollSpeed`, `ADJUST_TO_TERRAIN_HEIGHT`, `ALPHA_BLEND_ENABLED`, `CUT_OUT_TERRAIN`, `WATER_CUTOUT_ENABLED`, `RENDER_BEFORE_DECALS`, `cAdjustToTerrainHeight`, `cUseTerrainGrit`, `cUseTerrainTinting`, `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION`, `ABSOLUTE_TERRAIN_ADAPTION`, `VERTEX_COLORED_TERRAIN_ADAPTION`, `VERTEX_COLORED_LOCAL_PIVOTS`; sets bits in `+0x5d`/`+0x5e` (RENDER_BEFORE_DECALS → `+0x5e` bit 0). Table slot `0x145591558`. | `rust/files/src/material.rs:459` reads `render_before_decals` by name, same meaning | tags `"cOpacity"@0x145589c18`, `"RENDER_BEFORE_DECALS"@0x145589ca0`, `"HEIGHT_MAP_ENABLED"@0x145583770`; helper `0x142618150` |
| `0x142618150` | Looks up a material-component parameter record by name: walks component blocks (`+0x20..+0x28`, each block stride `0x70`, records vector `+0x58..+0x60` stride **288** B), compares name length/bytes (`0x1451e6f50`), returns index or `0xffffffff`. | not used; viewer reads .fxm/.cfg names itself | stride 288, block stride 0x70, compare `0x1451e6f50` |
| `0x1424b2900` (start `48 85 d2 0f 84 f2 05 00 00 48 89 4c 24 08 55 53`) | MATERIAL config-node dispatcher (node type 214/0xD6): finds parameter (`0x142613fb0`), copies value via `0x1426140b0`→`0x142618770`, applies via `0x142614f00` at `0x14261419f`. Called from `0x1424b1f91` in `0x1424b1f70` (handler table `0x145591570` slot 10). | `rust/files/src/material.rs` reads cfg material fields by name | table `0x145591570` slot 10; call `0x1426140b0` |
| `0x142614f00` (`0x142614f8c e8 4f af d7 ff` calls `0x14238fee0`) | Applies one material parameter: define/flag params → `0x1423901b0` (`DefineFlags` bit), numeric/color → `0x14238fee0`; textures handled separately. | not used directly | call `0x1423901b0`/`0x14238fee0`, bytes `e8 4f af d7 ff` |
| `0x14238fee0` (start `48 89 74 24 18 48 89 7c 24 20 48 89 4c 24 08 55`) | Converts typed value (bool/int/float/vector/color; type 8 colour `powf(x, 2.2)` at `0x142390106/11d/134`, 2.2 at `0x146324080`) and writes to CPU staging row via `0x142390390` (`manager+0x1938` index, row stride `+0x1744`, field offset `+0x30`, dirty `+0x199c`). | not used directly (viewer reads cfg/fxm and applies `pow 2.2` in its own shader/material code) | call `0x1451db860`, constant 2.2 `0x146324080`, call `0x142390390` |
| `0x14238db10` (start `40 53 48 83 ec 70 48 8b 05 ab 15 0e 05 48 8b d9`) | Uploads `Material Component Index Table` and dirty component rows to GPU structured buffers (`0x14261b590`→`0x1424703d0`) and binds component buffers (`0x14238e1f0`); logs strings `"Material Component Index Table"@0x145580138`. | not used; viewer uses own uniforms | vtable `+0x50` of material manager; calls `0x14261b590`/`0x14238e1f0` |
| `0x1424b1df0` (35 B, slot 4 of `0x145591570`) | Tiny material-handler test: if `material+0x60` null return 1 else call `0x1426148a0(material+0x60)` and return bool. (Old doc called address `0x1424b1e00` the `RENDER_BEFORE_DECALS` reader — **WRONG address meaning**, see §8.) | not used directly | slot `0x145591570` +0x20, call `0x1426148a0` |
| `0x14258f630` (old note; today `about` caller `0x14256997e`) | `GetMaterialThreadSafe`: normalizes effect path, hashes into material map (`+0xf8/+0x108`, mask `+0x120`), on miss reuses a cached material and initializes it from per-effect definition through protected `0x14afc6da0` (above boundary, not read); returns material object. | not used; viewer compiles/reads effect sources itself | call sites `0x1424b1514`, `0x14256997e`; map offsets `+0xf8/+0x108` |
| `0x142569680` (today resolves to function start `0x142569570`, 435 B) | 117 decal mesh builder (called from `0x142569510`); writes vertex mesh/Aspect (old note; not fully re-read today, only start from `about`). | viewer builds own flat decal quad | function `0x142569570`; old note `0x1425698b5/974` |
| `0x1436d0a90` → protected `0x14fd5e580` | Thunk: calls protected `0x14fd5e580(arg1,arg2,arg3)` (above `0x1478ed000`, not read); `0x1424deb00` called from it at `0x1436d0b45`. | not used | caller list (`0x140a9018e`, `0x143f50ed4`, `0x1444984af/54d`); callee above boundary |
| `0x1424dcf40` / `0x1424dd190` | Deferred decal drawing/update helpers (call `0x1424e9790`/`0x1424e9870` dispatch, loop decal pointers, call instance builder `0x1424deb00` then draw); both called only from protected `0x14abda7e0` (not read). | not used | calls `0x1424deb00` at `0x1424dd032`/`0x1424dd3b6`; protected caller `0x14abda7e0` (above boundary) |

**Protected / above `0x1478ed000` in Anno 117 (NOT read, UNKNOWN):** `0x14afc6da0` (material init on cache miss, called `0x14258f803`), `0x14a4d3050` (decal render-object creation caller; OnStreets → pass bit transfer), `0x14abda7e0` (caller of `0x1424dcf40`/`0x1424dd190`), `0x14fd5e580` (target of `0x1436d0a90`), `0x14a4b2540` (config-reader gate called `0x14232afc9`), `0x148494be0` (DetailScaleRange reader at `0x14232b36d..383`), `0x14afcdca0` (texture load publication), `0x14ab326b0` (MATERIAL ShaderID serializer per old note), plus all 117 material-component blueprint parser internals cited only as old-doc leads (`0x14258ee10`, `0x142616dc0`).

**Shipped checks.** `about`: `cEnableBorderFadeout` 4,165/2,643 files (0: 3,500; 1: 665); `cExperimentalEnableAlphaBasedFade` 4,165/2,643 (1: 939); `cFadeOutDiastance` 4,165/2,643 (0.2: 3,752); `cHeightMapFadeoutThreshold` 4,165/2,643 (0.45: 3,727); `cHeightMapFadeoutFalloff` 4,165/2,643 (0.1: 3,840); `cNoDecalCutoffInOutlineShader` 4,149/2,636 (1: 178); `cExperimentalAlphaFadeoutBorderDistance` (0.25: 3,574), `FadeDistance` (0.1: 3,417); `HEIGHTMAP_BASED_ALPHA_BLENDING` 1,190/894 (1: 514); `ALPHA_TEXTURE_ENABLED` 1,190/894 (1: 563); `cAlphaTex` 722/671; `cHeightmapLowestPoint` 72,516/15,216 (0.4: 71,720). Examples: `wicker_man_01.cfg` decal ShaderID 1, `HEIGHT_MAP_ENABLED 1`, `cHeightMap wicker_hill_ground_height.tga`, `cEnableBorderFadeout 1`, `cFadeOutDiastance 0.26`, threshold 0.02, falloff 0.1, experimental 0, Extents 2.75/0.25/2.75, OnStreets 0; `institution_01.cfg` border 0 defaults; `dirt_ground_01x01_v1.cfg` and `mosaic_01.../ground_01x01.cfg` MODEL ShaderID 6 with `ALPHA_TEXTURE_ENABLED 1`, `cAlphaTex polygon_alpha_gradient.psd`, `HEIGHTMAP_BASED_ALPHA_BLENDING 1`, `HEIGHT_MAP_ENABLED 1`, lowest/highest 0.5775067/0.7902729 (dirt) and 0.4/1 (mosaic), `RENDER_BEFORE_DECALS 1`, `cOpacity 1`.

**Old-doc marks.** `ANNO117-OBJECT-CONDITION-BITS.md:3143,3150,3153-3161,3165,3202,3203` **confirmed 2026-12-29** (joint 143 count not re-scanned today); `:3227` instance-data-packing UNKNOWN **partially superseded 2026-12-29** by `0x1424deb00` (config→runtime mapping still UNKNOWN/protected); `ANNO117-RENDER-CORE.md:1745` defaults **confirmed**, file attribution **WRONG 2026-12-29** (only `decal_pbr.fx`, not `model_decal.fx`); `rendering-and-materials.md:105-106` **confirmed 2026-12-29**; `:143` shader formula **confirmed 2026-12-29**, old counts 535/484 differ from today's `about` 563/514 occurrences; `:446` reader `0x1424b1e00`/pass registration `0x1422ab8e0` **WRONG 2026-12-29** (real tag reader `0x1424b2f50`; pass registration `0x1422aca10` at `0x1422acb6f`); `ANNO117-OPTIMIZATION-MAP.md:585-613` order/pass selection **confirmed 2026-12-29** (exact +0x76/+0x5e struct mapping = lead).

**Viewer.** 117 `decal_pbr.fx` edge already drawn (`rust/files/src/layers.rs:356-373`; `rust/render/src/layered.rs:91-109`; `rust/render/shaders/scene.frag:964-984`, `SURFACE_EDGE_SOFT=0.06` from `rust/files/src/surface_shader.rs:84`), but no `.fxm` default fallback and `stands` only for flat decal parts (`rust/app/src/model.rs:1341-1346,1380-1382`); `model_decal.fx` `ALPHA_TEXTURE_ENABLED` fade already drawn (`layers.rs:385-395`; `scene.frag:3067-3079`). D18 work-radius ground in `rust/app/src/land.rs` is a viewer-made Terrain-Baked patch whose rim is its own 0.5 m half-tile box-filter ramp through `rules.blend` (`land.rs:37,74-110,288-292`), not either game's plate formula.

**UNKNOWN.** Config→runtime decal record transfer (protected `0x14abda7e0`/`0x14a4d3050`), who fills vertex `Age`/`UVCoverage`/`Aspect` for building decals, per-draw `cGlobalMaterialIndex` write (protected), joint tag combination counts, old 535/484 count scope.

## Job 205 — Anno 117: the loose grass and small plants inside a work radius and round a building (2026-12-30, installed `Anno117.exe` raw `short`/`code`/`bytes`/`callers`/`refs`/`field`/`text` + shipped `prop_sets.xml`, `environment.fx`, `generated_grass.fxh`, `functions_grass.fxh`, `shared_grass.fxh`, `constants_grass.fxh`, `prop_visibility.fx`, `prop_generate.fx`, `functions_prop.fxh`, `functions_terrain_internal.fxh`, `model_plant.fx`/`model_grass.fx`, decal cfgs; PROVEN unless marked; no game run; no code ≥ `0x1478ed000` read)


> **Checks, 2026-12-30** in today's `Anno117.exe`: only one point read again: `0x14245d28d` lets the actions 0, 1, 7 and 8 through and no others, so a felled
> tree (4) hides no grass: confirmed. Not read again: the whole of the grass and the small plants (shaders and lists).

**Short answer.**

1. **There are two separate systems, both fed by `data/base/config/engine/prop_sets.xml`:**
   - **(A) Loose grass blades — generated grass (`environment.fx`, `generated_grass.fxh`, `functions_grass.fxh`, `shared_grass.fxh`, `constants_grass.fxh`).** The game does **not** place loose grass blades as props. It generates them on the GPU from the island's **terrain material map** (`MaterialIDs2`/`MaterialAlphas2` → `cMaterialIDTex`/`cMaterialAlphaTex`): per bushel texel `csUpdateGrassTile` takes the first two terrain-material layers with coverage ≥ 0.5 and stores their **GroundType** (from `prop_sets.xml` `<GroundTypes>`, 19 entries) in a 12-bit grass tile map (`cGrassTileMap`, 16-bit texels). Kinds, colours and blade shape come from the island prop set's `<Grass><GrassMaterial>` list (`prop_sets.xml`, 49 records in 7 of 12 PropSets), packed by `0x1425750f0` into `cGroundToGrassTranslation` and `cGrassMaterials`. Density comes from the **Object quality level** (`settings+0x74`, 0..4 → table `0x145599818` `{0,1,2,3,3}` → grass quality 0..3) and the terrain-quadtree node **Level**: per node patch of `B²` bushels (B = 16 or 32) × `CalculateGrassBushelSize(quality, Level)` blades per bushel, placed in a fractal 4-way sub-grid and jittered by `TeaRand5Rounds` of the quantised world position. The `<Density>` and `<DensityVariation>` tags of `<GrassMaterial>` are stored in the GPU struct but **not read by any 117 grass shader**.
   - **(B) Small plants / scattered props — GPU prop generation (`prop_generate.fx`) + `prop_sets.xml` `<PropSet>/<Large|Medium|Small>/<Prop>`.** Per terrain chunk the engine draws circle gradients of nearby **tree** props (kinds 4/5) and the vegetate mask into `RTT_PROP_DENSITY_MAP`, blurs them (7-tap Gaussian), and runs `csPropGenerateExecute` on a hexagonal grid (`spacing = ObjectSpacingFactor(settings+0xc0) × block.Radius × page factor`), jittered by `Rand(x,z)`. Thresholds `ThresholdMin/Max` (normal) and `VegetateThresholdMin/Max` (vegetate mask > 0.7) from the **size block** filter the density; height/slope checks (slope difference ≤ 35 %) filter terrain; terrain material layers choose a material slot. The resulting 32-byte `GeneratedProp` records are then turned into real `.cfg` props on the CPU by `0x14245f030`: hash = `TeaRand5Rounds(int(x·100), int(z·100))`, `hash % 100` chooses a `<Prop>` entry by **cumulative Probability** among entries matching GroundType and Vegetate flag (GroundType 1 `None` skipped), scale = lerp(MinScaleFactor, MaxScaleFactor, `(hash % 65535)/65535`), yaw from the same value; a special case on `Flowers` ground spawns `butterfly_swarm_large_01.cfg` with 0.009 chance.
2. **What removes them:**
   - **Both systems share the per-island prop visibility bit grid** (`prop_visibility.fx`: `PropVisibilityHide_%d` / `PropVisibilityBlock_%d`, r32ui, 4 subtile bits per tile, y-flipped). Generated grass tests it in `IsVisible` (functions_grass.fxh:160-191; hide **and** block bits, plus a 0.2-tile border with neighbour-subtile probes at ±0.25/+1.25); scattered grass/plant props (`model_grass.fx`, `model_plant.fx` define `ENABLE_PROP_VISIBILITY_TEST`) test it per vertex in `TestPropVisibility` (functions_prop.fxh:63-76). Trees (`model_tree.fx`) do **not** define the visibility test.
   - Records come only from **cmd 173** (`0x1422d6c90` → `0x1422e6640` → `0x142459b10` → `0x14245d110`), and only for raw engine actions **0 HIDE, 1 SHOW, 7 BLOCK, 8 UNBLOCK** (`3c 01 76 0a 2c 07 3c 01 0f 87` at `0x14245d28f`); `0x1424a52c0` packs them into 8-byte `PropVisibilityUpdate` records remapped to shader PVA 0/1/6/7. Every visibility action also calls `0x142573120`, which frees the grass tile of every terrain node whose world AABB overlaps the rect (`0x142572d50`: node+0xf0 = -1, id recycled in env+0x6d0); next frame `0x142576330` reallocates a tile id (`0x142578180`) and runs `PlaceGrass` (technique 22) again, so `IsVisible` is re-evaluated. Pending records are uploaded and dispatched by `0x1425c52f0` (compute technique 0 `PropVisibilityDefault`) from the per-frame update `0x1425d8630` ("UpdateVisibilityMap {}"), or full-uploaded by `0x14245fee0` when flag +0x513 is set.
   - **Building:** its `Blocking` component (338, `0x1429f50d0`) is turned by `0x14345e000` → `0x143bd9920` → `0x143460c80` → `0x14345e810` → cmd 173 into visibility records (raw actions 7/8 BLOCK/UNBLOCK on the footprint rect with flags 2/10; raw actions 0/1 HIDE/SHOW and 2/3 REMOVE/RESTORE where flagged) plus RegrowManager handling (`0x14345e280`). **WRONG as universal, 2027-01-01 (deepseek): only if `Blocking/RemoveGrass` (+0x2a) != 0 (`0x14345dcf1`); else `hasRect=0` and `0x14345e000` skips posting unless DeletePropsRadius rect exists (81 asset entries + 3 templates set 0; default 1).**
   - **Street / other footprint:** the same path; `0x14345d840` is the simple tile-rect wrapper (called e.g. from street preview/pieces `0x143520b50` under street tool `0x143573e20`/`0x143577470`, from underground/sewer view `0x142d0acc0`, and from the console debug `0x142dc5920` whose strings are `block grass`, `unblock grass`, `clear grass interpolation`). A **decal** with `GenerateGrassOnDecal=1` (753 decals in 2708 `.cfg`, 4311 entries) hides grass where its diffuse texture alpha > 0.2 and shows it again where alpha < 0.2 on the first decal update (`csUpdateGrassTileOnDecal` via `0x1425771e0`, technique 23); decal moves also free covered grass tiles (`0x14256b8b0` → `0x142573120`).
   - **Felled tree: nothing.** Tree cut `0x142ccbfc0` posts cmd 173 **raw action 4** with **flags 4** on the 1×1 tile rect (`0x142ccc136`). `0x14245d110` accepts only raw actions 0/1/7/8 for visibility, so action 4 writes no visibility record, frees no grass tile, and touches no terrain layer or decal. It goes only to `0x14245c690` case 4 (prop helper fall/fade of tree kinds 4/5; mask 4 admits only kinds 4/5). Regrowth actions 5/6 (flags 4) likewise stay outside the visibility path. `FreeAreaProductivity.HideGrassInRange` (`+0x1f`, reader `0x14292f4db`) still has no consumer and all shipped templates set it 0. So a standing or felled tree does not remove generated grass or grass props (only a building/street footprint or a `GenerateGrassOnDecal` decal does). Job 180 (c) "Grass is hidden by decals whose alpha > 0.2 ... not by trees" is **confirmed 2026-12-29** and extended here.
3. **`DetailTemplateFileName` lead (job 180 / job 92):** read into decal config `+0xe8` only by `0x14232afa0`; `GenerateGrassOnDecal` into `+0x108`; `HasDetails` into `+0xbc`. Shipped 117 `.cfg`: 4,311 DECAL entries in 2,708 files carry `DetailTemplateFileName` (3,677 point to `data/graphics/.../decal_grass_single_01.cfg`, 276 to `data/base/graphics/library/.../decal_grass_single_01.cfg`, 302 empty, 55 to an old test `.prp`, 1 test `.prp`) and `GenerateGrassOnDecal` (3,558 zero, 753 one). No visible-code consumer of the detail fields was found; the string `data/graphics/.../decal_grass_single_01.cfg` is referenced only from protected `0x14a4d8b30` (≥ `0x1478ed000`, **UNKNOWN**). `CDecalManager` ctor `0x142569730` loads `decal_generate_detail.fx` at `0x142569a28` (old job 92: its four slots and two buffers have no reader in visible code). **The loose grass in 117 does not come from `DetailTemplateFileName`; it is the generated grass of (A), and the small plants are the scattered props of (B).**

**Formulas whole.**

### A. Generated loose grass

#### A1. Per-bushel ground type (kind) — `csUpdateGrassTile` (`generated_grass.fxh:16-94`, `functions_terrain_internal.fxh:54-163`)

Inputs per thread of the `PlaceGrass` compute pass (technique 22, dispatched from `0x142576ae0` with `groups = (B/8, B/8, N_tiles)`):

- `B = GRASS_BUSHELMAP_BUSHEL_PER_MAPTILE[cGrassQuality]` = `0` for quality 0, `16` for quality 1, `32` for quality 2..5 (`shared_grass.fxh:23`; exe table `0x145591380` = `00 00 00 00 10 00 00 00 20 00 00 00 20 00 00 00 20 00 00 00 20 00 00 00`).
- `cGrassQuality = min(table[settings+0x74], 5)` (`0x1425762c0`: `b8 05 00 00 00`, `3b d0 0f 46 c2`, `3b 81 d0 07 00 00`; caller `0x142572cd0` at `0x142572d12` loads `i[settings+0x74]` — the Object quality level 0..4 (`ANNO117-ENGINE-SETTINGS.md:181-194`) — and indexes `0x145599818` = `{0,1,2,3,3}`; so shipped quality is 0..3). Quality 0 disables the grass update (`0x142576ae0` returns if `i[env+0x7d0]==0`).

Per texel (one bushel cell of a tile with placement record `p`, terrain-texel coordinates `dtID.xy ∈ [0,B)²`):

1. `tilePosInTiles = uint2(p.TileMapId % 24, p.TileMapId / 24)` (`24 = GRASS_BUSHELMAP_SIZE_IN_MAPTILES`, `shared_grass.fxh:17`).
2. `texelPos = tilePosInTiles * B + dtID.xy` in `cGrassTileMap` (r16ui; texture size `B·24` square for the current quality, created by `0x142575af0`: width = height = `i[quality*4+0x145591380] * 24`, e.g. 768×768 at quality 2/3; see A3).
3. `posTlS = (dtID.xy / B) * (1 << p.Level)` (tile space within the patch), `bushelPosIS = PatchPositionIS + posTlS`, `positionWS = IslandSpaceToWorldSpace(p, bushelPosIS)`:
   ```
   R(rot) = [[cos, sin], [-sin, cos]] with (sin, cos) from lut {0,1,0,-1,0}[rot], rot = p.IslandRotation (0..3)
   (x,z)  = R(p.IslandRotation) · bushelPosIS
   x += (x < 0) ? IslandSize : 0 ; z += (z < 0) ? IslandSize : 0
   positionWS = (x, z) + IslandPosition        // world units = terrain tiles (metres)
   ```
   (`functions_grass.fxh:101-156`).
4. Material-map lookup: `materialTexCoords = bushelPosIS / IslandSize * alphaTexDims`; `matIdBlockSize = alphaTexDims.x / idTexDims.x`; `GetMaterialCoverageInfo(materialTexCoords, blockSize)` fetches the 2×2 material block (`cMaterialIDTex` R16G16_UINT: 6 IDs × 5 bits; `cMaterialAlphaTex`: 6 alphas × 5 bits / 31) with bilinear weights `(1-fx)(1-fy), fx(1-fy), (1-fx)fy, fx·fy`; `GetCoverageFromInfo(materialID)` = sum over the 4 texels × 6 slots of `(id == materialID) · alpha · weight` (`functions_terrain_internal.fxh:54-163`).
5. Loop `i = 31..0` over `cMaterials[8]` (32 `uint`: low 16 bits = material ID from the island material set, bits 16..20 = GroundType index resolved by `0x14a8c0ad0(CPropSets, materialTypeName)` and packed in `0x142576ae0` at `0x142576f01` as `materialID | ((groundTypeIndex & 0x1f) << 16)`):
   ```
   materialID = packed & 0xffff
   if materialID < 32:
       coverage = GetCoverageFromInfo(materialID, matInfo)       // 0..1
       totalCoverage += (1 - totalCoverage) * coverage           // accumulated, never used later
       if coverage >= 0.5 (GRASS_MATERIAL_COVERAGE_TRESHOLD, constants_grass.fxh:60):
           numTypes += 1
           if numTypes == 1:
               coverageDiscrete = uint((coverage - 0.5) / 0.5 * 3 + 0.5)   // 0..3, 2 bits
               groundTypes |= ((packed >> 16) & 0x1f) << 0
               groundTypes |= (coverageDiscrete & 3) << 10
           else if numTypes == 2:
               groundTypes |= ((packed >> 16) & 0x1f) << 5
               break
   ```
6. Drained marsh override: if `SampleVegetateMask(positionWS) > 0.5`:
   `groundType1 = groundType2 = 2` (`GRASS_GROUNDTYPE_FOR_DRAINED_MARSH`, constants_grass.fxh:13), `coverageDiscrete = 3`, `result |= 0x2000` (`GRASS_MAP_FLAG_DRAINED_MARSH`).
7. `result |= groundTypes & 0x1fff`; if `IsVisible(positionWS)` `result |= 0x8000` (`GRASS_MAP_FLAG_VISIBLE`); write `cGrassTileMap[texelPos] = result`. Bit layout (`constants_grass.fxh:62-66`, `functions_grass.fxh:77-97`):
   - bits 0..4 `GroundType1` (index into the 19 GroundTypes; 0 `All`, 1 `None`, 2 `Grass`, …);
   - bits 5..9 `GroundType2`;
   - bits 10..11 `coverageDiscrete` → decoded `Coverage1 = discrete/3 · 0.5 + 0.5 ∈ {0.5, 0.6667, 0.8333, 1.0}` (`functions_grass.fxh:263-264`);
   - bit 13 `0x2000` drained marsh; bit 14 `0x4000` updated by decal; bit 15 `0x8000` visible.
   - Note: `materialRandomValue` (generated_grass.fxh:38) and `totalCoverage` (line 52) are computed but unused in the shader.

#### A2. Kinds, colours and blade parameters from `prop_sets.xml` (`0x142424320`, `0x142425820`, `0x1424255f0`, `0x1424254c0`, `0x142425dd0`, `0x1425750f0`)

- `data/base/config/engine/prop_sets.xml` (137,036 B, `config.rda`; 117 moved the 1800 `prop_sets/` folder away, `ANNO117-05-CONFIG.md:172,595-623`):
  - 19 `<GroundTypes>` names in file order (indices 0..18): `All, None, Grass, Bushes, Bigbushes, Soil, Sand, Rock, Pebble, GrassDry, GrassDryHigher, GrassDryBushes, GrassGreen, GrassGreenHigher, GrassGreenBushes, Marsh, MarshGreen, Flowers, GrassOnly` (`prop_sets.xml:2-60`).
  - 12 `<PropSet>` entries, each with `Name`, three size blocks `Large`, `Medium`, `Small` (string table `0x145586518` = `"Large"`, `"Medium"`, `"Small"`; parser `0x142425820`), and optional `<Grass>` list. The three block strings are read in that order; `0x1424255f0` reads each block: `Radius +0x00`, `ThresholdMin +0x04`, `ThresholdMax +0x08`, `VegetateThresholdMin +0x0c`, `VegetateThresholdMax +0x10`, then children `Prop` into a vector at `+0x20/+0x28` (each `0x60` bytes, defaults `GroundType=""`, `Probability=100` at `+0x4c`, `MinScaleFactor=0.5` at `+0x50`, `MaxScaleFactor=1.5` at `+0x54`, `AdaptTerrainHeight=0` at `+0x58`, `Vegetate=0` at `+0x59`; `0x1424254c0` reads `FileName +0x00`, `GroundType +0x28`, `Probability +0x4c`, `MinScaleFactor +0x50`, `MaxScaleFactor +0x54`, `AdaptTerrainHeight +0x58`, `Vegetate +0x59`).
  - `<Grass>` contains `<GrassMaterial>` entries; `0x142425dd0` reads: `ColorBase1 +0x00`, `ColorBase2 +0x10`, `ColorTop1 +0x20`, `ColorTop2 +0x30` (4 floats each), `Glossiness +0x40`, `BladeHeight +0x44`, `BladeHeightVariation +0x48`, `BushelHeightVariation +0x4c`, `BladeWidth +0x50`, `BladeWidthVariation +0x54`, `BladeFlexibility +0x58`, `BladeFlexibilityVariation +0x5c`, `Density +0x60`, `DensityVariation +0x64`, `SpreadFrequency +0x68`, `SpreadAmplitude +0x6c`, `SpreadOffset +0x70`, `RimFadeFactor +0x74`. `0x142425820` groups them by `GroundType` in a map on the PropSet (`0x142437f30`) and **caps at 3 materials per GroundType** (`if count >= 3 skip`, `MAX_GRASS_MATERIALS_PER_GROUNDTYPE = 3`, constants_grass.fxh:7); count saved at record `+0x180`, materials at `groundTypeRecord + i*0x80` (0x142425c84/c9b).
  - **Unused tags:** `Density` and `DensityVariation` exist in all 49 records and are in the GPU struct (`GrassMaterial.Density`, `DensityHeightVariation`, constants_grass.fxh:45-46) but **no 117 shader reads them** (grep of extracted shaders: only the struct declaration and one comment at generated_grass.fxh:247). Density is set by quality/Level/bushel grid (A3), not by these tags.
- **Buffer build `0x1425750f0`** (called from environment renderer update `0x142571f40` at `0x142572468` when `env+0x6b1 != 0`; clears flag at the end):
  - Reads `CPropSets = [CPropManager 0x1472e7250 + 0x198]`; copies the ordered-map keys of `CPropSets+0x58` (PropSet names, `std::map`-style ordered tree, lexicographic) into `env+0x7b0` (`0x1425751b4-0x142575234`); `numGroundTypes = (q[CPropSets+0x48]-q[CPropSets+0x40])>>5` (19).
  - Allocates `cGroundToGrassTranslation` = `numPropSets · numGroundTypes · 16` bytes (`t3*t2*16`, `0x142575268`) = `19·12·16 = 3,648` bytes (quality/PropSet counts from the shipped file), uploads as `"Grassblade Ground to Grass Materials Buffer"` (`0x14559bea8`, `0x14257536c` on `0x1424703d0`) to `env+0x760`.
  - Allocates `cGrassMaterials` = `Σ GrassMaterials` × 128 bytes (`0x142575393`, `0x1425753e6` on `0x1424703d0`, name `"Grassblade Materials Buffer"` `0x14559bed8`) to `env+0x768`. Each record is the 128-byte GPU struct of `constants_grass.fxh:26-56` (16 floats colours at 0..0x3f, then the 16 float/uint fields in parser order at 0x40..0x77, padding 0x78..0x7f).
  - Table index `idx = propsetIdx * numGroundTypes + groundTypeIdx` (outer loop PropSet in name order, inner loop GroundType in file order; `0x142575649 home_18 = v27*s_390`, `0x142575a57` increments per ground type). Each 16-byte entry (`0x142575a0e-0x142575a3b`):
    ```
    dword0 = (matIdx0 << 16) | count_low8          // count 0..3
    dword1 = (matIdx2 << 16) | matIdx1             // shader reads .y low16 as materialIds[1], .y high16 as materialIds[2]
    dword2, dword3 = 0 / unused (count ≤ 3)
    ```
    Shader decode (`SelectMaterial`, functions_grass.fxh:377-441): `numMaterials = min(x & 0xffff, 3)`; `materialIds[0] = (x>>16)&0xffff`, `materialIds[1] = y&0xffff`, `materialIds[2] = (y>>16)&0xffff`; material indices are indices into `cGrassMaterials` (built in the same nested order, `s_420` values = `(v55-s_438)>>7`).

#### A3. Where kinds and density of generated grass come from — summary

- **Kind at a place:** terrain material map (`MaterialIDs2`/`MaterialAlphas2`, 6 layers) → up to 2 GroundTypes per bushel texel by coverage ≥ 0.5 (`csUpdateGrassTile`); the **material** within that GroundType: `SelectMaterial` picks by `randomMaterial <= coverage` between GroundType1 and GroundType2 (`coverage` from coverageDiscrete, A1), then among the 1..3 `<GrassMaterial>` entries of `(IslandPropset, GroundType)` by cumulative noise strength:
  ```
  strength_i = max(0, sample(cNoiseTex2, alpha, positionWS.xz * SpreadFrequency_i * 0.01) * SpreadAmplitude_i + SpreadOffset_i)
  cumulative_i = Σ_{j<=i} strength_j ; total = Σ_j strength_j
  material = first i with cumulative_i > 0.5 * total  (else materialIds[0])
  ```
  If `numMaterials == 0`, `materialId = 0xffffffff` and the vertex is set to `FLT_NAN` (discarded). `IslandPropset` (8-bit field) is the index of the PropSet name in the sorted `env+0x7b0` list; `0x142576330` finds it by comparing `q[object+0x20]` (a `std::string` on the session/island object returned by `0x14a9c0d30`) with each `env+0x7b0` entry (`0x142576489-0x1425764d3`); the source of that string (island `SessionSettings/VegetationPropSetName`, reader `0x1438c75d0` at `0x1438c78f8`, default `"Default"` at `0x145441810`, stored `+0x68`) is a lead for the string's origin (the direct link `+0x68` → `object+0x20` was not read; see UNKNOWN).
- **Density:**
  - Quality `q` from Object level (`0x142572cd0` → `0x145599818 {0,1,2,3,3}` → `0x1425762c0 min(,5)`); shipped q ≤ 3.
  - `GRASS_BUSHELMAP_BUSHEL_PER_MAPTILE[q]` `B` = 0,16,32,32,32,32 (exe `0x145591380`, shader `shared_grass.fxh:23`); `GRASS_MAX_TERRAIN_NODE_LEVEL[q]` = 0,4,5,6,6,7 (exe `0x145591398`, `shared_grass.fxh:20`); levels processed are `0 .. maxLevel-1` (`0x142575d1c`, `0x142501f70` loop increments while `level+1 < maxLevel`/`<= maxLevel` semantics: `0x14257619d v13+1 < maxLevel`, `0x1425020ee v16+1 <= maxLevel`).
  - Each terrain node patch has `B²` bushels across a square of `PatchSize` world units; each visible bushel emits `S(q, Level)` blades:
    ```
    PatchSize = i[terrainObj + 0x1d0] << Level          // 0x1425767d0/0x1425767e2; writer/value of +0x1d0 UNKNOWN
    S(q, Level) = CalculateGrassBushelSize(q, Level):
        q=0        -> 0
        q in 1..3  -> {1,4,16,32,48,64}[Level]          // Level 0..5 (maxLevel-1)
        q in 4..5  -> {1,4,16,64,128,256,512,1024}[Level] // Level 0..6 (array has 8 entries)
        other      -> 0
    blades per patch = B² · S(q, Level)
    blades per tile (density) = S(q, Level) · (B / PatchSize)²
    ```
    (`shared_grass.fxh:20-62`; `csGenerateBushels` line 169; `vsGrass` line 222). If `i[obj+0x1d0] == 1`, quality 3 gives Level 0..5 densities 1024, 1024, 1024, 512, 192, 64 blades/tile; with general base `b = i[obj+0x1d0]`, divide by `b²`. Vertices per blade: `max(minV[q], maxV[q] - 4·Level)` with minV `{0,3,3,5,5,5}`, maxV `{0,7,9,13,17,21}` (`shared_grass.fxh:21-22`; functions_grass.fxh:287-290).
  - `GrassBushelMap` texture (`0x142575af0`, name `"GrassBushelMap"` `0x14559be88`, stored `env+0x748`): width = height = `t1 = u16(B·3·8)` (row `0x142575b4f: t1 = i[i[env+0x7d0]*4+0x145591380] * 3 * 8`, guard `max(1,t1)`), i.e. 384×384 for q=1, 768×768 for q≥2; recreated whenever quality changes (`0x1425762c0`).

#### A4. Bushel generation — `csGenerateBushels` (`generated_grass.fxh:146-209`)

- Dispatched from grass render callback `0x142501bb0` per level: technique 24 (`0x1424e9790(effect,24)`, `ba 18 00 00 00` at `0x142502004`), groups `(B/8, B/8, countLevel)` (`0x1425020b7`); `cbGrassRootConstantsRendering` set to `cNodeLevel = Level`, `cBushelBufferOffset = cumulative bushel offset of previous levels`, `cInstanceStartOffset`/`cBushelBufferOffset` taken from level sums (`arg1+0x2e8..0x2f4`).
- Per tile of `cGrassTiles` (Visible Grass Tiles, environment `+0x798` vector, uploaded by `0x142575c60` as `"Visible Grass Tiles"` `0x14559bf40` at `0x142576276`) and per cell `dtID.xy ∈ [0,B)²`:
  ```
  map = cGrassTileMap[texelPos]                               // texelPos from A1 step 2
  isVisible = (map & 0x8000) != 0 && map != 0
  packed bushel = TileId(10 bits) = dtID.z + cInstanceStartOffset
                | PositionTlS.x(5 bits) = dtID.xy.x
                | PositionTlS.y(5 bits) = dtID.xy.y
                | GroundType(12 bits) = map & 0x0fff
  ```
  Visible bushels are appended to `cBushelBuffer` with one wave-aggregated atomic add to `cIndirectDrawArgs` word at `offset = Level*16 + 4`: `InterlockedAdd(offset, countVisible * S(q,Level), writeIndex)`; lane index = `writeIndex / grassBushelSize + thisLaneOffset + cBushelBufferOffset`. Thread `(0,0,0)` writes indirect args: `+0 = verticesPerBlade(Level)`, `+8 = 0`, `+12 = 0` (and the atomic word `+4` ends as `InstanceCount = count · S(q,Level)`).

#### A5. One blade — `vsGrass` (`generated_grass.fxh:215-610`)

Inputs: `instanceID = SV_InstanceID + cInstanceStartOffset`; `bushelSize = S(cGrassQuality, cNodeLevel)`; `bushelId = floor(instanceID / bushelSize) + cBushelBufferOffset`; `bladeInBushelID = instanceID % max(bushelSize, 1)`; bushel record unpacked (TileId, PositionTlS 5+5 bits, GroundType 12 bits); placement record from `cGrassTiles[TileId]`.

1. **Bushel position (patch space, tiles/world units):**
   ```
   bushelPositionPaS = (float2(PositionTlS) / B) * PatchSize
   bushelPositionIS  = PatchPositionIS + bushelPositionPaS
   ```
2. **Fractal blade offset (base-4 digits of bladeInBushelID):**
   ```
   offsets[4] = {(0,0), (1,1), (0,1), (1,0)}
   maxOffset  = (PatchSize / B) * 0.5
   bladeOffset = (0,0); digit = bladeInBushelID
   repeat Level times:
       bladeOffset += offsets[digit % 4] * maxOffset
       digit /= 4 (integer)
       maxOffset /= 2
   ```
   (range: each axis stays inside the bushel cell; 4^Level cells for full coverage; if `bushelSize < 4^Level` only the first `bushelSize` base-4 cells are used.)
3. **Seed and random nibbles (exact order; `TeaRand5Rounds` functions.fxh:1064-1079 = 5 rounds TEA with delta `0x9e3779b9`, keys `0xa341316c, 0xc8013ea4, 0xad90777d, 0x7e95761e`; `randBitsFloat` = `(randomBase & ((1<<n)-1)) / ((1<<n)-1)`, then `randomBase >>= n`, functions_grass.fxh:445-458):**
   ```
   randomSeed = uint2((bushelPositionIS + bladeOffset) * B)       // HLSL float->uint truncation
   randomValue = TeaRand5Rounds(randomSeed.x, randomSeed.y)
   randPosDir      = bits4 * 2π            // [0, 2π) rad
   randPosOffset   = bits4 * 0.20          // [0, 0.20]
   randRotation    = bits4                 // [0,1]
   randScale       = bits4 * 2 - 1         // [-1,1]
   randStiffness   = bits4 * 2 - 1         // [-1,1]
   randColor       = bits4                 // [0,1]
   randWidth       = bits4 * 2 - 1         // [-1,1]
   randWindOffset  = bits4                 // [0,1]   (8 nibbles = 32 bits consumed)
   randomMaterial  = randBitsFloat(TeaRand5Rounds(randomSeed.y, randomSeed.x), 4) // [0,1]
   randomSeed      = uint2(bushelPositionIS * B)
   randBushelHeight= randBitsFloat(TeaRand5Rounds(randomSeed.y, randomSeed.x), 8) * 2 - 1 // [-1,1]
   ```
4. **Blade world position:**
   ```
   BUSHEL_SPREAD = (cGrassQuality == 5) ? 0.7 : 0.2
   offsetPaS = bladeOffset + float2(cos(randPosDir), sin(randPosDir)) * sqrt(randPosOffset) * BUSHEL_SPREAD
   bladePositionWS = PatchSpaceToWorldSpace(placement, bushelPositionPaS + offsetPaS)
                   = IslandSpaceToWorldSpace(placement, PatchPositionIS + bushelPositionPaS + offsetPaS)
   ```
   (offset radius ≤ 0.4472·0.2 = 0.0894 tiles for q<5, ≤0.313 tiles for q=5; `bushelPositionHexOffsetPaS` generated_grass.fxh:240 is computed and **never used**).
   Then clump displacement: `cd = -sample(cClumpMap, cLinearWrapSampler, bladePositionWS.xz * 0.23, 0).rg`; `bladePositionWS.xz += cd * 0.05`; `clumpLength = length(cd)`; `bladePositionWS.y = SampleTerrainHeightNormal(bladePositionWS).height` (`generated_grass.fxh:300-311`).
5. **Material choice:** `SelectMaterial(bushel.GroundType, IslandPropset, bladePositionWS.xz, randomMaterial=trueRe-random per blade, materialId, rimScale)` as A3; if materialId 0/0xffffffff → `output.Position = FLT_NAN; return` (no blade). `rimScale = 1` if GroundType2 has grass (`translation[propset*numGT+gt2].x & 0xffff > 0.001`), else `smoothstep(0.5, 0.8, coverage)` then `(rimScale - 0.5)/0.5` (`functions_grass.fxh:397-408`).
6. **Scale / size / colour:**
   ```
   bushelSizeNext = (Level == maxLevel-1) ? 0 : S(q, Level+1)
   fadeOutScaling = (bladeInBushelID >= floor(bushelSizeNext / 4)) ? PatchLODTransitionValue : 1
   scale = BladeHeight * (1 + BladeHeightVariation*randScale)
         * (1 + BushelHeightVariation*randBushelHeight)
         * fadeOutScaling * lerp(1, rimScale, RimFadeFactor)
   scale *= RemapClamp(clumpLength, -1, 1, 0.75, 1.5)       // RemapClamp functions.fxh:1987-1991
   vegetateMask = SampleVegetateMask(bladePositionWS)
   scale *= 2 * (max(vegetateMask, 1 - vegetateMask) - 0.5)  // range 0..1
   ```
   (`PatchLODTransitionValue = unpack(5 bits)/5` — note shader divides by NUM_BITS_GRASS_LOD_TRANSITION = 5, functions_grass.fxh:54-55; packed by `0x1425626d0` as `int(clamp(2*(f[node+0x64]-0.5),0,1)*5) & 0x1f`.)
   ```
   bladeWidth = BladeWidth * (1 + BladeWidthVariation*randWidth) / scale * 2^Level   // pow(2, Level) **[WRONG, 2026-12-31 Job 261: generated_grass.fxh:371 uses CalculateGrassBladeWidthFactor(lodValue); functions_grass.fxh:294-297 pow(2,level) with float→uint lodValue, factor 1 for camDist<76 m and 2 at ≥76, not 2^Level.]**
   tanFOV = camera.FOV.z ; camDistanceWS = 10 + AbsPow(length(bladePos - camPos), 0.9)
   sizeFactor = camDistanceWS * tanFOV / REFERENCE_VIEWPORT_HEIGHT * 3*3*2
   bladeWidth = max(bladeWidth, sizeFactor)
   flexibility = BladeFlexibility * (1 + BladeFlexibilityVariation*randStiffness)
   ```
   Blade ribbon (`CalculateVertexPositionOS`, functions_grass.fxh:324-373): `y = max(0, 1 - floor((vertexID+1)/2)/floor(numVertices/2))`; `x = (1 - y^3) * width * 0.5 * (vertexID even ? +1 : -1)`; `z = 0`; UV = `(x/width + 0.5, y)`; normal = `normalize(x, 1, 0)`. Lean quaternion: axis X angle `flexibility * y * 2π`; yaw quaternion: axis Y angle `clumpAngle + randRotation·2π·0.3 - 0.3π`, with `clumpAngle = -atan2(-cd.y, cd.x)` (AngleFromVector); blended towards camera-facing `viewAngle` by `lodValue = saturate((camDistance - 12)/64)` (`CalculateLodValue` 274-283); rotated by terrain normal. Wind: gust `Remap(CurrWindGustStrength,0.9,1.1,0.7,1.3)*cCurrWindStrength*0.5`, high-freq `Oscillate((timer + randWindOffset)*10)*0.03*cCurrWindStrength`, lean axis `normalize(float3(windDir.y,0,-windDir.x))` angle `(gust + lerp(highFreq,0,lod))*π*0.1`; same for last frame position. Position = rotated vertex × scale + bladePositionWS; if `puddleFactor > 0.1` y -= `0.2*saturate(puddleFactor)`. Base/top colour = `lerp(ColorBase1, ColorBase2, randColor)` / `lerp(ColorTop1, ColorTop2, randColor)`, mixed by `y`, gamma→linear, mixed to `SampleTerrainCoarseAlbedo` by `terrainColorFactor` (`lodValue`, or 0 for Albion & vegetate>0.8; Egypt mixes terrain toward linear(90,90,50)/255 by vegetateMask), × `SampleTintMap`, wildfire char, wetness darkening, wind boost (`×(1+(gust-1)*1.9*windStrength)`), gloss = `material.Glossiness` max/min 0.9, wetness gloss; output alpha 1 (`generated_grass.fxh:447-547`; shading: `GrassShading` 614-642, albedo `saturate(color)*colFactor` with `surfaceColorFactor[8]={1,0.8,1,0.6,1,0.8,1,1}` interpolated by UV.x*6).

#### A6. Decal hide/show — `csUpdateGrassTileOnDecal` (`generated_grass.fxh:98-142`, `functions_grass.fxh:195-235`)

- Launched by `0x1425771e0` (technique 23, `ba 17 00 00 00` at `0x142577744`, groups `(B/8,B/8,count)`) for the pending tile records that overlap a decal render object with `(b[decal+0x75] & 1)` (gate bit; config tag `GenerateGrassOnDecal` +0x108 is read by `0x14232afa0`; its writer to +0x75 bit0 is not in visible code, see UNKNOWN) and AABB overlap with decal rect `[decal±extents+1]` (`0x142577344-0x14257740a`, using packed tile bounds).
- `CheckDecal(posWS)`:
  ```
  corner00 = M · (-0.5,0,-0.5,1); corner10 = M · (0.5,0,-0.5,1); corner01 = M · (-0.5,0,0.5,1)
  edgeU = corner10.xz - corner00.xz; edgeV = corner01.xz - corner00.xz; p = posWS.xz - corner00.xz
  posDS.x = dot(p, edgeU) / |edgeU|² ; posDS.y = 1 - dot(p, edgeV) / |edgeV|²
  totalSize = (|edgeU|, |edgeV|)
  gridSize = max(1, floor(totalSize - 0.001))
  if abs(abs(M[0][2]) - abs(M[0][0])) < 0.2: gridSize = floor(gridSize/(√2/2) + 0.5) * (√2/2)   // ClosestLengthInDiagonal
  relativeMargin = ((totalSize - gridSize)/2) / totalSize
  if posDS outside [relativeMargin, 1-relativeMargin]: isInDecal = false; alpha = 0
  else: isInDecal = true; alpha = sample(decal material cModelDiffTex, point clamp, posDS).a
  ```
- Compute: if `!isInDecal` return (tile unchanged). `DECAL_GRASS_ALPHA_THRESHOLD = 0.2`. If `(map & 0x4000)==0 && alpha < 0.2` → set `0x8000` visible. If `alpha > 0.2` → clear `0x8000`. Set `0x4000` (`UPDATED_BY_DECAL`). Write `cGrassTileMap[texelPos]`. (Note: on later updates a tile already marked updated is only hidden when alpha > 0.2; alpha < 0.2 does not re-show it; tile recomputation after freeing via `0x142572d50` sets bit 14 clear again.)
- Decal update `0x14256b8b0` (called from `0x142328220`/`0x1424d4070`): when a decal with `+0x75 & 1` changes position/extents, it calls `0x142573120` on the old and new decal rect (`0x14256ba6c`, `0x14256bab5`), freeing covered grass tiles so they are re-evaluated next frame.
- `0x14256b230` (decal render object creation) clears bits 0..2 of `+0x75` (`and b[+0x75],0xf8` at `0x14256b343`); no visible writer sets bit 0 (protected caller `0x14a4d3050` / other paths UNKNOWN).

---

### B. Scattered small plants / props (`prop_sets.xml` `<Prop>` + `prop_generate.fx` + `0x14245f030`)

#### B1. Kinds and `<Prop>` records

- The same `prop_sets.xml` PropSet blocks (`Large`, `Medium`, `Small` each with `Radius`, `ThresholdMin/Max`, `VegetateThresholdMin/Max`, and vector of `0x60`-byte `Prop` entries) are used. `0x14245e770` takes the page object `r1` (`0x1423d9a50(W,x,z)` terrain page), then `v10 = q[r1+0x250]`, iterates entries `v63` at `v10+0x20` (stride 8 pointers) and for each of the three blocks at `q[v63+0x20] + 0x20 + s_c0`, `s_c0 = 0, 0x30, 0x60` (`< 0x90`), requires `Radius > 0` and non-empty `Prop` vector (`0x14245ed80-0x14245edcd`). Each block is passed as `arg7` to `0x1425c7080`: `Radius = f[arg7]`, `ThresholdMin = f[arg7+4]`, `ThresholdMax = f[arg7+8]`, `VegetateThresholdMin = f[arg7+0xc]`, `VegetateThresholdMax = f[arg7+0x10]`, all divided by 255 when copied to `cbPropGenerate` (`0x1425c745d-0x1425c7496`).
- How `VegetationPropSetName` (`0x1438c75d0` +0x68) selects the PropSet pointer inside `v63+0x20` was **not** followed (protected/UNKNOWN); the parser `0x142424320` and sorted PropSet-name map `CPropSets+0x58` are proven.

#### B2. Density map and GPU scatter (`prop_generate.fx`, `0x14245e770`, `0x1425c6750`, `0x1425c7080`)

1. **Chunk rect and tree circles (`0x14245e770`):** chunk cell coordinates `(arg2, arg3)`, cell size `g = i[propHelper+8]`; `rectMin = (arg2*g, arg3*g)`, `rectMax = (rectMin.x+g, rectMin.y+g)`; page `r1 = 0x1423d9a50(W, center)`. Scans cells in neighbourhood `[arg2-1..arg2+1] × [arg3-1..arg3+1]` of the prop cell grid (`v18+0x2b0`), takes props whose config kind (`cfg+0x38`) is 4 or 5 (trees/special trees), checks `((prop+0xf0)>>28)&1` or `s_b4 >= 0.4` (`0x14245eba2`), computes AABB half extents via `0x1424ae200(prop,&min,&max)`, radius `r = max(extentX, extentZ)`, pushes 12-byte `{center.x, center.z, r}` into `chunk+0x320` vector. Calls `0x1425c6750(CPropManager, &chunk+0x320, &rectMin, &rectMax)`.
2. **Density techniques 0..3 (`0x1425c6750`):**
   - Technique 0 `PropDensityDefault` (`0x1424e9790(effect,0)` at `0x1425c695b`): for each 12-byte circle record in `cStaticPropInstanceData` (up to 2048 float4; first entries copied at `0x1425c6a15`), draws a quad with `psPropDensity`: `gradient = 1 - length(posPS - centerPS) / radiusPS.x`, `clip(gradient)`, output `r=gradient, g=1`, additive blend (`ONE_ON_ONE_RGBA_BLEND_STATES`, prop_generate.fx:470-480) into `RTT_PROP_DENSITY_MAP`.
   - Technique 1 `PropDensityVegetate` (`0x1424e9790(effect,1)` at `0x1425c6d2e`, dispatch `(8,8,1)` at `0x1425c6d71`): for thread `dtID`: `positionWS = rectMin + (dtID.x/128·chunkSize.x, 0, (128-dtID.y)/128·chunkSize.y)`; `mask = SampleVegetateMaskEx(pos)`; `density = (mask, mask>0 ? 1:0)`; `cRWDensityMRT[dtID.xy] = max(old, density)` (`prop_generate.fx:151-170`).
   - Techniques 2/3 `PropDensityBlurH`/`V` (`0x1425c6e1d`/`0x1425c6f1c`): 7-tap Gaussian, symmetric loop `i = -(N-1)..N-1` sampling `cDensityMRT.r` at `texCoord + direction·i·texelSize`, weights `[0.071303, 0.131514, 0.189879, 0.214607, 0.189879, 0.131514, 0.071303]`, normalized by sum of weights; output `.r = c`, `.g = unblurred cDensityMRT.g` (`prop_generate.fx:200-270`).
3. **Generate settings (`0x1425c7080`, string `"GenerateDynamicProps"` `0x14559fa48`, called from `0x14245e770` at `0x14245edcd`):**
   ```
   v7 = (q[page+0x10] != 0) ? f[q[page+0x10]+0x24] : 1.0
   spacing = f[settings+0xc0] * Radius * v7
       // settings+0xc0 = Object-level GPU prop spacing: 3.0/2.5/1.8/1.4/1.0 for Object levels 0..4 (ANNO117-ENGINE-SETTINGS.md:181-194)
   hexX = 2 * spacing
   hexY = sqrt(3) * 0.5 * hexX * 0.75
   cCircleRadius   = spacing
   cHexagonOffset  = (hexX, hexY)
   cCircleCount    = (ceil((rectMax.x - rectMin.x)/hexX) + 1, ceil((rectMax.y - rectMin.y)/hexY) + 1)
   cThresholdMin/Max              = block.ThresholdMin/Max / 255
   cVegetateThresholdMin/Max      = block.VegetateThresholdMin/Max / 255
   cMatIDBlockSize                = i[page+0xbc]
   ```
   Then dispatches technique 4 `PropGenerateInit` (`0x1424e9790(effect,4)`, 1 group: `cGeneratedProps[0].Type = 0`) and technique 5 `PropGenerateProps` (`0x1424e9790(effect,5)`, groups `((countX+7)/8, (countY+7)/8, 1)` at `0x1425c757f`).
4. **Hex grid and jitter (`csPropGenerateExecute`, `prop_generate.fx:282-465`):**
   ```
   if dtID.x >= countX || dtID.y >= countY || dtID.z > 0: return
   posX = rectMin.x / hexX ; posY = rectMin.y / hexY
   startIndexX = (uint)(rectMin.x / hexX) - ((posX > 0 && frac(posX) == 0) ? 1 : 0)
   startIndexY = (uint)(rectMin.y / hexY) - ((posY > 0 && frac(posY) == 0) ? 1 : 0)
   startPosX = startIndexX * hexX + spacing ; startPosY = startIndexY * hexY + spacing
   uneven = startIndexY + dtID.y
   startPosX += (uneven % 2 != 0) ? spacing : 0
   positionWS = (startPosX + dtID.x*hexX, 0, startPosY + dtID.y*hexY)
   positionWS.x += (Rand(positionWS.x, positionWS.z) - 0.5) * spacing
   positionWS.z += (Rand(positionWS.z, positionWS.x) - 0.5) * spacing   // uses the NEW x
         Rand(a,b) = frac(sin(dot(float2(a,b), float2(12.9898, 78.233))) * 43758.5453)   // functions.fxh:1148-1151
   if positionWS.x < rectMin.x || >= rectMax.x || positionWS.z < rectMin.y || >= rectMax.y: return
   ```
5. **Density, type, thresholds (`prop_generate.fx:335-356`):**
   ```
   texCoords = ((x - rectMin.x)/(rectMax.x - rectMin.x), 1 - (z - rectMin.y)/(rectMax.y - rectMin.y))
   d = cDensityMRT[texCoords].r * cDensityMRT[texCoords].g
   type = SampleVegetateMaskEx(positionWS) > 0.7 ? 1 : 0
   thMin = type==1 ? cVegetateThresholdMin : cThresholdMin
   thMax = type==1 ? cVegetateThresholdMax : cThresholdMax
   if d < thMin || d > thMax: return
   ```
6. **Height / slope (`prop_generate.fx:358-402`):**
   ```
   hc = UnpackTerrainHeightSample(height at pos)
   h0/h1 = height at pos ∓ (spacing,0,0); h2/h3 = height at pos ∓ (0,0,spacing)
   UnpackTerrainHeightSample(h) = h.x*256 - 128 + (h.y*4 - 2)      // functions_terrain.fxh:311-319
   if any(h0..h3) < 0: return
   slope_i = |h_i - hc| * 100 / spacing
   if |slope_1 - slope_0| > 35 || |slope_2 - slope_0| > 35 || |slope_3 - slope_0| > 35: return
   positionWS.y = hc
   ```
7. **Material slot (`prop_generate.fx:404-455`):** `positionOS = IslandPositionToOS(positionWS, cTrnIslandMatrix0Inv.xyz, cTrnIslandMatrix1Inv.xyz)`; `texCoords = positionOS.xz / cTrnBakeMatTexelSizeWS`; `GetMaterialCoverageInfo(texCoords, cMatIDBlockSize)`; loop `i = 1023..0` (descending) over `cMaterials[i]` uint4, slots `j = 3..0`: skip `materialID > 32` or coverage 0; `currentOpacity = opacity * coverage`; if `currentOpacity > materialOpacity` → `materialIndex = i*4+j`, `materialOpacity = currentOpacity`; `opacity *= (1 - coverage)`. Output record `GeneratedProp { Type = type (0/1), Position = positionWS, Material = materialIndex }` (32 bytes) appended via `InterlockedAdd(cGeneratedProps[0].Type, 1)` (`idx = count+1`).
8. **CPU spawn of real prop cfg (`0x14245f030`):**
   - Reads generated props from output buffer (`arg2+0x20` job/map object; count `i[r2]`, clamp `n = min(count, 383)`).
   - For each `GeneratedProp` at `r2 + n*32`: `Material = i[rec+0x10]`; maps to ground-type index `g = q[arg2+8]+0x28[Material]`; if `g == 1` (`None`) skip (`0x14245f19e`).
   - **Hash/seed:** let `x = Position.x`, `z = Position.z` (floats); `v0 = uint(int(x*100))` (from `-int(x * -100)`), `v1 = uint(int(z*100))`; 5 rounds of the same TEA mix as `TeaRand5Rounds(v0,v1)`:
     ```
     for 5 rounds:
        v0 += ((v1<<4)+0xa341316c) ^ (v1+0x9e3779b9) ^ ((v1>>5)+0xc8013ea4)
        v1 += ((v0<<4)+0xad90777d) ^ (v0+0x9e3779b9) ^ ((v0>>5)+0x7e95761e)
     H = v1 (uint32)        // 0x14245f206-0x14245f2e9
     ```
     **WRONG, 2026-12-31: it is 4 rounds, not 5** (four times both lines stand one after the other from `0x14245f206` to `0x14245f2e6`, which makes the number that decides which plant
     grows at a place). The rest of this point is confirmed 2026-12-31: `% 100`, the running sum, `% 65535`, sizes, the turn. Our program: `rust/files/src/small_plants.rs`
     (grass and small plants on the ground of a work area). Found again by the keys `0xa341316c` and `0xc8013ea4`.
   - **Choice among `<Prop>` entries of the active block** (`entries = q[q[arg2+0x10]+0x18]`, stride `0x60`, count `(end-start)/96`): `r = H % 100`; cumulative `c = 0`; in order, for entries where `(GroundType == 0 || GroundType == g)` and `Vegetate == (rec.Type != 0)` and `Probability != 0`: `c += Probability`; if `r < c` select this entry and stop. If no entry reaches `r`, nothing is spawned. (Sum of matching probabilities may be <100 or >100; exact code adds only entries passing these tests.)
   - **Per-entry gates and scale:** selected entry must have `q[entry+0x20] != 0`, `b[cfg+0xbc] == 2` (`0x14245f39c`), and `0x142463230(arg1, &pos, f[cfg+0x5c]) > 0.33` (`0x14245f3d3`, body of `0x142463230` not decoded). **Flowers special case:** if the GroundType name string at `CPropSets+0x40 + g*32` equals `"Flowers"` (bytes `46 6c 6f 77 65 72 73`), a candidate effect path `"data/base/graphics/library/effects/animals/butterfly_swarm_large_01.cfg"` (`0x1455885f0`) with threshold `0.009` is used; a `RandomFromPos` value from `Position` (443.85/19.19 hash, `0x14245f4ad-0x14245f4e1`, same structure as `functions_random.fxh:72-78`) picks it when `< 0.009`.
   - **Scale and yaw:** `t = (H % 65535) / 65535`; `scale = (1 - t) * MinScaleFactor + t * MaxScaleFactor`; quaternion `(x=0, y=-sin(π·t), z=0, w=cos(π·t))` (yaw by `-π·t` rad); new prop object built by `0x14255c2b0(arg1, entry.cfg, &pos, 29, session)`; sets `+0xfc |= 0x4000`, `+0x118 |= 1`; if `AdaptTerrainHeight` (`entry+0x58`) == 0 sets `+0xf0 |= 0x1000000`; if cfg kind (`+0x38`) in `{2,3,8,14}` sets `+0xfc |= 0x800`; registers via `0x1423bac60(arg1+0x3d0, ...)` and `0x14245c570` (`0x14245f655-0x14245f877`).
   - If `CPropManager+0x192` is 0 the 40-byte job record is queued (`+0x378` vector) and run later from `0x1424580e0` at `0x14245822a`; otherwise `0x14245f030` is called immediately (`0x14245ee1f`).

---

### C. Removal: building, street, decal, felled tree

#### C1. Prop visibility map layout and sampling

- Per session/island prop helper (`0x142456d70`, stored `[session+0x70]`): CPU bit grids at `+0x150` (hide: `+0x140` width bits, `+0x144` height, `+0x148` stride words), `+0x170` (remove: `+0x160/164/168`), `+0x190` (delete: `+0x180/184/188`), `+0x1b0` (block: `+0x1a0/1a4/1a8`), each `uint32` bitsets; GPU textures at `+0x288` (hide) and `+0x290` (block). `0x14245e0c0` creates `PropVisibilityHide_%d` (`0x145588830`) and `PropVisibilityBlock_%d` (`0x145588860`) via protected `0x14af8edb0`, dimensions: width words `u16((tileW*4 + 31)>>5)`, height `tileH` (`w[terrain+0x164]`/`+0x166` = terrain width/height in tiles), buffer `widthWords·height·4` bytes, r32ui (`0x14245e14b`, `0x14245e17c`, `0x14245e229`); called from `0x14247a360` at `0x14247a56b`.
- `SamplePropVisibilityMap(posWS)` (`functions_prop.fxh:22-58`): `d = frac(posWS.xz)`; choose subtile: if `min(d.x,1-d.x) < min(d.y,1-d.y)` → `subtile = d.x < 0.5 ? 2 : 0` else `subtile = d.y < 0.5 ? 3 : 1`; `pixel.x = clamp(posWS.x,0,cTerrainSize.x-1)*4 + subtile`; `pixel.y = cTerrainSize.y - clamp(posWS.z,0,cTerrainSize.y-1) - 1`; `ExtractBitFromGrid(tex,pixel)`: bit = `pixel.x % 32`, word = `(pixel.x/32, pixel.y)`, returns bit of r32ui texel; `.r = hide`, `.g = block` (both 1.0/0.0).
- `IsVisible(posWS)` (`functions_grass.fxh:160-191`): `vis = SamplePropVisibilityMap(posWS.xyy)`; `ok = (vis.x == 0 && vis.y == 0)`; `border = 0.2`; `fx = frac(posWS.x)`, `fy = frac(posWS.y)` (positionWS float2 = world x,z); if `min(fx,1-fx) < 0.2`: sample at `(floor(x) + (fx<0.2 ? -0.25 : (fx>0.8 ? 1.25 : 0)), floor(z)+0.5)` and AND `(vis.x==0 && vis.y==0)`; if `min(fy,1-fy) < 0.2`: sample at `(floor(x)+0.5, floor(z) + (fy<0.2 ? -0.25 : (fy>0.8 ? 1.25 : 0)))` and AND; return ok. Result: a bushel cell is visible only if own subtile and the neighbouring tile's subtile across any border closer than 0.2 tiles have neither hide nor block.
- Scattered props: `model_plant.fx:22` and `model_grass.fx:22` define `ENABLE_PROP_VISIBILITY_TEST`; `model_common.fxh:212-218` calls `TestPropVisibility(currPositionWS)` if `GetTestPropVisibility(instanceData) = (instanceData.Data.x >> 2) & 1` (`functions_model.fxh:76-79`). `TestPropVisibility` (`functions_prop.fxh:63-76`): `qx = pos.x + sin(pos.x*23)*0.3`, `qz = pos.z + sin(pos.z*23)*0.3`; sample visibility; if hide >0 or block >0 set `positionWS = FLT_NAN` (vertex clipped). `model_tree.fx` has no `ENABLE_PROP_VISIBILITY_TEST` (no TestPropVisibility call for trees).

#### C2. Visibility records from cmd 173 (`0x1422d6c90` → `0x1422e6640` → `0x142459b10` → `0x14245d110`)

- `0x1422d6c90(world, session, rectDesc, arg4, arg5, rawAction, flags, arg8)` queues through a command buffer or calls `0x1422e6640`; `0x1422e6640` clips/normalises the rect (direct tile rect or `flags & 8` AQ diagonal conversion with half-extents) and fills a rect descriptor `{int x1,y1,x2,y2; byte mode(+0x10: 0 tile rect, 1 AQ rect)}`; then `0x142459b10(propHelper, rectDesc, arg3, rawAction, flags, arg8)`.
- `0x142459b10` calls `0x14245d110(propHelper, rectDesc, arg3, rawAction)` first; then if `flags & 5` calls `0x14245c690(propHelper, rectDesc, arg3, rawAction, flags)` (scattered/tree prop changes; mask bits: bit2 skips tree-kind skip, bit1 skips grass-kind skip, bit0 skips kind 4/5 filter — with flags=4 only kinds 4/5 pass; with flags 7/15 all vegetation kinds pass; config flag `+0x3c & 0x10000000` always skipped); then if `flags & 2` does tile-overlap work (`0x142267830`/`0x1423ec8c0`).
- `0x14245d110`: rect normalised (mode 0: four ints at +0,+4,+8,+0xc = `{Left,Bottom,Right,Top}`; mode 1: AQ packed half coordinates -> normal rect); then **action filter** (`0x14245d28f` — **WRONG address, 2027-01-01 (deepseek): bytes start at `0x14245d28d`; same bytes, same semantics 0/1/7/8**: `cmp al,1; jbe ok; sub al,7; cmp al,1; ja skip_visibility` → raw actions 0,1,7,8 only):
  - raw action 0 = HIDE, 1 = SHOW, 7 = BLOCK, 8 = UNBLOCK.
  - For 0/1/7/8: stores rect at stack, calls `0x142573120(propHelper, rect)` **free grass tiles**; packs 8-byte record with `0x1424a52c0(descriptor, out, rect, &action, &flags)`:
    ```
    if flags & 1 (AQ_SPACE): add 0x2000 to Left, Bottom, Right, Top
    word0 (TopLeftAction)   = (((Top    & 0x3fff) << 14 | (Left  & 0x3fff)) << 4) | mappedAction
    word1 (BottomRightFlags)= (((Right  & 0x3fff) << 14 | (Bottom& 0x3fff)) << 4) | (flags & 0xf)
    mappedAction = {0:0, 1:1, 2:2, 3:3, 4:2, 5:3, 6:4, 7:6, 8:7}[rawAction]
    ```
    (`0x1424a52c0`: jump table at `0x1424a5384`: 0→0x1424a537c (stored 0), 1→...5334 (1), 2/4→...5341 (2), 3/5→...534e (3), 6→...535b (4), 7→...5368 (6), 8→...5375 (7)). Shader PVA constants: HIDE 0, SHOW 1, REMOVE 2, RESTORE 3, DELETE 4, UNDELETE 5, BLOCK 6, UNBLOCK 7 (`constants_prop.fxh:17-24`). Pushes record into `propHelper+0x298` vector (8 bytes each); if pending count ≥ 100 or `arg3 != 0`: clears vector and sets `propHelper+0x513 = 1` (full upload required) (`0x14245d2bc-0x14245d2dc`).
  - For **all** raw actions: calls `0x14226ead0(rectDesc, &callback)` → `0x14249fe20`/`0x14249fe0` → `0x14245d440(propHelper, coord)` which sets/clears the bit for tile `(x,z)` subtile in CPU grids (`0x14245d440` switch on `arg1+8` raw action: 0/1 set/clear hide `+0x150`; 2/4 set, 3/5 clear remove `+0x170`; 6 set delete `+0x190`; 7 set, 8 clear block `+0x1b0`; bit address = `x*4 + subtile` mod 32 in word `z*stride + (x*4+subtile)/32`).
- **Grass tile free (`0x142573120`, called at `0x14245d2a7` for actions 0/1/7/8 only):** iterates `envManager(+0x1472e72e8)+0x780` vector of terrain nodes; for each node with tile id `i[node+0xf0] != -1`: node world AABB from island transform (`q[node+0x18]` fields `+0x44 x basis`, `+0x48 z basis`, `+0x4c x offset`, `+0x50..+0x58 z row`; tile key `i[node+0x50]`: x bits 0..10, y bits 11..21, level bits 22..25; patch size `s = float(i[island+0x1d0] << level)`; corners = `(x,y)*s` and `(x+1,y+1)*s` transformed); if transformed AABB intersects rect `[Left,Right]×[Bottom,Top]` → `0x142572d50(env, node)`: pushes `i[node+0xf0]` into recycle vector `env+0x6d0`, sets `i[node+0xf0] = -1`, logs `"Terrain node (x,y,level) freed tile {}"` (`0x14559b060`).
  - Next frame `0x142576ae0` → `0x142576330`: for each terrain node with `i[node+0xf0] == -1`, allocates new tile id with `0x142578180` (pops last freed id from `env+0x6d0`, else `env+0x6e8++` if `< 576`, returns 0 when full), logs `"Terrain node (x,y,level) allocated tile {}"` (`0x14559bef8`), and builds a new `GrassPlacementDataPacked` record (C3) pushed into the PlaceGrass update list; `PlaceGrass` recomputes the tile map and `IsVisible` for those tiles. If `env+0x6a8 & 6` (dirty nodes) it frees old ids the same way and allocates new ones.
- **Per-frame visibility map update (`0x1425d8630`, called from main-view session-terrain slot; logs `"UpdateVisibilityMap {}"` `0x1455887e8`):** for each object on its waiting list (`0x1425d7410` queues objects with `+0x118` bit1 set; `arg1+0x30..0x38`), takes `propHelper = q[island+0x70]`:
  - if `b[propHelper+0x513] != 0`: `0x14245fee0` ("UploadWholeVisibilityMap" `0x145588680`) maps `propHelper+0x150` (hide CPU grid) and `propHelper+0x1b0` (block CPU grid) into textures `+0x288`/`+0x290` row by row (y flipped: `cT = height-1-row`), unmaps, logs;
  - else if `propHelper+0x298..0x2a0` pending vector non-empty: `0x1425c52f0(session, propHelper, &pending, arg4)` uploads `cPropVisibilityObjects` from the pending 8-byte records (up to 500 per batch into staging; viewport/rect dispatch) and dispatches technique 0 `PropVisibilityDefault` with groups `t11 = (((i[obj+8]*i[obj]+0x1f)>>5)*4+7)>>3`, `t12 = (i[obj+8]*i[obj+4]+7)>>3` (at `0x1425c559f`, `dispatch(t11, t12, 1)` at `0x1425c5690`), then clears the pending vector;
  - then optional `0x142462a90(propHelper)` if `+0x519`, `0x142462790(propHelper)` if `+0x518`.
- **Compute `csPropVisibilityUpdate` (`prop_visibility.fx:99-153`):** for each thread `dtID`, `packedCoord = (dtID.x, cPropVisibilityTexHeight - dtID.y - 1)`; read `hide`, `block` words; for each record i in `0..cPropVisibilityObjectCount`: unpack `cmd = UnpackUpdateCommand(record)`:
  ```
  Top=(w0>>18)&0x3fff; Left=(w0>>4)&0x3fff; Bottom=(w1>>18)&0x3fff; Right=(w1>>4)&0x3fff
  Action=w0&0xf; Flags=w1&0xf
  if Flags&1 (AQ_SPACE): Top-=0x1fff; Left-=0x1fff; Bottom-=0x1fff; Right-=0x1fff
  ```
  for `b = 0..31`: `subtile = (dtID.x*32+b) % 4`; `pos = ((dtID.x*32+b)/4, dtID.y)`; if `Flags&1`: `posXZ = float2(pos) + {(1,0),(0.5,0.5),(0,0),(0.5,-0.5)}[subtile]`; `posAQ = XZtoAQ(posXZ) = (x+z, z-x)` (`functions_diagonal.fxh:15-25`); `pos = int2(posAQ) + 1`; if `pos >= (Left,Bottom) && pos < (Right,Top)`: switch Action: HIDE (0) `hide |= 1<<b`; SHOW (1) `hide &= ~(1<<b)`; BLOCK (6) `block |= 1<<b`; UNBLOCK (7) `block &= ~(1<<b)`; write words back. (Records packed with PVA 2..5 do nothing in this shader; they are used by the CPU grids of `0x14245d440`.)
- `0x1425c44b0`/`0x1425c2cc0` also create/bind the blurred copy (`PropVisibilityBlurredUpload`, technique 1 `PropVisibilityBlur`, 3×3 Gaussian weights `0.05/0.11/0.22` in `prop_visibility.fx:165-192,337-456`, `cPropBlurredVisibilityTex`); not used by grass.

#### C3. Packed grass placement record (`0x1425626d0`; `shared_grass.fxh:67-97`; `functions_grass.fxh:45-73`)

```
Position   (u32) = (PatchPositionIS.x & 0x7ff) | ((PatchPositionIS.y & 0x7ff) << 11) | ((PatchSize & 0x3ff) << 22)
Data1      (u32) = (IslandPropset & 0xff) | ((Level & 0xf) << 8) | ((Flags & 0xff) << 12)
Data2      (u32) = (LODTransition5 & 0x1f) | ((TileMapId & 0x3ff) << 5)      // LODTransition5 = int(clamp(2*(f[node+0x64]-0.5),0,1)*5)
IslandData (u32) = ((IslandPosition.x >> 3) & 0xfff) | (((IslandPosition.y >> 3) & 0xfff) << 12)
                   | ((IslandRotation & 3) << 24) | ((IslandSize >> 6) << 26)
```
They are produced in `0x142576330` (from `0x142575c60` Visible Grass Tiles):
`PatchPositionIS = ((nodeKey & 0x7ff)·PatchSize, ((nodeKey>>11)&0x7ff)·PatchSize)`, `PatchSize = i[island+0x1d0] << Level`, `Level = (nodeKey>>22)&0xf`, `IslandRotation = i[island+0x30]&3`, `IslandPosition = (i[island+0x34], i[island+0x38])`, `IslandSize = i[island+0x3c]`, `TileMapId = i[node+0xf0]`, `Flags = 2` (`GRASS_PLACEMENT_FLAG_ON_DECAL`, constants_grass.fxh:170; written `s_17c=2`/`s_42c=2`), `IslandPropset = index of q[object+0x20]` in `env+0x7b0` (`0x142576489-0x14257650c`).

#### C4. Why building/street/felled-tree act as they do

- **Building footprint:** `0x14345e000` checks asset/config flag `b[q[obj+8]+0xb4] & 0x21` and gets `Blocking = 0x1429f50d0(q[obj+8]+0x20)` (component 338; reader `0x142a752b0` also exposes `HidePropsRadius +0x10`, `DeletePropsRadius +0x14`, `RemoveGrass +0x2a`, `BlocksBuilding +0x2b`, `DisableBlockingByDefault +0x26`); for `arg4` 1/2 it builds the rect via `0x14345dc90`, for `arg4==3` it also does `DeletePropsRadius` point-in-object work (`0x14f1b1ea0`, `0x14a1898c0`); it builds a 0xa0-byte visibility update `0x143bd9920(&s_c8, 0, u8(arg3), &s_128, &s_140, ...)` and calls `0x143460c80(blockingObj, &s_c8)`. `0x143460c80` if new/forced calls `0x14345e810` (and `0x14345e280` RegrowManager tree handling) or queues the 0xa0 entry into `+0x50` list. `0x14345e810` posts cmd 173 via `0x1422d6c90` with raw action:
  - if `b[update] != 0` and `b[update+0x30] != 0`: posts `0x1422d6c90(..., action = b[update+1] != 0, flags = b[update+0x2c] != 1 ? 7 : 15)` (so raw action 0 HIDE or 1 SHOW) at `0x14345e9a4`;
  - else if `b[update] == 0` and `b[update+0x30] != 0`: posts raw action `(b[update+1] != 0) + 7` = **7 BLOCK or 8 UNBLOCK** with flags `b[update+0x2c]==1 ? 10 : 2` at `0x14345ea87`;
  - then if `b[update+0x18] != 0`: second rect posted at `0x14345eb4c` with raw action `(b[update+1] != 0) + 2` = **2 REMOVE or 3 RESTORE**, flags `b[update+0x14] != 1 ? 7 : 15`.
- **Street / preview / underground / debug** (**WRONG as complete list, 2027-01-01 (deepseek): polygon Field(1)/Plaza(2)/Garden(4) areas also post HIDE/BLOCK via `0x143460d60`; Quay(0)/Fence(3) skip; second building wrapper `0x14345da80` posts without RemoveGrass gate — see Job 326 addendum**): `0x14345d840(arg1, rectPtr, add, &cellList)` builds the 0xa0 update with `0x143bd9920(&s_a8, with_low(arg2,1), arg3, &s_c0, &s_d8, arg4)` and calls `0x143460c80`; called by street tool preview/pieces `0x143520b50` (callers `0x143573e20`, `0x143577470`), sewer/underground view `0x142d0acc0` (callers `0x142d09f60`, `0x142d0a3e0`, `0x143517210`, `0x1442d06a0`, parts at 0x142d0af57/af82), ghost/placement `0x143506990`, `0x14345da80`/`0x14345dbd0`/`0x14345e000`, and debug console `0x142dc5920` (calls at `0x142dc61f9`/`0x142dc6254` `0x14345d840`, `0x142dc62c7`/`0x142dc6332`/`0x142dc648f`/`0x142dc64fa` `0x14345dbd0`, `0x142dc63fa` `0x143460c80`; strings `block grass` 0x1456e8460 / `unblock grass` 0x1456e8470 / `clear grass interpolation` 0x1456e8430). `0x143460d60` is another wrapper for polygon/area updates (calls from `0x143071520`, `0x1430721a0`, `0x143072510`, `0x143072a00`, `0x143073350`, `0x1430780b0`, `0x1430783a0`, `0x143079e40`, protected `0x14e3733a0`).
- **Felled tree:** `0x142ccbfc0` (tree cut) calls `0x1422d6c90(v2, home_20, &s_98, 0, 0, 4, 4, v1)` at `0x142ccc136` (raw action 4, flags 4, 1×1 tile rect); tree spawn/regrow calls raw action 6 (flags 4) at `0x142cc9340` (`0x142cc9b7a`, `0x142cca4aa`), `0x142ccb3a0` (`0x142ccb847`), `0x142ccce90` (`0x142ccd0c2`), `0x142ccb050` (`0x142ccb284`, action 5), `0x142d6e050` (`0x142d6e1d6`, action 5). None of actions 4/5/6 pass the `0x14245d110` visibility filter; only `0x14245c690` cases 4/5/6 run (kinds 4/5 only because flags=4), plus CPU grids `+0x170/+0x190` through `0x14245d440`. Thus the grass tile map/grid, grass tile allocations and terrain layers are untouched by cutting/regrowing trees. (The tree cfg `data/base/graphics/roman/environment/props/vegetation/trees/tree_maritime_pine_01/tree_maritime_pine_01_a.cfg` has no `<Decals>`, no `<Blocking>`, no `DetailTemplate`; confirmed 2026-12-29; job 180 already found no `<Decals>` in any tree/stump cfg.)

---

**Address / byte table (what does · viewer today · finds again).**

| Address · bytes / key | What code does in the engine | Viewer use | Finds again |
|---|---|---|---|
| `0x142424320` root prop_sets.xml reader: strings `"PropSets"@0x145584fc0`, `"GroundTypes"@0x145584fb0`; calls `0x142425820` at `0x142424bec/0x142424c05`; `0x14a8c0ad0` at `0x142424d01` | Reads `<PropSets>` and `<GroundTypes>` into `CPropSets`: name→index map and 32-byte name vector at `+0x40..+0x48` (19 GroundTypes, indices 0..18); each `<PropSet>` parsed by `0x142425820` into an ordered map at `+0x58` (12 sets) with count `+0x60`; resolves each Prop `GroundType` string to index and stores at Prop `+0x48` | not used | tags `PropSets`/`GroundTypes`; call sites above; called from protected `0x14a961370` (not read) |
| `0x142425820` PropSet reader (calls `0x1424255f0`, `0x142425dd0`, `0x142437f30`) | Parses one `<PropSet>`: `Name` +0; 3 size blocks (`Large`, `Medium`, `Small` from string table `0x145586518` = `Large`, `Medium`, `Small`); optional `<Grass>` list of `<GrassMaterial>` (0x142425dd0), groups by GroundType, max 3 per ground type (`if count >= 3 skip`, `+0x180` count, 128 B records at +0x20..) | not used | tag `Name`, `Grass` (0x142425a29), `0x145586518` strings, calls at 0x142425966/0x142425b2c/0x142425c84 |
| `0x1424255f0` size block reader: strings `Radius` 0x14544b0a8, `ThresholdMin` 0x145584ca8, `ThresholdMax`, `VegetateThresholdMin`, `VegetateThresholdMax` | Reads a `Large`/`Medium`/`Small` block: `Radius +0`, `ThresholdMin +4`, `ThresholdMax +8`, `VegetateThresholdMin +0xc`, `VegetateThresholdMax +0x10`; loops child `Prop` (4 bytes `0x706f7250`) allocating 0x60-byte entries with defaults `Probability 100`, `MinScaleFactor 0.5`, `MaxScaleFactor 1.5`, `AdaptTerrainHeight 0`, `Vegetate 0`, then calls `0x1424254c0` | not used | tag strings; `0x1424257a6`/`0x1424257b1` Prop children; `0x14242578f..a4` defaults |
| `0x1424254c0` Prop entry reader: strings `FileName` 0x14543f820, `GroundType` 0x145584fd0, `Probability` 0x145448a10, `MinScaleFactor`, `MaxScaleFactor`, `AdaptTerrainHeight`, `Vegetate` | Reads one `<Prop>`: FileName +0, GroundType string +0x28, Probability int +0x4c, MinScale +0x50, MaxScale +0x54, AdaptTerrainHeight bool +0x58, Vegetate bool +0x59 | not used | tags + call sites at 0x1424254f0/0x142425516/0x14242553f/... |
| `0x142425dd0` GrassMaterial reader: tags `ColorBase1` 0x145584cf8, `ColorBase2`, `ColorTop1`, `ColorTop2`, `Glossiness`, `BladeHeight`, `BladeHeightVariation`, `BushelHeightVariation`, `BladeWidth`, `BladeWidthVariation`, `BladeFlexibility`, `BladeFlexibilityVariation`, `Density`, `DensityVariation`, `SpreadFrequency`, `SpreadAmplitude`, `SpreadOffset`, `RimFadeFactor` | Reads one `<GrassMaterial>` into 0x78-byte record: colours +0x00..+0x3f, Glossiness +0x40, BladeHeight +0x44, BladeHeightVariation +0x48, BushelHeightVariation +0x4c, BladeWidth +0x50, BladeWidthVariation +0x54, BladeFlexibility +0x58, BladeFlexibilityVariation +0x5c, Density +0x60, DensityVariation +0x64, SpreadFrequency +0x68, SpreadAmplitude +0x6c, SpreadOffset +0x70, RimFadeFactor +0x74 | not used (Density tags unread by grass shaders) | tags + call sites 0x142425e05..0x142426058 |
| `0x1425750f0` builder; names `"Grassblade Ground to Grass Materials Buffer"@0x14559bea8` at 0x14257536c, `"Grassblade Materials Buffer"@0x14559bed8` at 0x1425753e6 | Builds `env+0x7b0` sorted prop-set names vector and uploads `cGroundToGrassTranslation` (16 B per propset×groundtype; `idx=propsetIdx*19+gtIdx`; count+3 material indices) and `cGrassMaterials` (128 B GPU struct per GrassMaterial) on `env+0x760/+0x768`; clears `env+0x6b1`; called from `0x142571f40` at 0x142572468 | not used | names, `0x1424703d0` calls, `0x142572468`, `0x14257511a` |
| `0x142572cd0` → `0x142572d12`; bytes at 0x142572d01 `48 63 50 74 48 8d 05 09 6b 02 03 8b 14 90 e8 a9 35 00 00` | Reads `i[settings+0x74]` (Object quality level 0..4), looks up `0x145599818` = `{0,1,2,3,3}`, calls `0x1425762c0`; also sets env flags +0x7d6/+0x7d7 from weather byte +0x145 | not used | bytes above; table bytes 0x145599818; settings table `ANNO117-ENGINE-SETTINGS.md:181-194` |
| `0x145591380` (bytes `00 00 00 00 10 00 00 00 20 00 00 00 20 00 00 00 20 00 00 00 20 00 00 00`), `0x145591398` (`00 00 00 00 04 00 00 00 05 00 00 00 06 00 00 00 06 00 00 00 07 00 00 00`) | Tables: bushels per map tile per grass quality `{0,16,32,32,32,32}` and max terrain node level `{0,4,5,6,6,7}`; read by `0x1425770df`/`0x1425762c0`/`0x142575af0`/`0x142575c60`/`0x142501bb0`; equal `shared_grass.fxh:20-23` | not used | arrays at those addresses; shader arrays |
| `0x1425762c0` bytes `40 53 48 83 ec 20 b8 05 00 00 00 48 8b d9 3b d0 0f 46 c2 3b 81 d0 07 00 00` | Sets `cGrassQuality = min(arg2,5)` at `env+0x7d0`; if changed calls `0x142572f90` twice and recreates `GrassBushelMap` (`0x142575af0`) | not used | bytes above + store `0x1425762db` `89 81 d0 07 00 00` |
| `0x142575af0` name `"GrassBushelMap"@0x14559be88`; `t1 = i[i[env+0x7d0]*4+0x145591380] * 3 * 8` at 0x142575b4f; calls protected `0x14af8edb0` at 0x142575bda | Creates `GrassBushelMap` texture (square `max(1,u16(B*24))` e.g. 768²) stored `env+0x748`; cleared on quality change | not used | name; 0x142575b4f; creation call |
| `0x142574d90` strings `GrassIndirectDrawArgsBuffer` (0x14559bd90) at 0x142574ed8, `GrassBushelBuffer` (0x14559bdb0) at 0x142574fe8 | Creates grass indirect args buffer (`env+0x770`) and bushel buffer (`env+0x778`); sets `env+0x6b1 = 1` to rebuild material/translation buffers; called at init/quality change | not used | names + `0x142574f1e`/`0x142575016` stores |
| `0x142573da0` binds `cbGrassPlacementConstantBuffer` (0x14559b148), `cGrassTileMap` (0x14558c6f8), `cGrassTilesToUpdate` (0x14559b168), `cMaterialIDTex` (0x145582d50), `cMaterialAlphaTex` (0x145582d98), `cGroundToGrassTranslation` (0x14558c760) | Binds per-frame grass compute/render resources into environment effect binding object (`env+0x558..+0x588`) | not used | name strings + stores `0x142574023..0x14257413a` |
| `0x1424ff9b0` binds `cGrassTileMap` 0x14558c6f8, `cGrassTiles` 0x14558c780, `cGroundToGrassTranslation` 0x14558c760, `cGrassMaterials` 0x14558c750, `cBushelBuffer` 0x14558c740, `cIndirectDrawArgs` 0x14558c7b0, `cbGrassRootConstantsRendering` 0x14558c790 | Binds grass buffers/root constants into env effect binding object +0x298..+0x2e0 (calls at 0x142500b9a..0x142500d1c) | not used | names + call sites |
| `0x142572c70` → tail `0x142576ae0` at `0x142572cc1`; `0x142576ae0` bytes start `48 89 5c 24 08 55 56 57 41 54...` | Per-frame MT_ENVIRONMENT update: gates (`env+0x6a8>>4&1`, `+0x6b0`, engine flag bit21, `+0x7d0==0`, main-view byte `+0x3bc==2`, `+0x6b1`, `env+0x570==0`), calls `0x142576330`, uploads pending tiles `"Grass Tiles to Update"` (`0x1424703d0`/0x14559bf28), fills `cMaterials[8]` from island material set entries + groundType (`0x14a8c0ad0`), binds material ID/alpha textures, dispatches technique 22 PlaceGrass (`ba 16 00 00 00` at 0x1425770d8; dispatch `(B>>3,B>>3,count)` at 0x142577127), calls `0x142575c60` and `0x1425771e0` | not used | call at 0x142572cc1; technique bytes `ba 16 00 00 00`; strings `"Grass Tiles to Update"`, `"Visible Grass Tiles"` |
| `0x142576330` log `"Terrain node ({},{},{}) allocated tile {}"@0x14559bef8`; calls `0x1425626d0` at 0x142576837, `0x142578180` at 0x1425765c9/5e9 | Walks CTerrainManager (`[0x1472e7248]`) terrain-node trees (v2=1..3, `+ (v2*2+0x8c)*8`), skips node level >5 (`0x3c00000 > 0x1400000`), matches prop-set name in env+0x7b0 to `IslandPropset`, allocates/frees tile ids (`0x142578180`), builds packed placement records and pushes them into the PlaceGrass update tree; clears `env+0x6a8` bit1 at end | not used | log string; calls; bytes at 0x142576558/0x1425767d0/0x142576837 |
| `0x1425626d0` packs `GrassPlacementDataPacked` (see C3) | Converts a node tile descriptor (`+0x00 x, +0x04 y, +0x08 size, +0x0c LOD transition float, +0x10/14/18/1c island data, +0x20 propset, +0x24 level, +0x28 tileMapId, +0x2c flags`) into the 16-byte GPU record (bit checks per field) | not used | call sites `0x142575f9c`/`0x142576837`; bit masks in function |
| `0x142575c60` log `"Visible Grass Tiles"@0x14559bf40`; upload at `0x142576276` (`0x1424703d0`) | Builds the per-frame visible grass placement list (`env+0x798` vector, records 16 B) from terrain visibility trees for levels `0..maxLevel-1` (`0x142575d1c`: compares `i[quality*4+0x145591398]`), calls `0x1425626d0`, uploads `"Visible Grass Tiles"` to `env+0x758` | not used | name; call at 0x142577193; bytes at 0x142575d1c |
| `0x1425771e0` dispatch technique 23: `ba 17 00 00 00` at 0x142577744; groups `(B>>3,B>>3,count)` at 0x14257778f | PlaceGrassOnDecal launcher: copies pending records, walks CDecalManager `[0x1472e7290]+0x28`, keeps decals with `(b[decal+0x75] & 1)` and AABB overlap with tile rects, binds `cGrassTileMap`/`cGrassTilesToUpdate`, copies decal context matrix (`[decal+0x30]+0x60..0x9c`, 16 floats) to `cbGrassPlacementConstantBuffer.cDecalWorldMatrix` (env+0x5b0..), stores `cDecalMaterialId = i[q[decal+0x38]+0x88]` (env+0x5f0), dispatches 23 | not used | technique bytes; filter at 0x1425772a0 `test byte ptr [rax+75h],1`; call from 0x14257719b |
| `0x142501bb0` calls `0x1422ae360/0x1422ae460/0x1422ae980` (pass callbacks for techniques 25/27/28); dispatch technique 24 `ba 18 00 00 00` at 0x142502004 | Grass render callback: binds buffers, counts visible tiles per level (`(Data2>>8)&0xf == level`), accumulates `bushelBufferOffset += countLevel * B²` (`i[quality*4+0x145591380]^2`), dispatches GenerateBushels (technique 24) per level with `(B>>3,B>>3,count)` (`0x1425020b7`), then indirect-draws grass (`0x142537c90`) with technique 25/26/27/28 | not used | callbacks 0x1422ae360 etc.; immediate `ba 18 00 00 00`; `0x142537c90` call |
| `0x1425c2cc0` loads `"data/shaders/fx/prop_visibility.fx"@0x14559eee0` at 0x1425c2d71, `"data/base/config/engine/prop_sets.xml"@0x14559f000` at 0x1425c32d6, `"data/shaders/fx/prop_generate.fx"@0x14559ef80` at 0x1425c33af | MT_PROP renderer resource setup: creates `prop_visibility.fx` effect/buffers, passes `prop_sets.xml` path to `[CPropManager+0x198]` via protected `0x14a8bd080` (0x1425c32f6), creates `prop_generate.fx` effect and `RT_PropDensityMRT_0/1` (0x1425c3686/0x1425c37ee), binds `PropVisibilityHide/Block/Blurred`, density and generated props buffers | not used | path strings + call sites; `PropDensityMRT` names 0x14559efc8/efe0 |
| `0x1425c44b0` binds `cDensityMRT` 0x14559ebe0, `cRWDensityMRT` 0x14559ec70, `cGeneratedProps` 0x14559ec80, `cbPropUpdateDensity` 0x14559ec90, `cbPropTerrainConstants` 0x14559ebb0 | Per-frame MT_PROP effect binding: resolves/binds prop visibility, density and generated-prop buffers/constants into effect binding object | not used | names + call sites 0x1425c4df7/4e4f/4ea7/508d/4c4f |
| `0x14245e0c0` names `"PropVisibilityHide_%d"@0x145588830`, `"PropVisibilityBlock_%d"@0x145588860`; calls protected `0x14af8edb0` at 0x14245e25c/2fa | Creates the two r32ui visibility bit-grid textures per island prop helper: width words `u16((tileW*4+31)>>5)`, height `tileH` (`w[terrain+0x164/+0x166]`); stores resources `+0x288`/`+0x290`; called from `0x14247a360` at 0x14247a56b | not used | name strings; call at 0x14247a56b; dims at 0x14245e14b/0x14245e17c |
| `0x14245d110` action filter bytes at 0x14245d28f `3c 01 76 0a 2c 07 3c 01 0f 87`; callback `0x14245d440`; free call `0x142573120` at 0x14245d2a7 | Handles one cmd 173 update: normalises rect (grid/AQ), accepts visibility raw actions 0/1/7/8 only (`cmp al,1; jbe; sub al,7; cmp al,1; ja`), calls `0x142573120` to free covered terrain nodes' grass tiles, packs 8-byte record via `0x1424a52c0`, pushes to `propHelper+0x298` or clears + sets `+0x513` when count ≥100/arg3, and updates CPU bit grids via `0x14245d440` (hide +0x150, remove +0x170, delete +0x190, block +0x1b0; raw action 0/1 set/clear hide, 2/4 set, 3/5 clear remove, 6 set delete, 7 set, 8 clear block) | not used | bytes; callback `0x14249fe20`; `0x14245d440` switch |
| `0x1424a52c0` jump table `0x1424a5384`: entries to `0x1424a537c/5334/5341/534e/5341/534e/535b/5368/5375` for raw actions 0..8 | Packs the 8-byte `PropVisibilityUpdate` (word0/word1 layout in C2); adds `0x2000` to all 4 coords when flags bit0; remaps raw action to shader PVA (`0→0,1→1,2/4→2,3/5→3,6→4,7→6,8→7`); flags low 4 bits stored in word1 | not used | bytes at 0x1424a52c0..0x1424a5381; table bytes at 0x1424a5384 |
| `0x142573120` reads `env+0x780` (nodes), calls `0x1425732b8` → `0x142572d50` | Frees grass tiles of all terrain nodes whose world AABB overlaps the visibility rect: uses island transform `q[node+0x18]` fields +0x44/+0x48/+0x4c/+0x50/+0x54/+0x58, node key `+0x50` (x 11 bits, y 11 bits, level 4 bits), patch size `i[island+0x1d0]<<level`, tests rect corners; calls `0x142572d50` | not used | callers: `0x142328107` in `0x142328050`, `0x14245d2a7` in `0x14245d110`, `0x14246c265` in `0x14246c080`, `0x14256ba6c`/`0x14256bab5` in `0x14256b8b0`; transform offsets in function |
| `0x142572d50` log `"Terrain node ({},{},{}) freed tile {}"@0x14559b060` | Frees one terrain node's grass tile: reads `i[node+0xf0]`, pushes to `env+0x6d0` vector, logs, sets `i[node+0xf0] = -1` | not used | log string; store at end; callers `0x142573120`, `0x142572f90` |
| `0x142578180` | Allocates a grass tile id: pops last freed id from `env+0x6d0`; if empty uses counter `env+0x6e8` while `< 576`; returns 0 at limit | not used | call sites 0x1425765c9/5e9; constant 576 (`0x240`) at 0x1425781a4 |
| `0x1422d6c90` (cmd 173 writer) / `0x1422e6640` / `0x142459b10` / `0x14245c690` | Render-command path for tile-rect prop/visibility changes: `0x1422d6c90` queues or calls `0x1422e6640`; `0x1422e6640` clips rect to island and builds descriptor; `0x142459b10` calls visibility `0x14245d110` + prop helper `0x14245c690` when flags&5 + tile update when flags&2; `0x14245c690` raw action 0..6 on props in rect (mask bits filter kinds; case 4 = `0x142460a90`/`0x1424602e0` tree fall; case 5 = `0x1424608e0` grow; case 6 = delete from grid/list `0x142463850`/`0x14245a510`) | not used | call sites at 0x1422d6c90 callers (`0x142ccbfc0`, `0x14345e810`, ...); bytes `0x14245c97b/971` masks |
| `0x1425d8630` log `"UpdateVisibilityMap {}"@0x1455887e8`; `0x1425d7410` queues objects with `+0x118` bit1 | Per-frame visibility map update for queued island objects: if prop helper `+0x513` set calls `0x14245fee0` (full upload), else if `+0x298` pending calls `0x1425c52f0` (partial upload/compute), then optional `0x142462a90`/`0x142462790` for `+0x519/+0x518` | not used | log string; calls at 0x1425d86b7/6fd/7a4/7b5; `0x1425d7410` at 0x1425d7496 |
| `0x14245fee0` log `"UploadWholeVisibilityMap"@0x145588680` | Copies whole CPU hide grid `propHelper+0x150` and block grid `propHelper+0x1b0` into textures `+0x288`/`+0x290` (row by row, y flipped), unmaps, logs | not used | log string; `0x14246000a`/`0x142460032` copy calls |
| `0x1425c52f0` log `"UpdateVisibilityMap"@0x14559ec48`; dispatch `0x1425c5487` (`0x1424e9790(...,0)`) and `0x1425c5690` | Partial visibility compute: uploads pending 8-byte `PropVisibilityUpdate` records in batches ≤500 via staging to `cPropVisibilityObjects`, computes groups from grid dims (`t11 = (((i[obj+8]*i[obj]+0x1f)>>5)*4+7)>>3`, `t12 = (i[obj+8]*i[obj+4]+7)>>3`), dispatches technique 0 `PropVisibilityDefault`, clears pending vector | not used | log string; `0x1424e9790(...,0)` call; group formulas at 0x1425c559f |
| `0x14345e000` calls `0x1429f50d0` (Blocking component 338) at 0x14345e04f, `0x14345dc90` at 0x14345e08b, `0x143bd9920` at 0x14345e1f0, `0x143460c80` at 0x14345e1fd | Building blocking → visibility update: checks asset flags `+0xb4 & 0x21`, gets Blocking data, builds 0xa0 update descriptor with `0x143bd9920(&s_c8,0,u8(arg3),...)` (and for arg4==3 DeletePropsRadius point-in-object work), calls `0x143460c80` | not used | call sites; strings `HidePropsRadius`/`DeletePropsRadius`/`RemoveGrass` in reader 0x142a752b0 |
| `0x143460c80` → `0x14345e810` at 0x143460cd2/0x143460d08, `0x14345e280` at 0x143460ce9/cee | Applies or queues a 0xa0-byte visibility update: immediate dispatch via `0x14345e810` + RegrowManager handling `0x14345e280`, else pushes into list at `+0x50` (stride 0xa0) | not used | calls at those sites; `+0x50` vector growth `0x1434d8ec0` |
| `0x14345e810` cmd 173 calls at 0x14345e9a4/0x14345ea87/0x14345eb4c | Posts cmd 173 for a visibility update: raw action 0/1 (HIDE/SHOW) on rect 0x1c and optional raw action 2/3 (REMOVE/RESTORE) via `0x1422d6c90`, or for update kind `b[arg2]==0` raw action 7/8 (BLOCK/UNBLOCK) with flags 2/10 | not used | call sites; action expressions in short (0x14345e9a4: `b[arg2+1]!=0`; 0x14345e9fa: `(b[arg2+1]!=0)+7`) |
| `0x14345d840` calls `0x143bd9920` at 0x14345d890 and `0x143460c80` at 0x14345d89e | Simple tile-rect visibility update wrapper (takes rect + flags + optional cell list); callers include street preview/pieces `0x143520b50` (street tool `0x143573e20`/`0x143577470`), underground view `0x142d0acc0`, ghost `0x143506990`, console debug `0x142dc5920` | not used | call sites above; complex flag bit `with_low(arg2,1)` at 0x14345d890 |
| `0x14245e770` called from `0x1424580e0` at 0x142458222/0x142458243; calls `0x1425c6750` at 0x14245ecac, `0x1425c7080` at 0x14245edcd, `0x14245f030` at 0x14245ee1f | Per-chunk dynamic prop generator: computes chunk rect from cell size, finds page `0x1423d9a50`, scans nearby cell grid for tree props (kinds 4/5) and builds circle list (radius via `0x1424ae200`), draws density map (`0x1425c6750`), then for each of 3 blocks of the page's PropSet calls `0x1425c7080` and spawns results with `0x14245f030` | not used | calls; page call; 0x30 block stride loop at 0x14245ed80..edcd |
| `0x1425c6750` log `"UpdateDynamicChunkDensityMRT"@0x14559fa08`; technique calls 0/1/2/3 at 0x1425c695b/6d2e/6e1d/6f1c | Copies up to 2048 12-byte `{x,z,r}` circle records into `cbPropUpdateDensity` and dispatches `PropDensityDefault`, `PropDensityVegetate`, `PropDensityBlurH`, `PropDensityBlurV` | not used | log string; technique call sites; `0x1424e9870` dispatch sizes |
| `0x1425c7080` log `"GenerateDynamicProps"@0x14559fa48`; technique 4 call at 0x1425c74db, technique 5 call at 0x1425c7540 | Computes `spacing = settings[0xc0] * Radius * v7`, hex offsets/counts, thresholds /255, writes `cbPropGenerate`, dispatches `PropGenerateInit` (1,1,1) and `PropGenerateProps` (`((cx+7)/8,(cy+7)/8,1)`) | not used | log string; call sites; formulas at 0x1425c73f6/7402/741e/743a/745d..96 |
| `0x14245f030` (no log string); uses `TeaRand`-mix at 0x14245f206; prop selection loop at 0x14245f340; butterfly string `"data/base/graphics/library/effects/animals/butterfly_swarm_large_01.cfg"` at 0x1455885f0 | CPU spawn from generated props: clamps count to 383, skips ground type 1 None, hashes position with 4 rounds of TeaRand of (int(x*100), int(z*100)) (WRONG here until 2026-12-31: 5 rounds), `%100` picks `<Prop>` entry by cumulative Probability (matching GroundType & Vegetate), optional gates (`0x142463230 > 0.33`, cfg flag `+0xbc==2`), special butterfly 0.009 on `Flowers`, scale/yaw from `(H%65535)/65535`, builds prop via `0x14255c2b0`, sets terrain-adapt/kind flags, registers with `0x1423bac60`/`0x14245c570` | not used | call sites; `0x1455885f0`; hash constants and choice loop bytes at 0x14245f340 |
| `0x14232afa0` DECAL config reader (tags `HasDetails` 0x14556a3a0, `DetailTemplateFileName` 0x14556a318, `GenerateGrassOnDecal` 0x14556a3c0); `0x142569730` CDecalManager ctor loads `decal_pbr.fx` and `decal_generate_detail.fx` (0x14559a8e0 at 0x142569a28) | Reads decal config fields: Type→+0x70, Extents→+0x98..a0, TexCoords→+0xa4..b0, OnStreets→+0xb4, FadeDuration→+0xb8, HasDetails→+0xbc, Detail*→+0xc0..+0xe8, GenerateGrassOnDecal bool→+0x108; ctor loads decal shaders; `0x1425771e0` uses render object `+0x75 & 1` (bit0 writer not in visible code; protected caller `0x14a4d3050`) | not used (viewer decal parser lacks these fields; no grass) | tag strings; reader calls at 0x14232b3a9/b256/b278; `0x142569a28`; `0x1425772a0` |
| `0x14256b8b0` tests `(b[arg2+0x75] & 1)` at 0x14256b9fb; calls `0x142573120` at 0x14256ba6c/0x14256bab5 | Decal update/move: for a `GenerateGrassOnDecal` render object, frees grass tiles under old/new decal rect and updates decal transform in context | not used | test at 0x14256b9fb; calls at 0x14256ba6c/bab5 |
| `0x14245e0c0` etc protected helpers (`0x14a8c0ad0`, `0x14a8bd080`, `0x14a961370`, `0x14a9c0d30`, `0x14a4d8b30`, `0x14af8edb0`, `0x14a832f60`, `0x14a9f61d0`, `0x14a17e710`, `0x14a1898c0`) | Called by visible code: `0x14a8c0ad0(CPropSets, string)` returns GroundType index; `0x14a8bd080(CPropSets, path)` gets `prop_sets.xml` into `[CPropManager+0x198]`; `0x14a961370` loads CPropSets via `0x142424320`; `0x14a9c0d30(session, id)` returns session object (its `+0x20` string is matched to prop-set names); `0x14a4d8b30` uses `decal_grass_single_01.cfg` path string; `0x14af8edb0` creates textures/buffers from desc; `0x14a832f60`/`0x14a9f61d0`/`0x14a17e710`/`0x14a1898c0` geometry/point-in-object helpers | not used | **all ≥ `0x1478ed000`; code not read — body/return semantics UNKNOWN**; found via visible call sites/refs/strings listed in this table |

**Shipped-data checks.**

- **`data/base/config/engine/prop_sets.xml`** (extracted from `config.rda`, 137,036 bytes, 4,531 lines, BOM, `</>` close tags; read with line parser):
  - **`<PropSet>`:** 12 — `Default` (GrassMaterials 12, Props 23; blocks Large r0.7/t100-250, Medium r1/t50-70, Small r0.8/t0-10), `Debug` (0/15; 0.6/80-250, 0.4/50-70, 1/0-10), `ls_heartlands_test_01` (6/23; 1/100-255, 0.5/50-150, 0.5/0-255), `ls_heartlands_01` (5/25), `ls_heartlands_01_arid` (5/25), `ls_heartlands_01_volcanic` (5/31), `ls_wetlands_test_01` (0/26; 0.6/100-250, 0.5/50-150, 0.6/0-255), `ls_wetlands_01` (10/36; 0.5/15-180, 0.5/80-255, 0.4/0-255), `ls_wetlands_prydein_some_flowers` (0/21), `ls_wetlands_prydein_many_flowers` (0/22), `ls_egypt_01` (6/26; 0.6/100-255, 0.5/50-255, 0.6/0-255), `None` (0/0).
  - **`<GroundTypes>`:** 19, order listed in A2. **`<GrassMaterial>`:** 49 total across 7 PropSets (5 PropSets have empty `<Grass/>`: `Debug`, `ls_wetlands_test_01`, `ls_wetlands_prydein_some_flowers`, `ls_wetlands_prydein_many_flowers`, `None`); by GroundType: Grass 14, Bushes 10, Bigbushes 6, Marsh 5, GrassDry 3, Flowers 2, GrassDryBushes 2, GrassDryHigher 2, GrassGreen 2, GrassOnly 2, GrassGreenHigher 1. **`<Prop>`:** 273 total.
  - Example (first `Default` GrassMaterial, lines 247-285): GroundType `Grass`; ColorBase1 (0.03,0.03,0,1), ColorBase2 (0.03,0.03,0.01,1), ColorTop1 (0.14,0.11,0.02,1), ColorTop2 (0.16,0.25,0.04,1), BladeHeight 0.332, BladeHeightVariation 0.305, BushelHeightVariation 0.104, BladeWidth 0.025, BladeWidthVariation 0.005, BladeFlexibility 0.034, BladeFlexibilityVariation 0.05, Density 1, DensityVariation 0, SpreadFrequency 4.015, SpreadAmplitude 8.143, SpreadOffset -5.047, Glossiness/RimFadeFactor absent (struct default 0 from parser? fields only overwritten if present; GPU struct zeroed, so 0). **[WRONG, 2026-12-31 Job 261: 0x142425820 pre-fills full GrassMaterial defaults before 0x142425dd0: Glossiness 0.2, RimFadeFactor 1, BladeHeight 0, BHV 0.03, BuHV 0.05, BladeWidth 0.01, BWV 0.005, BladeFlexibility 0.05, BFV 0.05, Density 1, SpreadFrequency 1, SpreadAmplitude 1, SpreadOffset 0, ColorBase1/2 and Top1/2 defaults; 12/49 materials rely on defaults.]**
  - Default first Prop (lines 67-74): `data\base\graphics\roman\environment\props\vegetation\grass\grass_02_a\grass_02_a.cfg`, GroundType Grass, Probability 50, AdaptTerrainHeight 1, MinScaleFactor 1, MaxScaleFactor 2.
  - Exe tables cross-checked: `0x145591380` bytes `{0,16,32,32,32,32}` = `shared_grass.fxh:23`; `0x145591398` `{0,4,5,6,6,7}` = `shared_grass.fxh:20`; `0x145599818` `{0,1,2,3,3,0...}` = Object quality 0..4 → grass quality 0..3.
- **Shader files extracted and read:** `data/shaders/fx/environment.fx` (196,293 B; 30 techniques, indices 0..29: 22 PlaceGrass, 23 PlaceGrassOnDecal, 24 GenerateBushels, 25 RenderGrassDeferred, 26 RenderGrassDeferredAlphaBlend, 27 RenderGrassForward, 28 RenderGrassForwardPreZ), `data/shaders/fx/prop_visibility.fx` (15,888 B; techniques 0 PropVisibilityDefault, 1 PropVisibilityBlur, 2 WildfireUpdate), `data/shaders/fx/prop_generate.fx` (16,266 B, 554 lines; techniques 0 PropDensityDefault, 1 PropDensityVegetate, 2 PropDensityBlurH, 3 PropDensityBlurV, 4 PropGenerateInit, 5 PropGenerateProps), `include/generated_grass.fxh` (34,500 B, 720 lines), `include/functions_grass.fxh` (18,634 B), `include/constants_grass.fxh` (7,699 B), `include/shared_grass.fxh` (3,947 B), `include/functions_prop.fxh` (3,017 B), `include/functions_terrain_internal.fxh` (11,490 B), `include/functions_terrain.fxh` (38,649 B), `include/functions.fxh` (95,829 B), `include/functions_random.fxh` (6,094 B), `include/model_common.fxh`, `include/functions_model.fxh`, `fx/model_plant.fx` (2,411 B, `ENABLE_PROP_VISIBILITY_TEST` line 22), `fx/model_grass.fx` (2,246 B, line 22), `fx/model_tree.fx` (2,325 B, no visibility test), `fx/model_pbr.fx`.
- **Decal counts (`both about GenerateGrassOnDecal`, `both about DetailTemplateFileName`):** 2,708 `.cfg` files / 4,311 DECAL entries contain `DetailTemplateFileName` and `GenerateGrassOnDecal`; `GenerateGrassOnDecal` values 0 (3,558), 1 (753); `DetailTemplateFileName` values `data/graphics/props/terrain_props/vegetation/grass/decal_grass_single_01.cfg` (3,677), `data/base/graphics/library/props/decoration/plants/decal_grass_single_01.cfg` (276), empty (302), `test_data/dummy/bjoern/old_data/.../decal_grass_single_01.prp` (55), `data/graphics/.../decal_grass_single_01.prp` (1). `decal_grass_single_01` shipped files extracted: base `data/base/graphics/library/props/decoration/plants/decal_grass_single_01.cfg` (4,403 B), `.ifo` (1,192 B), `.rdm` (1,335 B), `.bfg` (576 B), and `shared/...` copies incl. `_lod0..3.rdm`. `institution_01.cfg` example: line 2794 `<GenerateGrassOnDecal>0</...>`, line 2811 `<DetailTemplateFileName>data/graphics/props/terrain_props/vegetation/grass/decal_grass_single_01.cfg</...>`.
- **Tree cfg check:** extracted `data/base/graphics/roman/environment/props/vegetation/trees/tree_maritime_pine_01/tree_maritime_pine_01_a.cfg` (5,924 B) — 0 hits for `<Blocking>`, `<Decals>`, `DetailTemplate`, `RemoveGrass`, `HidePropsRadius`, `DeletePropsRadius`; extracted `street_marsh_connector_blocking.cfg` (595 B) is a `MAIN` config without `<Blocking>` (Blocking lives in assets/templates, not this cfg). `0x142a752b0` Blocking reader fields confirmed: HidePropsRadius +0x10, DeletePropsRadius +0x14, RemoveGrass +0x2a, BlocksBuilding +0x2b, DisableBlockingByDefault +0x26.
- **`HideGrassInRange`:** `text HideGrassInRange` = only string `0x14567bb10` used at `0x14292f4db` in reader `0x14292f3c0` (store `+0x1f` via `0x140400350`); no other use in exe; job 180 already counted templates: all 0, no asset value; confirmed 2026-12-29 that reader is sole use.

**Old-doc marks (placed in old docs, 2026-12-30).**

- **`docs/shared/fixes/cloth-and-plants.md:330`** (quote: "`PROVEN: 0x142576090 finds the grass tiles under each marked decal and runs technique PlaceGrassOnDecal (environment.fx, generated_grass.fxh). It grows nothing: it only switches grass that the island already has on where the decal's picture is clear (alpha under 0.2 in the shader) and off where it is solid.`"):
  - **WRONG, 2026-12-29 (address):** `0x142576090` is inside `0x142575c60` (Visible Grass Tiles builder); bytes at `0x142576090` are `48 89 7d 80 4d 3b e0 75 05 4c 2b c2 eb 1d` — inside the vector reallocation/record append (`t10 = r3 + t9*16 + 0x10; s_188 = t10`), not the decal launcher. The actual decal launcher is **`0x1425771e0`** (called from `0x142576ae0` at `0x14257719b`; dispatch technique 23 `ba 17 00 00 00` at `0x142577744`; filters decals with `b[decal+0x75]&1` at `0x1425772a0` and AABB overlap; decal move re-free in `0x14256b8b0`).
  - **confirmed 2026-12-29 (behaviour):** `csUpdateGrassTileOnDecal` (generated_grass.fxh:98-142) only sets/clears `GRASS_MAP_FLAG_VISIBLE` in `cGrassTileMap`, threshold 0.2 (`DECAL_GRASS_ALPHA_THRESHOLD`); `CheckDecal` (functions_grass.fxh:195-235) samples decal diffuse alpha and cuts outside grid. It grows no grass; blades come from `csUpdateGrassTile`/`csGenerateBushels`.
- **`docs/shared/fixes/cloth-and-plants.md:331`** (quote: "which grass, its colour and its amount come from the ground materials of the island under it and the grass types of `data/base/config/engine/prop_sets.xml`."): **confirmed 2026-12-29** — kinds/colours from `prop_sets.xml` `<Grass><GrassMaterial>` via `0x142424320`/`0x142425820`/`0x142425dd0`/`0x1425750f0`; ground types from terrain material map `MaterialIDs2`/`MaterialAlphas2` via `cMaterialIDTex`/`cMaterialAlphaTex` in `csUpdateGrassTile`. (Amount: see A3, quality/level/bushel grid; `<Density>` tag unused.)
- **`docs/shared/fixes/cloth-and-plants.md:325`** (quote: "no function of the exe uses the settings (HasDetails +0xbc, DetailMeshEmpty +0xbd, DetailAlphaRef +0xd8, DetailDensity +0xdc and the scale range) together, by byte pattern..."): **confirmed 2026-12-29 only as far as visible refs** — `DetailTemplateFileName` string reader is only `0x14232afa0`; `HasDetails` string reader only `0x14232afa0`; the `decal_grass_single_01.cfg` path string is used only at protected `0x14a4d8b30` (≥ `0x1478ed000`); no exhaustive byte-pattern re-run today; consumer of detail fields still not found in visible code. Lead stays: detail system/`HasDetails` is not the source of 117 loose grass.
- **`docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3145`** (job 180 short answer c; quote: "The cut (`0x142ccbfc0`) only posts cmd 173 byte 4, spawns stump asset 99373 ... Grass is hidden by decals whose alpha > 0.2 (`csUpdateGrassTileOnDecal`), not by trees."): **confirmed 2026-12-29**; add that raw action 4 is filtered out of the visibility path by `0x14245d110` (`arg4 <=1 || arg4-7 <=1`, bytes `3c 01 76 0a 2c 07 3c 01 0f 87`), so no visibility record/grass-tile free/terrain/decal write; tree spawn/regrow actions 5/6 also flags 4 and kinds 4/5 only. `HideGrassInRange` reader-only `0x14292f4db` confirmed 2026-12-29.
- **`docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3163`** (quote: "on first decal update, `decalAlpha < 0.2` sets `GRASS_MAP_FLAG_VISIBLE`, `decalAlpha > 0.2` clears it; subsequent updates only hide/show around that threshold."): **confirmed 2026-12-29**, precise addition: on a tile already carrying `0x4000` only `alpha > 0.2` clears `0x8000`; `alpha < 0.2` sets `0x8000` only when `(map & 0x4000)==0`; `alpha == 0.2` does neither, only sets `0x4000`.
- **`docs/anno117/engine/managers/ANNO117-OPTIMIZATION-MAP.md:1448-1451`** (quote: "`csPropVisibilityUpdate` (line 99) sets PVA_HIDE/PVA_BLOCK bits per subtile into the two r32ui textures ... The renderer side (`0x1425c44b0`, `0x1425c2cc0`) binds them; not followed further here."): **confirmed 2026-12-29**; extended: full upload `0x14245fee0`, partial upload/compute `0x1425c52f0`, per-frame trigger `0x1425d8630` ("UpdateVisibilityMap {}") from waiting list `0x1425d7410`; record producer cmd 173 `0x1422d6c90`→`0x1422e6640`→`0x142459b10`→`0x14245d110`, packer `0x1424a52c0`, CPU grids `0x14245d440`, grass tile free `0x142573120`/`0x142572d50`; textures made at `0x14245e0c0`. Note shader switch uses PVA_HIDE 0, SHOW 1, BLOCK 6, UNBLOCK 7 while engine raw actions are 0 HIDE, 1 SHOW, 7 BLOCK, 8 UNBLOCK (packer remaps 7→6, 8→7).
- **`docs/shared/fixes/animation-and-feedback.md:1511`** (quote: "Replay `0x1422c0ae0` case 173 → `0x1422e6640` → `0x142459b10` (arg4=4, arg5 mask=4) → `0x14245c690` case 4 (`arg5&4` bypasses vegetation-kind filter, bytes at `0x14245c971`)"): **confirmed 2026-12-29** for the call chain/case 4; **WRONG/incomplete, 2026-12-29** for "`arg5&4` bypasses vegetation-kind filter": mask bit 2 only bypasses the "skip kinds 4/5" test at `0x14245c981/98b`; the later tests with mask bits 0/1 not set still skip kind 2 (`0x14245c99b`) and require kind 4 or 5 (`0x14245c9b5: if kind-4 > 1 skip`); so with flags 4 **only tree kinds 4/5** are touched. (With flags 7/15 all vegetation kinds pass.)
- **`docs/anno117/engine/rendering/ANNO117-06-SHADERS.md:1424/1459`** and **`docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3163`** agree on layer packing/grass threshold; no contradiction found. `docs/anno117/engine/world/ANNO117-04-ISLANDS.md:523-525` (117 ships `data/base/config/engine/prop_sets.xml`, 1800 path `prop_sets/` removed) **confirmed 2026-12-29** (`both about prop_sets`/`about` path; file extracted from `config.rda` 137,036 B). `docs/shared/fixes/ground-water-and-placement.md:120` ("Anno 117 ships only 2 such files; its grass is not covered") is 1800 context; for 117 loose grass is generated grass (A), not decal details (`decal_grass_single_01.cfg` exists in base/library/shared but its user is protected/UNKNOWN).

**Viewer differences (read-only; not edited).**

- `rust/app/src/land.rs:5-20`: module doc says only terrain material layers are painted; line 19-20: "Left out, by name: ... vegetation, slush and arctic ice, whose numbers come from the session; and the decals and props of the island." No generated grass, no scattered props, no visibility/removal.
- `rust/app/src/land.rs:353-382` (`laid`): builds one ground picture (`Land::of`, `baked`, `Inside::of`) and returns a Terrain-Baked material; nothing in `rust/app/src/land.rs` reads `prop_sets.xml`, GroundTypes, GrassMaterial, node quadtree, terrain-node tile ids, or visibility bits.
- `rust/files/src/land.rs:238-239` (reads `MaterialIDs2`/`MaterialAlphas2` only into `Land` material layers), `:154-164` (material set reader for ground paints); no reader for `prop_sets.xml`/`GroundTypes`/`GrassMaterial`; grep across `rust/` for `prop_sets|GrassMaterial|ground_to_grass|cGrass|TeaRand5|GenerateGrassOnDecal|SamplePropVisibility|TestPropVisibility` returns only unrelated comments (bush/tree in effects/naming/card tests; `surface_rules.rs` reads `functions_vegetation.fxh` for river movement) — no grass generation, scatter or visibility code exists.
- `rust/app/src/swaying.rs:1-2,82`: handles wind of placed plant materials (`functions_wind.fxh`/`functions_vegetation.fxh`), not generated grass.
- Missing in the viewer for this job: (1) `prop_sets.xml` parser + `cGroundToGrassTranslation`/`cGrassMaterials`; (2) terrain-material `cMaterialIDTex`/`cMaterialAlphaTex` from island `MaterialIDs2`/`MaterialAlphas2` for grass coverage; (3) `cGrassTileMap`/`cGrassTiles`/`cGrassMaterials` compute + render (techniques 22-28) and terrain-node quadtree/tile ids; (4) prop visibility grids (hide/block) + cmd-173 update path + `IsVisible`/`TestPropVisibility`; (5) GPU prop density/generate + CPU `<Prop>` spawn (`prop_generate.fx` techniques 0-5, `0x14245f030`); (6) building/street footprint feeding (`0x14345e000`/`0x14345d840`/`0x14345e810`) and `GenerateGrassOnDecal` decal update.

**UNKNOWN / not read.**

- All targets ≥ `0x1478ed000` were **not decoded**: `0x14a8c0ad0` (GroundType string→index), `0x14a8bd080` (loads prop_sets.xml into `[CPropManager+0x198]`), `0x14a961370` (calls `0x142424320`), `0x14a8b91a0` (CPropSets registration/ctor), `0x14a9c0d30` (session object lookup by id), `0x14a4d8b30` (uses `decal_grass_single_01.cfg` string), `0x14af8edb0` (texture/buffer creation helper), `0x14a832f60`, `0x14a9f61d0`, `0x14a17e710`, `0x14a1898c0`, `0x14a9613ba`; their return semantics are inferred only from visible call sites; body UNKNOWN.
- **Writer of decal render object `+0x75` bit 0** (gate used by `0x1425771e0` and `0x14256b8b0`): not found in visible code (`0x14256b230` only clears bits 0..2 with `and b[+0x75],0xf8` at `0x14256b343`); link to config `GenerateGrassOnDecal +0x108` is INFERRED; caller `0x14a4d3050` protected UNKNOWN.
- **Consumer of `DetailTemplateFileName`/`HasDetails` detail fields** (`+0xe8`, `+0xbc..`): no visible-code consumer found; `decal_grass_single_01.cfg` string only at protected `0x14a4d8b30`; what the game does with the detail template in 117 is UNKNOWN (not re-proven by exhaustive byte pattern today).
- **`i[terrainObj/island + 0x1d0]`** base patch size: read by `0x142576330`/`0x142575c60`/`0x142573120`/`0x1423e4e90`, but its writer/value was not found in the functions read; density formula therefore written with base `b = i[obj+0x1d0]` (UNKNOWN whether shipped islands use 1, giving the 1024…64 blades/tile table).
- **Exact direct link** from `SessionSettings/VegetationPropSetName` (`0x1438c75d0` +0x68, default `Default`) to the `q[object+0x20]` string matched in `0x142576330` (and to the PropSet pointer `v63+0x20` in `0x14245e770`) was not read; parser `0x142424320` and sorted map `CPropSets+0x58` are proven.
- **`0x142463230`** (called by `0x14245f030` with position and cfg field `+0x5c`, threshold 0.33 / 0.99) body not decoded; its meaning (density/probability factor) UNKNOWN. `0x14245f030` butterfly condition uses `RandomFromPos`-like hash; exact butterfly effect creation details beyond the path string/threshold not followed.
- **`0x14345e000`/`0x143460c80`/`0x14345e810` descriptor semantics** (`b[update+1]` etc. exact meaning "add vs remove", `arg4` modes 1/2/3, cell-list bit layout, `0x14345dc90`/`0x143bd95b0`/`0x143bd9f10`) not fully decoded; only the cmd 173 raw actions/flags and the visibility/CPU-grid effect are proven.
- **`0x14245d440` callback context** field layout and exact bit-grid dimensions (+0x140..+0x1a8) read from offsets; `0x14245d110` visibility accept filter proven by bytes. `0x14245d750` full CPU-grid rebuild (called when `propHelper+0x510` set) was only read at its beginning (builds 24-byte records for cells with hide/remove/delete/block bits); not followed to the end.
- **Quality 4/5 tables** (`GRASS_BUSHELMAP_BUSHEL_PER_MAPTILE` 32, max level 6/7, `BUSHEL_SIZES[8]`) are in shaders/exe but the shipped Object quality table `0x145599818` only yields 0..3; quality 4/5 unreachable from shipped table (UNKNOWN/dead in shipped).
- **No game run / no visual comparison** — all findings static (exe bytes + shipped files + shader sources). `0x14247ce50` corpus counts not rerun; no full-island census of material maps/grass tiles today.

---

## Job 210 — Anno 117: the building in hand's look — shader and shipped-data side (2026-12-30, installed `Anno117.exe` below `0x1478ed000` + shipped `ghost.fx`/`constants_ghost.fxh`/`misc.fx`/`assets.xml`/`properties.xml`; subagent 210B; parent raw-verified shipped `ghost.fx` lines 33/331/354/356/366/369/378/2295/2313/2731/2763/2775 and `InvalidObjectBaseColor`/`BorderThickness` in assets.xml) — PROVEN unless marked; no game frame

- **`ghost.fx` (shipped 117) re-read 2026-12-30:** techniques 0 `GhostSolid`, 1 `GhostLines`, 18 `BluePrintBody`, 20 `BluePrintLines`; `GetGhostColor=UintToColor(asuint(GhostParam3.x))` (`functions.fxh:257-265`, `constants_ghost.fxh:25-33`); `psGhostSolid` (`ghost.fx:331-405`): `out.a = color.a * ghostColor.a * rimFactor` (both alpha = A → **A²**), `rimFactor = (Pow4(1−dot(normalize(CamPos−PositionWS),normalize(NormalWS)))·(1−0.2)+0.2) · (GetCloudNoise(PositionScaledOS)·0.05+0.03)` (noise ∈ [0.03,0.08]); `rgb = 2·color.rgb · ApplyUndiscovered(PositionWS) · GetUnshadedExposureFactor() · out.a`; `out.a` written premultiplied; depth pass `psGhostDepth(false)` `ColorWriteEnable=0`. `GhostLines` tech 1 `psGhostLines(false,false,2.0,1.0,1.0)`: `a=A`, `clip(a−0.01)`, `rgb=2c·(1+128·sparkle·amp)·(cloud·0.5+0.5)·ApplyUndiscovered·exposure·a`; `sparkle=|frac(0.1·cTimer.x+phase)·2−1|^32·amp`, `amp=saturate(AbsPow(sin(1.0·cTimer.x+VertexID₁)·0.5+0.5,16)·AbsPow(length(PosWS₁−PosWS₀)·0.5,8))`. `BluePrintLines` tech 20 `gsGhostLines2(3.5)` (thickness `3.5·(6+AbsPow(dist,0.7))·tanFOV/(1080·cUpscaleFactor)` in WS) + `psGhostLines(true,false,6.0,0.0,0.25)`: `a=0.25A`, `rgb=(6c+8c·GhostFlash)·(cloud·0.5+0.5)·ApplyUndiscovered·exposure·a`, `GhostFlash=AbsPow(sin((x+y+z)·0.1+cTimer.x·0.8)·0.5+0.5,200.0)`, sparkle intensity 0. `BluePrintBody` tech 18 `psDiffuse` (`ghost.fx:1749-1786`): sRGB diffuse sample, `alpha=diffuse.a·A`, `clip(alpha−0.01)`, `PbrLighting(albedo=diffuse.rgb, Gloss=0.1, Metallic=0, Flags=DISABLE_GI|DISABLE_AO|DISABLE_REFLECTIONS, Glow=0)` (file defines DISABLE_SSAO_SAMPLING/DISABLE_CLUSTERED_SHADING/BRDF_SHADOW), RGB untinted, premultiplied `×exposure×alpha`. States `sbGhostDepth` (ZWrite TRUE, colour write 0), `sbGhostSolid` (GREATER_EQUAL, no ZWrite, premult blend), `sbGhostLines` (GREATER_EQUAL, no ZWrite, premult, stencil NO_TEMPORAL_RESOLUTION), `sbGhostLines2` (GREATER, ZWrite TRUE, premult). `GetUnshadedExposureFactor` = 1 unless `GCF_EYE_ADAPT` else `1/cExposureBuffer[6]`; `ApplyUndiscovered` = lerp to undiscovered colour by mask coverage (identity where mask 0).
- **`misc.fx` BuildGrid (technique 7) re-read 2026-12-30:** `cbMiscBuildGrids` 2864 B layout (`cBuildGridInstanceData[128]`, `cBuildGridStyles[48]` (3 float4/style), border colour +0xB00, thickness +0xB10/+0xB14, texOffset +0xB18, cIsDiagonal +0xB20); style fill/border RGB `pow(x,2.2)` (`0x1426200f0`, 2.2 at `0x146324080`), alpha untouched, fade flag style+0x20, uvScale +0x24, 2 bindless ids; border thickness `/1080` (`0x1463245cc`), diagonal byte `b[rec+0x18]`; GS edge i=1 straight (`!cIsDiagonal`) or i=0,2 diagonal (`cIsDiagonal`), zBias +0.02, `thickness/cUpscaleFactor`, NaN separators; PS samples up to two style textures (linear wrap, `UV=cornerWS*uvScale`), white for border/no textures, `Color *= input.Color`, fade `LinearStep(FadeEnd,FadeStart,length(CenterToPos))`, `×GetUnshadedExposureFactor()`, `RTT_DEFAULT_STANDARD_ALPHA_BLEND_STATES`, stencil 0x40; state `sbBuildGrid` ZEnable TRUE/ZWrite FALSE, `sbBuildGridInactive` no colour/stencil NOT_EQUAL 0x40. ColorConfig 140577 BuildColors: 3 XML regions Roman/Celtic/Egyptian (+ default Meta block 0), 5 modes (0 None,1 Deut,2 Prot,3 Trit,4 HighContrast), `GridTileDescription` 15 slots (`0 Blocked_Invisible` absent, 1 Default, 2 Irrigated_Land, 3 IrrigationMissing, 4-11 FreeArea/Trees/Meadow, 12 Blocked_Visible, 13/14 prediction/future); fill/line bytes → `/255` at `0x1434f3100`; style 12 `Blocked_Visible` fill texture from `GridTileBlockedVisible` (`test_effect_blockedtiles_seamless_64.png`, UVScale 1, BorderThicknessWS 0.15). Corrections: Egyptian BorderColor `0xFFEBEBEB`, BorderThickness 0.65 (Roman/Celtic `0xCCEBEBEB`, 0.5); Egyptian Irrigated_Land differs; border-rect style records are 0x4C bytes in 0x50 blocks at `CBuildModeObject+0xF8+0x50k` (not 72/0x50); grid A border px Roman/Celtic 1.0/0.5, Egyptian 1.3/0.65; per-frame footprint border `Blocked_Visible.LineColor[mode]` + `BorderThicknessWS` via `0x1432934e0`/`0x143287210`/`0x14328f0e0`/`0x1422d8930` cmd 233 (new; shader unknown); cmd 330 type-13 overlay style from `ValidBorderRectColor` (`0xFFFFFFFF`) / `InvalidBorderRectColor` (`0xA0EB783B` None), handler above boundary not read.

---

## Job 215 — Anno 117: how bright a blueprint is at night (2026-12-30, installed `Anno117.exe` build 390 below `0x1478ed000` raw `about`/`short`/`bytes` + shipped `ghost.fx`, `functions.fxh`, `functions_eye_adaptation.fxh`, `functions_undiscovered.fxh`, `defines.fxh`, `tonemap.fxh`, `posteffect_tonemap.fx`, `posteffect_resolve_darken.fx`, `posteffect_colorgrade.fx`, `composite.fx`, `eye_adaptation.fx`, `constants_eye_adaptation.fxh`, `constants_posteffect.fxh`, `default.pfx`, `globals.xml`, `amb_roman_01.xml`/`amb_egypt_01.xml`/`amb_celtic_01.xml`; parent own work; parent raw-verified every exe address and byte in the table): how bright a blueprint is at night — PROVEN unless marked; static only, no game frame observed.


> **Read again by `checks`, 2026-12-30, in the shipped shaders and today's `Anno117.exe`: confirmed 2026-12-30.**
> - `psDiffuse` and `psGhostLines` multiply by `1 / cExposureBuffer[6]`; `[6] = max(cMinExposure, unclamped)`; techniques 18 and 20 are drawn in the pass of `0x14250a960`, before the steps after the
>   picture; `cExposure` comes from `+0x9c` (`0x142565a84`); the darkening is `+0x1b0` while a list of grids is not empty (`0x1425bb0a3..dc`).
> - "Cancels exactly" holds only because `cExposureTargetRange` is 0: `0x1425b3fc5` writes `+0xca8 = 1.0` and `+0xcac = 0` in one go. `eye_adaptation.fx` would else let the eye rest beside its goal.
>   Who writes `+0xcac` later was not looked for here.
> - Our program (commit 16e949b, `Eye::direct` in `rust/render/src/eye.rs`) divides by the same `[6]`, so rule and program agree. The numbers of the example were not worked out again.

**Short answer.** The blueprint look is `ghost.fx` techniques **18 `BluePrintBody`** (`psDiffuse`) and **20 `BluePrintLines`** (`gsGhostLines2(3.5)` + `psGhostLines(true, false, 6.0, 0.0, 0.25)`). They are **not laid on afterwards**: the pass **Ghost Transparent** (pass id `0x05`; `0x1422aeb90`→`0x14250a960` asks techniques including 18 and 20; the sibling "Ghost Opaque" `0x1422ae9f0` asks only 13) draws both **into `RTT_DEFAULT`** (colour `R11G11B10_FLOAT` + separate alpha `R8_UNORM`), over the scene, before the post chain. From there the pixels pass through **ResolveDarken** (`cDarkeningFactor` — `0.4` while a build grid exists), **ColorGrade**, **Tonemap** (eye exposure `× cExposureBuffer[0]`, static ambient exposure `× cExposure`, `FixLows`, `ApproxACES`, `FixBanding`) and final **`ExactLinearToGamma`** (`composite.fx`). 

The ghost shaders pre-multiply their colour by **`GetUnshadedExposureFactor()`** = `1 / cExposureBuffer[6]` (when `GCF_EYE_ADAPT`). Tonemap later multiplies by `cExposureBuffer[0]`. In steady state with `raw ∈ [1, 12]`, `[0] = [6]` and **eye adaptation cancels exactly** (`[0]/[6] = 1`); at noon `raw < 1` gives `[0] = [6] = 1` too; only when `raw > 12` (clamp) or while the eye is still adapting does the blueprint dim by `[0]/[6] < 1`. The **static ambient exposure `cExposure`** (shipped Roman/Celtic 0.55, Egypt 0.28) and the **tone curve** always apply. Result: **BluePrintLines keep a constant brightness day and night** (white × 6 × 0.25 × 0.55 = 0.825 before darkening and the curve); **BluePrintBody is lit by `PbrLighting` with the scene's lights** (only GI/AO/reflections off), so the body dims at night with moon/ambient while the lines do not. The numbers at noon and midnight of Roman, and the differences in our viewer (`cDarkeningFactor` `0.4` missing; `[0]` used where the game uses `[6]`), stand below.

### 1. Path of a blueprint pixel

- **Look selection:** record bit 19 (`0x80000`) → kind **15** in `0x1424bbd80` → `0x14257adb0` maps kind 15 to techniques **18 + 20**; defaults: `Mesh+0x2d` bit3 blueprint or `StateBits` bit5 → record bit19 (`0x14375b343 0f ba ea 13`), record builder `0x14375b1c0`; placed plans write white `0xFFFFFFFF` record colour (`0x142f53861`, `0x142f53869`). Kind 0 (ghost) is techniques 0+1, not this answer.
- **Pass order:** Ghost Transparent is inside pass id `0x05` (after `Copy Default Depth`, water effects and transparent models; before downsample/outlines/undiscovered). Ghost Opaque in pass `0x04` (`0x1422ae9f0`) requests only technique 13 (collapse). `0x14250a960` calls `0x14250aa90(arg1, id)` for ids `6,0,1,7,5,8,9,10,12,11,14,15,16,18,20,19,21,22,2,23,24`; 18 and 20 are there.
- **Output target:** `RenderTarget = RTT_DEFAULT` in both techniques (`ghost.fx:2733`, `2765`). `PSOutRTTDefault` has `Color : SV_Target(0)` (R11G11B10_FLOAT) and `Alpha : SV_Target(1)` (R8_UNORM); `PackRTTDefault` copies `Color.a` to `Alpha` (`functions.fxh:2079-2083`, `defines.fxh:709-713`).
- **State blocks:** `BluePrintBody` uses `sbGhostSolid` (`ghost.fx:2012-2023`): `ZFunc=GREATER_EQUAL`, `ZWriteEnable=FALSE`, `RTT_DEFAULT_PREMULT_ALPHA_BLEND_STATES`; `BluePrintLines` uses `sbGhostLines2` (`ghost.fx:2052-2068`): `ZFunc=GREATER`, `ZWriteEnable=TRUE`, same premult blend. Premult blend (`defines.fxh:611-620`): Colour RT `src*ONE + dst*INV_SRC_ALPHA`; Alpha RT `srcAlpha*INV_DST_ALPHA + dstAlpha*ONE`.
- **Post chain:** `default.pfx` (`0x1425b96d0` loads it) is ResolveDarken → optional passes (world_end, mirage, heat, fisheye, blur, tilt_shift, radialblur, dof, motionblur, vignette, colorize) → ColorGrade → Tonemap. So the blueprint pixels are in the scene colour for every step; they are **not** added after the tone curve.

### 2. Constants and factors — value and source

| Factor | Formula / value | Source (shipped / exe) |
|---|---|---|
| Ghost colour `C` | `UintToColor(asuint(GhostParam3.x))`: `a=((argb>>24)&255)/255`, `r=((argb>>16)&255)/255`, `g=((argb>>8)&255)/255`, `b=(argb&255)/255`; **no gamma conversion** here | `ghost.fx:33`, `functions.fxh:257-265`; default `GhostParam3.x` comes from `node+0x8c` (`0x14257b06c` → `0x14257b588`), itself record `+0x34` (`0x1424b4418/41b`); selected technique groups may replace it from `[entry+0x30]` (D319 correction above, matching entry required) at `0x14257b467` under mask `0x75C06` (entry producer UNKNOWN). Default white `0xFFFFFFFF`: `-1` defaults in `0x14375b1c0` (`0x14375b1e1/1ed`) and plan writer `0x142f53861`/`0x142f53869`. Warning/refused preview can override colour via ColorConfig 140577, Job 210; D319 confirms groups 0/15 use the node default. |
| Eye-adaptation flag | `GCF_EYE_ADAPT = 1<<1 (2)`; set in `cGlobalFlags` when `manager+0xc30 != 0 && (V+0x28 & 1) != 0`; writer `0x142564bd0` (`0x142565cb0 83 c8 02` = `or eax,2`, store `[arg1+0x124]`) | `defines.fxh` flag constant; exe bytes verified |
| Unshaded factor `U` | `1` if `GCF_EYE_ADAPT` clear, else **`1 / cExposureBuffer[6]`** | `functions_eye_adaptation.fxh:11-19` (shipped); `[6]` from `eye_adaptation.fx:256` |
| Exposure buffer `[0]`, `[6]`, `[7]` | `[0]` = final progressive exposure clamped `[cMinExposure=1, cMaxExposure=12]`; `[6] = max(cMinExposure, newExposureDirectUnclamped)`; `[7] = min(cMaxExposure, newExposureDirectUnclamped)`; `newExposureDirect = cExposureTarget / exp2(avgLogLuminance)`; `cExposureTarget = 0.18 * (night*ca8 + day*ca0 + (1-night)*(1-day)*ca4) = 0.18` (all `ca` = 1); histogram trims 20%..90% of central 80%x80% image, 64 log2 bins `[-12,4]`, luminance weights `(0.299,0.587,0.114)`; `cMinExposure 1.0` seed `[0]=1.0`; progressive `fac = 1 - exp(-0.6*(diff-0.7)*dt*adaptSpeed)` (`adaptSpeed=0.8` rising, `1.0` falling) | `eye_adaptation.fx:134-258` (`cExposureOut[0]` line 239, `[6]` line 256, `[7]` line 258); defaults `0x1425b51fb` 1.0, `cMaxExposure` 12 from `globals.xml` (`EyeAdaptionMaxExposure 12`); target `0.18` at `0x146323994`; `EFFECT-BINDING.md` §6.6 (previous job) |
| Static ambient exposure `cExposure` | cbPerFrame block `+0x150` (buffer starts `rdi+0x80`, so store `[rdi+0xd0]`) = `i[q[0x14746f608] + 0x9c]`; shipped `<Exposure>`: Roman `amb_roman_01` **0.55**, Celtic `amb_celtic_01` **0.55**, Egypt `amb_egypt_01` **0.28** (ambient reader `0x1422f5d20` maps `<Exposure>` to record `+0x414`). Link to `<Exposure>` is **INFERRED** (object `q[0x14746f608]` supplies also `LightFactor` `+0x130` and `NoRTAmbientFactor` `+0xa8`; its identity not named here) | `0x142565982` `t18 = q[0x14746f608]`; `0x142565a7c 41 8b 87 9c 00 00 00` load `[r15+0x9c]`; `0x142565a84 89 87 d0 00 00 00` store `[rdi+0xd0]`; `about Exposure` (`0x1422f5d20 takes Exposure -> [arg1+0x414]`); shipped XML |
| Build-grid screen darkening `K` | `cDarkeningFactor` = `ScreenDarkeningFactor` = `misc+0x1b0` if active list `misc+0x218..+0x220` or inactive list `misc+0x230..+0x238` non-empty, else `1.0`; applied in ResolveDarken to RGB only where stencil bit `CIRCLE_INTERSECTION_AREA_REF` (`0x40`) is 0. Earlier note gives default `0.4f`; that writer lies at/above the boundary and was not re-read here (INFERRED default) | `0x1425bafe0` at `0x1425bb0a3..0x1425bb0dc` (bytes verified), `constants_posteffect.fxh:91`, `posteffect_resolve_darken.fx`; `defines.fxh:91` |
| Tone curve | SDR (`GCF_USE_HDR` clear), `cToneMap=1` in a session: 1) `color.rgb *= cExposureBuffer[0]` if `GCF_EYE_ADAPT`; 2) `color.rgb *= cExposure`; 3) `max(color, 0)`; 4) **FixLows** per channel: if `v < edge` (`0.1`) `v = pow(v, power=0.7) * edge / pow(edge, power)`; 5) **ApproxACES**: `v = 0.6*x; clamp(v*(2.51v+0.03)/(v*(2.43v+0.59)+0.14), 0, 1)`; 6) **FixBanding**: `rgb += ((blueNoise*2-1)/512) * color.a` | `tonemap.fxh:107-174`, `functions.fxh:543-554`; `globals.xml` `TonemapLowEdge 0.1`, `TonemapLowPower 0.7`; `posteffect_tonemap.fx`; `default.pfx` |
| Display encode | `composite.fx`: `GammaAdjust` (`cGammaAdjust`; not re-traced) then `ExactLinearToGamma`: `x <= 0.0031308 ? 12.92*x : 1.055*x^(1/2.4)-0.055`, saturate | `composite.fx:188-200`, `functions.fxh:173-175`; `curves.rs` viewer uses same `ApproxACES` + `ExactLinearToGamma` |
| Color grade | Before Tonemap, `posteffect_colorgrade.fx` blends original RGB with up to 3 LUTs: `coords=LinearColorToLUTCoords(rgb)+0.5/32`, `originalWeight=1-ΣcLUTWeights`; Roman ambient uses `roman_01_hdr.exr` / `neutral_01_hdr.exr` (Job 199); **not numerically evaluated here** (UNKNOWN) | `posteffect_colorgrade.fx:40-64`; shipped ambient XML |

### 3. Whole formulas of the two blueprint techniques

**BluePrintBody (`ghost.fx:1749-1786`, `psDiffuse`, technique 18; white `C = (1,1,1,1)` example):**
```
diffuse = SAMPLE_BINDLESS_TEXTURE2D_UPSCALED_SRGB(diffuseTex, uv)   // sRGB-decoded RGB + linear A
A       = diffuse.a * C.a
clip(A - 0.01)
Pbr     = PbrLighting(Flags = DISABLE_GI | DISABLE_AO | DISABLE_REFLECTIONS,
                      Normal = normalize(N), PositionWS, Albedo = diffuse.rgb,
                      Glow = 0, Gloss = 0.1, Metallic = 0.0)          // scene lights, sun/moon/ambient/local
color   = ApplyUndiscovered(Pbr, PositionWS)
color  *= U * A                                                     // premultiplied by alpha
RTT_DEFAULT <- blend_PREMULT(color, A)  // Color: color + (1-A)*dst; Alpha: A*(1-dstAlpha) + dstAlpha
```
`psDiffuse` does **not** use `C.rgb` (the tint line is commented out, `ghost.fx:1763`); only `C.a` scales alpha. `ApplyUndiscovered` (`functions_undiscovered.fxh:29-45`): `cov = mask(xz)*lerp(cov,0,LinearStep(height-5,height,y)); undisc = cUndiscoveredColor*lerp(1,UndiscoveredBaseColorDarkening,cov) * 0.5*(GetAmbientLightDiffuseDirectionless()+cLightBuffer[0].LgtDiffuse)/PI; return lerp(color, undisc, cov)`.

**BluePrintLines (`ghost.fx:548-691`, `gsGhostLines2(3.5)` + `psGhostLines(true,false,6.0,0.0,0.25)`, technique 20):**
```
C       = GetGhostColor = UintToColor(GhostParam3.x)
A       = C.a * 0.25                        // alphaFac 0.25
clip(A - 0.01)
flash   = AbsPow(sin((x+y+z)*0.1 + timer*0.8)*0.5 + 0.5, 200.0)   // GhostFlash, [0,1]
rgb     = (6.0 + 8.0*flash) * C.rgb          // glow 6, addFlash true
sparkle = AbsPow(abs(frac(0.1*timer + phase)*2 - 1), 32) * amp   // *sparkleIntensity=0 => multiplier 1
noise   = GetCloudNoise(x,y,z)*0.5 + 0.5     // [0.5,1]; GetCloudNoise = (sin(t+x*2)*.5+.5)*(sin(t+y*1.17)*.5+.5)
rgb    *= noise
rgb     = ApplyUndiscovered(rgb, PositionWS)
rgb    *= U * A                              // premultiplied by alpha
RTT_DEFAULT <- blend_PREMULT(rgb, A)         // same blend as body
// line width: thicknessWS = 3.5 * (6 + |distWS|^0.7) * tanFOV / (1080 * cUpscaleFactor)
// colour of every vertex sparkle=(phase, amp); zBias 0.0004
```
`sparkleIntensity=0` for technique 20, so the `1+128*sparkle*...` factor is 1 (unlike GhostLines technique 1 which passes 2.0,1.0,1.0). `gsGhostLines2` computes `sparkleAmplitude = saturate(AbsPow(sin(timer + VertexID0)*0.5+0.5,16) * AbsPow(length(PosWS1-PosWS0)*0.5,8))`; `thickness = lineWidth * camDistanceWS * tanFOV / (1080*cUpscaleFactor)`, `camDistanceWS = 6 + AbsPow(|PosWS0-CamPos|, 0.7)`.

**Post on the combined RTT pixel** (for a pixel where the blueprint source had `src,R` = premultiplied RGB and alpha `R_a`, over existing scene pixel `S`, alpha `S_a`):
```
P_rgb   = src + (1 - R_a) * S             // RTT_DEFAULT premult blend
P_a     = R_a*(1 - S_a) + S_a
D_rgb   = K * P_rgb                       // ResolveDarken, K = cDarkeningFactor (0.4 if grid exists else 1), unless stencil bit 0x40
G_rgb   = ColorGrade(D_rgb)               // ambient LUTs (not evaluated here)
T_rgb   = max(0, G_rgb * ([GCF_EYE_ADAPT] ? cExposureBuffer[0] : 1) * cExposure)
c       = FixLows(T_rgb)
c       = ApproxACES(c)
c       = c + FixBanding(c.a)             // noise (±1/512)*alpha, before final sRGB encode
shown   = saturate(ExactLinearToGamma(c)) // composite.fx SDR path
```
Notice **`U` (ghost shader) uses `[6]` while Tonemap uses `[0]`**, so the blueprint's own colour is scaled by `ratio = [0]/[6]` (eye adaptation on) and otherwise by `1`; `cExposure` and the tone curve always multiply it. `K` multiplies both the blueprint source and the scene behind it.

### 4. Worked example — Roman (`amb_roman_01`, `cExposure = 0.55`), white blueprint (`0xFFFFFFFF`), BluePrintLines

Assumptions: `GCF_EYE_ADAPT` on; cloud factor `noise = 1`, `flash = 0`, over black background (`S = 0`), **before ColorGrade LUT** (LUT changes RGB and is not evaluated → UNKNOWN), `FixBanding` noise omitted. `A = 0.25`, `C = (1,1,1,1)`, so the line source is `0.25 * 6 * U = 1.5*U` (before `K`). `x` is the linear value entering `FixLows`/`ApproxACES`.

| case | `[0]` | `[6]` | `U=1/[6]` | line src `1.5U` | `K` | `x = K*src*[0]*0.55` | `FixLows` | `ApproxACES` | `sRGB` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| noon, in hand (grid active) | 1 | 1 | 1 | 1.500 | 0.4 | **0.330** | 0.330 | 0.29635 | **0.5806** |
| midnight, in hand, steady `raw=4` (example) | 4 | 4 | 0.25 | 0.375 | 0.4 | **0.330** | 0.330 | 0.29635 | **0.5806** |
| noon, placed plan (no grid) | 1 | 1 | 1 | 1.500 | 1 | **0.825** | 0.825 | 0.61303 | **0.8054** |
| midnight, placed plan, steady `raw=4` | 4 | 4 | 0.25 | 0.375 | 1 | **0.825** | 0.825 | 0.61303 | **0.8054** |
| midnight very dark `raw=16 > 12`, in hand | 12 | 16 | 0.0625 | 0.09375 | 0.4 | **0.2475** | 0.2475 | 0.21268 | **0.4985** |
| steady, in hand, `flash=1` (max) | 1 | 1 | 1 | 3.500 | 0.4 | **0.770** | 0.770 | 0.59018 | **0.7919** |
| steady, in hand, `noise=0.5` (min) | 1 | 1 | 1 | 0.750 | 0.4 | **0.165** | 0.165 | 0.12406 | **0.3872** |

Reading: with a build grid active (building in hand) the game darkens the whole RTT (blueprint and scene) by `0.4`, so the white line's own light reaches `0.5806` sRGB at both noon and midnight; a placed plan without a grid reaches `0.8054`. The midnight value is the same as noon because `[0]` and `[6]` cancel while `1 <= raw <= 12`; it only dims when `raw > 12` (last row: `0.4985`) or during adaptation. The scene behind the line is added by `P_rgb = src + 0.75*S` before `K`, so it contributes `0.75*K*S` inside `x` and is lifted by `[0]` at night.

**Body at noon vs midnight:** `x_body = K * (A * PbrLighting(...) * U * ApplyUndiscovered + (1-A)*S) * [0] * 0.55`; in steady state `U*[0] = 1`, so the body's own light is `K * A * Pbr * 0.55` — `PbrLighting` uses the scene's sun/moon/ambient lights, so the body's value **falls at night** with scene illumination (unlike the unshaded lines); its exact noon/midnight number depends on runtime light buffers, normal and diffuse texture (UNKNOWN without a frame). Dark walls/holes with `diffuse.a < 1` reduce `A` and allow more of the scene through.

### 5. Shipped checks (today, extracted via `anno_research 117 files`)

- `data/shaders/fx/ghost.fx` 94,971 B: line 33 `GetGhostColor`; 157-163 `GetCloudNoise`; 331-405 `psGhostSolid`; 548-626 `gsGhostLines2`; 630-691 `psGhostLines`; 1749-1786 `psDiffuse`; 2006-2023 state blocks (`sbGhostDepth`, `sbGhostSolid`); 2052-2068 `sbGhostLines2`; 2278/2301/2731/2763 technique order 0/1/18/20; 2775 `psGhostLines(true, false, 6.0, 0.0, 0.25)`.
- `data/shaders/include/functions_eye_adaptation.fxh` 1,410 B: `GetUnshadedExposureFactor` 11-19 = 1 or `1/cExposureBuffer[6]`; session-based helper (Egypt) uses `[7]`, **ghost.fx calls the plain [6] version**.
- `data/shaders/fx/eye_adaptation.fx` 7,924 B: `csCalculateExposure` 134-260; outputs `[0]` 239, `[6] = max(cMinExposure,newExposureDirectUnclamped)` 256, `[7] = min(cMaxExposure,newExposureDirectUnclamped)` 258.
- `data/shaders/include/tonemap.fxh` 5,342 B: `Tonemap` 107-174, `FixLows` 80-91, `FixBanding` 63-77; `functions.fxh` 543-554 `ApproxACES`, 173-175 `ExactLinearToGamma`, 2079-2083 `PackRTTDefault`.
- `data/shaders/fx/posteffect_resolve_darken.fx` 3,193 B: `psResolveDarken` multiplies `c.rgb *= cDarkeningFactor` when `(stencil & CIRCLE_INTERSECTION_AREA_REF) == 0` (0x40 in `defines.fxh:91`).
- `data/base/config/engine/posteffects/default.pfx` 2,461 B: order `PFX_RESOLVE_DARKEN` → optional → `PFX_COLOR_GRADE` → `PFX_TONEMAP`; `globals.xml` 2,347 B: `EyeAdaptionMaxExposure 12`, `TonemapLowEdge 0.1`, `TonemapLowPower 0.7`; `amb_roman_01.xml`: `Exposure 0.55`, `ToneMappingEnabled 1`, `ToneMappingMaxLinear 0.7`, `ToneMappingWhite 1.7`; `amb_egypt_01.xml`: `Exposure 0.28`; `amb_celtic_01.xml`: `0.55`.
- Counter of status colours/overrides: handled by Job 210; only the blueprint look (kind 15) is covered here.

### 6. Address / byte table (what the code does · viewer use · finds again)

| Address · bytes (today's exe) | What the code does in the engine | Viewer use (`rust/...`) | Finds again |
|---|---|---|---|
| `0x1422aeb90` 5 B; `0x1422aeb90`→`0x14250a960` 297 B | Ghost Transparent pass callback: calls `0x14250a960`, which asks the technique tree `0x14250aa90(arg1,id)` for ids 6,0,1,7,5,8,9,10,12,11,14,15,16,18,20,19,21,22,2,23,24 (includes 18 BluePrintBody and 20 BluePrintLines); pass registered in `0x1422aca10` at `0x1422adc3d` | not used; own GLSL in `scene.frag`/`plan_lines.frag` | call site `0x1422adc3d`; id list; `used at 0x1422adc3d` |
| `0x1422ae9f0` 10 B | Ghost Opaque pass callback: calls `0x14250aa90(arg1,13)` only (collapse); so BluePrint techniques are not in pass 0x04 | not used | bytes `arg1,13`; `used at 0x1422ad974` |
| `0x1424b4418 8b 45 34`; `0x1424b441b 89 83 8c 00 00 00` | Node mesh-record apply: copies record `+0x34` colour into `node+0x8c` | not used (renderer uses `u_plan_color`) | bytes; `record+0x34` |
| `0x14257b06c 8b 86 8c 00 00 00`; `0x14257b467 41 8b 41 30`; `0x14257b588 c4 c1 7a 11 47 30` | Fills GhostParams: default `node+0x8c` colour bits, optionally replaced by `[entry+0x30]` (D319 correction above, matching entry required) for selected technique groups, then stored as `GhostParam3.x` | not used | bytes; group table `0x14558f550`; entry producer UNKNOWN; `ghost.fx:33` |
| `0x142f53861 48 c7 45 ac ff ff ff ff`; `0x142f53869 c7 45 b4 ff ff ff ff` | Placed-plan record builder writes `-1` qword at record `+0x2c..+0x33` and `-1` dword at `+0x34` → colour `0xFFFFFFFF` white (and bit 31 `0x80000000` at `0x142f539bf` when `b[arg1+4]!=0`) | viewer `rust/files/src/plans.rs` reads white from `0x142f53869` (Job 173) | bytes; record offsets; `0x142f539bf` |
| `0x14375b2af f6 43 2d 02`; `0x14375b343 0f ba ea 13`; `0x1424bbdb0 41 c6 41 6c 0f` | `0x14375b1c0` sets record bit 19 from `Mesh+0x2d` bit3 or `StateBits` bit5 (blueprint); `0x1424bbd80` maps bit19 to kind 15; `0x14257adb0` maps kind 15 to techniques 18+20 | not used | bytes; `ghost.fx` technique indices; Job 210 |
| `0x14375b1e1 41 c7 00 ff ff ff ff`; `0x14375b1ed 41 c7 01 ff ff ff ff` | `0x14375b1c0` initialises record `colour1=-1`, `colour2=-1` (default white) before optional override | not used | bytes; record `+0x34` |
| `0x14257adb0` (456 B) | Maps ghost kind → `ghost.fx` techniques: kind 0→0 then 1, kind 15→18 then 20 | not used | switch on kind u8(arg4), calls `0x14257af80(...,id)` |
| `0x142564bd0` (6905 B); `0x142565b90` area `0x142565cb0 83 c8 02` | `cbPerFrame` writer: sets `cGlobalFlags` bit 1 (`GCF_EYE_ADAPT`) when `manager+0xc30!=0 && (V+0x28 & 1)!=0` (`or eax,2` / `and eax,~2`), stores `[arg1+0x124]` | viewer sets its own unshaded; `cGlobalFlags` not bound | bytes `83 c8 02`, `83 e0 fd`, store `+0x124` |
| `0x142565982`; `0x142565a7c 41 8b 87 9c 00 00 00`; `0x142565a84 89 87 d0 00 00 00` | `cbPerFrame` writer: `t18=q[0x14746f608]`; stores `i[arg1+0x150]=i[t18+0x9c]` (`cExposure`; block starts `rdi+0x80`, so `[rdi+0xd0]`) | viewer `finish.rs` uses ambient `<Exposure>` read via `daylight_117` / own daylight; link INFERRED | bytes; `0x142565a7c/0x142565a84`; `about Exposure` (`+0x414`) |
| `0x1425bafe0` (`0x1425bb0a3..0x1425bb0dc`): bytes `75 1b c5 fa 7e 89 38 02 00 00 ...` | Per-frame post constants: `f[postRenderer+0xe80] = ScreenDarkeningFactor` = `misc+0x1b0` if active grid list `misc+0x218..+0x220` or inactive `+0x230..+0x238` non-empty, else `1.0`; feeds `cDarkeningFactor` in ResolveDarken | **not used**: `rust/render/src/finish.rs` / `finish.frag` have no grid darkening factor | bytes at `0x1425bb0a3`; compare `+0x218/+0x220`, `+0x230/+0x238`; `0x1425bb0dc` |
| `posteffect_resolve_darken.fx`, `posteffect_tonemap.fx`, `composite.fx`, `default.pfx` | ResolveDarken (× cDarkeningFactor unless stencil 0x40) → ColorGrade → Tonemap (eye × ambient × FixLows × ApproxACES × FixBanding) → final `GammaAdjust` + `ExactLinearToGamma` | viewer uses `game_tonemap` in `curves.rs`/`finish.frag` (ApproxACES+ExactLinearToGamma); missing darkening and `[6]` | shipped file names, `default.pfx` labels `PFX_RESOLVE_DARKEN`, `PFX_COLOR_GRADE`, `PFX_TONEMAP` |
| `eye_adaptation.fx` lines 239/256/258; `functions_eye_adaptation.fxh` 11-19 | Writes `[0]` final exposure, `[6] = max(1, raw)`, `[7] = min(12, raw)`; `GetUnshadedExposureFactor = 1/[6]` when eye adapt on (or `[7]` in session-based helper for Egypt, not called by ghost) | viewer `eye.rs`/`eye_117.rs` uses `[0]` only (`shown.rs:894-896` `unshaded = 1/self.bright`); no `[6]`, no raw/unclamped split | shipped shader text; `EyeAdaptionMaxExposure` globals; `eye_117.rs` |
| `ghost.fx:1749-1786`, `630-691`, `548-626`, `2012-2023`, `2052-2068` | BluePrintBody/BluePrintLines shader formulas, state blocks `sbGhostSolid`/`sbGhostLines2`, RTT_DEFAULT premult blend | viewer `rust/render/shaders/scene.frag` (`planned`) and `plan_lines.frag`; `u_plan_more.z` = `unshaded`; `planned.rs` always `Look::Plan` for 117 (`rust/app/src/planned.rs:228-229`); lines drawn before `finish` (`shown.rs:1930`) | shipped shader line numbers/names `psDiffuse`, `psGhostLines`, `BluePrintBody`, `BluePrintLines`, `GetUnshadedExposureFactor` |

### 7. Old-doc marks (also placed inline in the old files)

- **`ANNO117-06-SHADERS.md` old ghost section (line 975): confirmed 2026-12-30** — the ghost shader switches AO/GI/mirrored rays off and multiplies by `GetUnshadedExposureFactor` (`1/cExposureBuffer[6]`); add: this happens **before** the post chain (RTT_DEFAULT), not after; BluePrintBody/Lines are in Ghost Transparent pass (`0x1422aeb90`→`0x14250a960` ids 18/20; Ghost Opaque `0x1422ae9f0` only id 13); `psDiffuse` uses `U * alpha` and premult blend; `psGhostLines(true,false,6.0,0.0,0.25)` matches; formulas in Job 215 §3.
- **`ANNO117-EFFECT-BINDING.md:260` cExposure row — WRONG/older build address:** today `0x142565982` sets `t18=q[0x14746f608]` and `0x142565a84 89 87 d0 00 00 00` stores `i[arg1+0x150]=i[t18+0x9c]` (block starts `rdi+0x80`; `0x14256492d` is not this code today). Link to ambient `<Exposure>` remains **INFERRED**; values 0.55 Roman/Celtic, 0.28 Egypt.
- **`ANNO117-EFFECT-BINDING.md` §6.6 viewer impact (lines 504-533):** confirmed 2026-12-30 on shipped source side: `GetUnshadedExposureFactor=1/[6]`, `[6]=max(min,raw unclamped)`, `[0]` progressive clamped `[1,12]`; add that ghost.fx uses plain `GetUnshadedExposureFactor` (not session-based `[7]`), so Egypt also uses `[6]`; `cDarkeningFactor` 0.4 while grid exists applies before ColorGrade/Tonemap (see Job 215 §2).
- **`ANNO117-06-SHADERS.md` Job 210 section** (2026-12-30) already records `psGhostSolid`/`psGhostLines`/`psDiffuse` exact formulas and `psGhostLines` technique states; Job 215 adds the destination RTT_DEFAULT, post-chain exposure/tone factors, darkening, and worked noon/midnight values. Job 173 lines 2629-2635 and Job 182 lines: ghost formulas re-confirmed; no colour/tone value was laid on after tonemap.

### 8. Viewer differences (read-only check; not edited)

- `rust/app/src/shown.rs:893-896` — `unshaded()` returns `1.0 / self.bright.max(MIN)` for 117; `self.bright` comes from `rust/render/src/finish.rs:357-383` / `eye.rs` and is the **final eye exposure `[0]`** clamped to `[1, 12]` (`rust/files/src/eye_117.rs:118`), not the game's `[6] = max(1, raw unclamped)`. During adaptation or when `raw > 12` our unshaded factor is too large (`1/[0]` instead of `1/[6]`), so the blueprint is brighter than the game; at steady state `1 ≤ raw ≤ 12` both agree.
- `rust/render/src/finish.rs:629` — `u_exposure = own.exposure * bright`; `rust/render/src/curves.rs:31-35` implements `Tonemap`'s SDR path `max(c*u_exposure,0) → FixLows → ApproxACES → ExactLinearToGamma`; `rust/render/shaders/finish.frag:100` applies `game_tonemap(color_grade(c)+bloom)`. So our blueprint does go through the game's exposure/tone path (good), but `color_grade`/bloom order differs from the game's ResolveDarken→ColorGrade→Tonemap.
- **No `cDarkeningFactor` 0.4:** `rust/render/src/finish.rs` / `finish.frag` and `rust/render/src/build_grid.rs` have no ResolveDarken pass and no build-grid screen darkening; in game while a build grid exists (building in hand) `K=0.4` multiplies the whole RTT including the blueprint. Without it our in-hand blueprint is up to ×2.5 too bright before the curve (compare `0.5806` vs `0.8054` in §4).
- `rust/render/shaders/plan_lines.frag:19-28` and `scene.frag:1562`: line and body colour are multiplied by `u_plan_more.z` (the viewer's `unshaded`); line base `6c+8flash`, cloud, `covers = 0.25*C.a`, premult blend are written as `psGhostLines`/`psDiffuse` except the game's `ApplyUndiscovered`/RTT_DEFAULT/post pipeline is approximated in our own shader; `plan_lines.frag` gamma-encodes when `u_linear_out != 1` (`pow(clamp(color),1/2.2)`), while the game writes linear `RTT_DEFAULT` and gamma-encodes only once in `composite.fx`.
- `rust/render/shaders/scene.frag:1549-1563`: for `Look::Plan` (`u_plan.x < 2.5`) `planned()` returns `(lit * effect.y * u_plan_more.z, alpha)`; game `psDiffuse` premultiplies RGB by `alpha` (`rgb *= U * alpha`) and uses `ApplyUndiscovered`; check our caller blend/alpha handling if body looks brighter where `diffuse.a < 1`.
- `rust/app/src/planned.rs:228-229`: for 117, every held building uses `Look::Plan` (BluePrintBody+Lines) regardless of status; game only uses kind 15 when the blueprint bit is set (`StateBits` bit5 or `Mesh+0x2d` bit3), otherwise status colour/kind 0/21 (Job 210).
- `rust/files/src/eye_117.rs`/`rust/render/src/eye.rs`: viewer eye reads 96×60 pixels every 0.05 s (`eye.rs:16-21`), vs the game's full central 80%×80% 32×32-tile histogram; `bright` can differ at night; our viewer does not expose `[6]`/`[7]`.

### 9. UNKNOWN / not read

- ColorGrade LUT EXR values (`roman_01_hdr.exr`, `neutral_01_hdr.exr`, etc.) at Roman noon/midnight were not decoded → the worked example is **before ColorGrade**; with the shipped LUT the displayed RGB differs.
- `cExposure` link to ambient `<Exposure>`: exact object `q[0x14746f608]` and its `+0x9c` writer not traced (the identity is INFERRED from matching shipped values and its other fields); `<Exposure>` reader `0x1422f5d20` gives ambient record `+0x414`.
- `cDarkeningFactor` default `0.4` comes from an earlier note whose writer is at/above `0x1478ed000`; not re-read under the boundary rule (INFERRED); stencil bit `0x40` exemption details and when the grid list is nonempty vs empty not traced beyond `0x1425bafe0`/`0x1425bb0a3..dc`.
- `cGammaAdjust` value (composite.fx SDR `GammaAdjust`) not traced; `ExactLinearToGamma` applied after it is proven.
- Body `PbrLighting` numeric noon/midnight output needs runtime lights/normal/diffuse and the full atmospheric/light buffer (not a static shipped constant); body formula is given symbolically.
- `GCF_EYE_ADAPT` gating via `V+0x28` bit0 (command 66 sender) and `manager+0xc30` are documented leads not re-traced here; the formula/flag writer `0x142565cb0` is verified.
- No game frame or screenshot observed; transient eye adaptations and bloom on top of the blueprint are not numerically simulated.

---

## Job 213 — Anno 117 collapse look in `ghost.fx` (shipped source, 2026-12-30; all addresses below `0x1478ed000`)


> **Read again by `checks`, 2026-12-30, in the shipped `ghost.fx` of Anno 117 and in `0x14257aff0`: confirmed 2026-12-30.** The one pass of `GhostCollapse`, `CollapseExplodePosition`
> (fall `(2t)^2`, sideways `sqrt(t)`, the last sinking from 0.85 to 1), `CollapseDissolve`, `psCollapseExplode` (holes where the noise is below 0.6, colour times 0.25) stand there word for word; the
> time is `1.5 t` for groups 11 and 12 (`0x14257b168..188`, 1.5 at `0x146323dcc`). It is NOT the look of Anno 1800: that game has three passes with rooms inside, tilts twice as far and does not sink the model.

**Files:** `data/shaders/fx/ghost.fx` (94,971 B), `constants_ghost.fxh` (1,063 B), `functions.fxh` (95,829 B),
`functions_terrain.fxh` (`SampleTerrainHeightMap:366–400`). Full formulas and line numbers are in
`ANNO117-OBJECT-CONDITION-BITS.md` Job 213B §2; summary for the shader map:

- Kinds 11/12 (collapse) → **technique 13 `GhostCollapse` only** (`0x14257adb0` `0x14257ae7c`, kind→technique table;
  technique order 0..24 as listed in Job 213B §2). 117 has no `CollapseOutlined` text in files/exe.
- `technique GhostCollapse` (ghost.fx:2639–2652): `RenderTarget=RTT_DEFAULT; Topology=TriList; pass p1 {
  SetStateBlock(sbNoCull); vsCollapseExplode(); psCollapseExplode(); }`. `sbNoCull` = CullMode NONE, ZFunc
  GREATER_EQUAL, AlphaBlendEnable FALSE, default ZWrite TRUE. **No shadow pass, no depth prepass.**
- Unused in 117 source (no technique passes their flags / calls them): `CollapseAnimate` (1474–1496,
  `VS_GHOST_COLLAPSE_ANIMATE 0x4`), `CollapseDissolveApproximate` (1459–1470, `OUTLINE_COLLAPSE_FADEOUT 0x20` at
  1190/1204), `CollapseInteriorMapping` (1315–1438), `sbCollapseOutlinedMarkStencil` (2193–2207). Only
  `vsCollapseExplode`, `CollapseExplodePosition`, `psCollapseExplode` and `CollapseDissolve` run for collapse.
- **Time:** writer `0x14257aff0` receives the technique **group** from table `0x14558f550` (via `0x142579b80`);
  technique 13 group = 11; group 11/12 → time ×1.5 (`0x14257b168..188`, constant 1.5 at `0x146323dcc`). Thus
  `GetCurrGhostTime = 1.5·clamp((clock−start)/duration,0,1)` and `GetLastGhostTime = 1.5·clamp((clock−dt−start)/
  duration,0,1)`, range [0,1.5] (`start/duration` = running-state record +0x1c/+0x2c, `0x1424b5649`/`0x1424b5655`). Group 2
  inversion exists in code but no shipped technique has group 2; group 18 skips the clamp (technique 23).
- **`CollapseDissolve`** (ghost.fx:1442–1455): `n = saturate(0.8·cNoiseTex3D(PositionOS·0.3).r +
  0.2·cNoiseTex3D(PositionOS·1.5).r)`; `clip(n − AbsPow(saturate(t−1)·2, 0.3)·1.01)`; returns n. For t≤1 no clip;
  t=1..1.5 threshold rises 0→1.01 → fully dissolved at t=1.5 (= end of duration). `CollapseDissolveApproximate`:
  fixed n=0.4, clips at t>1.0227 (unused).
- **`CollapseExplodePosition`** (1500–1534): `wasBeneath = y < SampleTerrainHeightMap(p,true)`;
  `y -= Pow2(2t)=4t²`; `p.xyz += normalWS·sqrt(t)·(0.05+frac(posOS.x+posOS.y+posOS.z)·0.5)·sqrt(1−|normalWS.y|)`;
  `h=SampleTerrainHeightMap(p,true)`; `y = clamp(y, h+0.02+frac(x·10+z·10)·0.08, h+100) − wasBeneath`;
  `y -= 0.1·LinearStep(0.85,1.0,t)`. `vsCollapseExplode` (1558–1594) applies it to current (`t0`) and last (`t1`)
  world positions (skinned or ghost world matrix; last world matrix via `GhostComputeLastWorldMatrix`), writes velocity.
  `psCollapseExplode` (1598–1635): `discard` if `cNoiseTex(TexCoord·10).r < 0.6`; `CollapseDissolve`; diffuse SRGB
  `cDiffuseTexIndex`, `clip(a−0.02)`, `rgb = max(0, rgb·0.25)`; `PbrLighting` (disable GI/AO/Reflections, Gloss 0.1,
  Metallic 0, Glow 0); `output.a = 1.0`; `PackRTTDefault`. Opaque; no exposure/premultiply.
- **`CollapseAnimate`** (unused formula kept in Job 213B §2): `smoothMove = sin(AbsPow(t/1.5,1.5)·π/2)`;
  `extentsXZ = max(ext.x, ext.z)`; `y -= smoothMove·ext.y·(1+0.6·|frac((posOS.x+posOS.z)·3/extentsXZ)|+
  1.0·|frac((posWS.x+posWS.z)·0.6/extentsXZ)|)`; `heightMin = min(yBase, max(0.8, terrain)+0.01+
  |sin((x+z)·4/extentsXZ)|·0.25 −0.25·|frac((x+z)·0.2)| + AbsPow(heightRelative/max(1,ext.y),2)·ext.y·0.35)`;
  `y = max(y, heightMin) − beneathTerrain`.
- **Host CPU look for states 5/6** (0x1424bb7b0): sink `−0.1·pow(clamp(t/0.05,0,1),2)−3t³` on record Y (+4);
  tilt angles from record X/Z (+0,+8) `clamp((t−0.1)/0.9,0,1)·(π/2)·0.05·0.5`, quaternion multiply at +0xc..+0x18;
  alpha `1−clamp((t−0.7)/0.3,0,1)`; kind `11+((node+0x88&0x7f00)!=0)`; node+0x50 bit21 kept set so normal model is
  drawn too. `IgnoreRuinState` (MODEL+0x192 bit1) skips all of it. Smoke: `0x1424d2030` states 5/6 starts
  `collapse_smoke.cfg` once (scale × MeshRadius); ColorConfig `DestructionEffect` is consumed only by mesh-graph
  destruction (`0x142eca450`/`0x142eca9a0`), not building collapse.

### What our program draws of it (drawing, D22, 2026-12-30)

`rust/render/src/collapse.rs` lays the shipped text of `data/shaders/fx/ghost.fx` of this game into our scene shader when the program runs:
the one draw of `GhostCollapse` (`CollapseExplodePosition`, `CollapseDissolve`, `psCollapseExplode`), from both sides, with the light but
without the shade of corners, the light that walls throw back and mirrors, as the shader turns them off. The building itself is drawn
besides and fades. No shadow comes from what bursts off. The pictures of noise: `cNoiseTex` `0x142563613`, `cNoiseTex2` `0x1425636fa`, `cNoiseTex3D`
`0x1425638dd`, instructions of the function `0x1425634e0` that loads what every shader shares; each hands the path of a file to the
loader, and our program reads the path there (`files/src/ghost_noise.rs`, whose patterns find them again).

OURS or left out: the ground is flat; the noise lies by the place of the whole building, not of each of its models; the speed that the
shader writes for the smoothing over time is not written. Not compared with the running game: CLOSE.


## Job 326 — Anno 117: the grass itself (2027-01-01)

**D326 reader and shader checks, drawing (Codex Astra, Extra High), confirmed
2027-01-01.** Scoped confirmations of (a) and (b) below. No viewer change.

1. PROVEN from installed config.rda, `data/base/config/engine/prop_sets.xml`
   (137036 bytes). In file order the 12 sets contain 12, 0, 6, 5, 5, 5, 0,
   10, 0, 0, 6, 0 GrassMaterial records. All five zeros are explicit
   `<Grass />`. Keep these separate from missing input. Preserve repeated
   GroundType entries in order (the first two in Default both say Grass).
   Only the 12 Default records omit both Glossiness and RimFadeFactor.
   The other 37 specify both. These are inputs to gloss and to blade scale
   via the rim multiplier `1 + (rimScale - 1) * RimFadeFactor` in installed
   shaders.rda, `data/shaders/include/generated_grass.fxh:354,513`.
2. PROVEN in the installed reader. Find VegetationPropSetName in
   `0x1438c75d0` at `0x1438c78c2`, destination +0x68 at `0x1438c78ab`,
   read call at `0x1438c78f8`. In `0x142425dd0` find Glossiness and
   RimFadeFactor at `0x142425e73` and `0x14242603a`. They pass +0x40
   and +0x74 respectively to the scalar reader at `0x142425e91` and
   `0x142426058`. Their absent-field behaviour still needs verification.
3. **Correction to the discard description in (b).** In the same archive,
   `functions_grass.fxh:382–394`, the low 16 bits of translation.x give
   the count before capping. Zero count returns ID 0xffffffff and rim
   scale 0. **Independently**, `generated_grass.fxh:321–329` rejects
   either ID 0 or ID 0xffffffff by setting Position to FLT_NAN and
   returning before the material fetch. In the CPU builder `0x1425750f0`,
   find the unique `83 FF 03 73 7E 48 8B C2 48 2B 44 24 70 48 C1 F8 07`
   at `0x142575939`. The copy loop stops at index 3. Each ID it stores at
   `0x14257594a` is (current end minus base in bytes) arithmetic-shifted
   right 7, i.e. the number of preceding 128-byte entries. No +1 in that
   calculation. Which material ultimately occupies slot zero is UNKNOWN.

Viewer MISSING. Files contract requires ordered sets, ground names, repeated
materials and field presence. `rust/files/src/small_plants.rs:271` reads
Large, Medium and Small. The generated Grass records are separate. The
island-to-set link, actual bound buffers, quality path, complete pass and
visible result remain unverified here. No all-island run.

**D326 stored defaults, drawing (Codex Astra, Extra High), confirmed 2027-01-01.**
The two absent fields above have PROVEN initial values in the per-ground
entry. These are distinct from defaults in a temporary parse buffer.

1. In `0x142425820` the call at `0x142425b2c` parses a temporary. For the
   stored read, `0x142425c43..c4a` skips a count of three or more at entry
   +0x180. Otherwise `0x142425c59..c84` takes the ground lookup result plus
   128 bytes times that count as the material destination. It calls the
   same GrassMaterial reader, then increments the count at `0x142425c9b`.
   Find the check by `80 B8 80 01 00 00 03 73 55`.
2. In that lookup `0x142437f30`, find the unique load and store
   `C5 FE 6F 0D DB 0E EF 03 C5 FC 11 4C 24 70` at `0x142437f9d`.
   The new entry initializes three records. The +0x40 vector from
   `0x146328e80` starts with Glossiness 0.200000003. The +0x60 vector
   loaded at `0x142437fab` from `0x146327e00` has RimFadeFactor 1.0
   at lane 5 (zero-based). The same vectors populate the second and
   third records at `0x142437fce..fd7` and `0x142437ff2..ffb`.
3. In scalar reader `0x14042e8e0`, find `80 B9 91 00 00 00 00` at
   `0x14042e904`. With byte +0x91 nonzero, a missing node or empty list
   branches at `0x14042ea13` or `0x14042ea1c` to warning handling at
   `0x14042ea59`, bypassing the destination read call at `0x14042ea8a`.
   Two synthetic research-tool runs with those cases returned zero
   without reporting destination writes. Conditional evidence only.
   UNKNOWN actual parser state for each installed omission, malformed
   fields and subsequent adjustments. No runtime use in rust/render.

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagent piece read 2027-01-01 (`deepseek's subagent, not read again by deepseek`); parent merged.

**Short answers:**
- **(a) Where blades come from:** loose single blades are **not a mesh and no file places them as objects**; they are generated on the GPU from the island's terrain material map (`rd3d.data` `Terrain/MaterialIDs2`, `MaterialAlphas2`) + island material-set XML (`Terrain/MaterialSetFileName`; material ID → `GroundType`) + island `gamedata.data` `SessionSettings/VegetationPropSetName` choosing a `<PropSet>` of `data/base/config/engine/prop_sets.xml` (49 `<GrassMaterial>` records give kind, colours, blade shape). Separate `.cfg` grass tufts (`grass_02_a.cfg` etc. ShaderID 21) are scattered props, not loose blades.
  - `prop_sets.xml` (config.rda, 137,036 B; 12 PropSet, 19 GroundType in order `All,None,Grass,Bushes,Bigbushes,Soil,Sand,Rock,Pebble,GrassDry,GrassDryHigher,GrassDryBushes,GrassGreen,GrassGreenHigher,GrassGreenBushes,Marsh,MarshGreen,Flowers,GrassOnly`, 49 GrassMaterial in 7 sets, 273 Prop). Per set: blocks Large/Medium/Small (Radius, ThresholdMin/Max, VegetateThresholdMin/Max; Prop FileName, GroundType, Probability, Min/MaxScaleFactor, AdaptTerrainHeight, Vegetate), `<Grass>` list of GrassMaterial tags ColorBase1/2, ColorTop1/2 (float4), Glossiness, BladeHeight, BladeHeightVariation, BushelHeightVariation, BladeWidth, BladeWidthVariation, BladeFlexibility, BladeFlexibilityVariation, Density, DensityVariation, SpreadFrequency, SpreadAmplitude, SpreadOffset, RimFadeFactor. Readers: root `0x142424320` (2807 B; only from protected `0x14a961370`, protected part), `0x142425820` (1442 B) PropSet + blocks via `0x1424255f0`, `<Grass>` via `0x142425dd0` (671 B; cap 3 materials per GroundType `0x142425c4a`), record 0x80 B GPU/0x78 B file: ColorBase1 +0x00, ColorBase2 +0x10, ColorTop1 +0x20, ColorTop2 +0x30, Glossiness +0x40, BladeHeight +0x44, BHV +0x48, BuHV +0x4c, BladeWidth +0x50, BWV +0x54, BladeFlexibility +0x58, BFV +0x5c, Density +0x60, DensityVariation +0x64, SpreadFrequency +0x68, SpreadAmplitude +0x6c, SpreadOffset +0x70, RimFadeFactor +0x74; defaults constants `0x146326680..0x146327290` (ColorBase1 (0.028,0.028,0.004,0.2), ColorBase2 (0.032,0.032,0.008,0.2), ColorTop1 (0.14,0.14,0.02,1), ColorTop2 (0.16,0.16,0.04,1), etc.); Density/DensityVariation stored but no grass shader reads them. Buffer build `0x1425750f0` (2550 B, called `0x142572468` in `0x142571f40`): sorted PropSet names `env+0x7b0`, `cGroundToGrassTranslation = numPropSets·numGroundTypes·16` B (12·19·16 = 3648 B) uploaded `"Grassblade Ground to Grass Materials Buffer"` `0x14559bea8` → `env+0x760`, `cGrassMaterials = Σ materials·128` B `"Grassblade Materials Buffer"` `0x14559bed8` → `env+0x768`; translation 16-B entry dword0 `(matIdx0<<16)|count`, dword1 `(matIdx2<<16)|matIdx1`.
  - Island `gamedata.data` `VegetationPropSetName`: reader `0x1438c75d0` at `0x1438c78f8` via `0x14045d0e0`, default `"Default"` `0x145441810`, stored `+0x68`; `0x142576330`/`0x142575c60` match island string against sorted `env+0x7b0` to 8-bit `IslandPropset` packed `GrassPlacementDataPacked.Data1` bits 0..7 (`0x1425626d0`: `Data1 = (propset&0xff) | ((level&0xf)<<8) | ((flags&0xff)<<12)`); direct link from `+0x68` still UNKNOWN (protected `0x14a9c0d30`).
  - `rd3d.data` (145/145 islands): header Terrain Version 2; `MaterialSetFileName` (145/145, default `.../default_materialset.xml` `0x145586a60`) reader `0x1423e4630` (1427 B) at `0x1423e48d8` (`0x1480fe760`) → terrain `+0x230`; GridWidth +0xa4, GridHeight +0xa8, NodeSize +0xac (32), UnitScale +0xb0 (0.03125) read `0x1422f7820`; `MaterialIDs2`/`MaterialAlphas2` reader `0x14247ce50` (1581 B): MaterialIDs2 (`0x1455894d8`) → buffer+0x00 (`0x14247ceb7`), MaterialAlphas2 (`0x145589488`) → buffer+0x18 (`0x14247cefd`), Levels +0x58, UsedMaterialBits +0x108, NumUsedMatBitsMips +0x120. Layout: MaterialMapWidth/Height = GridWidth/4, 6 layers of 5 bits; MaterialIDs2 one u32 per 2×2 material texel = six 5-bit IDs (0..31); MaterialAlphas2 one u32 per material texel = six 5-bit alphas /31. Shipped DDS copies under `data/base/provinces/<region>/islands/pool/.../materialmaps/{0..3}/{matid,matalpha}.dds` (level 0 4,194,452 B / 16,777,364 B; format 36 = 2×16-bit).
  - **Resolved `b = i[terrain+0x1d0]`:** `0x1423e4630` calls `0x1423efd70(arg1+0x1c8, GridWidth, GridHeight, NodeSize, UnitScale)` at `0x1423e4740`; `0x1423efd70` (1274 B) computes `t1 = int(float(NodeSize)*UnitScale)` (`0x1423efdbd..d0`) and stores `i[arg1+8] = t1` at `0x1423efe4f 45 89 65 08` → **terrain+0x1d0 = int(32·0.03125) = 1** for every shipped 117 island (145/145); `PatchSize = 1<<Level` tiles, density numbers hold exactly. Also builds terrain-node level grid (+0x10, 128-B records).
  - Material-set XML (17 shipped: 6 celtic, 8 roman, default, dlc01 volcanic, dlc03 egypt): root `<MaterialSet>`, header tags reader `0x14242ff20` (1834 B): ShaderType +0x1c8, GritDiffuseTexture +0x18, GritTiling +0x78, GritAlphaSharpness +0x7c, GritSlope +0x80, CliffDiffuseTexture +0x88, CliffTiling +0xe8, CliffAlphaSharpness +0xec, CliffSlope +0xf0, SlushDiffuseTexture +0xf8, SlushNormalTexture +0x118, SlushHeightTexture +0x138, SlushTiling +0x158, SlushAlphaSharpness +0x15c, SlushSlope +0x160, VegetateDiffuseTexture +0x168, VegetateNormalTexture +0x188, VegetateTransitNormTexture +0x1a8; vector of `<Material>` stride 0xa8 (168 B) read `0x14242f540` (575 B): ID +0, Type +4, FileName +8, ImportLabel +0x28, Repetition +0x48, AlphaSharpness +0x4c, GroundType +0x50, ObjectFileName +0x70, GritEnabled +0x90, GritDirection +0x94, GritSlopeThreshold +0x98, DisplacementFloor +0x9c, DisplacementCeil +0xa0, DisplacementAdd +0xa4. Shipped XML also carries `<CliffNormalTexture>` (15 files) but no exe reader. Reader chain `0x1425fe010` (1193 B) → `0x142430650` (674 B; root tag MaterialSet `0x145585248`) → `0x14242ff20` → `0x14242f540`; protected ground-type name lookup `0x14a8c0ad0` (protected part) called by `0x142576ae0` at `0x142576ef0`.
  - Map → grass kinds `0x142576ae0` (1783 B): gates (`env+0x6a8>>4&1`, `env+0x6b0`, engine flag bit21, `env+0x7d0!=0`, main-view `+0x3bc!=2`, `env+0x6b1==0`, `env+0x288`, `env+0x570==0`), loop island material entries (stride 0x120; name `q[t7+0x20]+0xb0`, ID `w[entry+0x60]`): `groundTypeIndex = 0x14a8c0ad0(CPropSets, name)` and `cMaterials[i] = materialID | ((gt & 0x1f) << 16)` (`0x142576f01`); dispatch technique 22 (`0x1424e9790(effect,22)` at `0x1425770df`; bytes `ba 16 00 00 00`), groups `(B>>3,B>>3,count)` (`0x142577127`), then `0x142575c60` Visible Grass Tiles and `0x1425771e0` decal pass. `csUpdateGrassTile` (`generated_grass.fxh:16-94`) reads 2×2 material coverage block from `cMaterialIDTex`/`cMaterialAlphaTex`, loops 32 `cMaterials` slots descending, takes first two layers with coverage ≥ 0.5 (`GRASS_MATERIAL_COVERAGE_TRESHOLD 0.5`, `constants_grass.fxh:60`), packs GroundType1 (bits 0..4), GroundType2 (5..9), coverageDiscrete (10..11, 0..3), drained marsh flag 0x2000 (`SampleVegetateMask > 0.5` → GT 2/2 coverage 3), visibility bit 0x8000 from `IsVisible(positionWS)`, writes `cGrassTileMap` r16ui.
- **Quality and density (shipped tables/formulas):** Object quality `i[settings+0x74]` 0..4 → table `0x145599818` = `{0,1,2,3,3}` via `0x142572cd0`/`0x142572d12`; `0x1425762c0` (104 B) `t1=min(arg2,5)` stored `env+0x7d0` (`0x1425762db 89 81 d0 07 00 00`), on change clears tiles/bushel map and recreates `GrassBushelMap` `0x142575af0` (width=height=max(1,u16(B·24)): 768² at q2/3); q=0 disables grass update (`0x142576ae0` returns). Tables: `0x145591380` = `{0,16,32,32,32,32}` (B, `shared_grass.fxh:23`); `0x145591398` = `{0,4,5,6,6,7}` (maxLevel); minV `{0,3,3,5,5,5}`, maxV `{0,7,9,13,17,21}`; S(q,L) `CalculateGrassBushelSize` (`shared_grass.fxh:34-62`): q1..3 `{1,4,16,32,48,64}[L]`, q4..5 `{1,4,16,64,128,256,512,1024}[L]`, else 0. Per terrain node `0x142576330` (1956 B, called `0x142576c97`): skips level>5 (`0x142576558`), allocates tile id `0x142578180` (`0x240`=576 max; recycle list env+0x6d0), `PatchSize = i[terrain+0x1d0]<<Level = 1<<L` (`0x1425767d0 shlx`), `PatchPositionIS = ((key&0x7ff)·PatchSize, ((key>>11)&0x7ff)·PatchSize)`, `LODTransition = min(max(0,2·(f[node+0x64]−0.5)),1)` (`0x1425767fc`), packs via `0x1425626d0` (812 B): `Data2 = (int(f[+0xc]·5)&0x1f) | ((TileMapId&0x3ff)<<5)`, `Position = x&0x7ff | (y&0x7ff)<<11 | (PatchSize&0x3ff)<<22`, `IslandData = ((IslandPosition.x>>3)&0xfff) | (((IslandPosition.y>>3)&0xfff)<<12) | ((IslandRotation&3)<<24) | ((IslandSize>>6)<<26)`; pushes 16-B record. Per patch: `bladesPerPatch = B²·S(q,L)`; per tile: **`bladesPerTile = S(q,L)·(B/(b·2^L))²` with b=1** → q3 L0..5 = **1024,1024,1024,512,192,64**; q2 L0..4 = 1024,1024,1024,512,192; q1 L0..3 = 256,256,256,128. `bladesPerPatch` q3 L0..5 = 1024,4096,16384,32768,49152,65536. `verticesPerBlade = max(minV[q], maxV[q]−4·L)` (`functions_grass.fxh:287-290`): q3 L0..5 = 13,9,5,5,5,5; q2 = 9,5,3,3,3; q1 = 7,3,3,3. `csGenerateBushels` (`generated_grass.fxh:146-209`): visible bushel (`map & 0x8000 != 0 && map != 0`) packs (`TileId 10b | PositionTlS.x 5b | PositionTlS.y 5b | GroundType 12b` `PackBushelData` `functions_grass.fxh:77-86`); wave-aggregated atomic add to `cIndirectDrawArgs[Level*16+4]` of `countVisible * S(q,Level)`; thread (0,0,0) writes `verticesPerBlade` at +0, 0 at +8/+12. Render callback `0x142501bb0` (1632 B) dispatches technique 24 per level (`0x1424e9790(t3,24)` at `0x14250200f`, groups (B>>3,B>>3,countLevel) `0x1425020b7`) and indirect-draws with `0x142537c90` (artificial args `env+0x778`). Pass callbacks: `0x1422ae360` → technique 25 RenderGrassDeferred (`0x1422acbfd`; called `0x142501bb0(arg1,25,...)`), `0x1422ae980` → technique 27 RenderGrassForward (`0x1422ad820`), `0x1422ae460` → technique 28 RenderGrassForwardPreZ (`0x1422acdbd`); technique 26 DeferredAlphaBlend selected at `0x142502108..111` when technique 25 + flag; `cAlpha` `0x142502210` (105 B): if technique 26, `t1=maxLevel−1`, `t2=saturate((level−t1)/(0−t1))`, returns `(1−t2)·0.45+t2` (0.45 `0x146323ab8`). `0x142501bb0` gates and binds env+0x760/+0x768/+0x748/+0x758/+0x770/+0x778.
- **(b) How drawn:** shaders from `shaders.rda`: `environment.fx` (196,293 B), `generated_grass.fxh` (34,500 B, 720 lines), `functions_grass.fxh` (18,634 B), `shared_grass.fxh` (3,947 B), `constants_grass.fxh` (7,699 B), `functions_wind.fxh` (16,819 B).
  - Techniques `environment.fx:5715-5803` (0-based effect indices 22–28): 22 PlaceGrass (`csUpdateGrassTile`); 23 PlaceGrassOnDecal (`csUpdateGrassTileOnDecal`, `generated_grass.fxh:99-142`; launcher `0x1425771e0` (1724 B) filters `(b[decal+0x75]&1)` at `0x1425772a0`, AABB overlap tile rects, copies decal matrix `[decal+0x30]+0x60..0x9c`, `cDecalMaterialId = i[q[decal+0x38]+0x88]`, dispatch at `0x142577744`; `CheckDecal` `functions_grass.fxh:195-235` samples decal diffuse alpha `cModelDiffTex` via `MATERIAL_CONSTANT_EX(ModelCommon,cModelDiffTex,cDecalMaterialId)`; `DECAL_GRASS_ALPHA_THRESHOLD = 0.2` (`generated_grass.fxh:125`): if `(result&0x4000)==0 && alpha<0.2` set visible 0x8000; if `alpha>0.2` clear 0x8000; always set 0x4000). 24 GenerateBushels. 25 RenderGrassDeferred (`RenderTarget=RTT_NORMALS`, `Topology=TriStrip`, `VertexLayout=None` no vertex buffer, `sbGrassDeferred` CullMode NONE, `vsGrass`+`psGrassDeferred`). 26 RenderGrassDeferredAlphaBlend (`sbGrassDeferredAlphaBlend`, IndependentBlendEnable, RT0..2 RGB only, RT3 velocity kept, STANDARD_ALPHA_BLEND_STATES_RT, `blend.Alpha=cAlpha`). 27 RenderGrassForward (`RenderTarget=RTT_DEFAULT`, `sbGrassForward` CullMode NONE, ZEnable TRUE, ZWriteEnable FALSE, ZFunc EQUAL, `vsGrass`+`psGrassForward` calls `PbrLighting` with `BRDF_FLAG_DISABLE_SPEC_ON_ZERO_GLOSS`). 28 RenderGrassForwardPreZ (`RTT_NORMALS`, `sbGrassForwardPreZ`, normal/gloss/velocity only). Pixels `GrassShading` (`generated_grass.fxh:614-642`): `surfaceColorFactor[8]={1,0.8,1,0.6,1,0.8,1,1}` by `UV.x*6`; `MaterialID = GBUFFER_MATERIAL_ID_PLANT`; `Albedo = saturate(color)*colFactor`; `NormalWS = normalize(Normal)`; `Gloss = input.Gloss`; `AO = 1`; velocity from PositionWS/LastPositionWS.
  - Generated blade `vsGrass` (`generated_grass.fxh:215-547`): `bushelSize = S(cGrassQuality,cNodeLevel)`, `bushelId = uint(instanceID/bushelSize)+cBushelBufferOffset`, `bladeInBushelID = instanceID % max(bushelSize,1)`; bushel position PaS `(float2(PositionTlS)/B)·PatchSize`; fractal base-4 offset `offsets={(0,0),(1,1),(0,1),(1,0)}`, `maxOffset=PatchSize/B·0.5`, loop L times `bladeOffset += offsets[id%4]·maxOffset; id/=4; maxOffset/=2`; random seed `uint2((bushelPositionIS+bladeOffset)·B)` via `TeaRand5Rounds` (5-round TEA `functions.fxh:1064-1079`; `randBitsFloat` = `(bits & ((1<<n)-1))/((1<<n)-1)`): randPosDir 4b·2π, randPosOffset 4b·0.20, randRotation 4b, randScale 4b·2−1, randStiffness 4b·2−1, randColor 4b, randWidth 4b·2−1, randWindOffset 4b; randomMaterial; per bushel randBushelHeight 8b·2−1. Position: `BUSHEL_SPREAD=(q==5)?0.7:0.2`; `offsetPaS=bladeOffset+(cos,sin)(randPosDir)·sqrt(randPosOffset)·BUSHEL_SPREAD`; world via `PatchSpaceToWorldSpace` (island rot `{0,1,0,−1,0}[rot]`, x += x<0?IslandSize:0, + IslandPosition; `functions_grass.fxh:134-156`); clump displacement `cd=-sample(cClumpMap, pos.xz·0.23).rg; pos.xz += cd·0.05; clumpLen=|cd|`; `pos.y = SampleTerrainHeightNormal(...).height`. Material select `functions_grass.fxh:377-441`: `coverage=(coverageDiscrete/3)·(1−0.5)+0.5`; `groundType = randomMaterial <= coverage ? GT1 : GT2`; `numMaterials=min(translation[propset*numGT+gt].x & 0xffff,3)`; 0 → `materialId=0xffffffff` → `output.Position=FLT_NAN` discard; per material `strength_i=max(0, sample(cNoiseTex2, alpha, positionWS·SpreadFrequency_i·0.01)·SpreadAmplitude_i+SpreadOffset_i)`, cumulative → first `0.5·total < cumulative_i`; `rimScale`: if GT2 has no grass `smoothstep(0.5,0.8,coverage)` remapped `(v−0.5)/0.5` else 1.0. Scale: `bushelSizeNext=(L==maxLevel−1)?0:S(q,L+1)`; `fadeOut = bladeInBushelID >= floor(bushelSizeNext/4)`; `fadeOutScaling = fadeOut ? PatchLODTransitionValue : 1.0` (unpack `discrete/5` `functions_grass.fxh:53-55`; packed 5 bits = `int(clamp(2·(f[node+0x64]−0.5),0,1)·5)` `0x142576330` `s_44c` + `0x1425626d0`) ∈ {0,0.2,0.4,0.6,0.8,1}; `scale = BladeHeight·(1+BHV·randScale)·(1+BuHV·randBushelHeight)·fadeOutScaling·lerp(1,rimScale,RimFadeFactor)·RemapClamp(clumpLen,−1,1,0.75,1.5)·2·(max(vegetate,1−vegetate)−0.5)`. Width/distance: `lodValue = saturate((camDistance − 12)/64)` (0 at ≤12 m, 1 at ≥76 m); `bladeWidth = BladeWidth·(1+BWV·randWidth)/scale · pow(2, uint(lodValue))`; min clamp `tanFOV = cCameraBuffer[CAMERA_JITTERED].FOV.z`; `camDistanceWS = 10 + AbsPow(length(bladePos−camPos), 0.9)`; `sizeFactor = camDistanceWS · tanFOV / REFERENCE_VIEWPORT_HEIGHT · 3·3·2`; `bladeWidth = max(bladeWidth, sizeFactor)`; `bladeFlexibility = BladeFlexibility·(1+BFV·randStiffness)`. Ribbon `CalculateVertexPositionOS` `functions_grass.fxh:324-373`: `y = max(0, 1 − floor((vertexID+1)/2)/floor(numVertices/2))`; `x = (1−y³)·width·0.5·(vertexID even ? +1 : −1)`; z=0; UV `(x/width+0.5, y)`; normal `normalize(x,1,0)`; lean quat X angle `bladeFlexibility·y·2π`; yaw quat Y angle `clumpAngle + randRotation·2π·0.3 − 0.3π` (`clumpAngle = −AngleFromVector(float2(−cd.y, cd.x))`); view yaw `AngleFromVector(CamDirection.z, CamDirection.x)`; `rotation = normalize(lerp(rotation, viewRot, lodValue))`; normal rotated and terrain-normal-adjusted (`:383-405`); `currPositionWS = rotatedOS·scale + bladePos`; lastPositionWS with last wind; if `puddleFactor > 0.1` subtract `0.2·saturate(puddleFactor)` from y (`:429-445`). Wind (`:407-426`, `functions_wind.fxh:61-116`): `windGustStrength = WindGustStrength(pos,cAccumulatedWind)` = `1 + 0.1·saturate(2·sampleLF·sampleVLF)` (range 1.0..1.1; sampleLF from cWindTex `(pos.xz−accumulatedWind·0.9)/53` + noise offset from cNoiseTex2 `(pos.xz+accumulatedWind·0.16)/13` scaled 2 then /53; sampleVLF cNoiseTex2.g at `pos.xz/500+accumulatedWind·0.01`, both ·2−1); `currWindGustStrength = Remap(gust,0.9,1.1,0.7,1.3)·cCurrWindStrength·0.5`; `highFreqWindStr = Oscillate((cTimer.x+randWindOffset)·10)·0.03·cCurrWindStrength` (`Oscillate(t)=sin(t)+sin(0.689t)·sin(t)`); lean axis `normalize(float3(cCurrWindDirection.y,0,−cCurrWindDirection.x))`, angle `(currWindGustStrength + lerp(highFreqWindStr,0,lodValue))·π·0.1`; same last frame; colour `color.rgb *= 1+(windGustStrength−1)·1.9·cCurrWindStrength`; `GetWindDistanceFactor` (`LinearStep(100,30, dist·CAMERA_MAIN.FOV.w)`) is NOT called by generated grass (only plants/trees `ComputeWind` line 216). Colour: `colorBase=lerp(ColorBase1,ColorBase2,randColor)`, `colorTop=lerp(ColorTop1,ColorTop2,randColor)`, `color=GammaToLinear(lerp(colorBase,colorTop,positionOS.y))`; `terrainColor=SampleTerrainCoarseAlbedo(currPositionWS).rgb`; `terrainColorFactor=(Albion && vegetate>0.8)?0:lodValue`; Egypt blends terrainColor toward `GammaToLinear((90,90,50)/255)` by vegetate; `output.Color.rgb = lerp(color, terrainColor, terrainColorFactor)`; alpha=1; multiply by SampleTintMap; wildfire char `smoothstep(0.3,0.7,fireIntensity)` toward cCharColor (min 0.99); wetness darkening; gloss = Glossiness (max wetness, clamp ≤0.9), output gloss `gloss·lerp(1,cGlossinessDistanceFactor,lodValue)`; clip = MUL(posWS,MtxView) then MtxProj.
- **(c) What takes them away:** only per-island `PropVisibilityHide/Block` r32ui grids written by `csPropVisibilityUpdate` from cmd 173 records (raw actions HIDE 0/SHOW 1/BLOCK 7/UNBLOCK 8 only), tested by `IsVisible()` per bushel (hide AND block, plus 0.2-tile border probes), plus decal path (`GenerateGrassOnDecal`, alpha > 0.2 clears visible bit). Building footprints post cmd 173 **only if asset `Blocking/RemoveGrass` (+0x2a) != 0** (default 1; shipped 26 asset entries set 1, 81 set 0; templates SlotFactoryBuilding7, AqueductProducerSlot, AqueductProducer set 0). Street pieces call `0x14345d840` (raw HIDE) on tile rects. Work area removes nothing: `FreeAreaProductivity.HideGrassInRange` reader-only (`0x14292f3c0`, `+0x1f`), all shipped templates set 0 and no consumer found. Trees/felling do not remove grass (raw action 4 filtered out).
  - `IsVisible()` (`functions_grass.fxh:160-191`): `SamplePropVisibilityMap(positionWS.xyy)` samples two per-island r32ui grids `PropVisibilityHide_%d`, `PropVisibilityBlock_%d`; 4 subtile bits per tile, y flipped, `x = clamp(pos.x,0,TerrainSize.x−1)·4 + subtile`, `y = TerrainSize.y − clamp(pos.z,...) − 1`; subtile by nearest tile edge (min(dx,1−dx)<min(dy,1−dy) → dx<0.5?2:0 else dy<0.5?3:1); bit = pixel.x%32, word=(pixel.x/32, pixel.y); visible iff hide==0 && block==0 on own subtile AND neighbour subtiles at ±0.25/1.25 across 0.2-tile border (`border=0.2`); `csGenerateBushels` emits only bushels with map bit 0x8000 (`generated_grass.fxh:155-156`).
  - Grid writer `csPropVisibilityUpdate` (`prop_visibility.fx:99-153`) from cmd 173 path `0x1422d6c90` → `0x1422e6640` → `0x142459b10` → `0x14245d110`; action filter bytes at `0x14245d28f`: `76 0a 2c 07 3c 01 0f 87` (`cmp al,1; jbe ok; sub al,7; cmp al,1; ja skip_visibility`) accepts raw actions 0 HIDE, 1 SHOW, 7 BLOCK, 8 UNBLOCK only; each accepted calls `0x142573120` (505 B; loops terrain nodes `env+0x780`, node AABB with `PatchSize=i[island+0x1d0]<<level` and island transform `+0x44..+0x58`, frees overlapped tile ids via `0x142572d50` logging `"Terrain node ({},{},{}) freed tile {}"` `0x14559b060`; next frame `0x142576330` reallocates and re-runs PlaceGrass). Packer `0x1424a52c0` maps raw action 0→0,1→1,7→6,8→7; upload per frame `0x1425d8630` → `0x1425c52f0` compute or `0x14245fee0` full CPU grid upload `+0x150` hide / `+0x1b0` block.
  - Building footprint: `0x143387d90` (1141 B, called on object state add/remove from `0x14306bb80`, `0x143629070`, `0x143629360`, `0x143629450`, `0x143655140`, `0x143655a00`, `0x14404c840`) at `0x143387ecd..ee8` calls `0x14345e000(propHelper [session+0x1f0]+0x158, Blocking comp r2, t1==0, 1)` (t1=1 placed → arg3=0 → raw 7 BLOCK; t1=0 removed → arg3=1 → raw 8 UNBLOCK). `0x14345e000` (634 B): flags `b[asset+0xb4]&0x21` (`0x14345e035`), Blocking block via `0x1429f50d0(q[asset+0x20])` (`0x14345e04f`; getter 314 B property 338), arg4=1 calls `0x14345dc90(&s_e0, obj, blocking, &s_110)` (`0x14345e08b`). Inside `0x14345dc90` (869 B): **`0x14345dcf1 if b[arg3+0x2a] != 0`** (RemoveGrass, reader `0x142a752b0` stores tag `0x14568de50` into +0x2a via bool reader `0x140400350`); if 0 → `b[arg1+0x14]=0` goto `0x14345df9f` (no rect); if 1 → computes blocker footprint rect (octant `0x142266620`, position `+0x9c/+0xa4`, `+0x88+0x80`, blocker tiles `0x14229f7f0`/`0x14229fee0`, walks `0x14226e6c0`), stores rect/mode/`hasRect=1`. Back at `0x14345e1b3`: posts only if RemoveGrass rect or DeletePropsRadius rect exists (`0x14345e23e` skip); calls `0x143bd9920(&s_c8,0,u8(arg3),&s_128,&s_140,...)` at `0x14345e1f0` and `0x143460c80` at `0x14345e1fd` → `0x14345e810` (905 B) posts cmd 173: update b[0]==0 & rect → raw `(b[+1]!=0)+7` (7/8 BLOCK/UNBLOCK) flags `b[+0x2c]==1?10:2` (`0x14345ea87`); b[0]!=0 & rect → raw `b[+1]!=0` (0/1 HIDE/SHOW) same flags (`0x14345e9a4`); b[+0x18]!=0 → raw `(b[+1]!=0)+2` (2/3 REMOVE/RESTORE) flags 7/15 (`0x14345eb4c`). For building footprint b[0]=0 → BLOCK/UNBLOCK; raw 2/3 rejected by `0x14245d110` visibility filter (only CPU remove grid `+0x170` via `0x14245d440`), so DeletePropsRadius path is not a grass-hide path.
  - Shipped `RemoveGrass` (`about RemoveGrass`): property `Blocking/RemoveGrass` Boolean default **1** (properties.xml:2581); assets.xml 107 occurrences: **0×81, 1×26** (kinds OrnamentalBuilding 30, SlotFactoryBuilding7 26, DEPRECATEDProvinceStoryRuin 13, OrnamentalSlotBuilding 6, VisualBuilding_NoLogic 6, DEPRECATEDCampaignQuestObject 5, StaticBlockingObject 5, MilitaryTowerUnitSpawner 4, 6 others); templates.xml 3 all 0: `SlotFactoryBuilding7` (:6069), `AqueductProducerSlot` (:9064), `AqueductProducer` (:9165); assets with no tag inherit default 1.
  - Street/preview/debug: `0x14345d840` (224 B; called `0x14345d890` `0x143bd9920(&s_a8, arg2=1 constant DL=1, arg3, &s_c0, &s_d8, arg4)` and `0x143460c80`): update b[0]=1 → raw `b[+1]!=0` = arg3 (0 HIDE/1 SHOW), flags 2/10 on tile rect copy. Street pieces/preview `0x143520b50` (435 B; callers street tool `0x143573e20`/`0x143577470`) calls `0x14345d840(propHelper, rect, 0, 0)` at `0x143520c81` → raw HIDE on every preview record rect (rect expanded ±1 tile when record byte +0x10==1: `0x143520c0b..c54`: `(x1−1,z1−1,x2+1,z2+1)`). Same wrapper called by underground/sewer view `0x142d0acc0` (`0x142d0af57` arg3=0, `0x142d0af82` arg3=with_low(v7,1)), debug console `0x142dc5920` (`0x142dc61f9` arg3=0 / `0x142dc6254` arg3=1, and `0x14345dbd0` at `0x142dc62c7`/`0x142dc6332` strings `"block grass"` `0x1456e8460` / `"unblock grass"` `0x1456e8470`), ghost/placement `0x143506990`, `0x14345da80`, `0x143460d60`, `0x143460f50`, `0x14353e6d0`, protected `0x14f9263d0` (protected part). Rule: any rect handed to `0x14345d840` posts HIDE/SHOW (raw 0/1) accepted by filter → frees tiles, sets/clears hide bit; no RemoveGrass gate.
  - Decal: `GenerateGrassOnDecal=1` → `csUpdateGrassTileOnDecal` hides where decal diffuse alpha > 0.2, shows where < 0.2 only before 0x4000 set; launcher `0x1425771e0`; decal move `0x14256b8b0` frees tiles over old/new rect via `0x142573120` at `0x14256ba6c`/`0x14256bab5`; gate bit `(b[decal+0x75]&1)` at `0x1425772a0` (writer not in visible code; protected caller `0x14a4d3050` UNKNOWN). Counts from Job 205/261 as lead (not re-counted today): 753 of 4,311 DECAL entries set 1 in 2,708 cfg.
  - Work area: `FreeAreaProductivity.HideGrassInRange` reader `0x14292f3c0` stores tag `0x14567bb10` len16 into `+0x1f` via `0x140400350` (`0x14292f4e2`, `0x14292f4fc`); `about HideGrassInRange`: property default **1** (properties.xml:8879), templates.xml 3 all **0** (`Production Area` :5463, `Production Marsh Area` :5881, `ProductionEmbankmentArea` :6592), assets.xml none → all 19 shipped FreeAreaProductivity buildings inherit 0; no consumer in visible code (NOT FOUND) → work area takes no grass away. Owning building still hides own footprint only if its `Blocking/RemoveGrass` is 1.
  - Tree/felling: no removal: cut `0x142ccbfc0` posts cmd 173 raw action 4 flags 4 (`0x142ccc136`), rejected by `0x14245d290` (`76 0a 2c 07 …` rejects 4); regrow/spawn actions 5/6 flags 4 (`0x142cc8650`/`0x142cc9340`/…/`0x142d6e050`) also rejected; `HideGrassInRange` all 0; tree/stump cfgs no `<Decals>`. Confirmed today filter bytes `0x14345d28f`, cut call.
  - **Refuter (c):** old blanket "a building footprint hides grass" is refuted as universal — `0x14345dc90` tests `b[Blocking+0x2a]` RemoveGrass; when 0 leaves `hasRect=0` and `0x14345e000` at `0x14345e1b3..23e` skips `0x143bd9920`/`0x143460c80` unless DeletePropsRadius rect exists; buildings with RemoveGrass 0 (e.g. 26 SlotFactoryBuilding7 assets such as 2918 "Production Mountain Roman Iron Ore", 2916, 2954; `about SlotFactoryBuilding7`) send no footprint record and generated grass remains under footprint (only `GenerateGrassOnDecal=1` decal can hide it separately); woodcutter free-area radius never hides grass (`HideGrassInRange` no consumer); ghost preview `0x143506990` hides via `0x14345d840` regardless of RemoveGrass. So "a building or work area removes grass" is true only for RemoveGrass=1 building footprints (plus street/ghost/other `0x14345d840` callers and GenerateGrassOnDecal decals), false for work radii and RemoveGrass=0 buildings.
- **UNKNOWN / not checked:** direct link `VegetationPropSetName` (+0x68) → matched `q[object+0x20]` (both sides protected `0x14a9c0d30`/`0x14a961370`); protected bodies `0x14a961370`, `0x14a8c0ad0`, `0x14af608a0`/`0x14a82e4e0`, `0x14a9c0d30`, `0x14a4d3050`, `0x14a4d8b30`, `0x14f9263d0`, `0x14fde2410` (protected part); `Blocking/HidePropsRadius` consumer not traced (DeletePropsRadius consumed in `0x14345e000` arg4==3 branch for props CPU grid, not grass); decal GenerateGrassOnDecal counts from Job 205/261 not re-counted today; writer of `decal+0x75` bit0 not in visible code; terrain quadtree node-level selection by camera distance not decoded (only per-level density/LOD numbers); no game/viewer run.
- **Job 205/261 old wording marked:** blanket "building footprint posts cmd 173" is WRONG as universal (conditioned on Blocking/RemoveGrass != 0, default 1, 81 assets + 3 templates 0); work area never hid grass (`HideGrassInRange` 0); lead `b = i[terrain+0x1d0]` now resolved to 1 (32·0.03125).

### Job 326 addendum — refuter (c) corrections (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper refute read 2027-01-01 (deepseek's subagent, not read again by deepseek). Mask rule stands (hide/block grid, 0.2-tile border, tile free/recompute, decal alpha 0.2, felled tree action 4 rejected), with four corrections:
1. **Work area / polygon fields remove grass by a separate rule:** polygon areas of Category **Field (1), Plaza (2), Garden (4)** call the area-visibility wrapper `0x143460d60` (481 B; callers `0x143071520`@`0x14307193a`, `0x1430721a0`@`0x14307222d`, `0x143072510`@`0x143072683`, `0x143072a00`@`0x143072e1c`/`0x143073129`, `0x143073350`@`0x1430735e8`/`0x14307398d`, `0x1430780b0`@`0x1430782b7`, `0x1430783a0`@`0x143078652`, `0x143079e40`@`0x143079efb`, protected `0x14e3733a0` (protected part) @`0x14e373602`), which posts HIDE/BLOCK on the polygon rect; **Quay (0) and Fence (3) return without posting**. Gate bytes at `0x143460db3`: `asset = vt3(0x14746f648, i[arg2]); p = asset ? 0x14c5528f0(asset) : 0` (property 426 Polygon getter, protected part; thunk `0x1429fbed0`); `if p != 0 && (w[p+0x2a] == 0 || == 3): return;` (Category reader `0x14276f3c0` `66 89 47 2A` at `0x14276f57c`; enum table `0x145656900` → Quay/Field/Plaza/Fence/Garden). Posting: arg4!=0 → `0x14345d840(helper, rect, add=u8(arg3), cells)` at `0x143460e14` → `0x143bd9920(kind=1, add)` → raw action add ? 1 SHOW : 0 HIDE, flags `b[+0x2c]==1 ? 15 : 7`; arg4==0 → rect expanded ±1 tile each side (`0x143460e24..e93`) → `0x143bd9920(kind=0, add)` at `0x143460ec4` → raw action add ? 8 UNBLOCK : 7 BLOCK, flags `b[+0x2c]==1 ? 10 : 2`. Field polygon creation posts arg3=0 (`xor r8d,r8d` at `0x143071932` call `0x14307193a`; `0x1430783a0` `xor r8d,r8d` at `0x14307864f` call `0x143078652`); removal callers pass arg3=1. Shipped: 33 `<Template>ModulePolygonField</Template>` assets and 33 `<Category>Field</Category>` occurrences in assets.xml (e.g. asset 2732 "Module Field Roman Wheat" assets.xml:283921-283975, Category Field line 283971); all 33 ModulePolygonField assets Category Field → empty farm field polygon area hides grass by this rule, **not** `FreeAreaProductivity.HideGrassInRange` (`HideGrassInRange` still reader-only `0x14292f3c0` +0x1f, shipped templates 0, no consumer; `117 text HideGrassInRange` 1 hit string `0x14567bb10` at `0x14292f4db`; `field 0x1f --in 0x14290000 0x142a0000` 0 hits).
2. **Building footprint gated by `Blocking.RemoveGrass`** confirmed: `0x14345dc90` at `0x14345dced` bytes `44 38 7e 2a 75 09 44 88 7b 14 e9 a3 02 00 00` = `cmp byte [rsi+2Ah],r15b; jne ...; mov byte [rbx+14h],r15b; jmp 0x14345df9f` (RemoveGrass 0 → rect-valid byte 0, return); `0x14345e000` tests rect valid `sil` (`0x14345e0a5` `movzx esi, byte ptr [rsp+5Ch]`) and second rect valid, skips `0x143460c80` at `0x14345e23e` when both 0. Shipped 0×81, 1×26, templates 3×0 (SlotFactoryBuilding7 :6069, AqueductProducerSlot :9064, AqueductProducer :9165); default 1.
3. **Second building wrapper does NOT test RemoveGrass:** `0x14345da80` (322 B; entry bytes `0x14345dab4 48 8b 03 45 33 c0 48 8b cb ff 50 10 48 85 c0`; calls `vt2(obj,338,0)` only to check Blocking block non-null; never loads `+0x2a`; builds footprint rect via `0x14f1af5d0` (protected part) at `0x14345dae5`; posts `0x14345d840(helper,&rect,u8(arg4),0)` at `0x14345db0e` or manual kind-1 update `b[+0]=1,b[+1]=arg4` + `0x143460c80` at `0x14345db77`). Callers `0x142d16300`@`0x142d16878`/`0x142d1688e` and `0x14345d9a0`@`0x14345d9f3` (from `0x142d153b0`@`0x142d15499`/`0x142d154a9`, `0x142d18f70`@`0x142d19227`). So RemoveGrass=0 is proven to skip `0x14345e000`/`0x14345dc90`, not proven to skip this second wrapper.
4. **Old byte address off by 2:** cmd 173 filter starts at **`0x14245d28d`** (`cmp al,1` @`0x14245d28d`, `jbe` @`0x14245d28f`, `sub al,7` @`0x14245d291`, `cmp al,1` @`0x14245d293`, `ja` @`0x14245d295`; bytes `3C 01 76 0A 2C 07 3C 01 0F 87 02 01 00 00`), not `0x14245d28f` as Job 205 wrote; behaviour same (raw 0,1,7,8 pass; `call 0x142573120` at `0x14245d2a7` confirmed). Packer `0x1424a52c0` raw→PVA `0→0, 1→1, 2/4→2, 3/5→3, 6→4, 7→6, 8→7` (`0x1424a5332-0x1424a5379`); PVA 0 HIDE,1 SHOW,2 REMOVE,3 RESTORE,4 DELETE,5 UNDELETE,6 BLOCK,7 UNBLOCK (`constants_prop.fxh:17-24`). `0x143460f50` (521 B; callers street graph/pieces `0x142d8d720`, `0x142d94b00`, `0x142efbd60`, `0x142f0bc60`, `0x14353e6d0`) also calls `0x14345d840` or `0x143460c80` (same grid). Shipped shaders verified: `functions_prop.fxh:25-58,63-76`, `functions_grass.fxh:160-191`, `generated_grass.fxh:88-91,156,195`, `prop_visibility.fx:99-153`.
