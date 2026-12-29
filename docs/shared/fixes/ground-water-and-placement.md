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
