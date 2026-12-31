# Anno 1800: how a fire incident is shown

Decoded 2026-12-24 in the analysed `Anno1800.exe` and the shipped data. PROVEN unless a line says otherwise.
Nothing here is evidence for Anno 117; its own is `docs/anno117/engine/fire-incident.md`.

**Where the fires stand**

- Placing: 0x140ed2b10, called by `rdgs::IIncident::AddEffect` 0x140ac2de0, by 0x140ac3930, and by the festival
  props 0x140797430.
- It takes the building's dummies named "FireDummy" (string object 0x1462c2e38), further ones through 0x140d59e30,
  shuffles them, and uses count x (1 - UnusedDummyPercentage), at least one (+0x48; skyscrapers +0x5c).
- The local x axis of the dummy decides the list: does it look up by more than 0.707 (double 0x14550d9d0, compared
  at 0x140ed2ffa), then "Horizontal" (+0x18) with a further quarter turn, else "Vertical" (+0x00). "General"
  (+0x30, the smoke) comes to each. Names: table 0x1452d1690, read by 0x14227a0c0. One of a list is picked by
  weighted chance (0x140ed4210).
- With UseDummyScale the scale is the dummy's extents.x x 2.
- Without dummies, or with DummyFallbackUsage 2: a grid of SpawnBlockSize over the bounds, moved by chance
  (RandomBoundsPercentage), Scale 0.5, with "Horizontal" and "General".
- Shipped dummies: 86 ifo files with 200 of them, 175 upright and 25 turned; they share no direction.
- Asset 2001025 lists `fire_vert_01`, `fire_01` and `fire_smoke_01` under `data/graphics/effects/city_incidents/fire`.
  No sparks.

**How large they burn**

- The effect's object gets damage = intensity / 100 x 255: at the start in 0x140ed2b10, on every change in
  0x140ac28c0. DAMAGE_TRANSFORM of the effect files makes the flames larger with it.
- `TickInfectedBuildings` 0x140abf3d0 changes the intensity in steps, after a random time between two limits
  (0x140ac2a50): up by its rate to a limit, down while it is fought or heals. At 0: `RemoveBuilding` 0x140abb310,
  then `RemoveEffect` 0x140ac33d0.
- Shipped values of the fire: IntensityBaseInterval 5000 to 15000 ms, IntensityLimit 100, IntensityIncreaseRate 5,
  DefaultIntensity 25, chance to grow 50, to heal 5 (+10), IntensitySelfHealRate 0.025, ProtectedTime 60000.

**Used by the viewer**: the burning hole of the slicing tool (`app/burn_fire.py`) takes the effect files, the choice
by direction and the growth by damage. A building's own incident is not shown (engine-work-plan item 22).
UNKNOWN: AreaIncidentManager, and how a fire spreads from house to house; not read.

## IncidentManager (RJH), AreaIncidentManager (QNJ) and all incident kinds (job 22, 2026-12-27, installed exe + shipped data)

All addresses are in the installed `Anno1800.exe` (`tools/Anno1800.exe`, 430,808,600 bytes; the Steam
`Anno 1800\Bin\Win64\Anno1800.exe` is the same size) and verified in its bytes with
`anno_research 1800 short/code/bytes/schema`. PROVEN unless marked INFERRED, UNKNOWN or NOT FOUND.
No Anno 117 value is used.

### 22.1 Classes, RTTI, factories, vtables

| Class | RTTI (TypeDescriptor -> name) | COL | vtable (`vtable-8` value) | other tables / bases | created and size |
|---|---|---|---|---|---|
| `rdgs::CIncidentManager` | `0x1460402d8` -> `0x1460402e8` `".?AVRJH"` | `0x1455ba610` | `0x1450eadd8` (`0x1450eadd0` = `0x1455ba610`) | `0x1450eaf90` (RKL: `0x146040c40` -> `0x146040c50` `".?AVRKL"`), `0x145054540` (CBJ), `0x145054be0` (CBK) | `0x1408993d0`, 280 (`0x118`); factory case 64: `0x1402a555f B9 18 01 00 00 mov ecx,118h`, `0x1402a5564 E8 FF 03 13 04 call 0x1443d5968`, `0x1402a5573 E8 58 3E 5F 00 call 0x1408993d0` |
| `rdgs::CAreaIncidentManager` | `0x14602f0d0` -> `0x14602f0e0` `".?AVQNJ"` | `0x1455ab530` (`01 00 00 00 00 00 00 00 00 00 00 00 d0 f0 02 06 ...`) | `0x1450d6f48` (`0x1450d6f40` = `0x1455ab530`) | `0x1450d2728` (QND: COL `0x1455ab508` -> `0x14602eee0` -> `0x14602eef0` `".?AVQND"`), `0x1450d1cd8` (CJN: COL `0x1455acb38` -> `0x145f45a40` -> `0x145f45a50` `".?AVCJN"`) | inline in factory case 19: `0x1402a6439 B9 88 00 00 00 mov ecx,88h`, 136 bytes; rtti table at `0x1402a6492 lea rax,[0x1450d6f48]` / `0x1402a6499 48 89 07 mov [rdi],rax` |

Both are created by the game-session constructor / manager factory `0x1402a4d80` (switch on `i16(arg2)`):
case 64 at `0x1402a555f..0x1402a5586` and case 19 at `0x1402a6439..0x1402a650f`.
Common manager header from both constructors (`CIncidentManager` bytes `0x1408993e6..0x14089942c`):
`+0x00` vptr (written four times: `0x145054be0` at `0x1408993df`, `0x145054540` at `0x1408993e9`,
`0x1450eaf90` at `0x140899410`, final `0x1450eadd8` at `0x140899422`), `+0x08` name pointer
(`0x1450ddc90` "IncidentManager" / `0x1450cb298` "AreaIncidentManager"), `+0x10` 15 (`0x0f`) for
IncidentManager, 19 (`0x13`) for AreaIncidentManager (`0x1402a646c 48 C7 47 10 13 00 00 00`),
`+0x18` byte 1, `+0x20` 0, `+0x28` byte 0, `+0x30` 0, `+0x38` 0.

