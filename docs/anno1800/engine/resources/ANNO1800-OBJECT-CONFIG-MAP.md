# Anno 1800 object config map (.cfg / .prp / .brp)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Populations](#populations)
- [Engine loader (from dispatch doc, not in batch)](#engine-loader-from-dispatch-doc-not-in-batch)
- [Chain and structure](#chain-and-structure)
- [Material keys — which are real](#material-keys--which-are-real)
- [.prp serializer](#prp-serializer)
- [DECAL nodes](#decal-nodes)
- [1800 CConfigManager, .cfg loader and node factory (job 39, 2026-12-27, installed exe + shipped data)](#1800-cconfigmanager-cfg-loader-and-node-factory-job-39-2026-12-27-installed-exe--shipped-data)
<!-- contents: end -->

Anno 1800 object configuration files: populations, engine loader, chain, material keys, the .prp serializer and DECAL nodes. Facts migrated from the Old docs are leads until re-proven in Anno1800.exe and the shipped files (AGENTS.md 3); each keeps its old label and source.

## Populations
- .cfg: 7,927 files / 156,481,998 B; all parse; 7,221 with drawable node (MODEL/PROP/FILE); 668 only non-drawable; 38 MAIN-only placeholders (emptydummy.cfg, irrigation_channel_empty_01); 24 distinct ConfigTypes of the engine's 31; 396 tag names; 4,135,054 occurrences; engine-table load 261,955 config nodes — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:64-76
- .prp 3,405 text (127,555 elements, 167 names); .brp 3,424; .cfg 4,127,127 elements, 390 names (+root = 4,135,054; 6 extra names = 5 self-closing + empty root) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:85-99
- MODEL nodes: 20,824 (independent tokeniser) vs 19,603 (engine-table load); counting-scope difference — [OPEN, contradiction recorded] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:107-108, :821, :856-858
## Engine loader (from dispatch doc, not in batch)
- 31-entry ConfigType table 0x145f047c0; <Config> list reader 0x141c98090; factory 0x141e5a9f0; vtable[+0x38] serializer; 28 per-type serializers; base serializer 0x141c96fc0 — [LEAD (dispatch doc)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:8-10, :135-136, :853-854
- MATERIAL serializer 0x141ca8e70 (vtable slot 0x1451ee568, getter 0x140842c20 MOV EAX,0xc) reads only Name (+0x20, DAT_145050348), ShaderID/ShaderIndex (+0x40), VertexFormat (+0x48), NumBonesPerVertex (+0x68), material/technique +0x70 (FUN_141ec99b0); 209 shader-parameter tags read elsewhere (NOT FOUND); older claim "mesh descriptor" superseded — [CONFIRMED (dispatch) / NOT FOUND] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:390-392; Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:513-515, :879
- MAIN serializer 0x141cc5e30 does not read AdditionalData — [LEAD (dispatch)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:359-360
- VISIBILITY_TRANSFORM serializer FUN_141ccb370 (Conditions +0x18, AnimationTime +0x20, AnimationMode +0x24) — [LEAD] — src: Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:550-551
- NumBonesPerVertex clamped to 16 → define NUM_BONES_PER_VERTEX (FUN_141ca86b0) — [LEAD] — src: Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:505
- DECAL serializer: FUN_141c9f530 (stores Extents +0xa0/+0xa8) vs dispatch doc (not among the 28 callers of 0x141c96fc0, NOT FOUND) — [OPEN, contradiction recorded] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:736-738, :819, :851-855
## Chain and structure
- Chain: .a7m AreaManagerData StaticPlacements → assets.xml GUID/Variation → .cfg MAIN → Models/MODEL → Materials/MATERIAL + FileName .rdm; PropContainers/PROPCONTAINER → Props/PROP (FileName .prp|.cfg, Position.*, Rotation.x/y/z/w, Scale.*) — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:112-125
- A .cfg holds several MODELs with different materials; cutout MODELs; anim/*.rdm and *_cloth.rdm clips/cloth named but not posed surfaces — [CONFIRMED (shipped files)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:160-166
- Cutout volume example quay_system_02_element_02_var_02.cfg: second MODEL ShaderID 5, VertexFormat P4h, CUT_OUT_WATER 1, CUT_OUT_TERRAIN 0, no texture key — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:190-215
- Mining-blocker MODEL 1x1_ground_decal_01_lod0.rdm ShaderID 18, Scale 21.838013, no texture key — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:182
- Tag coverage per ConfigType (MATERIAL 1,236,631, PROP 731,542, SEQUENCE 536,846, ORIENTATION_TRANSFORM 452,419, MODEL 221,045, ANIMATION 186,000, MAIN 174,390, PARTICLE 129,929, DECAL 108,704, FILE 76,498, PROPCONTAINER 69,839, COLOR_TRANSFORM 61,818, LIGHT 58,164, VISIBILITY_TRANSFORM 21,545, ANIMATION_TRANSFORM 18,577, CLOTH 15,803, BONELINK_TRANSFORM 7,458, DAYNIGHT_TRANSFORM 7,194, DAMAGE_TRANSFORM 4,263, DISTANCESCALE_TRANSFORM 3,360, COLLISION 2,487, UNEVENTERRAIN_TRANSFORM 1,668, OBJECTLINK_TRANSFORM 904, BILLBOARD 43) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:271-298
- MATERIAL keys and counts (layout ShaderID/VertexFormat/NumBonesPerVertex 27,591; terrain adaption, environment, dye/scroll/glow/AO, parallax/height, water cutout, wind ripples, opacity/shadow/pass flags LATE_PRE_DEPTH 1,313, logo/rim/ripples/atlas, cloth textures, water, terrain-baked decal cDiffuseOpacity/cHeightFactor 67, arctic 43, planet water, low-poly, frame cycle, planet) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:305-353
- MAIN keys one per file: RenderPropertyFlags, Center.xyz, Extent.xyz, Radius, Mass, Drag, MeshCenter.xyz, MeshExtent.xyz, MeshRadius; SimplygonFlags 1,656; AdditionalData 651 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:357-360
- Self-closing tags: 63 in 2 .cfg (monument_01_05.cfg 61, ambulance rear 2): <Name/> 29, <ColorGraph/> 13, <LightTexture/> 13, <TextureAtlas/> 7, <FileName/> 1; 0 in .prp — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:588-590
- Reachability: placement.config 20,425 refs / 0 unresolved; placement.mesh 22,814; placement.texture 18,432; prop.resource 65,788 (272 unresolved: flower_earth_diff.psd, palmtree.psd, addon01 prop_atlas_2k_diff) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:764-779
## Material keys — which are real
- FUN_141ca9ff0 literals: cOpacity 0x1451eabf8 (+0x60), DIFFUSE_ENABLED 0x1451eac70, cModelDiffTex 0x1451ea598, HEIGHT_MAP_ENABLED 0x1451eac58, USE_DISPLACEMENT_MAPPING 0x1451eac98, ALPHA_BLEND_ENABLED 0x1451eac80; looked up via FUN_141ecca20(materialXmlNode, key) — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:398-408; Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:806-808; Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1252-1254
- Exe literal scan: 32 census names bounded (cOpacity, DIFFUSE_ENABLED, DOUBLE_SIDED, METALLIC_TEX_ENABLED, NORMAL_ENABLED, cGlossinessFactor, HEIGHT_MAP_ENABLED, ALPHA_BLEND_ENABLED, USE_DISPLACEMENT_MAPPING, SELF_SHADOWING_ENABLED, cNightGlowMap, cSeparateAOTex, ENABLE_ARCTIC_SHADING, DISABLE_PLANT_GLOSSINESS, cWindRippleTex, cModelDiffTex, cModelNormalTex, cModelMetallicTex, cPropDiffuseTex, cPropNormalTex, VertexFormat, MeshFileName, AlwaysVisible, Indestructible, ForceHighResShadow, ForceZPrePass, EnableReflection, DisableReviveDistance, ShaderID); cAlphaRef/GLOW_ENABLED/cEmissiveColor/PARALLAX_MAPPING_ENABLED/… 0 hits — [CONFIRMED (scan)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:410-421
- Shipped .fx comments: identifier = config key ("Naming of the constant for compatibility reasons with all old CFGs", prop_plant.fx:202/210/218, prop_terrain.fx:51); cAlphaRef/GLOW_ENABLED/cEmissiveColor real keys via effect declarations (older "invented keys" claim superseded) — [CONFIRMED (shader)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:423-448, :813
- cAlphaRef declared prop_plant.fx:125, prop_terrain_object.fxh:91, prop_decal_detail.fx:85, cloth.fx:79, decal_generate_detail.fx:16, model_frame_cycle.fx:85 (default 0.3, 0.01..0.99); GLOW_ENABLED model_materials.fxh:269-275 default true; cEmissiveColor :277-286 color(2.0) — [CONFIRMED (shader)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:440-444
- Not shipped keys: cUseTerrainTint, ALPHA_REF, UV_* — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:450-454
- Census tables of consumed and ignored keys with .prp/.cfg counts and shader evidence (Type, VertexFormat, MeshFileName, AlwaysVisible, Colors/Count, DIFFUSE_ENABLED, GLOW_ENABLED, NORMAL_ENABLED, METALLIC_TEX_ENABLED, cAlphaRef, DOUBLE_SIDED, cOpacity, …; PARALLAX_MAPPING_ENABLED 5,037 files, HEIGHT_MAP_ENABLED 5,173, WIND_RIPPLES_ENABLED, NIGHT_GLOW_ENABLED 5,700, PROP_TINT_ENABLED 486, cAlignToTerrainNormal 768, cTexScrollSpeed, DYE_MASK_ENABLED, SEPARATE_AO_TEXTURE, cUseLocalEnvironmentBox, WATER_CUTOUT_ENABLED 5,254, cAdjustToTerrainHeight 473) — [CONFIRMED (data + shader)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:458-518
- Root flags EXE-proven: Indestructible, ForceHighResShadow, ForceZPrePass, EnableReflection, DisableReviveDistance, ShaderID — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:522-529
- 14 .prp section markers (Common, Glow, WindRipples, Wind, TerrainIntegration, Environment, ShinySpots, TerrainAdaption, BackFace, Transparency, TiledTint, TerrainMaterial, ShadowNoise, Arctic) are single elements, not containers — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:533-542
- cAlignToTerrainNormal (vertex alignment, prop_terrain_object.fxh:200-207) ≠ cAdaptToTerrainNormal (skirt, prop_terrain.fx:92) — [CONFIRMED (shader)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:546-558
- Keys with no consumer found (cMetallic, cAmbientOcclusion, SCALE_BY_VERTEX_LUMINANCE, cTrunk/LeafWindDeflection, DISABLE_PLANT_SSAO, ENABLE_SHADOW_NOISE…, cTranslucency…, DISABLE_ALPHA_TO_COVERAGE, cGritEffect…, SPEC_OCCLUSION_*, cFlipBackfaceNormal, SCAO_ENABLED) — [OPEN] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:834-841
## .prp serializer
- `.prp` Prop serialiser FUN_141f05280 (+0x91 direction INFERRED): VertexFormat (0x1451eabd8, FUN_140077b40) +0x238 std::string; MeshFileName (0x145210458, FUN_140077c70) +0x48; AlwaysVisible 0x1451eb220 bit0 of +0x21, Indestructible 0x145210468 bit1, ForceHighResShadow 0x1452103f8, ForceZPrePass 0x145210410, EnableReflection 0x145210420 (bits 0–4 of +0x21); Material 0x1451f5dd8 then Materials 0x145173f50, per entry FUN_141ec99b0 over vector +0x68..+0x70; Colors 0x1451ea3dc (FUN_14008c250), Count 0x145070220 → +0x260, Color%d.r/.g/.b 0x1451ea3d0/0x1451e9fa8/0x1451e9f98 at *(+0x258)+i*0x10 (w 1.0f) — [CONFIRMED / INFERRED direction] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1247-1252; Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:792-804
- Type: index at +0x18 into 9-entry table 0x1451f17f0: SimplePBR, Plant, Grass, Pebble, Arctic, Decal, Terrain, "Decal Detail", Impostor (default 9); shipped counts 1,464/488/49/0/2/19/233/1,150/0 — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:596-610
- Loaders 0x141d0a860 (material set), 0x141edac80 (prop model); 3,389 .prp use <Materials>, 12 <Material> only — [LEAD / CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1254-1255; Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:815
- <Colors> palette: 326 non-empty; whether palette feeds per-instance colour and by what rule — [OPEN] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:635-666, :827-833
- .cfg ShaderID 13 distinct values (0,1,2,4,5,6,7,8,9,14,16,17,18); census mapping 6→model_decal.fx, 8→model_pbr.fx, 7→model_water.fx, 9→model_frame_cycle.fx, 4/5 cutout, 16/17 planet, 0 cloth; 1/2/14/18 unmatched — [INFERRED (data match)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:612-616, :817, :844-845
- `Arctic` (2 files) effect not established (no prop_arctic.fx) — [OPEN] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:606, :842-843
## DECAL nodes
- 2,570 .cfg with <Decals>; 3,573 DECAL nodes: Terrain 3,497 (ShaderID 1, OnStreets 2,387), Terrain-Baked 67 (ShaderID 2, 22), Vehicle 7, Projected 2 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:698-706
- Viewer reader 2026-12-15: `ObjectConfig.Collect` reads `<Type>Terrain-Baked</Type>` DECAL nodes into `ObjectConfig.BakedDecals` (materials with every scalar in `DecalFields`, `cHeightMap` in `ObjectMaterial.HeightPath`, effect `decal_terrain`) alongside the Terrain `Decals` list; `PlacementGraphic.BakedDecals` and `PropScene.BakedDecals` carry them to `TerrainBakeDecal` (see `ANNO1800-DECAL-MAP.md` §6). Terrain-Baked-only placements are kept by `IslandPlacementAssets` (`PL-DECAL-BAKED`) instead of being dropped as not drawable; Vehicle/Projected-only placements remain `PL-DECAL-OTHER`.
- Extents is half-size (Radius = |Extent|, mesh 3.576 across for Extent 1.788) — [INFERRED (one measured mesh)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:752-755

## 1800 CConfigManager, .cfg loader and node factory (job 39, 2026-12-27, installed exe + shipped data)

Fresh decode against the installed `C:\Program Files (x86)\Steam\steamapps\common\Anno 1800\Bin\Win64\Anno1800.exe` and shipped `maindata` (probe file `files\data\graphics\buildings\production\mining_01\mining_01_wooden_fence.cfg`: `<Config><ConfigType>MAIN</ConfigType>...<Models>/<Transformer>/<Materials>`). Every address, instruction and tag below is from the 1800 exe or 1800 data; no Anno 117 value is used. Labels follow `AGENTS.md` §3.

### 1. Manager object, global, vtables and layout

- **Singleton pointer** `[0x1462bc7e8]` — [PROVEN]. Written in the constructor at `0x141e54bbe`: `48 89 3d 23 7c 46 04` (`mov [rip+4667C23h],rdi` → `0x1462bc7e8`); the slot itself is in BSS (`not in the file`). Referenced from the manager factory `0x141c3dd70` and many runtime readers.
- **Type id / class / ctor / size**: manager type id `0x13`; class-name string `0x14520a040` = `43 43 6f 6e 66 69 67 4d 61 6e 61 67 65 72 00 00` `"CConfigManager"`; constructor `0x141e53930` (5029 bytes, start bytes `48 89 4c 24 08 55 53 56 57 41 54 41 56 41 57 48`), object size `0x4600` — [PROVEN]. The common manager factory `0x141c3dd70` case body calls the constructor at `0x141c3def1`: `e8 3a 5a 21 00` → `0x141e53930`.
- **Final vtables** — [PROVEN]. The constructor first writes intermediate/base vtables: `lea rax,[0x145207908]` at `0x141e53951` / `mov [rcx],rax` at `0x141e53958`, and `lea r12,[0x1452a4d98]` at `0x141e53966` / `mov [r14],r12` at `0x141e5396d`; it then overwrites them after base init:
  - Primary vtable **`0x145208810`** (`lea rax` at `0x141e539e9`: `48 8d 05 20 4e 3b 03`; `mov [rdi],rax` at `0x141e539f0`: `48 89 07`), 18 slots: `0x141e54ce0`, `0x14006b010`, `0x14006b010`, `0x141e55bb0`, `0x141e55ce0`, `0x14006b010`, `0x14004ee00`, `0x14004ee00`, `0x141e56680`, `0x14004ee00`, `0x141e56a30`, `0x141e56c80`, `0x141e56d40`, `0x141e56ef0`, `0x14004ee00`, `0x140068c00`, `0x141e56fd0`, `0x141e57050`.
  - Second base vtable **`0x1452088a8`** (`lea rax` at `0x141e539f3`: `48 8d 05 ae 4e 3b 03`; `mov [r14],rax` at `0x141e539fa`: `49 89 06`), 12 slots: `0x141f36b70`, `0x141fbef30`, `0x14004ee00`, `0x14006b010`, `0x14004ee00`, `0x141e59b70`, `0x141e5a810`, `0x141e5a860`, `0x14004ee00`, `0x14004ee00`, `0x141fbefc0`, `0x141e5a970`.
  - Slot meanings in that second vtable proven here: slot 5 `0x141e59b70` = `.cfg`/`.bfg` parse worker; slot 6 `0x141e5a810` = file-request completion (sets `+0x14` request bits); slot 11 `0x141e5a970` = config-rebuild callback (Rez load notification).
- **Constructor fields** — [PROVEN]:
  - `+0x00` primary vtable, `+0x08` second vtable (Rez base), `+0x10` embedded wstring `"CConfigManager"` (init `0x14004f460` called at `0x141e539e0`: `e8 7b ba 1f fe`).
  - `+0x30` 72-byte self-linked list node (`r1+0=r1+8=r1+0x10=r1`, word `+0x18=257`), `+0x40` int 0.
  - `+0x48` unordered_map (MAIN cache: sentinel `+0x50`, buckets `+0x60`, mask `+0x78`), `+0x88` unordered_map (ROOT cache: sentinel `+0x90`, buckets `+0xa0`, mask `+0xb8`).
  - `+0xc8..+0x118` path→config container; `+0x36c8..+0x3708` hash map (bucket count `0x1f`).
  - `+0x3708` MAIN runtime-instance pool (vtable `0x145204458`, stride `0x130`), `+0x3740` ROOT runtime-instance pool (vtable `0x1452044b0`, stride `0x58`), `+0x3748..+0x3768` free/active vectors.
  - `+0x3778..+0x43b7` = 56 pools of `0x38` bytes: 31 node pools + 25 instance pools (types 1–10 and transforms 16–30; see §3). At `+0x43b8` one more pool (vtable `0x145205730`, 6 slots `0x141f0f0d0`, `0x141f190f0`, `0x14008ff00`, `0x14008ffb0`, `0x141f191c0`, `0x1407d4780`; stored at `0x141e547a1` `48 89 08`; its slot 1 `0x141f190f0` allocates 2048 × `0x70`-byte elements = block `0x38008` with constructor `0x141dbb7f0`). Purpose of that pool beyond the proven layout: UNKNOWN.
  - `+0x4470` pointer to `CConfigManager::m_pPropertyCriticalSection` object (created by primary slot 3 `0x141e55bb0`; strings `"CConfigManager::m_pPropertyCriticalSection"` `0x14520a050`, `"data/config/engine/unit_scales/unit_scales.xml"` `0x14520a080`; file request `0x141f78490` at `0x141e55ca6`).
  - `+0x45f8` loader/helper object with vtable `0x1451f5a58` (created at `0x141e54bd1..cb9`); `+0x4538`, `+0x4550`, `+0x45a8`, `+0x45c8`, `+0x45d8`, `+0x45e8` further maps/objects (field-by-field meanings UNKNOWN).
- **Destructor / clear**: primary slot 0 `0x141e54ce0` → `0x141e54de0`; primary slot 4 `0x141e55ce0` loops and destroys all pools (pool `vt3`) plus cached configs — [PROVEN].

### 2. File resolution, two-file requests, load flow and readiness

- **Path resolver** `0x141e59210` (598 bytes) — [PROVEN]:
  - Normalizes the requested path: lowercases characters (call `0x140053610` at `0x141e592ee`, leaving a `X:` drive prefix intact), converts `\` to `/` (call `0x1400524b0` with 92/47 at `0x141e59316`); an already-existing path takes a pass-through branch.
  - Computes a 64-bit FNV-1a hash of the normalized bytes: constant at `0x141e5961b` `49 b8 b3 01 00 00 00 01 00 00` (`mov r8, 100000001B3h`), loop at `0x141e59710` / `0x141e59630`.
  - Selects cache by `arg5`: `arg5 == 0` → map `+0x48` (MAIN cache, lookup mask `q[rsi+78h]` at `0x141e59724`; node type MAIN = 11); `arg5 != 0` → map `+0x88` (ROOT cache, mask `q[rsi+0A0h]` at `0x141e59644`; node type ROOT = 0). Miss creates a node with factory `0x141e5a9f0(mgr, type, 0)` at `0x141e5984e` (type chosen at `0x141e5983b..45`: `mov eax,0Bh; cmove edx,eax`, i.e. MAIN=11 when arg5==0 else 0), stores the path at node `+0x18` (`0x14004eec0`), inserts into the cache via `0x141f2a040` at `0x141e598d9` (`+0x48`) / `0x141e59931` (`+0x88`). (Call at `0x141e5994b` `e8 00 55 1f fe` is the insert helper.)
  - Swaps the extension `.cfg` → `.bfg` at `0x141e59a3e` (call `0x140054450`), then queues two loads through `0x141f78490`: the `.cfg` at `0x141e599bc` (request kind 0) and the `.bfg` at `0x141e59ac3` (kind 1). Inserts the config into the path map with `0x141f1aff0(mgr+0xc8, …)` and returns the config pointer.
- **Request completion** `0x141e5a810` (Rez slot 6) — [PROVEN]: reads the request opcode from `[rdx+50h]`; kind 0 executes `lock or byte [rcx+14h], 1` (`0x141e5a81f..823` bytes `f0 80 49 14 01`), kind 1 executes `lock or byte [rcx+14h], 2` (`0x141e5a82f` bytes `f0 80 49 14 02`). Then `0x141e5a83a..849`: if `(byte[+14h] & 4) == 0` and `(byte[+14h] & 3) == 3` it calls `[rax+18h]` (node `vt3`, ready/init). Node `+0x14` bits: bit 0 = `.cfg` delivered, bit 1 = `.bfg` delivered, bit 2 = ready/initialized. At `0x141e5a830` bytes are `80 49 14 02 0f b6 41 14 a8 04 75 10 0f b6 41 14 24 03 3c 03` and `0x141e5a844` `75 06 48 8b 01 ff 50 18`.
- **Parse worker** `0x141e59b70` (Rez slot 5) — [PROVEN]:
  - Top-level type gate: reads `[r14]` `vt1` (`call [rax+8]` at `0x141e59bc3`), accepts type `0x0B` (MAIN) or type 0 (ROOT) (`cmp eax,0Bh` / `je` at `0x141e59bb8..bbb`; non-MAIN calls `vt1`, `test eax,eax / jne 0x141e5a7d0`).
  - `.cfg`: takes buffer `[rbx+38h]`, constructs the PseudoXML parser `0x14008a4e0` at `0x141e59c27` (`e8 b4 08 23 fe`), builds the tree with `0x14008c860` at `0x141e59c89` (`e8 d2 2b 23 fe`), descends the root `"Config"` element with `0x14008c250` at `0x141e59cae` (`e8 9d 25 23 fe`), reads the top-level `<ConfigType>` and looks it up through `0x141e5d0b0`, then calls the MAIN/ROOT serializer `0x141cc5e30` at `0x141e5a51a` (`e8 11 b9 e6 ff`); preceding check `0x141e5a501` `e8 aa 2b 00 00 83 f8 0b`.
  - `.bfg`: FileDB field-id readers (`0x141e5df80` `<TempConfig>`, MAIN slot 8 override `0x141cc6140` for ProbeGrid/bfg fields, generic slot 8 `0x141c8baf0` → `0x141c97240`).
- **Node slot semantics** (proven examples) — [PROVEN]:
  - slot 0 destructor; slot 1 type-id getter (`CConfigNode::Type`; e.g. MAIN getter `0x1407d3510` bytes `b8 0b 00 00 00 c3`, FILE `0x1400d0b60` `b8 01 00 00 00 c3`, ROOT `0x140068c00` `33 c0 c3`, ORIENTATION `0x1407d3730` `b8 17`, UNEVENTERRAIN `0x1407d3790` `b8 1d`);
  - slot 2 validity check (`MAIN`/`ROOT` `0x141cc6a60`: requires type MAIN/ROOT and `(b[+14h] & 3) == 3` and valid child list via `0x141c96c20`);
  - slot 3 ready/init (`MAIN`/`ROOT` `0x141cc5cc0`; transforms `0x141c94fc0`: `lock or byte [rcx+14h], 4; ret`, bytes at `0x141c94fc0` `f0 80 49 14 04 c3 cc cc`);
  - slot 4 poll/tick (`MAIN`/`ROOT` `0x141cc6ab0`: state byte `+0xb4` 0→1→2; on done calls slot 5);
  - slot 5 finalize (`MAIN` `0x141ca83a0`);
  - slot 6 clear/reset (`MAIN`/`ROOT` `0x141ca8390` → `0x141cc5dd0` calls `0x141c96f40(+0x80)` to destroy children via `0x141e5c300`, then `0x141cc5b30` resets defaults; base reset `0x141c96f20` sets `+0x10=-1`, `+8=0`, `+0x14=0`);
  - slot 7 serializer (table in §4);
  - slot 8 binary `.bfg` field reader (`0x141c8baf0` → `0x141c97240`; MAIN override `0x141cc6140`; MODEL override `0x141cb0540`);
  - slot 9 property getter (`MAIN` `0x141cc7480`, `ORIENTATION_TRANSFORM` `0x141cb3720`, transform base `0x141cba4d0`);
  - slot 10 property setter/message (`MAIN` `0x141cc7590`, `ORIENTATION_TRANSFORM` `0x141cb37e0`, transform base `0x141cba530`);
  - slot 11 notify/child propagate (`MAIN` `0x141cc78b0`: loops children and calls child `vt11`; transform slot 11 is a no-op).
- **Creation/lifecycle helpers**: `0x141e570d0` resolves a path through `0x141e59210`, reads config type via `vt1`, calls the instance factory; `0x141e5d7f0` also uses `0x141e570d0` + instance; `0x141e5a970` (Rez slot 11) looks the config up in maps `+0x88`/`+0x48` and calls `0x141e5f470(mgr, config, request)` to rebuild live instances of a changed config; `0x141e58890` removes a config from map `+0x36c8` and returns it to its pool; `0x141e5c300` recursively destroys a node (slot 6 clear, frees children, pushes the node back to its per-type pool); `0x141e5c2c0` creates a node via the factory, sets `byte[+14h] |= 3`, calls `vt3` and `vt5` — [PROVEN].

### 3. Node factory, node pools, class table and instance pools

- **Node factory** `0x141e5a9f0` — [PROVEN]: `(mgr, typeIndex, parent)`. Range check at `0x141e5aa13`: `0f 87 53 17 00 00` (`ja` → `0x141e5c16c`, returns 0) rejects unsigned `arg2 > 30`. Switch over 0..30; each case selects its pool in the manager, allocates a block through pool `vt1` if the free vector is empty, pops the last free pointer; common tail at `0x141e5c168` (`4c 89 7b 08`) writes the parent/owner pointer `q[node+8] = arg3`; returns the node.
- **Pool template** (MAIN node pool `+0x3778`, allocator `0x141f13c10`): count 64 (`0x141f13c1d` `48 c7 02 40 00 00 00`), block size `0x5608` = `8 + 64 × 0x158` (`0x141f13c2d` `b9 08 56 00 00`), ctor `0x141ca8330` (`lea r9,[0x141ca8330]` at `0x141f13c53`), stride `0x158` (`0x141f13c5a` `ba 58 01 00 00`), count `0x40` (`0x141f13c5f` `41 b8 40 00 00 00`), bulk loop call `0x1443d612c` at `0x141f13c68`; `0x1443d612c` calls the constructor thunk per element via `[0x144eca7f8] = 0x144c0bbe0` (`jmp rax`). Every node pool uses blocks of `8 + count × stride` bytes — [PROVEN by the same pattern].
- **31 node classes** (ConfigType index, table order used by `ConfigType`, node pool offset in `CConfigManager`, node stride, constructor, final node vtable, slot-7 serializer):

| Idx | ConfigType | Node pool | Stride | Ctor | Final vtable | Slot 7 serializer |
|---:|---|---:|---:|---|---|---|
| 0 | ROOT | `+0x37b0` | `0x158` | `0x141cc5a20` | `0x1451ed970` | `0x141cc5e30` |
| 1 | FILE | `+0x3820` | `0x98` | `0x141ca12c0` | `0x1451ee890` | `0x141ca1540` |
| 2 | MODEL | `+0x3a18` | `0x1a0` | `0x141cafbe0` | `0x1451ee458` | `0x141cb04b0` |
| 3 | CLOTH | `+0x3a88` | `0x100` | `0x141c92fb0` | `0x1451efdf0` | `0x141c931b0` |
| 4 | PROPCONTAINER | `+0x3af8` | `0x98` | `0x141cbe660` | `0x1451ede10` | `0x141cbea50` |
| 5 | PARTICLE | `+0x38c8` | `0x118` | `0x141cb5d90` | `0x1451ee3e8` | `0x141cb6070` |
| 6 | BILLBOARD | `+0x39a8` | `0xe8` | `0x141c8e680` | `0x1451f0258` | `0x141c8ea80` |
| 7 | DECAL | `+0x3bd8` | `0x110` | `0x141c9e8a0` | `0x1451ef298` | `0x141c9f530` |
| 8 | LIGHT | `+0x3938` | `0xf8` | `0x141ca2840` | `0x1451ee738` | `0x141ca2c40` |
| 9 | COLLISION | `+0x3b68` | `0x78` | `0x141c94840` | `0x1451ef510` | `0x141c949a0` |
| 10 | SEQUENCE | `+0x3c48` | `0x60` | `0x141cc7f90` | `0x1451ecaa8` | `0x141cc8330` |
| 11 | MAIN | `+0x3778` | `0x158` | `0x141ca8330` | `0x1451ee598` | `0x141cc5e30` |
| 12 | MATERIAL | `+0x3858` | `0x80` | `0x141ca8410` | `0x1451ee530` | `0x141ca8e70` |
| 13 | ANIMATION | `+0x3c80` | `0x48` | `0x141c8b8a0` | `0x1451eff98` | `0x141c8ba80` |
| 14 | COLLISIONSHAPE | `+0x3cb8` | `0x38` | `0x141c94ea0` | `0x1451ef4a8` | `0x141c95020` |
| 15 | PROP | `+0x3cf0` | `0x80` | `0x141cba550` | `0x1451ee298` | `0x141cba7b0` |
| 16 | LOD_TRANSFORM | `+0x3d60` | `0x28` | `0x141ca3c00` | `0x1451eec40` | `0x141ca3cd0` |
| 17 | ANIMATION_TRANSFORM | `+0x3dd0` | `0x48` | `0x141c8d8b0` | `0x1451f0408` | `0x141c8da50` → `0x14f9141c0` |
| 18 | DAMAGE_TRANSFORM | `+0x3e40` | `0x30` | `0x141c9c0a0` | `0x1451eefc8` | `0x141c9c1a0` → `0x14f918080` |
| 19 | DESTRUCTION_TRANSFORM | `+0x3eb0` | `0x50` | `0x141ca02c0` | `0x1451ef128` | `0x141ca0420` |
| 20 | COLOR_TRANSFORM | `+0x3f20` | `0x40` | `0x141c95660` | `0x1451ef358` | `0x141c95780` |
| 21 | BONELINK_TRANSFORM | `+0x3f90` | `0x30` | `0x141c908e0` | `0x1451efca0` | `0x141c909d0` → `0x14f914ad0` |
| 22 | OBJECTLINK_TRANSFORM | `+0x4000` | `0x28` | `0x141cb29b0` | `0x1451ee078` | `0x141cb2a90` → `0x14f920a60` |
| 23 | ORIENTATION_TRANSFORM | `+0x4070` | `0x40` | `0x141cb2ff0` | `0x1451ee0e0` | `0x141cb3630` |
| 24 | PHYSICS_TRANSFORM | `+0x40e0` | `0x20` | `0x141cba3c0` | `0x1451ee230` | `0x141cba480` |
| 25 | VISIBILITY_TRANSFORM | `+0x4150` | `0x28` | `0x141ccb280` | `0x1451ecf50` | `0x141ccb370` |
| 26 | DISTANCESCALE_TRANSFORM | `+0x41c0` | `0x38` | `0x141ca0810` | `0x1451ee9d8` | `0x141ca0980` → `0x14f91dfb0` |
| 27 | RENDERFLAG_TRANSFORM | `+0x4230` | `0x28` | `0x141cbf120` | `0x1451edda8` | `0x141cbf1f0` |
| 28 | DAYNIGHT_TRANSFORM | `+0x42a0` | `0x28` | `0x141c9c6d0` | `0x1451eeda0` | `0x141c9c7c0` → `0x14f91acf0` |
| 29 | UNEVENTERRAIN_TRANSFORM | `+0x4310` | `0x28` | `0x141ccae50` | `0x1451ed0f0` | `0x141cbf1f0` |
| 30 | WATERWAVE_TRANSFORM | `+0x4380` | `0x28` | `0x141ccb780` | `0x1451ec5d8` | `0x141ccb850` |

  - The thunks at `0x141c8da50`, `0x141c9c1a0`, `0x141c909d0`, `0x141cb2a90`, `0x141ca0980`, `0x141c9c7c0` are 5-byte `e9` jumps (e.g. `0x141c9c7c0` `e9 2b e5 c7 0d` → `0x14f91acf0`; `0x141c8da50` `e9 6b 67 c8 0d` → `0x14f9141c0`; `0x141c9c1a0` `e9 db be c7 0d` → `0x14f918080`; `0x141c909d0` `e9 fb 40 c8 0d` → `0x14f914ad0`; `0x141cb2a90` `e9 cb df c6 0d` → `0x14f920a60`; `0x141ca0980` `e9 2b d6 c7 0d` → `0x14f91dfb0`). RENDERFLAG and UNEVENTERRAIN share serializer `0x141cbf1f0` (start bytes `48 89 5c 24 08 57 48 83 ec 20 48 8b da 48 8b f9`) — [PROVEN].
  - `MAIN` constructor calls base ctor `0x141cc5a20` and writes its vtable at `0x141ca8343` (`48 8d 05 4e 62 54 03` = `lea rax,[0x1451ee598]`) / `0x141ca834a` (`48 89 03`) — [PROVEN].
  - `FILE` constructor writes two vtables: `0x141ca12ee` (`48 8d 05 8b e2 54 03` → `0x1451ef580`) and `0x141ca1310` (`48 8d 05 79 d5 54 03` → `0x1451ee890`, `48 89 01`); its vtable chain is `0x1451efa38` > `0x1451ef580` > `0x1451ee890`; MODEL chain `0x1451efa38` > … > `0x1451ef8a0` > `0x1451ee458`; ROOT chain `0x1451efa38` > `0x1451ed970` — [PROVEN via ctor bytes/vtable table bytes at `0x1451ee598`, `0x1451efa38`, `0x1451ed290`].
- **Instance factory** `0x141e571b0` — [PROVEN]: `(mgr, typeIndex, config, parent)`; range check `0x141e571de` `0f 87 6c 14 00 00`; jump table at `0x141e571f7` `ff e2`; returns 0 for types 12 MATERIAL, 13 ANIMATION, 14 COLLISIONSHAPE, 15 PROP (no instance pools). Common tail `0x141e58648` (`4c 89 7b 08 4c 89 63 10`): `q[obj+8] = arg4` (parent), `q[obj+0x10] = arg3` (config pointer). MAIN case writes its active-index into `obj+0x128` at `0x141e572b5` (`89 83 28 01 00 00`); ROOT into `obj+0x50` at `0x141e57382`.
- **Instance pools** (manager offset / pool vtable / element stride) — [PROVEN]:

| Type | Pool offset | Pool vtable | Stride |
|---|---:|---|---:|
| MAIN | `+0x3708` | `0x145204458` | `0x130` |
| ROOT | `+0x3740` | `0x1452044b0` | `0x58` |
| FILE | `+0x37e8` | `0x145204508` | `0x40` |
| PARTICLE | `+0x3890` | `0x145204770` | `0xe0` |
| LIGHT | `+0x3900` | `0x1452046c0` | `0x70` |
| BILLBOARD | `+0x3970` | `0x145203fe0` | `0x48` |
| MODEL | `+0x39e0` | `0x145203f30` | `0xb8` |
| CLOTH | `+0x3a50` | `0x145204140` | `0xd8` |
| PROPCONTAINER | `+0x3ac0` | `0x145204090` | `0x90` |
| COLLISION | `+0x3b30` | `0x1452042a0` | `0x48` |
| DECAL | `+0x3ba0` | `0x1452041f0` | `0x70` |
| SEQUENCE | `+0x3c10` | `0x145204400` | `0x18` |
| LOD_TRANSFORM | `+0x3d28` | `0x145204d48` | `0x20` |
| ANIMATION_TRANSFORM | `+0x3d98` | `0x145204f58` | `0x38` |
| DAMAGE_TRANSFORM | `+0x3e08` | `0x145204ea8` | `0x20` |
| DESTRUCTION_TRANSFORM | `+0x3e78` | `0x1452050b8` | `0x28` |
| COLOR_TRANSFORM | `+0x3ee8` | `0x145205008` | `0x38` |
| BONELINK_TRANSFORM | `+0x3f58` | `0x145205218` | `0x28` |
| OBJECTLINK_TRANSFORM | `+0x3fc8` | `0x145205168` | `0x28` |
| ORIENTATION_TRANSFORM | `+0x4038` | `0x145204878` | `0x20` |
| PHYSICS_TRANSFORM | `+0x40a8` | `0x1452047c8` | `0x58` |
| VISIBILITY_TRANSFORM | `+0x4118` | `0x1452049d8` | `0x28` |
| DISTANCESCALE_TRANSFORM | `+0x4188` | `0x145204928` | `0x20` |
| RENDERFLAG_TRANSFORM | `+0x41f8` | `0x145204b38` | `0x20` |
| DAYNIGHT_TRANSFORM | `+0x4268` | `0x145204a88` | `0x28` |
| UNEVENTERRAIN_TRANSFORM | `+0x42d8` | `0x145204c98` | `0x20` |
| WATERWAVE_TRANSFORM | `+0x4348` | `0x145204be8` | `0x30` |

### 4. Serializer hierarchy, ConfigType dispatch and field map

- **Base serializer** `0x141c96fc0` — [PROVEN]:
  - Read arm reads `<ConfigType>` (`call 0x140077b40` at `0x141c9701b`; `0x141c97023` `48 8d 35 96 d7 26 04`), scans the 31-pointer name table `0x145f047c0..0x145f048b8` (order = index 0..30 above), compares with the node’s `vt1()`; accepts exact equality **or** XML index `0x0B` (MAIN) when the node type is `0` (ROOT) (`0x141c9709c..ae` `41 83 fe 0b 75 0e …`). Mismatch returns `al=0` (`0x141c970f7` `32 c0`); match returns `al=1` (`0x141c9720d` `b0 01`).
  - Write arm writes `table[vt1()]` as `<ConfigType>`.
- **List reader** `0x141c98090` — [PROVEN]: descends a list container by tag name, reads each child’s `<ConfigType>` (`0x141c9823d` / fallback `0x141c982a3`), scans the same table (`0x141c9838b` `4c 8d 35 2e c4 26 04`), compares with `0x1443d8d00` at `0x141c983d3`, computes the type index; calls node factory `0x141e5a9f0` at `0x141c9840a` (`e8 e1 25 1c 00`); if the factory returns non-zero calls slot 7 through `call r8` at `0x141c98428` (`41 ff d0`, `r8 = [vt+0x38]`), appends the node; after the loop writes the sibling index into each child `i[child+0x10] = i` at `0x141c98578` (`89 59 10`; size check at `0x141c9854e`). Unknown/`-1` `ConfigType` → factory returns 0 → the child is silently skipped (no serializer call, no append, no log).
- **Shared reader bases** — [PROVEN]:
  - Root base vtable `0x1451efa38`: slots `0x141c96bc0`, `0x140068c00`, `0x141c8bb10`, `0x141c94fc0`, `0x14006b010`, `0x14004ee00`, `0x141c96f20`, `0x141c96fc0`; slot 7 `0x141c96fc0` = ConfigType gate, slot 8 `0x141c97240` = default `.bfg` reader, slot 6 `0x141c96f20` = base reset.
  - Transform base vtable `0x1451ed290`: slots `0x141cca590`, `0x140068c00`, `0x141c8bb10`, `0x141c94fc0`, `0x14006b010`, `0x14004ee00`, `0x141cba460`, `0x141cca630` (slot 7 = transform base serializer `0x141cca630`).
  - File-like base vtable `0x1451ef580`: slot 7 `0x141c9b7c0` reads `Transformer` and `CollisionShapes`.
  - Material-transform base vtable `0x1451ef8a0` (`CConfigMaterialTransformData`): slot 7 `0x141c99d40` reads `Transformer`, `CollisionShapes`, `Materials`, `MaterialLODInfos`; it is the parent reader of MODEL, CLOTH, BILLBOARD, DECAL (each of those serializers calls `0x141c99d40` first).
- **MAIN / ROOT serializer** `0x141cc5e30` (both index 0 and 11) — [PROVEN]: calls the base gate, then:
  - `RenderPropertyFlags` at `+0x38`, masked on read with `and dword [rbx+38h], 0F430E80h` at `0x141cc5e80` (`81 63 38 80 0e 43 0f`); `SimplygonFlags` at `+0x3c`.
  - `Center.x/y/z` `+0x40/+0x44/+0x48`; `Extent.x/y/z` `+0x4c/+0x50/+0x54`; `Radius` `+0x58`; `MeshCenter.x/y/z` `+0x5c/+0x60/+0x64`; `MeshExtent.x/y/z` `+0x68/+0x6c/+0x70`; `MeshRadius` `+0x74` (fallback to Center/Extent when any mesh vector is missing); `Mass` `+0x78`; `Drag` `+0x7c`.
  - `AdditionalData` vector at `+0x80` read by `0x141c979f0(arg1, arg2, arg1+0x80)` (call at `0x141cc607e` `e8 6d 19 fd ff`), dispatching children by their type index through the plural-tag table `0x1451ef7a0..0x1451ef7f8` = `[0 Config, 1 Files, 2 Models, 3 Clothes, 4 PropContainers, 5 Particles, 6 Billboards, 7 Decals, 8 Lights, 9 Collisions, 10 Sequences, 11 Config]`: for each child element it enters `table[vt1()]`, calls slot 7, and leaves. Write arm loops entries 1..11.
- **FILE** `0x141ca1540`: base + `Transformer` `+0x18` list, `CollisionShapes` `+0x30` list, `Name` `+0x48`, `FileName` `+0x68`, `AdaptTerrainHeight` `+0x94` (bool) — [PROVEN].
- **MODEL** `0x141cb04b0`: parent `0x141c99d40` (`Transformer +0x18`, `CollisionShapes +0x30`, `Materials +0x48`, `MaterialLODInfos +0x60`), `Name +0x78`, `FileName +0x98`, `IgnoreRuinState +0x15a`, `Animations` list `+0xb8` — [PROVEN].
- **CLOTH** `0x141c931b0`: parent `0x141c99d40`; `Name +0x78`, `FileName +0x98`, `AdaptTerrainHeight +0xb8`, `UniqueSimulation +0xb9`, `AllowLocalWind +0xba`, `LocalWindDirection +0xbc`, `WindStrength +0xc0`, `Gravity +0xc4`, `LineSize +0xc8`; `CollisionIndex` list collected into vector `+0xd0..+0xe0` (int32 at `+0xd8`) — [PROVEN].
- **BILLBOARD** `0x141c8ea80`: parent `0x141c99d40`; `Name`, `Points`, `Count`/list, `Colors` (reader field offsets not enumerated in this job) — [PROVEN names].
- **DECAL** `0x141c9f530`: parent `0x141c99d40`; `Type` string matched against 4-entry table `0x1451ef270` (0 `Terrain`, 1 `Vehicle`, 2 `Projected`, 3 `Terrain-Baked`), stored `+0x78`; `Name +0x80`; `Extents.x/y/z +0xa0/+0xa4/+0xa8`; `TexCoords.x/y/z/w +0xac/+0xb0/+0xb4/+0xb8`; `OnStreets +0xbc`; `FadeDuration +0xc0`; `HasDetails +0xc4`; `DetailMeshEmpty +0xc5`; `DetailColorKey +0xc8`; `DetailColorTolerance +0xd4`; `DetailAlphaRef +0xe0`; `DetailDensity +0xe4`; `DetailScaleRange +0xe8` (two floats through `0x141c271c0`); `DetailTemplateFileName +0xf0` (file) — [PROVEN].
- **PROPCONTAINER** `0x141cbea50`: base + `Transformer +0x18`, `CollisionShapes +0x30`, `Name +0x48`, `VariationEnabled +0x68`, `VariationProbability +0x6c` (int), `AllowYScale +0x70`, `AdaptTerrainHeight +0x90`, `Props` list `+0x78` (PROP children) — [PROVEN].
- **PARTICLE** `0x141cb6070`: base + `Transformer +0x18`, `CollisionShapes +0x30`, `Name +0x48`, `FileName +0x68`; `TimeScale +0xcc`; `ReceiveShadows +0xd0`, `SoftParticlesEnabled +0xd1`, `EarlyPass +0xd2`, `IsEmitterBound +0xd3`, `UseDepthBias +0xd4`, `UseVeryHighDepthBias +0xd5`, `AdaptTerrainHeight +0xd6`, `DelayFadeOut +0xd7`, `AlwaysVisible +0xd8`, `DarkenAtNight +0xd9`; `WindImpact +0xdc`; `Color +0xe0` (color reader `0x141c240f0`); `Alpha +0xec`; `TextureAtlas +0xf0` — [PROVEN].
- **LIGHT** `0x141ca2c40`: base + `Transformer +0x18`, `CollisionShapes +0x30`, `Type +0x48`, `Name +0x50`, `Range +0x70`, `Falloff +0x74` (read post-step clamps to 2), `Diffuse.r/g/b/a +0x78/+0x7c/+0x80/+0x84`, `Theta +0x88`, `Phi +0x8c` (tag string at `0x1451eb134`), `CastShadows +0x90`, `Volume +0x94`, `LightTexture +0xa0`, `GraphDuration +0xc8`, `ColorGraph` vector `+0xd0` via `0x141cf7f60` (element `0x14`: time + r/g/b + strength), `ClusteredShading +0xe8`, `BaseOffset +0xec`, `TextureVolume +0xf0`, `LensFlare +0xf1`, `AdaptTerrainHeight +0xf2` — [PROVEN]. **Important 1800 correction**: the 1800 LIGHT serializer does **not** read `Width`, `Height`, `AnimateOffset`, `AnimateSpeed`, `NoFog` or `DoubleSided`; `NoFog`/`DoubleSided` strings are absent from the 1800 exe (they are 117 fields, see `ANNO117-05-CONFIG.md`; do not carry them here). `Width` exists only in other unrelated readers.
- **COLLISION** `0x141c949a0`: base + `Transformer +0x18`, `CollisionShapes +0x30`, `Name`, `AdaptTerrainHeight +0x70`, `CollisionType`, `Extents.x/y/z`, `Length`, `Radius` — [PROVEN names; offsets beyond `+0x70` not enumerated here].
- **SEQUENCE** `0x141cc8330`: base; `SequenceID +0x18`, `Looped +0x20`, `Speed +0x24`, `DisableEffects +0x28`, `RestartEffects +0x29`; then `Track` list reader `0x141cc8f30` (each track: `TrackID` + `TrackElement` list reader `0x141cc93d0`, `Type` int selects element class via factory `0x141e5d2a0`, then `vt3` = vtable `+0x18` reader):
  - type 0 animation: vtable `0x1451fa5e8`, reader `0x141dbb470` — `StartTime +8`, `EndTime +0xc`, `ModelID +0x10`, `AnimationID +0x14`;
  - type 1 particle: vtable `0x1451fa620`, reader `0x141dbb790` — `StartTime +8`, `EndTime +0xc`, `ParticleID +0x10`;
  - type 2 condition: vtable `0x1451fa658`, reader `0x141dbb5d0` — `StartTime +8`, `EndTime +0xc`, `Condition +0x10`;
  - type 3 attachment/audio: vtable `0x1451fa5b0`, reader `0x141dbd170` — `StartTime +8`, `EndTime +0xc`, `GUID +0x10`, `Looped +0x14`, `ModelID +0x18`, `SkeletonID +0x1c`, `BoneID +0x20` — [PROVEN].
- **MATERIAL** `0x141ca8e70`: base; `Name +0x20`, `ShaderID`/`ShaderIndex +0x40` (write arm alternative at `0x141ca8edc`), `VertexFormat +0x48` string, `NumBonesPerVertex +0x68` via `0x141c24310`; `0x141ca86b0(arg1)` called on read; if `q[arg1+0x70] != 0` calls `0x141ec99b0(q[arg1+0x70], arg2)` generic shader-parameter block reader, which reads the remaining parameter tags (the generic parameter table beyond the struct fields was not re-enumerated) — [PROVEN].
- **ANIMATION** `0x141c8ba80`: base; `FileName`, `LoopCount +0x38`, `Scale +0x3c` — [PROVEN].
- **COLLISIONSHAPE** `0x141c95020`: base; `Name` only — [PROVEN].
- **PROP** `0x141cba7b0`: base; `FileName +0x18`, `Position.x/y/z +0x40/+0x44/+0x48`, `Rotation.x/y/z/w +0x4c/+0x50/+0x54/+0x58`, `Scale.x/y/z +0x5c/+0x60/+0x64`, `Flags +0x78` int — [PROVEN].
- **Transform serializers** (all start with `0x141c96fc0` base gate, then):
  - LOD_TRANSFORM `0x141ca3cd0`: `Conditions +0x18`, `MinLODLevel +0x20` int, `IsDistanceDependent +0x24` bool.
  - ANIMATION_TRANSFORM `0x141c8da50` → `0x14f9141c0`: `Conditions +0x18`, `Rotation.x +0x20`, `Rotation.y +0x24`, `Rotation.z +0x28`, `RotationSpeed +0x2c`, `Oscillation +0x30`, `SpringEnabled +0x34` bool, `SpringMin +0x38`, `SpringMax +0x3c`, `SpringOffset +0x40`, `Alignment +0x44` int (`0x141c24310`).
  - DAMAGE_TRANSFORM `0x141c9c1a0` → `0x14f918080`: `Conditions +0x18`, `StartDamage +0x20` (int/bool reader `0x141c24310`), `EndDamage +0x21`, `StartScale +0x24`, `EndScale +0x28`; runtime `0x141c9bfe0`.
  - DESTRUCTION_TRANSFORM `0x141ca0420`: `Conditions +0x18`, `Params` (`0x141cf7f10` virtual reader on `arg1+0x28`, object default method / opaque struct); no shipped 1800 use seen in the 2026-12-15 census — [PROVEN reader; runtime UNKNOWN].
  - COLOR_TRANSFORM `0x141c95780`: `Conditions +0x18`, flags `+0x20` bits ApplyAlways (bit 0) / StartInvisible (bit 1), `State` list at `+0x28` stride `0x1c` (Color.rgba, Time, Condition, Multiply; runtime `0x141c952b0`).
  - BONELINK_TRANSFORM `0x141c909d0` → `0x14f914ad0`: `Conditions +0x18`, `ModelID +0x20`, `SkeletonID +0x24`, `BoneID +0x28`; runtime `0x141c907f0` copies bone position/quaternion into state; `0x141c90740` resolves `ModelID` via `0x141cbfb90(modelList, 2, ModelID)`.
  - OBJECTLINK_TRANSFORM `0x141cb2a90` → `0x14f920a60`: `Conditions +0x18`, `ModelID +0x20`; runtime `0x141cb28d0` (verified): gate `0x141cca420`, requires config `+0x10` and resolved model `+0x20`, walks target model’s transformer list at `+0x20/+0x28`, calls `[vt+0xD0]` (slot 26) only for type `0x1D` = 29 UNEVENTERRAIN_TRANSFORM (`cmp eax,1Dh` at `0x141cb292c`, `call [rax+0xD0]` at `0x141cb293a`), then `or [rsi+1Ch], 7FFFh`.
  - ORIENTATION_TRANSFORM `0x141cb3630`: `Conditions +0x18`, `Position +0x20/+0x24/+0x28`, `Rotation +0x2c/+0x30/+0x34/+0x38`, `Scale +0x3c`.
  - PHYSICS_TRANSFORM `0x141cba480`: `Conditions +0x18` only.
  - VISIBILITY_TRANSFORM `0x141ccb370`: `Conditions +0x18`, `AnimationTime +0x20`, `AnimationMode +0x24` int via `0x141c24310`; runtime `0x141ccb080` fades (mode 1 alpha, mode 2 scale).
  - DISTANCESCALE_TRANSFORM `0x141ca0980` → `0x14f91dfb0`: `Conditions +0x18`, `ScaleStart +0x20`, `ScaleEnd +0x24`, `DistanceStart +0x28`, `DistanceEnd +0x2c`; squares distances into `+0x30`/`+0x34` on read (`0x14f91e057`/`0x14f91e05c`).
  - RENDERFLAG_TRANSFORM and UNEVENTERRAIN_TRANSFORM share `0x141cbf1f0`: `Conditions +0x18`, `Flags +0x20` int.
  - DAYNIGHT_TRANSFORM `0x141c9c7c0` → `0x14f91acf0`: `Conditions +0x18`, `FadeTime +0x20`, `ApplyRandomOffset +0x24` bool, `TimeSlice +0x25` byte; runtime `0x141c9c400` uses the day/night clock at `q[0x1462d7748]+0x4d60` and switches on TimeSlice (0..5) at `0x141c9c4c4` for the alpha/color factor — [reader and clock PROVEN; exact per-slice factors are in `rust/files/src/daylight.rs`].
  - WATERWAVE_TRANSFORM `0x141ccb850`: `Conditions +0x18`, `WaterWaveVisibility +0x20` int.

### 5. PseudoXML reader and `.cfg` parse path

- **Parser/tree** — [PROVEN]:
  - Parser ctor `0x14008a4e0`; stream binding `0x14008f460`; buffer allocation `0x140090500`; tokenizer `0x14008eb40` (skips LF/CR/TAB/space; handles `<tag>`, skips `<?...?>`, comments `<!--...-->`, checks `<![CDATA[` via `! [ C D A`).
  - Tree builder `0x14008c860`: creates a node on `<tag>` with name pointer `+0x08`, text pointer `+0x10`, text length `+0x18`, first child `+0x20`, next sibling `+0x28`, last child `+0x30`; comments skipped; `/` pops; text assigned on the next tag/close. Node layout used by serializers is that tree, not the CConfig node (the CConfig node stores the parsed values in its own fields).
  - `0x14008c250(parser, name, 0)` finds/descends the first child with exact byte/case-sensitive name and pushes the current child; `0x14008b280` leaves/pops; `0x14008b120` enters a list tag (write side). Value readers: string `0x140077b40`, int `0x1400903e0`, float `0x140090960`, bool `0x140077d90`; text getters `0x14008a830` etc.; `0x14008a330` checks `i[node+0x18]` (text length) at `0x14008a361`: when it is **not** `-1` (binary/CDATA payload) it builds a `"%db:"` + `" %02x"` hex dump; when it is `-1` it copies the text pointer via `0x14004f950`.
  - Direction flag `byte+0x91`: read = 1, write = 0 (`0x14008c250` searches children on read and enters on write; base serializer branches on `b[arg2+0x91]`).
- **`.cfg` flow** (`0x141e59b70`): see §2; unknown tags are ignored because the reader only descends the tags it knows, and each reader uses the first matching child.
- **Unknown node types / ConfigType**: factory `0x141e5a9f0` returns 0 for index `-1`/`>30`; list reader `0x141c98090` skips the child (`0x141c9840a..28`), and base serializer mismatch returns `al=0` with no log/error — [PROVEN]. Shipped 1800 `.cfg` (old census) contain only the 31 known types; no unknown type branch is logged by the engine.

### 6. Inheritance, copy/reset, property slots and reload

- **No template/base/copy/paste tags in XML** — [NOT PRESENT in the 1800 `.cfg` readers; PROVEN by reader field map]. What the old docs called “inheritance” is C++ reader/vtable inheritance plus the parent pointer: node `+0x08` parent/owner (factory arg3, written at `0x141e5c168`), node `+0x10` sibling index (list reader `0x141c98578`), node `+0x14` request/ready flags. The tree sections (`<AdditionalData>`, `<Transformer>`, `<Materials>`, etc.) are owned lists, not copied fields.
- **Reset**: slot 6 `MAIN`/`ROOT` `0x141ca8390` → `0x141cc5dd0` calls `0x141c96f40(+0x80)` (destroys children via `0x141e5c300`) then `0x141cc5b30` (reset defaults); base reset `0x141c96f20` writes `+0x10 = -1`, `+8 = 0`, `+0x14 = 0`. Transform slot 3 `0x141c94fc0` sets ready bit 2 in `+0x14` — [PROVEN].
- **Property get/set and messages**: slots 9/10 are virtual property accessors by numeric property id; slot 10 on MAIN `0x141cc7590` handles message opcodes, e.g. opcode `0x31` with a file name calls `rd3d::OptimizeCfg` `0x141df5940` at `0x141cc7830` (path `0x141cc7819`); other opcodes copy fields such as `RenderPropertyFlags`, `Center`/`Extent` etc. (`0x141cc75c9..`). Slot 11 `MAIN` `0x141cc78b0` propagates to children; transform slot 11 is a no-op — [PROVEN for these examples; full property-id/opcode tables UNKNOWN].
- **Reload**: when a config’s `.cfg`/`.bfg` changes, Rez slot 11 `0x141e5a970` finds the config in maps `+0x88`/`+0x48` and calls `0x141e5f470(mgr, config, request)` to rebuild live instances; `0x141e570d0`/`0x141e5d7f0` create new instances from a path/config; `0x141e58890` returns a cache entry to its pool — [PROVEN].

### 7. Conditions, transformer runtime order and optimizer

- **Shared condition gate** `0x141cca420` (126 bytes, verified bytes `48 83 ec 28 48 8b 41 10 48 85 c0 74 4f 44 8b 40 18 … 44 85 42 34 74 1e …`) — [PROVEN]:
  - `config = [owner+0x10]`; if config is null or `[config+0x18]` (Conditions mask) is 0 → active (returns 1; ensures runtime byte `+0x18` bit 0 is set and calls runtime `vt+0xD8` slot 27 with visible 1 when transitioning).
  - Otherwise `test dword ptr [rdx+34h], r8d` at `0x141cca43a` (`44 85 42 34` compares the transform’s Conditions mask with context mask `ctx+0x34`): any shared bit → active (same transition, returns 1); no shared bit → deactivate (clears runtime byte `+0x18` bit 0, calls `vt27` with 0, returns 0).
  - VISIBILITY runtime `0x141ccb080` uses the gate plus hold step `0x141cca4a0` (fade/hold), mode alpha vs scale.
- **Runtime transform order** — [PROVEN]:
  - Each owner (FILE `0x141ca0d5e`, PROPCONTAINER `0x141cbcd20`, etc.) runs its `Transformer` list in file order on one state (position, quaternion, uniform scale). Each transformer is called through `call [vt+0xD0]` (runtime slot 26) and gated by `0x141cca420` **[Job 188, confirmed 2026-12-29 for FILE (`0x141ca0d5e FF 90 D0 00 00 00`) and PARTICLE (`0x141cb5a10 FF 90 D0 00 00 00`); see animation-and-feedback.md "Job 188".]**. `Conditions` gates the step per placement context/context mask.
  - After the list, an owner’s `AdaptTerrainHeight` applies the terrain height rule `y = H(x,z) - y_in + y_after` (see `ANNO1800-TERRAIN-MAP.md` §9.4); `UNEVENTERRAIN_TRANSFORM` sets height outright within order, later steps add to it.
  - `OBJECTLINK_TRANSFORM` runtime `0x141cb28d0` runs only the target model’s UNEVENTERRAIN step (loop `+0x20/+0x28`, `cmp eax,1Dh` at `0x141cb292c`, `call [rax+0xD0]` at `0x141cb293a`; then `or [rsi+1Ch], 7FFFh`).
  - `UNEVENTERRAIN_TRANSFORM` runtime slot 26 `0x141cca700`: gate `0x141cca420`; skip if state `[+30h] & 0x01000000` (`0x141cca71d` `f7 43 30 00 00 00 01`); requires config non-null; tests `byte [config+0x20] & 1` (`0x141cca737` `f6 40 20 01`); computes footprint `0x141cca860`, highest grid callback `0x141d0a470` → `0x141cca820` → `0x141dccf90`, stores `state.y` at `0x141cca7f2` (`f3 0f 11 43 04`); if Flags bit 0 is clear it is a no-op.
  - Other runtime entries noted in §4: COLOR `0x141c952b0`, VISIBILITY `0x141ccb080`, DAMAGE `0x141c9bfe0`, BONELINK `0x141c907f0`, DAYNIGHT `0x141c9c400`, OBJECTLINK `0x141cb28d0`.
- **Optimizer** (authoring/compiled tool path, not normal runtime load) — [PROVEN addresses / INFERRED call site absent from normal load]:
  - `rd3d::OptimizeCfg` `0x141df5940` is called from MAIN slot 10 message case opcode `0x31` at `0x141cc7830`.
  - `rd3d::OptimizeTransformers` `0x141df4970` (called from `0x141df4e70`/`0x141df5940`) removes transforms deemed redundant by `rd3d::IsRedundantTransformer` `0x141df3050` (`0x141df49da`):
    - COLOR_TRANSFORM (type 20) with empty state vector and ApplyAlways bit 0 clear — `0x141df3607..615`;
    - BONELINK/OBJECTLINK (21/22) with `ModelID +0x20 == -1` — `0x141df35fe..602`;
    - ORIENTATION (23) identity via `0x141cb3100`, or merges into a preceding ORIENTATION with equal Conditions (`0x141df3106..127`; composition `0x141df3202..348e`);
    - UNEVENTERRAIN (29) with `Flags +0x20 == 0` — `0x141df30e1..f1`.
  - After deletion, any VISIBILITY_TRANSFORM (type 25) with `AnimationMode <= 1` (`cmp byte [r14+24h],1; ja` at `0x141df4c28..c33`) is moved to index 0 via `0x141c9b8f0` at `0x141df4ca3`; sibling indices are renumbered. No normal-load caller of the optimizer was found; shipped `.cfg` runtime order is file order. Whether shipped `.cfg` were ever optimizer-processed: UNKNOWN — [INFERRED].

### 8. Viewer coverage and concrete gaps (read-only audit, 2026-12-27)

Rust sources checked: `rust/files/src/cfg.rs`, `parts.rs`, `material.rs`, `gate.rs`, `turning.rs`, `emitter.rs`, `lamps.rs`, `links.rs`, `sequence.rs`, `level_materials.rs`, `cloth/collisions.rs`, `shaders.rs`, `probes/mod.rs`, `app` helpers; Python: `app/cfg_text.py`, `transform_steps.py`, `object_links_1800.py`, `terrain_adapt.py`, `package_glb.py`, `material_params.py`, `glb_materials.py`, `decal_details_1800.py`, `effect_lookup.py`, `daytime.py`, `unit_scale.py`.

| Area | Rust / Python today | Gap vs engine (job 39) |
|---|---|---|
| `.cfg` XML parsing | Rust `cfg::Node::read` (generic lowercased tree; comments/`<?`/`<!` skipped; `m_` stripped; case-insensitive) and Python `cfg_text.py` regex/tree | Engine lookup `0x14008c250` is exact byte/case-sensitive; viewer has no per-ConfigType class/vtable dispatch or factory; unknown tags silently ignored in both |
| ConfigType registry | Viewer classifies by tag names/lists (`cfg_text.py`, `cfg.rs` steps); no 31-node table or type-id switch | No node-factory equivalent, no sibling index/parent/owner fields, no `+0x14` request bits/readiness state machine, no `.bfg` binary path |
| MAIN/ROOT fields | `probes/mod.rs` reads `RenderPropertyFlags` and `Extent.y`; `animation.rs` has RenderPropertyFlags bit note; `model.rs`/`dusty.rs` read `Extent`/`MeshRadius` ad hoc | `SimplygonFlags`, `Center/Extent/Radius`, `MeshCenter/MeshExtent/MeshRadius`, `Mass`, `Drag`, `AdditionalData` not parsed as the engine struct; `AdditionalData` (tag table `0x1451ef7a0`) not read in Rust or Python (`additionaldata` no hits) |
| FILE / MODEL / CLOTH | `parts.rs` walks nested refs, effects, lights, decals, particles, propcontainers, props, models, clothes; `model.rs`, `cloth` modules | `IgnoreRuinState` (MODEL `+0x15a`) not read (no hits in rust/app); `CollisionShapes` list on owners ignored except cloth `Collisions` (`cloth/collisions.rs`); `UniqueSimulation`, `LineSize`, `AllowYScale` not read (`allowyscale` no hits) |
| MATERIAL | Rust `material.rs` reads `ShaderID` + `Field` tags via effect templates/explicit parameter list; Python `cfg_text.py` reads selected fields incl. `VertexFormat` for records, schema defaults | Engine reads `ShaderIndex/ShaderID +0x40`, `VertexFormat +0x48`, `NumBonesPerVertex +0x68`, and forwards all remaining tags to generic `0x141ec99b0`; viewer has no generic parameter-block reader; `NumBonesPerVertex` only commented in `rdm_mesh.py`, not read; `ShaderIndex` not read |
| LIGHT | `lamps.rs` reads Type/Name/Diffuse/Range/Falloff/Theta/Phi/CastShadows/Volume/GraphDuration/ColorGraph/LightTexture/ClusteredShading/BaseOffset/TextureVolume/LensFlare/AdaptTerrainHeight; 117-only fields gated | Matches 1800 field set (no 1800 gap for Width/Height/Animate*/NoFog/DoubleSided: NOT PRESENT in 1800 serializer) |
| PARTICLE | `emitter.rs` reads Color/Alpha/TimeScale/WindImpact/ReceiveShadows/SoftParticlesEnabled/EarlyPass/IsEmitterBound/UseDepthBias/UseVeryHighDepthBias/AdaptTerrainHeight/AlwaysVisible/DarkenAtNight; `Growth` for DAMAGE | `DelayFadeOut` (`+0xd7`) and `TextureAtlas` (`+0xf0`) are in the 1800 serializer but have **no reads** in `rust/` or `app/` (`delayfadeout`, `textureatlas` zero hits) |
| DECAL | `decal_details_1800.py` + Rust decal handling (Terrain/Terrain-Baked, details, materials) | Check full engine field map: Type table 4 entries, Extents/TexCoords/OnStreets/FadeDuration/HasDetails/DetailMeshEmpty/DetailColorKey/DetailColorTolerance/DetailAlphaRef/DetailDensity/DetailScaleRange/DetailTemplateFileName; viewer coverage of `DetailMeshEmpty`/`FadeDuration`/`DetailScaleRange` not confirmed in this audit |
| BILLBOARD | `shaders.rs`/`effect_lookup.py` know class `Class::Billboard` and `billboard.fx` (0x141c37130 constant); `cfg_text.py` classifies it | No geometry/Points/Count/Colors renderer in Rust or Python (`parts.rs` does not walk billboards; old census: 5 shipped BILLBOARD with zero points/colors); serializer field offsets not enumerated in this job |
| SEQUENCE / ANIMATION | Rust `sequence.rs`: reads `sequenceid`, `speed`, `looped`, `disableeffects`, `trackelement` (`type` 0/1/2/3, `starttime`, `endtime`, `particleid`, `looped`, `guid`, `condition`, `modelid`, `animationid`), `ANIMATION` list; Python `cfg_text.py` sequences | `RestartEffects` (`+0x29`) and `TrackID` have **no reads** in `rust/` or `app/` (zero hits); engine track/element pool layout (factory `0x141e5d2a0`, manager pools near `+0x4430`) not fully mapped |
| Transforms (all 15) | Rust: `turning.rs` ANIMATION_TRANSFORM (Rotation/Speed/Oscillation/Alignment; **spring omitted** per file comment), DISTANCESCALE_TRANSFORM; `emitter.rs` DAMAGE Growth; `gate.rs` COLOR/VISIBILITY/DAYNIGHT; `parts.rs` BONELINK/OBJECTLINK/UNEVENTERRAIN/ORIENTATION; `links.rs` OBJECTLINK 1800-only target UNEVENTERRAIN; Python similar in `transform_steps.py`, `package_glb.py`, `object_links_1800.py`, `terrain_adapt.py`, `unit_scale.py` | Rust `ANIMATION_TRANSFORM` lacks SpringEnabled/SpringMin/SpringMax/SpringOffset (`+0x34/+0x38/+0x3c/+0x40`); `LOD_TRANSFORM`, `DESTRUCTION_TRANSFORM`, `PHYSICS_TRANSFORM`, `WATERWAVE_TRANSFORM`, `RENDERFLAG_TRANSFORM` have no reader or runtime use in the 1800 Rust/Python code (RENDERFLAG appears only in the 117 `sails_117.rs`; old census: 0 active uses in 1800 for LOD/DESTRUCTION/PHYSICS/WATERWAVE and RENDERFLAG absent); `VISIBILITY_TRANSFORM` AnimationMode hidden/scale and DAYNIGHT ApplyRandomOffset/TimeSlice constants only partly implemented (`daytime.py` notes 0.05 random offset, `daylight.rs` clock) |
| Conditions | Rust `cfg.rs` gate conditions + `gate.rs`; Python conditions in `cfg_text.py`/`transform_steps.py` | No context-mask `ctx+0x34` model or active-state transition/vt27 call; viewer uses per-asset static selection rather than engine runtime gate transitions |
| COLLISION / COLLISIONSHAPE | `cloth/collisions.rs` reads `COLLISION` shapes (Sphere/Cylinder/Box, Extents/Length/Radius) for cloth | `COLLISIONSHAPE` (type 14, `Name` only) is never read in Rust/Python; owner `CollisionShapes` list ignored outside cloth |
| Props / containers | `parts.rs` variation (`VariationEnabled`/`VariationProbability`, exe chance), PROP Flags bit 0 ground, AdaptTerrainHeight handling | `AllowYScale` ignored (no hits); PROPCONTAINER `AdaptTerrainHeight` stored by exe but not consumed by engine runtime (viewer matches); `VariationProbability` is int percent `+0x6c` (engine) |
| Manager/lifecycle | Viewer resolves files directly on disk/dictionary; no cache/pool/request bits/slot state machine, no Rez reload callback | No 1:1 reproduction of `CConfigManager` pools, `.cfg`+`.bfg` dual requests, ready (`+0x14` bits), reload `0x141e5f470`; viewer has its own caches (`cfg.rs`), acceptable only where labelled CLOSE/APPROXIMATE |

**Counted in all 7,927 shipped `.cfg` and looked up in the exe (2026-12-27, archives chat).** What one can see of the entries without a reader:

- `TextureAtlas` (PARTICLE): 10 entries in 5 files (marks where airships drop things). The game takes this picture and only without it the one of the
  `.rdp` (`0x141d987f2` `config+0x110`, else `0x141d987fe` `rdp+0x88`). PROVEN and built (`Look::sheet`). Anno 117 does the same by its own code
  (`0x1425a3770` `config+0xc8`, else `0x1425a3785` `rdp+0x30`), 8 entries: swarms of flies, scenes behind portraits.
- `IgnoreRuinState` (MODEL): 627 of 18,054, in 349 files. `0x141caa610` leaves such a model as it is when its object is in state 5 (`0x141caa98a`) or has
  bit 0x20 (`0x141caaf3e`); all others get plan 0xB or 0xC there. That this is the ruin is INFERRED from the name. Our program shows no object in it, so nothing
  is seen differently; whoever builds ruins needs it.
- `AllowYScale` (PROPCONTAINER): 69 of 7,561; counts for what grows in the field, which our program shows grown. **WRONG, 2026-12-29 (Job 151, animation-and-feedback.md): not the farm's growth clock and not "grown in step with the farm". `AllowYScale` only lets the container accept the Y-scale byte `+0x7f` (`0x141cbeae9` reads it, `0x141cc49c0` writes it); ctor `0x141cbba20` sets `+0x7f/+0x80=0xFF` (full at spawn). A `ShrinksFieldsOnTouch` harvester unit touching the tile inserts/refreshes an entry in `AreaFeedbackManager+0xe8` (`0x140efb530` → `0x140f08ce0`), and `0x140efbfd0` decays `max(0.2, 0.98*old-0.006)` for 60 s then grows `min(1, old+0.001)` per 100 ms tick. Viewer still ignores it (shows full growth).**
- `SpringEnabled`: 0 in all 1,429. `CollisionShapes`: in no file. `Points` of BILLBOARD: 5, all empty. Nothing to build.
- `RestartEffects`: 1 of 12,769 (sequence 1000 of `aluminum_smelter.cfg`, which also has `DisableEffects` 1). Its reader at run time is UNKNOWN; not looked for
  further. `TrackID` only numbers the tracks, no use of it is known (UNKNOWN).

### 9. Residual UNKNOWNs (job 39)

- `+0x43b8` 2048×`0x70`-element pool purpose and its element type (layout and ctor `0x141dbb7f0` proven; consumer unknown); sequence TrackElement factory `0x141e5d2a0` pool mapping (manager offsets around `+0x4430` etc.) not fully enumerated.
- Node slots 8/9/10/11 full property-id and message-opcode tables (`0x141cc7590` etc.) beyond the optimizer opcode `0x31`; producers of those messages; `.bfg` binary field-id schema (`0x141c97240`, MAIN override `0x141cc6140`, MODEL override `0x141cb0540`) and writer `0x141e5edf0` (not analysed).
- DESTRUCTION_TRANSFORM `Params` virtual reader `0x141cf7f10`/opaque struct, LOD/DESTRUCTION/PHYSICS/WATERWAVE/RENDERFLAG runtime and in-game effects (no active 1800 shipped use in old census), COLLISIONSHAPE/BILLBOARD rendering consumers.
- Generic MATERIAL parameter block `0x141ec99b0` full tag table (old notes mention ~209 parameters) and whether any tags remain unread by `material.rs`; BILLBOARD serializer exact field offsets; DECAL viewer detail-coverage confirmation.
- Exact PseudoXML parser failure/warning behavior at top level (`0x141e59b70` failure branches, `0x141e5d0b0` non-match loop) and `0x141e5a860` request-list map internals.
- Whether `rd3d::OptimizeTransformers` ever ran on shipped `.cfg` (no normal-load caller found; runtime order is file order).
