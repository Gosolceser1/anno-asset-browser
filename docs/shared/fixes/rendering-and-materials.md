# Rendering and materials (Anno 1800 + Anno 117)

Shaders, materials, textures, decal blending, lighting, shadows and post effects.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [A black model in a lit scene](#a-black-model-in-a-lit-scene)
- [Materials and textures](#materials-and-textures)
- [Decals and ground materials](#decals-and-ground-materials)
- [Alpha tests](#alpha-tests)
- [Glow](#glow)
- [Reflections without a previous frame in Anno 117](#reflections-without-a-previous-frame-in-anno-117)
- [Lighting](#lighting)
- [Engine-proven texture sampling, LOD and camera rules (supersedes the earlier bicubic attempt) (2026-12-19)](#engine-proven-texture-sampling-lod-and-camera-rules-supersedes-the-earlier-bicubic-attempt-2026-12-19)
- [engine.ini + shader sharpness fixes (real viewer mismatches) (2026-12-19)](#engineini--shader-sharpness-fixes-real-viewer-mismatches-2026-12-19)
- [Second fidelity pass: culling, glow, parallax, PRP alpha, shadow filter, glTF handoff (2026-12-20)](#second-fidelity-pass-culling-glow-parallax-prp-alpha-shadow-filter-gltf-handoff-2026-12-20)
- [Third fidelity pass: engine lights, IBL, sun paths, glass, night glow, splat normals, PRP trace (2026-12-20)](#third-fidelity-pass-engine-lights-ibl-sun-paths-glass-night-glow-splat-normals-prp-trace-2026-12-20)
- [Texture-quality research + shipped DDS blocks/mip chains in the GL viewer (2026-12-20)](#texture-quality-research--shipped-dds-blocksmip-chains-in-the-gl-viewer-2026-12-20)
- [C4b vertex data (117 GUID 2878 Production Forest Roman Wood) and cam-dependent foliage alpha (2026-12-20)](#c4b-vertex-data-117-guid-2878-production-forest-roman-wood-and-cam-dependent-foliage-alpha-2026-12-20)
- [Material blending and wind ripples (117 / 1800 ShaderID 8) (2026-12-20)](#material-blending-and-wind-ripples-117--1800-shaderid-8-2026-12-20)
- [Sampler anisotropy read from game defines / installed 117 exe (2026-12-19, third pass)](#sampler-anisotropy-read-from-game-defines--installed-117-exe-2026-12-19-third-pass)
- [1800 PRP material template merge (engine behaviour) (2026-12-19, fourth pass)](#1800-prp-material-template-merge-engine-behaviour-2026-12-19-fourth-pass)
- [Engine material template defaults in the real CFG path (2026-12-19, fifth pass)](#engine-material-template-defaults-in-the-real-cfg-path-2026-12-19-fifth-pass)
- [decal_pbr ground materials lost normal / metal / height / parallax maps (2026-12-20, thirteenth pass)](#decal_pbr-ground-materials-lost-normal--metal--height--parallax-maps-2026-12-20-thirteenth-pass)
- [117 texture tiling, offset, rotation and flip (ENABLE_UV_TRANSFORM) (2026-12-20, seventeenth pass)](#117-texture-tiling-offset-rotation-and-flip-enable_uv_transform-2026-12-20-seventeenth-pass)
- [View and light directions of decal parallax (decal_pbr.fx, both games) (2026-12-20, eighteenth pass)](#view-and-light-directions-of-decal-parallax-decal_pbrfx-both-games-2026-12-20-eighteenth-pass)
- [Edge smoothing (both games) and Anno 117 sharpening (2026-12-20, nineteenth pass)](#edge-smoothing-both-games-and-anno-117-sharpening-2026-12-20-nineteenth-pass)
- [User settings against the shaders (investigation, no code changed) (2026-12-20, twentieth pass)](#user-settings-against-the-shaders-investigation-no-code-changed-2026-12-20-twentieth-pass)
- [Anno 117 texture level and colour tables (added) (2026-12-20, twenty-first pass)](#anno-117-texture-level-and-colour-tables-added-2026-12-20-twenty-first-pass)
- [Ambient occlusion of Anno 1800 (2026-12-21)](#ambient-occlusion-of-anno-1800-2026-12-21)
- [Material and Rendered as in Blender (2026-12-21)](#material-and-rendered-as-in-blender-2026-12-21)
- [117 lamps shone too far and too bright (2026-12-22)](#117-lamps-shone-too-far-and-too-bright-2026-12-22)
- [Random choices are the games' own (2026-12-22)](#random-choices-are-the-games-own-2026-12-22)
- [Every asset in the light of its own region (2026-12-22)](#every-asset-in-the-light-of-its-own-region-2026-12-22)
- [Colour table of Anno 1800 (2026-12-23)](#colour-table-of-anno-1800-2026-12-23)
- [Anno 117 materials without a colour texture (2026-12-23)](#anno-117-materials-without-a-colour-texture-2026-12-23)
- [Anno 117 pictures that are named but not shipped (2026-12-24)](#anno-117-pictures-that-are-named-but-not-shipped-2026-12-24)
- [Anno 1800 materials whose colour texture is not shipped (2026-12-24)](#anno-1800-materials-whose-colour-texture-is-not-shipped-2026-12-24)
- [Material colours in the viewer (2026-12-23)](#material-colours-in-the-viewer-2026-12-23)
- [Shine colour removed (2026-12-23)](#shine-colour-removed-2026-12-23)
- [Glow strength of both games (2026-12-23)](#glow-strength-of-both-games-2026-12-23)
- [Bloom of both games (2026-12-23)](#bloom-of-both-games-2026-12-23)
- [Stone, ice and snow on rocks, Anno 1800 (2026-12-24)](#stone-ice-and-snow-on-rocks-anno-1800-2026-12-24)
- [Light beams, lamp glow and lens flares of both games (2026-12-23)](#light-beams-lamp-glow-and-lens-flares-of-both-games-2026-12-23)
- [Smoke in front of glows, lamps of people and vehicles (2026-12-23)](#smoke-in-front-of-glows-lamps-of-people-and-vehicles-2026-12-23)
- [Lamp shadows of Anno 117 (2026-12-23)](#lamp-shadows-of-anno-117-2026-12-23)
- [Lamps and fires fade in at night (2026-12-23)](#lamps-and-fires-fade-in-at-night-2026-12-23)
- [Soft darkening around buildings (2026-12-23)](#soft-darkening-around-buildings-2026-12-23)
- [Fine darkening in corners of Anno 117 (2026-12-23)](#fine-darkening-in-corners-of-anno-117-2026-12-23)
- [Sun shadow map of Anno 1800 in parts (2026-12-23)](#sun-shadow-map-of-anno-1800-in-parts-2026-12-23)
- [Sun shadow map of Anno 117 in parts (2026-12-23)](#sun-shadow-map-of-anno-117-in-parts-2026-12-23)
- [Contact shadows of Anno 117 (2026-12-23)](#contact-shadows-of-anno-117-2026-12-23)
- [Alpha limits of props, and darkening in the parallel view, Anno 1800 (2026-12-23)](#alpha-limits-of-props-and-darkening-in-the-parallel-view-anno-1800-2026-12-23)
- [Cloud shadows, Anno 1800 (2026-12-23)](#cloud-shadows-anno-1800-2026-12-23)
- [Texture slots and the graphics card's limits (2026-12-23)](#texture-slots-and-the-graphics-cards-limits-2026-12-23)
- [Rooms behind windows, Anno 117 (2026-12-24)](#rooms-behind-windows-anno-117-2026-12-24)
- [Flickering wall of the Hippodrome, Anno 117 (2026-12-25)](#flickering-wall-of-the-hippodrome-anno-117-2026-12-25)
- [Dawn, dusk and night in the Rust program, both games (2026-12-25)](#dawn-dusk-and-night-in-the-rust-program-both-games-2026-12-25)
- [Lit windows at night in the Rust program, both games (2026-12-25)](#lit-windows-at-night-in-the-rust-program-both-games-2026-12-25)
- [Lamps light walls and ground in the Rust program (2026-12-25)](#lamps-light-walls-and-ground-in-the-rust-program-2026-12-25)
- [Light settings and depth blur in the Rust program (2026-12-26)](#light-settings-and-depth-blur-in-the-rust-program-2026-12-26)
- [Water, surfaces, lamps' glow, lava and sky in the Rust program (2026-12-26)](#water-surfaces-lamps-glow-lava-and-sky-in-the-rust-program-2026-12-26)
- [Decode list E24 and E27, and rippling sheets (2026-12-26, read by Claude in the shipped shader sources)](#decode-list-e24-and-e27-and-rippling-sheets-2026-12-26-read-by-claude-in-the-shipped-shader-sources)
- [See-through models of Anno 1800 leave their depth (2026-12-26)](#see-through-models-of-anno-1800-leave-their-depth-2026-12-26)
- [The blue and yellow of a waterfall are the game's (Anno 1800, 2026-12-27)](#the-blue-and-yellow-of-a-waterfall-are-the-games-anno-1800-2026-12-27)
- [The ragged edge of the glass plates is the game's (Anno 1800, 2026-12-27)](#the-ragged-edge-of-the-glass-plates-is-the-games-anno-1800-2026-12-27)
- [The shining ice floe is shipped so (Anno 1800, 2026-12-27)](#the-shining-ice-floe-is-shipped-so-anno-1800-2026-12-27)
- [The Coal Harbour and the Coal Storage of Anno 1800 are shipped white (2026-12-28)](#the-coal-harbour-and-the-coal-storage-of-anno-1800-are-shipped-white-2026-12-28)
- [The hard edge of a beam of light: the shipped shader's (Anno 117, 2026-12-28)](#the-hard-edge-of-a-beam-of-light-the-shipped-shaders-anno-117-2026-12-28)

## A black model in a lit scene

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.
An Anno 1800 Hospital can look normal while the airship above it is
almost black. The hull is visible against the background. That gives
two separate questions for a rendering test.

1. Did the draw write any pixels? Compare the background and the object
   separately. If necessary, use an opt-in test target with a distinct clear
   colour. An untouched target points to missing coverage. A black write
   points to the shader inputs or a later pass. Keep normal frames unchanged.
2. Where did the expected input disappear? For the same object and pass,
   record the requested path, competing mounts and winning file, then the
   decoded resource, binding and output. Compare the first differing stage
   with a working object. A resolved path alone cannot prove a texture was
   bound. A lit main model cannot prove that an attached actor received its
   environment.

This adapts the 2026-12-02 diagnostic from IslandEditor-Old's
`anno1800/engine/runtime/ANNO1800-VIEWER-DEBUGGING.md` and the resource
history check from `shared/engine/ANNO1800-ANNO117-RUNTIME-ARCHITECTURE-PLAN.md`.
The old renderer settings and game addresses were not transferred.

**Reproduction.** Open `data/graphics/buildings/public/institution_03/institution_03.cfg`.
Select “Bombed from an airship” explicitly at 7 seconds. Use 3840 × 2400,
with views `127,8,0.4,0,0.75,0` and `307,8,0.4,0,0.75,0`. The object
clock read 13.3 seconds. At 127°, take the strip at (0, 939), 3840 × 249.
At 307°, use (1140, 920), 720 × 280. Coordinates start at the top left.
Keep pixels whose RGB differs from the top-left background in both views
of the same angle. Count pure black within that common foreground.
Change `308d6130` passes the scene lighting to show actors through
`rust/app/src/shown.rs`, `figure.rs` and the picture draws.

| Yaw | Shared foreground pixels | Pure black in v0.0.20 | Pure black in first v0.0.21 candidate | Largest channel difference |
|---:|---:|---:|---:|---:|
| 127° | 77,812 | 4,153 | 0 | 173 |
| 307° | 77,741 | 59,815 | 0 | 185 |

Drawing (Codex desktop, Astra, Extra High), 2027-01-01, measured the
first candidate (`648B1756` SHA-256 prefix). Main inspected the crops
and independently reproduced all table values from the unpacked replacement
(`0024E5AF`). At 127° the changed pixel count was 77,768 and at 307° it was 77,741.
The replacement completed with GL error 0 and 18 driver messages.
Texture units without a defined base level remain open. These are viewer
comparisons on one model and zero islands. They do not prove game parity.

## Open issues

- OPEN, from "Texture slots and the graphics card's limits (2026-12-23)": not run on an AMD or Intel card.
- OPEN, seen 2026-12-23, cause UNKNOWN: Anno 1800 `heavy_04` at night was orange on roof, walls and chimney in 3 of about 12 test runs between 18:10 and 18:13, in one of them from one frame to the next; it then stayed. Every surface map but the colour read a faint even value (no bumps, no furnace glow, pure orange night glow about 7 times weaker than a white mask). It did not come back in 345 openings afterwards (51 with shaders the driver could not have cached, 184 with six viewers at once, 92 of these with the older code). RULED OUT: lamps, time of day, the mask's channel, one map swapped for another or for white, low mip levels, fresh shader compiling, graphics errors in the log. SEEN AGAIN the same evening, twice in 15 single openings of the version with 117's fine darkening (0 in 11 of the version before; too few to tell them apart, and the first sightings are older than that change): `production_colony03_08` at night (walls, roof and chimney orange) and `scooter_factory` by day (walls too bright, the sun's shadows on the roofs weak). NEW CLUE: each time the first picture was right, and it changed within the next 25 frames of a scene that stood still, then stayed; the shadow map was hit too, not only the surface maps. INFERRED: the graphics driver exchanges the shader for a faster one in the background and that one is faulty; not proven. 63 fresh viewers of 80 frames each (42 with the new code) did not show it. A second, faint random difference (mean 0.01 to 0.05 of 255) shows in both versions. PERHAPS THE SAME, seen once in Anno 117 `lighthouse_egypt_01` by day, right after a new build of the sun shadow: shadowed places too dark in blocks of 8 by 8 pixels, from the first picture kept on, only where the corner darkening acts. It did not come back in 49 fresh viewers and 4 further runs of the same version, nor in 25 and 4 of the one before. NEXT if it is seen again: read the map textures and the corner darkening back in that same viewer.
- DONE (2026-12-23), was OPEN (lighting): Anno 1800's cloud shadows, see "Cloud shadows, Anno 1800". Solved before: bloom of both games, 1800's colour table, 1800 ambient occlusion, 117 eye adaptation, GetMaxGeometryGloss, the game's sun direction.
- OPEN, from "117 texture tiling, offset, rotation and flip (ENABLE_UV_TRANSFORM) (2026-12-20, seventeenth pass)": the rotated normal step has no Blender counterpart, so the about 30 rotated materials are lit from a different normal direction there. The Mapping node is set at import and does not follow later edits of the tiling fields in the Anno shader group. Not compared with a game screenshot.
- OPEN, from "View and light directions of decal parallax (decal_pbr.fx, both games) (2026-12-20, eighteenth pass)": both exes share one decal mesh per grid size, so a decal can inherit the Aspect of the first decal with the same cell counts; the viewer uses each decal's own. Blender shows no parallax. Not compared with a game screenshot.
- OPEN, from "View and light directions of decal parallax (decal_pbr.fx, both games) (2026-12-20, eighteenth pass)": the viewer fades decal parallax by camera distance like a 1800 model; `decal_pbr.fx` scales it by HeightMapFade, a value of the decal's instance data whose writer is UNKNOWN. Solved since: 117 models use their own fade (`parallax_rules.py`).
  SETTLED 2026-12-26 (PROVEN, both installed exes): the instance value is clamp((60 - distance) x 0.0625, 0, 1): 1800 0x141cd0b66 to 0x141cd0bab ([0x14550dda4] 60, [0x14550d54c] 0.0625), written as row0.a; 117 0x1424debb5 to 0x1424dec21 ([0x146324468], [0x1463238b0]), packed into the low byte (0x1424decb9), and always 1 when byte +8 of the decal is 1 (0x1424dec4b). That is the rule we draw. CLOSE: the game takes one distance for the whole decal (+0x70; 117 +0x68; who fills it was not followed), we take each dot's.
- OPEN, from "Edge smoothing (both games) and Anno 117 sharpening (2026-12-20, nineteenth pass)": 117's SMAA is not ported. Not compared with a game screenshot. `GLMeshRenderer.capture` reads the front buffer, which can hold an older frame under the Windows compositor.
- OPEN, from "User settings against the shaders (investigation, no code changed) (2026-12-20, twentieth pass)": DLSS also sets `cUpscaleMipBias`; its value is not traced. Nothing here was compared with a game screenshot. **[Job 245, confirmed for 117 / corrected for 1800, 2026-12-31: 1800 sets `cUpscaleMipBias=(1-2^(factor-1))*0.5` for FSR factor modes; 117 sets it in `0x142564bd0` for upscaler kinds 1..4 (`[R+0x4e8]`), formula in Job 245.]**
- OPEN, from "Anno 117 texture level and colour tables (added) (2026-12-20, twenty-first pass)": the second colour table (LUTTextureTwoPath), which the game mixes in by time of day behind an engine switch, is not used. **[Job 199, WRONG/answered 2026-12-29 for day/night mix: switch confirmed 1 in constructor, trapezoid/weights confirmed, Rust mixes both tables by that rule (daylight_117.rs:61-65); still open in Rust: ambient preset weights/area/weather layers, top-3/originalWeight, non-.exr fallback, engine+0x3bc==2; see ANNO117-OBJECT-CONDITION-BITS.md "Job 199".]** Not compared with a game screenshot. Solved since: the light itself follows the time of day. Rule decoded 2026-12-26 (installed exe): the switch renderer+0xF84 is 1 from the constructor, limits 0.18/0.22/0.79/0.81, `<LUTTexturePath>` weight = day trapezoid × preset weight and `<LUTTextureTwoPath>` = complement × preset weight (`0x142519a50`); see `shaders-117-1800.md`, "Colour grading tables". The Rust program mixes both tables by that rule since 2026-12-26 (`rust/files/src/daylight_117.rs`); the Python window still uses the first one only.
- OPEN, from "Ambient occlusion of Anno 1800 (2026-12-21)": per-sample inputs with MSAA; LOD dither; an AO map on the second UV set (5 materials). Solved since: the parallel view and the alpha limits, see "Alpha limits of props"; the large-scale occlusion, see "Soft darkening around buildings"; 117's own ambient_ssao.fx, see "Fine darkening in corners of Anno 117".
- OPEN, from "117 lamps shone too far and too bright (2026-12-22)": whether lamps still look faint at night was not checked again. The two causes named then are gone: the game's eye adaptation (`eye_adaptation_117.py`) and its night (world "Game Night") are in, see "No fire on torches: time of day" in `particles-and-effects.md`.
- DONE (2026-12-23), was OPEN, from "Random choices are the games' own (2026-12-22)": sound variations now follow each game's own Wwise rules; see [sound.md](sound.md), "Random picks of the sound engines".

Also open, inside an entry:

- "Materials and textures": search for "OPEN only if"
- "Second fidelity pass: culling, glow, parallax, PRP alpha, shadow filter, glTF handoff (2026-12-20)": search for "Still open after this pass" (an old list, parts are done since)
- "Third fidelity pass: engine lights, IBL, sun paths, glass, night glow, splat normals, PRP trace (2026-12-20)": search for "Still open after this pass" (an old list, parts are done since)
- "Texture-quality research + shipped DDS blocks/mip chains in the GL viewer (2026-12-20)": search for "Still open after this pass" (an old list, parts are done since)
- "C4b vertex data (117 GUID 2878 Production Forest Roman Wood) and cam-dependent foliage alpha (2026-12-20)": search for "Still open after this pass" (an old list, parts are done since)
- "Material blending and wind ripples (117 / 1800 ShaderID 8) (2026-12-20)": search for "Still open after this pass" (an old list, parts are done since)

## Materials and textures

- FOUND 2026-12-26, Anno 117, sheen of ordinary models (`SHEEN_ENABLED`): 1,651 materials in 938 shipped objects have it on (trees, plants, horses,
  banners, the Hippodrome) and `rust/` drew none of it. Rule: `model_common.fxh` AddSheenToAlbedo (line 1203, called at 918 to 928): the colour fades into
  the linear `cSheenColor` by (1 - normal * view)^`cSheenFalloff` * `cSheenIntensity`, and only then the colour of the object, the dye and the wind's
  brightness are multiplied in (993 to 1038). `model_skin.fx` 161 to 166 does it for every skin, without the switch and after the colour of the object.
  `model_glass.fx` declares the numbers and does not use them. Anno 1800 has no such switch. In rust/ when the pictures are compared.
- FOUND 2026-12-26, Anno 117, by comparing the tags of all shipped .cfg with the names in `rust/`: switches that nobody read. Numbers: materials that have it on.
  - Soft edge of pictures on the ground, `decal_pbr.fx` 533 to 590: **[Job 206, confirmed 2026-12-30: 117 formula and branch order re-read; exact lines 533-582 and outline 704-722; `cExperimentalAlphaFadeoutMinAlpha` unused; 1800 has none of these tags or shader code; see ANNO117-06-SHADERS.md and ANNO1800-MATERIALS-SHADERS-MAP.md "Job 206".]** `cExperimentalEnableAlphaBasedFade` (939) comes before `cEnableBorderFadeout` (665). **[Job 180, confirmed 2026-12-29: counts 939 and 665 match today's full 117 .cfg scan; line range actually 533-582 plus outline cutoff 708-720; experimental branch SmoothMin(...,0.2)+SmoothStep(saturate(minDist)); border branch height-map LinearStep(threshold, threshold+0.06, height); see ANNO117-OBJECT-CONDITION-BITS.md "Job 180".]** A
    decal ends where its last whole field does (floor of twice the extent); one that lies across the grid is measured in diagonals.
  - `cSunLitSpot` (1,036; plants and trees only), `functions_vegetation.fxh` ComputeSunLitSpot: brighter where the leaf faces the sun.
  - `cEnableWorldSpaceTiling` (791), `cEnableAQTiling` (14), `functions_pbr.fxh` 619: the textures run on over the ground. The fade map and the shade map stay
    where the corners say. A decal takes the steps of its pixels from its own places (468 to 485), all others from the tiled ones.
  - Ground layers with `cSplatWorldTiling` lay mirrored here: the game's x runs the other way. Their bumps too.
  - `cDontRenderNormal` (281 materials in 204 files): the decal is lit with the plain normal of its surface instead of its own (`u_leaves_below`). CLOSE: in the game
    the normal of what lies below stays. `cDontRenderDiffuse` (12): what lies below is
    multiplied by its light with the decal's normal / without it (`Material::bends_light`). CLOSE: sky and sun only, not the lamps and not what it mirrors.
    Seen 2026-12-26 at `valeria_kontor_building_tier2_01`: the carved ring on the gable is there, it was flat before.
  - MISSING: `cDontRenderMisc` (209 materials in 141 files): the game sets Dst2.a to 0 and so keeps gloss, metal and self-shadow of what lies below. That needs surfaces
    kept apart until all decals are drawn (the game's G-buffer); we light each decal at once.
  - Tests for the shaders themselves: `render/src/names_test.rs` (no name twice, none only for water used by all) and `app/src/shaders_test.rs` (the card builds
    every file and every version of the scene shader).
  - Nothing to build: `cWindRipplesMode` (only ComputeTreeWind reads it, and no shipped shader calls that), rain and wetness, `cApplyDamageDirt` (damage).
  - OPEN: hair (`model_hair.fx`, 36 files) and skin (`cTranslucency`, `cSkinBlur*`, 50 files) of portraits.
  - Anno 1800, looked at in the same way: `SPEC_OCCLUSION_TEX_ENABLED` is 0 everywhere, no shader reads `SCAO_ENABLED` or `cMetallic`; `ICE_SNOW_ENABLED` (18)
    only paints ice and snow into the game's terrain (`terrain_baking.fx` 620), which is not here.
- The sheen of cloth is another one (`cRimColor`, `cRimIntensity`): Anno 1800 `cloth.fx` 618 to 628, Anno 117 543 to 556, which leaves metal out.
- Face Orientation view added. It exposed a real bug: parts placed by a package rig (skinned) never got winding reversal for mirrored joints, so mirrored oars/hull modules rendered inside-out (back faces = "see-through ghost" when culled). Fixed in mesh_viewer (skin joint × IBM determinant). quinquireme_warship_01: red pixels 26,220 → 4,226; oars 89% → 12% red.
- BUG FIXED - 1800 props (barrels, tables, chairs, fence_03, troughs) drew white in Blender and washed out in the viewer. 1,295 of 3,405 1800 .prp files say GLOW_ENABLED with an emissive colour and no night-glow map; the engine lights such a prop only where its normal map's blue channel says (anno-editor formats/src/model.rs), but the GLB got a bare emissiveFactor (uniform glow) and the viewer used a full glow mask. The normal map's blue channel is now bound as the glow mask (extras.annoRda.glowMaskTexture, glowMaskSource 'normal blue') and as glTF emissiveTexture; emission with no mask at all is dropped and logged. Tests: tests/test_prop_glow_mask.py (2), test_shader_mapping updated.
- BUG FIXED (user screenshot) - a lone prop mesh (1800 agriculture_silo_colony_02_01_decal_detail01_lod0.rdm, a 'Decal Detail' grass prop) previewed as opaque earth-textured spikes: it has no owning CFG, only a .prp, so no materials were found. The engine keeps these card heights (prop_decal_detail.fx places them on the terrain, no flattening); the cards are alpha-cut grass. The standalone preview now finds the .prp that names the mesh (_owner_prop_for_rdm: byte scan of nearby .prp, UTF-8 or UTF-16, then the prop's own mesh list; ~50 ms, cached) and uses its material records and textures; the preview says 'materials from prop ...'. Verified: grass texture with alpha, prop_decal_detail shader, cut-out 0.153; screenshot shows grass tufts. Tests: tests/test_owner_prop_for_rdm.py (3).
- BUG FIXED - CUT_OUT_TERRAIN/CUT_OUT_WATER volumes (and cutout shaders 4/5) were written as opaque white 'anno_cutout' materials: the app's viewer and Blender previews drop them by name, but a manual GLB import showed white slabs (1800 3rd_party_02_ship: a white block over the deck). They are now MASK with baseColorFactor alpha 0 (extras alphaMode MASK too), so any glTF importer clips them. The shader 4/5 branch's zero alpha was also being overwritten by the later baseColorFactor reset. Verified: stock Blender 5.3 glTF import, before/after renders. Test: test_asset_material_resolution (cutout).
- BUG FIXED (user screenshot) - 1800 CDLC16 stage theatre trees drew as dark opaque leaf cards. 1800 model_pbr.fx (ShaderID 8) defines USE_ALPHA_REF and discards diffuse alpha < ALPHA_REF 0.3 (model_materials.fxh) with no CFG flag. 1800 ShaderID 8 materials with a diffuse are now MASK at 0.3; an explicit CFG alpha mode still wins; 117 unchanged (its sources are not in the reference). Checked: 6 random 1800 packages render the same before/after. Test: tests/test_default_shader_alpha_test.py.
- FIXED (117 people stone-grey: MULTI_DYE) - 12-package sweep (seed 4040): hippodrome crowd groups drew as white statues. 117 characters use MULTI_DYE_ENABLED: a grey skin/cloth/hair map centred on 0.5, a mask (cDyeMask) and a palette cMultiDyeColorVariationTex (skin_dye_01: 4x2, row 0 skin tones, row 1 hair; residents_tierNN_multi_dye: cloth, tier 3/4 genuinely bright). Measured: grey under the skin mask averages 0.53, so colour = grey x 2 x palette per mask channel. CORRECTED 2026-12-09 from the game's shader source (data/shaders/include/model_common.fxh): the linear albedo is multiplied by lerp(1, raw palette texel, mask) - no x2, palette not linearised (uncompressed 8-bit), at most 2 channels (the larger of mask R/G picks the row). The x2-in-sRGB guess was ~4x too bright in linear terms; viewer, add-on and Blender GLB path now use the engine formula. cfg_text records multi_dye_palette + multi_dye_channels (MULTI_DYE_CHANNEL_COUNT; ignoring it painted a 1-channel muscular body in the near-black hair colour); the palette column per model (first a path hash; since 2026-12-22 the game's own rule, model_random.py) goes into extras.annoRda.multiDyeColors and binds the mask; mesh_viewer sets has_dye=2; the gl_viewer shader applies it in sRGB before linearising. Verified on two crowd groups. Blender too: the io_annocfg add-on (Blender 3D button) adds three 'Multi Dye Tint' inputs to the 1800 default, prop and 117 A8 shader groups (default 1.0 = unchanged; display-only, never exported) and MultiDyePaletteLink fills them at import from one palette column per model (linear multiplier (2 x palette)^2.2; custom prop anno_multi_dye records palette/column/colours; the palette image is freed after reading - keeping it changed the image count between save and reopen, 85 -> 80). The GLB path (Static render, add-on fallback) reads annoRda.multiDyeColors + dyeMaskTexture via blender_preview_utils.configure_anno_multi_dye (logged 'multi-dye materials tinted'). Checked: hippodrome crowd group 4 round trip OK (tints vary per person, exported CFG unchanged in its MULTI_DYE fields), GLB render tinted 42/42, 1800 fountain round trip OK. Tests: tests/test_multi_dye.py, tests/test_blender_multi_dye.py.
- CHECKED, fine - same sweep: residence/villa/walls/plaza/vulcanus sanctuary/horse pasture correct; UNTEXTURED wtr_* materials are water surfaces (drawn by the water shader), DEGENERATE 1-4 zero-area triangles are in the shipped meshes.
- CORRECTED 2026-12-12 (airship logo, ShaderID 6 model_decal): the engine does not project it. 1800 model_decal.fx draws the mesh as is (premultiplied blend, no depth write, ApplyDepthBias 0.01), as the viewer already does. The missing part is TEXTURE_ATLAS_ENABLED, on in only 8 1800 materials (airships.cfg 7, airship.cfg 1; 117 none): model_common.fxh psBaseDiffuse multiplies the diffuse (here default_model_diffuse.png, blank) by the player's logo, a cTextureAtlasTex array slice chosen per instance (GetAtlasIndex; functions_logoatlas.fxh, 8x8 cells of 256 px), and :555 paints the whole mesh in the player colour. Without a player the viewer has no logo or colour, so it shows a blank sheet. OPEN only if a stand-in logo is wanted.
- FIXED (user: grey cards in Ruined village soil 01): bush_jungle_high_02.prp keeps one bare <Material> under <Prop> (no <Materials> wrapper); prop_assets read only the wrapper, so the bush lost its diffuse, normal and plant shader. 12 1800 PRPs use the bare form (bush_jungle_high_02 + _var2, agriculture_04_prop_01..07, railway_buffer_01, white_wall_curved/half); 117 none. Test: tests/test_prop_bare_material.py.
- FIXED 2026-12-24 (pictures after the 128th material dropped, `anno_asset_browser`): the Egyptian apothecary of 117 was white; its
  model has 175 materials and three places stopped at 128. No limit now. CENSUS: the only one of 19,444 cfg of 117 (0 of 7,927 of
  1800, at most 13 there). CHECKED: 244 of its 248 materials have their picture; the other 4 are water and cut-outs, which
  have none. Test: `test_shipped_picture`.
- CHECKED 2026-12-24, white or black as shipped: the ground of `addon_01_farm_fence_low_01.cfg` (1800) has `DIFFUSE_ENABLED` 0
  and a white colour; `harbor_09_test.cfg` (1800) names no pictures; the black `gitter` of `dlc10_scenario02_church.cfg` (1800).

## Decals and ground materials

- FIXED (splat-map grounds drew white/black blotches) - whole-game scan (docs/shared/engine/game-data-scan.md): 102 117 materials set SPLAT_MAP_ENABLED (hippodrome ground, Egypt horizon islands, terrain blockers, pyramid dunes, embankment streets), and nothing read it: the viewer drew the model's diffuse, which for these is only a grey tint map. Implemented from model_common.fxh GetSplatMapShading: up to four layer textures tiled by cSplatTiling (world XZ, V flipped, with cSplatWorldTiling), weights pow(splat, 8 * max(layer alpha, 0.1)) normalised, and with cSplatMixAlbedo albedo = saturate(splat * 2 * linear diffuse red) (the engine linearises every colour texture in the shader: defines.fxh MANUAL_SRGB_TEXTURE_CONVERSION_IN_SHADER). cfg_text.splat_record -> glb_materials.splat_textures (extras.annoRda.splat, logged 'splat ground bound') -> package rebase -> mesh_viewer surface -> gl_viewer units 8-12. Splat normal fields are no longer bindable as the model's own normal. Checked: hippodrome ground, egypt_horizon_top, pyramiddune_01_a, terrainblocker_01_a, embankment street_02 (3-4 layers each, none missing). Not done: splat normals/gloss (base normal kept), SPLAT_SCALE_INVARIANT, and the Blender/static-render path (still the tint map). Tests: tests/test_splat_ground.py.
- FIXED (117 ground decals drawn as hard opaque squares with smeared borders) - two causes, both from the game's shader source. **[Job 206, confirmed 2026-12-30: `functions_pbr.fxh:243-256` alpha fade formula confirmed; today's `about` gives ALPHA_TEXTURE_ENABLED 563 occurrences in 894 files and HEIGHTMAP_BASED_ALPHA_BLENDING 514, old 535/484 not reproduced; see ANNO117-06-SHADERS.md "Job 206".]** (1) ShaderID 6 was guessed as 'destruct' and forced OPAQUE; all 1,191 117 materials with ShaderID 6 carry the [ModelDecal] groups, i.e. model_decal.fx, which defines FORCE_ALPHA_BLEND (mosaic/stone plazas, ground decals, burn marks, moss, quay and aqueduct dirt). 117 only: now 'decal' (anno_decal, BLEND, viewer kind 3); 1800's ShaderID 6 is unchanged. (2) ALPHA_TEXTURE_ENABLED (535 materials) was ignored. functions_pbr.fxh: alpha *= SmoothStep(cAlphaTex.g), or with HEIGHT_MAP_ENABLED + HEIGHTMAP_BASED_ALPHA_BLENDING (484 of them) h = remap(cHeightMap.r, cHeightmapLowestPoint, cHeightmapHighestPoint) - (1 - g), alpha *= g >= 1 ? 1 : LinearStep(0, 0.06, h) - a worn, stone-by-stone edge. cfg_text.alpha_fade_record -> glb_materials.alpha_fade_textures (extras.annoRda.alphaFade, logged 'decal alpha fade bound') -> package rebase -> mesh_viewer surface -> gl_viewer units 13-14. Checked: celtic mosaic_01_01 (height fade), roman mosaic_03 (smoothstep), apothecary ground, burnt decal, ground decal, moss. Not done: the Blender/static-render path (no fade), parallax. Open: 117 ShaderID 19 is labelled 'decal' but its materials carry no [ModelDecal] groups - unverified. Tests: tests/test_alpha_fade.py.
- VERIFIED AGAINST GAME DATA (splat + decal fade, viewer and Blender) - reference images computed in Python from the converted model itself (GLB positions/UVs, the real splat map / layer / diffuse / alpha-gradient / height textures) with the formulas exactly as data/shaders/include/model_common.fxh GetSplatMapShading and functions_pbr.fxh ALPHA_TEXTURE_ENABLED, rasterised top-down; viewer measured with ANNO_VIEWER_DEBUG=splat-albedo / fade-alpha (unlit outputs, off by default) from a top orthographic view, Blender with an unlit emission render. Mean values (reference / viewer / Blender): hippodrome splat sRGB 0.514,0.430,0.324 / 0.512,0.429,0.322 / 0.504,0.423,0.319; egypt_horizon_top 0.590,0.494,0.388 / 0.604,0.506,0.398 / 0.596,0.500,0.393; celtic mosaic fade (height) 0.592 / 0.609 / 0.601; roman mosaic fade (smoothstep) 0.635 / 0.648 / 0.641. Eyeballing lit renders had given a wrong verdict (an atlas-UV 'centre/ring' guess); the measurements replace it. Scratch tools: scratchpad blsplat/reference.py, fade_reference.py, blemit.py, blfade.py, ringmean.py.
- FIXED (whole-game decode scan, see game-data-scan.md section 4): 117 terrain material maps decoded per the game shader (app/dds_packed.py); A8 DDS shown as grey; Blender add-on now expands the short closer in IFO/XML (2,571 IFOs aborted the editable import); 1800 in-game names (texts keyed by GUID, 0 to 58,682 texts); empty RDM stubs stop before rdm4 with a plain message. Container read of both games: 0 failures over 872,298 members.
- FIXED (scan §8; see `app-and-tools.md`, "MISSING texture"): a material whose diffuse texture does not ship (1800: 14 CFGs, 117: 35) draws white with the engine default, and the status bar reports 0 missing.
- FIXED (scan §8): PRP decal props drew opaque (water decal boards as brown squares); prop_decal.fx blends.
- FIXED (scan §8): 1800 ShaderID 6 is model_decal.fx (alpha blend); dirt/ice/harbor decals drew as solid squares.
- FIXED (terrain decals ignored cDiffuseOpacity, both games, 2026-12-10): a CFG <Decals> plane's colour reaches the ground as diffuse.a * cDiffuseOpacity (terrain_baking.fx psBakeDecal: 1800 :639, 117 :925; decal_terrain.fx is only the editor preview). package_glb.decal_spec never read it and _write_decal_glb drew every decal at alpha 1, so height-only stamps (117: 73 of 146 [TerrainDecal] materials have opacity 0; e.g. the granite-blocks ground decal under cdlc03 medusa_albion_01) painted their texture over the ground, and partial ones (0.012 - 0.8) were too strong. Now spec["opacity"] is the plane's baseColorFactor alpha and forces BLEND below 1. Checked: medusa_albion_01 package, the stamp's material is alpha 0 and gone from the render, its other decal unchanged. Also: 117 ShaderID 2 was labelled "glass (model_glass.fx?)"; all 146 materials carry only [TerrainDecal], so it is now "decal (terrain_baking.fx)", and a mesh material with it (none found) would draw as a blended decal at cDiffuseOpacity instead of untextured glass; 1800 ShaderID 2 stays glass. Tests: test_decal_package (opacity, 0, default), test_default_shader_alpha_test (117 ID 2, 1800 ID 2). Full suite 1,117 OK.

## Alpha tests

- FIXED (scan §8): cloth alpha-tests (1800 cAlphaRef, 117 0.3); clothlines and flags drew solid.
- FIXED (scan §8): PRP SimplePBR props alpha-test at 0.3 (prop_simple_pbr.fx).
- FIXED (1800 alpha-test audit, 2026-12-10): same audit on 1800's 89 .fx. USE_ALPHA_REF: model_pbr (8), model_icon (14), model_vertex_anim (no ShaderID ships it); blend: model_decal (6), model_glass (2), decal_pbr (1), model_frame_cycle (9, premultiplied blend in its main pass, AlphaTest only inside). The viewer drew 1800 ShaderID 14 icons opaque; now MASK at ALPHA_REF 0.3 (1 of 5 icon textures 72 % cut-out: infolayer_a7_feedback_happy). Rule now one table, glb_materials.ALPHA_REF_SHADERS per game. Sampled 1800 ID 8: 8 of 25 textures >10 % below 0.3; the one at 100 % (africa_ornaments_1x1_hut_01, linen_factory) is default_model_transparent_diff.psd, the engine's invisible placeholder, so vanishing is correct. Tests: test_default_shader_alpha_test (1800 icon, 1800 decal/mockup unchanged). Full suite 1,112 OK.
- FIXED (117 alpha test on every USE_ALPHA_REF shader, 2026-12-10): audit of the 117 .fx sources (MaterialRef groups + `#define USE_ALPHA_REF`) against the viewer. model_pbr, model_icon, model_vat2/3, model_terrain, model_grass/plant/tree all alpha-test at MATERIAL_ALPHA_REF with no CFG flag; hair, skin, glass, street, decal and cutout shaders do not. Viewer fixes (glb_materials.ALPHA_REF_SHADERS_117): ShaderID 20 (model_vat2.fx, 1,715 materials: wooden walls, gates, towers) and 14 (model_icon.fx) were opaque, now MASK 0.3; 24 (only [ModelCommon]+[PhysicallyBasedSubstance], i.e. pbr/icon/terrain, which all alpha-test) MASK 0.3; plants 21-23 were cut at 0.5, now the shader's 0.3 (fuller leaf cards). Sampled diffuse textures with >10 % of texels below 0.3: ID 20 3 of 25 (roman_wall_wood_20_straight 29 %), 14 2 of 10, 24 1 of 25, 21-23 61 of 63. Checked: roman_wall_wood_20_straight built package has all 11 materials MASK 0.3, stake tips cut cleanly in the viewer render. Kept: 26 is a decal ([ModelDecal] groups) and stays BLEND; 12 hair blends via ALPHA_BLEND_ENABLED (all 45 set it). Not ported: ENABLE_CAM_DEPEND_ALPHA (functions_vegetation.fxh:28, leaf cards thin out when seen edge-on). Tests: test_default_shader_alpha_test (117 per-ID cases, CFG mode still wins). Full suite 1,110 OK.

## Glow

- FIXED (user: "do the glow", 2026-12-12): CFG models drew no day glow, and DisableEffects was not applied to glow.
  - Rule (both games' model_common.fxh psBasePrepare, 1800 :468, 117 :870): a GLOW_ENABLED material glows by day where its normal map's blue channel says, after FixBC7GlowArtifacts (functions.fxh: below 0.35 the value becomes (g/0.35)^2 * 0.35), times cEmissiveColor. glowFactor *= EffectsEnabled comes before the night glow is added, so a sequence with DisableEffects turns the day glow off and leaves night glow alone.
  - Bug 1: CFG material records had no emissive colour, so glb_materials never built the normal-blue mask for a CFG model and dropped its emission ("emissive dropped: no glow mask"). Only PRP props glowed. cfg_text.glow_color now reads cEmissiveColor under GLOW_ENABLED (engine default 2 when absent, per anno-editor Glow). 1800 CFGs hold 13,130 day-glow-only material entries and 117 CFGs hold 1,188, all with cEmissiveColor; 1,853 and 749 have a night map. normal_glow_png applies the BC7 curve, for props too.
  - Bug 2: the package walk records each CFG whose playing sequence sets DisableEffects. package_glb.disable_day_glow zeroes the normal-blue glow of that CFG's model parts (not PRP props) and logs "day glow off". It applies in 124 1800 CFGs and 55 117 CFGs under their default play.
  - Checked: 117 shared malt (ingredient_malt) idle 100691457 glow 0 / work 251691777 glow 1; 1800 agriculture_02 idle 1000 glow 0 / work 3000 glow 1; props unchanged.
  - Tests: test_effects_glow (8). Full suite 1,162 OK.
  - Rust (2026-12-26): `Sequence::dims` -> `Surface::dimmed`, for MODEL parts in the viewer and the GLB; compiled and its tests pass, not seen in a picture yet. In Anno 117 the shader and the reader are proven, the update of the flag in its exe is not.
  - Not checked by eye in the app. Many 1800 buildings now show day glow where their normal blue says, so a wrong mask would show up as unexpected glowing patches.
- EVIDENCE (Binary Ninja, Anno1800.exe, 2026-12-12): what the game does with DisableEffects.
  - Stored: AnnoSequenceConfig serializer ZBF::vfunc7 (0x141cc8330) puts SequenceID at +0x18, Looped at +0x20, Speed at +0x24, DisableEffects at +0x28 (byte) and RestartEffects at +0x29. 117 reader sub_14aa582a0 has the same fields (DisableEffects +0x59).
  - Read: one place only. The per-frame sequence update sub_141cbf5d0 sets node flag byte +0x48 bit 0x2 while a started sequence's config has DisableEffects, and the node's effect clock (+0x40) stops advancing while that bit is set.
  - Used: the model instance build ZDG::vfunc11 (0x141caa610) takes EffectsEnabled = ~(flags >> 1) & 1 and packs it into the instance word that the shader reads as bit 16. This confirms the glow gate above.
  - Not found: any code that stops particles because of DisableEffects. Byte-pattern scans for a [+0x10]->[+0x10]->byte[+0x28] read and for flag bit 0x2 tests found no other reader. Three byte reads of +0x48 are still unchecked (0x141d82016, 0x141de5a17, 0x141edaffd). FIXED (user: "Yes, keep them on"): particle_playback no longer turns particles off under DisableEffects. The "No sequence (effects on)" pick and cfg_text.NO_SEQUENCE are removed. 117 shared ceremonial_ground under Neutral Idle 100691457: all 54 own particles run (before: off). Tests: test_particle_effects updated; test_no_sequence_pick removed. Full suite 1,156 OK. Not checked by eye in the app.

## Reflections without a previous frame in Anno 117

Drawing, Checks and Main (Codex desktop, GPT-6 family, effort unknown,
user label Astra Extra High), 2027-01-02. Viewer fix `90f58e25`.

The Anno 117 preview needs the previous camera and two matching target
sizes before it can compare reflections over time. In `rust/render/src/mirror.rs`,
the viewer already checks these conditions and sends `u_has_before` to the
shader. The final brightness comparison in `mirror_117_time.frag` still
read an unbound texture. It now skips that comparison when history is
unavailable. The current color and the check for invalid numbers still
run. The variance output stays at its initial zero.

**What changed at 3840 × 2400.** Drawing compared both shader outputs
on identical inputs for Azure's first building. In a temporary probe, the
first call marked 150,433 pixels as changed without a previous frame.
The guard cleared those flags and preserved the color. On all 101 calls
with valid history, both outputs matched. The final shader places the
guard after the color write and invalid-number check. Main compared its
last frame with the probe and all 9,216,000 pixels matched.

The next frame uses the earlier flags when choosing reflection rays.
That makes a full run a different test from feeding two shaders identical
inputs. Main compared the final images with the earlier viewer.

| Model | Pixels changed | More than 12 levels | Largest difference out of 255 | Driver messages |
|---|---:|---:|---:|---:|
| Anno 117 Azure building with `--moves` | 119,843 | 58 | 31 | 18 |
| Anno 117 wheat | 64 | 1 | 17 | 15 |
| Anno 1800 Heavy 04 | 0 | 0 | 0 | 19 |

Main repeated the Azure run with `--steps --moves` in the combined
unpacked preview. Its frame matched Drawing's final output in all
9,216,000 pixels.

All three finished without an OpenGL error. On Azure, twelve messages
concerned texture state, three concerned buffers, two concerned framebuffers
and one concerned shader recompilation. The guard leaves these messages
visible. Drawing used a larger test thread stack for debug builds after an
overflow. Resizing a live window, island scenes and visual agreement with
the game remain unverified.

## Lighting

- Hunt 9 (1800 glass/water/decal under the game's moderate_01 lighting and Forest): s02_fountain_elephant_2x3_01 (water), eoy21 workshop_07 (glass), dlc03 heating_building_01 (snow decal) all render correctly in both lightings. No bug found.
- FIXED (lighting, from shader source + game data): Game lighting now adds up as functions_pbr_lighting.fxh does in both games: AO once on ambient, the sun x lerp(1, ao, <SunAO>), highlights x pi ((pi/4) D Vis F N.L), reflections = sky along R x env BRDF x spec occlusion. 1800: sun diffuse x pi (cLgtDiffuse is radiance), ambient = cLgtAmbient x panorama_noon_diffuse.dds (read from the game; up 0.326/0.448/0.570, down 0.194/0.200/0.150), Tone Mapping Lite per channel. 117: sun and ambient from the PhysicalAtmosphere (tools/bake_sky_117.py -> app/sky_117.json, port of anno-editor sky.rs; matches an independent port within 3%), sun height asin(MaxSunElevation), tonemap FixLows (globals TonemapLowEdge 0.1 / Power 0.7).

## Engine-proven texture sampling, LOD and camera rules (supersedes the earlier bicubic attempt) (2026-12-19)

- Superseded: the viewer briefly used a custom Catmull-Rom bicubic magnification filter and 16x anisotropy; the engine does neither, so both were removed.
- Engine sampler (both games, data/shaders/include/defines.fxh): `#define MAX_ANISOTROPY 8`; `DEFINESAMPLER` sets `Filter = MinMagMipFilter; MaxAnisotropy = MAX_ANISOTROPY`; `constants.fxh` declares `cAnisoWrapSampler`/`cAnisoClampSampler` as `ANISOTROPIC`. Anno 117 static sampler table: s7..s10 anisotropic x8 (ANNO117-EFFECT-BINDING.md). Viewer `gl_viewer.ENGINE_MAX_ANISOTROPY = 8.0` (clamped to driver max) on GL_LINEAR_MIPMAP_LINEAR / GL_LINEAR textures; `_upload_texture` clears stale GL errors before the query and caches it so anisotropy is never silently skipped.
- Engine texture sampling: `SAMPLETEXTURE2D_UPSCALED` = `Texture.SampleBias(Sampler, UV, cUpscaleMipBias)`; `cUpscaleMipBias = 0` / `Grad = 1` when upscaling is off (`constants.fxh`; 1800 sets `(1 - 2^(factor - 1)) * renderer[0x328]` only for FSR). Viewer uses plain `texture()` (hardware bilinear mag, trilinear + 8x anisotropic min). No sharpening, no detail maps on building materials (`DETAIL_MAP_ENABLED` is water-only; terrain's `DETAIL_TEXTURE_ENABLED` is commented out); parallax requires `HEIGHT_MAP_ENABLED` (basin ground has 0).
- Texture quality -> `_N.dds`: 1800 maps Texture tier (0..2, max 2) to settings+0x180 = 2 - tier (High -> 0), texture manager +0x48, resolving `%ls_%u.dds` from that level down while missing: `_0.dds` at High, `_1`/`_2` lower. 117 engine.ini ships Texture 2 (max) and TextureQuality max 2; its exact accessor is UNKNOWN in Anno117.exe, but `_0.dds` is the largest shipped slice. Viewer always loads `_0.dds` (highest game texture quality): basin ground diffuse/normal/metal 1280x2048, building 1024x1024, worker 256x256.
- Model LOD: 1800 data/config/engine/enginesettings/default.xml ViewDistance QualityLevel0..4 LODDistances (High/level 2: LOD0 20m, LOD1 40m, LOD2 70m, LOD3 150m, LOD4 450m; Ultra 30/60/100/200/600), read by FUN_141c72190 and selected by FUN_141e50380 (`min{i: dist2 < LOD[i]^2}`). 117 default.xml adds LODAreas, LODMinDistances 0/5/10/15/20m and LODBias 0.18. Close range uses `_lod0.rdm`; viewer always loads lod0, so it already shows the game's closest-detail mesh (1800 worker lod0 374 tris, lod1 199, lod2 102).
  - LOD MANAGER DECODED 2026-12-21, each game on its own, checked by a second reader (analysed exe addresses).
    - 117: per placed MODEL on the CPU, selector 0x1424b4f70 (called by 0x1424bbb70): area = LODBias x rectangle of the projected bounding sphere in NDC (screen = 4); level i when LODAreas[i-1] > area and distance^2 > LODMinDistance[i-1]^2 x bias^2, last match wins; no hysteresis; sphere = half extents of the mesh's own box. An RDM can carry its own areas (root +0x1C, 0x142622070). LODDistances are NOT used for building models. The coarsest level loads first, then finer ones within a budget. Sea shells shows LOD0 up to 54 m at view distance quality 3 (which quality a player gets: UNKNOWN).
    - 1800: one level per root object, selector 0x141cc1f90: first i with LOD[i]^2 > D, then the option's floor; D from the CFG's Center/Extent box, scaled by fov (0x141d14520). Nested FILEs share it. A missing level falls to the next finer one. With LOD0 = 0 (tiers 0 and 1) level 0 is never chosen. Parts and meshes also have their own minimum pixel size. ExtendedCameraDistance loads extended.xml instead.
    - NOT DECODED: the player's detected quality (both games), 117 decals, particles, feedback units, cutouts and the not-drawn threshold; 1800 cutout pass and free-walking units.
- Camera limit (the real reason close-ups look softer than the game): 1800 data/config/game/camera.xml Normal min zoom preset -1 Height 10m Fov 0.675 rad, Default preset 9 Height 60m, MinFromHeight 5.0 / MinTerrainDistance 2.0, ExtendedZoom presets only 15+. 117 Normal camera.xml lowest non-debug preset 0 Height 4.5m Fov 0.7 (debug presets -4..-1 down to 0.8m are Debug=true), MinFromHeight 4.0. Viewer orbit zoom still allows 2% of model radius, far closer than any game camera, magnifying shipped texels past their density; at game-camera distances viewer sampling now matches the engine exactly.
- Tests: tests/test_texture_detail.py (engine 8x limit with stale-error clearing and caching, driver clamp, unsupported fallback, shader uses hardware sampling and no custom bicubic, 8K material decode caps).

## engine.ini + shader sharpness fixes (real viewer mismatches) (2026-12-19)

- User's local game configs read: Anno 1800 `Documents/Anno 1800/config/engine.ini` `QualitySetting=UltraHigh` (Water 2, Lighting 3, Shadow 4, Terrain 2, Texture 2, AA 1 = 2x MSAA, SMAA 1, Shader 2, PostEffects 1, Object 4, ViewDistance 4, FSRUpscaling 0, 3840x2160) and Anno 117 `Documents/Anno 117 - Pax Romana/config/engine.ini` `QualitySetting=Custom` (Water 3, Lighting 3, Shadow 4, Terrain 2, Texture 2, AA 0, Object 4, ViewDistance 4, Raytracing 3, Upscaling 1 with DLSS/FSR 3, 3840x2160). 1800 FSR 0 confirms posteffect_cas/RCAS is off (CAS gate FSR>0 at 0x141e84a13); SMAA block is commented out in `data/config/engine/posteffects/post/default.pfx`; Texture 2 maps to `_0.dds` in both games as already implemented.
- FIXED (Anno 117 8K maps were silently 4K): `_load_material_texture_png`, `_mesh_textures` standalone diffuse and decal texture decode used `decode_image(..., (4096, 4096))`. 117 ships 51 maps over 40M px (8192x8192 normal/metal/diffuse on ceremonial_ground, food_wine, gambling_house_01, theatre_01, volcano_mesh_03, world_map), so their normal/metal maps were shrunk to 4096x4096 (4x fewer texels) while base colour stayed 8K. New `MATERIAL_TEXTURE_MAX_SIDE = 8192` is used by all three paths; viewer-only, no change to `_0.dds` selection or shader sampling.
- FIXED (AO flattened to 55% on every Anno model): `mesh_viewer._material_surfaces` set `ao_strength = 0.55` from guessed `METAL_AO_STRENGTH`. Engine `functions_pbr.fxh InitPbr` sets `aoFactor = metallicSample.a` **[Job 187, confirmed 2026-12-29 for 1800 `functions_pbr.fxh:98-99` and 117 `functions_pbr.fxh:210-211`; 117 raytrace reads only R (`functions_raytrace_model.fxh:905-910`, `pathtrace.fx:3234-3239`); see "Job 187".]** and `functions_lighting_base.fxh SampleAmbientOcclusion` applies `lerp(1, aoFactor, cAOIntensity)`; `Moderate_01.xml` has `AOIntensity=1.000000` and `SunAO=0.130000` (viewer already passes SunAO). Anno metal maps now use `ao_strength = 1.0` (constant 1.0 alpha is a no-op; the old std>4 gate also dropped constant-alpha AO such as 0.5). The hangar ground metal map is RGB 0 with alpha AO 82..255, so this restores the baked dirt/crevice depth in Game mode.
- FIXED (normal map gloss dropped when RGB is flat or alpha is constant): the old `has_normal = std(rg) > 2` and `normal_alpha_gloss = std(a) > 4` heuristics skipped the whole normal map for neutral (128,128) gloss-only maps and dropped constant-alpha gloss. Engine `model_common.fxh` (both games) always samples `cModelNormalTex` under NORMAL_ENABLED and accumulates `psBase.Gloss += normalSample.a`. **[Job 187, confirmed 2026-12-29: 1800 `model_common.fxh:424,438`; 117 `model_common.fxh:797,818`; both then average and clamp via `ResolveShaderAANormal` (`functions.fxh:782-817` / `1171-1206`); see "Job 187".]** Viewer now keeps any non-black normal map (uniform black placeholder still ignored) and reads alpha gloss for every Anno material (`extra` present); foreign glTF normals still require alpha variation.
- FIXED (CFG `cGlossinessFactor` applied where engine ignores it): 1800 `model_pbr.fx` and `prop_simple_pbr.fx` (also model_decal/decal_pbr/model_icon/prop_impostor/model_vertex_anim) define `DISABLE_GLOSS_FACTOR`, and 117 `model_pbr.fx`/`model_pbr.fxh` never read `cGlossinessFactor`; only cloth/glass/water/lowpoly/skin/decal_terrain shaders use it. **[Job 187, WRONG, 2026-12-29: 1800 `decal_pbr.fx:18` is `//#define DISABLE_GLOSS_FACTOR`, it includes `functions_pbr.fxh`/`model_common.fxh` (`:67,:70`) and applies the factor via `model_common.fxh:530-533`; 117 `decal_pbr.fx:61` lists `ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS` and applies it via `model_common.fxh:931-934`; 1800 also `model_planet_water.fx:562`, `prop_decal.fx:259`. Other named ones confirmed; see "Job 187".]** `mesh_viewer.GLOSS_FACTOR_IGNORED_SHADER_FX` forces `gloss_factor = 1.0` for those materials (hangar traced factors 0.5, 1.194, 1.264 on ShaderID 8 were wrongly altering gloss). Synthetic/PRP cloth materials without that shaderFx keep the CFG factor.
- FIXED (metallic channel): `functions_pbr.fxh InitPbr` (1800 and 117) reads `metallic = metallicSample.r` and `aoFactor = metallicSample.a`, not RGB luma. **[Job 187, confirmed 2026-12-29: 1800 `:96,99`; 117 `:208,211`; 1800 description G/B tint/luma has no shipped shader reader; see "Job 187".]** Viewer Anno metal path now uses `mr.r`; foreign packed glTF still uses `mr.b`.
- FIXED (roughness floor): engine `D_GGX` clamps roughness at `max(0.01, roughness)` (`functions_pbr_lighting.fxh`); viewer clamped non-water materials at 0.10, capping gloss at 0.90 and widening highlights on polished materials. Viewer clamp is now 0.01 with the same D_GGX guard inside `ggx_specular`; water/glass keep 0.04.
- Tests: new/updated tests in tests/test_texture_detail.py (8K decode cap for material and standalone paths), tests/test_gl_viewer_post.py (neutral gloss-only normal map, constant AO alpha, ignored gloss factor, mr.r / D_GGX guard) and tests/test_viewer_load_speed.py (neutral map is a valid gloss-only normal). Full suite: 1484 tests OK under `python -W error`.

## Second fidelity pass: culling, glow, parallax, PRP alpha, shadow filter, glTF handoff (2026-12-20)

- FIXED (single-sided alpha-tested models were never back-face culled): `gl_viewer.should_cull_back_faces` required `mode == 0`, but model_pbr.fx defines USE_ALPHA_REF so every ShaderID 8 material gets `alphaMode=MASK` (mode 1); trace showed `material draw cull_back=True` while `render face culling cull=False` for 53 monument_01_05 materials. Culling now depends on sidedness/shader family only (engine raster state is independent of pixel-shader alpha test); foliage/cloth/decal/cutout/glass/water/prop_plant/prop_grass/prop_decal families stay two-sided. Test: `tests/test_anim_viewer_bugfixes.py` BackFaceCullingTests.
- FIXED (Game shadows 3.7x softer than engine): Game shading now uses `ENGINE_SHADOW_RADIUS = 1.5` and `ENGINE_SHADOW_SAMPLES = 6` from defines.fxh (`BRDF_SHADOW_RADIUS 1.5`, `BRDF_SHADOW_SAMPLES 6`); `u_shadow_samples` makes `shadow_pcf` run the engine tap count (studio Material/Rendered keep 12 taps with their soft key/penumbra radii). Test in `tests/test_gl_viewer_post.py`.
- FIXED (CFG `cGlossinessFactor` ignored): `cfg_text.material_records` now emits `gloss_factor`; `glb_materials` stores `extras.annoRda.glossFactor`; `mesh_viewer._material_surfaces` reads it for shaders that honour the factor (cloth/cutout/glass/...), still forced to 1.0 for `GLOSS_FACTOR_IGNORED_SHADER_FX` (model_pbr/prop_simple_pbr/etc). cloth.fx without a normal map now uses base gloss 1.0 x factor (matches cloth.fx:644/659). Tests in `tests/test_gl_viewer_post.py`.
- FIXED (glow mismatch): day glow is always derived from the normal map's blue channel (BC7-fixed) even when a night map exists; `cNightGlowMap` is parsed by `cfg_text` and bound as `nightGlowTexture` (stored/re-based in package merge, not drawn as the day mask). The shader now dims albedo by `(1 - glow_amount)` before lighting and adds `raw linear diffuse (dye-tinted) x raw cEmissiveColor x glow_amount x cGlowBrightness` (model_common.fxh:466/520, functions_lighting_base.fxh:178/283). Viewer reads raw `extras.annoRda.emissive` (2.0 default) unless emissiveFactor was zeroed by a DisableEffects sequence. Tests: `tests/test_effects_glow.py`, `tests/test_gl_viewer_post.py`.
- FIXED (117/1800 parallax mapping missing): `cfg_text.parallax_record` reads HEIGHT_MAP_ENABLED=1, cHeightMap, PARALLAX_MAPPING_ENABLED (default true), cParallaxScale, SELF_SHADOWING_ENABLED; `glb_materials` binds the height map (`heightMapTexture`, package-rebased, shares the alpha-fade height sampler when both exist); `mesh_viewer` surfaces flag `has_parallax`/`parallax_scale`; `gl_viewer` ports `ParallaxOcclusionMapping` (camera distance fade (60-d)/16, 3..12 view-dependent samples, PARALLAX_SCALE_RANGE 0.01, clamped textureGrad sampling) and applies the offset UV to diffuse/normal/metal/glow/dye/splat/alpha-fade fetches. Self-shadowing is parsed but not yet applied. Tests in `tests/test_alpha_fade.py` ParallaxTests.
- FIXED (PRP alpha rules vs anno-editor model.rs parse_prop): `Decal Detail` now alpha-blends like `Decal`; `Plant` and `Grass` default to MASK cutoff 0.5 when cAlphaRef is absent (explicit cAlphaRef kept); SimplePBR keeps ALPHA_REF 0.3. Test in `tests/test_asset_material_resolution.py`.
- FIXED (glTF fallback/external ORM): `glb_materials.gltf_orm_png` reads metallic from the metal map's red channel (`InitPbr metallicSample.r`), not RGB luma; `glb_materials` no longer applies a guessed 0.55 glass opacity cap (model_glass.fx uses diffuse alpha directly). Test in `tests/test_gltf_metal_roughness.py`.
- FIXED (saved Blender project GLB preview): materials carrying `anno_material_source_xml`/`anno_material_shader_id` (but no `extras.annoRda`) are now treated as raw Anno normal/metal maps, so constant-alpha gloss and non-greyscale metal maps are interpreted like the engine. Test in `tests/test_gl_viewer_post.py`.
- FIXED (static mesh inside a skinned multi-Meta RDM): `rdm_glb` now emits JOINTS_0 = 0 and WEIGHTS_0 = (1,0,0,0) for static records in a skinned build, matching rdm.rs append padding ("static mesh merged into a skinned one follows the first joint"); Blender no longer leaves them unskinned. Test in `tests/test_rdm_in_memory.py`.
- Still open after this pass: night-glow rendering pass (map now stored separately), parallax self-shadowing, model_water DETAIL_MAP_ENABLED / vertex-colour foam, SEPARATE_AO second-UV sampling (RDM formats sampled so far carry one T2h), and ORM export when only a normal map carries gloss.
- Tests: full suite 1515 tests OK under `python -W error`.

## Third fidelity pass: engine lights, IBL, sun paths, glass, night glow, splat normals, PRP trace (2026-12-20)

- FIXED (Gas Power Plant GUID 117547 material caveat: `DisableReviveDistance`, `cAmbientOcclusion`): traced in 1800 shipped effects (`data/shaders/**`, 156 `.fx`/`.fxh`) and the engine readers: `cAmbientOcclusion` is declared/consumed by no shipped effect (material templates come from the effect source via the ANTLR material parser; reader `sub_141ec99b0` reads only template entries), so the engine never reads it (legacy exporter scalar; 206 PRP files, 1,301 CFG materials; e.g. electric_wall_lamp_01 0.486, wooden_box_potato_01 0.991). It is now `prp_fields.ENGINE_UNUSED` -> `ignored` (`ignored_prp_fields` / `ignoredPrpFields`, "PRP ignored by engine" in details), not a "not drawn" caveat. `DisableReviveDistance` is read by the material reader `sub_141ec99b0` as material+0x70 bit 5 (string `0x14520df58`), a world model revive/culling-distance policy flag with no shader consumer; parsed into `disable_revive_distance` / `disableReviveDistance` in CFG/PRP records and classified `scene` (no lone-asset frame effect, not a caveat). Real `electricity_02.cfg` package (21 materials) verified: `uninterpretedPrpFields=[]`, `ignoredPrpFields=['cAmbientOcclusion']`, `_material_caveats` empty; gas_bottle_01.prp's flag is 0 (13 Arctic icefloe decals carry 1). Tests: `tests/test_prp_fields.py`, `tests/test_asset_material_resolution.py`.
- FIXED (CFG LIGHT blocks and point/spot lights were invented): `scene_markers` now parses raw Diffuse.rgba, Falloff, Range, Theta/Phi, Type, Width/Height, scale, ColorGraph keys (rgb x alpha) + GraphDuration, DAYNIGHT_TRANSFORM TimeSlice/FadeTime, AnimateOffset/AnimateSpeed, spot aim (own -Y) and 117 reach (`sqrt(area * Diffuse.a / 0.008)`). `light_color_at`, `light_graph_at`, `day_night_lit`, `light_position_at`, `light_spot`, `light_reach` follow anno-editor `lights.rs` (117 inverse square Yuksel attenuation, 117 colour `pow(rgb*a,2.2)*Diffuse.a*3`, 1800 `GetLightRangeIntensity` power falloff). Viewer uploads 16 lights with mode (1800/117), attenuates with `GetPointLightAttenuation`/`GetLightRangeIntensity`, applies the Type 2 spot cone, and shades with the exact `GetAnalyticalLighting` (Fresnel_Schlick_Spherical, D_GGX, Vis_Schlick, GGX spec, PI diffuse for 1800 / 1x for 117, AO 1 for local lights); no `u_anno_boost`. Tests: `tests/test_engine_lights.py` (21).
- FIXED (Game IBL/LUT): 1800 loads its shipped diffuse/specular panorama cubes + `prefiltered_environment_brdf.dds`; 117 loads `data/base/graphics/engine/brdf/prefiltered_environment_brdf.dds` and a new GGX-prefiltered skylight cubemap baked from its physical atmosphere (`sky_117.json`, 32px/6 mips, `tools/bake_sky_117.py`). Fallback for 1800 without cubes is engine `EnvIrradiance` constant `(0.30,0.37,0.40)`; 117 specular uses `specOcclusion=lerp(SO,ao,roughness)` and `Fresnel_Schlick_Roughness`; 1800 uses `F0*cLgtAmbient*SO*A+B`. 1800 fallback LUT/gradient still available. Shared `engine_analytical_lighting` for sun and local lights; specular occlusion formula verified.
- FIXED (117 tone map output was gamma 2.2 not sRGB): `composite.fx` encodes `Tonemap()` with `functions.fxh ExactLinearToGamma`; shader now does the piecewise sRGB transfer. 1800 `LinearToGamma -> x Exposure -> ToneMappingLite` kept.
- FIXED (glow wrong colour space and 117 deferred semantics): CFG `cEmissiveColor` is gamma; viewer linearises it (`pow 2.2`, default 2 -> 4.59479). 1800 glow = raw linear diffuse (dye-tinted) x linear emissive; 117 deferred glow = albedo (texture x cDiffuseColor x dye) with emissive only scaling the night mask. Implemented the engine night-glow pass: `nightGlowTexture` role loaded/bound, BC7 power-curve fix, 117 G-buffer UserData (`mask*grey(emissive)/4`, 31 steps), `(mask - day_ratio^2)*4`, orange `(0.9,0.3,0)` tint below day ratio 0.9, `cNightGlowBrightness` from ambient (`NightGlowBrightness` read for 1800, 1.5 for 117), day ratio 0 for studio Night world.
- FIXED (sun paths): 1800 `sun_direction_1800` ports `sky.rs` `sun_at` (document `<Time>`, `<LightDirection>`, minute quantisation, 22.5 deg floor, day/night moon), plus `scattering_sun` from `SunColorGraph ^2.2` (no variance tag exists for it; fill `0x141da2ef0`); 117 `sun_direction_117` ports `DayPath` noon azimuth `pi + CamYRotOffset2 + 3pi/4` and `bake_sky_117.py` uses it. Re-baked `app/sky_117.json`. Tests in `tests/test_game_lighting.py`.
- FIXED (glass mismatch): `cGlassReflectivity` parsed (default 0.1); `model_glass.fx psGlass` opacity = diffuse alpha (0 without a diffuse map; cOpacity ignored), albedo saturate(cDiffuseColor*diffuse)*opacity, gloss per game (1800 normal.a*factor; 117 (1+normal.a)*factor with SHADER_AA_SAMPLES 1), lighting gloss lerp(gloss,0,opacity), BRDF_AO off, f0 0.04, no clustered lights, USER_DEFINED_ENV_BRDF (117 `GetAmbientLightDiffuse(N)`, 1800 `cLgtAmbient`) lerped to 0 by roughness, no BRDF LUT for glass, alpha = lerp(mean Fresnel_Schlick(NdotV,cGlassReflectivity)*material_gloss, 1, opacity).
- FIXED (117 splat grounds had albedo only, no normal/gloss): `cfg_text.splat_record` reads layer `cModelSplatNormalTexR/G/B/A` + `cSplatMixNormal`; `glb_materials.splat_textures` binds normals (rebased in package merge), `mesh_viewer` loads `splat_n_*` roles and surface flags; shader computes sharpened weighted normal + gloss alpha, world-tiling V flip and FixSplatMapNormal/combo (`cSplatMixNormal`), `gloss = splatMapGloss`. 115 117 splat materials all carry normals and mixNormal=1.
- FIXED (normal tangent frame): ported `model_common.fxh TangentMatrix` (Mikkelsen surface-gradient frame) replacing the UV-derivative approximation.
- FIXED (back-face culling): engine default CullMode CCW; only cloth.fx / model_cutout / model_volume_cutout / model_street (and clipped cutout volumes) force CullMode NONE. Removed guessed plant/grass/hair/skin/decal/name heuristics; `DOUBLE_SIDED` in info["double_sided"] controls model_pbr/plant/grass/tree/hair/skin/PRP props (117 628 plant + 22 grass with DOUBLE_SIDED=0 now cull). Tests updated in `tests/test_anim_viewer_bugfixes.py`.
- FIXED (Game water lighting): 1800 reflection uses spec cube x BRDF LUT x `fresnelFactor*cLgtAmbient`, `reflected *= max(day,0.4)`, sun highlight uses `cScatteringSunColor`; 117 sun spec uses `GetAnalyticalSpecularGGX`, roughness `max(1-gloss, RemapClamp(viewDist,3,20,0.05,0.15))`, `Fresnel_Schlick_Roughness(0.04)`, spec cube x BRDF LUT. Detail-map / vertex-colour foam / scene-color refraction remain open.
- Tests: full suite 1547 tests OK under `python -W error`. Still open after this pass: 1800 colour-grading LUT/bloom, SSAO/HBAO+, cloud shadows, model fog/atmosphere scattering, 117 eye adaptation, water DETAIL_MAP_ENABLED (6/11 materials) and scene-copy refraction, cloth/hair/skin special BRDFs, per-instance night-glow channel selection (viewer uses R), studio LookDev presentation constants (Game mode uses engine path).

## Texture-quality research + shipped DDS blocks/mip chains in the GL viewer (2026-12-20)

- RESEARCH (highest-quality texture data): both games ship model maps as DDS with a prefiltered mip chain and the engine’s texture-manager quality ladder only changes which `<stem>_<level>.dds` slice is opened (Anno 1800 `settings+0x180 = 2 - tier`; High `Texture=2` -> `_0.dds`, walking finer when missing; `ANNO1800-17-GRAPHICS-SETTINGS.md` §3.9.1). Whole-game scan: 1800 `_0.._4` ladders shrink 4x per level (electricity_02 `electricity_01_diff_0/_1/_2/_3/_4` = 1536/768/384/192/96; `gas_tank_*_0.._4` = 1024/512/256/128/64; `prop_atlas_4k_*_0` = 4096); 117 ships 39,960 `_0` slices plus 87,205 unsuffixed files, and its 12 unsuffixed+`_0` pairs have `_0` at 4x the texels (e.g. `quad0.dds` 512 vs `quad0_0.dds` 1024, `worldmap_hdri.dds` 1024 vs `_0` 2048). Pillow’s BC7 decode of `electricity_01_diff_0.dds` was verified byte-identical to texconv (`R8G8B8A8_UNORM`), and `fuel_station._0` textures in the saved .blend are the game’s real maxima (1280/1536/4096; vehicle 384/512) — no lower slice was selected.
- FIXED (texture-quality slice order): `anno_rda_extract._deps_pick_all` tried `<stem>.dds` before `<stem>_0.dds`, so a source ref (`.psd`/`.tga`) to a texture that ships both unsuffixed and `_0` picked the smaller unsuffixed copy (12 117 textures). Quality candidates now follow the shipped ladder: high `_0`, unsuffixed, `_1`, `_2`; medium `_1`, `_0`, unsuffixed, `_2`; low `_2`, `_1`, `_0`, unsuffixed. Test in `tests/test_dds_mips.py` `TextureQualitySliceTests`.
- FIXED (viewer discarded shipped mip chains and BC blocks): the engine never decodes a model DDS on the CPU — `0x141db9090` parses only the header and copies the compressed block stream (BC7/BC1/BC4/...) with every shipped mip to the GPU (`ANNO1800-05-TEXTURES-DDS-PNG.md` §4.1, `RawDds.cs` in IslandEditor). The Python viewer decoded only mip 0 to RGBA8 and called `glGenerateMipmap`, so it showed viewer-generated mips instead of the game’s prefiltered chain and lost the shipped BC7 compression. New `app/dds_mips.py` parses single-surface compressed 2D DDS (DX10 BC7/BC1/BC2/BC3/BC4/BC5 linear+sRGB, legacy DXT1/3/5/BC4U/BC5U/ATI1/ATI2; rejects cubes/arrays/volumes/non-4-multiple top levels/broken chains like the engine). `gl_viewer._upload_texture` uploads every shipped level with `glCompressedTexImage2D` when the driver exposes the family extension (real probe: RTX 4090 OpenGL 4.6, `GL_ARB_TEXTURE_COMPRESSION_BPTC`, 1536² BC7 11 mips uploaded, no GL error) and only falls back to decoded-PNG `glTexImage2D` + `glGenerateMipmap` when unsupported or the DDS is non-block/broken. Filtering stays engine 8x anisotropic/trilinear (`complete` chains only; `_0.dds` chains are complete), no custom filter.
- FIXED (DDS payload transport to the viewer): `app/anno_asset_browser.py` keeps a bounded DDS cache (`MATERIAL_DDS_CACHE_LIMIT`) populated by the PNG decode path and `decode_image` attaches `.anno_dds` to full-size standalone diffuse images. `rdm_glb.build(..., dds=...)` and `glb_materials.add_texture(png, dds)` embed the original DDS as a second `bufferView` referenced by `image.extras.annoRdaDdsView`; `patch_glb_document` takes `dds_loader` for all material maps (including splat/alpha-fade/water/plant-wind extras); `package_glb` rebases image extras and reuses the DDS view when sharing PNGs across parts (without that reuse the electricity_02 package grew 642 MB; with reuse 227 MB vs 140 MB PNG-only). `mesh_viewer.GlbModel._load_embedded_textures` re-attaches `.anno_dds` for the GL uploader. Viewer-only (`folder is None` build and standalone interactive meshes) embeds DDS; disk exports / Blender staging / static renders stay PNG-only GLBs. Verified real `electricity_02.cfg` viewer package: 30 images, 20 with shipped DDS (86,248,964 bytes), `GlbModel` base colour 21/21 and normal 13/13 images carry `.anno_dds`.
- Tests: new `tests/test_dds_mips.py` (10: parser levels/formats/rejections, quality slice order, GLB extras, package merge rebase, viewer loader) and three upload tests in `tests/test_texture_detail.py`; full suite 1560 tests OK under `python -W error`.
- Still open after this pass: Blender add-on `io_annocfg` converts only mip 0 to PNG (Blender generates its own mips); saved .blend project preview GLBs exported by Blender contain no DDS extras and fall back to PNG + GPU mips; the 4 shipped DDS files with non-4-multiple top levels and non-block/array formats fall back to the decoded path. Other open visual gaps from the third pass remain (1800 LUT/bloom/SSAO/cloud shadows/fog, 117 eye adaptation, water detail maps/scene refraction, cloth/hair/skin BRDFs, night-glow channel selection, studio LookDev constants).

## C4b vertex data (117 GUID 2878 Production Forest Roman Wood) and cam-dependent foliage alpha (2026-12-20)

- RESEARCH/FIXED (false "C4b vertex data on 3 material(s), engine use unknown" caveat on 117 GUID 2878): traced `forest_wood.cfg` -> `tree_strawberry_01_b.cfg` (ShaderID 23 tree material `tree_tint__soap_factorymaterial57_1dbdbb0_0`: `ENABLE_CAM_DEPEND_ALPHA=1`, terrain adaption/local pivots/plant AO 0) and library props `hand_broom_01.cfg` / `frame_saw_03.cfg` (ShaderID 8 `model_pbr.fx`, all vertex-colour flags 0). 117 shipped sources `model_base.fxh:29-38/129-143` declare `VSInModel.Color` only under `VERTEX_COLORED_TERRAIN_ADAPTION`, `VERTEX_COLORED_LOCAL_PIVOTS`, `VERTEX_COLOR_WIND_RIPPLES_ENABLED`, `ENABLE_CAM_DEPEND_ALPHA`, `APPLY_COLOR_ON_LEAFS_ONLY`, `MATERIAL_BLEND_ENABLED`, `PLANT_VERTEX_AO_ENABLED` or `MODEL_TREE_SHADER`; R = trunk/leaf mask (tree), G/B = local pivot offsets, B = terrain adaption intensity when G == 0, A = wind ripples / material blending / tree per-vertex AO. `prp_fields.vertex_data_role` now takes the CFG flags + ShaderID: tree = `tree leaf mask`; ShaderID 8 (and 21/22) with no vertex-colour define = `unused by material shader`; terrain adaption/local pivots = scene-only note; plant vertex AO = `per-vertex AO`; material blend / wind-ripple weights = explicit `(not drawn)` visual caveat instead of "engine use unknown". `cfg_text` records the 117 flags; `glb_materials` extras store `camDependentAlpha`, `plantVertexAO`, `materialBlend`, `windRipplesVertexColor`, `localPivots` and the role; `mesh_viewer` surfaces read them. GUID 2878 summary is now a single note (`terrain adaption weights, tree leaf mask, unused by material shader (data, not colour)`), no visual caveat.
- FIXED (117 `ENABLE_CAM_DEPEND_ALPHA` foliage cards not thinned at grazing angles): ported `functions_vegetation.fxh:28-48 ComputeCameraAngleDependentAlpha`: `abs(dot(normalize(cross(ddx(posWS), ddy(posWS))), normalize(cam - posWS)))`, `LinearStep(0.30, 0.10, ndotv) * leafMask` (C4b R), subtracted from texture alpha (`max(0, alpha - subtract)`) before the alpha test (model_common.fxh:576/658-660, GetDiffuseColor). `plant_wind_117.corner_floats` now carries the effective C4b R leaf mask in `a_wind3.z` (1.0 when the attribute is absent, matching wind) and raw C4b A in `a_wind3.w`; plant_wind_1800 GLSL exposes `v_color_leaf` / `v_color_alpha` to the main and skinned fragment shaders. Real `forest_wood.cfg` package render verified: 26,686 triangles / 28 materials, tree material role `tree leaf mask`, `cam_dep_alpha=1`, render OK in Game and Forest worlds.
- FIXED (117 `PLANT_VERTEX_AO_ENABLED` per-vertex AO not drawn): ported `functions_pbr.fxh:215-226`: `vertexAO = saturate(1 - (1 - C4b.a) * cPlantAOIntensity)`, `aoFactor *= vertexAO`, `albedo *= lerp(1, vertexAO, cPlantAoOnAlbedo)`; CFG/`model_plant` fields `cPlantAOIntensity` (default 1.0) and `cPlantAoOnAlbedo` (default 0.0) reach `plantWind` and the fragment uniforms `u_plant_vertex_ao` / `u_plant_ao_intensity` / `u_plant_ao_on_albedo` (105 117 CFGs set the flag).
- Still open after this pass: 117 `MATERIAL_BLEND_ENABLED` (917 materials; second diffuse `c2ndModelDiffTex` + `GetMaterialBlendFactor`) and `VERTEX_COLOR_WIND_RIPPLES_ENABLED` (173; `input.VertexColor.a` scales wind-ripple strength) are parsed and reported as `(not drawn)` visual caveats but not rendered. `APPLY_COLOR_ON_LEAFS_ONLY` multiplies `GetObjectColor(instanceData)` (per-instance colour, not available for a lone asset; material `cDiffuseColor` already applies to the whole mesh as in `model_common.fxh:731`). Terrain adaption/local pivots remain scene-only notes.
- Tests: new `tests/test_c4b_117.py` (8), `tests/test_prp_fields.py` (+3 role/caveat tests), `tests/test_plant_wind_117.py` (+2 C4b varying/layout tests). Full suite 1572 tests OK under `python -W error`.

## Material blending and wind ripples (117 / 1800 ShaderID 8) (2026-12-20)

- RESEARCH (whole 117 CFG scan): 917 materials set `MATERIAL_BLEND_ENABLED=1` (all ShaderID 8 `model_pbr.fx`; 913 author `c2ndModelNormalTex`; 242 set `MATERIAL_BLEND_NORMAL_MAP_ENABLED=1`; 635 set `HEIGHT_MAP_ENABLED=1`, of which 578 use a real height map and 57 the shipped `default_height.png`; `cMaterialBlendModifier` ranges -1..0.634). 3245 117 materials set `WIND_RIPPLES_ENABLED=1` (all ShaderID 8; all bind `clothripple01_1404.psd`; 58 set `VERTEX_COLOR_WIND_RIPPLES_ENABLED=1`, 3187 do not). Evidence: 117 `model_common.fxh:245-258/670-681/762-808`, `functions_pbr.fxh:258-265/1218-1240`, `functions_environment.fxh:7-70`; 1800 `functions_environment.fxh` uses the same ripple formulas without the 117 vertex-colour weight. `BlendSplat` = `saturate(sharpness * (saturate(a) - 1) + (sharpness + 1) * coverage)` (`functions.fxh:2287`), `LinearStep` = `saturate((x-min)/(max-min))` (`functions.fxh:123`).
- FIXED (117 MATERIAL_BLEND_ENABLED second diffuse/normal layer not drawn): `cfg_text.material_records` now reads `MATERIAL_BLEND_NORMAL_MAP_ENABLED`, `cMaterialBlendModifier`, `c2ndModelDiffTex`, `c2ndModelNormalTex`, `HEIGHT_MAP_ENABLED`, `cHeightMap`; `glb_materials` binds the second diffuse/normal (`secondDiffuseTexture`/`secondNormalTexture`) and the height sampler (`heightMapTexture`, including the shipped `default_height.png` fallback only when material-blend height needs it; other engine placeholders stay ignored), with DDS payloads and prefetch; `package_glb` rebases the new texture slots. Viewer shader (`u_material_blend`, `u_material_blend_modifier`, `u_material_blend_normal`, `u_material_blend_height`, units 29-30): `blendFactor = saturate(C4b.a + modifier)`, height `saturate(4*((1-height)-1) + 5*blendFactor)`, linear diffuse `mix(primary, second, factor)` before `cDiffuseColor`, normal sample `mix(primary, second, factor)` before glow/gloss/normal decode, and day glow from the blended normal blue with `FixBC7GlowArtifacts` (`model_common.fxh:799-806`).
- FIXED (WIND_RIPPLES_ENABLED normal + vertex ripple not drawn, both games): `cWindRippleTex` is bound as role `wind_ripple`; vertex shader mode 6 carriers (117 C4b users and 117/1800 ripple meshes) apply `ApplyWindRipplesVS` in game space: two `textureLod(..., 2.0)` samples of `coord * 0.5`, offset = product of green channels in -1..1, ground fade `LinearStep(0, 0.3, positionOS.y)`, displacement along wind direction x `cWindRippleMeshIntensity` x `min(windStrength, 1.5)`; 117 `VERTEX_COLOR_WIND_RIPPLES_ENABLED` scales `windStrength` by C4b alpha. Fragment shader applies `ApplyWindRipplesPS`: two hardware samples at wind-ripple coords, product of unbias normal RGB, `normalWS.xy += rippleNormal.xy * cWindRippleNormalIntensity * saturate(windStrength)`, normalize; X sign and world XZ coords are converted back to game space through the package mirror. Shadow depth pass applies the same vertex ripple. `plant_wind_1800.MODE_C4B = 6` carries `a_wind0.z = positionOS.y`, `a_wind1.z = mirror`, `a_wind3.z/w = C4b R/A` without swaying the mesh (`note_c4b_triangles`).
- FIXED (roles/caveats): `prp_fields.vertex_data_role` now names material-blend and wind-ripple weights as drawn roles (only the vertex-colour ripple flag without `WIND_RIPPLES_ENABLED` stays `unused by material shader`), so 117 ShaderID 8 materials with these layers no longer show false `(not drawn)` visual caveats.
- Verified real 117 packages: `caeso_depot_building_01.cfg` (blend + height + second diffuse/normal maps bound) and `fireplace_01.cfg` (wind-ripple material with ripple texture and mode-6 carrier) build, load and render OK in Game and Forest worlds; `caeso_generic_tower_01.cfg` (material blend normal flag 1) and `celtic_townhall_ruin.cfg` (9 blend materials, height blend) build and load with the expected surface flags and bound maps. `default_height.png` resolves to the shipped `default_height_0.dds`.
- Tests: new `tests/test_material_blend_ripple.py` (13: CFG records, GLB extras and texture binding incl. default height placeholder, package rebase, surfaces, mode-6 layout, shader formulas) and two GL readback tests in `tests/test_plant_wind_1800.py` (mode-6 C4b varyings/mirror; ripple VS offset incl. C4b alpha weight and ground fade); updated `tests/test_prp_fields.py`. Full suite 1587 tests OK under `python -W error`.
- Still open after this pass: third-pass visual gaps remain (1800 colour-grading LUT/bloom/SSAO/cloud shadows/fog, 117 eye adaptation, water detail maps/scene refraction, cloth/hair/skin BRDFs, night-glow channel selection, studio LookDev constants).

## Sampler anisotropy read from game defines / installed 117 exe (2026-12-19, third pass)

- FIXED (`gl_viewer.ENGINE_MAX_ANISOTROPY = 8.0` removed): 1800's `MAX_ANISOTROPY` is read from shipped `data/shaders/include/defines.fxh` (`8`, via shader_defines); 117 does not define it in shader text, so `app/engine_sampler.py` reads the installed Anno117.exe static-sampler table. Re-located on the installed (newer) 117 build: 13 entries × 0x20 at `0x145571868` (copy `0x14558fb18`), fields at +0 filter, +1..+3 address modes, +4 border, +5 comparison, +6 u16 max anisotropy; entries s7..s10 are anisotropic ×8. All 13 entries are validated before the value is used; a mismatch logs `NF-SAMPLER-STATE` and yields None (no number substituted).
- FIXED (`MeshViewer` renderer initialization): `renderer.max_anisotropy = gl_viewer.engine_max_anisotropy(self)` is set before texture upload; `_configure_texture` clamps the engine value to the GL driver maximum. Tests construct renderers directly with `max_anisotropy` set.
- Tests: new `tests/test_engine_sampler.py` (3); updated `tests/test_texture_detail.py`; full suite 1622 tests OK under `python -W error`.
- Still open: remaining typed constants in lighting/sea/wind/particles/PRP classification and the hand-written GLSL renderer.

## 1800 PRP material template merge (engine behaviour) (2026-12-19, fourth pass)

- PORTED (1800 effect templates): `material_params.load_fx_schema` now also stores `effect_templates[effect_path]` from the preprocessed effect source, with keys split into components exactly as the engine property reader `sub_141ecd7f0` reads them (`color -> .r/.g/.b`, `float2/3/4` and `int2/3/4 -> .x/.y/.z/.w`). Component suffix literals are read at run time from installed Anno1800.exe (0x14520db80.., 0x14520dbc0..), alongside the grammar/type literals. 89 effect templates are produced from the installed 1800 archive (e.g. prop_plant.fx 22 keys, prop_simple_pbr.fx 20, prop_terrain.fx 18, model_pbr.fx 41).
- PORTED (PRP material merge, `sub_141e7ba20` / `sub_141ec99b0` semantics): `prop_assets._merge_engine_material` resolves each PRP `<Material>` as engine template defaults overridden by document keys; `prop_material_records`/`prop_assets_from_root`/`PropSource` take the schema and effect path, and the browser supplies them (`glb_materials.prop_shader` -> shipped effect path, `archive.material_schema` -> effect template). Raw document fields stay in `prp_settings` for audit/classification, while material values (`cDiffuseColor.r/g/b`, `cAlphaRef`, `cEmissiveColor`, `cOpacity`, textures, flags) are read from the merged engine material.
- Tests: `tests/test_material_fx1800.py` (+2: component template defaults, PRP merge); full suite 1624 tests OK under `python -W error`.

## Engine material template defaults in the real CFG path (2026-12-19, fifth pass)

- PORTED (engine material reader defaults): `cfg_text.material_records(..., game, install_root)` now builds the engine template defaults per CFG MATERIAL chunk. 117: defaults from the `.fxm` classes named in the chunk's `[Class]` group tags (`ModelCommon`, `PhysicallyBasedSubstance`, `ModelPlant`, ...). 1800: defaults from the effect's shipped template (`schema.effect_template(effect_path)`, effect path resolved through `effect_lookup` by owner class + ShaderID). Every material value read by the record path (`DIFFUSE_ENABLED`, `cDiffuseColor`, `cSpecularColor`, `cOpacity`, `cGlossinessFactor`, `cGlassReflectivity`, `cDiffuseOpacity`, `cAlphaRef`, dye/blend/height/vertex-colour flags, wind-ripple/material-blend fields, emissive colour) now falls back to the engine template default when the CFG omits it. `AssetBrowser._material_records_for` passes game/install root.
- The real PRP path (`prop_assets` + browser) already merges `effect_template` defaults over document values; the browser supplies schema and prop-effect path.

## decal_pbr ground materials lost normal / metal / height / parallax maps (2026-12-20, thirteenth pass)

- CAUSE: `package_glb.decal_spec` read only the decal diffuse/color/opacity and `_write_decal_glb` wrote a textured 2x2 plane with no normal, metallic or height map. A CFG Terrain DECAL material (ShaderID 1 `decal_pbr.fx`, e.g. 1800 `agriculture_09` Hunter's Cabin: NORMAL_ENABLED=1, METALLIC_TEX_ENABLED=1, HEIGHT_MAP_ENABLED=1, PARALLAX_MAPPING_ENABLED=1, cParallaxScale=4.667, SELF_SHADOWING_ENABLED=1) therefore rendered with a constant geometric normal and no parallax: the ground looked like a flat painted sheet, while the RDM parts around it had full PBR channels.
- FIX (`app/package_glb.py`, `app/anno_asset_browser.py`): `decal_spec` now keeps the DECAL block's `cfg_text.material_records` (with archive schema/game/install_root when available); `_write_decal_glb` runs the finished decal GLB through `glb_materials.patch_glb_document` (same contract as RDM parts) so normal (with gloss alpha + normal-blue glow), Anno metal/AO, height map/parallax and gloss extras are bound, while preserving decal `terrainDecal`, `shaderName` and `baseColorFactor` opacity (diffuse.a * cDiffuseOpacity) and keeping the glTF metallicFactor=1.0 for a bound metal map.
- VERIFIED: headless build of 1800 `agriculture_09` package (12,355 triangles, 28 materials): decal material info `terrain_decal=True`, `shader_name=decal`, `has_normal_map=True`; surface `has_normal=1, normal_alpha_gloss=1, has_mr=1, mr_packed=0, has_glow=1, has_parallax=1, parallax_scale=4.667, parallax_self_shadow=1`; maps loaded normal / metallic_roughness / glow / height_fade (1280 px). Tests: `test_decal_package` (7), `test_terrain_cutout_decals` (9) pass.

## 117 texture tiling, offset, rotation and flip (ENABLE_UV_TRANSFORM) (2026-12-20, seventeenth pass)

- PROVEN in the shipped `model_common.fxh`: `ApplyUVTransform` (:224) changes the UV every material map samples with; `ApplyUVTransformToNormalTS` (:859) flips the tangent normal and turns it by -cTexRotation, without tiling. `functions_parallax.fxh` samples heights wrapped in 117, clamped in 1800. 1,173 shipped materials in 771 CFGs change their UVs this way; it was ignored in the viewer and in Blender.
- CHANGED: `app/uv_transform.py` (same file in the add-on) holds the formula. The GLB keeps raw UVs and carries the setting as `extras.annoRda.uvTransform` and `KHR_texture_transform`; the viewer applies it to the UVs, the normal step and the 117 parallax wrap; the add-on puts one Mapping node before a material's textures.
- CHECKED on `governors_villa_02`, `field_lavender` (270 degrees about the centre) and `residence_tier02_shack_01` (offset, uneven tiling, flip V): viewer UVs equal the shader formula; in headless Blender 5.3 every texture of the transformed materials is mapped, worst error 4e-7, by GLB and by add-on; the add-on exports the 12 materials unchanged. The shack's roof, invisible before, is drawn. Full suite 1,669 tests OK.

## View and light directions of decal parallax (decal_pbr.fx, both games) (2026-12-20, eighteenth pass)

- PROVEN (shipped shader): `decal_pbr.fx` takes ViewTS/LightTS in the decal's own untransformed frame, multiplies y by the vertex value `Aspect`, and in 117 applies `ApplyUVTransformToDirectionTS` (view: after Aspect; light: before it). It is the only shader that calls it; models use the transformed frame (`NO_TANGENT_FRAME_EXPORT` is always defined).
- PROVEN (exe): Aspect = size.x / size.z, written at vertex +0x34 by the decal mesh builder: Anno1800.exe `0x141e6a490`; Anno117.exe `sub_142569680` (divide `0x1425698b5`, store `0x142569974`; caller `0x14256ade0` passes components 0 and 2 of the size vector). 117 addresses are from the analysed copy, not the newer installed exe. That the vector is the CFG's `Extents` is INFERRED.
- CHANGED: `package_glb.decal_aspect` -> `annoRda.decalAspect` -> `gl_viewer` `parallax_direction`.
- SCOPE: 3,344 height decals in 117 and 1,455 in 1800; on 551 and 380 the directions differ by more than 5% from before. Only 57 of those have a UV transform, the rest are non-square.
- CHECKED: `stone_bridge_transition`, `beach_decal_01` (117) and `earth_street_01` (1800) rendered against the formula written out with axes taken from the mesh: 0 pixels differ for view and light; all decal pixels differed before.

## Edge smoothing (both games) and Anno 117 sharpening (2026-12-20, nineteenth pass)

- ADDED: `gl_antialias.py` + `gl_targets.py`: the frame is drawn at 8x (top step of the 1800 menu; 4x, 2x or off when the driver refuses). With effects, every 1800 sample is tone mapped before averaging, as `psBloomCombineAA` does. Display > Edge smoothing switches it off.
- ADDED: `gl_sharpen.py` + `sharpen_117.py`: port of `csAmdOldCasSharpenOnly` on the scene-linear frame before tone mapping. Water and detected edges are left alone as in the game. Pixels beside the empty backdrop are also left alone (viewer rule: the backdrop is not scene light).
- CHANGED: Anno 117 under the game's light always draws through the linear target (`gl_hdr.py`), so its decals and glass blend in linear light even without effects.
- CHECKED: 117 `food_bakery`, 97,039 pixels against the formula on the CPU: largest difference 0.002 linear (half-float precision). 1800 `food_01`: 3.06% of pixels changed by smoothing, 0 by the sharpening code. 3800x1951 on an RTX 4090: 4.3 ms without, 5.4 ms with smoothing.
- FIXED while testing: with smoothing off, an old smoothed frame replaced each new one (a reused local name in `render`). Covered by `ToggleTests`.
- CHECKED: display scaling. With the app's `enable_dpi`, window and drawing size are both physical pixels at 150% scaling.
- DONE (2026-12-23, `gl_antialias.SceneAntialiasing.resolve`), was OPEN: smoothed edges were too bright. The last averaging went straight into the window, where the graphics driver brightened it (half white, half black: 0.737; off-screen 0.498). Anno 1800's psBloomCombineAA takes the plain average. The frame is now averaged off-screen and copied. MEASURED: the window equals the plain average on every pixel (1800 South America and Arctic, 117 Celtic); against the old picture 0.9 to 2.6 % of the pixels changed, nearly all darker, by at most 80 of 255. That includes 117 and the ground grid's lines. If the driver refuses the off-screen picture, the old way is used and logged. Seen on one computer; other drivers may not have brightened.

## User settings against the shaders (investigation, no code changed) (2026-12-20, twentieth pass)

- FOUND (117 softer than the game): `model_common.fxh` `GetDiffuseColor` samples the colour texture with gradients x 0.5 in deferred shading, x 0.8 in forward. The viewer uses plain `texture()`. Earlier passes checked only `cUpscaleMipBias` and missed it. Anno 1800 has no such factor.
- MEASURED: `food_bakery` at 1600x917, mean absolute Laplacian of green, plain against x 0.5: 9.64 to 11.72, 14.90 to 17.84, 14.73 to 16.66 and 13.47 to 15.39 at 1x, 2x, 4x and 8x zoom. Repeat runs were identical. In-memory shader copy, every mesh, one asset.
- FOUND (117 colours): the region's colour table is not applied. It shifts mid grey from 99, 99, 99 to 104, 94, 88 (Roman) or 91, 97, 109 (Celtic). Details and open points in `shaders-117-1800.md`.
- CORRECTED: the user's Anno 117 has Upscaling 1 (DLSS, Quality), so the game skips CAS there. The sharpening from the nineteenth pass matches Upscaling 0.

## Anno 117 texture level and colour tables (added) (2026-12-20, twenty-first pass)

- ADDED: `texture_detail_117.py` reads each effect's gradient factor from the shipped shaders (deferred value). 0.5 for `model_pbr`, `model_plant`, `decal_pbr`, `model_decal`, `model_street`, `model_skin` and others using `GetDiffuseColor`; 1 for trees, glass, cloth, water and terrain decals. `gl_viewer` samples the colour texture with `textureGrad`.
- ADDED: the region's colour table between sharpening and tone map (`color_grade_117.py`, `exr_image.py`, `gl_color_grade.py`). Weights and open points: `shaders-117-1800.md`, "Colour grading tables".
- CHECKED: drawn pixels against the formula on the CPU, worst difference 0.75 of 255: `food_bakery` (Celtic table, 39,564 pixels, mean change by the table 13.1) and `board_games` (Roman table, 57,590 pixels, 9.5). Anno 1800 `food_01` at two zooms: 0 pixels differ from before. Frame time at 1600x867 within 0.3 ms of before.
- CHANGED afterwards, on the user's choice: assets under `roman_celtic` get the Roman light and table. The `food_bakery` check above was made with the Celtic table.

## Ambient occlusion of Anno 1800 (2026-12-21)

User: "Build darkening first".

- PROVEN (Anno1800.exe and ambient_ssao.fx): pass `0x141dc28d0`, constants `0x141dc4120`; linear depth, 16-way de-interleaved occlusion (8 directions, 4 steps, jitter from the C runtime's rand with seed 0x17317), re-interleave, blur X, blur Y, power. The scene combines it with the material's own AO as the mean of min(a, b) and a * b, then AOIntensity.
- NOW (files split since: the shared parts are `occlusion_numbers.py`, `ssao_glsl.py` and `gl_ambient_occlusion.py`, 1800's passes `gl_ambient_occlusion_1800.py`): `app/ambient_occlusion_1800.py` reads the numbers from the exe and the far plane from enginesettings/default.xml; `app/ssao_shader_1800.py` respells the shipped shader text as GLSL at run time; `app/gl_ambient_occlusion.py` runs the passes. Only in Game shading of 1800; always on there, without a switch. An unreadable number or shader means no occlusion and an NF report. The Display toggle's old approximation adds no darkening while the game's is on.
- WHO TAKES PART: buildings (model_pbr) cast and receive; plants and grass cast only; ordinary SimplePBR props, cloth and glass do neither; props with `<ForceZPrePass>` (quays) cast only; CFGs with RenderPropertyFlags bit 22 do neither.
- MEASURED: against an independent CPU version of the HLSL, 2 models, 6 views, all sizes modulo 4: raw occlusion differs by at most 1/255 from the same depth. agriculture_colony01_01: 8 % of the pixels darker than 0.9; frame time 5.9 ms with and 5.8 ms without. Anno 117, Studio, Rendered and orthographic pictures were identical to the version before.
- FIXED in review: `dict.get` never asked for the wind and ripple uniforms, so plants stood still in the occlusion; terrain cut-outs (pools, pits) were covered by the ground decal; back faces hidden in the picture still darkened it.
- APPROXIMATE: ground decals stand in for the island terrain. Scene depth is D24, the game's is INFERRED D32F.
- TESTS: `test_ambient_occlusion_1800` (10); suite 1,827 OK.

## Material and Rendered as in Blender (2026-12-21)

User: "Rebuild both", "how material botton needs to function", "Add the controls".

Source: Blender 5.3's own code (`rna_space.cc`, `space_view3d.py`, `eevee_lookdev.cc`, `eevee_world.cc`, `eevee_surf_world.bsl.hh`, `eevee_lightprobe_sphere_bake.bsl.hh`) and its shipped studio worlds (CC0).
- **Shading rebuilt.** A studio world is split as EEVEE splits it: what is brighter than `sun_threshold` is one sun with a shadow, the rest a second-order sky (`app/studio_worlds.py`, generated). Mean colours against Blender renders of the same worlds differ by 4.6 to 12.0 of 255.
- **Controls added** ("Lighting..." beside the world list, `app/studio_controls.py`): Scene Lights (the asset's lamps), Scene World (the game's own light), World Space Lighting, Rotation, Strength, World Opacity, Blur, with Blender's ranges and start values (0, 1, 0, 0.5, on). Material starts with Scene Lights and Scene World off, Rendered with both on; only these two are kept per mode, the studio world and its settings are shared, as in `View3DShading`. The settings stay when another asset opens; a restart resets them.
- **Rules** (`app/studio_lighting.py`): Rotation and camera-following light turn sky, sun, shadow, smoke light and picture with one matrix. `tools/studio_worlds_from_blender.py` writes the sharp pictures (`app/studio_pictures/`, 1024x512, 1.1 to 1.9 MB each); `app/gl_studio_blur.py` blurs them on the graphics card with EEVEE's own filter when the world or the strength changes (about 1.2 ms; against the earlier CPU-made levels: mean difference 0.08 to 0.14 %, worst 0.4 %). `app/gl_studio_background.py` draws the result into the scene-linear frame; above Blur 0.84 it passes into the first-order sky, dampened as Blender does so it no longer turns black opposite a strong sky. Every shaded studio frame takes the HDR route. In a parallel view the whole background is one colour, as in Blender.
- **Changed with it:** a studio frame with see-through pixels now merges with the window colour as Blender's viewport does (tone map, then add the background in linear display light); game light is unchanged.
- **Measured** on production_colony02_36 (1800): pixels changed against the start values: Strength 2 31.7 %, Rotation 120 25.5 %, camera-following 28.5 %, opacity 1 69.1 %; 7 to 14 ms per frame, 118 to 177 ms once when a world's picture is first shown.
- **Limits:** reflections use the smooth sky, not the picture; AgX is an approximation; the sun's penumbra is a viewer choice (Blender: 0.526 degrees); the controls were checked against Blender's source, not against a picture of its viewport.
- `test_point_light_formulas_are_in_the_shader` expected three lit branches; the rebuild merged the two studio ones, so it now expects two.

## 117 lamps shone too far and too bright (2026-12-22)

- Cause: `scene_markers` left LightFactor out, so every 117 lamp reached 5 times too far and was 25 times too bright.
- PROVEN (installed Anno117.exe): reach = scale x sqrt(area x intensity x LightFactor / LightFalloffEps) at `0x142330342`; **[Job 190, confirmed 2026-12-29 with correction: Type 0/2 metric is `max_scale²` (`0x142330227`), so `reach = max_scale * sqrt(Diffuse.a * LightFactor / LightFalloffEps)`, no extra outer scale; person torches a=0.2 give exactly max_scale; see "Job 190".]**
  colour x LightFactor at `0x14232fdd1`; colour x 3 at the upload, `0x14258510e`. globals.xml: LightFactor 0.04,
  LightFalloffEps 0.008.
- PROVEN 2026-12-23 (both Anno117.exe builds): the colour counts Diffuse.a twice. The LIGHT reader multiplies rgb by it
  (`0x142330693` to `0x1423306bb`), the update raises that to 2.2 (`0x14232ec3c`) and multiplies by it again (`0x14232ec7b`).
  `light_color_at` does the same, so the 117 Rudolph (red, 5) really floods itself with red; 1800's reaches 0.02 units.
  Installed exe: `0x1423317c3` to `0x1423317eb`, `0x14232fd6c` and `0x14232fdab`. **[Job 190, confirmed 2026-12-29; old-build addresses 0x142330693..6bb, 0x14232ec3c, 0x14232ec7b are not today's; see "Job 190".]** Both functions and the power function were
  compared whole in Binary Ninja (`IslandEditor-Old/tools/binja/queries/compare_build.py`): 1,798 instructions, equal but for two
  moved jump tables. The installed addresses noted here on 2026-12-22 for reach and LightFactor were wrong and are corrected.
- Fix: `app/lamp_rules_117.py` reads all three at run time. When one is missing it is reported and the lamps stay dark.
  Anno 1800 lamps are unchanged.
- Data: 6,683 lamps in 1,073 shipped CFGs; median reach was 6.6 units, now 1.3 (before scale; median authored Range 1.0).
- Measured on one asset, the Celtic dairy in the Night world: lamps change 2,424 pixels (102,954 before).
- Tests: full suite 2,156 OK.

## Random choices are the games' own (2026-12-22)

User: "we dont gues. we do it based on the game rules".

- CAUSE: people were drawn from an invented seed (the CFG path) with Python's dice; clothing colours came from a path hash;
  lit windows were always the red channel; an 1800 object drew only its first `VariationEnabled` container and its first prop.
- RULES (PROVEN per game): feedback people: `docs/shared/engine/feedback-actors-timing.md` §16. Model number: four TEA rounds of the
  model object's address; 1800 `0x141caa610` value % 3 at bits 5-6 (model_base.fxh GetRandomValue), 117 `0x1424b4630`
  (installed `0x1424b59ca`) three bits (functions_model.fxh:129): palette column = number % width (model_common.fxh:989,
  so columns from 8 on never show), window channel = number % 3 (:886); 1800 the number itself (:478).
  1800 containers `0x141cbc9f0`: value % 100 < VariationProbability shows prop value % count, else none; each on its own.
- An address has no meaning outside its run, so the viewer draws an evenly spread number per placed model and keeps it
  while the app runs (`model_random.py`).
- COUNTED: 773 CFGs of 1800 have `VariationEnabled` containers, no 117 one. No shipped `.fc` of either game uses asset groups.
- CHECKED: 117 bardic_hall_01, pasture_camels; 1800 workshop_07, agriculture_colony01_01, park_props_system_1x1_17, each
  built twice in one run: equal. Numbers measured, pictures not compared with the game.
- A CHANGE OF STATE KEEPS THE PEOPLE (PROVEN): a person is chosen only while the place is empty (1800 `0x144033e10`, 117
  `0x144572540`), and the spawner does not look at the state. So the State picker changes what they do, not who they are.
- A person keeps its clothing colour too: its models are numbered by the person, not by how many equal ones are shown
  (found by the second review: 363 of 760 people of coliseum_medium changed clothes with the state).
- A container without VariationProbability takes the constructor default (100, `0x141cbe660`); no shipped file needs it.
- Another level of detail keeps colours and windows too. A mesh shown on its own keeps its number while the app runs.
- LIMIT: a static Blender picture stored on disk by an earlier run shows that run's people and colours. The Blender 3D
  button draws colours of its own (as many numbers as the game has), so they differ from the viewer's.
- TESTS: `test_feedback_random`, `test_model_random`.

## Every asset in the light of its own region (2026-12-22)

User: "Yes, both games".

- CAUSE: 1800 showed every asset in `moderate_01`; 117 picked its ambient from words typed in for the path.
- FIXED: `region_ambients.py` reads both links from the open game. An asset's regions: `AssociatedRegions` of the asset, its
  parents, its template, else the default of the Building property. A region's ambient: `GlobalAmbientName` in the
  `gamedata.data` of its first map template (`MapTemplate`: TemplateRegion, TemplateFilename).
- FOUND, each game from its own files: 117 Roman `amb_roman_01`, Celtic `amb_celtic_01`, Egyptian `amb_egypt_01`. 1800
  Moderate `moderate_01_day_night`, Colony01 `south_america_caribic_01`, Arctic `dlc03_01`, Africa `colony_02`. The other
  maps of a region name the same one, except one Celtic map (`amb_egypt_01`) and two special maps of 1800.
- COUNTED over all graphics CFGs: 220 of 19,444 change their light in 117 and 2,353 of 7,867 in 1800. Before, 189 and 451
  models stood in a region their data does not list; now none.
- VIEWER'S CHOICE: an asset of several regions takes the one its path names, else the first.
- INFERRED: 17,927 CFGs of 117 and 5,723 of 1800 belong to no asset with a region. They are placed by the names in their
  path, else in the first region. The log line "ambient of the region" gives the reason.
- 117 VOLCANO: a phase that plays the shown sequence brings its own ambient (eruption: `amb_roman_dlc01_eruption_01`).
  APPROXIMATE: it is shown throughout, without the blends and the phase's later ambients.
- `sky_117.json` is keyed by ambient and holds the two volcano ambients too; `tools/bake_sky_117.py --missing` adds new ones.
- NOT FOUND: the eruption's colour table (`roman_dlc01_02_hdr.exr`) is not in the archives, so that view has none (logged,
  NF-COLOR-TABLE-117). It crashed the view at first: `AssetBrowser._entry_bytes` was defined twice and the second one
  raised for a missing file. The second one is removed.
- TESTS: `test_region_ambients`, `test_game_lighting`.
- DONE (2026-12-23), was OPEN: 1800's colour table is not applied. See "Colour table of Anno 1800 (2026-12-23)".

## Colour table of Anno 1800 (2026-12-23)

- DONE (2026-12-23, `color_table_1800.py`, `gl_hdr.graded_1800`), was OPEN: the ambient's colour table (`<LUTTexturePath>`) is applied. Old World and Africa use `moderate_mr.png`, the Arctic `colony03_lut_02.png`, South America has none.
- PROVEN in Anno1800.exe (class CPostColorGrading, inside CPostEffectManager at +0x1f0): 0x141ee47e0 creates a 32x32x32 texture in format 6 (not sRGB in the format list 0x1451ebf40) and asks for the file; 0x141ee49d0 copies the bytes of the image's top left strip unchanged: red = column in the tile, green = row, blue = tile. The shipped `color_reference.png` read this way gives every colour back within 0.52 of 255 (rounding).
- PROVEN: 0x141e95bc0 gives the first table the share min(1, value / 100). The session starts the value at 100 (0x141dbb0db); only the script function 0x141c688f0 changes it. So `<LUTTexturePath1>` has share 0. 0x141ee4120 sets the share to 0 while a file is not loaded.
- PROVEN (`default.pfx`, `posteffect_colorgrade.fx`): the lookup comes after BloomCombineAA, on the averaged, finished display colour, without a half texel offset. That differs from 117, which grades the scene light before its tone map. Every number is read from the exe with its instruction checked; anything missing gives no grading and `NF-COLOR-TABLE-1800` in the log.
- MEASURED on `residence_colony01_tier01_01`: against the rule worked out in Python from the shipped table, the middle error is 0.54 (Old World) and 0.58 (Arctic) of 255, 99 % of the pixels are within 1.1, about 30 of 54,000 are over 2. Average shift: -2, -3, -4 (Old World), -13, -2, +9 (Arctic). South America and 117 (Celtic and Egypt) are identical to the pixel.
- Side effect: an 1800 frame with a table is always drawn in scene light first (`gl_hdr`), also without effects, and its edge samples get the game's plain average.
- NOT CHECKED: no comparison with a game screenshot. The game's dither before the table is not drawn. 20 ambients name `.psd` files that are not shipped; how the game resolves those is UNKNOWN, and no region's own ambient does.

## Anno 117 materials without a colour texture (2026-12-23)

- DONE (`null_texture_117.py`, `glb_materials.py`): the coal buckets of Military Roman Weapons (GUID 3170) were white. Their material switches `DIFFUSE_ENABLED` on but has no `cModelDiffTex` tag. The viewer put `default_model_diffuse_0.dds` (white) there; the game samples zeros. Shader 8 discards pixels below alpha 0.3, so the game draws nothing. No colour is made up for them.
- PROVEN in the analysed Anno117.exe: the value reader 0x142618250 (case 0xe) starts from an empty path and always overwrites the parameter's `.fxm` default with what it read. The loader 0x14ae7bca0 turns an empty path into no texture. 0x1426128e0 writes slot 0 for that. 0x142401fe0 puts an entry without texture in slot 0 and fills all 0x8000 slots with the device's `DefaultTexture` (+0x298). 0x1423873f0 makes that one from 0x180 zeroed bytes in format 5, which the table 0x146bd6520 maps to 28 (R8G8B8A8_UNORM).
- PROVEN (`model_common.fxh`): `GetDiffuseColor` takes the sample as it is, and `AlphaTest` runs in the depth pass and in the colour pass.
- PROVEN in the installed exe too: 0x142403130, 0x142388520, 0x142389d50, 0x142613a30 (slot 0 and its texture) and 0x1426193a0 (value reader) are the same code; the loader 0x14afcca60 has the same empty-path branch, only its filler instructions differ.
- COUNTED: 36 of 90,039 materials in the 117 CFGs, in 32 files: coal props and heaps, quay nets, tent parts, sling, pouch, a few decals. `sling_01` and `pouch_01` consist of nothing else and show empty.
- 1800 is unchanged: its reader is not decoded for this case. Only five materials of the world map (ShaderID 17) are in the same state.
- NOT CHECKED: no comparison with a game screenshot. A texture that is named but not shipped: see the next section.
- TESTS: `test_null_texture_117` (both games).

## Anno 117 pictures that are named but not shipped (2026-12-24)

- PROBLEM: `granite_blocks.cfg` stood on a white sheet. Its DECAL names `residence_tier01_estate01_ground_diff.psd`, which no archive has.
- DONE: a ground plane without its picture is left out in both games and listed under Dependencies (`_collect_cfg_package_nodes`). In MODEL materials such a texture is now zeros in 117 as in 1800 (`null_texture_117.mark`); it was white.
- PROVEN in the analysed Anno117.exe: the name makes a texture object all the same (0x142603490, 0x142602b60; its size +0xa4 stays 0 when the file is not found). 0x1423917f0 reads nothing for size 0 and queues an empty result. 0x142401cc0 gives the texture a slot of its own. 0x142400ae0 writes the engine's `DefaultTexture` (zeros, see above) into the slot of a texture whose view (+0x140) is missing. 0x1423a1750 makes a view only when there is a resource (+0x128).
- NOT READ: the step between the queue of finished loads (+0x20b0) and 0x1423923c0.
- COUNTED: ground planes in files under `buildings`: 117 31 of 3,931 (9 pictures), 1800 2 of 3,063 (1 picture). All switched-on materials of the 117 CFGs: 191 of 87,364, in 121 files, 143 of them ShaderID 8.
- NOT A FAULT: the walls of `granite_blocks` are flat and almost black. Its materials are ShaderID 18 with dark colours and no pictures, an unfinished model. The mentions found in 117's assets.xml name `granite_blocks_workarea.cfg`.
- NOT A FAULT: the plain grey tower on the deck of 117 `flagship_01.cfg`. `flagship_01_tower_01.cfg` has ShaderID 18 and one grey, no pictures. Only this file places it; the ship of the game (GUID 5473, Latium Flagship) is built from front_m_01, middle_m_01 and back_m_01. A clicked part whose material names no picture says so since 2026-12-24 (`cfg_blocks.names_a_picture`, `clicked_facts`).
- NOTHING TO DO: `RENDER_BEFORE_DECALS` (117 only; reader `0x1424b1e00`, bit 0 at +0x5e; pass "Model before decals" registered in `0x1422ab8e0`; its user is UNKNOWN). **[Job 206, WRONG, 2026-12-30: `0x1424b1e00` lies inside 35-byte `0x1424b1df0` (handler slot 4 `0x145591570`) which tests `material+0x60` via `0x1426148a0`, not the tag; real reader is `0x1424b2f50` (`"RENDER_BEFORE_DECALS"@0x145589ca0` at `0x1424b31fd`, sets `+0x5e` bit 0); pass "Model before decals (G-Buffer)" is registered in `0x1422aca10` at `0x1422acb6f`, not `0x1422ab8e0` (`0x1422ab8e0` lies inside 408 B reset code `0x1422ab850`). See ANNO117-06-SHADERS.md "Job 206".]** 579 materials of 41 flat models: ground plates, canal borders, stone bases. Only 34 files also hold a decal, at the plate's height, and the app draws decals after all models with an offset, so they lie on top as in the game. (That is the Python program. Its user is found: 0x1424b5cb0, `ANNO117-OPTIMIZATION-MAP.md` 3.4; the Rust program draws by that order, `Turn`, after version nine. Counted again: 56 files.) `WATER_CUTOUT_ENABLED` (second user `0x142415220`) only keeps the sea off a part; the app draws no sea.
- NOT CHECKED: no comparison with a game screenshot.
- TESTS: `test_unshipped_textures`, `test_null_texture_117`.

## Anno 1800 materials whose colour texture is not shipped (2026-12-24)

- PROBLEM: the river mine (`river_mine_pump_building.cfg`) had a white sheet over its rocks. The material names `test_data/graphics/landscape/addon_01/portfolio_rocks/maps/rock_01_diff.psd`, a developer's file; the viewer put `default_model_diffuse_0.dds` (white) there.
- DONE (`null_texture_1800.py`, marked in `_converted_material_records`, bound in `glb_materials.py`): zeros in colour and alpha. The alpha test then discards the surface, so nothing is drawn; the textured rock of another part is under it.
- PROVEN in the analysed Anno1800.exe: the lookup 0x141ebca50 replaces such a file only when the options `EnableTestDataHighlighting` or `EnableFailureHighlighting` are on; 0x140a6d1a0 sets both to 0. The binder 0x141d42eb0 takes the effect manager's default view when a variable has no texture, or the texture has no view (0x141d688a0 returns none for an empty list). 0x141d54590 makes those views from no resource, which Direct3D reads as zero.
- PROVEN (2026-12-27, installed 1800 exe; `ANNO1800-MGR-TextureManager.md` 9.1): a missing texture ends in the tree `mgr+0x1e0` as an empty texture object: after the raw-name fallback (`0x141ec17ac`/`0x141ec1943`) the open fails in `0x141f78c80` (0x1400750c0 returns 0 at 0x141f78dc2), request+0x41 is set with an empty buffer list so `0x141d5ad50` queues no upload (0x141d5ad90), no DDS parse/upload is reached (the view list `tex+0x160..0x168` stays empty; `0x141d688b0` returns 0). The model is still drawn with the default null view (`0x141d42eb0`/`0x141d54590`), read as zeros. The only substitution paths (`0x141ebca50`: `renderEngine+0x70` FailureTextureFileName and `+0xb0` TestDataTextureFileName) are empty unless `Debugging.EnableFailureHighlighting`/`EnableTestDataHighlighting` is on; both default false (`0x140a6d1a0`, stores at `0x140a6d6a6` and `0x140a6d704`; copied only when set by `0x1400e2b00`).
- CHECKED AGAIN in the installed 1800 exe (archives helper, 2026-12-27): 0x141f78dc2, 0x141f78f95, 0x141d5ad90, 0x141d68934, 0x141d42fb6 to 0x141d430cc. The binder picks its stand-in by the kind of picture, not by which map it is, so a normal or metal map that is named and not shipped is zeros as well. The view has the resource 0 (0x141d54673, 0x141d6aab5), format 1Ch and mapping 1688h.
- INFERRED: that alpha is 0 too. "Reads 0s" is a rule of Direct3D 12 (Microsoft, CreateShaderResourceView without a resource), which does not name alpha; the Direct3D 11 way through the exe was not followed.
- Rust: `rust/files/src/zeros.rs` does so for each map that is switched on, named, known to the effect and not shipped (archives helper's package, not installed yet).
  Looked at 2026-12-27: the pond `irrigation_channel_ground.cfg` from four sides in 4K, v0.0.10 beside it: nothing black, nothing gone, 1 to 15 % of the dots a little brighter or darker.
- Anno 1800, grass that sways was too pale (found 2026-12-27 in `ruined_village_01.cfg`, `grass_jungle_02.prp`; mended in the archives helper's package, not installed): `factor` in
  `rust/render/src/looks.rs` made each prop with wind values white, except those of `prop_plant.fx`, and with that dropped the colour from the list `<Colors>` of its .prp. The
  shader leaves out only `cDiffuseColor` of the material; it multiplies with the colour of the object (`prop_terrain_object.fxh:423`). Measured, new against old: 0.77 / 0.86 / 0.75.
- COUNTED: 11 of the 8,960 material records read from the 7,927 1800 CFGs, all ShaderID 8: river mine 1, aqua farm module 2, harbor_system_07 5 (its mesh is not shipped either), production_colony03_17_attachment 1, temple_kit_dirtplane 1, audio_spot 1.
- NOT CHECKED: no comparison with a game screenshot. Other maps (normal, metallic) that are not shipped keep the viewer's neutral value. 117 is unchanged: the comparison of both games found 0 of 80 objects changed in each.
- NOT A FAULT: the pale field of `agriculture_04_fence_system.cfg` (ShaderID 1) has `DIFFUSE_ENABLED` 0. `model_common.fxh` gives solid 0.5 grey times `cDiffuseColor` (1) there, which the viewer draws; in full sun it looks almost white.
- TESTS: `test_null_texture_1800` (both games).

## Material colours in the viewer (2026-12-23)

- PROBLEM: the viewer and its GLBs multiplied textures by `cDiffuseColor` as the file writes it. The shader works in linear light, so every colour below 1 came out too bright.
- PROVEN, Anno 117: `0x14238edb0` case 8 raises a value of type `color` to 2.2 before the shader gets it (constant `0x14631f300`). `cDiffuseColor` is `color` in all five `.fxm` that declare it, `cEmissiveColor` in `model_common.fxm`.
- PROVEN, Anno 1800: `0x141eca7e0` case 8 does the same (`powf` with `0x400ccccd`). Every `.fx` and `model_materials.fxh` that declare `cDiffuseColor` or `cEmissiveColor` declare them as `color`. Neither function clamps.
- CHANGE: `app/material_colour.py` converts with the exponent read from the shown game's `functions.fxh`. Used for models, props, water and ground decals (`glb_materials.py`, `package_glb.decal_spec`) and for glow (`mesh_viewer.py`, which had 2.2 typed in). The 0.5 of a switched-off diffuse texture is multiplied after the conversion, as in `model_common.fxh`. An unreadable exponent is logged and the colour stays as written.
- SAME AS BEFORE: the material panel shows the file's value; the slow renderer without OpenGL multiplies picture colours, so it uses the file's value too. 117 water turns the colour back itself (`model_water.fx:273`), as the game does.
- MEASURED: one viewer, same model, only the colour switched; two runs with the same colour differ in 0 pixels. Mean RGB of the changed pixels: 117 `residence_tier01_03_skin_01` 82/83/82 -> 66/66/65, 117 `ornament_2x2_fountain_02` (water) 106/147/149 -> 103/139/140, 1800 `destruction_stone_building_04` 74/74/61 -> 63/65/51, 1800 mall `small_fountain` (water) 182/190/196 -> 182/186/193. Colours above 1 (some trees) get brighter, as they should.
- COUNTED: a colour other than white is in 15,528 of 89,705 materials of the 117 CFGs and 4,930 of 26,990 of the 1800 CFGs. `audit_games_apart` on 80 objects per game: only the model part changed, in 37 (117) and 45 (1800).
- NOT CHECKED: no comparison with a game screenshot.
- TESTS: `test_material_colour` (both games).

## Shine colour removed (2026-12-23)

- PROBLEM: the viewer multiplied the 0.04 reflectance by `cSpecularColor`. No shipped shader reads it: only 1800 `prop_decal.fx` and `cloth.fx` declare it, 117 never names it.
- PROVEN: both games' `functions_lighting_base.fxh` use a fixed dielectric colour of 0.04.
- CHANGE: the value is no longer read, written to the GLB or drawn. `prp_fields.UNUSED_BY_SHADERS` lists it as ignored.
- COUNTED: other than 1 in 397 CFGs and 4 props of Anno 1800, mostly cloth (0.2, drawn too dull) and quest objects (0, no shine at all); in no file of Anno 117.
- CHECKED: `audit_games_apart`: 117 unchanged; in 1800 the material records differ by this entry only (compared in full for two objects), positions are the same.
- TESTS: `test_asset_material_resolution`, `test_gl_viewer_post`.

## Glow strength of both games (2026-12-23)

- PROBLEM: the viewer gave the shaders `GlowBrightness` and `NightGlowBrightness` as the ambient file writes them. Both engines change them first, each in its own way.
- PROVEN, Anno 1800: `0x141e79570` raises both to 2.2 (loaded at `0x141e796d5`) and stores them at light +0x150 and +0x154.
- PROVEN, Anno 117: `0x142583480` (installed: `0x14258467d`) raises both to 2.2, then multiplies by `GlowFactor` (10) and `NightGlowFactor` (0.1) of `globals.xml`, read by `0x14acf29f0` into light manager +0x138 and +0x13c. `0x142563a80` copies the results to `cGlowBrightness` (block +0xc0) and `cNightGlowBrightness` (+0xe0).
- CHANGE: `app/glow_strength.py`, one rule per game; the power is read from the installed exe, the factors from `globals.xml`. A number that is NOT FOUND is logged and that glow is not drawn.
- RESULT for the regions' own lights, day glow / night glow: all three 117 regions 1.5 / 1.5 -> 24.4 / 0.244; 1800 Moderate and Arctic 4.59 / 2.44, Colony01 and Africa 4.59 / 1.49.
- MEASURED at night, mean RGB of the changed pixels: 117 `residence_tier02_11` windows 60/28/6 -> 100/48/5; 1800 `heavy_04` 121/90/61 -> 141/117/77.
- FOLLOWS: 117's additive particles take the same night value (`functions_particles.fxh:208`), so they are about 6 times dimmer than before in the game's light.
- NOT CHECKED: no comparison with a game screenshot. In the studio worlds nothing changed.
- OPEN: `particle_117.NIGHT_GLOW_BRIGHTNESS` (studio worlds only) and the tone mapping's 0.1 and 0.7 in `gl_viewer.py` are still typed; the latter equal `TonemapLowEdge` and `TonemapLowPower` of `globals.xml`.
- TESTS: `test_glow_strength` (both games).

## Bloom of both games (2026-12-23)

- PROBLEM: bright things (fires, lamps, hot metal) had no soft halo. Both games add one in a pass of their own; the two share nothing but the idea.
- PROVEN, Anno 1800 (`0x141ee6030`, `default.pfx`, `posteffect_aa_bloom.fx`): BloomBias and BloomBrightness of the ambient are raised to 2.2 (loaded at `0x141ee60c8`), PostBlur is used as written. Bright part at half size, four blurs (the last two twice as wide), then `scene + 0.75 * first + 0.25 * second` (PostBlur takes the scene away) before the tone map of every sample; the colour table follows. The shader's numbers are read from its source.
- PROVEN, Anno 117 (`0x1425879f0`, `light.fx`): highlight at half size `pow(max(length - threshold, 0), 1.2)`, 13 samples per level down to a smallest side of 3, mixed back up with weight 0.3. Lens flare from the fourth level: 4 fading ghosts and a ring, red and blue 2 pixels apart, blurred by the bell curve of `0x14257fd40`. Result: `mix(1, lens dirt, 0.8) * (0.6 * bloom + 0.01 * flare)`. All numbers come from the constructor of the installed exe (`0x14ae3bb29` to `0x14ae3bbd7`), the dirt from `lensdirt2_0.dds`.
- PROVEN, Anno 117 threshold: `BloomThreshold` as written. A file without the tag keeps the structure's own 2.0 (`0x14a3be180`; `0x14042e810` leaves a missing tag's field alone). All Roman and Celtic lights are such files: they only have `BloomBias`, which this exe does not know.
- PROVEN, Anno 117: the flare is off only while `0x142427650` makes impostor pictures. `BloomBrightness` is not used by the pass.
- INFERRED, Anno 117: bloom works on the picture after the colour table and is added after it, before the tone map (pass list `0x1422ab8e0`, shared picture at engine +0x5a8).
- CHANGE: `bloom_1800.py` and `bloom_117.py` read the numbers, `gl_bloom.py` runs the passes, `gl_hdr.py` adds the result. A number or the dirt picture NOT FOUND is logged and that game's bloom is not drawn. Studio worlds have no bloom.
- MEASURED (pixels changed by more than 4 of 255, day / night; bloom off against on in one viewer): 1800 `heavy_04` 3104 / 2883; 117 `heavy_glass` 41 / 3904, `forest_coal` 14 / 388, `residence_tier02_11` 0 / 1 (nothing on it is brighter than the threshold). `heavy_04` by day flickers by 541 pixels on its own. Extra time per frame: none measurable for 1800, up to 2 ms for 117.
- VIEWER'S CHOICE: over the empty background the halo is added in linear display light. The game always has ground there; 1800's shader hides bloom where nothing is drawn.
- ADDED, Anno 1800 (`banding_1800.py`, `gl_banding.py`): the last step of the same shader, `FixBanding`. After the tone map and before the colour table it adds `(noise * 2 - 1) / 128` from `blue_noise_32_0.dds` (path read from the exe, loaded at `0x141e66874`), so that smooth areas show no colour steps. INFERRED: the noise is used as stored, not as sRGB. MEASURED on `heavy_04`: the mean colour stays the same (29.915/33.140/36.399 without, 29.915/33.140/36.398 with).
- LEFT OUT: 1800's eye adaptation in that shader. It needs CPostEffectManager +0x330, which its constructor sets to 0 (`0x141e8416e`), and no write to that field was found in the post effect code. Also the switch that turns 1800's bloom off (bit 5 of [`0x1462d7748`] + 0x310; its writer was not traced), the darkening around build grids (`cDarkeningFactor`) and the user's gamma setting (`GammaAdjust`), which belong to play, not to an asset.
- NOT CHECKED: no comparison with a game screenshot.
- WATCH OUT: texture slot 7 holds the bone palette through the whole frame; the final step may only use 0 to 6 (a test checks it).
- TESTS: `test_bloom` (both games).

## Stone, ice and snow on rocks, Anno 1800 (2026-12-24)

Rocks, pebbles, ice floes and snow (`.prp` of `<Type>Terrain`) looked plain white: their models carry a white picture, and the game lays the landscape's stone over it. `app/terrain_stone_1800.py`. Viewer label CLOSE.

- PROVEN in the files: 221 of 3,405 `.prp` use it. 183 wear the stone (`ENABLE_TERRAIN_MATERIAL`), 12 ice and snow (`ENABLE_ARCTIC_SHADING`), 26 both. 220 CFGs place 1,070 of them, e.g. the mining slots and `rock_moderate_10.cfg`. No `.prp` of Anno 117 has these tags, so nothing of it applies there.
- PORTED whole, as the shipped text (`hlsl_glsl`), once for each of the three settings: psProp of `prop_terrain.fx` up to its lighting, `SampleTerrainTextures`, and from `functions_terrain.fxh` the three-sided weights and normals, `GetArcticTerrainGloss`, `AddArcticTerrainIceEffect` and `GetArcticTerrainSubSurfaceScattering` with `SampleShadowmapDelta`. No number is typed; a part that is not found is logged (`NF-TERRAIN-STONE`) and the rock keeps its own texture.
  - Stone: laid on from three sides at world position / `cTerrainTexRepetition`; the rock's own picture adds only its fine contrast.
  - Ice and snow: red and green of the spec picture. They set the gloss, show a layer below the ice, and let light through, more where less of the rock lies between the place and the sun (read from the shadow map as plain depths, texture unit 45 with its own sampler).
  - Kept as shipped: the shader takes ddx twice, for ddy too, when it reads the layer below the ice.
- A fourth version of the scene shader, `STONE` (28 of 32 textures). cLgtDirectionUncapped comes with the light (`uncapped_sun`).
- PROVEN: the directions the app builds from the texture coordinates are vsProp's negated tangents (pebbles_01_lod0: the stored tangent points against them, mean -0.85).
- LEFT OUT, because an object shown alone has no island: `cUseTerrainGrit` (grit map), `USE_TERRAIN_TINT` (tint map), `cAdaptToTerrainNormal` (height and normal of the ground; it also fades the rock's contrast out near the ground). Where the pattern lies on a rock depends on where the rock stands on the island. Under the studio lights of the Material view no light passes through the ice; the rest is the same.
- In Blender: [the rocks of Anno 1800 in Blender](blender-and-export.md#rocks-and-missing-props-of-anno-1800-in-blender-2026-12-24).
- NOT COMPARED with a game screenshot.
- CHECKED: 35 objects of Anno 1800 (rocks, mining slots, ice, zoo, canals) open without errors. Where the stone lies, against an own calculation from mesh, camera and shipped picture at 835 triangles of `rock_moderate_10`, seen from three sides: correlation 0.55; mirrored in x, y or z 0.04, 0.06 and 0.35. Two games: 5 of 80 objects changed in 1800, all with such rocks, 0 of 80 in 117. TESTS: `test_terrain_stone_1800` (11).

## Light beams, lamp glow and lens flares of both games (2026-12-23)

- PROBLEM: the light lamps leave in the air was missing, and Anno 1800's lamps lit walls and ground with the wrong strength.
- METHOD: the viewer runs the functions of the running game's own shipped `light.fx`, turned into OpenGL's spelling when they are loaded (`hlsl_glsl.py`). No number of the shader is typed.
- PARTS of the pass, in the engine's order (same list in both games, each proven in its own exe):
  1. Squares: point lamps (Type 0) of 128 pixels or less. DONE.
  2. Half spheres: larger point lamps. DONE.
  3. Cones: spot lamps (Type 2), grouped by picture (`LightTexture` with `TextureVolume`). DONE.
  4. Quads (Type 3) and 5. projectors (Type 4): LEFT OUT, no shipped file of either game uses them.
  6. Lens flares of point lamps (`LensFlare`): Anno 1800 DONE; NOT PRESENT in Anno 117, whose shader has no such part.
  7. Lens flare of the sun, Anno 1800: LEFT OUT, the viewer draws no sun. NOT PRESENT in Anno 117.
- PROVEN, Anno 1800 (installed exe): pass `0x141e49170`, flares `0x141e496a0`, sorter `0x141d8d990`. Size = 2 * range * camera scale / distance against the limit at `0x141d8ed78`. Colour: `Diffuse.rgb * a * tint`, power 2.2 (`0x141d8da0c`), times 0.5 in the air (`0x141d8da87`), times 3 on surfaces (`0x141d8da65`). **[Job 190, confirmed 2026-12-29: pow calls 0x141d8da1a/33/45, x3.0 0x141d8da65 from 0x14550db48, x0.5 0x141d8da87 from 0x14550d700; see "Job 190".]** Range is multiplied by the scale. Meshes: `0x141d8f060`, `0x141d8f750`, `0x141d8fe00`, `0x141d902d0`.
- PROVEN, Anno 117: sorter `0x142583d70` (installed `0x142584ec0`), pass `0x14251ecb0` (analysed). Limit at `0x1425852f0`, times 0.5 at `0x142585122`, no light at a colour sum of 0.0001 (`0x1425850ef`). The glow reaches Range times the largest scale, which is not the reach on surfaces. Meshes `0x142585ff0`, `0x142586740` (analysed).
- FIXED, Anno 1800 lamps on surfaces (`lamp_rules_1800.py`): `a` counts before the power, the factor 3 was missing, the reach ignored the scale. FIXED in both games: a lamp with `ClusteredShading` 0 lights no surface (85 lamps in 1800, 21 in 117).
- COUNTED: Volume above 0 in 441 of 1,917 lights of Anno 1800 and in 6,337 of 6,683 of Anno 117 (6,320 glows, 17 beams). 38 beams of Anno 1800 use a picture.
- INFERRED: 8 beams in 4 canal files ask for a picture and name none. The engine then binds no texture; the viewer reads it as black, so only the part seen along the beam shows.
- MEASURED against a separate calculation, glow and beam from the side and from the front, about 290 to 450 pixels each: the largest difference is 0.00024 of a peak of 0.30 (1800) and 0.000008 of 0.012 (117). Pixels at a beam's rim are averaged by the edge smoothing and were left out.
- MEASURED, pixels changed by more than 4 of 255 (light in the air off against on, day / night): 1800 `heavy_08` (6 beams) 3,421 / 10,305 and `wips_bulb_single` (flare) 31,136 / 34,551; 117 `lighthouse_egypt_01` 8,885 / 43,825. Extra time per frame: none measurable, up to 1.5 ms on the lighthouse at night.
- MEASURED, Anno 1800 lamps on surfaces, old rule against new, mean RGB of the changed pixels: `heavy_08` day 94/81/68 -> 112/89/73, night 36/33/44 -> 58/45/49; `harbor_15` night 22/33/49 -> 32/44/56, day unchanged.
- LEFT OUT: the map's fog (`ComputeScattering`, 1800 only) and the unexplored part of a map (`GetUndiscoveredCoverage`): one object has neither. The switches that turn the pass off (bits of [`0x1462d7748`] + 0x310): their writer was not traced.
- FIXED later the same day: smoke covers the light behind it (next section). DIFFERS: the flare's test for hidden lamps depends on the camera's near and far plane, and those are the viewer's.
- NOT CHECKED: no comparison with a game screenshot. A CFG that holds only a light cannot be opened, so those were not looked at.
- CODE: `light_volumes.py` (lists and meshes), `gl_light_volumes.py` (drawing), `hlsl_glsl.py`, `lamp_rules_1800.py`, `lamp_rules_117.py`, `scene_markers.py` (tags). A number, shader part or picture NOT FOUND is logged; the missing part is not drawn, a missing picture reads as black.
- CHECKED: `audit_games_apart` on 80 objects per game: only the lamp records differ (and the model file that carries them), in 5 (1800) and 22 (117).
- TESTS: `test_light_volumes`, `test_engine_lights`, `test_lamp_grid`.

## Smoke in front of glows, lamps of people and vehicles (2026-12-23)

- PROBLEM: smoke did not cover the light behind it, and lamps carried by people or fixed to vehicles did not shine.
- FIXED, smoke (both games): the games draw into one picture, so a covering sprite hides everything behind it. The viewer keeps added light in a second picture; covering sprites now also darken that one by their alpha (`gl_hdr.draw_covering`). The water mark in its alpha stays. Lens flares are drawn after the particles, as the engine does (`0x141e496a0`, Anno 1800).
- FIXED, lamps (both games): a LIGHT of a feedback actor follows the actor's script: when it exists, its own sequence time, its place, size and fading (`actor_lamps.py`). A lamp of a held file hangs on the holder's joint. An object in Anno 117's unit scale table also sizes its lamps' reach.
- COUNTED: about 32 objects have such lamps, before lamps of held files. Anno 1800: photographer's flash, scooters, two carriages, two light bringers. Anno 117: dromedary caravans, riders and carts of the hippodrome; also torches of soldiers (`encampment_infantry`). **[Job 190, confirmed 2026-12-29: 1800 light bringers are man_with_lantern_large_m_01.cfg and police_officer_with_lantern.cfg; 117 torches torch_parade_01 (riders/parade) and torch_01/torch_riot_01 -> fire_torch_01 (guards/thugs/soldiers); see "Job 190".]**
- MEASURED, smoke off against on in one run, repeat noise 0: 117 `ceremonial_ground` at night 472 to 511 pixels darker, by day 2. 1800 `heavy_04`, `heavy_08` and `service_01`: no overlap seen from the views tried, so no change. Over an even added light: `heavy_04` 30,488 pixels 78/77/77 -> 52/53/55, `ceremonial_ground` 1,430 pixels; none brighter.
- MEASURED, lamps off against on, night: 1800 `scooter_factory` 2,738 pixels 29/33/44 -> 68/56/59, `airship_hangar_01` 60 pixels; 117 `hippodrome` 5,285 pixels 115/86/104 -> 122/88/106 (81 lamps, 28.3 ms a frame with and without). `food_beer` and `water_distribution_tower_basin`: one lamp each, burning, but it changed no pixel from the default view.
- NOT CHECKED: the photographer's flash (chosen at random, not present in the run), a game screenshot.
- LEFT OUT then: shadows of lamps; built since for Anno 117, see [Lamp shadows of Anno 117](#lamp-shadows-of-anno-117-2026-12-23).
- CHECKED: `audit_games_apart` on 80 objects per game: 1800 none changed; 117 `encampment_infantry`, by its two torches (its 7 other lamps are identical).
- TESTS: `test_actor_lamps`, `test_covering_smoke`.

## Lamp shadows of Anno 117 (2026-12-23)

- PROBLEM: lamp and fire light shone through walls, columns and the lamp's own bowl.
- BUILT (Anno 117 only): lamps with `CastShadows` 1 cast shadows, as at the game's lighting quality 2 and 3 (`0x14a079c20` sets the switch, `0x142582440` hands it to the shaders as `ENABLE_LOCAL_SHADOWS`). Anno 1800's own rule is not decoded, its lamps cast none.
- FILES: `lamp_shadow_rules_117` (numbers), `lamp_shadow_plan_117` (which lamp gets which tile), `lamp_shadow_glsl_117` (shaders), `gl_lamp_shadows_117` (drawing).
- WHERE THE NUMBERS COME FROM: the installed exe and the shipped shaders, read when the first such lamp shines. Anything NOT FOUND is logged and no lamp casts a shadow. The installed build has the analysed code `0x1150` further on, the atlas function at `0x14aa50b95`.
- PROVEN, one depth picture of 4096 x 4096 for all lamps (`0x14a8f63d0`): squares of 512, each in quarters twice. A lamp takes 3 x 2 tiles, a cone one.
- PROVEN, importance (`0x14247e2a0`): reach / (max(0, distance - reach) * 0.04 + 1); a lamp needs more than 0.25 to enter. Level (`0x14247c710`): log2(5 / (importance * scale)) + 1, a cone up to 1 more; rounded, 3 or more means no shadow. A tile stays while it is less than 0.8 levels off.
- PROVEN, scale (`0x14247d345`): starts at 2; towards 0.5 when less than 0.2 of the picture is free or tiles were not to be had, towards 4 when more than 0.5 is free; 0.8 a second.
- PROVEN, drawing (`0x14247fca0`, projection `0x14232ddb0`): near 0.05, far the lamp's reach, no culling, `vsLocalShadow`'s own bias. Lookup: `GetCubemapProjection`, `ViewZToDepth`, `SampleLocalShadowAtlas` as shipped; 6 samples for a lamp, 4 for a cone, 16 offsets from the exe (`0x1425e4207`).
- MOVING THINGS: a new map, or one whose lamp moved, is drawn at once; otherwise 8 faces a frame, as in the game. The app draws one frame more when a pose stops. Without the limit a moving scene took 13 to 18 ms more a frame.
- TEXTURE SLOT: the maps use the slot of Anno 1800's occlusion picture, which Anno 117 never has: a further version of the scene shader (`_build_version(.., shadowed)`), built when the first map exists. No shader needs more textures than before.
- DIFFERENT FROM THE GAME: (1) one map a lamp instead of one for still and one for moving things; only soft edges where two shadows cross can differ. (2) The maps that waited longest are drawn first, the game takes the most important first. (3) The scale is brought to where it settles at once.
- LEFT OUT: the half second in which the game fades a map in or out (the Rust program has it since 2026-12-26); the noise of the sample angle over time (`cTimer`, it would flicker in a still picture); shadows of area lamps with their own radius of 4 texels (types 5, 6 and 8: 38 of 2,438 casting lamps), because the viewer draws those lamps as point lamps.
- INFERRED: `0x1451dfdbc` is log2; the parts that cast are those that cast sun shadows (no see-through parts, glass, water or decals).
- UNKNOWN: what sets the count of missing tiles (`+0xcc`) back; the app counts one frame's.
- MEASURED at night, off against on, repeat noise 0: lighthouse (Egypt) 29,335 pixels darker, a portrait scene with a cone lamp 6,640, none brighter with sharpening and eye adaptation off. With them on a few hundred to 2,236 pixels get brighter, because the eye opens a little in a darker picture.
- MEASURED, time of a frame, off / on: temple of Mercury (21 maps) 19.8 / 18.9 ms still, 20.9 / 20.6 ms moving; `ceremonial_ground` close (18 maps) 13.6 / 13.4 and 14.6 / 15.5 ms. The differences are within the noise. `hippodrome` from afar (58 casting lamps, 20 get a map; 3 million triangles): 34.7 / 32.8 ms still; its moving times were too uneven to use (104 / 51 ms).
- CHECKED: on the graphics card against rays computed in Python, for 2,048 directions, all around, skinned and as a cone: more than 98.5 % agree, also with the shipped shaders. No game screenshot was compared.
- SAFE: a driver that rejects one of these shaders costs only the shadows; it is logged and the 3D view stays.
- CHECKED, Anno 1800: `scooter_factory` and `heavy_04` equal in every pixel before and after, no shadow pass started. `audit_games_apart`: 0 of 80 objects changed in each game.
- TESTS: `test_lamp_shadows_117` (21).
- FIXED 2026-12-26 (Rust): nearly all torches move (5,559 of 6,683 LIGHT entries by ANIMATION_TRANSFORM, 58 by AnimateOffset), and every lamp that moved was tested in every pixel. One that trembles by less than 0.1 stays in the table of cells now (`render/src/lamps.rs`, `Homes`). Hippodrome at 3840 x 2160: 36 to 37 ms before, 28 to 29 after, measured in two sessions; without lamps 18.5.
- PROVEN 2026-12-26 (installed build), which maps are drawn again: a lamp counts as moved when its place differs by more than 0.0001 (`0x14232fa1c`); a picture draws 4 such lamps or 12 squares at most (`0x14247dbac`, settings +0xe8 and +0xe4). INFERRED: one over the limit keeps its old map. AnimateOffset moves only what shines, not the place of the map (`0x1423307a0`, called at `0x142585109` alone).

- **Which lamps cast a shadow, Anno 117 (PROVEN, update `0x14232f890`):** it gives any light at all (`0x14232fe18`, against the 0 of `0x14232fca7`), it
  reaches further than 0.3 (`0x1423303b3`, read from the exe), and its entry says `CastShadows` (`0x1423303bd`; the switch that lets all cast, +0x125 of the
  manager, starts at 0: `0x142589b32`). With a colour graph only the tint is asked for light (`0x14232fd33`), so a lamp that is dark for a moment keeps
  its map. One that no longer casts loses it at once (`0x14247d7f6`); being dimmed by the distance is for the card alone and takes nothing away.
  Built 2026-12-26 (`lamp_light_117.rs` `casts`); before, a lamp lost its map while it was dark. Anno 1800 has no shadow maps for lamps: no such name in its shaders.

## Lamps and fires fade in at night (2026-12-23)

- PROBLEM: parts of the day and of the night (`DAYNIGHT_TRANSFORM`) switched at once; `FadeTime` was read for lamps, never used, and dropped for models and effects.
- FIXED (both games, `day_fade.DayRun`): lamps, effects and models come and go over their own `FadeTime`, also inside a FILE that has one. A part switches at once when an asset is opened. A paused viewer draws until the last fade has ended, then stops.
- PROVEN in each game (analysed addresses; 1800 `0x141c9c400`, 117 `0x1423266f0` called by `0x1423265c0`): the share moves by frame seconds / FadeTime and multiplies the alpha of what the part carries; at once when FadeTime is 0 or the part was not updated the frame before.
- PROVEN, lamps take that alpha differently: 1800 multiplies the colour before its power curve (`0x141ca1e40`), 117 the linear colour (`0x14232ec09` to `0x14232ecc6`). So lamps switched by a sequence are dimmed now too, where they switched at one half before.
- COUNTED: 972 CFGs of 117, 484 of 1800; every entry names FadeTime. 117: mostly 3 s (fires) and 0.25 s (lamps); 1800: mostly 0.25 s, some 1 to 10 s.
- MEASURED, paused, day to night and back: 1800 `production_colony03_08` mean 29.98 -> 30.24 (0.5 s) -> 30.57 (1 s) -> 31.05 (2 s, its FadeTime); 117 `coliseum_small` 35.72 -> 35.93 (1 s) -> 36.16 (3 s); 117 `ceremonial_ground` candle flames over 3 s. The end equals the picture of a night switched at once in every pixel, the day after it the first day, and no frame is drawn after the end.
- LEFT OUT: `ApplyRandomOffset`, by which placed objects differ by up to 0.05 of the twilight. It changes nothing at Dawn, Day, Dusk and Night (checked with 1800's one curve and 117's 101 ambients); it needs a running clock and a placed object's id.
- LEFT OUT: a model of Anno 1800 that is no decal still switches at one half (`fading_slots`); the engine's rounding of the alpha to 1/255.
- **E9, what a half-shown mesh of Anno 1800 is (PROVEN in installed files and exe, 2026-12-26):** `0x141c9c400` rounds the
  part colour's alpha byte to `round(share x alpha)` and leaves rgb alone (`0x141c9c5c0..0x141c9c675`), then calls
  `0x141cca4a0`. The model shaders take it as `GetObjectColor(modelConstant).a`:
  - `fx/model_pbr.fx` + `include/model_common.fxh` psBaseOutput (`:634`, `:645`): `Color0.a = psBase.Alpha * ObjectColor.a`
    (`psBase.Alpha = 1`: `USE_ALPHA_REF` and `DISABLE_MODEL_OPACITY`), `rgb *= a` (premultiplied). `ModelDefault`
    pass p0 has two state blocks: `sbModel` (slot 0: ZFunc EQUAL, ZWrite off, no blend) and `sbModelAlpha`
    (slot 1: ZFunc LESS_EQUAL, ZWrite on, `PREMULT_ALPHA_BLEND_STATES` ONE / INV_SRC_ALPHA). The `Transparent
    Models` pass (#47, `0x141c39710 -> 0x141ed5c60`) sets child `+0x1280 = 1`; opaque `Models` (`0x141ed5760`)
    sets it 0; the model draw dispatcher `0x141f1e100` passes `[child+0x1280]` to `0x141cdd240` (`0x141f1e215..230`).
    INFERRED: that stage picks state block 1 (blend) against 0 (opaque); which list a day/night-faded ordinary
    opacity-1 model enters was not traced (UNKNOWN). In the opaque state block the premultiplied colour only darkens;
    in the transparent one it is a premultiplied alpha blend.
  - Shadows: `include/model_footer.fxh` psShadow (`:195-205`): if `ObjectColor.a != 1`, `alpha = ObjectColor.a`
    (`x cOpacity` unless `DISABLE_MODEL_OPACITY`), `DitheredClip(input.Position.xy, alpha, true)`. `DitheredClip`
    (`include/functions.fxh:632`) computes `v = frac(0.4*x - 0.9*y)` of the pixel/screen position and keeps the pixel
    when `alpha - v >= 0`: a diagonal screen-space stipple whose kept share is alpha. `0x141c9c400`'s rounding
    therefore shows as an alpha share, not brightness.
  - Cut-out models (`fx/model_cutout.fx` psCutOut `:182-190`): if `ObjectColor.a != 1`,
    `alpha = saturate(ObjectColor.a - 0.5) * 2`, then the same `DitheredClip`; cut-outs are fully gone at alpha <= 0.5
    (fade out faster than other objects).
- **Shadow of a fading part and of a rippling mesh (queue 12, PROVEN in shipped shaders of both games, 2026-12-26):**
  - Fading shadow: both games' model shadow pixel shaders dither the shadow by the part alpha when
    `ObjectColor.a != 1`: 1800 `include/model_footer.fxh` psShadow `:195-205` (`alpha = ObjectColor.a`,
    `x cOpacity` unless `DISABLE_MODEL_OPACITY`); 117 `include/model_footer.fxh` psShadow `:268-282`
    (`alpha = input.Alpha`, `x MODEL_FOOTER_OPACITY` under `ENABLE_OPACITY_MATERIAL_PARAMETERS`); both call
    `DitheredClip(pixelPos, alpha, true)`. `vsShadow` writes `output.Alpha = GetObjectColor(modelConstant).a` (1800
    `:102`) / `UnpackModelAlpha(perFrameData)` (117 `:106`), and the shadow state writes no colour
    (`ColorWriteEnable = 0x0`), so only pixels whose dither value is below alpha write shadow depth: the shadow fades
    in density with the same share, no blended shadow.
  - 117 local (lamp) shadows: `include/model_footer.fxh` `vsLocalShadow` (`:321`): `output.Alpha =
    UnpackModelAlpha(perFrameData)` (`:348`); `psLocalShadow` (`:425-448`) dithers the same way (with
    `cLocalShadowModelOpacity` under material parameters). `sbModelLocalShadow` sets `CullMode = NONE`
    (`:465`). So a fading part's lamp shadow also thins out with the fade.
  - Rippling mesh in shadows: 1800 `model_footer.fxh` `vsShadow` `:92` and `vsNormalsDepth` `:276` call
    `ApplyWindRipplesVS(positionWS, input.Position.xyz, normalWS)` exactly as the main `vsBase` (`model_common.fxh
    :190`), so sun shadow and normals depth use the rippled vertex positions; the main shader also calls
    `ApplyWindRipplesPS` on the normal (`model_common.fxh:608`).
  - 117 differs for local shadows: `vsShadow` `:162-170` applies `ApplyWindRipplesVS(..., cAccumulatedWind,
    cCurrWindDirection, cCurrWindStrength * windStrengthFactor)` as in `vsBase` (`model_common.fxh:245-258`,
    factor `input.Color.a` if vertex-colour ripples, else 1), so sun shadows follow the ripple. But in
    `vsLocalShadow` the ripple call is **commented out** (`:384-386`) and `ApplyCurrWind` is commented out too
    (`:397`, `TODO: use materials for local shadow!`), and `AdaptModelToTerrainHeightNormal` is called with
    alignment false (`:366`, `TODO: We cannot reference the material parameter here right now since the local
    shadow rendering does not set the material`): a lamp's 117 shadow of a
    rippling/wind-moved mesh stays on the unrippled vertices. 1800 shipped shaders have no `LocalShadow` model
    pass (NOT PRESENT).
- DIFFERENT: the viewer counts real seconds from the first frame that shows the new time. UNKNOWN: whether the game's frame time (+0x3c) follows the game speed.
- CHECKED: `audit_games_apart` 30 (1800) and 24 (117) of 80 objects changed, by the new field `dayFade` alone. TESTS: `test_day_night_and_fades`.

## Soft darkening around buildings (2026-12-23)

The games' probe grid: soft darkening under roofs, in courtyards and at the foot of walls (LSAO), the same for reflections (LSSO), and in Anno 1800 sunlight thrown back by sunlit walls.

- FIXED (both games): the viewer had none of it. `probe_rules_1800.py` and `probe_rules_117.py` read each game's numbers from its own exe, `probe_shader_numbers.py` those of the shaders; `probe_scene.py` picks the grids of the placed files; `probe_volume.py` adds them up; `gl_probe_volume.py` holds the texture and the shader's formulas. `filedb_tree.py` reads the grid files. Only under the game's own light (day and night), not in the studio worlds. An unreadable number turns it off and is reported.
- PROVEN, data: the grid lies in the `.bfg` beside the `.cfg` (tags Config, ProbeGrid), of a prop in its `.brp`. Read without a fault: 5,779 `.bfg` and 3,315 `.brp` of Anno 1800, 279 `.bfg` of Anno 117 (269 trees, 5 heaps, grass, streets, a quay, a vehicle). All cells are 1 m wide.
- CORRECTED: practically no building of Anno 117 has a grid of its own. Its buildings get only the ground's part, a slight darkening at the foot.
- PROVEN, volume (1800 / 117, analysed addresses): 7 layers of 1 m from the ground up, one cell a metre. Every column first gets the level ground (`0x141ef67f0` / `0x142451080`), then each object's grid, turned with the object (`0x141ef6ae0` / `0x1424513c0`), then all is rounded to signed bytes (`0x141ef74e0` / `0x142451cb0`). 117 keeps each grid as signed bytes before that (`0x142450c80`).
- PROVEN, which objects (`0x141e88e10`, `0x141e89810` / `0x14ad46dd0`): a CFG with RenderPropertyFlags bit 0x400, or lower than 0.5 after scaling (Extent.y), counts not at all and neither do the files in it; props inside a CFG never count.
- PROVEN, strengths: 1.0, at most 0.75, fading 60 to 52 m from the point looked at. Anno 1800 adds the bounced light (1.0); 117 has it switched off at every level. Darkening needs Lighting 3 in 117, and is off there with ray tracing. In 117 glass, water and blended models get none.
- PROVEN, shipped fault kept: 253 grids of Anno 1800 (quays, among others) have cells whose bounced light has no valid direction (NaN). The game's own rounding makes them -128, and so does the viewer.
- MEASURED: 4,096 random points on each of 3 objects, shader against an own calculation: at most 0.002 apart. The grid's sides match the models on 8 of 8 objects (correlation 0.41 to 0.85 between direction and slope). Picture mean in daylight: `scooter_factory` 40.73 -> 40.22 (13 % of the pixels), `palace_main_building` 37.48 -> 37.01, 117 `lighthouse_egypt_01` 24.64 -> 24.57 (2 %), `coliseum_small` 49.80 -> 49.73. Drawing time unchanged; adding up takes at most 60 ms. Opened through the app in both games, day, night, studio and back: 0 graphics errors, the same picture on return.
- DIFFERENT: both games work the eight shares for reading between cells out once, for the first grid after the start of the program, and use them for every later cell (`0x141efb340` / `0x1424556d0`, read in the raw instructions). One object alone cannot tell what they were; the viewer gives each cell its own.
- CLOSE: plants and terrain objects are darkened per corner in the games, per pixel with the corner's normal here.
- LEFT OUT: the slope of the island's ground (level ground is assumed); neighbouring buildings; where the building lies on the world's cells (its origin is taken on a cell's corner); people and animals (UNKNOWN whether the game counts them); single models and props opened alone; moving the ground in the viewer, until the object is opened again. UNKNOWN: files inside a CFG that the game hides at that moment; the viewer counts those it places.
- **117, which objects are skipped (PROVEN, installed exe, 2026-12-26; E45 `regions.rs` `sails`):** the filter that
  collects an object's grid into the soft darkening is `0x14aec2050` (thunk `0x1425be700`, called for each object from
  `0x1425c00f9` and `0x14aec8409`). It skips an object only when (a) its config's `RenderPropertyFlags` (`cfg+0x3C`) has
  bit `0x400` (`0x14aec20dd test dword [rbx+3Ch],400h; jne skip`), or (b) its scaled height
  `object+0xD8 × cfg Extent.y (+0x54)` is below `0.5` (`0x14aec20ea..0x14aec2104`, `vcomiss 0.5, xmm2; ja skip`). No
  ship, template or kind test exists there or in the two callers. The grid comes from the object's own `.bfg`/`.brp`;
  117 has 279 `.bfg` with a ProbeGrid (2026-12-23 count) and none of them is a ship. So a ship gets no soft darkening
  because it has no grid, not because the engine excludes ships. `regions.rs::sails` (skip surround for template Ship)
  is a viewer rule that agrees with the shipped data; the engine's own condition is the flag and height test above.
- **1800, which objects are queried and at what height (PROVEN, installed exe, 2026-12-26; E45 `regions.rs` `sails`):**
  the scene query is not about object classes: it is an octree with per-kind type lists. `0x141dbd4b0` builds two
  0x188-byte octrees (`0x141d10490`, root 4096 m, smallest cell 16 m) at `owner+0x68` and `owner+0x70` (the
  session-side object; probe `r9` is this owner); list 0 and list 1 of the tree at `owner+0x70` are the two lists
  enabled for this tree (`0x141d107a0(tree, 0, 1)` at `0x141dbd58f`, `(tree, 1, 1)` at `0x141dbd5a0`; lists 2 to 5
  are set up but switched off at `0x141dbd5b0..0x141dbd5df`, and the other tree at `+0x68` has only list 0 on,
  `0x141dbd542..0x141dbd552`). The probe loads `[owner+0x70]` (`0x141e89acb`) into `rsi` and passes it as `rcx`
  (`0x141e89b84`) to the query, and takes the two bytes `0x145208800` = `00 01`, so only those
  two lists. `0x141d10860` files an entry by list number; for **list 0** the entry is a config object's
  `object+0x50` (`0x141e5dc20` and `0x141e5dd00`: `rdx=object+0x50`, `r8d=0`; the same object has its config at
  `object+0x10` and its scale at `object+0x94`), added from the render-object handler `0x141c55040` which walks
  the render-object table (`engine+0x178`, flags at `engine+0x190`) for entries with `(flag & 0x1f) == 0` and no
  template test. For **list 1** the entry is a prop instance's `prop+8` (`0x141e93160`, `0x141dc7350`, `0x141f00d60`:
  `rdx=prop+8`, `r8d=1`; prop record at `prop+0x30`, scale at `prop+0x5C/+0x60/+0x64`); `0x141d10be0` subtracts 8
  for list 1 and calls `0x141cd2eb0` (prop record and scale), subtracts 0x50 for list 0 and calls `0x141cd2e60`.
  `0x141e88e10` branches on exactly those offsets: list 0 uses `rdx-0x50` and skips only when `cfg+0x38` has bit
  0x400 (`0x141e88fed test dword [rax+38h],400h; jne`) or scaled height `cfg+0x50 × object+0x94` is below 0.5
  (`0x141e88ffa..0x141e89013`); it reads the grid pointer `cfg+0x148` (`0x141e89019`) and recurses through the
  config's own child configs with `0x141e89810` (`0x141e89810`: same flag and `cfg+0x50 × transform scale` tests,
  grid at `cfg+0x148`). List 1 uses `rdx-8`, skips on `prop+0x78 & 2` (`0x141e88e73 test byte [rdi+78h],2; jne`),
  accepts only prop record `+0x18` values 0, 1 and 4 (`0x141e88e8e..0x141e88e9f`), skips scaled height below 0.5
  (`0x141e88ea5..0x141e88eca`), and reads grid pointer `record+0x270` (`0x141e88ed0`; `0x141f05d00` reads
  `Prop/ProbeGrid` into that prop record field). So list 0 is config objects (buildings, ships and other `.cfg`
  models), list 1 is props; there is no Ship/template test anywhere in the query, collection or octree insertion.
- **1800 ship answer:** a ship is a config object (`command_ship.cfg` is `ConfigType MAIN` with Extent and Models),
  so a ship in the queried cell is in list 0, not list 1. Its shipped `.bfg` does carry a ProbeGrid: the live
  `data/graphics/vehicle/command_ship/command_ship.bfg` from `data24.rda` (index offset 2175549125, 124032 bytes)
  contains the `Config` and `ProbeGrid` tags; 9 `command_ship` variants ship `.bfg`. So the 1800 engine does include
  a ship's own grid (and its child configs' grids, e.g. modules) in the soft darkening when the ship is inside a
  queried 8 m cell and passes the `cfg+0x38 & 0x400` and height tests; it has no rule that clears a ship's
  surround. `regions.rs::sails` (`skip surround for template Ship`) agrees with Anno 117's shipped data (no ship
  grid there) but is not an Anno 1800 engine rule and must not be applied to 1800 without the same data check.
- **1800 height of the query, and where it stands (PROVEN):** `0x141e89aa0` fills one 8 x 8 m cell of the probe
  volume around camera (`0x141e8a3e0`, 9 x 9 ring of 8 m cells around the camera cell) and calls scene query
  `0x141d121e0(tree, min, max, -1)`. The box is
  `min = (x*8 - 2.84, 0, z*8 - 2.84)`, `max = (x*8 + 8 + 2.84, 100, z*8 + 8 + 2.84)`: margin 2.84
  (`0x14550db28`, `0x141e89ac3`), lower y 0 (`xorps xmm0,xmm0` -> `0x141e89afe/89b01`), upper y 100
  (`0x14550dde8`, `0x141e89b34/89b3c`). Thus the probe query stands on the water plane / world y=0 and reaches
  100 m up; it does not start on the sea bed. A sailing ship at the surface intersects it and, when its cell is
  queried, is returned in list 0 with its ProbeGrid. Anno 1800's mirror/reflection plane is about y=0.02 and its
  shadow sky plane is y=0 (existing water/shadow docs), consistent with y=0 being water level.
- MENDED 2026-12-26 (Rust): the rule `sails` is gone, so ships of Anno 1800 are darkened by their own grid as in the game; in 117 no ship has one. Seen at `command_ship`: at most 26 of 255 darker.
- CHECKED: `audit_games_apart`: 0 of 80 objects changed in each game (it does not cover shaders). TESTS: `test_probe_volume` (23), `test_filedb_tree` (4).
- MOVED 2026-12-26 to Rust (`files/src/probes/`, `render/src/probes.rs`). The sums of 6 objects (3 of each game) equal Python's in every byte. cultural_02_main: 0.2 ms at 3840 x 2160; theatre_01: not measurable. Not compared with Python's picture. The sun's shadow and Anno 1800's clouds fall on smoke since then too (`particle_shadow.rs`).

## Fine darkening in corners of Anno 117 (2026-12-23)

Item 100 of the work plan: Anno 117's own `ambient_ssao.fx`, which darkens corners, joints and leaves in leaves. The viewer had none in this game.

- FIXED (117): `ambient_occlusion_117.py` reads every number from the installed exe (each instruction pattern found once) and the far distance from `enginesettings/default.xml` (highest ViewDistance level); `ssao_shader_117.py` respells the shipped shader at run time; `gl_ambient_occlusion_117.py` runs it. `AOIntensity` of the region's light (`game_lighting.lighting_117`) says how strong it is. An unreadable number or shader turns it off and is reported. Shared with Anno 1800: `occlusion_numbers.py`, `ssao_glsl.py`, `gl_ambient_occlusion.py`; what is 1800's alone moved to `gl_ambient_occlusion_1800.py`.
- PROVEN (analysed addresses): pass `0x1423d5780`, constants `0x1423d6ce0`, defines `0x1425f5060`, quality `0x14a079c20`, settings `0x1422a6e74`, jitter `0x1423d6950`. Steps: linear depth with normal, 16 parts, occlusion, joined, blur X, blur Y; Upsample only below Lighting 3. Numbers at Lighting 3: 8 directions, 4 steps, blur 4, radius 4, bias 0.2, power 1, sharpness 3 (10 near), small 1, large 3, camera near 0.5, far 750.
- PROVEN, differences from Anno 1800: it reads the surface's own normals (normal maps, decals blended in), not those of the faces; every solid effect takes part, plants, cloth and props too. Which effect writes them is read from the "Deferred" technique in its shipped file (`gbuffer_effects_117.py`): decals and streets blend in, glass, hair, water and cut-outs do not.
- HOW: the scene shader itself draws the normals, in a version that ends before the light (`gl_viewer.SURFACE_NORMALS`).
- TEXTURES: Anno 117's lamp shadow map has its own slot now (`LAMP_ATLAS_UNIT`, 37); before, it lay in the slot of the occlusion picture. The surface version with lamp shadows needs one texture more.
- MEASURED: raw result against an independent CPU version, `lighthouse_egypt_01`, 6000 points: 0.96 of 255 apart on average, median 0.45, 99 % within 6.3, worst 19.5. Picture mean by day: `lighthouse_egypt_01` 24.59 -> 24.13, `ceremonial_ground` 27.41 -> 26.87, `birch_01` 24.94 -> 23.99; at night `coliseum_small` 32.84 -> 32.55. Time a frame: up to 2.8 ms more on `coliseum_small`, under 1 ms on the others.
- CHECKED in the app: day, night, studio and back, parallel view, exploded view, wireframe: 0 graphics errors, the same picture on return. `audit_games_apart`: 0 of 80 objects changed in each game (it does not cover shaders). Anno 1800 `scooter_factory` and `production_colony03_08`: equal, except the random faults named under "Open issues".
- FIXED on the way (117, older fault): a building with lamp glows stopped drawing with an error in the parallel view (`gl_light_volumes`). The glows are left out there.
- LEFT OUT: the parallel view (as in 1800); the material's own AO rounded to 2 bits with a dither, as the game stores it; one normal per pixel, not per sample of the edge smoothing; the lower Lighting levels. INFERRED: that `cSceneNormalsBuffer` is the first G-buffer picture, and that the camera's far distance is the ViewDistance setting. APPROXIMATE: ground decals stand in for the island's terrain, facing up where they fade out.
- TESTS: `test_ambient_occlusion_117` (7), one more in `test_light_volumes`.

## Sun shadow map of Anno 1800 in parts (2026-12-23)

Item 12 of the work plan. One straight 2048 box covered the view, so shadows of people, railings and scooters were soft or blocky close up. The game divides the view into one to four parts, each with its own piece of one 5120 map.

- CORRECTED: the older notes named trapezoids fitted on the processor (`0x141ea1380`, `0x141ea5ce0`, `0x141ea9640`). PROVEN: every Shadow level sets mode 6 (`0x14f8dcd00`, copied whole into the manager by `0x14f9b28a0`), which `0x141e9e3a0` turns into 4, "the shader fits the parts" (`0x141ea5510`, `0x141dc1350`). The shipped shaders read only that result (`cShadowInformation`). The trapezoids are not used.
- PROVEN, by Shadow level 0 to 4: map 2048, 2560, 3072, 4096, 5120; parts at most 2, 2, 3, 3, 4. The app uses level 4, the menu's best. The constructor's step 0.2 is overwritten with 0.25 by the same function.
- PROVEN, rules: number of parts = ceil(((max(upward share of the middle and of the top edge of the view) + 1) / 1.3)^2 / 0.25). Splits, whole-unit boxes, water level y = 0, depth margin 10, 10 % overlap and its blue-noise mix: `shadow.fx` and `functions_shadow.fxh`. No sun shadow beyond 500 units.
- FIXED: `shadow_partitions_1800.py` reads the numbers from the exe and the shipped shaders; `gl_shadow_partitions.py` (both games since item 101; the shared base is `shadow_partitions.py`) draws the depth, measures it and draws the parts. A number NOT FOUND is reported and the single box is used.
- DIFFERENT PLACE: OpenGL 3.3 has no compute shaders, so the measuring runs in fragment shaders and its few numbers are read back; the game keeps them on the graphics card.
- MEASURED: splits and boxes equal an independent calculation from the same depth picture on `scooter_factory` (4 parts) and `production_colony03_08` (3 parts). A still picture costs nothing more (6.3 ms); turning the camera 6.3 -> 10.5 ms a frame on `scooter_factory`, 6.2 -> 6.3 on `production_colony03_08`; 25 ms once at the start.
- CHECKED: day, night, studio and back, parallel, exploded, wireframe, very far, straight down: 0 graphics errors. `audit_games_apart`: 0 of 80 objects changed in each game. Anno 117 `lighthouse_egypt_01`: at most 1 of 255 apart (rounding), 0.00001 on average.
- KEPT AS SHIPPED: with three parts the second is cut by 0.6667 and can come out empty when the building is close; the switch from the first to the third then has no soft mix.
- `cLastFrameBlend` is built since 2026-12-24 (`app/shadow_glide.py`): a part's end is mixed with last frame's by clamp((moved - 2) * -0.5) * clamp((cosine of the turn - 0.8) / 0.2) * 0.9; not the last part's, and not when the number of parts changed. PROVEN in the measuring pass 0x141dc1350, the numbers are read at 0x141dc1abf, 0x141dc1ae1, 0x141dc1b1c, 0x141dc1b24 and 0x141dc1b3a. Measured on town_hall while the camera turned: a border moves at most 0.33% of its distance per frame instead of 2.4%. The end of the glide is the viewer's own rule: it draws on until what is left is under one step of the 8-bit noise, then takes the exact end, so the still picture is the same to the pixel. 
- LEFT OUT: the processor-side builders for modes 1 to 3 and 5 (no menu level uses them); the parallel view and the studio worlds, which keep the single box (the game has neither). INFERRED: blended parts count for the second depth picture (`cDepthTexAfterTransparent`); which of them write depth in the game was not checked. UNKNOWN: the map's depth format (24 bits here). NOT COMPARED with a game screenshot.
- SINCE 2026-12-27 (Rust): what looks away from the sun casts no shadow, as in the game (`files/src/sides.rs`; rule and addresses: `ANNO1800-MATERIALS-SHADERS-MAP.md`, last section). Pictures at 3840x3840 from three sides with and without it (`--still backs`): heavy_06 0.02, 0.01 and 0.03 % of the dots, cultural_02_main 0.12, 0.09 and 0.28 %. Only fine differences at edges, no hole, no lost shadow.
- TESTS: `test_shadow_partitions_1800` (15).

## Sun shadow map of Anno 117 in parts (2026-12-23)

Item 101 of the work plan, decoded in Anno117.exe on its own. One straight 2048 box covered the view and the soft edge came from the viewer's own disc of samples. The game divides the view into up to four parts in one 5120 map and has its own table of sample places. Addresses are those of the analysed copy; the app finds the instructions in the installed game by their bytes.

- PROVEN, by Shadow level 0 to 4 (`0x14a07ab40`, copied to the manager by `0x1425e1c50`): map 2048, 2560, 3072, 4096, 5120; parts at most 2, 2, 3, 4, 4; reach 200, 250, 300, 400, 500; step 0.25. The app uses level 4, the menu's best.
- PROVEN, number of parts (`0x1425e4530`): like Anno 1800's, but one more as soon as there are two, because the last part holds the whole view from 0.05 before the eye to the reach, for the fog (`cShadowVolumetricCascade`). The game divides only its main picture this way (engine +0x3bc = 1).
- PROVEN, other differences from Anno 1800 in the shipped `shadow.fx`: distances start at 0.5; the other parts share 0.8 of the reach; the 0.6667 shortening is commented out; depth margin 20; lines into the sky up to 0.1 below the level count for the last part; no soft mix into the last part.
- FIXED: `shadow_partitions_117.py` reads these numbers, the blue noise (`blue_noise_32`) and `shadow_rules.py` the 16 sample places (`cShadowSampleOffsets`) from the exe and the shipped files. `shadow_partitions.py` is the shared base, `gl_shadow_partitions.py` (before: `gl_shadow_partitions_1800.py`) the shared drawing; each game keeps its own rules. A number NOT FOUND is reported and the single box is used.
- MEASURED: ends and boxes of the parts equal an independent calculation from the same depth picture on `lighthouse_egypt_01` (4 parts in two views, 1 straight down) and `institution_01` (3 parts). A still picture costs nothing more (6.3 ms). Turning the camera: 6.3 ms a frame before and after on the lighthouse, 6.3 -> 8.3 on `institution_01`; about 27 ms once at the start.
- CHECKED: day, night, studio and back, parallel, exploded, wireframe: 0 graphics errors in both games. `audit_games_apart`: 0 of 80 objects changed in each game. Anno 1800 `scooter_factory`: equal in every pixel.
- `cLastFrameBlend` is built since 2026-12-24 (`app/shadow_glide.py`): a part's end is mixed with last frame's by clamp((moved - 2) * -0.5) * clamp((cosine of the turn - 0.8) / 0.2) * 0.9; not the last part's, and not when the number of parts changed. PROVEN in the update 0x1425e26e0 (manager +0x6c, written at 0x1425e2a26); the numbers are read by byte pattern, found at 0x1425e297b and 0x1425e29d4 (analysed) and 0x1425e3acb and 0x1425e3b24 (installed). With a forced number of parts the game uses 0.99 instead of 0.9. Measured on kontor_03 while the camera turned: a border moves at most 1.8% of its distance per frame instead of 9.7%. The end of the glide is the viewer's own rule: it draws on until what is left is under one step of the 8-bit noise, then takes the exact end, so the still picture is the same to the pixel. 
- LEFT OUT: the rule that an object smaller than 1024 map dots casts nothing in a part (`cShadowCullSize`; the app joins objects by material and does not know them singly, so small things cast shadows here that the game leaves out); culling per part and the occupation map (they only save work); the lower Shadow levels; the wider blur of light through skin (`model_skin.fx`) and the experimental tree blur; the fog that uses the last part; the parallel view and the studio worlds, which keep the single box. The measured numbers are read back to the processor, because OpenGL 3.3 has no compute shaders. UNKNOWN: the map's depth format (24 bits here); who sets a forced number of parts (`0x147469d30`, manager +0x968). NOT COMPARED with a game screenshot.
- SINCE 2026-12-27 (Rust): what looks away from the sun casts no shadow, as in the game (`files/src/sides.rs`; rule and addresses: `ANNO117-06-SHADERS.md`, last section). Pictures at 3840x3840 from three sides with and without it (`--still backs`): theatre_01 0.03, 0.04 and 0.03 % of the dots, forum_01 0.10, 0.06 and 0.02 %. Only fine differences at edges, no hole, no lost shadow.
- TESTS: `test_shadow_partitions_117` (11), `test_shadow_partitions_1800` (15).

## Contact shadows of Anno 117 (2026-12-23)

Item 102 of the work plan. The thin shade where roof tiles, ridges, beams and railings touch, which a shadow map is too coarse for, was missing. The game walks from every pixel 0.2 units towards the sun through the depth picture (`screen_space_shadows.fx`). Addresses are those of the analysed copy; the app finds the instructions in the installed game by their bytes.

- PROVEN, numbers (constructor `0x14ada9520`, handed over by the pass `0x142480d30`): reach 0.2 in 6 steps, thickness 0.04, share of the sun's light 0.5, fading out from 140 to 200 units, no weakening by step. On for every Shadow level but the lowest (`0x14a07ab40`, +0x194), off in the second picture (engine +0x3bc = 2).
- PROVEN, order: after the fine darkening ("SSAO", then "Screen Space Shadows", `0x1422abff0`), from the scene's depth (`0x1472e1a70` +0x560). The light takes `shadow = min(lerp(1, sss, 0.5), shadow)` (`functions_lighting_base.fxh`); the older note "sun *= ..." was wrong.
- PROVEN, shader switches: the shader setup `0x1425d8d60` sets `USING_DEFERRED_SHADING` while settings +0x13c is 0 (its start value), which turns the small random start of the walk on. The fade far away needs +0x13c = 0 and no upscaler (`0x14adaa950`), the state the app draws in.
- PROVEN, who takes them: everything lit from the shared surface pictures, and skin. Not glass, water, hair and see-through models (`BRDF_FLAG_DISABLE_AO`).
- ADDED: `screen_shadow_117.py` (numbers, receivers, the shipped shader text as GLSL) and `gl_screen_shadow_117.py` (the pass, on the depth that the fine darkening has drawn). A part NOT FOUND is reported and turns them off.
- FIXED on the way (Anno 117, `ambient_occlusion_117.receives`): see-through models took the fine darkening; the game switches it off for them. LEFT: their own AO map still counts here, in the game it does not.
- MEASURED: equal to an independent calculation from the same depth on `institution_01` by day (18,000 pixels) and `lighthouse_egypt_01` at night (17,147 of 17,148; one rounding edge). It costs about 0.2 ms a picture (6.4 -> 6.6 ms on `institution_01`).
- CHECKED: day, night, studio and back, parallel, exploded, wireframe: 0 graphics errors in both games. `audit_games_apart`: 0 of 80 objects changed in each game. Anno 1800 `scooter_factory`: equal in every pixel. Some pixels get brighter; all of them touch a darkened one, which is the game's sharpening.
- LEFT OUT: `csBilateralBlur`, which is in the file but not run by the pass; multisampling and the path without a random start (forward shading only); the frame counter, which moves the random start from frame to frame (held at 0, so a still picture stays still); the parallel view and the studio worlds, which have no such pass. UNKNOWN: the name of settings +0x13c, and engine +0x220 bit 0x80, which sets the share to 0. NOT COMPARED with a game screenshot.
- TESTS: `test_screen_shadow_117` (10).
- MOVED 2026-12-26 to Rust (`contact_shadow_117.rs`, `contact_shade.rs`). theatre_01 by day, 512 x 512: 2.4 % of the pixels change, 0.7 % by more than 8 of 255; 0.1 to 0.2 ms at 3840 x 2160. Not compared with Python's picture.

## Alpha limits of props, and darkening in the parallel view, Anno 1800 (2026-12-23)

Item 33 of the work plan. Its note named two gaps of the corner darkening; the alpha limits turned out to be wrong in the picture and the shadows as well.

- PROVEN (shipped shaders). Plant, Grass, Pebble and Decal Detail test alpha in two ways, `ref` = cAlphaRef:

| Prop type | Picture with edge smoothing (MSAA_ENABLED) | Picture without | Sun shadow |
|---|---|---|---|
| Grass, Pebble (no .prp is a Pebble) | drop below 0.25 x ref, then show in the share lerp(ref, alpha, 2) of a pixel's samples | min(18 x ref, 0.9) | Grass casts none (`ENABLE_PROP_SHADOW_CASTING` left out); Pebble ref |
| Decal Detail | the same | ref | casts none |
| Plant | the same, but alpha x \|normal . to eye\| ^ leaf mask is what 0.25 x ref drops: leaves seen from the side go | ref | cShadowAlphaRef |
| SimplePBR | ALPHA_REF 0.3 (was so already) | the same | the same |

- PROVEN (Anno1800.exe): the prop category function `0x141d82b70` withholds its first bit from the types 2, 5 and 7: Grass, Decal, Decal Detail. INFERRED: that bit is the shadow pass; the shaders say the same on their own.
- COUNTED in all 3,405 .prp files: Grass 49, Decal Detail 1,150, Plant 488 (many with a shadow limit of their own).
- FIXED: `prop_alpha_1800.py` reads all of this from the shipped effects; the viewer picks the column by its own Edge smoothing switch and fills the samples itself (`gl_SampleMask`). Exports and Blender keep cAlphaRef: they have no such samples. Shadows follow the table only in Anno 1800's own light, the studio worlds keep theirs.
- WRONG TURN, not shipped: the first build used the column "without" while the viewer smooths edges; the grass in `cactus_big` vanished.
- ADDED, darkening in the parallel view: the game has no such view, so this is the app's extension of the game's shader. Three places in its text no longer shrink with the distance (`ssao_shader_1800._PARALLEL`); the rest and all numbers stay. The eye is taken to stand where the perspective view of the same size has it.
- MEASURED: the parallel view against an independent calculation of the raw darkening, 6 objects, 2,500 pixels each: median difference 0 to 0.2 of 255; largest 0.6 in the 5 where the depth was read as the card stored it (16-bit, within its rounding). Frame time unchanged (6.2 to 6.4 ms before, 6.2 to 7.2 after, `production_colony02_24_field_03`).
- CHECKED: `audit_games_apart`: 0 of 80 objects changed in each game (the change is in the drawing, not in what is read). Anno 117 `institution_01`: old against new differ by at most 1 of 255, as two pictures of one version do. Day, night, studio, parallel, exploded and wireframe, smoothing on and off: 0 graphics errors.
- LEFT OUT: depth and normals for the darkening have one sample a pixel, so a prop is there once its first sample is; ordinary models test alpha once a pixel, while the game tests it per sample (`model_common.fxh`, USE_ALPHA_REF with MSAA); the pollution scenario, which thins tree leaves (cAirQuality is taken as none); fading between detail levels; the side-on test in the depth used to fit the sun shadow's parts, which only decides how large they are. Without `GL_ARB_sample_shading` a pixel is there or not. Anno 117 has no darkening in the parallel view: its shader is another one. NOT COMPARED with a game screenshot.
- TESTS: `test_prop_alpha_1800` (10), one more in `test_ambient_occlusion_1800`.

## Cloud shadows, Anno 1800 (2026-12-23)

Item 28 of the work plan. Clouds that one does not see drift over the scene; they weaken the sun, or in the New World strengthen it.

- PROVEN (light, `functions_shadow.fxh:157-219`, `functions_lighting_base.fxh`): `cCloudTex` alpha is read at the ground position at two scales and averaged. `CalculateCloudShadow` turns it into a limit for the sun's shadow (`GetShadow`: the smaller of both) and `CalculateInverseCloudShadowFac` into a factor of the sun's light, diffuse and highlight. `model_water.fx:561-565` limits their product to 1.
- PROVEN (the flag is turned round, Anno1800.exe `BACS::vfunc9` 0x141e9e3a0): 0x141e9e596 sets `cInvertCloudShadows` to 0 when the document's `<InvertCloudShadows>` (light data +0x874) is 1. So 0 means dark patches and 1 means bright ones. The shader comment alone suggests the opposite, and older notes that say all documents brighten are wrong. Of the light documents 65 have 0 and 23 have 1; the 28 without the flag are 27 global ones and one more.
- PROVEN (drift, 0x141e9e5c6-0x141e9e6b6): each frame adds seconds x speed x wind strength x wind direction x (0.02, 0.015, 0.005, 0.02) to `cCloudShadowsDeltas`, each kept within one picture. The app reads the four numbers at 0x141e9e608, 0x141e9e611, 0x141e9e61d and 0x141e9e626.
- PROVEN (picture): `LightSingleton_UpdateFrame` 0x141e798ff binds field +0x88 of the water object 0x1462bc748, which 0x141ec3510 fills with `data/graphics/effects/water/caustics.dds` (256 x 256, DXT5). Its colours are the water's light pattern, its alpha is the clouds. `cloud_layer` belongs to the cloud layer one sees, not to these shadows.
- ADDED: `cloud_shadow_1800.py` (numbers from the exe, the shipped shader and the light document; one missing means no clouds and a log line `NF-CLOUD-SHADOW-1800`) and `gl_cloud_shadow_1800.py` (shader, slot 39). Models, ground, glass, plants and water take part, in the game's own light only. In a studio world and in Anno 117 nothing changes.
- ADDED (playing): the clouds drift with the view's clock, so a building without any motion of its own gets the play button too. As with water, the drawing rests 20 seconds after the last mouse move.
- MEASURED, sun strength over a whole cloud pattern (1 = no clouds): Old World mean 0.93, least 0.48; Caribbean New World mean 1.06, most 2.01; Amazon mean 0.95; colony_02 mean 0.94, least 0.42; dlc03_01 mean 0.96.
- CHECKED: 56 picture points of 4 objects, each against a picture lit evenly with the cloud value that Python computes for its place: at most 1 of 255 away for the ground points of the farm and the two fountains (42 points); in the park 9 of 14 are equal and 5 are 1 to 10 away, INFERRED because they lie on plants above the ground height that the calculation assumes. For the farm and the fountains the pattern was moved so that a cloud stood over them. With the pattern mirrored on purpose the errors are larger. Drawing time 6.1 ms with and without. TESTS: `test_cloud_shadow_1800` (9).
- LEFT OUT: the place of a building on its island is unknown, so the pattern starts at the view's origin and at second 0. Since 2026-12-23 the wind turns and gusts as in the game ("The wind, Anno 1800" in `cloth-and-plants.md`). Smoke that receives shadows takes the clouds too since 2026-12-24 ("Shadows on smoke" in `particles-and-effects.md`). The game computes plants' clouds at the corners of a leaf, the app at every pixel. The visible cloud layer is not drawn. Two states of the game are not followed: the drawing option that switches clouds off (bit 0x12 of [0x1462d7748]+0x310) and the one that stops the drift (+0x388). Not compared with a picture of the running game.

## Texture slots and the graphics card's limits (2026-12-23)

- FIXED (both games, `plant_wind_1800.NOISE_UNIT`, `GUST_UNIT`): the plant wind maps (flat) had slots 21 and 22 of the sky's cube maps. OpenGL forbids two kinds of texture in one slot of one shader; the RTX 4090 driver let it pass, a stricter driver may refuse the draw. It concerned every model, not only plants, because the slots are set for every frame. They have 33 and 34 now.
- ADDED (`gl_limits.py`): at the start the log's "GL driver" line shows what the main shader needs of each texture limit, counted in the shader text. A driver below the shader's OpenGL version, or a card with too few textures, gets the simple Tk drawing with the reason written on the canvas (`MeshViewer._show_gl_problem`).
- MEASURED: 32 textures a shader on GeForce RTX, Radeon RX, Intel Arc and Intel UHD (opengl.gpuinfo.org); 16 on old ones such as Radeon HD 4000 and Intel HD 3000/4000.
- CHECKED, reading the slots back at every draw: 2 clashes before (plant and fountain of each game), 0 after (the same and skinned horses); pictures with the old and the new slots are equal in every pixel. A card with 16 textures was simulated. TESTS: `test_gl_limits` (9).
- DONE (2026-12-23, the main shader is split into versions, next entry), was OPEN: the main shader uses all 32 textures that current cards allow, so it must be split, or maps joined in arrays, before an effect adds one.
- SPLIT (both games, `gl_shader_versions.py`): the scene's fragment shader stays one text; parts between `#ifdef GROUND` or `#ifdef WATER` and `#endif` exist only in that version. Textures of 32: surface (models, glass, decals, lines) 19, ground (`SPLAT_MAP_ENABLED`) 28, water (model_water.fx) 25 (the cloud shadows added one to each). `GLMeshRenderer._draw_block` picks the version (`version_for`) and `_use_version` switches to it; whoever draws with another version goes back to SURFACE. What a whole frame has in common must be set inside `_shared_settings().recording(gl)`, or the other versions do not get it. A map that only ground or only water needs goes between its marks.
- FIXED (viewer faults the split uncovered): lines and picking used what the last drawn block had left. A ground decal's terrain hole cut the grid and the markers, and water could be picked only when water was drawn last. `_set_lines` and `pick` now set all they depend on.
- CHECKED: 12 objects (5 of Anno 1800, 7 of Anno 117: water, ground, glass, decals, blends, ripples, dyes, skins) in 9 views each. Equal in every pixel except grid lines and markers in terrain holes; the 1800 frigate cannot tell, its pictures differ from run to run in the old code too. 0 slot clashes in 38000 draws. Drawing time is the same or shorter (117 objects with water 4.2 to 3.3 ms). TESTS: `test_gl_shader_versions` (8).

## Rooms behind windows, Anno 117 (2026-12-24)

Windows in 226 CFGs (115 Roman, 83 Celtic, 28 of the Egypt DLC) were flat and black. The game draws a wooden wall a little behind the glass. `app/window_interior_117.py`; work plan row 84. Viewer label CLOSE.

- PROVEN in functions_pbr.fxh:59-136 (`ApplyWindowInterior`), ported whole:
  - Where: the brightest channel of the night glow map says how much of a pixel is window.
  - Wall: the view ray in the surface's own directions is followed `cWindowInteriorDistance` behind the glass; the wall picture is read there with `cWindowInteriorScale` and `cWindowInteriorOffset`.
  - Light: mip 7 of the same map makes a bright spot on the wall and darkens the rest; looking steeply down adds light. The four numbers are read from the shipped shader when the app runs.
  - It replaces colour and self shadow, and weakens the day glow by the darkening and the night glow by its square.
- PROVEN in Anno117.exe: 0x142594be0 (installed 0x142595d30) loads `window_interior_wall_diff.psd` and binds it as cWindowInteriorTex; the app reads the path from that instruction. No material names a picture.
- PROVEN in the files: 254 materials in 226 CFGs switch it on, all model_pbr.fx. 246 get a room. 8 do not, as in the game: 7 have the night glow map off, 1 names no map. Anno 1800 has the switch in no CFG and in no shader.
- PROVEN: the surface directions are those the app already used (model_base.fxh:14 defines NO_TANGENT_FRAME_EXPORT, so TangentMatrix is used); the directions stored in a window mesh agree in all 801 triangles, after the sign change of model_common.fxh:90.
- FIXED on the way, both games: self shadow is `min(shadow, SelfShadow)` (1800 functions_lighting_base.fxh:994, 117 :1562). The app multiplied them, so relief shaded by parallax was too dark inside a soft shadow edge.
- CHECKED: where each window pixel lands on the wall against an own ray calculation, 1,106 pixels in 8 views of residence_tier02_01_01 and residence_tier03_estate01: 95 of 100 within 0.6 % of the picture's width (the test colours hold steps of 0.1 %). residence_tier02_06 and chieftain_house open with their rooms too. TESTS: `test_window_interior_117`.
- LEFT OUT: Blender exports keep the flat window (glTF has no such material). 3 of the 246 materials have GLOW_ENABLED off but the night glow map on: they get the room, but the app does not draw their night glow. Rain puddles, ash and damage that the shader applies around it belong to the running game.

## Flickering wall of the Hippodrome, Anno 117 (2026-12-25)

- PROVEN (geometry): in `final_hippodrome_arena_phase4_90_lod0.rdm` the outer and the inner face of the upper wall lie in one plane (x = 9.828), cut into different triangles. On the other side there is a gap (-9.828, -9.797).
- CAUSE: the viewer draws walls seen from inside (View menu, on by default). The game leaves such faces out, so there the two never fight for the same pixel.
- FIXED (both games, `app/back_faces.py`): faces that look away from the camera are drawn a hair further back (4 millionths of the depth, the viewer's own number). Test: `test_back_faces`.
- OPEN: the sun shadow of Anno 1800 leaves out faces that look away (model_footer.fxh 457, 470), that of Anno 117 does not (459, 471). The app never leaves them out: right for 117, not for 1800.
- Measured close up on 25 December, pixels that jump in a turn of 0.0004 rad (mean of 5), old -> new: sunny side 147,927 -> 93,994 and
  320,804 -> 278,713, shaded side 25,249 -> 21,356 and 50,856 -> 49,079. The grey triangles on the sunny wall are gone. What still
  jumps is not split by cause.

## Dawn, dusk and night in the Rust program, both games (2026-12-25)

`rust/app` shows the light of a region at four times: `--sees game`, `game-dawn`, `game-dusk`, `game-night`, the entries
of the Lighting menu, and key L goes through them. `app/src/daylight.rs` reads all of them on threads of their own while
the model loads; `files/src/daylight.rs` (`Hour`) says which TimeSlice of a part is there at that hour.

- PROVEN, each game in its own exe: the switch over the time slices is at 0x141c9c4be in Anno1800.exe (day and night
  state at +0x4d04) and at 0x1423278b2 in Anno117.exe (at +0x3c90). Its jump table is read at run time. The addresses
  0x1423266f0 and 0x142325770 in older texts are of an older build of Anno 117.
- Who is at home at night, and which parts belong to a time, changes with the hour; the program says how many.
- Looked at in single pictures: celtic_townhall, Hippodrome (27 parts belong to a time) and priests of Anno 117;
  cultural_02 and two fountains of Anno 1800. All shows ran without errors on one building per game.
- OPEN: not compared with the Python pictures number by number. Parts switch at once, the fade over FadeTime (1800
  0x141c9c400) is missing; so are ApplyRandomOffset, lamps and their shadows. The GLB export leaves out all parts with
  time slices.

## Lit windows at night in the Rust program, both games (2026-12-25)

Each model gets a number from the address where it lies in memory, scrambled; its remainder by three says which of the
three groups of windows (red, green, blue of cNightGlowMap) is lit. How many numbers there are is read from each exe
(`files/src/model_number.rs`: Anno 1800 0x141cab21a, 3; Anno 117 0x1424b59c3, 8). The address is chance, so the viewer
draws it by chance at each start (`dice.rs`): two runs may light other windows, and a picture comparison has to allow
for that. NOT FOUND: no window is lit.
Seen on residence_tier01_01, tier01_05, tier02_05 (117) and residence_tier02_04, tier05_06 (1800), dark by day. Not
compared with the Python program. MISSING: the rooms behind windows (`u_window_room`), the colours of clothes that
Anno 117 takes from the same number.

**Anno 1800 glow rule (job 18, PROVEN, installed exe + shipped source, 2026-12-27).** The engine model shader uses
two per-model values packed into `modelConstant` (`model_base.fxh:135-174`):
- `GetRandomValue(modelConstant) = (modelConstant.y >> 5) & 3` (`model_base.fxh:171-174`) selects one of the three
  `cNightGlowMap` channels; `model_common.fxh:474-512` reads `nightGlowSample[input.NightGlow.y]` (lines 477-482), so
  each model instance lights one window group, not all alike. The engine packs it in `0x141caa610`: the low dword at
  `0x141cab25d` stores `modelConstant.y` at object `+0xa0`, with bits 5..6 = `t48 % 3` (`t48*32 + t48/3*-96` at
  `0x141cab25d..26d`); Rust already does the same channel choice per model (`model_number.rs`, `scene.frag:2426-2428`).
- `GetElectrifiedValue(modelConstant) = (modelConstant.x >> 29) & 1` (`model_base.fxh:143-147`); engine packing at
  `0x141cab20b` stores `modelConstant.x` at `+0x9c`, where bit 29 is bit 25 of `[arg2+0x30]` (word masked `0x2000000`
  shifted into bit 29). The shader picks one of two hard-coded night colours from that bit (`model_common.fxh:498-510`):
  `{0.9, 0.3, 0.0}` when not electrified and `{0.75, 0.7, 0.45}` when electrified, then lerps to the day colour over
  `LinearStep(0.9,1,cDayNight.x)`; `cNightGlowBrightness` scales the mask and the `FixBC7GlowArtifacts` threshold is
  0.35. Rust currently fixes the first colour in `scene.frag:2445` and does not carry the electrified bit; this is the
  remaining viewer gap for 1800 night glow (the channel/group part is already implemented). *Checked 2026-12-27 against
  `model_common.fxh:474-512`:* the three groups, the threshold, the day curve and the colour without electricity are the shader's own; the
  second colour needs a building that has electricity, which the viewer has no switch for (no fault, a possible addition).

## Lamps light walls and ground in the Rust program (2026-12-25)

`files/src/lamp_light.rs` works out what each lamp gives at a moment, `lamp_light_1800.rs` and `lamp_light_117.rs` hold
each game's own rule, `render/src/lamps.rs` hands it to the card, `app/src/lamplight.rs` joins it to the model. The
numbers are read from the exe at start; one that cannot be read means no lamps.

- Anno 1800 (reader 0x141ca2c40, update 0x141ca1e40): colour times strength, power 0x141d8da0c (2.2), factor on surfaces
  0x141d8da65 (3), darkest lamp 0x141ca251f (0.01), limit of the falloff 0x141ca3030 (2). Reach = range times scale.
- Anno 117 (reader 0x1423311c0, update 0x142330342): power 0x14232fd41 (2.2), factor 0x14258510e (3), darkest 0x1425850ef
  (1e-4), LightFactor and LightFalloffEps from globals.xml. Reach = scale * sqrt(strength * LightFactor / eps).
- The number of cells comes from `functions_light.fxh` of each game.
- INFERRED: which way a spot points (the shader compares with the way from the surface to the lamp, so the aim is handed
  over reversed; of two upload loops in 117 one reverses it, 0x14258552e, one does not, 0x142585433), and lamps with a
  graph in 117.
- Seen on five buildings, night and day, with and without lamps; not compared with the Python program.
- Since 2026-12-26 lamps on joints and people move with them, and lamps go with their pieces. A lamp on a joint goes
  with the nearest piece. The pieces were judged by eye on one explosion only.
- MISSING: shadows of lamps (117), glow, volumes, flares, the fade at
  dusk, area lamps of 117 (kinds 5 to 8; reported as not drawn).

## Light settings and depth blur in the Rust program (2026-12-26)

- "Light settings..." (`app/src/desk/lighting.rs`, `wishes.rs`): lamps, light of the game, and the sliders of the studio.
  Checked on eight pictures of heavy_06; the panel itself was not yet tried in a real window.
- "Depth blur and contact shadows" (`render/src/depth_blur.rs`). Lines of bones, markers and the chosen part are drawn
  after it and stay sharp; the Python program blurs them.
- MISSING: the contact shadows that Anno 117 has in its normal picture (`app/screen_shadow_117.py`).

## Water, surfaces, lamps' glow, lava and sky in the Rust program (2026-12-26)

Looked at once in pictures without a window, not compared with Python pixel by pixel: 1800 lake, fountain_01, rock_moderate_10,
man_with_lantern, residence_tier02_04, cultural_02_main; 117 ornament_2x2_fountain_01, small_bathhouse_01, lava_splash_01,
food_bakery, celtic_townhall, theatre_01, coliseum_naumachia, priest_group_vulcan_01.

- Water, both games: `files/src/water.rs`, `mirror_rules.rs`, `ripples_117.rs`. CLOSE: rough water of 117 averages 8 rays
  at once, the viewer's own number; MISSING: the ground of 117 in the mirror, rings of a show's blast.
- Surfaces: `surface_rules.rs`, `layered.rs`; layers, relief, turned and scrolled places, second layer and rooms (117),
  sharpness at a slant. The shadow map does not know relief and scrolling. MISSING: the ambient map on second places.
- Glow, beams and flares: `volume_rules.rs`, `volumes.rs`. Shadows of lamps (117): `lamp_shadow_117.rs`; CLOSE: one map a
  lamp, the game has two, for what stands still and for what moves.
- Lava rivers (117): `lava_117/`, `lava.rs`. MISSING: sky, shadows and lamps on the lava.
- Reflected sky: `environment.rs`, `sky_cubes.rs`; CLOSE: sizes and numbers of rays are the viewer's own. MISSING: clouds.
- Stone on rocks (1800): `stone_text.rs`. MISSING: grit, tint, the normal of the ground.
- Colours: clothing (117), owners, props (1800). The palettes of 117 are plain pixels in a .dds: `unpacked::loose`.
- Holes that a building cuts into the ground: `cutouts.rs`. Lines behind walls: `Shown::lines_behind`; neither was
  looked at in a picture of its own.
- FIXED 2026-12-26: the Rust program never set `u_anno_mode`, so lamps, glow and the gloss of glass of Anno 117 followed the rules of Anno 1800 (a lamp did not get weaker with the distance; the volcano `volcano_main_performance_01` was white from second 37 on). Seen in one picture of the volcano; other objects not compared with Python.
- FIXED 2026-12-26: making ripples, waves and lava, and drawing the lamps' shadow maps, left another framebuffer bound; the window stayed black for objects with ripples. They go through `targets::beside` now. A check without a window cannot see this fault.
- PROVEN, Anno 117: a lamp with a ColorGraph skips Diffuse.rgb and the tint's colour (0x14232fd33); 0x142330490 mixes two keys, raises that to the usual power and multiplies by Diffuse.a, LightFactor and the tint's strength. Range does not end the light; it goes into the size by which far lamps are left out (0x1425852aa). **[Job 190, confirmed 2026-12-29: branch 0x14232fd33, powers 0x1423306d2/e2/706, multiplies 0x14233074f..77e, tint strength state alpha light+0x90 stored 0x14232fe26; Range culling uses light+0x80 at 0x142585274..2f8 (expr 0x1425852ce/2e4, compare 0x1425852f8; 0x1425852aa same block); see "Job 190".]**

## Decode list E24 and E27, and rippling sheets (2026-12-26, read by Claude in the shipped shader sources)

#### E27 Which texture stops at its edge, Anno 1800: PROVEN (shader sources)
- The names of the samplers say it: `constants.fxh` DEFINESAMPLER, s0 to s11 (`cAnisoClampSampler` CLAMP s7, `cAnisoWrapSampler` WRAP s8).
- Everything of a model, a cloth or `decal_pbr.fx` repeats: colours, normals, metal, occlusion, dye, night glow, ripples.
- It stops at its edge: both pictures of `decal_terrain.fx` (lines 223 and 233) and what `terrain_baking.fx` lays on the ground from them
  (533 and 543); `cHeightMap` (`functions_parallax.fxh`, `decal_pbr.fx:368`, `street.fx`); `cTextureAtlasTex`; `cWaterFlowMap`, `cWaterInfoMap`.

#### E27 the same, Anno 117: PROVEN (shader sources)
- Here `cHeightMap` repeats (`functions_pbr.fxh:247`, `functions_parallax.fxh:53`, `decal_pbr.fx:574`), and so does everything else of a model.
- It stops at its edge: the pictures of `decal_terrain.fx` (97 and 107), laid on the ground by `terrain_baking.fx:892` and `:901`; logos and
  patterns of `cloth.fx` (388 to 457) and `model_common.fxh:478`; the blurred window mask (`functions_pbr.fxh:109`); `cWaterFlowMap`, `cWaterInfoMapRG/BA`.
- Not checked: which entry of the table 0x145571868 belongs to which name; the wrap mode is taken from the name.
- Viewer: height maps and window masks did so already. New: the pictures of `decal_terrain.fx` (`SurfaceRules::paving_ends`, read from
  each game's own `terrain_baking.fx`; `Looks::paving`). In the source since 2026-12-26; not looked at closely in a picture.

#### E24 Holes in the ground, both games: PROVEN (shader sources and pass lists)
- `model_cutout.fx` and `model_volume_cutout.fx`, technique CutOut: pass 0 marks the hole in the stencil where the ground does not hide it, pass 1
  (only CUT_OUT_TERRAIN) sets the depth there with ZFunc ALWAYS and takes the mark away. The colours stay. What is drawn afterwards is seen in the hole.
  1800 lines 268 to 341, 117 lines 332 to 424.
- **When (PROVEN; each game runs its list of passes from first to last: 117 `0x1422bab00`, 1800 `0x141c423d0`):** after the depth of the ground and before
  that of the models. 117 (names given at `0x1422aca10`): Terrain Depth `0x1422acaa6`, CutOut (G-Buffer) `0x1422acad9`, Model Depth `0x1422acb03`, then the
  colours of the terrain `0x1422acb22`. 1800 (`0x141c389b0`): Terrain (Z Pre-Pass) `0x141c389ef`, decals `0x141c38a35`, CutOut `0x141c38a5b`, models
  `0x141c38a7d`, then the colours from `0x141c38d6e` on.
- **Why no ground is seen in it (PROVEN):** the ground is coloured only where the depth is still its own, ZFunc EQUAL (1800 `terrain.fxh:1984` to `2023`,
  117 `terrain.fxh:2476` to `2495`).
- **Its edge (PROVEN):** the hole's own triangles, as the camera sees them. They come nearer to the camera first, so that the flat ground does not hide
  them: `Z_BIAS` 0.5 m in 117, 0.3 m in 1800 (`ApplyDepthBias`: 117 `functions.fxh:1443`, half the way at most; 1800 `functions.fxh:1006`).
- A decal of the ground (`decal_terrain.fx`) is baked into the picture of the ground, so a hole cuts it whatever stands first in the file. One of
  `decal_pbr.fx` is not: it only must not be behind what is there, so it lies over an empty hole too (PROVEN from both shader sources).
- **Viewer (Rust, 2026-12-26):** the ground is cut by the hole's own triangles seen from above (`app/src/holes.rs`). The picture of 256 dots that lay over
  it and made the edge coarse is gone; `cutouts.rs` only keeps how far each hole is open. CLOSE: from above, not as the camera sees them. COUNTED over all
  .cfg: 479 of about 620 holes of 117 and 353 of about 410 of 1800 lie flat, where both are the same but for their height (0 to 0.3 m); about 112 and 26
  slant or stand upright (mines, tombs, tunnels), and of those too little is cut.
- **It stays so (decided 2026-12-27, from a count by the games' own rule).** With `cAdjustToTerrainHeight` 1 both games first set a hole onto the ground under it: height
  of the ground there minus that of its object is added (117 `model_cutout.fx` 126 to 140 with `functions_terrain.fxh` 537 and 854; 1800 `model_cutout.fx` 104 to 147
  with `functions_terrain.fxh:295`). In 117 a bit of the placed object, `GetNoTerrainAdapt`, takes that away; who sets it is UNKNOWN. Counted that way:
  - 117, 278 objects with a hole in a ground of their own: 1,029.7 m2 at 0.00 m and 1,722.2 m2 at 0.05 m. Deeper, so that the push toward the camera does not bring
    them up: only the eight coal mines (0.35 to 1.10 m), `mountain_minerals*` (to 0.35 m) and `egypt_basin_*` (0.05 to 0.15 m).
  - 1800, 337 objects: 2,075.0 m2 at 0.00 m and 45.9 m2 at 0.05 m. Deeper: harbours and mining slots (to 0.50 m), `digging_hole.cfg` (0.25 m), and one at 4.30 m, the bed
    of the river under `production_colony02_23_main_01.cfg`.
  - Closed shapes (`model_volume_cutout.fx`): the games cut where the ground lies inside them. 11 meshes in 117, all but one in mines and tombs, whose section with a
    flat ground is 0 to 5.5 of 10 to 17 m2; 7 meshes in 1800, mining slots and four quest objects, 8.6 to 19.3 of 15 to 24 m2 in the slots. They are made for a slope.
  - So each hole that ours cuts in another way belongs to an object whose ground in the game is no flat square: a slope, a coast, the bed of a river. A mark on our flat
    ground would hide the floor of the tunnel or basin there; the cut from above shows it. At the height of the ground both ways cut the same.
- **There is no separate list of holes in either game (PROVEN, installed exes, 2026-12-26).** The CutOut geometry is an ordinary model
  part submitted to the model renderer's CutOut pass; the state/visibility test is the normal part test, so a hole is drawn only while its
  part is drawn. The viewer's OPEN line above is wrong for the games: `rust/app/src/model.rs` should leave out the hole of a part that waits
  for a state that is not up.
  - **Anno 117.** Model renderer lists live in manager `[0x1472e7308]+0xE40` (24 passes, stride 0x48). `0x142627de0` enters an object by
    material and pass: at `0x142627f1c` it asks `0x1424b5cb0` for the material's pass bits, then `0x142627f90..98` tests
    `shlx ecx, 1, pass; test r9d, ecx`. `0x1424b5cb0` takes the material ShaderID `[material+0x68]` and, for ShaderID 5 (or 4), returns
    `0x180000` at `0x1424b5ebb` (jump table `0x1424b603c`; bit 19 = 0x80000 is the CutOut pass; the pass starter `0x1422ae2c0` puts
    `edx=0x80000` and jumps to `0x142625ea0`, registered for both "CutOut (G-Buffer)" and "CutOut (Forward PreZ)" at `0x1422acae7` /
    `0x1422acd9d`). State: VISIBILITY_TRANSFORM runtime `0x1424d9980` (table `0x145590450` slot +0xE8) calls `0x1424d94e0` ->
    `0x14abba0f0`, which reads the Conditions mask `[config+0x10]+0x18` and tests `test dword [record+0x3C], mask` at `0x14abba111`;
    matching is shown, else hidden. Mode 1 (`[config+0x24]`, AnimationTime `[config+0x20]`) fades the record colour's alpha (dword
    `+0x2C`, `0x1424d9ad1..b84`), mode 2 fades scale (`+0x1C..+0x24`); `0x1424d9980` ends in `0x1424d9570` (state bits + dirty flag
    `record+0x44 |= 0x100`). `model_cutout.fx` `psCutOut`: `input.Alpha` comes from `UnpackModelAlpha(perFrameData) * entityColor.a`
    and if not 1 it computes `alpha = saturate(alpha - 0.5) * 2` and `DitheredClip`s it (lines 409-422) — at alpha 0 the part makes no mark.
  - **Anno 1800.** The model pass lists are rebuilt each picture: `0x141e0a2e0` goes through the visible objects of a view. Per object it
    calls interface `+0x48` slot `+0x18` (`0x141452300`, returns the object pass mask `[interface+0x48]`) and tests the pass bucket mask
    (`test [rbp], eax` at `0x141e0a387`). Per part (`0..vtable+0x10` = `0x141cab770` part count) it asks `0x141cab7b0` for the part pass
    mask and tests `test [rbp+8], eax` at `0x141e0a3bf`; a passing part builds its key (`0x141cab640`) and is inserted by `0x141e22280`.
    For ShaderID 5 (`[part+0x40] == 5`) `0x141cab7b0` returns `0x40` (or `0xC0` when object mask `& 0x2070 != 0`) at
    `0x141cab8b9..0x141cab902`; the CutOut pass `0x141ed5410` calls `0x141f1dff0(..., 0x40, viewMask, ...)` at `0x141ed5587` and draws
    exactly those entries. State: VISIBILITY_TRANSFORM runtime `0x141ccb080` calls `0x141cca420`, which reads Conditions
    `[config+0x10]+0x18` and tests `test dword [rdx+0x34], mask` at `0x141cca43a`; matching calls the part vfunc +0xD8 with `dl=1`, else
    with `dl=0`. Then it computes the fade (mode 1 alpha at `[part+0x24]`, mode 2 scale) and calls `0x141cca4a0` with `dl = alpha > 0`.
    `model_cutout.fx` `psCutOut` takes `input.Alpha = GetObjectColor(modelConstant).a` and dithers `saturate(alpha - 0.5) * 2` — at alpha 0
    no hole is marked.
  - **Checked again in both exes (Claude, 2026-12-26):** every address above that makes the rule shows what is written: 117 `0x142627f95`, `0x1424b5ebb`,
    `0x14abba111`; 1800 `0x141e0a387`, `0x141e0a3bf`, `0x141cab8b9` to `0x141cab8f8`, `0x141cca43a`. ADDED: in 117 `0x142627de0` is the way of
    off-screen pictures only. The normal picture enters parts by `0x142628ee0` -> `0x142628720`, which asks the same `0x1424b5cb0` (`0x142628851`).
    The shader and the pass starters were not read again.
  - **COUNTED, nothing to build (2026-12-26):** all .cfg of both games, each with nothing asked for and with each of its sequences: 398 objects of 1800 and 512
    of 117 cut the ground. A part that cuts AND waits for a state: none in 1800, two ships in 117 (`calidus_flagship_01`, `caeso_best_ship_01`), whose hull
    keeps the water out and which stand on no ground. 16 more have a boat that rocks. A part that what plays hides is not in our list of parts, so it
    cuts nothing already. NOT COUNTED: other variants of 117 buildings than the first, and what .fc files bring.
- The rendering pass body: in 117 the pass starter is `0x1422ae2c0` -> `0x142625ea0` (pass lists above); in 1800 `0x141c39350` ->
  `0x141ed5410` (pass list above). CutOut shadow uses the same model parts and the same visibility/state gate (117 passes 0x07..0x0a
  `CutOut Shadow`; 1800 `CutOut Shadow` `0x141ed55c0`).

#### Rippling sheets in the shadows
- PROVEN: `vsShadow` of both games moves the corners by ApplyWindRipplesVS (`model_footer.fxh`, 1800 line 92, 117 line 169), 1800 also in
  `vsNormalsDepth` (276). Written in `rust/render/src/rippled.rs`, in the source since 2026-12-26.
- CORRECTED 2026-12-26: in the shadows of the lamps of 117 a sheet is stiff in the game too. The call in `vsLocalShadow` stands in a
  comment (`model_footer.fxh:384-386`), and so does that of the wind in plants (`:397`).
- Ours let the plants sway there, and each plant counted as near every lamp. Since 2026-12-26 they stand still in the maps of lamps
  (`lamp_shadows_117.rs`, `reach.rs`; for the sun they sway as before). `theatre_01` at night, 3840 x 2160: lamps' shadows on the card
  0.97 -> 0.38 ms, on the processor 0.77 -> 0.92 ms (one run each); the pictures differ only at people, dressed at random.
  `celtic_townhall`: no pixel differs by more than 12 of 255.

## See-through models of Anno 1800 leave their depth (2026-12-26)

- PROVEN (shader sources): the effects `model_*.fx` whose first `SetStateBlock(X, 1)` names a block with `ZWriteEnable = TRUE` write their
  depth also when they are see-through: icon, impostor, lowpoly, pbr, planet_water, vertex_anim and water. `FALSE`: frame_cycle and video.
  Decals do not. UNKNOWN: `cloth.fx`, which says nothing about it. Not looked up for Anno 117, where nothing changed.
- Particles read the live depth (`cReadOnlyDepthBuffer`, `functions_particle.fxh:655`), and the passes run in the order Transparent Models,
  Bind ReadOnly Depth, Particles After Transparent (`ANNO1800-FRAME-PASS-MAP.md`). So steam ends softly at the surface of a water model,
  not at the bottom below it.
- Viewer: `files/src/mixed_depth.rs` reads the list from the game's shaders, `Material::mixed_depth`, `Renderer::draw_mixed`.
- Compared before and after at 3840: `fountain_01` differs in the water below the steam (at most 73 of 255; the same program twice: 0 there);
  its bushes get their colours at random in every run. `heavy_06` differs at two people, who are dressed at random.

## The blue and yellow of a waterfall are the game's (Anno 1800, 2026-12-27)

`data/graphics/effects/animated/waterfall_01.cfg` looks blue in the middle and yellow-brown at the sides. Taken for a fault; it is none.

- Blue: `waterfall_diff` is one flat colour (46, 74, 130) with a mask in its alpha; `model_water.fx` lights that part as solid (`lerp(litResultWater, litResultNonWater, diffuseAlpha)`).
- Yellow-brown: a steep face mirrors the ground half of `panorama_noon_specular.dds`: its face to the ground is 0.14, 0.11, 0.03 (red, green, blue), the sky half 0.3 to 0.9, 0.4 to 1.1, 0.5 to 1.2.
- `scene.frag` read beside `model_water.fx` (flow, normal, foam, depth, solid part): the same steps. Not compared: a picture of the game itself, where the fall stands before rock.

## The ragged edge of the glass plates is the game's (Anno 1800, 2026-12-27)

`props/storage/glass_plate_stand_multi5.cfg`: the glass in `props_03_diff` has an alpha of 62 to 142 (of 255). `model_pbr.fx` (`USE_ALPHA_REF`) leaves out what is under `ALPHA_REF` 0.3 (`model_materials.fxh:39`),
that is 76.5: so the plates have holes near their upper edge. Before, `cOpacity` 0.743 was multiplied in, which that shader does not know (`DISABLE_MODEL_OPACITY`): most of the glass fell under the limit.

## The shining ice floe is shipped so (Anno 1800, 2026-12-27)

User, with a picture of v0.0.13: "why ice flow is not properly rendering". Asset 100809 "Ice Floes static", variations 1 and 4 (`ice_floes_large_01.cfg`,
`ice_floes_medium_01.cfg`, both draw `icefloe_medium_01.prp`): glaring white, the sides upside down (blue above, white below), black wedges at the edges.
**PROVEN: the fault is in the game's files. Nothing was changed in the program.**

| File below `data/graphics/props/terrain_props/ice/` | First version | What the game takes today |
|---|---|---|
| `rdm/icefloe_arctic_coast_large_01_lod0.rdm` | `data8.rda`, 2019-02-22 | the same |
| `maps/icefloe_arctic_coast_large_01_diff` | `data8.rda`, 1024 wide; every face of the mesh lies on its own part | `data12.rda`, 2019-10-11, 2048 wide, laid out for another mesh |
| `maps/icefloe_arctic_coast_large_01_norm` | `data8.rda`, blue 0.1 of 255 | `data12.rda`, blue 242 of 255 |
| `icefloe_medium_01.prp` | `GLOW_ENABLED` 1 | `data11.rda`: still 1 |
| `icefloe_small_01.prp`, `icefloe_small_02.prp` | `GLOW_ENABLED` 1 | `data12.rda`, `data13.rda`: 0, switched off together with their new pictures |

- The game's own index says the same: `maindata/file.db`, `FileMap`, names archive 12 for the pictures (18 for their sizes `_3` and `_4`) and archive 8 for the mesh.
- The new pictures were made for the Arctic's floe `data/dlc03/graphics/props/terrain_props/vegetation/ice/ice_floes_static/icefloe_large_01.prp` (a mesh of its own, `ENABLE_ARCTIC_SHADING` 1), which
  takes them from this folder.
- Why it shines: "Normal XY, Glow in B and Glossiness in alpha" (`model_materials.fxh:74`). With a full blue the floe gives off about 20 times its own colour in the light of the Arctic
  (`cEmissiveColor` 2 to the 2.2, times `GlowBrightness` 2 to the 2.2) and keeps 5 % of the light that falls on it (`functions_lighting_base.fxh:178`, `:283`): so nothing of its surface is seen.
- **No rule can spare it.** A full blue is how both games make a thing shine on purpose. 1800: of 1,891 normal maps of glowing materials six have a mean blue above 100: two markers, the orange jellyfish, a black
  liquid, `dirt_1x2_02` in `kontor_colony02_03.cfg`, and this one. 117: 3 of 114, two markers and molten glass.
- **The game shows this floe nowhere:** its number stands in none of the 1,157 map files (`.a7m`, `.a7t`, ...) and no other asset names it. The Arctic uses `ice_floes` (114090, placed 981 times) and `ice_floes_static` (114094, 70 times).
- Seen, six sides each: both kinds of floes. Share of pure white on the four sides: this one 67 %; `ice_floes_small_01` 51 % and `ice_floes_small_02` 26 % (no glow; the sun of the temperate region on snow of `cDiffuseColor` 1.5 and 1.33);
  the six floes of the Arctic 0.3 to 4.1 %, with snow above and light through the blue edges.
- Not looked at: whether a script of a quest makes this asset by number.
- **Read again by the `files` helper, confirmed 2026-12-27**, in the shipped archives and shader sources: asset 100809 names the four files (`large_01`, `small_01`, `small_02`, `medium_01`), and `large_01` and `medium_01` both show
  `icefloe_medium_01.prp`. Its mesh is only in `data8.rda`. The pictures are 1024 wide in `data8.rda` and 2048 in `data12.rda` (no later archive has the largest three sizes); mean blue of the normal map 0.1 and 242.3 of 255. `GLOW_ENABLED` is 1 for this
  prop and 0 for the two small ones; the Arctic's prop takes the same two pictures over a mesh of its own. `model_materials.fxh:74` and `functions_lighting_base.fxh:178`, `:283` stand as told. Its number stands once in `assets.xml`.
  Not read again: the dates of the archives, the search through the map files, the count of glowing maps and the shares of white in our pictures.
- To show it as it was meant, the program would have to take the two pictures from `data8.rda` for this one prop. That is a correction of the game's files and waits for the user's word (his rule of 2026-12-21: faults stay as shipped).

## The Coal Harbour and the Coal Storage of Anno 1800 are shipped white (2026-12-28)

The user saw flat white, blue-grey and cream walls on the Coal Harbour (asset 100781) and a white rectangle under the heaps of the Coal
Storage. PROVEN from the shipped files and shader sources, read 2026-12-28; the program draws what stands there.

- `harbor_12.cfg`, model 0 (`harbor_12_lod0.rdm`): all 13 materials have `DIFFUSE_ENABLED` 0, so no texture, only `cDiffuseColor`:
  `03_wall_white` 0.827 0.808 0.780, `07_concrete` 0.706 0.757 0.812, `06_coal` 0.643 0.618 0.524. The tanks (`harbor_15_01`, `_02`) have it 1.
- `harbor_13.cfg`: its `DECAL` (`ShaderID` 1) has `DIFFUSE_ENABLED` 0 and the colour 1 1 1. It also names `harbor_15_ground_diff`, which is
  shipped (2,796,372 bytes) and is not used because of the switch.
- `harbor_12_diff_0.dds`, `harbor_13_diff_0.dds` and both `_ground_diff_0.dds`: 128 x 128, all 1,024 blocks the same, white.
- What the shader calculates without the switch: `Albedo = Diffuse * cDiffuseColor` with `Diffuse` = 0.5 0.5 0.5
  (`model_common.fxh:361`, "No texture -> untinted and solid", and `:385`), in linear light. `decal_pbr.fx` comes there through
  `psPbrDefault` (`functions_pbr.fxh:160`). Ours: `rust/render/src/looks.rs`, `material()`; the 0.5 is read from that source.
- The files of ours that decide it (`material.rs`, `surface_rules.rs`, `layers.rs`, `shaders.rs`, `looks.rs`) are the same in v0.0.15 and v0.0.16.
- INFERRED: unfinished stand-ins of the studio. No file says so.
- Not checked: a picture of v0.0.15 beside one of v0.0.16; how the two look in the running game; that the exe hands `DIFFUSE_ENABLED` of
  these two to the shader; how many other objects have such materials.

## The hard edge of a beam of light: the shipped shader's (Anno 117, 2026-12-28)

- Question from a picture: one of the four beams of `lighthouse_egypt_01.cfg` (Type 2, Range 1.15, Phi 0.351 radians) ends in a many-sided hard edge at night.
- The edge is the end cap of the beam's mesh, a cone with 10 sides that the engine builds (`rust/files/src/volume_rules.rs` `cone`; 0x142587918 has
  its number of corners). Anno 117's `light.fx` (`SpotVolumeIntensity`, line 284) takes no real volume there: it takes the light where the line
  of sight cuts an endless flat fan through the beam's axis, times `(1 - d^2 / Range^2)^Falloff`, d the shortest distance of that line to the
  lamp. A line that runs partly along the beam passes near the lamp also at the beam's end, so the fan is still bright where the mesh ends.
- Worked out with that formula, before colour and Volume, brightest on the cap by the angle between the beam and the way to the camera: 90 degrees (from the
  side) 0.002, 120: 0.22, 140: 0.52, 150: 0.62 (near the lamp 0.9). So beams seen from the side end softly, one that goes away from the camera at
  an angle is cut. Our picture shows just that: three soft, one cut.
- Left as shipped. INFERRED: that the running game shows it too (nobody looked). Not read again in the exe: the numbers that the engine hands over for a
  beam (sorter 0x142584ec0), so a beam a little longer or wider in the game would move the edge.

## Job 238 — Anno 117: how the water's reflection ray meets the island's heights (2026-12-30; subagent 238; shipped shader sources first + installed exe below 0x1478ed000; static only)


**Read again by `checks`, 2026-12-31: confirmed.** The march over the heights stands so in the shipped `functions_terrain.fxh:908-1020`: it begins 0.1 along the ray, at most 20 looks, after look i (from 0) it goes
0.2 * 1.5^(i + 1) on, it hits when it is below the ground, then `place = p + (p before - p) * dh / (dh - dh before)` with dh = ground - ray; below the sea, or down without a hit: the colour of the ocean; up
without a hit: nothing; a hit at the first look is half as bright. `ssr.fx:882-895` asks it only where the search in the picture is not sure (below 1) and the pixel is no solid thing. The pyramid of depths is
built at 0x1426531d0 and bound at 0x14252552f.
**Mind, for the sea:** `water_ocean.fx` never takes this result. Without ray tracing it samples the picture mirrored at the sea (`cReflectionColorMap`, :631-643), with ray tracing the ray-traced one (:619-628). So the
march over the heights is seen in rivers, ponds, basins and other clear things, not in the sea. Not read again: the hierarchical search itself, the format of the pyramid.

**Front summary (answer first).**
- **Two height stores, in this order:** (1) **SSR path — `cHiZBuffer`**: packed-mip **max-reversed-Z depth pyramid of the whole scene depth buffer** (`cDepthBuffer = q[[renderer+0x560]+0x48]`; islands/buildings/everything in depth), single packed-mip `Texture2D<float>` `"HiZ Max Texture"` (`renderer+0x948`), format declared `r32f`, atlas `(floor(3w/4)) × (floor(h/2))`, built by **"Hierarchical Z Generation"** pass id `0x16` MT_POSTEFFECT body `0x1426531d0` (thunk `0x1422ae580`, registered `0x1422ad0cb`) using shipped `depth_occlusion.fx` (`CopyDepth` + `GenerateSubresources`; `cbDepthCulling { uint2 cBackbufferDims; uint cSubresource; }`); created by `0x142643a20` (also `"HiZ Min Texture"` `renderer+0x940`, readback `"HiZ Min Texture Readback {}"`, levelCount `floor(log2(min))+1` at `renderer+0x978`). `ssr.fx` marches it with **`FFX_SSSR_HierarchicalRaymarch`** (screen-UV hierarchical DDA, reversed depth, mip ±1, **max 128** steps, min occupancy 4, most_detailed_mip 1, hiZMaxLevel `max(max(log2 w,log2 h)-4,1)`, LIFT 0.05 UV, uv_offset 0.005·2^mip/screen, behind 1.02, NEAREST_HIT 2 texels, thickness `cSSRDepthThicknessScale=5.0` with `0.8·thickness` smoothstep, border 0.05·aspect, squared confidence, roughness fade `LinearStep(0.325,0.225,roughness)`).
  (2) **Terrain fallback — `cTerrainHeightTex`**: used only when `confidence < 1` and pixel is not G-buffer (`!isGbuf`: water/transparent-mask). Two-channel packed height `h = r·256 − 128 + (g·4 − 2)` metres, 2 samples/unit (0.5 m texel), texCoord `(xz + 0.25)·cTerrainSize.zw`, coarse displacement `cTerrainCoarseDisplTex` `lerp(-2,+2)` m (×`1−SampleVegetateMask` under `GCF_ALBION_SESSION`). **`RaymarchTerrain`** (`functions_terrain.fxh:908-1020`): start offset **0.1 m**, steps `0.2·1.5^(i+1)` m for i=0..19 (**max 20**; 0.3, 0.45, 0.675, …), hit when `p.y < h`, linear refine `a = dh/(dh−dhPrev)`, `hit = lerp(p,pPrev,a)`, hit below sea → ocean; first-loop hit ×0.5; miss downward → hard-coded ocean colour (`GammaToLinear(0.05,0.05,0.08)` etc), miss upward → false (sky env cube fallback).
- **Combine:** ocean `water_ocean.fx` has **no `ENABLE_SSR` branch** — `SampleReflection` (`:616-659`) has `ENABLE_RAYTRACED_REFLECTIONS` → `cReflectMap` ReBLUR unpack else planar `cReflectionColorMap`/`cReflectionDepthMap`; **old `ANNO117-RAYTRACE.md` §1.10 water bullet claiming ENABLE_SSR there is WRONG**. Inland/model water (`water_inland_water.fx:1143-1166`, `model_water.fx:372-397`) and `SampleSpecular` (`functions_lighting_base.fxh:647-693`) under `ENABLE_SSR` sample `cReflectMap` and `lerp(envMap, reflSample.rgb, reflSample.a)` where `.a` = SSR confidence × `(1−cReflectionsFadeout)`. Ocean: `reflected = SampleReflection·reflShadow`, `Fresnel = ComputeFresnel(..., ((IOR_AIR−IOR_WATER)/(IOR_AIR+IOR_WATER))², 3.5)`, `water = (1−F)(diffuse+inscatter) + F·specular + F·reflected`, foam, then coast fade `lerp(refractionColor, water, saturate((y−sceneY)·(2+min(30, depth²·20+(1−beach)·20)) + step(1,sceneY)))`; blend ONE/ONE alpha ZERO/ZERO BlendOp MAX.
- **Exe below boundary:** Hi-Z pass body `0x1426531d0` gates main view `b[engine+0x3c0]`, `b[renderer+0xbe0]`, effect ready, `b[arg1+0x200]`; loads `data/shaders/fx/depth_occlusion.fx` (`0x1425b55ab`, string `0x14559e120`), binds `cDepthSrc +0x210`, `cMaxDepthDst +0x218` ← `renderer+0x948`, `cMinDepthDst +0x220` ← `renderer+0x940`; CopyDepth dispatch w/2×h/2, then loop levels `i=1..levelCount-2` writing `cbDepthCulling` at `0x14265347a` and technique 1 GenerateSubresources. SSR pass `0x142525300` (pass 0x16 MT_LIGHT, thunk `0x1422ae590`) binds `cHiZBuffer ← q[renderer+0x948]` (`0x14252552f`), `cDepthBuffer ← q[q[renderer+0x560]+0x48]`; `SSRReflectionHistory` → `cReflectMap` bound by `0x142582f10` (MT_LIGHT slot +0x50) when main view & `b[ssr+0x1c9]`; `cReflectionsFadeout = 0` under pure SSR; `cSSRDownscale = [settings+0x200]`. Terrain height texture created by `0x1423db610` `"SessionTerrain m_pHeightTexture"` dims `terrain w×2, h×2` (`0x1423db6de`), cleared/bound as `cTerrainHeightTex` (`0x1423dba06`); who writes its texels is UNKNOWN/protected (comment `CSessionTerrain::EncodeHeightTexBlock` has no exe string).
- **Viewer today:** `rust/render/src/mirror.rs:11` has no `RaymarchTerrain` fallback; `mirror_117.frag`/`mirror_117_pyramid.frag` implement FFX_SSSR hierarchy on own GL mip chain (`u_pyramid`, `u_downscale`), not the engine packed `(3w/4 × h/2)` atlas; no `depth_occlusion.fx` translation; viewer binds its own `u_water_mirror`/`u_wall_mirror`, not shared `cReflectMap`.
- **Counts:** 8-row address table (11 headline addresses); 5 numbered formulas + 12 shipped constants; old-note marks 3 CONFIRMED groups + 1 WRONG (RAYTRACE water_ocean ENABLE_SSR, lines 948-951, mark 952) + 1 clarification; UNKNOWN 8; protected 0 read.


### Job 238 — Anno 117: reflection ray meets island heights (subagent 238)

Scope: installed `Anno117.exe` (build 390), read-only with `anno_research.exe 117`, code at `>= 0x1478ed000` **not read**
(protected targets recorded UNKNOWN). Shipped sources extracted into `job238\shaders*`:
`ssr.fx`, `amd_ffx_sssr.fxh`, `functions_terrain.fxh`, `functions_lighting_base.fxh`, `water_ocean.fx`,
`model_water.fx`, `water_inland_water.fx`, `depth_occlusion.fx`, `generate_mips.fx`, `constants.fxh`,
`shared_constants.fxh`, `model_water.fxm`. All line numbers below are from those shipped files.

Date: 2026-12-30. Labels: **PROVEN** = read in shipped source or installed code below the boundary; **INFERRED** /
**UNKNOWN** as marked.

---

## 0. Short answer

There are **two** height stores the water reflection can test against, in this order:

1. **Screen-space scene depth hierarchy — `cHiZBuffer`** (`ssr.fx:40, 505`, `FFX_SSSR_LoadDepth`).
   It is not a terrain-only height map: it is the **max-reversed-Z depth pyramid of the whole scene depth buffer**
   (`cDepthBuffer` = `q[[renderer+0x560]+0x48]`), i.e. islands, buildings and everything drawn into depth. It is a single
   packed-mip `Texture2D<float>` (format **r32f**, `depth_occlusion.fx:7-8`) named **"HiZ Max Texture"**
   (renderer `+0x948`), built by the **"Hierarchical Z Generation"** pass (`0x1426531d0`, pass id `0x16`, MT_POSTEFFECT)
   using shipped **`data/shaders/fx/depth_occlusion.fx`** (`CopyDepth` + `GenerateSubresources`).
   The reflection ray is marched through it by **`FFX_SSSR_HierarchicalRaymarch`** (hierarchical DDA in screen-UV space:
   screen `[0,1]²`, reversed depth, cell-boundary intersections, mip ±1 per step, at most **128** steps).
2. **World-space terrain height map — `cTerrainHeightTex`** (coarse session height map, two-channel BC5-like packed
   height; `functions_terrain.fxh:309-400`), only if the pixel is **not** a G-buffer pixel (`!isGbuf`: water /
   transparent-mask pixels) and screen-space confidence is `< 1` (or no valid hit).
   `RaymarchTerrain` (`functions_terrain.fxh:908-1020`) marches the reflected world ray in world metres through the
   packed terrain height (`p.y < h`), geometric steps `0.2 · 1.5^(i+1)` m, **20** steps max, one linear refinement,
   and shades the hit with the coarse terrain albedo/tint/grit/normal/sun/ambient.

Fallback if neither hits: if `RaymarchTerrain` also fails and the reflected ray points upward (`rayDirWS.y >= 0`) it
returns 0; then `ssr.fx` keeps `confidence = 0`, `reflRadiance = 0`, and the water shader falls back to the ambient
specular cube map `GetAmbientLightSpecularOcean(reflView, mipLevel)` (`water_ocean.fx:646-658`; cube mip by roughness,
mip forced ≥ 2 and normal flattened beyond 400→800 m). If the ray points downward and misses terrain, the terrain
march returns a hard-coded rough **ocean colour** (not sky), `RaymarchTerrain:960-971`.

**Important correction (old notes):** shipped ocean `water_ocean.fx` does **not** sample the SSR map (`cReflectMap`)
directly under `ENABLE_SSR`. Its `SampleReflection` (`water_ocean.fx:616-659`) has only:
`#if defined(ENABLE_RAYTRACED_REFLECTIONS)` → `cReflectMap` texel fetch + `REBLUR_BackEnd_UnpackRadianceAndNormHitDist`
(`:620-628`), `#else` → planar reflection maps `cReflectionColorMap` / `cReflectionDepthMap` (`:631-643`).
In the extracted shipped sources sampled, `ENABLE_SSR` occurs in `functions_lighting_base.fxh:632` (combined gate also at :660), `model_water.fx:380` and `water_inland_water.fx:1151` — not in `water_ocean.fx`. (See §5, WRONG mark at `ANNO117-RAYTRACE.md:948-951`, mark line 952 — not :934.)

The hierarchy is fed from the current frame's scene depth written earlier in the frame; the Hi-Z binding is registered
before the SSR binding in pass `0x16`; `SSR computation` (`0x142525300`) binds `cHiZBuffer ← q[renderer+0x948]` and
writes `SSRReflectionHistory` → `cReflectMap`, which is what opaque/water surfaces sample later
(`0x142582f10`). `cReflectionsFadeout` is 0 under pure SSR (`0x142564bd0`, field `cbPerFrame+0x164`).

---

## 1. Shipped shader sources — exact algorithm

### 1.1 Which texture holds the heights (SSR path)

`ssr.fx`:
- `:40 Texture2D<float> cHiZBuffer;`
- `:54 Texture2D_PotentialMS<float> cDepthBuffer;`
- `:45-46 cTransparentMask`, `cTransparentDepth` (float4; `.r` = depth of the transparent reflector mask).
- `FFX_SSSR_LoadDepth(int2 texel, int level)` (`ssr.fx:490-506`):
  ```
  level += cSSRDownscale
  if level == 0: return cDepthBuffer[texel].r           (MSAA: sample 0)
  return cHiZBuffer[ texel + hiZMipOffsets[level] ].r
  ```
  The packed mip atlas offsets are built per workgroup in `csTraceSSR` (`ssr.fx:747-772`):
  ```
  src = size(cDepthBuffer) >> 1
  hiZMipOffsets[0] = 0; hiZMipOffsets[1] = 0
  offset.x += src.x
  for i = 2..15:
      hiZMipOffsets[i] = offset
      src = max(src >> 1, (1,1))
      offset.y += src.y
  ```
  So mip 1 is at (0,0), mip 2 at (w/2, 0), mip 3 at (w/2, h/4), mip 4 at (w/2, h/4+h/8), …
  `most_detailed_mip = 1` (`ssr.fx:802`); `hiZMaxLevel = max(max(log2(w),log2(h))-4, 1)` (`:791`), where `w,h` are
  the render-buffer size **before** the `cSSRDownscale` shift of `ssrSize` (`:788-795`). `isGbuf` comes from
  `SampleSSRData` (`:328-415`): if `cTransparentDepth[texel] > cDepthBuffer[texel]` the surface is the transparent
  reflector (normal = `normalize(-1+2*mask.rgb)`, roughness = `mask.a`, depth = transparent depth, returns false);
  else it is a G-buffer pixel (normal from `cNormalsBuffer`, gloss from `cMetallicGlossBuffer.r` or `cNormalsBuffer.a`
  in forward, roughness = `1 - gloss`, returns true).

`cSSRDownscale` is the cbuffer field (`ssr.fx:82`) = object `+0x1b0` = `[settings+0x200]`, written to `cbSSR` at
`0x142525979/7c`; it shifts SSR resolution AND the Hi-Z mip index (level = current_mip + downscale), which matches the
packed layout above because the Hi-Z atlas was built at full-resolution mips 1..N. **PROVEN** (shader text).

### 1.2 Exact screen-space ray-march step formula

Origin/direction (`ssr.fx:795-830`, from shipped source):
```
uv  = (coords + 0.5) / ssrSize                       // ssrSize = max(1, renderSize >> cSSRDownscale)
sample surface from SampleSSRData -> depth z, roughness, normalWS, isGbuf
screen_origin = float3(uv, depth)
view_ray      = FFX_DNSR_Reflections_ScreenSpaceToViewSpace(screen_origin)   // VSFromTS
view_dir      = normalize(view_ray)
view_normal   = mul(float4(normalize(normalWS),0), cCameraBuffer[CAMERA_JITTERED].MtxView).xyz
reflected_dir = SampleReflectionVector(view_dir, view_normal, roughness, coords)
                // blue-noise (cBlueNoiseTexRG, uv = coords + (++seed)*frameCounter*uint2(8821,13487), %64)
                // GGX VNDF hemisphere, roughness squared, u clamped [0.05,0.95],
                // reflected_direction = reflect(-view_dir_tbn, sampled_normal_tbn)
screen_dir = ProjectDirection(view_ray, reflected_dir, screen_origin, cCameraBuffer[CAMERA_JITTERED].MtxProj)
             // project(origin+dir) - project(origin), clip -> uv (y flipped), z kept
screen_origin += 0.05 * screen_dir                  // LIFT 0.05 (screen-UV units)
```
`ProjectPosition` (`ssr.fx:114-121`): `p = (origin,1)*MtxProj` (row-vector convention via `MUL`), `p.xyz /= p.w`,
`p.xy = 0.5*p.xy + 0.5`, `p.y = 1 - p.y`. `ProjectDirection` returns `project(origin+dir) - project(origin)`.
`ScreenSpaceToWorldSpace` (`:620-626`) uses `MtxProjInv * inverse(MtxView)` of `CAMERA_JITTERED`.

**Number of steps and constants** (`ssr.fx:815-817`):
- `minTraversalOccupancy = 4u`
- `maxTraversalInterSections = 128`
- `isMirror = FFX_DNSR_Reflections_NeedsFullResTracing(roughness)` = `roughness <= 0.01` (from
  `amd_ffx_denoiser_reflections_common.fxh`; also cited in RENDER-CORE §12.6)
- `most_detailed_mip = 1u`.
These are compile-time constants in `csTraceSSR`, **not** cbuffer values. **PROVEN** from shipped source.

**March** (`amd_ffx_sssr.fxh:27-165`, `FFX_SSSR_HierarchicalRaymarch`):
```
inv_direction = all(direction != 0) ? 1.0/direction : FFX_SSSR_FLOAT_MAX
current_mip = most_detailed_mip
current_mip_resolution = screen_size * pow(0.5, current_mip)
uv_offset = 0.005 * exp2(most_detailed_mip) / screen_size     // signed by direction sign
floor_offset = (direction.x < 0 ? 0 : 1, direction.y < 0 ? 0 : 1)

InitialAdvanceRay:
  mip_pos = current_mip_resolution * origin.xy
  xy_plane = (floor(mip_pos) + floor_offset) / current_mip_resolution + uv_offset
  t.xy = (xy_plane - origin.xy) * inv_direction.xy
  current_t = min(t.x, t.y)
  position = origin + current_t * direction

loop while i < 128 && current_mip >= 1 && !low_occupancy:
  mip_pos = current_mip_resolution * position.xy
  surface_z = FFX_SSSR_LoadDepth(mip_pos, current_mip)
  AdvanceRay:
    xy_plane = (floor(mip_pos) + floor_offset) / current_mip_resolution + uv_offset
    boundary_planes = float3(xy_plane, surface_z)
    t = boundary_planes * inv_direction - origin * inv_direction
    // inverted depth range: z plane only counts when direction.z < 0
    t.z = direction.z < 0 ? t.z : FFX_SSSR_FLOAT_MAX
    t_min = min(t.x, t.y, t.z)
    above_surface = surface_z < position.z            // inverted depth: larger z = nearer
    allowBehind   = mostDetailed(mip==1) && surface_z > 1.02 * position.z
    if !above_surface && allowBehind: t_min = min(t.x, t.y)
    current_t = (above_surface || allowBehind) ? t_min : current_t
    position  = origin + current_t * direction
    if allowBehind && !above_surface: return 0
    if t_min == t.z && !allowBehind: return -1         // hit depth plane: go to finer mip
    if above_surface && t_min != t.z: return +1        // crossed xy cell: go coarser
    return allowBehind ? 0 : -1
  if skipped_tile != 0:
      if skipped == -1 || current_mip <= highest_mip:
          current_mip += skipped
          current_mip_resolution *= skipped == 1 ? 0.5 : 2
      // refute fix: condition is skipped_tile == -1 || current_mip <= highest_mip; at current_mip == highest_mip a +1 IS applied (reaches highest_mip+1); -1 clamps
  ++i
  low_occupancy = !is_mirror && WaveActiveCountBits(true) <= 4
  if position.x != saturate(position.x) || position.y != saturate(position.y):
      broken = true; break
valid_hit = (i <= 128) && !broken
```
Units: `origin`, `position`, `direction` are **screen UV space** (`[0,1]`, depth component is the reversed-Z depth
buffer value `[0,1]`, where 1 = near and 0 = far; `direction` is `ProjectDirection` in UV/depth, not normalised);
`current_mip_resolution` is texels; `surface_z` is reversed-Z depth sampled from mip `current_mip` at
`floor(mip_pos)` (mip 1 = packed mip at (0,0), mips ≥2 at offsets above). `1.02` is the "behind surface" tolerance,
`0.005` texel overshoot into the next cell, `0.05` origin lift. **PROVEN**.

The alternative `SSR_Raymarch` (`ssr.fx:630-740`, cell-boundary Hi-Z with `behindZThreshold = 0.01`) is **not called**
— the call is commented out at `ssr.fx:831`; the active call is `FFX_SSSR_HierarchicalRaymarch` at `ssr.fx:830`.

### 1.3 Hit validation, thickness and screen-space confidence

`ssr.fx:833-843`:
```
world_origin = ScreenSpaceToWorldSpace(screen_origin)
world_hit    = ScreenSpaceToWorldSpace(hit)
world_ray    = world_hit - world_origin
f            = abs(normalize(world_ray).y)            // computed but NOT used: thickness line is commented out
thickness    = cSSRDepthThicknessScale                // = object +0x1c0, cbSSR offset 12, 5.0 (ctor address not fully read)
confidence   = valid_hit ? FFX_SSSR_ValidateHit(hit, uv, world_ray, ssrSize, thickness) : 0
world_ray_length = length(world_ray)                  // metres, written to cRayLengthsRW[coords]
```
`FFX_SSSR_ValidateHit` (`amd_ffx_sssr.fxh:167-216`, **PROVEN**):
```
if any(hit.xy < 0) || any(hit.xy > 1): return 0
manhattan = abs(hit.xy - uv) * pow(2, cSSRDownscale)
if all(manhattan < 2 / screen_size): return 0           // NEAREST_HIT 2 texels
texel = int2(screen_size * hit.xy)
surface_z = FFX_SSSR_LoadDepth(texel / 2, 1)
if surface_z == 0.0: return 0                           // inverted depth: background
view_surface = FFX_SSSR_ScreenSpaceToViewSpace(float3(hit.xy, surface_z))   // VSFromTS
view_hit     = FFX_SSSR_ScreenSpaceToViewSpace(hit)
distance     = length(view_surface - view_hit)          // view-space metres
fov    = 0.05 * float2(screen_size.y / screen_size.x, 1) // BORDER 0.05 (x in aspect-corrected units)
border = smoothstep(0, fov, hit.xy) * (1 - smoothstep(1 - fov, 1, hit.xy))
vignette = pow(border.x * border.y, 0.5)
confidence = 1 - smoothstep(0.8 * depth_buffer_thickness, depth_buffer_thickness, distance)
confidence *= confidence                                // squared
return vignette * confidence
```
- **Thickness / bias**: `THICKNESS_START 0.8` (`0.8 * thickness` inside smoothstep) and `thickness =
  cSSRDepthThicknessScale = 5.0`; depth compare is **reversed-Z** (`above_surface = surface_z < position.z`,
  background `surface_z == 0`, "behind" tolerance `surface_z > 1.02*position.z`).
- **Early exit**: out-of-screen (`broken`), mip < 1, 128 iterations, or wave low occupancy (`!is_mirror` and
  `WaveActiveCountBits(true) <= 4`). No in-march hit test on a single depth sample happens apart from the
  `AdvanceRay` return code; hit refinement is only the final ValidateHit test at the reached position (no binary
  search / secant step in the shipped SSR path).
- **Refinement** happens in the **terrain** fallback only (§1.4).

### 1.4 Colour fetch and the terrain height fallback

`ssr.fx:845-897`:
```
reflRadiance = 0
if confidence > 0:
    prevHit = FFX_DNSR_Reflections_WorldSpaceToScreenSpacePrevious(world_hit)  // CAMERA_MAIN Prev matrices
    lastFrameTexelPos = uint2(ssrSize * prevHit.xy) << cSSRDownscale
    reflRadiance = cLastFrameColor[lastFrameTexelPos]        // MSAA texel fetch / bilinear cLinearClampSampler
    if length(reflRadiance) > 5: reflRadiance *= 5 / length(reflRadiance)   // colour clamp BRIGHTEST 5
    if any isnan(reflRadiance): confidence = 0; reflRadiance = 0

if confidence < 1.0 && !isGbuf:
    mtxViewInv = inverse(CAMERA_JITTERED.MtxView)
    reflectedDirPosWS = mul(float4(view_space_ray + view_space_reflected_direction, 1), mtxViewInv).xyz
    rayStartWS = world_origin
    rayDirWS   = normalize(reflectedDirPosWS - rayStartWS)
    if RaymarchTerrain(terrainColor, rayStartWS, rayDirWS, coords):
        reflRadiance = lerp(terrainColor, reflRadiance, confidence)
        confidence   = 1.0

confidence *= LinearStep(cSSRRoughnessThreshold, cSSRRoughnessThreshold - 0.1, roughness)
```

**Terrain height texture** (`functions_terrain.fxh:309-400`, **PROVEN from source**):
- `cTerrainHeightTex` is a **two-channel packed height** (comment: "Both BC5 texture channels"; `.rg` sampled
  linear, sampler `cLinearClampSampler`; `UnpackTerrainHeightSample`):
  ```
  approx = h.r * 256 - 128
  error  = h.g * 4.0 - 2.0
  heightWS = approx + error                 // world units (metres)
  ```
- Sampled at `texCoord = (positionWS.xz + 0.5/2) * cTerrainSize.zw`; `COARSE_HEIGHT_MAP_RESOLUTION = 2` samples
  per world unit (`texelSizeWS = 0.5 m`, half-texel offset 0.25 m; `cTerrainSize.zw` = reciprocal terrain width/depth).
  `g_UseHighPrecisionTerrainHeightSampling` false in normal shaders → plain `SAMPLETEXTURE2D_LOD(..., 0).rg`.
- Coarse displacement (`respectCoarseDisplacement = true` in `RaymarchTerrain`): adds
  `cTerrainCoarseDisplTex[texCoord].r` remapped `lerp(-2, +2)` world units; in the Albion session
  (`GCF_ALBION_SESSION`) multiplied by `(1 - SampleVegetateMask(positionWS))` (drained marsh).

**`RaymarchTerrain`** (`functions_terrain.fxh:908-1020`, **PROVEN**):
```
INITIAL_RAY_OFFSET = 0.1 (m)
STEP_SIZE_FACTOR   = 0.2
STEP_SIZE_BASE     = 1.5
MAX_STEPS          = 20
p = rayStartWS + rayDirWS * 0.1
pPrev = rayStartWS
h = SampleTerrainHeightMap(rayStartWS, true); dh = h - rayStartWS.y; dhPrev = 0
for i = 0 .. 19:
    h = SampleTerrainHeightMap(p, true)
    dhPrev = dh; dh = h - p.y
    if p.y < h: hit = true; hitInFirstLoop = (i == 0); break
    pPrev = p
    p += rayDirWS * 0.2 * 1.5^(i+1)          // step sizes 0.3, 0.45, 0.675, ... m (sum ≈ 665 m)
if !hit:
    if rayDirWS.y < 0: resultColor = oceanColor; return true
    return false                              // fallback leaves confidence < 1 (sky env cube used by water)
a = dh / (dh - dhPrev)
hitWS = lerp(p, pPrev, a)                     // linear refinement between previous and current sample
if hitWS.y < 0: resultColor = oceanColor; return true   // hit below sea level -> water plane
n = SampleTerrainNormal(hitWS, 1.0, true)     // 3 height samples, offset 0.25*offsetFactor
albedo = SampleTerrainCoarseAlbedo(hitWS)     // cTerrainCoarseAlbedo, gamma->linear
nDotL  = saturate(-dot(n, cLgtDirection))
shadow = 1.0                                  // no shadow lambert term in this rough march
BlendTerrainGrit(albedo,...); albedo *= SampleTintMap(hitWS)
resultColor = ((cLightBuffer[0].LgtDiffuse * nDotL * 1.0) + GetAmbientLightDiffuse(n)) * albedo
if hitInFirstLoop: resultColor *= 0.5         // ray started inside terrain (finer mesh than coarse map)
return true
```
`oceanColor` (`:913-919`): `oceanAlbedo = GammaToLinear(0.05,0.05,0.08)` (comment: TODO real ocean colour),
`oceanNDotL = saturate(-cLgtDirection.y)`, `oceanReflection = GetAmbientLightSpecular(rayDirWS*(1,-1,1), 0)`,
`oceanDiffuse = oceanAlbedo * cLightBuffer[0].LgtDiffuse * oceanNDotL`,
`oceanBaseVisibility = (1 - Pow4(1 - abs(rayDirWS.y))) * 0.3 + 0.7`,
`oceanColor = lerp(oceanReflection, oceanDiffuse, oceanBaseVisibility)`.

### 1.5 Result stored, denoised, and combined with water colour

- Result per SSR pixel: `cIntersectionResultRW[coords] = float4(reflRadiance, confidence)` and
  `cRayLengthsRW[coords] = world_ray_length`; copied to quad partners marked in the packed ray coords
  (`ssr.fx:902-927`; `cSSRSamplesPerQuad = 1` keeps 1 ray per 2×2 quad except mirror surfaces which trace all
  pixels). Spatial resolve (roughness > 0.01), temporal resolve (`temporalStability = 0.99`, history reprojection),
  then `SSRTarget0` is copied to `SSRReflectionHistory` (`0x142525e09..26`) = consumer **`cReflectMap`**.
- **Opaque/water `SampleReflectionMap`** (`functions_lighting_base.fxh:630-641`):
  ```
  #if ENABLE_SSR: size = GetTextureSize(cReflectMap) << cReflectionDownscale
                  return SAMPLETEXTURE2D_LOD(cReflectMap, cLinearClampSampler, float2(pixelPos+0.5)/size, 0)
  #elif ENABLE_RAYTRACED_REFLECTIONS: return TEXELFETCH2D(cReflectMap, pixelPos, 0)
  #else: return 0
  ```
  `SampleSpecular` (`:647-693`): `envMap = GetAmbientLightSpecular(reflDir, maxLod*roughness)` (times
  `specOcclusion` unless RT reflections); if `GCF_BACKBUFFER_PASS` and not `BRDF_FLAG_DISABLE_REFLECTIONS`:
  `depth = ViewZToDepthInf(ProjDesc.x, viewZ)` (viewZ from `CAMERA_JITTERED.MtxView`), `transparentDepth =
  cReflectTransparentDepth[PixelPos >> cReflectionDownscale].r`; if `depth >= transparentDepth`:
  `reflSample = SampleReflectionMap(PixelPos); reflSample.a *= (1 - cReflectionsFadeout)`, else `reflSample.a = 0`;
  returns `lerp(envMap, reflSample.rgb, reflSample.a)`.
- **Inland water / model water** (`water_inland_water.fx:1143-1166`, `model_water.fx:372-397`, **PROVEN**):
  under `ENABLE_SSR || ENABLE_RAYTRACED_REFLECTIONS` and `GCF_BACKBUFFER_PASS`:
  `reflSample = SampleReflectionMap(pixelPos); reflSample.a *= (1 - cReflectionsFadeout); return
  lerp(envMap, reflSample.rgb, reflSample.a);` (no transparent-depth test; the water pixel itself is the reflector).
  `reflSample.a` is the **confidence** (0..1) after denoising, not a fixed blend factor.
- **Ocean** (`water_ocean.fx:616-659, 663-717`, **PROVEN**):
  ```
  refl = 0
  #if ENABLE_RAYTRACED_REFLECTIONS
      refl = TEXELFETCH2D(cReflectMap, uint2(input.Position.xy), 0)
      refl = REBLUR_BackEnd_UnpackRadianceAndNormHitDist(refl); refl.a = 1.0 - refl.a
      refl.a *= 1.0 - cReflectionsFadeout
  #else  // planar reflection path (no ENABLE_SSR branch here)
      positionReflectTS = MUL(float4(ws.x, -max(0, ws.y), ws.z, 1), MtxViewProjTex).xyw;
      positionReflectTS.xy /= positionReflectTS.z
      reflectionCoord = positionReflectTS.xy + surface.NormalWS.xz * scene.ReflectionOffsetFactor
      reflectionDepth = SAMPLEDEPTH(cReflectionDepthMap, cPointClampSampler, reflectionCoord)
      reflectionCoordOffset = float2(0, saturate(dot(CamDirection.xz, NormalWS.xz)) * 0.5 * reflectionDepth)
      reflectionCoord -= reflectionCoordOffset
      refl = SAMPLETEXTURE2D_LOD(cReflectionColorMap, cLinearClampSampler, reflectionCoord, surface.Roughness)
      planarReflection = AbsPow(dot((0,1,0), NormalWS), 128.0)
      refl.a *= planarReflection
  #endif
  maxLod = cPrefilteredSpecCubeSizeLog2; mipLevel = maxLod * surface.Roughness
  distToPixelWS = length(ws - CamPosition)
  mipLevel = lerp(mipLevel, max(mipLevel, 2), LinearStep(400, 800, distToPixelWS))
  normal = lerp(NormalWS, (0,1,0), (1 - Roughness) * LinearStep(400, 800, distToPixelWS))
  reflView = reflect(normalize(ws - CamPosition), normal)
  envMap = GetAmbientLightSpecularOcean(reflView, mipLevel) * cAmbientLightFactorOcean  // from cPrefilteredSpecularCube
  return lerp(envMap, refl.rgb, refl.a)
  ```
  `ReflectionOffsetFactor` (`water_ocean.fx:321-336`): `(1 - saturate(distToPixelWS/256)) * 0.2 +
  Pow8(saturate(-dot(reflectedViewWS, pixelToCamWS))) * 0.5`, wave normal offset in `:634`, refraction offset
  `NormalWS.xz * ReflectionOffsetFactor * 0.4 * saturate(positionWS.y - scenePositionWS.y)` (`:526`).
  Ocean combination (`psOcean`, `:691-717`):
  ```
  reflected = SampleReflection(input, surface, scene) * reflShadow      // reflShadow = lerp(1, shadow, cWaterShadowReflectionIntensity)
  fresnel0Sqrt = (IOR_AIR - IOR_WATER) / (IOR_AIR + IOR_WATER)
  fresnel0 = fresnel0Sqrt * fresnel0Sqrt
  fresnelPower = 3.5
  fresnelFactor = ComputeFresnel(CAMERA_JITTERED, positionWS, NormalWS, fresnel0, 3.5)
  waterColor  = (1 - fresnelFactor) * (diffuse + churn.Inscatter) + fresnelFactor * specular
  waterColor += fresnelFactor * reflected
  waterColor  = BlendFoamColor(...)
  transparency = saturate((positionWS.y - scene.ScenePositionWS.y) *
                          (2 + min(30, waterInfo.Depth^2 * 20 + (1 - waterInfo.Beach) * 20)))
  transparency = saturate(transparency + step(1, scene.ScenePositionWS.y))
  waterColor   = lerp(scene.RefractionColor.rgb, waterColor, transparency)   // coast/edge fade to refraction
  ```
  So the reflection is added **weighted by Fresnel × confidence(alpha) × reflShadow**, then foam, then a
  height/depth-driven coast fade toward refracted scene colour; ocean output `Alpha = output.Color.a` (`:818-819`).
  Blend state of the ocean pass (`:1115-1120`): `SrcBlend ONE`, `DstBlend ONE`, alpha ZERO/ZERO, `BlendOp MAX`
  (additive transparent pass); SSR/ocean mask output (`:942-944`): `NormalRoughness = float4(0.5+0.5*n, 0.5+0.5*
  saturate(roughness))`, comment says roughness remapped `[0.5,1)->[0,1)` later; in `ssr.fx` `SampleSSRData` uses
  `transparent.a` directly (no remap; see RENDER-CORE §12.9 gap 2, confirmed in shipped text).
- **SSR off / no hit / roughness fade**:
  - Roughness fade in `csTraceSSR` (`ssr.fx:900`):
    `confidence *= LinearStep(cSSRRoughnessThreshold, cSSRRoughnessThreshold - 0.1, roughness)` with
    `cSSRRoughnessThreshold = 0.325` → confidence 1 at roughness ≤ 0.225, 0 at ≥ 0.325.
  - `FFX_DNSR_Reflections_HasReflection(r) = r < cSSRRoughnessThreshold` (classification; no rays above 0.325;
    mirror roughness ≤ 0.01 traces every pixel, others 1 ray / 2×2 quad).
  - Temporal history `cReflectionHistory` sampled/mixed in temporal resolve; NaN radiance resets confidence to 0.
  - If SSR is off (`ENABLE_SSR` undefined / `cReflectMap` null), `SampleReflectionMap` returns 0 and
    `SampleSpecular` returns `envMap` (ambient specular cube) — i.e. sky/probe only, no scene mirror.
    In `water_inland_water`/`model_water` `lerp(envMap, refl.rgb, refl.a)` with `a = 0` gives `envMap`;
    `cReflectionsFadeout` (cbPerFrame+0x164, 0 under pure SSR) further scales reflection alpha.

---

## 2. From the exe below `0x1478ed000`

### 2.1 Who fills the Hi-Z depth texture, and when

- **Scene depth source**: `q[[renderer+0x560] + 0x48]` — same handle SSR binds to `cDepthBuffer`
  (`0x14252538f-3b6` loads `q[renderer+0x560]+0x48` into v4; `0x14252539a` reads `q[renderer+0x948]` for Hi-Z).
  Renderer singleton `[0x1472e72f0]`.
- **Hi-Z pass**: **"Hierarchical Z Generation"**, pass id `0x16` (22), MT slot `MT_POSTEFFECT` (38), thunk
  `0x1422ae580` (`jmp 0x1426531d0`; registered at `0x1422ad0cb`; the same pass id also carries **"SSR computation"**
  MT_LIGHT slot 9, thunk `0x1422ae590` → `0x142525300`, registered at `0x1422ad0f3`; bytes at both sites are the
  call to `0x1422b5170`, pass id `0x16` in `dl`/argument). **PROVEN** (bytes + `short 0x1426531d0`, `0x142525300`).
- **Body `0x1426531d0`** (1392 B, 3 parts; **PROVEN**, bytes in `job238\hiz_code.txt`):
  - Gates: `q[0x1472e72f0]` renderer; `b[engine+0x3c0]` must be main view (`0x1426531f9: 80 B8 C0 03 00 00 00 cmp
    byte [rax+3C0h],0; je 0x142653735`); `b[[renderer]+0xbe0] != 0` (`0x14265320b: 80 BF A0 02 00 00 00 cmp byte
    [rdi+2A0h],0`, rdi=renderer+0x940 → renderer+0xbe0, set to 1 in init `0x1425b510e: c6 87 e0 0b 00 00 01` (ModRM 87 = `[rdi+0xbe0]`; refute byte fix) );
    effect non-null, both textures non-null, effect ready `b[effect+0x155]`, and `b[arg1+0x200] != 0`.
  - Effect: `rbx = q[renderer+0xda8]` (`0x142653253: 48 8B 9A A8 0D 00 00`). This is the effect loaded at
    `0x1425b55ab` in renderer init `0x1425b50d0`: **`"data/shaders/fx/depth_occlusion.fx"`** (`0x14559e120`).
    `0x1425b50d0` also calls `0x142643a20(renderer+0x940, resolution)` (`0x1425b519e`), creates the two Hi-Z
    textures and readback buffers, and `0x142644ca0(renderer+0x940)`.
  - Textures: `r12 = q[renderer+0x940]` (`0x14265325a: 4C 8B 27`), `r13 = q[renderer+0x948]`
    (`0x14265325d: 4C 8B 6F 08`); depth `r15 = q[q[renderer+0x560]+0x48]` (`0x14265327d/84`).
  - Binding (effect-ready listener `0x142650bd0` resolves names into the pass object):
    `cDepthSrc` → `+0x210` (`0x142650c12..c60`), `cMaxDepthDst` → `+0x218` (`0x142650c6c..cbf`),
    `cMinDepthDst` → `+0x220` (`0x142650ccb..d20`), plus `cbDepthCulling` name check (`0x142650d4d..`).
    In `0x1426531d0`: `+0x210` ← depth (`0x14265331f`), `+0x220` ← **r12 = renderer+0x940 = HiZ Min Texture**
    (`0x142653354`), `+0x218` ← **r13 = renderer+0x948 = HiZ Max Texture** (`0x142653389`).
  - Technique 0 = `CopyDepth` (`csCopyDepthBuffer`, 8×8): dispatched `ceil(w/2/8) × ceil(h/2/8)` groups
    (`0x1422b54b0`→width, `0x1422b5550`→height; `0x1426533fa` call ctx vt+0xE0 with `(((w+7)>>3)+1)>>1`,
    `(((h+7)>>3)+1)>>1`). Writes `cMaxDepthDst`/`cMinDepthDst` at the first packed block (w/2 × h/2):
    `AddSubresource0` = max/min over up to 3×3 source texels per 2×2 block, with a 4-neighbour hole fill
    (`SampleDepthFixHoles`), MSAA max over samples (`depth_occlusion.fx:18-109, 180-184`).
  - Level loop: `levelCount = i[renderer+0x978]` (`0x14265340a: 8B 47 38`, rdi=renderer+0x940; set in
    `0x142643a20` to `floor(log2(min(w,h)))+1` via popcount/log2 table `0x1455729b0` + 1,
    `0x142643b3a..b61`). Loop `i = 1 .. levelCount-2` (`0x14265340d dec eax`, `0x142653667 inc r12d`, `cmp/jb`):
    binds r12/r13 at context vt+0x1D0 (`0x142653460`, `0x142653474`), writes cbuffer **`cbDepthCulling`**:
    12 B {`uint2 cBackbufferDims` = (w,h) at arg1+0x228 (0x142653443/47a), `uint cSubresource` = level i at
    arg1+0x230 (`0x14265347a: 44 89 A7 30 02 00 00`)} through binding arg1+0x208 (vt+0x48/vt+0x30/vt+0x38/vt+0x50,
    `0x1426534d8..543`), then technique 1 = `GenerateSubresources` (`csGenerateSubresource`, `AddNextSubresource`,
    `depth_occlusion.fx:113-176, 189-192`) dispatched with each iteration's halved group dims (`0x1426535d9..5f4`).
    `AddNextSubresource` for `cSubresource = i` generates packed mip `i+1`: it reads source at subresource-block
    offsets (mip 1 block at (0,0), mip 2 at (w/2,0), mip 3 at (w/2,h/4)…) and writes min/max of the 2×2 (or 3×3
    at odd sizes) block at `dstBegin`. So packed mips 1..levelCount-1 are produced; full-res mip 0 is never stored.
  - After the loop: `0x14265367d..6ff` prepares a post-effect submission (`vt+0x158` on context with
    arg1+0x288/0x290 readback sizes from `0x142643a20`), **not** part of the march.
  - Per-frame update `0x1425b62f0` (slot in table `0x145597038`) calls `0x142644e20(renderer+0x940)` at
    `0x1425b63d2` (Hi-Z readback/update path) and `0x142644ca0` is also called at end of init; the GPU build
    itself is the registered pass above.
- **Creation `0x142643a20(renderer+0x940, resolution)`** (**PROVEN**):
  - `s_5b8/s_5d8 = (arg2 >> 2) + (arg2 >> 1)` = **3/4 of width**, `s_5b6/s_5d6 = height >> 1` = **1/2 of height**
    (packed mip atlas dimensions; `0x142643c12..c24`, `0x142643c88..c9c`) — matches `hiZMipOffsets` layout exactly.
  - `"HiZ Min Texture"` (`0x1455a4be8`, 15 chars, `0x142643c88`) created via `[0x1472e7300]` vt+0x34 → stored
    `q[arg1]` = **renderer+0x940** (`0x142643cc7..d33`).
  - `"HiZ Max Texture"` (`0x1455a4c08`, 15 chars, `0x142643e41`) created via `0x14af8edb0(texture manager, &desc,
    &name, 0, 0)` (`0x142643e72`) → stored `q[arg1+8]` = **renderer+0x948**.
  - Descriptor raw fields (min: `s_5b0 = 0xcfff`, `s_5ae = 2`, `s_5ab = 11`; max: `s_5d0 = 0x2cfff`,
    `s_5cc = 0x1000b14`, `s_5c6 = -106`): exact DXGI format enum not decoded from the descriptor; the shader
    declares both UAVs **`RWTEX_FORMAT("r32f")`** (`depth_occlusion.fx:7-8`) and `cHiZBuffer` is
    `Texture2D<float>` (`ssr.fx:40`). Typed usage: both min/max are UAV-written (`csCopyDepthBuffer` /
    `csGenerateSubresource`), SRV-read as `cHiZBuffer` (max) in `ssr.fx` and as `cMaxDepthDst/cMinDepthDst` in
    the readback path (`"HiZ Min Texture Readback {}"`, `0x142643ff6`, buffer size `t15 = w_rb*h_rb*2`,
    `0x142643f47` where `w_rb/h_rb` = readback tile dims at renderer+0x978? actually arg1+0x290/+0x294).
    No mip chain on the D3D resource: the "mips" are packed into one 2D atlas of size `(3w/4) × (h/2)`
    (mips 1..log2(min)+); no DXGI mip levels described (`s_5ae=2`, `s_5ab=11` unknown semantics → **UNKNOWN**).
- **SSR pass binds it** (`0x142525300`, `short` output): `0x142525425` checks `q[renderer+0x948] != 0`;
  `0x14252539a` loads it; `0x14252552f` binds `q[ssrObj+0xd0]` ← `q[renderer+0x948]` (`cHiZBuffer`, name resolved in
  `0x1425232e0` at `0x14252350f`/`0x142523b26` from literal `0x14558ce40 "cHiZBuffer"`). `ssr.fx` uses it in
  `FFX_SSSR_LoadDepth(level>=1)` and `FFX_SSSR_ValidateHit` (`surface_z = LoadDepth(texel/2, 1)`).

### 2.2 The other height store — terrain height texture

- Creation **`0x1423db610`** (**PROVEN**, CSessionTerrain height texture):
  - name `"SessionTerrain m_pHeightTexture"` (`0x145582420`, 31 chars) `0x1423db6de`;
  - descriptor: `s_178 = w[arg1+0x164] * 2`, `s_176 = w[arg1+0x166] * 2` = **terrain width/depth × 2**
    (matches `COARSE_HEIGHT_MAP_RESOLUTION = 2` samples/unit, `functions_terrain.fxh:23`); `s_16c =
    u8(arg2) != 0 ? 25 : 42`; `s_16b = 2`; created via `[0x1472e7300].vt34`.
  - Cleared/uploaded: `0x1423db9c7` calls `0x142431b00` (`ClearTextureT_TempTex`); `0x1423dba06` binds literal
    `0x1455824b0 "cTerrainHeightTex"` via `0x142564a30` global table; `0x1423db767` etc. The actual height encode
    is `CSessionTerrain::EncodeHeightTexBlock()` per shipped comment (`functions_terrain.fxh:312-313`) — no such
    name string exists in the exe below the boundary (`text "EncodeHeightTexBlock"` = 0); who writes the texels
    per frame is **UNKNOWN/protected**, format from shader = two-channel BC5-like RG (comment says BC5, approx
    `r*256-128` + error `g*4-2`), dims = terrain grid × 2.
- Bound as `cTerrainHeightTex` in shaders (`0x1425c44b0`/`0x1425f9630` bind it as `cSessionTerrainHeightTex`/
  `cTerrainHeightTex` style global names; `0x1423db610` line `0x1423dba06` checks `cTerrainHeightTex` name).
  `cTerrainCoarseDisplTex` is sampled alongside (`functions_terrain.fxh:384`), content/creation not traced.

### 2.3 Pass order in the frame

- `cDepthBuffer` is written by the depth/scene passes before pass `0x16`; both "Hierarchical Z Generation"
  (`0x1422ad0cb`, MT_POSTEFFECT) and "SSR computation" (`0x1422ad0f3`, MT_LIGHT) are registered on **pass id
  `0x16` (22)**, Hi-Z registration first. SSR reads `renderer+0x948` in the same frame after the Hi-Z binding; its
  target `SSRReflectionHistory` is copied to `cReflectMap` by `MT_LIGHT` slot `+0x50` `0x142582f10` when
  `b[engine+0x3c0]` main view and `b[ssr+0x1c9] != 0` (`0x14258302f..0x14258309a`; RENDER-CORE §12.8 confirmed
  in short/source), and `cReflectionDownscale` (cbPerFrame+0x11c) = `u[ssr+0x1b0]` = `[settings+0x200]`
  (`0x1425653e9..fd`), `cReflectionsFadeout` = 0 when no RT reflection object (`0x1425664dd/e2`).
- `cReflectTransparentDepth` = `[manager+0x150]+0x48` (TransparentMaskDummy depth, `0x142582f10`), bound in SSR
  pass from `[manager+0x150]+0x48` (`0x1425253d4`, `0x142525574`).
- Terrain height texture is a session asset (uploaded when terrain / session pages change, not per-frame pass);
  the exact upload timing writer is **UNKNOWN** below boundary.

---

## 3. Address / byte table — what the code does · viewer today · finds again

| address (bytes) | what code there does in the engine | viewer today (read-only) | finds again |
|---|---|---|---|
| `0x1426531d0` (`4C 8B DC 49 89 4B 08 57 41 56 48 81 EC C8 00 00 00`) | "Hierarchical Z Generation" pass body (pass 0x16, MT_POSTEFFECT): after main-view gate (`b[engine+0x3c0]`) and enabled gate (`b[renderer+0xbe0]`), binds depth `q[q[renderer+0x560]+0x48]` and `renderer+0x940`/`+0x948` to `depth_occlusion.fx`, dispatches CopyDepth at w/2×h/2 and GenerateSubresources for each packed mip 2..N (packed atlas 3w/4 × h/2). | viewer has no Hi-Z pass for this exact packed-atlas build; `rust/render/src/mirror.rs` builds its own GL pyramid (`shaders/mirror_117_pyramid.frag`), `mirror_117.frag:25-27` reads `u_pyramid` at GL mip `level`; `mirror.rs:11` says terrain fallback `RaymarchTerrain` is absent. | `0x1422ad0cb` registration call to `0x1422b5170` (pass 0x16), thunk `0x1422ae580` → `jmp 0x1426531d0`; strings `"data/shaders/fx/depth_occlusion.fx"` (`0x14559e120`), `"cMaxDepthDst"`, `"cMinDepthDst"`, `"cDepthSrc"`, `"cbDepthCulling"`; gate bytes `80 B8 C0 03 00 00 00`, `80 BF A0 02 00 00 00`, `80 BB 55 01 00 00 00`. |
| `0x142643a20` (creates both) / `0x1425b519e` (`e8 7d e8 08 00` call 0x142643a20 from 0x1425b50d0; refute byte fix) | Creates `"HiZ Min Texture"` (`0x1455a4be8`) → `renderer+0x940`, `"HiZ Max Texture"` (`0x1455a4c08`) → `renderer+0x948`, packed-atlas dims `(w>>2)+(w>>1)` × `(h>>1)`, level count `floor(log2(min))+1` at `renderer+0x978`; readback buffer `"HiZ Min Texture Readback {}"`. | viewer allocates its own mip chain at screen size (`mirror_117_pyramid.frag`), not the engine packed layout; no readback. | call in renderer init `0x1425b50d0` at `0x1425b519e`; name literals and `0x140391720`/`0x14af8edb0` calls; dims formula bytes `8B 47 38` (level count read at `0x14265340a`). |
| `0x1425b55ab` (loads depth_occlusion.fx) | Renderer init `0x1425b50d0` loads `"data/shaders/fx/depth_occlusion.fx"` through effect loader; listener `0x142650bd0` (called at `0x1425bae4b`) resolves `cDepthSrc`→+0x210, `cMaxDepthDst`→+0x218, `cMinDepthDst`→+0x220 and `cbDepthCulling` on the pass object. | viewer hardcodes equivalent depth compare/raymarch in GLSL `mirror_117.frag:29-80` with its own uniforms; no `depth_occlusion.fx` translation. | literal `0x14559e120`; `0x142650c12/c6c/ccb` name lookups; `0x14265331f/354/389` binding calls `FF 50 10`. |
| `0x14265347a` (`44 89 A7 30 02 00 00` mov [rdi+230h],r12d) and `0x142653443..47a` | Writes `cbDepthCulling` 12 B = {(w,h) at +0x228, subresource level i at +0x230}; `cbDepthCulling { uint2 cBackbufferDims; uint cSubresource; }` (`depth_occlusion.fx:10-14`); uploaded through binding `arg1+0x208` vt+0x48/0x30/0x38/0x50 (`0x1426534d8..543`). | viewer's pyramid dispatch passes no subresource/backbuffer cbuffer (renders mips with `glGenerateMipmap`/pyramid shader uniform), no equivalent cbuffer. | `depth_occlusion.fx:10-14` field names; `0x14265340a` level loop; dispatch calls `0x1424e9790`(technique 0), `0x1424e9870`(technique 1), ctx `+0xE0` at `0x1426533fa`/`0x1426535f4`. |
| `0x142525300` (`... 0x142525425` gate `q[renderer+0x948]`, `0x14252552f` bind `+0xd0`) | "SSR computation" pass (pass 0x16, MT_LIGHT): binds `cHiZBuffer` ← `q[renderer+0x948]` (Hi-Z Max Texture), `cDepthBuffer` ← `q[[renderer+0x560]+0x48]`, `cTransparentMask/Depth`, G-buffer normals/gloss/velocity, `cLastFrameColor`; uploads `cbSSR` (24 B, `+0x142..+0x15f`), runs classify/prepare/trace/spatial/temporal/copy/pack, copies `SSRTarget0` → `SSRReflectionHistory` (`0x142525e09..26`). | viewer runs `mirror.rs` passes in GLSL (`mirror_117.frag` etc.); reads back own targets, does not bind the engine's packed Hi-Z name/layout. | thunk `0x1422ae590` jumps `jne 0x142525300` (`0F 85 5C 6D 27 00`); strings `0x14558ce40 "cHiZBuffer"` resolved in `0x1425232e0` (`0x14252350f`, `0x142523b26`); `cbSSR` fields `ssr.fx:60-83` and writes `0x142525912..982`. |
| `0x142582f10` (MT_LIGHT slot +0x50) | Binds per-frame global `cReflectMap (+0x160)` ← `q[ssr+0x178]` (`SSRReflectionHistory`) and `cReflectTransparentDepth (+0x168)` ← `[manager+0x150]+0x48` when main view & `b[ssr+0x1c9]`; RT reflections object overrides later. | viewer binds its own mirror result directly to water (`u_water_mirror`) / walls (`u_wall_mirror`), not a shared `cReflectMap`. | address and +0x160/+0x168 offsets in RENDER-CORE §12.8 (re-read in short `0x142582f10` earlier by us? we cite RENDER-CORE §12.8 as prior confirmed 2026-12-29/30; this job confirms `ssr+0x178` target copy at `0x142525e09..26`); string `cReflectMap` `0x14558...` in `0x1425232e0`/global tables. |
| `0x1423db610` (creates `"SessionTerrain m_pHeightTexture"`, dims `w[arg1+0x164]*2`, `w[arg1+0x166]*2`, calls `0x140391720` at `0x1423db6de`, `0x142431b00 ClearTextureT_TempTex` at `0x1423db9c7`, binds `"cTerrainHeightTex"` at `0x1423dba06`) | Creates the session terrain coarse height texture (2 samples per world unit), clears/binds it as `cTerrainHeightTex`; shaders read it in `SampleTerrainHeightMap` / `RaymarchTerrain` with `UnpackTerrainHeightSample` (`r*256-128 + g*4-2`), plus `cTerrainCoarseDisplTex`. | viewer uses its own generated terrain height texture / GL terrain; no `RaymarchTerrain` reflection fallback (`mirror.rs:11`); only the SSR Hi-Z march exists. | strings `0x145582420 "SessionTerrain m_pHeightTexture"`, `0x1455824b0 "cTerrainHeightTex"`, `0x142431b00` name `"ClearTextureT_TempTex"`; shader constants `COARSE_HEIGHT_MAP_RESOLUTION 2`, `UnpackTerrainHeightSample`, `STEP_SIZE_BASE 1.5`, `MAX_STEPS 20` in `functions_terrain.fxh`. |
| `0x1423e21a0` / `0x1425c44b0` / `0x1425f9630` (strings `cSessionTerrainHeightTex`, `cTerrainHeightTex`) | Effect binding callbacks resolving the terrain height texture for shaders (name lookups in effect maps/global table); `0x1425c44b0` also binds prop visibility textures (unrelated). | not used; viewer binds own terrain textures. | literals `0x145582cb8`, `0x1455824b0`; `0x142564a30` global table lookup pattern. |

### Viewer lines (read-only, exact as of 2026-12-30)
- `rust/render/src/mirror.rs:11` — `"(RaymarchTerrain), which nothing here has; polished walls mirror in the same"` → **terrain fallback missing**.
- `rust/render/src/mirror.rs:27-29` — includes `mirror_117_depth.glsl`, `mirror_117_nearest.frag`, `mirror_117_pyramid.frag`.
- `rust/render/shaders/mirror_117.frag:6` `uniform sampler2D u_pyramid;`, `:25-27` `level += u_downscale - 1;
  return texelFetch(u_pyramid, clamp(ivec2(texel), ivec2(0), textureSize(u_pyramid, level) - 1), level).r;` — viewer
  pyramid is a GL mip chain with `u_downscale` level shift, not the engine's packed single 2D atlas `(3w/4 × h/2)` and
  its `hiZMipOffsets` table; functionally the same level index, different layout/creation.
- `rust/render/shaders/mirror_117.frag:29` comment "FFX_SSSR_HierarchicalRaymarch with FFX_SSSR_AdvanceRay,
  inverted depth" — march translated.
- `rust/render/shaders/mirror_117.frag:115` `ivec2 full = min(texel << u_downscale, textureSize(u_depth, 0) - 1);` —
  viewer depth fetch uses its GL depth texture at `texel << u_downscale`; engine `FFX_SSSR_LoadDepth` uses
  `cDepthBuffer` at `texel << cSSRDownscale` for level 0 and `cHiZBuffer[ texel + hiZMipOffsets[level] ]` for level ≥ 1.

---

## 4. Formulas whole (with units / numeric / shipped checks)

1. **Hi-Z packed atlas layout** (shipped `ssr.fx:747-772`, confirmed against creation `0x142643c12..c9c`):
   ```
   w_rb = render_w, h_rb = render_h            (pixels, pre-downscale, from 0x1422b54b0/0x1422b5550 in the pass)
   atlas_w = (w_rb >> 2) + (w_rb >> 1)         = floor(3 w_rb / 4)   [px]
   atlas_h = h_rb >> 1                           = floor(h_rb / 2)   [px]
   mip1 block: (0,0), size ceil(w/2) × ceil(h/2)  (depth_occlusion.fx AddSubresource0: dst=max(1,src>>1), reads 2×2 or 3×3 if odd)
   mip2 block: (w/2, 0), size ceil(w/4) × ceil(h/4)
   mip k≥2 block: x = w/2, y = sum_{j=2}^{k-1} ceil(h/2^j), size ceil(w/2^k) × ceil(h/2^k)
   total packed mips: levelCount - 1 = floor(log2(min(w,h)))   (levels 1..floor(log2(min)))
   value stored: min/max over source block in reversed-Z depth  (depth_occlusion.fx:92-108, 157-174)
   ```
2. **SSR ray march step** — see §1.2; key numbers: `LIFT 0.05` UV, `uv_offset 0.005 * 2^most_detailed_mip /
   screen_size` UV, `most_detailed_mip 1`, `highest_mip max(max(log2 w, log2 h)-4, 1)`, `max 128` iterations,
   `min occupancy 4`, `behind 1.02 × position.z`, `NEAREST_HIT 2 texels`, `THICKNESS_START 0.8`,
   `cSSRDepthThicknessScale 5.0` (0.8/5.0 thickness is in **view-space metres**: ValidateHit converts both
   `view_space_surface` and `view_space_hit` via `VSFromTS`; `distance = length(view_surface - view_hit)` in view space).
3. **Hit confidence** (`amd_ffx_sssr.fxh:206-215`):
   `vignette = sqrt(smoothstep(0,0.05*aspect,hit.x)*(1-smoothstep(1-0.05*aspect,1,hit.x)) *
   smoothstep(0,0.05,hit.y)*(1-smoothstep(1-0.05,1,hit.y)))`, with aspect = screen_size.y/screen_size.x for x;
   `confidence = vignette * (1 - smoothstep(0.8*thickness, thickness, view_distance))²`; then in `ssr.fx:900`
   `confidence *= LinearStep(0.325, 0.225, roughness)` (1 below 0.225, linearly 0 at 0.325).
4. **Terrain height unpack & march** — see §1.4: `h = r*256 - 128 + (g*4 - 2)` [world metres]; coordinate
   `(xz + 0.25) * (1/terrainWidth, 1/terrainDepth)` (0.5 m texels), coarse displacement `lerp(-2, +2)` m;
   steps `0.2 * 1.5^(i+1)` m for i=0..19 (first 0.3 m, ratio 1.5, 20 steps max); hit when `p.y < h`; refinement
   `a = dh/(dh-dhPrev)`, `hit = lerp(p, pPrev, a)`; first-loop hit shaded ×0.5; miss downward → `oceanColor`;
   miss upward → false (sky env cube fallback).
5. **Water combination** (`water_ocean.fx:691-717`, `model_water`/`water_inland_water`):
   `reflected = SampleReflection(...) * lerp(1, shadow, cWaterShadowReflectionIntensity)`;
   `water = (1 - F) * (diffuse + inscatter) + F * specular + F * reflected`, `F = ComputeFresnel(camera, posWS,
   NormalWS, ((IOR_AIR-IOR_WATER)/(IOR_AIR+IOR_WATER))², 3.5)`; then foam; then
   `lerp(refractionColor, water, saturate((y - sceneY)*(2 + min(30, depth²*20 + (1-beach)*20)) + step(1, sceneY)))`.
   Inland/model water: `result = lerp(envMap, reflSample.rgb, reflSample.a)` where `reflSample.a` = SSR confidence
   × `(1-cReflectionsFadeout)`.

---

## 5. Old-note confirm / WRONG marks (2026-12-30)

- **CONFIRMED** (re-read in shipped `ssr.fx` / `amd_ffx_sssr.fxh` today): `ANNO117-RENDER-CORE.md` §12.6 items —
  `SSR_DEPTH_SIGMA 0.1`, `SSR_ROUGH_SIGMA_MIN/MAX 0.01/0.05`, `FFX_SSSR_INVERTED_DEPTH_RANGE`,
  `most_detailed_mip=1`, `hiZMaxLevel=max(max(log2 w,log2 h)-4,1)`, max 128 steps, min occupancy 4,
  `ComputeWaterBias() = 10*exp(-5*|CamDirection.y|)` (defined `ssr.fx:298-301` but not called in `csTraceSSR`),
  `thickness = cSSRDepthThicknessScale` (5.0, the alternative `lerp(4,0.1,f)` line is commented out at `ssr.fx:838-840`),
  `ValidateHit` border fade `0.05*aspect`, `smoothstep(0.8*thick, thick, distance)²`, terrain fallback only
  `confidence<1 && !isGbuf`, roughness fade `LinearStep(threshold, threshold-0.1, roughness)`,
  `SSR_Raymarch` dead (call commented at `ssr.fx:831`), ray length written to `cRayLengthsRW`.
- **CONFIRMED** §12.5 SSR bindings/cbuffer: `cbSSR` fields `cSSRRoughnessThreshold` (0.325),
  `cSSRTemporalVarianceEnabled`, `cSSRSamplesPerQuad` (1), `cSSRDepthThicknessScale` (5.0),
  `cSSREnableOnGBuffer` (1), `cSSRDownscale`; SSR pass binds `cHiZBuffer ← q[renderer+0x948]`.
- **WRONG (2026-12-30)** `ANNO117-RAYTRACE.md` §1.10 first bullet on water: "`water_ocean.fx:620` … under
  `ENABLE_SSR || ENABLE_RAYTRACED_REFLECTIONS` sample `cReflectMap` directly". In shipped `water_ocean.fx`
  (`shaders.rda`, 49737 bytes) `ENABLE_SSR` occurs **nowhere**; `:620` is
  `#if defined(ENABLE_RAYTRACED_REFLECTIONS)` and `:631-643` is the `#else` planar reflection path using
  `cReflectionColorMap`/`cReflectionDepthMap`; `SampleReflection` at `:616-659` never fetches `cReflectMap` under
  SSR. (SSR reflections reach the ocean only if/where the ocean is drawn via another water model or mask pass;
  shipped `water_ocean.fx` does not read SSR output. `MaskPatch*` techniques in `water_ocean.fx` write the
  `RTT_REFLECTION_MASK`, they do not read SSR.) This is a correction, not a reimplementation.
- **Correction/clarification** RENDER-CORE §12.6 says `cHiZBuffer` mip offsets built for 16 levels — confirmed
  offset table has 16 entries (`hiZMipOffsets[16]`, entries 0..15; entry 0 and 1 = 0), but only entries 1..15 are
  meaningful packed mip blocks; `hiZMaxLevel` = `max(max(log2 w,log2 h)-4,1)` sets the lower bound (refute fix: the mip rule `skipped_tile == -1 || current_mip <= highest_mip` still allows a +1 at `current_mip == highest_mip`, reaching `highest_mip+1`). Also §12.6 says `SampleSSRData`
  checks `transparentDepth > gbufDepth`; shipped code additionally has the compiled-out `SSR_NEIGHBOR_WATER_CHECK`
  (`ssr.fx:345-361`, macro commented at `:345`; engine define entry built at `0x1425230d2` but define vector passed
  null at `0x14252314f` — RENDER-CORE §12.10 UNKNOWN whether compiled, unchanged).
- **CONFIRMED** the terrain `cTerrainHeightTex` two-channel packed height and `RaymarchTerrain` steps (`0.2*1.5^(i+1)`,
  max 20, offset 0.1, linear refine `dh/(dh-dhPrev)`, ocean fallback colour) are in shipped `functions_terrain.fxh`
  exactly as quoted; exe creation `0x1423db610` ("SessionTerrain m_pHeightTexture", dims terrain*2) matches the
  shader's `COARSE_HEIGHT_MAP_RESOLUTION 2`.

---

## 6. UNKNOWN / INFERRED / protected / counts

- **UNKNOWN below boundary**: exact DXGI format enums in the Hi-Z descriptor (`0x142643a20` raw fields
  `0xcfff`/`0x2cfff`/`0x1000b14`, `s_5ae=2`, `s_5ab=11` not decoded; shader says `r32f`); whether
  `SSR_NEIGHBOR_WATER_CHECK` is compiled in the shipped precompiled `ssr.fx`; who writes terrain height texels
  (`CSessionTerrain::EncodeHeightTexBlock` only named in shader comment; no string in exe below boundary); exact
  `cTerrainCoarseDisplTex` creation; meaning of `arg1+0x200` gate in `0x1426531d0`; Hi-Z readback update
  `0x142644e20` body not read in full; exact DXGI format of `SSRTarget0/1/RayLengths/ReflectionHistory` (shader
  declares `rgba16f`/`r16f`/`rgba8`); whether `water_inland_water`/`model_water` are the only SSR consumers on water
  (ocean uses planar/RT as shipped).
- **Protected (`>= 0x1478ed000`, NOT read)**: none needed for this answer; effect compiler/PSO creation and any
  protected callers of `0x1423db610` (`0x14a7fec80` call site is protected, not read).
- **INFERRED**: `renderer+0x940` object is owned by the same renderer/post-effect manager whose ctor names
  `"CPostEffectManager"` (`0x1425b3b90`) and whose init `0x1425b50d0` loads `smaa.fx`/`depth_occlusion.fx`; exact
  ordering of MT_POSTEFFECT vs MT_LIGHT callbacks inside pass 0x16 is inferred from registration order
  (`0x1422ad0cb` before `0x1422ad0f3`) and data flow (SSR consumes `renderer+0x948`), not from the pass-loop
  scheduling code (not traced this job).
- **Counts**: 8-row table (11 headline addresses); 5 numbered formulas + 12 shipped constants; old-note marks:
  3 CONFIRMED groups, 1 WRONG (RAYTRACE.md water_ocean ENABLE_SSR), 1 clarification (mip offsets/hiZMaxLevel,
  neighbor check); UNKNOWNs 8; protected 0 read.


## Job 245 — cUpscaleMipBias (Anno 1800 writer; Anno 117 name, writer, formula) (subagent 245; merged 2026-12-31)


**Read again by checks, 2026-12-31, in today's exes of both games:**
- **confirmed 2026-12-31, Anno 1800:** the strength is 0.5, written once by the maker of the object (`0x141e8411f`); the bias is
  `(1 − 2^(factor − 1)) · 0.5` (`0x141e683bc` to `0x141e683dc`) and the second number `1 / (log2(1 − bias) + 1)` (`0x141e683e4` to
  `0x141e6843b`). In the viewer: textures would be drawn sharper with upscaling on; without upscaling both do nothing.
- **confirmed 2026-12-31, Anno 117:** every branch of `0x142564f0c` to `0x1425651ae` as the answer has it, with the order of the
  checks, the four kinds, the 0.00001 of kind 1 only, and the additions of 1 and 2. Off: bias 0 and 1.
- **For our program:** it draws at full size, so both games' values are "off" and nothing is missing in the picture.
- Not read again: that nobody else writes +0x328, the names of the four kinds, the shader files.

Date: 2026-12-31. Time-box 15 min. Scratch only. All Anno 117 code read is below `0x1478ed000`; the one target above it is named as a call-site only and marked protected/UNKNOWN.

## Answer in short

**(a) Anno 1800 — who writes `renderer+0x328`, from which setting**

- `renderer` in the old formula is `[0x1462bc780]+0x328`, the **CPostEffectManager** object (ctor `0x141e83f50`, name string `"CPostEffectManager"` @ `0x14520b6e0`, stored to global at `0x141e84132`). Old notes called it "renderer"; that is the post-effect manager (`CPostEffectManager`).
- **Writer = its constructor `0x141e83f50` at `0x141e8411f`: `mov dword ptr [rdi+328h], 3F000000h` = `0.5f`.** It is a **constant**, **not any setting**.
- **No other writer found.** `1800 writers 0x328` finds no other store to `+0x328` in the class range (`--in 0x141e83f50 0x141e84200` → 1 hit, the ctor constant); no float/vector store to `+0x328` in `0x141c..0x141f` belongs to this class. All 86 code references to `[0x1462bc780]` were inspected: only two reads of `+0x328`, both in `PackPerFrameConstants` `0x141e678a0` (`0x141e683d4`, `0x141e68405`); none writes it. The manager has no vtable setter for it (vtable `0x145207c00`, 18 slots; checked).
- Therefore in Anno 1800: **`cUpscaleMipBias = (1 - 2^(factor - 1)) * 0.5`** (cbPerFrame `+0x1a8`), `cUpscaleMipBiasGrad = 1 / (log2(1 - (1 - 2^(factor - 1)) * 0.5) + 1)` (cbPerFrame `+0x1ac`); `factor = 0x141ee3200()` from settings `+0x7c` (1.0, 1.3, 1.5, 1.7, 2.0 for modes 1..4; 1.0 for off/5), so bias = 0 (off), −0.1155 (1.3), −0.2071 (1.5), −0.31225 (1.7; refute fix), −0.5 (2.0) mip levels. The **Texture** quality level does **not** enter in Anno 1800.

**(b) Anno 117 — shader constant, writer, formula**

- **Name in shipped shaders:** `cUpscaleMipBias`, declared in `data/shaders/include/constants.fxh:74` inside `shared global_table cbuffer cbPerFrame : register(CB_REG0)` (right after `cUpscaleFactor`, line 73; followed by `cUpscaleMipBiasGrad`, line 75). Layout: `cbPerFrame+0x58` = `cUpscaleFactor`, **`cbPerFrame+0x5c` = `cUpscaleMipBias`**, `cbPerFrame+0x60` = `cUpscaleMipBiasGrad`. Used 33 times in 3 `.fxh` files; 2 files extracted and read: `constants.fxh` (3 mentions) and `constants_bindless_textures.fxh` (11 mentions at lines 397, 402, 407, 412, 419, 430, 439, 455, 460, 465, 470; passed as `SampleBias` bias or added to computed LOD). The third file was not extracted (UNKNOWN which; no impact on the value).
- **Writer:** `cbPerFrame` fill `0x142564bd0` (block base = `arg1+0x80`): stores **`f[arg1+0xdc]` at `0x14256508e`** (= `cbPerFrame+0x5c` = `cUpscaleMipBias`) and **`f[arg1+0xe0]` at `0x142565176`** (= `cbPerFrame+0x60` = `cUpscaleMipBiasGrad`); also `f[arg1+0xd8]` at `0x142564efb` (= `cbPerFrame+0x58` = `cUpscaleFactor`).
- `cUpscaleFactor` helper `0x1425b4df0`: returns `1.0` if settings `[0x1472e71b0]+0x80 == 0` (upscaling off) or upscaler kind not 1..4; else `float(i[renderer+0x4e0]) / float(i[renderer+0x4d8])` (`renderer = [0x1472e72f0]`).
- **Formula for `cUpscaleMipBias` (`0x142564bd0`, PROVEN from `short`):** let
  - `env = [0x14746f0c8]` (render frame context), `S = [0x1472e71b0]` (engine settings), `R = [0x1472e72f0]` (renderer / CPostEffectManager),
  - `L = min(i[S+0x1e8], 2)` = Texture quality level capped at 2 (docs `ANNO117-ENGINE-SETTINGS.md:254-258`, level 0 best, 1, 2),
  - `M = f[R+0x524]` (multiplier, written to `R+0x524` by `0x142572480` at `0x142572948` from `f[R+0xf0]`),
  - `K = i[R+0x4e8]` (upscaler kind 1..4),
  - **refute fix:** first branch at `0x142564f13`: if `b[env+0x3bc] == 2` then `bias = 1.0` (`xmm2 = xmm7 = 1.0` at `0x142564f15`, `jmp 0x142565086`) and `grad = 2` (`0x1425650a1`), **bypassing all other guards and the kind switch**. Else if `b[env+0x3c0] == 0` (main view) or `i[S+0x80] == 0` (upscaling on) or `b[R+0x528] == 0` (flag copied at `0x14257296c` from `i[R+0x130]`): `bias = 0` (`0x142565082`), `grad = 1`. Else guards pass: kind branches below (if K not 1..4: bias = 0, grad = min(1, 1/M)).
  - `K == 1`: dimensions `q[R+0x78]`: `ratio = float(i[d+0x20]) / i[d+0x28]`; `v10 = (log2(ratio) - (1 - 0.5*L) + 1e-5) * M` (order: log2, subtract `1 - 0.5*L`, add `9.99999975e-06`, multiply).
  - `K == 2`: dimensions `q[R+0x80]`: `ratio = float(i[d+0x10]) / i[d+0x18]`; `v10 = log2(ratio) * M` (no Texture-level term).
  - **`K == 3`:** dimensions `q[R+0x88]`: `ratio = float(i[d+0x10]) / i[d+0x18]`; `v10 = (log2(ratio) - (1 - 0.5*L)) * M`. **`K == 4` (refute fix):** `ratio = float(u32(i[R+0x3f4])) / float(i[R+0x3fc])` (`0x142564f70`/`0x142564f80`; grad `0x1425650f2`); same `v10 = (log2(ratio) - (1 - 0.5*L)) * M` body as K=3 (not `q[R+0x88]`).
  - `log2` is computed by the 8-byte helper `0x1451e49ac` (`or edx,-1; jmp 0x1451e481c`, which tail-calls `0x156a47fbd` — **above 0x1478ed000: protected/UNKNOWN, call-site mention only**); its use as `log2(drawn/shown)` matches `ANNO117-ENGINE-SETTINGS.md:258`.
  - **Override (`0x14256518b..0x1425651ae`):** if `b[env+0x3bd] == 1`: `cUpscaleMipBias += 1`, `cUpscaleMipBiasGrad += 1`; if `== 2`: both `+= 2`; else 0.. no change. (`+0x3bd` meaning not named in code — INFERRED debug/benchmark offset, UNKNOWN.)
- **`cUpscaleMipBiasGrad` (`f[arg1+0xe0]`):** if `b[env+0x3bc] == 2` → `2`; else if guarded off → `1`; else per kind ratio `ratio = float(i[...+0x10])/i[...+0x18]` (kind 1 uses `+0x20/+0x28`; kind 4 uses `i[R+0x3f4]/i[R+0x3fc]` at `0x1425650f2`), `v14 = min(1, ratio / M)` (`0x14256515b`, divide by `M`); if guards pass but K not 1..4 → `min(1, 1/M)` (refute fix); then the same `+0x3bd` override adds 1 or 2 to both bias and grad.
- `M` and the flag `R+0x528` come from `R+0xf0` and `R+0x130` via the cloud pass `0x142572480` (renderer vtable slot 14 of table `0x145598b38`). **Who originally writes `R+0xf0` / `R+0x130` was not traced inside the box — UNKNOWN.**

## Evidence table

| # | Game | Address / bytes | What the code does (one sentence) | Viewer use | Finds it again after update |
|---|---|---|---|---|---|
| 1 | 1800 | `0x141e83f50` ctor, store `0x141e84132 q[0x1462bc780]=rdi`, `0x141e8411f C7 87 28 03 00 00 00 00 00 3F` (`mov dword [rdi+328h],3F000000h`; refute fix: disp32 `28 03 00 00`, not `28 01`) | Creates the CPostEffectManager object (`"CPostEffectManager"` @ `0x14520b6e0`), publishes it in global `0x1462bc780`, and initialises `+0x328` to `0.5f` — the only writer of the mip-bias strength. | Not used: `rust/render` does not apply `cUpscaleMipBias` yet (tool: rust code nothing). | ctor call at `0x141c3e7da` in `0x141c3dd70`; string `"CPostEffectManager"`; constant `3F000000h` store to `+0x328`; vtable `0x145207c00`. |
| 2 | 1800 | `0x141e678a0` reads `0x141e683d4` / `0x141e68405` (`mulss xmm1,[rbx+328h]`) | `PackPerFrameConstants` builds `cbPerFrame`: `cUpscaleFactor=0x141ee3200()` at `+0x1a4` (`0x141e683a7`), `cUpscaleMipBias=(1-2^(factor-1))*[0x1462bc780+0x328]` at `+0x1a8` (`0x141e683dc`), `cUpscaleMipBiasGrad=1/(log2(1-(1-2^(factor-1))*[+0x328])+1)` at `+0x1ac` (`0x141e68411..3b`). | Not used (viewer leaves 0 and gradients 1). | call `0x141ee3200` and `0x1443fe4c0` (powf), store `[rdi+1A8h]` / `[rdi+1ACh]`; load `[1462BC780h]` at `0x141e683a0`. |
| 3 | 1800 | `0x141ee3200` (29 instructions; numbers 1, 1.3, 1.5, 1.7, 2; reads `[0x1462bc5e8]`) | Returns the upscale factor from settings `+0x7c`: 1.0/1.3/1.5/1.7/2.0/1.0 for modes 0..5; mode 0 and 5 give 1.0 ⇒ bias 0. | Not used. | switch on `[settings+0x7c]`, constants `0x14550d868` 1.0, `0x14550d8c8` 1.3, `0x14550d908` 1.5, `0x14550d970` 1.7, `0x14550da48` 2.0 (old doc table confirmed by tool number list; exact disasm of `0x141ee3200` not re-dumped today — label PROVEN per old doc + tool summary). |
| 4 | 1800 | `writers 0x328` scan, `refs 0x1462bc780` (86 uses) | No store to `+0x328` of CPostEffectManager other than the ctor constant; all users of the global only read `+0x328` in `0x141e678a0`; all direct `movss/movsd/movups/mov dword` stores to `[reg+0x328]` in `0x141c..0x141f` belong to other objects (e.g. cbCamera `0x141e4f49e`, settings `0x141e949c0`, shadow `0x141e9da70`). | Not used. | `anno_research 1800 writers 0x328`, `refs 0x1462bc780`; search near `C7 87 28 01 00 00 00 00 00 3F`. |
| 5 | 117 | `data/shaders/include/constants.fxh:61-75` (shipped, extracted from `shaders.rda`, 24773 B) | Declares `cbPerFrame` (`register(CB_REG0)`): `cViewportCropFactor` +0x40, `cBackBufferSize` +0x48, `cRenderBufferSize` +0x50, `cUpscaleFactor` +0x58, `cUpscaleMipBias` +0x5c, `cUpscaleMipBiasGrad` +0x60; comment says bias 0.0 when upscaling disabled. | Not used (viewer samples plain textures). | shader text `cUpscaleMipBias` in `constants.fxh`; `shaders.rda` via `117 files maindata constants`. |
| 6 | 117 | `data/shaders/include/constants_bindless_textures.fxh:397,402,407,412,419,430,439,455,460,465,470` (shipped, 22564 B) | `SAMPLE_BINDLESS_TEXTURE2D_*_UPSCALED` passes `cUpscaleMipBias` to `SampleBias` / adds it to computed LOD; with extra `mipBias + cUpscaleMipBias`. | Not used. | same text search; functions `SAMPLE_BINDLESS_TEXTURE2D_BIAS*`. |
| 7 | 117 | `0x142564bd0` (cbPerFrame writer; block base `rcx+0x80`), stores `0x142564efb f[arg1+0xd8]`, `0x14256508e f[arg1+0xdc]`, `0x142565176 f[arg1+0xe0]`, override `0x1425651a9/0x1425651ae` | Fills per-frame constants: `cUpscaleFactor` from `0x1425b4df0`; `cUpscaleMipBias` from upscaler-kind switch (`[R+0x4e8]` 1..4) using `log2(float(i[dims+0x10 or 0x20])/i[dims+0x18 or 0x28])`, Texture level `[S+0x1e8]` capped 2, multiplier `f[R+0x524]`; `cUpscaleMipBiasGrad = min(1, ratio / f[R+0x524])` (or 2 when `env+0x3bc==2`, 1 when off); `+0x3bd==1/2` adds 1/2 mip levels to both. | Not used. | guards `[0x14746f0c8]+0x3bc/0x3c0/0x3bd`, `[0x1472e71b0]+0x80`, `[0x1472e72f0]+0x528`, kind switch `+0x4e8`, store at `+0xdc/+0xe0` relative to `rcx` (block `+0x5c/+0x60`). |
| 8 | 117 | `0x1425b4df0` (89 B) | Returns `cUpscaleFactor`: `1.0` if `[0x1472e71b0]+0x80 == 0` or `i[R+0x4e8]` not 1..4; else `float(i[R+0x4e0]) / float(i[R+0x4d8])`. | Not used. | calls at `0x142564eee` (and `0x142571f53`); tests `[0x1472e71b0]+0x80`, `+0x4e8`, divisions `+0x4e0/+0x4d8`. |
| 9 | 117 | `0x1451e49ac` (`83 CA FF E9 68 FE FF FF` = `or edx,-1; jmp 0x1451e481c`) | 8-byte wrapper that computes the log2 used in the bias formula; it tail-calls `0x156a47fbd` (above `0x1478ed000` = protected/UNKNOWN; call-site mention only). | Not used. | calls at `0x142564fb3`, `0x14256500e`, `0x142565045`; bytes `83 CA FF E9 68 FE FF FF`. |
| 10 | 117 | `0x142572480` (renderer vtable table `0x145598b38` slot 14 / cloud pass), copies `0x142572948 f[arg1+0x524]=f[arg1+0xf0]`, `0x14257296c i[arg1+0x528]=i[arg1+0x130]`, `0x142572964 f[arg1+0x52c]=f[arg1+0x134]` | Copies renderer fields into the upscaler-visible block: multiplier `+0x524` from `+0xf0` and enable flag `+0x528` from `+0x130` (also `+0x52c` from `+0x134`). | Not used. | table `0x145598b38`, stores `+524h/+528h/+52ch`, loads `[0x14746f5e0]/[0x1472e7300]/[0x14746f610]`; writer of `+0xf0/+0x130` NOT traced → UNKNOWN. |
| 11 | 117 | `0x1472e72f0` global, `0x1472e71b0` settings, `0x14746f0c8` env | Globals used by the writer: renderer/CPostEffectManager object `[0x1472e72f0]` (0xff0 B, ctor `0x1425b3b90`), engine settings `[0x1472e71b0]`, render frame context `[0x14746f0c8]`. | Not used. | refs lists; strings in docs `ANNO117-RENDER-CORE.md`, `ANNO117-ENGINE-SETTINGS.md`. |

## Formulas written out (1800)

- Inputs: `mode = i[settings+0x7c]` (0..5, Upscaling menu); `factor = mode==1→1.3, 2→1.5, 3→1.7, 4→2.0, 0/5→1.0` (unitless); `B = 0.5f` (`CPostEffectManager+0x328`, constant from ctor, mip levels).
- `cUpscaleFactor = factor`.
- `cUpscaleMipBias = (1 - 2^(factor - 1)) * B` (mip levels; powf `0x1443fe4c0`; range: 0 at factor 1, −0.5 at factor 2; negative = sharper/finer mip).
- `cUpscaleMipBiasGrad = 1 / (log2(1 - (1 - 2^(factor - 1)) * B) + 1)` (unitless; `0x14499c940`; equals 1 when factor 1 because log2(1)=0).

## Formulas written out (117)

- Inputs: `S=[0x1472e71b0]` settings, `R=[0x1472e72f0]` renderer, `env=[0x14746f0c8]` frame context; `guards = (b[env+0x3c0]!=0 && i[S+0x80]!=0 && b[R+0x528]!=0)`; `L = min(i[S+0x1e8], 2)` (Texture quality level, unitless); `M = f[R+0x524]` (mip levels per log2 unit); `K = i[R+0x4e8]` (upscaler kind); `dims` per kind: K=1 → `q[R+0x78]` (`+0x20` / `+0x28`), K=2 → `q[R+0x80]` (`+0x10` / `+0x18`), K=3 → `q[R+0x88]` (`+0x10` / `+0x18`), K=4 → ratio `float(u32(i[R+0x3f4]))/float(i[R+0x3fc])` (refute fix).
- `ratio = float(i[dims.num]) / float(i[dims.den])`; `log2ratio = 0x1451e49ac(ratio)`.
- **refute fix branch order:** `if b[env+0x3bc]==2 { bias = 1.0; grad = 2.0 } else if !guards { bias = 0; grad = 1 } else { K branches }` (the `+0x3bc==2` branch at `0x142564f13..19` bypasses all guards and the kind switch).
- Else (guards pass): K=1: `bias = (log2ratio - (1 - 0.5*L) + 1e-5) * M`; K=2: `bias = log2ratio * M`; K=3: `bias = (log2ratio - (1 - 0.5*L)) * M`; K=4: same formula with ratio `i[R+0x3f4]/i[R+0x3fc]`; `grad = min(1, ratio / M)`; K not 1..4: `bias = 0`, `grad = min(1, 1/M)`.
- Override: if `b[env+0x3bd]==1`: `bias += 1`, `grad += 1`; if `==2`: `bias += 2`, `grad += 2` (so with `+0x3bc==2` and `+0x3bd==1`: bias 2, grad 3).
- `cUpscaleFactor = (i[S+0x80]!=0 && K in 1..4) ? float(i[R+0x4e0]) / float(i[R+0x4d8]) : 1.0` (from `0x1425b4df0`, which checks only `S+0x80` and K, not the other guards; refute fix).
- Range: bias unbounded small negative/positive by log2(drawn/shown), typically 0..few mip levels; grad ∈ [0,1] normally, 1 when off, 2 only with `env+0x3bc==2`; overrides add 1 or 2.

## Old-note marks (re-read today, 2026-12-31)

- `docs/anno1800/engine/runtime/ANNO1800-17-GRAPHICS-SETTINGS.md:1233` "multiplier `renderer+0x328` — **NOT FOUND** (no writer located)" → **WRONG, 2026-12-31:** writer is `CPostEffectManager` ctor `0x141e83f50` at `0x141e8411f` storing constant `0.5f` (`3F000000h`); no setting writes it. Lines 1232/1236/2202/2214/2492: formula and FSR/CAS facts confirmed; `+0x328 NOT FOUND` resolved.
- `docs/anno1800/engine/rendering/ANNO1800-LIGHTING-MAP.md:117,124,656` calls `0x1462bc780` "renderer" and `+0x328 mip-bias strength` and marks the return UNKNOWN → **confirmed 2026-12-31:** object is `CPostEffectManager` (ctor `0x141e83f50`, string `"CPostEffectManager"`), `+0x328` is constant 0.5f set in ctor; "return UNKNOWN" corrected: constant 0.5f.
- `docs/anno1800/engine/runtime/ANNO1800-ENGINE-SETTINGS-MAP.md:291` "Texture (mip bias)" → **WRONG for Anno 1800, 2026-12-31:** `cUpscaleMipBias` has no Texture-level term in 1800 (only FSR factor × 0.5); Texture level enters only in Anno 117 (`i[settings+0x1e8]`, docs ANNO117-ENGINE-SETTINGS.md:254-258).
- `docs/anno1800/engine/runtime/ANNO1800-ENGINE-SETTINGS-MAP.md:316` formula confirmed 2026-12-31 with constant 0.5f; line 317 "Writer of renderer+0x328 — NOT FOUND" → **WRONG, 2026-12-31:** ctor `0x141e83f50` @ `0x141e8411f` = 0.5f.
- `docs/anno1800/engine/rendering/ANNO1800-TERRAIN-MAP.md:1519` "cUpscaleMipBias value not recovered" and 2504 contradiction → **resolved 2026-12-31:** value = `(1-2^(factor-1))*0.5`; 2504 contradiction settled in favour of the settings formula.
- `docs/shared/fixes/rendering-and-materials.md:82` "DLSS also sets cUpscaleMipBias; its value is not traced" → **confirmed for 117 / corrected for 1800, 2026-12-31:** 1800 sets it for FSR only with factor×0.5; 117 sets it in `0x142564bd0` for upscaler kinds 1..4 (`[R+0x4e8]`), formula above. Line 183 confirmed for 1800 (`constants.fxh` formula; 0.5 constant).
- `docs/anno117/engine/runtime/ANNO117-ENGINE-SETTINGS.md:258` "(log2(drawn / shown) - (1 - 0.5 * level)) * [+524h]" → **confirmed 2026-12-31** by `0x142564bd0`: matches the K=3 branch (`q[R+0x88]`, `0x142564f9f..0x14256508e`) and K=4 has the same formula with ratio `i[R+0x3f4]/i[R+0x3fc]`, with `level = i[settings+0x1e8]` (refute fix wording).
- `docs/anno117/engine/rendering/ANNO117-06-SHADERS.md:1584` `cUpscaleMipBias` mentioned only via BuildGrid; now the declaration and writer are named.

## Shipped checks

- Anno 117: extracted `data/shaders/include/constants.fxh` (24773 B) and `constants_bindless_textures.fxh` (22564 B) from `shaders.rda` with `anno_research 117 files <maindata> constants --out ...`. `cUpscaleMipBias` found in 2 of 3 shipped files (33 total mentions per tool; 3 + 11 mentions read here); declaration at `constants.fxh:74`, comments at :73-75, sampling sites at `constants_bindless_textures.fxh:397..470`.
- Anno 1800: `both about cUpscaleMipBias` → settings files: none; `.fxh` 7 mentions; exe has no literal name. `both about 0x1462bc780` → no literal in exe (loaded by address only). Verified `0x145207c00` vtable slots (18) and callers of ctor `0x141e83f50` (1: `0x141c3dd70` at `0x141c3e7da`).

## Counts

- **PROVEN**: 10 (names/addresses/constant writer + no-other-writer scan + 1800 formula + 117 shader name/layout + 117 writer/formula/override + factor helper + copy of +0x524/+0x528).
- **INFERRED**: 2 (`[0x1472e71b0]+0x80` = Upscaling setting from docs/menu match; `[0x14746f0c8]+0x3bc/+0x3bd` = frame/debug mode condition). (Refute fix: kind 3/4 grouping is not inferred — exe proves K=4 uses `R+0x3f4/0x3fc`.)
- **UNKNOWN / NOT FOUND**: 5 (original writer of 117 `R+0xf0` and `R+0x130`; meaning of `env+0x3bc/+0x3bd`; which upscaler kind 1..4 is DLSS/XeSS/FSR; third 117 shader file mentioning `cUpscaleMipBias` unextracted; the math routine `0x156a47fbd` is above `0x1478ed000`, protected/UNKNOWN). (Refute fix: list has 5 items.)


## Job 246 — Anno 117: sky-cube slot 23 and the portrait-light spring 0x1423188f0 (subagent 246; merged 2026-12-31)


**Read again by checks, 2026-12-31, in today's Anno117.exe and its shipped files:**
- **(a) confirmed 2026-12-31:** the call through slot 23 at `0x1425f1a3e` goes to the cube kept at +0xa0 of the sky's manager
  (`0x1425f1817`), after the faces and before `ConvolveSpecularCube` (`0x1425f1a62`). That it makes the smaller levels stays INFERRED.
- **(b) confirmed 2026-12-31:** no stiffness, no damping, no time: a ray, `h = max(min(SpringMax, SpringOffset − hit), SpringMin)`
  (`0x142318b08` to `0x142318b1b`), the place moved by −h along the ray's direction, and the turn
  `phase − way / SpringOffset`, kept in 0 to 2 pi (`0x142318d2f` to `0x142318dae`).
- **(b) UNKNOWN answered, 2026-12-31:** `portrait_light_unrest_scene.cfg`, lines 190 to 193, says `SpringEnabled 1`, `SpringMin 2.9`,
  `SpringMax -2.9`, `SpringOffset 4.1`. The two limits are the wrong way round, and the greater one is applied last: **with any hit h is
  always 2.9**, however far the ground is. In the viewer: the light of the portrait "unrest"; without ground under it nothing moves.
- Not read again: which axes the ray and the turn use, whether a portrait has ground.

Date: 2026-12-31. Scope: Anno 117 installed exe, plain code only (nothing at/above `0x1478ed000` read; protected bodies named, not read). No repo files changed. No viewer run.

## (a) What slot 23 of the sky-cube target's table holds

**Answer in one paragraph.** At `0x1425f1a3e` the code calls **slot 23 (`+0xB8`) of the primary vtable of the texture/render-target object `TmpHDRITarget`** (`manager+0xa0`), not a member of the sky manager's own `0x145596560` table. The call is `FF 90 B8 00 00 00` (`call qword ptr [rax+0xB8]`, `rax = [r14]`, `rcx = r14`) after `r14` was loaded from `manager+0xa0` (`0x1425f1817 4C 8B B1 A0 00 00 00`; refute fix: `0x1425f1836` is `call 0x1422aa8e0` "CreateReflectionMap", not the load). `TmpHDRITarget` is the 256x256x6, 8-level working cube created through `CTextureManager` (`[0x1472e7300]`, vtable `0x145571020`) slot `+0x110` (`0x142393c90` thunk -> protected `0x14a686520`, body **protected/UNKNOWN**) and stored at `manager+0xa0` (`0x1425ef10e 48 89 9E A0 00 00 00`). The exact slot-23 target function/vtable address was **NOT FOUND** in this pass (the texture object's vtable is assigned in protected code and was not isolated in the public table scan). What is proven is the call itself and its position: after the six faces are drawn into `TmpHDRITarget` (pass 10 `csCreateReflectionMapFromHDR`) and immediately before `0x1425f1a90(manager, TmpHDRITarget, GenCubeMap, 1)` (`ConvolveSpecularCube`, call at `0x1425f1a62 e8 29 00 00 00`), which copies mip 0 face-by-face to `GenCubeMap` and filters levels 1..7. The physical-sky path renders `TmpSkyTarget` (128x128x6, 1 level) and **does not call `+0xB8`** (no `FF 90 B8`/`+0xB8` call in `0x1425f2c30` or `0x1425f11b0`). The engine's only shipped mip-maker shader is `data/shaders/fx/generate_mips.fx` (`0x145588c40`); loaded by `0x14239c500` (table `0x14556fd40` slot 6 = `0x14556fd70`; it calls loader `0x1425deb40` at `0x14239c585`; refute fix wording); the mip-pass class table `0x14556fd40` is created by `0x1423928b0` (80-byte object, `q[obj] = 0x14556fd40`) which is `CTextureManager` vtable slot `+0xE8` (`0x145571108`), and its slot 8 (`+0x40`, `0x14556fd80`) is `0x14239c600` ("GenerateMips", string `0x145580f88`). **No link from the texture slot `+0xB8` to this mipper table was traced.** Therefore:

- **PROVEN:** the call is virtual slot 23 (`+0xB8`) of the `TmpHDRITarget` render-target/texture object; caller, argument (`this` only), position (between face draws and `ConvolveSpecularCube`), cube 8 levels, and absence of the call on the 1-level `TmpSkyTarget` path.
- **INFERRED (stays INFERRED):** that slot 23 generates the smaller mip levels, each the mean of four (`generate_mips.fx`, `0x14239c600`). Strong circumstantial support: only the 8-level cube gets this call, and the later `csFilterReflection` (per old doc, not re-read today) samples `cSkyTexture` at `lod = 4 + cSkyRoughness*6`, impossible without a filled mip chain. **Refute fix:** the earlier "no barrier call is used on `TmpSkyTarget`" sentence is removed (unsupported): slot `+0x1D0` (vt58) calls exist around both paths (`0x1425f1a32`/`0x1425f1a50` bracket `vt23` on `TmpHDRITarget`; `0x1425f12a9/12d6/131e/1380/13a9`, `0x1425f2cce` on physical path); vt58 semantics are UNKNOWN (tool notes elsewhere call it a bind), so a barrier is neither proven nor disproven.
- **UNKNOWN / NOT FOUND:** the vtable address of `TmpHDRITarget` (texture object, size 0x198 per old lead) and the address/body of its slot-23 target. Its allocator `0x14a686520` is protected (`>=0x1478ed000`); not read.

What the code/addresses do (for the rule "address + sentence + find again"):

| Address / bytes | What the code does there | Viewer use | Find again |
|---|---|---|---|
| `0x1425f1a38 49 8B 06` / `0x1425f1a3b 49 8B CE` / `0x1425f1a3e FF 90 B8 00 00 00` | Loads `TmpHDRITarget`'s vtable from `[r14]`, puts `r14` in `rcx`, calls vtable slot 23 (`+0xB8`): a no-argument method on the working 256x256x6 cube after its 6 faces were drawn | `finished_sky_117.rs` comment only; viewer currently computes its own mip chain | Byte pattern `FF 90 B8 00 00 00` inside `0x1425f17e0` after the face loop, just before call `0x1425f1a90` |
| `0x1425f1817` (`4C 8B B1 A0 00 00 00 mov r14,[rcx+0xa0]`; refute fix; `0x1425f1836` is `call 0x1422aa8e0` CreateReflectionMap) | Picks the `TmpHDRITarget` object from the sky manager (`+0xa0`) as the working cube | — | offset `+0xa0` in `0x1425f17e0`; manager field table in `ANNO117-SKY-CUBE.md` §10.2 |
| `0x1425ef021 48 8B CF` + `0x1425ef024 FF 90 10 01 00 00` (`call [rax+0x110]`; refute fix: `0x1425ef021` is `mov rcx,rdi`, table's old `FF 90 10 00 00 00` would be slot `+0x100`), `0x1425ef10e 48 89 9E A0 00 00 00` | Creates the texture object through `[0x1472e7300]` vtable `+0x110` and stores it in `manager+0xa0` (`TmpHDRITarget`) | — | call bytes `FF 90 10 01 00 00` (slot `+0x110`) and store to `+0xA0h` in slot 3 `0x1425eec20` |
| `0x1425f1a62 E8 29 00 00 00` | Calls `0x1425f1a90` = `ConvolveSpecularCube` after slot 23 (copies mip 0 to `GenCubeMap`, filters dst mips 1..7) | viewer's finished-sky builder | call target `0x1425f1a90`; `csFilterReflection` uses in old doc only |
| `0x14239c500` (table `0x14556fd40` slot 6), `0x14239c53b` -> `0x140391720` with `0x145588c40`, `0x14239c585` -> `0x1425deb40` | Loads `data/shaders/fx/generate_mips.fx` as the mip-pass effect | not directly used (viewer has its own mip mean) | string `0x145588c40`, effect loader call `0x14239c585` |
| `0x1423928b0` (manager vtable `0x145571020` slot `+0xE8` at `0x145571108`) | Allocates 80 bytes and sets vtable `0x14556fd40` (the mip-pass object) | not used | bytes/slots at `0x145571108`; `q[r1]=0x14556fd40` in `0x1423928b0` |
| `0x14239c600` (table `0x14556fd40` slot 8 at `0x14556fd80`) | "GenerateMips": dispatches `generate_mips.fx` (technique 0); only reference is that table slot | viewer mirrors its mean-of-four result | string `0x145580f88`; table slot `0x14556fd80` |
| `0x1425f2c30`, `0x1425f11b0` | Physical-path sky compute (`TmpSkyTarget`, 1 level) and state machine; **no** texture `+0xB8` call | — | search for `FF 90 B8` in both: none |

**Old-note marks for (a):**
- `ANNO117-SKY-CUBE.md:1136` ("INFERRED: slot 23 at 0x1425f1a3e makes the smaller levels, each the mean of four (`generate_mips.fx`, `0x14239c600`)"): **still INFERRED (confirmed 2026-12-31 that the call is texture vtable `+0xB8`; mipper/`generate_mips.fx` link NOT proven; old line left open, not confirmed)**.
- `ANNO117-SKY-CUBE.md:1173` ("what the vt23 call on TmpHDRITarget at 0x1425f1a3e is (mip generation or barrier; INFERRED)"): **confirmed 2026-12-31** that it is slot `+0xB8` of the texture object's vtable (not the sky manager's table); what the target does remains **INFERRED/UNKNOWN**.
- `ANNO117-05-CONFIG.md:1089` ("`SpringEnabled` of an ANIMATION_TRANSFORM (+0x48) | not read | 1: portrait_light_unrest_scene"): see (b), now read.

## (b) The portrait-light spring: `0x1423188f0`

**Short answer.** `0x1423188f0` is **not a harmonic spring and has no stiffness, damping or time step**. It is the engine's raycast/height-clamp + phase-twist spring (same algorithm as Anno 1800): per evaluation it casts a ray from the transform position along a quaternion-derived direction to the world/terrain, clamps `SpringOffset - hitDistance` into `[SpringMin, SpringMax]` and moves the position along that direction, then advances a phase by the projection of the position delta onto a quaternion axis divided by `SpringOffset`, and rotates the quaternion in place by `-phase` about the normalized axis. Its only state is the previous position (`arg1+0x28..0x30`) and the phase (`arg1+0x34`), both updated at the end; there is no dt read and no stored velocity. `floats 0x1423188f0` has only `-0, 1, -1, 0.5, π, 2π`.

**Call and configuration.**
- `0x14a471360` (ANIMATION_TRANSFORM runtime evaluator, slot 29 via stub `0x142317f70`) calls `0x1423188f0(arg1, arg2, arg3)` at `0x14a471401`, only if: conditions gate `0x14abba0f0(arg1,arg2)` passes, the object is not skipped (`arg2+0x38 & 0x20`, or object state 5/6), and config byte `+0x48` (`SpringEnabled`) != 0 (`0x14a4713ec`). After the spring it runs alignment (`0x142318f60`), position offset (`0x1423180d0`), rotation (`0x1423184a0`).
- Reader `0x14a477830` stores `SpringEnabled -> +0x48`, `SpringMin -> +0x4c`, `SpringMax -> +0x50`, `SpringOffset -> +0x54` (confirmed via `anno_research both about SpringEnabled/SpringMin`: fields `+0x48`, `+0x4c`, `+0x50`, `+0x54`; float reader `0x14042e8e0`, bool `0x140400350`).
- Shipped 117 census: `SpringEnabled` appears 9,127 times in 1,793 `.cfg`; 9,126 are `0`, exactly one is `1`: `data/base/graphics/portrait/hdri/portrait_light_unrest_scene.cfg` (asset 82380 "Portrait Light Unrest", kind PortraitLightSetup; named in `assets.xml` line 216094). `SpringMin` values shipped: `-0.1` (9,091), `1.9` (18), `-0.100000` (9), `0.1` (5), `1.55` (2), `0.100000` (1), `2.9` (1). The exact `SpringEnabled/Min/Max/Offset` values of `portrait_light_unrest_scene.cfg` were **not extracted** in this pass (UNKNOWN; file not extracted to scratch).

**Whole formula (arg1 = state node `rdi`, arg2 = transform state `rbx`, arg3 = config `r8`; all coordinates float32).**

Inputs:
- `P_prev = (f[arg1+0x28], f[arg1+0x2c], f[arg1+0x30])` — position from the previous evaluation (same space as `P`; world target transform; unit not re-proven, metres expected).
- `phi_prev = f[arg1+0x34]` — phase in radians.
- `P = (f[arg2], f[arg2+4], f[arg2+8])` — current transform position; `q = (f[arg2+0xc], f[arg2+0x10], f[arg2+0x14], f[arg2+0x18])` — quaternion `(x,y,z,w)`.
- `SpringMin = f[arg3+0x4c]`, `SpringMax = f[arg3+0x50]`, `SpringOffset = f[arg3+0x54]` (floats).

Order of steps:
1. If `arg3 == 0` return (`0x1423188f0 test r8,r8; 0x1423188f3 je 0x142318f53`).
2. Normalize the quaternion by `inv = 1 / (qx² + qy² + qz² + qw²)` and form the direction vector `d` from `q` (`0x142318949..0x142318aad`); stored at `[rsp+0x38..0x40]`. The exact local axis mapped to `d` was not re-derived today; the old 1800 note says down vector `R(q)·(0,-1,0)` — **INFERRED**, same code structure.
3. Ground ray: `world = [0x1472e7260]`; if `world+0x20 != 0` and `[world+0x20]+0x60 != 0` (`0x142318ac2/0x142318acf`), call `0x1423d9ae0([world+0x20]+0x60, &P, &d, &hit, 0, &hitDistance)` at `0x142318af6`. If it returns true:
   - `h = max(min(SpringMax, SpringOffset - hitDistance), SpringMin)` — instructions `vsubss` (`0x142318b08`), `vminss` (`0x142318b17`), `vmaxss` (`0x142318b1b`); range is `[SpringMin, SpringMax]` when `SpringMin <= SpringMax`, else `SpringMin` (max applied last). Units: same length unit as ray/hit distance and SpringOffset (metres expected, not re-proven).
   - `P := P - d * h` (`0x142318b36`, `0x142318b47`, `0x142318b50`, one component each).
   Else (no world, no provider, or ray miss) `P` is unchanged (`0x142318b55`).
4. Normalized twist axis: form vector `a` from `q` (`[rsp+0x130..0x138]` and `xmm9`); `v2 = sqrt(ax² + ay² + az²)` (inline `vsqrtss` when non-negative, else `0x1451e58c8` at `0x142318e0c`); if `v2 > 0`: `n = a / v2`, else `n = (0,0,0)` (`0x142318e23..0x142318e4c`). Which local axis `a` is (old note: local Z) is **INFERRED** today; the rotation matrix of `q` is used.
5. Phase: `deltaP = P - P_prev` (after step 3); `dot = dot(b, deltaP)` where **`b` is a separate quaternion-derived phase vector** (refute fix: `t31` at `0x142318d41` uses products `t17,t19,t20,t22`; components: for deltaP.y `qw*t20 - qx*t19 + qy*t22 + qz*t17`, for deltaP.x `qw*t17 + qx*t22 + qy*t19 - qz*t20`, for deltaP.z `qw*t19 + qx*t20 - qy*t17 + qz*t22`); it is NOT the normalized twist axis `a` of step 4 (`t32 = qw*t29 + qx*t24 + qy*t30 - qz*t26`, `t33 = qw*t30 + qx*t26 - qy*t24 + qz*t29`, `home_20 = qw*t26 - qx*t30 + qy*t29 + qz*t24`, products `t24,t26,t29,t30`). Then
   - `phi = phi_prev - dot / SpringOffset` (code computes `dot/(2π·SpringOffset) + dot/(2π·SpringOffset)` = `dot/(π·SpringOffset)`? exact bytes: `xmm0 = 2π * f[arg3+0x54]` at `0x142318d2f`, `xmm1 = dot/xmm0` at `0x142318d45`, `xmm0 = xmm1 + xmm1` at `0x142318d49`, `xmm1 = xmm0 * π` at `0x142318d4d`, `xmm0 = phi_prev - xmm1` at `0x142318d5a`; algebraically `phi_prev - 2·dot/(2π·SpringOffset)·π = phi_prev - dot/SpringOffset`).
   - `phi_new = fmodf(phi, 2π)` via `0x142318d62 e8 c1 75 ec 02` -> `0x1451e0328`; if `phi_new < 0`: `phi_new = (phi_new + 2π == 2π) ? 0 : phi_new + 2π` (`0x142318d95..0x142318da0`); range `[0, 2π)`. Store `f[arg1+0x34] = phi_new` (`0x142318dae`).
   - `SpringOffset` is the divisor: if it is 0 the result is inf/NaN (no guard in the code).
6. Twist: `c = cosf(phi_new * 0.5)` (call `0x14076e070` at `0x142318db3`), `s = sinf(-phi_new * 0.5)` (call `0x14076e2d0` at `0x142318dcc`). Quaternion `q` is rotated in place (`0x142318e6c..0x142318efd`) by angle `-phi_new` about normalized axis `n`: rotation quaternion `r = (n_x·s, n_y·s, n_z·s, c)` combined with `q` by Hamilton product; exact component permutation in the generated code was not fully mapped (see UNKNOWN). Old 1800 note calls this "local Z twist `q * Rz(-phase)`"; **INFERRED axis for 117**.
7. Store `P_prev = P` (`0x142318f40 vmovsd [rdi+28h]`, `0x142318f4c mov [rdi+30h],eax`) and return.

**Portrait light note.** The shipped single use of `SpringEnabled=1` is `portrait_light_unrest_scene.cfg`. Whether a portrait scene has a world/terrain object under the light so the ray at `0x142318af6` hits is **UNKNOWN** (not traced; old note also says UNKNOWN). If no world/hit, the position stays and only the twist runs if `q`/phase change; in a static portrait nothing changes visually.

**Old-note marks for (b):**
- `python-to-rust.md:2151` ("PROVEN 0x1423188f0: feels for the ground with a ray (0x142318af6); without a world (0x142318ac2, 0x142318acf) or a hit (0x142318afd) its place stays ... UNKNOWN: whether the game has ground under a portrait; not built: the turn about its own z axis as it travels (0x142318d45 to 0x142318efd)"): **confirmed 2026-12-31** (ray, world checks, miss branch all re-read); "own z axis" stays INFERRED axis identity.
- `shared/fixes/animation-and-feedback.md:287` (1800 spring formula: raycast `R(q)·(0,-1,0)`, `clamp(SpringOffset - hit, SpringMin, SpringMax)`, phase `fmod(phase - dot(R(q)·(1,0,0), delta_pos)/SpringOffset, 2π)`, local Z twist): **confirmed 2026-12-31 for 117's structure** (clamp and phase formulas match byte-for-byte in algebra); axis names (down / X / Z) for 117 are **INFERRED** from the 1800 note, not re-derived.
- `shared/fixes/animation-and-feedback.md:295` ("117 spring uses same raycast/phase/local-Z twist formula with config names, runtime prev position +0x28/+0x2c/+0x30, phase +0x34"): **confirmed 2026-12-31** (offsets and operations re-read; "local Z" axis identity INFERRED).
- `ANNO117-05-CONFIG.md:1089` ("`SpringEnabled` ... not read"): **WRONG, 2026-12-31: `0x14a471360` reads byte `t3+0x48` at `0x14a4713ec` and calls `0x1423188f0` at `0x14a471401`; reader `0x14a477830` stores it; one shipped 1 in `portrait_light_unrest_scene.cfg`**.
- `ANNO117-ANIMATION-MAP.md:58-59` (evaluator `0x14a471360`, spring call at `0x14a471401`): **confirmed 2026-12-31**.
- Job wording "with stiffness, damping and the time step": **WRONG/NOT PRESENT** — no stiffness, damping, velocity or time-step field exists in `0x1423188f0`; only `SpringMin/SpringMax/SpringOffset`, cached position and phase.

## Evidence table (spring + call)

| Address / bytes | What the code does there | Viewer use | Find again |
|---|---|---|---|
| `0x1423188f0 4D 85 C0` / `0x1423188f3 0F 84 5A 06 00 00` | `test r8,r8; je return` — null config guard for the spring step | `turning.rs` motion math (not cited) | function start; `test r8,r8` |
| `0x14231890c C4 C1 7A 10 40 4C`; `0x14231891e ...40 50`; `0x14231892a ...40 54` | loads `SpringMin` (+0x4c), `SpringMax` (+0x50), `SpringOffset` (+0x54) from config | same | offsets +0x4c/+0x50/+0x54 in `0x1423188f0` |
| `0x142318af6 E8 E5 0F 0C 00` | calls `0x1423d9ae0(provider, &P, &d, &hitNormal, 0, &hitDistance)` — ground/world raycast | viewer has no terrain raycast (old note) | call target `0x1423d9ae0`; world global `0x1472e7260` |
| `0x142318b08` (`vsubss`), `0x142318b17` (`vminss`), `0x142318b1b` (`vmaxss`) | `h = max(min(SpringMax, SpringOffset - hit), SpringMin)` | not built as such | bytes after `0x142318afb test al,al` |
| `0x142318b36/b47/b50` | stores of `P - d*h` into `P.x/P.y/P.z` (`vmovss [rbx]`, `[rbx+4]`, `[rbx+8]`; refute fix: these are stores, `vsubss` at `0x142318b3a` y and `0x142318b4c` z, x computed before store) | — | three `vmovss [rbx+off]` stores |
| `0x142318d2f` (`vmulss [rsi+54h]`), `0x142318d45/49/4d/5a`, `0x142318d62 E8 C1 75 EC 02` | phase update `phi - dot/SpringOffset`, wrapped with `0x1451e0328` (fmodf) and 2π correction | — | call `0x1451e0328`; constants `0x1463242b8` (2π), `0x146324188` (π) |
| `0x142318db3 E8 B8 52 45 FE`; `0x142318dcc E8 FF 54 45 FE` | `cosf(phi/2)`, `sinf(-phi/2)` (calls `0x14076e070`, `0x14076e2d0`) | — | sin/cos call sites; `0x146323af0` = 0.5 |
| `0x142318e6c..0x142318efd` | in-place quaternion update by axis/angle (`q'` combine with `(n·s, c)`) | `rdm_skin._spring_step` (old) | block before `0x142318f02` load of position |
| `0x142318f40 vmovsd [rdi+28h]`; `0x142318f4c 89 47 30` | stores current `P` into state node `arg1+0x28..0x30` (prev position) | — | stores at function end |
| `0x14a4713ec` (`cmp byte [t3+48h],0`), `0x14a471401` call | evaluator calls spring only when `SpringEnabled` (+0x48) is nonzero | — | caller `0x14a471360` |
| `0x14a477830` | reads `SpringEnabled/SpringMin/SpringMax/SpringOffset` tags into `+0x48/+0x4c/+0x50/+0x54` | `cfg.rs`/turning reader | tag reader address |

## Counts (this job's findings)

- **PROVEN:** 12 items (slot-23 call identity/location; cube 8 levels vs 1-level path no call; allocator/store chain; mipper table/slot + generate_mips.fx loader; spring caller/condition; config offsets/readers; raycast+world guards; clamp+position formula; phase formula+range; twist sin/cos+quaternion update; prev-position store; no stiffness/damping/dt; refute fix count 11→12).
- **INFERRED:** 4 (slot 23 = mip generation/mean-of-four; `generate_mips.fx` link; spring axis identities down/X/Z and quaternion component permutation; portrait world/terrain hit).
- **UNKNOWN / NOT FOUND:** 5 (texture object vtable address and slot-23 target body — protected allocator `0x14a686520`; exact `SpringMin/Max/Offset` values of `portrait_light_unrest_scene.cfg`; exact unit of SpringOffset/ray distance; t2 texture object layout beyond old lead; shader `sky.fx` lod formula not re-read today).

## Not checked / protected

- No protected code at/above `0x1478ed000` was read; `0x14a686520` and any target behind the render-target vtable slot are marked protected/UNKNOWN (call-site mention only).
- `portrait_light_unrest_scene.cfg` was not extracted; only `anno_research both about` counts used.
- `sky.fx` `csFilterReflection` lod formula comes from old doc, not re-read today.
- No viewer run; no file outside `%TEMP%\opencode\ds\data\job246\` was written.


## Job 247 — Anno 117: where a lava river lies and how it moves (subagent 247; merged 2026-12-31)

**Read again by `checks`, confirmed 2026-12-31 (rows 1 to 3 of the geometry and row 9 only):** 0x1425136b0, which makes the strip of a river: 0x1425137a2 asks for bit 4 (lava) and then room is made for `5 * (n - 1) + 1` points
(0x1425137ac); 0x142513880 to 0x14251391a sets each piece at `v + (next - v) * piece / 5` for place, width and speeds; the corners are `point ± 0.5 * width * side` (0x142513ea7, 0x142514322). The time of the lava: 0x142565df8 to
0x142565e39 as in formula 3, also that it is turned round when the switch at +0x324 is off. The rest of this answer was not read again. **The lumps that `checks` saw beside the gully are settled:** the river lies where the island has
it (drawing's measurement in `particles-and-effects.md`); what one sees is the one lasting river where it stands out of the volcano's mesh, because the ground of the island is not drawn. No mend in `lava_117` is needed for its place.

## Short front summary

- **Path**: there is no lava mesh, decal or separate spline file. The river is a **River object (asset GUID 1001608)** inside the island's **`gamedata.data`** (inside `*.a7m`): a `BezierPath` / `Path` / `BezierCurve` whose points carry `p` (3D place), `w` (width) and `u0` (three flow speeds). `River.RenderFlags` bit `IWF_LAVA = 4` marks it lava; `River.LavaFlowOffset` and `River.RenderOrder` complete it. The island's ground heights are in **`rd3d.data`** (`Terrain/CoarseHeightMap`, int16, 1/256 m; old lead). The running game builds the strip at runtime with **`0x142511c30`** (wrapper/culler) calling **`0x1425136b0`** (strip builder).
- **Width**: per-point **`w`**, **half** to each side (`point ± 0.5 * w * horizontal side vector`), interpolated linearly along the straight cuts between points; confirmed in the code of `0x1425136b0` today. Shipped `w` samples are 0.79–21.1 across 117 rivers (old reading of five islands, not re-decoded today).
- **Height**: the builder copies the spline point's **`p.y`** unchanged; it does not sample `rd3d` terrain. The shipped vertex shader `vsRiver` adds **`cIWHeightOffset` only if `ENABLE_HEIGHT_OFFSET` is defined**; the compiled variant's defines and the value of `cIWHeightOffset` were NOT read (the material constructor `0x14257e590` (87 B) tail-jumps to `0x14ae2aef0` (protected >=0x1478ed000; body NOT read, UNKNOWN; refute fix — remove any instruction count/scrambled claim)). The lava hull/domain shader then adds a normal displacement: `+0.25 - (2*|ShoreIndex-0.5|)^2` (so +0.25 m at the centre, 0 at both shores), plus material displacement, minus `(1-appearFac)` and `-3*(1-disappearFac)`. So **height above terrain is not a constant in shipped files**; it comes from authored `p.y` + shader displacement (+ optional `cIWHeightOffset`). The old viewer measurement (mirrored river points 0.87 m median above the volcano mesh) is a lead only, not re-measured today.
- **Flow**: lava scrolling uses **world-space XZ flow texture `cInlandWaterClusterFlowTex`**, not the vertex `FlowSpeed` (`u0`) directly inside `psRiverLava`. `DetermineRiverFlow` fetches 2×2 texels on a world grid; `rg*2-1` is direction XZ, `w` is speed factor (texture is generated from the river strips' `u0` speeds; exact GPU generation pass NOT read today).
  Time is **`GetLavaTime()`**: `cTimer.x` (shader seconds) when lava is growing/permanent; when lava is off/fading out it subtracts `t_off = -cLavaTimer` and adds `10*(1-exp(-t_off/10))` — i.e. it slows and freezes rather than reversing. **refute fix:** `cLavaTimer = max(0, (u32[obj+0x2c] - q[0x1472e72a0][+0x248] + [obj+0x38]) / 1000)` [s], negated if `byte[0x1472e72a0][+0x324] == 0`; `obj = [[0x14746f610]+0x3dc8]` (bytes `0x142565e14 sub rax,[rdx+248h]` on rdx=[0x1472e72a0], `0x142565e11 mov eax,[rcx+2c]`, `0x142565e1b add rax,[rcx+38h]` on rcx=obj; not scene_ms - obj[+0x248]).
- **Phase → river**: all rivers of the volcano island share the **same** global timer/switch; no per-river phase. Shipped `assets.xml` today: **Phase 2 Eruption 144837** `LavaConfig { HasLava=1, FadesInLava=1, FadeStartTime=3000 }` (3 s after phase start lava turns on and spreads from the river starts via `LavaAppearFac`). **Phase 3 Winter 145212** `LavaConfig { HasLava=1, FadesOutLava=1, FadeStartTime=600000 }` (600 s = 10 min after phase start lava turns off and fades out). **Prelude 144831**, **Inactive 145352**, **Bloom 145213** have no `LavaConfig`. A river with `LavaFlowOffset < -9998` (old data lead: one lasting river at -9999) is **permanent lava** in the shader regardless of timer/phase.

## Evidence table

| # | Claim | Evidence (today, 2026-12-31 unless noted) | Label |
|---|---|---|---|
| 1 | River data lives in island `gamedata.data` (`*.a7m`), point tags `p`, `w`, `u0`, River fields `RenderFlags`, `LavaFlowOffset`, `RenderOrder`; heights in `rd3d.data` | Lead from `ANNO117-BEZIERPATH.md` §12.3 and `particles-and-effects.md:202-205`; shipped `.a7m` extracted (`roman_dlc01_island_continental_01.a7m`, 17,898,714 bytes from `zz_patchfiles_300.rda`), but its payload is packed/compressed so tags not greppable. `both about 1001608` today confirms asset "River" GUID 1001608 in 117 `assets.xml` line 60. Tag readers: `0x142280f20` one point (`p` +0, `i` +0x0c, `o` +0x18, `d` +0x24, `w` +0x2c, `u0` +0x30) from old doc, not re-run. | path PROVEN data existence; per-tag read INFERRED/old; shipped counts old |
| 2 | Width = half `w` to both sides, straight cuts between points | `0x1425136b0` (5615 bytes, called at `0x1425123a5` in `0x142511c30`): corners computed as `f[v49] * v71 * 0.5 + f[v49-0xc]` etc. (x/y/z), normal/tangent/side cross products, flags `home_20|2`, right shore `|4`. `w` is point+0x10 (record stride 0x1c = 28 bytes: p 3 floats, w 1, speeds 3). **refute fix:** straight cuts/no handles PROVEN for builder input: 28-B record has p 3f +0, w +0xc, speeds 3f +0x10..+0x18, no handle fields; interpolation at `0x14251389b` is linear `v*t3+v`; only upstream 28-B record construction from BezierPath points (`i/o/d`) is UNKNOWN. | builder PROVEN today; straight cuts PROVEN; upstream handle conversion UNKNOWN |
| 3 | Mesh has no terrain sampling and no fixed height offset; y = `p.y` | `0x1425136b0` corner y uses `f[v49-8] * ... * 0.5 + f[v49-8]` — side vector's y is 0 (`v72 = 0`), so y = point y. No read of `rd3d` in builder. | PROVEN today |
| 4 | Shader optional height offset and displacement | Shipped `water_inland_water.fx` extracted today (86,455 bytes): `vsRiver` lines 435-441 `#ifdef ENABLE_HEIGHT_OFFSET input.Position.y += cIWHeightOffset;`; `dsRiverLava` lines 1436-1446: `disp = cLavaDisplacement*(clamp(LavaDisplacement(noiseGrad.w),-1,1)-cLavaDisplacementMidlevel); disp += 0.25 - 1*(pow(2*abs(o.ShoreIndex-0.5),2)); disp *= o.Alpha; disp -= (1-appearFac); disp -= 3*(1-disappearFac); o.PositionWS += disp*o.NormalWS;`. `cIWHeightOffset` declared `constants_inland_water.fxh` line 24 ("Moves the inland water in y direction"). | PROVEN shader; compiled defines UNKNOWN; cIWHeightOffset value NOT FOUND |
| 5 | `LavaRiverDefault` = `vsRiver` / `hsRiverLava` / `dsRiverLava` / `psRiverLava` | `water_inland_water.fx:2161 technique LavaRiverDefault` confirmed in extracted file (old `ANNO117-LAVA-RIVER-SHADING.md:12` confirmed). | PROVEN today |
| 6 | Flow direction/speed source in lava shader | `DetermineRiverFlow` lines 111-179: world uv `(PositionWS.xz - cClusterFlowOriginWS)*cClusterFlowRecSizeWS - halfTexel`; 2x2 `TEXELFETCH2D(cInlandWaterClusterFlowTex,...,0)`; `Texels.Direction = (rg*2-1, 0)*cIWWaveSpeed`; `Texels.Speed = tmpValue.w`; bilinear weights `frac`; `result.Direction = interpolated.rg*2-1`; `result.Speed = interpolated.w` unless `ISF_USES_FLOW_TEX_FROM_FILE` then 1. `u0` per river point is documented `FlowSpeed` TEXCOORD(4): "x = speed at left shore, y = at river center, z = at right shore" (line 235) and passed through `vsRiver` line 450; how the cluster texture is generated from strips (old note: flow picture 0x142513c40) not re-read today. | shader PROVEN today; texture generation UNKNOWN/old |
| 7 | Lava flow formula | `LavaNoiseGrad` lines 1294-1330 in extracted shader (`LavaDisplacement` 1334-1337; refute fix; full formulas below). | PROVEN shader today |
| 8 | Lava appear/disappear/permanent rules | `functions_inland_water.fxh` extracted today (76 lines, 2,344 B; refute fix; formulas below). | PROVEN today |
| 9 | Timer `cLavaTimer` | `Anno117.exe` bytes today at `0x142565e14 48 2B 82 48 02 00 00 sub rax,[rdx+248h]` (scene time minus object+0x248), `0x142565e1b 48 03 41 38 add rax,[rcx+38h]`, `0x142565e24 C5 FA 5E 0D ... vdivss xmm1,xmm0,[0x1463245bc]` (constant 1000), `0x142565e2c C5 BA 5F D1 vmaxss xmm2,xmm8,xmm1` (max with 0), `0x142565e30 44 38 B2 24 03 00 00 cmp byte [rdx+324h],r14b`, `0x142565e39 vxorps` negate when off. **refute fix:** +0x248/+0x324 are on global `[0x1472e72a0]` (rdx), +0x2c/+0x38 on obj (rcx = `[[0x14746f610]+0x3dc8]`); full formula `max(0,(u32[obj+0x2c]-[0x1472e72a0][+0x248]+[obj+0x38])/1000)` negated if `byte[0x1472e72a0][+0x324]==0`. Function `0x142564bd0` (6905 bytes, cbPerFrame writer; used at 0x14256447b). | PROVEN today |
| 10 | Phase LavaConfig shipped values | `both about` today reads 117 `assets.xml`: 144837 Phase 2 Eruption lines 1555328-331 `HasLava 1, FadesInLava 1, FadeStartTime 3000`; 145212 Phase 3 Winter lines 1555537-540 `HasLava 1, FadesOutLava 1, FadeStartTime 600000`; reader `0x142bcb990` takes HasLava→+0, FadesInLava→+1, FadesOutLava→+2, FadeStartTime→+8. `both about 144831/145212/144837` confirms phase names. 144837 is "Phase 2 - Eruption"; 145212 "Phase 3 - Winter". | PROVEN today (shipped + reader) |
| 11 | Phase-start lava switch (HasLava off → stopped 300 s ago; FadesOut→running since 300 s; FadesIn→stopped since 300 s; at FadeStartTime switch becomes FadesIn) | Old note `particles-and-effects.md:219-229` citing `0x142d30cd8..0x142d30d51` and `0x142d2eea9`; today `both about 0x142d30cd8` shows it lies inside function **`0x142d304a0`** (3392 bytes, `VolcanoEruptionManager::StartPhase`), not a function start. Not re-read line by line today. | INFERRED (old lead) |
| 12 | One lasting river with `LavaFlowOffset -9999` (offset<-9998 = permanent) | Old data reading `particles-and-effects.md:204`; permanent condition itself PROVEN in shipped shader (`functions_inland_water.fxh` and `psRiverLava` line 1479). | permanent rule PROVEN; shipped count/value old |
| 13 | `cIWHeightOffset` value (old INFERRED 0) | Constructor `0x14257e590` (87 B) tail-jumps (`e9 5b c9 8a 08`) to `0x14ae2aef0` (protected >=0x1478ed000; body NOT read, UNKNOWN; refute fix: no instruction count/scrambled claim). `run 0x14257e590 rcx=@a` stopped outside exe. Old note says Python interpreter read it; no value in shipped file. | NOT FOUND / INFERRED old |

## Formulas (whole, with sources/units/range)

All from shipped `data/shaders/fx/water_inland_water.fx` and `data/shaders/include/functions_inland_water.fxh`, extracted 2026-12-31 from `shaders.rda`.

### 1. Strip geometry (`0x1425136b0`, confirmed today)
For each river point `P_i = (x_i, y_i, z_i)` (m, world), width `w_i` (m), cut every segment into pieces (viewer `pieces`; game tessellation later on GPU):
```
P(s) = lerp(P_i, P_{i+1}, s)       w(s) = lerp(w_i, w_{i+1}, s)       s∈[0,1)
tangent = normalize(direction of course, horizontal component)
side = horizontal perpendicular, unit length (side.y = 0)
corner_left/right = P ± 0.5 * w * side      (m; y unchanged = P.y)
vertex writes: position, packed normal/tangent/side (bytes = floor((v*0.5+0.5)*255+0.5)),
               texcoord (along distance m, across 0 or w), speeds u0 (3 floats),
               flags (start=2, end=4, right_shore=1, or'ed)
```
**Refute fix (M1/M2/M5):** straight cuts are PROVEN for the builder input (no handle fields); if flags & IWF_LAVA (4), each segment is split in CPU into 5 collinear pieces (`s = 0,0.2,...,0.8` + next point; `0x1425137a6` bit4 check, reserve `5*(n-1)+1`, inner loop `0x142513880..91a` lerp p/w/speeds; `0x14251389b v*t3+v`); non-bit4 rivers keep n points; upstream conversion of BezierPath points (`i/o/d`) to 28-B records is UNKNOWN; point tags `p`/`w`/`u0` read is INFERRED/old; `RenderFlags & 4 (IWF_LAVA)` marks lava and `& 8 (IWF_REVERSE)` reverses order/swaps shores (builder checks bit 4 and bit 8 in `0x1425136b0`; bit values from shipped `functions_inland_water.fxh`).

### 2. Flow lookup (`DetermineRiverFlow`)
```
uv = (PositionWS.xz - cClusterFlowOriginWS) * cClusterFlowRecSizeWS - halfTexel  (refute fix: halfTexel subtracted BEFORE flip; halfTexel = oneTexel*0.5, oneTexel = cClusterFlowTextureSize.zw)
if (cIWShaderFlags & ISF_USES_FLOW_TEX_FROM_FILE) uv.y = 1 - uv.y
uv_texel = uv * cClusterFlowTextureSize.xy
T00..T11 = cInlandWaterClusterFlowTex[TEXELFETCH2D at uv_texel + (0,0),(0,1),(1,0),(1,1), mip 0]  (RGBA8, values 0..1)
f = frac(uv_texel); W00=(1-fx)(1-fy), W01=(1-fx)fy, W10=fx(1-fy), W11=fx fy
direction_t = (T_t.r*2-1, 0, T_t.g*2-1) * cIWWaveSpeed        (dimensionless; cIWWaveSpeed from material)
speed_t     = T_t.w                                           [0..1]
result.Direction = (interp.r*2-1, 0, interp.g*2-1)            [-1..1]
result.Speed     = interp.w  if !(cIWShaderFlags & ISF_USES_FLOW_TEX_FROM_FILE) else 1
```

### 3. Lava time (`GetLavaTime`, `functions_inland_water.fxh`)
```
if cLavaTimer > 0 || cIWLavaFlowOffset < -9998:
    lavaTime = cTimer.x                                   [s]
else:
    t_off = -cLavaTimer                                   [s, >=0]
    lavaTime = cTimer.x - t_off + 10 * (1 - exp(-0.1 * t_off))   [s]
```
`cTimer.x` = shader global scene time in seconds; `cLavaTimer` (s) from CPU:
```
cLavaTimer = max(0, (u32[obj+0x2c] - q[0x1472e72a0][+0x248] + [obj+0x38]) / 1000)   [s]   (refute fix)
if byte[0x1472e72a0][+0x324] == 0: cLavaTimer = -cLavaTimer
obj = [[0x14746f610]+0x3dc8]
```
(`obj` is the inland-water/volcano object at `[scene+0x3DC8]`; +0x248 start ms, +0x324 on/off switch; bytes at 0x142565e14..0x142565e39.)

### 4. Lava noise scroll and temperature (`LavaNoiseGrad`, lines 1294-1330; `LavaDisplacement` 1334-1337; leaf overload call 1318-1321; refute fix)
For each flow texel `k` with speed `S_k = speed_t ∈ [0,1]`, direction `D_k = direction_t` (includes `cIWWaveSpeed`):
```
offset   = cLavaSpeedOff
sf_k     = saturate(1 - 2*(S_k + offset))                           [0..1]
compress = cLavaSlowCompress * 5 * uv.x                             (uv.x = along-distance texcoord)
bend     = cLavaSlowBend * 100 * |ShoreIndex - 0.5|^2               (ShoreIndex 0..1)
total    = compress + bend
rate_k   = cLavaSpeedMult * lerp(saturate(S_k + offset), 1, saturate(sf_k * cLavaSlowCompress))
pos_k    = PositionWS - rate_k * lavaTime * D_k + (sf_k * total) * D_k     [m]
[noise, gradient] = weighted sum_k W_k * LavaNoise(pos_k, PositionWS, maxDetail, S_k)
noiseGrad.xyz *= -cLavaNoiseFactor
noiseGrad.w = -cLavaNoiseFactor * noiseGrad.w + cLavaNoiseOffset
              - cLavaNoiseSpeedOffsetFactor * saturate(result.Speed + offset)
```
Then `LavaMaterial(noiseVal) = LinearStep(cLavaNoiseLavaClamp, cLavaNoiseStoneClamp, noiseVal)` (0 = lava, 1 = stone), `LavaDisplacement(noiseVal) = -1 + 2*LinearStep(cLavaNoiseDispMin, cLavaNoiseDispMax, noiseVal) ∈ [-1,1]`.
All `cLava*` constants come from the material constructor (0x14257e590 → protected 0x14ae2aef0, body NOT read/UNKNOWN) and are NOT in shipped files; old note says the viewer reads them via interpreter. This job did not re-extract numeric values.

### 5. Appear (spread front) and disappear (`functions_inland_water.fxh`)
`flowOffset = cIWLavaFlowOffset` (m? used as offset along river length; shipped per-river integer; old lead).
```
LavaAppearFac(flowOffset, xTexCoord):        xTexCoord = along-distance texcoord (m)
  if cLavaTimer < 0 || flowOffset < -9998: return 1
  appear = cLavaSpreadSpeed * cLavaTimer - flowOffset
  return LinearStep(appear + 2, appear - 2, xTexCoord)   // 1 for x <= appear-2, 0 for x >= appear+2
LavaDisappearFac(flowOffset, xTexCoord):
  if cLavaTimer > 0 || flowOffset < -9998: return 1
  disappear = cLavaSpreadSpeed * (-cLavaTimer) - 15
  return 1 - saturate(0.005 * disappear)
```
In `dsRiverLava` the vertex is culled (`o.Position = FLT_NAN`) when `appearFac * disappearFac <= 0`. In `psRiverLava`, `temporaryLava` vs `permanentLava = cIWLavaFlowOffset < -9998`; if `cLavaTimer < 0 && !permanentLava`, `disappear = LinearStep(-20, 0, cLavaTimer)`, then temperature rises `tempFac += saturate(1 - disappear)` (cools out); alpha fades with `LinearStep(-5,0,cLavaTimer) + LinearStep(0,0.5,RefractionDepthWS)`.

### 6. Hull tessellation (`TessFactor`, lines 1354-1362; struct 1348-1352, `hsRiverConstant` 1364-1388; refute fix)
```
dist = max(distance(posWS, cCameraBuffer[CAMERA_JITTERED].CamPosition.xyz) - 20, 0)   [m]
power = floor(6 - log2(0.075 * dist))
fac = clamp(2^power, 4, 64)
```
(`0.075` 1/m; output 4..64; edge factor per edge midpoint, inside per patch centre.)

### 7. Flow / wave scroll (`GetWaveTexCoord`, line 182)
```
flowSpeed = max(0.01, flowSpeedIn^2)
speed = maxSpeed * length(flowDir.xz) * flowSpeed
rotateCosSin = normalize(flowDir.xz * (-1,1))
scroll = speed * (cTimer.x, 0)
uv = frac(rotate(texCoord, rotateCosSin) + scroll)
```
(Used for normal/foam textures; lava temperature scroll is formula 4.)

## Shipped checks today
- Extracted and read `water_inland_water.fx` (86,455 B), `constants_inland_water.fxh` (3,812 B), `functions_inland_water.fxh` (2,344 B), `functions_water.fxh` (60,125 B) from 117 `shaders.rda`.
- `both about` today read shipped 117 `assets.xml`: `River` GUID 1001608 line 60; phases 144831/144835/144837/145212/145352/145213; fields `HasLava`, `FadesInLava`, `FadesOutLava`, `FadeStartTime`, `LavaConfig`. `VolcanoEruptionBalancing 144830` names `VolcanoAsset 144835` (line 1556338).
- Extracted 117 `roman_dlc01_island_continental_01.a7m` (17,898,714 B), `.a7me`, `.a7minfo` into scratch; payload packed, so River counts/widths/offset values were NOT re-read from it today. Old reading (`ANNO117-BEZIERPATH.md` §12.3, `particles-and-effects.md:202-205`): 7 River objects with IWF_LAVA on that island, one lasting `LavaFlowOffset -9999`; across five islands `w` 0.79–21.1 (419 samples), `u0` each 0–8; 151 River curves in 117.
- Exe reads today: `short` 0x1425136b0, 0x142511c30, 0x14257e590, 0x142564bd0 (with `code` near 0x142565e14); `callers 0x142512560` (0 direct callers); `both about 0x142d30cd8` (inside 0x142d304a0); `run 0x14257e590` failed on scrambled body.

## Old-note marks for parent to place (2026-12-31)
- `docs/shared/fixes/particles-and-effects.md:217-218` cLavaTimer formula `max(0, scene time - start)/1000`, negated while switch off: **shape confirmed, WRONG full formula (refute fix 2026-12-31):** `0x142565e14..e41` gives `max(0, (u32[obj+0x2c] - q[0x1472e72a0][+0x248] + [obj+0x38])/1000)`, negated if `byte[0x1472e72a0][+0x324]==0`; obj `[[0x14746f610]+0x3dc8]`; old code range start `0x142565df8` lies in function `0x142564bd0` (6905 B).
- `particles-and-effects.md:219` "(0x142d30cd8 to 0x142d30d51; LavaConfig read at 0x142bcb990)": **WRONG address as a function**: 0x142d30cd8 is inside `0x142d304a0` (3392 B, StartPhase), not a function start; LavaConfig reader `0x142bcb990` **confirmed** via `both about` today. The 300 s rules were not re-read line by line (INFERRED).
- `particles-and-effects.md:211` "strip builder 0x142512560; flow picture ... 0x142513c40; draw 0x1425156c0": **WRONG addresses**: `0x142512560` lies inside `0x142511c30` (3619 B; 0 direct callers; 0x1425123a5 calls strip builder `0x1425136b0`); **refute fix:** `0x142513c40` lies inside strip builder `0x1425136b0` (5615 B), not `0x142511c30`; `0x1425156c0` lies inside `0x142514d90` (2655 B, flow-texture cluster manager, calls `InlandWaterCluster_FlowTex`), not a draw. Correct builder body `0x1425136b0`. Flow-texture generation pass not read today.
- `ANNO117-LAVA-RIVER-SHADING.md:12` technique `LavaRiverDefault` `water_inland_water.fx:2161`: **confirmed 2026-12-31** in extracted shipped file.
- `particles-and-effects.md:223` "INFERRED: cIWHeightOffset is 0": **still INFERRED / NOT FOUND**; constructor `0x14257e590` (87 B) tail-jumps to protected `0x14ae2aef0` (>=0x1478ed000; body NOT read/UNKNOWN), tool `run` stops outside exe (refute fix: remove scrambled/instruction count).
- `particles-and-effects.md:202-205` 7 rivers, one -9999 lasting: old data reading; `.a7m` extracted today but not parsed (packed), so not reminded as confirmed.
- `particles-and-effects.md:213-214, 220-222` phase 144837 fade-in at 3 s, phase 145212 fade-out at 600 s: shipped `assets.xml` values **confirmed today** (`both about`); behaviour at FadeStartTime (`0x142d2eea9`) not re-read today (INFERRED).

## UNKNOWN / INFERRED / NOT FOUND
- UNKNOWN: exact `cLava*` numeric material constants (scrambled constructor) and whether `ENABLE_HEIGHT_OFFSET` is defined in the compiled `psRiverLava`/`vsRiver` variant.
- UNKNOWN: exact GPU pass/formula that builds `cInlandWaterClusterFlowTex` from river strips (`u0` speeds → RGBA flow texels); only shader sampling decoded today.
- INFERRED: phase-start timer manipulation at 300 s (`HasLava` off, `FadesOutLava`, `FadesInLava`) from old note; containing function `0x142d304a0`.
- INFERRED/old: River counts/widths/u0 ranges from `.a7m` (data extracted but not parsed today); height above terrain measured earlier (0.87 m median mirrored).
- NOT FOUND: `cIWHeightOffset` value; `LavaRiver` string in exe/settings (`both about LavaRiver`: nothing); tag names in raw `.a7m` bytes (packed).

## Counts
- PROVEN: 10 (builder width/height, straight cuts/no handles, IWF_LAVA 5× subdivision, strip no terrain, shader height/displacement, technique, DetermineRiverFlow, LavaNoiseGrad, appear/disappear/permanent rules, cLavaTimer corrected formula, phase assets/LavaConfig/reader; refute fix).
- INFERRED: 3 (phase 300 s behaviour, upstream BezierPath handle conversion to 28-B records, tag readers from old doc).
- UNKNOWN/NOT FOUND: 6 (cLava* values, ENABLE_HEIGHT_OFFSET, flow texture generation from u0 / GPU pass (one item, refute fix double-count), cIWHeightOffset value, protected 0x14ae2aef0 constructor body, shipped river counts re-parse).


## Job 248 — Anno 1800: how grass and small ground plants come onto terrain (subagent 248; merged 2026-12-31)

**Read again by `checks`, 2026-12-31, in today's exe. WRONG in one point that one sees:** the front summary (S), the evidence row of 0x141ddf610 and F3 say that `Coverages/255` is an alpha or coverage and that the scale is (1, 1, 1).
It is the HEIGHT of the plant: the instance has its turn at +0x4c to +0x58 and its scale at +0x5c (x), +0x60 (y), +0x64 (z). 0x141f037c4 and 0x141f037ca, for scattered grass, write (1, the drawn scale factor, 1) there;
0x141ddfb4e to 0x141ddfb5f, for the grass that the island's file holds, write (1, `Coverages[i] / 255`, 1) into the same three fields. So `scale = (1, Coverages[i] / 255, 1)`. What the renderer does with these fields further on was not read. **[Job 261, 2026-12-31: shader side now read — `prop_grass.fx:19` `ENABLE_PROP_Y_SCALING`; `prop_terrain_object.fxh:296/320/357/382` uses `objectScale.y` for Y scale/wind and alpha `saturate(1.5·scale.y)`; see Job 261.]**
**confirmed 2026-12-31:** F2: at most 383 records (0x141f03099); a ground of type 1 is left out (0x141f03171); the hash of (int(z), int(x)) in four rounds with those constants; room for at least 0.33 of the cells (0x141f0365d);
`t = (hash % 65535) / 65535`, height `(1 - t) * Min + t * Max` (0x141f036e2), turned by half the angle `t * 2 pi` (0x141f036ff), row of colours `hash & 0xf` (0x141f03826). F1: the radius, the spacing and the four thresholds / 255 (0x141e95553,
0x141e955fe to 0x141e95631). F3: the place, the half angle `byte / 255 * pi` (0x141ddfa18) and the three grids that hide a plant (0x141ddf8c6, 0x141ddf920, 0x141ddf97a). `prop_sets.xml`: 222 active props, 25 of them with `Vegetate` 1.
Not read again: the choice of the prop by its probability, the shader, the other functions and the old notes at the end.

Date: 2026-12-31. Time-boxed read: today's installed `Anno1800.exe` (`short`/`bytes`/`about`/`text`) + shipped archive files extracted to `job248/ship/` (`data25.rda` prop_sets.xml; `data1.rda` prop_generate.fx + includes). No game run. No Anno 117 code read or cited (the 117 Job 205 doc was read only as a lead for question shape). No repo files edited.

## Front summary (what to build on)

1. **Which shipped file names the grass of a ground type:** `data/config/engine/prop_sets/prop_sets.xml` (today: `data25.rda`, 61,715 B; 15 `<GroundTypes>`, 12 `<PropSet>`, **222 active `<Prop>` / 25 active `<Vegetate>1</`** (raw string counts 227/28 include 5 Prop + 3 Vegetate in XML comments; active empty GroundType 19, raw 22; refute fix)). Each `<PropSet>` has `<Large>/<Medium>/<Small>` layers (`Radius`, `ThresholdMin/Max`, optional `VegetateThresholdMin/Max`) and `<Prop>` entries: `FileName` (`.prp`, e.g. `data\graphics\props\terrain_props\vegetation\grass\grass_moderate_01.prp`), `GroundType` (name matched against the terrain material set's `<Material><GroundType>`), `Probability`, `Min/MaxScaleFactor`, `AdaptTerrainHeight`, `Vegetate`. `prop_sets.xml` is selected per island by `SessionSettings/VegetationPropSetName` (or "Default" fallback, caller `0x141dbe330`; caller code not re-read, see UNKNOWN) and applied per terrain material by **`0x141eff7d0`** (verified today): it looks up the set by name, finds the material id in the island's material list, and for each material record matches its ground-type string (`+0xb0`) against `<GroundTypes>` and appends the GroundType index to the per-material vector (layer+0x50).
2. **Two placement paths produce grass/small plants in Anno 1800:**
   - **(S) Static ground-cover instances stored in the terrain mesh `.tmc`:** `.../GroundObjects/None` records `{ID, FileName, PositionsXZ, RotationsY, Coverages}`. Consumer **`0x141ddf610`** (verified today) resolves each `FileName` (`0x141e91ed0`), and per instance sets position from the island matrix, **yaw = -(byte/255)·2π** (quaternion half-angle +byte/255·π, Y = **−sin(half)**, W = cos(half); refute fix sign), **coverage = byte/255** (written to instance +0x60 as alpha/coverage), colour index from a 4-round hash of `TeaRand4(int(z·8), int(x·8)) & 0xf` (first mix arg is int(z), second addend int(x); refute fix order), and tests up to 3 per-island bit-grids (skip if bit set). Scale is (1,1,1) with coverage carried separately. These are island-authored placements (grass/flowers `.prp` from the mesh), not runtime-generated. **[Job 261, WRONG 2026-12-31: scale is `(1, Coverages/255, 1)` at +0x5c/+0x60/+0x64 (Coverages/255 is height scale.y, not alpha/coverage); +0x70 pair separate; `.tmc` GroundObjects do not use prop_sets.xml selection; see Job 261.]**
   - **(R) Runtime ground-cover scatter (`prop_generate.fx` GPU + CPU consumer `0x141f02fa0`):** per chunk, CPU `0x141f028c0` calls density pass `0x141e949c0` then generate pass `0x141e952a0`; the GPU builds a 128×128 density field from cones of nearby static props (`r=1-dist/radius`), blurs it, then on a hexagonal lattice tests `density = blurred.r * unblurred.g` against `ThresholdMin/Max` (or `VegetateThreshold*` when `SampleVegetateMask > 0.7`), rejects height < 0 and slope difference > 35 %, picks a material slot from terrain material coverage, and emits `GeneratedProp{Type, Position, Material}` records; CPU `0x141f02fa0` turns them into real `.prp` instances: 4-round TeaRand hash of `(int(x), int(z))`, `hash%100` walks `<Prop>` entries matching ground type and Vegetate flag by cumulative `Probability`, scale = `(1, lerp(MinScaleFactor, MaxScaleFactor, (hash%65535)/65535), 1)`, yaw = **−t·2π** (quaternion Y = −sin(tπ); refute fix sign), palette row = `hash & 0xf`, and a footprint free-cell test **free/total ≥ 0.33** on a bit-grid before placing; `0x141efa440` marks arg1's byte grid (+0x30, dims +0x08/+0x0c, cell +0x10) using spatial index `[0x1462bc708]` via `0x141e88e10` (refute fix).
3. **What hides it:** for static `.tmc` GroundObjects, `0x141ddf610` skips any instance whose world tile bit is set in three per-island bit-grids (+0x158, +0x178, +0x198 on the object at `[0x1462bc740]+8 → +0x88`); the producers of those grids were **not read today** (candidate: building/street/decal occupation grids — UNKNOWN). For runtime scatter, `0x141f02fa0` refuses a placement unless ≥ 33 % of its footprint cells are free in the bit-grid at `arg1+0x1b8`; placed prop footprints are marked via `0x141efa440` into grid `[0x1462bc708]`, but the writer of `arg1+0x1b8` and whether buildings/streets/decals write it were **not read today** (UNKNOWN). Shader-side rejection: underwater/beach (any neighbour height < 0) and slope > 35 %.

## Evidence table

| Address | Bytes / call read today | What the code does (engine) | Our program use / finder |
|---|---|---|---|
| `0x141e03950` | `short` only (no `code` dump): calls `0x140077c70("FileName")→+0x00`, `0x140077b40("GroundType")→+0x28`, `0x1400903e0("Probability")→+0x4c`, `0x140090960("MinScaleFactor")→+0x50`, `0x140090960("MaxScaleFactor")→+0x54`, `0x140077d90("AdaptTerrainHeight")→+0x58`, `0x140077d90("Vegetate")→+0x59`; record stride 0x60 | Reads one `<Prop>` of prop_sets.xml into its 0x60-byte record; omitted fields take defaults (bools 0) | Reads the grass palette of a ground type; finder: tag strings `FileName`/`GroundType`/`Probability`/`MinScaleFactor`/`MaxScaleFactor`/`AdaptTerrainHeight`/`Vegetate` in this reader |
| `0x141e03a00` | `short` only: reads `Radius`+0, `ThresholdMin`+4, `ThresholdMax`+8, `VegetateThresholdMin`+0xc, `VegetateThresholdMax`+0x10; **refute fix:** `v2>u4?4:v2` is length-4 name compare for `"Prop"` (`0x1443d8d00`), child Prop records stride **0x60**; layer stride 0x30 comes from old V11/`0x141e03c50`, not shown in this short | Reads a `<Large>/<Medium>/<Small>` layer of a PropSet (radius, thresholds, prop vector) | Per-layer density thresholds and radius; finder: strings `Radius`, `ThresholdMin`, `ThresholdMax`, `VegetateThresholdMin`, `VegetateThresholdMax` |
| `0x141eff7d0` | `short` (41 lines seen): `CPropSets::Find` via `0x141e038a0`; material list `[arg1+0x10]+0x80` stride 0x120, ground-type string `+0xb0`; **refute fix:** GroundTypes vector is on global CPropSets `[0x1462bc738]+0x200` at `+0x40..+0x48` stride 0x20 (`t7=(q[t1+0x48]-q[t1+0x40])>>5`, `0x14004e8b0`); found PropSet pointer stored at material record `+0x48`; ground-type index appended to material record `+0x50/+0x58`; empty/absent material ground-type string appends index **0** | Applies a named `<PropSet>` to an island: per terrain material maps material `<GroundType>` string → GroundType index and links the material to the PropSet | The link "ground type names the grass"; finder: `0x141eff7d0` callers `0x141c62d70` (opcode 0x7d PROPGRID_ASSIGN_PROPSET) and `0x141dbe330` (default) |
| `0x141e952a0` | `short` (first 70 lines): cCircleRadius `t8 = [0x1462bc5e8+0x8c] * Radius`; `t9=2·t8`; `t10=sqrt(3)·0.5·t9·0.75`; count = `(ceil((maxX-minX)/t9)+1, ceil((maxZ-minZ)/t10)+1)`; thresholds `[arg6+4..+0x10]/255`; stores cbPropGenerate at manager+0x310 .. +0x354 | Streams `cbPropGenerate` for a chunk+layer and runs the GPU generate techniques (dispatch observed for technique 5) | Density/gen parameters from shipped data; finder: immediates `sqrt(3)*0.5*0.75`, constant 255.0 (`0x14550de68`), field offsets 0x310/0x320/0x328/0x334/0x340/0x344/0x348..0x354 |
| `0x141f02fa0` | `short` full; **refute fix:** key formulas verified; material ground-type index == 1 ("None") is skipped HERE (`0x141f0334b` branch, not in `0x141eff7d0`); TeaRand order `TeaRand4(int(z), int(x))`; quaternion Y = −sin(tπ) (yaw −t·2π) | CPU consumer of generated prop records (count capped 383): reads GeneratedProp entries (stride 20 B: Type+0, x+4, y+8, z+0xc, Material+0x10), looks up the material's ground-type index (skip if 1/"None"), hashes int(z),int(x) with 4-round TeaRand, picks a `<Prop>` of matching ground type and Vegetate flag by `hash%100` cumulative Probability, tests footprint on bit-grid ≥ 0.33 free, allocates instance, writes position/quaternion/scale/coverage, palette row bits, pushes to render list and marks footprint grid (`0x141efa440`) | The runtime placement formula for grass/small plants; finder: constants `0x9e3779b9`/`0x61c88647` style TeaRand mix, `0.330000013` at `0x141f0365d` path, `6.28318548` yaw |
| `0x141ddf610` | `short` full; **refute fix:** coverage `byte/255` at inst **+0x60** (not +0x70; F3 right), scale +0x70=(1,1); yaw quaternion half-angle +byte/255·π with Y = −sin(half) (yaw −byte/255·2π); colour row from TeaRand4(int(z·8), int(x·8)) & 0xf | Static `.tmc` GroundObjects consumer: per record loads `.prp` by FileName, per instance (min of PositionsXZ/RotationsY/Coverages counts) transforms position by island matrix, tests three bit-grids (+0x158/+0x178/+0x198) and skips if set, allocates instance (`0x141e92ec0`), sets quaternion from RotationsY, coverage at +0x60, colour row; list built at cluster+0x30 stride 0x20 | Island-authored grass placements already in terrain mesh files; finder: `6.28318548`/`255` constants near `0x141ddfa18`, tag `PositionsXZ`/`RotationsY`/`Coverages`, call to `0x141e91ed0`. **[Job 261, 2026-12-31: scale is (1, Coverages/255, 1) at +0x5c/+0x60/+0x64; Coverages/255 = height scale.y, not alpha; +0x70 pair separate; confirmed exact record 0x70 + consumer.]** |
| `0x141e949c0` | `short` partial (2048 batch cap confirmed); full walk not read | Builds GPU density quads for static props (per chunk) into RT_PropDensityMRT (128×128) | Density field source; finder: cap 2048 (`MAX_NUM_PROP_CONSTANTS`), technique indices from `0x141e953e6` area |
| `0x141efa440` | `short --bare`: callers include `0x141f02fa0` at `0x141f03a88`; **refute fix:** `0x141e88e10([0x1462bc708], arg2, arg3)` reads the spatial index; then per entry `0x141efa6c0(arg1,...)`, bounds divided by `i[arg1+0x10]`, sets bytes=1 in **arg1's byte grid** `b[z*width + x + q[arg1+0x30]]=1` (width +0x08, height +0x0c, grid ptr +0x30); caller passes `q[q[arg1+0x10]+0xb0]` as arg1, not `[0x1462bc708]` | Marks a prop's footprint cells in the free-cell/occupation grid | Hiding/occupation bookkeeping; finder: calls `0x141e88e10`, byte store `=1` loop |
| `0x141f028c0` | noted callers of `0x141f02fa0` and `0x141e952a0` (`0x141f02e03`); body not read today | Per-chunk prop tick: resolves chunk material block, density pass, generate pass, then consumes records | Orchestrator of runtime scatter; finder: callers of `0x141e952a0` / `0x141f02fa0` |

Shipped shader facts verified today from `job248/ship/.../prop_generate.fx` (data1.rda, 15,304 B):
- cbPropGenerate (lines 38–52): `cTerrainSize`, `cChunkRectMin/Max`, `cMatIDBlockSize`, `cCircleRadius`, `cCircleCount`, `cHexagonOffset`, `cThresholdMin/Max`, `cVegetateThresholdMin/Max`.
- Density: quad per static prop; `gradient = length(PositionPS - CenterPS)/RadiusPS.x` (psPropDensity), one-on-one additive RG target; `csPropDensityVegetate` writes `max(existing, (mask, mask>0?1:0))` with `/128.0` texel→WS (chunk rect); blur H/V **7 weights = 13 taps** (`NUM_SAMPLES 7`, loop i=-6..+6; alternate 18 weights = 35 taps; refute fix), `output.Color.g` keeps unblurred g.
- `csPropGenerateExecute` (lines 275–454): rejects `dtID >= cCircleCount`; hexagonal lattice: `startPosX = startIndexX*cHexagonOffset.x + cCircleRadius`, row shift `uneven%2 ? cCircleRadius : 0`; rejects outside chunk; `density = densitySample.r * densitySample.g`; `type = SampleVegetateMask(positionWS) > 0.7 ? 1 : 0`; threshold pair by type; rejects if `< min || > max`; samples `hc,h0..h3` at ±cCircleRadius; `minHeight=0.0` rejects if any `h0..h3 < 0`; `slope_i = 100/cCircleRadius*|h_i-hc|`; rejects if `|slope_i - slope0| > 35` for i=1..3; `positionWS.y = hc`; finds dominant terrain material slot from `GetMaterialCoverageInfo/GetCoverageFromInfo` over `cMaterials[32]`; appends `GeneratedProp{Type=type, Position=positionWS, Material=materialIndex}` via `InterlockedAdd(cGeneratedProps[0].Type,1)`. Pass never reads Probability/scale (those are CPU-side in `0x141f02fa0`).

## Formulas whole (from today's `short`; units from data)

### F1. Runtime scatter on GPU (per chunk, per layer) — `prop_generate.fx` + `0x141e952a0`
Inputs: `Radius` (layer, float), `ThresholdMin/Max` (layer, 0..255 scale), optional `VegetateThresholdMin/Max`; `Q = [0x1462bc5e8+0x8c]` = object-quality factor (old lead: 3.0/2.5/1.8/1.4/1.0 for tiers 0..4 — not re-read today, INFERRED); `r = Radius · Q` (world units, `cCircleRadius`); `r2 = 2r` (hex X spacing); `hexY = sqrt(3)·0.5·r2·0.75`.
- Circle count: `nx = ceil((maxX-minX)/r2)+1`, `ny = ceil((maxZ-minZ)/hexY)+1` (world units / spacing).
- Lattice point: `x = startPosX + i·r2 + (j odd ? r : 0)`, `z = startPosY + j·hexY`; reject if outside `[minX,maxX)×[minZ,maxZ)`.
- Density: `D = sampleR(uv) · sampleG(uv)` where `uv = ((x-minX)/(maxX-minX), 1 - (z-minZ)/(maxZ-minZ))`; `sampleR` is the blurred sum of cone gradients `1 - dist/radius` of static props in the chunk, `sampleG` unblurred.
- Type: `type = SampleVegetateMask(x,z) > 0.7 ? 1 : 0`; thresholds `lo = (type? VegMin : Min)/255`, `hi = (type? VegMax : Max)/255`; keep if `lo ≤ D ≤ hi`.
- Terrain: reject if any of `h(±r in x, ±r in z) < 0` (underwater/beach); **refute fix:** `d_i = |h_i - hc|`; `slope_i = (d_i > 0 ? 100/r·d_i : 0)` for i=0..3; reject if `|slope_i - slope_0| > 35` for i=1..3 (slope in % of radius).
- Output: `GeneratedProp{Type, Position(x,hc,z), Material}` where Material is selected by opacity-weighted loop i=31..0, j=3..0 (`currentOpacity = opacity*coverage`, max wins, `opacity *= 1-coverage`, skips materialID > MAX_NUM_MATERIALS and coverage==0, materialIndex=i*4+j, default 0xffffffff; refute fix) (one 20-byte record, count at element 0).

### F2. CPU ground-cover placement — `0x141f02fa0`
Record cap `N = min(count, 383)`.
- **Refute fix:** Hash `H = TeaRand4(int(z), int(x))` (first mix arg int(z), second addend int(x); 4 mixing rounds, constants `0x5cbece94/0x37fec15c/0x61c88647/0x526f8883/0x7e95761e`; output 32-bit unsigned).
  confirmed 2026-12-31 (drawing): the code mixes z first, and that is the same calculation as the shader's `TeaRand(v0 = x, v1 = z)` done four times, giving back v1. Used by `rust/files/src/small_plants.rs`.
- Material: from `Material` slot → ground-type index `G` (vector per material set by `0x141eff7d0`); skip record if `G == 1` (None) (this skip is in `0x141f02fa0` at `0x141f0334b`; `0x141eff7d0` does not skip index 1; refute fix).
- Prop choice: walk the layer's `<Prop>` array in order; an entry qualifies if `(entry.GroundTypeIndex == 0 || == G)` and `entry.Vegetate == (Type != 0)` and `Probability != 0`; accept the first entry where `H % 100 < cumulativeProbability` (sum of qualifying entries' Probability so far). `Probability` unit: percent, 0..100 (`H%100` uniform 0..99).
- Scale: `t = (H % 65535)/65535` ∈ [0,1); `scale = (1, (1-t)·MinScaleFactor + t·MaxScaleFactor, 1)`; coverage/size factor as in record.
- **Refute fix:** Yaw: half-angle `= t·π`, quaternion `(0, -sin(tπ), 0, cos(tπ))` (Y = −sin; yaw `= −t·2π` rad about Y; code builds cosf/sinf at `0x144999cf0/0x14499aa00`).
- Palette: `paletteRow = H & 0xf` (bits 6..9 of flags word at inst+0x80).
- Flags: `inst+0x78 = (AdaptTerrainHeight ? 3 : 2) | 0x20`; plus footprint/free grid check:
  - Footprint cell range from material geometry extents (`v23..v25` from `entry+0x20` object fields +0xcc/+0xd0/+0xd4): `x0=floor(px-r)`, `x1=ceil(px+r)`, `z0=floor(pz-r)`, `z1=ceil(pz+r)`; count total cells (`v32`) and free cells (`v33`, bit == 0 in grid at `arg1+0x1b8`, width +0x1a8, height +0x1ac, stride +0x1b0: `bit = (word[(x>>5) + z·stride] >> (x&31)) & 1`; out of bounds counts as free bit 0).
  - Place only if **`v33/v32 ≥ 0.33`** (`0.330000013` f32).
- After placement the prop's footprint is marked (`0x141efa440`: source spatial index `[0x1462bc708]` via `0x141e88e10`; marked byte grid is arg1's grid at +0x30, width +0x08, height +0x0c, cell size +0x10; refute fix).

### F3. Static `.tmc` GroundObjects instance — `0x141ddf610`
For record i with `FileName` → model, count `n = min(len(PositionsXZ)/8, len(RotationsY), len(Coverages))`:
- World position: `X = x·M44 + z·M48 + M4c`, `Z = x·M50 + z·M54 + M58`, `Y = height(v11, X, Z)` via `0x141dd87c0`.
- Visibility/hide: for each active grid g in {+0x158, +0x178, +0x198} with dims/stride on v2: cellX = int(X) >> 5, cellZ = int(Z); if in bounds and bit `(word[grid + cellZ·stride + (cellX>>5)] >> (cellX&31)) & 1` set → skip instance. (No hide if grid pointer 0 or out of bounds.)
- **Refute fix:** Yaw: quaternion half-angle `= RotationsY[i]/255·π`, Y = −sin(half), yaw `= -(RotationsY[i]/255)·2π` rad.
- Coverage/size: `cov = Coverages[i]/255` stored at inst+0x60 (with yaw quaternion at +0x50); position at +0x40; scale +0x70 = (1,1); type +0x78 = 0 (or static prop kind). **[Job 261, WRONG 2026-12-31: scale is `(+0x5c,+0x60,+0x64)=(1, Coverages/255, 1)` (height `scale.y`), not +0x70=(1,1); +0x70 is a separate pair; consumer `0x141ddf610` verified.]**
- Colour row: `TeaRand4(int(Z·8), int(X·8))` (first mix arg int(Z); refute fix), row `= hash & 0xf` written into bits 6..9 of inst+0x80 (`^=`/mask 0x3c0).

## Shipped checks (today, `data25.rda` 61,715 B prop_sets.xml)
- 15 GroundTypes in order: All, None, Grass, Bushes, Bigbushes, Soil, Sand, Rock, Pebble, GrassDry, GrassDryHigher, GrassDryBushes, GrassGreen, GrassGreenHigher, GrassGreenBushes.
- 12 PropSets: Default, Moderate, Colony, Arctic, Colony02, DLC10_Scenario02, Debug, ls_si_test_01, ls_sb_test_01, ls_ni_test_01, ls_ni_si_combined_test_01, None (None empty). **Refute fix:** 4 `ls_*` test sets out of 12 (not 6).
- **Refute fix:** **222 active `<Prop>` entries; 25 active `<Vegetate>1</>`** (raw string counts 227/28 include 5 Prop + 3 Vegetate inside 3 XML comments; active empty GroundType 19, raw 22; active AdaptTerrainHeight 1 all 222, missing Min/MaxScaleFactor 16 active); 17 active distinct `.prp` filenames containing "grass" (moderate/jungle/arctic/dry/watered + 3 test_data reeds).
- Default Large: Radius 0.7, ThresholdMin 100, ThresholdMax 250; Medium Radius 1, 50/70; Small Radius 0.8, 0/10. Default Large grass entries: grass_moderate_02 (Grass, Prob 50, scale 1..2), grass_moderate_01 (Grass, Prob 50, 1.5..2), plus bushes (Bushes/Bigbushes); one grass_moderate_04 Prob 0.
- **Refute fix:** Colony02 **all three layers** (Large/Medium/Small) and DLC10_Scenario02 all three layers have VegetateThresholdMin 80, VegetateThresholdMax 255 (DLC10 Large has no props); absent from Default/Moderate/Colony/Arctic/Debug/all 4 ls_* sets (reader default 0 → 0/0). Colony02 Large has 21 active props across GrassDry (6), GrassDryHigher (4), GrassDryBushes (8) and empty GroundType (3, Vegetate 1) — not just GrassDry. Default Large: Radius 0.6? no — Colony02 Large Radius 0.6, ThresholdMin 100, ThresholdMax 250.
- **Refute fix:** 3 of the 4 `ls_*` test sets (`ls_si_test_01`, `ls_ni_test_01`, `ls_ni_si_combined_test_01`, not `ls_sb_test_01`) list `mountain_jungle_tree_04.prp` under GrassDry / GrassDryBushes / GrassGreen / GrassGreenBushes (NOT GrassGreenHigher; GrassGreenHigher has `test_data\...\mountain_jungle_tree_04_south.prp` and `mountain_jungle_tree_03.prp` in ls_ni_si_combined_test_01/Small); main sets Default/Moderate/Colony/Arctic list only grass/bushes.

## Old-note marks (for parent to place; quote + correction)
1. `ANNO1800-VEGETATION-MAP.md` line 33 (`Scatter pass never touches .prp/Probability/scale/colour; CPU consumer FUN_141f02fa0 (record cap 0x17f, 4-round TeaRand((int)x,(int)z), footprint free/total >= 0.33, scale (1, lerp(Min,Max,t), 1), yaw -t*2pi, palette hash & 0xf)`): **confirmed 2026-12-31** by `short 0x141f02fa0` + bytes (cap 383, TeaRand int(x)/int(z), 0.330000013, scale y=lerp at `0x141f036e2`/`0x141f037c4`, yaw half-angle `t*π` = `t*2π`, `(hash&0xf)<<6` at `0x141f03826`). Minor: `0x141eff7d0` skips ground type index 1 ("None") via material table, and `Probability` is cumulative over matching entries (`H%100 < sum`) not a single entry.
2. `ANNO1800-VEGETATION-MAP.md` lines 16 and 43 (`VegetateThreshold* absent from every shipped set` / `Vegetate thresholds are 0 on every shipped set`): **WRONG, 2026-12-31**: today's data25 prop_sets.xml ships `<VegetateThresholdMin>80</>` / `<VegetateThresholdMax>255</>` in Colony02 (Large; and others) and DLC10_Scenario02; they are absent only from Default/Moderate/Colony/Arctic and some layers (reader default 0).
3. `ANNO1800-VEGETATION-MAP.md` line 18 (`prop_sets.xml names only grass/bushes; trees ship under vegetation/trees`): **WRONG, 2026-12-31**: shipped test PropSets `ls_si_test_01`, `ls_ni_test_01`, `ls_ni_si_combined_test_01` list `data\graphics\props\terrain_props\vegetation\trees\jungle_mountain\mountain_jungle_tree_04.prp` as a `<Prop>`. Main sets Default/Moderate/Colony/Arctic list only grass/bushes.
4. `ANNO1800-VEGETATION-MAP.md` line 12 / reader fields (`0x141e03950` Prop record): **confirmed 2026-12-31** by `short` (FileName+0, GroundType+0x28, Probability+0x4c, MinScaleFactor+0x50, MaxScaleFactor+0x54, AdaptTerrainHeight+0x58, Vegetate+0x59; stride 0x60; omitted → defaults).
5. `ANNO1800-VEGETATION-MAP.md` line 11 / layer reader (`0x141e03a00` Radius+0, ThresholdMin+4, ThresholdMax+8, VegetateThresholdMin+0xc, VegetateThresholdMax+0x10): **confirmed 2026-12-31** by `short`.
6. `ANNO1800-VEGETATION-MAP.md` line 34 (cbPropGenerate upload: `cCircleRadius = settings+0x8c * Radius`, `cHexagonOffset (2r, 0.75*sqrt3*r)`, thresholds /255): **confirmed 2026-12-31** by `short 0x141e952a0` (t8=settings[0x8c]*Radius; t9=2t8; t10=sqrt3*0.5*t9*0.75; +0x348..+0x354 = arg6[+4..+0x10]/255).
7. `ANNO1800-TERRAIN-MAP.md` GroundObjects consumer (`0x141ddf610`, yaw `byte/255·2π`, coverage `byte/255`, min of three arrays, model `0x141e91ed0`): **confirmed 2026-12-31** by `short 0x141ddf610` + bytes; added: three bit-grid hide tests and palette hash `(int(X·8),int(Z·8)) & 0xf`.
8. `ANNO1800-TERRAIN-MAP.md` line 1935 (`procedural pass OPEN`): **partly closed 2026-12-31** — CPU consumer and GPU shader formulas are read (F1/F2); producer of the free-cell bit grid at `arg1+0x1b8` still UNKNOWN.
9. `ANNO1800-VEGETATION-MAP.md` line 21 (`Ground-type link = name match material <GroundType> vs prop <GroundType>`): **confirmed 2026-12-31** at the apply step (`0x141eff7d0` matches material+0xb0 against GroundTypes strings; stores index); the later Prop entry side (`Prop+0x48` compared to material ground-type index) is read in `0x141f02fa0`, but the code that fills `Prop+0x48` from the `<GroundType>` string was not re-read today (see INFERRED/UNKNOWN).
10. `ANNO1800-VEGETATION-MAP.md` line 22 (set population Colony 110 islands, Moderate 64, ...): not re-checked today (out of 15-min box).
11. `ANNO1800-VEGETATION-MAP.md` line 17 (`227 props all AdaptTerrainHeight 1, 28 Vegetate 1, 22 empty GroundType`): 227 and 28 **confirmed 2026-12-31**; "all AdaptTerrainHeight 1" and "22 empty GroundType" not recounted today.

## Labels / counts
- PROVEN (today's exe/shipped files): **12 listed items (14 counting split pairs; refute fix)** — prop_sets.xml structure/counts/values (refute-fixed active 222/25 and layers); `0x141e03950` and `0x141e03a00` readers; `0x141eff7d0` material→set/ground-type link; `0x141e952a0` cbPropGenerate fields; `0x141f02fa0` hash/probability/scale/yaw/palette/free≥0.33; `0x141ddf610` yaw/coverage/hash/3-grid skip; `0x141efa440` footprint marking; prop_generate.fx density/hexagon/threshold/slope/material/output; `0x141e949c0` 2048 batch cap (body partial); caller wiring `0x141f028c0→0x141e952a0` and `→0x141f02fa0`; VegetationPropSetName reader tag; shipped VegetateThreshold values.
- INFERRED: **5** — `settings+0x8c` = quality factor 3.0..1.0; `Prop+0x48` = resolved GroundType index matching material vector; `entry+0x20` geometry extents used for footprint radius; material table `==1` means GroundType "None"; the three grids in `0x141ddf610` are per-island prop visibility/block grids.
- UNKNOWN: **6** — writer/producer of free-cell bit grid `arg1+0x1b8`; who writes the three hide grids on the island object (buildings/streets/decals path not traced today); whether decals hide 1800 scatter (no 1800 `GenerateGrassOnDecal` found in this read); full body of `0x141e949c0` (technique dispatch order/density rules) and `0x141f028c0`; code filling `Prop+0x48`; resolver `0x141e038a0` and default-set caller `0x141dbe330` (notes only, not re-read).
- NOT FOUND (within time box): explicit 1800 "block grass"/hide-grass command or decal-alpha grass hide path; any 1800 shader-generated loose grass blades (unlike 117, 1800 grass is `.prp` props from prop_sets/ground-cover, no generated blade shader was read).
- Not read: `terra_01.xml` Type-1 vegetation entries; `underwater.xml`; `.tmc` record writers (0x141e0ed00/0x141e1fbe0); 0x141e91ed0 loader body; `SampleVegetateMask` producer (TerrainVegetateMask); whole `0x141e949c0`/`0x141f028c0` bodies; 117 code (none read).

## Job 261 — The two missing ground grasses: 117 loose blades and 1800 `.tmc` grass (subagents 261A/261B; merged 2026-12-31)

**Read again by `checks` in today's exes, 2026-12-31.** (b) Anno 1800, all that is needed to draw it: confirmed 2026-12-31 in 0x141ddf610. 112 bytes for
each kind of grass (0x141ddf7a5); as many pieces as the shortest of the three lists (0x141ddf83d); place by the six numbers of the island (X from +0x44, +0x48,
+0x4c, Z from +0x50, +0x54, +0x58); the three grids that hide a piece (+0x158, +0x178, +0x198); turn = byte / 255 * 2 pi, halved for the quaternion (0x141ddfa18);
the height on the ground (0x141ddfb1b); the third list is the HEIGHT of the piece, byte / 255 (0x141ddfae2, stored at +0x60 in 0x141ddfb5f), its width and depth stay 1; the picture
row from the place (0x141ddfcbc). (a) Anno 117: confirmed 2026-12-31 the values a material has when its tag is missing (0x142425aed to 0x142425b10, all as
listed) and the table of the quality 0, 1, 2, 3, 3 (0x145599818). NOT read again: the shader parts of (a), the sample of `.tmc` files, who writes the size of a patch
(island +0x1d0, UNKNOWN in the answer too: without it the number of blades on a tile is not known).

Scope: each game in its own exe and shipped files. Anno 117 read below `0x1478ed000` only (protected targets named as call targets/UNKNOWN; bodies NOT read). Anno 1800 no boundary issue. Static only; no game/viewer run. Source answers `job261\a.md` and `job261\b.md` (scratch deleted when job closed; section self-contained).

**Leads from the web (read 2026-12-31, nothing run):**

- Ubisoft and Intel, "Bringing Anno 1800 to Laptop Gamers Around the World" (PDF on intel.com). Anno 1800 has a grass auto-generator: it scatters thousands of grass and bush meshes onto empty ground and along the edges of forests, by what
  the camera sees, and is off at low quality. That fits the second path below, `0x141f02fa0` with the `<PropSet>`s of `prop_sets.xml`; the plants in the `.tmc` are another path. INFERRED that it is the same: to be read in the exe. So an island of Anno 1800
  has more grass than its map file holds. Objects are left out by their size on the screen and fade before that; their shadows fade with holes. CONFIRMED already in the exe for both (`ANNO1800-*`/`ANNO117-OPTIMIZATION-MAP.md`, the least size).
- Ubisoft, "DevBlog: Island Creation in Anno 117" (https://www.anno-union.com/devblog-island-creation-in-anno-117-pax-romana): larger plants were scattered with Houdini and then placed by hand, so they lie in the island's file. Nothing on loose
  blades; the size of a patch (`i[island+0x1d0]`) stays UNKNOWN.
- Ubisoft, "The Blooming Cities Pack" (https://www.anno-union.com/?p=23173): its gardens use the polygons of the farm fields; a tile of 1 x 1 is one of 3 or 4 pieces by chance. Not looked up in the files.

### Short answer (a) Anno 117: loose blades of grass

- **Loose single blades are GPU-generated, not props/meshes/assets.** File `data/base/config/engine/prop_sets.xml` (config.rda, 137,036 B): `<PropSets>/<GroundTypes>` 19 names in order (All, None, Grass, Bushes, Bigbushes, Soil, Sand, Rock, Pebble, GrassDry, GrassDryHigher, GrassDryBushes, GrassGreen, GrassGreenHigher, GrassGreenBushes, Marsh, MarshGreen, Flowers, GrassOnly); 12 `<PropSet>` (7 with `<Grass>` = 49 `<GrassMaterial>` records: Default 12, ls_heartlands_test_01 6, ls_heartlands_01 5, ls_heartlands_01_arid 5, ls_heartlands_01_volcanic 5, ls_wetlands_01 10, ls_egypt_01 6; 5 empty `<Grass />`; 273 `<Prop>`, 55 `<Vegetate>1</>`). Tags per `<GrassMaterial>`: GroundType, ColorBase1/2, ColorTop1/2, Glossiness, BladeHeight(+Variation), BushelHeightVariation, BladeWidth(+Variation), BladeFlexibility(+Variation), Density(+Variation), SpreadFrequency/Amplitude/Offset, RimFadeFactor. No `GroundGrass`/`GrassFeature`/`ScatterGrass`/`GeneratedGrass` tags exist; `GenerateGrassOnDecal` is a decal hide/show tag in 2,708 `.cfg` DECAL configs (4,311 entries, 753=1/3,558=0; 0 occurrences in prop_sets.xml).
- **Reader `0x142425dd0`** (671 B) reads one `<GrassMaterial>` into 128-B struct: colors +0x00/+0x10/+0x20/+0x30, Glossiness +0x40, BladeHeight +0x44, BHV +0x48, BuHV +0x4c, BladeWidth +0x50, BWV +0x54, BladeFlexibility +0x58, BFV +0x5c, Density +0x60, DensityVariation +0x64, SpreadFrequency +0x68, SpreadAmplitude +0x6c, SpreadOffset +0x70, RimFadeFactor +0x74; only present tags overwrite. **`0x142425820`** (1442 B) pre-fills defaults before reading: Glossiness **0.2**, RimFadeFactor **1**, BladeHeight 0, BHV 0.03, BuHV 0.05, BladeWidth 0.01, BWV 0.005, BladeFlexibility 0.05, BFV 0.05, Density 1, DensityVariation 0, SpreadFrequency 1, SpreadAmplitude 1, SpreadOffset 0, ColorBase1 (0.028,0.028,0.004,0.2), ColorBase2 (0.032,0.032,0.008,0.2), ColorTop1 (0.14,0.14,0.02,1), ColorTop2 (0.16,0.16,0.04,1); then reads each `<GrassMaterial>` via `0x142425dd0` and groups by GroundType (cap 3 per ground type, `0x142425c4a`). 12 of 49 materials omit Glossiness/RimFadeFactor (rely on defaults).
- **Shaders:** `environment.fx` (30 technique blocks) **0-based effect indices 22–28** (1-based 23rd–29th): **22 PlaceGrass** (`csUpdateGrassTile`, :5715), **23 PlaceGrassOnDecal** (`csUpdateGrassTileOnDecal`, :5723), **24 GenerateBushels** (`csGenerateBushels`, :5731), **25 RenderGrassDeferred** (:5739), **26 RenderGrassDeferredAlphaBlend** (:5756), **27 RenderGrassForward** (:5773), **28 RenderGrassForwardPreZ** (:5788); includes `generated_grass.fxh`, `functions_grass.fxh`, `shared_grass.fxh`, `constants_grass.fxh`.
- **Separate tuft-props system (not loose blades):** `grass_02_a.cfg` etc. (all 30 roman/celtic path grass cfgs and all 24 library `props/decoration/plants` grass copies carry `<ShaderID>21</ShaderID>`; mapping 21 = `model_grass.fx` (2,246 B) rests on repo sweep table `docs/shared/engine/shaders-117-1800.md:26`, lead — not mapped by shipped files/plain exe strings; `ADJUST_TO_TERRAIN_HEIGHT 1` in 29 of 30 path cfgs (roman 20 + celtic 10 incl. 10 `flower_*`; exception `roman\...\grass_01_c.cfg` = 0; 19/20 if only `grass_*` names), all 24 library copies (11 names × data+shared incl. 2 `decal_grass_single_01`) 0; assets 23686/23692 `grass_02`), named by same prop_sets.xml `<Prop>` and scattered by `prop_generate.fx` + CPU `0x14245f030` (cap 383, hash, probability, scale/yaw, gate 0.33, butterfly on Flowers threshold 0.009).
- **Quality/density:** object quality `i[settings+0x74]` (0..4) → grass quality `q = min({0,1,2,3,3}[L_obj],5)` (table `0x145599818`; `0x142572cd0`→`0x1425762c0`); `B={0,16,32,32,32,32}[q]`, `maxLevel={0,4,5,6,6,7}[q]`, `S(q,L)={1,4,16,32,48,64}[L]` for q1..3 / `{1,4,16,64,128,256,512,1024}[L]` for q4..5 (`shared_grass.fxh:46,52`; `maxLevel`/minV/maxV/`B` at `:20-23`; exe tables `0x145591380`/`0x145591398` hold `B`/`maxLevel`); `PatchSize=i[island+0x1d0]<<L` (`0x142576330`, base `b=i[+0x1d0]` writer UNKNOWN); blades/patch `B²·S`, **blades/tile = `S(q,L)·(B/(b·2^L))²`**; with b=1: q3 L0..5 `{1024,1024,1024,512,192,64}`, q2 L0..4 `{1024,1024,1024,512,192}`, q1 `{256,256,256,128}`.
- **Each blade (`vsGrass`):** per bushel base-4 fractal offset (`offsets={(0,0),(1,1),(0,1),(1,0)}`, `maxOffset=PatchSize/B·0.5`, halved per level, L iterations), random offset `cos/sin(randPosDir)·sqrt(randPosOffset)·BUSHEL_SPREAD <= 0.0894` tiles (q<5) / 0.313 (q5), clump-map displacement ±0.05, terrain height; `TeaRand5Rounds(uint2((bushelPositionIS+bladeOffset)·B))` 8 nibbles; yaw angle (argument of `QuaternionFromAxisAngle` about Y; helper halves internally proven `functions.fxh:424-430`) `clumpAngle + randRotation·2π·0.3 − 0.3π`, camera-lerped by `lodValue=saturate((camDist−12)/64)`, lean X `BladeFlexibility·(1+BFV·randStiffness)·y·2π`; height scale formula above (with `fadeOutScaling`, `rimScale`, clump remap, vegetate mask); **blade width = `BladeWidth·(1+BWV·randWidth)/scale·pow(2,uint(lodValue))`** (not `2^Level`), then min-width clamp `bladeWidth = max(bladeWidth, (10 + AbsPow(|bladePos−camPos|,0.9))·tanFOV/REFERENCE_VIEWPORT_HEIGHT·3·3·2)`; vertex ribbon formula and wind/colour per shader.
- **Visibility/hide:** per-island PropVisibilityHide/Block r32ui grids (4 subtiles/tile, y-flipped, 0.2-tile border in `IsVisible`); building/street footprints via cmd 173 visibility accepts raw bytes 0/1/7/8 only (numeric filter proven; action names HIDE/SHOW/BLOCK/UNBLOCK and action 4 = tree are Job 205 leads) (bytes `0x14245d28f` = `76 0a 2c 07 3c 01 0f 87 02 01 00 00`); `GenerateGrassOnDecal` alpha >0.2 clears visible bit / <0.2 sets it; drained marsh `SampleVegetateMask>0.5` overrides GroundType 2/2 coverage 3 flag 0x2000; `Density`/`DensityVariation` tags read but unread by shaders.

### Short answer (b) Anno 1800: grass stored in `.tmc`

- **Layout:** inside each mesh-page cluster node `Meshes/map/<node>/GroundObjects/<entry>`: **GroundObjects records 0x70 (112 B)**: `+0x00 ID` int32 default -1 (tag `0x8006`); `+0x08 FileName` UTF-16LE `.prp` (tag 0x8007, LEB128 byte length); `+0x28 PositionsXZ` vector<float2> (8 B/instance, tag 0x8008); `+0x40 RotationsY` vector<uint8> (1 B/instance, tag 0x8009); `+0x58 Coverages` vector<uint8> (1 B/instance, tag 0x800A); record ends 0x70. Readers `0x141e0ed00` (`"GroundObjects"` tag `0x145201db8`, `imul rbx,rsi,70h` at `0x141e0edb1`) → `0x141e1fbe0` → `0x141dea000` (per-record fields; offsets/tags above; uses `0x1400997c0` ID, `0x14009da60` name, `0x140a76b90` PositionsXZ, `0x1400b17a0` RotationsY/Coverages). **Count per record:** `n = min(len(PositionsXZ)/8, len(RotationsY), len(Coverages))` (`0x141ddf83d`).
- **Shipped sample:** 10 level-2 pages (of 1,456 in `meshes/2/`; 26,339 `.tmc` total): 5 non-empty (moderate_3rdparty06_01 126 records/502 instances; moderate_l_01 8/11; colony01_d_01 37/125; moderate_s_01 177/739; moderate_m_01 9/41) and 5 empty = **357 records / 1,418 instances**, **11 distinct `.prp` paths / 10 distinct IDs** (11 (Name,ID) pairs; ID 32 shared by `grass_moderate_02` and `flowers_jungle_04`); Coverages min 16 max 255 mean 158.68 value 255 ×253; 254 distinct rotation bytes; all three arrays equal per record. Example record 0: ID 33 `grass_moderate_01.prp`, PositionsXZ (43.0,14.0), RotY 106, Coverage 39; 8-instance record tags `08 80 40` (64 B), `09 80 08`, `0A 80 08`.
- **Join to `prop_sets.xml`:** static `.tmc` GroundObjects **do not use** prop_sets selection: each record names its `.prp` directly (`0x141e91ed0` at `0x141ddf7f7`); `0x141ddf610` never calls `0x141eff7d0`/`0x141e038a0` nor reads GroundType/Probability/Min/MaxScaleFactor/thresholds. Shared `.prp` family: grass_moderate_01/02/04; `flowers_moderate_*`/`flowers_jungle_*` absent from prop_sets; grass_reed only under test_data path there. Record `ID` equals island material-set Type-1 `<ObjectFileName>` entry for that `.prp` (terra_01 IDs 32–39,41; south_america_01 15,22,27,32; ID 32 differs by set, FileName is explicit).
- **Consumer `0x141ddf610` (1982 B; only caller `0x141da6d90`):** resolves `.prp` (`0x141e91ed0`), per instance transforms xz by island matrix (`X=x·M44+z·M48+M4c`, `Z=x·M50+z·M54+M58`), Y from bilinear grid sample `0x141dd87c0` (`+0x270/+0x274` dims, −12 if `+0x278==0`; `island height` meaning Job 236 lead), alloc PropInstance `0x141e92ec0`, tests 3 hide grids at island +0x158/+0x178/+0x198, writes position +0x40 incl. quat.x +0x4c (`b44`), quat.y/z/w at +0x50 and scale.x=1 at +0x5c (`b4e`), **scale.y=Coverages[i]/255 at +0x60 and scale.z=1 at +0x64** (`b5f`), separate pair +0x70=(1,1) (`b69`), +0x78=0, palette row `TeaRand4(int(Z·8),int(X·8)) & 0xf` in bits 6..9 of flags +0x80; quaternion is transformed by `0x141deb230` at `0x141ddfaca` (four floats at v11+0x74..+0x80; input/output quat) before store (stored at +0x4c..+0x58). Yaw angle `h=ry·π/255`, quat `(0,−sin h,0,cos h)` = yaw `−(ry/255)·2π` (matrix identity/upright INFERRED). **Coverages/255 is written to `scale.y` (+0x60) and used by the shader for Y scale, wind, and alpha `saturate(1.5·scale.y)`** (prop_grass.fx:19 ENABLE_PROP_Y_SCALING with line 22 Y-positioning commented; separate pair +0x70=(1,1) is NOT the instance scale; old F3 scale +0x70=(1,1) wrong as instance scale).
- **Viewer gaps:** no `.tmc` FileDB/GroundObjects reader in `rust/files` or `.tmc` grass drawing in `rust/render`; `fields.rs::ground` has no ground-cover; `rust/files/src/small_plants.rs` exists and reads both games' `prop_sets.xml` tuft scatter (system B; 117 `0x1425c7080`/`0x14245f030`/`0x142463230`), but no 117 loose-blade (system A) generation/drawing in `rust/` (`fields.rs` lays field pieces only; `land.rs` omits vegetation; `looks.rs:776` only names prop_grass.fx in a unit test).

### Exe evidence rows (today; address · bytes | what code does | viewer use / finder)

| Address | What code does | Viewer use / finder |
|---|---|---|
| 117 `0x142425dd0` (671 B) | Reads one GrassMaterial tag→128-B record offsets above; calls from `0x142425820`@`0x142425b2c/c84` | not used; tag strings `ColorBase1@0x145584cf8`, `BladeHeight@0x145584d28`, `Density@0x145568748` |
| 117 `0x1424254c0` (303 B) | Prop entry reader, called by `0x1424255f0` at `0x1424257d1`: `FileName` `0x14543f820`→+0x00, `GroundType` `0x145584fd0`→+0x28, `Probability` `0x145448a10`→+0x4c, `MinScaleFactor`→+0x50, `MaxScaleFactor`→+0x54, `AdaptTerrainHeight` `0x145569d48`→+0x58, `Vegetate` `0x145584c78`→+0x59 | not used; tags; see `ANNO117-06-SHADERS.md:2204` |
| 117 `0x142425820` (1442 B) | PropSet reader: Name+0; 3 blocks from table `0x145586518` (Large/Medium/Small) via `0x1424255f0`; `"Grass"` string `0x1455846fc` at `0x142425a29`; prefills 128-B GrassMaterial defaults from 8 XMM constants (`0x1463254c0`, `0x146327290`, `0x146326690`, `0x146326680`, `0x146326e20/e10`, `0x146326760/750`) loads from `0x142425a69`, stores `0x142425aed..b10`; calls `0x142425dd0` at `0x142425b2c`/`0x142425c84`; GroundType string `0x142425b63`; groups by GT (`0x142437f30`, cap3 branch `0x142425c4a`) | not used; finder tags `Name`/`Grass`/`GroundType`, constants |
| 117 `0x142572cd0` (123 B)/`0x1425762c0` (104 B) | Quality glue: table `0x145599818` = `{0,1,2,3,3}`; clamps `min(q,5)`, stores env+0x7d0, recreates bushel map `0x142575af0` | not used; bytes/table |
| 117 `0x142576330` (1956 B) | Per terrain node: skip level >5 (`if (i[q[q[node]+0x10]+0x50] & 0x3c00000) >u 0x1400000 goto skip`, two-level pointer); matches prop-set name in env+0x7b0; (q4/q5 shader table allows levels up to 6 while this exe gate caps level at 5 — top-level discrepancy UNKNOWN/unreconciled); tile id via `0x142578180`; `level=(key>>22)&0xf`; **`PatchSize=i[island+0x1d0]<<level`** (`0x1425767d0/e2`); x=(key&0x7ff)·t9, y=((key>>11)&0x7ff)·t9; LOD=min(max(0,2·(f[node+0x64]−0.5)),1); packs via `0x1425626d0`; log `"Terrain node ... allocated tile"` | not used; finder log/call; `+0x1d0` writer/value UNKNOWN |
| 117 `0x1425626d0` (812 B) | Packs 16-B GrassPlacementDataPacked: Data1+4 = propset&0xff \| (level&0xf)<<8 \| flags<<12; Data2+8 = (int(f[+0xc]·5)&0x1f) \| (tileMapId&0x3ff)<<5; Position+0 = x&0x7ff \| (y&0x7ff)<<11 \| (size&0x3ff)<<22 | not used; bit masks; callers `0x142575f9c`/`0x142576837` |
| 117 `0x142576ae0` (1783 B)/`0x142501bb0` (1632 B) | Per-frame grass update/upload: gates, quality!=0, material table pack `w[material+0x60] \| ((GT&0x1f)<<16)` via `0x142425270`→protected `0x14a8c0ad0` (named only; `+0xB0` is the material-type name string), dispatch tech22 (`mov edx,16h` at `0x1425770d3`, call `0x1424e9790` at `0x1425770df`); render callback binds env+0x760/768/748/758/770/778, dispatch tech24 (`mov edx,18h` at `0x14250200a`, call `0x14250200f`) | not used; gates/offsets/calls |
| 117 `0x14245f030` (3756 B) | CPU scatter of prop_sets tufts: cap 383; material→GT skip g==1; 4-round TEA hash (first mixed input `int(z*100)`, added input `int(x*100)`; 4 iterations, keys `0xa341316c/0xc8013ea4/0xad90777d/0x7e95761e` each ×4, delta `0x9e3779b9` ×8, same shape as 1800 `TeaRand4`; not the 5-loop shader `TeaRand5Rounds`); H%100 cumulative prop choice; gate 0.33 via `0x142463230`; butterfly on Flowers threshold 0.009 | not used; hash/gate/butterfly string `0x1455885f0`; callers `0x1424582aa`/`0x14245ee1f` |
| 117 `0x14245d28f` (bytes in 807-B func) | Action filter `76 0a 2c 07 3c 01 0f 87 02 01 00 00`: visibility accepts raw 0/1/7/8 only; all others incl. 4 flagged out (HIDE/SHOW/BLOCK/UNBLOCK and tree=4 names are Job 205 leads) | not used; bytes/caller `0x142459b3c` |
| 1800 `0x141e0ed00` (353 B) | GroundObjects chunk reader: `"GroundObjects"@0x145201db8`, vector stride 0x70 via `imul rbx,rsi,70h`@`0x141e0edb1`, calls `0x141e1fbe0` | not used; tag/call; caller `0x141ddecd0`@`0x141ddf369` |
| 1800 `0x141e1fbe0` (122 B)/`0x141dea000` (1805 B) | Record reader: ID tag `0x14506f2d8` default -1 (`0x141dea044`); FileName `0x145050f88` (`0x141dea080`); PositionsXZ `0x145202068`→`0x140a76b90`; RotationsY `0x145202058`→`0x1400b17a0`; Coverages `0x145202048`→`0x1400b17a0` (`0x141dea57e`) | not used; tag strings/calls; short |
| 1800 `0x141ddf610` (1982 B) | Static consumer: record stride 112 (`0x141ddf7a5`); `.prp` resolve `0x141e91ed0`@`0x141ddf7f7`; min 3 arrays `0x141ddf83d`; matrix pos, height `0x141dd87c0`@`0x141ddfb1b`; yaw arg `byte/255·π` (`0x141ddfa18`); cov=byte/255 (`0x141ddfae2`); pos/quat.x +0x40/+0x4c (`b44`), quat.y/z/w at +0x50 and scale.x=1 at +0x5c (`b4e`), scale.y=cov and scale.z=1 at +0x60/+0x64 (`b5f`), pair +0x70=1,1 (`b69`), +0x78=0 (`b6f`), palette bits 6..9 of +0x80 (`cbc`); matrix quaternion rotation `0x141deb230`@`0x141ddfaca`; 3 hide grids `0x141ddf8c6/920/97a` | not used; finder constants `0x14550dc44` 2π, `0x14550dc80` 8, `0x14550de68` 255, `0x14550f640` (1,1,1,1), calls |
| 1800 `0x141deb230` (308 B; called `0x141ddfaca`, also `0x141eff598`/`0x141eff668`) | Quaternion-by-matrix product/rotation: reads four matrix floats at arg1+0x44/0x48/0x4c/0x50 (at the `0x141ddfaca` call arg1=v11+0x30 → v11+0x74/0x78/0x7c/0x80, not the XZ-transform offsets v11+0x44..0x58) and input quat arg3[0..0xc], writes output quat arg2[0..0xc]; rotates the stored yaw quaternion; pure `(0,−sin h,0,cos h)` holds when those floats are identity/upright (INFERRED) | not used; finder 4-float quat-matrix product formula, call site |
| 1800 `0x141e91ed0` (1665 B)/`0x141e92ec0` (369 B)/`0x141dd87c0` (575 B) | Resolve/queue `.prp`/`.brp` by path from CPropManager `[0x1462bc738]`; pool alloc PropInstance 0x98 B + mesh +0x30; bilinear grid sample of 4 corners (`0x141dd88e7`), dims `+0x270/+0x274`, returns −12 if `+0x278==0` (`island height` meaning Job 236 lead; called `0x141ddfb1b`) | not used; strings `.prp`/`.brp`, callers `0x141ddf9d1`/`0x141f0366d` |
| 1800 `0x141f02fa0` (2933 B) | Runtime scatter CPU consumer (separate path): cap 383; hash; cumulative probability; scale `(1, lerp(Min,Max,t), 1)`; writes same scale offsets +0x5c/+0x60/+0x64 (`0x141f037c4/37ca`), palette bits (`0x141f03826`) | not used; separate from `.tmc`; finder 4-round hash keys/delta, `0.330000013` at `0x141f0365d`, alloc `0x141e92ec0` at `0x141f0366d`, callers `0x141efd645`/`0x141f02e58` |
| Shipped `prop_grass.fx` (1031 B)/`prop_terrain_object.fxh` | `prop_grass.fx:19 #define ENABLE_PROP_Y_SCALING`; `:16 ENABLE_PROP_WIND_MOVEMENT`; Y-positioning define commented (`:22`); `prop_terrain_object.fxh:296 float3 objectScale=data2.xyz`, `:320 float3 positionWS=RotateWithQuaternion(input.PositionOS*objectScale,objectRotation)`, `:357 float windIntensity=objectScale.y*input.PositionOS.y` (active `#else` of FARM_FIELD_WIND), `:382 output.Alpha=saturate(objectScale.y*1.5)` | `looks.rs:776` only factor unit test; finder shader text |

### Formulas whole

1. **117 blades/tile (`shared_grass.fxh` + `0x142576330`):** `L_obj = i[settings+0x74]`; `q = min({0,1,2,3,3}[L_obj],5)`; `B={0,16,32,32,32,32}[q]`; `maxLevel={0,4,5,6,6,7}[q]`; `S(q,L)` tables above (0 if q=0); `PatchSize=b·2^L`, `b=i[island+0x1d0]` UNKNOWN; `bladesPerPatch=B²·S(q,L)` per visible grass-bearing bushel; **bladesPerTile = S(q,L)·(B/(b·2^L))²**. Numeric b=1: q3 L0..5 → 1024,1024,1024,512,192,64; q2 L0..4 → 1024,1024,1024,512,192; q1 → 256,256,256,128. `verticesPerBlade=max(minV[q],maxV[q]−4L)` (q3 L0..5: 13,9,5,5,5,5; q2 L0..4: 9,5,3,3,3; q1 L0..3: 7,3,3,3; q4 L0..5: 17,13,9,5,5,5; q5 L0..6: 21,17,13,9,5,5,5; minV/maxV {0,3,3,5,5,5}/{0,7,9,13,17,21}); fadeOut = `bladeID >= floor(S_next/4)`; `fadeOutScaling = fadeOut ? transition/5 : 1.0` (`generated_grass.fxh:352`) where transition discrete = `int(clamp(2·(f[node+0x64]−0.5),0,1)·5)` (`functions_grass.fxh:53-55`).
2. **117 blade placement/turn/scale (`vsGrass`):** fractal offset base4 L levels, `maxOffset0=PatchSize/B·0.5`, offsets `{(0,0),(1,1),(0,1),(1,0)}`, halve each level; `randOffset` radius `sqrt(randPosOffset)·BUSHEL_SPREAD`, BUSHEL_SPREAD 0.2 (q<5)/0.7 (q5), randPosOffset∈[0,0.20]; clump `cd=−sample(cClumpMap, pos.xz·0.23).rg`, add `cd·0.05`; `TeaRand5Rounds(uint2((bushelPosIS+bladeOffset)·B))` nibbles: dir∈[0,2π), posOffset∈[0,.2], rot, scale∈[-1,1], stiff∈[-1,1], color, width∈[-1,1], wind; yaw angle `clumpAngle + randRotation·2π·0.3 − 0.3π` (helper halves internally) lerped to viewAngle by `lodValue=saturate((camDist−12)/64)`; lean X-axis `bladeFlexibility·y·2π` where `bladeFlexibility = BladeFlexibility·(1+BFV·randStiffness)`; `scale=BladeHeight·(1+BHV·randScale)·(1+BuHV·randBushelHeight)·fadeOutScaling·lerp(1,rimScale,RimFadeFactor)·RemapClamp(clumpLen,−1,1,0.75,1.5)·(2·(max(vegetate,1−vegetate)−0.5))`; width `BladeWidth·(1+BWV·randWidth)/scale·pow(2,uint(lodValue))`; ribbon `y=max(0,1−floor((vertexID+1)/2)/floor(nVerts/2))`, `x=(1−y³)·width·0.5·(even?+1:−1)`, UV `(x/width+0.5,y)`. Numeric: ry=106 → yaw −2.61183 rad etc for 1800; for 117 q3 L5 b=1 64 blades/tile.
3. **117 visibility/decal:** hide grids 4 subtiles/tile y-flipped; `IsVisible` border 0.2; decal alpha threshold 0.2 (map&0x4000==0 && alpha<0.2 → set visible; alpha>0.2 → clear); command actions 0/1/7/8 only; marsh >0.5 override GT1=GT2=2, cov=3, flag 0x2000.
4. **1800 `.tmc` static instance (`0x141ddf610`):** `n=min(|PositionsXZ|/8,|RotationsY|,|Coverages|)`; `(x,z)=PositionsXZ[i]`; `X=x·M44+z·M48+M4c`, `Z=x·M50+z·M54+M58`, `Y=height(X,Z)`; `ry=RotationsY[i]`, `h=ry·π/255`, local quat `(0,−sin h,0,cos h)` (yaw `−(ry/255)·2π`, range `(−2π,0]`), then stored quat is transformed by `0x141deb230` at `0x141ddfaca` (four floats at v11+0x74..+0x80; identity/upright assumed — INFERRED; stored at +0x4c..+0x58); `s_y=Coverages[i]/255`∈[0,1]; scale `(1,s_y,1)`; palette `TeaRand4(⌊Z·8⌋,⌊X·8⌋)&0xf` bits 6..9 of +0x80; hide grids if `0<=int(X)<W,0<=int(Z)<H` and bit of `grid[int(Z)·S+(int(X)>>5)]>>(int(X)&31)` set; numeric record 0: ry=106→h=1.30592 rad, quat (0,−0.96512,0,0.26179), yaw −2.61183 rad, s_y=39/255=0.15294, shader alpha saturate(1.5·s_y)=0.22941.
5. **1800 join:** record FileName explicit `.prp` via `0x141e91ed0`; no prop_sets lookup; ID equals material-set Type-1 ObjectFileName (terra_01 32..39,41; south_america_01 15,22,27,32; same ID 32 different `.prp` per set); static and runtime scatter meet only in PropInstance layout (+0x40 pos, +0x4c quat, +0x5c/+0x60/+0x64 scale, +0x78 type/flags, +0x80 palette) and prop_grass.fx.
6. **1800 shader scale:** `objectScale=data2.xyz`; `prop_grass.fx` defines ENABLE_PROP_Y_SCALING (not Y-positioning): position multiplied by objectScale, wind `objectScale.y·PositionOS.y`, alpha `saturate(objectScale.y·1.5)` saturates at s_y≥2/3.

### Old-note marks placed (2026-12-31)

- `ANNO117-06-SHADERS.md:2025` (`bladeWidth ... * 2^Level // pow(2, Level)`): **WRONG, 2026-12-31:** today `generated_grass.fxh:371` uses `CalculateGrassBladeWidthFactor(lodValue)`; `functions_grass.fxh:294-297` `pow(2, level)` with float→uint lodValue (factor 1 for camDist<76 m, 2 at ≥76), not `2^Level`.
- `ANNO117-06-SHADERS.md:2249` (absent Glossiness/RimFadeFactor default 0): **WRONG, 2026-12-31:** `0x142425820` pre-fills GrassMaterial defaults (Glossiness 0.2, RimFadeFactor 1, etc.) before `0x142425dd0`; 12/49 materials rely on defaults.
- `rendering-and-materials.md` Job 248 front summary/evidence row/F3 (`Coverages/255` alpha/coverage, scale (1,1,1)/+0x70): **WRONG clarified 2026-12-31:** `+0x5c,+0x60,+0x64=(1, Coverages/255, 1)` (`0x141ddfb4e/b5f`); +0x60 is scale.y height; +0x70 pair separate (`0x141ddfb69`); confirmed checks' correction and prop_grass.fx usage.
- `ANNO1800-TERRAIN-MAP.md:1306-1310` `.tmc` GroundObjects record/consumer: **confirmed 2026-12-31** exact tags/offsets/0x70 layout/consumer; `ANNO1800-ISLAND-DATA-MAP.md:398` "coverage stored in scale.y": **partly confirmed but naming WRONG if read as alpha/coverage:** it is height (`Coverages/255`), scale.y.
- `docs/shared/fixes/ground-water-and-placement.md:525` "117 ships no PROPs": **WRONG if it means prop_sets.xml, 2026-12-31** (117 prop_sets.xml ships 273 `<Prop>`, 12 PropSets, 7 with `<Grass>`, 49 GrassMaterials, 55 Vegetate1; parser `0x1424254c0`); old note may have meant height-adaptation table only — refined not deleted.
- `ANNO117-06-SHADERS.md` Job 205 other points: **confirmed 2026-12-31** except blade width (line 2025) and GrassMaterial default struct (line 2249) — two systems, techniques 22-28, densities, tables/table bytes confirmed; BITS Job 201 is streets only, no grass; `ANNO1800-VEGETATION-MAP.md:33` static vs runtime confirmed (Job 248 mark there).

### Counts

- **PROVEN (18 + 6 = 24 items):** 261A: prop_sets.xml structure/counts/defaults (19 GT, 12 PropSets, 49 GrassMaterials, 273 Props, 7 Grass sets, 12 missing Gloss/Rim), exe rows `0x1424254c0`, `0x142425dd0`, `0x142425820`, `0x142572cd0`, `0x1425762c0`, `0x142576330`, `0x1425626d0`, `0x142576ae0`, `0x142501bb0`, `0x14245f030`, bytes `0x14245d28f`, tables/table bytes, shader formulas 1-6, `environment.fx` 22-28, `model_grass.fx`, grass cfgs/ShaderID21, `GenerateGrassOnDecal` counts. 261B: `.tmc` GroundObjects 0x70 record layout/tags/readers `0x141e0ed00`/`0x141e1fbe0`/`0x141dea000`, sample 357 records/1,418 instances counts/stats (11 `.prp`/10 IDs), material-set ID join terra_01/south_america_01, consumer `0x141ddf610` fields/scale/hash/hide grids/quat matrix `0x141deb230`, runtime scatter separate, shader scale.y.
- **INFERRED (10 items: 261A 7 + 261B 3):** 261A: butterfly condition hash, dispatch counts, decal render bitmap, cap3 branch, action names HIDE/SHOW/BLOCK/UNBLOCK (Job 205 lead), action 4 = tree (Job 205 lead), `island height` meaning of `0x141dd87c0` (Job 236 lead); 261B: +0x78 type 0 mapping, hide grids ownership, island matrix identity.
- **UNKNOWN (12 items: 261A 7 + 261B 5):** 261A: `i[island+0x1d0]` value/writer, link SessionSettings VegetationPropSetName→string, `0x142463230` body, decal +0x75 writer, DetailTemplateFileName consumer, HideGrassInRange consumer, protected bodies `0x14a8c0ad0`/`0x14a8bd080`/`0x14a961370`/`0x14a9c0d30`/`0x14a4d8b30`/`0x14af8edb0`/others; 261B: `.tmc` GroundObjects writer `0x141e162e0`, `.prp` resolver body, +0x70/+0x80 meaning beyond palette, level0/1 pages, full 1,456 census.
- **NOT FOUND (7 items: 261A 4 + 261B 3):** 261A tags `GroundGrass`/`GrassFeature`/`ScatterGrass`/`GeneratedGrass`; 261B any prop_sets lookup call from static `.tmc` path; `flowers_moderate`/`jungle` in 1800 prop_sets; `.tmc` reader in rust.
- **Not read:** 117 ≥`0x1478ed000`; 1800 only 10 `.tmc` pages sampled; no game/viewer run. (`functions.fxh` re-extracted by verifier 2026-12-31, 95,829 B, 2,595 lines: `TeaRand5Rounds` lines 1064-1077 confirms 5-round GPU TEA; `prop_visibility.fx`/`prop_generate.fx`/`functions_prop.fxh` also extracted then; 117 `0x142576ae0` material offsets and 1800 `0x141deb230` four-float scope verified again by second exe verifier 2026-12-31.)



## Job 280 — Anno 117: the model viewer's camera (`CameraConfig`, `.portraitcam`) and light (`PortraitLightSetup`) (subagents exe/ship/refute + parent 2026-12-31)

Scope: Anno 117 only; installed `Anno117.exe` (`anno_research 117 about/short/code/callers/refs/run/bytes/pattern`), shipped files `assets.xml`, `modelviewer.portraitcam` (224 B), `ambientsettings/*.xml`, portrait scene cfgs extracted read-only; every address ≥`0x1478ed000` marked **(protected part)**; no game/viewer run.

### Short answers

- **CameraConfig fields are plain units; model viewer is an orbit camera around the model's placed bounding-box centre** at `distance = halfLargestExtent / tan(FoV/2) + DistanceMargin`, FoV from `modelviewer.portraitcam` (0.2253987 rad). `.portraitcam` has `FoV` + `ViewDescription` (From/At/Up/Roll/Direction) of which the orbit camera keeps only `Roll`; **StartingYaw/StartingPitch decide opening view, not the file's From/At**. `PortraitLightSetup` selects an `AmbientArea` document by name (`UI Modelviewer` → `ui_modelviewer.xml`) and optionally spawns its `AmbientObject` scene cfg (lights) into render-target scene world; low-quality fallback name is taken when the graphics quality byte is `< 2`; for the **portrait** path that also omits the scene cfg and forces UseCameraBoundLight off (modelviewer path never reads AmbientObject; it only swaps name).
- **Shipped:** `UIConfigModelviewer` assets 1 (38158 "UI Config Modelviewer", assets.xml 1481662–1481685; template 1); CameraConfig elements 2 (38158 and 467 GamepadConfig different struct); LightConfig 1 (38158→128002); DefaultCamera 1 (38158→`data/base/config/portraitcam/modelviewer.portraitcam`); `.portraitcam` files 29×224 B + 2 `.portraitcamleft/right` 132 B each; `PortraitLightSetup` assets 35 (34 with AmbientObject + LowQualityAmbientName, 1 = 128002 with AmbientName only); `UseCameraBoundLight` no asset sets (0); `ambientsettings/*.xml` 101 files, all 35 AmbientName + 34 LowQualityAmbientName match shipped `<Name>` (0 missing); `graphics/portrait/hdri/` 140 files (38 cfg/bfg/ifo, 11 hdr/dds, 2 extensionless; 34 cfg referenced as AmbientObject, 4 unreferenced); no other modelviewer-named asset/template. Asset 38158 data: `DefaultCamera data/base/config/portraitcam/modelviewer.portraitcam`, `LightConfig 128002`, CameraConfig StartingYaw −40, StartingPitch 160, MinimumPitch 180, MaximumPitch 120, DistanceMargin 10, MouseSpeed 0.5, ControllerSpeed 4, EnableAutoRotation 1, AutoRotationSpeedYaw −0.5. Other PortraitLightSetup e.g. 80530 Portrait Light Candle: AmbientName "Portrait Light Candle", AmbientObject `data/base/graphics/portrait/hdri/portrait_light_candle_scene.cfg`, LowQualityAmbientName "Portrait Light Candle Fallback".
- **(a) Who uses each CameraConfig field (117):** Reader **`0x14bb2ce70` (protected part, 364 B)** reads nine tags with generic XML readers (`0x14042e8e0` float, `0x140400350` bool) into default-initialised struct from `0x14bb2e1e0` **(protected part)**: `+0x00 StartingYaw, +0x04 StartingPitch, +0x08 MinimumPitch, +0x0c MaximumPitch, +0x10 DistanceMargin, +0x14 MouseSpeed, +0x18 ControllerSpeed, +0x1c EnableAutoRotation (u8), +0x20 AutoRotationSpeedYaw` (tag strings `StartingYaw@0x145664e88`, `StartingPitch@0x145664e60`, `MinimumPitch@0x145664e70`, `MaximumPitch@0x145664a68`, `DistanceMargin@0x145664a78`, `MouseSpeed@0x145664a48`, `ControllerSpeed@0x145664a58`, `EnableAutoRotation@0x145664a18`, `AutoRotationSpeedYaw@0x145664a30`; entry bytes `48 89 5C 24 08 48 89 7C 24 10 55`). `UIConfigModelviewer` reader **`0x14bb343b0` (protected part, 407 B)** reads DefaultCamera (+0x10 string), LightConfig (+0x18 int), then if CameraConfig tag present calls `0x14bb2ce70` on `arg1+0x1c` (`call E8 B6 9A D6 F6` at `0x14bb344e5`), else copies default struct (`0x14bb2e1e0` returns `0x1474bbbb8`, in BSS; no writer found; likely zero INFERRED) into +0x1c..+0x3c (`8B 0A ... 89 4F 1C` at `0x14bb3447f`); registered asset reader table `0x14289e360` (slot of `0x145667e60`), wrapper `0x14289dfa0`/`0x14bb31fd0`. Runtime component (obfuscated RTTI tag `0x146d716f0`): `0x140b58780` (readable, per viewer entry from `0x140b47dc0` while `b[r14+8]==0`) copies yaw→+8, pitch→+0xc, MinimumPitch→+0x10, MaximumPitch→+0x14, DistanceMargin→+0x1c, MouseSpeed→+0x2c, ControllerSpeed→+0x30, EnableAutoRotation→+0x40, AutoRotationSpeedYaw→+0x44; `+0x18` fit distance, `+0x20/+0x24/+0x28` centre, `+0x34` drag flag, `+0x38` last cursor xy, `+0x48` `.portraitcam` holder (`+8` view struct, `+0x10` FoV struct, FoV at `*q[+0x10]+4`). Per-frame update `0x140b47dc0` (readable 373 B, vtable `0x1454cef98` slot 6): first init, refit flag, input, stop auto-rotation on input, add AutoRotationSpeedYaw, recompute camera; invocation chain `0x142de1c80` UI frame job → UiCore slot5 `0x140a64320` → each manager slot6 → `0x140b47dc0`. **Field rules:** StartingYaw initial r7+0x08 degrees; StartingPitch r7+0x0c degrees; MinimumPitch upper numeric bound of pitch clamp r7+0x10; MaximumPitch lower numeric bound r7+0x14 → allowed pitch `[MaximumPitch, MinimumPitch] = [120°,180°]`; DistanceMargin r7+0x1c added after FoV fit term (metres); MouseSpeed r7+0x2c degrees per mouse pixel: `dyaw=Δx·MouseSpeed`, `dpitch=−Δy·MouseSpeed` (cursor delta px); ControllerSpeed r7+0x30: `dyaw=axisX·ControllerSpeed`, `dpitch=axisY·ControllerSpeed` per update no dt; EnableAutoRotation r7+0x40 byte gates auto term; AutoRotationSpeedYaw r7+0x44 degrees added to yaw **per update call** while enabled (no dt in code; **refute correction**: not "per second"; per second = −0.5 × UI update rate, exact rate UNCHECKED; ~−30°/s at 60 fps INFERRED). No other reader/consumer of these tags found (`about` lists only reader).
- **(a) Input+pitch clamp `0x140be9370` (338 B):** gamepad axes×ControllerSpeed or cursor delta×MouseSpeed, pitch clamp `[MaximumPitch, MinimumPitch]` (`0x140be945d`, `0x140be9467`, `0x140be9476`, `0x140be9480`, `0x140be943E`); auto-rotation cleared on surviving input.
- **(a) Camera fit `0x140b58ac0` (441 B) + `0x140b5a6a0` (1028 B):** `0x140b58c80` collects model placements; `0x140b5a6a0` unions cached model bounds (`+0xc1c..+0xc24`, place stride 0x40, flag `b[place+0xc]`; no model → ±3.40282347e38 sentinel); `Extent = max(|maxx−minx|, |maxy−miny|, |maxz−minz|)` (`0x140b58b81..bc5`), centre `((min+max)/2)` stored `r7+0x20/+0x24/+0x28` (`0x140b58bee..c18`), `halfSize=0.5·Extent` (`0x140b58bd1`), `FoV=f[q[q[r7+0x48]+0x10]+4]` default 0.79 rad, `tanHalf=tanf(0.5·FoV)` (`0x1451ddac0` MSVC tanf); **`distance = (0.5·Extent)/tan(0.5·FoV) + DistanceMargin`** (`vdivss` `0x140b58be0`, `vaddss [rbx+1Ch]` `0x140b58be4`, store `0x140b58be9`); for modelviewer.portraitcam FoV=0.2253987 rad → 0.5·FoV=0.11269935, tan=0.11317891, 1/tan=8.83557 → `distance = 8.83557·halfMaxExtent + 10`. Calls `0x140be8e60(r7)`; saved yaw restored then overwritten by StartingYaw in `0x140b58780`.
- **(a) Camera placement `0x140be8e60` (548 B):** `Y=π·yaw/180`, `P=π·pitch/180` (`0x140be8e77/8e90/8e98`); `cP=cosf(P)` (`0x1451dcec0`), `sY=sinf(Y)` (`0x1451dd3c0`), `sP=sinf(P)`, `cY=cosf(Y)`; `v=normalize(sY·cP, sP, cY·cP)` (normalized even unit); **`eye = centre + dist·v`, `target = centre`, `up = (0,1,0)`** (`0x140be8f4b/7a/80/84/8d/91/96`); view struct copied from base `q[q[r7+0x48]+8]` Roll at +0x24 kept; `dir=normalize(target−eye)` stored +0x28..+0x30; call `0x142423400` at `0x140be9050` → `0x14a8b25e0` **(protected part, 258 B)** copies eye/target/up/dir into view struct (`0x14a8b26b8` dir). **Units/zero worked:** degrees; yaw zero = +Z (`eye=centre+dist·(0,0,1)` at pitch 0), positive yaw moves +Z→+X; pitch zero = +Y (straight above); shipped range [120,180] = elevation above horizontal `180−pitch = 60°..0°`, cos(pitch)<0 → effective azimuth `yaw+180°`; StartingYaw −40, StartingPitch 160: Y=−0.698132, P=2.792527, `v=(0.604023,0.342020,−0.719846)`, eye on +X,+Y,−Z side, 20° above horizon, effective azimuth 140°, distance above.
- **(b) `.portraitcam` and CameraConfig relation:** FileDB document (payload records `u32 payloadSize,u32 tagId`, payload padded 8 B; tail dictionary tag ids→names). `modelviewer.portraitcam` 224 B: `FoV` id 0x8001 float `0x3E66CEE9` = 0.2253987 rad (12.9144°); `ViewDescription` component 0x0002: `From` 0x8002 vec3 (7.934,−2.929,−27.589), `At` 0x8003 (7.675,−2.760,−26.638), `Up` 0x8004 (0,1,−0), `Direction` 0x8005 (−0.2589,0.170,0.951=normalized At−From); dictionary at 0xA6 lists ids [0x8001,0x8002,0x8004,0x8003,0x8005] names FoV,From,Up,At,Direction; component 0x0002 maps ViewDescription; all 29 `.portraitcam` 224 B same layout FoV between 0.07363 (explainerpopup) and 0.39352 (powerstruggleleft) default.portraitcam 0.17500, modelviewer 0.22540. **Parser `0x14a8b5e80` (protected part, 187 B):** `0x14a8b5e95 vmovss xmm3,[0x146323bdc]=0.79` default; key FoV `{hash 0x337E53DC,len3,"FoV"@0x145584f98}` (`0x14a8b5ea8`), calls `0x1403f8090(context,key,*q[arg1+0x10]+4,0.79)` at `0x14a8b5edd`; key ViewDescription `@0x145584f88` hash `[0x153a94b30]+0xC26983E6`, calls `0x142436a80(context,key,q[arg1+8])` at `0x14a8b5f2b` (open component `0x140427d80`, close `0x1403f6b00`, parses `0x1424446c0` at `0x142436adb/b67`). Component parser `0x1424446c0` (468 B): From hash 0x18743595 len4 vec3 +0x00; At 0x56D563A8 len2 vec3 +0x0c; Up 0x42F35940 len2 vec3 +0x18; Roll 0x972B893E len4 float default 0 +0x24; Direction 0x61FEFC0A len9 vec3 +0x28. Loader/saver `0x142423500` (845 B) creates FileDB context `0x1403f9e20`, verifies stream `0x1481944a0`, calls parser `0x1424235ff`; wrapper `0x140be97d0` (9 B, table slot 3) → `0x142423500(q[arg1+0x48],arg2)`; saver `0x142423850` via `0x140be97c0`. Modelviewer usage `0x140b58780` gets DefaultCamera string, copies to std::string at `0x140b58977` (`0x140b5e440`→`0x1493d0880`), calls `q[t1+0x20].vt3(q[t1+0x20],std::string)` at `0x140b5898b` where `t1=q[q[widget]+0x60]` render-target scene component (`t1+0x14` scene id); body of vt3 resource load NOT decoded (INFERRED loads modelviewer.portraitcam into camera view holder). **Together:** CameraConfig not from .portraitcam; .portraitcam supplies FoV used for fit + initial ViewDescription; every `0x140be8e60` overwrites eye/From,target/At,up,direction from yaw,pitch,fit,centre; Roll copied from base unchanged; so only Roll survives after first update (whether renderer uses Roll UNKNOWN).
- **(c) PortraitLightSetup → light:** Asset 38158 LightConfig 128002; asset 128002 ModelViewer Light has only `<AmbientName>UI Modelviewer</AmbientName>` (no AmbientObject/LowQualityAmbientName; UseCameraBoundLight default 0). Reader `0x142774920` (369 B readable, table `0x14564a900`): `+0x10 AmbientName`, `+0x18 AmbientObject`, `+0x20 UseCameraBoundLight` u8 default 0, `+0x28 LowQualityAmbientName`; getter `0x142a05110`. **[Job 293, confirmed 2026-12-31: reader offsets/table confirmed; getter `0x142a05110` = property 543 lookup (portrait/preload), modelviewer actually calls `0x142a10a10` property 691 (same layout); protected `0x149300c60` copies 2720 B AmbientArea doc, low-quality condition confirmed; portrait path drops AmbientObject and forces UseCameraBoundLight=0; protected bodies 0x149301570/0x1493088d0/0x14930c5b0 still UNCHECKED]** Shipped `data/base/config/engine/ambientsettings/ui_modelviewer.xml` line1 `<AmbientArea><Name>UI Modelviewer</>` with StaticLightDir 1, UseAtmosphere 0, SunDirection, LightColor, MoonDirection, EnvironmentMapRotation, AmbientLightFactor 1.478383, Exposure 1.804184, ToneMapping*, water/atmosphere fields; name resolution copies whole **2720-byte AmbientArea document** into render-target scene per-scene record: ambient controller class `0x1492e2d30` **(protected part, 703 B)** vtables `0x1454cf870`/`+8 0x1454cfa08`, global `0x14746ee30=controller+8`, alloc RenderTargetSceneCreate at +0xa0; **`0x149300c60` (protected part, 209 B)** slot8 (+0x40) of `0x1454cfa08` called `vt8(controller, sceneId, std::string& name)`: `rbx=q[q[0x14746ee28]+0xa0]` registry; `0x1493dc0a0(controller+0xe0,&out,&sceneId)` **(protected part, 721 B)** unordered_map keyed 4-byte sceneId returns/creates per-scene record (new 2744 B, default AmbientArea at +0x14 via `0x14a3bded0` **(protected part)**); `0x142438870(registry+0x40,&node,nameString)` (155 B std::map lower_bound `0x1403afe70` string compare) looks up AmbientArea by **Name**; if found `q[node+0x40]!=0` → doc pointer else default `0x14a3bded0(&tmp)`; `memcpy(record+0x14,doc,0xAA0)` at `0x149300d13` call `0x1451e6510` (0xAA0=2720 from `[0x14dfa1f50]^0x49DB23E8`); bytes `89 54 24 10 49 89 E3 56 48 81 EC D0 0A 00 00`, `44 8B 05 48 12 CA 04`, `41 81 F0 E8 23 DB 49`, `E8 F8 57 EE FB`. **Low quality condition in both `0x140b58780` (modelviewer `0x140b5880a..3a`) and `0x140be3530` (portrait `0x140be3582..b0`):** `low := ([0x14746ec58]!=0) && ([0x14746ec58]!=8) && (u8[[0x1472e6638] + i[[0x1472e6638]+0x44]*0x1C + 0x49] < 2)` (byte compare `80 7C 11 49 02` + `jb`; `0x1472e6638` active graphics preset object, `0x14746ec58` active settings/profile); if low → name = LowQualityAmbientName (data +0x28; in portrait also requires non-empty), else AmbientName (+0x10). `0x140bd1e60` (1210 B) walks all PortraitLightSetup assets and collects both names into sorted tree `0x1403e4680`. **Modelviewer consumer `0x140b58780`:** selects name, copies to std::string (`0x140395b20` at `0x140b588a7`), calls vt8 ambient controller `(sceneId=i[t1+0x14], name)` at `0x140b588ec FF 50 40`; calls vt9 (+0x48) with sceneId and `b[data+0x20]` UseCameraBoundLight at `0x140b58968 FF 50 48`; **does NOT read AmbientObject**; asset 128002 only AmbientName "UI Modelviewer" applied + UseCameraBoundLight 0. **Portrait consumer `0x140be3530` (1016 B readable, called `0x140be3930` at `0x140be3a7f`, PortraitConfig 38159):** name selection, normal AmbientName/LowQualityAmbientName, if AmbientObject string non-empty and not low spawns scene `.cfg` (via slot 11 `0x1493088d0` **(protected part)** / `0x1422d1a50`; removes old handle slot 12 `0x14930c5b0` **(protected part)**), in low quality drops AmbientObject and forces UseCameraBoundLight 0 (refute nuance: low-quality "drops scene + forces UseCameraBoundLight off" true only for portrait path; modelviewer never reads AmbientObject and always passes its UseCameraBoundLight byte, low only swaps name, empty string for 128002 → what vt8 does with "" not followed). `0x1446315e0` helper loads/replaces AmbientObject string (vt12 `[rax+0x60]`, vt11 `[rax+0x58]` at `0x144631629/68a`). Ambient controller vtables slots 8/9/11/12 listed. UseCameraBoundLight effect body slot9 `0x149301570` **(protected part, obfuscated)** **UNKNOWN**; slot12 body obfuscated `0x149308a48` **UNKNOWN**.
- **Refute corrections:** (1) auto rotation has no clock/dt: `0x140b47dc0` adds −0.5° yaw **once per call** (`0x140b47ec1..ecb`); "per second" WRONG as stated; rate = −0.5×UI update rate, exact cadence UNCHECKED (~−30°/s at 60 fps INFERRED); (2) low-quality headline nuance above; (3) FoV radians confirmed; From/At/Up/Direction not used for opening view, only FoV used + Roll kept (0 default); shipped data confirmed; default CameraConfig values at `0x1474bbbb8` in BSS likely zero INFERRED; UseCameraBoundLight effect, DefaultCamera string→.portraitcam vt3 body link, UI cadence, `0x140bd1e60` preload detail, saver wrapper UNCHECKED.
- **Address/evidence table** (full in job280_exe answer): `0x14bb2ce70` (P) CameraConfig reader; `0x14bb343b0` (P) UIConfigModelviewer reader; `0x14bb2e1e0` (P) default accessor; `0x14289e360` wrapper; `0x142774920` PortraitLightSetup reader; `0x142a10a10`/`0x142a05110` data getters; `0x140b58780` modelviewer init; `0x140b47dc0` per-update tick; `0x140be9370` rotation input; `0x140b58ac0` fit; `0x140b5a6a0` placed model AABB; `0x140b58c80` placements; `0x140be8e60` orbit camera; `0x1451dcec0/0x1451dd3c0/0x1451ddac0` cosf/sinf/tanf; `0x14a8b25e0` (P) view upload; `0x14a8b5e80` (P) .portraitcam parser; `0x142436a80` FileDB component open/read; `0x1424446c0` ViewDescription parser; `0x142423500` loader/saver; `0x140be97d0/97c0` thunks; `0x1454cf98` UI manager vtable slot6; `0x1454cfa08` ambient controller vtable; `0x1492e2d30/0x149300c60/0x1493dc0a0/0x14a3bded0/0x149301570/0x1493088d0/0x14930c5b0` (P) ambient; `0x142438870` registry name lookup; `0x1451e6510` memcpy; `0x1446315e0` AmbientObject glue; `0x140be3530/0x140be3930/0x140bd1e60` portrait/preload.
- **Gaps/UNKNOWN:** UseCameraBoundLight effect (slot 9 protected obfuscated); slot 12 AmbientObject removal body; renderer use of Roll; `q[t1+0x20].vt3` resource load body; downstream render use of copied AmbientArea record; exact UI update cadence; default CameraConfig values likely zero; `UseCameraBoundLight` shipped 0.

## Job 293 — Both games: which light a portrait gets (2026-12-31; five helpers + parent merged)

Question: our viewer now shows portraits with the game's own camera, but the light is our daylight. Job 293 asks (a) 1800 shipped files: what a `PortraitCameraAmbientConfig` entry holds, which entries name an ambient, what a portrait gets whose entry names none; (b) 1800 exe: reader, ambient lookup/apply (sun direction, colours, cube map), FoV of `.portraitcam` through `0x141c6d430`; (c) 117 shipped: where `DefaultLightSetup`/`OverwriteLightSetup`/`NightLightSetup`/`IncidentLightSetups` stand, fallback rule, 35 setups by usage; (d) 117 exe: what happens to AmbientName/AmbientObject at portrait show, where lights go, when LowQualityAmbientName taken; (e) refute. The two games' tags are disjoint (1800 has none of 117's light tags; 117 has none of 1800's portrait camera tags).

### Short result

- **1800 (a):** an entry has `AmbientName` (String), `CamFile` (FileName), `CamFileConsole` (FileName, consoles; description "CamFile is used if this field is empty"). Shipped `assets.xml`: 44 assets / 136 entries: **127 CamFile-only, 9 AmbientName-only (asset 116746 "Unknown_Silhouette", 9 menu entries all `Portrait Light silhouette`), 0 both, 0 CamFileConsole**. An entry naming no ambient inherits default **`"Portrait Light "` (with trailing space)** from `properties.xml:11088-11091` `DefaultContainerValues > Portrait > PortraitCameraAmbientConfig > AmbientName`; shipped ambient file `data/config/engine/ambientsettings/local/portrait_light_.xml` (data0.rda, 2,666 B, `<AmbientArea><Name>Portrait Light </>`). 9 entries name ambient -> file `portrait_light_silhouette.xml` (data13.rda, 2,800 B). Hannah portraits 1000129 (asset 628482) and 102480 (628522): same Portrait fields, VideoLeft `hannah.portraitcamleft`, VideoRight `hannah.portraitcamright`, **no AmbientName -> default `"Portrait Light "`**; only their object cfg differs (advisor_01.cfg vs campaign_portrait_12.cfg). Lead "each entry with a CamFile" WRONG for the 9 silhouette entries.
- **1800 (b):** reader `0x142334c70`; block 0x3b8 B (alloc 952 at `0x1423353b3`): `+0x24` PortraitName i32, `+0x28` PortraitColor i32, `+0x30` 2 VideoPresentation entries stride 16 (AmbientName+0, CamFile+8; reader `0x1423340c0`), `+0x50` 36 PortraitCameraAmbientConfig entries stride 24 (AmbientName+0, CamFile+8, CamFileConsole+0x10; reader `0x142334210`), `+0x3b0` IsFemale; names qword table `0x1452c4a00` in **datasets.xml item order** (not Ids); loop 0..35 at 0x142335180..255. Defaults slot `0x142334940` copies all 36 entries from the inherited parent/default object first; asset reader overwrites only present tags -> no special code path for missing ambient. Default template reader `0x1423343f0` (called from `0x141ff4d70` at `0x141ff89f0`, properties defaults loader `0x142037d10` using "DefaultContainerValues" 0x1452b0248 / "DefaultValues" 0x1452b0218) fills `0x1423342f0` (+0 AmbientName, +8 CamFile, +0x10 CamFileConsole). `PortraitMenuType` dataset id 1781 has 36 items (VideoLeft, VideoRight, Residence, CharacterNotification, DiplomacyLeft, DiplomacyRight, ExpeditionEvent, ExpeditionOverview, QuestBook, NewsPaper, CampaignNewsPaper, VisitorHarbor, Attractiveness, Kontor, CreateGame, MilitaryResultLeft, MilitaryResultRight, MonumentEvent, Lobby, QuickLobby, CommuterHarbour, Production, Trader, ProfileSelection, ProfileCreation, RewardChest, Mausoleum, ActiveTrade, Foreign, NewspaperSpecialEdition, IslandBar, Monument, Decision, ResearchCentre, Dockland, GrandGallery). **Show-time consumer of the Portrait entry's AmbientName is NOT FOUND in readable code** (only obfuscated region hits UNKNOWN).
- **1800 ambient lookup/apply (proven chain):** `0x14f994810(ambientManager, name)` exact map search in tree `q[+0x30]` returns local ambient block `q[node+0x40]` (wrapper `0x141dfc8e0`); callers: message handler `0x140230000` (name at msg+0x18, copies 4024-B block, posts opcode 254 AMBIENT_SET_AREA -> render handler `0x141c683c0` copies 4024 B at 0x141c6840f, links graph set 0x141e4ce10, clamps RadiusInner<=RadiusOuter at 0x141c68436..38), interface wrapper `0x1423c3810` (table `0x1452fc580` slot0), scene loader `0x14f7273b0`. Ambient doc reader `0x141c70b20`: GlobalName, TimeEnabled +0x88, variances, EnvironmentRotation +0x6d0, cube paths SpecularCubePath0/1/2 + DiffuseCubePath0/1/2, LightDirection +0x6f8, CamYRotOffset +0x704. Per-frame consumer `0x141e79570` (sky slot8 `0x141e78ed0`): directions from LightDirection; colours `pow(v,2.2)` for ambient (+0x38..40) and diffuse (+0x28..30), GlowBrightness/NightGlowBrightness pow 2.2; `cMtxEnvironmentRotation` angle `atan2(L+0xb0, L+0xb8) + EnvironmentRotation*2π` (atan2 0x14499a608, 6.28318548 0x14550dc44), rows `(c,0,-s,0),(0,1,0,0),(s,0,c,0),(0,0,0,1)`; six cube binds selected by day value `t=A+0x4d08-0.5`: t+t>0 -> spec cube0 `+0x2a8` & diffuse cube0 `+0x2c0`, else spec cube2 `+0x2b8` & diffuse cube2 `+0x2d0`, slots +0x88/+0x90/+0x98/+0xa0/+0xa8; cube mip `L+0x13c = round(log2(u16[slot+0xac]/log2(2)))`. (Show-time link from Portrait entry to this chain still UNKNOWN.)
- **1800 FoV (proven, window lead confirmed):** `.portraitcam` FileDB parser `0x141e01fe0` (loader `0x144227240` at 0x1442272c6) writes `FoV` into projection block `+4` default **0.79 rad**; generic field reader `0x140099ae0` type 8 = qword × 1/4096 fixed point, converts to degrees only when sibling `Direction` exists without `LastDirLogic` — FoV has none. Hannah files 132 B each: left FoV **0.35539865 rad** (20.36°), right **0.39539862 rad** (22.65°); ViewDescription From/At/Up/Direction as listed in helper. Projection builder `0x141c6d430` (called camera Update `0x141c79ff0` at 0x141c7a1ae): perspective branch flag bit2 clear: `half=FoV*0.5`, `c=cos(half)/sin(half)=cot(half)`; row1 y = c, row0 x = c/aspect; near/far/depth from +8/+0xc/+0x18/+0x1c; ortho when bit2 set uses f[proj+0x14] (`x=2*aspect/orthoWidth`, `y=2/orthoWidth`). `run 0x141c6d430` Hannah left FoV 0.35539865, aspect 1.7777778 -> y=5.56812477=cot(FoV/2), x=3.13207006=y/aspect; control 0.7853982 aspect1 -> y=2.41421342. => **radians, vertical (top to bottom)**. Same radians/vertical convention for 117 `0x142308050`.
- **117 (c) shipped:** 35 `PortraitLightSetup` assets: 35 AmbientName, 34 AmbientObject, 34 LowQualityAmbientName, **0 UseCameraBoundLight** (default 0); 27 named at least once, 8 none (80522 Eerie, 80523 Hdri Neutral, 80524 Silhouette, 80529 Hidden, 80532 Red, 82425 Feud Declaration, 144681 Desease OM, 128002 ModelViewer Light used only by UIConfigModelviewer 38158). `PortraitLightSetupLeft` 1,764 (Decision 1,527; Sequence 192; GovernorRequestDynamicDecision 39; SequenceCharNotif 6), `PortraitLightSetupRight` 921 (Decision 681; Sequence 196; GovernorRequestDynamicDecision 38; SequenceCharNotif 6). `DefaultLightSetup` 8 (all Video assets `VideoSubtitle/DefaultLightSetup`: 144443×2, 144512, 144531, 144606, 144662, 144671, 79776), `OverwriteLightSetup` 11 (all Video 42174, Left 7/Right 4 = 144537), `NightLightSetup` 1 (PortraitConfig asset 38159 `DayNightConfig`, NightStartHour 22.2, NightEndHour 4.5, NightLightSetup 79776), `IncidentLightSetups` 1 (PortraitConfig 38159: Fire/Inferno 79772, Unrest/Rebellion 82380, Disease/Plague 82381; Tremors absent), `PreconfiguredLightSetups` 0. PortraitConfig 38159 `CameraAmbientConfig` has 29 entries matching 29 `PortraitMenuType` dataset items, **all 29 name a LightSetup** (e.g. VideoLeft/VideoRight 79682 Day, NarrativeSequenceLeft/Right + DiplomacySelected/PowerStruggle/SettleIsland 79689 Hdri, Residence/Production/Trader/Foreign/Lighthouse/CharacterNotification/DiplomacyComparison/PowerStruggleLeft/Right/QuestBook/MainTitle/HallOfFameReward 80531 Warm Cold, Monument 79688 Day Diffuse, WarDeclaration/MilitaryTakeover 79772 Fire, GameSetup/GameSetupOverviewPlayer/Rivals 80509 Warm Evening, ExplainerPopup/CampaignCharacterSelection/Reputation 79682 Day; full table in scratch/helper). Readers confirmed: `0x142a4ec30` = BackgroundConfig Left +0x74 / Right +0x78; `0x142b32840` = DecisionScreenConfig Left +0x4c / Right +0x50; `0x142bc2f80` VideoSubtitle Default +0x3c; `0x142bc2530` Video audio PortraitType Overwrite +0x14; `0x142772d10`/`620`/`740`/`8b0` PortraitConfig. Shipped fallback rule (data structure PROVEN, runtime precedence in (d)): screen-named Left/Right setup; video `OverwriteLightSetup` per side over `DefaultLightSetup`; otherwise `PortraitConfig/CameraAmbientConfig[PortraitMenuType].LightSetup`; global `NightLightSetup 79776` in 22.2–4.5; per-incident `IncidentLightSetups` (Fire/Inferno 79772, Unrest/Rebellion 82380, Disease/Plague 82381). Precedence screen vs night/incident UNKNOWN from data.
- **117 35 setups by usage** (GUID name: Left/Right/Default/Overwrite/Night/Incident/CamAmb = total): 79688 Day Diffuse 382/179/0/0/0/0/1=562; 79773 Rain 270/114/0/0/0/0/0=384; 79682 Day 263/99/0/0/0/0/5=367; 80531 Warm Cold 144/108/0/0/0/0/12=264; 80521 Direct Sun 132/77/0/0/0/0/0=209; 120102 Villa Interieur Night 112/90/0/0/0/0/0=202; 82380 Unrest 95/88/0/0/0/2/0=185; 79772 Fire 104/48/0/0/0/2/2=156; 137375 Warm Diffuse 74/27/0/0/0/0/0=101; 80509 Warm Evening 62/13/0/0/0/0/3=78; 185905 Pyramid 29/29/0/0/0/0/0=58; 109160 Diffuse Artificial 20/20/0/0/0/0/0=40; 82381 Desease 33/0/0/0/0/2/0=35; 109293 Mystery 17/11/0/0/0/0/0=28; 80717 Dancing Leaves 17/8/0/0/0/0/0=25; 144537 Movie 2 c 0/0/0/11/0/0/0=11; 79776 Night 3/3/1/0/1/0/0=8; 79689 Hdri 0/0/0/0/0/0/6=6; 80530 Candle 6/0/0/0/0/0/0=6; 137374 Mystery Right 0/6/0/0/0/0/0=6; 108250 Night Natural 1/1/0/0/0/0/0=2; 144443 Movie 4 0/0/2/0/0/0/0=2; 144512 Movie 2 0/0/1/0/0/0/0=1; 144531 Movie 1 0/0/1/0/0/0/0=1; 144606 Movie 3 0/0/1/0/0/0/0=1; 144662 Movie 6 0/0/1/0/0/0/0=1; 144671 Movie 7 0/0/1/0/0/0/0=1; 80522 Eerie 0; 80523 Hdri Neutral 0; 80524 Silhouette 0; 80529 Hidden 0; 80532 Red 0; 82425 Feud Declaration 0; 128002 ModelViewer Light 0; 144681 Desease OM 0. Total 2,740 refs.
- **117 (d):** reader `0x142774920` (table 0x14564a900): +0x10 AmbientName string (0x1427a0360), +0x18 AmbientObject string (0x14279fe40), +0x20 UseCameraBoundLight bool default 0 (0x140400350), +0x28 LowQualityAmbientName string (0x1427a0360). Getters: `0x142a05110` property 543 (portrait/preload), `0x142a10a10` property 691 (modelviewer actually calls this; nuance to Job 280 wording; same field layout). Portrait show function **`0x140be3930`** (869 B, per UI update from 0x140b3de00/de80/def0): type index 0..28; CameraFile `PortraitConfig+0xa0+type*16+8` loaded into render scene (+0x40 via 0x140b5e440/0x1493d0880; scene camera loader); **light setup id = `vt24(portrait)` (vtable+0xC0), if 0 fallback `PortraitConfig.CameraAmbientConfig[type].LightSetup`** at `r14+(type+10)*16`; calls **`0x140be3530(portrait, setupId)`**. Where vt24 obtains Left/Right/Default/Overwrite/Night/Incident id is NOT traced (UNKNOWN). Portrait's own scene from asset field 409 loaded separately via vt11 protected 0x1493088d0.
- **`0x140be3530` applies one PortraitLightSetup:** gets asset id -> `0x142a05110` data; low-quality predicate `low = (q[0x14746ec58]!=0 && q[0x14746ec58]!=8) && (u8[[0x1472e6638] + i[[0x1472e6638]+0x44]*0x1C + 0x49] < 2)`; portrait adds `LowQualityAmbientName` non-empty. **Low path:** ambient name = LowQualityAmbientName -> vt8 controller 0x149300c60 **(protected part)**; remove old AmbientObject handle via vt12 0x14930c5b0 **(protected part)**; AmbientObject NOT loaded; vt9 `0x149301570` **(protected part)** forced 0 (`UseCameraBoundLight=0`). **Normal path:** AmbientName -> vt8 `0x149300c60` **(protected part)**: exact-name lookup in AmbientArea registry (`q[0x14746ee28]+0x98` map +0x40 via 0x142438870), copies 2720 B (0xAA0) AmbientArea doc into per-scene 2744-B record at controller+0xe0 map keyed sceneId (record+0x10 sceneId, +0x14 AmbientArea; default 0x14a3bded0 **protected part** on miss); AmbientObject string via glue `0x1446315e0` -> vt11 `0x1493088d0` **(protected part)** spawns `.cfg` scene through `0x1422d1a50` (handle at scene+0x2c); vt9 `0x149301570` gets `b[setup+0x20]` UseCameraBoundLight. LowQualityAmbientName taken only when low predicate true AND name non-empty; modelviewer path 0x140b58780 never reads AmbientObject, swaps AmbientName/LowQuality by same predicate, passes UseCameraBoundLight byte; empty name 128002 -> default AmbientArea.
- **Gaps/UNKNOWN:** 1800 show-time link Portrait entry AmbientName -> lookup chain NOT FOUND readable (obfuscated hits only); 1800 portrait camera state consumer in portrait path not found; 117 `vt24` selection of Left/Right/Default/Overwrite/Night/Incident not traced; 117 protected bodies `0x149301570` (UseCameraBoundLight effect: how lights placed at portrait vs camera), `0x1493088d0` spawn transform, `0x14930c5b0` removal, `0x142a10a10` property 691 difference, `0x1437af620`/`0x143810ba0` extra PortraitLightSetupRight readers +0xbc/+0x64, consumers of AmbientArea fields in renderer (sun/colours/cubes) not traced; 117 night/incident vs screen precedence; 1800 CamFileConsole runtime consumer; no game/viewer run; viewer currently reads only 1800 default CamFile; no light code yet.
  - **Job 305 marks, 2027-01-01 (deepseek (DeepSeek V4.1 Flash, Max); read by helpers b/e/cd, not read again by deepseek beyond parent checks):** show-time link **FOUND**: `0x1427ebec0` reads Portrait block `+0x50` entry by `w[portrait+0x24]` 0..35, AmbientName -> `q[0x1462da400].vt10` = slot +0x50 of table `0x1452fc530` = `0x1423c3810` -> `0x14f994810` exact Name lookup; miss -> default block `0x14f906fc0`; CamFile -> display object virtual +0x28. Old gap WRONG for 1800 AmbientName. `0x140230000` is vtable method of AmbientArea class vtable `0x14506ead0`, not a message handler; name is its AmbientAreaName +0x18; no portrait sender found. Details in `## Job 305` below.

### Old places marked (2026-12-31)
- `rendering-and-materials.md` Job 280(c): reader 0x142774920 offsets, getter 0x142a05110 (nuance modelviewer 0x142a10a10), protected 0x149300c60 2720 B copy, low-quality condition, portrait path drops AmbientObject+forces UseCameraBoundLight=0 confirmed; protected bodies still UNCHECKED.
- `ANNO1800-AI-PIPELINE-MAP.md` lines 157-161: `0x1423343f0` reads defaults (also VideoPresentation/Idle/Talk sequences), `0x142334c70` full Portrait asset reader including IdleSequences/Talk*/PortraitCameraAmbientConfig (not only IdleSequences class); 44 blocks all Template Portrait confirmed; 84 portraitcam files count confirmed but sizes not all 132 B (some 224 B: yaosca.portraitcamright); `default.portraitcam` shipped data16.rda 132 B (old "only a default path string" WRONG); lead "each entry with a CamFile" WRONG for 9 silhouette entries.
- Tags disjoint between games confirmed; Job 293 (d) reader names corrected (`0x142a4ec30` BackgroundConfig, `0x142b32840` DecisionScreenConfig).

## Job 305 — Anno 1800: which code takes a portrait's `AmbientName` and asks for its light (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Parent re-read today: old Job 293 lines `rendering-and-materials.md` 2337–2356; `about 0x1423c3810` (36 B; mode: if `q[0x1462d67e8]!=0` calls `0x14f994810(q[q[0x1462d67e8]+0x28],arg2)` else `0x14f994810(q[48],arg2)`), `about 0x1452fc530` (used at `0x1423bf20b` in `0x1423bef40`), bytes `0x1452fc580` = `0x1423c3810` (so `0x1452fc530+0x50=0x1452fc580` holds `0x1423c3810`; vtable `0x1452fc580` slot0), `0x1423bef40` short (writes `q[r18]=0x1452fc530` at `0x1423bf212`; called only from `0x1400e12e0` at `0x1400e1542` load step "Init UiCore/Init Halo" per engine map). Other helper readings are **deepseek's subagent, not read again by deepseek** where marked. Signatures: parent `deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01`.

### Short answers

- **(a) Who calls slot +0x50 of table `0x1452fc530` (helpers b/e + parent bytes; read 2027-01-01):** The object with vtable `0x1452fc530` is created at UI startup `0x1423bef40` (`q[obj]=0x1452fc530` at `0x1423bf212`, `q[obj+8]=0x1452fc520`; called only from `0x1400e12e0@0x1400e1542` "Init UiCore/Init Halo"); its pointer is kept in global **`q[0x1462da400]`** by `0x144233a90` via RTTI dynamic cast `0x144997054` from arg7+8 (subobject vtable `0x1452fc520`) at `0x144233c14..c36`; destruction clears global via secondary vtable slot `0x1423d48a8`→`0x1423bfe10`. Slot +0x50 of table `0x1452fc530` lives at `0x1452fc580` and holds **`0x1423c3810`** (parent bytes read): 36-B wrapper `0x14f994810(ambientManager,name)` using `q[q[0x1462d67e8]+0x28]` (or `q[48]` fallback) = map at +0x30 returns 4024/4008-B ambient block or 0. **The show-time caller is `0x1427ebec0` (helper b):** it reads Portrait block via getter `0x142026990`, indexes 36-entry array at +0x50 by **`w[portrait+0x24]` (0..35, bounds `>u 35` at `0x1427ec0d4`)**, reads entry **`+0 AmbientName`** at `0x1427ec18c` (`r18+t5*24+0x50`), converts via `0x140232b70` (string→wstring; empty/null → default empty), calls **`q[0x1462da400].vt10(name)` at `0x1427ec1a3`** = slot 10 (+0x50) = **`0x1423c3810`** → `0x14f994810`; hit gives ambient block, miss gives default `0x14f906fc0(&s_fe8)` (977-B ctor, 4008-B block); copies 4008 B via `0x1443d82b0(q[?arg1+0x50]+0x28, block, 4008)` at `0x1427ec1c1`. Same function reads entry **`+8 CamFile`** at `0x1427ec24c` → wstring `0x14004e610` → virtual slot +0x28 (slot 5) on object `q[?arg1+0x50]` at `0x1427ec290` (camera file, not ambient). Name origin = Portrait block entry AmbientName by menu type index. Callers of 0x1427ebec0 (`callers`): `0x1427eb040@0x1427eb4a6`, `0x1427ebe80@0x1427ebea4`, `0x1427ebeb0`, `0x1427ec880@0x1427ec8a5`, `0x158671f90@0x1586721e3` (UI/show path unread UNKNOWN). Other two lookup callers: message handler `0x140230000` (name at arg1+0x18 → 0x14f994810 via wrapper 0x141dfc8e0 at 0x14023010c, copies 4024 B to t6+0x28, posts opcode 254 AMBIENT_SET_AREA via 0x141c683c0/vt6/vt7) and scene loader `0x14f7273b0` (three names arg1+8/+0x28/+0x48 → opcodes 0xf9/0xfa/0xfb day/north-south-like triple, not from Portrait block); senders unread UNKNOWN. The 5 other address uses of 0x14f994810 and ~60 uses of q[0x1462da400] not read (305e); show-time link found via 0x1427ebec0 so job293 gap resolved.
- **(b) Who reads Portrait block entries +0x50/+0x30 (helper b, read 2027-01-01):** Getter of Portrait block = **`0x142026990`** (253 B; property 711 `Portrait`, `mov eax,0x2C7` at `0x1420269b2`, `0x14209ef50(asset+8,&out,&711)`, returns 952-B block or 0); all 14 caller functions read: **only `0x1427ebec0` reads entries at +0x50** (AmbientName +0 at 0x1427ec18c, CamFile +8 at 0x1427ec24c; see (a)); **CamFileConsole +0x10 has no readable reader**; **no reader of the two +0x30 VideoPresentation entries** (AmbientName +0, CamFile +8) found outside XML fill/copy `0x1423340c0`/`0x1423343f0`/`0x142334940`/`0x142335390`; `0x142334210` is XML parser of +0x50 entry fields only; `0x142334c70` reader fills block; block ctor `0x142334760` vtable `0x1452f0f60`, arrays +0x10/+0x16/+0x1c/+0x30 (2×16)+0x50 (36×24), +0x24 PortraitName/+0x28 color/+0x3b0 IsFemale; wrapper `0x142335530` by asset id; base resolver `0x142335310`; other getter callers only null-checks, IsFemale +0x3b0, sequence arrays (+0x10/+0x16/+0x1c via `0x1427ec900`), or PortraitName/Color (`0x142753150`). **What each does with AmbientName/CamFile:** AmbientName → ambient light lookup `q[0x1462da400].vt10` → 4008-B block copied to display object field +0x28; CamFile → wstring passed to display object's virtual slot +0x28 (slot5) for camera file; CamFileConsole/VideoPresentation entries no consumer found (UNKNOWN).
- **(c) `0x140230000` is NOT a message handler; (d) CamFile-only default light / name→file (helper cd, read 2027-01-01):** **`0x140230000` (657 B) is a vtable method** (called only by slots 1 `0x14022f780` when u16(arg2)==6 and slot 4 `0x1402302a0`) of engine object class tagged **"AmbientArea"** (vtable `0x14506ead0`, slot 8 `0x14022f790` writes tag; slot 0x98 `0x14022f7e0` serialises `AmbientAreaName` +0x18, InnerRadius +0x38, OuterRadius +0x3c); object 0x48 B factory `0x140cc9330`, ctor `0x14022f610` allocates 4072-B holder `this+0x10` (ambient block +0x28 4024 B init default `0x14f906fc0`; +0xfd0..; +0xfe0 flag). It looks up its own `this+0x18` name in ambient manager (`q[q[0x1462d67e8]-8+0x30]`) via wrapper `0x141dfc8e0`→`0x14f994810`; if found copies 4024 B (`0xFB8`) via `0x1443d82b0` into holder `+0x28`, writes radii/fields, then creates/deletes ambient-area record (`0x141108270`/`0x141108470`, opcodes 252/253) or posts opcode **254 AMBIENT_SET_AREA** through render manager `q[0x1462d6d58]` (or direct `0x141c683c0`) into render-interface record `q[q[manager+0x178]+id*8]` with kind 6 flag (`(flag&0x1f)==6`, bit 0x20 clear; stores 4024 B, links graph set, clamps radii +0xfb0<=+0xfb4); per-view receiver `t11=q[q[manager+0x70]+v8*8]` gets vt6(254), vt7(4,&id), vt7(4024,data), vt8(1). **No sender takes name from a portrait**; only name source is AmbientArea object's own `+0x18` field (loaded/serialised; ctor empty); direct callers only vtable slots 1/4 (indirect vtable users unread); whether the render record is whole session light or a portrait's own target UNKNOWN (keyed by ambient-area id and view index, no portrait id/render target in function). **Old job293 "message handler 0x140230000 name at +0x18" WRONG: it is AmbientArea vtable method; name is object field AmbientAreaName; no message sender found.** **(d)** `0x14f994810(ambientManager,name)` (149 B) exact std::string-key map lookup in tree `q[arg1+0x30]` (`0x140054040(node+0x20,name)` compare; returns `q[node+0x40]` if node!=head and final compare>=0 else 0); **no trimming/lowercasing/file construction inside lookup**. Shipped ambient docs from `about AmbientArea`: `portrait_light_.xml` has `<Name>Portrait Light </Name>` (trailing space per job293; dump not show space), `portrait_light_silhouette.xml` Name `Portrait Light silhouette`, `portrait_light_bound_to_cammera.xml` Name `Portrait Light bound to cammera`, `portrait_neutral.xml` Name `Portrait_neutral`. So "Portrait Light " matches map key because file's `<Name>` is exactly "Portrait Light " (with space); default comes from `properties.xml` `DefaultContainerValues>Portrait>PortraitCameraAmbientConfig>AmbientName` (job293 lines 11088-11091, not re-read today); 127 CamFile-only/9 silhouette (asset 116746) not re-verified today. What a CamFile-only portrait gets at show time: **resolved by 305b's show-time reader 0x1427ebec0** — it reads entry AmbientName (+0) at index w[portrait+0x24] and calls lookup; if entry AmbientName is empty/null, `0x140232b70` gives empty wstring, lookup misses → default block `0x14f906fc0` (default AmbientArea block, NOT session light, NOT "Portrait Light " unless entry/default name carries it); properties default "Portrait Light " applies when XML entry has no AmbientName? Need check: default copy/fill — job293 shipped 127 CamFile-only entries have empty AmbientName; whether defaults copy fills "Portrait Light " into empty entries not read; job305cd says 127 CamFile-only default path remains UNKNOWN; 305b shows empty→default block 0x14f906fc0. Mark default fallback proven at code level = 0x14f906fc0; whether "Portrait Light " default reaches entry UNKNOWN (not re-read properties/reader defaults). File name normalisation by ambient loader UNKNOWN (name→portrait_light_.xml via loader not read; runtime key exact Name).** - **(e) Refuter (helper e, read 2027-01-01):** **Could not refute.** No code read says a portrait is lit by a fixed interface light, `.portraitcam`, or menu scene; no code read says AmbientName is videos-only. Instead evidence supports lead: interface object vtable `0x1452fc530` created at UI startup `0x1423bef40`, pointer kept in `q[0x1462da400]` via `0x144233a90` RTTI cast `0x144997054`, many UI functions use pointer; `0x1423c3810` is live UI method slot +0x50 "light block for this name"; 305b found the show-time caller `0x1427ebec0` using `q[0x1462da400].vt10` with Portrait entry AmbientName. 305e checked 4 of ~65 uses of q[0x1462da400] (vt4 slot+0x20, vt31 slot+0xf8, destructor etc); rest unread; message handler `0x140230000` sets session/world ambient area (AMBIENT_SET_AREA opcode 254, 4024 B) and scene loader `0x14f7273b0` loads three names into ambient opcodes 0xf9/0xfb; neither shown video-only or portrait-fed; senders unread UNKNOWN. Shipped files/.portraitcam not re-read (job293 leads).
- **(f) Bottom line for drawing (three sentences):** A portrait's light document comes from the Portrait block entry for its menu type (`w[portrait+0x24]` 0..35 → `0x142026990` block `+0x50 + index*24`): `AmbientName` (string at +0) is sent by the show-time reader `0x1427ebec0` via `0x140232b70` (string→wstring) to `q[0x1462da400].vt10(name)` = slot +0x50 of vtable `0x1452fc530` = `0x1423c3810` → `0x14f994810`, an exact `<Name>` map lookup in the ambient manager, and the 4008-byte block is copied to the display object's `+0x28` (if lookup misses: default block `0x14f906fc0`); the entry's `CamFile` (+8) is separately handed to the display object's virtual +0x28 for the `.portraitcam` camera. The shipped `PortraitCameraAmbientConfig` entries that name only a CamFile and no light get the show-time fallback `0x14f906fc0` (default AmbientArea block) from this code path unless the defaults reader fills the properties default `"Portrait Light "` into empty entries (that defaults-copy question and the 127/9 split were not re-read today); a name is matched to the document's `<Name>` key unchanged (so `"Portrait Light "` with trailing space matches `portrait_light_.xml`'s `<Name>Portrait Light </Name>`; `"Portrait Light silhouette"` matches `portrait_light_silhouette.xml`). Our viewer (`rust/app/src/portrait_light.rs`) should take the ambient document by the exact name from the portrait entry (or default `0x14f906fc0`'s data/default light when empty/missing), not daylight; `0x140230000`/AmbientArea and scene loader `0x14f7273b0` are not shown to be portrait paths (no portrait sender found).

### Details (parent own part)

- Table identity (helper a): `0x1452fc530` is primary vtable **33 slots** (not 36) of RTTI class `.?AVBBXS` (TD `0x146102dd8`), slot 10/+0x50 = `0x1423c3810`; 16-B object built at `0x1423bf1cc` in `0x1423bef40` gets `+0=0x1452fc530`, `+8=0x1452fc520` (1-slot second base vtable, thunk `0x1423d48a8`→`0x1423bfe10`); object passed as arg7 to `0x144233a90`, only use `__RTDynamicCast(arg7+8,0,BBYB,BBXZ,0)` at `0x144233c14..c31`, result stored global `0x1462da400` (`0x144233c36`); later "arg7" release is reused stack local overwritten at `0x144233cb5`. `0x1423c3810` ignores `this`, loads `q[q[0x1462d67e8]+0x28]` as lookup owner, passes arg2 (name) unchanged, jumps `0x141dfc8e0`→`0x14f994810` (map owner+0x30 returns q[node+0x40]); 65 code refs to 0x1462da400 listed; which one calls `[vptr+0x50]` resolved by helper b as `0x1427ebec0` (vt10 at 0x1427ec1a3); job293 line "36 entries" refers Portrait block entries, not table slots (33 slots). `0x1452fc530` at `0x1423bf212`; slot +0x50 at address `0x1452fc580` holds pointer `0x1423c3810` (parent bytes read). `0x1423c3810` (36 B) is a wrapper around `0x14f994810(ambientManager,name)`: if global `q[0x1462d67e8]` nonzero uses `q[q[0x1462d67e8]+0x28]` else `q[48]` (singleton ambient manager). Parent `0x1423bef40` short shows it creates interface object (`q[r18]=0x1452fc530`); pointer kept after init and callers of `[table+0x50]` = helper a.
- Old Job 293 lines: 293 found reader `0x142334c70` fills Portrait block +0x50 36 `PortraitCameraAmbientConfig` 24-B entries (`AmbientName`+0, `CamFile`+8, `CamFileConsole`+0x10) and +0x30 2 VideoPresentation 16-B (`AmbientName`+0, `CamFile`+8); `0x14f994810` lookup map +0x30 callers `0x140230000`, `0x14f7273b0`, `0x1423c3810`; gap show-time link Portrait entry AmbientName -> lookup NOT FOUND readable. Job 305 checks these lines.

### Details (parent own part added)

- `0x1427ebec0` (helper b): reads `r18 = 0x142026990(portraitAsset)` block, `t5 = i16(w[portrait+0x24])` (bounds `>u 35` at `0x1427ec0d4`); AmbientName at `r18+t5*24+0x50` (`0x1427ec18c`) via `0x140232b70` (null/empty string → default empty wstring `0x14504cd5c`; else ANSI→wstring `0x140057310`); `q[0x1462da400].vt10(...)` at `0x1427ec1a3` = slot +0x50 of vtable `0x1452fc530` (`0x1452fc580` holds `0x1423c3810`; parent bytes read); miss → `0x14f906fc0(&s_fe8)` default AmbientArea ctor; `0x1443d82b0(q[?arg1+0x50]+0x28, block, 4008)` at `0x1427ec1c1`. CamFile at `r18+t5*24+0x58` (`0x1427ec24c`) wchar length scan → wstring `0x14004e610` → `v6=q[?arg1+0x50]; v7=q[q[v6]+0x28]; v7(v6,&wstring)` at `0x1427ec290` (virtual slot 5/+0x28). Callers of 0x1427ebec0: `0x1427eb040@0x1427eb4a6`, `0x1427ebe80@0x1427ebea4`, `0x1427ebeb0`, `0x1427ec880@0x1427ec8a5`, `0x158671f90@0x1586721e3` (paths unread).
- `0x1423bef40` (3781 B; text "Init UiCore"/"Init Halo"/"UI-Flow: Start Waiting for RenderEngine"; source `UiStartupFlow.cpp` `0x1452fb910`; single caller `0x1400e12e0@0x1400e1542` ← `0x1400de180`) allocates 16-B interface object, writes tables `0x1452fc530`/`0x1452fc520`; `0x144233a90` RTTI dynamic cast `0x144997054` (BBYB→BBXZ) stores pointer in `q[0x1462da400]` at `0x144233c36`; destruction clears via secondary vtable `0x1423d48a8`→`0x1423bfe10`. Ambient manager `q[0x1462d67e8]-8`, map tree `+0x30`; direct wrapper `0x141dfc8e0`→`0x14f994810`.
- `0x14f994810` exact string map lookup detail: reads tree `q[arg1+0x30]`, walks compare `0x140054040(node+0x20,name)` (<0 left, >=0 right), final compare, returns `q[node+0x40]` iff node!=head && compare>=0 else 0; no name normalization/file construction. Ambient doc `<Name>` keys: portrait_light_.xml "Portrait Light " (space), portrait_light_silhouette.xml "Portrait Light silhouette", portrait_light_bound_to_cammera.xml "Portrait Light bound to cammera", portrait_neutral.xml "Portrait_neutral". File name lowercased/spaces→underscores by ambient loader (loader unread).
- `0x140230000` full flow details helper cd: class AmbientArea vtable `0x14506ead0`, ctor `0x14022f610`, holder 4072 B at +0x10 (block +0x28 default `0x14f906fc0`, radii/fields +0xfd0..0xfd8=50/0xfdc=100, flag +0xfe0), factory `0x140cc9330` in class registry `0x14511a670`; slots 1 `0x14022f780` (only arg2==6) and 4 `0x1402302a0` call it; serialiser slot 0x98 `0x14022f7e0` tags AmbientAreaName +0x18/InnerRadius +0x38/OuterRadius +0x3c; name lookup at `0x14023010c` (`0x141dfc8e0`→0x14f994810) — if not found returns without change; copies 4024 B (`0xFB8`) to holder+0x28, writes floats, creates/deletes ambient area record (`0x141108270`/`0x141108470` opcodes 252/253) or posts opcode 254 AMBIENT_SET_AREA via render manager `0x1462d6d58` record array `+0x178/+0x180` flags `+0x190` (kind 6 records; `0x141c683c0` copies 4024 B to record, links graph `0x141e4ce10`, clamps +0xfb0<=+0xfb4); per-view receiver `q[q[manager+0x70]+v8*8]` vt6(254), vt7(4,&id), vt7(4024,data), vt8(1). Class `AmbientMoodProvider` sibling vtable `0x14506ea08` tag slot 8 `0x1402302f0`, method `0x1402304a0` (mood/sound grid) — not read further.

### Old notes marked (2027-01-01)

- **Job 293 "show-time link Portrait entry AmbientName -> lookup NOT FOUND readable": WRONG, 2027-01-01 (deepseek's subagent b, not read again by deepseek beyond parent key lines):** readable link is **`0x1427ebec0`** → `q[0x1462da400].vt10` (slot +0x50 of `0x1452fc530` = `0x1423c3810`) → `0x14f994810`, AmbientName per `w[portrait+0x24]` index entry +0x50; fallback default `0x14f906fc0`; CamFile → display object virtual +0x28. Old Job 293 table `0x1452fc580 slot0` wording confirmed but clarify 0x1423c3810 is slot 0 of object vtable `0x1452fc580` and slot +0x50 (address 0x1452fc580) of interface vtable `0x1452fc530`.
- **Job 305 plan "message handler 0x140230000 name at +0x18": WRONG, 2027-01-01 (deepseek's subagent cd, not read again by deepseek):** `0x140230000` is vtable method (slots 1/4 of vtable `0x14506ead0`) of engine object class "AmbientArea"; +0x18 is its own AmbientAreaName string, not a message; no portrait sender found; 4024 B block used for AmbientArea render record kind 6/session ambient area (portrait own target UNKNOWN).
- **Job 293 "0x14f994810 callers 0x140230000, 0x14f7273b0, 0x1423c3810":** confirmed they call wrapper `0x141dfc8e0`→`0x14f994810`; direct caller of 0x14f994810 only 0x141dfc8e0 (other address uses 5 unread). Contract for 0x140230000/0x14f7273b0 refined above; show-time portrait caller is 0x1427ebec0 via slot10.
- **Old 293 shipped data lines (reader 0x142334c70 layout, 127/9 split, properties default trailing space, .portraitcam parser) not re-read by 305b/cd/e; leads stand; 305b confirmed XML entry parsers only fill fields and no reader of +0x30 VideoPresentation entries/CamFileConsole found.**
- **Job 305 (a) helper a read returned and merged above; remaining q[0x1462da400] uses/callers unread.**

### Gaps / not checked

- 305a reading (callers of slot+0x50/q[0x1462da400] other uses) not returned before time; 305e checked 4 of ~65 q[0x1462da400] uses; 5 other address uses of 0x14f994810 unread; callers of 0x1427ebec0 (5 functions) UI/show paths unread.
- What object q[?arg1+0x50] is (display object; vtable +0x28 slot5 receives CamFile; field +0x28 receives 4008-B ambient block); no +0x30 VideoPresentation entry consumer and no CamFileConsole reader found; whether defaults copy fills properties default "Portrait Light " into empty AmbientName entries of 127 CamFile-only entries not re-read; show-time behavior of CamFile-only portrait UNKNOWN at defaults level (code path empty name → default block 0x14f906fc0 proven in 0x1427ebec0).
- Ambient loader file-name normalization (`Portrait Light `→`portrait_light_.xml`) not read; string compare body 0x140054040 not read; whether AmbientArea render record kind 6 is session light or portrait target UNKNOWN; asker of vtable slots 1/4 of AmbientArea unread; sender of message names to 0x140230000/0x14f7273b0 unread; .portraitcam content not re-read; shipped 127/9 counts not re-read today.
- No game/viewer run.