Vtable slots of `CIncidentManager` (`0x1450eadd8`, 52 entries; base table `0x1450eaf90` has 51):
slot 0 `0x140899540` (destructor), slot 1 `0x140899620` (unregisters session events),
slot 3 `0x140899730` (registers session events and callbacks), slot 14 (`+0x70`) thunk `0x140899d40` ->
`0x1408a10c0` (input/event callback over incidents), slot 21 (`+0xa8`) `0x14089d0c0` (save),
slot 23 (`+0xb8`) `0x14089d5e0` (broadcast to incidents in `+0x70` list through vt19),
slot 24 (`+0xc0`) `0x14089d630` (broadcast vt20), slot 36 (`+0x120`) `0x14097e5a0` returns 64,
slot 37 (`+0x128`) `0x140899d50` (debug UI panel "Incidents", texts "Incidents disabled", "Debug Draw
Incidents", "Check Start Incident at Island", "Continue Incidents", "Despawn Riot March"),
slot 48 (`+0x180`) `0x140899b10` (per-tick update: calls `0x1408a05c0`, ticks/finishes incidents,
per-type timers `0x14089f980` and `0x1408a0e10`), slot 51 (`+0x198`) `0x1416fe1d0`.
Named non-virtual-visible methods: `TickResolverDistribution` `0x1408a0e10` (called from slot 48),
`CreateIncident` `0x1408a3340`, `CreateEmptyIncident` `0x1408a41e0`, `CheckStartNewIncident` `0x14089f3d0`,
`ExecuteIncidentExplosion` `0x14089d980`, `TriggerPaMSy` `0x1408a45c0`.

Vtable slots of `CAreaIncidentManager` (`0x1450d6f48`, 49 entries):
slot 0 `0x14079d6d0` (destructor), slot 21 `0x14079d8c0` (writes `"militaryTakeoverProgress"` to
area save data with `0x140099720`), slot 23 `0x14079d910` (iterates current area list via `0x1407c94a0`),
slot 36 `0x1407d4c90` returns 19 (6 bytes `B8 13 00 00 00 C3`), slot 37 `0x14079d9c0` (initialises the
per-kind map entries and the "Active Incidents" debug/UI text, calls `0x1407a0190` / `0x1407a0310`),
slot 45 `0x1407d1d50` sets `[this+0x38]=arg2` (area pointer), slot 46 `0x14079d7e0` (island-war check,
calls `CheckStartNewIncident`). Other methods: `TickResolverDistribution` `0x14079e4d0` (called from
`0x1409332ba` in `0x140933290`), `SetResolverNeedUpdate` `0x14079f3b0` (all kinds) and `0x14079f600`
(one kind), `CalculatePossibleNewFighters` `0x1407a04b0`, trace helper `0x1407d5cd0`.
Accessor `0x1408995c0` returns `q[current area + 0x238]` (the IncidentManager used by callers; when the
area/session is invalid it returns 0).

### 22.2 Structures and fields

`CIncidentManager` (280 bytes, `0x1408993d0` bytes):

| offset | type | meaning (proven by writer/readers) |
|---|---|---|
| `+0x00` | ptr | vptr `0x1450eadd8` |
| `+0x08` | ptr | "IncidentManager" string object/ptr `0x1450ddc90` |
| `+0x10` | qword | 15 (`0x0f`) |
| `+0x18` | byte | 1 |
| `+0x20`, `+0x30` | qword | 0 |
| `+0x28`, `+0x38` | byte | 0 |
| `+0x3a` | word | 0 |
| `+0x3c` | qword | 0 |
| `+0x44` | int | 0 |
| `+0x48` | qword | 0 (copied from `[0x14510c9f8]`, proven 0) |
| `+0x50` | word | `0xffff`; `+0x52` byte 0 |
| `+0x54` | int | 0 |
| `+0x58` | byte | low 3 bits cleared (`0x14089952f 80 61 58 F8`) |
| `+0x60` | qword | 0; next tick time (used by `0x1408a0e10`) |
| `+0x68..+0xac` | unordered_map A | mask `0x1f` at `+0x68`, sentinel node at `+0x70` (allocated 32 bytes), buckets `+0x80`, load/mask `+0x98=7`, `+0xa0=8`; key = incident ID (`int` at node `+0x10`), value = incident pointer at node `+0x18` (lookup `0x1408a32a0`) |
| `+0xa8` | int | NextIncidentID, starts 0; incremented in `CreateEmptyIncident`; saved as `"NextIncidentID"` by `0x14089d0c0` |
| `+0xb0..+0xd0` | 5 ptrs | 5 incident pools, created by `0x140ac4010` (pool wrappers vtables `0x1451046e0`, `0x145104688`, `0x145104630`, `0x1451045d8`, `0x145104580`; free-list at pool `+8/+0x10/+0x18`); pools allocate `0x200`-byte objects for kinds 0,2,3,4 and `0x2e0` for kind 1 (stride seen in `0x140ac4300` / `0x140ae29b0`) |
| `+0xd8..+0x118` | unordered_map B | mask `0x1f` at `+0xd8`, sentinel `+0xe0`, buckets `+0xf0`, `+0x108=7`, `+0x110=8`; key = `(u16 kind, u16 player/participant)` at node `+0x10/+0x12`; node `+0x18` = next allowed time, node `+0x20` = float accumulated bonus chance (`0x14089f980`) |

`CAreaIncidentManager` (136 bytes, inline ctor `0x1402a643e..0x1402a650f` + `0x1407db010`):

| offset | type | meaning |
|---|---|---|
| `+0x00` | ptr | vptr `0x1450d6f48` |
| `+0x08`, `+0x10` | ptr/qword | "AreaIncidentManager" `0x1450cb298`, 19 |
| `+0x18` / `+0x20` / `+0x28` | byte/qword/byte | 1 / 0 / 0 |
| `+0x30`, `+0x38` | qword | 0; `+0x38` is set to the area object by slot 45 `0x1407d1d50` |
| `+0x40` | int | 0, island-war check counter (incremented in `0x14079d7e0`) |
| `+0x48..+0x84` | unordered_map | mask `0x1f` at `+0x48`, sentinel at `+0x50`, buckets `+0x60`, `+0x78=7`, `+0x80=8`, 16 buckets built by `0x14005a420`; key = `u16 kind` at node `+0x10`; node/value 120 bytes allocated in `0x1407db010` (bytes `0x1407db0e5` alloc 120, `0x1407db101 w[r1+10h]=key`, `0x1407db131 i[r1+28h]=-1`, `0x1407db138 b[r1+2ch]=1`, `0x1407db146 i[r1+70h]=0`, `0x1407db14a b[r1+74h]=0`) |

Entry fields read by the area code: `+0x10` kind (key), `+0x18` storage of a small vector of active
incident IDs (inline for <=2, heap pointer at `+0x18` for >2), `+0x24` element count (`0x14089ee1a`,
`0x14079e761`, `0x1408a0a50`), `+0x28` int serial (init -1, set at `0x1408a0b68`), `+0x2c` bool
"resolver need update" (init 1; set by `0x14079f3b0` and `0x14079f600`: `0x14079f5e0 C6 40 2C 01`,
`0x14079f90e 48 8B 08 / 0x14079f911 40 88 71 2C`), `+0x30..+0x6f` sub-object initialised by
`0x140738260`, `+0x40` int used as population/count factor, `+0x70` float percentage factor, `+0x74`
bool unlocked (`0x1407a00c0`: `b[t3+0x74]`; `0x14079fd20`: `f[t3+0x70]`); writers of `+0x40/+0x70` not
followed (UNKNOWN).
`SetResolverNeedUpdate(this)` `0x14079f3b0` iterates the map list and writes byte `+0x2c = 1` to every
entry; `0x14079f600(this, kind, flag)` does map lookup/insert and writes `[entry+0x2c] = flag`.

`rdgs::IIncident` base object (ctor `0x140ab8e00`, init `0x140ab9280`, base size `0x200`):

| offset | type | meaning (proven) |
|---|---|---|
| `+0x00` | ptr | vptr (base table `0x145104e90`, RTTI SEN: COL `0x1455cd548` -> `0x146050490` -> `0x1460504a0` `".?AVSEN"`) |
| `+0x08` | u16 | creation param word 0 (`0x140ab94fb 66 89 47 08`) |
| `+0x0a` | u16 | creation param word at `[arg4+2]` (`0x140ab9503`) |
| `+0x10`, `+0x18` | qword | creation params `[arg4+8]`, `[arg4+0x10]` (`0x140ab9513`, `0x140ab950b`) |
| `+0x20..+0x23` | 4 bytes | creation params `[arg4+0x18..0x1b]` (`0x140ab951b..30`) |
| `+0x28` | u16 | player/participant ID, default `0xffff` (`0x140ab8fae`), set from area `+0x4e` in `0x140ab955a` |
| `+0x2c` | int | IID, default -1 (`0x140ab8f49 89 46 2C FF FF FF FF`), set by `CreateEmptyIncident`; `+0x30` u16 areaID (`0x140ab94f4`), `+0x32` u16 kind index 0..4 (`0x140ab8f50`) |
| `+0x34` | bool | escalated flag (set at `0x140abad8d b[arg1+34h]=1`) |
| `+0x38` | ptr | list container (allocated 32-byte head) |
| `+0x48` / `+0x4c` | int | area sum (+`0x140aba6da`), maximum building count (`0x140aba72e`) |
| `+0x50`, `+0x58` | ptr | infected-buildings list head/first node (allocated by `0x1407384d0` at `0x140ab8e89`); list size at `+0x60` (read at `0x140ab9256`, `0x140abaa45`, `0x140abbc46`; INFERRED to be the active infected-building count from those uses); nodes hold an entity ref `+0x10` and object `+0x18` |
| `+0x90`, `+0xd0` | containers | two proximity/update lists (`0x1407384d0` at `0x140ab8eaa/ecb`, cleared in OnStop with `0x140738aa0`) |
| `+0x110..+0x12f` | fields | first/second building OID qwords at `+0x110/+0x120`, `+0x128` int, `+0x12c` word (chosen index), `+0x118` OID qword (`0x140abb372`) |
| `+0x138` | byte | selects PaMSy event 134 vs 135 in `0x1408a17b0` (`0x1408a1943`) |
| `+0x140/+0x148` | ptr | vector of 0x70-byte proximity entries (cleared in OnStop) |
| `+0x158` | int | removal/serial counter (`0x140abbc38`) |
| `+0x160..+0x16f` | 4 floats | initialised `0x7f7fffff`, `0x7f7fffff`, `0xff7fffff`, `0xff7fffff` (`0x140ab8f07..25`) |
| `+0x170..+0x17c` | q/int | `+0x170` qword default 0, `+0x178` int (introspection result of vt4) |
| `+0x180..+0x1bf` | map | nearby-building map, constructed `0x1407c9630` (`0x140ab8f36`) |
| `+0x1c0..` | container | constructed `0x1400d2d80` (`0x140ab8f43`) |

Incident kinds (`0x140ac4300` by kind index, second arg; `0x140ab8e00` called first, vtable stored after):

| kind | config asset | class / RTTI | vtable (COL -> name) | object stride |
|---|---|---|---|---|
| 0 | `FireIncident` 2001025 | SEM | `0x145104b78` (COL `0x1455cd520` -> `0x146050460` -> `".?AVSEM"`) | `0x200`, pool case 0 `0x140ac4650` |
| 1 | `RiotIncident` 2001040 | `CIncidentRiot` SEX | `0x145104a58` (COL `0x1455cd4f8` -> `0x146050738` -> `".?AVSEX"`), 35 slots; extras at `+0x100/+0x108/+0x110` = `0x140ac68c0`, `0x140ac7fd0` (`ChangeMobState`), `0x140ac8330` | `0x2e0`, `0x140ae29b0` (`0x140ae2a17 q[v3]=v3+2E0h`) |
| 2 | `IllnessIncident` 140585 | SEW | `0x145104950` (COL `0x1455cd4d0` -> `0x146050708` -> `".?AVSEW"`) | `0x200`, pool case 2 `0x140ac4583` |
| 3 | `ExplosionIncident` 141655 | `CIncidentExplosion` SEV | `0x145104c80` (COL `0x1455cd4a8` -> `0x1460506d8` -> `".?AVSEV"`), slot 25 `+0xc8` = `0x140ac3af0` (`OnBuildingAdded`), slot 4 `+0x20` = `0x140ac3ae0` | `0x200`, pool case 3 `0x140ac44c3` |
| 4 | `ArcticIllnessIncident` 142753 | SEU | `0x145104d88` (COL `0x1455cd700` -> `0x1460506a0` -> `".?AVSEU"`) | `0x200`, pool case 4 `0x140ac4403` |

Building component `808` (`0x328`) = incident-infectable state on a game object (read through
`object.vt3(object, 808, 1)`; class fields at `0x14103f7e0`, `0x140abf3d0`, `0x14103fb20`):
`+0x08` game object pointer, `+0x18` property entity (passed to `0x14202ca90` to get the building's
`IncidentInfectable` config), `+0x1c8` int active incident IID (`-1` none; `0x14103f863`), `+0x1cc` u16
active kind (`0xffff` none; `0x14103f85c`), `+0x1d0` f32 intensity (`0x14103f8a6`), `+0x1d4` f32,
`+0x1d8` f32 debuff/timer, `+0x1dc` int tick counter, `+0x1e0` action/flag bits, `+0x1e8` qword next tick
session time, `+0x1f8` f32 chance, `+0x214` byte action 0..3, `+0x218` f32 random roll, `+0x21c` f32
chance, `+0x220` f32 total; per-kind protection deadline qword at `+0x30 + kind*88` (`0x14103fc9f`:
`q[arg2*88 + arg1 + 0x30] >= session clock` blocks infection).

### 22.3 Shipped configuration, readers and defaults

`GeneralIncidentConfiguration` asset has `GUID 2001023` (`assets.xml` line 703319 template, 703968 GUID;
the only one in 5,150,941 lines; the four scenario `assets.xml` files have no incident template).
Its values (lines 703322-703960): `IncidentTypesConfig` maps `Fire -> 2001025`, `Riot -> 2001040`,
`Illness -> 140585`, `Explosion -> 141655`, `ArcticIllness -> 142753`; `BonusIncidentChance 0.5`;
`ProgressConfig` per age (`EarlyGame TotalIncidentLimit 2`; `EarlyMidGame TotalIslandIncidentLimit 1`;
`MidGame 2`; `LateMidGame 3`; `LateGame 3`; `EndGame 3`, each with `PerIncidentConfig/Illness` or
`Explosion` `TargetInfectionFactor_DEPRECATED` 70..100); `ParticipantIncidents` all `allowIncidents 1`;
`PerRegionUnlocks` per region with `RegionIncidentUnlock` 140595/140596/140597 and population unlock
items; `AdditionalShipFireIncidentEffects` GUIDs 1401, 1402, 1403, 1407, 1408, 1409 (`assets.xml` 703678).
Reader `0x142253f60` / `0x142253230` (33 tags; `schema 0x142253f60`): `IncidentTypesConfig/Config` array
at `+0x10` (5 dwords), `BonusIncidentChance` `+0x24`, `ProgressConfig`, `ParticipantIncidents/allowIncidents`
bool at `+0x1c0` (indexed by participant ID), `PerRegionUnlocks`, `IncidentTypesPositiveText` `+0x770`,
`ShipIncidentTickRate` `+0x788`, `AdditionalShipFireIncidentEffects` vector, `IncidentCommunication`,
`HighIncidentRiskThreshold` `+0xaa8`, `SubRiskFactor` `+0xaac`, `NewspaperEffectFactor` `+0xab0`,
`IncidentRiskThresholds/RiskChanceThreshold` `+0xab4`. Getter helpers: `0x14202c190` returns the general
config struct from the asset; `0x14202c290` the incident-kind config; `0x14202cf90` the Riot config;
`0x14202ca90` the building `IncidentInfectable` config; `0x14202c590` the `IncidentEffectConfiguration`
property block.

Per-kind assets (each exactly one in `assets.xml`; `templates.xml` lines 40158-40274 define the
templates):

| kind (asset, line, GUID) | Standard / icons / text | key `Incident` values | own kind block | `IncidentEffectConfiguration` |
|---|---|---|---|---|
| `FireIncident` 2001025, line 699274, GUID 2001025 | IconFilename `data/ui/2kimages/main/icons/icon_incident_fire.png`; InfolayerIcon 500307; ResolveInfolayerIcon 500308; text "Fire" LineID 25920 | InfectionBaseIntervalMax 40000; Attractiveness Base 0 / Escalated -50; ShipIncidentDefaultDebuff 192004; ShipIncidentSpreadChance 0; ResolverConfigurationPerRegion: Moderate/Colony01 `ci_fire_story_02.cfg` (right `ci_fire_story_01.cfg`, left `ci_fire_story_03.cfg`), Arctic `ci_arctic_fire_story_02/01/03.cfg`, Africa `data/dlc06/.../ci_fire_story_02/01/03.cfg`; DangerUnsafeExtents 1, DangerSafeExtents 3; escalation RequiredActiveInfections 10/12/16/22/32/44; InfectableCountDependentConfig threshold curves (100..4000); Murmur IncidentFire / Arctic_IncidentFire | `IncidentFire`: BombardmentFireChance items (HP 50..90 -> 10, 30..50 -> 25, 20..30 -> 50, <=20 -> 75), DamagePerFireTick 20, FireTickRateMs 3000 | Vertical `fire_vert_01.cfg` UseDummyScale 1 PathSkyscraper `fire_vert_01_skyscrapers.cfg`; Horizontal `fire_01.cfg` UseDummyScale 1 PathSkyscraper `fire_01_skyscraper.cfg`; General `fire_smoke_01.cfg` UseDummyScale 1; Fallback SpawnBlockSize 2, RandomBoundsPercentage 75, Scale 0.5; DummyFallbackUsage DUMMY_OR_FALLBACK |
| `RiotIncident` 2001040, line 699872, GUID 2001040 | IconFilename `icon_incident_riot.png`; InfolayerIcon 25000101; ResolveInfolayerIcon 2001104; text "Riot" LineID 25921 | InfectionBaseIntervalMax 40000; Attractiveness 0 / -30; ShipIncidentSpreadChance 0; Resolver stories `ci_riot_story_01.cfg` with SpawnPlace DEMAGOGUE (right `ci_riot_story_03.cfg`, left `ci_riot_story_02.cfg`; Africa dlc06); FeedbackDangerReaction IGNORE; escalation 10/12/16/22/32/44; Infectable curve 100..4000; Murmur IncidentRiot | `IncidentRiot`: MobSizeBase 70, MobSizeMax 150, MobSizeIncreaseRate 10, MobInfolayerIcon 25000101, MobRioterAsset 2001155, MobSoundAsset 222233, MobAvgInfectionTime 90000, MobSpawnDefinition items (spawn/despawn 7/3, 15/10, 20/15), RiotMoveOutInterval 90, IslandWarFirstCheckPercentPoint 70, IslandWarAdditionalCheckCount 10, MobInfectFactors Fire 1.5 / Explosion 2 | Vertical 4 files `riot_banner_vertical_short02_v1/v2/v6/v3.cfg` MinHeight 1; Horizontal 3 files `riot_banner_horizontal_short_02/03/05.cfg` (first two MinHeight 1); no General; no FallbackConfig/Unused fields -> defaults UnusedDummyPercentage 0.5, Skyscraper 0.65, DUMMY_ONLY |
| `IllnessIncident` 140585, line 700302, GUID 140585 | IconFilename `icon_incident_diseases.png`; InfolayerIcon 500309; ResolveInfolayerIcon 500310; text "Illness" LineID 25922 | InfectionBaseIntervalMax 30000; Attractiveness 0 / -50; ShipIncidentSpreadRadius 50; ShipIncidentDefaultDebuff 192986; ShipIncidentDefaultDuration 600000; ShipIncidentSpreadChance 1; ShipIncidentSpreadCooldown 30000; Resolver stories `ci_illness_story_01.cfg` (right `ci_illness_story_04.cfg`, left `ci_illness_story_03.cfg`; Africa dlc06); FeedbackDangerReaction WALK_AWAY; DangerUnsafeExtents 2, DangerSafeExtents 4; escalation 10/13/18/25/36/50; Infectable curve 100..4000; Murmur IncidentIllness / Arctic_IncidentIllness | `IncidentIllness`: MoveOutInterval 60 | Horizontal `data/graphics/effects/city_incidents/illness/ci_plague_green_01.cfg`; General same `ci_plague_green_01.cfg`; UnusedDummyPercentage 0.9; Fallback SpawnBlockSize 4, Scale 1; DummyFallbackUsage DUMMY_AND_FALLBACK |
| `ExplosionIncident` 141655, line 700687, GUID 141655 | no IconFilename/InfolayerIcon; text "Explosion" LineID 25923 | Attractiveness Base 0 / Escalated -50; ShipIncidentSpreadRadius 0, SpreadChance 0, SpreadCooldown 36000000; FeedbackDangerReaction IGNORE; InfectableCountDependentConfig one empty item; no ResolverConfigurationPerRegion | `IncidentExplosion`: DamageAndFireSpreadDelay 2800 | Horizontal `data/graphics/effects/city_incidents/explosion/ci_explosion_01.cfg`; Fallback SpawnBlockSize 4, RandomBoundsPercentage 50, Scale 1; DummyFallbackUsage DUMMY_AND_FALLBACK |
| `ArcticIllnessIncident` 142753, line 703076, GUID 142753 | no IconFilename; InfolayerIcon 116111; ResolveInfolayerIcon 116112; text "Arctic Flu Incident" LineID 35218 | BuildingData overrides IntensityIncreaseRate 2.5, IntensitySelfHealRate 0.01, ProtectedTime 120000, IntensitySelfHealBaseChance 3; InfectionData Min 30000 Max 60000; ShipIncidentSpreadRadius 0, SpreadChance 0; Resolver story Arctic `ci_arctic_illness_story_01.cfg` only; FeedbackDangerReaction WALK_AWAY; DangerUnsafeExtents 2, DangerSafeExtents 4; escalation 25 all stages; Infectable curve (initial 0.4 at 0, 0.5 at 10, ..., target 0.86/0.93 at 400/270); HasOwnSessionTimer 1; SessionTimerCooldown 180000; IntervalMin 60000; IntervalMax 120000; Murmur Arctic_IncidentIllness | `IncidentArcticIllness`: ArcticMoveOutInterval 120 | Horizontal `data/graphics/effects/city_incidents/illness/ci_plague_purple_01.cfg`; UnusedDummyPercentage 0.9; Fallback SpawnBlockSize 4, Scale 1; DummyFallbackUsage DUMMY_AND_FALLBACK |

`properties.xml` defaults (lines 13534-14089): Group `Incident` has `GeneralIncidentConfiguration`
`BonusIncidentChance 0.25`, `Incident` defaults BuildingData `IntensityBaseIntervalMin 5000`,
`IntensityBaseIntervalMax 15000`, `IntensityLimit 100`, `IntensityIncreaseRate 5`,
`IntensitySelfHealRate 0.025`, `ProtectedTime 60000`, `DefaultIntensity 25`,
`IntensitySelfHealBaseChance 5`, `IntensityIncreaseBaseChance 50`, `IntensitySelfHealBlockingTicks 5`,
`IntensityAdditionalSelfHealChance 10`; InfectionData 10000/15000; StartBuildingSelection
InfectionChancePercentile 75, MinPoolSize 5; Attractiveness -3/-6; ShipIncidentSpreadRadius 8,
SpreadChance 50, Duration 60000, Cooldown 10000; IncidentInfectable defaults (lines 13913-14040):
`Explosion` core damage 200, outer radius 2, outer damage 25%, check min 5 / max 25; `Infectable`
per-kind Base/Escalated false, communication names; `IncidentInfectionChanceFactors` per kind;
`PerIncidentProximityEffect` per kind (distance 2, debuffs 2.5/5/7.5 at intensity 30/60/90);
`Incident*IncreaseBase 100`; IncidentIllness MoveOutInterval 30; IncidentRiot MobSizeBase 50,
MobSizeMax 200, MobSizeIncreaseRate 25, MobInfectionTime 30000, MobAvgInfectionTime 180000,
MobMaxDistance 20, MobSizeInitial 5, IslandWarFirstCheckPercentPoint 80,
IslandWarAdditionalCheckCount 5; IncidentEffectConfiguration DummyEffectInformation
UnusedDummyPercentage 0.5, UnusedDummyPercentageSkyscraper 0.65, DummyFallbackUsage DUMMY_ONLY.

Readers and struct offsets (verified with `schema`/`short`/`bytes`):
- Incident base reader `0x142276430` (59 tags): `IncidentType`, `IncidentMurmur_DEPRECATED`,
  `IncidentInfolayerIcon`, `ResolveInfolayerIcon`, `BuildingData` (nested `0x142274390`),
  `InfectionData` (Min/Max), `StartBuildingSelection` (`InfectionChancePercentile`, `MinPoolSize`),
  `IncidentAttractiveness` (`BasePerBuilding`, `EscalatedPerBuilding`), `ShipIncidentSpreadRadius`,
  `ShipIncidentDefaultDebuff`, `ShipIncidentDefaultDuration`, `ShipIncidentSpreadChance`,
  `ShipIncidentSpreadCooldown`, `InfectionChanceSourceNameMapping`, `ResolverConfigurationPerRegion`
  (nested `0x142274cd0`: `ResolverConfigs` items reader `0x142274720` with `FileName`, `Weight` `+8`,
  `SpawnPlace`; `FreeSpaceSpawn` reader `0x142274aa0` `ChunkSize`, `NeededSize +4`,
  `SearchDistanceScale +8`, `MinimumSpawnNumber +0xc`, `MinUnitDistance +0x10`,
  `MaxSpawnPerChunk`; `ResolverNextToCarSpawnRight` `+0x30`, `...Left` `+0x38`),
  `FeedbackDangerReaction`, `DangerUnsafeExtents` `+0x364`, `DangerSafeExtents` `+0x368`,
  `IncidentEscalationPerProgress/RequiredActiveInfections` `+0x36c`, `InfectableCountDependentConfig`
  items 12 bytes `{MinInfectableCount, TargetInfectionFactor, InitialInfectionFactor}`,
  `HasOwnSessionTimer` `+0x3a0`, `SessionTimerCooldown` `+0x3a8`, `SessionTimerIntervalMin` `+0x3b0`,
  `SessionTimerIntervalMax` `+0x3b8`, `SessionIntervalBonusChance` `+0x3c0`, `IncidentMurmur`.
- `BuildingData` reader `0x142274390`: offsets from `schema`: `IntensityBaseIntervalMin` (base),
  `IntensityBaseIntervalMax +0x08`, `IntensityLimit +0x10`, `IntensityIncreaseRate +0x14`,
  `IntensitySelfHealRate +0x18`, `ProtectedTime +0x20`, `DefaultIntensity +0x28`,
  `IntensitySelfHealBaseChance +0x2c`, `IntensityIncreaseBaseChance +0x30`,
  `IntensitySelfHealBlockingTicks +0x34`, `IntensityAdditionalSelfHealChance` (computed/no offset shown).
- `IncidentFire` reader `0x14227d2f0`: `DamagePerFireTick rdi+0x28` (`0x14227d832`),
  `FireTickRateMs rdi+0x2c` (`0x14227d845`); `BombardmentFireChance` items 12 bytes
  `MinHitPointPercentage`, `MaxHitPointPercentage`, `FireChance`.
- `IncidentRiot` reader `0x142284ea0` (28 tags): `MobSizeBase +0x10`, `MobSizeMax +0x14`,
  `MobSizeIncreaseRate +0x18`, `MobFeedbackHideRadius +0x1c`, `MobInfolayerIcon +0x20`,
  `MobRioterAsset +0x24`, `MobSoundAsset +0x28`, `MobInfectionTime +0x30`,
  `MobAvgInfectionTime +0x38`, `MobSpawnDefinition` items 8 bytes
  `{InfectedBuildingsSpawn, InfectedBuildingsDespawn}`, `MobMaxDistance +0x58`,
  `RiotMoveOutInterval +0x5c`, `MobSizeInitial +0x60`, `IslandWarFirstCheckPercentPoint +0x64`,
  `IslandWarAdditionalCheckCount +0x68`, `MobInfectFactors/Factor +0x6c`.
- Readers in the second text section (`.text1`; bytes readable and verified): `IncidentIllness` `0x15838d5a0` (`MoveOutInterval -> arg1+0x10`;
  bytes `0x15838d5a0 48 89 5C 24 08 57 48 83 EC 20 ...`), `IncidentExplosion` `0x158389390`
  (`DamageAndFireSpreadDelay -> +0x10`), `IncidentArcticIllness` `0x158380220`
  (`ArcticMoveOutInterval -> +0x10`).
- Building `IncidentInfectable` nested `Explosion` reader `0x14227de10`:
  `ExplosionCoreDamage` `+0x60` (folder base), `ExplosionCoreRadius +0x64`, `ExplosionOuterRadius +0x68`,
  `ExplosionOuterDamagePercentage +0x6c`, `DamageExplosionChance +0x70`, `DamageExplosionCheckMin +0x74`
  (field offsets shown by schema as `+0x0/+4/+8/+c/+10/+14` inside the nested struct; `0x14089da5c` uses
  the parent pointer `+0x60..+0x6c`). `0x14103fb20` tests building's `Infectable.<kind>` bool at
  config `+0x10 + kind*16` (`Base`) and `+0x11 + kind*16` (`Escalated`), and comp maps kind to priority
  rank: Fire 4, Riot 1, Illness 3, Explosion 5, ArcticIllness 2 (higher rank cannot be replaced by a
  lower/equal one).
- `IncidentEffectConfiguration`: serializer `0x14227a9d0` calls reader `0x14227a0c0` on the
  `DummyEffectInformation` block. Direction names table `0x1452d1690` = `0x1452cfde0` "Vertical",
  `0x1452cfdf0` "Horizontal", `0x1450c4688` "General" (`0x14227a14d`, `0x14227a160` loop 3 times,
  `0x14227a120 lea rax,[rcx+rcx*2]` × 8 = 24-byte vector). Lists at `+0x00` (Vertical, 24-byte
  vector), `+0x18` (Horizontal), `+0x30` (General). 32-byte item reader `0x142279510`/`0x142279d80`:
  `Path +0x00`, `MinHeight +0x08` (float), `Weight +0x0c` (int, default 100), `UseDummyScale +0x10`
  (bool, default 0), `PathSkyscraper +0x18`; bytes `0x142279559 lea r8,[rbx+8]`, `0x14227956c lea
  r8,[rbx+0Ch]`, `0x14227957f lea r8,[rbx+10h]`, `0x1422795a8` string ptr `+0x18`. Then
  `UnusedDummyPercentage` `+0x48` (f32, default 0.5; `0x14227a206`), `FallbackConfig`:
  `SpawnBlockSize +0x4c`, `RandomBoundsPercentage +0x50`, `Scale +0x54` (`0x14227a257/26b/27f`);
  `DummyFallbackUsage` word `+0x58` (`0x14227a417 66 45 89 6C 24 58`, parsed from string table
  `0x1452d29a0`: 0 `0x1452cd1f0` "DUMMY_ONLY", 1 `0x1452cd200` "FALLBACK_ONLY", 2 `0x1452cd210`
  "DUMMY_AND_FALLBACK", 3 `0x1452cd228` "DUMMY_OR_FALLBACK"; default from properties = DUMMY_ONLY);
  `UnusedDummyPercentageSkyscraper +0x5c` (f32, default 0.65; `0x14227a42c`). The placement function
  holds the DummyEffectInformation base in `r15` (`[r15+58h]` at `0x140ed34d6`), while its property
  wrapper from `0x14202c590` has a 0x10-byte header (vectors at r2+0x10/0x28/0x40).

### 22.4 Lifecycle: start, spread, evolution, stop

**Per-tick manager** `0x140899b10`: first calls `0x1408a05c0` (area/participant context update),
then walks the `+0x70` incident list: `r14=incident`, `[rax+50h]` virtual call returns
`i[incident+0x60]` (`0x14039f580` is 4 bytes: `mov eax,[rcx+60h]`; this is the infected-building list
count). If nonzero it calls virtual slot 4 (`[rax+20h]`) with arg 0: base `0x140ab9120` runs
`TickInfectedBuildings 0x140abf3d0`, `0x140abd920(incident,1,1)`, `0x140abfd70`, session/area update
checks and returns old intensity; Riot uses override `0x140ac57a0`; Explosion uses `0x140ac3ae0`.
If `i[incident+0x60] == 0`, the incident is collected and after the walk `0x1408a17b0(manager, incident, ...)`
stops/frees it. Next it loops kinds 0..4 for the current participant and calls `0x14089f980(manager,
kind, participant)` to run the per-kind session timers (map `+0xd8`); a triggered timer calls
`0x14089fd30` (start roll, see below); finally `TickResolverDistribution 0x1408a0e10` runs
(protected by manager `+0x58` bit 1 and `+0x60` resolver tick time: `0x1408a0e3b..eaa`).
`0x14089d0c0` (save) writes `NextIncidentID` at `+0xa8` and serialises both maps.

**Starting an incident**
1. `0x14089f980` checks `ParticipantIncidents.allowIncidents` at general config `+0x1c0 + participant`,
   per-region/progress limit from `0x1408a0480` (`i[(stage*5+kind)*32 + general +0x270]`, stage from
   region config `0x142026190` `+0x18`), area eligibility `0x140783790`, and the per-kind timer in map
   `+0xd8`: key `(kind, participant)` at node `+0x10/+0x12`; if session clock `v1 < node+0x18` return;
   if `0x14f46bd50(progress, participant, kind)` nonzero set next time to
   `v1 + random(SessionTimerIntervalMin..Max)` (config `+0x3b0/+0x3b8`); otherwise roll
   `0x141fa9690(rng, 0, 100)` against the kind's chance (`0x1408a0310` result) and either call
   `0x14089fd30` then set next time with `SessionTimerCooldown +0x3a8` + random interval, or add
   `SessionIntervalBonusChance +0x3c0` to node `+0x20` and set next time without cooldown. If no node
   exists it is inserted with time `v1` (`0x140916df0`). Exact chance sign/branch labels in `0x14089f980`
   are as coded at `0x14089fba3..0x14089fc9d`.
2. `0x14089fd30` (called from `0x14089fc52`, and trace `0x1409abdf0`) builds a candidate list of
   buildings for the kind (`0x1409bab90`, `0x14025fd30`, strings; 24-byte entries) with weights; rolls a
   random `0x141fa9690(rng,0,count-1e-6)` cumulative; for a candidate checks the area entry chance
   `0x14079fd20(areaMgr, kind)` (entry `+0x70`); on success calls `0x1408a01d0(manager, kind, id)`.
3. `0x1408a01d0(manager, kind, areaID_or_candidate)` calls `0x1408a1e50(manager, u16(arg3),
   u16(arg2 kind))`: loads general config 2001023, per-kind asset, config struct `0x14202c290`, builds
   a weighted candidate list of buildings whose component 808 passes `0x14103fb20(buildingComp, kind, 0)`
   (filters non-infectable, priority, protection), then picks one by cumulative weighted RNG
   (`0x140909150`, `0x1409630d0`) and maps back to the game object (`0x14088a570`). `0x1408a01d0` reads
   the word at building `IncidentInfectable` config `+ kind*16 + 0x12` into the creation-param block
   (`s_38` at `0x1408a024d`, `s_36` = `0x140894680(r1)` at `0x1408a0252`, flags) and calls
   `CreateIncident`. Third argument is the areaID from `CheckStartNewIncident` / `0x14089fd30`.
4. `CreateIncident 0x1408a3340(manager, areaID, building, kind, params*)` (callers: `0x14089ef26` in
   `0x14089ed20`, `0x1408a02d5` in `0x1408a01d0`): validates building/area/game state
   (`q[0x1462d6e30] != 0/8`), calls `CreateEmptyIncident 0x1408a41e0(manager, area, areaID, kind,
   params)`; logs `"IID: {}, Area: {}, OID: {}, Type: {}, Spread: {}, Communication: {}"` via
   `0x14094a920`; finds the new incident `0x1408a32a0(manager, iid)` and checks `w[iid+0x32] == kind`;
   `AddBuilding(r7, building, 1)`; fires session event (`0x1415d7370`), notifies via
   `0x14096d8b0`/`0x140c56420(...,45,...)`; returns IID or -1.
5. `CreateEmptyIncident 0x1408a41e0`: asset 2001023 (`0x1408a4231 mov edx,1E887Fh`), general config
   `0x14202c190`, type list `i[config + kind*4 + 0x10]` (`0x1408a42a6`), kind asset ->
   `0x14202c290` config, `0x1407db010(areaManager+0x48, &out, &kind)` ensures the area map entry;
   increments `manager+0xa8` (`NextIncidentID`, starts 0; first IID 0; `-1` on failure);
   `0x140ac4300(manager+0xb0, kind)` takes an object from the kind's pool (0x200 or 0x2e0 bytes);
   `0x140ab9280(incident, iid, areaID, params)` initialises; inserts into manager map `+0x68`
   (`0x140924dd0`); logs `"New incident: {}, areaID {}"`; if kind config byte `+0x24 == 1` calls
   `0x1408a0a50(manager, areaID, kind)` (takes an area-map slot number, writes entry `+0x28`, puts the
   IID into the entry's active-ID vector at entry `+0x18/+0x24`); calls `0x14079f600(areaManager, kind, 1)`
   to mark resolver update.
6. **Riot during island war** (special start path): area manager slot 46 `0x14079d7e0` checks area
   `b[area+0x230]`, calls `0x140b0deb0(area, &home_8, &home_10)`, reads Riot config `0x14089f290`
   (`IslandWarFirstCheckPercentPoint +0x64`, `IslandWarAdditionalCheckCount +0x68`): threshold
   `v1 = p+0x64 - p+0x64 / p+0x68 * areaMgr+0x40` for attempt > 0; if `home_8 * 100 <= v1`
   increments `areaMgr+0x40` and calls `CheckStartNewIncident 0x14089f3d0(manager, areaID)` (the
   exact meaning of `home_8/home_10` is UNKNOWN, the formula is PROVEN at `0x14079d857..8a2`).
   `CheckStartNewIncident` is Riot-only: checks general allowIncidents `+0x1c0+participant`,
   `0x14089e2d0(participant, 1, participant)`, `0x14089e660(manager, areaID, 1)`,
   `0x1407a00c0(areaMgr, 1)` (entry `+0x74` unlocked), rolls `0x141fa9690(rng,0,100)` against
   `0x14079fd20(areaMgr,1)` (entry `+0x70` chance) and calls `0x1408a01d0(manager, 1, areaID)` when
   `roll < chance`.

**Adding a building** `IIncident::AddBuilding 0x140aba110(incident, building, force)` (called from
`CreateIncident`, `0x14089ed20`, `0x140ac6d5b` Riot, `0x140ac68c0`, tests):
- rejects if `building==0`; gets building component 808 (`vt3(...,808,1)`).
- checks `0x14103fb20(component808, kind, escalated)` (`0x14103fb20`: general allowIncidents, building
  component 347 `+0x10 & 0x40` blocks, priority rank map, per-kind protection deadline
  `q[kind*88+component+0x30] >= sessionClock`, then `Infectable.<kind>.Base/Escalated` at config
  `+0x10+kind*16`). If force or allowed, proceeds.
- if incident has no recording OID sets `+0x118 = building+0x28`; records first/second OID `+0x120`;
  picks one of 16 chance sources by weighted `0x14103e430` into `+0x12c`; area of building from
  component 274 (`bld bounds`, `+0x48` area sum, `+0x4c` max) (`0x140aba68e..72e`).
- sets building's component 808 via `0x14103f7e0(comp, building, incident, f[home_20+0x48],
  i[home_20+0x34])` at `0x140aba7fc` (the two values are read from building/incident data at
  `home_20`): writes `+0x1c8` IID, `+0x1cc` kind, `+0x1d0` intensity (`0x14103f8a6`), `+0x1d4` extra,
  `+0x1d8` 0, `+0x1e0` flags, etc.
- if `count+0x60 < i[regionProgress+... +0x36c]` (escalation requirement) increments the list/counters
  `0x140ac2a50` (next intensity tick) and `0x140ac2700` (proximity effect, see below), and returns.
  Otherwise (count >= RequiredActiveInfections) sets `+0x34 = 1`, publishes the escalation event
  (call `0x1401edfa0(0x1462c1b88, iid)`), calls virtual `vt27` and
  `addSample`/`0x1408a45c0(137, kindAssetID, ..., participant)` PaMSy event, then continues.
- appends building to list `+0x50` (`0x140ae11d0`), builds `s_7f0` entity ref; if created a new effect
  list via `0x140ac2a50`/`0x140ac2700`; gets building component 331 (if any) and initialises its
  `+0x28 = +0x18`, if `[comp+0x30]` and current area clock sets controller time with
  `0x140d56890(comp, i[[0x1462da328]+r18*4+0x4e4], time)` (`0x140aba8ad`); sets component 338
  flag by kind;
  calls `AddEffect` `0x140ac2de0(building, q[r40]+0x18, kind)` where `r40` is the per-incident effect
  record map `0x1407dda20(incident+0x180, &key, &building->+0x28)`; then virtual `vt25(incident,
  building)` and `vt30(incident, building)`; logs `"Add Infection. IID {}, Type {}, ObjID {}, force {}"`.
- `0x140abb210(incident, building, arg3)` is the one-building removal wrapper used by Explosion
  OnBuildingAdded, damage callbacks and `0x1408a0d90` (finds the building record in incident's list and
  calls `RemoveBuilding 0x140abb310`).

**Placing / removing visual effects** `IIncident::AddEffect 0x140ac2de0(building, record, kind)`:
- gets general config 2001023 (`0x140ac2e24 BA 7F 88 1E 00`), kind asset ID
  `r13d = i[general + kind*4 + 0x10]` (`0x140ac2e40 44 8B 6C B9 10`); gets building component 808
  (`0x140ac2e49 BA 28 03 00 00`) and reads active intensity from component `+0x1d0` if active kind
  matches; `mode = (kind == 3) ? 2 : 0`: bytes `0x140ac2e6d 45 33 FF xor r15d,r15d`,
  `0x140ac2e70 B8 02 00 00 00 mov eax,2`, `0x140ac2e75 83 FF 03 cmp edi,3`,
  `0x140ac2e78 44 0F 44 F8 cmove r15d,eax`;
  calls `0x140ed2b10(building, kindAssetID, mode, intensity, record)` at `0x140ac2eac` (bytes
  `E8 5F FC 40 00`; args: rcx=building, edx=r13 kindAssetID at `0x140ac2ea6`, r8d=r15d mode at
  `0x140ac2ea3`, xmm3=intensity at `0x140ac2ea0`, stack=record).
- if kind == 1 (Riot) and `0x140128970` enabled: publishes `events::BuildingDecorationAddedEvent`
  (`0x140ac2f38..`), then `0x140231d10`/`0x14026b970`/`0x14026dcd0` builds a list of nearby objects
  whose building config word `w[cfg+0x12]` is 3 or 14 (`0x14026de39..3f`), resolves each via
  `0x140885340`/`0x14088a570(...,127)` and calls `0x140ed2b10` on each with the same kind config/mode 0
  (`0x140ac3362`).
- publishes `0x1400d2f00` event set (session event); returns.
- `IIncident::RemoveEffect 0x140ac33d0(building, record, kind)`: for kind 1 publishes
  `events::BuildingDecorationRemovedEvent` and for each record posts render message
  `0x141c58c50(thread slot, 8 or 9, objectID)` (bytes, `0x140ac38d7`), then clears record.
- `0x140ed2b10` placement (extends lines 8-20 above; `0x14202c590` gets effect config wrapper):
  - reads building asset/`q[arg1+0x30]` (`0x140ed2ba1 48 8B 79 30`); resolves dummy group
    `"FireDummy"` from the `.fc`'s group map: `0x140ed2c2e 48 8B 0D 13 02 3F 05` (size at
    `0x1462c2e48`), `0x140ed2c35 48 8D 05 FC 01 3F 05` (inline SSO `0x1462c2e38`),
    `0x140ed2c3c cmp qword [0x1462c2e50],0x10`, `0x140ed2c5b call 0x140cace80` (group lookup by exact
    key). So **all incident kinds use the building's `FireDummy` dummies**, not kind-specific names.
  - if building component 285 exists with non-empty list (`0x140ed2d2f` kind 285 = skyscraper helper),
    `unused = [r15+0x5c]` (UnusedDummyPercentageSkyscraper) and `0x140d59e30` adds numbered
    `FireDummy_*` dummies/extra lists; else `unused = [r15+0x48]` (UnusedDummyPercentage)
    (`0x140ed2d1b F3 41 0F 10 7F 48`, `0x140ed2d41 F3 41 0F 10 7F 5C`).
  - shuffles indices with `0x140f1c440`, uses `t10 = max(1, floor((1-unused)*dummyCount))`
    (`0x140ed2e68`); for each used dummy computes local x dot up (0.707 compare), chooses Horizontal
    list `[r15+0x18..]` if up else Vertical `[r15+0x00..]` (`0x140ed2fc2..31a3`: `0x1422f2960` copies
    either vector), and also places General `[r15+0x30..]` for each (`0x140ed3cdb` uses `r15+0x30`).
  - damage byte = `int(intensity / 100 * 255)` at `0x140ed32f0..0x140ed330c` (`divss [0x14550dde8]`
    = 100, `mulss [0x14550de68]` = 255, `cvttss2si`, store byte `[rbp-40h]`).
  - dummy list entry gives position/scale; `UseDummyScale` item flag scales by dummy extents.x*2,
    otherwise `Scale`/1; weighted pick `0x140ed4210`; effect position height adapted by
    `0x140cad270` (feedback-actors-timing.md §15).
  - each effect call `0x140ed3db0` tests mode arg7 (`home_18` = `mode`): `0` -> `0x141c587d0` effect
    spawn with command 1 (`0x140ed40e7`) plus `0x141c59440` start sequence (`0x140ed418d`); `1` ->
    `0x141c587d0` with command 4 (`0x140ed3ff5`); `2` (Explosion only, from AddEffect) ->
    `0x141c58910` visual-object spawn with lifetime 10000 (`0x140ed3ef2 E8 19 4A D8 00`; args
    `0x141c58910(renderIface, slot, objectID, ..., 10000, ...)`) (`0x140ed3e5d/3e66/3e6f/3e92..ef2`).
  - Fallback grid (if `dummyCount==0`, or `w[r15+0x58]==2` DUMMY_AND_FALLBACK; then `0x140ed34d0
    0F 84 ...` / `0x140ed34d6 66 41 83 7F 58 02 / 0x140ed34dc 0F 84 ...`; skipped when usage 0 at
    `0x140ed3653`): uses building component 274 bounds (or `arg1+0x40/+0x48`), `SpawnBlockSize`
    (`[r15+0x4c]` float, e.g. 2/4), `RandomBoundsPercentage` (`[r15+0x50]`, e.g. 50/75), `Scale`
    (`[r15+0x54]`, 0.5/1); lays out a grid over bounds with random offsets and places **Horizontal**
    `[r15+0x18]` and **General** `[r15+0x30]` configs (`0x140ed3be5..3cdb`; calls `0x140ed3db0` with
    `r2+0x28`/`r2+0x40` in short = Horizontal/General). Note clarification of line 17 above:
    command values are 0=DUMMY_ONLY, 1=FALLBACK_ONLY, 2=DUMMY_AND_FALLBACK, 3=DUMMY_OR_FALLBACK; Fire
    sets 3 (fallback only when no dummies), Illness/ArcticIllness/Explosion set 2 (both), Riot
    defaults 0 (none).
- `0x140ac28c0(incident, objectID, oldIntensity, newIntensity)` (called from TickInfectedBuildings
  at `0x140abfcbf` with the building OID): if intensities differ, looks up the effect record map
  `incident+0x180`, then for each object in its list sends render message `0x141c58fe0(renderIface,
  threadSlot, objectID, u8(int(newIntensity / 100 * 255)))` (`0x140ac2a03`; constants 100 at
  `0x14550dde8`, 255 at `0x14550de68`). `0x140ac2700(incident, buildingObj, oldIntensity, newIntensity)` maps the intensity
  threshold curve from building config `0x14202ca90` (`IncidentInfectable` proximity fields) and calls
  `ApplyOrRemoveProximity 0x140ac1c20` (`0x140ac2855/2875`) to apply/remove proximity debuffs/events on
  nearby objects; `ApplyOrRemoveProximity` logs its id/dist/debuff/apply and updates component 808 maps.
- `0x140ac2b20(incident, ..., arg3)` = area entry target/chance factor for this kind:
  `0x1407a0190(areaMgr, kind) / max(1, i[incident+0x15c])` (`0x140ac2b6b`); used in growth chance.
- `0x140ac2c10(incident)` writes two area/session counts from building component 808 `+0x1f8` into
  `incident+0x170/0x174` via `0x140786a50`.

**Tick infected buildings** `0x140abf3d0(incident)` (virtual slot 4 of base/Illness/Fire/Arctic):
- if `b[incident+0x22] != 0` or kind config missing (`0x140ac1bc0(kind)`) or no RNG return.
- walks infected-building list `q[incident+0x58]`; for each live building component 808:
  computes grow chance `v19` from:
  - if debuff timer `f[comp+0x1d8] > 0`: subtract; if active incident matches, reduce intensity by
    `f[comp+0x1d8]` (`0x140abf5dc..60a`).
  - else if not protected (session clock >= `+0x1e8`) and roll: base chance `0x140ac2b20` etc;
    `t6 = (1 - intensity/100) * f[config+0x4c] * f[regionAsset2002450 + stage*48 + 0xd0]` (grow **[Job 251, WRONG 2026-12-31: intensity is not in t6; code reads `A = f[comp+0x18+kind*88]` and uses `(1 - A/100)`, plus `+ f[cfg+0x4c] / F` when `F = 0x140ac2b20` < 1, skip while `i[comp+0x1dc] <= i[cfg+0x54]`; full formulas in `docs/shared/fixes/particles-and-effects.md` Job 251]**
    contribution), plus self-heal term `(intensity + f[config+0x50] - debuff) * f[region2002450 +
    stage*48 + 0xd4] * 0x140ac2b20`; clamp [0,100] (`0x140abf6e8..7cc`; asset 2002450 lookup at
    `0x140abf6a8`).
  - random `r12 = 0x141fa9690(rng,0,100)` at `0x140abf73b`: if `grow > roll` action `3` (grow);
    else if `sum+bonus > roll` action `1` (heal); else action `2` (none; increments `comp+0x1dc`). **[Job 251, WRONG 2026-12-31: labels swapped — action 1 raises intensity `max(min(f[cfg+0x30], intensity + f[comp+0x1d4]),0)`, action 3 sets self-heal block timer `f[comp+0x1d8]=f[cfg+0x38]` and flag bit 2 (`|=2`, not 1); see particles-and-effects.md Job 251]** **[**[`checks`, 2026-12-31, read in the exe: action 3 begins the healing, action 1 is the growth; `cfg+0x4c` is IntensitySelfHealBaseChance, `+0x50` IntensityIncreaseBaseChance, `+0x38` IntensitySelfHealRate. Whole: particles-and-effects.md, Job 251]**]**
  - stores `comp+0x214 = action`, `+0x218 = roll`, `+0x21c = chance`, `+0x220 = bonus` if active;
    calls `0x140ac2a50(incident, comp)` to schedule next tick: `next = sessionClock +
    int(float(q[r1+0x28]-q[r1+0x20]) * rng01 + q[r1+0x20])` where `r1=0x140ac1bc0(kind)` (interval min/max
    at `+0x20/+0x28` of kind config).
  - action 3: sets `comp+0x1d8 = f[config+0x38]` (self-heal block duration), sets `comp+0x1e0 |= 1` **[Job 251, WRONG 2026-12-31: mask is 2 (`v35-1` for v35=3), proven at `0x140abf858`; action 1 is the grow step; full tick formula in particles-and-effects.md Job 251]**
    (`v35-1`); action 1: sets intensity to `max(min(f[config+0x30], old+selfHealRate), 0)`; logs
    `"OID: {}, IID: {}, IT: {}, Action: {}, Intensity: {:.2f}, SelfHeal: {}"`.
  - calls `0x140ac2700(incident, buildingObj, oldI, newI)` and `0x140ac28c0(incident, buildingOID,
    oldI, newI)`; if intensity <= 0 calls `RemoveBuilding 0x140abb310(incident, &tmp, building, 0)` and
    continues list with next node.
- on each node it also updates building/incident escalation state and at list end logs; note exact
  config offsets `+0x20/+0x28/+0x30/+0x38/+0x4c/+0x50` are those read from the kind config pointer
  `0x140ac1bc0`; the tag-to-offset view is in `schema 0x142274390` / `0x142276430` (some offsets are
  not printed by the schema tool; only the reads are PROVEN).

**Removing a building** `IIncident::RemoveBuilding 0x140abb310(incident, out, building, arg4)`:
- checks building validity (`0x140ae19a0`), gets component 808 and active incident; logs
  `"OID: {}, IID: {}, IT: {}"`; records `incident+0x118 = building+0x28`; removes building from
  incident map `+0x180` (`0x1407dda20`), calls `RemoveEffect 0x140ac33d0(building, record+0x18, kind)`,
  updates building component (`0x14103f7e0` reset when incident matches, `0x141065f50` on component
  338 flags), decrements list/area counters (`+0x48`, `+0x4c`, `+0x158`), clears component 808 active
  fields if last (`+0x1c8=-1`, `+0x1cc=0xffff`, `+0x1d0=0`, flags), and if `+0x60 == 0` (list empty)
  sends resolved/removal notifications (`0x14089f2f0`, `0x140ac15c0`, `0x140ac19d0`, virtual vt31).
- when `RemoveBuilding` empties the list, next manager tick stops the incident.
- `0x140abb210(incident, building, arg3)` looks up building in list and calls RemoveBuilding; used by
  Explosion `OnBuildingAdded` and damage/session callbacks (`0x1408a0d90`).

**Stopping / freeing** `0x1408a17b0(manager, incident, param)` (called from manager tick and destructor
`0x140899730`):
- if `u8(arg3) != 0`: updates thread area, logs `0x1415d7570(iid, kind, area, participant, serial,
  count, ...)`; fires PaMSy event 134 if `b[incident+0x138]` else 135 (`0x1408a1943..61`); calls
  virtual `vt2` (`OnStop 0x140ab9890`) at `0x1408a1980`.
- **`OnStop 0x140ab9890`**: logs `"Incident stopped. ID {}, Type {}"`; finds region/progress config
  `0x14089f2f0`, calls `0x140ac15c0(incident, config+0x20/+0x24, ...)` notification; iterates and
  removes every remaining building (`RemoveBuilding 0x140abb310` until list empty); cleans component
  338 flags and maps `+0x90/+0xd0` and vector `+0x140`; fires `IncidentResolvedEvent`; calls virtual
  `vt15` (final cleanup) and returns.
- then `0x1408a17b0` removes the incident from manager map `+0x68` (`0x1408a19fb..`), calls pool
  `vt8` to push it back onto the free list of its kind's pool at `manager+0xb0 + kind*8`
  (`0x1408a1d71..dd8`: slot 8, increments pool `+0x18`), and releases it.
- OnStop cleanup of event handlers: `0x140899620` unregisters events `0x1462c2ec8`, `0x1462c2698`;
  `0x140899730` registers callbacks `0x1408a0be0` (building damaged/removed -> `0x140abb210`),
  `0x1408a0cb0` (incident find -> `0x14079f600`), `0x1408a0d90` (building removed -> `0x140abb210`).

**Explosion kind** (`CIncidentExplosion`, kind 3):
- `OnBuildingAdded 0x140ac3af0` (vtable slot 25 `+0xc8`): looks up asset `141655`
  (`0x140ac3b4a BA 57 29 02 00`), gets `IncidentExplosion` config `0x14202c690` ->
  `0x14fb449a0(r3)` returns struct pointer (fields `+0x10` = `DamageAndFireSpreadDelay`; read as
  float/int at `0x140ac3b7f`), builds a network message (size += 0xc, magic dword
  `0xD58D7366` at `0x140ac3d65`, `0xD7899CBF` at `0x140ac3d6c`, payload building OID, type word),
  sends via `0x1402a88a0(r8)` (`0x140ac3d76`); gets building component 665 and calls
  `0x140db8630(r9, 24, 0xffffffff)` at `0x140ac3dfb`; calls `0x140abb210(incident, building, 1)` at
  `0x140ac3e09`.
- `ExecuteIncidentExplosion 0x14089d980` (called from `0x1414f6397` in `0x1414f61d0`, log
  `"Execute explosion message for building {}"`): resolves building/work-area object by GUID
  (`0x140885340`/`0x14088a570`), gets its `IncidentInfectable` config `0x14202ca90`
  (`0x14089da5c`), checks `f[config+0x68] >= 0` (`ExplosionOuterRadius`); reads
  `coreDamage=f[+0x60]`, `coreRadius=f[+0x64]`, `outerRadius=f[+0x68]`,
  `outerPct=f[+0x6c]/100*coreDamage` (`0x14089dc88`); builds spatial query around building box
  (`0x140cb24b0`, `0x140cb2de0`, `0x140cb2780`), loops candidate buildings; for each living
  target gets component 315 (health/damage) and computes box distance `d` (`0x140c11b10` +
  `sqrt`), `t = clamp((d - coreRadius) / outerRadius, 0, 1)`, `damage = (1-t)*coreDamage + t*outerPct`
  (`0x14089deb0`), applies damage `0x140cec030(health, damage, pos, -1, 0)`; if target still alive
  (`b[health+0x3c]&4 == 0`), `0x14103fb20`/`0x1408a2550` checks and `0x14089ed20(manager,
  target+0x28, 0, &params)` can start a follow-up incident of kind 3 (`s_418 = 3` at `0x14089df46:
  B8 03 00 00 00 mov eax,3` / `66 89 44 24 50`); expensive guards are as coded at
  `0x14089dd47..df1a`. The exact eligibility predicate of `0x1408a2550` for the follow-up is
  UNKNOWN; the damage falloff formula is PROVEN.
- The `DamageExplosionChance/CheckMin/CheckMax` fields in a building's `IncidentInfectable/Explosion`
  are read by `0x14227de10`; who rolls them is not in IncidentManager (called from building damage
  paths; exact consumer UNKNOWN).

**Riot kind** (`CIncidentRiot`, kind 1):
- config loaded by `0x14202cf90` from asset 2001040; object size `0x2e0` (extra fields beyond base:
  `+0x200` activesession/mob id, `+0x208` container (`0x14f4d4c60`), `+0x210` mob list sentinel,
  `+0x218` count/size, `+0x220..+0x240` hash map, `+0x248` nextMobID saved as `"nextMobID"`,
  `+0x250` mobCooldown saved as `"mobCooldown"`, `+0x258` mobT1mapping map, `+0x260/+0x270/+0x288`
  hash tables; proven in `0x140ae29b0`, `0x140ac5610`, `0x140ac57a0`, `0x140ac4f40`, `0x140ac68c0`).
- `0x140ac5610` (Init): calls base `0x140ab9890`; if `i[+0x200] != -1` removes session/timer entry
  (`0x140ed8c10`), sets `+0x200=-1`; destroys mob nodes (`q[node+0x20].vt0(node+0x20,1)`) and container
  `0x14f4d4c60(+0x208)`.
- `0x140ac57a0` (Tick override, called from manager tick): base tick `0x140ab9120`, then updates mob
  units through feedback session (`0x140ed8b60(session, i[+0x200])`), and for each mob node updates
  its position/radius via `0x140ed0e80` using configured `MobSpawnDefinition`/spawn groups; reads
  Riot config `0x14202cf90` (`0x140ac591f`).
- `ChangeMobState 0x140ac7fd0(mobRecord, actor, newState)` (table slot 33 at `vtable+0x108`):
  config lookup `0x14202cf90` (`0x140ac8051`); args: `arg2` mob record (`+0x10` old state, `+0x18`
  timer, `+0x28` component 808 / entity, `+0x30` actor); if new state 1 or 5 sets
  `q[arg2+0x18] = q[riotCfg+0x30]` (`0x140ac82a9` = MobInfectionTime default 30000) and if component
  808 valid sends position `0x140ecf340(actor, {x,z})`; if new state 6 sets timer `2000` (`0x140ac829b
  48 C7 43 18 D0 07 00 00`); if new state != 1 calls `0x140ed11c0(actor, 12, ...)` (`0x140ac82fd`);
  stores `i[arg2+0x10] = newState` (`0x140ac8302 89 7B 10`); logs
  `"MobID: {}, OldState: {}, NewState: {}"`.
- `0x140ac68c0` (vtable `+0x100`): 7-state mob state machine on node `+0x28` (state 0..6) with
  actor at node `+0x20`, timer/interval at node `+0x30`, key at node `+0x18`, entity ref at
  `+0x40/+0x48`; state 0 waits `actor+0x78==-1` then `vt33(...,1)`; state 1 when timer expires
  transitions `vt33(...,2)`, validates building via component 808/`0x14103fb20`/`0x14f410a10` and
  either `AddBuilding` to existing incident `0x14089e130` or starts through `0x14089ed20`; state 2
  checks `vt34(...)`, transitions state 3; state 3 queries free spawn point (vt7 RNG) and moves actor
  `0x140ed00d0` -> state 4; state 4 waits `actor+0x78 == -1` -> state 5; state 5 when timer<=0 ->
  state 2; state 6 when timer<=0 despawns actor (`0x14188ade0`) and frees it (`vt0(actor,1)`), removes
  node `0x140ae30b0`. Each node decrements timer/keyword by 100 ms per tick (`0x140ac7e33`); calls
  `0x140ece180(actor)` every tick.
- Mob feedback: `CIncidentRiot` slots beyond base handle feedback session groups (`0x140ac4f40`
  saves/loads `nextMobID`, `mobCooldown`, `mobT1mapping`; `0x140ac5180`/`0x140ac8350` update spawn
  counts from `MobRioterAsset` asset 2001155 and send sound/mob events; `0x140ac8720` allocates a
  feedback group id at `+0x200` from `0x140f014a0` and binds infected buildings via `0x140bea8b0`).
  `MobRioterAsset 2001155` is `FeedbackUnitClass "Rioters"`; `MobSoundAsset 222233` is an `Audio`
  asset (sound ID); `FeedbackSessionDescription.IncidentSpawnGroups` in properties.xml (lines
  4382-4405) defines `FireSpawnGroup` (UnitCountFactor 1) and `DemagogueSpawnGroup`
  (`ListenersPerDemagogueBase 5`, IncreaseRate 7, Max 20; `DemagoguePerBuildingBase 1`,
  IncreaseRate 40, Max 3). The exact unit spawn call is in the feedback actor system, not yet
  followed; states/logic above are PROVEN at the given addresses.
- `RiotMoveOutInterval` (90 in asset, 5 in template) is copied into `ChangeMobState`'s behavior via
  mob timers; `IslandWarFirstCheckPercentPoint` 70 / `IslandWarAdditionalCheckCount` 10 drive the
  area's island-war start check `0x14079d7e0`; `MobInfectFactors` Fire 1.5/Explosion 2 scale
  attractiveness during Riot (`0x140ac82*` uses config fields; full factor path not followed).

**Illness and ArcticIllness** use the same base `IIncident` logic as Fire with no `OnBuildingAdded`
override (only destructor differs between SEW and SEU; SEU is ArcticIllness). Their distinct config
parts are `MoveOutInterval`/`ArcticMoveOutInterval` (readers `0x15838d5a0`/`0x158380220`) and
`HasOwnSessionTimer`/session timer values for ArcticIllness; all visual effects are listed below.
`Illness` has `FeedbackDangerReaction WALK_AWAY` and ship spread radius 50/duration 600000/chance 1/
cooldown 30000; ArcticIllness has BuildingData self-heal/protection overrides and Arctic session timers
180000/60000-120000.

### 22.5 What each kind shows (effects, icons, feedback, no extra channels)

Shared placement (`0x140ed2b10`) takes the building's `FireDummy` dummies for **every** kind:
- dummy orientation picks Vertical vs Horizontal list; the General list (if configured) is placed
  for every used dummy;
- `UseDummyScale` makes scale = dummy extents.x × 2; otherwise effect scale config;
- `UnusedDummyPercentage` / `UnusedDummyPercentageSkyscraper` leave a shuffled share unused (min 1);
- weighted choice among a list (`Weight`, default 100) at `0x140ed4210`; item `MinHeight` (+0x08,
  Riot banners set 1) is read by the item reader, its filter use in placement was not followed;
- fallback grid (SpawnBlockSize, RandomBoundsPercentage, Scale) is placed when no dummies exist (all
  kinds with DUMMY_OR_FALLBACK/DUMMY_AND_FALLBACK) or always (DUMMY_AND_FALLBACK); fallback places only
  Horizontal + General lists (Riot has none: default DUMMY_ONLY; Explosion fallback uses its
  Horizontal list only);
- intensity is sent to the renderer as damage byte `int(intensity/100*255)` at spawn and on every
  intensity change (`0x140ed32f0..0c`, `0x140ac28c0` -> `0x141c58fe0`).

| kind | placed effect files (asset paths) | UI / icons / communications |
|---|---|---|
| Fire | Vertical `data/graphics/effects/city_incidents/fire/fire_vert_01.cfg` (+ skyscraper `fire_vert_01_skyscrapers.cfg`); Horizontal `fire_01.cfg` (+ `fire_01_skyscraper.cfg`); General `fire_smoke_01.cfg`; fallback SpawnBlockSize 2/Random 75/Scale 0.5 DUMMY_OR_FALLBACK | `icon_incident_fire.png`; infolayer 500307; resolve 500308; communications 10 assets (FireDefault 141666, FireIndustry 141713, FireMob 141716, FireExplosion 141717, FireBombardment 141718, FireShipped 141719, FireAnarchy 142651, FireArctic_Default 142774, FireArctic_Industry 142775, FireArctic_Bombardment 142776) with music `Fire`/`Anarchy`; resolver story cfgs `ci_fire_story_01..03` / arctic / dlc06 |
| Riot | Vertical 4 banner cfgs `riot_banner_vertical_short02_v1/v2/v6/v3.cfg`; Horizontal 3 banner cfgs `riot_banner_horizontal_short_02/03/05.cfg`; no General; default Unused 0.5 / Skyscraper 0.65 / DUMMY_ONLY; visited by AddEffect also on neighboring type 3/14 objects (`0x140ac3362`); story cfgs `ci_riot_story_01/02/03.cfg` (SpawnPlace DEMAGOGUE) | `icon_incident_riot.png`; infolayer 25000101; resolve 2001104; MobInfolayerIcon 25000101; communications 3 (RiotDefault 141667, RiotIndustry 141672, RiotAnarchy 142652); feedback actors: `FeedbackUnitClass` 2001155 "Rioters" (MobRioterAsset), `Audio` 222233 (MobSoundAsset), Riot/RiotSpecial01-03 sequences (table 0x145123a00; see feedback-actors-timing.md) |
| Illness | Horizontal and General both `data/graphics/effects/city_incidents/illness/ci_plague_green_01.cfg`; UnusedDummyPercentage 0.9; Fallback SpawnBlockSize 4/Scale 1 DUMMY_AND_FALLBACK | `icon_incident_diseases.png`; infolayer 500309; resolve 500310; communications 3 (IllnessDefault 141668, IllnessIndustry 141720, IllnessShipped 142369); stories `ci_illness_story_01/03/04.cfg`; FeedbackDangerReaction WALK_AWAY |
| Explosion | Horizontal `data/graphics/effects/city_incidents/explosion/ci_explosion_01.cfg`; no General; Fallback SpawnBlockSize 4/Random 50/Scale 1 DUMMY_AND_FALLBACK; AddEffect mode 2 spawns visual object via `0x141c58910` with lifetime 10000 instead of normal effect spawn; blast damage in `ExecuteIncidentExplosion` | no own icon fields in asset; text "Explosion" LineID 25923; communications 4 (ExplosionDefault 141669, ExplosionIndustry 141721, ExplosionMob 141722, ExplosionAnarchy 142653); no resolver stories; FeedbackDangerReaction IGNORE |
| ArcticIllness | Horizontal `data/graphics/effects/city_incidents/illness/ci_plague_purple_01.cfg`; UnusedDummyPercentage 0.9; Fallback SpawnBlockSize 4/Scale 1 DUMMY_AND_FALLBACK | no icon filename; infolayer 116111; resolve 116112; communication 1 (ArcticIllnessDefault 142760); story `ci_arctic_illness_story_01.cfg`; FeedbackDangerReaction WALK_AWAY |

No discoloration, light or glow field exists in `Incident`, `BuildingData` or
`IncidentEffectConfiguration`: any light/smoke/discoloration is inside the named `.cfg`/`.rdp` effect
assets (e.g. `fire_smoke_01.cfg`, `ci_plague_green_01.cfg`); building model damage comes from the
separate Hitpoints/Damage property (`docs/anno1800/engine/resources/ANNO1800-04-RDM-MESH-SKELETON.md`
§8.7, job 35), not from `IncidentManager`. Icons are config IDs only; UI drawing is `rdui::C*Incident*`
objects and not decoded here. Incident communication assets carry notifications/newspaper article
IDs, PaMSy triggers (`InfectedAreaSize 27`, `IncidentStart` -> context asset 2001025 etc) and
`IncidentMusicType`; `TriggerPaMSy 0x1408a45c0` posts those events (not decoded to sound here).

`FireDummy` shipped count today: 685 `.fc` files in 1800 name a dummy `FireDummy` (`anno_research both
about FireDummy`, 685 occurrences); the old 86-`.ifo` count above is not re-derived here. Other
shipped `FireDummy_*` groups include `FireDummy_10` in tier-5 residences, the mode-4 feedback dummies
while a building burns (feedback actors doc §15).

### 22.6 Shipped counts

Base `assets.xml` (5,150,941 lines): `FireIncident` 1, `RiotIncident` 1, `IllnessIncident` 1,
`ExplosionIncident` 1, `ArcticIllnessIncident` 1, `GeneralIncidentConfiguration` 1,
`IncidentCommunication` 21, `IncidentResolverUnit` 20 (8 base + 6 Africa + 6 advanced: e.g.
100579/100580 Fire Normal/Special, 100581/100582 Riot, 100583/100584 Illness, 114895/114896 Arctic
Ranger, 124856/124857/127944/127945/127946/127947 Africa, 7266/7267/7268 Automated Advanced,
19756/19757/19758 Normal Advanced), `ResolveActionCost` 3 (140732 Fire, 140733 Riot, 140734 Illness),
`StandaloneIncidentEffectConfiguration` 3 (lines 701815, 703030, 748673), `Festival` 1.
Four scenario `assets.xml` files (dlc10/11/12, eoy21; 19-20k lines each) contain zero incident
templates. Shipped texts: Fire 25920, Riot 25921, Illness 25922, Explosion 25923, Arctic Flu
Incident 35218.

### 22.7 Viewer status and gaps

- Rust (`rust/`): no `IncidentManager`, `AreaIncidentManager`, `IIncident`, `Incident*` code and no
  reader for 2001023/2001025/2001040/140585/141655/142753 (grep over `rust/`). Only
  `rust/app/src/burn/fire.rs` (`OF_1800` lines 33-45) hardcodes the three asset-2001025 fire paths
  (`fire_vert_01.cfg`, `fire_01.cfg`, `fire_smoke_01.cfg`) for the slicing tool's burning hole; it
  does not read the incident config, does not place effects at `FireDummy` dummies or fallback grid,
  does not send intensity as effect damage, and shows no building incident. `rust/files/src/markers.rs`
  only parses `FireDummy_1` as an example `.ifo` marker; `rust/files/src/people/document.rs` parses
  feedback dummy heights but no incident state. No Riot mob/feedback-unit spawning, no illness/arctic
  plague clouds, no explosion incident/area blast, no incident icons/overlays/communications/PaMSy,
  no resolver distribution/story cfgs.
- Python (`app/`, still the user's program): `app/burn_fire.py` is the same hardcoded fire list for
  the hole. `app/feedback_actors.py` knows the 9 `FeedbackSequenceType` names including `Riot` and
  `RiotSpecial01-03` and can play cfg actors, but `app/feedback_state_1800.py` picks only Work or
  asset `DefaultFeedbackSequence`; nothing reads IncidentManager, AreaIncidentManager or incident
  config assets (grep over `app/`). No building burning/rioting/ill/exploding state, no FireDummy
  incident effect placement, no Riot banners/rioters/demagogues, no plague/explosion effects, no
  incident icons/notifications.
- What the Rust viewer needs from this answer: read the 5 incident kind assets + general config
  through the readers above; store the building component-808 state and area map; drive or display
  the per-kind `IncidentEffectConfiguration` at `FireDummy` dummies (direction, unused%, skyscraper
  variants, fallback grid, damage byte); implement `0x141c58910`/`0x141c587d0`/`0x141c59440` effect
  spawn modes (Explosion mode 2); grow/shrink and stop logic; Riot feedback mobs/actors + banners +
  stories; Explosion `ExecuteIncidentExplosion` falloff and follow-up incident; icons/communications
  if the UI shows them.

### 22.8 UNKNOWN / not followed

- `CAreaIncidentManager::TickResolverDistribution 0x14079e4d0` and
  `CalculatePossibleNewFighters 0x1407a04b0`: full resolver-selection path, path/cache comparison
  (`0x1407bb990`, `0x1407fe0e0`), which building/resolver unit is chosen and where story cfgs are
  played (the addresses/fields and calls are listed above; only high-level loop is proven).
- Writers/meaning of area entry `+0x40` (population/infectable count factor) and `+0x70` (float
  percentage) beyond initialisation `0x1407db010`; `+0x30..+0x6f` sub-object contents.
- Exact Riot feedback actor spawn/despawn calls in `0x140ac4f40/0x140ac5180/0x140ac8350/0x140ac8540/
  0x140ac8720` and the FeedbackSessionDescription/DemagogueSpawnGroup consumer; mob state machine
  edge cases; `0x140ac46c0` and other Riot-only handlers not read; `MobInfectFactors` exact formula.
- `0x14089f980` chance/accumulation branch semantics beyond the recorded instructions; `0x14089fd30`
  candidate weighting details; `0x1408a1e50` eligibility weights beyond `0x14103fb20`.
- `0x140ac2a50`/`TickInfectedBuildings` config offsets `+0x20/+0x28/+0x30/+0x38/+0x4c/+0x50` and
  their tag names (schema prints only tags that have direct fixed offsets); region asset 2002450
  field layout; `0x1408a0310` chance formula inputs.
- `ExecuteIncidentExplosion` follow-up incident eligibility (`0x1408a2550`, `0x14f46d50`) and the
  consumer of `DamageExplosionChance/CheckMin/CheckMax`; whether `DamageAndFireSpreadDelay 2800` is
  applied by network message handler or elsewhere (message magic `0xD58D7366/0xD7899CBF` receiver not
  located).
- IncidentFire `DamagePerFireTick 20` / `FireTickRateMs 3000` consumer: reader `0x14227d2f0` and
  getter `0x14089f230` called by building damage code `0x140cea3b0`, `0x140cedf80`, `0x140cf3600`
  (addresses seen in `refs 0x14089f230`; rule not decoded).
- UI/RDO rendering of icons/notifications/newspapers/PaMSy/music and exact communication asset
  selection (`IncidentCommunication` tables at `0x142253f60` maps GUID 0 default [NONE]); Festival
  (`Festival` template, props `0x140797430` -> `0x140ed2b10`) and
  `StandaloneIncidentEffectConfiguration` assets are outside this job.
