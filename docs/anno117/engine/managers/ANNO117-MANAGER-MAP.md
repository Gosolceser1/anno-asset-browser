# ANNO 117 — manager corpus and recovery plan (Anno117.exe)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. Method and what a row proves](#1-method-and-what-a-row-proves)
- [2. The corpus in numbers](#2-the-corpus-in-numbers)
- [3. Core (engine-facing) managers and their proven evidence](#3-core-engine-facing-managers-and-their-proven-evidence)
- [4. How an implementation is recovered (the method for every row)](#4-how-an-implementation-is-recovered-the-method-for-every-row)
- [4.5 Manager factories — construction is found (PROVEN)](#45-manager-factories--construction-is-found-proven)
- [4.6 The 49 manager types and the per-frame passes (PROVEN)](#46-the-49-manager-types-and-the-per-frame-passes-proven)
- [4.8 `MT_SESSION` = `rd3d::CSessionManager` (INFERRED, field-level evidence)](#48-mt_session--rd3dcsessionmanager-inferred-field-level-evidence)
- [4.9 `rdgs::CGameSessionManager` — interface table and session event flow](#49-rdgscgamesessionmanager--interface-table-and-session-event-flow)
- [5. First four concrete targets (chosen by engine impact)](#5-first-four-concrete-targets-chosen-by-engine-impact)
- [6. Open questions](#6-open-questions)
- [7. Rebuild](#7-rebuild)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

Game: **Anno 117 - Pax Romana**. Anno 117 only. This is the manager subsystem map: every manager name the
executable carries, what is proven about each, the source-tree layout the names expose, and the method that turns a
name into a recovered implementation. The architecture index is `docs/anno117/engine/ANNO117-ENGINE-MAP.md`.

Labels: **PROVEN**, **INFERRED**, **UNKNOWN**, **NOT FOUND**, **NOT PRESENT**.

## 1. Method and what a row proves

Offline pass `tools/re-scan/managers/manager_census117.py` over every PE section (the image's code is also in sections the
header calls read-only data, so a `.text`-only scan misses most references):

1. find ASCII manager identifiers: bare `C…Manager`, qualified `ns::C…Manager::Method`, and source paths
   `…\FooManager.cpp|.h`;
2. for every manager string, scan all sections for RIP-relative loads (`lea`/`mov`/`movss`) whose target is that
   string;
3. group per manager: namespaces, methods, source files, string VAs, user instruction VAs.

Output: `research/anno117/engine/tables/ANNO117-MANAGERS.tsv` (columns `manager, namespace, methods, source_files,
strings, users, first_users, all_users, string_addresses`).

**What a row proves:** the name string exists at that VA (PROVEN), the listed instructions load it (PROVEN), and a
named method or source path is spelled that way in the image (PROVEN). **What it does not prove:** that a user
function is a member of that manager, that the manager owns anything, or that the method body is understood. A
manager is *recovered* only after construction, ownership, update slot, callers and shutdown are traced (§4).

Limits of the pass: ASCII only (UTF-16 names are not covered); a name used only through a computed key (hash table,
reflection) has no direct load and appears with `users=0`; the scan cannot tell a gameplay manager from an engine
manager — that is what the source path and the callers decide.

## 2. The corpus in numbers

| count | item |
|---:|---|
| 309 | distinct manager names |
| 754 | manager name strings |
| 271 | managers with at least one code reference to a name string |
| 97 | managers with at least one named method |
| 68 | managers with a source path |
| 64 | managers from `Components\GameSession` sources |
| 4 | managers from `Components\RenderEngine` sources |
| 241 | managers with no source path (name/method strings only) |

Source root (PROVEN string): `D:\Projects\Anno8MS\Source\Components\` — internal project name **Anno8MS**. The
paths that are present give the module layout:

```
Components\GameSession\Manager\Session\   GameSessionManager, SeasonManager, RandomManager, TerrainManager,
                                          WorldManager, GameObjectManager, SessionManager, …
Components\GameSession\Manager\Meta\      MetaGameObjectManager, …
Components\GameSession\Manager\           EnvironmentManager, OptionsManager, OnlineManager, GameSetupManager,
                                          BuildModeManager, PauseManager, NotificationManager, …
Components\GameSession\AI\...             AIJobHandler, ConstructionAI, AILayoutPlanner, LandSquad, NavalSquad, …
Components\GameSession\Actions\...        Action* (the session action family, e.g. ActionBankrupt)
Components\RenderEngine\Common\Manager\   ModelManager, Terrain (Manager)
Components\RenderEngine\Fusion\Manager\   TextureManagerFS (Fusion = the render backend)
Components\RDSdk\Debugger\               NewAssert (diagnostics)
```

## 3. Core (engine-facing) managers and their proven evidence

`users` is the number of code references to the manager's name strings; the addresses are the first user
instructions (PROVEN). A method name is a real engine identifier that survived in the binary.

| manager | users | methods | source / note |
|---|---:|---|---|
| `CGameSessionManager` | 38 | `OnStartSession`, `CloseCurrentSession`, `OnResumeSession`, `GetRegionGUID`, `PeerEnteredSession`, `PeerLeftSession`, `SpawnRivalLateAc…` | `GameSession\Manager\Session\GameSessionManager.cpp` |
| `CGameManager` | 41 | `CleanUp` | no path |
| `CEnvironmentManager` | 38 | `OnAmbientFilesChanged` | `GameSession\Manager\EnvironmentManager.cpp` |
| `CSeasonManager` | 37 | `UpdateSeasonalRiverHeight`, `ForceSeason`, `StartNextSeason`, `SwitchToNextSeason` | `GameSession\Manager\Session\SeasonManager.cpp` |
| `CMetaGameObjectManager` | 20 | `CreateGameObject`, `DeleteGameObject`, `SerializeBinary` | `GameSession\Manager\Meta\MetaGameObjectManager.cpp` |
| `CGameObjectManager` | 15 | `ReInitDummyPositions`, `ReInitFeedbackAssetDefinition` | `GameSession\Manager\Session\GameObjectManager.cpp` |
| `CMemoryTrackingManager` | 13 | — | no path |
| `CIslandManager` | 10 | — | no path |
| `CWorldManager` | 9 | `BuildTrees` | `GameSession\Manager\Session\WorldManager.cpp` |
| `CTerrainManager` | 6 | `AddHeightAdjustmentDirtyRect`, `LoadMaterialSet` | `GameSession\Manager\Session\TerrainManager.cpp` + `RenderEngine\Common\Manager\Terrain…` |
| `CModelManager` | 5 | `LoadModelObjectLOD` | `RenderEngine\Common\Manager\ModelManager.cpp` |
| `CTextureManagerFS` | 4 | `Initialize`, `LoadTexture` | `RenderEngine\Fusion\Manager\TextureManagerFS.cpp` |
| `CTextureManager` | 2 | `UpdateEngineSettings` | no path |
| `CRenderManager` | 3 | member names `m_TextureMapLock`, `m_VideoLoadLock` | no path |
| `CSessionRandomManager` | 4 | `Init` | `GameSession\Manager\Session\SessionRandomManager.cpp` |
| `CSessionManager` | 2 | `CreateSession`, `ReleaseSession` | no path |

Game/session managers outside the engine core (still part of the runtime the editor must reproduce) include
`COptionsManager` (621 name users — the largest), `CAIUnitManager` (86), `CPhotoModeManager` (77),
`CAutomatedTestManager` (68), `COnlineManager` (67), `CGameSetupManager` (65), `CBuildModeManager` (62),
`CParticipantManager` (47), `CNotificationManager` (43), `CPauseManager` (38), `CTradeRouteManager` (36),
`CAreaWorkforceManager` (33), `CDiplomacyManager` (33), `CWinLoseManager` (33), `CConditionManager` (30),
`CQuestManager` (29), `CSoundManager` (29), `CCameraManager` (28), `CSelectionManager` (25), `CLanguageManager` (22),
`CDaytimeManager` (22), `CAreaPopulationManager` (26), `CInfoTipManager` (24). Full list and relations: the TSV.

## 4. How an implementation is recovered (the method for every row)

For one manager, in this order, each step ending in a code address or an explicit NOT FOUND:

1. **Class and vtable.** Find the RTTI class whose vtable holds the manager's proven method (BN `vtables_of
   <method>`), or the function-pointer table that holds it. 117's RTTI class names are obfuscated — carry the
   vtable address as the class identity, not the name (`ANNO117-ENGINE-MAP.md` §3).
2. **Constructor.** Search for stores of the vtable address (data refs / `lea vtable; mov [rcx], rax`). The
   constructor proves object size (`operator new` immediate), base classes (vtable stores in sequence), and the
   initial field values.
3. **Global instance and owner.** Find the global the constructor stores its object into, and every reader of that
   global. This is the manager's contract with the rest of the engine (Anno 1800's equivalent is the manager
   registry's `global` column).
4. **Creation order and lifecycle.** Callers of the constructor: who creates it (session/engine startup), in what
   order relative to the other managers, and who destroys it (vtable slot, `operator delete`).
5. **Per-frame / event slot.** Which vtable slot is called each frame or on an event (`Update`, `Tick`, `On…`), by
   whom, at what frequency, on which thread. A manager with no per-frame slot is event-driven — say so.
6. **Resources it owns and reads.** Buffers, files, GPU objects, registries; the reader/writer of each field it
   exposes.
7. **Consumers.** Every caller of its methods and every reader of its global; this is the edge list for
   `ANNO117-ENGINE-MAP.md` §5.

Only after 1-7 is the manager's behaviour implementable; until then the TSV row is a name with address evidence,
not a recovered manager.

## 4.5 Manager factories — construction is found (PROVEN)

Two switch dispatchers create the render-engine managers; each case allocates a fixed size, calls one constructor
and often publishes the instance in a global. This is the 117 analogue of Anno 1800's type-id manager registry.
Full table: `research/anno117/engine/tables/ANNO117-MANAGER-FACTORY.tsv`.

- **`sub_1422b44d0`** (`0x1422b44d0..0x1422b5113`): id = low byte of RDX (`movzx eax, dl`), range `0..0x30`, 4-byte
  relative jump table at `0x1422b5114`. Names PROVEN from the constructors' own strings: `0x0e` `CParticleManager`
  (0x500), `0x0f` `CModelManager` (0x1900), `0x10` `CPropManager` (0x8380), `0x11` `CClothManager` (0x280), `0x12`
  `CCollisionManager` (0x200), `0x13` `DecalUpdateContextPool` (0x340), `0x16` `CConfigManager` (0x7d20), `0x1b`
  `CTerrainManager` (0xe40, align 0x40), `0x25` `LowPolyDataPoolCS` (0x290), `0x26` `CPostEffectManager` (0xff0).
  Globals: `0x08` -> `0x1472e19d0`, `0x0a` -> `0x1472e1998`, `0x17` -> `0x1472e1978`, `0x18` -> `0x1472e19d8`,
  `0x1a` -> `0x1472e19e8`, `0x2f` -> `0x147469d38`.
- **`sub_142359340`** (`0x142359340..0x1423597dc`): id = second argument (byte), range `0..0x27`. Proven case **3 =
  `CTextureManager`**: `new(0x2110)`, ctor `sub_1426005e0` (strings `CTextureManager`), vtable
  `.?AVoJgBenwDaHvqzLSsTXvARTdK::vftable`, secondary tables `data_14556bc50` (at `[4]`) and `data_14556bab8`
  (`[0x412]`), fields `[0x413]=0`, `[0x414]=0`, global `0x1472e1938`. Case 0 publishes `0x1472e1950`.
- **Both factories are engine virtual methods** (old-build addresses from 2026-12-05; installed addresses: engine
  vtable **`0x1455726c0`**, slot **`+0x30`** = **`0x14235a470`**, which handles ids 0..6 and 39 and tail-calls
  common factory **`0x1422b5600`** for the rest). The caller that loops the 49 ids and stores the objects at
  `engine+0x90` is **`0x1422b6310`** (loop `0x1422b6650..0x1422b666d`, store at `0x1422b665c`; see §4.7).

## 4.6 The 49 manager types and the per-frame passes (PROVEN)

The two factories switch on a 49-value **manager type enum**. The engine's own names for the ids are an array of 49
string pointers at `0x145569390..0x145569518`; the frame function (§4.7) prints them as `PRERENDER: %hs`. Full table:
`research/anno117/engine/tables/ANNO117-MANAGER-TYPES.tsv`. Order:

```
id 0 MT_COMMAND        1 MT_STATISTICS     2 MT_BUFFER         3 MT_TEXTURE        4 MT_SHADER
id 5 MT_MATERIAL       6 MT_CONSTANTS      7 MT_RAYTRACE       8 MT_SESSION        9 MT_LIGHT
id10 MT_CAMERA        11 MT_SCENE         12 MT_SHADOW        13 MT_PHYSICS       14 MT_PARTICLE
id15 MT_MODEL         16 MT_PROP          17 MT_CLOTH         18 MT_COLLISION     19 MT_DECAL
id20 MT_GHOST         21 MT_DEBUG         22 MT_CONFIG        23 MT_AMBIENT       24 MT_SSAO
id25 MT_PROBEGRID     26 MT_SPRITE        27 MT_TERRAIN       28 MT_SPLINE        29 MT_STREET
id30 MT_WATER         31 MT_INLANDWATER   32 MT_SKY           33 MT_BORDERLINE    34 MT_MISC
id35 MT_ENVIRONMENT   36 MT_UNDISCOVERED  37 MT_DISTANCECLUSTER 38 MT_POSTEFFECT  39 MT_GUI
id40 MT_HOUDINI       41 MT_SIMPLYGON     42 MT_LOCALSHADOW   43 MT_PROTOTYPE     44 MT_PHOENIX
id45 MT_PATHTRACE     46 MT_ANIMATION     47 MT_POLYGON       48 MT_GRADIENT_CIRCLE
```

**Registry where proven (2026-12-05).** A constructor `lea`-scan (`tools/binja/queries/ctor_vtable.py`) resolves each
named manager's class code and primary vtable. Table: `research/anno117/engine/tables/ANNO117-MANAGER-REGISTRY.tsv`
(id, MT type, class, vtable, constructor, size, global, four frame-pass slot targets). The four slot targets are
**candidates** until the engine's stored manager pointer (object start vs base subobject) is proven:

| id | MT type | class | vtable | constructor | +0x90 candidate |
|---|---|---|---|---|---|
| 0x00 | MT_COMMAND | `QyooNxWsLBTQEMlayYdMMPrw` | `0x14556b328` | device block `0x14235937e` | `0x142389d40` |
| 0x01 | MT_STATISTICS | `brtWrbOpHUnzrlOBxoXxtxaxeSF` | `0x14556bcd0` | device block `0x14235946a` | `0x1423913e0` |
| 0x02 | MT_BUFFER | `xUIgvOVvziflXuesIbUR` | `0x14556b9a8` (+0x20 base `0x14556b970`) | device block `0x142359493` | `0x14257c8b0` |
| 0x03 | MT_TEXTURE | `oJgBenwDaHvqzLSsTXvARTdK` | `0x14556bae8` | `0x1426005e0` | `0x142524e90` |
| 0x04 | MT_SHADER | `SswgVQdgmxgBHPytGBWtl` / `rcpfrqCXHszVzRPQZhylTuD` | `0x14556b668` | `0x14238f450` (backend) / `0x1425d7df0` (base) | `0x14238fd80` |
| 0x05 | MT_MATERIAL | `AxgMkauxvQOjPjVBHAsskmWhW` | `0x14556b7e8` | `0x142589da0` | `0x142524e90` |
| 0x0e | MT_PARTICLE | `XQVqZDGQtImylxMtftuacMH` | `0x145591c90` | `0x14259cd10` | `0x14259e8b0` |
| 0x0f | MT_MODEL | `MsTXOSfgNZoayOrcuuSa` | `0x145592b50` | `0x1425935c0` | `0x142524e90` |
| 0x10 | MT_PROP | `yTIEdnOsXHaWrLaKbhVbPU` | `0x14556b5b0` | `0x1425c1750` -> `0x14ad524f0` | stub |
| 0x11 | MT_CLOTH | `mlFOKbqZOavzmUFirHrH` | `0x145589848` | `0x14252f050` -> `0x14ab8a660` | `0x1425301b0` |
| 0x12 | MT_COLLISION | `faLlyRDratkcNDCLKEXhzxIk` | `0x145589f78` | `0x142533990` | `0x142524e90` |
| 0x13 | MT_DECAL | `lUqcavuzWSZrZyoQblZI` | `0x145593d60` | `0x142567f50` | `0x142569510` |
| 0x16 | MT_CONFIG | `cXbbZwrUmaGKEwuGeHGfb` | `0x145594588` | `0x142552120` | `0x142524e90` |
| 0x1b | MT_TERRAIN | `afRXVlmbqHnSlewUDoHilY` | `0x145590a40` | `0x1425f77e0` | `0x1425fa180` |
| 0x25 | MT_DISTANCECLUSTER | `AcXvHhXiyWRXIVTbFSCdOiDQBTZfDp` | `0x1455940d8` | `0x14256c550` -> `0x14aca0a90` | `0x14256cdd0` |
| 0x26 | MT_POSTEFFECT | `tDegurCzKAzTMHhtXXHMYRHAL` | `0x1455929e0` | `0x1425b2a40` | `0x1425b5990` |

**Runtime verification (2026-12-05).** The registry is executable, not just documented: `SequenceCore --anno117-managers
<Anno117.exe>` reads the 49 pointers at `0x145569390` from the file and reports **49/49** canonical in-image pointers to
printable `MT_*` names (0 `MT_COMMAND` … 48 `MT_GRADIENT_CIRCLE`), all matching `ANNO117-MANAGER-TYPES.tsv`;
The implementation lives in `src/IslandEditor.Sequence/Anno117ManagerRegistryCommand.cs`,
`Anno117FactoryDispatchCommand.cs` and `Anno117VtableClassCommand.cs` (wired in `Program.cs`): every value is read
from the executable through `GameExecutable.Open`/`Read`, nothing is typed in. `SequenceCore --anno117-factories`
reads both dispatch tables and prints each id's construction block (common factory
38 supported ids plus the `0x1422b5101` default; backend factory ids `0..6` with blocks, `0x07..0x27` default).

**Independent RTTI verification (2026-12-05).** Every vtable in the registry was re-resolved offline through its
Complete Object Locator to the RTTI TypeDescriptor name (`tools/annore/pe/rtti_class.py`), and **all 13 mappings match**
the constructor-lea results: MT_TERRAIN `afRXVlmbqHnSlewUDoHilY`, MT_TEXTURE `oJgBenwDaHvqzLSsTXvARTdK`, MT_SHADER
`rcpfrqCXHszVzRPQZhylTuD` (base `SswgVQdgmxgBHPytGBWtl`), MT_MATERIAL `AxgMkauxvQOjPjVBHAsskmWhW`, MT_MODEL
`MsTXOSfgNZoayOrcuuSa`, MT_PARTICLE `XQVqZDGQtImylxMtftuacMH`, MT_PROP `yTIEdnOsXHaWrLaKbhVbPU`, MT_CLOTH
`mlFOKbqZOavzmUFirHrH`, MT_COLLISION `faLlyRDratkcNDCLKEXhzxIk`, MT_DECAL `lUqcavuzWSZrZyoQblZI`, MT_CONFIG
`cXbbZwrUmaGKEwuGeHGfb`, MT_DISTANCECLUSTER `AcXvHhXiyWRXIVTbFSCdOiDQBTZfDp`, MT_POSTEFFECT
`tDegurCzKAzTMHhtXXHMYRHAL`. So the registry is proven twice by independent means.

**Common-factory switch decoded (PROVEN).** `sub_1422b44d0` dispatches with `movzx eax, dl`, `cmp eax, 0x30`,
`lea rdx, [image base]`, `mov ecx, [rdx+rax*4+0x22b5114]`, `add rcx, rdx`, `jmp rcx` — a dword jump table at
**`0x1422b5114`** whose entries are image-base offsets. Decoding all 49 ids: the unsupported/default block is
**`0x1422b5101`** (ids `0x00`, `0x02`–`0x06`, `0x1d`, `0x27`–`0x29`, `0x2b`), while **38 ids** map to distinct blocks;
the ctor call sites documented in the factory table fall inside those blocks (e.g. id `0x0e` block `0x1422b48bc` with
the ctor call at `0x1422b48d7`). The factory table now carries the block per id.

**Device-factory switch decoded (PROVEN).** The backend factory `sub_142359340` dispatches through a byte table at
`0x142359804` (index = id) and a dword block table at `0x1423597e0` (block = image base + dword): ids 0..5 map to
blocks `0x14235937e`, `0x14235946a`, `0x142359493`, `0x1423594b2`, `0x142359565`, `0x14235960a`. RTTI resolves the
block vtables to `MT_COMMAND` = `QyooNxWsLBTQEMlayYdMMPrw` (`0x14556b328`), `MT_STATISTICS` =
`brtWrbOpHUnzrlOBxoXxtxaxeSF` (`0x14556bcd0`), `MT_BUFFER` = `xUIgvOVvziflXuesIbUR` (primary `0x14556b9a8`, base
`+0x20` = `0x14556b970`), `MT_TEXTURE`, `MT_SHADER`, `MT_MATERIAL` as above. The material manager additionally has
base subobjects at `+0x20` (`0x14556b8f0`) and `+0x240` (`0x14556b7b0`, COL offset 576).

Shared pass targets across classes: `+0x90` = `0x142524e90` for MT_TEXTURE/MT_MODEL/MT_COLLISION/MT_CONFIG; `+0x98` =
`0x142391440` for MT_TEXTURE/MT_PARTICLE/MT_CLOTH/MT_DECAL/MT_DISTANCECLUSTER. The shared `+0x90` function
`sub_142524e90` is an **update-render-list** helper: it iterates the vector at `this+8..+0x10` and calls each
element's vtable slot `+0x18` (PROVEN). MT_PROP's captured vtable (`0x14556b5b0`, base `yTIEdnOsXHaWrLaKbhVbPU`)
contains only `ret` stubs — the scan captured the base-class vtable, not the later derived one. Terrain's other
candidates are `+0x98` = `0x1425fa480` and `+0xa0` = `0x1425fa4f0`.

**New joins this round:** `0x04` MT_SHADER is **`CShaderManager`** (PROVEN: the base class `SswgVQdgmxgBHPytGBWtl`
constructor `sub_1425d7df0` references `CShaderManager` strings and installs vtable `0x145591758`; the backend class
`rcpfrqCXHszVzRPQZhylTuD` is derived from it, vtable `0x14556b668`, constructed by `sub_14238f450`, and created by
device-factory case 4 with size `0xa20`). `0x05` MT_MATERIAL is **`CMaterialManager`** (INFERRED: device-factory
case 5 creates the `AxgMkauxvQOjPjVBHAsskmWhW` object of size `0x1f70`; the image has `CMaterialManager` methods and
a `CMaterialManagerFS` class, exactly the manager/FS pair the texture manager shows). The CTextureManagerFS /
CMaterialManagerFS pattern supports the earlier INFERRED result that the FS class is the loader interface implemented
by its manager. The material methods are decoded in `ANNO117-ENGINE-MAP.md` §5.5: blueprint scan `sub_14258b8a0`
(`data/shaders/materials/*.fxm`), `ParseMaterialBlueprint` `sub_14258abb0`, and the bindless tables
`sub_14238cb80`/`sub_14238d650`.

**CModelManager render list (PROVEN).** The constructor `sub_1425935c0` allocates a 0x30-byte controller at
`+0x760` and stores the name **`"CModelRenderList"`** in it at `+0x28` (set via the string writer `0x144f4247c` with
length `0x11`, instructions `0x142593b7a..0x142593bad`); the controller receives a base constructor through the IAT
call at `0x142593b8a` (`[rel 0x145346da0]`). The manager then zeroes two three-qword ranges next to it —
`+0x768/+0x770/+0x778` and `+0x780/+0x788/+0x790` — and calls `sub_142628090` at the end of this block. That object is
the model manager's render list; how its elements bind material sets to textures is still UNKNOWN — the next anchor is
the element type and its render virtual.

**CModelManager teardown and instance data (PROVEN addresses).** `sub_1425940e0` (`0x1425940e0..0x1425941d7`) is the
manager's destructor for the `GcovuIngiDzm` base: it deletes the critical section at `+0x760`-relative state
(`arg1[0xec]`), frees the controller/vector storage, and runs `eh vector destructor iterator(&arg1[0xa], 0x48, 0x18)`.
`sub_142598290` (`0x142598290..0x142598a68`) builds the **model-instance GPU data** (it creates a buffer named
`"ModelInstanceDat…"`, sizes it from the manager's instance vectors, and calls a manager slot `+0xF0`), and reads the
same `+0x760`-region state — the model→GPU instance path, not the texture path.

**Sub-vtables (PROVEN slots).** `MsTXOSfgNZoayOrcuuSa` has three RTTI vtables:
`0x145592b50` (base `FHQNTnkSSwVvYuv`; full pass set: `+0x70` `0x142595b40`, `+0x90` `0x142524e90` (shared
update-render-list), `+0x98` `0x142595f60`, `+0xa0` `0x142595e60`; slot 0 destructor wrapper `0x142594080`),
`0x145592c40` (base `zWrprKlRgxUJmSrueegNVsnN`; only `+0x90` = `0x14259a840` real, rest `ret`), and `0x145592cc0`
(base `yTIEdnOsXHaWrLaKbhVbPU`; all four pass slots `ret`). The engine therefore stores and drives the **FHQN
subobject (object start)**, whose vtable carries the real per-frame pass set — the earlier MT_MODEL pass candidates are
confirmed at the vtable level.

The common factory creates 38 of the 49; the backend-specific ones (MT_COMMAND, MT_TEXTURE, MT_SHADER, MT_MATERIAL,
MT_CONSTANTS, MT_GUI, MT_HOUDINI, MT_SIMPLYGON, MT_PROTOTYPE, …) are created elsewhere or not by that switch.

### 4.7 The frame function and the manager passes (installed exe, PROVEN)

The installed frame function is **`0x1422b9220`**, called from **`EndFrame 0x1422cb690`** at `0x1422cbd00`; the
engine object is **`[0x14746f0c8]`** (0x3c8 bytes, vtable `0x1455726c0`). The full entry/pre-marker flow, phase
markers and gating bytes are in `ANNO117-ENGINE-MAP.md` §5.4. The manager array is **`engine+0x90`**, 49
pointers, filled in **`0x1422b6310`** at `0x1422b6650..0x1422b666d` by calling engine vtable slot **`+0x30`**
(`0x1455726c0+0x30` = **`0x14235a470`**) for ids 0..48 and storing the result at `engine+0x90+id*8`. The
installed 49-name table is **`0x14556e630..0x14556e7b8`**.

| pass | slot | phase marker | call site |
|---|---|---|---|
| lifecycle | `+0x50`, `+0x58`, `+0x60`, `+0x68` | before `PRERENDER (MANAGERS)` | engine `vtable+0x40` = `0x1422b9940`, four 49-entry loops |
| A | `+0x70` | before `PRERENDER (MANAGERS)` | `0x1422b9298..0x1422b92ae` |
| B | `+0x90` | `PRERENDER: <MT_*>` per manager | `0x1422b9350..0x1422b938c` |
| C | `+0x98` | `POST_RENDER` | `0x1422b9580..0x1422b9599` |
| D | `+0xa0` | `RESET` | `0x1422b95e2..0x1422b95fb` |

The shared no-op target `0x140394bf0` is a bare `ret` (PROVEN), so unimplemented interface slots do nothing.
Managers therefore expose up to eight virtuals: the four lifecycle slots and the four frame slots.

### 4.7a All 49 `PRERENDER (MANAGERS)` entries (`+0x90`, installed exe, PROVEN)

The factory column is where the object in `engine+0x90+id*8` comes from: backend factory `0x14235a470` or
common factory `0x1422b5600`. The vtable is the primary used through the stored pointer. **Shared** means
`0x142525fe0`: it walks the vector at `this+8..+0x10` and calls `vtable+0x18` on each element (one helper object
per drawing step), nothing else. Stub means `0x140394bf0` (`ret`, no work). Addresses are installed-game
addresses.

| id | MT type | factory / object vtable | +0x90 target | What the PRERENDER call does |
|---:|---|---|---|---|
| 0 | MT_COMMAND | backend, `0x145570398` | `0x14238ae70` | Shared helper walk, then compacts vector `+0x68..+0x70`: calls element `vtable+0x10`; elements returning true are replaced by the last element and the count shrinks. |
| 1 | MT_STATISTICS | backend, `0x145570c28` | `0x142392510` | Shared helper walk; if main view `[engine+0x3c0] != 0`, sets byte `this+0x24 = 0`. |
| 2 | MT_BUFFER | backend, `0x145570538` (ctor `0x142387f10` -> `0x14a630800`) | `0x140394bf0` | Stub (`ret`). |
| 3 | MT_TEXTURE | backend, `0x145571020` (ctor `0x142601730`) | `0x142525fe0` | Shared helper walk only. |
| 4 | MT_SHADER | backend, `0x145570688` (ctor `0x142390580`) | `0x142390eb0` | Shared helper walk; advances pipeline waiting list `this+0x5f8` via `0x1423b3e50`; calls `0x142385220` on `[this+0x5f0]`; when idle and `[engine+0x320]-[obj+0xb8] >= 30000 ms` and `0x1424dfc20() != 1`, starts the pso_cache save job with `0x140420f40`; calls `0x1423b8320` on lists `+0x5f8` and `+0x208`. |
| 5 | MT_MATERIAL | backend, `0x145570808` (alloc 0x1f70, ctor `0x14258aef0`) | `0x142525fe0` | Shared helper walk only. |
| 6 | MT_CONSTANTS | backend, `0x145570ad8` (ctor `0x14238c320`) | `0x142525fe0` | Shared helper walk only. Its pre-marker `+0xF0` (`0x14238c600`) is called directly by the frame function (see §5.4). |
| 7 | MT_RAYTRACE | common, `0x145595b88` (ctor `0x1425c7640`) | `0x142525fe0` | Shared helper walk only; RT work is in the pre-marker `0x1425c97b0`. |
| 8 | MT_SESSION | common, `0x145595e78` (inline) | `0x1425d8810` | Shared helper walk; calls `0x142506f30` on `[[this+0x20]+0x90]`, `0x1423da480` on `[[this+0x20]+0x60]`; for the object at `[this+0x20]+0x78`, only in the main view and when `[0x1472e72f8]+0xa0` effect is ready, runs `0x142355ed0`, `0x1423560c0`, optionally `0x1423b5ae0` when `[obj+0xaa]&2`, clears `+0xaa`; finally calls `0x142459020` on `[[this+0x20]+0x70]`. |
| 9 | MT_LIGHT | common, `0x145598150` (ctor `0x142581110` -> `0x14ae3b910`) | `0x142525fe0` | Shared helper walk in `+0x90` only. Lifecycle `+0x60` = `0x142583130` uploads every active lamp into `+0x188` (point), `+0x1a0` (spot) and `+0x200` (area) vectors via `0x142584ec0` and calls `0x14251a530` to pack lists and build the 8,192-cell cluster grid; area lamps are local lights (`NumAreaLights`) with their own `cAreaLights` buffer, not points. See `data-loading-speed.md` E13/E13b. |
| 10 | MT_CAMERA | common, `0x14558e948` (inline) | `0x142525fe0` | Shared helper walk only. |
| 11 | MT_SCENE | common, `0x145595f68` (ctor `0x1425d6710` -> `0x14aef7fa0`) | `0x142525fe0` | Shared helper walk only. |
| 12 | MT_SHADOW | common, `0x145595d18` (ctor `0x1425e28a0` -> `0x14af2f510`) | `0x142525fe0` | Shared helper walk only. |
| 13 | MT_PHYSICS | common, `0x145596ed0` (inline) | `0x1425b0500` | Shared helper walk; waits for job `[this+0x60]` unless `[this+0x64]` is done (`[0x1472e65d0]` job queue, `0x1404204a0`/`0x140420b80`); walks map `+0x90` of active bodies, updates transforms/velocities, calls `0x14255cc30` and `0x1424ce3e0` (event kind `0xa6`), builds a quaternion via `0x142278020` into `+0x2c`, and maintains second map `+0xa0`. |
| 14 | MT_PARTICLE | common, `0x1455978f8` (ctor `0x14259de60`) | `0x14259fa00` | Shared helper walk; waits for jobs `[this+0x1fc]` and `[this+0x1f8]` in `[0x1472e65d0]`, then tail-calls `0x1425a4e30(this)` for the particle update. |
| 15 | MT_MODEL | common, `0x145597720` (ctor `0x142594710`) | `0x142525fe0` | Shared helper walk only; model uploads are done in the earlier `0x1425993e0`. |
| 16 | MT_PROP | common, `0x145597498` (ctor `0x1425c28a0` -> `0x14aecc600`) | `0x1425c4240` | Shared helper walk; reads session manager `[0x1472e7260]+0x20` and `[+0x70]`; when `this+0x190 != 0`, calls `0x1425c5800(this, rdx)`. |
| 17 | MT_CLOTH | common, `0x14558eab8` (ctor `0x1425301a0` -> `0x14acbb4f0`) | `0x142531300` -> `0x14acc1240` | Shared helper walk; if `this+0xa4 == 0`, waits for job `[this+0xa0]` in `[0x1472e65d0]` (`0x1404204a0`/`0x140420b80`) and sets `this+0xa4 = 1`. |
| 18 | MT_COLLISION | common, `0x14558e6e0` (ctor `0x142534ae0`) | `0x142525fe0` | Shared helper walk only. |
| 19 | MT_DECAL | common, `0x145598d88` (ctor `0x1425690a0`) | `0x14256a660` -> `0x14addb360` | Shared helper walk; if `this+0x6c == 0`, waits for job `[this+0x68]` in `[0x1472e65d0]` and sets `this+0x6c = 1`. |
| 20 | MT_GHOST | common, `0x145597cc8` (ctor `0x142578fe0` -> `0x14ae134c0`) | `0x142579b80` | Shared helper walk; uses the shared frame time budget (`[engine+0x3a8]` vs `+0x3b0`, 7 ms) to clean the ghost map at `+0xd0` (FNV key, freelist `+0xd8`, map `+0x88`), builds 0x40-byte records in vector `+0x2c0` via `0x14257aff0`, uploads the constant buffer named `Ghost Object Shader Params` (`0x14559b8c8`) via `0x1424703d0` at `+0x2d8`, and binds it through `0x1423cddc0`. |
| 21 | MT_DEBUG | common, `0x1455989a8` (ctor `0x142566ca0` -> `0x14adcab70`) | `0x142525fe0` | Shared helper walk only. |
| 22 | MT_CONFIG | common, `0x145599238` (ctor `0x142553270`) | `0x142525fe0` | Shared helper walk only. |
| 23 | MT_AMBIENT | common, `0x14558f320` (inline; size 0x70; global `0x1472e7208`) | `0x142525fe0` | Shared helper walk over vector `+8..+0x10` (empty at construction); slot `+0x20` releases GPU handles `+0x28..+0x68` (`0x142526020`); render commands 292/293 dump/load `data/base/graphics/effects/sky/dynamic_cubemap.dds` into `+0x30` (`0x142526130`/`0x1425264d0`); it is not the `amb_*.xml` reader (see `ANNO117-06-ATMOSPHERE.md` §10). |
| 24 | MT_SSAO | common, `0x145596348` (inline) | `0x142525fe0` | Shared helper walk only. |
| 25 | MT_PROBEGRID | common, `0x1455975c0` (ctor `0x1425bcc70` -> `0x14aeb75d0`) | `0x1425bdb70` | Shared helper walk; if byte `this+0x28` or `+0x29` is set, main view `[engine+0x3c0] != 0`, session `[0x1472e7260]+0x20 -> +0x98` exists, `this+0xc0 != 0` and `[obj+8] != 0`, calls `0x1425bf580` and `0x1425bf740`. |
| 26 | MT_SPRITE | common, `0x145596258` (inline) | `0x142525fe0` | Shared helper walk only. |
| 27 | MT_TERRAIN | common, `0x145595300` (ctor `0x1425f8930`) | `0x1425fb2d0` | Shared helper walk; in first pass `+0x3c1` calls `0x1425fed70` and smooths `this+0x160` (`0.1*step + 0.9*old`, `0x1451db860`); loops objects `this+0x318`, sends each `[obj+8]` to renderer `vtable+0x1a8` group `0x15`, clears bit 0 of `[obj+8]+0x48`; when the terrain/session flags pass, uploads two list ranges with `0x142600ee0`, records `+0x594/+0x596`, clears `+0x400` and `+0x418` vectors. |
| 28 | MT_SPLINE | common, `0x145596438` (inline) | `0x142525fe0` | Shared helper walk only; spline upload/draw is the pre-marker `0x1425f3f10`. |
| 29 | MT_STREET | common factory returns null | — | No pointer in the array; skipped by every loop. |
| 30 | MT_WATER | common, `0x145595640` (ctor `0x14260ab30` -> `0x14afa9dc0`) | `0x14260e6a0` | Shared helper walk; if `this+0x258 != 0`, calls `0x14257ddd0` on GUI manager `[0x1472e72b0]` with `[[this+0xf0]+8]` and appends a 512×512 quad at (4,4) via `0x14257e180` (4,4,512,512). |
| 31 | MT_INLANDWATER | common, `0x145598028` (`new(0x328)`, ctor `0x14257e590` -> scrambled `0x14ae2aef0`) | `0x142525fe0` | Shared helper walk only. The constructor cannot be read, the destructor (slot 0, `0x14257ea20`) can: it writes `0x145598028` to `+0` and `0x145598118` to `+0x20` (`0x14257ea39..0x14257ea4a`), clears the manager's global `[0x1472e72a0]` (`0x14257ea4e`) and frees members up to `+0x300`, inside the 0x328 bytes. The type data names one class for both tables, the second at offset 32. Its slots are those of the manager base `0x145597f38` (`+0x98` = `0x142392570`, `+0xa0` = `0x14238afc0`). Own slots: `+0x18` `0x14257eb10`, `+0x20` `0x14257f770`, `+0x28` `0x14257f8c0`, `+0x30` `0x14257f940`, `+0x50` `0x14257fd20`, `+0x70` (pass A) `0x14257f970`. |
| 32 | MT_SKY | common, `0x145596560` (ctor `0x1425ee8b0` -> `0x14af36190`) | `0x1425f0c90` | Sky-cube state machine/driver (also documented in `ANNO117-SKY-CUBE.md` §4–§5): requires `[0x1472e7278]+0x118` effect ready, `this+0x1f8` and `[0x1472e72e8]+0x410`; updates reflection/irradiance maps (`0x1425f17e0` `CreateReflectionMap`, `0x1425f2070` `ConvolveSkyIrradiance`), runs dirty-state transitions via `0x1425f1050`, sets RHI states (`+0x1a8`/`+0x1a0`), and updates intensity/result states. |
| 33 | MT_BORDERLINE | common, `0x14558edf8` (ctor `0x14252b690` -> `0x14ac9ceb0`) | `0x14252c860` | Runs only when bit 24 of `[engine+0x218] & ~[engine+0x21c]` is set. Shared helper walk; if vectors `+0x160/+0x168` or `+0x190/+0x198` are non-empty and `this+0x1ac == 0`, releases job `[this+0x1a8]` and sets `+0x1ac = 1`; calls `0x142300a70` on each `+0x160` element; tail-calls `0x14252d740`. |
| 34 | MT_MISC | common, `0x1455984e8` (ctor `0x142590e70` -> `0x14ae665a0`) | `0x142525fe0` | Shared helper walk only. |
| 35 | MT_ENVIRONMENT | common, `0x145598ac8` (ctor `0x142570cd0`) | `0x142572c70` | Shared helper walk; calls `0x142577bc0` (camera/frustum position state), then tail-jumps `0x142576ae0` (grass/terrain tile update: `Grass Tiles to Update`, `Visible Grass Tiles`, `Terrain node ...`). |
| 36 | MT_UNDISCOVERED | common, `0x145595768` (inline) | `0x142525fe0` | Shared helper walk only. |
| 37 | MT_DISTANCECLUSTER | common, `0x145598bf0` (ctor `0x14256d6a0` -> `0x14addf0c0`) | `0x14256df20` -> `0x14adf2170` | Shared helper walk (adds each element's return to qword `[0x147d899d6]`); if settings `[0x1472e71b0]+0x1ef != 0`, sends pointer `this+0x180` to renderer `vtable+0x1a8` with group `0x14`. |
| 38 | MT_POSTEFFECT | common, `0x145596fc0` (ctor `0x1425b3b90`) | `0x1425b6ae0` | Shared helper walk; binds effect `[this+0x598]`/`[+0x5b0]` through `vtable+0x10`; computes `this+0x861`; in main view calls `0x142644ca0(this+0x940)`, copies/advances `+0x970` and `+0x974` modulo 4; calls `0x1425bafe0(this, context mask)` (post-effect flags), `0x14264cb90([this+0xce0])`, then tail-calls `0x14240cc90(this+0x68)`. |
| 39 | MT_GUI | backend, `0x1455709c8` (ctor `0x14257cf70`) | `0x14257da00` | Shared helper walk; if `[this+0xa8]` is non-null, writes `[this+0x70]` (vertex/record count) to `[this+0xa8]+0x0c`. |
| 40 | MT_HOUDINI | common factory returns null | — | No pointer in the array. |
| 41 | MT_SIMPLYGON | common factory returns null | — | No pointer in the array. |
| 42 | MT_LOCALSHADOW | common, `0x145597db8` (inline) | `0x142525fe0` | Shared helper walk only. |
| 43 | MT_PROTOTYPE | common factory returns null | — | No pointer in the array. |
| 44 | MT_PHOENIX | common, `0x145596688` (ctor `0x1425ab6d0` -> `0x14ae76f10`) | `0x142525fe0` | Shared helper walk only. |
| 45 | MT_PATHTRACE | common factory case 45, only if `[0x1472e7210]` `vtable+0x108(2)` is true; returns object `+8`, vtable `0x1455967e8` | `0x140394bf0` | Stub (`ret`); when the device feature check is false the array slot is null. |
| 46 | MT_ANIMATION | common, `0x14558f1f8` (ctor `0x1425285c0` -> `0x14ac82280`) | `0x142529320` | Waits for job `[this+0x898]` (`0x140420b80`); advances clips `0x142528350`; updates sample/blend command lists `0x142526810`, `0x1425266c0`, `0x142526960`; walks groups `this+0x80..+0x88`, uploads blend commands (`this+0x890`, rounded to 32 bytes) and sampling commands (`this+0x860`, rounded to 16 bytes) through renderer `vtable+0x138` (see `ANNO117-OPTIMIZATION-MAP.md` §3.4). |
| 47 | MT_POLYGON | common, `0x1455972c8` (inline) | `0x142525fe0` | Shared helper walk only. |
| 48 | MT_GRADIENT_CIRCLE | common, `0x145598278` (inline) | `0x14257c0d0` | Shared helper walk; if main view `+0x3c0`, `[this+0x98]` and byte `[this+0xa8]` are nonzero, packs the 0x98-byte records at `+0x28..+0x30` into 0x70-byte elements (adding `+0x84/+0x88` fields), uploads `Gradient Circle Buffer` (`0x14559c928`) via `0x1424703d0`, clears `+0xa8`, frees the temporary vector. |

Counts: 22 shared-helper rows (3,5,6,7,9,10,11,12,15,18,21,22,23,24,26,28,31,34,36,42,44,47), 2 stub rows
(2,45), 21 per-manager rows, 4 null rows (29,40,41,43), none unknown. Checked in the exe 2026-12-26: `vtable+0x90` of all 45 rows
that have an object holds the function named here; what each function does was not checked again. The three old shared targets
`0x142524e90`/`0x142391440`/`0x142389e90` are from the older build; in the installed exe the shared PRERENDER
path is `0x142525fe0`.

## 4.8 `MT_SESSION` = `rd3d::CSessionManager` (INFERRED, field-level evidence)

This is the render engine's **session manager**, not the gameplay `CGameSessionManager`.

- **Construction:** common factory id `0x08` (`MT_SESSION`, §4.5): `new(0x50)`, inline initialisation, vtable
  `.?AVfIGRiLNHJwoLOgWhRrqBqB::vftable{for .?AVFHQNTnkSSwVvYuv}`, published at global **`0x1472e19d0`**
  (PROVEN). The factory zeroes `[result+0x20 .. +0x49]`, which covers the session vector at `+0x30..+0x40` (empty).
- **`rd3d::CSessionManager::CreateSession`** = `sub_14ad9f370` (`0x14ad9f370..0x14ad9f63b`, PROVEN): allocates a
  session object with a **runtime-computed size** `0xb7dbc44f + [0x154f6490c]` (the constant is obfuscated; its
  runtime value is UNKNOWN), initialises `+0x18` = arg2, `+0x20` = 0x64, `+0x24` = 1.0f, calls
  `sub_142477d30(session, arg3, arg4)` for the session setup, and on success appends the session pointer to the
  manager's vector at **`+0x30/+0x38/+0x40`**; on failure it calls `ReleaseSession` and returns null. Logs
  `"Created session ID {}:'{}'\n"`.
- **`rd3d::CSessionManager::ReleaseSession`** = `sub_1425d7a60` (`0x1425d7a60..0x1425d7de5`, PROVEN): logs
  `"Current session '{}' is still active. Deactivating for delete.\n"` and `"Deleting session '{}'\n"`, removes the
  session from the vector, and is called by the engine destructor `sub_1423592c0` through `sub_1422b6330`.
- **Why MT_SESSION = CSessionManager (INFERRED):** the type enum name is `MT_SESSION`; factory id 8 creates a
  0x50-byte object whose only initialised region matches the vector the two methods use; the method-name strings
  carry `rd3d::CSessionManager`. The methods are not in an RTTI vtable (BN finds no vtable refs), so they are
  reached through a manager interface table, not C++ virtual dispatch.

## 4.9 `rdgs::CGameSessionManager` — interface table and session event flow

This is the gameplay session manager (source `GameSession\Manager\Session\GameSessionManager.cpp`), distinct from
the render-engine `MT_SESSION` (`rd3d::CSessionManager`, §4.8).

- **Interface table `0x1457101c0`** (PROVEN slots; no code or data reference to the table itself exists, so it is
  reached by a base+index dispatch whose base is UNKNOWN):
  slot 0 = `StartSession` `0x143180360`, slot 1 = `0x143181190`, slot 2 = `0x143181ea0`, slot 3 = `0x143182940`,
  slot 4 = `0x143182d20`, slot 5 = `0x143183110`, slot 6 = `0x146512318`, slot 7 = `0x1431f05e0`; slots 8+ are the
  bare-`ret` stub `0x140394bf0`.
- **Proven methods:** `StartSession` `sub_143180360`, `SpawnStartShips` `sub_14317d6b0`,
  `SpawnRivalLateActivationStartShips` `sub_14317e340`, `OnStartShipSpawned` `sub_14319be40`, plus the
  `HasNeverBeenEntered` path `sub_14319c1f0` — all carry `rdgs::CGameSessionManager::<Method>` strings and the source
  path (PROVEN).
- **`StartSession` flow (PROVEN):** calls virtual `[manager_vtable+0x208]()` (a state/getter), then virtual
  `[*(manager+0x68) + 0x10]()` on the session object at `+0x68`, builds the participant/GUID string
  (`"[INVALID GUID] (0)"` fallback, format `"%hs (%i)"`), constructs the event name
  **`rdgs::events::SessionLoadedEvent`**, and dispatches it through the handler list obtained via
  `sub_1403f3d60(&list, &data_1474c84c0)` — entries are 4 qwords, handler called as `[entry+0x18](entry, &event)`.
  It logs `"Event {}, Participant {}"` (`0x14318053e`).
- **Owned state (proven fields):** `+0x68` = session object pointer; the manager's own vtable has at least slot
  `+0x208`. Consumer functions: `sub_14317f150` calls `OnStartShipSpawned`, `sub_143180750` calls the
  `HasNeverBeenEntered` path; both are part of the session peer/spawn flow.
- **Construction NOT FOUND (evidence of absence):** no reference to the interface table and no class vtable reference
  was located, and a second session interface table **`0x145712520`** (same method family: `0x143181190`,
  `0x1431319d0`, `0x143131850`, `0x143182d20`, `0x143183110`, `0x146511dd0`, `0x143132ce0`, …) also has **zero code or
  data references**. The interface methods are referenced only by these unreferenced tables, so the rdgs
  `CGameSessionManager` interface appears **not to be instantiated in this build** — the session implementation in use is
  the render engine's `MT_SESSION` = `rd3d::CSessionManager` (§4.8). Construction is therefore NOT FOUND with evidence
  of absence, not merely missing.
- **Method-table evidence (measured):** only `StartSession` has a qword pointer in the image (slot 0 of
  `0x1457101c0`). `SpawnStartShips`, `SpawnRivalLateActivationStartShips`, `OnStartShipSpawned` and the
  `HasNeverBeenEntered` path have **no pointer slots anywhere** — they are direct calls, so the class is not fully
  virtual and its construction cannot be reached through a method table. The interface table itself has no direct
  code or data reference (one misaligned `.trace` pointer `0x14794f790 -> 0x145710165` into the region), so it is
  indexed with a base+offset from a table base that is still UNKNOWN.

### 4.10 Engine-array fill in the installed exe (PROVEN)

The manager array **is filled statically** in **`0x1422b6310`** (engine init, called from `0x14046653e`). The loop
`0x1422b6650..0x1422b666d` calls engine vtable slot **`+0x30`** for ids `0..48` and writes the result with
`0x1422b665c: mov [rsi+rdi+0x90h], rax` (`rsi` = engine, `rdi` = 8*id). The concrete `CreateManager` is
`0x14235a470` (ids 0..6 and 39 explicit, otherwise tail-call to common factory `0x1422b5600`). The older note that
no static writer exists and that the fill was runtime-only is withdrawn for the installed exe; the earlier
addresses `sub_1422b80f0`, `sub_1422b8810` and the `0x145569390` name table belong to the older build.

## 5. First four concrete targets (chosen by engine impact)

1. **`CTextureManager`** — resource pipeline. **Construction found:** factory `sub_142359340` id 3 -> `new(0x2110)` ->
   constructor `sub_1426005e0` (own strings `CTextureManager`, `0x142600684…`) -> globals **`0x1472e1a78`**
   (primary, ctor-published) and **`0x1472e1938`** (factory registration) (PROVEN).
   Per-frame update `sub_1423915c0` (`0x1423915c0..0x14239176e`; at `+0x78` of the class's primary vtable
   `0x14556bae8`, BN's synthetic table view lists it as `0x14556bb38` slot 5) reads the very fields
   the constructor initialises (`+0x2098`, `+0x20a0`; decompiler indices `[0x413]`/`[0x414]`) and flushes its queues through `sub_142393440` -> the
   `CTextureManagerFS` loader `Initialize` `sub_1423923c0` / `LoadTexture` `sub_1423917f0` (FS interface at vtable
   `+0xE0` = `0x14556bbc8`: `LoadTexture` at `+0xF8` = `0x14556bbe0`, request entry `sub_1423927f0` at `+0x108` =
   `0x14556bbf0`; PROVEN). **No separate `CTextureManagerFS` object was found**; the FS methods operate directly on
   the `CTextureManager` layout (`+0x60`, `+0x20d8..+0x20e0`, `+0x20f0..+0x2108`, all inside the 0x2110-byte object),
   so `CTextureManagerFS` is **implemented by `CTextureManager`** (base/interface, INFERRED from the field evidence)
   and its "constructor" is the `CTextureManager` constructor `sub_1426005e0` (FS vtable/interface at `+0xE0`,
   `TextureUsageList` at `+0x60`). The caller that fills a request is NOT FOUND.

   **Global instance consumers (measured):** the **primary consumer global is `0x1472e1a78`** — the constructor
   `sub_1426005e0` stores the instance there (`data_1472e1a78 = result`) and the destructor clears it; **293 functions**
   reference it (831 load sites) and 172 of them call one of the texture slots (`+0x108`, `+0x110`, `+0xF8`, `+0x118`),
   i.e. this is the pointer the engine actually uses. `0x1472e1938` is only the device factory's registration copy
   (written by `0x142359559`, cleared by `sub_142391480`, one more reference from the relocated ghost-IB allocator
   `sub_14acc8010` with `GhostIBAllocator16`/`GhostIBAllocator32`) — no texture-request path goes through that copy.
   The constructor also publishes `0x147469618` (an object from `j_sub_14a04b180`) and clears `0x147469610`; the
   destructor clears all three.

   **Slot-call shape (measured):** of the 831 `mov reg,[0x1472e1a78]` sites, **none** calls a texture slot directly
   off the loaded register within 60 bytes. Consumers either pass the manager as an argument or obtain it through the
   host manager lookup (`sub_1422bc780`), which is why the request creator cannot be found by a global-load → slot-call
   match.

   **Second texture entry family (PROVEN):** the synchronous **load-by-path** `sub_142602b60`
   (`0x142602b60..0x1426032bf`) hashes the UTF-16 path with FNV-1a 64, probes the texture cache at
   `CTextureManager+0x1748`, and on a miss calls virtual `+0x110` (thunk `0x142392b60` → `0x14a4f3510`, a 0x198-byte
   texture-object constructor). The terrain material-map loader `sub_1423fa4b0` uses it for its `matid`/`matalpha`
   maps — see `resources/ANNO117-TEXTURE-RESOLVER.md` §2.1.

   **FS interface handle (PROVEN).** The factory stores the secondary interface table **`data_14556bab8`** at
   `manager+0x2090` (destructor restores it; the decompiler shows this as `arg1[0x412]` because `arg1` is
   `int64_t*`). That table carries the FS entry points at `+0x128` = `LoadTexture` `0x1423917f0`, `+0x138` = request
   entry `0x1423927f0`, `+0x140` = load-by-path `0x142392b60`, and the job-side entries `+0x0` = `0x1423ccc04`,
   `+0x8` = `0x142392860`, `+0x10` = `0x142392870`. The primary-vtable slice at `+0xE0` (`0x14556bbc8`) has **zero
   direct references** — clients use the `+0x2090` handle, not the vtable slice.

   **Queued-request flush (PROVEN).** `sub_1423931f0` (`0x1423931f0..0x142393436`) walks the request vector at
   `+0x20a8..+0x20b0` (stride 0x60), moves ready entries into `+0x20c0`, gates on a **20 MB** budget
   (`[*(*0x240 + 8) + 4] - 0x1400000`) and each entry's size at `+0x50` (flag at `+0x48`), then submits a job through
   `sub_140420e70(task 8, fs_handle, …)`. The submitter invokes the FS handle's **`+0x8`** slot
   (`(*(*arg3 + 8))(arg3)` = `0x142392860`), so the load runs on the job side; the direct entries
   (`+0x128`/`+0x138`/`+0x140`) are used elsewhere. The client that *creates* the requests is still UNKNOWN.

   **Queue init and staging (PROVEN).** The factory zeroes `+0x20a8` (`0x1423594ff`), the destructor clears it
   (`0x1423914e1`), and `LoadTexture`'s `lambda_3` operator `sub_142391d50` references the same field
   (`0x142391d2d`) — so the FS-side lambda stages entries into the very queue the flush later drains. That closes the
   manager-internal loop (stage → drain → job).

   **Request vector has no producer (measured, NOT FOUND).** With the corrected byte offsets, the request vector at
   `+0x20d8` is touched only by: the factory zeroing it (`0x142359529`), the destructor clearing it (`0x1423914c9`),
   and the update reading it (`0x142391646/0x1423916d4/0x1423916f7`). No instruction anywhere pushes an entry into it
   (a push would need a `lea`/`mov` into `[mgr+0x20d8]`; none exists in the manager's code). Consequence: the queued FS
   request path (`+0x138`) is **not exercised** by the shipped engine code — every proven acquisition goes through the
   synchronous load-by-path `sub_142602b60` (`+0x110` allocation + object vtable `+0x70` init). The external producer is
   therefore NOT FOUND with evidence of absence, not merely missing.

   **Proven object surface** (manager instance = `arg1` of the update; offsets from the decompiled reads):

   | offset | meaning (PROVEN by use) |
   |---|---|
   | `+0x60` | **TextureUsageList** sub-object, constructed by `sub_1423fe900` (`0x1423fe900..0x1423fed1f`; vtable `.?AVEZkHSOCZJRpRhdvprmXsRPYG::vftable`, named lock **`TextureUsageListLock`**, own lists at +0x38/+0x78/+0xd0). The request entry `sub_1423927f0` inserts a request into it via `j_sub_14a6eb840(arg1+0x60, request)` (PROVEN field link) |
   | `+0x2090` | FS interface table pointer `data_14556bab8` (`arg1[0x412]` in the decompiler), set by the factory at `0x1423594e1..0x1423594e8`; slots `+0x128` LoadTexture, `+0x138` request, `+0x140` load-by-path |
   | `+0x20` | secondary vtable pointer `0x14556bc50`, set by the factory (`0x1423594d6..0x1423594dd`) |
   | `+0x20a0` | byte mode (decompiler index `[0x414]`): set -> flush the `+0x20f0` queue directly; clear -> move `+0x20d8` entries to `+0x20f0` |
   | `+0x2098` | pointer appended to a global vector during the deferred path (decompiler index `[0x413]`) |
   | `+0x20d8..+0x20e0` | request vector, stride 0x60 (decompiler index `[0x41b]`), moved into the `+0x20f0` queue |
   | `+0x20f0..+0x2100` | pending/upload vector, stride 0x60 (decompiler index `[0x41e]`) |
   | `+0x20a8..+0x2108` | **four 0x18-byte vectors** at `+0x20a8`, `+0x20c0`, `+0x20d8`, `+0x20f0` (each begin/end/cap; zeroed by the factory at `0x1423594ff..`), plus the budget at `+0x2108`; entries are 0x60 bytes. The flush `sub_1423931f0` drains the first and fills the second; the deferred path moves `+0x20d8` into `+0x20f0` |
   | `+0x2108` | integer budget counter, decremented by each request's `+0xa4` size (same `(v-1) <= 0x95fffff` clamp as the loader) |
   | `+0x1748` | **texture cache map**: key = 64-bit FNV-1a of the UTF-16 path, value = texture object (probed and inserted by `sub_142602b60`; PROVEN) |
   | `+0x1788` | **secondary map**: key = FNV-1a of the texture object's `+0x70` key string, same value (PROVEN from the second `sub_1423b9b30` insert) |
   | `+0x1ab0` | **residency index**: ordered set/tree of texture objects keyed by object pointer (inserted via `sub_1403ec600` + a tree walk comparing node `+0x20` to the object pointer) — the eviction/usage order (PROVEN structure, semantic INFERRED) |
   | `+0x1a28..+0x1a88` | **four vectors of 0x18 bytes each** (begin/end/cap), destroyed by `eh vector destructor iterator(&arg1[0x345], 0x18, 4)` in the destructor `sub_142600b30`. The load-by-path entry appends to element 0 when `arg4 = 0` and element 1 when `arg4 = 1` (the materialmap `matalpha`/`matid` split); elements 2/3 serve other texture classes (UNKNOWN which). |

   Request-path status: the request entry `sub_1423927f0` (FS interface `+0x108`) inserts the `TextureLoadRequest`
   into the `TextureUsageList` at `+0x60`, then calls `Initialize` (`sub_1423923c0`); the per-frame update drains two
   0x60-stride queues through `sub_142393440`/`Initialize`. The **caller** that creates a request from a
   model/material is still NOT FOUND. Negative cross-check: of the 108 functions containing a
   `call [reg+0x108]` site, none loads the engine global `0x147469840`, the host global `0x147469fd8`/`0x147469818`,
   or reads `[+0xa8]` (MT_TEXTURE slot of the engine manager array) — so the entry is called with a texture-manager
   pointer obtained through another route (`tools/binja/scans/cross_108.py`; 188 sites -> 108 functions -> 0 candidates).

   The per-frame update also calls `sub_1426019d0(arg1, …)` before any request work (UNKNOWN semantics) and a virtual
   `(*(*arg1+0x150))` (UNKNOWN slot owner). The two request vectors and the budget are the manager's *owned state*.

2. **`CTerrainManager`** — world. **Construction found:** factory `sub_1422b44d0` id `0x1b` -> `new(0xe40, 0x40)` ->
   constructor **`sub_1425f77e0`** (own name string `rd3d::CTerrainManager::CTerrainManager`, `0x1425f8060`),
   primary vtable **`0x145590a40`**, secondary table `data_1455909b0` at `+0x20`. Proven methods
   `AddHeightAdjustmentDirtyRect`, `LoadMaterialSet`; users `0x1425f8060`, `0x1425fccff`, `0x142d26542`. The ctor
   initialises a float `1.0` at `+0x40` and three containers (`+0x48`/`+0x50` …). Which vtable slot is its per-frame
   update is UNKNOWN (slots 0/3/4/5 = `0x1425f8170`/`0x1425f84e0`/`0x1425f91d0`/`0x1425f99c0`; none references a
   `TerrainManager` string). Terrain object ownership and dirty-rect propagation remain UNKNOWN.
3. **`CGameSessionManager`** — lifecycle/scheduling. 11 proven method names including session start/resume/close
   and peer events; missing: the session object it owns and the tick entry.
4. **`CSessionRandomManager`** — deterministic simulation. Method `Init` (once), so the seed/stream state is the
   anchor for reproducing random-driven placement/spawning; missing: the state layout and every consumer.

## 6. Open questions

- Are the 309 names the complete manager set? Names that never appear as ASCII (hash-only, UTF-16, reflection) are
  not in the corpus; the count is a lower bound (PROVEN by method, UNKNOWN as a total).
- The two switch factories are found (§4.5) and the frame function that consumes the 49 manager slots is found
  (§4.7). Still missing: the **dispatcher** that supplies the type id and stores each created object at
  `engine+0x90+id*8`, and therefore the startup creation order and the exact subobject pointer per manager.
- The `Anno8MS` source paths prove module names, not the include/dependency graph; the graph must come from the
  constructors' call arguments, not from the paths.
- Manager update threading: 117's scheduling layer is not traced, so no claim about which manager runs on which
  thread is made here.

## 7. Rebuild

```
python -I tools/run_limited.py -- python -I tools/re-scan/managers/manager_census117.py \
    research/anno117/engine/tables/ANNO117-MANAGERS.tsv --exe tools/Anno117.exe
```
