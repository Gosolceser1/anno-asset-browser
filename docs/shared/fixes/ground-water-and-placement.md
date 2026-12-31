# Ground, water and placement (Anno 1800 + Anno 117)

Terrain height, ground sheets and cut-outs, water materials, object placement on the ground, IFO markers.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Markers, grid and placement](#markers-grid-and-placement)
- [Ground decals](#ground-decals)
- [Water, first fixes](#water-first-fixes)
- [The sea around ships and coastal buildings](#the-sea-around-ships-and-coastal-buildings)
- [Package terrain apron reverted (production_colony02_12) (2026-12-20, twelfth pass)](#package-terrain-apron-reverted-production_colony02_12-2026-12-20-twelfth-pass)
- [Nested objects on the ground (1800 processing_08), plant shine, and the readers of both exes (2026-12-20, twenty-fourth pass)](#nested-objects-on-the-ground-1800-processing_08-plant-shine-and-the-readers-of-both-exes-2026-12-20-twenty-fourth-pass)
- [B1 results: AdaptTerrainHeight (Anno 1800)](#b1-results-adaptterrainheight-anno-1800)
- [Flat ground and floating objects (2026-12-21)](#flat-ground-and-floating-objects-2026-12-21)
- [Meshes nothing in the game places (2026-12-21)](#meshes-nothing-in-the-game-places-2026-12-21)
- [White sheet under a building (2026-12-22)](#white-sheet-under-a-building-2026-12-22)
- [Ground height (2026-12-22)](#ground-height-2026-12-22)
- [Water materials](#water-materials)
- [Water mirrors buildings and people (2026-12-22)](#water-mirrors-buildings-and-people-2026-12-22)
- [Ground slider limits (2026-12-22)](#ground-slider-limits-2026-12-22)
- [The slider moved the whole object (2026-12-22)](#the-slider-moved-the-whole-object-2026-12-22)

## Open issues

- OPEN, from "Nested objects on the ground (1800 processing_08), plant shine, and the readers of both exes (2026-12-20, twenty-fourth pass)": the "settings we do not read" columns compare literal names, so names the code builds (`Position.` + axis) show as unread; a reader that is not a virtual function has no class; class names are obfuscated. Who sets flag 0x1000000 above the CFG is UNKNOWN (no shipped file does). Skinned terrain materials are still not moved. 117's handling of the plant switches (a BRDF flag in its deferred lighting) is not traced. Not compared with a game screenshot. Solved since: ABSOLUTE and weighted terrain materials move (`terrain_adapt.py`).
- OPEN, from "B1 results: AdaptTerrainHeight (Anno 1800)": the light's BaseOffset goes only to the GPU light record (+0x38, Type 2), not the position; its shader use is not decoded. ZDC/ZCC/ZDQ/ZCL pairings with their configs rest on matching offsets and pool sizes (INFERRED); the traversal caller is not traced.

## Markers, grid and placement

- Dummies / gameplay data added (Display > "Dummies, blockers & lights"; Outliner group "Gameplay (IFO)"). New app/ifo_markers.py reads the CFG's sibling .ifo in both games (1800 Name-first; 117 Name-last with fixed-point twins, float xf/wf read): Dummy, IntersectBox, BoundingBox, MeshBoundingBox as oriented boxes (dummies with an axis cross), BuildBlocker (red), UnevenBlocker (orange), FeedbackBlocker (green) as ground outlines; 117 FeedbackArea grids and heightmaps are not drawn. Markers get the package's X mirror (verified: the UnevenBlocker traces workshop_07's walls including the courtyard cut). Selecting one in the Outliner highlights it white and lists the file's own (unmirrored) values. Log: "ifo markers" (counts per kind), "ifo overlay toggled".
- BUG FIXED - CFG lights and particles were on the wrong side of 1800/117 packages: placements are conjugated by the X mirror but light/particle positions were not. workshop_07: one light was 0.69 m from the nearest lamp post and two lights shared one post; mirrored, every light is 0.18-0.35 m from its own post. Lights (point-light shading and the new overlay stars) now follow the mirror (_mirror_scene_markers).
- BUG FIXED (user screenshot) - the floor grid floated at roof height on animated packages (1800 institution_advanced_01, police station): with a skinned model the viewer draws with the skinning shader, and the grid's VAO had no skin weights, so the disabled a_weights attribute read the GL default (0,0,0,1) and moved the grid with joint 1 (a flag). gl_viewer now sets the generic a_weights to zero before drawing overlays (the bone-line VAO already did this). Verified by re-rendering the police station. Test: tests/test_package_debug_report.py.
- CORRECTED - celtic_monument_ruined_02.cfg showed the floor grid across its rock. That was called right here once, because its cliff begins below y = 0; it was the fault of the next entry.
- FIXED, the ground grid (user, 2026-12-25: "do we have a bug or not", then "Build the grid"). It was drawn over all that is not above it, also over a building's own paving (117 fashion_mirrors, hippodrome). Its lines were at whole numbers, but a plot with an odd side begins at a half: on one side or both they missed the edge of 79 % of the 3,027 plots of 1800 and of 63 % of the 2,126 of 117 (`.ifo` BuildBlockers). Zoomed out, its lines ran together to a grey sheet with a hard edge.
  - Now it is a part of the background: each pixel that the model leaves free is traced to the ground and shows the line there (`ground_grid.py` the look and the calculation, `gl_ground_grid.py` the drawing). It is mixed in where it is known how much of a pixel the model, its glass or its smoke covers: in the last step of the picture (`gl_hdr`), into a studio's picture (`gl_studio_background`), and right after clearing in a frame without a light buffer (wireframe, diagnostics). `begin_overlay`, `clear_light`, `cover_lines` and the second drawing of all effects are gone.
  - MEASURED in the viewer, pixels that the model covers fully and that change with the grid: before 2,386 of 269,662 (117 fashion_mirrors), 1,332 of 363,300 (1800 residence_tier04_07), 2,113 of 247,660 (1800 heavy_06, behind its smoke too) and 31,334 of 658,904 (117 hippodrome); now 0 on each of them, on 1800's kontor and 117's barley field, and 0 while they are apart (Layers, Sideways, Every way).
  - A cell is one tile and begins at the plot's lower corner (`GlbModel.anno_ifo`, BuildBlocker; both games, a test for each), at the model's origin without a plot (ships, props). All 5,153 plots of both games went through the new code; the most corners are 43 (`ground_grid.MOST_CORNERS`). The plot has marks at its true corners (triangles of 117's fields, two outlines that overlap in 1800's kontor), a faint edge and a soft shade. View > Ground grid > Building plot switches those off; the tiles stay in line with it.
  - The look: Off, Quiet or Clear, kept in the app's settings (`ground_grid`, `ground_plot`); G switches it. Lines stand out by steps of CIE lightness, so by the same amount in all three themes. Each fifth is stronger. While the lines of a size are 24 to 7 pixels apart they fade, and those five times as far apart go on. All of it has faded at 2.8 times the model's radius, or 1.5 times as far as the plot's corners when that is more. The lines are a third quieter while the model is apart, and the marks of the plot go.
  - MEASURED, hippodrome: the grid's share of a frame is within the noise (without 23.4-23.7 ms, with it 23.3-24.1); the old grid took 4 ms (23.4 to 27.3).
  - LEFT OUT: numbers at the lines, another size of cells, a mirror image and a real shadow of the model on the ground. A camera that looks exactly along the ground without perspective sees no grid. From below it is there, faintly, and still behind the model.
  - Tests: `test_ground_grid` (it draws real pictures; 43 faults put into the code on purpose were all caught), `test_exploded_ways`.
- FIXED (game-data-scan.md section 6): 12 more IFO kinds drawn (HitBox, quay areas, water/path/extra/air/priority blockers) and imported by the Blender add-on; stacked ORIENTATION_TRANSFORMs compose outer-first, proven on the game's baked shared/ meshes (outer-first puts 100% of child vertices on the bake, first-only 0%). App component report fixed; the add-on now folds the stack on import (stacked parts were up to about 2 m off).
- FIXED 2026-12-13 (audit sweep, 1800): a VariationEnabled PropContainer drew every PROP in it at one spot (agriculture_colony01_01 "Sombrero": hat_01..11 plus hat_09/10 listed 3 more times, i.e. a weighted list, 15 hats per worker). The preview keeps the first PROP of the shown container and records the rest as SKIPPED. 65 of 983 sampled 1800 packages were affected; 741 1800 CFGs have such containers.

## Ground decals

- FIXED (grey sheet under fields) - reed_plant_field_04x04_v2 (and wheat modules) carry a DECAL whose only texture is engine/default_model_transparent_v2_diff: it exists to scatter grass details (DetailTemplateFileName), but the package drew it as a white BLEND plane (grey sheet). package_glb.decal_draws_nothing skips such decals in the package walk (logged 'transparent placeholder decal skipped', package trace row 'SKIPPED: engine transparent placeholder').
- FIXED (scan §8): raised Terrain decals floated as sheets (airship landing platform +3.12); laid on the ground, `terrain decal laid on the ground` logged.
- FIXED: terrain decals now masked by CUT_OUT_TERRAIN footprints (aqua farm pool hidden by its ground decal).
- FIXED (package decal planes drawn as models, both games, 2026-12-10): CFG <Decals> planes (_write_decal_glb) had no shaderName, so the viewer logged them "shader='UNMAPPED' viewer_path='model PBR'" and drew them as models: no polygon offset against the ground they lie on (z-fighting with foundations and other decals at y=0), and a plane whose texture has no alpha stayed OPAQUE and cast a shadow, which a decal never does. Their extras now carry shaderName "decal" (viewer kind 3). Checked: medusa_albion_01 and field_grapes packages, every decal plane reaches kind 3. Test: test_decal_package.test_plane_takes_the_viewers_decal_path. Full suite 1,118 OK.

## Water, first fixes

- FIXED (water, ShaderID 7 / model_water.fx, all 1800 and 117 water materials: 217 1800 CFGs, 851 117 CFGs per docs/shared/engine/shaders-117-1800.md): every liquid drew one hard-coded blue (baseColorFactor 0.22/0.43/0.52), reflectivity 0.6 and invented sine ripples. Now each material's own cDiffuseColor, cBaseReflectivity, cWaterDepth/DepthFade, flow map scroll (cWaterTexScale, cFlowSpeed, cFlowNormalIntensity), shoreline foam (foam01.psd, cWaterFoam) via a depth pass of the opaque scene, and the shader's fresnel and two-lobe sun highlight. Lake (cdlc03 lake.cfg) checked in real GL: flow + foam bound, 132 fps. Not ported: small-wave FFT texture, refraction distortion, SSR. Test: tests/test_model_water.py.
- FIXED (water, follow-up): USE_SMALL_WAVE_TEXTURE (145 1800 / 519 117 water materials) samples the shipped waves_small_y.dds volume (BC6H 2D array, gradient per fragment); cNoiseTex2 is noise01; foam/noise/waves paths per game (app/water_waves.py; 117 foam was missing before). Lake 124.7 fps. Test: tests/test_model_water.py.

## The sea around ships and coastal buildings

- REMOVED 2026-12-20 (user's choice): the viewer no longer draws a sea around ships or coastal buildings; `sea_surface.py` is deleted. The sea entries below are history. Water that belongs to a model keeps its own material.
- ADDED 2026-12-12 (sea under ships, both games): ship CFGs hold no water, wake or foam (117 peregrini_ship.cfg; no wake asset in either game's archives); the engine draws the sea itself (water_ocean.fx). New app/sea_surface.py adds a viewer-only water plane at y = 0 (Display > "Sea (water plane)"; never in exports or the outliner), shaded by the existing model_water.fx port with the engine small-wave volume.
  - Ships are detected by assets.xml template: 117 NavalUnit; 1800 WarShip, TradeShip, DivingBellShip. Paths are the fallback when the template is unknown. CUT_OUT_WATER was rejected as a signal: 476 1800 CFGs set it (fountains, mines, quays).
  - Colour: the ambient document's WaterColorDeep (game_lighting.water_deep; 117 egypt 0.059 0.188 0.286, 1800 session 0.055 0.161 0.271). Wave and tex scales come from each game's most common shipped small-wave water material (117: 146 of 304; 1800: 10 of 11). Turbidity 1 and fresnel F0 0.02 (INFERRED): the basin materials' 0.6 reflectivity turned the sea white.
  - Hull: CUT_OUT_WATER cutout volumes (now read: cfg_text cutout_water, GLB extra cutoutWater) mask the sea inside the hull. On 117 ship_02_cutout (ShaderID 5, CUT_OUT_TERRAIN and CUT_OUT_WATER) 24 triangles hide the water that showed on the deck.
  - Skinned models: the sea's corners carry zero bone weights. Weight 1 on joint 0 let the 1800 battle_cruiser's root bone carry the sea over the ship.
  - Checked by headless render: 117 peregrini_ship and 1800 battle_cruiser. Not reproduced: water_ocean.fx swell, wake, hull rocking.
- ADDED 2026-12-12 (sea at coastal buildings, both games): the sea also turns on for any building whose IFO has a QuayArea, InvisibleQuayArea or WaterBlocker. IFOs with them: 1800 167 / 103 / 102; 117 87 / 0 / 45.
  - Mask (sea_surface.sea_mask): the sea is drawn beyond the coastline, in the direction from the BuildBlocker to the WaterBlocker, and inside the WaterBlocker. It is not drawn over the BuildBlocker land or inside CUT_OUT_WATER hulls.
  - Water level: the building's y = 0 (INFERRED). Fishery boats and quay actors in the .fc loops stand at y ~0: 117 coast_mackerels 0.0-0.05, 1800 coastal_02 0.0. The engine notes put sea level at world y 0 (INFERRED there too).
  - Checked by headless render: 117 coast_mackerels and 1800 coastal_01. Tests: CoastMaskTest.
- FIXED 2026-12-12 (sea over non-coastal assets): a WaterBlocker alone turned the sea on. 26 IFOs carry one without a quay: 117 water columns, water statues, egypt_basin_01, noria/aqueduct water sources; 1800 ice floes, beach_house_01, sand_castle_01, nomad kontors, placeholders. The sea now needs a QuayArea or InvisibleQuayArea.
  - Water level re-measured: boats that coastal buildings place sit at the building's y = 0. 1800: 23 of 47 child boat placements at 0.0 (coastal_colony01_01 small_boats_02). 117: the coast_mackerels fishing boat actor at 0.0; small boats at -0.0 x51.
  - Checked by render: 117 harbor_pier (posts in the water, deck dry). 1800 harbor_01 has a QuayArea but no WaterBlocker, so it shows no sea (the coast side is unknown without one).
- FIXED 2026-12-12 (no sea at quay buildings without a WaterBlocker, e.g. 1800 harbor_01): the sea was fully masked because the coast side was unknown. It now opens past the land's edge toward sea_surface.DEFAULT_WATER_DIRECTION: raw IFO +x, which is -x in viewer space after mirror_x. Basis: among quay IFOs with a WaterBlocker the water lies toward raw +x in 117 27 of 29 and 1800 47 of 90 (-x 24, +z 14, -z 5). INFERRED for buildings without one; a WaterBlocker, when present, still decides. Tests: QuayWithoutWaterBlockerTest.
- CHANGED 2026-12-12 (sea size, user request): the sea plane now covers exactly the ground grid square (sea_surface.grid_half, shared with the gl_viewer grid; centred on the origin) instead of 6 model radii. Checked by render: 1800 diving_vessel, sea edge = grid edge.
- FIXED 2026-12-14 (sea around dock ornaments, user report): 1800's 32 HarborOrnament assets (docks trees, benches, lamps, crates, boats) carry a QuayArea in their IFO because they are placed on a quay, so is_water_asset turned the sea on around them. Their QuayArea lies inside their BuildBlocker like a harbour's, so geometry cannot tell them apart; the template does. sea_surface.QUAY_TOP_TEMPLATES excludes them; the Display menu can still turn the sea on.
- FIXED 2026-12-14 (readers, not tables; AGENT_PRINCIPLES 2.6): the sea is decided from game data, not template-name lists. Ships: the asset's movement layer is "Water" (1800 Walking/PathPlannerLayer, 117 Movement/Layer; asset -> BaseAssetGUID parent -> template -> properties.xml default), read by browser._movement_layers / _cfg_movement_layer: 1800 379 assets / 86 CFGs, 117 114 assets / 19 CFGs (ships, boats, flotsam, floating groups). SHIP_TEMPLATES removed. Quay ornaments: the asset's template has the Ornament property (browser._template_properties); QUAY_TOP_TEMPLATES removed. The walk speed/acceleration reader became the general _asset_movement_values. templates.xml is now split by _template_blocks: the old regex stopped at the first nested </Template> (117 NavalUnit's Actor) and lost template values.

## Package terrain apron reverted (production_colony02_12) (2026-12-20, twelfth pass)

- TRIED AND REVERTED: an apron tiling the CFG terrain-decal texture over the package bounds was added to `GlbModel` to cover props sitting outside the 4.30 x 4.30 m Terrain DECAL; it repeated the decal patch in a visible 5 x 5 quilt and was rejected. Removed `GlbModel._add_terrain_apron` and its call; the viewer shows the shipped package geometry unchanged (no synthetic ground, no generated geometry; props outside the decal rest on the diagnostic grid as before until real island terrain context is available).
- NOTE: a package's terrain DECAL is the building footprint only; surrounding ground comes from the island terrain, which is not part of the CFG and is not synthesised in the package preview.

## Nested objects on the ground (1800 processing_08), plant shine, and the readers of both exes (2026-12-20, twenty-fourth pass)

- FIXED (1800 `processing_08`: coal heaps in the air): the heaps are FILE entries raised 0.3 and 0.5 with `AdaptTerrainHeight` 0; their model's only material has `ADJUST_TO_TERRAIN_HEIGHT` 1. The viewer took back only the MODEL entry's height; it now takes back the whole height above the root's ground (`terrain_adapt.height_above`). Turrets and feedback actors count from the height they are placed at.
- PROVEN (Anno1800.exe): FILE reader `0x141ca1540` (class ZCP) stores `AdaptTerrainHeight` at +0x94; its only reader is the FILE runtime `ZCR::vfunc11` `0x141ca0d00`: child y = terrain - parent y + y when the byte is set and state flag 0x1000000 is clear. The model update `0x141caa610` puts that flag into bit 7 of `modelConstant.y` (`GetNoTerrainAdapt`, `model_base.fxh:179`). A byte-pattern scan finds no `or`/`bts` of the flag in the CFG part classes of either exe. The shaders take back the object's height either way (`functions_terrain.fxh:295` 1800, `:537` 117).
- REMOVED: the hand-typed 1 mm cut-off `SMALLEST_RAISE`.
- SCOPE and MEASURED: 62 Anno 1800 CFGs, 0 in Anno 117. Lowest points before -> after: processing_08 big heap 0.149 -> -0.151, small heaps 0.421 -> -0.079 (the meshes reach below their pivot); zoo statue 0.104 -> 0.0; colony fence 0.413 -> -0.001; marketplace table -0.631 -> 0.0 (was sunk); up_st_reward_03 bridge -0.053 -> -0.331 (lower, same rule). 13 objects built; only adapted parts move.
- ADDED (plant shine): an effect's unconditional switches are read from its shipped `.fx` (`shader_sources.effect_defines`). `BRDF_DISABLE_ENVMAP_REFLECTION` drops the sky reflection and `BRDF_DISABLE_SPEC_ON_ZERO_GLOSS` scales highlights and reflection by LinearStep(0, w, 1 - roughness), w read from `functions_pbr_lighting.fxh` (0.25), each only where that game's include handles the switch so. 1800 `prop_plant.fx` has both. CHECKED: both bush materials of processing_08 get them.
- FIXED (user report, processing_08 bushes pale blue, Material view): the hand-written texture switch table in `prp_fields` lacked `cPropNormalTex -> NORMAL_MAP_ENABLED`, so bush_01 (NORMAL_MAP_ENABLED 0) still got its normal map, and leaves facing away picked up the bright studio sky. The table is gone: `shader_sources.texture_switches` reads every `Texture2D x { define = SWITCH }` declaration from the shipped `.fx`, `.fxh` and `.fxm` (117 keeps them in `data/shaders/materials/*.fxm`): 1800 33 textures, 117 40. Measured on processing_08 (pale blue-white leaf pixels, tree crop): 2,159 before, 0 under the game's light now.
- FIXED (dark patches in the same bushes, game light): 1,783 near-black leaf pixels. `back_face_normal_mode` turned the normal of every non-model_pbr face toward the camera; the bush meshes' normals all point up (192/192 and 188/188 vertices, y > 0.9) and 1800 `prop_plant.fx` takes `isFrontFace` but never reads it (PROVEN: no `if (!isFrontFace)` in it or its includes), so the authored normal is what the game lights. The rule now comes from each effect's code and its includes (`shader_sources.back_face_turn`): `if (!isFrontFace)` turns it (1800 cloth, model_vertex_anim, particle; 117 cloth, model_vat2/3, particle_bindless), `&& flipBackFaceNormal` only with the flag (117 model_pbr.fxh), otherwise the authored normal; an effect with no readable source keeps the old camera-facing rule. Measured: 1,783 -> 31 dark leaf pixels.
- ADDED: `tools/audits/audit_readers.py` (+ `exe_classes.py`, `exe_readers.py`): every RTTI class, every function that loads a shipped name with its field offset and called read, the typed reads, and every `*Manager` name, from the installed exes. 1800: 22,427 classes, 10,403 readers, 248 manager names; 117: 26,899, 8,838, 223; about 20 s. Object-file readers: 22 CFG part readers (base FUR) and 10 feedback element readers (base JRX) in 1800; 16 CFG part readers in 117.
- TESTS: `test_audit_readers`, `test_plant_specular`, changes to `test_terrain_adapt`, `test_engine_lights`, `test_tools_smoke` (a submodule counts as an importable name), `test_material_motion` (back faces from the effect's code). Full suite 1,746 tests OK.

## B1 results: AdaptTerrainHeight (Anno 1800)

- SHIPPED (tags with value 1 / 0): Anno 1800 FILE 4,821 / 7,464; PARTICLE 1,074 / 4,727; LIGHT 564 / 1,327; CLOTH 28 / 256; COLLISION 30 / 71; PROPCONTAINER 1 / 1,850. Anno 117 FILE 22,318 / 66,715; MODEL 1,695 / 26,409; PARTICLE 3,517 / 9,206; LIGHT 1,906 / 4,777; DECAL 54 / 4,257; CLOTH 38 / 565; COLLISION 6 / 346 (+2 with 84).
- PROVEN (Anno1800.exe, four decoders, each re-read against the raw disassembly by a verifier): every owner that uses the tag applies the same step after its own Transformer list: y = World_GetTerrainHeight(x, z) - y_in + y, where y_in is the state y saved before the list. FILE `ZCR::vfunc11` `0x141ca0d00` (cfg +0x94); PARTICLE (ZCO cfg +0xD6) `sub_141cb5920`; CLOTH (ZDE cfg +0xB8) `ZDQ::vfunc11` `0x141c90dc0`; LIGHT (ZCM cfg +0xF2) `ZDC::vfunc13` `0x141ca1e40`; COLLISION (ZBG cfg +0x70) `ZCC::vfunc11` `0x141c94270`. Each runtime reads the byte through its config pointer (+0x10). The step is skipped when the byte is 0, when there is no terrain (holder +8, +0x80 null), or when state flag 0x1000000 is set. The terrain is sampled at the entry's own x, z after its Transformers; parent rotation and scale enter only through them. A FILE passes the adjusted state to its child.
- PROVEN: World_GetTerrainHeight `0x141dccf90`: a plane when terrain byte +0xA0 is set, else the island under the point (`sub_141dccad0`) in island-local coordinates (`Island_GetLocalHeight`); with no island, the float at `0x14550e26c`.
- PROVEN, NOT CONSUMED: PROPCONTAINER reads the tag into +0x90 (`0x141cbeaee`) but its runtime `ZBJ::vfunc11` never loads its config and `sub_141cbbcf0` calls no terrain function. Its +0x7f/+0x80 byte is the AllowYScale growth factor (`sub_141cc49c0`, `sub_141c60170`), not terrain. Its sink term is (max.y - min.y + [0x14550d5cc]) * (1 - f[+0x74]), a grow-in animation (D1). Whether code outside the container classes reads +0x90 is not excluded (whole-exe scan unfinished). **Confirmed/clarified 2026-12-29 (Job 151, animation-and-feedback.md): `sub_141cc49c0` = `0x141cc49c0`, `sub_141c60170` = `0x141c60170`; `+0x7f` is the target growth byte and `+0x80` the displayed one (`0x141cbcc50` copies at `0x141cbd1f5`); `0x141cbbcf0` applies `byte(+0x80)/255` to Y scale and height only (`0x141cbbe64`). The `f[+0x74]` term is the separate fade/grow-in animation.**
- PROVEN readers outside CFG files: `0x141f366e0` reads island PropGrid instances (+0x3c) and `0x141e03950` vegetation brush props (+0x58). Their consumers are not traced; they are not CFG data the viewer shows.
- FIXED: the app now applies the rule for Anno 1800 FILE, PARTICLE, LIGHT and CLOTH entries (now `terrain_adapt.stand`), in both the package walk and the light/particle walk. The viewer's terrain is flat at the root's ground height, so an entry keeps its own height offset from its parent, measured from the ground. An entry hung on a bone is left as placed (the engine adapts the bone pose every frame; logged). Anno 117 is not carried over.
- MEASURED (all 3,356 Anno 1800 CFGs with Files or the tag, walked as roots): 6,967 adapted entries, 93 move: 21 FILE (park_props_system_3x3_07 by 3-7 cm), 65 PARTICLE (monument_04_03 fires down 0.345 m onto the ground), 7 LIGHT (world-map clickable_moderate_02 down 0.143 m, airship platform posts up 2.4 cm). The others already stand on the root's ground.
- TESTS: `test_terrain_adapt` AdaptTerrainHeightTests (5: adapting FILE keeps its offset on the ground, flag 0 or missing keeps the parent height, PROPCONTAINER does not adapt, 117 not carried over, a root on its ground does not move).

## Flat ground and floating objects (2026-12-21)

User: "why grond and all things looks flat and not 3d".

- CAUSE (handwritten viewer code): every shadow lookup was pushed along the surface normal by `radius * 0.02` (4.3 cm on 1800 agriculture_colony01_01), with a typed bias, a typed polygon offset and one map over the whole scene. Shadows hung beside the feet, sacks and machines that cast them.
- PROVEN (functions_shadow.fxh, both games): the receiver is not moved. Bias = 0.0004 * (mean light-space size)^(1/3); hardware linear comparison; centre tap plus N - 1 table samples; model casters move along the light by `(1 - N.L)^3 * 7.5 * 0.05` (1800 plants 0.10, other props and cloth none); depth margin 10 (1800) or 20 (117) from shadow.fx. The 1800 sample table is written by `0x141ea0830`.
- NOW: `app/shadow_rules.py` reads all of these from the loaded game's shaders and Anno1800.exe; an unreadable number means no shadows and an NF report. The map is fitted to the part of the scene in view and redrawn when that part changes.
- SOLVED 2026-12-23 for Anno 1800: the map is divided as in the game (rendering-and-materials.md, "Sun shadow map of Anno 1800 in parts"); the trapezoids named here before are not used by it. SOLVED the same day for Anno 117, with its own rules and its own sample table (same file, "Sun shadow map of Anno 117 in parts"). The cloth receiver's own bias (cloth.fx:359) is not applied.
- CAUSE 2: the grass standing on ground decals was missing. PROVEN (Anno1800.exe): `sub_141c9cb80` loads `<cfg>_decal_detailNN.prp` (name `0x145202ad0`, NN = the decal's place + 1, `sub_141dff110`) for a Terrain decal with HasDetails and without DetailMeshEmpty; `sub_141c9d0f0` gives it the decal's position, rotation and uniform scale, without Extents; prop_decal_detail.fx stands it on the terrain.
- NOW: `app/decal_details_1800.py` places it, also on fields whose decal picture is the transparent placeholder. 871 CFGs with a CFG file ship 1,149 of these props. Shading follows prop_decal_detail.fx: cut out at cAlphaRef (it was alpha blended), albedo * vertex colour * 2, lit with the ground's normal.
- MEASURED: share of blades standing on their decal's colour key: 76 % over 58 decals in the plain decal frame (next best of 7 other orientations 52 %), and 76-81 % over 133 rotated decals. agriculture_colony01_01 itself is an outlier: its shipped grass matches its texture in no orientation.
- INFERRED: the instance colour the decal hands to its grass is neutral (white). Anno 117 ships only 2 such files; its grass is not covered.
- NOT A BUG: the small white square on that farm's ground is in the shipped texture (agriculture_colony_01_ground_diff_0.dds, about x 91-94, y 508-513).
- TESTS: `test_shadow_rules` (11), `test_decal_details_1800` (6); suite 1,817 OK. Rendered: 1800 agriculture_colony01_01, agriculture_colony01_11_field_03, institution_advanced_03; 117 chemical_tyrian_purple.
- MERGED (2026-12-23), was OPEN (depth look): 1800's cloud shadows, colour table and bloom and 117's ambient occlusion are entries in `rendering-and-materials.md`.

## Meshes nothing in the game places (2026-12-21)

User: "fix it.. find real manager for that reader", 1800 production_colony02_24_field_01/02.

- PROVEN (Anno1800.exe): the .rdm reader `0x144287560` (entry `0x144287460`) keeps a material list at +0x78; each entry (`0x144288f40`, 0x48 bytes) holds the name (+0), the texture path (+0x20) and a colour (+0x40), from the file record's +0, +4 and +8.
- PROVEN: the prop path (`0x141f06560` -> `0x142397ba0` -> `0x141f03c00`) uploads only "PropMeshVB" / "PropMeshIB"; particle meshes (`0x141eda5e0`) likewise. The one place found that reads the list, `0x141ed7cf0`, copies it into a new mesh and looks for names starting "ramp_". No code that loads a texture from it was found among the reader's callers and the consumers followed (INFERRED for the exe as a whole). Materials come from the .cfg or .prp, so the game does not draw a mesh neither names.
- CAUSE: no .cfg or .prp names these rose-field meshes, and our reader skipped the texture path in the mesh.
- NOW (viewer rule, not an engine rule): `app/mesh_own_material.py` takes the texture the mesh names and the settings of a shipped material that uses the same texture, first one whose mesh has the same vertex layout, then the nearest folder. A texture moved out of the artist's folder counts only if one shipped file has that name. The preview names the source. The Blender picture and "Open in Blender" use the same materials.
- MEASURED: 1,501 of 21,450 1800 meshes are named by nothing. 750 now take their textures from their own file (725 with a shipped material's settings, 25 with the texture alone); 269 are textured by name or folder as before; 482 stay white because they name no texture, one that did not ship, or one whose name fits several files. All 1,501 open. Anno 117: 1,457 such meshes, only 3 name a shipped texture; those 3 are textured.
- FIXED in review: the texture is matched however it is spelled (.psd, .tga, .dds, another folder); a .prp is found in any folder, not only near its mesh (sea_mine, baloonpole), also for another LOD; Export GLB uses the same materials (checked: texture, cut-out and double-sided flag are in the file).
- TESTS: `test_mesh_own_material` (10), `test_owner_prop_for_rdm` (4).

## White sheet under a building (2026-12-22)

User: "fix the ground..", 117 Food cheese.

- CAUSE: `package_glb.decal_spec` read only `cDiffuseOpacity`, which belongs to decal_terrain.fx (ShaderID 2). decal_pbr.fx (ShaderID 1) names it `cOpacity`; `_write_decal_glb` then overwrote the right alpha with 1. `food_cheese.cfg` ships a decal with cOpacity 0, DIFFUSE_ENABLED 0 and the white default texture.
- PROVEN, both games: decal_pbr.fx defines FORCE_ALPHA_BLEND. 1800 model_common.fxh:579 `psBase.Alpha = cOpacity`; 117 functions_pbr.fxh:238 `psBase.Alpha = materialParams.Opacity`, filled from cOpacity in model_base.fxh:59.
- PROVEN, both games: with DIFFUSE_ENABLED 0 the colour is a solid 0.5 grey, whatever texture is named (model_common.fxh, 117 :554, 1800 :361).
- MEASURED: cOpacity 0 on 338 of 4,124 ShaderID 1 decals in 117 and 29 of 3,273 in 1800; between 0 and 1 on 26 and 63. DIFFUSE_ENABLED 0 on 12 visible decals in each game. No shipped decal has both opacity fields.
- NOW: the alpha follows the decal's own field; a cOpacity 0 decal is left out and named in the package trace; an untextured decal is grey. ShaderID 2 height stamps are kept as before.
- NOT A BUG: the dairy's candle flames and lights have DAYNIGHT_TRANSFORM TimeSlice 2 (night). Its 208 hidden files are tools its workers do not hold in the shown sequence. `residence_tier02_02.cfg` is a plain box on a plane as shipped.
- TESTS: `test_decal_package` (3 new). Rendered: food_cheese, food_cheese_no_marsh, residence_tier02_02.

## Ground height (2026-12-22)

User: "possible to lower or higher adjust ground", 117 Field olives.

In both games an object keeps its height while the ground under it falls away; the foundation and the outer stairs are built for that. The app only knew ground at the object's own height, so those parts stuck in the floor. Addresses are those of the analysed exes. Rules: `app/terrain_adapt.py`.

Anno 1800:

- PROVEN: FILE, PARTICLE, CLOTH, LIGHT and COLLISION with `AdaptTerrainHeight`: B1 results above.
- PROVEN: `UNEVENTERRAIN_TRANSFORM` (runtime `0x141cca700`, reader `0x141cbf1f0`; 417 shipped uses: FILE 239, MODEL 170, PROPCONTAINER 7, PARTICLE 1) sets the height to the ground's at its place in the Transformer list; later steps add to it. The app ignored it before. It runs only with bit 0 of its `Flags` set (405 steps with 1, 6 with 5, 6 with 0) and not in the exempt state 0x1000000 (`0x141cca71d`), added 2026-12-24.
- PROVEN and built 2026-12-24: an OBJECTLINK_TRANSFORM (226 steps in 73 CFGs; reader `0x14f920a60`, lookup `0x141c90740`, apply `0x141cb28d0`) runs the UNEVENTERRAIN step of the MODEL it names, nothing else of it. 81 links in 19 CFGs name a model with that step, 20 name none. Code: `app/object_links_1800.py`.
- THE VIEWER'S OWN CHOICE, 2026-12-24: a building of an island slot (its asset's SlotType, 14 files: the river building production_colony02_23 and 13 mines) keeps the heights of its file. The game stands it in a river bed or a rock face, whose ground is not in its files; on a level floor the step above lifted the river 1.44 m out of its bed and moved wooden walls of the mines by up to 0.55 m. Code: `Terrain.slot`.
- PROVEN: a cloth with `ADJUST_TO_TERRAIN_HEIGHT` hangs from the ground by the Y of its own first ORIENTATION_TRANSFORM, negatives included (`0x141c91304` to `0x141c9132c` into clothConstant.z, `cloth.fx` AdaptClothToTerrainHeight).
- PROVEN: vertex weight `1 - red` with `VERTEX_COLORED_TERRAIN_ADAPTION`; `ABSOLUTE_TERRAIN_ADAPTION` lays the vertex 0.01 above the ground (read from `model_base.fxh`).
- PROVEN: a PROP with bit 0 of `<Flags>` set (32,465 of 52,224 shipped PROPs) stands at the ground plus its own Position.y, whatever its container adds: reader `0x141cba7b0` (+0x78), instance `0x141cbbc24`, height `0x141cbc937`, upload `0x141d83582`, `functions_prop.fxh` PRPF_ADAPT_TERRAIN_HEIGHT, `prop_simple_pbr.fx` AdaptPropToTerrainHeight. The upload skips it for a container in the exempt state 0x1000000 (`0x141cbd28a`). Anno 117 ships no PROPs.
- KEPT AS SHIPPED: two buildings hold flagged props in raised containers, which the rule takes to the ground: `airship_landing_platform` (cargo, 3.12 m down) and `powerplant` (barrels, 4.82 m down). PROVEN: the exempt state is a property of the placed game object, not of the CFG: `0x1410664a0` builds the draw flags and sets 0x1000000 from bit 3 of the object's byte +0x2A (`0x1410665e7`); nothing in `0x141c00000`-`0x141f20000` sets it. The constructor `0x1410640a0` leaves that bit alone; its writer is NOT FOUND. A CFG viewed alone has no such object, so the flagged props stand on the ground.
- NOT FOUND: the height a building itself is given on uneven ground.

Anno 117 (attacked by a second reader, corrections included):

- PROVEN: with `AdaptTerrainHeight` (FILE, MODEL, CLOTH, PARTICLE, LIGHT, COLLISION) y = ground + own Y + the Y of every FILE above (`0x1423240b0`, `0x1423248f0`), each Y from that entry's Transformer alone, without the rotation or scale of the entries above (`0x1423257a0`; a joint link starts the list over). It does not look at the steps' Conditions; that matters for 5 of 46,969 such entries (three files of mini_institution_01, governors_villa_02_skin_01_preview, food_beer), which stood 1.7 to 81 cm off before 2026-12-24.
- PROVEN and built 2026-12-24: an OBJECTLINK_TRANSFORM (48 steps in 27 CFGs; `0x1424c1930`, reader `0x14aa19fe0`, lookup `0x14aa17510`) stands an entry where the MODEL it names stands and runs that model's own steps again (`0x14a349c20`, kinds 0xe, 0x12, 0x13, 0x14); the target's AdaptTerrainHeight counts too (`0x1423248f0`, `0x1422aa970`). A target with n such links moves 1 + n steps a frame. Code: `app/object_links_117.py`.
- PROVEN: `DeformToTerrainHeight` on a MODEL or on any FILE above does the same to the MODEL (`0x1424b55c0`, `0x1424b30fa`); its vertices do not move again (`0x1424b3341`). A FILE, LIGHT or PARTICLE does not test it. A cloth below such a FILE takes the ground plus its own Y, held at 0 or more (`0x14231b8be`): entries above it are lost, so the banner_player_logo_06 cloths hang where their pole's scale does not put them. That is the shipped behaviour.
- PROVEN: vertex weight 1 where `VERTEX_COLORED_LOCAL_PIVOTS` is on and green is not 0, else `1 - blue` with `VERTEX_COLORED_TERRAIN_ADAPTION`, else 1 (`model_base.fxh` 620-642). The colour byte order rests on two shipped models (INFERRED).
- PROVEN: on land a building stands at the highest ground under its footprint (`0x1435278c0`), so ground above a building does not occur in the game. The control stops there (see "Ground slider limits").
- Decals: Terrain and Terrain-Baked lie on the ground, Vehicle and Projected do not follow it.

BUILT: a Ground slider under the 3D view (`app/ground_control.py`), shown for packages whose own parts reach below their height; its reach is that depth (`package_glb._ground_record`). The open view moves with the slider and nothing is put together again (`app/live_ground.py`, below). No slider where all of the model stands on the ground (117 `base_station_neutral_01`, a tin mine: all 72,408 corners): moving it would change nothing one can see.

MEASURED, all shipped CFGs at the normal ground height, before against after: 1800 7,927 scenes, 169 with a part moved by more than 1 cm, no part lost; 117 12,757 scenes, 178 with a part moved, no part lost. `field_olives` is rebuilt in about 0.8 s, `food_02` in about 0.5 s.

LIVE GROUND: on flat ground every height is `y0 + g * share`, share 1 for what stands on the ground, 0 for what keeps the object's height, the vertex weight for a material that adapts. The package carries the shares (node extra `groundShare`), the vertex programs add `g * share`; shadow, lamps, effects and overlays follow. People who walk between a floor and the ground need new paths: those packages are built again behind the open view (`ground["exact"]` False). MEASURED against a full rebuild, 0 corners apart: 117 base_station_neutral_01, heavy_glass, roman_tower_02, forum_01, basket_olive_01; 1800 heavy_07, processing_08. Also 0 apart: 117 roman_baths_01 and field_olives; 1800 food_02 from the first step on (at 0 ms its people still stand at the building's middle, which does not follow the ground: 7,677 corners for one millisecond). Where the ground and a person's own height are equal, `max(ground, y)` counts as its own height, so the person stays when the ground sinks.

## Water materials

model_water.fx (ShaderID 7), decoded for each game on its own from its shipped shader and exe.

- ADDED, both games: the water shows the scene behind it from a copy, bent by the surface (GetWaterRefraction: ratio 0.9, 0.25 of the depth fade, the flow map's alpha, eight depth taps at 5.5 texels). 1800 `model_water.fx:308-397`, 117 `:189-326`. The copy is taken at the first water part in far-to-near order: the game draws all decals before it, but here a decal has no ground under it to hide the water behind (the pavement of `irrigation_channel_short_05_duck` went under the water).
- ADDED, both games: the diffuse map, lit as the solid part over the water (1800 `:449-457`, 8 materials; 117 `:445-477`, 247 materials). It was dropped.
- ADDED, 117 only: `cAlphaBlendsOpaque`, `cOpaqueAlpha` and the flipbook (`functions_flipbook.fxh`, 200 materials, 195 of them with 80 frames). A flipbook switches the flow map off. 1800 declares none of these.
- FIXED, 117: absorption acts on each colour channel by itself.
- FIXED, 1800: the scatter colour is darkened at night, `max(cDayNight.x, 0.1)`.
- FIXED, both games: foam and its noise are laid out in the game's world X, which the package root mirrors; the foam map is read one mip sharper where there is a flow map.
- ADDED, 117: the ripples come from band 3 of the game's wave simulation (`app/water_ripples_117.py`, numbers from the exe, shaders and ambient file by `app/wave_settings_117.py`), with mips and anisotropic filtering, and the caustics read the same field (`model_water.fx:143-185`, `:291-323`). CAUSE of the "foil" look: 117 water sampled 1800's `waves_small_y.dds` with 117's strength; its slope variance is 3.7 to 4.0 where the real field has 0.003 (roman) and 0.005 (celtic).
- FIXED: `tangent_frame` had `-dSTdx.x` where 117 `model_common.fxh:429` has `-dSTdy.x` (the determinant), so a normal map's u direction flipped for some screen directions. Anno 1800 takes the tangents from the vertices (`model_glass.fx:141`); the viewer still derives them for both games.
- Reflections of the scene itself: see "Water mirrors buildings and people". UNKNOWN: the wind's angle (the game picks one at random for a session; the exe's starting value is used).
- ADDED, 1800 (`app/model_water_1800.py`): the local reflection box, 205 of 217 materials (`functions_pbr_lighting.fxh:104-125`, `functions.fxh:452-487`). It only bends the lookup into the ordinary sky cube; it stands at the model's origin (`model_common.fxh:200`), its offset in world axes. KEPT as shipped: food_colony01_01's box does not contain its water.
- ADDED, 1800: the detail map (`model_water.fx:496-507`), 11 materials, 4 of them with the empty placeholder.
- FIXED, 1800: the ripples' slopes are a texture with 6 mips (0x141d1623a) as in the game (`water_ocean.fx:852-888`, `app/water_gradients_1800.py`); the wave clock (0x141daa5da, 0x141daa5e2) and the wave, foam and noise paths (0x141d169a0, 0x141ec35b9, 0x141e6679a) are read from the exe.
- FIXED, 1800: the highlight uses the uncapped sun too (`functions_water.fxh:442-463`; 0x141c719f0 stores capped +0x6d4, uncapped +0x6ec); no point lights and no texture scroll on water (`model_water.fx:20`, `:202`); the reflection's roughness has no lower limit.
- MISSING, 1800 (the cloud shadows on the highlight are done since 2026-12-23): the random depth offset (`model_water.fx:406-411`).
- KEPT: no water is drawn around buildings (user's choice, 2026-12-20).

## Water mirrors buildings and people (2026-12-22)

User request.

Both games look the mirrored things up in the picture itself, each its own way. Shared code is only how a pass is
drawn (`gl_water_reflections.py`); a number NOT FOUND leaves the water with the sky.

Anno 1800 (`water_reflections_1800.py`), PROVEN in Anno1800.exe, checked by a second, independent reading:
- On only at Water quality 2, the highest (0x141e670d0). Half size: 0.5 in the instruction 0x141e78207, rounded with
  the 0.5 read at 0x14f98dcc4. Formats: 0x141e4b9e0.
- `model_water.fx` psScreenSpaceReflect marches 30 steps with the flat surface's mirror ray, `posteffect_ssr.fx` blurs
  across and down, the ripples shift the lookup (`GetScreenSpaceReflection`).
- SSRBlurY_TAA runs in every normal frame (0x141e4b7ca). The copy it reads moves by one texel in a cycle of four
  (counter 0x141c4173b). For a still view the blend's mean over the cycle is the mean of the four copies; the viewer
  takes that mean within one frame.

Anno 117 (`water_reflections_117.py`), PROVEN in the analysed copy, read from the installed exe by instruction bytes
(`exe_instructions.py`, shared with the waves):
- Object made in 0x142582be0: roughness limit 0.325, thickness 5.0, one ray per 2 x 2, blur off. Size shift 0 at
  lighting level 3 and up, 1 at level 2, none below (0x14a079c20). That this level is the graphics option Lighting is
  INFERRED. Ray-traced reflections switch it off.
- `ssr.fx`: AMD's hierarchical march through the nearest depths, hit check, colours no brighter than 5.
- VIEWER CHOICE: 8 directions averaged for rough water instead of one per frame piled up over frames.

Both: the games look into the frame before, the viewer into the same frame. What is not on the picture is not
mirrored, as in the games. NOT DONE: 117's march over the terrain, and marble and other smooth surfaces of 117 (only
water). The open sea of both games is not part of this: it mirrors by drawing the scene upside down (1800 pass 8; 117
'Model Reflection' 0x1422ac3f2 and its terrain, cloth and particle passes, `water_ocean.fx`), not decoded; the viewer
draws no sea. A second reading confirmed the 117 settings used here. That nothing else in Anno117.exe changes them
afterwards was checked near their code only.

Checked: mirrored heights of a test scene against the mirror law, both games; lake (1800) and roman_baths_01 (117)
with and without. MEASURED at 1900 x 935 (RTX 4090): 0.5 ms a frame (1800), 0.8 ms (117), only in views with water.

Found on the way: a 3D view whose size came before its canvas was on the screen skipped its first draw and stayed empty
when no animation played. `_on_expose` now asks for it.

## Ground slider limits (2026-12-22)

User: people float when the ground is raised, 117 perfumed oil.

- Cause: the slider let the ground rise above the building. People with `HeightAdaptationMode` 1 stand at ground + y,
  so those on a terrace (y 0.81) rose with it. Read again in `0x14339b8e0`: the rule has no exception for floors.
- PROVEN, highest (Anno117.exe, analysed copy): 0, the building stands on the highest ground (`0x1435278c0`).
- PROVEN, lowest: placing fails (`0x142fdd040`) when the ground at the footprint's four corners and middle
  (`0x143527d40`) differs by more than `Building/SteepnessMaxHeightDiff`; 0 or no value skips the test (`0x142fdd036`).
  24 of 1,189 assets with a Building block have a value: 3 (2), 5 (17), 7 (5). The others have no lowest ground.
- MEASURED for the perfumed oil building (5 x 4 tiles, no limit): 43 shipped Egyptian maps, 1,269,951 places where all
  its tiles have an island's area id (>= 0x2000) and lie above the water. Drop below the highest tile centre: median
  up to 0.125, 99% up to 0.69, largest 10.66. The foundation reaches 0.548; 1.56% of the places drop further. That the
  area ids are all the building land there is, is INFERRED; coasts, objects and streets were not taken out.
- Built: `ground_limits_117.py`. 117 slider: 0 at the top; at the bottom the asset's limit, else the foundation's depth.
  Checked: perfumed oil -0.55 to 0, cheese dairy -1.08 to 0, library_01 and theatre_01 -5 to 0.
- KEPT AS SHIPPED: with lowered ground the mode 1 people on a terrace sink with it, as the game's rule has it.
- NOT FOUND: the height of a building on uneven ground in Anno 1800. Its slider still goes both ways.
- Proven again on 2026-12-26 in `tools/Anno117.exe`; the addresses above belong to an older build. Highest: `0x143529200`
  takes the ground at the building's own place and then the maximum over all tiles of its footprint (`vmaxss`). Lowest:
  `0x142a7ab81` reads SteepnessMaxHeightDiff into +0x1a4 of the building; `0x142fde748` loads it, skips the test at 0 and
  fails when the difference of `0x143529680` (highest minus lowest of the five points) is greater.
- Rust: `Catalogue::falls`, `plays::Reach`, `Part::goes_with_ground`, `Stands` in `rust/app/src/model.rs`. What follows the
  ground with its vertices (`Material::follow`) is lowered there too; before, the Rust program left it at its height.
  Left out: parts on joints and cloths on joints, and the ground of a slot (Anno 1800). The Show effects still land at 0.

## The slider moved the whole object (2026-12-22)

User: "its moving everything", 117 pasture_wool.

- Cause: the wool pasture lies on the terrain completely (its CFG adapts the hut, the fences and the grass), so moving
  the ground moved all of it but the sheep. The slider was there because the depth counted parts that go with the
  ground, and because 7,470 of 35,418 triangles (animals and hidden parts) keep their height.
- Fixed: a depth is only what keeps its height. `_ground_record` leaves out parts and materials with share 1, and
  `ground_control.reach_of` takes the depth of the materials that keep their height at least at one corner (a weighted
  foundation counts, weighted grass with full weights does not). It uses the smaller of the two.
- Checked: pasture_wool no slider; unchanged for 117 perfumed oil, field_olives, roman_baths_01, heavy_glass and
  1800 heavy_07, processing_08.

## 117 terrain height adaption: MT_TERRAIN and placed parts (job 106, 2026-12-27, installed exe + shipped data)

All addresses are the installed `Anno117.exe` (`4FCB96B3...`, `< 0x1478ed000`); nothing at or above that limit was
read: such targets are called protected/UNKNOWN. Every address below was found again in the installed exe and checked
against its instruction bytes or the shipped files. Anno 1800 rules were not used for 117.

### 1. The rule in one line

A placed CFG part (FILE, LIGHT, PARTICLE, CLOTH, COLLISION, MODEL) whose config byte **`AdaptTerrainHeight`**
(`config+0x3c`) is non-zero, or a MODEL with **`DeformToTerrainHeight`**, has its scene transform record's Y set, every
time the record is built or walked, to

`y = height(world, record.x, record.z) + f[config+0x38 of this node] + f[config+0x38 of every FILE node above it]`

by `0x1423251e0` (PROVEN), unless the record's flags dword `+0x38` has bit `0x1000000` set
(`0x14232520c: f7 42 38 00 00 00 01` test, `0x142325213: 75 28` jne). `config+0x38` is the entry's own Y offset above
its parent (its Transformer, section 4), so a marked FILE/LIGHT/PARTICLE stays **raised by its own Y and by the Y of
the FILE entries above it** above the sampled ground (hence "floats" by its own offset above the ground at its XZ).
Materials with `ADJUST_TO_TERRAIN_HEIGHT` or `DeformToTerrainHeight` are additionally lowered per vertex by the
shipped vertex shader (section 4.4). Dummies/actors use a different, gameplay height query and `HeightAdaptationMode`
(section 6).

### 2. MT_TERRAIN: `rd3d::CTerrainManager` in the installed exe

- **Factory / constructor / vtable.** Common factory `0x1422b5600`, id `0x1b`: `0x1422b5a69 b9 40 0e 00 00`
  (`mov ecx,0xe40`), `mov edx,0x40`, call allocator at `0x1422b5a6e`, then call `0x1425f8930` at `0x1422b5a7f`
  (`e8 ac 2e 34 00`). Constructor `0x1425f8930` (2446 B, own name string `0x1455a1738`
  `rd3d::CTerrainManager::CTerrainManager`) stores **primary vtable `0x145595300`** at `0x1425f895b`
  (`48 8d 05 9e c9 f9 02`, `mov [rcx],rax` at `0x1425f8962`), secondary table **`0x145595270`** at `0x1425f8965`
  (`mov [rcx+0x20],rax` at `0x1425f896c`), the global pointer **`[0x1472e7248] = this`** at `0x1425f9057`
  (`48 89 35 ea e1 ce 04`), smoothing float `+0x160 = 1.0f` at `0x1425f9082`, `+0x158 = 1` at `0x1425f9077`.
  PROVEN.
- **Vtable slots `0x145595300` (29 slots, `slots 0x145595300`):** `+0` `0x1425f92c0`; `+0x18` `0x1425f9630`
  (terrain baking object, vtable `0x1455868c8`, stored at manager `+0x170`; old note); `+0x88` `0x1425faed0`;
  **`+0x90` `0x1425fb2d0` (frame walk)**; `+0x98` `0x1425fb5d0 -> 0x142601360`; `+0xa0` `0x1425fb640`;
  `+0xa8` `0x1425fba10 -> 0x14af51d70`; `+0xb0` `0x1425fbb40 -> 0x14af57650`; `+0xb8` `0x1425fbc90`;
  `+0xd8` `0x1425ffb70`; `+0xe0` `0x14252d480`. PROVEN.
- **Frame walk `0x1425fb2d0` (759 B, slot `+0x90`):** frees a vector (`this+8..+0x10`, calls `vt3` on non-null
  entries); when engine byte `[0x14746f0c8]+0x3c1 != 0` calls `0x1425fed70(this)` and, if `[this+0x5c0]` lies outside
  `[3/4*w[this+0x152], w[this+0x152]]`, smooths `f[this+0x160] = h(min(...,1),8)*0.1 + old*0.9`
  (`0x1425fb396`, constants 0.1 at `0x1463238f4`, 0.9 at `0x146323c28`, `h` = `0x1451db860`) — this is a terrain
  manager smoothing scalar, **not** the ground height; loops `this+0x318` objects, sends each `[obj+8]` to renderer
  `vtable+0x1a8` group `0x15` (`21`) and clears bit 0 of `[obj+8]+0x48`; then, if
  `Q = [[0x1472e7260]+0x20] != 0`, `W = [Q+0x60] != 0`, `b[W+0x16a] & 8` set, terrain-bake object
  `[[0x1472e7248]+0x170]` exists with byte `+0x155` and `+0x168` and `+0x1e8` non-zero and both qwords at `+0x220`
  non-zero, uploads two list ranges of `this+0x400` and `this+0x418` through `0x142600ee0(this, range)`
  (`0x1425fb4fb`, `0x1425fb571`), records counts in `w[this+0x594]` / `w[this+0x596]`, and clears both vectors.
  PROVEN.
- **`LoadMaterialSet` = `0x1425fda20`** (1518 B, signature string `0x1455a1340`; callers `0x1422e8760` at
  `0x1422e8885`, `0x14247c7b0` at `0x14247c971`, protected `0x14aa4d450` at `0x14aa4d526`). It normalizes the name,
  looks the cached `MaterialSet` up in `[0x1472e7248]+0x290` (`0x142336e80`), and is not part of the height path.
  PROVEN.
- **`rdgs::CTerrainManager::AddHeightAdjustmentDirtyRect` = `0x142d27800`** (1712 B, string `0x1456d7a50`,
  source file string `0x1456d7cf0` `GameSession\Manager\Session\TerrainManager.cpp`, line 2566 in its log call,
  log text `0x1456d7c18` "Terrain | Add dirty rect: {} {} {} {}" when byte `0x1472e66a0` != 0). This is the
  *gameplay*-session terrain manager, a different class from the render `rd3d::CTerrainManager`. It takes
  `arg1` = manager, `arg2` = int rect `{x0,y0,x1,y1}` at `+0/+4/+8/+0xc`: recursively splits a rect while either
  side > 30 cells (into two halves, calls itself), clamps to `[0, i[+0x1b4]) x [0, i[+0x1b8])`, and for each
  cell sets bit `(x & 31)` of dword `q[+0x108] + ((x >> 5) + y * i[+0x100]) * 4` when `x < i[+0xf8]` and
  `y < i[+0xfc]`; then emits 32x32-cell rect chunks (16 bytes each) into the vector at `+0x110..+0x120`.
  Only direct caller found: protected `0x14d4b0a50` (`0x14d4b0be2`), so who asks for the dirty rects and who
  consumes the bitmap/chunk vector is UNKNOWN. `HasHeightAdjustment Grid` (`0x1456d7bd8`, used at `0x142d21b91`
  in `0x142d21140`) is an editor/debug tool page (texts "Pick Pos:", "Height:", "Area:"), not the runtime path.
  PROVEN (layout/code) / UNKNOWN (caller/consumer).

### 3. Height query used by placed parts (`0x1423d9fa0`), and the gameplay query (`0x142d26880`)

**Render query `0x1423d9fa0`** (347 B; called by `0x1423251e0` at `0x142325221` with `r9b=1`):
`float ground = 0x1423d9fa0(W, x=xmm1, z=xmm2, use_mask=r9b)`, where **`W = [[0x1472e7260]+0x20]+0x60`** (the
session/world's terrain object; class name NOT established here, separate from `rd3d::CTerrainManager`). PROVEN:

- **Flat/tilted plane mode** if `b[W+0x16a] & 1` (`0x1423d9fa4 f6 81 6a 01 00 00 01`): returns
  `((x - w[W+0x164]/2) * f[W+0x160] - (z - w[W+0x166]/2) * f[W+0x15c]) * f[W+0x158]` (PROVEN, `0x1423d9fc6`..`0x1423da026`).
  Mode set by `0x1422e95d0`: sets `b[obj+0x16a] |= 1`, `f[+0x158]=xmm3`, `f[+0x15c]=0x1451dd3c0(xmm4)`,
  `f[+0x160]=0x1451dcec0(xmm4)`, calls `0x1423db120` (builds the plane texture with
  `((...)*f[+0x160] - (...)*f[+0x15c])*f[+0x158]*1/256 + 0.5`, 1/256 at `0x1463237c8`, 0.5 at `0x146323af0`)
  and also touches `[0x1472e7270]`. Object found through `arg1+0x1c0` list of type 0x1e or, for `arg2==-1`,
  `q[0x1472e7260]+0x28`, each with `+0x60` = the same kind of terrain object. PROVEN.
- **Page grid** (else): `page = 0x1423d9a50(W, x, z)` (132 B):
  requires `i[W+0xf8] != 0`; cell size 8 m: `ix = int(0.125*x)`, `iz = int(0.125*z)` (0.125 at `0x14632392c`,
  `0x1423d9a62..`), bounds `ix < u32[i[W+0xf0]]`, `iz < u32[i[W+0xf4]]`; `idx = b[i[W+0xf0]*iz + ix + q[W+0x100]]`;
  if `idx < (q[W+0xc8]-q[W+0xc0])>>3`, returns `q[q[W+0xc0] + idx*8]`, else 0. PROVEN.
- **Fallback:** no page at (x,z) -> returns **-12.0** (float `0x1463249b4` = `00 00 40 c1`, used at
  `0x1423da042`; also returned by `0x1423e5790` when `i[page+0x138]==0`, `0x1423e57cf`). PROVEN.
- **World mask weight:** `use_mask` (`r9b`) == 0 -> weight 0; `use_mask != 0` -> if `q[W+0x118]==0` weight 1.0,
  else weight = `1 - 0x14246d400(q[W+0x118], {x-0.5, z-0.5})` (0.5 at `0x146323af0`; `0x14246d400` 880 B samples a
  byte grid bilinearly: dims `i[map]`, `i[map+4]`, row stride `i[map+0x18]`, pointer `q[map+0x28]`, stored in
  16x16-cell blocks, row bytes 260, result = bilinear byte sum / 255). `0x1423251e0` always passes `r9b=1`
  (`0x14232521e 41 b1 01`). PROVEN. The loader of `W+0x118` and the meaning of the mask are UNKNOWN; INFERRED
  it is a vegetation/drained-mask multiplier like the shader's `SampleVegetateMask` (which multiplies coarse
  displacement by `1 - drained` under `GCF_ALBION_SESSION`, functions_terrain.fxh:380-394).
- **Page sample `0x1423e5790(page, u, v, weight)`** (1413 B; called at `0x1423da0da`):
  - page coordinates: `u = x*f[page+0x5c] + z*f[page+0x60] + f[page+0x64]`,
    `v = x*f[page+0x68] + z*f[page+0x6c] + f[page+0x70]` (affine xz -> page uv, `0x1423da0b1..0x1423da0da`). PROVEN.
  - if `i[page+0x138]==0` returns -12. Grid dims `i[page+0x130]` (w), `i[page+0x134]` (h). Sample spacing is
    **0.5 page units**: `ix = trunc(u*2)`, `iz = trunc(v*2)` clamped to `[0,w-1]`/`[0,h-1]`; four corners
    `ix/ix+1`, `iz/iz+1` clamped to `w-1`/`h-1` (`0x1423e584c..`), bilinear fractions from `u*2 - floor(u*2)`,
    `v*2 - floor(v*2)` (`0x1423e5add`). PROVEN.
  - height values: signed 16-bit at `q[page+0x140]`, index `w*iz + ix`, value = `i16 * 0.00390625` (**1/256**,
    constant at `0x1463237c8`, `0x1423e5b1d..`), bilinear weighted. PROVEN.
  - validity: `0x1423e6420(page, packed_half_index)` (94 B) tests bit `((arg2>>3) & 31)` in dword
    `q[page+0x1c0] + ((arg2>>8) + (arg2>>35)*i[page+0x1b8])*4`, with bounds `(arg2>>3) < i[page+0x1b0]` and
    `(arg2>>35) < i[page+0x1b4]`; a corner whose bit is 0 is skipped, remaining weights renormalised by their
    sum; if the sum is 0 the result is 0 (`0x1423e5b6e vdivss`). PROVEN.
  - optional coarse displacement: when `weight > 0` and `i[page+0x160] != 0` (`0x1423e5b74..0x1423e5b86`),
    samples byte grid `q[page+0x168]` with stride `i[page+0x158]` at the same four corners, each
    `(byte/255)*2 - 1` (255 at `0x146324540`), bilinear weighted and multiplied by `clamp(weight,0,1)`, and adds
    it to the height (`0x1423e5c25..`). PROVEN.
- **Constants** (bytes): 0.125 `0x14632392c` `00 00 00 3e`; 1/256 `0x1463237c8` `00 00 80 3b`; -12.0
  `0x1463249b4` `00 00 40 c1`; 0.5 `0x146323af0`; 255.0 `0x146324540`.
- **Gameplay query `0x142d26880`** (521 B; used by dummies/actors, arrows and building floors, not by the
  render CFG-part path): `0x142d26880(world, out{h:f,valid:b at +4}, xz, flags:dword, handle:u16)`. Requires
  `q[world+0xe0]` (heightmap); bounds `0 <= x,z < size/2` (`i[q[world+0xe0]]`, `+8`); if `flags & 1`
  (`0x142d2691f`) calls `0x1438c4690(heightmap,x,z)` (float sample), else rounds x/z to ints clamped to
  `size-3` and calls `0x1438e75b0(heightmap,ix,iz)` -> `i16 * 0.0078125` (1/128, `0x1463237f4`); then
  `0x142d289d0((world,0,pos,flags,u16(handle),0))` (building `MeshHeightmap`, flags bits 8/9 tested at
  `0x142d28c14..0x142d28c38`, sampler `0x1433a0520`) and `0x142d29050(world,pos,flags)` (post-adjust bits
  10..13; returns y); invalid sets `b[out+4]=0` (`0x142d26a60`). PROVEN (and `feedback-actors-timing.md`
  §19.2). `0x143529200`/`0x143529680` (highest/lowest ground over a building footprint) belong to placement
  code only, not to this path (existing note, arrow-flight.md).

### 4. Config fields, flags and the shipped vertex shader

#### 4.1 `AdaptTerrainHeight` = config `+0x3c` (byte)
- Tag string `0x145569d48`, length 0x12. Installed tag sites (tool `tag AdaptTerrainHeight`):
  1. **`0x14a4b65ef` in protected `0x14a4b6580`**, arg1+0x3c, reader `0x140400350` — the common base CFG-part
     reader (at/above `0x1478ed000`: internals UNKNOWN; only the tag site and public thunk are visible).
  2. `0x142425590` in `0x1424254c0`, arg1+0x58 (prop-set descriptor, section 5.3).
  3. `0x1424a73e0` in `0x1424a7250`, arg2+0x3c (prop-like instance record, section 5.3).
- Public thunk **`0x142325f30`** (182 B) just gates to protected `0x14a4b6580(arg1,arg2)`. Visible callers:
  `0x14232d3b0` (FILE config reader) at `0x14232d3c0`; `0x1423311c0` (LIGHT) at `0x1423311ed`;
  `0x1424c7070` (PARTICLE) at `0x1424c7094`; `0x14231e740` (COLLISION) at `0x14231e767`; protected
  `0x14a4b2540` at `0x14a4b255a` (called by CLOTH `0x14231d090`, MODEL `0x1424be5c0`, DECAL `0x14232afa0`).
  All these config readers return 0 if the base reader fails. PROVEN.
- Base constructor/defaults `0x142325ef0` (FILE config class ctor family) writes `i[+0x38]=0` (`0x142325f0f`),
  `w[+0x3c]=0` (`0x142325f12`); `0x14232d270` repeats it for FILE (`0x14232d297`, `0x14232d29a`). PROVEN.
- `DeformToTerrainHeight` (string `0x14556a2b8`) is read directly:
  - FILE config reader `0x14232d3b0` stores it at **FILE config `+0x8c`** (`0x14232d427` tag, `0x14232d447`
    `0x140400350(arg2,&name,arg1+0x8c,0)`). PROVEN.
  - MODEL config reader `0x1424be5c0` reads it into a local and packs it into **MODEL config `+0x192` bit 5**
    (`0x1424be721` tag, `0x1424be741` read, `0x1424be780` bit packing: bit0 = AABB present, bit1 =
    IgnoreRuinState, bit3 = IsBoneLinkAnchor, bit5 = DeformToTerrainHeight; mask `& 0xd5` clears 1,3,5).
    PROVEN.
- **MODEL `+0x192` bit 4 (`0x10`)** is not a tag field: node update `0x1424bff10` clears it at `0x1424c0480` and
  sets it at `0x1424c04b4` when any child node in `node+0x40..+0x48` has `b[child+0x75] & 1`. It is passed as
  the `force` argument of `0x142325a20` from the MODEL draw test and from the particle-on-MODEL branch; its
  meaning is UNKNOWN (INFERRED: a child that is figure/skeleton-bound). PROVEN (writer/site), UNKNOWN (meaning).

#### 4.2 Own Y offset = config `+0x38` (float)
- `0x142325a20` and `0x1422abaa0` read `f[config+0x38]` as the node's own Y above its parent; default 0
  (`0x142325f0f`). The config class slot 11 (`+0x58`, table `0x14556bf18`) = `0x1423268c0 -> 0x142326ca0` is a
  86-byte thunk to protected `0x14a4c2180(arg1, xmm1, xmm2, xmm3)` which writes `arg1+0x38` (float) and returns
  it; also called directly from config class slot 5 (`0x14232d550 -> 0x14a4c2180(arg1)` at `0x14232d565`) and
  from `0x1423242e0 -> 0x14a4c2180` (`0x1423242e9`). The exact arithmetic inside `0x14a4c2180` is protected
  (UNKNOWN); INFERRED from its role and the old proof it computes the entry's own Y from its Transformer list
  (same as `links::measured_height` / `package_glb.measured_height`: every ORIENTATION_TRANSFORM regardless of
  conditions, plain translation, 0 if a joint/link step is present).

#### 4.3 Exemption bits
- Node runtime guard: record flags dword at **`record+0x38`** bit **`0x1000000`** skips `0x1423251e0`
  (`0x14232520c f7 42 38 00 00 00 01`; `0x142325213 75 28`). PROVEN.
- Shader side (shipped): `model_common.fxh:174-185`: `adjustToTerrainHeight = MATERIAL_CONSTANT(ModelCommon,
  ADJUST_TO_TERRAIN_HEIGHT) || GetDeformToTerrainHeight(instanceData) > 0`, skipped when
  `GetNoTerrainAdapt(instanceData)`. `functions_model.fxh`: `GetDeformToTerrainHeight` = `(instanceData.Data.x
  >> 1) & 1`; `GetNoTerrainAdapt` = `(instanceData.Data.y >> 7) & 1`; `GetObjectPosWS_Y` = `(float)(Data.y >>
  17) / 256 - 4` (7.8 fixed point, clamp [-4,124); comments say packed by `CModelConfig::BuildInstanceData()`).
  PROVEN (shipped shader). Which exe function packs `Data.x`/`Data.y` is not traced here (UNKNOWN; the comment
  names `CModelConfig::BuildInstanceData`).

#### 4.4 Vertex-coloured / absolute adaption (shipped `data/shaders/...` of 117)
Files extracted from `shaders.rda` (scratch): `include/model_base.fxh`, `include/model_common.fxh`,
`include/functions_terrain.fxh`, `include/functions_model.fxh`, `include/constants_model.fxh`.
- Material switches (`.fxm` classes / `model_common.fxm`): `ADJUST_TO_TERRAIN_HEIGHT` bool=false (ModelCommon,
  Cloth, LowPoly); `VERTEX_COLORED_TERRAIN_ADAPTION`, `VERTEX_COLORED_LOCAL_PIVOTS`, `ABSOLUTE_TERRAIN_ADAPTION`,
  `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION` bool=false (ModelCommon, CutOut); `cAlignToTerrainNormal`
  bool=false; `cAdjustToTerrainHeight` (shader constant name string `0x145583df0`, bound in `0x142413590`,
  `0x142416370`, `0x142417a50`, `0x1424b2f50`, `0x1425ec520`). PROVEN (shipped data / string sites).
- `model_common.fxh:174-195`: when adjusting, `objectPosWS_Y = GetObjectPosWS_Y(instanceData)` (except spline
  rendering: `currPositionWS.y - input.Position.y`), then `AdaptModelToTerrainHeightNormal` on current and last
  position/normal; optional `cAlignToTerrainNormal`.
- `model_base.fxh:621-680`: **intensity** `GetTerrainAdaptIntensity(input)`: if `VERTEX_COLOR_ENABLED &&
  VERTEX_COLORED_LOCAL_PIVOTS` and `input.Color.g != 0` -> 1.0 (local pivot); else if `VERTEX_COLOR_ENABLED &&
  VERTEX_COLORED_TERRAIN_ADAPTION` -> `1.0 - input.Color.b`; else 1.0. **sample XZ**: with
  `VERTEX_COLORED_LOCAL_PIVOTS`, `GetTerrainAdaptSamplePosWS` unpacks `localPivotOS_XZ =
  UnpackLocalPivot(vertexPosOS, input.Color)` and transforms `(pivot.x, vertexPosOS.y, pivot.y)` by worldMtx;
  else uses vertexPosWS. `absolute = true` iff `ABSOLUTE_TERRAIN_ADAPTION`; `respectDisplMapping = true`.
- `functions_terrain.fxh:854-865` `AdaptToTerrainHeight(posWS, objectPosY, adaptIntensity, absoluteHeight,
  respectCoarseDispl)`: if absolute -> `newY = SampleTerrainHeightMap(posWS, respectCoarseDispl) + 0.01`; else
  `AdjustToTerrainHeight` (`:537-546`) -> `h = SampleTerrainHeightMap(posWS, ...); dy = h - objectPosWS_Y;
  newY = posWS.y + dy`; finally `newY = lerp(posWS.y, newY, adaptIntensity)`. **The absolute lift is 0.01 m**
  (in `AdaptToTerrainHeight`, not in `model_base.fxh`); relative adaption cancels the model's world Y offset
  (`objectPosWS_Y`) so a vertex lands at `ground + local y` scaled by weight.
- `functions_terrain.fxh:310-394`: GPU height sampling: `UnpackTerrainHeightSample(float2 h)` = `(h.x*256 -
  128) + (h.y*4 - 2)` (BC5: approximate + fine error; comment: encoding in `CSessionTerrain::EncodeHeightTexBlock`);
  `SampleTerrainHeightMapEx` samples `cTerrainHeightTex` with `(positionWS.xz + 0.5/COARSE_HEIGHT_MAP_RESOLUTION)
  * cTerrainSize.zw` linear clamp; `SampleTerrainHeightMap` returns 0 if `!cTerrainHeightTexIsValid`, else adds
  coarse displacement `lerp(GROUND_MAT_REF_DISPLACEMENT_MIN, MAX, cTerrainCoarseDisplTex)` (multiplied by
  `1 - SampleVegetateMask` under `GCF_ALBION_SESSION`). PROVEN (shipped shader).
- Skin/normal alignment etc. not part of height (`AdaptModelToTerrainNormal`, `:685-740`).

### 5. Shared runtime helpers and each owner in the installed exe

#### 5.1 Shared helpers
- **`0x142325a20(node, force)`** (168 B; bytes `0x142325a20 40 53 48 83 ec 40 48 8b 41 10 48 8b d9 80 78 3c 00
  75 0e 84 d2 75 0a ...`): if `b[cfg+0x3c]==0 && force==0` returns 0; else starts with `f[cfg+0x38]` and adds
  `0x1422abaa0(parentNode)` while the parent scene node exists and its `vt1() == 1` (FILE node; slot 1 of
  0x14556bfb0 = `0x1403d4d80`: `b8 01 00 00 00 c3`, returns 1). Returns the summed Y offset. PROVEN.
- **`0x1422abaa0(node)`** (98 B): `f[node.cfg+0x38]` + recursively `0x1422abaa0(parent)` if parent exists and
  parent's `vt1()==1`. PROVEN. **`0x1422aba40(node)`** (93 B): OR of `b[node.cfg+0x8c]` (FILE
  DeformToTerrainHeight) along the same FILE-parent chain. PROVEN.
- **`0x1423251e0(node, record, y_offset)`** (107 B; bytes `0x1423251e0 40 53 48 83 ec 30 48 8b 05 73 20 fc 04
  48 8b da ...`): if `[[0x1472e7260]+0x20] != 0` and `[..+0x60] != 0` and `(i[record+0x38] & 0x1000000)==0`
  then `x=f[record]`, `z=f[record+8]`, `r9b=1`, `h = 0x1423d9fa0(world,x,z)` (`0x142325221`), `f[record+4] =
  h + y_offset` (`0x142325226 vaddss`, `0x14232522a vmovss [rbx+4]`), returns 1; else leaves record.y, returns 0.
  PROVEN.
- **`0x142325250(node, record, y_offset)`** (98 B): identical body **without** the `0x1000000` test; always
  `h = 0x1423d9fa0(world,x,z)` with `r9b=1` at `0x142325285..0x142325288`, `record.y = h + offset`. PROVEN.
- `0x142325120(node, record, 0, visible)` (187 B) is the visibility/condition test called with `0x1423251e0`
  (`record+0x40` condition mask etc.), not height.

#### 5.2 Per-owner table (installed readers and runtime sites)

| owner | config reader (table slot) | reads `config+0x3c` at | applies height at | notes |
|---|---|---|---|---|
| FILE | `0x14232d3b0` (`0x14556bf50` = slot 7 of `0x14556bf18`; also `DeformToTerrainHeight` -> `+0x8c` at `0x14232d447`) | `0x14232c927` (`80 7f 3c 00` je) in `0x14232c850`; `0x14232d005` (`80 7b 3c 00` je at `0x14232d009`) in `0x14232cf50` | `0x1423251e0` at `0x14232c9b8` (slot +0x40, table `0x14556bff0`) and `0x14232d090` (slot +0xc0, table `0x14556c070`) | vtable `0x14556bfb0`; offset = f[cfg+0x38] + parent FILE sums (inline + `0x1422abaa0`), calls `0x1423251e0(node, record, sum)`; then sets record draw flags and passes record to nested node `[node+0x30]` vtable+0x40 |
| LIGHT | `0x1423311c0` (`0x14556c3f8` = slot 7 of `0x14556c3c0`) | `0x14232f969` (`80 7d 3c 00`, je +0x16) in update `0x14232f890` | `0x1423251e0` at `0x14232f980`, offset = `0x142325a20(node,0)` at `0x14232f974` | PROVEN; offset includes parent FILE chain via `0x142325a20` |
| PARTICLE | `0x1424c7070` (`0x145590798` = slot 7 of `0x145590760`) | (a) host config in `0x1424c2a80`: `0x1424c2adc` (`80 7e 3c 00`, host type 2 MODEL) / `0x1424c2b0c` (`80 7d 3c 00`, host type 1 FILE); (b) own config in `0x1424c65b0`: `0x1424c67a8` (`41 80 7e 3c 00`) | (a) `0x1423251e0` at `0x1424c2b23` (slot +0xe8, table `0x145590be8`, vtable `0x145590b00`); (b) `0x1423251e0` at `0x1424c67bb` (called from `0x1424c52e0` at `0x1424c534c`) | (a) checks host node `q[node+0x20]` type 1 FILE or 2 MODEL; MODEL passes force = (cfg+0x192>>4)&1; offset `0x142325a20(host, force)`; (b) own tag, offset `0x142325a20(node,0)` |
| CLOTH | `0x14231d090` (calls `0x14a4b2540` -> `0x142325f30`) | `0x14231c71d` (`40 38 68 3c` cmp byte [rax+0x3c],bpl; bpl=0; `je` at `0x14231c721`) in `0x14231c680` | `0x1423251e0` at `0x14231c734`, offset `0x142325a20(node,0)` at `0x14231c728` | callback reached from `0x14231ab10` / `0x14231cbf0`; shader cloth rule (AdaptClothToTerrainHeight) is separate old note, not re-decoded here |
| COLLISION | `0x14231e740` (calls `0x142325f30` at `0x14231e767`) | `0x14231e15b` (`80 78 3c 00`) in `0x14231e0d0` (vtable `0x14556c700` slot +0x40, table `0x14556c740`) | `0x1423251e0` at `0x14231e1e3` | offset = f[cfg+0x38] + parent FILE chain inline, PROVEN |
| MODEL | `0x1424be5c0` (`0x145591140`; `DeformToTerrainHeight` -> `+0x192` bit5 at `0x1424be780`; bit4 dynamic at `0x1424c0480`/`0x1424c04b4`) | `0x1424b4223` (`80 78 3c 00` je at `0x1424b4227`) in draw test `0x1424b4110`; also `0x1424b7c46`/`0x1424b7c77`/... in `0x1424b76f0` (8 records) | draw test (only when `q[node+0x38]==0`): if cfg+0x3c !=0 -> `0x142325a20(node, (cfg+0x192>>4)&1)` at `0x1424b422c`, `0x1423251e0` at `0x1424b4245`; then if `0x1424b6710(node)` -> `0x142325a20(node,1)` at `0x1424b425b`, `0x1423251e0` at `0x1424b4274`; instance builder `0x1424b76f0`: when `q[node+0x38]==0` computes 8 records itself, else uses `0x1423ce520(&rec, q[node+0x38], &rec)` 8 times; for each when cfg+0x3c: **`0x142325250`** (8 calls `0x1424b7c51`..`0x1424b7da8`), then `0x14227f070` packs; `0x1424ae200` also calls `0x142325250` 8 times (`0x1424ae608`..`0x1424ae75f`) | `0x1424b6710` (151 B) = `b[cfg+0x192] & 0x20` (MODEL DeformToTerrainHeight) OR `0x1422aba40(parent)` (FILE ancestor `+0x8c`): forces `0x142325a20(node,1)` so a deform model is stood even with `cfg+0x3c==0`. `0x1424b4110` is called from `0x1424b45f0` and `0x1424bd290`. |
| DECAL | `0x14232afa0` (`0x14556bd78`; calls `0x14a4b2540`) | no runtime read of `+0x3c` found in the installed scan | — | config byte gets the tag, but consumer not found (UNKNOWN); ground decals are laid on ground separately |
| PROP (scatter) | `0x1424254c0` (prop-set entry) / `0x1424a7250` (instance record) | `0x142425590` (`arg1+0x58`) / `0x1424a73e0` (`arg2+0x3c`) | consumers not reached: `0x1424255f0` prop-set loader (called from `0x142425820`, `0x14243cce0`), record reader `0x14249f970` called only from protected `0x14aa7a9c0` | 117 ships no PROPs (old note); `0x1424254c0` fields: FileName +0, GroundType +0x28, Probability +0x4c, Min/MaxScaleFactor +0x50/+0x54, AdaptTerrainHeight +0x58, Vegetate +0x59; `0x1424a7250`: Index +0, Position +4, Rotation +0x10, Scale +0x20, Color +0x2c, AdaptTerrainHeight +0x3c. UNKNOWN consumers |

All `0x1423251e0` calls above pass `record` = the scene transform record (`+0` x, `+4` y, `+8` z, `+0x2c` colour/
alpha dword, `+0x38` flags, `+0x40` condition mask, `+0x44` draw flags; proven by their uses).

### 6. `HeightAdaptationMode` (dummies/actors, gameplay query — distinct from placed parts)

Re-checked in the installed exe (existing detail: `docs/shared/engine/feedback-actors-timing.md` §14 and §19.2):
- `.fc` Dummy reader `0x14456d6b0`: reads `HeightAdaptationMode` string `0x1457c5188` at `0x14456d808` through
  `0x1427a0490` into dummy `+0x38` (word). `Position` -> +8 (3 floats), `Orientation` +0x14 (quat), `Extents`
  +0x24, `RotationY`/`Direction` +0x44, `Transformer` +0x30 (wrapper `0x15214d1b0`). PROVEN.
- Apply `0x14339d130` (1268 B): modes 0 object y + local y; 1 ground + local y; 2 max/ground or building floor
  + local y; 3 max(ground, object y + local y); 4 transformer flags 8 (pivot callback protected `0x150c5c6d0`,
  UNKNOWN; falls to mode 1 without transformer). Query for modes 1/3: flags `0x145725654` =
  `81 00 00 00` (0x81, no building-floor bits); mode 2: flags `0x145725658` = `bf 03 00 00` (0x3bf, bits 8,9
  set), both passed to `0x142d29050` via `0x142d26880` (`lea r9,[...]` at `0x14339d513` for mode 1); invalid
  height -> 0.0. PROVEN.
- RenderFlags bit 0 (config `+0xa0 & 1`, getter `0x143c2ebc0`; actor byte `+0x60`) forces mode 0. PROVEN.
- Building height for placement: `0x143529200` highest ground over footprint, `0x143529680` highest-lowest of
  five points (existing note, not re-decoded here); not used by placed-part adaption.

### 7. Viewer today (read-only) and gaps

- **Rust `rust/files/src/parts.rs`**: `stood` (`:1069-1095`) applies 117 `AdaptTerrainHeight` to MODEL,
  CLOTH and `Kind::Prop` entries (used for FILE, LIGHT and PARTICLE), setting `place.y = ground + lift + own`
  with `own = links::measured_height(entry)` (`links.rs:157-176`, analogous to `config+0x38`) and `lift`
  accumulated per FILE entry in `child_file` (`:1347-1364`, `ground.lift += own_height(entry)`), and
  `DeformToTerrainHeight` on MODEL (`DEFORMS`, `parts.rs:1480`; `ground.deforms` for FILE ancestors). CLOTH with
  `ground.deforms` hangs from `ground + max(own,0)`. `above_ground` (`:1098-1116`) returns 0 for a following 117
  part. `Stands::lowers` (`rust/files/src/ground.rs:68-83`) lowers vertices for materials with `Follow` (three
  flags `is_absolute`, `is_weighted`, `has_pivots`; weights 1-blue / green pivot rule in `Follow::weight`).
  `ground_lift` for 117 is read from `functions_terrain.fxh` (`newY=SampleTerrainHeightMap(posWS,
  respectCoarseDispl)+`) in `rust/files/src/shaders.rs:584-591` -> 0.01.
  **Gaps:** (a) ground is flat `wish.ground` for every part — no `0x1423d9fa0` height-map sample at each node's
  x/z, no page grid, bilinear, validity mask, coarse displacement, or plane mode; (b, CLOSED: right as it is, section 9) raised adapted parts get
  `above_ground = 0`, so the engine's relative vertex rule cancelling the part's world-Y offset (`objectPosY` =
  placed y) is not applied when `own + lift != 0`; (c) record flag `0x1000000` exemption (`0x1423251e0`) is not
  checked (accepted as not set by shipped files); (d) PARTICLE host-driven branch (`0x1424c2a80`: host FILE/MODEL
  config+0x3c, force bit4) is not modeled — Rust checks only the particle entry's own `adaptterrainheight`; (e)
  MODEL `+0x192` bit4 force and the 8-entity record path (`0x1424b76f0`/`0x142325250`) are not modeled; (f) parts
  on joints are left at placed height (`stood` early return, both games); (g) local-pivot XZ sampling is not used
  (flat ground makes XZ irrelevant, but `GetTerrainAdaptSamplePosWS` would differ on slopes); (h) collision
  entries are not in the Rust part walk.
- **Python `app/terrain_adapt.py`**: twin of the above (`ADAPTING_OWNERS["117"] = FILE, MODEL, PARTICLE, CLOTH,
  LIGHT, COLLISION` `:57-60`; `stand` `:99-118`; `material_mode` flags `:149-159`; `vertex_weights` `:162-176`;
  `moved_points` `:196-220`; `stand_on_ground` `:233-281`; `package_glb.stood` `:551-566`). **Gaps:** same flat
  ground and `above_ground` choice; **`absolute_lift("117")` (`:179-184`) searches 1800's file/pattern
  (`model_base.fxh` "SampleTerrainHeightMap(vertexPosWS)+"), which is not in 117's `model_base.fxh`** (the +0.01
  is in `functions_terrain.fxh:860`), so `ABSOLUTE_TERRAIN_ADAPTION` materials of 117 are left unmoved or
  reported NOT FOUND; local pivots XZ not moved; collision/particle host branches as above.
- **People (`HeightAdaptationMode`)**: both viewers implement modes 0-3 and 4 as on-ground on flat ground
  (`app/feedback_spawn_117.py:71-86`; `rust/files/src/people/mod.rs:314-329`, RenderFlags bit 0 handled at
  `mod.rs:265`; document reader `height_mode` `document.rs:275`). Rust comment cites old address `0x14339b8e0`
  (installed apply is `0x14339d130`). Mode 4 transformer pivot (flags 1/8) is not modeled; building floor
  (`MeshHeightmap`) exists in Python (`building_floor_117.py`) and Rust floor hook but both use flat ground for
  the ground term.
- **Engine behaviour vs viewer on the reported symptom:** a marked FILE/LIGHT/PARTICLE is *supposed* to sit at
  `ground(x,z) + own Y + FILE-above Y` (so a raised entry stays raised by its own Y); the viewer matches this
  only on flat ground at the slider height and only for entries whose own tag is set (plus particle host branch
  missing). Additionally the engine's vertex rule for materials with `ADJUST_TO_TERRAIN_HEIGHT` /
  `DeformToTerrainHeight` lowers vertices by `objectPosY - ground`; the viewer's `above_ground = 0` for following
  117 parts matches only when the placed offset is 0 or when the exact `ModelInstanceData.Data.y` packing
  (`GetObjectPosWS_Y`) gives ground (packing writer UNKNOWN).

### 8. Stale addresses and remaining UNKNOWNs

- **Stale old-build numbers, re-found:** old vtable `0x145590a40` is now other data (bytes `f0 4b 39 40 01 00
  00 00 ...`, slot0 `0x140394bf0`, slot3 `0x1424c2f80`, used at 0 places); installed vtable `0x145595300`.
  Old ctor `0x1425f77e0` lies in `0x1425f67e0` (4376 B; `rd3d::CStatisticsManager` benchmark writer,
  `[0x1472e72d8]`, called from `0x1422f1340`), not the terrain ctor; installed terrain ctor `0x1425f8930`.
  Old "`+0x90` candidate" `0x1425fa180` lies in `0x1425f9630` (3306 B; MT_TERRAIN slot `+0x18` at table
  `0x145595318`); installed frame walk `0x1425fb2d0`. Old `LoadMaterialSet 0x1425fb200` lies in
  `0x1425faed0` (1015 B; slot `+0x88`, bake param builder "GroundTex"/"BaseNormTex"/"VolatileData"); installed
  `LoadMaterialSet` is `0x1425fda20`. Old height query notes `0x1423240b0`/`0x1423248f0` are now
  `0x1423240a0` (vtable) and `0x142324840` (quaternion/scale transform math), not the height query; installed
  placed-part path is `0x1423251e0`/`0x142325250` -> `0x1423d9fa0` (and dummy path `0x142d26880`).
- **UNKNOWN / protected (>= `0x1478ed000`):** internals of base config reader `0x14a4b6580` (only tag table
  output: tag `0x145569d48`, site `0x14a4b65ef`, field `arg1+0x3c`, writer `0x140400350`), base reader
  `0x14a4b2540`, config-Y writer `0x14a4c2180`, caller `0x14d4b0a50` of `AddHeightAdjustmentDirtyRect`, prop-record
  consumer `0x14aa7a9c0`, prop-set/record consumers of `0x1424254c0`/`0x1424a7250`.
- **UNKNOWN (plain code not traced in this job):** loader of the terrain page vector `W+0xc0/+0xc8`, grid
  `W+0xf0..+0x100`, mask `W+0x118`, page fields `+0x130..+0x1c0`, and callers of `0x1422e95d0` that set plane
  mode; consumer of `rdgs::CTerrainManager::AddHeightAdjustmentDirtyRect` bitmap/vector (`+0x108`, `+0x110..`);
  constructor/global of the `rdgs::CTerrainManager` instance (the render `rd3d::CTerrainManager` global is
  `[0x1472e7248]`); meaning of MODEL `+0x192` bit 4 and role of `0x1424ae200`; writer of
  `ModelInstanceData.Data.x`/`.y` (`GetDeformToTerrainHeight` bit1 / `GetNoTerrainAdapt` bit7 /
  `GetObjectPosWS_Y` fixed point; comment names `CModelConfig::BuildInstanceData()`); DECAL `AdaptTerrainHeight`
  runtime consumer; whether any raycast is used by editor/placement tools (none in the placed-part adaption
  path; all direct queries).

### 9. What it changes in our window on flat ground (counted 2026-12-27, Anno 117's own files)

**Answer: `Parts::stood` follows the rule on flat ground. No building differs. One dust effect in three files does.**

- **The height the shader gets is the ground (PROVEN; closes gap (b) of section 7 and the packing writer of section 8).** The draw test
  `0x1424b4110` keeps the offset it stood the part up with (`xmm6`: `0x142325a20` at `0x1424b422c` or `0x1424b425b`; 0 for a part that
  does not adapt) and packs `clamp(record.y - offset + 4, 0, 128) * 256`: `0x1424b44c6 c5 fa 5c ce`, + 4 from `0x146324238`,
  128 from `0x1463244c4`, * 256 from `0x146324548`, handed to `0x1424b3870` at `0x1424b452b`. So for a part that adapts, the shader's
  `objectPosWS_Y` is the ground itself and its vertices do not move again: our `above_ground` = 0. For one that does not, it is the part's
  own height, so its vertices go down by that: our `above_ground` = its height above the ground. Same rule.
- **Counted:** all 19,444 shipped `.cfg`, 12,757 of them below `data/`, each opened as a whole with the files in it (8 deep), 0 unreadable.
  - 1,521 raised (more than 5 mm) or absolute MODELs in 329 files have a material that follows the ground and do not adapt themselves.
    Their 137 meshes have no bones, so our vertex rule reaches all. Heights -2.3 to 6.95 m, inside what the number can hold (-4 to 124).
  - 0 MODELs, CLOTHs, FILEs or LIGHTs that follow the ground are on a joint, themselves or in a file on one.
  - 3 PARTICLEs on a joint of their own; neither they nor a MODEL of their file adapts. The branch by the host (gap (d)) changes nothing there.
  - **1 effect differs:** `library/effects/air/dust_unit_01.cfg` (`AdaptTerrainHeight` 1) in `gladiator_muscular_combat_idle_7.cfg`, which hangs
    on a joint of the ship in `wonders/coliseum/events/naumachia/ship/roman_ship_01.cfg` and `roman_ship_02.cfg`. By the rule the dust lies on
    the ground below the ship; with us it goes with the joint, at the fighter's feet. Users open it as `coliseum_naumachia.cfg` (asset
    3621, "Wonder Roman Colosseum", one of its variations); the two ships have no asset of their own. Not looked at in a picture.
- **Not covered:** uneven ground (we have none), `COLLISION` (not drawn), the state `0x1000000` of a placed object (not in the files).
- **Nothing to rebuild.** The dust could follow the ground through `Effect::hung`; it is one effect in one event of one building.

## Job 223 — Anno 1800 and Anno 117, each in its own exe: copying and moving a placed building in the build mode (2026-12-30; 223A Anno 1800 + parent Anno 117)

### Job 223A — Anno 1800: copying and moving a placed building in the build mode (2026-12-30; installed Anno1800.exe raw `about`/`short`/`code`/`bytes`/`slots` + shipped `assets.xml`/`datasets.xml`/`propertiespc.xml` + read-only `rust/app/src/desk/`; static only, nothing runtime-run) — PROVEN unless marked

**Short answer.**
- **(a) Tool and what is copied.** Copy is Target **2001043 "Pipette"** (`ActionID PIPETTE`, key **C** `game.startMouseMode(2001043)`); Move is Target **2001042 "MoveBuilding"** (`ActionID MOVE`, key **M** `game.startMouseMode(2001042)`). `0x140274ff0` dispatches on `ActionID-3`: case 2 (`PIPETTE=5`) → `0x140281660` → release → **`0x140281d40`**; case 3 (`MOVE=6`) → **`0x140281890`**. With the shipped `BuildmodeFeature 142880` `MultiMove.Enable = 1` (field `+0x3c`) the Move handler goes `0x1402819ce` → release → **`0x140282ae0`**; with `MultiMove.Enable = 0` it uses `0x14f3fe410` (`ConstructionMode = 2` Move) → factory case 2 → tool slot 24 **`0x140b2a630`**. Both copy paths start build mode **`0x140872400(buildManager, 117653, 1)`** with asset **117653 "MultiCopyDummy"** (not the building's own asset) and put the 0x188-byte copy record at `buildManager+0x158`. What is copied per object (`0x140b44eb0`): position relative to the dummy minus 0.5 tile (`f[obj+0x40/0x48] − (f[dummy+0x40/+0x48]+0.5)`), turn `f[obj+0x4c]` (radians), GUID (own `i[obj+8]`, or `Building+0x20` only when one object is copied and the session flag `b[q[q[0x1462d5b88]+0x28]+0x93]==0`), Skin `i[obj+0x3c]`, Variation `i[obj+0x38]`, blueprint bit `(StateBits+0x58 >> 5) & 1`, source object id `q[obj+0x28]` at `+0x30`, ComplexOwnerID at `+0x44` (`comp277+0x10`, else own id if ModuleOwner comp 291 exists, else 0); a per-GUID map `+0x90` of tile offsets `(tile − dummy)` and the anchor heading `+0x88 = f[dummy+0x4c]`. The **move record** (`0x140282ae0`) additionally has `record+0x58 = 1` when its railway-rect vector `+0x140` is empty (`0x140282def`), and stores the tiles in the ordered tile map `+0xe8` (`0x140b58160`). **Modules and fields are not expanded**: neither `0x140281d40` nor `0x140282ae0` walks ModuleOwner component 291 or `ComplexOwnerID`; only building objects in the TargetManager selection tree `+0xe0` become entries, and only tiles under the target rect that resolve to an unlocked object/street (and pass `ConstructionMode+0x12==0`; move path also requires `Building+0x1a != 0`) enter `+0x90`/`+0xe8`. A farm's field modules/fields are separate objects outside the owner's footprint and are therefore not copied or moved with it by this code (if they are themselves selected or inside a dragged rect they become their own entries/tiles).
- **(b) While it is moved; the old place.** The old building **stays where it is** and is **redrawn as a grey ghost**, not removed: preview layout `0x140b453e0` calls `0x140b47970(record,1)` at `0x140b45496`; for `record+0x58 != 0` that sets bit 4 (`0x10`) of `CPropertyMesh+0x28` on each entry's source object (`0x140b479fa`, then `0x141066000`). `0x1410664a0` turns bit 4 into main colour **0x80808080** and mask bit 31 (`0x1410667c7..7d1`); `0x141caa610` turns the sign bit into draw-node kind **0** (`0x141caaf0b..0d`), and `0x141d8c5e0` kind 0 selects shipped **`ghost.fx` techniques 0 `GhostSolid` + 1 `GhostLines`**. So the original building is drawn by `ghost.fx` `GhostSolid`/`GhostLines` in grey `0x80808080` while the copy in hand is a separate preview object created per entry by `0x140b453e0` (`0x1407b9720(..., 5, guid, look, skin, &pos, turn, 10, 0, 0)` at `0x140b45c83`), coloured by the placement answer (`0x140b30b00` → `0x140b33f90`; red state 0 etc.) and drawn with the same `ghost.fx` `GhostSolid`/`GhostLines` techniques. On mouse-up commit `0x140b47cb0` (called from `0x140b36dc0` at `0x140b36e71`) builds the new entries with `0x140b30390` and destroys the old originals with `0x140c16b80(obj, 0x37ff0)` at `0x140b4806a` (objects in the record's removal set `+0xf8/+0x100`, filled at `0x140b4a57b` from query `0x140cb2780`) and `0x140b483d9` (an entry's source object `q[entry+0x38]` when `record+0x58 != 0` and the entry takes the skip branch `0x140b483a3`). The fallback single-move path (`MultiMove` off) builds at `0x140b2f1ae` and destroys the old object at `0x140b2f1d8`. After a record move succeeds, `b[manager+0x1b0]` (`record+0x58`) is non-zero, so `0x140b36e8c..ea9` ends the build mode (`0x140872800`) and starts target mode 2001042 again with an empty hand.
- **(c) Cost and refund.** There is **no separate move fee or move refund function**. Old originals are destroyed with flags `0x37ff0`; the destroy stream carries kind **2** (`0x140b7aaf0(buf, 2, flags, player)`), and `0x140c14650` (What-is-destroyed) with bit 12 of `0x37ff0`, kind 2 and a whole state (`StateBits+0x58 & 1`) calls **`0x140d18470`** at `0x140c147d3` with `(count=1, rate=0x140c20df0(old), resFlag=1, workforceFlag=0, extraFlag=0)` — the demolition/refund builder, negative deltas. During preview `0x140b453e0` also calls `0x140d18470` at `0x140b471ca` for every object in the record removal set `+0xf8` with `(count=1, rate=1.0, resFlag=1, workforceFlag=1, extraFlag=0)`. The new building is built by `0x140b30390` → queued command → `BuildGameObject 0x1408c3e30` → **`CBuildCost::Pay 0x140b22a60`** at `0x1408c4ace` (the ordinary placement payment; its cost-list arithmetic was not re-read here, Job 183: 1800 arithmetic UNKNOWN). Whole refund formula below.
- **(d) Right click and Escape.** On PC a **right-button up** in build mode reaches the tool mouse router `0x140b34670` (`type=2, button=2`, `0x140b347fc jne 0x140b34867`, `0x140b3486d call [rax+0x1A0]` = manager slot 52 **`0x140872800`**) and **leaves the build mode**: `0x140872400(manager,0,0)` clears the asset; `0x140b44700` resets the copy record and calls `0x140b475e0`, which destroys the preview ghost objects (`0x140c160f0(obj,0,0x37ff0,player)`), clears the hover bit on the old source buildings (`0x140b47970(record,0)` → `0x141066000`, so the old building is drawn normally again), and clears entries/maps; `0x140872930` tears down the tool (`0x140b2b3d0` lets go). The old building is **not** destroyed on this cancel. **Escape** is not bound to any command in PC `GlobalGUIConfig` KeyBindings (`InvalidKeyBindings` lists Escape, `propertiespc.xml:4111`; the only engine reference is the string at `0x1452cffd4` and no code takes it); no build-mode or target-mode function reads Escape, so any GUI-level Escape handling is UNKNOWN (not traced). Viewer today: right-click and Escape are its own rules (below).

### (a) Path from the click to the building in hand
- **Keys/targets.** Shipped `assets.xml` GlobalGUIBalancing 2001271: `C game.startMouseMode(2001043)` (Pipette, assets.xml:741452), `M game.startMouseMode(2001042)` (MoveBuilding, :741445), `D game.startMouseMode(2001044)` (Delete). Target blocks: 2001042 ActionID **MOVE**, 2001043 ActionID **PIPETTE**, 117653 **MultiCopyDummy** (`MeshlessConstructable`, assets.xml:630439-630441). `bank` binding `0x1415f7c40` (`game.startMouseMode(guid)`): `guid>0` → `0x140277f10(targetManager, guid)`, else `0x140277ce0` resets target mode.
- **ActionID numbering (today).** `datasets.xml` ActionID items lines 4450..4482 order: NOACTION 0, WALK 1, SELECT 2, DELETE 3, CHANNEL 4, PIPETTE 5, MOVE 6, COLLECT 7, ATTACK 8. `0x140274ff0` does `edx = ActionID - 3` (`83 C2 FD` at `0x14027506b`) and `switch`: case 0 → `0x14027b5e0` (Delete); **case 2 → `0x140281660` (Pipette)**; **case 3 → `0x140281890` (Move)**.
- **Pipette handler `0x140281660`** (308 B): pressed branch sets target state `+0xc4=5`; release (`arg2==0`, bytes `0F 84 FF 00 00 00` at `0x140281677`) calls `0x140281d40(arg1)` at `0x14028177c` (`e8 bf 05 00 00`).
- **Move handler `0x140281890`** (655 B): reads `BuildmodeFeature 142880` block (`vt3(142880)`), calls `0x14fa959b0` → settings block `r2`; `b[r2+0x3c]` = `MultiMove.Enable` (shipped 1). If ≠0: press sets state `+0xc4=6`, cursor slot 3 (`0x140ad4bc0(3,1)`), checks comp 357 `0x140dabd80`; release calls **`0x140282ae0`** at `0x140281b02`. If =0: press state `+0xc4=21`; release calls **`0x14f3fe410`** (`jmp 0x140872740` at `0x14028196a`) with `(manager, handle, 1)`.
- **Single pipette `0x140281d40`** (2999 B): checks island grid `0x140231c50()+0x58`, local player `0x1400ea2a0`, session, build manager `0x1408718e0`; creates/updates visual **117653** at integer cursor tile `(int f[TargetManager+0xc8/cC], 0, int)` via `0x14088ae60` at `0x140281fef` (`ba 95 cb 01 00` at `0x140281fe7`) or `0x140c12940`; empty record `0x140b44470` at `0x140281ed1`; walks selection tree `TargetManager+0xe0` adding every object whose Building byte `+0x19 != 0` via `0x140b44eb0` at `0x140282072`; loops tile rect `floor/ceil(TargetManager+0xac..0xcc)` resolving object/street per tile (`0x140c80ec0` coast replacement, `0x14203d800` object query, `0x14200bb90` ConstructionMode; filter unlock `0x140783ab0`, `w[ConstructionMode+0x12]==0`) and adds each tile cell `0x140b45240` at `0x140282259`; target 11465 branch tries stamp create `0x140771fd0` at `0x14028244c`; otherwise starts build mode **`0x140872400(buildManager, 117653, 1)`** at `0x1402825eb` (`bf 95 cb 01 00` at `0x1402825c8`, `edx=edi` at `0x1402825e6`), sets `f[bm+0x78] = clicked object's dir f[obj+0x4c]` (`0x1402825f0`, value at `0x14028275f`), `i[bm+0x7c] = i[obj+0x38]` look (`0x1402825f6..5fc`, value at `0x140282756`), `b[bm+0x80]=1`, copies blueprint flag `b[bm+0x48]=1` and `tool.vt21(1)` if copied; copies record to `bm+0x158` via `0x140b447f0` at `0x14028266b`; plays `SessionSoundConfig/PipettePick` (Audio 9818392) via `0x14076b0f0` at `0x14028269a`; cursor slot 5.
- **Move record picker `0x140282ae0`** (2465 B, only caller `0x140281890` at `0x140281b02`): tile rect `x∈[floor(min x),ceil(max x))`, `z∈[floor(min z),ceil(max z))` from TargetManager `+0xac/+0xc8` and `+0xb0/+0xcc`; single-cell shortcut uses handle `TargetManager+0xd8`; creates record `0x140b44470` at `0x140282db3`; sets `record+0x58 = (record+0x140 == record+0x148) ? 1 : record+0x58` at `0x140282def` (1 for normal moves without railway rects); creates/moves **117653** at `(float(int(xmax)),0,float(int(zmax)))` (`0x14088ae60` at `0x140282e83`, `0x140c12940` at `0x140282eb7`); selection tree `+0xe0` objects via `0x140b44eb0` at `0x140282f0d`; tile rect loop (lines `0x140282f75..0x1402831fd`) resolves per tile object/street (`0x140c80ec0`, `0x140c67340`, `0x14203d800`, `0x142010d90`), requires unlock + `ConstructionMode+0x12==0` + `Building+0x1a != 0`; stores `(tile−dummy)` in per-GUID map `+0x90` (`0x140b52250` at `0x140283151`, push `0x140b57fa0` at `0x1402831a6`), count `+0xa0`, anchor `0x140b45300` at `0x1402831b8`, ordered tile map `+0xe8` via `0x140b58160` at `0x1402831dc` (when `+0x58`); starts build mode **`0x140872400(buildManager, 117653, 1)`** at `0x1402833e8`, sets `f[bm+0x78]=0`, `b[bm+0x80]=1`, copies record at `0x140283407`; plays PipettePick at `0x140283436`; cursor slot 4.
- **Fallback single move (`MultiMove` off).** `0x14f3fe410` (213 B) sets `manager+0x60 = handle`, `w[manager+0x42] = 0x24648d48 ^ 0x24648d4a = 2` (`ConstructionMode Move`) at `0x14f3fe451`, `b[manager+0x82] = arg3 (1)`, `i[manager+0x44] = i[obj+8]`, `q[manager+0x68] = q[comp277+0x10]`. Factory `0x140872c80` case 2 (`0x140872e02`) resolves the handle (`0x14088a570(area, handle, 127)`), checks `0x140d17cb0`/`0x14217e780`, calls factory again for the building's own asset/mode (`arg1.vt54(..., i[obj+8], w[block+0x10], arg5)` at `0x140872e89`), then calls tool slot 24 **`0x140b2a630`** with `(tool, obj, b[manager+0x82])` at `0x140872ec9`; slot 24 puts the original object into the tool hand list `+0xb8`, sets hover bit 4 on it and its modules (`0x140b2adbc..ae1b`), plays event 18 BuildMoveEnd on old hand ghosts (`0x140b2a78b`) and event 2 BuildMoveStart on the new hand object (`0x140b2ae72`), and copies the object's direction to `tool+0x6c` (`0x140b2ad71`).
- **Entry fields (`0x140b44eb0`, 909 B).** `+0x00` Pos `(f[arg2+0x40]−(f[arg3+0x40]+0.5), f[arg2+0x48]−(f[arg3+0x48]+0.5))` (`0x140b4506f`/`0x140b45074`, const `0.5` `0x14550d700`); `+0x08` Dir `f[arg2+0x4c]`; `+0x0c` GUID (own `i[arg2+8]`, or `i[v2+0x20]` if non-zero and `record+0x58==0` and `b[q[0x1462d5b88]+0x28]` byte `+0x93 == 0`, lines `0x140b44f21..f3f`); `+0x10` Skin `i[arg2+0x3c]`; `+0x14` Variation `i[arg2+0x38]`; `+0x18` IsBluePrint `(i[arg2+0x58]>>5)&1`; `+0x20/+0x28` preview BuildingRef (0); `+0x30/+0x38` source BuildingRef `(q[arg2+0x28], 0)`; `+0x40` placement status 0; `+0x41` byte flag; `+0x44` ComplexOwnerID `v5` (`q[comp277+0x10]` if comp 277 exists; else `q[arg2+0x28]` if comp 291 exists and `0x14108eb70(comp,7) > 0`; else 0; `0x140b45115..5f`). `0x140b45240` pushes `(tile−dummy)` into `+0x90[guid]`, increments `+0xa0`, calls `0x140b45300` (first time: `+0x88=f[dummy+0x4c]`, `+0x78/+0x80=ref`), and when `+0x58` inserts the tile into `+0xe8` (`0x140b58160`).
- **Not copied by the pick code:** no walk of ModuleOwner component 291, no field/module copy; no per-built costs, no warehouse/stock, no sequence state. `BuildmodeFeature.MultiMove` has `DestroyInvalidMoves 1`, `MaxRectSize 120` (assets 142880) but its consumer beyond the flag/`+0x3c` gate was not traced (UNKNOWN).

### (b) The old place and the drawing while moving
- **Preview layout per frame:** slot 9 `0x140b28c00` calls ghost tick `0x140b2c650` and then `0x140b453e0(record, tool, ghostObj, v4, &s_98, 0)` at `0x140b28d71` whenever a ghost object and build manager exist. `0x140b453e0` (8038 B) if `record+0x58 == 0` runs the per-entry preview branch (`0x140b45af0..0x140b465e8`): creates/reuses preview obj with `0x1407b9720(..., 5, guid, look, skin, &pos, turn, 10, 0, 0)` at `0x140b45c83` (or moves a reused one with `0x140c12940` at `0x140b45c30`), copies skin/damage, runs per-entry tests (`0x140b34270`, `0x140b20f00`, `0x140b357c0`, `0x140b331c0`, `0x140caea10`/`0x140b36080`, `0x140e58950`, `0x140d03990`, `0x14108e400`, `0x140b36110`) and sets entry `+0x40`; `0x140b30b00` at `0x140b46f7a` computes the preview colour.
- **Old building's look:** at the very start `0x140b45496` calls `0x140b47970(record,1)`. `0x140b47970` (183 B) returns if `record+0x58 == 0`; otherwise loops entries, resolves entry `+0x30` BuildingRef via `0x140ae19a0`, gets `component 338`, and sets `b[comp+0x28] = (b[comp+0x28] & 0xef) | (arg2 ? 0x10 : 0)` at `0x140b479fa`, then `0x141066000(comp,1)`. `0x1410664a0` (UpdateState) tests bit 4 at `0x1410667c7` (`test [arg1+0x28],0x10`) and writes main colour `0x80808080` (`0x1410667c9`, bytes `41 c7 04 24 80 80 80 80`) and mask `| 0x80000000` (`0x1410667d1`, bytes begin `41 81 0e 00 00 00 80`). In `0x141caa610` (draw node update, 3299 B) a negative (bit 31) mask at `0x141caaf0b` clears the low 5 bits of `node+0x58` (`0x141caaf0d`, kind 0). `0x141d8c5e0` case 0 appends technique 0 then 1 (`0x141d8c61a` appends 0, `0x141d8c75e` appends v1=1). In shipped `data/shaders/fx/ghost.fx` techniques 0 and 1 are **`GhostSolid`** and **`GhostLines`**; the old building is therefore drawn by `ghost.fx` in colour `0x80808080` (grey ghost), not by its normal model shader, and it is still the same object at the old place (not removed, not a new ghost object).
- **In-hand preview:** separate objects per entry, coloured per answer of the placement tests by `0x140b30b00` → `0x140b33f90` (colour states documented in Job 110; state 0 red (1,0.25,0.25,1) etc.; bit 31 triggers the same `GhostSolid`/`GhostLines`). In the fallback single-move path the preview object is created by `0x140b2f980` (look/skin copied from hand object at `0x140b2fbdc..f2`, `0x1407b9720(...,5,...)` at `0x140b2fc97`) and the old object is in `tool+0xb8` with bit 4 hover set by `0x140b2a630`.
- **Commit `0x140b47cb0` (4488 B):** runs `0x140b453e0(..., 1)` at `0x140b47ddb`; whole-group gate `0x140b47a30` returns 0/1/2/3/4 (4 proceed, 3 popup 163101, 2 text 10200, 1 nothing, 0 commit); if `record+0x58 != 0` calls `0x140b36fc0(tool)` at `0x140b47e8b`; sends handle command `0x14f50a8a0(..., record+0xb8)` at `0x140b47fa2`; **destroys every object in the record removal set `+0xf8/+0x100`** via `0x140c16b80(obj, 0x37ff0)` at `0x140b4806a` (bytes `e8 11 eb 0c 00`); entry loop: builds new objects with `0x140b30390(..., 1)` at `0x140b48389`, module entries with `0x140b30390(..., 2)` at `0x140b4860f`; skip branch `0x140b483a3` (status `+0x40 == 0`, or `+0x41 == 0` and `ConstructionMode` byte `t7 == 0`) destroys the entry's source object `q[entry+0x38]` via `0x140c16b80(obj, 0x37ff0)` at `0x140b483d9` (bytes `e8 a2 e7 0c 00`) when `record+0x58 != 0`; group batch sound event 17 if `record+0x58 != 0` else 3 (`0x140b48989`), street batch `0x140b431c0` (`0x140b48a11`).
  - The set `+0xf8` is cleared at `0x140b46fa9` (`0x1402c0680`) and filled inside `0x140b49d90` from query `0x140cb2780` by `0x1402bdb20(record+0xf8, ...)` at `0x140b4a57b`; the same set is the one `0x140b453e0` prices for refund at `0x140b471ca`. Which of `0x140b4806a` vs `0x140b483d9` takes a *valid* moved source on a free destination was not runtime-tested; both call the same destroy command with `0x37ff0`.
- **After a successful record move:** `0x140b36dc0` (97 instructions) calls the commit at `0x140b36e71`; if `b[buildManager+0x1b0]` (`record+0x58`) != 0 and the commit succeeded, it calls manager slot 52 `0x140872800` (`0x140b36e98`) to end the build mode, then starts target mode **2001042** again via `0x1402779a0(targetManager, 2001042, 1)` at `0x140b36ea9` (empty hand, ready to move another). For single pipette (`record+0x58 == 0`) the build mode stays in hand for another copy.
- **Fallback single move commit:** inside `0x140b2e770` (`0x140b2f106..0x140b2f1e4`) with `tool+0xb8` non-empty: builds with `0x140b30390` at `0x140b2f1ae` and destroys the old objects in the vector `s_a8` with `0x140c16b80(obj, 0x37ff0)` at `0x140b2f1d8`.

### (c) Formulas (whole)
1. **Copy entry (pick time, `0x140b44eb0` at `0x140b4506f..0x140b451e3`):**
   - `Pos.x = f[obj+0x40] − (f[dummy+0x40] + 0.5)`, `Pos.z = f[obj+0x48] − (f[dummy+0x48] + 0.5)`; units tiles; `0.5` = `0x14550d700`.
   - `Dir = f[obj+0x4c]` (radians), `GUID = i[obj+8]` (or `i[Building+0x20]` if non-zero, single copy `record+0x58==0`, session flag `b[+0x93]==0`), `Skin = i[obj+0x3c]`, `Variation = i[obj+0x38]`, `IsBluePrint = (i[obj+0x58] >> 5) & 1`, `ComplexOwnerID = comp277 ? q[comp277+0x10] : ((comp291 && 0x14108eb70(comp291,7)>0) ? q[obj+0x28] : 0)`.
   - Tile cell = `(float(tileX) − f[dummy+0x40], float(tileZ) − f[dummy+0x48])`, in `+0x90[guid]`; `+0xa0` counts cells; move only also inserts `(tileX,tileZ)` into `+0xe8`.
2. **Lay-out / turn (`0x140b453e0` at `0x140b45b0d..0x140b45bc1`, numbers `0.5` `0x14550d700`, `π/4` `0x14550d7bc`, `π/2` `0x14550d938`, `2π` `0x14550dc44`):**
   - `δ = f[baseObj+0x4c] − f[record+0x88]` (radians); `s = sin δ`, `c = cos δ` (`0x14499aa00`/`0x144999cf0`).
   - `x' = x·c − z·s + (f[baseObj+0x40] + 0.5)`, `z' = z·c + x·s + (f[baseObj+0x48] + 0.5)` (tiles).
   - `t = wrap(Dir + δ, 2π)`; `q = wrap(floor((t + π/4) / (π/2)) · (π/2), 2π)`; range `[0, 2π)`, multiples of `π/2`; `wrap` = fmod then `+2π` if negative / `==2π→0`.
3. **Refund / cost-delta builder `0x140d18470` (961 B; called at `0x140c147d3` and `0x140b471ca`):**
   - Inputs: `out` (arg1), `record` (arg2), `assetGuid` (arg3), `count n` (arg4), `rate` (arg5 f32), `resFlag` (arg6 byte), `workforceFlag` (arg7 byte), `extraFlag` (arg8 pointer).
   - Difficulty: `idx = i16(w[q[q[0x1462d5b88]+0x30]+0x10])`; `B = 0x142019d90(vt3(2002450 "DifficultySettings"))`; 20-byte entries: `+0x10 ValueName`, `+0x14 Points`, `+0x18 RefundPercent R (f32)`, `+0x1c FlatValue F (i32)`, `+0x20 CostPercent C (f32)`; `R = f[B+idx*20+0x18]`, `C = f[B+idx*20+0x20]`, `F = i[B+idx*20+0x1c]`. Shipped 2002450 `ConstructionCostRefund`: Full `R=100` (assets.xml:697447), Half `R=50` (:697452), None/others absent (properties default 0; PayCredits FlatValue 500 CostPercent 10 as in Job 207, not re-read today).
   - Resources (when `resFlag != 0`): `list = 0x142019c90(assetGuid)`, 8-byte entries `{id u32, amount i32}` at `q[list+0x10]..+0x18`, divisor `D = i[list+0x28]`; `t6 = R * rate / 100 * -1`; if `|t6| < 1e-6 ^ n == 0` skip; else for each entry with `id != 0`: `t7 = amount * n * t6`; `t8 = trunc(t7)`; if `b[record+0xb] == 0`: `q = trunc(t8 / D)` (signed); else: `v23 = (trunc(t7) == t7) ? t8 : t8 - 1`; `v22 = (v23 < 0) ? v23 + D - 1 : v23 - D + 1`; `q = trunc(v22 / D)` (signed idiv); add `q` to resource `id` via `0x140b21960(record, id, q)` (merge by id; negative = refund). Range: terms ≤ 0 for positive R and rate.
   - Workforce (when `workforceFlag != 0`): `wf = 0x142019890(assetGuid)`; if `wf != 0 && i[wf+0x2c] != 0 && n > 0`: add `-(n * i[wf+0x30])` workers of tier `i[wf+0x2c]` via `0x140b227b0(record, tier, -n*workers)`.
   - Extra (when `extraFlag != 0`): if `C > 0` and `r10 = 0x14200bd90(asset)` exists, `value = amount of id 1010017 in wf list if non-zero else F`; add `int(float(value) * n * C / 100)` of resource `1010017` via `0x140b21960(record, 1010017, ...)`.
   - Move call sites: destruction `0x140c147d3`: `n=1, rate=f3, resFlag=1, workforceFlag=0, extraFlag=0`; preview `0x140b471ca`: `n=1, rate=1.0, resFlag=1, workforceFlag=1, extraFlag=0`. `f3 = 0x140c20df0(old)` (84 B): `r1 = old.vt3(315,1)`; if `r1==0` → `1.0`; else if `b[r1+0x3c] & 4` → `0.0`; else `float(i16(w[r1+0x3e])) / float(i16(w[r1+0x40]))` (fields' meaning not decoded).
   - The old building itself is removed by `0x140c16b80(old, 0x37ff0)` (415 B; flags bit 15 `0x8000` recurses ModuleOwner comp 291 with `flags & 0xffff7fff` at `0x140c16bf3`; `0x140b7aaf0(buf, 2, flags, player)` at `0x140c16d0f`); new object placement goes through `0x140b30390` (1192 B; quota `0x14108e400` at `0x140b304a1`; queue `0x14f5047b0` at `0x140b305d1`) → `BuildGameObject 0x1408c3e30` (5816 B) → `CBuildCost::Pay 0x140b22a60` at `0x1408c4ace` (payment arithmetic UNKNOWN here).

### (d) Escape and right click (what was traced)
- **Right click while a building is in hand (build mode):** PC right-button up `type=2, button=2` → router `0x140b34670`: `0x140b347f3..fc` checks `0x140401a70()+0x10 != 1` → jumps to `0x140b34867`, loads manager vtable (`mov rax,[rdi]`) and calls `[rax+0x1A0]` (`0x140b3486d`) = manager slot 52 `0x140872800`. `0x140872800` (68 B): if `i[manager+0x44] == 0` return; else `0x140872400(manager,0,0)`, `0x140b44700(manager+0x158)` (record reset), `0x1402b2450(manager+0x368)`, `0x140872930(manager)`. `0x140b44700` (234 B) first calls `0x140b475e0(record)` (899 B): destroys preview objects whose StateBits bit 3 is set via `0x140c160f0(obj,0,0x37ff0,player)` (`0x140b476d9`), clears entry preview refs, calls `0x140c5f4d0` on street tiles, calls `0x140b499d0` for rects, calls `0x140b47970(record,0)` (`0x140b47748`) which clears bit 4 hover on source objects (`0x141066000` restores normal model drawing), and destroys handles in `record+0x8..+0x10`. `0x140872930` destroys the tool via `vt25 0x140b2b3d0` (`0x1408729ac`) and sets `manager+0x50 = 0`. Result: copy/move record cleared, preview ghosts gone, old buildings remain at their places with normal look, build mode left. (Console flag `0x140401a70()+0x10 == 1`: right-down also calls slot 52 at `0x140b34867`, right-up only clears `+0x173/+0x1a8` at `0x140b347fe..805`.)
- **Right click in target mode before picking** (MoveBuilding/Pipette hover): the cancel of the target mode was not found in the traced handlers (`0x140274ff0`, `0x140281890`, `0x140281660`); UNKNOWN.
- **Escape:** no PC KeyBindings Command uses Escape (`about Escape`: no KeyBindings Command in `GlobalGUIBalancing`; `propertiespc.xml:4111` lists `KeyCombo Escape` under `InvalidKeyBindings`); the engine's raw-input VK table `0x1452fb250` maps VK_ESCAPE to id 9 (WINDOW-MAP:607); no code references the string at `0x1452cffd4`; no build-mode or target-mode function reads Escape. So Escape's effect in build mode, if any, lies in the GUI layer that was not read → UNKNOWN (NOT PRESENT in build manager/tool code traced).

### Address / byte table (what code does in the engine · viewer today · finds again)
| Address · bytes | What code does in the engine | Viewer today (`rust/app/src/desk/`, read-only) | Finds again |
|---|---|---|---|
| `0x1415f7c40` (`48 83 EC 28 E8 …, 48 8B C8 85 C0 74 … 48 85 C9` etc.) | `game.startMouseMode(guid)` binding: `guid>0` → `0x140277f10(targetManager, guid)`, else `0x140277ce0` reset | no target modes; `C`/`M` in `desk/mod.rs:1248-1253` call `Act::Copies`/`Act::Moves` → `Order::Picks{moves}` (`desk/building.rs:288-296`, `desk/town.rs:68-84`) | binding table `0x14033cfa0`; command strings `game.startMouseMode(2001042/2001043)` in `assets.xml` |
| `0x140274ff0` (`83 C2 FD 83 FA 22 0F 87`; jump table `0x140275298`/`0x14027527c`) | TargetManager action dispatch on `ActionID-3`: case 0→`0x14027b5e0` Delete, case 2→`0x140281660` Pipette (`0x140275109/121`), case 3→`0x140281890` Move (`0x140275139`) | none (no target modes); viewer picks the building directly from the town scene | switch `i[q[r3]]-3`; call sites above; ActionID values in `datasets.xml:4450-4488` |
| `0x140281660` (`0F 84 FF 00 00 00`, call `e8 bf 05 00 00` at `0x14028177c`) | Pipette target-mode handler: press state `+0xc4=5`; release calls single pipette pick `0x140281d40` | key C starts copy of stand under mouse (`Town::picks(false)` → `Order::Brings`) | call `0x140281d40` at `0x14028177c`; calls from `0x140274ff0` |
| `0x140281890` (`80 78 3C 00` at `0x1402818dd`, call `e8 d9 0F 00 00` at `0x140281b02`, jmp `0x140872740` at `0x14028196a`) | MoveBuilding target-mode handler: if `MultiMove.Enable` (`b[r2+0x3c]`) !=0 → release calls `0x140282ae0`; else → `0x14f3fe410` (ConstructionMode 2 Move); press cursor/state `+0xc4=6` or 21 | key M starts move (`Town::picks(true)` → `Order::Brings { moves: true }`) | immediates `0x1CB95`/`2001042`, `0x14fa959b0`, call sites above |
| `0x140281d40` (2999 B; `bf 95 cb 01 00` at `0x1402825c8`, `0x140872400` call at `0x1402825eb`, `0x140b447f0` call at `0x14028266b`) | Single pipette pick: builds 0x188 record from selection tree + tile rect, creates 117653 dummy at cursor, starts build mode 117653 with copied record, sets `bm+0x78` dir, `+0x7c` look, `+0x80=1`, blueprint flag; plays PipettePick | `Town::picks(false)` copies only the building thing (`book.stood` → `Book::things`: `modules::pieces` looks); `takes_up` sets look from stand cfg and turn from `stand.turn` (`town.rs:400-414`); no skin/blueprint/ComplexOwnerID/dummy/tiles/modules | call from `0x140281660`; immediate `0x1CB95`; call sites `0x1402825eb`, `0x14028266b` |
| `0x140282ae0` (2465 B; `0x140b44470` at `0x140282db3`, `0x140282def` sets `+0x58`, `0x14088ae60` at `0x140282e83`, `0x140b44eb0` at `0x140282f0d`, `0x140b45300` at `0x1402831b8`, `0x140872400` at `0x1402833e8`, `0x140b447f0` at `0x140283407`) | Move record picker when `MultiMove.Enable=1`: tile rect + selection tree → record entries/tiles (`+0x90`, `+0xa0`, `+0xe8`), 117653 dummy at max corner, starts build mode 117653, copies record; `+0x58=1` if no railway rects | no equivalent: viewer `takes_up` reads one stand only, no rect selection, no tile map, no modules/fields | only caller `0x140281890` at `0x140281b02`; immediates `0x1CB95`; calls above |
| `0x14f3fe410` (213 B; `w[arg1+0x42] = 0x24648d48^0x24648d4a = 2` at `0x14f3fe451`) | Move start without MultiMove: `manager+0x60=handle`, ConstructionMode=2 Move, `+0x82=1`, `+0x44=asset guid`, `+0x68=comp277+0x10` | none | jmp `0x140872740` from `0x14028196a`; callers `0x140872740`, `0x1426422f0` |
| `0x140872c80` case 2 (`0x140872e02`, `vt54` call at `0x140872e89`, `vt24` call at `0x140872ec9`) | Tool factory Move case: resolves object, checks comp 276/`0x14217e780`, creates building's own tool, calls `0x140b2a630(tool, obj, 1)` | none | switch `i16(arg4)==2`; call `0x14088a570`/`0x14217e780` |
| `0x140b2a630` (2213 B; hover clear/set `0x140b2a753/803`, `0x140b2adbc/ae1b`, dir `0x140b2ad71`, event 18 `0x140b2a78b`, event 2 `0x140b2ae72`) | Slot 24: takes over a standing building into `tool+0xb8`, sets comp+0x28 bit 4 hover on it and modules, copies direction, plays BuildMoveEnd/Start | none (viewer moves directly from stand without target mode) | vtable slot 24 (`0x145106aa8+0xc0`); immediates 18, 2 |
| `0x140b44eb0` (`f3 0f 10 46 48 f3 0f 58 05 …`; `0x140b4506f/0x140b45074`; `0x140b44f21..f3f`; `0x140b45115..5f`) | Adds one BuildingInfo (0x50 B): relative Pos, Dir, GUID (+Building+0x20 rule), Skin, Variation, Blueprint bit, source id `+0x30`, ComplexOwnerID `+0x44`; calls `0x140b45300` | `Thing`/`Stand` only: cfg/looks, guid, name, `built`; no Skin/Blueprint/ComplexOwnerID/source id | calls `0x140282072`, `0x140282f0d`; offsets in struct literals |
| `0x140b45240` (49 instr; map push `+0x90`, `+0xa0++`, `0x140b45300`, `+0x58`→`0x140b58160`) | Adds one tile cell `(tile−dummy)` to map `+0x90[guid]`; counts cells; optional tile map `+0xe8` | none (viewer places footprints only via `Piece::takes`) | call `0x140282259`; `0x140b45300`/`0x140b58160` calls |
| `0x140b453e0` (8038 B; `0x140b45496` hover; `0x140b45b0d..bc1` formula; `0x140b45c83` `0x1407b9720`; `0x140b471ca` refund; `0x140b47970` hover; `0x140b49d90`/`0x140b48e40`; `0x140b46fa9` clear set) | Layout/preview/place a record: hover-marks old sources, rotates turns/places per formula, creates previews, runs validation/tests, fills removal set/refund preview, updates ghost state | none (viewer has no record layout/preview ghosts; its in-hand model is our own `picture/in_hand.rs` + `planned::Hold` + own GLSL, not ghost.fx) | callers `0x140b28d71` (preview), `0x140b47ddb` (commit); constants `0x14550d700/d7bc/d938/dc44` |
| `0x140b47970` (183 B; `0x140b479e9` test bit 4; `0x140b479fa` `83 E0 EF`/OR)` | Hover setter for source objects of a record (`record+0x58!=0`): sets/clears `comp+0x28 bit 4`, calls `0x141066000` | viewer leaves old building untouched (drawn normal) | callers `0x140b45496`, `0x140b47748`; bytes at `0x140b479fa` |
| `0x1410664a0` (1901 B; `0x1410667c7..7d1`: `74 0F 41 C7 04 24 80 80 80 80 41 81 0E 00 00 00 80`) | Mesh UpdateState; hover bit 4 → main colour `0x80808080`, mask `|0x80000000` | not used; viewer has no grey hover ghost | byte pattern `80 80 80 80` at `0x1410667c9`, `or …,80000000` at `0x1410667d1` |
| `0x141caa610` (3299 B; sign-bit test `0x141caaf0b`, clear low kind bits `0x141caaf0d`) | Draw-node update: mask bit 31 → kind 0; bit 19 → plan kind 15; etc. | viewer's own in-hand look in `app/src/planned.rs`/render GLSL; no engine ghost pass | sign test on flags at `0x141caaf0b`, `and [arg1+0x58],~0x1f` at `0x141caaf0d` |
| `0x141d8c5e0` (480 B; case 0 calls append 0 at `0x141d8c61a`, append 1 at `0x141d8c75e`) | Kind→technique list: kind 0 → techniques 0 and 1 (`ghost.fx` `GhostSolid`, `GhostLines`); kind 15 → 20/22 (`BluePrintBody`/`BluePrintLines`) | not used; viewer draws previews with own shaders | switch `arg4`, `0x141d8c7c0` calls |
| `0x140b47cb0` (4488 B; `0x140b47ddb`, `0x140b47deb`, `0x140b4806a`, `0x140b48389`, `0x140b483d9`, `0x140b4860f`, `0x140b48989`) | Record commit: layout, gate `0x140b47a30`, destroy removal set via `0x140c16b80(...,0x37ff0)`, build entries/modules via `0x140b30390`, destroy skipped source objects, batch sound | viewer's `Town::lays` (`town.rs:752-781`) just `puts` new and `swap_remove`s old; no gate/command/record | call `0x140b36e71`; call rels above |
| `0x140b36dc0` (403 B; commit `0x140b36e71`, leave `0x140b36e98`, restart target mode `0x140b36ea9`) | Mouse-up commit caller: tick `0x140b2c650(...,1)`, commit `0x140b47cb0`, if `record+0x58` then leave build mode + start target mode 2001042 again | viewer mouse-up `Scene::lays` calls plot.lays (no target mode restart) | call `[vt]` router `0x140b3472c`; immediate 2001042 at `0x140b36ea9` |
| `0x140b34670` (542 B; right-up `0x140b347ee..fc`, `0x140b34867..6d`) | Tool mouse router: right-button up on PC → manager slot 52 `0x140872800`; left up → commit, left down → drag start, middle up → turn | viewer right-click/left-click handled in `picture/mouse.rs:49-60,113-123` (`Button::Right` → `plot.takes()`), Escape in `desk/mod.rs:1258-1263` | call `[rax+0x1A0]` at `0x140b3486d`; jne at `0x140b347fc` |
| `0x140872800` (68 B; call `0x140872400` at `0x140872814`, `0x140b44700` at `0x140872820`, `0x140872930` at `0x140872839`) | Manager slot 52 leave build mode: clears asset/mode, resets record, tears down tool; old buildings not destroyed | viewer Escape/right-click `drops()` keeps moved stand in `self.all`; ends hand (`town.rs:417-422`, `mod.rs:1258-1259`, `picture/mouse.rs:117-118`) | slot 52 of vtable `0x1450ec050`; calls above |
| `0x140b44700` (234 B; `0x140b475e0` at `0x140b44717`) / `0x140b475e0` (899 B; `0x140b476d9` destroy preview, `0x140b47748` hover 0) | Record reset/cleanup: destroys preview ghost objects (`0x140c160f0(...,0x37ff0)`), clears street tiles, calls `0x140b47970(record,0)` to restore old buildings, clears entries/map/tree/rects | viewer drops hand only; no record or ghost objects exist; old building never touched | `call` at `0x140b44717`; `0x140b47970(record,0)` call at `0x140b47748` |
| `0x140c16b80` (415 B; bit 15 `0x140c16b9d`, recursion `0x140c16bf3`, stream `0x140c16d0f`) / `0x140c14650` (2013 B; refund `0x140c147d3`, rollback `0x140c14830`) | Destroy command: recurses ModuleOwner comp 291 with flags bit15 cleared, sends destroy stream (kind 2, flags `0x37ff0`); Destruct "What is destroyed" calls refund builder with `rate=0x140c20df0`, `resFlag=1` when flags bit12, kind 2, state bit0, tool ghost exists | viewer `town.rs` removes a moved stand from `self.all` (`swap_remove` at 765-769); no destroy stream/modules/refund | call sites `0x140b4806a/0x140b483d9/0x140b2f1d8`; `0x140c147d3`; `0x140b7aaf0(buf,2,flags,player)` |
| `0x140d18470` (961 B; `0x140d18521` difficulty idx, `0x140d185ec` `t6`, `0x140d18630` product, `0x140d18668`/`0x140b21960` delta) | Refund/cost-delta builder (formula above); called by destroy `0x140c14650`, preview `0x140b453e0`, demolish `0x14027e880` | not used; no money/cost in `desk/town.rs` or `desk/building.rs` — NOT PRESENT | call at `0x140b471ca`, `0x140c147d3`, `0x14027f69a`; constants 100, 1e-6 |
| `0x140b30390` (1192 B; quota `0x140b304a1`, queue `0x14f5047b0` at `0x140b305d1`) | Build command: rechecks module quota `0x14108e400`, queues build (`0x14f5047b0`), which `BuildGameObject 0x1408c3e30` executes (pays `CBuildCost::Pay 0x140b22a60` at `0x1408c4ace`) | no command/queue; viewer `puts()` appends a `Standing` directly (`town.rs:592-605`) | call sites `0x140b48389/0x140b4860f/0x140b2f1ae`; quota call `0x140b304a1` |
| `0x140b2c650` ghost tick / `0x140b2bc10` (question `+0x48` from `tool+0xb8`, `0x140b2bdcd..`) / `0x140b1c020` (removes hand objs at `0x140b1cacb..cb3e`) | Per-frame preview/validation; single-move hand objects from `tool+0xb8` are removed from blockers; record move path exclusion not traced | viewer excludes moved stand from blockers via `Town::others()` (`town.rs:424-427`), not via engine list | bytes/calls above; question struct `+0x48` |

### Shipped-data checks (today)
- `assets.xml`: Targets 2001042 MoveBuilding `ActionID MOVE` (KeyBinding `M game.startMouseMode(2001042)` at assets.xml:741445) and 2001043 Pipette `ActionID PIPETTE` (:741452); `117653 "MultiCopyDummy"` (`MeshlessConstructable`, :630439-630441); `BuildmodeFeature 142880` (:739250): `MultiMove { Enable 1, DestroyInvalidMoves 1, MaxRectSize 120 }` (:739240-739243), `MultiPlaceGridRadiusMultiplier 1.5` (:739246), `UseGhostMode Default;Street;Move;Tree`.
- `datasets.xml`: `ActionID` items lines 4446..4488: NOACTION, WALK, SELECT, DELETE, CHANNEL, PIPETTE, MOVE, COLLECT, ATTACK (indexes 0..8; DELETE=3, CHANNEL=4, PIPETTE=5, MOVE=6).
- `DifficultySettings 2002450` (`assets.xml:697439`): `ConstructionCostRefund/Full RefundPercent 100` (:697447), `Half RefundPercent 50` (:697452); None/PayCredits entries exist with no RefundPercent (default 0); `PayCredits FlatValue 500 CostPercent 10` (Job 207 value, not re-read today).
- `propertiespc.xml`: `InvalidKeyBindings` `KeyCombo Escape` (:4111); no KeyBinding command with Escape; `properties.xml` KeyBindings default `DefaultKey Escape` only in defaults.
- Shader: `data/shaders/fx/ghost.fx` technique list starts `0 GhostSolid`, `1 GhostLines` (Job 110 read; `about GhostSolid`/`GhostLines` find `.fx` line 2077 and docs); technique table in exe `0x141d8c5e0`.

### Old-doc marks (read again today; old docs NOT edited here)
- `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md:2434` (Job 207 quote "datasets.xml ActionID Id 296 DELETE=3, PIPETTE=4, MOVE=5; dispatch `0x140274ff0` case ActionID-3=0 -> `0x14027b5e0`, case 2 -> `0x140281660`"): **WRONG (numbers/labels), 2026-12-30**. Datasets order gives DELETE=3, CHANNEL=4, **PIPETTE=5, MOVE=6**; case 2 (`ActionID 5`) is the **Pipette** handler `0x140281660`; case 3 (`ActionID 6`) is the **Move** handler `0x140281890` (confirmed: `0x14f3fe410` sets ConstructionMode 2 Move and is called only from `0x140281890`). 
- `ANNO1800-OBJECT-STATE-MAP.md:2437` & `3468` (Job 207 "Move. `0x140281660` release → `0x140281d40` ... starts build mode `0x140872400(manager, assetGuid, 1)` ... no refund, no cost call") and `:2436`/`:2608`/`:3456`/`:3493`: **partly WRONG, 2026-12-30**. `0x140281660`→`0x140281d40` is Pipette (key C), not Move; `0x140281d40` and `0x140282ae0` start build mode with **117653 MultiCopyDummy** (`bf 95 cb 01 00` at `0x1402825c8`, `0x140872400` call at `0x1402825eb` / `0x1402833e8`), not the building asset. Move is `0x140281890`: with shipped `MultiMove.Enable=1` → `0x140282ae0`; with 0 → `0x14f3fe410` (ConstructionMode 2). "No refund" is refined: destruction calls `0x140d18470` at `0x140c147d3` (rate `0x140c20df0`, resFlag 1), preview calls it at `0x140b471ca` (rate 1.0, resFlag 1, workforceFlag 1); new build calls `CBuildCost::Pay 0x140b22a60` (0x1408c4ace). `0x140d18470` callers line 3466: `0x140b453e0` is not only "stamp": it is the general record layout/preview/commit path for pipette/move/stamps.
- `ANNO1800-OBJECT-STATE-MAP.md:2592`/`:2602`/`:2604`/`:2609` (Job 177 single/multi pipette, `+0x58` multi-copy flag, anchor, place formula): **confirmed/formula confirmed 2026-12-30** except: `0x140282ae0` is the **Move** handler's rect picker called only from `0x140281890` (with shipped `MultiMove.Enable=1`), and `+0x58` is set to 1 there iff rail rects are empty (`0x140282def`); its effect (hover-marking old sources, whole-group gate skip, source destroy) is the move path. Single pipette `0x140281d40` leaves `+0x58 = 0`.
- `ANNO1800-OBJECT-STATE-MAP.md:2599` BuildingInfo fields (`+0x00 Pos`, `+0x08 Dir`, `+0x0c GUID`, `+0x10 Skin`, `+0x14 Variation`, `+0x18 IsBluePrint`, `+0x44 ComplexOwnerID`): **confirmed 2026-12-30** (`0x140b44eb0` writes; `+0x30` source id, `+0x41` flag; GUID override rule `0x140b44f21..f3f` confirmed).
- `ANNO1800-OBJECT-STATE-MAP.md:2595` record ctor fields (`+0x58`, `+0x60` vector stride 0x50, `+0x90` map, `+0xa0` count, `+0xe8` tree, `+0xf8` nested map, `+0x140` rects): **confirmed 2026-12-30** (`0x140b44470` writes shown); add `+0xf8` set holds removal/refund objects (`0x1402bdb20` at `0x140b4a57b`, loop `0x140b4718f`, destroyed at `0x140b4806a`).
- `ANNO1800-OBJECT-STATE-MAP.md:2621` mouse-up commit `0x140b36dc0` → `0x140b47cb0`: **confirmed 2026-12-30**; add after commit `b[manager+0x1b0]` (=`record+0x58`) triggers leave + target mode 2001042 restart (`0x140b36e8c..ea9`), and two destroy sites `0x140b4806a` + `0x140b483d9`.
- `ANNO1800-OBJECT-STATE-MAP.md:3456` "Move is mode 2001042 ActionID MOVE = 5": **WRONG, 2026-12-30**: MOVE = 6 (PIPETTE = 5); mode GUID 2001042 itself confirmed.
- `ANNO1800-OBJECT-STATE-MAP.md:1911/1913` cursor rows, `:1970` Pipette target cursors: not re-read in this job (UNKNOWN).
- `ANNO1800-OBJECT-STATE-MAP.md:3468` "old destroyed at `0x140b483d9`" and `:3495` table row: **partly confirmed**: `0x140b483d9` exists and is the `record+0x58!=0` source-object destroy in the skip branch `0x140b483a3`; also `0x140b4806a` destroys removal-set objects; fallback single move destroys at `0x140b2f1d8`.
- `MATERIALS-SHADERS-MAP.md:865` hover (`0x140b2a753/803`, `0x140b479fa` → colour `0x80808080`, mask `0x80000000`): **confirmed 2026-12-30** at `0x1410667c7..7d1`; add kind 0 (`0x141caaf0b..0d`) → `ghost.fx` techniques 0 `GhostSolid` + 1 `GhostLines` (`0x141d8c61a/75e`).
- `assets-and-packages.md:294-297` `Dir` of stamp lay-out formula `0x140b45b0d..bc1`: **confirmed 2026-12-30** (same code is used for pipette/move preview and commit through `0x140b453e0`).
- `docs/shared/fixes/sound.md:3588/3644` move sounds (`0x140b2a630` event 18/2; `0x140b47cb0` batch event 17/3 at `0x140b48989`; `0x140281d40/0x140282ae0` PipettePick): **confirmed 2026-12-30** as far as call sites (`0x140b48989` `0x14076b270(..., b[v137+0x58]!=0 ? 17 : 3)`; `0x14028269a`/`0x140283436`).
- `rust/app/src/desk/town.rs:19-31` header (Anno 1800 `0x140281d40` look/dir, moved one goes from old place `0x140b483d9`, build mode ends and waits, `0x140b1cacb` exclusion): **confirmed for the single pipette/fallback move parts; comment is wrong to suggest `0x140281d40` alone covers move**: shipped Move uses `0x140281890` → `0x140282ae0` (MultiMove.Enable=1), not `0x140281d40`; the header's "right-click and Escape leave a moved one where it was — OURS" is a viewer choice, not game code.

### Viewer today (read-only) and gaps
- **Copy/move UI is ours, not target modes.** `rust/app/src/desk/building.rs:59-73`: `Act::{Copies, Moves, Drops}`; key C/M in `desk/mod.rs:1248-1253` → `Order::Picks { moves }`; `Town::picks` (`town.rs:391-398`) stores the stand under the mouse; `mod.rs:hears_town` reads its model via `takes_up(stand, moves)` (`building.rs:303-309, 412-418`) → `Order::Brings { things, stand, moves }`; `Town::takes_up` (`town.rs:400-414`) copies `things` (the building's looks/cfg files), sets `look` to the stand's cfg position, `turn = turn_of(&stand).rem_euclid(8)` (eighths; for Anno 1800 the stand's quarter turn), and `moved = Some(stand)`. **Not copied:** Skin, Variation, Blueprint bit, ComplexOwnerID, module-owner refs, tile map, streets, modules/fields (a `Thing` has no module list; modules are read only in `Book::things` for looks), anchor rotation/dummy 117653; no build-mode record.
- **While moved:** `moved` remains in `self.all` (`Town::lays` removes it only after `puts` a new one, `town.rs:765-770`); its drawing is unchanged (normal scene model, our shaders) — no grey hover ghost `ghost.fx`; `others()` (`town.rs:424-427`) excludes it from blockers (so it does not stand in its own way in the viewer). In hand: `picture/in_hand.rs` draws the building at the mouse as itself/plan/hologram (`planned::Hold`, our own GLSL in `planned.rs`/`render/src/...`), not `ghost.fx` `GhostSolid`/`GhostLines`. No old-building removal until the click; no destroy stream, no modules/fields, no costs/refunds (none in `town.rs`/`building.rs` — NOT PRESENT).
- **Right-click / Escape in viewer:** `picture/mouse.rs:49-60,113-123`: when a town is in hand, `Button::Right` calls `plot.takes()` → `Town::takes()` (`town.rs:803-817`): if `moved.is_some()` → `drops()` (old one stays, hand empty); otherwise it removes the building under the mouse (viewer's own rule). Escape: `desk/mod.rs:1258-1263`: `is_moving()` → `Act::Drops` (old one stays), else building mode on → `Act::Done` (leave build mode). Both are OURS, not engine rules.

### UNKNOWN / NOT PRESENT
- **UNKNOWN:** whether target-mode hover right-click (before clicking a building with M/C) cancels target mode, and any GUI-layer handling of Escape (not in KeyBindings, not in build/target manager).
- **UNKNOWN:** exact old-object destruction split for a valid record move (`0x140b4806a` removal set vs `0x140b483d9` skip branch); which objects `0x140cb2780` returns into `record+0xf8` for a move dominated by `0x140b45a51..f0a`/`0x140b49d90` was not runtime-tested.
- **UNKNOWN:** whether the record-based (MultiMove) placement question excludes moved old buildings from blockers (`tool+0xb8` exclusion is confirmed only for the single-move/fallback path at `0x140b2bc10`/`0x140b1cacb..cb3e`; record path not traced).
- **UNKNOWN:** full arithmetic of `CBuildCost::Pay 0x140b22a60` and where the `0x140d18470` delta record is applied to player stocks (same refund builder as demolition Job 207; resource-application endpoint not traced here); meaning of component 315 fields `+0x3e/+0x40/+0x3c bit2` used by `0x140c20df0`.
- **UNKNOWN:** destination-sink of `0x140b453e0` preview ghost when record preview exists for single pipette vs move (`0x140b473d0` only when `record+0x58`; single pipette preview path not fully traced beyond `0x140b453e0` record branch).
- **NOT PRESENT:** any module/field expansion in the copy/move record pickers (`0x140281d40`, `0x140282ae0`); any separate move fee/refund function; any Escape key binding in PC `GlobalGUIConfig` KeyBindings; any cost/refund or module copy in viewer `desk/town.rs`.

### Job 223 (Anno 117, parent own piece) — copying and moving a placed building in Anno 117 (2026-12-30; installed `Anno117.exe` build 390 below `0x1478ed000`, raw `about`/`short`/`code`/`bytes`/`callers`/`refs`/`slots` + earlier shipped `assets.xml`/`datasets.xml`/`ghost.fx`; static only) — PROVEN unless marked

**Scope. Anno 117 only.** No Anno 1800 value or rule is carried over. Every address is below `0x1478ed000` unless marked protected (`>= 0x1478ed000`, body NOT read, exact effect UNKNOWN).

#### Short answer

- **(a) Tool code from the click to the building in hand.**
  - **Copy = Target 2001043 "Stamp" → TargetMode Copy (tool 7)**, shipped key C / Shift+C (`Target:ToggleTargetMode(2001043)`, Job 207 shipped check). The click handler is **`0x14350be10`** (697 B; called from the 9-byte table wrapper **`0x14357e810`** at `0x14357e814` and from **`0x14fa5c380`** at `0x14fa5c3a1`). It requires the current build manager `0x140b256b0()` non-null, `w[manager+0x64] == 0`, and the current tool `q[manager+0x70]` dynamic-cast (`0x1451daa78` at `0x14350be67`) to `CBuildModeObject` `r2`; it resolves the selected/hovered object from the tool's ref `r2+0x58` through **`0x1437c4a40`** (`0x14350be96`) → object `v1 = q[t1+8]`; calls `0x14e86bfb0(manager)`, sets thread flag `thisThread+0x1d0 |= 2` (`0x14350bece`), refreshes the preview **`0x143501570(r2, arg1, 1)`** at `0x14350bedb`, then calls **`CPipetteInfo::PlaceObjectsFinal 0x14351e8a0(manager+0x170, r2, v1, b[arg1+0xc], &home_10)`** at `0x14350bf0d`. It sets `b[r2+0xd1] = 0` (`0x14350bf12`); on success and `b[manager+0xa1] == 0` it starts **target mode 14 MoveBuilding** via **`0x142d1be60(manager, 14)`** at `0x14350bf4b`, else stops target mode via `0x142d1e0c0(manager)` at `0x14350bf55`; if `b[manager+0x7b0] != 0` and failure it plays feedback through `0x14356c390`/`0x142e31540`; it also calls `0x1435169d0(r2)` when `b[r2+0x2a] != 0` (`0x14350c01b`).
  - **Move = Target 2001042 "MoveBuilding" → tool 14 MoveBuilding**, shipped keys G / M (`Target:ToggleTargetMode(2001042)`). The click handler is **`0x142fe12c0`** (2806 B; vtable `0x1456f5ae0` slot 13 `0x142fe12a0` and slot 18 `0x142fe12b0` → `0x142fe12c0`). It builds a `CPipetteInfo` copy `s_be8` with **`0x143518510(&s_be8)`** at `0x142fe15aa`, walks the selected-object list `q[t3+0x48]` resolving each handle (`0x143176430(...,64)` at `0x142fe15de`) and adds each old object with **`0x143518d60(&s_be8, r14)`** at `0x142fe15f2`. Then it starts build mode **`0x14314d520(manager, 117653, 1, 0)`** at `0x142fe1ce7` (asset **117653 MultiCopyDummy**), sets `b[manager+0x95]=0`, `i[manager+0x98]=0`, `b[manager+0xa0]=1`, clones the record into `manager+0x170` via **`0x143518a50(manager+0x170, &s_be8, 1)`** at `0x142fe1d15`, sets `b[manager+0xa1] = (i[area+0x87c] == 0)` (`0x142fe1d1f`), and plays move feedback at `0x142fe1d53` (target `0x14e1f4230`, **protected**, body UNKNOWN). Candidate validity `0x142fe2660` (yaw octant match and asset config class `w[r4+0x12] != 5`). Alternate multi/pickup path: **`0x142fd9a60`** (table `0x1456f6180`; event BLD_MoveStart 2 at `0x142fda061`; starts build mode 117653 at `0x142fda07c`) and `0x142fd5010` call `0x143518d60` too (`0x142fd53b4`); their full input wiring was not read → **UNKNOWN**.
  - **What the record (`CPipetteInfo`) carries:** the old object's **BuildingInfo entry** stride **0x60**: `+0x00` Pos `(x,z)` relative to the clicked/dummy anchor, `+0x08` Dir, `+0x0c` GUID, `+0x10` Skin, `+0x14` Variation, `+0x18` IsBluePrint, `+0x19` random-rot byte, `+0x20..+0x2f` object ref (old object's 48-bit ID at `+0x20`, cached entity at `+0x28` = 0 initially; written at `0x143519277` `48 89 5A 20` and `0x143519273` `4C 89 62 28`), `+0x30..+0x3f` second ref, `+0x40` word `0x100`, **`+0x44` ComplexOwnerID** = three branches (`0x1435191c6..229`, stored at `0x143519289` `48 89 4A 44`): part 340 (`0x154`) → `q[part340+0x10]` via `0x143707a40` (`0x143519205`); else part 346 exists (`0x1435191da`/`0x1435191ec`) and `0x1436042f0(part346) > 0` (`0x143519217`) → `q[obj+0x80]`; else 0; and **Polygons entries** (stride 0x60, vector at stamp+0x5f8) built by **`0x1435199b0`** at `0x143519485` with `ComplexOwnerID` at `+0x3c` = `q[mainObj+0x80]` (`0x143519bb6`) — the old drawn fields are reattached to the moved/copied main building through this ID (Job 222 parent confirms the tag format). **Modules are not enumerated or duplicated:** no walk of `ModuleOwner` component 346 (the path only calls `vt2(346,1)` at `0x1435191ec` and checks module count through `0x1436042f0` at `0x143519217` to choose the owner ID). For Move the placement final moves the **same old owner object** (see (e)), so its modules stay attached; for Copy new objects are created (see (e)).
- **(b) While a building is moved, what stands at the old place and how it is drawn.** The old building is **not destroyed and not hidden** at the move click: `0x142fe12c0` only reads old objects via `0x143518d60` (reads of `q[arg2+0x80]`, GUID/Dir/Pos and Blocking getter `0x1429f50d0`; no write to any old object, no call to a destroy function — the call list of `0x142fe12c0` has none of `0x143382190`, `0x143508ad0`, `0x14337f830`, `0x143508d70`), and no hover/ghost state is set on the old object in the read move paths. It remains a live world object at its old position; no code read changes its visual state, so it is drawn by its **normal model draw path** (not `ghost.fx`). **At the cursor** the building in hand is a separate preview object created by **`0x143505b00`** (StateBits 8, shown as visual state 10/8 via `0x14337f830` at `0x143506175`) and coloured by `0x143508d70`; ghost kind 18 (`0x1424bbd1f` `b[arg1+0x6c]=18`, state 10) maps in `0x14257adb0` (case 18 at `0x14257aeff`) to **technique 23**, which in shipped `ghost.fx` is **`GhostMovingHighlight`**; a blueprint preview (record bit 19) is kind 15 → techniques 18 `BluePrintBody` + 20 `BluePrintLines` (already Job 210; re-read in `0x14257adb0`: kind 15 → append 18 then 20 at `0x14257aebf`, case 19 → 24). Our program: not read here (window's job).
- **(c) Cost or refund.** **NOT PRESENT in the read paths**: no construction-cost or refund call appears in the move click `0x142fe12c0`, copy click `0x14350be10`, placement final `0x14351b640`/`0x14351e8a0`, or destroy `0x143382190` (7 direct callers read: `0x142ce0080`, `0x142fdfeb0`, `0x143382050`, `0x1433820c0`, `0x143b9a8e0`, `0x144252110`, `0x144252250`; none of them calls a refund/cost function below the boundary). Shipped DifficultySettings 2002450 `ConstructionCostRefund` exists and is read by `0x142b4ccc0`/`0x142b4cda0` (`RefundPercent +0xc` f32, `FlatValue +0x10` i32, `CostPercent +0x14` f32; shipped Full `RefundPercent 100`, Half `50`, others absent/default 0, `PayCredits FlatValue 500 CostPercent 10`, Job 207 values; `0x142b4ccc0` only called from dataset copy/load `0x142b5d1d0`/`0x142b648d0`, getter `0x143a53540` only from `0x143acd230`). The runtime consumer/formula of these fields was not found (and may be protected) → **UNKNOWN; do not apply Anno 1800's formula here.** Move gives nothing back in the read path.
- **(d) Right click and Escape.**
  - **Right button in build mode (building in hand):** slot 21 **`0x143509800(tool, point*, type = event+0x10, button = event+0x14)`** (`0x1434fbf8a`/`0x1434fc0ed` call it). On **right-button up** (`type == 2`, `button == 2`) at `0x14350990b`: if ColorConfig mode `0x140b5e120()+0x10 == 1` it writes `b[tool+0xd1] = 0` (`0x143509923` `C6 83 D1 00 00 00 00`), `w[tool+0xef] = 0` (`0x14350992a` `66 C7 83 EF 00 00 00 00 00`), and if `b[tool+0x2a] != 0` calls `0x1435169d0` (`0x1435099fd` → clears `b[tool+0x2a]=0`, `0x1435169f2`). On **right-button down** (`type == 1/3`, `button == 2`) at `0x1435099bb`: `tool.vt42()` is `b[tool+0xd1]` (slot 42 `0x142147770` returns `b[arg1+0xd1]`); when it is 0 it plays `0x143515ce0(2, 15, i[tool+8], &point, 1, 0, 0)` (`0x143509a41`) and calls **`manager.vt54(manager)`** at `0x143509a4c` (`manager = 0x140b256b0()`); the slot implementation was not read → whether this leaves build mode is **UNKNOWN** (the call site is PROVEN). Right-button in target mode 14/7 before clicking a building was not traced → **UNKNOWN**.
  - **Escape:** shipped 117 `assets.xml` has no KeyBinding Command with Escape (`about Escape`: 10 hits, all Sequence names + `KeyboardKeyType/Item Escape`); the only exe function reading the text is `0x1439c84b0`, which parses `datasets.xml/KeyboardKeyType` (`"KeyboardKeyType"` at `0x1439c8545`, `"Invalid"` `0x144b8c690` at `0x1439c85d3`, `"None"` at `0x1439c86be`) — a key-name table reader, not a runtime build-mode handler. No build/target function read here reads Escape → runtime effect **UNKNOWN** (GUI layer not read).
- **(e) Does a moved building stand in its own way in 117; the list at `+0x40` of the placement question.**
  - **The load is at `0x14352b56e`, not `0x14352b575`:** in per-pose validator **`0x14352af20`** at `0x14352b56a` `49 8B 46 08` (`rax = q[arg1+8]`, the local question's second pointer), `0x14352b56e` `4C 8B 40 40` (`r8 = q[rax+0x40]` = the list), `0x14352b572` `4D 85 C0` (`test r8,r8`), `0x14352b575` `74 27` (`je 0x14352b59e`), then `0x14352b591` `E8 AA 04 00 00` calls `0x14352ba40(pose, q[q[arg1]+8] asset, r8 list, q[q[arg1]+0x28])`.
  - **Who fills it:** the question context is built in **`0x143529f00`** (fit/snap driver). At `0x14352a0bd` it passes `&rbp_F0` to **`0x1435289f0`** at `0x14352a0c4`. Inside `0x1435289f0`, **`0x1433a3d60(&s_b8, arg1)`** at `0x143528d54` first calls **`0x142fe7300(arg1)`** (`0x1433a3d85`), which for the first thread use initialises the per-thread object at `thread+0x2c60` (`0x14a18b000` at `0x142fe7336`) and calls **`0x142feb4e0(thread+0x2c60, arg1)`** (`0x142fe734e`). `0x142feb4e0` zeroes `arg1+0x38`/`arg1+0x40` (`0x142feb50a/50e`), pops a vector container from the thread pool (`0x14e1b0fa0` at `0x142feb51d`, `t3 = q[t2]` at `0x142feb547`), stores it at **`arg1+0x40`** (`0x142feb5a9`), sets the holder at `+0x38`, and resets the vector empty (`begin = end` at `0x142feb676..678`). Then `0x1433a3d60` calls **`0x1433a4230(&s_b8, q[arg1+0x40], 1 or 0)`** (`0x1433a3ddb` / `0x1433a3e21`), which dispatches by area type to the world-cell object queries **`0x1433a46a0`** (pushes refs via `0x1430a9b90(vector, ref)` at `0x1433a48da`/`0x1433a4a8a`/`0x1433a4c6d` after reading the cell list `0x14f18f460(world+0x3d8, cellKey, 0)` at `0x1433a482c` and filtering with `0x1437c4a40`/`0x1433a3fb0`), `0x1433a5260`, `0x1433a4db0`, or `0x14306bef0` (when context byte `+0x28 != 0`; appends by writing `arg2+8` vector end at `0x14306c390`). Back in `0x143529f00`, `q[temp+0x40]` is moved into the question object `s_188+0x40` at `0x14352a0cc..0x14352a0de` (read `[rax+0x40]`, set source to 0, store in `s_148`). If the placement record has a snap map at `record+0x70` (`0x14352a0b4`), `0x1435289f0` then filters that vector (`0x143528d63..0x143528e9f`); for an ordinary building record `record+0x70` is 0 (record init `0x1435300e0` writes `q[+0x70]=0` at `0x143530137`, decode `0x143530240` never writes it) so the filter is skipped.
  - **What the consumer does with it:** **`0x14352ba40`** (931 B) loops the 8-byte refs (`q[arg3]` begin, `q[arg3+8]` end), resolves each object, gets its Blocking component 338 (`vt2(338)`, getter `0x1429f50d0` at `0x14352bbca`), skips objects with `BlocksBuilding +0x2b == 0` (`0x14352bbdc`), and refuses the pose if the candidate asset/pose overlaps the existing Blocking (`0x1436fbb80` footprint overlap at `0x14352bdd6`, or both-arch rect test `0x14229f7f0` at `0x14352bccb`/`0x14352bd46`). It has **no compare against the source/moved object** and `0x14352af20` passes only the record asset/pose/values.
  - **Is the moved building in the list?** The old building is still a live object at its old place (move click does not destroy or flag it, see (b)); the world-cell query `0x14f18f460` (protected `>= 0x1478ed000`, body NOT read) returns the objects of cells around the candidate footprint; the filter `0x1433a3fb0` (area/object test) has no source exclusion read. Therefore **INFERRED (strong, no exclusion in any read instruction; exact cell body protected UNKNOWN):** while the candidate footprint overlaps the old building's cells and the old building has `BlocksBuilding` set, its ref is in the list and **the moved building stands in its own way**; the same `0x14352ba40` test refuses the overlap. Exact inclusion rule of `0x14f18f460` → **UNKNOWN** at that protected address.
  - **Who ends the old one and when:** **nobody destroys the moved building at placement.** Placement final in build mode 117653 is **`0x14351b640(manager+0x170, ...)`** called from slot 11 **`0x1434fc110`** at `0x1434fc463` when protected `0x14f91dc30(arg1)` returns nonzero (target `>= 0x1478ed000`, trigger rule UNKNOWN; call site PROVEN). In its entry loop at `0x14351be05..0x14351be8b`: `r24 = 0x1437c4a40(entry+0x20)` validates the old object's saved 48-bit ID ref, `0x1437c4d20` caches the live object into `entry+0x28` (`0x1437c4d6a`); if `entry+0x28 != 0` (the moved building), the **same object** `t14 = q[entry+0x28]` is moved to the new pose with **`0x14337e2d0(t14, newPose, newDir, 0, 3)`** at `0x14351be6f` and `0x143383a80(t14, variation, 0)` at `0x14351be83`; it is not destroyed and no new object is created for it. If the ref did not resolve (`r24 == 0`) a fresh object is built with `0x14e35edf0` at `0x14351befd`; if the ref validated but the cached pointer is 0 the entry is skipped (`0x14351be27` → `0x14351c813`). The CPipetteInfo loop in `0x14351e8a0` (`0x14351ece0..0x14351ed9e`) that calls `0x143508ad0(q[entry+0x20])` at `0x14351ed66` and `0x14351ed74` (`0x143508ad0`: `E9 6B 37 42 0C` jmp to protected **`0x14f92c240`**, body NOT read → UNKNOWN what it releases/ends) belongs to **Copy tool** (`0x14350be10` at `0x14350bf0d` is the only caller of `0x14351e8a0`), not to the move build-mode path. Move placement rotates the entry turn: `t = fmod(entryOctantAngle[b[entry+8]] + f[baseObj+0xa8], 2π)`, `t' = fmod(floor((t+π/8)/(π/4))·(π/4), 2π)` (`0x14351bd75..0x14351bdca`, `sinf 0x14076e2d0`/`cosf 0x14076e070`, `fmodf 0x1451e0328`), then `x' = x·cos(δ) − z·sin(δ) + base.x`, `z' = z·cos(δ) + x·sin(δ) + base.z` with `δ = f[baseObj+0xa8]` (`0x14351bc45..0x14351bd3b`). Numeric check: δ = π/2 → cos 0, sin 1, base (10,20), entry (x=2,z=3) → x' = −3+10 = 7, z' = 2+20 = 22 tiles.

#### Address / byte table (address · bytes · what code does in the engine · our program · finds again)
| Address · bytes | What code does (Anno 117) | Our program | Finds again |
|---|---|---|---|
| `0x14350be10` (697 B; call `0x14351e8a0` at `0x14350bf0d`, `0x142d1be60(...,14)` at `0x14350bf4b`, `0x142d1e0c0` at `0x14350bf55`) | Copy/Stamp tool 7 click handler: checks manager `0x140b256b0()`, `w[+0x64]==0`, dynamic-casts tool, resolves `tool+0x58` object, previews `0x143501570`, finalizes CPipetteInfo `0x14351e8a0`, switches to target mode 14 or stops it | not used (not read here) | callers `0x14357e810` (`0x14357e814`), `0x14fa5c380` (`0x14fa5c3a1`); immediates 14 at call site |
| `0x14357e810` (9 B) / `0x14fa5c380` (148 B) | Small wrappers in table entries calling `0x14350be10(arg1+0x18)` at `0x14357e814`/`0x14fa5c3a1`; `0x14fa5c380` also reads input state via `0x140474f10` | not used | table `0x14573f6b8`; call sites |
| `0x142fe12c0` (2806 B; `0x143518510` at `0x142fe15aa`, `0x143518d60` at `0x142fe15f2`, `0x14314d520` at `0x142fe1ce7`, `0x143518a50` at `0x142fe1d15`, `b[manager+0xa1]` at `0x142fe1d1f`) | MoveBuilding tool 14 click: builds CPipetteInfo from selected old objects, starts build mode 117653 MultiCopyDummy, stores record at `manager+0x170`, sets flags, feedback | not used | vtable `0x1456f5ae0` slots 13/18; immediates `0x1cb95` (117653) |
| `0x14314d520` (2253 B) | Build-mode setter: `SetBuildMode(manager, assetGuid, 1, 0)`; called with 117653 at `0x142fe1ce7` | not used | callers `0x142fd5d64`, `0x142fda07c`, `0x142fe1ce7` |
| `0x143518510` (58 instr) / `0x143518d60` (2432 B) / `0x143518a50` (185 instr) | CPipetteInfo init (`+0x20/+0x28` building entries, `+0x5f8` polygons), add old object (GUID/Dir/Pos/Skin/Variation/blueprint, ref at `+0x20` at `0x143519277`, `ComplexOwnerID +0x44` at `0x143519289` from three branches: part 340 → `q[part340+0x10]`; else part 346 with `0x1436042f0>0` → `q[obj+0x80]`; else 0, Polygons owner `+0x3c` via `0x1435199b0` at `0x143519485`), clone into `manager+0x170` | not used | callers in `0x142fe12c0`, `0x143576760` (table `0x14573fac0`), `0x142fd5010`, `0x142fd9a60`; Job 222 parent |
| `0x14351e8a0` (2950 B; `0x14351ea2a` call `0x14351b640`, loop `0x14351ece0..0x14351ed9e`, calls `0x143508ad0` at `0x14351ed66`/`0x14351ed74` with bytes `e8 65 9d fe ff` / `e8 57 9d fe ff`) | `CPipetteInfo::PlaceObjectsFinal` (Copy tool only call site `0x14350bf0d`): places the record via `0x14351b640`, cost/sound UI, then per entry resolves old ref (`0x1437c4a40` at `0x14351ece4`), clears refs and calls `0x143508ad0` (`jmp 0x14f92c240`, protected) | not used | callers `0x14350be10` only; call sites above |
| `0x14351b640` (9946 B; loop `0x14351be05..0x14351be8b`, move call `0x14337e2d0` at `0x14351be6f`, variation at `0x14351be83`, create `0x14e35edf0` at `0x14351befd`, polygon reattach compare `0x14351c8fc`) | Placement finalisation: moves the **same** old object to the new pose when its ref at entry+0x20 resolves (cached at `+0x28` by `0x1437c4d20`), creates new objects when no ref, reattaches field polygons by `ComplexOwnerID` match (`0x14351c8fc`), builds placement records | not used | callers `0x1434fc110` (`0x1434fc463`), `0x14351e8a0` (`0x14351ea2a`); Job 222 parent |
| `0x14337e2d0` (343 B) / `0x143383a80` (88 instr) | `CGameObject::Move` (SetPositionAndDirection) / `SetVariation`: moves the old object to the new place and applies variation | not used | call sites `0x14351be6f`/`0x14351be83` |
| `0x1434fc110` (2756 B; `0x143501570(...,1)` at `0x1434fc3fe`, `0x14351b640` at `0x1434fc463`) | CBuildModeObject slot 11 per-frame ghost tick: previews then calls placement finalisation when protected `0x14f91dc30(arg1)` (>= boundary) returns nonzero | not used | vtable `0x145740910` slot 11 (`+0x58`); call sites |
| `0x14337f830` (1378 B) / `0x143509800` (601 B; right-up `0x14350990b..939`, right-down `0x1435099bb..a4c`, `0x143509923` `C6 83 D1 00 00 00 00`, `0x14350992a` `66 C7 83 EF 00 00 00 00 00`) | Slot 21 input: left up commits `0x143501570`; right up clears `tool+0xd1`/`+0xef` (if color mode 1) and `0x1435169d0`; right down when `b[tool+0xd1]==0` plays sound `0x143515ce0(2,15,...)` and calls `manager.vt54(manager)` at `0x143509a4c`; middle rotates; hover calls `0x14f90fb50` | not used | vtable slot 21 `+0xa8`; bytes above |
| `0x1435169d0` (208 B; `0x1435169f2 b[tool+0x2a]=0`) | Clears `tool+0x2a` and plays/releases deferred cursor/placement sound or marker; called from slot 21 and `0x14350be10` | not used | call sites `0x143509a00`, `0x14350c01b`, `0x143501e5a` |
| `0x14352af20` (2598 B; `0x14352b56a` `49 8B 46 08`, `0x14352b56e` `4C 8B 40 40`, `0x14352b572` `4D 85 C0`, `0x14352b575` `74 27`, `0x14352b591` `E8 AA 04 00 00`) | Per-pose placement validator; loads the question list at `+0x40` (`0x14352b56e`), if non-zero calls live-object check `0x14352ba40`; step 11 after six mask callbacks | not used | caller `0x143529f00` (`0x14352a33c`, `0x14352ace2`); bytes above |
| `0x143529f00` (4125 B; call `0x1435289f0` at `0x14352a0c4`, move vector `0x14352a0cc..0x14352a0de`, move-to-list `0x14352a0de`) | Fit/snap driver: builds footprint rect from record and candidate pose, calls `0x1435289f0` to obtain the object list, stores it in question `s_188+0x40`, then validates candidate poses with `0x14352af20` | not used | callers `0x143502da0` (`0x14350322f`, `0x14350350d`), `0x143150c30`, `0x143383470`, `0x14338c000`, `0x143702b40`, `0x143f5ec60` |
| `0x1435289f0` (2064 B; `0x143528d54` call `0x1433a3d60`, `0x143528d63..e9f` filter) | Prepares per-thread query context and calls `0x142fe7300`/`0x1433a4230` to fill the candidate object vector; optional filter removes entries matching snap-map object | not used | caller `0x143529f00` (`0x14352a0c4`), `0x14352cc10`, `0x14352e920`, `0x14350e960` |
| `0x1433a3d60` (309 B; `0x142fe7300` at `0x1433a3d85`, `0x1433a4230` at `0x1433a3ddb`/`0x1433a3e21`) | Initialises the answer struct's vector from the thread pool and runs the area query that fills it (flag 1 or 0 by branch) | not used | caller `0x1435289f0` at `0x143528d54` |
| `0x142fe7300` (97 B; `0x142fe734e` call `0x142feb4e0`, `0x14a18b000` at `0x142fe7336`) / `0x142feb4e0` (450 B; `0x14e1b0fa0` at `0x142feb51d`, store `+0x40` at `0x142feb5a9`, reset begin=end `0x142feb676..678`) | Per-thread vector provider: lazy-inits `thread+0x2c60` (`0x14a18b000`), pops a vector container from pool `0x14e1b0fa0`, stores it at answer `+0x40`, sets holder `+0x38`, empties it | not used | callers `0x1433a3d60`, `0x1433a4230` etc; addresses above |
| `0x1433a4230` (1127 B; `0x1433a46a0` at `0x1433a43f3`, `0x1433a5260` at `0x1433a445f`, `0x1433a4db0` at `0x1433a448a`, `0x14306bef0` at `0x1433a42ab`/`0x1433a44c9`/`0x1433a4560`) | Area-specific object query filling the vector: dispatches by context/area, resolves candidate refs and appends them (`0x1430a9b90` in `0x1433a46a0`; `0x14306bef0` writes vector end `arg2+8` at `0x14306c390`) | not used | caller `0x1433a3d60` |
| `0x1433a46a0` (1797 B; `0x14f18f460` at `0x1433a482c`, `0x1437c4a40` at `0x1433a4844`, `0x1430a9b90` at `0x1433a48da`/`0x1433a4a8a`/`0x1433a4c6d`) | World-cell candidate query: reads cell object list `0x14f18f460(world+0x3d8, cellKey, 0)` (protected) and appends surviving refs to the vector | not used | caller `0x1433a4230`; addresses above |
| `0x14352ba40` (931 B; `0x1429f50d0` at `0x14352bbca`, skip `b[r4+0x2b]==0` at `0x14352bbdc`, overlap `0x1436fbb80` at `0x14352bdd6`, rects `0x14229f7f0` at `0x14352bccb`/`0x14352bd46`) | Live-object Blocker test over the list: any object with Blocking 338 and `BlocksBuilding +0x2b != 0` overlapping the candidate pose/asset refuses it; no source-object exclusion | not used | caller `0x14352af20` at `0x14352b591`; Job 202 |
| `0x143508ad0` (5 B `E9 6B 37 42 0C`) → `0x14f92c240` (**protected**) | Wrapper jmp to protected function; called from Copy final loop `0x14351e8a0` per old entry; exact effect UNKNOWN | not used | call sites `0x14351ed66`, `0x14351ed74`, `0x1435045f0`, `0x143506630` |
| `0x143382190` (466 B; bit15 `0x1433821a3`, comp 346 loop `0x1433821b0..1db`, queue `0x1511c24c0` at `0x143382354`) | Destroy object with module recursion (component 346 IDs destroyed first); used by Demolish/Delete/destruct paths, not called by move/copy placement | not used | callers listed in Job 207/222; not in read move/copy paths |
| `0x14257adb0` (456 B; kind 15 at `0x14257aebf`, kind 18 at `0x14257aeff` → technique 23) | Ghost kind → shipped `ghost.fx` technique list: kind 0→0,1; kind 15→18,20; kind 18→23 `GhostMovingHighlight`; kind 19→24 | not used | caller `0x14257a8d0` (`0x14257aaf5`) |
| `0x1424bbd1f` (`b[arg1+0x6c]=18`) | Mesh visual-state reader: state 10 sets ghost kind 18 (moving highlight) | not used | caller `0x1424b4110`; Job 210 |
| `0x1439c84b0` (4964 B; `"KeyboardKeyType"` at `0x1439c8545`, `"Invalid"` at `0x1439c85d3`, `"None"` at `0x1439c86be`) | Parses datasets.xml `KeyboardKeyType` key names (including Escape) while loading key name tables; not a build/target input handler | not used | `about Escape`; callers `0x143acd230` (`0x143acd5c9`) |
| `0x142b4ccc0` / `0x142b4cda0` / `0x143a53540` | 117 DifficultySettings `ConstructionCostRefund` entry reader (`RefundPercent +0xc`, `FlatValue +0x10`, `CostPercent +0x14`); runtime consumer not found in read paths | not used | Job 207 shipped check; callers `0x142b5d1d0`, `0x142b648d0`, `0x143acd230` |
| **Protected `>= 0x1478ed000` (NOT read):** `0x14e1f4230` (move click feedback), `0x14f91dc30` (placement-final trigger condition), `0x14f92c240` (Copy final old-entry release), `0x14f18f460` (world-cell object list query) | Bodies not read; exact semantics UNKNOWN | not used | call sites named above |

#### Formulas (whole; Anno 117)
1. **Move placement entry transform (`0x14351b640` at `0x14351bc45..0x14351bdca`).** `δ = f[baseObj+0xa8]` (anchor yaw, radians); `s = sinf(δ)` (`0x14076e2d0`), `c = cosf(δ)` (`0x14076e070`). For entry `(x,z)` (tiles, relative to dummy) and base position `(bx,bz)` = `f[baseObj+0x9c]`, `f[baseObj+0xa4]`: `x' = c·x − s·z + bx`, `z' = c·z + s·x + bz` (tiles). Turn: `a0 = (0, π/4, π/2, 3π/4, π, 5π/4, 3π/2, 7π/4)[b[entry+8]]` (table at `s_628+0x48`, `0x14351bd48`); `t = a0 + f[baseObj+0xa8]`; `v = fmodf(t, 2π)` with `+2π` if negative and `2π→0` (`0x1451e0328` at `0x14351bd75..0x14351bd8f`, `2π = 6.28318548`); `turn' = fmodf(floor((v + 0.392699093)/0.785398185)·0.785398185, 2π)` (`0x14351bdac..0x14351bdca`, `π/8=0.392699093`, `π/4=0.785398185`), range `[0,2π)` multiples of `π/4`. Numeric check: δ = π/2, base (10,20), entry (x=2,z=3) → x' = 0·2 − 1·3 + 10 = 7, z' = 0·3 + 1·2 + 20 = 22 tiles; turn a0=0, f[base+0xa8]=π/2 → v=1.570796, floor((1.570796+0.392699)/0.785398)=floor(2.5)=2 → turn'=1.570796 rad (90°).
2. **Who is the old object (`0x14351b640` at `0x14351be05..0x14351be8b`).** `valid = 0x1437c4a40(entry+0x20)` (bool: saved 48-bit object ref resolves; `0x1437c4d20` writes cached entity `q[entry+0x28]` at `0x1437c4d6a`); if `valid && q[entry+0x28] != 0` → move `q[entry+0x28]` with `0x14337e2d0(pos, dir, 0, 3)`; else if `!valid` → create new with `0x14e35edf0`; else skip. Numeric check: a live moved building has `valid=1`, cached pointer non-zero → same object moved, zero old leftovers.
3. **ComplexOwnerID tie in the record (`0x143518d60`).** `entry+0x44` from three branches (`0x1435191c6..229`, stored at `0x143519289`): part 340 (`0x154`, `0x1435191c6`/`0x1435191d4`) → `0x143707a40(part,&tmp)` = `q[part340+0x10]` (`0x143707aae 48 8B 47 10`; or vt slot when `b[obj+0xb4]&8`); else part 346 exists (`0x1435191da`/`0x1435191ec`) and `0x1436042f0(part346)>0` (`0x143519217`) → `q[obj+0x80]` (`0x143519220 48 8B 8E 80 00 00 00`); else 0 (`0x143519229` global `0x145725a28`); each field polygon entry `+0x3c = q[mainObject+0x80]` (`0x143519bb6`) for selected modules whose `Polygons` category != 3 (`0x143519485` → `0x1435199b0`); at placement `0x14351b640` matches polygon `+0x3c` against `entry+0x44` (`0x14351c8fc` compare of 48-bit IDs) to reattach fields. Numeric check: old owner ID `0x0000_2c45_0000_00c2`, its 5 fields all carry the same value at polygon `+0x3c`; compare equal → reattached.
4. **Right-button state reset (`0x143509800` at `0x14350990b..0x143509a4c`).** Right-up: if `i[0x140b5e120()+0x10] == 1` then `b[tool+0xd1] = 0`, `w[tool+0xef] = 0`, and if `b[tool+0x2a] != 0` → `0x1435169d0` (`b[tool+0x2a]=0`). Right-down: if `(b[tool+0xd1] via vt42 0x142147770) == 0` → play sound `(2,15)` and call `manager.vt54(manager)` (slot body not read). Numeric check: with `b[+0xd1]=1` right-down does nothing; with `0` it takes the call path.

#### Old-doc marks to place (old text kept; read again today)
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3040` (Job 169 table row 20 "Copy ... rule: open, job 171" already marked earlier) and `:3038` Job 207 copy text "`0x14351e8a0` ... CPipetteInfo::PlaceObjectsFinal; stores records in its vector at `+0x70..+0x78` ... Copy-with-module behaviour in 117 not isolated → UNKNOWN": **confirmed + refined 2026-12-30 (Job 223)**: `0x14350be10` is Copy tool 7 click handler; `0x14351e8a0` called at `0x14350bf0d`; it calls placement final `0x14351b640` at `0x14351ea2a`; record moved/moved object rules in "Job 223".
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3039` ("Move ... destroy of originals at placement remains UNKNOWN") and `:3947` Job 207 Move paragraph ("Destroy of originals when placement final runs (`0x14351e8a0`/vt20 `0x14f905140`) **UNKNOWN**"): **refined 2026-12-30 (Job 223)**: move placement final is `0x1434fc110` → `0x14351b640` at `0x1434fc463`; it moves the **same old object** via `0x14337e2d0` at `0x14351be6f` (no destroy); `0x14351e8a0` is called only by Copy tool; its old-entry release wrapper `0x143508ad0` jmps to protected `0x14f92c240`.
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3949` ("Runtime refund consumer/formula UNKNOWN ... Move gives nothing back in the read path"): **confirmed 2026-12-30 (Job 223)**: no cost/refund call in the read move/copy/placement/destroy paths; DifficultySettings reader exists; formula UNKNOWN (do not carry 1800's).
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3980` table row `0x14351e8a0`/`0x14f905140`: **confirmed/refined 2026-12-30 (Job 223)**: `0x14351e8a0` final calls `0x14351b640` and `0x143508ad0` loop; exact target `0x14f92c240` protected.
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:780` (placement finalization `0x14351b640` note "uses existing ModuleOwner registrations ... only to filter/remove modules overlapped"): **confirmed 2026-12-30 (Job 223)**; add it also moves the same old object when the record ref resolves (`0x14351be6f`).
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:2602` slot 21 "mouse up + left → PlaceObjects; hover path" and Job 207 right-click: **refined 2026-12-30 (Job 223)**: right-up/right-down branches at `0x14350990b..0x143509a4c` (`b[tool+0xd1]`/`w[tool+0xef]`, `0x1435169d0`, sound 15, `manager.vt54`); Escape: no KeyBinding command, only `0x1439c84b0` key-name parser.
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md` Job 142/143 notes (move click guess, "destroy at placement final UNKNOWN" line 2972/2975 region): **confirmed 2026-12-30 (Job 223)**: click `0x142fe12c0` fields as in Job 207; placement moves same object (`0x14351b640` at `0x1434fc463`), does not destroy it.
- `docs/anno117/engine/rendering/ANNO117-06-SHADERS.md:952` kind 0x12 moving → techniques: **confirmed 2026-12-30**: `0x14257adb0` case 18 at `0x14257aeff` sets technique 23 (`GhostMovingHighlight`); preview state 10 writes kind 18 at `0x1424bbd1f`.

#### Unknown / not read
- `0x14f18f460` (world-cell object list) protected >= `0x1478ed000`: exact filter/inclusion of the old moved building inferred (live object in cell) but body not read → **INFERRED**.
- `0x14f91dc30` (trigger of placement final in slot 11), `0x14f92c240` (target of `0x143508ad0` in Copy final loop), `0x14e1f4230` (move click feedback) protected → **UNKNOWN**.
- Right-click in target mode 14/7 before picking a building, and GUI-layer Escape handling → **UNKNOWN**.
- `manager.vt54` slot body (called at `0x143509a4c` on right-down) not identified → **UNKNOWN**.
- Runtime consumer of DifficultySettings `ConstructionCostRefund` (117 cost/refund formula) → **UNKNOWN** (not present below boundary in read paths).
- How Copy tool fills `manager+0x170` CPipetteInfo before `0x14350be10` (candidate caller `0x143576760` table entry `0x14573fac0`) → **UNKNOWN**; Move click fill path is proven in `0x142fe12c0`.
- Old-object look on the 117 move path: no ghost/hover state write found in read code → old building stays normal (PROVEN absence in read call lists; renderer draw not traced).
- **Ran 2026-12-30:** `117 about/short/code/bytes/callers/refs/slots` on `0x14350be10`, `0x14357e810`, `0x14fa5c380`, `0x142fe12c0`, `0x14314d520`, `0x143518510`, `0x143518d60`, `0x143518a50`, `0x14351e8a0`, `0x14351b640`, `0x1434fc110`, `0x14337e2d0`, `0x143383a80`, `0x143509800`, `0x1435169d0`, `0x142d1e0c0`, `0x14352af20`, `0x143529f00`, `0x1435289f0`, `0x1433a3d60`, `0x1433a4230`, `0x1433a46a0`, `0x1433a5260`, `0x1433a4db0`, `0x14306bef0`, `0x142fe7300`, `0x142feb4e0`, `0x1433a3fb0`, `0x1433a3af0`, `0x14352ba40`, `0x1437c4a40`, `0x1437c4d20`, `0x143508ad0`, `0x143382190`, `0x14257adb0`, `0x1424bb7b0`, `0x1439c84b0`, `0x142b4ccc0`, `0x143a53540`, `0x14076e2d0`, `0x14076e070`, `0x1451e0328`, `0x142147770`; shipped `assets.xml`/`datasets.xml` Escape check via `about Escape`; no game frame, no viewer run, no Binary Ninja.
