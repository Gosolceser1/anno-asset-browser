# Anno 1800 island data map — what every island bundle ships, what the engine reads, what the viewer reads

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. Population result (301 island bundles)](#1-population-result-301-island-bundles)
- [2. Unread paths by group (root cause, final)](#2-unread-paths-by-group-root-cause-final)
- [3. File-level reads (one island, `95fc4d69`): 920 declared files](#3-file-level-reads-one-island-95fc4d69-920-declared-files)
- [4. Next steps (ordered by render value)](#4-next-steps-ordered-by-render-value)
- [Migrated findings (from Old docs)](#migrated-findings-from-old-docs)
<!-- contents: end -->

The island-side counterpart of `ANNO1800-ENGINE-MAP.md`: it joins the **shipped island data** (every element/attribute
path of every island bundle, across the whole population) with the **exe reader** for that path and with the **C#
viewer** reader. It answers "why does island data still not read fully": which paths, which system, which cause.

Evidence: `SequenceCore --island-data-audit <gameFolder> <outDir>` (data-only, no rendering; runs `IslandDataAudit`),
the generated `paths-gamedata.tsv` / `paths-rd3d.tsv` / `islands.csv`, the reader sites of
`work/engine/scan/tag-xref-all.tsv`, the class dossiers `research/anno1800/engine/managers/dossiers/*.md`, and the viewer source.
Machine table: **`ANNO1800-ISLAND-PATHS.tsv`** (408 rows: path, occurrences, quoting census, verified dynamic reader,
status, group, engine reader, owner, cause, impact). Regenerate with `work/engine/scan/island_path_coverage.py`,
`island_path_relation.py`, `island_path_reasons.py`.

## 1. Population result (301 island bundles)

| | |
|---|---|
| bundles opened and parsed | **301 of 301**, 0 failed |
| island rows in `islands.csv` (world size, grid, levels, material map, water grids, prop files/instances) | 301 |
| distinct `gamedata.data` paths | 297 |
| distinct `rd3d.data` paths | 111 |
| paths with an Anno1800.exe reader site | **407 of 408** |
| paths with a viewer reader (quoted exactly 58, quoted parent/descendant 65, verified dynamic reader) | **144** |
| paths with no viewer reader | **264** |

So no island file fails to *load*: the container, both FileDB documents and every path decode, and the engine reads
407 of the 408 paths. The gap is which paths get a consumer. The one path without an exe string is
`GameSessionManager/CameraSequenceManager/Sequence/PreviewAudio/KeyframeTypeVisibility` (editor preview-audio
metadata; NOT FOUND in the exe).

Coverage metric caveat (important): the "quoted" column is a source-string census, and the viewer often builds a path
at run time from exe tag strings (`EngineConstant.LeaString` → `$"{terrain}/{activeMap}"`), reads an **array form**
(`MinYArray`/`MaxYArray`/`HasMeshArray` instead of the per-node `Nodes/None/MinY`), or decodes a binary payload by
index. Those readers are listed in the table's `read_by` column and count as read. For the paths with no such reader
the "unread" verdict is real: no class in `src` reaches them.

## 2. Unread paths by group (root cause, final)

| group | paths | occurrences | engine reader (examples) | owner | why the viewer does not read it | frame impact |
|---|---:|---:|---|---|---|---|
| session sound | 13 | **1,876,169** | 0x140267170 (section), 0x140267cf0 handlers, 0x140c3a810 `AmbientMoodGrid`, 0x140c9e3f0 `DatasetCountGrid`, 0x140ca4500 `counts` | `SessionSoundManager` | the ambient-mood grid and sound handlers; the viewer has no audio at all | none |
| area map / spawn zones | 19 | 172,553 | `AreaIDs`: 0x140afd520, 0x14095b0a0 `SparseEnabled`, 0x14095c590 `block`; `SpawnAreaPoints`: 0x140b63df0, 0x141fc36d0 `m_AreaPointGrid`, 0x141fc4560 `m_AreaRect` | area/session managers | gameplay area-id grid and spawn rectangles | none |
| world / street network | 32 | 100,464 | `StreetMap` 0x1402b6720, `VarMapData` 0x140c5e430, `GroundMap` | `WorldManager` / street overlay | the viewer has no street-network reader: `WorldManager/StreetMap/...` is shipped by every island and the engine has Streets passes for it | streets are not drawn from this data (the renderer's `Streets` passes) |
| animal herds | 14 | 29,489 | 0x140867fb0 (section), 0x1409260d0 `HerdAreas`, 0x14096a230 `BBox`/`CellsCount`, 0x1409063a0 `DangerPoints`, 0x140868cf0 `HerdGrid` | `AnimalManager` | animals are gameplay objects the viewer does not spawn | none for props/terrain |
| session / gameplay state (other managers) | 79 | 17,226 | per-section readers (e.g. `GameObjectManager` 0x140884ba0, `PathManager`, `TradeContractManager`, `SelectionManager` 0x1411960c0, `WeatherManager`, …) | the section's manager | no viewer system for these session managers: gameplay/save state, not render inputs | none expected |
| camera sequence manager | 83 | 13,009 | 0x14140a330, 0x14140ae60 | `CameraSequenceManager` | cutscene camera tracks; the viewer runs no sequences | none in a static frame |
| item session state | 15 | 2,436 | 0x1408a8b40 (section), 0x14094b7c0 `ItemMap`, 0x140464030 `AreaBuffs`, 0x140463190 `SessionBuffs`, 0x14092a030 `SetBuffs` | `ItemSessionManager` | item/buff state is gameplay | none |
| world manager state (non-street) | 9 | 1,613 | 0x1468d80f0 and per-field readers | `WorldManager` | remaining world-manager state outside the render path | none expected |

The editor camera states (14 paths, 24,833 occurrences) were the only render-relevant group; the viewer now reads
them with `IslandCameraStates.Read` (this change), so they are no longer in this table. The remaining groups are
gameplay/session/audio data.
The engine code for every group exists (reader addresses above); the gap is the missing viewer system.

### Editor camera states: what is shipped (values from the audit)

301 of 301 islands ship `SessionCameraManager/EditorSavedCameraStates`: 3,010 states in total (~10 per island).
Per state:

| field | files | values seen |
|---|---:|---|
| `View/Up` | 301 | `(0, 1, 0)` everywhere |
| `View/From` | 301 | real editor eye positions, e.g. `427.05, 238.63, 168.09`; `138.10, 30.50, 155.77` |
| `View/Direction` | 301 | unit view directions, e.g. `-0.707107, -0.707107, 0` |
| `Projection/NearClip` | 301 | `0.5` (every state) |
| `Projection/Flags` | 301 | `1` |
| `Projection/FarClip` | 13 | `512`, `1024`, `2048` |
| `Projection/FOV` | 12 | `0.7928` … `0.8829` rad (6 distinct) |
| `Projection/AspectRatio` | 13 | `0` |
| `View/At` | 13 | target points, e.g. `128.18, 2.63, 77.39` (39 entries) |

The engine reads the state through 0x140b50fe0 (`View`/`Projection`) and the projection through 0x141c6cbc0
(`NearClip`/`FarClip`/`FOV`/`AspectRatio`). **Viewer: `IslandCameraStates.Read`** (`src/IslandEditor.Sequence/IslandCameraStates.cs`,
2026-12-05) reads the section with every tag name from the exe lea sites (0x1408ef6a9, 0x1408f0e93, 0x140b512d1,
0x140b515fe, 0x141c6c604, 0x141c6cb8a, 0x141c6c642, 0x141c6c623, 0x141c6d14a, 0x141c6d1fb, 0x141c6cc31,
0x141c6d267, 0x141c6cbf9) and logs the state list; the run `1a594efc` printed
`camera saved editor states: 10 saved state(s), 10 with a Projection; first: [0] From 100,100,0 Dir -0.7071,-0.7071,0 Up 0,1,0 At NOT FOUND Near 0.5 ... Flags 1`
and `SessionCameraManager` moved into the read sections. Applying a state is editor-only in the engine, so nothing
consumes it in the frame; the remaining work is the comparison of the shipped `FOV`/`FarClip` with the viewer's
camera.xml framing (a camera-subsystem decision, not a data gap).


### The 7 sections one run reported (`RO-ISLAND-DATA`)

The single-island viewer run (`95fc4d69`) named 7 `gamedata` sections without a reader: `SessionCameraManager`,
`RegrowManager`, `SessionSoundManager`, `AnimalManager`, `ItemSessionManager`, `AreaIDs`, `SpawnAreaPoints`. The
population audit shows these are shipped by all 301 islands and are the tip of the 278-path gap, not an island-specific
problem (`RegrowManager` is small and falls in the session/gameplay group).

### Read by another route (not gaps)

| path(s) | reader |
|---|---|
| `Terrain/ActiveMap/{x,y,bits}` | `IslandActiveMap.Read`: the path is composed from the exe tag strings 0x141dd6b9b / 0x141dd70f7 / 0x141f7aa7f / 0x141f7aa98 / 0x141f7aad4 (per the project rule: names read from the exe, never typed) |
| `WaterInfos/map`, `WaterFlow/map` | `IslandWater` reads the payload by index; `WaterInfos/height`/`width` are quoted |
| `PropGrid`, `PropGrid/FileNames` | `IslandPropInstance` + `GameDataTree` (`PropGrid/Instances`, the `FileNames` index) |
| `Terrain/Levels/None/Nodes/None/{MinY,MaxY,HasMesh,l}` | the viewer reads the array forms `MinYArray` / `MaxYArray` / `HasMeshArray` (exact quoted paths); the per-node element form is a second shipped representation the engine's node reader 0x141dde390 uses |
| `Terrain/AllNormalMapLevels` | read through `.../Levels/None/Flags` |
| `Terrain/NodeSizeWS` | the per-level `Terrain/Levels/None/NodeSizeWS` is read; the root duplicate is not |

## 3. File-level reads (one island, `95fc4d69`): 920 declared files

The object dependency report of one island: 239 object roots declare 920 distinct files — **574 loaded, 281
found/probed but not consumed, 65 never requested, 0 failed requests**.

| class | count | files | engine rule that gates them | verdict |
|---|---:|---|---|---|
| never requested | 65 | 60 `.rdm` (animation clips `anims/*_walk_*.rdm`, alternate stands), 5 `.psd`, 1 `.prp` (decal grass), 1 `.png` | animation clips are requested when a **sequence/feedback plays** (`rdlf` feedback); decals/scatter when the prop-scatter pass runs; light-beam textures when the light pass runs | correct for a static frame; those systems are decoded in their own maps |
| found but not consumed | 281 | 265 `.rdm` (LOD levels/variations the selected LOD does not use), 13 `.psd` (budget or unselected variation), 2 `.png`, 1 `.prp` | model resolver picks the LOD; the `CTextureManager` streaming budget drops unused maps | expected; every omitted file is counted and printed |

"Files inside fail to read" is therefore a **selection** result, not a loader failure: 0 requests failed; the engine
also loads only the LOD/variation/sequence-selected subset, and the viewer reports its selection per file.

## 4. Next steps (ordered by render value)

1. ~~Editor camera states~~ **done** (2026-12-05): `IslandCameraStates.Read` reads the section and logs every state;
   the shipped `FOV`/`FarClip` comparison against camera.xml is the remaining camera-subsystem decision.
2. **Street network** (`WorldManager/StreetMap`, 100k values): decide the consumer (engine Streets passes) before
   adding a reader; today the viewer draws no street network from it — the largest remaining render-side unknown.
3. Keep the gameplay sections unread but **listed** here and in the ledger; their engine readers are recorded so a
   later system (animals, regrow, spawn areas, items) can be implemented against them.
4. Re-run `--island-data-audit` when the reader map changes; the 408-path table is the coverage metric (130 read /
   278 unread today), and every unread path has its engine reader recorded.

## Migrated findings (from Old docs)

Merged from the docs-migration extracts (`work/engine/docs-migration/extract/batch-*.md`). Each line keeps its evidence label and `src:` citation from the old document. Labels such as LEAD/old doc are leads, not proof (AGENTS.md 3); where a line disagrees with sections 1-2 above, the statements above stand and the line is a conflicting lead.

### BezierPath

- BezierPath (1800): it has no script binding and is a property component. Serializer is at `0x141fb7bc0`. Old doc lists 28 curve functions — [LEAD (old doc, unconfirmed)] — src: Old docs/LAYOUT-PLAN.md:785
- Old ISLAND-READER-CHAIN made a claim about the `rd3d.data` header reader. READER-RD3D-HEADER later corrected it — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:95

### Island / session containers

- Exactly two member names: rd3d.data 301 (one per .a7m) and gamedata.data 394 (301 + 93 .a7t); islands found by content = 301 containers; 301 .a7minfo in 258 folders — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:894-901
- .a7m bundle: RDA with gamedata.data + rd3d.data; .a7t: one zlib gamedata.data, no rd3d.data (92 maps + benchmark = 93) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:907
- .a7me/.a7te XML `<AnnoEditorLevel>` (.a7te FileVersion 3, Dimensions, ChunkSize 64, chunk list) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:908
- .a7minfo dialect B: MapSource/SourceMap, Version/VersionList, ObjectMetaInfo/SlotObjects (ObjectId(8), ObjectGuid(4), Position(12)), ActiveMapGrid; .a7tinfo dialect B root MapTemplate (Size(8), PlayableArea(16), ElementCount(4), TemplateElement/Element) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:909
- 5 shipped packages\*.a7m headers: only magic + u64@0x310 non-zero (colony01_d_06 0x3c2b, colony01_m_06 0x635e8, colony03_a01_01 0x4668d, colony03_d_02 0x21a3, moderate_3rdparty06_01 0x22662); members start 78 01; colony03_d_02 entries gamedata.data off 0x318 csize 7777 usize 58286, rd3d.data off 0x21c3 csize 11388 usize 270947 — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:346-391
- Sizes: moderate_c_01.a7t member pos 792 csize 7,886,840 usize 41,724,553; colony01_m_01.a7t csize 138,257 usize 31,339,861; moderate_l_01.a7m 3,222,729 B (gamedata 1,852,314 + rd3d 11,038,181); WorldSize packed 384<<32|384 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:911-915
- Map gamedata.data names no island (IslandManager empty); arrays HeightMap(33570818), WorldManager/Water and RiverGrid bits(524288), AreaIDs val(8388608), SpawnAreaPoints 48 slot ids — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:916-920
- .a7tinfo element shapes: A (Position(8), MapFilePath UTF-16, Rotation90(1), IslandLabel, FertilityGuids, RandomizeFertilities, MineSlotMapping, RandomIslandConfig) 26 templates, link to island .a7m by path; B (Position, Size(2), Difficulty, Config/Type) 67 random-pool; C (Position, Locked(1), Size(2)) in _dlc12enlarged — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:922-929
- .a7tinfo PlayableArea(16) = Int32×4 (200,200,1464,1464), older "4 floats" — [INFERRED; contradiction recorded] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1397
- colony01_m_01.a7tinfo: MapTemplate Size 0x680×0x680, PlayableArea (200,200,1464,1464), ElementCount 13; .a7t gamedata 91 node names — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:852-855
- .a7t contents: GameSessionManager/SessionSettings [GlobalAmbientName, PlayableArea], TerrainManager [WorldSize]/HeightMap [Width, Height, HeightMap u16 per vertex, no header; 93/93 W×H×2 = blob]; AreaManagerData, IslandManager, SessionCoastManager, SpawnAreaPoints, MinimapManager, SessionCameraManager/EditorSavedCameraStates — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:933-938
- Session WorldSize: 2048×42, 1536×17, 2560×8, 1408×6, …; grid 2·WorldSize+1 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:938-939
- .a7t session HeightMap consumer missing — [OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1445
- Island gamedata values (colony01_d_06): GlobalAmbientName 0x8002 "south_america_caribic_01"; FileVersion 0x8001 = 8; PlayableArea 0x8003 0,0,128,128; WorldSize 0x8004 128,128; Width/Height 0x8005/0x8006 = 257 — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:843-846
- 394 bundles: 255 dialect B, 139 dialect A, 11 ambient documents — [CONFIRMED (catalogue)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:860-861
- rd3d.data dialect not checked byte-wise — [OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1420
- Field → file: ambient ← GlobalAmbientName (ambientsettings/local|global/<name>.xml); material set ← Terrain/MaterialSetFileName; props ← prop_sets.xml; camera ← data/config/game/camera.xml (boot literal 0x50E0330); 19 material-set files mostly developer leftovers — take name from island data (absent on 98 islands → terra_01.xml) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1032-1041, :1296-1297
- gamedata managers moderate_l_01: AreaManagerData, TerrainManager, SessionSettings read; SessionSoundManager 4,910, WorldManager 59 (StreetMap, Water, RiverGrid, EnvironmentGrid), AnimalManager 33, SpawnAreaPoints 32, SessionCameraManager 20, IrrigationManager 4, RegrowManager, SelectionManager, AreaIDs unread — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1002-1007
- Nested AreaManagerData/None/Data (FileDB v1) opened when version sentinel or sibling ByteCount equals payload — [LEAD (viewer rule)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1133-1135
- FileDBReader schemas (community, leads): ctt Downsampled/map UInt16, Data/map Byte, ScaleFactor Single; tmc FileName, PositionsXZ, RotationsY, Coverages, UsedMaterialBits, Indices, Vertices Int16; Island_RD3D maps Int16 except Flags Byte, MaterialIDs2/MaterialAlphas2 Int32, UnitScale, UsingSplitImageHeightMaps, AdaptTerrainHeight; Island_Gamedata_V2 HeightMap UInt16 257×257 — [LEAD (community schema)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1289-1301
- gamedata TerrainManager/HeightMap ≠ rd3d Terrain/CoarseHeightMap/map (66,023 of 66,049 differ); rd3d is runtime source (SerializeBinary from island+0x270) — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1301-1303
- Cached rd3d.xml (viewer output, corroboration only): GritMapWidth/Height 256, PageSize 512, MinMeshLevel 2, TintPageSize 512, NodesPerMeshCluster 32, HeightPageBorderTexels 8, NodeSizeWS 1, 8 Levels, TintsMap 128², GritMap2/SlushMap 64², ActiveMap 16², CoarseHeightMap 257² int16, WaterInfos/WaterFlow 64²×2 int16 — [LEAD (viewer output)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1310-1315
- Open: .a7te chunk IDs vs Dimensions/ChunkSize (3 files); FertilityGuids semantics; SlotObjects slot-type ids; ActiveMapGrid bits 384 B = 3,072 bits vs 2,304 cells; MapSize absent in 4 .a7minfo — [OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1417-1419

### PropGrid instances (rd3d.data)

- PropGrid/Instances/None: Index i32 into FileNames, Position f32×3 Y up world, Rotation quaternion x,y,z,w, Scale f32×3, Color f32×4 RGBA, optional AdaptTerrainHeight (268 records, 7 bush props); world = T·R·S·v; 0 of 2,181,668 instances have non-finite scale — [LEAD (data)]; AdaptTerrainHeight rule [INFERRED] — src: Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:829-838
- Instance Color multiplies per-instance albedo (engine data3.x packed colour proven in shader) — [CONFIRMED (shader lines)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:640-659
- Static placements in AreaManagerData→StaticPlacements[j] (GUID/Variation/Position/Direction) → assets.xml → .cfg; Direction → yaw axis/sign INFERRED — [CONFIRMED (bytes) / INFERRED] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:113-125, :248

### Island bundle layout

- `<island>.a7m` is an RDA bundle whose members are exactly `gamedata.data` + `rd3d.data` on 301/301 islands — [PROVEN (data census)] — src: 07:61, 07:958
- `gamedata.data` = FileDB, root `GameSessionManager/<Manager>/...` (simulation manager tree, objects in `AreaManagerData`); `rd3d.data` = FileDB, root `Terrain` + `PropGrid` + `WaterInfos`/`WaterFlow` — [PROVEN] — src: 07:62-63, 07:117
- Implicit per-island files `_gamedata/<island>/meshes|normalmaps|tintmaps/<L>/<x>x<y>.{tmc,ctt,dds}` loaded by naming rule — [PROVEN] — src: 07:64
- `<island>.a7minfo` is a bundle with payload member `mapinfo.info` (pool metadata, ActiveMapGrid, VersionList, MapSource) — [PROVEN] — src: 07:65, 07:725
- Session map = `.a7t` (RDA, one `gamedata.data`, root `Content`/`FileVersion` 8) + `.a7tinfo` (MapTemplate) + `.a7te` (editor level) — [PROVEN (data)] — src: 07:66
- Engine readers: `gamedata.data` `0x14072f230` -> `0x14088f4e0`; `rd3d.data` `rd3d::CTerrainIsland::SerializeBinary` `0x141dd6890` (header `0x141c72510`) and `PropGrid` `0x141efe3b0`, both from `rd3d::CSession::ProcessResource` `0x141dbdec0` / page loader `0x141dbeeb0`; `.a7minfo` `0x1411710e0`; `.a7tinfo` `0x14072dc00` -> `0x141174580` -> `0x1411748d0` — [PROVEN] — src: 07:69-72
- Island `gamedata` root is `GameSessionManager` itself (no `Content` wrapper), unlike session-map gamedata (`Content/FileVersion 8` then `GameSessionManager`) — [PROVEN (data)] — src: 07:1217-1218, 07:2059
- Counts in island documents: `rd3d.data` 35 attributes / 19 tags; `gamedata.data` 87 tags / 34 attributes (one medium island); NAMES census: island gamedata 110 tags / 68 attributes, island rd3d 20 tags / 42 attributes, island/session info 16 / 26, session gamedata 102 / 68 — [INFERRED (early report / content layers)] — src: 07:1139, 07:3512-3520
- Files of one island:
  - `<island>.a7m`: Resource File V2.2 with 2 compressed members, `gamedata.data` + `rd3d.data`
  - `<island>.a7minfo` (FileDB) and `<island>.a7me` (XML)
  - pages under `_gamedata/<island>/`: `tintmaps/<level>/<x>x<y>.dds`, `normalmaps/<level>/<x>x<y>.ctt`, `meshes/<level>/<x>x<y>.tmc`
  - map images `{active,game,}mapimage_*.dds/.png`
  - [PROVEN (paths)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:1240-1252; Old docs/anno1800/audit/RDA-DATA-12-22.md:1186-1197
- Page level counts: meshes LOD 0…9 (`Levels`, 10 levels), normalmaps 0…5 (`AllNormalMapLevels`, 6 levels); tint pages are 131,200 B typical — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:1193-1195
- The `colony01_l_01` render path touches 2,048 live files (.dds 1,014, .ctt 723, .tmc 288, .data 6, .a7m 2), including `colony01_l_01_dlc12enlarged.a7t|gamedata.data` — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:494-511
- 301 live `.a7m`, with 301 `.a7minfo` and 258 `.a7me` (the 43 without one are mostly `*_river_01`). By path: pool 286, campaign 9, colony01 5 (dlc12 scenario04 hub/trader), benchmark 1. data0..11 holds 151 distinct bundles in 116 directories, with 35 river variants — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:469-473; Old docs/anno1800/audit/RDA-DATA-00-11.md:179-208
- Count note: 00-11 says "exactly one `.a7me` per island directory" (116 in data0..11), while 23-33 counts 258 `.a7me` for 301 bundles. The two agree only if river variants share a directory — [note] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:197; Old docs/anno1800/audit/RDA-DATA-23-33.md:470
- Single-file override: data15 ships only `moderate_dst_01/_gamedata/…/gamemapimage_0.dds` for that island — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:420-422
- `colony01_m_05` has 4 live `.data` members: its own bundle plus the `colony01_m_05_river_01.a7m` pair — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:628-630

### FileDb read/write direction predicate

- Each FileDb codec has two arms chosen by mode byte `*(FileDb+0x40)`: ==0 write (`FileDb_WriteTag`, `FUN_140098f20`, `FUN_1400987a0`, `FUN_140099560`, `FileDb_WriteEnd`), !=0 read (`FUN_1400b1f40` name->id, `FileDb_SelectChunk` `0x14009c350`, `FUN_14009c2d0` element, `FUN_140099350` next tag, `FileDb_ReadString`, `FUN_14009db90`) — [PROVEN] — src: 07:84-89
- `FileDb_ParseFooter` stores 1 into the mode byte (`0x1400991f2 MOV byte ptr [RBX+0x40],0x1`, again `0x140099314`); constructor `FUN_1400982f0` (called `0x14072f2b0`) does not touch it; on the `gamedata.data` path every codec runs its read arm — [PROVEN] — src: 07:92-96
- `ghidra.ps1 role` returned UNKNOWN for all functions except `FUN_14072f230` (READER); this is a project-naming fact, not a function fact — [PROVEN (tool output)] — src: 07:81-83

### `gamedata.data` envelope and root serializer

- `0x14072f230` is the only xref of `"gamedata.data"` (`0x1450dda78`, ref `0x14072f29a`); builds path `<bundle>|gamedata.data` (`"|"` at `0x145050580`), `0x14072f3fc CALL 0x14009c4b0 ReadFromFile`, `0x14072f47a CALL 0x140099120 FileDb_ParseFooter`, `0x14072f496 CALL 0x14088f4e0` root envelope — [PROVEN] — src: 07:121-126
- `0x14088f4e0` root Serialize: reads `"FileVersion"` (immediates `0x73726556656c6946`+`0x6e6f69`) at `0x14088f79c CALL 0x14009c2d0`, type 4; `version < 2` -> whole document wrapped in `"GameManager"` (`0x14088f7ca LEA RDX,[0x145093880]`; read `0x14088f7d9`, write `0x14088f7ed`); root name from `vtable[0x108]` (`0x14088fc83`), body from `vtable[0xa8]` (`0x14088fcb1`); `FileDb_WriteEnd` `0x14088fcdd`/`0x14088fd0c` — [PROVEN] — src: 07:128-135
- Root object = `*(TLS_app+0x208)` (`FUN_1400ea2a0` returns `plVar1[0x41]`, `plVar1 = *(TLS+0x1580)`); its `vtable[0xa8]` island root serializer is UNKNOWN — [PROVEN / UNKNOWN] — src: 07:137-138, 07:4786
- O1 attempts: `"GameSessionManager"` xrefs only `FUN_14072dc00`, `FUN_14097ae20` (script VM), `FUN_1402a4d80` (factory); vtable at the only data xref of `FUN_14072dc00` (`0x159a92fec`) is 4-byte RVAs, ambiguous — [UNKNOWN] — src: 07:4786

### FileDB record type codes

- Code 1 `FUN_140099a40` 1 byte bool (`0x140099aa1 CMP dword ptr [RAX],0x1`); 4 `FUN_1400997c0` int32 (`0x140099820`); 0xc `FUN_14009a690` 3×float (`0x14009ad6e CMP ECX,0xc`); 0x10 `FUN_14009a690`/`FUN_140df5ac0`/`FUN_140df5bf0` 4×float (Rotation quaternion, Color); 0x18 `FUN_14009a690` 3×int64×1/4096 (`0.00024414062`) quantised 3-vector (`0x14009ad73 CMP ECX,0x18`) — [PROVEN] — src: 07:140-148
- Type tags also: `8` 8-byte scalar (`0x140099b61`), `0x10` 16-byte rect (`0x140926e18`); 4-byte scalar int/float raw bits (`0x140099bdd`); strings and arrays have no type assertion — [PROVEN] — src: 07:695-697
- Field names are runtime FNV-1a-64 hashes: `0x141dd68d1 MOVABS 0xcbf29ce484222325`, `0x141dd6a6b MOVABS 0x100000001b3`, bucket `hash & doc[0x38]` (`0x141dd6a94`), chain `doc[0x20]` (`0x141dd6a9e`), memcmp `0x141dd6ada CALL 0x1443d8d00`, 16-bit id at `node+0x30` (`0x141dd6b0c`); no schema table — [PROVEN] — src: 07:692-694

### Typed-helper defaults and writer omit rule

- Default substitute passed as argument and stored before lookup: int32 `0x1400997c0` (`mov edi,r9d` `0x1400997d4`); int16 `0x140099860` (`movzx ebp,r9w` `0x140099874`); bool `0x140099a40` (`movzx edi,r9b` `0x140099a54`); byte tag 1 `0x1400999a0` (`movzx ebp,r9b` `0x1400999b4`, used by `Rotation90`); float `0x140099ae0` (`movaps xmm6,xmm3` `0x140099af9`); UTF-16 string `0x14009da60` (`mov rdi,r9` `0x14009da7a`); vector3 `0x14009a690` (`mov rdi,r9` `0x14009a6bb`); quaternion/rgba `0x140df5ac0`/`0x140df5bf0` built-in (0,0,0,1)/(1,1,1,1) — [PROVEN] — src: 07:513-522
- int32 read arm: `0x1400997dd`/`0x1400997e1` direction, `0x14009980b cmp ebx,-1`/`0x14009980e` not found, `0x140099820`/`0x140099823` wrong tag, `0x140099825` read, `0x140099828` store value-or-default — [PROVEN] — src: 07:524-525, 07:362-367
- Writer omits a field equal to its default: int32 `0x14009982c cmp r9d,[r8]`/`0x14009982f je`; float has no compare (always written, `0x140099c10`/`0x140099c17`); vector3 `0x14009adf3/0x14009ae01/0x14009ae10` ucomiss, `0x14009ae17 je`; string `0x14009db44` -> `0x140054040` UTF-16 strcmp, `0x14009db51 je` — absence = "equals code default" — [PROVEN] — src: 07:527-532
- `LevelSizeX/Z` use accessor `FUN_140099720` (`0x140099780 CMP [rax],4`), not `FUN_1400997c0` (sites `0x141de1992`, `0x141de19a8`) — [PROVEN] (correction C5) — src: 07:697-698, 07:4764

### PropGrid lives in `rd3d.data`, not `gamedata.data`

- Byte-name scan: `gd_moderate_c_01.data` (41,724,553 B) contains `GameSessionManager`, `TerrainManager`, `WorldManager`, `SessionSettings`, `AreaManager`, `ObjectGroups`, `GameObjectLabelMap`, `HeightMap`, `block` and lacks `PropGrid`, `FileNames`, `Instances`, `MapTemplate`, `TemplateElement`, `ElementCount`, `Nuggets`, `Regions`, `NuggetsMasks`, `ObjectLabels`, `TerrainSettings`; `rd3d-moderate.data` (1,334,376 B) has `PropGrid`, `FileNames`, `Instances`, `AdaptTerrainHeight`, `Position`, `Rotation`, `Scale`, `GridWidth`, `Levels`, `TintMapLevels` — [PROVEN (bytes, one island pair); other islands INFERRED] — src: 07:100-108
- `0x141efe40c MOV RAX,[0x145210010]` ("PropGrid") in `FUN_141efe3b0`, only callers `rd3d::CSession::ProcessResource` (`0x141dbe188`) and page loader `FUN_141dbeeb0` (`0x141dbf903`) — [PROVEN] — src: 07:110-113
- `0x1411764b6` is the only code ref to `"rd3d.data"` (`0x1450763e0`) in `FUN_1411763e0`, mounting `L"rd3d.data"` per island via `FUN_1400927b0(path, island+3, L"rd3d.data", 0)` — [PROVEN] — src: 07:114-115

### `gamedata.data` shipped contents (name table)

- `gd_moderate_c_01.data` name table in last ~5 KB (`0x27C9F00..0x27CB288`): root chunk is `GameSessionManager` (id 3); children are manager names as tags; no `MapTemplate`/`TemplateElement`/`ElementCount` layer; `PlayableArea`, `GlobalAmbientName`, `FileVersion` are attributes (`HeightMap 0x8007`, `PlayableArea 0x8003`, `GlobalAmbientName 0x8002`, `FileVersion 0x8001`) — [PROVEN (bytes)] — src: 07:185-193

### Manager type registry

- `0x1402a4d80` `switch (u16 type)` allocates manager and stores its own tag name in the object (`puVar8[1]="AreaFetchManager"; puVar8[2]=0x10`) — managers written/read by name, no table — [PROVEN] — src: 07:197-198
- Literal -> name list: `0x1450dca50` BlueprintManager, `0x1450dcbc0` CameraSequenceManager, `0x1450df420` MemorizeManager, `0x14507af50` InputManager, `0x1450c9118` ShortcutManager, `0x1450948b0` GamepadActionManager, `0x14507ced8` EnvironmentManager, `0x1450ca4a8` UnlockManager, `0x1450f8500` ParticipantUnlockManager, `0x145075fa0` CSlotManager, `0x145093738` GameFileWatchManager, `0x1450f7248` FullscreenMovieQueueManager, `0x1450f84a0` ParticipantMessageManager, `0x1450c8808` PreloadManager, `0x1450765f8` WeatherManager, `0x1450ca6a8` AreaEconomyDependencyManager, `0x1450cb000` AreaFetchManager, `0x1450cb920` AreaPathManager, `0x1450cb6e0` AreaItemManager, `0x1450cb298` AreaIncidentManager, `0x1450cb728` AreaLogisticManager, `0x1450cb740` AreaNeedUnlockManager, `0x1450f4b48` AreaWideNeedsManager, `0x1450cb758` AreaMoneyManager, `0x1450cbe50` AreaProductDeltaManager, `0x1450cbf10` AreaRailwayManager, `0x1450f4928` AreaResidenceConsumptionManager, `0x1450f4648` AreaRandomManager, `0x1450f4860` AreaSaturationTrackerManager, `0x1450f4ad8` AreaTransporterManager, `0x14507b798` BlacklistManager, `0x14507b168` ActionsManager, `0x14509c240` NewsManager, `0x1450c89e0` RewardsManager, `0x1450ca5e0` WebBrowserManager, `0x1450ddc10` HighlightManager, `0x14509c380` AdManager, `0x1450755f0` SessionParticipantManager, `0x145076048` StreetOverlayManager (lower bound; 44-name island census is upper bound) — [PROVEN] — src: 07:199-211

### `ObjectGroups`

- 2 occurrences in `gd_moderate_c_01.data`; writer `0x140c2ae20` (`0x140c2ae5b CALL 0x140098f20`, tag literal `0x14510d928` @ `0x140c2ae54`; per entry `0x140c2ae8e CALL 0x14009db90(param_1,&DAT_14504cb43,tmp)` + `0x140c2ae9a CALL 0x140c36140` body) — [PROVEN] — src: 07:215-217
- Reader `0x140c35060` (mode!=0): `0x140c350a8 CALL 0x14004f950` (literal @ `0x140c3509c`), `0x140c350b6 CALL 0x1400b1f40`, `0x140c350d6 CALL 0x14009c350`, `0x140c350f1 SHR RAX,0x1` (count = children>>1, name+value per entry), per entry `0x140c3512a CALL 0x14009db90`; type `map<string, ObjectGroup>` — [PROVEN] — src: 07:217-220
- `ObjectGroup` body `FUN_140c36140` — [UNKNOWN] — src: 07:220, 07:4788

### `Nuggets` / `Regions` / `NuggetsMasks` / `ObjectLabels` / `TerrainSettings`

- `Nuggets`: exe has only substrings (`NuggetsVertex` `0x1451e4be0`, `CNuggetsAPIImpl` `0x1451f6060`, "Passed Nuggets API..." `0x145498cb0`) and log category `"NUGGETS"` `0x145094500`; 0 in both data samples — not a gamedata document — [PROVEN] — src: 07:226
- `NUGGETS` log category registered `0x14033f155 CALL 0x140440d90` (same registrar as SYSTEM, FILESYSTEM, ASSERTS, RENDERER, PATHPLANNER, TEXTENGINE, SOUNDENGINE); `nu::CNuggetsAPIImpl` (string `0x1451f6060`, older text typo `0x141f6060`; `NuggetsAPIImpl.cpp`) is a render-engine array container — [PROVEN] — src: 07:231-233
- `Regions` literal `0x1452d45e0`; `0x142182ea0` reads FileDb field "Regions" (`0x142182ee7 FUN_14008cbc0`, `0x142182f02 FUN_140077b40`); also referenced by `FUN_142307040`, `FUN_14434c660`, `FUN_1584cf140`; owning document UNKNOWN — [PROVEN reader / UNKNOWN document] — src: 07:227, 07:233-236, 07:4789
- `NuggetsMasks`/`ObjectLabels`/`TerrainSettings`: 0 hits in exe (scan of 403,488,768 B initialised blocks + 430,808,600-byte image) and in both samples — [NOT FOUND]; engine has `GameObjectLabelMap` — src: 07:228-230, 07:4791
- These five names are document-type names in the `.a7minfo` `VersionList` (`EditorFile` v3, `SessionSettings` v2, `CameraSequences` v2, `ObjectLabels` v2, `TerrainSettings` v2, `ObjectGroups` v3, `NuggetsMasks` v2, `Regions` v2, `Nuggets` v8), not `gamedata.data` tags — [PROVEN (decoded data)] (correction C20) — src: 07:2624-2627, 07:4779

### `MapTemplate` serializer chain (`.a7tinfo`)

- `0x14072dc00` called from `rdgs::CSessionLoaderJob::Execute` (`0x1407323f5`); builds "GameSessionManager" (`0x14072e23a MOVUPS XMM0,[0x145076dc8]`, `0x14072e244 MOVZX ECX,word ptr [0x145076dd8]` "er", size 0x12); write path `0x14072e583 CALL 0x1400b1cc0` (intern); read path FNV + `0x14072e4d5 CALL 0x14009c350`; body `0x14072e674 CALL 0x141174580` — [PROVEN] — src: 07:152-155
- `0x141174580`: "FileVersion" (`0x14117483e`), `0x141174854 LEA RDX,[0x1450dda38]` "MapTemplate", `0x141174864 CALL 0x140099350`, body `0x14117487d CALL 0x1411748d0` — [PROVEN] — src: 07:157-158
- `0x1411748d0` MapTemplate body order: 1 "Size" (`0x145050510`) `FUN_1402386c0` @`0x14117490b` -> obj+0x08; 2 "PlayableArea" (`0x145150d90`) `FUN_140926dc0` @`0x14117491e` -> +0x60; 3 "InitialPlayableArea" (`0x145150ea8`) @`0x141174931` -> +0x70; 4 "RandomlyPlacedThirdParties" (`0x145150e88`) write `FUN_14024fc70` @`0x141174954`, read `FUN_14024f820` @`0x14117494d` (`0x141174947 CMP byte ptr [R13+0x40],0`) -> +0x80; 5 "Filename" only kind in {7,0xb} (`(kind-7)&~4==0`, `0x141174959..0x141174964`) `FileDb_ReadStringField` -> +0x10; 6 "ElementCount" int32 (`0x141174c21 CALL 0x14009c2d0`); 7 ElementCount x "TemplateElement" `0x141175116 CALL 0x141175ac0` (write `0x141175169 CALL 0x1411753f0`) -> +0x30..0x38; 8 per manager `0x141175196 CALL [RAX+0x30]` virtual post-load — [PROVEN] — src: 07:160-171
- `0x141175ac0` (one element): `0x141175d96 CALL 0x14009c350`; "TemplateElement" `0x145150ec8` (`0x141175daf` write tag); "ElementType" from immediates `0x6d656c45`/`0x54746e65`/`0x657079` at `0x141176086`; switch 0 -> `0x14117619b CALL 0x1411768f0(alloc 0xf8)` default manager, 1 -> alloc 0x40 vtable `PTR_FUN_145152610`, 2 -> alloc 0x18 vtable `PTR_FUN_145152650`, 3 -> `0x1411760f6 CALL 0x141176660(alloc 0x90)`, 4 -> `0x1411760d8 CALL 0x141179560(alloc 0x90)`; body `0x1411761b2 CALL 0x14118c870` — [PROVEN] — src: 07:173-177
- Template shape: `FileVersion · GameSessionManager{FileVersion · MapTemplate{Size, PlayableArea, InitialPlayableArea, RandomlyPlacedThirdParties, Filename(kinds 7/0xb), ElementCount, TemplateElement×N{ElementType, <manager fields>}}}`; §2.3 is the template variant of the same family that the unresolved `vtable[0xa8]` walks — [PROVEN / INFERRED family link] — src: 07:179-181, 07:192-193

### `.a7tinfo` XPath catalogue and element defaults

- `FileVersion` int32 `0x1411745e5`; `MapTemplate/Size` 2×int32 (X +8, Y +0xc) `0x14117b5f1`/`0x14117b5fa`; `PlayableArea`/`InitialPlayableArea` rect `0x141174901`/`0x141174914`; `RandomlyPlacedThirdParties` bool `0x14117493d`; `Filename` string `0x14117497f` — [PROVEN] — src: 07:745-749
- `TemplateElement/Element/Type` int, dispatch `0x14118c8aa CALL [rax+0x10]`, site `0x14118ca06`; `Difficulty` `0x14118ca22`; `MapFilePath` string `0x141177d2b`; `Position` 2×int32 `0x141177cee`; `Locked` bool 1 byte default false `0x141177d04`; `Rotation90` 1 byte default 4 `0x141177d5d`; `IslandLabel` container `0x141177e1d`; `RandomIslandConfig/FertilityGuids`/`RandomizeFertilities`/`MineSlotMapping` `0x141176e9e`/`0x141176eb8`/`0x141176ed5` — [PROVEN] — src: 07:750-757
- `Locked`: `0x141177cf7 xor r9d,r9d`, literal `0x14506b5f0`, `0x141177d04 call 0x140099a40`; `Rotation90`: `0x141177d4d mov r9b,4`, literal `0x145151158`, `0x141177d5d call 0x1400999a0`; both 1-byte (`0x140099a01 cmp dword [rax],1`/`0x140099aa1`; `0x140099a0a mov byte [rdi],al`) — [PROVEN] (corrects int32 claim, C8) — src: 07:634-637, 07:4767
- `Rotation90` default 4 is outside shipped 0..3 (4/71 templates, 27 values); consumer treatment not established; never fold `4 & 3` — [UNKNOWN] — src: 07:637-638, 07:666, 07:4799
- Data census (71 maps, FileDBReader 3.0.3 + `a7tinfo.xml`): `ElementCount` 11/13/15...; `PlayableArea` x0 y0 x1 y1 in cells; `Size` map size in cells (interpreter says cannot simply be changed); `TemplateElement` 1,400 slots; `Config/Type/id` 0 Normal, 1 Starter, 2 Decoration, 3 ThirdParty, 4 Pirate; `RandomIslandConfig/value/Difficulty/id` 0 Normal 1 Hard; `Element/Size` Large/Medium; `ElementType` 0 load named island, 1 randomize, 2 ship position; `Position` = lower-left corner of island square in cells; `MapFilePath`/`IslandLabel`/`FertilityGuids`/`MineSlotMapping` (int64 id + int32 guid)/`RandomIslandConfig`/`Rotation90` only in campaign templates (4/71) — [PROVEN (data + interpreter comments)] — src: 07:2027-2055
- Session-map findings: 71 maps; sizes 1408/1536/1600/1664/1856/2048/2560 cells; 1,400 island/ship slots (`ElementType` 1 random island, 2 ship); 4 maps name islands via `MapFilePath`, 67 pool templates pick by `Config/Type/id` — [MEASURED (data census)] — src: 07:2000-2002
- Contradiction: SESSIONS.md early report counts 93 `.a7tinfo` templates / 176 island elements (all `.a7m` resolved) vs SESSION-AUDIT 71 maps / 1,400 slots; §8.1 also says 93 `.a7t/.a7te/.a7tinfo` each — both recorded — [INFERRED vs MEASURED] — src: 07:3970-3976, 07:1996, 07:880
- SESSIONS.md per-template ElementCount / elements-with-path table (e.g. `moderate_c_01.a7tinfo` 48/33, `colony_03_sp` 55/46, dlc12 `*_dlc12enlarged` variants, all moderate pool templates 0 paths); first-element table (path, label, position 0,0, rot, fertilities) e.g. `moderate_c_01.a7m` continental_island rot 1; attribute `IsEnlargedTemplate` exists in info family — [INFERRED (early report)] — src: 07:3978-4126, 07:3828

### `.a7te` editor level

- `AnnoEditorLevel` root, `FileVersion` 3, `Dimensions/X`/`Z` editable map size in cells, `ChunkSize/X`/`Z` 64, `Chunks/Column` and `Chunks/Column/Chunk` "XxZ" (64,961 chunks over 71 maps); no terrain, objects or camera — [PROVEN (data)] — src: 07:2013-2023, 07:2545-2546
- `.a7me` (`<AnnoEditorLevel>`, FileVersion, Dimensions, grid) is never read by the renderer; 258 files — [MEASURED (data census)] — src: 07:2826

### Session `gamedata.data` (map) census

- Every map carries the same 36 `GameSessionManager` managers; 22 have no child in any map (`AIUnitManager`, `ActiveTradeManager`, `AnimalManager`, `AreaLinks`, `AreaManager`, `BlueprintManager`, `CSlotManager`, `DiscoveryManager`, `IncidentManager`, `IslandManager`, `LoadingPierManager`, `MessageManager`, `MilitaryManager`, `PathManager`, `RegrowManager`, `SessionCoastManager`, `SessionEconomyManager`, `SessionFreeAreaProductivityManager`, `SessionParticipantManager`, `SessionRandomManager`, `StreetOverlayManager`, `VisitorManager`) — [MEASURED (data census)] — src: 07:2003, 07:2535
- Session height field always `2·Size+1` per edge; `Water`/`RiverGrid` bit grids of `Size²/8` bytes; `AreaIDs/val` two ints per cell, every cell `(2,0)` (second int UNKNOWN); `EnvironmentGrid` `(Size/4)²` values; 211/325 gamedata paths optional, all map-specific objects/editor annotations under `AreaManagerData/.../AreaObjectManager` — [MEASURED (data census)] — src: 07:2004-2008, 07:2122, 07:4812
- Session manager profile table (paths per manager): AIConstructionManager 2, AreaIDs 4, AreaManagerData 150, CameraSequenceManager 70, GameObjectManager 3, ItemSessionManager 6, SelectionManager 4, SessionCameraManager 10, SessionSettings 5, SessionSoundManager 3, SpawnAreaPoints 6, TerrainManager 6 (PROVEN), WorkforceTransferManager 2, WorldManager 29, rest 1 — [MEASURED (data census)] — src: 07:2063-2098
- `AreaManagerData/None/Data/Content/AreaObjectManager` session children: `EditorObject` (AmbientArea {AmbientAreaName, InnerRadius, OuterRadius, IsEnabled}, CommentBox {Author, CommentText, Color}, Direction, ID, Mesh{DyeColorDetail, Flags/flags, Orientation, Scale, SequenceData/CurrentSequenceStartTime}, ObjectFolderID, ParticipantID/id, Position, guid), `GameObject` (Attackable, Attacker, Collector, CommandQueue{BasePosition, BaseRotation, Commands, SpecialAssignment, Stance, StateMain, StateParams{AttachObject/ObjectID, AttachRadius, Object/ObjectID, OptimalAttackMovementData{OptimalAngleWS, OptimalDistanceWS}, Radius, StateOnQuitPassiveAttack}, StateSub}, Draggable, FeedbackController{CurrentSequence, OverrideSequence, SequenceStartTime}, Infolayer/Icons, ItemContainer/KamikazeDecal, Mesh{Flags, Orientation, SequenceData{CurrentSequenceID, CurrentSequenceStartTime, Dirty, IdleSequenceID}}, MetaPersistent/MetaID, Nameable, PropertyTradeRouteVehicle{PlannedLoad, RouteStatus, TargetBuildingID, TargetLoadingHarbour}, QuestObject{ObjectWasVisible, OverwriteVisualParticipant, QuestIDs}, Rentable/Tenant, Selection, Sellable/allowedBuyers, ShipMaintenance, SoundEmitter/TimeBudget, UpgradeList{ElectricityUpgrades, HasElectricity, UpgradeGUIDs, UpgradeSets}, Walking{ArrivalTimer, CombatRange, DriftingForce, DriftingOffset, LastDeltaDirDelta, LastDirLogic, LastDirView, LastPos, LastTickPos, LastWaystepPos, Moving, OldUnitID, PreventDriftBack, Reservation{Direction, Position, RectSize packed two int32}, TargetPosition, Way}), `GameObjectIDCounter`, `NaturePreset/objects`, `NonGameObjectIDCounter`, `ObjectGroupCollection/ObjectGroups/None/GameObjects`, `ObjectGroupFilterCollection/Root/Filter/None/{Filter,FolderID}`, `QueuedChangeGUID`, `QueuedDeletes` — [MEASURED / INFERRED per row (data census)] — src: 07:2134-2285
- Session `CameraSequenceManager` paths (Asset/Cam/SequenceAction keyframes: Interpolation, ManualTangentMode, TangentIn/Out as packed 2×float hex, Time, Value; BreakableFirstLastTangents/SameWeightFirstLastTangents one hex byte per keyframe; `AssetCreationGUIDOverride`, `GUID`, `variation`, `ScriptContent`, `SequenceCount` 1/9/12) — [INFERRED / MEASURED (data census)] — src: 07:2295-2366
- Session `SessionSettings`: `GlobalAmbientName` (PROVEN, e.g. `Moderate_01`, `south_america_caribic_01`), `NorthAmbientName`/`SouthAmbientName` UTF-16 on 1/71, `PlayableArea` = template rect — [PROVEN / INFERRED / MEASURED] — src: 07:2455-2461
- Session `TerrainManager/HeightMap/{Width,Height}` = 2·cells+1 (2817/3073/3201), `WorldSize` = map size in cells; `WorldManager/EnvironmentGrid/EnvironmentGRid` (game's spelling) 1 value per 4×4 cells; `RiverGrid`/`Water` bits PROVEN 1 bit per cell; `StreetMap/StreetID/val` 0 = none; `VarMapData` sparse blocks x/y 16 — [MEASURED / PROVEN (data)] — src: 07:2482-2530
- Session tags only in session gamedata: `Constraint`, `FogOfWarGrid`, `SequenceConstraint`; attributes `ConstraintCount`, `ConstraintType`, `EditorSessionGUID`, `FarClipPlane`, `HasFogOfWarGrid`, `NorthAmbientName`, `SouthAmbientName`, `ScriptContent`, `Target`, `variation`, `GUID` — [INFERRED (early report NAMES)] — src: 07:3562, 07:3587, 07:3676, 07:3768-3769, 07:3789, 07:3795, 07:3815

### `colony01_l_01` session study

- Files: `.a7te` 24,031 B -> 29,282 B XML; `.a7tinfo` 924 B -> 13,626 B; `.a7t` 172,515 B -> 123,041,432 B (RDA v2.2, one member `gamedata.data`, `map_Gamedata.xml`) — [MEASURED] — src: 07:2541-2543
- `.a7tinfo`: Size `1856 1856`, PlayableArea `200 200 1656 1656`, ElementCount 15 (`ElementType` 1 ×14, 2 ×1), Size Large×5/Medium×5, types Starter×4, ThirdParty×3, Pirate×1; 15 slot positions listed (e.g. slot 1 `416 576` Large Starter; slot 15 type 2 `1616 1608`) — [MEASURED] — src: 07:2547-2555
- Campaign template `campaign_chapter03_colony01` names `data/sessions/islands/pool/colony01/colony01_3rdparty04_01/colony01_3rdparty04_01.a7m`, `IslandLabel LaFortuneIsland`, `id ThirdParty`, `Difficulty Normal` — [MEASURED] — src: 07:2556-2558
- `gamedata.data` 126 paths: `Content/FileVersion` 8; `TerrainManager/WorldSize 1856 1856`; `HeightMap` 3713² = 13,786,369 zeros (flat); `StreetID val` 3,444,736 zeros; `Water`/`RiverGrid` bits 430,592 zeros (1856²/8); `EnvironmentGRid x 464` -> 215,296; `AreaIDs val` 6,889,472 = every cell (2,0); `SpawnAreaPoints` 32 `None` (16 with m_XSize/m_YSize 1856); `AreaManagerData ByteCount 351`; `EditorSavedCameraStates` = 10 identical defaults (From 100 100 0, Up 0 1 0, Direction -0.7071 -0.7071 0, Flags 1, NearClip 0.5) — [MEASURED] — src: 07:2560-2580
- Verdict: empty New World pool map; islands are separate `.a7m` bundles chosen at session start; Dimensions = Size = WorldSize = 1856; chunks 841 — [PROVEN (FileDBReader wiki + a7tinfo.xml comments + SerializeBinary formula)] — src: 07:2582-2585

### `.a7minfo` reader

- Resolver `.a7m` -> `.a7minfo` (`0x141171137`/`0x141171169`), member `mapinfo.info` (`0x1411711d1`), FileDB open `0x14117122b`; gates: open failure `0x1411712b8`, blob <4 bytes `0x1411712c5`, trailer marker -3 `0x140099164`; no version gate — [PROVEN] — src: 07:725-727
- `.a7minfo` absent is tolerated; world becomes 1024×1024 (`0x1407328d7 MOV dword [rsp+0x50],0x400` / `0x1407328df ... 0x400`) — [PROVEN] — src: 07:727-728
- `MapSource`/`SourceMap` do not exist in the exe (0 ASCII, 0 UTF-16 in 430 MB image), but data carries `MapSource/SourceMap` on 301/301 `.a7minfo` (UTF-16 `.a7me` path) — [PROVEN both] (C6) — src: 07:728-729, 07:1044, 07:4765
- XPaths: `MapSize` 8-byte (2×int32, `0x14025d4e2 CMP [rax],8`) absent -> session 1024×1024; `DefaultSessionGUID` int32 `0x1411709d1`; `ActiveMapGrid/x`/`y`/`bits` `0x141170c8f`; `ActiveMapRect` 16-byte rect `0x141170cc8`; `ObjectMetaInfo/SlotObjects` container `0x141170fe4`; `Version/VersionList/None/FileTypeName` string `0x1411921ff`; `.../FileVersion` int32 `0x14117075e` — [PROVEN] — src: 07:731-739
- Census 301 `.a7minfo`, 12 fields: `MapSize` 0 islands; `ActiveMapGrid/x,y` 301 (16, 32, 96...); `ActiveMapGrid/bits` 301 (32-1,152 B); `MapSource/SourceLayerGridUUID` 43 (36-char GUID); `SourceLayerGridName` 43 (8 B int64 `3544437851673749874` though schema says String/UTF-8); `VersionList` FileTypeName/FileVersion 301 / 2,709 (`EditorFile`, `SessionSettings`, `CameraSequences`, ... / 1..15); `ObjectMetaInfo/SlotObjects/None/None/{ObjectGuid 4 B, ObjectId 8 B, Position 12 B}` 153 islands / 5,809; `SlotObjects/None/value/id` Int16 153/417; `ActiveMapRect` 0 (declared in `a7minfo.xml` only) — [MEASURED (data census, project FileDB reader)] — src: 07:1039-1050
- CONTRADICTION (C7/O19): FileDBReader 3.0.3 + `IslandFormats-46.182\a7minfo.xml` decode prints `<MapSize>128 128</MapSize>` and `<ActiveMapRect>0 0 128 128</ActiveMapRect>` (DECODED-ISLANDS), vs project reader finds `MapSize` on 0/301 and `ActiveMapRect` on 0; unresolved which decode is right — [OPEN] — src: 07:2623, 07:1041, 07:1052-1055, 07:4766, 07:4804
- DECODED-ISLANDS `.a7minfo` stats: pool sessions 137, dlc11 37, dlc03 33, dlc06 27, dlc12 23, dlc01 18, dlc10 14, eoy21 12 = 301; MapSize (=GridWidth/NodeSize = WS) 64×28, 128×105, 192×41, 256×13, 320×82, 384×29, 768×3; `ActiveMapRect` populated sub-rects (`0 0 320 320` ×22, `24 24 296 296` ×20, ...) — MapSize alone over-estimates bounds up to 15 %; Versions `EditorFile` v3 ×212 / v4 ×89, `Nuggets` v8 ×295 / v9 ×6 — [INFERRED (historical decode, see O19)] — src: 07:2628-2633
- Real world size = `GridWidth·UnitScale`; `--editor-level-audit` 301 match — [MEASURED] — src: 07:1055, 07:1098
- `Sequence/IslandCatalog.cs` derives the container as sibling `.a7m` of each `.a7minfo` — [viewer, LEAD (old doc, unconfirmed)] — src: 07:1163-1164

### Registration routes and load order

- Four routes, dispatch by template element `Type`: (1) explicit `.a7tinfo` `MapFilePath` (`0x141177d2b`), no pool/region/difficulty; (2) template slot with candidate pool `RandomIslandConfig` (`0x1411771f9`) supplying placement + FertilityGuids + RandomizeFertilities + MineSlotMapping; (3) `RandomIsland` asset `FilePath` + `IslandRegion`/`IslandType`/`IslandDifficulty`/`IslandSubRegion` (`0x1423583e0` ff.) weighted by `RandomAssets`/`SpawnProbability` (`0x142357b53` ff.) — Region/Type/Difficulty filter the pool, never the file; (4) scenario `ScenarioBaseAssetGUID`/`DeletedBaseAssetGUID` (`0x142034350`) selects a base asset, not an island file — [PROVEN] — src: 07:768-776
- Literal `RandomIsland` (`0x1452ae210`) is not a lookup key (0 RIP-relative, 0 qword, 0 RVA-dword, 0 FNV-1a-64 refs); route 3 reached by class/vtable; an island file named by none of these routes is not selectable — [PROVEN / INFERRED] — src: 07:778-779
- Template route: `.a7tinfo` (`0x14073282c`) -> map generation (`0x14072fb11`) -> `gamedata.data` (`0x14073020b`) -> `rd3d.data` (`0x140730526` -> `FUN_1411762d0`) -> header/levels/pages (`0x141dd6f8d` -> `0x141de37e0` -> `0x141dd0700`); `.a7minfo` not read before `rd3d.data` on this route — [PROVEN] — src: 07:783-785
- Load route: asset GUID resolve (`0x14073284d`) -> `.a7minfo`/`mapinfo.info` (`0x1407328ce`) -> world size applied (`0x140732902`) -> `gamedata.data` (`0x140732960`) -> terrain post + island object (`0x140732983`) — [PROVEN] — src: 07:786-787
- First abort gate: `rd3d.data` `Version` (`0x141dd6f79`); tolerated-absent `MapSize` silently changes the world — [PROVEN] — src: 07:789-790

### `rd3d.data` blob hand-off (not a header reader)

- `FUN_1411763e0` (`0x1411763e0..0x141176658`) walks `*(this+0x30)..*(this+0x38)`, filters `element->vtable[8]` in {0,3,4}, casts with `FUN_144997054`, tests `vtable[0x38]`, fetches member with `FUN_1400927b0(out, element+0x18, L"rd3d.data", 0)`, submits `thunk_FUN_14f8ebe50(renderEngine, threadIdx, id, blobPtr, blobSize, *(byte*)(element+0x38), threadId)`, notifies `param_3[7]->vtable[0x10]` — [PROVEN] (correction C1) — src: 07:332-336, 07:4760
- Only CALL `0x141176358` in `FUN_1411762d0`, whose only caller is `0x140730526` in `FUN_14072f8c0`; other ref `0x159ae1844` is `.pdata` entry #48,987 — [PROVEN] — src: 07:336-338
- `FUN_140288470` (second `rd3d.data` hit) is the setter: copies string to `this+0x90`, posts session-create-terrain via `FUN_140288620` (per-thread `rd3d::CMessageQueue` at `*(*(DAT_1462d6d58+0x70)+tid*8)`, vtable `+0x30` begin(opcode) / `+0x38` append / `+0x40` submit, fallback `FUN_141c626a0(DAT_1462d6d58, id, 0x10)`; opcode is an argument, e.g. `0x76` in `rdgs::CRegrowManager::CutTree` `0x1408d59c0`); caller `0x14072f611` in `FUN_14072f5c0` — [PROVEN] — src: 07:340-343
- Chain: `FUN_14072f8c0` (unidentified) `0x140730526` -> `FUN_1411762d0` (posts create-terrain) -> `0x141176358` `FUN_1411763e0` (blob) -> `thunk_FUN_14f8ebe50` — [PROVEN] — src: 07:349
- O10 `FUN_14072f8c0` not identified (called from three `0x14072xxxx` session/resource functions); O11 does `thunk_FUN_14f8ebe50` re-parse `rd3d.data` UNKNOWN; O12 `thunk_FUN_14f8ed6a0`/`FUN_1400927b0` "fetch member by name" INFERRED — [UNKNOWN / INFERRED] — src: 07:4795-4797

### Island `gamedata.data` manager census (301 islands)

- 44 managers; on 301: AIConstructionManager, AIUnitManager, ActiveTradeManager, AnimalManager, AreaIDs, AreaLinks, AreaManager, AreaManagerData, BlueprintManager, CSlotManager, CameraSequenceManager, DiscoveryManager, GameObjectManager, IncidentManager, IslandManager, ItemSessionManager, LoadingPierManager, MessageManager, MilitaryManager, PathManager, RegrowManager, SelectionManager, SessionCameraManager, SessionCoastManager, SessionFreeAreaProductivityManager, SessionParticipantManager, SessionRandomManager, SessionSettings, SessionSoundManager, SpawnAreaPoints, StreetOverlayManager, TerrainManager, VisitorManager, WorkforceTransferManager, WorldManager; partial: MinimapManager 209, CoopPingManager 191, SessionEconomyManager 180, IrrigationManager 156, MemorizeManager 140, SeasonManager 94, CSelectionCursorManager 84, WaterManager 39, SessionCooldownManager 32 — [MEASURED (data census)] — src: 07:3084-3130, 07:1221
- MANAGERS-ALL node stats (max/total nodes, child tags): WorldManager 30,714/85,936 (EnvironmentGrid, RiverGrid, StreetMap, Water 301; AirBlockerGrid 27); SessionSoundManager 29,387/917,657; AreaIDs 2,307/22,853 (`block` 22,552); CameraSequenceManager 520/3,402 (`Sequence` 54); AnimalManager 125/5,411; SpawnAreaPoints 52/15,169 (`None` 4,956); SessionCameraManager 32/9,632; IrrigationManager 18/753; ItemSessionManager 12/2,432; empty-on-every-island managers listed — [INFERRED (early report)] — src: 07:3459-3503
- Managers empty on every island (MEASURED): AIConstructionManager (PlannedSettlements only), AIUnitManager, ActiveTradeManager, AreaLinks, AreaManager, BlueprintManager, DiscoveryManager, IncidentManager, IslandManager, LoadingPierManager, MessageManager, MilitaryManager, PathManager, SessionCoastManager, SessionFreeAreaProductivityManager, SessionParticipantManager, SessionRandomManager, StreetOverlayManager, VisitorManager — [MEASURED (data census)] — src: 07:1340-1705
- `AnimalManager`: `HerdAreas/None` 166/301 ×2,254 {BBox, CellsCount, ConstructionArea 119, DangerPoints/None (two packed int32) + size, RandomPoint (two packed int32)}; `HerdGrid/{bits,x,y}` 301 (x,y 128/192/256) — [MEASURED / INFERRED] — src: 07:1353-1368
- `AreaIDs`: x/y 128/192/256; `val` 217/301 two ints per cell; sparse `SparseEnabled`/`block/{default,mode 0..2,values,x,y}` on 84 — [MEASURED / INFERRED] — src: 07:1370-1382
- `AreaManagerData/None/{ByteCount,Data}` = embedded area-object document (2.9-1,206 KB per island) — [MEASURED] — src: 07:1392-1397, 07:865
- `CSlotManager/SnapPartner/None` 2/301 ×56 int64 — [INFERRED] — src: 07:1407-1411
- Island `CameraSequenceManager/Sequence` on 50/301 (Asset/Cam/PreviewAudio/SequenceAction keyframe trees; `PreviewAudio/FilePath` dev path `E:\Anno7\production\postlaunch\ggj\...`; `SequenceAction/Action/ScriptPath` `data\eoy21\sessions\maps\green_game_jam\`; `SequenceActionName` `Scene Overlay`) — [INFERRED (data census)] — src: 07:1413-1497
- `GameObjectManager/{GameObjectLabelMap (id->label, 34/301 entries), DynamicObjectGroupCollection/ObjectGroups 54/301}` — [MEASURED / INFERRED] — src: 07:1507-1513
- `IrrigationManager` (Enbesa) 156/301: `IsInitialized` 52, `m_StaticTileGrid` sparse 155 — [MEASURED] — src: 07:1519-1532
- `ItemSessionManager` children: AdditionalAreaEffects 155, AdditionalSessionEffects 155, AreaBuffs (None 8193 on 2), DynamicRangeSources 150, ItemMap, ProductItem, SessionBuffs, SetBuffs, SpecialItemRewardsEarned 1, TrackedPaths 155 — [INFERRED] — src: 07:1538-1554
- `RegrowManager/TreeMap/{bits,x,y}` tree-occupancy bit grid 301 — [MEASURED] — src: 07:1580-1586
- `SeasonManager` 94/301: CurrentSeason/NextSeason (AddedTime `9223372036854775807`), OverwriteSeasons, SeasonEndTime/SeasonStartTime 0, UsedSeasons — [MEASURED / INFERRED] — src: 07:1588-1598
- `SelectionManager/SelectionGroupController/StoredSelections` 300/301 — [INFERRED] — src: 07:1600-1608
- `SessionCameraManager/EditorSavedCameraStates/None` 301 ×3,010 (10 per island): Projection {AspectRatio, FOV (0.79279...), FarClip 512/1024/2048, Flags 1, NearClip 0.5}, View {At, Direction, From, Up 0 1 0} — [INFERRED (data census)] — src: 07:1610-1625
- `SessionCooldownManager` 32: MonumentEventArea, MonumentEventCooldown — [MEASURED] — src: 07:1631-1635
- `SessionSettings`: `GlobalAmbientName` 301 PROVEN (ambient document stem, e.g. `Colony_02`); `HasAirGrid` 27; `PlayableArea` 301 all `0,0,0,0` on island documents; `TimeOfDay` 28 float (0.375, 0.39, 0.435); `VegetationPropSetName` 240 — [PROVEN / MEASURED] — src: 07:1653-1660
- `SessionSoundManager/AmbientMoodSoundHandler/AmbientMoodGrid/DatasetCountGrid/{val/None/counts/None/None, size, x, y (16/24/32)}` 301; `EnvironmentHandler` 301 — [INFERRED] — src: 07:1662-1676
- `SpawnAreaPoints/None/{m_AreaPointGrid, m_AreaRect, m_XSize, m_YSize}` — [INFERRED] — src: 07:1678-1687
- `TerrainManager/HeightMap/{Width,Height (129/257/1537), HeightMap}`, `WorldSize` packed (e.g. `1099511628032`; second int = extent) — [INFERRED] — src: 07:1693-1700, 07:761
- `WorldManager`: `AirBlockerGrid` 27 (1 bit per cell, air units blocked); `EnvironmentGrid/EnvironmentGRid` 1 value per 4×4 cells; `RiverGrid` PROVEN river bit grid; `StreetMap/StreetID` one street id per cell; `StreetMap/VarMapData` 179 and `V2_VarMapData` 121 (sparse per-cell variant map, v2 layout; values `data` 13/23 islands); `m_QuayReplacementExecuted` 121; `Water` PROVEN water bit grid — [MEASURED / PROVEN / INFERRED] — src: 07:1715-1766
- `WaterManager` 39, `WorkforceTransferManager/ParticipantData`, `MinimapManager` 209, `MemorizeManager` 140, `CoopPingManager` 191, `CSelectionCursorManager` 84, `SessionEconomyManager` 180 (no children on islands) — [MEASURED] — src: 07:1499-1712
- 187 of 297 island gamedata paths are not on every island (listed) — [MEASURED] — src: 07:1804-1992

### AreaManagerData objects (island)

- `AreaManagerData/None/Data/Content/AreaObjectManager/<container>/objects/None`: `GameObject` 254 islands / 57,757; `EditorObject` 238 / 14,260; `Prop` 35 / 21,178; total 281 islands (20 none), 93,195 objects; `EditorObject` children `CoastLine` 369/369, `Lake` 6/6, `River` 521/536; 279 distinct names, 376 relative paths — [MEASURED (data census)] — src: 07:977-981
- Per-field object populations (281 islands): `guid` 93,195; `ObjectFolderID` 268/61,511; `Prop/Position` override 49/21,804; `Direction` 273/79,290 (scalar yaw); `Variation` 259/47,840; `Mesh/Scale` 259/24,009; `Mesh/Orientation` 71,391; `Mesh/DyeColorDetail` 228/30,612; `DynamicVariation/ConfigFilename` 2; `ParticipantID/id` 92,211 (984 none); `Selection/Detected`, `Blocking`, `QuestObject`, `QuestIDs`, `Mesh/Conditions` 45-245 islands / 9,347-37,019; `SoundEmitter` 161/34,518; `Building`/`Residence7`/`ProductionState`/`Factory7` 179/18,305; `Mesh/Flags`, `Mesh/Flags/flags`, `Prop/RenderFlags`, `River/RenderFlags` (281/281/26/80; 71,391/71,360/5,464/306); `River/RenderOrder` (76, 350); `Prop/DisablePropGridHandling` (29, 11,754); `BezierPath/Path/...` 167/3,125; `ItemContainer/KamikazeDecal` 7/21 (only Decal name); no cloth node (`cloth` 0 of 279) — [MEASURED (data census)] — src: 07:983-997
- `QuestObject/ObjectWasVisible`/`OverwriteVisualParticipant` are quest state, not scene visibility — [INFERRED] — src: 07:997-998
- One-island object census (moderate_c_01, 6,365 objects): `guid`/`ID`/`Position`/`ObjectFolderID` 6,365; `Mesh/Orientation` 6,365 (e.g. `0 -0.70710677 -0 -0.70710677` ×1,830); `Direction` 5,806 (`4.712389` ×2,333); `Mesh/Scale` 526; `Variation` 1,582; `Mesh/DyeColorDetail` 6,347 (`255 255 255 255`); `River/...`,`BezierPath`,`CoastLine` 22/79/3; `Mesh/DyeColor` 64 (`-1` ×59); `Mesh/Flags/flags` 6,364 (`1` ×6,361, `3` ×3); `Mesh/SequenceData/{CurrentSequenceID,IdleSequenceID}` 169 (`1000` ×83, `3000` ×12, `0` ×73); `CurrentSequenceStartTime` 6,365, `Dirty` 17; `FeedbackController/*` 5,403 (`-1`); `QuestObject` 596; `ParticipantID/id` 6,365 (`8` ×6,364, `15` ×1); `BirdFlock/{AreaExtents,AnimalCount}` 21, `Herd/AnimalCount` 11; `RandomMapObject` 112 — [MEASURED (data, 1 island sample)] — src: 07:908-928
- `guid` (lowercase AreaManagerData) exe read site — [INFERRED] (C12); `Objects/None/GUID` read CONFIRMED: `0x140ab200e LEA RDX,[0x1450580ec "GUID"]`, `0x140ab200b XOR R9D,R9D`, `0x140ab2018 CALL 0x140099720` in `FUN_140ab1fa0` (Objects serializer, also `InternalID`/`ParentID`); int readers `0x140099720`, `0x1400997c0`, `0x140708c60` — [PROVEN] — src: 07:828-832, 07:4771
- Engine read sites NOT FOUND for `SequenceData` (now partly traced §11), `Mesh/DyeColor`, `Mesh/Flags/flags`, `QuestObject/*`, `ParticipantID/id`, `StreetMap/StreetID`+`VarMapData`, `RiverGrid`, `WorldManager/Water`, `EditorSavedCameraStates`, `BirdFlock`/`Herd`/`HerdAreas`, `FeedbackController/*`, `RegrowManager/TreeMap`, `SeasonManager/*`, legacy `Nodes` (MinY -8); `Terrain/ActiveMap` read at `0x141dd7101`; `Terrain/Flags` read `0x141c72bee` — [NOT FOUND / PROVEN read] — src: 07:934-941, 07:4810

### `gamedata.data` paths read by the viewer (engine sites not located)

- `GameSessionManager/TerrainManager/WorldSize` (2×int32; second = extent), `WorldManager/Water`, `WorldManager/RiverGrid` (x,y,bits), `SessionSettings/GlobalAmbientName`, `SessionSettings/VegetationPropSetName`, `AreaManagerData/AreaObjectManager/GameObject/objects` (guid, Variation...), `DynamicVariation/ConfigFilename` (per-placement direct config) — [UNKNOWN engine site] — src: 07:761-764

### Corrections (island documents)

- C1-C21 recorded: C2 `Terrain/Version` required exactly 2; C3 `MaterialIDBlockSize` default 4 not 0; C4 `MaxMeshLevel` default 8 omitted on disk; C5 LevelSize accessor; C6 MapSource not engine field; C7 MapSize disagreement; C8 Rotation90 1 byte; C9 CEngineSettings+0x91 direction; C10 RegisterPass 2 refs not 3 (`0x159b2b8b4` is `.pdata` entry #74,255); C11 `FUN_141ddc8f0` releaser; C12 GUID; C13 file-ref rule not adopted; C14 meshes L0/L1 placeholders; C15 L2 128 texel/WS; C16 DDS offset 76; C17 `_CTT` wrapper; C18 RiverGrid parsed only; C19 reader walks every container; C20 VersionList names; C21 MaterialIDBlockSize data value 2 vs default 4 no conflict — [PROVEN per row] — src: 07:4758-4780

### Open items (island documents)

- O2 `PropGrid+0x30/+0x38/+0x40` third vector UNKNOWN; O3 `ObjectGroup` body; O4 `Regions` owner; O5 PropGrid consumer walking `session+0x220`; O6 NuggetsMasks/ObjectLabels/TerrainSettings NOT FOUND; O14 Rotation90=4; O19 MapSize decode; O23 `SlotObjects` binding; O25 object-field read sites; O27 `AreaIDs/val` second int, session HeightMap unit — [UNKNOWN / NOT FOUND / OPEN] — src: 07:4787-4812
- Proposed ledger: object-field census over 301 islands by descending `AreaManagerData/None/Data`; `.a7minfo` `SlotObjects`, `ActiveMapGrid/bits`, `SourceLayerGrid*` unreported — [LEAD (old doc, unconfirmed)] — src: 07:4853-4857

### AreaManagerData and session data

- AreaManagerData → object creation unresolved: 0x140b65050 selects chunk; 0x14088ec50 → 0x140afc6d0(this+0x50) → 0x140afd9c0 (type key, sorted 16-byte table via 0x140afe770, TLS, 0x1407b2f70 returns +0x50 receiver, 0x140afdcf4 calls slot +0xa8); table 0x14510dde0 maps +0xa8 → 0x140c0bdd0, slot 0 → 0x140c102a0 (reads Variation, SkinGuid, ObjectFolderID, Position, calls 0x140c0cfe0 CGameObject::Create) — not linked to 0x140afd9c0 — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:952-957
- RDM path 0x141edac80 is particles (ParticleMeshVB/IB), not static placements — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:957-958
- "AmbientArea" 0x145071188, 0x145071208, 0x145181326 config strings, no loader xref; ambient uses *AmbientName strings — [NOT FOUND] (loader) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:962-963
- moderate_c_01.a7t: RDA 2.2, 7,841,535 B, one gamedata.data 7,840,666 stored / 41,736,149, FileDB v1 (79 tags, 46 attributes, GameSessionManager…AreaManagerData; FileVersion, GlobalAmbientName, PlayableArea, WorldSize, Width, Height, HeightMap, ByteCount, Data) — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1131-1134
- CameraSequenceManager (Sequence, CamerasAtTime, Cam, AllKeyframes, SequenceAction, Asset) is session data (.a6cam = asset form); no MaterialSet in session: island Terrain/MaterialSetFileName else DefaultMaterialSetName (viewer IslandSceneLoader.cs:164,497-502) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1134-1137
- Which island instances a session places (IslandManager not decoded) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1146-1147
- Scene capture (viewer tool) 114/114 river islands: splines 536 River, 271 CoastLine, 4 Lake, 1,663 without water child; knots 24,482; placements 72,367; waterfalls 3,105 visual + 1,646 audio; spline id = (guid, sub-path index) (GUID 1001608 owns 5 rivers); guid 100961 → waterfall_02_bttm.cfg, configFilename null on all 184 placements (link only via assets.xml); grids WaterInfos 192×192 (4 B/cell), WaterFlow, WorldWater/RiverGrid 384×384 (0.125 B/cell); census 135 scenes 74,772 placements: ParticipantID 100 %, Mesh 76.4 %, ObjectFolderID 69.1 % (191 folders), AmbientMoodProvider 19.5 % — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1206-1222
- Scene unknowns: spline closure (no attribute in BezierPath/BezierCurve/TangentScale), knot u0 (1 2.8995419 1), rotation semantics, .rdp reader; moderate_l_03 GUID 1001608 empty box ±3.4028235E+38 — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1224-1227

### rd3d.data Terrain fields and material-set selection

- 203/301 rd3d.data carry Terrain/MaterialSetFileName (UTF-16, 96 B, full game path; schema `Anno1800Island.Rd3d.xml:52`); 98 omit the attribute entirely (not empty) -> engine default terra_01.xml — [PROVEN data] — src: T10:257-260, T10:286
- Terrain attribute list (colony02_d_01): Version, GridWidth, GridHeight, NodeSize, UnitScale, MaterialMapWidth/Height, MaterialIDBlockSize, TintMapWidth/Height, GritMapWidth/Height, PageSize, MinMeshLevel, TintPageSize, NodesPerMeshCluster, UsingSplitImageHeightMaps, HeightPageBorderTexels, NodeSizeWS, MaterialSetFileName(96), MaterialIDs2(65536), MaterialAlphas2(262144) — [PROVEN data] — src: T10:260-263
- No other shipped source names a material set: gamedata.data SessionSettings has only GlobalAmbientName(48), PlayableArea(16), VegetationPropSetName(6); 93 .a7t maps 0 hits; 154 entries under data/config/engine 0 hits — [PROVEN absence scan] — src: T10:264-269
- Set selection: south_america_01 126, arctic_01 33, colony02_01 26, colony_02_dlc10_scenario02 14, terra_01_campaign_uncle 2, colony02_01_storyisland_03 1, terra_01_st 1, absent 98 — [PROVEN data] — src: T10:277-286
- Per-island lists by set (and all-slot ids not in set, information only) — [PROVEN data] — src: T10:288-360
- Whether arctic_01 etc. layer over a base set: no shipped file says — [UNKNOWN] — src: T10:362-363
- Install identity: file.db v3 live=442,067 md5 4e72cc883480ea26b719089537dd6981; checksum.db verified; 301 .a7m audited — [LEAD (old doc, unconfirmed)] — src: T10:251-255
- Typical header: GridWidth 4096, UnitScale 0.03125 (128 WS), material 256^2 block 2, tint 512^2, PageSize 512, NodeSize 32, NodesPerMeshCluster 32 — [PROVEN data] — src: T10:273-275, T10:867-868
- Island extents and raster densities (1800: 1 id block/WS, 2 alpha texels/WS) — [PROVEN data] — src: T10:528-537
- GritMap2 / SlushMap / TintsMap / BaseTextureData / ActiveMap / CoarseHeightMap sizes (see TERRAIN-MAP Resource delivery) — [PROVEN data / LEAD] — src: T10:1014-1017, T10:1469-1477
- PropGrid: FileNames[i] + Instances/None/{Index,Position,Rotation,Scale,Color}; every tree is a PropGrid record; one island 1,848 instances / 99 FileNames — [PROVEN data] — src: V11:52-54, V11:146-150, V11:199-202
- gamedata.data GameSessionManager/SessionSettings/VegetationPropSetName (string 0x145150d40, 21-byte std::string) read at 0x141171990 (`141171bc3`, `141171f67`), used as lookup key via FUN_1443d8d00 (3 sites) — [PROVEN] — src: V11:154-165
- .tmc ground objects carry one <Coverages> byte each; engine stores coverage in scale.y (`prop_grass.fx:18`, `prop_pebble.fx:16-18`) — [PROVEN shader + data] — src: V11:1012-1016 **[Job 261, naming WRONG if read as alpha/coverage, 2026-12-31: the stored value is the plant's HEIGHT `scale.y = Coverages/255` (0x141ddfb4e/b5f; prop_grass.fx ENABLE_PROP_Y_SCALING); old word "coverage" means height, not alpha.]**
- Every PropGrid placement has Color=(1,1,1,1) (distinctColours=1 over 2,082,706 placements) — [PROVEN data] — src: V11:922-927

### PropGrid in rd3d.data

- `<island>.a7m|rd3d.data`: `PropGrid/FileNames/None` UTF-16 paths (`\`->`/`), `PropGrid/Instances/None/Index` int32 LE, `PropGrid/Instances/None/Color` 4 floats — [PROVEN (game data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:95-101,271
- 301 .a7m; 15,927 prop-file entries, 2,181,668 instances, 0 out-of-range; regions: Old World 95/5,690/841,425; New World 77/4,936/976,842 (2 missing, 3 empty); Enbesa 27/1,112/26,777; Arctic 33/628/17,725 (10 empty); scenario02 14/407/15,455 (1 empty); scenario03 37/1,583/106,450; campaign 9/715/113,917; hub/trader/community/benchmark/eoy21 — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:106-118
- 0-226 files per island (median 55); max 161,484 instances (colony01_c_01); no south_america* stem — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:120-122
- 14 empty grids (nodes present, 0 attributes): colony03_d_02/04/06/07/09/10/11/12/14/15, colony01_dggj_03/05/07, scenario02_blocker_01 -> 299 clean / 2 failing (older 285/16) — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:124-131,968
- colony01_m_06(+_river_01) reference rocks_coast/rock_coast_01..03.prp NOT FOUND; .brp twins ship (1,372/1,165/3,994 B) + 30 .dds; 40 instances; viewer .prp->.brp stem fallback — [PROVEN data; fallback INFERRED, not engine-traced] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:133-143
- Deep check moderate_3rdparty06_01 99/1,848; colony01_m_05 87/15,866; colony03_a01_01 42/1,975; distinct==count; 227 .prp + 1 .brp; no .cfg/.ifo/.bfg in grids — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:145-156
- Whole game 653 distinct paths (.prp 652/15,849 entries; .brp 1/78); 650/653 exist, 15,924/15,927 resolve — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:164-169
- .prp text `<Prop>` header, .brp binary (e.g. high_wheeler.prp 865 B SimplePBR) — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:157-161
- Session-layer (gamedata.data) objects are outside PropGrid — [LEAD] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:172-173
- Per-island counts for all 301 islands in source appendix A — [PROVEN (data)] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:1052-1104

### enginesettings XML and prop culls

- default.xml (3,863 B) / extended.xml (3,868 B): <EngineSettings><ViewDistance><QualityLevel0..4>, 13 leaves each; no engine.ini keys, no vsync/resolution/MSAA/shader/texture — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1785-1792, 2235
- Choice by +0xe5 bit 1 in CRenderEngine::Create 0x141c3f7b0 (0x141c3f81f..0x141c3f846; extended 0x1451e4a60, default 0x1451e4ac0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1794-1808
- Reader loop 0x141c352e0 (EngineSettings 0x141c35308, ViewDistance via 0x145f046f8, max 5, "QualityLevel%d" 0x1451e3a80, call 0x141c72190 at 0x141c35416); QualityLevel5 ignored; missing-level init UNKNOWN — [PROVEN]/[UNKNOWN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1810-1827
- default.xml L0..L4: ViewDistance 450/500/550/650/750; ObjectViewDistance 375/425/450/525/600; ClusterStart 180/180/190/200/200; ClusterView 400/450/500/575/675; TerrainCacheSizeFactor 1.05/1.15/1.25/1.40/1.55; DClusterCacheSizeFactor 1.0/1.1/1.2/1.4/1.6; MinimumObjectSizeInPixels 12/12/10/8/6; PropFadeDistanceMultiplier 120/50/30/20/20; LOD0 0/0/20/20/30; LOD1 0/20/40/50/60; LOD2 40/40/70/90/100; LOD3 110/130/150/180/200; LOD4 375/425/450/525/600; extended L4 ViewDistance 1250 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1829-1847
- Other copies: data0.rda packages/* QualityLevel0 ViewDistance 300 / ObjectViewDistance 300; data11.rda cluster fields; packaged islands ship own copy — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1849-1858, 2061
- ObjectViewDistance cull 0x141da6d90: type 7 x240 (DAT_14550de54), types 2/3 x PropFadeDistanceMultiplier, else d2; vs ObjectViewDistance^2 -> 0x141e50380 — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1984-1994
- Prop types PTR_DAT_1451f17f0: SimplePBR, Plant, Grass, Pebble, Arctic, Decal, Terrain, Decal Detail, Impostor — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1996-1998
- MinimumObjectSizeInPixels: max-extent*scale/(dist*0.39363 [0x14550d68c]) * 540.0 [0x14550ded8] < +0xb8 -> cull; LOD 5 variant at renderer.c 116179 — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:2000-2015
- 540.0 refs 0x141c90fbe, 0x141d147d2, 0x141caa81d, 0x141cbce18, 0x141cbf86a; older "zero refs" was a scanner blind to 0x0F opcodes — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:2015-2023, 2240
- Record consumers +0x98/+0xbc/+0xb8 cull, +0xb0 terrain, LOD ladder; slot read 0x141da0fe5 — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:981-983
- Viewer cull counts and log values — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:2028-2049

### Island documents and port rules (Anno 1800 side)

- .a7minfo ActiveMapRect is interleaved x0,y0,x1,y1 (valid 301/301; x0,x1,z0,z1 invalid on 142); 252/301 smaller than the map; viewer does not read it — [PROVEN (game data)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:697
- Island data model: gamedata.data GlobalAmbientName, VegetationPropSetName; rd3d.data GridWidth, GridHeight, MaterialSetFileName, TintsMap, ActiveMap, WaterInfos, WaterFlow, PropGrid; material set fields (GritTiling, CliffDiffuseTexture, per material ID/Type/FileName/Repetition/…); ordering contracts (material <ID>/list order, PropGrid FileNames ↔ Instances/Index); .a7t/.a7te/.a7tinfo templates (66) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:751
- CoarseHeightMap (width−1)/2 = extent; height/tint Flags grids = GridWidth/(PageSize·2^L); LOD ladder ceil(GridWorld/NodeSizeWS(L)); mesh page grid ceil(LevelSize/NodesPerMeshCluster) — [LEAD (viewer audit rules)] — src: Old docs/anno1800/ANNO1800-24-PORT-1800-117.md:151
- MaterialIDBlockSize 2 in measured islands (3 islands) vs exe default 4 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-24-PORT-1800-117.md:69
- Registration: RandomIsland record in assets.xml (187 in 1800) with IslandRegion/IslandDifficulty/IslandType; .lnk files route — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-24-PORT-1800-117.md:162
- Look (light, sky, fog, LUT, water colours) belongs to the session (GlobalAmbientName), not the island — [INFERRED] — src: Old docs/anno1800/ANNO1800-24-PORT-1800-117.md:114
- Validator design (SequenceCore --validate-island, rules 0–12, FolderIslandSource; only rule 0 enforced by engine) — not implemented — [LEAD (design)] — src: Old docs/anno1800/ANNO1800-24-PORT-1800-117.md:118
- .ifo dummies: harbourblock01, docklandsmodule01, slot_station (BezierPath/StartPositionDummyName), mining_ground/mountain (WorkAreaPath), MeshHeightMap — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:759

### BezierPath / BezierCurve (Anno1800.exe sha256 c323fd6be31bef2cfd30…, BN view_3)

- Data: assets.xml 104,190 `<Asset>` (earlier 102,589 from data33 copy); 1 `Template BezierPath` (GUID 1001475, `AssignDefaultParticipant 1`); 11 assets carry BezierPath (6 self-closing + 5 open); templates WorkAreaSlot 3, WorkAreaRiverSlot 2, none 2, BezierPath 1, Lake 1, River 1, Coastline 1; AssignDefaultParticipant 1,057+15 / AssignDefaultProfile 0; CreatedInPathEditor assets 5 props 1; TransformOnlyStartPoint 5; StartPositionDummyName 5/2; TangentScale 0 in XML; PathColor 14/1 — [PROVEN (game data)] — src: Old docs/anno1800/BEZIERPATH.md:20-35
- No script binding: Lua 5 + sol2 (not Luau); 0 occurrences of AddPoint/CalculateApproximation/GetApproximationPosition/FxLerp in ASCII/UTF-16 (hashing not ruled out) — [NOT PRESENT] — src: Old docs/anno1800/BEZIERPATH.md:37-44
- Component vtable 0x145123cb0 (RTTI locator 0x1455f7760, obfuscated name `.?AVOGV::.?AVUFE`): slot 0 0x140d01020 dtor; slot 8 0x140d010d0 name accessor ("BezierPath" 0x14511c6d8); slot 19 0x140d01120 "Path" serializer; slot 20 0x140d01110 `mov eax,0x17a` type id (INFERRED) — [PROVEN slots; id INFERRED] — src: Old docs/anno1800/BEZIERPATH.md:46-56
- Correction: 0x159ac1330 is the .pdata RUNTIME_FUNCTION {0x140d010d0,0x140d01107,unwind 0x588213c}, not a dispatch slot — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:58-61
- 0x140d01120 two-way serializer: curve at component+0x10 (`0x140d0119b lea r14,[rsi+0x10]`), `cmp byte [rdx+0x40],cl` mode byte (0 -> write arm 0x140d01477); read arm 0x140d01431 sub_14009c350 select chunk, 0x140d01440 call 0x141fb7bc0; write arm WriteBegin("Path") / 0x141fb7bc0 / WriteEnd; then 0x140d019a5 bounds 0x141fb5d50, 0x140d019af tessellate 0x141fb6420 — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:63-78
- 0x140d01120 instruction sites: mode test `0x140d011a8 cmp byte [rdx+0x40],cl`, `0x140d011ab je 0x140d01477` (write arm); write arm `0x140d01481 call` WriteBegin("Path"), `0x140d0148c call 0x141fb7bc0`, `0x140d01494 call` WriteEnd — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:67-72
- After load 0x140d01120 walks points (`mov r12d,0x3c` 0x140d016fc), transforms each p relative to first with normalised quaternion (negated, / squared norm 0x140d01761-0x140d01774); link to TransformOnlyStartPoint not read — [INFERRED (OBSERVED)] — src: Old docs/anno1800/BEZIERPATH.md:224-227
- Curve field serializer 0x141fb7bc0 (BN `bezier_curve_props_parse`, really two-way): TangentScale +0x20 default [0x14550d5e0]=0x3e2aaaab=1/6; SegmentMinimum +0x24 [0x14550d580]=0.1; SegmentThreshold +0x28 [0x14550d460]=0.001; Minimum/Maximum +0x50/+0x5c vec3 `0x14009a690`; Closed +0x2c `0x140099a40` default 0; BezierCurve points +0x08; PathColor +0x30 R9D=0xffff00ff tail `jmp 0x1400997c0` (BN name ReadU32OrDefault suspect, also writes); write skips default within FLT_EPSILON (0x34000000), abs mask 0x7fffffff at 0x14550f880 — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:80-105
- Points `cmp byte [rdi+0x40],0` at 0x141fb8291: read 0x140099350 finds "BezierCurve", 0x141fb86f0 resize, 0x141fb9490 per 0x3C point; write 0x141fb8306 -> 0x141fb8a00 WriteBegin("BezierCurve") — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:95-102
- Point 0x141fb9490 (tag "" at 0x14504cb43 -> `<None>`) -> body 0x141fb5480: p +0x00 vec3; i +0x0C; o +0x18; d +0x24 8 B (0x140099f60); w +0x2C float (0x140099ae0, default 0); u0 +0x30 vec3; stride 60 (0x3C); BN shows `data_1450509ec[4]` hiding 0x1450509fc — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:107-123
- Curve functions (block 0x141fb4e10-0x141fb97c6, 28 fns): 0x141fb5c30 add point (`add qword [rcx+0x10],0x3c`, 6 callers) CONFIRMED; 0x141fb5bc0 wrapper (8 callers in 0x142489d40/0x14248cc60); 0x141fb5d50 bounds (0x7f7fffff/0xff7fffff init, into +0x50..+0x64) CONFIRMED; 0x141fb5e80 tangent update (Closed, TangentScale, sqrtss) CONFIRMED; 0x141fb6420 tessellator (24-byte entries `add [r13+0x40],0x18`) CONFIRMED; 0x141fb71d0 recursive subdivision INFERRED; 0x141fb69f0 evaluate position (+0x68, lookups 0x141fb7000/0x141fb70c0, 16 callers) INFERRED; 0x141fb6b50 evaluate direction (7 callers) INFERRED; 0x141fb8350 u0 fetch CONFIRMED (copies [point+0x30] 8 B + [point+0x38] 4 B, `imul rcx,rax,0x3c` 0x141fb85dc), only caller 0x140eb51a0 lerp at 0x140eb5531-0x140eb557a then direction 0x140eb558b; 0x141fb9550 JSON dump; 0x141fb4e10 unknown — [PROVEN/INFERRED as labelled] — src: Old docs/anno1800/BEZIERPATH.md:125-139
- Instruction sites: add point `0x141fb5ce4 add qword [rcx+0x10],0x3c` (then calls 0x141fb5d50 bounds and 0x141fb6420 tessellate); PathColor tail `0x141fb833e jmp 0x1400997c0` — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:93,129
- Outside callers (roles UNVERIFIED): tessellate/bounds 0x14029cc50, 0x140d13a50, 0x1413f5490, 0x1413fd860, 0x1413fd000, 0x141ed7b30; position 0x1402a1580, 0x140eacc70, 0x1413f82d0, 0x1413fa570, 0x14187c010, 0x141ed7cf0, 0x141ed92d0, 0x14428c2d0; direction 0x140d5ba50, 0x140eb51a0 — [UNKNOWN] — src: Old docs/anno1800/BEZIERPATH.md:141-146
- Reset 0x141fb5b10 (23 callers): resize(0) 0x141fb5b1f; immediates at 0x141fb5b8f +0x20=0x3e2aaaab, +0x24=0x3dcccccd, +0x28=0x3a83126f, +0x68=0, +0x2c=0, +0x30=0xffff00ff; +0x50..+0x58=0; +0x5c/+0x60=[0x14550d868]=1.0; +0x64=0x3f800000. Correction: earlier "NOT FOUND" for defaults was wrong — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:148-153
- BezierCurve ctor 0x141fb5aa0 (vtable `.?AVRYJ::vftable` 0x1450fd6d0, zeroes +0x08/+0x10/+0x18/+0x38/+0x40/+0x48, calls Reset); component ctor 0x140d00fc0 (component vtable at 0x140d00fd3, curve vtable at +0x10 0x140d00fe6, Reset 0x140d01008); dtor frees 0x80 B; curve vtable one code slot 0x140a36ea0 then data 0x1455c9358; 39 code refs by Ghidra byte scan, BN data_xrefs reports 0 (RIP-LEA gap) — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:154-160
- Asset property serializer 0x14fb9ea80 (thunk 0x142076c10): CreatedInPathEditor -> &arg1[2], TransformOnlyStartPoint -> arg1+0x11, StartPositionDummyName -> arg1[3]; two-way not read — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/BEZIERPATH.md:162-166
- Island census (301 .a7m, scripts `docs/anno117/scripts/verify-decompiled-2026-11-09/bez_census.py`, `tan_check.py`): 167 islands with curves, 3,125 BezierPath, 29,150 points; tag counts p 29,150, i/o 28,626, w 8,357, u0 8,340, d 2,968, TangentScale 1,813, PathColor 1; stored Min/Max = bounds of p 3,070/1; per-curve TangentScale 0.3:1,632, 1/6:1,312, 0.4:57, 0.333:45, 0.33:31, 0.31:27, 0.35:11, 0.3333:8, 0.25:2; end tangents `i=(p-neighbour)·s, o=-i` match 6,141/6,142 — [PROVEN (game data)] — src: Old docs/anno1800/BEZIERPATH.md:168-199
- Curve owners by GUID: 1000253 WorkAreaSlot mountain 995; 100419 cave 977; 1001608 River 521; 1003910 Coastline 369; 618 season4 mountain 121; 1001475 BezierPath 83; 117742 Riverslot_workarea 37; 80066 River as GameObject 15; 1001607 Lake 6; 129384 not in assets.xml 1 — [PROVEN (game data)] — src: Old docs/anno1800/BEZIERPATH.md:201-214
- Open: meaning of d, w, u0 (no d/w reader in block; divide-by-60 scan 190 hits/142 fns, only 0x140d01120 passed, false positive [rsp+0x2c]); roles of 16 outside callers; what id 0x17a indexes — [UNKNOWN] — src: Old docs/anno1800/BEZIERPATH.md:216-229
- Old dump names: decompiled/bezier_func_0x141fb7bc0.c (two-way field serializer), bezier_func_0x141fb8a00.c (write arm), bezier_props_register_0x14fb9ea80.c (asset-property serializer), bezier_ref_0x140d010d0.c (name accessor) — cite research/anno1800/old-docs/decompiled/ — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:231-238
- 117 comparison (for research/anno117 only): 117 vtable 0x1457275e8 slots 10/21/22 id 0x1bd; Path 0x142c907a0 -> 0x142c96f40; field serializer 0x142ca4ab0 with FNV-1a-32 hash; points 0x142280f20; Reset 0x14227e2a0; curve vtable 0x1455c2520; u0 0x142280350 -> 0x143c68550; 0 of 1,739 curves store TangentScale; default-skip 0x1403fd360; Luau `rdsdk.BezierPath`; AssignDefaultProfile — [LEAD (old doc, unconfirmed); route to research/anno117] — src: Old docs/anno1800/BEZIERPATH.md:240-255

### gamedata / rd3d island content

- gamedata object groups GameObject, EditorObject, Prop under `AreaObjectManager/<group>/objects` then `<group>/objects` (reference); `DynamicVariation/ConfigFilename` (UTF-16) used as object cfg in reference, not read by viewer; `GameSessionManager/WorldManager/Water` land bit grid; `TerrainManager/HeightMap`; six required GameSessionManager children; `SessionSettings/GlobalAmbientName`, `VegetationPropSetName` -> prop_sets.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:659,701-702,715-718,724-727,1375,1583-1584
- rd3d header fields: Terrain/GridWidth, GridHeight, MaterialMapWidth/Height, MaterialIDBlockSize, TintMapWidth/Height, TintPageSize, NodeSize, PageSize, MinMeshLevel, NodesPerMeshCluster, UnitScale, UsingSplitImageHeightMaps, HeightPageBorderTexels, MaterialSetFileName; PropGrid/FileNames/None (UTF-16), Instances/None/Index int32, Position 3f, Rotation 4f (x,y,z,w), Scale 3f, Color 4f, AdaptTerrainHeight; Levels/None/NodeSizeWS Int32 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1488-1489,1576-1581; Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:43-44
- GroundObjects in .tmc pages: 502 instances on moderate_3rdparty06_01, PositionsXZ float2, RotationsY/Coverages bytes, repeated attributes concatenated — [LEAD (old doc, unconfirmed)]; contradicts "GroundObjects NOT DECODED" in support matrix — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:45-47; ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1615
- Grass/flowers: `data/config/engine/prop_sets/prop_sets.xml`; five `flowers_*.prp` in the material set's ObjectFileName (not generated); prop set consumer 0x141e03c50 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:65-67; ANNO1800-25-VIEWER-LITERALS-AUDIT.md:335
- Prop `<Prop><Color>` and `<Mesh><DyeColorDetail>` in gamedata.data — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:61-62
- Map images in `_gamedata/<island>/`: activemapimage.png, gamemapimage_0.dds, mapimage_0.dds, mapimage*.png (sizes e.g. mapimage.png 475,804 B) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:711-713
- Island pages archive placement: colony01_m_06 bundle + 417 pages in data24.rda; 98 islands with pages in a later archive — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1141,1226

### Decoded island zips study (DECODED-ISLANDS-STUDY)

- Study covered 7 decoded zips under reference/decoded/native-islands/ (2,395 entries) + 301 data/ files; analyser tools/study_islands.py — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/DECODED-ISLANDS-STUDY.md:8
- DDS_PIXELFORMAT read at file offset 76 (magic 4 + header 72); earlier run at 80 mislabelled formats — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:13
- Per-island inventory table (zip size, entries, meshes, height pages, tint maps, map images, gamedata, rd3d) for colony02_3rdparty10_01, colony03_3rdparty09_01, moderate_3rdparty02/03/06/07/08_01 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:19-27
- Every island carries .a7me, gamedata.xml, height pages, 3 map images PNG+DDS, mesh pages, rd3d.xml, tint maps, native-source.json, island .xml — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:29
- rd3d header common to the seven: NodeSize=32, UnitScale=0.03125, PageSize=512, NodesPerMeshCluster=32, HeightPageBorderTexels=8, MinMeshLevel=2, TintPageSize=512, MaterialIDBlockSize=2 (game data of those 7 islands only; not values to type) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:35
- GridWidth not uniform: 10240 (colony02, 320 WS, material map 640²), 6144 (colony03, moderate03; 192 WS; 384²), 4096 (moderate02/06/07/08; 128 WS; 256²); MaterialMapWidth/Height scale with grid — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:38-48
- Level table: node size doubles per level (L0 1 WS ... L7 128 WS); with TERRAIN_BAKED_TEX_SIZE=512 per node, engine texel/WS L0 512 ... L2 128 (finest level shipping meshes) ... L7 4; earlier "4 texel/WS" claim is the L7 density — [INFERRED] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:50-70
- .ctt height pages: identical structure on all 7 islands: HeightMap downsampled 66x66 (64+2 border), 3 Deltas bands, QuantBits 6 and 7, ScaleFactor 2048/1024/512; 370,273 numeric tokens per page — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:72-81
- Height page counts per level per island (e.g. colony02 281 pages L0 178 ... L5 1) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:83-93
- Reconstruction: Downsampled + three delta bands, Centre/Step from document's own ScaleFactor/QuantBits — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:95
- Tint maps: all files DXT1 (BC1) 512x512, 1 mip, pf_flags 0x4, not cube; per-level histograms per island — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:100-111
- Viewer TintAtlas.Build picks finest level whose atlas fits D3D12 16384 max edge (viewer rule, not engine) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:113-116
- Map images: mapimage/activemapimage/gamemapimage each PNG+DDS; mapimage DDS DX10 with non-square island-aspect sizes (1024x996, 940x896, 960x896, 1024x960) and 10-11 mips — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:120-133
- .tmc mesh pages: 1,024 <Vertices> blocks per file; L0 and L1 all empty (placeholders), L2 real geometry: moderate_3rdparty06_01 L2 852/1024 filled, L3 213, L4 59, L5 16, L6 4, L7 1; consistent with MinMeshLevel=2 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:136-157
- Earlier claim "meshes are empty" retracted (based on meshes/0/0x0.xml placeholder) — contradiction recorded — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:138
- Viewer runtime "852 touched by level 2 chunk bounds, 172 by coarser" agrees with decoded zip count — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:159-167
- Mesh number totals per island (colony02 4,550,655 ... moderate07 763,202) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:169-179
- UsedMaterialBits is a 32-bit per-chunk mask; must be read as uint32 (e.g. -1062174717 signed on moderate_06) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:181-182
- gamedata: bytes, PropGrid occurrences and <None> instance counts per island; colony02 outlier 17.8 MB, 10,010 PropGrid — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:186-197
- data/ tree: 301 .a7minfo files (0.625 MB), island-pool metadata listing documents EditorFile, SessionSettings, CameraSequences, ObjectLabels, TerrainSettings, ObjectGroups, NuggetsMasks, Regions, Nuggets; plus ObjectMetaInfo/ActiveMapGrid/VersionList/Version/SlotObjects/MapSource/FileTypeName/MapSize/x/y/ActiveMapRect/bits/FileVersion/SourceMap and UTF-16 path back to .a7me — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:201-212
- Renderer implications: grid size read never assumed; height pages uniform; mapimage.png is silhouette oracle (exposed missing shallow shelf / opaque water over seabed) — [INFERRED] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:216-230
- Shipped decoders in reference/decoded/native-islands/tools/: FileDBReader-3.0.3 (schemas ctt, tmc, Island_RD3D, Island_Gamedata, Island_Gamedata_V2, Island_Gamedata_Colony02, a7tinfo, map_Gamedata), IslandFormats-46.182 (a7minfo, ctt, tmc, Island_RD3D, Island_Gamedata_v3), RdaConsole-1.2 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:233-240
- a7minfo decode: FileDBReader.exe decompress -c 2 -i a7minfo.xml; record shape MapSize, ActiveMapGrid(x,y,bits), ActiveMapRect, VersionList (EditorFile v3, SessionSettings v2, CameraSequences v2, ObjectLabels v2, TerrainSettings v2, ObjectGroups v3, NuggetsMasks v2, Regions v2, Nuggets v8), MapSource/SourceMap — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:242-261
- Pool composition: sessions 137, dlc11 37, dlc03 33, dlc06 27, dlc12 23, dlc01 18, dlc10 14, eoy21 12 = 301 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:263-275
- MapSize = GridWidth/NodeSize; world span numerically equals MapSize; distribution 64 (28), 128 (105), 192 (41), 256 (13), 320 (82), 384 (29), 768 (3) — 12x range; 768 WS island = 36,864 L2 nodes — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:277-301
- ActiveMapRect = populated sub-rectangle, often smaller than map (e.g. 24 24 296 296 on 20 islands); MapSize-derived extent overestimates up to 15%; ActiveMapGrid bits mark active cells — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:302-321
- Document versions differ: EditorFile v3 x212 / v4 x89; Nuggets v8 x295 / v9 x6; five gamedata schemas (Island_Gamedata, _V2, _v3, _Colony02, island_gamedata_scenario) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:323-334
- Water plane extent in viewer = built terrain extent + one grid width, extended past far plane (viewer rule) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:297-298

### Whole-population island audit (AUDIT-ISLANDS)

- RdaConsole find "*.a7m" in install: 301 entries, 301 unique stems — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/AUDIT-ISLANDS.md:21-27
- B-steps results: B1 header, B2 ambient, B3/B4 material set, B5 textures (.psd -> _N.dds), B7 height pages vs rd3d flags, B8 tint pages vs flags, B10 tint page size: 301/301 PASS; B6 material map ids 2 PASS/299 FAIL; B9 mesh pages vs HasMeshArray 46/255; B11 props 285/16 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:38-54
- B6 unknown ids always subset {22,27,28,29}; declared id list identical on all islands [0..21,23..26,30..39,41]; passes: campaign_moderate_player01_01, moderate_3rdparty08_01 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:79-110
- Contradiction: AUDIT-ISLANDS explains B6 as "5-bit refs above set size are empty slots"; MATERIAL-ID-SPACE-CURRENT says IDs compare directly with <ID> and old non-spatial join produced false unknowns 27/28/29 — record both — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:171; MATERIAL-ID-SPACE-CURRENT.md:62-66
- Material set named in rd3d Terrain/MaterialSetFileName (moderate_c_01 -> terra_01_st.xml, colony01_c_01 -> south_america_01.xml); 98 islands lack it and viewer falls back to terra_01.xml (viewer default, not engine-traced) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:171
- B9: in all 255 failures rd3d-derived mesh page count < index count (shipped pages include empty slots); rule expected subset of actual; benchmark_island 0 pages — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:112-140,172
- B11: 14 islands with empty prop grid (colony01_dggj_03/05/07, colony03_d_02/04/06/07/09/10/11/12/14/15, scenario02_blocker_01); colony01_m_06(+_river_01) reference rock_coast_01..03.prp absent, resolve to shipped .brp twins — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:142-173
- Current gate 300 PASS + 1 FINDING (data/sessions/_benchmark fixture omits Terrain/MinMeshLevel and Terrain/Levels/None/HasMeshArray) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-ISLANDS.md:7-9,175-177

### PropGrid population (AUDIT-PROPS)

- rd3d.data PropGrid attributes: PropGrid/FileNames/None (UTF-16 paths, '\' -> '/'), PropGrid/Instances/None/Index (int32 LE, instance -> file index) — viewer reader IslandSceneLoader.ReadPropGrid; engine reader is FUN_141efe3b0 (see sequencer doc) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/AUDIT-PROPS.md:16-28
- Totals: 301 islands, 15,927 prop-file entries, 2,181,668 instances, 0 out-of-range indices, 3 unresolvable paths — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:3-5,57-68
- Region folders: Old World data/sessions/islands/pool/moderate + data/dlc01/.../moderate_* (95); New World colony01 + dlc12 + eoy21 colony01_dggj_* (77); Enbesa dlc06 colony02_* (27); Arctic dlc03 colony03_* (33); scenario02 dlc11/scenario02 (14); scenario03 dlc11/scenario03 (37); campaign data/sessions/islands/campaign (9); hub/trader/community/benchmark/eoy21 3/2/2/1/1 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:38-47
- south_america is the New World region name (ambient south_america_caribic_01, material set south_america_01.xml), no island stem — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:49-53
- Per-region prop counts table; range 0-226 files (median 55), max instances colony01_c_01 161,484 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:70-89
- Empty prop grid = nodes PropGrid, PropGrid/FileNames, PropGrid/Instances with no attributes (14 islands listed) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:96-196
- rock_coast_01..03.prp NOT FOUND in index; .brp twins ship (1,372/1,165/3,994 B) plus 30 dds in rocks_coast/maps; 20 instances each on colony01_m_06 and _river_01 (indices 1,2,3); viewer .prp->.brp stem fallback is a viewer rule, engine resolution untraced — [NOT FOUND / LEAD] — src: Old docs/.../testings/AUDIT-PROPS.md:198-247,690-694
- Deep check moderate_3rdparty06_01 (99 files / 1,848 inst), colony01_m_05 (87 / 15,866), colony03_a01_01 (42 / 1,975): every slot referenced, max index = count-1 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:249-283
- Prop grids name only .prp (652 distinct paths, 15,849 entries) and one .brp (78 entries); never .cfg/.ifo/.bfg; 653 distinct paths, 650 resolve — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:286-357
- .prp opens with <Prop><Type>SimplePBR</>..<VertexFormat>P4h_N4b_ text header; .brp binary; example index entries (high_wheeler.prp archive 8; tree_moderate_06_var1.brp archive 22) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:312-327
- .cfg -> <part>.prp/.rdm/.bfg/.ifo object model is a separate path not exercised by PropGrid; gamedata.data objects outside PropGrid — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:324-327,371-375
- Appendix per-island prop file/instance counts (301 rows) — kept in source, not copied — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AUDIT-PROPS.md:379-685

### Two coarse height maps (FILEDBREADER-SCHEMAS)

- gamedata GameSessionManager/TerrainManager/HeightMap {Width, Height, HeightMap} 132,098 B = 257x257 uint16; rd3d Terrain/CoarseHeightMap/map also 66,049 uint16; differ in 66,023 samples (moderate_3rdparty06_01) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:107-125
- CTerrainIsland::SerializeBinary writes Terrain/CoarseHeightMap from island+0x270 (runtime source); mesh matches meshRaw-32768 ≈ coarse; gamedata copy is authoring copy (INFERRED) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:127-130
- AreaManagerData/None/Data internally compressed (CompressionVersion 1); manager census reads 44 managers per island; GlobalAmbientName and VegetationPropSetName select ambient and vegetation docs — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:132-138

### Island corpus census (ISLANDS-CORPUS, MANAGERS-ALL, LINKAGE)

- 301 islands decoded; pages declared vs in index: height 52,547/52,547, mesh 21,611/26,339, tint 69,658/69,658; props 653 distinct / 2,181,668 instances — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:8-20
- Grid sizes 2048 (28), 4096 (105), 6144 (41), 8192 (13), 10240 (82), 12288 (29), 24576 (3) — matches MapSize distribution in DECODED-ISLANDS-STUDY — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:22-32
- Ambients (8): south_america_caribic_01 123, Moderate_01 88, Colony_02 35, DLC03_01 32, Moderate_01_warm 16, Colony_02_scenario02 5, Colony_02_new_sb_horizon_bright 1, DLC03_02 1 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:34-45
- Material sets (8): south_america_01.xml 126, terra_01.xml 98, arctic_01.xml 33, colony02_01.xml 26, colony_02_dlc10_scenario02.xml 14, terra_01_campaign_uncle.xml 2, colony02_01_storyisland_03.xml 1, terra_01_st.xml 1 (terra_01 count includes islands lacking MaterialSetFileName — viewer default) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:47-58
- Vegetation sets (6): Colony 110, Moderate 64, Colony02 32, Arctic 27, None 4, DLC10_Scenario02 3 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:60-69
- 44 gamedata managers: 35 on all 301 islands, plus MinimapManager 209, CoopPingManager 191, SessionEconomyManager 180, IrrigationManager 156, MemorizeManager 140, SeasonManager 94, CSelectionCursorManager 84, WaterManager 39, SessionCooldownManager 32 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:71-118; MANAGERS-ALL.md:8-60
- Manager child tags: WorldManager EnvironmentGrid/RiverGrid/StreetMap/Water/AirBlockerGrid(27); SessionSoundManager AmbientMoodSoundHandler/EnvironmentHandler; AreaIDs block; CameraSequenceManager Sequence (54); AnimalManager HerdAreas/HerdGrid; SessionCameraManager EditorSavedCameraStates; IrrigationManager m_StaticTileGrid; ItemSessionManager AreaBuffs/ItemMap/...; SeasonManager Current/Next/Overwrite/UsedSeasons; GameObjectManager GameObjectLabelMap/DynamicObjectGroupCollection; RegrowManager TreeMap; TerrainManager HeightMap; etc. with node counts — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/MANAGERS-ALL.md:15-60
- Most-used prop files table (underwater_plant_02.prp 253 islands ... ) — kept in source — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ISLANDS-CORPUS.md:119-222
- Linkage: 148,544 island-local refs, 220,664 shared refs (3,618 distinct), 0 missing; shared global deps include data/config/engine/prop_sets/prop_sets.xml (301), data/graphics/landscape/terrain/moderate/m_default_spec_0..4.dds (301), m_beach_02 height/norm (260), texture_pool a_hill_08 (260), data/graphics/effects/default_model_normal_0.dds (241), prop rdm/maps; texture mip suffix _0.._4 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/LINKAGE.md:8-220

### Session templates (game data census)

- 93 .a7tinfo templates, 176 island elements all resolving to .a7m (0 missing), 301 .a7minfo infos / source maps (0 missing); per-template ElementCount and elements-with-path table (e.g. moderate_c_01.a7tinfo 48/33, colony_03_sp 55/46, pool moderate_* templates have 0 elements with path) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/SESSIONS.md:8
- First-element table lists .a7m path, label, position, rotation, fertilities per template (e.g. moderate_c_01 -> data/dlc01/sessions/islands/pool/moderate_c_01/moderate_c_01.a7m continental_island rot 1 fert 4; benchmark_session -> data/sessions/_benchmark/islands/benchmark_island/benchmark_island.a7m) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/SESSIONS.md:116

### Island bundle fields (viewer audit)

- rd3d.data header Terrain/GridWidth, GridHeight, MaterialMapWidth, MaterialMapHeight, MaterialIDBlockSize, TintMapWidth, TintMapHeight, TintPageSize, NodeSize, PageSize, MinMeshLevel, NodesPerMeshCluster, UnitScale, UsingSplitImageHeightMaps, HeightPageBorderTexels, MaterialSetFileName; 301/301 parse — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:55
- PropGrid/FileNames/None (UTF-16 paths); PropGrid/Instances/None/Index (int32), Position (3 floats), Rotation (4 floats quat), Scale (3 floats); .prp falls back to .brp (3 tombstoned .prp); 14 empty grids valid; 0 non-finite scales, negative = mirroring (colony02_m_02 -0.136..5.494) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:60
- gamedata.data GameSessionManager/SessionSettings/GlobalAmbientName -> config/engine/ambientsettings/local/<name>.xml; VegetationPropSetName -> config/engine/prop_sets/prop_sets.xml (contents not parsed) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:62
- WaterInfos / WaterFlow in rd3d.data: field layout NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:64
- .a7t session template body not interpreted; .a6cam (data/config/game/meta_background_camera.a6cam: FileDB v1 CameraSequence, CamerasAtTime, Cam, AllKeyframes, Asset, SequenceAction) channel order NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:69
- Prop chain: PropGrid/FileNames -> .prp -> MeshFileName -> _lod0.rdm; diffuse <stem>_0.dds; .prp DOUBLE_SIDED, cAlphaRef cutout (viewer-side use) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/ROUND10.md:8

### gamedata.data managers

- moderate_l_01 gamedata.data (1,852,314 B) top-level managers: SessionSoundManager 4,910 nodes, WorldManager 59 (StreetMap, Water land bit grid, RiverGrid, EnvironmentGrid), AnimalManager 33, SpawnAreaPoints 32, SessionCameraManager 20, IrrigationManager 4, AreaManagerData 3 (static object placements), TerrainManager 2 (HeightMap), SessionSettings 1 (GlobalAmbientName, VegetationPropSetName), RegrowManager/SelectionManager/AreaIDs 1 each — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:450

### Prop data / references

- Unresolved prop resources: 279, e.g. flowers_earth_diff.psd x255 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-2026-11-07.md:59
- data/graphics/props/earth/flowers_earth/maps/flower_earth_diff.psd is named by shipped island documents but no data/graphics/props/earth/ folder exists in maindata file.db (neither .psd nor <stem>_0.dds); NF-PROP-RESOURCE on 255/301 islands — [PROVEN (data, SequenceCore --find)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-PROP-RESOURCE-2026-11-07.md:13-24
- Which shipped document names it (.prp PropGrid / .cfg / material set ObjectFileName / prop_sets.xml) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-PROP-RESOURCE-2026-11-07.md:28-30
- prop_sets.xml VegetationPropSetName used by 240 islands; scatter is CPropSet::Load 0x141e03c50 (not implemented) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-2026-11-07.md:69-76
- assets.xml (1800): 104,190 records, 1,601 contain 8,088 nested <Asset> elements which are references, not definitions; 92 MB document — [PROVEN (data count)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-READER-SPEED-2026-11-07.md:91-93,123
- Example nested-parent: colony03_a01_02 gains GUID 112659 (kontor_main_arctic_01) -> kontor_colony03_01.cfg; --island-refs 6,635 rows over 301 islands — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-READER-SPEED-2026-11-07.md:99-103
- Port rules: only Terrain/Version == 2 proven enforced for 1800; material map 117 GridWidth/4 vs 1800 GridWidth/16; <= 6 IDs per block; tint absent in 117; RandomIsland registration fields IslandRegion/IslandDifficulty/IslandType — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-PORT-STRATEGY-2026-11-07.md:43-52
- Open: engine reads MaterialIDs2/MaterialAlphas2 contents (allocation + copy) — needs proof — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-PORT-STRATEGY-2026-11-07.md:32
- Session fields (ambient, light, sky, grading, water colours) cannot be decided from island data — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-PORT-STRATEGY-2026-11-07.md:53-55
- IslandDump picks first .a7m whose path contains the name (ambiguity) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-NEXT-CHAT-2026-11-07.md:42
- Skipped: work-order / process chatter in port strategy (phases, collaboration) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-PORT-STRATEGY-2026-11-07.md:26-73

### Island documents (HARDCODE-SEQUENCE)

- PropGrid/Instances/None/Index cell is Int32 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:69
- HasMeshArray bitmap bit order `>>3`, `&7` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:70
- Island page layout: meshes / normalmaps, .tmc / .ctt, _gamedata — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:91
- assets.xml nesting depth +1/+2/+3/+5 (8,802 shipped occurrences); variation selection `variation % files.Count` described as engine fallback branch — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:92-93
- Material texture keys c(Model|Prop)(Diff|Normal|Metallic)Tex (PROP-MODELS.md §4.10) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:94
- Terrain material texture slots DiffuseFileName/HeightFileName/SpecFileName/NormalFileName; material-set header 7 *Texture slots — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:87-88
- Placement defaults scale/quaternion: engine source IslandGameObject.Read, Floats.Scale/Quaternion — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:132
- Coarse-map world extent (width-1)/2 (2 texels/unit); gamedata WorldSize second int32 = terrain extent — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:117-118
- NodeSizeWS from Terrain/Levels/None[...]; fallback neutral 1 printed — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:49,128
- Terrain/CoarseHeightMap written by CTerrainIsland::SerializeBinary 0x141dd6890 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:251
- Stored height-page grid = Terrain/PageSize + 2*Terrain/HeightPageBorderTexels; destination size FUN_141dd4610 lines 4995-4996 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:252
- Terrain mesh page CTerrainMeshPage::Deserialize 0x141ddecd0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:287
- moderate_3rdparty06_01: PropGrid 103 prop files, 103 descriptors, 2,350 instances; all descriptors have a <Material>; grit/cliff 256x256 from 64x64 BC5 blocks — [LEAD (data, run log)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:323-326
- .cfg MATERIAL DIFFUSE_ENABLED absent-key behaviour: no engine reader found; all shipped materials on moderate_3rdparty06_01 declare it — [NOT FOUND (engine reader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:212,327
- Identity transform when a MODEL/PROP declares no ORIENTATION_TRANSFORM — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:273
- PROP nesting MaxPropDepth=4: contradiction — HARDCODE-VIEWER-REST keeps it with desktopmodels.py citation; HARDCODE-AUDIT-2026-11-07 says removed (walk bounded by cycle check) — [contradiction; not engine data] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:220; HARDCODE-AUDIT-2026-11-07.md:19

### Island reference census (--island-refs, 301/301 islands, 0 failed)

- Reference kinds with total/unresolved counts: ambient cubes <DiffuseCubePath0/1/2><SpecularCubePath0/1/2> 1,806/0; <GlobalName> 301; <LUTTexturePath> 177; sky <SkyBoxPath><CloudBoxDensePath><SkyBoxPathNight> 602; blue noise 301; BRDF prefiltered_environment_brdf.dds 301; camera 301; prop sets 301; enginesettings 301; gamedata GameSessionManager/SessionSettings/GlobalAmbientName 301; DynamicVariation/ConfigFilename 2 (both unresolved); SessionSettings/VegetationPropSetName -> prop_sets.xml 240; material-set layers Grit/Cliff/CliffNormal 903; <Material>/<ObjectFileName> 1,950; <Material>/<FileName> 8,284; material document Diffuse/Height/Spec/NormalFileName 33,037; .cfg/.prp chain 20,072; .cfg MODEL/FileName .rdm 22,414; missing chain files 21; cModelDiff/Normal/MetallicTex 18,159; .prp MeshFileName 12,646; .prp resources 65,795 (279 unresolved); rd3d map images 1,204; rd3d Terrain/MaterialSetFileName 203; rd3d PropGrid/FileNames/None 15,927; .tmc Meshes/map/None/GroundObjects/None/FileName 725 — [PROVEN (game data census, viewer resolver)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:8-45
- Unresolved samples: DynamicVariation configs test_data\graphics\dummy_bjoern\cutout_sphere.cfg, test_data\graphics\dummy\david\market\props\Basket.cfg; missing chain files incl. data/dev/graphics/placeholder/placeholder.cfg (GUID 1000101) and data/dlc06/.../fortress/rdm/fortress_square_01_02_lod0.rdm named by fortress_square_01_02.cfg (GUID 120243); prop resource flower_earth_diff.psd — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:47-51
- Field census (occurrences): cfg Config/PropContainers/Config/Props/Config/FileName .prp 28,568; prp Prop/MeshFileName .rdm 25,383; cfg Config/Models/Config/Animations/Config/FileName .rdm 21,448; prp cPropDiffuseTex .psd 19,533; cfg cModelDiffTex .psd 17,537; cfg cSeparateAOTex .png 17,373; cfg Config/Models/Config/FileName .rdm 17,096; rd3d PropGrid/FileNames/None .prp 15,849 (+ .brp 78); cfg cModelNormalTex .psd 14,849; prp cPropNormalTex .psd 13,438 (.png 2,975); cfg Config/Files/Config/FileName .cfg 13,433; cfg cModelMetallicTex .psd 13,417 (.png 4,300); materialset FileName 8,284, DiffuseFileName 8,218, Height/NormalFileName 8,053, SpecFileName 7,840; cfg cHeightMap .png 7,701; cfg cWindRippleTex 7,661; prp cPropTerrainDiffuseTex/NormalTex 6,469; prp cModelDiffTex 5,583, cModelNormalTex 5,301, cModelMetallicTex 4,954; decals Config/Decals/... cModelDiffTex 3,982, cModelNormalTex 3,913, DetailTemplateFileName .prp 3,467; materialset ObjectFileName 1,950; cfg Clothes FileName/cClothDiffuseTex 959, cClothNormalTex 945, cClothRippleTex 288, cClothDyeMask 96; cfg cNightGlowMap 815; .tmc GroundObjects 725; prp cModelSpecOcclusionTex 619 (cfg 405); prp cPropTintTex 364; cfg cDyeMask 84; prp cPropArcticSpecTex 249/5; prp cPropTerrainArcticSpecTex 181/132; materialset Slush Diffuse/Height/Normal 101 each; SubSurfaceTexture 33; cfg cWaterDetailTex 46, cWaterDetailNormTex 29/17, cWaterFlowTex 29; cfg Lights LightTexture 18; prp cSubSurfaceTex 5/4 — [PROVEN (game data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:58-164
- Shader gating of model-material keys: cSeparateAOTex gated by DISABLE_SEPARATE_AO_TEXTURE; cWindRippleTex by ENABLE_MODEL_WIND_RIPPLES; cNightGlowMap by DISABLE_NIGHT_GLOW; cDyeMask by DISABLE_DYE_MASK (ENGINE-PROP-SHADING.md:400-403); cHeightMap = parallax (SHADER-DEFINE-TABLE.md:355, include/model_materials.fxh:17); cModelSpecOcclusionTex read by no shipped shader; cPropTintTex Plant effect only (ENGINE-PROP-SHADING.md:617) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:65,77-78,100,103,108,138
- Unfollowed engine consumers (viewer gaps): animations, decals (DECAL nodes declare no MODEL), clothes, lights, separate AO, parallax, wind ripple, night glow, dye mask, arctic spec, subsurface, water detail/flow, slush — [MISSING (viewer)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:62-161
- Declared engine textures in profile GameEngineTextureSet: water/foam01.psd, noise/noise_tex_3_16.png, noise/noise01.png NOT in index; noise/noise_3d.dds, underwater/underwater_heightmap_quarter_0.dds present; none read — [PROVEN (index lookup)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:198-212
- posteffects/post/default.pfx cited by ported post chain, never read at run time — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:214-215

### Island data facts (PROJECT-AUDIT-CORE)

- 203 islands store Terrain/MaterialSetFileName as full path data/config/engine/material_sets/<set>.xml; field in schema Anno1800Island.Rd3d.xml:52 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:77-80
- MaterialIDs2 = 16,384 u32 = 65,536 B for 256x256 map at MaterialIDBlockSize 2; 6x5-bit per u32 matched on 301/301 islands — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:148
- Block maps on moderate_3rdparty06_01: GritMap2 64x64x8 = 32,768 int16; SlushMap 64x64x4 = 16,384; TintsMap 128x128x4 = 65,536 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:150
- Mesh page vertex 16 B: a 30,554-vertex page decodes to unit normals — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:149
- Six required gameplay blocks are direct children of GameSessionManager in shipped gamedata.data — [PROVEN (data); names not listed] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:151
- Island grid 4096 steps x UnitScale 0.03125 = 128 WS; ActiveMap 16x16 -> 8 WS per cell; ActiveMap bits 64 B = y*ceil(x/32) u32 — [INFERRED / PROVEN (measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:152,160-165
- NormalMapMeshLodLimit 5: AllNormalMapLevels base+4 and Terrain/Levels 8 in a shipped rd3d — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:416
- ModInfoGameVersion 7, IslandContainerGuid "112140" — no source in 34 shipped modinfo.json files — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:417
- ShaderID -> ObjectShaderFamily 11 ids {0,1,2,6,7,8,9,14,16,17,18}: project decoding, no shipped table — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:115-123

### Island scene facts (PROJECT-AUDIT-SEQUENCE)

- Prop instance arity Position 3 / Rotation 4 / Scale 3 / Color 4, quaternion (x,y,z,w) — inferred from documents, not binary — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:160
- Every local ambient document names its parent global (<GlobalName>Moderate_Global_03</> in Moderate_01.xml:2); engine loads ambientsettings/global/<GlobalName>.xml (ENGINE-ATMOSPHERE.md:263-266,621-623) — [PROVEN data; loader LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:104-112
- Default material set terra_01.xml: engine SerializeBinary default L"data/config/engine/material_sets/terra_01.xml" (HEIGHT-PAGE-PROOF.md:80) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:162
- MapTemplate/ElementCount and MapTemplate/TemplateElement/Element (session .a7t templates); no schema covers MapTemplate — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:81-86
- PropGrid parallel arrays can disagree in length (Color shorter than instance count) — engine behaviour for that case UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:94-102
- Rd3d schema field names come from the documents' own dictionaries; types fitted from 93 islands — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:136-141
- Skipped: viewer-defect bookkeeping (S-08, S-13, S-20, S-21, S-28, S-30, S-34, S-38) and suggested order — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:76-146,169-181

### Island bundle (.a7m/.a7me/.a7minfo)

- Island triple: Y.a7m (RDA, members gamedata.data + rd3d.data) + Y.a7me (<AnnoEditorLevel>) + Y.a7minfo (FileDB V2, roots MapSource, Version, ObjectMetaInfo, ActiveMapGrid). The map triple is X.a7t + X.a7te + X.a7tinfo — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:101-117
- .a7minfo schema: MapSource[SourceMap] = UTF-16 path to the island's own .a7me; Version/VersionList/None[FileTypeName, FileVersion(4)]; ObjectMetaInfo/SlotObjects/None[value(id)]/None[ObjectId(8), ObjectGuid(4), Position(12)]; ActiveMapGrid[x(4), y(4), bits(n)] — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:191-196,226-237
- MapSize is declared in the .a7minfo name table but absent in the 4 sampled islands. CONTRADICTION: VIEWER-VS-PREVIEW lists .a7minfo MapSize 128x128 / 384x384 for two islands — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:239-243; audit/VIEWER-VS-PREVIEW-AUDIT.md:134-137
- ActiveMapGrid/bits length != ceil(x*y/8) on moderate_l_01 (x=y=48, 384 B = 3,072 bits vs 2,304 cells). Unresolved — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:315-317
- .a7minfo ActiveMapRect is <4i in the order x0, y0, x1, y1 (interleaved): valid on 301/301 while the split reading fails on 142; 252/301 rects are smaller than the map. Evidence: research/anno1800/old-docs/.../engine-a7minfo-activemaprect.tsv (old docs/anno1800/engine/engine-a7minfo-activemaprect.tsv) — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:395-399
- Map gamedata vs island gamedata. Map moderate_ll_01: 47,467,930 B, 146 nodes, WorldSize 2048x2048, HeightMap 33,570,818 B, WorldManager/Water + RiverGrid bits(524288), AreaIDs val(8388608), SpawnAreaPoints of 48 1-byte slot ids, IslandManager empty, one UTF-16 string (GlobalAmbientName "Moderate_01_day_night"). Island moderate_l_01: 1,852,314 B, 8,449 nodes, WorldSize 384, HeightMap 1,182,722 B — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:128-149
- TerrainManager/WorldSize is two little-endian u32: 8796093024256 = 2048<<32|2048 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:113-114
- The map gamedata names no island. The session -> island link is only .a7tinfo MapFilePath — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:155-157,198-205
- colony01_l_01_dlc12enlarged.a7t: member 53,993,312 B, 22,069 nodes, of which 21,906 are AreaIDs nodes — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:151-153

### Heights, sizes, material map (data facts)

- World sizes over 301 islands (grid x unitScale): 64 (28), 128 (105), 192 (41), 256 (13), 320 (82), 384 (29), 768 (3) — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DECOMP-WAVES-2026-11-23.md:803-806
- The render-path height is raw/256 (reference tool: raw/64 then /HEIGHT_UNITS 4). .ctt page: (raw-32768)/256. .tmc vertex: heightRaw/256 - 128. TerrainManager/HeightMap in the reference uses raw/512. The editor-side 1/128 is UNKNOWN — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:69-98,343
- CoarseHeightMap width = 2*WS+1 (257 for 128 WS, 769 for 384 WS). (w-1)/2 = GridWidth*UnitScale on both measured islands. MaterialMapWidth = 2*WS (256, 768) — [PROVEN] (game data, 2 islands) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:134-141
- Material map: ids are (MaterialMapWidth/MaterialIDBlockSize)^2 u32 and alphas MaterialMapWidth^2 u32, with six 5-bit slots ((w >> 5s) & 31, /31). Measured: 256x256 block 2, ids 16384, alphas 65536; moderate_c_01 1536^2, ids 589,824, alphas 2,359,296 — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:145-164; docs-audit/DELIVERY-TERRAIN-2026-11-10.md:179
- Terrain/MaterialSetFileName: 203 of 301 islands carry a full game path, 98 carry none. Fallback set terra_01.xml is a viewer/reference default (GameProfiles), not an engine value — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:194-199
- Material-set population: south_america_01 126 islands, terra_01 99, arctic_01 33, colony02_01 26 + colony_02_dlc10_scenario02 14 + 1, terra_01_campaign_uncle 2, terra_01_st 1 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-TERRAIN-2026-11-10.md:367-370

### Objects (gamedata AreaManagerData)

- Object path: AreaManagerData/None/Data/Content/AreaObjectManager/<group>/objects/None. Groups seen on moderate_3rdparty06_01: GameObject 90 + 1116, EditorObject 30 + 24, Prop 4 (1,264 records), no NaturePreset. The reference also tries <group>/objects without the wrapper — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:237-266
- Per-object fields: guid, Position, Mesh/Orientation (<4f), Mesh/Scale (<f), Prop, Color, DyeColorDetail, ObjectFolderID, Direction, Variation, SkinGuid, DynamicVariation/ConfigFilename (UTF-16) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:268-271,346
- _gamedata/<island>/ holds activemapimage.png/_0.dds, gamemapimage.png/_0.dds, mapimage.png/_0.dds (sizes for moderate_3rdparty06_01 listed). The 3D frame does not sample them — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:322-337

### Inland water population

- 301 islands: 536 rivers on 114 islands; 6 lakes on 6 islands; 369 coast lines; 116 islands with rivers or lakes. Source: docs/anno1800/water/data/water-islands-1800.csv (copied to research/anno1800/old-docs/...) — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DECOMP-WAVES-2026-11-23.md:1064-1072
- CONTRADICTION, corrected: 4 islands (not 189) ship inland water with no <WaterColor>: moderate_3rdparty08_01 (3 rivers), moderate_l_14 (1 river + 1 lake), moderate_s_05 (1 lake), moderate_s_11 (1 lake). The 189 figure counted islands with no inland water — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DECOMP-WAVES-2026-11-23.md:1073-1080,1448-1455
- colony01_c_01 declares 48 rivers; 1 is degenerate (<3 points or zero length) — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DECOMP-WAVES-2026-11-23.md:1445-1446

### Bundle and documents

- 301 `.a7m` bundles, each exactly `gamedata.data` + `rd3d.data`; 93 `.a7t` session-world archives carry one `gamedata.data` and no `rd3d.data` — [LEAD (old doc, unconfirmed)] — src: DA/READER-BUNDLE-2026-11-10.md:57-63
- Benchmark fixture `data/sessions/_benchmark/islands/benchmark_island/benchmark_island.a7m` lacks `Terrain/MinMeshLevel` and `Terrain/Levels/None/HasMeshArray`, only island with `Terrain/Levels/None/Nodes` (136,539 records; `MinY,MaxY,HasMesh,l,x,z`) and no `MinYArray`/`MaxYArray`; node tree read by engine at `0x141de0c00` — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:35-40,203; DA/DOC-AUDIT-FACTS.md:48-50
- `gamedata.data` path `AreaManagerData/None/Data/Content/AreaObjectManager/<container>/objects/None`; containers GameObject (254 isl, 57,757), EditorObject (238, 14,260), Prop (35, 21,178); total 93,195 on 281 islands; water paths: CoastLine 369/369, Lake 6/6, River 521/536 under EditorObject — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:69-85
- Object element census (279 names, 376 paths): guid, ID, ObjectFolderID, Position, Prop/Position override, Direction (79,290), Variation, SkinGuid, Mesh/Scale (24,009), Prop/Scale, Mesh/Orientation quaternion (71,391), Prop/{Position,Rotation,Scale,Color}, Mesh/DyeColorDetail (30,612), DynamicVariation/ConfigFilename (2), ParticipantID/id (92,211), SoundEmitter (34,518), Building (18,305), Mesh/Flags (71,391), Mesh/Flags/flags (71,360), Prop/RenderFlags (5,464), River/RenderFlags (306), River/RenderOrder (350), Prop/DisablePropGridHandling (11,754), ItemContainer/KamikazeDecal (21); no cloth element; consumers of flags UNKNOWN in engine — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:87-148
- Decal placements are `effects/decals` configs (35 placements, 3 islands) — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:131-134
- `rd3d.data` blocks (111 paths, 1,462,127,919 B): GridWidth/Height, NodeSize, PageSize, UnitScale, MaterialMapWidth/Height, MaterialIDBlockSize, MaterialIDs2 74.6 MB, MaterialAlphas2 298.3 MB, TintMapWidth/Height, TintPageSize, MinMeshLevel (300), NodesPerMeshCluster, HeightPageBorderTexels, MaterialSetFileName (203 islands; 98 absent), Version (gate == 2), Levels/None/{LevelSizeX,LevelSizeZ,NodeSizeWS} (2,665 nodes), HasMeshArray/{bits,x,y}, MinYArray/MaxYArray 98.9 MB, AllNormalMapLevels/Levels/None/Flags, TintMapLevels/Levels/None/Flags, CoarseHeightMap 149.7 MB, GritMap2 74.6 MB, PropGrid 133.7 MB (287), WaterInfos 18.6 MB, WaterFlow 18.6 MB — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:150-181
- Unread-by-viewer blocks on 301: `AllNormalMapLevels/BaseTextureData` 149,127,168 B, `TintMapLevels/BaseTextureData` 149,127,168 B, `TintsMap` 149,127,168 B (relation to tint base UNKNOWN), `SlushMap` 37,281,792 B (4 words/block, semantics UNKNOWN), `ActiveMap/{x,y,bits}` 54,048 B; few islands: `Terrain/Flags` (3), `Levels/None/Version` (300), top-level `NodeSizeWS` (301), `UsingSplitImageHeightMaps` (301) — engine consumers UNKNOWN — [UNKNOWN] — src: DA/READER-BUNDLE-2026-11-10.md:183-210,416-420
- `PropGrid/Instances/None/Index` Int32 proven by shipped schema `Island_RD3D.xml:3` and `0x141f366f7`; `CoarseHeightMap/map` Int16 (`Island_RD3D.xml:8`); WaterInfos cell 4 raw bytes, engine copies unchanged, format id 6 (`0x141d191a3`, `0x141d19444`) — [PROVEN] — src: DA/READER-BUNDLE-2026-11-10.md:223-225 (schema copy: research/anno1800/old-docs/… reference/decoded/native-islands/tools/IslandFormats-46.182/Island_RD3D.xml if copied)
- `HasMeshArray/bits` LSB-first and `Levels/None` document order = LOD index: consistent on 300/301, no engine instruction read — [INFERRED] — src: DA/READER-BUNDLE-2026-11-10.md:220-222,409-412
- `GritMap2` BC5_UNORM, `map` length = blocks×16 B; 256×256 texels (not 128² 2×2-block map) — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:212-214; DA/DOC-AUDIT-REPORT.md:75-76
- Terrain vertex is 16-byte Int16 record (stride 16, `141ddf2dd TEST AL,0xf`), not 10-byte struct — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:73-74
- `MaterialIDs2`/`MaterialAlphas2`: six 5-bit fields per R32_UINT at shifts 0/5/10/15/20/25 (bits 30-31 unused), alphas /31, block `matIDBlockSize` (2 → 2×2, 4 bilerp taps) — `functions_terrain_internal.fxh:54-83` — [PROVEN shipped shader] — src: DA/DOC-AUDIT-FACTS.md:71-77
- `.a7minfo` (12 fields): `MapSize` 0/301 (absent); `ActiveMapGrid/x,y,bits` 301; `MapSource/SourceMap` UTF-16 `.a7me`; `SourceLayerGridUUID`/`SourceLayerGridName` 43 (Name declared String/UTF-8 but reads as int64); `Version/VersionList/None/{FileTypeName,FileVersion}` 2,709; `ObjectMetaInfo/SlotObjects/None/None/{ObjectGuid,ObjectId,Position}` 153 isl / 5,809, `value/id` Int16 417; `ActiveMapRect` declared in schema, absent — [LEAD] — src: DA/READER-BUNDLE-2026-11-10.md:228-261
- Bezier: per path `BezierCurve`, `Minimum`/`Maximum` 3,125 each, `TangentScale` 1,813, `PathColor` 1; `Closed`/`SegmentMinimum`/`SegmentThreshold` 0; point tags p (29,150, 3 floats), i/o (28,626), w (8,357; River GUID 1001608 and 80066; [0.103,184.85]), u0 (8,340; 3 floats each [0,8]), d (2,968; Coastline 1003910 only; unit 2-vector, 93 % axis-aligned); signatures table; schema `Island_Gamedata_v3.xml:35` `//BezierPath/Path/BezierCurve/None/*` Single List; GUIDs Lake 1001607, BezierPath 1001475, WorkAreaSlot 1000253/100419/618/117742; `d`/`u0` meaning UNKNOWN; whether 1800 recomputes tangents UNKNOWN — [LEAD / UNKNOWN] — src: DA/READER-BUNDLE-2026-11-10.md:263-339,403-415
- Tint ladders: 111 islands 0–5, 105 0–3, 54 0–4, 28 0–2, 3 0–6; level-0 tint atlas edge = 32×world WS — [LEAD] — src: DA/DOC-AUDIT-FACTS.md:45-48,85-87
- World sizes (300 playable): 64×28, 128×105, 192×41, 256×13, 320×81, 384×29, 768×3; 301 `.a7minfo` (1 benchmark) — [LEAD] — src: DA/DOC-AUDIT-FACTS.md:42-44
- Empty shipped level-2 `.tmc` pages on `moderate_dst_04/05/06`, `colony03_a01_01/03/04` (1,024 chunk nodes, 0 with data; 21,622 B vs filled 828,347 B) — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:146-152
- `campaign_moderate_enemy01_01` → `construction_site_01.cfg` names `data/graphics/buildings/public/world_fair/...` (absent); texture ships under `data/graphics/campaign/buildings/tunnel/` — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:153-156
- Placement paths not shipped: `bushes_africa/...` stale path, `fortress_square_01_02_lod0.rdm` (only lod1..lod4 ship) on `colony02_settlement_01`, `colony02_storyisland_01/02` — [LEAD] — src: DA/DOC-AUDIT-FACTS.md:91-97
- Page residency budget 80 MiB (`0x5000000`), `TerrainCacheSizeFactor` is data — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:68-69

### Island port transform spec — Anno 1800 side (117-PORT-TRANSFORM-SPEC, draft, unimplemented)

- .a7m bundle = RDA 2.2 with gamedata.data + rd3d.data; decodes/re-encodes byte-identically (deepseek round-trip) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:23
- .tmc, .ctt, tint .dds interchangeable 1800/117 (.ctt 27 elements, 0 differences) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:26
- .a7minfo not read by 1800 island-load path (traced path only) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:25
- Registration: RandomIsland record in assets.xml (data/base/config/export/assets.xml), GUID range 2,001,000,000-2,001,009,999 for mods; 187/74 shipped records — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:27
- rd3d.data Terrain/Version must be 2 in 1800: gate `0x141dd6f79` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:33
- Terrain header fields GridWidth, GridHeight, UnitScale, NodeSize, PageSize, NodesPerMeshCluster, Levels; LOD ladder must satisfy ceil(GridWorld/NodeSizeWS) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:34
- 1800 cross-check MaterialAlphas2 = MaterialMapWidth^2 at `0x141c72aaa..0x141c72b3b`; MaterialIDBlockSize 2 (3 islands); MaterialSetFileName, TintsMap, SlushMap, TintMapWidth/Height present in 1800; CoarseHeightMap island data — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:35-40
- Material map packing: 6 x 5-bit IDs per block word, 6 x 5-bit alphas (/31) per texel word (functions_terrain_internal.fxh); 1800 ID raster 1 block/WS, alpha raster 2 texels/WS; coverage linear (GetCoverageFromInfo); IDs never averaged — [PROVEN (shipped shader) per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:46-50
- 1800 splat composite order: GritEnabled = 0 first (`0x141de6f50`); 1800 drops layers < 0.02 and uses BlendSplat — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:52-53
- No block builder (>6 materials merge rule) found in 1800 exe — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:49
- Material set per-material fields: Repetition, AlphaSharpness, GritEnabled, GritDirection, GritSlopeThreshold; set-level Grit/Cliff — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:60
- Light, sky, fog, LUT and water colours belong to the session, not the island — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-117-PORT-TRANSFORM-SPEC.md:79-83

### Island validation rules (port validator design)

- Only enforced header check: rd3d `Terrain/Version == 2`; `0x141dd6f79 CMP R14D,0x2 / JNZ` aborts header read otherwise — [PROVEN (deepseek audit, cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:44
- rd3d header fields readers query: GridWidth, UnitScale, PageSize, NodesPerMeshCluster, MinMeshLevel, TintPageSize, MaterialMap*, CoarseHeightMap, Levels — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:45
- Extent identity GridWidth*UnitScale = .a7minfo MapSize = gamedata TerrainManager/WorldSize; LOD ladder LevelSize(L) = ceil(GridWorld / NodeSizeWS(L)); mesh page grid ceil(LevelSize/NodesPerMeshCluster), each HasMeshArray cluster has a .tmc; height/tint Flags grids = GridWidth/(PageSize*2^L); CoarseHeightMap (width-1)/2 = extent — [INFERRED (viewer audit rules)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:46
- Shipped layout: `<name>.a7minfo`, `<name>.a7m` (members gamedata.data, rd3d.data), `_gamedata/<name>/{meshes,normalmaps,tintmaps}/...`; tint pages `tintmaps/<level>/<x>x<y>.dds` — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:20
- Island registration: `RandomIsland` record in assets.xml whose FilePath names the .a7m with IslandRegion/IslandDifficulty/IslandType (province template filters) or template route `.a7tinfo` `MapFilePath`; 187 RandomIsland records in 1800 assets.xml — [PROVEN (data, deepseek audit)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:57
- Mod loader facts (external reference): mods overlay data/, modinfo.json required, personal GUID range 2,001,000,000–2,001,009,999, `.lnk` link files place an island under another path — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:59
- WaterInfos / WaterFlow `width x height` cells, 4 B each, 301/301 islands, width = extent/2 on every shipped island; gamedata WorldManager/Water and RiverGrid x*y bits — [PROVEN (data, 301 islands)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:99
- `GlobalAmbientName` is a session field (island cannot decide ambient/light/sky/LUT/water colours) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:108
- Engine behaviour on missing material set / tint: NOT TRACED — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:110
- Skipped: validator command/exit codes/acceptance plan — tool design — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-PORT-VALIDATOR-DESIGN.md:14-118

### Island water grids and splines (population)

- rd3d `<WaterInfos>` width/height `<map>` (river_01 192x192 at offset 18,178,261), `<WaterFlow>` 192x192 (offset 18,401,697); gamedata `<BezierPath><Path><BezierCurve>` knots (p, i, o, w width, u0), `<River><WaterColor>` signed ARGB int (e.g. -16573390); gamedata `<Water>` / `<RiverGrid>` x 384 y 384 bits (offsets 3,507,853 / 3,557,601) — [PROVEN (data, 1 island)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-WATER-WEATHER-PLAN.md:21
- Population 301/301: WaterInfos 4 B/cell sizes 32^2x28, 64^2x105, 96^2x41, 128^2x13, 160^2x82, 192^2x29, 384^2x3; WaterFlow same; World Water 1 bit/cell 64^2..768^2 (non-zero 299); RiverGrid same (non-zero 68) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-WATER-WEATHER-PLAN.md:59
- Splines: River 521 paths / 8,217 knots / 114 islands (500 knots carry WaterColor); Lake 6/59/6; CoastLine 369/2,968/159; other BezierPath 2,214/17,766 (204 EditorObject + 2,010 GameObject); 0 malformed — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-WATER-WEATHER-PLAN.md:66
- 187 islands have non-zero WaterInfos and no River spline; 295/301 have no Lake spline — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-WATER-WEATHER-PLAN.md:78
- Waterfalls: 47 asset records, 4,765 placements on 100 islands (3,093 VisualObject + audio spots) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-WATER-WEATHER-PLAN.md:75
- Session entry in render registry: `ProcessSessionCreateTerrain 0x141c63620` logs "Creating terrain for session '{}'\n" (`0x1451e5228`) reading std::string at object+0x48 (SSO test 0xf < [obj+0x60]), calls `FUN_141dbe800(session, worldSizeX, worldSizeY)` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-WATER-WEATHER-PLAN.md:411

### LOD distance selection (src ENGINE-PRIORITY.md)

- LODDistances selector FUN_141e50380 (selector 0x141E503AA): first i with dist² < d[i]², 5 = not drawn; reads tier at settings+0x90; compiled defaults 20/60/140/200/400 — [PROVEN (old)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PRIORITY.md:293
- Live memory read showed tier 30/60/100/200/600, viewDistance 750 = UltraHigh values of enginesettings/default.xml; XML tier vector at +0x198 (5 entries), effective quality index +0x180 = 0; copy code presumably in .text1 (not found statically) — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PRIORITY.md:296

### Island documents (src ENGINE-PUBLIC-CROSSCHECK.md)

- .a7minfo ActiveMapRect: all 301 decoded, 0 failures (research/anno1800/old-docs/engine/engine-a7minfo-activemaprect.tsv); order x0,y0,x1,y1 (interleaved) valid on 301/301, split order x0,x1,z0,z1 invalid on 142 (audit's <4i x0,x1,z0,z1> is wrong); 252/301 (83.7%) rect smaller than map, 49 full; e.g. moderate_battlesite_01 map 256x256 rect 56 64 208 200 -> 152x136 at (56,64); viewer declares ActiveMapRect on IslandMetadata/IslandRootDefinition but never reads it — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:56
- Islands authored as World Machine base then construction/harbour areas, mining slots, vegetation in-engine (S6); ConstructionArea is a shipped gamedata.data field; mining blockers are .cfg/.rdm models — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:55
- Ground cover: .tmc page record GroundObjects {FileName, PositionsXZ, RotationsY, Coverages} pointing at e.g. data/graphics/props/terrain_props/vegetation/grass/flowers/_moderate_0N.prp (_jungle_0N.prp); 502 instances on moderate_3rdparty06_01; placed props in rd3d.data PropGrid (FileNames + Instances Index/Position/Rotation/Scale/AdaptTerrainHeight); whether a procedural scatter pass exists is open (prop_sets.xml palette per ENGINE-VEGETATION.md) — [LEAD (old doc, unconfirmed)] / procedural pass [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:290
- Community data model: gamedata.data GlobalAmbientName (e.g. south_america_caribic_01, DLC03_01), VegetationPropSetName (Colony, Arctic); rd3d.data GridWidth, GridHeight, MaterialSetFileName, TintsMap, ActiveMap, WaterInfos, WaterFlow, PropGrid; material set data/config/engine/material_sets/<region>_01.xml global GritDiffuseTexture, CliffDiffuseTexture, CliffNormalTexture, SubSurfaceTexture, GritTiling 8, GritAlphaSharpness 10, GritSlope 0.1, per material ID, Type, FileName, Repetition, AlphaSharpness, GroundType, ObjectFileName, GritEnabled, GritDirection, GritSlopeThreshold 0.2; map template .a7t/.a7te/.a7tinfo, assets.xml <MapTemplate> IslandSize, TemplateSize, TemplateFilename, TemplateRegion (Colony01), 66 templates — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:329
- Ordering contracts: material <ID>/list order is the mesh-to-material contract (supports 5-bit material ID rule, do not reorder); PropGrid/FileNames order is the Instances/Index contract — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:336
- .ifo dummies: harbourblock01 (blocks harbour water, min 5x5 tiles; 0..0.49 = 5 tiles, 0.5..0.99 = 6), docklandsmodule01 (min 3x3), slot_station (river channel start via BezierPath/StartPositionDummyName), mining_ground/mining_mountain (start/end of WorkAreaPath), MeshHeightMap (building-level feedback walk surface); 1 tile = |x|=0.5,|z|=0.5 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:348
- PropGrid instance serialisation: <Index>, <Position>, <Rotation> stored x,z,y,w (addon converts to w,x,y,z), <Scale>, <Color>, <AdaptTerrainHeight> (absent -> Flags bit 1 = adapt); floats may use comma decimal separator — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:397
- BezierCurve knots <BezierPath><Path><BezierCurve><i><p/><i/><o/></i> (building river channel) match p/i/o/w knot naming — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:412
- Addon scales CoarseHeightMap as data/8192*32 (approximation, self-declared unsure); local CoarseHeightSampler (trunc/ceil) proven on 372,736 nodes is authoritative — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:417

### Runtime session/island load chain (from game log)

- Game log %USERPROFILE%\Documents\Anno 1800\log\Anno1800_LOGFILE_<machine>_<date>.log, newest only; build "Anno7 Steam Goldmaster Win64 Release-Static v18.4.1412158.165273" (2024-11-11) — [SUSPECT (capture; runtime log)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:190-193
- Log order: CGameClient::Run -> engine.ini open (defaults written if missing) -> COutputWindow::Create -> CDevice3D11/12 create -> CShaderManager::InitDirectories -> CSessionManager::CreateSession ID -1 'Default' -> CToolOneDataLoader::FinalizeLoad checksum (b801069931382ddd) -> CAccountSettings::InitializeTextAndAudioLanguage -> UI-Flow waits RenderEngine -> CRenderEngine::BeginFrame essentials gate ("All managers and renderers finished loading their most essential resources") -> UI boot -> CRenderInterface::ProcessSessionCreate x6 -> CSessionLoaderJob::StartLoading x6 -> CSessionLoaderJob::Execute "Creating new session <path>.a7t" -> CMapGenerator::CreateRandomMapInternal seed x5 -> ProcessSessionCreateTerrain x5 -> CSession::LoadIsland ('...<island>.a7m|rd3d.data') x210 -> CSession::ProcessResource island serialization (pool thread) -> CSession::DoFinalizeLoading -> CSessionLoaderJob::PublishSession — [SUSPECT (capture; runtime log)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:199-224
- Sessions: Worldmap 180039, SouthAmerica_Session 180025, SunkenTreasures_Session 110934 (data/dlc01/sessions/maps/sunken_treasures/moderate_continental_01/moderate_c_01.a7t), Arctic Session 180045, African_Session 112132 (data/dlc06/sessions/maps/land_of_lions/colony02_01/colony02_01.a7t), Europe_Session 180023 (data/dlc03/sessions/maps/colony_03_sp/colony_03_sp.a7t) — [SUSPECT (capture; runtime log)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:226-235
- .a7t is an RDA 2.2 archive with one entry gamedata.data (moderate_c_01.a7t: 7,841,535 B; entry stored 7,840,666, size 41,736,149, compressed), a FileDB v1 document (79 tags, 46 attributes) — [PROVEN (game data)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:237-245
- .a7t tag vocabulary: GameSessionManager, SessionSettings, SessionRandomManager, TerrainManager, HeightMap, SessionCameraManager, EditorSavedCameraStates, View, Projection, MessageManager, GameObjectManager, GameObjectLabelMap, DynamicObjectGroupCollection, ObjectGroups, SessionParticipantManager, IslandManager, MinimapManager, SessionCoastManager, WorldManager, StreetMap, StreetID, VarMapData, Water, RiverGrid, EnvironmentGrid, EnvironmentGRid, PathManager, SessionEconomyManager, DiscoveryManager, RegrowManager, SessionSoundManager, AmbientMoodSoundHandler, EnvironmentHandler, ActiveTradeManager, StreetOverlayManager, SelectionManager, SelectionGroupController, StoredSelections, IncidentManager, CameraSequenceManager, Sequence, CamerasAtTime, Cam, AllKeyframes, KeyframeTypeVisibility, SequenceAction, Action, Asset, animationStarts, Owner, AIUnitManager, AIConstructionManager, PlannedSettlements, AnimalManager, CSlotManager, VisitorManager, ItemSessionManager, ItemMap, ProductItem, SetBuffs, SessionBuffs, AreaBuffs, MilitaryManager, BlueprintManager, LoadingPierManager, SessionFreeAreaProductivityManager, WorkforceTransferManager, ParticipantData, WaterManager, AreaManager, AreaLinks, AreaIDs, SpawnAreaPoints, m_AreaPointGrid, m_AreaRect, AreaManagerData; attributes FileVersion, GlobalAmbientName, PlayableArea, WorldSize, Width, Height, HeightMap, ByteCount, Data, camera/sequence fields — [PROVEN (game data)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:245-267
- GlobalAmbientName exists in both session template and island gamedata; resolves under config/engine/ambientsettings/local/ — [INFERRED] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:271-273
- CameraSequenceManager (Sequence, CamerasAtTime, Cam, AllKeyframes, SequenceAction, Asset) is session data; .a6cam is its asset form — [INFERRED] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:274-276
- No MaterialSet field in session doc; set named by island rd3d Terrain/MaterialSetFileName else profile DefaultMaterialSetName (old viewer reader IslandSceneLoader.cs:164,497-502, not exe-traced) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:277-281,299
- Open: which island instances a session places (IslandManager in .a7t, undecoded); page residency policy; object/water/prop parameters — [UNKNOWN] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:300-302
- Vegetation VegetationPropSetName -> prop_sets.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:298
- DX12 run log: CCommandList12::Create "Failed querying ID3D12DebugCommandList1!" x18; CTexture12::CreateViews "CreateShaderResourceView failed!" for missing texture (draw skipped); missing assets resolve via data/dev/graphics/placeholder/placeholder.{ifo,cfg,bfg} (absent) with "Failed to open file" — [SUSPECT (capture; runtime log)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:313-348
- User shader cache: Documents\Anno 1800\shaders\precompiled\pso_cache.xml (<CachedPSOs><PSO><Hash><LastUsage><Size><Data> CDATA serialized pipeline with DXBC/DXIL, PSV0/ISGN/OSGN) and *.fxo named by three 32-hex hashes joined by _ — [SUSPECT (capture; runtime artefact)] — src: Old docs/E/ENGINE-RUNTIME-CHAIN.md:326-338

### Session and island load chain (exe)

- No xrefs for the chain strings because log format strings are ASCII and rd3d/rdgs regions had 1-byte placeholder functions; found by RIP-relative/E8-E9 byte scans + forced linear sweep — strings: rd3d.data UTF-16 0x1450763e0, .a7minfo 0x145150d28, .a7m 0x145150d18, .tmc 0x145201d50, .ctt 0x1452018d8, CSessionLoaderJob 0x1450c5f4e; .xtext 0x144ec9000..0x145e54fff — [PROVEN (method)] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:18-47
- rd3d::CSession offsets: +0x80 island manager (+0x10..+0x18 island* vector), +0x88 object with byte +0x23c, +0x90 terrain object (DoFinalizeLoading) — separate from the +0x90 std::string container path stored by FUN_14072F5C0/FUN_140288470 into object from FUN_1402877A0 (not proven same object), +0xe0/+0xe8/+0xf0 vector of in-flight CSessionLoadIslandJob — [PROVEN high / medium as stated] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:51-65
- CSessionLoadIslandJob 0x118 bytes, vtable 0x1451fa770, deleting dtor 0x141DBEAD0 (other vtable entries shared, Execute slot not named) — [PROVEN / UNKNOWN Execute slot] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:67-72,446
- 0x141c46150 = rd3d::CRenderInterface::ProcessCommands (also called ProcessRenderMessage / ConfigCommandHandler in other old docs): call sites 0x141c4b566 ProcessSessionCreate 0x141c63200, 0x141c4b5b6 ProcessSessionDelete 0x141c63400, 0x141c4b674 ProcessSessionCreateTerrain 0x141c63620, 0x141c4b6c4 ProcessSessionDeleteTerrain 0x141c63880, 0x141c4b7f3 ProcessSessionCreateIsland 0x141c63b60; 0x141c63e76 CreateEmptyIsland->CreateTerrain, 0x141c63ed7 DoFinalizeLoading, 0x141c64019 island resource writer; exact command IDs not recovered here (RENDER-CONTRACT gives jump table 0x141c53648 and opcodes 0x81/0x83) — [PROVEN call sites; contradiction on IDs] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:78-90,444; ENGINE-RENDER-CONTRACT.md:967-981
- ProcessSessionCreate 0x141c63200: log file string 0x1451e5050 (RenderInterface.cpp), func name 0x1451e5160, "Creating session '{}'" 0x1451e5190, FUN_141e96c20 allocates 0x118-byte session-side object vtable 0x1452a4d98 (0x141e96c54), FUN_141c54a60 — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:92-100,373
- ProcessSessionCreateTerrain 0x141c63620: name 0x1451e51f0, "Creating terrain for session '{}'" 0x1451e5228, calls CSession::CreateTerrain FUN_141dbe800 (calls FUN_141eb9230, FUN_141d0ed00, FUN_141efc6c0...); reached from FUN_140288620 at 0x1402886fb — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:102-108,378-379
- ProcessSessionCreateIsland 0x141c63b60 -> CSession::LoadIsland FUN_141dbeb20(session, islandId, &name, a4, a5) (0x141c63bf4); only caller is 0x14F8EBF48 in .text1 FUN_14F8EBE50 (FileDB accessor with hashed keys XOR 0x140b48a7; CALL [RAX+0x40] at 0x14F8EBF1F) — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:110-118,215-228
- rdgs::CSessionLoaderJob: Execute 0x140731c40 (4,897 B), PrepareLoading 0x140730950, FinishLoading 0x140731270, StartSession 0x140731980, LoadTemplate 0x14072f8c0, PublishSession 0x14072cb60 — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:120-129
- Execute sequence: 0x14073204d "Executing loading job..." (strings 0x1450c6398/0x1450c6378); 0x140732256 "Loading saved game" -> FUN_14072d920, FUN_14072dc00; 0x14073249f finished saved game; 0x140732671 "Creating new session {}" -> FUN_141189e70; 0x14073282c LoadTemplate; 0x1407328a9 FUN_14072f620; 0x1407328be FUN_1411707a0 (island-pool helper); 0x1407328ce FUN_1411710e0 (session template reader); 0x1407328f3 FUN_1400ea2a0 (render interface singleton); 0x140732915 CALL R10 register session; 0x140732960 FUN_14072f230 gamedata.data; 0x140732983 FUN_14072f5c0 rd3d.data; 0x14073299c FUN_1411708d0; 0x140732a46 "New session created with result {}"; 0x140732b74 CALL [RDX+0xb0] post-create; 0x140732bbf FUN_140732f70; 0x140732c79 "Finished creating new session from {}"; 0x140732e5d "Finished executing loading job..." — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:131-152
- LoadTemplate: map template (MapFilePath, ambient names, .a7m/.a7minfo), strings 0x1450c6230, reader 0x1411710e0 — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:375
- gamedata.data first: FUN_14072f230 LEA "gamedata.data" ASCII 0x1450dda78 (0x14072f29a), FUN_140057310 path, FUN_1400982f0 FileDB doc init, CFileIO_LoadAndHash 0x14072f3fc, FileDb_ParseFooter 0x14072f47a, FUN_14088f4e0 0x14072f496 — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:154-168
- Then rd3d.data: FUN_14072f5c0 tail-jumps (E9 at 0x14072f611) to CSession::LoadRd3dData FUN_140288470: store path at +0x90 (FUN_14004eec0), separator "" 0x14504cd5c, sub "rd3d.data" 0x1450763e0, FUN_1400927b0 builds "<path>|rd3d.data" (pipe made at runtime) -> FUN_140093E50 open/read; FUN_140288620(param_1,tls,0x400); render interface thunks 0x141c59f70 -> 0x14F8EBE50 (island list -> ProcessSessionCreateIsland) and 0x141c5a060 -> 0x14F8ED6A0 (second-stage upload/finish) — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:170-202,437
- FUN_140288620: FUN_14028ad10 decode rd3d payload; RI virtuals +0x30, +0x38 x3, +0x40; ProcessSessionCreateTerrain; CALL [RAX+0x198]; FUN_14116dda0, FUN_14499c6a4, FUN_14116fcf0 — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:204-213
- CSession::LoadIsland FUN_141DBEB20 (Session.cpp 0x145200f70, line 0x2ae=686, name 0x1452010a8, level 5, "Starting island loading ('{}')" ASCII 0x145201008): new job 0x118 (FUN_1443d5968), vtable 0x1451fa770, FUN_1400982f0(job+4), job[1]=session; CIsland new 0x6b8, ctor FUN_141dd5980(island, session+0x80); job[0x1f]=island; island+0=islandId, island+0x10=path string; job[0x20],[0x21]=alloc 0x28; job[0x22]=FUN_141efc6c0(alloc 0x2d8); push into session+0xe0; enqueue FUN_141f78490(scheduler,&path,this,0,job,0x70,0) priority 0x70 — no file I/O — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:230-260
- CSession::ProcessResource FUN_141DBDEC0 (line 0xe3=227): requires resource[0x38] payload and [0x40] valid; FileDb_ParseFooter(resource+0x20, data[0], data[8]); "Serializing island file..." 0x145200f28; name 0x145200fc0; "...Finished island serialization" 0x145200fe0; then 0x141dbe0d1 FUN_141dd6890, 0x141dbe0f2 FUN_141e0dae0, 0x141dbe10b FUN_141e0db60, 0x141dbe160 FUN_141efce70, 0x141dbe188 FUN_141efe3b0, 0x141dbe199 FUN_1400993b0 (FileDB tag walk) — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:262-291
- Contradiction: ENGINE-SEQUENCE-CONFIG.md names 0x141dd6890 "CTerrainIsland::SerializeBinary (default-material-set arm)" that loads material_sets/terra_01.xml; here it is "island lookup/validation" — [LEAD (old docs disagree)] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:285; ENGINE-SEQUENCE-CONFIG.md:65
- FUN_141DBEEB0 (body 0x141DBEEB0..0x141DBF964, reached from render queue at 0x141c64019): island=**(session+0x80 +0x10); FUN_141dd6890(island,&ctx); if normal maps flag: islandName+"/normalmaps/" (0x145201480) -> FUN_141dd00d0(island+0x4c0); if tint flag: "/tintmaps/" (0x145201468) -> FUN_141dd00d0(island+0x5a0); if flagX || FUN_141ddcf40(island+0x148,name): FNV-1a lookup "WaterInfos" (0x145201038; only xref 0x141dbf09d; .text1 hit 0x14f99d38e unattributed) -> FileDb_SelectChunk, FUN_141e259f0, FileDb_WriteEnd; "WaterFlow" (0x145201028) -> FUN_14004f950, SelectChunk, FUN_141e261a0, FileDb_WriteTag, WriteEnd (after 0x141dbf865) — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:293-326,443
- CSession::DoFinalizeLoading FUN_141DBF970 (line 0x351=849; name 0x145201048; "Finalizing session..." 0x145201090; "Session finalization finished" 0x145201070): FUN_141dcde40(islandMgr), FUN_141dcd420(islandMgr,&DAT_14550fb40); if islandMgr==global default: FUN_141dce6b0, per island FUN_141dcfb40(island+0x5a0,...) and (island+0x4c0,...); terrain manager rebuild FUN_141d193b0/FUN_141d19620/FUN_141d19b80 — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:328-347
- FUN_141DCFB40 streamed terrain-chunk resolver: chunk=FUN_141dcfa70(this,mip,x,y); none -> zero; missing && this+0x65==0 -> FUN_141ebca50 allocate in place; else if budget: path "%ls%d/%d%s%d%s" (0x1452018a8) with ".ctt" (0x1452018d8) -> FUN_141f78490(scheduler,&path,this,0,chunk,0x70,1) — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:349-364
- Which of island+0x4c0/+0x5a0 owns the .ctt height chunks — [INFERRED, not proven] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:454-457
- .tmc page requests via L"%ls%d/%d%s%d.tmc" 0x145201d38 in FUN_141dde030 (standalone .tmc literal unreferenced) — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:438
- Ambient/session template reader FUN_141171990: HasWater (0x145150cd8, read 0x1411719c2), HasTerrain (0x145150cc8), GlobalAmbientName 0x145150dd0, NorthAmbientName 0x145150db8, SouthAmbientName 0x145150da0 (reads 0x1411719ff/0x141171a31/0x141171a63); VegetationPropSetName 0x145150d40 read at 0x141171bc3/0x141171f67 -> CPropSets lookup key, selected by name at 0x141eff7d0 — [PROVEN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:387,393-400,439
- Shader names cbWater, cbOceanFFT, cWaterFlowMap, cbInlandWaterClusterFlow, InlandWaterFlowMRT, PHYSICAL_WAVES_ENABLED, FFT_GRADIENTS_THREAD_GROUPS in .xtext 0x145200b30..0x14520acb6 — [PROVEN (strings)] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:402-406
- NOT FOUND: "material_sets" string absent (ASCII and UTF-16) — contradicts ENGINE-SEQUENCE-CONFIG.md which cites literal "data/config/engine/material_sets/terra_01.xml" at 0x1451f5710 (likely search-form difference) — [NOT FOUND / contradiction] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:440; ENGINE-SEQUENCE-CONFIG.md:64
- "waves" 0x1451e3ea9 only in shader block; "AmbientArea" 0x145071188/0x145071208/0x145181326 no xref from loader — [NOT FOUND] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:441-442
- CIsland virtual Load slot not proven; FUN_1411763E0 also composes rd3d.data with no E8/E9 caller — [UNKNOWN] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:445
- Ambient per session (template), water per island (WaterInfos->WaterFlow) — [INFERRED] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:422-424

### AreaManagerData -> object creation (unresolved)

- FUN_140b65050 selects AreaManagerData chunk; FUN_14088ec50 -> FUN_140afc6d0(this+0x50) -> FUN_140afd9c0 builds type key, lookup FUN_140afe770 in sorted 16-byte table, entry in TLS, FUN_1407b2f70 returns entry+0x50 receiver, 0x140afdcf4 calls vtable+0xa8 with payload; table 0x14510dde0 maps +0xa8 to FUN_140c0bdd0 and slot 0 to FUN_140c102a0; FUN_140c102a0 reads Variation, SkinGuid, ObjectFolderID, Position then FUN_140c0cfe0 (CGameObject::Create path); link not established — [PROVEN pieces / UNKNOWN link] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:459-481
- RDM path FUN_141edac80 creates ParticleMeshVB/ParticleMeshIB (particle/effect); not evidence for static placement mesh upload — [PROVEN / NOT FOUND static path] — src: Old docs/E/ENGINE-SEQUENCE-ISLANDS.md:478-481

### Session loader job and render messages 0x81/0x83/0x85

- rdgs::CSessionLoaderJob::Execute 0x140731c40 is vtable 0x1450c5478 (RTTI .?AVQCA, 5 slots) slot 2 (qword at 0x1450c5488); no E8 caller; job callback — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:14-15,59-66
- Execute call sites (bytes): 0x14073282c E8 8F D0 FF FF -> LoadTemplate 0x14072f8c0 (direct, arg4 0); 0x1407323f5 -> helper FUN_14072dc00 (looks up doc, compares +8/+0xc, FUN_14072db00 on mismatch, LoadTemplate(...,1)); 0x1407328a9 -> helper FUN_14072f620 (lookup FUN_141189e70, LoadTemplate(...,0), release); arg4 1 = version-mismatch/reload path (INFERRED); branch predicates not decoded — [PROVEN / INFERRED] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:67-73,155-167
- LoadTemplate builds 0x48-byte document object (vtable 0x1450c4a28) and calls dispatcher FUN_1411762d0 at 0x140730526 (only reference): FUN_1402877a0 get object, FUN_140288620 terrain create (WorldSizeX, WorldSizeY), FUN_1411763e0 document hand-off, thunk 0x141c5a060 -> FUN_14f8ed6a0 — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:14-28,74-76
- Execute stores bool result at param_1+0x48 under lock (one-shot completion flag) — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:77-79
- 0x141c5a060 = E9 3B 36 C9 0D jmp 0x14f8ed6a0 (89 bytes, ..0x14f8ed6f9): queue=*(*(param_1+0x70)+slot*8); begin(0x85 SESSION_FINALIZE_LOADING), append(4, payload=session+0x10 or 0 when session+0x20==7), submit(1); null queue -> FUN_141c63f10(manager,payload) — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:30-47
- FUN_141c63f10: payload 0xffffffff -> default object *(0x1462bc740+0x10); else index into render-session table manager+0x178/+0x180, accepted if flag byte manager+0x190 has bit 0x20 clear and low 5 bits 0xc; writes *(byte*)(object+0x110)=1 (finalize/loaded) — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:49-57
- 0x81 terrain create posted by FUN_140288620: begin(0x81), append(4,WorldSizeX=param_3), append(4,WorldSizeY=param_4), append(4,session id), submit(1); fallback ProcessSessionCreateTerrain(manager,X,Y,id) — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:81-87
- 0x83 SESSION_LOAD_ISLAND posted by FUN_1411763e0 for each document in vector +0x30..+0x38 whose vtable+8 returns 0, 3 or 4, via 0x141c59f70 -> 0x14f8ebe50; opcode/sizes obfuscated: *(u32*)0x1526a9ffe ^ 0x140b48a7 = 0x83, *(u32*)0x1526aa002 ^ 0x648d4820 = 4, *(u32*)0x1526aa006 ^ 0x485d0820 = 4; payload: u32 doc id, UTF-16 path (len 2n+4), 8 bytes, 4, 4; fallback FUN_141c63b60 — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:89-103
- Opcode names from ANNO1800-RENDER-MESSAGES.tsv and READER-COMMAND-STREAM.md — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:44-47
- Job ctor FUN_14072c4c0: vtable 0x1450c5478 at +0, second vtable 0x1450c54a8 at +8, shared state, completion flags +0x48/+0x49; constructed only at 0x1403605e2 in session-object ctor FUN_140360460 (alloc 0x90, stored at session+0x2d0); session ctor called from 0x1402a5c15, 0x14033cb6a, 0x14052345c — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:119-135
- Owner = CGameSessionLoader: vtable 0x1450bcf80 (.?AVPVD, 57 slots, slot 11 = rdgs::CMetaGameManager::MetaGameTick 0x1403655a0), 0x1450bd160 slot 0 = rdgs::CGameSessionLoader::LoadGameSessionInternal 0x140725470 — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:137-140
- Slot 12 FUN_1403654e0 job state machine at job+0x4c: 0->1 start, 2->3 submit, 0xd->0xe, 0xf finalize; at state 2 FUN_1400ca070(jobManager=*0x1462d6d68, threadSlot, job, 0,...) locks per-thread worker table (+0x20+slot*8), increments enqueue counter +0x1330; slot 20 FUN_140365840 advances 6->7->8 — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:142-153
- Tick cadence: MetaGameTick calls slot 50 (+0x190), not slot 12; slot 12 caller not traced — [UNKNOWN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:169-177
- CGameSessionLoader 57-slot table (address/size): slot1 0x140360c60 967, slot3 0x140362d00 1086, slot11 0x1403655a0 581, slot12 0x1403654e0 190, slot20 0x140365840 211, slot21 0x140363180 3682 (UI GameCount/GameTotal), slot23 0x140363ff0 666 (AutoRegister%d_%d), slot37 0x140364290 4684 (UI html styles), slot42 0x140361240 5945 (drawPathplannerLayer), slot43 0x140362980 881, slot55 0x140365920 1202 (game-mode label from table 0x1450c3a10: GreenGameJam, ElNino, MrPostMan, GameMode, ExportMaster; None / Undefined >4), slot56 0x140365de0 398; stubs 0x14004ee00/0x14004eb10/0x1400783c0 — full list in source — [PROVEN] — src: Old docs/E/ENGINE-SESSION-LOADER-JOB.md:189-259

### Island on-disk recipe (TERRAIN-BAKE)

- Per island _gamedata/<island>/ (moderate_3rdparty06_01): normalmaps/<level>/<x>x<y>.ctt 63 (height pages: _CTT + size + zlib + FileDB); meshes/<level>/<x>x<y>.tmc 26 (FileDB chunk meshes); tintmaps/<level>/<x>x<y>.dds 80; mapimage/activemapimage/gamemapimage .png + 3 dds mips each; <island>.a7m|rd3d.data (grid, material map IDs+alphas, tint page params); <island>.a7m|gamedata.data (simulation state) — [PROVEN (game data, one island)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md:216-232
- Material set chain: data/config/engine/material_sets/terra_01.xml <Material><ID>,<FileName>(…/m_beach_01.xml), Diffuse/Height/Spec/NormalFileName .psd -> resolve to <stem>_0.dds of _0/_1/_2 split-mip ladder; rd3d MaterialIDs2 + MaterialAlphas2 + MaterialIDBlockSize -> coverage — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md:236-251, :278
- moderate_3rdparty06_01 rd3d header: grid 4096², material 256² block 2, tint 512², page 512, node 32, cluster 32, unit 0.03125; ambient Moderate_01 -> config/engine/ambientsettings/local/Moderate_01.xml; 37 materials; 112 texture slots 0 missing; 99 prop files 1,848 instances 0 missing — [PROVEN (game data, one island)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md:272-284
- Earlier "ids 27,28,29 not declared" withdrawn (non-spatial alpha join error; MATERIAL-ID-SPACE-CURRENT.md) — [PROVEN correction (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md:279
- Page sets derived from rd3d: Terrain/AllNormalMapLevels/Levels/None/Flags/map one byte per page (width/height grid) set = 44+14+4+1 = 63 .ctt; Terrain/TintMapLevels/Levels/None/Flags/map 59+16+4+1 = 80 dds; Terrain/Levels/None/HasMeshArray/bits one bit per node LSB-first row-major, grouped by NodesPerMeshCluster 16+4+1+1+1+1+1+1 = 26 .tmc; Terrain/MaterialIDs2 16,384 u32 blocks six 5-bit ids each; MaterialAlphas2 one u32 per texel same 6x5-bit packing (functions_terrain_internal.fxh) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md:286-296
- Material set: rd3d Terrain/MaterialSetFileName read first (IslandSceneLoader.ReadMaterialSet); this island has none -> viewer uses PROFILE default terra_01.xml (viewer default, not engine-proven; engine fallback UNKNOWN) — [PROVEN absence / UNKNOWN engine fallback] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md:297-300

### Placement reference reachability (CFG-AUDIT)

- --island-refs population: placement.config 279 islands 20,425 refs all resolved; placement.mesh (MODEL/FileName .rdm) 251/22,814 resolved; placement.texture (cModelDiffTex/NormalTex/MetallicTex) 278/18,432; placement.missing 0; gamedata.placementconfig (DynamicVariation/ConfigFilename) 2 islands 2 refs (dev/test placeholders); prop.resource (.prp data/ values) 287 islands 65,788 refs, 272 unresolved in 3 paths: flowers_earth/maps/flower_earth_diff.psd (255 islands, no file anywhere), dummy_andy/anno7_stuff/palmtree.psd (8), addon01/…/prop_atlas_2k_diff.psd|.jpg (9; copies only in dlc03/dlc06/dlc12) — [PROVEN (game data population)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:319-337
- Missing LOD meshes resolved by viewer LodSibling.Resolve (fortress_square_01_02_lod0.rdm -> _lod1.rdm; wall_top_trim_01.rdm -> _lod0.rdm) — viewer rule, engine fallback UNKNOWN — [LEAD (viewer) / UNKNOWN engine] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:339-341

### Island container and members

- An island `.a7m` begins `Resource File V2.2`: an RDA archive holding two members, `rd3d.data` and `gamedata.data` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:19
- The `.tmc`/`.ctt` pages are NOT inside the `.a7m` bundle; they are live index entries next to it under `<island>/_gamedata/<island>/{meshes,normalmaps}/<level>/<x>x<y>.{tmc,ctt}` (example moderate_3rdparty06_01: 26 .tmc = 2,531,721 B, 63 .ctt = 3,817,159 B; 83 .dds entries 12,593,676 B also live there) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:20
- Example island location: `data/dlc01/sessions/islands/pool/moderate_3rdparty06_01/moderate_3rdparty06_01.a7m` archive 21 offset 1,291,509,660 stored/size 493,984 — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:16
- Viewer-only naming rule: container path = sibling `.a7m` of each `.a7minfo` (`MapSource/SourceMap` names the `.a7me`, not the container); path checked against index, missing siblings counted — [LEAD (old doc, unconfirmed); viewer rule, no engine evidence] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-OVERWRITES.md:51
- `a7minfo.xml` interpreter schema types: MapSize Int32 list, ActiveMapGrid/bits Int32 list, ActiveMapRect Int32 list, None/value/id Int16, None/ObjectId Int64, None/Position Single list, FileTypeName UTF-8, SourceMap UTF-16 — [LEAD (shipped interpreter schema reference/decoded/native-islands/tools/IslandFormats-46.182)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:163

### rd3d.data roots and corpus totals

- rd3d root = `Terrain` + `PropGrid` + `WaterInfos`/`WaterFlow`; island gamedata root is `GameSessionManager` itself (no `Content` wrapper, unlike session-map gamedata) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:24
- Corpus: 301 islands; world sizes 64/128/192/256/320/384/768 WS; rd3d 111 paths, island gamedata 297 paths; 44 managers in island gamedata — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:15
- `MinMeshLevel` = 2 everywhere; LOD levels per island 7..11; `MinMeshLevel` declared by 300/301 (benchmark_island lacks it) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:20
- PropGrid totals 2,181,668 instances over 15,927 file slots (287/301 islands have instances) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:21
- 7 distinct material sets; most common south_america_01.xml (126 islands); `Terrain/MaterialSetFileName` declared by 203/301, the rest fall back — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:22
- `Terrain/CoarseHeightMap` edge is always `2·worldSize + 1` — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:23
- Per-island index (world, grid, unit 0.03125, page 512, minMesh, levels, material map, coarse map, water grid, prop files/instances, tint/normal levels, material set) for all 301 islands; e.g. world 128 -> grid 4096, mat map 256², coarse 257², water 64², 8 levels, 4/4 tint/normal levels; world 768 -> grid 24576, 11 levels, 7/7 — [MEASURED, old doc; full table in source lines 32-334] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:32

### rd3d Terrain header (CTerrainIsland settings)

- Reader: parse arm of `rd3d::CTerrainIsland::SerializeBinary` 0x141dd6890; settings block at `CTerrainIsland+0xa4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:302
- Field offsets (settings-relative) and read sites: GridWidth +0x00 @0x141c7254a, GridHeight +0x04 @0x141c72560, NodeSize +0x08 @0x141c72576, UnitScale float +0x0c @0x141c72599, MaterialMapWidth +0x10 @0x141c72ab4, MaterialMapHeight +0x14 @0x141c72aca, MaterialIDBlockSize +0x18 @0x141c72ae3, PageSize +0x2c @0x141c72b51, TintPageSize +0x30 @0x141c72b96, MinMeshLevel +0x34 @0x141c72b67, MaxMeshLevel +0x38 @0x141c72b80, NodesPerMeshCluster +0x3c @0x141c72bac, HeightPageBorderTexels +0x44 @0x141c72bd8 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:305
- Note: the 0x141c72xxx read sites lie outside the SerializeBinary 0x141dd6890 body; which function they belong to must be confirmed — [UNKNOWN (inconsistency noted during migration)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:307
- `Terrain/Version` must equal 2 or the read aborts (`0x141dd6f79 CMP R14D,0x2` / `0x141dd6f7d JNZ`) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:87
- Level record: LevelSizeX/Z at level+0x18/+0x1c, NodeSizeWS at level+0x20; AllNormalMapLevels -> +0x4c0, TintMapLevels -> +0x5a0, CoarseHeightMap -> +0x270 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:318
- Absolute island offsets used by consumers: UnitScale at island+0xb0 (= 0xa4+0x0c) (`141de4f3e`); material map width/height/blocksize at +0xb4/+0xb8/+0xbc (0x141dda9d0); MaterialIDs2 buffer at +0x1c8; MaterialSetFileName field at +0x2b8 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:182
- MaterialSetFileName default: if absent, SerializeBinary defaults the 96-byte field to "data/config/engine/material_sets/terra_01.xml" (string @0x1451f5710, `0x141dd6ffb LEA`, `0x141dd7006 CALL 0x140051850`, dest `RDI+0x2b8`, key "MaterialSetFileName" @0x1452013d8) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:344
- Contradiction: ISLAND-DATA-AUDIT says islands without MaterialSetFileName "fall back to the profile's material set"; MATERIAL-ID-SPACE shows the default string terra_01.xml is written inside SerializeBinary — [LEAD vs PROVEN; record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:26
- `SerializeBinary` 0x141dd6890 writes CoarseHeightMap through 0x141e13680; map size formula `(int)(cells·NodeSizeWS)·2+1` (=257 for 128 WS) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/HEIGHT-PAGE.md:221

### rd3d Terrain fields (audit, 301 islands)

- ActiveMap {bits, x, y}: active-area bit grid, x/y 8..96 — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:352
- AllNormalMapLevels/BaseTextureData {width,height 64..768, map ≤4,718,592 B}; Levels/None (1,461 total) /Flags {width,height,map bytes} page-present flags — [PROVEN/MEASURED per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:356
- CoarseHeightMap {width,height 129..1537, map ≤4,724,738 B int16, 1/256 WU} — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:367
- Terrain/Flags present on 3/301 islands, values 10, 5, 9 — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:371
- GridWidth/GridHeight 2048..24576 nuggets — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:372
- GritMap2 {w/h 32..384, map ≤2,359,296 B}; GritMapWidth/Height 128..1536 — [MEASURED/PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:374
- HeightPageBorderTexels = 8 on all islands — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:380
- Levels/None (2,665 total): HasMeshArray{bits,x,y} (300/301), LevelSizeX/Z, MaxYArray/MinYArray{w,h,map ≤1,179,648 B} (300/301), NodeSizeWS, Version=1 (300/301); Nodes/None{HasMesh,MaxY,MinY,l,x,z} present only on 1/301 island — [PROVEN/MEASURED/INFERRED per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:381
- MaterialAlphas2 ≤9,437,184 B; MaterialIDBlockSize = 2 everywhere (described "2 or 4"); MaterialIDs2 ≤2,359,296 B; MaterialMapWidth/Height 128..1536 — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:407
- Contradiction: audit row describes MaterialIDs2 as "6 x 5 bits per texel"; MATERIAL-ID-SPACE proves one u32 per 2x2 block (per texel only for MaterialAlphas2) — [record both; MATERIAL-ID-SPACE PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:409
- MinMeshLevel=2, NodeSize=32, NodeSizeWS=1, NodesPerMeshCluster=32, PageSize=512, TintPageSize=512, UnitScale=0.03125 (bits 1023410176), UsingSplitImageHeightMaps=1, Version=2 — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:413
- SlushMap {w/h 32..384, map ≤1,179,648 B}; TintMapWidth/Height 256..3072; TintMapLevels/BaseTextureData + Levels/None/Flags; TintsMap {w/h 64..768, packed tint payload ≤4,718,592 B} — [PROVEN/MEASURED per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:418
- WaterFlow and WaterInfos {w/h 32..384, map 4 bytes per cell ≤589,824 B} — [PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:443
- WaterInfos/WaterFlow are written only by island data serializer 0x141dbeeb0; no terrain function reads them — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/HEIGHT-PAGE.md:163
- Contradiction: ISLAND-READER-CHAIN names FUN_141dbeeb0 the per-page island loader (normalmaps/tintmaps/.tmc), HEIGHT-PAGE calls 0x141dbeeb0 the island data serializer writing WaterInfos/WaterFlow — [record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:18
- Optional rd3d paths: 32 of 111 not on every island (PropGrid children 287/301, AdaptTerrainHeight 258/301, Terrain/Flags 3/301, per-level arrays 300/301, Nodes 1/301, MaterialSetFileName 203/301, MinMeshLevel 300/301) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:972
- `Island_RD3D.xml` interpreter schema types: `//*[not(self::Flags)]/map` Int16 list; FileNames/None UTF-16; Position/Rotation/Color/Scale Single lists; //bits Byte list; MaterialSetFileName UTF-16; MaterialIDs2/MaterialAlphas2 Int32 lists; UnitScale Single; UsingSplitImageHeightMaps Boolean; AllNormalMapLevels and TintMapLevels Flags/map Byte list; AdaptTerrainHeight Boolean — [LEAD (shipped interpreter schema)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:139

### Node tree

- Node record 0x30 bytes: +0x10 island*, +0x18 cluster*, +0x20 resource*; +0x28/+0x2a MinY/MaxY int16 world units; +0x2c packed x bits 0..10, z 11..21, level 22..25, HasMesh bit 26 (`0x141dde3ba..3e8`, HasMesh also `0x141ddeb68`) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:325
- MinY/MaxY are bounds only: four consumers, all box/AABB tests, none in vertex reconstruction — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:329
- Node origin: `cell = (int)(NodeSize*UnitScale) << level; x0 = nodeX*cell`, then island matrix (0x141efed20); node index `LevelSizeX*z + x` (0x141dd9cd5) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:330
- 0x141dde390 is the level document's `Nodes` record; MinYArray/MaxYArray/HasMeshArray are a redundant optional second encoding (1 island measured: no arrays, all document heights 0000, overwritten by loader at 0x141dd9dfb); node-tree document read at 0x141de0c00 — [INFERRED (1 island)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:333
- 0x141dd6890, 0x141de0c00 and 0x141dde390 are direction-polymorphic on doc+0x40 — [PROVEN (predicate branch)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:296

### PropGrid

- PropGrid lives in rd3d.data: reader FUN_141efe3b0 ("PropGrid" @0x141efe40c), called from `rd3d::CSession::ProcessResource` 0x141dbe188 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:417
- PropGrid record 0x40 bytes: +0x00 Index int32 default 0xffffffff; +0x04 Position 3f; +0x10 Rotation 4f; +0x20 Scale 3f default (0,0,0); +0x2c Color 4f default (1,1,1,1); +0x3c AdaptTerrainHeight byte default 0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:420
- Index->FileNames is written, not read: `(found-base)/0x20` over sorted UTF-16 FileNames — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:427
- Instance fields: Index i32 into FileNames; Position f32x3 world, Y up (island-absolute, no origin offset); Rotation quaternion x,y,z,w (w last); Scale f32x3; Color f32x4 RGBA multiplier; AdaptTerrainHeight literal True, written only when true (384,173 records on 258/301) — [MEASURED/PROVEN per audit] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:472
- Example island: 1,848 instances, 99 FileNames (98 .prp, 1 .brp); 268 AdaptTerrainHeight, all on 7 bush props, Position.y still real; Color 1,1,1,1 on all; quaternions pure-Y; island spans 128 WU, instances X 23.25..105.17, Z 4.59..113.32, Y −7.93..20.53 — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:469
- Corpus Color values are not all 1: grey multipliers such as 0.508929 exist — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:346
- 0 of 2,181,668 instances have non-finite scale — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:504
- Viewer transform used: world = T(Position)·R(Rotation)·S(Scale)·v; Color multiplies cDiffuseColor — [LEAD (viewer, not engine-traced)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:490
- `rd3d::OptimizeProps` 0x141df4470 groups props whose +0x38 mesh pointer and +0x78 int match, then merges them — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:71
- AdaptTerrainHeight exact rule UNKNOWN (inferred re-sample terrain) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:609
- How per-prop `Colors` palette entry is chosen per instance: UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:610

### GroundObjects (.tmc)

- `.tmc` page `Meshes/map/<cluster>/GroundObjects/None` batch: ID int32 (material-set `<ID>`; terra_01 grass ids 32..39, 41; id 33 = grass_moderate_01.prp), FileName UTF-16 .prp, PositionsXZ float2 per instance (island world X,Z), RotationsY byte per instance, Coverages byte per instance — [LEAD (old doc; verified only against decoded XML and decompiled C# MeshPageReader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/GROUND-OBJECTS.md:56
- Cluster may carry 0..n batches; long arrays stored as repeated attributes that must be concatenated — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/GROUND-OBJECTS.md:49
- Instance count = min(PositionsXZ.Length/8, RotationsY.Length, Coverages.Length) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/GROUND-OBJECTS.md:64
- Yaw `PI * -2 * (clamp(v,0,255)/256)` (GroundObjectYawRadians); transform R_yaw · T(x,0,z); AdaptTerrainHeight forced true; layer Grass (or Effects if .prp effects-only); Coverage passed to grass shader as GroundBytes=(RotationByte, Coverage) — [LEAD — source is decompiled third-party C# (ObjectSceneBuilder/PreviewSceneReader), not Anno1800.exe] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/GROUND-OBJECTS.md:78
- Finest LOD with GroundObjects is used (list.Min()), coarser pages not merged — [LEAD (C# decompile, not exe)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/GROUND-OBJECTS.md:119
- Engine GroundObjects reader: 0x141e0ed00, 0x70-byte records, then 0x141e1fbe0 -> 0x141dea000 per-field codec — [PROVEN per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:359
- moderate_3rdparty06_01: 502 instances over 4 .prp (grass_moderate_01/02/04, grass_reed_moderate_01) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/GROUND-OBJECTS.md:115
- `tmc.xml` schema: FileName String; PositionsXZ Single list; RotationsY Byte list; Coverages Byte list; UsedMaterialBits Int32; Indices Int16 list; Vertices Int16 list — [LEAD (shipped interpreter schema)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:104

### Island gamedata.data managers (audit)

- Empty on every island: AIConstructionManager(/PlannedSettlements), AIUnitManager, ActiveTradeManager, AreaLinks, BlueprintManager, DiscoveryManager, IncidentManager, IslandManager, LoadingPierManager, MessageManager, MilitaryManager, PathManager, SessionCoastManager, SessionFreeAreaProductivityManager, SessionParticipantManager, SessionRandomManager, StreetOverlayManager, VisitorManager — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:454
- AnimalManager: HerdAreas/None{BBox, CellsCount, ConstructionArea, DangerPoints{None packed two int32, size}, RandomPoint packed two int32} (166/301); HerdGrid{bits ≤73,728 B, x, y} — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:473
- AreaIDs: x,y; val two ints per cell (217/301, ≤1,179,648 B); sparse variant SparseEnabled/block{default,mode 0/1/2,values,x,y} (84/301) — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:492
- AreaManagerData/None{ByteCount, Data ≤3,754,440 B} = embedded area-object document (holds StaticPlacements); AreaManager is bookkeeping only — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:520
- CSelectionCursorManager 84/301; CSlotManager/SnapPartner/None int64 ids (2/301) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:535
- CameraSequenceManager (50/301): SequenceCount; Sequence{Name, Length, CamCount, Cam{AllKeyframes/None/None{Interpolation=2, ManualTangentMode=0, TangentIn, TangentOut, Time, Value}, Begin, ID, Length, KeyframeTypeVisibility, Breakable/SameWeightFirstLastTangents 7 B}, Asset{…objectlink, animationStarts}, PreviewAudio{FilePath…}, SequenceAction{Action{ScriptPath, SequenceActionName, TimeTick, ExecuteOnScriptCancel}, ActionType}, CamerasAtTime, SequenceID} — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:549
- CoopPingManager 191/301; GameObjectManager{DynamicObjectGroupCollection/ObjectGroups (54/301), GameObjectLabelMap/None int64 (34/301)} — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:637
- IrrigationManager (156/301): IsInitialized, m_StaticTileGrid sparse{SparseEnabled, block{default,mode,values,x,y}, x, y} — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:665
- ItemSessionManager: AdditionalAreaEffects, AdditionalSessionEffects, AreaBuffs, DynamicRangeSources, ItemMap, ProductItem, SessionBuffs/None/value/id, SetBuffs, SpecialItemRewardsEarned, TrackedPaths — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:688
- MemorizeManager 140/301; MinimapManager 209/301 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:714
- RegrowManager/TreeMap{bits ≤73,728 B, x, y} tree occupancy grid — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:744
- SeasonManager (94/301): CurrentSeason/NextSeason{AddedTime = INT64_MAX}, OverwriteSeasons, SeasonStart/EndTime=0, UsedSeasons — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:754
- SelectionManager/SelectionGroupController/StoredSelections/None/value/id — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:768
- SessionCameraManager/EditorSavedCameraStates/None{Projection{AspectRatio, FOV, FarClip 512/1024/2048, Flags=1, NearClip=0.5}, View{At, Direction, From, Up=(0,1,0)}} — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:780
- SessionCooldownManager{MonumentEventArea, MonumentEventCooldown} 32/301; SessionEconomyManager 180/301 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:805
- SessionSettings: GlobalAmbientName (ambient document stem, PROVEN), HasAirGrid (27/301), PlayableArea (0,0,0,0 on islands), TimeOfDay float (28/301, e.g. 0.375), VegetationPropSetName (240/301) — [PROVEN/MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:837
- SessionSoundManager/AmbientMoodSoundHandler/AmbientMoodGrid/DatasetCountGrid{val/None/counts{None/None, size}, x, y}; EnvironmentHandler — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:848
- SpawnAreaPoints/None{m_AreaPointGrid/None ≤88,268 B, m_AreaRect/None, m_XSize, m_YSize} — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:866
- TerrainManager{HeightMap{Width, Height 129..1537, HeightMap ≤4,724,738 B}, WorldSize packed}: gamedata carries its own height map with the same dimensions as rd3d CoarseHeightMap — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:885
- WaterManager 39/301; WorkforceTransferManager/ParticipantData — [MEASURED/INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:902
- WorldManager: AirBlockerGrid bits (27/301); EnvironmentGrid/EnvironmentGRid{val ≤36,864 B, x, y} 1 value per 4x4 cells; RiverGrid bits (PROVEN); StreetMap{StreetID val/x/y one id per cell, VarMapData and V2_VarMapData sparse{SparseEnabled, block{default/None, mode, values/None/data, x, y}, x, y}, m_QuayReplacementExecuted}; Water bit grid (PROVEN) — [MEASURED/INFERRED/PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:915
- gamedata optional paths: 187 of 297 not on every island (list in source) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-DATA-AUDIT.md:1009
- Island `gamedata.data` reader: FUN_14072f230 (simulation data reader) — [LEAD (identified only)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:56

### Static placements and .cfg objects

- Chain: island .a7m AreaManagerData->StaticPlacements[j] {GUID, Variation, Position, Direction} -> data/config/gamedata/*assets.xml Asset GUID/Variation -> .cfg; MAIN config -> Models/Config MODEL {Materials/Config MATERIAL, FileName .rdm} and PropContainers/Config PROPCONTAINER -> Props/Config PROP {FileName .prp|.cfg, Position.*, Rotation.x/y/z/w, Scale.*} — [LEAD (old doc, from shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:207
- Example island: 1,198 StaticPlacements, 142 resolved .cfg/.prp, 225 MODEL nodes, 5 cutout MODEL nodes, 238 MATERIAL nodes — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:198
- Placement `Direction` -> yaw axis/sign is inferred from one scalar — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:333

### Material id space (MaterialIDs2 / MaterialAlphas2)

- MaterialIDs2: one u32 per 2x2 material block (MaterialIDBlockSize), 6 ids x 5 bits, bits 30-31 unused; 256x256 map -> 128x128 = 16,384 words; MaterialAlphas2: one u32 per texel, 6 x 5-bit alphas — [PROVEN (shipped shader + bytes + 0x141dda9d0)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:205
- Id values are the material set's `<Material><ID>`, compared 1:1; 0..31, none reserved (terra_01 declares id 0 a_hill_12 and 31 m_beach_03) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:85
- In moderate_3rdparty06_01.a7m|rd3d.data (1,334,376 B): MaterialIDs2 at 0x16970 (attr prefix at 0x16968 `00 00 01 00 1c 80 00 00`, length 0x10000), MaterialAlphas2 at 0x26978 (prefix `00 00 04 00 1d 80 00 00`, length 0x40000); same layout in moderate_3rdparty08_01 (1,284,816 B) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:241
- Ids 27/28/29 appear in 9,249/10,108/10,756 blocks but with alpha 0 everywhere (never splatted); 23 alpha-positive ids all declared by terra_01.xml; declared ids 17, 2, 3 also dead; 08_01 dead ids 3,4,5 — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:286
- Earlier "173/301 islands use undeclared ids" verdict is withdrawn (non-spatial join) — [old doc retraction] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:8
- Spatial join rule: weight of block (bx,by) slot s = Σ over 4 texels of `(alphas[(2by+dy)*256+2bx+dx] >> 5s) & 31` (256 = map width on this island) — [LEAD (method)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:371
- Live/declared join verified on 5 islands (colony01_d_06, colony01_m_06, colony03_a01_01, colony03_d_02, moderate_3rdparty06_01); byte-level on 2; other 299 not done — [MEASURED / NOT DONE] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:360
- Material sets: terra_01.xml 37 materials, Type 0 ids 0–21, 23–26, 30, 31 (28), Type 1 ids 32–39, 41; south_america_01.xml 37 materials, Type 0 0–14, 16–21, 23–26, 28–31 (29), Type 1 15, 22, 27, 32–36 — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:168
- Whether the other 18 shipped sets keep all Type 0 ids in 0..31 and ≤32 ground materials — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:416
- moderate_3rdparty06_01 and 08_01 both bind terra_01.xml via absent MaterialSetFileName — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:315

### Values the viewer keeps as-is

- Grid, node size, page size, cluster size, unit scale, min mesh level, tint page size, height border, LOD table, material map, material set, prop grid, placements, water colours, camera and quality settings are read as-is; `Program.CrossCheckReader` cross-checks 8 rd3d header values — [LEAD (viewer)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-OVERWRITES.md:48

### Island bundle file census

- Install census: 442,067 files; 258 island folders; 301 `.a7minfo`; 394 `gamedata.data`, 301 `rd3d.data` members; field census 301/301 bundles, gamedata 297 paths, rd3d 111 paths — [MEASURED (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:12-16
- Island files: `<name>.a7m` (RDA bundle) with members `rd3d.data` (FileDB roots Terrain, PropGrid, WaterInfos, WaterFlow) and `gamedata.data` (root GameSessionManager); `<name>.a7minfo` (`mapinfo.info`); `_gamedata/<name>/meshes/<L>/<x>x<y>.tmc` (775 on moderate_c_01), `normalmaps/<L>/<x>x<y>.ctt` (1,787), `tintmaps/<L>/<x>x<y>.dds` (2,933); no other families inside island folders; no `.a7me`, map image or separate water grid file inside island folders — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:28-44
- `.mem_bnk` 5 files under `data/dlc06/sessions/islands/membnks/` (sound); `.a7t/.a7te/.a7tinfo` 93 each (session templates) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:40-41

### rd3d.data fields

- `Terrain/{GridWidth, GridHeight, UnitScale, NodeSize, NodeSizeWS, PageSize, MinMeshLevel, NodesPerMeshCluster, HeightPageBorderTexels, UsingSplitImageHeightMaps, TintPageSize, TintMapWidth/Height, MaterialMapWidth/Height, MaterialIDBlockSize}` on 300-301 islands — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:55
- `Terrain/MaterialIDs2`, `MaterialAlphas2`, `MaterialSetFileName` (203 islands), `CoarseHeightMap`, `Levels/None/{LevelSizeX/Z, NodeSizeWS, HasMeshArray, MinYArray, MaxYArray}` (300), `TintMapLevels`, `AllNormalMapLevels` (`BaseTextureData`, `Levels/None/Flags` bitmaps), `GritMap2`, `SlushMap`, `TintsMap`, `GritMapWidth/Height`, `ActiveMap` (x,y,bits; x=16..96), `Flags` (values 5/9/10 on 3 islands), `Version`, `Levels/None/Version` — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:56-65
- Legacy per-node form `Terrain/Levels/None/Nodes/None/{HasMesh,MinY,MaxY,l,x,z}` on 1 island only (MinY -8), unparsed — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:66,146
- `PropGrid/FileNames`, `Instances/None/{Index, Position, Rotation, Scale, Color, AdaptTerrainHeight}` on 287 islands, 2,181,668 instances — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:67
- Engine read sites cited: `Terrain/ActiveMap` cf. `.a7minfo ActiveMapGrid` at `0x141dd7101`; `Terrain/Flags` read site `0x141c72bee` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:137,141

### Island gamedata.data managers

- `TerrainManager/HeightMap`, `WorldSize` (301); `SessionSettings/GlobalAmbientName` (301), `VegetationPropSetName` (240), `TimeOfDay` (28), `PlayableArea` (301, all 0,0,0,0), `HasAirGrid` + `WorldManager/AirBlockerGrid` (27); `WorldManager/Water`, `RiverGrid` (301); `StreetMap/{StreetID, VarMapData, V2_VarMapData}` (301/179/121; values on 13/23 islands); `EnvironmentGrid/EnvironmentGRid`; `RegrowManager/TreeMap`; `AreaIDs` (sparse blocks); `IrrigationManager/m_StaticTileGrid` (155); `SessionCameraManager/EditorSavedCameraStates/None/{View/From, Direction, At, Up, Projection/FOV, NearClip, FarClip}` (×10, FOV 0.79279, NearClip 0.5); `CameraSequenceManager` (50); `SeasonManager` (94); `AnimalManager/{HerdGrid, HerdAreas}` (301/166); `SpawnAreaPoints`; `SessionSoundManager/AmbientMoodGrid` — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:70-93
- `AreaManagerData/None/Data` GameObject blob is 2.9-1,206 KB per island — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:23-24

### GameObject fields (moderate_c_01, 6,365 objects; one island sample)

- guid, ID, Position, ObjectFolderID (6,365); Mesh/Orientation (6,365; `0 -0.70710677 -0 -0.70710677` ×1,830); Direction (5,806; 4.712389 ×2,333); Mesh/Scale (526); Variation (1,582); Mesh/DyeColorDetail (6,347; 255 255 255 255); River/{WaterColor, RenderOrder (16), RenderFlags}, BezierPath, CoastLine (22/79/3) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:95-105
- Unread fields: Mesh/DyeColor (64; -1, -1052689, -4144960 packed ARGB int), Mesh/Flags/flags (1 ×6,361, 3 ×3), Mesh/SequenceData/{CurrentSequenceID, IdleSequenceID} (169; 1000 ×83, 3000 ×12, 0 ×73), CurrentSequenceStartTime, Dirty, FeedbackController (5,403; CurrentSequence -1), QuestObject (596), ParticipantID/id (8 ×6,364, 15 ×1), BirdFlock/{AreaExtents 10 2 10, AnimalCount} (21), Herd/AnimalCount (11), RandomMapObject (112), Building, Blocking, Selection, Infolayer, SoundEmitter, AmbientMoodProvider, Pausable, Walking — engine consumers NOT FOUND — [MEASURED / NOT FOUND (consumer)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:106-115,128-149
- Open: locate engine read sites for SequenceData/DyeColor/QuestObject/Flags/ParticipantID before any viewer use — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md:151-155

### Implicit island paths (naming conventions in the exe)

- All templates are UTF-16 in Anno1800.exe; ASCII scans find none — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:7-11
- `/_gamedata/` at `0x145150e20` used by `FUN_141177b00` (LEA 0x141177b54) and `FUN_141dd96a0` (0x141dd9705); `/gamemapimage.png` at `0x145150df8` used by FUN_141177b00 (LEA 0x141177bfa) -> `<island folder>/_gamedata/<island name>/gamemapimage.png` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:15-18
- FUN_141177b00 (0x1a3 bytes): base path from island object `*(param_1+0x40)`, append "/_gamedata/" then "/gamemapimage.png" (length 0x11 = 17 chars) via FUN_1400883d0, FUN_140088a30, FUN_140088700, FUN_140051850, FUN_14004e610, FUN_14004e7f0 — [LEAD (old decomp)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:32-50
- `/meshes/` at `0x145201d60` used by FUN_141ddcd00 (0x141ddcd73) and FUN_141ddc8f0 (0x141ddcf86); `%ls%d/%d%s%d.tmc` at `0x145201d38` used by FUN_141ddc8f0 (0x141ddc98b), FUN_141dde0f0, FUN_141dde370 -> `.../meshes/<level>/<x>x<y>.tmc` (%s filled with `x`) — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:19-20,52-56
- CONTRADICTION: FILE-LOADERS note lists `.tmc` path users as 0x141ddc8f0, 0x141dde030, 0x141dde330; IMPLICIT-LOADS lists FUN_141dde0f0, FUN_141dde370 and corrects that FUN_141ddc8f0 runs on island destroy (releases pages) while the page requester is FUN_141dde030 — [LEAD (old docs disagree)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:20,58-61; ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:45
- Whole-level load rule at `0x141ddcdf7`-`0x141ddce27`: level loaded whole when `(int)(NodeSize·2^L·UnitScale + 0.5) >= 128` (CMP EAX,0x80; 0.5 = 0x3F000000) or last level; otherwise pages stream by camera; moderate_l_01 levels 7/8/9 whole, 0-6 streamed; 136/136 islands: 302 whole-level pages, 948 streamed levels — [LEAD (old doc, "verified on the instructions"; re-check bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:63-68
- `.a7m` -> `.a7minfo` substitution at `0x145150d18`/`0x145150d28` in FUN_1411710e0 (0x141171137/0x141171169), FUN_141188cf0 — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:21
- `mapimage.png`, `activemapimage.png`: no literal in the exe (only `/gamemapimage.png`, one occurrence, one reference); derivation NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:75-82
- Shipped examples: `data/sessions/islands/pool/moderate/moderate_l_01/_gamedata/moderate_l_01/meshes/0/0x0.tmc`, `data/dlc01/sessions/islands/pool/moderate_3rdparty06_01/_gamedata/moderate_3rdparty06_01/gamemapimage.png` — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-IMPLICIT-LOADS-2026-11-24.md:23-30

### Asset visibility (MAINDATA-MAP)

- Engine reads `OnlyVisibleInEditor` (string 0x1452e68f0, loaded 0x1422b2831) and `InitialVisibility` (0x1452e6928, loaded 0x1422b2971) in one function 0x1422b25a0, both via 0x140077d90 with R9 = 0 — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:519-522
- Data: GUID 101476 `S03_Letter1_Spawnpoint` (PositionMarker, QuestObject) with `constraint_dummy.cfg` sets Mesh/InitialVisibility 0 ("invisible on map load", properties-toolone.xml); GUID 1001792 FishShoal (`herd_dolphin.cfg`) empty Mesh, FishShoal template sets Mesh/OnlyVisibleInEditor 1; 15 templates set OnlyVisibleInEditor; properties.xml DefaultValues/Mesh/InitialVisibility = 1; 470 assets set InitialVisibility 0, 73 set OnlyVisibleInEditor 1 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:513-525
- Resolution order asset -> template -> property default -> reader 0 — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:523-524
- `data/graphics/ui/placeholder/` ships 397 files (52 .cfg, 52 .bfg, 52 .ifo, 235 .dds, 6 .rdm) placed via assets.xml (herd_goat.cfg 135 refs, herd_deer.cfg 128, herd_crocodile, herd_bear, herd_gorilla) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:504-510
- Island `<folder>`/`<name>` for implicit loads come from island object +0x40 in the exe; loader uses container folder + file name without .a7m (data-consistent on 136, not traced) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:309-311

### Waterfall emitter placement

- Waterfall emitter world position = object position + R * (ORIENTATION_TRANSFORM offset * scale); offsets up to (0.27, 7.28, 0) in `waterfall_01.cfg`; colony01_c_01 has 230 waterfall objects (GUID 100961) tilting up to 44.6°; every waterfall object within 7.1 m of a river knot (median 1.45 m) — [INFERRED (rotation applied); data MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:541-547
- Waterfall particle streams are `.rdp` (307 files) read by old `Sequence/WaterfallEffect.cs`; engine `.rdp` loader not found by extension — [NOT FOUND (engine loader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:74

### Island reader code defaults (READER-CODE-DEFAULTS)

- Typed FileDB helpers with default arg: int32 0x1400997c0 (r9d, mov edi,r9d 0x1400997d4); int16 0x140099860 (r9w); bool 0x140099a40 (r9b); byte tag1 0x1400999a0 (r9b); float 0x140099ae0 (xmm3); utf-16 string 0x14009da60 (r9 wstring*); vector3 0x14009a690 (r9 3-float*); quaternion 0x140df5ac0 (built-in 0,0,0,1); rgba 0x140df5bf0 (1,1,1,1) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:23
- Read arm: direction byte [rcx+0x40] (0=write); chunk not found (-1) or wrong type tag (int32 tag 4) keeps default (0x1400997dd..0x140099828) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:38
- Writer omits value == default: int32 0x14009982c/0x14009982f; vector3 0x14009adf3..0x14009ae17; string 0x14009db44 -> 0x140054040 (UTF-16 compare) 0x14009db51; float has no omit arm (always written, 0x140099c10/0x140099c17) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:53
- Terrain/Version required ==2 in CTerrainIsland::SerializeBinary 0x141dd6890: writer 2 (0x141dd6baa, written 0x141dd6f5b); absent Terrain chunk -> success empty (0x141dd6b7f); FileDb_SelectChunk 0x14009c350 (0x141dd6b8c); read != 2 -> fail 0x141dd7c2b xor al,al (0x141dd6f79/0x141dd6f7d); 301/301 islands load — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:78
- ReadRd3dHeader 0x141c72510 defaults (offset rel island+0xa4): GridWidth +0x00 0 (0x141c7253a); GridHeight +0x04 0 (0x141c72553); NodeSize +0x08 0 (0x141c72569); UnitScale +0x0c 0.0f (0x141c72589 xorps -> 0x141c72599); MaterialMapWidth +0x10 0 (0x141c72aa7); MaterialMapHeight +0x14 0 (0x141c72abd); MaterialIDBlockSize +0x18 4 (0x141c72ad3 mov r9d,4); TintMapWidth +0x1c (0x141c72aec); TintMapHeight +0x20 (0x141c72b02); GritMapWidth +0x24 (0x141c72b18); GritMapHeight +0x28 (0x141c72b2e); PageSize +0x2c (0x141c72b44); MinMeshLevel +0x34 0 (0x141c72b5a); MaxMeshLevel +0x38 8 (0x141c72b70 mov r9d,8); TintPageSize +0x30 (0x141c72b89); NodesPerMeshCluster +0x3c 0 (0x141c72b9f); UsingSplitImageHeightMaps +0x40 false (0x141c72bb5, bool reader); HeightPageBorderTexels +0x44 0 (0x141c72bcb); Flags +0x4c 0 (0x141c72be1/0x141c72bee); +0x48 never read — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:108
- Consumers: MaterialIDBlockSize 0x141dd7854 div [rdi+0xbc] (MaterialIDs2 size check); MaxMeshLevel 0x141de2253 [rbx+0xdc]; MinMeshLevel 0x141de224d [rbx+0xd8]; NodesPerMeshCluster 0x141de2de1 [r10+0xe0] div 0x141de2e00/0x141de2e13 (also 0x141de2f51/0x141de2f71) — default 0 = divide by zero, must be NOT FOUND; HeightPageBorderTexels 0x141dda521 [r14+0xe8] -> 5th arg of 0x141dd4610 (0x141dd46a1..0x141dd46ac subtract 2x; 0x141dd46b4 test al,3); UnitScale 0x141dd79e5/0x141dda52b [+0xb0], no guard among 155 +0xb0 hits in 0x141dc0000–0x141e40000; UsingSplitImageHeightMaps 0x141de223e cmp [rbx+0xe4] (forced-LOD path); Flags consumer not traced; TintPageSize exe consumer not traced — [PROVEN / UNKNOWN where stated] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:141
- Contradiction: island+0xe4 named UsingSplitImageHeightMaps here (header +0x40) and used as ChunkLevelParams bit4 flag in READER-CBTERRAINNODE — consistent offset, record both names — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:150; READER-CBTERRAINNODE.md:241
- CoarseHeightMap read 0x141dd78b5 call 0x141e13680 into +0x270 (w +0x270, h +0x274, count +0x278, data +0x280); absent -> synthesized: extent 2*trunc(GridWidth*UnitScale)+1 (0x141dd79e5..0x141dd7a04), fill 0x141dd8a00(island,x,z) (samples ±1 via 0x141dd7df0) *256.0 (0x14550de70) trunc -> int16 (0x141dd7ba0..0x141dd7bf6); wrong size -> resize copy min (0x141dd7a2b..0x141dd7afb); present 301/301 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:157
- MinY/MaxY per-node reader FUN_141dde390: int16 default -999 (0xfffffc19, 0x141ddeb25), MinY 0x145201db0 -> node+0x28, MaxY 0x145201da8 -> +0x2a; read arm only (0x141ddec0b): if MinY==-999 read BoxMin/BoxMax (0x1451eca04, 0x14009a690, zero default) and MinY=trunc(BoxMin.y) (0x141ddec8b), MaxY=ceilf(BoxMax.y) (0x14499c1dc ceilf, 0x141ddeca3) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:189
- Block-map strides: TintsMap +0x1f8 8 B (0x141e277d1 and r8d,~7; consumer 0x141dd724d); SlushMap +0x248 8 B (helper 0x141e27330 via 0x141e0e820 -> 0x14f9a0f50; consumer 0x141dd7647); GritMap2 +0x220 16 B (0x141e27b45 shr 4, 0x141e27b32 test al,0xf non-multiple -> empty 0x141e27b36; 0x141e27f80; consumer 0x141dd745f/0x141dd7469); count = w*h (0x141e277f1..0x141e277f6, 0x141e27f9a..0x141e27fa7) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:231
- Fallbacks (read arm, 0x141dd7106): TintsMap absent (+0x200==0) -> read Tints (0x141dd713d call 0x140245120, name 0x1452013ec), expected (TintMapWidth>>2)*(TintMapHeight>>2) (0x141dd7187..0x141dd71a2), mismatch remap 0x141dd71cd–0x141dd72fe; GritMap2 absent (+0x228) -> GritMap (0x141dd73ba, name 0x145201460) widened, 2nd qword zero (0x141dd7550); SlushMap absent (+0x250) -> all-zero map at GritMap2 dims (0x141dd759e..0x141dd768c) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:249
- Short block-map payload not detected (count forced to w*h); resulting behaviour unproven — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:271
- MaterialSetFileName default UTF-16 literal at 0x1451f5710 "data/config/engine/material_sets/terra_01.xml" (0x141dd6ffb lea, 0x140051850 wstring ctor, dest island+0x2b8, 0x141dd7016 name, 0x14009da60); 203/301 present, 98 absent (94 moderate_*, 2 campaign_moderate_*, 2 community_*) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:280
- UnitScale 0.03125 on 301/301 is data only; code default 0.0 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:312
- .a7tinfo MapTemplate/TemplateElement/Element: Locked 1-byte bool default false (0x141177cf7, name 0x14506b5f0, 0x140099a40); Rotation90 1-byte default 4 (0x141177d4d mov r9b,4, name 0x145151158, 0x1400999a0; tag cmp 1 at 0x140099a01/0x140099aa1); corrects READER-ISLAND-XPATHS int32 claim; 4 semantics unknown — [PROVEN / UNKNOWN semantics] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:330
- PropGrid/Instances/None record reader 0x141f366e0, 0x40 bytes: Index default -1 (0x141f366f7, name 0x14510382c); Position zero vec3; Rotation quaternion 0x140df5ac0 default (0,0,0,1) (0x140df5b34..0x140df5b3c); Scale zero vec3; Color 0x140df5bf0 default (1,1,1,1) (0x140df5c6f–0x140df5c83); AdaptTerrainHeight bool false (0x141f3677d name 0x1451ea018); Rotation/Color always written (0x140df5b53/0x140df5c9a); no Flags on prop instance — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:355
- Population: Version 2 301/301; UnitScale 0.03125 301/301; MinMeshLevel 2 300/301 (benchmark fixture absent); MaxMeshLevel absent 0/100 scanned (=> 8); NodesPerMeshCluster 32 301/301; TintPageSize 512; HeightPageBorderTexels 8; CoarseHeightMap 2*world+1; Tints/Grit2/Slush 100/100; AdaptTerrainHeight true 258/301 islands 384,173 records; Rotation90 0..3 on 4/71 templates; prop Scale 287/301 islands 2,181,668 values ~0.83..1.1 — [PROVEN (game data, partial n=100 for name scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:398
- Open: Terrain/Flags consumer; Rotation90=4 semantics; MaxMeshLevel full 301 scan; short payloads; UnitScale=0 guard elsewhere; stored -999 in shipped MinYArray not scanned — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CODE-DEFAULTS.md:459

### gamedata.data vs rd3d.data split (READER-GAMEDATA.md)

- Island gamedata.data (sample gd_moderate_c_01.data, 41,724,553 B) contains GameSessionManager, TerrainManager, WorldManager, SessionSettings, AreaManager, ObjectGroups, GameObjectLabelMap, HeightMap, block; NOT PropGrid, FileNames, Instances, MapTemplate, TemplateElement, ElementCount, Nuggets, Regions, NuggetsMasks, ObjectLabels, TerrainSettings — [PROVEN (shipped bytes, one sample)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:58
- rd3d.data (sample rd3d-moderate.data, 1,334,376 B) contains PropGrid, FileNames, Instances, AdaptTerrainHeight, Position, Rotation, Scale, GridWidth, Levels, TintMapLevels; not GameSessionManager, TerrainManager, ObjectGroups — [PROVEN (shipped bytes, one sample); generalisation INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:61
- Generalisation corroborated by viewer manager census 301 islands (MANAGERS-ALL.csv, 44 managers, none PropGrid/FileNames/Instances) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:67
- 0x141efe40c MOV RAX,[0x145210010] ("PropGrid") in FUN_141efe3b0; only callers rd3d::CSession::ProcessResource (0x141dbe188) and page loader FUN_141dbeeb0 (0x141dbf903) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:77
- Only code ref to literal "rd3d.data" (0x1450763e0) at 0x1411764b6 in FUN_1411763e0, which mounts L"rd3d.data" per island: FUN_1400927b0(path, island+3, L"rd3d.data", 0) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:83

### gamedata.data envelope (READER-GAMEDATA.md)

- FUN_14072f230 is only xref of "gamedata.data" (0x1450dda78, ref 0x14072f29a); builds path <bundle>|gamedata.data ("|" = DAT_145050580 bytes 7c 00 00 00); 0x14072f3fc CALL 0x14009c4b0 rdsdk::CInOutBinary::ReadFromFile; 0x14072f47a CALL 0x140099120 FileDb_ParseFooter; 0x14072f496 CALL 0x14088f4e0 root envelope — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:97
- FUN_14088f4e0 root Serialize: reads "FileVersion" (immediates 0x73726556656c6946 + 0x6e6f69) via 0x14088f79c CALL 0x14009c2d0, type 4 int32; if version<2 whole doc wrapped in "GameManager" chunk (0x145093880; read 0x14088f7d9 CALL 0x140099350, write 0x14088f7ed CALL 0x140098f20); root name from vtable[0x108] (0x14088fc83), body vtable[0xa8] (0x14088fcb1); FileDb_WriteEnd 0x14088fcdd/0x14088fd0c CALL 0x140098ec0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:121
- Root object = *(TLS_app+0x208): FUN_1400ea2a0 returns plVar1[0x41], plVar1=*(TLS+0x1580) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:135
- vtable[0xa8] island root serializer concrete address — [UNKNOWN]; tried: xrefs of "GameSessionManager" (FUN_14072dc00, FUN_14097ae20 script VM, FUN_1402a4d80 factory); vtable at data xref 0x159a92fec stored as 4-byte RVAs, ambiguous — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:138,639

### template serializer chain (MapTemplate) (READER-GAMEDATA.md)

- FUN_14072dc00 called from rdgs::CSessionLoaderJob::Execute (0x1407323f5); builds "GameSessionManager" from 0x145076dc8 (16B)+0x145076dd8 ("er"), size 0x12; write path 0x14072e583 CALL 0x1400b1cc0 intern; read path FNV-1a64 hash + FileDb_SelectChunk 0x14072e4d5; body 0x14072e674 CALL 0x141174580 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:164
- FUN_141174580: FileVersion (0x14117483e CALL 0x14009c2d0), "MapTemplate" 0x1450dda38 (0x141174864 CALL 0x140099350), body 0x14117487d CALL 0x1411748d0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:178
- FUN_1411748d0 MapTemplate body: Size (0x145050510) FUN_1402386c0 @0x14117490b -> obj+0x08; PlayableArea (0x145150d90) FUN_140926dc0 @0x14117491e -> obj+0x60; InitialPlayableArea (0x145150ea8) @0x141174931 -> obj+0x70; RandomlyPlacedThirdParties (0x145150e88) write FUN_14024fc70 @0x141174954, read FUN_14024f820 @0x14117494d (0x141174947 CMP byte [R13+0x40],0) -> obj+0x80; Filename only when (kind-7)&~4==0 i.e. kind in {7,0xb} -> obj+0x10; ElementCount int32 (0x141174c21 CALL 0x14009c2d0, type==4); ElementCount x TemplateElement 0x141175116 CALL 0x141175ac0 (write 0x141175169 CALL 0x1411753f0) -> obj+0x30..0x38 vector; per manager 0x141175196 CALL [RAX+0x30] virtual post-load — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:188
- FUN_141175ac0 one manager: FileDb_SelectChunk 0x141175d96; "TemplateElement" 0x145150ec8; "ElementType" built from immediates (0x6d656c45,0x54746e65,0x657079), 0x141176086 CALL 0x14009c2d0 int32; switch: 0 -> 0x14117619b CALL 0x1411768f0(alloc 0xf8); 1 -> alloc 0x40 vtable PTR_FUN_145152610; 2 -> alloc 0x18 vtable PTR_FUN_145152650; 3 -> 0x1411760f6 CALL 0x141176660(alloc 0x90); 4 -> 0x1411760d8 CALL 0x141179560(alloc 0x90); 0x1411761b2 CALL 0x14118c870 read manager body — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:201

### shipped island gamedata.data shape (READER-GAMEDATA.md)

- gd_moderate_c_01.data tag table at tail (~0x27C9F00..0x27CB288): PlannedSettlements "/" SessionSettings GameSessionManager HeightMap SessionRandomManager AreaManager block VarMapData SessionCoastManager Data; attributes m_XSize id mode bits SparseEnabled ByteCount val x Direction; attribute table end: HeightMap 0x8007 PlayableArea 0x8003 GlobalAmbientName 0x8002 FileVersion 0x8001 — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:239
- Root chunk is GameSessionManager (id 3); children are manager names used directly as tags (TerrainManager, WorldManager, SessionSettings, AreaManagerData, GameObjectManager, ObjectGroups...); no MapTemplate/TemplateElement/ElementCount layer; PlayableArea, GlobalAmbientName, FileVersion are attributes (0x8xxx) — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:251
- Island root serializer walks GameSessionManager/<ManagerName>/...; MapTemplate chain is the template variant of the same family — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:259

### manager type registry (READER-GAMEDATA.md)

- FUN_1402a4d80 switch(u16 type) allocates concrete manager and stores its own tag name in object (puVar8[1]=name ptr, puVar8[2]=length, e.g. "AreaFetchManager",0x10) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:265
- Names embedded in 0x1402a4d80 (lower bound): 0x1450dca50 BlueprintManager, 0x1450dcbc0 CameraSequenceManager, 0x1450df420 MemorizeManager, 0x14507af50 InputManager, 0x1450c9118 ShortcutManager, 0x1450948b0 GamepadActionManager, 0x14507ced8 EnvironmentManager, 0x1450ca4a8 UnlockManager, 0x1450f8500 ParticipantUnlockManager, 0x145075fa0 CSlotManager, 0x145093738 GameFileWatchManager, 0x1450f7248 FullscreenMovieQueueManager, 0x1450f84a0 ParticipantMessageManager, 0x1450c8808 PreloadManager, 0x1450765f8 WeatherManager, 0x1450ca6a8 AreaEconomyDependencyManager, 0x1450cb000 AreaFetchManager, 0x1450cb920 AreaPathManager, 0x1450cb6e0 AreaItemManager, 0x1450cb298 AreaIncidentManager, 0x1450cb728 AreaLogisticManager, 0x1450cb740 AreaNeedUnlockManager, 0x1450f4b48 AreaWideNeedsManager, 0x1450cb758 AreaMoneyManager, 0x1450cbe50 AreaProductDeltaManager, 0x1450cbf10 AreaRailwayManager, 0x1450f4928 AreaResidenceConsumptionManager, 0x1450f4648 AreaRandomManager, 0x1450f4860 AreaSaturationTrackerManager, 0x1450f4ad8 AreaTransporterManager, 0x14507b798 BlacklistManager, 0x14507b168 ActionsManager, 0x14509c240 NewsManager, 0x1450c89e0 RewardsManager, 0x1450ca5e0 WebBrowserManager, 0x1450ddc10 HighlightManager, 0x14509c380 AdManager, 0x1450755f0 SessionParticipantManager, 0x145076048 StreetOverlayManager — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:270

### ObjectGroups (READER-GAMEDATA.md)

- Writer FUN_140c2ae20: 0x140c2ae5b CALL 0x140098f20 write tag "ObjectGroups" (0x14510d928); per entry name via 0x140c2ae8e CALL 0x14009db90(param_1,&DAT_14504cb43,tmp) unnamed string element, body 0x140c2ae9a CALL 0x140c36140 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:305
- Reader FUN_140c35060 (from 0x140c2ae20 when *(param_1+0x40)!=0): 0x140c350b6 CALL 0x1400b1f40 FNV -> id, 0x140c350d6 FileDb_SelectChunk, 0x140c350f1 count = *(uint*)(chunk+0x28)>>1 (name+value pairs), 0x140c3512a CALL 0x14009db90 name; type map<string,ObjectGroup> — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:315
- ObjectGroup body (FUN_140c36140) field list — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:331

### names not present in gamedata (READER-GAMEDATA.md)

- Nuggets: only substrings in exe (NuggetsVertex 0x1451e4be0, CNuggetsAPIImpl 0x1451f6060, "Passed Nuggets API..." 0x145498cb0) and log category "NUGGETS" 0x145094500; 0 in both data samples — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:341
- NUGGETS log category registered at 0x14033f155 CALL 0x140440d90 with SYSTEM, FILESYSTEM, ASSERTS, RENDERER, PATHPLANNER, TEXTENGINE, SOUNDENGINE — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:351
- nu::CNuggetsAPIImpl (doc gives 0x141f6060, NuggetsAPIImpl.cpp) render-engine array container — [LEAD (old doc, unconfirmed); address inconsistent with string 0x1451f6060] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:354
- NuggetsMasks, ObjectLabels, TerrainSettings: 0 hits in exe (ASCII scan of 403,488,768 B initialised blocks and full 430,808,600 B image) and both samples — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:343,654
- Regions literal 0x1452d45e0; FUN_142182ea0 reads FileDb field "Regions" (0x142182ee7 FUN_14008cbc0, 0x142182f02 FUN_140077b40); also FUN_142307040, FUN_14434c660, FUN_1584cf140; owning document — [PROVEN reader / UNKNOWN document] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:357

### PropGrid (rd3d.data) (READER-GAMEDATA.md)

- FUN_141efe3b0 (0x141efe3b0..0x141efed12): FNV-1a64 basis 0xcbf29ce484222325 (0x141efe52a), prime 0x100000001b3 (0x141efe550), bucket=hash&[R14+0x38], tag id *(u16*)(node+0x30), id 0xffffffff -> return 1; read 0x141efe65b CALL FileDb_SelectChunk — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:377
- Body: 0x141efe6e9 FUN_14009ccc0(param_2,"FileNames" 0x1452103d8) tag-exists check; 0x141efe703 FUN_14118d5b0(...,grid+0x18); 0x141efe716 CALL 0x141f1f460 read Instances into grid+0x48; 0x141efe727 ADD [R14+0x238],count (session prop counter); else legacy 0x141efe73b CALL 0x141f2c2a0 read "Props" (0x58 stride) / 0x141efe742 CALL 0x141f2c420 write; 0x141efe770 append PropGrid to session+0x220..+0x230 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:390
- PropGrid object 0x60 B (alloc FUN_1443d5968(0x60) at 0x141efe689/0x141efe68e): +0x00 vector<Prop> legacy stride 0x58; +0x18 vector<string> FileNames stride 0x20; +0x30 third vector UNKNOWN; +0x48 vector<Instance> stride 0x40 — [PROVEN; +0x30 UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:407
- Instances string literal 0x1452103e8 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:625
- FUN_141f1f460 Instances read: 0x141f1f4a3 FNV + SelectChunk; 0x141f1f4db count=[RCX+0x28]; 0x141f1f533 loop FUN_141f346e0 per element; FUN_141f346e0 element tag "" (0x14504cb43) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:434
- Instance element FUN_141f366e0: +0x00 Index int32 default 0xffffffff (literal 0x14510382c); +0x04 Position 3xfloat default 0 (0x145050fa8); +0x10 Rotation quaternion 4xfloat default (0,0,0,1) via FUN_140df5ac0 (0x145102b20); +0x20 Scale 3xfloat default (0,0,0) (0x145127b08; 0x141f36745/0x141f36753); +0x2c Color 4xfloat default (1,1,1,1) via FUN_140df5bf0 hardcoding "Color" (0x140df5c05 LEA 0x14511f2f0); +0x3c AdaptTerrainHeight byte default 0 (0x1451ea018) via FUN_140099a40; +0x3d..3f padding — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:453
- Index written at save by lower-bound binary search over sorted FileNames (0x141efeb04..0x141efeb74, std::string compare 0x140054040); at load copied verbatim, no validation/remap — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:483
- Write path field copies: [RAX+0x30] mesh/asset object, its +0x28 std::string descriptor filename; Position from [RAX+0x40]/[RAX+0x48]; Rotation [RCX+0x4c]; Scale [RCX+0x5c]/[RCX+0x64]; Color [RCX+0x68]; AdaptTerrainHeight [RCX+0x78]&1 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:490
- Prop descriptor reader FUN_141f05280 reads "MeshFileName" (0x145210458, 0x141f0542c FUN_140077c70(param_2,"MeshFileName",desc+0x48)), plus VertexFormat, AlwaysVisible, Indestructible — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:516
- FileNames[i] -> .prp/.brp descriptor -> MeshFileName -> .rdm — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:520
- Legacy Props element FUN_141f367a0: FileName (0x145050f88) std::string +0x00 via 0x14009da60, Position +0x20, Rotation +0x2c (FUN_140df5ac0), Scale +0x3c, Color +0x48 (JMP 0x140df5bf0); total 0x58 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:526
- FileNames encoding UTF-16 confirmed by Rd3d.xml declaring PropGrid/FileNames/None Utf16 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:428

### PropGrid render feed (READER-GAMEDATA.md)

- rd3d::CSession::ProcessResource 0x141dbdec0: 0x141dbe0d1 CALL 0x141dd6890 rd3d::CTerrainIsland::SerializeBinary(*(rbx+0xf8), rbx+0x20); 0x141dbe0f2 CALL 0x141e0dae0 (R8=*(rbx+0x100)); 0x141dbe10b CALL 0x141e0db60 (R8=*(rbx+0x108)); 0x141dbe143 requires [RBX+0x110]; 0x141dbe160 CALL 0x141efce70; gate 0x141dbe174 TEST byte [ [0x1462d7748]+0xe4 ],0x10 -> prop grid skipped when clear; 0x141dbe188 CALL 0x141efe3b0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:547
- Downstream: FUN_141f03c00 creates VB "PropMeshVB" (0x145210448); FUN_141f07da0 owns "cbProp" (0x1452104f8); FUN_141f087a0 culling path "ENABLE_PROP_SHADOW_GPU_CULLING" — [INFERRED (by strings)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:570
- Which function walks this+0x220 for drawing — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:577,651
- gamedata.data chain does not touch renderer — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:579

### population checks (READER-INVENTORY.md)

- 301 .a7minfo bundles; 300 playable islands + fixture data/sessions/_benchmark/islands/benchmark_island/ which omits Terrain/MinMeshLevel and Terrain/Levels/None/HasMeshArray — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:57
- moderate_3rdparty06_01 props: 99 descriptors, 99 .rdm, 1,848 instances, 93,426 unique vertices, 88,873 triangles — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:69
- Island pages 63/63 .ctt, 26/26 .tmc verified; three islands name paths not shipped (RenderOmission placement named-file not shipped) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:56,62

### corrections to earlier rd3d header docs (READER-ISLAND-RULES.md)

- Terrain/Version required and exactly 2; absent -> 0 -> abort: 0x141dd6b68 XOR R13D,R13D; failure arms 0x141dd6ecb/ee3/ef0 MOV R14D,R13D; 0x141dd6f79 CMP R14D,2 / 0x141dd6f7d JNZ 0x141dd7c2b -> XOR AL,AL (contradicts earlier "absent defaults to 2") — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:136
- MaterialIDBlockSize default 4 (0x141c72ad3 MOV R9D,4), not 0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:137
- MaxMeshLevel absent default 8 (0x141c72b70 MOV R9D,8) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:138
- MapSource/SourceMap not an engine field: 0 ASCII and 0 UTF-16 occurrences in image — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:139,223
- LevelSizeX/Z accessor is FUN_140099720 (0x140099780 CMP [rax],4), sites 0x141de1992, 0x141de19a8 (not FUN_1400997c0) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:140

### rd3d.data CTerrainIsland::SerializeBinary 0x141dd6890 (READER-ISLAND-RULES.md)

- Direction [doc+0x40]: 0 write (FileDb_WriteTag "Terrain" 0x141dd6ba5), non-zero read (FileDb_SelectChunk 0x141dd6b8c) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:144
- No schema table: runtime FNV-1a-64 (0x141dd68d1 MOVABS 0xcbf29ce484222325, 0x141dd6a6b 0x100000001b3), bucket hash&doc[0x38] (0x141dd6a94), chain doc[0x20] (0x141dd6a9e), memcmp 0x141dd6ada CALL 0x1443d8d00, 16-bit id node+0x30 (0x141dd6b0c); missing/wrong type -> call-site default except Version — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:147
- Type tags: 1 bool (0x140099aa1), 4 4-byte scalar raw bits (0x140099820, 0x140099bdd), 8 8-byte scalar (0x140099b61), 0x10 16-byte rect (0x140926e18); strings/arrays no assertion — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:153
- ReadRd3dHeader 0x141c72510 base island+0xa4: GridWidth +0x00 (0x141c7254a), GridHeight +0x04 (0x141c72560), NodeSize +0x08 (0x141c72576), UnitScale +0x0c float (0x141c72599), MaterialMapWidth +0x10 (0x141c72ab4), MaterialMapHeight +0x14 (0x141c72aca), MaterialIDBlockSize +0x18 default 4 (0x141c72ae3), TintMapWidth +0x1c (0x141c72af9), TintMapHeight +0x20 (0x141c72b0f), GritMapWidth +0x24 (0x141c72b25), GritMapHeight +0x28 (0x141c72b3b), PageSize +0x2c (0x141c72b51), MinMeshLevel +0x34 (0x141c72b67), MaxMeshLevel +0x38 default 8 (0x141c72b80), TintPageSize +0x30 (0x141c72b96), NodesPerMeshCluster +0x3c (0x141c72bac), UsingSplitImageHeightMaps +0x40 bool (0x141c72bc2), HeightPageBorderTexels +0x44 (0x141c72bd8), Flags +0x4c (0x141c72bee); others default 0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:157
- +0x48 never touched — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:181
- Terrain children: chunk absent tolerated (0x141dd6b7b success, nothing read); Version 0x141dd6ef5 REJECTED if absent; MaterialSetFileName +0x2b8 (0x141dd7020); MaterialIDs2 +0x1c8 (0x141dd7040); MaterialAlphas2 +0x1e0 (0x141dd7056); TintsMap +0x1f8 (0x141dd706f); GritMap2 +0x220 (0x141dd708b); SlushMap +0x248 (0x141dd70eb); ActiveMap +0x298 (0x141dd7101); Tints +0x208 (0x141dd713d); GritMap +0x230 (0x141dd73ba); AllNormalMapLevels +0x4c0 (0x141dd7792); TintMapLevels +0x5a0 (0x141dd77ef); CoarseHeightMap +0x270 (0x141dd78b5); absent -> empty — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:183
- Derived checks: MaterialIDs2 = (MaterialMapWidth/MaterialIDBlockSize)^2, MaterialAlphas2 = MaterialMapWidth^2, CoarseHeightMap = (GridWorld*2+1)^2 — [LEAD (old doc, no address cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:202

### LOD ladder FUN_141de0c00 (READER-ISLAND-RULES.md)

- Level-manager NodeSizeWS (manager+8, 0x141de380e) read before Levels chunk; per level HasMeshArray, MaxYArray, MinYArray read before LevelSizeX/LevelSizeZ/NodeSizeWS (0x141de17b3-0x141de19be); stored sizes must not size arrays — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:207
- Per-node: HasMesh = bit 26 of node+0x2c; MinY/MaxY int16 default -999 (FUN_141dde390) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:210

### .a7minfo (READER-ISLAND-RULES.md)

- Resolver .a7m -> .a7minfo (0x141171137/0x141171169), member mapinfo.info (0x1411711d1), FileDB open 0x14117122b; gates: open failure 0x1411712b8, blob <4 bytes 0x1411712c5, trailer marker -3 (0x140099164) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:215
- No version gate: Version chunk optional, never compared — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:219
- MapSize one 8-byte value (0x14025d4e2 CMP [rax],8), absent -> 0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:220
- .a7minfo absent tolerated by session loader; world becomes 1024x1024 (0x1407328d7 MOV dword [rsp+0x50],0x400 / 0x1407328df) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:221

### registration routes (READER-ISLAND-RULES.md)

- Dispatch by template element Type (0x14118c8aa CALL [rax+0x10]) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:227
- Route 1 explicit: .a7tinfo MapTemplate/TemplateElement/Element/MapFilePath (0x141177d2b); defaults Locked false, Rotation90 4 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:229
- Route 2 template slot with pool: RandomIslandConfig (0x1411771f9) placement + FertilityGuids + RandomizeFertilities + MineSlotMapping — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:231
- Route 3 RandomIsland asset: FilePath + IslandRegion/IslandType/IslandDifficulty/IslandSubRegion (0x1423583e0 ff.), weighted by RandomAssets/SpawnProbability (0x142357b53 ff.); region/type/difficulty filter the pool — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:233
- Route 4 scenario: ScenarioBaseAssetGUID / DeletedBaseAssetGUID (0x142034350) selects base asset — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:236
- Literal RandomIsland (0x1452ae210) not a lookup key: 0 RIP-relative, qword, RVA-dword or FNV refs; route 3 via class/vtable — [PROVEN (scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:240
- Island file named by none of the routes is not selectable — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:243

### load order (READER-ISLAND-RULES.md)

- Template route: .a7tinfo (0x14073282c) -> map generation (0x14072fb11) -> gamedata.data (0x14073020b) -> rd3d.data (0x140730526 -> FUN_1411762d0) -> header/levels/pages (0x141dd6f8d -> 0x141de37e0 -> 0x141dd0700) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:247
- Load route: asset GUID resolve (0x14073284d) -> .a7minfo/mapinfo.info (0x1407328ce) -> world size applied (0x140732902) -> gamedata.data (0x140732960) -> terrain post + island object (0x140732983) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:250
- .a7minfo not read before rd3d.data on template route; first abortable gate rd3d Version (0x141dd6f79) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-RULES.md:254

### rd3d.data XPath catalogue (additions beyond READER-ISLAND-RULES) (READER-ISLAND-XPATHS.md)

- Field types: Terrain/MaterialSetFileName string; MaterialIDs2, MaterialAlphas2 u32[]; TintsMap, GritMap2, SlushMap, GritMap map; ActiveMap, Tints array — [LEAD (old doc, unconfirmed types)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:37
- Terrain/AllNormalMapLevels/Levels/None/{Flags bitmap 0x141dd7792, HasMeshArray bitmap FUN_141de0c00, MinYArray int16[] 0x141de17b3, MaxYArray int16[] 0x141de17c6}; Terrain/TintMapLevels/Levels/None same set (Flags 0x141dd77ef) — [PROVEN (sites cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:46
- Terrain/Levels/None/LevelSizeX 0x141de1992, LevelSizeZ 0x141de19a8, NodeSizeWS 0x141de19be, Nodes records 0x141de0ee0 -> FUN_141dde390 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:54
- Terrain/CoarseHeightMap/width int32 0x141e136ba, /height 0x141e136d7, /map int16[] 0x141e136f7 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:58

### .a7minfo (mapinfo.info) XPaths (READER-ISLAND-XPATHS.md)

- MapSize 8-byte (2xint32), absent 0 -> 1024x1024 (0x14025d4e2; session 0x1407328d7); DefaultSessionGUID int32 0x1411709d1; ActiveMapGrid/x,y,bits 0x141170c8f (absent grid skipped); ActiveMapRect 16-byte rect 0x141170cc8; ObjectMetaInfo/SlotObjects container 0x141170fe4; Version/VersionList/None/FileTypeName string 0x1411921ff; Version/VersionList/None/FileVersion int32 0x14117075e — [PROVEN (sites cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:71

### .a7tinfo XPaths (READER-ISLAND-XPATHS.md)

- FileVersion int32 0x1411745e5; MapTemplate/Size 2xint32 X at +8 Y at +0xc (0x14117b5f1/0x14117b5fa); PlayableArea rect 0x141174901; InitialPlayableArea rect 0x141174914; RandomlyPlacedThirdParties bool 0x14117493d; Filename string 0x14117497f — [PROVEN (sites cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:87
- Contradiction: READER-GAMEDATA cites MapTemplate body accessor call sites 0x14117490b/0x14117491e/0x141174931/0x14117494d for the same fields; this doc cites 0x141174901/0x141174914/0x14117493d — both within FUN_1411748d0 (likely literal-load vs call sites) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:91
- TemplateElement/Element/Type int dispatch 0x14118ca06; Difficulty 0x14118ca22; MapFilePath string 0x141177d2b; Position 2xint32 0x141177cee; Locked bool 0x141177d04; Rotation90 int32 default 4 0x141177d5d; IslandLabel container 0x141177e1d; RandomIslandConfig/FertilityGuids 0x141176e9e, RandomizeFertilities 0x141176eb8, MineSlotMapping 0x141176ed5 — [PROVEN (sites cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:95

### gamedata.data paths the viewer reads (engine sites not located) (READER-ISLAND-XPATHS.md)

- GameSessionManager/TerrainManager/WorldSize (2xint32, second is extent); WorldManager/Water (x,y,bits); WorldManager/RiverGrid (x,y,bits); SessionSettings/GlobalAmbientName; SessionSettings/VegetationPropSetName; AreaManagerData/AreaObjectManager/GameObject/objects (guid, Variation...); DynamicVariation/ConfigFilename — [UNKNOWN (engine site)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-ISLAND-XPATHS.md:106

### rd3d.data blob hand-off (not a field reader) (READER-RD3D-HEADER.md)

- FUN_1411763e0 (0x1411763e0..0x141176658) is blob hand-off: walks *(this+0x30)..*(this+0x38), filters element->vtable[8] in {0,3,4}, casts via FUN_144997054, tests vtable[0x38], fetches member FUN_1400927b0(out, element+0x18, L"rd3d.data", 0) (wide literal, site 0x1411764b6), submits thunk_FUN_14f8ebe50(renderEngine, threadIdx, id, blobPtr, blobSize element[1], *(byte*)(element+0x38), threadId), notifies param_3[7]->vtable[0x10]; reads no header field (corrects ISLAND-READER-CHAIN.md) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:24
- Only CALL of FUN_1411763e0 at 0x141176358 in FUN_1411762d0; only caller of that 0x140730526 in FUN_14072f8c0 (unidentified, not island loader); DATA ref 0x159ae1844 is PE exception-table entry #48,987, not vtable — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:35
- Contradiction with READER-GAMEDATA, which states FUN_1411763e0 "mounts L\"rd3d.data\" per island" with island+3 arg; here element+0x18 and blob hand-off — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:30
- FUN_1400927b0 = fetch member by name — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:455
- Whether thunk_FUN_14f8ebe50 (0x14f8... library region) re-parses rd3d.data — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:452
- FUN_140288470 (second rd3d.data hit) setter: copies string into this+0x90, posts session-create-terrain via FUN_140288620; caller 0x14072f611 in FUN_14072f5c0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:42

### header read chain (READER-RD3D-HEADER.md)

- FUN_141dbeeb0 per-page island loader (0x141dbefac) and FUN_141dbdec0 (0x141dbe0d1) call rd3d::CTerrainIsland::SerializeBinary 0x141dd6890 (5,073 bytes; log literal "rd3d::CTerrainIsland::SerializeBinary", TerrainIsland.cpp:0x1d4) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:82
- SerializeBinary calls: 0x141dd6f8d FUN_141c72510(island+0xa4, doc) settings; 0x141dd6fd0 FUN_141de1aa0(island+0xf8, GridWidth, GridHeight, NodeSize, UnitScale); 0x141dd6fdf FUN_141de37e0(island+0xf8, doc) -> FUN_141e16c00 Levels container -> FUN_141de0c00 per level; 0x141dd7792 FUN_141dd0700(island+0x4c0) AllNormalMapLevels; 0x141dd77ef FUN_141dd0700(island+0x5a0) TintMapLevels; 0x141dd78b5 FUN_141e13680(island+0x270) CoarseHeightMap — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:84
- FUN_141dbeeb0 also loads /normalmaps/, /tintmaps/, .tmc pages — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:99
- Load goes through tree (doc+0x40!=0) branch; only branch storing into CTerrainIsland fields; FileDb parser produces node tree from XML or binary — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:130
- FileDb_WriteTag 0x140098f20 writes 8-byte TLV header at [doc+0x58][doc+0x70]; FUN_1400987a0 writes tag+size; read missing/non-int leaves default (0x1400997d4 MOV EDI,R9D) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:121

### settings block field literals (base island+0xa4) (READER-RD3D-HEADER.md)

- Name literals / LEAs: GridWidth 0x14514c4e8 (0x141c72540); GridHeight 0x14514c4f8 (second copy of string, 0x141c72556); NodeSize 0x1451e99d8 (0x141c7256c); UnitScale 0x1451e9a18 (0x141c7258f, accessor FUN_140099ae0, default XMM3=0 at 0x141c72589); MaterialMapWidth 0x1451e9a00 (0x141c72aaa); MaterialMapHeight 0x1451e9a40 (0x141c72ac0); MaterialIDBlockSize 0x1451e9a28 (0x141c72ad9); TintMapWidth 0x1451e9a68; TintMapHeight 0x1451e9a58; GritMapWidth 0x1451e9a88; GritMapHeight 0x1451e9a78; PageSize 0x1451e9aa8; MinMeshLevel 0x1451e9a98; MaxMeshLevel 0x1451e9ac8; TintPageSize 0x1451e9ab8; NodesPerMeshCluster 0x1451e9af8; UsingSplitImageHeightMaps 0x1451e9ad8 (FUN_140099a40); HeightPageBorderTexels 0x1451e9b28; Flags 0x145050ffc (0x141c72be4; read call 0x141c72bee derived from instruction lengths) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:145
- FUN_140099ae0 read branch also handles type 8 (fixed-point angle) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:175
- NodeSize integer (FUN_141de1aa0 DIV, loaded 0x141dd6fb5); UnitScale float multiplier (0x141dd6fa7 MOVSS [RDI+0xb0]) feeds (float)GridWidth*UnitScale*2+1 coarse map — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:177
- Absolute island offsets: +0xa4 GridWidth, +0xa8 GridHeight, +0xac NodeSize, +0xb0 UnitScale (WorldSize=GridWidth*UnitScale), +0xb4 MaterialMapWidth, +0xb8 MaterialMapHeight, +0xbc MaterialIDBlockSize, +0xc0 TintMapWidth, +0xc4 TintMapHeight, +0xc8 GritMapWidth, +0xcc GritMapHeight, +0xd0 PageSize, +0xd4 TintPageSize, +0xd8 MinMeshLevel (quadtree floor 0x141de224d), +0xdc MaxMeshLevel (ceiling 0x141de2253), +0xe0 NodesPerMeshCluster, +0xe4 UsingSplitImageHeightMaps byte (forces LOD floor 0, 0x141de2240), +0xe8 HeightPageBorderTexels, +0xf0 Flags — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:465
- ReadRd3dHeader called from exactly one site 0x141dd6f8d; same 0x50-byte block copied from render-message 0x84 payload by CreateTerrainIslandPageTextures 0x141dd5f60 (0x141dd5f8d MOVUPS [RCX+0xa4] + five stores through +0xf3) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:467
- Not header fields: +0x44..+0x58, +0x468/+0x46c/+0x470 (filled by CTerrainIsland_SetSubsurfaceFrom 0x141ddb400 at 0x141ddb62e/0x141ddb63f/0x141ddb650 from page data), +0x51c, +0x528, +0x6a8/+0x6b0 (texture objects created in 0x141ddba60 at 0x141ddbbf4/0x141ddbc1f) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:495
- settings+0x48 never touched — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:440

### Levels derivation (FUN_141de1aa0) (READER-RD3D-HEADER.md)

- Levels container literal 0x1451f6bb4, looked up 0x141de384f; FUN_141e16c00 -> FUN_141de0c00; Levels/None/NodeSizeWS LEA 0x141de19b4, LevelSizeX 0x141de1988, LevelSizeZ 0x141de199e — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:187
- nodesX = GridWidth/NodeSize, nodesZ = GridHeight/NodeSize, NodeSizeWS = (float)NodeSize*UnitScale, level count = log2 table (DAT_1451f5790, idx=(x*0x7c4acdd)>>27) +1; per level sizes (v+1)>>1, NodeSizeWS*=2 — [PROVEN code; level count formula floor(log2(max))+2 INFERRED, table not read] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:204
- MinYArray via FUN_141e0f080, MaxYArray FUN_141e0f080, HasMeshArray FUN_1402b66a0 (call addresses not captured here) — [PROVEN (decompile)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:222
- Per-node record FUN_141dde390: HasMesh bool 0x145201da0 (0x141ddeb5a LEA R8,[RBP+0x77], 0x141ddeb5e, 0x141ddeb68 CALL 0x140099a40); BoxMin/BoxMax float4 fallback for MinY/MaxY (corpus 307801/307804) — [PROVEN HasMesh; BoxMin/BoxMax LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:237
- Contradiction: this doc says node+0x2c bits 11-21 = "Y" and IndexCount/VertexCount gate "bit 26 clear"; READER-NODE-TREE says bits 11-21 = z and IndexCount/VertexCount present only when HasMesh (TEST 0x4000000/JNZ) — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:244,250

### Terrain children (name literals) (READER-RD3D-HEADER.md)

- Terrain 0x145075338 (LEA 0x141dd6b9b); Version 0x145050318 (0x141dd6be9); MaterialSetFileName UTF-16 0x1452013d8 (FileDb_ReadStringField 0x141dd7020); MaterialIDs2 0x1452013c8 (FUN_1400978b0); MaterialAlphas2 0x1452013b8 (FUN_1400978b0); TintsMap 2-D (w,h,count,data) 0x1452013a8 (FUN_141e0e820); GritMap2 0x145201418 (FUN_140099350 -> FUN_141e27820); SlushMap 0x145201408 (FUN_141e0e820); ActiveMap 0x1452013f8 (FUN_1402b66a0); Tints 0x1452013ec (FUN_140245120, local -> +0x208); GritMap 0x145201460 (FUN_141e0e820, local -> +0x230); AllNormalMapLevels 0x145201448 (select 0x141dd7764, write 0x141dd7779); TintMapLevels 0x145201438 (0x141dd77c5); CoarseHeightMap 2-D uint16 0x145201428 (select 0x141dd7887, write 0x141dd789c) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:264
- Version gate: 0x141dd6f73 CMP [RSI+0x40],0 / JZ skip on write; 0x141dd6baa MOV R14D,2 seed (write only), read overwrites 0x141dd6ef5 MOV R14D,[RAX+8]; failure -> 0 -> return false 0x141dd7c2b XOR AL,AL — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:281
- Derived: MaterialIDs2 count (MaterialMapWidth[this+0xb4]/MaterialIDBlockSize[this+0xbc])^2 via FUN_140096ac0(this+0x1c8,..); MaterialAlphas2 MaterialMapWidth^2 (this+0x1e0); CoarseHeightMap dims (int)(GridWidth*UnitScale)*2+1 x (int)(GridHeight*UnitScale)*2+1 stored this+0x270/+0x274; coarse sample round(Height*DAT_14550de70) at x*DAT_14550d700 — [PROVEN (decompile corpus 317972-318085)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:309

### rd3d.xml island document (from our own cached export, corroboration only)

- Content fields: GritMapWidth 256, GritMapHeight 256, PageSize 512, MinMeshLevel 2, TintPageSize 512, NodesPerMeshCluster 32, UsingSplitImageHeightMaps True, HeightPageBorderTexels 8, NodeSizeWS 1, Levels (8×None), MaterialIDs2, MaterialAlphas2, TintsMap 128² 4×int16, GritMap2 64² 4×int16, SlushMap 64² 4×int16, ActiveMap 16×16 bits, AllNormalMapLevels, TintMapLevels, CoarseHeightMap 257² int16, WaterInfos 64² 2×int16 (`-1 0` open water), WaterFlow 64² 2×int16 (direction + magnitude, e.g. `-31355 255`), PropGrid {FileNames ~120 .prp, Instances ~1,900} (island moderate_3rdparty06_01) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/APPDATA-FINDINGS.md:44-86
- `Terrain/MaterialSetFileName` present in 203 of 301 islands; 98 fall back to `terra_01.xml` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/APPDATA-FINDINGS.md:87-91
- `Deltas`, `Downsampled`, `QuantBits`, `ScaleFactor` belong to binary .ctt pages, not rd3d.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/T/APPDATA-FINDINGS.md:92-94
- Island page paths `pages/normalmaps/<level>/<x>x<y>.ctt` (e.g. colony01_m_06, colony03_a01_01, colony01_d_06, colony03_d_02) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/HEIGHT-PAGE-PROOF.md:24,121-135

### Sessions (render side)

- CSessionManager = manager id 7, 0x30 bytes, vtable 0x145207358, DAT_1462bc740; layout +0x08 current, +0x10 previous, +0x18..+0x28 vector<CSession*>; CreateSession 0x141e96c20 (alloc 0x118, CSession vtable 0x1451fa4e0, std::string "CSession" at +0x08, type int at +0x40, Init 0x141dbd4b0, log SessionManager.cpp:0xa9); ReleaseSession 0x141e96f80 (logs 0xa9/0xba/0xbf, FUN_141e97340, dtor 0x141dbd990) — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:36-37, 540-582
- CSession owns: +0x48 wstring name; +0x68/+0x70 0x188 terrain layers A(height)/B(tint/grit/slush) via 0x141d10490; +0x78 0x78 water/flow; +0x80 CSessionTerrain (created by ProcessSessionCreateTerrain/LoadIsland); +0x88 0x2d8 scene (0x141efcba0); +0x90 0x68 cluster/streaming; +0x98 0x138 terrain pages (0x141dc49e0); +0xa0 0x40 island list; +0xa8 0xc8 visibility; +0xb0 0x50 probe grid ("CSessionProbeGrid" lock); +0xb8 0x78 lights/decals; +0xc0 0xa0 props; +0xc8 back-pointer; reverse destroy; removed from DAT_1462bc770+0x30/+0x40/+0x50 lists via 0x141e82730 — [PROVEN (old doc) offsets; roles INFERRED] — src: Old docs/.../RD3D-SESSION.md:584-607
- CSession::LoadIsland 0x141dbeb20 allocs 0x118 island object vtable 0x1451fa770; DoFinalizeLoading 0x141dbf970; ProcessResource 0x141dbdec0; per-frame session upload FUN_141db3080(session,0) from BeginFrame — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:120-122, 623-626
- ProcessSessionCreate logs RenderInterface.cpp:0x4905 then RegisterSession(iface,type,s,0xc,0) — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:612-615
- Session type enum has no strings; plain int at CSession+0x40 — [NOT FOUND] — src: Old docs/.../RD3D-SESSION.md:628-629, 1140
- CSessionManager vtable slots 3 and 8 (0x141e96940 / 0x141e96be0) not functions — [NOT FOUND] — src: Old docs/.../RD3D-SESSION.md:1145

### Island data serializer tags (src T/RD3D-TERRAIN.md)

- CTerrainIsland::SerializeBinary 0x141dd6890 (5073 b) top-level tags: Terrain, Version, MaterialSetFileName, MaterialIDs2, MaterialAlphas2, TintsMap, GritMap2, SlushMap, ActiveMap, Tints, GritMap, AllNormalMapLevels, TintMapLevels, CoarseHeightMap; Downsampled/Deltas written by nested CHeightPage/ByteMap serializers; CoarseHeightMap field offsets NOT FOUND — [LEAD (old doc, unconfirmed) / NOT FOUND offsets] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:839-850,900-903
- WaterInfos and WaterFlow tags exist only in FUN_141dbeeb0 (island data resource serializer, Session.cpp, log tag rd3d::CSession::ProcessResource; calls SerializeBinary at 0x141dbefac); not read by terrain renderer (64x64 x2 int16 grid); consumer NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:837-850,897-899
- CTerrainMeshClusterTree::Serialize tags NodeSizeWS, Levels; per-island map tags Tints, GritMap, TintsMap, GritMap2, SlushMap, ActiveMap — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:76,822-823

### Scene capture over river islands (SequenceCore --scene-capture)

- 114/114 river islands captured (regions data 67, dlc06 16, dlc12 13, scenario03 8, dlc03 4, dlc01 2, scenario02 2, eoy21 1, scenario04 1); 2,474 splines (536 River, 271 CoastLine, 4 Lake, 1,663 GameObject with no water child); 24,482 knots, 0 malformed; 72,367 placements; 3,105 visual + 1,646 audio waterfalls on river islands (4,765 whole install); 2,677 repeated GUIDs; 296 water splines without WaterColor (21 rivers) — [LEAD (old doc, unconfirmed)] game data — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:21
- A GUID is the owning object; spline = (guid, sub-path index): GUID 1001608 owns 5 rivers, 1003910 owns 3 coastlines — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:39
- placement -> asset -> config: guid 100961 -> waterfall [VisualObject] -> data/graphics/effects/water/waterfall_02_bttm.cfg (variation 2 selects entry 2/4); configFilename null on all 184 placements of test island -> link only via assets.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:40
- Spline knots carry p, in(i), out(o), w (river widths e.g. 1.80/2.62/10.0/8.16, absent on coastlines) plus path 3-D Minimum/Maximum; river knots also carry u0 (e.g. 1 2.8995419 1) — meaning UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:41
- Placement Mesh child repeats Scale and Orientation beside Flags and SequenceData — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:42
- Water grids: WaterInfos 192x192 (4 B/cell), WaterFlow 192x192, WorldWater/RiverGrid 384x384 (0.125 B/cell) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:44
- BezierPath subtree holds only BezierPath/Path/BezierCurve/Minimum/Maximum/TangentScale/p/i/o — no closure attribute in the document — [NOT PRESENT] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:61
- Waterfall .rdp particle streams have no reader — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:64
- 196 distinct node names across 40 scenes (ID, ParticipantID, ObjectFolderID, Mesh, Conditions, QuestIDs, AmbientMoodProvider, ...) — uninterpreted — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:66
- Census over 135 scenes / 74,772 placements: ParticipantID 100%, Mesh 76.4%, ObjectFolderID 69.1% (191 distinct folders), AmbientMoodProvider 19.5%; Conditions/QuestIDs deeper — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:70
- objectFolderId equals ObjectFolderID on 51,659/51,659 placements; hierarchy unused by any consumer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:80
- 2 river sub-paths with no knots: moderate_l_03 GUID 1001608 empty bbox written as +/-FLT_MAX (min>max); moderate_l_03_river_01 real bbox but no BezierCurve knots -> treat as absent geometry — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:101
- Transform shapes: orientation mandatory; (dir,ori,scale) 32,147, (dir,ori) 29,089, (ori) 9,686, (ori,scale) 1,988 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:106
- Height-page dump: *255, >>8 = engine csSynthesize R8_UNORM/uint16 high-byte encoding — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:118
- Earlier mismatch: scene water data reported 0 waterfalls, renderer 21 on same island; after asset resolution both 21 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/scene/SCENE-CAPTURE-2026-11-12.md:46

### Document name catalog vs embedded schemas

- Catalog (document dictionaries, NAMES.csv) vs schema tag/attr counts: .ctt 4/5 tags 0 missing; island gamedata.data 110 catalog tags vs 102 schema, 60 missing tags, 20 missing attrs; island rd3d.data 20/20, 1 missing tag (Nodes), 5 missing attrs (HasMesh, MaxY, MinY, l, z); island/session info 16/8, 9 missing tags, 14 missing attrs; .tmc 3/4 0 missing; session gamedata.data 102/102, 61 missing tags, 31 missing attrs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/testings/NAMES-COVERAGE.md:11
- Missing island gamedata tags include AIConstructionManager, AIUnitManager, AreaManager, BlueprintManager, CSlotManager, DiscoveryManager, GameObjectManager, IslandManager, PathManager, SessionCoastManager, StreetOverlayManager, WaterManager, CurrentSeason/NextSeason/UsedSeasons, AllKeyframes, SequenceAction, etc.; attrs ActionCount, ActionType, FOV, Interpolation, ManualTangentMode, TangentIn/Out, Time, TimeTick, objectlink... — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/testings/NAMES-COVERAGE.md:24
- Missing island/session info tags: Config, Difficulty, Element, MapTemplate, MineSlotMapping, RandomIslandConfig, RandomlyPlacedThirdParties, TemplateElement, Type; attrs ElementCount, ElementType, FertilityGuids, InitialPlayableArea, IsEnlargedTemplate, IslandLabel, Locked, MapFilePath, PlayableArea, RandomizeFertilities, Rotation90, Size, SourceLayerGridName, SourceLayerGridUUID — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/testings/NAMES-COVERAGE.md:36
- Session gamedata additionally: Constraint, FogOfWarGrid, SequenceConstraint tags; attrs AssetCreationGUIDOverride, ConstraintCount/Type, EditorSessionGUID, FarClipPlane, GUID, HasFogOfWarGrid, NorthAmbientName, SouthAmbientName, ScriptContent, Target, variation — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/testings/NAMES-COVERAGE.md:42

### All-island population facts

- 300 playable islands + data/sessions/_benchmark fixture (301 .a7minfo); benchmark_island lacks Terrain/MinMeshLevel and Terrain/Levels/None/HasMeshArray — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:3
- Island folders ship tintmaps/<level>/*.dds, meshes/<level>/*.tmc, normalmaps/<level>/*.ctt; 301/301 ship tint and mesh pages; tint ladders 111 islands 0-5, 105 0-3, 54 0-4, 28 0-2, 3 0-6; all ship level 0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:59
- World WS sizes and counts: 64 (28, level-0 tint atlas 2048^2), 128 (105, 4096), 192 (41, 6144), 256 (13, 8192), 320 (81, 10240), 384 (29, 12288), 768 (3, 24576 > D3D12 16384 limit) -> 32 tint texels per WS — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:67
- Empty shipped mesh pages: moderate_dst_04/05/06 and colony03_a01_01/03/04 level-2 .tmc with 1,024 chunk nodes, 0 carrying data (moderate_dst_04 meshes/2/0x1.tmc 21,622 B, max index -1); filled page moderate_3rdparty06_01 meshes/2/0x0.tmc 828,347 B, max index 88, stride 16 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:113
- Nested <Files><ConfigType>FILE boat configs must be followed (moderate_c_01 121 of 127 meshes otherwise); DynamicVariation/ConfigFilename is a direct cfg source — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:90
- campaign_moderate_player01_01 declares no VegetationPropSetName (SessionSettings only GlobalAmbientName, PlayableArea) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:104
- Stale cModelDiffTex in construction_site_01.cfg (world_fair_02_diff.psd under buildings/public/world_fair, not in index; shipped at data/graphics/campaign/buildings/tunnel/maps/world_fair_02_diff_0.dds) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:122

### Island document status (gap ledger)

- Island root serializer vtable[0xa8] of *(TLS_app+0x208) MISSING; per-manager serializer table missing, known TreeMap 0x1408d37ef, HerdAreas 0x1409260ef — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:69
- .a7minfo MapSize decode disagreement; ObjectMetaInfo/SlotObjects, ActiveMapGrid/bits, SourceLayerGrid* undecoded; ActiveMapRect smaller than map on 252/301 — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:75
- Legacy PropGrid/Props (0x58) and Levels/None/Nodes readers: 0/1 shipped users; .a7t session HeightMap consumer missing — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:85
- Bezier point fields default 0 and not written when equal (FUN_141fb5480); Min/Max recomputed (FUN_141fb5d50) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:78

### Island sections not read by the viewer loader (exe owners)

- Method: data-name -> exe index (readers/data/ANNO1800-DATA-EXE-INDEX.tsv), call sites mapped to owning function via .pdata (tools/annore/island_section_matrix.py); tables research/anno1800/old-docs/audit/data/ANNO1800-ISLAND-SECTION-MATRIX-2026-11-26.tsv (408 paths), ANNO1800-ISLAND-PATHS-{GAMEDATA,RD3D}-2026-11-26.tsv — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:5
- AnimalManager/HerdAreas, HerdGrid (301 islands): exe 0x140867fb0, 0x1409063a0, 0x140868cf0; per-area BBox, CellsCount, RandomPoint, DangerPoints — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:16
- IrrigationManager/m_StaticTileGrid (155): 0x1408a5390, 0x140909330; 320x320 sparse grid — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:17
- RegrowManager/TreeMap (301): 0x1408d2f30; WorldManager/StreetMap: 0x1402b6720, 0x14095b0a0; WorldManager/EnvironmentGrid, RiverGrid, Water: 0x14095dc70, 0x1402922e0; SpawnAreaPoints: 0x141fc36d0; SeasonManager / SessionSettings/TimeOfDay (94/28): 0x1408d6a40, 0x1423ebf30 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:18
- 198 other unnamed paths = gameplay managers without visual output — [INFERRED] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:25
- SessionCameraManager carries 10 EditorSavedCameraStates (View+Projection); AreaIDs; SessionSoundManager — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:135
- Placement outcome on 10 third-party islands: 21,133 placements: 19,029 drawable, 390 feedback, 1,713 not drawable (650 AudioSpots OnlyVisibleInEditor 1, 456 LIGHT-only incl. lantern_02 empty PROPCONTAINER, 221 DECAL-only, 73 PARTICLE-only, PositionMarker 53/River 20/Coastline 12/BezierPath 4/Lake 1 editor objects, Flock 38/Herd 6 spawn markers, 6 InitialVisibility 0, 4 no graphic) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:121
- Full asset census (user source XML): 96,102 assets, 988 templates, 910 property sections, 19,463 field paths, 30,596 data/ references; visual sections: FeedbackController (3,309), DayNightReaction (510), VisualEffectWhenActive (262), Skin/Object/Skins (1,100), Season/SeasonPool, AnimalBase (AnimalCFGs, AutoSpawn_Regions, UnitCountMin/Max, ScaleDeviationFactorMin/Max), Herd, AnimalFlock, AnimalSessionDescription (Herds/HerdDensity), Mesh/MeshPlacement (936: OnTerrain, OnTerrainSlope, OnWater, OnWaterSlope) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:195

### Placement transforms

- Placement transform = S(Mesh/Scale)·R(Mesh/Orientation)·T(Position); <Prop> overrides position, rotation, scale, colour — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:15
- Hex float payloads are little-endian (`0000803F` = 1.0f); big-endian decode gave garbage on 626 placements of moderate_3rdparty06_01; 487 placements lack scale there — [INFERRED] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:15 (csv research/anno1800/old-docs/audit/SCALE-CROSSREF-2026-11-07.csv)
- Row-vector composition R_part * R_placement — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:16
- PropGrid instances: Scale*Quaternion*Translation from PropGrid/Instances/None/{Position,Rotation,Scale}; 103 prop files, 2,350 instances on moderate_3rdparty06_01 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:17
- .tmc GroundObjects concatenate repeated attributes; 502 instances on that island; coverage byte is not a transform and no reader of it was found (grass shader Coverage is SV_Coverage) — [NOT FOUND] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:18,36
- <Prop><Color> overrides <Mesh><DyeColorDetail>; absent = (1,1,1,1) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:23
- Flowers: five flowers_*.prp; prop_sets.xml palette via CPropSet::Load 0x141e03c50; consumers of ThresholdMin/Probability not found — [NOT FOUND] — src: Old docs/anno1800/audit/ISSUES-AND-FIXES.md:34
- Island shared-asset refs merged into ANNO1800-07-ISLAND-DOCUMENTS.md — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ISLAND-REFS-2026-11-07.md:5

### rd3d (terrain document)

- `rd3d.xml`/`rd3d.data` `<Terrain>` version 2 for `moderate_l_01` (21 attributes): GridWidth/Height 12288, NodeSize 32, UnitScale 0.03125, MaterialMapWidth/Height 768, MaterialIDBlockSize 2, TintMapWidth/Height 1536, GritMapWidth/Height 768, PageSize 512, MinMeshLevel 2, TintPageSize 512, NodesPerMeshCluster 32, UsingSplitImageHeightMaps True, HeightPageBorderTexels 8, NodeSizeWS 1 — [PROVEN (game data, one island)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:665-672; Old docs/anno1800/audit/RDA-DATA-12-22.md:583
- `Levels` has 10 entries: LevelSizeX/Z 384, 192, 96, 48, 24, 12, 6, 3, 2, 1 and NodeSizeWS 1…512, each with `MinYArray`/`MaxYArray`/`HasMeshArray` — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:670-672; Old docs/anno1800/audit/RDA-DATA-12-22.md:583
- Payloads:
  - `MaterialIDs2` (bit-packed uint32 per cell, 589,824 B) and `MaterialAlphas2` (uint32 per cell, 2,359,296 B)
  - `TintsMap` 384×384; `TintMapLevels` (Flags masks at 24, 12, 6, 3, 2, 1 + 384×384 `BaseTextureData`)
  - `GritMap2` 192×192×4; `SlushMap` 192×192×4
  - `AllNormalMapLevels` (6 levels)
  - `CoarseHeightMap` 769×769 int16 (1,182,722 B)
  - `ActiveMap` 48×48 bits
  - `WaterInfos` / `WaterFlow` 192×192×4 each
  - `PropGrid` (71 `FileNames` + 17,213 `Instances`)
  - [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:673-677; Old docs/anno1800/audit/RDA-DATA-12-22.md:583,1199-1207
- `Terrain/MaterialSetFileName` in `rd3d.data` names the island's material set (`data/config/engine/material_sets/south_america_01.xml` for colony01 islands). It is NOT present in the `rd3d.xml` export (0 occurrences in the moderate_l_01 dump). The viewer reads it at `IslandSceneLoader.cs:164` — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:1319-1324; Old docs/anno1800/audit/RDA-DATA-23-33.md:515-523
- Size classes (GridWidth, world size, MaterialMapWidth, TintMapWidth where given) — [PROVEN (values); ratios INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:1209-1222; Old docs/anno1800/audit/RDA-DATA-23-33.md:513-529
  - 12,288 (ws 384, MatMap 768): moderate_l_01, ggj_l_01
  - 10,240 (ws 320, MatMap 640, TintMap 1,280): colony01_m_05, colony02_3rdparty10_01, scenario02_l_01, colony01_l_01, scenario03_l_04
  - 24,576 (ws 768, MatMap 1,536, TintMap 3,072): colony03_a03_01, colony01_c_01
  - NodeSize, UnitScale, MaterialIDBlockSize, PageSize, MinMeshLevel, NodesPerMeshCluster, UsingSplitImageHeightMaps and HeightPageBorderTexels are identical in all probes
  - `MaterialMapWidth = GridWidth/16` and `TintMapWidth = GridWidth/8` hold in all probes (an arithmetic cross-check only, not an input)
- `UnitScale` = 0.03125 on all 301 islands. ws classes 64, 128, 192, 256, 320, 384, 768 hold 28/105/41/13/82/29/3 islands — [PROVEN (game data census)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:96-117; Old docs/anno1800/audit/islands/moderate_3rdparty06_01.md:46-62
- Old note: L0/L1 pages ship as placeholders while L2 is filled, and `MinMeshLevel = 2` is where that comes from — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:694-696

### gamedata / a7minfo / a7t

- `gamedata.xml` (FileVersion 8):
  - `GameSessionManager/SessionSettings`:
    - `GlobalAmbientName`: Moderate_01 for moderate_l_01; `south_america_caribic_01` for colony01
    - `PlayableArea`: `0 0 384 384`
    - `VegetationPropSetName`: Moderate; Colony for colony01; None for benchmark
  - `TerrainManager/WorldSize 384 384` and `HeightMap` 769×769
  - `SessionCameraManager/EditorSavedCameraStates`
  - `AreaManagerData → AreaObjectManager → ObjectGroupFilterCollection + ObjectGroupCollection/ObjectGroups` (GUID lists)
  - [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:679-687; Old docs/anno1800/audit/RDA-DATA-23-33.md:531-533
- `GlobalAmbientName` resolves to `data/config/engine/ambientsettings/local/<name>.xml`. `VegetationPropSetName` resolves to `prop_sets/prop_sets.xml` (`PropSets/GroundTypes`: All, None, Grass, Bushes, …) — [INFERRED (name match)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:685-687,1281-1285; Old docs/anno1800/audit/RDA-DATA-23-33.md:152-154
- `.a7minfo` (FileDB v1) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:689-692; Old docs/anno1800/audit/RDA-DATA-23-33.md:140-146
  - tags: `ActiveMapGrid`, `ObjectMetaInfo`, `SlotObjects`, `value`, `Version`, `VersionList`, `MapSource`
  - attributes: `MapSize`, `x`, `y`, `bits`, `ActiveMapRect`, `id`, `ObjectId`, `ObjectGuid`, `Position`, `FileTypeName`, `FileVersion`, `SourceMap`
  - colony01_l_01 also has `Regions`, `Nuggets`, `NuggetsMasks`, `TerrainSettings`, `ObjectGroups`, `CameraSequences`, `ObjectLabels`, `SessionSettings`, `EditorFile`; ActiveMapGrid {40, 40, 320}; 9 VersionList pairs; 65 slot objects; `SourceMap` points to the `.a7me`
- `.a7tinfo` (FileDB v1, moderate_ll_01) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:598-604
  - tags: `MapTemplate`, `RandomlyPlacedThirdParties`, `TemplateElement`, `Element`, `Difficulty`, `Config`, `Type`
  - attributes: `Size` (8 B), `PlayableArea` (16 B), `ElementCount` (4 B), `ElementType` (4 B), `Position` (8 B), `id` (2 B)
  - tree: MapTemplate → TemplateElement[ElementType] → Element[Position, Size] → Difficulty/Config → Type[id]
- `.a7te`: `<AnnoEditorLevel>` FileVersion 3, Dimensions 2048×2048, ChunkSize 64×64, then the `Chunks/Column/Chunk` grid. `.a7t` is a Resource File V2.2 bundle (`--doc` rejects it). There are 93 live `.a7t`, plus dlc12 `*_dlc12enlarged.a7t` variants. Island placement lives in the maps; island content lives in the `.a7m` — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:605-609; Old docs/anno1800/audit/RDA-DATA-23-33.md:535-542

### Prop / placement scale (data audit, 301 islands)

- Sources: `rd3d.data` `PropGrid/Instances/None/Scale` (3×f32 per instance); `gamedata.data` `AreaObjectManager/*/objects/*/Mesh/Scale` or `Prop/Scale`; mesh extent from `.rdm` `meta+0x1C`/`meta+0x28` — [PROVEN (game data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:29-36
- Population — [PROVEN (data census)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:38-117
  - prop instances: 2,181,668 on 287 islands
  - 14 islands carry none: colony03_d_02/04/06/07/09/10/11/12/14/15, scenario02_blocker_01, colony01_dggj_03/05/07
  - placement objects: 93,195, of which 45,813 ship a scale
  - prop scale range −0.1360…36.3979, mean 1.0915
  - 96.83 % of prop and 84.9 % of placement scale components lie in [0.5, 2.0]
  - 0 islands have all props at unit scale; 280/287 have a scale outside [0.5, 2.0]
  - r(prop mean, ws) = 0.1016; r(placement mean, ws) = −0.0441
- Verdict: there is no missing global scale factor. The scale is a per-instance variation around 1, applied to WS-space bounds. The same prop has the same absolute height on every island size (`underwater_plant_02.prp` mean height 0.59–0.72 WS at every ws) — [PROVEN (data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:119-141
- `.rdm` bounds are already in WS: `tree_city_cypress_01_lod0` spans (−0.2078, −0.0515, −0.2048)…(0.2078, 1.0273, 0.2048) — [PROVEN] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:135-138
- Most frequent props (islands; mesh extent) — [PROVEN (data)] — src: Old docs/anno1800/audit/islands/moderate_3rdparty06_01.md:349-566
  - underwater_plant_02: 253 islands; 1.526×0.710×1.378
  - underwater_plant_01: 199; 0.632×1.142×0.532
  - bush_jungle_01_large: 115; 2.049×0.444×2.394
  - rock_jungle_17: 115; uses `rock_moderate17_lod0.rdm`, 8.154×6.298×4.223
  - rock_jungle_19: 115; 3.685×4.883×2.756
  - most frequent scales on plant_02: 1/1/1 on 4,391 instances, 0.8 on 2,144
- Gamedata placement scale values: 1/1/1 on 41 islands, 0.5 on 30, 1.5 on 14, plus 21,148 further distinct values. The CSV referenced is `SCALE-CROSSREF-2026-11-07.csv` (research/anno1800/old-docs/audit) — [PROVEN] — src: Old docs/anno1800/audit/islands/moderate_3rdparty06_01.md:591-621
- Scale distribution (prop components / placement components): <0.5 182,138 (2.78 %) / 10,778 (7.84 %); 0.5-0.9 1,557,968 (23.80 %) / 46,947 (34.16 %); 0.9-1.1 1,854,153 (28.33 %) / 37,327 (27.16 %); 1.1-2 2,925,535 (44.70 %) / 32,405 (23.58 %); 2-4 24,246 (0.37 %) / 7,657 (5.57 %); >=4 964 (0.01 %) / 2,325 (1.69 %). 6,545,004 prop and 137,439 placement components; 0 unparsable placement scales — [PROVEN (data census)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:42-60
- Extremes: `colony01_l_04`, `colony01_l_04_river_01`, `colony01_l_06`, `colony01_l_06_river_01`, `scenario03_l_04` reach 36.3979 (320 WS); `colony02_m_02` reaches -0.1360 (a mirrored instance); the low end runs to 0.0010 (`scenario02_l_01`, `scenario02_s_01`). On `moderate_l_01` 17,103 of 17,213 instances have a distinct scale triple — [PROVEN (data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:64-71
- Per ws class (islands / prop instances / min / max / prop mean / placement mean): 64: 28 / 2,259 / 0.2750 / 6.136 / 1.0850 / 1.2755; 128: 105 / 62,097 / -0.1238 / 11.990 / 1.0105 / 1.2097; 192: 41 / 105,161 / 0.0013 / 11.990 / 0.9954 / 1.2107; 256: 13 / 19,633 / 0.0188 / 12.458 / 0.9611 / 1.1045; 320: 82 / 1,223,795 / -0.1360 / 36.398 / 1.0797 / 1.0290; 384: 29 / 544,694 / 0.0098 / 11.990 / 1.1334 / 1.0632; 768: 3 / 224,029 / 0.0694 / 19.540 / 1.1336 / 1.5304. No 2x/4x/8x step — [PROVEN (data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:88-98
- `underwater_plant_02.prp` (mesh `plant_underwater_moderate_02_lod0.rdm`): 133,396 instances, 58,430 distinct scale triples; world height range 0.014-4.893 WS (58,412 distinct, max/min 344x); per-prop world height varies 69x to 3,580x by instance. `plant_01` 83,038 instances, mean height 0.98-1.21 WS; `bush_jungle_01_large` 0.20-0.62 WS; `rock_jungle_17` 4.06-17.8 WS at every ws class — [PROVEN (data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:106-126
- 40 islands carry no placement with a shipped scale (mostly decorative, 0-22 objects); their placement scale min/max are NOT FOUND, not 0. Mesh extents come from `.rdm` `meta+0x1C`/`+0x28` only (vertices not decoded) — [PROVEN (data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:176-193
- Benchmark fixture `benchmark_island`: ws 320, 13,547 instances, scales 0.171–4.194 — [PROVEN] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:23-26

### Island / session load functions (log-string names)

- rd3d::CTerrainIsland::SerializeBinary = 0x141dd6890 (terrain-island header reader), size 5,075 B, 2 direct callers, 39 callees; independently matched to ANNO1800-07-ISLAND-DOCUMENTS — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:379-389; ENGINE-TREE.md:14-15,3392
- rd3d::CSession DoFinalizeLoading 0x141dbf970, LoadIsland 0x141dbeb20, ProcessResource 0x141dbdec0; CSessionManager CreateSession 0x141e96c20, ReleaseSession 0x141e96f80; CSessionTerrain::CreateVegetateMask 0x141dcd7b0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3296-3299,3318-3320,3384
- rdgs::CSessionLoaderJob: Execute 0x140731c40, FinishLoading 0x140731270, InitAfterLoadComplete 0x140731470, LoadTemplate 0x14072f8c0, PrepareLoading 0x140730950 (shared), PublishSession 0x14072cb60, StartLoading 0x14072d3b0, StartSession 0x140731980; CGameSessionLoader::LoadGameSessionInternal 0x140725470 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:2456-2464,3165
- rdgs::CGameSessionManager: StartSession 0x140893120, CloseCurrentSession 0x140895010, CreateInitialKontor 0x140891830, GetRegionGUID 0x140894470, SpawnStartShips 0x140891d70, LeaveSession 0x140894a90 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:2420-2428
- rdgs::CMapGenerator (16): CreateRandomMap 0x14117ba20, CreateRandomMapInternal 0x14117a9b0, AddIsland 0x1411806f0, AddDecorationIsland 0x141186070, DistributeIslands 0x14117c6f0, DistributeExplicitIslands 0x14117d9c0, DistributeRandomIslands 0x14117e400, DistributeThirdPartyIslands 0x14117ebd0, DistributeDecorationIslands 0x141184700/0x141184b70, DistributeAdditionalDecorationIslands 0x141184ff0, DistributeFertilitiesV2 0x141181550, DistributeMineSlotsV2 0x141182390, ApplyMineSlotSetToIsland 0x141182f00/0x14118cd50, GetMatchingIsland 0x14117f590, GetRandom 0x1411804a0, GetRandomTemplate 0x141179dc0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:2253-2269
- rdgs::CAreaLoader CreateAreaContext 0x140aff650/0x140ffcf90, InitArea 0x140b00330; CWorldManager BuildStreets 0x140294990, BuildTrees 0x140298f60, RemoveTreesPermanent 0x14026c340/0x140294220/0x140d06a00/0x1413a9f90; CStreetMap AddToDirtyListLogic 0x140c63310, BuildCursor 0x140c5fc00, UpdateVariationMap 0x140c61a20; CGameObjectMapSerializer::LoadBinaryAdd 0x140ca5040; CGUIDVariation GetFilenames 0x140ca8960, LoadFcFile 0x140ca74f0/0x140ca7ed0/0x140ca9150; CHarborMap Add/RemoveHarbourObjects 0x1414328c0/0x141432c70; CSessionContext::GetRegionGUID 0x1402a8240; CSessionRandomManager::Init 0x140266950; CAreaObjectManager::GetNewObjectID 0x1407ba130; CPropertyMesh::SetQuaternion 0x1410af140 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:2866-3243 (rows at 2891-2894,2878-2880,2866-2869,3284-3286,3034-3037,3040-3042,3362-3363,3328,3206-3207)
- rdgs::CActionSetWeather::OnExecute 0x14153e2c0 (weather change entry from triggers) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3084-3085

### Island file set (reference tool Anno1800IslandEditorPreview.exe, decompiled .pyc; tool behaviour, not engine)

- Reference tool island object = othergames.island1800.Island1800 via A7mViewer.__init__ -> Files(GameFiles(tree)) -> _view -> Island1800 (editor__a7mviewer.dis.txt:267-283, 371-375) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:24
- `.a7m` is an RDA archive; tool reads all members into {path: bytes} (full decompress) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:83
- `gamedata.data` and `rd3d.data` are FileDB members inside the .a7m; `.a7minfo` is a sibling file `<folder><name>.a7minfo`; island map images live under `<folder>_gamedata/<name>/` (e.g. materialmaps/0/matid.dds, 117) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:110
- FileDB version: 3 or 2 by magic at end of document, else 1 (formats__filedb.dis.txt:732-779) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:118
- Root paths: gamedata `GameSessionManager`, rd3d `Terrain` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:107
- `.a7minfo` `ActiveMapRect` = '<4i' x0,z0,x1,z1; fallback (0,0,size,size); tool size classes Small 192 / Medium 272 / Large 384 world units (tool constants) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:213

### Objects

- Objects: gamedata `AreaManagerData` children `#1` -> `Data` (nested FileDB) -> `AreaObjectManager/<group>/objects` or `<group>/objects`, groups GameObject, EditorObject, NaturePreset, Prop; objects without `Position` skipped — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:597
- Object fields: `guid` u32; `Position` <3f world units; `Mesh/Orientation` <4f quaternion (x,y,z,w); `Mesh/Scale` single <f; `DynamicVariation/ConfigFilename` UTF-16LE path (.cfg/.prp) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:619
- Tool maps GUID to model via assets.xml `<GUID>` -> `<Filename>…(cfg|prp)` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:647
- gamedata splines: River polyline with widths, Lake polygon, CoastLine polyline (tool draws them) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/ANNO1800-PREVIEW-DECOMPILED.md:526

### Island bundle and documents (reference tool PREVIEW-ISLAND-DATA audit; tool code facts, no 1800 rd3d measured)

- Per-island siblings under `<folder>_gamedata/<stem>/`: materialmaps/0/*.dds (117), normalmaps/<lvl>/*.ctt, meshes/<lvl>/*.tmc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:104
- Tool `Files.read`: mod file overrides whole path, no merge — tool rule — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:108
- FileDB: "only structural difference between v2 and v3 is that v3 pads attributes to 8" (this doc) CONTRADICTS PREVIEW-FORMATS.md (v2 and v3 both pad 8; v3 adds '<II' {0,nodes+1} before trailer) — record both — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:158
- `gamedata WorldManager/Water` bit grid: set bit = LAND (tool check_coast_area counts ~land & AreaIDs==AREA_ISLAND as water); AREA_ISLAND = 8193 — tag-name semantics INFERRED — [INFERRED] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:880
- Old viewer schema has WorldManager/Water/bits (Anno1800Island.GameData.xml:106-108) but no C# consumer — viewer state — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:1079
- Splines: gamedata AreaManagerData -> Data -> AreaObjectManager/EditorObject/objects; object has child tag River|Lake|CoastLine; knots `BezierPath/Path/BezierCurve` children with `p` (3 x float32) and optional `w` (width float) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:924
- Objects: stored Position.y is already the height; tool does no terrain snapping; all four groups read, no dedup; tool EDITABLE = GameObject, EditorObject — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:826
- `.a7minfo` ActiveMapRect = (minX, minZ, maxX, maxZ) world units, '<4i' — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-ISLAND-DATA.md:330

### Island documents

- Island gamedata.data name table B (24 attrs): From, FileVersion, GlobalAmbientName, Height, mode, PlayableArea, WorldSize, VegetationPropSetName; table A 72 names incl GameSessionManager(2), SessionSettings(3), View(9), Projection(10), VarMapData(22), RegrowManager(29), HerdGrid(50), ItemMap(56) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2266-2269,2307
- Two islands' gamedata (moderate_l_01 8,447 lines, campaign_colony01_prologue 5,244) contain no 'underwater' entries — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1398-1400
- GameSessionManager/WorldManager/Water mask 1 bit per 1 m cell, bit 1 = land, RiverGrid beside it — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1685-1689

### Grass occupancy grid

- 0x141f02fa0 reads bit grid: +0x1b8 u32 word pointer, +0x1a8 width, +0x1ac height, +0x1b0 stride in u32 words; bit = (word[y*stride + x>>5] >> (x&31)) & 1; set = occupied, out of range = free; keep candidate when free/total >= 0.33 (comiss at 141F03659) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:586-620
- Writer of +0x1b8 not found by displacement scan (only 0x14000142B stack store); .xtext refs 0x145b4a998/0x145b4aa18 are unwind/EH-adjacent data, not dispatch — [NOT FOUND] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:622-643

### Reference tool island reading (leads)

- island1800.pyc: 1800 .a7m = 117's island format one generation earlier; DEFAULT_MATERIAL_SET data/config/engine/material_sets/terra_01.xml; OBJECT_GROUPS GameObject/EditorObject/NaturePreset/Prop; SIZE_CLASSES Small 192, Medium 272, Large 384; material maps from rd3d.data (u32 per MaterialIDBlockSize² block of ids, u32 per texel alphas; coverage six 5-bit slots /31; weights slot 5->0 alpha-over); 2 texels/WS unmeasured — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:334,391,654-662
- islandgrid.pyc HEIGHT_UNITS=4.0, AREA_ISLAND=8193, AREA_NONE=1; FileDB bit/sparse grids — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:264
- islandview.Files resolves mod folder first then game archives; reference opens .rda by path, no file.db database — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:393,663-667
- installs.pyc anno1800: generation 7, Bin/Win64/Anno1800.exe, island dir data/, suffix .a7m, editor a7m — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:106-111
- Tool execution path launcher -> workbench.run -> MainWindow.open -> App._open_other -> A7mViewer -> Island1800 -> islandview.IslandView -> EditSession -> IslandView3D -> desktoprender.Renderer (FINE_MAX=512, CACHE_FORMAT b'3') — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:54-133
- Open: REPO_ROOT off-by-one, 5 missing modules (gameviewers, island2070edit, roadeditor, desktoproads, islandmod), App.wants semantics, _assets cache format — [UNKNOWN] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:507-530,636-680

### Island population

- 301 .a7m islands with distinct ASCII stems. World sizes: 64 (28), 128 (105), 192 (41), 256 (13), 320 (82), 384 (29), 768 (3) — [PROVEN (data census)] — src: Old docs/audit/ALL-ISLAND-RENDER-2026-11-08.md:19-21,53-63
- benchmark_island.a7m omits Terrain/MinMeshLevel and Terrain/Levels/None/HasMeshArray — [PROVEN (data)] — src: Old docs/audit/ISLAND-AUDIT-2026-11-08.md:21-24
- Placements: 65,497 with a mesh and 27,698 without. Groups are the two folders after data/graphics, e.g. props/terrain_props 18,281 (64 islands), terrain_cutout_sphere.cfg 245, watercutout_plane.cfg 16. CSV: research/anno1800/old-docs/audit/PLACEMENT-SCAN-2026-11-08.csv — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/PLACEMENT-SCAN-2026-11-08.md:19,329-409
- Spline identity is (guid, sub-path). Closure/interpolation: UNKNOWN (BezierPath has no such attribute) — [UNKNOWN] — src: Old docs/audit/INDEX.md:42
- BezierPath point: p/i/o/u0 vec3 at +0x00/+0x0C/+0x18/+0x30, d at +0x24 (8 B), w at +0x2C (4 B), stride 0x3C. The "w at +0x24" claim is NOT FOUND — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:218-230
- Reader audit CSV: research/anno1800/old-docs/audit/ISLAND-AUDIT-2026-11-08.csv — [LEAD] — src: Old docs/audit/ISLAND-AUDIT-2026-11-08.md:26

### Placement / prop data

- `Mesh/OnlyVisibleInEditor = 1` resolves as non-graphic (`properties-toolone.xml`). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:78
- Terrain DECAL nodes are drawn from the shipped mesh rule (`Decals`, `DecalGrid`, `Opacity`). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:78
- `.prp` material flags `ShadowAlphaRef`, `TerrainMaterial`, `TerrainRepetition`, `NormalSkirtHeight`, `UseTerrainGrit`, `AdaptToTerrainNormal`, `UseTerrainTint`, and DoubleSided are lost when the `.prp` is reached through a `PROPCONTAINER` placement (viewer defect). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:197-203
- Prop material gates `NORMAL_ENABLED`, `METALLIC_TEX_ENABLED`, `cModelNormalTex`, Glow/Emissive/GlossinessFactor. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:139-145
- Lighting time of day comes from shipped `FixDayTime` + `GameDaytimeToRendererDaytimeMapInfo` (old `ANNO1800-CBPERFRAME-FILL.md` §8d). Islands resolve through `RandomIsland` (with `ScenarioBaseAssetGUID` inheritance) or the session map + `MapTemplate`; the rest keep `<Time>`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:102
- 301 shipped Anno 1800 islands. The `data/sessions/_benchmark/...` fixture has no Terrain fields. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/CLEAN-CODE-AUDIT-2026-11-15.md:20,518

### rd3d header reader (migrated from the former docs/anno1800/world/ island map)
- `CTerrainIsland_ReadRd3dHeader 0x141c72510` (457 instr), one caller `0x141dd6f8d` in SerializeBinary: GridWidth +0x00 (`0x141c72540`), GridHeight +0x04 (`0x141c72556`), NodeSize +0x08 (`0x141c7256c`), UnitScale +0x0c (`0x141c7258f`), GritMapWidth/Height +0x24/+0x28 (`0x141c72b1b`/`b31`), PageSize +0x2c (`0x141c72b47`), TintPageSize +0x30 (`0x141c72b8c`), MinMeshLevel +0x34 (`0x141c72b5d`), MaxMeshLevel +0x38 (`0x141c72b76`), NodesPerMeshCluster +0x3c (`0x141c72ba2`), HeightPageBorderTexels/Flags/material/tint dims in same block — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2924-2938
- Copy header +0x34/+0x38 → island +0xd8/+0xdc INFERRED; `stores 0x141dd6890` writes +0xf8, +0x1f8..+0x268, +0x78/+0x90 only (negative); next: refs 0x141c72510 (O8) — [INFERRED / NOT FOUND] — src: Old docs/anno1800/engine/PERFORMANCE.md:2940-2943, :3098
- F21: `0x141dd6890` called a reader in several docs but READER-NODE-TREE classifies it DIRECTION-POLYMORPHIC (reaches FileDb_ReadStringField and FileDb_WriteTag) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:477-482; Old docs/anno1800/engine/PERFORMANCE.md:1489
- MinMeshLevel/MaxMeshLevel shipped per island; 301/301 islands read by island audit — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:967-973
- Old index: code defaults MaterialIDBlockSize 4, MaxMeshLevel 8, Terrain/Version reject, MinY/MaxY −999, CoarseHeightMap regeneration, block widths 4/8/4, MaterialSetFileName default terra_01.xml (98/301 absent), UnitScale 301/301 data, NodesPerMeshCluster 0 fatal; a7minfo ActiveMapRect order x0,y0,x1,y1, 252/301 smaller than map — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:167, :201, :210

### Island document reference graph (shipped data census)
- rd3d.data fields naming files: Terrain/MaterialSetFileName (material set .xml), PropGrid/FileNames/None (.prp/.brp); implicit map images activemapimage.png, gamemapimage_0.dds, mapimage_0.dds, mapimage*.png; in-document rasters MaterialIDs2, MaterialAlphas2, GritMap2, TintsMap, CoarseHeightMap, Levels/*/HasMeshArray — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:38-43
- gamedata.data: GameSessionManager/SessionSettings/GlobalAmbientName (ambient .xml), .../VegetationPropSetName (prop_sets.xml entry, 240 islands), AreaObjectManager/*/objects/*/DynamicVariation/ConfigFilename (.cfg/.prp), objects guid+Variation → assets.xml → .cfg/.prp — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:45-52
- assets.xml: 8,088 nested Asset elements inside 1,601 of 104,190 records (e.g. ConstructionAI/UnlockReferenceAssets/Item/Asset, ThirdParty/DecoBuildings/Item/Asset); a nested Asset is a reference not a definition; GUID 112659 kontor_main_arctic_01 → kontor_colony03_01.cfg (39 meshes) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:54-66
- Material set .xml: Material/FileName, Diffuse/Height/Spec/NormalFileName (`<stem>_N.dds`), ObjectFileName (.prp/.xml), GritDiffuseTexture, CliffDiffuseTexture, CliffNormalTexture; Slush{Diffuse,Normal,Height}Texture + SubSurfaceTexture declared by 101 sets (336 decls), no consumer found in viewer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:70-76, :223, :299-301
- Ambient .xml: GlobalName, LUTTexturePath (177/301 have it), DiffuseCubePath0/1/2, SpecularCubePath0/1/2, SkyBoxPath, CloudBoxDensePath, SkyBoxPathNight — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:80-85, :156-157
- .prp: MeshFileName (.rdm), cModelDiffTex/cPropDiffuseTex, cPropTerrainDiffuseTex/cPropTerrainNormalTex, cModelNormalTex/cPropNormalTex, cModelMetallicTex (gated METALLIC_TEX_ENABLED); model normal packing xy normal, b glow, a gloss (NORMAL_ENABLED=1) **[Job 187, confirmed 2026-12-29 for 1800 (`model_materials.fxh:74`; `model_common.fxh:428-438`); same packing in 117 (`model_common.fxm:84`; `model_common.fxh:810-818`; `functions.fxh:2372-2379`); see "Job 187".]** — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:89-95, :269-273
- .cfg: MODEL/FileName (.rdm), PROP/FILE FileName (.prp/.cfg), MATERIAL cModelDiffTex/NormalTex/MetallicTex, CLOTH/FileName, Animations/FileName, Decals/*, Lights/*; .tmc Meshes/map/None/GroundObjects/None/FileName (.prp) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:98-111
- Unconsumed shipped fields: cfg Animations FileName 21,448; cSeparateAOTex 17,373 (DISABLE_SEPARATE_AO_TEXTURE); prp cPropNormalTex 16,413; cHeightMap 7,701 (model_materials.fxh:17 parallax); cWindRippleTex 7,661 (ENABLE_MODEL_WIND_RIPPLES); Decals 11 fields 17,790 (3,467 DetailTemplateFileName); Clothes 3,247; cNightGlowMap 815 (DISABLE_NIGHT_GLOW); cModelSpecOcclusionTex 1,024 dead key; cPropArcticSpecTex/cPropTerrainArcticSpecTex 567 (ARCTIC_SHADING_ENABLED); cPropTintTex 364; cDyeMask 84; Lights LightTexture 1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:206-224, :280-293
- Decal config shape: MAIN → Decals/Config ConfigType DECAL, own Materials (diffuse/normal/height), Type=Terrain-Baked, DetailTemplateFileName .prp (e.g. data/dlc03/graphics/landscape/terrain/decals/arctic_ground/arctic_ground_01.cfg) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:286-291
- `CPropSet::Load 0x141e03c50` (prop_sets palette reader) not implemented in viewer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:294-297
- Census: 301 islands, 206,274 distinct references, 205,972 resolved, 302 unresolved; 105 field/extension pairs; per-kind counts (e.g. rd3d.propfile 15,927, placement.mesh 22,414, prop.resource 65,795/279 unresolved, materialset.texture 33,037, tmc.groundobject 725) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:11-13, :131-154
- Unresolved shipped refs: 279 prop .psd/.jpg source paths (flower_earth_diff.psd 255, palmtree.psd 8, prop_atlas_2k_diff 9, …); 12 data/graphics/ui/placeholder/fishshoal *.cfg, 6 missing fortress_square_01_02_lod0.rdm, 3 dev/test placeholders; 2 test_data DynamicVariation configs; ggj_l_01 mining_01_coal_heap_big.cfg names test_data/graphics/dummy texture — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:163-181; Old docs/anno1800/engine/PERFORMANCE.md:2647-2648


### Island document reader addresses (recheck batches 09, 26, 33)

- Code-default compare instructions: `0x14009983f`; vector3 `0x14009ae17 je 0x14009ae27`; string `0x14009db4f`/`0x14009db51 je 0x14009db72` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:528-530
- Terrain lookup fallbacks: not found `0x141dd6ec6`/`0x141dd6ec9`; wrong type `0x141dd6eeb`/`0x141dd6eee`; also `0x141dd6ed3`, `0x141dd6f83` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:538,4831
- "GameSessionManager" name build `0x14072e241`, NUL at `0x14072e24f` (size 0x12) — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:153-154
- Bundle path build: `0x14072f2da CALL 0x14004e7f0`, `0x14072f2ec LEA RDX,[0x145050580]` ("|"), `0x14072f2f7 CALL 0x14004e610` (append), `0x14072f306`, `0x14072f333` (strlen), `0x14072f343` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:122-124
- TemplateElement name LEA `0x141175da5 LEA RDX,[0x145150ec8]` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:173
- .a7tinfo Locked `0x141177cfa`; Rotation90 `0x141177d53` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:634-635
- Rotation default identity `0x140df5b36` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:643
- Terrain grid feature-bit branch `0x141dbe17d`/`0x141dbe181` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:304
- Tag hash probe `0x141efe575`; descriptor `0x141efea94`; index copy `0x141efeb6d` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:244,285,288
- `0x141f346ee` in FUN_141f346e0 — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:270
- PropGrid instance reader field addresses: `0x141f36700`, Position `0x141f36705`/`0x141f36709..0x141f36729`, Rotation `0x141f3672e`, Scale `0x141f36741`/`0x141f36765`, Color `0x141f36771`, AdaptTerrainHeight `0x141f36776`/`0x141f3677a` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:277-281,640-642
- PropGrid instance copy: Position +0x20 `0x141f367f5`/`0x141f367fe`/`0x141f36808`; `0x141f3680d`/`0x141f36811`/`0x141f3681b` Rotation +0x2c; Scale +0x3c `0x141f36831`/`0x141f3683a`/`0x141f36844`; `0x141f36849` — PROVEN — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:296-297
- Audit-table refs `0x141177b00`, `0x141c72ab9`, `0x141f03c00`, `0x141f07da0` — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/ANNO1800-07-ISLAND-DOCUMENTS.md:4825,4832,4835
- 0x000140288620: func_0x000140288620(param_1, tls, 0x400);            // parse + hand to renderer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-SEQUENCE-ISLANDS.md:190
- 0x000141c59f70: func_0x000141c59f70(ri, handle, -1, &full, 0, 0, x); // thunk → 0x14F8EBE50 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-SEQUENCE-ISLANDS.md:193
- 0x000141c5a060: func_0x000141c5a060(ri, handle, x);                  // thunk → 0x14F8ED6A0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-SEQUENCE-ISLANDS.md:194
- Gamedata Instances element 0x141f366e0 field-store instructions: 0x141f36705 LEA R8,[RBX+0x04] (Position, default 0,0,0, FUN_14009a690), 0x141f3672e [RBX+0x10] (Rotation, default (0,0,0,1), FUN_140df5ac0), 0x141f36741 [RBX+0x20] (Scale), 0x141f36771 Color via FUN_140df5bf0 (hardcoded "Color" LEA at 0x140df5c05), 0x141f36776 [RBX+0x3c] AdaptTerrainHeight bool R9D=0 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:457
- Element wrapper 0x141f346e0: 0x141f346ee LEA RDX,[0x14504cb43] = empty tag name (anonymous array element) — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:446
- Legacy pre-FileNames prop record 0x141f367a0: 0x141f367f5 Position +0x20 (0x141f36808 CALL 0x14009a690), 0x141f3680d Rotation +0x2c (0x140df5ac0), 0x141f36831 Scale +0x3c, 0x141f36849 Color +0x48 (0x10 B, JMP 0x140df5bf0 at 0x141f3685a); total 0x58 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:534
- PropGrid read call site in rd3d::CSession::ProcessResource: 0x141dbe17d LEA RDX,[RBX+0x20] (resource FileDb) / 0x141dbe181 MOV RCX,[RBX+0x110] (prop-grid container) before CALL 0x141efe3b0 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:559
- PropGrid reader 0x141efe575 map probe then *(ushort*)(node+0x30)=tag id; 0x141efea94 null skip; 0x141efeb6d SUB/SAR 5 (0x20-byte element count) — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:384
- TemplateElement write tag at 0x141175da5 LEA "TemplateElement" (0x145150ec8) / 0x141175daf CALL 0x140098f20 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:205

## Ordinary building footprints on Moderate islands, Anno 1800

files (Codex desktop, Astra, Extra High), confirmed 2027-01-01. **PROVEN**
for the area test in the installed executable and two dense island files.
`rust/files/src/build_area_1800.rs` supplies the area part of the automatic
preview check. The material score in `land_place.rs` chooses scenery and
cannot establish construction permission. Rock colour and slope are not
inputs to the area test.

1. Read `gamedata.data` in the selected a7m, then
   `GameSessionManager/AreaIDs`. Find the loader by `1800 text AreaIDs`.
   At `0x14088f452..476` the session manager passes +0x50. Inside that,
   `0x140afc752..772` passes +0xa8 to the AreaIDs reader at `0x140b53720`.
   It calls the SparseEnabled reader at `0x140b5374c`. Its dense route
   `0x140b6c58e..5c0` loads the rectangle and calls `0x140b5b410` to
   place the little-endian 16-bit values into pages. Dense `val` index is
   `z * x_dimension + x`, one word per metre tile. Each page contains
   either a single default or an array indexed by
   `16 * (z % 16) + x % 16`. The sparse branch at `0x140b6c569` calls
   a different reader. Neither sample used it. Unsupported layouts, missing
   fields, duplicate fields and wrong lengths give errors.
2. In the placement checks, `0x140b1cdd3` calls the area test
   `0x140b1d970`. It uses the rotated footprint at object-info +0x90
   (mask transform call at `0x140b1dfbb`). For the rectangle loop,
   `0x140b1e0e0..163` reads the session's map at +0xf8, page table +0x108.
   Outside gives zero. Page index is `(z / 16) * pages_per_row + x / 16`
   with integer division. At `0x140b1e1cd` (`66 85 C9 74 AE F6 C1`),
   the first ID must be nonzero, have `(id & 63) != 0` and be unsigned
   >= 8192. The loop reloads the bound at `0x140b1e249` after `FF C3 BA`.
   Both operands are read from the program. Subsequent IDs must equal
   the **entire** selected ID (`0x140b1e17b`, `66 3B C8`), not just the
   low bits. `Areas::same` needs the actual occupied tiles in island space.
   The game then requires an area object (`0x140b1e29c..a8`), with further
   conditions including ownership. The reader does not simulate that state.
3. Independent count in the installed `moderate_l_08` and `moderate_l_11`
   a7m packages, confirmed by `installed_area_maps`. Numbers are tiles,
   before terrain, river, object or street checks.

| Map | Side | ID 0 | ID 1 | ID 8193 | Passing in [96,160) × [93,157) |
|---|---:|---:|---:|---:|---:|
| moderate_l_08 | 320 | 42,999 | 25,331 | 34,070 | 2,757 |
| moderate_l_11 | 384 | 89,234 | 23,868 | 34,354 | 3,899 |

The 128 m square starting at [64,61] on l_08 includes 3,453 ID 1 cells,
3,450 of which exceed MinimumStreetHeight. Thus height alone would admit
thousands of cells that fail the area test. No universal mountain material
or slope cutoff follows. **UNKNOWN** for other layouts, post-load session
remapping, and road tool exceptions. Do not treat this as validation of a
coastal, mine-slot or harbour placement.

## Mountain mines in two Moderate island packages, Anno 1800

files (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
PROVEN in the installed files below. This inventory concerns the unoccupied authored sites.
No session seed or occupied save was supplied. The viewer has no grounds here for picking
the nearest cave, inventing a cliff or turning every random deposit into coal.

1. **Region and site list.** The Moderate pool carries both `moderate_l_08` and
   `moderate_l_11`. For each basename N read `data/sessions/islands/pool/moderate/N/N.a7minfo`,
   `ObjectMetaInfo/SlotObjects`. Each pair of anonymous nodes is a key (`value/id`, u16)
   and a list of `ObjectId` (u64), `ObjectGuid` (u32) and `Position` (xyz, three f32).
   The keys here are 1 (random), 3 (mountain) and 15 (cave). The first includes clay
   and oil too. It does not identify an ore.
2. **Instance records.** Inside sibling `N.a7m` open `gamedata.data`,
   `GameSessionManager/AreaManagerData`. In both islands the two u16 area keys 1 and
   8193 alternate with `ByteCount` and `Data` records. Each Data payload is a separate
   FileDB document. The unmarked layout does not pass the trailer check in the separate
   farm reader `layouts.rs::visit`. Use `filedb::read` directly for this named field.
   Join `AreaObjectManager/GameObject/objects` by full unsigned ID, check guid and position
   against the metadata. Save ObjectFolderID, Direction, Variation, Mesh/Orientation and
   Scale as supplied. A missing field remains absent.
3. **Authored work areas.** For each `BezierPath/Path` retain Minimum, Maximum, optional
   TangentScale and ordered BezierCurve points p, i, o. The optional eight bytes d have
   UNKNOWN semantics. Points carry their own heights. The two records sampled below
   have different origins and rotations even though they belong to one mine.
4. **Groups.** `AreaObjectManager/ObjectGroupCollection/ObjectGroups` stores alternating
   names and lists of u64 GameObjects. Preserve each distinct name and ordered ID list,
   including dangling references. The same groups recur across areas. Both
   `GameSessionManager/CSlotManager/SnapPartner` tables are empty. Group membership,
   folder and runtime partner are separate facts.
5. **Session resource selection.** Confirmed in the installed executable with short
   then code. The template reader at `0x141176ec5` names `MineSlotMapping` for +0xb0 and
   dispatches at `0x141176ed5` or `0x141176edc` according to archive mode.
   `DistributeMineSlotsV2` calls `ApplyMineSlotSetToIsland` at `0x141182dee`.
   In that function `0x141183601..0x14118360e` calls the generator's GetRandom with
   consecutive i32 bounds from record +0x28 and +0x2c. The diagnostics at
   `0x141183c10` and `0x141183f00` name invalid metadata GUIDs and the reached editor
   slot limit. Recover these sites by the names and diagnostic strings above.
   None is used by the new reader. The session-specific set draw, random stream state,
   removals, correspondence to a campaign override and resulting resource GUID per
   island object are UNKNOWN for these two island files alone.
6. **Slot assets.** The installed Slot reader at `0x1420d13f0` is found again by
   `SnapsToSlot`. Its tag loads and destinations through `0x1420d162e` are SnapsToSlot
   +0x10, SlotType +0x12 (word stored at `0x1420d1578`), WorkArea +0x14,
   AutoChangeVariation +0x18, HighlightOnSelection +0x19, SlotCategoryName +0x1c,
   WorkAreaPathSnapDummy +0x20, WorkAreaSupportsLogistic +0x28 and
   WorkAreaStayVisibleWithoutSnapPartner +0x29. The viewer's `whole_building::Spots`
   reads the type, snap requirement and second piece through assets and templates.
   It deliberately omits Random entries. Installed Coal Mine 1010304 uses coal spot
   1010500 with three references to the same mining_blocker_moderate_01.cfg and
   WorkArea 1010542 mining_01_slot_01.cfg. Iron Mine 1010305 uses spot 1010501 with
   one reference to that blocker and 1010543 mining_02_slot_01.cfg. These are
   different from the map's three editor GUIDs. Do not merge variations by filename.
7. **Placement and remaining runtime.** Re-find the placement branch via Slot getter
   followed by `80 78 10 00` at `0x140b34ad0`. It tests SnapsToSlot. The lookup
   at `0x140b34b73` sets failure bit 1 on null. On success `0x140b34b8d..0x140b34ba4`
   stores the returned pointer at output +0x20 and copies +0x40..+0x4f to output
   +4..+0x13. With the matched slot's AutoChangeVariation byte set, the code at
   `0x140b34bc2..0x140b34bdf` copies +0x38..+0x3f into +0x14..+0x1b. The new data
   reader does not run this branch. UNKNOWN here are final runtime occupancy, hide/show
   of the blocker and work areas, path snapping, feedback and unloading. Height,
   terrain mesh, materials, prop placement, visibility, clipping and GPU output still
   require their own consumers and tests.

### Installed evidence and reproduction

Run `cargo test --offline -p anno_files installed_slot_records -- --ignored` with ANNO_1800
set to the installation. `rust/files/src/island_slots_1800.rs` checks the two names
only. Mismatches, duplicate IDs, nonfinite transforms and unsupported populated partner
tables return errors. No changes to the farm reader, exports, renderer or Anno 117.

| Moderate | Matched IDs | Random mining 1000029 | Cave 100419 | Mountain 1000253 | Other random | Paths | Mine variation absent / 1 / 2 |
|---|---:|---:|---:|---:|---:|---:|---:|
| l_08 | 71 | 18 | 18 | 17 | 18 | 35 | 8 / 5 / 5 |
| l_11 | 54 | 12 | 12 | 12 | 18 | 24 | 3 / 3 / 6 |

On l_08, 16 named triples resolve in full. `New Group` contains just a mine and
a cave. `New Group 18` references three IDs absent from the slot list. Do not pair
the remaining records by folder to compensate. On l_11 all 12 groups are triples.
Member order differs among groups. Within l_08 `New Group 1` the following positions
are in island space, with Direction in radians.

| ObjectId | GUID | Position x,y,z | Direction |
|---|---:|---|---:|
| 9242547244765282306 | 1000029 | 171.5, 3.96601, 209.5 | 4.712389 |
| 9242547244765282322 | 100419 | 171.72704, 4.2787666, 203.84875 | 4.826541 |
| 9242547244765282327 | 1000253 | 174.89113, 9.4083185, 198.50883 | 1.9245017 |

The cave's five-point curve ends at (171.5, 3.96601, 209.0). Its tangent scale
is 0.3. That end is half a metre from the mine origin. A single shared transform
would lose the offset and the independent height profile of the cave.

## Height and river checks for the ordinary footprint

files (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
**PROVEN** for Anno 1800, continuing the area checks above. The Violins
chain 137598 uses 135397, whose Building.TerrainType is Terrain. No street
tool, coast, mountain slot or Anno 117 equivalence is claimed.

1. Find the session field by `1800 text HeightMap`. In the terrain loader
   `0x1402883b5..bf` passes +0x78 to `0x1402b64f0` for HeightMap.
   `0x14116e700` calls the inner HeightMap reader for the signed word
   samples. The terrain flag writer `0x140aff4a0` adds 0.5 to each tile
   coordinate and calls `0x14116dda0` at `0x140aff525`. It doubles the
   coordinates, samples four neighbours via `0x14116fcf0`, sign extends
   the words and scales by the factor at `0x14116de59` (load starting
   `F3 0F 10 1D`). At tile centres the fractional parts are zero, so
   `h = i16[(2*z+1)*Width + 2*x+1] * 0.0078125` metres. Read the scale
   from the installed executable. Both sampled maps have Width and Height
   equal to twice the island side plus one.
2. The TerrainType switch at `0x140b20e70` writes mask 1 at +0x58 for
   Terrain. The test at `0x140b1e1ec` calls `0x140b1ef90`, which asks the
   flag writer at `0x140b1efc2` and intersects the requested bits for land.
   Find the BuildingBaseTiles source at `0x140aff5c9` by the GUID load and
   slot 3 call (`BA ?? ?? ?? ?? 48 8B 01 FF 50 18`). Asset 2001241
   inherits MinimumStreetHeight 0.1 m. The tag binds +0x58 at
   `0x14207d692..696`. Terrain bit 0 at `0x140aff60a..61b` requires
   **strictly** h > MinimumStreetHeight and a separate session bit clear.
   No upper height test in this branch. The beach bit is independent,
   MinimumBeachHeight <= h <= MaximumBeachHeight at `0x140aff5f2..608`.
3. Find `RiverGrid` via `0x140292354..365`, which reads WorldManager
   +0x88. The footprint test takes that pointer at `0x140b1e1f5` and
   rejects a set bit at `0x140b1e23e..241`. For nonnegative in-bounds
   coordinates, bit `x % 32` of the little-endian word at
   `z * ceil(width/32) + floor(x/32)` is the river flag. Both sampled maps
   have no set river bits. The synthetic test covers river exclusion, row
   padding, signed heights, equality at the threshold and malformed data.
4. `rust/files/src/build_area_1800/ground.rs` supplies these two additional
   static filters to `Areas::land`. After the area check, 28,799 tiles on
   moderate_l_08 and 29,645 on moderate_l_11 pass both. Keep the same
   returned ID across the footprint. **UNKNOWN** source of the session
   bit used above (`0x140aff532..56f`, bit grid +0xd0, not consumed).
   In the l_08 sample at [64,61] the saved Water grid has all 16,384 bits
   set, including raised dry ground. It is not a verified substitute.
   The game also checks existing streets and objects separately at
   `0x140b1ce16` and `0x140b1cf7b` after the area call. These filters
   alone cannot guarantee final placement.

## Coast flags, ordinary blockers and real shore samples

files (Codex desktop, Astra, Extra High), confirmed 2027-01-01. Anno 1800 only.
**PROVEN** for two mounted island files, the constructor and the branch
sites below. **UNKNOWN** how the dynamic coast raster is populated.

1. Find `SessionCoastManager` by `1800 text`. The manager factory calls its
   constructor at `0x1402a5fb2`. The name is assigned in `0x1408f2510`
   (`48 8D 05` at `0x1408f253b`). For positive dimensions, +0xc0/+0xc4
   hold width and height, +0xc8 holds ceil(width/32) words per row. The
   constructor stores the allocated pointer at +0xd0 at `0x1408f268a`
   and clears row_words * height * 4 bytes at `0x1408f26b3`. No assumption
   that this initial state survives. Its slot 23 jumps at `0x1408f27f0`
   into area processing. That path checks area words at `0x1408f2f28..5f`
   and calls `0x1408f2a40` at `0x1408f3113`. The latter checks the world
   +0x70 Water grid at `0x1408f2c01..47` and reaches a separate area write
   at `0x1408f2c92`. This does not identify a writer of the coast bits.
2. The Terrain check above calls the getter at `0x140aff52d` (load from
   +0x3c8 at `0x1402b1a58`). For in-bounds coordinates and a present grid,
   read bit x % 32 of word z * row_words + floor(x/32) in +0xd0.
   Set means mark water and coast even above MinimumStreetHeight.
   **INFERRED** that this is the same manager instance from step 1, based
   on the matching layout and coast consumers. The pointer registration
   and raster writer remain unverified. No coast raster read by the viewer.
3. The placement dispatcher calls the footprint test at `0x140b1cdd3`,
   the separate street check at `0x140b1ce16`, another conditional grid
   check at `0x140b1ce46`, and the object check at `0x140b1cf7b`.
   Follow the street helper call `0x140b207de` to `0x140b20b00`: the
   street record's +0x34 bit 2 is extracted at `0x140b20be1..eb`, and
   another path also tests bit 3 at `0x140b20c94`. These tests are outside
   Areas::land. Building across a street is distinct from laying a street.
   Street commit calls the region replacement helper at `0x140b3dc92`
   before a street write at `0x140b3de0b`. The helper checks the region
   list +0x1230..1238 at `0x140c6c98f`, reads terrain bit 1 at
   `0x140c6c9be..c7` and can read +0xd0 at `0x140c6ca1e`. Replacement
   alone does not establish that the street is allowed.
4. Coast-only placement has a separate route. In the TerrainType switch
   `0x140b20e8d..94` sets mask 4 and enables +0x3f. The helper at
   `0x140b1efa3..b1` returns success before testing a tile for a coast-only
   mask because `((~4 & 63) | 4) == 63`. Thus using a land pass or requiring
   bit 2 under every footprint tile would not reproduce this test. The
   separate grid check, shoreline snapping and final permission remain open.

**Mounted data check.** Open each Moderate a7m's gamedata.data with FileDB.
Both GameSessionManager/SessionCoastManager nodes have zero children. Follow
AreaManagerData entries into their nested Data documents, then
AreaObjectManager/EditorObject/objects. Take the three records with CoastLine
per island, then BezierPath/Path/BezierCurve. For the first p in each curve,
`Land::island_1800` at [floor(p.x), floor(p.z)] with width 1 m returned
the following counts of ground paints. This is a point diagnostic only.

| Island | Knot counts | First tile x,z per path | Paint counts |
|---|---|---|---|
| moderate_l_08 | 7, 12, 7 | (211,263), (183,47), (55,141) | 7, 6, 6 |
| moderate_l_11 | 8, 8, 20 | (284,219), (191,82), (72,158) | 8, 8, 7 |

Terrain materials are available at these shore positions. No link from those
control points to a particular coastal building, its water level, rotated
footprint or the session grid was proven. No synthetic water plane or
placement rule was added.

## Authored mine work-area candidates and live snap partners

files (Codex desktop, Astra, Extra High), confirmed 2027-01-01.
**PROVEN**, Anno 1800 only. Given an authored deposit object ID and a proposed
mine building asset, the ordinary group and type lookup can identify a unique
work-area site without a save. This is independent of whether the session gives
that deposit the required resource, selects the site or occupies it.

1. **Group source.** Find `ObjectGroupCollection` by `1800 text`.
   At `0x1407b7275..86` the area object manager passes +0x558. The read
   path at `0x1407d7310` calls `0x140c22070`, which passes the collection
   or its temporary table to the ObjectGroups serializer at `0x140c220b1/e9`.
   Its read branch `0x140c2ae4f` enters `0x140c35060` and reads a group
   via `0x140c3534d`. The group's GameObjects reader is found by the calls
   to `0x140c21150` at `0x140c3617c/bf` and the tag at `0x140c21a3e`.
   This is the source of Island.groups, independent of ObjectFolderID.
2. **Reverse index.** The rebuild call at `0x140c224f6` goes to
   `0x140c22520`. For each group at +0x40 it takes the member's full ID
   (+0x1c), indexes the collection's +0x18 tree and writes the group
   pointer at node +0x28 (`0x140c22570..85`, find by `4C 8D 43 1C`
   and `48 89 71 28`). `0x140c21ee0` looks an ID up in this index,
   returning that pointer at `0x140c21f99` or null. This is a membership
   lookup without a distance calculation.
3. **Preview candidates.** Follow `0x140b30c2f` into `0x14026af80`.
   At `0x14026b025..46` the fourth argument supplies the reference to
   the site whose object ID at +0x28 selects its group. The third supplies
   the building. The Slot getter at `0x14026b12c` precedes SnapsToSlot
   (+0x10) and WorkArea (+0x14). Nonzero WorkArea goes to `0x1420d17c0`
   at `0x14026b2bc`, resolving the asset through slot 3 then jumping to
   the Slot getter. `0x14026b3c1` loads the work area's SlotType word
   at +0x12. For each member, `0x14026b4a0..ba` resolves its object ID,
   `0x14026b4d3..d7` excludes the original site and `0x14026b4e2..f1`
   requires a Slot and equal type (`66 44 39 60 12`). The match appends
   the member ID at `0x14026b507` or by the growth call at `0x14026b519`.
4. **Runtime distinction.** `0x14026d190` queries the same collection
   at `0x14026d25e..69`, reads the snapping building's WorkArea and
   its type at `0x14026d2a6..bf`, skips missing and self references at
   `0x14026d302..30e` and tests the type at `0x14026d45b`. It also calls
   `0x14026b970` at `0x14026d31e` and resolves the result at
   `0x14026d335`. That lookup reads +0x38 and returns a found ID at
   node +0x24, the SnapPartner table serialized at `0x14026ad7a..8f`.
   The work-area creation branches at `0x14026d4e1` and `0x14026d54c`
   use member position +0x40 and direction +0x4c. The follow-up at
   `0x14026d572` passes the two IDs. This live path is not implemented
   by the static candidate reader. In particular `0x14026d860` is not a
   general cave finder. It consults SnapPartner at `0x14026d895/913`
   around a separate group scan at `0x14026d8cf`, whose comparisons
   at `0x14026de35..3f` use types 14 and 3, not type 15.
5. **Files API.** `island_slots_1800::WorkAreas::read` uses the existing
   `whole_building::Spots` asset and template reader. Call
   `candidate(&island, deposit_object_id, building_guid)` only for a
   deposit selected by the caller. Use the returned Site's own placement
   and path, and the building's WorkArea asset for the occupied part.
   A group without a match or no group returns None. A missing reference,
   repeated ID, multiple groups or ambiguous candidates return an error.
   This conservative limit does not assert the game rejects multiple matches.
   Neither a folder nor the closest path endpoint substitutes for a group.

### Installed check

Run `cargo test --offline -p anno_files island_slots_1800 -- --include-ignored --nocapture`
with ANNO_1800 pointing to the installation. Coal 1010304 references 1010542,
type WorkAreaCave, matching site asset 100419. Iron 1010305 references 1010543,
type WorkAreaMountain inherited from its template, matching site asset 1000253.
For each test the input deposit asset was random mining 1000029.

| Island | Deposits | Coal cave matches | Iron mountain matches |
|---|---:|---:|---:|
| moderate_l_08 | 18 | 17 | 16 |
| moderate_l_11 | 12 | 12 | 12 |

All 57 matches have paths. No duplicate target within an island and test type.
The l_08 pair named New Group contains deposit 9242547244765282305 and cave
9242547244765282311, without a mountain. Deposit 9238043645137911814 is
ungrouped. Its folder 20 also holds ungrouped cave 9238043645137911878 and
mountain 9239169545044754434. New Group 18 instead refers to absent slot IDs
9238043653727846579, 9238043653727846580 and 9238043653727846581.
No replacement for these missing references is proven.

**UNKNOWN** for both islands without session state: final ore assignment,
removal or remapping of authored IDs, occupancy and replacement decisions,
live visibility, final path alignment and feedback. No save or renderer used.

**Existing partner branch, confirmed 2027-01-01, files (Codex desktop, Astra,
Extra High).** In the runtime path above, a null group at `0x14026d274`
exits before the type scan. For an existing resolved partner P, the test
`F6 40 58 21` at `0x14026d342` makes the comparison byte 1 if
`(P.flags_at_0x58 & 0x21) == 0`, otherwise 0. With a matching group member
type, `0x14026d469..478` skips the creation branch if P exists, its asset
at +8 equals the requested WorkArea GUID and the comparison byte equals
the caller's fourth byte argument. These live inputs are unavailable to
WorkAreas::candidate. No interpretation of the two flags as game states
is needed for the authored lookup.

## Colony01 sparse construction areas, Anno 1800

files (Codex desktop, Astra, Extra High), confirmed 2027-01-01. **PROVEN**
for five installed square maps. The Toys preview previously skipped these
islands because `build_area_1800.rs` accepted only dense AreaIDs.
`Areas::read` now expands the native sparse layout before serving the same
area and land queries. This does not establish that an entire chain fits.

1. Follow `1800 text AreaIDs` to the reader at `0x140b53720` described
   above. Its SparseEnabled reader tests the byte at `0x140b6c55d`.
   Nonzero selects `0x140b6d130` at `0x140b6c569`. Absent or zero goes
   to the dense path at `0x140b6c58e`. Require a single byte when present.
   The sparse reader takes x and y as grid dimensions, then a sequence
   of block records via `0x140b6d4df`.
2. Find the block decoder by the mode tag at `0x140b7901f`.
   `41 B1 03` at `0x140b79019` supplies mode 3 when omitted.
   The two word calls at `0x140b79048/5e` have zero defaults for x and y.
   Mode 3 selects values at `0x140b79080`, other nonzero modes use
   default at `0x140b794c7`. The y field is the z coordinate on the island.
3. Mode 1 is the header. The reader takes x as the page width at
   `0x140b6d51a` and initializes all pages to the default u16 at
   `0x140b6d528..55e`. A missing page therefore retains that word.
   Mode 2 sets one page's constant word at `0x140b6daa3`. Mode 3 copies
   the values at `0x140b6dc34`. Mode 0 exits at `0x140b6d50c`.
   For native pages the comparison `41 83 FD 10` at `0x140b6dbe5`
   gives width B = 16, read from the installed program. The shifts at
   `0x140b6dbeb..bfd` select page (x / B, y / B) in integer tile units.
   All sampled origins are aligned. At local column i and row j, source
   word j * B + i goes to island index (y+j) * side + x+i. The footprint
   lookup `0x140b1e145..158` reads that u16 or the page constant.
4. The reader verifies square dimensions and actual height and river
   lengths before expanding pages. It rejects malformed payloads,
   repeated origins, missing end markers, unaligned or out-of-range
   pages and unknown modes. **UNKNOWN** for non-native widths, partial
   edge pages and non-square layouts. No changes to Anno 117.

### Installed checks

The independent Rust probe keyed raw pages by their origin, then looked
up each tile without expanding a flat grid. Compare with `cargo test
--offline -p anno_files build_area_1800 -- --include-ignored` and the
installed Anno 1800 folder in ANNO_1800. Each map had one header with
zero default, one terminator and every page present. Height maps had
(2 * side + 1) squared signed words and river grids side squared bits.
The last column restricts the land count to x > z to detect transposition.

| Colony01 | Side | Constant pages | Values pages | Area passes | After height | River bits | Land | Land x > z |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| l_01_river_01 | 320 | 110 | 290 | 33409 | 26349 | 3023 | 23778 | 4553 |
| l_03_river_01 | 384 | 102 | 474 | 34255 | 28255 | 3306 | 25124 | 13843 |
| l_05 | 320 | 319 | 81 | 35023 | 28004 | 0 | 28004 | 14785 |
| DLC12 l_07 | 320 | 75 | 325 | 25279 | 20881 | 0 | 20881 | 6139 |
| DLC12 s_05 | 192 | 8 | 136 | 7665 | 5260 | 0 | 5260 | 1486 |

Synthetic tests cover omitted pages with a nonzero header default,
omitted coordinates, ordering, malformed records and explicit dense mode.
The two Moderate dense cases above remain separate regression tests.
