# Anno 1800 materials and shaders map (materials, shader sources, .fxo effects, defines, shader manager, PSO)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Notes carried over from the merged files](#notes-carried-over-from-the-merged-files)
- [1. Shipped shader sources and .fxo corpus (Reader / Container)](#1-shipped-shader-sources-and-fxo-corpus-reader--container)
- [2. .fxo container and FileDB schema (Decoder / Parser)](#2-fxo-container-and-filedb-schema-decoder--parser)
- [3. .fxo cache name and hashes (Resolver)](#3-fxo-cache-name-and-hashes-resolver)
- [4. Defines: global list, per-effect table, define assembly (Initializer)](#4-defines-global-list-per-effect-table-define-assembly-initializer)
- [5. Shader manager rd3d::CShaderManager12 (Registrar / Resource Manager)](#5-shader-manager-rd3dcshadermanager12-registrar--resource-manager)
- [6. Load path .fxo -> effect -> root signature -> PSO (Loader / Allocator)](#6-load-path-fxo---effect---root-signature---pso-loader--allocator)
- [7. PSO cache and runtime shader cache (user state)](#7-pso-cache-and-runtime-shader-cache-user-state)
- [8. Materials: effect vocabulary and ShaderID table (Runtime)](#8-materials-effect-vocabulary-and-shaderid-table-runtime)
- [9. Shipped HLSL behaviour per pass (Renderer / GPU)](#9-shipped-hlsl-behaviour-per-pass-renderer--gpu)
- [10. Blocked values, open items, corrections, evidence](#10-blocked-values-open-items-corrections-evidence)
- [The ghost effect: a building that is planned, built or upgraded (Claude, 2026-12-26)](#the-ghost-effect-a-building-that-is-planned-built-or-upgraded-claude-2026-12-26)
- [Which state block a model material draws with: water and the frame-cycle easel (job 34, 2026-12-26, PROVEN)](#which-state-block-a-model-material-draws-with-water-and-the-frame-cycle-easel-job-34-2026-12-26-proven)
- [Which sides of a material are drawn (Claude, 2026-12-27, PROVEN)](#which-sides-of-a-material-are-drawn-claude-2026-12-27-proven)
- [Texture sampler states: the static samplers of CShaderManager12 (job 43, 2026-12-27, 1800)](#texture-sampler-states-the-static-samplers-of-cshadermanager12-job-43-2026-12-27-1800)
- [CShaderManager / CShaderManager12: class, API split, effect cache, loading, variants and ShaderID selection (job 13, 2026-12-27, 1800)](#cshadermanager--cshadermanager12-class-api-split-effect-cache-loading-variants-and-shaderid-selection-job-13-2026-12-27-1800)
- [CMaterialManager (type id 5; RTTI ZHO, per-API ZHR DX11 / ZFU DX12), material declarations in `.fx`, material instances and parameter packing (job 14, 2026-12-27, 1800)](#cmaterialmanager-type-id-5-rtti-zho-per-api-zhr-dx11--zfu-dx12-material-declarations-in-fx-material-instances-and-parameter-packing-job-14-2026-12-27-1800)
- [Burnt holes in damaged models: mask, hit places and voxel picture (job 53, 2026-12-27, installed exe + shipped shader)](#burnt-holes-in-damaged-models-mask-hit-places-and-voxel-picture-job-53-2026-12-27-installed-exe--shipped-shader)
<!-- contents: end -->

Anno 1800 only (Anno1800.exe). One map for the materials/shader subsystem (AGENTS.md section 9), organised along the engine data path: shipped sources -> .fxo container -> cache name -> defines -> shader manager -> load/PSO -> caches -> materials -> per-pass HLSL. Merged from the former ANNO1800-SHADER-MAP.md, ANNO1800-SHADERS-MAP.md, ANNO1800-SHADER-FXO-MAP.md, ANNO1800-SHADER-EFFECT-MAP.md and ANNO1800-SHADER-CACHE-MAP.md; every line keeps its evidence label and src citation. Subsection headings name the former file the lines came from. Lines that disagree with each other are both kept; conflicting statements are marked CONTRADICTION/Contradiction in the line itself. Old-doc findings are leads until confirmed in Anno1800.exe and the shipped files (AGENTS.md section 3); addresses are read at run time, never typed into the viewer.

## Notes carried over from the merged files

- (ANNO1800-MATERIALS-SHADERS-MAP.md) Material types, effect vocabulary, define assembly, terrain techniques and GPU culling (Anno 1800). Facts migrated from Old docs keep their labels and src citations; confirm in the exe and shipped files before use.
- (ANNO1800-SHADERS-MAP.md) Shipped shader corpus, entry points, reflection format and blocked shader values for Anno 1800. Old-doc entries are leads until confirmed in Anno1800.exe and the shipped files (AGENTS.md 3).
- (ANNO1800-SHADER-FXO-MAP.md) Anno 1800 effect containers (.fxo), shader manager, define tables, load path to PSO, PSO cache and shipped HLSL facts. Facts migrated from Old docs; evidence labels and src citations kept. Old-doc findings are leads until re-confirmed in Anno1800.exe and the shipped files (AGENTS.md 3).
- (ANNO1800-SHADER-CACHE-MAP.md) Game: Anno 1800 (Anno1800.exe). Merged from Old docs (ENGINE-SHADER-CACHE-KEY, ENGINE-SHADER-CACHE-HASH3, ENGINE-SHADER-FAMILIES, ENGINE-SHADER-RUNTIME-CACHE). Old-doc findings are leads per AGENTS.md 3: confirm in the exe and shipped files before use. Addresses are to be read at run time, not typed into the viewer.
- (ANNO1800-SHADER-CACHE-MAP.md) Conflicting leads (from Old docs): the KEY doc and early HASH3 say LocalDefines are not stored in the container; a later HASH3 section says for terrain families the serialized table equals the LocalDefines vector exactly, for cloth not (see hash3 section).
- (ANNO1800-SHADER-EFFECT-MAP.md) Anno 1800 only. Map of the `.fxo` effect file schema, the shipped `.fxo` corpus, PSO construction in `CEffectFilePass12` and the `pso_cache.xml` runtime cache. Entries migrated from Old docs are leads until confirmed in Anno1800.exe and the shipped files (AGENTS.md 3). Related: former ANNO1800-SHADER-FXO-MAP.md, ANNO1800-SHADER-CACHE-MAP.md, ANNO1800-SHADER-MAP.md, all merged into this file.
- (ANNO1800-SHADER-MAP.md) Anno 1800 only. Findings migrated from Old docs (archived engine notes); each line keeps its evidence label and `src` citation.
- (ANNO1800-SHADER-MAP.md) Old-doc findings are leads: confirm in Anno1800.exe and the shipped `.fxo` before use (AGENTS.md section 3).
- (ANNO1800-SHADER-MAP.md) Related: the shipped `.fxo` container sections are now sections 1-3 of this file (former `ANNO1800-SHADER-FXO-MAP.md`, merged here).
- (ANNO1800-SHADER-MAP.md) [stray cross-reference line to the former ANNO1800-SHADER-FXO-MAP.md, now merged into this file]

## 1. Shipped shader sources and .fxo corpus (Reader / Container)

### Shipped shader corpus (Anno 1800) (from ANNO1800-SHADERS-MAP.md)
- Anno 1800 ships 89 `.fx` + 67 `.fxh` = 156 files, 2,284,401 B, with 347 technique blocks. Extracted from maindata with `tools/annore/extract_shaders.py`. The count matches the old `ANNO1800-06-SHADERS-FXO.md` §0. — [PROVEN (game data, old doc)] — src: Old docs/shaders/SHADER-CORPUS.md:12-22
- Archive layout: `data/shaders/fx/<name>.fx`, `data/shaders/include/<name>.fxh`. — [PROVEN (game data, old doc)] — src: Old docs/shaders/SHADER-CORPUS.md:26-31
- Anno 1800 terrain shading is forward, through one `psTerrain` (`include/terrain.fxh:839`). `fx/terrain.fx` is a 51-line wrapper. — [LEAD (old doc, unconfirmed)] — src: Old docs/shaders/SHADER-CORPUS.md:48,64
- Entry points the engine binds (from old `SHADER-SOURCE-MAP.md` §0.1): plant `psPlant` `fx/prop_plant.fx:547` (929 lines, self-contained); SimplePBR `psPbrDefault` -> `psBaseDiffuse` (`fx/prop_simple_pbr.fx:180` -> `include/functions_pbr.fxh:144` -> `include/model_common.fxh:316`); terrain-family prop `psProp` `fx/prop_terrain.fx:383`; water `psWaterFFT` `fx/water_ocean.fx:230`; tone map `ToneMappingLite` `fx/posteffect_aa_bloom.fx:41`, live branch `:405-501`; colour grade `psColorGrade` `fx/posteffect_colorgrade.fx:38`; sky `psSkyBox` `fx/sky.fx:216` / `psSkyCubeMap` `:97`; shadow sampling `SampleShadowMap` (`include/functions_lighting_base.fxh:974`) -> `include/functions_shadow.fxh:189,196,328,36` -> `SampleShadowmap`. — [LEAD (old doc, unconfirmed)] — src: Old docs/shaders/SHADER-CORPUS.md:58-72
- Other 1800 shader files named: `terrain_baking.fx`, `terrain_compress.fx`, `functions_water.fxh`, `functions_scattering.fxh`, `shadow.fx`, `functions_shadow.fxh`. — [LEAD (old doc, unconfirmed)] — src: Old docs/shaders/SHADER-CORPUS.md:51,76-85
- `prop_simple_pbr.fx:23` and `model_pbr.fx:8` define `DISABLE_GLOSS_FACTOR`, so `model_common.fxh:530-533` is compiled out and gloss = `normal.a`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:115-122
- When `GLOW_ENABLED` is on, the engine darkens base colour by `1 - saturate(Glow.a)` even if `cEmissiveColor` is (0,0,0) (`functions_lighting_base.fxh:178`, `model_common.fxh:516`). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:100,123-129
- `model_glass.fx` and `model_water.fx` honour `cGlossinessFactor`. The `ShaderID -> family` table is project decoding (old `HARDCODE-CORE.md:71`), not engine-proven. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:100
- `prop_generate.fx` drives generated-prop placement (old doc `GENERATED-PROP-PLACEMENT-2026-11-27.md`). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:128

### Population (from ANNO1800-SHADER-FXO-MAP.md)
- 56,832 .fxo, 0 unreadable; 9,202,344,272 B all in data1.rda; 55,104 with DXBC; 520,608 nodes (contradiction: READER-FXO 329,472 shader records); bytecode 6,089,211,620 B; shaders/effect 0-62, nodes 40-3,263, defines 22-42 — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:62-75
- data19/22/24 carry 0-byte .fxo tombstones; all resolve to data1.rda — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:77-87
- Stage-set census and per-effect histograms — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:89-107

### Shader source map (from ANNO1800-SHADER-FXO-MAP.md)
- 156 sources 2,284,401 B; --extract one path; water_ocean.fx 57,960 B — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1795-1809
- Entry point -> file:line map (psTerrain terrain.fxh:839; psPlant prop_plant.fx:547; psProp prop_simple_pbr.fx:180; prop_terrain.fx:383; psWaterFFT water_ocean.fx:230; ToneMappingLite posteffect_aa_bloom.fx:41; psColorGrade :38; psSkyBox sky.fx:216; shadow chain) — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1811-1821
- Prop Type -> effect table 0x1451fd340 (9 entries) — [PROVEN per ENGINE-PROP-SHADING] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1823-1824

### Shipped `.fxo` corpus (game data) (from ANNO1800-SHADER-EFFECT-MAP.md)
- `data/shaders/cache/*.fxo` exist only inside `maindata/*.rda`: 56,832 entries, all decode as FileDB v3 `EffectFile`, 0 unreadable; 520,608 shader nodes; 6,089,211,620 B bytecode; 22–42 defines/effect (mode 30); 0–62 shaders/effect; 1,728 effects with empty Shaders/Techniques containers — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:8-11,24-76
- Stage sets: ps,vs 48,960; gs,ps,vs 2,784; none 1,728; cs 1,152; cs,ps,vs 864; ds,hs,ps,vs 864; cs,ds,hs,ps,vs 288; ds,gs,hs,ps,vs 96; ps 96 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:83-99
- All 48 sampled blobs are DXBC SM 5.0 (fxc 10.1 header, no DXIL); define table declares `*_max = *_5_0` regardless of content; shared defines `*_VERSION = 50`, `DX_VERSION = 110`, `RD_FX_VERSION = 0_131`, `DISABLE_*` — [LEAD (old doc, unconfirmed)] (48-blob sample only) — src: Old docs/T/AUDIT-SHADERS.md:136-159,398-401,423-436
- CONTRADICTION: pso_cache.xml blobs contain DXIL chunks (D3D12 runtime recompiled), while shipped .fxo bytecode samples are DXBC SM5 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:25-26,194-199; Old docs/T/AUDIT-SHADERS.md:156-159
- Node count ≠ program count: duplicate SourceHash across nodes (e.g. vsTerrain `de255e7ef5f800df` twice) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:296-301,425-428
- Effect `…_246c6a56…fxo`: `csBlurUndiscovered` cs_5_0, `cUndiscoveredMaskIn` t0, `cUndiscoveredMaskBlurred` u0, cbuffer `cbBlurUndiscovered { int4 cUndiscoveredChunks[1024]; }`, thread group 8,8,1, define `NUM_UNDISCOVERED_BLUR_CHUNK_CONSTANTS = 1024` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:173-196
- Effect `…_4fb6e3b6…fxo`: vsImGui/psImGui; cbImGui (UseCustomSampling 0, TextureType 4, ChannelMask 8, Mip 12, Slice 16, RangeMin 20, RangeMax 24); samplers cPointClampSampler s0, cLinearClampSampler s3; cImGuiTex t0, cImGuiTex3D t1, cImGuiTexArray t2 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:198-228
- Effect `…_3da8f6fb…fxo`: vs/gs/ps Arrow, psArrowOpaque, PointArrow set, 3 techniques; cbArrow 96 B (Color 0, BackColor 16, StartWS 32, Thickness 44, EndWS 48, Tiling 60, ZenithOffsetWS 64, ScrollSpeed 76, IsTwoWay 80, IsTextured 84, IsPointGlow 88, PointCount 92); gs binds cbCamera, vs/ps bind cbPerFrame — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:230-271
- Effect `…_8bff39b8…fxo` terrain: 16 nodes (vs/hs/ds/psTerrain, vs/hs/dsShadow, psShadow, psTerrainNormalsDepth, hsTerrainSimple), 9 techniques; cbTerrainRenderParams 80 B: cTrnRenderParams 0, cTrnUnitScale 16, cSubSurfaceTiling 20, cSubSurfaceDistortion 24, cSubSurfaceDepth 28, cTrnIslandMatrix0 32, cTrnIslandMatrix1 48, cTrnIslandSize 64 (float2), cTrnHeightPageUVFactor 72, cTrnHeightPageUVOffset 76; psTerrain also binds cbCamera (cCamPosition 0, cMtxView 80 live), cbPerFrame, cbPerContext, cbShadow, cbTerrainNode — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:273-326
- Effect `…_d982ce53…fxo` build-mode overlays: GridFlash, GridHighlight, WireLine, Route, TerrainLine (vs/hs/ds/gs/ps), BuildGrid (2 gs variants), DecalOutline; cbMiscBuildGrids 2,848 B: cBuildGridInstanceData[128] 0, cBuildGridStyles[48] 2048, BorderColor 2816, BorderThickness 2832, LineThickness 2836, cBuildGridTexOffset uint2 2840 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:328-385
- Empty-effect sample `…_0149259f…fxo` has `SHADER_QUALITY = 0`, `SHADER_LEAN = 1`, 24 defines, 2 global CBs, 4 global resource constants — [LEAD (old doc, unconfirmed)] — src: Old docs/T/AUDIT-SHADERS.md:402-419

## 2. .fxo container and FileDB schema (Decoder / Parser)

### DXBC reflection format (from ANNO1800-SHADERS-MAP.md)
- SM5.1 RDEF resource-binding records are 40 bytes (space at +32, id at +36), not 32. `D3D_SHADER_INPUT_TYPE`: 0 cbuffer, 1 tbuffer, 2 texture, 3 sampler, 4 RW typed, 5 structured, 6 RW structured. Evidence: the shipped `psWaterFFT` showed samplers as uav and slot counts of 1518 under the 32-byte stride. — [INFERRED] — src: Old docs/process/REFACTOR-SPLIT.md:211

### Container (from ANNO1800-SHADER-FXO-MAP.md)
- FileDB v3 EffectFile tree (GlobalDefines, LocalDefines, Shaders, Render/SamplerStateBlocks, Resource constants, CBs, Techniques, RootSignature) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:109-129
- Byte tags 0x8001..0x8008 (0x8007 size pair DX12 / blob DX11; 0x8008 DXBC DX12; 0x8004 meaning UNKNOWN; 0x8006 SourceHash INFERRED) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:131-160
- Ghost sample 882,408 B: 62 shaders (vs earlier 56 blob count — contradiction), DX12 defines list, cbGhost/cbCamera layouts — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:162-174
- Tooling FxoEffect.cs, FxoCatalog.cs, index_fxo.py, ShaderAudit — [LEAD (tooling)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:176-186
- Terrain bake shaders psBakeSplat/psBakeGritSplat/psGenerateMip 288 variants; hs/ds/vsBaking NOT FOUND by scan but listed in decoded container (contradiction) — [PROVEN data / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:196-199
- Five DX11 dumps (cbBlurUndiscovered, cbImGui, cbArrow, cbTerrainRenderParams 80 B member offsets, cbMiscBuildGrids 2,848 B) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:201-253
- DX11 SM5.0 / DX12 *_5_1; zero-shader container SHADER_QUALITY=0; *_max = ceiling — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:255-263

### Engine schema (from ANNO1800-SHADER-FXO-MAP.md)
- FileDB ctx fields +0x40 mode .. +0x88/+0x90 chunk stack — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:276-278
- Framework function table 0x140098f20 .. 0x141f11720 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:280-302
- Enum tables RTT 0x145f04be0 (29), EFormat 0x145f04a70 (46), topology 0x145f04710 (18); stored as text — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:304-308
- List serializers and adapters (0x145209500 Shaders/0x141e2d1a0, 0x1452093a8 Techniques/0x141e2d390, 0x1452093d8 Passes/0x141e2d330, 0x1452090c0/0x141e2eca0 ...) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:310-324
- CEffectFile12::Serialize FUN_141cdd660 tree with literals and fields (+0x88, +0xa0, +0x138, +0x120, +0x108, +0xd8, +0xf0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:326-341
- Element serializers (defines FUN_141db3d40; shaders FUN_141d4e5e0/FUN_141d2ab10; resource consts FUN_141e31310 Format default 0x13; techniques FUN_141d4f340 vtable 0x1451f38c0); cbuffer element serializer not decompiled — [PROVEN / partly corpus-only] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:343-353
- Technique FUN_141e30890 fields (Name +0x10, VertexLayout +0x50, Topology +0x48, RenderTargets0..7 +0x68 stride 0x28); RootSignature FUN_141d643b0; 0x141e312e0 -> 0x141d63bc0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:355-366
- Pass FUN_141e2b030 (vtable 0x1451f3a68 slot 10): stage table 0x145209650, slot pass+0x2f8+i*8, FUN_141cdd080; StateBlockName table 0x145209560; PSO pass+0x328 via (*DAT_1462bc728)[0xa0], class NOT FOUND — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:368-375
- RenderTargetsN 40-B slot FUN_141f31e80; DynamicDepth 1..4; no size/mip/sample/clear field — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:377-395
- RTT index 0..28 (2 not dumped) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:397-405
- EFormat name strings with addresses 0..45 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:407-433
- .fx text parser FUN_141ce8a10 (caller FUN_141ce86d0) separate — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:435-439
- Shipped doc: 8 RT slots, 38 attribute names, no formats; RT formats from PSO cache + SetupRenderTargetFormats 0x141d4c010 / 0x141cdd150; RT manager Resize 0x144221a60, CreateDynamic 0x144221e50 (not re-verified) — [PROVEN data; RT manager LEAD] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:441-459
- Technique N = chunk ordinal; BeginTechnique not found here (other doc: FUN_141cdd150) — [PROVEN / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:461-472

### `.fxo` FileDB serialisation framework (from ANNO1800-SHADER-EFFECT-MAP.md)
- fdb context: `+0x40` u8 mode (0 write / nonzero read), `+0x48` u16* chunk type, `+0x50` intern table (FNV-1a → u16), `+0x58` output vector, `+0x70` write cursor, `+0x74` attribute counter, `+0x78` depth, `+0x88/+0x90` chunk stack — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:42-54
- Primitives: `0x140098f20` WriteTag; `0x140098ec0` WriteEnd; `0x14009c350` SelectChunk(u16); `0x140099350` select by name; `0x14009d930` string attr (defaulted); `0x14009db90` string attr; `0x140098810` blob by id (pads to 8); `0x14009bc00` blob by name; `0x1400997c0` u32 attr; `0x140099680` u64 attr; `0x14009c2d0` string-table getter; `0x1400b1f40` intern (FNV-1a, 0xffffffff absent); `0x1400b2ac0`/`0x1400b2b40` hash find/insert; `0x141c43310` enum attribute; `0x140421310` repeated string; `0x141f11720` WriteTag+slot; empty-string literal `0x14504cb43` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:56-77
- Enum attribute `0x141c43310`: write emits `table[*field]` if `< count`; read linear strcmp over table, sets index — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:79-99
- Enum tables: RTT names `0x145f04be0` (29); EFormat names `0x145f04a70` (46); topology `0x145f04710` (18, entry 0 `PointList`) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:88-94
- `0x14009c2d0` string-table getter: walks chunk frame `[-0x10]` node list (count +0x28, first +0x18, next +8, payload +0x10, u16 key at payload+4); returns `{i32 len; pad; char* data}`; no schema-name comparison — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:174-202
- List shape: WriteTag; per element 8-byte header `(u64)typeId<<32`, element serialiser, 8 zero bytes; WriteEnd; read builds via adapter slot 1 factory and appends in chunk order (no sort) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:101-118
- Adapters: Shaders `0x145209500` (factory `0x141e2d1a0`); RenderStateBlocks `0x145209348` (`0x141e2d200`); SamplerStateBlocks `0x145209318`; Techniques `0x1452093a8` (`0x141e2d390`); Passes `0x1452093d8` (`0x141e2d330`); ResourceConstants `0x1452090c0` (`0x141e2eca0`); ConstantBuffers `0x145209378`; shared slots `0x141f1460/1470/1480/1490` (as written, 8 hex digits) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:120-131

### Document tree (from ANNO1800-SHADER-EFFECT-MAP.md)
- `CEffectFile12::Serialize` `0x141cdd660`: `EffectFile` (`0x1451eacf8`) children in order: GlobalDefines `0x1451ec398` (+0x88), LocalDefines `0x1451ec388` (+0xa0), Shaders `0x1451ec3c0`, RenderStateBlocks `0x1451ec3a8`, SamplerStateBlocks `0x1451ec3d8`, LocalResourceConstants `0x1451ec2b8` (+0x138), GlobalResourceConstants `0x1451ec340` (+0x120), LocalConstantBuffers `0x1451ec328` (+0x108, kind 0), GlobalConstantBuffers `0x1451ec370` (+0xd8, kind 1), TemplateConstantBuffers `0x1451ec358` (+0xf0, kind 2), Techniques `0x1451ec3c8` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:206-225
- Define element `0x141db3d40` {Name `0x145050348`, Value `0x14507044c`}; shader element `0x141d4e5e0` / `0x141d2ab10` {Name, Values, Type `0x145058714`, NextType `0x145209778`, SourceHash `0x1452097a0` u64, ByteCodeSize `0x1451f6e90`, ByteCode `0x1451f6ea0`} (Values/Type/NextType/SourceHash corpus-confirmed only); state element `0x141f31db0` {Type, Value 4-byte blob}; resource constant `0x141e31310` {Name, Format u32 default 0x13, Type +0x24, Index +0x28} — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:229-262,558-592
- Technique `0x141d4f340` (vtable `0x1451f38c0` slot 2) calls base `0x141e30890`: Name; VertexLayout `0x1451ed5c8`; Topology `0x1451ed540`; RenderTargets0..7 at obj+0x68 stride 0x28 (literals `0x1452096f8`, `0x145209708`, `0x145209718`, `0x145209988`, `0x145209998`, `0x1452099a8`, `0x1452099b8`, `0x145209950`); Passes `0x145209960`; then RootSignatureName `0x1451f8570`, RootSignature `0x1451ed580` (serialiser `0x141d643b0`: TemplateName `0x1451f8d50`, RootFlags `0x1451f8d78`, Parameters, ContainsGlobalDescTable `0x1451f8d88`); `0x141d73b60` RootSignature chunk — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:135-160,262-281
- Corrects earlier claim: `0x141e30890` does not resolve RTT strings via `0x14009c2d0`; that call is only the Name read — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:33-36,166-170
- EffectFile child-list serialisers: Global/LocalDefines `0x141cf2590`; Shaders `0x141cfa4b0`; RenderStateBlocks `0x141cfab90`; SamplerStateBlocks `0x141cfb270`; Local/GlobalResourceConstants `0x141cfb950`; Local/Global/TemplateConstantBuffers `0x141cddbb0` (kind 0/1/2, element family `0x141cf2660`); Techniques `0x141cf2d40`; RenderStateBlocks element `States` literal `0x1451f8660`; constant-buffer element `Elements` literal `0x145209a48`; technique base `0x141e30890` tail-calls `0x141f117a0` at `0x141e312a0` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:137-138,213-261
- EFormat name literals live in `0x1451e8d80..0x1451e9355` plus `0x1451e900c` and `0x145096778` (UNKNOWN); e.g. D16 `0x1451e8da4`, D24S8 `0x1451e8dbc`, D32FS8 `0x1451e8db4`, R32G32F `0x1451e9250`; `.fx` source parser `0x141ce8a10` called at `0x141ce88e5`, RTT table ref `0x141ce8b68`, EFormat ref `0x141ce8bab` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:394-402,463-474
- Pass `0x141e2b030` (vtable `0x1451f3a68` slot 10): Name; six stage chunks from table `0x145209650` at pass+0x2f8+i*8: VertexShader `0x145209968`, HullShader `0x145209978`, DomainShader `0x145209a08`, GeometryShader `0x145209a18`, PixelShader `0x145209a28`, ComputeShader `0x145209a38`; each {Name, PrecompiledShaderFileName `0x145209758` (DX11: PrecompiledBinaryFileName `0x145209728`), NextType, UniformParameterValues `0x145209788`, SourceHash}; shader object built by `0x141cdd080`; StateBlocks with StateBlockName0..7 (table `0x145209560`; `0x1452099c8`..`0x145209ab8`); pass+0x328 PSO object via `(*DAT_1462bc728)[0xa0]` (class NOT FOUND) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:283-322
- RenderTargetsN slot (0x28 B) serialiser `0x141f31e80` via `0x141f11720`: Type (enum via RTT table!) ; 1=Predefined → `Predefined` RTT name; 2=Dynamic → DynamicColor0..7 + DynamicDepth (EFormat names; depth accepts 1..4). Call sites `0x141f31ef7`..`0x141f32007`. Literals Predefined `0x145209a58`, DynamicColor0 `0x145209a68`, DynamicColor1 `0x145209a78`, DynamicColor6 `0x145209ac8` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:326-390
- `Type` is written through the 29-entry RTT table (instruction trace at `0x141f31e8d..0x141f31ea9`), so file holds `Type = "RTT_DEFAULT"` for 1; consumers should decide by Predefined vs DynamicColor0 presence — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:372-390,30-31
- `.fx` SOURCE parser `0x141ce8a10` (caller `0x141ce86d0`) also uses RTT/EFormat tables with comma-separated grammar and errors ("Too many RT formats specified!", "Wrong render target type mixture! Expected TTT_DYNAMIC type!", ...); not on the `.fxo` path — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:392-413
- RTT names 0..28: BACKBUFFER, DEFAULT, (2 unnamed), NORMALS, SHADOW, REFLECTION, SSR, OVERDRAW, DEFAULT_DEPTH_COPY, POST_INTERMEDIATE, SSR_BLUR, SKY_CUBEMAP, PHYSICAL_WAVES_COLOR_0/1, WATER_REFLECTION, WATER_PARTICLES, FOAM_PARTICLES, TERRAIN_BAKE, TERRAIN_GRIT_BAKE, TERRAIN_BAKE_COMPRESS, PROP_VISIBILITY_MAP_BLURRED, PROP_DENSITY_MAP, PROP_DENSITY_MAP_BLURRED, SCATTERING_VOLUMES, SCATTERING_VOLUMES_DEPTH, UNDERWATER_BUILDER, EQUIRECTANGULAR_COLOR, GI_SAMPLE, UNKNOWN — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:422-452
- EFormat name table (46): UNKNOWN, D16, D24S8, D32FS8, D32F, R8G8B8X8, R8G8B8A8, RF_R8G8B8A8_SNORM, R8G8B8A8_SRGB, B8G8R8A8, A8, R8, R8G8, R8G8B8, R5G6B5, R24X8, R8_UINT, R16, R16F, R16_UINT, R32F, R32_UINT, R16G16F, R32G32F, R32G32_UINT, R32G32B32F, R32G32B32_UINT, R16G16B16A16F, R16G16B16A16_UINT, R32G32B32A32F, R32G32B32A32_UINT, R10G10B10A2, R11G11B10F, BC1, BC1_SRGB, BC2, BC2_SRGB, BC3, BC3_SRGB, BC4, BC5, BC6H_UNSIGNED, BC6H_SIGNED, BC7, BC7_SRGB, NULL (addresses per row in source) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:463-497
- CONTRADICTION: name table idx 13 = `R8G8B8` but DXGI table idx 13 = B8G8R8X8_UNORM(88); idx 5 name `R8G8B8X8` maps to B8G8R8X8 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:479-484; Old docs/T/RD3D-DEVICE12.md:598,606
- No size/mip/sample/clear/load-op per render target anywhere in `.fxo` schema; AA_SAMPLES/MSAA_ENABLED only as GlobalDefines; derived at runtime by RT manager (`Resize` `0x144221a60` passes fixed `6, 3`+w,h; `CreateDynamic` `0x144221e50` — from RD3D-TARGETS, not re-verified) — [NOT FOUND] — src: Old docs/T/RD3D-FXO-SCHEMA.md:500-526,596-612
- Technique N in `BeginTechnique(effect,N)` = 0-based ordinal of Techniques child; pass index = ordinal in Passes; BeginTechnique function itself NOT FOUND — [INFERRED] — src: Old docs/T/RD3D-FXO-SCHEMA.md:530-552
- `0x141e312e0` tests whether technique has a root signature (`vector@obj+0x30[0]->+0xe8 != 0`), feeds `0x141d63bc0` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:591
- Define-list writer `0x141cf9bb0` (stride 0x40), reader `0x141d04810` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-FXO-SCHEMA.md:562-563

### EFormat enum (from ANNO1800-SHADER-MAP.md)
- DAT_1451f5920 u32[48] EFormat->DXGI and PTR_s_UNKNOWN_145f04a70 char*[48] names: 0 UNKNOWN 0; 1 D16 55; 2 D24S8 45; 3 D32FS8 20; 4 D32F 40; 5 R8G8B8X8 88; 6 R8G8B8A8 28; 7 RF_R8G8B8A8_SNORM 31; 8 R8G8B8A8_SRGB 29; 9 B8G8R8A8 87; 10 A8 65; 11 R8 61; 12 R8G8 49; 13 R8G8B8 88; 14 R5G6B5 85; 15 R24X8 46; 16 R8_UINT 62; 17 R16 56; 18 R16F 54; 19 R16_UINT 57; 20 R32F 41; 21 R32_UINT 42; 22 R16G16F 34; 23 R32G32F 16; 24 R32G32_UINT 17; 25 R32G32B32F 6; 26 R32G32B32_UINT 7; 27 R16G16B16A16F 10; 28 R16G16B16A16_UINT 12; 29 R32G32B32A32F 2; 30 R32G32B32A32_UINT 3; 31 R10G10B10A2 24; 32 R11G11B10F 26; 33 BC1 71; 34 BC1_SRGB 72; 35 BC2 74; 36 BC3 77; 37 BC2_SRGB 75; 38 BC3_SRGB 78; 39 BC4 80; 40 BC5 83; 41 BC6H_UNSIGNED 95; 42 BC6H_SIGNED 96; 43 BC7 98; 44 BC7_SRGB 99; 45 NULL 0; 46 RTT_BACKBUFFER 0; 47 RTT_DEFAULT 0; enum is exactly 48 values; table continues at index 52 with 1,2,3,4,5,10,11,12,33,34,35,36 (other table) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:924-962

### Recheck additions (batches 08/29/34/36)
- FXO schema primitive end addresses: `0x140099350` (..`0x1400993ab`), `0x14009d930` (..`0x14009da53`), `0x14009db90` (..`0x14009dc98`, UTF-8 char count), `0x140098810` (..`0x1400988a5`, pads to 8), `0x14009c2d0` (..`0x14009c341`), `0x1400b1f40` (..`0x1400b2098`, 0xffffffff absent), `0x1400b2ac0/0x1400b2b40` (..`0x1400b2b3f`), enum attr `0x141c43310` (..`0x141c434b6`), `0x141f11720` (..`0x141f11792`) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:285-297,2130-2134
- Shaders chunk reader `0x141e2d1a0` ends `0x141e2d1f7` (device vt[0xb8]) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:318
- CEffectFile12::Serialize tree function ranges: `0x141cdd660..0x141cddba1`, defines `FUN_141db3d40` (..`0x141db4659`), `0x141cf9bb0..0x141cfa4a3`, reader `0x141d04810..0x141d04889`, list `0x141cf2590..0x141cf265f`, `FUN_141d4e5e0` (..`0x141d4eddc`), `FUN_141d2ab10` (..`0x141d2b323`), `0x141cfa4b0..0x141cfab8c`, `FUN_141f31db0` (..`0x141f31e73`), `0x141cfab90..0x141cfb26c`, `0x141cfb270..0x141cfb94c`, `FUN_141e31310` (..`0x141e31c24`), `0x141cfb950..0x141cfbff4`, `0x141cddbb0` (..`0x141cddc87`), `0x141cf2d40..0x141cf3411`, `FUN_141d4f340` (..`0x141d4fcca`) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:326-353
- Technique `FUN_141e30890..0x141e312d5`: refs `0x141e3119a`, Topology ref `0x141e311bc`, literal ref `0x141e311cf`, `0x145209950` ref `0x141e31269`; Passes tail `FUN_141f117a0` (..`0x141f11e71`); RootSignature chunk `0x141d73b60..0x141d73bde`, serialiser `FUN_141d643b0` (..`0x141d64d57`); `0x141e312e0` (..`0x141e3130a`) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:355-365
- Pass `FUN_141e2b030..0x141e2bdb4`; stage table at `0x145209650` with base `0x145209358 + 0x2f8`; StateBlockName table `0x145209560` entries `0x1452099c8, 0x1452099d8, 0x1452099e8, 0x1452099f8, 0x145209a88, 0x145209a98, 0x145209aa8, 0x145209ab8` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:368-374
- RenderTargetsN slot `FUN_141f31e80..0x141f32027`: instructions `141f31e95 MOV R8,RDX`, `141f31e98 LEA R9`, `141f31e9f LEA RDX,[0x145058714]`, `141f31eae MOV EAX,[RBX]/CMP EAX,1`; DynamicColor call sites `0x141f31f19, 0x141f31f3b, 0x141f31f5d, 0x141f31f7f, 0x141f31fa1` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:377-392
- EFormat name string addresses ids 23-45 and some low ids: e.g. 24 R32G32_UINT `0x1451e9270`, 25 `0x1451e9260`, 26 `0x1451e9290`, 27 `0x1451e9280`, 28 `0x1451e92b0`, 29 `0x1451e92a0`, 30 `0x1451e92d8`, 31 `0x1451e92c8`, 32 `0x1451e92f0`, 33 `0x1451e92ec`, 34 `0x1451e9300`, 35 `0x1451e92fc`, 36 `0x1451e9310`, 37 `0x1451e930c`, 38 `0x1451e9320`, 39 `0x1451e931c`, 40 `0x1451e9340`, 41 `0x1451e9330`, 42 `0x1451e9348`; low ids 4 `0x1451e8dd4` .. 22 `0x1451e9258` (full table at the src lines) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:412-433
- Effect-file chunk refs `0x141ce8756`, `0x141ce8867`, VertexLayout `0x141ce8972`, RootSignature `0x141ce890a` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:438
- Pass StateBlocks attribute literals (pointer table 0x145209560): StateBlockName0 0x1452099c8, 1 0x1452099d8, 2 0x1452099e8, 3 0x1452099f8, 4 0x145209a88, 5 0x145209a98, 6 0x145209aa8, 7 0x145209ab8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:308
- Shared FileDB list-adapter slots 0/2/3/4 (5-slot adapter structs, slot 1 = factory): 0x141f1460 reset, 0x141f1470 next, 0x141f1480, 0x141f1490 create-for-write (addresses printed with 7 hex digits in source; recheck in exe) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:120
- RenderTargetsN serialiser 0x141f31e80 per-field call sites loading the EFormat table 0x145f04be0/0x145f04a70: DynamicColor0 0x141f31ef7, then 0x141f31f19, 0x141f31f3b, 0x141f31f5d, 0x141f31f7f, 0x141f31fa1, 0x141f31fc3, DynamicColor7 0x141f31fe5, DynamicDepth 0x141f32007; literals Predefined 0x145209a58, DynamicColor0 0x145209a68, DynamicColor1 0x145209a78, DynamicColor6 0x145209ac8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:362
- Technique base serialiser 0x141e30890 RenderTargets0..7 literal refs: RenderTargets0 0x1452096f8 (ref 0x141e311cf) ... 5 0x1452099a8, 6 0x1452099b8, 7 0x145209950 (ref 0x141e31269); other attribute refs 0x141e3119a, 0x141e311bc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:148
- Full EFormat index -> literal address table (46 entries, 0x145f04a70), e.g. 24 R32G32_UINT 0x1451e9270, 27 R16G16B16A16F 0x1451e9280, 32 R11G11B10F 0x1451e92f0, 43 BC7 0x1451e9344, 44 BC7_SRGB 0x1451e9018, 45 NULL 0x1451e900c; per-row addresses in source table — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:470
- Function end addresses of the .fxo serialiser catalogue (e.g. EffectFile 0x141cdd660..0x141cddba1, define element 0x141db3d40..0x141db4659, pass 0x141e2b030..0x141e2bdb4, root-signature 0x141d643b0..0x141d64d57, string-table getter 0x14009c2d0..0x14009c341) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:558
- Effect-source parser references for VertexLayout 0x141ce8972, RootSignature 0x141ce890a, other attributes 0x141ce8756/0x141ce8867 (parses effect source language, not .fxo) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-FXO-SCHEMA.md:404

## 3. .fxo cache name and hashes (Resolver)

### Cache filename (from ANNO1800-SHADER-FXO-MAP.md)
- <hash1>_<hash2>_<hash3>.fxo — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:481-482
- hash1 1322b0adf14ac311be950389d1a13dc9 constant; FUN_141e99d80 reads *(manager+0x48)+0x50; input NOT FOUND — [PROVEN data / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:484-490
- hash2 = MD5 of shipped .fx bytes (FUN_141e99a50 @0x141e99e77); 89 .fx, 98 hash2, 80 match 55,104 (96.96%); 9 .fx no container; 18 unknown = bytecode-less; normalisation tests negative (OPEN) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:492-523
- hash3 = MD5(stem|variant|GlobalDefines|LocalDefines), NAME= for name-only — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:525-547
- Call chain FUN_141e99d80 / FUN_141e99c20 / FUN_141db4be0 / FUN_140091b10 with instruction addresses and literals — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:549-586
- MD5 0x144416a40/0x144416a90/0x1444168e0, hex 0x140091d70; other hash init sites — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:588-608
- FindTechniqueSetByName 0x141e9b9b0 field stores — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:610-626
- RegisterTerrainTechnique 0x141da5990 LocalDefines 14 rows with conditions/addresses; only 1-9 ship — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:628-655
- CEngineSettingsCtor 0x141c34cd0 +0x174..+0x177 = 0x01010101 (+0x178 CAVITY); per-frame writer OPEN (INFERRED 0x141e670d0) — [PROVEN / INFERRED] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:655-658
- InitTerrainBakingPass 0x141de8900 BAKE_HEIGHT_MAP / BAKE_NORMAL_MAP rule; 288/288 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:660-673
- Reproduction totals 8,736/55,104; family lists; unreproduced families; viewer consequence — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:675-710
- FUN_141e9a040 / FUN_141e97d00 compiler-job name, slot 0x145207208; +0x60 producer OPEN — [PROVEN / UNKNOWN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:712-720
- Repro tools; exe SHA-256 c323fd6b...da1e7 — [LEAD (tooling)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:722-734

### Bytecode-less families (from ANNO1800-SHADER-FXO-MAP.md)
- 1,728 containers = 18 families = 18 constants_*.fxh headers with cbuffer (table of hash2/size/header) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:736-760

### Bytecode-less families (cont.) (from ANNO1800-SHADER-FXO-MAP.md)
- Remaining family rows: global constants.fxh 6b6e2ec5... (88 users), inland water 8515bfe8..., cloth 9e86a9e7..., gui b74effe9..., terrain c2403afd... (terrain.fx +2), sky/scattering cb890964... (19), SSAO d98fbb93..., debug e4031696..., ocean e8d0c689... (14), phoenix_gui ece7a6c5... — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:761-770
- Totals: 1,728 containers, 37 cbuffers, 306 members, 94 resource constants, 4 samplers (global), 0 techniques/shaders — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:772-776
- Layout container: GlobalResourceConstants/None/Desc {Name, Type, Count, Dimension, ResourceBindFlag}; GlobalConstantBuffers {Name, Size, Shared, Qualifier}/Constants; TemplateConstantBuffers only cbPerContext; no DXBC — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:778-785
- Per-family member lists (cbShadow 10, cbShadowPartition 3; particle; model cbModelFast/cbModelConfigData/cbModel in 48/96 (FAST_DX12_MODEL_RENDER_PATH correlation INFERRED); cbDecal; cbPostEffect 24; cbGhost; cbProp/cbPropCulledRender; light; global cbPerFrame 91 / cbCamera 19 / cbPerContext + 4 samplers constants.fxh:350-360; inland water; cloth; GUI; terrain cbTerrainRenderParams 10 / cbTerrainNode 6 + 10 resources; sky cbScattering 13; SSAO 18+3; debug 7; ocean 5 buffers; Phoenix 4 buffers) — [PROVEN data, names/order only] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:787-806
- Rule: 21 constants*.fxh, 18 with cbuffer = 18 families; eye_adaptation/impostor (cbImpostor in comment)/probe (GI_CONVOLVE_GROUP_SIZE 16) have 0 — [PROVEN data (count-level corroboration)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:808-836
- FxoDoc tool; 89 .fx include 52 .fxh, 59 transitive; ffx_a.h/ffx_cas.h NOT FOUND in data/shaders/include — [PROVEN data / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:838-851
- Common 96-row variant grid: DX_VERSION 110/120, SHADER_QUALITY 0/1/2, AA_SAMPLES 1/2/4/8, SHADER_AA_SAMPLES by quality, MSAA_ENABLED iff AA>1, *_VERSION 50/51, RD_FX_VERSION 0_131, SHADER_LEAN 1, 8 flag names; flag-set pairing unexplained — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:853-860
- Engine compiles shared constant headers as layout-only effects — [INFERRED]; Type/Count/Size binary not decoded, family hash2 not recovered — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:862-867

### .fxo cache name (from ANNO1800-SHADER-CACHE-MAP.md)
- Filename `data/shaders/cache/<hash1>_<hash2>_<hash3>.fxo`, three 32-hex — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:30
- hash1 constant `1322b0adf14ac311be950389d1a13dc9` in all 56,832 containers; read from std::string `*(manager+0x48)+0x50`; input not recovered (132 digests of 22 candidates tested) — [PROVEN value]/[NOT FOUND input] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:34-38; ENGINE-SHADER-CACHE-HASH3.md:57,216-218
- hash2 = MD5 of shipped .fx bytes (water_ocean 4578c433..., terrain_baking c157893f..., water_reflection 7b84ffb7..., ghost 841c580b...) — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:42-50
- Population: 89 .fx, 56,832 .fxo, 98 distinct hash2, 80 match shipped .fx covering 55,104 (96.96%), 9 .fx without container (eye_adaptation, local_update_mask_blur, misc_cubic2equi, model_impostor, model_vertex_anim, model_video, phoenix_gui, prop_impostor, prop_pebble), 1,728 containers (18 families x96) without source — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:54-79
- 18 unsourced families have zero DXBC / zero entry points (1,976-30,408 B) vs copy 35,008-36,152 B; normalisation tests found none — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:65-83
- model_pbr.fx largest family 19,488 containers — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:85
- Name builder FUN_141e99d80: hash2 via FUN_141e99a50 (0x141e99e77), hash3 via FUN_141e99c20 (0x141e99eaf), format "%hs_%hs_%hs" 0x14520b850 (0x141e99ef3), CALL FUN_140052fe0; caller FUN_141e9c410 (/FUN_141e9ca70) appends .fxo with %ls%ls%ls (0x14520b970, 0x14520b868) — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:48-58
- FUN_141e9a040 (974 instr) composes data/shaders/cache/<name> from effect +0x60 field, appends to buffers +0xc0..+0x160; only caller FUN_141e97d00 (virtual, slot 0x145207208) sets strings near 0x14520b9c0 (data/shaders/, cache/, include/, *.fxh, *.fx, preprocessed, binaries, sources); +0x60 producer NOT FOUND (compiler-job object, not needed for hash3) — [LEAD]/[NOT FOUND] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:128-137; ENGINE-SHADER-CACHE-HASH3.md:212-215

### hash3 (from ANNO1800-SHADER-CACHE-MAP.md)
- hash3 = MD5(stem|variant|GlobalDefines|LocalDefines), NAME=VALUE joined ';', name-only define written `NAME=`, no trailing ';', ends with '|' if locals empty — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:20-44
- stem from EffectFile+0x08 via path object +0x68 (FUN_140088a30 flag 0); flag 1 combines +0x68 and +0x88 (name+ext, INFERRED) for hash2 lookup; stem form verified by data, not producer — [PROVEN by data]/[INFERRED] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:26,130-133,225-227
- Example text for copy (hash3 06ab586b...): `copy||AA_SAMPLES=8;DIRECTX11=;...;vs_max=vs_5_0|` — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:35-39
- FUN_141e99c20: R9=EffectFile+0xa0 (0x141e99c68), R8=+0x88 (0x141e99c6f), RCX=+0x08 (0x141e99c7d), CALL FUN_141db4be0 (compose), CALL FUN_140091b10 (MD5->hex) — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:61-67
- FUN_141db4be0 composition: path FUN_1400883d0, stem FUN_140088a30, CP_UTF8 via CALL [0x144ec9408] (INFERRED WideCharToMultiByte), append FUN_14004f460, "|" 0x1450ca1f8, ";" 0x1451eb9d0, "=" 0x14506c774; addresses 0x141db4c16..0x141db4f3f — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:70-86
- MD5: wrapper FUN_140091b10 (object vtable 0x145050ad8 size 0x70); Init 0x144416a40, Update 0x144416a90, Final 0x1444168e0, transform 0x144416bd4..0x144417627 (K[0] at 0x144416c68), hex 0x140091d70 (lowercase) — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:88-108
- FindTechniqueSetByName 0x141e9b9b0: path normaliser FUN_141e9b890; EffectFile+0x08 name; GlobalDefines from *(CShaderManager+0x58)+8 -> +0x88; param4 copy FUN_141f2a370 -> +0xa0 (store FUN_141cfe320); param5 variant -> +0xb8 (FUN_14004f350) — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:112-124,245-249
- EffectFile serializer FUN_141cdd660 tags "GlobalDefines" (0x1451ec398) +0x88, "LocalDefines" (0x1451ec388) +0xa0 via 0x141cf2590 — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:126-128,330-331
- Other MD5/SHA-1 init sites (not on shader path): MD5 0x14403ae8f (FUN_14403ac40), 0x144044d39 (FUN_144044ca0), 0x1440457f9; SHA-1 FUN_14487a210 x3, FUN_1448bad20, FUN_144af42e0 — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:175-188
- First count: 2,976 reproduced, 30 families 96/96 (list: copy, debug_overdraw, debug_post, decal_generate_detail, generate_mips, gui_font, gui_icon, misc_arrow, posteffect_* (aa_bloom, blur, cas, colorgrade, colorize, debugview, fisheye, godrays, lensflare, mirage, motionblur, overdraw, radialblur, snowdrift, ssr, vignette, worldend), probe_gi, sky, street, water_inland_water, water_reflection); superseded by 8,736 / 58 families — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:147-162,192-195
- Contradiction: KEY doc and early HASH3 say LocalDefines not stored in container; later HASH3 section says for terrain families serialized table == vector exactly, for cloth not — [PROVEN later] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:119-122 vs ENGINE-SHADER-CACHE-HASH3.md:233-238
- cloth per-shader table (NORMAL_ENABLED, DYE_MASK_ENABLED, LOGO_ATLAS_ENABLED, RIPPLES_ENABLED, NUM_BONES_PER_VERTEX=0; 864/1,056 have one) did not reproduce as LocalDefines — [PROVEN negative] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:200-207
- 18 bytecode-less families vs 89 stems: 0 hits — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:170-171

### LocalDefines producers (from ANNO1800-SHADER-CACHE-MAP.md)
- RegisterTerrainTechnique 0x141da5990: path table 0x1451f56f0 (terrain.fx, terrain_arctic.fx, terrain_africa.fx); param4 vector; CALL 0x141e9b9b0 at 0x141da62a5 — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:256-264
- Terrain local define order: TERRAIN_BAKED_TEX_SIZE=512 (u32 0x1451fd3c0, name 0x145200718, FUN_141e09d10); DIFFUSE_ENABLED tset+0x29; BUMP_ENABLED settings+0x174; NORMAL_ENABLED tset+0x2a&&+0x175; PARALLAX_ENABLED +0x2b&&+0x176; SELF_SHADOWING_ENABLED +0x2c&&+0x177; TINT_MAP_ENABLED +0x2d; GRIT_ENABLED +0x2e; CAVITY_MAP_ENBLED (sic) +0x2f&&+0x178; DISABLE_CLUSTERED_SHADING +0x30==0; SHOW_WIREFRAME +0x31; SHOW_TERRAIN_SLOPES +0x32; SHOW_TERRAIN_ELEVATION +0x33; USE_FACE_NORMALS +0x34 (string addresses per row) — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:268-283
- Shipped terrain containers use only first 9 names; last 5 paths never taken — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:285-292
- CEngineSettingsCtor 0x141c34cd0 writes `[rdi+0x174] = 0x01010101` (0x141c34f42); per-frame writer open, INFERRED UpdateFrameConstants 0x141e670d0 (copy from other object +0x440; listing stub) — [PROVEN]/[INFERRED] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:294-300
- InitTerrainBakingPass 0x141de8900: BAKE_HEIGHT_MAP (0x145201bd0) if settings+0x174||+0x176||+0x177; BAKE_NORMAL_MAP (0x145201f88) if +0x175; push 0x141cf16d0; 288/288 terrain_baking reproduce; shipped sets {}, {NORMAL}, {HEIGHT,NORMAL} — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:302-326
- Result: 8,736/55,104 reproduced, 58 families; terrain/africa/arctic 288 each; terrain_compress 96 (TERRAIN_COMPRESS_THREAD_GROUPS_X=8,_Y=8, HEIGHT_COMPRESS_DELTA_COUNT=3, producer not traced); particle 1,632; water_ocean 192; ambient_ssao 192; 20 more 96 each; partial cloth 96/1,056, model_lowpoly 288/1,440, prop_plant 192/6,336, decal_pbr 96/5,184; prop_decal, prop_terrain, model_pbr, model_decal 0 — [PROVEN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:335-360,379-390
- Open: variant string meaning; producer of LocalDefines for non-terrain families; 46,368 unmatched; settings+0x174..0x178 writer — [UNKNOWN] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:362-373
- Evidence files: research/anno1800/old-docs/.../engine-shader-hash3.tsv, engine-shader-localdefines.tsv; tools ShaderCacheProbe, FxoDefs, FxoDump, hash3_rule.py, crack_hash3.py, compare_shader_cache.py — [LEAD] — src: Old docs/E/ENGINE-SHADER-CACHE-HASH3.md:15,140-142,356; ENGINE-SHADER-CACHE-KEY.md:15-25
- Viewer FxoCatalog (src/IslandEditor.Formats/Effects/FxoCatalog.cs) scans 56,832 files; direct lookup possible for empty-LocalDefines families — [LEAD] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:141-149
- Exe SHA-256 c323fd6b...da1e7 — [LEAD] — src: Old docs/E/ENGINE-SHADER-CACHE-KEY.md:152-153

### 18 bytecode-less families = constant-layout containers (from ANNO1800-SHADER-CACHE-MAP.md)
- All 18 bytecode-less families (1,728 containers) match exactly one shipped constant header under data/shaders/include/ that declares >=1 cbuffer (member names + order identical); 21 constants*.fxh, 18 with cbuffer — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:8-11,110-131
- hash2 -> header: 0149259f.. constants_shadow.fxh (shadow.fx); 0b02804d.. constants_particle.fxh; 0c774f30.. constants_model.fxh (21 users); 1c9d4ff2.. constants_decal.fxh; 2ab11ba8.. constants_posteffect.fxh (17); 2bcb25e7.. constants_ghost.fxh; 2c951660.. constants_prop.fxh (9); 3b7d205a.. constants_light.fxh (34); 6b6e2ec5.. constants.fxh (88); 8515bfe8.. constants_inland_water.fxh; 9e86a9e7.. constants_cloth.fxh; b74effe9.. constants_gui.fxh; c2403afd.. constants_terrain.fxh (3); cb890964.. constants_scattering.fxh (19); d98fbb93.. constants_ssao.fxh; e4031696.. constants_debug.fxh; e8d0c689.. constants_water.fxh (14); ece7a6c5.. constants_phoenix_gui.fxh (sizes per row in source) — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:24-43
- Totals: 37 cbuffers, 306 members, 94 resource constants, 4 samplers (global only), 0 techniques/shaders — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:48-50
- Container = FileDB v3 doc root EffectFile: GlobalDefines/None{Name,Value}, LocalDefines/None, Shaders, RenderStateBlocks, SamplerStateBlocks, LocalResourceConstants, GlobalResourceConstants/None/Desc{Name,Type,Count,Dimension,ResourceBindFlag}, GlobalConstantBuffers/None{Name,Size,Shared,Qualifier}/Constants/None/Desc, LocalConstantBuffers, TemplateConstantBuffers (only cbPerContext), Techniques — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:54-70
- cbuffers per header: constants.fxh cbPerFrame,cbCamera,cbPerContext; cloth cbCloth; debug cbDebug; decal cbDecal; ghost cbGhost; gui cbGUI; inland_water cbInlandWater; light cbPointLights,cbSpotLights,cbDecals; model cbModelFast,cbModel,cbModelConfigData; particle cbParticleOffsets,cbParticleNonEmitterBound,cbParticleSortingIndices,cbParticleWaveConstants; phoenix_gui cbPhoenixGUI,cbPhoenixSoftMask,cbPhoenixEffects,cbPhoenixSprites; posteffect cbPostEffect; prop cbProp,cbPropCulledRender; scattering cbScattering; shadow cbShadow,cbShadowPartition; ssao cbSSAOGlobal,cbSSAOPerDraw; terrain cbTerrainRenderParams,cbTerrainNode; water cbWater,cbOceanFFT,cbOceanFFTPerCall,cbFFTPerCall,cbHeightMapInit — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:112-131
- No-cbuffer headers: constants_eye_adaptation.fxh (reads cExposureBuffer declared constants_posteffect.fxh:75), constants_impostor.fxh (cbImpostor commented out lines 11-17), constants_probe.fxh (#define GI_CONVOLVE_GROUP_SIZE 16) — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:132-134
- Per-family member lists (full lists in source lines): cbShadow 10 members (cUsedShadowPartitions..cInvertCloudShadows), cbShadowPartition (cMtxShadowVP, cShadowPartitionRecSize, cCurrentCascade), shadow resources cShadowMap,cShadowDepthMap,cShadowStencil,cShadowInformation; cbPerFrame 91 members; cbCamera 19; cbPerContext cViewport,cRenderPassHints; samplers cAnisoBorderSampler,cAnisoWrapSampler,cPointClampSampler,cPointMirrorSampler (constants.fxh:350-360); cbTerrainRenderParams 10 / cbTerrainNode 6 and terrain resources (cNodeNormalMap..cTerrainVegetateDiffTex); cbWater 6, cbOceanFFT 12, cbOceanFFTPerCall 5, cbFFTPerCall 5, cbHeightMapInit 6; cbPostEffect 24; cbScattering 13; cbSSAOGlobal 18 / PerDraw 3; etc. — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:150-299
- Local defines seen: DECLARE_SHARED_TEXTURES (shadow, global); PARTICLE_MAX_MATERIAL_COUNT, PARTICLE_MAX_FRAME_COUNT, _BY_128, PARTICLE_MAX_SORTED_PARTICLE_COUNT_BY_4, PARTICLE_LINE_SEGMENT_COUNT; FAST_DX12_MODEL_RENDER_PATH; MAX_NUM_PHOENIX_SPRITE_CONSTANTS, MAX_SIMULTANEOUS_PHOENIX_SOFTMASKS — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:157,168,178,299
- Model family 48/48 split: FAST_DX12_MODEL_RENDER_PATH containers lack cbModel — causation [INFERRED] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:303-307
- 96-row variant grid: DX_VERSION 110/120 (DIRECTX11/12), SHADER_QUALITY 0/1/2, AA_SAMPLES 1/2/4/8, SHADER_AA_SAMPLES 1/2/4 set by SHADER_QUALITY, MSAA_ENABLED when AA>1, *_VERSION 50/51, RD_FX_VERSION 0_131, SHADER_LEAN 1; 24 value combos x4 flag sets; 8 flags DISABLE_GLOBAL_ILLUMINATION, DISABLE_CLUSTERED_SHADING, DISABLE_LSAO_SAMPLING, DISABLE_SSAO_SAMPLING, HDR_ENABLED, PREZ_NORMAL_RT_ENABLED, USE_COMPLEX_LIGHTING, DISABLE_EYE_ADAPTATION — [PROVEN (data)] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:313-333
- Engine compiles each shared constant header as a layout-only effect and caches it (tables marked shared global_table / root_descriptor12 / root_constant12) — [INFERRED] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:345-353
- ffx_a.h / ffx_cas.h (AMD FidelityFX) referenced but not at data/shaders/include/ — [NOT FOUND] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:86-88,368-369
- Limits: Type/Count/Size binary not decoded; pairing of flag set to row unexplained — [UNKNOWN] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:363-376
- Evidence: research/anno1800/old-docs/.../engine-shader-families.tsv; tool tools/annore/shipped/FxoDoc — [LEAD] — src: Old docs/E/ENGINE-SHADER-FAMILIES.md:21,79-83

### Recheck additions (batches 08/29/34/36)
- Shader-cache hash call trace: `0x141e99efa` format, `0x141e99c8b CALL FUN_141db4be0` compose text, `0x141e99c9a CALL FUN_140091b10` MD5; compose: `0x141db4c28` stem (+0x68), `0x141db4caf/0x141db4d5c` CP_UTF8 (INFERRED WideCharToMultiByte), `0x141db4d7c` append, "|" `0x1450ca1f8` at `0x141db4dd8/0x141db4e07/0x141db4ed0`, variant effect+0xb8 `0x141db4dfc`, ";" `0x1451eb9d0` at `0x141db4e4b/0x141db4f0d`, "=" `0x14506c774` at `0x141db4e7d/0x141db4f3f` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:557-579
- MD5 wrapper `FUN_140091b10` (vtable `0x145050ad8`, size 0x70; size read `0x140091b46`): MD5_Init call `0x140091bf5`, Update `0x140091c08`, Final `0x140091c35`, hex `0x140091c89`; MD5_Init constant store `0x144416a61`; Update bit counter `0x144416abc/0x144416ac2`; Final pad byte `0x144416902`, transform `0x144416bb0`; hex nibble `0x140091dcc..0x140091e02`; shader-cache init site `0x144416a63/0x144416a6a`; other init sites `0x14403ae96`, `0x144044d40`, `0x144045800`, SHA-1 `0x14487a2ab/2b3`, `0x14487a38b/393`, `0x14487a4e3/4eb`, `0x1448bae92/0x1448bae9e` (fragment `0x1448bad43`), `0x144af4493/0x144af449a` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:581-608
- csBlurUndiscovered .fxo name hash `..._7b0603e4af95a325e740516143073a9e.fxo` (1,616 B) — PROVEN (game data) — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:216

## 4. Defines: global list, per-effect table, define assembly (Initializer)

### Global define assembler 0x141cb02a0 (from ANNO1800-MATERIALS-SHADERS-MAP.md)
- Flag word [RBX+0x38] (141cb030b): bit 16 -> VOLUME_DAMAGE_EFFECT (0x1451eb628); bit 22 -> SKIPPED_DEPTH_PRE_PASS (0x1451eb660 via 0x141cb03f0); FAST_DX12_MODEL_RENDER_PATH (0x1451eb640) unless global [+8] outside {1,2} or [+0xe4]&0x40; ENABLE_MODEL_SHADOW_GPU_CULLING (0x1451eb688) unconditional; value string 0x14504cb43 empty — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1194-1211

### Per-effect define table (from ANNO1800-SHADER-FXO-MAP.md)
- Defines are exe code (one function per effect group with typed add-define helpers); resolved copy serialised into each .fxo; ParseDefinesString 0x141eecb50 splits on space '=' ',' — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:903-912
- Search: stale filedb_leaves.tsv not live (605,409 entries); exe scan 101/146 names ASCII in one band, 0 UTF-16LE — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:914-923
- PE layout .text/.xtext (va 0x04ec9000 rawptr 0x04ec8600)/.rdata; define literals in .xtext — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:925-927
- Literal pool VA 0x1451eab90-0x14520e2b0 with 46 UTF-16 fx paths; adjacency not evidence; reached by RIP-relative lea only; 45 absent names are HLSL funcs/cbuffer members/BRDF_FLAG_*; ESM_EXPONENT/cExponentialShadowMap exist nowhere — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:929-943
- Emitter shape FUN_141d8a4d0 (if +0x28==0 -> add-defines -> FUN_141e9b9b0(DAT_1462bc728, +0x28, path, &defines, "", 0, +0x20, 0)); helpers FUN_141e09f60 float, FUN_141e08cc0 int, FUN_141e08f00 int, FUN_141e09d10 int-from-rodata; signedness OPEN — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:945-959
- environment.fx FUN_141d8a4d0 (0x141d8a4d0-0x141d8b909): SNOW/RAIN/DEBRIS_CELL_SIZE/EXTENDS, NUM_FOG_CONSTANTS, NUM_SCATTERING_VOLUME_CONSTANTS, CONSTANTS_PER_FOG_INSTANCE, CONSTANTS_PER_SCATTERING_VOLUME, POLLUTION_MAP_RESOLUTION (DAT_1451fcfe0), DOWNSAMPLE_FACTOR with literal/xref addresses (values must be read from those instructions) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:961-976
- misc.fx FUN_141d90840 (also registers misc_arrow.fx with null vector): NUM_GRID_HIGHLIGHT_CONSTANTS, NUM_WIRELINE_VERTEX_CONSTANTS, CONSTANTS_PER_BUILD_GRID, MAX_BUILD_GRID_CONSTANTS, CONSTANTS_PER_BUILD_GRID_STYLE, NUM_BUILD_GRID_STYLE_CONSTANTS, TERRAIN_LINE_SUBDIVISION_LENGTH — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:978-983
- light.fx FUN_141d8d180, borderline.fx FUN_141d84940, shadow.fx FUN_141da1ba0 (Z_REDUCTION_*, SHADOW_MAP_CASCADE_COUNT, SDSM_LIGHTSPACE_ARRAY_SIZE, rodata 0x1451fd480..0x1451fd490) define emitters — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:985-999
- environment.fx define literal/xref addresses (path literal 0x1451fd828 ref 0x141d8a836): SNOW_CELL_SIZE 0x1451fdeb8/0x141d8a542; SNOW_CELL_EXTENDS 0x1451fd7a0/0x141d8a56e; RAIN_CELL_SIZE 0x1451fd790/0x141d8a5b7; RAIN_CELL_EXTENDS 0x1451fd778/0x141d8a5fa; DEBRIS_CELL_SIZE 0x1451fd760/0x141d8a643; DEBRIS_CELL_EXTENDS 0x1451fd810/0x141d8a68c; NUM_FOG_CONSTANTS 0x1451fd7f8/0x141d8a6cf; NUM_SCATTERING_VOLUME_CONSTANTS 0x1451fd7d8/0x141d8a712; CONSTANTS_PER_FOG_INSTANCE 0x1451fd7b8/0x141d8a752; CONSTANTS_PER_SCATTERING_VOLUME 0x1451fd8a0/0x141d8a795; POLLUTION_MAP_RESOLUTION 0x1451fd880/0x141d8a7ce (value DAT_1451fcfe0); DOWNSAMPLE_FACTOR 0x1451fd868/0x141d8a811 (values read at those instructions) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:961-976
- misc.fx define literal/xref addresses: NUM_GRID_HIGHLIGHT_CONSTANTS 0x1451fe450/0x141d91256; NUM_WIRELINE_VERTEX_CONSTANTS 0x1451fe4f8/0x141d91282; CONSTANTS_PER_BUILD_GRID 0x1451fe4d8/0x141d912c5; MAX_BUILD_GRID_CONSTANTS 0x1451fe4b8/0x141d91308; CONSTANTS_PER_BUILD_GRID_STYLE 0x1451fe498/0x141d9134b; NUM_BUILD_GRID_STYLE_CONSTANTS 0x1451fe578/0x141d9138e; TERRAIN_LINE_SUBDIVISION_LENGTH 0x1451fe558/0x141d913d7 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:978-983
- light.fx (FUN_141d8d180) defines NUM_LIGHT_CONSTANTS 0x1451fdb30/0x141d8d1b8, CONSTANTS_PER_POINT_LIGHT 0x1451fdb10/0x141d8d1dc, CONSTANTS_PER_POINT_LIGHT_LENSFLARE 0x1451fdae8/0x141d8d215, CONSTANTS_PER_SPOT_LIGHT 0x1451fe300/0x141d8d24e, CONSTANTS_PER_QUAD_LIGHT 0x1451fe2e0/0x141d8d287, CONSTANTS_PER_PROJECTOR_LIGHT 0x1451fe2c0/0x141d8d2c0; borderline.fx (FUN_141d84940) MAX_INTERSECTING_CIRCLES 0x1451fd740/0x141d84989, NUM_INTERSECTION_AREA_CONSTANTS 0x1451fd720/0x141d849ac, CONSTANTS_PER_INTERSECTION_AREA 0x1451fdc00/0x141d849e5; shadow.fx (FUN_141da1ba0) NUM_GRID_HIGHLIGHT_CONSTANTS @0x141da1bd4, Z_REDUCTION_THREADGROUP_DIM 0x1451ffc18/0x141da1bf3 (DAT_1451fd490), Z_REDUCTION_THREADGROUP_SIZE 0x1451ffbf8/0x141da1c27 (DAT_1451fd488), Z_REDUCTION_TILE_SIZE 0x1451ffbe0/0x141da1c5b (DAT_1451fd48c), SHADOW_MAP_CASCADE_COUNT 0x1451ffbc0/0x141da1c93, SDSM_LIGHTSPACE_ARRAY_SIZE 0x1451ffca0/0x141da1cc7 (DAT_1451fd484) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:985-999
- NUM_BONES_PER_VERTEX FUN_141ca86b0 = min(byte[obj+0x68], 16) "%d"; read-back FUN_141ca8a90 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1001-1003
- TERRAIN_BAKED_TEX_SIZE=512 in all 864 terrain variants only — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1005-1008
- .fx source path NOT stored in .fxo; define coverage across 98 families — [PROVEN data / NOT PRESENT] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1010-1019
- data1.rda 57,000 entries; extra bytes = 156 sources + 12 .fxb — [INFERRED] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1021-1026
- No shipped data file holds the table; ESM sampler never compiled (INFERRED); registry shape OPEN (0x1451fd020, 0x159b38034, region 0x1451fcef0-0x1451fd140); pending emitters MAX_RIVER_FLOW_SPEED, UNDERWATER_*, PARTICLE_*, FFT_*, DCLUSTER_*; 146 undeclared symbols = harness failure — [NOT FOUND / INFERRED / UNKNOWN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1028-1050

### Global define list (from ANNO1800-SHADER-FXO-MAP.md)
- Shader manager DAT_1462bc728 (writers FUN_141e97670 @0x141e9790b, FUN_141e97b50); +0x58 global define vector (0x40-B {name,value}), +0x180 dirty, +0x188 3 terrain effects — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1062-1069
- Effect object 0x170 B (ctor 0x141cdc110): +0x88 copy of globals, +0xa0 local, +0x8 name, +0x152 arg6; ~65 FUN_141e9b9b0 call sites — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1071-1077
- Primitives FUN_141db4800, FUN_141db46f0, FUN_141e99930, FUN_141e997c0, FUN_141cf18f0/FUN_141cb03f0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1079-1083
- FUN_141e78ef0 syncs CEngineSettings (DAT_1462bc5e8) +0xe8/+0xe9/+0xea to DISABLE_CLUSTERED_SHADING/HDR_ENABLED/USE_COMPLEX_LIGHTING; only data ref 0x145207e90 (INFERRED callback, selector OPEN) — [PROVEN / INFERRED] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1085-1099
- CEngineSettings+0x50 -> +0xe8/+0xe9/+0xea via FUN_14f8db900 (0 / 1 / >=2 table); ctor default 0x7fffffff; applier @0x141c35959 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1101-1113
- FUN_141e98260: RD_FX_VERSION ("%d_%d", 0, 0x83), SHADER_QUALITY=+0x68, SHADER_AA_SAMPLES=1<<min(q,2), MSAA_ENABLED, SHADER_LEAN, ENABLE_TOOL_DEBUG_SHADERS; version builder 0x141d58204 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1115-1131
- Terrain registrar callers and feature vcall [DAT_1462bc5e0]+0x80 gating defines 2-6 (target OPEN) — [PROVEN / UNKNOWN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1133-1146
- FUN_141db4870 per-effect-only string for FUN_141f78140 vs hash3 text with globals — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1148-1151

### Compiling shipped .fx sources; per-effect define table (src ENGINE-PIPELINE-INVENTORY.md section 7; note AGENTS.md section 5 now requires binding the shipped .fxo, so the DXC-from-source path is historical) (from ANNO1800-SHADER-MAP.md)
- DXC 10.0.26100 test on shipped fx/terrain.fx (ps_6_0 psTerrain): blockers = FX9 technique/pass/renderstateblock/sampler_state blocks (89 files), global_table/shared_context/root_descriptor12 annotations, DEFINESAMPLER, comparison sampler cLinearClampCmpSampler, AA_SAMPLES, forward refs (GetShadow used :191 defined :196; SampleCascadedShadowmap used :208 defined :328), FX9 material blocks (24 files) — [PROVEN (old: compile test)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:158
- tools/shaderprep (preprocess.py, compile_all.py, effects.json: 84 effect files, 700 pass declarations, 411 unique file/stage/entry triples): 70/411 compiled (ps 39/177, vs 28/136, cs 3/68, gs 0/25, hs 0/2, ds 0/3); remaining errors undeclared identifier 221, unknown type 106, missing semantics 5, non-scalar ternary 5 — [PROVEN (old: tool run)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:183
- Contradiction: §7.1 hypothesis "corpus is the union, effects see too many headers" was falsified by §7.2 closure analysis (tools/shaderprep/closure.py, 431 include lines, 0 unresolved): closures 1-32 of 67 headers (median 7); 286/341 failing entries name a symbol absent from own closure, 261 name one no shipped header defines — [PROVEN (old: measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:224
- intrinsics_dx.fxh included by 0/431 include lines yet MatrixFromRowVectors/equal/ScaleMatrix used by 14 .fx + 3 headers; constants_terrain.fxh reached by 0/84 effects while 38 include functions_terrain.fxh using its constants (:567/:581); 84 macros used but defined in none of 156 files => engine injects headers and a per-effect define table — [PROVEN (old: measured)] / injection [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:236
- Define table is exe code, one function per effect group (docs SHADER-DEFINE-TABLE.md): environment.fx -> FUN_141d8a4d0 emits SNOW_CELL_SIZE=10.0 at 0x141d8a542 from literal 0x1451fdeb8, DEBRIS_CELL_SIZE=4.0 at 0x141d8a643, NUM_FOG_CONSTANTS=512 at 0x141d8a6cf; NUM_BONES_PER_VERTEX = min(byte[obj+0x68],16) formatted in FUN_141ca86b0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:240
- Resolved defines ship per variant in .fxo GlobalDefines block: 56,832 .fxo (8.57 GiB) in maindata/data1.rda; tools/shaderprep/fxo_defines.py parses it; sample: AA_SAMPLES=1, SHADER_AA_SAMPLES=1, SHADER_LEAN=1, flags DIRECTX11, HDR_ENABLED, USE_COMPLEX_LIGHTING defined (empty value) — [PROVEN (old: game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:242
- Since at least one variant defines USE_COMPLEX_LIGHTING, the non-complex EnvIrradiance constant float3(0.30,0.37,0.40) is not necessarily what runs; terrain variant not located; all 56,832 .fxo share one filename hash so variants must be identified by content — [INFERRED] / terrain variant [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:244
- ESM_EXPONENT and cExponentialShadowMap absent from exe and 98 sampled .fxo; used only at environment.fx:1337-1338 => dead path — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:246

### Per-effect #define table lives in exe code (SDT) (from ANNO1800-SHADER-MAP.md)
- 84 macros used by shipped shader code are defined in none of 156 shipped .fx/.fxh; compile-diag list actually has 146 undeclared symbols, of which 101 exist as ASCII literals in Anno1800.exe (0 UTF-16LE); the 101 are the engine's own set — [PROVEN (old doc: byte scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:8, :36, :347-364
- Table is code: one emitter function per effect (group) calls typed add-define helpers with literal name + immediate/computed value, then registers effect with source path — [PROVEN (old doc, Ghidra decomp)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:14-17, :94-119
- PE layout: .text va 0x1000 raw 0x600 size 0x4ec8000; .xtext va 0x4ec9000 raw 0x4ec8600 size 0xf8b400; .rdata va 0x5e55000 raw 0x5e53a00 size 0x43f600; file offset +0xA00+0x140000000 = VA for .xtext literals; literals sit in .xtext (code+literals), section name proves nothing — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:41-51
- Literal band: 101 names in file 0x51ea190-0x520e2b0 (VA 0x1451eab90-0x14520e2b0) plus 46 UTF-16LE "data/shaders/fx/<effect>.fx" literals at file 0x51eaa20-0x520e080; layout is not source order (SNOW_CELL_SIZE at 0x1451fdeb8 outside the env block); adjacency never evidence, use xref — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:55-78
- NOT FOUND: no absolute 8-byte pointer or 4-byte RVA to these literals anywhere in exe (searched 0x1451eab90, 0x1451fd760, 0x1451fd828); reached by RIP-relative lea — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:80-83, :322
- 45 absent names are HLSL function names, cbuffer members, BRDF_FLAG_* (static uint at include/functions_lighting_base.fxh:90-94), plus ESM_EXPONENT/cExponentialShadowMap which exist nowhere — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:85-90
- Emitter shape: guard `*(param_1+0x28)==0` (not built yet); FUN_140051850(dst, L"…/x.fx") sets source path; FUN_141e9b9b0(DAT_1462bc728 registry, param_1+0x28 slot, path, &defines, &DAT_14504cb43 "", 0, param_1+0x20 out, 0) registers effect — [PROVEN (old doc decomp)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:98-118
- Add-define helpers: FUN_141e09f60 (grow FUN_141e09ea0) float; FUN_141e08cc0 (grow FUN_141e08c10) int; FUN_141e08f00 (grow FUN_141e08e50) int; FUN_141e09d10 (grow FUN_141e09c60) int read from rodata word; records 0x40 bytes; signed/unsigned difference between 08cc0 and 08f00 not established — [PROVEN helpers / UNKNOWN signedness] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:119-129
- environment.fx emitter FUN_141d8a4d0 (0x141d8a4d0-0x141d8b909), path literal 0x1451fd828 xref 0x141d8a836: SNOW_CELL_SIZE lit 0x1451fdeb8 xref 0x141d8a542 =10.0; SNOW_CELL_EXTENDS 0x1451fd7a0/0x141d8a56e =30.0; RAIN_CELL_SIZE 0x1451fd790/0x141d8a5b7 =8.0; RAIN_CELL_EXTENDS 0x1451fd778/0x141d8a5fa =30.0; DEBRIS_CELL_SIZE 0x1451fd760/0x141d8a643 =4.0; DEBRIS_CELL_EXTENDS 0x1451fd810/0x141d8a68c =60.0; NUM_FOG_CONSTANTS 0x1451fd7f8/0x141d8a6cf =512; NUM_SCATTERING_VOLUME_CONSTANTS 0x1451fd7d8/0x141d8a712 =1024; CONSTANTS_PER_FOG_INSTANCE 0x1451fd7b8/0x141d8a752 =2; CONSTANTS_PER_SCATTERING_VOLUME 0x1451fd8a0/0x141d8a795 =4; POLLUTION_MAP_RESOLUTION 0x1451fd880/0x141d8a7ce = DAT_1451fcfe0 0.25f; DOWNSAMPLE_FACTOR 0x1451fd868/0x141d8a811 =4 (values to be read at run time, not typed) — [PROVEN (old doc decomp)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:131-150
- misc.fx emitter FUN_141d90840 registers misc_arrow.fx with null define vector and misc.fx with built vector (granularity = per effect group): NUM_GRID_HIGHLIGHT_CONSTANTS 0x1451fe450/0x141d91256 =5; NUM_WIRELINE_VERTEX_CONSTANTS 0x1451fe4f8/0x141d91282 =256; CONSTANTS_PER_BUILD_GRID 0x1451fe4d8/0x141d912c5 =2; MAX_BUILD_GRID_CONSTANTS 0x1451fe4b8/0x141d91308 =128; CONSTANTS_PER_BUILD_GRID_STYLE 0x1451fe498/0x141d9134b =3; NUM_BUILD_GRID_STYLE_CONSTANTS 0x1451fe578/0x141d9138e =48; TERRAIN_LINE_SUBDIVISION_LENGTH 0x1451fe558/0x141d913d7 =1.0 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:152-169
- light.fx emitter FUN_141d8d180 (path L"data\\shaders\\fx\\light.fx"): NUM_LIGHT_CONSTANTS 0x1451fdb30/0x141d8d1b8 =256; CONSTANTS_PER_POINT_LIGHT 0x1451fdb10/0x141d8d1dc =3; CONSTANTS_PER_POINT_LIGHT_LENSFLARE 0x1451fdae8/0x141d8d215 =3; CONSTANTS_PER_SPOT_LIGHT 0x1451fe300/0x141d8d24e =4; CONSTANTS_PER_QUAD_LIGHT 0x1451fe2e0/0x141d8d287 =3; CONSTANTS_PER_PROJECTOR_LIGHT 0x1451fe2c0/0x141d8d2c0 =7 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:171-180
- borderline.fx emitter FUN_141d84940: MAX_INTERSECTING_CIRCLES 0x1451fd740/0x141d84989 =24; NUM_INTERSECTION_AREA_CONSTANTS 0x1451fd720/0x141d849ac =24; CONSTANTS_PER_INTERSECTION_AREA 0x1451fdc00/0x141d849e5 =2 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:182-188
- shadow.fx emitter FUN_141da1ba0: NUM_GRID_HIGHLIGHT_CONSTANTS 0x1451fe450/0x141da1bd4 =5 (shared name with misc.fx, agrees); Z_REDUCTION_THREADGROUP_DIM 0x1451ffc18/0x141da1bf3 = DAT_1451fd490 16; Z_REDUCTION_THREADGROUP_SIZE 0x1451ffbf8/0x141da1c27 = DAT_1451fd488 256; Z_REDUCTION_TILE_SIZE 0x1451ffbe0/0x141da1c5b = DAT_1451fd48c 128; SHADOW_MAP_CASCADE_COUNT 0x1451ffbc0/0x141da1c93 =4; SDSM_LIGHTSPACE_ARRAY_SIZE 0x1451ffca0/0x141da1cc7 = DAT_1451fd484 1024; rodata 0x1451fd480..490 = 0x800,0x400,0x100,0x80,0x10 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:190-201
- NUM_BONES_PER_VERTEX: per mesh/skinning state, FUN_141ca86b0 (xref 0x141ca87b7; read-back FUN_141ca8a90 xref 0x141ca8b25), literal 0x1451eab90; value = min(byte[obj+0x68] influences per vertex, 16) formatted "%d" (0x145050934 = "%d\0%i\0") — [PROVEN (old doc decomp)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:203-219
- Emitters not yet decompiled: MAX_RIVER_FLOW_SPEED, UNDERWATER_*, PARTICLE_*, FFT_*, DCLUSTER_* — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:339-341
- Effect registry array shape NOT proven: FUN_141d8a4d0 appears as data pointer at 0x1451fd020 and 0x159b38034; region 0x1451fcef0-0x1451fd140 mixes fn ptrs (0x141d8a4d0, 0x141d8b9a0), rodata ptrs and shared stub 0x14004ee00; no iteration site found — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:333-338
- ESM_EXPONENT / cExponentialShadowMap: 0 in exe, 0 in 98 .fxo, only use sites fx/environment.fx:1337-1338; SampleExponentialShadowMap path (environment.fx:1335-1341) never compiled — [NOT PRESENT (scan) / INFERRED never compiled] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:323-327
- include/defines.fxh (21,030 B) defines only PI, TWOPI, SPECULAR_EXPONENT_DEFAULT, SHADER_QUALITY, MAX_ANISOTROPY, BRDF_SHADOW_*, RPH_*, *_STENCIL_REF — none of the 84 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:315-317
- Harness-artefact undeclared symbols actually declared in headers: cTrnIslandMatrix0 constants_terrain.fxh:34; cTrnHeightPageUVFactor :37; cScatteringSunColor constants_scattering.fxh:26; cPropInstanceData constants_prop.fxh:20 (+constants_impostor.fxh:13); cShadowPartitionDivision constants_shadow.fxh:27; cWindRippleSpeed functions_environment.fxh:31; cVoxelTex constants_model.fxh:69; cHeightMap model_materials.fxh:17 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:351-361

### Shipped .fxo carries resolved defines (SDT) (from ANNO1800-SHADER-MAP.md)
- Every .fxo serialises resolved defines under EffectFile/GlobalDefines/None and EffectFile/LocalDefines/None as Name + Value text attributes; e.g. 1322b0ad…_358e9264…fxo (63,008 B, vsDecal/psDecal) 26 defines incl. AA_SAMPLES=1, DIRECTX11, DISABLE_CLUSTERED_SHADING, DISABLE_EYE_ADAPTATION=1, NUM_BONES_PER_VERTEX=0, NORMAL_ENABLED, HEIGHT_MAP_ENABLED; another 4,472 B fxo 24 defines incl RD_FX_VERSION=0_131, SHADER_LEAN=1, ps_max=ps_5_0 — [PROVEN (old doc, ShaderAudit dump)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:238-265
- Coverage over 98 families: NUM_BONES_PER_VERTEX 14/98, CONSTANTS_PER_BUILD_GRID 1, NUM_LIGHT_CONSTANTS 1, SNOW_CELL_SIZE 1, ESM_EXPONENT 0 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:267-277
- Cache name <32hex>_<32hex>_<32hex>.fxo: 1 distinct first (1322b0adf14ac311be950389d1a13dc9), 98 second (effect family), third per variant; .fx source path NOT stored in .fxo (0 hits ASCII/UTF-16); hash function not recovered (MD5 of path in 6 spellings failed) — [PROVEN / NOT FOUND hash] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:279-288
- .fxo blobs: 56,832 entries, 9,202,344,272 B stored, 6,089,211,620 B DXBC; 9 stage sets incl ds,hs,ps,vs and ds,gs,hs,ps,vs; 22-42 defines/effect (mode 30); fxc SM5.0 DXBC "HLSL Shader Compiler 10.1"; reader tools\ShaderAudit — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:292-301
- A .fxo shows value for one variant only; computed values (NUM_BONES_PER_VERTEX) must not be invented — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:370-373

### Shader manager, global vs per-effect defines (TERRAIN-DEFINES-RE) (from ANNO1800-SHADER-MAP.md)
- Shader manager global DAT_1462bc728, written only by FUN_141e97670 (0x141e9790b) and FUN_141e97b50 (0x141e97b74) — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:21-27
- Manager +0x58 = ptr to std::vector of 0x40-byte {string name, string value} = global define list (0x141e78f3a/0x141e78f41/0x141e78f56 SAR 6); +0x180 defines-changed byte (0x141e7908c); +0x188 array of 3 terrain-variant effect ptrs (0x141da5a0f) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:29-33
- Effect object 0x170 B, new at 0x141e9bbd1/0x141e9bbd6 (operator new 0x1443d5968), ctor FUN_141cdc110 (0x141e9bbe3); +0x88 copy of global list (0x141e9bc11 -> CALL 0x141cfe320 at 0x141e9bc2f/0x141e9bca6); +0xa0 copy of per-effect list from FUN_141e9b9b0 param_4 (0x141e9bc4c CALL 0x141f2a370; 0x141e9bcc6); +0x8 effect name (0x141e9bc64, 0x14004eec0); +0x152 byte = FUN_141e9b9b0 arg6 (0x141e9bc54/0x141e9bc5b); update path param_8!=0 repeats copies 0x141e9bfb0..0x141e9c02e — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:35-56
- Define-list primitives: FUN_141db4800 find by name (stride 0x40, FUN_14004e920 compare); FUN_141db46f0 insert-if-absent (append via FUN_141e0d800/0x141c37080); FUN_141e99930 erase by name (FUN_141e11700 shift) then vtable[0x10]; FUN_141e997c0 insert decimal of uint (_itoa_s via FUN_1443f1e34, buf 0x32, radix 10); FUN_141cf18f0/FUN_141cb03f0 append element (name + empty value) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:58-66
- FUN_141e78ef0 (1384 B, 0x141e78ef0..0x141e79457) = global settings->define sync; no code callers; only ref data word 0x145207e90 in shader-manager dispatch table (neighbours 0x145207e58 FUN_141e78ed0, 0x145207e78 FUN_141e794b0, 0x145207ea0 FUN_141e79460, 0x145207eb0 FUN_141e76e80); invoked indirectly as settings callback (selector not found; probed table bases 0x145207c00..0x145207eb0) — [PROVEN body / INFERRED callback / NOT FOUND selector] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:70-110, :361-367
- CEngineSettings singleton DAT_1462bc5e8 stored by ctor FUN_141c34cd0 at 0x141c34fa2 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:79-84
- Global toggles (value empty string 0x14504cb43): DISABLE_CLUSTERED_SHADING (0x145200798) defined iff settings+0xe8==0 (0x141e78f23, insert 0x141e790a0, remove 0x141e78fab); HDR_ENABLED (0x14520ade8) iff +0xe9!=0 (0x141e790db; insert 0x141e791c0, remove 0x141e7926b); USE_COMPLEX_LIGHTING (0x14520adf8) iff +0xea!=0 (0x141e7928f; insert 0x141e79370, remove 0x141e79417); polarity from branch targets — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:220-243
- +0xe8/e9/ea set from quality int settings+0x50 (0x141c35034 thunk 0x141c35c60 -> FUN_14f8db900): q==0 -> all 0; q==1 -> e8=0,e9=1,ea=1; q>=2 -> 1,1,1 (0x14f8db933..0x14f8dba27); ctor +0x50=0x7fffffff (0x141c34d78); config applier 0x141c35959 MOV [RBX+0x50],EAX (from [RDI+0x10]) — USE_COMPLEX_LIGHTING defined unless +0x50==0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:280-308
- FUN_141e98260 (SHADER_QUALITY owner, same manager vector/+0x180): callers 0x141d2ea42 (RCX=R13; +0x180 set 0x141d2e9ff, insert 0x141d2ea13) and 0x141d59ad2 (shader-version define builder DX/VS/HS/DS/GS/PS/FX_VERSION strings 0x141d5846c..0x141d59a3f). Emits RD_FX_VERSION (0x14520be80) "0_131" via "%d_%d"(0,0x83) 0x141e9840c..0x141e98480; SHADER_QUALITY (0x14520be90) = decimal of settings+0x68 (0x141e98723 -> 0x141e98741); SHADER_AA_SAMPLES (0x14520b878) = 1<<min(q,2) (0x141e98777..0x141e98786); MSAA_ENABLED (0x14520b8a0, 0x141e989ad); SHADER_LEAN (0x14520b820, 0x141e98c84); ENABLE_TOOL_DEBUG_SHADERS (0x14520b830, 0x141e98d40) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:245-265
- SHADER_QUALITY re-added when absent or settings+0x1b0 bit 0x100 set (0x141c3590b OR, compare 0x141c35905); ctor +0x68=0x7fffffff (0x141c34da2); applier 0x141c3597b, clamped vs 2 (0x141c35845, 0x141c358b3 CMOVLE) -> min(config,2) — [PROVEN / INFERRED clamp] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:267-269, :310-323
- SHADER_QUALITY not a Ghidra string item; raw byte scan single hit 0x14520be90; refs 0x141e98517, 0x141e986f5, 0x141e98726 all in FUN_141e98260 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:386-390
- FUN_141e9b9b0 builds compile key string via FUN_141db4870 (0x141e9ba4e) passed to FUN_141f78140(DAT_1462da2d8,…,param_6+0x10|2,0): effect name, empty default, per-effect KEY=VALUE joined ';' ("|" 0x1450ca1f8, ";" 0x1451eb9d0, "=" 0x14506c774); global list not in string, stays at effect+0x88; ~65 call sites — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:108-110, :160-165
- Open: manager instance identity for FUN_141e98260 callers INFERRED same singleton; writer of settings+0x1b0&0x20 not located; runtime values of +0x50/+0x68 not read — [INFERRED / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:376-385

### Recheck additions (batches 08/29/34/36)
- Effect create sites: `0x141e9ba22 CALL FUN_141e9b890` path normaliser; `0x141e9bc23` GlobalDefines vector; EffectFile+0x88 `0x141e9bc8b`, +0xa0 `0x141e9bcab`, +0xb8 variant `0x141e9bcf0`, name `0x141e9bc83`; update path `0x141e9bff3`, `0x141e9c00e`, `0x141e9c013` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:613-621,1072-1076
- Terrain define registrar instruction sites (param4 `0x141da6296`; per-define checks `0x141da5a5a..0x141da624d`, emission/jump sites `0x141da5b33..0x141da629e`, gate `0x141da5a17`, `0x141da5a4c/0x141da5a51 CALL [RAX+0x80]`; DAT_1462bc5e0 writers `FUN_141cd0ea0`) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:632-651,1136-1145
- Bake defines path: `0x141de895c/0x141de8965` empty vector, checks `0x141de8985 [+0x176]`, `0x141de898e [+0x177]`, `0x141de89b7 [+0x175]`, BAKE_HEIGHT_MAP push `0x141de89ab`, BAKE_NORMAL_MAP `0x141de89c8/0x141de89e8`, `0x141de8a28 CALL 0x141e9b9b0` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:663-668
- Global define list (manager +0x58) site `0x141e78f53`; define-list primitives `FUN_141db4800` search (`0x141db4819`, `0x141db4823 SAR RDI,6`), `FUN_141db46f0` insert (`0x141db470b..0x141db4712`, `0x141db47e5`) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1067,1079-1081
- `FUN_141e78ef0` instruction sites: settings read `0x141e78f15`; DISABLE_CLUSTERED_SHADING `0x141e78f2a/0x141e78f89/0x141e78fbe/0x141e79010`; HDR_ENABLED `0x141e790e2 JZ 0x141e791f0`, `0x141e79240/0x141e7924d`; USE_COMPLEX_LIGHTING `0x141e79296 JZ 0x141e793a0`, `0x141e793ec/0x141e793f9` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1086-1093
- Selector OPEN: probed bases `0x145207c98, 0x145207cb0, 0x145207cd8, 0x145207d00, 0x145207de8, 0x145207df0, 0x145207ef8` (none attributable) — OPEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1097-1099
- `CEngineSettings+0x50` state writer `FUN_14f8db900` sites `0x14f8db954`, `0x14f8db956 JZ 0x14f8dba1e`; config applier reads `EAX=[RDI+0x10]` at `0x141c35956` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1102,1112
- Global define list (manager+0x58, vector of 0x40-byte {name,value}) proof: 0x141e78f3a/0x141e78f41/0x141e78f53; effect +0x88 copy 0x141e9bc8b LEA [RBX+0x88], +0xa0 copy 0x141e9bcab, name +0x8 0x141e9bc83; second path 0x141e9bff3/0x141e9c00e/0x141e9c013; FUN_141db4800 stride SAR 6 at 0x141db4823; FUN_141db46f0 insert-if-absent 0x141db470b/0x141db4712 JNZ 0x141db47e5 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:31-63
- FUN_141e78ef0 global define toggles branch shape: 0xe8 JZ 0x141e78fbe, found->BL=0 0x141e791e2, missing->BL=1 0x141e79010, 0x141e7901d JZ 0x141e790c9; 0xe9 JZ 0x141e791f0, 0x141e79240/0x141e7924d JZ 0x141e7927d; 0xea JZ 0x141e793a0, 0x141e793ec/0x141e793f9 JZ 0x141e79429 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:83-100,229-241
- RD_FX_VERSION formatted via 0x141e98415 LEA "%d_%d" (0x145076d14), CALL 0x140050d00 at 0x141e98420 with (0,0x83); SHADER_QUALITY read 0x141e9871c; SHADER_AA_SAMPLES clamp 0x141e9877c CMP/0x141e9877e CMOVC; quality==0 test 0x14f8db954/0x14f8db956 JZ 0x14f8dba1e; 0x141c35956 EAX=[RDI+0x10] — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md:260-303
- Shader-version defines: RD_FX_VERSION `0x141e98412/0x141e98415/0x141e98420`, format string `0x145076d14`; SHADER_QUALITY `0x141e9871c`; SHADER_AA_SAMPLES `0x141e9877c/0x141e9877e` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1122-1124

## 5. Shader manager rd3d::CShaderManager12 (Registrar / Resource Manager)

### Shader manager rd3d::CShaderManager12 (from ANNO1800-SHADER-FXO-MAP.md)
- Manager id 4 in CreateManager factory 0x141d378e0 (cases 0,2,3,4,5,6,0x26; default 0x141c3dd70), slot 7 of 0x1451f3fb8; base ctor 0x141e97670; size 0x260; vtables 0x1451f2fa0 (28) and 0x1451f3088 (15, at +0x08); singletons DAT_1462d7880, DAT_1462bc728, device DAT_1462bc600 (+0x1f8 ID3D12Device*) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1162-1171
- Named GetD3DRootSignature 0x141d5a0d0, InitDirectories 0x141e9a040; TU literal pool 0x1451f8e78..0x1451f9030 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1173-1178
- Render-engine vtable 0x1451f3fb8 slots; manager table CRenderEngine+0x110 INFERRED (+0xf0..+0x230, renderer table +0x230..+0x300); fill loop NOT FOUND; contradicts archive CRENDERENGINE.md §3 — [INFERRED / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1180-1191
- Base layout (+0x048 CShaderIncludes 0x1451fa800, +0x050 CShaderFiles 0x1451faaf8, +0x058 CShaderDefines 0x1451fabf8, dir strings +0x60..+0x160, +0x180 dirty, +0x188 file map, +0x1f8 reload flags); 12 layer +0x200 CPSOCreator12 (0x90, 0x1451f34a0), +0x228 effect cache, +0x238 root-sig cache, +0x248 static samplers; CPSOCreator12 layout — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1193-1211
- Primary vtable slots (3 Create 0x141d57a40, 4 Release 0x141d57c60, 10 0x141e98090, 11 0x141e98230, 12 Update 0x141d57d80, 15 SetShaderModelDefines 0x141d581e0, 21 CEffectFile12 0x1b0 vtable 0x1451f38c0, 22 CEffectFilePass12 0x370 vtable 0x1451f3a68, 25 Invalidate, 26 CollectStaticSamplers 0x141d5a6b0 with sampler field offsets, 27 UnloadEffect 0x141d5a820); secondary slots — [PROVEN bodies; names INFERRED] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1213-1240
- SetShaderModelDefines: DIRECTX12 + feature level DAT_1462bc600+0x200 (0xb000/0xb100 -> 5_0, 0xc000/0xc100 -> 5_1; DX_VERSION from DAT_1451f6ecc/DAT_1451f6f8c/DAT_1451f8ef0/DAT_1451f8f74); SetDefine 0x141e99740 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1242-1250
- InitDirectories/PreCreate 0x141e97d00/Release 0x141e97e60/dtor 0x141e97b50; +0xe0 builds pso_cache.xml path — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1252-1260

### CShaderManager12 — factory, object, singletons (src T/RD3D-SHADERMANAGER.md) (from ANNO1800-SHADER-MAP.md)
- Shader manager is manager id 4 in CRenderEngine12::CreateManager(int id) = 0x141d378e0 (switch with cases 0,2,3,4,5,6,0x26; default forwards to base 0x141c3dd70(this,id)); CreateManager is vtable slot 7 of DX12 render-engine vtable 0x1451f3fb8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:35
- No separate CShaderManager12 ctor symbol; ctor is inline case 4 of 0x141d378e0; base ctor CShaderManager::CShaderManager = 0x141e97670 — [NOT FOUND (separate ctor)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:37,881
- Object size 0x260 (new(0x260)); primary vtable 0x1451f2fa0 (28 slots, COL ptr 0x1451f3080); secondary vtable 0x1451f3088 (15 slots, at object+0x08, COL 0x1451f3100) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:39-41,199,232
- Singleton DAT_1462d7880 (set by factory, cleared first in dtor); base-class singleton DAT_1462bc728 (set by 0x141e97670); device singleton DAT_1462bc600 -> CDevice3D12, +0x1f8 = ID3D12Device*; +0x200 = feature level int — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:42-44,275
- Only literal-backed names: rd3d::CShaderManager12::GetD3DRootSignature (0x141d5a0d0, ShaderManager12.cpp line 0x1cf/0x1d9), rd3d::CShaderManager::InitDirectories (0x141e9a040, ShaderManager.cpp line 0x38a/0x391/0x3a3), string "CShaderManager12" at 0x1451f8ef8 used as manager name — [LEAD (old doc, unconfirmed), named] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:46-51
- ShaderManager12.cpp literal pool 0x1451f8e78..0x1451f9030: 0x1451f8ef8 "CShaderManager12", 0x1451f8f10 "DIRECTX12", 0x1451f8f20 "Root signature creation failed!", 0x1451f8f48 "rd3d::CShaderManager12::GetD3DRootSignature", 0x1451f8f78 "Root signature serialization failed: {}", 0x1451f8fb0 source path "D:\Projects\Anno7\Source\Components\RenderEngine\DirectX12\Manager\ShaderManager12.cpp"; 0x1451f9008 "Failed to create the descriptor heap!" belongs to next TU; TU has four functions and logs once — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:53-66
- Factory case 4 init: vtables at +0/+8; +0x208 effect list (sentinel new(0x28)), +0x210 size; mutex new(0x30) via DAT_144ec95c0; name string new(0x11) "CShaderManager12" via FUN_1443f16a0; +0x220 mutex block; +0x228 effect map (sentinel 0x48); +0x238 root-sig map (sentinel 0x38); +0x248/50/58 sampler vector; +0x200 = 0 (CPSOCreator12 later); +0x218 bit0 cleared — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:89-110

### CShaderManager base layout 0x000-0x1ff (from 0x141e97670) (from ANNO1800-SHADER-MAP.md)
- +0x000 primary vtable (base 0x1452071f0); +0x008 secondary (base 0x1452072d8); +0x010 wstring name L"CShaderManager"; +0x30/38/40 u64 0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:131-137
- +0x048 CShaderIncludes* new(0x70) vtable 0x1451fa800; +0x050 CShaderFiles* new(0x50) vtable 0x1451faaf8; +0x058 CShaderDefines* new(0x20) vtable 0x1451fabf8, vector of 0x40-byte {wstring name; wstring value} — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:138-140
- +0x060..+0x160 nine wstrings (0x20 each) directory strings; +0x180 u8 defines-changed flag; +0x184 u32 async file-request id (FUN_1400c9920, -1 idle); +0x188 std::map shader-file map (node 0x48, key wstring node+0x20, value CShaderFile* node+0x40); +0x198 second file map (node 0x28, include/.fxh); +0x1a0 u32 counter; +0x1a8/b0/b8 vector loaded shader/effect objects; +0x1c0/c8/d0 second vector; +0x1d8, +0x1e8 maps (node 0x40); +0x1f8 u16 reload/pending flags (tested by 0x141e98090) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:141-155

### CShaderManager12 additions 0x200-0x25f (from ANNO1800-SHADER-MAP.md)
- +0x200 CPSOCreator12* (new(0x90), vtable 0x1451f34a0, created lazily by slot 3); +0x208 std::list effects awaiting finalisation; +0x210 size; +0x218 u8 dirty bit0 = rescan (set by slot 25); +0x220 std::mutex (0x28)+string* at +0x28, one mutex guards both maps; +0x228 std::map<wstring,CEffectFile*> compiled-effect cache (node 0x48); +0x238 std::map<u64,RootSigEntry> root-sig cache (node 0x38, key FNV-1a-32 of desc); +0x240 map size; +0x248 vector<D3D12_SAMPLER_DESC> stride 0x34 static-sampler table — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:159-172
- CPSOCreator12 (0x90): +0x00 vtable 0x1451f34a0; +0x08 map live PSOs (key PSO ptr, node 0x30); +0x18 map retired PSOs; +0x30 list sentinel; +0x50 disk-cache state object (+0x08 dirty byte, +0x10 file name; vtable 0x1451f4010 new(0x30)); +0x58 u64 last-save frame stamp (CRenderEngine+0x3d0 +10000); +0x60 u32 async request id; +0x64 u32 second async id; +0x68 name wrapper "CPSOCreator12"; +0x80 u32 entry count; +0x84 u8 cache valid — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:174-188

### Vtable 0x1451f2fa0 slots (from ANNO1800-SHADER-MAP.md)
- 0 0x141d57930 deleting dtor; 1,2,5 0x14006b010 stub; 3 0x141d57a40 Create/PreCreate (builds CPSOCreator12, calls FUN_141e97d00 base PreCreate, async reqs FUN_1400c9920(DAT_1462bc210,...), CPSOCreator12::Init FUN_141d51e90); 4 0x141d57c60 Release; 6-9,13,14 0x14004ee00 placeholders; 10 0x141e98090 per-frame update (base); 11 0x141e98230 GetResourceCount; 12 0x141d57d80 Update; 15 0x141d581e0 SetShaderModelDefines; 16,17 0x140068c00 return 0; 18 0x141d59b00 new(0x48) vt 0x1451f3930; 19 0x141d59b60 new(0x88) vt 0x1451f3970 (+0x40=-1); 20 0x141d59be0 new(0xa8) vt 0x1451f3878; 21 0x141d59c80 new(0x1b0) vt 0x1451f38c0 CEffectFile12 (base ctor FUN_141e306b0); 22 0x141d59cc0 new(0x370) vt 0x1451f3a68 CEffectFilePass12 (base ctor FUN_141e2ab30, arg->+0x10); 23 0x141d59d30 new(0x88) vt 0x1451f38f0 technique/state-block node (id -> +0x68 and +0x6c); 24 0x141d59dd0 new(0x1b0) vt 0x1451f36f8 second effect node type (base ctor FUN_141cdde10); 25 0x141d59e80 InvalidateShaderCache (+0x218|=1); 26 0x141d5a6b0 CollectStaticSamplers; 27 0x141d5a820 UnloadEffect — slot names other than the two named ones are INFERRED structurally — [LEAD (old doc, unconfirmed)/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:198-226,403-414,856-860
- Secondary vtable 0x1451f3088: 0 0x141d81454 dtor adjustor; 1 0x141fbef30 AddRef-style; 3 0x14006b010; 6 0x141e98e30 base init/attach; 10 0x141fbefc0 release; 11 0x141e98f90; 12,14 0x1400783c0; others 0x14004ee00; DX12 class overrides none; 0x1451f3108 begins next vtable (CShaderManager base, slot0 0x141d57680) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:229-249

### Methods (from ANNO1800-SHADER-MAP.md)
- Dtor 0x141d57930: clears singleton, FUN_140e64f70 sampler vector dtor, FUN_140091650 effect-map erase, mutex destroy, FUN_141e97b50 base dtor, free 0x260 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:253-270
- Release 0x141d57c60: FUN_141e97e60 base release; FUN_141d511d0 CPSOCreator12 teardown/flush; walk root-sig tree +0x238 releasing node+0x30 object via vtable+0x10 and freeing 0x38 nodes; root-sig cache destroyed only here (no cap/LRU/eviction) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:294-312,708-712
- Update 0x141d57d80 (slot 12): phase1 walk +0x208 list (effect at node[4]; +0x150 loaded, +0x151 erase flag; FUN_141cddc90 + thunk_FUN_14f922d00 release); phase2 if +0x218&1 walk file map +0x188 (file at node[8]); phase3 FUN_141d51410 CPSOCreator12::Tick then if fully idle and creator+0x58+10000 <= *(u32*)(DAT_1462d7748+0x3d0) write pso_cache.xml in dir string +0xe0 via FUN_1400ca070(DAT_1462bc210, creator[0x64], diskCache,0,0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:314-349
- PSO disk cache file pso_cache.xml in <shader root>data/shaders/, at most once per 10000 frames, only when idle; XML schema NOT FOUND (writer FUN_1400ca070 generic FileDB save) — [LEAD (old doc, unconfirmed) / NOT FOUND schema] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:351-353,902-906
- SetShaderModelDefines 0x141d581e0: returns if defines already contain "DIRECTX12" (first 9 chars); else adds DIRECTX12 and switches on feature level *(int*)(DAT_1462bc600+0x200): 0xb000 DX_VERSION DAT_1451f6ecc / stage version DAT_1450dfe28 / *_max vs_5_0..ps_5_0; 0xb100 DAT_1451f6f8c / DAT_1450dfe28 / 5_0; 0xc000 DAT_1451f8ef0 / DAT_1451f8ef4 / vs_5_1..ps_5_1; 0xc100 DAT_1451f8f74 / DAT_1451f8ef4 / 5_1; defines select the precompiled variant in the .fxo — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:355-382
- SetDefine 0x141e99740: FUN_141db4800 presence check; sets +0x180=1; FUN_141db46f0 insert; notify defines vtable+0x10 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:369-378
- CollectStaticSamplers 0x141d5a6b0: dst index = sampler byte s+0x41; Filter s+0x48, AddressU +0x4c, V +0x50, W +0x54, MipLODBias +0x58, MaxAnisotropy +0x5c, ComparisonFunc +0x60, BorderColor = (f32 s+0x64 == DAT_14550d868)?2:(f32 s+0x70 == DAT_14550d868)?1:0, MinLOD +0x74, MaxLOD +0x78, dst+0x28 = slot id, dst+0x2c = 0; descriptors supplied by caller — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:384-409
- UnloadEffect 0x141d5a820: erase from +0x1a8 vector, FUN_141d6e610 remove from +0x208, if creator+0x80 != 0 cancel async FUN_1400c9fe0(DAT_1462bc210, creator+0x60) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:411-419
- Base methods: 0x141e97670 ctor; 0x141e97b50 dtor; 0x141e97d00 PreCreate (async handle, InitDirectories, include dir data/shaders/include/ mask *.fxh); 0x141e97e60 Release; 0x141e98090 Update (slot 10); 0x141e98230 GetResourceCount = (1c8-1c0)/8+(1b0-1a8)/8+*(u32*)+0x1a0; 0x141e98260 InitQualityDefines (RD_FX_VERSION, SHADER_QUALITY, SHADER_AA_SAMPLES, MSAA_ENABLED, DISABLE_EYE_ADAPTATION, SHADER_LEAN, ENABLE_TOOL_DEBUG_SHADERS); 0x141e99740 SetDefine; 0x141e9a040 InitDirectories — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:436-447
- InitDirectories 0x141e9a040: base = application dir (FUN_14007b0c0/FUN_14004e610); if base+L"data/shaders/" exists (FUN_14007c610) +0x60=base; logs "Effect file root dir: '{}'" (line 0x38a), "Using precompiled shader path" (0x3a3); without override (+0x20==0) +0xc0,+0xe0,+0x100,+0x120,+0x140,+0x160 = +0x60 + L"data/shaders/"; with override uses engine path +0x10 normalised; six slots = search roots per stage/variant; +0xe0 used for pso_cache.xml — [LEAD (old doc, unconfirmed), named] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:449-467
- GetD3DRootSignature 0x141d5a0d0: ignores this, uses DAT_1462d7880; FNV-1a-32 (0x811c9dc5, prime 0x1000193) over desc->Flags (desc+0x20), static samplers (13 dwords each), params (descriptor table: ShaderVisibility p[6] + 5 dwords/range; else 8 dwords); lock +0x220; find in +0x238; miss -> FUN_141d6d0b0 insert {valid=0,sig=0} then D3D12SerializeRootSignature(VERSION_1) and device vtbl+0x80 CreateRootSignature(nodeMask 1, IID 0x1451f2e28 = {C54A6B66-72DF-4EE8-8BE5-A946A1429214}); failure logs line 0x1cf / 0x1d9 and returns 0 (leaves invalid node) — [LEAD (old doc, unconfirmed), named] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:469-523,714-731
- Root sig cache shared by descriptor not by effect (identical tables share one ID3D12RootSignature) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:725-727

### Recheck additions (batches 08/29/34/36)
- CShaderManager12 primary vtable 0x1451f2fa0 slot addresses (28 slots, COL 0x1451f3080): slot1 0x1451f2fa8/2 0x1451f2fb0 -> 0x14006b010 stub; 3 0x1451f2fb8 -> 0x141d57a40 Create; 4 0x1451f2fc0 -> 0x141d57c60 Release; 5 0x1451f2fc8 stub; 6-9 0x1451f2fd0..e8 -> 0x14004ee00; 10 0x1451f2ff0 -> 0x141e98090 per-frame update; 11 0x1451f2ff8 -> 0x141e98230 GetResourceCount; 12 0x1451f3000 -> 0x141d57d80 Update; 13-14 0x1451f3008..10 placeholders; 15 0x1451f3018 -> 0x141d581e0 SetShaderModelDefines; 16-17 0x1451f3020..28 -> 0x140068c00 return 0; 18-24 0x1451f3030..60 factories 0x141d59b00..0x141d59dd0; 25 0x1451f3068 -> 0x141d59e80 InvalidateShaderCache; 26 0x1451f3070 -> 0x141d5a6b0 CollectStaticSamplers; 27 0x1451f3078 -> 0x141d5a820 UnloadEffect — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:199-228
- CShaderManager12 secondary vtable 0x1451f3088 slot addresses (15 slots, COL 0x1451f3100): 1 0x1451f3090 -> 0x141fbef30 AddRef-style; 2 0x1451f3098 placeholder; 3 0x1451f30a0 stub; 4-5 0x1451f30a8..b0 placeholders; 6 0x1451f30b8 -> 0x141e98e30 base init/attach; 7-9 0x1451f30c0..d0 placeholders; 10 0x1451f30d8 -> 0x141fbefc0 release; 11 0x1451f30e0 -> 0x141e98f90; 12 0x1451f30e8 -> 0x1400783c0; 13 0x1451f30f0 placeholder; 14 0x1451f30f8 -> 0x1400783c0; DX12 class overrides none — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:230-250
- CShaderManager12 deleting dtor helpers `FUN_1408fb9b0`, `FUN_140078790`; CollectStaticSamplers resize `FUN_141d7aaa0` — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1217,1235
- CShaderManager12 vtable slot addresses: primary slot n at `0x1451f2fa0 + n*8` (slots 0-27, `0x1451f2fa0..0x1451f3078`); secondary from `0x1451f3088` (`0x1451f3090` slot 1 .. `0x1451f30f0` slot 13) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2117-2123

## 6. Load path .fxo -> effect -> root signature -> PSO (Loader / Allocator)

### Load path .fxo -> PSO (from ANNO1800-SHADER-FXO-MAP.md)
- Node visitor vtable 0x1451f3780 ([4] 0x141d4a4c0, [5] LoadEffect 0x141d4a660); GetEffect 0x141d59e90; Finalize 0x141d4ef90; BuildRootSignature 0x141d63cc0; GetD3DRootSignature FNV-1a-32 cache, IID 0x1451f2e28, no eviction — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1262-1288
- CShaderFiles slot 6 0x141db5570 -> FUN_141e15820 DXBC reader; stream vtable 0x145050ad8/FUN_144416a90 equal MD5 vtable/MD5_Update — conflict, OPEN — [INFERRED / contradiction] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1290-1295,2171
- No Create*Shader; D3DCompile/D3DCreateBlob dead imports; pass blobs +0x2f8 VS, +0x300 HS, +0x308 DS, +0x310 GS, +0x318 PS, +0x320 extra — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1297-1309
- BuildInputLayout 0x141d4d050: semantic table 0x1451fd4a0, format table 0x1451f4f30, class 0x1451f4038 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1311-1316,1382-1386
- Singleton sites; ReleasePSOs 0x141d4b880 / CreatePSOs 0x141d4b620 (8 PSOs +0x330..+0x368); hot reload skips L"gui" — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1318-1329

### Effect pass, render state, binding model, post DSL (from ANNO1800-SHADER-FXO-MAP.md)
- Named RD3D methods list (DefineRenderPassIO 0x141c3db80, Create 0x141c3f7b0, TestDevice 0x141c40930, BeginFrame 0x141c40ce0, CreateGraphicsPipelineStateObject 0x141d4ba70, DebugCheckRenderTargetFormat 0x141d4d2a0, GetGlobalTexture 0x141eeafe0, ParseDefinesString 0x141eecb50, MarkError sites); exe MD5 0b7edc7a7b1e1ce32ead3745c2cac177 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1331-1349
- CEffectFilePass12 vtable slots and layout — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1351-1359
- CreateGraphicsPipelineStateObject internals (topology table DAT_1451f4060, FUN_141d4c010/FUN_141d4c330/FUN_141d4d050/FUN_141d51900; SetupRenderTargetFormats sources DAT_1462bc5e0+0x10/+0x14, DAT_1462bc750+0x2a0+i*8, MSAA DAT_1462bc600+0x318/+0x31c) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1361-1369
- SetupRenderState 0x141d4c330 stateId->offset map, remapper DAT_1451f39a0 (names NOT FOUND); label mismatch with §9.5 — [PROVEN / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1371-1380
- DebugCheckRenderTargetFormat message lines 0x52/0x57 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1388-1390
- Contradiction: DAT_1451f5920 read as u32[48] (45 NULL, 46/47 RTT 0) here vs u32[45] in texture doc; EFormat names 35-38 order disputed (RD3D-SHADERS 36 BC3 vs schema 36 BC2_SRGB; correction row 18 favours 35 BC2, 36 BC2_SRGB, 37 BC3, 38 BC3_SRGB) — [contradiction recorded] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1392-1406,2172; Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:337
- Effect-language token string 0x145210570; no hardcoded register map; root-sig decl vector layout; CBs resolved by name (0x141e68960, 0x141d1d620, 0x141e7bdb0/0x141e7c1a0 cbMaterial<X>, 0x141de41e0 terrain); post cTexture%i (0x141eea1e0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1408-1429
- Post-sequence DSL (new 0x141eea7c0, shade 0x141eebef0, execute 0x141eec500, setTexture, timeQuery, if, blocks, g_Input/g_Result, compiler 0x141ee93f0 inferred); settings keys table 0x1451e8f08..0x1451e9118 — [PROVEN / partly INFERRED] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1431-1444

### PSO construction (CEffectFilePass12) (from ANNO1800-SHADER-EFFECT-MAP.md)
- `CEffectFilePass12::CreateGraphicsPipelineStateObject` `0x141d4ba70` (EffectFilePass12.cpp line 0x180): if any shader, memset desc 0x1e4, FNV-1a-32 over shader bytecodes (0x811c9dc5 / 0x1000193), DSV fallback `(&DAT_1451f4060)[*(int*)(subObj+0x48)]`, SetupRenderTargetFormats, SetupRenderState, BuildInputLayout, PSO cache GetOrCreate `0x141d51900` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:554-573
- Desc is literal `D3D12_GRAPHICS_PIPELINE_STATE_DESC` 0x290 B (stack); RTV fields +0x240 NumRT, +0x244 RTVFormats[8], +0x264 DSV, +0x268/+0x26c SampleDesc, +0x278/+0x280 CachedPSO, +0x288 Flags; BlendState +0x78, SampleMask +0x1c0 = 0xffffffff, Rasterizer +0x1c4 (FrontCCW 0, DepthClipEnable 1, AALine 0), DepthStencil +0x1f0, InputLayout +0x228 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:511-552; Old docs/T/RD3D-PSO-CACHE.md:396-446
- CONTRADICTION on shader slot → desc field: PASSBIND says VS←pass+0x2f8, PS←+0x300, DS←+0x308, HS←+0x310, GS←+0x318; PSO-CACHE says VS←+0x2f8, PS←+0x318, DS←+0x308, HS←+0x300, GS←+0x310 (FXO-SCHEMA stage order at pass+0x2f8+i*8 is VS,HS,DS,GS,PS,CS) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:519-524; Old docs/T/RD3D-PSO-CACHE.md:407-412; Old docs/T/RD3D-FXO-SCHEMA.md:288-298
- `SetupRenderTargetFormats` `0x141d4c010`: SampleDesc {1,0}; targetSpec[0]==2 explicit EFormat list [1..8] packed left, DSV [9]; ==1 named RT object `DAT_1462bc750+0x2a0`[spec1], sub-target +0x38 format, DSV +0x3c; ==0 currently bound `DAT_1462bc5e0+0x10`/`+0x14`; else false; MSAA only if sub-target `+0x34 == 6` → `DAT_1462bc600+0x318/+0x31c` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:591-607; Old docs/T/RD3D-PSO-CACHE.md:448-465
- `DebugCheckRenderTargetFormat` `0x141d4d2a0` reruns format setup and compares to bound formats — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:609-612
- `BuildInputLayout` `0x141d4d050` from `0x141db6a70` 0x24-byte attribute records: semantic names `0x1451fd4a0` (SV_POSITION…), format table `0x1451f4f30` (19 entries), slot class table `0x1451f4038`, InstanceDataStepRate = (attr[-3]!=0) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:614-627
- `SetupRenderState` `0x141d4c330` walks 12-byte `{key,value,rtIndex}` records (param_3+0x28..+0x30); name builder `0x141ce2c30` builds key map (+0xa0, 1..0x2c), value map (+0xb0, 0..46 = index into remap `DAT_1451f39a0`), border colour map (+0xc0) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:307-320,701-704
- State keys: 1 ZEnable→+0x1f0; 2 ZFunc→+0x1f8; 3 ZWriteEnable→+0x1f4 (==1→ALL); 4 FillMode→+0x1c4; 5 CullMode→+0x1c8; 6 AlphaBlendEnable→+0x80+i*0x28; 7 IndependentBlendEnable→+0x7c; 8 AlphaToCoverage→+0x78; 9 SrcBlend +0x88; 0xa DstBlend +0x8c; 0xb BlendOp +0x90; 0xc SrcBlendAlpha +0x94; 0xd DstBlendAlpha +0x98; 0xe BlendOpAlpha +0x9c; 0xf StencilEnable +0x1fc; 0x10 TwoSidedStencilMode not consumed; 0x11-0x14 front stencil fail/zfail/pass/func +0x204..+0x210; 0x15 StencilRef not consumed; 0x16 StencilMask +0x200 raw; 0x17 StencilWriteMask +0x201 raw; 0x18-0x1b CCW stencil +0x214..+0x220; 0x1c MultiSampleAntiAlias→MultisampleEnable +0x1e0; 0x1d MultiSampleMask, 0x1e ScissorTestEnable not consumed; 0x1f SlopeScaledDepthBias +0x1d8 raw float; 0x20 DepthBias +0x1d0 raw; 0x21 ColorWriteEnable +0xa4+i*0x28 raw; 0x22-0x2c sampler keys Filter, Address, AddressU/V/W, MaxAnisotropy, ComparisonFunc, MipLODBias, MinLOD, MaxLOD, BorderColor — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:322-374
- Value remap `DAT_1451f39a0` (47 entries): 0-1 FALSE/TRUE→0/1; 2-9 NEVER..ALWAYS→1..8; 10-14 ADD,SUBTRACT,REV_SUBTRACT,MIN,MAX→1..5; 15-29 ZERO,ONE,SRC_COLOR,INV_SRC_COLOR,SRC_ALPHA,INV_SRC_ALPHA,DST_ALPHA,INV_DST_ALPHA,DST_COLOR,INV_DST_COLOR,SRC_ALPHA_SATURATE→1..11, SRC1_COLOR,INV_SRC1_COLOR,SRC1_ALPHA,INV_SRC1_ALPHA→16..19; 30-32 CW→2(FRONT), CCW→3(BACK), NONE→1; 33-37 KEEP→1, REPLACE→3, INCR→7, DECR→8, INVERT→6; 38-39 SOLID→3, WIREFRAME→2; 40-43 WRAP→1, CLAMP→3, MIRROR→2, BORDER→4; 44-46 POINT→0, LINEAR→0x15, ANISOTROPIC→0x55; border colours TRANSPARENT_BLACK/OPAQUE_BLACK/OPAQUE_WHITE; BLEND_FACTOR, INCR_SAT/DECR_SAT absent — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:375-479
- Defaults table `DAT_145f248a0..0x145f24924`: ZEnable TRUE, ZFunc LESS, ZWrite TRUE, SOLID, CullMode CCW(BACK; this one PROVEN, see the last section), blend off ONE/ZERO/ADD both, stencil off KEEP/ALWAYS, masks 0xff, MultiSampleAntiAlias TRUE, biases 0, ColorWriteEnable 0x0f — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PASSBIND.md:481-507

### Load path .fxo -> effect -> root sig -> PSO (from ANNO1800-SHADER-MAP.md)
- Cache table: compiled effects +0x228 (key name, value 0xa0 CEffectFile*); root sigs +0x238; PSOs in memory CPSOCreator12+0x08/+0x18 keyed FNV-1a-32 over 5 shader blobs (+6th when present); PSOs on disk pso_cache.xml passed as D3D12_CACHED_PIPELINE_STATE — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:529-536
- .fxo is a FileDB v3 record (EffectFile/Shaders/<none>/ByteCode = DXBC); CEffectFile12 node visitor vtable 0x1451f3780: [4] 0x141d4a4c0 RootSignature assignment (log "RootSignature assignment must have exactly one assignment value!"), [5] 0x141d4a660 LoadEffect, [6] 0x141d24e90, [7] 0x141d48f10 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:540-550
- LoadEffect 0x141d4a660: name = child(0) (vtbl+0x70/+0xb8); GetEffect; flags |= lookup(effect+0x190, child name)->u16 (0xffff = all; miss logs "Invalid root-signature flag: %s"); stageMask +0x58; record->child(2) root decl list -> +0x60 elements, handlers FUN_141d4adc0/FUN_141d4abc0/FUN_141d4afc0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:552-567
- GetEffect 0x141d59e90: effect map lookup; miss new(0xa0), FUN_141d63bc0(e,name,hasOwnRootSig,0), reserve 6 root elements — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:569-580
- CEffectFilePass12 (0x370, vt 0x1451f3a68) deserializer vtable[10]=0x141e2b030 fills stage blobs +0x2f8 VS, +0x300 HS, +0x308 DS, +0x310 GS, +0x318 PS, +0x320 extra (compute/custom PSO, hashed only on custom path); blob vtbl+0x18 GetBufferPointer, +0x20 GetBufferSize — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:582-588,665-675
- CEffectFile12::Finalize 0x141d4ef90 (vtable[2] of 0x1451f38c0): if compiled +0x1a8 null or shared(+0x5d): name "%ls | %s[ | %u passes]", new 0xa0, FUN_141d652e0 copy root-sig decl; if stageMask 0xffff compute mask from 0x3f clearing bit i+1 for absent blob i (bit0 kept); FUN_141d475d0 AddPass merges pass bindings +0x328; FUN_141d63cc0 builds root sig; then per pass vtbl+0x18 init — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:590-609,677-679
- BuildRootSignature 0x141d63cc0: skip if stageMask 0xffff, shared +0x5d or own +0x40; NumParameters desc+0x70; elements stride 0x28 (4 dwords at el+0x08, 2 qwords el+0x18); root cost at +0x5a (table +1, 32-bit consts +N, CBV/SRV/UAV +2); dedupe ranges by (type,num,base,space); rootSig -> +0x48, hash -> +0x50; clears 0x30-stride table +0x78 and list +0x90; FUN_141d654d0 kinds 1/2/3 CB/SRV/sampler — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:611-627
- CShaderFiles (vt 0x1451faaf8): slot0 0x141db5020 dtor, 6 0x141db5570 compile/parse file (file+0x41 valid, +0x38 blob; mem stream new(0x70) vt 0x145050ad8 FUN_144416a90; FUN_141e15820(this+0x40,...,file+0x58,name,4,stream) = DXBC parser RDEF/ISGN/OSGN/STAT/SHDR -> reflection, input layout, cbuffer name map), 10 0x141fbefc0 release, 11 0x141db5860 path split — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:629-656
- No ID3D12Device::Create*Shader; DXBC blobs go straight into D3D12_GRAPHICS_PIPELINE_STATE_DESC in CreateGraphicsPipelineStateObject 0x141d4ba70; device COM calls only vtbl+0x80 CreateRootSignature and vtbl+0x58 CreateGraphicsPipelineState; D3DCompile (IAT 0x159a44190, thunk 0x159a3b146) and D3DCreateBlob (IAT 0x159a44180, thunk 0x159a3b154) imported but unreferenced (dead) — [NOT PRESENT per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:647-663,884-889
- Compute: post-sequence `execute` statements create compute passes using CPSOCreator12 with CreateComputePipelineState — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:681-683
- BuildInputLayout 0x141d4d050 (586 bytes, EffectFilePass12.cpp): FUN_141d4cdc0 decl, FUN_141db6a70 expands to 0x24-byte records; SemanticName table 0x1451fd4a0 (8: SV_POSITION 0x1451ec520, NORMAL 0x1451ec570, TANGENT 0x1451ec568, BINORMAL 0x1451ec5c0, TEXCOORD 0x1451ec5b0, COLOR-class 0x1451ec644, BLENDWEIGHT 0x1451ec638, BLENDINDICES 0x1451ec658); EFormat->DXGI table 0x1451f4f30; slot-class/step-rate table 0x1451f4038; D3D12_INPUT_ELEMENT_DESC 0x20; tables are .rdata of effect-pass TU, not manager-owned — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:688-736
- RipScan of DAT_1462d7880: 12 sites (0x141d37c4b factory; 0x141d4a54d; 0x141d4a6d2; 0x141d4b73c CreatePSOs; 0x141d4b8bc ReleasePSOs; 0x141d4bf52 CreateGraphicsPSO; 0x141d59ebd GetEffect; 0x141d5a101 GetD3DRootSignature; 0x141d63e11/0x141d63ec8 BuildRootSignature; 0x141d660d9/0x141d6611a in 0x141d65f60 effect/technique binding helper) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:742-760
- PSO lifetime: ReleasePSOs 0x141d4b880 decrements PSO+0x50 refcount, at zero moves to retired map with frame stamp DAT_1462bc608+0x5b0; CreatePSOs 0x141d4b620 builds 8 PSOs at pass +0x330..+0x368 one per state block via 0x141d4ba70 or FUN_141d51bc0 custom path — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:735-750
- Hot reload: CShaderManager::Update 0x141e98090 each frame; if +0x1f8 != 0 walk +0x188, FUN_140051850(&tok,L"gui") vs FUN_140051a30 name; files without "gui" get +0x150 cleared (reload); L"gui" at 0x14520be78; compile pump FUN_141e9c9d0(this, *(u32*)(DAT_1462d7748+0xdc)); "// Referencing precompiled binary file \"" literal 0x1451ec538 = stub source referencing precompiled blob — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:752-776
- CShaderDefines internals NOT FOUND (only usage); .fxo deserializer 0x141e2b030 not re-derived here; per-method names of other 27 slots NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:890-902
- Xref: 0x141d4d2a0 CEffectFilePass12::DebugCheckRenderTargetFormat (file-attributed); 0x141d4f340 CEffectFile12::Deserialize (RootSignatureName lookup); 0x141d652e0 CopyRootSignatureDecl — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:895-913

### Effect pass / PSO / binding model (src T/RD3D-SHADERS.md) (from ANNO1800-SHADER-MAP.md)
- Binary MD5 0b7edc7a7b1e1ce32ead3745c2cac177 (Steam Bin/Win64/Anno1800.exe) used for this dossier; no usable MSVC RTTI (28,122 .?AV strings are short IDs like .?AVBAB); one logging site per TU so only 14 named methods — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:10,22-41
- Named methods: 0x141d4ba70 rd3d::CEffectFilePass12::CreateGraphicsPipelineStateObject (caller 0x141d4b620); 0x141d4d2a0 rd3d::CEffectFilePass12::DebugCheckRenderTargetFormat (caller 0x141d4b4b0); 0x141d5a0d0 GetD3DRootSignature (caller 0x141d63cc0); 0x141e9a040 InitDirectories (caller 0x141e97d00) — [LEAD (old doc, unconfirmed), named] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:54-58
- CEffectFilePass12 vtable 0x1451f3a68 (class descriptor 0x1451f3a60), size 0x370 (deleting dtor thunk_FUN_1443e9800(p,0x370)): 0 0x141d4b370 deleting dtor; 1 0x141d4b3d0 dtor; 2 0x141d4b3f0 thunk->0x141e2ad90; 3 0x141d4b400 Initialize (owner at +8, releases 6 blobs, CreatePSOs); 4 0x141d4b480 IsReady (PROVEN 2026-12-27: no if one of the 8 slots has a PSO whose byte +0x54 is still 0; an empty slot is no hindrance); 5 0x141d4b4b0 SetStateBlock; 6 0x141d4b5f0 release; 7 0x141d291b0 notify (jump via +0x328); 8,9 0x14006b010 stub; 10 0x141e2b030 deserializer; 11 0x141d4b610 thunk->0x141d4b620 — [LEAD (old doc, unconfirmed)/INFERRED names] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:71-82,509-526
- Non-virtual (inferred): 0x141d4b620 CreatePSOs; 0x141d4b880 ReleasePSOs; 0x141d4c010 SetupRenderTargetFormats; 0x141d4c330 SetupRenderState; 0x141d4cdc0 GetVertexSemantics; 0x141d4d050 BuildInputLayout; 0x141d51bc0 PSO cache get-or-create; 0x141d53710 PSO create; 0x141d53950 PSO cache invalidate; 0x141d53aa0 cached-PSO blob loader; 0x141e2aed0 effect-pass base helper ("shader-program usable") — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:83-96
- Pass layout: +0x08 owner; +0x10 technique/pass def (FileDB record; +0x48 format-ish enum, +0x152 bool); +0x18 second half of PSO cache key; +0x1c8+i*0x20 8 state-block descriptors; +0x2f8..+0x320 six blobs; +0x328 aux object (vtbl+0x18/+0x20); +0x330..+0x368 8 PSO ptrs; +0x54 PSO pending flag — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:528-546
- CreateGraphicsPipelineStateObject 0x141d4ba70 (1427 bytes): return 0 unless +0x2f8/+0x300/+0x310 set; zero 0x1e4 desc (FUN_1443d8b60); FNV-1a over bytes of the 5 blobs; topology-ish value (&DAT_1451f4060)[passdef+0x48 *4] one of {1,3,4,4,4} for 0..4; FUN_141d4c010 RT formats; FUN_141d4c330 state; FUN_141d4d050 input layout ((end-begin)>>5); FUN_141d51900(shaderManager+0x200, key, blob, hash, passdef+0x10, pass+0x18, flag); failure logs EffectFilePass12.cpp line 0x180 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:548-572
- PSO creation FUN_141d53710: FUN_141d53aa0(0,&blob) loads cached PSO blob -> desc+0x20/+0x28 D3D12_CACHED_PIPELINE_STATE; device vtbl+0x58 CreateGraphicsPipelineState IID 0x1451f35d0; on failure retry without cache, second failure FUN_141d53950 invalidates — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:574-578
- SetupRenderTargetFormats 0x141d4c010: mode *param_3==2 explicit list: DSVFormat desc+0x264 = DAT_1451f5920[param_3[9]], RTVFormats desc+0x244.. from param_3[1..8]; mode 1 = currently bound framebuffer: param_3[1]==0 default framebuffer DAT_1462bc5e0+0x10 count/+0x14 dsv; else global RT #param_3[1] at DAT_1462bc750+0x2a0+i*8, RTV fmt view+0x38, DSV +0x3c, MSAA from DAT_1462bc600+0x318/+0x31c when view +0x34==6; desc+0x240 NumRenderTargets, +0x268/+0x26c SampleDesc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:580-600
- SetupRenderState 0x141d4c330: defaults from globals DAT_145f248a4..DAT_145f24924 through translation table DAT_1451f39a0; override list param_3+0x28..+0x30 of 0xC entries {stateId,value,index}; stateId map: 1 +0x1f0, 2 +0x1f8, 3 +0x1f4 bool, 4 +0x1c4, 5 +0x1c8, 6 +0x80+i*0x28 blend enable, 7 +0x7c, 8 +0x78, 9 +0x88+i*0x28 src blend, 0xa +0x8c dest, 0xb +0x90 op, 0xc +0x94 src alpha, 0xd +0x98 dest alpha, 0xe +0x9c op alpha, 0xf +0x1fc, 0x11 +0x204 stencil read mask, 0x12 +0x208 write mask, 0x13 +0x20c front stencil op, 0x14 +0x210 back, 0x16 +0x200 byte, 0x17 +0x201 byte, 0x18 +0x214, 0x19 +0x218, 0x1a +0x21c, 0x1b +0x220, 0x1c +0x1e0, 0x1f +0x1d8 raw, 0x20 +0x1d0 raw, 0x21 +0xa4+i*0x28 write-mask byte (i<8); 0x28 per-RT blend stride = engine aggregate not D3D12_BLEND_DESC; stateIds from EF_RENDER_STATE_BLOCK/EF_SETSTATEBLOCK — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:602-647
- State block: +0x78 independent blend, +0x7c alpha-to-coverage; depth/stencil +0x1c4..+0x220 (+0x1fc depth enable, +0x200 depth write, +0x201 stencil enable, +0x20c/+0x210 front/back compare, +0x214..+0x220 fail/depth-fail/pass ops); raster +0x1f0,+0x1f4,+0x1f8,+0x1e0; +0x1d0/+0x1d8 depth bias / slope-scaled (raw); +0x1c0 = 0xffffffff sentinel (field roles INFERRED) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:983-996
- DAT_1451f39a0 u32[192] multi-table enum remapper, first 48: 0,1,1,2,3,4,5,6,7,8,1,2,3,4,5,1,2,3,4,5,6,7,8,9,10,11,16,17,18,19,2,3,1,1,3,7,8,6,3,2,1,3,2,4,0,21,85,0; per-value names NOT FOUND — [LEAD (old doc, unconfirmed) / NOT FOUND names] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:966-981,1033-1036
- BuildInputLayout: format table DAT_1451f4f30 = DXGI 41,16,6,2,34,10,28,38,14,36,12,43,18,8,4,42,17,7,3,0 (R32_FLOAT..R32G32B32A32_UINT); classification table DAT_1451f4038 9 entries 0,1,2,2,3,3,4,3,3; InputSlotClass = classId!=0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:649-679
- CONTRADICTION semantic table 0x1451fd4a0: RD3D-SHADERS lists 7 names (SV_POSITION, NORMAL, TANGENT, BINORMAL, TEXCOORD, BLENDWEIGHT, BLENDINDICES, one slot unused/duplicate); RD3D-SHADERMANAGER puts a COLOR-class semantic at index 5 (0x1451ec644) — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:666-668
- DebugCheckRenderTargetFormat 0x141d4d2a0: compares DAT_1451f5920[view+0x38 / +0x3c depth] with expected DXGI from PSO desc; log "Color render target {} not set in technique '{}' for state block {}. Expected {}!" (EffectFilePass12.cpp lines 0x52/0x57), name via PTR_s_UNKNOWN_145f04a70[fmt] — [LEAD (old doc, unconfirmed), named] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:681-694
- .fxo pass deserializer 0x141e2b030 FileDB tags: Name, PrecompiledShaderFileName, SourceHash, NextType, UniformParameterValues, StateBlocks, StateBlockName0; corpus 56,832 .fxo, 520,608 shader nodes — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:696-708
- Effect-file token list single string at 0x145210570 (EF_TECHNIQUE, EF_PASS, EF_RENDER_STATE_BLOCK, EF_SETSTATEBLOCK, EF_SET{VERTEX,HULL,DOMAIN,GEOMETRY,PIXEL,COMPUTE}SHADER, EF_CBUFFER, EF_CONSTANT_BUFFER, buffer/texture/RW types, EF_SAMPLER_STATE_BLOCK, EF_DESCRIPTOR_TABLE, EF_ROOT_CONSTANT, EF_ROOT_DESCRIPTOR, EF_ROOTSIG*, EF_REGISTER, EF_SHARED_CONTEXT, EF_SHARED_GLOBAL, EF_GLOBAL_TABLE, EF_MATERIAL, EF_UNIFORM ... EF_RAYTRACE_ACCEL_STRUCTURE, EF_GROUP_SHARED, lexer tokens); ".fxo" extension not a literal — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:722-753
- No hard-coded b/t/s/u register map in exe; register slots come from .fxo (EF_REGISTER, EF_ROOTSIG_REGISTER_SPACE) — [NOT PRESENT per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:755-758,1021-1027
- Root-sig decl entries stride 0x28: +0x08 param type 0..4 (DESCRIPTOR_TABLE,32BIT_CONSTANTS,CBV,SRV,UAV), +0x10 NumDescriptorRanges, +0x18 ranges ptr stride 0x14, +0x20 space/visibility; built flag +0x40, sig +0x48; static samplers desc+0x10 count, +0x18 ptr, stride 0x34 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:760-782
- CONTRADICTION root-sig cache container: RD3D-SHADERS says unordered_map<hash,entry> (entry[0] valid, entry[8] sig) and hashes params at desc+0x00/+0x08, NumDescriptorRanges param+0x18 ranges param+0x10; RD3D-SHADERMANAGER says std::map (red-black tree, node 0x38) and hashes ShaderVisibility p[6] — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:784-810
- CONTRADICTION: RD3D-SHADERS §9.1 says no CShaderManager12 vtable located (PtrTo4 on 0x141d5a0d0 no slot) and ShaderManager12.cpp has one logging function; RD3D-SHADERMANAGER gives vtable 0x1451f2fa0 (GetD3DRootSignature is not a vtable slot there) — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:1001-1014
- Cbuffers resolved by name: 0x141e68960 cbPerFrame/cbCamera over effect vectors +0xd8/+0xe0, +0xf0/+0xf8, +0x108/+0x110; 0x141d1d620 cbPerContext via FUN_141e67170(manager,name,0,0,out,0) cached at +0x148 valid +0x140; 0x141e7bdb0/0x141e7c1a0 cbMaterial, 0x38-stride table, cbMaterial<X> matched against bMaterial<X>; name compare FUN_14004e920(entry+8,name) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:812-829,98-101
- Hash FNV-1a-32 used by both root-sig and PSO caches; InitDirectories logs "Effect file root dir: '{}'" and "Using precompiled shader path: '"; literal L"data/shaders/" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:836-848

### Recheck additions (batches 08/29/34/36)
- String "clothSimVertexSB" loaded at 0x141c3a251 (LEA R14,[0x1451e3db0]) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERS.md:207
- PSO cache node copy `FUN_14009e7d0`, map insert `FUN_141d6cb70`; InputLayout deep copy `FUN_141d65d70` (0x20-byte elements) — PROVEN — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1606,1662

## 7. PSO cache and runtime shader cache (user state)

### Runtime shader cache (from ANNO1800-SHADER-FXO-MAP.md)
- Documents\Anno 1800\shaders\precompiled: 81 .fxo (2026-11-08), 1 hash1, 5 hash2 all shipped .fx MD5s, 0/81 empty-local matches; families phoenix_gui 55, street 18, model_pbr 4, local_update_mask_blur 2, debug 2; later 182 files 74.7 MB + 58 MB pso_cache.xml; user state, not shipped data — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:869-890
- Public crash log path with phoenix_gui hash2 e1c0cff2... — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:892-895
- RDEF parse (24-B cbuffer / 40-B variable entries): cbPerFrame 752 B / 91 vars, cGlowBrightness +0x12C, cTerrainSize +0x1B0 (primary in catalog §2c) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:897-899

### PSO cache pso_cache.xml (from ANNO1800-SHADER-FXO-MAP.md)
- Verbatim GetCachedBlob output (no desc); 69,475,307 B, 1,588 records (user state) — [PROVEN code + data] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1571-1580
- XML framing FUN_14008dfe0/FUN_14008e0c0, rdsdk::CInOut — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1582-1591
- Flush >=10000 frames in Update 0x141d57d80; CPSOCreator12::Init 0x141d51e90 reader/writer ("CachedPSOs"); cap 1600 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1593-1607
- GetOrCreatePSO FUN_141d51900 / FUN_141d51bc0; graphics vtbl+0x50, compute +0x58; prune 1500; key FUN_141d53ea0 64-bit FNV over zeroed 0x290 desc — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1609-1621,2164-2165
- Payload layout and DXIL SM6.x stats — [PROVEN data; kinds INFERRED] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1623-1649
- In-memory 0x290 desc field offsets (+0x240 NumRT, +0x244 RTV[8], +0x264 DSV, +0x268 SampleDesc ...); explicit formats via 0x1451f5920 — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1651-1667
- OPEN: state section, header field meanings, offset table, PSV0, <Hash> — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1669-1673

### Runtime shader cache (user state) (from ANNO1800-SHADER-CACHE-MAP.md)
- Game compiles missing variants into `Documents\Anno 1800\shaders\precompiled` (user state, same format); local sample 81 files, 1 hash1, 5 hash2 all = shipped .fx MD5; stems phoenix_gui 55, street 18, model_pbr 4, local_update_mask_blur 2, debug 2; empty-LocalDefines hash3 matches 0/81 — [PROVEN (local data)] — src: Old docs/E/ENGINE-SHADER-RUNTIME-CACHE.md:8-33,43-46
- phoenix_gui.fx MD5 e1c0cff2adaf8a9c7b202f290dab22c0 matches path in a public crash log — [LEAD (public log)] — src: Old docs/E/ENGINE-SHADER-RUNTIME-CACHE.md:50-59
- phoenix_gui (55 variants) has no shipped .fxo yet its runtime hash2 = MD5(phoenix_gui.fx), so hash2 = MD5(.fx bytes) holds for runtime-compiled files; of the nine sources with no shipped .fxo, phoenix_gui and local_update_mask_blur are compiled on demand, the other seven are simply absent from this user's cache (absence in the cache, not a missing source) — [PROVEN (local data)] — src: Old docs/E/ENGINE-SHADER-RUNTIME-CACHE.md:37-41
- Runtime files carry a non-empty LocalDefines vector (compiled for the user's material/renderer state), consistent with the 52,128 shipped containers that also need one — not a counterexample to the hash3 rule — [INFERRED] — src: Old docs/E/ENGINE-SHADER-RUNTIME-CACHE.md:42-46
- Runtime-compiled .fxo is user state: may be read as a cache but never presented as shipped data; shipped .fx and shipped cache stay authoritative — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-SHADER-RUNTIME-CACHE.md:61-66
- Evidence file engine-shader-runtime-cache.tsv (81 rows) — [LEAD] — src: Old docs/E/ENGINE-SHADER-RUNTIME-CACHE.md:68-69

### PSO cache (`pso_cache.xml`) (from ANNO1800-SHADER-EFFECT-MAP.md)
- File in user Documents `Anno 1800\shaders\precompiled\pso_cache.xml` (sampled: 69,475,307 B, 1,588 `<PSO>` records) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:9-10
- Writer trigger `CShaderManager::Update` `0x141d57d80` (vtable `0x1451f2fa0` slot 12): frame counter `DAT_1462d7748+0x3d0`, flush when ≥ 10000 frames since `+0x58`; path = `DAT_1462bc728+0xe0` + `L"pso_cache.xml"`; submits task `0x1400ca070` (`DAT_1462bc210`) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:78-97
- `CPSOCreator12::Init` `0x141d51e90` (from manager create slot `0x141d57a40`; new(0x90), vtable `0x1451f34a0`, at manager+0x200) reads/writes via `rdsdk::CInOut` (InOut.cpp): root `CachedPSOs` `0x1451f8db0`, children Hash `0x1451f8dbc`, LastUsage `0x1451f8da0`, Size `0x145050510`, Data `0x145050db4`; map at +0x70, max-frame +0x88; read cap 0x640 = 1600 entries — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:99-130
- Binary framing `0x14008dfe0` / `0x14008e0c0`: `"CDATA["` + u32 len + bytes + 1 byte `0x5D`; tags `0x14008b120`/`0x14008b280` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:39-72
- `<Data>` = verbatim `ID3D12PipelineState::GetCachedBlob()` (`FUN_141d534c0`: PSO vtable +0x40, blob +0x18/+0x20, memcpy `0x1443d82b0`); fed back as `D3D12_CACHED_PIPELINE_STATE` at desc+0x278/+0x280; bad blob evicted `0x141d53950`, retry with null; compute path `0x141d53710` / `0x141d51bc0` (CachedPSO +0x20/+0x28, device +0x58); lookup `0x141d53aa0`, prune-to-1500 `0x141d53b80` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:232-273
- Cache key `0x141d53ea0`: FNV-style over 0x290-byte desc with pointer/size fields zeroed + 3 extra dwords; not re-derivable from file — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:275-303,526-529
- Blob layout (driver/runtime data, user-machine artefact): 954-byte header, S=u64@0x330, T=u64@0x338, container offsets @0x390..0x3B8; DXBC containers with DXIL/PSV0/ISGN/OSGN/SFI0/OSG5 chunks; no RT/DSV/sample formats anywhere (exhaustive scan) — [SUSPECT (capture)] (measured on one machine's runtime cache) — src: Old docs/T/RD3D-PSO-CACHE.md:134-226,327-392
- Open: meaning of header hashes at 0x340/0x354/0x368, constants 0x024..0x038, offset-table stage mapping, PSV0+0x04 kind — [UNKNOWN] — src: Old docs/T/RD3D-PSO-CACHE.md:497-525

## 8. Materials: effect vocabulary and ShaderID table (Runtime)

### Effect vocabulary and ShaderID table (from ANNO1800-MATERIALS-SHADERS-MAP.md)
- 89 UTF-16 effect path strings, 88 distinct effects (ambient_ssao ... water_reflection list) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2517-2533
- Material-type table base 0x145f246d0, stride 0x18, {u64 ShaderID, char* name, wchar_t* effect}; accessors 0x141c9f480 (2-entry decal table at 0x145f246d8, default 0x1450a0b43), 0x141c9f4a0 (match id -> record+0x10 path); earlier dumps misaligned by one qword — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2539-2546
- Records: 1 Physically-Based decal_pbr; 2 Terrain-Baked decal_terrain; 2 Glass model_glass; 4 Volume Cut Out model_volume_cutout; 5 Cut Out model_cutout; 6 Decal model_decal; 7 Water model_water; 8 Physically-Based model_pbr; 9 Frame Cycle; 14 Icon; 15 Video; 16 Planet; 17 Planet Water; 18 Low-Poly; 19 Impostor; 20 Houdini Vertex Animation model_vertex_anim — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2550-2567
- 27,591 materials in 7,927 .cfg by ShaderID: 8 20,611; 1 3,506; 0 1,263; 6 619; 5 575; 18 449; 7 217; 2 165; 14 162; 4 16; 17 5; 9 2; 16 1 — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1032-1043,2575-2589
- Owner nodes: 0 = CLOTH 1,258 + BILLBOARD 5 (cClothDiffuseTex/NormalTex/RippleTex); 1 = DECAL; 2 = MODEL 98 (glass) + DECAL 67 (terrain-baked) — engine selects by owner; 14, 18 MODEL — [PROVEN] (data) / owner selection [INFERRED] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2601-2639
- model_glass.fx: cGlassReflectivity F0 (9-23), FORCE_ALPHA_BLEND (29), DISABLE_SEPARATE_AO_TEXTURE/TEXTURE_SCROLL_SPEED (38-39), WATER_REFRACTION_ENABLED (46), USER_DEFINED_ENV_BRDF_FUNCTION (48), fresnel alpha (208-211), premultiplied sbModelGlassAlpha (231-252); refraction uses cColorBufferCopy (387, cLinearMirrorSampler), cDepthBufferCopy (349,373), cWaterDistortion (334), 8 refractDepthOffsets (299,369-373) — [PROVEN] (shipped source) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2641-2673

## 9. Shipped HLSL behaviour per pass (Renderer / GPU)

### Terrain techniques / Z pre-pass (from ANNO1800-MATERIALS-SHADERS-MAP.md)
- include/terrain.fxh technique order: 0 TerrainDefault, 1 DefaultSimple, 2 DefaultDetailed, 3 Shadow, 4 ShadowDetailed, 5 NormalsDepth, 6 NormalsDepthDetailed, 7 ReflectionSimple, 8 ReflectionDetailed — [PROVEN] (shipped source) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1853-1865
- Terrain Z-pre handler 0x141de4180: early-out (DAT_1462d7748+0x310)>>15&1; FUN_141de4c10(p,2,6), (p,0,5); tree walk FUN_141de4da0(p,node[4],node+5,1,5) — pre-pass writes normals+depth — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1867-1879
- Decal pre-Z techniques TerrainDecalPreZ, TerrainDecalDepth, TerrainDecalCutoutDetailed — [PROVEN] (shipped source) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1882-1884

### GPU culling (from ANNO1800-MATERIALS-SHADERS-MAP.md)
- prop_culler.fx / model_culler.fx (96 variants each): cbPropCull {cPropCullNumObjects, cPropCullingEnabled}; PropCullObject {PropConstant0..3, BoxMinOS, BoxMaxOS, DrawArgsIdx, BatchOutputStartOffset} t0 space3; InputDrawArgs t1; RWByteAddressBuffer cDrawArgs; cOutputObjects 64 B/instance; numthreads 512; techniques PropCullInit/Clear/Cull; tolerance = heightWS*lerp(0.5,1.5,1-|camDir.y|)/cLgtDirectionInv.y; per shadow partition split and light-space AABB (csObj2ShadowSDSM, SHADOW_CASCADE_OVERLAP_FACTOR) — [PROVEN] (shipped source) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1794-1826
- 0x141dc1350 SDSM Screen-Space Analysis (group 0xd index 0x18): RT size / render scale (func_0x141ee3200), constants +0x58..+0x68 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1828-1834

### Shipped HLSL facts (from ANNO1800-SHADER-FXO-MAP.md)
- terrain.fxh BRDF_* defines :121-134 — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1828-1829
- psTerrain diffuse via cBakedDiffTexArray/cAnisoMirrorSampler/cTrnBakedTexArrayIndex, YCC decode before GammaToLinear; #else GammaToLinear(0.5); VSInputTerrain only packed COLOR(0..2) — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1833-1835
- GammaToLinear AbsPow 2.2 functions.fxh:108, LinearToGamma :116; tint saturate(albedo*tint) terrain.fxh:1403 — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1835-1836
- Tint YCC decode channel order R=Cb, G=Y, B=Cr (packer terrain_baking.fx:773-776) — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1847-1854
- Lighting formula (ambient/sun/lit, EnvIrradiance constant without USE_COMPLEX_LIGHTING else cube mip 100, sunAO lerp), light dir -cLgtDirection — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1837-1839,1856-1867
- Tone-map tail order posteffect_aa_bloom.fx:405-501, ToneMappingLite formula, FixBanding, GammaAdjust; default.pfx BloomCombineAA technique 5 then ColorGrade 0; cDarkeningFactor/cGammaAdjust values NOT FOUND — [PROVEN (shipped source) / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1842-1845,1995-2013
- Colour grade 3 LUT Texture3D blend — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2017-2020
- Prop shaders psPlant / SimplePBR (ALPHA_REF 0.3 in shipped shader, cAlphaRef unread) / prop_terrain psProp (no AlphaTest) — [PROVEN (shipped source)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1923-1959
- Absence scan (BlendTerrainSlush no caller, ENABLE_TUNDRA_SHADING undefined, TerrainYCCToRGB dead, ToneMappingLite once) — [PROVEN data / NOT PRESENT] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2067-2076
- Viewer-vs-shipped rows, invented viewer lines, RenderOmission list (cNormalScale literal NOT FOUND) — [LEAD (old doc, unconfirmed), viewer code] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1831-1845,2036-2065,2078-2082
- Tooling fxc/dxc/decompilers/ShaderAudit — [LEAD (tooling)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2084-2113

### Prop pixel shaders (SSM) (from ANNO1800-SHADER-MAP.md)
- Prop/Type -> effect 9-entry table at 0x1451fd340 (proven in old ENGINE-PROP-SHADING.md §2): Plant -> psPlant prop_plant.fx:547; SimplePBR -> psProp prop_simple_pbr.fx:180 -> psPbrDefault functions_pbr.fxh:144 -> psBaseDiffuse model_common.fxh:316; Terrain -> psProp prop_terrain.fx:383 — [PROVEN (old doc ref)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:46-59
- psPlant (prop_plant.fx:547-648): diffuse GammaToLinear(cPropDiffuseTex, cAnisoWrapSampler) :563; foliageMask = Attributes.x (COLOR0.x) :567; camera-angle alpha :325-339 pow(abs(dot(faceNormal,viewDir)),1.0*foliageMask), edgeAlphaIntensity 1.0 :334; early AlphaTest(a*camA, alphaRef*0.25) :573 (clip, functions.fxh:146-149); alphaRef = AirQualityAlphaRefModify(IsTree, foliageMask, cAlphaRef) :570 (functions_environment.fxh:100-111); albedo *= foliageMask>0 ? ObjectColor.rgb*cDiffuseColor : 1, *= ColorBoost :575-581; sun-lit spot saturate(albedo*(1+SpotLighting)) :611, spot = pow(dot(nOS,lOS),8)*0.4 (:517-518, SUN_LIT_SPOT_INTENSITY 0.4 :40, SUN_LIT_SPOT_SIZE 8.0 :41); normal MatrixFromRowVectors(T,B,N), ts.z=sqrt(1-sat(dot)) gloss=n.a :584-595; Metallic 0 :622-626; final AlphaTest(a, alphaRef) :639; Color.a=ObjectColor.a then AirQualityAlphaModify :627-629; premultiply :645; ApplyScattering :642; CompressLDR :647 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:295-313
- SimplePBR: AlphaTest(Diffuse.a, ALPHA_REF) model_common.fxh:374 with #define ALPHA_REF 0.3 in model_materials.fxh:39 (cAlphaRef never read); Albedo=Diffuse.rgb*cDiffuseColor*ObjectColor.rgb (:385,562); normal :394,435-460; glowFactor=mean(FixBC7GlowArtifacts(n.b))*effectsEnabled, Glow.rgb=Diffuse.rgb (:428,466,472,516); Glow*=cEmissiveColor, zero if !GLOW_ENABLED (:520,527); Gloss=saturate(Gloss*cGlossinessFactor) then min(Gloss,GetMaxGeometryGloss) (:532,538; functions.fxh:768-778); baseColor*=1-saturate(Glow.a) (functions_lighting_base.fxh:178, before metallic split :180-182); litResult += Glow.rgb*Glow.a*cGlowBrightness (:283); Alpha=cOpacity (:579); output :633-647 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:315-332
- prop_terrain psProp (:383-624): diffuse :387; normal MatrixFromRowVectors(TangentWS,NormalWS,BitangentWS) with ns.rbg swizzle :405-412; terrain material texCoord=PositionWS/cTerrainTexRepetition, y negated, SampleTerrainTextures :416-436; BlendTerrainGrit(...,input.NormalWS,cNormalSkirtHeight,false,false,false) :438-451; 8x high-pass re-injection from mip 7 green :468-491; terrain normal adaption shadowFix=saturate(lerp(0.2,abs(dot(N,cLgtDirectionInv)),4)) :494-506; tint SampleTintMap :564-568; ObjectColor :575; no AlphaTest at all; output ApplyUndiscovered/ApplyScattering/premultiply/CompressLDR :616-623 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:334-348
- isTree flag = packed & 0x40 (functions_prop.fxh:114-117); prop LOD fade prop_simple_pbr.fx:183 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:588-589
- Viewer RdmVertex drops COLOR0/COLOR1 and tangent/bitangent (old ENGINE-PROP-SHADING.md §13.1) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:587
- Open: which technique/state block engine binds per prop (ENGINE-PROP-SHADING §14 #1) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:623-624

### Post-process / tone map (SSM) (from ANNO1800-SHADER-MAP.md)
- psBloomCombineAA non-MSAA body posteffect_aa_bloom.fx:298, live branch :405-501: DecompressLDR(cTexture2) :405 (x4/÷4 when not HDR); eye adaptation cUseEyeAdaptation*cExposureBuffer[0] :409-413; bloom :419-444 (BLOOM_ENABLED); max(color,0) :447; FilmicToneMapping if cFilmicToneMapEnabled && cLightingDisplayMode==0 :452-455 (cFilmicToneMapEnabled==0 in every shipped ambient file); cDarkeningFactor stencil-gated :458-462 (constants_posteffect.fxh:64); LinearToGamma :465; color*=cExposure :473 (after gamma); if cToneMappingEnabled ToneMappingLite :475-478; FixBanding :486 (:93-103, +((noise*2-1)/128)*a, cBlueNoiseTex, BLUE_NOISE_TEX_SIZE :98); GammaAdjust pow(abs,cGammaAdjust) :500 (functions.fxh:124) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:428-445
- ToneMappingLite posteffect_aa_bloom.fx:41-89: p=-(w*(o-1)-o*o+o)/(w-1); n=color-o; n=p*n/(n+p)+o; per channel select if color>o (TONE_MAPPING_LITE_PER_CHANNEL :34); defined once, calls :392, :477; cToneMappingEnabled is float at constants.fxh:140 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:86, :538, :609
- Post chain once per frame on HDR target: default.pfx BloomCombineAA = technique 5, then ColorGrade technique 0 of posteffect_colorgrade.fx — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:473-478
- psColorGrade posteffect_colorgrade.fx:38-60: originalWeight=1-sum(cLUTWeights[0..2]); up to 3 Texture3D LUTs (cLUTTexture0/1/2, constants_posteffect.fxh:71-73; cUsedLUTTextures, cLUTWeights :47-48) sampled with cLinearClampSampler by tone-mapped gamma-space RGB; 32³ from graded PNG — [PROVEN / LEAD for 32³] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:484-491, :575
- Open: cDarkeningFactor (constants_posteffect.fxh:64) and cGammaAdjust (constants.fxh:144) values, BLUE_NOISE_TEX_SIZE — no producer located — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:614-616, :625

### Sky / scattering (SSM) (from ANNO1800-SHADER-MAP.md)
- psSkyBox fx/sky.fx:216-234: skyBoxColor=ComputeSkyBoxColor(PositionOS); atmosphere=ComputeSkyAndSunColor(viewDir); alpha=1-AbsPow(1-PositionOS.y,64); rgb=lerp(atmosphere, skyBox.rgb*2, saturate(skyBox.a*alpha)); CompressLDR. psSkyCubeMap sky.fx:97; sky scattering depth=1 ComputeSkyColor(dir,float3(1),vDotL) :48-55 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:55, :408-411
- Gradient functions_scattering.fxh:9-45; aerial perspective :60-83 depth=saturate((dist-cScatteringStart)*cScatteringFactor), depth*=cScatteringIntensity, amount=AbsPow(depth,cScatteringDistanceFalloff), extinction=1-amount, inscattering=amount*sky; apply :99-128 color*ext + insc*(sample+0.5), sample=0.5 without VOLUMETRIC_SCATTERING (:124); cloud box functions_sky.fxh:34-63 (cCloudBoxSparse, cCloudBoxDense, cSkyBoxNight, cMtxSkyRotDay/Night, cSkyCloudDensity); SKY_SCATTERING_OPTIMIZATION_FACTOR_FLOAT = cCamPosition.y*0.0008 (constants_scattering.fxh:12-13); cCamPosition used at functions_scattering.fxh:63 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:412-422, :541
- Engine has no fog colour/density model (old ENGINE-ATMOSPHERE.md §0.1) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:541

### Shadow sampling (SSM) (from ANNO1800-SHADER-MAP.md)
- PbrLighting -> SampleShadowMap (functions_lighting_base.fxh:218, :974-998, early-out BRDF_FLAG_DISABLE_SHADOW, min with SelfShadow if BRDF_SELF_SHADOW) -> psShadow2Obj(BRDF_SHADOW_RADIUS 1.5, BRDF_SHADOW_SAMPLES 6 defines.fxh:41-46) functions_shadow.fxh:189-192 -> GetShadow :196-220 (cloudShadow=CalculateCloudShadow(noise,cInvertCloudShadows)+(1-cInvertCloudShadows); min) -> cascade pick :232-302 (positionVS=MUL(pos,cMtxView); j=3..0 if z<SplitDistance; ShadowMatrix; uv=xy/w, y*=-1, *0.5+0.5, *cShadowPartitionDivision[i].zw + .xy) -> SampleShadowmap :36-124 (HARDWARESHADOW+SOFTSHADOWS: centre CMP + sampleCount-1 Poisson taps cShadowSampleOffsets*radius, averaged) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:497-511
- Constants: float4 cShadowSampleOffsets[16]; float4 cShadowPartitionDivision[4] (constants_shadow.fxh:26,27); cInvertCloudShadows :30; struct ShadowInformation :45; Texture2D cShadowMap t0; StructuredBuffer<ShadowInformation> cShadowInformation t1 (:58; functions_shadow.fxh:32); SHADOW_MAP_CASCADE_COUNT 4 (functions_shadow.fxh:9), MAX_SHADOW_DISTANCE_WS 500.0 (:12) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:508
- Other light inputs: clustered lights functions_lighting_base.fxh:550-660 (cLightClusterBuffer, cLightIndexTex); GI :228-240 (DISABLE_GLOBAL_ILLUMINATION for props); AO/LSAO/SSAO :811,:848; undiscovered functions_undiscovered.fxh:39-58 (cUndiscoveredMask); env cube cPrefilteredDiffuseCube0/1 functions_pbr_lighting.fxh:180-370 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:576-581

## 10. Blocked values, open items, corrections, evidence

### Values with no producer / reader (blocked) (from ANNO1800-SHADERS-MAP.md)
- No producer found for `cFilmicToneMapEnabled` (byte `[0x1462bc6e8+0x141]`), `cExposureBuffer[0]`, `cWaterQuality`, `cScatteringFactor` or `positionY_OS`. — [NOT FOUND] — src: Old docs/shaders/SHADER-CORPUS.md:92-93
- SMAA: `settings+0x64` has no reader in `.text`. — [NOT FOUND] — src: Old docs/shaders/SHADER-CORPUS.md:94
- Data not shipped: 100 tint pages, 384 height cells, `<CloudBoxDensePath>` empty in all 82 ambient documents, one prop texture. — [LEAD (old doc, unconfirmed)] — src: Old docs/shaders/SHADER-CORPUS.md:95-96
- Viewer stand-in: `cExposureBuffer[0] = 2.1` (viewer value, unchanged through the eye-adaptation split). — [SUSPECT (capture)] — src: Old docs/process/REFACTOR-SPLIT.md:88

### Evidence addendum (from ANNO1800-SHADER-FXO-MAP.md)
- CShaderManager12 vtable slot addresses; CreateManager dispatch 0x1451f3fb8+0x38 (call site not located); Update phases; schema function ranges; 28,122 .?AV strings; discard -0.02 — [PROVEN / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2115-2149

### Corrections (both sides kept) (from ANNO1800-SHADER-FXO-MAP.md)
- Hash rule, 8,736/58 families, ghost 56 vs 62, 329,472 vs 520,608, 5_0 vs 5_1, runtime cache counts, RT formats not in PSO cache, FUN_141e30890 role, FUN_1400ca070 task submit, PSO key, graphics/compute vtbl, pso_cache location (INFERRED), CRenderEngine+0x230, InitDirectories, two define strings, feature-vcall gate, MD5 vs stream (OPEN), EFormat 35-38, DX11 swizzle, 6 ids, cliff normal-only, --extract, hs/ds/vsBaking (OPEN), unattributed 20/7/3/1.5 — [PROVEN / contradictions recorded] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2151-2178

### Open (from ANNO1800-SHADER-FXO-MAP.md)
- Open table (hash1 input NOT FOUND; family hash2; non-terrain LocalDefines; variant; +0x60; settings writers; remaining emitters; 0x8004/0x8005; '*.fxo' string 0x14520bb10 ref 0x141e9b2ae NO FUNCTION; zero-shader writer; BeginTechnique; pass+0x328 class; DefineRenderPassIO descriptor; pso state section; baked slices; constants values; ENABLE_DUAL_PLANAR_CLIFF_NORMALMAP) — [UNKNOWN / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2180-2200
- Proposed ledger rows — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:2240-2253

## The ghost effect: a building that is planned, built or upgraded (Claude, 2026-12-26)

All PROVEN in the installed `Anno1800.exe` and the shipped `ghost.fx`, unless a line says otherwise.

- **Techniques**, numbered in the order of `ghost.fx` (table 0x145208e60, 1 = list of lines): 0 GhostSolid, 1 GhostLines,
  2 GhostConstructionSolid, 3 GhostConstructionShadow, 4 GhostConstructionLines, 5 GhostOutline, 6 GhostLocked,
  7 GhostUnlock, 8 GhostSimpleOutline, 9 QuestOutline, 0xA CoSelectOutline, 0xB HoverOutline, 0xC UnderwaterOutline,
  0xD GhostCollapse, 0xE its shadow, 0xF CollapseOutlined, 0x10 GhostHolographic, 0x11 its lines, 0x12 GhostUpgrade,
  0x13 its shadow, 0x14 BluePrintBody, 0x15 BluePrintConstruction, 0x16 BluePrintLines, 0x17 BluePrintLinesConstruction,
  0x18 GhostUpgradeable.
- **Kind of a ghost object** (low 5 bits of +0x58) -> techniques (0x141d8c5e0): 0 solid and lines; 1 construction and its
  shadow; 2 none; 3 to 12 outlines, unlocking, collapse; 13 holographic and lines; 14 upgrade and its shadow; 15
  BluePrintBody and BluePrintLines; 16 BluePrintConstruction and its lines; 17 upgradeable; 18 none.
- **Order** (0x141e3b140): see-through 0xF,6,0,1,7,5,8,9,0xA,0xC,0xB,0x10,0x11,0x12,0x14,0x16,0x15,0x17,0x18; solid 0xD,2;
  shadows 0xE,3,0x13.
- **Which kind** (0x141caa610; flags = record +0x30, colour +0x2C): bit 19 = a plan: kind 15, the model itself is not drawn.
  With a running state (0x141c9bdf0; type +0x18, start +0x1C, length +0x2C): 2 being built: a plan kind 16, else kind 1 in
  0xFFFFFFFF; 3: a plan kind 15 that fades; 6: kind 14. Bit 18: kind 13.
- **Colour of a plan** (0x1410664a0): ColorConfig (asset 140577) > BlueprintColorPerRegion > the region > BlueprintColor
  (+0x2E4 + 12 x region; the consoles +0x2E8), 0xAARRGGBB; its alpha is the opacity too. Usual (templates.xml) 0x661E7CE8,
  Arctic 0xC81E7CE8. 0x141066782 sets bit 19.
- **How long** (reader 0x1422b25a0 of Mesh, milliseconds): ConstructionEffectDuration +0x20 (usual 600),
  DeconstructionEffectDuration +0x28, MoveEffectDuration +0x30, ChangeGUIDEffectDuration +0x38 (usual 850: the upgrade).
- **Numbers for the shader** (0x141e3bad0): time = (clock - start) / length, 0 to 1; kind 2 gets 1 - time, kinds 0xB and 0xC
  1.5 x time; GhostParam2.w = height of the object (+0x74); the box is that of the mesh (+0x5C middle, +0x68 half its size) x
  the scale of the object.
- **Lines**: corners at most sqrt(4e-6) apart (0x141e39f0c) whose normals have a cosine of 0.95 or more (0x141e39f15) are
  one, the first of them (0x141e39d00). An edge is drawn when it has not exactly two triangles, or when their normals have a
  cosine below cos(1.0472) (0x141e39655). Materials with ShaderID 4 to 7 and 17 have none (0x141e39567).
- `cNoiseTex2` is `noise01.png` (loaded and bound in 0x141e66650), not `perlin_noise.dds` (that is the water's, 0x141ec3510).
- States: sbGhostSolid (plan) LESS_EQUAL, writes depth, premultiplied; sbGhostLines2 LESS, writes depth; construction and
  upgrade sbAlphaNoCull.
- Viewer: `rust/files/src/plans.rs` (values), `rust/effects/src/plan_lines.rs` (edges), `rust/render/src/planned.rs` and
  `u_plan` in the scene shaders, `rust/app/src/planned.rs` (Show > "Blueprints of the game"). CLOSE: own GLSL after the
  shipped source; lines from the mesh of the detail level that is drawn. Not there: GhostHolographic and its lines (their
  colour comes from the quest), the outlines. The preview under the cursor (GhostSolid) is there since 2026-12-28 ("What one holds" in the next part). INFERRED: props are shown like the
  walls of the plan.

### Job 110 (Anno 1800), own piece (b): shader path, constants, writers and formulas of blueprint and ghost looks (re-read 2026-12-28, installed exe raw `short`/`code` + shipped shaders extracted today)

confirmed 2026-12-28 by `checks`, read again in the shipped `ghost.fx` and `functions.fxh`: `psDiffuse` (no tint by the colour, the line
is commented out), `psGhostLines` with (true, false, 6.0, 0.0, 0.25), `GhostFlash`, `GetCloudNoise`, `ConstructionDeform`, the state
blocks; in the exe the colour with bit 19 (0x14106676b to 0x141066782), the way of the colour word (0x141caa8cb to 0x141caa8d7) and the
time (0x141e3bc12). Missing in the formula of the lines: before the colour is multiplied by its alpha come `ApplyUndiscovered` and
`ApplyScattering` (the haze); Anno 117 has only the first. NOT read again: `psGhostSolid`, its grid, and the outlines.

**What one holds, and the golden glow, as our program draws them (S15, 2026-12-28; read again that day in today's exe and in the
shipped `ghost.fx`, `functions.fxh` and `functions_lighting_base.fxh`).**

- *Which colour.* `0x140b33f90` colours the object in the hand by what may be done with it: a jump table at `0x140b34254` leads kind 0
  (forbidden) to `0x140b340e8`, which loads (1, 0.25, 0.25, 1) from `0x14550f460`; `0x141067530` keeps it as 0xAARRGGBB, each number
  times 255 with what is behind the point cut off (0.25 becomes 63). Kind 4 (allowed) takes the colour away: the object is drawn as it
  always is. The colour raises bit 31 of the draw flags, and `0x141caa610` (`0x141caaf09`) then draws `GhostSolid` and `GhostLines`
  **in the place of** the model: the red hologram.
- *Its body* (`GhostSolid`): first the depth of all of it, without colour; then, where a point is as near,
  `edge = 1 - dot(way to the camera, normal)`; `rim = (edge^4 * 0.8 + 0.2) * (cloud * 0.05 + 0.03)`; `rgb = colour * 2`;
  `a = colour.a * rim * colour.a`; laid over with premultiplied alpha. `cloud = (sin(t + 2 x) / 2 + 1/2) * (sin(t + 1.17 y) / 2 + 1/2)`,
  t the clock in seconds, x and y in the object's own space.
  `edge` has no upper limit: a face that is seen while its normal looks away glows up to 13 times as strongly. In
  `residence_tier05_01_lod0.rdm` these are 22 of 5,927 triangles (counted 2026-12-28), the back of the railing on the roof: a bright strip, kept.
- *Its lines* (`GhostLines`): one pixel wide at every distance; `rgb = colour * 2 * (1 + 128 * sparkle) * (cloud / 2 + 1/2)`, cloud by the
  place in the world; `sparkle = |2 frac(0.1 t + phase) - 1|^32 * strong`; phase goes from 0 to 1 along a line or back, by whether the number
  of its second corner is even; `strong = clamp((sin(t + number) / 2 + 1/2)^16 * (length / 2)^8, 0, 1)`: a line shorter than 2 has next to none.
- *The golden glow* of what is built or upgraded: `texLumi = 0.2 + 0.8 * dot(picture, 0.33)` takes the picture **as it is stored** (the
  plain sampler), and the light then adds `Glow.rgb * Glow.a * cGlowBrightness` and takes as much from the surface first:
  `baseColor *= 1 - clamp(Glow.a, 0, 1)` (`functions_lighting_base.fxh:178`).
- **What our program uses it for:** Show > "Blueprints of the game" > "Planned, then built": it is held in red for four seconds, stands
  there as it is, and then becomes a plan. `rust/files/src/plans.rs` reads the red at `0x140b340e8` (found again by those bytes),
  `render/shaders/scene.frag` (`planned`, `planned_effect`) and `plan_lines.vert/.frag` have the formulas. How long it is held is ours.
- LEFT OUT, by name: the haze (`ApplyScattering`) on body and lines, because our scene has none at all; the pulsing kinds 1, 2, 3 and the
  green kind 5, because the meaning of the bits 0x8, 0x40, 0x41 and 0x800 that choose them (`0x140b2dfc2`) is UNKNOWN. APPROXIMATE: which
  number the corners of a line have; the number of the line stands for it, so other lines sparkle than in the game.

**Re-read of the 2026-12-26 section above:** the technique order 0..24 (`ghost.fx`), the kind->techniques map
`0x141d8c5e0`, the pass order `0x141e3b140`, the plan colour reader `0x1410664a0`, the kind rules of `0x141caa610`,
the durations and the shader constants are all confirmed in today's exe/shipped files. Details and additions:

- **Shipped files (extracted today from `maindata`):** `data/shaders/fx/ghost.fx` (98,284 B, `data1.rda`),
  `data/shaders/include/constants_ghost.fxh` (2,080 B, `data1.rda`); `GhostFlash` is defined in
  `data/shaders/include/functions.fxh` (40,539 B, `data1.rda`).
- **Constants (`constants_ghost.fxh`, PROVEN shipped source):** `#define MAX_GHOST_INSTANCES 4`; root descriptor
  `cbGhost` holds four arrays of 4 `float4`: `cGhostParam0[i]` xyz = mesh AABB centre, w = time in (0,1);
  `cGhostParam1[i]` xyz = mesh AABB extents, w = index into the world/bone matrix constant textures;
  `cGhostParam2[i]` xyz = direction of ghost effects, w = object Y position (terrain height adaption);
  `cGhostParam3[i]` x = colour (R8G8B8A8 packed), y = NoTerrainAdapt flag, zw unused; plus `Texture2D cGhostDiffuseTex`.
  Getters in `ghost.fx` lines 35-42: `GetGhostColor = UintToColor(asuint(cGhostParam3[i].x))`, etc.
- **Writer of the numbers for the shader `0x141e3bad0` (2335 B, only caller `0x141e3b5c0` at `0x141e3b9ba`; raw
  `short` checked):** fills the 4 x 16-byte arrays of each ghost instance at staging base `arg1` (param0 at
  `+0x28`, param1 at `+0x68`, param2 at `+0xa8`, param3 at `+0xe8`, stride 16 B per instance; stores at
  `0x141e3c0d0`, `0x141e3c0df`, `0x141e3c0fa`/`0x141e3c108`, `0x141e3c131`/`0x141e3c143`/`0x141e3c14f`). Values:
  box centre/extends from the mesh AABB (`mesh+0x5c` centre, `mesh+0x68` half size) times the object scale
  (`obj+0x7c..0x8c`); param2.w = object height (`obj+0x74`); time = `clamp((clock - i[record+0x10]) / i[record+0x14], 0,
  1)` with clock `i[q[q[0x1462bc7d0]+0x4d60]+0x34]` (`0x141e3bc12`); if `arg5 == 2` time becomes `1 - t`; if `arg5` is
  `0xB` or `0xC` time becomes `1.5 * t` (`0x141e3bc2d..4f`); the box/centre/direction calculation for the outline kinds
  fills `0x141e3bca1..0x141e3bfb9` (object transform scale 0.6 at `0x141e3be3d`/`0x141e3beb5`, matrix helper
  `0x141f37000` at `0x141e3bf5d`). NoTerrainAdapt flag param3.y = `(i[obj+0x94] & 0x1000000) != 0` (`0x141e3c11b..131`).
  param3.x is stored from `s_104` read at `0x141e3bb3b` from `i[q[arg3]+0xac]` (`0x141e3c0fa` `f[t28+0xe8] = s_104`).
  *Meaning:* packs every ghost instance's box, time, direction, height, colour word and terrain flag for `cbGhost`.
  *Viewer:* not used (viewer's `rust/render/src/planned.rs` uses its own GLSL, see old note line 616). *Finds again:*
  stores at `0x141e3c0d0/df/fa/108/131/143`, clock chain `0x1462bc7d0 -> +0x4d60 -> +0x34`, kind tests
  `arg5 == 2`, `arg5 == 0xB/0xC`.
- **Colour and plan bit, writer `0x1410664a0` (1901 B; raw `short`/`code` checked):** reads ColorConfig asset **140577**
  (`0x1410664d7`), sub-object `0x142019b90(r1)` (`0x1410664e6`), region index `i16(w[regionObj+0x18])` (`0x141066756`),
  picks `i[r2 + t4*4 + 0x2E4]` for normal regions or `+0x2E8` for consoles (`i[0x140401a70()+0x10] == 1`), stores the
  0xAARRGGBB word into `arg4` (`0x141066773 41 89 07`) and sets bit 19 of the flags `[r14]`
  (`0x141066782 41 81 0E 00 00 08 00 or dword ptr [r14], 80000h`). *Shipped values (`about BlueprintColorPerRegion`,
  today):* `templates.xml` line 9540, template `ColorConfig` > `BlueprintColorPerRegion` > `Meta` > `BlueprintColor`
  **1713274088 = 0x661E7CE8** (A `0x66` = 102/255 = 0.400, RGB `0x1E7CE8`); `assets.xml` line 743276, asset 140577
  `ColorConfig` > region `Arctic` > `BlueprintColor` **-937526040 = 0xC81E7CE8** (A `0xC8` = 200/255 = 0.784, same
  RGB); other region entries carry only `ConsoleBlueprintColor`/`ConsoleDecalColor`. *Meaning:* plan colour+opacity of
  a blueprint; bit 19 marks it as a plan (kind 15/16). *Viewer:* `rust/files/src/plans.rs` reads the same tags.
  *Finds again:* asset id `0x22521`, offsets `+0x2E4/+0x2E8`, bytes `41 81 0E 00 00 08 00`.
- **Blueprint shader path (`ghost.fx`, raw source):**
  - `BluePrintBody`: `vsGhost(0.0, 0.0, VS_GHOST_NONE)` + `psDiffuse()`, state `sbGhostSolid` (ZFunc LESS_EQUAL,
    ZWriteEnable TRUE, premultiplied blend, NO_SSR stencil). `psDiffuse`: `diffuse =
    SAMPLETEXTURE2D_UPSCALED(cGhostDiffuseTex, TexCoord)`; **alpha = `diffuse.a * ghostColor.a`**, `clip(alpha - 0.01)`;
    `PbrLighting` with Albedo `GammaToLinear(diffuse.rgb)`, Gloss 0.1, Metallic 0; **the line tinting RGB by
    `ghostColor.rgb` is commented out in the shipped source** (`//diffuse.rgb *= LinearToGamma(ghostColor.rgb)`), so the
    body shows the building's own diffuse lighting with the plan's alpha; RGB of the colour word is used by the lines
    (below), not by the body. Premultiply `rgb *= a`, `CompressLDR`. `BluePrintConstruction` is the same with
    `VS_GHOST_CONSTRUCT_DEFORM` (vertex deform while the site is being built).
  - `BluePrintLines` / `BluePrintLinesConstruction`: topology LineList, `vsGhost(0.0004, 0.0, VS_GHOST_NONE)` (or
    `VS_GHOST_CONSTRUCT_DEFORM`), `gsGhostLines2(3.5)`, `psGhostLines(true, false, 6.0, 0.0, 0.25)`; state
    `sbGhostLines2` (ZFunc LESS, ZWriteEnable TRUE, premultiplied, NO_SSR stencil).
  - **Line formula (`psGhostLines` + `gsGhostLines2` + `GhostFlash`):** colour = `GetGhostColor(instanceID)` (RGB+A
    from `param3.x`); `a = ghostColor.a * 0.25`; `clip(a - 0.01)`; `rgb = ghostColor.rgb * 6.0`; add moving flash
    `GhostFlash(PositionWS) = AbsPow(sin((x+y+z)*0.1 + cTimer.x*0.8)*0.5 + 0.5, 200.0)` (verified today in
    `functions.fxh`), `rgb += flash * ghostColor.rgb * 8.0`; multiply by cloud noise
    `((sin(t+x*2.0)*0.5+0.5)*(sin(t+y*1.17)*0.5+0.5))*0.5+0.5`; sparkle term is `rgb *= 1 + sparkle * 0.0 * 128`
    (discrete intensity parameter is 0.0 for the BluePrint techniques, so no sparkle); no construction fade
    (`constructionFading = false`); premultiply `rgb *= a`; `CompressLDR`. Line width:
    `camDistanceWS = 6.0 + AbsPow(|pos0 - camPos|, 0.7)`;
    `sizeFactor = camDistanceWS * tanFOV / (REFERENCE_VIEWPORT_HEIGHT * cUpscaleFactor)`;
    `thickness = lineWidth(3.5) * sizeFactor`; quad corners `pos0 ± orthogonalStart*thickness ± 0.5*lineDir*thickness`
    (same at the end point; `gsGhostLines2` lines 548-625; sparkle amplitude
    `saturate(AbsPow(sin(cTimer.x+VertexID)*0.5+0.5, 16) * AbsPow(|len(pos1-pos0)*0.5|, 8))` is computed but unused
    with intensity 0).
- **Placing/selection ghost shader (`GhostSolid` etc.):** `GhostSolid` p0 `vsGhost(0,0,NONE)` + `psGhostDepth(false)`
  (state `sbGhostDepth`: ZWrite true, colour write 0), p1 `vsGhost(0.000005,0,NONE)` +
  `psGhostSolid(GetGhostColor(input.InstanceID), 0.2, true, false, 0.0, 0.0, false)` (state `sbGhostSolid`).
  Formula of `psGhostSolid`: `color = GetGhostColor`; `rgb = color.rgb*2`; `edge = 1 - dot(normalize(camPos-posWS),
  normalize(normalWS))`; `rim = AbsPow(edge,4)`; `rim = rim*(1-minAlpha) + minAlpha` (minAlpha 0.2 here);
  if `addNoiseToRim` (true here): `rim *= GetCloudNoise(PositionScaledOS)*0.05 + 0.03`; `ghostColor = GetGhostColor`;
  `a *= rim * ghostColor.a`; if `addGrid` (false for GhostSolid): see pattern below; premultiply `rgb *= a`;
  `CompressLDR`. Other kinds use the same shader with other constants (e.g. `GhostHolographic` uses
  `psGhostSolid(color, 0.75, true, true, 3.0, 1.0, false)` = addNoiseToRim true, addGrid true, frequency 3.0,
  brightness 1.0; `GhostLocked`/`GhostUnlock` add grid with 16.0/0.1*n.y). **Outline techniques:** `GhostOutline`
  uses stencil passes (`sbOutlineMarkStencil` depth-only `psGhostDepth(true)` then `gsGhostOutline(0.0004,2.5)` with
  `psGhostOutline(color.rgb, 0.9, 2.0, OUTLINE_ADD_FLASH|OUTLINE_ALPHA_TEST)` and second pass width 5.0 alpha 0.1;
  outline pixel colour and flash are in `ghost.fx` lines 630-715; `GhostSimpleOutline`/`GhostQuestOutline`/... vary
  the flags; the BluePrint kinds do not use an outline technique, only body+lines).
- **Pattern (grid/sparkle) formula in `psGhostSolid` when `addGrid = true` (PROVEN shipped source):**
  `lineWidth = fwidth(dot(PositionScaledOS, (1,1,1)))`;
  `grid = AbsPow(|frac(PositionScaledOS*2)*2 - 1|, (1/lineWidth,1/lineWidth,1/lineWidth))`;
  `rgb += dot(grid, (1,1,1)) * 5 * ghostColor.rgb`;
  `gridIntensity = saturate(sin(dot(PositionScaledOS.yz,1) , dot(PositionScaledOS.xy,1)) + cTimer.x)`;
  `sparkleGrid = AbsPow(|frac(PositionScaledOS.xz*2.0/gridSparkleFrequency)*2 - 1|, (3*gridSparkleFrequency)^2)`;
  `sparkle = sparkleGrid * grid.xz * AbsPow(gridIntensity, 10)`;
  `rgb += ghostColor.rgb * 500 * gridSparkleBrightness * dot(sparkle, (1,1))`.
  `GetCloudNoise(p) = (sin(cTimer.x + p.x*2.00)*0.5+0.5) * (sin(cTimer.x + p.y*1.17)*0.5+0.5)`
  (`ghost.fx` lines 106-112). The BluePrint techniques use neither the grid nor the cloud rim noise; they use
  `psDiffuse` + `psGhostLines` (cloud noise on lines only). *Viewer:* `rust/app/src/planned.rs` show exists; grid and
  outlines are not drawn there (old note line 616-620 stands). *Finds again:* `ghost.fx` technique blocks
  `BluePrintBody`/`BluePrintLines`, `psGhostSolid` `addGrid`, `GetCloudNoise`, `GhostFlash` in `functions.fxh`.
- **Building-site deform in `vsGhost` (`VS_GHOST_CONSTRUCT_DEFORM`, used by `GhostConstructionSolid` and
  `BluePrintConstruction`; PROVEN shipped source `ghost.fx` `ConstructionDeform` + `TriangleWave` in
  `functions.fxh` today):** after transforming the vertex to world space, if `flags & 1`:
  - `extents = cGhostParam1[i].xyz`; `rawGradient = saturate((positionWS.y - cGhostParam2[i].w) /
    (extents.y * 1.8))` (0 at the base, 1 near the top);
  - only if `positionWS.y > cGhostParam2[i].w` (above object Y):
    `time = saturate(GetGhostTime(i) * 2.0)`, `strength = 0.25 + max(max(extents.x, extents.z), extents.y) * 0.25`,
    `TriangleWave(x) = abs(frac(x - 0.5) * 2 - 1)` (in `functions.fxh`, both games),
    `positionWS.y -= AbsPow(TriangleWave(time), 2.0) * 0.4 * strength * rawGradient`.
  - So the building being built wobbles downward in Y (only the part above the object base, less at the base): depth of
    the dip = `TriangleWave(saturate(2*t))^2 * 0.4 * strength * rawGradient`; `TriangleWave` is 0 at `time=0` and
    `time=1`, 1 at `time=0.5`, hence the dip is largest (`0.4 * strength * rawGradient`) at `t = 0.25` and zero for
    `t >= 0.5` (the vertex returns smoothly). No XZ wobble (commented out in source). This is the "sinking" look of a
    site/plan construction; `ghostTime` is 0..1.
- **Tests in the exe that pick these techniques (confirmed):** kind->technique list `0x141d8c5e0` (480 B) switch on
  `arg4` 0..17 (raw `short` shows branches 0,1,3..17; 2 no techniques; branch 15/16 = BluePrint pairs per old note);
  pass order `0x141e3b140` calls `0x141e3b250` for technique ids 15,6,0,1,7,5,8,9,10,12,11,16,17,18,20,22,21,23,24
  (raw, 19 calls, confirmed old list). *What:* the exe fills per-pass sorted lists of ghost instances by technique.
- **Colour word link (resolved 2026-12-28, job 110a):** the colour word in `param3.x` comes from `node+0xac` read at
  `0x141e3bb3b` and stored at `0x141e3c0fa`; `node+0xac` is copied by the model draw node `0x141caa610` from the state
  record's ghost colour `state+0x2C` (`0x141caae...`; `i[arg1+0xac] = ...`), so the record colour `+0x2C` IS the source —
  old lead `record+0x2C` confirmed.
- **UNKNOWN (b):** whether the compiled `.fxo` of BluePrintBody differs from the shipped source (source has no RGB tint);
  meaning of `1/lineWidth` exponent form in `psGhostSolid`'s `grid` is copied as written.

#### Job 110 (Anno 1800), own pieces (a) and (c): flags/state of blueprint and placing ghost, and the building site (2026-12-28; subagent 110A + own raw checks)

confirmed 2026-12-28 by `checks`, read again in today's exe: the usual state 0x47 (0x140c0d073); blueprint = (bit 5 or automatic) and
not bit 6 (0x1408c4b22), then 0x66 in place of 0x47 (0x1408c4b33); the state 66 of 0x14026faf0; bit 1 of +0x29 (0x140c1d106); the
effect of a site: 600 ms usual, the delay (0x14106a894), the dust, the long one when a side is at least 1.3 times the other
(0x141cc43e1 to 0x141cc4598); the pulse of 750 ms while one places (0x140b34059).
WRONG, 2026-12-28: `b[comp+0x28]&0x80` is no third way to the blueprint's look. 0x1410665ff sets the bits 0x80040000 there, not bit 19,
and leaves by 0x14106663e or 0x141066648 to 0x1410667c3, past 0x141066782: the colours are those of the component's own block. Only
state bit 5 and bit 1 of +0x29 lead to 0x14106672b.
WRONG, 2026-12-28: the delay is not `obj+0x44` but +0x44 of the Mesh property itself (arg1 of 0x14106a7b0), times 45.
NOT read again: the monuments, the sequences while building, the modules' build command.

##### (a) What marks a blueprint and a placing ghost, and who sets it

- **Game-object state word: `CGameObject +0x58` "StateBits" (32-bit).** `Create 0x140c0cfe0` stores arg10 at
  `0x140c0d0fe`; default **`mov dword [arg1+58h],71`** at `0x140c0d073` (`0x47` = bits 0,1,2,6). **Bit 5 (`0x20`) =
  Blueprint.** `ChangeState 0x140c13f10`: `cmp dword [rcx+58h],edx / je` at `0x140c13f3a..3d`; `mov [rdi+58h],r15d` at
  `0x140c13f94`; `test sil,20h` at `0x140c14253` and `test byte [rdi+58h],20h` at `0x140c1425d`; when bit 5 goes from
  old to new it builds `BlueprintStateChangedEvent` (`0x14510cfc8`; `lea rdx` bytes `48 8D 15 91 8C 4F 04` at `0x140c14330`,
  length 0x1A at `0x140c1432a`) and publishes it; same event on create with bit 5 (`0x140c0d6f8`, `0x140c0d8d9`) and
  destroy with bit 5 (`0x140c14e93`). Normal state **71 (0x47)**, blueprint **102 (0x66 = Visible+BPP+Blueprint+
  AllowSelectable; bit 5 set, bit 0 clear vs 71).** Persistence: island/object serializer `0x140c102a0` reads/writes tag
  `"StateBits"` (`0x14510d110`) to/from `+0x58` (`0x140c110a3`, `0x140c110d7`; default `71` passed to Create at
  `0x140c111bb`); save-record serializer `0x141a051e0` also writes `"BlueprintState"` u16 (`0x145134bd8`, record `+0xc`).
  Inherited on remake/copy/upgrade: `0x14026d190` reads old `+0x58` at `0x14026d4eb`, calls `0x14088ae60` at `0x14026d54c`
  with `102` if bit5 else `71`, and syncs work-area member byte at `0x14026d6cb..d7`. *Meaning:* every object carries
  StateBits; bit 5 marks a written plan (blueprint). *Viewer:* not used (Rust reads none of StateBits; `rust/files/src/plans.rs`
  only colours/durations; `planned.rs` own looks). *Finds again:* strings `"StateBits"`, `"BlueprintState"`,
  `"BlueprintStateChangedEvent"`; bytes above.
- **Who decides a blueprint: `CObjectCommandManager::BuildGameObject 0x1408c3e30` (5816 B)** (arg8 build flags):
  1. explicit blueprint = bit 5: `t5 = (arg8>>5)&1` at `0x1408c4331` (bytes `8B F8 8B C6 C1 E8 05 24 01 89 85 C0 06 00
     00` at `0x1408c4328`);
  2. skip cost check if `arg8 & 4` (`0x1408c4338 test r15b,4 jne`) or `arg8 & 8` (`0x1408c4984 test r15b,8`);
  3. otherwise pay `CBuildCost::Pay 0x140b22a60` at `0x1408c4ace`; if cannot pay: `test r15b,40h` at `0x1408c4a30` bytes
     `41 F6 C7 40 75 19`: bit6 clear -> `0x1402ba940(..., "auto blueprint"@0x1450df888)` at `0x1408c4a42`, `mov sil,1` at
     `0x1408c4a47` and jump `0x1408c4b22`; bit6 set -> log `"cannot afford in area {}"@0x1450df898` and fail;
  4. final **`blueprint = (bit5 | auto) & ~bit6`** at `0x1408c4b22..2d` (`eax=flags>>6; not al; and sil,al`);
  5. state choice at `0x1408c4b33..3d`: bytes `BB 47 00 00 00 B8 66 00 00 00 0F 45 D8` (`ebx=0x47`, `eax=0x66`,
     `cmovne ebx,eax`), then `0x14088ae60(..., ebx, 0)` at `0x1408c4b9f` creates 102 (blueprint) or 71; fires
     `rdgs::events::BlueprintBuiltEvent` (`0x1450df8b8`) at `0x1408c4cf4` (`0x14004f350(&s_6e0, ..., 33)`).
  Modules: module build command `0x140b30390` (called from `0x140b2d460`, `0x140b2e770`, `0x140b34ef0`,
  `0x140b47cb0`): if `u8(v1)==0` adds blueprint to placement state (`40 84 FF 75 1A 41 83 CF 20 BA 0E 00 00 00 49 8B CE`
  at `0x140b304f3..508`); v1 = byte `CBuildModeManager+0x74` (`0x140871260` ctor vtable `0x1450ec050`, byte init 0 at
  `0x1408712ee`, zeroed by setter `0x140872400` at `0x1408726f0`) else `0x140783ab0(session, assetGuid)`.
- **Placing ghost / build-mode object:** `0x14026faf0` (called from `0x14026f870` at `0x14026fa5a/fa8b` and from
  `0x140b0bc80` "CreateInitialKontor" at `0x140b0c261/c288`) creates an object with **state 66 (`0x42` = bits 1,6; bit0
  and bit5 clear)** via `0x14088ae60(..., 66, 0)` at `0x14026fcd2`, puts it on area list `q[arg1+0x48]+0x50`, updates
  trees `0x14026c340`, calls `0x140c1d0c0(obj,1)` at `0x14026fd15` forcing blueprint look. Exact build-mode role besides
  state 66 + forced look: UNKNOWN.
- **Renderer side (`CPropertyMesh` flags `comp+0x28..0x2b`, reader `CPropertyMesh::UpdateState 0x1410664a0`, called from
  `0x141066000`, `0x1410663d0`, `0x141064bc0`, `0x140daae30`):** outputs mask `arg2`, main colour `arg3`, ghost colour
  `arg4`. Blueprint branch (bit 19 = `0x80000`) triggered by **any of**: owner `+0x58` bit5 (`0x141066651..5a: mov ecx,[rax+58h];
  shr ecx,5; test cl,1; jne 0x14106672b`), `b[comp+0x29]&2` (`0x141066660 test byte [rbp+29h],2`), or `b[comp+0x28]&0x80`
  (`0x1410665f9..605 or ecx,80040000h`). Colour formula: `0x1400ea2a0()` Building -> region `0x140894470` -> entry
  `0x142368600`; `idx = i16(w[entry+0x18])*3`; console `i[0x140401a70()+0x10]==1` -> `i[ColorConfig+idx*4+0x2E8]` else
  `+0x2E4` (ColorConfig asset 140577 via `0x142019b90`); stored `arg4` (-> state `+0x2C`) and alpha `colour>>24`; then
  **`or dword ptr [r14],80000h` at `0x141066782` bytes `41 81 0E 00 00 08 00`** (raw colour loads `0x141066761` console /
  `0x14106676b` normal). Colour shipped: templates.xml line 9540 Meta BlueprintColor `1713274088 = 0x661E7CE8`;
  assets.xml line 743285 asset 140577 Arctic `-937526040 = 0xC81E7CE8`. If colour block `q[comp+0x18]` exists and
  `b[comp+0x2b]&1` and `i[block+0x30]!=0`, that colour overrides and mask gets bit31 (`0x141066798..7bc`).
  **Setter of `comp+0x29 bit1`: `0x140c1d0c0(obj, arg2, arg3)` (128 B)** — raw `0x140c1d0e6..106`: if
  `((b[comp+0x29]>>1)&1) != arg2` writes `b[comp+0x29] = (b & ~2) | (arg2<<1)`, calls `0x141066000(comp,1)` (render
  commands 0x4F/0x52/0x55 at `0x141066173/18d/1a4`), also sets WorkAreaPath (387) byte `+0x10 = arg2` at `0x140c1d12d`
  and calls `0x140de3a00 -> 0x14f6266b0`. Two callers only: **`0x140b33f90`** (build-mode preview tint: called from
  `0x140b30b00` at `0x140b30b2c/0x140b30d24`; calls `0x140c1d0c0` at `0x140b34010`; sets `comp+0x2a bit3 = (arg3==0)` at
  `0x140b3408d` -> mask `0x1000000`; pulse colour formula `f4 = sin(((time() % 750)/750 - 0.5) * 6.28318548)` at
  `0x140b34059`, 750 at `0x14550def8`, 2pi `0x14550dc44`; cases arg3: 0 RED `(1,0.25,0.25,1)` at `0x140b340e8` const
  `0x14550f460`; 1 `r=g=b=0.75-(f4+1)*0.25, a=1` at `0x140b340f6..d5`; 2 `(1, 0.75-(f4+1)*0.25, same, 1)` at
  `0x140b340b9..d5`; 3 `(1, 0.4+(f4+1)*0.1, same, 1)` at `0x140b3410d..2e`; 5 GREEN `(0.8,1,0.8,1)` at `0x140b34130`
  const `0x14550f580`; 4 owner vt3(381) + `0x1468bcf20` at `0x140b34152..78`; packed to AARRGGBB by `0x141067530(comp,
  &colour)` at `0x140b3414b` into colour block `+0x38` (`0x1410675cd`), reset by `0x1410675f0(comp, arg3)` at `0x140b3417b`)
  and `0x14026faf0` (state-66 object). Other flags read by `0x1410664a0`: `comp+0x28 bit4` hover (`0x140b2a630`
  slot24 sets/clears at `0x140b2a753/803`, `0x140b2adbc..ae1b`; `0x140b47970` sets/clears at `0x140b479fa`) -> colour
  `0x80808080`, mask `0x80000000`; `comp+0x29 bit2` asset IgnoreDamageDesaturation -> mask `0x8000`; `comp+0x29 bit5` ->
  mask `0x400` + region colour `ColorConfig+idx*4+0xd4`; owner `+0x58 bit3` -> mask `0x20000`; colour block `+0x38` ->
  bit31+colour, `+0x3c` -> 0x200, `+0x40` -> 0x1000 (`0x141066817..8d2`). *Viewer:* none used; own approximations in
  `planned.rs`.
- **UseGhostMode (build-mode feature fading existing buildings, separate):** asset 142880 "BuildmodeFeature", shipped
  `Default;Street;Move;Tree`; reader `0x142082240` stores bitmask per build mode at feature `+0x34..`, plus
  `MinimumAlpha +0x28`, `CheckRadius +0x2c`, `FadeDurationInMs +0x30`, `RemoveToolCanRemoveTrees +0x38`, `MultiMove +0x3c`,
  `IgnoreBuildCosts +0x44`, `MaxHarbourAreaRenderCount +0x48`, `MultiPlaceGridRadiusMultiplier +0x4c`,
  `MaxCosmeticModuleCount +0x50`; factory slot 55 `0x140872c80` (thunk `0x140872c40`) tests bit arg4 of `+0x34` at
  `0x140872fa6..3075` and creates helper `0x140b41d80` (224 B, vtable `0x145106630`) stored manager `+0x58`; helper reads
  fields `0x140b41efb..f26`; teardown/update `0x140b41fe0` from `0x140871f40`: skips owner+0x58 bit3 or Building
  `+0x149 FadeOutInGhostMode == 0` (`0x140b420d6`), checks `(comp+0x28&5)==5`, bit4 clear, alpha 255
  (`0x140b42318..2b`), queues fades; final write `comp+0x28 |= 4`, `comp+0x2e = -1/alpha`, `0x141066000`
  (`0x140b4266f..7c`). Shipped `FadeOutInGhostMode` (Building): 9 uses, assets 601888..601898 `residence_tier04`.
  Fade curve/thresholds UNKNOWN.
- **Kind reaches the ghost techniques (`0x141caa610`, model draw node vtable `0x1451ee630` slot 11):** copies state
  record to node: `d[node+0x70]=d[state]`, `i[node+0x78]=i[state+8]`, `i[node+0x8c]=i[state+0x1c]`,
  **`i[node+0xac]=i[state+0x2c]`** (ghost colour2; colour link above), `i[node+0x90]=i[state+0x38]`,
  `i[node+0x94]=i[state+0x30]`, `v[node+0x7c]=v[state+0xc]`. Kind is low 5 bits of `node+0x58` (entry `0x141caa620`
  `& 0xfffffff2 | 0x12`, normal draw bit0). No running state (`state+0x3c & 1 == 0`): bit31 -> kind 0; bit19 -> kind 15
  (`0x141caaf20..24`); bit18 -> kind 13; bits 8..14 -> kinds 3..10; else kind 18 + normal draw. With running state
  (`state+0x3c |= 1`, record in node list at node+0x30; `t = 0x141c9bdf0(clock, start(+0x1c), length(+0x2c))` at
  `0x141caa937`): switch on record type `b[record+0x18]`: **type 2 (being built): plan bit19 -> kind 16**
  (`0x141caaee9: node+0x58 & ~0xf | 0x10`), **non-plan -> kind 1 with `node+0xac = -1`** (`0x141caaef4..f01`);
  **type 3:** plan kind 15 with ghost alpha `(t7.alpha/255)*(1-t)*255` (`0x141caae1a..70`), non-plan normal draw alpha
  `(1-t)`; **type 4** kind 10; **type 6 (ChangeGUID/upgrade)** kind 14 (`0x141caa971..975: &~0x11|0xe`); **type 5**
  rotate/transform kinds 11/12; types 7/8 colour overlay in `0x141cc4a90`. Alpha fold: plan colour alpha multiplied at
  `0x141caad27..68`. Added to draw list if `b[node+0x54]&1` or low5 != 0 (`0x141cab29a..2d9`). *Meaning:* picks ghost kind
  and colour per frame; *viewer:* not used.
- **Kind -> technique pairs (`0x141d8c5e0`, called from `0x141d8bff0` per model node `0x141cab300`, append `0x141d8c7c0`):**
  0->{0,1}; 1->{2,3} (`0x141d8c636..63f`); 2->none; 3->{5}; 4->{8}; 5->{9}; 6->{10}; 7->{11}; 8->{12}; 9->{6}; 10->{7};
  11->{13,14}; 12->{15,14}; 13->{16,17}; 14->{18,19} (`0x141d8c704..70d`); 15->{20,22} (`0x141d8c720..729`);
  16->{21,23} (`0x141d8c73c..745`); 17->{24}; >17 none. (**Technique 4 GhostConstructionLines is never selected.**)
  Technique order in shipped `ghost.fx`: 0 GhostSolid, 1 GhostLines, 2 GhostConstructionSolid, 3 GhostConstructionShadow,
  4 GhostConstructionLines, 5 GhostOutline, 6 GhostLocked, 7 GhostUnlock, 8 GhostSimpleOutline, 9 GhostQuestOutline,
  10 GhostCoSelectOutline, 11 GhostHoverOutline, 12 GhostUnderwaterOutline, 13 GhostCollapse, 14 GhostCollapseShadow,
  15 GhostCollapseOutlined, 16 GhostHolographic, 17 GhostHolographicLines, 18 GhostUpgrade, 19 GhostUpgradeShadow,
  20 BluePrintBody, 21 BluePrintConstruction, 22 BluePrintLines, 23 BluePrintLinesConstruction, 24 GhostUpgradeable.
- **Frame passes/order:** **#20 Ghost Shadows** `0x141c39480` (callback `0x141c38c64`) draws techniques 14,3,19
  (`0x141c39494..b3`); **#39 Opaque Ghost Effects** `0x141c39640` (`0x141c38ee3`) draws 13,2 (`0x141c39654..66`);
  **#57 Ghost Transparent** `0x141c397b0 -> 0x141e3b140` draws 15,6,0,1,7,5,8,9,10,12,11,16,17,18,20,22,21,23,24 (raw
  `0x141e3b140` list); dispatcher `0x141e3b250`, draw buckets `0x141e3b350`, `0x141e3bad0` writes `cbGhost` from node
  values (`node+0xac` read at `0x141e3bb3b` -> `cGhostParam3.x` at `0x141e3c0fa`). *Meaning:* per-pass technique order and
  buckets; *viewer:* own look stages in `planned.rs`, no engine pass order.

##### (c) What a building site shows while it is built (models, sequence, order)

- **Ordinary building: own model only, no scaffold asset.** `0x14106a8c0` starts timed visual state type 2 and
  optional effects; no separate site model/asset is spawned. Start `0x14106a8c0(meshProperty, &centerDelta, delayMs,
  useMoveDuration)` (1042 B; called from `0x14106a7b0` at `0x14106a894` and `0x14026d190` at `0x14026d66d`):
  1. early return if `vt3(381)` = DistributionCenterMarker present (`0x14106a8f0`); resolve asset Mesh record
     `0x14200f490(q[obj+0x18])` (`0x14106a916..921`); **duration** = `q[Mesh+0x30]` (`MoveEffectDuration`) if arg4 !=0
     else `q[Mesh+0x20]` (**ConstructionEffectDuration**) at `0x14106a926..92e`. Mesh record offsets from reader
     `0x1422b25a0`: `+0x20 ConstructionEffectDuration` (0x1422b2980, default 600 ms), `+0x28 DeconstructionEffectDuration`
     (default 3000), `+0x30 MoveEffectDuration`, `+0x38 ChangeGUIDEffectDuration` (default 850), `+0x40
     ConstructionEffectCfg` (`0x1422b29f4`), `+0x48 ConstructionEffectScale` (default 1), `+0x4c ForbidCollapseEffect`,
     `+0x4d IgnoreDamageDesaturation`, `+0x50 GridHighlightEffect`, `+0x51 HeatEffect`, `+0x52 SetCompanyLogo`,
     `+0x53 UnderwaterOutlineIfOwnedOrAllianceMember`, `+0x54 IsVisibleInTemplateMapImage`, `+0x55 SkyDayListener`.
  2. gates: `i[mesh+0x10] != -1`; Building exists and `b[0x1400ea2a0()+0x49] != 0` (`0x14106a942..94b`); skip if
     `vt3(315)` (property 0x13B Attackable) `b[+0x3c] & 4` (`0x14106a98e F6 40 3C 04`); skip if duration == 0
     (`0x14106a993`).
  3. calls **`0x141c59870(session q[0x1462d6d58], u16(region), objectId, type=2, &payload(center x,y,z), duration,
     delay=arg3, colour=0xffffffff)` at `0x14106aa07`** (raw `41 B1 02` at `0x14106a9d9`, `[rsp+38h]=0xFFFFFFFF` at
     `0x14106a9dc`, delay `[rsp+30h]` at `0x14106a9f4`, duration `[rsp+28h]` at `0x14106a9f9`).
  4. **blueprints skip Cfg/grid** via `0x14106aa18: ((i[owner+0x58]>>5)&1)!=0 goto end` (state type 2 itself still
     starts for blueprints).
  5. optional `ConstructionEffectCfg` (Mesh `+0x40` non-null, `w[cfg]!=0`) spawns visual object
     `0x141c58910(session, region, q[Mesh+0x40], payload, ..., scale f[Mesh+0x48], ...)` at `0x14106ab3a`; **0 shipped
     assets set ConstructionEffectCfg**; `ConstructionEffectScale` only asset 132540 "Docklands_Orna_Barge" = 0.
  6. optional grid highlight `b[Mesh+0x50]` -> `0x14106ab43..acab` uses vt3(274) and spawns grid effect with
     `max(dx,dz)*2.5` (`2.5` at `0x14550dad0`); shipped only asset 113762 "FishShoal Kraken" sets 1 (no building).
  - Wrapper `0x14106a7b0(meshProperty, arg2)` computes payload from object rotation `f[obj+0x4c] - 1.57079637`
    (`0x14106a82e..85c`), **delay = `int(f[obj+0x44] * 45)`** (`0x14106a862..867`, 45 at `0x14550dd84`), passes arg2 as
    useMoveDuration; callers `0x14088c330` at `0x14088c500`, `0x140b0ae40` at `0x140b0b13d`, `0x140c1cd60` at
    `0x140c1cdcc`, `0x140cb8690` at `0x140cb8bee` (all arg2=0), `0x1410642c0` at `0x141064490` (arg2=1 MoveEffectDuration
    after clearing `i[arg1+0x44]=0`).
  - ChangeGUID/upgrade effect `0x14106ace0(meshProperty)` (called from `0x1410642c0` at `0x141064601`, `0x141090dd0`
    at `0x141090e96`, `0x1414fe800` at `0x1414fead0`): reads `q[Mesh+0x38] ChangeGUIDEffectDuration` via `0x14200f490`
    (`0x14106acff..ad07`), delay `int(f[obj+0x44]*30)` (30 at `0x14550dd38`), calls `0x141c59870(..., type=6, &payload,
    duration, delay, 0xffffffff)` at `0x14106adeb`.
  - Type 3 callers: `0x140cb1780` (from `0x140da83d0`, `0x141ae1c00`) calls `0x141c59870(..., type=3, &payload, 1000,
    0, 0xffffffff)` with hardcoded **1000 ms** (`0x140cb182b`); consumer of Mesh `+0x28 DeconstructionEffectDuration`
    not found today (UNKNOWN).
- **Record maker/update:** `0x141c59870` (279 B) sends direct via vt6/7/8 if `q[renderMgr+0x70]+playerId*8` has object
  (`0x141c59893..935`), else `0x141c60e70` at `0x141c5997c`; `0x141c60e70` bounds-checks object index in render manager
  list `q[arg1+0x178]`, checks flags byte bit 0x20 clear and low5 == 0 (`0x141c60eb2..bc`), skip `b[t3+0x70]&0x10`, if
  `b[t3+0x48]&1` calls **`0x141cc4080(t3, type, delay, &payload, duration, colour, t3+0x78, 0)` at `0x141c60f0f`**.
  `0x141cc4080` (1564 B): frees previous record in `obj+0x30` list (`0x141cc4105..12b`, one timed state per object);
  `duration = durationMs != 0 ? durationMs : i[type*4 + 0x1451f1838]` (`0x141cc413a..147`); takes 0x58-byte record from
  pool `q[0x1462bc7e8]+0x4470`, resets (`+0x18=9`, `+0x24=1.0f`, `+0x30=-1`, `+0x4c/+0x50=0x1f`), writes **type `+0x18`**
  (`0x141cc42a7`), **`start = clock + delayMs`** (`home_10 = i[clockObj+0x34] + arg3`, clock chain `0x1462bc7d0 -> +0x4d60
  -> +0x34`, stored `0x141cc42b1`), payload `+0x20/+0x28` (`0x141cc42bf/c7`), **duration `+0x2c`** (`0x141cc42ca`),
  colour `+0x30` (`0x141cc42d4`), transform/flags `+0x34..+0x44`, inserts at head of `obj+0x30` (`0x141cc42da..42e7`);
  recurses children `q[obj+0x18]` count `i[obj+0x20]` calling `0x141cc4080(child, ..., 1)` at `0x141cc4350`; **dust/smoke**
  (top only arg8==0): type 2 spawns feedback cfg `"data/graphics/effects/feedback/construct_dust_rect.cfg"`
  (`0x1451eb950`) if scale ratio test picks rect (`f[obj+0x10+0x68] >= f[obj+0x10+0x70]*1.29999995` or reverse), else
  `"data/graphics/effects/feedback/construct_dust.cfg"` (`0x1451eb8e0`) via `0x141e659b0` (`0x141cc4555..45ba`), scale
  `f[state+0x1c]*f[obj+0x10+0x74]`; type 5 spawns `"data/graphics/effects/feedback/collapse_smoke.cfg"` (`0x1451eb9e0`)
  at `0x141cc4628..464a`.
  Per-frame `0x141cbf770(obj,state)` (from `0x141ca61d0` at `0x141ca6500`) calls **`0x141cc4a90(obj, record, state)`** at
  `0x141cbf7ae`; `0x141cc4a90` marks `state+0x3c |= 1` (`0x141cc4aaf`), grace = 20000 ms for types 1,3,5,8 else 0
  (`0x141cc4ad1..ae2`), removes/frees expired (`start+length+grace < clock`, `0x141cc4af0..b4d`), per-type alpha/blend
  (types 0/1 alpha t or 1-t; types 2..5 copy record transform; 7/8 `w = t'^2` blend colour/alpha; type 6 only marks
  running) — formulas proven at `0x141cc4b6e..d05`. Progress formula `0x141c9bdf0`:
  `t = clamp((float(i[[[0x1462bc7d0]+0x4d60]+0x34] - i[start]) / float(i[length]), 0, 1)` (`0x141c9be24`, constant 1 at
  `0x14550d868`).
- **What is drawn while building:** normal building type 2 -> kind 1 (`node+0xac=0xFFFFFFFF`, normal draw bit clear) ->
  techniques 2+3: **GhostConstructionSolid** (`vsGhost(0,0,VS_GHOST_CONSTRUCT_DEFORM)` + `psDiffuseHighlight()`, state
  `sbAlphaNoCull`) and **GhostConstructionShadow** (`vsConstructionShadow` + `psConstructionShadow`, `sbShadow`, target
  `RTT_SHADOW`); the wobble/sink is `ConstructionDeform` in own (b). Blueprint type 2 -> kind 16 -> techniques 21+23:
  **BluePrintConstruction** (`VS_GHOST_CONSTRUCT_DEFORM` + `psDiffuse`, `sbGhostSolid`) and
  **BluePrintLinesConstruction** (`vsGhost(...CONSTRUCT_DEFORM)`, `gsGhostLines2(3.5)`, `psGhostLines(true,false,6.0,0.0,
  0.25)`, `sbGhostLines2`). Upgrade (type 6) -> kind 14 -> GhostUpgrade + GhostUpgradeShadow, duration
  ChangeGUIDEffectDuration default 850 ms. Order: object created state 71 (or 102 blueprint) -> `0x14106a8c0`/`0x14106a7b0`
  starts type-2 record (start clock+delay, length ConstructionEffectDuration) + dust effect -> per-frame
  `0x141cbf770 -> 0x141cc4a90` -> `0x141caa610` picks kind 1/16 -> `0x141d8c5e0` buckets -> pass #20 Ghost Shadows (3),
  #39 Opaque Ghost Effects (2), #57 Ghost Transparent (list incl. 21,23) -> record expires after length (type 2 grace 0)
  -> normal draw kind 18.
- **Sequence while building:** no construction sequence started by these paths. The building's own animation runs
  normally: Mesh `DefaultSequence` default **`idle01`** (`properties.xml` line 2314; GlobalBalancing asset 2001270
  `idle01 1000`, `work01 3000`, `work03 3002`, assets.xml line 740730); production buildings use FeedbackController
  `0x140d57080` work01 3000 if `Factory7+0x1F4 > 0` else idle01 1000 (job 106), so an idle/under-construction factory
  plays `idle01` (1000). *Viewer:* uses none; `rust/files/src/plans.rs` reads only BlueprintColor/ConstructionEffectDuration/
  ChangeGUIDEffectDuration; `planned.rs` own looks.
- **Monument sites (World's Fair etc.; shipped data + core exe):** 1800 CPropertyMonument (`PropertyMonument.cpp`,
  handlers `0x14108fdf0` Init, `0x141091670` OnProductionFinish, `0x141093730`, `0x141094790`, `0x141097060`):
  `MicrophaseCount` reader `0x1422cb670 -> +0x18`; `0x141091670` calls `OnProductionFinish 0x140d527a0` at `0x141091695`,
  increments `+0x238` FinishedMicrophases (`0x1410916aa`), compares `i[+0x238] < i[asset+0x18]` (`0x1410916ec`), sets
  InfoLayer icon 2001768 (`0x14109172b`), checks asset `+0xc0` (`0x14109174b`), at equal count builds/fires
  **`MonumentConstructionUpdateEvent` (`0x145145b88`) at `0x141091848`**. `0x141091b30` (580 B): remaining phases
  `t1 = i[asset+0x18] - i[+0x238]` (`0x141091b9f`); for each scheduled input `{product, amount}` (`+0x148`, stride 8)
  computes `v4 = (b[+0x130]==0 ? t1 : t1-1)`, `t4 = v4 * amount`, queries storage type 29 (`vt11` at `0x141091c33`),
  reserves via `vt13`/`vt23` (`0x141091bd3/c04`). `0x141091620` if `i[+0x238] < i[asset+0x18]` starts cycle
  `0x140d521e0` and calls `0x141091b30`. Shipped World's Fair chain: `1010489 "monument_01_00"` (`MicrophaseCount 30`,
  `UpgradeTarget 1010490`) -> `1010490 "monument_01_01"` (30, ->101336) -> `101336 "monument_01_02"` (30, ->1010491) ->
  `1010491 "monument_01_03"`; UI texts 163002 "Finish construction: [Selection Object Monument UpgradeTarget]", 163004
  "Start construction: …"; 38 assets carry MicrophaseCount 30/1/5 (Monument 16, ScenarioRuinEco 15, MonumentColony 5,
  ResearchCenter 2). Stage cfgs models/sequences and full monument event logic UNKNOWN in detail (subagent listed
  cfg counts: 01_00 3 MODEL/1 FILE/2 SEQ, 01_01 8/20/3 incl. `monument_crane_*`, `scaffold_01..03_lod0.rdm`, 01_02
  4/20/3, 01_03 2/30/3; SEQUENCES 1000/3000/0).
- **Old statements re-read:** old ghost doc lines 588-619 confirmed (technique list/order, kind->techniques, plan bit
  19 colour ColorConfig 140577, durations, line thresholds not re-read); note technique 4 `GhostConstructionLines` is
  never selected by kind map (new). Colour source `record+0x2C` confirmed. **UNKNOWN (a)/(c):** module build helper
  `0x140783ab0` and byte `CBuildModeManager+0x74`; writer of `comp+0x28 bit7`; names of `+0x58` bits other than bit5;
  case arg3==4 path `0x1468bcf20` and `0x14026faf0` build-mode role; UseGhostMode fade curve; consumer of
  `DeconstructionEffectDuration`/type-3 other sources; full CPropertyMonument event logic; fallback render-command packet
  in `0x141c60e70` (`0x141c60f22..`); meaning of Attackable `+0x3c bit2`; `0x14106a8c0 vt3(315)` is property 0x13B
  Attackable (not Powerplant).

## Which state block a model material draws with: water and the frame-cycle easel (job 34, 2026-12-26, PROVEN)

The pass object carries the render-state index at `+0x1280` (`dword`). The opaque Models pass sets 0, the transparent
model passes set 1; the pass draw helper reads it and hands it to `0x141cdd240` (`0x141f1e215` with `[rsi+0x1280]` and
`0x141f1e51a` with `[r13+0x1280]`), which passes it to the virtual draw call that selects the technique's state block:
- `0x141ed5760` (#33 "Models", opaque, pass 2): `xor edi,edi` at `0x141ed5788`, `mov dword ptr [rbx+1280h],edi` at
  `0x141ed578d` = **0**.
- `0x141ed5c60` (#47 "Transparent Models", pass 3): `mov dword ptr [rbx+1280h],1` at `0x141ed5c84` = **1**.
- `0x141ed5ab0` (#41 "Transparent Models before Water", pass 2): `mov dword ptr [rbx+1280h],1` at `0x141ed5ad4` = **1**.

Who sends a model material to which list is `0x141cab7b0` (vtable slot 4 of the drawn model materials, table
`0x1451ee600`; the material record's ShaderID is read at `0x141cab804` from `[rdx+0x40]` into `ecx`; the record's opacity
index is at `[rdx+0x78]`, its list of values at `[rdx+0x70]`, and its flag byte at `[rdx+0x7d]`). Before the ShaderID
switch it sends a material to the transparent path (`0x141cab88b`) when the object's alpha top nibble is not all set
(`[r9+0x54] & 0xF000 != 0xF000`, `0x141cab849..857`), or opacity is below 1 (`comiss xmm0,1` at `0x141cab859`), or bit 0
of `[rdx+0x7D]` is set (`0x141cab85e`). The ShaderID switch then tests the bitmask `0x00C0C4` (`mov eax,0C0C4h; bt
eax,ecx; jb 0x141cab88b`, `0x141cab864..871`): bits **2, 6, 7, 14, 15** go straight to the transparent path. That path
returns **8**, or **0x28** when bit `0x1000` of the object's `[r9+0x48]` is set (`0x141cab88b..a8`), i.e. the
transparent model lists (state index 1). ShaderIDs 4/5 become `0x40`/`0xC0` (cut-out), 6 becomes 4 (before water), 9,
7, 0xE, 0xF, 0x10 keep the value chosen above (`0x141cab8b1..90c`); all others take the normal path `0x141cab873`
(value 1, or 0x11 with bit `0x1000` of the object; Models, state index 0).

Applied to the 219 materials of 1800 that the viewer's `files/src/material.rs` treats as always mixed:
- **`model_water.fx`, ShaderID 7, 217 materials:** bit 7 of `0xC0C4` is set, so every one of them goes to the
  transparent list unconditionally, without reading `ALPHA_BLEND_ENABLED`, opacity or alpha; the transparent pass gives
  state block **1** (`sbModelWaterAlpha`: `ZWriteEnable = TRUE`, `ZFunc = LESS_EQUAL`, `PREMULT_ALPHA_BLEND_STATES`,
  `model_water.fx:746..756`, `Default` pass binds `SetStateBlock(sbModel,0); SetStateBlock(sbModelWaterAlpha,1)` at
  `model_water.fx:790..791`). Always mixed in the game too — but because of the ShaderID, not because of a material key.
- **`model_frame_cycle.fx`, ShaderID 9, 2 materials** (both in `painter_with_easel_ap.cfg` / `painter_with_easel_ap_b_w.cfg`,
  `cOpacity 1.0`, no `ALPHA_BLEND_ENABLED`): bit 9 of `0xC0C4` is **clear**, so they take the normal path and are drawn
  with state block **0** (opaque Models pass, `sbModel` = no blending; `model_frame_cycle.fx:280..282`, Default pass
  `SetStateBlock(sbModel,0); SetStateBlock(sbModelAlpha,1)` at `model_frame_cycle.fx:316..317`) unless the object's
  alpha falls below 15/15, the material's opacity is below 1, or bit 0 of `[rdx+0x7D]` is set; only then state 1
  (`sbModelAlpha`: `ZWriteEnable = FALSE`, `PREMULT_ALPHA_BLEND_STATES`, `model_frame_cycle.fx:289..294`). So
  "frame_cycle is always mixed" is not the game's rule: the easel is opaque in the Models pass.
- **`ALPHA_BLEND_ENABLED` is not the selector, because it is never read (corrected 2026-12-27, PROVEN).** `0x141ca9ff0` asks for the
  key (`0x1451eac80`) and writes bit 0 of `[rdi+0x65]` (`0x141caa17f`). That byte IS the flag `+0x7D` that the classifier tests
  (the block begins at `+0x18` of the material: constructor `0x141ca8410`, table `0x1451ee518`); an earlier text said that nobody reads it.
  But values are looked up by name (`0x141ecca20`) in a block that is made from the effect of the ShaderID (`0x141ca8e70` ->
  `0x141ca86b0` -> `0x141e7ba20`, filled by `0x141ec99b0`): **a field that the effect does not declare counts for nothing.** The effects
  declare this one only under `MODEL_ALPHA_BLEND_AVAILABLE` (`model_materials.fxh:99..107`), which no shipped effect defines. So
  the 5,774 shipped lines (5,771 zeros, 3 ones) change nothing. The same holds for `cOpacity` where `DISABLE_MODEL_OPACITY` is defined.
  Viewer row to correct: `files/material.rs` should not treat ShaderID 9 (`model_frame_cycle.fx`) as always mixed; water
  (ShaderID 7) is always mixed by the game's classifier, but the effect name list is a stand-in for that rule.

- **Which fields of a file count at all (PROVEN, 2026-12-27).** The reader of a material (`0x141ca8e70`) makes the block from the effect that the owner
  gives for the ShaderID (`0x141ca86b0`: slot 21 of the owner's object, then `0x141e7ba20`), and `0x141ec99b0` goes over the entries of that block
  and asks the file for each by its name. So the file is never asked for anything else. A DECAL differs only in the owner's table (`0x1451ef338`).
  The materials of a `.prp` go the same way (`0x141f05280` -> `0x141f06ef0` -> `0x141e7ba20`, then `0x141ec99b0`).
  Counted over the 7,927 `.cfg` with the switches of the shipped sources, fields that our program read and the game does not: model_pbr `cOpacity`,
  `cAlphaRef`, `cGlossinessFactor` in 1,177 materials (`cOpacity` below 1 in ten: the glass plates), model_water `cOpacity`, `cEmissiveColor` in 5,
  model_decal and model_icon `cAlphaRef`, `cGlossinessFactor`, decal_terrain `cOpacity` (0 in the ring decals of `quay_system_01`, which we therefore
  did not draw). Rule in Rust: `Fields::counts` in `files/src/templates.rs`, in the project.
  Anno 117: see `docs/shared/engine/shaders-117-1800.md`, "Fields that a material carries for nothing".

## Which sides of a material are drawn (Claude, 2026-12-27, PROVEN)

- **A state that names no `CullMode` hides the back.** `SetupRenderState` `0x141d4c330` begins with the defaults at `0x145f248a0`; the one for CullMode,
  `0x145f248b4`, is `0x1F` (loaded at `0x141d4c335`). `0x141ce2c30` gives this number to "CCW" (name `0x1451ed950` at `0x141ce3f8f`, number at `0x141ce3fae`;
  "CW" is `0x1E`, "NONE" `0x20`), and the table `0x1451f39a0` makes 3 of it, D3D12_CULL_MODE_BACK. The front is clockwise on the screen.
- **In the picture** (every technique that draws into RTT_DEFAULT or RTT_NORMALS, all shipped effects followed as a compiler reads them): the back is hidden.
  Both sides are drawn of `cloth.fx`, always, and of a material with `DOUBLE_SIDED` 1 in `model_vertex_anim.fx`, `prop_grass.fx`, `prop_pebble.fx` and
  `prop_plant.fx`. `model_pbr.fx` of this game does not know the word. So glass, water, decals and streets show their front alone.
  `model_volume_cutout.fx`, which only cuts, has no single answer.
- **In the map of the sun's shadow** (RTT_SHADOW): the back is hidden too, so what looks away from the sun casts no shadow. Exceptions: `cloth.fx` (`:1018`), and with
  `DOUBLE_SIDED` the vertex animations, pebbles and plants (`sbModelShadow`, `model_footer.fxh:452`, `CullMode = MODEL_CULL_MODE`; the exe does not have that word).
- **Viewer:** `rust/files/src/sides.rs` reads the number and its name from the exe and follows the sources when the program starts (`Shaders::fronts`), instead of a typed
  list. "Walls seen from inside" (on by default) shows both sides of everything in the picture all the same. `--still backs` lets all cast with both sides.

## Texture sampler states: the static samplers of CShaderManager12 (job 43, 2026-12-27, 1800)

All addresses are the installed Anno 1800 exe (`Bin/Win64/Anno1800.exe`) and the shipped shader sources/effects. They are PROVEN unless marked.

### 1. What the shipped data declares (13 static samplers, s0..s12)

`data/shaders/include/constants.fxh:342..373` declares all global samplers as `samplerstateblock ... : register(sN)`:
- `data/shaders/include/defines.fxh:236..243`: `DEFINESAMPLER(SamplerName, MinMagMipFilter, AddressUVW, CompareFunc, RegisterSlot)` expands to
  `samplerstateblock SamplerName : register(RegisterSlot) { Filter = MinMagMipFilter; Address = AddressUVW; MaxAnisotropy = MAX_ANISOTROPY; ComparisonFunc = CompareFunc; };`
  (`MAX_ANISOTROPY 8` at `defines.fxh:37..38`).
- `constants.fxh:350..362`: eleven `DEFINESAMPLER`s at s0..s11 (see table) and `cLSAOSampler` at `constants.fxh:365..373`, a hand-written block at **s12**:
  `Filter = LINEAR; AddressU = WRAP; AddressV = WRAP; AddressW = BORDER; BorderColor = TRANSPARENT_BLACK; ComparisonFunc = NEVER;` (no MaxAnisotropy line).
- Only these two files use `samplerstateblock` / `register(s` (grep over all 89 `.fx` and 67 `.fxh` shipped files); no effect declares a custom sampler. The comment at
  `constants.fxh:342..348` says they are DX12 static samplers in the root signatures, globally fixed to s0..s15; custom samplers in shaders are forbidden.

Shipped `.fxo` files (`data/shaders/cache/<hash>.fxo`, 56,832 files) carry `EffectFile/SamplerStateBlocks/*`:
`anno_bench tags` on `1322b0ad..._841c580b..._8600c8cb....fxo` (882,408 B) shows 13 blocks, each `{Name, GlobalBinding{TableIndex,TableOffset}, States/*{Type,Value}}`.
Parsed across 190 sampled `.fxo` (every 300th by size): all 181 that have non-empty `SamplerStateBlocks` contain **all 13 blocks, identical**, `TableIndex=0`,
`TableOffset=0..12`; 9 have no blocks. (Per-file FileDB type ids of the attributes vary, e.g. state type `0x8004` in one file and `0x8005` in another; the
`(u32 Type, u32 Value)` payload layout is the same.)

### 2. How the exe reads, finalizes and stores them

- **Effect layout and read:** `CEffectFile12::Serialize` `0x141cdd660` calls the `SamplerStateBlocks` list reader `0x141cfb270` at `0x141cdda33` with destination
  `effect + 0x40` (vector of sampler pointers). Tag string `SamplerStateBlocks` is `0x1451ec3d8` (`0x141cfb2b5`, `0x141cfb3a7`). The list reader uses the adapter
  table `0x145209318` and creates each element through factory slot 19 `0x141d59b60` (allocation 0x88 B, vtable `0x1451f3970`, base singleton `0x1462bc728`
  vtable slot 19). Per-element parser is vtable slot 4 `0x141e2c8a0` (called at `0x141cfb32e`):
  - `Name` tag (`0x145050348`) -> string at element `+0x08`;
  - `GlobalBinding` tag (`0x1451ebcd8`) via `0x141cf22b0` -> `0x141d046a0` reads `TableIndex` (`0x145209af8`) into byte `+0x40`, `TableOffset` (`0x145209800`)
    into byte `+0x41`, `RangeIndex` into `+0x42`, `RangeOffset` into `+0x43` (`0x141d046bd`, `0x141d046d3`);
  - `States` tag (`0x1450c9430`) via `0x141f11570` (`0x141f1158f`, `0x141f115a9`) -> vector of 8-byte `{u32 Type, u32 Value}` at element `+0x28` (element reader `0x141f31db0`).
- **Finalize `0x141d4dc50`** (element vtable `0x1451f3970` slot 2, pointer `0x1451f3980`; called for every sampler element by `0x141e9ca70` at `0x141e9cb0b`
  after the effect is marked finalized, byte `+0x150` at `0x141e9cbb6`): sets defaults, applies states, maps enums, allocates a D3D12 sampler descriptor:
  - Defaults from `.rdata` `0x145f24928..0x145f24950` (bytes: `2d 00 00 00 | 28 00 00 00 28 00 00 00 28 00 00 00 | 28 00 00 00 | 10 00 00 00 | 02 00 00 00 | 00 00 00 00 | 00 00 00 00 | ff ff 7f 7f | 00 00 00 00`):
    Filter enum `45` (`0x145f24928`), AddressU/V/W enum `40` (`0x145f24930/34/38`), MaxAnisotropy `16` (`0x145f2493c`), ComparisonFunc enum `2` (`0x145f24940`),
    MipLODBias float `0.0` (`0x145f24944`), MinLOD `0.0` (`0x145f24948`), MaxLOD `0x7f7fffff` = FLT_MAX (`0x145f2494c`), BorderColor table index `0` (`0x145f24950`).
    Instructions: `0x141d4dc82..0x141d4dd5d` (e.g. `0x141d4dcd9 mov [rcx+48h],eax` Filter, `0x141d4dc91` AddressU, `0x141d4dce2` MaxAniso, `0x141d4dd07` MaxLOD).
  - State switch at `0x141d4dd80..0x141d4deaf` (`stateType - 0x22`, 0..0x0a): **0x22 Filter, 0x23 Address (sets U,V,W), 0x24 AddressU, 0x25 AddressV, 0x26 AddressW,
    0x27 MaxAnisotropy (raw), 0x28 ComparisonFunc (mapped, sets comparison flag), 0x29 MipLODBias (raw float), 0x2a MinLOD (raw float), 0x2b MaxLOD (raw float),
    0x2c BorderColor (index into 16-byte RGBA table)**.
  - Remap table `0x1451f39a0` (`i[enum]*4`): Address `40 WRAP->1`, `41 CLAMP->3`, `42 MIRROR->2`, `43 BORDER->4` (`0x1451f3a40`); Filter `44 POINT->0`,
    `45 LINEAR->0x15 (21)`, `46 ANISOTROPIC->0x55 (85)` (`0x1451f3a50`); ComparisonFunc `2..9 NEVER..ALWAYS -> 1..8` (`0x1451f39a8..0x1451f39c4`, so raw `5` -> `4` = LESS_EQUAL).
  - If state 0x28 was present (`0x141d4de07 mov r10b,1`), the Filter value is switched to its comparison form at `0x141d4deaf..0x141d4df0d`
    (`0->0x80, 1->0x81, 4->0x84, 5->0x85, 16->0x90, 17->0x91, 20->0x94, 21->0x95, 85->0xd5`; here only `21 -> 0x95` is used).
  - BorderColor floats from table `0x145209608` (three 16-byte RGBA entries: index 0 `{0,0,0,0}` transparent black, index 1 `{0,0,0,1}` opaque black,
    index 2 `{1,1,1,1}` opaque white; `0x141d4dd16..0x141d4dd5d`). No shipped sampler has state 0x2c, so all use index 0.
  - Calls `0x141d6af80` at `0x141d4df40` with the 0x34-byte `D3D12_SAMPLER_DESC` at element `+0x48` and out at element `+0x80`: hashes the desc, caches by hash in the
    per-thread pool `+0xb0`, allocates a CPU descriptor from `CCPUDescriptorPool12` and calls device `CreateSampler` (`device+0x1f8` vtable slot 22 at `0x141d6b20d`).
- **Global static-sampler table, the list at manager `+0x248`:** filled by **CollectStaticSamplers `0x141d5a6b0`** (primary vtable `0x1451f2fa0` slot 26,
  pointer at `0x1451f3070` = `b0 a6 d5 41 01 00 00 00`; factory zeroes `+0x248/+0x250/+0x258` at `0x141d37c33..41`).
  - **Call site (PROVEN):** `0x141e66650` at `0x141e6671b` (`FF 90 D0 00 00 00 call [rax+0D0h]`). It first loads the shared effect from shipped source
    `data/shaders/include/constants.fxh` (`0x14520aa50`) with the define `DECLARE_SHARED_TEXTURES` (`0x14520a8e0`) through `0x141e9b9b0` at `0x141e666e3` into
    shared-object field `+0x48`; when the effect is finalized (`byte [effect+0x150] != 0`, `0x141e66700`), it sets `rdx = effect + 0x40` (`0x141e6670d`),
    `rcx = [0x1462bc728]` (`0x141e66711`), `rax = [rcx]` (`0x141e66718`) and calls slot 26 -> `CollectStaticSamplers(manager, effect+0x40)`, then clears the
    shared effect pointer (`0x141e66727`). So the static samplers come from the SamplerStateBlocks of the constants.fxh shared effect, not from every material effect.
  - **What `0x141d5a6b0` does:** resizes the manager vector `+0x248..+0x258` to the number of sampler pointers (`(q[arg2+8]-q[arg2])>>3`, helpers `0x141d7aaa0`,
    `0x141d76400`), then for each pointer `r9` (`0x141d5a770`):
    `ecx = byte [r9+0x41]` (GlobalBinding.TableOffset = shader register slot), `rdx = base + ecx*0x34` (`0x141d5a773..7c`), and writes a 0x34-byte
    `D3D12_STATIC_SAMPLER_DESC`:
    `+0x00 Filter<-+0x48`, `+0x04 AddressU<-+0x4c`, `+0x08 AddressV<-+0x50`, `+0x0c AddressW<-+0x54`, `+0x10 MipLODBias<-+0x58`,
    `+0x14 MaxAnisotropy<-+0x5c`, `+0x18 ComparisonFunc<-+0x60`, `+0x1c BorderColor` = `2 (OPAQUE_WHITE)` if `f32[r9+0x64]==1.0`,
    else `1 (OPAQUE_BLACK)` if `f32[r9+0x70]==1.0`, else `0 (TRANSPARENT_BLACK)` (`0x141d5a75e..0x141d5a7f0`, `1.0f` at `0x14550d868`),
    `+0x20 MinLOD<-+0x74`, `+0x24 MaxLOD<-+0x78`, `+0x28 ShaderRegister = byte [r9+0x41]` (`mov [rdx+28h],ecx`, `0x141d5a77f`),
    `+0x2c RegisterSpace = 0` and `+0x30 ShaderVisibility = 0 (ALL)` (`mov qword [rdx+2Ch],r11 = 0`, `0x141d5a782`).
- **Use in every root signature:** `BuildRootSignature 0x141d63cc0` reads `r9=[0x1462d7880]` (manager), `rcx=[r9+0x250]-[r9+0x248]` (`0x141d63e0e..1c`),
  divides by 52 (`0x141d63ebb`, `0x141d63ec5`), fills a stack `D3D12_ROOT_SIGNATURE_DESC` at `[rsp+70h]` and passes it as `rdx` (`lea rdx,[rsp+70h]` at `0x141d63f47`)
  to `GetD3DRootSignature 0x141d5a0d0` at `0x141d63f4c`: `NumParameters` at `0x141d63f1f` (`mov [rsp+70h],edi`), `NumStaticSamplers` = count at `0x141d63f2b`
  (`mov [rbp-80h],esi`), `pStaticSamplers` = `q[manager+0x248]` at `0x141d63f32`/`0x141d63f39` (`mov [rbp-78h],rax`; 0 at `0x141d63f3f` if count 0), `Flags` =
  root-signature flags word `[r15+0x58]` at `0x141d63f23`/`0x141d63f28` (`mov [rbp-70h],eax`).
  `0x141d5a0d0` FNV-1a-32 hashes the 52-byte static sampler entries (`i[arg2+0x10]*52 + q[arg2+0x18]`, `0x141d5a14a`) and the params/flags, caches in `+0x238`,
  serializes (D3D12SerializeRootSignature VERSION_1) and creates/caches one `ID3D12RootSignature`.
- No other code writes the vector: only `0x141d5a6b0` uses the 52-byte stride (`imul ...,34h`; `pattern 6B??34` gives only `0x141d5a778` in the shader code); the
  whole file has only one pointer to `0x141d5a6b0` (vtable slot at `0x1451f3070`); the call at `0x141e6671b` is the only code site found that calls the manager's
  slot 26 (`FF 90 D0 00 00 00`).

### 3. Shipped sampler table (parsed `.fxo` states -> D3D12 values)

Raw states are `Type=Value` (decimal) as read from the 13 blocks; "omitted" means the state is not in the block and the exe default from `0x145f24928..50` applies.
All 13 blocks have `GlobalBinding.TableIndex = 0`; `TableOffset` = s-register = index in manager `+0x248`. All have `MinLOD=0`, `MaxLOD=FLT_MAX`, `MipLODBias=0`,
`BorderColor=TRANSPARENT_BLACK` (enum 0; no 0x2c state), `ComparisonFunc=NEVER` unless listed.

| sN | name | raw .fxo states (dec) | Filter (D3D12) | AddressU/V/W | MaxAniso | ComparisonFunc | BorderColor |
|---|---|---|---|---|---|---|---|
| s0 | cPointClampSampler | 22=44, 23=41, 27=8 | POINT (0) | CLAMP/CLAMP/CLAMP (3) | 8 | NEVER (1) | TRANSPARENT_BLACK (0) |
| s1 | cPointWrapSampler | 22=44, 27=8 | POINT (0) | WRAP/WRAP/WRAP (1; state 0x23 omitted) | 8 | NEVER (1) | 0 |
| s2 | cPointMirrorSampler | 22=44, 23=42, 27=8 | POINT (0) | MIRROR/MIRROR/MIRROR (2) | 8 | NEVER (1) | 0 |
| s3 | cLinearClampSampler | 23=41, 27=8 | LINEAR (21; Filter omitted) | CLAMP/CLAMP/CLAMP (3) | 8 | NEVER (1) | 0 |
| s4 | cLinearWrapSampler | 27=8 | LINEAR (21; omitted) | WRAP/WRAP/WRAP (1; omitted) | 8 | NEVER (1) | 0 |
| s5 | cLinearMirrorSampler | 23=42, 27=8 | LINEAR (21; omitted) | MIRROR/MIRROR/MIRROR (2) | 8 | NEVER (1) | 0 |
| s6 | cLinearBorderSampler | 23=43, 27=8 | LINEAR (21; omitted) | BORDER/BORDER/BORDER (4) | 8 | NEVER (1) | 0 |
| s7 | cAnisoClampSampler | 22=46, 23=41, 27=8 | ANISOTROPIC (85) | CLAMP/CLAMP/CLAMP (3) | 8 | NEVER (1) | 0 |
| s8 | cAnisoWrapSampler | 22=46, 27=8 | ANISOTROPIC (85) | WRAP/WRAP/WRAP (1; omitted) | 8 | NEVER (1) | 0 |
| s9 | cAnisoMirrorSampler | 22=46, 23=42, 27=8 | ANISOTROPIC (85) | MIRROR/MIRROR/MIRROR (2) | 8 | NEVER (1) | 0 |
| s10 | cAnisoBorderSampler | 22=46, 23=43, 27=8 | ANISOTROPIC (85) | BORDER/BORDER/BORDER (4) | 8 | NEVER (1) | 0 |
| s11 | cLinearClampCmpSampler | 23=41, 27=8, 28=5 | COMPARISON_MIN_MAG_MIP_LINEAR (149 = 0x95; Filter 21 + comparison bit) | CLAMP/CLAMP/CLAMP (3) | 8 | LESS_EQUAL (4) | 0 |
| s12 | cLSAOSampler | 26=43 | LINEAR (21; omitted) | WRAP/WRAP/BORDER (1,1,4) | **16** (state 0x27 omitted -> exe default) | NEVER (1) | 0 |

Notes:
- `MaxAnisotropy=8` is written by `DEFINESAMPLER` for every s0..s11 even where Filter is POINT/LINEAR; s12 is not a `DEFINESAMPLER` and takes the exe default 16
  (Filter LINEAR makes anisotropy irrelevant there).
- All 13 states have no LOD state (0x29/0x2a/0x2b): MinLOD 0, MaxLOD FLT_MAX, MipLODBias 0.
- `cLinearClampCmpSampler` is the only comparison sampler (`SAMPLETEXTURE2D_CMP` for shadows, e.g. `functions_shadow.fxh:58`): comparison filter + LESS_EQUAL.

### 4. How a material/texture bind reaches one of them

- Sampler choice is **not** a material or texture property: materials/`.cfg` and pass bind lists name textures/constants only; the `.fxo` has no per-pass sampler list
  (pass children are shaders, constants, `ConstantsSRV/GlobalsSRV`, `StateBlocks`; sampler blocks are the global `SamplerStateBlocks`). In the shipped shader
  source each sample call names one of the 13 samplers next to the texture. Examples:
  - `functions_terrain.fxh:179` `SAMPLETEXTURE2D_LOD(cTerrainGritTex, cLinearMirrorSampler, ...)` -> cTerrainGritTex mirrors at its edges;
  - `prop_plant.fx:563` `cPropDiffuseTex` with `cAnisoWrapSampler` -> repeat + anisotropic;
  - `model_water.fx:387` `cColorBufferCopy` with `cLinearMirrorSampler`;
  - `functions_lighting_base.fxh:743` `cOcclusionProbeTex` with `cLSAOSampler` (3D: U/V wrap, W border transparent black);
  - `functions_shadow.fxh:58` `cShadowMap` with `cLinearClampCmpSampler`;
  - `functions_pbr.fxh:94` `cModelMetallicTex` with `cLinearWrapSampler`; post effects use `cLinearClampSampler` (e.g. `posteffect_blur.fx:44`).
- Mechanism: the effect's shader bytecode references s-register slots. The `DEFINESAMPLER`/`register(sN)` declaration binds a sampler name to `sN` at compile time;
  the `.fxo` block's `GlobalBinding.TableOffset` (= byte `+0x41`) is that `sN`. `CollectStaticSamplers` writes the entry at index `sN` in manager `+0x248`, and every
  root signature passes the whole table as D3D12 static samplers (`ShaderRegister = sN`, `RegisterSpace = 0`, `ShaderVisibility = ALL`). No per-draw sampler binding
  changes the state: a draw binds the effect's root signature, and the shader's sample instruction chooses `sN`.
- The element's `Name` string (`+0x08`) is kept in the object but is not read by `CollectStaticSamplers`; slot selection there is only byte `+0x41`.

### 5. What the viewer must do (1800)

- Stop forcing GL_REPEAT on every texture. For each texture read the sampler name in the shipped source at the call site that samples it, map that name to `sN` and apply
  the row above across all texture coordinates the shader uses:
  - Address remap: WRAP -> `GL_REPEAT`; CLAMP -> `GL_CLAMP_TO_EDGE`; MIRROR -> `GL_MIRRORED_REPEAT`; BORDER -> `GL_CLAMP_TO_BORDER` with
    `GL_TEXTURE_BORDER_COLOR = (0,0,0,0)` (transparent black; all border samplers).
  - Filter: POINT -> `GL_NEAREST`; LINEAR -> `GL_LINEAR`; ANISOTROPIC -> `GL_LINEAR` + `GL_TEXTURE_MAX_ANISOTROPY` 8. `cLinearClampCmpSampler` needs shadow compare
    (`GL_COMPARE_REF_TO_TEXTURE`, `GL_LEQUAL`) or equivalent for the shadow-map path.
  - LOD: MinLOD 0, MaxLOD full chain (`FLT_MAX`), MipLODBias 0 — no LOD clamp/bias beyond mip chain defaults.
  - `cLSAOSampler` on `cOcclusionProbeTex` (3D texture): `GL_TEXTURE_WRAP_R = GL_CLAMP_TO_BORDER`, U/V `GL_REPEAT`, border `(0,0,0,0)`; this is the only shipped
    sampler with AddressW=BORDER, and the only one with MaxAnisotropy default 16 (irrelevant for LINEAR).
- Examples of changed seams: terrain tint/grit/slush/vegetation masks and water refraction buffer already sample with MIRROR, not repeat; decals/atlas/post buffers use
  CLAMP; shadow map uses CLAMP+LESS_EQUAL compare; occlusion probe W uses BORDER; border samplers use transparent black; many model/prop/terrain textures use
  ANISOTROPIC WRAP at 8x. Only cPointWrap/cPointMirror/cLinearWrap/cAnisoWrap/cLSAO U,V remain repeat.

**State of the Rust program (Claude, 2026-12-27, read against the shipped sources of both games, no picture made):** the verdict "most textures are
set to repeat" is about the Python viewer; do not build it again. In Rust the logo atlas, the paving pictures of `decal_terrain.fx`, particles, colour
tables, the sky and the screen pictures stop at their edge, the picture behind the water is mirrored in the shader, the sun map compares LESS_EQUAL, and the
sharpness 8 is read from `defines.fxh` (Anno 117: from its own table in the exe, `0x145571868`). `cLSAOSampler` is followed too: `probe_bordered` in
`scene.frag` gives "no darkening" above the highest layer, and the reflections' reading of the same volume wraps (`functions_lighting_base.fxh:788`). The
mirrored pictures of `functions_terrain.fxh` belong to the landscape, which the viewer does not draw. **One difference is left, OPEN:** metallic, separate AO
and night glow are read with cLinearWrapSampler (`functions_pbr.fxh:94`, `:106`, `model_common.fxh:476`), ours have the sharpness 8 like all others. Mended, in the project since v0.0.11 (`rust/files/src/plain_pictures.rs` reads it from the shader sources of each game; built and tested 2026-12-27).

### 6. What remains UNKNOWN / not checked

- Where the CPU sampler descriptor handle at element `+0x80` (created by device `CreateSampler` through `0x141d6af80`/`0x141d6b20d`) is consumed: the static-sampler root
  signature path uses the raw desc fields copied into manager `+0x248`; no draw/bind code reading sampler element `+0x80` was traced. Whether any shipped root signature
  declares a sampler descriptor-table range (instead of or beside static samplers) is not checked (the `.fxo` root signature range blobs were not decoded here).
- Whether any other code calls `CollectStaticSamplers`: only the call at `0x141e6671b` was found by the slot-26 call-pattern scan and the vtable reference at
  `0x1451f3070`; protected `.text1` code was not analysed beyond scanning for those call bytes.
- Sampler table verified over 190 of 56,832 `.fxo` (181 with blocks, all identical) plus the shipped `constants.fxh`; other effects were not parsed one by one.
- The `.fxo` per-file FileDB type-id dictionary mapping was not decoded; states were read by fixed record layout and cross-checked on 181 files.
- The runtime consumer of the `Name` string at element `+0x08` (if any) was not traced; only `CollectStaticSamplers` (which ignores it) was read.

## CShaderManager / CShaderManager12: class, API split, effect cache, loading, variants and ShaderID selection (job 13, 2026-12-27, 1800)

All addresses are the installed `Anno1800.exe` (`Bin\Win64\Anno1800.exe`, 430,808,600 B, MD5 `0b7edc7a7b1e1ce32ead3745c2cac177`, byte-identical to `tools\Anno1800.exe`) and the shipped 1800 archives. Every instruction was re-read in this build; **PROVEN** unless marked. The sampler table of manager `+0x248` and `CollectStaticSamplers` is job 43 above and is only referenced, not repeated.

### 1. Class identity, API split, singletons, vtables

- **Manager type id 4** of the render-engine factory. `CRenderEngine12::CreateManager` `0x141d378e0` (DX12, the path the game runs) case 4 at `0x141d37b3b`: allocates 608 B = `0x260` (`0x141d37b40` calls `0x1443d5968(608)`), calls base ctor `0x141e97670` at `0x141d37b50`, installs vtables **`0x1451f2fa0`** (primary, 28 slots) at `0x141d37b5d` and **`0x1451f3088`** (secondary, 15 slots) at `0x141d37b67`, stores the global **`0x1462d7880 = this`** at `0x141d37c48` (`48 89 3d 31 fc 59 04`), allocates the `CShaderManager12` name object at `+0x220` (`0x1443d5968(48)`, import `0x144ec95c0`, 17-byte name `"CShaderManager12"` `0x1451f8ef8` at `0x141d37bc9`, name pointer at `+0x28`), the `+0x208` list sentinel (40 B node), `+0x228` map sentinel (72 B node), `+0x238` map sentinel (56 B node), and zeroes `+0x248/+0x250/+0x258`.
- **Base class `CShaderManager`** (`rd3d::CShaderManager`, ZIO family): ctor `0x141e97670` (1,169 B): installs primary **`0x1452071f0`** and secondary **`0x1452072d8`**, writes name `"CShaderManager"` (`0x14520bee0`) into wstring `+0x10` at `0x141e97714`, stores global **`0x1462bc728 = this`** at `0x141e9790b` (`48 89 3d 16 4e 42 04`); dtor `0x141e97b50` clears it (`0x141e97b74`). Every `FindTechniqueSetByName` caller passes `[0x1462bc728]` (58 refs listed by `refs`), not `[0x1462d7880]`.
- **DX11 sibling (RTTI `ZIN` per file-type map §Vtables)**: factory `0x141d1d0b0` case 4 at `0x141d1d1ee`: allocates 656 B = `0x290` (`0x141d1d1f3`), calls the same base ctor `0x141e97670` at `0x141d1d203`, installs vtables **`0x1451f4648`** / **`0x1451f4e08`**, creates a `0x80`-byte object (vtable `0x1451f45b8`) at `+0x200`, zeroes 8 vectors at `+0x208..+0x278` and `+0x288`, stores global **`0x1462bc628 = this`** at `0x141d1d262` (`48 89 3d bf f3 59 ...`). No `"CShaderManager11"` string exists; its base name stays `"CShaderManager"`. Main map §5 lines for 0x1451f4648/0x141d2d980 match this case. The game runs DX12 at `0x1451f2fa0`; the DX11 class body was not analysed.
- **Primary vtable `0x1451f2fa0` (28 slots)**: 0 deleting dtor `0x141d57930`; 3 Create `0x141d57a40`; 4 Release `0x141d57c60`; 10 per-frame base Update `0x141e98090`; 11 GetResourceCount `0x141e98230`; 12 DX12 Update `0x141d57d80`; 15 SetShaderModelDefines `0x141d581e0`; 18..24 element factories `0x141d59b00..0x141d59dd0`; 25 InvalidateShaderCache `0x141d59e80`; 26 CollectStaticSamplers `0x141d5a6b0`; 27 UnloadEffect `0x141d5a820`. Secondary `0x1451f3088`: slot 6 = `0x141e98e30` (load-result callback, §5). Full slot table already in §5 and verified by reading the two tables.

### 2. Fields (from ctor and use)

**Base `CShaderManager` (0x000–0x1ff, ctor `0x141e97670`):**

| offset | type / meaning |
|---|---|
| `+0x00/+0x08` | primary / secondary vtable (`0x1452071f0` / `0x1452072d8` in base; overridden in API cases) |
| `+0x10` | `std::wstring` name `"CShaderManager"` (`0x14004f460` at `0x141e97714`) |
| `+0x30` | map sentinel (72 B node, ctor `0x141e97838`) |
| `+0x40` | u32 0 (ctor `0x141e97719`) |
| `+0x48` | `CShaderIncludes*` (112 B = `0x70`, vtable `0x1451fa800`, name `"CShaderIncludes"` `0x141e9798f`); object holds `+0x38` dword, map `+0x40`, `std::string` `+0x50` (cap `+0x68`; read as hash1, below) |
| `+0x50` | `CShaderFiles*` (80 B, vtable `0x1451faaf8`, name `"CShaderFiles"` `0x141e97a66`; slot 6 `0x141db5570` compiles/parses `.fx` source) |
| `+0x58` | `CShaderDefines*` (32 B, vtable `0x1451fabf8`; vector of 0x40-byte `{std::string name, std::string value}` at `+0x08/+0x10` = global define list) |
| `+0x60,+0x80,+0xa0,+0xc0,+0xe0,+0x100,+0x120,+0x140,+0x160` | nine `std::wstring` directory strings (`+0x60` root, `+0xc0..+0x160` six search roots; §4) |
| `+0x180` | u8 defines-changed flag (set by `0x141e99740` at `0x141e99777` `c6 86 80 01 00 00 01`) |
| `+0x184` | u32 async file-request id (`-1`, ctor `0x141e97ad9`; `0x1400c9920` in PreCreate) |
| `+0x188` | `std::map<compile-key wstring, EffectFile*>` (72-byte node, key at node+0x20, value at node+0x40): **the base effect-request cache** used by `FindTechniqueSetByName` |
| `+0x198` | map/set (40 B node) of loaded effects for the updater |
| `+0x1a8/+0x1b0/+0x1b8` | vector of finalized `EffectFile*` (appended by finalize `0x141e9ca70` at `0x141e9cbfd`, used by both Updates) |
| `+0x1c0/+0x1c8/+0x1d0` | vector of pending finalize tasks (`arg1+0x10` = ready byte, `0x141e98f34`, drained by `0x141e9c9d0`) |
| `+0x1d8` | map (64 B node) of shipped `.fxo` base names (filled by `0x141e9b240` scanning `+0x80` + `*.fxo`) |
| `+0x1e8` | map (64 B node) of precompiled `.fxo` base names (filled by `0x141e9b580` scanning `+0xe0` + `.fxo`, and by write-back at `0x141e9d350`) |
| `+0x1f8` | u16 reload flags (base Update tests byte at `0x141e980ae`) |
| `+0x1f9` | byte read by `InitQualityDefines`: 0 adds `SHADER_LEAN=1`, nonzero removes it (`0x141e98c97..d39`) |

**DX12 additions `CShaderManager12` (`+0x200..+0x25f`, case 4 `0x141d378e0`):**

| offset | meaning |
|---|---|
| `+0x200` | `CPSOCreator12*` (144 B = `0x90`, created lazily in Create `0x141d57a40` at `0x141d57a75`; vtable `0x1451f34a0`; name `"CPSOCreator12"` `0x1451f8618` in object `+0x68` at `0x141d57bfb`; `Init 0x141d51e90` called at `0x141d57c4d`) |
| `+0x208/+0x210` | list sentinel / size of effects waiting for finalize (node+0x20 = effect/key) |
| `+0x218` | u8 dirty flags; bit 0 = rescan effects for the pending list (set by InvalidateShaderCache `0x141d59e80`, cleared at `0x141d58062`) |
| `+0x220` | lock/name block (48 B, name pointer `"CShaderManager12"` at `+0x28`, import `0x144ec95c0`) |
| `+0x228` | map (72 B node) **compiled-effect cache by effect name** (DX12): key wstring, value 0xa0-byte object (not `CEffectFile*`; see `GetEffect 0x141d59e90`, §5) |
| `+0x238/+0x240` | root-signature cache map (56 B node) / size (hash → `ID3D12RootSignature`, §6 and job 43) |
| `+0x248/+0x250/+0x258` | vector of 0x34-byte `D3D12_STATIC_SAMPLER_DESC` filled by CollectStaticSamplers (job 43) |

**Effect request record (`EffectFile`, base cache value):** vtable **`0x1451eb600`**, allocation `0x170` (`b9 70 01 00 00` at `0x141e9bbd1`), ctor `0x141cdc110`, dtor `0x141cdc250`. Fields: `+0x08` wstring normalised name; `+0x28` render-state block vector; `+0x40` sampler block vector; `+0x58` technique vector; `+0x70` shader vector; `+0x88` global define vector (0x40-byte entries); `+0xa0` local define vector; `+0xb8` `std::string` variant (size `+0xc8`, cap `+0xd0`; default empty at all callers checked); `+0xd8` global CB vector; `+0x108` local CB vector; `+0x150` byte finalized (set by `0x141e9ca70` at `0x141e9cbb6` `c6 86 50 01 00 00 01`); `+0x151` byte reload/erase flag (cleared by `0x141cddc90`); `+0x152` byte arg6 (stored at `0x141e9bc5b` `88 88 52 01 00 00`; read by CreateGraphicsPSO at `0x141d4bf7f` as last arg of `0x141d51900`: 0 = queue PSO job, nonzero = create immediately); `+0x154` u32 reference count; `+0x158/+0x160/+0x168` vector of subscriber callbacks (arg7).

### 3. ShaderID tables and material → effect-name selection (PROVEN, installed exe)

- **Material reader** `0x141ca8e70` (203 B): reads `Name` → `+0x20`, `ShaderID` → `+0x40` (`0x1400903e0`), and if byte `[ctx+0x91] != 0` re-reads `ShaderIndex` into `+0x40` (`0x141ca8edc`), `VertexFormat` → `+0x48`, `NumBonesPerVertex` → `+0x68` (`0x141c24310`), then calls `0x141ca86b0` at `0x141ca8f18` and the field reader `0x141ec99b0` with the effect-declared field block.
- **`0x141ca86b0`** (980 B) turns the material into fields + effect name:
  1. if ShaderID `[mat+0x40] == -1`, calls owner vtable **slot 18** (`[owner+8]->vtable[0x90]`, `0x141ca86ed` `ff 90 90 00 00 00`) to get the default ShaderID (`0x141ca86f5` stores it back to `+0x40`);
  2. calls owner vtable **slot 21** (`+0xa8`, `0x141ca86ff` `ff 90 a8 00 00 00`) with the ShaderID → wide `.fx` path; copies it (`0x140051850`) and calls **`0x141e7ba20(mat, mat+0x70, path, mat+0x18)`** at `0x141ca8733` to build the material's field block from that effect's `material { ... }` declaration;
  3. appends `NUM_BONES_PER_VERTEX = decimal(min(byte[mat+0x68],16))` at `0x141ca87c2..0x141ca88e1` into the block at `mat+0x70 +0x30`.
  Which config fields count is decided only by that effect template (job 34 above).
- **Owner objects** (material `+8` points to the section owner; all four vtables are 23 slots and share the same slot numbers 15–22):

| owner | vtable base | slot 17 (index→id) | slot 18 default ShaderID | slot 19 has id? | slot 20 dense name | slot 21 (ShaderID→`.fx` path) |
|---|---|---|---|---|---|---|
| MODEL | `0x1451ee458` | `0x141cb01f0` | `0x1407d5a40`: `b8 12 00 00 00 c3` = **18** | `0x141cb0210` (loop over 14 records at `0x145f24700`) | `0x141cb0240` (returns record `+8`, ASCII name) | `0x141cb0260` (loop over records, returns wide path at `+0x10`) |
| DECAL | `0x1451ef298` | `0x141c9f430` | `0x1400d0b60`: `b8 01 00 00 00 c3` = **1** | `0x141c9f450` | `0x141c9f480` (returns record `+8`) | `0x141c9f4a0` (loop over 2 records at `0x145f246d0`) |
| CLOTH | `0x1451efdf0` | `0x141c37100` | `0x140068c00`: `33 c0 c3` = **0** | `0x141c37110` | `0x141c37140` | `0x141c37150`: `48 8d 05 89 c6 5a 03 c3` → wide `"data\\shaders\\fx\\cloth.fx"` `0x1451e37e0` |
| BILLBOARD | `0x1451f0258` | `0x141c37100` | `0x140068c00` = **0** | `0x141c37110` | `0x141c37120` | `0x141c37130`: `48 8d 05 31 ca 5a 03 c3` → wide `"data\\shaders\\fx\\billboard.fx"` `0x1451e3b68` |

- **Accessor bytes (installed build):** `0x141cb0260` (leaf function right after `0x141cb0240`; `short` merges the two adjacent leaf functions): `83 fa 15 73 22 ... 39 10 74 13 ff c1 48 83 c0 18 49 3b c0 7c f1 ...`, i.e. rejects `ShaderID >= 0x15`, scans records `[0x145f24700, 0x145f24850)` stride 0x18 comparing `dword [record]`, returns `q[record+0x10]`, else wide empty literal `0x14504cd5c`. `0x141c9f4a0`: `83 fa 03 73 22 ...`, scans `[0x145f246d0, 0x145f24700)` (2 records), same return. `0x141cb0240` / `0x141c9f480` are the dense-name accessors (`q[id*24 + 0x145f24708]` / `+0x145f246d8`), bounds 14 / 2, default ASCII empty `0x14504cb43` (corrects old row 487's `0x1450a0b43`; raw bytes at `0x141c9f497`).
- **Records** are 24 B `{u64 id, char* name, wchar_t* path}` at `0x145f246d0`:
  - DECAL (2): 1 `Physically-Based` → `decal_pbr.fx`; 2 `Terrain-Baked` → `decal_terrain.fx`.
  - MODEL (14) at `0x145f24700`: 2 `model_glass.fx`; 4 `model_volume_cutout.fx`; 5 `model_cutout.fx`; 6 `model_decal.fx`; 7 `model_water.fx`; 8 `model_pbr.fx`; 9 `model_frame_cycle.fx`; 14 `model_icon.fx`; 15 `model_video.fx`; 16 `model_planet.fx`; 17 `model_planet_water.fx`; 18 `model_lowpoly.fx`; 19 `model_impostor.fx`; 20 `model_vertex_anim.fx`.
  - CLOTH and BILLBOARD ignore ShaderID and always return `cloth.fx` / `billboard.fx`.
- **Viewer**: `rust/files/src/shaders.rs` reads these exact addresses (`0x141cb0260`, `0x141c9f4a0`, `0x141c37150`, `0x141c37130`) and reproduces the four owner tables; this part of the viewer is consistent with the installed exe.

### 4. Directories, global defines, quality defines, reload

- **PreCreate** (vtable slot 3 `0x141d57a40`): calls base PreCreate `0x141e97d00`, which takes an async id `0x1400c9920`, calls `InitDirectories 0x141e9a040` (at `0x141e97d3a`), then scans include dir `data/shaders/include/` (`*.fxh` via `0x141db5c30`), source dirs `data/shaders/fx/` + `include/` (`0x141e9b040` → `0x141db5130`), shipped cache names `0x141e9b240` (`+0x80` + `"*.fxo"` → map `+0x1d8`), user precompiled names `0x141e9b580` (`+0xe0` + `".fxo"`, `0x14007a6d0`, → map `+0x1e8`), and clears `+0x180`. Then DX12 Create creates `CPSOCreator12` at `+0x200` and calls its `Init 0x141d51e90`.
- **InitDirectories `0x141e9a040`** (4,090 B): `+0x60` = application dir when `<app>/data/shaders/` exists (`0x14007c610`), else empty; logs `"Effect file root dir: '{}'"` (`0x14520b988`, call `0x141e9a248`). Reads override precompiled path from settings `[0x1462d7748]+0x10/+0x20`; if present lowercases, replaces `\` with `/`, strips a leading `data/` (`0x141e9a3a6..0x141e9a533`); logs `"Using precompiled shader path: '{}'"` (line 913, `0x141e9a5c5`/`0x141e9aba9`); writes that path to `+0xc0,+0xe0,+0x100,+0x120,+0x140,+0x160` at `0x141e9a82f..0x141e9a940`; when the override is empty, writes `root + "data/shaders/"` to the same six at `0x141e9acd7..0x141e9aeaa` and appends trailing separators. As shipped the six roots are `<app>/data/shaders/`; `+0xe0` is also where `pso_cache.xml` goes (`0x141d5815a`).
- **SetDefine `0x141e99740`** (120 B): presence check `0x141db4800`; on absence sets manager `+0x180 = 1` (`0x141e99777`), inserts via `0x141db46f0`, then calls defines object `vt2`. `InitQualityDefines 0x141e98260` (3,021 B) fills/normalises these global defines into `[manager+0x58]+8..+0x10`:
  - `RD_FX_VERSION` = `"%d_%d"`(0, 0x83) = **`0_131`** (`0x141e98420`, fmt `0x145076d14`);
  - `SHADER_QUALITY` = decimal of settings `[0x1462bc5e8]+0x68` (`0x141e98741`; re-added when missing or when settings `+0x1b0` bit 0x100 is set, `0x141e98684`);
  - `SHADER_AA_SAMPLES` = `1 << min(quality, 2)` (`0x141e98793..a3`, `0x141e997c0`);
  - `MSAA_ENABLED` / `AA_SAMPLES`: if settings `+0x60` is a valid index into the 48-byte entry table at `[[0x1462bc5e0]+0x40]`, writes `MSAA_ENABLED=1` and `AA_SAMPLES = entry+0x20`, else removes `MSAA_ENABLED` and writes `AA_SAMPLES=1` (`0x141e98a39..ac6`);
  - `DISABLE_EYE_ADAPTATION=1` when absent (`0x141e98c50..7a`);
  - `SHADER_LEAN=1` when manager byte `+0x1f9 == 0` and absent; removed when `+0x1f9 != 0` (`0x141e98c97..d39`);
  - `ENABLE_TOOL_DEBUG_SHADERS=1` when `[0x1462d7748]+0xe4` sign bit is set (negative byte), else removed (`0x141e98d52..de6`).
  Other setting-driven globals (`DISABLE_CLUSTERED_SHADING`, `HDR_ENABLED`, `USE_COMPLEX_LIGHTING`) are emitted by `0x141e78ef0` (existing §4 rows 311/315; names confirmed in shipped variant, not re-derived here).
- **SetShaderModelDefines `0x141d581e0`** (vtable slot 15, 6,432 B): if global defines lack `"DIRECTX12"` (first 9 bytes), inserts it and, switching on device `[0x1462bc600]+0x200` (`cmp ecx` chain at `0x141d58430..0x141d58454`):
  - `0xb000`: `DX_VERSION` `0x1451f6ecc` = **`110`**, stage `*_VERSION` `0x1450dfe28` = **`50`**, `*_max = *_5_0` (branch at `0x141d59348`);
  - `0xb100`: `DX_VERSION` `0x1451f6f8c` = **`111`**, stage `*_VERSION` `0x1450dfe28` = **`50`**, `*_max = *_5_0` (branch at `0x141d58c63`);
  - `0xc000`: `DX_VERSION` `0x1451f8ef0` = **`120`**, stage `*_VERSION` `0x1451f8ef4` = **`51`**, `vs_max..ps_max = vs_5_1..ps_5_1` (`0x141d58466..0x141d58770`);
  - `0xc100`: `DX_VERSION` `0x1451f8f74` = **`121`**, stage `*_VERSION` `0x1451f8ef4` = **`51`**, `*_max = *_5_1` (`0x141d58466..0x141d58770`).
  Stage names come from `0x1451f6f38..0x1451f6f84` (`DX_VERSION`, `VS/HS/DS/GS/PS_VERSION`, `vs_max..ps_max`) and `0x1451f84fc..0x1451f8558` (`vs_5_1..ps_5_1`). At the end it calls `InitQualityDefines 0x141e98260` (`0x141d59ad2`).
- **Base Update slot 10 `0x141e98090`** (401 B, hot reload):
  - if byte `+0x1f8 == 0` skip reload block; if dword `+0x1a0 == 0`: clears `+0x1f8` and calls **`0x141e9d1b0`** (finish reload); else walks map `+0x188`: for every effect whose normalised name (`+0x08`) does **not** contain `L"gui"` (`0x14520be78`) clears the word at `+0x150` (`0x141e98125` `66 c7 85 50 01 00 00 00`), marking it not finalized for recompile; effects whose name contains `gui` keep it;
  - if vector `+0x1c0` non-empty: calls **`0x141e9c9d0(manager, settings[0x1462d7748]+0xdc)`** (`0x141e981ac`) to finalize up to N ready pending load tasks;
  - if vector `+0x1a8` non-empty: walks finalized effects and erases entries whose byte `+0x151 != 0`.
  **`0x141e9d1b0`** (405 B): waits async id `+0x184` (`0x1400c9fe0` at `0x141e9d1dd`), finalizes all pending tasks (`0x141e9c9d0(manager,-1)` at `0x141e9d1ea`), then walks map `+0x188`: for each finalized effect calls subscribers `+0x158` (`vt0`, `vt1`) and calls **`FindTechniqueSetByName 0x141e9b9b0`** at `0x141e9d2cf` with the effect's own name (`+8`), local defines (`+0xa0`), variant (`+0xb8`), `arg6 = (name contains "gui")`, `arg7 = 0`, `arg8 = 1` (redefine existing effect's define lists and variant in place; no new request).
- **DX12 Update slot 12 `0x141d57d80`** (1,105 B): phase 1 walks list `+0x208` (effect at node+0x20): if effect `+0x150` finalized → `0x141cddc90(effect)` (clears `+0x151`, calls `vt11` on technique/state nodes), msg `0x14f922d00`, if `+0x151 == 0` appends to `+0x1a8`; erases node. Phase 2 if byte `+0x218 & 1`: walks map `+0x188`, for unfinalized effects inserts key/effect into `+0x208` if missing, for finalized effects runs `0x141cddc90`/`0x14f922d00` and appends to `+0x1a8` if `+0x151 == 0`; clears bit 0. Phase 3 calls `CPSOCreator12::Tick 0x141d51410`; when idle and `frame_ms[0x1462d7748+0x3d0] >= creator+0x58 + 0x2710` (**10,000 ms**, not frames: `0x141d58124`), sets dirty and submits job `0x1400ca070` saving `[0x1462bc728]+0xe0 + L"pso_cache.xml"` (`0x141d58175`, string `0x1451f8628`; submit `0x141d581b2`).
- **UnloadEffect slot 27 `0x141d5a820`** (128 B): removes effect from `+0x1a8`, removes from list `+0x208` (`0x141d6e610`), waits job `creator+0x60` if `creator+0x80 != 0`.

### 5. Effect cache key, loading, parsing and finalize flow (PROVEN)

- **`FindTechniqueSetByName 0x141e9b9b0`** (2,652 B, 56 direct caller functions; takes rcx manager, rdx `EffectFile*&` out, r8 wstring path, r9 `vector<Define>*` local defines, stack+0xb0 variant `std::string` (callers pass empty literal `0x14504cb43`), stack+0xb8 arg6 byte, stack+0xc0 arg7 subscriber ptr, stack+0xc8 arg8 byte):
  1. normalises path via `0x141e9b890`: if manager root `+0x60` is non-empty and path is not drive-absolute (`path[1] == ':'`), prefixes `root` to path; `0x14007ae70` lowercases and turns `\` into `/` (`s_e0`).
  2. builds cache key via **`0x141db4870`** at `0x141e9ba4e` (`e8 1d 8e f1 ff`): `<effect stem UTF-8>|<variant>|<local defines NAME=VALUE joined ';'>` — the **global** defines are not part of this key.
  3. searches map **`[manager+0x188]`** (`0x141e9ba53` `48 8b b6 88 01 00 00`; node value `+0x40`): HIT → increments `+0x154`, appends arg7 to `+0x158`, if already finalized (`+0x150 != 0`) and arg7 != 0 calls `arg7.vt0` then `arg7.vt1` and increments `+0x154` (`0x141e9bb5b..0x141e9bbc5`, `0x141e9c1f9..0x141e9c26b`); if `arg8 != 0` jumps to `0x141e9bf97` and overwrites global defines (`+0x88` from `[[manager+0x58]+8..+0x10]`), local defines (`+0xa0` from arg4) and variant (`+0xb8` from arg5) of the existing effect in place.
  4. MISS → allocates `0x170` (`b9 70 01 00 00` at `0x141e9bbd1`), ctor `0x141cdc110` (`0x141e9bbe1`), sets `+0x152 = arg6` (`0x141e9bc5b`), copies normalised name to `+0x08` (`0x141e9bc83` call `0x14004eec0`), copies global defines into `+0x88` (`0x141e9bc8b..a6`), local defines into `+0xa0` (`0x141e9bcab..c6`), variant into `+0xb8` (`0x141e9bcf0`); inserts key/effect into map `+0x188` (`0x141e9be1d` call `0x140070e90`).
  5. probes precompiled cache via **`0x141e9c410(manager, effect, &out wstring)`** at `0x141e9c1d9` (`e8 32 02 00 00`): return true and `out` = path to `.fxo` when available, else false (then path = normalised source path `s_e0`).
  6. registers effect in set/map `manager+0x198` (`0x141ceeaa0` at `0x141e9c27f`) and submits async resource load **`0x141f78140(DAT_1462da2d8, chosen path, manager+8, kind, effect, (arg6+0x10)|2, 0)`** at `0x141e9c2c3` (`e8 78 be 0d 00`); `kind` = **2** for precompiled `.fxo`, **1** for `.fx` source.
- **Precompiled probe `0x141e9c410`** (1,466 B): computes the cache name with `0x141e99d80` at `0x141e9c458`; searches maps `+0x1e8` then `+0x1d8`; if found selects directory `+0xe0` / `+0x80`; else checks VFS existence (`0x140080500`) and inserts map `+0x1e8` (`0x141e9c7e1`), calls `0x141e9d6e0` (`0x141e9c7ee`) to test `dir+name` in VFS `+0xe0`; builds `<dir><name>` with `%ls%ls%ls` (`0x14520b970` at `0x141e9c835`) and opens/reads it (`0x140074790`, `0x14007ee90` at `0x141e9c8a4`); returns 1 only if the file exists.
- **Cache filename `0x141e99d80`** (701 B): requires manager `+0x48` (`CShaderIncludes`) non-null and its `+0x50` string non-empty. Components:
  - **hash1**: copies `CShaderIncludes+0x50` (`std::string` at `[manager+0x48]+0x50`) — in all 56,832 shipped containers the constant `1322b0adf14ac311be950389d1a13dc9`; the code that computes it is in `CShaderIncludes` (`0x141db6070` slot 6 registers an include by name into map `+0x40`, `0x141db61e0` slot 11 removes it and calls `0x141db6480` at `0x141db644a`, not read further); its input/algorithm remains UNKNOWN (old §3/§10).
  - **hash2**: `0x141e99a50` at `0x141e99e77` (`e8 d4 fb ff ff`): lowercases the effect stem (`0x140088a30(path,1)`), looks it up in `CShaderIncludes` map `+0x40`, copies the value string (via node `+0x40`), returns non-empty. Observed shipped hash2 = MD5 of the `.fx` file bytes for 80 of 89 `.fx` (our census below).
  - **hash3**: `0x141e99c20` at `0x141e99eaf`: calls `0x141db4be0(effect+8, effect+0xb8 variant, effect+0x88 globals, effect+0xa0 locals)` at `0x141e99c8b` to build `<stem>|<variant>|<G1=V1;...>|<L1=V1;...>` then `0x140091b10` at `0x141e99c9a` (e8 71 7e 1f fe) hashes it to a hex string.
  - formats **`%hs_%hs_%hs`** (`0x14520b850`, call `0x141e99efa`). `.fxo` extension literal is `0x14520b868`; the file lives in `data/shaders/cache/<hash1>_<hash2>_<hash3>.fxo` (user precompiled dir uses same name).
- **Load-result callback** (secondary vtable slot 6 `0x141e98e30`, 349 B, called with `manager+8`): request `+0x41` valid, `+0x50` kind (1 source, 2 precompiled), `+0x58` effect pointer, `+0x38` data blob, `+0x18` size; allocates task object (`0x1451eabb0` vtable, data copy at `+0x18`, size `+0x20`, `+0x24 = (kind == 2)` at `0x141e98ec1` `88 43 24`, effect at `+8`); if request `+8 & 1` runs `0x141e9ca70(manager, task)` inline at `0x141e98f16`, else queues task in `manager+0x1c0` and submits job `0x1400ca070`. Job body **`0x141cddd90`** (60 B) calls **`0x141cdc5c0(effect, data, size, precompiled)`** at `0x141cdddb9`:
  - **precompiled (kind 2)**: `0x141cdc5c0` creates a FileDB doc (`0x1400982f0`, `0x140099120` parse footer from memory) and calls **`CEffectFile12::Serialize 0x141cdd660(effect, &doc)`** in read mode (`b[doc+0x40] != 0`) at `0x141cdc625`; it reads the whole `EffectFile` tree into the 0x170 record (GlobalDefines `+0x88`, LocalDefines `+0xa0`, Shaders `+0x70`, RenderStateBlocks `+0x28`, SamplerStateBlocks `+0x40`, CBs `+0xd8/+0x108`, Techniques `+0x58`, …). Then per-technique PSO loop `0x141cdc7f0` / `0x141cdc9f0`.
  - **source (kind 1)**: `0x141cdc5c0` calls manager primary vtable **slot 24** (`[0x1462bc728]->vtable[0xc0]`, bytes at `0x141cdc6c6`: `48 8b 0d ...; 48 8b 01; ff 90 c0 00 00 00`; DX12 `0x141d59dd0`, DX11 `0x141d2ed90`) to make a compiler object, stores the effect at `compiler+0x30` (`0x141cdc6d9`), calls `compiler vt3(data, size)` compile, then per-technique PSO loop.
- **`0x141cdd660`** (1,347 B) is a bidirectional FileDB serializer: if `b[doc+0x40] != 0` it selects chunks by tag (`0x14009c350`) and reads them into the effect (`0x141cdd92e..`); if 0 it writes `"EffectFile"` and children (`0x141cdd929` onward: GlobalDefines `0x141ec398`, LocalDefines `0x141ec388`, Shaders, RenderStateBlocks, SamplerStateBlocks, CBs, Techniques).
- **Finalize `0x141e9ca70`** (1,849 B): called from `0x141e9c9d0` at `0x141e9ca19` and inline from `0x141e98e30` at `0x141e98f16`:
  - if effect `+0x150` already set → skip to callback; else finalizes sub-elements: `vt2` on render-state blocks (`+0x28`), sampler blocks (`+0x40`, job 43's `0x141d4dc50`), local CBs (`+0x108`), global CBs (`+0xd8`), `vt1` on techniques (`+0x58`); sets `effect+0x150 = 1` at `0x141e9cbb6`; if `+0x151 == 0` appends effect to manager `+0x1a8` vector; calls subscriber callbacks `+0x158` (`vt0`, `vt1`).
  - if task `+0x24 == 0` (source-compiled, not precompiled) at `0x141e9cc47`: builds cache filename `0x141e99d80`, path `manager+0xe0 + name`, serializes the effect into a FileDB doc via `0x141cdd660` in write mode at `0x141e9d0d0`, writes it with **`0x14009c9a0` (`rdsdk::CInOutBinary::WriteToFile`, log string `0x145050e68`)** at `0x141e9d0ec`, checks VFS (`0x140080740` at `0x141e9d10f`), inserts name into map `+0x1e8` (`0x141e9d350`), then task `vt0(1, ...)` completion at `0x141e9cfc7`. If `+0x24 != 0` (precompiled) this write is skipped.
- **`0x141e9c9d0`** (160 B): walks vector `+0x1c0`, for each task with ready byte `+0x10 != 0` calls `0x141e9ca70(manager, task)` and erases it (memmove), stopping after `limit` processed/iterated; base Update calls it with `settings[0x1462d7748]+0xdc`.
- **DX12 compiled-effect cache `+0x228` — `GetEffect 0x141d59e90`** (574 B): locks `+0x220`; searches map `[0x1462d7880]+0x228` by wstring effect name (node value `+0x40`); on miss allocates 0xa0 B (`0x1443d5968(160)` at `0x141d59f70`), constructs with **`0x141d63bc0(obj, name, 0, 1)`** at `0x141d59f89` (root-signature/effect binding state), inserts at `0x141d5a085`, returns. Consumers are the `.fxo` tree visitors: **`0x141d4a4c0`** (vtable `0x1451f3780` slot 4) looks up child name and stores the found compiled effect at node `+0x1a8` (`mov [r12+1a8h],r14` at `0x141d4a5ff`); **`LoadEffect 0x141d4a660`** (slot 5) builds root signature / passes. Root signature cache `+0x238`, static samplers `+0x248` and PSO descriptions are job 43 and §6 above.

### 6. Variant selection and shipped counts (1800 installed data, counted 2026-12-27)

- **Sources**: 89 `.fx` + 67 `.fxh` shipped (extracted with `anno_research 1800 files ... --out`, counts equal existing corpus).
- **Compiled effects**: **56,832 `.fxo`**, total **9,202,344,272 B** in `data1.rda` (index listing). Filenames split into **98 distinct hash2 families**: **80 families have hash2 = MD5 of a shipped `.fx` file bytes** (table below), **18 families have no `.fx` MD5** and are all exactly **96 containers each (1,728)** — these are the bytecode-less constant-layout containers noted in §1/§3 (matches the old 18 × 96 count; each container's DXBC absence was not re-checked here).
- **9 `.fx` files have no shipped `.fxo` family**: `eye_adaptation.fx`, `local_update_mask_blur.fx`, `misc_cubic2equi.fx`, `model_impostor.fx`, `model_vertex_anim.fx`, `model_video.fx`, `phoenix_gui.fx`, `prop_impostor.fx`, `prop_pebble.fx` (compiled from source on demand into the user precompiled cache; `prop_pebble.fx` MD5 `49dd4130...` matches 0 shipped `.fxo`).
- **Variants of the main effects** (count = number of `.fxo` files with that hash2):

| effect | hash2 | variants |
|---|---|---|
| `model_pbr.fx` | `4a1244e753c76896c72a17455381d41d` | **19,488** |
| `prop_plant.fx` | `7c74675df05904ff19ce0ca1d28ac378` | 6,336 |
| `decal_pbr.fx` | `2b1d34139449593fe9c2c2284c41bf31` | 5,184 |
| `model_water.fx` | `d36f8883bf558c58476c3242df9faad0` | 2,304 |
| `prop_simple_pbr.fx` | `0c20b1645c81a2a71a8d4dc21d4788fe` | 1,920 |
| `model_decal.fx` | `6c4ef152f94b2f42abd6307e1e3716bf` | 1,536 |
| `model_lowpoly.fx` | `2fced8d07e4e3325a08649ba25a9a873` | 1,440 |
| `model_glass.fx` | `d78451d7e1ba6434908ff004c0981362` | 1,344 |
| `model_cutout.fx` | `5ff440f75ba2cc5aa58090ca90359f3d` | 1,344 |
| `prop_terrain.fx` | `93882e14987352a7dac0c16d117287c4` | 1,056 |
| `cloth.fx` | `f45062ab03dd4271a92cdc94b947b0db` | 1,056 |
| `model_icon.fx` | `452432565f310da0ed728e3d6ed97c00` | 960 |
| `prop_grass.fx` | `454847e6b9b6dca6fc6590d4369ce27f` | 576 |
| `model_volume_cutout.fx` | `e4886617d73f6713170dc9b357a6fc00` | 288 |
| `decal_terrain.fx` | `358e92648ebabe58f51b4ed41f25a575` | 288 |
| `terrain.fx` | `8bff39b81936e693548f4a94531b7f6b` | 288 |

- **ShaderID table counts**: MODEL 14 records (ids 2,4,5,6,7,8,9,14,15,16,17,18,19,20), DECAL 2 records (1,2), CLOTH/BILLBOARD 1 constant each. Shipped materials (old `shared/engine/shaders-117-1800.md`, PROVEN data 27,591 materials in 7,927 `.cfg`): ShaderID 8 = 20,611; 1 = 3,506; 0 = 1,263 (cloth + billboard); 6 = 619; 5 = 575; 18 = 449; 7 = 217; 2 = 165 (98 MODEL glass + 67 DECAL terrain-baked); 14 = 162; 4 = 16; 17 = 5; 9 = 2; 16 = 1. Not re-counted in this job; table mapping was byte-verified.
- **What one shipped variant contains** (sample `1322b0ad..._0c20b164..._0032cebd....fxo`, 131,400 B, `prop_simple_pbr.fx`; `anno_bench tags` + strings):
  - **GlobalDefines**: 26 names, 19 values: `AA_SAMPLES=8`, `DIRECTX12` (empty), `DISABLE_CLUSTERED_SHADING` (empty), `DISABLE_EYE_ADAPTATION=1`, `DISABLE_GLOBAL_ILLUMINATION` (empty), `DISABLE_LSAO_SAMPLING` (empty), `DS_VERSION=51`, `DX_VERSION=120`, `FX_VERSION=51`, `GS_VERSION=51`, `HDR_ENABLED` (empty), `HS_VERSION=51`, `MSAA_ENABLED=1`, `PREZ_NORMAL_RT_ENABLED` (empty), `PS_VERSION=51`, `RD_FX_VERSION=0_131`, `SHADER_AA_SAMPLES=2`, `SHADER_LEAN=1`, `SHADER_QUALITY=1`, `USE_COMPLEX_LIGHTING` (empty), `VS_VERSION=51`, `ds_max=ds_5_1`, `gs_max=gs_5_1`, `hs_max=hs_5_1`, `ps_max=ps_5_1`, `vs_max=vs_5_1`.
  - **LocalDefines**: 3: `ENABLE_PROP_SHADOW_GPU_CULLING`, `DIFFUSE_ENABLED`, `NORMAL_ENABLED` (these select the compiled branches of `prop_simple_pbr.fx` / `model_common.fxh` / `functions_lighting_base.fxh`); shader node `vsPropShadow`; 11 RenderStateBlocks, 13 SamplerStateBlocks (job 43), 14 global CBs, 68 global resource constants.
  - A variant encodes one exact define set; which local defines a material produces is decided by the caller's vector when requesting the effect (see below), not by the manager.
- **Per-effect LocalDefines producers (examples, PROVEN)**: manager accepts vector arg4; examples: particle define assembly `0x141cb6f40` builds `PARTICLE_ADDITIVE`, `PARTICLE_ENABLE_SELF_OCCLUSION`, `PARTICLE_USE_SHADOWMAP`, `PARTICLE_ENABLE_LIGHTING`, `PARTICLE_MESH_PARTICLE`, `PARTICLE_REFRACTIVE` from particle material/draw state and calls `FindTechniqueSetByName` at `0x141cb75ae`; terrain registrar `0x141da5990` (existing §3/§4 lines 142/308); `NUM_BONES_PER_VERTEX` from `NumBonesPerVertex` in `0x141ca86b0`; other model/cloth/prop material callers among the 56 call sites build their vectors in their renderers; the complete per-family producer list remains UNKNOWN (matches old §3/§10 open item).
- **Techniques / passes / state blocks in shipped sources** (state block index comes from draw list `pass+0x1280`, job 34; state setup `0x141d4c330`, PSO build `0x141d4ba70`, existing §6):
  - `model_pbr.fx`: `ModelDefault` p0 (`sbModel` 0, `sbModelAlpha` 1, vsDefault(true)/psDefault(false)), p1 debug (`sbModel`, psDebug); `ModelReflection` p0 (`sbModelReflection`, `sbModelAlphaReflection`); `ModelScreenSpaceReflect`, `ModelSSRDepth` empty techniques (lines 209–263).
  - `model_decal.fx`: `Default` p0 (`sbModel` 0, `sbModelDecals` 1), `Reflection` p0 (`sbModelReflection`, `sbModelDecalsReflection`), `ScreenSpaceReflect`/`SSRDepth` empty (95–134).
  - `model_glass.fx`: `Default` p0 (`sbModelGlass` 0, `sbModelGlassAlpha` 1), `Reflection`/`ScreenSpaceReflect`/`SSRDepth` empty (242–269).
  - `model_water.fx`: `Default` p0 (`sbModel` 0, `sbModelWaterAlpha` 1), `Reflection` p0 (`sbModelReflection`, `sbModelAlphaReflection`), `ScreenSpaceReflect` p0 (`sbModelSSR`), `SSRDepth` p0 (`sbModelSSRDepth`) (781–839).
  - `prop_simple_pbr.fx`: `PropShadow` p0 (`sbProp`), `PropDefault` p0 (`sbProp` 0 without Z-prepass, `sbPropEqual` 1 with depth pre-pass, `sbPropAlpha` 2 blended), `PropNormalsDepth` (`sbPropNormalsDepth`), `PropForceAlpha` p0 `sbPropDepth` + p1 `sbPropForceAlpha`, `PropReflection` (`sbPropReflection`) (447–524). `prop_terrain.fx`: `PropShadow`, `PropDefault` (`sbProp` 0, `sbPropWithoutZPrePass` 1, `sbPropAlpha` 2), `PropNormalsDepth`, `PropForceAlpha`, `PropReflection` (799–845). `prop_plant.fx`: `PlantShadow`, `PlantDefault` (`sbPlant` 0, `sbPlantWithoutZPrePass` 1, `sbPlantAlpha` 2; p1 `sbPlant`), `PlantNormalsDepth` (1106–1150).
  - `decal_pbr.fx`: `TerrainDecal`, `TerrainDecalPreZ`, `TerrainDecalDepth`, `TerrainDecalCutoutDetailed` (2 passes: `sbCutOutMarkStencil` + `sbCutOutClearDepth`), `TerrainDecalDetailed` (`sbDecalDetailed`), `VehicleTrack`, `VehicleTrackDetailed`, `VehicleTrackDepth` (624–794; `DISPLACEMENT_MAPPING_ENABLED` changes detailed passes at 688/724). `decal_terrain.fx`: same families at 301–339.
  - `cloth.fx`: `Default` p0 (`sbCloth` 0, `sbClothAlpha` 1), `Reflection` p0 (`sbClothReflection`), `Obj2Shadow` p0 (`sbClothShadow`), `Line` p0 (`sbCloth`) (1035–1078).

### 7. What the viewer does today, what shipped effects drive that it omits or approximates, and what a 1:1 port needs

**Already aligned (PROVEN/read against current Rust):**
- ShaderID → `.fx` lookup in the installed exe matches §3 for all four owners; material fields are filtered by the effect template (`fields that count`, job 34).
- Texture sampler wrap/filter is being taken from job 43's 13 static samplers (see Claude's note under job 43); no duplication needed here.
- `rust/render/shaders/scene.frag` re-implements many shipped formulas with comments naming source functions/effects: parallax + self-shadowing (`model_pbr.fx` + `functions_parallax.fxh`), ShaderAA normal + BC7 fix + geometry gloss limit, glass fresnel/opacity/gloss, decal edge/aspect/UV direction, water fresnel/two-lobe sun/reflection mirror, dye/logo atlas, cloth ripples/damage (117), night glow, glow, PBR GGX/Fresnel/EnvIrradiance/complex-lighting cubemap path, cloud shadows and Poisson shadow taps. It is a **CLOSE/APPROXIMATE** port of the formulas, not the shipped effect.

**What the viewer does NOT get from CShaderManager (root cause of remaining differences):**
- **No `.fxo` read in Rust**: grep over `rust/` (2026-12-27) finds no `LocalDefines` / `GlobalDefines` read and no `FileDB` effect parser; `rust/files/src/shaders.rs:611` only scans `.fxo` **names** for Anno 117's `MATERIAL_ALPHA_REF`. Therefore the viewer never selects one of the 56,832 variants and never uses its compiled `GlobalDefines`/`LocalDefines` to choose branches. Variant-dependent branches that differ by settings/feature level (`SHADER_QUALITY`, `SHADER_AA_SAMPLES`, `MSAA_ENABLED`, `SHADER_LEAN`, `DISABLE_CLUSTERED_SHADING`, `DISABLE_LSAO_SAMPLING`, `DISABLE_GLOBAL_ILLUMINATION`, `DISABLE_EYE_ADAPTATION`, `HDR_ENABLED`, `USE_COMPLEX_LIGHTING`, `PREZ_NORMAL_RT_ENABLED`, `DIRECTX12`, `DX_VERSION=120`, `*_VERSION=51`, `*_max=5_1`) and variant-dependent local defines (`DIFFUSE_ENABLED`, `NORMAL_ENABLED`, `HEIGHT_MAP_ENABLED`, `SELF_SHADOWING_ENABLED`, `PARALLAX_MAPPING_ENABLED`, `DYE_MASK_ENABLED`, `GLOW_ENABLED`, `WIND_RIPPLES_ENABLED`, `NUM_BONES_PER_VERTEX`, `ENABLE_PROP_SHADOW_GPU_CULLING`, particle defines, etc.) are replaced by the viewer's own dynamic uniform switches (e.g. `u_has_parallax`, `u_has_ssao`, `u_ripple_on`, `u_lamp_cells`, `u_water_detail`). Differences appear wherever the variant the game picked took another branch than the viewer's runtime assumption (e.g. clustered vs unclustered lighting, LSAO/GI sampling on/off, HDR/linear output, lean shader).
- **No shipped technique/pass/state/pipeline**: the viewer does not read `.fxo` Techniques/Passes/StateBlocks/root signatures; its renderer has its own passes and states. Not represented from shipped effects: the `Reflection`, `ScreenSpaceReflect`, `SSRDepth`, `PropShadow`, `PropNormalsDepth`, `PropForceAlpha`, decal `PreZ/Depth/CutoutStencil` passes, the state-block index from draw list `pass+0x1280` (job 34), prop `sbPropEqual` depth-prepass state (`prop_simple_pbr.fx:472`), and the GPU-culling compute effects `model_culler.fx`, `prop_culler.fx`, `prop_visibility.fx` (Optimization map items 33/34 note these are not implemented; `ENABLE_MODEL_SHADOW_GPU_CULLING` / `ENABLE_PROP_SHADOW_GPU_CULLING` are absent from `rust/`). The game also skips a draw whose PSO byte `+0x54` is 0 instead of drawing it (Optimization map "A draw whose pipeline is not there yet"); the viewer's `Renderer::waits` is its own rule.
- **Shipped branches whose define identifiers do not occur in `rust/` at all** (grep 0 hits, 2026-12-27; each is compiled into some shipped variant or `.fx`):
  - `WATER_REFRACTION_ENABLED` (`model_glass.fx:46`, `model_water.fx:17`; `functions_pbr_lighting.fxh:218`): glass/water refraction uses `cColorBufferCopy`, `cDepthBufferCopy`, `cWaterDistortion`, `cRefractDepthOffsets`; viewer has no glass refraction path (`u_kind==2` only fresnel/opacity/env reflection in `scene.frag`). (Water refraction distortion/SSR are listed as not ported in the water passage of `shared/engine/shaders-117-1800.md`.)
    **Corrected (renderer and archives chats, 2026-12-27): glass does not refract.** `model_glass.fx` switches the define on, but its only pass uses its own `psDefault`
    (:118 to :224, pass at :255), which never calls `psBaseOutput`, where `AddWaterRefraction` is. It works out reflection and a Fresnel alpha, as the viewer does.
  - `ENABLE_SCREEN_SPACE_REFLECTIONS` (`model_water.fx:16`, `functions_pbr_lighting.fxh:191+`): SSR blend into environment radiance (`posteffect_ssr.fx` chain) is not run; viewer uses static cube/mirror only.
  - `APPLY_WATER_PUDDLES` (`decal_pbr.fx:10`, `street.fx:9`, `functions_pbr.fxh:217` → `ApplyPuddles`): puddle branch of decals/streets missing.
  - `VOLUME_DAMAGE_EFFECT` (`functions_pbr.fxh:223` `ApplyModelDamage`; `model_lowpoly.fx:4` says it is defined by C++ code; 1800 damage byte job 35): model damage darkening/impact mask not applied by viewer (only cloth damage exists).
  - `DISPLACEMENT_MAPPING_ENABLED` (`decal_pbr.fx:49`, detailed passes 688/724): displacement-mapped decal technique not mirrored.
  - `BRDF_TRANSLUCENCY` (`functions_lighting_base.fxh:131/243`), `ENABLE_CLUSTERED_DECALS` / `BRDF_FIX_NORMALMAP_LIGHT_LEAKS` (`functions_lighting_base.fxh:77`, 1008), `BRDF_DISABLE_METALLIC` (`model_water.fx:22`, `prop_plant.fx:20`), `BRDF_MANUAL_SHADOW`, `MANUAL_SHADOW_PARTIION_CLIPPING`, `FAST_DX12_MODEL_RENDER_PATH` (`model_base.fxh:78`), `SKIPPED_DEPTH_PRE_PASS` (`model_vertex_anim.fx:46`), `PREZ_NORMAL_RT_ENABLED`, `SHADER_LEAN`, `HDR_ENABLED`.
  - Explicit `CLOSE` comments in `scene.frag`: cloth is mixed by holes as in 117 instead of `cloth.fx psClothTransparent` for 1800; a decal's normal over another decal uses its own flat ground/wall, not the decal below; parallax fade of decals is per-dot instead of one distance per decal.
- **Effects drawn by the viewer's own GLSL instead of their shipped `.fxo`**: particles (`particle.fx` with 6 LocalDefines from `0x141cb6f40`), ghosts (`ghost.fx`, 25 techniques), post chain (`finish.frag`/`bloom_1800`/`grade` vs `posteffect_aa_bloom.fx`, `posteffect_colorgrade.fx`, `posteffect_ssr.fx`, lens flare/god rays/DOF/motion blur/colorize/etc.), `terrain.fx`, `street.fx`, `environment.fx`, `underwater.fx`, reflection passes. These remain APPROXIMATE until shipped effects are executed.

**What a 1:1 port needs (without writing code now):**
1. **Load and select the shipped `.fxo`**: read FileDB v3 `EffectFile` from `data/shaders/cache/<hash1>_<hash2>_<hash3>.fxo` (or user precompiled); compute the cache name as `0x141e99d80` does (global include hash + per-stem hash + MD5 of `stem|variant|globals|locals` in `0x141db4be0` order, `|` separated, names `NAME=VALUE`, `;` between entries); match the exact `GlobalDefines`/`LocalDefines` of the requested variant. For the 9 `.fx` with no shipped family and for missing variants, compile the `.fx` with the same define list and include hash; handle the 1,728 constant-layout containers with no shader bytecode (their bytecode-less role).
2. **Build define lists from the engine's rules, not typed tables**: global from `InitQualityDefines 0x141e98260` (quality/AA/MSAA/LOD/eye adaptation/lean/tool debug), `SetShaderModelDefines 0x141d581e0` (DIRECTX12/11, feature level 0xb000/0xb100/0xc000/0xc100, DX/stage versions, `*_max`), and the setting rules of `0x141e78ef0` (clustered/HDR/complex lighting); local from each caller's rule (material template fields + `NUM_BONES_PER_VERTEX`, particle states `0x141cb6f40`, terrain registrar `0x141da5990`, draw/material states).
3. **Use the `.fxo` pipeline**: DX11/DX12 shader stages per technique/pass (DXBC SM5.0/5.1), root signature, 13 static samplers (job 43), input layout, render state blocks selected by state index at pass `+0x1280` (job 34) and sides (Claude's section); create/cache the PSO per pass and follow the game's readiness rule (skip draw while byte `+0x54 == 0`). Run every technique the frame graph uses: default, shadow, reflection, SSR depth/screen-space reflect, normals/depth pre-pass, force-alpha, decal pre-Z/depth/cutout; plus the compute culling effects if the GPU-cull paths are to be 1:1.
4. **Bind by `.fxo` metadata**: all global/local constant buffers, resource constants and descriptor tables with engine-written values; upload cbuffer matrices transposed (column-major); feed only material fields declared by the effect template; samples from the global sampler slots; use the engine's placeholder/fallback rules for missing maps.
5. **Replace own GLSL per effect, keep own only for allowed shows**: port `scene.frag`/`finish.frag`/particles/ghost/etc. to shipped effects one by one, counting and logging every effect/variant not found; keep viewer-own GLSL only for show/film-camera looks (allowed typed looks). The branch list in this section is the checklist of visible differences to close.

### 8. UNKNOWN / not checked (job 13)

- **`CShaderIncludes+0x50` (hash1)**: value constant `1322b0adf14ac311be950389d1a13dc9` in all shipped `.fxo`; string read at `[manager+0x48]+0x50`; writer/algorithm not traced (old §3 also NOT FOUND). **Hash2**: stored in `CShaderIncludes` map `+0x40`, matches MD5 of `.fx` bytes for 80/89 `.fx`; how included `.fxh` contents enter it is UNKNOWN.
- **Variant string arg5** (stored `EffectFile+0xb8`): every caller read passes the empty literal `0x14504cb43`; any non-empty producer UNKNOWN. Exact meaning of `arg6` beyond storage in `+0x152` and use as request flag `(arg6+0x10)|2` / PSO immediate-vs-job flag UNKNOWN (old Optimization map says writer of effect+0x152's meaning not further traced).
- **Per-family LocalDefines producers** for model/cloth/prop/decal materials: only particle (`0x141cb6f40`), terrain (`0x141da5990`) and `NUM_BONES_PER_VERTEX` (`0x141ca86b0`) are decoded; the other material callers among the 56 `FindTechniqueSetByName` call sites were not followed. Who sets the load task's `+0x24` (precompiled vs save-back flag) before `0x141e98e30` is UNKNOWN. What sets reload flags `+0x1f8` / byte `+0x1f9` (SHADER_LEAN toggle) and the writer of settings `+0x1b0&0x20` etc. UNKNOWN (old §3/§4 open).
- **Directory fields `+0x80` and `+0xa0`**: initialized in ctor; `+0x80` is scanned for `*.fxo` into map `+0x1d8` and `+0xe0` into `+0x1e8`, but the writers of `+0x80`/`+0xa0` were not found in the functions read (UNKNOWN); as shipped `+0xc0/+0xe0/+0x100/+0x120/+0x140/+0x160` are `<app>/data/shaders/`.
- **DX11 manager** (`0x290` B, vtables `0x1451f4648`/`0x1451f4e08`, global `0x1462bc628`, object `+0x200` vtable `0x1451f45b8`, eight vectors `+0x208..+0x278`) only ctor/factory read; its 14 non-base slots and compiler vtable `0x141d2ed90` not decoded. DX12 is the executed path.
- **Shipped `.fxo` survey**: only one full sample (`prop_simple_pbr` variant) had defines/state counts read; the other 56,831 were counted by filename family/size only. Exact distribution of LocalDefines/GlobalDefines over variants, root-signature blobs, and how the 18 hash2 families map to effect names are UNKNOWN. PSO cache/creator (`+0x200`, `+0x238`, `pso_cache.xml`) details rest on existing §6–§7 and Optimization map, not re-derived here.
- **Viewer comparison**: no picture made or compared in this job; the difference list comes from reading shipped `.fx`/`.fxh` sources, the exe, and grepping `rust/` for define names/implementations. A visual per-effect comparison (A/B with a game frame or per-branch instrumentation) was not done.

## CMaterialManager (type id 5; RTTI ZHO, per-API ZHR DX11 / ZFU DX12), material declarations in `.fx`, material instances and parameter packing (job 14, 2026-12-27, 1800)

Build and evidence: installed `Anno1800.exe` (`Bin\Win64\Anno1800.exe`, 430,808,600 B, MD5 `0b7edc7a7b1e1ce32ead3745c2cac177`, byte-identical to `tools\Anno1800.exe`) and the shipped 1800 archives. Every address, byte and offset below was re-read in this installed build; **PROVEN** unless marked **INFERRED**/**UNKNOWN**/**NOT PRESENT**. This section extends and corrects three points of the job 13 section: (a) the first argument of `0x141e7ba20` is a scratch `std::wstring`, its out pointer is `mat+0x70` (`Material**`); (b) the variant string argument of `CShaderManager::FindTechniqueSetByName` is the `.cfg` `VertexFormat` (`0x141ec8270` → `0x141e9b9b0`), not only the empty literal; (c) `EffectFile+0xf0` is the template constant-buffer vector (`TemplateConstantBuffers`).

### 1. Class identity, factory case 5, RTTI names, globals, constructors

- **RTTI names (PROVEN from MSVC COL → TypeDescriptor at vtable-8):** base `CMaterialManager` **`ZHO`**: primary `0x1452079a0`, secondary `0x145207a80`; **DX11 `ZHR`**: `0x1451f4730` / `0x1451f45c8`; **DX12 `ZFU`**: `0x1451f2e40` / `0x1451f2f20`. The embedded 0x20-byte pool object at manager `+0x88` has RTTI **`ZET`** (DX12, vtable `0x1451f1d58`) / **`ZHP`** (DX11, vtable `0x1451f1f78`). The runtime material objects have RTTI **`ZHQ`** (base, `0x145206b30`), **`ZHT`** (DX11, `0x1451f1af8`), **`ZFT`** (DX12, `0x1451f32b0`). Material parser object: **`ZRN`** (`0x145206ae8`); preprocessor callback object: `ZQA` (`0x145203090`).
- **DX12 factory case 5 (PROVEN):** in `CRenderEngine12::CreateManager` `0x141d378e0`, case 5 at `0x141d37d01`: `B9 C0 00 00 00` (`mov ecx,0xC0`) allocates **0xC0 B** via `0x1443d5968`, calls base ctor **`0x141e7a360`** at `0x141d37d16` (`E8 45 26 14 00`), overwrites primary vtable **`0x1451f2e40`** at `0x141d37d1c` (`48 8D 05 1D B1 4B 03` / `48 89 07`) and secondary **`0x1451f2f20`** at `0x141d37d26` (`48 8D 05 F3 B1 4B 03` / `48 89 47 08`), zeroes `+0x90..+0xB8`, allocates the 0x20-byte pool object at `+0x88` (`0x141d37d5a`, vtable **`0x1451f1d58`** at `0x141d37d75`).
- **DX11 factory case 5 (PROVEN):** in `0x141d1d0b0`, case 5 at `0x141d1d37f`: `B9 C0 00 00 00` → `0x1443d5968(0xC0)`, ctor `0x141e7a360` at `0x141d1d394`, primary vtable **`0x1451f4730`** (`0x141d1d39a`), secondary **`0x1451f45c8`** (`0x141d1d3a4`), pool object at `+0x88` with vtable **`0x1451f1f78`** (`0x141d1d3ec`).
- **Common factory `0x141c3dd70`:** case 5 is the default arm (`0x141c3e888` holds `5A E8 C3 01` → `0x141c3e85a`, returns `r14=0`). Type id 5 is created only by the two API factories.
- **Base ctor `0x141e7a360` (352 B):** temporarily installs base ZJS/REZ vtables (`0x145207908`, `0x1452a4d98`), then primary `0x1452079a0` at `0x141e7a409` and secondary `0x145207a80` at `0x141e7a413`. Writes name `"CMaterialManager"` (`0x14520b5b0`) as a 0x20-byte `std::string` at `+0x10` (`0x14004f460` at `0x141e7a3f9`, len `0x10`). Allocates sentinels: `+0x30` 72-byte-node map container, `+0x48` 72-byte-node map container (effect-path → template; see §3), `+0x60` and `+0x70` 40-byte-node set/map containers (material registration; §5). Zeroes `+0x40`, `+0x50`, `+0x58` (parser), `+0x68`, `+0x78`, `+0x80`. Stores global **`[0x1462bc7a8] = this`** at `0x141e7a4a0` (`48 89 35 01 23 44 04`); dtor/cleanup clears it at `0x141e7a524`.
- **Manager object fields (0xC0 B):**

| offset | type / meaning |
|---|---|
| `+0x00/+0x08` | primary / secondary vtable (ZHO base, overridden to ZHR/ZFU in factory) |
| `+0x10` | `std::string` name `"CMaterialManager"` (0x20 B; `+0x20` size, `+0x28` cap) |
| `+0x30` | map container sentinel (72-byte node); no reader found in the decoded methods and not destroyed by `0x141e7a500` (which destroys `+0x70`, `+0x60`, `+0x48` only) — **UNKNOWN** |
| `+0x40` | u32 map size/count for `+0x30` |
| `+0x48` | `std::map<std::wstring, Template*>` (72-byte node, key at `+0x20`, value at `+0x40`): normalized effect path → 64-byte material template |
| `+0x50` | u32 map size/count for `+0x48` |
| `+0x58` | parser object `ZRN*` (0x68 B, vtable `0x145206ae8`), created in slot 3 |
| `+0x60` | set/map container (40-byte node) of materials; iterated by slot 8, inserted by material vt1 (`0x141d5bb10`) |
| `+0x68` | u32 count for `+0x60` |
| `+0x70` | set/map container (40-byte node) of materials; inserted by `0x141d5bb70`/`0x141ec8e50`/`0x141d5bb10` |
| `+0x78` | u32 count for `+0x70` |
| `+0x80` | 8-byte wrapper → 48-byte name/debug object whose `+0x28` is the 17-byte char buffer `"CMaterialManager"` (`0x1443f16a0`, created in slot 3) |
| `+0x88` | pool object `ZET*` (DX12) / `ZHP*` (DX11), 0x20 B, vtable at `+0x00`, block vector `+0x08/+0x10/+0x18` |
| `+0x90/+0x98/+0xA0` | vector of recycled (`Material*`, 8 B each) instances; `+0xA0` cap |
| `+0xA8/+0xB0/+0xB8` | vector of live `Material*` instances; `+0xB8` cap |

- **Manager primary vtables (27 slots, all three APIs):** slot 0 dtor (base `0x141e7a4c0`, DX11 `0x141d2d650`, DX12 `0x141d576e0`); slot 3 Create **`0x141e7a5a0`** (same in all three); slot 4 Release (base `0x141e7a710`, DX11/DX12 `0x141d2d6b0`); slot 8 **`0x141e7a870`**; slots 1,2,5,6,7,9,10,12..14,15..17 are stubs (`0x14004ee00` `C2 00 00` ret 0 / no-op; `0x14006b010` `B0 01 C3` mov al,1; `0x140068c00` `33 C0 C3` xor eax,eax; `0x14004ee00` at slot 6/7/9/10 etc; `0x140068c00` at 11/15/16/17); slots **18..22** shared: `0x141e7aab0`, `0x141e7bdb0`, `0x141e7c100`, `0x141e7c1a0`, `0x141e7c420`; slot **23** `0x141d2d760` (live material count `(q[+0xB0]-q[+0xA8])>>3`) shared; slot **24** DX12 `0x141d57740` / DX11 `0x141d2d780` / base stub `0x1443d7da0`; slot **25** DX12 `0x141d57850` / DX11 `0x141d2d890` / base stub; slot **26** `0x141d2d970` (`q[q[+0xA8]+index*8]`) shared. Secondary vtable (15 slots): slot 0 dtor thunk, slot 6 **`0x141e7a9f0`** (parser completion), slot 1 `0x141fbef30`, slot 10 `0x141fbefc0`, slots 12/14 `0x1400783c0`, rest stubs.
- **Dtor/cleanup:** API dtor calls `0x140cba270(this+0x88)` (frees pool object) then base cleanup `0x141e7a500` (clears global `0x1462bc7a8`, destroys `+0x70`, `+0x60`, `+0x48` maps, resets vtables to ZJS `0x145207908`). Base slot 4 `0x141e7a710` destroys the `+0x48` map (each 64-B template via `0x141f0e2b0(+0x28)` vector dtor + `0x14004ee50` string dtor + `0x1443d6500`), releases the `+0x80` name object, destroys parser at `+0x58` (vt0), frees it.

### 2. Per-API runtime material classes (ZHQ / ZHT / ZFT), pool and layout

- **Material constructors:** base **`0x141ec7fc0`** (675 B, installs ZHQ `0x145206b30`), DX11 **`0x141d7c750`** (vtable `0x1451f1af8`), DX12 **`0x141d7c940`** (vtable `0x1451f32b0`, additionally zeroes `+0x90..+0xC8`). Pool object slots: `ZET` (DX12) slot 1 **`0x141d72a20`**: allocates `0x3608` B = 8 + **64 × 0xD8 (216 B)** material instances, constructs each with `0x141d7c940`; slot 9 `0x141d6f540` frees a block (`0x1443d619c(stride 0xD8)` + free base). `ZHP` (DX11) slot 1 **`0x141d71a20`**: allocates `0x2608` B = 8 + **64 × 0x98 (152 B)**, ctor `0x141d7c750`; slot 9 `0x141d6f3a0` (`0x1443d619c(stride 0x98)`). `ZET` slot 7 `0x141d72af0` inserts freed objects into a map; slot 4 `0x141d71af0` reports `((end-begin)>>3)*9728` (DX11). Blocks are 8-byte count header + array.
- **Manager slots 23–26 are the instance pool API:** slot 24 returns a free instance: DX12 **`0x141d57740`** pops the `+0x90` stack or refills from `ZET.vt1` (count 64, stride **0xD8**), pushes to live vector `+0xA8`, writes live index at `Material+0xD0`; DX11 **`0x141d2d780`** same with stride **0x98** and index at **`Material+0x90`**. Slot 25 (`0x141d57850` DX12 / `0x141d2d890` DX11) validates the index against live vector, pushes back to free stack, swap-removes from live and patches the moved instance's index. Slot 26 `0x141d2d970` gets live[i]. Slot 8 `0x141e7a870` walks `+0x60` calling material vt5 (`0x141d5bbb0`/`0x141ec8e80`), then walks `+0x70` calling vt6 (`0x141d5c270`/`0x141ec93e0`) and erases entries where vt6 returns 0 (manager tick/GC; exact caller of the virtual slot not traced).
- **Material instance layout (`Material*`, 0xD8 DX12 / 0x98 DX11):**

| offset | type / meaning |
|---|---|
| `+0x00` | vtable ZHQ (`0x145206b30`) / ZHT (`0x1451f1af8`) / ZFT (`0x1451f32b0`) |
| `+0x08` | `Template*` (64 B, see §3); its first member is the effect path `std::wstring` |
| `+0x10/+0x18/+0x20` | vector of **0x40-byte parameter entries** (one per template parameter; see §4) |
| `+0x28` | `EffectFile*` of the requested variant (CShaderManager cache record); refcount `+0x154`, subscriber list `+0x158..+0x160` |
| `+0x30/+0x38/+0x40` | vector of **0x40-byte local defines** (`std::string name` 0x20 + `std::string value` 0x20) |
| `+0x48` | `std::string` **variant** = `.cfg` `VertexFormat` (size `+0x58`, cap `+0x60`); copied by `0x141ec9760` |
| `+0x68` | owner pointer (arg4 of `0x141e7ba20`; owner vt1 queried by material vt2 `0x141ec94d0`) |
| `+0x70` | flags byte: bit0 = has defines / define value changed; bit1 = variant/field changed; bit2 = prepared (bindings resolved, set by `0x141ec8e80` `|4`); bit3 = passed as `arg6` to `FindTechniqueSetByName` (`(flags>>3)&1`), cleared at creation `&0xF7`; bit4 = textures-ready cache (get/set by `0x141ec9c20`); bit5 = `DisableReviveDistance` (cfg override in `0x141ec99b0`); bits6–7 preserved by base ctor (`&0xC0`). Finalize clears bits 0,1,2,4 (`&=0xE8`). |
| `+0x78/+0x80/+0x88` | vector of **0x20-byte section bind records** (one per template material declaration): `+0x00` EffectFile CB pointer (`cbMaterial<X>`), `+0x08/+0x10/+0x18` CPU data vector (16-aligned, zero-filled, sized `align16(*(u32*)(cb+0x40))`) |
| `+0x90` (DX12) | descriptor slot/base index from shared-constants/descriptor manager (`[0x1462bc5f0]+0x108`) |
| `+0x98/+0xA0/+0xA8` (DX12) | vector of 0x18-byte texture descriptor records `{+0x00 GPU handle?, +0x08 ptr, +0x10 dirty byte}` (zeroed at `0x141d5bbb0`, dirty set by slot 8) |
| `+0xB0/+0xB8/+0xC0` (DX12) | vector of 8-byte texture handles/indices per texture parameter (0 = default texture view `[[0x1462bc5f0]+0x148]`); built by ZFT slot 6 `0x141d5c270` |
| `+0xC8/+0xC9` (DX12) | bytes/word: descriptor dirty flag (`+0xC8`, set by slot 4/6/8) and scratch byte (`+0xC9`) |
| `+0x90` (DX11) / `+0xD0` (DX12) | u32 pool/live index |

- **Material vtables (9 slots ZFT/ZHT/ZHQ):**

| slot | DX12 ZFT `0x1451f32b0` | DX11 ZHT `0x1451f1af8` | base ZHQ `0x145206b30` |
|---|---|---|---|
| 0 | `0x141d5baa0` dtor (0x141d5c9e0, clears values, frees `+0x78`, flags `&0xEB`) | `0x141ec9420` dtor | `0x141ec9420` |
| 1 | `0x141d5bb10` if effect `+0x150` finalized, insert material into manager `+0x60` and `+0x70` | same `0x141d5bb10` | same |
| 2 | `0x141ec94d0` owner `[+0x68].vt1()` | same | same |
| 3 | `0x141d5ba70` (reset: `0x141d5c9e0` + `0x141ec97c0`) | `0x141ec97c0` (releases effect ref/subscriber, clears flags, frees textures) | `0x141ec97c0` |
| 4 | `0x141d5bb70` insert into manager `+0x70`, `+0xC8=1` | `0x141ec8e50` insert into manager `+0x70` | same |
| 5 | `0x141d5bbb0` prepare (calls base `0x141ec8e80`, then builds DX12 descriptor vectors) | `0x141ec8e80` prepare bindings + CPU buffers | same |
| 6 | `0x141d5c270` finalize/readiness + build bindless descriptors | `0x141ec93e0` finalize/readiness | same |
| 7 | `0x141d5c8f0` bind/update textures + context `+0x2a8` | `0x141d2fc10` bind/update textures | `0x1443d7da0` stub |
| 8 | `0x141d5cb60` write value then mark DX12 descriptor record dirty | `0x141eca7e0` write value into CPU cbuffer | same |

(Both tables were read slot by slot from `0x1451f32b0`, `0x1451f1af8`, `0x145206b30`; ZHQ slot 7 = `0x1443d7da0` stub.)

### 3. Material declarations are inline in `.fx`/`.fxh` (no `.fxm` in Anno 1800)

- **No `.fxm` shipped:** `anno_research 1800 files <maindata> .fxm` returns 0 files (**NOT PRESENT** in 1800; 117's 23 `.fxm` classes do not exist here). 1800 declares materials **inside effects and included `.fxh` files**: `material mXxx { Category ...; define NAME {...}; <type> NAME {...}; ... }`, e.g. `model_frame_cycle.fx:13` (`mFrameCycle`), `model_materials.fxh:43` (`mModelCommon`), `cloth.fx:22` (`mCloth`), `model_pbr.fx` includes `functions_pbr.fxh` (`mPhysicallyBasedSubstance`) and `model_materials.fxh`. Each effect's preprocessed source can therefore declare **several** material blocks (template sections), each binding one `cbMaterial<X>` constant buffer.
- **Raw shipped census (extracted 156 files = 89 `.fx` + 67 `.fxh`, 2,284,401 B, same corpus as job 13):** **24 `material` blocks / 23 unique names / 278 declarations** (raw, all `#ifdef` arms). `mPropSimple` is declared twice identically (`prop_impostor.fx:184`, `prop_simple_pbr.fx:53`). The viewer's preprocessed schema count in `docs/shared/engine/shaders-117-1800.md` is 22 definitions / 265 parameters (preprocessor removes inactive arms; e.g. `model_pbr.fx:14-15` defines `DISABLE_GLOSS_FACTOR` and `DISABLE_MODEL_OPACITY` before including `model_materials.fxh`, so its `mModelCommon` template omits `cGlossinessFactor` and `cOpacity`). Declaration kinds raw: 70 `define`, 55 `Texture2D`, 105 float, 23 bool, 17 color, 6 int, 1 float2, 1 float4 (`int2/int3/float3/Texture1D/3D/Cube` occur in the grammar but not in shipped declarations).
- **Create slot 3 `0x141e7a5a0` (355 B, same for ZHO/ZHR/ZFU):** builds +0x80 name wrapper; allocates parser object 0x68 B (`ZRN` vtable `0x145206ae8`) and preprocessor 0x1A0 B via `0x1423aff50(parser+0x60, callbacks 0x145203090 …)`; stores parser at manager `+0x58`; calls scan **`0x141e7acc0`** at `0x141e7a6ee`. Returns 1.
- **Scan `0x141e7acc0` (3,416 B):** enumerates `data/shaders/fx/*.fx` (or precompiled dir from shader manager `+0x60` + `0x14007a6d0`, format strings `0x14520b5c8`/`0x14520b5f0`), normalizes each path (lowercase via `0x140053610`, `\`→`/`), allocates a **64-byte template** per effect, inserts `path → template` into manager map `+0x48` (node value at `+0x40`), and submits an async resource load `0x141f78490([0x1462da2d8], path, manager+8, 0, template, 113, 3)` at `0x141e7b592`. `Template` layout: `+0x00 std::wstring` normalized effect path; `+0x20` i32 cache (set to -1 at creation; slot 19 count cache), `+0x24` i32 cache (slot 20 texture count); `+0x28/+0x30/+0x38` vector of **0x38-byte section records**: `+0x00 std::wstring material name` (e.g. `mModelCommon`), `+0x20/+0x28/+0x30` vector of **0x110-byte parameter records**.
- **Load completion & parse:** VFS callback invokes material manager secondary slot 6 **`0x141e7a9f0`** (177 B): requires `[req+0x41] != 0` and `[req+0x40] != 0`; reads source pointer `[req+0x38]` and length `i[[req+0x38]+8]`; calls parser vt3 **`0x141ecb4a0(parser, data, len, template=[req+0x58], path=req+0x10)`** at `0x141e7aa75`.
- **Parser object `ZRN` (`0x145206ae8`, 4 slots):** slot 0 `0x141ecb330` dtor; slot 1 `0x141ecb790` → generic tree walker `0x1423afbe0`; slot 2 **`0x141ecb7a0`** (3,449 B) material AST visitor; slot 3 **`0x141ecb4a0`** (752 B) Parse. Fields: `+0x30` input stream, `+0x38` token stream, `+0x40` lexer, `+0x48` parser, `+0x50` template, `+0x58` current section, `+0x60` preprocessor object.
- **`0x141ecb4a0` flow:** preprocess source+length+path via **`0x1423b03c0`** at `0x141ecb4db` (same `ParserEngine` preprocessor; includes resolved by the two callbacks; no predefined defines, only `#define`s in the `.fx` and its includes); on failure cleanup + return 0. On success builds ANTLR input stream (`"Input"`), **`ANTLRMaterialLexerNewSSD 0x141f59ac0`** at `0x141ecb5f1`, token stream `0x14fa44540`, **`ANTLRMaterialParserNewSSD 0x141f5c280`** at `0x141ecb64a`, runs top rule at `0x141ecb65f`, checks tree non-null and lexer/parser error counters (`+0x34`) == 0, calls `parser.vt1(parser, tree, root)` at `0x141ecb6af` (→ `0x141ecb790` → `0x1423afbe0` visits every node through parser vt2 `0x141ecb7a0`), then cleans up and returns 1. Material grammar tokens (`MTK_*`, 57 names, table `0x145f09bc0`; vocabulary string `0x14521db90`): `material, category, define, bool, int, int2, int3, float, float2, float3, float4, color, Texture1D/2D/3D/Cube, type, name, desc, min, max, default, step`. There is **no `Min`/`Max`/`Step` runtime consumer** found for an edited material value (only stored in the parameter record); `default` becomes the template value merged under `.cfg`/`.prp` values.
- **Tree walk `0x141ecb7a0` node handlers (token ids from token-name table `0x145f09bc0`):**
  - id 32 **`MTK_MATERIAL`** (`0x141ecbe15`): appends a new 0x38 section record; stores child(0) text (e.g. `mModelCommon`) as section `+0x00 std::wstring`; sets parser `+0x58` = current section.
  - id 8 **`MTK_CATEGORY_PROPERTY`** (`0x141ecc384`): appends a 0x110 parameter to current section with `+0x00/+0x20/+0x40` = `Category` name, `+0x60 = 0`, `+0x68 = ""`, `+0x88 = 1`, value type **9** (ASCII string) and value = name (e.g. `Common`).
  - id 53 **`MTK_TEXTURE_PROPERTY`** (`0x141ecb7f7`): parses `Texture1D/2D/3D/Cube <name> { name, desc, default, define }`; type token 49..52 → type id 10..13 (parser then stores the value as type **14**, wide path, converting the default `"..."` UTF-8 string via `MultiByteToWideChar` `0x141ecc915`); `define = X` text goes to `+0x68`.
  - id 39 **`MTK_NUMERIC_PROPERTY`** (`0x141ecbaab`): `bool/int/int2/int3/float/float2/float3/float4/color <name> { name, desc, type, min, max, default, step, define }` → `0x141ecc520`.
  - id 14 **`MTK_DEFINE_PROPERTY`** (`0x141ecbf2e`): `define <NAME> { type, name, desc, min, max, default }` → `0x141ecc520` with `is_define=1`; type token 7/28/26/27/22/19/20/21/10 → value type 0..8.
  - `0x141ecc520` (1,268 B) fills one 0x110 record: writes name `+0x00`, display name `+0x20`, desc `+0x40`, `is_define +0x60`, dependency `+0x68`, default-literal byte `+0x88` (1 if default token text is `true` or no default node, else 0; used by restore/compare `0x141eca620`/`0x141eca310`), default value `+0x90`, min `+0xb0`, max `+0xd0`, step/extra `+0xf0`; value type stored in each value block at `+0x18` (`+0xa8`, `+0xc8`, `+0xe8`, `+0x108`). Type-id mapping from token types at `0x141eccae0`: `MTK_BOOL_TYPE(7)`→0, `MTK_INT_TYPE(28)`→1, `MTK_INT2_TYPE(26)`→2, `MTK_INT3_TYPE(27)`→3, `MTK_FLOAT_TYPE(22)`→4, `MTK_FLOAT2_TYPE(19)`→5, `MTK_FLOAT3_TYPE(20)`→6, `MTK_FLOAT4_TYPE(21)`→7, `MTK_COLOR_TYPE(10)`→8, `MTK_CATEGORY_TYPE(9)`→9, texture tokens 49..52→10..13, else 15.
- **Value types (from `0x141ecd1f0`, `0x141ecd7f0`, `0x141eca7e0`):** 0 bool, 1 int, 2 int2, 3 int3, 4 float, 5 float2, 6 float3, 7 float4, 8 color (RGB, 3 floats), 9 ASCII/UTF-8 string (char*), 10..13 Texture1D/2D/3D/Cube (parse-time; converted to 14), 14 wide-string path (texture file; stored `wchar_t*`), 15 unset. Min/max/step/default are stored per type; vector keys split in `.cfg` with `.x/.y/.z/.w` (strings `0x14520db80`, `0x14520dbfc`, `0x14520dc00`, `0x14520dc04`) and color with `.r/.g/.b` (`0x14520dc08`, `0x14520dbbc`, `0x14520dbc0`), read by `0x141ecd7f0` (`0x141ecd85a..0x141ecdf9e`).
- **Template refresh from CShaderManager (slot 18 `0x141e7aab0`, 518 B):** CShaderManager's secondary vtable slot 11 **`0x141e98f90`** checks `[effect+0x41] != 0` and calls manager primary slot 18 at `0x141e98fcc` (`FF 90 90 00 00 00`, `rcx=[0x1462bc7a8]`, `rdx=effect request`). Slot 18 looks up `+0x48` map by `req+0x10`, allocates a fresh 64-byte template `r2`, copies the old template's path string, sets `req+0x50=0`, `req+0x58=r2`, parses via secondary vt6 `0x141e7a9f0`, then for every live material (slots 23/26) whose `+0x08 == old template` snapshots values (`0x141ec9cb0`), resets material (`vt3(material,0)`), re-copies defaults from `r2` (`0x141ec9580`), restores user values (`0x141eca310`), finalizes (`0x141ec8270`); finally replaces map value `+0x40 = r2` and frees old template (vector dtor `0x141f0e2b0(old+0x28)`, string dtor `0x14004ee50(old)`, free). This is the engine's template hot-update path; the trigger of the CShaderManager callback is job 13 §4–5 (reload/effect loaded).

### 4. Material instances from `.cfg` (and `.prp`), defaults merged under config values, option/define flags

- **`.cfg` MATERIAL reader `0x141ca8e70`** (203 B, vtable `0x1451ee530` slot 7): calls base serializer `0x141c96fc0`, then reads `Name` → `+0x20` (`0x140077b40`), `ShaderID` → `+0x40` (`0x1400903e0`); if `[ctx+0x91] != 0` reads `ShaderIndex` → `+0x40`; `VertexFormat` → `+0x48` (`0x140077b40`); `NumBonesPerVertex` → `+0x68` (`0x141c24310`); if `[ctx+0x91] != 0` calls `0x141ca86b0(arg1)` at `0x141ca8f18`; then if `q[mat+0x70] != 0` calls `0x141ec99b0(q[mat+0x70], ctx)` at `0x141ca8f29`. The runtime material pointer is `cfgMaterial+0x70`; owner pointer at `cfgMaterial+0x08`; embedded owner-callback object at `cfgMaterial+0x18`.
- **`0x141ca86b0` (980 B) creates/links the material:** drops old `+0x70`; if `ShaderID == -1` gets default via owner slot 18 (`0x141ca86ed` `FF 90 90 00 00 00`); owner slot 21 (`+0xA8`) maps ShaderID → effect path (`0x141cb0260` MODEL 14-record table `0x145f24700`, `0x141c9f4a0` DECAL 2-record table `0x145f246d0`, CLOTH/BILLBOARD constant wide path); copies path; calls **`0x141e7ba20`** at `0x141ca8733` (`E8 E8 32 1D 00`) with `(scratch_wstring, out=&cfgMaterial+0x70, path, owner=cfgMaterial+0x18)`. `0x141e7ba20` normalizes the path through shader manager `0x141e9b890` (prepends root `+0x60` via `0x14004e7f0`/`0x14004e610` when not drive-absolute, lowercases and `\`→`/` via `0x14007ae70`), finds the template in manager map `+0x48`; on hit allocates a Material via manager slot 24 (`t1.vt24` at `0x141e7bc27`), stores it at `*out`, clears flag bit3 (`and byte [rax+70h],0F7h` at `0x141e7bc31`), stores owner at `+0x68`, copies template defaults through `0x141ec9580(material, template)` at `0x141e7bc4d`, returns `Material*`; on a miss returns 0 and leaves `*out`.
- **Owner hook adds local defines (`0x141ca86b0`):** after the material exists, it calls owner slot 22 (`call [rax+0B0h]` at `0x141ca8763`) with a vector of 0x40-byte `{name, value}` defines. MODEL slot 22 **`0x141cb02a0`** (324 B, old “global define assembler”) appends: `VOLUME_DAMAGE_EFFECT` (config/effect flag word `+0x38` bit 16), `FAST_DX12_MODEL_RENDER_PATH` (when settings `[0x1462d7748]+8 - 1 <= 1` and `[0x1462d7748]+0xE4 & 0x40 == 0`), `ENABLE_MODEL_SHADOW_GPU_CULLING`; DECAL/CLOTH/BILLBOARD slots 22 are `0x14004ee00` (no-op). Then `0x141ca86b0` appends **`NUM_BONES_PER_VERTEX = decimal(min(byte[cfgMaterial+0x68],16))`** at `0x141ca87c2..0x141ca88e1` and assigns the vector to `Material+0x30..+0x40` at `0x141ca890f` (`0x141cfe320`), sets `Material+0x70 = (flags & 0xEF) | 1` at `0x141ca8914..0x141ca891c`, releases temp strings and calls the embedded owner object slot 0 `(cfgMaterial+0x18).vt0(cfgMaterial+0x18, Material*, …)` at `0x141ca8a55`.
- **Defaults into entries `0x141ec9580` (466 B):** sets `material+0x08 = Template*`; counts template parameters across sections; for each section and each 0x110 parameter creates a **0x40 entry** in `Material+0x10`: `+0x00 = Param*`, `+0x08 = section index` (outer section loop counter, `r8d` from `[rsp+70h]`), `+0x10 = 0`, `+0x18 = 0`, `+0x20 = value copy` (via `0x141eccda0(entry+0x20, Param+0x90)` unless Param type is 10..13), `+0x30 = Material*`, `+0x38 = 15` (type gets set by the value copy); if `Param+0x60 != 0` sets `Material+0x70 |= 1` (`0x141ec9710`). Returns total entry count. `0x141eccda0` copies/converts typed values (including allocating/freeing string/path values for types 9/14).
- **Config override merge `0x141ec99b0` (349 B):** iterates the material's 0x40 entries (count `(end-begin)>>6`):
  1. `v6 = (ctx[+0x91] != 0) ? Param+0x90 : entry+0x20`; `s_48 = copy of v6` via `0x141eccda0` (start from template default, or Param default in prop read mode).
  2. `0x141ecd7f0(&s_48, cfg_ctx, Param*)` reads the config key named by `Param+0x00` over the default: bool `0x140077d90`, int `0x1400903e0`, float `0x140090960`, string `0x140077b40`, file path `0x140077c70` (types 10..13/14), vector suffixes `.x/.y/.z/.w` or `.r/.g/.b`; missing keys leave the default untouched.
  3. If cfg mode (`ctx+0x91 != 0`) and index in range: if `Param+0x60` (define) and new value differs from entry value (`0x141ecd1f0`), set `Material+0x70 = (flags & 0xEF) | 1` (`0x141ec9a7f`: dirty, clear bit4, set bit0); then store new value into `entry+0x20` via `0x141eccda0` (`0x141ec9a8e`).
  4. After the loop: `home_8 = (flags >> 5) & 1`; read cfg key **`"DisableReviveDistance"`** (`0x14520df58`) with `0x140077d90(cfg_ctx, key, &home_8, 0)` and set/clear `Material+0x70` bit5 (`0x141ec9adc..0x141ec9aee`). This is the only config key read outside the template; all other cfg/prp keys not declared by the effect template are ignored by the engine (**PROVEN**: `0x141ec99b0` only walks template entries).
- **Post-load `0x141ca8de0` (slot 3) / `0x141ca90f0` (slot 10):** `0x141ca8de0` sets `cfgMaterial+0x14 |= 4`; creates material via `0x141ca86b0` if `+0x70 == 0`; copies `VertexFormat` into `Material+0x48` via **`0x141ec9760(Material*, &cfgMaterial+0x48)`** (if different: assigns string, `flags = (flags & 0xEF) | 2` at `0x141ec979e..0x141ec97ab`; i.e. variant changed/dirty); calls `0x141ec9b10(Material*)` which finalizes (`0x141ec8270`) and for every entry of type **14** with non-empty path requests the texture through **`0x141ebd920`** (`0x141ec9b6a`, typed file/path request), stores the texture object into `entry+0x20` via `0x141eccbd0`, releasing old textures/counts for types 10..13. `0x141ca90f0` also handles the config events `0xCD` (prop texture change?) and `0xCE` (ShaderIndex change: writes `cfgMaterial+0x40 = [arg2+0x10]`, rebuilds material, variant, finalize).
- **`.prp` material path:** prop XML `<Materials><Material>` entries use `0x141f06ef0` (prop record `+0x68` array; effect path from the 9-entry prop-type table `0x1451fd340` via `0x141e7ba20` at `0x141f06fef`, owner `arg1+0x10`), values via `0x141ec99b0`, and finalize `0x141f06c00` (effect-name/VertexFormat path `0x141ec9760(q[v9], arg1+0x238)` then `0x141ec8270(q[v9])` at `0x141f06d06`); texture override events `0x141ca9a00`. Complete prop-side flow is in `ANNO1800-PROPS-MAP.md` §23.3.
- **Material sets are NOT CMaterialManager in 1800:** the only `MaterialSet` files are terrain `data/config/engine/material_sets/*.xml` (strings `MaterialSet` `0x1451f6250` → parser `0x141d0b460`; loaded by `CTerrainIsland::LoadMaterialSet 0x141ddb400`, see `ANNO1800-TERRAIN-MAP.md`); they feed terrain, not this manager. Per-object material instances come from `.cfg` `MATERIAL` records (old-doc census 27,591 in 7,927 `.cfg`, not re-counted here) and `.prp` `<Materials>`. Example shipped `.cfg`: `3rd_party_04_brazier.cfg` (data24.rda) has ShaderID 18 (→ `model_lowpoly.fx`/`mLowPoly`), `VertexFormat P4h_N4b_G4b_B4b_T2h`, `NumBonesPerVertex 0`, keys `cDiffuseColor.r/.g/.b`, `cGlossinessFactor`, `cMetallicLowPoly`, `cGlow`, `ADJUST_TO_TERRAIN_HEIGHT`, `DisableReviveDistance` — matching the `mLowPoly` template fields (all keys declared or the one extra key).

### 5. Parameter layout, local defines and packing into shader constant buffers / bindless texturing

- **Material entry (0x40 B, at `Material+0x10`)**: `+0x00 Param*`; `+0x08 u32 section index`; `+0x10 binding field pointer` (resolved in prepare, see below); `+0x18 u8 disabled flag` (set in finalize: 1 when `Param+0x68` names a define dependency that is off — if empty → 0; else if the same material has an entry for that define (`Param+0x60 != 0`), its bool value at entry+0x20 is used, otherwise global define presence `0x141db4800([0x1462bc728]+0x58+8, name)` decides; `0x141ec8c4a..0x141ec8ccc`); `+0x20 value union` (16 B; strings are pointers; textures at type 14 hold the texture object pointer/entry value), `+0x30 Material*`, `+0x38 u32 value type`, `+0x3C pad`.
- **Finalize `0x141ec8270` (3,031 B)** — called from material vt6 (`0x141ec93e0`/`0x141d5c270`), `0x141ec9b10`, `0x141ca9a00`, `0x141e7aab0`, `0x141f06c00`:
  - Early exit if `Material+0x28` (EffectFile*) exists and `(flags & 3) == 0` (`0x141ec82ac..b2`).
  - Copies base local defines `+0x30..+0x38` into temp vector; walks entries: for define entries (`Param+0x60 != 0`), converts value to a define entry `{name=Param+0x00, value}`: bool → `"1"`/`"0"` (case 0 at `0x141ec87d8`), int (case 1 `0x141ec855f`) and float (case 4 `0x141ec8357`, formatter `0x1400514d0`) → decimal strings; other types ignored for defines. For non-define entries resolves the dependency disable flag as above.
  - Clears flags `&= 0xE8` (`0x141ec8cf4..cfb`), computes `arg6 = (flags >> 3) & 1` (`0x141ec8d02..d07`), takes variant char pointer from `Material+0x48` (`0x141ec8d07..d12`, inline buffer or heap pointer), and calls **`CShaderManager::FindTechniqueSetByName` `0x141e9b9b0`** at `0x141ec8d3b` (`E8 70 2C FD FF`) with: manager `[0x1462bc728]`, `out = &Material+0x28`, effect path = `q[Material+0x08]` (template pointer; first member is the path `std::wstring`, and `0x141e9b9b0` treats arg3 as a pointer to `std::wstring`), local defines `&temp`, **variant `const char*` = `VertexFormat` (`Material+0x48`)**, arg6 = flag bit3, subscriber = `Material*`, arg8 = 0. If an old `EffectFile*` was there, decrements its `+0x154` refcount and removes `Material*` from its `+0x158..+0x160` subscriber vector (`0x141ec8d43..d77`).
- **Prepare `0x141ec8e80` (1,371 B; ZHQ/ZHT slot 5 base; DX12 slot 5 `0x141d5bbb0` calls it first)**: requires `EffectFile*` non-null and finalized (`+0x150 != 0`), sets `flags |= 4` (prepared), resizes `+0x78` vector to one 0x20-byte record per template section. For each section: takes section name (e.g. `mModelCommon`); if first char == `'m'` (109), builds buffer name **`"cbMaterial" + name[1..]`** (e.g. `cbMaterialModelCommon`; `0x14520b548` `"cbMaterial"`, concatenation `0x140054640` at `0x141ec9043`); searches the EffectFile's constant-buffer vectors in order **local CBs `+0x108`**, **global CBs `+0xd8`**, **template CBs `+0xf0`** by entry name at `+0x20` (`0x141ec9077..0x141ec91a4`); stores found CB pointer at record+0x00 (`0x141ec91b3`) or 0. If CB found: allocates CPU buffer `align16(*(u32*)(cb+0x40))` in record `+0x08..+0x18` via `0x140092240` at `0x141ec91f1` and zeroes it (`0x1443d8b60` at `0x141ec9209`); if no CB: record+0x10 = record+0x08 (empty).
  - Then walks all material entries (`0x141ec92e0..`): skips define entries (`Param+0x60 != 0`), string type 9, disabled entries (`entry+0x18 != 0`). Resolves the shader binding by parameter name: first **`0x141cdd560(EffectFile, Param*)`** (searches local CB members in `+0x108` by name), then **`0x141cdd5f0`** (searches local resource constants `+0x138` by name), then **`0x141e676e0(Param*)`** (shared resource/constant manager lookup); stores result at `entry+0x10` at `0x141ec9321`/`0x141ec933a`/`0x141ec934b`; a null result or binding byte `+0x44 != 6` returns from prepare immediately (`0x141ec93c1`). For entries of type 10..14 (textures) prepare moves on to the next entry. For numeric entries: if the section index is out of range, the section CB is null, or `[binding+0x38] != section_CB` (parameter belongs to another buffer), it clears `entry+0x10 = 0` and returns (`0x141ec9380..0x141ec93aa`); else it calls the material's own vt8 (`0x141ec939e`, `0x141eca7e0` / ZFT `0x141d5cb60`) to write that parameter into the section CPU buffer. At the end if `Material+0x68` owner non-null calls owner vt0 callback (`0x141ec93b7`).
- **Writing a value into the constant buffer `0x141eca7e0` (732 B; ZHQ/ZHT slot 8, called by ZFT slot 8 `0x141d5cb60`)** — only for non-define entries, type not 10..14, binding `entry+0x10 != 0`, section index valid and section record CB non-null; target = `[binding+0x40]` (byte offset in CB) + section CPU buffer `record+0x08` (record = `Material+0x78 + section*0x20`). Writes by type switch:
  - 0 bool → float `1.0f` (`0x3F800000`, constant at `0x14550d868`) or `0.0f`;
  - 1 int → float; 2 int2 → float2; 3 int3 → float3 (`float(i[+20/+24/+28])`);
  - 4 float → 4-byte copy; 5 float2 → 8 bytes; 6 float3 → 12 bytes; 7 float4 → 16-byte vector; 8 color → 3 floats, each `powf(component, 2.2f)` (`0x1443fe4c0` with `2.20000005` at `0x14550da78`, sRGB→linear);
  - other types skipped (textures handled separately).
- **Readiness/texture binding:** `0x141ec9c20` (143 B) caches "textures/bindings ready" in `Material+0x70` bit4: requires bit2 prepared, EffectFile exists and finalized, then for each entry type 10..13 with entry+0x20 non-null calls texture `vt2` until one returns 0; sets bit4 accordingly. DX11 slot 6 `0x141ec93e0` returns 1 only if `Material+0x28 != 0 && [effect+0x150] != 0 && (flags & 4) != 0`. DX11 slot 7 `0x141d2fc10` (326 B) iterates texture entries (types 10..13, non-define, enabled, texture present), for each texture object `entry+0x20`: calls `vt7`; for `vt7()==2` calls `0x141c74300(t1)`; sets/reset texture descriptor byte `+0x0C` bit2 by `(flags & 0x20) || 900 < farg2` (900.0 constant `0x14550df04`), calls texture `vt2(t1, 0, 0, 255, 0, ...)`; finally updates/frees section records whose bindings are absent.
- **DX12 bindless/descriptor side (ZFT):**
  - Slot 5 **`0x141d5bbb0` (1,721 B)**: calls base prepare `0x141ec8e80(Material*)`, resizes `Material+0x98` vector (0x18 B per texture entry) and `+0x78`/`+0x98` arrays; for each section record with non-empty CB data calls `0x141d5eb00`/`0x141d5edb0` (constant-buffer GPU creation/update, string `"D3D12/Resources/PermanentGPUDescriptorPool12.in..."` `0x1451f72b0`); counts texture entries (types 10..13 with entry+0x10/entry+0x18 conditions) and keeps `Material+0xB0` handle vector in sync.
  - Slot 6 **`0x141d5c270` (1,652 B)**: calls `0x141ec8270(Material*)`; requires `EffectFile+0x150` finalized and `(flags & 4) != 0`; `(flags & 0x20)`/`0xC8`/`0xC9` and `+0x90`/`+0xB0` control re-binding. Walks entries types 10..14: if type 14 uses default view `[[0x1462bc5f0]+0x148]` (`0x141d5c3eb..402`); if texture exists gets its SRV via texture `vt6`/`vt2`/`vt5`; if missing uses default view and sets `+0xC8=1`; stores per-texture 8-byte handle into `Material+0xB0[i]`. Allocates GPU descriptors via `[[0x1462bc600]+0x1F8].vt24(1, byte_offset, view, mip)` at `0x141d5c8a2` (descriptor manager in `CDevice3D12+0x1F8`) for each non-null handle; manages descriptor slot base (`Material+0x90`) via shared-constants/descriptor manager `[0x1462bc5f0]+0x108` (vector of 0x18 records at `+0x68..+0x70`, slot size 24, allocations via `0x140bbf560` with `[0x1462bc608]+0x5B0`).
  - Slot 7 **`0x141d5c8f0` (225 B)**: if `EffectFile+0x151 != 0 && (flags & 4) != 0`, stores `Material*` into per-frame context at `[[thread]+0x1560]+0x30]+0x18]+0x2A8`; if `(flags & 0x20) || 900 < farg2` iterates texture entries types 10..13 with entry+0x18==0 and entry+0x20 non-null calling texture `vt3()`; returns 1.
  - Slot 8 **`0x141d5cb60` (110 B)**: calls `0x141eca7e0(Material*, Entry*)`; if success and `+0x98` non-empty sets descriptor record dirty byte `[+0x98 + entry.section*24 + 0x10] = 1` and `Material+0xC8 = 1`; returns the call's bool.
- **Bindless terminology:** Anno 1800 has no `CMaterialManagerFS::CreateBindlessMaterialTables`-style per-material bindless table (that is 117); DX12 material textures are ordinary SRVs whose descriptors are allocated from the persistent GPU descriptor pool via `CDevice3D12+0x1F8` vt24 and referenced by the material's small handle/offset list (`+0xB0`/`+0x90`), not by a per-material index table in the shader. Numeric parameters are packed into the effect's own `cbMaterial<X>` constant buffers by reflection offset (`binding+0x40`).

### 6. Shipped material parameters and viewer impact (what is drawn, what is left out)

- **All shipped 1800 material parameters (raw declaration census, 24 blocks/278 declarations; 209 distinct names):** `mCloth` (20: `DIFFUSE_ENABLED`, `cClothDiffuseTex`, `NORMAL_ENABLED`, `cClothNormalTex`, `cDiffuseColor`, `cSpecularColor`, `cGlossinessFactor`, `cAlphaRef`, `DYE_MASK_ENABLED`, `cClothDyeMask`, `LOGO_ATLAS_ENABLED`, `INVERSE_LOGO_COLORING`, `cRimColor`, `cRimIntensity`, `RIPPLES_ENABLED`, `cClothRippleTex`, `cRippleTiling`, `cRippleSpeed`, `cRippleNormalIntensity`, `ADJUST_TO_TERRAIN_HEIGHT`); `mCutOut` (5); `mFrameCycle` (10); `mImpostor` (2: `cImpostorAtlas0/1`); `mLowPoly` (5: `cDiffuseColor`, `cGlossinessFactor`, `cMetallicLowPoly`, `cGlow`, `ADJUST_TO_TERRAIN_HEIGHT`); `mModelCommon` (32: diffuse/normal/gloss/alpha/opacity/scroll/dye/height map/parallax/self-shadow/water cutout/terrain adaption/local env box `cEnvironmentBoundingBox`/glow/emissive/night glow/wind ripples with tiling/speed/normal/mesh intensity); `mModelDecal` (1); `mModelGlass` (1); `mModelVertexAnimation` (23: VAT2 `cVtxAnimPos/Normal/Color/RotTex`, pos/tex size, frames, speed, pack/norm/double-tex/pad-pow2/sequence/looped, piv min/max); `mModelWater` (16: flow/detail/foam/small-wave/box); `mPhysicallyBasedSubstance` (6: `METALLIC_TEX_ENABLED`, `cModelMetallicTex`, terrain tint/grit, `SEPARATE_AO_TEXTURE`, `cSeparateAOTex`); `mPlanet` (24); `mPlanetWater` (39); `mPropDecal` (10); `mPropDecalDetail` (6); `mPropPlant` (20); `mPropSimple` (2× identical `FORCE_ALPHA_BLEND`); `mPropTerrain` (18); `mPropTerrainObject` (11); `mSnow` (7); `mTerrainDecal` (13); `mVideo` (5); `mVolumeCutout` (2). The full per-parameter list with type/default/define was extracted into the scratch CSV of this job (`census_params.csv`); every block is in the 156 shipped sources (file:line list in the scratch `census_materials.txt`).
- **Not read by the shipped shaders themselves:** `cSpecularColor` occurs only in the `mCloth`/`mPropDecal` declarations and their `cbMaterial*` buffers (4 occurrences in all non-comment `.fx/.fxh`; `cloth.fx:61,213`, `prop_decal.fx:57,125`) and is referenced by no shader code; the viewer comment `scene.frag:2213` says the same.
- **Viewer side (read-only audit, current Rust):** defaults come from the shipped `.fx`/`.fxh` material blocks through `rust/files/src/effects.rs` (preprocessor + material grammar, grammar words located in the exe) and `rust/files/src/templates.rs` (`Templates::read`, `Fields::value` = `.cfg/.prp` node value first, then template default). This matches the engine rule “template defaults, config overrides” (`0x141ec9580`/`0x141ec99b0`), **except** that the engine filters cfg/prp keys through the effect's template entries (`0x141ec99b0` walks only template parameters) while `Fields::value` accepts any key by name in the file; a key removed from a template by that effect's `#define`s (e.g. `cGlossinessFactor`/`cOpacity` in `model_pbr.fx`'s `mModelCommon` because of `DISABLE_GLOSS_FACTOR`/`DISABLE_MODEL_OPACITY`) is ignored by the engine but can still be seen by the viewer.
- Viewer's own GLSL (`rust/render/shaders/scene.frag`, `scene.vert`, `depth.vert`, `scene_skinned.vert`, `depth_skinned.vert`) draws only settings it has uniforms for (`u_factor`/`cDiffuseColor`, `u_gloss`/`u_gloss_factor`/`cGlossinessFactor`, `u_has_glow`/`u_emissive`/`cEmissiveColor`/`GLOW_ENABLED`, `cOpacity`, `cAlphaRef`, parallax height map/scale/self-shadow, dye mask/palette, night glow map, wind/cloth ripples, cloth rim, glass reflectivity, water fields, stone/sub-surface, layered splat/fade/window specs; `rust/files/src/material.rs`, `layers.rs`, `surface.rs`, `plants.rs`, `ground.rs`, `stone_text.rs`). **111 of the 209 distinct shipped parameter names are referenced in viewer Rust/GLSL; 98 are not referenced at all** (case-insensitive name grep over `rust/files/src`, `rust/render`, `rust/app/src`, `rust/export/src`, `rust/effects/src`; scratch `param_viewer_usage.csv`). Omitted families (maps/settings with no viewer equivalent; logged in `Material::missing` or `Looks::left_out` and left out):
  - **Planet/planet-water maps & options** (`mPlanet`: `PLANET_ENABLED`, `cTexCoordScale/Ratio`, `cPlanetTintColor`, `cNightGlowIntensity`, `cPlanetDayDiffTex`, `cPlanetNightDiffTex`, `cPlanetNormalGloss`, `cPlanetHeight`, `PARALLAX_ENABLED`, `cPlanetDistance`, `cParallaxStrength`, `CLOUDS_ENABLED`, `cCloudsHeight`, `cCloudHeightTex`, `cCloudAnimationSpeed`, `cCloudTintColor`, `cCloudMovementSpeed`, `cCloudLightingDepth`, `cCloudLightingFalloff`, `cMaxCloudLightingPuffyness`, `cCloudLightingPuffynessFalloff`, `cCloudLightingIntensity`; `mPlanetWater`: `PLANET_WATER_NORMAL_ENABLED`, `cNormalTex`, `cShallowFade`, `ATMOSPHERE_REFLECTION_ENABLED`, `cHorizonColor`, `cZenithColor`, `CLOUDS_ENABLED`, `cPlanetCloudTex`, `cCloudTexScale`, `cCloudSpeed`, `cCloudReflectParallax`, `MANUAL_SUN_SPEC_ENABLED`, `cSunSpecAzimuthAngle`, `cSunSpecPolarAngle`, `FOAM_ENABLED`, `cFoamMaskTex`, `cFoamTileTex`, `cFoamTiling`, `cFoamDistortIntensity`, `cFoamDistortSpeed`, `WAVE_NOISE_TEX_ENABLED`, `cWaveNoiseTex`, `WAVE_TEXTURE_USES_2ND_UVS`, `cWaveAngle`, `cWaveStretch`, `cWaveSpeed`, `cWaveTotalScale`, `cWaveScaleA/B/C`, `cWaveTotalHeight`, `cWaveHeightA/B/C`).
  - **Video, impostor, snow**: `cBrightness`, `cAlphaPower` (`mVideo`); `cImpostorAtlas0/1`; all `mSnow` (`SNOW_ENABLED`, `cSnowScale`, `cSnowDensity`, `cRooftopSnow`, `cSnowRoughness`, `SNOW_MASK_ENABLED`, `cSnowMaskTex`).
  - **Terrain-decal arctic/ice**: `ARCTIC_SHADING_ENABLED`, `ICE_SNOW_ENABLED`, `cIcyness`, `cSnowness`, `cHeightFactor`.
  - **Frame cycle blend / low-poly metal / vertex-anim extras**: `FRAME_BLEND_MODE`, `cBlendDuration`, `cMetallicLowPoly`, `cGlow` (`mLowPoly`), `VTX_ANIM_PACK_NORM`, `VTX_ANIM_SEQUENCE_CONTROLLED`, `cVtxAnimTexSizeX/Y`, `cVtxAnimPaddedSizeX/Y`, `cVtxAnimPosTex2`, `cVtxAnimColorTex`, `cVtxAnimNormalTex`.
  - **Prop/plant extras**: `cGlossiness` (`mPropDecalDetail/mPropTerrainObject`), `cAlignOnWater`, `cDepthBias`, `cUseTerrainTinting` (`mPhysicallyBasedSubstance`/`mPropDecal`/`mPropPlant`/`mPropTerrainObject`), `cAlignToTerrainNormal`, `cBoostTerrainTinting`, `cTerrainTintIntensity`, `cNormalSkirtHeight`, `FADE_OUT_SHADOW`, `NORMAL_MAP_ENABLED`, `NORMAL_ENABLED`, `METALLIC_TEX_ENABLED`, `WATER_CUTOUT_ENABLED` (viewer infers presence of normal/metallic maps from textures/other fields rather than these flags; `FADE_OUT_SHADOW` and `cUseTerrainTinting` are not implemented as material switches; `cUseTerrainGrit` is read). Textures a material names that the viewer has no shader slot for are not loaded/bound; missing or unloadable named textures are recorded (`Material::missing`, `Looks::left_out`) rather than silently drawn.
- **Viewer feature status:** defaults/field merge CLOSE to engine (`templates.rs`/`effects.rs` reads all 24 raw blocks; engine filters per-effect defines); own GLSL is CLOSE/APPROXIMATE for material shading (no `.fxo` binding, no `cbMaterial<X>` reflection, no material local-define variant selection, no bindless descriptor path); omitted parameter families are MISSING (listed above).

### 6b. What of it is not drawn, by count (Claude, archives helper, 2026-12-27)

How it was counted: all 27,591 materials of the 7,927 `.cfg` and all 4,372 of the 3,405 `.prp`, each with the shader that the exe's tables give it. A setting
counts where the shader has it after its own `#define`s, where its switch is on, where the shader's code uses it, and where the value is not the default;
"by default" says how many have it on without asking. Then each name was looked up in `rust/files`, `rust/render`, `rust/app`, `rust/export`. No picture was
made: "what one would see" is read from the shader. Checked by hand are the settings that no code of ours names and about forty others; the plain ones (diffuse,
normal, metal, glow, dye, cloth, water) were only found by name.

**Can be built now (needs nothing but the object):**

| Materials | Setting | Three objects | What one would see |
|---|---|---|---|
| **24,055** (20,477 `model_pbr`, 3,480 `decal_pbr`, 98 `model_glass`; 2,453 of them with a box of their own) | `cUseLocalEnvironmentBox`, `cEnvironmentBoundingBox` | `airship.cfg`, `markethall_01.cfg`, `institution_03.cfg` | Reflections. The game bends the mirrored ray to the wall of a box around the object, half size 4 m unless said (`functions_pbr_lighting.fxh:104`, `IntersectCubeMap` `functions.fxh:476`). A flat roof, window or metal plate mirrors a part of the sky that changes along it; ours mirrors one spot, as if the sky were endlessly far. Strongest on glass and polished metal, nothing on dull walls. |
| 7 | `FADE_OUT_SHADOW` | `agriculture_01_field_var1.prp`, `cornfield01.prp`, `cornfield02.prp` | The shadow of field plants fades with the distance. |

The box is on **by default**, so a count of changed values alone would have shown a tenth of it. Water has it already (`scene.frag`, `u_water_box`, only
`WATER`); the same lines for the other three shaders are the renderer chat's. `model_decal`, `model_icon`, `model_vertex_anim`, `model_lowpoly`, cloth and
all props have no box: there nothing changes. The middle is the origin of the part plus xyz (`decal_pbr.fx:148` `matWorld[3]`).

**The rule of the box, read whole for building it (renderer, 2026-12-27; PROVEN in the shipped sources, in the project since v0.0.11, seen in 4K):**
- What bends: only the mirrored ray of the sky (`GetAmbientLighting` calls `GetCubemapDirection`, `functions_pbr_lighting.fxh:50`, and gives it to `GetSpecularEnvironmentRadiance`). The soft light (`EnvIrradiance`), the sun and the lamps stay as they are.
- When: `LOCAL_ENVIRONMENT_ENABLED` (`model_common.fxh:9`, unless the effect has `DISABLE_LOCAL_ENVIRONMENT_BBOX`), `cUseLocalEnvironmentBox`, and `SHADER_QUALITY > 0`: at the lowest level of Shader there is none.
- Where: the middle is the place of the model in the world (`worldMtx[3]`, `model_common.fxh:200`) plus xyz. The box is square to the world and does not turn with the model.
- Default: `model_materials.fxh:245-262`, on, (0, 0, 0, 4). Read from there at run time.
- **Why the glass roof of `markethall_01` turns brown with the box (worked out on its mesh and the shipped cube, 2026-12-27):** the
  brown is the ground half of the game's own cube. `panorama_noon_specular.dds`, level 0, mean over a ring: (0.24, 0.35, 0.47) at 45
  degrees up, (0.62, 0.86, 1.08) at 10 up, (0.17, 0.15, 0.07) at 20 down. The glass has its own box: middle 7.556 m above the ground,
  half a side 8.009 m, and its highest pane lies at 1.33 m. So a ray that leaves a pane at 39 degrees up (mean of the roof, camera 20
  degrees down) meets the wall of the box below the middle or little above it: bent mean 10 degrees up, and 46 % of the seen roof
  mirrors the ground half (7 % without the box; 48 and 46 % at 45 and 60 degrees down). No pane lies outside the box. The glass shader has
  no other source for the ground (model_glass.fx: the cube times `lerp(cLgtAmbient, 0, roughness)`). Not checked: a picture of the game.
- **Anno 117 has none:** its shipped sources name neither `GetCubemapDirection` nor `cEnvironmentBoundingBox`; `IntersectCubeMap` stands in `functions.fxh:790` and nothing calls it.

**Needs the island or the sea, which an object alone does not have:**

| Materials | Setting | Three objects | What one would see |
|---|---|---|---|
| 353 (305 set, 48 kinds of grass by default) | `cUseTerrainTinting`; with it `cBoostTerrainTinting` (188 turn it off), `cTerrainTintIntensity` (129) | `crown_oak.prp`, `beach_decal_01.cfg`, `fortress_square_02_02.cfg` | Trees, grass and ground take the colour of the island below them. |
| 214, 195 and 193 | `cUseTerrainGrit`, `USE_TERRAIN_TINT` (both by default), `cAdaptToTerrainNormal`; with them `cNormalSkirtHeight` (153) | `rock_moderate_05.prp`, `rock_ice_22.prp`, `dirt_plane_01.prp` | Rocks blend into the ground at their foot. |
| 96 (83 files) | `WATER_CUTOUT_ENABLED` | `command_ship.cfg`, `battle_cruiser.cfg`, `fishing_boat_colony_01.cfg` | No sea inside the hull. Seen only where there is water. |
| 88 | `cAlignToTerrainNormal` | `bush_dry_large_03.prp`, `dirt_02.prp`, `grass_dry_01.prp` | Bushes and grass stand square to the slope. |
| 62 | `HEIGHT_MAP_ENABLED`, `cHeightFactor` of ground pictures | `crack_decal_01.cfg`, `cobblestone_decal_01.cfg`, `gras_decal_02.cfg` | Relief of cobbles and cracks in the ground. |
| 18 | `ARCTIC_SHADING_ENABLED`, `ICE_SNOW_ENABLED`, `cSnowness` of ground pictures | `arctic_ground_01.cfg`, `arctic_ground_02.cfg`, `arctic_ground_03.cfg` | Snow and ice in the ground of the Arctic. |
| 17 | `cAlignOnWater` | `icefloe_arctic_coast_fine_01.prp`, `..._02.prp`, `..._03.prp` | Small floes ride on the waves. |

**One object:** `world_map_01.cfg` has all 6 materials of `model_planet.fx` and `model_planet_water.fx`, 63 settings; of these no code of ours names 57 (clouds,
waves, foam, sun glint, height of the clouds). Looked at 2026-12-27; what is missing and what it takes: 6c.

**Nobody uses:** no shipped material is drawn by `model_vertex_anim.fx`, `model_video.fx` or `model_impostor.fx`, and none has `SNOW_ENABLED`; those need nothing.
**Not covered:** 5 `BILLBOARD` materials (`laboratory.cfg` and others), because no `billboard.fx` is among the shipped sources, and one material without a
known owner (`fancy_fence.cfg`).

### 6c. The world map of Anno 1800: what its two shaders do, and what a sea would take (Claude, archives helper, 2026-12-27)

`data/graphics/ui/3d_objects/world_map/world_map_01.cfg` (asset 100740 `WorldMapGlobe`) is the only `.cfg` with these shaders. Both `.fx` were read whole; nothing is built.
Rules: PROVEN from the shipped source and the file, unless a line says otherwise. The compiled `.fxo` were not compared.

**The file, 15 models:** 1 to 7 continents (shader 8); 9 and 10 a dark sea floor 1.81 m down (shader 8); 8, 11, 12, 13 and 14 five sheets of water (shader 17), all the mesh
`world_water.rdm`, the middle one at 0 and four about 94 m to the sides and 87 m to the front and back; 15 one sheet of clouds (shader 16). Beside them the fog of 3 effects.

**Why it looks as it does today**
- *Brown cross:* the five sheets of water. `render/src/looks.rs`, `kind`, knows no `model_planet_water.fx` and takes it for an ordinary model. Its own colour is black (`cDiffuseColor` 0) and its
  gloss 0, so only a dull reflection of the surroundings is left. That this makes the brown is INFERRED; that the sheets are these five follows from their places.
- *Small:* the camera takes in all five sheets, 283 by 263 m; all continents lie on the middle one, a third of that.
- *Gone from 600 m on:* the game's own rule, `ObjectViewDistance` 600 at this setting (`default.xml`); the picture at 598.6 m was empty.
- *Clouds:* those seen are the fog of the effects. What becomes of the cloud sheet (15) today was not looked at on its own.

**A. `model_planet_water.fx`, in the order of `psDefault`**

| No | What | Needs, and where from | In this file | Have we got it? |
|---|---|---|---|---|
| 1 | Colour of the ground below | `DIFFUSE_ENABLED`, `cDiffuseTex`, `cDiffuseColor`: material | colour 0: gives nothing | yes, ordinary |
| 2 | Normal and gloss of the ground | `cNormalTex` (`world_spec`), `cGlossinessFactor`: material | flat picture, factor 0: gives nothing | yes, ordinary |
| 3 | Waves: one noise picture read four times (A there and back, B, C), 8 samples a point | `cWaveNoiseTex` (`perlin_noise.dds`), `cWaveAngle`, `cWaveStretch`, `cWaveSpeed`, `cWaveTotalScale`, `cWaveScaleA/B/C`, `cWaveTotalHeight`, `cWaveHeightA/B/C`: material; `cTimer.x`: time; 8 offsets: `defines.fxh:384` | on | **no**: our sea of an object uses other waves |
| 4 | Shadow, made half as strong | the sun's shadow | on | the shadow yes, the halving no |
| 5 | How much is mirrored by the angle: 0.04 to 1, power 5, with the first wave normal | `functions.fxh:283` | on | the formula is simple; not for this shader |
| 6 | Clouds mirrored, shifted by the view | `cPlanetCloudTex` (`cloud_01`), `cCloudTexScale`, `cCloudSpeed`, `cCloudReflectParallax`: material; time | on | **no** |
| 7 | Sun glint, sharp | `cSunSpecAzimuthAngle`, `cSunSpecPolarAngle`: material; `cLgtDiffuse`: light | gloss 0: strength 0, **gives nothing** | no, not seen here |
| 8 | Sun glint, wide and yellow | the same angles, the sun's colour | on | **no** |
| 9 | Sky: from `cZenithColor` to `cHorizonColor`, times 6. **This is the blue.** | both colours: material | on | **no** |
| 10 | Foam at the coasts, wobbling | `cFoamMaskTex` (`world_foam`), `cFoamTileTex` (`foam01`), `cFoamTiling`, `cFoamDistortIntensity/Speed`: material; `cNoiseTex`: exe, `0x141e66650`; ambient light times 0.3 | only the middle sheet | the pictures can be read; the way no |
| 11 | Darker by night | `cDayNight.x` | on | the value yes (`daylight.rs`) |
| 12 | Thinner where it is shallow | `cOpacity`, `cShallowFade`: material; depth of what is below | on | the depth yes, for `model_water.fx` |
| 13 | Haze of the distance | `ComputeScattering`: light, and the near and far plane of the game's camera (`0x141da2ef0`) | on | no, for no object of 1800: see below |
| 14 | Mixed over what is below, writes depth, marks its place as water (stencil 4) | the shader's states | on | mixing and depth yes; the mark **no** |

In 9 the share runs from 1 at a flat look to -1 straight down, and the shader does not limit it: straight down the colour is twice the zenith less the horizon. Keep that.

The haze (13) begins at `cScatteringStart` and grows by `cScatteringFactor` = 1 / (far plane - start - 5) (ANNO1800-LIGHTING-MAP.md, "cbScattering producers"). Both hang on the camera over the
island; where the start is the far plane itself, the factor is 0. A file looked at alone has no such camera, and no other surface of 1800 draws haze here. So it is left out for the sea too, and told.

**B. `model_planet.fx`** (`PLANET_ENABLED`, `CLOUDS_ENABLED`; without `PARALLAX_ENABLED`). The planet itself is switched off in the source (`output.Color.rgba = 0`): day, night, normal and height
pictures give nothing. What is left are two passes over the sheet of clouds, both without a depth test:

| No | What | Needs, and where from | Have we got it? |
|---|---|---|---|
| 15 | Shadow of the clouds, **on land only** (not where the water left its mark), shifted along the sun | `cCloudHeightTex` (`cloud_01`), `cCloudsHeight`, `cTexCoordScale/Ratio`, `cCloudMovementSpeed`, `cOpacity`: material; sun, time | **no**; needs the mark of 14 |
| 16 | The clouds, lifted by `cCloudsHeight` along the normal | the same | **no** |
| 17 | Their light: 16 steps to the sun | `cCloudLightingDepth/Falloff/Intensity`, `cMaxCloudLightingPuffyness`, `cCloudLightingPuffynessFalloff`: material; `cLgtDiffuse`, `cLgtAmbient` | **no** |
| 18 | Darker by night, haze of the distance | as 11 and 13 | as there |

With `cCloudAnimationSpeed` 0 only the red of the four cloud pictures counts.
`cStretchAmount` is **0** (PROVEN 2026-12-27): it stands in the buffer, but its declaration is a comment (`model_planet.fx:48`), so no material has it; the preparation sets the whole buffer to 0 before
the material writes its own values (`0x141ec91fa` to `0x141ec9209`: `memset(begin, 0, end - begin)`), and the exe has no text `cStretchAmount`. So it moves nothing in 17.

**The smallest whole version: A alone, lines 1 to 14 without the mark.** One new kind of surface with its own piece of shader: blue sea, moving waves, mirrored clouds and foam at the coasts.
All 32 numbers and 6 pictures come from the material; no exe question is open for it. Lines 1, 2 and 7 give nothing here and are still built, because the file and not the shader switches them off.
B comes second: it needs the mark, and a drawing step of its own after the water.
**Files:** `files/src/layers.rs` or a new file beside it (reading), `render/src/looks.rs` and `scene.frag` (drawing), `files/src/mixed_depth.rs` knows the shader already.
**Done when:** 4K pictures from above and from low down, by day and by night, two moments apart (the waves move), and every other object unchanged.

### 7. UNKNOWN / not checked (job 14)

- Manager `+0x30` map (72-byte node) content, writer and reader: allocated in the ctor but no reader in the decoded methods; cleanup `0x141e7a500` destroys `+0x70`, `+0x60`, `+0x48` only, not `+0x30` — **UNKNOWN**.
- Exact trigger and caller of manager slot 8 `0x141e7a870` (virtual; no direct callers found); lifecycle of manager sets `+0x60`/`+0x70` beyond insertions at `0x141d5bb10`/`0x141d5bb70`/`0x141ec8e50` — partly UNKNOWN.
- Exact parser AST child mapping for every property field (`name/desc/min/max/default/step/define/type`) and semantics of parameter `+0x88` default-literal byte and `+0xF0` step/extra value: stored, but no runtime consumer of `+0xF0` was found (likely editor/UI metadata only, INFERRED); `+0x88` consumers seen only in `0x141eca620`/`0x141eca310` compare/restore.
- Hot-reload path: which file-watch event calls CShaderManager secondary slot 11 `0x141e98f90` → material manager slot 18, and why slot 18 re-parses into a new template copy while Create's own load parses in place; VFS request flags `113, 3` and key normalization details in scan `0x141e7acc0` (which string piece becomes the map key / template path) — not fully traced.
- `0x141cdd560` / `0x141cdd5f0` / `0x141e676e0` internal layouts (only name lookup and kind byte `+0x44 == 6`, offset `+0x40` read at `0x141eca7e0` proven); the third EffectFile CB vector `+0xf0` (`TemplateConstantBuffers`) searched by prepare is proven but its role in PSO/root signature is job 13 territory.
- DX12 descriptor allocation details (`CDevice3D12+0x1F8` vt24, shared-constants/descriptor manager `[0x1462bc5f0]+0x108/+0x148`, `0x141d5edb0`/`0x141d5eb00` constant-buffer GPU upload) are only called out at the material call sites; their own layouts are outside this job (renderer/constants manager).
- DX11 material binding path (`0x141d2fc10`, texture `vt2/vt7`, `0x141c74300`) read only at slot level; the game executes DX12, DX11 was not traced at draw time.
- `.prp` prop-material flow (`0x141f06ef0`/`0x141f06c00`/`0x141ca9a00`) and `.cfg` config-event handlers `0x141ca90f0` (`0xCD/0xCE`) were read only at entry/field level; the material-set terrain XML (`0x141d0b460`, `CTerrainIsland::LoadMaterialSet`) is a separate subsystem (see terrain map), not decoded here.
- No picture was rendered or compared for job 14; the omitted-parameter list is a name audit over viewer sources against the raw 1800 declaration census, not a visual A/B.

## Burnt holes in damaged models: mask, hit places and voxel picture (job 53, 2026-12-27, installed exe + shipped shader)

All addresses and bytes are the installed `Anno1800.exe` and the shipped 1800 shader source (`data/shaders/`). No 117 value is used.

**Short answer.** The holes are shown in play: the game does write the mask, every frame, from the object's **damage byte** (`state+0x20` = `0..255`, `trunc((1-hp/maxHp)*255)`), not from individual hit events. The hit places and radii are 8 `float4` (xyz centre, w radius in object-space metres) shipped per object in the companion binary **`.bfg`** (`Config/DamageImpacts`, count `Config/NumDamageImpacts`), copied per MODEL with its `ORIENTATION_TRANSFORM`s. The voxel picture is a shipped 3-D byte texture per MODEL in the same `.bfg` (`Config/Models/Config/VoxelVolume`: dims, start, size, `Voxels`), uploaded as an `R8_UNORM` 3-D texture; the exe's runtime voxelizer is the write/bake path and a property-change path, not the normal load. Bit 16 of `+0x38` is **PROVEN** to be the `.cfg` `<RenderPropertyFlags>` bit 16 (`0x10000`), which survives the loader's mask `0x0F430E80`.

### 1. What the shipped shader reads (PROVEN from source)

- `data/shaders/include/constants_model.fxh:47-53` (1800): `shared root_descriptor12 cbuffer cbModelConfigData { float4 cModelDamageImpacts[8]; float3 cModelVoxelStartOS; float cModelVoxelSizeOS; int3 cModelVoxelDim; }`, comments: xyz = CenterOS, w = RadiusOS; voxel start and single-voxel size in object space; dim in texels. `MAX_MODEL_DAMAGE_IMPACTS = 8` (`:16`). `cVoxelTex` is `Texture3D` (`:69`). `cbModelInstanceData` comment (`:35`) still says "Damage (bits 0..7)" in `y`, but the code reads the mask from **`z`**: `model_base.fxh:218-231` `GetAccSequenceTime = (modelConstant.z & 0xffffff) * 0.001`, `GetDamageImpactMask(modelConstant) = (modelConstant.z >> 24) & 0xff`.
- `functions_damage.fxh:27` defines `MODEL_IMPACTION_USE_SPHERE`; `:405-493` `ApplyModelDamage` returns at once when `damageImpactMask == 0` (`:419`); else for each bit `i` (`MAX_MODEL_DAMAGE_IMPACTS`), centre `GetModelDamageImpacts(i).xyz`, radius `.w * damageScale` (`functions_pbr.fxh:223-225` calls it with `damageScale = 1.0`), distance `length(positionOS - centre) - radius + borderNoise` (sphere), darkens around the cut, computes the ray exit point, samples `SampelModelVoxelDensity(exitPosOS)` (`:155-164`: `uv = (posOS - cModelVoxelStartOS) / (cModelVoxelSizeOS * cModelVoxelDim)`, `Texture3D .r` with linear-border sampler, **solid if `d >= 0.5`**, `:470/192`), clips see-through pixels (`clip(-1)` at `:231`) and shades the inner face with `cDamageInteriorDiffTex` and `cNoiseTex3D`. `ModelDamageClip` (`:501-564`) does the same discard in the depth pre-pass and shadow map (`model_footer.fxh:203,357`; `model_common.fxh:255`, `model_footer.fxh:159,299` set `output.ImpactMask = GetDamageImpactMask(modelConstant)`). `model_lowpoly.fx:4-5` explicitly `#undef VOLUME_DAMAGE_EFFECT`.

### 2. (d) Bit 16 of `+0x38` is `RenderPropertyFlags` bit 16 — PROVEN

- MAIN/ROOT serializer `0x141cc5e30` (vtable `0x1451ed970` slot 7; XML `.cfg` reader) reads tag `"RenderPropertyFlags"` (`0x1451eba98`) at `0x141cc5e52/0x141cc5e7b` into `[rbx+0x38]`, then masks `and dword ptr [rbx+0x38],0F430E80h` at `0x141cc5e80` (`81 63 38 80 0E 43 0F`), and in the other arm `and eax,0F430E80h` at `0x141cc5e91`. `0x0F430E80 & 0x10000 = 0x10000`, so **bit 16 is kept**; reset `0x141cc5b47` (`48 C7 41 38 80 00 02 08`, `mov qword [rcx+38h],8020080h`) leaves bit 16 clear.
- All damage tests read that same word on the MAIN/ROOT ancestor (walk up `[node+8]` while `vt1()` is not 11 MAIN / 0 ROOT):
  - `0x141cc6140` (MAIN slot 8 `.bfg` reader) `0x141cc6176 41 8B 44 24 38 mov eax,[r12+38h]; 0x141cc617b 0F BA E0 10 bt eax,10h; 0x141cc617f 0F 83 46 07 00 00 jae 0x141cc68cb` — skips `NumDamageImpacts`/`DamageImpacts` if bit 16 is clear.
  - `0x141cb0540` (MODEL slot 8 `.bfg` reader) `0x141cb05d8 F7 43 38 00 00 01 00 test dword [rbx+38h],10000h; 0x141cb05df 74 CA je 0x141cb05ab` — if clear, calls `0x141cb1d50` to clear the voxel fields/texture; if set, reads `VoxelVolume`.
  - `0x141cb02a0` (MODEL slot 22 define assembler) walks the parent chain, `0x141cb030b 8B 5B 38 mov ebx,[rbx+38h]; 0x141cb030e 0F BA E3 10 bt ebx,10h; 0x141cb0312 73 2C jae 0x141cb0340`; when set, adds `"VOLUME_DAMAGE_EFFECT"` (`0x1451eb628`, `lea r8` at `0x141cb031f`) via `0x141cf15f0/0x141cf16d0` (`0x141cb032c/0x141cb033b`). (Then bit 22 = `0x400000` adds `SKIPPED_DEPTH_PRE_PASS` at `0x141cb0340..0350`.)
  - `0x141cb0160` (MODEL slot 5) tests the parent word (`0x141cb01d6`) before calling `0x141cb1770`; `0x141cb1610` (MODEL slot 11 propagate) reacts to changed bit 16 (`(arg2^arg3)&0x410000`, `0x141cb1629`); `0x141ed6bb0` (uploader, below) tests `[rbx+38h]` bit 16 at `0x141ed6bf6` (`F7 43 38 00 00 01 00; 0x141ed6bfd 0F 84 73 02 00 00`).
- Counts: job says 852 of 7,927 `.cfg` carry bit 16 (`0x10000`); spot check `data/cdlc04/graphics/vehicles/skinpack_airships/airship_01/airships.cfg`: `RenderPropertyFlags 201523840 = 0x0C030280`, bit 16 set. Old census: 812 `.bfg` carry `VoxelVolume` (a file can hold several MODELs; `airships.bfg` has 7). Counts not recounted here.

### 3. Where the numbers come from: `.bfg` companion, not `.cfg` XML

- The engine queues **both** `X.cfg` and `X.bfg` for a config (`0x141e59210`: `.cfg` request at `0x141e599bc`, `.cfg`→`.bfg` swap and request at `0x141e59ac3`; `data-loading-speed.md`, "Configs are cached ..."). The XML serializer (slot 7) reads `.cfg`; the binary field reader (slot 8, FileDB read mode, `byte[doc+0x40] != 0`) reads the `.bfg` into the same node: MAIN slot 8 = `0x141cc6140`, MODEL slot 8 = `0x141cb0540`. In the shipped `.cfg` there are no `DamageImpacts`/`VoxelVolume` tags (checked in `airships.cfg` and the extracted airship cfgs); they exist only in `.bfg`.
- **MAIN node** (root object space): `NumDamageImpacts` → byte `+0x138` (`0x141cc689f 41 88 84 24 38 01 00 00`), `DamageImpacts` blob (`N*16` bytes, checked `blob length == N*16` in `0x14009bc00` at `0x14009bc60`) copied to **`+0xB8..+0x137`** (`0x141cc68a7 4D 8D 8C 24 B8 00 00 00 lea r9,[r12+0B8h]`; `0x141cc68af..b3 movzx r8d,al; shl r8d,4`; call `0x14009bc00` at `0x141cc68c1`). Reset `0x141cc5b30` zeroes `+0xB8..+0x137`, byte `+0x138 = 0`, `+0x13C = -1` (`0x141cc5c54..0x141cc5caa`). A property/message setter path (MAIN slot 10 `0x141cc7590`, case opcode `0x2F` at `0x141cc776e`) sets count `min(c>>4,8)`, copies the payload into `+0xB8` and updates every MODEL child via `0x141cb1770` (`0x141cc77fb`).
- **MODEL node**: from MAIN `+0xB8` the 8 entries are copied to **MODEL `+0xD8..+0x157`** by `0x141cb1770` (called from MODEL slot 5 `0x141cb0160` at `0x141cb01db` and MAIN setter at `0x141cc77fb`): source `0x141cb1820 44 0F 10 7D 00 movups xmm15,[rbp]` with `rbp = parent+0xB8+i*16` (`0x141cb180d`, `0x141cb1ad7`), destination `0x141cb1ad1 45 0F 11 7C 2F 20 movups [r15+rbp+20h],xmm15` = `arg1+0xD8+i*16` (`r15=arg1-parent`). Reset `0x141cafd90` zeroes `+0xD8..+0x157`, `+0x160..+0x178`, `+0x198` (`0x141cafe14..0x141cafe86`). For each entry and each transformer of the MODEL's list whose `vt1()==0x17` (23 `ORIENTATION_TRANSFORM`; fields Position `+0x20/+0x24/+0x28`, Rotation quat `+0x2c..+0x38`, Scale `+0x3c`, per `ANNO1800-OBJECT-CONFIG-MAP.md:215`), `0x141cb1770` subtracts Position (`0x141cb1888..0x141cb18a2`), rotates with the conjugated quaternion (`xorps` with `-0.0` at `0x141cb18a6/18db/18f5`), and divides centre and radius by Scale (`0x141cb19f8 divss xmm9,xmm14` for radius; centre `divss xmm2/4/3,xmm14` at `0x141cb1a55/1a86/1a8b`) — inverse orientation into MODEL local object space: `p' = R(q_conj)(p - Pos)/Scale`, `r' = r/Scale`. Other transformer types are skipped. Entries past N are zero because MAIN's array is zeroed.
- **Layout & units (PROVEN):** each entry is `float4` in metres, `xyz = centre OS`, `w = radius OS`; count byte `N` in `1..8`. Example shipped `airships.bfg`: `NumDamageImpacts = 3`, `DamageImpacts = 48 bytes`; entry 0 bytes `18 A2 5F BF E4 5A 9C 40 1B B9 1E 40 4D 4C 9D 3F` = `(-0.8736, 4.8861, 2.4800)`, radius `1.2289 m`. Shader comments `constants_model.fxh:49`: "xyz = CenterOS, w = RadiusOS".

### 4. (c) The voxel picture: shipped `.bfg` `VoxelVolume`, 3-D `R8_UNORM` bytes

- **Shipped per MODEL:** FileDB paths `Config/Models/Config/VoxelVolume/{VoxelDimensions, VoxelStartOS, VoxelSizeOS, Voxels}` (see `anno_bench tags` on `airships.bfg`: 7 `VoxelVolume`s). Read by MODEL slot 8 `0x141cb0540`, read path (`doc+0x40 != 0`): tag `"VoxelVolume"` (`0x1451eb6b8`) lookup in the doc's cached tag map (`0x141cb0609..0x141cb0898`), then `VoxelDimensions` → MODEL `+0x160` (3 int32, `0x141cb08b5..0x141cb08c6`), `VoxelStartOS` → `+0x16C` (3 float, `0x141cb08dd..0x141cb08f2`), `VoxelSizeOS` → `+0x178` (float, `0x141cb0909..0x141cb0919`), `Voxels` raw bytes → `std::vector<uint8_t>` at `+0x180` (`0x141cb0e21..0x141cb0e41`: FileDB blob reader `0x1400b17a0` copies the blob into the vector, then `0x14009c440`). If the tag is missing in read mode, `0x141cb05ab` calls `0x141cb1d50` which frees the texture (`+0x198`), queues it at `[0x1462bc750]+0x488`, sets `+0x198=0`, and sets vector size `+0x188 = +0x180` (empty); **no runtime voxelization fallback in read mode**.
- **Size/format:** `Voxels` is one byte per voxel, `dx*dy*dz` bytes (`VoxelDimensions` x,y,z). Example `airships.bfg`: dims `20 x 28 x 52 = 29120` bytes, `Voxels` max = 29120 bytes; `VoxelSizeOS = 0x3E800000 = 0.25 m`; `VoxelStartOS = (-2.5, -1.0, -6.5)` m; box `start + dim*size` = x `-2.5..2.5`, y `-1..6`, z `-6.5..6.5` m (centred on the model). Value = density `0..255`; shader treats `>= 0.5` as solid (`functions_damage.fxh:192,470,558`).
- **Texture creation:** MODEL slot 3 `0x141caff50` calls `0x141cb1dd0(node)` at `0x141caffaf`. `0x141cb1dd0` builds a 0x20-byte `CTextureDesc` on the stack: `+0x00 = 4` (`0x141cb1e64`, dimension type; 2 = 2-D, so 4 is the volume/3-D kind), `+0x04 = 2` (`0x141cb1e6c`), `+0x08 = 0x0B` (`0x141cb1e74`) = `R8_UNORM` (enum 0x0b, `ANNO1800-MGR-TextureManager.md:629,697`, DDS 8 bpp/R8_UNORM 61), `+0x0C = dimX | (dimY<<16)` (`0x141cb1e7c..1e8e`), `+0x10 = dimZ | (1<<16)` (`0x141cb1e92..1e9d`; depth), mips/flags `+0x14/+0x18/+0x1C` bit-twiddled (`0x141cb1e45..1e60,1ea1..1ead`), name `"VoxelVolumeTex"` (`0x1451eb6f8`, `0x141cb1eb1`), data pointer `rdi = q[node+0x180]` (Voxels begin), creates via `0x141ebdc40` (`0x141cb1eeb`) and stores handle at node `+0x198` (`0x141cb1ef0 48 89 83 98 01 00 00`). `0x141ebdc40` clears descriptor bit0 (`b[arg2+0x1c]&=0xFE`, `0x141ebdc97`).
- **Runtime voxelizer (bake / toggle path, not normal load):** `0x141cb1b50` sets `VoxelSizeOS = 0.25` (`0x141cb1bcd C7 81 78 01 00 00 00 00 80 3E`), calls `0x141cb1f20` (mesh → voxel grid at 0.25 m; dims `max(1,ceil(...))*3`, `0x141cb20a6..0x141cb20b5`; fine voxels written as `0xFF` or `0`, `0x141cb248d`), then `0x141cb25c0` averages each `3x3x3` block to one byte (magic `0x2f684bdb` ≈ 5/27, `0x141cb2784`; sum `255*n` of 27 fine cells → `t8 = floor(sum/27)` [0..255], output `0` if `t8==0` else `(t8+255)>>1`: e.g. n=1 → 132, n=13 → 188, n=27 → 255), copies to `+0x180`, and builds the same texture via `0x141cb1dd0` (`0x141cb1c8e`). It is called from (i) `0x141cb0540` **write/bake branch** `doc+0x40==0` at `0x141cb05ed` (then tags are emitted with FileDB writer calls, not read), and (ii) MODEL slot 11 propagate `0x141cb1610` at `0x141cb1670` when `RenderPropertyFlags` bit 16 is switched on at runtime (else `0x141cb1d50` clears, `0x141cb1675`). Normal render load therefore uses the shipped `.bfg` volume.

### 5. Buffer upload and binding (PROVEN)

- `0x141ed6310` (called from effect binding `0x141d956d0` at `0x141d95987`) resolves shader variable names in the effect: `"cbModelFast"` (`0x14520e2e0`), `"cbModel"` (`0x14520e2f0`), `"cModelMatrixBuffer"`, `"cVoxelTex"` (`0x14520e2f8`, lookup at `0x141ed653a..0x141ed65e3`) → store to binding `+0x11C8`, `"cbModelConfigData"` (`0x14520e288`, `0x141ed65f4..0x141ed66c0`) → `+0x11C0`; byte `+0x11B8` = both present (`0x141ed66d1..0x141ed66eb`).
- `0x141ed6bb0` (called before model draws at `0x141f1e1ed`/`0x141f1e4e0`) does the per-model config bind: tests parent bit 16 (`0x141ed6bf6`), binds `cVoxelTex` variable to `q[MODEL+0x198]` (`0x141ed6c24` virtual call slot `+0x10` with `rdx=[rdi+198h]`), copies the 156-byte (`0x9C`) `cbModelConfigData` image into binding `+0x11D0`: 8 `float4` from MODEL `+0xD8..+0x157` (`0x141ed6c27..0x141ed6c81`), `VoxelStartOS` from `+0x16C/+0x174` (`0x141ed6c85..0x141ed6c9b`), `VoxelSizeOS` from `+0x178` (`0x141ed6ca1..0x141ed6ca7`), `VoxelDim` from `+0x160/+0x168` (`0x141ed6cad..0x141ed6cca`). Layout (matches `constants_model.fxh`): `+0x00` impacts[8], `+0x80` StartOS, `+0x8C` SizeOS, `+0x90` Dim (total `0x9C`); uploaded with `vt9(...,156)`/`vt7(156)`/`vt8(...)` at `0x141ed6d20..0x141ed6e54`.

### 6. (a) Who writes the mask bits 24..31, when, how many, how they go away — PROVEN

- **Per-draw writer: MODEL draw `0x141ca61d0`** (vtable `0x1451eec18` slot 3). It copies the 0x40-byte state from `this+0x28` to stack `rsp+0x40` (`0x141ca61f2..0x141ca6226`; `this = object+0x50`, so state+0x20 = object+0x98). Then:
  - `0x141ca6336 44 8B 96 A4 00 00 00 mov r10d,[rsi+0A4h]; 0x141ca6341 41 D1 EA shr r10d,1` = previous frame's mask from the saved state copy (`this+0xA4` = saved state+0x3C; saved at `0x141ca672a`).
  - config pointer `rax = [rsi-0x40]` (`0x141ca633d`); `N = byte[config+0x138]` (`0x141ca6351 44 0F B6 98 38 01 00 00`); if config==0 or N==0 → mask = 0 (`0x141ca6347..0x141ca6361`).
  - debug override: `[0x1462D7748]+0x310` bit 24 (`shr 24; test cl,1`, `0x141ca6363..0x141ca6377`) → mask = `0xFF` (`mov r9b,0FFh` at `0x141ca6379`).
  - otherwise `B = byte [rsp+0x60]` = low byte of **state+0x20** = the object's damage byte (`0x141ca637e 0F B6 44 24 60`): `m = ((min(N,4)+1) * B) >> 8` (`0x141ca6388..0x141ca63b0`); `phase = (object_addr >> 6) & 31` (`lea rax,[rsi-50h]; sar rax,6; and eax,1Fh`, `0x141ca639f..0x141ca63a7`); `s = phase % N` (`div r11d` at `0x141ca63aa`, remainder edx → ecx); `base = (1 << m) - 1` (`shl r8d,cl; cmp; cmovge; dec`, `0x141ca63b3..0x141ca63bf`); **`mask = ((base << s) & ((1<<N)-1)) | ((base << s) >> N)`** (`0x141ca63c1..0x141ca63d1`: rotate-left of `m` one-bits inside an N-bit field by `s`; for N=8 the 8-bit shift yields mask `0xFF`). Thus **at most `min(N,4)` bits are set at once** (≤4), 0 bits while `m == 0`; thresholds B for first hole: N=1 ≥128, N=2 ≥86, N=3 ≥64, N≥4 ≥52. Which impacts appear depends on the **object's address phase**, not on where shots actually landed; `0x141ca7df0` (called at `0x141ca63fb` when `byte[this+0x20]&2`, with old mask and new mask) only reacts to bits that changed (removed `~new&old`, added `~old&new`), computing world centre/radius from config `+0xB8` and object state matrix (`this+0x78..0x94`) and queueing 0x20-byte records at `[0x1462bc7e8]+0x4578`. Its consumer is not decoded here.
  - **Write into state+0x3C bits 1..8:** `0x141ca63d4 8B 44 24 7C mov eax,[rsp+7Ch]; 0x141ca63d8 25 01 FE FF FF and eax,0FFFFFE01h; 0x141ca63dd/63e1 movzx ecx,r9b; add ecx,ecx; 0x141ca63e3 0B C8 or ecx,eax; 0x141ca63e9 89 4C 24 7C mov [rsp+7Ch],ecx` — mask goes into bits 1..8 of state+0x3C (bit 0 fade flag preserved). State copy is handed to `0x141cbf770` at `0x141ca6500` and saved to `this+0x68..0xA7` at `0x141ca670e..0x141ca672a`.
- **Packed into `modelConstant.z` by `0x141caa610` (BuildInstanceData):** state arg2 `rbp`; `0x141caacc0 44 8B 45 3C mov r8d,[rbp+3Ch]`; `0x141cab08a 41 D1 E8 shr r8d,1`; `0x141cab0a1 44 89 84 24 28 01 00 00 mov [rsp+128h],r8d`; then `0x141cab239 8B 84 24 28 01 00 00 mov eax,[rsp+128h]; 0x141cab240 C1 E0 18 shl eax,18h`; low 24 bits: `rax=[rdi+8]` (`0x141caade1 48 8B 47 08`), `0x141cab075 8B 58 40 mov ebx,[rax+40h]`, `0x141cab1f7 81 E3 FF FF FF 00 and ebx,0FFFFFFh`; `0x141cab246 0B C3 or eax,ebx`; `0x141cab253 89 87 A4 00 00 00 mov [rdi+0A4h],eax` → **`modelConstant.z = (mask<<24) | ([[node+8]+0x40] & 0xFFFFFF)`**. The low 24 bits are the shader's accumulated sequence time ms (`GetAccSequenceTime`, `model_base.fxh:218-223`); its writer was not traced here.
- **Source of B (damage byte):** PROVEN in job 35 (`ANNO1800-04-RDM-MESH-SKELETON.md` §8.7): `CPropertyAttackable` hit points current `+0x3E`, max `+0x40` (`0x140cedf10..41`) → `damage = trunc((1 - cur/max)*255)` → Mesh property `0x152` setter `0x1410673d0` → render message opcode `0x51 OBJECT_SET_DAMAGE` (`0x141c58fe0` posts; handler `0x141c48fa0` → `0x141c5fd40`) → `0x141c5fd7c 44 88 80 98 00 00 00 mov byte [rax+98h],r8b` = render object `+0x98` = state `+0x20`. `0x141ca61d0` reads it as `B`.
- **How they go away:** the mask is **not stored per hit and never accumulates**; it is recomputed every draw from the current damage byte and the constant object-address phase. When HP falls, `B` rises, `m` grows from 0 to `min(N,4)`, and more consecutive impacts (rotated by the object phase) turn on; when HP returns to max (`B=0`) or `N=0`, mask becomes 0 (shader returns at `functions_damage.fxh:419`). With bit 16 clear, `VOLUME_DAMAGE_EFFECT` is not defined and the `.bfg` arrays/volume are not loaded (cleared at `0x141cb1d50`; MAIN reader skipped at `0x141cc617f`).

### 7. What the viewer has today and gaps

**Built 2026-12-27 (renderer, waits for `handin34`):** `files/src/burnt_1800.rs` reads the `.bfg` (impacts, voxel pictures) and the
numbers of the rule from the exe, `render/src/burnt.rs` lays the shipped `functions_damage.fxh` into the scene shader and into the
sun's shadow, `app/src/burns.rs` opens the holes by the hit points that a show takes away, also on parts that move. Which hole opens
first is OURS (dice by the file's name). The movement
pass needs nothing: `movement.frag` keeps only what lies at the depth of the picture. Not covered: the depth pass of blended parts
(`corner_shade::faces_source`) ignores the holes.
CLOSE until it is compared with the game. The rest of this section is the state before.

- `rust/render/shaders/scene.frag` (checked read-only): only cloth damage exists (`u_cloth_damage`, lines ~1522-1527 and ~2194); no `ApplyModelDamage`/`ModelDamageClip`, no `modelConstant.z >> 24`, no `ModelDamageClip` in depth/shadow passes, no 3-D voxel texture or `cbModelConfigData` equivalent (`cModelVoxelStartOS/SizeOS/Dim`, `cModelDamageImpacts`). `rust/files`/`rust/render` have no `RenderPropertyFlags` bit 16, `.bfg` `DamageImpacts`/`NumDamageImpacts`/`VoxelVolume` reader, or damage-byte→mask computation (grep: no matches for `VOLUME_DAMAGE`, `ApplyModelDamage`, `cVoxelTex`, bit 16).
- `rust/effects` (shows `Shelled`/`Bombed`, `aim.rs`, `apart.rs`, `barrage.rs`, `raid.rs`) drives the strikes/effects; it has no model-hole mask or voxel volume input. Viewer status: **MISSING** for model damage holes (the map's existing line ~1005 already notes `VOLUME_DAMAGE_EFFECT` not applied). The shader `functions_damage.fxh` is in the shipped shader set (source), not yet in `rust/render/shaders`; the `.bfg` file is not read by `rust/files` (`.cfg` only).
- To be EXACT one would need: `.bfg` companion read (`NumDamageImpacts`, `DamageImpacts`, per-MODEL `VoxelDimensions/VoxelStartOS/VoxelSizeOS/Voxels`, slot-3 `VoxelVolumeTex`), `ORIENTATION_TRANSFORM` application at `0x141cb1770`, the CPU mask formula above from the damage byte (the viewer already computes cloth damage byte in `files/src/hurt.rs`), a 3-D `R8_UNORM` texture + `cbModelConfigData` (156 B) + `cVoxelTex`, and the shipped `ApplyModelDamage`/`ModelDamageClip` code paths in `scene.frag`/shadow/depth passes.

### 8. UNKNOWN / not checked

- Consumer of the 0x20-byte world-event records at `[0x1462bc7e8]+0x4578` queued by `0x141ca7df0` (`0x141ca8254..0x141ca82ac`), and the meaning/name of `byte[this+0x20]` bit 1 (object `+0x70`) that gates that call — **UNKNOWN**.
- Writer of `[[node+8]+0x40]` low-24-bit sequence time packed into `modelConstant.z` bits 0..23 — not traced here (outside job).
- Full `CTextureDesc` flags at `[rsp+0x14/+0x18/+0x1C]` in `0x141cb1dd0` are bit-twiddled on stack slots whose untouched bits are read-modify-write; type 4 (3-D), +4=2, format 0x0B (`R8_UNORM`), dims and raw data pointer are PROVEN; untouched flag bits are not decoded (**UNKNOWN**).
- Whether a shipped runtime path can switch `RenderPropertyFlags` bit 16 on/off through MAIN setter opcode 0x1F (`0x141cc7663` → MODEL slot 11 `0x141cb1610` → `0x141cb1b50`): the code exists; no shipped producer traced; normal load uses `.bfg` (**UNKNOWN**).
- **Counted 2026-12-27 with our own reader over all shipped files** (`burnt_1800.rs`, a test on the installed game): 852 `.cfg` have bit 16, one of them has no `.bfg`, 47 have no impact, 40 no voxel picture
  at all (that is the difference of 852 and 812); no file without the bit has either. 2,276 MODELs with a picture, the largest 1,392,768 bytes, at most 7 impacts. In two files (`residence_tier05_01_02`,
  `scooter_factory`) one MODEL says 0 x 0 x 0 with 0 bytes: the game makes no texture then (`0x141cb1e3f`: begin == end). The mask formula was read again at `0x141ca637e` to `0x141ca63d1`: it is right.
- (before that count) 852 `.cfg` bit 16 and 812 `.bfg` `VoxelVolume` are taken from the job / old census and spot-checked (`airships.cfg`, `airships.bfg`), not recounted over the whole archive here; the 40-file difference (per-file vs per-MODEL/absent `.bfg`) was not investigated.
- No picture was rendered or compared for this job; no viewer run.
