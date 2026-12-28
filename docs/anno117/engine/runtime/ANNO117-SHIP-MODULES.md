# Anno 117 — how a ship's module slots and first modules are set up (E45 `ships.rs`)

Read 2026-12-26 in the installed `Anno117.exe` (2026-12-10) and its shipped `assets.xml`
(`data/base/config/export/assets.xml`, `config.rda`).

## The asset data (PROVEN)

- `0x14281ea40` reads a ship asset's `ShipModulesConfig` (`0x14281eb7e`): it walks the slot index
  `edi = 0..`, takes the slot name from the 8 pointers at `0x1456729a0`, reads that name from the asset
  dictionary and calls the slot reader `0x14281d6d0`:
  - slot names, index 0..7 (pointers at `0x1456729a0`): 0 `Mast`, 1 `Rows`, 2 `AdditionalHull`, 3 `Ram`,
    4 `Archers`, 5 `Scorpion`, 6 `Catapult`, 7 `Cosmetic`.
  - slot records sit in the asset data object at `asset + 0x30 + 0x68 * i` (stride `0x68`, 8 records).
    `0x14281ea40` copies the base asset's record over first (`0x14281ebcd..0x14281ec16`) and then
    `0x14281d6d0` overwrites from the dictionary:
    - `+0x00` dword `ModuleAsset` (`0x14281d703`, string `0x14565f760`)
    - `+0x04` dword `MaximumModuleCount` (`0x14281d72b`, read at `0x140402180`)
    - `+0x08` dword `DefaultModuleCount` (`0x14281d754`)
    - `+0x10` vector `PreplacedVisualModules` (items `AtHullIndex`, `CfgPlacement/CfgSlotDummy`,
      `UnitElementPlacement/LinkedUnitElement/LinkedUnitDummies`; read by `0x14281dda0` / `0x14281d6d0`)
- The asset object also holds at `+0x10` the byte `PrebuiltShip` (`0x14281ea76`, reader `0x140400350`) and
  at `+0x14` the dword `MaximumModificationCount` (`0x14281ea9d`, `0x140402180`).
- Shipped `assets.xml` has 23 `DefaultModuleCount` tags and 74 `ShipModulesConfig` tags. Example
  (`ares`-class ship around line 44134): `Rows` default 1, `AdditionalHull` default 1, `Archers` default 2,
  `Catapult` max 1 / default 1; `Scorpion` has `MaximumModuleCount 0` and no default. Other modules
  (`Mast` with only `MaximumModuleCount 1`, etc.) inherit from the base asset by `BaseAssetGUID`.

## The first modules of a ship (PROVEN where stated)

- `0x14fc8d7e0` (thunk `0x14365f4e0`, slot 0 of the table at `0x14572aa10`; called only with `dx = 0` in
  this path, `dx != 0` returns at `0x14fc8d9c3`) gets the ship's asset data object through
  `0x142a29290([this+8]+0x20)` and reads `asset+0x10` (`PrebuiltShip`), then:
  - **`PrebuiltShip != 0`** (`0x14fc8d81c..0x14fc8d899`, loop `0x14fc8d861..0x14fc8d88f`): for slot index
    `bp = 0..7`, **skipping 7 (Cosmetic)**, adds `MaximumModuleCount` (slot `+0x04`) copies of `ModuleAsset`
    (slot `+0x00`) with `0x14365f820(owner, ModuleAsset, 1)` (`eax = [rbx]`, `edx = [rbx-4]`, `rbx` starts
    at `asset+0x34`, stride `0x68`). `0x14365f820` calls `AddShipModule` `0x1436710d0`.
  - **`PrebuiltShip == 0` and no override list** (`0x14fc8d89e..0x14fc8d8e8`, `gs:[0x58]` block `+0xB70`:
    flag byte `+0x60` is 0): `rbx = asset+0x38`, loop count `rbp = 8` (`0x24A48D40 xor dword [0x151ba6140]
    = 8`; the dword there is `0x24A48D48`), stride `0x68`, **no slot skipped**, adds `DefaultModuleCount`
    (slot `+0x08`, `[rbx]`) copies of `ModuleAsset` (slot `+0x00`, `[rbx-8]`), also with
    `0x14365f820(owner, id, 1)`.
  - **Override list present** (`gs:[0x58]` block `+0xB70`: flag `+0x60 != 0`, vector at `+0x38..+0x40`):
    each dword in the vector is added once (`0x14fc8d8b6..0x14fc8d8e4`), same wrapper, flag 1.
  - After the loop: `0x14365fca0(owner)`; then the render objects follow through
    `CreateLinkedModuleObjects` `0x1436601b0` (called from `0x14fc8793f` in the `InstalledShipModules`
    load path `0x14fc878e0`, and from `0x14365fd8f`). The log line of `AddShipModule` names the flag
    "InitialCreate".
- **Answer to `ships.rs` "How many of them a ship has at first":** for an ordinary ship (no `PrebuiltShip`)
  it is `DefaultModuleCount` of each of the 8 slots, exactly the tag the viewer reads. For a `PrebuiltShip`
  asset it is `MaximumModuleCount` for slots 0..6 and none for `Cosmetic`. The TLS block at `+0xB70` is a
  further override list (UNKNOWN who fills it; likely a scenario/debug/preset loadout).
