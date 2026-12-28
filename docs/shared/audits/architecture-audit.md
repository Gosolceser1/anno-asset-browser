# Architecture audit — app/ (2026-12-07)

Measured, not guessed: import graph from the AST (top-level and in-function
imports), per-method Tk / state / call analysis of `AssetBrowser`, grep for
duplicated implementations, and the clean-code static audit
(`scratchpad/cleanaudit.py`). Test baseline: `python -m unittest discover -s
tests` → 539 tests OK.

## 1. Dependency graph (what imports what)

```
anno_rda_gui ──► anno_rda_extract (core, no app imports)
     │       └─► blender_setup, debug_tools
     └─(lazy)► anno_asset_browser ──► anno_rda_extract, mesh_viewer, package_glb,
                                      ifo_markers, prp_fields, rdm_animation,
                                      rdm_multimesh, sequence_names, blender_setup,
                                      (lazy) rdm_skin, rdm_glb_colors, game_lighting,
                                      blender_project, project_diff, package_debug
mesh_viewer ──► ifo_markers, (lazy) gl_viewer, outliner_panel, rdm_skin, project_diff
gl_viewer ──► (lazy) game_lighting
open_model / open_project / render_model ──► blender_project, blender_preview_utils
```

* The graph is almost a tree. `anno_rda_extract` (archive format, install
  detection, extraction, CLI) imports nothing from the app: a good core.
* One cycle: `anno_asset_browser ⇄ package_debug` (`package_debug` imports
  the browser for a shader table; the browser imports `package_debug` lazily).
* `anno_asset_browser` is the hub: it imports 16 of the 27 modules and is
  imported by the GUI only. Every other module is a leaf or close to one.

## 2. The real problem: `AssetBrowser` is a UI class holding the domain

| Measure | Value |
|---|---|
| `AssetBrowser` methods | 253 (10,170 lines) |
| Methods that touch Tk (widgets, vars, `after`, dialogs) | 86 — 4,106 lines |
| Methods that never touch Tk | 167 — 5,735 lines |
| Places where tests/tools build a half-initialised browser with `object.__new__(AssetBrowser)` and hand-set attributes | 70, in 19 files |
| Defensive `getattr(self, "_x", default)` reads inside the browser | 144 |

The non-Tk methods are the package builder, CFG walking, material resolution,
RDM→GLB conversion and its cache, animation lookup, the asset index and the
Blender staging. What they share is small and specific: the archive view
(`entries`, `_read_entry`, `_read_bytes`, `_pick_ref`, `filedb`, game) — used
by 33 of them — plus tool paths (`texconv`, `rdm4`). Results travel back as
browser attributes (`_last_dep_counts`, `_last_dep_trace`,
`_last_package_components`, `_dep_reports`, …) instead of return values.

The 70 `object.__new__` fakes and 144 defensive `getattr`s are the evidence:
the domain code cannot be used without a fake UI object, so every caller
re-creates one by hand (`tools/audits/audit_package_rdm.py` sets 15
attributes; `package_debug` calls private browser methods).

## 3. Other large modules

| Module | Finding | Responsibilities mixed |
|---|---|---|
| `anno_rda_extract.py` (6,111) | Clean dependency-wise; 229 `print`s are CLI output (fine). `_ow_html` 383 lines, `cmd_overwrites` 320, `build_parser` 274, `Extractor` 684. | RDA format + install detection + extraction + verify + overwrite/diff HTML reports + DDS conversion + CLI |
| `anno_rda_gui.py` (3,239) | One class `App` of 2,819 lines; `_build_extract_tab` 283. | Tk layout + settings + job runner (subprocess, kill tree) + Blender launch |
| `mesh_viewer.py` (2,682) | `GlbModel` 751 lines (GLB parsing/skinning) inside the viewer module. | GLB decoding + Tk viewer |
| `gl_viewer.py` (2,710) | `GLMeshRenderer` 1,380 lines. Cohesive (OpenGL rendering). | Mostly one responsibility; lower priority |

## 4. Duplicated implementations

