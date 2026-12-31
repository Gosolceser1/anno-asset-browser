# Cloth, wind and plants (Anno 1800 + Anno 117)

Cloth solver, banners and sails, plant and grass sway.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Sails, banners and swaying plants](#sails-banners-and-swaying-plants)
- [Cloth levels](#cloth-levels)
- [The wind, Anno 1800 (2026-12-23)](#the-wind-anno-1800-2026-12-23)
- [Sails of what moves, Anno 1800 (2026-12-28)](#sails-of-what-moves-anno-1800-2026-12-28)
- [The wind, Anno 117 (2026-12-23)](#the-wind-anno-117-2026-12-23)
- [Sails and flags, Anno 117 (2026-12-24)](#sails-and-flags-anno-117-2026-12-24)
- [Sails that are taken in, and cloth that blows by itself, Anno 117 (2026-12-24)](#sails-that-are-taken-in-and-cloth-that-blows-by-itself-anno-117-2026-12-24)
- [Colours of placed props, Anno 1800 (2026-12-24)](#colours-of-placed-props-anno-1800-2026-12-24)
- [Plants and grass on decals, Anno 117 (2026-12-24)](#plants-and-grass-on-decals-anno-117-2026-12-24)
- [The wind on cloth whose object stands turned, turns, or shares its movement, both games (2026-12-27)](#the-wind-on-cloth-whose-object-stands-turned-turns-or-shares-its-movement-both-games-2026-12-27)

## Open issues

- DONE, from "Cloth levels": colliders of Anno 1800 cloths (CollisionIndex), since 2026-12-25, see there. RIPPLES_ENABLED is drawn since 2026-12-24 ("Ripples in the surface of cloth, both games").

Also open, inside an entry:

- "Sails, banners and swaying plants": search for "is OPEN there"

## Sails, banners and swaying plants

- FIXED (1800 CLOTH drawn flat in bind pose): sails, banners and flags now move in the viewer. Engine: the motion is the CPU solver (CClothManager, ANNO1800-04-RDM-MESH-SKELETON.md section 8); 1800 cloth.fx (game data/shaders/fx/cloth.fx) only reads the simulated positions from cClothSimVertices, and its cClothRippleTex is a pixel-shader normal effect that moves no vertex. The C4b stream on cloth meshes is the per-vertex pin/flag word (b0 >= 128 or white pins; b2 rope ribbon sides; b1 group; b3 tear level). app/cloth_1800.py ports the step (Verlet with gravity and wind along the normal, tether to the nearest pin at 1.2 x the path, 1 Jacobi edge pass at LOD 0 damped 0.5^(30 dt), pins lerped back; 66 ms cap; the 1800 global-wind gust formula) from the anno-editor port (formats/src/cloth.rs), whose order matches section 8.4. viewer_cloth.py runs one state per cloth primitive on the playback clock (ambient wind = 1800 Moderate 1.111 along +X, mirrored with the 1800 X mirror) and gl_viewer.update_cloth rewrites those corners with glBufferSubData. 117 cloth stays in bind pose (only 1800 materials get clothSim). The viewer's C4b note now says "cloth pin flags" for CLOTH entries (the record had no cloth key, so it said "engine use unknown"), and a CLOTH entry is drawn two-sided even when its material names only a diffuse. Game data (tools/dev/audit_cloth_1800.py): 1,251 entries in 415 cfgs, every mesh carries C4b and at least one pin, none fully pinned, 2 s under wind: 0 diverge, pins at rest, 1,209 move; median 25 particles (max 768), step 0.07 ms median (2.2 ms max). Clipper sails: 25 particles, 10 pins, up to 25-37 cm of motion in 3 s (residual 0.02). Not done: the ripple normal texture, colliders (masts), damage tearing, finer LODs near the camera, and the local-wind mode (1,209 entries allow it; the instance flag that turns it on is not traced, so all use the ambient wind). Checked in the 1800 exe (Anno1800.exe.bndb): colour decode sub_141c7ea10 is the same rule byte for byte (b0 bit 7 pins, white = b0..b2 255 drops group and merge; b0 bit 6 also marks up to two vertices that give a direction, unused here), step sub_141c850e0, Verlet sub_141c830a0, Jacobi pass sub_141cf0d80, apply sub_141c83590, wind sub_141d86930 (the global and local formulas match), reset sub_141c84da0. Two fixes from it: the step runs int(1.3^lod*3-1)-2 plain passes plus one measuring pass, so LOD 0 relaxes once per frame (not 3+1), and sub_141c830a0 rescales the rotated gravity and wind to their own length, so the placement scale does not touch forces. Tests: tests/test_cloth_1800.py.
- FIXED (117 grape vines flat green quads + 117 tree trunks swaying, 2026-12-10): (1) 117 model_pbr.fx defines USE_ALPHA_REF like 1800 (model_common.fxh:535 MSAA test, :595 prepass), so ShaderID 8 discards texels below MATERIAL_ALPHA_REF with no CFG flag; the viewer only did this for 1800. field_grapes vine diffuse has 77 % of texels below 0.3, so its cards were solid quads. Now 117 ShaderID 8 is MASK at 0.3 too (the 3 vine materials verified MASK 0.3 in the built package). (2) model_base.fxh:35 turns on the vertex colour for MODEL_TREE_SHADER / APPLY_COLOR_ON_LEAFS_ONLY (all model_tree.fx), ENABLE_CAM_DEPEND_ALPHA, PLANT_VERTEX_AO_ENABLED, MATERIAL_BLEND_ENABLED and VERTEX_COLOR_WIND_RIPPLES_ENABLED, and C4b.r is the "trunk/leaf mask" (:136). The viewer only read it for the two terrain/pivot flags, so tree bark got leaf mask 1 and took full branch + ripple motion. field_olives bark now: 0 cm at the base, 0.7-0.8 cm max in the lower metre (was 5-7 cm), leaves unchanged. Tests: test_default_shader_alpha_test (117 cases), test_plant_wind_117 (mask rule, bark from colour, base stays put). Full suite 1,107 OK.
- FIXED (117 plants still, 2026-12-10): Anno 117 vegetation now sways in the viewer (app/plant_wind_117.py, through plant_wind_1800's vertex stream as modes 4/5 plus a fourth attribute a_wind3, location 8). Scope from a scan of every 117 CFG: ShaderID 21 grass (1,890 materials), 22 plant (9,628), 23 tree (1,382) define ENABLE_WIND_MOVEMENT (model_grass/plant/tree.fx); 256 of them set ENABLE_RIVER_PLANT. Transcribed from 117 shaders.rda: model_common.fxh:263-287 -> functions_wind.fxh ComputeWind (:214; LeafRippleSpeedTree :184 with TeaRand functions.fxh:1046, BranchWind :168, GlobalWindSpeedTree :137, WindGustStrength :61 from cWindTex data/base/graphics/engine/noise/wind_texture.dds and cNoiseTex2 noise01_0.dds), the per-material Wind [ModelPlant] block (defaults GetDefaultModelPlantMaterial :120), the wildfire lerp every plant effect compiles (saturate(0 + 0.3): 70 % of the sway), ColorBoost on the albedo (:1038), and functions_vegetation.fxh ComputeRiverMovement (:68). Leaf mask = C4b .r only with VERTEX_COLORED_TERRAIN_ADAPTION / _LOCAL_PIVOTS (model_base.fxh:29; 5,675 materials), else 1. Wind: <WindStrength> 1.111 (76 of the 117 ambients), direction (1, 0) (no ambient authors one; anno-editor's 117 port uses (1, 0)). Stated choices, no shipped value: GetWindDistanceFactor (fade 30-100 FOV-scaled m from the camera) is taken as 1 because FOV.w is unknown; trees never author cWindColorBoost, taken as 0. 117 materials keep cDiffuseColor (no 1800 plant tint). 117 packages carry the Anno1800MirrorX root like 1800, handled. Checks: tests/test_plant_wind_117.py (25: settings, cfg record, hand-worked bend / pivot / river / TEA values, corner layout, river axis, glb material + engine maps, package rebase of gustTexture, cache key, GL readback vs CPU incl. TeaRand bit-exact, gust textures, mirrored packages; GL vs CPU < 2e-4 m without the ripple, whose 4e5-rad float32 phase is bounded by its 4 mm amplitude). Real renders (headless MeshViewer, t=0 vs 1.5 / 3 s): acacia_01 13-20 % of pixels, wall_01_corner_360 1.3-2.8 %, wall_01_o 3.4-4.9 %, same clock twice 0 pixels; acacia (0.94 m tall at scale 1) sways up to 8 cm. Full suite 1,101 OK. River plants (178 CFGs, e.g. cdlc02 waterplants/blue_lotus_01: all 214 triangles mode 5, no gust maps as ComputeRiverMovement reads none): 11-16 % of pixels, same clock twice 0. Known, not fixed: decode_image upscales the 256 px cWindTex 4x (Lanczos, non-wrapping) before the viewer fits it to 512; against the source DDS that shifts the gust factor by 0.15 % on average, 1.4 % at worst, so it is left in the shared decoder. 117 PROP_TINT_ENABLED (model_common.fxh:240 ApplyPropTint, functions_vegetation.fxh:5: the 1800 tint formula, multiplied into the object colour on every vertex) is not ported: of all 117 CFG materials only one enables it (base celtic bush_fern_03.cfg, ShaderID 22) and its cPropTintTex is empty, so it tints nothing in the shipped data. Review fix (same day): the river direction was reversed on every mirrored model (every package of both games): _note_117 treated the viewer matrix as S M S, but it is S M (Anno1800MirrorX root over the placement, as centre_x already assumed), so the game +x axis is (matrix[0] * mirror, matrix[2]), functions_vegetation.fxh:75. Test test_river_direction_under_the_package_mirror; suite 1,102 OK.
- FIXED (plants still): 1800 Plant and Grass props now sway in the viewer's vertex shaders (app/plant_wind_1800.py, included by every gl_viewer VS incl. shadow and skinned), transcribed from the shipped shaders: prop_plant.fx:461-468 + functions.fxh:728-762 ComputeWind (leaf 0.06 x scale.y x foliage mask = first byte of _ANNO_C4B_0, trunk 0.25 x scale.y), prop_terrain_object.fxh:350-362 for Grass (jitter along the wind, leaf 0.05 x scale.y x pos.y, trunk 0.4 x scale.y x 8), and FARM_FIELD_WIND functions_prop.fxh:230-301 ComputeFieldWind with cNoiseTex2 = noise01 and the cWindColorBoost albedo boost. ComputeWind is live (the commented copy in functions_prop.fxh:221 is an older overload), which settles ANNO1800-12 §O 9; the .prp cTrunkWindDeflection / cLeafWindDeflection are not read by the shader. Wind = Moderate WindStrength 1.111, direction (1, 0), in game space (positions un-mirrored from the viewer's X mirror and back); the clock is the viewer playback clock. 117 is untouched (glb_materials gates plantWind on game 1800). Verified: GL readback of the viewer's GLSL vs the CPU reference < 2e-4 m for plant, grass and field wind (nearest-texel noise; linear filtering adds < 1 % of a gust from GPU weight precision); real scenes rendered at t = 0 / 1.5 / 3 s: Ruined village soil 01 29,668 wind triangles, 2.5 % of pixels change (palms, bushes, grass, fields only), Heavy colony 01 module slot 01 1,670, 0.22 % (only its bushes); same t twice is pixel-identical. Test: tests/test_plant_wind_1800.py.
  - FIXED (review of the plant wind): (1) sway kept every vegetation scene redrawing ~30 times a second forever (the fans-loud bug water had): plant wind now follows the water idle rule (stops 20 s after the last input, Play checkbox shown) and resumes at the clock it stopped on instead of popping ahead; (2) prop_decal_detail.fx (1,150 "Decal Detail" PRPs) runs the same grass ComputeWind (:253-262, no FARM_FIELD_WIND branch) and was drawn still; (3) plant_wind_1800.py decides the GLB plantWind record but was not in CONVERSION_MODULES, so its changes would not reach cached GLBs; (4) the wind vertex buffer was not deleted with the renderer. Checked, fine: foliage mask byte order (palm trunks 0.00, fronds 0.90-0.94, dead trees 0), noise01_0.dds is the picked cNoiseTex2 (the shared decoder smooth-upscales it, as for water). Pick and water-depth passes reuse the frame's wind uniforms (picking hits the swayed pose). Farm fields (production_colony02_01 package + field_01): field wind (mode 3) runs, 15-25 % of pixels change in a field close-up, gusts lean ~1 m crops by up to ~1 m (5 x 1.111 x height factor x noise, the shipped formula); the dark patches inside the field are there at t = 0 too. Wind data build: 2-6 ms. Skinned path: hacienda_main_01 (the only 1800 building cfg with both clips and plant props) draws with the skinned program and its palms and hedges sway (0.73 % of pixels). The wind buffer build there took 45 ms of the Tk thread; non-plant blocks are now zero-filled in one step (19 ms, output identical). Checked, not a bug: plant cutout at cAlphaRef matches prop_plant.fx (no MSAA: AlphaTest(a, alphaRef); with MSAA the A2C midpoint is (0.5 + ref) / 2; the x0.25 test is only an early out). Dark patches in farm fields, checked, not a bug: the plant diffuse textures themselves have 10-12 % near-black texels (< 40/255) above the cutout; front faces render 13.6 % dark pixels, back faces 21 %. prop_plant.fx declares SV_IsFrontFace but never flips the normal, so back faces are not lit differently in the game either; cDiffuseColor on field PRPs is 1.0 (16 use 1.181) and is read into the prop colour.
  - FIXED (material colour in gamma space): the viewer multiplied cDiffuseColor (baseColorFactor) into the texture before decoding sRGB, so every non-white factor drew as factor^2.2 (1.18 -> 1.44; the DIFFUSE_ENABLED=0 constant 0.5 -> 0.22). model_common.fxh:325/385 and prop_plant.fx multiply after GammaToLinear, as glTF does. Now albedo = decode(tex) x factor. Affects every material with a non-white factor, models included. Anno 117 checked too (shaders.rda data/shaders/include/model_common.fxh:731): Albedo = Diffuse.rgb * DiffuseColor after the linear (sRGB-format) sample, the same order, so the fix is right for both games. CORRECTED (2026-12-23): the order was right, but the colour itself also has to be raised to 2.2, which both engines do before the shader; until then colours drew too bright. See [rendering and materials](rendering-and-materials.md#material-colours-in-the-viewer-2026-12-23).
  - CORRECTED (2026-12-23): multiplying after the decode is right, but the factor itself must be made linear too (both exes, value type `color`): see [blender-and-export.md](blender-and-export.md#open-in-blender-looked-soft-and-flat-2026-12-23).
  - FIXED (1800 vegetation tint): prop_plant.fx:578 applies cDiffuseColor only where foliageMask > 0 (trunks keep the texture colour); prop_grass (prop_terrain_object.fxh:423) and prop_decal_detail.fx:289 never read it. 225 of 488 Plant PRPs and 40 Grass PRPs carry a non-white value (0.86-1.65). The viewer tinted whole materials. Now: plant_wind_1800 passes the interpolated foliage mask (v_wind_tint) and the fragment tints where it is > 0; 1800 Grass / Decal Detail materials get a white factor in glb_materials. Open: the engine-set per-instance ObjectColor (UnpackPropColor; cfg <Prop> entries carry no colour, only FileName/Position/Rotation/Scale/Flags), the island terrain tint (cUseTerrainTinting) and decal detail's x2 are not modelled. Evidence (Downloads/docs/anno1800: 12-PROPS-RENDER §4.4, 03-CFG-OBJECT-CONFIG §O 1, 07-ISLAND-DOCUMENTS PropGrid): the colour is the island's PropGrid/Instances/None/Color (0..2, packed /127.5 then GammaToLinear); example islands hold 1.0 and values near 0.51-0.58; how cfg-embedded props get theirs is OPEN there. Left at neutral 1.0: applying decal detail's x2 against an unknown instance colour would double those props on a guess. Binary follow-up (Anno1800.exe, 2026-12-10): ANNO1800-11-VEGETATION §5 proves from a frame capture that the instance colour is the PRP's own <Colors> palette (Color0..N, packed authored*127.5; generated vegetation picks entry hash & 0xf, stored in the instance flag word +0x80 bits 6..9 by FUN_141f02fa0; a PRP without <Colors> sends quiet-NaN 0x7fc00000). The packer itself was not found: the only 127.5f (0x1582274a4, in the protected .text1) has no RIP-relative SSE/AVX operand and no immediate use anywhere in the executable sections (scan of the 430 MB image), and the instance allocator sub_141e92ec0 does not set the palette bits. So the palette entry, if any, used for props placed inside a building cfg is still unknown; next step would be a frame capture of a placed building. Palette check (same day): Plant 228/488, Grass 42/49, SimplePBR 56/1464 PRPs carry <Colors> (entry mean 0.70 / 0.78 / 0.76, median spread inside a palette 0.09); Decal Detail 0/1150, so its x2 never meets a palette. IslandEditor-Old applies the palette to building placement parts with a position hash (PropModels.PlacementLoad.cs:585-590, labelled a viewer rule). But of the five instance colours VEGETATION §5 lists from the capture, only 0xff454e3c equals a PRP palette entry (mountain_jungle_tree_01.prp 0.541/0.616/0.467); the other four match none of 3,405 PRPs (3,435 in the archives). So "instance colour = a palette entry" is not established for most instances (island PropGrid Color is the likelier source), and the viewer keeps the neutral 1.0: a palette tint would darken about half of all vegetation by ~2x (0.70^2.2 = 0.46) on a rule that fails 4 of 5 captured samples. Tests: tests/test_plant_wind_1800.py (GL readback of the mask, glb factor per type and game).
  - FIXED (package merge dropped nested texture indices): package_glb._rebase_material rebased alphaFade but not water (flow/foam/noise) or plantWind (noise, propTint) texture indices, so in every cfg package those maps were whichever part texture held that index (agriculture_01_field_04: the unrebased propTint index 2 landed on the package's noise01, 128x128, instead of field_noise_01, 256x256). Farm-field gusts and package water sampled the wrong image. Now ANNO_NESTED_TEXTURE_SLOTS lists all three. Audit: every texture index glb_materials writes (annoNormal/annoMetal, dye/glow masks, splat, alphaFade, water, plantWind) is now rebased. Checked on s02_fountain_elephant_2x3_01: the water noise is noise01 (128x128, mean RGB 0.076/0.387/0.387, same as an independent decode) and the foam is foam01 (mean 0.23/0.26/0.05 vs 0.232/0.26/0.054). Test: tests/test_plant_wind_1800.py.
  - FIXED (1800 crop prop tint): prop_plant.fx:491-505 PROP_TINT_ENABLED (36 Plant PRPs, all field_noise_01, BC7_UNORM 256x256, tiling 0.79-10, intensity 0.35-0.65) tints foliage by lerp(1, map(xz / 256 * tiling, v flipped), intensity) at the rigid world position. The loader now keeps the DDS size in the PNG (annoSourceSize; textures are fitted to 1024), glb_materials records plantWind.propTint, and plant_wind_1800.apply_prop_tints samples it per corner on the CPU after the model is read (a_wind2, location 7). agriculture_01_field_04: 240 corners, tint 0.61-0.77, worst difference to an independent sample of the game DDS 0.008. The world origin is the package origin, not the island's, so the pattern is offset from the game's. Tests: tests/test_viewer_idle_loop.py (+3), tests/test_plant_wind_1800.py.

## Cloth levels

User: "every banner doesnt swing naturaly like in the game", hospital GUID 6355.

- CAUSE: the viewer simulated only the authored mesh (level 0, the coarsest; its comment called it the closest). flag_02.rdm has 16 points and one relaxation pass, so it swung as a flat board and slid up to 13.6 cm sideways.
- PROVEN (Anno1800.exe): level = int((1 - clamp((distance - 20) * k / 60, 0, 1)) * 7), one step every eighth frame (`0x141d88420`); level n + 1 splits edges longer than 0.5 / 1.3^n m, longest first (`0x141c7fe80`, `0x141c7c330`); midpoints average their ends, take the shorter tether plus half the edge, and are pinned only on an edge whose groups (b1 >> 4) differ by one (`0x141c7efd0`, `0x141c7d110`, `0x141c859c0`); passes int(1.3^level * 3 - 1) - 2 plus one; all cloths drop a level above 320000 edge passes (`0x141d863b0`).
- FIXED: `cloth_refine` (then `cloth_refine_1800`) splits, `cloth_levels_1800` reads the level constants from the installed exe, `viewer_cloth.refine_parts` draws and simulates the finer triangles.
- MEASURED (hospital banner, app path): 127 points at level 7, sideways drift 13.6 -> 3.5 cm at 60 fps, 2.9 ms per banner and step (was 0.06).
- LIMIT (since 2026-12-25): with rust/cloth the game's own, 320000, read from each exe (1800 `0x141d8659d`, 117 `0x14acd6350`). It counts the edges of a level (mesh +0x180: 1800 `0x141c7e39d` and `0x141cf0da9`, 117 `0x14231119b`) times its passes. Without the library `STEP_BUDGET` stays at 12000; the log says when a level is lowered ("cloth level lowered"). The clipper at full screen keeps 160 pictures a second; its cloth costs 1.0 instead of 0.4 ms.
- COLLIDERS, Anno 1800 (2026-12-25). SEEN: masts stuck through nearly every square sail, because `cloth_1800` ignored `<CollisionIndex>`.
  - PROVEN (Anno1800.exe): reader of `<Collisions>` `0x141c949a0` (Length, Radius; Extents.x, .y, .z), name table `0x1451f0840` (Plane, Cylinder, Sphere, Box). The driver `0x141d88420` fills the list of a cloth (+0xd8) with the shapes its `<CollisionIndex>` (`0x141c931b0`, kept at +0xd0) names, if they are on (bit 0 of +0x38). The step `0x141c850e0` goes over that list behind the pins (`0x141c85842` to `0x141c8594e`).
  - PROVEN: space `0x141c87d70`; pushing in slot 4 of the vtables `0x1451f0470` (Plane), `0x1451f0500` (Cylinder), `0x1451f0868` (Sphere), `0x1451f0548` (Box). Compared loop by loop with 117: the same rule. Margin: half the longest edge (+0x218, written at `0x14f90ca20`), at most 0.25 / 1.3^(level - 1); a plane has none. The three numbers are read from the installed exe; without them the cloth hangs on nothing (reported).
  - PROVEN (installed Anno 1800 exe, 2026-12-26): bit 0 of +0x38 is NOT set when the file is loaded. The runtime COLLISION part class
    (table `0x1451efd08`, slot +8 `0x1407d2170` returns 9) starts with `+0x38 = 0` (constructor `0x141c94160` at `0x141c941a6`;
    reset `0x141c94230` at `0x141c9424c`) and `+0x40 = 0`. Its shape pointer `+0x40` is built later by `0x141c946d0` from config
    `+0x10 -> +0x68` (the `CollisionType` shape object, pools at global `0x1462BC7F8`). The sole writer of bit 0 is the part update
    `0x141c94270` (`ZCC::vfunc11`, slot +0x58 of `0x1451efd08`): it clears bit 0 at `0x141c94284` (`and dword ptr [rcx+38h],0FFFFFFFEh`),
    returns false if the config byte at `+0x18` has bit 0 (`0x141c9429f`), a child check fails (`0x141c942c0..c8`), or `+0x40` is null
    (`0x141c94361..68`); otherwise it copies the current state record's place/turn into the shape object (`+0x10`, `+0x20`, at
    `0x141c94383..97`) and sets bit 0 (`mov ecx,[rdi+38h]; or ecx,1; mov [rdi+38h],ecx` at `0x141c9439b..a1`). The same call also clears
    bit 0 of the state record's `+0x38` at `0x141c942a7` before testing. The parent FILE runtime `ZCR::vfunc11` `0x141ca0d00` calls its
    children's slot +0x58 (`0x141ca0e5d`), so this runs whenever the placed object's scene part is updated with a state record.
  - PROVEN: the cloth list filler `0x141d88020` (called from cloth `UpdateLOD` `0x141d863b0` at `0x141d864b7`, before the level
    update `0x141d88420`) reads `test byte ptr [rbx+38h],1` at `0x141d882db` and adds `[rbx+0x40]` to the cloth's collision list only
    when bit 0 is up (`0x141d882e1..0x141d88311`). So a shape is on only while its COLLISION part passes the part update (not hidden
    by state/config) and its shape object exists; it is dynamic per update, not a load-time flag. For a visible part with no hiding
    condition it is already up before the same frame's cloth step runs.
  - INSIDE A BOX (2026-12-26, found by `anno_research both sweep cloth`): PROVEN (Anno 1800, box push `0x141c85f90`): the radius is divided by the distance (`0x141c86752`) also when that is 0, and the step begins a cloth whose error is no number anew (`0x141c852db`). In the Rust program two cloths vanished every other step by it (sail_7 of `kontor_02.cfg` in cdlc15, a flag of `powerplant.cfg` in eoy21). A corner exactly inside stays where it is now: our rule, as the rounding of the game seldom gives 0. The tent of storyisland_02 (3.12 times as large as its .rdm) begins anew in every step, as by the rule of the game its edges keep the lengths of the .rdm.
  - FIXED: `cloth_colliders.py` (was `cloth_colliders_117.py`) serves both games; `Collider.placed` puts a shape into the view, where 1800 cloth is simulated.
  - MEASURED: 448 of 448 named shapes in 145 of the CFG files looked at are found. All 31 vehicle files with such cloth, wind from two sides: 371 free sail points inside a shape before, 0 after, no cloth starts over, no extra time. Not covered: points that are pinned stay where the file has them.
  - TESTS: `test_cloth_1800` ColliderTests, `test_cloth_solver` (Rust and Python the same).
- **The level by distance** (2026-12-26, Rust program only; tests, no picture yet). PROVEN in each exe on its own:
  - Wanted level = int((1 - clamp((distance - 20) x view factor / 60, 0, 1)) x 7). 1800: `0x141d88562` to `0x141d88591`, view +0x6f4; 117:
    `0x14acf73ed` to `0x14acf7413`, view +0x694. The distance goes to the place that the cloth stands at, the same field that the wave of the wind
    uses (1800 +0x90: `0x141d88508`, `0x141d86e2a`; 117 +0xd0: `0x14acf739c`, `0x1425336e4`).
  - One level at a time, and only in one of eight steps (1800 `0x141d88441`, `0x141d8862f`; 117 +0x228, `0x14acf7491`). Cloths that share a simulation
    take the finest of theirs (`0x141d88678`, `0x14acf74c8`). Above the limit every one goes down one (`0x141d865d4`).
  - Going finer: each new particle starts halfway between its two, and stands still for that moment (its last place is the same one); going
    coarser the first particles go on as they are (1800 `0x141c85190` to `0x141c85257`, 117 `0x142310cd4`).
  - Built in `rust/cloth/src/moving.rs` (`goes_to`, `fills`), `mesh.rs` (`Sheet::coarser`: a coarser one has the first vertices and particles of a
    finer one), `rust/app/src/cloth/swings.rs` (`next`, `chooses`). The card keeps the finest mesh; what the coarse one does not have lies on its
    lines, so the picture is that of the coarse mesh and nothing is loaded anew.
  - Not as in the game: it begins on the finest level; the finest that is drawn is still found once, as if all cloths were near; the cloth of the guns of
    a show stays fine.
- CLOSE, not exact, in the Python program: the level does not change with camera distance; UniqueSimulation 0 instances do not share one simulation. The slow gust is added since 2026-12-23, see "The wind, Anno 1800".
- TESTS: `test_cloth_1800` RefinedClothTests (4) and two ViewerClothTests.

- Seen 2026-12-26 from near: clipper (1800) and roman_ship_01 of the naumachia (117) look as before. A coarser level far away was not
  yet looked at. `the_numbers_of_both_games_are_read` (files/src/cloth/mod.rs, needs ANNO_GAMES) checks the numbers in both exes.

## The wind, Anno 1800 (2026-12-23)

Item 29 of the work plan. One wind blows on plants, cloth, things that turn with the wind and the cloud shadows.

- PROVEN (heading, Anno1800.exe scheduler 0x1468c6cf0, called at 0x14028c950): drawn between 0 and a full turn when a session begins. After `ChangeInterval` +- `ChangeIntervalRandomDeviation` it turns by up to `MaxDirectionChange` **Confirmed 2026-12-27 (job 69, raw `code`):** tick 0x14028c950 calls 0x1468c6cf0(arg,0) at 0x14028cb25; initialization is 0x14028e470 → 0x1468c6cf0(arg,1) at 0x14028e639; live wind object W=q[0x1462bc7c8] fields +0x1c gust/+0x20 add/+0x24 heading/+0x28 strength/+0x2c cos/+0x30 sin written by 0x141e73f10; preset raw offsets are +0x70 ChangeInterval, +0x78 RandomDeviation, +0x80 BlendInterval, +0x88 MaxDirectionChange. See ANNO1800-WATER-ENGINE-MAP.md §10.3.1 for the full 1800 answer (readers, formulas, UNKNOWNs). to either side, evenly over `BlendInterval` and the shorter way round, and so on. The numbers stand in the WeatherFeature asset (GUID 140832) of assets.xml: 900000 +- 300000 ms, 120000 ms, 90 degrees. Only its Default weather has a `<Wind>`. **[Job 224, WRONG 2026-12-30: both Default and ChristmasModerate_ForceAllowSnow carry a `<Wind>` block (`ChangeInterval` count 2 in main assets.xml; census 4 occurrences in 2 files), not only Default; see "Job 224".]**
- PROVEN (gust, 0x141e73e00): t = session milliseconds / 50000 modulo 40 pi; (sin(t/4) cos(t/2) - sin(cos(t/10) t/10)) / 4. COMPUTED range -0.44 to +0.50 (older notes said at most 0.25); 0 at the start, +0.03 after a minute, -0.37 after five.
- PROVEN (strength, 0x141e73f10): the ambient `<WindStrength>` + the gust + what the running game adds (+0x20), kept between 0.1 and 4.0. **confirmed 2026-12-28 (job 99, raw `0x141e73f10`): `S = clamp(A+0xbcc + W+0x1c + W+0x20, 0.1, 4.0)`; `+0x20` corrected: it is `WindStrengthDelta` (Season environment effect index 6 `0x1408d9720`, or render command `0x108` `0x141c50218`), not ship/vehicle wind — see "Job 99" below.**
- ADDED: `weather_1800.py` reads the ten numbers from the exe (instruction bytes checked) and the four from the asset. Users: `plant_wind_1800`, `viewer_cloth`, `mesh_viewer._motion_context` (Alignment 2, which got no wind before) and the clouds, whose way is added up in steps of a second. A missing number logs `NF-WIND-1800`; then the wind stays even along the heading the constructor sets.
- The game draws a heading for each session, the app one for each run, kept for all views. Two runs therefore show flags in different directions, as two sessions of the game do.
- FIXED on the way, both games: a moving step got the entry's finished place, also when ORIENTATION steps stand behind it. See "A turn before its shift" in `animation-and-feedback.md`.
- CHECKED: gust, strength and the clouds' way against a sum over 144,000 frames written apart from the module (way 0.004 of 2,433 away after 40 minutes). wind_pole.cfg and flagpole_01.cfg point the same way at 0, 90 and 200 degrees; a gunboat's flag and sails and a farm's plants follow. 0.003 ms a picture. Anno 117: unchanged by the wind. TESTS: `test_weather_1800` (11).
- LEFT OUT: what events and items add to the strength; the other weathers (Storm and so on), which a session switches to; local wind zones (0x141e74970 — decoded in job 62 below); the drawing option that stops the gust (bit 0x25 of [0x1462d7748]+0x310); the scenarios' own assets.xml. Smoke does not lean with the wind (items 10 and 11). Ocean, rain, snow and snowdrift are not drawn. The five readers 0x141d17630, 0x141d8ba60, 0x141da94d0, 0x141cb3ed0, 0x141d16a40 are decoded in job 62 below, with the whole reader list. Not compared with a picture of the running game. **Updated 2026-12-28 (job 99): the `+0x20` add is now decoded (WindStrengthDelta; never ship/items); the cloth step's wind formula and own-wind branch are decoded in "Job 99" below; local-zone list filler remains UNKNOWN.**

### Job 99 (2026-12-28, installed Anno 1800 exe raw `code`/`short`/`bytes`; PROVEN unless marked): the wind one cloth reads, and `+0x20`

confirmed 2026-12-28 by `checks`, read again in today's exe (Anno 1800):
- 0x141e73f10 makes the wind of the session each picture: strength = the area's + gust (+0x1c) + `WindStrengthDelta` (+0x20), kept between 0.1 and 4.
- 0x141d86930 gives one cloth its wind, three ways in this order: zones near it, each strength * max(0.05, 1 - d / 2r) away from its middle; else, where the cloth allows it, its own wind
  0.2 * (1 + 0.2 * g) along its own direction; else the session's, 0.05 * strength * |sin(x/3 + 0.2 t)| along x and the same with z/11 along z, times 1 + 0.4 * |sin(n.p + 0.8 t)|^16 * |sin 5t|^2.
  All of it times `WindStrength`, and times 0.2 to 1 by the length of the last step (full up to 1/30 s, least from 0.1 s). No speed or heading of a ship is read there. What our cloth uses says the text above.
- (c) is WRONG in part, found by `shows` the same day: 0x140dde2e0 marks a ship that starts to move, and its sails change (not read again by me). Not read again: the writers of +0x20, (d).

**(a) What one cloth gets in its step.**
- **Call chain:** `CClothRenderer::UpdateLOD 0x141d863b0` (vtable slot 8) caps frame ms `A+0x3c` to `0x42` = 66 ms into `Ren+0xc0` (`0x141d864a0 B8 42 00 00 00`, `0x141d864af 44 89 BF C0 00 00 00`) and calls `0x141d88020` at `0x141d864b6` (`E8 65 1B 00 00`). `0x141d88020` walks cloth instances `I` at `Ren+0x78..0x80`, adds active simulations `S = q[I+0xa8]` to `Ren+0x90`, and calls **`UpdateWind 0x141d86930(level, I)`** at `0x141d881cb` (`E8 60 E7 FF FF`, `rdx=I` set at `0x141d881c8`). `UpdateWind` uses `I+0x10 = C` (CLOTH config), `I+0xa8 = S` (simulation) and `I+0x90/+0x94/+0x98` (instance world position); it writes two 3-float vectors into `S`: `S+0xf0..+0xf8` = wind (drag) and `S+0xfc..+0x104` = gravity / zone force. Solver step `0x141c850e0` calls `0x141c830a0(S, dt, levelRec)` at `0x141c85501` (`E8 9A DB FF FF`), which turns both vectors by `S+0..0x28` (inverse node world matrix written each frame by `0x141d88420`, preserving their lengths) and applies them per particle at `0x141c83412..0x141c83542`. *What it does:* computes the world-space wind and gravity each cloth simulation receives that frame; *viewer use:* `rust/cloth/src/moving.rs::forces` and `rules_1800.rs` (global+own formulas); local zones not implemented; *finds it again:* `E8 60 E7 FF FF` at `0x141d881cb`, `0x141d86cba mov rbx,[1462BC7C8h]`, `0x141d86930` constants below.
- **Session wind `W = q[0x1462bc7c8]` (written by `0x141e73f10`):** heading offset `W+0x24` written by `0x141c68670` at `0x141c6875d F3 0F 11 41 24 movss [rcx+24h],xmm0`, then `0x141c68762 E8 A9 B7 20 00 call 0x141e73f10` (interpolates command `0x109` samples). `0x141e73f10` reads `A+0xbc8` base angle (`0x141e73f35 F3 0F 10 B3 C8 0B 00 00`), `θ = A+0xbc8 + W+0x24`; `W+0x2c = cos θ` (`0x141e73f62 F3 0F 11 7F 2C`), `W+0x30 = sin θ` (`0x141e73f55 F3 0F 11 47 30`); `W+0x28 = clamp(A+0xbcc + W+0x1c + W+0x20, 0.1, 4.0)` (`0x141e73f67..95`, constants `0x14550d580` = 0.1, `0x14550dbec` = 4.0, store `0x141e73f95 F3 0F 11 57 28`). `A+0xbcc` is ambient `<WindStrength>` (parser `0x141c70b20` at `0x141c7137c..8d lea r8,[rsi+0B2Ch]`, copied from working block `A+0xa0+0xb2c` by `0x141e43a90` at `0x141e43b28..2e` `mov r8d,0FA8h; call 0x1443d82b0`). Gust `W+0x1c` from `0x141e73e00`: `t = fmod(float(A+0x34)/50000, 125.663712)` (=40π) (`0x141e73e41`, constants `0x14550dfc0`/`0x14550de00`), `gust = (sin(0.25t)·cos(0.5t) − sin(cos(0.1t)·0.1t))·0.25` (`0x141e73e85..ec5`, store `F3 0F 11 7B 1C`). **Formula:** `θ = A+0xbc8 + W+0x24`; `(W+0x2c,W+0x30) = (cos θ, sin θ)`; `S_strength = clamp(A+0xbcc + W+0x1c + W+0x20, 0.1, 4.0)`. Range strength 0.1..4.0.
- **UpdateWind `0x141d86930` branches (in this order, PROVEN):** inputs `A = q[q[0x1462bc7d0]+0x4d60]`, `t = float(A+0x34)·0.001` s, `dt = float(A+0x3c)·0.001` s, `C = q[I+0x10]`, `manager = q[0x1462bc7f0]`, `W = q[0x1462bc7c8]`.
  1. **CClothManager local zones:** `count = (q[manager+0x138] − q[manager+0x130]) / 20` (records 0x14 B: center x,y,z `+0..+8`, radius `r` `+0xc`, strength `z_s` `+0x10`). For each zone: `d = |I.pos − zone.center|`; if `d > 0 && d < 2r`: `w = max(0.05, (1 − d/(2r))·z_s)`; `accum += ((I.pos − zone.center)/d)·w`. If `accum != 0`: `S+0xf0..+0xf8 = 0`; `S+0xfc..+0x104 = (accum/dt)·t27` (0 if `dt <= 0`). Zone replaces wind; not multiplied by `C.WindStrength`. (`0x141d86a7c..0x141d86b6d`, `0x141d86ed4..0x141d86f26`).
  2. **Own/local wind:** condition `b[I+0xb0] & 1` and `b[C+0xba] != 0` (AllowLocalWind): `g_own = 1 + 0.2·pow(sin(0.8t),16)·pow(sin(5t),2)` (powf `0x1443fe4c0`; constants 0.8 `0x14550d7c8`, 16 `0x14550dcc8`, 5 `0x14550dc14`, 2 `0x14550da48`, 0.2 `0x14550d604`); `v = (C+0xf0,C+0xf4,C+0xf8)·(0.2·g_own)` where `(C+0xf0,C+0xf4,C+0xf8) = (cos a, 0, sin a)` with `a = C+0xbc LocalWindDirection` rad (CLOTH reader `0x141c931b0`: `0x141c9358c F3 41 0F 10 B6 BC 00 00 00`, `0x141c9359d/5a6/5b5` stores to `+0xF0/+0xF4/+0xF8`); `F_wind = M_I · v · C+0xc0 (WindStrength) · t27` where `M_I` is the 3×3 at `I+0x40..0x68` (columns x `+0x40/44/48`, y `+0x50/54/58`, z `+0x60/64/68`); `S+0xf0..+0xf8 = F_wind`, `S+0xfc..+0x104 = 0`. **The own wind is in the cloth's local frame (follows the ship's heading) and ignores the session wind completely.** (`0x141d86b9b F6 86 B0 00 00 00 01`, `0x141d86ba8 41 80 BE BA 00 00 00 00`, products `0x141d86c4d..ca7`).
  3. **Global/session wind:** `len = hypot(W+0x2c, W+0x30)`; `(nx, ny) = (W+0x2c, W+0x30)/len` if `len > 0` else `(0,0)`. With `sx = I+0x90`, `sz = I+0x98`: `mod_x = |sin(sx/3 + 0.2t)|`, `mod_z = |cos(sz/11 + 0.2t)|` (abs mask `0x14550f880`); `G = 1 + 0.4·|sin(nx·sx + ny·sz + 0.8t)|^16·|sin(5t)|^2` (`0.4` at `0x14550d694`); **`F_wind = (mod_x·nx·S_strength·0.05·G, 0, mod_z·ny·S_strength·0.05·G) · C+0xc0 · t27`** (`0.05` at `0x14550d530`; `0x141d86dbe..0x141d86eae`); `S+0xfc..+0x104 = (0, −C+0xc4 (Gravity), 0) · t27` (`0x141d86eae subss xmm1,[r14+0C4h]`). **No ship speed and no ship heading deflected into the session wind.**
  - **`t27` long-frame fade (all branches):** `u = clamp((dt − 0.1)/(−0.0666666627), 0, 1)` (`0.1` at `0x14550d580`, −1/15 at `0x14550e094`); `t27 = u + (1−u)·0.2 = 0.2 + 0.8u` (0.2 at `0x14550d604`). Range: 1 for `dt ≤ 1/30 s`, 0.2 for `dt ≥ 0.1 s`, linear between (`0x141d86f7c..fb8`).
  - **Solver use (`0x141c830a0`):** reads `v_fc = S+0xfc..+0x104` (length v1) and `v_wind = S+0xf0..+0xf8` (length v5) (`0x141c830b3..185`), transforms both by the 3×3 at `S+0..0x28`, renormalises and scales to their original lengths; per particle: `w = 1 − f[S+0x108 + idx·4]`, `vel = (S+0x120)[idx]`, `pos = (S+0x110)[idx]`, `prev = (S+0x118)[idx]`, `wind_rot = (M·v_wind)/|M·v_wind|·v5`, `grav_rot = (M·v_fc)/|M·v_fc|·v1`, `dot = vel·(wind_rot·dt)`, `newPos = pos + (pos − prev) + w·(grav_rot·dt) + vel·w·dot`, `prev = old pos` (`0x141c83412..0x141c83535`).
- **State bit for own wind:** `b[I+0xb0]` bit 0 is copied from state flags word `+0x30` bit 16 (`i[state+0x30]>>16`) in `0x141c90dc0` at `0x141c91178 C1 EA 10 shr edx,10h`, `xor dl,[rbx+0B0h]`, `and dl,1`, `0x141c911b5 88 93 B0 00 00 00 mov [rbx+0B0h],dl`; cleared when damage byte `+0x20 > 220` at `0x141c911c2 3C DC` (`0x141c911c9 mov [rbx+0B0h],dl`). Who raises bit `0x10000` on the clipper's states is answered in job 99(c) (separate piece).
- **(d) Why sails are full on a sailing ship (corrected by job 99(c)):** for the shipped clipper the 3 sequences only switch Condition bits (64, 96, 4096/65536) and change no cloth parameter; each of the 15 cloths is simulated in its own space with its own `WindStrength` 0.4–1.0, `Gravity` 0.01–0.10, its own orientation and `AllowLocalWind 1`; the session wind is turned into each cloth’s local space and the solver’s wind drag plus gravity (and slow x/z waves) bellies every sail regardless of which side the world wind comes from. The engine also has an own-wind branch (local frame, `LocalWindDirection` +X for 9 cloths / −Z for 6) and a furling state machine, but both are gated by draw flags (`state+0x30` bit 16 `0x10000` ← Mesh/Flags bit4; bit 22 `0x400000` ← Mesh/Flags bit5; RENDERFLAG_TRANSFORM exists but no shipped 1800 file uses it) and **no plain-code writer sets Mesh flags bits 4/5 on a moving ship (UNKNOWN/NOT FOUND)** **WRONG, 2026-12-28: three functions of `CPropertyWalking` do, see "Sails of what moves, Anno 1800"; so both branches do run on the shipped clipper**; so in shipped clipper data the own-wind/furling branches are not triggered by the cfg/sequences. Viewer missing 0.05 spatial wave formula / 0.2 local-wind branch / cloth-local orientation handling is why sails looked half-flat.

**(b) What writes `W+0x20` (WindStrengthDelta).**
- **Writer 1 — Season environment effect (WindStrengthDelta):** `0x1408d9720(arg1, type, value, targetIdx)` is a jump-table selector (table `0x1408d9940`; entry 6 at `0x1408d9958` = `3a 98 8d 00` → `0x1408d983a`). Entry 6: if target object exists sends command `0x108` (`0x1408d9854 BA 08 01 00 00 mov edx,108h`, `vt6`), else `0x1408d9866 48 8B 05 5B 2F 9E 05 mov rax,[1462BC7C8h]`, **`0x1408d986d F3 0F 11 70 20 movss [rax+20h],xmm6`** → `W+0x20 = value`. Name table `0x1450e9860`; index 6 `0x1450e0620 "WindStrengthDelta"`; order 0 SnowDensity, 1 RainDensity, 2 RainGusts, 3 AirQuality, 4 SoilQuality, 5 WaterQuality, 6 WindStrengthDelta, 7 Wetness. SeasonFeature parser `0x14238a5a0`: per index record `settings+0x20+8·i = {DefaultValue +0, MaximumValue +4}` (`0x14238a6a0`/`0x14238a6b3`); shipped asset 24831 "SeasonFeature": `<WindStrengthDelta><MaximumValue>1</MaximumValue></WindStrengthDelta>` (no DefaultValue); asset 5917 has no block. Callers of `0x1408d9720`: `0x1408d6990` at `0x1408d6a1b` sends defaults 0..7; `0x1408d9a50` at `0x1408d9b05` sends `curve(0x141fbf710)·MaximumValue` when a season activation byte `b[record+0x38+0x28i] != 0` (called from per-frame season tick `0x1408d72e0` at `0x1408d73f2`, transition setup `0x1408d9b40`/`0x1408d9e50`). Value range 0..1. *Viewer:* not used (stays 0); *finds it again:* table `0x1408d9940` entry 6, `F3 0F 11 70 20` at `0x1408d986d`, strings `"WindStrengthDelta"`/`"DefaultValue"`/`"MaximumValue"`, asset `0x60ff` = 24831.
- **Writer 2 — render command opcode `0x108` `ENVIRONMENT_SET_WIND_STRENGTH_DELTA`:** render dispatcher `0x141c46150` jump table `0x141c53648`; entry `0x108` at `0x141c53a68` = `18 02 c5 01` → `0x141c50218`. Handler reads 4-byte payload via `[rdi+0xa8]` vt slot 0x50; `0x141c50250 48 8B 05 71 C5 66 04 mov rax,[1462BC7C8h]`; **`0x141c50257 89 48 20 mov [rax+20h],ecx`**. Name string `0x1451e72f0`, pointer `0x1451f1550`; table index 264. *What it does:* sets `WindStrengthDelta` directly from a render command; *viewer:* not used; *finds it again:* the jump-table entry bytes and `mov [rax+20h],ecx`. No other writer of `W+0x20`: all 42 uses of `0x1462bc7c8` (31 functions) checked; other `W` writers are `+0x1c` gust `0x141e73e00`, `+0x24` heading `0x141c6875d`, `+0x28/+0x2c/+0x30` `0x141e73f10`, `+0xd0..+0xe0` `0x141c50394..f`, session fields `0x141e65f90`/`0x141e965f0`, ctor `0x141e73650`, dtor `0x141e73930`. **No relation to moving ships, ship speed, vehicles or items.** In shipped data no Season asset activates `WindStrengthDelta` and no DefaultValue is set, so a normal session without a script/command keeps `W+0x20 = 0`.
**(c) Sail/cloth states, clipper’s 3 sequences, cloth config tags (PROVEN; independent subagent, key bytes re-read raw).**
- **Answer: No — the shipped clipper’s 3 sequences switch Condition bits only and change no cloth/sail state.** Clipper `data/cdlc04/graphics/vehicles/skinpack_ships_01/clipper/clipper.cfg` (104,410 B) has 15 CLOTH entries and 3 sequences: Seq 1000 Looped 1: type-2 Condition 64 0–1000 ms; Seq 2000 Looped 1: Condition 96 (=64|32) 0–1000 ms; Seq 1005 Looped 0 `DisableEffects 1`: type-0 ModelID 2 clip 0–10355 ms, type-2 Condition 65536 at 6339–15133 ms, Condition 4096 0–15133 ms, 17 type-1 particle windows, type-0 ModelID 3 0–4966 ms; D=15133 ms. **No `RENDERFLAG_TRANSFORM` in any shipped 1800 file** (`about RENDERFLAG_TRANSFORM` exe type name only at `0x1451ea9b8`), clipper has 0; all 15 cloths have `UniqueSimulation 1`, `AllowLocalWind 1`, `WindStrength 0.4–1.0`, `Gravity 0.01–0.10`, `LocalWindDirection 0` (9 cloths) or `−π/2` (6), `VISIBILITY_TRANSFORM Conditions 64 AnimationMode 0`; cloth geometry is static `.rdm` + CPU sim + optional fold matrix; clipper type-0 tracks target MODEL 2 `clipper_destruct.rdm` / MODEL 3 `shared_destruction_object_01.rdm`, not cloth. Condition 64 gates all cloths + main model + flags/smoke, 32 gates wake particle `water_wave_ship_move_01_loop.rdp` + lamp colour (therefore seq 1000 standing / 2000 moving INFERRED from wake name; condition values PROVEN), 4096 gates `clipper_destruct.rdm` + lamps off, 65536 gates a water-decal PropContainer colour at 6339 ms; Condition bits are sticky (type-2 stop handler returns at `0x141dbc5a2` without clearing, `0x141dbc3a0` type2 `09 0E` at `0x141dbc3f8`). *Viewer:* clipper has identical cloth parameters standing/moving; only wake particle and lamps differ; *finds it again:* cfg data above; `0x141cca420` gate bytes `44 85 42 34`; `0x141dbc3a0`/`0x141dbc550`.
- **CLOTH config reader `0x141c931b0` (all tags, offsets, defaults):** call `0x141c931e4` into parent `0x141c99d40` (`Transformer +0x18`, `CollisionShapes +0x30`, `Materials +0x48`, `MaterialLODInfos +0x60`). Cloth tags: `Name` string `+0x78` (`0x140077b40`), `FileName` `+0x98` (`0x140077c70`), `AdaptTerrainHeight` bool `+0xb8` default 0 (`4D 8D 86 B8 00 00 00`), `UniqueSimulation` `+0xb9` default 0, **`AllowLocalWind` `+0xba` default 1** (`0x141c9324c 4D 8D 86 BA 00 00 00`; reset `C6 83 BA 00 00 00 01`), **`LocalWindDirection` float `+0xbc` default 0**, **`WindStrength` float `+0xc0` default 1.0** (`0x141c9327b 4D 8D 86 C0 00 00 00`; reset `C7 83 C0 00 00 00 00 00 80 3F`), **`Gravity` float `+0xc4` default 0.1** (`0x141c93291`; reset `C7 83 C4 00 00 00 CD CC CC 3D`), `LineSize` float `+0xc8` default 1.0 (`0x141c932a7`), `CollisionIndex` list `+0xd0..+0xe0`. Post-step at `0x141c9358c..b5`: `cfg+0xf0 = cos(LocalWindDirection)`, `cfg+0xf4 = 0`, `cfg+0xf8 = sin(...)` (`0x141c9358c F3 41 0F 10 B6 BC 00 00 00`, stores `0x141c9359d/5a6/5b5`); ctor sets `+0xe8=0`, `+0xfc=-1`. **No `Stiffness`, `WindFactor`, `Weight`, `Damping`, `DamageTearingEnabled` in 1800 cloth reader** (only 117 has DamageTearingEnabled; WindFactor shader-only). *Viewer:* `rust/files/src/cloth/mod.rs` reads these tags; post-step vector and furling not used; *finds it again:* tag strings near `0x1451ea018…`, bytes above.
- **Draw flags → cloth runtime (furling, own wind, torn):**
  - `0x1410664a0` builds `state+0x30` draw flags from Mesh component bytes: `comp+0x2a & 1` → bit16 `0x10000` (`bts ecx,10h` `0x1410665ab..`), `comp+0x2a & 2` → bit22 `0x400000` (`bts ecx,16h`). Document `Mesh/Flags/flags` maps via `0x141068de0` (`C0 EA 04; 80 E2 03; 08 56 2A` at `0x14106850f..515`): `comp+0x2a = (flags>>4)&3` (bit4→own wind, bit5→furled). Creation path `0x141064bc0` posts opcode `0x4f OBJECT_SET_GLOBAL_FLAGS` (`0x141c58e60`) with the built flags; handler `0x141c5fc40` writes `dword [renderobj+0xA8] = (old & ~mask) | (flags & mask)` (`0x141c5fc80..9b`). **Who writes comp+0x2a bits 0/1:** only ctor `0x1410640a0` clears, `0x141064bc0` sets bits 2/5? (`|=0x60` mask), save/binary loader `0x141068150` restores low 2 bits from saved stream (`0x14106850b..515`), `0x14106d0f0` bit4 only; **no plain-code gameplay writer sets bits 0/1 (NOT FOUND)** **WRONG, 2026-12-28: `0x140dde2e0`, `0x140dddfe0` and `0x140ddbc40` do; see "Sails of what moves, Anno 1800".**. *Viewer:* furling/own-wind draw bits not modelled; *finds it again:* `bts ecx,10h`/`bts ecx,16h`, `C0 EA 04` mapping, opcode `0x4f` string `0x1451e5fb0`, handler store bytes.
  - **Cloth node update `0x141c90dc0`** (vfunc slot 11): cull if `state+0x30 & 0x80020`; furling only if cloth sim and LOD `q[clothobj+0xa0]` fold vector `+0x88/+0x8c/+0x90` nonzero: `want = (state+0x30>>22)&1 && damage<=200` (`0x141c9104a 8B 47 30`, `0x141c9105b cmovbe edx,eax`), if `want && cloth+0xc8==1` return false (hidden), else set state `3` taking in (`0x141c910ad C7 83 C8 00 00 00 03...`) or `2` letting out; local-wind flag `cloth+0xb0 bit0 = (state+0x30>>16)&1` (`0x141c91178 C1 EA 10`, `xor dl,[rbx+0B0h]`, `and dl,1`, store `0x141c911b5`), cleared above damage 220 (`0x141c911c2 3C DC`); damage byte `state+0x20` stored `cloth+0xb4` and clothConstant.y bits 8..15; colour alpha ×0.4 when state bit17; pushes draw. *What it does:* per-frame cloth node state/gates; *viewer:* furling/own-wind state machine not implemented; *finds it again:* bytes above.
  - **Furling geometry `0x141c91530` + fold matrix `0x141c92530`:** state 0 out `f=1`, state 1 in `f=0.005`/alpha 0, state 3 taking in `u = max(0, 1 − E/3000)·4π`, `s=(sin u+u)/(4π)`, `f_new = 0.3·(0.995·s+0.005) + 0.7·f_old` (`divss 3000` `0x141c91b42`, `12.566371`; `sinf 0x14499aa00`), if `f_new <= 0.0050001191` → state 1, `+0xd4 = clamp((f_new−0.005)/0.045,0,1)` (`0.045`); state 2 letting out `t=min(E/1200,1)` (`divss 1200` `0x141c91bcc`), `f_new = 0.3·(0.995·t²+0.005)+0.7·f_old`, `f_new==1` → state 0; if `f<1` and fold vector `d` nonzero calls `0x141c91ce3 call 0x141c92530(node,M,d,√f)` and post-multiplies world matrix by `M = R·diag(1,√f,√f)·Rᵀ`, `R` shortest-arc rotation +X→d (`0x141c925ae call 0x141fb03b0`; verified by `run`: d=(0.6,0.8,0), √f=0.25 → M00=0.52 M11=0.73 M22=0.25 M01=0.36 = 0.25I+0.75ddᵀ). Fold vector from C4b colour bits: `0x141c7ea10` takes first two vertices with `b0&0x40` and writes normalized `(p2−p1)` to mesh record `+0x28`; `0x141c7efd0` copies to LOD container `+0x88/+0x8c/+0x90`; reset `0x141c7eea0` zeroes. **Old ANNO1800-04-RDM-MESH-SKELETON.md §8.7 swapped durations WRONG:** raw state 3 = taking in over **3000 ms**, state 2 = letting out over **1200 ms** (1200/3000 in `0x141c90dc0` are reversal timer clamps). **Old §8.5 “scaled by (frameTime − k)/k2” WRONG:** actual frame-delta stability factor `k2` = `k + (1−k)·0.2`, `k = clamp((0.1−dt)/0.0666666627,0,1)` with `dt` from `+0x3c` (`0.1` at `0x14550d580`, −1/15 `0x14550e094`, 0.2 `0x14550d604`). *Viewer:* not used; *finds it again:* constants/calls above.
  - **Torn state:** damage byte `state+0x20` from hit points (not sequence/condition); `UniqueSimulation 1` + damage change sets cloth+0xaa flag 0x10 (`0x141d88353..6b`); step `0x141c850e0` at `0x141c85470..a3`: pinned vertex `i` threshold = low byte `flags[i]>>7`; if `damage > threshold`: `pinWeight[i]=0`, else `pinWeight[i] = min(1, pinWeight[i]·1.01 + 0.001)` (`1.00999999` `0x14550d870`, `0.001` `0x14550d460`); furling disabled >200, own wind >220; cloth.fx darkens/cuts holes. No sequence raises damage. *Viewer:* rust/cloth tears exist; not driven by sequence.
  - **Old local-zone formula correction (job 62):** actual `w = max(0.05, (1 − d/(2·radius))·strength)` for zones `d < 2·radius`, sum unit dirs×w, second vector `accum/dt`, wind vector 0 (see (a)).
- **UNKNOWN:** sender of opcode `0x108` other than the per-target forward at `0x1408d9854`; local-zone list filler `q[0x1462bc7f0]+0x130`; default `.cfg` values of `WindStrength`/`Gravity` when tags missing; writer setting Mesh comp+0x2a bits 0/1 (furled/own-wind draw flags) at runtime NOT FOUND (protected/other code); consumer of layer `+0x40` effect clock beyond byte test in `0x141caa610`/`0x141c9b1e0`; flag `flag_anim_horizontal_var01.cfg` duration not re-extracted.

## Sails of what moves, Anno 1800 (2026-12-28)

The user: "still flat sails"; in the game the clipper has no sails while it stands and 15 full ones while it goes.
Built in `rust/files/src/cloth/sails_1800.rs`; `Catalogue::walks` has what an asset says, `cast.rs` works out the flags,
`parts.rs` gives them to the object and its files. All addresses read in the installed exe on 2026-12-28.

- PROVEN (it sets off, 0x140dde2e0, `CPropertyWalking::OnStartMoving`): in the Mesh of the unit (property 338) bit 1 of
  byte +0x2a goes down (0x140dde594) and bit 0 up (0x140dde5ad). 0x141066000 sends them on, 0x1410664a0 makes draw flags of
  them: bit 0 is 0x10000 (`bts ecx,10h` 0x1410665b3), bit 1 is 0x400000 (`bts ecx,16h` 0x1410665c2).
  *We:* the cloths of a unit that shows its `WalkSequence` blow by themselves.
- PROVEN (own wind, 0x141d86930 at 0x141d86ba2): a cloth with that flag and `AllowLocalWind` gets no gravity and the wind
  `F = 0.2 * (1 + 0.2 * sin(0.8 t)^16 * sin(5 t)^2) * WindStrength * (cos a, 0, sin a)`, a = `LocalWindDirection` in radians, t
  the seconds of the session, turned with the cloth; less of it in pictures longer than 1/30 s. The weather's wind and the
  way of the ship have no part in it. *We:* `Moving::forces` (it was there for Anno 117).
- PROVEN (it is there, 0x140dddfe0, `OnFinishMoving`): bit 0 goes down (0x140dde2b9). It blows in the weather again.
- PROVEN (it stands, the tick 0x140ddbc40): the byte +0x28 counts up to 255. When it is `ShortenSailsAfter` / 100 (+0x18 of
  `Walking`, reader 0x142126d40; the division 0x140ddc096) bit 1 goes up (0x140ddc0e1). 0 says never (0x140ddc094). So with
  the usual 5000 the count is 50. What calls the tick how often was not read; that a count is a tenth of a second is INFERRED
  from the division.
- PROVEN (taken in, 0x141c90dc0 and 0x141c91530): a cloth with two marked corners (bit 0x40 of the first byte of their colour,
  0x141c7eb8c) shrinks to the line between them in 3 s and is then not drawn; let out it takes 1.2 s. A cloth without
  the marks stays.
- The data: `ShortenSailsAfter` is 5000 in properties.xml, 0 in 27 assets (steam ships, airships), 1000 in one.
- INFERRED: a unit that shows another sequence than its `WalkSequence` stands, and has stood for long enough.
- LEFT OUT: what is mounted on a unit, and people with cloth of their own, blow
  in the weather as before; the ship's death.
- To find it again after an update: the texts `OnFinishMoving` and `ShortenSailsAfter`; `0F BA E9 10` behind `A8 01`.
- PROVEN, confirmed 2026-12-28 in today's exe: **the movement of taking in and letting out**, 0x141c91530, called for each cloth
  in each picture (it lays the matrix that the cloth is drawn with). f (`+0xd0`) is how much of the sail is out, E the milliseconds
  since the state changed (`+0xcc`), state `+0xc8`: 0 out, 1 gone, 2 being let out, 3 being taken in. In each picture:
  - state 3 (0x141c91b42 to 0x141c91bb3): u = max(0, 1 - E / 3000) * 4 pi; f = 0.3 * (0.995 * (sin u + u) / (4 pi) + 0.005) + 0.7 * f;
    f <= 0.0050001191: state 1 (0x141c91bbd). It rests at 750 and at 2250 and goes fastest at 1500.
  - state 2 (0x141c91bcc to 0x141c91c11): t = min(E / 1200, 1); f = 0.3 * (0.995 * t^2 + 0.005) + 0.7 * f; f = 1: state 0.
  - The 0.3 and 0.7 are for each picture, whatever its time: a slow computer lags more behind.
  - How solid it is drawn (`+0xd4`): clamp((f - 0.005) / 0.045, 0, 1).
  - f < 1 (0x141c91c4e): 0x141c92530 makes the matrix R^-1 * diag(1, sqrt f, sqrt f) * R, R the shortest turn (0x141fb03b0) of the way
    between the two marked corners (`+0x88` to `+0x90` of its mesh) to the x axis. It stands before the place of the cloth: along
    that way each point stays, across it its distance from the line through the ORIGIN of the mesh shrinks by sqrt f.
  - Our program: `files/src/cloth/furling_1800.rs` reads the numbers, `furling.rs` beside it steps f (both games), `app/src/cloth/swings.rs` puts the matrix before the
    place of the cloth. One sees it when another sequence is picked for a ship: 15 sails of the clipper of skinpack_ships_01, the
    middle distance of their corners from the middle of each, summed: at 4.5 s 9.18, 6 s 8.67, 7 s 7.54, 8 s 6.68 (the spars' length), 9 s
    0; let out at 0.02 s 6.67, 0.8 s 7.74, 1.6 s 9.30. LEFT OUT: `+0xd4`, and that an object damaged beyond 200 of 255 keeps its sails. Found again by
    the bytes at 0x141c92530's only call, `E8 48 08 00 00` at 0x141c91ce3, or by the constant 12.566371.
- MEASURED (`the_sails_of_a_ship_under_way_are_full`, 4 s in the wind, no card; how far the point of a sail that went farthest
  lies from its place in the file):

  | Ship | cloths idle / under way | square sails, all toward the bow | sails along the ship | before, in the weather from four sides |
  |---|---|---|---|---|
  | clipper of skinpack_ships_01 | 0 / 15 | 0.23 to 0.55 | 0.28 to 0.57 | 0.11 to 0.61, each its own way |
  | frigate | 0 / 10 | 0.34 to 0.76 | 0.45 to 0.75 | 0.16 to 0.52, each its own way |

  The battle cruiser goes by steam: it has no cloth and `ShortenSailsAfter` 0. 948 files belong to something that goes, 28 of
  them never take sails in. A skin has what the ship says that names it (`SkinAssetGuid`).

## The wind, Anno 117 (2026-12-23)

Item 91 of the work plan. Plants, grass, moving gust patterns and things that turn with the wind now follow a wind that turns and gusts. Addresses are those of the analysed copy; the installed build has the same instructions elsewhere.

- CORRECTED: an older note said the wind turns only when game code calls 0x14a2241d0. The session's wind object calls it on every tick (0x142d37210 -> 0x143bf91c0 new turn, 0x143bf9390 blend, 0x143bf9540 send).
- PROVEN (heading): drawn between 0 and a full turn at the session start (0x14d65f880). The first turn comes after the middle of `ChangeAfter_Min` and `ChangeAfter_Max`, each later one after a time drawn between the two. A turn goes by up to `MaxAngleChange` to either side, evenly over `BlendDuration`, the shorter way round.
- PROVEN (data): the WeatherFeature asset 140832 has an empty `<WindFeature />`; the numbers are the DefaultValues of properties.xml (600000, 1200000, 120000 ms, 90 degrees; reader 0x142bd20b0).
- PROVEN (gust, 0x142570df0): u = (session ms / 50000 modulo 40 pi) x 100 x 0.4; sin(u - sin(u)/2) x 0.2 x (sin(0.37) sin(0.079)/2 + 0.5). COMPUTED: -0.103 to +0.103, a wave of 7.85 s.
- PROVEN (strength, 0x142572300): (1 + gust) x ambient `<WindStrength>` + what the running game adds (+0x40), kept between 0 and 4.
- PROVEN (way, `cAccumulatedWind`, 0x14256459c-0x1425645c4): each frame adds direction x strength x seconds.
- ADDED: `weather.py` holds what both games do the same way (each proven in its own exe), `weather_117.py` and `weather_1800.py` each game's own numbers and rules, `session_winds.py` finds a game's wind. A number missing in the exe logs `NF-WIND-117` and the wind stays even.
- FIXED, both games: the shaders got "wind now x time" for `cAccumulatedWind`. That is right only for a wind that never changes. Since the 1800 wind turned (earlier the same day) the gust patterns of 1800 materials would have raced during a turn: up to 44 units a second instead of about 1.3. Now the way is added up (`u_wind_way`).
- CHECKED, both games: strength and way against a sum over 144,000 frames written apart from the module (way at most 0.006 away after 40 minutes); 0.003 ms a picture. A 117 fern and an 1800 farm and windsock change with the wind at 0, 90 and 200 degrees. Two-games check: 0 of 80 objects changed in each game (it does not cover the wind on a picture). TESTS: `test_weather` (9), `test_weather_117` (6), `test_weather_1800` (8).
- LEFT OUT in 117: the angle +0x40c that is added to the heading (its source is UNKNOWN; the first heading is even over the circle either way — job 63 below shows no plain writer/tag, protected); what the running game adds (+0x40); the switches that stop the gust (0x4000000000 of [0x147469840]+0x220) or hold the wind still (0x142348c80); the distance factor of the plant shader (1, as near the camera). Cloth: see "Sails and flags, Anno 117". The water waves keep the constructor's direction in the viewer (item 122), though the game feeds them the live one in plain code (job 63 / `ANNO117-OCEAN.md` job 63: `0x1423573b0`→`0x142354700` writes `cSpectrumParams` WindDirection). Particles, among them the sand gusts, are not turned by the wind by us; the game's particle wind readers are in job 63 below. Cloud drift and the wind arrow on the ground are not drawn. Not compared with a picture of the running game.
- LEFT OUT in 1800: the game starts the way again at 10,000 (0x141e68074-0x141e680d5), after more than two hours; the app does not.

- **Re-read 2026-12-27 (job 69, raw `code`, installed exe):** scheduler manager ctor `0x142d36e90` (vtable `0x1456d0c68`), 64-byte scheduler object at `[manager+0xa8]`, tick `0x142d388e0` (vtable slot 51) calls `0x143bfc830` schedule / `0x143bfca00` blend / `0x143bfcbb0` send; reader of WindFeature asset 140832 is `0x142bd3780` (ChangeAfter_Min +0x18 600000, ChangeAfter_Max +0x20 1200000, BlendDuration +0x28 120000, MaxAngleChange +0x30 90); gust `0x142571f40` → env `+0x3c`; live writer `0x142573450`; live env object `q[0x1472e72e8]` (`+0x3c` gust, `+0x40` add, `+0x44` 0.2, `+0x48` 0.4, `+0x4c` heading, `+0x50` strength 0..4, `+0x54/+0x58` cos/sin, `+0x128/+0x12c` vectors). The older analysed-copy addresses in this section (0x142d37210/0x143bf91c0, 0x142570df0, 0x142572300, 0x142bd20b0) are stale — see `docs/anno117/engine/rendering/ANNO117-OCEAN.md` Job 69 for the installed-exe answer and UNKNOWN/protected list.

## Sails and flags, Anno 117 (2026-12-24)

Item 83 of the work plan. Sails, flags, banners, washing lines and awnings of Anno 117 now move by the game's own cloth step, with the shapes they hang on. Addresses are those of the analysed copy; the installed build has the same instructions elsewhere (each number's bytes were found exactly once in both).

- PROVEN (step, driver 0x14ab9c220 -> 0x14230fae0): one step a frame of at most 66 ms. New place (0x14230dc40), tether at 1.2 x the path to the pin, passes over the edges (max(4, int(1.3^level x 3 - 1)), weakened by 0.5^(30 dt), 0x14a2d7480), pins back to rest, colliders, normals. A step that ends too far off (0.2) starts the cloth over.
- PROVEN (space): the particles live in the cloth's own unscaled space (0x14a2e78e0); cloth.fx places them afterwards. Gravity and wind are turned into that space and keep their length. So a cloth of Scale 0.5 moves half as far. The bind matrix at +0x40 is the identity: INFERRED here on 2026-12-24, PROVEN 2026-12-27 (0x14a443b90 takes it from 0x146bdad70).
- PROVEN (wind, 0x1425322c0): the session's wind, 0.05 x WindStrength, slow waves along x and z, and a gust 1 + 0.4 |sin|^16 |sin 5t|^2.
- PROVEN (levels, 0x14abac3a0, 0x14230ac20, 0x1423075c0, 0x142308300, 0x142310d80): the same splitting as in 1800, read on its own: seven levels, edges of 0.5 / 1.3^n m.
- PROVEN (colliders, reader 0x14231d610, names 0x145568478, vtables 0x1455684a0, 0x1455684e8, 0x145568578, 0x1455685c0): Plane, Cylinder, Sphere and Box of `<Collisions>`, chosen by `<CollisionIndex>`. A particle inside is put on the surface and stopped there. Margin: half the longest edge, at most 0.25 / 1.3^(level - 1); a plane has none.
- PROVEN, both games (0x14a2a6ef0 and 0x14a2a7d40; 1800 0x141c7e610): a mesh is one cloth, whatever number of materials it has.
- PROVEN, both games (`gsClothLine` / `gsLine` of each cloth.fx): a rope is a strip that faces the camera; its width is half one pixel and half 0.005 m. INFERRED: it takes the material its triangles have.
- COUNTED: 603 cloths in 404 CFG files, 115 meshes (one is missing in the game files: ship_01_sail_playerlogo.rdm). 346 colliders in 227 files. Ten meshes with ropes in 153 cloths; in 1800 one (clothline_lod0.rdm, 7 cloths).
- ADDED: `cloth.py` (what both games do the same way, each proven in its own exe), `cloth_117.py` (its numbers, read from the installed exe; a missing one logs `NF-CLOTH-117` and the cloth stays still), `cloth_colliders_117.py` (now `cloth_colliders.py`), `cloth_ropes.py` (its numbers come from the shader text). `cloth_refine_1800.py` is now `cloth_refine.py`.
- FIXED, both games: each material of a mesh was simulated alone. The part without a pin fell out of sight, and ropes had no width. The 1800 washing line lost its towels and its rope this way.
- CHECKED: a second step written apart from the module agrees within 0.00000006 m over 90 frames of a banner with two colliders. All 189 different cloths ran four seconds: each moves, none breaks. In the app a sail, a banner, a flagship, the building institution_03, a washing line and an awning follow the wind at 0, 90 and 200 degrees. 1800: the solver's results are the same to the last bit and the clipper's picture to the last pixel. Two-games check: 3 of 80 objects changed in 117 and 4 in 1800, all with cloth; the 1800 ones are byte-identical without the new game label. TESTS: `test_cloth_117` (17), `test_cloth_ropes` (6), `test_cloth_1800` (29); 2,900 of 2,901 tests pass live (the other one is about the picture surface, gl_surface.py, which another session was changing).
- VIEWER LIMIT: `STEP_BUDGET` is 12000 edge passes, the game's 320000 (0x4e200); a ship's sails get level 3 of 7. 1.5 to 8.5 ms a step.
- PROVEN (117, tearing by damage; `DamageTearingEnabled`, reader 0x14231d090, config +0xF2): the frame update 0x142534440 takes the damage byte +0x110 of the drawn object into +0xAB of the cloth (0x1425346c6 to 0x1425346ea). A step (0x142310f55 to 0x14231100b) compares it with the number of each pin, the fourth byte of its C4b colour (`shr 7`, low byte): damage above it frees the pin; else its hold grows to h * 1.01 (0x146323cd0) + 0.001 (0x1463237a4), at most 1. The pull back to its place counts by that hold (0x142311839 to 0x1423118e7). The middle of a split edge has min(2 * the number of its first end, 0x101), of which the low byte counts (0x142312055 to 0x142312070). PROVEN source of that byte (installed exe, 2026-12-26): `CPropertyHealth::OnHitpointsChanged` 0x143730280 computes `damage = trunc((1 - hitpoints / maxhitpoints) * 255.0f)` from CPropertyHealth `+0x5C`/`+0x60` (if max is 0 -> 255) and calls 0x14375c840 -> 0x150076400, which writes the render property 0x193 `"Damage"` byte at `+0x31` (`cmp`/`mov [rcx+0x31], dl` at 0x150076418..421). 0x15006e7c0 copies it to the 72-byte render record `+0x28` (0x15006e8a9..ad); the cloth object callback 0x14231ab10 -> 0x14231c680 copies it to cloth object `+0x110` (0x14231c8bd..ff) and packs `q = min(damage + 7, 255) >> 4` into bits 28..31 of cloth object `+0xE4` (0x14231ca6a..cb9d), the `clothConstant.x` the shader reads. `cloth.fx`: `GetDamage = ((clothConstant.x >> 28) & 0xf) / 15.0`; `AddDamageRGB` darkens albedo; `AddDamageAlpha` gives `diffuse.a * (1 - saturate(damage - 0.35))` (MATERIAL_ALPHA_REF 0.3); `AlphaTest` clips below 0.3, so holes open at `damage > 0.35` (q >= 6) and reach diffuse alpha < 0.857 at full damage. Details in `docs/anno117/engine/rendering/ANNO117-CLOTH.md` §5.
- ADDED 2026-12-26, 117 only, Rust: that rule (`Tears` in rust/files/src/cloth, `Cloth::torn`; numbers read from the exe). The game's source is now PROVEN (hit points, above), but the viewer still gives it from a show: the share of the pieces that have let go (`Show::wear`), the viewer's own (matches the 0..255 byte range, not the health formula). Also the viewer's own: torn cloth that has landed is thin, comes apart in its chunks and goes flat (`Felt::lies`, `Pieces::soft`); that part holds for both games. Seen: merchant_ship_01 (117), collapse and earthquake; no ship of 1800 was looked at.
- FIXED 2026-12-26, both games, Rust, shows only: a torn sail went through the mast. The game's shapes (`<Collisions>`) stayed where they are in the
  whole ship, while the show moved mast and sail apart. Each shape now goes with the piece that it stands on, as the cloth sees it
  (`Cloth::carries`, `Solver` in `rust/cloth`, `app/src/cloth`). Tests: a mast that falls against a sail does not go through it; a sail that has landed
  lies flat around the mast.
- LEFT OUT: gusts from explosions; a level that changes with the distance; colliders that hang on a bone the cloth does not hang on (`NF-CLOTH-COLLIDER`); the tangents of the moved cloth; the ropes' own dull surface (they keep their material's gloss), and that they throw no shadow. Not compared with a picture of the running game.
- ADDED 2026-12-24, 117 only: copies without UniqueSimulation share their movement as in the game (`cloth_sharing_117.py`; the engine's rule is in `docs/anno117/engine/data-loading-speed.md`, "Cloth `UniqueSimulation`"). The first 3 pieces of one cloth entry (the number is read from the exe; without it `NF-CLOTH-SHARING-117` and nothing is shared) have a simulation each, the others show one of these in turn at their own place. `STEP_BUDGET` counts each simulation once, so the same work can buy a finer level. MEASURED on governors_villa_02_decorated, 99 cloths: 24 simulations instead of 99, a step takes 13.7 ms instead of 66.3; writing the moved corners (33 to 35 ms) was not faster by this, because every piece still has its own corners (see "FASTER 2026-12-24" below). The temple of Epona, 9 cloths: 3 simulations, level 7 instead of 5, 3.8 ms instead of 7.6. governors_villa_02 (6.3 to 4.2 ms), training_grounds_01 (5.5 to 4.7) and siege_workshop_01 (6.1 to 5.4) gain less; the last two also get one level finer. CHECKED: `tests/test_cloth_sharing_117.py`; two-games check: 1 of 80 objects changed in 117 (its cloth records), none in 1800. Measured by script, not looked at in the app window.
- FASTER 2026-12-24, both games: writing the moved corners into the vertex buffer data. A piece moves its particles once, axis by axis (`particle_axes`), and block copies spread them over the corners (`_Run._spread_corners`). MEASURED, before and after: decorated villa (99 cloths, 24798 corners) 29.2 to 10.0 ms a picture, temple of Epona 1.9 to 0.64, elephant ship 1.8 to 0.66, 1800 flag_01_b 0.20 to 0.12, 1800 washing line with ropes 0.32 to 0.23. CHECKED: 1.47 million written values of these five objects are the same as before, largest difference 0. The copy to the graphics card and the shadows drawn again are not in these times.
- WRONG, 2026-12-27, for the wind: the game takes the colliders of the first piece it draws in a frame, and the wind of the LAST (0x1425345d8; Anno 1800 0x141d881e9). The viewer takes those of the first and the last piece of the object since v0.0.15; before it, both of the first.
- KNOWN since 2026-12-27 (it stood here as UNKNOWN): Anno 1800 shares simulations as well, at most three for each entry without `UniqueSimulation` 1; see "The wind on cloth whose object stands turned, turns, or shares its movement".
- FIXED (`viewer_cloth.refine_parts`): `sunsail_shape06.cfg` did not open (KeyError). Its sail and its ropes are two materials of
  one mesh, and a corner of the sail merges onto a rope's corner that only the rope part draws; the picture position of such a
  corner now comes from the whole cloth. CHECKED: all 11 different cloths of several materials open (10 of 117, 1 of 1800).
  Test: `test_cloth_ropes`.

## Sails that are taken in, and cloth that blows by itself, Anno 117 (2026-12-24)

RENDERFLAG_TRANSFORM, the step that ship sails carry. `app/sail_steps_117.py`; the wind in `cloth.OwnWind` and `cloth_117.py`. Addresses are those of the analysed copy; the four instructions that hold the numbers were found exactly once each in the installed exe (`NF-SAILS-117` when one is missing: sails then hang out and blow in the weather).

- FIXED: a ship at rest showed its open sail and its folded sail together. Now the open one is gone, as in the game. COUNTED over the 86 CFGs that have the step or place a file that has it: 80 lose their open sails and nothing else, and in each of the 80 a folded sail stays there, which the rule does not know of. Three only get their own wind (`fake_emperor_sail_01`, `peregrini_ship`, the Coliseum's sea battle). In three nothing changes, because their steps wait for sailing (`voada_ship_01`, `voada_ship_03`, `tarragon_front_sail_01`). `fake_emperor_sail_01` has no "take in" step, so it shows its open and its folded sail at rest: shipped like that.
- PROVEN (the step, config 0x14558c1b0, reader 0x1424c8c70, runtime 0x14558c238, apply 0x1424c8b70): while its Conditions allow (0x14aa5d2f0) it ORs `Flags` into the state's draw flags (+0x38). A FILE hands them on to all it places (0x14232b720). The state goes whole into the drawn object (+0xb8, setter 0x1424aacb0). **confirmed / WRONG, 2026-12-28 (job 105, installed 117 exe raw `short`/`code` + shipped cfg):** RENDERFLAG_TRANSFORM reader today is `0x1424c9dc0` (class table `0x145590c08` slot 7; `Conditions` -> `config+0x18`, `Flags` -> `config+0x20`; slots 9/10 `0x1424c9e50`/`0x1424c9ec0` expose them for state-machine ids 220/221/271); the OR of `Flags` into draw flags `+0x38` is in protected/obfuscated code (`0x14aa5d2f0` is today `0x14aa5bcc2`, 8974 B, NOT UNDERSTOOD) and the old apply address `0x1424c8b70` is stale (today inside `0x1424c8920`). Shipped 117: 68 cfgs, 111 entries, path `Clothes > Config > Transformer > Config`; `voada_ship_01.cfg` lines 894-897 and 967-970 read `Conditions 4194304` (0x400000) / `Flags 65536` (0x10000). See Job 105 (a) below.
- PROVEN (bit 0x400000, 0x14231b67d): the sail is taken in. States at +0xf4: 0 out, 1 in and not drawn, 2 letting out, 3 taking in, 2000 ms each. A new sail starts out (constructor 0x14a332f00) and folds at once. The step 0x142319ba0 eases a factor f from 1 to 0.005, and 0x14231aaf0 scales the sail by (1, sqrt f, sqrt f) with the first axis along its fold line: the length along the yard stays, the two other directions shrink to it. **confirmed 2026-12-28 (job 105, installed exe raw `code`/`bytes`/`run`):** states `+0xf4`, factor `+0xfc`, alpha `+0x100`, start `+0xf8`, 2000 ms both ways confirmed in `0x14231acd0` at `0x14231b1ca..373`; scale matrix now `0x14231bc20` (shortest-arc `R diag(1,sqrt f,sqrt f) R^T`); **WRONG, 2026-12-28 (job 105):** in today's installed exe `0x142319ba0` is inside thunk `0x142319b80 -> 0x14a472320` and `0x14231aaf0`/`0x14231aa70` is a thunk to `0x14a48ca20` (not the step/scale); the step is `0x14231acd0` and state switch `0x14231c680`, alpha field `+0x100` (not `+0xd4`). Details in "A ship's sails under way, Anno 117" below.
- PROVEN (fold line, mesh reader 0x142309df0, colours 0x1423099d0, `test cl, 0x40` at 0x142309b5e): from the first to the second vertex whose first colour byte has bit 0x40; pure white counts too. Without two marks in different places the sail never folds. CHECKED in the files: all ten meshes with this step have exactly two marks, at the ends of the yard, at right angles to their LocalWindDirection.
- PROVEN (bit 0x10000, 0x14231b791, force 0x1425322c0): with `AllowLocalWind` the cloth blows by itself. Force 0.2 x (1 + 0.2 sin(0.8 t)^16 sin(5 t)^2) x WindStrength along (cos a, 0, sin a) of `LocalWindDirection` (0x14231bf60), turned with the cloth; gravity is 0. This is why ship sails bulge forward whatever the weather does. The same formula as in 1800 (0x141d86930); there the bit comes from units that move, no shipped file has the step. **confirmed 2026-12-28 (job 105, installed exe raw `code`/`bytes`/`run`):** own-wind formula, bit 25 of simulation `+0x108` (`0x142533663 shr eax,19h`), `AllowLocalWind` `C+0xf1` (`0x14253366e`), direction vector `C+0xd0/+d4/+d8` (`0x14231d4a8..d1`), gravity 0 and 2x2x matrix product in `0x142533410`; full formulas in "A ship's sails under way, Anno 117" below. **WRONG, 2026-12-28 (job 105):** old force address `0x1425322c0` and old state-bit address `0x14231b791` are not the current wind/bit code (current wind `0x142533410`; the draw flag bit 22 is read in `0x14231c680`, the own-wind condition is bit 25 of sim `+0x108` at `0x14253365d..668`; see below).
  - `AllowLocalWind`, read again on 2026-12-27 in the installed exe of 117: the rule and the formula confirmed, both addresses WRONG by now (a list is worked on at 0x14231b791). The wind function is 0x142533410: bit 25 of the simulation (+0x108, `shr eax,19h` 0x142533663) and `AllowLocalWind` (`cmp byte [r14+0F1h],0` 0x14253366e), then 0.8, 16, 5 and 2 (0x14253369a to 0x1425336cd), times the direction +0xd0, +0xd4, +0xd8. The same in 1800, confirmed: bit 0 of +0xb0 (0x141d86b9b) and `AllowLocalWind` +0xba (0x141d86ba8), 0.8, 16, 5 and 2 (0x141d86bc9 to 0x141d86bf6). Where today the state bit 0x10000 is copied to these two was not read again. **confirmed 2026-12-28 (job 105, raw `code`):** all addresses in this sentence re-read today and stand: `0x142533663`, `0x14253366e`, constants `0x146323be0` (0.8), `0x14632435c` (16), `0x146324270` (5), `0x146324018` (2), `0x1463239a4` (0.2), direction vector built at `0x14231d4a8..d1`; own wind does not read ship speed or heading. See Job 105 (c) below.
- PROVEN: models look at neither bit (0x1424ba660 asks for 0x80000 only). The cloths' loop (0x14231b550) also hides one with 0x80020, which no shipped step sets.
- COUNTED: 68 CFGs have the step on 111 entries, 2 of them FILEs (the quest's blockade ships). No shipped sequence changes these bits while it runs, so the viewer decides once per sequence.
- VIEWER LIMIT, until 2026-12-28: the two seconds of folding were not shown. Now they are, when another sequence is picked: "Built (job S14)" below.
- NOT FOUND: a place in the people's code (0x143b00000 to 0x143d40000) that raises bit 0x10000, except two debug check boxes. Whether a unit that sails raises it by code was not followed; the viewer's ships do not move.
- CHECKED: `tests/test_sail_steps_117.py` (14, one with the installed exe). Comparison before and after: the 86 files above; of the 80 usual objects of each game none changed. A click on such a cloth says "Wind: its own".

## Ripples in the surface of cloth, both games (2026-12-24)

RIPPLES_ENABLED of cloth.fx: small ripples that slide over sails, flags and awnings. app/cloth_ripples.py; viewer label CLOSE.

- PROVEN, read in each game's own `data/shaders/fx/cloth.fx` (117: vsClothBase and ClothShading; 1800: vsDefault and psDefault). Both say the same: one picture (cClothRippleTex) is sampled twice on the ground plane at `p.xz * cRippleTiling + (cTimer.x, 0) * cRippleSpeed * k`, with k 0.05 and -0.015; the product of the two, each spread to -1..1, times cRippleNormalIntensity is added to x and y of the world normal, after the normal map. `p` is the cloth turned and scaled but not moved to its place. The wind has no part in it, no vertex moves, and ropes (117 psClothLine, 1800 psLine) have none.
- The two k are read from the shader text of the game that is open; tiling, speed and strength from the material, else from the defaults the shipped Cloth material declares (117 cloth.fxm, 1800 cloth.fx: 0.5, 1.0, 0.2).
- Used by 23 of 755 cloth materials in Anno 117 and 674 of 1,258 in Anno 1800. No other kind of material has the switch on.
- Materials with ripples on and no picture named: 10 in Anno 117, 23 in Anno 1800. Anno 117 samples its zeroed texture for these, which bends the normal the same way everywhere (INFERRED: null_texture_117 proves it for the colour picture; that this picture goes through the same reader was not traced). Anno 1800 does the same (PROVEN 2026-12-25): all 23 lack the tag, its cloth.fx declares no default for this picture, and the binder 0x141d42eb0 gives a variable without a texture the default view of its kind, which reads as zeros (0x141d54590). `null_texture_1800.cloth_ripples_on_nothing`.
- Each corner carries the place of its cloth in the wind attributes (mode 6 of plant_wind_1800, a_wind0.xy); finer triangles of viewer_cloth get the same.
- Measured in the real app: the shader's coordinates against a separate calculation, on every ninth pixel in x and y at three moments, as above or below a threshold in three channels. Agreeing comparisons: 117 flag 9,104 of 9,104, 117 sunsail 43,869 of 43,875 (the other six have blended colours), 1800 hanging cloth 6,757 of 6,757. Values within 0.004 of the threshold and pixels showing something else were left out. This checks the coordinates, not the finished brightness.
- LEFT OUT: the parallax of the ripples (commented out in the shipped shaders); when the game's clock starts over (cTimer.x is called wrapped in 117 and clamped in 1800; the period is UNKNOWN). Ripples stand still after 20 seconds without input, like all moving surfaces of the app. Not compared with a picture of the running game.

## Plant wind by distance and object colours, Anno 117 (2026-12-26)

- FIXED: the wind of a plant is whole up to 30 and gone from 100 (distance of the corner x FOV.w), both read from functions_wind.fxh (`wind_pictures.rs`, `swaying.rs` `Fades`); a show's wind blows everywhere. FOV.w = camera +0x694 PROVEN (0x14252e498 reads it, 0x14252e59c stores it at +0x4c of the shader's CameraData; constants.fxh has FOV at +0x40). No picture compared yet.
- FIXED: the steady colour of a COLOR_TRANSFORM was left out in Anno 117 (proof: `ANNO1800` rule and 0x14231ecf0, 0x14231ca17; `parts.rs` `shaded`, `fading.rs`). SEEN on burnt_pyre_01 (fresh yellow wood is charred now) and mountain_coal_workarea.
- FIXED, both games: under a dye mask the dye takes the place of that colour (`u_shade` in scene.frag); a palette dye leaves the glow alone. No picture of a case with both was compared.
- FIXED, both games (in the sources, 2026-12-26; `files/src/{mark_colors,tone}.rs`): marks on the ground take the colour and the alpha of their
  COLOR_TRANSFORM. burnt_decal_08 in hippodrome_stage_1.cfg is a mesh that had its colour already; its alpha (0.41) was missing.
  PROVEN 117: 0x14232a090 takes the four colour bytes of the object (+0x2c), white for a mark of the kind Vehicle (0x14232a2da);
  0x1424deb00 packs half of the colour in 255 steps; `decal_pbr.fx` doubles it, raises it to 2.2 and multiplies the alpha (604).
  PROVEN 1800: 0x141c9d590 (white for Vehicle: 0x141c9d98d), 0x141cd0a70 packs half in 128 steps; `decal_pbr.fx:131-137, 444`.
  PROVEN, alpha of a mesh: its upper four bits, 117 0x1424b4543 and 0x1424bd725, 1800 0x141caad8b. SEEN: roman_river_blocker_01_vulcanos,
  stranded_crate_01, hippodrome_stage_1 (117), production_colony02_27_field_02 (1800). The GLB has these colours too.
- FIXED 2026-12-26, made by the change above: the mark of impact_ground_big_01.cfg (117) was gone. At rest its alpha is 0, only the impact
  (state 32) shows it, and the viewer shows it on purpose, as nothing else of the file has a mesh. Such a part now has the colour of the
  lowest state in which it is seen (`Colors::seen`, the viewer's own choice).
- FIXED, both games (in the sources, 2026-12-26; `Thin` in `files/src/material.rs`): a mesh with a steady alpha is no longer drawn whole.
  PROVEN 1800: below 15/15 it goes to list 8, "Transparent Models" (0x141cab849, 0x141ed5c60), and is mixed (`sbModelAlpha`); only its shadow
  has holes (model_footer.fxh psShadow). PROVEN 117: DitheredClip (model_common.fxh 600, 692) in the effects that define
  ENABLE_USE_ALPHA_DITHERING; water and glass multiply their alpha by that of the colour. SEEN: airship_3d_target_marker of both games,
  special_flower, kontor_colony02_03 (a part with alpha 0 is gone), meadow_dartmoor_ponies. The GLB has it as opacity.
  `cOpacity` of an 1800 `model_pbr.fx` does nothing (DISABLE_MODEL_OPACITY), so such glass plates stay whole.
- CLOSE: the game writes depth for the mixed ones (ZWriteEnable of `sbModelAlpha`), our blended pass does not. OPEN: a mesh of 1800 that
  comes by its colour switches at half of it instead of being mixed (73 .cfg files).
- FIXED (in the sources, 2026-12-26; `export/src/owned.rs`): a GLB has the owner's colour and logo in the picture of the material, worked out
  as scene.frag does; the logo is carried over by the second places of the mesh, triangle by triangle. Seen from behind it is the wrong
  way round there. Where a picture is used twice with other parts of the logo, the first one counts, and the messages say so.

## Colours of placed props, Anno 1800 (2026-12-24)

A .prp can list several colours (`<Colors>`); each placed bush, tree, flower or pot takes one and its texture is multiplied by it. app/prop_colors_1800.py; viewer label CLOSE: the rule is the game's, the number a prop draws is random in the game too.

- PROVEN in Anno1800.exe:
  - Reader 0x141f05280: `Count`, `Color%d.r/.g/.b`; no alpha. A channel that is not written is 1 (0x141ced2d0). Record: colours +0x258 (four floats each), count +0x260, fixed pick +0x268.
  - Reset of a prop instance 0x141d82c70 (its two callers: the constructor 0x141f30c20 and FUT(+8) vfunc1 0x141d82a20): bits 6-9 of +0x80 = `rand() / 15 + rand()` with the same roll, which is `rand() % 15` in those four bits, so 0 to 14. Colour +0x68 = white.
  - CFG props 0x141cbbb80 copy position, turn, scale, colour and flags from their PROP and leave +0x80 alone, so they keep that number. Island plants (0x141f02fa0) and 0x141dc7350 overwrite it with a hash of their position.
  - Pick 0x141f06d90: `colour[number % count]`, times the instance colour. The fixed pick starts as 0xff (0x141f041b0), which is above every shipped count; 0x141cbb380, an editor property, is the only other writer found.
  - Packer 0x141d83480: `trunc(c * 0.5 * 255 + 0.5)` per channel, then `and edx, 0xfffffffc` clears the two lowest bits of blue.
  - Shader functions_prop.fxh UnpackPropColor: `/ 127.5`, then GammaToLinear. Every prop effect multiplies its texture by it; prop_plant.fx:578 only where the leaf mask is above 0.
- Shipped data: 326 of 3,405 .prp files have colours (228 Plant, 56 SimplePBR, 42 Grass), up to 10 each. 280 of them are placed, 9,822 times: 7,297 Plant, 1,353 SimplePBR, 1,172 Grass. None of the 52,224 PROP entries in the CFGs has a colour of its own.
- The numbers 15, 255, 0.5 and the blue mask are read from the exe, 127.5 and the gamma from the shader. Not readable: NOT FOUND is logged and the texture stays as it is.
- The colour goes into the material's base colour factor, so exports carry it. In a .glb the factor also covers the trunk of a Plant: glTF has no leaf mask. That was so for cDiffuseColor before.
- Why it was visible: cDiffuseColor of these plants goes up to 2.0 and is authored together with the palette. Without the palette leaves were too pale, grey or bright.
- Measured in the real app (garden.cfg, watchtower.cfg, logistic_01_01.cfg): the material of every prop with colours equals a separate calculation from the raw .prp. Before: none did. On screen 55,803 of 57,505 runs of 16 pixels show exactly an expected colour; the rest was not traced one by one (INFERRED: edges where two surfaces mix).
- LEFT OUT: the average of the palette (0x141cd85f0, 0x141e8de30), used for baked and low-poly versions the app does not build; the second reader of the pick, 0x141cd3490, same rule, what its list is for is UNKNOWN; cUseTerrainTinting (142 Plant and 42 Grass of the 326 .prp), which multiplies by the island's tint map: an object on its own has no island. Not compared with a picture of the running game.

## Plants and grass on decals, Anno 117 (2026-12-24)

Work plan row 92. Result: nothing to draw for a single asset, so no code was changed. Addresses are those of the analysed exe.

**HasDetails** (72 CFGs, 36 without the `shared/` copies: granaries, warehouses, lavender fields, pastures).

- PROVEN: the decal manager loads `decal_generate_detail.fx` (0x1425685e0), stores its four slots (+0x228 to +0x240, 0x14256c160) and makes two buffers (+0x280, +0x288).
- PROVEN: no reader of these slots or buffers in the manager, in the 27 functions that use its global (0x1472e1a18) or in their 81 direct callees. The code around the manager in the installed exe has the same uses at the same distances.
- PROVEN: **[Job 205, confirmed as far as visible refs 2026-12-30: detail consumer not found; decal_grass_single_01.cfg string only protected 0x14a4d8b30 UNKNOWN; see ANNO117-06-SHADERS.md "Job 205".]** no function of the exe uses the settings (HasDetails +0xbc, DetailMeshEmpty +0xbd, DetailAlphaRef +0xd8, DetailDensity +0xdc and the scale range) together, by byte pattern; no other shipped shader names `cGeneratedDetail`; the exe holds no `decal_detail` name, so the ready-made meshes of Anno 1800 are not loaded either.
- INFERRED: the game draws no such plants. Not proven beyond doubt: a call deeper than one level below the users, or a read by a computed address, would not show up. Not compared with the running game.

**GenerateGrassOnDecal** (730 CFGs with the `shared/` copies).

- PROVEN: **[Job 205, WRONG on address 2026-12-30: `0x142576090` lies inside `0x142575c60` Visible Grass Tiles builder (bytes `48 89 7d 80 4d 3b e0 75 05 4c 2b c2 eb 1d`); actual PlaceGrassOnDecal launcher is `0x1425771e0` (technique 23, `ba 17 00 00 00` at 0x142577744); behaviour confirmed; see ANNO117-06-SHADERS.md "Job 205".]** 0x142576090 finds the grass tiles under each marked decal and runs technique `PlaceGrassOnDecal` (`environment.fx`, `generated_grass.fxh`). It grows nothing: it only switches grass that the island already has on where the decal's picture is clear (alpha under 0.2 in the shader) and off where it is solid.
- PROVEN: **[Job 205, confirmed 2026-12-30: kinds from terrain MaterialIDs2/Alphas2 ground types; colours/shape from prop_sets.xml GrassMaterials; amount from quality/level/bushel grid (`<Density>` unused); see "Job 205".]** which grass, its colour and its amount come from the ground materials of the island under it and the grass types of `data/base/config/engine/prop_sets.xml`. One asset has no island, and any grass chosen for it would be a guess.

Left out by name, needed only if the app ever shows islands: `csUpdateGrassTile`, `csUpdateGrassTileOnDecal`, `csGenerateBushels`, `vsGrass` and the four grass pixel shaders.

## Stiff banners, and their swing in an effect (2026-12-25)

- PROVEN (files), Anno 117 `celtic_townhall.cfg`: its green wall banners belong to the main mesh (material `public_celtic_townhall_cloth`, ripple 0.1), the others are `celtic_banner_01` (0.0736) and `flag_pedestal_01` (0.016). All have WIND_RIPPLES_ENABLED and a stiff shader (ShaderID 8): the game gives them a small ripple, no cloth movement. The app's ripple follows `ApplyWindRipplesVS/PS` of functions_environment.fxh.
- ADDED (user's wish, both games, VIEWER'S CHOICE, not from the game): while an effect plays, thin upright rippling sheets swing about their upper edge in blasts and storms and calm down again; one on a wall swings only away from it (`app/banner_flaps.py`; the blasts come from `moved_air.Air.flaps`). Without an effect all is as before.
- SEEN on screen: Anno 1800 `cultural_02_main`, the two large banners in "Blown up". Anno 117 only in the tests so far. Test: `test_banner_flaps`.
- IN RUST (2026-12-26): `rust/app/src/hanging_sheets.rs` and `Air::flaps`. Same answers as Python on 600 made-up shapes (56,058 corners) and 400 moments, largest difference 6e-15. Seen without a window in "Torn away by a storm": Anno 1800 `cultural_02_main` (both large banners blow out), Anno 117 `celtic_townhall.cfg` (the wall banners stand off a little). A blast was not seen on a banner.

## Plants and colours on parts that move (Rust, 2026-12-26)

Parts that hang on joints, turn, wait for a state or grow with the distance (DISTANCESCALE) are drawn as a figure.

- **Wind and colours of plants were lost there.** Nothing told the shader which of their corners are plants: the wheat of
  `agriculture_01_field_09.cfg` (Anno 1800) stood still. `Model::plants_that_move` (rust/app/src/model.rs) now gives them the wind,
  the colour of the island's map and the varied colour of props. Only this field of 419 moving objects of both games had it when
  counted; parts that wait for a state came into the figure later and were not counted. Seen in pictures at seconds 2 and 4.
- **Parts were squashed into a plane.** The two shaders for joints did not know wind mode 8 (only colours, no wind), so x became 0:
  the standing stones of `ceremonial_ground.cfg` (Anno 117). It needs plants, something that moves and a material that reads
  corner colours in one object.
- **Uneven ground was lost there as well.** `Model::puts_on_ground` (model.rs) lowers their corners like those of what stands
  still. It builds and changes nothing on the 4 objects looked at; no object with ground that differs was looked at. OPEN: parts
  that hang on something, walk or have joints of their own.

## Anno 1800: CClothManager, CClothEdgeTessellator, cloth LOD and mesh density (2026-12-27, plan 16)

All addresses and bytes below were read in the installed `Anno1800.exe` (`Bin\Win64`, image base 0x140000000) and the
shipped files; nothing here is taken from 117. This section only adds the mesh-resolution/LOD/tessellation part; the
solver step, wind, pins and damage are in the sections above and in `ANNO1800-04-RDM-MESH-SKELETON.md` section 8.

### 1. Classes, vtables, globals and the four objects involved

- **CClothManager** (`rd3d`, CPU solver/manager): ctor `0x141e504a0` (`4C 8B DC 49 89 4B 08 ...`), primary vtable
  **`0x145208b38`** written at `0x141e50548`, secondary `0x145208ab8` at `+0x8` (`0x141e50552`), name `"CClothManager"`
  (`0x145209f10`), global pointer **`0x1462bc7f0`** written at `0x141e506be` (`48 89 35 2B C1 46 04`), ctor sets `+0x48 = 3`
  (`0x141e506c5`). Manager list/vtable slots (`slots 0x145208b38`): 0 `0x141e506e0` dtor, 1 `0x141d86000`, 4 `0x141e508a0`
  (clears cloth list / releases level objects via `0x141c7f460`), 10 **`0x141e50a00` Update**, 11 `0x141dad210`,
  14 `0x141e50bc0` (wind-zone vector accessor, `0x141e50bc7: q[arg1+0x138]=q[arg1+0x130]`). Secondary vtable slot 6
  `0x141e51c60 -> 0x14f9a91d0 -> 0x141c7efd0` (**builds level 0 of a cloth mesh**); slot 11 `0x141e51ca0` (on release:
  waits the job `0x1400c9fe0`, `0x141c800e0(t1)`, then resets `L+0x34=0, L+0x38=-1, L+0x3c=0, L+0x88=0, L+0x90=0`).
  Manager fields from ctor: `+0x30/+0x50/+0x60` trees/maps, `+0x70` tree, `+0x80` vtable `0x1452057e0`, `+0xb8` vtable
  `0x145205838`, `+0xd8..+0xe8` vector, `+0xf0` tree/vector of cloth objects, `+0x100..+0x110` vector (ready/hidden),
  **`+0x118..+0x120` pending rebuild queue** (vector of pointers to level containers L, max 1 entry: 0x141d88420 checks
  `(end-begin)>>3 >= 1`), `+0x130..+0x138` wind-zone vector (0x14-byte records), object size `0x148`.
- **CClothRenderer** (id 0x05, vtable `0x1451fd108`; corrected identity in `ANNO1800-04-RDM-MESH-SKELETON.md` 8): slot 8
  **`0x141d863b0` UpdateLOD** and slot 9 `0x141d866a0 -> 0x141d87840` (`UpdateClothSimVertexSB`). UpdateLOD is called with
  the renderer object **Ren** (`this`): `Ren+0x78..+0x80` = list of cloth instances **I**; `Ren+0x90..+0x98` = active list of
  simulations **S** rebuilt each frame by `0x141d88020`; `Ren+0xc0` = capped frame time; `Ren+0xc8` = phase counter 0..7;
  `Ren+0xd8` = running base vertex offset in `cClothSimVertices`.
- **View object** behind global `0x1462bc808`: created at `0x141c3df37..0x141c3df66` (vtable `0x145208698`, global stored
  `mov [0x1462bc808],rbx`), embedded view subobject at `+8` constructed by `0x141c78f00`; camera position is
  `[0x1462bc808]+0x10..+0x18` (used by 0x141d88420 and `0x141c90dc0`).
- **I** = cloth instance/placed node (list Ren+0x78): `+0x40..+0x78` matrix passed to `0x141fb2000`,
  `+0x90/+0x94/+0x98` world position (**LOD distance origin**), `+0xa8 -> S`, `+0xb4` 32-bit constant word
  (byte 0 = damage, bits 8..13 = previous simulation level written by 0x141d88420, bits 14..21 = logo atlas index),
  `+0xd4` base vertex offset (copied from Ren+0xd8 by 0x141d88020).
- **S** = cloth simulation (list Ren+0x90, shared by instances through `I+0xa8`, `0x141e50bd0` reference-counts it at
  `S+0xa8` word): `+0xa0 -> L`, `+0xa8` flags dword (bit 21 = 0x200000 active, bit 23 = 0x800000 skip/slot flag, bit 22
  = 0x400000), `+0xaa` dirty bits, `+0xab` byte compared with instance damage, `+0xac..+0xc0` AABB, **`+0xc4` current
  (displayed/simulated) level**, **`+0xc8` target level for the next step**, `+0xd0` last frame index, `+0xd4` base
  vertex offset, `+0x138` per-LOD runtime arrays, `+0x150` per-LOD simulation records (stride 0x20).
- **L** = cloth mesh/LOD container (the object 0x141e51c60/0x14f9a91d0 owns, at `S+0xa0`): `+0x10` `std::string` name
  (copied into the tessellator), `+0x34` status bits (bit 0 = a build job finished, cleared by manager Update; bit 1 =
  tessellation failed, permanent stop), `+0x38` highest built level index (starts 0 after level 0), **`+0x3c` highest
  requested level index** (starts 0, incremented when a job is queued), `+0x40..+0x50` vector of pointers to level
  records (8 bytes each; level n at `L+0x40[n*8]`), `+0x60/+0x68/+0x70` buffers/aggregates rebuilt by `0x141c7f4f0`.
- **R** = one level record, **0x220 bytes** (ctor `0x141c80170`; dtor `0x141c80350`):
  `+0x00` vertex count (uint), `+0x04` triangle index count (3 per triangle), `+0x08` line/rope index count (2 per line),
  `+0x10..+0xf0` seven vertex-stream blocks of 0x20 bytes each (int stream ID at block+0, `std::vector` at block+8 of
  0x18-byte entries `{int id, int flags/count, int strideBytes, void* data}`), `+0xf0` line/rope index pairs,
  `+0x108` edge vectors (float3, one per edge), `+0x120` pointer to per-edge squared lengths (float),
  `+0x128/+0x12c/+0x130` cumulative base offsets of this level (copied from the previous level at 0x141c7ff55..75),
  `+0x134` constraint/edge-list entry count, `+0x138` triangle indices before remap, `+0x150` constraint pairs (2 ints
  per entry), `+0x168` int flags per constraint (bit 0 = edge marked as midpoint pin), **`+0x180` = number of unique
  surviving edges after weld/remap (the cost multiplier)**, `+0x188` remapped triangle indices, `+0x1a0` unique edge
  array (2 ints per edge, count `+0x180`), `+0x1b8` vertex remap/dedup array, `+0x1d0` tree, `+0x1e0` refinement
  triangle count, `+0x1e8` refinement triples, `+0x200` pinned vertex indices, `+0x218` longest edge length (float).

### 2. Level choice: distance x camera FOV factor only (no size/screen area)

**Wanted level** (per instance I, `0x141d88420`):

```
d       = | cameraPos - I.pos |                    cameraPos = [[0x1462bc808]+0x10,+0x14,+0x18]
                                                   I.pos     = [I+0x90,+0x94,+0x98]
F       = tan(view.fovY * 0.5) / tan(0.375)        view.fovY = [view+0x134] (radians, default pi/4 = 0x3f490fdb)
wanted  = trunc((1 - clamp((d - 20) * F / 60, 0, 1)) * 7)      // integer 0..7
```

- Instructions: constants loaded at `0x141d88483` (`0x14550dce0` = 20.0f, bytes `00 00 a0 41`), `0x141d88490`
  (`0x14550dda4` = 60.0f, `00 00 70 42`), `0x141d8849e` (`0x14550dc58` = 7.0f, `00 00 e0 40`), `1.0f` at `0x141d88476`
  (`0x14550d868`). Distance: `0x141d884ef` loads `[0x1462bc808]`, `0x141d884f6/fb` loads `+0x10/+0x14/+0x18`,
  subtracts `[rbp+0x90/94/98]` at `0x141d88508..28`; formula at `0x141d88562..0x141d88591`: `subss xmm0,xmm7` (d-20),
  `mulss xmm0,[rbx+0x6f4]` (`0x141d88570`), `divss xmm0,xmm8` (/60), `maxss` 0, `minss` 1, `1-x`, `*7`,
  `cvttss2si rbx,xmm0` (`0x141d88591`).
- **F is the view's FOV distance scale**, written by view matrix update `0x141c79ff0`: `0x141c7b882` loads `[rsi+0x134]`,
  `0x141c7b88a` multiplies by 0.5 (`0x14550d700`, `00 00 00 3f`), `0x141c7b8a2` calls `tanf` (`0x144b9b450`, verified
  2/pi range reduction), `0x141c7b8aa` loads 0.375f (`0x14550d678`, `00 00 c0 3e`), `0x141c7b8b2` calls `tanf`,
  `0x141c7b8e2 divss`, `0x141c7b8e6` stores `[rsi+0x6ec]` and `0x141c7b8f2` its square at `[rsi+0x6f0]`. The view
  subobject starts at manager+8, so view+0x6ec = **`[0x1462bc808]+0x6f4`** and view+0x6f0 = `+0x6f8` (the latter is the
  cluster/scale factor). Ctor `0x141c78f00`: `i[+0x134] = 0x3f490fdb` at `0x141c79056`, `i[+0x138] = 0.5f` at
  `0x141c79060`. With default 45°: F = tan(22.5°)/tan(0.375) = **1.0523008**, so level 7 at d<=20 m, level 0 at
  d>=20+60/F = **77.018 m**, one level per 60/(7F) = 8.145 m.
- There is **no mesh size, screen area or triangle-count term** in the level choice. A size test exists only as the
  generic object visibility cull inside CLOTH node update `0x141c90dc0`: at `0x141c90fa3..0x141c90fc9`,
  `maxAABBextent * objectScale * 540 / (distance * 0.393626571)` (constants `0x14550d68c`, `0x14550ded8`) is compared
  with `[0x1462bc5e8]+0xb8` (MinimumObjectSizeInPixels); below it the node returns 0 (not drawn), which only removes
  cloth, never selects a coarser level.
- **Smoothing and sharing:** `0x141d88430` increments `Ren+0xc8`, wraps at 8 (`0x141d88441 cmp eax,8`), so `phase==0`
  once every 8 calls. For each instance: `0x141d88637` reads current `S+0xc4`; if `phase != 0` candidate = current
  (`0x141d8864f`); if `phase == 0` candidate = current-1 if wanted<current (`0x141d88643`), current+1 if
  wanted>current (`0x141d8864a`), else wanted. `0x141d88651..5f` clamps candidate to `L+0x38` (highest built level).
  `0x141d88662..72` writes previous `S+0xc4` into `I+0xb4` bits 8..13 (`and [rbp+0xb4],0FFFFC0FFh; and ecx,3Fh;
  shl ecx,8; or`). `0x141d88678..83` stores **max(candidate, S+0xc8)** into `S+0xc8`: instances sharing one
  simulation take the finest wanted level. `S+0xc8` is cleared to 0 at `0x141d8838e` each frame when `0x141d88020`
  puts S on the active list `Ren+0x90`, so the target is recomputed per frame before the budget pass.
- **Lazy build request:** if `L+0x38 < L+0x3c` (build pending) skip; if `min(wanted,10) <= L+0x3c` skip
  (`0x141d8859d..af`); if `L+0x34 & 2` (failed) skip (`0x141d885b4`); if manager pending queue already has 1 entry
  skip (`0x141d885b8..e0`); otherwise push L into `[0x1462bc7f0]+0x118`, start job `0x1400ca070(jobMgr=[0x1462bc210],
  id=i[0x1462da2f8], L, 0, 0)` (`0x141d88627`) and increment `L+0x3c` (`0x141d8862c`). Job body is `0x141c800d0 ->
  0x141c7fe80`. L is level-built on demand; level 0 exists from load, levels 1..7 are created only as distance wants
  them.

### 3. Cost budget and simulation passes

- In `0x141d863b0`: `[0x1462bc7d0]+0x4d60` is the frame/time state; `+0x3c` (ms) is clamped to **66** and stored
  `Ren+0xc0` (`0x141d864a0 mov eax,42h`, `0x141d864af mov [rdi+0xc0],r15d`). Then `0x141d88020` (rebuild lists, base
  vertex offset), `0x141d88420` (above), then the cost loop over active simulations `Ren+0x90..+0x98`.
- For each active S: `lodIdx = min(S+0xc8, 10)` clamped to `L+0x38` (`0x141d86528..3d`); record = `L+0x40[lodIdx]`
  (`0x141d86555`); `n = max(2, trunc(pow(1.3, S+0xc8) * 3 - 1)) * R+0x180` (`1.3` double `0x14550da28`,
  `3.0` `0x14550da60`, `1.0` `0x14550d9f8`; `0x141d86541..0x141d86576`); sum over all active S; if sum **> 0x4e200
  (320,000)** (`0x141d865a5 cmp esi,4e200h`), decrement `S+0xc8` by 1 for every active S whose target is nonzero
  (`0x141d865c0..0x141d865d4`). Note exponent uses the target level `S+0xc8`, the record pointer uses target clamped
  to built levels, and `R+0x180` is the unique surviving edge count (not the authored edge count).
- **Passes per step** in `0x141c850e0`: `n = trunc(pow(1.3, S+0xc8) * 3 - 1)` with the same double constants
  (`0x141c85659..0x141c8569a`); if `n <= 2` no loop (`0x141c8569f cmp eax,2`), else `n-2` iterations of
  `0x141cf07f0 + 0x141c83590` (`0x141c856a4..d3`), then one final `0x141cf0d80 + 0x141c83590`; at the end
  `S+0xc4 = S+0xc8` (`0x141c859a3`). Effective passes = max(1, n-1).

| level | edge limit to build it (m) | pow(1.3,L) | n=trunc(pow*3-1) | passes in step (=max(1,n-1)) | cost factor (=max(2,n)) |
|---|---|---|---|---|---|
| 0 (authored) | none | 1.00000 | 2 | 1 | 2 |
| 1 | 0.5 | 1.30000 | 2 | 1 | 2 |
| 2 | 0.384615 | 1.69000 | 4 | 3 | 4 |
| 3 | 0.295858 | 2.19700 | 5 | 4 | 5 |
| 4 | 0.227583 | 2.85610 | 7 | 6 | 7 |
| 5 | 0.175064 | 3.71293 | 10 | 9 | 10 |
| 6 | 0.134665 | 4.82681 | 13 | 12 | 13 |
| 7 (finest) | 0.103588 | 6.27485 | 17 | 16 | 17 |

(Finer levels 8..10 are guarded by the min(...,10) / L+0x38 clamps but `wanted` never exceeds 7 because of the 7.0f
constant; no request above 7 can be generated.)

### 4. Edge tessellation: level 0 from RDM, level n+1 from level n

**Level 0** (`0x141c7efd0`, reached from `0x141e51c60 -> 0x14f9a91d0 -> 0x141c7efd0(L, source)`):
1. Allocates a 0x220-byte record (`0x141c7f083` with `ecx=0x220h`) and constructs it with `0x141c80170`.
2. `0x141c7ed00(..., L+0x10, record)` parses the cloth `.rdm` entry (`0x144287460`), `0x141c7e610` calls
   `0x14f908dc0` to fill the vertex streams, and copies triangle indices from the RDM into `R+0x138` (`0x141c7e654..87`;
   format 5 copy 4 bytes, format 3 widen). `0x14f908dc0` maps RDM vertex elements into the 7 stream block IDs:
   element type 0 -> stream 0 (positions, 12 B stride), type 4 -> stream 6, type 5 -> stream 5; the remaining streams
   are built from the colour/pin data (`0x141c807b0`, `0x141c810e0`).
3. `0x141c807b0` builds the constraint list `R+0x150` from triangle edges and rope lines; `0x141c810e0` merges/filters
   the constraints and builds rope/edge helpers; `0x141c80600` welds vertices with equal rest position (updating
   `R+0x1b8`; merges pin bit 0x1, group bits 0x78, tear/level bits 0x7f80); `0x141c80dc0` builds the unique edge set
   `R+0x1a0` and sets **`R+0x180` = count** (`0x141c80fb8 mov [r14+0x180],edx`); `0x141c81a60` computes tether paths to
   the nearest pin; `0x14f90c5d0/0x14f90c930/0x14f90cd30` compute edge vectors, edge squared lengths, longest edge
   `R+0x218` and pinned index list `R+0x200`; `0x14f908ae0` builds refinement triples `R+0x1e8` (count `R+0x1e0`).
4. `0x141c7efd0` marks constraint flag bit 0 when the endpoints' group nibbles differ by exactly one:
   `0x141c7f29d..2b0` computes `abs(((flagA>>3)&0xF) - ((flagB>>3)&0xF))`, `jne` skip, else
   `or dword [rax+rcx*4],1`. (Group mask is 0x78 of the tessellator flag word; stream 1 flag word: bit 0 pin, bit 1
   line/copy, bits 3..6 group, bits 7..14 roll/tear field.)
5. Stores level 0 pointer into `L+0x40[0]` (`0x141c7f3ad`), `L+0x38 = 0`, `L+8 = 1`, calls `0x141c7f4f0` to build
   buffers (`0x141c7f3bd`).

**Level n+1** (`0x141c7fe80`, job `0x141c800d0`):
- Source record = `L+0x40[L+0x38]` (level n). Allocates new 0x220-byte record, inits with `0x141c80170`.
- Computes `f3 = powf(1.3f, (float)n)` (`0x141c7feec` loads float `0x14550d8c8` = 1.3f, `0x141c7fef4` calls
  `0x1443fe4c0`), then **`limit = 0.5f / f3`** (`0x141c7fef9` `0x14550d700` = 0.5f, `0x141c7ff01 divss`). Thus
  level 1 uses 0.5 m, level 2 0.5/1.3 = 0.384615 m, ..., level 7 0.5/1.3^6 = 0.103588 m.
- Initialises the stack tessellator `0x141c7c130(&tess, L+0x10)` (copies the mesh name string, clears trees/vectors)
  and calls **`CClothEdgeTessellator::TessellateEdges` `0x141c7c330(tess, srcRecord, newRecord, limit)`**
  (`0x141c7ff22`; source file literal `...\Common\Cloth\ClothEdgeTessellator.cpp` at 0x1451e9e30, function name
  `0x1451e9e88`, log `"Aborted cloth edge tessellation because of too many vertices!"` at 0x1451e9de0).
- On success copies cumulative base offsets `new.+0x128 = src.+0`, `new.+0x12c = src.+0x12c + src.+4`,
  `new.+0x130 = src.+0x130 + src.+8` (`0x141c7ff55..75`) so levels of one mesh concatenate in one buffer;
  validates with `0x14f90c5d0` (edge vectors), `0x14f90c930` (edge squares + longest edge +0x218),
  `0x14f90cd30` (pinned list +0x200) (`0x141c7ff82/8e/9a`); if any fails, frees the new record and sets
  `L+0x34 |= 3` (bit 0 done, bit 1 failed permanent); else stores it at `L+0x40[(L+0x38+1)*8]` (`0x141c7ffcd`) and
  sets bit 0 by `lock or dword [L+0x34], eax` (`0x141c7ffd8`, eax=1).
- **Manager Update `0x141e50a00`** drains `[0x1462bc7f0]+0x118`: for finished entries (bit 0 of `L+0x34`), clears
  bit 0 (`0x141e50b4a`); if bit 1 failed skip; if `L+0x40[L+0x38+1]` exists (`0x141e50b67`), `lock inc dword
  [L+0x38]` (`0x141e50b69 F0 FF 41 38`) and calls `0x141c7f4f0(L)` (`0x141e50b6d`) to rebuild buffers (`0x141c7f630`,
  `0x141c7fb20` for two buffer sets, aggregate `L+0x70`); then removes L from the pending vector. So a level appears
  at most one job step after it is requested, and `L+0x38` is what the level formula clamps to.

**`TessellateEdges 0x141c7c330` steps (PROVEN):**
1. Checks the source record has vertices/triangles/streams/constraints/nonzero edge count; clears its own trees and
   vectors, resets the done-edge list (`0x141c7c46d q[tess+0x40]=q[tess+0x38]`); calls **`0x141c7c800(tess)`**
   (`0x141c7c587`).
2. `0x141c7c800`: for every source constraint edge (`R+0x134` count, `R+0x150` pairs), computes length from stream 0
   positions; if **`length >= limit`** pushes it into the waiting max-heap (`0x141c7c900 comiss limit,length`,
   `0x141c7c906 jbe 0x141c7c94e`, heap insert `0x141cefd30` at `0x141c7c969`), else into the done list
   (`0x141cf4af0` at `0x141c7c947`). Builds edge -> adjacent-triangle map (`R+0x138` index triples, tree at
   tess+0x60 via `0x141cf4900/0x140238e60`) and inserts rope/line pairs (`R+0xf0`, tree tess+0x70). Allocates the
   destination streams: capacity `tess+0x34 = srcVertexCount + 4*srcConstraintCount` (`0x141c7cb93`), copies each of
   the 7 stream entry lists and their data (`0x141c7cba0..0x141c7cd92`); finally sets `dst.+0 = src.+0` (`0x141c7cdb5
   89 01`).
3. Split loop in `0x141c7c330`: while waiting edges remain: `0x141c7c5a0` loads `dst.+0` vertex count,
   `0x141c7c5a6 cmp ecx,0FFFFh`, `0x141c7c5ac jae 0x141c7c654`: if vertex count **>= 65535** stop splitting, log the
   message and go to finalize. Otherwise pop the longest waiting edge and call **`0x141c7d110(tess, edge, flag)`**
   (`0x141c7c627`).
4. `0x141c7d110` splits one edge: if dest vertex count reached capacity, doubles capacity and reallocates every
   stream (`0x141c7d154..`); new vertex index = old dest vertex count, dest count incremented (`0x141c7d23b..`); calls
   **`0x141c859c0(tess, vA, vB, newIdx, edgeFlag)`** to create attributes; splits all adjacent triangles
   (`0x141c7d560`, `0x141c7dbe0`) and updates the done/waiting lists: each of the two half edges `(vA,new)` and
   `(vB,new)` is queued in the heap if `length > limit` (`0x141c7d427 comiss limit,length`, `jb 0x141c7d485` and
   `0x141c7d4c4 jb 0x141c7d517`; here equality goes to done, unlike the initial `>=`), else appended to done.
5. **`0x141c859c0` midpoint rules** (per stream ID = entry id):
   - stream 0 (positions, 12 B): new = `(posA + posB) * 0.5` (`0x141c85ac4..0x141c85ad3`);
   - stream 1 (flag word, 4 B): new = 0 (`0x141c85ae0`); if `edgeFlag & 1` set bit 0 (`0x141c85ae7..f4`); if either
     endpoint has bit 1 set bit 1 (`0x141c85af9..b09`); bits 7..14 = `min(2 * ((flagA >> 7) & 0xFF), 257) << 7`
     (`0x141c85b0f..0x141c85b26`; note 257<<7 sets bit 15 when 2*value >=256; effectively doubling the tear/roll
     level, clamped to 257);
   - stream 4 (float, 4 B): if both endpoint values are 0.0f new = **0.2f** (`0x14550d604` = `CD CC 4C 3E`), else
     average (`0x141c85b2e..0x141c85b5d`);
   - stream 5: copies 4 bytes from endpoint A (`0x141c85b67..0x141c85b85`);
   - stream 6: averages `stride/4` floats of both endpoints (`0x141c85b8e..0x141c85d22`; 16 bytes = 4 floats when
     stride is 16);
   - streams 2 and 3 are not written here (their new slots are produced by the tether step below; other ids are
     zeroed at `0x141c85e11`).
   - **Tether/nearest pin** (`0x141c85e23..0x141c85e59`): computes edge length L; compares tether path fields of A
     and B (float array at stream 3, data pointer from block 0x78); new stream 2 (anchor index) =
     anchor of the nearer endpoint; new stream 3 (path length) = nearer path + 0.5*L. New vertex is **pinned** only
     when the edge was marked (`edgeFlag & 1`, i.e. group difference exactly 1, see 0x141c7efd0 above).
6. **Finalize `0x141c7cdd0`**: calls `0x141c7dd80` (dedups/sorts triangle records), copies done-edge list to
   `dst.+0x134` count (`0x141c7ce1f`), `dst.+0x150` pairs (low 31 bits of endpoint B) and `dst.+0x168` flags
   (`0x141c7ce39..0x141c7cef2`); calls `0x141c7cef7 -> 0x14f908470` (welds the two vertices created on a seam by
   copying/merging `dst.+0x1b8`; a welded copy maps to the surviving vertex) and `0x141c7cf07 -> 0x141c7e240`
   (rebuilds surviving unique edges from remapped constraints, setting **`dst.+0x180`** at `0x141c7e37e` and
   `dst.+0x1a0`); remaps triangle indices `dst.+0x138` through `dst.+0x1b8` into `dst.+0x188`
   (`0x141c7cf40..0x141c7cfc5`, triangle count `dst.+4`); copies rope pairs into `dst.+0xf0` and sets `dst.+8 =
   2 * ropeCount` (`0x141c7cfe1..0x141c7d0dc`); verifies `dst.+0 <= 0xFFFF` (`0x141c7d0ec cmp dword [rax],0FFFFh`,
   `ja 0x141c7d0fe` fail) and returns success.
- On any failure (invalid streams, or vertex count > 65535) `0x141c7fe80` frees the new record and sets the
  permanent-failed bit `L+0x34 |= 3`; the previous level stays and no further level is requested for this mesh.
  If the cap 65535 is reached during splitting, splitting stops at <=65535, the log message is emitted, and the
  partially refined level is kept if finalize passes. `L+0x218` is computed from the longest surviving edge
  (`0x14f90c930`: `sqrt(max squared length)`) and also serves the collider margin (above).

### 5. Shipped data checks (Anno 1800)

- Extracted `data/config/export/main/asset/properties.xml` (629,867 bytes) and searched case-insensitively for
  `cloth`, `Gravity`, `WindStrength`, `LocalWind`: **0 hits**. CClothManager has no tag/defaults in the settings
  files; its numbers are the exe constants above. (`anno_research both about Cloth` likewise finds only text/asset
  strings, no settings entry.)
- Extracted `data/shaders/include/constants_cloth.fxh` (1,182 bytes) and `data/shaders/fx/cloth.fx` (30,532 bytes):
  `cbCloth` contains only `cClothWorldMtx[16]` and `cClothConstant[16]` (`MAX_CLOTH_BATCH_SIZE 16`), and
  `ClothSimVertex` is 24 bytes (position + packed normal/tangent/bitangent). The shader reads
  `GetVertexDataOffset = clothConstant.w` (base index into `cClothSimVertices`, filled from `I+0xd4` = running
  `Ren+0xd8` offset in `0x141d88020`), `GetObjectColor`, `GetObjectDyeColor`, `GetAtlasIndex` (y bits 0..7),
  `GetNoTerrainAdapt` (y bit 16), `GetObjectPositionY` (z), `GetDamage` (y bits 8..15). It **never reads a LOD,
  edge length or tessellation level**; geometry density and level are decided only on the CPU in the functions
  above. (Materials/LOD selection per cloth do not exist in the shader; cClothRippleTex is pixel-normal only.)
- The C4b stream of cloth `.rdm` meshes is the per-vertex pin/flag source decoded by `0x141c7ea10` (above section,
  1,251 CLOTH entries in 415 CFGs, audit `tools/dev/audit_cloth_1800.py`); the tessellator's 32-bit flag word then
  carries pin bit 0, line bit 1, group bits 3..6 (0x78), tear bits 7..14 (0x7f80, with doubling into bit 15).

### 6. What the viewer should compute (and where current Rust can still differ)

- **Level target per cloth instance:** `wanted = trunc((1 - clamp((dist - 20) * F / 60, 0, 1)) * 7)` with
  `dist = |cameraWorldPos - clothObjectWorldPos|` (the cloth object's own world position `I+0x90..+0x98`, not a
  model origin or a bounding-box centre), and `F = tan(fovY/2) / tan(0.375)` (vertical FOV in radians; 0.375f and
  0.5f are the exe constants, default fovY pi/4). For each shared simulation take the maximum wanted over its
  instances. Move the actual level at most one step per 8 render updates; clamp to the highest built level. No size
  or screen-area term enters this number.
- **Mesh density:** level 0 = the authored `.rdm` cloth mesh. Level n+1 splits the level-n triangle/rope mesh at
  edges longer than `0.5 / 1.3^n` metres, longest edge first, adding a vertex at the midpoint with the attribute
  rules above; cap 65535 vertices per level. For a viewer that builds all levels at load, the seven split limits
  are 0.5, 0.5/1.3, ..., 0.5/1.3^6 (0.5, 0.384615, 0.295858, 0.227583, 0.175064, 0.134665, 0.103588 m), giving
  levels 0..7. Count **unique surviving edges after weld/remap** (`R+0x180`), not the authored constraint count.
- **Budget:** per frame sum `max(2, trunc(1.3^target * 3 - 1)) * unique_edges(targetLevel)` over active cloth
  simulations; if the sum exceeds 320000 (`0x4e200`) drop every target by one. The engine does **not** cap a
  model's permanently built finest level by this budget: each simulation builds levels 0..7 on demand and the
  budget only lowers the target of active simulations for the step/frame. Hidden/culled cloths are absent from the
  active list (`Ren+0x90`) and cost nothing. Current `Loom::new` in `rust/app/src/cloth/woven.rs` still selects one
  model-wide `fine` level by all stepped cloths' edge*passes at the finest level, which makes cloth-heavy ships use
  a coarser maximum than the game; the engine's lazy per-simulation rule above is the one to follow. `swings.rs`
  already applies the per-step 8-frame move and the 320000 drop; the remaining differences are that model-wide
  cap, the distance origin (part placement vs the cloth object's own world position), and that the engine's
  budget is global over active cloths of the scene, not per model.

### UNKNOWN / not checked here

- The exact meaning of the levels' 7 vertex streams besides stream 0 (positions), 1 (pin/flag word), streams 2/3
  (anchor/path used by tether), stream 4 (float 0.2 default on split), stream 5 (4-byte copy) and stream 6 (16-byte
  average); stream 2/3 producers for level 0 are inside `0x141c810e0`/`0x141c81a60` and were only seen by their
  field accesses here. Not needed for level, edge limit or edge count.
- LOD bits 8..13 of `I+0xb4` written by `0x141d88420` (`0x141d88662..72`): no reader was found in cloth code or in
  `cloth.fx` (`GetAtlasIndex` reads bits 14..21 into y bits 0..7); `0x141e50fe0` copies the whole dword. Whether
  anything else consumes these 6 bits in 1800 is UNKNOWN.
- Tie-breaking order for equal-length waiting edges inside the heap `0x141cefd30` (existing `rust/cloth/src/refine.rs`
  comment says "of equal ones the last that came"; not re-proven in this pass); this can change which equal edge is
  split first and therefore exact vertex order, never the split threshold or counts.
- Exact job-thread timing (how many frames the async level build takes, job queue details of `0x1400ca070`) and
  the meaning of `S+0xa8` flag bits beyond the 21/22/23 checks used here.
- No new shipped-file count of cloth meshes was run in this job beyond the extracted `properties.xml`,
  `constants_cloth.fxh` and `cloth.fx`; the 1,251 CLOTH entries / 415 CFGs number is the existing audit quoted in
  this file above, not re-counted here.

## The wind on cloth whose object stands turned, turns, or shares its movement, both games (2026-12-27)

Asked by the user at 16:59: "figure out how the wind direction changes in the game". Every instruction below was read again on
2026-12-27 in the installed exe of that game (`anno_research.exe <game> code <address>`); what older notes say otherwise is marked there.

| What | Anno 1800 | Anno 117 |
|---|---|---|
| The particles hang in the cloth's own space, at the raw places of the `.rdm` | PROVEN: the restart 0x141c84da0 copies them (0x141c84e7e); the matrix +0x40 that it goes through is the identity (0x141c84cf0 -> 0x141c82b70, from 0x145e64e90) | PROVEN: the restart in the step 0x142310c10 copies them through the matrix +0x40 (0x142310ee0), and that is the identity: a new simulation gets it for both matrices (0x14a443b90, from 0x146bdad70) |
| Each picture turns the simulation with its object | PROVEN: 0x141d88420 writes the inverse of the node's world matrix (+0x40, made in 0x141c91530) into the simulation's first matrix, 0x141d8869d to 0x141d886c7; skipped when more than one piece shows it (`ja` 0x141d8869d) | PROVEN: 0x14acf74e2 `cmp word [rbx+0A8h],1`, inverse by 0x142279330, stored to 0x14acf750a |
| Gravity and wind are turned with it and keep their length | PROVEN: 0x141c830a0, +0xf0 and +0xfc through the rows +0, +0x10, +0x20, then made as long as before | PROVEN: 0x14230ed70, the same formula |
| Pieces that share a simulation | PROVEN: 0x141e50bd0, called with `UniqueSimulation` (+0xb9, off when nothing is said, 0x141c93247) at 0x141c90d62 and 0x141c92461: at most 3 per CLOTH entry (0x141e506c5 `C7 46 48 03 00 00 00`), then in turn (0x141e50d71) | PROVEN: 0x142531780, called with +0xf0 at 0x14231bb01 and 0x14a48ac12: at most +0xc0 = 3 (0x14acbb891), then in turn (0x14253195d) |
| A shared one is not turned with any of them | PROVEN: identity into both matrices, 0x141e50f37 to 0x141e50f93 | PROVEN: identity into both, 0x142531a45 to 0x142531a6e |
| Which piece gives a shared one its wind | PROVEN: the last that is drawn (its place for the wave too); the first gives colliders and place, 0x141d881e9 | PROVEN: the same, 0x1425345d8; the wind function runs for every node, 0x1425345bf |
| Damage tears the pins | PROVEN: with `UniqueSimulation` 1 alone; the damage byte goes to +0xab (0x141d88353 to 0x141d8836b); step 0x141c8545f to 0x141c85481 with 1.01 and 0.001; middle of an edge 0x141c85b0f, at most 0x101 | PROVEN: only with `UniqueSimulation` 1 AND `DamageTearingEnabled` 1 (0x1425346c4, 0x1425346c6); the numbers are the same |
| A cloth that blows by itself does so up to damage 220 | PROVEN: 0x141c911c2 `cmp al,0DCh`; no shipped file has such a cloth | PROVEN: 0x14231c925 `cmp cl,0DCh` |
| A sail stays taken in up to damage 200 | PROVEN: 0x141c91060; no shipped file has one | PROVEN: 0x14231c7b6 `cmp byte [rsi+28h],0C8h` |

- COUNTED, Anno 1800: `UniqueSimulation` 0 in 722 CLOTH entries, 1 in 529 (415 `.cfg`). Anno 117: 0 in 361, 1 in 242; `DamageTearingEnabled` 1 in 14 of 603.
- What our program did otherwise until v0.0.14: Anno 1800's cloth was stepped where it stands in the world when it was opened, so on a pole
  that turns to the wind (12 `.cfg`) or on a part that moves by itself the wind and gravity turned with it; every piece there had a movement of
  its own; none tore; in both games a cloth on a moving part felt the wind of the first moment; its ropes faced the camera as if it had not moved.
- BUILT: `rust/cloth/src/moving.rs` (`stands`, `inside`, `own_wind`), `rust/files/src/cloth` (`shared`, `tears`, `own_until`, each read from
  the exe), `rust/app/src/cloth` (`Cloths::stand` takes the bones of each picture), guns too (`guns.rs`).
- MEASURED, 2026-12-27, 18:07 (`rust/app/src/cloth/in_wind.rs`, `cloth_goes_where_the_wind_goes`; the files whose parts turn to the wind and about 60 others of each game, taken evenly out of all that have a cloth; four headings of the wind). Each cloth is stepped once without and once with wind; told is how much of the way between the two goes with the wind: 1 all of it, below 0 against it. Cloths that lie along the wind only ripple and are left out here.

  | | 0 | 90 | 180 | 270 |
  |---|---|---|---|---|
  | 1800, on a part that stands | 0.89 (2 of 57 against it) | 0.94 (0 of 46) | 0.94 (0 of 57) | 0.82 (2 of 46) |
  | 1800, on a part that moves by itself | 0.79 | 0.91 | 0.66 | 0.84, none against it |
  | 117, on a part that stands | 0.90 (0 of 29) | 0.55 (8 of 39) | 0.93 (0 of 29) | 0.86 (2 of 39) |
  | 117, on a part that moves by itself | 0.98 | 0.79 | 0.98 | 0.49, none against it |

  Before the mend it was 0.69 to 0.79 for all of 1800 together, with 7 to 13 of about 160 against it. What is still against it: 1800 four cloths that move 7 to 12 mm; 117 the small three-cornered flag of `sail_m_02.cfg`, which seven ships have (8.5 cm at 90 degrees: the wind lies just in its plane, so it only hangs), a flag of 1.1 cm, and `institution_03.cfg` cloth 6 (14.7 cm at 270 degrees: OPEN, not looked at yet).
- COUNTED: none of the 12 files of 1800 with a part that turns to the wind has a cloth on that part. So nothing that one sees there changes.
- NOT BUILT, by name: a taken-in sail that falls open above damage 200 (Anno 117). It is not in our model while it is taken in, so there is nothing
  that could fall. Local wind zones of the cloth manager (+0x130, both games): who fills them is UNKNOWN (62.2).

## The wind readers, Anno 1800 (job 62, 2026-12-27, installed exe)

**Who goes with the wind in our program (renderer chat, 2026-12-27, tested on the card with four and five directions: `plants_lean_with_the_wind`, `small_waves_run_with_the_wind`):** the plants of
both games, the shadows of the clouds of Anno 1800, and from the renderer's last hand-in on the small waves of pools and fountains of Anno 117. MISSING: the shadows of the clouds of Anno 117
(`GetCloudShadow`, `functions_clouds.fxh`:137). NOT CHECKED: the offset of Anno 1800's fog (`functions_scattering.fxh`:107; our objects have no fog), Anno 1800's small waves on objects
(`rust/render/src/waves.rs`). Cloth, sails and vanes: the people chat's part, above and below.

Anno 1800 only (`tools\Anno1800.exe`, image base 0x140000000; no 117 address used). Weather object =
`q[0x1462bc7c8]`: `+0x28` strength (float), `+0x2c/+0x30` direction (x/y float; cosine/sine-like),
`+0x1c` gust, `+0x8/+0x10` other weather value; its local-zone list is `+0xb0..+0xc0`.

### 62.1 (a) The five unnamed readers

- **`0x141d17630`** (water height-map / FFT simulation, slot 8 `0x141ec4e80(sim)`): reads **direction**
  `f[q[0x1462bc7c8]+0x2c]` / `+0x30` at `0x141d176b7`/`0x141d176c4` and `0x141d176cb`; if either changed,
  copies the vector into `d[arg1+0x60]` (`+0x60/+0x64`) and sets `b[arg1+0x68] = 1`. Moves: the water
  simulation's wind direction (ambient `<Water>` drives its FFT spectrum; docs/anno1800/engine/
  ANNO1800-OCEAN-EXE-ADDRESS-INDEX.md names `sub_141d17630` with `cbHeightMapInit`).
- **`0x141d8ba60`** (weather effect renderer slot 9, table `0x1451fd058`): reads **strength**
  `f[q[0x1462bc7c8]+0x28]` at `0x141d8baca` (also `f[weather+8]` at `0x141d8bb40`): accumulates phase
  `f[arg1+0x44] += dt/1000 * strength * 0.01` (and keeps fraction), and writes four blend weights
  `f[arg1+0x30/+0x34/+0x38/+0x3c]` = clamp of `f[session segment+0xbac] + f[weather+8]` in 0.25 steps
  (`0x141d8bb40..bb82`).
- **`0x141da94d0`** (weather effect renderer slot 9, table `0x1451fc1e8`): reads **direction**
  `f[q[0x1462bc7c8]+0x2c]` / `+0x30` at `0x141da959e`: `t3 = dirx*dt/1000*0.02`,
  `t4 = diry*dt/1000*0.02`; adds them into four phase pairs at `arg1+0x4080/+0x4084` (weights 1),
  `+0x4088/+0x408c` (×0.55), `+0x4090/+0x4094` (×0.47) and `+0x4098/+0x409c` (×1.7), keeping fractions.
- **`0x141cb3ed0`** (DoSort node transform, called from `0x141d96c80` at `0x141d96d4c` before building
  particle buffers): reads **strength** `f[q[0x1462bc7c8]+0x28]` at `0x141cb47b8/47d4/47da`:
  `min(strength, 2) * 0.0002` multiplies the node's velocity/displacement terms (`t46`, `t43`, `f2`)
  in the transform output (`t47/t48/t49`). Moves: particle/effect node positions by wind strength.
- **`0x141d16a40`** (water wave spectrum / `0x141d16dd0`): reads **direction**
  `f[q[0x1462bc7c8]+0x2c]` / `+0x30` at `0x141d16acc` (and `0x141d16ada`), normalises
  `(v4,v5) = (diry, dirx)/sqrt(dirx²+diry²)` (`0x141d16acc..b29`), and feeds that unit direction into
  the spectrum loop (gravity 981, wave-phase table, `0x141d16b58..c8d`) as the wave direction.

### 62.2 (b) Local wind zones `0x141e74970`

- **Called** only from the gust update `0x141e73e00` at `0x141e73e13` with `arg1` = weather object; it
  first clears the list `q[arg1+0xb8] = q[arg1+0xb0]` (`0x141e74990`).
- **What makes a zone in code (PROVEN):** it walks the session object list
  `q[q[0x1462bc740]+8]+0xa8` (`session = q[CSessionManager+8]`; `0x141e749a9..d1`). Each node `v4` has an
  object `q[v4+0x28]` with:
  - a vector of **0x20-byte entries** `q[node+0x58] .. q[node+0x60]` (count `(end-begin)>>5`), and
  - a parameter array `q[node+0x70]` of **0x1c-byte records** `{offset, period?, amplitude, bias}`
    (used as `sin(t*f[+8] + f[+0]) * f[+0xc] + f[+0x10]`, plus a half-wave
    `0.5*sin(t/f[+4] + f[+0])+0.5` when `f[+4] > 0`, `0x141e74bb5..c19`), and
  - position/bounds fields at `node+0x88..0x9c` copied to the stack (`0x141e74aaf..b55`).
  Only zones whose copied point passes the view frustum test **`0x141fb4e10(&s_138, q[0x1462bc808]+0x680)`**
  (`0x141e74b69`; 6-plane dot tests) are kept; their node pointers are appended to the weather list
  `q[arg1+0xb0..+0xc0]` (`0x141e74c31..c44`). Each kept node gets its 0x20-byte entries overwritten in
  place with the sinusoid results (`f[node+0x58 + i*0x20]`, `+0x10`, `0x141e74bc8..c19`).
- **Shipped tag:** no `WindZone` or `LocalWind` tag/name exists in either game's files or exe
  (`both about WindZone` / `LocalWind`: nothing, no text file, exe no name). What creates such a session
  object in shipped data was not found -> UNKNOWN (no shipped tag found).
- **Does it replace the direction for cloth or plants near it? No in plain code:**
  - the only reader of the weather list `[0x1462bc7c8]+0xb0..+0xb8` is `0x141e34c10` (called from
    `0x141e32790`; check at `0x141e34c53`) which binds a render technique and draws those nodes
    (`0x141e34d40..`), i.e. a weather **render pass**, not cloth/plants;
  - cloth `UpdateWind 0x141d86930` reads the weather wind `+0x28/+0x2c/+0x30` and its own zone vector on
    **CClothManager `q[0x1462bc7f0]+0x130..0x138`** (0x14-byte records, count `/20`, at `0x141d86a7c`),
    not the weather list; its formula (old lead, `ANNO1800-ANIMATION-MAP.md`) is
    `direction * (1 - d/(radius*k)) * strength` inside a cloth-manager zone, else the global wind
    modulated by sin/cos of time;
  - plants/materials receive the wind only through `cbPerFrame` constants (no zone list read);
  - CClothManager's zone accessor is `0x141e50bc0` (vtable slot 14: `q[arg+0x138]=q[arg+0x130]`); who
    fills `+0x130` was not followed here (UNKNOWN).

### 62.3 (c) Whole reader list of `+0x28`, `+0x2c`, `+0x30` on `[0x1462bc7c8]`

`readers 0x28 0x2c 0x30` over the exe returns 166 functions (many are other structures at the same
offsets); intersected with `refs 0x1462bc7c8` (42 uses) the true readers of this object are (read
addresses from `short`):

| Function | Reads | Read address(es) | What it does with it |
|---|---|---|---|
| `0x141c8ce80` | dir `+0x2c`, `+0x30` | `0x141c8d020`, `0x141c8d034` | Light orientation producer, mode 1: `0x141fb03b0` shortest-arc quaternion from (1,0,0) to direction (`0x141c8d03a`); moves a light's orientation **WRONG, 2026-12-27 (job 64): this is mode 2 (weather wind, case 0x141c8cfef / tag 2); mode 1 is the light branch 0x141c8cf0c reading the light singleton [0x1462bc798], and 0x141fb03b0 is the wind quaternion** |
| `0x141cb3ed0` | strength `+0x28` | `0x141cb47b8/47d4/47da` | particle/DoSort node transform (above) |
| `0x141d16a40` | dir `+0x2c`, `+0x30` | `0x141d16acc`, `0x141d16ada` | wave spectrum direction (above) |
| `0x141d17630` | dir `+0x2c`, `+0x30` | `0x141d176b7/c4/cb` | water simulation wind vector (above) |
| `0x141d86930` | strength `+0x28`, dir `+0x2c`, `+0x30` | `0x141d86cfb`, `0x141d86d0b` | cloth `UpdateWind`: wind force on cloth particles (with CClothManager zones) |
| `0x141d8ba60` | strength `+0x28` | `0x141d8baca` | weather effect phase/weights (above) |
| `0x141d985a0` | strength `+0x28` | `0x141d991bd` load, `0x141d991c4` read | particle emission/velocity scaling (`min(strength,2)` factor in particle buffer `+0x78` at `0x141d991dd`) |
| `0x141da94d0` | dir `+0x2c`, `+0x30` | `0x141da959e` | weather effect phases `+0x4080..+0x409c` (above) |
| `0x141e34820` | strength `+0x28`, dir `+0x2c`, `+0x30` | `0x141e3499b/ca/f5/34a20/34a46` | cloud layer / rain & snow renderer pass (callback `0x141c39830`): accumulates `dir*strength*dt` at `+0x6178/+0x617c`, `+0x6188/+0x618c`, `+0x6198/..` (scroll offsets) |
| `0x141e9e3a0` | strength `+0x28`, dir `+0x2c`, `+0x30` | `0x141e9e654` | `CShadowManager::Update`: scrolls cloud shadow parameters at `+0x650..+0x65c` (`dir*strength*dt` × 0.02/0.015/0.005) into `cbShadow+0x170` `cCloudShadows` |

Named already, not repeated as new: plants and materials (`cbPerFrame`), cloth (`0x141d86930`), particles
(`0x141d985a0` at `0x141d991bd`), cloud shadows (`0x141e9e3a0`), strength updater `0x141e73f10`, gust
`0x141e73e00`, `0x141e678a0` (writes cWindDirection). Functions reading the weather object at other
offsets (`+0x8`, `+0x10`, `+0x18`, `+0x20`, `+0xb0..`) are not wind-vector readers and are left out;
no other plain-code reader of `+0x28/+0x2c/+0x30` was found.

### 62.4 Checked by the main chat (2026-12-27, 17:20; `anno_research.exe 1800 code`, the installed exe)

Which field each function reads is as written above. The addresses given above are mostly where the value is
used or stored, not where it is read; a reader that checks bytes at an address needs these (first column of `code`):

| Function | Loads the weather object | Reads |
|---|---|---|
| `0x141d17630` | `0x141d176a5` | `+0x2c` at `0x141d176ac` (`F3 0F 10 40 2C`), `+0x30` at `0x141d176b9` (`F3 0F 10 40 30`); both copied at `0x141d176c6` (`F2 0F 10 40 2C`) into `[rdi+0x60]` (`0x141d176cb`) |
| `0x141d8ba60` | `0x141d8ba83` (into `rbx`) | `+0x28` at `0x141d8bab5` (`F3 0F 59 73 28`, a multiply), `+0x8` at `0x141d8bb05` |
| `0x141da94d0` | `0x141da952b` | `+0x2c` at `0x141da953c`, `+0x30` at `0x141da9541` |
| `0x141cb3ed0` | `0x141cb4726` | `+0x28` at `0x141cb472d`; an earlier load at `0x141cb4443`, what is read after it was not followed |
| `0x141d16a40` | `0x141d16a88` | `+0x30` at `0x141d16aa1`, `+0x2c` at `0x141d16aa7`; `sqrtf` at `0x141d16ada` |
| `0x141c8ce80` | `0x141c8cfef` | `+0x2c` at `0x141c8d016`, `+0x30` at `0x141c8d01b`; the call `0x141c8d03a` to `0x141fb03b0` |

- `0x141c8ce80` is the alignment of an animated transform (`ANNO1800-ANIMATION-MAP.md`, lines 55 and 638;
  `rust/files/src/turning.rs` is built after it), what a wind vane turns by. That older note calls the wind its
  mode 2, the table above mode 1; the switch begins `0x141c8cea5 dec eax`, `cmp eax,5`, and which case holds the
  wind was not followed here. UNKNOWN until read; nobody changes `turning.rs` on the table's word alone.
  **Read in job 64 (2026-12-27): mode 2 is the wind (confirmed); the table above is WRONG about mode 1.**
  Jump table 0x141c8d824: tag1 0x141c8cf0c light, tag2 0x141c8cfef wind, tag3 0x141c8d054 camera,
  tag4/5/6 clock hour+minute/minute/second. See "Animated transform alignment modes, both games (job 64)".
- Not read again: what each function does with the value afterwards (the formulas, the 0.0002 and 0.02, the
  weights 0.55, 0.47 and 1.7), part (b) (the wind zones), and the rows of (c) not named in this table.

## The wind readers, Anno 117 (job 63, 2026-12-27, installed exe)

Anno 117 only (`tools\Anno117.exe`, addresses below `0x1478ed000`; protected items marked UNKNOWN and not
read). Live wind state object = 2016-byte environment renderer at global **`q[0x1472e72e8]`** (ctor
`0x142570cd0`, vtable `0x145598ac8`): `+0x50` strength (0..4), `+0x54/+0x58` direction `(cos,sin)`,
`+0x128/+0x12c` wind vector components `2*cos*S`, `2*sin*S`, `+0x4c` heading, `+0x40/+0x3c` runtime add/gust.
Writers: ctor `0x142570cd0` (`+0x54 = 1, +0x58 = 0` at `0x14257124f`), per-frame `0x142573450` writes
`+0x54/+0x58/+0x50/+0x128/+0x12c` at `0x1425734ac/b1/4ea/4f7/507` (`theta = float[V+0x40c] + [env+0x4c]`
at `0x14257347c..484`); `0x142571520` clears the global.

### 63.1 (a) Every plain-code reader of `+0x50`, `+0x54`, `+0x58`, `+0x128`, `+0x12c` (PROVEN; read addresses from raw `code`)

| Function | Reads (instr addr) | Fields | What it moves or sets with it |
|---|---|---|---|
| `0x142318f60` | `0x14231912d`, `0x142319132` | `+0x54`, `+0x58` | Animation-transform alignment mode 2 ("weather wind"; called from `0x14a471360` at `0x14a471415`): stores `(cos, 0, sin)` and feeds the alignment arc (`0x142278020`/`0x1422781a0`) — the wind-vane/alignment turn **confirmed 2026-12-27 (job 64): switch 0x142318f7d on step+0x58, jump table 0x142319ad8 tag 2 -> 0x142319111 -> env+0x54/+0x58 at 0x14231912d/132** |
| `0x1423573b0` | `0x142357470`, `0x14235747a`, `0x1423574b2`, `0x1423574bc` | `+0x54`, `+0x58` (twice) | Water FFT wave spectrum (pass `0x1423573b0`, callback "Water FFT simulation"): packs live wind direction into the two 28-byte spectrum inputs (coastal `water+0x178`, offshore `water+0x194`) via `0x1423bc030` size 28 (`0x14235748c`, `0x1423574ce`), then `0x142354700` expands ×4 bands into the 8×48-byte `SpectrumParams` and uploads it (`0x142354c03 vt39`) |
| `0x1424c4510` | `0x1424c4a6d` (`+0x58`), `0x1424c4a72` (`+0x54`), `0x1424c4c36` (`+0x50`) | dir, strength | Running-effect particle update (called from `0x1425a2440`): transforms wind dir into camera basis and adds `min(strength,2)*…*0.0002` wind displacement into each 12-byte particle record in `q[arg1+0xc0]` (writes loop `0x1424c4b60..0x1424c4d23`) |
| `0x142533410` | `0x14253379a` (`+0x54`), `0x14253379f` (`+0x58`), `0x1425337a4` (`+0x50`) | dir, strength | Cloth wind force (called from cloth frame update `0x142534440` at `0x1425345bf`; this is the current-build function behind old address `0x1425322c0`): `sqrt(dirx²+diry²)`, gust `1 + 0.4·|sin|^16·|sin 5t|²`, writes 6 force floats `0.05·strength·gust·dir` to `q[arg2+0x38]+0xf0..+0x104` (`0x1425339ca..0x142533a08`) |
| `0x142564bd0` | `0x142565699` (`+0x50`), `0x14256569f` (`+0x54`), `0x1425656a5` (`+0x58`) | dir, strength | `cbPerFrame` writer: `cCurrWindDirection +0x108/+0x10c` (`0x1425656ce/6de`), `cLastWindDirection +0x110/+0x114` (`0x1425656c6`), `cCurrWindStrength +0x118` (`0x1425656d6`), `cLastWindStrength +0x11c` (`0x1425656e6`), `cAccumulatedWind +0x100/+0x104 += dir·strength·dt` (`0x1425656fc/714`) — feeds plant/material shaders (and storm/water gust textures) |
| `0x142571f40` | `0x1425720ed` (`+0x50`), `0x1425722df` (`+0x128`), `0x1425722d7` (`+0x12c`), `0x1425722e7` (`+0x54`), `0x1425722ec` (`+0x58`) | all five | Environment renderer per-frame slot 10: advances cyclic phase `env+0x2a8` by `dt·0.01·strength` (`0x142572111`), integrates wind vector `+0x128/+0x12c` and dir `+0x54/+0x58` into env scroll/phase fields `+0x130/+0x134/+0x138..+0x14c` (`fmodf` mod `env+0x164`, `0x1425722f6..0x142572410`); calls `0x142573320(arg1)` — this is the only plain reader of `+0x128/+0x12c` |
| `0x1425a3c90` | `0x1425a4358` | `+0x50` | Particle batch/emitter update (called from `0x1425a32e0`): entry wind factor `f[entry+0x78] = … · min(strength,2)` (`0x1425a4365/4371`) |
| `0x1426093a0` | `0x142609422` (`+0x54`), `0x142609427` (`+0x58`) | dir | Water-manager table method (`0x1455957b8`): accumulates `dir · frame_ms/1000 · 0.02` wrapped into `arg1+0x4118/+0x411c`, scaled copies ×0.55/×0.47/×1.70 into `+0x4120..+0x4134` (`0x14260947c..0x1426095cc`), copies 4 double pairs (UV scroll) into records `+0x20..+0x38` (`0x1426095f0..0x142609617`) — water/weather surface scroll |

Corrections of older addresses (checked in this exe): `0x142563a80` lies inside shader-constant loader
`0x1425634e0` (no env use); `0x1425322c0` lies inside path helper `0x142532050` (cloth force is
`0x142533410`); `0x1424c33c0` is mid-instruction in a constructor tail; `0x1425a31c9` is inside particle
resource binding `0x1425a2ed0` and reads `[0x1472e72c8]` (RHI), not the env object — particle wind reads
are `0x1424c4510` and `0x1425a3c90`. Protected refs (`0x14a399640`, `0x14a5db820`, `0x14ae0b240`) UNKNOWN;
no plain reader of `+0x128/+0x12c` besides `0x142571f40`; the other 89 refs of `[0x1472e72e8]` (leaf
getters, env substate checks `+0x410/+0x288/+0x2c8`, render passes) touch none of the five fields.

### 63.2 (b) The angle `V+0x40c` (ambient record `+0x374`)

- **The field:** `V = q[q[0x14746f610]+0x3dc8]` (view object); its ambient sample record starts at
  `V+0x98`; record `+0x374` = `V+0x40c` is a float added to the live heading in `0x142573450`:
  `0x142573475 mov rbx,q[[0x14746f610]+0x3dc8]`; `0x14257347c vmovss xmm0,[rbx+40Ch]`;
  `0x142573484 vaddss xmm6,xmm0,[rcx+4Ch]` (`theta = V+0x40c + env+0x4c`). This is the **only** plain
  reader of the real field.
- **Writers/readers outside protected code: NONE for `V+0x40c`.** All field-search hits are other
  structs: write `0x142306f8a` (`0x1423047c0`) is the last float of a quaternion×matrix product at
  `arg1+0x400..0x40f` of a stack camera/grid helper (`&s_708` from `0x14260e190`); write `0x142577e9a`
  (`0x142577df0`, "UpdateWetness") sets `env+0x40c = env+0x550` (env renderer, not V); reads
  `0x1424074e0` (`0x142407230`) and `0x14252ea2f` (`0x14252e330`) are matrix floats of camera records
  (`camera array [0x1472e7218]+0x40`, stride 0x13E0). For record offset `+0x374`: `0x14243b302`
  (`0x14243b070`) / `0x14243bb36` (`0x14243b890`) read `[0x1472e7248]+0x374` (manager id 0x1b, vtable
  `0x145595300`); `0x142565822` (`0x142564bd0`) reads `env+0x374` (0.4f default); `0x1425c0814`
  (`0x1425c02c0`) reads a GI-cubemap matrix float; `0x1425c39c2` is a false hit (vector size check);
  `0x142570f84` (`0x142570cd0`, env ctor) writes `env+0x374 = 0.4f` (`3ECCCCCD`); `0x1425f8e38`
  (`0x1425f8930`, manager id 0x1b ctor) writes `[0x1472e7248]+0x374 = 16f` (`41800000`).
- **Shipped tag:** the ambient reader `0x1422f5d20` (only caller protected `0x14a3ca060` at
  `0x14a3ca0a4`) fills `+0x378` `WindStrength` (`0x1422f6125` call `0x14042e8e0`), `+0x37c`
  `RainParticles` (`0x1422f6151`), `+0x37d` `RainWetness` (`0x1422f617d`), and calls protected
  `0x14a3bb7d0(arg1+0x380, arg2)` for `<Water>` at `0x1422f61b5`; it never touches `+0x374`
  (no `0x374` operand in the function) and does no default fill of the record at entry. No tag fills
  `V+0x40c` (`both about WindAngle`: nowhere; `WindDirection`: only 1800/MinimapScene). **Source of
  `V+0x40c` is UNKNOWN (protected initialiser or runtime code >= `0x1478ed000`).**

### 63.3 (c) Does the wind reach the water? (summary of `ANNO117-OCEAN.md` job 63)

- **`0x14260e040` copies 144 bytes from `V+0x418..V+0x4a7` to `water+0x178..water+0x207`** (32 B at
  `0x14260e064/74/84/94`, 16 B at `0x14260e0a4`). The wind angle/strength `V+0x40c/+0x410` (record
  `+0x374/+0x378`) and the env wind fields (`env+0x4c/+0x50/+0x54/+0x58/+0x128/+0x12c`) are **not**
  inside; only the ambient `<Water>` values (incl. wind speeds `water+0x17c` = `V+0x41c` and
  `water+0x198` = `V+0x438`) are. `0x14260e040`, `0x14260e190`, `0x14260bf80`, `0x1426126c0` copy no
  wind into water.
- **The wave spectrum DOES get the live wind direction in plain code:** `0x1423573b0` (pass "Water FFT
  simulation") packs `env+0x54/+0x58` (reads at `0x142357470/47a` and `0x1423574b2/4bc`, stored
  `0x142357475/47f` and `0x1423574b7/4c1`) with the two water records (`water+0x178`, `water+0x194`)
  into 28-byte spectrum inputs via `0x1423bc030` size 28; `0x142354700` expands 2 inputs × 4 bands into
  the 8×48-byte `FFTWaveSpectrumParams` records, with **WindDirection at record `+0x24/+0x28`**
  (`0x1423548ef/8f4` from input `+0x14`, `0x1423548e8/8f8` from input `+0x18`), WindSpeed at `+0x04`
  from input `+0x04`, and uploads 384 bytes via vt39 at `0x142354c03` into buffer
  `water+0x4710+0x38` (`water+0x4748`, vtable `0x145572d08`, created `0x142353230`). `cWaveTime`
  `water+0x64850` is advanced/reset by `0x14260e190` (`0x14260e631/650`) and copied to `cbWater+0x80`
  by `0x1426126c0` (`0x142612b21/b27`, upload `0x142612b98`). Protected remains: CWaterManager ctor
  `0x14afa9dc0` (writes `0x4748` at `0x14afa9eee`, `0x64850` at `0x14afaa0f3`), `0x14afb32d0`, ambient
  `<Water>` reader `0x14a3bb7d0`, `V+0x40c`/`env+0x4c` writers -> UNKNOWN.

### 63.9 Checked by the main chat (2026-12-27, 17:50, Anno 117's exe)

- The table of 63.1, row by row, against `anno_research.exe 117 global 0x1472e72e8 <offset>` (who reads an offset of the thing whose
  pointer stands at that address): `+0x54` 8 reads in 7 functions, `+0x58` 8 reads in the same 7, `+0x50` 4 reads in 4. Every
  address of the table is among them and the tool finds no read that the table lacks: `0x14231912d/132`, `0x142357470/7a`,
  `0x1423574b2/bc`, `0x1424c4a72/6d`, `0x1424c4c36`, `0x14253379a/9f/a4`, `0x142565699/9f/a5`, `0x1425722e7/ec`, `0x1425a4358`,
  `0x142609422/27`. **confirmed 2026-12-27.**
- The three reads of `0x142571f40` that the tool does not list (`0x1425720ed [rbx+50h]`, `0x1425722df [rbx+128h]`,
  `0x1425722d7 [rbx+12Ch]`) go through the function's own object (`0x142571f49 mov rbx,rcx`), and that object is the weather object:
  its constructor `0x142570cd0` writes the table `0x145598ac8` into it (`0x142570cf5 lea rax,[0x145598ac8]`, `0x142570cfc mov [rcx],rax`)
  and stores it at `0x142571238 mov qword ptr [1472E72E8h],rdi`; `0x142571f40` is entry 10 of that table (`0x145598b18`).
  **confirmed 2026-12-27.**
- A limit, so that nobody reads more into "every reader": the search by the pointer finds no read that one of the weather object's
  own functions makes through its own object, as the three above show. Entry 10 was read; whether another entry of the table
  `0x145598ac8` reads the wind too was NOT looked at here. For what our program does with the wind today (plants and cloth by
  `cbPerFrame`, waves, smoke, the wind vanes) the rows above are all it uses.
- Not read again by the main chat: what each function does with the values (the last column of the table), and 63.2 to 63.4.

## Animated transform alignment modes, both games (job 64, 2026-12-27, installed exes)

### Which clocks of buildings show the time (D12, 2026-12-28; user: "the buildings which have a clock usually show local time")

- **Anno 1800, the rule, confirmed 2026-12-28 in today's exe.** `0x141c8d3bd` (Alignment 4, the hour hand), `0x141c8d546` (5, the
  minute hand) and `0x141c8d650` (6, the second hand) lie in `0x141c8ce80`, which turns a part each picture towards what its step
  `ANIMATION_TRANSFORM` names. All three ask for the time of the PC (`0x1443f3c94`, then `0x1443f4048`, which fills the
  seconds, minutes and hours at rsp+50h, +54h and +58h):
  `h = hour > 12 ? hour - 12 : hour`; `hour hand = (h * 30 + minute * 0.5) * 0.0174532924` radians about z (30: `0x14550dd38`,
  0.5: `0x14550d700`, a degree: `0x14550d4dc`); `minute hand = minute * 6 * 0.0174532924` (6: `0x14550dc2c`). The game's own hour of the
  day has no part in it. Found again by `83 F8 0C 7E 03 83 E8 0C` (the hour without its 12). Not read again: the second hand's end.
- **Ours does the same** (`rust/files/src/turning.rs` `aligned`, with the PC's time from `saved::hands`). Looked at without a window at
  23:08: `lamppost_clock_01`, `clock_02`, `3rd_party_02_kontor`, `workshop_06` all show 11:08; `service_02` and `monument_02_03` have
  hands too, too small in the picture to read.
- **The picture of the report, GUID 101730 `3rd_party_02_admin_front.cfg`, stands at 8 as shipped:** one mesh, one material, no step that
  moves anything. Its hands are painted into `3rd_party_02_kontor_diff`; the wall's other side shows them mirrored, at 4. No
  other .cfg of the game mounts this file. The whole building, `3rd_party_02_kontor.cfg`, has the same painted face and mounts
  `props/decoration/clock_pointers.cfg` on it three times: a mesh for the hour (Alignment 4), one for the minute (5).
- **Counted in the shipped files:** 50 .cfg of Anno 1800 have a step with Alignment 4, 5 or 6 (residences of tier 5, harbour offices,
  `service_02`, `service_07`, clocks for the street). In the 19,444 .cfg of Anno 117 none has one (5, 6 or 7 there): no clock hands.
- Not checked: the running game beside it.


Each game's own exe; addresses below `0x1478ed000` (all plain code). Reads re-read today with raw `code`;
old places marked without deleting them.

**Leads checked (user rule, 2026-12-27):**
- `ANNO1800-ANIMATION-MAP.md` lines 55/638 ("alignment mode 2 gets the weather heading"): **confirmed
  2026-12-27** for 1800 (`0x141c8ce80` jump table 0x141c8d824 tag 2 -> 0x141c8cfef reads weather
  `[0x1462bc7c8]+0x2c/+0x30`).
- `docs/shared/fixes/app-and-tools.md` line 34 ("mode 2 gets the weather heading in both games"):
  **confirmed 2026-12-27** for both exes (1800 as above; 117 `0x142318f60` table 0x142319ad8 tag 2 ->
  0x142319111 reads `[0x1472e72e8]+0x54/+0x58` at `0x14231912d/132`).
- Job 62 table row for `0x141c8ce80` ("Light orientation producer, mode 1 ..."): **WRONG, 2026-12-27** —
  mode 1 is the light branch `0x141c8cf0c` reading light singleton `[0x1462bc798]`; the `0x141fb03b0`
  shortest-arc quaternion at `0x141c8d03a` is mode 2 = weather wind (`0x141c8cfef`). Marked at the row
  and at 62.4.
- Job 63 row for `0x142318f60` ("alignment mode 2, weather wind"): **confirmed 2026-12-27** (tag 2 of
  117 table -> 0x142319111).

### 64.1 (a) Anno 1800: switch and tag

- **Source field:** the step object's byte `+0x44`: `0x141c8ce9d 41 0F B6 40 44 movzx eax,byte ptr
  [r8+44h]`; `0x141c8cea5 FF C8 dec eax`; `0x141c8cea7 83 F8 05 cmp eax,5`;
  `0x141c8ceaa 0F 87 68 09 00 00 ja 0x141c8d818`; table base `0x141c8ceb4 48 8D 15 45 31 37 FE lea
  rdx,[0x140000000]`; `0x141c8cf00 8B 8C 82 24 D8 C8 01 mov ecx,dword ptr [rdx+rax*4+1C8D824h]`;
  `0x141c8cf07 48 03 CA add rcx,rdx`; `0x141c8cf0a FF E1 jmp rcx`.
- **Jump table `0x140000000+0x1C8D824 = 0x141c8d824`** (6 relative dwords): index0/tag1 →
  **`0x141c8cf0c`**; index1/tag2 → **`0x141c8cfef`**; index2/tag3 → **`0x141c8d054`**; index3/tag4 →
  **`0x141c8d3bd`**; index4/tag5 → **`0x141c8d546`**; index5/tag6 → **`0x141c8d650`**.
- **Tag of the `.cfg`:** `<Alignment>` (string `0x1451ea380`), read by the ANIMATION_TRANSFORM step
  reader **`0x14f9141c0`** at `0x14f9142ae 48 8D 15 CB 60 8D F5 lea rdx,[0x1451ea380]
  ; "Alignment"` and stored by call `0x141c24310` at `0x14f9142b5` to `rdi+0x44` (`lea r8,[rdi+44h]`
  at `0x14f9142a7`; same reader also holds `SpringMin`, `SpringMax`, `SpringOffset`). The value goes
  unchanged into the switch: **tag value 2 (weather wind)** reaches `0x141c8cfef`; 0 turns alignment off
  (stays at the step start, no case).

### 64.2 (b) Anno 1800: what each value aligns to (one line each)

- **0** — no alignment (the switch is skipped; the step keeps its own rotation).
- **1** (`0x141c8cf0c`) — **light/sun**: reads the light singleton `[0x1462bc798]` (its direction
  fields `+0x18/+0x20`, `0x141c8cf17..cf65`) and turns about y onto that direction.
- **2** (`0x141c8cfef`) — **weather wind**: reads `[0x1462bc7c8]+0x2c/+0x30` at `0x141c8d020/34` and
  calls `0x141fb03b0` shortest-arc quaternion from `(1,0,0)` at `0x141c8d03a`.
- **3** (`0x141c8d054`) — **camera**: reads the camera orientation at `[0x1462bc808]+0x198` through
  `0x141fafdf0` at `0x141c8d067`.
- **4** (`0x141c8d3bd`) — **clock: hour + minute**: local time via `0x1443f3c94`/`0x1443f3d04`, hour
  `s_e0` (mod 12) ×30° + minutes ×0.5° (`0x141c8d46b`).
- **5** (`0x141c8d546`) — **clock: minute**: local time, `s_e4` ×6° (`0x141c8d5cd`).
- **6** (`0x141c8d650`) — **clock: second**: local time, `s_e8` ×6° (`0x141c8d6d7`).

### 64.3 (c) Anno 117: switch and tag, and the values

- **Source field:** the step object's byte `+0x58`: `0x142318f7d 41 0F B6 40 58 movzx eax,byte ptr
  [r8+58h]`; `0x142318f85 FF C8 dec eax`; `0x142318f87 83 F8 06 cmp eax,6`;
  `0x142318f8a 0F 87 3B 0B 00 00 ja 0x142319acb`; table base `0x142318fe7 48 8D 15 12 70 CE FD lea
  rdx,[0x140000000]`; `0x142318ffe 8B 8C 82 D8 9A 31 02 mov ecx,dword ptr [rdx+rax*4+2319AD8h]`;
  `0x142319005 48 03 CA add rcx,rdx`; `0x142319008 FF E1 jmp rcx`.
- **Jump table `0x140000000+0x2319AD8 = 0x142319ad8`** (7 relative dwords): tag1 → **`0x14231900a`**;
  tag2 → **`0x142319111`**; tag3 → **`0x14231918f`**; tag4 → **`0x1423191e9`**; tag5 →
  **`0x1423196da`**; tag6 → **`0x14231981e`**; tag7 → **`0x14231992f`**.
- **Tag of the `.cfg`:** `<Alignment>` (string `0x14543f9b8`), read by the animation step reader
  **`0x14a477830`** at `0x14a477ab0 48 8D 15 01 4F F9 FF lea rdx,[0x14543f9b8] ; "Alignment"` and
  stored by `0x1404fcdb0(arg2,&s_18,arg1+0x58)` at `0x14a477abb`. **Tag value 2 (wind)** reaches
  `0x142319111`, which reads `[0x1472e72e8]+0x54` at `0x14231912d` and `+0x58` at `0x142319132` and
  calls `0x14a1979e0` at `0x14231915d` (shortest-arc quaternion from `(1,0,0)`).
- **Other values (one line each):**
  - **1** (`0x14231900a`) — **light**: reads the view object `V = q[[0x14746f610]+0x3dc8]` fields
    `V+0x3cc4` (double) / `V+0x3ccc` (dword) at `0x142319024/02c` (the light direction written into the
    view object; named `V+0x3CC4 light` in `ANNO117-ENGINE-MAP.md`, not re-traced to its writer here),
    builds a yaw quaternion.
  - **2** (`0x142319111`) — **weather wind** (`env+0x54/+0x58`, as above).
  - **3** (`0x14231918f`) — **camera**: quaternion of camera record from camera manager
    `[0x1472e7218]` via `0x14252e2e0(...,0)+0x110` and `0x142277880` at `0x142319198/1a9`.
  - **4** (`0x1423191e9`) — **camera, kept upright**: same camera quaternion `0x14252e2e0`/`0x142277880`
    at `0x1423191f2/210`, then yaw-only/upright projection (`atan2f 0x140526cd0`, `asin` `0x14227f610`).
  - **5** (`0x1423196da`) — **clock: hour + minute**: local time via `0x144f4c2b4`/`0x144f4cda8`, hour
    `s_e0` (mod 12) + minutes `s_e4` (`0x1423196f8..739`).
  - **6** (`0x14231981e`) — **clock: minute**: `s_e4` ×6° (`0x142319854`).
  - **7** (`0x14231992f`) — **clock: second**: `s_e8` ×6° (`0x142319965`).

### 64.4 (d) Shipped `.cfg` files per value (`census` of 2026-12-27, all archives, then text scan of all `.cfg`)

Census (both games' installed `maindata`, 1800 24,433 text files / 11,879 tags; 117 34,483 text files /
12,581 tags): `<Alignment>` occurs only in `.cfg`, 1800 631 files / 1,429 times; 117 1,793 files / 9,127
times (matches census header). Per value (files / occurrences; a file with several values counts in each,
so per-value file counts sum above the header total):

| Game | Alignment value | Files | Occurrences |
|---|---|---|---|
| 1800 | 0 (none) | 497 | 1,159 |
| 1800 | **1 (light)** | 1 | 2 |
| 1800 | **2 (wind)** | **46** | **56** |
| 1800 | 3 (camera) | 46 | 46 |
| 1800 | 4 (clock h+m) | 48 | 83 |
| 1800 | 5 (clock minute) | 47 | 81 |
| 1800 | 6 (clock second) | 2 | 2 |
| 117 | 0 (none) | 1,689 | 9,000 |
| 117 | **2 (wind)** | **27** | **42** |
| 117 | 3 (camera) | 77 | 81 |
| 117 | 4 (camera upright) | 4 | 4 |
| 117 | 1, 5, 6, 7 | 0 | 0 |

So what turns with the wind: 46 `.cfg` files in Anno 1800 and 27 in Anno 117 use `<Alignment>2</Alignment>`
(the only value the viewer's `turning.rs` needs for wind); modes 3/4 (camera) and clock values turn to the
camera or the user's clock, 1 to the light, 0 does nothing.

### 64.9 Checked by the main chat (2026-12-27, 17:43, both exes)

- Anno 1800, read again: `0x141c8ce9d 41 0F B6 40 44 movzx eax,byte ptr [r8+44h]`, `0x141c8cea5 dec eax`, `0x141c8cea7 cmp eax,5`,
  `0x141c8ceaa ja 0x141c8d818`, `0x141c8cf00 mov ecx,dword ptr [rdx+rax*4+1C8D824h]`, `0x141c8cf0a jmp rcx`. The six entries of the
  table, read from the exe file itself: `0x141c8cf0c`, `0x141c8cfef`, `0x141c8d054`, `0x141c8d3bd`, `0x141c8d546`, `0x141c8d650`.
  `0x141c8cf0c` (value 1) loads `[0x1462bc798]`, `0x141c8cfef` (value 2) loads the weather object `[0x1462bc7c8]`.
- Anno 117, read again: `0x142318ffe mov ecx,dword ptr [rdx+rax*4+2319AD8h]`, `0x142319008 jmp rcx`; the six entries:
  `0x14231900a`, `0x142319111`, `0x14231918f`, `0x1423191e9`, `0x1423196da`, `0x14231981e`. `0x142319111` (value 2) loads
  `[0x1472e72e8]` and reads `+0x54` at `0x14231912d` and `+0x58` at `0x142319132`.
- So value 2 of `<Alignment>` is the wind in both games, each proven in its own exe; `rust/files/src/turning.rs` has it so and stays.
  Not read again by the main chat: the reader of the tag (`0x14f9141c0`), what the values 3 to 6 align to, and the counts of files.

## A ship's sails under way, Anno 117 (job 105, 2026-12-28, installed exe raw `code`/`bytes`/`run` verified)

confirmed 2026-12-28 by `checks`, read again in today's exe: the furling 0x14231c680 (bit 0x400000 of the draw flags takes the sail in,
damage above 200 lets it out, states 3 and 2 at 0x14231c83d and 0x14231c849, 2000 ms), bit 0x10000 handed on to bit 25 of the cloth's
+0x108 (0x14231c8e2 to 0x14231c905; damage above 220 takes it away again) and asked at 0x142533668 with `AllowLocalWind`; the reader of
`ShortenSailsWhenIdleTime` into +0x38 (0x1428b5ea1 to 0x1428b5ebf). NOT read again: the formulas of (c) and (d), and the shipped counts.
UNKNOWN stays, and decides what we may draw: who sets the two conditions of the shipped files while a ship moves, and who reads
`ShortenSailsWhenIdleTime`.

**(a) What sets and clears "under way" for a 117 ship's cloth and (b) the at-rest time/tag, from subagent 105A with key bytes re-read raw at 21:09-21:12 (installed `Anno117.exe`, only `anno_research 117`).**

### Built (job S14, 2026-12-28): the sails go in and out when a ship of Anno 117 stops or sets off

- confirmed 2026-12-28 by `shows`, read again in today's exe: the formulas of (d), 0x14231b28b to 0x14231b373, as written there; the switch
  0x14231c7ad to 0x14231c86e, which begins at once when the wanted state is another one, and when it turns round on its way
  goes on from the mirrored time. The matrix 0x14231bc20 was calculated by the game's own function (`run`, d = (0.6, 0.8, 0), k = 0.5): 0.68, 0.24,
  0.82 and 0.5, the same as ours.
- Who raises the conditions: the sequences in the shipped files, by the `Condition` of their `TrackElement`; nothing else is needed for what we
  show. COUNTED over all 68 files with the step: in 100691457 (Neutral, Idle 1) 47 files have a sail in; in 100694785 (Walk 1) only the two hulls
  of the Egyptian and Greek blockade. 31 sail files have no Walk 1: then nothing raises their bit 0x80, and the sail is out.
- *We:* `Turns::From` (`files/src/sequence.rs`) says which sequence played before; `parts.rs` works out the draw flags of each sail for both, and
  where bit 0x400000 differs the sail moves; `furling_117.rs` reads the numbers, `furling.rs` has the movement, the same for both games.
  One sees it when another sequence is picked for a ship: its sails shrink to their yards in 2 s, or open in 2 s.
- Found again after an update: by the constants 12.566371 and 2000 beside each other (`C5 FA 5E 0D` ... `83 FA 03`), or `8B 56 38 C1 EA 16 80 E2 01`.
- LEFT OUT: the fading below f = 0.05 (+0x100); that a ship damaged above 200 of 255 lets its sails out; the turn round halfway: with us each
  choice begins with a sail that is all out or all in. NOT FOUND, 2026-12-28: who uses
  `ShortenSailsWhenIdleTime` (2500 ms), so there is no wait before. Read again in today's exe by `shows`: the one reader of the tag, 0x1428b5d50, gets
  +0x708 of the unit's settings (0x1428ba58e) and keeps the time at +0x38 of that, so at +0x740; three functions copy it (0x1428b9a00, 0x142988070,
  0x14bbebe70). That nobody else reads it is job 114's search, not repeated. Waits for it:
  `rust/app/src/moving.rs`; one would see the sails of a ship that has stopped go in only after the game's own time.

### (a) "Under way" in Anno 117: draw-flag bits 16 and 22, their gates and the source of the flags

**Result:** in Anno 117 the sail's condition is carried by two bits of the 72-byte draw record's draw-flags dword `i[record+0x38]` (record built by `0x15006e7c0`; flags field filled by `0x14375b1c0` at `0x15006e8db`, which only copies render-property flags: low 4 bits, `0x40`, `0x20000`, `0x8000`, `0x80`, `0x1000000`, `0x8000000`, `0x80000`, `0x80000000`; it never sets `0x10000` or `0x400000`). The 1800 chain "unit starts moving -> mesh +0x2a bit 0; stop clears; tick sets bit 1 after `Walking > ShortenSailsAfter`" was **not found in 117** (117 has no `ShortenSailsAfter` tag; its `Walking` tag is only `ThirdPersonCharacter.SequenceConfig`/`AnimalLifeWalk`).

1. **Draw-flag bit 16 (`0x10000`, own wind) -> simulation bit 25.** What the code does: when the cloth receives its per-frame draw record, `0x14231c8c1 8B 56 38 mov edx,[rsi+38h]` reads the flags, `0x14231c8cd C1 E2 09 shl edx,9` shifts bit 16 to bit 25, `0x14231c8ee..8f8` ANDs with `0x2000000`, and `0x14231c905 89 93 08 01 00 00 mov [rbx+108h],edx` stores it in simulation flags `+0x108` bit 25. Consumer `0x142533410` at `0x14253365d/663/666` (`mov eax,[rsi+108h]; shr eax,19h; test al,1`) together with `AllowLocalWind` `cmp byte [r14+0F1h],0` at `0x14253366e` chooses the own-wind branch in (c) 2. *Viewer:* not used (`rust/cloth/src/moving.rs` has its own own-wind switch; the engine bit is not transferred from a moving ship). *Finds again:* bytes `8B 56 38 C1 E2 09` then `89 93 08 01 00 00`.
2. **Draw-flag bit 22 (`0x400000`, sail taken in) -> furl state machine.** What the code does: `0x14231c7ad 8B 56 38 mov edx,[rsi+38h]`; `0x14231c7b0 C1 EA 16 shr edx,16h`; `0x14231c7b3 80 E2 01 and dl,1`; `0x14231c7b6 80 7E 28 C8 cmp byte [rsi+28h],0C8h`; `0x14231c7bc 32 D2 xor dl,dl` (damage byte > 200 forces wanted = 0); then `0x14231c7d1..7e9` compares wanted with the state `i[cloth+0xf4]` (`currently in = state 1 or 3`); `0x14231c7c4 83 BB F4 00 00 00 01 cmp dword [rbx+0F4h],1; je 0x14231cbd5` skips/draws off when wanted and already state 1. On a difference it writes state 3 (taking in) at `0x14231c83d` or state 2 (letting out) at `0x14231c849` and preserves progress over fixed 2000 ms (`0x14231c825..86e`). *Meaning:* while draw-flag bit 22 is set (and damage <= 200) the sail folds in over 2 s; clearing it lets it out over 2 s. *Viewer:* not used (the 2 s fold is not built; see (d)). *Finds again:* bytes `8B 56 38 C1 EA 16 80 E2 01`; `C7 83 F4 00 00 00 03 00 00 00` / `...02...` at `0x14231c83d`/`0x14231c849`.
3. **Where draw-flag bits 16 and 22 come from — `RENDERFLAG_TRANSFORM` (117).** Config class slot 7 of class table `0x145590c08`, reader `0x1424c9dc0` (133 B, raw `short` verified): reads `Conditions` string `0x14556a700` into `i[config+0x18]` via `0x14042dec0` default 0 (`0x1424c9ded..9dfd`) and `Flags` string `0x14543f880` into `i[config+0x20]` (`0x1424c9e16..9e37`). Slots 9/10 `0x1424c9e50`/`0x1424c9ec0` hand these words to the transform state machine for ids 220/221/271 (`q[arg2+0x10] = arg1+0x18` or `arg1+0x20`, `i[arg2+0xc]=4`). *Shipped (raw read of extracted cfg + `about RENDERFLAG_TRANSFORM` 2026-12-28):* 68 `.cfg` files, 111 entries, path `Config > Clothes > Config > Transformer > Config`; e.g. `voada_ship_01.cfg` lines 894-897 and 967-970: `<Conditions>4194304</Conditions><Flags>65536</Flags>` = condition mask `0x400000` (bit 22), flags `0x10000` (bit 16, own wind). *What it does:* a cloth transformer whose conditions, when true, OR `Flags` into the state's draw flags `+0x38` (old note line 194). **UNKNOWN:** the runtime apply itself lies in protected/obfuscated code (`0x14aa5d2f0` is today a 8974-byte function starting `0x14aa5bcc2`, `short`: NOT UNDERSTOOD); the old apply address `0x1424c8b70` today lies inside function `0x1424c8920` (matrix/parts), so that old address is stale; and no plain writer of draw-flag bit 16/22 for a moving vs resting ship was found. *Viewer:* `rust/files/src/cloth/sails_117.rs` reads the tag statically per sequence; not used (job 105 waits S13 sails). — **Updated 2026-12-29 (job 118): WRONG that the apply is unknown/protected: the runtime apply is readable `0x1424c9cc0` (slot 29 of vtable `0x145590c90`) at `0x1424c9ce5` ORs config `<Flags>` into record `+0x38` when `(Conditions==0 || (record+0x3c & Conditions)!=0)`; it is the only writer of bits 16/22 (record builder `0x14375b1c0` never sets them); conditions mostly come from sequence Type-2 Condition elements (Common03 0x80) via `0x1424779f0`/`0x142477a44`; see Job 118 below.**
4. **Simulation active gates (117, proven).** `S = q[cloth+0x38]` created/destroyed on cloth node messages 92/93 (`0x5C`/`0x5D`) by `0x14231bab0`, call `0x142531780`; shared sims ref-counted in low word `S+0xa8` at `0x142531a2a`; `S+0xa8` bit 21 (`0x200000`) set at end of sim setup `0x14a45afa0`: `0x14a45b164 80 8B AA 00 00 00 20 or byte [rbx+0AAh],20h`; both cloth update `0x142534440` (`0x142534528`) and `0x14231c680` (`0x14231c746..751`) skip when clear. Bits of `S+0xaa`: `0x80` (dword bit 23, hidden/skip) set `0x142534536 80 8F AA 00 00 00 80`, cleared `0x142533fec and byte [rdx+0AAh],7Fh`; `0x40` set `0x142534707 80 8F AA 00 00 00 40`; `0x10` set `0x1425346e3`. `0x14231c680` also requires LOD container `L=q[S+0xa0]` non-null and fold vector `L+0xa0..a8` (3 floats) non-zero (`0x14231c757..7a7`); `0x14231acd0` uses it in `0x14231bc20` (shortest-arc from +X to the fold vector). Without two `C4b` `0x40`-mark vertices this vector is zero and no sail folds. *Viewer:* not used. *Finds again:* `80 8B AA 00 00 00 20` at `0x14a45b164`, `80 8F AA 00 00 00 80` at `0x142534536`.

### (b) At rest: the 117 tag `ShortenSailsWhenIdleTime` and the fixed fold time

- **Tag `ShortenSailsWhenIdleTime`** lives under `UnitFeature > Sequences`: shipped `assets.xml` line **222906**, asset **28044 "Feature Unit"** (`UnitFeature`): `ShortenSailsWhenIdleTime 2500` (ms); name declared `properties-meta.xml` line 66081; no default value in `properties.xml` (only the `UnitFeature` container defaults). Reader **`0x1428b5d50`** (UnitFeature/Sequences reader; called from `0x1428b8360` at `0x1428b8c84` and `0x1428b9e80` at `0x1428ba58e`): loads string `0x145666e58` `"ShortenSailsWhenIdleTime"`, length 24 (`0x1428b5ea8..5eac`), then `0x14042ead0(arg2, &s_88, record+0x38)` at `0x1428b5ebf`. *What it does:* parses the idle time in ms after which a unit's sails are shortened into the UnitFeature block at `+0x38` (i32 ms; asset 28044 holds 2500 ms). *Viewer:* not used (no Rust/doc mention before this job). *Finds again:* string `0x145666e58`, call `0x14042ead0` at `0x1428b5ebf`, store to `+0x38`.
- **Consumer of `UnitFeature+0x38` is NOT FOUND (UNKNOWN)** in the installed exe: the exact idle-timer/movement comparison that checks `+0x38` and sets/clears draw-flag bit 22 **or** bit 16 was not found. — **WRONG offset, 2026-12-28 (job 114): the UnitFeature field is `+0x740` (the `UnitFeature > Sequences` sub-record starts at `UnitFeature+0x708`; `+0x38` is the field offset inside that sub-record); the readable-exe scan confirms still no consumer (see Job 114 below).** The sail folding it feeds is the proven 2000 ms state machine (a)2/(d), so the shipped 2500 ms of asset 28044 would precede a 2 s fold-in/out — state this as UNKNOWN where wired.
- **Fold duration is a fixed engine constant 2000 ms**, not a tag: `0x1463245f4` = `0x44FA0000` (2000.0f, bytes `00 00 FA 44`), read at `0x14231b28b` (state 3/2 ramps) and in the reversal arithmetic `0x14231c825..86e` (2000 via `0x7D0`/`0x3D0900` integer form).
- **UNKNOWN (a)/(b):** runtime apply of `RENDERFLAG_TRANSFORM`; exact `Flags`/`Conditions` of all 111 entries beyond the two voada lines re-read; the unit/ship state that checks `UnitFeature+0x38` and sets/clears draw-flag bits 16/22; default of `ShortenSailsWhenIdleTime` when absent. (Job 114 correction 2026-12-28: the field is `UnitFeature+0x740`; default when absent is proven 0 from ctor `0x14bbe8482` and defaults builder `0x1428b8360`; still no consumer in readable code.)

### (c) The wind one cloth gets - `0x142533410` (1618 B), every term

**Call chain and outputs.** `0x142534440` (cloth frame update, called from `0x14acd6120` at `0x14acd6259`) calls `0x142533410(arg1=frameCtx, arg2=clothInstance)` at `0x1425345bf` (`E8 4C EE FF FF`). Guard: `arg2 != 0`, `S = q[arg2+0x38]` (force output buffer) != 0, `C = q[arg2+0x10]` (cloth config) != 0 (`0x142533413`, `0x142533432`, `0x1425334b3`). Inputs: `dt = float(u32(i[arg1+0x220])) * 0.001` s (frame ms->s; 0.001 at `0x1463237a4`), `t = float(u32(i[q[q[0x14746f610]+0x3dc8]+0x2c])) * 0.001` s (game/environment clock ms->s; ambient record `+0x2c`), cloth position `x = f[arg2+0xd0]`, `z = f[arg2+0xd8]` (its y at +0xd4), cloth orientation 3x3 at `arg2+0x40/+44/+48`, `+0x50/+54/+58`, `+0x60/+64/+68`; outputs written to `S+0xf0..+0xf8` = wind vector (x,y,z) and `S+0xfc..+0x104` = second force (zones or gravity) (x,y,z), each multiplied by the long-frame fade `fade` (see below). *What it does:* computes the two force vectors each cloth simulation receives that frame. *Viewer:* `rust/cloth/src/moving.rs` (its doc comment names `0x142533410` for 117); job 105 waits S13 sails; the formulas below are the ones to implement. *Finds it again:* call `0x1425345bf`, `0x142533413/432/4b3`, `0x142533657` (bit 25 test), `0x14253378f` (session wind reads `q[0x1472e72e8]`), `0x14253399d` (fade), constants above.

**Branch order (first match wins): zones -> own/local wind -> session wind.**

1. **Local wind zones** (`q[q[0x1472e71e8]+0x1a8..0x1b0]`, records 0x14 bytes: centre x,y,z `+0..+8`, radius `r=+0xc`, strength `z_s=+0x10`; count = (end-begin)/20 at `0x142533530`): for each zone, `d = |clothPos - centre|`; if `d > 0 && d < 2r` (`0x1425335ad/5b1`):
   `w = min((1 - d/(2r)) * z_s, 0.05)` (`0x1425335b3 vdivss; 0x1425335b7 vsubss; 0x1425335bb vmulss [rbx+10h]; 0x1425335c0 vminss [0x14632388c]` = 0.05 - note in 117 the zone weight is capped **at** 0.05; do not use the 1800 `max(0.05,...)` form here),
   add `((clothPos - centre)/d) * w` to a 3-vector. If that sum is non-zero (`0x142533635..657`) and `dt > 0` (`0x142533971 vcomiss xmm15,xmm8`), second force = `sum/dt`; else 0; wind vector = 0, gravity not added; this branch is **not** multiplied by `WindStrength` (jumps to `0x14253375b` which scales only the wind vector registers by `C+0xe4`, and those are zero in this branch). *What it does:* local wind zones replace the wind. *Viewer:* not implemented; *finds it again:* `0x1425335a3..5ec`, `0x142533971..98b`.
2. **Own/local wind** (`0x14253365d..74c`): condition `((i[arg2+0x108] >> 25) & 1) != 0` (`0x14253365d mov eax,[rsi+108h]; 0x142533663 C1 E8 19 shr eax,19h; 0x142533666 test al,1; 0x142533668 je`) **and** `b[C+0xf1] != 0` (`0x14253366e cmp byte [r14+0F1h],0` = `AllowLocalWind`, reader `0x14231d090` stores tag at `+0xf1` via `0x14231d164`):
   - `t` = game clock seconds as above.
   - `g = 1 + 0.2 * pow(sinf(0.8 t), 16) * pow(sinf(5 t), 2)` (`0x14253369a` 0.8 `0x146323be0`; `0x1451dd3c0`=sinf; `0x1451db860`=powf with exponent 16 `0x14632435c`; 5 `0x146324270`; exponent 2 `0x146324018`; 0.2 `0x1463239a4`; 1 `0x146323cb0`).
   - direction vector `D = (C+0xd0, C+0xd4, C+0xd8)` = `(cos(LocalWindDirection), 0, sin(LocalWindDirection))`, built by reader post-step `0x14231d4a8..d1` from `LocalWindDirection` at `C+0xe0` (`0x14231d1b6`; `cosf`/`sinf` at `0x14231d4b3/4cc`; `0xd4=0` at `0x14231d4c1`).
   - `v = D * (0.2 * g)` (raw `0x1425336d6..703`).
   - rotate with the cloth: with `M` the 3x3 at `arg2+0x40..0x68`, `F_j = C+0xe4 * (vx*M[+0x40+4j] + vy*M[+0x50+4j] + vz*M[+0x60+4j])` for j=0,1,2 (raw `0x142533707..73b`: `xmm7`=j0, `xmm9`=j1, `xmm4`=j2; multiplied by `C+0xe4` at `0x14253377e/782/786`), i.e. `F = C+0xe4 * M^T · v` with rows stored at `+0x40`, `+0x50`, `+0x60`.
   - second vector = 0 (`0x14253374c/751`: xmm5=xmm6=xmm10=0). Range: `g in [1,1.2]`, true wind force along the cloth-local direction, ignores session wind; **no ship speed or heading term** (orientation via M only).
   *What it does:* blows a sail along its own `LocalWindDirection` in its own frame when the simulation bit 25 and `AllowLocalWind` allow; *viewer:* own-wind branch in `rust/cloth/src/moving.rs::own_wind`; *finds it again:* `0x14253365d/663/66e`, constants addresses above, direction build `0x14231d4a8..d1`.
3. **Session/global wind** (`0x14253378f..967`): `W=q[0x1472e72e8]`; `S=f[W+0x50]` (strength), raw direction `(f[W+0x54], f[W+0x58])`; `L=sqrt(dx²+dz²)` (`0x1451e58c8` at `0x1425337c3`); `(nx,nz) = (f[W+0x54]/L, f[W+0x58]/L)` if `L>0` else `(0,0)` (`0x1425337d1..e6`).
   - `t` = game clock seconds; `w1 = sinf(x/3 + 0.2 t)` (`0x14253382e vdivss 3`; `0x142533836..83a`); `w2 = cosf(z/11 + 0.2 t)` (`0x142533882 vdivss 11`; `0x14253388e`); `w3 = sinf(nx*x + nz*z + 0.8 t)` (`0x1425338fb`); note the x phase uses `x = f[arg2+0xd0]`, the z phase uses `z = i[arg2+0xd8]` as float (same field read as dword `i` at `0x1425337fa` - treat as float bits; raw 0x14253383a `t17=i[arg2+0xd8]` then `t17/11`).
   - `G = 1 + 0.4 * pow(abs(w3), 16) * pow(abs(sinf(5 t)), 2)` (`0x142533900/926 vandps abs mask 0x146327710`, powf exponents 16/2, 0.4 `0x146323a80`, 1.0 `0x146323cb0`).
   - `F_wind = C+0xe4 * G * 0.05 * S * (|w1|*nx, 0, |w2|*nz)` (`0x142533847..8aa`: 0.05 `0x14632388c`, abs masks; final xmm7 = t21*|sin(x/3+0.2t)|*nx*S*0.05, xmm9 = 0, xmm4 = t21*|cos(z/11+0.2t)|*nz*S*0.05; then multiplied by `C+0xe4` at `0x14253377e..786`). Note x uses `|sin(x/3+0.2t)|` and z uses `|cos(z/11+0.2t)|` (same axes as 1800). **No ship speed, no ship heading, no `WindDirection` deflection into the force** - only the cloth's world position `(x,z)`, the time `t`, and the session wind `W+0x50/+0x54/+0x58`.
   - second vector = `(0, -Gravity, 0)` (`0x14253393b vsubss xmm5,xmm8,[r14+0E8h]` with xmm8=0; `Gravity` at `C+0xe8`, reader `0x14231d090` `0x14231d202` defaults 0.1).
   *What it does:* session wind force + gravity; *viewer:* `rust/cloth/src/moving.rs::forces` global branch; *finds it again:* `0x14253378f..967`, constants above.
4. **Long-frame fade (all branches, `0x14253399d..a08`):** `u = clamp((dt - 0.1) / (-0.0666666627), 0, 1)` (`0.1` `0x1463238f4`; `-0.0666666627` at `0x1463247c4`; `vmaxss xmm8=0` `0x1425339ad`; `vminss xmm14=1` `0x1425339b1`); `fade = (1-u)*0.2 + u` (`0.2` `0x1463239a4`, `0x1425339b6..9c2`); outputs `S+0xf0..+0x104 = fade * each` (`0x1425339c6..a08`). Range: 1 for `dt <= 1/30 s`, 0.2 for `dt >= 0.1 s`, linear between; never zero. *What it does:* damps forces after a long frame; *viewer:* same fade in `moving.rs`; *finds it again:* `0x14253399d..a08`.

### (d) Furl movement - states `+0xf4`, factor `+0xfc`, visibility `+0x100`, start `+0xf8`

**State switch `0x14231c680` (1390 B; called from `0x14231ab10` and `0x14231cbf0`):** only when the draw record `arg2` is not culled (`(i[arg2+0x38] & 0x80020)==0` at `0x14231c6a4`; `(i[arg1+0x18]&0x2000000)==0` at `0x14231c6b1`), the simulation exists (`q[arg1+0x38]`, bit 21 of `i[sim+0xa8]` set at `0x14231c746/74c`), and the LOD fold vector `q[sim+0xa0]` at `+0xa0/+0xa4/+0xa8` is non-zero (`0x14231c757..7a7`).
- `fold_target = ((i[record+0x38] >> 22) & 1)` (`0x14231c7ad shr 22h; and dl,1`; bit `0x400000` = RENDERFLAG_TRANSFORM's "taken in" bit, old doc line 195); if damage byte `b[record+0x28] > 200` (`0x14231c7b6 cmp 0C8h; jbe`) then `fold_target = 0` (`0x14231c7bc xor dl,dl`). If `fold_target && state == 1` (already fully in) the cloth is skipped/not drawn (`0x14231c7c4..7cb je 0x14231cbd5`).
- `currently_in = (state == 1 || state == 3)` (`0x14231c7d1..7e5`); if `fold_target == currently_in` no state change (`0x14231c7e9 je 0x14231c874`).
- Otherwise, with draw object `q[arg1+8] !=0`, `now` = renderer clock `i[q[0x14746f0c8]+0x320]` if `(i[draw+0x44]&0x1000)!=0`, else game clock `i[q[q[0x14746f610]+0x3dc8]+0x2c]` (`0x14231c7fc..825`); set **state = 3** if `fold_target` else **state = 2** (`0x14231c83d/849`), and set start time:
  `old_elapsed = now - start`; `new_start = now - (2000 - min(old_elapsed, 2000))` (`0x14231c853..86e`: `eax=min(r8d,2000); eax*=2000; edx=0x3D0900 - eax; edx = (edx * 0x10624DD3)>>32 >>7 = (4,000,000 - eax)/2000 = 2000 - min(old_elapsed,2000); ecx = now - edx; mov [rbx+0F8h],ecx`). Thus `elapsed_new = 2000 - min(elapsed_old,2000)` (progress is mirrored on reversal, so the sail folds/unfolds smoothly from the same shape).
  *What it does:* picks taking-in/letting-out and its start time from the draw flag/damage; *viewer:* S13 sails show the two seconds; *finds it again:* `0x14231c7ad/7b6/7d1/7e9/825/83d/849/86e`.

**Step per frame `0x14231acd0` at `0x14231b1ca..373` (2682 B; cloth list loop):** reads `state = i[arg1+0xf4]` (`0x14231b065`), writes `f[arg1+0xfc]` = fold factor `f`, `f[arg1+0x100]` = alpha/visibility factor, start `i[arg1+0xf8]`. `now`/`elapsed` = `now - i[arg1+0xf8]` with the same clock choice: if `(i[draw+0x44]&0x1000)!=0` then `i[q[0x14746f0c8]+0x320]` else `i[q[q[0x14746f610]+0x3dc8]+0x2c]` (`0x14231b242..26b`).
- **State 0 (out/down):** `f[+0x100] = 1.0` (alpha), `f[+0xfc] = 1.0` (`0x14231b1cc..1e5`; constants `3F800000`).
- **State 1 (taken in):** `f[+0x100] = 0`, `f[+0xfc] = 0.005` (`0x14231b208/212`; `3BA3D70A` = 0.00499999989).
- **State 3 (taking in):** `u = max(0, 1 - elapsed/2000) * 4*pi` (`0x14231b2a4 vmulss [12.566371]` `0x14632432c`; `2000` `0x1463245f4`; `max` with 0 `0x14231b2a0`); `s = ((sinf(u) + u)/(4*pi)) * 0.995 + 0.005` (`0x14231b2b3 sinf; 0x14231b2c0 vaddss; 0x14231b2c4 vdivss 12.566371; 0x14231b2cc vmulss 0.995; 0x14231b2d4 vaddss 0.005`); `f_new = 0.3 * s + 0.7 * f_prev` (`0x14231b2d8..2ec`; `0.3` `0x1463239f8`, `0.7` `0x146323b98`); store `f[+0xfc] = f_new`; if `f_new <= 0.0050001191` (`0x14231b2f0/2f8 vcomiss 0.0050001191` `0x1463237e0`; `jb`) → **state = 1** (`0x14231b302`).
- **State 2 (letting out):** `v = min(elapsed/2000, 1)` (`0x14231b316 vminss`; `2000`); `s = v*v * 0.995 + 0.005` (`0x14231b31b..32b`); `f_new = 0.3*s + 0.7*f_prev` (`0x14231b32f..33f`); store `f`; if `f_new == 1.0` (`0x14231b343 vucomiss xmm1,xmm8` with xmm8=1.0; `jne`) → **state = 0** (`0x14231b350`).
- **Alpha/visibility for states 2/3:** `alpha = clamp((f_new - 0.005)/0.045, 0, 1)` (`0x14231b35a vsubss xmm1,xmm4(0.00499999989); 0x14231b35e vdivss [0.0450000018] 0x146323884; 0x14231b36a vmaxss 0; 0x14231b36e vminss 1; 0x14231b373 mov [rbx+0x100]`), range `[0,1]` (0 at f=0.005, 1 at f≥0.05).
- **Fold matrix apply (`0x14231b37b..41e`, `0x14231bc20` 2146 B):** if `f < 1` and simulation `q[arg1+0x38]` and LOD `q[sim+0xa0]` and fold vector `d = (f[+0xa0],f[+0xa4],f[+0xa8])` non-zero: `k = sqrtf(f)` (`0x14231b37b..40c`: `vsqrtss` for f>=0 else `sqrtf`), call `0x14231bc20(arg1, outMatrix, &d, k)` (`0x14231b41e`) and multiply the cloth node's 4x4 matrix at `arg1+0x40..0x7c` by outMatrix (`0x14231b484..6f1`). `0x14231bc20` builds the shortest-arc rotation `R` from `+X` to normalized `d` (helper `0x14a1979e0`, quaternion normalised; `0x14231bc20` matrix entries from quaternion at `0x14231be5d..bef2`) and returns `M = R · diag(1, k, k) · R^T` with identity base `0x146bdad70` (`run` check: d=(0.6,0.8,0), k=0.5 -> `{{0.68,0.24,0},{0.24,0.82,0},{0,0,0.5}}`; diagonal entries consistent with shortest-arc from +X to d). In words: **the sail keeps its length along the fold line `d`, its two directions across it shrink by `sqrt(f)`**; matrix stored with row stride 0x10 at `arg1+0x40`. *What it does:* eases the sail factor and scales the sail along its yard/fold line; *viewer:* `rust/files/src/cloth/sails_117.rs` uses the old `0x14231aaf0`; `rust/cloth/src/moving.rs` / app show; *finds it again:* `0x14231b2a4..373`, `0x14231b3f8..41e`, `0x14231bc20` (shortest-arc call `0x14a1979e0`), constants addresses above.
- **Old-address note (WRONG, 2026-12-28 job 105):** in today's installed exe the old step address `0x142319ba0` lies in a 15-byte thunk `0x142319b80 -> 0x14a472320` (protected/other) and is **not** the furl step; the old scale thunk `0x14231aaf0` is now `0x14231aa70 -> 0x14a48ca20` (cloth sim release/reset, not the furl scale). The installed-exe furl code is `0x14231acd0` (states/factor/matrix product) + `0x14231bc20` (fold matrix) + `0x14231c680` (state switch/timestamp), and the alpha field is `+0x100` (not `+0xd4`). Times are 2000 ms for both taking in and letting out (constant `0x1463245f4` = 2000.0f; the title `taking in 3000` of the 1800 old note does not apply to 117: raw here divides both by 2000).
- **UNKNOWN (d):** what `0x14a1979e0` does for parallel/antiparallel `d` edge cases beyond shortest-arc; exact consumer of `alpha` `+0x100` in the shader/visibility code beyond old line 195 "state 1 in and not drawn"; no game frame checked.

### Job 114 (Anno 117, 2026-12-28, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`properties.xml`/`properties-meta.xml`): who uses `ShortenSailsWhenIdleTime` — PROVEN (no consumer found)

confirmed 2026-12-28 by `checks`, read again in today's exe: the tag goes to +0x38 (0x1428b5eb1, 0x1428b5ebf), the three copies of
+0x740 (0x1428b9c5f, 0x142988c1e, 0x14bbec0c9) **[WRONG count, 2026-12-29 job 118: 0x142988c1e belongs to ItemInfotipTextFeature (class 0x145674c50), not UnitFeature; only two UnitFeature copies read +0x740: 0x1428b9c5f and 0x14bbec0c9; see Job 118]**, the sails' bit 22 and the damage over 200 (0x14231c7ad to 0x14231c7bc), the states 3 and
2 (0x14231c83d, 0x14231c849), the 2000 of 0x14231c86e, and that the speed sets the ship's wave alone (0x1437fcaaf). Of the 102 reads
at +0x740 that the search finds in the whole exe, I looked at each one from 0x142c00000 on: the two in the units' code (0x1437e3605,
0x1437e678f) are the end of a list that begins at +0x738 of another object, most others are places on the stack. One stands in
protected code (0x1559f707f) and says nothing. NOT looked at: the reads below 0x142c00000, and a read through a pointer to the part
at +0x708. So "nobody compares it with a time" is INFERRED, not proven.

**Short answer.** `ShortenSailsWhenIdleTime` is parsed into the `UnitFeature > Sequences` sub-record that starts at **`UnitFeature+0x708`**, field **`+0x38` = `UnitFeature+0x740`** (signed 64-bit ms; shipped asset 28044 gives 2500; default 0). No instruction in the readable exe reads that field as a number and no function compares it with a time: the only reads of `+0x740` are three whole-object copies. The other fields of the same sub-record are consumed (`+0x728/+0x730/+0x738` corpse-fade times; `+0x748/+0x74c` `ShipWaveConfig` speed condition), which proves the layout but not a consumer for `ShortenSailsWhenIdleTime`. **Viewer:** `rust/app/src/moving.rs` cannot yet use the game's idle time from this tag; do not hard-code 2500 ms or tie it to the fixed 2000 ms fold as an engine rule until a consumer is proven.

**(a) Object, field, every instruction that reads it.** The UnitFeature value (asset 28044 "Feature Unit") is a 0x8A0-byte (2208 B) property value: factory `0x1429c8720` case at `0x1429d083d` (`B9 A0 08 00 00 mov ecx,8A0h`, `0x1429d0842 call 0x144f1cbf0` allocate, `0x1429d0851 call 0x1428b9670`, ctor `0x14bbe8340`); constructor `0x14bbe8340` (609 B) sets class table `0x14565a8a8` (slot 0 dtor `0x1428b98d0`, slot 1 reader `0x1428b9e80`, slot 3 copy `0x1428b9a00`, slot 8 clone `0x1428bac50`) and zeroes field `+0x740` at `0x14bbe8482` (`48 89 B7 40 07 00 00`). The `Sequences` sub-record at `+0x708` (0x48 B):
- `+0x00..+0x1f` = 32-byte `AllowStartAtRandomOffset` string/list;
- `+0x20` = `+0x728` `CorpseFadeOutTime_LandUnits` (int64);
- `+0x28` = `+0x730` `CorpseFadeOutTime_LandUnits_TrailerFront` (int64);
- `+0x30` = `+0x738` `CorpseFadeOutTime_BuildingUnits` (int64);
- **`+0x38` = `+0x740` `ShortenSailsWhenIdleTime` (int64 ms)**;
- `+0x40` = `+0x748` float `MinSpeedForRenderCondition`; `+0x44` = `+0x74c` word `RenderConditionToSet`.

*Reader **`0x1428b5d50`*** (1022 B, re-read 2026-12-28; `about`: takes `ShortenSailsWhenIdleTime` → `[arg1+0x38]` by `0x14042ead0`): parses the `Sequences` XML node into the sub-record passed as `arg1`: at `0x1428b5ea1 lea rax,[0x145666e58]` = `"ShortenSailsWhenIdleTime"`, length 24 (`0x1428b5ea8..eac`), `0x1428b5eb1 4C 8D 46 38 lea r8,[rsi+0x38]`, `0x1428b5ebf E8 0C 8C B7 FD call 0x14042ead0` (decimal integer tag parser writing the 8-byte field; no unit conversion). Default when absent: 0 (constructor `0x14bbe8482`; defaults builder `0x1428b8360` zeroes `+0x38` at `0x1428b8c7d` before calling the reader at `0x1428b8c84`). Caller `0x1428b8360` (defaults builder, called from defaults registrar `0x1429d2ba0` at `0x1429d9ba4`; returns global 0x48-byte default record `0x1474bc990` via `0x1428b6150`) only parses defaults. Caller `0x1428b9e80` (class slot 1 reader, 3372 B) copies the 0x48-byte block from parent/default into `rsi+0x708` (`0x1428ba503..0x1428ba519`, `0x1428ba51e 4C 8D BE 08 07 00 00 lea r15,[rsi+708h]`, `vmovups [r15],ymm0` at `0x1428ba52d`) then calls `0x1428b5d50(rcx=r15, rdx=xml, r8=source)` at `0x1428ba58e`; it only parses settings.

**Every read of the value in the readable exe — three copies only** (all `mov rax,qword [src+740h]; mov [dst+740h],rax`): (1) `0x1428b9a00` (class slot 3 copy): `0x1428b9c5f 48 8B 87 40 07 00 00` / `0x1428b9c66 48 89 86 40 07 00 00`; copies the 0x8A0-byte UnitFeature field by field. (2) `0x142988070` (3368 B copy of the same 0x8A0-byte object, called from `0x14298b530` at `0x14298b5a1`, `0x14298b610` at `0x14298bbbe`, `0x14c107d20` at `0x14c107dc7`): `0x142988c1e 48 8B 82 40 07 00 00` / `0x142988c25 48 89 81 40 07 00 00`. (3) `0x14bbebe70` (1140 B field-by-field assign of UnitFeature; called via `0x1428baca0` and clone `0x14bbe92c0` at `0x14bbe92f3`): `0x14bbec0c9 48 8B 87 40 07 00 00` / `0x14bbec0d0 48 89 86 40 07 00 00`. No other instruction reads `UnitFeature+0x740`; no code forms a pointer to the sub-record `+0x708` (`lea reg,[reg+708h]` exists only inside `0x1428b9e80`); no compare/sub/arithmetic against the field exists in unit code. **No function compares `ShortenSailsWhenIdleTime` with a time.** *What the reader does in the engine:* stores the unit's idle time setting inside the UnitFeature property block. *Viewer:* not used. *Finds again:* tag string 0x145666e58, bytes `4C 8D 46 38 E8 0C 8C B7 FD` at `0x1428b5eb1..bf`, class table `0x14565a8a8`, alloc `B9 A0 08 00 00 … E8` at `0x1429d083d..51`, `4C 8D BE 08 07 00 00` at `0x1428ba51e`, copy bytes `48 8B 87 40 07 00 00` / `48 8B 82 40 07 00 00`. — **WRONG, 2026-12-29 (job 118): `0x142988070` is not a UnitFeature copy; it is `ItemInfotipTextFeature` (class table `0x145674c50`, reader `0x14298b610`), its `+0x740` is a different field in an embedded 0x820-B block; only two UnitFeature copies read the real field (`0x1428b9c5f` in `0x1428b9a00`, `0x14bbec0c9` in `0x14bbebe70`); see Job 118 below.**

**Proof the sub-record offset map is right — its other fields are live:** *Corpse-fade times:* `0x1437ffba0` (429 B; called at `0x1437ff6eb` from `0x1437ff4b0`, the unit element-visual update helper) gets the UnitFeature record (`0x1437ffbec` asset lookup → `0x1437ffbfe call 0x14c827820`) and reads `0x1437ffc59 4C 8B 8F 38 07 00 00 mov r9,[rdi+738h]` → passed to `0x14375ffe0` at `0x1437ffc69` (timed entry on the unit's render-property 0x193 component); then `add rdi,730h; mov rdx,[rdi]` (TrailerFront) or `add rdi,728h; mov rdx,[rdi]` (LandUnits) → `0x1435c5a90` at `0x1437ffcac` (80 B helper checking `i[arg1+8] != -1` and forwarding the qword time to `0x14306cd00`). *`ShipWaveConfig` speed condition:* `0x1437fc9e0` (540 B; per-frame unit movement/animation tick, called from `0x1437f9d30` at `0x1437f9ef1`) looks up UnitFeature 28044 (`0x1437fca4d mov edx,6D8Ch`), gets property 403 (0x193), reads unit speed `vmovss xmm0,[rsi+64h]` (`f[CPropertyUnit+0x64]`), compares `0x1437fca96 C5 F8 2F 87 48 07 00 00 vcomiss xmm0,[rdi+748h]` (`MinSpeedForRenderCondition`, shipped 2), `seta r8b`, loads `0x1437fcaa5 0F B7 97 4C 07 00 00 movzx edx,word [rdi+74Ch]` (`RenderConditionToSet`; 32-name table `0x145672f20`; shipped `EnableShipWave` = index 31 → condition 32 → bit `0x80000000`), calls `0x14375c950` at `0x1437fcaaf` (48 B thunk `E9 BB 9D 91 0C jmp 0x150076710`, condition-bit setter on the render-property component; body protected, NOT UNDERSTOOD). So: `EnableShipWave` set when `speed > 2`; it drives `ship_wave_01` (`voada_ship_01.cfg:1042 <Conditions>2147483648</Conditions>`), **not the sails** (sails wait on `Conditions 4194304` bit 22 / `Flags 65536` bit 16).

**(b) Which time is compared, and what it sets.** For `ShortenSailsWhenIdleTime`: **NOT FOUND / UNKNOWN.** No readable instruction compares `q[UnitFeature+0x740]` with any time, no clock is loaded near it, nothing is set from it. Value unit: signed 64-bit integer ms by parse/name (shipped 2500 ms; default 0). If it were used as named, an idle timer would compare an elapsed time in **ms** against `q[UnitFeature+0x740]`; no such check exists in readable x86 — it may be legacy/dead in 117 or read only by protected/VM code (the `RENDERFLAG_TRANSFORM` runtime apply is protected at `0x14aa5d2f0`, NOT UNDERSTOOD, job 105). **What is proven for the sails (re-read 2026-12-28):** the furl state machine `0x14231c680` reads draw-record `+0x38` bit 22 (`0x400000`) as fold target: `0x14231c7ad 8B 56 38 C1 EA 16 80 E2 01`; damage `b[record+0x28] > 200` forces target 0 (`0x14231c7b6`); writes state 3 (taking in) at `0x14231c83d` or state 2 (letting out) at `0x14231c849`; both ramps use fixed **2000.0f ms** at `0x1463245f4` (bytes `00 00 FA 44`). Producer of draw-flag bit 22 is the `RENDERFLAG_TRANSFORM` runtime apply (reader `0x1424c9dc0`: `Conditions` 4194304 / `Flags` 65536 in shipped `voada_ship_01.cfg` lines 894-897 and 967-970); apply protected; no link to `UnitFeature+0x740` found.

**(c) What sets the sails again when the ship moves.** For `ShortenSailsWhenIdleTime`: **NOT FOUND / UNKNOWN** — no code clears/sets any state from it when the ship starts moving. **Only proven clearing of the sail furl:** clearing draw-record `+0x38` bit 22 (`0x400000`) makes `0x14231c680` enter state 2 (letting out) at `0x14231c849`, over the same fixed 2000 ms (`0x1463245f4`). Who clears bit 22 on movement is not in readable code (`RENDERFLAG_TRANSFORM` apply protected; job 105 UNKNOWN). The movement-driven condition that is readable (`0x1437fc9e0` → `0x14375c950`/`0x150076710`, speed > 2 → `EnableShipWave` bit 31) is proven only for the ship-wave effect; whether another condition path feeds bit 22 is UNKNOWN. No 1800 `Walking`/`ShortenSailsAfter` chain exists in 117 (117 has no `ShortenSailsAfter` tag).

**UNKNOWN list.** Consumer of `UnitFeature+0x740` (`ShortenSailsWhenIdleTime`) — not in readable x86; possible only in protected/obfuscated code (`0x14aa5d2f0`, `0x150076710`) or unused/legacy in 117. Time base and formula of an idle test for sails (since stopped? session clock ms? game clock ms?) — no instruction references it. Writer of draw-record `+0x38` bit 22 and what clears it on movement; writer of bit 16. Exact effect/bit math of protected `0x150076710` and whether the speed condition ever reaches the sail transform. **What finds it again after a game update:** tag string `0x145666e58`, `4C 8D 46 38 E8 0C 8C B7 FD`, class table `0x14565a8a8`, copies `48 8B 87 40 07 00 00` / `48 8B 82 40 07 00 00`, speed consumer `C5 F8 2F 87 48 07 00 00` + `0F B7 97 4C 07 00 00` + `E8 9C FE F5 FF`, corpse consumer `4C 8B 8F 38 07 00 00` + `48 81 C7 30 07 00 00` + `48 81 C7 28 07 00 00`, fold `8B 56 38 C1 EA 16 80 E2 01`, 2000.0f at `0x1463245f4`.

### Job 118 (Anno 117, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped cfgs): what takes a standing ship's sails in, the wider search — PROVEN

confirmed 2026-12-29 by `checks`, read again in today's exe: `<Flags>` goes into the record's +0x38 when the condition allows
(0x1424c9cd0 to 0x1424c9ce5); an element of type 2 of a sequence puts its `<Condition>` into the mask (0x142477a2b, 0x142477a44); the
speed is compared with `UnitFeature +0x748` and sets the condition of +0x74c (0x1437fca96, 0x1437fcaaf). NOT read again: that nothing
else writes bit 22 ("only writer"), the condition test itself (0x14abba0f0), the window of a sequence (0x142477838), that 0x142988070
belongs to `ItemInfotipTextFeature`, and the counts of the shipped files.

**Short answer.** The "sails in" flag is draw-record `+0x38` bit 22 (`0x400000`). Its **only writer** is the cloth `RENDERFLAG_TRANSFORM` runtime hook **`0x1424c9cc0`** at `0x1424c9ce5` (`09 43 38 or dword ptr [rbx+38h],eax`, `eax = i[[this+0x10]+0x20]` = `<Flags>`): it ORs `<Flags>` when `(Conditions == 0) || ((i[record+0x3c] & Conditions) != 0)` (function `0x1424d94e0` → `0x14abba0f0`); this apply is readable (not protected). For shipped sails, `<Flags>` contains `0x400000` in 46 of 110 extracted entries (67 files); the conditions are `0x80` Common03 (34 entries), `0x8080` (3), `0x80000000` EnableShipWave (9), `0` always (2 + 1 combined). **Common03 comes from sequence TrackElement Type-2 condition elements**: `0x1424779f0` at `0x142477a44` (`09 0E or [rsi],ecx`) ORs `<Condition>` into `record+0x3c` while that sequence element is active (e.g. `calidus_sail_01.cfg` sequence `100691457` Neutral Idle 1 has Type-2 Condition 128 from 0 to 3667 ms). **No writer or condition compares a time of standing still.** `ShortenSailsWhenIdleTime` (`UnitFeature+0x740`, 2500 ms) still has **no readable reader/time comparison (NOT FOUND)**; the supposed second-object copy in job 114 is **WRONG** (see (c)). **Viewer:** `rust/app/src/moving.rs` S14 still waits; `rust/files/src/cloth/sails_117.rs` reads `<Transformer>` statically; static reader/writer path not used in Rust.

#### (a) Every writer of "sails in" and its condition

1. **Draw-record flags `i[record+0x38]` bit 22 (`0x400000`) and bit 16 (`0x10000`) — only writer `0x1424c9ce5`.** RENDERFLAG_TRANSFORM object is kind 24 from pool `[0x1472e72d0]+0x78b0` (`0x142557140` case at `0x1425574fb` calls pool helper `0x142695850`; per-element ctor `0x1424c9ca0` sets vtable `0x145590c90`, 32 B; appended to cloth/scene node transformer list by `0x1423202d0`/`0x1424ca0d0`). Cloth callback `0x14231c680` first calls every transformer slot 29 (`FF 90 E8 00 00 00` at `0x14231c6f0`), slot 29 of `0x145590c90` = `0x1424c9cc0` (entry `0x145590d78`). `0x1424c9cc0` (53 B): `0x1424c9cd0 call 0x1424d94e0`; if true and `q[this+0x10] != 0`: `0x1424c9ce2 8B 40 20 mov eax,[rax+20h]`, `0x1424c9ce5 09 43 38 or [rbx+38h],eax`. Condition `0x1424d94e0` → `0x14abba0f0(153 B)`: `config=q[this+0x10]`, `mask=i[config+0x18]` (`<Conditions>`, read by `0x1424c9dc0` from strings `Conditions` 0x14556a700 / `Flags` 0x14543f880), `active = (config==0 || mask==0) ? 1 : ((i[record+0x3c] & mask) != 0)`; caches bit0 at `this+0x18`, on change calls slot 30 (`+0xF0`, no-op table entry `0x140394bf0`) and writes `w[0x147d89c85]=w[config+0x18]`. Record builder `0x15006e7c0` copies conditions `i[arg1+0x14]→record+0x3c` (`0x15006e8b3`), visible flags `+0x18→+0x40` (`0x15006e8b9`), damage `+0x31→+0x28`, calls `0x14375b1c0(hostNode, record+0x38, ...)` at `0x15006e8db`; re-read `0x14375b1c0`: ORs only low 4 bits, `0x40`, `0x20000`, `0x8000`, `0x80`, `0x1000000`, `0x8000000`, `0x80000`, `0x80000000`, `0x400`, `0x40000`, `0x200`, `0x1000` — never `0x10000` or `0x400000`. *What it does:* gates the per-frame draw flag bits by render conditions. *Viewer:* not used. *Finds again:* bytes `09 43 38` at `0x1424c9ce5`, vtable `0x145590c90` slot 29 `0x145590d78`, ctor `0x1424c9ca0`.
2. **Condition mask `record+0x3c` writers that can raise bit 7 (`Common03`) / bit 31 (`EnableShipWave`).** (i) **Sequence Type-2 element** `0x1424779f0` (521 B) in active-event tick `0x1424777d0`: `ecx=i[element+0x10]` (`<Condition>` read by `0x14aa2b260` at `0x14aa2b299`), `0x142477a44 09 0E or [rsi],ecx` (`rsi=arg3=maskPtr=context+0x3c`, `maskPtr` from `0x1424ca401 lea r8,[rdx+0x3Ch]`); element active window compares wrapped sequence local ms `f[run+0x44]` with `i[element+0x8]` StartTime and `i[element+0xc]` EndTime (`0x142477838`/`0x1424779a2`); after tick `0x1424ca3e0` copies the 72-byte record to `node+0x48..+0x90` (`layer+0x84` = conditions) and passes the modified record to children (`0x1424ca653 call [rax+0x40]`). No readable code clears it; whether an external write clears it each frame stays UNKNOWN. (ii) **Condition setter `0x150076710(prop193, condNumber, value, flag)`** (via thunk `0x14375c950`, 6 callers; body NOT UNDERSTOOD): readable callers set condition `w[UnitFeature+0x74c]` = EnableShipWave (31 → bit 31 `0x80000000`) iff speed `f[CPropertyUnit+0x64] > f[UnitFeature+0x748]` = 2 (`0x1437fc9e0` at `0x1437fcaaf`); others set constant 25 (`0x143600340`), `w[buffRecord+0x44]` (`0x1437005a0`), constant 29 (`0x14373fea0`), 26 (`0x14f93b3f0`), 24 (`0x14fc22810`), `0x14c05df67`; none passes Common03 (bit 7) in readable code. (iii) Other condition-mask writers not sail-rest: Ruin `0x14375fe70` at `0x14375ffb3/ffbd` (bit 25), health stages `0x14ff80a70`. **Cloth state `+0xf4` writers** (`storers 0xf4` cloth range): only `0x14231c680` writes 3 (taking in) at `0x14231c83d` / 2 (letting out) at `0x14231c849`; `0x14231acd0` writes 1 (taken in) at `0x14231b302` / 0 (out) at `0x14231b350`; both cloth callbacks `0x14231ab10`/`0x14231cbf0` call `0x14231c680` (`0x14231ab48`/`0x14231ccca`). *Finds again:* bytes `09 0E` at `0x142477a44`, callers `0x1424777d0`, `0x1424ca401`; `0x14375c950`/`0x150076710`; `storers 0xf4`.
3. **Shipped `<Conditions>/<Flags>` over 67 extracted cfgs / 110 entries** (tag totals 68 files/111 entries): `0 / 0x10000` = 36 (always own wind); `0x80 / 0x400000` = 34 (fold when sequence sets Common03); `0x80000000 / 0` = 16; `0x80000000 / 0x400000` = 9 (fold when speed > 2); `0x80000000 / 0x10000` = 4; `0x20 / 0x10000` = 3; `0x8080 / 0x400000` = 3; `0 / 0x400000` = 2; `0x400000 / 0x10000` = 2; `0x80000000 / 0x410000` = 1.

#### (b) Does any writer compare a time of standing still? — NOT FOUND in readable code

No `ShortenSailsWhenIdleTime` value is compared with anything. `0x1424c9cc0`/`0x14abba0f0` only bit-tests `record+0x3c & Conditions`. `0x1437fc9e0` compares speed `f[CPropertyUnit+0x64] > f[UnitFeature+0x748]` (2.0), no time, and feeds EnableShipWave (bit 31, ship wave): for the 10 sail entries with condition `0x80000000` they fold while the ship moves (speed > 2), not while standing. Type-2 condition timing compares sequence local time `f[run+0x44]` with element `<StartTime>/<EndTime>` ms: `calidus_sail_01.cfg` sequence `100691457` Neutral Idle 1 (Looped 0) Condition 128, StartTime 0, EndTime 3667; `16805377` Condition 128 0..3333; `16804353` (Looped 1) Condition 32768 0..1732; 124 Type-2 elements in the extracted ship/sail cfgs carry Condition 128. Those are sequence-animation windows, not standing-still timers; which feedback/movement state starts the Neutral Idle sequence is UNKNOWN (job 101 path). `UnitFeature+0x740` reader `0x1428b5d50`: no instruction reads it as a number or compares it with a clock; sibling fields `+0x728/+0x730/+0x738` corpse fade (`0x1437ffba0`) and `+0x748/+0x74c` speed condition (`0x1437fc9e0`) prove the layout, not a consumer for `+0x740`. **Formulas whole:** RENDERFLAG apply `active=(C!=0)&&(mask==0||(rec_cond&mask)!=0)`; if active `rec_flags' = rec_flags | flags` (32-bit mask, no time term). Type-2 condition `rec_cond' = rec_cond | i[element+0x10]` while element active `StartTime <= local_wrapped < EndTime` (`i[element+8]`, `i[element+0xc]` i32 ms; `local_wrapped=fmodf(local,D)` in ms; `local += (now-last)*speed` per job 101; a parallel layer copies the record to children). Speed condition `set = (f[CPropertyUnit+0x64] > min(2.0))`, condition `w[UnitFeature+0x74c]` = 31 → bit `1<<31`. Furl state `fold_target = ((i[record+0x38]>>22)&1)`; if damage `b[record+0x28]>200` force 0; `currently_in=(state==1||state==3)`; if differs `state = fold_target ? 3 : 2`; start `s' = now - (2000 - min(now-s,2000))` ms; duration fixed 2000 ms constant `0x1463245f4` (2000.0f); `now` = render clock `i[[0x14746f0c8]+0x320]` if `(i[draw+0x44]&0x1000)!=0`, else game clock `i[[[0x14746f610]+0x3dc8]+0x2c]`.

#### (c) Is the tag value copied to a second object at load? — only UnitFeature→UnitFeature

Real reads of `UnitFeature+0x740`: (1) `0x1428b9a00` (class table `0x14565a8a8` slot 3 copy): `0x1428b9c5f 48 8B 87 40 07 00 00` / `0x1428b9c66 48 89 86 40 07 00 00` (UnitFeature copy during asset inheritance/copy at load; destination another UnitFeature, still `+0x740`); (2) `0x14bbebe70` (assign, called from `0x1428baca0`; clone chain `0x1428bac50`→`0x14bbe92c0`→`0x1428baca0`): `0x14bbec0c9 48 8B 87 40 07 00 00` / `0x14bbec0d0 48 89 86 40 07 00 00` (UnitFeature template/asset load copy). **WRONG (job 114):** `0x142988070` is **not** a UnitFeature copy; it belongs to class table `0x145674c50` (`ItemInfotipTextFeature`, reader `0x14298b610` reading `IncidentResolverUnitTextMapping`, `DelimiterFinalOr/And`, `DelimiterIntermediate`, `BuffUpgradeTextAndIcons`, ...), object 0x860 B with a 0x820-B embedded block at `+0x40` (ctor `0x1429838a0`, copy `0x142988070`); `+0x740` there is a different field of a different class. No `lea reg,[UnitFeature+0x708]` consumer outside parser `0x1428b9e80` was found for UnitFeature (57 `8d ?? 08 07 00 00` hits are other structs).

#### Address / byte table (what · viewer · finds again)

| Address · bytes | What it does | Viewer today | Finds again |
|---|---|---|---|
| `0x1424c9ce5 09 43 38 or [rbx+38h],eax` in `0x1424c9cc0` (slot 29 vtable `0x145590c90`, table entry `0x145590d78`) | Only writer of draw-record flags bit 22/16: ORs `Flags` into record `+0x38` when condition allows | not used | `09 43 38`, table `0x145590d78`, ctor `0x1424c9ca0` |
| `0x1424c9cd0 E8 0B F8 00 00 call 0x1424d94e0`; `0x1424c9ce2 8B 40 20` | condition gate + load `<Flags>` | not used | bytes + `0x1424d94e0` |
| `0x1424d94e0` / `0x14abba0f0` | `mask=i[config+0x18]`; active if mask==0 or `(record+0x3c & mask)!=0` | not used | `0x1424d94e0` → `0x14abba0f0` |
| `0x14231c6f0 FF 90 E8 00 00 00 call [rax+0E8h]` | cloth callback loops transformer list (cloth+0x20/count +0x28) calling slot 29 with record | not used | bytes, `0x14231c680` |
| `0x1424c9dc0` | RENDERFLAG config reader (`Conditions`→+0x18, `Flags`→+0x20; strings 0x14556a700/0x14543f880; class table `0x145590c08` slot 7) | not used | about/short `0x1424c9dc0` |
| `0x14231c7ad 8B 56 38 C1 EA 16 80 E2 01`; `0x14231c83d`/`0x14231c849`; `0x14231b302`/`0x14231b350` | furl state machine reads bit 22, damage>200 forces out; writes state 3/2; step writes 1/0 | not used (S14 waits) | bytes, `storers 0xf4` cloth range |
| `0x15006e8b3`, `0x15006e8b9`, `0x15006e8db` in `0x15006e7c0`; `0x14375b1c0` | record builder copies conditions/visible flags, calls flags copier which ORs low 4 bits + named bits, never 0x10000/0x400000 | not used | `0x15006e7c0` short, bits list |
| `0x142477a44 09 0E or [rsi],ecx` in `0x1424779f0`; callers `0x1424777d0`; `maskPtr 0x1424ca401 lea r8,[rdx+3Ch]` | sequence Type-2 element ORs `<Condition>` into record condition mask while active | not used | `0x142477a44`, `0x1424ca401` |
| `0x142477838`/`0x1424779a2` in `0x1424777d0` | active window: sequence local ms `f[run+0x44]` vs element Start/End +8/+0xc | not used | short `0x1424777d0` |
| `0x14aa2b299` in `0x14aa2b260` | reads `<Condition>` into Type-2 element +0x10 | not used | about `0x14aa2b260` |
| `0x1424ca3e0`, `0x1424ca653` | layer tick copies 72-B record to node+0x48..+0x90 (+0x84 conditions), passes to children | not used | short `0x1424ca3e0` |
| `0x1437fcaaf` call `0x150076710` in `0x1437fc9e0`; `0x1437fca96` speed compare | sets condition `w[UnitFeature+0x74c]` EnableShipWave iff speed > 2.0 (`f[+0x748]`) | not used | `C5 F8 2F 87 48 07 00 00`, call `0x1437fcaaf` |
| `0x150076710` (`0x14375c950` thunk) | condition-bit setter on render property 193 +0x14; body NOT UNDERSTOOD | not used | thunk, `refs 0x150076710` |
| `0x1428b5eb1 4C 8D 46 38`, `0x1428b5ebf call 0x14042ead0` | parses `ShortenSailsWhenIdleTime` (string 0x145666e58) into UnitFeature+0x740 (asset 28044 = 2500) | not read | tag string, asset 28044 |
| `0x1428b9c5f 48 8B 87 40 07 00 00` in `0x1428b9a00`; `0x14bbec0c9` in `0x14bbebe70` | UnitFeature slot 3 copy and assign/clone copying `+0x740` UnitFeature→UnitFeature | not used | bytes, class table `0x14565a8a8`, `0x1428bac50` |
| `0x142988c1e 48 8B 82 40 07 00 00` in `0x142988070` | **not UnitFeature**: `ItemInfotipTextFeature` (class `0x145674c50`, reader `0x14298b610`) copies embedded 0x820-B block; +0x740 is another field | not used | `class 0x145674c50`, `0x14298b610` |
| `0x145672f20` table | 32 condition names: `Common03` `0x145672f58` index 7 → bit 0x80; `EnableShipWave` `0x145673018` index 31 → bit 0x80000000 | not used | `text "Common03"`, `text "EnableShipWave"` |

**Leads checked (2026-12-29):** confirmed `0x14231c680` reads bit 22 / damage 200 / states 3,2 / 2000 ms; confirmed bit 22/16 only from RENDERFLAG runtime `0x1424c9cc0`, conditions via `0x1424d94e0`/`0x14abba0f0`, record builder lacks both bits; confirmed `RENDERFLAG_TRANSFORM` reader `0x1424c9dc0`, class `0x145590c08`; **WRONG (job 105):** runtime apply "protected `0x14aa5d2f0`/`0x14aa5bcc2` NOT UNDERSTOOD" is not the RENDERFLAG apply (apply is readable `0x1424c9cc0`; `0x14aa5d2f0` is other obfuscated code); **WRONG (job 114):** `0x142988070` is `ItemInfotipTextFeature`, not a UnitFeature copy, so only two UnitFeature copies read `+0x740` (`0x1428b9c5f`, `0x14bbec0c9`); confirmed `ShortenSailsWhenIdleTime` reader/stores and no readable consumer; new: folding at rest is driven by sequence Type-2 Condition masks (mostly 128 Common03) ORed by `0x1424779f0`/`0x142477a44` into draw-record conditions; only time values are sequence element Start/End ms (e.g. 0..3667 in calidus_sail_01.cfg).

**UNKNOWN:** consumer of `UnitFeature+0x740` (NOT FOUND in readable code; possible protected/obfuscated `0x150076710` body, `0x14c05df67` caller, other protected functions, or dead in 117); which code selects Neutral Idle 1 vs moving sequence on a ship (starts `100691457`/`16805377`, source of Type-2 Condition 128 window; job 101 path); whether `record+0x3c` sequence conditions persist when a sequence run ends (job 101); one of 111 RENDERFLAG entries not located in extracted cfgs; `0x14c05df67` direct caller of `0x150076710`; `0x1424d94e0` caches/side-effect slot 30 semantics.

## Job 121 (Anno 1800, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`properties.xml`/`templates.xml`/tree `.prp`s): how a work-area tree grows and is felled — PROVEN unless marked

confirmed 2026-12-29 by `checks`, read again in today's exe: the size of a growing tree, (now - start) * S / duration (0x1408d5f23 to
0x1408d5f40), and that a finished one is sent also outside the view (0x1408d5fbb); the record of a new tree, two draws from 0 to G / 2,
start = now - R1, duration = G + R2, S from 0.75 to 1 (0x1408d479a to 0x1408d483d); the fall, max(1 - t * 5e-7 * t, 0), 90 degrees, any
direction, over after 2000 ms (0x141e9347e, 0x141e934f3, 0x141e93546, 0x141e93604); the way int(radius / 0.3 * 1000) + 2000 ms **(corrected 2026-12-29 — Job 149:** exact f32 trip T = trunc_f32(f32(R/0.300000012f)*1000)+2000 gives R=9 → 31999 ms, R=30 → 101999 ms.)**
(0x140d613de); the number of workers, rounded up, and twice as many while the list +0x70 holds tiles (0x140d5f441 to 0x140d5f498). NOT
read again: the states of the worker one by one, what is taken away at replanting, and the counts of the shipped files.

confirmed 2026-12-29 by `drawing` (D16), read again with `code` and `short`, and **used by** `rust/files/src/felling_1800.rs` (the numbers,
read at run time, with the bytes that find them again) and `rust/app/src/grove_1800.rs` (who fells which tree and when; one sees a tree
fall about every half minute round a Lumberjack's Hut, and small ones grow; pictures of `agriculture_05` without a window: one tree stands at 26 s, leans at 26.8, lies at 27.6 and is gone at 33): the record of a new tree (0x1408d4788 to 0x1408d483d), the
growing (0x1408d5f23), the fall (0x141e93529 to 0x141e93623), the way (0x140d613be), the choice of a tile (0x140d60a00), all states of the
worker (0x140d6059e to 0x140d609af, 0x140d5fce3 to 0x140d601bd). One thing is **WRONG** below, in state 2 of the table in (c): who comes
to a tree that still grows gets the time of the way home, but the code goes on to 0x140d607e2 and writes `now + WorkerPause / 2` over it
(0x140d607f8). So they are at home after 5 s, not after the whole way. Ours alone: the building has worked for 16 minutes when
it is opened, all is told for half an hour and then begins again, chance is thrown by our own dice.

**Short answer.** **No state enum exists.** A planted tree's state is implicit: **(1) growing** = a `GrowingMap` record (key tile x,z; start `i64`, duration `i64`, final size `f32`) exists and `now < start + duration`; **(2) grown** = record erased, scale = S; **(3) felled** = pending fall op (render flag 16) tilts the prop 90° over ~1414 ms; **(4) removed/replanted** = `RemoveTreesPermanent` + `PlantTree` delete the old prop/maps and create a new prop at scale 0 with a new `GrowingMap` record. **Times** (asset unless noted): growth `G = FreeAreaProductivity.GrowingTime` (`+0x20`, default **480000 ms**); worker pause `P = WorkerPause` (`+0x30`, shipped **10000 ms**); trip `T = trunc(InfluenceRadius/0.3*1000)+2000 ms` (`0x140d61390`). Growth record: `R1,R2 ∈ [0,G/2]`, `start = now − R1`, `duration = G + R2`, `S ∈ [0.75,1]` → full growth after `G+R2−R1 ∈ [G/2, 1.5G]` = **240–720 s** for G=480 s; scale at planting = `R1·S/(G+R2) ∈ [0,0.5]`. **Size/model:** only a **uniform scale** (render command 0x78 `PROP_SET_SCALE` → prop `+0x5c/+0x60/+0x64`), one prop per tile, one mesh, no model/stage/stump swap, no growth shader value. At scale crossing 0.5 or reaching 1.0 from below the scale handler refreshes a grid at `0x1462bc708` (probe/occupancy grid). Other render-side growth factor (`0x141d83480`, `inst+0x88`/`propMgr+0x154`) is **not used** by work-area trees (creation flags 1/32 never set `inst+0x88`). **Worker:** cuts `P/2 = 5 s` after arrival (sound + fall command), replants a **new** tree at the **same tile** `P/2 = 5 s` after the cut (old lying tree deleted by `PlantTree`'s `RemoveTreesPermanent`), walks home `T`, rests `rand_int(2000,P)` ms, repeats. Growing trees are **skipped** at arrival (turns home). For 1010266 (R=9, P=10000): T=32 s, cycle ≈ 2T+P+rest = **76–84 s** per tree. **Viewer today:** `areas.rs` (`wood`) draws static trees with `Planted::grown([chance(), chance()])` = random 0.75..1 scale; `planted_1800.rs` reads only hash/stand/yaw/size constants (0x140d5dc4b, 0x1408d642b, 0x1408d503d, 0x1408d5113); `work_area.rs` parses `CutTree`/`PlantTree` flags but draws nothing with them; **no growth, no worker, no fall, no timings** (no `WorkerPause`, `GrowingTime`, `GrowingMap` in rust). **(corrected 2026-12-29 — Job 149:** round period 2T+P+rest = 75998–83998 ms for 1010266; P/2 waits at states 3 and 5; rest rand_int[2000,P]; see Job 149.)**

### (a) States of a planted tree, transitions, times

Clock used by all worker/growth timers (`now`, identical code in 0x140d5f820, 0x140d60450, 0x1408d44a0, 0x1408d5d10, 0x1408d62d0):
```
Sctx = q[thread[+88] + 0x1580]
if Sctx != 0 and i[Sctx+0x20] not in {4,5}: now = q[Sctx+0x518]
else:                                        now = q[[0x1462bc248]+0x78] + 100   // CGameClock ms + 100 (10 Hz tick)
```
**1. Planted / growing.** `PlantTree 0x1408d44a0` (965 B) creates the render prop at scale 0 (`0x1408d4e50` arg4=1), then if `G = arg5 != 0` inserts the `GrowingMap` record (map RegrowManager+0x40, key tile `(x,z)`): `R1 = rand_int(0, G/2)`, `R2 = rand_int(0, G/2)` (inclusive, 0x141fa95d0), `S = rand_float(0.75,1)` (0x141fa9690, step 1e-6); `start = now − R1` (worker path arg6=0), `duration = G + R2`; node `+0x18 = start`, `+0x20 = duration`, `+0x28 = S`. **Growth tick `0x1408d5d10`** (1457 B; RegrowManager vtable 0x1450e98a8 slot 48; returns if `b[+0x28]==0`): for each record, if `now < start+duration` then `scale = (now−start)·S/duration` and keep; else erase record and `scale = S`. It looks up `TreeID` at tile from sparse grid +0xc8; while growing it sends `PROP_SET_SCALE` only if the tile lies in view rect `0x140232620()+0xd0/+0xd4/+0xd8/+0xdc` (x in [left,right), z in [top,bottom)); finished always sends S once; TreeID −1 skips. Worker never cuts a growing tree: at arrival `0x1408d62d0` (165 B) checks `GrowingMap[(x,z)]` and returns 1 iff `now < start+duration`; TickWorker state 2 then sends the worker home (state 7).
**2. Grown.** Record erased; scale = S (0.75..1); `0x1408d62d0` returns 0 → cuttable.
**3. Felled.** Worker state 4 `CutTree 0x1408d59c0(regrow,x,z)`: requires TreeMap bit set and TreeID ≠ −1; posts render command 118 (0x76 `PROP_SET_FLAGS`) with `(renderPropId, 16)` (or direct `0x141c626a0(renderMgr,id,16)`). CPropManager slot 8 `0x141e900b0` walks pending ops and calls `0x141e93420` (829 B, 3 parts): first tick stores scene clock `C = i[q[q[0x1462bc7d0]+0x4d60]+0x34]` (ms) into `rec+4`; requires `rec[0]&0x10`; if `C−start > 2000 ms` unsigned → returns 0 and record erased. First tick picks `r = rand()` (`0x1443f7aac`: state*0x343FD+0x269EC3, `(state>>16)&0x7FFF`, 0..32767), `u = r/32767`, `a = (2u−1)π`; stores axis `(cos a, 0, sin a)` and original quaternion. Every tick: `t6 = max(1 − t·5e-7·t, 0)` (t in ms), `θ = (1−t6)·π/2`; rotation quaternion (axis `(−sin a, 0, cos a)` normalized, half angle `sin(−θ/2)`, `cos(θ/2)`) multiplied with saved quaternion → instance quaternion `+0x4c`. θ = 90° at `t = sqrt(2e6) = 1414.21 ms`; op active to 2000 ms. **No maps change, no stump/second model**; prop lies at 90° until removed.
**4. Removed and replanted.** Worker state 5 waits `P/2`, then state 6 at the same tile: if `PlantTree` (+0x3e) on and tile is a tree slot (or `b[+1d]==0 && CutTree(+0x3c)!=0`), calls `PlantTree 0x1408d44a0(regrow,x,z,FreeAreaType(+0x1c),GrowingTime(+0x20),0)`. Its first act is `RemoveTreesPermanent 0x140294220(world, 1×1 rect)` → `0x1408d4870`: removes `GrowingMap` record, deletes render prop (`0x141c59c90`), clears TreeMap bit/CreatedTreeMap byte/TreeID=−1, notifies area manager, decrements TreeTileCount (+0x1b0); then `0x1408d4e50` creates a **new** prop (new random variation, yaw, scale 0; new S/R1/R2 record). So the felled tree's prop is deleted `P/2` after the cut (5 s for P=10000) and a new sapling appears at the same tile; whole cut→grown time = `P/2 + (G+R2−R1)` = 245–725 s (G=480 s).

### (b) How size/model changes while it grows

- One render prop per tree tile, created once by `0x1408d4e50`: tree asset = region `Trees[FreeAreaType]` GUID (index `type*12` at region+0x1140; type=1 Lumberjack); `Object/Variations` picked uniformly (`0..N-1`), yaw uniform 0..2π, position jitter `x+0.1+frac(x·z·0.1234)·0.8` / `z+0.1+frac(x·z·0.4321)·0.8` (0x1408d6380), terrain height `0x14116dda0`; scale = 0 if arg4≠0 (planted), else `rand_float(0.75,1)` (restored/standing: 0x1408d41f0 calls with arg4=0).
- Growth = **uniform scale only**, value from GrowTick sent by command 0x78 → handler `0x141c628a0` writes scale to prop `+0x5c/+0x60` (8 bytes) and `+0x64` (4 bytes). No model index, stage list, or shader growth value exists; tree `.prp`s (e.g. `tree_jungle_large_01.prp`, `tree_moderate_01_var0.prp`) hold a single `<MeshFileName>` and one material; shader only sees prop transform scale (used by wind etc.). No stump model in cut path.
- Side effect in 0x141c628a0: if old scale and new scale lie on opposite sides of 0.5, or old < 1 and new == 1, calls `0x141efa440(probe-grid+0xb0, inst+8, 1)`; `0x141e88e10` skips a prop when `extent·scale < 0.5`. Updates grid at global `0x1462bc708` (probe/occupancy grid; exact consumer not re-decoded). Not a visual model change.
- Other render-side growth factor `0x141d83480`: `v6 = (inst+0x88 == 0) ? 1 : min((sceneClock − inst+0x88)/float(u32([0x1462bc738]+0x154)), 1)`, multiplied into instance scale at 0x141d836f2. `inst+0x88` written only by `0x141e93160` when `arg3 & 2` (0x141e932c3) yet work-area trees are created via `0x141c59ae0(..., arg4=1, arg5=32)` → `0x141c561b0(..., 1, 32)` → `0x141e93160(..., 32)`, where bit 1 is clear → **not used for work-area trees**; their scale is exactly the GrowingMap scale. (`+0x154` default 1000 ms from CPropManager ctor 0x141e8e870; opcode 0x6e `PROP_SET_REGROW_DURATION` multiplies payload by 1000 at 0x141c4aa10; sender NOT FOUND.)

### (c) What the worker does, and when a new tree is planted

Worker list ticked by two component slots: `0x140cce1c0` → `0x140d5e3d0` → **`TickWorkerSimple 0x140d5f820`** (action states **1, 4, 6**); `0x140cce280` → `0x140d5e530` → **`TickWorker 0x140d60450`** (timer states **0, 2, 3, 5, 7, 8**). Per property tick `0x140d5e3d0` calls `CreateWorker 0x140d5f3c0` first. Worker record (32 B): state `i[+0]`, timer `q[+8]` ms, target `f[+0x14/+0x18]`, feedback-started `b[+0x1c]`, `b[+0x1d]` = "wrong-tree/free-list trip or PlantTree off".

`CreateWorker 0x140d5f3c0` (1105 B):
```
base = max(0, trunc(ceilf(float(0x1422473b0(asset, mods)) * f[prop+0x18])))   // MaxWorkerAmount(+mods) * productivity
if i[prop+0x20] > i[prop+0x1c]: base += i[asset+0x2c]            // AdditionalWorkerForForestation while trees < target
want = (free_tile_list prop+0x70..0x78 is EMPTY) ? base : 2*base // doubles when free list NON-empty
for k = 0 .. want − existing − 1:
   start = now + 2000*k + (WorkerPause != 0 ? rand_int(0, P) : 0); state 0; target = building centre
```
State machine (P = WorkerPause ms, T = trip ms):

| State | Code | What happens | Timer / next |
|---|---|---|---|
| 0 idle | TickWorker 0x140d6059e | waits, then starts a pick (unless paused gate v3) | `now >= +8` → state 1 |
| 1 pick | Simple 0x140d5f91b | if free list (prop+0x70..78) non-empty: pop last tile, target=(x+0.5,z+0.5), `b[1d]=1`; else `0x140d60a00`: `r=rand_int(1,prop+0x68)`, spiral over circle cells, valid = tree-slot bit prop+0x60; if count(+0x1c) < target(+0x20) requires TreeMap bit 0 (empty slot) else accepts any tree slot; picks r-th valid; if none returns (0,0): `+8=now+P`, stays 1. Target already in another worker's list (+0x30..38) → return. Otherwise target set, `+8=now+T`, state 2; feedback lookup/start 0x1408d6380/0x140d613f0 (startTime=+8) | state 2 | **(corrected 2026-12-29 — Job 149:** nested loops over the (2R+1)^2 grid clipped to bounds, count tree-slot-bit cells, take r-th; not a spiral (uniform r makes order irrelevant); `b[1d]` is free-list flag or PlantTree==0.)**
| 2 travel | Simple 0x140d60345 + Tick 0x140d605be | Simple starts route feedback if `b[1c]==0`. When `now>=+8`: if `b[1d]==0` and target tree-slot bit 0 → state 8; distance centre > R_capped → state 8; TreeMap bit: tree exists → if growing (`0x1408d62d0`=1) → state 7 (go home); else state 3 "arrived at tree"; no tree → state 5 "starts planting" if slot bit else state 8 | state 3 or 5: `+8=now+P/2`; state 7: `+8=now+T` |
| 3 wait at tree | Tick 0x140d6080c | wait | `now>=+8` → state 4 |
| 4 cut / extra prop | Simple 0x140d5fce3 | if CutTree==0 and `b[1d]==0`: place AdditionalTreeProp (`%` = asset+0x48, prop 0x140d61660); else `CutTree(regrow,x,z)`: if true post fall cmd 118/0x76 `(TreeID,16)` and trigger sound event (asset 9899004, template+0xc60 GUID) at tile pos; if false log "no tree at {}/{}". Then `b[1c]=0` | `+8=now+P/2` → state 5 (CutTree false: `+8=now`) |
| 5 wait before plant | Tick 0x140d6081f | wait | `now>=+8` → state 6 |
| 6 plant / remove | Simple 0x140d5ff90 | tile = int(target); distance centre > R_capped → state 8. If PlantTree(+0x3e) on: [b[1d]==1: tile tree-slot bit 1 → PlantTree, else RemoveTreesPermanent]; [b[1d]==0: CutTree on → PlantTree; CutTree off → if TreeMap has tree skip, else PlantTree]. If PlantTree off → RemoveTreesPermanent. PlantTree = 0x1408d44a0 (RemoveTreesPermanent 1×1 + new prop + record). Remove tile from planted list prop+0x88..90; `+8=now+T`; if free list non-empty → state 2 target=last free tile+0.5 `b[1d]=1,b[1c]=0`; else state 7 target=centre | state 2 or 7 |
| 7 return / rest | Tick 0x140d60832 | when `now>=+8`: rest = `rand_int(2000, P)` (2000 if no RNG), `+8=now+rest`, state 0 | state 0 |
| 8 abort | Tick 0x140d6098b | state 0, target=centre, `+8=now+P` | state 0 |

So: arrival → wait P/2 → **cut** (fall starts, sound) → wait P/2 → **new tree planted at same tile** → walk home T → rest 2000..P. `CutTree` alone touches no map; the lying prop is removed by `PlantTree`/`RemoveTreesPermanent` at replant time. Free-list trips (wrong trees on non-tree-slot tiles) cut/remove and do not replant (state 6 removes because tile bit is 0). Buildings with `PlantTree 0` (Coal Heavy Industry) cut then `RemoveTreesPermanent` without replanting; with `CutTree 0` (hunters, tree planters) state 4 only places AdditionalTreeProp and no cut happens.

**Formulas whole:** **now** (worker/growth) ms: see (a); **scene clock** (fall, render growth factor) `C = i[q[q[0x1462bc7d0]+0x4d60]+0x34]` ms (follows game time, 400 ms rebase; job 94). **Trip T** (`0x140d61390`, cached prop+0x28): `T = trunc(InfluenceRadius_raw / 0.3 * 1000) + 2000` ms (uses raw float `+0x10`, not capped at 30; R=9→32000 ms; R=11→38666; R=30→102000). **Worker count:** `base = max(0, int(ceilf(MaxWorkerAmount_mods * productivity))); if target > trees: base += AdditionalWorkerForForestation; want = (free_list empty ? base : 2*base)`; spawn `k=0..want−existing−1` at `now + 2000k + rand_int(0, WorkerPause)`. **PlantTree record** (`0x1408d44a0`, arg6=0 worker): `R1 = rand_int(0, G/2)`, `R2 = rand_int(0, G/2)`, `offset = R1 + (arg6? G/3+R2 : 0)`, `start = now − offset`, `duration = G + R2`, `S = rand_float(0.75,1)`; fill `+0x18 start`, `+0x20 duration`, `+0x28 S`. **Growth scale** (`0x1408d5d10`): while `now < start+duration`: `scale = float(now − start) * S / float(duration)` (range [0,S)); else `scale = S` and erase record. At planting (first tick) `scale = R1*S/(G+R2) ∈ [0,0.5]`; remaining time to S = `G + R2 − R1 ∈ [G/2, 1.5G]`. **Fall** (`0x141e93420`): `t = C − start` ms; active if `t ≤ 2000`; `t6 = max(1 − t²·5e-7, 0)`; `θ = (1 − t6)·π/2`; `a = (2·(rand()/32767) − 1)·π`; rotation axis `(−sin a, 0, cos a)`, quaternion `(axis·sin(−θ/2), cos(θ/2))` applied left of the saved original quaternion; θ=90° at t=1414.21 ms. **Tile density / target** (job 100, re-read here): `h = mix32(seed*45247 + (x<<16) + z)`, tree slot iff `h % 100 < PlantPercent`; `tiles` = cells `dx²+dz² ≤ R²` (R = min(trunc(InfluenceRadius),30); R=9 → 253); `target = int(needed%) * i[asset+0x38] * tiles / 10000` (`0x140d5debe..dedc`); current tree count `+0x1c` updated at tile change `0x140d5e180` by `u8(arg5)*2 + count − 1`. **(corrected 2026-12-29 — Job 149:** T uses f32 divss 0.300000012f then mulss 1000.0f then trunc + 2000; R=9 → 31999 ms, R=30 → 101999 ms; round period 75998–83998 ms.)**

### Address / byte table (what · viewer today · finds again)

| Address (bytes) | What the code does | Viewer today | Finds again |
|---|---|---|---|
| `0x1408d44a0` (965 B) | `PlantTree(regrow,x,z,type,G,arg6)`: bounds; `RemoveTreesPermanent` 0x140294220 at 0x1408d452b; `0x1408d4e50(…,1,type)` at 0x1408d4541; inserts GrowingMap record at 0x1408d4823 (stores `+0x18`, `+0x20`, `+0x28` at 0x1408d4830/3d) | no (only `PlantTree` flag read in `work_area.rs`) | start bytes; strings `rdgs::CRegrowManager::PlantTree` 0x1450e04e0, `StartRegrow x {} y{}` 0x1450e04c8 |
| `0x1408d4e50` | one tree prop: region Trees[type] GUID; uniform variation; jitter pos; random yaw; scale 0 (arg4≠0) or rand 0.75..1 (0x1408d5126); `0x141c59ae0(…,1,32,…)`; sets TreeMap bit/CreatedTreeMap/TreeID; notify area; TreeTileCount++ | constants only (`planted_1800.rs` 4 instruction sites; `areas.rs` static 0.75..1) | start bytes; jitter call 0x1408d6380; scale call 0x141fa9690 at 0x1408d5126 |
| `0x1408d5d10` (1457 B) | GrowTick (vtable 1450e98a8 slot 48): for each GrowingMap node scale formula (`0x1408d5f23..5f40`), erase at end, view-rect gate `45 84 c0 75 2a` at `0x1408d5fbb`, send cmd 0x78 `ba 78 00 00 00` at `0x1408d6010` or direct 0x141c628a0 | no | start bytes; scale bytes `f3 48 0f 2a c8 f3 0f 59 ce … f3 0f 5e f0` at `0x1408d5f2c` |
| `0x141c628a0` | cmd 0x78 handler: kind-1 check; 0.5/1.0 threshold → 0x141efa440; writes scale `f2 0f 11 43 5c 89 43 64` at 0x141c62960 | no | string `PROP_SET_SCALE` 0x1451e5dd0; handler call from 0x141c4afce |
| `0x141efa440` | marks footprint cells in grid `[0x1462bc708]` for prop at inst+8 (`0x141e88e10` gate extent·scale ≥ 0.5) | no | start bytes; call from 0x141c6294b `e8 f0 7a 29 00` |
| `0x141d83480`, test `0x141d83545 74 3b 48 8b 05 …` | render-side growth factor on `inst+0x88` / `[0x1462bc738]+0x154`; scale×v6 at 0x141d836f2; unused for work-area trees | no | read of `inst+0x88` at 0x141d83545; call from 0x141da0e4b |
| `0x141e93160`; `0x141c561b0` | prop add/update: writes `inst+0x88 = sceneClock` only if flags bit 1 (`40 f6 c6 02 74 26` at 0x141e932c3, store `89 83 88 00 00 00` at 0x141e932e9); work-area create passes 1/32 → skipped | no | bytes; call 0x141c56241 → 0x141e93160 |
| `0x141c4a9da` (`69 08 e8 03 00 00 … 89 88 54 01 00 00` at 0x141c4aa10..1d); ctor `0x141e8e870` sets +0x154=1000 at 0x141e8eb92 | cmd 0x6e `PROP_SET_REGROW_DURATION`: payload ×1000 ms → CPropManager `+0x154`; sender NOT FOUND | no | string `PROP_SET_REGROW_DURATION` 0x1451e5d08; bytes |
| `0x141fa95d0`; `0x141fa9690` | uniform int [min,max] inclusive; uniform float [min,max] in 1e-6 steps | no (viewer uses own Dice) | start bytes; calls 0x1408d479a, 0x1408d47b1, 0x1408d4802 |
| `0x140d5f820` | TickWorkerSimple: states 1/4/6; calls 0x140d60a00 at 0x140d5f96a, CutTree `e8 de 5b b7 ff` at 0x140d5fddd, sound asset 9899004 (0x970bfc), PlantTree `e8 14 43 b7 ff` at 0x140d60187, RemoveTreesPermanent `e8 63 40 53 ff` at 0x140d601b8 | no | start bytes; strings `rdgs::CPropertyFreeAreaProductivity::TickWorkerSimple` 0x145120750, `worker going to tree {}/{}` 0x145120788, `no tree at {}/{}` 0x145120738 |
| `0x140d60450` | TickWorker: states 0/2/3/5/7/8; growing test call 0x1408d62d0 at 0x140d60762; timers P/2 at 0x140d607f8; rest rand(2000,P) at 0x140d60862; abort waits P at 0x140d60998 | no | start bytes; strings `TickWorker` 0x1451203f0, `worker arrived at tree {}/{}` 0x145120420, `worker starts planting a tree at {}/{}` 0x1451203c8 |
| `0x140d5f3c0` (1105 B; call `0x140d5e4d7`); `41 81 c4 d0 07 00 00` at `0x140d5f750` | CreateWorker: count formula, forestation add, ×2 when free list non-empty (0x140d5f498), spawn at now+2000k+rand(0,P) | no | `add r12d,7D0h`; call from 0x140d5e4d7; string `create new worker (amount {})` 0x1451206d8 |
| `0x140d61390` | TripTime `int(f[+0x10]/0.3*1000)+2000`, cached prop+0x28 | no | start bytes; constants 0.3 (0x14550d630), +0x7d0; calls 0x140d5fa50/0x140d602ae/0x140d6076e |
| `0x1408d62d0` (165 B) | is tile's tree still growing (GrowingMap lookup `0x1402371f0`, `now < start+duration`) | no | start bytes; call from 0x140d60762 |
| `0x1408d59c0` | CutTree: TreeMap bit test, TreeID lookup `e8 e6 5e 02 00` at 0x1408d5c65, payload 16 `c7 44 24 50 10 00 00 00` at 0x1408d5c6f, command 118/0x76 `ff 50 30` at 0x1408d5ca0, fallback 0x141c626a0 at 0x1408d5ce5; maps untouched | no | start bytes; strings `rdgs::CRegrowManager::CutTree` 0x1450e0480, `CutTree x {} y{}` 0x1450e0468 |
| `0x141c626a0`; handler `0x141c4ae50`; call `0x141c4aec2 e8 d9 77 01 00` | cmd 0x76 puts 80-byte op record in CPropManager map `[0x1462bc738]+0x158`: `+0x20 = propId`, `+0x28 = 16` | no | string `PROP_SET_FLAGS` 0x1451e5db0; bytes |
| `0x141e900b0`; `0x141e93420` (829 B) | slot 8 walks ops; fall: start = sceneClock (`0x141e9345e`), flag `f6 03 10` (0x141e9346f), 2000 ms `81 ff d0 07 00 00` (0x141e93478), random axis `0x141e934c3..519`, `t6` `0x141e93531..46`, θ `0x141e93569`, quaternion store `44 0f 11 4e 4c` at 0x141e93739 | no | function start bytes; constants 5e-7 (0x14550d41c), π/2 (0x14550d938), π (0x14550db50) |
| `0x140294220`; `0x1408d4870` | RemoveTreesPermanent(rect): per tile removes GrowingMap node, deletes prop 0x141c59c90, clears TreeMap/CreatedTreeMap/TreeID, notifies area, decrements TreeTileCount | no | start bytes; strings `rdgs::CWorldManager::RemoveTreesPermanent` 0x145076b68, `RemoveTreesPermanent MinX {} MinZ {} MaxX {} MaxZ {}` 0x145076a60 |
| `0x1408d3fa0` | TreeMap bit test (tree exists on tile) | no | start bytes |
| `0x140d60a00` (`e8 91 10 00 00` at 0x140d5f96a) | picks random tree-slot tile; `rand_int(1, prop+0x68)` at 0x140d60aac/adc; empty slot required when count < target (TreeMap bit 0) else any slot | no | call from 0x140d5f96a; calls 0x1408d3fa0/0x141fa95d0 |
| `0x140d5ca40` (hash loop 0x140d5dc4b; target store 0x140d5dedc; count `0x140d5e38c` in 0x140d5e180) | productivity tick: PlantPercent hash, target `int(needed)*Init%*tiles/10000` stored +0x20, area%/productivity; tile change updates count +0x1c | viewer reads PlantPercent/needed%/hash constants; no target/timings | hash bytes at 0x140d5dc4b; `imul ecx,[rbx+38h]` 0x140d5dec2; `mov [r13+20h],edx` 0x140d5dedc |
| `0x140cce1c0` / `0x140cce280` (call sites 0x140cce22e `0x140d5e3d0`, 0x140cce2ee `0x140d5e530`) | component update slots ticking all FreeAreaProductivity workers with Simple / Tick | no | call sites; class table 0x145119968 slots 4/5 |
| `0x140d613f0`; `0x140d6380` | worker route feedback start (startTime = trip end, mode by CutTree/ShowCollectFeedback, gated by growing record) and tile jitter/position helper | no | call sites 0x140d5fafc, 0x140d6038e, 0x140d5fa9d; start bytes of 0x140d6380 |
| serializer `0x1408d2f30` tags `growingStart`/`growingDuration`/`growingSize`, `TreeMap`, `CreatedTreeMapSparse`, `TreeTileCount`, `InitialTreeCount`; restore `0x1408d41f0` (call `0x1408d429a`) | saves/loads RegrowManager; restore recreates trees with 0x1408d4e50(…,0,type) → scale 0.75..1 | no | `about growingStart/growingDuration/growingSize/CreatedTreeMapSparse` today; `0x1408d429a` call bytes |

**Checked with shipped files:** `properties.xml` `FreeAreaProductivity` DefaultValues: `NeededAreaPercent 60`, `FreeAreaType Lumberjack`, `GrowingTime 480000`, `InitializeForestMinTreeAreaPercent 20`, `CutTree 1`, `CleanWrongTree 1`, `PlantTree 1`, `HideGrassInRange 1` (no WorkerPause default → 0 if absent; all 24 shipped work-area blocks set 10000). `assets.xml`: 1010266 `agriculture_05 (Timber Yard)` (FreeAreaBuilding): Radius 9, NeededAreaPercent 80, MaxWorkerAmount 3, AdditionalWorkerForForestation 9, WorkerPause 10000; uses defaults above → G=480000 ms, Init%=20, CutTree=PlantTree=1, FreeAreaType Lumberjack; R=9 circle 253 tiles; target `80·20·253/10000=40` trees; workers 3 (+9 while trees<40); trip T=32000 ms; cycle ≈ 2·32+10+rand_int(2000,10000)=76–84 s. Others: 1010558 Hunter's Cabin (R=11, Hunter, W=2, A=9, P=10000, CutTree 0); 1010298 Coal Heavy Industry (R=11, W=3, A=9, P=10000; shipped `heavy_colony01_03` 772 sets PlantTree 0; main 1010298 uses defaults); arctic Timber Yard 114703 (R=9, N=80, W=3, A=3, P=10000, template Init% 10); arctic hunters 112667/112673/116034 (Hunter/Hunter2, W=2, A=6, P=10000, CutTree 0, Init% 5); 122963 Wanza Woodcutter (R=9, N=80, W=2, A=4, P=10000, Init% 10 → target 20); tree planters 133004/133031/133496/135085/135088 (R=9, N=80, W=3, A=9, P=10000, CutTree 0, ShowCollectFeedback 1, AdditionalTreePropPercent 50, `basket_pile_v1.prp` / `metal_barrel_blue_open_01.prp`); blank planters 132933/133010 have no workers/P. Only `dlc10/scenario02/assets.xml` overrides GrowingTime 540000. Regions `Trees`: Region Moderate 5000000: Lumberjack **100721**, PlantPercent 80; Region South America 5000001: Lumberjack **100722** 80, Hunter 80, Hunter2 100. 100721 = Template Tree, 4 variations (`tree_moderate_01_var0`, `_var1`, `tree_fir_02_var1`, `tree_moderate_04_var0`), Tree GrowTime 60000 (used only by Tree Painter); 100722 = Template Prop, 3 variations (`tree_jungle_large_01`, `tree_jungle_large_01_02`, `tree_jungle_palm_01`). Extracted `tree_jungle_large_01.prp` / `tree_moderate_01_var0.prp`: Type Plant, one `<MeshFileName>`, one material, no growth/stump entries. **(resolved 2026-12-29 — Job 149:** second loop in grow tick is finite-resource-spot regrow timer, not trees; see Job 149.)**

**UNKNOWN / not proved:** seed source/state of the three RNG streams (session RNG `[0x1402667e0()+0x38]` for PlantTree/rest; `q[q[thread+0x15a8]+0x110]+0x40` for tile pick; process `rand()` 0x1443f7aac for fall axis — distributions proven, seeds not); meaning of session kinds 4/5/7 (`i[Sctx+0x20]`) and of `q[Sctx+0x518]`; exact semantics of worker pause gate v3 (properties 347/846, `0x140c0fe70`); second loop inside grow tick 0x1408d5d10 over list RegrowManager+0x138 (building validity, 100 ms countdown, `0x1408d64e0`, not the GrowingMap tree path); sender of render command 0x6e `PROP_SET_REGROW_DURATION`; what sets `inst+0x88` on props created with flag bit 1 (other mechanism, not work-area trees); whether pool reuse could leave a stale `inst+0x88` (no clearing found in allocator 0x141e92ec0 or delete 0x141c59c90); actual role/consumer of grid `0x1462bc708` touched via `0x141efa440`; `WayTime` (`+0x40`, template 10000) not read by any worker/growth function read here; no stump or multi-stage model in decoded paths (not proven absent from protected code).

**Leads confirmed / WRONG (2026-12-29):** job 100 (`animation-and-feedback.md`): confirmed parser fields, radius/tiles, hash, jitter, turn, 0.75..1 size, `PlantTree` record (`start/duration/S`, backdate, `arg6` path), grow tick formula and command 0x78, serializer tags, `CutTree` payload 16, fall formula, `RemoveTreesPermanent`; **new/corrected:** grow tick view-rect skip while growing and 10 Hz `now` rule; fall uses scene clock and tree stays tilted; **"regrow-after-cut path UNKNOWN" resolved:** worker state 5 wait P/2 → state 6 `PlantTree` same tile → `RemoveTreesPermanent` deletes lying tree and creates a new scale-0 prop + record; **"relation between two scale factors UNKNOWN" resolved:** work-area trees created with flags 1/32 so `inst+0x88` never set and `0x141d83480` factor is 1; worker states: `TickWorkerSimple` runs 1,4,6, `TickWorker` runs 0,2,3,5,7,8; added "growing tree skipped → state 7"; "no stump/model swap found" confirmed. Old `docs/anno1800/gameplay/free-area.md`: **WRONG** "if no free tiles are queued: workers double (INFERRED)" → doubles when free-tile list is **non-empty** (`0x140d5f498`); confirmed trip formula raw radius, state 2→3 tree / 2→5 no tree, state 8 waits WorkerPause; added state 3→4 wait P/2, 4→5→6, 7 rest rand(2000,P), growing-tree skip; `WayTime` still not used by trip time. `wiki-leads.md`: Lumberjack percentage (`NeededAreaPercent` 80 etc.) confirmed; "205 of 240 tiles free" remains **WRONG** as a count (percentage/area; R=9 gives 253 tiles, 202 needed at 80 %); WorkerPause 10000 confirmed in all shipped work-area blocks (unit ms proven by clock/timer arithmetic).

## Job 229 — Both games, each in its own exe: planting trees by hand (Anno 1800 "Tree Painter", Anno 117 Tree Painter vs Forest work area) (2026-12-30; 229A Anno 1800 gaps only — cost, save, undo; 229B Anno 117 full; old notes Job 176/103 re-read today; Anno 117 below 0x1478ed000 only, protected body NOT read/UNKNOWN)

**Read again by checks, 2026-12-30, each game in its own exe.** For window's tree tool:
- **Anno 117: the game's own brush plants nothing.** This answers "map insertion UNKNOWN" below. PROVEN: `BuildTrees 0x142d3ae80` hands a tile to `0x142ccb050` only when the free check `0x142d3ab50` says yes, and that says no as soon as the tile is in the tree map (`0x142d3ad53 jb`) or among the planted trees (`0x142d3ad75 jne`). `0x142ccb050` begins with the same two tests and leaves at once when the tile is in NEITHER (`0x142ccb0b8 jb`, `0x142ccb0d4 je 0x142ccb387`). So no tile passes both and no record of growing is ever written. The woodcutter's path `0x14412d1b0` does it right: it sets the tree (`0x142ccba20`), enters it (`0x142ca56c0` at `0x14412d4dd`) and only then calls `0x142ccb050`.
- **WRONG, 2026-12-30:** every place that says painted trees of Anno 117 start 20 % grown (`start = now - D/5`, scale 0.32). The line exists (mode 2) but the brush never reaches it. With no price and no menu that names the three assets, this is a left-over of Anno 1800's tool: INFERRED. Only `0x1424395a0` (is told the rectangle after the loop) was not followed.
- **What that means for the program:** planting by hand in Anno 117 is our own addition and must say so; the brush's shape and chance may be taken from the exe, how the trees grow only from the woodcutter's path (job 135).
- **confirmed 2026-12-30, both games:** ellipse in the rectangle (its far edge is one past the last tile; middle = whole number of (from + to) / 2), the middle tile always, else `hash % 100 < PlantPercent`. The hash is the same in both exes: `a = seed * 45247 + (z << 16) + x; b = a + ~(a << 15); c = ((b >> 10) ^ b) * 9; d = c ^ (c >> 6); e = d + ~(d << 11); (e ^ (e >> 16)) % 100`, all in 32 bits without a sign.
- **confirmed 2026-12-30, Anno 1800:** price for each kind of ware `amount * count / ItemsPerCost`, paid before planting (`0x140299367`); the tags that are saved; a tree that is loaded again gets a new look, a new turn and a new size of 0.75 to 1 (`0x1408d4e50`, size only where the fourth word is 0, as `0x1408d429a` hands it over). Not read again: the 25 of the shipped assets, `Pay` itself, undo (still UNKNOWN).

**First, what was open (main narrowed 229 at header 22:33 to gaps; listed first).**
- **Anno 1800:** Job 176 already held shape/chance/free tile/sets/growing. Open gaps: **cost, undo, whether painted trees are saved with a scene**; also still open from old text: slot-9 preview UI trigger `0x140b407f0`; semantic names of WorldManager `+0x70/+0x88` grids and world block grid `0x1402b1a10()+0xd0`; `Object/Variations` property ids; fall animation consumer; `assetspc.xml` content; `CBuildCost::Pay` internals/affordability.
- **Anno 117:** open: which assets the painter offers per region, cost, saving, and the painter's rule read again; also open: how the normal build menu exposes the 3 assets (no `ConstructionCategory/BuildingList` names them), true UI visibility; saving/loading of painted trees (serializer/restore `0x142ccce90` not read); the actual spawn/map insertion of painted tree tile records (`BuildTrees` does not call `0x142ccba20` nor insert TreeMap/PlantedTrees); preview-scale vs growth relation; free-check grid/bit semantics.

**Answers in short.**
- **Anno 1800 (229A) cost — ANSWERED:** all **15 `ConstructionMode Tree` assets** carry a `Cost` block with Item 0 `Amount 25` = **Money (ingredient 1010017) per accepted tile** (`ItemsPerCost 1`; slots 1–5 have no `Amount`; `InfluenceCostType None`); no `ConstructionCost` tag and no cost field in `BuildModeBalancing`. Commit `0x140b40d50` previews ghost cost `amount×count/ItemsPerCost` per ingredient (rounding/ceil branch when ghost flag `+0xb`; signed `/ItemsPerCost`) via `0x140b21960`; `BuildTrees 0x140298f60` repeats the same with command `count` and calls **`0x140b22a60` `rdgs::CBuildCost::Pay` at `0x140299367` before planting** (pays `25 Money × count`, count = accepted free tiles from commit; actual planting bounded by `planted < count`). Tree block `+0x10` GrowTime 60000 ms (fallback 10000), `+0x18` BuildSound 200140 at rect centre.
- **Anno 1800 save — ANSWERED:** painted trees are **not CGameObjects**; they live in the island `rdgs::CRegrowManager` (`session+0x368`) and are **saved with the island/session scene** by serializer `0x1408d2f30` (tags `TreeMap` dense bits, `CreatedTreeMapSparse` sparse byte grid / legacy `CreatedTreeMap`, `GrowingMap` entry `growingStart`/`growingDuration`/`growingSize`, `RegrowResources`, `TreeTileCount`, `InitialTreeCount`). Restore `0x1408d41f0` walks sparse `CreatedTreeMap` and calls `0x1408d4e50(regrow,x,z,0,kind)` which **re-randomizes variation, yaw and scale 0.75..1** from session RNG; tile, tree kind byte, deterministic jitter position and the GrowingMap record survive and growth tick resumes (`scale=(now−start)·S/duration`). TreeID regenerated. No variation/yaw/saved prop id in serializer.
- **Anno 1800 undo — UNKNOWN:** no undo/refund code read; right-up calls accessor `0x1408718e0` at `0x140b40c13`, then indirect vt52 call `[rdx+0x1a0]` at `0x140b40c1e` (manager vtable `0x1450ec050` slot 52 `0x140872800` per refute check; leaves build mode); no transaction/undo record or refund in `0x140b40d50`/`0x140298f60`; open questions and places to look next listed in 229A (undo stack, refund near `0x140b22a60`, `RemoveTreesPermanent 0x140294220`, whether `25×count` Money refunded).
- **Anno 117 (229B) the tool exists — 3 regional assets:** `ConstructionMode Tree` 27 elements = Wall 24 + **Tree 3**; exe `Constructable+0x10` enum Default=0, **Tree=1**, Street=2, Aqueduct=3, Wall=4, Canal=5, Polygon=6, Hedge=7, Sewer=8 (table `0x1456a27e0`, dataset GUI Ids differ). The only 3 assets: **27743** Lumberjack Trees Roman (4 vars: `tree_maritime_pine_01_a/b/c/d.cfg`), **27744** Celtic (4: `tree_beech_02_a/b/c/d_soft.cfg`), **149799** Egyptian (9: egypt palms/smoll palm) — same GUIDs as region `Trees > Forest` (PlantPercent 80) and work-area tree assets. Template `Tree`: GrowTime 1,800,000 ms; StartScale 0.15; BuildSound default 9818759 overridden 0; `Cost > Costs` **empty** (zero cost inferred); `balancing.xml` Tree = `DragOnly` (asset 24782 assets.xml has only Default/Streets/Fields); no ornament forest brush; 144 `OrnamentalBuilding` assets are single placed ornaments (22 with "Tree" in name); menu listing of these 3 assets is **UNKNOWN** (no category references). Tool = factory `0x14314e9c0` case 1 → ctor `0x143513000` (152 B, vt `0x145741238`); init `0x143513450` finds region `Trees` row (6 rows stride 12, GUID +0xDC, PlantPercent +0xE4) → row 1, 80.
- **Anno 117 brush & commit:** dragged rect of integer tiles; ellipse `(x−cx)²/rx²+(z−cz)²/rz² <= 1` with `rx²=0.25·dx²`, `rz²=0.25·dz²`; **centre tile always kept**, other non-centre tiles kept iff `PlantPercent>=100` or `mix32(seed·0xB0BF + (z<<16) + x) % 100 < PlantPercent` (seed `i[q[q[0x14746ed10]−8+0x50]+0x18]`; x low, z high; Forest 80); free check `0x142d3ab50(world,x,z,u16 areaId,&ctx)` (areaId matches world grid +0xa8, tile-info bit0, world +0x78 grid, blocking profile words `&5`, world +0x88 occupancy bit, TreeMap bit, PlantedTrees contains, component 338 test); preview prop helper `0x143513e80` (cmd 0x53 flags 513, variation uniform 0..N−1, yaw 0..2π, scale 0.75..1, jitter `x+0.1+frac(int32(x·z)·0.1234)·0.8` / `0.4321`); commit `0x143513790(arg2=1)` queues `0x30432095:0x4BFD541` with payload `u16 FreeAreaType,u32 count,u16 areaId,i32 z0,x0,z1,x1` → handler `0x144159b30` → `CWorldManager::BuildTrees 0x142d3ae80` (same ellipse/hash/free rule, calls `0x142ccb050(rm,x,z,2)` for free tiles while `planted<count`) → growth record `start = now − D/5` (D=1,800,000 → backdated 360,000 ms, ends now+1,440,000; at plant `S=0.15+0.2·0.85=0.32`, end 1.0); preview props cleared on commit; **map insertion/spawn of painted tree records UNKNOWN**. Distinct from Forest work area fill (one tree every fully-free whole tile, no hash/PlantPercent, mode 1 start now−D/5−100, calls `0x142ccba20` + PlantedTrees insert). Painted tree cut = cut `0x142ccbfc0` accepts any TreeMap/PlantedTrees non-growing tile, painter map insertion UNKNOWN; saving/restore serializer not read → UNKNOWN. **[WRONG for the brush, 2026-12-30 (checks): mode 2 is never reached from `BuildTrees`, the brush plants nothing in Anno 117; see the marks at the head of Job 229 in cloth-and-plants.md]**
- **Re-read/wrong old marks:** 229A confirmed Job 176 shape/chance/free/growth and clarified `0x140298c70` first arg = WorldManager `0x140231c50()` (session+0x4c8), terrain grid owner session+0x208, tree map RegrowManager session+0x368, extra free check WorldManager +0x88 bit 0, ground-type bit2, height bit0, no slope; 229B confirmed 117 hash/ellipse/growth mode/formulas and fixed animation-and-feedback old wording: free check 4th arg is u16 areaId not treeGUID; `0x143513790` is preview+commit update, `0x143513e80` per-tile preview prop helper.


### Job 229A — Anno 1800 Tree Painter gaps: cost, save, undo (subagent 229A)

Scope now: **gaps only — cost and undo, and whether painted trees are saved with a scene**. Job 176 already holds shape/chance/free tile/sets/growing; those were not redone here (only re-read where they touch cost/save/undo). All reads 2026-12-30 in installed `C:\Program Files (x86)\Steam\steamapps\common\Anno 1800\Bin\Win64\Anno1800.exe` (`anno_research 1800 about/short/code/bytes/tag/files`) and shipped 1800 files (`data33.rda` assets.xml 289,292,488 B; templates.xml; properties.xml; texts_english.xml). Static only; no game frame, no viewer run, no repo file edited; scratch only `job229a\`; no Anno 117 value/rule used. PROVEN unless marked INFERRED/UNKNOWN. Every address carries what the code does · viewer use (`rust/`, read-only, file:line or not used) · what finds it again.

## Open first (what is still open / not done)
1. **Undo — UNKNOWN / NOT DECODED.** No undo/refund code was read in this pass. What is known only around it: left-down/double-click starts a stroke, left-up commits (`0x140b40ad0` → `0x140b40d50`); right-up (type 2, button 2) calls accessor `0x1408718e0` at `0x140b40c13`; `0x140b40c1e` is the indirect vt52 call `[rdx+0x1a0]` (manager vtable `0x1450ec050` slot 52 → `0x140872800`, which calls `0x140872400(arg1,0,0)`) that leaves the build mode; no transaction/undo record or refund call is present in `0x140b40d50` or `0x140298f60` paths read. Open questions to answer next: (a) does the build-mode manager keep an undo stack / last-action record for a tree stroke; (b) is there an undo action/message or hotkey that calls a refund on `CBuildCost` (`0x140b22a60` is Pay; refund function not searched/read) and removes the planted trees via `RemoveTreesPermanent 0x140294220` or replays `TreeMap/CreatedTreeMap/GrowingMap`; (c) does cancelling/right-click after a commit revert anything (nothing seen; right-up only calls vt52); (d) whether undo of a tree stroke also refunds `25 × count` Money. Addresses where to look next: build-mode manager vtables (`0x1450ec050`, factory 0x140872c80, tool vt `0x145106640` slots beyond 5/9), command dispatch around `0x1402aa9b0`, `CBuildCost` refund functions near `0x140b22a60`, and the build-mode undo manager not yet found.
2. **Cost — ANSWERED: 25 Money per accepted tile (count × 25), paid by BuildTrees via `CBuildCost::Pay`; no `ConstructionCost` tag and no BuildModeBalancing cost field.**
3. **Saved with a scene — ANSWERED: yes, in the island/session RegrowManager section (not as scene objects); tags TreeMap, CreatedTreeMapSparse/CreatedTreeMap, GrowingMap(start,duration,size), TreeTileCount, InitialTreeCount; restored by 0x1408d41f0; variation/yaw/scale are NEW random on restore (not saved).**
4. Left open from Job 229 text/lead not answered here: exact UI trigger of slot-9 preview `0x140b407f0`; semantic names of WorldManager +0x70/+0x88 grids and world block grid `0x1402b1a10()+0xd0`; Object/Variations property ids (345/363) not re-read; fall animation consumer `0x141e93420` only old-job-121 lead.

---

## Cost (gap 1) — ANSWERED

### Shipped data (PROVEN, assets.xml / properties.xml)
- All **15** Tree assets (Template `Tree`, `ConstructionMode Tree`) carry a `<Cost><Costs>` block; only Item 0 has `<Amount>25</Amount>`, the other five Items have no `<Amount>` (0). Example asset 133885 block starts `assets.xml` L589335; same Cost structure in all 15 (assets 133003 L587766, 133026 L587881, 133027 L587990, 133497 L588099, 414 L588211, 415 L588323, 24301 L588432, 133889 L588649, 133888 L588801, 133887 L588953, 133886 L589111, 133885 L589335, 80175 L589616, 80174 L589777, 100721 L590022).
- Each Item has `<VectorElement><InheritedIndex>0..5</InheritedIndex><InheritanceMapV2><Entry><TemplateName>Tree</TemplateName><Index>0..5</Index></Entry></InheritanceMapV2></VectorElement>`; no `<Ingredient>` tag in the Tree asset — the ingredient is inherited by index from the container defaults: `properties.xml` L3399–3456 (`DefaultContainerValues`/`DefaultValues`), `Cost.Costs` Items in order: **1010017 Money, 1010196 timber, 1010205 bricks, 1010218 beams, 1010207 windows, 1010202 concrete**; `ItemsPerCost 1`; `InfluenceCostType None`; `InfluenceCostPoints 1`. Ingredient names/ids: 1010017 "Money" assets.xml L661132; 1010196 "timber" L662340; 1010205 "bricks" L662395; 1010218 "beams" L663048; 1010207 "window" L662478; 1010202 "concrete" L662261.
- Therefore **list price of one tree asset = 25 Money** (slot 0 = Money 25; slots 1–5 amount 0; ItemsPerCost 1).
- `1800 about ConstructionCost`: **0 in exe, 0 in settings files**; assets.xml contains the string `ConstructionCost` on 29 lines only as `ShipConstructionCost`/`ConstructionCosts`/`ConstructionCostRefund` and references, **no tree cost tag**. `BuildModeBalancing` asset 24782 (`about BuildModeBalancing`, assets.xml L2697868) has only RenderingConfig/DragModuleConfig/BuildToolModifierTexts/DefaultBuildModeDragTypes/AutoStreetBlockConfig/EnterHybridDragThreshold — **no cost field**. Cost comes only from the asset `Cost` block.
- Sound nearby (verified, not a gap): all 15 Tree assets override `Tree/BuildSound 200140` (e.g. L587877/587986/588095); `BuildTrees` plays it at rect centre once if planted count>0 (`0x14076b930` call at 0x140299643); asset 200140 "wwe_sfx_aui_bld_place_street", Template Audio, WwiseID 3971692929, duration 1038 ms, assets.xml L1548753; default BuildSound 9818759 properties.xml L2487; Template Tree GrowTime 60000 templates.xml L20969; no StartScale Tree property in 1800.

### Code and formulas (PROVEN)
**Cost reader / block accessor**
- `0x142197f10` (1806 B, table `0x1452dbc08`): parses asset `Cost` property: `Costs` tag `0x14513e890`; each Item reads `Ingredient` (tag `0x1452bb398`) and `Amount`; stores vector of 8-byte `{Ingredient i32, Amount i32}` at `+0x10..+0x20`; `ItemsPerCost` i32 `+0x28` (default 1); `InfluenceCostType` word `+0x2c`; `InfluenceCostPoints` `+0x30`. Finds again: tag strings `Costs`/`Ingredient`/`Amount`, table `0x1452dbc08`, `0x142197f10`.
- `0x142019c90` (253 B): accessor returning the asset's cost block used by commit/build; caller reads `q[+0x10]..q[+0x18]` items, `i[+0x28]` ItemsPerCost, `w[+0x2c]` influence type, `i[+0x30]` influence points. Finds again: call sites `0x140b41311` (commit), `0x1402991f6` (BuildTrees).

**Commit/preview cost (`0x140b40d50`, lines 0x140b412af..0x140b41403)**
- **Extra asset-GUID entry before the Cost loop (refute fix):** in commit `0x140b412d4..f1` calls `0x142019890(asset)` (property 502 shape, same shape as `0x142019c90` but id 502 per refute2; notes call it workforce refund block); if non-null calls `0x140b21960(ghost, treeGuid, count)` at `0x140b412f1`. BuildTrees `0x1402991b6..d5` repeats: `0x142019890(asset)`, if non-null `0x140b21960(&s_2d8, treeGuid, arg3)` at `0x1402991d5`. Whether the block is non-null for the 15 Tree assets and how `0x140b22a60` Pay handles a non-resource id is UNKNOWN (Pay internals unread); the Cost loop below adds only Money 25 × count.
- If held GUID `i[tool+8] != 0` and `count` (`t30`/`v82`, accepted tiles from ellipse+chance+free scan; the guard at `0x140b41421` is NOT a count test, see below) != 0: reads `r11 = 0x142019c90(asset(guid))` (property-506 resolver `0x14209ef50(arg1+8,&s_58,&506)`, not a plain field getter); loops cost items:
```
for each 8-byte item {ingredient i32 at +0, amount i32 at +4} at q[block+0x10]..q[block+0x18]:
  if ingredient == 0: skip
  t = float(amount) * float(count)
  t5 = int(t)                      // trunc toward 0, 0x140b41378 cvttss2si
  if ghost flag b[t23+0xb] != 0:   // rounding mode flag
      if float(t5) != t: t5 = t5 + 1        // ceiling
      if t5 < 0: amount_out = t5 - ItemsPerCost + 1
      else:      amount_out = t5 + ItemsPerCost - 1
  else amount_out = t5
  amount_out = amount_out / ItemsPerCost    // signed division by i[r14+0x28]
  0x140b21960(ghost_record, ingredient, amount_out)   // add resource delta, merge by ingredient
```
- Influence: if `w[block+0x2c] != 0` and count !=0 adds influence delta `0x140b227b0(ghost, w[block+0x2c], count * i[block+0x30])` (0x140b413d7). For all 15 tree assets InfluenceCostType is None, InfluenceCostPoints 1, slots 1–5 amount 0 → the Cost block loop adds only Money 25 × count (plus separate `0x142019890` asset-GUID entry before the loop; whether non-null unknown).
- `0x140b21960` (437 B) merges resource-id delta into the ghost preview record (caller 0x140b413ab,0x140b413d7). Viewer: not used.
- **Commit guard corrected (refute F1):** `0x140b41421` is `if arg2/home_10 == 0 goto 0x140b41584` (`38 5d 78; 0f 84 5d 01 00 00`) — it tests the commit flag `arg2`, not `t30`; second guard `0x140b41427..2a` (`test r15d,r15d; je`) is ghost-valid `r15` (`0x140b22490`). Commit sends the command only when `arg2 != 0 && ghostValid != 0` (preview-only slot 9 call passes `arg2=0`); `t30/v82` (count) is not tested there (it only gates the cost loop at `0x140b4133d`/`0x140b413be`). The ghost cost record is preview only; payment is in BuildTrees.

**BuildTrees payment (`0x140298f60`, lines 0x140299189..0x140299367)**
- Signature `0x140298f60(WorldManager, FreeAreaType, count(arg3), landWord, &rect)`.
- Cost block `r11 = 0x142019c90(asset(treeGuid))` where treeGuid = region `Trees[FreeAreaType].GUID` (row `+0x1140`, PlantPercent `+0x1148` read at 0x140299159/66). If treeGuid==0 no cost path (0x14029919f). **Extra pre-loop entry (refute F2):** `0x1402991b6..d5` calls `0x142019890(asset)` and if non-null calls `0x140b21960(&s_2d8, treeGuid, arg3)` (asset GUID × count) before the `0x142019c90` Cost loop; whether non-null for the 15 Tree assets and how Pay treats it is UNKNOWN. BuildSound is read from Tree block `+0x18` at `0x140299643 0x14076b930(v49, i[s_2f0+0x18], centre)`; the value 200140 comes from shipped asset overrides (all 15), not an immediate at the call.
- Same loop as commit with `arg3` = count from command payload (not the actual number planted later): for each item ingredient !=0: `t = float(amount) * float(arg3); t5=int(t); if s_2cd (mode flag byte) !=0 do ceil/adjust as above; amount_out = t5 / ItemsPerCost` → `0x140b21960(&s_2d8, ingredient, amount_out)` at 0x14029928f. Influence `w[r11+0x2c]` likewise (0x1402992ab..d7). `0x140b22660(&s_2d8)`; then **`0x140299367 call 0x140b22a60(&s_2d8)` = `rdgs::CBuildCost::Pay`** (old job 183 name; 2140 B; string "rdgs::CBuildCost::Pay"; callers include 0x140299367, 0x1408c4ace). Pays **before** the ellipse scan/planting loop; no refund was found in the read path (undo not read, see open).
- Paid amount for a painter stroke = **25 Money × count**, where `count` = accepted free tiles computed in `0x140b40d50` and sent in the command (payload u32 count). Actual PlantTree calls are bounded by `planted < count` (`v33 < arg3` at 0x14029952c) so normally count trees are planted; BuildTrees does not recalculate payment from planted count.
- After Pay: Tree block `0x142011090(treeAsset)` → GrowTime `+0x10` (60000 ms) else fallback 10000 (0x1402993a7 `48 C7 44 24 70 10 27 00 00`); loop calls `PlantTree 0x1408d44a0(regrow,x,z,FreeAreaType,GrowTime,1)` at 0x140299550; BuildSound `i[block+0x18]=200140` played at rect centre 0x140299643. (Details Job 176 confirmed; not redone.)
- `0x140b22a60` internals (deduction/rounding/affordability) were **not re-read** in this pass; only call site, record layout and amount formula are proven. `rdgs::CBuildCost::Pay` string at `0x1450…` from job 183; name taken from `anno_research short` notes and old job 183 lead; treat internals as not read.

### Cost table
| Address · bytes | What code does | Viewer | Finds again |
|---|---|---|---|
| `0x142197f10` (1806 B; table 0x1452dbc08; tag checks `0x14008cbc0/0x14008c250` "Costs" 0x14513e890) | Asset Cost property reader: Costs vector 8-B `{Ingredient i32, Amount i32}` +0x10..+0x20, ItemsPerCost +0x28, InfluenceCostType +0x2c, InfluenceCostPoints +0x30 | not used | tags Costs/Ingredient/Amount; table; bytes |
| `0x142019c90` (253 B) | Asset cost-block accessor used by commit (0x140b41311) and BuildTrees (0x1402991f6) | not used | call sites |
| `0x140b41311..0x140b413d7` (in 0x140b40d50) | Preview/ghost cost: `amount*count/ItemsPerCost` per ingredient via 0x140b21960; influence via 0x140b227b0 | not used | call 0x142019c90 at 0x140b41311; 0x140b21960 at 0x140b413ab |
| `0x1402991f6..0x140299367` (in 0x140298f60) | BuildTrees cost: same amount×count/ItemsPerCost into `&s_2d8` via 0x140b21960, then `0x140b22a60` Pay at 0x140299367 | not used | calls 0x142019c90/0x140b21960/0x140b22a60 |
| `0x140b21960` (437 B) | Add resource delta to preview/cost record (merge by id) | not used | call 0x140b413ab, 0x14029928f |
| `0x140b22a60` (2140 B) | `rdgs::CBuildCost::Pay`: placement payment from cost record; called by BuildTrees before planting; internals not re-read | not used | call 0x140299367; string "rdgs::CBuildCost::Pay"; callers 0x1408c4ace, 0x140299367 |
| `0x1402993a7` (`48 C7 44 24 70 10 27 00 00`) | GrowTime fallback 10000 when Tree block missing | not used | bytes; in 0x140298f60 |
| `0x140299643` (call 0x14076b930) | BuildSound 200140 at rect centre when planted > 0 | not used | call; sound asset 200140 |
| `0x140b41421` (0x140b41421..2a) | Commit guard: no command/cost if ghost invalid or count 0 | not used | bytes/short 0x140b40d50 |
| `0x142011090`, `0x140090ab0`, `0x140090840` | Tree block accessor, GrowTime reader +0x10, BuildSound reader +0x18 | not used | tags GrowTime/BuildSound; call 0x140090ab0/840 |

---

## Saved with a scene (gap 2) — ANSWERED

### Where painted trees live
- Painted and worker trees are **not CGameObjects**: they exist only in the island's `rdgs::CRegrowManager` (ctor `0x1408d28b0`, name "RegrowManager" `0x1450e03c0`, vtable `0x1450e98a8`, singleton accessor `0x1408d2c10` and duplicate `0x1402b0ab0`, both return `q[thread[0x1580] + 0x368]` = session+0x368). `PlantTree 0x1408d44a0` → `0x1408d4e50` sets: TreeMap bit (`+0x98` bits, w +0x88,h +0x8c,stride +0x90), CreatedTreeMap byte (`+0xa0` grid, w +0xa0,h +0xa8,stride +0xa4,rowtable +0xb0; `0x1408fbd20`), TreeID i32 (`+0xc8` grid, `0x1408fbbb0`), TreeTileCount (`+0x1b0`), GrowingMap (`+0x40` map, entry +0x18/+0x20/+0x28). So a saved island/session carries painted trees in its **RegrowManager** document section, not as scene object entries. (Same structure old Job 176/121 noted; today re-read in PlantTree/create/tick/serializer.)
- The serializer `0x1408d2f30` is a RegrowManager vtable function (table `0x1450e98a8`, slot entry `0x1450e9950`); restore `0x1408d41f0` is a later vtable slot (`0x1450e9968`). It is called for the island/session save/load document; island documents contain `GameSessionManager/RegrowManager` (old island-doc map; not re-read today). Therefore **yes: painted trees are saved with the island/session scene**, and a save/reload restores them through this section.

### Serializer `0x1408d2f30(regrow, stream, state)` (PROVEN tags by bytes today)
Tag strings at:
- `0x1450c2658` "TreeMap" (dense bitset grid `regrow+0x80`, w+0x88/h+0x8c/stride+0x90/bits+0x98) via `0x1402b66a0(stream,"TreeMap",regrow+0x80)`.
- `0x1450e0348` "CreatedTreeMapSparse" (sparse byte grid `regrow+0xa0`) via `0x14090d2a0(stream, regrow+0xa0)` call at 0x1408d380b.
- `0x1450e0360` "CreatedTreeMap" legacy dense form accepted at 0x1408d381a/0x1408d384e (`0x14009ccc0` tag check, `0x1402b66a0` read, loop expands dense bits to sparse bytes=1 at 0x1408d3944). Old dense form loses kind (all become 1 Lumberjack).
- `0x1450e0370` "GrowingMap": write helper `0x140954e50(stream, regrow+0x40)` when `b[stream+0x40]!=0` at 0x1408d39b5; read helper `0x1409557c0` when ==0 at 0x1408d39bc.
- `0x1450e0380` "RegrowResources": write `0x1409560f0`/read `0x140956680` at 0x1408d39d1/39d8.
- `0x1450e0300` "TreeTileCount" (`regrow+0x1b0`) write `0x140957090`/read `0x1409579d0` at 0x1408d39f4/39fb.
- `0x1450e0310` "InitialTreeCount" (`regrow+0x170`) same helpers at 0x1408d3a17/3a1e.
- Mode `i[state+0x10]`: 1 or 8 → `0x1408d3a25` TreeMap only (`0x1402b66a0`); 7 or 11 → big branch 0x1408d2ff0 (TreeMap/CreatedTreeMapSparse + counts); 15 → 0x1408d2f8f keyed TreeMap by island/region via `0x14072bdb0`; others return. Direction byte `b[stream+0x40]`: !=0 takes write helpers (`0x140954e50/0x1409560f0/0x140957090`); ==0 read helpers (`0x1409557c0/0x140956680/0x1409579d0`). (Mode 1/7/8/11/15 external meanings not labeled; direction = save/load INFERRED from helper split.)

### GrowingMap entry serializer `0x1408d2300` (PROVEN tags by bytes today)
- `0x1450e0390` "growingStart": `0x1402386c0(arg2,"growingStart",arg1)` at 0x1408d2333 (start ms, node+0x18).
- `0x1450e03a0` "growingDuration": `0x1400995e0(arg2,"growingDuration",arg1+8,0)` at 0x1408d2349 (duration ms, node+0x20).
- `0x1450e03b0` "growingSize": if `b[arg2+0x40] != 0` `0x140099ae0(arg2,"growingSize",arg1+0x10,0)` at 0x1408d236c (float S, node+0x28).
- **No variation, yaw/rotation, scale-at-save (beyond growingSize S), render prop id, or model filename state is present in any RegrowManager tag.** Tree kind is in CreatedTreeMap byte; position is only the tile key `(x,z)` (jitter deterministic from x,z).

### Restore `0x1408d41f0(regrow)` (PROVEN in short today)
- Iterates sparse CreatedTreeMap grid `regrow+0xa0` (width `i[+0xa0]`, height `i[+0xa8]`, stride `i[+0xa4]`, rows `q[+0xb0]`): for each cell with byte `t4 != 0`: `kind = t4 < 20 ? t4 : 1` (`0x1408d4286`), calls `0x1408d4e50(regrow, x, z, 0, u16(kind))` at 0x1408d429a.
- `0x1408d4e50` with arg4=0 (`freshFlag=0`, branch `0x1408d5111` not taken) draws:
  - variation `randInt(sessionRng+0x40, 0, N−1)` at 0x1408d4f55 (0x141fa95d0) from asset Object/Variations (0x14200fb90);
  - yaw `randFloat(sessionRng+0x40, 0, 2π)` at 0x1408d504b (0x141fa9690);
  - scale `randFloat(sessionRng+0x40, 0.75, 1.0)` at 0x1408d5126;
  - jitter position deterministic `0x1408d6380` from `(x,z)`.
- Then `0x1408d4e50` sets TreeMap bit, CreatedTreeMap kind, new TreeID, render prop flags 32 via 0x141c59ae0 (0x1408d51fa), TreeTileCount/area notify.
- **Consequence:** tile `(x,z)`, tree kind (FreeAreaType byte), jitter position, terrain y, and GrowingMap `{start=now−offset, duration, S}` are saved/restorable; **variation, yaw and initial restored scale 0.75..1 are re-randomized on every load** from session RNG +0x40 → not reproducible; TreeID is regenerated. GrowingMap record survives, so growth tick (`0x1408d5d10`: `scale=(now−start)·S/duration` while `now < start+duration`, then erase & `S`) resumes from saved start/duration/S (and will overwrite the restored 0.75..1 scale with the saved growth fraction on its next tick when the tile is in view). The map seed (`CGameSetup+0x94`) is saved by the session, so work-area `PlantPercent` hashes are reproducible across loads, unlike variation/yaw.
- `0x1408d5d10` formula (confirmed today short): `now` rule = `q[state+0x518]` if state object present and kind `==7 || (kind!=4 && kind!=5)`, else `q[q[0x1462bc248]+0x78] + 100` ms; for each GrowingMap node: while `now < start+duration`: `scale = float(now−start) * S / float(duration)` (`0x1408d5f23`), else erase node and `scale = S`; TreeID lookup sparse grid `regrow+0xd8` at row `((z/16)*i[regrow+0xcc] + x/16)*8` cell `((x mod 16)+(z mod 16)*16)*4`; while growing only send inside view rect (`0x140232620()+0xd0..0xdc`), finished always; posts render command 120 (0x78) payload `(TreeID, scale)` at 0x1408d6018 or direct `0x141c628a0` at 0x1408d6054.

### Save table
| Address · bytes/text | What code does | Viewer | Finds again |
|---|---|---|---|
| `0x1450e98a8` (vtable); `0x1408d2c10` / `0x1402b0ab0` (93 B each → q[session+0x368]) | RegrowManager vtable + two accessors; manager holds TreeMap/CreatedTreeMap/GrowingMap/TreeID/counts | no RegrowManager parser in rust (grep: no RegrowManager/GrowingMap/CreatedTreeMap/treeMap/regrow identifiers; only `planted_1800.rs` and `work_area.rs` region Trees at lines 57–69,327–339) | returns offset +0x368; calls 0x140299127/0x140b40dc1/0x140299520 |
| `0x1408d2f30` (2865 B; slot 0x1450e9950; tags 0x1450c2658/0x1450e0348/360/370/380/300/310; calls 0x1402b66a0, 0x14090d2a0, 0x140954e50, 0x1409557c0, 0x1409560f0, 0x140956680, 0x140957090, 0x1409579d0) | Island RegrowManager serializer: TreeMap dense bits, CreatedTreeMapSparse (legacy CreatedTreeMap read), GrowingMap, RegrowResources, TreeTileCount, InitialTreeCount; mode 1/8/7/11/15; direction b[stream+0x40] | not used | bytes at tag strings + calls; vtable 0x1450e98a8 |
| `0x1408d2300` (1448 B; tags 0x1450e0390/3a0/3b0; calls 0x1402386c0/0x1400995e0/0x140099ae0) | GrowingMap entry serializer: growingStart (node+0x18), growingDuration (+0x20), growingSize (+0x28) per tile | not used | tag strings; calls 0x1408d2333/2349/236c |
| `0x1408d41f0` (673 B; slot 0x1450e9968; calls 0x1408d4e50 at 0x1408d429a; loops +0xa0/+0xa8/+0xa4/+0xb0) | Restore: walks sparse CreatedTreeMap; for each nonzero kind byte (clamp <20 else 1) calls 0x1408d4e50(regrow,x,z,0,kind) → new random variation/yaw/scale; deterministic position/kind/grow record | not used | bytes/call; vtable slot 0x1450e9968 |
| `0x1408d4e50` (1406 B; variation 0x1408d4f55; jitter call 0x1408d4fb8; yaw 0x1408d504b; scale branch 0x1408d510d/5111/5126; create 0x1408d51fa flags 32; maps 0x1408d5338/5353/5369) | Creates tree prop: arg4≠0 (fresh PlantTree) initial scale 0; arg4=0 (restore) random scale 0.75..1; variation/yaw random from stream+0x40; jitter deterministic; sets TreeMap/CreatedTreeMap/TreeID/TreeTileCount/notify | `planted_1800.rs` only reads jitter/turn/size constants (lines 26–32, 45–60, 75–87); no restore creation wired; `areas.rs:8,64,143` uses planted_1800 only for work-area display | bytes; call 0x1408d4541 (PlantTree), 0x1408d429a (restore) |
| `0x1408d44a0` (965 B; now rule 0x1408d475D..88; R1/R2 0x1408d479A/B1; offset 0x1408d47C0; start/duration 0x1408d47E2/EB; S 0x1408d4802; insert 0x1408d4823; stores 0x1408d4830/483D) | PlantTree: RemoveTreesPermanent on tile, create tree prop arg4=1, GrowingMap node {start=now−offset, duration=G+R2, S=randFloat(0.75,1)}; arg6=1 painter offset=R1+G/3+R2, arg6=0 worker offset=R1 | not used | calls 0x140299550, 0x140d60187, 0x141b32910 |
| `0x1408d5d10` (1457 B; 0x1408d5E88; 0x1408d5F23 `48 8B C6 49 2B C3`; cmd 120 at 0x1408d6018; fallback 0x1408d6054) | Growth tick: scale=(now−start)·S/duration while growing else erase + S; TreeID sparse lookup; view-rect filter growing only; posts cmd 120 (0x78) or direct 0x141c628a0 | not used (areas.rs static display; no growth timing) | bytes; call 0x1408d5F23/6018/6054 |
| `0x1408d3fa0` (130 B) | TreeMap existence test (bit +0x98) used by free tile and worker/area | not used directly (no RegrowManager parser) | bytes; calls 0x140298e31, 0x140d5d8aa, 0x140d5fa7a, 0x140d60c1e |
| `0x140402460` (91 B) | CreatedTreeMap sparse type getter at regrow+0xa0 | not used | bytes; calls 0x140d5d8e4, 0x1408d4870 |
| `0x140294220` (RemoveTreesPermanent; call sites 0x1408d452b, 0x140d601b8; old notes) | Clears GrowingMap node, deletes render prop 0x141c59c90, clears TreeMap/CreatedTreeMap/TreeID, notifies area, decrements TreeTileCount | not used | call sites; old note 0x1408d4870 |
| `0x140b40d50` (rect/ellipse/hash/free/count/preview/cost/command; bytes 0x140b4115A/173/1C0, 0x140b4147D/484, 0x140b4157D) | Painter commit: computes count, preview props, ghost cost, sends command; free test 0x140298c70 checks (height>0.1, no slope, streets bit2, WorldManager grids, TreeMap, building boxes) — Job 176 shape/chance details confirmed today but not re-answered | not used | bytes; call 0x140b40bfb; command dwords |
| `0x140b22a60` (2140 B) / `0x140b21960` (437 B) / `0x142019c90` / `0x142197f10` | Cost Pay / add resource delta / cost block accessor / Cost property reader (see cost table) | not used | call sites/strings/tables |
| `0x140872c80` (case 4 120 B tool vt 0x145106640) / `0x140872400` / `0x140b40920` | Tree painter factory/setter/init (ConstructionMode 4 Tree, region Trees row match) | not used (viewer refuses hand planting: `desk/build_menu.rs:50,68`, `desk/building.rs:354`) | bytes/calls; table 0x1452d32f8 |

---

## Old-note marks (2026-12-30, today's exe / shipped files)
- **Job 176 confirmed 2026-12-30** (re-read today, not relied on): ellipse in press/release rect (`0x140b4115A`, 0.25 at 0x14550d614, 1.0 at 0x14550d868); chance centre/PlantPercent≥100/hash `mix32(seed*0xB0BF + (z<<16)+x)%100<PlantPercent` (bytes 0x140b41173 `8B C7 C1 E0 10 41 69 C9 BF B0 00 00 41 03 C6 03 C8` and 0x1402994B7 `8B C7 C1 E0 10 41 69 CA BF B0 00 00 41 03 C6 03 C8`); seed `i[q[0x1462d5b88]-8]+0x30+0x94`; free test call sites 0x140b411e1/0x140299520 and checks; BuildTrees repeats loop, calls PlantTree(arg6=1) at 0x140299550, fallback GrowTime 10000 at 0x1402993a7 `48 C7 44 24 70 10 27 00 00`; Tree block +0x10 GrowTime, +0x18 BuildSound; sound 200140 at rect centre (0x14076b930 call 0x140299643); PlantTree now rule/R1/R2/offset/start/duration/S; growth tick formula/now rule; serializer tags and restore path; tool factory 0x140872c80 case 4 120 B vt 0x145106640; init 0x140b40920 20 rows stride 12 +0x1140/+0x1148; sets/counts 58/39/3/1/1 for 133885/133886/133003/133026/133027 and 15 Tree assets; Template Tree GrowTime 60000 templates.xml L20969; BuildSound 200140 15×.
- **Clarified / WRONG wording 2026-12-30:** Job 176's `0x140298c70(areaMgr,...)` first arg is **WorldManager `0x140231c50()` (session+0x4c8)**; terrain land grid owner is `0x1400ea2a0()` (**session+0x208**); tree map owner is RegrowManager `0x1402b0ab0()` = `0x1408d2c10()` (**session+0x368**). Free test also checks WorldManager **+0x88 bit must be 0** (old note omitted it) and ground-type record bit2 (name IsGroundDecal per 230A note, writer not re-read here) for tile + 4 neighbours; height bit0 = `height > BuildingBaseTiles(2001241)+0x58` (0.1 m = MinimumRailHeight in XML L734706) AND world grid `0x1402b1a10()+0xd0` bit clear; **no slope term**.
- **Job 176 open items closed today:** cost was not in Job 176 → now **25 Money (1010017) per accepted tile, count × 25, paid by 0x140b22a60 in BuildTrees**; saved variation/yaw reproducibility was UNKNOWN → **not saved; restore `0x1408d41f0` → `0x1408d4e50(arg4=0)` draws new random variation, yaw, scale 0.75..1**. Job 176 "no StartScale" implicit confirmed (`about StartScale`: 0 in settings files, only 177 .cfg particle files and exe 0x14f918080).
- **Job 176 / lead "TreePainter/TreeBrush/ForestBrush in no file/exe" confirmed** (`1800 about TreePainter` 0 files/0 exe); "Tree Painter" is text 134906 used as the four categories' `CategoryDescription`.
- **Property 345/0x159 (0x14200fb90 Object/Variations)**: call at 0x1408d4f08 re-read today; the property id/fallback 363 are still only old note → **INFERRED**, not re-read.
- **Old job 121 fall consumer 0x141e93420 (command 118 payload 16)** and **RemoveTreesPermanent 0x140294220 internals** and **0x141c628a0/command 0x78 consumer effect** were not re-read today → old leads only, INFERRED/UNKNOWN.
- **Undo**: no old note; still open (see Open first).

## UNKNOWN / INFERRED (counts)
- INFERRED (7): WorldManager+0x70/+0x88 semantics (conditions proven; job 230A "water/quay exclusion" INFERRED); world block grid `0x1402b1a10()+0xd0` name ("blocked" old terrain lead, not re-read); ground-type record +0x34 bit2 name IsGroundDecal (job 230A, writer not re-read); Object/Variations property ids 345/363; `0x1408d2f30` mode labels 1/7/8/11/15 and direction save/load (helper split inferred); `0x1408d4e50` inner region-row lookup bytes between 0x1408d4ed6..4eef not dumped (old note Trees[FreeAreaType].GUID); `0x140b22a60` Pay internals/affordability.
- UNKNOWN / not checked (8): **undo (whole question — no undo/refund code read; see Open first)**; slot-9 preview UI trigger 0x140b407f0; `0x140b40ad0` alternative-scheme branch; `0x14076b930` sound internals; command 0x78 consumer `0x141c628a0` effect; command 118 fall consumer `0x141e93420` not re-read; RemoveTreesPermanent internals; ground-type record initializer/writer not read; assetspc.xml content today (counts from old job 176).
- Counts: **PROVEN 42** gap-relevant statements/addresses re-read or newly read today (all cost/save rows, free-test/commit/PlantTree/growth-tick re-reads, shipped line checks); **INFERRED 7**; **UNKNOWN 8** (incl. undo entirely).
- Not read: no game frame, no viewer run, no assetspc.xml parse, no undo manager/refund search.


### Job 229B — Anno 117: manual tree painting (Tree Painter) vs Forest work area (subagent 229B)

Date: 2026-12-30. Static only; installed `Anno117.exe`, `tools\dev\anno_research.exe 117 ...`, read-only shipped 117 files extracted to scratch `job229b\ship\`. No repo file edited. Boundary: addresses >= `0x1478ed000` were treated as protected; their bodies were not read/cited as proof (called targets listed at the end as protected/UNKNOWN). Scope: (d) of Job 229 + manual tree-planting ornaments.

## Short answer

Yes — Anno 117 has a player tree-painting build tool in the exe, and it uses exactly the three regional **Forest / Lumberjack tree assets** `27743` "Lumberjack Trees Roman", `27744` "Lumberjack Trees Celtic", `149799` "Lumberjack Trees Egyptian" (the only 3 assets with `Constructable > ConstructionMode = Tree`; all Template `Tree`). It is not an ornament tree. Its build mode object is the 9-case factory's **case 1** (`0x14314e9c0` -> ctor `0x143513000`, 152 B, vtable `0x145741238`, the slot that old notes called "Tree Painter"): brush = dragged rectangle of integer tiles, ellipse (`rx²=0.25·dx²`, `rz²=0.25·dz²`), centre tile always, other tiles kept by the `seed*0xB0BF + (z<<16) + x` mix32 hash `% 100 < PlantPercent` (Forest 80 -> 80 %), then free check `0x142d3ab50`; on commit it queues `0x30432095:0x4BFD541` -> handler `0x144159b30` -> `CWorldManager::BuildTrees 0x142d3ae80`, which re-runs the rule and calls `0x142ccb050(rm,x,z,2)` (growth start `now − D/5`). The per-tile visible tree prop is created earlier by the preview helper `0x143513e80` (render command `0x53`, flags `513 = 0x201`). Balance says `Tree` is `DragOnly` (asset `24782`). Cost entries of all 3 assets are empty (`<Cost><Costs /></Cost>`). **No** `ConstructionCategory/BuildingList` in shipped assets.xml names any of the 3 assets (only region `Trees` + own GUID lines mention them), so how the normal build menu exposes/selects the tree asset is not proven from the shipped files (UI/menu evidence UNKNOWN; the 3 assets carry display `Text/OasisId` lines "romana arboures" (27743) and "Barbara Arbores" (27744, 149799)). No ornament "forest brush" exists; the 144 `OrnamentalBuilding` assets include individual tree/planter ornaments (22 with "Tree" in the name; 36 with tree/palm/olive/cypress/bush/garden/plant words) placed singly as buildings.

Distinct from this, the **Forest work area** fill (woodcutter) is another path: no `PlantPercent`, no hash, no count cap; one tree on every whole tile whose 4 quarter bits are all set and free (old note Job 103/135, re-read key functions today: `0x142ccba20`, `0x142ccb050` mode 1, `0x142ccbfc0`; the trigger/intermediate handlers `0x14ff42a90`, `0x14412d1b0` were not re-read in this pass).

---

## 1. ConstructionMode Tree assets in Anno 117

`anno_research 117 about ConstructionMode` today: `ConstructionMode` is a Choice property with 9 items: Default, Tree, Street, Aqueduct, Wall, Canal, Polygon, Hedge, Sewer; in `assets.xml` 27 elements = Wall 24 (MilitaryWall 22 + MilitaryGate 2) + **Tree 3**; in `templates.xml` 8 (Canal 3, Polygon 2, Aqueduct 1, Hedge 1, Street 1). `datasets.xml` L4860-4885 DataSet `ConstructionMode` Id 302 has GUI Item Ids: Default 0, Tree 5, Street 7, Aqueduct 9, Wall 10, Canal 11, Polygon 12, Hedge 13, Sewer 14. The exe maps the XML string to a **different** enum word in `Constructable+0x10`: table `0x1456a27e0` 9 qwords in order Default=0, **Tree=1**, Street=2, Aqueduct=3, Wall=4, Canal=5, Polygon=6, Hedge=7, Sewer=8 (`0x142bde810`; `[NONE]`/`invalid` -> -1/0xFFFF).

### The 3 assets (PROVEN, assets.xml)

All 3: Template `Tree`, kind Tree, `Prop > VegetationType Tree`, `HerdBlocking PassableWhenSparse`, `Object/AssignDefaultProfile 1`, `Constructable > ConstructionMode Tree`, `Text > OasisId`, `Locked` (empty), `Cost > Costs` **empty**, `Tree > BuildSound 0`. No asset overrides `GrowTime`/`StartScale`, so defaults apply:
- Template `Tree` (`templates.xml` L23752-23767): `GrowTime 1800000` ms (L23766).
- `properties.xml` L2470-2473 `Tree` DefaultValues: `BuildSound 9818759`, `StartScale 0.15` (assets override BuildSound to 0).
- `properties-meta.xml` L14765 same.
- `about Tree`: Tree property holds `GrowTime` (+0x10), `BuildSound` (+0x18), `StartScale` (+0x1c); reader `0x14bae79d0` stores those **[WRONG protected note, refute 2026-12-30: `0x14bae79d0` is >= `0x1478ed000` (protected, 161 B, `about` only, body NOT read/UNKNOWN); the +0x10/+0x18/+0x1c field claim is about-only and not re-read; shipped defaults come from templates/properties]**.

| GUID | Name (assets.xml line) | XML Text/OasisId -> English text | Variations (cfg) | GrowTime | StartScale | BuildSound |
|---|---|---|---|---|---|---|
| 27743 | Lumberjack Trees Roman (L311470-311511, GUID L311473) | OasisId -6914240298806571060 -> "romana arboures" (texts_english L33248-33249) | 4: `tree_maritime_pine_01_a/b/c/d.cfg` (L311479-311488) | 1,800,000 ms (default) | 0.15 (default) | 0 override (default 9818759) |
| 27744 | Lumberjack Trees Celtic (L338598-338639, GUID L338601) | OasisId -6907963825414502724 -> "Barbara Arbores" (texts L96699-96700) | 4: `tree_beech_02_a/b/c/d_soft.cfg` (L338607-338616) | 1,800,000 ms | 0.15 | 0 override |
| 149799 | Lumberjack Trees Egyptian (L1688675-1688731, GUID L1688678) | OasisId -6907963825414502724 -> "Barbara Arbores" | 9: `egypt_smoll_palm_03/04/05/07/09.cfg`, `egypt_palm_b_01..04.cfg` (L1688684-1688708) | 1,800,000 ms | 0.15 | 0 override |

They are the **same assets as the region `Trees > Forest` GUIDs** and the work-area tree assets:
- Region 3225 "Region Roman" `Trees > Forest > GUID 27743`, PlantPercent 80 (L247480-247482); None 100; Meadow 80; Beehive 80; no Prio tags; no Marsh/Embankment entries (L247476-247490).
- Region 6626 "Region Celtic" Forest GUID 27744, PlantPercent 80 (L247861-247863); None 100; Meadow/Beehive 80 (L247857-247871).
- Region 149678 "Region Egyptian" Forest GUID 149799, PlantPercent 80 (L1674136-1674138); None 100; Meadow/Beehive/Marsh 80 (L1674132-1674149); no Embankment.
`grep` in the whole shipped `assets.xml` for 27743/27744/149799 finds only these region GUID rows, each asset's own GUID, and no `ConstructionCategory/BuildingList` reference. `about Tree`: only these 3 assets have Template `Tree` (`<Template>Tree</Template>` count = 3); 329 occurrences of the word Tree in assets.xml are mostly names/props.

### Ornament "tree/forest" items (shipped counts)

- `Template OrnamentalBuilding` assets: **144** total. In-name search: 22 have "Tree" in the Name (HoF Ornament Roman 2x2 Large Tree, Celtic 3x3 Ritual Tree/1x1 Dead Tree, Egyptian 1x1 PalmTree/3x3 Holytree; 6 Roman 1x1 trees Olive/Stout/Lush/Coniferous/Trimmed/Cypress; 6 Roman Planter 1x1 ...Tree; 2 Roman Plaza Tree; 3 Celtic 1x1 Coniferous/Lush/Tall). Broader name search Tree|Forest|Palm|Olive|Cypress|Bush|Garden|Plant gives **36** (adds planter flowers, cDLC02 Plant_Arrangement 01-06 etc).
- None has `ConstructionMode Tree` (only the 3 Tree-kind assets do); they are single placed ornaments (1x1/2x2/3x3), not a paint brush or forest mix. Ornament categories include "Global Ornaments Subcategory Base Foliage" (assets.xml L1466594) and per-region ornament categories (contents not enumerated here).
- Text "Tree Planter" exists twice in texts_english (L28018 LineId -6914769252226106613, L149055 LineId -6902787979101404085), but no reference in extracted assets/templates/properties/datasets/balancing and `117 text "Tree Planter"` found no code use -> UNKNOWN/unused text (not proof of a menu label).

### Build menu / cost / brush

- **Brush mode**: **`balancing.xml` L194-218** holds the entries (Default DragOnly, Street Hybrid, Move DragOnly, **Tree DragOnly** at L204, ConstructionItem DragOnly, Railway Hybrid, Fields Hybrid, Streets Hybrid); shipped `assets.xml` asset 24782 L1412775-1412785 has only Default/Streets/Fields (no Tree/Move/ConstructionItem/Railway/Street entry) — cite balancing.xml for Tree = DragOnly. So dragging defines the area (not a radius constant); no fixed brush radius found in the tool code.
- **Cost**: each of the 3 tree assets has `<Cost><Costs /></Cost>` empty; no cost items -> zero/empty cost (INFERRED free; UI display not observed). Code path: commit calls `0x143150510(tool+0x10, &s_f8)` (build-cost label/preview helper; body not read) at `0x143513c60`; command handler pushes payload and `BuildTrees` calls protected `0x14f8e6e10` and `0x1434f07a0` (`CBuildCost::Pay`, below boundary, checked) — cost items vector empty for these assets, so nothing to charge.
- **Menu listing**: not found in shipped data (`ConstructionCategory` count 98; none names 27743/27744/149799). Whether the game shows these named assets in a special region-generated button or not is UNKNOWN from static files; the factory and tool exist and work for any `Constructable+0x10 == 1` asset.

---

## 2. Tree Painter code (all addresses below boundary unless marked protected)

### Tool class, factory, initialisation

- **Factory `0x14314e9c0`** (1056 B, called by manager slot 43 `0x14314e990`, and called at `0x14314ea75`): switches on `i16 arg4` (`arg4 >u 8` -> no object); cases 0..8. Case 0 Default 832 B (`0x1434fb090`, vt `0x145740910`); **case 1 = Tree: alloc 152 B, ctor `0x143513000(r2, arg3=selected asset GUID)`, vt `0x145741238`**; cases 2-5/7/8 mesh-graph tools 1400/1408 B; case 6 polygon/field 392 B. Finds again: `0x14314ea61` case 1, call `0x14314ea75`, `0x145741238` stored in ctor `0x143513027`.
- **Ctor `0x143513000`** (308 B): calls base init `0x14f980060(arg1)` (protected >= `0x1478ed000`, 256 B, body NOT read/UNKNOWN; call site `0x14351301a`), sets vt `0x145741238`; zeros `b+0x40` (drag active), `q+0x44/+0x48` (start tile x,z ints), `w+0x4c = 0xFFFF` (FreeAreaType row = none), `i+0x50 = 0` (PlantPercent), `b+0x54 = 0`, `i+0x58 = 0x1F` (preview map capacity), preview hash map at `+0x58` (sentinel `+0x60`, 16 buckets `+0x70..+0x80` each 8 B, mask `+0x88 = 7`, capacity `+0x90 = 8`, count `+0x68`), `b+0x2b = 1`; calls `0x143513450(arg1, arg2 assetGUID)`. Finds: `q[arg1]=0x145741238`, immediates `0xFFFF`, `0x1F`, `0x7`, `0x8`, call at `0x143513116`.
- **Asset->region tree row init `0x143513450`** (188 B, vt slot at `0x1457412c0`): gets world/region config; loops 6 region `Trees` rows, stride 12, comparing `i[cfg + row*12 + 0xDC] == assetGUID`; if found sets `w[tool+0x4c] = row (0..5)`, `i[tool+0x50] = i[cfg + row*12 + 0xE4]` (expression `(row + (row+0x13)*2 + 0x13)*4 = row*12 + 0xE4`), `i[tool+8]=GUID`; calls `0x14f8e5c20(q[tool+0x10])` (protected >= boundary, body NOT read) to refresh cost; if GUID 0 calls `0x143513510` clear previews. Finds: loop `< 6` at `0x1435134c7`, loads at `0x1435134c0`, stores `0x1435134cb`, `0x1435134e6`, `0x1435134ed`.
  - Row layout PROVEN today from this and `BuildTrees`: GUID +0xDC, Prio +0xE0 (old note, not needed here), PlantPercent +0xE4, stride 12, count 6 (loop `<6`). Enum row order (old note 2026-12-29: 0 None, 1 Forest, 2 Meadow, 3 Beehive, 4 Marsh, 5 Embankment) not re-resolved today; Forest row index 1 verified indirectly by `0x142ccba20` reading `cfg+0xE8` (`0xDC+12`) for Forest.
  - For the 3 shipped assets: Roman 27743 -> row Forest (1), PlantPercent 80; Celtic 27744 -> Forest 80; Egyptian 149799 -> Forest 80. So `painter+0x50 = 80`, `painter+0x4c = 1`.
- **Vtable `0x145741238`** (47 slots; slot 9 at `0x145741280`; named by `0x143513000`/`0x143513140`; 122 similar tables = build-tool classes). Key slots read today: +0 `0x143513140` dtor; +0x28 `0x1435132d0`; +0x50 `0x1435131a0`; +0x88 `0x143513450`; +0xa8 `0x1435135d0`; +0x160 `0x1435135c0`.
- **Hover slot `0x1435131a0`** (289 B): if arg2!=0 computes cursor ground/tile via `0x140a9b6c0`, `0x140f57bb0`, ground `0x142d26880` (tag `0x145741b80`), then calls `0x143513790(tool, 0, &pos)` at `0x1435132b1` (preview only).
- **Event/mouse slot `0x1435135d0`** (447 B, vt +0xa8): calls validity `0x143515850(tool, cursor)` (checks session +0x190/+0x1a0 build area, `0x14316d6f0`), handles event arg3: codes 1/2/3/4 and arg4 (mouse button/phase). On drag start (arg3 1 or 3 with arg4=0) sets `b[tool+0x40]=1`, stores start tile `int(f[arg2])`,`int(f[arg2+8])` in `i[tool+0x44/+0x48]` (`0x1435136ca..6e4`); on release/drag end (`arg3==2, arg4==0` or code path at `0x143513664`) calls **`0x143513790(tool, 1, cursor)`** (commit flag=1); clears tool state via `0x143513510`/`0x143513510`-like on some branches (`0x143513689`). Uses BuildModeBalancing 24782 only in the 0x143513722 tail (cursor/hybrid helper via protected calls). Finds: call `0x143513664`, field `+0x40/+0x44/+0x48`, `arg1+0x54`.

### Per-tile preview prop `0x143513e80` (1448 B)

Called only from `0x143513790` (three call sites: `0x1435139a4` for stale preview records; `0x143513b75 0x143513e80(arg1,&s_108,u8(r5),u8(r5))` for every kept tile with arg3=arg4=free (0 for failed tiles too, not only free=1); `0x143513bdf` passes arg3=1,arg4=0 (`45 33 c9 41 b0 01` bytes at `0x143513bd4`) for failed list only when count==0 — in `0x143513e80` this can CREATE a state-0 preview record+prop if arg3!=0 and no record exists, not merely clear). It:
1. Requires RegrowManager `0x142cc7bb0()` and world `0x140472030()`; gets tile render area id via `0x142eb2480` or protected `0x14e965c80`; picks bucket/tile in tool preview map `0x143570f00(tool+0x58,&rec,&tile)`.
2. If record for tile exists (refute F5 corrected): compare `b[rec+0x1d]` with arg4 (state); if **not equal** → call protected `0x14a25b8d0(q[0x14746f878], areaId, rec->renderId, 0)` at `0x143513f8d` (cmd 126 remove), unlink record, free it (`0x14072bba0` at `0x143513ffd`), return (does NOT call `0x14a2685b0`). If equal → compare `b[rec+0x1c]` with arg3; if differs: arg3!=0 calls protected `0x14a2685b0(q[0x14746f878], areaId s_118, rec->renderId, 0, 64)` at `0x143514030` (arg3==0 calls same with `64, 64` at `0x143514044`), then `b[rec+0x1c]=arg3`. Second arg is area id `s_118`, not session (bodies not read).
3. If no record and arg3 != 0: gets tree asset from `i[tool+8]` via `0x14272f5e0` (variations vector, must be non-empty); variation index = RNG helper protected `0x1482f3710(q[0x142d09730()+0x50], 0, (end-start)/8 - 1)` at `0x1435140eb`; jitter `px = x + 0.1 + frac(int32(x*z)*0.1234)*0.8`, `pz = z + 0.1 + frac(int32(x*z)*0.4321)*0.8` (`0x143514191..1435141a3`, constants `0x1463238f4` 0.1, `0x146323920` 0.1234, `0x146323aa0` 0.4321, `0x146323be0` 0.8); ground height `0x142d26880(world,&out,&pos,0x145741b80,0)` (if valid use y else 0); yaw `a = 0x140458ad0(rng, 0, 6.28318548)` (0..2π; `0x1463242b8`), half `sin/cos` -> quaternion `(0, -sin(a/2), 0, cos(a/2))`; scale `f16 = 0x140458ad0(rng, 0.75, 1.0)` (`0.75` at `0x146323bbc`) stored s_dc/s_d8/s_d4; transform flags `s_c0=0x10000000`, s_cc = arg4==0 ? -0x10000 : -1. Creates 0x20 B preview record (`0x143570f00`), assigns render id `0x148221270(q[session+0x50])` (protected, body not read), sets `b[rec+0x1c]=1`, `b[rec+0x1d]=arg4+? t6=arg4`; then **`0x1422d1a50(session, renderId, flags=513, propId=i[rec+0x18], variation path, &transform, areaId v4, 1)`** at `0x1435143f5` (render command 0x53 with flags `0x201`, layer 1). Finds: constants, calls `0x140458ad0`, `0x1422d1a50`, `0x143570f00`; bytes not dumped this pass.

### Tool update: preview loop + commit `0x143513790` (1762 B)

Inputs: tool, arg2 = commit flag (0 hover preview, 1 commit from `0x1435135d0`), arg3 = pointer to ground/cursor coords (float x at +0, float z at +8; also ints/area from world). Flow today (short/bytes):
1. Checks world `0x140472030`, build grid `0x140b257a0`, RegrowManager `0x142cc7bb0`, region/tile record `0x1432e4740(world+0x78)` (must have `i[r4+0x28]==i[session+0x74]`).
2. Start tile: current tile `int(f[arg3])`, `int(f[arg3+8])`; if drag start not set (`b[tool+0x40]==0`) stores it in `q[tool+0x44]` (x,z ints). Rect:
   - `x0 = min(int(cursorX), startX)`, `z0 = min(int(cursorZ), startZ)`,
   - `x1 = max(startX, int(cursorX)) + 1`, `z1 = max(startZ, int(cursorZ)) + 1` (width/height >= 1 tile; single click -> 1×1 tile at start/click).
   - `cx=(x0+x1)/2`, `cz=(z0+z1)/2` integer; `rx² = 0.25*(x1-x0)²`, `rz² = 0.25*(z1-z0)²` (`0.25` constant `0x1463239d4`).
3. First loops the existing preview map records (`q[tool+0x58]`): for records outside the new rect or failing tile test, calls `0x143513e80(tool, tile, 0, rec->+0x1d)` at `0x1435139a4` (clears/hides).
4. Main loop `x = x0..x1-1`, `z = z0..z1-1` (integer; 1 tile = 1 world unit):
   - ellipse test: skip if `(x-cx)²/rx² + (z-cz)²/rz² > 1` (`0x143513acc`; constants as above; float division; boundary <=1 kept).
   - **centre tile** `(x==cx && z==cz)` bypasses the hash (`0x143513ad5/ada`).
   - if not centre: `if PlantPercent >= 100` plant always (`0x143513ae0 41 83 F9 64 73 53`); else mix32 hash of tile (below); keep iff `hash %u 100 < PlantPercent` (`0x143513b37`).
   - free check `0x142d3ab50(world=0x140b257a0(), x, z, u16 areaId = w[s_f8+0x24], &ctx)` at `0x143513b55`; `ctx` built by `0x1433a3d60(world+0xc0)`.
   - if free: `0x143513e80(tool,&tile,1,1)` and `count++` (v50/v60/v61); if not free and `count==0` pushes first failed candidate into list for red marker (`0x1403f3f60`).
5. After loop, for failed list calls `0x143513e80(tool, tile, 1, 0)` (`0x143513bdf`); then updates build-mode cost/preview: `0x14f8e5c20(session)` (protected, body not read), `0x14f8e6e10(session, assetGUID, ...)` (protected), `0x1434efb10(session, w[s_f8+0x24], 8)` etc. (cost context; body of helpers not read).
6. If commit (`arg2`/home_10 != 0) AND count != 0 AND cost check (protected result r6) passes:
   - `0x143150510(session,&s_f8)` cost label helper (`0x143513c60`);
   - queues event: `0x143d1bff0(r7+0x68, 0x30432095, 0x4bfd541)` at `0x143513c85`, `0x143d1be00(r7+0x68)` at `0x143513c8d`;
   - pushes payload via `0x148132bf0(queue, stream, &value, size)` (below boundary? 0x148132bf0 is >= 0x1478ed000 -> protected! We only know call sites and args from the calling function; treat 0x148132bf0 as protected call target/UNKNOWN, payload order inferred from handler below): `u16 FreeAreaType (w[tool+0x4c])`, `u32 count`, `u16 areaId (w[s_f8+0x24])`, four `i32` in order `z0, x0, z1, x1`.
   - sets stream length: `i[q[queue+0x78]+q[queue+0x70]] = q[queue+0x70]+8 - ...` at `0x143513d95`; calls `0x143513510(tool)` to remove all preview props (`cmd 126` via `0x14a25b8d0`, protected call) and clear map.
- Hash formula PROVEN from bytes `0x142d3b320..384` (BuildTrees) and `0x143513ae0..` (preview), identical:
  ```
  seed = i[q[q[0x14746ed10]-8 + 0x50] + 0x18]        // int32, global 0x14746ed10; name UNKNOWN (same in both)
  h0 = seed*0xB0BF + ((uint32(z) << 16) + uint32(x))  // all 32-bit wrapping; x low, z high
  h1 = h0 + ~(h0 << 15)
  h2 = ((h1 >> 10) ^ h1) * 9
  h3 = (h2 >> 6) ^ h2
  h4 = h3 + ~(h3 << 11)
  h5 = (h4 >> 16) ^ h4
  r  = h5 %u 100                                     // 0..99
  keep iff r < PlantPercent (unsigned)
  ```
  Bytes: `0x142d3b320 75 05 41 3b fd ... 41 83 f9 64 73 54 8b c7 c1 e0 10 41 69 d2 bf b0 00 00 41 03 c6 03 d0 8b ca c1 e1 0f f7 d1 03 ca ... 8d 04 c0 ... 41 c1 e8 10 44 33 c1 b8 1f 85 eb 51 41 f7 e0 c1 ea 05 6b c2 64 44 2b c0 45 3b c1 73 48`; preview `0x143513ae0 41 83 f9 64 73 53 8b c7 c1 e0 10 41 69 d2 bf b0 00 00 03 c6 03 d0 ...`. Seed reads at `0x142d3b280/28e` and `0x143513a3b/a51`. Finds again: `41 69 d2 bf b0 00 00`, `b8 1f 85 eb 51`, `41 83 f9 64`, `0x142d3b280`.
- Formula ranges: cx,cz,x,z ints; rx²,rz² >0 for width/height >=1; ellipse value in [0, ...]; hash uniform 0..99; PlantPercent shipped 80 -> ~80 % of non-centre ellipse tiles; centre always; accepted count = free tiles among kept (capped by commit count in BuildTrees).

### Handler `0x144159b30` -> `CWorldManager::BuildTrees 0x142d3ae80`

- **Handler `0x144159b30`** (818 B, called from command dispatcher `0x143d1ded0` at `0x143d1e97c`; event `0x30432095:0x4BFD541`):
  reads payload sequentially: object/player ids from session fallback (`+0x1a0`, `+0x198`, `+0x1c0`), then at `0x144159d10` `u16 FreeAreaType` (arg2), `u32 count` (arg3), `u16 areaId` (arg4), `i32 z0,x0,z1,x1`; reorders to rect `s_78 = {x0,z0,x1,z1}` (stored order in short `(t16,t15,f[+0xc],t17)` = x0=t16, z0=t15, x1=fourth, z1=t17); resolves world via `0x140b257a0()`; calls **`0x142d3ae80(world, FreeAreaType, count, areaId, &rect)`** at `0x144159daf`. Also `0x142d47820(&s_68, areaId, 0)` and session area tracking. Finds: call `0x144159daf`; payload offsets `+8/+0x18..1b`; matches old note; dispatcher match bytes not re-dumped this pass.
- **`CWorldManager::BuildTrees 0x142d3ae80`** (1803 B; names: `0x1456d8338` `rdgs::CWorldManager::BuildTrees`, file `WorldManager.cpp`, string "building trees, size: {}". Called at `0x144159daf`):
  1. Gets RegrowManager `0x142cc7bb0()`; region config from `arg1.vt47()` -> protected `0x14defa820` (body NOT read/UNKNOWN; called at `0x142d3b06b`) -> asset manager `[0x14746f648]` -> protected `0x14c702240`. Reads row `arg2` (i16): `GUID = i[cfg + arg2*12 + 0xDC]` (`0x142d3b099` load `8B BC 88 DC 00 00 00`), `PlantPercent = i[cfg + arg2*12 + 0xE4]` (`0x142d3b0a4`). If missing: GUID 0, PlantPercent 0.
  2. Validates build asset/context via asset 142880/protected `0x1429ffc10` (`+0x2c` etc); calls protected `0x14f8e6e10(&ctx, treeGUID, count, areaId, 0, 1.0f)` at `0x142d3b12f`; `0x1434f0690`/`0x1434f07a0` (`CBuildCost::Pay`) cost cycle; `0x142d4aaa0(arg1+0xc8, rect)` copies rect; `0x1433a3d60(arg1+0xc0,&s_268)` builds occupancy ctx.
  3. `seed = i[q[q[0x14746ed10]-8+0x50]+0x18]` (`0x142d3b280/28e`).
  4. Loops `x = rect.x0..x1-1` (inner; `i[arg5]..i[arg5+8]`), `z = rect.z0..z1-1` (outer; `i[arg5+4]..i[arg5+0xc]`); integer centre `cx=(x0+x1)/2`, `cz=(z0+z1)/2`, `rx²=0.25*(x1-x0)²`, `rz²=0.25*(z1-z0)²`. For each tile: ellipse skip if `(x-cx)²/rx²+(z-cz)²/rz² > 1` (`0x142d3b30a`); centre bypass; `PlantPercent>=100` or hash `%u 100 < PlantPercent`; free check `0x142d3ab50(arg1, x, z, u16 areaId, &ctx)` (`0x142d3b3a0`); if free and `planted < count` calls **`0x142ccb050(rm, x, z, 2)`** at `0x142d3b3c2`; increments planted regardless after first free? (v46 = v24+1 when free check passes; loop stops planting when v24>=arg3). No fixed cap other than arg3; no spawn `0x142ccba20` call in BuildTrees.
  5. After loop: `0x142d47820(&s_280, areaId, 0)`; if session+0x1f0 and world+0x108 exist calls `0x1424395a0(session+0x1f0+0xd8 +0x60, rect)` (tile/polygon manager rect handling, body not read); if planted>0 and `i[treeAsset+0x18] != 0` (Tree property BuildSound at +0x18) calls `0x142ff7d00(q[0x14746ed58]-8, BuildSound, (float((x0+x1)/2)+0.5, float((z0+z1)/2)+0.5))` at `0x142d3b4b0` (plays build sound at rect centre); all 3 assets set BuildSound 0 so this is skipped (`0x142d3b466 if i[s_288+0x18]==0 skip`). Sets session area fields, cost preview cleanup.
  - Finds again: hash bytes at `0x142d3b332..384`, `0x142d3b099/0a4`, call `0x142d3b3a0`, call `0x142d3b3c2`, `0x142d3b466`, call `0x142d3b4b0`.

### Free-tile check `0x142d3ab50(world, x, z, u16 areaId, &ctx)` (773 B)

Called from preview `0x143513b55` and BuildTrees `0x142d3b3a0`. It returns 1 iff all tests pass:
1. requires world `0x140472030()` and RegrowManager `0x142cc7bb0()` non-null (else 0).
2. resolves tile area id with `0x142d47820(&s_48, u16(arg4), 0)`; reads u16 area id at tile from world grid `arg1+0xa8` (chunked 16×16 tiles: row `q[arg1+0xa8] + ((x>>4)+(z>>4)*stride)*16`, value `word[+8] + ((z&15)*16+(x&15))*2` or inline word when chunk 0; bounds `i[arg1+0x98]` width, `i[arg1+0xa0]` height; out of bounds -> 0). **Blocks if tile area id `u16(v2) != u16(areaId)`** (`0x142d3ac2d`).
3. `r3 = 0x1432e4970(&s_58, x, z)` (tile info: checks 0x142cf29c0/0x142cf2b70, 0x142c9cd30/0x14318a5b0, region asset config; not decoded to end). **Blocks if `(b[r3] & 1) == 0`** (`0x142d3ac45`). Meaning of bit 0 UNKNOWN (likely tile/land validity).
4. `r4 = 0x142d384d0(arg1, x, z)`: checks world+0x78 grid (width +8, height +0xc, stride +0x10, bitmap +0x18; returns 1 out of bounds or if bit is 0; returns 0 if bit is 1). **Blocks if r4 != 0** (`0x142d3ac5a`), i.e. requires bit set in world+0x78 grid. What this grid is = UNKNOWN (terrain/land/road? not proven).
5. if `v1 = q[session+0x1f0] ? q[+0x58] : 0` non-zero: calls `0x143090060(v1, &out, &tile)` (`0x142d3ac7a`), which looks up four 16-bit blocking-profile words from the tile blocking grid (arg1+0x98; loop 0x145706488..48b; `0x143532810` profile lookup) and **blocks if `(OR of returned words & 5) != 0`** (`0x142d3ac92`; bits 0 and 2 of profile mask; exact meanings of bits 0/2 = UNKNOWN, likely blockers/streets/water quarters).
6. checks world/object occupancy grid `arg1+0x88`: if present (`q[arg1+0x88]+0x18 != 0`), bounds vs `+8/+0xc` and **blocks if bit `(x>>5)+z*stride` at `x&31` is set** (`0x142d3ad53`). What object this grid holds = UNKNOWN (buildings/streets/props occupancy; not decoded).
7. asks RegrowManager tree bitmap `rm+0xa8`: reads bit at rounded tile `(int(x+0.5), int(z+0.5))` (width `rm+0x98`, height `rm+0x9c`, stride `rm+0xa0`, words at `rm+0xa8`) — **blocks if set** (`0x142d3ad53`). Then `0x142d6a980(rm+0xb0, &(rounded tile))` — **blocks if PlantedTrees hash/set contains tile** (`0x142d3ad75`).
8. loop over object list at `ctx+0x40` (`q[q[ctx+0x40]] .. q[q[ctx+0x40]+8]`): for each entry `r6 = entry.vt2(entry, 338, true)` (component id 338 query), if non-null calls `0x1436fbf40(r6, &(unrounded tile x,z))`; **blocks if nonzero** (`0x142d3adbe..c7`). What component 338 / `0x1436fbf40` test is = UNKNOWN (likely building/footprint overlap; not decoded).
9. if all pass updates session area tracking via `0x142d47820` stack result and returns 1 (`0x142d3add8..ae54`).
Finds: start bytes `48 89 5c 24 08 48 89 6c 24 10 48 89 74 24 18 57 41 54 41 55 41 56 41 57` (`0x142d3ab50`); calls `0x142d47820`, `0x1432e4970` (`0x142d3ac3d`), `0x142d384d0` (`0x142d3ac53`), `0x143090060` (`0x142d3ac7a`), `0x142d6a980` (`0x142d3ad6e`), `0x1436fbf40` (`0x142d3adbe`), constant 0.5 `0x146323af0`. **ENTIRELY UNKNOWN parts:** exact semantics of world+0x78 grid, world+0x88 grid, tile-info bit 0, profile-mask bits 0/2, component 338 / `0x1436fbf40`; no explicit water/slope test was identified beyond these grids; slope/terrain height check not found in `0x142d3ab50`.

### Growth record `0x142ccb050(rm, x, z, mode)` and tree creation `0x142ccba20`

- **`0x142ccb050`** (838 B; callers: `0x142ccbfc0` cut mode 0, `0x142d3ae80` Tree Painter mode 2 at `0x142d3b3c2`, `0x1434d12d0`/`0x1434dc150` mode 1, `0x14412d1b0` forest fill mode 1):
  - Accepts tile only if it is in TreeMap `rm+0xa8` bit (bounds `rm+0x98/0x9c` stride `rm+0x9c`? code uses `i[rm+0x98]`, `i[rm+0x9c]`, `i[rm+0xa0]`) OR in PlantedTrees `rm+0xb0` (`0x142d6a980`); else returns 0 (`0x142ccb387`). Requires `q[rm+0xf8]` (GrowTime) != 0 and world `0x140472030()` non-null.
  - `now`: if session object at `q[q:thread[0x88]+0x1c0]` kind `i[+0x2c]` is 8 (also 5/6 in some sites) -> `q[+0x618]`, else `q[[0x1472e6600]+0x98] + 100` ms (`0x142ccb292..301`).
  - `D = q[rm+0xf8]` (GrowTime ms, from region Trees[Forest] asset Tree+0x10; default 0 not set by this function). Mode: 0 (cut, `0x142ccbfc0`) `start = now`; 1 (fresh Forest fill, `0x14412d1b0`/others) `start = now - D/5 - 100` (magic `/5` bytes `48 B8 67 66 66 66 66 66 66 66` at `0x142ccb33a`, `add rbx,-0x64` `48 83 C3 9C` at `0x142ccb35b`); **2 (Tree Painter) `start = now - D/5`** (`0x142ccb317 74 28 83 fe 01 ...`; bytes `0x142ccb310 74 28 83 fe 01 75 60 48 b8 67 66 66 66 66 66 66 66 48 f7 af f8 00 00 00 48 d1 fa 48 8b c2 48 c1 e8 3f 48 03 d0 48 2b da eb 25 ...`).
  - Mode 1 only also posts render cmds: protected call `0x14a2a1800` (cmd 177, payload `{4, x+0.5,z+0.5, scale m}` per old note; body protected) at `0x142ccb217` and `0x1422d6c90(session, area, {x,z,x+1,z+1}, 4, 5, 4)` (cmd 173 byte 5) at `0x142ccb284`. Mode 2 and 0 post nothing.
  - Inserts node into map `rm+0x50` keyed tile via `0x142d777f0(rm+0x50, &x, &zPair)` at `0x142ccb367`, writes `q[node+0x18] = start` (`0x142ccb373 48 89 59 18`).
  - Tree Painter effect: start is backdated `D/5 = 1,800,000/5 = 360,000 ms`; record ends at `now + 4D/5 = now + 1,440,000 ms`; at plant the game's growth scale `m + (now-start)*(1-m)/D = 0.15 + 0.2*0.85 = 0.32`; when record ends scale 1.0. (The preview prop was created with random scale 0.75..1 in `0x143513e80`; relation between that model scale and the growth record/formula is UNKNOWN; the old note's visible growth ramp applies to cmd 177/173 and prop helper, not re-read today.)
  - **Important gap:** `0x142ccb050` requires the tile already in TreeMap or PlantedTrees, but `BuildTrees` does not call `0x142ccba20` and does not insert into those maps in its own body. The actual creation of painted trees' game-side tile records and the map insertion call are **UNKNOWN** in this pass (possibly via protected `0x148132bf0`/`0x14f8e6e10`/target-mode work inside `0x1434f07a0`, not traced; do not assume). Preview prop creation is via `0x143513e80` cmd 0x53 flags 0x201 and is deleted on commit (`0x143513510` cmd 126). **[WRONG for the brush, 2026-12-30 (checks): mode 2 is never reached from `BuildTrees`, the brush plants nothing in Anno 117; see the marks at the head of Job 229 in cloth-and-plants.md]**
- **`0x142ccba20(rm,x,z,arg4)`** (1438 B, work-area/restore tree spawn; callers only `0x142ccce90` restore `0x142ccd0ed` and `0x14412d1b0` forest fill `0x14412d4bb`; **not called by Tree Painter**):
  - reads region config from `q[rm+0x40]` -> protected `0x14defa820` (body NOT read/UNKNOWN; called at `0x142ccbab3`) -> protected `0x14c702240`; loads `i[cfg+0xE8]` = `Trees[1].GUID` (Forest: 27743/27744/149799) at `0x142ccbae0 8B 90 E8 00 00 00`; asset variations via `0x1429fa990`; variation `0x1482f3710(q[0x142d09730()+0x50], 0, N-1)` (protected helper body not read) at `0x142ccbb72`; jitter `px=x+0.1+frac(int32(x*z)*0.1234)*0.8`, `pz=z+0.1+frac(int32(x*z)*0.4321)*0.8` (`0x142ccbb7d..bbf4`); ground height `0x142d26880(...,0x1456d557c,0)` (`0x142ccbc24`, tag "Path"? bytes tag `0x1456d557c`); yaw uniform 0..2π via `0x140458ad0(rng,0,6.28318548)` (`0x142ccbc5f`, constant `0x1463242b8`), quaternion `(0,-sin(a/2),0,cos(a/2))`; scale: if `0x142ccc8f0` still-growing (`now < start+D`, with `now` same rule) then `S = m + (now-start)*(1-m)/D`; else if `arg4!=0` then `S=1.0`; else `S=m` (m=`f[rm+0x100]` StartScale, 0.15 default); flags `(v4*32)|0x341` where v4=1 if still growing OR arg4==0 (`0x142ccbf01..05`), so 0x361 fresh/arg4=0, 0x341 restore arg4=1; creates render command 0x53 via `0x1422d1a50(world, sessionId, flags, propId, variationPath, &transform, areaId, 21)` at `0x142ccbf3f`; does not itself write TileMap/PlantedTrees (caller `0x14412d1b0` inserts `PlantedTrees` via `0x142ca56c0(rm+0xb0)` at `0x14412d4dd` before `0x142ccb050(...,1)`). Finds: `8B 90 E8 00 00 00`, constants 0x1463238f4/920/aa0/be0, `6.28318548` `0x1463242b8`, call `0x1422d1a50`, store flags `41 81 C8 41 03 00 00`.
- **`0x142ccc8f0(rm,x,z)`** (277 B): "still growing": looks up GrowingMap `rm+0x50` node at `(x,z)` (hash map helper `0x142ca4fd0`); if none returns 0; `now` same session rule; returns 1 iff `now < node.start + q[rm+0xf8]` (i.e. `now < start+D`; equality returns 0); `0x142ccc9cb 48 3B C2`, add `[rsi+0F8h]`. Confirms old note.
- **`0x142ccbfc0(rm,x,z)`** (692 B, cut): returns 0 if world null; requires tree in TreeMap `rm+0xa8` bit OR PlantedTrees `rm+0xb0` contains (`0x142ccbff6..046`); requires `0x142ccc8f0` == 0 (not growing, `0x142ccc05b`); posts cmd 173 byte 4 on 1×1 tile rect via `0x1422d6c90(..., 4, 4)` at `0x142ccc136` (fall animation; body of renderer not read here); computes tree position override `0x142cccab0` or jitter (same 0.1234/0.4321 formula) `0x142ccc1fd`; spawns stump `0x142ccc280` (asset 99373 per old note `BA 2D 84 01 00` at `0x142ccc2b1`; not re-dumped here); stores stump record in `rm+0x1d0` via `0x142d77100`; calls `0x142ccb050(rm,x,z,0)` `start=now` at `0x142ccc24f`. **Cut does not check FreeAreaType or whether tree came from painter** — any tile in TreeMap or PlantedTrees that is not still growing returns 1. If painted trees are entered into TreeMap/PlantedTrees (map insertion UNKNOWN above), a woodcutter's state 3 calls `0x142ccbfc0` and would cut them; if they are only in GrowingMap `rm+0x50`, `0x142ccbfc0` rejects at the map test. So "can painter trees be cut" = **INFERRED yes if the unproven map insertion puts them in rm+0xa8/rm+0xb0; otherwise no; UNKNOWN pending map insertion**.
- **Tick/growth update:** `0x142ccc6f0`->protected `0x14d4cbaa0` slot 51, `0x142d6e050` (stump->young at `start+D/5`, node free at `start+D`) per old Job 135 notes, **not re-read today**; visible growth ramp old Job 150 in prop helper `0x1424608e0`/`0x142458310`, not re-read today (below boundary, outside this pass). No new tick decode here.
- **Save/restore:** 117 `CRegrowManager` maps as above: GrowingMap `rm+0x50` nodes {x +0x10, z +0x14, start i64 +0x18}; TreeMap bitset `rm+0xa8` (w +0x98,h +0x9c,stride +0xa0); PlantedTrees hash/set `rm+0xb0` (`0x142d6a980` contains, `0x142ca56c0` insert); TreeStumps map `rm+0x1d0`; GrowTime `rm+0xf8`, StartScale `rm+0x100`. 117 island save/load serializer tags were **not read today**; restore function `0x142ccce90` (old Job 135) not re-read today -> format/proof of painter trees in saves UNKNOWN (only that painted tile growth uses mask mode 2 and `0x142ccb050` accepts it once in maps).

---

## 3. Forest work area vs Tree Painter (distinct)

| | Forest work area (woodcutter) | Tree Painter (player) |
|---|---|---|
| Trigger | FreeAreaProductivity recalc protected `0x14ff42a90` (>= `0x1478ed000`, body NOT read/UNKNOWN) for FreeAreaType 1 Forest (`comp+0x7d` etc.) -> event `0x1E678385:0x0F68E86E` -> `0x14412d1b0` (old Job 103/135; not re-read this pass) | Build mode ConstructionMode Tree (enum 1) -> factory `0x14314e9c0` case 1 -> tool `0x143513000`; drag + release -> `0x143513790` commit -> `0x30432095:0x4BFD541` -> `0x144159b30` -> `0x142d3ae80` |
| Tiles | every whole tile whose 4 quarters are in area and free (`0x14372b0b0`), no PlantPercent, no hash, no count cap; skips if already tree/planted | dragged rect tiles inside ellipse; centre always; others by mix32 hash `%100 < PlantPercent` (Forest 80); free check `0x142d3ab50`; count = accepted free tiles from preview; no fixed cap found |
| Tree asset | Region `Trees[1]` Forest GUID (`cfg+0xE8`: 27743/27744/149799) | same region Forest GUID of selected asset (27743/27744/149799; `tool+0x4c=1`, PlantPercent 80) |
| Growth | `0x142ccb050(...,1)` start `now-D/5-100` | `0x142ccb050(...,2)` start `now-D/5` |
| Spawn | `0x142ccba20` + PlantedTrees insert `0x142ca56c0(rm+0xb0)` + cmd 0x53 layer 21 (`0x1422d1a50`) | preview helper `0x143513e80` cmd 0x53 flags 513 layer 1; maps insertion UNKNOWN; preview props cleared on commit |
| Cut | `0x142ccbfc0` (TreeMap/PlantedTrees, not growing), stump 99373, mode 0 | same cut function accepts any map tile; painter map entry UNKNOWN |

Old-note re-read status:
- `docs/shared/fixes/animation-and-feedback.md` L796-820 = **Anno 1800** section (Tropical Forest 502339 etc., 1800 addresses 0x140b4.../0x140298...), not 117; not re-read for 117, superseded for 117 by this answer.
- L943-968 (117 Tree Painter): **confirmed 2026-12-30** except: (a) free check `0x142d3ab50` 4th argument is **u16 areaId, NOT treeGUID** — WRONG old wording; (b) "preview 0x143513790" is really the tool update that both previews (`arg2=0` from `0x1435131a0`) and commits (`arg2=1` from `0x1435135d0` at `0x143513664`); `0x143513e80` is the per-tile preview prop helper; (c) hash is `seed*0xB0BF + (z<<16) + x` (x low, z high) confirmed by bytes 0x142d3b332/337 (`8b c7 c1 e0 10`, `41 69 d2 bf b0 00 00`); (d) commit command `0x30432095:0x4BFD541` sent at `0x143513c85`, `0x144159b30` calls `0x142d3ae80` confirmed; (e) seed `i[q[q[0x14746ed10]-8+0x50]+0x18]` confirmed; (f) `painter+0x50` PlantPercent store confirmed at 0x1435134e6; third variation chooser 0x14337eab0 not re-read.
- L1016-1035 (117 region Trees + `0x142ccba20`): offsets 6 rows, stride 12, GUID +0xDC, PlantPercent +0xE4, Forest +0xE8, forest GUID 27743/27744/149799, PlantPercent 80, tree assets 4/4/9 variations, jitter, yaw 0..2π, variation protected helper, quaternion: **confirmed 2026-12-30** for all below-boundary parts; enum row order None/Forest/Meadow/Beehive/Marsh/Embankment not re-resolved today; protected RNG body not re-read.
- L1565-1580 (117 shipped data + Job 150 corrections): 27743/27744/149799 asset lines, 4/4/9 variations, Template Tree GrowTime 1800000 (templates L23766), StartScale 0.15, BuildSound default 9818759, asset BuildSound 0 overrides: **confirmed 2026-12-30**; stump 99373 line/variations and Job 150 visible growth/fall formula not re-read today; cmd177 handler `0x14a366210` is protected >= boundary (body UNKNOWN).
- `ANNO117-OBJECT-CONDITION-BITS.md` section 1445-1545/1576 (Forest work area): re-read today only `0x142ccba20`, `0x142ccb050` modes 0/1/2, `0x142ccc8f0`, `0x142ccbfc0`; confirmed those formulas; `0x14ff42a90`, `0x14412d1b0`, `0x14372b0b0`, `0x142d6e050`, serializer/restore not re-read this pass.

---

## Address / byte table (what · viewer today · finds again)

Viewer = read-only rust; no Tree Painter code exists (`grep` for 143513790/142d3ae80/Tree Painter in `rust/` found none). `rust/files/src/planted_117.rs:1-10` documents work-area planting and says `PlantPercent counts only for the trees that a player paints`; `work_area.rs:57-66` reads Region Trees guid/percent/prio, `work_area.rs:718` test expects 27743; `felling_117.rs:1-21` reads work-area cut/regrow (0x142ccbfc0/0x142ccb050/99373 etc.), no painter. All painter addresses: **not used**.

| Address / bytes | What code does (plain sentence) | Viewer use | Finds again |
|---|---|---|---|
| `0x142af5730` | Reads property tag "ConstructionMode" via `0x140402050` and maps string through `0x142bde810`/table `0x1456a27e0` into u16 `Constructable+0x10` (Default 0, Tree 1, Street 2, Aqueduct 3, Wall 4, Canal 5, Polygon 6, Hedge 7, Sewer 8; [NONE]/Invalid -> 0xFFFF); also reads DestructionCategory/Type/IgnoreBlueprintPlacement. | not used | strings `ConstructionMode` 0x145688bb0, `DestructionCategory`, table 0x1456a27e0; `0x142af57b6` call, `0x142af57bb` store |
| `0x1439bf760` | Fills UI dataset ConstructionMode names (Invalid, Default, Tree, Street, Aqueduct, Wall, Canal, Polygon, Hedge, Sewer, Count) from datasets.xml. | not used | strings 0x1454d0bc0/0x145441810/0x14558a1e0/0x14558a194/...; call at `0x143acd559` |
| `0x142bde810` | String->enum index 0..8 by scanning 9 qword pointers table 0x1456a27e0; `[NONE]`/`invalid` -> -1 (u16 0xFFFF). | not used | 9-qword table 0x1456a27e0; length checks 6/7; loop `v6+1 <u 9` |
| `0x14314e9c0` | 9-case build-mode tool factory called from slot 43 `0x14314e990`: case 0 Default 832 B, **case 1 Tree 152 B ctor `0x143513000`**, cases 2-5/7/8 graph 1400/1408 B, case 6 polygon/field 392 B. | not used | switch `i16 arg4 >u 8`, case 1 `0x14314ea61`, call `0x14314ea75` |
| `0x143513000` | Tree Painter ctor: sets vt `0x145741238`, fields +0x40 drag, +0x44/+0x48 start tile, +0x4c row=0xFFFF, +0x50 PlantPercent, +0x58 preview map (16 buckets, mask 7, cap 8, 0x1F), +0x2b=1; calls `0x143513450(assetGUID)`. | not used | `q[arg1]=0x145741238` at 0x143513027; 0xFFFF/0x1F/7/8 immediates; call 0x143513116 |
| `0x143513450` | Finds selected asset GUID among region Trees rows (6, stride 12, compare at +0xDC); sets tool row +0x4c, PlantPercent +0x50 from +0xE4+12*row, GUID +0x08; refreshes cost (protected `0x14f8e5c20`); clears previews if GUID 0. | not used | load `0x1435134c0`, loop `<6` 0x1435134c7, stores 0x1435134cb/4e6/4ed |
| `0x145741238` | Tool vtable 47 slots (slot 9 at 0x145741280; 0x143513000 names it, 0x143513140 dtor); key slots +0x50 0x1435131a0, +0x88 0x143513450, +0xa8 0x1435135d0. | not used | table 0x145741238, 122 similar tables |
| `0x1435131a0` | Hover slot: gets cursor ground/tile via 0x140a9b6c0/0x140f57bb0/0x142d26880(tag 0x145741b80), calls `0x143513790(tool,0,&pos)` preview. | not used | call 0x1435132b1 |
| `0x1435135d0` | Event slot: `0x143515850` validity; drag start sets +0x40=1/+0x44/+0x48 tile; drag end/release calls `0x143513790(tool,1,cursor)` commit at 0x143513664; clears via 0x143513510. | not used | call 0x143513664; stores +0x40/+0x44/+0x48 |
| `0x143513790` | Tool update: preview loop over map records (0x143513e80 clear/update), brush rect (min..max+1), ellipse test, centre bypass, `PlantPercent>=100` or mix32 hash `%100<PlantPercent`, free check 0x142d3ab50, 0x143513e80 per kept tile (arg3=arg4=free; failed list when count==0 calls arg3=1,arg4=0), count; on commit (arg2=1) queues `0x30432095:0x4BFD541` at 0x143513c85 with payload u16 FreeAreaType, u32 count, u16 areaId, i32 z0,x0,z1,x1 and clears previews (cmd126). | not used | hash bytes 0x143513ae0 `41 83 f9 64 73 53 8b c7 c1 e0 10 41 69 d2 bf b0 00 00 03 c6 03 d0`; command call 0x143513c85; constants 0x1463239d4/0x146323af0 |
| `0x143513e80` | Per-tile preview prop create/update: jitter (0.1/0.1234/0.4321/0.8), ground 0x142d26880, variation (protected RNG), yaw 0..2π `0x140458ad0`, scale 0.75..1, quaternion, preview record via `0x143570f00`, render id via protected `0x148221270`, cmd 0x53 via `0x1422d1a50(...,513,id,path,&transform,areaId,1)`; flag change via protected `0x14a2685b0`. | not used | constants 0x1463238f4/920/aa0/be0/146323bbc; calls 0x140458ad0, 0x1422d1a50 at 0x1435143f5, 0x143570f00 at 0x14351430d |
| `0x143570f00` | Tool preview map get/create (32-byte node: tile +0x10, renderId +0x18, alive +0x1c, state +0x1d; hash buckets at map+0x18, mask +0x30, count +0x10; grows by 0x142cae330). | not used | call 0x14351430d; node fields |
| `0x142d3ae80` | BuildTrees: reads region Trees[arg2] GUID +0xDC and PlantPercent +0xE4; cost/protected helpers; loops rect x/z, ellipse skip >1, centre bypass, PlantPercent>=100 or hash, free 0x142d3ab50, calls 0x142ccb050(rm,x,z,2) for free tiles while planted<count; plays BuildSound at rect centre if Tree+0x18 != 0 (all 3 assets 0); no 0x142ccba20 spawn. | not used | hash bytes 0x142d3b320..384 (`41 69 d2 bf b0 00 00`, `b8 1f 85 eb 51`, `41 83 f9 64`); loads 0x142d3b099/0a4; calls 0x142d3b3a0/3c2; sound check 0x142d3b466 |
| `0x144159b30` | Command handler: reads payload (u16 FreeAreaType, u32 count, u16 areaId, i32 z0,x0,z1,x1), builds rect, resolves world 0x140b257a0, calls BuildTrees at 0x144159daf; called from dispatcher 0x143d1ded0 at 0x143d1e97c. | not used | call 0x144159daf; caller 0x143d1e97c; payload reads 0x144159d10..d94 |
| `0x142d3ab50` | Free check: areaId matches tile grid +0xa8; tile info bit0 (`0x1432e4970`); world+0x78 bitmap bit (`0x142d384d0`); blocking profile words &5 (`0x143090060`); world+0x88 occupancy bit; TreeMap rm+0xa8 bit; PlantedTrees rm+0xb0 contains (`0x142d6a980`); object list ctx+0x40 component 338 `0x1436fbf40`. Returns 1 only if all pass. | not used | start bytes `48 89 5c 24 08 48 89 6c 24 10 48 89 74 24 18 57 41 54 41 55 41 56 41 57`; calls 0x142d3ac3d/ac53/ac7a/ad6e/adbe |
| `0x143090060` | Blocking-profile lookup: 4 quarter words from tile blocking grid (arg1+0x98, loop 0x145706488..48b), profile lookup `0x143532810(profile+0x50, value)` -> words `+0x2c | +0x2a`; free check uses OR &5. | not used | call 0x142d3ac7a; loop bounds; `0x143532810` |
| `0x1432e4970` | Tile info/mask builder (calls 0x142cf29c0/0x142cf2b70, 0x142c9cd30/0x14318a5b0, region config, tile area/polygon checks); free check requires bit0 of result. | not used | call 0x142d3ac3d; start `0x1432e4970` |
| `0x142d384d0` | Returns 1 if out of bounds or bit in world+0x78 bitmap grid is 0 (width +8, height +0xc, stride +0x10, bits +0x18); free check blocks if nonzero. | not used | call 0x142d3ac53; bit shift `>> (arg2&1f) &1 ==0` |
| `0x142ccb050` | Growth record: accepts only tile in TreeMap rm+0xa8 bit or PlantedTrees rm+0xb0; D=q[rm+0xf8]; now session rule; mode0 start=now, mode1 now-D/5-100 (+cmd177/173), mode2 now-D/5; inserts rm+0x50 node and writes start +0x18; no spawn. | not used | bytes 0x142ccb310 `74 28 83 fe 01 75 60 48 b8 67 66 66 66 66 66 66 66 ...`; magic /5 at 0x142ccb33a, add -0x64 0x142ccb35b, store 0x142ccb373 `48 89 59 18`; call 0x142d777f0 |
| `0x142ccba20` | Work-area/restore spawn: region Trees[1] GUID cfg+0xE8; variations; jitter; ground; yaw 0..2π; scale growing S=m+(now-start)(1-m)/D else arg4?1:m; flags (v4*32)|0x341; cmd 0x53 via 0x1422d1a50 layer 21; does not write maps. | used indirectly: planted_117.rs (work area only), no painter | `8B 90 E8 00 00 00` at 0x142ccbae0; call 0x1422d1a50 at 0x142ccbf3f; constants 0x1463238f4/920/aa0/be0; `6.28318548` 0x1463242b8 |
| `0x142ccc8f0` | Still growing: node in rm+0x50 and now < start + q[rm+0xf8]; returns 1 true. | viewer growth model (felling_117) | compare 0x142ccc9cb `48 3B C2`, add [rsi+0F8h] |
| `0x142ccbfc0` | Cut: requires TreeMap bit or PlantedTrees; not still growing; cmd173 byte4; jitter/override; spawns stump (asset 99373, old note; not re-dumped here) via 0x142ccc280; stores rm+0x1d0; 0x142ccb050 mode0. No FreeAreaType check. | viewer felling_117.rs uses work-area cut | call 0x142ccc136 (cmd173), call 0x142ccb050 mode0 0x142ccc24f, `BA 2D 84 01 00` (prior) |
| `0x142cc7bb0` | RegrowManager singleton getter. | used by viewer files (work_area/planted/felling) | call sites in above |
| Protected >= `0x1478ed000` (body NOT read / UNKNOWN) | `0x14bae79d0` (Tree property reader, `about` only), `0x14defa820` (region config call at `0x142d3b06b`/`0x142ccbab3`), `0x14ff42a90` (Forest recalc), `0x14f980060` (base ctor init at `0x14351301a`), `0x14d9fc880` (handler call at `0x144159c66`), `0x148132bf0` (payload push in 0x143513790), `0x148221270` (render id), `0x1482f3710` (RNG range, called 0x142ccbb72 / 0x1435140eb), `0x14c702240` (region config wrapper), `0x14e962700`/`0x14e965c80`, `0x14f8e5c20`/`0x14f8e6e10`/`0x14f8e8720` (cost), `0x14a2685b0` (preview prop flag), `0x14a25b8d0` (cmd 126), `0x14a2a1800` (cmd 177), `0x14a366210` (cmd 177 handler), `0x14d4cbaa0` (RegrowManager update slot 51). | not used | only call sites below boundary cited |

## Formulas and shipped numeric checks

- **Ellipse (brush)**: `x0=min(tileX_press,tileX_cursor)`, `z0=min(z_press,z_cursor)`, `x1=max(tileX_press,tileX_cursor)+1`, `z1=max(z_press,z_cursor)+1`; `cx=(x0+x1)/2`, `cz=(z0+z1)/2` integer; `rx²=0.25*(x1-x0)²`, `rz²=0.25*(z1-z0)²`; tile kept if `(x-cx)²/rx² + (z-cz)²/rz² <= 1` (unitless, >1 skip); centre `(x==cx && z==cz)` always kept. Single-tile click: x1=x0+1 -> rx²=0.25, cz/cx=start tile -> only tile kept, centre -> no hash. Range: width w>=1 tiles, ellipse inscribed in drag rectangle.
- **Mix32 density**: above formula; `seed` int32 unknown name; terms mod 2^32; `r` 0..99; keep iff `r < PlantPercent`; shipped Forest 80 (assets.xml L247482/247863/1674138) -> expected 80 % of non-centre tiles; PlantPercent None 100 -> always.
- **Growth**: `D = GrowTime = 1,800,000 ms` (template Tree L23766), `m = StartScale = 0.15` (properties L2472); `S_game(t) = m + (t − start)*(1−m)/D` for `start <= t < start+D`, range `[m,1)`; painter mode 2 `start = now − D/5 = now − 360,000 ms`; record ends `now + 1,440,000 ms`; at plant `S=0.15+0.2*0.85=0.32`; at end `1.0`. Work-area fresh mode 1 `start = now − 360,100 ms`; record ends `now + 1,439,900 ms`. Cut mode 0 `start=now`; `0x142ccc8f0` true while `t < start+1,800,000`.
- **Jitter position** (same for worker/painter/work-area; jitter in `0x143513e80` and `0x142ccba20`/`0x142cccab0`): `px = x + 0.1 + frac(int32(x*z) * 0.1234) * 0.8`, `pz = z + 0.1 + frac(int32(x*z) * 0.4321) * 0.8`; units tiles (1 tile = 1.0), range `[x+0.1, x+0.9) × [z+0.1, z+0.9)`; constants bytes `0.1` 0x1463238f4, `0.1234` 0x146323920, `0.4321` 0x146323aa0, `0.8` 0x146323be0; `int32(x*z)` wrapping imul.
- **Yaw/scale/variation** (preview `0x143513e80` / spawn `0x142ccba20`): yaw uniform `[0, 2π)` rad (`0x1463242b8` 6.28318548) -> quaternion `(0, −sin(a/2), 0, cos(a/2))`; variation uniform integer `[0, N−1]`, N = 4 (27743), 4 (27744), 9 (149799); preview scale uniform `[0.75, 1.0]` (`0x146323bbc`), spawn growth scale formula above.

## Counts and evidence

- **PROVEN today (2026-12-30, below boundary):** ConstructionMode 27 elements/Tree 3 and the 3 assets (27743/27744/149799) + their XML names/templates/variations/Tree defaults/Cost empty/BuildSound 0 (shipped files); enum table order and `Constructable+0x10` Tree=1; factory case 1 + ctor fields; region row lookup stride 12 offsets DC/E4 and 6 rows; drag rect/ellipse/centre/hash bytes and free-check call; commit command IDs and call chain `0x143513c85`->`0x144159b30`->`0x142d3ae80`; payload order via handler; BuildTrees bounds/hash/PlantPercent/free/BuildSound=0 skip/`0x142ccb050(...,2)`; `0x142ccb050` modes/maps/start/magic/5; `0x142ccba20` Forest +0xE8/variation/yaw/jitter/scale/flags/cmd0x53; `0x142ccc8f0` still-growing; `0x142ccbfc0` cut conditions/mode0; free-check 7 of 8 tests (areaId, info bit, world+0x78, profile &5, world+0x88, TreeMap+PlantedTrees, object component); BuildModeBalancing Tree DragOnly; viewer no painter code.
- **INFERRED:** painted trees cost zero (empty Costs); painted trees cuttable by woodcutter only if map insertion occurs (code cut allows any map tile); build menu may not list the 3 assets (no category refs); label "Tree Planter" unused; some grid/bit meanings in free check.
- **UNKNOWN / not read:** actual spawn/insertion of painted tree into TreeMap/PlantedTrees (BuildTrees has no spawn/map insert; preview props cleared on commit); relation of preview random scale 0.75..1 to growth formula; exact `0x142d3ab50` semantics of world+0x78 grid, world+0x88 grid, tile-info bit0, profile bits 0/2, component 338 / `0x1436fbf40`, underlying 0x1432e4970/0x143090060; whether painted trees survive save/load (117 serializer not read) and restore; tick formula `0x142d6e050`/`0x142d...` not re-read today; all protected >= 0x1478ed000 bodies listed above; UI menu reach/visibility; `0x14337eab0` third hash chooser not re-read.

Scratch only `job229b\ship\` (extracted shipped configs) and this `answer.md`; no repo files edited.

