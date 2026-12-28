# The Blender add-on for both games (Anno 1800 / Anno 117)

Investigation, 2026-12-12. Sources: the two upstream repositories (xor-menter's add-on, discontinued, continued as
[anno-mods/Blender-Anno-1800](https://github.com/anno-mods/Blender-Anno-1800) and
[anno-mods/Blender-Anno-117](https://github.com/anno-mods/Blender-Anno-117)), the tree this project ships in
`tools/blender-addons/io_annocfg`, the copy installed under `%APPDATA%\Blender Foundation\Blender\5.3\scripts\addons\io_annocfg`,
and the app side (`app/blender_setup.py`, `app/blender_project.py`, `tests/test_vendored_sync.py`, `tests/test_addon_*`).

## 1. One add-on, two forks

Both upstreams are the same GPLv2 package, `io_annocfg`, forked per game:

| | Blender-Anno-1800 | Blender-Anno-117 |
|---|---|---|
| `bl_info` | "Annocfg ImportExport", v4.0.1, Blender 5.1 | "Anno 117 Blender Addon", v4.0.0, Blender 5.1 |
| Description | creating/importing/exporting **Anno 1800** cfg | creating/importing/exporting **Anno 117** cfg |
| Python files | 32 | 32 |
| Requirements | rdm4, texconv, AnnoFCConverter, A.N.T. Landscape | rdm4, texconv, FileDBReader; README says SimpleAnnoFeedbackEncoding does not work for 117 |
| Documentation | island XML import/export, asset library | no island section |

The two file sets differ in **exactly four files**, all shader classes:

- 117 only: `shaders/a8_default_shader.py`, `shaders/a8_decal_shader.py`
- 1800 only: `shaders/default_shader.py`, `shaders/decal_shader.py`

Everything else is the same file name with forked contents (2-4 % of lines on the shared modules, more where the game
data forced changes). So the add-ons are not independent projects; they are two branches of one add-on.

## 2. What actually differs

| Concern | Anno 1800 fork | Anno 117 fork | Where it shows |
|---|---|---|---|
| CFG text | well-formed XML (7,927/7,927 parse) | not well-formed: `</>` short closers, `<Tag [Sub]>` and `<Tag;>` exporter suffixes, control bytes. A strict parser rejects **18,184 of 19,444** CFGs before tag normalization; 385 keep truncated byte fields | `utils.expand_short_closers`, `utils.strip_invalid_brackets`, `section_markers.py` |
| Section markers | none | every shipped CFG writes empty `<Common [ModelCommon]>` markers, **547,337** of them, naming the shader component that owns the following fields; the suffix is not valid XML | import strips the suffix, export restores it from the source file or from a table built from every shipped 117 CFG |
| Object menus | `mesh.add_anno_*`, `add.anno_objects` | `mesh.add_a8_117_*`, `add.a8_objects_117` | `operator/cfg_operators.py` |
| Shader menus | full list (Decal 1, Cloth 0, Glass 2, Mine Cutout 4, Cutout 5, Destruction 6, Liquid 7, Default 8, Mockup 18, prop shaders) | only Default 117 (ID 8) and Decal 117 (ID 1) in the menu; only those two operators registered | `operator/cfg_operators.py` |
| Default shader | `AnnoDefaultShader` (`default_shader.py`) | `A8_DefaultShader` (`a8_default_shader.py`) | `shaders/` |
| Decal shader | `DecalShader` (1,602 B) | `A8_DecalShader` (A8 components, ShaderID 1, decal vertex format) | `shaders/` |
| Materials | PBR/prop shaders | MULTI_DYE (skin/hair/cloth), A8 terrain maps, 117-only ShaderID 21/22/23 wind | `material.py`, `shaders/shader_components.py` |
| IFO | name-first records, float fields | name-last records, fixed-point twins (`xf`/`wf`), `<i>` text layout differs | `anno_objects.IfoFile` |
| Animations | rdm4 reads its animation RDMs | rdm4 cannot read 117's animation-only RDMs; tracks must be merged in Python | `rdm_animation.py`, `glb_animation.py` in the unified tree |
| Multi-mesh RDM | rdm4 exports the first Meta record | character/unit bodies are several Meta records (Egypt archer: 12), so they fragment | `rdm_multimesh.py` |
| Feedback | "no sequence" = -1 | "no sequence" = 0, large encoded sequence ids, extra enum entries | `feedback_enums.py` |
| Island XML | import/export, A.N.T. Landscape | not documented in the 117 README | `island_maps.py` and the island operators |
| .fc files | external AnnoFCConverter subprocess | external AnnoFCConverter subprocess too (the README omits it but the code calls it) | both forks call the converter; **this project** replaced it with `fc_codec.py` |

## 3. How the project unified them

### One package, one install for both games

- `app/blender_setup.py:addon_source` points at `tools/blender-addons/io_annocfg`; `ensure` copies that tree into the
  detected Blender profile and enables it. `addon_fingerprint`/`is_installed` reinstall when the tree changes. The app
  refuses Blender older than 4.2 (`MIN_ADDON_BLENDER`), while the shipped `bl_info` says Blender 4.2.
- The app hands both games the same staged project (GLB + CFG + companions, `app/blender_project.py`). The
  `.anno-project.json` records the game for reopening (`app/open_project.py`), but the add-on never reads it: its
  behavior is **detected from the data**, not from a game switch. There is no `game` preference in the add-on.

### The merged tree

Measured with `difflib.SequenceMatcher` against both upstream files:

| Local file | Closer to | Similarity | What it is |
|---|---|---|---|
| `__init__.py` | 1800 | 0.999 (only version/blender lines differ) | 1800 registration base: imports `cfg_operators`, `fc_operators`, feedback UI |
| `operator/cfg_operators.py` | 117 | 0.912 vs 1800's 0.862 | the 117 object/shaders file; ids renamed `a8` -> `anno_117`, menus relabeled; 1800's full shader operator set imported and registered |
| `operator/fc_operators.py` | 1800 | 0.882 vs 117's 0.877 | keeps 1800 ids (`mesh.add_anno_cfgobj`, `mesh.add_anno_feedbackfile`, `mesh.add_anno_dummy*`), prints removed, operator init fixed for Blender 4.4+ |
| `feedback_ui.py` | both | 0.999 / 1.000 | shared, unchanged |
| `feedback_enums.py` | 117 | 0.982 vs 1800's 0.937 | 117 sequence enums, extended by this project |
| `anno_object_ui.py` | 117 | 0.992 vs 1800's 0.984 | shared UI, lightly extended |
| `material.py` | both | 0.921 | shared base, extended |
| `shaders/shader_components.py` | 117 | 0.662 vs 1800's 0.576 | the shared shader component layer, heavily extended (MULTI_DYE, A8 maps, ...) |
| `shaders/shader_base.py` | neither | 0.343 | rewritten shared base |

File-set union: the local tree has **all 32 upstream files** (both forks' shader files, including
`shaders/a8_decal_shader.py`), plus project modules that are in neither upstream:

`fc_codec.py` (.fc <-> cf7 in Python for both games, byte-exact on all 3,309 shipped files), `glb_io.py` (one GLB
container reader/writer), `glb_animation.py` (merge RDM tracks into an rdm4 GLB; the 117 animation fallback),
`rdm_animation.py` (RDM animation reader), `rdm_multimesh.py` (every Meta record of a multi-mesh RDM), `orientation_stack.py`
(fold stacked ORIENTATION_TRANSFORMs, 358 in 117 / 59 in 1800), `section_markers.py` (117 marker suffixes),
`island_maps.py`, `export_state.py`, `file_ops.py`, `filedb_conversion.py`, `texture_conversion.py`, `rdm_conversion.py`,
`rdm_formats.py`, `tool_paths.py` (tool auto-detection), `anno_floats.py` (shortest float32 formatting),
`node_program.py` and `shaders/rock_stone.py` (the stone, ice and snow of Anno 1800's rocks), `scene_waiting.py` and
`model_copies.py` (fast import of large assets).

Shader unification is explicit: both default shaders survive (`AnnoDefaultShader` for 1800, `A8_DefaultShader` for
117) and **import picks by the CFG's game**: `section_markers.detect_game` (markers, then `data/base`/`shared` path,
then the app's `ANNO_RDA_GAME`/scene property or the add-on's Game preference) sets a per-import game, and
`AnnoObject.shader_for_id` maps ShaderID 8/1 to A8 on 117 and the classic shaders on 1800. The decal class is unified as
`DecalShader` for 1800 and `A8_DecalShader` for 117 (the 117 fork's class, kept in `shaders/a8_decal_shader.py`). Every
material field still round-trips; unknown 117 ShaderIDs (21/22/23) store their raw `<Config>` in
`anno_unknown_shader_xml` and export it verbatim.

### Shared with the app, vendored on purpose

The add-on cannot import `app/`, so six modules are byte-identical copies: `glb_io.py`, `glb_animation.py`,
`rdm_animation.py`, `rdm_multimesh.py`, `fc_codec.py`, `node_program.py` (shader calculations as nodes). `tests/test_vendored_sync.py` fails when a copy drifts (a drifted
`glb_animation` once shipped duplicate/backwards keyframes to Blender).

### Behavior that stays game-specific but lives in one path

- `utils.expand_short_closers` handles the `</>` form in both games' IFO/XML (237 117 + 2,334 1800 IFOs use it);
  `strip_invalid_brackets` drops the 117 suffixes and control bytes before parsing.
- `section_markers` runs for every import/export but is a no-op for 1800 (it has no markers).
- `IfoFile` reads both field orders and keeps fixed-point texts verbatim on export.
- `rdm_multimesh` fixes multi-Meta RDMs for any game; `glb_animation` merges the tracks when rdm4 cannot read the animation, and poses
  the joints a clip does not name on the output of both (`clip_pose.py` picks the game's pose path).
- `fc_codec` replaced the external converter for both games (the 117 upstream still calls it, and the app's older
  installed snapshot still has `fc_conversion.py`).
- The 15 `tests/test_addon_*` files cover these modules headlessly; they import the add-on through `sys.path`.

## 4. Leftovers and rough edges

- `bl_info` now says "Annocfg ImportExport (Anno 1800 / 117)", version 4.0.1, Blender 4.2 (the bundle's own floor;
  upstreams require 5.1), with no doc/tracker URLs, since this is a merged build rather than either upstream.
- The object-creation menu is still the 117 set ("Empty MainFile (117)", ...). The 1800 base operator
  `mesh.add_anno_cfgobj` in `fc_operators.py` remains unregistered; only its feedback subclasses are registered.
- `simple_anno_feedback_encoding.py` is still shipped with 1800-flavored ids. Import and export now warn and use the
  `.fc` when the CFG is Anno 117, but the operator cannot know the game before reading the file, so the menu still
  offers S.A.F.E. for a 117 asset.
- `feedback_enums.py` has duplicate actor names with different GUIDs (`objectmovers`, `cat`, `black_panther`). Both
  upstreams carry the same duplicates, so this is unresolved game data rather than a merge defect; the last GUID wins and
  a custom GUID can be typed in.
- A saved `.blend` has no add-on format-version marker, so an older project opened in a newer add-on is not checked
  (the CFG-first workflow makes that acceptable).
- No in-repo headless Blender test exists; the 2026-12-12 audit used a temporary smoke script (results in section 6).

## 5. If we want a cleaner unification

1. Relabel the object menu entries per game (or make them neutral), and register or delete the 1800 base object
   operator.
2. Add a `.blend` format-version property if project compatibility ever becomes a requirement (not needed for CFG-first).
3. Add the headless smoke script under `tools/dev/` so both games' import/export round-trips run with the rest of the
   checks.
4. Resolve the duplicate actor GUIDs per game (or show both entries) when the 117/1800 feedback panels are split.

## 6. 2026-12-12 audit and fixes

Checked with `pyflakes`/`compileall`, the 15 `tests/test_addon_*` files, and headless Blender 5.3 against extracted real
assets (117: pony, a decal, a feedback group, a ShaderID 22 CFG, a truncated CFG; 1800: waterfall, park decal, a
feedback group). Fixes:

1. **Game detection and shaders** — `section_markers.detect_game` (markers, then `data/base`/`shared` path, then the
   app's `ANNO_RDA_GAME`/scene property or the add-on's Game preference); `AnnoObject.shader_for_id` selects the A8
   set for 117 (ShaderID 8 and 1) and the classic set for 1800. Imported 117 materials now use `A8_DefaultShader` /
   `A8_DecalShader` (the latter was missing from the merged tree and is restored); unknown 117 ShaderIDs still preview
   with the default and export their raw XML verbatim (verified ShaderID 22, 13/13 markers).
2. **Shader menu** — `ANNO_MT_shaders` lists both games' defaults and decals plus cloth, cut out, mine cut out, glass,
   destruction, liquid, mockup and the prop shaders; menu ids follow Blender's `_MT_` rule (the 5.3 registration
   warnings are gone). New source files: `shaders/a8_decal_shader.py`, `anno_floats.py`.
3. **Feedback** — S.A.F.E. is gated for 117 on both import and export (warning, then the real `.fc`); loading a feedback
   unit no longer crashes on an unknown GUID or a broken CFG; exporting a CFG without a `.fc` reports INFO, not ERROR
   (previously every plain building export raised `RuntimeError`); 117 feedback is imported from the shipped `.fc`
   through `fc_codec` and exported back.
4. **Robustness** — unparseable CFGs/IFOs/island XML report the file and continue instead of surfacing a Python
   traceback (four shipped 117 CFGs are truncated); feedback CFG parsing uses the same readable-XML path as CFG import.
5. **Float formatting** — `anno_floats.format_float` prints the shortest plain decimal that round-trips to the same
   float32 instead of six fixed decimals. A 117 pony CFG and IFO now re-export with **0 changed fields** (previously
   every position/mesh bound moved by up to 1e-6); 1800 values are numerically identical, only trailing zeros differ.
6. **Metadata** — the add-on presents itself as Anno 1800 / 117, 4.0.1, Blender 4.2+, and no longer points at the
   discontinued xormenter repository.

Verification (headless Blender 5.3, real assets): 117 pony imports 31 objects / 6 meshes / 3 materials / 1 action and
an armature, exports the CFG and IFO with all 20 section markers restored and no changed fields (the
`MaterialLODInfos` deletion is the export option's documented default); 117 decal and 1800 decal pick
`A8_DecalShader`/`AnnoDecalShader`; the 117 feedback group imports as 117, round-trips the `.fc` semantically equal
(only formatting/order differs) and falls back with a warning when S.A.F.E. is requested; a corrupt 117 CFG reports the
parse error cleanly; 1800 waterfall uses `AnnoLiquidShader` and re-exports with equal values. 63 add-on tests and the
full 1,339-test suite pass.

## 7. Full read of Blender-Anno-117 (2026-12-23, commit 5a5089b)

All 32 files (10,351 lines) were read and compared with this tree by class, method, operator and shader field.

- Nothing is missing here except one interface feature: `EnumLink`, a drop-down for a material's `VertexFormat`. This
  tree writes back the format the CFG had. Upstream offers four model formats, so a CFG with any other one is exported
  with the first entry.
- Texture source is the same: the `_0` DDS, converted to PNG by texconv.
- Upstream faults that this tree does not have: "Enable Material Blending" reads and writes `SHEEN_ENABLED`;
  "Sunreflect Spot Size" writes `cShadowNoiseSize`; the decal shader writes `VertexFormat` twice; colour properties are
  left out of the CFG export; `BuildBlocker` corners are rounded to 0.5; 117 animation-only RDMs cannot be read.
- Fault shared by both until 2026-12-23: normals bent by the mirror (`docs/shared/fixes/blender-and-export.md`).