| What | Where | Note |
|---|---|---|
| GLB container read/write | `anno_asset_browser`, `debug_tools`, `glb_animation`, `mesh_viewer`, `package_glb`, `rdm_glb_colors`, `rdm_multimesh` (7 modules, ~10 copies) | Strictness differs per copy (some validate magic/length, some don't) |
| 4×4 matrix multiply | `gl_viewer._mat_mul`, `mesh_viewer._mat_mul`, `package_glb.mul_mat4`, `rdm_skin.mat_mul` | Same column-major layout |
| Quaternion → matrix | `mesh_viewer`, `package_glb`, `rdm_skin` | |
| texconv lookup | `anno_asset_browser.find_texconv`, `anno_rda_extract._find_texconv` | Same search order today; can drift |
| No-console subprocess flags | `anno_asset_browser`, `blender_setup`, 3× inline in `anno_rda_extract`, 2× in `anno_rda_gui` | |

## 5. Error handling and safety (static counts, app/ only)

* 187 `except Exception`; 24 of them silent (`pass`/`continue` only), 143
  silent narrow handlers. Many are deliberate (optional viewer, best-effort
  cache) and carry a `noqa` reason; the silent ones need a one-by-one review,
  not a blanket change.
* `pickle.load` on two local cache files the app writes itself
  (`anno_asset_browser` lines ~2950, ~5340). Not untrusted input today, but a
  JSON format would remove the risk class entirely.
* No linter, formatter or type checker is configured.

## 6. Bug found by this audit (fixed)

Package GLBs were **not reproducible**: parts were merged in the order the
conversion threads finished, so the same CFG gave different bytes on each
build (5 of 10 built 1800 packages, 2 of 10 for 117). Content was the same,
but cache comparisons and diffs could not trust the bytes. Fixed in
`package_glb._part_order` (merge in first-placement order); regression test
`tests/test_package_glb.py` fails on the old order. Verified: 7 affected
packages have identical node trees, geometry bytes, materials (textures
resolved) and skins under old and new order; two full baseline runs (120
CFGs, 20 builds) are now byte-identical.

## 7. Proposed structure (based on the graph above)

Separate by responsibility, keep the flat `app/` folder for now. Moving into
packages changes every import in 70 test files, the tools and the Blender
launch scripts — do it last, once the boundaries exist, or it is only a
cosmetic reorganisation.

| New module | Takes from | Why |
|---|---|---|
| `package_glb.py` ✅ done | `AssetBrowser` (15 pure helpers, 677 lines) | Pure placement math + GLB merge; now testable without a browser |
| `glb_io.py` ✅ done | the ~10 GLB read/write copies | One validated reader/writer (shared with the add-on) |
| `external_tools.py` ✅ done | texconv/rdm4 finders, no-window flags | One answer for "which texconv" |
| `game_archive.py` — `GameArchive` ✅ done | `entries`, readers, `_read_entry`, `_read_bytes`, `_pick_ref` (split into one method per fallback rule), `_best_lod`, path rules | The shared dependency of 33 domain methods. The browser forwards its old attribute names to it, so tools and half-built test browsers keep working |
| `cfg_package.py` — `PackageBuilder(archive, converter)` | `_collect_cfg_package_nodes`, `_build_cfg_package_glb`, scene markers, props, decals | Returns a `PackageResult` (counts, trace, components) instead of writing browser attributes |
| `rdm_convert.py` | `_convert_rdm_to_glb`, GLB cache, in-flight table | Conversion + cache, shared by preview and package |
| `glb_materials.py` ✅ done | `_patch_glb_materials` (388 lines), RDM material names, ShaderID / PRP shader tables, engine placeholders | Material patch on converted GLBs |
| `scene_markers.py` ✅ done | `_collect_cfg_scene_markers` (160 lines, nested closures) | Lights/particles walk over any `read_entry` |
| `cfg_text.py` ✅ done | 16 stateless CFG readers: model blocks, material records, animations, sequences | CFG parsing without a browser |
| `asset_index.py` | scan, index cache (pickle → JSON), GUID index | Index lifecycle without Tk |
| `blender_bridge.py` | staging, round-trip check | Blender integration |
| `anno_rda_extract` split | `rda_format`, `install`, `extractor`, `overwrite_report`, CLI stays in `anno_rda_extract` | Format vs workflow vs reports |

`AssetBrowser` keeps only Tk: widgets, events, and calls into these objects.

## 8. Order of work (each step: tests + package baseline + GUI harness)

1. ✅ `package_glb` (done, verified as above).
2. ✅ `glb_io` + `external_tools` (named so the add-on's `tool_paths` cannot
   shadow it).
3. ✅ `GameArchive` (done). Next: `PackageBuilder` returning `PackageResult`. Measured: the package
   code is 54 browser methods, 2,928 lines, none touching Tk. The
   biggest win; tests and tools switch from `object.__new__` fakes to a real
   archive object built from a dict of entries.
4. `rdm_convert`, `glb_materials`, `asset_index`, `blender_bridge`.
5. `anno_rda_extract` split; `App` job runner out of the Tk class.
6. Tooling: ruff (lint + format) and a pre-commit check, then type hints on
   the new module boundaries first.

Must stay compatible: CLI arguments, saved GUI settings, cache folders, the
user-test zip layout, `tools/` scripts, and the Blender add-on hand-off.
## 2026-12-20 full-project re-analysis against the IslandEditor-Old rules

Measured over `app/` (73 Python modules, 59,270 lines) and `tests/` (167 files, 1,604 tests):
- Largest modules: `anno_asset_browser.py` 12,585 lines / 436 functions / 42 local imports; `anno_rda_extract.py` 6,148 / 203; `gl_viewer.py` 4,798 / 104; `mesh_viewer.py` 3,858 / 162; `anno_rda_gui.py` 3,568 / 165; `feedback_actors.py` 1,680; `cfg_text.py` 1,383; `glb_materials.py` 1,372; `debug_tools.py` 1,244; `package_glb.py` 1,081.
- Test reach: modules with no textual test reference are `gl_hdr.py` (236 lines), `scene_panel.py` (229), `open_project.py` (67). Error handling still has 276 `except Exception` and 168 pass-only handlers (AssetBrowser/UI-heavy).
- Numeric literals concentrate in the viewer/engine rule modules: `gl_viewer.py` 1,967, `mesh_viewer.py` 1,264, `glb_materials.py` 251, `game_lighting.py` 177, `plant_wind_1800.py` 223, `cloth_1800.py` 217, `particle_playback.py` 284, `particle_117.py` ~50 constants.

Rule-compliance findings (highest impact first):
1. Rendering is still a hand-written OpenGL/GLSL reconstruction, not the shipped `.fxo` pipelines. No `.fxo` reader exists in `app/`; `gl_viewer.py` holds hand-written vertex/fragment/post/particle shaders and `_APPROXIMATED_SHADERS = {mine_cutout, cutout, destruct, liquid, flipbook, mockup, icon, vertex_anim, planet, planet_water, skin, hair}` falls back to the default PBR path. `gl_particles.py` and `gl_hdr.py` also carry hand-written GLSL. OpenGL cannot bind DXIL; a true 1:1 rewrite needs an effect/pipeline layer (D3D12 or a decoded effect evaluator), not more GLSL patches.
2. Duplicate/dead material schema work: `shader_params.py` (existing) already parses 1800 `.fx` and 117 `.fxm` parameter blocks and is installed by the browser at `anno_asset_browser.py:3924`, but has zero consumers; the new `material_params.py` parses 117 `.fxm` into structured types/defaults and is now used for selected cfg defaults. These two readers must be consolidated (one schema layer) before more defaults move.
3. Typed engine values/formulas remain throughout: `gl_viewer.py` (studio worlds, tonemap/tonemap constants, water `BASE_WATER_SPEED`, `ENGINE_MAX_ANISOTROPY`, shadow/lighting/BRDF formulas, water/glass/plant shader ports), `game_lighting.py` (typed ambient fallbacks `LightColor`, `GroundColorAmbient`, `SunAO` 0.099, exposure/tonemap defaults, approximated 117 sky fill `0.55`, 1800 ground fill `0.55`, `ENV_IRRADIANCE_1800`, `SPECULAR_MIP_1800`), `sea_surface.py` (hardcoded per-game `SEA_SETTINGS`, `METRES_PER_UV = 8.0`, `EXTENT_RADII = 6.0`, inferred reflectivity 0.02 and waterline y=0), `particle_117.py` / `particle_playback.py` (shader constants and inferred unlit/self-occlusion/phase values), `cloth_1800.py` (typed solver constants), `plant_wind_117.py` / `plant_wind_1800.py` (typed wind defaults/deflections/gust constants), `glb_materials.py` (`ANNO_SHADERS` shader-ID tables with inferred `?` rows, `ALPHA_REF_SHADERS`, `WATER_SCATTER_FALLBACK`, `METAL_AO_STRENGTH`/`MIN_ROUGHNESS`/`GLOSS_ALPHA_MIN_STD`), `prp_fields.py` (hand-written RENDERED/SCENE/ENGINE_UNUSED/NEUTRAL tables), `cfg_text.py` (water/splat/alpha-fade/parallax/cloth defaults; only the 117 `.fxm` ones migrated so far).
4. Offline derived data instead of runtime engine values: `sky_117.json` is a 549 KB baked artifact (`tools/bake_sky_117.py`) consumed by `game_lighting._baked_sky_117`; the physical-atmosphere SH/specular cube should come from the 117 engine/atmosphere at runtime or be reported as a gap. `gl_viewer` reads 117 sky cube data from it (`_upload_baked_cube`).
5. External tool dependency still present outside viewing: `anno_asset_browser.py` calls bundled `rdm4`/`texconv` for Blender/export/staging paths (permitted only for Blender/export; must confirm no viewer path falls back), and `rdm4_textures` / `rdm_multimesh` / `rdm_glb_colors` duplicate parts of the in-memory `rdm_mesh` + `rdm_glb` path.
6. Animation/scene behavior still has INFERRED/approximate rules: `feedback_actors.py` (117 spawner/runner assumed to equal 1800; base walk speed 5 m/s and turn speed 180/s fallbacks; corner arc/flag-4 planner not reproduced; spline pause 1.0 s; deterministic seed differs from engine mt19937 clock; target dummy direction not used), `rdm_skin.root_fit` heuristic, `particle_117` not-ported list (6-way lights, shadows, distance LOD, BypassExposure partially, motion-vector flipbooks, blend textures), `particle_playback`/`gl_particles` open gaps (scene wind/WindImpact, soft particles, night darkening, lit effects outside game light), `cloth_1800` viewer solver approximations, audio bus/3D/RTPC open items in `sounds_*`/`wwise_*`.
7. Open visual gaps from the fix log remain: 1800 cloud shadows/fog (colour table, bloom and SSAO are done since), 117 eye adaptation, water `DETAIL_MAP_ENABLED` / `VERTEX_COLOR_FOAM` / scene-copy refraction / SSR, cloth-hair-skin BRDFs, night-glow per-instance channel selection, studio LookDev constants, Blender add-on only converts DDS mip 0, and the 4 non-block DDS fallback cases.
8. Architecture: `AssetBrowser` remains a UI/domain monolith (42 local imports, 436 functions, many `object.__new__` test fakes from the earlier audit); domain modules (`game_archive`, `package_glb`, `cfg_text`, `glb_materials`, `scene_markers`, `glb_io`, `external_tools`, new `engine_runtime`/`shader_defines`/`material_params`) are the right extraction direction. `anno_rda_gui.py` still owns a 3.5k-line Tk App and job runner.

Rewrite status at this point:
- Done: `engine_runtime.py` (PE32+ mmap executable reader, checked immediates/LEA/wide strings, NF-ENGINE-CONSTANT), `shader_defines.py` (shipped `defines.fxh` reader; shadow radius/samples migrated off typed globals), `material_params.py` (117 `.fxm` schema, 23 files / 23 materials / 311 params; GameArchive cached loader; schema defaults wired into selected cfg_text records and model_plant defaults), river-plant C4b role correction.
- Next rewrite order: (a) consolidate `shader_params.py`/`material_params.py` and add the 1800 material-default reader from shipped sources; (b) replace remaining typed defaults/tables in cfg_text/glb_materials/prp_fields/game_lighting/sea_surface/wind/cloth/particles with runtime readers and NF reports; (c) split AssetBrowser domain into PackageBuilder/index/cache; (d) introduce the shipped `.fxo` effect/pipeline layer and remove hand-written GLSL/pass approximations; (e) close the INFERRED animation/feedback/audio/particle gaps and add engine-run verification + hardcode baseline gate.
