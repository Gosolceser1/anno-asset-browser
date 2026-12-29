# Anno 117 — object render-condition bits (E1, in progress)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [The 32 names and their bit values (PROVEN in the installed exe)](#the-32-names-and-their-bit-values-proven-in-the-installed-exe)
- [What a ruin transition raises (PROVEN)](#what-a-ruin-transition-raises-proven)
- [What a whole building raises (PROVEN, checked by Claude 2026-12-26)](#what-a-whole-building-raises-proven-checked-by-claude-2026-12-26)
- [Ruin in the shipped files (counted 2026-12-26)](#ruin-in-the-shipped-files-counted-2026-12-26)
- [Who else raises bits (Claude, 2026-12-26; installed exe)](#who-else-raises-bits-claude-2026-12-26-installed-exe)
- [What is not proven yet](#what-is-not-proven-yet)
- [Searches done that did not finish this answer](#searches-done-that-did-not-finish-this-answer)
- [Dust when an object is built or falls (2026-12-26)](#dust-when-an-object-is-built-or-falls-2026-12-26)
- [Walls and watered fields (2026-12-26) — partial, PROVEN parts in installed exe](#walls-and-watered-fields-2026-12-26--partial-proven-parts-in-installed-exe)
- [Cut-out holes and gated parts (job 23, PROVEN, installed exe, 2026-12-26)](#cut-out-holes-and-gated-parts-job-23-proven-installed-exe-2026-12-26)
- [A sequence without animation, and a model without joints (job 36, 2026-12-26, installed Anno117.exe)](#a-sequence-without-animation-and-a-model-without-joints-job-36-2026-12-26-installed-anno117exe)
- [A model of a sequence before, between and after its clips (job 46, 2026-12-27, installed exe + shipped cfg)](#a-model-of-a-sequence-before-between-and-after-its-clips-job-46-2026-12-27-installed-exe--shipped-cfg)
- [Job 79: where `MeshGraphStyle/AdditionalConfigs` puts its file (Anno 117, 2026-12-27, installed exe raw `code` + shipped files)](#job-79-where-meshgraphstyleadditionalconfigs-puts-its-file-anno-117-2026-12-27-installed-exe-raw-code--shipped-files)
- [Modules of a building (job 97, Anno 117, 2026-12-28)](#modules-of-a-building-job-97-anno-117-2026-12-28)
- [What the game lays on a drawn field (D13, Anno 117, 2026-12-29)](#what-the-game-lays-on-a-drawn-field-d13-anno-117-read-2026-12-29-in-todays-exe-with-short-code-bytes-run)
- [Job 124 (Anno 117, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`texts_english.xml`/Lua bindings): what else decides whether a module may stand, beyond the radius — PROVEN unless marked](#job-124-anno-117-2026-12-29-installed-exe-raw-shortcodebytesabout--shipped-assetsxmltemplatesxmlpropertiesxmltexts_englishxmllua-bindings-what-else-decides-whether-a-module-may-stand-beyond-the-radius--proven-unless-marked)
<!-- contents: end -->

Build read: installed `Anno117.exe`, 390,386,168 bytes, file date 2026-12-10 16:23:37,
SHA-256 `4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`.

This file records the proof gathered for E1. E1 is still **taken**: the bit table and the
ruin-state bit are proven, but the bits of the intact, damaged and burning states are not complete yet.

## The 32 names and their bit values (PROVEN in the installed exe)

`0x1424D9730` builds a name -> bit map. It is called at the end of the constructors of transform
configurations (`0x1424C3E60` and `0x142327D10` both tail-jump to it), so every transform configuration
gets this same map.

The map loop is:

| Address | Bytes | Instruction |
|---|---|---|
| 0x1424D977B | `BB 01 00 00 00` | `mov ebx,1` |
| 0x1424D9794 | `BE 20 00 00 00` | `mov esi,20h` |
| 0x1424D9900 | `48 8B 0F` | `mov rcx,qword ptr [rdi]` (name pointer from the table) |
| 0x1424D9903 | `44 8B C3` | `mov r8d,ebx` (the bit value) |
| 0x1424D9906 | `49 8B D6` | `mov rdx,r14` (the map) |
| 0x1424D9909 | `E8 D2 EB 64 02` | `call 0x144B284E0` (insert name -> bit) |
| 0x1424D990E | `D1 C3` | `rol ebx,1` |
| 0x1424D9910 | `48 8D 7F 08` | `lea rdi,[rdi+8]` |
| 0x1424D9914 | `48 83 EE 01` | `sub rsi,1` |
| 0x1424D9918 | `75 E6` | `jne 0x1424D9900` |

Thus the first name gets `1`, the next `2`, `4`, ... and the 32nd `80000000h` (the rotate is on 32 bits).
The 32 name pointers, read from the exe at `0x145672F20` (eight bytes each), are:

| Index | Name | Bit | `RenderConditionIDs` number |
|---:|---|---:|---:|
| 0 | ColorTransform | 00000001 | 1 |
| 1 | PhysicsTransform | 00000002 | 2 |
| 2 | DestructionTransform | 00000004 | 3 |
| 3 | Selected | 00000008 | 4 |
| 4 | Unselected | 00000010 | 5 |
| 5 | Common01 | 00000020 | 6 |
| 6 | Common02 | 00000040 | 7 |
| 7 | Common03 | 00000080 | 8 |
| 8 | Common04 | 00000100 | 9 |
| 9 | Common05 | 00000200 | 10 |
| 10 | Common06 | 00000400 | 11 |
| 11 | Common07 | 00000800 | 12 |
| 12 | Common08 | 00001000 | 13 |
| 13 | Common09 | 00002000 | 14 |
| 14 | Common10 | 00004000 | 15 |
| 15 | Common11 | 00008000 | 16 |
| 16 | SkyDay | 00010000 | 17 |
| 17 | EffectShield | 00020000 | 18 |
| 18 | EffectRepair | 00040000 | 19 |
| 19 | EffectStun | 00080000 | 20 |
| 20 | EffectBurn | 00100000 | 21 |
| 21 | ShowWarningLights | 00200000 | 22 |
| 22 | Riot | 00400000 | 23 |
| 23 | RiotSpecial01 | 00800000 | 24 |
| 24 | NoInhabitants | 01000000 | 25 |
| 25 | Ruin | 02000000 | 26 |
| 26 | Irrigated | 04000000 | 27 |
| 27 | GroundDecalDefault | 08000000 | 28 |
| 28 | GroundDecalVariation | 10000000 | 29 |
| 29 | Electricity | 20000000 | 30 |
| 30 | Common12 | 40000000 | not in `RenderConditionIDs` |
| 31 | EnableShipWave | 80000000 | not in `RenderConditionIDs` |

The first 30 numbers are the shipped `RenderConditionIDs` group of the `GlobalBalancing` asset
(GUID 2001270) in `data/base/config/export/assets.xml`; the same numbers stand in
`data/base/config/export/properties.xml`. `Common12` and `EnableShipWave` are in this 32-entry
name table and have bit 30 and 31 even though the group does not list their numbers. That is a
new gap (E43): where those two numbers come from is not decoded.

The 30 numbers of the group arrived in the installed game's `GlobalBalancing` object at
`[0x14746F618]`. `0x142A31E40` gets asset id `1E8976h` = 2001270 (named `GlobalBalancing` in
`assets.xml`) and stores the returned object into the global. A code path that takes the group by
index is `0x143700CE0`: `mov edx,dword ptr [rax+rdi*4+0DCh]`, then `dec edx`, `mov eax,1`,
`shlx ecx,eax,edx` (see its `0x143700CE0` callers `CPropertyBuffable::RemoveBuffGUID`). So the
DWORD array begins at `[GlobalBalancing]+0xDCh`; entry 25 is offset `0xDC + 25*4 = 0x140`, its
name is `Ruin`, and its bit is `1 << (26-1) = 0x02000000`. This agrees with the semantic caller
below.

`0x8000000` is indeed `GroundDecalDefault` in this name table. That does **not** make it the
bit the game raises for a placed object; it is also the bit of the hand-broom animation sequence
(`docs/shared/engine/hand-written-values.md`, line 34), and the setter that decides whether it is
raised for ground decal has not been tied to placement yet.

## What a ruin transition raises (PROVEN)

`0x1437B09A0` (`rdgs::RuinStateHelper::EnterRuinState`) fetches property 0x193 from the object
and calls `0x14375FE70` with `dl=1`:

| Address | Bytes | Instruction |
|---|---|---|
| 0x1437B0D0C | `BA 93 01 00 00` | `mov edx,193h` |
| 0x1437B0D11 | `48 8B 06` | `mov rax,qword ptr [rsi]` |
| 0x1437B0D17 | `48 8B CE` | `mov rcx,rsi` |
| 0x1437B0D1A | `FF 50 10` | `call qword ptr [rax+10h]` (property 0x193) |
| 0x1437B0D20 | `74 0A` | `je 0x1437B0D2C` |
| 0x1437B0D22 | `B2 01` | `mov dl,1` |
| 0x1437B0D24 | `48 8B C8` | `mov rcx,rax` |
| 0x1437B0D27 | `E8 44 F1 FA FF` | `call 0x14375FE70` |

`0x14375FE70` then does:

| Address | Bytes | Instruction |
|---|---|---|
| 0x14375FF81 | `48 8B 05 90 F6 D0 03` | `mov rax,qword ptr [0x14746F618]` |
| 0x14375FF8D | `8B 88 40 01 00 00` | `mov ecx,dword ptr [rax+140h]` |
| 0x14375FF93 | `B8 01 00 00 00` | `mov eax,1` |
| 0x14375FF98 | `FF C9` | `dec ecx` |
| 0x14375FF9A | `C4 E2 71 F7 D0` | `shlx edx,eax,ecx` |
| 0x14375FF9F | `8B 4B 14` | `mov ecx,dword ptr [rbx+14h]` |
| 0x14375FFA2 | `85 CA` | `test edx,ecx` |
| 0x14375FFA7 | `40 3A C6` | `cmp al,sil` |
| 0x14375FFAA | `74 1E` | `je 0x14375FFCA` |
| 0x14375FFAF | `74 07` | `je 0x14375FFB8` |
| 0x14375FFB1 | `0B CA` | `or ecx,edx` |
| 0x14375FFB3 | `89 4B 14` | `mov dword ptr [rbx+14h],ecx` |
| 0x14375FFB8 | `C4 E2 68 F2 C1` | `andn eax,edx,ecx` |
| 0x14375FFBD | `89 43 14` | `mov dword ptr [rbx+14h],eax` |

So the call with `dl=1` raises the `Ruin` bit when it is not already up; the other arm clears it
with `andn`. The field changed is the DWORD at `+0x14` of the property-0x193 object returned by
the object's getter for 0x193. A caller that reaches this path is
`rdgs::CPropertyHealth::SetHitpoints`: with HP <= 0 and no existing ruin guard it calls
`0x14372B590`, which is the path whose `0x1437B0D27` call is shown above.

## What a whole building raises (PROVEN, checked by Claude 2026-12-26)

All addresses: the installed `Anno117.exe`, read with `anno_research 117 code`.

- `0x14ff80a70` (reached through `0x143732870`, from `CPropertyHealth`) sets the bit by the health:
  1. The object's Health group (`0x1429f8cd0`) must have the word 1 at +0x40 (`0x14ff80aa5`): `UsedRuinStateBehavior`.
     Its names are the table at `0x145673060` (read by `0x1428dbc50`); number 1 is `AnimateWithRenderConditions`.
  2. The health is 1 (`0x14ff80abe`), or, with bit 1 at +0xB4 of the object, the hit points left by the most of them
     (+0x5C / +0x60, `0x14ff80ade` to `0x14ff80aeb`).
  3. `0x143730100` picks from `DamagedRenderConditions` (+0x50 to +0x58, 8 bytes each: limit, name): the first entry,
     then each one whose limit is not below the health and not above that of the last pick (`0x143730147` to
     `0x143730168`).
  4. The bit of the entry before goes down (`0x14ff80b87` to `0x14ff80bad`), that of the new one goes up
     (`0x14ff80bfa` to `0x14ff80c1d`), both `1 << (number - 1)` at +0x14 of property 0x193.
- So a building that was never hit has the first entry up. All 11 shipped lists are the same: `Common01` at 1 (`0x20`),
  `Common02` at 0.66, `Common03` at 0.33, `Common04` without a limit. 13 more assets inherit one by `BaseAssetGUID`.
- What waits for it: the governor's villas, the archer and ballista towers. The Roman Celtic villa raises `0x20` in its
  own sequence. For the others the viewer found the same state so far by a rule of its own (parts.rs `standing`: the
  lowest bit that shows a model), so they are drawn whole already; nothing of them is missing.
- `rust/files/src/health_117.rs` (in the source since 2026-12-26) reads the rule of the game, for the building's own
  .cfg.
- **The files that its .cfg holds DO get the bit (PROVEN, installed exe, 2026-12-26).** The mask travels in the
  object's 72-byte render record and is passed down the scene tree:
  - `0x143760880` builds the record at `rsp+0x40` and calls `0x14375b050` -> `0x15006e7c0`. That function copies
    `[property_193+0x14]` into record `+0x3C` (`0x15006e8b0` to `0x15006e8b3`) and `[+0x18]` into `+0x40`
    (`0x15006e8b6` to `0x15006e8b9`). The record is sent by object id: `0x1422d2ff0` (`0x143760bce`, `0x143760c44`,
    and `0x1422d43a0` at `0x143760dc2`) reaches `0x1422e3ef0` -> `0x1424abe00`, which copies the 72 bytes into the
    scene node `+0xB8` (conditions at `+0xF4` = record `+0x3C`).
  - The file-root scene-node slot `+0x40` is `0x1424ca3e0` in both root class tables (`0x145590e20` and
    `0x1455913e0`): it copies the record to `node+0x48` and calls every child's slot `+0x40` with the same record.
  - The FILE scene-node class (`0x14556bfb0`) has its own slot `+0x40` = `0x14232c850`. It modifies only the
    record's draw flags at `+0x44` (`0x14232c9c6` to `0x14232c9e4`), leaving the conditions at `+0x3C` untouched,
    and calls the nested scene node `[FILE node+0x30]` slot `+0x40` with the same record (`0x14232ca0e`, record copy
    at `0x14232c9e7` to `0x14232ca05`). A part inside a FILE entry or inside its nested file therefore sees the
    building's condition mask at record `+0x3C`.
  - Contrast: objects in a parent's attached/held list (`parent+0x120`, updated by `0x1424af320`) get record `+0x3C`
    cleared to 0 (`0x1424af35a` xor r12d, `0x1424af499` mov `[rsp+0x7C]`, r12d), so hand-held .cfg files do not
    inherit the parent's mask. FILE entries are children of the scene tree and do.
- **An entry without `EqualOrBelowHealth` has limit `0.0f` (PROVEN, installed exe, 2026-12-26).** The fresh entry is
  the static at `0x1474BEDD8` (getter `0x14295D790`; guarded by `0x1474BEDD0`), and the list reader at `0x14295E384`
  zeroes both its dword limit (`[rax]`, `mov dword ptr [rax], esi`, esi=0) and its word name (`[rax+4]`) before it
  calls `0x14295D680` (`EqualOrBelowHealth` into `[rax]`, `RenderCondition` into `[rax+4]` via `0x1428DAED0`). A missing
  tag therefore leaves `0.0f`. The picker `0x143730100` (`0x143730147..0x14373016B`): it always takes the first entry
  (`test cx,cx; je` sets `cx` and `xmm1` on its first pass regardless of its limit), then replaces the pick only when
  `limit >= health` (`vcomiss limit,health; jb skip`) and `last_limit >= limit` (`vcomiss last,limit; jb skip`). Thus
  `Common04` (limit 0.0) is picked only at health `0`: a dead building (`hp = 0`) raises `Common04`, health in
  `(0, 0.33]` keeps `Common03`. `rust/files/src/health_117.rs` must treat a missing limit as `0.0`, not `None`/skip.

### What the entries show (counted in the shipped .cfg, 2026-12-26; not built)

Entries of the .cfg that wait for each state; one can wait for several.

| .cfg | Common01, whole | Common02, up to 0.66 | Common03, up to 0.33 | Common04, last |
|---|---|---|---|---|
| Roman governors_villa_02 | 102 files, 5 models | 79, 5, 1 effect | 58, 6, 3 effects | 27, 6, 3 effects |
| Egyptian governors_villa_02 | 130 files, 6 models | 122, 6, 1 effect | 96, 6, 3 effects | 27, 6, 3 effects |
| Roman Celtic governors_villa_02 | 127 files, 7 models | 109, 5, 1 effect | 83, 6, 3 effects | 31, 6, 3 effects |
| roman_tower_01 | tower_02, flag | roman_tower_die_07_01 | ..._07_02 | ..._07_03 |
| roman_tower_02 | ballista_tower, crane, flag, 4 torches | ..._02_die_02_01, crane, 4 torches | ..._02_02, crane, 2 torches | ..._02_03 |
| roman_tower_wood_01 | tower_wall_wood, flag | ..._wood_die_01_01 | ..._01_02 | ..._01_03 |

- With each state banners, torches and plants go, and pieces of ruins come (`roman_residence_ruin_estate_villa_01` to
  `_10`). `smoke_billow_mid_01.rdp` rises in the last state (two of its three effects).
- PROVEN (2026-12-26): a health of 0 shows `Common04`; its missing limit is `0.0f` (see the picker and reader above).

## Ruin in the shipped files (counted 2026-12-26)

- 162 .cfg files wait for `0x2000000`, 171 times. All are people: it is a fishing rod or an axe in the hand. No building
  waits for it, so the viewer raises nothing for it.
- The numbers of `Common12` (31) and `EnableShipWave` (32) stand in `RenderConditionIDs` of `assets.xml`, not of
  `properties.xml`: this answers E43.
- The function `0x1424D9730` puts its 32 names on the stack, one by one; it does not read the table at `0x145672F20`.
  That table has other readers (`0x1428dafe0`, `0x142ec73f0`, `0x142ee6150`). The names and their order hold.

## Who else raises bits (Claude, 2026-12-26; installed exe)

- **Defaults (PROVEN, shipped files).** `properties.xml`: `UsedRuinStateBehavior` is `SpawnDynamicRuinMeshes`. So for an
  asset that sets nothing itself, in a base or in its template, `0x14ff80a70` raises nothing (`ship_01`,
  `household_amphorae`). `templates.xml` sets it in two templates only: `MeshGraphHealthDummy` and
  `MeshGraphHealthDummyBuffable`, with the same list as the towers (`Common01` at 1,
  `Common02` at 0.66, `Common03` at 0.33, `Common04` last).
- **Walls.** The assets of walls and ornament walls name such a dummy (`MeshGraphEdgeHealth` / `HealthDummy`; 27889 names
  31567) and their pieces only by a folder (`TileSetCfgFolder`). The template of 31567 has the list: a whole wall edge is
  `Common01`. The dummy has no mesh; the picked state is kept in the health property all the same (+0xF0, valid with
  +0xF2, `0x14ff80beb` to `0x14ff80bef`). **UNKNOWN: what carries it to the tiles.**
- **What a change of health does to a wall (PROVEN).** `CPropertyHealth::OnHitpointsChanged` takes the network from
  property `0x17D` or `0x17F` (the dummy's `MeshGraphEdgeHealthDummy`, network number at +0x10; `0x1437303a3` to
  `0x14373041a`) and calls its slot +0x260 (`0x1437304c1`) with the place of the object as two whole numbers (+0x9C and
  +0xA4). The tables with that slot are `0x1456ce5f8` and `0x14573ac18` (`0x142d660b0`), `0x1456cf9a8` and
  `0x145705130` (`0x142d5f710`). It redoes the places from x-1 to x+2 in both directions:
  - `0x142f20190` keeps one dummy for each place. Where two stand on one place, the one with more hit points stays
    (property `0x182`: +0x5C now, +0x60 at most; `0x142f2061d`).
  - `0x142f1f6b0` marks each edge: +0x33 "not at full health" (`0x142f1f72f` to `0x142f1f735`, written `0x142f1f825`),
    +0x32 a byte (+0x39) of the object's data, only read when the health's +0x58 is up (`0x142f1f73c` to `0x142f1f762`).
  - `0x142f20be0` skips places at full health (`0x142f20d7f`); around the others it calls `0x142f10fc0` for the place and
    both ends of each of its edges. INFERRED: that cuts long pieces into single ones; `0x142f10fc0` was read only at its start.
  - None of what was read here hands on a `Common` bit. NOT READ: `0x142f11540` (`CMeshGraph<2>::Apply…`), which runs last
    (`0x142f21302`), and who reads +0x32 and +0x33.
- **Ruled out:** `0x143763550` gives the state of an object to each piece in its property `0x1A5`, but the template of the
  dummy (Object, Health, MeshGraphEdgeHealthDummy, SoundEmitter, Locked) names no such list.
- The tiles of an edge get bits from `0x142eb57a0` (class table `0x1456c8330`, slot +0x110), called by one method per kind
  of network (`0x142ef4e90`, `0x142f4a5b0` and those that hold `0x142f04a96`, `0x142f181aa`, `0x142f2c1b6`,
  `0x142f3a02a`): `0x1000` when bit 1 of the edge's byte +0x1C is up; `0x142f4a5b0` adds `0x20000000` (Electricity);
  `0x142eb57a0` adds `0x80000` (EffectStun). None of them raises a state of health.
- Bits reach the graphics by `0x1422d2710` (4 callers) and `0x1422d25c0` (15 functions). Numbers taken from
  `GlobalBalancing` +0xDC: Irrigated `0x14373fea0` (at `0x14374031d`, property 0x193 of an object), Common09 to Common11 `0x143668c20`,
  the four effects `0x143380820`, Common07 and Common08 `0x142c929b0`, NoInhabitants `0x143c96fa0`, `0x143ca4c20`, `0x143cb6d80`,
  `0x143d67630`; by number from data `0x142dc6720`, `0x143700ce0`, `0x143709b10`.
- NOT FOUND: who raises `SkyDay` (no reader of +0x11C among the users of `GlobalBalancing`), and what makes a tile of an
  irrigation channel `Irrigated`.
- **Ground decal bits are only cleared (installed exe, 2026-12-26; checked in the exe by Claude).** `0x14375ccd0` at `0x14375d25a` reads
  `[0x14746F618]+0x148` (the `GroundDecalDefault` number), does `dec` / `shlx` to make the bit, tests it in
  `[rdi+0x14]`, and `andn` clears it at `0x14375d26e..0x14375d276`; then calls `0x14375a9b0`. The same function
  reads `+0x14c` (Variation) at `0x14375d288` and clears that too. `0x14375d410` does the identical two clears
  at `0x14375e03d` and `0x14375e06c` on `[r15+0x14]`. Both are called only from `0x14375cab0`
  (`0x14375cb1c`, `0x14375cb2c`; a vtable entry at `0x145751c48`). No code was found that ORs either bit from
  these slots: in 117 they are not the general placed-object default they are in Anno 1800. The placed, whole
  building bit remains the `DamagedRenderConditions` first entry through the health path above.
- **Effect bits are only cleared there too (installed exe, 2026-12-26; checked in the exe by Claude).** A scan of all 41 functions that
  reference `GlobalBalancing` found one reader of the four effect IDs: `0x143380820` reads `+0x12c`
  (`EffectBurn`) at `0x143380f25`, `+0x124` (`EffectRepair`) at `0x143380f5a`, `+0x120` (`EffectShield`) at
  `0x143380f8a`, and `+0x128` (`EffectStun`) at `0x143380fba`. For each it does `dec`/`shlx` and tests the bit
  in `[r15+0x14]`; if set, `andn` clears it (`0x143380f3f`, `0x143380f6f`, `0x143380f9f`, `0x143380fcf`) and
  calls `0x14375a9b0`. This is a remover, not the writer that raises `EffectBurn`. No OR site through the
  `GlobalBalancing` slots was found.

## What is not proven yet

- Whether anything is raised for a newly placed object that has no `DamagedRenderConditions`.
- Which code raises `EffectBurn` (name-table index 20, bit `0x00100000`) for a burning object.
  The condition-bit setter pattern is known (`dec`, `1 << n`, `or` into `[+0x14]`), but the
  caller for the burning state has not been identified.

## Searches done that did not finish this answer

- `anno_research 117 writers 0x14 --in 0x142400000 0x144000000`: bit writers are not enough to
  identify the owner; a raw hit may sit inside another instruction (`0x1425C1C89` was wrong, the
  instruction was `0x1425C1C87 48 89 45 80 mov [rbp-80h],rax`).
- `anno_research 117 tag DamagedRenderConditions`: two readers, `0x14295D800` (RuinStateConfig)
  and `0x14295E2E0` (Health group). The parsed vector is read by the config loader, not yet by a
  runtime caller.
- Binary Ninja (old-build database) on `sub_14295C0F0` / `sub_14295BF70` showed the item format;
  `CPropertyHealth::OnHitpointsChanged` (`sub_14372CA00`) computes the HP fraction and drives
  visual damage, but it does not iterate the `DamagedRenderConditions` vector itself.
- 2026-12-26, the guide's E1 leads followed in the installed exe: `0x14294bf00` is the large data-side
  function around the `RenderConditionIDs` tag (`AnimalFrights`, `AutoTargets…` and other asset fields follow
  in the same function; it is not a runtime condition setter). `0x1424d9730` builds the 32-name map on the
  stack (`GroundDecalDefault` at `0x1424d98c3`; the word it is paired with is `1Bh` = 27, the zero-based
  index behind `RenderConditionIDs` 28) and `0x1439a1260` builds another name/number table (`0x1439a1c8e`,
  value `1Bh`/`1Ch` at `0x1439a1c81`/`0x1439a1c9d`, inserted by `0x143ae8a90`).
  Neither name-table builder writes a condition byte. The only caller of `0x1439a1260` is `0x143acd230`
  (at `0x143acd392`), the `datasets` enum-table registration that also calls the tables of SequenceInfo,
  Rotation90, etc.; it registers the "RenderCondition" dataset, not a runtime setter. The runtime writer that
  raises a ground-decal bit from the shipped number (or the consumer of the table at `0x145672ff8`) is still
  NOT FOUND.
- 2026-12-26: all 41 functions that reference the `GlobalBalancing` pointer `0x14746f618` were searched for
  the literal masks `0x08000000` / `0x10000000`; none contains one (one float constant matches the hex
  `8000000h` spelling only). The bit is therefore computed from a condition number or set through another
  route; the literal-mask shortcut does not find it.

## Dust when an object is built or falls (2026-12-26)

PROVEN in this game's exe, `0x1424d2030`, entered with the new state and the place of the object:

- States 5 and 6 (`0x1424d27e2` sub 5, `0x1424d27e6` cmp 1, `0x1424d27ea` ja) start `data/base/graphics/engine/feedback/collapse_smoke.cfg`
  (`0x1424d2867`) once, at the place of the object. State 2 (`0x1424d2356`) starts `construct_dust.cfg` (`0x1424d2417`), or
  `construct_dust_rect.cfg` (`0x1424d26ab`) when x or z of the extent (+0x6c, +0x74) is at least 1.3 times (`0x146323d58`) the other.
- Size: the scale of the object is multiplied with `MeshRadius` when that is over 0 (`0x1424d2815` reads +0x78, which the reader of the tag
  writes at `0x1424d500f`).
- Files that are part of the object start no dust of their own (`0x1424d229a`, `0x1424d22d3`).
- State 2 confirmed 2026-12-28. As a formula, x and z being the object's size (MeshExtent of the first part of its .cfg; Extent when one of
  its three is missing, `0x1424d4fec`; MeshRadius missing: the length of that size, `0x1424d506a`), all in the units of the file:
  `long = x >= 1.3 * z or z >= 1.3 * x` (`0x1424d23bc`); `file = long ? construct_dust_rect.cfg : construct_dust.cfg`;
  `turn = long and x > z ? -90 degrees about the upright : 0` (a quaternion with sin(-0.785398), `0x1424d2581`, and cos(0.785398),
  `0x1424d256d`: it holds half the angle); `scale = scale of the object * (MeshRadius > 0 ? MeshRadius : 1)` (`0x1424d2385`).
- **What our program uses it for:** `rust/app/src/site_dust.rs`, Show > "Blueprints of the game": the dust that rises as the plan is put
  down and as the building begins. The 1.3, the angle and both paths are read from the exe at these places at run time. **Found again
  after an update** by the texts of the two paths, which are used in this function alone.

## Walls and watered fields (2026-12-26) — partial, PROVEN parts in installed exe

**Watered fields (`0x14373fea0`).**
- Called from `0x14373fdb0` (transform/step `0x14373f880`, table `0x14572d8f8`), which runs on an object with bit 0 of
  `[object+0xB4]` and looks up its region/island.
- It reads property **0x16C** at `0x14373ff0a` (`BA 6C 01 00 00`) and asks `0x1436674d0(prop, 2)` for the connector set at
  index 2. `0x143667560` names the five indices: 0 `marsh_street_connector`, 1 `aqueduct_connector`, 2
  `irrigation_connector` (`0x145754fa0`, selected at `0x14366761b`), 3 `overground_sewer_connector`, 4
  `underground_sewer_connector`. For each 12-byte entry
  `0x143668880(entry, 2, 0)` checks the tile grid at the entry's x/z (`entry+0`, `entry+4`) for the connector network;
  any hit sets `bl = 1` (`0x1437401de`). So the property is the irrigation/connector network of the object, not a texture.
- It gets property **0x193** at `0x14373ff63` (`BA 93 01 00 00`), then toggles the **`Irrigated`** bit from
  `[0x14746F618]+0x144` (= `RenderConditionIDs` number 27, `1 << 26 = 0x04000000`) in `[prop193+0x14]` at
  `0x143740313..0x14374034f` (bit test `0x14374032f`, `or` at `0x14374033d`, `andn` at `0x143740342`, store
  `0x143740347`, notify `0x14375a9b0` at `0x14374034f`).
- At `0x143740303` it also calls `0x14375c950(prop193, 0x1D, r8b, 1)` -> `0x150076710`, which takes the condition number
  from `[GlobalBalancing + 0xDC + 0x1D*4]` = `+0x150` (`RenderConditionIDs` number 30, `Electricity`, bit `0x20000000`)
  and sets/clears it in `[prop193+0x14]` from the distance test (`0x1437402dc..0x1437402f9`, threshold `0.05`). That
  second bit is proven from the data order, though its purpose on a field is not read further.
- At the end `0x143740621` gets property **0x18F** (if present) and calls `0x143724ce0(prop18F, bl, 1)`
  (`0x143740640`); that setter uses `[GlobalBalancing + 0xB8 + id*4]` and `0x143724d80`. Its meaning is still open.
- What the viewer needs for the watered tiles is therefore the **`Irrigated` condition bit** (bit 26, `0x04000000`):
  parts/cfgs that wait for `<Conditions>67108864</Conditions>` are shown while the field is watered. In the shipped
  files that condition is proven on field-worker basket cfgs (`field_worker_*basket*.cfg`, 28 occurrences); the field
  cfgs (`field_oats.cfg` / `field_wheat.cfg` etc.) use only the growth condition bits 32/64, and their `field` ground
  planes are generic `generic_groundplane_*.cfg` / `maps/*_diff.tga`. Where the watered ground tile itself is drawn
  (which cfg or texture, and which property selects it) is **still UNKNOWN**; it was not found in `0x14373fea0`.
- Related asset data: `IrrigationConfig.IrrigationTiles.IrrigationTileDefinitions` in `assets.xml` (assets 8789
  "IrrigationConfig - Celtic", 149721 "IrrigationConfig - Egypt") only gives spread radii/tile-self-irrigation flags
  (`Source_Static`, `Source_Canal`, `Source_Building_*`), not a cfg/texture; `VisualsAndEffects.Vegetation
  (FadingSpeed 0.01, BlurRadius 3)` and `CanalFlowFeedback` are its visuals. Read by `0x14c084360` / `0x142972310`.

**Walls under construction / stand-in (`0x142f11540`).**
- `0x142f11540` is `rdgs::meshgraph::CMeshGraph<2>::ApplyVerifiedAtomicChanges` (log text `MeshGraph: {} {}` at
  `0x142f117b4`). It runs last in the wall health update `0x142f20be0` (`0x142f21302`) after `0x142f10fc0` splits the
  places of an edge whose health dummy (`property 0x182`, hit points `+0x5C`/`+0x60`) is not at full health. It only
  applies the collected mesh-graph changes (its calls are generic graph/undo helpers); it reads no render property or
  texture itself. The render data of a wall comes from the wall asset's **`MeshGraphStyle`** property in `assets.xml`:
  - reader `0x1426f2540` reads `MeshGraphType`, `PerSkinConfig` (items), `AdditionalConfigs`, `CrossingReplacements`, [confirmed 2026-12-27 (job 79): full AdditionalConfigs item reader 0x14b1b26f0 (0x28 B: +0 word AdditionalConfigType, +8 ConfigFile, +0x10 OptionalDiagonalConfigFile, +0x18 float Position, +0x1c float Length, +0x20 byte UseForUnitPlacement), vector at 0x1426f2540 +0x40 stride 0x28, runtime 0x142ef2500/0x14248d460; see "Job 79: where MeshGraphStyle/AdditionalConfigs puts its file".]
    `MaintenancePerUnitLength`, `CreateBorderAroundBlocking`, `ConnectionTool`, `UpgradesTo`; `0x1426f1c60` reads each
    `PerSkinConfig` item's `SkinGUID`, `TileSetCfgFolder` (`0x1426f1c9d`/`0x1426f1cf8`) and `FilePath1x1Preview`
    (`0x1426f1cfd`/`0x1426f1d53`).
  - Example (base Roman wood wall asset **54986**, `Military Roman Wall Wood`, `WallBaseAsset` in properties.xml
    `ConstructionAI > Military > Walls > PerRegion > Roman`): `MeshGraphStyle.PerSkinConfig[0].TileSetCfgFolder =
    data/base/graphics/roman/infrastructure/walls/wall_wood/`, `FilePath1x1Preview =
    data/base/graphics/roman/infrastructure/walls/wall_wood/roman_wall_wood_preview.cfg`, `UpgradesTo = 27889`
    (`WallUpgradeAsset`, Military Roman Wall Stone), `MeshGraphEdgeHealth.HealthDummy = 54987`. The preview cfg is a 1x1
    MODEL with material `voada_island_walls` (ShaderID 8) and textures
    `data/base/graphics/roman/infrastructure/walls/wall_wood/maps/voada_island_walls_diff.tga`, `_norm.tga`,
    `_metal.tga`, `_height.tga`; the real wall pieces are cfgs in `TileSetCfgFolder` (the wood crossing asset 153389
    points to `walls/wall_wood_crossing_canal/`, etc.).
  - **Wall piece cfg conditions (added 2026-12-26, shipped files):** the straight piece cfg named by `HitBoxReferenceCfg`
    (`data/base/graphics/roman/infrastructure/walls/wall_wood/roman_wall_wood_10_straight.cfg`) has four MODELs, each with a
    `VISIBILITY_TRANSFORM` waiting on one wall state bit: `<Conditions>32</Conditions>` for model `wall_wood_10` (same
    `voada_island_walls` textures), then 64, 128, 256 for the three `roman_wall_wood_10_straight_die_01_0[1-3]_lod0`
    models. These are `RenderConditionIDs` Common01..Common04 (intact and three damage stages), so a wall tile draws only
    while the matching Common bit is in its condition mask; the source of the Common bit on tiles is the open point above.
    The `FilePath1x1Preview` cfg (`roman_wall_wood_preview.cfg`) is one model `wall_wood_x_01.fbx` with materials
    `voada_island_walls` and `rope_atlas` (diffuse `.../wall_wood/maps/voada_island_walls_diff.tga` and
    `.../ropes/rope_kit_01/maps/rope_atlas_diff.tga`); INFERRED to be the 1x1 placement/under-construction stand-in, not
    read to its draw call.
  - Still **UNKNOWN**: which of these cfgs is the visible stand-in while a wall is under construction, and how the health
    dummy's picked `Common` state reaches the wall tiles (`0x142f11540` does not read +0x32/+0x33). For watered fields,
    the `67108864` (`Irrigated`) condition in the shipped files was found only on field-worker basket/shovel FILE entries
    and irrigation-channel waterfall particles, not on field ground-plane cfgs; the watered ground tile's own cfg/texture
    is still not found.

## Cut-out holes and gated parts (job 23, PROVEN, installed exe, 2026-12-26)

- A ground hole is not a separate list in Anno 117. CutOut geometry is an ordinary MODEL part
  whose material has ShaderID 4 or 5; `0x1424B5CB0` returns material pass bits `0x180000` for
  ShaderID 4/5 at `0x1424B5EBB` (bit 19 = `0x80000` = CutOut), and the picture pass-list entry
  `0x142627F90..98` tests the pass bit with `shlx`/`test` (off-screen lists go through
  `0x142627DE0`; normal pictures through `0x142628EE0` -> `0x142628720`, which asks the same
  `0x1424B5CB0` at `0x142628851`). The CutOut pass starter `0x1422AE2C0` is
  `BA 00 00 08 00` (`mov edx,0x80000h`) + `E9 D6 7B 37 00` -> `0x142625EA0`; it is registered for
  both CutOut passes (`0x1422ACAE7`, `0x1422ACD9D`).
- The state test is the normal model-node draw test. MODEL scene-node class `0x145591018` slot
  `+0x40` = `0x1424B45F0` copies the record and calls `0x1424B4110`; at `0x1424B41DB..E5` it
  loads the node's shown flag `byte [node+0x6E] > 0` into `r9b` and calls `0x142325120`; on false
  it jumps to `0x1424B45CD` (node not drawn in any pass, CutOut included). `0x142325120` returns
  false when `[node+0x18] & 0x2000000` (`0x14232513A..14F`), when `r9b == 0`
  (`0x142325151..154`), when a child/part's condition test fails (`0x142325180..19D`), or when
  `[config+0x10]+0x30` is nonzero and misses `test dword ptr [rdx+40h],ecx` at `0x142325161`
  (`je 0x1423251BE`). Only when all pass does it return true (`0x1423251B8`), optionally forcing
  colour RGB to white with `or dword [rsi+2Ch],0FFFFFFh` at `0x1423251B1` (alpha kept).
- The visibility transform runtime `0x1424D9980` / `0x14ABBA0F0` tests the condition mask at
  `0x14ABBA111` (`test dword [record+0x3C],mask`) and hides the node via `0x1424D9570`; the hidden
  node then enters `0x1424B4110` with `node+0x6E == 0` and draws nowhere. `model_cutout.fx`
  `psCutOut` additionally dithers `saturate(alpha - 0.5) * 2` (`model_cutout.fx:409..422`), so at
  alpha 0 it writes no stencil mark and no depth. Result: a gated cut-out part writes no hole; the
  viewer's old hole of a hidden/not-yet-shown part (`rust/app/src/model.rs:751` `stays`) is wrong.

## A sequence without animation, and a model without joints (job 36, 2026-12-26, installed Anno117.exe)

**Built (2026-12-27, `rust/app/src/figure.rs`, `Reads::rests`):** nothing asks for joints in Anno 117; a sequence without clips draws none of the models that sequences name (`files/src/sequence.rs`, `puts_away`). Counted in the shipped files: each of 28,066 clips that sequences give to models moves a joint, so the wall at `0x14ac7f430` hides nothing that is shipped. No file opens with an empty sequence, 134 have one among others.

Read with `anno_research 117 code/short/refs`; addresses are the installed `Anno117.exe`. The clip-use counter rule
is in `docs/anno117/engine/managers/ANNO117-OPTIMIZATION-MAP.md` ("Held models and running clips": MODEL node byte
`+0x6E`, setup `0x1424ce130`, draw test `0x1424b4110` → `0x142325120`).

### (a) A model without joints, named by an animation in the sequence: it counts and the model is drawn

- **Type-0 clip start `0x142477cf0`:**
  - resolves ModelID through `0x1424cabe0(layer, 2, ModelID)` (`0x142477d36`); reads the model's animation list from
    `[config+0xd0]` (entry 8 bytes, index = AnimationID `[element+0x14]`, bounds by `q[config+0xd8]`); null → fail.
  - requires Scale (`f[entry+0x5c]`) non-zero: `0x142477de6 0F 84 6F 02 00 00 je 0x14247805b` (fail).
  - reads the node's current LOD: lod index from node `+0x54` high bits and LOD array word `[config+0x150]>>9`, <5
    (`0x142477f84..fd0`), then LOD object `v11 = [config+0x150 + index*8 + 8]` and its RDM data `v10 = [v11+0x18]`
    (`0x142478008..012`; `InitLOD 0x1426218b0` stores `LOD+0x18 = RDM data` and `LOD+0x88 = RDM record +8`).
  - calls `0x14252b0d0(lodIndex, [node+0x30] figure key, v10, [entry+0x60] clip-data index, ...)` (`0x142478039`); if
    the result is `-1` (`0x142478049..4c`) it returns false. Otherwise `0x142478052` calls `0x142478a80(event+0x18)`,
    which increments the MODEL node counter byte `+0x6E` if `< 0xFF` (`0x142478a8d..a98`), and returns true.
- **Readable gates of `0x14252b0d0` (480 B):** `arg4` (clip-data index) `< (animmgr+0x650 − +0x648)>>5` and the
  0x20-byte entry `[animmgr+0x648 + arg4*0x20]` non-null with `i[entry+0x1c] < 0` (`0x14252b10c..12f`); `arg3 != 0`
  (`0x14252b125`, arg3 = `[LOD+0x18]` RDM data); figure lookup `0x142526f80(animmgr, arg2)` (thunk to protected
  `0x14ac7f430`) must give an index `< (animmgr+0xa0 − +0x98)/0x248` and `arg2.y < [figure+0x130]`
  (`0x14252b16f..18a`); then it allocates a slot ticket and queues a 0x30-byte command. **No joint count is tested**
  in readable code.
- **Figure binding does not require joints when animations exist:** `0x1424bb490` chooses LOD object `v4`; requires
  `i[v4+0x88] > 0`; takes the figure branch (sets bit 0 of node `+0x44`) when the model's skeleton joints
  `([RDM+0xb8]−[RDM+0xb0])>>3 > 0` **OR** the animation list is non-empty `q[config+0xd0] != q[config+0xd8]`
  (`0x1424bb521..54e`). It then hashes the figure name and calls `0x14252ac80(key, ...)`, which writes the figure
  key into `[node+0x30]` (`0x1424bb697..6fc`). A model with animations but no joints therefore stays on the figure
  branch.
- **Draw test:** `0x1424b4110` reads `cmp byte [node+0x6E], 0; seta r9b` and calls `0x142325120`, which only tests
  config flags, the counter (r9b) and the condition mask (`0x14232513a..164`) — no joint test.
- **Answer (a) 117:** yes, the animation counts (the clip use counter is incremented at `0x142478052`) and the model
  is drawn; a jointless model stands in its rigid/bind pose (no joints are moved). *Wall:* the figure lookup
  `0x14ac7f430` and the clip start/update `0x142527e20`/`0x14ac7f800` are protected jumps (>= `0x1478ed000`) and were
  not read; if the protected lookup still returned no figure for a jointless model, `0x14252b0d0` would return -1.
  The readable counter +1 and draw test above contain no joint requirement.

### (b) A placed object whose sequence is empty (or unset): the render player starts only the id sent; the component switches to IdleSequenceID on the state message, otherwise nothing plays

- **Game component SequenceData block** (`Mesh/SequenceData`, pointer at component `+0x20`; serializer `0x14376dd20` →
  `0x1437772a0`, defaults created at `0x14375cf51..82` when absent; default block 40 bytes):
  `+0x00 CurrentSequenceID = 0x00FFFFFF`, `+0x04 IdleSequenceID = 0x00FFFFFF`, `+0x08 CurrentSequenceSpeed = 1.0f`,
  `+0x10 CurrentSequenceStartTime (i64) = 0`, `+0x18 CurrentSequenceBlendTime = 166`, `+0x20 Dirty = 0` (bytes at
  `0x14375cf57..7e`: word FFFF at +0, dword FFFF00FF at +2, word 00FF at +6, 1.0f at +8, qword at +0x10 = 0, qword 0xA6
  at +0x18, byte 0 at +0x20). Setters: `0x14375e550(comp, id)` stores CurrentSequenceID (+0) and Dirty=1 (if id is
  sentinel and block is null it does not create one); `0x14375e5f0(comp, speed)` writes +8, Dirty=1;
  `0x14375e690(comp, start)` writes +0x10, Dirty=1.
- **Sender `0x1437632c0(comp, threadIndex)`** (called from the component update slot `0x143759d90` at `0x143759f90`
  and from `0x143760880`): if block `!= 0` and `b[block+0x20] != 0`, builds start = (thread clock + block `+0x10`)
  and calls `0x1422d3500(interface [0x14746f878], threadIndex, objectId=[comp+0x10], seqId=0x1547fdb80(&block[+0]),
  start, speed=block[+8], -1, blend=block[+0x18])` (`0x143763421..459`); command `0x8F` "object-start-sequence"
  writes: object index, SequenceID, 8-byte start time, speed, -1, blend. Then clears Dirty (`0x143763490
  b[block+0x20]=0`). The seqId goes through `0x144979840` → protected jump `0x1547fdb80` (not read).
- **Receiver/direct `0x1422e4080(manager, objectIndex, sequenceId, startTime, speed, ...)` (confirmed 2026-12-28, job 101: `0x1424ce3e0` recursion `0x1424ce47e`, `0x1424cf340` reverse scan `0x1424cf35d..3a1`, `0x1424ceed0` start `0x1424ce50b` read again in today's exe):** looks up the render object
  `[manager+0x1c0] + objectIndex*8` if flags `[manager+0x1d8][index]` pass (bit 0x20, 0x1F clear); if
  `[object+0x44]` bit 9 set calls `0x1424ce3e0(object, sequenceId, startTime − clockBase, speed, 1)` directly
  (`0x1422e40de..10d`), else queues `0x142333dc0`. `0x1424ce3e0` recurses layer children (type 1 nodes with child
  `+0x30`) and calls `0x1424cf340(player, sequenceId)`: walks `[player+0x88..+0x90]` from the last child down for a
  node whose vtable slot 1 returns 8 (SEQUENCE) and `[config+0x48] == sequenceId` (`0x1424cf35d..3a1`), then
  `0x1424ceed0` starts the run node (`+0x18` config, `+0x20` SequenceID, `+0x24` flags, `+0x28` start, `+0x2c`
  0x7ffffffe, `+0x34` speed = caller speed * config `+0x50`, `+0x30/+0x32` blend words, `+0x38` weight scale,
  `+0x3c` time 0, `+0x40` last -1, `+0x44` loop 0). Missing id → 0, nothing starts. **No element/track count is
  tested.**
- **Tick of an empty sequence:** `0x1424777d0` walks the run node's element list `+0x50` and dispatches only elements
  present; an empty SEQUENCE starts no clip, so MODELs named by any sequence of the CFG (counter reset to 0 by
  `0x1424ce130`) stay 0 → hidden by `0x1424b4110`/`0x142325120`; MODELs no sequence names keep 0xFF → drawn.
- **Choosing another sequence (Idle):** component handler `0x14375ee90` (vtable `0x145751ba0` slot 5) reads
  `i[arg2+0x10]`: for kind 7, 8, 12, 13 (and 9 when word `[[component+8]+0x10] == 4`) it calls
  `0x14375e690(comp, 0)` (StartTime 0, Dirty=1, `0x14375eef4..f4`) and then, unless the CurrentSequenceID has bits
  24..31 non-zero AND bits 16..23 != 0xFF AND low 16 != 0xFFFF (`0x14375ef18..30`), it copies IdleSequenceID
  (block `+0x04`) into CurrentSequenceID through `0x14375e550` (`0x14375ef32..51`). For ordinary small sequence ids
  (high byte 0) and for the default 0x00FFFFFF this copies Idle. There is no asset-table or first-key fallback in the
  readable 117 code; if Idle is 0x00FFFFFF, the sent id matches no SEQUENCE node and nothing starts.
- **Answer (b) 117:** an empty playing sequence really draws nothing of the models named by any sequence (never-named
  models keep 0xFF); it does not pick another sequence by content. Another sequence is chosen only through the
  component's state message `0x14375ee90`, which copies IdleSequenceID into CurrentSequenceID (and sets Dirty, so the
  next component update sends command 0x8F); with Idle unset (0x00FFFFFF) no sequence plays. A placed object whose
  SequenceData block is absent has Current=Idle=0x00FFFFFF and Dirty=0 → nothing is sent → no sequence plays.

## A model of a sequence before, between and after its clips (job 46, 2026-12-27, installed exe + shipped cfg)

**Confirmed 2026-12-28 (job 101, raw read again in today's exe):** TrackElement factory `0x1424d8120` vtables (type 0 `0x1455880b8` at `0x1424d858e`, type 1 `0x145588128` at `0x1424d8524`, type 2 `0x1455880f0` at `0x1424d84b7`, type 3 `0x145587d48` at `0x1424d8430`), outer/inner kind dispatch `0x1424777d0`/`0x1424779f0`, particle counter helpers `0x142478a80`/`0x142478ad0`, and record layout below match.

Installed `Anno117.exe` (390,386,168 B; SHA-256 `4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`), read with
`anno_research 117 bytes/code/short/callers/refs`. Addresses and instruction bytes below are from this build. The counter
question is the MODEL node byte `+0x6E` read by the draw test `0x1424b4110`; the particle node byte `+0xC8` uses the same
helper shape and is only mentioned where the same code touches it. Code at `>= 0x1478ed000` (section `.code`) was not
inspected; its targets are recorded UNKNOWN below.

### 1. The event tick, the record and the element kinds (PROVEN)

- Sequence run nodes keep a circular list `[run+0x50]` of 0x38-byte event records (sound.md §5; `0x1424777d0`).
  Record payload starts at `+0x10`: `StartTimeAbs i32 +0x10`, `EndTimeAbs i32 +0x14`, state dword `+0x18` (bit0 started
  `1`, bit1 ended `2`, bit2 `4`), clip slot id `+0x1c`, element pointer `+0x20`, context 16 B at `+0x28` = `{kind:i32;
  node:ptr at +0x30}`. `0x1424777d0` gets `run` in rcx, mask pointer in rdx, changed-flag pointer in r8; it calls
  `0x1424779f0(run, record+0x10, maskPtr, changedPtr)` and `0x142477cf0(run, record+0x10)` with those arguments.
- The TrackElement factory `0x1424d8120` maps XML `<Type>` to class vtables: Type 0 (ModelID/AnimationID clip) →
  `0x1455880b8` (`0x1424d8587..8e`), Type 1 (ParticleID) → `0x145588128` (`0x1424d851d..24`), Type 2 (Condition) →
  `0x1455880f0` (`0x1424d84b0..b7`), Type 3 (GUID sound) → `0x145587d48` (`0x1424d8430..37`). Vtable slot 1
  (`[element.vt]+8`) is a pure kind getter: `0x140394c00` = `33 C0 C3` returns 0; `0x1403d4d80` =
  `B8 01 00 00 00 C3` returns 1; `0x1404c2a80` = `B8 02 00 00 00 C3` returns 2; `0x1404c2290` =
  `B8 03 00 00 00 C3` returns 3. Both the outer dispatch in `0x1424777d0` (`0x14247784f..862`, bytes
  `FF 50 08 85 C0 0F 84 DB 00 00 00 83 E8 01 74 35 83 F8 01`) and the inner dispatch in `0x1424779f0`
  (`0x142477a15..a2c`, bytes `48 8B 01 FF 50 08 85 C0 0F 84 89 00 00 00 83 E8 01 74 23 83 E8 01 74 10`) call it.
- Record context for a Type-0 clip is `{kind = 2, node}`: `0x142477cf0` stores the model node at `[rsp+58h]` and `2` at
  `[rsp+50h]` (`0x142477d79..89` bytes `48 89 44 24 58 8B 45 00 C7 44 24 50 02 00 00 00 C5 F8 10 44 24 50`) and writes
  the 16-byte pair to `[rbp+18h]` = record+0x28 (`0x142477d8f`, `C5 F8 11 45 18`). Record context for a Type-1 particle is
  `{kind = 1, node}` written by `0x1424777d0` at `0x1424778c7..8e4` (`C7 44 24 30 01 00 00 00`, `mov ecx,6Eh`,
  `mov eax,0C8h`, `vmovups [rbx+28h],xmm0`).

### 2. Who raises +0x6E at a clip start (PROVEN)

- **Start trigger:** while `raw` (run local time `f[run+0x3c]`) is before `EndTimeAbs`
  (`0x142477834 C5 F8 2F C1 | 0x142477838 0F 86 60 01 00 00 jbe 0x14247799e` = end path when end <= raw) and state bit0 is
  clear (`0x14247783e F6 43 18 01; 0x142477842 0F 85 42 01 00 00`), `0x1424777d0` asks the element kind. Kind 0 calls
  `0x142477cf0` (`0x142477935 48 8D 53 10 41 C6 07 01 48 8B CE E8 ...`); on true it sets bit0
  (`0x142477949 83 4B 18 01`). The start scheduler `0x142477260` builds a new record with `StartTimeAbs = StartTime +
  duration*loop` when local time crosses `StartTime` (sound.md §4); before that crossing no record exists.
- **0x142477cf0 gates:** layer != 0; ModelID != -1; model node found via `0x1424cabe0(layer, 2, ModelID)` (`0x142477d31..d36`);
  AnimationID in bounds of the model's animation list `[config+0xd0]..[config+0xd8]` (8-byte entries) and entry != 0
  (`0x142477d47..d6f`). It resolves the model's LOD and calls `0x14252b0d0(lodIndex, [node+0x30], rdmData,
  [anim+0x60], startMs, blendMs, loops, speed, weightScale)` at `0x142478039` (`E8 92 30 0B 00`). Scale `[anim+0x5c] == 0`
  fails at `0x142477de6 0F 84 6F 02 00 00`. LoopCount `[anim+0x58]`: if 0 and sequence `Looped` byte `[config+0x58] == 0`
  it becomes 1 (`0x142477df4 85 DB 75 0F; 0x142477df8 48 8B 46 18; 0x142477dfc B9 01 00 00 00; 0x142477e01 38 58 58;
  0x142477e04 0F 44 D9`); in a looped sequence LoopCount 0 stays 0 (infinite wrap until the event window ends).
  If `0x14252b0d0` returns `-1` it fails (`0x142478049 83 F8 FF 74 0D`) and does not touch the counter.
- **Increment:** on success `0x14247804e 48 8D 4D 18; 0x142478052 E8 29 0A 00 00 call 0x142478a80` passes the record context.
  `0x142478a80` tests `kind == 2` (`0x142478a84 83 39 02 48 8B 41 08 75 15`), reads byte `[node+0x6E]`
  (`0x142478a8d 0F B6 48 6E`), and if `< 0xFF` increments and stores (`0x142478a91 80 F9 FF 73 2F FE C1;
  0x142478a98 88 48 6E`).
  A non-2 context goes to byte `+0xC8` and calls `0x1424c6470`. Return value 1 only if the increment happened; it does
  not check joints. This is the sole readable raiser for `+0x6E`, and it is the same one for every next clip of the same
  model (each clip start adds 1 while another may still be >0).

### 3. Who lowers +0x6E at a clip end — readable correction to job 13 (PROVEN / UNKNOWN)

- **Decrement helper `0x142478ad0` (PROVEN bytes):** `0x142478ad0 48 83 EC 28 83 39 02 48 8B 41 08 75 14` = if context
  `kind == 2` then `0x142478add 0F B6 48 6E; 0x142478ae1 84 C9 74 2E; 0x142478ae5 FE C9; 0x142478ae7 88 48 6E` (decrement
  `[node+0x6E]` if non-zero); otherwise byte `+0xC8` (`0x142478af1..afe`) and `0x1424c6470`. It exists for both kinds.
- **Its only readable caller is NOT a clip-end call:** `callers 0x142478ad0` / `refs` find one use, the call at
  `0x142477a70` inside `0x1424779f0` (`0x142477a6c 48 8D 4B 18; 0x142477a70 E8 5B 10 00 00`). That call sits in the
  kind-1 branch at `0x142477a4b` (reached only when element vt1() == 1, Type 1 ParticleTrackElement, vtable
  `0x145588128` slot1 = `B8 01 00 00 00 C3`). Its condition is run flag `b[run+0x24] & 4` plus speed/state bit2:
  `0x142477a4b F6 47 24 04; 0x142477a55 vmovss xmm0,[rdi+34h]; 0x142477a5e vucomiss xmm0,0; 0x142477a66 F6 43 08 04` →
  if speed == 0 and state bit2 clear, call `0x142478ad0(record+0x28)` and set state bit2 (`0x142477a75 83 4B 08 04`);
  the reverse branch at `0x142477a82` calls `0x142478a80` and clears bit2 (`0x142477a9f 83 63 08 FB`). That is a
  particle pause/resume pair; the stored particle context has kind 1, so even there `0x142478ad0` takes the non-2 branch
  and decrements particle `+0xC8`, not model `+0x6E`. The Type-0 branch of `0x1424779f0` is `0x142477aac` (weights /
  `0x1424783e0`, no counter change). Thus job 13's note “-1 on clip stop, called from 0x1424779f0 at 0x142477a71” is a
  misreading of that particle pause/resume branch; in readable code **no Type-0 clip end reaches the `+0x6E` decrement**.
- **Type-0 end path at EndTime:** when `raw >= EndTimeAbs` (`0x14247799e C5 F8 2F C8 72 A9`), state bit1 clear
  (`A8 02 75 A2`), and bit0 set (`A8 01 74 12`), the tick calls `0x142477c00(run, record+0x10, changedPtr, 0)`
  (`0x1424779af 45 33 C9; 0x1424779b2 48 8D 53 10; 0x1424779b6 4D 8B C7; 0x1424779b9 48 8B CE; 0x1424779bc E8 3F 02 00 00`)
  and then unlinks/frees the record. `0x142477c00` is only a 5-byte jump: `0x142477c00 E9 CB 17 5C 08` →
  **protected `0x14aa393d0`** (`>= 0x1478ed000`, body UNKNOWN). By the callers index, `0x14aa393d0` calls plain
  `0x142478080` at `0x14aa394bc` (`r3 = 0x142478080(arg1, arg2, u8(arg4))`); with arg4 = r9 = 0 from the tick this is the
  fade-out branch: it resolves ModelID/AnimationID (`0x1424780d9`), sets the old slot's weight record in `F+0x70` to
  `{own unchanged, from = current line share 0x142528230, to = 0, begin, end = begin + span}` (`0x142478381..3a7`) and
  writes expiry `[F+0x88][slot] = end`, then clears record slot `[state+0xc] = -1`; span = word `[run+0x32]` or 166 ms
  (`0x142478226`), cut to 0 ms in the two documented cases (`0x14247822d..245`). Full bytes/ranges are in
  ANNO117-OPTIMIZATION-MAP.md “Fade-out / stop 0x142478080”. A code scan of the whole 849-byte `0x142478080` finds **no
  read or write of `+0x6E`** and no call to `0x142478ad0`/`0x142478a80`.
- **Therefore:** the only readable `+0x6E` decrement helper has no readable Type-0 caller; the protected end dispatcher
  `0x14aa393d0` is the only place where a Type-0 clip-end decrement of `+0x6E` can be hiding (inline write or indirect
  call; no direct call to `0x142478ad0` is indexed from readable/protected code by `callers`/`refs`). Its body is
  UNKNOWN. Whether the counter goes 1 → 0 at `EndTimeAbs` (and thus whether a model is hidden between two clip windows
  or after the last one) is **UNKNOWN from readable exe code**; the plain tick + `0x142478080` leave the counter at 1.
  If the protected dispatcher does lower it there, the model is hidden in every gap and after the last clip (INFERRED
  from that likely purpose, the helper's kind-2 branch existing, and the user-visible behaviour that tools/goods must
  vanish between movements). A protected non-decrement is also consistent with everything readable.
  **Corrected 2026-12-28 (job 101, raw `code` in today's exe):** `0x14aa393d0` is readable today and DOES decrement: at `0x14aa393e4` it reads context kind `[rdx+0x18]`; for kind 2 (MODEL) `0x14aa39401..0b` loads `byte[node+0x6E]`, decrements if nonzero and stores it (`0x14aa39409 FE C8; 0x14aa3940b 88 41 6E`); for kind 1 (particle) `0x14aa39410..23` decrements `node+0xC8` and calls `0x1424c6470`; then type switch type 0 calls fade-out `0x142478080` at `0x14aa394bc`. So the model `+0x6E` counter is raised on each clip start (`0x142478a80`) and lowered at each event end by `0x14aa393d0`; a model between two clip windows has no clip counter contribution (whether another clip of another track keeps it >0 follows from the counter sum).

### 4. Before first, between, after, overlapping — exact readable status

| Moment | Readable proof | Result / label |
|---|---|---|
| Setup / object load | `0x1424ce130` walked per CFG config build (callers `0x1424ca0d0` at `0x1424ca226`, `0x1424cd9f0` at `0x1424cdb70`, recursive at `0x1424ce3ba`); bytes `0x1424ce316 0F B6 47 6E; 0x1424ce31A 84 C9; 0x1424ce322 C6 47 6E 00` (named by any sequence → 0), `0x1424ce328 3C FF; 0x1424ce32C C6 47 6E FF` (unnamed → 0xFF); draw test `0x1424b4110` at `0x1424b41db 80 7B 6E 00` → `seta r9b` → `0x142325120` rejects r9b==0 | Named model hidden before first clip **PROVEN** (counter 0 until a start); never-named model drawn (0xFF) **PROVEN** |
| Clip start | Type 0 record created at StartTime crossing; tick requires end > raw and bit0 clear; `0x142477cf0` → `0x14252b0d0` != -1 → `0x142478a80` increments `+0x6E` (`0x142478a98`) | Raises **PROVEN**; drawn while count > 0 |
| Clip EndTime | Tick branch `0x14247799e..9bc` → `0x142477c00` jmp protected `0x14aa393d0` → `0x142478080` fade-out; no readable `+0x6E` write | Lowering **UNKNOWN** (protected); if lowered → hidden, else stays drawn (count ≥ 1) |
| Between two clips | No clock/scheduler/tick/`0x142478080` code decrements `+0x6E`; next clip raises again via 0x142477cf0/0x142478a80 | Hidden **only if** protected end lowering happens; **UNKNOWN** by exe proof, **INFERRED** hidden in game |
| Adjacent/overlapping clips | Each start adds +1; old clip's fade runs on after EndTime; if a tick both ends old (if lowered → 0) and starts new (→1), only the list order matters; overlapping means count 2 before old end, at least 1 after | Drawn throughout if any clip counter > 0 (PROVEN arithmetic); no blink proven if end lowering exists and old record precedes new |
| After last clip | Same EndTime path; sequence end limit calls protected `0x14aa2f540(run,0)` and `0x14aa429a0(run)` (`0x142476f48..50`), run removed via protected `0x14aa2d250`; non-looped local time is clamped to `duration - 0.001` (`0x142476d44`), so an element ending exactly at duration never reaches the tick EndTime compare | Hidden only if protected lowering; otherwise counter stays ≥1 → **UNKNOWN**; sequence stop body UNKNOWN |
| Zero-length clip (`StartTime == EndTime`) | If a record exists, tick checks `EndTimeAbs <= raw` before start (`0x142477838`), so it takes the end path with bit0 clear and frees the record without calling `0x142477cf0`; whether the scheduler creates the record at all depends on protected acceptance `0x142477610` → `0x14aa34c70` | No increment/start in the readable tick; record creation **UNKNOWN** (protected) |

### 5. One shipped `.cfg` checked by name, times put in

- File: `data/base/graphics/celtic/infrastructure/water_canal/irrigation_system_01/irrigation_channel_short_05_duck.cfg`
  (extracted from the installed archives; 19,444 `.cfg` scanned). Sequence `<SequenceID>0</SequenceID>`, Speed 1,
  Looped 1, one TrackID 1 with three Type-0 elements on **ModelID 3**, and two ANIMATION entries:
  - AnimationID 0 = `data\base\graphics\roman\units\wildlife\swan\anim\swan_walk_01.rdm`, LoopCount 0, Scale 1.
  - AnimationID 1 = `data\base\graphics\roman\units\wildlife\swan\anim\swan_stand_01.rdm`, LoopCount 0, Scale 1.
  - Type-0 elements: `[0,666]` AnimationID 0; `[3000,3200]` AnimationID 1; `[7200,7400]` AnimationID 1.
  - Sequence length = max EndTime = 7400 ms (factory `0x1424d8740`, sound.md §6).
- Engine times put in (readable rule):
  - `t < 0`: setup has ModelID 3 named ⇒ `+0x6E = 0`, hidden (PROVEN).
  - `t = 0`: crossing StartTime 0 creates record; raw 0 < 666; `0x142477cf0` resolves ModelID 3, anim0 Scale 1,
    LoopCount 0 with sequence Looped=1 stays 0; `0x14252b0d0` slot; `0x142478a80` makes counter 0 → 1 at
    `0x142478a98` ⇒ drawn (PROVEN). The clip wraps on swan_walk_01's period until its **event** window ends.
  - `t = 666`: raw ≥ 666 takes tick end path → protected fade-out `0x142478080` (span word `[run+0x32]` = 0 → 166 ms;
    sequence Looped=1 so the non-looped cut-to-0 case does not apply; anim LoopCount=0 so the loop-count cut case does
    not apply): old slot fades to 0 over 166 ms and expiry `F+0x88 = 666+166`; record freed. Counter change UNKNOWN
    (if protected lowers it: 1 → 0 at 666 ⇒ hidden for 666..3000; if not: stays 1 ⇒ drawn).
  - `t = 3000`: record crosses StartTime 3000; Start 3000 < End 3200; `0x142477cf0` → `0x142478a80` adds 1 (0 → 1 or
    1 → 2) ⇒ drawn; `t = 3200` ends/fades as above; `t = 7200` starts again; at `t = 7400` local wraps (`fmod`) and the
    next loop's records start at `StartTime + 7400*loop` (7400, 10400, …), each starting a clip again and adding 1.
- Viewer today (`rust/app/src/figure.rs`, read-only): `Clipped::is_endless()` (lines 87–91) is
  `loops == 0 && start == 0.0` and ignores the sequence's `Looped` flag; `Moves::at` maps such a clip to
  `ends = INFINITY` when the sequence is looped and `Moves::is_on` (lines 123–133) passes `lasts = own.is_endless()` to
  `runs` (lines 115–118). At `t = 1000` ms on this file: `at(1000)` returns clip 0 `[0,666]` (`is_endless` true),
  `runs([0,666], lasts=true, now=1000)` returns true, so the viewer draws ModelID 3 in the whole 666..3000 ms gap (and
  freezes it on swan_walk_01) although the engine's readable tick ended the clip's event window at 666 ms. This is a
  viewer bug independent of the protected counter question: in the engine LoopCount 0 stays 0 only in a looped
  sequence, but the event EndTime still stops the clip and fades it. Between `[3000,3200]` and `[7200,7400]`, the
  viewer's `at` picks the last begun clip (start 3000, not endless), so `is_on` already returns false (hidden), showing
  the inconsistency.
- Shipped counts from the 19,444 extracted `.cfg`: 30,327 SEQUENCE configs (matches the 30,327 in
  animation-and-feedback.md); Type 0 = 31,938 elements, Type 1 = 950, Type 2 = 14,338, Type 3 = 2,977. Positive gaps
  between consecutive Type-0 windows of the same ModelID in one sequence: **17 clauses in 10 files** (duck file,
  `mud_bathing_elephant_01.cfg`, `harbor_repair_crane_animated_top.cfg` data+shared, `onager*.cfg` variants,
  `voada_crew_onager.cfg`, `kandis_crew_onager.cfg`, `thoth_festive_cart_rear_animated.cfg`). Type-0 clips with
  StartTime 0, Animation LoopCount 0 and a later clip on the same model: **51 clauses in 32 files** (includes the duck,
  onager variants, chariots, wildlife, ships, repair crane). The job's “21 .cfg files” is not reproduced by either
  simple gap/endless count over this extraction; the named duck file is in the gap set and shows the viewer fault
  clearly.

### 6. Viewer status / gaps

- `before first clip`: `figure.rs` `Moves::is_on` hides when `start > now` (it takes `at` fallback first clip and
  `runs` requires `start <= now`) — CLOSE/exact for finite starts; EXCEPT when the first clip is `start==0 && loops==0`
  the same `is_endless` branch keeps it drawn past its finite `end`.
- `at clip start`: `is_on` returns true while `now` in window — matches the readable +1/draw test; pose loop count 0
  wraps as engine (`within`), EXCEPT the visibility lasts past `end` as above.
- `between clips`: `is_on` hides the gap when the last begun clip has `start != 0` or `loops != 0`; when the last begun
  clip has `start == 0 && loops == 0`, `at` gives it `ends = INFINITY` (looped sequence) and `runs` gets `lasts=true`,
  so the gap up to the next clip's start is drawn wrongly (duck example 666..3000 ms). After a later finite clip ends,
  `at` picks that later clip and hides. The viewer therefore over-draws the first gap after a start-0/LoopCount-0 clip
  and may under-draw against an engine that keeps count ≥1 if the protected handler never decrements.
- `after last clip`: for a non-looped sequence `is_last` makes the last clip last (`runs` lasts=true) — holds last pose
  and drawn; for looped sequences at wrap it picks new loop's clip; engine exact after-last rule depends on protected
  end lowering UNKNOWN.
- `rests` (lines 480–491) handles whole-sequence absence of a clip for a named model; not changed.
- Missing in viewer: the exact engine counter rule at clip EndTime (cannot be built until protected `0x14aa393d0` is
  known or accepted as lower-at-EndTime); the current `is_endless` lasting-past-event-end is wrong against the readable
  event window (`0x142477838`/`0x142478080`) and should not depend on `LoopCount 0` for visibility past `end`.

### 7. Residual UNKNOWNs

- UNKNOWN (protected, >= 0x1478ed000): body of `0x14aa393d0` (called through `0x142477c00` at tick event end and from
  protected run-end `0x14aa2f540`): whether it decrements `[node+0x6E]` for Type-0 elements (inline or indirect call to
  `0x142478ad0` with context kind 2), and for Type-1/2 records what it does to `+0xC8`/condition mask. No direct call to
  `0x142478ad0` is indexed from it by `callers`/`refs`; its body was not read.
- UNKNOWN (protected): run-end stop `0x14aa2f540`, `0x14aa429a0`, run removal `0x14aa2d250` — whether they decrement
  model counters, reset them, or call `0x1424ce130`.
- UNKNOWN (protected `0x142477610` → `0x14aa34c70`): acceptance of zero-length / late events (whether records for
  StartTime==EndTime Type-0 clips are ever queued).
- UNKNOWN (protected `0x142527e20` → `0x14ac7f800`): clip-expiry body; it only has figure/slot, no scene-node pointer,
  so it is not the place to write `+0x6E` in plain code, but its callback freedom is not inspected.
- Viewer `is_endless` bug reproduces the “stays in picture between two movements” symptom for clips with
  `StartTime 0 && LoopCount 0` (32 shipped files / 51 clauses); exact gap rule in the game awaits the protected
  `0x14aa393d0` answer above.

## Job 79: where `MeshGraphStyle/AdditionalConfigs` puts its file (Anno 117, 2026-12-27, installed exe raw `code` + shipped files)

- **Property:** `MeshGraphStyle` is property number **384 (`0x180`)** — registrar `0x143ad9d00` at `0x143adcb7b..0x143adcb96` (382 `MeshGraphEdgeHealth`, 383 `MeshGraphEdgeHealthDummy`, 384 `MeshGraphStyle`, 385 `Unit`); runtime getter thunk `0x1429f8a50 -> 0x14c52fc60` (gets property 384; `0x14c52fc8b home_8 = 384`), called from ~100 sites.
- **(a) The reader and its fields.** Property reader **`0x1426f2540`** (registered at table `0x14564f7d0`; clone `0x1426f34f0` allocates `0x144f1cbf0(176)` at `0x1426f3505`, copy slot 2 `0x1426f22e0` copies vectors via `0x1427a9460` at `0x1426f2378`, clone copy at `0x1426f3596`): layout includes `+0x10` word `MeshGraphType` (enum `0x1427beb40`), `+0x14..+0x3c` `CrossingReplacements` 10 entries, **`+0x40/+0x48/+0x50` vector `AdditionalConfigs`, stride `0x28`** (`0x1426f2b8c..0x1426f2bb7`; default element from `0x14b1b2c50`, parse call `0x14b1b26f0`), `+0x58` `MaintenancePerUnitLength`, `+0x5c/+0x5d` bools, `+0x60..+0x84` `ConnectionTool`, `+0x88` `UpgradesTo`, `+0x8c..+0x95`, `+0x98/+0xa0/+0xa8` `PerSkinConfig` (stride `0x18`).
  Item reader **`0x14b1b26f0`** (522 B, also called from `0x1426f1de0`), item 0x28 B:
  - `+0x00` word **`AdditionalConfigType`** (`0x14563f228` len 20, `0x140402050` at `0x14b1b274b` -> mapped by `0x14b67af90` at `0x14b1b2771`; dataset `0x143a722b0` lists `Invalid`, `Gate`, `Count`, Gate = 1; `properties.xml` default container sets `AdditionalConfigType Gate`)
  - `+0x08` string **`ConfigFile`** (`0x14563f218` len 10; presence `0x14042c1b0` at `0x14b1b2793`, old freed `0x14072bba0` at `0x14b1b27a9`, read `0x14279fe40` at `0x14b1b27c5`)
  - `+0x10` string **`OptionalDiagonalConfigFile`** (`0x14563f258` len 26, `0x14279fe40` at `0x14b1b2822`)
  - `+0x18` float **`Position`** (`0x14543f830` len 8, `0x14042e8e0` at `0x14b1b2845`)
  - `+0x1c` float **`Length`** (`0x145552734` len 6, `0x14042e8e0` at `0x14b1b2868`)
  - `+0x20` byte **`UseForUnitPlacement`** (`0x14563f240` len 19, `0x140400350` at `0x14b1b288e`)
  - Only present tags overwrite defaults; the static default struct (`0x14b1b2c50` fallback, TLS template `0x1474b4000`, built at run time `0x144f1cbd8`) has literal Position/Length defaults not read (UNKNOWN). `0x141844080` is only script/property reflection for AdditionalConfigs (no runtime use).
- **(b) How Position and Length become the place and turn.** Runtime consumer **`0x142ef2500`** (identical copies `0x142f16400`, `0x142f2a3d0`, `0x142f38370`, `0x142f48430`; rebuild path `0x142488460 -> 0x14248a830 -> 0x14248cf00 -> 0x14248d460`): gets handler `0x140a9bcb0()`, looks up `i[arg3+0x10]` in `(r1+0x48).vt2(...)`, asset GUID `i[r2]`, resolves asset `0x14746f648.vt3`, style `r4 = 0x14c52fc60(asset)`; returns if no style or `q[r4+0x40] == q[r4+0x48]` (`0x142ef2581`/`0x142ef260e`). Per item (`v2`, stride 0x28): skip unless `arg1.vt41(arg1, arg3, w[v2])` is non-zero (`0x142ef2628`); path = `q[v2+0x08]` (`ConfigFile`), but if both coordinate pairs of `arg3` differ (`0x142ef2660 3B 07 cmp eax,[rdi] / je`, `0x142ef2664 8B 47 0C / 0x142ef2667 3B 47 04 cmp eax,[rdi+4] / je 0x142ef267d` = diagonal edge) and `q[v2+0x10]` (`OptionalDiagonalConfigFile`) is non-null and non-empty (`0x142ef266c mov rax,[rbx+10h] / test / je / 0x142ef2675 66 83 38 00 cmp word [rax],0 / 0x142ef2679 cmovne r8,rax`), the diagonal file is used; builds 16-byte descriptor at `&s_38`: `+0 = f[v2+0x1c] Length`, `+4 = f[v2+0x18] Position`, `+8 = 0`, `+0xc = r8` (from `0x1439026b0(0x143902580(0x142efb250()),1)`), calls **`0x142ef269a E8 D1 39 3E FF call 0x1422d6070`** (`t2, arg4, v4, &s_38, 1, arg2, v1`). `0x1422d6070`/direct `0x1422e2180`/`0x1422e2340` appends 0x30-byte record to visual entry list `entry+0x58/+0x60`: `+0` dword Length, `+4` dword Position, `+8` byte 0, `+0xc` dword r8, `+0x10` std::string path (0x20 B); dirty via `0x1424899a0` sets `entry+0xc9=1`.
  - **confirmed 2026-12-27** (checks, read again in the installed exe): the place on the line between the two ends (`0x14248d570..0x14248d5a2`, height too), the turn along that line less 90 degrees (`0x14248d4db..0x14248d534`), the diagonal file only when both coordinates of the two ends differ and it is not empty (`0x142ef2662..0x142ef2673`), `Length` not used for place or turn.
  - **2026-12-27, shipped files:** 9 assets have it, each with one item and `Position` 0.5: the gate stands in the middle between the two ends. The defaults of `Position` and `Length` are not needed for them (`Length` is only handed on).
  On rebuild **`0x14248d460(entry, record)`**: endpoints `A = q[entry]`, `B = q[entry+8]`, positions `A/B +0xb0` x, `+0xb4` y, `+0xb8` z; if `record[+8] != 0` endpoints swap (`0x14248d4a5 38 5A 08 cmp byte [rdx+8],bl / 0x14248d4a8 je 0x14248d4b2`, shipped producer stores 0 so A->B). **Place** linear by `Position` (`f[arg2+4]`): `P.x = (1-Pos)*A.x + Pos*B.x`, `P.y = (1-Pos)*A.y + Pos*B.y`, `P.z = (1-Pos)*A.z + Pos*B.z` (`0x14248d570..0x14248d5a2`, stored `s_d8/s_d4/s_d0`). **Turn:** `θ = atan2f(B.z - A.z, B.x - A.x)` (`0x14248d4db call 0x140526cd0`), normalize `[0,2π)` (`0x1463242b8` = `6.28318548`, `0x1451e0328 fmodf`), `φ = normalize(θ - π/2, 2π)` (`0x146323e10` = `1.57079637`), yaw quaternion `(x,y,z,w) = (0, sin(-φ/2), 0, cos(φ/2))` (axis Y; rotation about Y = `-φ ≡ π/2 - θ`), `+0x1c = 0.0078125f` (1/128), `+0x24 = 1.0f`. Spawn: loads config via `0x142557d40(..., path, layer i[entry+0xb0], ...)` (`LoadConfigData`) then `0x14255c2b0(v9, r7, &s_d8, ...)` (direct-cache path `0x14248d734..0x14248d79f` sets `+0xb8=s_d8`, `+0xd8=s_b8` etc.). **Length is not used for the transform:** copied raw from `record[+0]` into a 40-byte companion record (`+8`) allocated at `0x14248d80c` (`i[r9+8] = i[arg2]`, `0x14248d835`), which also gets `+0x10 = int(distance(A,B) * Position / 0.01)` (`0x14248d89a`), `+0x14 = 1.0f`, `+0x18 = i[entry+0xb0]`, `+0x1c = 27`, `+0x20 = 512`, `+0x24 = b[entry+0xd4]`, pushed to `entry+0x10` and paired at `entry+0x28`. So place and turn come from Position + endpoints; Length only tags the spawned object/companion.
- **(c) When it is left out.** Whole function returns if handler `0x140a9bcb0()` is null/-72, no resolved asset/style, `MeshGraphStyle` absent, or its AdditionalConfigs vector empty (`0x142ef253e..0x142ef2581`), or global `q[q:thread[88]+0x1c0]` is null (`0x142ef259f`). Per item: skipped when virtual predicate **`arg1.vt41(arg1, arg3, w[v2])`** returns 0 (`0x142ef2628`, `0x142f1653d`; implementation not traced — receives edge descriptor and AdditionalConfigType word, e.g. Gate=1). `OptionalDiagonalConfigFile` replaces `ConfigFile` only on diagonal edges (both start/end coordinate pairs differ) and only if non-null/non-empty; degenerate axis uses ConfigFile. Spawn-time skips in `0x14248d460`: `LoadConfigData` (`0x142557d40`) returns 0 (`0x14248d6e0`), `entry[t4+0x258] == 0` (`0x14248d6f7`), or layer index `i[entry+0xb0] >= (list_end-list_start)/720` (`0x14248d6c0`). Rebuild path `0x14248cf00` visits records only when entry `+0x58` vector is non-empty (`0x14248cf37`), else entry uses base visual `entry+0xd8` bits. Assets without `MeshGraphStyle/AdditionalConfigs` never enter the loop; the 7 Hedge assets omit `Length` (only the 2 MilitaryGate assets set it).
  - **2026-12-27:** what `vt41` asks stays UNKNOWN; all 9 have no type of their own, so `Gate` from the default. That it means "this edge is a gate" is INFERRED.
- **Shipped data:** `assets.xml` has **9 `AdditionalConfigs` elements** (7 Hedge, 2 MilitaryGate). **`gate_stone_empty`** is only a filename in asset **27888 "Military Roman Wall Stone Gate"** (MilitaryGate), `Values > Object > Variations > Item`, `Filename data/base/graphics/roman/infrastructure/walls/gate_stone_empty/gate_stone_empty.cfg` (2 occurrences, line 15957); same asset `Values > MeshGraphStyle > AdditionalConfigs > Item` (line 15979): `ConfigFile data/base/graphics/roman/infrastructure/walls/gate_stone/roman_gate.cfg`, `Position 0.5`, `Length 2`, `UseForUnitPlacement 1`. **Wood gate asset 54989 "Military Roman Wall Wood Gate"** (line 28478): `ConfigFile data/base/graphics/roman/infrastructure/walls/gate_wood/roman_gate_wood_01.cfg`, `Position 0.5`, `Length 2`, `UseForUnitPlacement 1`. Other 7 (Hedge): gate cfgs with `Position 0.5`, several with `OptionalDiagonalConfigFile` (e.g. asset 175179 `data/dlc03/graphics/egypt/buildings/ornaments/systems/wall_01/wall_gate_02.cfg` + `OptionalDiagonalConfigFile .../wall_gate.cfg`); none set `Length` (Length appears only twice in assets.xml, both gates, value 2). `properties.xml` default container (line 2808): `MeshGraphStyle.AdditionalConfigs.AdditionalConfigType Gate`; default values line 2822 `MeshGraphType Street`, `ConnectionTool...`.
- **UNKNOWN:** literal default Position/Length of `0x14b1b2c50`; implementation of virtual predicate `arg1.vt41` and why it refuses a type; direct-cache path details beyond cited bytes.

## Modules of a building (job 97, Anno 117, 2026-12-28)

confirmed 2026-12-28 by `checks`, read again in today's exe:
- (e) 0x143794ac0 picks the look of a placed object: look = list[v mod N] for the default skin, v taken without a sign (0x143794b42 to 0x143794b4a). Ours: `rust/files/src/layouts.rs`, which leaves
  a number past the end out where the game wraps it. Found again by `F7 F1` after `C1 F9 03`.
- 0x143603d90 gives the limit of the main modules: limit + bonus * limit / 100, whole numbers (0x14360401c); each bonus is cut to a whole number after its weight. Not used by us.
- 0x143604fb0 gives how far a module may stand from its building: `ModuleBuildRadius` + half the longer side of the largest module; 0 where the radius is 0. Not used by us. **confirmed 2026-12-28 (job 104, raw code):** the two extents of `q[model+0x80]` are int32 tile sizes (`0x14229e5f0` stores ceil of `.ifo` BoundingBoxes at `0x143397691`), so `ModuleBuildRadius` is in tiles and the formula is `R + max_g trunc(max(w_g,h_g)/2)`; see Job 104 (b) below.
- Not read again: the circle test after 0x143604e47, the reader's other fields, that no fields are laid by themselves, the turn of a stamp.

### Shipped data read today (2026-12-28, `data/base/config/export/assets.xml`, 46,557,274 B from `config.rda`)

- **45 assets carry a `<ModuleOwner>` property block** (a 46th `<ModuleOwner>` occurrence is only a UI category label inside asset ItemBalancing: `<Text>-6905356399352062233</Text><Icon>78034</Icon>` at line 208410, not a property):
  - **30 `Production Field`** (plant fields, pastures; 17 `PlantFarm`, 7 `AnimalFarm` + 1 `PlantFarm` Blue Lotus pasture 152107 + plant fields' details below), **13 `ProductionEmbankmentModuleOwner`**, **2 `Production Marsh Pasture`** (5847 Celtic Aurochs `AnimalFarm` limit 5; 5849 Celtic Reed `PlantFarm` limit 140, `ModuleBuildRadius 0`, `InheritedIndex 0` item).
  - **No `HardFarmsConfig` anywhere** in Anno 117 assets (tag absent from the file).
- **Field assets (plant farms):** every one has `<ModuleLimits><Main><Limit>N</Limit></ModuleLimits>` (60..180), `<ConstructionOptions><Item><ModuleGUID>M</ModuleGUID>` (1 or 2 GUIDs; several assets have 2 Items), `<FarmType>PlantFarm</FarmType>`, no `ModuleBuildRadius` tag (default 0). Examples: Roman Oats 2200 limit 80, module 2220; Roman Wheat 2693 limit 140, module 2732; Roman Grapes 2694 100/2743; Roman Hemp 31750 has **no `ModuleLimits` at all**, module 31751; Roman Celtic Herbs 31764 no `ModuleLimits`, module 31765; Greco Roman Wheat 152143 limit 140, modules 152146 + 154056; Greco Roman Oats 152151 limit 80, modules 152154 + 153555; Greco Roman Grapes 152141 limit 100, modules 152147 + 154039; Roman Sandarac Wood 8579 limit 120, module 8987; Celtic Barley 2799 limit 120, module 2803; Celtic Dye Plants 2800 limit 100, module 2804; Roman Flax 2669 limit 140, module 2682; Roman Lavender 2698 180/2744; Roman Olives 2699 160/2745; Roman Celtic Grapes 23723 100/23743; Roman Celtic Flax 5971 120/29537; Roman Celtic Wheat 5972 140/8425; Roman Celtic Hemp 31762 80/31763; Greco Roman Lavender 152152 180/152157+154040; Greco Roman Olives 152153 160/152158+154058; Greco Roman Pomegranate 152145 160/152150+154041; all `FarmType PlantFarm`.
- **Pastures (animal farms):** `<ModuleLimits><Main><Limit>3..5</Limit>`, one ModuleGUID, `<AdditionalModule>77954/77955/152268/153816</AdditionalModule>`, **`<ModuleBuildRadius>7` or `8`**, `<FarmType>AnimalFarm</FarmType>` mostly with `MaxProductivityBoostForBoostedModules`: Roman Sheep 2786 3 / radius 8 / module 2787 / additional 77954; Roman Pigs 2793 5 / 7 / 2788; Roman Horses 2794 5 / 7 / 2789; Roman Celtic Pigs 5974 5 / 7 / 8426 / additional 77955; Roman Celtic Horses 15514 5 / 7 / 15515; Celtic Sheep 5973 3 / 8 / 8168; Egyptian Camels 152012 3 / 8 / 152013 / additional 152268; Egyptian Blue Lotus 152107 5 / 8 / 152108 (PlantFarm!); Greco Roman Sheep 152256 3 / 8 / 152260 / 152268; Greco Roman Sanga Cows 152257 5 / 7 / 152261; Greco Roman Horses 152259 5 / 7 / 152262.
- **13 `ProductionEmbankmentModuleOwner` assets** (all `FarmType PlantFarm`, `ModuleBuildRadius 0`, `<AmountNonIrrigatedModulesRequiredForInfolayer>` and `<MissingIrrigationInfolayerIcon>` on the riverbank ones): Egyptian Barley 151993 limit 120, modules 151995 + 154068; Egyptian Flax 152142 120, 152148 + 154069; Egyptian Sesame 151994 100, 151996 + 154070; Riverbank Egyptian Reed 151997 100, 152002; Riverbank Egyptian Barley 155404 80, 155577; Riverbank Egyptian Flax 155405 80, 155578; Riverbank Egyptian Sesame 155406 70, 155579; Greco Roman Wheat 152143 140, 152146 + 154056; Greco Roman Hemp 152144 80, 152149 + 154057; Greco Roman Oats 152151 80, 152154 + 153555; Riverbank Greco Roman Oats 155409 60, 155413; Riverbank Greco Roman Hemp 155408 60, 155575; Riverbank Greco Roman Wheat 155407 100, 155576.

### (a) Reader of `ModuleOwner` in Anno 117 and what it stores (2026-12-28, raw `code`/`bytes` verified)

- **Block, vtable, property and accessors (PROVEN).** The `ModuleOwner` property value block is **0xA0 bytes** (`0x14270bb60 B9 A0 00 00 00` at `0x14270bb70`; `0x14270a8a0` frees 0xA0) with vtable **`0x14564d250`** (9 slots, bytes at `0x14564d250`: `0x14270a8a0` dtor slot 0, `0x14270ab00` reader slot 1, `0x140394bf0 ret` slot 2, `0x14270a910` copy/reset slot 3 at `0x14564d268`, `0x1403d4d70 mov al,1;ret` slot 4, `0x140392b10 xor al,al;ret` slots 5..7, `0x14270bb60` clone slot 8 at `0x14564d290`). Constructor **`0x14270a810`** stores owner at `+0x08` (`0x14270a81d 48 89 51 08 mov [rcx+8],rdx`) and vtable at `+0x00` (`0x14270a821 lea rax,[0x14564d250]`, `0x14270a828 mov [rcx],rax`), creates 5 int32 limit slots at `+0x10..+0x23` (zeroed) and zeroes the vector `+0x28..+0x38` and fields `+0x40..+0x9c`. **Property id = 346 (`0x15A`)**: lookup `0x14c4ec090` (`0x14c4ec0a3 B8 5A 01 00 00 mov eax,15Ah`, `0x14c4ec0af 66 41 89 43 08 mov [r11+8],ax`, `0x14c4ec0b8 call 0x142a91a10` property-map lookup) returns the block for a game object or 0; thunk `0x1429f5ad0` (`E9 BB 65 AF 09`) jumps to it. **Accessor `0x14fb77950`** (`CPropertyModuleOwner`): owner `q[arg1+8]` → `q[owner+0x20]` → `0x1429f5ad0` → block; if missing returns the static all-default block **`0x1474cd1c0`** (built once by `0x14270a810(0,0)` at `0x14fb779b6`, `lea rax,[0x1474cd1c0]` at `0x14fb7798c`, destructor `0x145328e40`), thunk `0x1436024c0`. Source/parent resolution `0x14270bac0(this)` follows `q[this+8]` owner → `owner+0x40` (and `+0x40` again if needed) → `0x14c4ec090`. **XML reader `0x14270ab00`** (4029 B, slot 1): `bool reader(block* r13, Parser*)`; starts with `0x14270ab37 FF 50 18 call [rax+18h]` (slot 3 copy/reset `0x14270a910`: copies all fields from the source block or zeroes defaults), keeps source `0x14270ab3d call 0x14270bac0`, reads all tags below, returns `al=1` (`0x14270b9f9 B0 01`). *What it does:* parses the `ModuleOwner` property of a 117 asset (or inherited block) into limits, buildable modules, FarmType and irrigation data used by field/module placement. *Viewer use:* `rust/files` 117 module reader (job 97); not built yet. *Finds it again:* vtable `0x14564d250` slot 1 (`0x14564d258`), property immediate `5A 01 00 00` in `0x14c4ec090`, tags below.
- **Field/tag table (offsets from block base; PROVEN):**
  - **`+0x10..+0x23` 5 × int32 `ModuleLimits[i]`** from `<ModuleLimits>` (presence `0x14270ab6c call 0x14042b7a0`; child `<Limit>` `0x14270ac1f call 0x140402180`) by slot name table **`0x145657040`** (5 qword pointers, 0..4): 0 `Main` (`0x145556d7c`) → `+0x10`; 1 `Connector` (`0x145654280`) → `+0x14`; 2 `AdditionalModule` (`0x1456401c8`) → `+0x18`; 3 `FertilizerModule` (`0x145654258`) → `+0x1c`; 4 `VillaModule` (`0x145654270`) → `+0x20`. Start value = source's same slot if source != 0 else guarded 0 (`0x1474b4954`); absent tag keeps it.
  - **`+0x28/+0x30/+0x38` `std::vector<uint32>` `ModuleGUID`** from `<ConstructionOptions>` (presence `0x14270ad01 call 0x14042c1b0`; if present end = begin clears): each child named `"Item"` (`0x14547bbdc`) or `"Item "` (`0x14563efd0`) — compare `0x14270add7 call 0x14045ec80` — appends one 4-byte GUID (grow `0x1427aa7e0` at `0x14270b0d1`; `ModuleGUID` int read `0x14270b0ff call 0x140402180` into the appended element). Optional `<VectorElement>` (`0x14563efc0`) with `<InheritedIndex>` (`0x14563ef58`, default `-1`): if index != -1, source != 0 and `index < (source.end - source.begin)/4` take `source[index]`, else 0; then present `ModuleGUID` overwrites.
  - **`+0x40` int32 `AdditionalModule`** (`0x14270b1aa call 0x140402180`; asset id, e.g. 77954/153816 in data); **`+0x44` u8 `AdditionalModuleMustBeMainBuildingAdjacent`** (`0x14270b1d3 call 0x140400350`); **`+0x45` u8 `AdjustModuleOrientationOnceSpecialModuleWasPlaced`** (`0x14270b1fc call 0x140400350`).
  - **`+0x48` int32 `FertilizerModuleData.Module`** and **`+0x4c` u8 `MustBeMainBuildingAdjacent`** via nested reader `0x14270a380` (`0x14270b250 call 0x14270a380`; tags `"Module"`, `"MustBeMainBuildingAdjacent"`; default 8 zero bytes `0x1474b4968` when no source).
  - **`+0x50` int32 `ModuleBuildRadius`** (`0x14270b2bb`); **`+0x54` u8 `AllowModulesInSameHarbor`** (`0x14270b2e4`); **`+0x58` int32 `AddModuleLimit`** (`0x14270b30d call 0x140402180`).
  - **`+0x5c` dword `IrrigationLevelsWorking`** and **`+0x60` dword `IrrigationLevelsBoosting`** (presence `0x14042c1b0`, string `0x140402050`, zeroed first, semicolon split, mapper `0x1427bb490` at `0x14270b613`/`0x14270b791`; bit store `0x14270b646 mov [rcx+r13+5Ch],eax` / `0x14270b7c4 mov [rcx+r13+60h],eax`): token names table `0x145658a00`: 0 `NoWater` (`0x145652948`), 1 `LowWater` (`0x145652928`), 2 `MediumWater` (`0x145652938`), 3 `HighWater` (`0x145652908`), 4 `FullWater` (`0x145652918`); `[NONE]`/`invalid`/unknown skipped; valid index 0..4 sets `bit = 1 << index` (single dword, mask 0..31); tag replaces whole mask.
  - **`+0x64` u8 `DestroyModulesDuringMoveAllowed`** (`0x14270b475`); **`+0x68` f32 `MaxProductivityBoostForBoostedModules`** (`0x14270b49b call 0x14042e8e0`); **`+0x6c` u16 `FarmType`** (string `0x14270b4de`, enum mapper `0x1427b60f0` at `0x14270b509`, store `0x14270b50e 66 41 89 45 6C mov [r13+6Ch],ax`; table `0x1456597f8`: 0 `NoFarm` `0x14564fb24`, 1 `PlantFarm` `0x14564fb00`, 2 `AnimalFarm` `0x14564fb10`; `[NONE]`/`invalid` → `0xFFFF`; unknown keeps prior/default; default 0); **`+0x70` int32 `AmountNonIrrigatedModulesRequiredForInfolayer`** (`0x14270b537`); **`+0x74` int32 `MissingIrrigationInfolayerIcon`** (`0x14270b560`); **`+0x78` u8 `UseSingleModuleUpgrading`** (`0x14270b589`).
  - **`+0x80..+0x9c` `BlueprintModuleOption`** via wrapper `0x14270a460` → reader `0x14b243df0` (`0x14270b8e4 call 0x14270a460`): `+0x80` int32 `ModuleButtonIcon`, `+0x88` 8-byte text handle `ModulePopupDescription` (`0x14279ff70`), `+0x90` 8-byte text handle `ModulePopupHeader`, `+0x98` int32 `ModuleButtonInfotip`, `+0x9c` u8 `ShowRemainingModuleCount`; default 0x20 zero bytes `0x1474b4978` when no source.
  - **Absent:** `ModulesRequiredForFullProductivity` does not exist in 117 (string not in exe, not in reader schema); no `HardFarmsConfig`. `ModuleLimits` has 5 slots only (not 16).
- **Formulas/rules in this reader:** (1) inheritance: block starts as source copy (`0x14270a910`); absent tag keeps inherited value, default zero when no source. (2) `ModuleLimits[i]` i=0..4 named by table `0x145657040[i]`, only present `Limit` overwrites. (3) `ModuleGUID` vector: if `<ConstructionOptions>` exists clear it; for each `Item`/`Item `: `guid = (InheritedIndex valid in [0,count) ? source[index] : 0)`, then overwrite by `ModuleGUID` if present; length = number of Items. (4) irrigation masks bit `i` if token equals name `i` (0..4). (5) `FarmType = index in {NoFarm,PlantFarm,AnimalFarm}`, `0xFFFF` for `[NONE]`/`invalid`, prior value for unknown, 0 absent.

### (c) `ProductionEmbankmentModuleOwner` (Anno 117; independent subagent, key bytes re-read raw)

- **No own property type, block or reader: same `ModuleOwner` property 346 (`0x15A`).** `ProductionEmbankmentModuleOwner` is only an XML template name (`about ProductionEmbankmentModuleOwner`: 13 assets by `Template`, template at `templates.xml` line 6613; exe: no string/text). The 13 assets use the ordinary `ModuleOwner` property block `0xA0` bytes, vtable `0x14564d250`, XML reader `0x14270ab00` (see (a)); registrar `0x143ad9d00` at `0x143adc6bb mov dword [rbp+47Ch],15Ah` + `0x143adc6cc` loads `0x14563bc60 "ModuleOwner"`. *Viewer:* one `ModuleOwner` reader for all 117 field assets; no separate embankment reader. *Finds again:* vtable `0x14564d250` slot 1 (`0x14564d258`), immediate `5A 01 00 00` with `0x142a91a10`, tag strings `0x145640088…`.
- **What the template adds is in the Building block:** `Building/TerrainType2 Embankment` and `ModuleOwner/ModuleBuildRadius 8` (templates.xml lines 6621/6745); the 13 assets override `ModuleBuildRadius` to 0 (about ModuleBuildRadius: kind ProductionEmbankmentModuleOwner 13× value 0), `FarmType PlantFarm`, limits 60–140 (data).
  - **`TerrainType2` → Building block bitmask `+0x48`** read by Building reader `0x142a78c40`: bit0 = 1 Water, bit1 = 2 Coast, **bit2 = 4 Embankment**, bit3 = 8 NormalLand, bit4 = 16 Marsh, bit5 = 32 MarshStatic (`i[arg1+(idx>>5)*4+0x48] |= 1<<(idx&31)` at `0x142a7943f`, semicolon split at `0x142a79333`; strings `TerrainType2` `0x14568ec88`). **`EmbankmentReplacement` → Building `+0x1B4` int asset GUID** (`0x142a7ac22 lea r8,[r12+1B4h]`, `0x142a7ac35 call 0x140402180`; string `0x14568e6c8`). *Viewer:* not used today; add to the 117 Building reader if embankment variants are shown. *Finds again:* strings and operand `[r12+1B4h]`.
  - Shipped pairing: `EmbankmentReplacement` is bidirectional: 151993↔155404, 152142↔155405, 151994↔155406, 152143↔155407, 152144↔155408, 152151↔155409; 12 of 13 carry it; **151997 "Production Riverbank Egyptian Reed" has none** (embankment-only); 6 of 13 carry own `TerrainType2`, other 7 inherit `Embankment` from template (which six override INFERRED: six non-riverbank assets to NormalLand).
- **The embankment rule in code (PROVEN):**
  - **Terrain flags for a placement ghost `0x1434f48e0`** (called from build-mode update `0x1434f70d0` at `0x1434f748a`, vtable `0x145716230`, named `0x14314bda0`): reads Building block `r10` `i[cfg+0x48]`: `b[arg1+0x498h]=v&1` Water; `b[+0x499h]=(v>>3)&1` NormalLand; `b[+0x49Ah]=(v>>4)&1` Marsh; `b[+0x49Bh]=(v>>5)&1` MarshStatic; `b[+0x49Dh]=(v>>2)&1` Embankment (`0x1434f5084 C1 E8 02`, `0x1434f5089 41 88 85 9D 04 00 00`). **If `i[cfg+0x1B4h] != 0`: sets `b[+0x49Dh] = 1` and `b[+0x499h] = 1`** (`0x1434f5090 83 BF B4 01 00 00 00 cmp [rdi+1B4h],0`, `0x1434f5099/50a1 C6 85 9D/99 04 00 00 01`): a replacement building accepts **both NormalLand and Embankment**. *Viewer:* not used (build mode); *finds again:* `cmp dword [rdi+1B4h],0` and two stores of 1.
  - **Terrain-region validity `0x1434f5c20`** (called twice by `0x1434f70d0`): for each enabled flag calls `0x1434f96a0`; NormalLand `+0x499h` region `+0x4A0` (0,1); Marsh `+0x49Ah` region `+0x610` (4,5); Water `+0x498h` region `+0x558` (2,3); MarshStatic `+0x49Bh` region `+0x610` (6,7); **Embankment `+0x49Dh` region `+0x838` args `(4,5)`** (`0x1434f5d65 80 BB 9D 04 00 00 00`, `0x1434f5d6e 48 8D 93 38 08 00 00 lea rdx,[rbx+838h]`, `0x1434f5d7a 41 B1 04 mov r9b,4`, `0x1434f5d7d C6 44 24 20 05 mov [rsp+20h],5`); first enabled terrain region that matches wins (valid), none → invalid. *Viewer:* not used; *finds again:* flag bytes `+0x499h/+0x49Dh`, `lea rdx,[rbx+838h]`, immediates 4/5.
  - **Placement error-mask check `0x1435010f0`** (called from `0x143502da0`/`0x143505080`): for object `arg3` Building cfg `r13` on terrain category 3: `emb = u8(0x14318a0c0(area, packedPos))` (`0x143501370 E8 4B 8D C8 FF call 0x14318a0c0`); reads `i[cfg+0x48]` (`0x143501381 41 8B 45 48`), tests `(>>2)&1` (`0x143501385 C1 E8 02`) and `(>>3)&1` (`0x143501396 C1 E8 03`): if Embankment bit 0 and `emb != 0` → `errorMask |= 0x20000` (`0x1435013b3 81 0B 00 00 02 00`); if Embankment bit 1 and NormalLand bit 0 and `emb == 0` → `errorMask |= 0x10000` (`0x1435013a1 81 0B 00 00 01 00`); bit 2 set and bit 3 set → allowed; no error otherwise for this test (`+0x1B4` not consulted here; how a replacement ghost avoids this raw check is UNKNOWN). *Viewer:* not used; *finds again:* immediates `10000h`/`20000h`, shifts `shr eax,2` / `shr eax,3` on `[r13+48h]`.
  - **Grid query `0x14318a0c0`** (318 B): grid at `arg1+0x48/+0x50/+0x58/+0x60`; walks up to 3 cells in packed direction; returns 1 if a cell byte `== 1` is found else 0. **INFERRED cell==1 is Embankment** (from use beside TerrainType2 bit 2). *Viewer:* not used; *finds again:* offsets `+50h/+58h/+60h`, `cmp byte,1`.
  - **Placement finalization `0x14351b640`** (called by CBuildModeObject slot `0x1434fc110` and `rdgs::CPipetteInfo::PlaceObjectsFinal 0x14351e8a0`): builds placement records; calls **`0x143526e70`** at `0x14351bc6c`; uses existing `ModuleOwner` registrations at `0x14351cc06/0x14351d2c8/0x14351d45c` only to filter/remove modules overlapped by the new placement (`0x143603540`); does not spawn field modules. *Viewer:* not used; *finds again:* call `0x143526e70` at `0x14351bc6c`, strings `rdgs::CPipetteInfo::PlaceObjectsFinal` `0x145742168`.
  - **Replacement rule `0x143526e70`:** for each building record (stride 0x60) in list: resolve object → `0x1429f5210` Building cfg (getter of property 339: `0x1429f5223 B8 53 01 00 00`); `repl = i[cfg+0x1B4h]` (`0x143526f4f call 0x1429f5210`, `0x143526f68 if i[r3+0x1b4]==0 skip`, `0x143526f73`); require `0x14301b5c0(obj, repl, 0) != 0` (availability check, exact conditions UNKNOWN); compute world cell from local `(A = f[r+0x48], B = f[r+4])`, placement origin `(Ox,Oz)`, yaw `φ` (`sin` `0x14076e2d0`, `cos` `0x14076e070`): `wx = cos(φ)·A - sin(φ)·B + Ox`, `wz = cos(φ)·B + sin(φ)·A + Oz`, packed `floor(wx),floor(wz) & 0x1FFFFFFF` with direction bits `0/0x20000000/0x40000000/0x60000000` by fraction compare (`0x143527050..0x143527074`); `emb = u8(0x14318a0c0(area, cell))` (`0x143527088`); `allowsEmb = (i[cfg+0x48] >> 2) & 1` (`0x143527088 t3 = (i[r3+0x48] >> 2) & 1`); **if `allowsEmb != emb`: `record.building_id := repl`** (`0x143527099 mov dword [record+0xC], esi`); resolves placed object `0x1437c4a40`, updates matching record in second list (`+0x5F8`, stride 0x60, compares GUID at record+0x20) and calls `0x1433814e0(obj,0,0x37FB0)` when `obj+0xB4` bit 3 set (`0x143527197`). Formula: replacement happens exactly when the cell’s embankment flag differs from the building’s own Embankment bit. *What it does:* swaps an embankment-capable field building asset after placement to its land or riverbank variant; *viewer:* not used; *finds again:* `8B B0 B4 01 00 00`, `call 0x14301b5c0`, `call 0x14318a0c0`, `cmp bl,al`, `mov [rdi-3Eh],esi`.
  - **Lua callbacks:** `0x1444b7eb0` `IsEmbankmentOnlyBuilding` returns `(b[cfg+0x48]&4)!=0 && i[cfg+0x1B4]==0 && (b[cfg+0x48]&8)==0` (string `0x1457c2740`); `0x1440ae1c0` `HasEmbankmentReplacement` (`i[cfg+0x1B4]!=0`, `0x1440ae1e5 83 B8 B4 01 00 00 00`); `0x1440ae200` `GetEmbankmentReplacement` returns `i[cfg+0x1B4]` (strings `0x1457b4558`/`0x1457b4578`). *Viewer:* not used.
  - **Other readers of `+0x1B4`:** `0x1433863d0`/`0x144105890` nearby-object query substitutes replacement GUID (purpose UNKNOWN); `0x1432f7540` skips embankment objects when collecting manager entries (purpose UNKNOWN); `0x14369dce0` cursor/nearby match accepts building ID or its EmbankmentReplacement ID (INFERRED selection grouping).
- **Module build radius helper `0x143604fb0`** (276 B): if `block == 0` or `i[block+0x50] == 0` → return 0 (`mov ebp,[rcx+50h]; test/je` at `0x143604fc1`); else `best = 0`; for each 4-byte GUID in `[block+0x28..block+0x30)` resolve model via `[0x1472e6630]`/`0x143794ac0`/`0x143391670`: `w = max_s32(low32(q[m+0x80]), high32(q[m+0x80]))` (`q[v13+0x80] >> 32` etc. at `0x14360506b..8f`), `c = trunc(w/2)` (`cdq; sub; sar 1`), `best = max(best, c)`; **return `i[block+0x50] + best`** (`0x1436050a8 lea eax,[r14+rbp]`). For the 13 embankment assets `ModuleBuildRadius = 0`, `0x142c77db0` is `return 0x143604fb0(block) == 0`; for animal pastures radius 7/8 + half model extent. Unit/meaning of the two halves of `q[m+0x80]` UNKNOWN. *Viewer:* radius stored raw in `rust/files/src/modules.rs`; this helper not used. *Finds again:* `cmp dword [rcx+50h]`, `cdq; sub; sar 1`, `lea eax,[r14+rbp]`.
- **Module circle test `0x143604d90`:** if `arg7 != 0`: equal-cell test `0x1436e3560(...) == 0x1436e3560(...)`; else `r4 = 0x14229f7f0(&s_28,&s_38)`, `cx = float((i[r4+8]+i[r4])/2)+0.5`, `cz = float((i[r4+0xC]+i[r4+4])/2)+0.5` (`0.5` at `0x146323af0`), `d2 = (f[arg1+4]-cz)^2 + (f[arg1]-cx)^2`, return `float(arg3*arg3) >= d2` (`arg3` = radius from `0x143604fb0`). *Viewer:* not used. **WRONG, 2026-12-28 (job 104):** the line above can be read as if `cx/cz` were the owner's rect centre; in raw today `r4` is the **candidate module's** footprint tile rect (pose = candidate pos + orientation + candidateModel+0x80, `0x143604e47..eb1`), the fixed point `arg1` is the **owner object position** `f[ownerObj+0x9c]`, `f[ownerObj+0xa4]` (`0x14f93417c/184`), and `float(R*R)` uses `int32(R*R)` (`0x143604eb4 imul ebx,ebx`); see Job 104 (b).
- **Limits/FarmType checks on the block:** getter `0x1436042a0` returns `i[block+0x10+4*type]` for type 1..4 else Main limit `0x143603d90(comp,0)` (slots table `0x145657040`: Main/Connector/AdditionalModule/FertilizerModule/VillaModule); `FarmType = w[block+0x6C]`, 1 PlantFarm (`0x143605f15 cmp word [rax+6Ch],1`), enum table `0x1456597f8` NoFarm 0 / PlantFarm 1 / AnimalFarm 2. Limits 60–140 are data only, no embankment-specific limit instruction. *Viewer:* `rust/files/src/modules.rs` reads limit and GUID vector directly.
- **Auto-lay of embankment fields: only the player places field modules; no auto-layout exists in 117.** Evidence: (1) no `HardFarmsConfig` in 117 exe/settings and no layout/pattern field in reader `0x14270ab00`; (2) field modules are player-drawn polygons: template `ModulePolygonField` has `Constructable > ConstructionMode Polygon` (templates.xml line 7935; `PolygonObject` line 14699), assets carry `Polygon/Path`; player path `rdgs::CBuildModeObject::PlaceObjects 0x143501570` (called from CBuildModeObject `0x1434fc3fe`) and `rdgs::CBuildModePolygon::AcceptPolygon 0x14350d070` (string `0x145741c18`, message `"Build Polygon"` `0x145741c08` at `0x14350d13a`; called from build-mode polygon input handlers `0x14350cce0`/`0x14350e2b0`); (3) building placement finalization (`0x1434fc110 -> 0x143501570 -> 0x14351b640`) changes only the EmbankmentReplacement swap in `0x143526e70`; `CPropertyModuleOwner::ChangeModuleRegistration 0x143602810` is called only from handlers on already-existing module objects (`0x143600110`, `0x143707900`, `0x143707ad0`, `0x143731850`, `0x143737d20`, `0x14fe68500`, `0x14fe6ca50`) when a module is placed/removed/operates — no caller loops `ModuleGUID` to spawn modules on owner placement; (4) `ModuleGUID` vector readers (`0x143603c60`, `0x143604120`, `0x143604200`, `0x143604b20`, `0x143604b70`, `0x143604c40`, `0x143605ef0`, `0x143606130`, `0x143604fb0`) are getters/UI/radius only, none creates an object (`AddPolygonSubtiles 0x1436050d0` counts polygon subtiles). *Viewer:* do not invent an auto-layout for 117 embankment fields. Full proof for all 117 field assets in (b).

### (e) Is `Variation` of a placed module its place in the asset's list of looks? (Anno 117, 2026-12-28; raw `code`/`bytes` verified)

- **Answer: YES for the default skin (skin slot `+0x94 == 0`): `Variation` is the 0-based index into the asset's `Object/Variations/Item/Filename` list, in XML order.** Stored as **signed int32 at `CGameObject+0x90`**, default 0 (omitted when 0 in the saved record); `+0x94` skin slot (0 default); `+0x98` separate `MicroVariation`.
- **Rule (default skin):** let `n = (q[Object_prop409+0x20] - q[Object_prop409+0x18]) / 8` = number of `Object/Variations/Item` entries (each 8-byte wide-string entry; `Object` property 409 getter `0x1429fa990`; reader `0x14272ec30` clears vector `+0x18..+0x20` at `0x14272ed1a` and appends each `Item/Filename` in XML order, `0x14272f0f1` reads `"Filename"` `0x14553e5d8`; `InheritedIndex` copies the inherited entry). Then:
  - `variation < 0` or `n == 0`: no look (`0x14339441f 0F 88 ... js`, empty-list `je` at `0x143794b35`); `0x143383f40` then falls back to test assets `1000014` `TestData_Prop` (`0xF424E`) or `1000101` `TestData_Simple` (`0xF42A5`) (`0x143384025..35`).
  - `0 <= variation < n`: `look = Variations[variation]` (`0x143794b42 3B C8 cmp ecx,eax`, `0x143794b44 77 12 ja`, `0x143794b58 lea rcx,[r8+rax*8]`).
  - `variation >= n`: **unsigned wrap `variation %u n`** (`0x143794b46..48 F7 F1 div eax,ecx`, remainder `lea rcx,[r8+rdx*8]`).
  - Non-default skin (`skin slot > 0`, only when asset has no `MeshGraphStyle`): indexes that skin's own look list strictly, no modulo (`0x143794c40 48 3B C2 cmp rax,rdx`, `0x143794c43 0F 86 ... jbe` → null if `count <=u variation`); the skin list at `Object+0x50..0x58`, per-skin property 418 via `0x14282c8e0`.
- **How the look is chosen:** `0x143383f40` (model rebuild of `CGameObject`; called by `Create 0x14337a010`, `SetVariation 0x143383a80`, `SetVariationAndDirection 0x143383bf0`, `SetSkin 0x143384050`, `ChangeGUID 0x143385370`) reads `r8d = i[obj+0x90]`, `edx = i[obj+0x94]`, `ecx = i[obj+8]` asset GUID (`0x143383ff9 44 8B 87 90 00 00 00`, `0x143384000 8B 97 94 00 00 00`, `0x143384006 8B 4F 08`), calls `0x143394410` (`0x143384009 E8 02 04 01 00`), which rejects negative skin/variation (`0x143394414..41f`) and calls `0x143794ac0`: it asks property 384 `MeshGraphStyle` (`0x1429f8a50`, if present forces skin slot 0 at `0x143794b0b`), then property 409 `Object`, reads the `Variations` vector and applies the rule above; `0x14042ff80` turns the 8-byte entry into `{wchar_t* ptr, UTF-16 length}`. *What it does:* picks the model of a placed object/module from its asset's look list by Variation; *viewer use:* `rust/files/src/modules.rs` / `layouts.rs::Layout::file` should index only `Object/Variations` (0-based, default skin), not `Polygon/Path` sorted pieces; negative → no look, modulo for out-of-range (exe) vs `Vec::get` None (viewer INFERRED risk); *finds it again:* bytes `44 8B 87 90 00 00 00`, `E8 02 04 01 00`, `3B C8 77 12`, `F7 F1`, `0x143794b58`.
- **Where Variation comes from / writes:**
  - **Creation `CGameObject::Create 0x14337a010`:** initializes `+0x90/+0x94 = 0` (`0x14337a07f mov qword [rcx+90h],r8`); copies placement key: `i[+0x94] = key[0]` (`0x14337a13d 41 89 85 94 00 00 00`), `i[+0x90] = key[1]` (`0x14337a147 41 89 85 90 00 00 00`). Factory `0x14e35edf0` (thunk `0x14306c600 E9 EB 27 2F 0B`) copies the 16-byte placement key and calls Create — no randomization/normalization. Placement key layout: `+0` skin slot dword, `+4` Variation dword, `+8` int, `+0xc` byte flag; build-mode planned record: `+0xc` asset GUID, `+0x10` skin slot, `+0x14` Variation.
  - **Save/load serializer `0x14337c220`** (table `0x1457254f8`): reads/writes `Variation` int32 default 0 via generic `0x1403f7790` (`0x14337c29b C7 44 24 60 DE 7A CC 5F mov dword [rsp+60h],5FCC7ADEh` hash, `0x14337c2ce 45 33 C9 xor r9d,r9d` default, `0x14337c2d1 4C 8D 83 90 00 00 00 lea r8,[rbx+90h]`; save writes only if `value != default`, `0x1403f7812 41 3B 30`; missing on load → 0). Unknown `SkinGuid` clears both `+0x90/+0x94` (`0x14337c3d0 mov qword [rbx+90h],r12`). After load table slot `0x14337d110` calls `0x14337d14a E8 31 69 00 00` → `SetVariation(obj, i[+0x90], 1)`.
  - **`SetVariation 0x143383a80`:** stores raw `arg2` into `+0x90` (`0x143383b33 89 AF 90 00 00 00`), rebuilds model via `0x143383f40` (`0x143383b3c E8 FF 03 00 00`); no bounds check; skips if equal and not forced. **`SetVariationAndDirection 0x143383bf0`:** writes `+0x90` and direction `+0xa8`.
  - **Player/build placement:** `0x14351b640` copies planned record `+0x10/+0x14` to placement key (`0x14351bea4/beae`) and calls factory `0x14306c600` (`0x14351befd E8 FE 06 B5 FF`); existing object updated with `SetVariation` (`0x14351be83`). `0x143505b00` copies a planned-tile record's `+8` Variation into the placement record `+4` (`0x143505be3 8B 41 08`, `0x143505bee 89 42 04`) and updates preview via `SetVariation` (`0x143505ffc E8 7F DA E7 FF`); what fills that tile vector is job 97(b). No farm-specific writer of `+0x90` was found in the CGameObject code region; every field/module object enters via `Create` with the record's Variation or `SetVariation`/`ChangeGUID`.
  - **Other setters:** `SetSkin 0x143384050` stores skin slot `+0x94` and does unsigned `Variation %u N` (`0x1433841dc`, `0x1433841ec F7 F5`); `ChangeGUID 0x143385370` (asset change) can pick random `0..N-1` via `0x1482f3710` or signed `idiv` remainder (`0x143385972 F7 FE idiv eax,esi`) when no neighbor-influenced building; `0x143706710` chooser only for buildings with `InfluencedByNeighbors` (8 shipped assets); message handlers `0x14f9b4150` (`0x14f9b427b` ChangeGUID, `0x14f9b42a9` BuildMove `0x143382370` → `SetVariation` at `0x1433826a7`), `0x144103b00`, `0x144105590`; sequence action `CActionSetObjectVariation` reader `0x144041a50` reads `NewVariation` `0x14568c298` into `+0x48`, `OnExecute 0x144041bd0` logs and builds operation `0x143ffce60`/dispatches `0x14320cbc0` (final setter UNKNOWN); component `0x143616530` calls `SetVariation` at `0x1436165a6`.
- **Shipped data:** `ModulePolygonField` 33 assets (`about ModulePolygonField`, template line 7922; `Polygon/Path` separate), `ModuleField` 7 assets (`about ModuleField`, template line 7546). Asset 2220 "Module Field Roman Oats" is `ModulePolygonField`, referenced by 2200 via `ModuleOwner/ConstructionOptions/ModuleGUID 2220`; asset 2787 "Module Pasture Roman Wool" is `ModuleField` (2786). `TestData_Prop` 1000014, `TestData_Simple` 1000101 are the fallback models. Per-asset `Object/Variations` count for field modules not counted today (UNKNOWN).
- **Viewer consequence (INFERRED from exe rule):** `Polygon/Path` folder pieces are not indexed by `Variation` anywhere found in the exe; for assets whose `Object/Variations` is empty the exe gives no look/fallback test model (polygon rendering is separate polygon code). `layouts.rs::small` reads Variation as u32; exe is signed int32 with negative rejected and out-of-range wrapped modulo for default skin.

### (b) Does Anno 117 lay field modules by itself? NO — only the player places them (PROVEN; independent subagent, key bytes re-read raw)

- **Answer: Anno 117 has no auto-layout of field modules around or on a placed `ModuleOwner` building.** Placing the main building creates exactly one object and zero modules; only the player places modules (drag a polygon for plant-field modules; single-tile placement for pasture/dry modules). No `HardFarmsConfig` exists in 117 and the `ModuleOwner` reader `0x14270ab00` has no layout/pattern field; `FarmType` is not used for layout (only irrigation/infolayer/game-turn rule). The only automatic parts: polygon field manager counts field subtiles inside a **player-drawn polygon** and books them on the owner via `AddPolygonSubtiles` (limited by `ModuleLimits/Main/Limit`); a radius/same-harbour check using `ModuleBuildRadius` + half the module model extent; an automatic yaw (turn) rule for registered `Main` module objects of a `PlantFarm` owner.
- **Proof (a) building placement creates one object, never modules:**
  - **`CBuildModeManager::BuildGameObject 0x143150c30`** (vtable `0x14570bda8`, `BuildModeManager.cpp`): given one asset id, checks target owner at cursor tile (`0x143176430(island,tile,33)` → `vt2(346)`), checks quota (`0x143151335 E8 26 29 4B 00 call 0x143603c60`; `<=0` logs `"module limit reached"` `0x14570bc90` at `0x143151360 E8 0B 32 CF FF call 0x142e44570` and aborts), then creates **one** object via `0x14e92ad90` (`0x14315175f E8 0C 5D 02 00 call 0x143177470` → `0x14e92ad90`), fires `ObjectBuiltEvent` (`0x14570bd20` at `0x143151b16`), registers special-module flags (`0x143604330`/`0x143604390`). No loop over `ModuleGUID`, no other create call. *What it does:* builds one building ghost/object and enforces the module quota; *viewer:* proves a fresh 117 farm has zero modules; *finds it again:* string `rdgs::CBuildModeManager::BuildGameObject`/`BuildModeManager.cpp`, single call `0x14315175f`, string `"module limit reached"`, call `0x143603c60`.
  - **`ObjectBuiltEvent` `0x14570bd20`** only other users `0x143641620` `CPropertyRecruitment::OnConstructionFinished` and `0x143fe8e90` `CActionSpawnObjects::OnExecute` (quest spawn), neither module code.
  - **`CPropertyModuleOwner::ChangeModuleRegistration 0x143602810`** (vtable `0x145746718`, `PropertyModuleOwner.cpp`): called only from handlers on already-existing module objects (`0x143600110`, `0x143707900`, `0x143707ad0`, `0x143731850`, `0x143737d20`, `0x14fe68500`, `0x14fe6ca50`; event codes 0..7); updates counters (`+0x50` count, `+0x70/+0x74/+0x78` quarter counters per category), inserts/removes module reference in vector `+0x10..+0x18` (`0x143602a33..0x143602a83`), raises `ModuleAddedEvent`/`ModuleRemovedEvent`; creates no objects. **`0x143602550` owner recount** (only caller `0x143058150`) zeroes `+0x50/+0x70..+0xa8` and counts only existing module objects from vector `+0x10..+0x18` (`0x143176430(...,33)`): runtime module list starts empty.
  - **`CBuildModeObject::PlaceObjects 0x143501570`** (vtable `0x145741c98`, message `0x145741c88` "Place Objects"): player ghost placement (`0x1434fc110` calls at `0x1434fc3fe`); computes remaining quota `0x143603c60(...)/4` (`0x143501943`), no auto-fill. *What it does:* places the player's chosen object; *viewer:* only player placement path.
- **Proof (b) player-driven polygon fields (plant fields, e.g. Roman Oats 2200 / module 2220):**
  - **`CBuildModePolygon::AcceptPolygon 0x14350d070`** (2648 B, vtable table data, strings `rdgs::CBuildModePolygon::AcceptPolygon` `0x145741c18`, message `"Build Polygon"` `0x145741c08` at `0x14350d13a`): player drag handler for `ConstructionMode Polygon` assets (`ModulePolygonField`, e.g. 2220 "Module Field Roman Oats"); resolves module asset, finds owner building at cursor/start tile, checks quota `0x14350d740 E8 1B 65 0F 00 call 0x143603c60` (0 ⇒ reject), calls polygon field manager `0x1430708c0` (`0x14350d3dc E8 DF 34 B6 FF call 0x1430708c0`); called only by build-mode input handlers `0x14350cce0`/`0x14350e2b0`. *What it does:* turns the player's dragged polygon into field subtiles; *viewer:* do not auto-fill; *finds it again:* these strings and call sites.
  - **Polygon field manager `0x143070960`** (via `0x1430708c0`): turns the player polygon into field subtiles for the module asset and adds them via `0x14307117b call 0x1436050d0`; also called in preview mode from `0x14351b640`/`0x14351f430`.
  - **`CPropertyModuleOwner::AddPolygonSubtiles 0x1436050d0`** (914 B, log `"add {} polygon module subtiles {}"` `0x145746660`, `PropertyModuleOwner.cpp` line 2351): adds `count` subtiles to limit-category counters: if flag (`arg4`)≠0 → `+0x78 += count`; else if module data word `+0x10 == 2` → `+0x74 += count`; else `+0x70 += count`; then updates infolayer. *Viewer:* counts only; *finds it again:* log string, stores `+0x70/+0x74/+0x78`, call from polygon manager.
- **Quota / radius / turn rules (formulas from instructions):**
  - **`0x143603c60` remaining module quota (quarter-modules):** owner block via `0x14c4ec090` (`0x143603c9b`); module id must be in `ModuleGUID` vector (`0x143603cc6..cdb`, canonicalised via `0x143301e80`) or equal `AdditionalModule +0x40` / `FertilizerModuleData.Module +0x48` (`0x143603ce5/cea`), else 0; `L = i[block+0x10+4*cat]` for category `cat` 1..4 (`0x1436042a0`), or Main limit `0x143603d90(comp,0)` for cat 0/other; if flag arg3≠0 and cat=Main: `L += min(i[block+0x58] AddModuleLimit, i[asset 142880 "Config Build Mode"+0x38])` (`0x143604440`); if `L == 0` return `0x7fffffff`; else `left = max(0, 4*L − (c70 + c74 + c78))` where counters are `+0x70 + cat*12`, `+0x74 + cat*12`, `+0x78 + cat*12`; whole modules = `left/4`.
  - **Effective Main limit `0x143603d90`:** `L0 = i[block+0x10]`; if arg2≠0 return `L0`; else `bonus = Σ int(float(i[entry+0x10]) * f[entry+8])` (owner via property 905 or participant buff list `0x14340df10`/`0x142cf7b10`); return `L0 + L0*bonus/100` integer (`0x14360401c`).
  - **Build radius `0x143604fb0`:** if `block==0` or `i[block+0x50]==0` return 0; else `R = i[block+0x50] ModuleBuildRadius`; for each GUID in `ModuleGUID` resolve model (`0x143794ac0`/`0x143391670`) → `half = max_s32(low32(q[m+0x80]), high32(q[m+0x80])) / 2` (integer); return `R + max(half)`. *Viewer:* radius stored raw in files; formula useful if placement UI is built. **confirmed 2026-12-28 (job 104, raw code):** extents are int32 tile sizes; `R_eff` formula exact; see Job 104 (b).
  - **Radius / harbour test `0x143604d90`:** if `arg7` (`AllowModulesInSameHarbor` `block+0x54`) ≠ 0 → equal-cell/harbour id test via `0x1436e3560`; else `r4 = 0x14229f7f0(candidate pos, tile handle)`, `cx = float((i[r4+8]+i[r4])/2)+0.5`, `cz = float((i[r4+0xC]+i[r4+4])/2)+0.5` (`0.5` at `0x146323af0`), `d2 = (x−cx)² + (z−cz)²`, return `R*R >= d2`. Called from ghost validation `0x143507d20`/`0x143603540`, wrapper `0x14350a810`←`0x14f934120`. **confirmed 2026-12-28 (job 104, raw code):** `r4` is the candidate module's footprint tile rect (from candidate model+0x80 and candidate pose); `(x,z)` = owner object position `f[+0x9c],f[+0xa4]`; `R` = `R_eff`; harbour branch compares raw tile ids of owner and candidate positions; see Job 104 (b).
  - **Auto-turn for Main modules of a PlantFarm owner `0x143600860`** (called from `0x143600340`; helpers `0x143600da0`, `0x143600e70`): `0x143600e70` scans owner's existing Main modules (module-data word `+0x14 == 0`), collects axis class (`0x143600da0`: 1 = 0/π, 2 = π/2/3π/2, 0 = other) and bounding extents; `0x143600860` compares new module yaw class with chosen axis `t6` (1 or 2): if differs, sets `f[obj+0xa8]` to a random one of the two opposite angles of that axis: `t6==1 → 0 or π`, else `π/2 or 3π/2`, chosen by top bit of `0x1482fa620(q[0x142d09730()+0x48])` (`0x143600a1e call 0x140458ba0`; store `0x143600a70 C5 FA 11 B0 A8 00 00 00 vmovss [rax+0A8h],xmm6`), then `0x14f1c9ef0`. When `AdjustModuleOrientationOnceSpecialModuleWasPlaced` (`block+0x45`) is set (or a special category 2/3 module registered), loop `0x143600a90` re-turns existing Main modules off that axis the same way. Exact `home_20`/`s_108` gating from `0x143600e70` partially UNKNOWN/INFERRED. *What it does:* random opposite-axis turn for Main modules only; *viewer:* not a layout rule; *finds it again:* `cmp word [rax+6Ch],1`, RNG `0x142d09730`, store at `0x143600a70`.
  - **`0x143604330`/`0x143604390`:** boolean checks whether runtime component has live `AdditionalModule` record (`+0x28`) / `FertilizerModuleData` record (`+0x38`) whose object flag `+0xb4 & 1` set; used by `0x143150c30`, `0x143600340`, `0x143600860`.
  - **`0x143605ef0`/`0x143605f60`/`0x1436000d0`:** `FarmType == 1` PlantFarm gate for irrigation/watered state (island water/field registry `0x142cf8910`/`0x1435f2220`); no placement/layout role.
- **Specific assets:** Roman Oats 2200 (limit 80, module 2220 `ModulePolygonField`): no auto-layout; player places 2200 once (`0x143150c30`); fields by player polygon of module 2220 (`ConstructionMode Polygon`), quota `4*80 = 320` quarter-subtiles; `ModuleBuildRadius = 0` ⇒ radius test skipped (`0x143604fb0` returns 0; `0x14f934120` returns true unless `AllowModulesInSameHarbor`); `FarmType PlantFarm` only enters irrigation/infolayer/growth code. Animal pastures (Roman Sheep 2786 limit 3, radius 8, module 2787 `ModuleField`): no auto-layout; each pasture module placed individually by player; quota `4*3 = 12`; `R = 8 + max(floor(max(w,h)/2))` over module 2787 model; candidate needs `dx²+dz² ≤ R²` around owner tile-rect centre (or harbour test). Embankment assets: same property block/reader/path, no auto-layout, player polygon (see (c)).
- **Viewer consequence:** do not invent an auto-layout for 117; to draw a shipped farm use the saved module list (`ModuleOwner/BinArray` per `layouts.rs`; data lead); a freshly placed building alone has zero modules.

### Job 104 (a) Slanted grid: BuildModePlacement flags and the AQ snap (Anno 117, 2026-12-28, raw `code`/`bytes`/`run` verified)

confirmed 2026-12-28 by `checks`, read again in today's exe: the size in steps of 0.707106769, each side rounded to the nearest whole
number (0x14229e170); the choice between the two alignments by the smaller squared distance to a whole step (0x1422a0c30); the
rectangle in steps, and that of a straight piece (0x14229fee0). NOT read again: the flags of `BuildModePlacement` with their states,
and the test of the two classes (0x14352af20 seen only at its start).
confirmed 2026-12-28 by `files`, read again in today's exe: the reader of the three tags (0x142a77e10), the turning of the ghost (0x1434fd26a to 0x1434fd2f6), the state (0x14353045a to 0x143530491), the size, the scaled corner and the choice of the nearer grid (0x14229e170, 0x14229e310, 0x1422a0c30), the rectangle (0x14229fee0). Used in `rust/files/src/placement.rs` (`Placement::slanted`, `Slanted::may_be`): what a piece takes of the slanted grid.

WRONG, 2026-12-28, the parity check: this section says that only `AllowAQ00` asks for a corner whose two numbers differ in parity. It is the other way round. 0x14352b0bd sets eax to 1 when the sum is odd, and 0x14352b0dc `test eax,eax`, 0x14352b0de `sete dl` turns it round: dl is 1 when the sum is EVEN. State 1 (`AllowAQ00` alone) asks for dl = 1 (0x14352b0f5, 0x14352b0f7): an even sum, a corner on a crossing of the tiles. State 2 (`AllowAQ10` alone) asks for an odd one: the middle of a tile. So the names say it too: 0 + 0 is even, 1 + 0 is odd.

WRONG, 2026-12-28, the rounding in 0x14229e170: it is half away from zero, the sign being put back by 0x14229e1da and 0x14229e1de, and not towards +infinity. For the size of a piece, which is above 0, both give the same.

In short: corner = place + (m x0 - n z0, m x0 + n z0), x0 and z0 being the least corner of the piece turned by its quarters, m and n = 0.5 round(n tiles / 0.707106769) / n tiles. It goes to the nearest whole tile, or to the nearest whole tile + 0.5 if that is as near or nearer; then a = x + z, b = z - x. The whole numbers from 0x14a171ec0 are added before the rounding and taken off after it, so they change nothing here; that function itself was not read again.

and the test of the two classes (0x14352af20 seen only at its start).

**Answer in short.** `BuildModePlacement` has three booleans: `AllowXZ` -> Building block `+0x174`, `AllowAQ00` -> `+0x175`, `AllowAQ10` -> `+0x176` (defaults 1; 11 harbor assets set `AllowAQ00 0` and `AllowAQ10 0`). `AllowXZ=0` forbids straight XZ directions 0,2,4,6 (ghost turns even -> odd, -45 deg); `AllowAQ00` and `AllowAQ10` control the two parity classes of the **slanted (AQ) grid**: both 1 permits every 45-deg direction and skips the parity test, only `AllowAQ00` permits the class where the chosen AQ corner has opposite-parity coordinates, only `AllowAQ10` the other class, both 0 forbids slanted directions (ghost turns odd -> even) and skips parity. The slanted grid has step `0.707106769` = 1/sqrt(2) world units (1 tile = 1.0), origin 0, and whole steps rounded half away from zero; a piece's footprint extent and anchor offset are snapped by that same step/rounding and rotated by quarter `q=(dir-1)/2`, then converted to the AQ integer rectangle `{a0,b0,a1,b1}`. Straight directions use the ordinary tile floor/ceil rectangle, then convert it to the same AQ coordinates. *Our code:* not used yet (`rust/files/src/footprints.rs` not written; grep finds no AllowAQ/0.707 in placement code); `docs/anno117/engine/ANNO117-ENGINE-MAP.md` lines 773-778 **confirmed 2026-12-28 (job 104)** for the reader and ghost-direction behaviour.

**Flags: reader and what they switch.**
- **Reader:** `0x142a77e10` (inside Building reader `0x142a78770`/`0x142a78c40`, call at `0x142a7a546`) reads `AllowXZ`/`AllowAQ00`/`AllowAQ10` (`0x14568eac8`/`0x14568eab8`/`0x14568eae8`) with bool helper `0x140400350` into block `+0/+1/+2` (`0x142a77e43` call, `0x142a77e58 lea r8,[rbx+1]`, `0x142a77e6c` call, `0x142a77e81 lea r8,[rbx+2]`, `0x142a77e95` call). The Building reader copies the inherited/default `BuildModePlacement` bytes to `+0x174/+0x175/+0x176` (`0x142a7a4e1 lea rax,[r13+174h]; 0x142a7a4f2 mov [r12+174h],cl; 0x142a7a4fe mov [r12+175h],cl; 0x142a7a50a mov [r12+176h],al`; default block `0x142a77eb0`, tag `"BuildModePlacement"` `0x14568ea28` at `0x142a7a512`). *What it does:* parses which build orientations a building allows. *Viewer:* files footprint/orientation rules; *finds it again:* string addresses above and bytes `41 88 8C 24 75 01 00 00` at `0x142a7a4fe`, `41 80 BF 74/75/76 01 00 00 00` at `0x1434fd26a/2ad/2b7`.
- **Ghost direction `0x1434fd070` (step 7, called from `0x1434fce80` and ghost update `0x143501570`):** after `0x14350c300` and `0x142266620(f[obj+0xa8])` derive the 8-way direction `b[obj+0x28]` (0..7, 8 keep; table `0,pi/4,pi/2,3pi/4,pi,5pi/4,3pi/2,7pi/4` at `0x143503290`). If `b[cfg+0x174]==0` (AllowXZ off), the parity table `[0,1,0,1,0,1,0,1,0]` built at `0x1434fd274..283` (`c7 45 e0 00 01 00 01; c7 45 e4 00 01 00 01; c6 45 e8 00`) is indexed by dir; for **even** dirs (entry 0), dir is replaced by table `[7,0,1,2,3,4,5,6,8]` built at `0x1434fd292..2a0` (`07 00 01 02 03 04 05 06 08`), i.e. `dir = (dir-1) mod 8` (straight -> slanted -45 deg). Then if `b[cfg+0x175]==0` (`0x1434fd2aa cmp byte [r15+175h],0; jne skip`) **and** `b[cfg+0x176]==0` (`0x1434fd2b7 cmp byte [r15+176h],0; jne skip`), for **odd** dirs (parity entry 1) the same -1 table is applied (`0x1434fd2dd..2f6`), slanted -> straight. Result copied to `+0x29` (`0x1434fd2ff`). *What it does:* restricts the build ghost to the orientations the building allows. *Viewer:* build-mode orientation; *finds it again:* `80 BF 74 01 00 00 00` / `80 BF 75 01 00 00 00` / `80 BF 76 01 00 00 00`.
- **Slanted parity state `0x143530240` (placement-record init, called from `BuildGameObject 0x143150c30` at `0x143150f7a`):** maps the two AQ bytes to `i[placement+0x48]` (`0x14353045a movzx ecx,[rbp+176h]; 0x143530466 cmp [rbp+175h],r14b; 0x143530474 mov eax,r14d (0); 0x143530479 sete al; 0x14353047c mov [rbx+48h],eax` when AQ00!=0; else `0x143530481 test cl,cl; 0x143530483 mov eax,5; 0x143530488 cmovne eax,r12d (2); 0x143530491 mov [rbx+48h],eax`): AQ00=1,AQ10=0 -> **state 1**; AQ00=1,AQ10=1 -> **state 0**; AQ00=0,AQ10=1 -> **state 2**; AQ00=0,AQ10=0 -> **state 5**. *What it does:* records which AQ parity class is allowed. *Viewer:* not used; *finds it again:* `0F B6 8D 76 01 00 00` at `0x14353045a`, `C7`/`89 43 48` at `0x14353047c/491`.
- **Parity check `0x14352af20`:** when state is 1 or 2 (AQ00-only / AQ10-only), it builds the pose `0x1433a02b0(q[q[arg1]+8], pose, arg2, dir)` (`0x14352b059`) and calls `0x14229fee0(pose, rect)` (`0x14352b069`); selects the AQ corner by dir: dir 1 -> `(out0,out1)`, dir 3 -> `(out2,out1)`, dir 5 -> `(out2,out3)`, dir 7 -> `(out0,out3)` (`0x14352b07d..ad`), computes `v10 = ((v7-v8)&1)!=0 && ((v8+v7)&1)!=0` (corner AQ coordinates have opposite parity; raw `0x14352b0b4 test dl,1; 0x14352b0b9 test al,1`); state 1 (or 3) requires `v10==1`, state 2 (or 4) requires `v10==0` (`0x14352b0e7..f9`, fail jumps `0x14352b61e`). States 3/4 (not produced by `0x143530240`; origin UNKNOWN) call `0x1422a0c30(pose)` (`0x14352b0cb/0x14352b0d7`). *What it does:* accepts a slanted piece only if its AQ corner parity matches the AllowAQ00/AllowAQ10 state. *Viewer:* not used; *finds it again:* `0x14352b069`, `0x14352b0b4/0b9`, `0x14352b0f9`.
- **Vtable predicate `0x14350a8c0`** (method of `CBuildModeObject` vtable `0x145740910`, slot at `0x1457409e0`): returns true if no Building block, else true only if `b[cfg+0x174]!=0 && (b[cfg+0x175]!=0 || b[cfg+0x176]!=0)` (`0x14350aa1e..aa31`). *What it does:* asks whether the building allows at least one straight and one slanted orientation. *Viewer:* not used; *finds it again:* `cmp byte [rax+175h],0` / `[rax+176h]` / `[rax+174h]`.

**Slanted grid snap (AQ grid): step, origin, rounding, place and size.**
- **Direction/quarter:** `dir = floor((angle + pi/8)/(pi/4)) mod 8` (`0x142266620`; constants pi/8 `0x146323a74`, pi/4 `0x146323bd4`); even = straight, odd = slanted. For odd dirs a 16-bit table at `0x14229ff2d..` (built `c7 45 e7 00 00 00 01; c7 45 eb 00 00 01 01; c7 45 ef 00 00 02 01; c7 45 f3 00 00 03 01; 66 89 45 f7`) gives high byte 1 and low byte `q=(dir-1)/2 in {0,1,2,3}`; same table in `0x14229e310` (`0x14229e31f..355,359..376`) and `0x1422a0c30` (`0x1422a0c4f..64`).
- **Step and origin:** step `0.707106769` = 1/sqrt(2) at `0x146323ba8` (bytes `f3 04 35 3f`, float32), origin 0; used by `vdivss xmm1,xmm0,[0x146323ba8]` at `0x14229e1b0`/`0x14229e200` (`0x14229e170`) and `0x14229e3a8`/`0x14229e41b` (`0x14229e310`). 1 world unit (1 tile) = sqrt(2) = 1.4142 AQ steps.
- **Rounding:** `0x14229e170` computes `t = float(coord) / 0.707106769`; `r = round_nearest_even(t)` (`0x14229e1bc vroundps xmm0,xmm3,0`), then if `(t - r) == 0.5` adds 1 (`0x14229e1c6 vcmpeqss xmm3,xmm3,[0x146326a10]` bytes `00 00 00 3f`; `0x14229e1cf vandps xmm3,xmm3,xmm4` with 1.0 `0x1463273a0` `00 00 80 3f`; `0x14229e1d3 vaddss`; `0x14229e1e2 vcvttss2si`), i.e. **`floor(t + 0.5)`** (round half toward +infinity). `0x1451dae3c` is round half away from zero (abs, nearest, frac==0.5 add 1, restore sign); used for the world coordinates in `0x14229fee0`/`0x1422a0c30`/`0x14229f7f0`. All ranges: t float32.
- **Pose and footprint block:** pose built by `0x1433a02b0(asset, out, point, dir)` (130 B): `out+0/+4` = two floats position x,z from arg3 (`d[arg2]=d[arg3]`), `out+8` = dir byte (`44 88 4A 08`), `out+0x10` = `asset+0x80` (`48 89 4A 10`/`lea rcx,[r10+80h]`), i.e. the footprint extent/anchor block. Block layout read by `0x14229e170/240/310/4d0`: ints `i0=i[+0]`, `i4=i[+4]` (piece extents), floats `f8=f[+8]`, `fc=f[+0xc]` (anchor-offset floats), flag `b[+0x10]`; `0x14229e5f0` sets a default 1x1 centered shape `q[+0]=0x0000000100000001`, `f[+8]=f[+0xc]=-0.5f` (`0x14229e69c..6a6`). Where `0x1422a0c30`/others fill `asset+0x80` in game data was not traced (UNKNOWN).
- **Size of a piece `0x14229e170(block, out, q)` (202 B, start bytes `41 F6 C0 FD`):** `S0 = RH(i0/0.707106769)`, `S1 = RH(i4/0.707106769)` with RH=`floor(t+0.5)`; if q is odd (`test r8b,0FDh` at `0x14229e170`: q=1 or 3) swap them; returns ints `(S0,S1)` = size in whole AQ steps (nearest whole steps to the piece extent). `run` check: (3,2), q=0 -> (4,3); (1,1) -> (1,1).
- **Anchor offset `0x14229e240(block,q)` (195 B):** `q=0: (f8, fc)`; `q=1: (-fc - i4, f8)`; `q=2: (-f8 - i0, -fc - i4)`; `q=3: (fc, -i0 - f8)` (raw `0x14229e240..302`; signs from `vxorps ... -0` = sign flip).
- **Scaled/rotated offset `0x14229e310(block,out,q)` (448 B):** `Sx = 0.5*RH(i0/0.707106769)/i0`, `Sy = 0.5*RH(i4/0.707106769)/i4` (`0x14229e3a3..0x14229e466`); `(h0,h1)=0x14229e240(block,q)`; per the shape selector byte (table at `rbp+10h`, values 0/1) `(m,n)=(Sx,Sy)` if selector==0 else `(Sy,Sx)`; out = **`(m*h0 - n*h1, m*h0 + n*h1)`** (`0x14229e4a2 vsubss; 0x14229e4a6 vaddss; 0x14229e4aa/4ae` stores). `run` check: block (2,3,-0.5,-0.25), q=0 -> (-0.2083333,-0.5416667) = (0.75*-0.5 - 0.6667*-0.25, ...).
- **Alignment candidate `0x14229e4d0(block,q,flag)` (278 B):** calls `0x14229e310` -> `A`, `0x14229e170` -> `S`; rect transform `0x14a171ec0` gives `R(a,b,c,d) = (floor((a-d)/2), floor((a+b)/2), ceil((c-b)/2), ceil((c+d)/2))` (raw `0x14a171ec0..f84`). `flag=0`: `P=R(0,0,S0,S1)`, `F=(P0+A_x, P1+A_z)`; `flag=1`: `P=R(1,0,S0+1,S1)`, `F=(P0+A_x-0.5, P1+A_z-0.5)` (`0x14229e50c..5ce`). *What it does:* gives the two interleaved AQ lattice offsets (origin 0 and half-step).
- **Nearest lattice `0x1422a0c30(pose)` (567 B):** 0 for even dirs; for odd dirs computes `F0` with flag 0 and `F1` with flag 1 plus `A,S`:
  `t6 = F0_x + x`, `t5 = F0_z + z`, `t7 = F1_x + x`, `t8 = F1_z + z`;
  `e0 = (t6 - RH(t6))^2 + (t5 - RH(t5))^2`, `e1 = (t7 - RH(t7))^2 + (t8 - RH(t8))^2`;
  returns `e1 <= e0` (`0x1422a0dad..0e58`), i.e. chooses the AQ lattice (flag) with the smaller squared rounding residual. `flag` is passed to `F` in `0x14229fee0` (`0x14229ffb2..c2 setne r9b`).
- **Whole slanted rectangle `0x14229fee0(pose, out)` (496 B; odd branch):**
  1. `q=(dir-1)/2`; `S=0x14229e170(block,q)`; `A=0x14229e310(block,q)`; `flag=0x1422a0c30(pose)`; `F=0x14229e4d0(block,q,flag)`.
  2. `tx = (A_x - F_x) + RH(x + F_x)`, `tz = (A_z - F_z) + RH(z + F_z)` (`0x14229ffd8..0x1422a0014`).
  3. `gz = trunc(RH(2*tz))`, `gx = trunc(RH(2*tx))` (`0x1422a0019..0x1422a004e`, double then `vcvttss2si`).
  4. `a0 = (gz + gx)/2`, `b0 = (gz - gx)/2` (signed integer /2 toward zero; `0x1422a0052..0x1422a0072`); `a1 = a0 + S0`, `b1 = b0 + S1` (`0x1422a006f/0075..0081`); `out = {a0, b0, a1, b1}` (ints at `[out+0,+4,+8,+0xc]`). So **place = origin `(a0,b0)` and size = `(S0,S1)` in AQ steps (0.707106769 world units per step)**; `run` block (2,3,-0.5,-0.25), pose (1,2,dir 0) gave `{3,-1,8,4}` in straight branch.
  - Straight branch (`parity[dir]==0`): `0x14229fee0` jumps `0x1422a008d` -> `0x14229f7f0(pose,&s_78)` which computes the ordinary tile-aligned rect `(x0,z0,x1,z1)` (floor/ceil of rotated corners + position + snapped shape; `0x14229f93a..fb49`), then `0x1422a0092..00c1` converts to AQ bounds `{x0+z0, z0-x1, z1+x1, z1-x0}`. *What it does:* returns the AQ integer rectangle of a piece on the straight or slanted grid. *Viewer:* `rust/files` slanted footprint placement; *finds it again:* `0x14229fee0` bytes at `0x1422a0052..0081` (`lea eax,[r8+rcx]; sub r8d,ecx; ... sar eax,1`), `0x14229e170` start `41 F6 C0 FD`, step load `C5 FA 5E 0D F0 59 08 04`, `0x14229e310` start `48 89 5C 24 18 55 48 8B EC`, `0x1422a0dad..e58`.

**UNKNOWN (a):** what fills `asset+0x80` (`i0,i4,f8,fc`); origin of states 3/4 of `0x143530240`/`0x14352af20`; whether the `0x14229e310` selector branch for other q values changes the `(m,n)` choice per table; no game frame checked.

### Job 104 (b) `ModuleBuildRadius` in Anno 117: unit and points measured (2026-12-28, raw `code`/`bytes` verified)

confirmed 2026-12-28 by `checks`, read again in today's exe: the radius with half the longer side of the largest module (0x143604fb0)
and the test of the distance (0x143604e47 to 0x143604f2e: middle of the module's tiles + 0.5, R*R >= distance squared). NOT read
again: that arg1 is the owner's own position, and where the tile sizes are stored (0x14229e5f0).
confirmed 2026-12-28 by `files`, read again in today's exe: the radius with half the longer side of the largest module (0x143604fb0), the test (0x143604d90, from 0x143604e47 to 0x143604f26), the straight rectangle (0x14229f7f0) and that the shape is `BuildBlocker` (0x1433965cd, 0x143397691). Used in `rust/files/src/placement.rs` (`Placement::reach`, `is_near`): how far a module may be from its building. Not read again: the callers at 0x14f934120, and 0x14a171ec0, which gives the rectangle of a slanted module: `is_near` is for straight ones.
confirmed 2026-12-28 by `files`, read again in today's exe: the radius with half the longer side of the largest module (0x143604fb0), the test (0x143604d90, from 0x143604e47 to 0x143604f26), the straight rectangle (0x14229f7f0) and that the shape is `BuildBlocker` (0x1433965cd, 0x143397691), and that the circle is around the building's own place: 0x143603942 to 0x143603971 hand over +0x9c and +0xa4 of the same object whose `ModuleOwner` gives the radius. Used in `rust/files/src/placement.rs` (`Placement::reach`, `is_near`): how far a module may be from its building. Not read again: the callers at 0x14f934120, and 0x14a171ec0, which gives the rectangle of a slanted module: `is_near` is for straight ones.


**Answer in short.** In Anno 117 `ModuleBuildRadius` counts **tiles** (1 unit = 1 island tile = 1.0 in the world-position coordinates), stored as signed int32 at `ModuleOwner` block **`+0x50`** (reader `0x14270b2bb`, text `ModuleBuildRadius` `0x1456401e0`; absent = 0/inherited). The effective radius is `R_eff = ModuleBuildRadius + max over ModuleGUID models of trunc(max(model_extent_x, model_extent_z)/2)` (`0x143604fb0`; model extents are int32 tile counts from the model's footprint shape at `model+0x80`). The radius is tested **from the owner object's own position `(f[ownerObj+0x9c], f[ownerObj+0xa4])`** (its world position / footprint origin, the middle for symmetric footprints - not its rim/corner, not a module anchor) to the **centre of the candidate module's footprint tile rectangle**: candidate pose `(pos at +0/+4, orientation byte +8, model shape = candidateModel+0x80 at +0x10)` -> `0x14229f7f0` gives tile rect `[minX,minZ,maxX,maxZ]`; candidate point `cx = float(trunc_i32((maxX+minX)/2)) + 0.5`, `cz = float(trunc_i32((maxZ+minZ)/2)) + 0.5`; accept iff `float(int32(R_eff*R_eff)) >= (ownerX-cx)^2 + (ownerZ-cz)^2` (`0x143604d90`). The older wording in job 97 line 746 ("around owner tile-rect centre") was **WRONG, 2026-12-28 (job 104)**: the rect centre is the **candidate's**; the owner contributes its fixed position. If `AllowModulesInSameHarbor` (`block+0x54`) is nonzero the circle is skipped and only the harbour tile ids of raw owner position and raw candidate position `(int(x),int(z))` are compared equal (`0x1436e3560`).

**Evidence / formulas.**
- **Reader:** `ModuleOwner` reader `0x14270ab00` (vtable `0x14564d250` slot 1 at `0x14564d258`) reads `"ModuleBuildRadius"` into `[block+0x50]` at `0x14270b2bb` (`lea r8,[r13+50h]` `0x14270b2ac`; `call 0x140402180` `0x14270b2bb`; our earlier raw read of `0x14270b2a3..2bb` confirms). Starts from source copy (`arg1.vt3` at `0x14270ab37`); ctor `0x14270a810` zeroes `+0x40..+0x9c`; absent tag -> inherited or 0. *What it does:* parses how far a module may stand from its owner. *Viewer:* `rust/files/src/modules.rs:59,213` reads raw `modulebuildradius` (comment says unit not looked up); `rust/app/src/owned.rs:92` prints it; not used for placement. *Finds it again:* `8B 69 50`? no that is reader `0x143604fb0`; reader bytes `4D 8D 45 50 45 33 C9 48 8D 54 24 30 48 8B CF E8 C0 6E CF FD` at `0x14270b2ac..2bb`, text address `0x1456401e0`, property id `0x15A` in `0x14c4ec090`.
- **Unit proof (1.0 = 1 tile):** `.ifo` reader `0x143396160` calls shape builder `0x14229e5f0(model+0x80, &BoundingBoxes)` at `0x143397691 E8 5A 6F F0 FE` and `(model+0xA0, &MeshBoundingBoxes)` at `0x1433976a1 E8 4A 6F F0 FE`; `0x14229e5f0` stores `sizeX/sizeZ = int(ceil(max-min))` from the box rectangle into `model+0x80` ints (`0x14229e8f5 vroundss ...,2` ceil; `0x14229e8fb vcvttss2si`; `0x14229e8ff/0x14229e91d` store int pair; floats min-corner offsets at `+8/+C`, `0x14229e92b/937`; empty box list defaults `size=(1,1), off=(-0.5,-0.5)` at `0x14229e69c..6a6`). `0x14229f7f0` then floors raw position floats directly into tile indices (`0x14229f922 vroundss ...,1` and ceil at `0x14229fbd3` region; `0x14229f93a/956/95d/fb49` store ints). So radius and position share the tile unit; no 0.5/other scale. *What it does:* proves the unit and builds footprint extents. *Viewer:* `rust/files` slanted footprint/radius if used; *finds it again:* `0x143397691`, `0x14229e8f5/8fb`, `0x14229e69c`, `0x14229f922`.
- **Effective radius `0x143604fb0(block)` (276 B):** if `block==0 || i[block+0x50]==0` return 0 (`0x143604fc1 8B 69 50 85 ED; 0x143604fc6 je`); else `R = i[block+0x50]`, `best=0`; for each 4-byte GUID in `ModuleGUID` vector `[block+0x28..+0x30)` resolve model via `0x143794ac0`/`0x143391670`; `q = model.i64[0x80]` (`0x14360506d 48 8B 80 80 00 00 00`); `w = max_s32(low32(q), high32(q))` (`0x14360507b 3B C1; 0x14360507d cmovl`); `half = trunc_i32(w/2)` (`0x143605080 99 2B C2 D1 F8`); `best = max(best,half)` (`0x143605085/88 cmovl`); return `R + best` (`0x1436050a8 41 8D 04 2E lea eax,[r14+rbp]`). Formula: `R_eff = ModuleBuildRadius + max_g trunc(max(w_g,h_g)/2)`, ints tiles, no clamp. *What it does:* gives the radius the placement tests use. *Viewer:* not used; *finds it again:* `8B 69 50 85 ED`, `48 8B 80 80 00 00 00` at `0x14360506d`, `41 8D 04 2E` at `0x1436050a8`.
- **Radius test `0x143604d90(ownerPoint*, candidatePose*, R_eff:int, candidateModel, candidatePose, orientByte, sameHarbor)` (469 B):** if `sameHarbor != 0` (`0x143604da8 je 0x143604e47` when 0): compare `0x1436e3560(grid, int(f[ownerPoint]), int(f[ownerPoint+4])) == 0x1436e3560(grid, int(candidateX), int(candidateZ))` (harbour tile id; `0x143604dc9..e46`; 0xFFFF outside). Else circle branch: builds local pose `{floats from candidatePose+0/+4; byte orient; shape = candidateModel+0x80}` (`0x143604e47 lea rcx,[r9+80h]; 0x143604e5b vmovsd xmm0,[rax]; 0x143604e67 movzx eax,[rsp+88h]; 0x143604e6b vmovsd [rsp+30h],xmm0`), calls `0x14229f7f0` (`0x143604eac E8 3F A9 C9 FE`) -> rect `[minX,minZ,maxX,maxZ]`; `cx = float(trunc_i32((maxX+minX)/2)) + 0.5`, `cz = float(trunc_i32((maxZ+minZ)/2)) + 0.5` (`0x143604ec2 add eax,[rcx]; 0x143604ec4 cdq; 0x143604ec5 sub; 0x143604ec7 sar 1; 0x143604ec9 vcvtsi2ss; 0x143604ed7 vaddss [0x146323af0]` = 0.5; z at `0x143604ecd..efd`); `dx = f[ownerPoint] - cx`, `dz = f[ownerPoint+4] - cz` (`0x143604edf..f05`); `d2=dx²+dz²` (`0x143604f09..f11`); `R2 = int32_mul(R_eff,R_eff)` (`0x143604eb4 imul ebx,ebx`); return `float(R2) >= d2` (`0x143604f19 vcvtsi2ss; 0x143604f22 vcomiss; 0x143604f26 setae al`). *What it does:* decides whether a candidate module stands close enough to its owner. *Viewer:* not used; *finds it again:* `0x143604eac`, `0x143604ec2`, `0x143604ed7`, `0x143604f11`, `0x143604f22`.
- **Callers (owner vs candidate confirmed):** `0x14f934120(ghost, candidatePlacement, ownerObj)` (thunk `0x14350a810`): owner block from `q[ownerObj+0x20]` -> `0x1429f5ad0`/`0x14c4ec090` (`0x14f934143..151`); `R_eff = 0x143604fb0(block)` (`0x14f93415c E8 4F 0E CD F3`); if `R_eff==0 && AllowModulesInSameHarbor==0` return true (`0x14f934164..16b`); else loads owner position `f[ownerObj+0x9c]`/`f[ownerObj+0xa4]` (`0x14f93417c vmovss xmm0,[rdi+9Ch]; 0x14f934184 vmovss xmm1,[rdi+0A4h]; 0x14f9341a2/1a8` store into local point), candidate model `q[candidate+0x10]` (`0x14f93418c`), candidate position/orient (`[rsp+20]=candidate` `0x14f93419d`, `b[candidate+8]` `0x14f934178`), harbour flag `b[block+0x54]` (`0x14f93416d`), calls `0x143604d90` (`0x14f9341ae E8 DD 0B CD F3`). Callers: `0x143500c90` (`0x143500d2b`; false sets error mask `0x100` at `0x143500d34`), `0x143502da0` (`0x14350327b`), `0x14351b640` placement finalization (`0x14351c4d7`; false clears valid `0x14351c4e0`). Also `0x143507670 -> 0x143507d20` build-mode ghost/tile check (owner pos from `q[arg1+0x18]+0x9c/+0xa4` at `0x14350865d`; call `0x1435086ac`; false sets `0x100` at `0x1435086b9`) and `0x143603540` filters live module objects (owner pos `f[q[arg1+8]+0x9c/+0xa4]`; candidate pos `f[r8+0x9c/+0xa4]`, model `q[r8+0x88]`; radius call `0x143603931`; circle call `0x143603971`; fails removed). *What it does:* enforces the module radius at build placement, ghost check and live-module filtering. *Viewer:* not used; *finds it again:* `0x14f93415c/17c/184/18c/1ae`, `0x1435086ac`, `0x143603931/971`.
- **Auxiliary (not the hard gate):** `0x1434f48e0` ghost state holds radius `f[+0x488]=float(R_eff)` and sets `b[+0x905]=1` when squared distance between ghost point and owner pos exceeds `R_eff²` (`0x1434f4dbd/4e13/4e9c/4eb6` call `0x143604fb0`/`0x143604f70`; `0x1434f4e7a` store; `0x1434f4e83` compare); `0x1434f9460` draws/creates a radius hint at owner pos `f[+0x9c]/+0xa4` (`0x1434f95db`, `0x1434f963f`); `0x142c77db0` returns `0x143604fb0(block)==0` (`0x142c77dfc`); `0x143ee6390` builds a 12-byte record `{first ModuleGUID, max(MainLimit,1) word, radius byte min(R_eff,255)}` (`0x143ee641c`). *What it does:* UI hint/AI/record helpers. *Viewer:* not used; *finds it again:* addresses above.
- **Shipped data:** `assets.xml` 25×: `0` (14), `7` (6), `8` (5): 13 `ProductionEmbankmentModuleOwner` all override to 0; 11 `Production Field` pastures 7/8 (asset 2786 Roman Sheep 8, 2793 Pigs 7, 2794 Horses 7; `about ModuleBuildRadius`); 1 `Production Marsh Pasture` (5849) 0. `templates.xml`: `RecipeFarm` 10 (line 5032), `Production Marsh Pasture` 8 (6027), `ProductionEmbankmentModuleOwner` 8 (6745); the 30 `Production Field` assets inherit template `Production Field` with no radius (0). `properties-meta.xml` line 10202 defines Integer `ModuleBuildRadius`; default 0 when absent. *Viewer:* data in `modules.rs` raw; *finds it again:* tag `ModuleBuildRadius` `0x1456401e0`, templates/assets lines above.

**UNKNOWN (b):** internals of harbour-id lookup `0x1436e3560`; downstream use of the 12-byte record from `0x143ee6390`; ghost flags written by `0x1434f48e0` beyond the radius compare; no game frame checked. — **Confirmed 2026-12-29 (job 124): `0x143604fb0` R_eff formula, `0x143604d90` harbour/circle (`0x143604eac`/`0x143604f11`), `0x14f934120` owner pos `+0x9C/+0xA4`, calls `0x143604fb0`/`0x143604d90`, `0x143603c60` quota, `0x143603d90` limit, `0x1436042a0` slot limits; old "owner tile-rect centre" WRONG from job 104 stands; see Job 124 below.**

## What the game lays on a drawn field (D13, Anno 117, read 2026-12-29 in today's exe with `short`, `code`, `bytes`, `run`)

**Short:** a field that the player draws (`ModulePolygonField`, 33 of the 45 buildings with modules have one) is a grid of tiles, four parts each. Its asset names a folder
(`Polygon/Path`); the names of the files in it say which shape each piece has. The exe has a table that says which shape a tile needs and how it is turned. Nothing of it is saved with a city: the same
grid gives the same field again. Our program: `rust/app/src/fields/pieces.rs` (a farm with its fields, as the game ships it), from the grids that `rust/files/src/layouts.rs` reads out of the shipped cities.

**The asset** (reader `0x14276f3c0`, slot of the table at `0x14564aea0`; found again by the text `PathDiagonal`): `Path` +0x10, `PathDiagonal` +0x18, `FencePath` +0x20, `IsDirected` +0x28 (byte), `Category` +0x2a,
`CountsAsMeadowForBeehives` +0x2c, `IsFeedbackWalkable` +0x2d, `AutoFillEnabled` +0x2e, `AutoFillMaxArea` +0x30, `CreateBorderRect` +0x34 (bits). `IsDirected` is 1 at 7 assets, 5 of them fields. Used: `Path`, `IsDirected`, `FencePath`.

**The names of the files** (`0x142640ba0`, once for each folder, called at the end of a picture by `0x1422cb8d9`; it lists `{}*.cfg`; found again by that text): the five letters before `_v<n>.cfg`, or before `.cfg`:
- `_` and four of `0`, `x`, `X`: which of the four parts are there, the first letter being part 3, the last part 0. The number `8 a + 4 b + 2 c + d` is the row of the table.
- `<wide>x<deep>` in two digits each (`04x04`, `02x02`, `01x01`; `05x02` exists too): a rectangle of whole tiles, row 15. Its worth is `(2 wide - 1) deep - wide`.
- `tr`, any letter, two digits (`tri02`, `tri04`): a triangle so many tiles long, row 16; with `V` as the third letter row 17.

**The table**, 18 rows of 32 bytes: list of pieces (+0), name (+8), letters (+0x10), turn in degrees (+0x18). `0x1455969c0` without a direction, `0x145596c00` with one (`IsDirected`). It is taken at `0x142637acd` and `0x142637b0a`
(`lea`), found again by the instructions behind the first (`8b 57 18 41 f7 df`) and by the names in it. Without a direction, list and turn:

| `0000` | `000x` | `00x0` | `00xx` | `0x00` | `0x0x` | `0xx0` | `0xxx` | `x000` | `x00x` | `x0x0` | `x0xx` | `xx00` | `xx0x` | `xxx0` | `xxxx` | `triX` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 11, 0 | 0, 90 | 0, 180 | 2, 270 | 0, 270 | 1, 0 | 2, 0 | 3, 0 | 0, 0 | 2, 180 | 1, 90 | 3, 270 | 2, 90 | 3, 180 | 3, 90 | 4, 0 | 5, 0 |

So a folder needs one file of each list: `x000` (one part), `x0x0` (two opposite), `x00x` (two beside each other), `x0xx` (three). With a direction there are lists 6 to 10 besides, and files for more patterns.

**The way through a field** (`0x142637630`, for each field that changed, called by `0x142640740`). It works on a copy of the grid and takes out what has a piece:

1. **Slanted borders**, row by row (`0x1426389d0`). A tile whose parts are two beside each other is half of a tile: value 3, 6, 9 or 12 (`0x142639240`, part n counts 2^n). From it the slant goes one down and `n` across, and whole
   tiles lie behind it in the direction `d`; the turn is `q` quarters: 12: n -1, d (0,-1), q 0; 9: n +1, d (0,-1), q 1; 3: n -1, d (+1,0), q 2; 6: n +1, d (-1,0), q 3. The room is the largest `s` for which the first `s` tiles of the slant have
   the same value and tile `i` has `i` whole ones behind it. The largest triangle not above `s` is taken (list 5; list 10 with a direction and an odd `q`). Its place: `x + (size - 1) n + size d.x + (q & 1)`, `z + size d.z + size`.
2. **Tile by tile**, column by column (`0x142637820`). Value 0: nothing. Value 15, a whole tile: step 3. Else the row of its value: piece `list[hash(x, z) % count]`, turn `(turn of the row - turn of the file's own row) mod 360`, in the middle of the tile.
3. **Whole tiles** (`0x142637e40`): for each column from here on, how many whole tiles lie one after the other along z, never more than in the column before. A rectangle `wide x deep` has room if column `wide - 1` has at least `deep`; without a direction
   also turned. The one of the greatest worth is taken, the first of equals. Its turn: a square without a direction `int(4 h)` quarters, else `2 int(2 h)`, one more if it lies turned; `h = (hash(x + 1, z) % 1000) / 1000`. It lies in the middle of its tiles.

**Which of several alike** (`0x142641f70`; triangles `0x14b019130`): of a list of lists 0 to 3 `hash % count`. Of rectangles and triangles the last one, counted k = 1, 2, 3 ..., for which `1 / k >= h`; `h` is the same number for all, so of four the first comes in half of all cases,
the fourth in a quarter. Rectangles take `h = (hash % 1000) / 1000` of the tile of the ISLAND, triangles `h = (hash & 0xffff) / 65535` of the tile of the grid; steps 1 and 2 too use the tile of the grid.

**The hash** (all in 32 bits, the numbers stand in the instructions from `0x142641ffe` on and are read there): `a = x, b = z`; four times `a += (16 b + 0xa341316c) ^ (b + 0x9e3779b9) ^ (b / 32 + 0xc8013ea4)`, then
`b += (16 a + 0xad90777d) ^ (a + 0x9e3779b9) ^ (a / 32 + 0x7e95761e)`; the result is `b`. Checked with the function itself (`anno_research 117 run`): x 5, 0, 513, -3 with z 7, of four: 3, 0, 1, 1, ours the same.

**Height:** with bit 1 of +9 each piece stands on the ground at its middle (`0x1423d9fa0`). Our picture is flat.

**The fence** (`0x14b000250`, after the pieces; found again by its call of the reader of names `0x142641700`, which asks for the folder `FencePath`). Used: `rust/app/src/fields/fences.rs`, for the 9 fields with a `FencePath` and for the ground of
pastures (`Blocking/GroundPolygonAsset`, 8 `PolygonObject`). It works on the grid as it was, not on the copy.
- **Names:** the letter eight places from the end (eleven with `_v<n>`), then three digits: `s004` straight, 4 tiles long; `d002` slantwise, 2 halves of a tile (0.71 each); `c...` a corner or post. No folder of a field has a `c`, so no post stands there
  (byte +0x4b of the folder's record says whether there is one; the corners `0x14263d850` are not read further).
- **Where:** the four parts of a tile are the triangles towards +x (part 0), +z (1), -x (2), -z (3). A stretch of fence stands where the one part is covered and the one that touches it is not: part 1 of the tile above and part 3 of the one below
  (`0x142639540`, row by row), part 0 of the left and 2 of the right (`0x14263a5a0`), and in a tile on its slants 3 | 0 and 2 | 1 (`0x14263b5e0`), 1 | 0 and 2 | 3 (`0x14263c710`). Other fields of the same group that lie beside it count as covered too
  (`0x14b022300`: +0x14 of the field's record is the same and not 0, its number +0x10 is another): no fence between two of them. What +0x14 is: UNKNOWN; ours takes those of the same building with the same asset (INFERRED).
- **Runs:** stretches in a row with the same side covered are one run, along +x, along +z, and on the slants towards -x. From its beginning the longest piece that has room is taken, again and again (`0x1426422e0`); among equally long ones the k-th for which `1 / k >= h`,
  `h = (hash & 0xffff) / 65535` of the tile of the island at which the run ended: all pieces of a run have the same `h`. Middle of a piece: beginning + (what is laid already + half its length) x way of one stretch (1 tile; 0.5 and 0.5 on a slant).
- **Turn** (the quaternion `(0, -sin h, 0, cos h)`, h half the angle: 1.5708, 3.1416, 0.7854, 2.3562, 1.1781, 2.7489, 0.3927, 1.9635 in the instructions' constants): covered above 180, below 0; left 90, right 270; slant from top right: parts 3, 2 covered 135, 0, 1 covered 315;
  slant from bottom right: 1, 2 covered 45, 0, 3 covered 225 degrees.

**OPEN:** when `PathDiagonal` is taken instead of `Path`; the order in which the game lists the files of a folder
(INFERRED: by name; it decides which variant a number means, not which shape). Bytes +0x4b, +0x59 of the folder's record: UNKNOWN (+0x59 fills a second list at +0x98 with tile, turn and variant).

## Job 124 (Anno 117, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`texts_english.xml`/Lua bindings): what else decides whether a module may stand, beyond the radius — PROVEN unless marked

**Short answer.** Anno 117 has no single `CanPlaceModule`. A module runs three gates: (1) **Ghost preview** `CBuildModeObject::PlaceObjects 0x143501570`: builds placement record, owner at cursor tile, remaining quota, calls `0x143500c90` then `0x143502da0` (or `0x143505080`), stores refusal bit mask in `CBuildModeObject+0xF4`. (2) **Submit/build** `CBuildModeManager::BuildGameObject 0x143150c30` (5315 B): slot/direction/position checks, fit (`0x143529f00`), quota (`0x143603c60`), uniqueness, same-GUID radius overlap, cost; logs refusal name and creates one object (`0x14e92ad90`, state 102 blueprint / 71 live). (3) **Field polygons** `CBuildModePolygon::AcceptPolygon 0x14350d070` → field-grid manager `0x143070960` → `CPropertyModuleOwner::AddPolygonSubtiles 0x1436050d0` (quota `0x143603c60`; no per-tile touch test in this path). Names UI reads are Lua properties of `rdgs.CBuildModeObject` registered in `0x144319a70`; mask bit → name mapping proven from wrappers. **Viewer today:** `rust/files/src/placement.rs` implements only radius predicate; `modules.rs` reads limits/radius raw; rest not used.

### Ordered tests and refusals

1. **Slot/preview only (`0x143150c30`):** if asset has planned-slot object (`0x14d638e30`), missing slot logs `"no slot"` (`0x143151031`, text `0x14570be18`); mismatched position logs `"different slot position {}/{} : {}/{}"` (`0x1431511b9`, `0x14570bdd8`); mismatched yaw (`0x142266620(f[obj+0xa8])`) calls `0x14319a0f0` → `"different slot direction {} : {}"` (`0x14319a2f6`, `0x14570be20`).
2. **Fit / free tiles / blocked (`0x143529f00`, 4125 B):** called from ghost `0x143502da0` at `0x14350322f` and from `0x143150c30` at `0x1431511f3`; checks footprint against island grid/blockers/terrain/slope and slanted-grid parity. Nonzero in `0x143150c30` logs `"build position blocked"` (`0x143151291`, `0x14570be00`). In ghost ends in mask bits `0x2` (blocked/area blocked) or terrain bits below. Slanted: pose `0x1433a02b0`, tile rects `0x14229f7f0` / `0x14229fee0`; for `BuildModePlacement` state 1/2 calls parity check `0x14352af20` (`0x14352a33c`). Ghost direction limits (`AllowXZ` +0x174, `AllowAQ00` +0x175, `AllowAQ10` +0x176) applied in `0x1434fd070`; direction = `floor((angle+pi/8)/(pi/4)) mod 8` (`0x142266620`). Extra tile checks: `0x143500c90` bit `0x2` when owner host-area id (property 385) ≠ cursor-area word `w[record+0x14]` (`0x143500da2`); `0x1436cbe50` true sets bit `0x2` in `0x143504161` and `0x1435054b8`; `0x143507420` (called from `0x1435010f0` at `0x14350125f`) copies one dword of `0x143507670`: `0x143507d20` writes **2** for overlap with blocker/candidate rects (`0x1435075bb`). Lua `IsBlocked` and `IsAreaBlocked` both read bit 1 (`0x14435d930`: `mov r8d,[rdi+0F4h]; shr r8d,1`), comments: `IsAreaBlocked` "area is blocked", `IsBlocked` "blocking Elements".
3. **Ground / terrain / area (`0x1435010f0`, called at `0x14350437f` and `0x14350533f`):** sets bits in order:
   - `0x80` (`0x14350119b`) blueprint/restriction fail; `0x10` (`0x143501214`) `0x1436cbe50` true;
   - `0x4000` (`0x14350132d`) / `0x8000` (`0x143501338`): region type `0x14e962900==2`, `0x14e2ff560` fail (`v7==0` / `v7!=0`);
   - `0x10000` (`0x1435013a1`) / `0x20000` (`0x1435013b3`): Embankment/NormalLand mismatch vs cell embankment flag (`0x14318a0c0`), job 97/104;
   - `0x2000` (`0x14350141a`) = **`IsIrrigationMissing`**: wrapper `0x14435d7b0`→`0x151eb2450` reads bit 13; set when `0x14304d0f0` water/irrigation test fails;
   - `0x40000` (`0x14350143f`) `0x14301b840` false; `0x8` (`0x143501453`) `0x14f96e480` true; `0x100000` (`0x1435014d8`) property 367 + `0x14304db80` true;
   - `0x400000` (`0x14350151f`) when highest ground over footprint `0x143529680 > f[cfg+0x1A4]` (slope too steep) → **`IsTerrainTooSteep`** (`0x14435e340`→`0x144370360` returns `bit22 && !bit23 && !bit0`);
   - `0x800000` = **`IsTerrainTypeValid` false** (wrapper `0x14435e020` passes inverted bit 23 to Lua): set in finalization `0x14351b640` at `0x14351c3ed` when `0x14352c130` fails; else `0x14351c3f9` sets bit `0x2` when `0x143523b90` returns 0; also code value `0x800000` from `0x1435009d0` (`0x143500ace`) in same region test family;
   - `0x143500c90` other bits: `0x1000` if `0x143703fb0(asset)==0` (`0x143500ce1`); `0x200` if `0x143911610(asset, areaWord)==0` (`0x1435010c4`); `0x80000` if record+0x28 ≠ 0 (`0x1435010aa`); `0x800` if `0x1434fa650` true = **`IsOverlappingSameGUIDRadius`** (`0x143500e9c`; wrapper `0x14435d1a0` reads bit 11).
4. **Radius (`0x14f934120`, thunk `0x14350a810`):** owner from `q[ownerObj+0x20]`→`0x14c4ec090` block; `R_eff = R + max_g trunc(max(w_g,h_g)/2)` from `0x143604fb0` (block+0x50 = `ModuleBuildRadius` in tiles; model+0x80 int tile sizes); if `R_eff==0 && AllowModulesInSameHarbor(+0x54)==0` pass; else owner point `f[ownerObj+0x9C]/+0xA4` passed to `0x143604d90(ownerPoint, candidatePose{pos,orient,model+0x80}, R_eff, candidateModel, candidatePose, orientByte, sameHarbor)`: sameHarbor≠0 compares harbour ids `0x1436e3560(grid,int x,int z)` of owner and candidate; else candidate rect from `0x14229f7f0`, center `cx=float(int((maxX+minX)/2))+0.5`, `cz=float(int((maxZ+minZ)/2))+0.5`, accept iff `float(int32(R_eff*R_eff)) >= (ownerX-cx)^2+(ownerZ-cz)^2`. Failure sets mask `0x100` (`0x143500d34` `81 0F 00 01 00 00` in `0x143500c90`, `0x1435086b9` in `0x143507d20`); ghost validation skips record at `0x14350327b`; finalization `0x14351b640` at `0x14351c4d7` clears valid flag `0x14351c4e0`. No Lua property name for bit 8.
5. **Connection/adjacency:**
   - **`IsNotAdjacent` = mask bit 6 (`0x40`)**: wrapper `0x14435d630` reads `mask>>6 &1` (`0x14435d6b6`); binding doc: "true if a module should be build and it is not adjacent". **Only writer** in exe validation: `0x143508652 C7 03 40 00 00 00 mov dword [rbx],40h` in `0x143507d20` (bytes at `0x14350864e`: `3b d0 74 0b c7 03 40 00 00 00`), reached when candidate position equals position `(f[obj+0x9C], f[obj+0xA4])` of an object in owner's existing-module vector `t3`. `0x143507670` builds `t3` from owner component 346 vector `+0x10..+0x18` (packed tile handles written by `0x143602810` at `0x143602a33`: `q[obj+0x80]`) resolved by `0x143176430(island,handle,33)` plus ghost placement records, then filters with `0x143603540`. For `R_eff==0 && AllowModulesInSameHarbor==0`, `t3` keeps existing modules, so result 64 fires on same-tile overlap with an existing module of the owner; for `R_eff>0` with sameHarbor 0, `0x143603540` clears `t3` (`0x1436039b6`→0x14050d580) so only radius is tested. Lua wording ("not adjacent") vs same-position test differ; exact intended semantics UNKNOWN (literal instruction condition proven). **[WRONG, 2026-12-29 (checks, read again in today's exe): without a radius `0x143603540` does NOT keep existing modules; from `0x143603819` it queues the building (`0x14360361f`), touches modules with `0x1436fc540` (`0x143603add`), touching ones enter queue and leave list (`0x143603b6a`/`0x143603b6f`); `t3` holds modules that hang on nothing (incl. hand); `0x143507d20` compares `x==f[module+0x9C]`, `z==f[module+0xA4]` (`0x1435085b9/c2`) and writes 64 (`0x143508652 C7 03 40 00 00 00`). Lua wording is right; touch test is not dormant. With radius list emptied (`0x1436039bf`). See checks mark below.]**
     > **WRONG, 2026-12-29 (checks, read again in today's exe): it is no test for the same place twice, it is the test whether a
     > module hangs on its building.** Without a radius and without `AllowModulesInSameHarbor`, `0x143603540` does not keep the
     > existing modules: from `0x143603819` on it starts a queue with the building (`0x14360361f`), tests every module left on the
     > list against the first of the queue (`0x143603add call 0x1436fc540`, the touch test), and what touches goes into the queue and
     > **off the list** (`0x143603b6a`, `0x143603b6f add qword [r15+8],-8`), until the queue is empty. What comes back in `t3` are the
     > modules that hang on nothing, the ones in the player's hand among them. `0x143507d20` finds the place on that list by
     > `x == f[module+0x9C]` and `z == f[module+0xA4]` (`0x1435085b9`, `0x1435085c2`) and writes 64 (`0x143508652`). So the words of
     > the Lua file ("not adjacent") are right, and the touch test is not dormant. With a radius the list is emptied (`0x1436039bf`).
     > **Our program:** `rust/files/src/plot.rs` (`Why::Loose`). **Finds it again:** `C7 03 40 00 00 00`; the callers of `0x1436fc540`.
     > Not read: whether a field drawn as a polygon goes through this test.
   - **Tagged touch adjacency** (`AdditionalModuleMustBeMainBuildingAdjacent` block+0x44, `FertilizerModuleData.MustBeMainBuildingAdjacent` block+0x4c): only tested in `0x143603540` (reads `0x143603677`/`0x14360368a`): for module asset id matching `block+0x48` fertilizer (or arg6 additional) with flag set, footprint touch/overlap with owner tested by `0x1436fc540`→`0x1422a08d0` (849 B: tile-rect overlap/touch of two poses, `0x1422a093a` `0x14229fee0` / `0x1422a0984` `0x14229f7f0`); touch (`!=0`) keeps/spares, no touch (`==0`) moved to removal list. **Shipped 117 sets neither tag** (only properties-meta names; properties.xml `ModuleOwner` defaults omit both → 0), so dormant in shipped data.
   - `AdjustModuleOrientationOnceSpecialModuleWasPlaced` (+0x45) only drives auto-turn `0x143600860` (PlantFarm Main modules), not a placement refusal.
6. **Count against ModuleLimit:**
   - **Quota formula `0x143603c60(ownerComp, moduleGuid, flag)` (304 B):** block from owner object `q[comp+8]+0x20`→`0x14c4ec090`; guid must be in `ModuleGUID` vector (`block+0x28..+0x30`, canonicalised via `0x143301e80`) or equal `block+0x40 AdditionalModule` or `block+0x48 FertilizerModule.Module`, else 0. Module cfg via `[0x14746f648].vt3(guid)`→`0x14c4e5490`→category `w[+0x14]`; `L = i[block+0x10+4*c]` for c 1..4 (`0x1436042a0`), else Main `0x143603d90(comp,0) = L0 + trunc(L0*bonus/100)` (bonus from property 905 or participant buff list `0x14340df10`/`0x142cf7b10`). If `flag!=0 && c==0`: `L += min(i[block+0x58] AddModuleLimit, 0x143604440())`. If `L==0` return `0x7fffffff` (unlimited) (`0x143603d75`). Else `left = max(0, 4*L - (i[comp+c*12+0x70]+i[+0x74]+i[+0x78]))` quarter-modules (`0x143603d70 0F 4F C2 EB 02 33 C0`); returns `left` (whole modules `left/4`).
     > confirmed 2026-12-29 (checks): `L == 0` lets any number stand, for every category (`0x143603d44`); a module that is not in the
     > building's lists gets 0 (`0x143603d75`).
   - Ghost `0x143501570` calls it at `0x143501943`, stores `r12/4` as remaining modules and `b[+0x98] = (owner && remaining==0)`. Ghost check `0x143506260` (called from `0x143502da0` at `0x1435045d5`, `0x143505080` at `0x1435057ae`): `0x143603c60(...) <=0` → fail path (`0x1435065ed`, `ChangeState(obj,6,0)` at `0x143506405`); also requires Main limit>0 and first module GUID quota>0 (`0x143506432`/`0x14350644b`).
   - Submit `0x143150c30` at `0x143151335`: `0x143603c60(block, assetId, (arg8>>7)&1) <=0` → logs **`"module limit reached"`** (`0x143151360`, text `0x14570bc90`) and aborts.
   - Lua **`IsModuleLimitReached`** = `0x14f917a30` (called from wrapper `0x14435dab0`): live object at ghost tile query 3 (`0x143176430(island, q[obj+0x30], 3)`) → comp 346; current build asset id from `0x140b256b0()+0x68` (0 if `+0x64==0xFFFF`) → cfg category `w[+0x14]`; `count = (i[comp+cat*12+0x70]+i[+0x74]+i[+0x78]) / 4`; `limit = 0x1436040c0(comp)` → `0x1436042a0(comp,cat)`; returns `count >= limit` (`0x14f917afc`).
   - Polygon fields: `0x14350d070` at `0x14350d740` calls `0x143603c60(...) != 0`; if 0 no polygon (feedback handle `q[r7+0xb8]`; UI text `Module Limit Reached` in texts_english.xml lines 77414/125578). `0x143070960` writes only when owner and flags pass; `0x1436050d0` adds subtiles to `+0x70` (or `+0x74` if module data word +0x10==2, or `+0x78` if flag arg4) and logs `"add {} polygon module subtiles {}"` (`0x145746660`).
7. **Submit-only refusals (`0x143150c30`):** after fit and position snap (`"different build position {}/{} : {}/{}"` `0x1431516ba`, `0x14570bc68`), quota above, then `0x143911670(...)` false → **`"uniqueness not fulfilled"`** (`0x1431513d8`, `0x14570bc30`); target object and `0x142a7c8d0(assetId)==0` and `0x1434fadd0(ownerAsset, placement, tile, list)` nonzero (`0x1434fa650`) → **`"radius overlapping"`** (`0x1431514c4`, `0x14570bc50` — same-GUID building-radius overlap, not `ModuleBuildRadius`); cost check `0x1434efb10` → **`"cannot afford in area {}"`** (`0x1431515f9`, `0x14570bcd8`) or **`"auto blueprint"`** (`0x14315157a`, `0x14570bcc8`, sets blueprint). Creates one object via `0x14e92ad90` (`0x14315175f`), state 102 vs 71.

### Refusal names / bits quick map

| mask bit | Lua name (binding) | wrapper / test | setter |
|---|---|---|---|
| 0x2 | `IsBlocked`, `IsAreaBlocked` | `0x14435d930` reads `mask>>1` | `0x143500da2`, `0x143504161`, `0x1435054b8`, `0x143507d20` result 2, `0x14351c3f9` |
| 0x40 | `IsNotAdjacent` | `0x14435d630` reads `mask>>6` | `0x143508652` (`0x143507d20`) |
| 0x100 | (no Lua name; module radius) | `0x143500d34`, `0x1435086b9`, `0x14351c4d7` clears valid | radius test `0x143604d90` |
| 0x800 | `IsOverlappingSameGUIDRadius` | `0x14435d1a0` reads `mask>>11` | `0x143500e9c` from `0x1434fa650` |
| 0x1000 | — | `0x143500ce1` | `0x143703fb0(asset)==0` |
| 0x2000 | `IsIrrigationMissing` | `0x14435d7b0`→`0x151eb2450` reads `mask>>13` | `0x14350141a` |
| 0x400000 | `IsTerrainTooSteep` (via `0x14435e340`→`0x144370360`) | `bit22 && !bit23 && !bit0` | `0x14350151f` slope check |
| 0x800000 | `IsTerrainTypeValid` false (inverted) | `0x14435e020` passes `~bit23` | `0x14351c3ed`, `0x143500ace` |
| computed | `IsModuleLimitReached` | `0x14435dab0`→`0x14f917a30` | count >= limit |

### Address / byte table (what · viewer today · finds again)

| addr | what code does | viewer today | finds again |
|---|---|---|---|
| `0x143150c30` (5315 B) | `CBuildModeManager::BuildGameObject`: slot, fit, snap, quota, uniqueness, radius overlap, cost; logs names; creates 1 object | not used | strings `rdgs::CBuildModeManager::BuildGameObject` `0x14570bda8`, `"module limit reached"` `0x14570bc90`, `"radius overlapping"` `0x14570bc50`, `"build position blocked"` `0x14570be00`; call `0x143603c60` at `0x143151335` |
| `0x143501570` | `CBuildModeObject::PlaceObjects`: ghost record, owner, remaining quota, mask `+0xF4`, calls `0x143500c90`/`0x143502da0`/`0x143505080`, direction `0x1434fd070` at `0x143501efa` | not used | string `rdgs::CBuildModeObject::PlaceObjects` `0x145741c98`; call `0x143500c90` at `0x1435019ea`, `0x143502da0` at `0x143501a12`, store mask at `0x143501c60` (`89 81 F4`) |
| `0x143500c90` | general placement check: asset (`0x143703fb0`), area match, same-GUID radius (`0x1434fa650`), radius (`0x14350a810`), bits 0x1000/0x100/0x2/0x800/0x80000/0x200 | not used | starts `48 89 5C 24 08`; `or dword [rdi],100h` at `0x143500d34`, `or [rdi],800h` at `0x143500e9c`, call `0x14350a810` at `0x143500d2b` |
| `0x143502da0` / `0x143505080` | ghost validation: `0x143529f00` fit, `0x1435010f0` terrain bits, `0x143506260` quota, `0x143507670` tile checks; alternate `0x143505080` sets 0x400/2/quota | not used | call `0x1435010f0` at `0x14350437f`/`0x14350533f`, `0x143506260` at `0x1435045d5`/`0x1435057ae` |
| `0x143507670` | gathers owner modules (component 346 vector +0x10..+0x18 → `0x143176430(...,33)`), calls `0x143603540`, per-candidate `0x143507d20` | not used | call `0x143507d20` at `0x1435079fa`; call `0x143603540` at `0x1435078a1` |
| `0x143507d20` | per-candidate check: blocker/candidate overlap → 2; position equal to existing module → `0x40` (`0x143508652`); else radius `0x143604d90` → OK or `0x100` (`0x1435086b9`) | not used | `C7 03 40 00 00 00` at `0x143508652`; call `0x143604d90` at `0x1435086ac`; `C7 03 00 01 00 00` at `0x1435086b9` |
| `0x143500c90` radius wrapper `0x14f934120` / `0x14350a810` | owner pos `+0x9C/+0xA4`, R_eff `0x143604fb0`, circle/harbour `0x143604d90` | `placement.rs::reach/is_near` implements same formula | `0x14f93415c` call `0x143604fb0`, `0x14f9341ae` call `0x143604d90`, `0x14f93417c/184` load `[rdi+9Ch]/[rdi+0A4h]` |
| `0x143604fb0` (276 B) | `R_eff = block+0x50 + max trunc(max(model+0x80 extents)/2)`; 0 if block/radius 0 | `placement.rs::reach` (uses first look, excludes added/folder modules) | `8B 69 50 85 ED` at `0x143604fc1`; `48 8B 80 80 00 00 00` at `0x14360506d`; `41 8D 04 2E` at `0x1436050a8` |
| `0x143604d90` (469 B) | harbour ids or circle: `float(int32(R*R)) >= dx^2+dz^2` with candidate rect center `int((min+max)/2)+0.5` | `placement.rs::is_near` (117 uses `div_euclid(2)` tile +0.5; slight negative-coordinate difference) | `0x143604da8` branch; call `0x14229f7f0` at `0x143604eac`; `0x1436e3560` at `0x143604df6/e29`; `0.5` `0x146323af0` |
| `0x143603c60` (304 B) | remaining quarter-module quota; formula above | not used; `modules.rs` reads limits/radius only | starts `if q[arg1+8]==0`; call `0x1436042a0` at `0x143603d20`; `0x7fffffff` at `0x143603d75`; arithmetic at `0x143603d70` |
| `0x143603d90` | Main limit `L0 + L0*bonus/100` integer | not used | `0x14360401c` multiply/div (job 97/104 re-read) |
| `0x1436042a0` | limit getter: slot 1..4 `block+0x10+4*type`, else `0x143603d90` | `modules.rs` for raw limits; not formula | `0x1436042da` return slot; call `0x143603d90` at `0x1436042ea` |
| `0x1436040c0` | limit for current build asset/category via `0x14c4e5490` word +0x14 | not used | call `0x1436042a0` at `0x14360410a` |
| `0x14f917a30` | `IsModuleLimitReached`: counters/4 >= limit | not used | called by `0x14435dab0`; `0x14f917afc` compare |
| `0x143529f00` (4125 B) | footprint fit/blocker/terrain/slope/slanted parity test | only footprints/placement geometry, not validation | callers `0x1431511f3`, `0x14350322f`; call `0x14352af20` at `0x14352a33c` |
| `0x1435010f0` | terrain/area/embankment/irrigation/slope mask bits | not used | callers `0x14350437f`, `0x14350533f`; `or [rbx],400000h` at `0x14350151f`, etc. |
| `0x143603540` / `0x1436fc540` / `0x1422a08d0` | tag adjacency/touch filter; `0x1436fc540` pose pair → rect overlap/touch via `0x1422a08d0` | not used | `0x143603677`/`0x14360368a` read +0x44/+0x4c; `0x143603792`/`0x143603add` call `0x1436fc540`; `0x1436fc677` call `0x1422a08d0` |
| `0x14350d070` → `0x143070960` → `0x1436050d0` | polygon field placement; quota `0x143603c60`; subtile counts | `modules.rs` reads `Polygon/Path` pieces only | string `rdgs::CBuildModePolygon::AcceptPolygon` `0x145741c18`; call `0x143603c60` at `0x14350d740`; call `0x1430708c0` at `0x14350d3dc`; call `0x1436050d0` at `0x14307117b` |
| `0x144319a70` + wrappers `0x14435d1a0/d630/d7b0/d930/dab0/e020/e340`, `0x151eb2450`, `0x151eb2db0` | Lua binding `rdgs.CBuildModeObject` and bit/property getters | not used | names `IsNotAdjacent` `0x1457bcaf8`, `IsOverlappingSameGUIDRadius` `0x1457bcb18`, `IsIrrigationMissing` `0x1457bcae0`, `IsAreaBlocked` `0x1457bcc38`, `IsModuleLimitReached` `0x145741d18`, `IsBlocked` `0x1457bcbe8`, `IsTerrainTypeValid` `0x1457bcc10` |

**Checked with shipped 117 data:** `assets.xml`: 25 × `ModuleBuildRadius` (14×0, 6×7, 5×8); 30 field assets limits 60–180 radius 0; 11 pastures limits 3–5 radius 7/8; 13 embankment radius 0. `templates.xml`: RecipeFarm 10, Marsh Pasture 8, ProductionEmbankmentModuleOwner 8. Extracted `properties.xml` (config.rda): `ModuleOwner` defaults: `AdditionalModule` limit 1, `FertilizerModule` limit 1, `AddModuleLimit 100`, `DestroyModulesDuringMoveAllowed 1`, `FarmType NoFarm`; no `AdditionalModuleMustBeMainBuildingAdjacent`/`MustBeMainBuildingAdjacent` entries → default 0; no 117 asset/template sets either tag. `texts_english.xml`: line 40027 "They must be placed adjacent to the farm building."; 130621 "Fields require Farmland"; 176808 "Select the fields and place the required amount adjacent to the building."; 77414/125578 "Module Limit Reached". Extracted `cbuildmodeobjectluabindings.lua` / `cpropertymoduleownerluabindings.lua`: names/comments quoted above; `CPropertyModuleOwner` exposes `ModuleLimit`, `MainModuleLimit`, `ModuleCount`, `RemainingBuildRights`, etc.

**UNKNOWN:** exact semantic reason `IsNotAdjacent` is wired to same-position overlap in `0x143507d20` (only setter `0x143508652`) while Lua comment says "not adjacent"; whether another code path (UI-only) raises it; **[WRONG/answered 2026-12-29 (checks): `IsNotAdjacent` is the touch-chain test of `0x143603540` (queue from building `0x14360361f`, touch `0x1436fc540` at `0x143603add`), not same-position overlap; `0x143507d20` finds the loose module's place and writes bit 6. See checks mark under item 5.]** `0x14a171ec0` slanted-module rectangle not read again (`0x143604d90` uses straight `0x14229f7f0` from candidate pose); `0x1434fa650` internals (which GUID/radius compared), `0x143911670` uniqueness rule, `0x1434efb10` affordability, `0x14e2ff560`, `0x14352c130`/`0x1435009d0` exact terrain/area rule, `0x143911610`, `0x143703fb0`, `0x14f96e480`, `0x14304db80`, `0x14304d0f0`, `0x14306bcd0` cell layers beyond query bits 3/33/127; polygon field-grid clipping functions `0x142c76dd0`/`0x142c77070`/`0x142c77a20`/`0x142c7a040` not fully decoded (field terrain/farmland rule and whether polygon must touch owner unproven); web lead "fields must touch farm or each other": shipped text says so, but no shipped asset sets `MustBeMainBuildingAdjacent`, only touch test (`0x1436fc540`→`0x1422a08d0`) is in dormant tag path, plain 117 field placement is polygon path with quota and no touch test found (lead not proven as placement gate; UNKNOWN for polygon-field geometry). No game frame/run verified.

> **Answered, 2026-12-29 (checks):** the first question above; see the mark under `IsNotAdjacent`. Still open: polygon fields.

## Job 130 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped `assets.xml`/`datasets.xml`/`properties.xml`/`.cfg`; subagent 130A, parent raw-verified `0x14294bf00`, `0x143d5ea10`, `0x143d3ac60`, `0x1438c3db0`, `0x14497a740`, `0x151093d70`, `0x143e2c810`, bytes `0x143d5ec32`, `0x143d5ec3d`, `0x143d3ac78`, `0x143d3ac82`, about `CitylifeLogisticWalkFull`): when a building's cart counts as loaded — PROVEN in shipped data; exe paths below

**Answer.** A factory/warehouse cart in Anno 117 is a feedback unit (asset `TraderAsset`/`Trader7` → `FeedbackUnitClass`). Its **loaded vs empty** state is **not a condition the engine sets by the good**; it is a **sequence variant** chosen through the four `SequenceEvents` of `GlobalBalancing` (asset 2001270):

| State | Event (enum index · dataset Id) | CFG_Sequence chosen | Sequence ID (packed) |
|---|---|---|---|
| Walk empty | `CitylifeLogisticWalkEmpty` (28 · 41) | TransportWalk / Neutral / Variant omitted → **1** | `(14<<24)\|(131<<8)\|1` = **234914561** = `0x0E008301` |
| Walk full | `CitylifeLogisticWalkFull` (29 · 42) | TransportWalk / Neutral / **Variant 2** | **234914562** = `0x0E008302` |
| Idle empty | `CitylifeLogisticIdleEmpty` (30 · 43) | TransportIdle / Neutral / Variant omitted → **1** | `(13<<24)\|(131<<8)\|1` = **218137345** = `0x0D008301` |
| Idle full | `CitylifeLogisticIdleFull` (31 · 44) | TransportIdle / Neutral / **Variant 2** | **218137346** = `0x0D008302` |

*Variant omitted = 1* is the shipped default (`properties.xml` `GlobalConfig/SequenceEvents/ContainerValues`: item default `ActionTag Legacy`, `InfoTag LegacyIdle`, `Variant 1`; asset items inherit it). The four IDs are exactly the four `<SequenceID>`s of the production cart cfg `economy_market_cart_02.cfg`; all Roman/Celtic/Egypt logistic cart cfgs use the same four IDs. `1000/2000/6000/6001` are a different (ambient market-cart) set.

**What makes the cart look loaded** is entirely in the selected sequence's **Type-2 TrackElements** (`<Type>2</Type>`, `<StartTime>..<EndTime>`, `<Condition>mask</Condition>`), which OR `mask` into the render-condition record for that time window (job 101 behaviour: Type 2 ORs `i[e+0x10]` into `record+0x3c`). The mask is **per cfg**, not a fixed "loaded bit":
- `economy_market_cart_02.cfg` (Roman factory cart, unit asset 140887): Empty idle `218137345`: T2 `0..13333` condition **128** (Common03); Model3 (empty `hand_cart`, VISIBILITY 128) plays `handcart_idle_01`, driver Model0 anim24 (`transport_idle_handcart_01`) with transform 128. Empty walk `234914561`: T2 `0..1056` condition **4224** = 4096+128 (Common08 dust at +x, Common03); Model0 anim23, Model3 anim0 (`handcart_walk_01`), sound `89644`. Full idle `218137346`: T2 `0..13333` condition **32768** (Common11); Model2 (loaded `hand_cart`, VISIBILITY 32768) anim3 (`handcart_idle_loaded_01`), driver anim22 (`transport_idle_handcart-back_01`) with transform 32768; Files `vase_04`, `vase_10`, `basket_02_potatos` (VISIBILITY **32768**) visible. Full walk `234914562`: T2 `0..1207` **8224** = 8192+32 (Common09 dust at −x, Common01), T2 `0..1217` **32768** (Common11); Model0 anim25, Model2 anim2 (`handcart_walk_loaded_02`), sound `89644`; same three goods props visible via 32768.
- `roman_oxen_cart_rear_01.cfg` (trailer of unit asset 41672): Full idle `218137346` raises **32** + **128** (0..6381), Full walk `234914562` raises **64** + **8320**(8192+128); Files 14 goods props (barrels/amphoras/boxes/cloth) gated **128**; Empty idle/walk raise only 32 or 8256 and show no goods. Front cfg raises 32 (idle) or 4160=4096+64 (walk, wheels via ANIMATION_TRANSFORM 64); front itself has no goods.
- `celtic_donkey_cart_01_rear.cfg` / `_v02_rear.cfg`: goods gated **128**, raised only by Full events (idle `218137346`: 32+128; walk `234914562`: 64+8320); driver anim changes (a1→a2 / a3).
- `celtic_economy_market_oxen_carriage_01_rear.cfg` & `horse_carriage_ref.cfg`: Full idle raises **64**, Full walk **49472** = 32768+16384+256+64; goods gated **64** (some props also have an ANIMATION_TRANSFORM gated 32768).
- `egypt_market_cart_01.cfg` + `_animated.cfg`: same 4 IDs; Full idle **32768**, Full walk 8224 + 32768; goods gated 32768; empty sequences raise 128 / 4224.
- `transport_dromedary_01.cfg`: Full idle/walk raise **32** (Common01), which gates Model0 `dromedary_goods` and all 6 goods Files; Empty sequences raise **0** (no loaded pieces).
- Ambient `economy_market_cart_01.cfg` (Roman/Celtic) uses legacy IDs 1000/2000/6000/6001; goods gated 32768, only `6001` raises 32960 = 32768+128+64.

**Does the good choose what lies on it? No for the shipped carts.** The good has a `TransportGoodsType` field (`Product` block word `+0x78`, values Raw 0 / Intermediate 1 / Needs 2 / Material 3) and `FeedbackParametersGlobal` (2002022) maps type→condition `Raw→Common04(256)`, `Intermediate→Common05(512)`, `Needs→Common06(1024)`, `Material→Common07(2048)`. But **none of the 14 logistic/market cart cfgs gates any model/prop with 256/512/1024/2048** (only literal 256 appears inside `49472` of the Celtic carriage, gating nothing there); the cargo props are the same fixed set for every good and appear solely by the Full sequence's cfg-specific condition mask. The two visual variants (handcart vs ox cart) come from `UnitAssets` weights (140887 vs 41672, 50/50), also unrelated to the good.

### Address / byte table (what · viewer today · finds again)

| addr | what code does | viewer today | finds again |
|---|---|---|---|
| `0x14294bf00` (10331 B) | GlobalConfig value reader; reads `SequenceEvents` into **232 events at +0x168 stride 0x20** (vector of 12-B choices `{action word+0, info word+2, variant dword+4, prob+8}`, default 8 B at `+0x180` = action word+0x180, info word+0x182, variant byte+0x184); calls item parser `0x142949a00` for each named event | none (`rust/` has no SequenceEvents reader for this path) | string `"SequenceEvents"@0x14567da70`, asset `2001270`, `0x1e8976` |
| `0x142949a00` (1513 B) | `Sequences/Item/CFG_Sequence` parser; reads `ActionTag`→`0x1428dcab0` (action table), `InfoTag`→`0x1428dd060`, `Variant` via `0x140402180` keeping default when absent; also `<Default>` | none | tags via `0x142949830`/`0x1429495e0`; default Variant 1 in `properties.xml` `GlobalConfig/SequenceEvents/ContainerValues` |
| `0x14497a740` (1573 B) | generic SequenceEvent resolver: event index 0..231, choices at GlobalConfig `0x14294b4f0` (2001270)+`0x168+event*0x20`, cfg-membership filter via `0x1438efb60`→`0x143395220`, fallback Default `+0x18`; sentinel `0x00FFFFFF` | none | `2001270`, call `0x14294b4f0` @`0x14497aad9`, `+0x168` @`0x14497ab39` |
| `0x1438c3db0` (448 B) / `0x1438c3f70` (367 B) | unit event wrapper: fills filters (sequence hash set `0x1438efb60`, optional variant/gender filter from `arg5/arg7`), calls `0x14497a740`, writes packed CFG_Sequence (12 B: word info, byte action, byte variant, dword?) | none | call `0x14497a740` @`0x1438c403c`; filter pointers `0x1438efb20/b60/c20/c50` |
| `0x151093d70` (302 B) | applies an event id to a unit actor: optional remap event 2→4 if `b[actor+0x69]&2`; calls `0x1438c3db0`, then `0x143d61640` which stores packed id at actor `+0x60` and invokes vt13 when changed; camera distance gate 1225 (35²) | none | `0xc49304ab` constant @`0x147d89d63`, call `0x1438c3db0` @`0x151093e70` |
| `0x1438c40e0` (613 B) | cfg-aware event choice resolver used by spawn: reads GlobalConfig 2001270 event*0x20, iterates 12-B choices, tests model contains packed sequence via `0x143395220` (0x143395220→protected hash/convert), uses Default `+0x180..+0x184` if none; returns bool in al | none | call `0x1438c40e0` @`0x143d5ec32`, `2001270`=0x1e8976, choice words at `+2/+4`, default `+0x180/+0x182/+0x184` |
| `0x143d5ea10` (840 B) | slot 32 of vtable `0x145782848` (INTERNAL_Idle class, created case 14 @`0x143e2cc58`): when queued record `t6=q[arg1+0xa0]` has `b[t6+0x1a]!=0`, resolves **event 28** (`CitylifeLogisticWalkEmpty`) for model from `0x1510b3910(b[t6+0x19], areaId)`/`0x1510b9400`; if found picks walk=28, idle=30, else walk=2, idle=7; hands them + resolved choice to `0x143d3ac60` | none | bytes `0x143d5ec32 e8 a9 54 b6 ff`; `0x143d5ec37 41 bf 1c 00 00 00` (28); `0x143d5ec3d 00 41 b9 1e 00` (30); flag byte check @`0x143d5ebf2` |
| `0x143d3ac60` (107 B) | stores handler state: `b[+0x18]\|=4`, x/z→`+0x48`, yaw→`+0x50`, `w[+0x54]=arg4`, `w[+0x56]=arg5`, copies 12-B event choice→`+0x58` | none | bytes `0x143d3ac78 66 44 89 49 54`; `0x143d3ac82 66 89 41 56`; call `0x1510d73f0` @`0x143d3ac92` |
| `0x143d3aeb0` (52 B) | reads `w[handler+0x54]` (event id), loads actor `q[handler+0x10]`, calls `0x143d61740`→`0x151093d70(actor, eventId, 0)`, sets `b[handler+0x80]=1`, tail-jumps `0x150fca070` | none | bytes `0x143d3aeb4 0f b7 51 54`; call @`0x143d3aecc`; `c6 83 80 00 00 00 01` @`0x143d3aed3` |
| `0x143d419b0` (914 B) | spawns/attaches a unit actor for a behaviour handler: `q[actor+0x18]=q[arg5]` (handler), `b[actor+0x54]=arg4` (unit category), `q[actor+0x20]=arg1`, looks up traffic config `0x150cc8c30(q[F+0x50], ...)`, `0x15142c6e0` creates actor | none | call from `0x143d5ed03`; `arg4=b[t6+0x19]`; writes `0x143d41c6e b[rdi+54h]` |
| `0x143e2c810` (3164 B) | area behaviour factory by FeedbackBehaviour id (table `0x1433edef0` uses i[arg1+0x148]): case 12 `INTERNAL_TransportationStreet` → 0x220-B handler vtable `0x145783038` (`0x143d71110` ctor, slot0 `0x143d58430`); case 14 `INTERNAL_Idle` → 0xc0-B handler vtable `0x145782848` (`0x143d5ea10` slot32) | none | jump table `0x143E2D400` (dwords +0x140000000); case 12 @`0x143e2cdda`, case 14 @`0x143e2cc58`; vtables @`0x143e2cea9`/`0x143e2ccd6` |
| `0x14bae30a0` (451 B) | Transporter7 reader: `TransporterCapacity`→i[+0x10], `TransporterSpeed`→f[+0x14], `FeedbackType`→w[+0x18] via `0x14b6659d0`, `MinWagonCount`→i[+0x1c], `MaxWagonCount`→i[+0x20], `NewWagonThreshold`→i[+0x24]; no Loading/UnloadingTime | none | tags @`0x145664330/348/310/320/400/410`; properties defaults lines 8965-8971 (Cap 10, Speed 0.7, FactoryTransporter, Max 10, NewWagonThreshold 100) |
| `0x142779720` (3290 B) | Product block reader (prop 865): `TransportGoodsType` string→word `[+0x78]` via `0x1428e1f20` @`0x14277a1cc`; default inherited/properties Raw 0 | none (`rust/files` product facts ignore type) | string `0x1456472a0`, bytes @`0x14277a180..`; `0x1428e1f20` maps 4 names (`0x145670df0`) to 0..3 |
| `0x142909e00` (4151 B) | FeedbackParametersGlobal (2002022) reader: `TransportGoodsToRenderConditions` vector at `+0x4c0`, 4-B items `{TransportGood word, RenderCondition word}` via `0x14bd95fb0`; shipped asset: Raw→Common04 (first item lacks tag, inherits Raw), Intermediate→Common05, Needs→Common06, Material→Common07; **no readable consumer of +0x4c0 found** | none | string `0x14567a7d8`, loop `0x14290a952..ad8c`, asset `2002022` |
| `0x1424d9730` (536 B) | builds name→bit map for 32 conditions: starts bit 1, `rol`/shift each of 32 names table `0x145672F20` → Common01=32, Common02=64, Common03=128, Common04=256, Common05=512, Common06=1024, Common07=2048, Common08=4096, Common09=8192, Common10=16384, Common11=32768 | condition mask applied per job 101; cart SequenceEvents/pack not used | loop `0x1424d9900` (`call 0x144b284e0`, rotate bit), name table `0x145672F20` |

**Checked with shipped 117 data (2026-12-29):** `assets.xml` from `config.rda`: asset 2001270 `GlobalBalancing` has the four `CitylifeLogistic*` events (lines 178193–178238; Empty=no Variant, Full=Variant 2); `TrafficFeedbackClass` 2001289 `UnitAssets` = 140887 (50) + 41672 (50); 140887 `CfgPath economy_market_cart_02.cfg`; 41672 `roman_oxen_cart_front_01.cfg` + trailer `roman_oxen_cart_rear_01.cfg` (100, Stiffness 0); 140890 warehouse = 140889 (30, ox front+rear) + 140887; Celtic 141611/141613 → 141606 (ambient market cart), 141609 (donkey cart front + rear/v02 variants); Egypt 178660 → 178659 (`egypt_market_cart_01.cfg`), 185622 (`transport_dromedary_01.cfg`). `datasets.xml`: `SequenceEvent` indices 28/29/30/31 = `CitylifeLogisticWalkEmpty/WalkFull/IdleEmpty/IdleFull` (Ids 41–44); `FeedbackBehaviour` 12=`INTERNAL_TransportationStreet`, 14=`INTERNAL_Idle`; `FeedbackTransporterType` 0/1/2/9; `TransportGoodsType` 0..3 (Id 2428). `properties.xml`: `Transporter7` defaults (6 lines, no loading time); `Product.TransportGoodsType Raw`; `FeedbackParametersGlobal` container default `TransportGood Raw → ColorTransform` (overridden by 2002022's 4 items); `GlobalConfig/SequenceEvents/ContainerValues` Variant 1. 14 extracted cart cfgs parsed (economy_market_cart_02, roman_oxen_cart_front/rear, celtic donkey front/rear/v02_rear, celtic oxen carriage front/rear + horse ref, roman/celtic economy_market_cart_01, egypt cart + animated, dromedary): 0 model/file gates use bits 256/512/1024/2048; only literal 256 is in sequence condition 49472 (unused gate in that cfg). Product `TransportGoodsType`: 25 Intermediate, 50 Needs, 13 Material (Raw is default, not written).

**UNKNOWN:** (a) the code predicate that chooses **Full vs Empty from the cargo amount** is not in readable code: no readable caller passes events 29/31 to `0x1438c40e0`; `0x151093d70`'s callers outside the readable feedback class are protected (`0x14c20c381` obfuscated, `0x14e8a090e`, `0x15252dd86`); whether "Full" means cargo>0 (likely, since FactoryOutputs Amount=1 and TransporterCapacity=10) or cargo==capacity is **UNPROVEN**; (b) consumer that turns Product `TransportGoodsType` into Common04..07 on a feedback unit (FeedbackParametersGlobal `+0x4c0` copy is in protected `0x150cd4830`; no readable reader); (c) whether units outside these cart cfgs use Common04..07 for goods (not surveyed); (d) meaning of spawn record flags `b[t6+0x18]` (27 vs 2) and exact bus of `0x1510b3910`/`0x1510b9400`; (e) `0x145782848` slot 32 = `0x143d5ea10` proven, but whether its caller path is used for factory logistics or only ambient city-life carts (behaviour 12 handler is shared) is INFERRED.

**Leads checked:** confirmed 2026-12-29 — `Transporter7` reader `0x14bae30a0` fields/no loading time; asset 2001289 cart 50/50 (140887 `economy_market_cart_02.cfg`, 41672 `roman_oxen_cart_front_01.cfg`); job 101 packed ID formula `(action<<24)|(infoDatasetId<<8)|variant` and neutral dataset id 131 matches the four cart IDs; default Variant 1 from `properties.xml`; `feedback-actors-timing.md` §20 TransportGoodsToRenderConditions mapping and no readable consumer; GlobalConfig SequenceEvents layout 232×0x20 at +0x168. **WRONG/partial for 117** (old place: worktree `docs/shared/plans/show-effects-polish.md` S17, "last section", not present on main): the line "carts' .cfg files have the sequences 1000 (stands), 2000 (goes), 6000 and 6001; goods behind conditions (32, 64, 128, 160, 192)" describes only the **ambient market cart** `economy_market_cart_01.cfg` (and carriage ref); the logistic production carts use the four TransportIdle/TransportWalk Neutral **variant 1/2** IDs; 117 goods-show gates are 32768 (Common11), 128 (Common03), 64 (Common02), 32 (Common01) depending on cfg/front-rear; 160/192 occur in none of the 14 cfgs; "loaded not decoded" now = Variant 2 Full events vs Variant 1 Empty. Not carried from 1800: values 32/64/128/160/192, legacy 1000/2000/6000/6001 roles.

**Viewer today:** nothing in `rust/` or main `chain_scene.rs` reads these (grep found 0 hits for Transporter7/TransportWalk/CitylifeLogistic/TransportGoods*); `rust/app/src/chain_scene.rs` exists only in shows worktree and has no cart code yet. Scratch `job130` cleaned.