- **Placement of the added modules:** Anno 117 has no `"turret"` name/text dummy pairing like Anno 1800
  (search `anno_research 117 text "turret"` returns 0; the 1800 index-pairing loop `0x1418e69f0` is 1800-only,
  see `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md`). Its weapon modules (Catapult, Scorpion,
  Archers, …) are ordinary `ShipModulesConfig` slots placed on `ShipModuleOwner` places by the placement
  rule found in `sub_142e36380` (analysed copy) and recorded in `docs/shared/fixes/assets-and-packages.md`
  (2026-12-23): kinds by `PlacementPriority` highest first, a place free while it holds only `OccupyAll`,
  preplaced modules first, then the ship's own, all-or-none; `FrontBackAlternating`, `CenterDistributed`
  and `OccupyAll` spread them. `PlacementPriority` and `PlacementType` are read from
  the asset dictionary by `0x142819e60` (`0x14281a7e0`, `0x14b8919a0`), strings `0x14565f5e0` /
  `0x14565f5f8`, so the rule exists in the asset data and is read at asset load time.
- `DefaultModuleCount` string occurs once in the exe as a `lea` (`0x14281d754`), so the runtime takes the
  count from the parsed asset data, not by name again.

## ShipBoneLink of a place and its pieces (E45 `ships.rs`, PROVEN in the data path, 2026-12-26)

The remaining INFERRED rule of `ships.rs` is "a module follows the bone of the place it stands on".
In the installed `Anno117.exe` the engine reads the place's bone name and passes it to the render
record of every piece built on that place; the final joint lookup from the stored name was not
followed (see end of this section):

- `0x14281bd70` reads one `HullPlacements` item: `CfgDummyName` (`0x14281bd97..0x14281bde4`),
  `SupportsModuleSlots` into the bitset at item `+0x08` (`0x14281be06..0x14281bfe3`) and
  **`ShipBoneLink`** (`0x14565f608`; `0x14281be8b..0x14281bedb`, stored at item `+0x10` via
  `0x1427a0360`). `0x14281c190` copies each 0x18-byte item into the asset-data vector at
  `asset+0x18` (`0x14281c5aa..0x14281c5b8`: `add qword [r12+8],18h`, fields `+0`, `+8`, `+0x10`
  copied at `0x14281c59e`/`0x14281c5a3`/`0x14281c5b2`).
- `0x142e38950` (Create ship render objects, called by `CreateLinkedModuleObjects` `0x1436601b0` at
  `0x1436603a5` and by `0x140b58c80` at `0x140b5907d`) walks the place vector at `asset+0x18`
  (`0x142e39180..0x142e39188`: `lea rcx,[rdx+rdx*2]; mov rax,[rsi+0x18]; lea rsi,[rax+rcx*8]`,
  stride 0x18), and passes the place's **`+0x10` (`ShipBoneLink` string) as the 5th argument**
  (`0x142e39466..0x142e39486` for the hull-piece records via `0x142e49ec0`, and
  `0x142e39821..0x142e39841` for the module/child records via `0x142e49f60`; both use the same
  `[rbp+0C0h] = rsi+0x10`). The place's `SupportsModuleSlots` bitset at `+8` is tested at
  `0x142e37db3..0x142e37e98` in `0x142e37a60` to select which modules/places take part.
- `0x142e49ec0` / `0x142e49f60` append a **0x158-byte piece record** (`lea rcx,[rax+158h]` at
  `0x142e49ef4` / `0x142e49f94`) and call `0x142e83d60` / `0x142e83f60`. In both, the 5th argument
  is dereferenced as a C string (`0x142e83d7f..0x142e83db1` / `0x142e83f82..0x142e83fb1`: read
  pointer, `strlen`) and copied into **record `+0x30`** (`0x142e83df9..0x142e83e13` /
  `0x142e83ffb..0x142e84015` via `0x1403906a0`); the other string (cfg path) goes to `+0x10`
  (`0x140391720`); record `+0x50 = 0xFFFFFF`, `+0x150 = 0`. Thus hull piece and module piece
  records of a place carry the same `ShipBoneLink` string.
- **Where record `+0x30` (the bone name) is used:** `0x143660660` (called by `0x14365fca0` at
  `0x14365fdaf`; `0x14365fca0` is called after the initial modules are added, from `0x14365f820` and
  `0x14365fb10`, and from `0x14fc8d7e0`) walks the same 0x158-byte piece records (`0x143660710..0x143660730`,
  `add r15,158h` at `0x14366089d`, `rsi = record+0x150` at `0x143660721`). For each record with
  string1 (cfg path) non-empty it creates a visual object via `0x14375fca0` at `0x14366087c`:
  it reads **record `+0x30`** (`lea r12,[rsi-120h]` at `0x143660803`; length at `[rsi-110h]` =
  record+0x40, data at `r15+0x30`), allocates a NUL-terminated copy (`0x14366082b..0x143660865`:
  `r14+1` bytes, `memcpy`, trailing 0) and passes it in the descriptor at `rsp+50h` to
  `0x14375fca0` (`rcx=rbx`, `rdx=&[rsp+40h]`; descriptor fields +0 id, +4..+0xC constants,
  +0x10 = bone string copy). `0x14375fca0` jumps to protected `0x150094390` (`goes on to`), which was
  not read; so the final joint binding there is UNKNOWN, but the engine's data flow gives every
  piece record of a place (hull piece and its module pieces) that place's `ShipBoneLink` string and
  passes it to the render-object creation for that piece. This confirms the inferred rule of
  `ships.rs` that module pieces are placed on the hull place's bone link.
