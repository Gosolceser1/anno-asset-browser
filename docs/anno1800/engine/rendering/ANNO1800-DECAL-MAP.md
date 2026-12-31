# Anno 1800 decal map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. Shipped data: .cfg DECAL nodes](#1-shipped-data-cfg-decal-nodes)
- [2. Decal types and material shaders](#2-decal-types-and-material-shaders)
- [3. Render passes](#3-render-passes)
- [4. Decal mesh (DecalMeshVB)](#4-decal-mesh-decalmeshvb)
- [5. Open questions](#5-open-questions)
- [6. Viewer status (2026-12-15)](#6-viewer-status-2026-12-15)
- [7. ShaderID 6 `model_decal` models (2026-12-17)](#7-shaderid-6-model_decal-models-2026-12-17)
- [8. Which picture lies on which (PROVEN, installed exe, 2026-12-26)](#8-which-picture-lies-on-which-proven-installed-exe-2026-12-26)
- [9. Projected decals and `TexCoords` (job 40, 2026-12-27, installed exe + shipped shader)](#9-projected-decals-and-texcoords-job-40-2026-12-27-installed-exe--shipped-shader)
- [10. Terrain-Baked decals: bake into the terrain node (job 32, 2026-12-27, installed exe + shipped data)](#10-terrain-baked-decals-bake-into-the-terrain-node-job-32-2026-12-27-installed-exe--shipped-data)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/render/src/earth.rs`, `rust/render/src/renderer.rs` (section 6 is wholly of the old one).

Decals in Anno 1800: shipped `.cfg` DECAL nodes, the material shaders that draw them, the render passes, and the
decal mesh generator. Migrated from Old docs; every line keeps its evidence label and source. Old-doc leads still
need confirming in Anno1800.exe and the shipped files (AGENTS.md 3).

## 1. Shipped data: .cfg DECAL nodes

- 7,927 .cfg, 2,570 with <Decals>, 3,573 DECAL nodes: Terrain 3,497 (ShaderID 1, OnStreets=1 2,387); Terrain-Baked 67 (ShaderID 2 all, OnStreets 22); Vehicle 7 (ShaderID 1); Projected 2 (ShaderID 1); viewer table "2 -> Glass" (HARDCODE-CORE.md:71) not a game fact for decals — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:6-18
- Third-party islands: 857 Terrain + 146 Terrain-Baked DECAL entries in placed configs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:35
- Harbor dirt stains are not DECAL nodes: .cfg MODEL planes with ShaderID 6 = model_decal.fx (blend, no z-write, no alpha ref) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:136

## 2. Decal types and material shaders

- Material shader table 0x145f246d0 (stride 0x18: id, name, .fx): ShaderID 1 "Physically-Based" -> decal_pbr.fx (<Type>Terrain: grass/sand decals), ShaderID 2 "Terrain-Baked" -> decal_terrain.fx (cobblestone, crack, underwater) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:143

### 2.1 Terrain (ShaderID 1, decal_pbr.fx, real-time)

- Terrain decals use decal_pbr.fx: vertex input (:83-92) position, normal, tangent, uv, age, UV coverage, aspect = P3f_N3f_G3f_T2f_T1f_T1f_T1f; instance (:131-144) row0 colour, alpha, clamp flag, height-map fade, rows 1-3 world matrix; per-vertex positionWS.y = SampleTerrainHeightMap (:150,:182); normal from 3 height samples 0.5 apart, only tangent frame rotated (:166-178); saturate(uv) if clamp (:402); psPbrDefault (:428); CullMode CCW, depth test on, no depth write, PREMULT_ALPHA_BLEND_STATES (:532-537) — [PROVEN (shipped shader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:20-29; also Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:151 (adds: technique TerrainDecal, RTT_DEFAULT, instance data from cbDecal.cDecalInstanceData, 4 float4 per decal, max 1024 decals, state block sbDecal)

### 2.2 Terrain-Baked (ShaderID 2, baked into the terrain node)

- Terrain-Baked drawn into RTT_TERRAIN_BAKE via TerrainBakeDecal (vsBakeDecal/psBakeDecal) (TERRAIN-BAKE.md:37); cDiffuseOpacity 0 + normal map bakes only normal (decal_terrain.fx:71, e.g. ice_cracks_04.cfg); decal_terrain.fx:181 own VS only for tool visualization — [PROVEN (shipped shader) / LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:31-35
- decal_terrain.fx is visualization only (BobNet, per vsDecal comment); in game Terrain-Baked decals drawn into node bake by terrain_baking.fx technique TerrainBakeDecal (vsBakeDecal/psBakeDecal :465-660, RTT_TERRAIN_BAKE, sbTerrainSplatBaking alpha blend RGB only; flags TDB_BAKE_NORMAL 1, TDB_BAKE_HEIGHT 2, TDB_BAKE_ICE_SNOW 4, TDB_ARCTIC_SHADING_ENABLED 8; constants cTrnDecalWorldMtx, cTrnDecalNodePosIS, cTrnDecalNodeSizeIS, colour/opacity/gloss/height) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:146

## 3. Render passes

- Passes: Decals (Z Pre-Pass) 0x141c39340 -> 0x141ccdf00; Decals before Streets 0x141c39590 -> 0x141ccdd80; Decals after Streets 0x141c395b0 -> 0x141ccde40; 0x141ccdf00 calls FUN_141cf1f60(DAT_1462bc6e0, 8, flags, pass) and again with 0x10 when bit 15 of *(DAT_1462d7748+0x310) clear; args select subsets INFERRED — [LEAD (old doc, unconfirmed); semantics UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:37-41,70

## 4. Decal mesh (DecalMeshVB)

- Decal mesh FUN_141e6a490 (DecalMeshVB): caller FUN_141e6bd10 passes [RDX],[RDX+8] as X/Z size (0x141e6c391..0x141e6c39d); reader FUN_141c9f530 stores Extents at +0xa0/+0xa8 (link INFERRED); reject size<=0; columns/rows = ceil(4*size) (float 2.0 at 0x14550da48, 0x141e6a501..0x141e6a52d); >255 returns null (0x141e6a53b..0x141e6a54e); cache key rows<<8|columns in map this+0x180; vertices (c+1)*(r+1) stride 0x38; position (u-0.5,0,v-0.5); uv (u,1-v) at +0x24/+0x28; +0x30 = 1/(c*r*4), size.x/size.z; 16-bit indices, 6 per cell (buffer reserves cells*10) — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:43-58
- Extents is half size (Radius == |Extent|; one measured mesh 3.576 across for Extent 1.788) -> ~2 cells per WU — [INFERRED / SUSPECT (measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:60-63
- FUN_141cd7bd0 string "(on-the-fly-generated decal mesh)"; FUN_141cceaa0 creates separate DecalVB same format — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:65

## 5. Open questions

- Open: index winding and extra 4/cell; Extents.y use; fade/clamp producers (instance colour: 0x141c9d590 -> 0x141cd0a70, see docs/shared/fixes/cloth-and-plants.md, "marks on the ground"); Projected/Vehicle handling — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-CFG-DECALS.md:67-73
- Open: decal mesh grid/extent mapping; readers Extents.x at 0x141c94bab/0x141c9f6bd, TexCoords.x 0x141c9f6ff, DetailMeshEmpty 0x141c9f7a5 — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:155

## 6. Viewer status (2026-12-15)

- **Terrain-Baked bake stage implemented** (`Dx12Viewer.ShippedTerrainBakeDecal.cs`, `Dx12Viewer.ShippedTerrainBake.cs`):
  `ObjectConfig` reads `<Type>Terrain-Baked</Type>` DECAL nodes into `ObjectConfig.BakedDecals` (every scalar
  material field in `DecalFields`, `cHeightMap` into `ObjectMaterial.HeightPath`, effect `decal_terrain`);
  `PlacementGraphic.BakedDecals` carries them in the placement's local frame; `PropScene.LoadPlacements` composes
  the placement transform with the same row-vector rule as `ComposePlacementInstance`; `PropScene.BakedDecals`
  survives the vegetation-scatter rebuild. Terrain-Baked-only placements that the ledger used to drop are now
  kept (`PL-DECAL-BAKED`; remaining Vehicle/Projected-only placements are `PL-DECAL-OTHER`).
- The pass uses technique 4 `TerrainBakeDecal` (`vsBakeDecal`/`psBakeDecal`, TriStrip, 4 vertices from
  `SV_VertexID`, no VB) with state block `sbTerrainSplatBaking` and four RTT_TERRAIN_BAKE targets. Each decal is
  drawn for every baker node with size <= the engine's 64 WS limit (`0x14550ddac`) whose XZ rectangle overlaps the
  decal's world AABB and whose height range ±128 WS (`0x14550de08`, rd3d MinY/MaxY) overlaps it. Per draw:
  `cTrnDecalNodePosIS`/`cTrnDecalNodeSizeIS`, transposed `cTrnDecalWorldMtx`,
  `cTrnDecalMaterialFlags`, diffuse/opacity/gloss/height/icyness/snowness; flags are the shipped
  `TDB_BAKE_NORMAL`/`TDB_BAKE_HEIGHT`/`TDB_BAKE_ICE_SNOW`/`TDB_ARCTIC_SHADING_ENABLED` values read from
  `terrain_baking.fx:20-23` (1/2/4/8); the diffuse, normal and height maps are resolved through the shipped
  `.psd` -> `_0.dds` rule with a PNG fallback, and `cbPerFrame.cTerrainSize` is written for `SampleTerrainNormal`.
  Material validity follows `FUN_141de8470`: only effect `decal_terrain`, with a diffuse map and any map required
  by the enabled flags, is drawn; skipped materials/decals are counted (`RO-SHIPPED-BAKE-DECAL`).
- Verification: prologue has 11 Terrain-Baked placements and 11 `decal_terrain` materials (grass patches and
  underwater decals), 0 skipped. Final proof `2bd5f191` (close-up 3840x2400, 232 nodes, 81 decal draws, flags
  read from `terrain_baking.fx` as 1/2/4/8) and `250360c2` (wide
  180 m, 25 decal draws) run with 0 errors and 161 omissions; A/B against `ISLAND_BAKE_DECAL_OFF=1` changes
  298,609 pixels at 180 m and 54,755 pixels at the close-up. The typed 2048-slot per-frame decal cap was removed:
  the pool is now `Terrain-Baked instances × live bake node slices` (the maximum the bake loop can submit in one
  frame), so no fixed viewer cap remains. Run `cf3b0219` (prologue close-up with props) reports **8,393 constant
  slots = 11 instances × 763 live node slices; no typed per-frame cap**, 0 errors, 4 not found, 161 omissions.
  Remaining gaps: Vehicle/Projected decal types, no street before/after split (no street pass), and
  `FadeDuration`/`DetailMeshEmpty` are not consumed. The per-node query now applies the engine's Y ±128 bound around
  the node height range (constant 128.0 at `0x14550de08`; run `80758144` keeps the same 81 close-up draws).
- Feasibility of the remaining decal gaps: Vehicle and
  Projected DECALs are not terrain-bake types (Vehicle 7 / Projected 2 in the census, both ShaderID 1), so they need
  their own pass; `OnStreets` before/after subsetting depends on the viewer's absent street pass; FadeDuration and
  the `HasDetails`/`DetailMeshEmpty` fields belong to the runtime decal/detail path, not `TerrainBakeDecal` and are
  recorded as unconsumed rather than invented.

## 7. ShaderID 6 `model_decal` models (2026-12-17)

- The harbor dirt-stain planes are `.cfg MODEL` nodes whose MATERIAL has ShaderID 6 (`model_decal.fx`), not
  `<Decal Type="Terrain">` nodes. Their compiled `Default` pass declares state blocks `[sbModel, sbModelDecals]`:
  `sbModel` is ZFunc EQUAL / ZWrite off, `sbModelDecals` sets PREMULT alpha blend; `ModelNormalsDepth` is the
  matching depth pre-pass. D3D9-style state application is cumulative, so the viewer applies every listed block in
  order (`ShippedPipelines.PipelineAllStateBlocks`), not one slot (PROVEN from the shipped FXO block records and
  `model_decal.fx:76-110`).
- The device-matched `FAST_DX12_MODEL_RENDER_PATH` variant (for example `..._6c4ef152..._c08ba5df...fxo`) has a
  **pixel-stage root SRV** at root parameter 3, register 0 space 3, named `cLightClusterBuffer`; its Default
  technique has 7 root parameters and the pre-pass has 5. Binding the 48-byte matrix buffer there let the shader
  index past the buffer and hung the GPU. `BindModelWaterRoot` must bind the cleared light-cluster buffer for this
  root SRV. `Dx12Viewer.ShippedModelDecal.cs` now draws the two harbor decal materials (9 instances) through the
  compiled variant, 4 draws including the pre-pass, in run `935573d3` with 0 errors / 0 not-found / 0 invariants.
  Reflection/ScreenSpaceReflect/SSRDepth remain not run (RO-MODEL-DECAL).
- **TerrainDecalDetailed selected from the compiled material variant (run `a5e3a1e5`, 3840x2400):** `decal_pbr.fx` ships `TerrainDecalDetailed` (VS vsDecal, PS psDecalParallax, state block sbDecal) alongside `TerrainDecal`; the source gates the parallax arm with HEIGHT_MAP_ENABLED + PARALLAX_MAPPING_ENABLED and excludes USE_DISPLACEMENT_MAPPING. `Dx12Viewer.ShippedDecals` now selects the technique from those material locals (keyed per technique in the variant cache). Result: 3 Terrain DECAL parts drawn, 2 with TerrainDecalDetailed and 1 with TerrainDecal, 20 instances; 0 errors/not-found/omissions, 822 tests pass. TerrainDecalPreZ still not applied.

## 8. Which picture lies on which (PROVEN, installed exe, 2026-12-26)

- **`OnStreets` decides the pass.** The reader 0x141c9f750 puts the tag of a DECAL at +0xBC of its config; 0x141c9cac0 (0x141c9cb11) hands it as r9b to
  0x141e6b350, which writes it into bit 0 at +0Ch of the drawn part's data (0x141e6b804, 0x141e6b808).
- The class of the drawn ground picture has its table at 0x1451ec898. Slot 4 (0x141cce960) says in which passes it is drawn: `and eax,1; inc eax`
  (0x141cce97c..0x141cce97f): 1 = "Decals before Streets" (0x141c39590 -> 0x141ccdd80), 2 = "Decals after Streets" (0x141c395b0 -> 0x141ccde40). With an
  opacity of 1 the bits for the depth passes come on top (+8, +14h); with 0 it is in none.
- Slot 1 (0x141cce910) is the place within a pass: the address of the material, then `((type * 2 | OnStreets) << 2 | [+10h] & 3) << 3`. So two pictures of
  one pass follow the places of their materials in memory.
- **Of two pictures of one pass the one that stands first in the file lies on top (2026-12-27).** PROVEN: the job 0x141e09790 puts the parts into a tree by
  that key, rising (0x141e098b9 to 0x141e098c6: a smaller one is left behind), and 0x141cf1f60 walks it from its first entry. The materials come from a stack:
  a block of 64, each D8h bytes, is put on it in rising order (0x141d72a20, 0x141d577d3) and the last one is taken (0x141d577f4). So the material made first has **[Job 250, confirmed 2026-12-31: DX12 64×0xD8 `0x141d57740` index `+0xD0` at `0x141d5783e`, DX11 64×0x98 `0x141d2d780` index `+0x90`; reader `0x141ca8e70` → `0x141ca86b0` call `0x141ca8f18`; link `0x141e7ba20 -> manager.vt24` (`0x141e7bc27`) **confirmed 2026-12-31 (refute fix: shown by `short 0x141e7ba20`)**; see `docs/shared/fixes/particles-and-effects.md` Job 250]**
  the highest address and is drawn last. PROVEN: the materials of a file are made in the order of its entries, each inside the reader of its own MATERIAL entry (0x141ca8e70, 0x141ca8f13 -> 0x141ca86b0). INFERRED: that they come out of one fresh block. The files agree:
  in 60 of 62 pairs where one picture lies wholly inside another of the same pass, the small one stands first (38 files; the other two:
  `production_colony02_05_field_06`, `production_colony02_27_field_04`). Those two are no other rule (looked at 2026-12-27): they name the same two
  pictures in the same order as their sister fields, crop ground before dry ground; only the square of one of them has another size. UNKNOWN: the order of baked pictures. Viewer: `Turn::first_on_top`, not installed yet.
- Both passes come before "Models" (pass 2 of `ANNO1800-FRAME-PASS-MAP.md`: Terrain, Decals before Streets, Streets, Decals after Streets, Debug, Models). **So
  every picture of a DECAL lies under all parts of the models**, also under plates (`model_decal.fx`, ShaderID 6) that lie on the same ground.
- Counted over all 7,927 `.cfg`: 3,573 DECAL. Terrain with OnStreets 1: 2,387, with 0: 1,110; Terrain-Baked 0: 45, 1: 22; Vehicle 1: 7; Projected 1: 2; none
  leaves the tag out. 123 files have a Terrain picture and a plate of ShaderID 6 together: the harbour gun (`harbor_06.cfg`) is one, its gravel lay over the
  iron base from two of four sides.
- **They leave no depth, so a floor of a model at the same height covers them (PROVEN by the shipped states, 2026-12-27).** `decal_pbr.fx`: sbDecal (:530) has
  ZWriteEnable FALSE; sbDecalPreZ (:540) too, it only marks the stencil where the terrain need not be shaded. `street.fx`: sbStreets (:1075) likewise. Only the
  displaced ones (sbDecalDetailed, :605, with DISPLACEMENT_MAPPING_ENABLED) write depth, and those are not pulled (`vsDecal(false, ..)`). So the pull of 0.8 m
  (:226) counts against the terrain alone. sbDecalDepth (:557, technique TerrainDecalDepth) writes depth, also without the pull; which pass asks for it is
  UNKNOWN (bit 4 of slot 4). *Viewer (tested 2026-12-27 by 703 tests and by 4K pictures of `forum_01`, `food_bakery`, `heavy_02` and `cultural_02_main` from two sides; the pull: `heavy_02` and a plate of 117 the same in every dot as before, at `food_bakery` it darkened the shaded floor, because the depth that the shades read had the pull in it. Mended 2026-12-27, being built. PROVEN in both `decal_pbr.fx`: the step that lays the ground pictures' depth has no pull, `vsDecal(0)` in 117's TerrainDecalDeferredPreZ, `vsDecal(false, false, false)` in 1800's TerrainDecalDepth):* `files/src/nearer.rs` reads the metres (CLOSE: the displaced ones are pulled too), `Renderer::ground_first`, the pictures before the solid models, then the depth of the ground below them (`Renderer::earth`, 2026-12-27: without it the first 4K pictures showed stairs and hedges of `forum_01` that stand in the ground); while a show has lifted
  pieces after them, which is ours.
- **The plates come next, before water and glass.** The drawn model holds its materials in a class with the table 0x1451ee600; slot 4 (0x141cab7b0) gives a
  material its pass bits. In words, with the ShaderID (+40h of the material):

  | ShaderID | Bits | Drawn in |
  | --- | --- | --- |
  | 6 (`model_decal.fx`) | 4 (0x141cab8be -> 0x141cab907) | "Transparent Models before Water" (0x141c39690 -> 0x141ed5ab0) |
  | 2 (glass), 7 (water), 14, 15 | 8, with bit 1000h of the object 28h (0x141cab88b..0x141cab8a8) | "Transparent Models" (0x141c39710) |
  | 4, 5 (cut-outs) | 40h, with 2070h of the object C0h (0x141cab8ed) | CutOut |
  | all others | 1, with bit 1000h of the object 11h; with 2070h of it also 2 (shadow; not 9 and 16) | "Models" |

  The bits of the object stand at +90h of it. "All others" become 8 as well when the object is not wholly there (F000h of its +9Ch not all set, 0x141cab849
  to 0x141cab857), when the opacity of the material is below 1 (0x141cab859; +20h of entry +78h in its list +70h, else 1) or when bit 0 of +7Dh of
  the material is set (0x141cab85e). Bit 15 of the object adds 600h (mirrors), not for 7. A solid one of 8, 18 and 19 gets 100h, the quick way, unless bit 22 is set (0x141cab91c..0x141cab933).
- Order of the passes (registration 0x141c389b0): Terrain, Decals before Streets, Streets, Decals after Streets, Debug, Models, Props, Cloth, Distance
  Cluster, Underwater, Physics, Opaque Ghost Effects, Sky, **Transparent Models before Water**, Early Particles, Opaque Arrows, Copy Default, Ocean water,
  Inland Waters, Transparent Models, Transparent Props, Transparent Cloth, ... So water and hot air see the plates in their copy of the picture.
- Within a pass the key of a part (slot 1, 0x141cab640) is made of its material and mesh, not of its distance.
- *Viewer:* `Turn` in `rust/files/src/material.rs`, used by `rust/render/src/gather.rs`: Baked, Decal, OverStreets, OnModels, then glass and water by their distance
  (that last order is ours: the game's follows places in memory).

## 9. Projected decals and `TexCoords` (job 40, 2026-12-27, installed exe + shipped shader)

This resolves the open `TexCoords` question in §5: a Projected DECAL is **not drawn as a decal mesh**; it is a
deferred-lighting box projection whose `TexCoords` is the **UV rectangle of an atlas picture**
`(uMin, vMin, uMax, vMax)`, not an offset/scale pair. The reader entry is **`0x141c9f530`** (816 B; the old
address `0x141c9f6ff` is a `lea` inside it, not a function start; table slot `0x1451ef2d0`).

### 9.1 Reader fields and type index

- `Type` string is matched against the 4-entry table **`0x1451ef270`**:
  index 0 `Terrain` (`0x145075338`), 1 `Vehicle` (`0x1451ebff0`), 2 `Projected` (`0x1451ec010`), 3
  `Terrain-Baked` (`0x1451ea538`); the matched index is stored at **`+0x78`** (`0x141c9f59f..60d`).
- `Extents.x/.y/.z` → `+0xa0/+0xa4/+0xa8` (`0x141c9f6c7..6f3`).
- `TexCoords.x/.y/.z/.w` → **`+0xac/+0xb0/+0xb4/+0xb8`** (`0x141c9f709/71f/735/74b`, the four `0x140090960`
  float readers; constants at `0x1451ea7f0`, `0x1451eafd0`, `0x1451eafc0`, `0x1451eaff0`).
- `OnStreets` `+0xbc`, `FadeDuration` `+0xc0`, `HasDetails` `+0xc4`, `DetailMeshEmpty` `+0xc5`, etc. follow
  the same reader as already listed in §5/§6.
- Shipped: all 3,573 DECAL nodes carry `TexCoords`; `z = 1.0` in 3,572 and `0.15` in one,
  `w = 0.10` in that same one, **`data/graphics/particles/decals/bird_scat/birdscat.cfg`**:
  `<Type>Projected</Type>`, `<Name>BirdScat</Name>`, `<Extents.x>0.2</><Extents.y>0.05</><Extents.z>0.2</>`,
  `<TexCoords.x>0</><TexCoords.y>0</><TexCoords.z>0.15</><TexCoords.w>0.1</>`, `OnStreets 1`, material ShaderID 1
  (`decal_pbr.fx`, diffuse `data/graphics/effects/noise/noise01.png`, parallax on).

### 9.2 Runtime object and the copy of `TexCoords` (PROVEN)

- The DECAL transform evaluator **`0x141c9d0f0`** (1003 B; called from `0x141c9dab0` at `0x141c9dacd`) branches on
  the type index at config `+0x78`: 0 → `0x141e6bd10` (Terrain mesh path), 1 → `0x141e6c490` (Vehicle),
  **2 → `0x141c9d1d8` (Projected)**, 3 → `0x141e6d540` (Terrain-Baked).
- In case 2 it recovers the runtime decal-data interface **FVK/FVG** from the graphic's object
  (`q[q[arg1+0x38]+0x38]` through `0x144997054(..., 0, 0x145f74300 FVK, 0x145f74250 FVG, 0)`,
  `0x141c9d218..231`) and fills:
  - `+0x38..+0x43` = position xyz from transform state `arg1+0x48`/`+0x50` (`0x141c9d242..259`);
  - `+0x44..+0x53` = rotation quaternion from `arg1+0x54` (`0x141c9d25c..265`);
  - `+0x54/+0x5c` = Extents xyz multiplied by the transform scale `f[arg1+0x64]` (`0x141c9d1d8..20d`);
  - `+0x60` = radius `sqrt(extents.x² + extents.y² + extents.z²)` (`0x141c9d269..29b`);
  - **`+0x64..+0x73` = `TexCoords` float4 copied straight from config `+0xac..+0xb9`**:
    `0x141c9d2a3 0F 10 83 AC 00 00 00 movups xmm0,[rbx+0ACh]` /
    `0x141c9d2aa 0F 11 45 64 movups [rbp+64h],xmm0` (both bytes verified). It then calls
    `0x141cceff0` to update the object's bounds (`0x141c9d2ae`).
- **A Projected decal is skipped by the decal-mesh draw pass**: the decal object's draw helper
  `0x141ccef10` only draws type 0, 1 and 3 (`i[q[arg1+0x38]+8] == 0/1/3` at `0x141ccef69..73`); type 2
  returns at `0x141ccefd7`. Instead `0x141cced50` pushes type-2 decal objects into the decal manager
  `[0x1462bc6e0]` list at **`+0x90/+0x98`** (`0x141ccee92..eb0`). Terrain-Baked (type 3) goes to a separate
  path (`0x141d89e50`, manager `+0x78/+0x80`), and type 0/1 stay in the material-keyed lists.

### 9.3 Per-view collection into the lighting decal constants (PROVEN)

- Table hook **`0x141d8d7c0`** (slot `0x1451fc8d8`) tail-calls the light/decal renderer **`0x141e45020`**
  with `arg4 = [0x1462bc6e0]+0x90` (`0x141d8d7d3..e9`). `0x141e45020` calls **`0x141e45b30`** which walks
  `arg4` (stride 8 pointers to decal objects):
  - picks only objects whose `q[obj+0x38]` exists and has type `i[+8] == 2` (`0x141e45fa6..fb0`), i.e. FVK;
  - computes `f6 = 0x141e48f40(FVK+0x38, 0x1450ec5f0 (1,1,1,0), f[FVK+0x60], view+0x10, t3)`
    (`0x141e45fd0`), then `t30 = clamp((f6 - 0.01) / 0.09, 0, 1)` (`0x141e45ff8`);
  - appends one **80-byte record** into renderer vector `arg1+0x50` (cap **819** records:
    `(end-start)/80 <= 819` at `0x141e462ac`; point lamps 2048×36 B, spot lamps 1365×52 B are the other
    two vectors):
    | record offset | value (from FVK object) | instruction |
    |---|---|---|
    | `+0x00..+0x0b` | position xyz (`FVK+0x38..0x40`) | `0x141e4604a..54` |
    | `+0x0c..+0x1b` | rotation quaternion (`FVK+0x44..0x53`) | `0x141e46054..58` |
    | `+0x1c/+0x20/+0x24` | colour r,g,b = `pow(FVK+0x14/+0x18/+0x1c, 2.2)` | `0x141e4605c..70` |
    | `+0x28` | alpha = `t30 * f[FVK+0x20]` | `0x141e46075` |
    | `+0x2c/+0x30/+0x34` | extents xyz (`FVK+0x54/+0x5c`) | `0x141e4607b..88` |
    | `+0x38` | radius (`FVK+0x60`) | `0x141e4608b..8e` |
    | **`+0x3c..+0x4b`** | **`TexCoords` float4 (`FVK+0x64..0x73`)** | `0x141e46091 0F 10 47 64` load, `0x141e4609b 0F 11 43 3C` store |
    | `+0x4c` | `f6` (influence/fade priority) | `0x141e46095` |
  - `0x141f29d00` sorts the 80-byte records **descending by `record+0x4c`** (quicksort on 0x50-byte elements,
    insertion cut 2640 B; `0x141f29e64` compares `f[+0x4c]`), then renderer upload slots take the three
    vectors (`0x141e45324..` vt2 calls).
- The shader side is the **lighting cluster decal buffer**, not `decal_pbr.fx`:
  `constants_light.fxh:38-40` has `cbuffer cbDecals : register(b6)` with `float4 cDecals[4096]`,
  `FLOAT4_PER_DECAL 5` → **max 819 decals**, struct `Decal` in `functions_light.fxh:65-73`
  (`Position, Radius, Rotation, Color, TexCoords, Extents`; `GetDecal` at :140-152), consumed by
  `ApplyDecals` in `functions_lighting_base.fxh:429+`. **Which code binds the material's ShaderID 1
  textures (`cDecalDiffuseTex`/`cDecalNormalTex`/`cDecalMetallicTex`) for a projected decal was not traced
  (UNKNOWN); the 80-byte record fields are proven as above.**

### 9.4 What `TexCoords` does in the shader (PROVEN formula)

`functions_lighting_base.fxh:469-476`, inside `for (d < lights.NumDecals)`:

```hlsl
// positionOS = RotateWithQuaternionInverse(worldPos - decal.Position, decal.Rotation)
//              / decal.Extents (per axis); reject if any(1 - abs(positionOS) < 0)
float2 texCoords = decal.TexCoords.xy
                 + (positionOS.xz * float2(0.5, -0.5) + 0.5) * (decal.TexCoords.zw - decal.TexCoords.xy);
float2 atlasSizeFac = saturate(decal.TexCoords.zw - decal.TexCoords.xy)
                    / (decal.Extents.x + decal.Extents.z) * 0.9;
// dx = ddx(positionOS.xz in WS rotated backward) * atlasSizeFac.x, same for dy
```

- `TexCoords.xy` = **UV minimum** `(u0,v0)`, `TexCoords.zw` = **UV maximum** `(u1,v1)`.
  For birdscat `(0,0,0.15,0.10)`: the diffuse, normal and metallic samples use only
  **u ∈ [0, 0.15], v ∈ [0, 0.10]** of the atlas/material texture (a 15 % × 10 % crop at the top-left),
  and mip selection scales derivatives by `(0.15,0.10) / (0.2+0.2) * 0.9`. The viewer showing the whole
  picture uses `0..1` instead; the game never shows the whole noise atlas for this decal.
- Full `ApplyDecals` rule (1800): skip if `distance(decal.Position, worldPos) > decal.Radius`;
  `faceNormalOS = RotateWithQuaternionInverse(faceNormalWS, Rotation)`, `d = dot(faceNormalOS,
  float3(0,1,0))`, skip if `d < 0.4`; `fading = smoothstep(0.4, 0.6, d)`; reject outside the box
  `[-Extents, +Extents]` (scaled coordinates `1 - abs(positionOS) < 0`); sample diffuse/normal/metallic at
  `texCoords`; `decalDiffuse *= decal.Color; decalDiffuse.a *= fading`; `lerp(Albedo, diffuse.rgb,
  diffuse.a)`, `lerp(Metallic, metallic.r, diffuse.a)`, then normal/gloss blending; it is applied to every
  lit opaque surface inside the box (ground, models, props), unlike the flat `decal_pbr` meshes.

### 9.5 Viewer status and limits

- Rust `rust/files/src/parts.rs::decals` (line ~1156) and `rust/files/src/material.rs::Turn::of_decal`
  (lines ~157-166) handle all DECAL nodes alike: `Terrain-Baked` → `Turn::Baked`; `Vehicle`/`Projected`
  fall through to the flat `Decal`/`OverStreets` pass (with `OnStreets 1` → `OverStreets`), drawn as a flat
  plane with Extents and the material's `decal_pbr.fx`-style path; `TexCoords` is not read anywhere in
  `rust/` or `app/` (only `Extents` in `app/package_glb.py::decal_matrix`, lines 615-640). So the birdscat
  projected decal currently appears as a flat full-texture plane in the decal pass, whereas the game
  performs a box-projected blend in deferred lighting (`ApplyDecals`, `cDecals` b6) over a 15 % × 10 % crop.
- Gaps for exact 1800 projected decals: (1) no deferred `ApplyDecals` decal-lighting path/cluster buffer;
  (2) `TexCoords` UV rect + `atlasSizeFac` mip derivatives; (3) box extents/fading/face-normal rule and
  quaternion transform; (4) 819 cap and descending `+0x4c` priority sort; (5) which bound material
  textures feed `cDecalDiffuseTex/NormalTex/MetallicTex`; (6) `f6` calculation inputs (view `t3`,
  constant `0x1450ec5f0`, `0x141e48f40` lamp-visibility formula reused).
- Residual UNKNOWNs: source of FVK `+0x14/+0x18/+0x1c/+0x20` colour/alpha (set on the runtime object by
  material/config copy code not traced here); exact renderer pass/pipeline that uploads `arg1+0x50` into
  `cbDecals` b6 and binds the three decal textures; how `f6`/`+0x4c` priority interacts with clustering;
  whether any tool or export path needs projected decals; `FVK/FVG` class names are obfuscated RTTI
  (`.?AUFVK`/`.?AUFVG` at `0x145f74310`/`0x145f74260`).

## 10. Terrain-Baked decals: bake into the terrain node (job 32, 2026-12-27, installed exe + shipped data)

This completes the engine side of the `Terrain-Baked` DECAL type (type index 3, ShaderID 2): it is **never drawn
as a mesh**; the terrain manager paints it into the node's bake textures through `terrain_baking.fx`
technique 4 `TerrainBakeDecal` (rendered from four RT_TERRAIN_BAKE targets, 512²/256² etc; §2.2 and
`ANNO1800-TERRAIN-MAP.md` §5 keep the target-format details). Shipped count (verified today on 7,927 `.cfg`):
67 `<Type>Terrain-Baked</Type>` DECAL entries in 67 files, all ShaderID 2; `NORMAL_ENABLED 1` in all 67,
`HEIGHT_MAP_ENABLED 1` in 62, `ARCTIC_SHADING_ENABLED 1` and `ICE_SNOW_ENABLED 1` in 18 each.

### 10.1 Collection and node gate (PROVEN)

- **`0x141de5840`** (`CTerrainBakeNodeChunk`, 1,908 B) gates a bake node/chunk:
  `job+0x2c & 0x04000000`, non-null `+0x10/+0x18/+0x20` (node page/material data), `IsReady 0x141de5fc0`
  (`0x141de58ab`), engine device `vt16(0)` (`0x141de58c4`), `CheckMaterialsLoaded 0x141dd67d0`
  (`0x141de58d6`); then calls **`BakeMaterials 0x141de6d00`** (`0x141de5dcc`), waits/finishes
  (`0x141de5f0e` runs technique 5 via `0x141d9ef70(DAT_1462bc690, effect, 5)` for mip generation).
- **`0x141de6d00`** (1,891 B): waits bake job `node+0x198` (`0x141db3080(node+0x198, 7, ...)`,
  `0x141de6d6d`), binds material-map mip textures (`0x141dcfe00` page lookup and vt2 slots), then draws
  terrain splats from the material-set records (`terrain+0x2d8` stride 0x120) — grit-off first via
  `0x141de7470` (`0x141de6f89`), grit-on second via `0x141de76a0` (`0x141de70ee`).
- After splats the same function calls **`CollectGroundMaterials 0x141de7e60(node, true)`** and then
  **`(node, false)`** (`0x141de718e`, `0x141de7198`); each fills the node's decal list (`node+0x1e0` vector
  of pointers; `node+0x1e8` end). If the list is non-empty it waits job `node+0x198` (`0x141de72ed`), asks
  the terrain effect for **technique 4** (`0x141cdd150(q[node+8], 4)` at `0x141de733a` — `TerrainBakeDecal`),
  begins the technique (`0x141cdd240` at `0x141de7373`), walks the collected descriptors calling
  **`BakeDecal 0x141de8100(node, q[it])`** (`0x141de739b`), closes the technique (`vt6`, `0x141de73b1..d1`)
  and flushes (`0x141c8b7f0` / `0x141c8b680`).
- **`0x141de7e60`** (671 B) `CollectGroundMaterials`:
  - rejects bake nodes larger than **64 WS** (`if f[node+0x220] > 64`, constant `0x14550ddac` = 64.0);
  - spatial query **`0x141d121e0(query, &min, &max, 8)`** (`0x141de7f05`) with the node box at
    `node+0x208/+0x210/+0x214/+0x21c` and height span **-128..+128** (`0x14550e2a8` = -128,
    `0x14550de08` = 128; `0x141de7ed7/e4`);
  - iterates the returned decal objects and keeps only those whose runtime config/type at
    `q[obj+0x30]` has **`i[+8] == 3`** (`0x141de7f74`, Terrain-Baked); other decal types are ignored;
  - looks up the node's map `node+0x1d0` by the object's id `q[obj+0x50]` (`0x141de7f93..809a`), allocates a
    **136-byte descriptor** (`0x1443d5968(136)` at `0x141de802a`), copies the decal transform/placement
    (`+0x38..+0x54`, 12 floats; `+0x50` id), and calls **`CTerrainGroundMaterial::Bind 0x141de8470`** at
    `0x141de80a1` with the material pointer;
  - attaches descriptors whose byte `+0x84` bit 0 is set to the node list (`node+0x28/+0x30`,
    `0x141de80bd..cd`) and puts the node into `node+0x1e0`; descriptors are drawn later by `0x141de8100`.

### 10.2 Material bind `0x141de8470` (PROVEN fields)

`0x141de8470` writes the ground-material struct at `arg2` (called with `descriptor+0x40`); it only accepts the
terrain decal shader:

- Wide-string compare against **`decal_terrain.fx`** at `0x145201b38` (length 16, backward wide comparison at
  `0x141de84c5..84f1`) sets bit 0 of byte **`+0x44`** (valid); if not valid it returns without reading the rest.
- Shader flags byte **`+0x40`** (same bit values as `terrain_baking.fx:20-23` `TDB_*`):
  `NORMAL_ENABLED` → bit 0 (1) (`0x141de8511`, tag `0x1451ec8f0`), `HEIGHT_MAP_ENABLED` → bit 1 (2)
  (`0x141de8528`, tag `0x1451eac58`), `ICE_SNOW_ENABLED` → bit 2 (4) (`0x141de853f`, tag `0x145201b20`),
  `ARCTIC_SHADING_ENABLED` → bit 3 (8) (`0x141de8556`, tag `0x145201bb8`); all through bool reader
  `0x141de8780` (effect-param block lookup).
- **Parameters** (effect-param lookup `0x141ecca20` + float reader `0x141de8800`):
  `cDiffuseColor` rgb → `+0x20/+0x24/+0x28` (default 1,1,1 when param type != 8, `0x141de8668..86a5`);
  `cDiffuseOpacity` → `+0x2c` (`0x141de86bf`); `cGlossinessFactor` → `+0x30` (`0x141de86d3`);
  `cHeightFactor` → `+0x34` (`0x141de86e7`); `cIcyness` → `+0x38` (`0x141de86fb`); `cSnowness` → `+0x3c`
  (`0x141de870f`).
- **Textures** → resource handles via `0x141de8880`: `cModelDiffTex` → `+0x08`, `cModelNormalTex` →
  `+0x10`, `cHeightMap` → `+0x18` (`0x141de8723/36/49`; missing = 0). It returns the height handle.

### 10.3 Bake draw and shader output (PROVEN)

- **`0x141de8100`** (878 B) per descriptor: if `byte[arg2+0x5c] & 1`, writes `cbTerrainBaking`:
  `i[node+0x168] = byte[arg2+0x58]` (`cTrnDecalMaterialFlags` ← `TDB_*` flags), matrix rows
  `arg1+0x16c..` from descriptor `arg2+0x38..+0x54` (`cTrnDecalWorldMtx`, 3 rows: `0x141de8146..8186`),
  node pos/size from `node+0x1f8/+0x220` (`0x141de8192/98`); binds the three textures from descriptor
  `+0x20/+0x28/+0x30` via renderer `vt2` slots `+0x20/+0x38/+0x28` (`0x141de81b5/1d3/1f1`), calls
  `0x141e0f100` to upload the constant buffer (`0x141de839a`), and draws **technique 4**
  (`renderer.vt19(ctx, 4, 0)` at `0x141de83e8`); vertex shader makes the quad from `SV_VertexID` (no VB).
- **`terrain_baking.fx` `vsBakeDecal` (:481-520)**: vertex id bits → quad `positionOS.xz = texCoord-0.5`,
  world via `cTrnDecalWorldMtx`, island space via `IslandPositionToOS`, screen quad in the node via
  `(positionIS.xz - cTrnDecalNodePosIS.xy)/cTrnDecalNodeSizeIS *2 -1` (Y flipped), TexCoord V flipped.
- **`psBakeDecal` (:523-645)** outputs four RT_TERRAIN_BAKE targets for a descriptor:
  - `Color0` = diffuse.rgb (`saturate(tex(cDiffuseTexture) * cTrnDecalDiffuseColor)`), alpha =
    `diffuseAlpha * cTrnDecalDiffuseOpacity`;
  - `Color1` = **height** = `saturate(tex(cHeightTexture).r * cTrnDecalHeightFactor)` in rgb, alpha =
    `diffuseAlpha` only if `TDB_BAKE_HEIGHT` (flag bit 1) else 0. **A height-only Terrain-Baked decal only
    writes this target, so without a bake stage the viewer shows nothing of its intent**;
  - `Color2` = gloss (standard: `saturate(gloss * cTrnDecalGlossinessFactor)`; arctic: `(cIcyness,
    cSnowness,0)` or transparent), alpha `diffuseAlpha` (or 0 for arctic without ice/snow);
  - `Color3` (under `BAKE_NORMAL_MAP` define, compiled when `BAKE_NORMAL_MAP` tag is on in
    `InitTerrainBakingPass 0x141de8900`): normal from `cNormalTexture`, TS→WS, adapted to terrain normal
    via `SampleTerrainNormal`/`GetHiResPositionNormal`, island rotation, packed `*0.5+0.5`, alpha =
    `diffuseAlpha` if `TDB_BAKE_NORMAL` (bit 0) else 0; gloss may come from normal alpha.
  - `InitTerrainBakingPass 0x141de8900` adds defines `BAKE_HEIGHT_MAP` (`0x145201bd0`) when terrain
    settings `+0x174 || +0x176 || +0x177`, `BAKE_NORMAL_MAP` (`0x145201f88`) when `+0x175` (per §6 of
    `ANNO1800-TERRAIN-MAP.md`; also 0x141de8af0 creates `TerrainBakingDiff0/1`, `Normal0/1`, `Height0/1`,
    `Gloss0/1`, `TerrainBakingCompress`).
- The bake result feeds the terrain material/lighting and the terrain's own displacement mapping; the
  terrain renderer consumes the baked height/gloss/normal textures, not the decal quad (further per-node
  details remain in `ANNO1800-TERRAIN-MAP.md` §5).

### 10.4 Current viewer status (read-only, 2026-12-27)

- The **current Rust/Python viewer does not run the bake conditionally for Terrain-Baked decals**:
  `rust/files/src/parts.rs::decals` (~line 1156) puts every DECAL into the same path, marks
  `is_ground = kind in {terrain, terrain-baked}`, applies the material from `material::of_decal` and scales
  the plane by Extents; `rust/files/src/material.rs::Turn::of_decal` maps `terrain-baked` to
  `Turn::Baked` (an order slot only, line 161); `rust/files/src/surface_rules.rs` only reads
  `terrain_baking.fx` parameters; nothing uploads RTT_TERRAIN_BAKE textures or runs
  `TerrainBakeDecal`/`TerrainGenerateMip`/compression. Python `app/package_glb.py`/`glb_materials.py` likewise
  builds a blended decal plane with the material's opacity (`glb_materials.py:911` comment cites
  `terrain_baking.fx` colour), and `decal_type` only marks terrain/terrain-baked as ground.
- Consequences: the 67 Terrain-Baked decals (62 with height map, all normal-enabled, 18 arctic/ice-snow)
  appear only as translucent planes with their texture/opacity; height stamps, normal-stamp adaptation,
  gloss/ice/snow and the terrain's later receipt of them are **MISSING**. The old C# `Dx12Viewer`
  `ShippedTerrainBakeDecal` work described in §6/§5 is not part of the current Rust program; the engine
  path proven above is the target.
- Residual UNKNOWNs: how `CollectGroundMaterials`' `node+0x1e0` descriptor maps to the exact 4-node
  transform rows in some angle cases; the consumer of the returned 'height map' from `0x141de8470`; how
  `0x141de7e60`'s second (arg2=false) call differs from the first (both scan the same category, flags or
  gating not traced); exact linking of the runtime type-3 object (`0x141d89e50` pushes type 3 into
  `[0x1462bc6e0]+0x78`) to the spatial category-8 query results; full `0x141de8100` cbuffer offset map
  beyond the named `cTrnDecal*` fields.

### 10.5 What of it one sees differently on a single object (materials helper, 2026-12-27: all 67 files and `psBakeDecal` read)

- All 67 are files of their own with that one picture and no model; one is named by other `.cfg` (`gras_decal_02_colony01.cfg`, 5 times).
- **Order: right.** They are part of the ground, so under every other ground picture (`Turn::Baked` comes first).
- **Colour and opacity: right.** Alpha x `cDiffuseOpacity` (0.139 to 1).
- **Highlights: were wrong.** `cGlossinessFactor` is 0 in 65 of 67 (0.2 in two snow pictures). The ground is lit with `BRDF_DISABLE_SPEC_ON_ZERO_GLOSS` (`terrain.fxh:134`): no highlight at gloss 0.
  Our picture was lit by the rules of `decal_terrain.fx`, which does not ask for that, so it had a grey shine. In 117 the ground has the same rule, proven there on its own
  (`deferred_shading.fx:221`, `terrain.fxh:2069`). Mended in the copy (`shaders.rs`, `fades`), not built yet.
- **Height: nothing to see.** All 67 name `default_height.png`; the ground of the viewer is no landscape.
- **12 have opacity 0** (6 `arctic_ground_norm`, 6 `ice_cracks`): the game paints only their normals and their ice and snow into the ground. We draw nothing there; now that is told. MISSING.
- **Normals of the 18 half-clear ones** are painted with the alpha of the picture alone, not with the opacity, so the ground that shows through has the relief too. Ours has it only on the
  picture's own colour. An alpha cannot mend that: the colour behind has to be multiplied by the light on the new normal over that on the old one (a way of blending in `rust/render`). CLOSE.

### 9.6 Checked against the exe and all shipped files (renderer chat, 2026-12-27)

- Right: reader, copy, record and formula (9.1 to 9.4); `functions_lighting_base.fxh:474` says the same.
- **Which picture (was UNKNOWN): not the one of the material.** The light renderer loads three pictures by name,
  `data/graphics/shared_textures/decals/decal_atlas_01_diff.psd` / `_norm.psd` / `_metal.psd` (`0x141e44a90`: `0x141e44de3`,
  `0x141e44e50`, `0x141e44ebd`); `cDecalDiffuseTex` is bound in `0x141e45400` (`0x141e457b4`). All three ship. INFERRED from the
  names and the same renderer: that the loaded pictures are the ones bound; the way between the two was not followed. The
  `noise01.png` in birdscat.cfg is then not seen in the game.
- Kinds of the 3,573 ground pictures: Terrain 3,497, Terrain-Baked 67, Vehicle 7, **Projected 2**: `birdscat.cfg` (cut
  0 0 0.15 0.10) and `data/graphics/quest/objects/wreckage/wreckage_01.cfg` (whole, extents 0.5 / 0.25 / 0.5, material
  `default_model_diffuse.png`). Every other one shows the whole picture, so no building shows a wrong cut today.
- `birdscat.cfg` stands in no other .cfg. assets.xml names it for asset 110961 `Anarchy_RiotSpread` (Projectile); asset 140668 `AnimalGlobalDesc`
  names another path, `data/graphics/effects/decals/bird_scats/bird_scat/birdscat.cfg`.
- Viewer: MISSING. Both were drawn as a flat square with the picture of their material, which the game does not show. Since 2026-12-27 (in the copy, not built yet) `parts.rs` leaves them out and tells it.
