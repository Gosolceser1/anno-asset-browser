# Blender and export (Anno 1800 + Anno 117)

The io_annocfg add-on, Blender round trips, GLB export and static renders.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Round trips and batch checks](#round-trips-and-batch-checks)
- [GLB export and static renders](#glb-export-and-static-renders)
- [The add-on and Blender previews](#the-add-on-and-blender-previews)
- [Blender io_annocfg normal/gloss/metallic fix + viewer map caps/AO + gorilla stretch false positive (2026-12-19)](#blender-io_annocfg-normalglossmetallic-fix--viewer-map-capsao--gorilla-stretch-false-positive-2026-12-19)
- [The same joint rule in Blender exports (2026-12-20, sixteenth pass)](#the-same-joint-rule-in-blender-exports-2026-12-20-sixteenth-pass)
- [Open in Blender looked soft and flat (2026-12-23)](#open-in-blender-looked-soft-and-flat-2026-12-23)
- [Rocks and missing props of Anno 1800 in Blender (2026-12-24)](#rocks-and-missing-props-of-anno-1800-in-blender-2026-12-24)
- [Slow import of large assets (2026-12-24)](#slow-import-of-large-assets-2026-12-24)
- [What Blender's own source says we can lean on (2026-12-30)](#what-blenders-own-source-says-we-can-lean-on-read-on-githubcomblenderblender-branch-main-2026-12-30)
- [What the installed Blender 5.3.1 can do (F60, step 0, tried 2026-12-30)](#what-the-installed-blender-531-can-do-f60-step-0-tried-2026-12-30)
- [What the corners say of wind and ground is in the file (F60, step 1, 2026-12-30)](#what-the-corners-say-of-wind-and-ground-is-in-the-file-f60-step-1-2026-12-30)
- [The wind moves plants, fields and rippling cloth in Blender (F60, step 2, 2026-12-30)](#the-wind-moves-plants-fields-and-rippling-cloth-in-blender-f60-step-2-2026-12-30)
- [Windows by night, brighter gusts and small waves in Blender (F60, step 3, 2026-12-30)](#windows-by-night-brighter-gusts-and-small-waves-in-blender-f60-step-3-2026-12-30)
- [Depth by a map of heights in Blender (F60, step 3, 2026-12-30)](#depth-by-a-map-of-heights-in-blender-f60-step-3-2026-12-30)
- [Bumps stood upside down in Blender (2026-12-30)](#bumps-stood-upside-down-in-blender-2026-12-30)
- [Second pictures, rooms, and pictures that change or slide in Blender (F60, step 3, 2026-12-31)](#second-pictures-rooms-and-pictures-that-change-or-slide-in-blender-f60-step-3-2026-12-31)
- [The scene in Blender against the viewer (2026-12-31)](#the-scene-in-blender-against-the-viewer-2026-12-31)
- [Smoke, fire and sparks in Blender (F60, step 4, 2026-12-31)](#smoke-fire-and-sparks-in-blender-f60-step-4-2026-12-31)
- [Holes in the ground in Blender (F60, 2026-12-31)](#holes-in-the-ground-in-blender-f60-2026-12-31)
- [People walk in Blender (F60, 2026-12-31)](#people-walk-in-blender-f60-2026-12-31)
- [Laid streets and areas in Blender (F60, 2026-12-31)](#laid-streets-and-areas-in-blender-f60-2026-12-31)
- [Every movement as an action (F60, step 5, 2026-12-31)](#every-movement-as-an-action-f60-step-5-2026-12-31)
- [Sounds as speakers (F60, step 6, 2026-12-31)](#sounds-as-speakers-f60-step-6-2026-12-31)

## Open issues

- SOLVED 2026-12-30 ("Bumps stood upside down in Blender"), was OPEN 2026-12-24 (both games, bumps upside down in Blender, INFERRED): the green of the games' normal maps counts down the
  picture (measured on 26 random building maps by the rule that a height field has no curl: 14 of 14 in 1800, 10 of 12 clearly in 117, 2 undecided, 0 the
  other way). Blender and glTF expect it to count up. Neither `add_normal` (`shaders/shader_node_templates.py`) nor the normal
  map builder in `glb_materials.py` turns it, so light from above would shade bumps as dents. Read back from a saved `.blend`: green
  goes into the Normal Map node unturned. Not yet looked at in a Blender picture; a fix changes every exported material. The rocks' stone is not affected, it has its own turned direction.
- SOLVED 2026-12-31, was OPEN 2026-12-24: the round-trip check said OK when props were missing. What the add-on cannot bring in (a model, a prop, a sub-file) it
  now tells as an error, not as a warning; `open_model.py` keeps what it tells, and `blender_check.py` fails with "N parts are missing" and their names. Its other
  warnings are listed. For a finished GLB the check counts the meshes of the file against those of the scene. A part that the game itself does not ship counts too.
- SOLVED 2026-12-30 ("Depth by a map of heights in Blender"), was OPEN, from "Open in Blender looked soft and flat (2026-12-23)": parallax depth (`cParallaxScale`, 117 `functions_parallax.fxh`) is not drawn in Blender.
- SOLVED 2026-12-31: the glow strength x10 of the add-on was invented and is gone (`add_emission` in `shaders/shader_node_templates.py`: 0). It was for windows by
  night and shone by day, which no game does. The real strength stands in the program of each game, which an add-on cannot read: "Open in Blender" brings it
  (`blender_night.py`, "Windows by night, brighter gusts and small waves in Blender"); a .cfg imported by the add-on alone has dark windows. What follows is the old note.
- Was OPEN, from the same section: `cEmissiveColor` is not made linear in the add-on, because its glow strength (x10) is itself an invented preview value. LEAD (2026-12-23): 117's `globals.xml` has `GlowFactor` 10, but the engine also multiplies by `GlowBrightness` ^ 2.2 (see "Glow strength of both games" in rendering-and-materials.md); the add-on is unchanged.
- OPEN, from the same section: custom normals of a mesh modelled from scratch (no `anno_keep_normals` property) are bent when it is exported to RDM.
- OPEN, from "The same joint rule in Blender exports (2026-12-20, sixteenth pass)": a ready-made `<model>_a_<clip>.glb` beside the model is used as it is.

## Round trips and batch checks

- Hunt 2 (117 Blender batch, 8 random incl. 2 animated residents): 8/8 OK — logs/blender-check/20261207-201219-117/summary.md
- Hunt 2b (1800 Blender batch, 8 random incl. 2 animated units): 8/8 OK — logs/blender-check/20261207-201514-1800/summary.md
- Project compare added (Edited ⇄ Original switch keeping the camera, Changes window, log line "project compared with original"). Hunt 7 SOLVED: the ~70 "lost" triangles in the Egypt residence round trip are stacked duplicate faces in the source (wine props 116 = 2×58, tower 12 doubled faces); Blender merged them — no visible change. 7 materials only renamed by io_annocfg (pbr_..._hash → texture-set name) — now paired as "renamed".
- Decal "lost" in round trip: NOT lost. In Blender it is DECAL_ with AnnoDecalShader + 4 packed textures; the project GLB has it textured. io_annocfg names it "Unnamed Material" (CFG material has no Name), which also held the test cubes, so name+count pairing missed it. project_diff now pairs renames by geometry too. (Later fixed: see "height maps exported as normal maps".)
- Blender round trip, random CFGs (app's blender_round_trip_check, unedited, then field-by-field diff against the shipped file; 117 compared with the baked shared/ CFG the engine loads and the app stages):
  - BUG FIXED - 1800/117 IFO BuildBlocker corners were snapped to the 0.5 grid with round(): Python rounds halves to even, so +-0.25 became 0 and 1800 illness_residence_houses_04 (0.5 x 0.5 blocker) exported as a point. Shipped data has 389 corners off the 0.5 grid (1800 324, 117 65: 0.25, 0.75, 0.6523...), so snapping changed every such blocker. Unmoved corners now export their imported text; only moved corners snap (halves away from zero). Tests: tests/test_addon_ifo_plane.py.
  - 117: every section marker comes back (hippodrome_crowd 855/855, residence 634/634, grapes 61/61, flower05 111/111, statue 100/100). Earlier "<Files> flattened into <Models>" was a harness mistake (diff ran against the data/ source, the app stages the baked shared/ copy, which has the plants merged), as was a "lost decal keys" hit (base and dlc03 both ship grapes_field_module_01x01_v2.cfg).
  - Remaining, intended: MaterialLODInfos removed (io_annocfg export option "Delete MaterialLODInfos", on by default because the map goes stale once material slots are added or meshes joined); top-level sections (Decals, Sequences, Files) written in another order (engine reads them by tag); 4th-decimal Center.y rounding; -0.0 vs 0.0.
- Blender round trip, sample 2 (seed 9031, 8 CFGs per game, 15/16 opened; 1800 colony02_fb_19_stroll_city_01 has only <Sequences>, no models, correctly refused):
  - BUG FIXED - 117 section markers all lost in files whose markers are only the named kind (flower_bed_01 19 -> 0, cdlc02 flower03_02x02_v2 91 -> 0): source_suffixes() recorded only empty markers and returned "" otherwise, which export reads as "no markers" (1800). Now "{}" for any file with markers. Re-run: 19/19, 91/91, same order.
  - BUG FIXED - an identity ORIENTATION_TRANSFORM was added to Files/PropContainers whose <Transformer> holds only a VISIBILITY_TRANSFORM (117 priest, 2) or BONELINK_TRANSFORM (1800 cdlc09 residence_tier03_estate04, production_colony02_03_field_01): the "file had no transform" flag tested for <Transformer>, not the orientation Config. Re-run: no added Configs.
  - BUG FIXED - 117 lavender_field_diag_x0xx ships a BuildBlocker corner as <Position /> (read as 0,0); export wrote it out as 0.000000/0.000000. Unmoved left-out coordinates stay left out.
- Checked, not a bug - the two Blender processes in the tester's Task Manager are the interactive Blender windows opened from the app; each is removed with its temp add-on copy when its window closes. The app's own Python used ~105 MB.

## GLB export and static renders

**Switching away from a Blender still.** Main (Codex desktop, GPT-6.3
Astra, Extra High), with Shows and Checks (Codex desktop, Astra, Extra
High), 2027-01-02. A filename can refer to different models in the game
and in a mod. The window now matches the asset path and mounted source
before it accepts or displays a render. The source is held weakly. Closing
the asset drops the request and preview. The saved PNG stays on disk.

The Hospital tour in Anno 1800 rendered a PNG, opened the sidebar and
selected Thumbnails, returned to the render, closed the asset and pressed
Back. The earlier build completed every command but highlighted the render
over the gallery and offered it again after Close. Check the selected tabs
as well as command success. In the first correction, the render cleared
after Close but the two groups still allowed simultaneous highlights.

In `87ecefaf`, the view controls form a single group. Main ran 30 steps
each on Hospital in Anno 1800 and Theatre in Anno 117 with the unpacked
quick build. Each saved a 2560 × 1440 PNG. All seven checks per game
showed exactly one selected view. Both tours followed the same sequence
of Blender render → Images → Blender render → 3D → Blender render → 3D → 3D.
The tours used the older
Live 3D and Still picture commands, Escape and Close followed by Back.
After Back the render button was gone and the PNG still existed.
Same-path mod replacements and late replies were unit tested only.

- BUG FIXED - project GLBs exported height maps as normal maps (was noted as "decal only"; it was every material with cHeightMap). io_annocfg wires cHeightMap into a Bump node whose Normal input carries the real normal map; Blender's glTF exporter takes the first image upstream of the BSDF Normal, i.e. the grey height map. Measured on saved projects: 117 residence_tier03_estate01 had 13 of 46 materials (all prlx walls/vases/lamps/cloth + the decal) with a grey (R=G=B) normalTexture; lavender fields, 117 resident cloth/hats, wall_preview_02 likewise. blender_project.write_project now unhooks Bump Height links only while the exporter runs and restores them (log: "height maps kept out of the GLB normal slot"). Re-exported in Blender 5.3: 0 grey normal maps, all 46 materials still have a normal map, the .blend graph is unchanged (links restored). Projects saved before this fix show the old normals until they are saved again. Tests: tests/test_blender_project_export.py.
- BUG FIXED - project GLB export: see "height maps exported as normal maps" above.
- BUG FIXED - exported / Blender-rendered GLBs drew Anno PBR surfaces as mirrors (Forest wood 117: every wood pile, plank and the sawhorse rendered white/grey in Blender). Anno's metal map is greyscale (metallic = luma, AO = alpha; gloss is in the normal-map alpha) and was bound unchanged into glTF's metallicRoughnessTexture, so glTF tools read its dark green channel as roughness 0. The GLB now carries a standard ORM texture (R = metal-map AO, G = roughness from the normal alpha or the CFG glossiness, B = metal luma), used also as occlusionTexture; the original Anno map stays as extras.annoRda.annoMetalTexture (rebased by the package merge) and the app's viewer keeps reading it, so the in-app look is unchanged. Without Pillow or with an undecodable map the glTF slot is left empty instead of mirror-like. Verified: Forest wood rendered in Blender before (white piles) / after (textured log stacks, blue tarp); viewer surface settings unchanged. Investigation of the same package: 3/3 parts placed (yard mesh, terrain decal, strawberry tree), 0 missing, UVs in range; the pile's cyan patch is the atlas's blue tarp. Tests: tests/test_gltf_metal_roughness.py (5).
- BUG FIXED - Static mode failed for every uncached complete package: _load_cfg_package_model passed an undefined png_bytes to the render cache ('name png_bytes is not defined'). Test: tests/test_package_static_render.py (fails on the old code with the tester's message). The static render cache stamp now also covers blender_preview_utils.py and CONVERSION_MODULES, so material fixes re-render.

## The add-on and Blender previews

- tools/blender-addons/io_annocfg (Blender add-on used by the Blender round trip) - audit + fixes, verified in headless Blender 5.3:
  - Export: animation clips were written in Blender object-name order, so TrackElement AnimationIDs pointed at other clips (1800 animal_handler: buy/donate/revolt -> laydown/look_at/stand_with_paper). Children now keep import order.
  - IFO MeshHeightmap lost on round trip (1800 <i>value</i> read as nothing -> all 0; 117 empty <i/> cells compacted, heights shifted, Transform entries dropped). Kept in place now.
  - Materials: export rebuilt each material from the shader links only, dropping every other field (skinned VertexFormat _I4b -> static format, default texture paths, cTexScrollSpeed, WIND_RIPPLES_ENABLED, MULTI_DYE_ENABLED, cFlipBackFaceNormal...); unknown ShaderIDs (117 21/22) became 8. The source <Config> is kept and only edited fields are rewritten; unknown shaders are written back verbatim. Wrong field names fixed (Material Blending -> MATERIAL_BLEND_ENABLED not SHEEN_ENABLED, cSunReflectSpotSize, cFlipBackfaceNormal for 1800 props, duplicate grass socket); cGritEffectSlopeThreshold float, cAlignOnWater int (0/1/2).
  - Names: empty Names became file stems and Blender ".001" suffixes leaked into the file; original Names are kept.
  - Crashes in Blender 5.3: every "Add Anno object" operator (__init__ signature), nested ModelID import (NameError), MAIN without children (KeyError), texture export when a socket is fed by a non-image node, feedback panel (NAME_BY_SEQUENCE_ID missing), Import All Props (old preview API). Island import without the A.N.T. Landscape extension now reports an error instead of crashing.
  - Also: GUIDNames aliases ignored; single-key glTF tracks invalid (2 times / 1 value); Transform defaults shared between instances; non-mirror rotation axis order; rda-folder check never fired; cloth dye-mask alpha overwrote gloss.
  - 117 section markers: every shipped 117 cfg writes <Common [ModelCommon]>... (547,337 markers, 0 plain); export wrote plain <Common>, a form the game never ships. New section_markers.py writes them back (named markers carry their own suffix; empty ones from the source file, else a table built from all shipped 117 cfgs, ShaderID settling Cloth/CutOut/VolumeCutout). 1800 has no markers.
  - Checked against game data, no change needed: 117 integer fields exported as "2.0" (shipped data uses decimals too, e.g. 885 cTexTiling.x), default Transformer on 117 models (14,482 shipped with, 13,609 without; now not added unless moved anyway). 1800 idle05/walk07 ids alias idle04/walk06: ids 1004/2006 never occur in shipped data, so not guessed.
  - Unedited round trip (app's blender_round_trip_check): 1800 animal_handler_01_front + man_on_stilts, 117 lavender_field_02x02_v6 + residence_tier03_estate01: cfg/ifo identical field by field except two 7th-decimal float roundings.
- BUG FIXED - the Blender add-on's copies of glb_animation.py / rdm_animation.py had drifted from app/: the add-on lacked the duplicate/backwards-keyframe clean-up, so animated imports could hand Blender invalid glTF (non-increasing times). Copies synced (glb_io, glb_animation, rdm_animation, rdm_multimesh); tests/test_vendored_sync.py fails if they drift again. Add-on imports and round-trips in Blender 5.3.
- BUG FIXED - Blender staging silently dropped unreadable sub-CFGs, unreadable .prp files, FileDBReader failures (exception or non-zero exit) and unreadable files at write time: none appeared in _staging_missing.txt, so Blender opened incomplete packages without explanation. Each is now listed in the report with its reason and logged; binary .prp without FileDBReader is reported too. Tests: test_blender_staging (2 new).
- BUG FIXED - Blender (manual GLB import, the Open-in-Blender GLB fallback and Static renders) drew Anno buildings greyish-white with mirror-like roofs: (1) the GLB normalTexture was the raw Anno map (normal XY in RG, glow in B, gloss in A), so B=0 tilted every normal into the surface and the grey world reflected at grazing angle; (2) decode_image premultiplied RGBA when resizing, wiping RGB wherever alpha is 0 (66% of a gloss-in-alpha normal map; a plant normal map came out all zero); (3) materials with no metal map kept rdm4's metallicFactor 1. The GLB now carries a standard normal map (Z rebuilt) with the Anno map kept as extras.annoRda.annoNormalTexture (read by the viewer, remapped by the package merge), RGB and alpha are resized separately, and metallicFactor is 0 without a metal map. Blender preview lighting: AgX view transform, exposure 0, default Light hidden from the viewport (117 pale stone clipped 10.8% -> 1.5%). The io_annocfg path was already correct. Verified in Blender on 1800 agriculture_01/02, residence_tier01_01 and 117 residence_tier03_estate01; viewer screenshot unchanged. Tests: tests/test_gltf_normals.py (8).
- BUG FIXED - Blender previews (Open in Blender, Static) drew water, decals and flipbooks opaque: blender_preview_utils._alpha_settings did float(alphaCutoff) and BLEND materials store None, so the TypeError fell through to OPAQUE; then the alpha socket was forced to 1.0 (the 0.45 water alpha was only restored for a material named 'anno_water', but the GLB calls it 'anno_liquid'). The importer's constant alpha is now kept (BLEND keeps it, MASK clips it), and the package decal material carries extras.annoRda.alphaMode. Verified on 1800 s02_fountain_elephant: Static render shows translucent water. Test: tests/test_blender_alpha_contract.py.
- BUG FIXED - io_annocfg imported every CFG light as Blender's default 1000 W point light with a 1 m radius, burning a white hot spot next to each lamp post. Lights are now sized from the CFG: energy = 25 W x Range^2 x Diffuse.a (street lamp: ~30 W), 5 cm bulb, EEVEE cutoff at Range. Energy is not exported, so CFG round trips are unchanged (verified: export keeps Range/Diffuse). Test: tests/test_addon_light_falloff.py.
- FIXED (white patches on animated people/parts in Blender) - Blender 3D import of the hippodrome crowd: 42 of 91 materials were untextured. Each MODEL's animation clip imports a posed copy of the skinned mesh (one per model, by design so the clip plays), but the copy kept the glTF importer's Material_N placeholders, so a white figure showed through the textured one wherever the pose moved cloth. Model.share_materials_with_animations now gives those slots the model's material N (share_model_materials; logged 'animation mesh slot(s) now use the model's materials'). Crowd: untextured 42 -> 0, materials 91 -> 49, round trip OK. Same bug in 1800: deer, aluminum_smelter crane/press now textured, round trips OK. Test: tests/test_addon_animation_materials.py.
- FIXED (add-on log lines lost) - io_annocfg logs with Python logging but Blender configures none, so only warnings reached Blender's console and info lines (multi-dye colours, texture conversion) went nowhere; the interactive Blender 3D run's console is not captured at all. open_model.py now forwards the add-on loggers (AnnoObjects, AnnoShaderBase, AnnoTextureConversion, AnnocfgMaterial, ShaderComponents) at INFO to the app's debug.log (tag blender-addon, with the trace id) and prints them as ADDON_<LEVEL> lines.
- ADDED (Blender/static renders): configure_anno_splat and configure_anno_alpha_fade in blender_preview_utils, called from render_model.py and open_model.py after multi-dye. Engine details carried over from the source: 0.3 grey albedo when the splat weights sum to <= 0.0001; textures loaded with alpha_mode CHANNEL_PACKED (RGBA holds independent data). 117 ShaderID 19 verified: its CFG groups match model_street.fx exactly (FORCE_ALPHA_BLEND), label corrected; ID 1 = decal_pbr.fx (AdjustDecalToGrid, Glow, GlossFactor) and ID 6 = model_decal.fx (TextureAtlas, AlphaTexture) confirmed the same way.
- FIXED (scan §8): Blender viewport anisotropic filtering set to 16x on open (textures were already full-size `_0`, mesh lod0).
- FIXED (scan §8): the add-on reads and writes .fc in Python (`fc_codec.py`), byte-exact on all 3,309 shipped files; AnnoFCConverter is no longer used.
- FIXED (scan §8): Blender add-on draws ShaderID 6/1 decals alpha-blended instead of dithered.
- INVESTIGATED (Blender add-on, 2026-12-12, user: "how addons for 1800 and anno 117 are different and how did we made it unified"): docs/shared/engine/blender-addon-unified.md compares the two upstream forks (anno-mods/Blender-Anno-1800 v4.0.1 and Blender-Anno-117 v4.0.0; identical 32-file packages differing only in the a8_* vs default/decal shader files) and measures the merged tree here: 48 files, all upstream files except a8_decal_shader.py, plus 15 project modules (fc_codec, glb_io/glb_animation, rdm_animation/rdm_multimesh, orientation_stack, section_markers, tool paths ...). Provenance by similarity: __init__.py = 1800 (0.999), operator/cfg_operators.py = 117 (0.912, ids renamed a8 -> anno_117, full 1800 shader set registered), operator/fc_operators.py = 1800 (0.882, 1800 ids kept, generic object operator now dead), feedback_ui.py shared, feedback_enums.py 117-based. One delivered add-on serves both games with no game switch: 117-specific handling is data-detected (short closers, [Suffix] markers, name-last IFO, MULTI_DYE/A8, rdm4 animation fallback, multi-meta RDMs) and is a no-op for 1800. Leftovers: bl_info/menus/docstrings still 1800/117-specific, 1800 object menu unregistered, SimpleAnnoFeedbackEncoding not gated for 117.
- FIXED (Blender add-on audit, 2026-12-12, user: "analize our addon and fix all bugs and gaps"): 63 add-on tests and a headless Blender 5.3 smoke pass on real extracted assets (117 pony/decal/feedback group/ShaderID 22/corrupt cfg; 1800 waterfall/park decal/feedback group). Fixes: (1) game detection for the add-on (section markers -> data/base/shared path -> app env/scene or Game preference) so 117 materials import with the A8 shaders (A8_DefaultShader, restored A8_DecalShader) and 1800 with the classic set; unknown 117 ShaderIDs still round-trip verbatim (ShaderID 22 verified). (2) Full Anno shader menu (both games' defaults/decals, cloth, cutout, glass, destruction, liquid, mockup, prop shaders) with Blender 5.3-compliant _MT_ menu ids; new shaders/a8_decal_shader.py. (3) S.A.F.E. is gated for 117 on import/export (warns and uses the real .fc); feedback-unit load no longer crashes on an unknown GUID or broken CFG; a CFG without a .fc exports with INFO instead of an ERROR RuntimeError. (4) Parse failures in CFG/IFO/island XML report the file and continue (four shipped 117 CFGs are truncated); feedback CFG parsing uses the readable-XML path. (5) Float export now prints the shortest decimal that round-trips to the same float32 (new anno_floats.py): a 117 pony CFG+IFO re-exports with 0 changed fields (was up to 1e-6 drift per value), 1800 values numerically identical. (6) bl_info is "Annocfg ImportExport (Anno 1800 / 117)" 4.0.1, Blender 4.2+, no stale xormenter URLs. Headless results: 117 pony 31 objects/6 meshes/3 materials/1 action/armature, 20/20 section markers, 0 changed CFG+IFO fields; 117 and 1800 decals pick A8_DecalShader/AnnoDecalShader; 117 feedback .fc semantic-equal; corrupt CFG clean error; 1800 waterfall AnnoLiquidShader. Full suite 1,339 tests OK. Details: docs/shared/engine/blender-addon-unified.md section 6.

## Blender io_annocfg normal/gloss/metallic fix + viewer map caps/AO + gorilla stretch false positive (2026-12-19)

- FIXED (Blender io_annocfg materials rendered flat/soft - packed normal map mis-decoded and Normal Map strength 0.5): `tools/blender-addons/io_annocfg/shaders/shader_node_templates.py` `ShaderTemplate.add_normal` computed `B = sqrt(1 - R^2 - G^2)` on the biased 0..1 RG and fed it straight into Blender's `ShaderNodeNormalMap` (which decodes `2 * color - 1`) at Strength 0.5. Engine `model_common.fxh:433-436` (both games): `normalTS.xy = 2.0 * normalSample.xy - 1.0; normalTS.z = sqrt(1.0 - saturate(dot(normalTS.xy, normalTS.xy)))`, used at full strength. The template now unbias X/Y (`*2 - 1`), squares, saturates, rebuilds Z, encodes `B = 0.5 * Z + 0.5` via SeparateColor/CombineColor, and sets Normal Map Strength 1.0. Blender 5.3 background probe import of staged fuel_station.cfg: NormalUnbiasX/Y = MULTIPLY_ADD (2.0, -1.0), NormalEncodeZ = MULTIPLY_ADD (0.5, 0.5), NormalMap Strength 1.0; `export_scene.gltf` keeps normalTexture at default scale 1.0 (was `scale: 0.5`). Existing saved .blend projects embed the old node group; re-open the asset in Blender 3D to rebuild it.
- FIXED (Blender gloss factor and metallic channel): `add_gloss` now multiplies the glossiness alpha by the group's `Gloss Factor` (cGlossinessFactor) when the shader template has that input before computing `roughness = 1 - gloss` (`model_common.fxh:532`; templates without the input, e.g. PlantPropShader, keep gloss-only). `add_metallic` reads the red channel (`functions_pbr.fxh InitPbr`: `metallic = metallicSample.r`), not RGB luma. **[Job 187, confirmed 2026-12-29 for both: 1800 `functions_pbr.fxh:96`; 117 `:208`; 117 gloss line equivalent is `model_common.fxh:933`; see "Job 187".]**
- FIXED (viewer embedded-map downscale caps): `mesh_viewer.GlbModel._load_embedded_textures` silently resized dye/glow (1024), splat map (2048), water flow/foam/noise (1024), plant-wind noise/gust (512) and prop tint (256) for speed; the engine samples the full shipped maps and has no such caps. Caps removed (full source size; `decode_image` itself is only bounded by the 8K texture limit elsewhere). Test: `tests/test_texture_detail.py` EmbeddedTextureCapTests (2050x2050 source stays 2050 for all roles).
- FIXED (viewer separate AO weakened to 70%): shader used `mix(1.0, texture(u_ao_map, v_uv).r, 0.7)`; engine `functions_pbr.fxh InitPbr` (`SEPARATE_AO_TEXTURE`) does `aoFactor *= separateAOSample.r`. Now full multiply. Test in `tests/test_gl_viewer_post.py`.
- FIXED (standard glTF ORM factors were stale guesses): `glb_materials.METAL_AO_STRENGTH` 0.55 -> 1.0 (InitPbr full AO) and `MIN_ROUGHNESS` 0.10 -> 0.01 (D_GGX floor 0.01) for the ORM texture and occlusion strength written into GLBs for Blender's glTF fallback and external tools. Tests in `tests/test_gltf_metal_roughness.py`.
- FIXED (three_headed_gorilla false `ANIM_STRETCH x138` warning): `debug_tools.animation_stretch` compared posed edges (which carry the CFG `ORIENTATION_TRANSFORM Scale 3.0` in `sample_bind_frame`) against raw local `model.triangles` rest lengths. Rest edges are now measured in the same bind-frame space (`sample_pose(None, 0.0)`), and the gorilla reports `max_stretch=1.0`, `max_shrink=1.0`, `bad_pct=0.0`. Test: `tests/test_animation_stretch.py` `test_placement_scale_is_not_reported_as_animation_stretch`.
- Tests: `tests/test_addon_normal_map.py` (6: fake-Blender node graph evaluates the engine normal formula, full strength, gloss factor, metallic red), `tests/test_texture_detail.py` (+1), `tests/test_gl_viewer_post.py` (+1), `tests/test_gltf_metal_roughness.py` (+1), `tests/test_animation_stretch.py` (+1). Full suite: 1500 tests OK under `python -W error`.

## The same joint rule in Blender exports (2026-12-20, sixteenth pass)

- FIXED: rdm4 (`-sam`) and the Python merge both left joints the clip does not name at rest, which glTF multiplies into every joint below. `glb_animation.pose_unnamed_joints` now runs on the output of either: live = constant identity track; baked = the joint and its children leave their parent (no key is resampled). A clip that names no joint loses its animation; rdm4 wrote it without channels and Blender refused the file (african_cattle).
- Path choice: the add-on's `clip_pose.py` reads each CFG's `RenderPropertyFlags` (nested files keep their own) with the bit the app reads from the exe and passes as `ANNO_RDA_LIVE_POSE_MASK`. Without it (add-on on its own) the default baked path is used and logged.
- ALSO: a joint name repeated in separate skeletons now drives each of them in the Python merge (only the first before).
- CHECKED against `SkinRig` (first key, weighted joints), the 2,100 shipped 1800 pairs with an undriven joint: rdm4 route 2,096 converted, 728 differed before, 0 after; Python merge 2,094 converted, 722 before, 0 after. rdm4 failed on 4 pairs; the merge refuses the 6 that name no joint. Four exports imported in headless Blender 5.3 match the viewer's bounds at two times. 117 was not swept.
- Multi-mesh models lose no mesh: rdm4 `-sam` fails on every animated skinned one (18 pairs in 1800, 94 in 117), so the Python merge converts them, and it splits and rejoins all meshes.

## Open in Blender looked soft and flat (2026-12-23)

Tester's `craft_chassis` (117): blurry moss edges, flat roof. Rules below are PROVEN per game; both games are read from their own files.

- Not the cause: texture quality. All 54 images packed in the tester's `.blend` equal the shipped `_0.dds` top level in full size (BC7 difference 0, BC4 at most 1 of 255). The games ship block-compressed files only; roof and moss are 1024x1024. The public add-on Blender-Anno-117 (commit 5a5089b) uses the same `_0` files and an older normal-map formula; nothing in it was better.
- DONE (2026-12-23, alpha cut read from the game): transparent parts were blended. The engine drops pixels with diffuse alpha below `MATERIAL_ALPHA_REF` (`AlphaTest`, `model_common.fxh`) in every effect that defines `USE_ALPHA_REF`. `app/blender_shader_rules.py` hands {ShaderID: limit} to the add-on (`shaders/game_rules.py`).
- DONE (2026-12-23, occlusion on the base colour): the metal map's alpha is ambient occlusion and multiplies direct and ambient diffuse light (117 `functions_pbr.fxh:210`, `functions_pbr_lighting.fxh:291`; 1800 `:99`, `:328`, `:54`). CLOSE: Principled has no occlusion input, so the base colour carries it for the non-metal part.
- DONE (2026-12-23, 117 only, `AddSheenToAlbedo`): sheen (`SHEEN_ENABLED`, `model_common.fxh:1203`) was imported but never used.
- DONE (2026-12-23, colours made linear): a material value of type `color` is raised to 2.2 before the shader gets it: 117 `0x14238edb0` case 8 (constant at `0x14631f300`; loader `0x142618250` reads `.r/.g/.b` unchanged), 1800 `0x141eca7e0` case 8. 117 declares the type in `.fxm`, 1800 inside the `.fx`. The add-on applies it to `cDiffuseColor` and `cSheenColor` inside the node group, so the CFG value in the material and in the export stays as shipped. The exponent is read from `functions.fxh` (`GammaToLinear`).
- DONE (2026-12-23, bump strength 0): the add-on also bent normals by the height map; the engine uses that map for parallax only. The node stays, the export needs its link.
- DONE (2026-12-23, `app/blender_viewport.py`): reopened projects kept Blender's 2x texture filter; only new models got 16x.
- The viewer and its GLBs follow the same colour rule since 2026-12-23: [rendering and materials](rendering-and-materials.md#material-colours-in-the-viewer-2026-12-23).
- DONE (2026-12-23, `io_annocfg/mesh_normals.py`): shading normals were bent by the X mirror at import. `mirror_mesh` flips the faces, but Blender stores custom normals relative to each face corner, so they turned the wrong way. Measured against the shipped RDM: 117 `craft_chassis_lod0` 16,684 of 50,163 corners more than 5 degrees off, 1800 `residence_colony01_tier01_01_lod0` 7 of 1,536. Now 6 and 5, all at zero-area triangles of the shipped mesh. Both upstream add-ons have the same fault. The export mirrored a second time and cancelled it, so exported RDMs were right; a mesh is therefore corrected only when it carries the `anno_keep_normals` property set at import, and meshes in older `.blend` files export as before. A mesh modelled from scratch has no mark: its custom normals are still bent on export, as before.
- glTF cannot hold the cut, the sheen or the occlusion, so `app/blender_project.py` unhooks them (`PREVIEW_ONLY_INPUTS`) while it writes a project GLB.
- Checked: `craft_chassis` (117) and `residence_colony01_tier01_01` (1800) through the app's round trip; the 27 materials of the 117 project GLB are the same as before. Not compared with a game screenshot. A `.blend` saved earlier keeps its old materials: open the model from the app again.
- Tests: `tests/test_blender_shader_rules.py`, `tests/test_addon_normal_map.py`, `tests/test_blender_project_export.py`, `tests/test_open_model_viewport.py`.

## Rocks and missing props of Anno 1800 in Blender (2026-12-24)

- FIXED, the bigger fault: every prop of Anno 1800 (trees, barrels, lamps, crates, rocks) arrived in Blender as an empty.
  All 3,405 shipped `.prp` are plain text (`<Prop>...</>`), but the add-on always asked for the outside tool FileDBReader,
  and without it gave up on each prop. Text is now read directly (`filedb_conversion.is_text_prp`); a packed `.prp` still
  needs the tool. MEASURED: `cultural_02_module_02_green_impala` 4,064 -> 20,740 faces, `cultural_01_module_01_peacock`
  1,125 -> 5,207. Anno 117 ships no `.prp`.
- FIXED: a material that leaves `cDiffuseColor` out was tinted black (26 grass and 153 rock props, a few CFG materials).
  It now has white, the default the effects of these materials declare (`color(1.0)`).
- FIXED: a prop material without a name is called after its prop file.
- ADDED, the stone, ice and snow of `prop_terrain.fx` (rules: [rendering and materials](rendering-and-materials.md#stone-ice-and-snow-on-rocks-anno-1800-2026-12-24)):
  - `app/hlsl_nodes.py` works through the shipped shader text and writes down each calculation; `app/terrain_stone_nodes.py`
    does so for the three settings (125, 99 and 210 steps); `node_program.py` builds them as Blender nodes. No number is
    typed. A part that is not found is logged (`NF-TERRAIN-STONE-NODES`) and the rock keeps its own texture.
  - A CFG import gets them through `shaders/rock_stone.py`, a GLB through `app/blender_rock_stone.py`. Handed over in
    `ANNO_RDA_ROCK_SHADERS`, for Anno 1800 only.
  - Textures and numbers a rock leaves out come from the effect's own defaults and are staged with it.
  - PROVEN by measurement: the engine's bitangent runs down the picture, against Blender's (12 rock files).
- MEASURED against the shipped shader on the graphics card at the same points (`rock_moderate_10` 32,622, icy rock 27,668):
  normals and gloss differ by about 0.001 (largest 0.007), colour by at most 0.0011.
- CLOSE, not exact: Blender cannot ask for one mip level, so the picture the shader reads at level 7 is made by halving.
  Over 27 rock textures it differs from the shipped level 7 by 0.64 of 255 on average (largest 5.9).
- LEFT OUT: light passing through ice and snow (needs the game's shadow map and light); grit, ground tint and leaning to the
  ground (need the island); the colour variation of single props. Two props of type `Arctic` (`husky_sled_snow_01`,
  `ice_quest_object_01`) use the plain prop material. The add-on used without the app, and `.blend` files saved earlier,
  keep the plain rocks: open the model from the app again.
- CHECKED: round trips of 10 objects of Anno 1800 and 2 of Anno 117; `audit_games_apart` 0 of 80 changed in each game.
  Not compared with a game screenshot.
- TESTS: `test_terrain_stone_nodes`, `test_addon_filedb_conversion`, `test_addon_decal_blend`, `test_vendored_sync`.

## Slow import of large assets (2026-12-24)

Both games, one add-on. Anno 117's `coliseum_large_02` (7,250 entries, about 700 models placed) did not open within the round-trip
check's 15 minutes, before and after the rocks of the same day. Now 139 s with a profiler running: about 80 s until the
`.blend` is saved, 52 s for the preview GLB.

- CAUSE 1, the main one: every Blender operator recalculates the whole scene, so each lamp, holder and animated person took
  longer the larger the scene was. Finished objects now wait outside the scene and are placed at the end, in the same
  order (`scene_waiting.py`); empties are made without an operator.
- CAUSE 2: the same model was converted and loaded for every place it stands (29 different ones in the first 340). It is
  loaded once and copied (`model_copies.py`), only while one import runs. Models with bones or several objects are not copied.
- CAUSE 3: textures were converted one after another, and packed again for every material that uses them. A material's
  textures are now converted side by side, and a packed one is found again (`texture_conversion.convert_ahead`,
  `FlaglessTextureLink.packed_image`).
- CAUSE 4: Blender's glTF exporter put the same picture together for each material when the project's preview is written, on
  every save. `app/blender_glb_images.py` makes each once; if Blender's exporter is built differently one day, it logs that and
  works as before.
- MEASURED, whole opening with the profiler, old and new at the same time: `resident_tier04_plus_f_01` 27.4 -> 14.1 s;
  `service_colony02_01` (1800) 30.1 -> 14.5 s.
- CHECKED: every object, mesh, normal, material, node, link and image of the saved scene is identical in the old and the new version
  (`resident_tier04_plus_f_01`, `craft_chassis`, `service_colony02_01`); the preview GLB is byte-identical
  (`service_colony02_01`; the Coliseum with and without cause 4's change). The Coliseum's scene could NOT be compared
  with the old version, which never finished. Round trips OK: 3 objects per game,
  and the Coliseum (7,292 objects, 463,540 faces, 277 of 277 images; 211 s with staging, reopening and export).
- TESTS: `test_blender_import_speed`.

## What Blender's own source says we can lean on (read on github.com/blender/blender, branch main, 2026-12-30)

For job F60 (everything of an object in Blender). Read by a helper of main in Blender's source, file by file; **a lead until step 0
of F60 has tried each point in the installed Blender 5.3** (main's branch is newer than an installed version). GitHub holds mirrors;
Blender is developed at projects.blender.org.

- **Our own vertex data arrives by itself.** The glTF importer (`scripts/addons_core/io_scene_gltf2/blender/imp/mesh.py`,
  `do_primitives`) takes every primitive attribute whose name begins with `_` (or `KHR_`) and makes a mesh attribute of that name on
  the domain `POINT` (`mesh.attributes.new(name, type, 'POINT')`), with no option to switch on. So `_WIND` and the like need nothing
  from our add-on but to be written into the GLB. `COLOR_n` becomes a `BYTE_COLOR` colour attribute (`Color`, `Color.001`): bytes, so
  not the place for exact numbers.
- **Appearing and disappearing in a GLB (2026-12-31).** glTF has official extensions for it
  ([KHR_node_visibility](https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_node_visibility), moved by KHR_animation_pointer, in steps). The importer of the
  installed Blender 5.3 does not read it: in its folder `blender/imp` nothing names that extension, and the exporter only has a remark on it ("in the future"); KHR_animation_pointer itself it reads. So our add-on goes on setting it itself.
- **Extras arrive as custom properties.** `blender/com/extras.py`, `set_extras`: each key of a glTF `extras` dict is written as a
  custom property on the mesh, the object and the bones (`blender/imp/node.py`, `create_object`). Option `import_scene_extras`
  (default on; read from a summary, not the raw line). What the export puts there for particles and materials can be read back
  from `obj["..."]`.
- **The importer can be extended without changing it.** `io/imp/user_extensions.py`, `import_user_extensions(hook_name, gltf, ...)`
  calls a method of that name on each registered extension. Hooks seen: `gather_import_mesh_before_hook`,
  `gather_import_mesh_after_hook`, `gather_import_mesh_options`, `gather_import_decode_primitive`,
  `gather_import_node_before_hook`, `gather_import_node_after_hook`, `gather_import_light_after_hook`,
  `gather_import_camera_after_hook`, and two for point clouds. Our add-on can build wind and particles in the `after` hooks.
- **Geometry Nodes has every node the plan needs** (`source/blender/nodes/geometry/nodes/`, each file opened): Simulation Input and
  Output (`node_geo_simulation.cc`), Named Attribute, Store Named Attribute, Set Position, Scene Time, Points, Mesh to Points,
  Instance on Points, Delete Geometry, Set Material, Image Texture, and Camera Info (`node_geo_camera_info.cc`: Projection Matrix,
  Focal Length, Sensor, Shift, clip distances, Is Orthographic). Wind is Named Attribute + Scene Time + Set Position; a particle
  effect is a simulation zone that makes, moves and deletes points, with a quad instanced on each. Camera Info gives no view
  direction by itself: quads that face the camera need the camera object's transform as well (to try in step 0).
- **Attribute types** (`source/blender/makesrna/intern/rna_attribute.cc`): FLOAT, INT, BOOLEAN, FLOAT_VECTOR, FLOAT_COLOR,
  QUATERNION, FLOAT4X4, STRING, INT8, INT16_2D, INT32_2D, FLOAT2, FLOAT4, BYTE_COLOR; on a mesh the domains POINT, EDGE, FACE, CORNER.
- **The old particle system is still in the source** (`blenkernel/intern/particle_system.cc`, `particle.cc`), not marked as removed
  in the parts read. We do not build on it: it cannot take a formula of ours for colour and size over life; nodes can.
- **Speakers exist** (`makesrna/intern/rna_speaker.cc`): `sound`, `volume`, `pitch`, `distance_max`, `distance_reference`,
  `attenuation`, cone angles, `muted`.
- **Displacement in a material** (`rna_material.cc`): `BUMP`, `DISPLACEMENT`, `BOTH`. Whether the viewport's renderer moves the
  mesh by it was NOT found in the source read; wind goes through Geometry Nodes, which does not depend on it.
- NOT read: the importer's handling of extras on materials; `conversion.py` (which glTF component type becomes which attribute
  type); the 11 repositories of the organisation that the page did not list.

## What the installed Blender 5.3.1 can do (F60, step 0, tried 2026-12-30)

Each point was tried by a script in Blender without a window and without the user's settings (`--background --factory-startup`), on small
objects made for it, and the result compared in numbers with the formula. Not tried in Blender's window, and on no object of a game yet.

| What F60 needs | Answer | Measured |
|---|---|---|
| Our own data at the corners (`_WIND` and the like in the GLB) | works | arrives by itself on `POINT`: 1 to 4 floats become FLOAT, FLOAT2, FLOAT_VECTOR, FLOAT_COLOR; largest difference 2.4e-8 |
| The same as bytes | works with a limit | not normalized they are lost (10, 20 and 30 are all read as 1.0); normalized 10 of 255 is read as 0.03955. So: write floats |
| Our own words and numbers (`extras`) | works | custom properties on the object, the mesh, the material and the scene |
| Wind: corners moved by their data and the time (Named Attribute, Scene Time, Set Position) | works | largest difference to the formula 5.1e-8 |
| Particles in a simulation zone | works with a limit | played from the start the points come, move and go (3, 15, 30, 39, 39, 39); after a jump to a frame there are 6 in place of 39 |
| Particles worked out from their number and the time, without a simulation | works | largest difference 7.9e-8, the same at any frame at once |
| Pictures that face the camera | works with a limit | they face the scene's camera (1.7e-7); they do not turn with the free view of the window |
| A value of a material that changes with the frame (driver) | works | also while Blender does not run scripts of a file by itself |
| Sounds as speakers | does not, without a window | a mixdown is silent at 1 m and at 20 m; the same sound in the sequencer is heard. In the window: NOT tried |
| A picture cut into frames, a different one for each particle | works | the right one of four colours at both particles in both frames |
| Particles that add their light, and that cover by half | works | 0.5 light over 0.2: 0.70 added, 0.35 half covered |
| Displacement moves the mesh in EEVEE | works | half a metre up is 45 rows of the picture, as worked out; with "bump" alone it stays |

What follows for the next steps:

- **Particles are worked out from number and time, not simulated.** Whoever goes to a frame in Blender, or renders one picture out of the
  middle, sees the right number then; a simulation zone shows that only after it was played from the start.
- The corners' data is written as floats.
- Speakers can be made and placed; whether one hears them in the window is said when somebody has heard it.

## What the corners say of wind and ground is in the file (F60, step 1, 2026-12-30)

- **DONE, both games:** each mesh that has colours at its corners carries them in the GLB as `_ANNO_COLOR`, four floats from 0 to 1 in the
  order of the game's file (red, green, blue, alpha as `rdm.rs` reads them). Blender makes a mesh attribute of that name by itself. What
  each number means is different for each game and shader; since step 2 the wind uses it.
  Code: `rust/export/src/shapes.rs` (`SAID`). `_ANNO_PIVOT` (three floats) stands beside it only where a mesh of flying pieces has larger
  numbers there than a colour holds; none of the eleven objects below has one, so it is tried by a small test only.
- The line "N meshes with what the corners say of wind and ground" is gone from "Not in the file". The lines for materials that the wind
  moves stay until step 2.
- **Measured:** eleven shipped objects (5 of Anno 1800, 6 of Anno 117) have in the file the same colours as in the game's meshes (0 to 513
  different ones; test `what_is_written_is_what_the_game_has`). Four of them opened in Blender 5.3.1: 756, 300 and 5,706 corners of triangles
  with a largest difference of 0; the theatre of Anno 117 has 432 fewer there, because the game's mesh has 144 triangles twice and
  Blender keeps one of each. The script of "Open in Blender" keeps the data: 9 of 23 meshes of the clipper, as in the file.
- A file grows by 16 bytes for each corner that has a colour.
- NOT checked: the "Greco gateway", which belongs to a mod; a look in Blender's window.

## The wind moves plants, fields and rippling cloth in Blender (F60, step 2, 2026-12-30)

- **DONE, both games:** "Open in Blender" gives each object that the wind moves a modifier "Anno wind". Play the timeline and it moves. The
  arrow "Wind" in the scene says where it blows to: turn it, and all turns with it; its property `light` names the light file whose
  `WindStrength` is taken.
- **The formulas are the games' own.** `rust/files/src/nodes/wind.rs` takes the functions out of each game's shipped shader source when the file
  is written and turns them into a list of calculation steps; no formula and no number of them is typed in our code. A function that is not
  there, or `TeaRand` written in another way than the known one, is NOT FOUND: nothing moves, and the export says why.

| Game | What | Function of the game | File of the game |
|---|---|---|---|
| Anno 1800 | plants, grass | `ComputeWind`, called as prop_plant.fx and prop_terrain_object.fxh do | functions.fxh |
| Anno 1800 | farm fields | `ComputeFieldWind` | functions_prop.fxh |
| Anno 1800 | cloth that ripples | `ApplyWindRipplesVS` | functions_environment.fxh |
| Anno 117 | plants | `ComputeWind`; 0.3 of the place stays (model_common.fxh) | functions_wind.fxh |
| Anno 117 | river plants | `ComputeRiverMovement` | functions_vegetation.fxh |
| Anno 117 | cloth that ripples | `ApplyWindRipplesVS`, its own | functions_environment.fxh |

- **How strong it is:** the gust formula of each exe (`rust/files/src/wind.rs`) with the `WindStrength` of the region's light, four numbers a second for
  ten minutes, as a curve in Blender. Between two of them it is a straight line; after ten minutes it begins again. That is ours: a whole
  round of the game's gusts takes 6,283 seconds.
- **Where it is in the file:** the steps, the two pictures of the wind and the curve once in `asset.extras.annoRda.wind` (`rust/export/src/breeze.rs`); in each
  material `extras.annoRda.wind` with its numbers; in each primitive `extras.slot`. `tools/blender-scripts/blender_wind.py` makes the nodes.
- **Both ways of opening:** from the finished GLB, and from the .cfg through the add-on. The add-on's meshes have no corner colours, so they take them
  from the GLB at the same place. The add-on writes the model file of each mesh into its property `anno_model`, because a prop names only
  its .prp.
- **Measured** in Blender 5.3.1 without a window. A second script works the shader text out by hand, at frames 0, 7, 61, 1000 and 20,000 and two
  directions of the wind, on one object of each kind. Largest difference, beside how far it moves:

| Object | Difference | Moves |
|---|---|---|
| Anno 1800 plant | 7.9e-7 | 0.0094 |
| Anno 1800 grass | 5.8e-7 | 0.062 |
| Anno 1800 field | 1.6e-6 | 0.115 |
| Anno 1800 ripples | 9e-8 | 0.0014 |
| Anno 117 plant | 6.9e-4 | 0.212 |
| Anno 117 river plant | 8.5e-7 | 0.045 |
| Anno 117 ripples | 6.6e-5 | 0.198 |

- The larger difference of Anno 117's plants is INFERRED to be rounding: `TeaRand` gives numbers up to 4,294,967,295, and what is left of them in 32-bit
  numbers decides when a leaf trembles. `TeaRand` itself is right in Blender: 500 pairs, no difference beyond that rounding.
- The add-on's way gives the same places as the GLB on five objects (largest difference 2.1e-5). Those five also pass our check that saves, opens
  again and writes a .cfg.
- **Not like the game, on purpose:** Anno 117 lets the wind of plants fade with the distance from the camera; here it blows wholly everywhere. The wind
  keeps its direction; in the game it turns now and then. The region is chosen by the path of the object, as in the viewer when no asset
  names one.
- **CLOSE, not exact:** the ripples read their picture at a quarter of its size; Blender's copy is averaged from the large one, the game has its own.
- **Replaced by step 3 for the last two.** Then still in "Not in the file", each by name: cloth that hangs and blows by itself (cloth.fx), small waves that the wind draws on a surface, gusts that make
  plants brighter. They replace the one line "wind or a river that moves it".
- NOT checked: a look in Blender's window or a rendered picture; an object whose mesh hangs on joints; how fast it plays in a large scene. One
  model file that is there with several materials moves as the first of them, and Blender's log says so.

## Windows by night, brighter gusts and small waves in Blender (F60, step 3, 2026-12-30)

- **DONE, both games:** three more lines are gone from "Not in the file", because Blender shows them:
  - *Windows that shine by night.* The scene has an empty "Night"; its property `night` goes from 0 (the day, as it opens) to 1 (midnight). Which third of
    its windows an object lights is chance, as in the games. Anno 1800 has `electricity` beside it: 1 gives the colour of a house with electricity.
  - *Gusts that make plants and fields brighter.* They move with the wind of step 2.
  - *Small waves that the wind draws on sails, flags and tents*, also where the mesh itself does not move.
- **The formulas are the games' own**, taken out of each game's shipped shader source when the file is written, as in step 2:

| Game | What | Lines of the game | Our reader |
|---|---|---|---|
| Anno 1800 | windows | behind `NIGHT_GLOW_ENABLED`, model_common.fxh | `rust/files/src/nodes/night.rs` |
| Anno 117 | windows | the same place, then `ApplyNightGlow`, gbuffer.fxh | `rust/files/src/nodes/night.rs` |
| both | gusts | `colorBoost` of `ComputeFieldWind` (1800) and of `ComputeWind` (117) | `rust/files/src/nodes/wind.rs` |
| both | small waves | `ApplyWindRipplesPS`, functions_environment.fxh; `RIPPLES_ENABLED` of cloth.fx | `rust/files/src/nodes/waves.rs` |

- **Windows, written out.** *g* is the picture of the windows in the object's colour (red, green or blue), *d* the day (1 at noon, 0 at midnight),
  *E* `cEmissiveColor`, *N* `cNightGlowBrightness`, *B* `cGlowBrightness` (both from the light of the region at midnight), *C* the colour of windows:
  - below 0.35, g becomes (g / 0.35)^2 * 0.35;
  - Anno 117 only: g = g * grey(E) / 4, kept in 31 steps as in its G-buffer;
  - lit = saturate((g - d^2) * 4);
  - light = mix(grey(colour) * C, colour, saturate((d - 0.9) / 0.1)) * lit * N * B, in Anno 1800 also times E.
- **Gusts, written out:** the colour is multiplied by 1 + length(displacement) * `cWindColorBoost` in Anno 1800's fields, and by
  1 + (gust - 1) * `cWindColorBoost` * strength * 0.5 in Anno 117.
- **Small waves, written out:** the picture is read twice, at place * tiling moved by -0.05 and by +0.015 times speed times how far the wind has blown (cloth.fx:
  +0.05 and -0.015 times speed times the seconds, along x). waves = (2 * first - 1) * (2 * second - 1); normal.xy += waves.xy * intensity, for the first
  kind also times saturate(strength); then normalized. The x and y are those of the world, as the games have it.
- **Where it is in the file:** windows once in `asset.extras.annoRda.night` (`rust/export/src/windows.rs`), waves among the steps of `annoRda.wind`; each material has
  its numbers and picture in `extras.annoRda.night` and `extras.annoRda.wind.waves`. `blender_night.py` and `blender_wind.py` in
  `tools/blender-scripts/` make the nodes. The add-on's own light of windows shone by day too and at another strength; it is taken out where this one is.
- **Measured** in Blender 5.3.1 without a window: what Blender works out for each pixel (baked) or corner against the shader text worked out by hand.

| What | Object | Pixels or corners | 99 of 100 below | Worst | Beside |
|---|---|---|---|---|---|
| windows, 1800 | residence_tier03_5 | 32,022 | 7e-8 | 0.045 | light up to 0.72 |
| windows, 1800 | residence_colony01_tier03_estate03, 8 models | 2,841 each | 0.0024 | 0.03 | light up to 6.6 |
| windows, 117 | residence_tier01_03 | 35,336 | 0 | 0.0092 | light up to 0.097 |
| gusts, 1800 | production_colony02_01_field_03 | all corners | - | 4.7e-6 | 0.34 more |
| gusts, 117 | dead_tree_03b | all corners | - | 6.4e-5 | 0.12 more |
| small waves, 1800 | wish_wall | 207,639 | 4.2e-6 | 8.2e-6 | turns by up to 0.19 |
| waves of cloth, 1800 | quest_tent_01_damaged | 42,493 | 1.7e-5 | 0.017 | turns by up to 0.34 |
| small waves, 117 | is_geirr_military_shipyard, 4 materials | 126,422 | 1.5e-5 | 2.8e-5 | turns by up to 0.4 |

  The worst pixels of the windows lie at the edges of the lit panes (INFERRED: rounding of the place in the picture). The waves were measured with holes
  closed and without shine: Blender gives a hole no normal of ours, and bends the normal of what shines when it is baked.
- The add-on's way of opening gives the same: windows of three objects, waves of the wall; there the 15 % of its pixels that are holes stay unturned.
- Six objects opened the add-on's way pass our check that saves, opens again and writes a .cfg: nothing lost, no warnings.
- **How often it was missing**, over 1,322 .cfg files of Anno 1800 and 1,276 of Anno 117: light by night 215 and 47, brighter gusts 60 and 291, small waves
  97 and 126. All are 0 now.
- **CLOSE, not exact:** what glows by day too keeps its colour there by night, the games tint it with the windows. The strengths N and B are those of
  midnight at every hour. Our lamps in Blender are not the game's light, so how bright windows look beside the walls differs.
- NOT checked: a rendered picture and a look in Blender's window; a cloth of Anno 117 with such waves (none among those looked at).

## Depth by a map of heights in Blender (F60, step 3, 2026-12-30)

Joints of a wall, planks and barrels have depth when the camera moves, as in the viewer (parallax mapping). By far the most common
line of "Not in the file": 1,241 .cfg files of Anno 1800 and 9,771 of Anno 117 have such a material.

**The formula** (`ParallaxOcclusionMapping`, `include/functions_parallax.fxh` of each game; the call: `fx/model_pbr.fx` of
Anno 1800, `ApplyParallaxAndSelfShadow` in the same include of Anno 117). `rust/files/src/nodes/relief.rs` takes it out of the
shipped source as two lists of steps, what stands before the loop and what one turn of it does; no number is typed. All lengths
in metres, places in widths of the picture:

- `view = normalize(dot(P - camera, T), dot(P - camera, B), dot(P - camera, N))`. T runs along the picture's u, B down its v:
  both games store them the other way round and their vertex shader turns them ("our assets need it", model_common.fxh of 117).
  Measured over 1,500 models of each game: stored against u and v in 99 of 100 triangles.
- Depth `s = cParallaxScale * fade`. Anno 1800: `fade = clamp((60 - distance) / 16, 0, 1)`; Anno 117:
  `clamp(60 - distance / 16, 0, 1)`, so there it fades between 944 and 960 m and in fact never (as shipped).
- Turns `n = trunc(lerp(m, 3, max(-view.z, 0)^2))` with `m = 12 * s` (Anno 1800), `m = max(6, 6 * s)` (Anno 117; 16 under
  HIGH_QUALITY_PARALLAX, which is not taken).
- `way = -view.xy / view.z * s * 0.01`; it starts at `offset = -way / 2`, `height = 1` and goes `offset += way / n`,
  `height -= 1 / n` until the map is higher than `height`; between the last two places it takes
  `(map - height) / ((map - height) + (height + 1 / n - last map))` of the way back. All pictures are read at `uv + offset`.
- At the edge of the map Anno 1800 goes on with its last pixels (`cLinearClampSampler`), Anno 117 begins again.

**In the file**: `asset.extras.annoRda.relief` {before, each, changes, samples, endsAtEdge}; a material's
`extras.annoRda.relief` {texture, numbers}. `tools/blender-scripts/blender_relief.py` makes a node group with Blender's own loop
(a repeat zone) of it and puts it before every picture of the material, for the GLB and for the add-on's own import.

**Measured** (baked by Cycles as the camera sees it, from three sides, against the shader text worked out by hand; error in
widths of the picture, beside how far the depth moves it):

| Object | Pixels | Moves up to | Wrong, 99 of 100 | Wrong, 999 of 1000 | Most |
|---|---|---|---|---|---|
| 1800 portrait of an island | 502 | 0.034 | 6.8e-5 | 1.1e-4 | 1.2e-4 |
| 1800 drummer of a marching band | 128,997 | 0.017 | 5.7e-8 | 5.5e-4 | 3.0e-3 |
| 117 Celtic statue | 40,726 | 9.1e-5 | 2.5e-6 | 3.6e-5 | 5.8e-5 |
| 117 hippodrome, first stage | 180,547 | 0.020 | 1.7e-4 | 3.6e-3 | one pixel at a seam |

The larger ones lie where the number of turns changes from one pixel to the next. Looks flatter than about 12 degrees are not
compared: there Blender's bake turns the look away from the surface.

**Saving and exporting**: Blender 5.3's glTF exporter makes one flat list of a material's nodes first
(`InlineShaderNodes.from_material`, `io_scene_gltf2/blender/exp/material/materials.py`), with each turn of the loop written out, and
then walks every way through it one by one: the memory was full after half a minute (found when our project was saved, which writes a
.glb). A material that holds a group called "glTF Material Output..." is read as it stands instead, and of a group the exporter follows
the FIRST output node where Blender itself takes the active one. So the relief group has a first, inactive output that hands the places
through. The saved .glb is then the same with and without the depth (18,101,696 bytes, equal materials).

NOT in Blender: the shadow that the depth throws into itself (the games ask where their sun stands; a surface in Blender is not told
of the lamps), and the depth of a decal; both are counted in "Not in the file". NOT checked: EEVEE's picture and its speed.

## Bumps stood upside down in Blender (2026-12-30)

BUG FIXED, both games and both ways of opening: the joints of a wall stood out and its stones lay deep, seen by where the light falls.

- **Why**: the green of the games' normal maps counts down the picture, that of Blender and glTF up. PROVEN: the pixel shader takes
  `normalTS.y` along the bitangent (`MUL(normalTS, mtxTangent)`, `include/model_common.fxh` of both games); the vertex shader turns
  the stored tangent and bitangent (`-input.Bitangent.xyz`, 1800 `model_common.fxh:180`, 117 `model_common.fxh:91`); stored, they
  run against the picture's u and v in 99 of 100 triangles (1,500 models of each game), so turned they run with them, v downward.
- **Mended**: the normal map in our GLB has its green turned (`export/src/pictures.rs`), and its TANGENT is the turned one with the side
  that belongs to it (`shapes.rs`); the add-on turns the green in its node group (`NormalGreenUp`, `shader_node_templates.py`), the
  picture itself stays as the game has it, so what is written back to the game does not change. A project that was saved in Blender says
  by `extras.annoRda.isGreenUp` of its materials which way its green counts, and our own picture of it follows
  (`export/src/opened.rs`, `app/src/project/mod.rs`).
- **Measured** in Blender (normals baked, against the axes worked out from the triangles themselves): four objects of the GLB, 65,901
  pixels: 99.9 of 100 or more lie on the game's side and not on the upside-down one; half of them within 0.015 of it (before:
  within 0.4).
- NOT changed: the exports of the old Python program (`app/glb_materials.py`), which goes.

## Second pictures, rooms, and pictures that change or slide in Blender (F60, step 3, 2026-12-31)

Four more things that a material of the games does, taken from the shipped shader sources as steps, as for the wind and the depth:

- **A second picture over the first** (dirt, moss, painted signs): `export/src/overlaid.rs`, `files/src/nodes/second.rs`;
  `blender_pictures.configure_anno_second`.
- **Rooms behind windows**: `files/src/nodes/rooms.rs`; `configure_anno_rooms`. It comes before the night, as a dark room shines less.
- **A picture that changes to others by the time**: `files/src/nodes/changes.rs`; `configure_anno_changes`.
- **A picture that slides**: `configure_anno_slides`, after the depth, whose places slide with it.

Each is said once in `asset.extras.annoRda` and by its numbers in the material's own extras. What cannot be read is counted in
"Not in the file" and the first picture stays.

## The scene in Blender against the viewer (2026-12-31)

BUG FIXED (user: "Steel Beams" opened in Blender with grey balls on the people and without the ground of the kiln and the steelworks).

- **Grey balls**: Blender's importer draws the joints of a figure as spheres; the script takes that shape off (`disable_bone_shape`).
- **Ground missing**: a ground whose `Extents.y` is 0 in its .cfg gives a matrix with an empty column. glTF asks that a node's matrix can
  be turned round, and Blender drops what is held by one that cannot. `ground::with_a_height` gives such a ground the height 1: it is
  a flat square, so nothing of it changes.

## Smoke, fire and sparks in Blender (F60, step 4, 2026-12-31)

An .rdp of the games holds the whole way of each particle, a row for each frame of its life. So Blender gets no simulation and no
baked cache: the rows go into the file, and geometry nodes work out from the time alone where each particle is. Every frame can be
shown at once, forward and backward.

- **In the file** (`rust/export/src/smoke.rs`): `asset.extras.annoRda.smoke` {leastAlpha, effects: name, frames, isLooped, isLit,
  ticks (rows of 16 numbers), parts: one for each material}; the node of each effect stands at its place or on its joint and says in
  `extras.annoRda.smoke` its colour, speed, when it is switched on and off, and after how long that begins again.
- **The formula** (`rust/render/shaders/particles.vert`, after `fx/particle.fx` of Anno 1800 and `fx/particle_bindless.fx` of Anno 117):
  `frame = fract((t + later) / period) * frames`; `moment = frame - (1 - late)`; `age = (moment - start) mod frames`; it lives while
  `age < span`; its place, size, colour and turn lie between the rows `floor(age)` and the next by `fract(moment)`. In the wind it is
  carried `(age / span)^2 * span * wind * strength` metres, with the strength of the scene and at most `limit`.
- **In Blender** (`tools/blender-scripts/blender_smoke.py`): the collection "Anno smoke", and "Anno smoke by night" for what only
  burns by night, which is switched off as the object opens by day. What adds its light shines, the rest covers what is behind it.
- **Lines (ADDED the same day): falling water, sparks, molten metal, tall flames.** 17 effects of Anno 1800 and 15 of Anno 117 (LineType 1) draw each
  particle as a ribbon back along its way. In the file such a part says `line` {pieces, step, tiling, brightest}, with the numbers that
  `rust/files/src/stream_rules.rs` reads from each game's program. In Blender (`_Lines`) each particle is a ribbon of `pieces` pieces.
  With `gone` the share of the run that has passed, `base = floor(gone / step) * step`: corner pair 0 lies at the time `gone`, pair n at
  `base - (n - 1) * step`, and looks along the way from where the particle was at `base - n * step`; it stands to both sides of that way as wide as the
  particle's size, turned to the camera. With `along = |gone - time| / ((pieces - 1) * step)` it fades in up to `brightest` and out to 1, and its
  picture repeats `tiling` times (`rust/render/shaders/streams.vert`, function `marching`). What is lower than the object is not shown from above, as in the
  viewer: there the games' terrain hides it. Trails (LineType 2: 4 effects of Anno 1800, 7 of Anno 117) are only behind something that
  moves, a shot or a ship; they are not in the file and are told by that name. One effect (`water_spray_farms.rdp`) has two lengths of line; there
  each part keeps its own, where the game takes that of the frame the particle is in.
- Label CLOSE. NOT there, counted by name in "Not in the file": trails, what only bends the picture behind it, waves on
  water, when an effect comes and goes by a condition, and the effects that people have with them. NOT done: the soft edge where
  smoke meets a wall, thinning from afar, the shadow of smoke in itself, the light of lamps on it by the games' own rule (Blender's
  own light falls on it).

## Holes in the ground in Blender (F60, 2026-12-31)

Pools, pits and docks have models that cut the ground open (`CUT_OUT_TERRAIN`). The pictures that the games paint on their terrain lay over
them in the file. Now each such picture (`decal_terrain.fx`, no other decal) is written as what is left of its square between the holes
(`rust/export/src/cuts.rs`), with the same triangles as in the window: seen from above, by `anno_files::holes`, which both use. A picture that
lies whole in a hole is left out and told. NOT there: a hole that opens only at times or moves with something (told), and holes in water: the file
has no water around an object.

Measured over every object with such a model: Anno 1800 387 objects with 343 cut pictures, 2 pictures whole in a hole; Anno 117 472 with 397, 1
whole in a hole, 5 objects whose holes come and go. At points of a grid the cut picture and the holes agree up to the grid's own
fineness. Looked at beside the window: steelworks heavy_02 and the marsh drainage pump.

## People walk in Blender (F60, 2026-12-31)

Until now everybody stood at the first moment of their way. `rust/export/src/walks.rs` asks the viewer's own people (`anno_files::people`) for
the whole way and puts it into the GLB, at the node of each of them, as `annoRda.walks`: a lead that is seen once and then a round
that comes again and again; the keys (second, place, turn, size), how much of them is seen, and which movement plays from when to when.
`tools/blender-scripts/blender_walks.py` makes of it keys on the timeline and a strip for each movement ("Anno people"), up to the end of
the scene, which grows to the longest way.

- A key is kept only where a straight line between its neighbours would be off; looked at every 0.01 s.
- The key after the end of the scene is set too: without it the last piece of a way stood still (up to 0.17 off in the last second).
- How long the scene is: 85 to 223 seconds for the four people of the steelworks `heavy_02`, 121 to 163 for the six of the
  `marsh_drainage_pump` of Anno 117.
- **Saving took minutes, mended.** `blender_project.py` writes a GLB beside the scene at every save, and Blender's exporter goes through
  every frame of every movement of every figure for all objects (979 frames for one idle movement; not done after 9 minutes with
  224 objects). The program reads no movement from that file (`rust/export/src/opened.rs`), so it is written without.

## Laid streets and areas in Blender (F60, 2026-12-31)

- ADDED: the streets of a scene are in the GLB and in Blender (`Of::Scene` in `app/src/desk/export.rs` has them, laid by `Shelf::lays_streets` as for the
  picture). A saved scene given to `--ask glb` brings its streets too.
  - Anno 1800: all tiles of one street are one mesh with the picture of the street's .cfg (`Flat` in `export/src/lib.rs`, named "street of ..."). It lies
    under all other pictures on the ground (`ground::below`; the step of 4 mm is ours, as in "Pictures on the ground"). What stands on it are parts as others.
  - Anno 117: each piece is a .cfg of its own and stands where it is laid, with its length (`Place::scale`).
- ADDED: a quay or pattern of the ground of Anno 117 goes into the GLB and into the picture that Blender draws as the area that the window shows. "Open in
  Blender" still takes the single piece: that is what one changes.
- CHECKED 2026-12-31, one building beside a street with one corner in each game (`a_scene_has_its_streets`): no piece of the window is missing in the GLB and
  none is left over. Anno 1800: 36 pieces of the building and one picture of the street, largest difference 0.004 m, which is the step of ours. Anno 117: 202
  pieces of the building and 10 files of the street, difference 0.0000. Both opened in Blender 5.3 and looked at; they took 3,440 MB and 4,969 MB. NOT
  checked: a whole town (Blender's memory), a street that is mirrored or stretched.
- OPEN (the bends of the streets of Anno 117 stood here too: FIXED 2026-12-31, next entry): painted trees of a scene, and the rails of Anno 1800, whose picture is not the
  right one yet.
- FIXED, files (Opus 5.6, Medium), 2026-12-31: a bend of a street of Anno 117 is in the GLB and in Blender as one sees it in the window. Before, its pieces were left out. Each piece
  that is laid along the curve goes in as a mesh of its own (`bent` in `app/src/desk/export.rs`, handed over as `Order::meshes`), made by the same function as
  for the picture (`streets::bent`, `files/src/street_bend.rs`). CHECKED with the same scenes: Anno 117 202 pieces of the building, 8 files of the street,
  4 bends of 4 pieces, none missing, none left over, difference 0.0000 m; Anno 1800 (no bends) as before, 0.0040 m. A decal of a bend is put at the
  middle of its piece and not bent, as in the picture (INFERRED there). NOT checked: a bend with such a decal (this street has none), other streets.

## Every movement as an action (F60, step 5, 2026-12-31)

The .glb holds every sequence of the object's .cfg as an animation of its own, named by its number and, for Anno 1800, by its name in
`<SequenceIDs>` ("1000 work01"); Blender makes an action of each. The file opens with the same one as before.

- Who starts a sequence in the games does it in each file mounted on the object, by its number (`Sequences::handed`: Anno 1800
  0x141cc1370, Anno 117 0x1424ce3e0); so a mounted figure moves in those of the same number and keeps still in the others.
- **What comes and goes** (hot steel, a load on a hook, a lamp) has its times in the file: the gates of the games
  (`anno_files::gate`) are asked 30 times a second through one round of what plays, and the node says {round, keys} in
  `extras.annoRda.comes` (`rust/export/src/comes.rs`; `blender_comes.py` makes keys of it that begin again with each round). A lamp that
  is dark as the object opens was left out before; now it is there as strong as it ever is, with its times.
- **What is there only by night** is in a second scene of the file, "By night"; programs open the first one. In Blender it is a
  collection of that name, switched off. What hangs on something that is there by day, too (a lamp on an arm), cannot be in that scene: since
  2027-01-01 a node without size holds it (`scale` 0, `extras.annoRda.byNight`), so other programs do not show it, and Blender gives it its
  size and puts it into the same collection (`by_night` in `blender_smoke.py`). CHECKED: of all .cfg files 52 of Anno 117 have such parts (the torches of riders and warriors) and
  none of Anno 1800, without what assets mount; three of them written and read again as the game has them; one opened in Blender 5.3
  (241 MB): both torches, their lamps and their fire are in the collection, and at their full size when it is switched on. files (Opus 5.6, Medium), 2027-01-01.
- NOT there: of a sequence with several clips one after the other the later ones ("N more clips of its sequence"); of several objects
  in one file all but the first movements; people keep to theirs. What another sequence shows or puts away does not follow its action, and
  people's own things keep no times.

**FIXED 2026-12-31: lamps were 683 times too weak in Blender.** Its glTF importer takes a lamp's strength as lumens and divides by
683 unless it is told `export_import_convert_lighting_mode="COMPAT"`; the strength in our file counts from a white surface as 1
(`rust/export/src/shines.rs`), which is that mode's unit. The furnaces of the steelworks, its street lamps and the braziers of the
gateway mod light what is around them now (pictures by dim light, looked at 2026-12-31).

Measured 2026-12-31, one object a run, `NOT IN THE FILE` lines: steelworks heavy_01 5 (9 before the times of its beams and its lamp),
gateway mod 1 (heat that bends the picture behind it), 41 of 41 parts. Most memory of Blender: 3,968 MB for one object, 4,839 MB for the
"Steel Beams" scene.

## Sounds as speakers (F60, step 6, 2026-12-31)

`rust/app/src/blender_sounds.rs` writes a folder `<name>.sounds` beside the .glb: one minute of what sounds as long as the object stands
there, and one file for each sound of its sequence that holds the whole round with every time that it comes (a round longer than 300
seconds, the viewer's choice: one entry for each time). The steelworks had 157 speakers before that, most beyond the end of the scene. `tools/blender-scripts/blender_sounds.py` makes a
speaker of each, so they play with the timeline and are in a rendered film. The mix is that of the window without a distance; how it
gets quieter with the distance is Blender's own way (APPROXIMATE).
