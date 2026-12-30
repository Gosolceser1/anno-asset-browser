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
- [What the game lays on a drawn field (D13, Anno 117, read 2026-12-29 in today's exe with `short`, `code`, `bytes`, `run`)](#what-the-game-lays-on-a-drawn-field-d13-anno-117-read-2026-12-29-in-todays-exe-with-short-code-bytes-run)
- [Job 124 (Anno 117, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`texts_english.xml`/Lua bindings): what else decides whether a module may stand, beyond the radius — PROVEN unless marked](#job-124-anno-117-2026-12-29-installed-exe-raw-shortcodebytesabout--shipped-assetsxmltemplatesxmlpropertiesxmltexts_englishxmllua-bindings-what-else-decides-whether-a-module-may-stand-beyond-the-radius--proven-unless-marked)
- [Job 130 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped `assets.xml`/`datasets.xml`/`properties.xml`/`.cfg`; subagent 130A, parent raw-verified `0x14294bf00`, `0x143d5ea10`, `0x143d3ac60`, `0x1438c3db0`, `0x14497a740`, `0x151093d70`, `0x143e2c810`, bytes `0x143d5ec32`, `0x143d5ec3d`, `0x143d3ac78`, `0x143d3ac82`, about `CitylifeLogisticWalkFull`): when a building's cart counts as loaded — PROVEN in shipped data; exe paths below](#job-130-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallersfiles--shipped-assetsxmldatasetsxmlpropertiesxmlcfg-subagent-130a-parent-raw-verified-0x14294bf00-0x143d5ea10-0x143d3ac60-0x1438c3db0-0x14497a740-0x151093d70-0x143e2c810-bytes-0x143d5ec32-0x143d5ec3d-0x143d3ac78-0x143d3ac82-about-citylifelogisticwalkfull-when-a-buildings-cart-counts-as-loaded--proven-in-shipped-data-exe-paths-below)
- [Job 132 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped data; subagent 132A, parent raw-verified `0x143721430`, `0x143b24580`, `0x143b23e00`, `0x14371bfb0`, `0x143719e00`, `0x143754e30`, `0x1509957e0`, `0x14376fc20`, bytes `0x143721568`, `0x143b2491d`, `0x14371c04f`, `0x14371a068`, `0x14371a3a7`): who assigns consumers to a producing building — PROVEN unless marked](#job-132-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallersfiles--shipped-data-subagent-132a-parent-raw-verified-0x143721430-0x143b24580-0x143b23e00-0x14371bfb0-0x143719e00-0x143754e30-0x1509957e0-0x14376fc20-bytes-0x143721568-0x143b2491d-0x14371c04f-0x14371a068-0x14371a3a7-who-assigns-consumers-to-a-producing-building--proven-unless-marked)
- [Job 133 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped 117 `.ifo`; subagent 133A, parent raw-verified `0x143b30ac0`, `0x143b32e90`, `0x143387850`, `0x14f256ff0`, `0x1509f03d0`, `0x14339cde0`, `0x1433a0970`, bytes `0x143b30dc1`, `0x143b30dd2`, `0x143b30df7`, `0x143b30e86`, `0x143b3342c`, `0x143b33438`, `0x143b33466`, `0x143b33470`, `0x143b3347C`, `0x1509f05cc`): where a cart starts and stops at a building — PROVEN unless marked](#job-133-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallersfiles--shipped-117-ifo-subagent-133a-parent-raw-verified-0x143b30ac0-0x143b32e90-0x143387850-0x14f256ff0-0x1509f03d0-0x14339cde0-0x1433a0970-bytes-0x143b30dc1-0x143b30dd2-0x143b30df7-0x143b30e86-0x143b3342c-0x143b33438-0x143b33466-0x143b33470-0x143b3347c-0x1509f05cc-where-a-cart-starts-and-stops-at-a-building--proven-unless-marked)
- [Job 131 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped `assets.xml`/`properties.xml`/`datasets.xml`/`.cfg`; DeepSeek own trace, parent raw-verified `0x143d618a0`, `0x143d3cec0`, `0x143e4cf10`, `0x143e4c830`, `0x143d6e9c0`, `0x143b32e90`, bytes `0x143b32fac`, `0x143b32fb3`, `0x143d61a24`, `0x143d61a2b`, `0x143d61a34`, `0x143d61a69`, `0x143e4d224`, `0x143e4d232`, `0x143d3d000`, `0x143d3cfdc`, `0x14285a375`, `0x14285a397`, `0x142d10f20`, `0x142d10f25`, `0x143b334a1`, `0x143b33433`, table `0x1456590e8`): the unit of TransporterSpeed and what a road does to it — PROVEN unless marked](#job-131-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallersfiles--shipped-assetsxmlpropertiesxmldatasetsxmlcfg-deepseek-own-trace-parent-raw-verified-0x143d618a0-0x143d3cec0-0x143e4cf10-0x143e4c830-0x143d6e9c0-0x143b32e90-bytes-0x143b32fac-0x143b32fb3-0x143d61a24-0x143d61a2b-0x143d61a34-0x143d61a69-0x143e4d224-0x143e4d232-0x143d3d000-0x143d3cfdc-0x14285a375-0x14285a397-0x142d10f20-0x142d10f25-0x143b334a1-0x143b33433-table-0x1456590e8-the-unit-of-transporterspeed-and-what-a-road-does-to-it--proven-unless-marked)
- [Job 134 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates.xml`/`properties.xml`/datasets/texts; subagent 134A, parent raw-verified `0x143728695`, `0x14372be2c`, `0x14372995f`, bytes `66 83 f8 03` / `69 4d fc 0e 01 00 00` / `ba 83 6e 00 00`): how the Beehive FreeArea type counts its work area — PROVEN unless marked](#job-134-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesabout--shipped-assetsxmltemplatesxmlpropertiesxmldatasetstexts-subagent-134a-parent-raw-verified-0x143728695-0x14372be2c-0x14372995f-bytes-66-83-f8-03--69-4d-fc-0e-01-00-00--ba-83-6e-00-00-how-the-beehive-freearea-type-counts-its-work-area--proven-unless-marked)
- [Job 135 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about` + shipped `templates.xml`/`properties.xml`/`assets.xml`; subagent 135A, parent raw-verified `0x142ccbe88..beb6`, `0x142ccb33a..35b`, bytes `vmovss xmm3,[rsi+100h]` / `add rbx,-64h`): how a work-area tree grows, is felled and grows again — PROVEN unless marked](#job-135-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesabout--shipped-templatesxmlpropertiesxmlassetsxml-subagent-135a-parent-raw-verified-0x142ccbe88beb6-0x142ccb33a35b-bytes-vmovss-xmm3rsi100h--add-rbx-64h-how-a-work-area-tree-grows-is-felled-and-grows-again--proven-unless-marked)
- [Job 138 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`properties-meta.xml`): which buildings have modules with rules of their own — PROVEN unless marked](#job-138-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallers--shipped-assetsxmltemplatesxmlpropertiesxmlproperties-metaxml-which-buildings-have-modules-with-rules-of-their-own--proven-unless-marked)
- [Job 141 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs`/`pattern` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`properties-meta.xml`; subagent 141A, parent raw-verified `0x1435088c0`, `0x1435031b8`, `0x143501ae6`, `0x143501b65`, `0x1434fce80`, bytes `0x1435089a2`, `0x1435089f8`, `0x143508a50`, `0x143508a9e`): how the game picks the look and turn of a pasture or field piece — PROVEN unless marked](#job-141-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutcallersrefspattern--shipped-assetsxmltemplatesxmlpropertiesxmlproperties-metaxml-subagent-141a-parent-raw-verified-0x1435088c0-0x1435031b8-0x143501ae6-0x143501b65-0x1434fce80-bytes-0x1435089a2-0x1435089f8-0x143508a50-0x143508a9e-how-the-game-picks-the-look-and-turn-of-a-pasture-or-field-piece--proven-unless-marked)
- [Job 142: which pieces a slantwise field takes, and who shares its fence (Anno 117, 2026-12-29)](#job-142-which-pieces-a-slantwise-field-takes-and-who-shares-its-fence-anno-117-2026-12-29)
- [The looks of all modules (Anno 117, 2026-12-29, shipped assets, templates and `properties.xml`, read by `anno_files::modules`; job W31)](#the-looks-of-all-modules-anno-117-2026-12-29-shipped-assets-templates-and-propertiesxml-read-by-anno_filesmodules-job-w31)
- [Job 145 (Anno 117, 2026-12-29, installed `Anno117.exe`, build 390,386,168 B: raw `short`/`code`/`bytes`/`callers`/`refs`/`about` + shipped 117 `.ifo`/`assets.xml`/`templates.xml`; subagent 145A, parent raw-verified `0x143270c80` head, `0x1509f03d0`/`0x1509f05cc`, bytes `0x1509f05cc`, `0x143296c2b`, `0x143270fa4`, `0x143271591`): where a cart's way ends at the building it delivers to — PROVEN unless marked](#job-145-anno-117-2026-12-29-installed-anno117exe-build-390386168-b-raw-shortcodebytescallersrefsabout--shipped-117-ifoassetsxmltemplatesxml-subagent-145a-parent-raw-verified-0x143270c80-head-0x1509f03d00x1509f05cc-bytes-0x1509f05cc-0x143296c2b-0x143270fa4-0x143271591-where-a-carts-way-ends-at-the-building-it-delivers-to--proven-unless-marked)
- [Job 143 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers` + shipped `properties.xml`/`assets.xml`; subagent 143A, parent raw-verified bytes `0x143e4d232`, `0x1510fc748`, `0x143b3175f`, `0x1432721d4`, `0x143272209`, `0x143532b44`, `0x143532b91`, `0x142d10631`, `0x142d10f20`): who writes `handler+0xA8` and the whole formula of a cart's step — PROVEN unless marked](#job-143-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallers--shipped-propertiesxmlassetsxml-subagent-143a-parent-raw-verified-bytes-0x143e4d232-0x1510fc748-0x143b3175f-0x1432721d4-0x143272209-0x143532b44-0x143532b91-0x142d10631-0x142d10f20-who-writes-handler0xa8-and-the-whole-formula-of-a-carts-step--proven-unless-marked)
- [Job 147 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs` + shipped 117 `assets.xml`/`templates.xml`/`properties.xml`/`.cfg`/`.fc`; own work, scratch cleaned): how workers and animals come onto the fields of a farm in Anno 117 — PROVEN unless marked](#job-147-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutcallersrefs--shipped-117-assetsxmltemplatesxmlpropertiesxmlcfgfc-own-work-scratch-cleaned-how-workers-and-animals-come-onto-the-fields-of-a-farm-in-anno-117--proven-unless-marked)
- [Job 156 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `code`/`short`/`bytes`/`about`; own work): where a cart stops at a building turned by 45 degrees — the whole of `0x14226fdf0`](#job-156-anno-117-2026-12-29-installed-anno117exe-raw-codeshortbytesabout-own-work-where-a-cart-stops-at-a-building-turned-by-45-degrees--the-whole-of-0x14226fdf0)
- [Job 160 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped 117 `assets.xml`/`templates.xml`/`properties.xml`/silo cfgs/`.fc`; own work): which look a silo gets](#job-160-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefscallersfiles--shipped-117-assetsxmltemplatesxmlpropertiesxmlsilo-cfgsfc-own-work-which-look-a-silo-gets)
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
  - **`0x143605ef0`/`0x143605f60`/`0x1436000d0`:** `FarmType == 1` PlantFarm gate for irrigation/watered state (island water/field registry `0x142cf8910`/`0x1435f2220`); no placement/layout role. **(WRONG, 2026-12-29 — Job 147:** these three functions gate/start the PlantFarm **field-worker spawner** (`w[block+0x6c]==1` and host asset GUID in region `FarmFieldConfig` map `B+0xc180`; `0x143e2c810(...,10)` builds spawner vtable `0x1457819c0`; see Job 147 above), NOT irrigation/watered state; irrigation is `0x14373fea0` bit 26 separately.)**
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
  (`0x14b022300`: +0x14 of the field's record is the same and not 0, its number +0x10 is another): no fence between two of them. +0x14 is the number of the building that owns the field, whatever asset the field is ("Job 142", `0x14b02237b`; confirmed 2026-12-29). Until then ours asked for the same asset too: WRONG. That a pasture's ground and drawn fields do not count for each other is INFERRED.
- **Runs:** stretches in a row with the same side covered are one run, along +x, along +z, and on the slants towards -x. From its beginning the longest piece that has room is taken, again and again (`0x1426422e0`); among equally long ones the k-th for which `1 / k >= h`,
  `h = (hash & 0xffff) / 65535` of the tile of the island at which the run ended: all pieces of a run have the same `h`. Middle of a piece: beginning + (what is laid already + half its length) x way of one stretch (1 tile; 0.5 and 0.5 on a slant).
- **Turn** (the quaternion `(0, -sin h, 0, cos h)`, h half the angle: 1.5708, 3.1416, 0.7854, 2.3562, 1.1781, 2.7489, 0.3927, 1.9635 in the instructions' constants): covered above 180, below 0; left 90, right 270; slant from top right: parts 3, 2 covered 135, 0, 1 covered 315;
  slant from bottom right: 1, 2 covered 45, 0, 3 covered 225 degrees.

**The order of the files in a folder** (it decides which variant a number means): by name, letter by letter, the shorter one first. `0x142640ba0` lists them with `0x1482ef4b0`, which sorts by `0x1403afe70` (read by `checks`, the comparison confirmed 2026-12-29).

**`PathDiagonal`:** answered under "Job 142" and built there. 7 assets with `IsDirected` have such a folder (`modules_diagonal`).

**OPEN:** Bytes +0x4b, +0x59 of the folder's record: UNKNOWN (+0x59 fills a second list at +0x98 with tile, turn and variant).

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

Note (2026-12-29): `enum index` is the **place** in the `SequenceEvents` list used by the exe (`28..31`); the `dataset Id` column (`41..44`) is the XML `<Id>` only and is not the runtime index (same rule as the checks' WRONG mark below: the exe counts a dataset by place, not by Id).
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

**UNKNOWN:** (a) the code predicate that chooses **Full vs Empty from the cargo amount** is not in readable code: no readable caller passes events 29/31 to `0x1438c40e0`; `0x151093d70`'s callers outside the readable feedback class are protected (`0x14c20c381` obfuscated, `0x14e8a090e`, `0x15252dd86`); whether "Full" means cargo>0 (likely, since FactoryOutputs Amount=1 and TransporterCapacity=10) or cargo==capacity is **UNPROVEN** (**SOLVED, 2026-12-29: more than 0; head of this job**); (b) consumer that turns Product `TransportGoodsType` into Common04..07 on a feedback unit (FeedbackParametersGlobal `+0x4c0` copy is in protected `0x150cd4830`; no readable reader); (c) whether units outside these cart cfgs use Common04..07 for goods (not surveyed); (d) meaning of spawn record flags `b[t6+0x18]` (27 vs 2) and exact bus of `0x1510b3910`/`0x1510b9400`; (e) `0x145782848` slot 32 = `0x143d5ea10` proven, but whether its caller path is used for factory logistics or only ambient city-life carts (behaviour 12 handler is shared) is INFERRED.

**Leads checked:** confirmed 2026-12-29 — `Transporter7` reader `0x14bae30a0` fields/no loading time; asset 2001289 cart 50/50 (140887 `economy_market_cart_02.cfg`, 41672 `roman_oxen_cart_front_01.cfg`); job 101 packed ID formula `(action<<24)|(infoDatasetId<<8)|variant` and neutral dataset id 131 matches the four cart IDs; default Variant 1 from `properties.xml`; `feedback-actors-timing.md` §20 TransportGoodsToRenderConditions mapping and no readable consumer; GlobalConfig SequenceEvents layout 232×0x20 at +0x168. **WRONG/partial for 117** (old place: worktree `docs/shared/plans/show-effects-polish.md` S17, "last section", not present on main): the line "carts' .cfg files have the sequences 1000 (stands), 2000 (goes), 6000 and 6001; goods behind conditions (32, 64, 128, 160, 192)" describes only the **ambient market cart** `economy_market_cart_01.cfg` (and carriage ref); the logistic production carts use the four TransportIdle/TransportWalk Neutral **variant 1/2** IDs; 117 goods-show gates are 32768 (Common11), 128 (Common03), 64 (Common02), 32 (Common01) depending on cfg/front-rear; 160/192 occur in none of the 14 cfgs; "loaded not decoded" now = Variant 2 Full events vs Variant 1 Empty. Not carried from 1800: values 32/64/128/160/192, legacy 1000/2000/6000/6001 roles.

**Viewer today:** nothing in `rust/` or main `chain_scene.rs` reads these (grep found 0 hits for Transporter7/TransportWalk/CitylifeLogistic/TransportGoods*); `rust/app/src/chain_scene.rs` exists only in shows worktree and has no cart code yet. Scratch `job130` cleaned.

## Job 132 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped data; subagent 132A, parent raw-verified `0x143721430`, `0x143b24580`, `0x143b23e00`, `0x14371bfb0`, `0x143719e00`, `0x143754e30`, `0x1509957e0`, `0x14376fc20`, bytes `0x143721568`, `0x143b2491d`, `0x14371c04f`, `0x14371a068`, `0x14371a3a7`): who assigns consumers to a producing building — PROVEN unless marked

**Answer in short.** Not the building and not straight-line distance. The area economy's per-product **supply/demand matcher** (`0x1509957e0` → `0x143b23e00` → `0x143b24580`) matches each producer's reported **output rate** against consumers' reported **input rates** and writes the result into each producing factory with `rdgs::CPropertyFactory7::AddConsumerAssignment 0x143721430` (assigned consumers = vector `factory+0xe0..+0xf0`, 48-byte entries; log `AddConsumerAssignment {:016x} -> {}, size {}`). `AddConsumerAssignment` only stores/updates an entry.
- **Candidates / distance:** only consumers reachable through producer's **outgoing logistic connections** (`factory+0x58..+0x60`, 0x28-byte records written by `CreateOrUpdateOutgoingConnection 0x14371bfb0` for targets that have `CPropertyFactory7` 854). Each connection stores a travel **duration** (int64 ms) at `+0x20`, produced by `0x142c75730` → `0x14d2adfe0(targetRef, TransporterSpeed, 2)`; TransporterSpeed comes from `0x143754e30` (asset block `+0x14`, code fallback 0.25). No Euclidean distance/range test in this path.
- **Order:** matched greedily. Producers taken in order **(1) producers with connection count `+0x10 == 1` first, (2) then smallest duration first**. Consumers picked in order **(1) fewer remaining candidate producers first, (2) then smaller best-candidate duration first**. Ties keep list order (producers: host key ascending).
- **Sharing:** chunk `x = min(producer remaining supply, consumer remaining demand)` (float rates, goods/min) to first consumer in that order; only remainder goes to second. Assignments get `+0x18 = x`, `+0x1c = x` (quota), `+0x24 = x / Σx`. At delivery entry with largest quota `+0x1c` tried first; after subtracting delivered amount, negative quota redistributed to others by `+0x24`.
- **Consumer before warehouse — yes:** `TryStartDelivery 0x143719e00` tries assigned consumers (`factory+0xe0`) first and starts at most **one** consumer order per tick. Warehouses (`factory+0x38`, 56-byte entries built for target `Warehouse` 871 by `0x1502a3de0`) reached only if no consumer order can be made **and** either no consumer assignments or factory's own storage free space (`0x1509e20b0`) `<= 0`; with consumer assignments and free space `> 0` returns without using warehouses.

### Pipeline in order
1. **Rates per product:** `0x143721920` computes per-minute rates (job 109 formula; `60000/L_ms * Amount * P`). `0x143721e10 jmp 0x14ff31700` stores in `factory+0xc8` (output, arg4==0) or `+0xb0` (input, arg4!=0) and appends to per-product economy entry `r2 = 0x143026160([thread+0x1f0]+0x70, product)`: **consumers** `r2+8..+0x10` (0x28 B entries: `+0`, `+8` rate, `+0xc` remaining, `+0x10` candidate vector), **producers** `r2+0x20..+0x28` (0x30 B entries: `+0`, `+8` rate, `+0xc` remaining, `+0x10` connection count, `+0x18` allocation vector); `r2+4` = product id. Sets dirty `b[r2]=1` and calls `0x1509957e0(r2)` (`0x14ff31930`).
2. **Flush:** `0x1509957e0` (also called by tick `0x143025f10` over map node list) cleans dead entries via `0x143b3b980`/`0x143b3bc40` (internals UNKNOWN) then calls `0x143b23e00`; clears `b[r2]=0`.
3. **Build candidates (`0x143b23e00`, 1089 B):** sorts producer list ascending by host key `q[q[factory]+8]+0x80` (`0x143b3c800`, threshold 32 then `0x143b3cca0`); resets every remaining to its rate. For each producer entry, walks `factory+0x58..+0x60` outgoing connection records (0x28 B), resolves target `Factory7` 854, and `0x143b24250` appends `{producer index u64, connection duration qword}` to matching consumer entry's candidate vector; increments producer count `+0x10`.
4. **Match (`0x143b24580`, 1373 B):** repeat while selector `0x150995cd0` (thunk `0x143b243c0`, `E9 0B 19 E7 0C`) returns a consumer: sorts `r2+8` with comparator `0x143b3c170` and returns first entry with demand `> 0.001` (float `0x3a83126f` @`0x146be2298`) and non-empty candidates. Pop **last** candidate (preferred producer), `x = min(producer.remaining, consumer.remaining)`, subtract both, append `{consumer factory ptr, x}` to producer's allocation vector; if consumer satisfied clear its candidates; if producer exhausted erase its index from all consumers' vectors.
5. **Write assignments (`0x143b24580` at `0x143b2491d E8 0E CB BF FF` call `0x143721430`):** marks all old `factory+0xe0` entries `+0x28=1`; calls `AddConsumerAssignment(producerFactory,&item,productId,x)` for each allocation; erases marked entries; computes `T = Σ f[entry+0x18]` and if `T > 0.001` sets `f[entry+0x24] = f[entry+0x18] / T`. Entry layout: `+0` consumer Factory7 ptr, `+8` target 64-bit object key, `+0x10` target host ptr, `+0x18` amount, `+0x1c` remaining quota, `+0x20` product id, `+0x24` share, `+0x28` remove flag. `AddConsumerAssignment` skips non-positive amount (`vcomiss` 0 against arg4 at `0x143721478..9c`), updates existing target (sets `+0x28=0`, `+0x18=x`) or creates one with `+0x18=+0x1c=x`, `+0x20=productId`, `+0x24=0`, sets `b[factory+0xf8]=1` (`0x143721568 C5 FA 11 42 18`).
6. **Connections (`CreateOrUpdateOutgoingConnection 0x14371bfb0`, 1616 B, vtable `0x14572cfc8` slot 0):** resolves producer LogisticNode 859; `f3 = 0x143754e30` (TransporterSpeed, default 0.25); `r4 = 0x142c75730` = jmp `0x14d2adfe0(targetRef, f3, 2)` (duration qword, ms, used as ms at `0x1437182c0`); builds 0x28-byte record `{source ref +0, target ref +0x10, duration +0x20}` (`0x143b26250`) in `factory+0x58`. If target also has `Warehouse` 871 adds 0x38-byte entry to `factory+0x38` (`0x1502a3de0`, sets `+0x28=0`, `+0x30=0`). `RemoveOutgoingConnection 0x14371c600` removes both. `0x14371c04f E8 DC 8D 03 00` = call `0x143754e30`.

### Order / distance / sharing formulas whole
- **Candidate producer array (`0x150a41120`, called at `0x143b24131`):** for consumer candidate item `A`/`B`, `k(A)=i[r2+0x20 + A.idx*48 + 0x10]` (producer connection count), `v(A)=q[A+8]` (duration ms). Array sorted **descending** by `v`, except any element with `k == 1` kept/placed at the **end** (comparator: equal `k`: `v(B) > v(A)` goes before; `k(B)==1`: stay after; `k(A)==1`: B goes before; otherwise by `v`). Allocation pops from end, so selected order: 1) `k==1` producers smallest `v` first; 2) other producers smallest `v` first; ties producer list order (host key ascending). Range `k>=1`, `v` = pathfinder duration (qword ms; pathfinder internals/unit beyond ms UNKNOWN).
- **Consumer order (`0x150995cd0` sorting `r2+8` with `0x143b3c170`, every chunk):** for consumer entry `C`, demand `d=f[C+0xc]`, candidate count `n=(q[C+0x18]-q[C+0x10])/16`, best value `v=q[q[C+0x18]-8]` (last candidate = popped first). Order: `d <= 0.001` entries first (selector skips); then positive `d`: smaller `n` first; equal `n`: smaller `v` first; equal: keep insertion order from `0x14ff31700`.
- **Matching amount:** `x = min(S_k.remaining, C_i.remaining)` (float rates goods/min; P_target rates from `0x143721920`, range >=0; epsilon 0.001).
- **Rate split between two consumers:** greedy water-fill in that order; **no proportional split of scarce rate**. If supply `S` consumed by `C1, C2`: `x1=min(S,d1)`, `S'=S-x1`, `x2=min(S',d2)`; later consumers only remainder. Example `S=10/min`, `d1=d2=6` → `x1=6`, `x2=4`; assignments `6` and `4` goods/min, shares `0.6`/`0.4`.
- **Delivery order (`0x14376fc20`, 916 B, run when `b[factory+0xf8]!=0`):** entry `B` precedes `A` iff `f[B+0x1c] > f[A+0x1c]`; if equal iff object key at `entry+8` numerically smaller. TryStartDelivery iterates largest remaining quota `+0x1c` first, oldest key tie.
- **Quota update after consumer order starts (state 4, amount `m=int(result+4)`):** entry `i`: `r = f[i+0x1c] - m`. If `r < 0`: every other `j`: `f[j+0x1c] += (f[j+0x24]/f[i+0x24]) * (-r)`; `f[i+0x1c]=0`. Set `b[factory+0xf8]=1`. If every entry now `f[+0x1c] <= 0`: reset all `f[+0x1c]=f[+0x18]`, set `b[factory+0xf8]=1`.
- **Delivered amount inside `0x14371ac30`:** target Pausable (410) `i[+0x10]!=0` → state 1 (`0x14371b06b`); missing target/LogisticNode → state 0; no transporter from `0x150036e20` → state 3 (`0x14371af07`); amount `<=0` → state 2 (`0x14371b062`); success state 4 (`0x14371b020`). Output-product cap from `0x1437182c0(sourceFactory, product, D)` with `D=q[connection+0x20]` ms:
  - if `P=f[factory+0x1c8] <= 0` → return storage available (`0x1509ded50` type 45);
  - `L=q[factory+0x1d0]` (ms, `CycleTime*1000`), `T=trunc_i32(L/P)` ms;
  - `progress = b[factory+0x138] ? (L - f[factory+0x13c])/L : 0`;
  - `x=trunc_i32((1-progress)*T)`; `n=(D >= x ? 1 : 0) + (D < x ? D : D-x)/T` (integer div; outputs completing in D ms);
  - `cap=min(available + n*i[factory+0x164], capacity)` (`available=0x1509ded50` type45 = storage amount − outgoing reservations; `capacity=0x1509df790` = `i[storageEntry+0x1c]`).
  - `0x14371ac30` then uses `amount = s_68 - cap + home_10` (`s_68` = target `0x1509e20b0` value; `home_10` = target `i[+0x20] − reserved`; field names free/available INFERRED from storage accessors), caps `min(amount,arg6)` (`arg6` from `0x1509df790(source)` at `0x143719f4a`) at `0x14371af54..6a`, then `AddTransportOrder 0x150a013b0` (thunk `0x143b31e50` at `0x14371afed`) and `CAreaTransporterManager::HandOverTransport 0x14308c790` (`0x14371b01b`).

### Consumer or warehouse first (`TryStartDelivery 0x143719e00`, 3631 B, called every Factory7 tick at `0x143717e98`)
1. Gates: output product nonzero, `TeleportProducedGoodsIntoAreaStorage` (`FactoryBase.b[+0x60]`) == 0, `0x1509ded50(node+0x18,product,45) > 0`, Product block `0x14277a5d0(product)` word `+0x3e == 1`.
2. **Assigned consumers first** (`factory+0xe0..+0xe8`; `0x14371a068 4D 8B BE E0 00 00 00`): each entry matches outgoing connection (`ObjectID` compare at `0x14371a0a0..d7`); if found calls `0x14371ac30(factory,&result,&rec+0x10,rec+0x20,product,cap)`. State 4 → quota update and **exit consumer loop**; state 2 → next consumer; any other state → exit consumer loop. So **at most one consumer transport order per tick**; state 4 ends consumer pass.
3. **Warehouse gate:** re-read `A=0x1509ded50(node+0x18,product,45)`; if `A<=0` return. Read `F=0x1509ac1e0` → `0x1509e20b0(node+0x18,product,45) = i[+0x1c] - i[+0x20] - Σ_{items at +0x28 stride 0x28} i[item+0x20]` (capacity − amount − incoming reservations = free space; field names INFERRED, formula PROVEN). If `F > 0` and `factory+0xe0 != factory+0xe8` (any consumer assignments) → **return: no warehouse delivery** (`0x14371a3a7..b5`: bytes `49 8b 86 e8 00 00 00 49 39 86 e0 00`).
4. **Warehouses only then** (`0x14371a3bb`): calls `0x14380c090(factory+0x38,0)` (re-evaluates each 0x38-byte warehouse entry, sets usable flag `b[entry+0x28]` and ETA `q[entry+0x30] = 0x14380add0(...) + base`, sorts usable first / ETA ascending via `0x143858dd0`, throttled 1000 ms), logs `0x143765350`, then calls `0x14371b090(factory,entry,product,A)` per entry while stock remains. `0x14371b090` skips `b[entry+0x28]!=0`, queries LogisticNode slot 28 `q[+0x1b8]`, computes `min(source available, target available)`, creates transporter (`0x150043ee0`/`0x150036e20`), orders `AddTransportOrder 0x150a013b0` with product `i[factory+0x160]` and amount, `HandOverTransport 0x14308c790`.
- So with consumer assignments and free source storage (`F>0`), warehouses not used at all; overflow-only when source storage full (`F<=0`), or normal path when no consumer assignments. Consumers always checked before warehouses in a tick.

### Address / byte table (what · viewer today · finds again)

| addr (bytes) | what code does | viewer today | finds again |
|---|---|---|---|
| `0x143721430` (`0x1437214a2 48 8D 99 E0 00 00 00 lea rbx,[rcx+0E0h]`; `0x143721568 c5 fa 11 42 18 vmovss [rdx+18h],xmm0`; `0x143721579 89 42 20 mov [rdx+20h],eax`) | `CPropertyFactory7::AddConsumerAssignment`: add/update 48-byte assigned-consumer entry in `factory+0xe0`, skips `amount <= 0`, logs target/count/product, sets `b[+0xf8]=1` | not used; `chain_scene.rs` (shows worktree only) lays out buildings and puts deliverers behind takers by its own rule (lines 1-5) | name string `rdgs::CPropertyFactory7::AddConsumerAssignment` `0x145753640`, log `0x145753610`, source `PropertyFactory7.cpp` line 3983, call `0x143b2491d E8 0E CB BF FF` |
| `0x14ff31700` (`0x143721e10 E9 EB F8 80 0C jmp`) | submits per-product rates into area economy map (`[thread+0x1f0]+0x70`): arg4!=0 → consumer list `+8` (0x28 B), arg4==0 → producer list `+0x20` (0x30 B), marks dirty and calls `0x1509957e0` at `0x14ff31930` | not used | callers `0x143721920`/`0x14fef265e`; `0x1500b99e0((arg4?176:200)+factory, product)`; call `0x143026160` at `0x14ff317da` |
| `0x1509957e0` (252 B; `0x1509958bf call 0x143b23e00`) | per-product economy flusher: cleans dead entries, calls matcher `0x143b23e00`, clears dirty `b[+0]` | not used | callers `0x143025f10` (tick table `0x1457072d8` slot 0) and `0x14ff31930`; fields `arg1+{0b 8q 10q 20q 28q}` |
| `0x143b23e00` (1089 B; `0x143b23e9a E8 61 89 01 00 call 0x143b3c800`; `0x143b24083 call 0x143b24250`) | sorts producer list by host key, resets rates, walks each producer's `+0x58` outgoing connections, fills consumers' candidate vectors `{producerIndex, duration}` and counts `+0x10` | not used | call from `0x1509958bf`; unique calls `0x143b3c800`, `0x143b24250`, `0x143b24580` at `0x143b2422d` |
| `0x143b24580` (1373 B; `0x143b2491d E8 0E CB BF FF call 0x143721430`; `0x143b24a20 C5 EA 58 50 18 vaddss xmm2,xmm2,[rax+18h]`; `0x143b24a75 C5 FA 5E CA vdivss xmm1,xmm0,xmm2`) | greedy matcher: selector loop, `min` chunks, allocation vectors, add/erase assignments, normalized share `+0x24 = +0x18/Σ`, refreshes consumer rates (`0x14ff13940`) | not used | call `0x143b2422d`; epsilon `0x3a83126f` @`0x146be2298`; calls `0x143721430` and `0x150995cd0` (via `0x143b243c0`) |
| `0x143b3c170` (insertion sort) | consumer comparator: zero demand first, then fewer candidate producers, then smaller last-candidate duration; stable ties | not used | called by `0x150995cd0` at `0x150995d2e`, `0x143b3c700`, `0x143b40430` |
| `0x150a41120` (`0x150a411a9 83 F8 01 cmp eax,1`; `0x150a411ae 41 83 F8 01 cmp r8d,1`; `0x150a411b4 4C 3B 5E 08 cmp r11,[rsi+8]`) | candidate producer comparator: duration descending, `count==1` producers pushed last so popped first | not used | call `0x143b23e00` at `0x143b24131`; called `0x150a41120` in `0x143b3bf10` |
| `0x143b243c0` (`E9 0B 19 E7 0C jmp 0x150995cd0`) / `0x150995cd0` (`0x143b3c170` call at `0x150995d2e`, scan `0x150995e0a..e90`) | sorts consumer list and returns first eligibility (demand > 0.001 and candidates non-empty) | not used | thunk bytes `E9 0B 19 E7 0C`; callers `0x143b23e50`, `0x143b245c6`, `0x143b24819` |
| `0x14371bfb0` (1616 B; `0x14371c04f E8 DC 8D 03 00 call 0x143754e30`; `0x14371c061 E8 CA 96 55 FF call 0x142c75730`; `0x14371c5d1 call 0x1502a3de0`) | `CreateOrUpdateOutgoingConnection`: builds/updates producer connection `{source,target,duration}` in `+0x58`, warehouse entry in `+0x38`; removes via `0x14371c600` | not used | vtable `0x14572cfc8` slot 0 (`refs 0x14572cfc8`); log `Added or updated connection between` `0x1457475b0` |
| `0x143754e30` (93 B; returns `f[r3+0x14]`, else 0.25) | gets TransporterSpeed from transporter asset block `0x14c7684e0` resolved from LogisticNode block `0x142a1dc10` field `+0x14` (TransporterAsset id); fallback 0.25 | not used | reader `0x14bae30a0` stores tag `TransporterSpeed` into `[arg1+0x14]`; constant 0.25 @`0x1463239d4` |
| `0x142c75730` (`e9 ab 88 63 0a` jmp `0x14d2adfe0`) / `0x14d2adfe0` | pathfinder duration: `(targetRef, TransporterSpeed, 2)` → int64 ms stored at connection `+0x20`, logged `duration` | not used | thunk bytes `E9 AB 88 63 0A`; body inside obfuscated `0x14d2abf5f` (18801 B, internals UNKNOWN); caller `0x14371c061` |
| `0x143b26250` (`0x143b2627f q[arg1+8]=q[arg2+8]`; `0x143b2629b q[arg1+0x20]=q[arg4]`) | constructs 0x28-byte connection record: source ref +0, target ref +0x10, duration +0x20; notifies LogisticNode `0x1500b42d0` | not used | callers `0x14371bfb0` (`0x14371c49e`), `0x1502a3de0` (`0x1502a3e6e`) |
| `0x143719e00` (3631 B; `0x14371a068 4d 8b be e0 00 00 00 mov r15,[r14+0E0h]`; `0x14371a1be E8 6D 0A 00 00 call 0x14371ac30`; `0x14371a446 E8 45 0C 00 00 call 0x14371b090`) | `TryStartDelivery`: consumer pass first (0xe0), state 4 ends loop; free-space/consumer gate; warehouse pass (0x38) second | not used | tick call `0x143717e98`; logs `0x145753b08`/`0x145753c00`/`0x145753b70`; string `TryStartDelivery to Warehouse` `0x145753c00` |
| `0x14371ac30` (`0x14371acd3 BA 9A 01 00 00 mov edx,19Ah`; `0x14371aec2 E8 F9 D3 FF FF call 0x1437182c0`; `0x14371afed E8 5E 6E 41 00 call 0x143b31e50`; `0x14371b020 41 C7 06 04 00 00 00 mov dword [r14],4`) | consumer delivery: target Pausable(410) gate, source `0x1437182c0` cap using connection duration D, target storage terms, transporter creation, `AddTransportOrder`/`HandOverTransport`, result state/amount | not used | property id `0x19A` (Pausable); thunk `0x143b31e50` → `0x150a013b0`; states `0x14371b020`, `0x14371af07` (3), `0x14371b062` (2), `0x14371b06b` (1) |
| `0x1437182c0` (`0x143718332 C5 F2 5E C0 vdivss xmm0,xmm1,xmm0`; `0x143718340 C4 61 FA 2C F0 vcvttss2si r14,xmm0`; `0x1437183c7 0F AF AF 64 01 00 00 imul ebp,[rdi+164h]`) | output cap during travel duration D: `T=L/P`, cycles in D, `available + n*outputAmount` capped at capacity | not used | call `0x14371aec2`; constants 1 @`0x146323cb0`, reads `arg5` duration (saved r9 @`0x14371ac35`) |
| `0x14376fc20` (916 B; `0x14376fce0 C5 F8 2E D0 vucomiss xmm2,xmm0`; `0x14376fd34 49 3B FA cmp rdi,r10`) | sorts 48-byte assigned-consumer entries for delivery: quota `+0x1c` descending, tie object key `+8` ascending | not used | call `0x143719fa3`; callers `0x14376ffc0`, `0x1437743b0`; values `+0x1c` (f), `+8` (u64 key) |
| `0x14371b090` (`0x14371b0e9 call 0x1437657a0`; `0x14371b0f3 41 80 7D 28 00 cmp byte [r13+28h],0`; `0x14371b1ed call 0x143b31e50`) | `TryStartWarehouseDelivery`: skips disabled `+0x28!=0`, min(source available,target available), transporter create, `AddTransportOrder`, `HandOverTransport` | not used | call `0x14371a446`; log `0x145753980` |
| `0x14380c090` (`0x14380c2df call 0x14380add0`; comparator `0x143858dd0` @`0x143858e50..e55`) | rebuilds warehouse entries' usable flag/ETA and sorts by flag `+0x28` (0 first) then ETA `+0x30` ascending, throttled 1 s unless arg2≠0 | not used | call `0x14371a3c1`; call `0x14371b78c`; constant 1000 `+0x3e8`; call `0x1437c4a40`/`0x142a1dc10`/`0x150030f00`/`0x14380add0` |
| `0x1509ded50` / `0x1509df790` / `0x1509e20b0` / `0x1509ac1e0` (thunks `0x143b2b020`, `0x143b2b1f0`, `0x143b2b420`, `0x143b25190`) | LogisticNode storage queries: ded50=type45 `amount − reserved`; df790=capacity `i[+0x1c]`; e20b0=capacity − amount − incoming reserved; ac1e0=host LogisticNode wrapper | not used | type `45` (`2Dh`) at call sites; FNV-1a hash of product in `0x1509ded50` (`0x143b2b020` call) |
| `0x14371a2aa..316` | quota subtract/redistribution/reset logic for consumer assignments | not used | `0x14371a2aa` loop; share `+0x24`; reset `+0x18` → `+0x1c` |

**Checked with shipped 117 data:** `both about TransporterSpeed`/`about Transporter7`: 117 `properties.xml` `Transporter7` defaults `TransporterSpeed 0.7` line 8967 (`TransporterCapacity 10`, no loading time); only assets using `Transporter7` are 1010104/1010105 (balanced transporters, no overrides); template `Transporter` line 24393. Code fallback in `0x143754e30` = 0.25 if block missing. `about MaxTransporterRange`: 109 assets (`30`×87, `40`×16, `70`×3, `80`×2, `45`×1); `TransporterRangeEffectivePercentage` 50 default / 76×14 templates; **not read** in connection creation, matching or TryStartDelivery (UNKNOWN readers). `about AddConsumerAssignment`: not in settings/text; 117 exe has `rdgs::CPropertyFactory7::AddConsumerAssignment 0x145753640` (log string `0x145753610`), 117's own, not copied from 1800's `0x140d52f00`. `about Transporter7` property reader 117 `0x14bae30a0` (451 B): `TransporterSpeed` → `[arg1+0x14]` by `0x14042e8e0`; confirmed today.

**UNKNOWN:** body of pathfinder `0x14d2adfe0` (inside obfuscated `0x14d2abf5f`, 18801 B): path metric/distance→ms conversion, road-type effect; we only prove returned qword is used as duration in ms and its order role. Clean-up `0x143b3b980`, `0x143b3bc40`, `0x150a45e00`, `0x150a44950` (dead-entry removal in `0x1509957e0`). Exact reader/caller of `CreateOrUpdateOutgoingConnection 0x14371bfb0` (vtable `0x14572cfc8` slot 0; no direct call found, indirect invoker UNKNOWN) and how logistic graph decides when a connection exists/disconnects. Semantic names of storage fields (`+0x1c`, `+0x20`, reservation vectors `+0x28`/`+0x40`); formulas proven, labels capacity/amount/free space/available INFERRED from log strings/use. Why `0x14371ac30` forms amount `s_68 - s_64 + home_10` (literal proven; economic meaning UNKNOWN). Who reads `MaxTransporterRange`, `OverrideTransporterRange`, `TransporterRangeEffectivePercentage` (`+0x62/+0x64/+0x68`). Why untaken entries with `b[+0x28]` flag semantics on warehouse connections (0 tried, 1 skipped) — name/meaning UNKNOWN beyond behaviour.

**Leads confirmed / WRONG:** confirmed 2026-12-29 — 117 has its own `CPropertyFactory7::AddConsumerAssignment 0x143721430`, called only from `0x143b24580` at `0x143b2491d`; writes 48-byte entries at `factory+0xe0`; log `TryStartDelivery to consumer: Assigned consumers {}, target ..., m_RemainingAmount {}, HasConnection: {}` @`0x143764f80` belongs to `factory+0xe0`; log `TryStartWarehouseDelivery: ...` @`0x1437657a0` belongs to `factory+0x38`. `Transporter7` default 0.7 and reader `0x14bae30a0` (+0x14 TransporterSpeed) confirmed. `0x14371bfb0` vtable `0x14572cfc8` slot 0 writes outgoing connections `+0x58` (target Factory7 854) and warehouse entries `+0x38` (target Warehouse 871). **WRONG, 2026-12-29 (job 132), old place `docs/shared/fixes/assets-and-packages.md` job 109 (c):** reversed `factory+0xe0`/`factory+0x38` roles (marked at old lines); `0x14371b090` is TryStartWarehouseDelivery, consumer delivery is `0x14371ac30`; warehouse connection creation linkage `+0xe0`/`+0x38` now traced. 1800 `AddConsumerAssignment 0x140d52f00` is 1800 only, not carried into 117. Viewer: nothing in `rust/` uses these; `chain_scene.rs` in shows worktree only. Scratch `job132` cleaned (removed).

## Job 133 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped 117 `.ifo`; subagent 133A, parent raw-verified `0x143b30ac0`, `0x143b32e90`, `0x143387850`, `0x14f256ff0`, `0x1509f03d0`, `0x14339cde0`, `0x1433a0970`, bytes `0x143b30dc1`, `0x143b30dd2`, `0x143b30df7`, `0x143b30e86`, `0x143b3342c`, `0x143b33438`, `0x143b33466`, `0x143b33470`, `0x143b3347C`, `0x1509f05cc`): where a cart starts and stops at a building — PROVEN unless marked

**Short answer.** The place is not a settings tag. It is the **`transporter_spawn` Dummy in the building model's `.ifo`** (`<Dummy><Name>transporter_spawn</Name>`), **350 files / 350 occurrences** (one per file; `.ifo` only, `about transporter_spawn`). In 117 the exact string is **`0x14576eec8`** (len `0x11`), referenced at exactly two instructions (`refs 0x14576eec8`):
- **`0x143b30ac0`** — CTransporter owner-spawn helper: owner building's spawn **x,z** (world tiles), stored as CTransporter `CurrentFeedbackPosition` `+0x98`.
- **`0x143b32e90`** — CTransporter move-order builder: reads dummy **yaw** (world yaw `[0,2π)`) into move-order struct `M+0x1C`; x/z not used there.
Both read it through generic dummy lookup **`0x143387850`**, transforming local `.ifo` Position/Rotation to world (`0x14f256ff0`). **NOT carried from Anno 1800:** 117 readers are its own addresses; 117 has an extra **TileConnector (comp 364) 66 % branch** before the dummy in `0x143b30ac0`, and keeps dummy yaw (1800 discarded it). 1800's `0x1410fd4c0` is not a 117 function (in today's 117 exe that address lies inside unrelated `0x1410fd3e0`, 473 B).

### Call chain (117, today's exe)
- **CTransporter** (`rdgs::CTransporter`, vtable `0x145750298` written by ctor `0x1509ee3f0` at `0x1509ee411`; save reader slot 1 = `0x143b30040` with named fields): ctor `0x1509ee3f0` calls `0x143b30ac0(&tmp, this+0x18 /*Owner ref*/)` at `0x1509ee48f`, stores 8 bytes `x,z` into `this+0x98` (`CurrentFeedbackPosition`) at `0x1509ee49e`. Same store in `0x1509eefc0` (`0x1509ef039` call, `0x1509ef042` store) and `0x150a11c80` (`0x150a11ceb` call, `0x150a11cfb` store). `about CurrentFeedbackPosition`: 117 `0x143b30040` → `[arg1+0x98]` by `0x1433122b0`; save site `0x143b30385` calls `0x14f03b260`.
- **`0x143b30ac0(outXZ, ownerRef)`** (1195 B, 6 parts; 3 callers: `0x1509ee3f0`, `0x1509eefc0`, `0x150a11c80`):
  1. `0x143b30ad9 call 0x1437c4a40(ownerRef)` validates owner ref (resolve via `0x1437c4d20`: saved/cell id `ref+0`..`+6`, cached entity `q[ref+8]`, cell resolve `0x142d47820`); invalid → `0x143b30f4f` writes `(0,0)`.
  2. Reads TLS cell `q[TLS0+0x1F0]` (`0x143b30af8`) and `cell+0xC8` (`0x143b30b05`); either 0 → `(0,0)` (`0x143b30f4f`).
  3. **TileConnector 66 % branch** (taken only if all pass; else falls to step 4 at `0x143b30d9b`): `b[area+0x50]!=0`, `w[area+0x5C]==1`, `0x14304d9d0(area+0x70, &{i[area+0x60],i[area+0x64]}, &{int(entityX),int(entityZ)}, arg4)` true (bitmap grid test), entity has component **364 (`0x16C`) TileConnector** (`vt2(364,1)` at `0x143b30bd1`, `BA 6C 01 00 00` at `0x143b30bbf`), `0x143668b10(comp,0)` true, and one entry of `0x1436674d0(comp,0)` (12-byte entries `{int x, int y, ?}`; set 0 named `marsh_street_connector` by `0x143667560`) is found in map `q[q[cell+0x140]+0x58]` (sentinel `+0x1F0`, buckets `+0x200`, mask `+0x218`, node keys `i[node+0x10/+0x14]=round(x)*2+1, round(y)*2+1`). Formula at `0x143b30ec3..0x143b30ee4`, factor `0.660000026` @`0x146323b6c`: `x' = ox + 0.66·(fx+0.5 − ox)`, `z' = oz + 0.66·(fy+0.5 − oz)` where `ox=f[entity+0x9C]`, `oz=f[entity+0xA4]` (owner world position, tiles), `(fx,fy)` = connector cell ints; range interpolated origin→cell centre.
  4. **Dummy branch**: `0x143b30dc1 48 8D 05 00 E1 C3 01 lea rax,[0x14576eec8]`; `0x143b30dd2 48 C7 44 24 48 11 00 00 00` len `0x11`; `0x143b30df7 e8 54 6a 85 ff call 0x143387850(entity,&out,&"transporter_spawn",0,0,0)`; test `0x143b30dfc 38 9C 24 8C 00 00 00` (`out+0x2C != 0`); found → `x=f[out+0]`, `z=f[out+8]` (`0x143b30f3c C5 FA 10 44 24 60`, `0x143b30f42 C5 FA 10 4C 24 68`, stores `0x143b30f0a`/`0x143b30f48`), y dropped.
  5. **Fallback if no dummy**: component **403** (`0x143b30e86 ba 93 01 00 00 mov edx,193h` → `vt2(403,0)`, `0x143b30ea9 call 0x143761310`) → x,z (y dropped); else entity `+0x9C/+0xA4` (`0x143b30f23..f31`).
- **`0x143b32e90(this, &path+0x48, f[this+0x60], &arg4, &arg5)`** (1897 B; 3 callers `0x1509eefc0` @`0x1509ef210`, `0x150a14f90` @`0x150a15122`, `0x150a19450` @`0x150a195d0`): builds move-order struct `M` at `[rbp-0x38]`: `M+0` = `TransporterSpeed` `f[block+0x14]` else `0.25` (`0x1463239d4`); `M+0x18` flags; `M+0x20/+0x28` = waypoint refs from `this+0x30` (stride `0x68`); `M+0x30` word carries FeedbackType `w[block+0x18]`; `M+8/+0x10` = two qwords from args 4/5. At `0x143b3341a call 0x1437c4a40(this+0x18)` (Owner valid) → `0x143b33427 call 0x1437c49d0(this+0x18)` (entity) → `0x143b3342c 48 8D 0D 95 BA C3 01 lea rcx,[0x14576eec8]`; `0x143b33438 48 C7 44 24 48 11 00 00 00`; `0x143b33466 e8 e5 43 85 ff call 0x143387850(entity,&out,&"transporter_spawn",0,0,0)`. Reads only `out+0x2C` (`0x143b33470 0f b6 45 c4`) and `out+0xC` yaw (`0x143b3347C c5 fa 10 4d a4`); `0x143b33487` stores into `M+0x1C`: found → yaw, else `-FLT_MAX` (`0x146324a5c`). Creates order `0x143d6e7b0`→`0x1510e0e00` (stores handle `this+0xD8`) or updates `0x143d6eb70`, both with `&M`; `0x1510e0e00` copies `M` incl. `+0x1C` yaw into its pooled record and inserts via `0x143d73a00` into unit (`r10` from owner ref) map `+0xB0`. `0x143b32e90` never reads dummy x/z.
- **Destination stop:** `ArriveAtNextWaypoint 0x1509f03d0` (547 B) sets `ref+0x80/+0x88 = next waypoint building ref` (`0x1509f057f/0x1509f05ae`) and `d[this+0x98] = d[q[this+0x50]-8]` = **last point of `NextWaypointPath` vector `+0x48`** (`0x1509f05cc c5 fb 11 86 98 00 00 00`). `PrepareLeaveWaypoint 0x143b31520` plans `NextWaypointPath` from `this+0x98` to next waypoint ref via `0x14d4b6a10` (`0x143b316ca`) → `0x14d285a20(q[t2+0x68], …)`; if squared offset > 5 (`0x143b317ab`) it moves `+0x98` to first path point (`0x142d496b0`). Because `transporter_spawn` has only the two refs above (both on `this+0x18` Owner), **the destination building's `transporter_spawn` is not read by this path**; what endpoint the path planner itself uses is UNKNOWN (it never mentions the string).

### Transform formula whole (`0x143387850` → `0x14339cde0` → `0x14f256ff0`)
- `0x143387850` (265 B): `0x143387750(entity)` resolves model (`q[entity+0x88]` fallback); `0x1433a0970` builds options; `0x1433878f9 call 0x14339c7a0` looks up Dummy by name in model table (bucket key trims trailing `[0-9_]` via `0x1404126b0`); `0x143387913 call 0x14339cde0` → `0x14f256ff0`; copies 32+8+4 bytes result to `out`, sets `out+0x2C=1`; not found/no model → `out+0x2C=0`. Out layout: `+0x00 x, +0x04 y, +0x08 z, +0x0C yaw` (floats), `+0x10.. quat`, `+0x20..`, `+0x28`, `+0x2C found byte`.
- Dummy record (from `.ifo` loader): local Position `x=rec+0x08, y=rec+0x0C, z=rec+0x10`; Rotation quat `rec+0x14`; yaw `rec+0x44`; other fields `rec+0x24/+0x2C`.
- Options (`0x1433a0970` @`0x1433878b8`; cart calls pass flags `0,0,0`): base `(ox,oy,oz)` = component 403 `0x143761310` if `entity.vt2(403,0)` exists else `(f[entity+0x9C], f[entity+0xA0], f[entity+0xA4])`; `φ = f[entity+0xA8]`; scale `(sx,sy,sz)` from `0x14337e220` (comp 413 `+0x30/+0x34/+0x38`, else comp 403 `+0x44` repeated, else 1,1,1) — applied only if options flag `+0x28` (0 in cart calls, so local pos raw).
- Formula (`0x14f257126..0x14f2571b5`): `dx=sx·x_d, dy=sy·y_d, dz=sz·z_d`;
  **`x' = cos(φ)·dx − sin(φ)·dz + ox`**
  **`y' = dy + oy`**
  **`z' = sin(φ)·dx + cos(φ)·dz + oz`**
  **`yaw' = fmod(φ + yaw_d, 2π)`; if `<0` add `2π`; if `==2π` → `0`** (range `[0,2π)`).
  Functions: `0x14076e2d0 = sinf` (run: 0→0, π/2→1), `0x14076e070 = cosf` (0→1, π/2→0); `0x1451e0328 = fmodf`; `2π` @`0x1463242b8` = 6.28318548; sin/cos calls `0x14f257130`/`0x14f25713d`; stores `0x14f25716b/+6f/+74`, yaw `0x14f2571b5`. Units: world tiles (floats), angles radians.

### Address / byte table (what · viewer today · finds again)
| addr / bytes | what code does | viewer today | find again after update |
|---|---|---|---|
| `0x14576eec8` "transporter_spawn" | name of building Dummy; 2 refs only (below) | `front.rs` `carts()` line 179 prefix `starts_with("transporter")` (looser heuristic); `markers.rs` reads all `<Dummy>` places | string `"transporter_spawn"` (17 bytes) |
| `0x143387850` | generic entity Dummy-by-name lookup + world transform; out found `+0x2C` | not called; `markers.rs` only reads raw local Dummy place/turn | `0x143387913 call 0x14339cde0`; 19 callers; `0x1433878f9 call 0x14339c7a0`; `0x143387930 B0 01` |
| `0x143387913` / `0x14339c7a0` | transform call; Dummy name lookup trims `[0-9_]` | none | `E8 C8 54 01 01`; `"0123456789_"` charset |
| `0x14f256ff0` (852 B) | Dummy local→world transform (formula above) | none (`markers.rs` leaves Dummy local; `front.rs` uses x,z only) | calls `0x14076e2d0`/`0x14076e070`/`0x1451e0328`; const `6.28318548` @`0x1463242b8` |
| `0x143b30ac0` (1195 B) | CTransporter owner spawn x,z (TileConnector 66 % branch, else dummy, else comp403/origin) → `+0x98` | none (no cart code in `rust/`) | `0x143b30dc1 48 8D 05 00 E1 C3 01`, `0x143b30dd2 48 C7 44 24 48 11 00 00 00`, `0x143b30df7 E8 54 6A 85 FF`, `0x143b30e86 BA 93 01 00 00`, `0.66` @`0x146323b6c` |
| `0x143b32e90` (1897 B) | CTransporter move-order builder; reads dummy **yaw** → `M+0x1C` (else `-FLT_MAX`) | none | `0x143b3342c 48 8D 0D 95 BA C3 01`, `0x143b33438 48 C7 44 24 48 11 00 00 00`, `0x143b33466 E8 E5 43 85 FF`, `0x143b33470 0F B6 45 C4`, `0x143b3347C C5 FA 10 4D A4` |
| `0x1509ee3f0` / `0x1509eefc0` / `0x150a11c80` | ctor / reset-feedback / reset call `0x143b30ac0`, store `+0x98` | none | calls at `0x1509ee48f`, `0x1509ef039`, `0x150a11ceb`; stores `+0x98` |
| `0x1509f03d0` (547 B) | `ArriveAtNextWaypoint`: `+0x98` = last point of path `+0x48` (`0x1509f05cc`), not destination dummy | none | log `rdgs::CTransporter::ArriveAtNextWaypoint`; store `+0x98` |

**Checked with shipped 117 data:** `both about TransporterSpeed`: 117 `properties.xml` `Transporter7` default `TransporterSpeed 0.7` line 8967; reader `0x14bae30a0` stores it `f[+0x14]` (used by `0x143b32e90` as `M+0` speed; code fallback `0.25` @`0x1463239d4`); `Transporter7` also stores `FeedbackType` `w[+0x18]`, carried into `M+0x30`. `about transporter_spawn`: 117 `.ifo` only, **350 files, 350 times by Name** (one per file, no entry/exit pair or side tag; not in settings files). Extracted (`maindata` → `117 files`): `data/base/graphics/celtic/buildings/production/chemical/lye/chemical_lye.ifo` (18546 B, `graphics_celtic.rda`): lines 102–128, `<Name>transporter_spawn</Name>` line 126; Position `xf 1.3104266 / yf 0 / zf -1.2447832` (104–106); Rotation `xf 0 / yf 0.3202589 / zf -0 / wf -0.94733006` (109–112); Transform Flags 8; `HeightAdaptaion 1`. `.../coast/samphire/coast_samphire.ifo` (16830 B): lines 158–182, Name line 181; Position `xf -0.79889107 / yf 0 / zf -0.2647843`; Rotation `(0,0,0,1)`; no Flags/HeightAdaptaion. `data/dlc03/graphics/egypt/.../construction_granite.ifo` (`dlc03_graphics_01.rda`, 20700 B): Name line 108; Position `xf -1.9643527 / yf 0 / zf 1.7158213`; Rotation `xf 0 / yf -0.7199878 / zf -0 / wf -0.6939866`; Flags 8.

**UNKNOWN:** semantic/class name of `cell+0xC8` (`+0x50/+0x5C/+0x60/+0x64/+0x70` region/grid object) and `cell+0x140` (`+0x58` connector-node hash map); which region type `w[+0x5C]==1` is (TileConnector 66 % branch proven code, gameplay trigger only structurally described); how `.ifo` Dummy `Rotation` quaternion becomes record `+0x44` yaw (loader not decoded here); exact destination endpoint of path planner `0x14d285a20`/`0x14d4b6a10` (protected/not decoded) — proven only destination's `transporter_spawn` never read; whether `(0,0)` early return of `0x143b30ac0` when TLS cell or `cell+0xC8` null is ever hit in normal play; why 66 % factor `0.660000026` is that value (constant only, no tag found).

**Leads confirmed / WRONG:** **WRONG for 117** `docs/shared/engine/hand-written-values.md:881` and `:999` ("no exe constant"): today's 117 exe has exact `"transporter_spawn"` at `0x14576eec8` len 17, 2 readers (`0x143b30ac0`, `0x143b32e90`); `front.rs` prefix stays viewer heuristic only (marks added). **WRONG for 117** `docs/shared/fixes/app-and-tools.md:1587` and comment `rust/app/src/front.rs:9`: `0x1410fd4c0` is Anno 1800's reader, not 117's; in 117 that address sits inside unrelated `0x1410fd3e0`; 117 readers are `0x143b30ac0` and `0x143b32e90`. **Confirmed (117):** `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:333–334` comp 364 TileConnector set index names (`0x143667560`); `:994` `Transporter7` reader fields (`0x14bae30a0`: `TransporterSpeed` → `f[+0x14]`, `FeedbackType` → `w[+0x18]`); `:1060` `0x143754e30`/0.25 fallback. Job 129's `mail.md:430`/1800 doc is 1800-only, not carried. **Viewer today:** `rust/files/src/markers.rs:9` reads `"Dummy"` in `BOXES` (place/turn local); `rust/app/src/front.rs:173–185` `carts()` uses any Dummy name lowercased starting `"transporter"` (heuristic) and x/z only; `card_facts.rs:67,211` only labels duplicates. No `chain_scene.rs` in this tree (`rust/app/src/chain_scene.rs` absent), nothing uses `0x98`/yaw/dummy-to-world for carts. Scratch `job133` cleaned (removed).

## Job 131 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped `assets.xml`/`properties.xml`/`datasets.xml`/`.cfg`; DeepSeek own trace, parent raw-verified `0x143d618a0`, `0x143d3cec0`, `0x143e4cf10`, `0x143e4c830`, `0x143d6e9c0`, `0x143b32e90`, bytes `0x143b32fac`, `0x143b32fb3`, `0x143d61a24`, `0x143d61a2b`, `0x143d61a34`, `0x143d61a69`, `0x143e4d224`, `0x143e4d232`, `0x143d3d000`, `0x143d3cfdc`, `0x14285a375`, `0x14285a397`, `0x142d10f20`, `0x142d10f25`, `0x143b334a1`, `0x143b33433`, table `0x1456590e8`): the unit of TransporterSpeed and what a road does to it — PROVEN unless marked

**Short answer.** `TransporterSpeed` is a float in **game world tiles per second** (`tiles/s`; same tile unit as positions, called m in job 112). Default `0.7` (`properties.xml:8967` `Transporter7`), code fallback `0.25` if the asset/block or value is missing. Who reads it and what happens to it, end to end:
1. **Reader** `0x14bae30a0` (451 B): `TransporterSpeed` tag (`0x145664348`) → `f[Transporter7 block +0x14]` via `0x14042e8e0`.
2. **Only consumer of the field** `0x143b32e90` (1897 B, CTransporter tick helper, called from `0x1509eefc0` at `0x1509ef210` with `f[CTransporter+0x60]`): resolves the cart asset from `i[CTransporter+0x10]`, block via `0x14c7684e0`; reads speed at `0x143b32fac c5 fa 10 40 14` (`vmovss xmm0,[rax+0x14]`), fallback `0x143b32fb3 c5 fa 10 05 19 0a 7f 02` = `0.25` (`0x1463239d4`); writes it to **move-order struct `M+0`** (`0x143b32fbb`), then builds/cmds via `0x1510e0e00` (new order) / `0x143d6eb70` (update order). In those it is copied to **command struct `+0`** (`0x143d6ec3e`/`0x1510e0eeb`), then the handler's virtual slot 36 (`0x143e4c760` → `0x1514f3430` → `0x143d72870` → `0x1510fc6e0`/`0x1510ff570`) copies the whole command struct into the feedback handler at **`handler+0x48`** (so speed at `handler+0x48`).
3. **Speed factor selection** `0x143d618a0(actor, sequenceId, f[handler+0x48], &speedFactorOut, &packedSeqOut)` (489 B): starts `speedFactorOut=0.25`; resolves the actor's event CFG_Sequence via `0x1438c3db0`; reads property 466 (`0x14c590f40`) = **`TrafficFeedbackUnit`** block of the actor's asset `i[actor+0x6c]`; `SpeedSource = w[block+0x20]`:
   - `TakeFromCFG` = 0: lookup sequence speed `0x143395110(actor+0x58, seqId)` → `f[entry+8]`, else `0.25` (`0x143d61a4a..69`; default per `properties.xml:4246`);
   - `TakeFromAsset` = 1: `OverwriteSpeed f[block+0x24]` (`0x143d61a24 75 0e`, `0x143d61a2b c5 fa 11 36`; default 0.5 `properties.xml:4784`);
   - **`Managed` = 2 (all factory/warehouse carts 140887, 140889, 41672 in `assets.xml`): `speedFactorOut = f[handler+0x48]` = TransporterSpeed** (`0x143d61a34 66 85 c9 75 30`; `0x143d61a69 c5 fa 11 36`). Enum resolver `0x1427b7560` table `0x1456590e8` 3 entries; index 2 (`0x1456590f8`) → `"Managed"` (`0x145650b20`); indices 0/1 `TakeFromCFG`/`TakeFromAsset`.
4. **Multiplication each step / whole speed formula:** in `0x143e4cf10` (handler tick path planning, 1045 B) at `0x143e4d218..232`: `xmm2 = f[handler+0x48]` passed to `0x143d618a0`; result `speedFactor = f[rbp+70h]`; then **`xmm3 = speedFactor × f[handler+0xa8]`** (`0x143e4d232 c5 fa 59 9f a8 00 00 00` = `vmulss xmm3,xmm0,[rdi+0A8h]`). `handler+0xa8` is copied command `+0x60` = **`f[CTransporter+0x60]`** (argument 3 of `0x143b32e90`, passed from `0x1509eefc0` at `0x1509ef1e4 vmovss xmm2,[rdi+60h]`; written in `PrepareLeaveWaypoint 0x143b31520` at `0x143b3175f` from path-cache result `pathOut+0x14`, copied by `0x14d284540` from cached route entry, cache read `0x142cbf670`→`0x14d4b6a10`→`0x14d285a20`; initial sentinel `-1`; exact meaning/unit of this route float **UNKNOWN**).
5. This `xmm3` is passed to `0x143d3cec0` (`xmm14 = xmm3` at `0x143d3cf14`), which builds the movement descriptor: copies 64 B of feedback movement config from `[r13+0x6430h]` / `[r13+0x6450h]` (job 112 fields: BaseSpeed, Acceleration, Deceleration, TurnCornerRadius, TurnDecelerationFactor, RotationSpeed, SpotTurnRotationSpeed…) to `[rsp+100h]` at `0x143d3cfdc` (`c4 c1 7c 10 85 30 64 00 00`), then **overwrites `desc+4 = BaseSpeed` with `xmm14`** at `0x143d3d000 c5 7a 11 b4 24 04 01 00 00` (`vmovss [rsp+104h],xmm14`). Planner `0x1404ec3d0`/`0x1404ed6f0` called with that descriptor (job 112 formulas, PROVEN): guard `0 < desc.speed < 1e8`; constant piece `ms = max(1, trunc(dist / speed × 1000))`; ramp piece `ms = max(1, trunc(dist / ((v0+v1)/2) × 1000))`; corner speed `= top × max(0.1, share)`, `top = desc.speed`; forward/brake reaches from Acceleration/Deceleration; total path ms = Σ piece ms (`0x1404f76f0` adds `[piece+8]`). **Unit proof:** distance is in world tiles, time in ms, `speed = distance/time` → `desc.speed`/TransporterSpeed is **tiles per second**. With `CTransporter+0x60 = 1` a cart at `TransporterSpeed 0.7` moves at `0.7 tiles/s` (1 tile in 1.428571 s; 10 tiles in 14.2857 s) before corner/ramp caps; no other factor multiplies it in this path.
6. **What the road kind does:** the Street property `LogicisticSpeedFactor` is parsed by `0x14285a330` (`0x14285a375 48 8d 05 ..` tag string `"LogicisticSpeedFactor"@0x1456614d8`, `0x14285a397 e8 44 45 bd fd call 0x14042e8e0`) to `Street block +0x10` float; default `1` (`properties.xml:2476`), 10 assets set `1.5` (e.g. 23996 Street Roman Paved Road, 24357 Celtic Paved, 28602 Roman Paved Bridge). Street network cells are 64 B (asset id `+8`, **waypoint speed `+0x18`**): debug `0x142d107e0` prints `"Street [{}] (Speed: {})"` and `int(1/speed*64)`; street waypoint graph builder `0x142d10e90` computes edge time weight at `0x142d10f20 c5 ba 5f 43 18 vmaxss xmm0,xmm8,[rbx+18h]`, `0x142d10f25 c5 b2 5e f0 vdivss xmm6,xmm9,xmm0` = **`weight = 1 / max(0.1, cellSpeed)`** (so a 1.5 paved road cuts weight to 2/3 of default, slowest clamp 0.1 → weight 10). **Limits:** the link that writes `Street+0x10` into `cell+0x18` was not found; the cart feedback speed formula itself (steps 3–5) never reads Street and does **not** multiply `LogicisticSpeedFactor` into `TransporterSpeed`; the cart's logistic **connection duration** (`0x142c75730` → `0x14d2adfe0(targetRef, TransporterSpeed, 2)`, job 132) is called with TransporterSpeed but its body lies in obfuscated `0x14d2abf5f` (18801 B), so whether it applies the street cell weights/road factor is **UNKNOWN**.

### Address / byte table (what · viewer today · finds again)
| Address · bytes | What code does | Viewer today | Finds again |
|---|---|---|---|
| `0x14bae30a0` (451 B) | Transporter7 reader: `TransporterSpeed` tag @`0x145664348` → `f[+0x14]` via `0x14042e8e0`; Capacity +0x10, FeedbackType w+0x18, MinWagon +0x1c, MaxWagon +0x20, NewWagonThreshold +0x24 | not used | tags `0x145664330/348/310/320/400/410`; defaults `properties.xml:8965-8971` |
| `0x143b32e90` (1897 B) | CTransporter tick helper: gets cart asset `i[arg1+0x10]`, Transporter7 block `0x14c7684e0`; reads speed `vmovss xmm0,[rax+0x14]` at `0x143b32fac` (`c5 fa 10 40 14`), 0.25 fallback at `0x143b32fb3` (`c5 fa 10 05 19 0a 7f 02`); stores M+0; builds move order (`0x1510e0e00`) / updates (`0x143d6eb70`); also reads owner `transporter_spawn` yaw (job 133) | not used | callers `0x1509eefc0` @`0x1509ef210`, `0x150a14f90`, `0x150a19450`; bytes above |
| `0x1510e0e00` (543 B) / `0x143d6eb70` (538 B) | new / update move order: copy M to command struct (`0x1510e0eeb` / `0x143d6ec39`), add handler path (`0x1510e0fa2`/`0x143d6e9c0`) | not used | callers `0x143b334a1` (new `e8 0a b3 23 00`), `0x143b33599` (update) |
| `0x143e4c760` (137 B) → `0x1514f3430` (148 B) | handler vtable slot 36 (`+0x120`): install new path vector from command+0x58, copy command to handler via `0x143d72870`/`0x1510fc6e0` (speed→handler+0x48) | not used | table `0x14578ab10` slot 36; `0x1514f3430` writes handler+0xa0/handler+0x18 |
| `0x143d618a0` (489 B) | speed factor chooser by `TrafficFeedbackUnit` property 466 (`0x14c590f40`) `SpeedSource w[+0x20]`: 0 TakeFromCFG sequence speed or 0.25; 1 TakeFromAsset `OverwriteSpeed f[+0x24]` (`0x143d61a24 75 0e`, `0x143d61a2b c5 fa 11 36`); 2 Managed = passed TransporterSpeed (`0x143d61a34 66 85 c9 75 30`, `0x143d61a69 c5 fa 11 36`) | not used | table `0x1427b7560` values `0x1456590e8` (index2 word "Managed" `0x145650b20`); `properties.xml` trafficfeedbackunit lines 4246/4784 |
| `0x143e4cf10` (1045 B) | feedback handler tick: reads actor+0x58 model, handler+0x48 speed, calls `0x143d618a0` at `0x143e4d228`, multiplies at `0x143e4d232 c5 fa 59 9f a8 00 00 00` (`speedFactor × handler+0xa8`), calls `0x143d3cec0` at `0x143e4d26b` | not used | `0x143e4cf10` called from `0x143e4c830`; bytes above |
| `0x143b31520` (788 B, PrepareLeaveWaypoint) | plans NextWaypointPath via `0x142cbf670` at `0x143b316ca`, copies path points to CTransporter+0x48, writes `f[CTransporter+0x60] = pathOut+0x14` at `0x143b3175f` (`c5 fa 11 46 60`) | not used | string `rdgs::CTransporter::PrepareLeaveWaypoint`; `0x143b31759 vmovss xmm0,[rsp+7Ch]` |
| `0x14d285a20` (556 B) / `0x14d284540` (152 B) | route cache lookup/copy `pathOut = {vector @0, +8, f+0x10, f+0x14, byte+0x18}` from cache keyed by two building refs (binary search `0x14d3cfe40`, `0x14d275620`); entry +0x10/+0x14 copied verbatim | not used | callers `0x14d4b6a10`, `0x142c67760`; fields +0x10 inf init / +0x14 -1 init at `0x143b3169d/ab` |
| `0x143d3cec0` (2360 B) | feedback path builder: copies movement config 64 B to descriptor at `0x143d3cfdc`, overwrites `desc+4 BaseSpeed` with speed arg at `0x143d3d000` (`c5 7a 11 b4 24 04 01 00 00`), calls planner `0x1404ed6f0` / `0x1404ec3d0` at `0x143d3d56b` / `0x143d3d530` | not used | callers `0x143e4d26b`, `0x143e4bcdb`, `0x143d3c9f1`; job 112 descriptor layout |
| `0x14285a330` (1460 B) | Street property reader: `LogicisticSpeedFactor`@`0x1456614d8` → `f[+0x10]` via `0x14042e8e0` at `0x14285a397`; ProvidesPrestige bool +0x14; PerSkinConfig vector +0x18 | not used | string `0x1456614d8`; default `properties.xml:2476`; 10 assets 1.5 |
| `0x142d107e0` (1712 B) | street network debug / graph insert: for each 64-B cell with asset id at `+8`, prints `"Street [{}] (Speed: {})"` (`0x1456d77c0`), `int(1/speed*64)` from `f[cell+0x18]`, inserts into street graph `0x143533410` | not used | string `Street [{}] (Speed: {})`; `0x142d108c0 vmovss` cell+0x18 |
| `0x142d10e90` (1170 B) | street waypoint graph edge build: `weight = 1 / max(0.1, f[cell+0x18])` (`0x142d10f20 vmaxss`, `0x142d10f25 vdivss`), Dijkstra/A* node insert `0x1403d8dd0`; constant 0.1 @`0x1463237a4`? loaded at 0x142d10f20? (constant `0.100000001`) | not used | bytes `c5 ba 5f 43 18`, `c5 b2 5e f0`; called by `0x142d10470` @`0x142d105d7` |
| `0x142c75730` → `0x14d2adfe0` | connection duration pathfinder called with `(targetRef, TransporterSpeed, 2)` (job 132); body 18801 B obfuscated `0x14d2abf5f` | not used | job 132 table; thunk `e9 ab 88 63 0a` |

**Checked with shipped 117 data (2026-12-29):** `properties.xml` `Transporter7` defaults (lines 8965-8971): `TransporterCapacity 10`, `TransporterSpeed 0.7`, `FeedbackType FactoryTransporter`, `MaxWagonCount 10`, `NewWagonThreshold 100`; no 117 asset overrides `TransporterSpeed` (only assets with Transporter7 block are 1010104/1010105, defaults). `TrafficFeedbackUnit` `SpeedSource`: 21 elements in 117 assets: `Managed` 13, `TakeFromAsset` 8 (e.g. 140887 line 168983, 140889 line 169000, 41672 line 169022 all `Managed`; default `properties.xml:4246` `TakeFromCFG`; `OverwriteSpeed` default 0.5 line 4784). `LogicisticSpeedFactor`: 117 assets 10× 1.5 (23996 line 14988, 24357 line 15457, 28602 line 16615, …), properties default 1 line 2476. `both about TransporterSpeed`: 1800 has 4 asset overrides, 117 none (do not carry 1800 values; 1800 field offset +0x1c vs 117 +0x14). Viewer: nothing in `rust/` or `chain_scene.rs` reads TransporterSpeed/TrafficFeedbackUnit/LogicisticSpeedFactor (grep 0 hits); `front.rs` only marker prefix.

**UNKNOWN:** exact meaning/unit of route-cache float copied to `CTransporter+0x60` (`pathOut+0x14`, used as multiplier of speedFactor; could be route/time or speed factor; cache entries created in code not decoded); writer linking `Street` property +0x10 (`LogicisticSpeedFactor`) to street cell `+0x18` speed; whether connection duration pathfinder `0x14d2adfe0`/`0x14d2abf5f` applies cell speed weights/LogicisticSpeedFactor (body obfuscated); why code fallback is 0.25 while property default is 0.7; class name of `Street` property id (parser vtable `0x145669ca8`, getter id not recovered); what other factors global feedback movement config (`r13+0x6430/0x6450`, accel/decel/corner) holds beyond job 112 defaults.

**Leads confirmed / WRONG:** confirmed 2026-12-29 — `TransporterSpeed` 117 reader `0x14bae30a0` writes `+0x14` (job 132/133 match), consumed by `0x143b32e90` at `0x143b32fac`; `Transporter7` defaults 0.7, no 117 asset override; `0x143754e30` and `0x143b32e90` both fallback `0.25`; 117 cart assets 140887/416889/41672 `SpeedSource Managed` means TransporterSpeed is used (not sequence speed, not OverwriteSpeed). Not carried from 1800 (`+0x1c` offset, 4 overrides, 0x80 etc). Old docs `show-effects-polish` last section (not present on main) give no speed formula; no WRONG note on speed found. Scratch `job131` to clean after answer.

> **Read again by `checks`, 2026-12-29.** Confirmed: `TransporterSpeed`, 0.25 without it (`0x143b32fac`, `0x143b32fb3`); `Managed` hands it on unchanged (`0x143d61a34`..`69`);
> it is multiplied by the handler's `+0xA8` (`0x143e4d232`) and becomes the speed of the path (`0x143d3cf14`, `0x143d3d000`); a road piece weighs
> `1 / max(least speed, its speed)` (`0x142d10f20`). What `+0xA8` holds was open here and is answered since 2026-12-29: it is 1, and the road counts through the time of the
> whole way (the mark under "Job 143"). As first written: UNKNOWN; that it is the road's factor, as in Anno 1800, is INFERRED and not to be
> built before it is read. Not read again: the planner itself (job 112).

> **Read again by `checks`, 2026-12-29.** Confirmed: the text and both uses (`0x143b30dc1`, `0x143b3342c`), x and z are kept (`0x143b30f3c`..`48`), the 0.66 of the way to
> the road piece at a building with a `TileConnector` (`0x143b30ec3`..`e4`), and that at the next building the cart stands on the last point of its path
> (`0x1509f05c0`..`cc`). Not read again: the number of 350 files, the turn into the world (`0x14f256ff0`).

> **Read again by `checks`, 2026-12-29.** Confirmed: the consumer with the fewest producers left comes first, then the shorter way (`0x143b3c170`); the producers are
> sorted by the longer way first and taken from the end, and one with a single connection comes before all (`0x150a41120`); each step takes the same amount off
> both sides (`0x143b246cb`, `0x143b246da`) and the result is handed over at `0x143b2491d`. This differs from Anno 1800, which does not sort the producers.
> Not read again: the order of consumer and warehouse (`0x143719e00`), the redistribution after a delivery.

> **Read again by `checks`, 2026-12-29, in today's exe and files.**
> **UNKNOWN (a) is solved: "full" means that more than 0 of something is loaded.** `0x143b32e90` takes the largest item of the load (`0x143b32fc0`..`0x143b33050`).
> With an amount above 0 it writes that good's `TransportGoodsType` (product `+0x78`) into bits 5 to 10 of the order's word at `+0x30`, else 63 (all six
> bits, `0x143b33084`..`9d`). The cart's handler keeps the word at `+0x78` and compares these bits with `0x7E0`: moving, `0x150fc0e30` (slot 37 of the table
> `0x145783e10`, by `0x143d3a780`) returns event `28 + (not empty)`; standing, `0x143d3a7a0` (slot 38) returns `30 + (not empty)`. The step function
> `0x143e4cf10` asks these slots (`0x143e4d1eb`, `0x143e4d206`). So the table of four events above is right for a building's cart.
> Our program: not used yet; the carts of the chain scene (S17) wait for it. Found again by the bytes `0F B7 51 78 33 C0 B9 E0 07 00 00`.
> **WRONG, 2026-12-29: case 12 and case 14.** The exe counts the list `FeedbackBehaviour` by the place of an item: 12 is `INTERNAL_Walk`, 14 `INTERNAL_Interact`,
> 15 `INTERNAL_TransportationStreet` (Id 12). The cart's handler is made by case 15 of `0x143e2af40` (`0x143e2b3a4`, then `0x143e45a80`), table `0x145783e10`.
> `0x143d5ea10` with its events 28 and 30 belongs to another behaviour; open point (e) falls away.
> Open point (b) in part: the good's type does reach the cart's handler (the same six bits); no reader was found that makes a condition of it.
> Not read again: the conditions of the 14 cart files.


## Job 134 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates.xml`/`properties.xml`/datasets/texts; subagent 134A, parent raw-verified `0x143728695`, `0x14372be2c`, `0x14372995f`, bytes `66 83 f8 03` / `69 4d fc 0e 01 00 00` / `ba 83 6e 00 00`): how the Beehive FreeArea type counts its work area — PROVEN unless marked

**Read again by `checks` in today's `Anno117.exe`: confirmed 2026-12-29, with one line WRONG.** Whole: `0x14372bd80`, `0x143728410`,
`0x14d2bb250`; of `0x143728bc0` the preview grid (`0x1437290f2`), the test of a quarter (`0x143729501` to `0x1437295f0`) and the end from
`0x14372995f`; the tag at `0x14276f580`. The 11 assets with `CountsAsMeadowForBeehives` 1 were counted in the shipped `assets.xml`.

- **WRONG, 2026-12-29:** (a) 2. "neighbour inside owner footprint counts as blocked". `0x143728a76` jumps over the `or di,ax` at
  `0x143728acb`: a neighbour under the building itself is **skipped** and adds nothing to the mask. Of the other neighbours each bit counts
  but bit 9 (`0xfdff`).
- In short, for the beekeeper on open ground (`rust/files/src/work_area.rs`, the card's line "Work area"): a tile under a laid field counts as
  free when the field's asset has `CountsAsMeadowForBeehives` 1, and as taken when that is 0 or not said; every other thing takes its tile. The
  rest is the formula of all work areas: usable = min(whole tiles, R * R * 270 / 100), productivity = min(usable / needed, 1).
- A tile with forest on it counts for a beekeeper without the tech 28291 only when something stands on one of its eight neighbours.

Not read again: the terrain bits' names, the buffs, the radius (`0x14292f1b0`), and the enum of `FreeAreaType` (that 3 is Beehive follows
from the branch, which is the only one that reads the field for beehives).

**Short answer.** `FreeAreaType Beehive` (3) adds two own rules to the common 117 work-area formula. (1) `0x14372bd80` gives every Beehive building **`CanUseMeadow` (+0x7d) = 1** and **`CanUseForest` (+0x7c) = TechFeatureUnlock 28291 `Tech Unlock ForestBees`** (or honey terrain buff `CanUseForest 1`); `CanUseMarsh` (+0x7e) stays 0. (2) In `0x143728410`, on a tile whose blocking profile has the **Polygon** mask bit 8 (0x100), a Beehive accepts the tile when the placed polygon there is type 0/1 and the polygon asset's `Polygon/CountsAsMeadowForBeehives` byte (+0x2c of property 426) is nonzero, or the Polygon property is missing. In real recalc only those tiles/polygons count; other blocked tiles, marsh/embankment/water, and (without F) forest-set tiles not next to a blocker are refused.

### (a) Beehive branch (confirmed in today's exe)

1. **Base flags `0x14372bd80(comp)`** (called from `0x142d00806`, `0x14ff39d41/d67`, `0x14ff4fa89`, `0x14ff550a5`): reads `r1 = 0x14c757250(q[comp+8]+0x20)` (FreeAreaProductivity block) and `w[r1+0x1c]` (FreeAreaType enum table `0x145659198`: 0 None,1 Forest,2 Meadow,3 Beehive,4 Marsh,5 Embankment — positions in the dataset list; XML `<Id>`s 4,0,1,2,21,22). For type 3:
   - `b[comp+0x7d] = 1` (CanUseMeadow) always;
   - `b[comp+0x7c] = 0x14301b5c0(?, 28291, 1)` (`0x14372be32 BA 83 6E 00 00`, asset 28291 "Tech Unlock ForestBees SPECIALGUID", TechFeatureUnlock); 0 if global `q[0x14746ecd0]` is null/8;
   - `b[comp+0x7e] = 0`, `b[comp+0x7f] = 0`.
   - For comparison: type 1 Forest sets F=1, M=tech 23298 TreePlanting; type 2 M=1; type 4 W=1; type 5 +0x7f=1. Then `0x14372be90..eb7` ORs active Buffable 905 items' FactoryUpgrade bytes (`+0x6d CanUseForest→+0x7c`, `+0x6e CanUseMeadow→+0x7d`, `+0x6c CanUseMarsh→+0x7e`; reader `0x142906640`). Shipped: no `CanUseMarsh` anywhere, so W=0; tech effect 54117 targets honey pool 68720 (2795/8427/152279) → buff 54118 (`CanUseForest 1`, `ProductivityUpgrade 25`) sets F=1 while active; tech 28291 also sets F=1; otherwise F=0.

2. **Blocker / terrain check `0x143728410(comp, point, world, region, regrow, arg6, FreeAreaType, &blockers)`** returns 1=skip quarter, 0=free. `arg6` = CalculateProductivity arg2: **0 in real recalc** (`0x14ff42a90`), **1 in preview `0x142d00160`**.
   - Bounds/area id: tile must be inside world grid and current area id, else 1.
   - Terrain mask `bits` from `0x1432e4c90(&bits, point)`: bit0 refused unless `F||M`; bit3 refused unless W; bit10 refused unless type 5; bit11 always refused. For Beehive (M=1,W=0,type=3): only tiles with bit0 set and bits 3/10/11 clear survive.
   - Blocking profile record `rec` from `0x14308fbd0` (arg6=0) or `0x14308fc60` (arg6=1); `t6 = w[rec+0x2c] | w[rec+0x2a]`. Profile builder `0x143532b00`: 48-byte named records; the **"Polygon"** entry writes mask bit 8 (`0x100`) at `0x143532f51 C7 45 4A 00 01 00 00` (name `0x14563cd18` "Polygon").
   - **Beehive branch** (`0x143728695 66 83 F8 03`, `0x14372869f 66 0F BA E7 08`, `0x1437286a4 0F 83 …`): if **type == 3 AND bit8 set**:
     - resolve tile area id via `0x142d47820`; if `q[session+0x1f0]==0` or `q[world+0x108]==0` → free.
     - `p = 0x143078700(world+0x108, point)` finds polygon record at tile; if none → normal reject (`0x1437286eb → … → 0x143728764`).
     - if `arg6==0`: `0x14d2bb250(p)` (`0x142c7abf0` thunk) returns 1 when `b[p+0xc] ∈ {2,3,4,5}`, 0 for 0/1; nonzero → normal reject. (arg6=1 skips this type test.)
     - `prop = 0x14b52fc00(i[p])` (`0x14276f9d0` thunk) → asset values block → property **426 (0x1AA) Polygon** block via `0x14c5528f0` (`0x14c55290f B8 AA 01 00 00`). If block missing → **free**; else `0x143728710 80 78 2C 00` / `setne` → **free iff `b[prop+0x2c] != 0`** (`CountsAsMeadowForBeehives`), else refuse.
     - Property reader **`0x14276f3c0`** (key 426): `Path +0x10`, `PathDiagonal +0x18`, `FencePath +0x20`, `IsDirected +0x28`, `Category +0x2a` (enum `0x145656900`: 0 Quay,1 Field,2 Plaza,3 Fence,4 Garden), **`CountsAsMeadowForBeehives +0x2c`** at `0x14276f587` / `0x14276f5a1` (string `0x145647238` len 25, bool helper `0x140400350`).
   - Else (bit8 not set): any `t6 != 0` → refuse (`0x143728764`).
   - With `t6 == 0`: if F=1 (`0x143728790..79a`: M≠bit10 and F≠bit10) → free. If F=0: test tile in forest/meadow set (`arg5+0xa8` bitmap or `arg5+0xb0` list via `0x142d6a980`): not in set → free; in set → scan 8 neighbour offsets `0x1457521c0..c7` (0..7; neighbour inside owner footprint counts as blocked), OR neighbouring profile masks; `(mask & 0xfdff) != 0` → free, else refuse unless F (`0x143728af7..b07`: free iff `b[comp+0x7c] != 0`).

3. **Preview-polygon grid** (`0x143728bc0` at `0x1437290f2..12f` and `0x1437294fe..5f0`): `r16 = 0x14e377a70(q[world+0x108], 0)` (via `0x143079040`) scans type 2 and 3 ID vectors (`grid+0x90`, `+0xa8`; appended by `0x143071cf0`) and returns the first polygon record with `b[+0xc]` 2..5 (dispatch table `0x14307912c`: 0/1 skip, 2..5 accept). For type 3, if `r16` exists and its asset Polygon `b[+0x2c] != 0`, `0x14372911a..127` replaces `r16` by 0, so preview-polygon quarters are not masked. Polygon record: asset GUID +0, type byte +0xc, grid +0x40..+0x60 (`0x143078700` returns node+0x28); placed path writes type 1 (`0x1430772f0` at `0x14307743d`), ghost paths write 2/3 (`0x1435039c7`, `0x143075560`); types 4/5 labels UNKNOWN.

### (b) Whole formula from tiles to productivity (with Beehive terms)

From `0x143728bc0` (4578 B; real call `0x14ff42a90` at `0x14ff42bd6`: `0x143728bc0(comp,0,comp+0x18,comp+0x74,comp+0x78,0)`):

1. **Radius** (`0x143728200` → `0x14292f1b0`): base `r0 = f[prop+0x10]` (`InfluenceRadius`); active Buffable 905 items' InfluenceRadiusUpgrade block (property 892): `flat += w*Value` if `Percental == 0`, `pct += w*Value` if 1 (`Value = f32 +0x74`, `Percental = b +0x78`). `R_raw = (r0+flat)*(1+pct/100)` f32; sign clamp; **`R = min(trunc(R_raw), 20)`** (cap immediate `b8 14 00 00 00` at `0x143728257`); 0 if property missing. Shipped: no InfluenceRadiusUpgrade in data → **R=8** for 2795/8427/152279.
2. **Circle and quarters** (`0x142d00f40`): `Rmin = max(R,1)`; tile centre `(x,z)` from building middle in circle iff `x²+z² < Rmin²`; whole tile gets quarters 0..3, rim tile only quarter tests.
3. **Quarter acceptance**: preview-polygon grid check (zeroed for Beehive over a meadow-counting polygon); `0x143728410` (a.2); overlap/prio candidate list `0x14372b160` → `0x143774f20` (own Prio = region `Trees[ownType].Prio`; include if own type 0xFFFF or same type, else only other.Prio > own; centre distance ≤ R_own+R_other). Per quarter: covering other (`float(R_other²) >= dist²`); if other.Prio > own.Prio → quarter stolen/skipped; else `n++`; weight of accepted quarter **`1/n`** (`0x14372980d`); accepted sets bit in `comp+0x68` and `comp+0x70++`. Shipped Prio all 0 → different types never interact; same-type beehives share quarters `1/(1+n)`.
4. **Usable**: `W = Σ weights` over accepted quarters (quarter-tile units; full free tile alone = 4). **`usable = min(trunc(W) / 4 [signed integer], floor(Rmin²·270/100) [int])`** (`0x14372995f 69 4D FC 0E 01 00 00` = 270, `vcvttss2si`, `cdq/and 3/add/sar 2`, `cmovl`, stored `*arg4` = `comp+0x74` real). Range 0..floor(2.7·Rmin²); **R=8 cap = 172**.
5. **Needed** (`0x1437299a1..a8e`): `needed0 = i[prop+0x14]` (`NeededArea`); `M = f[prop+0x18]` (`MinProductivityFactor`, default 0 shipped); active Buffable 905 items' FactoryUpgrade block (`0x142a20550`): `Value = i16[+0x68]`, `Percental = b[+0x6a]`; `d = trunc(float(Value)*weight)`; Percental !=0 → `pct += d`, else `flat += d`. `base = needed0 + flat`; `raw = base + trunc(pct*base/100)` (int32 signed); sign clamp: needed0>0 → max(0,raw), needed0<0 → min(0,raw), ==0 → raw. **`needed_final = trunc(float(raw * arg6)/100.0f + float(raw))`** (int32 product `raw*arg6` first); real arg6=0 → `raw`; shipped beehives **80** (5 buffs carry NeededAreaUpgrade: 106975 -30%, 106976 -60%, 160052 -25%, 160053 -30%, 155091 -15%, all Percental 1).
6. **Factor** (`0x143729ad2..b6e`, stored `*arg3` = `comp+0x18`): if `usable >= needed_final` → `1.0f`; else **`M + min((1−M) · float(usable) / float(needed_final), 1.0f)`** (`vsubss`, `vmulss`, `vdivss`, `vminss`, `vaddss`). Range [M,1]; shipped M=0 → `min(usable/80, 1)` (100 % at usable≥80; R=8 cap 172≥80).
7. **Used**: `comp+0x18` feeds factory target `F857` at `0x14ff28e80` (job 120); `comp+0x74`/`+0x78` = usable/needed.

### (c) Address / byte table (what · viewer today · finds again)

| addr / bytes | what code does in engine | viewer today | finds again |
|---|---|---|---|
| `0x14276f3c0`, `0x14276f587/5a1`; key `0x1AA` at `0x14c55290f` | Polygon property reader: `CountsAsMeadowForBeehives` → byte +0x2c; `Category` enum +0x2a (`0x1427c4c30`, table `0x145656900`) | not read (`work_area.rs` has no Polygon/CountsAsMeadowForBeehives) | strings `CountsAsMeadowForBeehives` `0x145647238`; key 426 |
| `0x14b52fc00` (thunk `0x14276f9d0`) | asset id → values block → property 426 block (0 if missing), used at `0x143728702`/`0x143729110` | not used | thunk `E9 2B 02 DC 08`; getter uses key 1AAh |
| `0x14372bd80` (`0x14372be32 BA 83 6E 00 00`, `0x14372bdff BA 02 5B 00 00`) | sets comp+7c/+7d/+7e: Beehive M=1, F=tech 28291 (or 0), W=0; ORs active buff bytes +6d/+6e/+6c | `work_area.rs` reads FreeAreaType string only for trees/kind; no flags | immediates 0x6E83/0x5B02; stores `0x14372be3c/be41/be4b/be55` |
| `0x143728695/69f/6a4` (`66 83 F8 03`, `66 0F BA E7 08`, `0F 83 …`) | Beehive branch: type==3 and blocking-profile mask bit8 ("Polygon") | comment `work_area.rs:368-369` says branch not read; `Areas::counted` treats taken points as lost | those bytes; profile mask words +0x2a/+0x2c |
| `0x143532b00` (`0x143532f51 C7 45 4A 00 01 00 00`, string `0x14563cd18`) | builds 48-byte named blocking-profile records; "Polygon" entry mask bit8=0x100 | not used | immediate 100h + "Polygon" |
| `0x143078700` (`0x1430787f4 bt`, `7f8 jb`, `870`) | finds polygon record at point in grid `q[session+0x1f0]+0x108` by bbox + quarter bitmap; returns node+0x28 | not used | start bytes; grid offsets +0x40/+0x44/+0x50/+0x54/+0x58/+0x60 |
| `0x14d2bb250` (`0F B6 41 0C 83 F8 05 77 16`) | b[rec+0xc] in 2..5 → 1 (refused in real recalc); 0/1 → 0 | not used | `0x142c7abf0 E9 5B 06 64 0A` thunk |
| `0x143071cf0` (`0x143071ddc..`), `0x1430772f0` (`0x14307743d`) | stores polygon record, appends id by type (`+0x60+0x18*type`) and Category; placed polygon type 1; ghost types 2/3 (`0x1435039c7`) | not used | vector formula; type byte stores |
| `0x14e377a70` (called `0x143079040`), table `0x14307912c` | scans grid+0x90/+0xa8 (type 2,3 lists), accepts b[+0xc] 2..5, returns record | not used | jump table dwords (0/1→b1f, 2..5→b14) |
| `0x1437290f2..127` (`cmp bx,3`, `80 78 2C 00`, `cmovne r14,rdi`) | for Beehive zeroes r16 when preview polygon asset +0x2c !=0 | not used | bytes; r16 used at `0x1437294d0/530..5f0` |
| `0x143728410` (`0x143728579..5b6`, `6c0..718`, `761..79a`, `7a0..b0f`) | terrain bits 0/3/10/11; profile mask; Polygon branch; M/F forest-neighbour rule | comment says branch not read; no terrain/profile logic | byte strings above; table `0x1457521c0` 00..07 |
| `0x14372995f..99b` (`69 4D FC 0E 01 00 00`, `vcvttss2si`, `cmovl`, `89 08`) | `usable = min(trunc(W)/4, floor(Rmin²·270/100))` → comp+0x74 | `Rule::counted` matches formula (`work_area.rs:173-193`), no Beehive tile rules | bytes; 270 immediate; cap 20 at `0x143728257` |
| `0x1437299a1..a8e` (`8B 43 18`, `0F BF 48 68`, `80 78 6A 00`, magic 51EB851F, `8B 43 14`) | needed = NeededArea + item flat/pct (+0x68/+0x6a), sign clamp, arg6 formula → comp+0x78 | `work_area.rs` reads NeededArea only; no item changes/arg6 | bytes above; `0x142906640` tag reader |
| `0x143729ad2..b6e` (`C7 06 00 00 80 3F`, `vminss`, `vaddss`, `C4 C1 7A 11 1E`) | factor 1.0 if usable≥needed else M+min((1−M)U/N,1) → comp+0x18 | `Areas::counted` matches (M from asset, default 0) | bytes above |
| `0x14ff42a90` (`0x14ff42bd6`) / `0x142d00160` (`0x142d00b0f`) | real recalc arg2=0,arg6=0; second preview caller arg2 lowbyte 1, arg6=s_168 (sum Value*weight) | not used | call bytes; `with_low(...,1)` |

### Checked with shipped 117 files
- Beehive assets (3): 2795 "Production Meadow Roman Honeycombs" (Roman), 8427 "…Roman Celtic Honeycombs" (Celtic), 152279 "…Greco Roman Honeycombs" (Egyptian); Template Production Area, RawResourceType Meadow, FactoryOutputs Product 2076 Honeycombs, CycleTime 45, InfluenceRadius 8, NeededArea 80, FreeAreaType Beehive, CutTree 0; AssetPool 68720.
- `CountsAsMeadowForBeehives 1`: 11 assets, all ModulePolygonField Category Field: 151996 Egyptian Sesame, 152148 Egyptian Flax, 152150 Greco Roman Pomegranates, 152157 Greco Roman Lavender, 2744 Roman Lavender, 2682 Roman Flax, 29537 Roman Celtic Flax, 31765 Roman Celtic Herbs, 2804 Celtic Dye, 155579 Egyptian Sesame Riverbank, 155578 Egyptian Flax Riverbank.
- Tech/buffs: TechFeatureUnlock 28291 "Tech Unlock ForestBees SPECIALGUID"; 23298 TreePlanting. Effect 54117 → buff 54118 (`CanUseForest 1`, `ProductivityUpgrade 25`); no `CanUseMarsh` in 117 settings; no InfluenceRadiusUpgrade/MinProductivityFactor values in data; 5 NeededAreaUpgrade buffs (106975,106976,160052,160053,155091).

### UNKNOWN
- Exact labels for polygon record types 2..5 (real recalc refuses 2..5, accepts 0/1; placed writes 1; ghost writes 2/3; vectors scanned are 2 and 3).
- What global pointer `q[0x14746ecd0]` is (null/8 skips tech check).
- Purpose of preview caller `0x142d00160` (writes locals only; likely preview/forecast, INFERRED); whether its card uses stored comp values.
- Whether the 5 NeededAreaUpgrade buffs can be active on a beehive; `MinProductivityFactor` constructor default beyond zero INFERRED.

### Leads confirmed / WRONG (2026-12-29)
- **WRONG (job 120 §(a) step 3 / §(c)(4), animation-and-feedback.md:1144/1156/1180):** r16 from `0x14e377a70` is **not** a participant passed to `0x14f1eaa80`; `0x14f1eaa80` reads only `rcx`. r16 is the preview-polygon quarter-grid mask used at `0x1437294d0/530..5f0`; Beehive zeroes it at `0x14372911a..127` when the preview polygon asset has `CountsAsMeadowForBeehives != 0`.
- **WRONG (job 120 §(a) step 3 "(1)"):** blocker list `0x142267b60` loop at `0x14372951a` is gated by arg2 != 0 (`0x1437294fe test r13b; je 0x1437295f6`); real recalc arg2=0 skips it.
- **Corrections to job 120 needed formula:** `raw = base + trunc(pct*base/100)` is signed integer multiply/divide; clamp is sign-dependent; arg6 term is `trunc(float(raw*arg6)/100.0f + float(raw))` with 32-bit int product first.
- **Viewer:** `rust/files/src/work_area.rs:368-369` comment "not read" is answered: Polygon-blocked tiles with `CountsAsMeadowForBeehives=1` (or missing Polygon block) are free for Beehive; preview polygons no longer mask quarters; Beehive gets CanUseMeadow=1 and CanUseForest from tech 28291/Honey buff 54118. `rust/app/src/desk/whole.rs:59-63` suppresses the Beehive Productivity line; this fills it. No repo code edited.


## Job 135 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about` + shipped `templates.xml`/`properties.xml`/`assets.xml`; subagent 135A, parent raw-verified `0x142ccbe88..beb6`, `0x142ccb33a..35b`, bytes `vmovss xmm3,[rsi+100h]` / `add rbx,-64h`): how a work-area tree grows, is felled and grows again — PROVEN unless marked

**Read again by `checks` in today's `Anno117.exe`: confirmed 2026-12-29 in the whole course of a tree.** Read: the size
(`0x142ccbe88` to `0x142ccbeb6`, by `code`), where the clock starts (`0x142ccb30b` to `0x142ccb35b`), "still growing" `0x142ccc8f0`, what is done
with a felled one `0x142d6e050`, the felling `0x142ccbfc0`, the choice of the tree `0x14372aa20` and the arrival `0x14372af10`; in the shipped
files `GrowTime` 1800000 and `StartScale` 0.15. For who builds it:

- felled: a stump at once, for GrowTime / 5 (6 minutes); then the small tree at size 0.15; it can be felled again after GrowTime (30 minutes);
- the size that is worked out, S = m + (now - start) * (1 - m) / GrowTime, is worked out only when a growing tree is put there. That a tree
  is seen to grow little by little in between is **not** proven: a film that shows it is INFERRED; **answered 2026-12-29: it is seen to grow,
  `s(t) = min(1, 0.15 + t / GrowTime)`** (command 172 hands `GrowTime` to the drawing; the mark under "Job 150" in `docs/shared/fixes/animation-and-feedback.md`);
- the way to the tree is not walked by this code: the feller has R / 0.3 seconds and 15 more, whatever tree it is. **(corrected 2026-12-29 — Job 150:** the FreeAreaProductivity worker is timer-only (`T=int(R/0.3*1000)+15000`; no walk), but a separate `INTERNAL_Woodcutter` feedback behaviour (`0x143d40780`/`0x143d40350`/`0x143d40ba0`, walk orders `0x143d3c2f0`) DOES walk the visible worker to the tile and back; no carried prop.)** **(confirmed 2026-12-29, `checks`: the man one sees walks there, `0x143d40780` -> `0x143d3c2f0`; the way back starts in state 4, `0x143d4041b` -> `0x143d40ba0`, itself not read to its end.)**

Not read again: the messages to the drawing (173, 177) and restoring from a save.

**Who starts a feller, found 2026-12-29 by `drawing` (PROVEN), and the open point of the writer below is answered with it:** each production does. `0x14371fa40` ("OnProductionStart - Factory {} started new
production cycle.") asks its building for component 857 (`0x14371fe74 mov edx,359h`), the area, and raises bit 1 of its byte +0x1c (`0x14371fe87 or byte [rax+1Ch],2`). The tick `0x1433c5b50` (twin
`0x14ff46250`) sees the bit (`0x1433c5be6`), takes it down and lets one more set off (`0x14372a870`), as long as nobody else is just about to and no more than 32 are on the way. So one tree is felled for each `FactoryBase/CycleTime`,
as long as the tile that chance gives has a grown one. Finds it again: the text above, and `80 48 1C 02`. The writer of +0x94, which has to be another number than 3 for it, is still UNKNOWN.
**Confirmed 2026-12-29 by `drawing`** in today's exe: the way (`0x14372ae98` to `0x14372aead`), D / 5 (`0x142d6e064` to `0x142d6e08c`) and its 100 ms (`0x142d6e099`), the moment of the felling (`0x14372ab0a`), asset 99373 (`0x142ccc2b1`),
the look and turn of the stump (`0x142ccc280`: one of its looks, turned by 0 to 2 pi, both by the tile and the seed of the session).
**Our program:** `rust/files/src/felling_117.rs` reads the numbers, `rust/app/src/grove_117.rs` tells which tree falls when: one sees a tree tilt to one side and fade beside its new stump, and 6 minutes later a small tree that grows.
> **How a felled tree tilts and fades, and how the small one grows** (job 150 and the marks of `checks` there, read again and confirmed 2026-12-29 by `drawing`; built from it, the same two files):
> - Tilt: `0x1424602e0` makes the record (a second as 3E8h at `0x14246050e`), `0x142460560` goes on with it in each picture. t = seconds since the felling, w = min(1, 0.5 t^2) (`0x1424605cf` 1000, `0x1424605d7` 0.5).
>   `0x14234a060` gives the plain sum `q = (1 - w) q0 + w q1` (q1: 90 degrees over to a side that comes from the tree's place). It does **not** bring q to length 1: the shader does (`QuaternionToMatrix`,
>   `functions.fxh:926`, by `GetWorldMatrix`, `functions_model.fxh:228`). So the angle is `2 atan2(w sin 45, 1 - w + w cos 45)` and not `90 w`: 45 degrees at w = 0.5, but less than 90 w before and more after.
> - Fade: from w = 1 (1000 * sqrt(2) = 1414 ms) the alpha falls evenly from 1 to 0 in 1000 ms (`0x142460726` to `0x14246076b`), then the tree is gone. `model_tree.fx:31` turns that alpha into holes.
> - Growth: `s = min(1, StartScale + t / GrowTime)`, t since the small tree stands there: `0x1424608e0` begins it, `0x142458d8b` to `0x142458ddc` goes on, new only after a change of more than 0.001. `GrowTime` gets to
>   `CPropManager+0x80` by `0x142ccd04c` or `0x1422e6637`; the 5000 that stands there at first is overwritten.

**Short answer.** Anno 117 has no `PlantTree`/`GrowingTime` tags: tree growth is the per-building FreeAreaProductivity object's own regrow machinery. A tree's visual size is a continuous scale, not a stage/model switch: **`S(t) = m + ((t - start) * (1 - m)) / D`** (unitless scale; times ms), `m = StartScale` (Tree property `+0x1c`, default **0.15**), `D = GrowTime` (Tree property `+0x10`, shipped Template Tree **1,800,000 ms = 30 min**, missing asset fallback **10,000 ms**). A **fresh work-area tree** is spawned at scale `m` with start backdated `now - D/5 - 100` ms, so its record ends `4/5 D - 100 ms` after planting. **Felled** = the worker's FreeAreaProductivity task picks a random fully-free whole tile in the radius (`R = 0.3 tiles/s` trip time `int(R/0.3*1000)+15000 ms`), checks on arrival that the tree exists and is not still growing, then cuts instantly: tree prop removed, **`cut_tree_stump` asset 99373** placed, regrow record started at `now`. Then stump stands for `D/5` (= 360,000 ms = **6 min**); at `cut + D/5` (+100 ms window) stump is removed and young tree placed at scale `m`; at `cut + D` (= 1,800,000 ms = **30 min**) growth record dropped and tree grown/cuttable again. Total cut→cuttable = `D`. Live scaling between `m` and 1 in the renderer is partly UNKNOWN.

### (a) Stages, clock, whole formula

- **Clock (`now`, int64 ms):** `CSession` from TLS `thread[+0x88]→[+0x1c0]`; if object kind `i[+0x2c]` is 8 (also 5/6 in some sites) `now = q[session+0x618]`, else `now = q[[0x1472e6600]+0x98] + 100` (`0x142ccb146..b16d`).
- **Defaults per area `0x142ccaef0`:** region object `rm+0x40` → region GUID → Region config `+0xe8` = `Trees[1].GUID` (Forest: Roman 27743 / Celtic 27744 / Egyptian 149799) → Tree property getter `0x14c54bc50` → `rm+0xf8 = q[asset+0x10]` (`GrowTime`), `rm+0x100 = f[asset+0x1c]` (`StartScale`); missing asset: `rm+0xf8=10000` (`0x142ccaf73`) and `m=0.15` (`0x142ccaf6b` const `0x146323964`); constructor defaults `rm+0xf8=0`, `rm+0x100=0.15`.
- **Scale formula `0x142ccba20` (`0x142ccbe88..beb6`):** `S(t) = m + ((t - start) * (1 - m)) / D`, while `start <= t < start + D`; order: `xmm3=m`; `rbx=now-start`; `xmm1=float(rbx)`; `xmm0=1.0-m`; `xmm2=xmm1*xmm0`; `xmm1=float(D)`; `xmm2=xmm2/xmm1`; `S=xmm2+m`. Range `[m,1)` (restore path clamps `min(...,1)` at `0x142ccd275`). Not random, not a stage table.
- **Growth record:** map at `rm+0x50` keyed by integer tile `(x,z)`; value: x `+0x10` i32, z `+0x14` i32, start `+0x18` i64 ms (`0x142ccb050`: insert `0x142ccb367`, `0x142ccb373 mov [rcx+18h],rbx`). Modes of `0x142ccb050(rm,x,z,mode)`: mode 0 (cut) `start=now`; mode 1 (fresh Forest fill from `0x14412d1b0`) `start = now - D/5 - 100` (`0x142ccb33a..35b`, magic `/5` `0x6666666666666667` at `0x142ccb33a`, `add rbx,-64h` at `0x142ccb35b`); mode 2 (Tree Painter) `start = now - D/5`.
- **Stages (implicit, no state enum):**
  1. **Fresh plant** (`0x14412d1b0` → `0x142ccba20(rm,x,z,0)` → `0x142ccb050(rm,x,z,1)`): model posted via command 0x53 with path of one of asset 27743/27744/149799's variations, flags `0x361` (`0x142ccbf01..05`: `(1<<5)|0x341`; bit5 set because `arg4==0`), scale `m` (`0x142ccbf55`). Effective age at plant = `D/5 + 100 ms`; record still growing until `now < start + D` = `4/5 D - 100 ms` after planting.
  2. **Grown:** `0x142ccc8f0(rm,x,z)` looks up node and returns 1 iff `now < start + D` (`0x142ccc9bd..9e0`; return 0 at/after). When `0x142d6e050` returns 1, RegrowManager update unlinks/frees node (`0x14d4cbbea..c5f`). Restore spawn with `arg4=1` gives scale `1.0` (`0x142ccbdc8`).
  3. **Felled** (worker state 3 → `0x142ccbfc0`): tree prop removed (cmd 173 byte 4), stump asset 99373 spawned, stump inserted in `rm+0x1d0`, growth node mode 0 `start=now`. **(corrected 2026-12-29 — Job 150:** cmd 173 byte 4 starts a 1414.2 ms tilting fall (random horizontal direction, weight min(1,0.5*(t/1000)^2)) then 1000 ms alpha fade; prop removed ~2414 ms after cut (`0x1424602e0`/`0x142460560`), not instantly; stump 99373 spawned same tick.)**
  4. **Stump / regrow wait** `[cut, cut+D/5)`: only stump stands. For D=1,800,000: D/5 = **360,000 ms (6 min)**.
  5. **Young tree / growing** `[cut+D/5, cut+D)`: at D/5 (100 ms window; `0x142d6e050` at `0x142d6e099 add rcx,64h`) stump removed, young tree placed at scale `m`; record freed at `cut+D` = **1,800,000 ms (30 min)**. Growth record stops blocking cutting at `cut+D`.

### (b) Who picks the tree to fell

Driven by the building's FreeAreaProductivity runtime object (vtable `0x14572d3f8`; created/reused from pool by `0x1433c59b0` inside component-857 wrapper `0x1433b5d90`, vtable `0x14572d3a8`, registered as component id 857). Fields: owner building `+0x8`, productivity factor `+0x18`, worker records vector `+0x28..+0x30` (0x20 B each), record cap `+0x40` = `0x20` (32) set in `0x1433c59b0` at `0x1433c5a54`, quarter grid `+0x48..+0x70`, usable/needed `+0x74/+0x78`, gate `+0x94` initialised 3 (`0x1433c5a77`), cached trip time `+0x20`.

- **Record (0x20 B):** `+0` state i32 (0 idle, 1 "Leaving", 2 "WalkingToTree", 3 "InteractWithTree"; strings `0x145754658`, `0x145754670`, `0x145754630`, tooltip `0x14372b2e0`), `+8` timer i64 ms, `+0x10` target x f32, `+0x14` target z f32, `+0x18` target-position flag byte.
- **Tick paths:** `0x1433c5b50` (table `0x14572d3a8` slot 3) and `0x14372a160`→`0x14ff46250` (`0x14572d4c0` slot 0) call `0x14372a870(obj)` then `0x14372aa20(obj,rec)` for each record state≠0; `0x1433c5ca0`/`0x14372a200`→`0x14ff49310` call `0x14372af10(obj,rec)` for state==2. `0x14372a870` creates/reactivates one record only when `i[obj+0x94] != 3`, no record state 1, and count < cap `+0x40`. **UNKNOWN:** writer that changes `+0x94` from constructor's 3.
- **Pick `0x14372aa20` state 1:** requires grid width/4 `i[+0x58] > 0`, quarter count `i[+0x70] > 0`, `R = 0x143728200(obj)` = `min(trunc(InfluenceRadius+upgrades),20)` > 0 and RNG (`0x142d09730()+0x50`). Draws two `rand_int(0,2R)` (`0x1482f3710`), scans offsets `(k + r) % (2R) - R` around `int(ownerPosX)`, `int(ownerPosZ)` (owner building `q[obj+8]`, floats `+0x9c/+0xa4`) over `2R×2R` square until `0x14372b0b0(obj,x,z)` says all four quarter bits free (never rim tiles). If another record targets same integer tile: timer `now+1000` (`0x14372aec7 add rbx,3E8h`), stay state 1. No tile found: timer `now+3000` (`0x14372aedd add rbx,0BB8h`), stay state 1. Else target `(x+0.5,z+0.5)`, trip **`T = int(float(R)/0.3f*1000) + 15000` ms** (const `0.300000012` at `0x1463239f8`, `1000` at `0x1463245bc`, `0x14372ae98..aead add rax,3A98h`), cached in `obj+0x20` if zero, timer `now+T`, state 2.
- **Walk state 2 first entry:** once (`flag+0x18`), finalises target pos (`0x142cccab0` override if FreeAreaType==1 else `0x142ccca10` jitter), sets flag, calls `0x14372b8f0` which checks CutTree `b[asset+0x1e]` and whether tile's growth record is still growing (`now < start+D`; if so no feedback) and queues visible worker move/feedback (`0x143d5f310`, queue feedback `+0x120..+0x130`). **Arrival `0x14372af10`:** timer `now>=timer`, flag, tile still all-four-quarter free, distance `ownerPos→target <= R` (sqrt), tree exists `0x142ccadf0(rm,x,z,1,1)` true, then `0x142ccc8f0`: still growing → state 0, else state 3.
- **Cut state 3:** if `CutTree b[asset+0x1e] != 0` (default 1 `properties.xml`; 7 shipped assets and 2 templates set 0) calls `0x142ccbfc0(rm,int(targetX),int(targetZ))`. If returns true: feedback/sound asset 9899004, ground height `0x142d26880`, queues one-shot feedback `0x14d60f800` at tile (`0x14372ab26..ac1e`). Always resets state 0 (`0x14372ac23`). No separate chop timer: state 3 cuts on its tick.
- **Cut `0x142ccbfc0`:** returns 0 if no tree or `0x142ccc8f0` still growing. Else: cmd 173 byte 4 on 1×1 tile rect (`0x142ccc136` `0x1422d6c90`); compute tree pos override/jitter; spawn **stump** via `0x142ccc280(rm,&pos)` → asset lookup **99373** (`0x142ccc2b1 BA 2D 84 01 00`), variation from deterministic hash of session seed and tile (`t1=i[[0x14746ed10]+0x48]+0x18`, constants 135741/90494), yaw from hash `% 628 / 100 * 0.5`, scale 1.0, ground height `0x142d26880`, command 0x53 via `0x1422d1a50(render, session, flags=513, propId, path, &transform, owner, 21)` (`0x142ccc6a4`); inserts stump record in `rm+0x1d0`; starts growth node mode 0 (`0x142ccb050(...,0)`), returns 1.

### (c) What stands there meanwhile (whole cycle)

- Before cut: tree model from `0x142ccba20` (scale `m` at fresh plant; flags `0x361` bit5 "growing"); cannot be cut while `0x142ccc8f0` true.
- At cut `t0`: original tree prop removed by render cmd 173 byte 4 (replay `0x1422c0ae0` case 173 → `0x1422e6640`→`0x142459b10`→`0x14245c690` case 4), and **stump model asset 99373 "cut_tree_stump"** stands at tile's jittered/override position, scale 1. **(corrected 2026-12-29 — Job 150:** command 173 byte 4 starts the prop-helper fall/fade (`0x14245c690` case 4 → `0x1424602e0`/`0x142460560`); removal via `0x14245cdd0` ~2414 ms after cut, not at the cut tick.)**
- `[t0, t0+D/5)` (default 6 min): stump only (`rm+0x1d0` record exists, growth node start=t0).
- At `t0+D/5` window `[t0+D/5, t0+D/5+100 ms)`: RegrowManager update slot 51 (`0x142ccc6f0`→`0x14d4cbaa0`, vtable `0x1456d4c18`) calls `0x142d6e050` for each node in list `rm+0x58`: looks up stump by tile in `rm+0x1d0`; removes its model via command 126 (`0x1422d1fd0`→`0x14a25b8d0(render,session,stumpPropId,0)`, `0x142d6e125`) and erases stump record (`0x142d49600`, `0x142d6e136`); posts command 177 (`0x1422d7100`→`0x14a2a1800`: payload `4`, tile centre `(x+0.5,z+0.5)`, scale `m`, session index; `0x142d6e1a1`) and command 173 byte 5 on tile rect (`0x1422d6c90(...,5,4,session)`, `0x142d6e1d6`). No separate model command 0x53 here — young tree at scale `m` created/restored by command 177 (`0x14a366210`, protected) + prop-grid update 173; exact renderer effect of 177/173 not decoded (protected `0x14a366210`).
- `[t0+D/5, t0+D)`: growth node stays in `rm+0x58`; at `t0+D` `0x142d6e050` returns 1 (`0x142d6e1eb..1f4`) and caller unlinks/frees node (`rm+0x60--`, `0x14072bba0`), leaving tree grown/cuttable again. Restore path `0x142ccce90` (area/save listener: `0x142cc7c10`→`0x14d4caa70` / `0x142cc7d10`→`0x14d4cb6b0`) re-spawns every saved growing node with `S = min((now-start)*(1-m)/D + m, 1)` via same command 177+173 pair (`0x142ccd275`, `0x142ccd2a2`) and other nodes via `0x142ccba20(...,1)` (`0x142ccd0ed`); only proven place intermediate scale is sent to renderer.

### (d) Address / byte table (what · viewer today · finds again)

| addr / bytes | what code does in engine | viewer today | finds again |
|---|---|---|---|
| `0x142ccba20` (`0x142ccbe88..beb6`; `0x142ccbf01..05`; `0x142ccbf3f`) | spawns work-area tree model: Forest variation/yaw, scale `m + (now-start)(1-m)/D` if growing else 1.0 (`arg4!=0`) or `m` (fresh); flags `(flag<<5)|0x341`; posts cmd 0x53 | not used; `planted_117.rs`/`areas.rs` draw every tree at scale 1 (`grown`) | constants/offsets, call at `0x142ccbf3f`, `41 81 C8 41 03 00 00` |
| `0x142ccaef0` (`0x142ccaf59/64/6b/73`) | loads `rm+0xf8=GrowTime` (`asset+0x10`), `rm+0x100=StartScale` (`asset+0x1c`) from region `Trees[1]`; fallbacks 10000 ms / 0.15 | viewer reads neither `GrowTime` nor `StartScale` | `0x142ccaf59 48 8B 48 10`, `0x142ccaf64 C5 FA 10 40 1C`, const `0x146323964` |
| `0x142ccb050` (`0x142ccb317..35f`, `0x142ccb367/373`) | inserts growth node in `rm+0x50`: mode0 start=now, mode1 `now-D/5-100`, mode2 `now-D/5`; stores start `+0x18` | not used | magic `/5` `48 B8 67 66...`, `add rbx,-64h` `48 83 C3 9C`, `mov [rcx+18h],rbx` |
| `0x142ccc8f0` (`0x142ccc9bd..9e0`) | "still growing": node exists at `rm+0x50` and `now < start + q[rm+0xf8]`; 0 at/after end | not used | compare `0x142ccc9c8 48 3B C2`, add `[rsi+0F8h]` |
| `0x142ccc6f0`→`0x14d4cbaa0` (vtable `0x1456d4c18` slot 51 `+0x198`), `0x142d6e050` (`0x142d6e059..a0`, `0x142d6e125/136/1a1/1d6/1eb`) | RegrowManager update over `rm+0x58`: at `start+D/5` (100 ms window) removes stump cmd 126, erases `rm+0x1d0`, posts cmd 177 scale `m` + cmd 173 byte 5; at `start+D` returns 1 and caller frees node | not used | `/5` magic at `0x142d6e064`, `add rcx,64h` `0x142d6e099`, calls `0x1422d1fd0`/`0x142d49600`/`0x1422d7100`/`0x1422d6c90` |
| `0x142ccce90` (`0x142ccd0ed/275/2a2`) | area/save restore: growing nodes get cmd 177 with `min((now-start)(1-m)/D+m,1)` + cmd 173 kind 5; other nodes `0x142ccba20(...,1)` | not used | call at `0x142ccd275`; registered in `0x14d4caa70`/`0x14d4cb6b0` |
| `0x142ccbfc0` (`0x142ccc136/206/222/24f`), `0x142ccc280` (`0x142ccc2b9/6a4`) | cut: requires tree exists & not growing; cmd 173 byte 4; spawns stump asset 99373 (cmd 0x53 flags 0x201, hash variation/yaw, scale 1), records `rm+0x1d0`, starts growth mode 0 | not used (no stump asset 99373 in viewer) | `BA 2D 84 01 00` (99373), `0x142ccc136` call 0x1422d6c90, `0x1422d1a50` call |
| `0x1433b5d90` / `0x1433c59b0` (`0x1433c5a54/77/5aa2`) | creates component-857 wrapper and pooled FreeArea object (vtable `0x14572d3f8`): records cap `+0x40=32`, gate `+0x94=3`, active-list index `+0x98` | viewer reads asset tags only (`work_area.rs`) | vtables/offsets above |
| `0x1433c5b50`, `0x14372a160`→`0x14ff46250`, `0x1433c5ca0`, `0x14372a200`→`0x14ff49310` | tick paths over worker records; only state 2 gets arrival check `0x14372af10`; other states `0x14372aa20` | not used | table slots `0x14572d3a8`, `0x14572d4c0`; calls `0x14372a870`/`0x14372aa20`/`0x14372af10` |
| `0x14372a870` (`+0x28..30`, `+0x40`, `+0x94`) | creates/reactivates one record state 1 if none state 1, count<cap, gate `+0x94 != 3` | not used | record stride `>>5`, cap compare at `0x14372a8cd` |
| `0x14372aa20` (`0x14372ad18/ada1/ae73/ae98..aead/3E8h/0BB8h/ab01..ab0a`) | worker action: state1 random fully-free tile in 2R×2R, retries 1s/3s, trip `int(R/0.3*1000)+15000` ms cached `+0x20`, state2; state2 finalize target + feedback; state3 cut via `0x142ccbfc0` if CutTree, sound 9899004, state0 | not used | constants `0x1463239f8` (0.3), `0x1463245bc` (1000), `add rax,3A98h`, `add rbx,3E8h/0BB8h` |
| `0x14372af10` (`0x14372b068/079/08e`) | arrival check: timer/flag/free quarter/distance<=R/tree exists (`0x142ccadf0`)/growing check (`0x142ccc8f0`) → state 3 or 0 | not used | `89 0B` store state, calls above |
| `0x1422d6c90` (cmd 173), `0x1422d7100`→`0x14a2a1800` (cmd 177), `0x1422d1fd0`→`0x14a25b8d0` (cmd 126) | render-command writers: cmd 173 rect prop-grid update bytes 4/5 (replay `0x1422e6640`→`0x142459b10`→`0x14245c690` cases 4/5); cmd 177 `(4,pos,scale,session)` → `0x14a366210` (protected); cmd 126 remove prop by id | not used | immediates `BA AD/B1/7E`, replay switch `0x1422c0ae0` case 173/177/126, handler `0x14a366210` |
| `0x142ccc7540`, `0x1456d4c18` | RegrowManager constructor (vtable 54 slots); update slot 51 | not used | table named by `0x142ccc7540` |

### Checked with shipped 117 files
- `templates.xml` L23766 Template `Tree` → `GrowTime 1800000` (only GrowTime in files); `properties.xml` DefaultValues `Tree` → `StartScale 0.15`, `BuildSound 9818759`.
- `assets.xml`: 3 Forest tree assets 27743 "Lumberjack Trees Roman", 27744 "Lumberjack Trees Celtic", 149799 "Lumberjack Trees Egyptian" (Tree template, default 1,800,000 ms / 0.15); 99373 `cut_tree_stump` (Prop); 7 assets set `FreeAreaProductivity/CutTree 0`, 2 templates (`Production Marsh Area`, `ProductionEmbankmentArea`) `CutTree 0`, properties default `CutTree 1`, `FreeAreaType Forest`. Region `Trees` Forest GUIDs 27743/27744/149799.
- `about FreeAreaProductivity`: `PlantTree` / `GrowingTime` **NOT PRESENT** in 117 settings/exe (differ from 1800; 1800 facts not carried over).
- Worked numbers D=1,800,000 ms, m=0.15 → `D/5=360,000 ms` stump, fresh plant start `now-360,100 ms`, fresh node end `now+1,439,900 ms`, cut→tree at `cut+360,000 ms`, cut→grown at `cut+1,800,000 ms`, scale at age t = `0.15 + 0.85·t/1,800,000` (t=360,000 → 0.32; 900,000 → 0.575; 1,800,000 → 1.0).

### UNKNOWN / not checked
- Live per-tick scale ramp of a cut tree between `D/5` and `D`: `0x142d6e050` issues only one cmd 177 at `D/5` with scale `m`; formula in live spawn `0x142ccba20`/restore `0x142ccce90`. Command 177 handler `0x14a366210` (and direct fallback) lies in protected/obfuscated code (`0x14a364828` 27,656 B); whether it or renderer animates `m→1` over `D` is UNKNOWN. **(corrected 2026-12-29 — Job 150:** per-frame visible scale ramp proven in `0x1424608e0`/`0x142458310`: `s_vis(t)=min(1,s0+t/5000)`, G=CPropManager+0x80=5000 ms, reaches 1 in (1-s0)*5000 ms (4250 ms from 0.15); the 30-min `S_game=m+(t-start)(1-m)/D` is only for fellability/restore; protected cmd 177 handler inner write still UNKNOWN.)** **(WRONG, 2026-12-29, `checks`: the 5000 ms. The game overwrites it with `GrowTime`, half an hour, so the ramp one sees is `min(1, s0 + t / GrowTime)`; the mark under "Job 150" in `docs/shared/fixes/animation-and-feedback.md`.)**
- Exact effect of command 173 bytes 4/5 on prop-manager grid (cases 4/5 partially read; remove/add wording INFERRED).
- Writer that changes `+0x94` from constructor value 3 and writer of `+0x40` besides constructor; exact real tick cadence of `0x1433c5b50`/`0x14372a160`; feedback worker queue details `0x143d5f310`.
- Stump hash/yaw formula peripheral details and feedback sound 9899004 wiring not decoded to end.

### Leads confirmed / WRONG (2026-12-29, installed Anno117.exe)
- **Confirmed** from job 103/120 notes: `0x142ccba20` formula & Forest `Trees[1]` read (`0x142ccbae0`), `0x142ccb050` mode1 `now-D/5-100`, `0x142ccbfc0` stump 99373 + start=now, fallback 10000/0.15, template Tree GrowTime 1800000, StartScale 0.15.
- **WRONG / corrected:** job 103's "UNKNOWN per-frame function that advances the scale of every growing tree (`0x14d4cbaa0`/`0x142d6e050`)": `0x142ccc6f0`→`0x14d4cbaa0` is RegrowManager slot-51 update, but `0x142d6e050` does **not** advance scale each tick — only stump→tree at `start+D/5` (scale `m`) and node free at `start+D`; formula is in `0x142ccba20` (spawn while growing) and `0x142ccce90` (restore).
- Job 121 (Anno 1800 states/GrowingMap/PlantTree/GrowTick/PROP_SET_SCALE/fall 90°) used only as a question guide; none of its addresses/fields/numbers appear in 117.


## Job 138 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`properties-meta.xml`): which buildings have modules with rules of their own — PROVEN unless marked

**Read again by `checks` in today's `Anno117.exe`: confirmed 2026-12-29 in what a building's plot needs.** Whole: how many more may come
`0x143603c60`, the limit of each kind `0x1436042a0`, the boost `0x1437198d0`; in the shipped `assets.xml` the counts: 45 buildings with
`ModuleOwner` (two more places name it and are no buildings), 15 with an `AdditionalModule`, 4 with the boost of 50, 10 and 10 fields for
wet and dry ground, 16 with the number for the missing-water sign.

- `0x143603c60` counts in quarters of a module: 4 * limit less those that work, those without water and those only planned. A limit of 0
  means as many as one likes, for every kind.

Not read again: everything about water (c), the sign, (e) beyond the limit, (f) and (g), and that the limit of the silo is 1 by default.

**Short answer.** Exactly **45 buildings** carry `<ModuleOwner>` in shipped 117 `assets.xml` (30 `Production Field` = 20 PlantFarm + 10 AnimalFarm; 13 `ProductionEmbankmentModuleOwner` all PlantFarm; 2 `Production Marsh Pasture` = 1 PlantFarm + 1 AnimalFarm). Besides job 124's general placement gates, only these rules are special:

1. **Irrigation / dry replacement / missing-irrigation infolayer — 17 PlantFarm buildings (all on Egyptian soil):** 13 `ProductionEmbankmentModuleOwner` (151993, 152142, 151994, 151997, 155404, 155405, 155406, 152143, 152144, 152151, 155407, 155408, 155409) and 4 Greco-Roman `Production Field` (152141, 152152, 152153, 152145). Their modules use the `ModuleIrrigation` property (property 861 / 0x35D): `IrrigationRequirement` enum `None` (0, default), `Farmland` (1), `Dry` (2), `BoostedByFarmland` (3), and `DryReplacement` asset id. 10 buildings list a normal Farmland module + a Dry module (reverse pair); **16** set `AmountNonIrrigatedModulesRequiredForInfolayer` + `MissingIrrigationInfolayerIcon 166656` and show/remove that icon by the formula in (c); the 7 Riverbank buildings have `TerrainType2 Embankment` modules with no ModuleIrrigation block.
2. **Boosted modules — 4 AnimalFarm pastures:** 152012, 152256, 152257, 152259. Only these set **`MaxProductivityBoostForBoostedModules 50`**; their main module assets 152013, 152260, 152261, 152262 use template `ModuleIrrigatedPasture` with `IrrigationRequirement BoostedByFarmland` (3). Their working count feeds the additive productivity term in (d), `0.5 × base` when all slots are filled (150 %).
3. **AdditionalModule (silo/dovecote) — 15 buildings** (10 pastures + 5 PlantFarm fields incl. the special Blue Lotus 152107): asset allowed outside `ModuleGUID` by `ModuleOwner/AdditionalModule` (+0x40), category `AdditionalModule` (2), **limit 1 by properties.xml default** (no asset overrides additional/fertilizer limits), no adjacency needed (defaults 0), no productivity effect found; see (e).
4. **Marsh modules — 5847 (AnimalFarm Aurochs) and 5849 (PlantFarm Reed):** template `Production Marsh Pasture`; modules 5861 (`ModuleMarshField`, terrain Marsh) and 5881 (`ModulePolygonField`, terrain Marsh); 5849 overrides radius 8→0 (polygon field), 5847 keeps radius 8; see (f).
5. **Blueprint-only rules in shipped 117:** template `Villa` (Connector limit 100, `UseSingleModuleUpgrading 1`) and template `ModuleVilla` (`ModuleType VillaModule`, `ModuleParentType Headquarter`) have **0 assets** using them; VillaUrban 31032/149838 have no ModuleOwner block. `UseSingleModuleUpgrading` (+0x78) has two consumers (`0x142fc9aa0`, `0x14369dce0`) but no shipped building sets it. `FertilizerModuleData`, `AdjustModuleOrientationOnceSpecialModuleWasPlaced`, `DestroyModulesDuringMoveAllowed` (default 1), `AddModuleLimit` (default 100), `AllowModulesInSameHarbor`, `AdditionalModuleMustBeMainBuildingAdjacent`, `IrrigationLevelsWorking/Boosting` are not set by any shipped asset and do not distinguish any building.

### (a) All 45 ModuleOwner buildings by group (GUID · name · data)

- **PlantFarm, plain (15):** 2200 Roman Oats (Main 80, module 2220), 31750 Roman Hemp (**no Main limit → L=0 unlimited**, module 31751), 2693 Roman Wheat (140, 2732), 2694 Roman Grapes (100, 2743), 2698 Roman Lavender (180, 2744), 2699 Roman Olives (160, 2745), 2669 Roman Flax (140, 2682), 8579 Roman Sandarac Wood (120, 8987), 23723 Roman Celtic Grapes (100, 23743), 5971 Roman Celtic Flax (120, 29537), 5972 Roman Celtic Wheat (140, 8425), 31762 Roman Celtic Hemp (80, 31763), 31764 Roman Celtic Herbs (**no Main limit**, 31765), 2799 Celtic Barley (120, 2803), 2800 Celtic Dye Plants (100, 2804). All Template `Production Field`, radius 0, no special tag.
- **PlantFarm, irrigation/embankment (17):**
  - Normal-land dry-pair fields (6, `ProductionEmbankmentModuleOwner`, own `TerrainType2 NormalLand`, `ModuleBuildRadius 0`, `FarmType PlantFarm`, 2 ModuleGUIDs = Farmland + Dry, both Amt and icon 166656): **151993** Egyptian Barley (Main 120; 151995+154068; Amt 6), **152142** Egyptian Flax (120; 152148+154069; 6), **151994** Egyptian Sesame (100; 151996+154070; 5), **152143** Greco Roman Wheat (140; 152146+154056; 7), **152144** Greco Roman Hemp (80; 152149+154057; 4), **152151** Greco Roman Oats (80; 152154+153555; 4).
  - Greco-Roman `Production Field` dry-pair fields (4, radius 0, 2 ModuleGUIDs, **also AdditionalModule 153816**, Amt/icon): **152141** Grapes (Main 100; 152147+154039; Amt 5), **152152** Lavender (180; 152157+154040; 9), **152153** Olives (160; 152158+154058; 8), **152145** Pomegranate (160; 152150+154041; 8).
  - Riverbank/embankment fields (7, `ProductionEmbankmentModuleOwner`, inherited/proven `TerrainType2 Embankment`, radius 0, one ModuleGUID, module assets `TerrainType2 Embankment` polygon, **no ModuleIrrigation block / no DryReplacement**): **151997** Riverbank Egyptian Reed (Main 100; 152002; **no Amt/icon**, embankment-only), **155404** Riverbank Egyptian Barley (80; 155577; Amt 6), **155405** Riverbank Egyptian Flax (80; 155578; 6), **155406** Riverbank Egyptian Sesame (70; 155579; 5), **155409** Riverbank Greco Roman Oats (60; 155413; 4), **155408** Riverbank Greco Roman Hemp (60; 155575; 4), **155407** Riverbank Greco Roman Wheat (100; 155576; 7). EmbankmentReplacement pairs (bidirectional, building `Building/EmbankmentReplacement` +0x1B4; job 124(c)): 151993↔155404, 152142↔155405, 151994↔155406, 152143↔155407, 152144↔155408, 152151↔155409; 151997 has none.
- **PlantFarm, Marsh (1):** **5849** Production Marsh Celtic Reed, Template `Production Marsh Pasture`, Main 140, module 5881, radius **0 override**, no Add/Boost/Amt.
- **PlantFarm, Blue Lotus pasture (1):** **152107** Production Pasture Egyptian Blue Lotus, Template `Production Field`, FarmType PlantFarm, **Main 5, radius 8**, module 152108 (`ModuleField`, **no irrigation requirement**), **AdditionalModule 153816**, no Boost/Amt. Joins PlantFarm auto-turn/water gates but has radius and a single-tile ModuleField instead of polygon.
- **AnimalFarm, silo-only (6):** 2786 Roman Sheep (Main 3; 2787; Add 77954; radius 8), 2793 Roman Pigs (5; 2788; Add 77954; 7), 2794 Roman Horses (5; 2789; Add 77954; 7), 5974 Roman Celtic Pigs (5; 8426; Add 77955; 7), 15514 Roman Celtic Horses (5; 15515; Add 77955; 7), 5973 Celtic Sheep (3; 8168; Add 77955; 8). All Template `Production Field`, no Boost.
- **AnimalFarm, boosted (4):** **152012** Egyptian Camels (Main 3; module 152013 `ModuleIrrigatedPasture`; Add 152268; radius 8; **Boost 50**), **152256** Greco Roman Sheep (3; 152260; Add 152268; 8; 50), **152257** Greco Roman Sanga Cows (5; 152261; Add 152268; 7; 50), **152259** Greco Roman Horses (5; 152262; Add 152268; 7; 50).
- **AnimalFarm, Marsh (1):** **5847** Production Marsh Celtic Aurochs, Template `Production Marsh Pasture`, Main 5, module 5861, radius **8 inherited** (template), no Add/Boost/Amt.

### (b) `ModuleIrrigation` reader, block and enum (PROVEN)

- **Property:** block is property **861 (0x35D)** (getter `0x14c7607f0` constant `0x50820b ^ 0x508156 = 861`; wrapper `0x142a1de90` = `return 0x14c7607f0(arg1)`; copy-from-parent `0x14270a040` copies `+0x10`/`+0x14`; XML reader wrapper `0x14270a100` is in table `0x14564d028`).
- **Fields (block base):** **`+0x10` u16 `IrrigationRequirement`** (default `None`=0 from properties.xml); **`+0x14` i32 `DryReplacement`** asset GUID (0 = none). Reader **`0x14b23db40`**: reads `"IrrigationRequirement"@0x145640478` via `0x140402050` + dataset map `0x1427bb580` (4-entry pointer table **`0x145658a28`**: `0x14543cc3c` "None"=0, `0x1456528f8` "Farmland"=1, `0x145652904` "Dry"=2, `0x1456529e0` "BoostedByFarmland"=3) into `+0x10` — numbers are **places in the dataset list** (XML `<Id>`s are None 2, Farmland 0, Dry 3, BoostedByFarmland 5), not the XML Ids; likewise ModuleType values here are places Main 0, Connector 1, AdditionalModule 2, FertilizerModule 3, VillaModule 4 (XML Ids 0,2,4,11,16) (`0x14b23dbcc`), reads `"DryReplacement"@0x1456404a0` via `0x140402180` into `+0x14` (`0x14b23dbf4`). Lua enum registration `0x143a945c0` registers the same four names (`0x143a94a92` "BoostedByFarmland", `0x143a948aa` "Farmland", etc.).
- **Shipped values:** `Farmland` (1) on 10 polygon modules 151995, 151996, 152146, 152147, 152148, 152149, 152150, 152154, 152157, 152158, each `DryReplacement` pointing to its Dry twin; `Dry` (2) on 10 template-less assets 154068, 154069, 154070, 154056, 154039, 154057, 153555, 154040, 154058, 154041, each `DryReplacement` back to its Farmland twin; `BoostedByFarmland` (3) inherited from template `ModuleIrrigatedPasture` on 152013, 152260, 152261, 152262; `None` everywhere else.

### (c) Irrigation rules and whole infolayer formula

1. **Is requirement met at a tile — `0x143604520(comp,tileObj)`** (exposed by thunk `0x143680040`, table `0x14574d0d8`): resolves object at tile (`0x143176430(...,2)`), gets its Building block r2 and asset cfg ModuleIrrigation block v4. `v4==0` or requirement `None`/`BoostedByFarmland` → returns **1**. Requirement **Farmland (1)**: samples 4 quarter points (offset bytes table `0x145706488..48b` = `00 01 02 03`) via `0x14304d050` → calls `0x14304d0f0(world,point)`; returns 1 iff **all four** return nonzero. Requirement **Dry (2)**: samples the same four points with `0x14304d0f0`; returns 1 iff **none** returns nonzero. Thunk table/UI use; no direct in-game caller found.
   - `0x14304d0f0(world,point)` (444 B) is the world water/irrigation test: false if `b[world+0x50]==0` or `w[world+0x5c]!=0`; else checks fine grid `q[world+0x88]` at `((i[point]*8)>>3 - i[world+0x60])` / `(i[point+4]... - i[world+0x64])` width `+0x78/+0x7c`, else local grid around `+0x168/+0x170` via `0x14309e610`/`0x1422721f0`, else fallback `0x142c9cd30()` byte==1 and not embankment `0x14318a0c0`. Returns al (1 = irrigated/farmable point).
2. **DryReplacement pair and substitution:**
   - **`0x142c7ce20`** (caller `0x14307a6c0` in polygon field placement): for an asset with ModuleIrrigation `req ∈ {1,2}` and `DryReplacement != 0`, looks up replacement asset's block `0x14b23fb70(i[+0x14])`, requires replacement's `DryReplacement == original id` and replacement's requirement = opposite (`req==Farmland → replacement 2 Dry`; `req==Dry → replacement 1 Farmland`; `0x142c7cf01..18`); otherwise skips. So the two assets are a reciprocal pair with swapped requirements.
   - **`0x143070960`** (polygon field builder): for module asset `arg2`, if ModuleIrrigation `DryReplacement !=0` and `w[+0x10]==2` (`Dry`, 0x143070a52 `cmp cx,2; je 0x143070a60`), writes `DryReplacement` into the placement record asset slot `record+0x4` (`0x143070a60 89 45 04`), else keeps `arg2` (`0x143070a5b 89 5D 04`); when the record's dry path is active (`b[record]==0`, t8 !=0) it builds a second placement record for that DryReplacement via `0x143078680`→`0x14e3747d0` (`0x143070f3f..f6e`). Result: the reciprocal module (Farmland requirement) is substituted for a Dry-requirement module and a separate record is prepared for the dry variant.
   - **`0x14350e960`** (player polygon drag): when the module asset has `DryReplacement !=0`, initialises a placement record for that id at stack `+0x240` via `0x14e3747d0(arg5,+0x240,DryReplacement)` (`0x14350f514..53a`), and calls `0x143070960` later (`0x14350f97c`).
   - **`0x143072720`** marks build-preview record `b[+1] = 1` and `b[+3] = 1` if module asset has `DryReplacement !=0` (`0x1430727bb..7e6`); **`0x143d2dea0`** likewise sets `v9=1` in record bytes `+4/+5/+6` (`0x143d2e14d..17f`); **`0x1430762e0`** walks placed modules and keeps those with requirement ≠0 and ≠3 (Farmland/Dry, `0x143076773`, `0x1430767a1`).
   - **`0x14270a040`** copies parent ModuleIrrigation block fields into a new block; default 0 when none.
3. **Counter split `0x143600340` (owner runtime counters):** per category `cat = BuildingModule block +0x14`, three quarter-module counters at `ownerComp + 0x70 + cat*12`:
   - `+0x70` = working/irrigated quarters; `+0x74` = non-irrigated/Dry quarters; `+0x78` = blueprint/not-yet-built quarters (inactive object `b[obj+0xb4]&1 == 0` → `v1=2`, counter `+0x78 += count*4` at `0x143600383/0x1436003b2`).
   - Active branch (`0x143600421`): checks module's ModuleIrrigation block exists; if the owner/main ModuleIrrigation requirement is **3 BoostedByFarmland** (`0x1436004c7 cmp [rax+0x10],3`), requires world water registry `t4+0x50 !=0`, `w[t4+0x5c]==0`, owner pos `+0x9c/+0xa4`, and calls `0x14304d0f0(t4,pos)` → `r15b`; when `r15b !=0`, adds `count` to **`ownerComp+0x50`** (boosted working count, `0x143600642`). State byte `bl` from properties 386/881 chooses working vs non-irrigated: `bl==1 → +0x70 += count*4`, `bl==0 → +0x74 += count*4` (after `0x1436005bd..5c1`, `0x14360038e..3b2`); toggles `b[blocked+0x1c]&1` and calls feedback wrappers `0x1500668f0(...,0)` / `0x150076710(...,25,bl==0,1)` when changed (`0x1436005d1..62d`).
   - `0x1436050d0` (`AddPolygonSubtiles`): if flag `arg4 != 0` → `+0x78 += count` and jumps out (`0x14360536c..3c5`); else if module asset requirement == 2 (`Dry`) → `+0x74 += count` and jumps out (`0x1436053cc..3d6`); else → `+0x70 += count` (`0x1436053db`). So Dry-requirement polygon subtiles go to the non-irrigated counter.
4. **Infolayer icon — `0x14fb73510`** (called via `0x1436014f0` from `0x143600340` at `0x143600404` and `0x1436050d0` at `0x14360543c`): only if world `t2=q[session+0x1f0]+0xc8` exists with `b[t2+0x50]!=0`, host building block r1 exists, **`FarmType == 1` (PlantFarm)** (`0x14fb735b0`), **icon asset `i[r1+0x74] != 0`** (`0x14fb735ba`), and target property **400** (`vt2(400,1)`, `0x14fb735d6`, infolayer/room component) exists:
   - `n_nonirr = ((c74 + c70) >>s 2 with sign correction) - c70 / 4` where `c70 = i[comp+0x70]`, `c74 = i[comp+0x74]` (Main category counters; units = quarter modules; for non-negative counters this is `(c74+c70)/4 - c70/4`, i.e. total built modules minus working modules = non-irrigated modules; exact code `0x14fb73612`).
   - `L = 0x143603d90(comp,0)` (effective Main limit incl. bonus).
   - `x = min(n_nonirr, L - c70/4)` (`0x14fb73635`).
   - if `x == 0` or `x < i[r1+0x70]` (`AmountNonIrrigatedModulesRequiredForInfolayer`): remove icon `0x14ffa3740(r2, i[r1+0x74], 0)` (`0x14fb73664..6d`); else add icon `0x14ff9df30(r2, i[r1+0x74], 0, &out)` with timestamp `now + q[r2+0x18]` (`0x14fb7363c..5d`, `0x14ff9e0cc..101`).
   - Shipped threshold/icon: 16 assets (all 12 embankment with Amt + 4 Greco PlantFarm fields 152141/152152/152153/152145), threshold 4–9, icon 166656; 151997 Riverbank Egyptian Reed has neither tag.

### (d) Boosted-module productivity (whole formula)

- **Base additive term `0x1437198d0(comp)`:** if `q[comp+8]==0` or `q[comp+8]+0x20==0` → 0; `r1 = 0x14c4ec090(q[comp+8]+0x20)` (ModuleOwner block); if none → 0; `r2 = comp.vt2(346,1)` (runtime owner component); if none → 0; `L = 0x143603d90(r2,0)`; if `L == 0` → 0; else **`P_boost = float(min(i[r2+0x50], L)) * (f[r1+0x68] / float(L)) / 100`** (`0x143719960`: `f[block+0x68]` is `MaxProductivityBoostForBoostedModules`; `i[comp+0x50]` is the boosted working-module count from `0x143600340`). Range 0..`Boost/100`; for Boost 50 and all L modules boosted: 0.5.
- **Area factor `0x1437197d0(comp)`:** no ModuleOwner → 1; with block and `i[block+0x10] > 0`: `t3 = i[comp+0x70] / 4`; `t4 = float(min(t3, L0)) / float(i[block+0x10])` where `L0 = 0x143603d90(comp,0)`; if `t4 >= 1` return `t4`; if `t4 < 1` and Fertility block `0x142a1d5d0(hostcfg)` has `f[+0x18] > t4` → 0 else `t4`; missing block → 0.
- **Target productivity `0x14ff28e80(comp)`** (re-read today): `f[+0x1b0] = 0x1437198d0`; `f[+0x1b4] = 0x1437197d0`; `f[+0x1b8] = FreeAreaProductivity (857) f[+0x18]` if block present and host `b[+0xb4]&1`, else `-1` if present host inactive, else 1; `f[+0x1bc] = Maintenance (860) f[+0x68]` else 1; **`f[+0x1c4] = P_target = max(0, (f[+0x1c0] + f[+0x1b0]) * f[+0x1b4] * f[+0x1b8])`** (`0x14ff28f6e`), where `f[+0x1c0]` = factory base + Buffable/100 (job 109). Units: factor (1.0 = 100 %); `P_boost` additive to base, so 4 boosted pastures at full L with Boost 50 reach `1.0 + 0.5 = 1.5` before factors.
- **Requirement `BoostedByFarmland` (3) uses:** `0x143600340` count + water test at `0x1436004c7/0x14360050c/0x143600642`; `0x14f93b3f0(moduleObj,pos)` checks module asset requirement ==3 (`0x14f93b43d`), checks tile quarter bitmap in world grid, and calls feedback `0x150076710(prop403,26,ok,1)` (`0x14f93b613`; semantic of feedback id 26 UNKNOWN); Lua `IrrigationRequirementOfMainModule` `0x1445652f0` → `0x143606130(owner,0)` returns GUID of a ModuleGUID whose BuildingModule category is 0 (Main), then reads its ModuleIrrigation `w[+0x10]` converted to enum string via `0x143b06cc0`; other Lua getters `AmountIrrigatedModules` (`0x144550eb0` returns `i[comp+0x70]/4`), `AmountIrrigatedModules_CapAtLimit` (`0x144551040` returns `min(L, i[comp+0x70]/4)`), `HasAdditionalModule` (`0x144550790` → `0x143604330`), `HasFertilizerModule` (`0x144550500` → `0x143604390`), `GetModuleCountBP`/`GetModuleLimitForGUID` (`0x143604120`/`0x143604200`).

### (e) AdditionalModule / module categories (PROVEN/data)

- `BuildingModule/ModuleType` default is **Main (0)** (`properties.xml` DefaultValues); template/asset categories shipped: **Main** all field/pasture/marsh modules (templates `ModulePolygonField`, `ModuleField`, `ModuleMarshField`, `ModuleIrrigatedPasture` leave ModuleType unset); **AdditionalModule (2)** on the 4 assets Template `ProductionModuleSilo`: **77954** Module Silo Roman, **77955** Module Silo Roman Celtic, **152268** Module Silo Greco Roman, **153816** Module Dovecote Egyptian (all `<BuildingModule><ModuleType>AdditionalModule</ModuleType>`). No shipped asset has Connector (1), FertilizerModule (3) or VillaModule (4); template `ModuleVilla` only.
- 15 owners set `ModuleOwner/AdditionalModule` (+0x40) (one asset id): **77954** → 2786, 2793, 2794; **77955** → 5974, 15514, 5973; **152268** → 152012, 152256, 152257, 152259; **153816** → 152107, 152141, 152152, 152153, 152145. No owner sets `ModuleLimits/AdditionalModule`, so `i[block+0x10+4*2] = 1` from `properties.xml` DefaultValues ModuleOwner (`<AdditionalModule><Limit>1</Limit>`), same for FertilizerModule limit 1 (no fertilizer module asset exists in 117 data). `0x143603c60` quota accepts the module id when it equals `i[block+0x40]` (`0x143603ce5`) or `i[block+0x48]` (`0x143603cea`) even if not in `ModuleGUID`; limit getter `0x1436042a0` returns slot `i[block+0x10+4*type]` for type 1..4 and Main `0x143603d90` for type 0; `L==0` returns `0x7fffffff` (unlimited; confirmed 2026-12-29 by job 124). `AdditionalModuleMustBeMainBuildingAdjacent` (+0x44) and Fertilizer `MustBeMainBuildingAdjacent` (+0x4c) are absent in shipped data → no touch requirement. `0x143604fb0` radius sums only models from `ModuleGUID` (not AdditionalModule asset).
- Live-module checks: **`0x143604330`** resolves owner component ref `+0x28` (AdditionalModule) (`0x1437c4a40`), validates ref, returns `b[q[comp+0x30]+0xb4] & 1`; **`0x143604390`** does same for `+0x38` (FertilizerModule) (`0x1437c4a40`, flag of `q[comp+0x40]`). Used by Lua `HasAdditionalModule`/`HasFertilizerModule`, auto-turn trigger (`0x1436003b9/3c5`: call `0x143600860` only when a live Additional/Fertilizer exists, `arg6==0`), and build submit `0x143150c30` at `0x143151d12/1e` (when owner has live Additional/Fertilizer, skips the slot-transfer block after `0x14fe63970`; exact effect UNKNOWN). No productivity/irrigation consumer of AdditionalModule found; the silo/dovecote is a quota-limited decorative/additional module.

### (f) Marsh, terrain and FarmType-specific rules

- **Marsh modules (5861, 5881):** both `TerrainType2 Marsh` (`5861` via template `ModuleMarshField`, `5881` own asset `Building`); placement passes the terrain mask only on marsh terrain (general job 124 terrain gate `0x1435010f0`: `TerrainType2` bitmask `Building block +0x48`, bit 4=16 Marsh; bit 5=32 MarshStatic; bit 2=4 Embankment, bit 3=8 NormalLand). 5861 Template `ModuleMarshField` (plain `BuildingModule`, default Main, single-tile ModuleField behavior); 5881 Template `ModulePolygonField` (`Constructable/ConstructionMode Polygon`). 5847 radius 8 inherited from `Production Marsh Pasture` template (`ModuleBuildRadius 8`, Main limit default 3 overridden to 5); 5849 overrides `ModuleBuildRadius 0` (and Main 140), so its polygon field uses the no-radius touch rule of job 124 (`IsNotAdjacent` mask bit 0x40 test in `0x143603540`/`0x143507d20`).
- **Riverbank modules (152002, 155577–155579, 155413, 155575, 155576):** `TerrainType2 Embankment` (bit 2 = 4) and Template `ModulePolygonField`; same terrain mask rule; no ModuleIrrigation block.
- **FarmType gate:** enum `w[block+0x6c]`: 0 NoFarm default, 1 PlantFarm, 2 AnimalFarm (`0x1456597f8`). **`0x143600860` auto-turn** exits immediately unless `w[block+0x6c] == 1` (`0x1436008fe`); reads `b[block+0x45]` `AdjustModuleOrientationOnceSpecialModuleWasPlaced` (`0x143600964`; absent in all shipped assets/templates → default 0); mechanics in job 124 (axis from existing Main modules via `0x143600e70`/`0x143600da0`, sets `f[obj+0xa8]` to `0/π` for axis class 1 or `π/2/3π/2` for class 2 and calls protected `0x14f1c9ef0`). So auto-turn applies to all **34 PlantFarm** buildings (the 15 plain + 17 irrigation + 5849 + 152107), never to AnimalFarm. **`0x143605ef0`** returns 1 only for `FarmType==1`, `q[+0x50]!=0`, and world water/field registry `q[0x142cf8910+0x50]+0xc180` lookup `0x1435f2220(hostId)` (`0x143605f1a..48`); `0x143605f60` then creates feedback behaviour id 10 (`0x143e2c810(...,10)`) and stores index at `comp+0xc8` (`0x14360606a`); `0x1436000d0` is the table callback (table `0x14574dd80`) gated on host active `b[+0xb4]&1` and `u16(arg2)==0`; `0x14fb73510` infolayer also FarmType==1 only. AnimalFarm has no distinct FarmType==2 branch in the module code checked.

### (g) Villa / GuestHouse / unused templates (data-proven; module rules dormant)

- Templates with ModuleOwner or module rules having **0 shipped assets** using them: `Villa` (ModuleLimits Connector 100, `UseSingleModuleUpgrading 1`, `<Villa/>`, StorageType Villa), `ModuleVilla` (BuildingType BuildingModule, ModuleParentType Headquarter, ModuleType VillaModule), `AdditionalModule` (template), `RecipeFarm` (ModuleBuildRadius 10), `ResidenceBuildingWithModule` (`<ModuleOwner/>`). **31032 "Villa 01 Roman" and 149838 "Villa Greco-Roman"** use Template `VillaUrban` (no ModuleOwner block); variant **31050** uses `BaseAssetGUID 31032` with partial overrides. `<Villa><GuestHouse>…</GuestHouse></Villa>` links **31032→87351**, **31050→87350**, **149838→149839**; GuestHouse assets 87350/87351/149839 use Template `GuestHouse` (UniqueType Guesthouse, `Building/ModuleParentType Headquarter`, GUIType Guesthouse), **not** BuildingModule. VillaUrban template also defines `Villa/CustomPrestigeThresholds` items `{Threshold,GrantGuesthousePermit|GrantItemSocket}`; reader `0x142bc3900` reads `CustomPrestigeThresholds`/`GuestHouse` (GuestHouse `+0x2c` via `0x142bc3900`? about GuestHouse exe takes `0x142bc3900 -> [arg1+0x2c]`; `GrantGuesthousePermit` `0x142bc3660 -> [arg1+0x5]`); `VillaModuleCount` Lua reads slot 4 limit; 7 quest objectives `ConditionModuleCount` (ModuleType `VillaModule`, ObjectGUID 31032; quests 77824, 77867, 93068, 93071, 99216, 99220) exist in data. Because no shipped asset carries Template Villa/ModuleVilla and 31032/149838 have no ModuleOwner block, their ModuleOwner defaults (Main 0, Additional 1, Fertilizer 1, no ModuleGUID) allow no modules; GuestHouse/Villa mechanics beyond the data/reader are out of this job's scope (UNKNOWN whether cut content or runtime-only). `0x14c7607f0`-style default blocks use properties.xml defaults.
- **`UseSingleModuleUpgrading` (+0x78) consumers (dormant, no shipped asset sets tag):** `0x142fc9aa0` (4204 B): for an object list entry, `al = (ModuleOwner block exists && b[block+0x78]!=0)` (`0x142fca29a..2ae`); this byte is tested with record flag `b[r13+4]` and `i[r13] < 1` to send the entry to `0x142fca393` instead of the normal path (`0x142fca2b5..2d1`). `0x14369dce0` (5122 B, build-mode hover/target update): when hovered building's `ModuleOwner` block has `b[+0x78]!=0` (`0x14369e70a..70e`), jumps to `0x14369e7c3`, skipping the per-module list scan/highlight (`b[arg1+0x210]=1`, vector `+0x10..+0x18`, calls `0x1436dda80`). Both callers/actions: `0x142fc9aa0` from `0x142fd3b90`, `0x142fd9a60`, `0x142fe1dc0`; `0x14369dce0` from `0x14369cea0`.

### Address / byte table (what · viewer today · finds again)

| addr / bytes | what code does in engine | viewer today | finds again |
|---|---|---|---|
| `0x14b23db40` (281 B), wrapper `0x14270a100`, table `0x14564d028`, copy `0x14270a040` | XML reader of property 861 `ModuleIrrigation`: `IrrigationRequirement`→u16 `+0x10` by `0x1427bb580`/`0x140402050`, `DryReplacement`→i32 `+0x14` by `0x140402180`; copy-from-parent copies +0x10/+0x14 | not used (`modules.rs` reads ModuleOwner only, no ModuleIrrigation) | strings `0x145640478`/`0x1456404a0`; enum table `0x145658a28`; reader in `0x14564d028` |
| `0x14c7607f0` (346 B), wrapper `0x142a1de90` | property 861 getter on an asset cfg (constant `0x50820b ^ 0x508156 = 0x35D` = 861) | not used | constant XOR; callers `0x1436045b4`, `0x143070a3d`, `0x14350f514`, `0x143076760`, `0x144565371`, `0x14f93b42a` |
| `0x143604520` (551 B), thunk `0x143680040`, table `0x14574d0d8`; `0x14304d050` (146 B), `0x14304d0f0` (444 B) | requirement-met test at tile: Farmland needs all 4 points `0x14304d0f0` true; Dry needs none; None/Boosted true; `0x14304d0f0` world irrigation/water grid test | not used | `0x1436045fb` cmp req 1, `0x143604604` cmp req 2; offsets table `0x145706488` bytes 00..03; `0x14304d0f0` calls at `0x14304d0b2`/`0x14304d721` |
| `0x142c7ce20` (439 B) | dry-pair verifier: req∈{1,2}, DryReplacement !=0, reciprocal replacement with opposite req | not used | `0x142c7ceaa..f18`; caller `0x14307a6f0`→`0x14307a6c0` |
| `0x143070960` (3004 B), `0x14350e960` (5204 B), `0x143072720` (554 B), `0x143d2dea0` (1227 B), `0x1430762e0` (1980 B) | polygon field builder/drag record dry substitution & secondary DryReplacement placement record; preview flags when DryReplacement exists; lists modules req 1/2 | not used; `modules.rs` reads raw tags only | `0x143070a52 cmp cx,2; je 0x143070a60`; `0x14350f514`; `0x1430727c9`; `0x143076773`/`0x1430767a1` |
| `0x1436050d0` (914 B), `0x143600340` (778 B), `0x143603c60` (304 B), `0x1436042a0` (79 B), `0x143603d90` (811 B) | polygon subtiles/counters (+0x70 working, +0x74 non-irrigated/Dry, +0x78 blueprint; +0x50 boosted count); quota recognizes ModuleGUID + AdditionalModule +0x40 + Fertilizer +0x48; limit getter slot 1..4 else Main effective L0+bonus; L=0 unlimited | not used; `modules.rs` reads limits/radius raw | `0x1436053cc 66 83 78 10 02`; `0x1436003b2`; `0x1436004c7 66 83 78 10 03`; `0x143600642 01 5F 50`; `0x143603ce5/cea`; `0x143603d20` |
| `0x14fb73510` (468 B), wrapper `0x1436014f0`; `0x14ff9df30` (651 B), `0x14ffa3740` (158 B) | works out non-irrigated Main module count and shows/removes infolayer icon block+0x74 when `min(count, L - working) >= block+0x70`, only PlantFarm; helper adds/removes infolayer icon with timestamp | not used | `0x14fb735b0` FarmType 1; `0x14fb735ba` icon !=0; `0x14fb73612` formula; `0x14fb735d6 vt2 400`; calls `0x14ff9df30`/`0x14ffa3740` |
| `0x1437198d0` (160 B), `0x1437197d0` (245 B), `0x14ff28e80` (449 B) | base boost term `min(comp+0x50,L)*(block+0x68/L)/100`; area factor min(comp+0x70/4,L)/limit with fertility check; target `max(0,(base+boost)*area*freeArea)` | not used (productivity rules read raw tags only) | `0x143719960` formula; `0x143719877 t3/4`; `0x14ff28f6e vmovss [rbx+1c4h]`; bytes `0x143719960`, `0x143719877` |
| `0x143600860` (1337 B), `0x143600e70` (1662 B), `0x143600da0` (47 B), `0x143605ef0` (97 B), `0x143605f60` (293 B), `0x1436000d0` (55 B) | auto-turn Main modules only FarmType==1; helper scans existing Main modules axes; PlantFarm watered/field registry gate and feedback behaviour id 10 | not used | `0x1436008fe cmp [r2+6Ch],1`; `0x143600964 b[r2+45h]`; `0x143605f1a`; `0x143605ff9 0x143e2c810(...,10)` | **(Clarified 2026-12-29 — Job 147:** these are the farm-field **worker spawner** gate/start (FarmFieldConfig map), not a watered/field registry gate.)**
| `0x14f93b3f0` (672 B), wrapper `0x14350ac90` | requirement BoostedByFarmland module: tile-quarter bitmap check and feedback `0x150076710(...,26,...)` | not used | `0x14f93b43d cmp [r2+10h],3`; `0x14f93b613`; `0x14f93b42a` |
| `0x143606130` (201 B), `0x1445652f0` (440 B), `0x143b06cc0` (286 B), Lua getters `0x144550eb0`/`0x144551040`/`0x144550790`/`0x144550500`/`0x143604120`/`0x143604200` | Lua module-owner API: Main module GUID by category; IrrigationRequirementOfMainModule; enum→string; counts/limits/has-additional/fertilizer | not used | strings `IrrigationRequirementOfMainModule` `0x1457c3258`, `AmountIrrigatedModules`, `HasAdditionalModule`; `0x1436061d0 cmp w[r3+14]` |
| `0x143604330` (81 B), `0x143604390` (81 B), `0x143150c30` at `0x143151d12/1e` | live AdditionalModule/Fertilizer ref checks; submit skip when live special module | not used | `0x14360433d`/`0x14360439d` call `0x1437c4a40`; `0x143604380 b[+0xb4]&1`; `0x143151d12`/`d1e` |
| `0x142fc9aa0` (4204 B), `0x14369dce0` (5122 B) | UseSingleModuleUpgrading (+0x78) consumers: object-list entry classification; build-mode hover skips module scan/highlight | not used | `0x142fca2a4 80 78 78 00`; `0x14369e70a 80 78 78 00`; callers `0x142fd3b90`/`0x142fd9a60`/`0x142fe1dc0`/`0x14369cea0` |
| `0x143a945c0` (2151 B), `0x143606130` (201 B) | Lua enum registration for IrrigationRequirement names; Main-module lookup by ModuleType category 0 | not used | `0x143a94a92` "BoostedByFarmland"; `0x143606180..1f5` |
| `0x142bc3900` (1431 B), `0x142bc3660` | Villa property reader: `CustomPrestigeThresholds` vector and `GrantGuesthousePermit` byte `+0x5`, `GuestHouse` asset id `+0x2c` | not used | strings `CustomPrestigeThresholds` `0x1456a4db0`, `GrantGuesthousePermit` `0x1456a4df8`, `GuestHouse` `0x1456517f0` |

### UNKNOWN / not checked
- Exact runtime effect of the second DryReplacement placement record (`0x143070960`/`0x14350e960`) and when the engine flips a placed polygon between normal and Dry assets (e.g. drought/season state); counters + pair verification are proven, visual swap timing not traced. `0x1430762e0` purpose beyond collecting req 1/2 modules not fully decoded.
- Semantics of feedback id 25/26 in `0x150076710` and property 881 / property 400 block internals; what property 881 does (`0x1436005a9` → `q[rax+0x68]==0`) UNKNOWN.
- Exact effect of Additional/Fertilizer live-module skip in `0x143150c30` (`0x143151d12..d23`) — no effect on quota/placement tests in job 124; no shipped FertilizerModuleData/asset.
- Villa/GuestHouse gameplay (prestige thresholds, guesthouse permit count, ModuleParentType Headquarter use for non-module GuestHouse buildings) not decoded; no shipped asset uses Villa/ModuleVilla templates, so no shipped building has UseSingleModuleUpgrading or VillaModule.
- `IrrigationLevelsWorking/Boosting` (+0x5c/+0x60) reader proven (job 124) but no shipped value and no consumer found; `DestroyModulesDuringMoveAllowed`, `AddModuleLimit`, `AllowModulesInSameHarbor` consumer paths outside the 45-asset scan not exhaustively re-read; defaults from properties.xml only.
- No viewer run; docs-only. Existing job-124 statements re-read today and unchanged except where job 124's own checks already marked `IsNotAdjacent`/`L=0`.


## Job 141 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs`/`pattern` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`properties-meta.xml`; subagent 141A, parent raw-verified `0x1435088c0`, `0x1435031b8`, `0x143501ae6`, `0x143501b65`, `0x1434fce80`, bytes `0x1435089a2`, `0x1435089f8`, `0x143508a50`, `0x143508a9e`): how the game picks the look and turn of a pasture or field piece — PROVEN unless marked

**Read again by `checks` in today's `Anno117.exe`, 2026-12-29: the formula is confirmed, but WHEN it is used is WRONG.** Whole: `0x1435088c0`
(all numbers and shifts by `code`), `0x14f907c80`, `0x1434fce80`; the place of the call in `0x143502da0`; `0x14f9314a0`.

- **WRONG, 2026-12-29:** "called once per footprint cell/tile", and "Random fallback is NOT the placed pasture look". The loop in
  `0x143502da0` goes over the **pieces of a pulled area**, one call for each piece, with the whole-number part of that piece's own place.
  `0x14f9314a0` works out how many steps the mouse was pulled along each side (0 and 0 for a plain click), and `0x1435031a1` to
  `0x1435031ab` (`cmp [rbp+70h],0; jg`, `cmp [rbp+74h],0; jle`) **skip the call when both are 0**.
- So: **several pieces pulled in one go** get look and turn from their tile by the formula below. **One piece laid by a click** keeps the look
  that was drawn for it: `0x14f907c80` draws one of the N looks, each as likely, when the building mode begins (`0x1434fcf4f`) and after
  each laying (`0x143501ae6`). Its turn is the player's; after each laying it goes on by the formula of the turn, with the tile of the piece just laid
  (`0x143501b1e` to `0x143501b6a`), unless the test at `0x143501adb` skips both (what `0x1431509f0` asks: not read).
- Ours to know: the viewer has no place on a map, so x and z are those of the scene, as in `field_looks_1800.rs`.

Not read again: the marsh branch, the fields drawn as polygons, the count of looks behind `0x150198a90`, the start direction `0x1434fd070`.

**Short answer.** For the single-tile pasture/marsh modules of Anno 117 (`ModuleField`, `ModuleIrrigatedPasture`, `ModuleMarshField`, 12 assets with `Object/Variations`), **look and turn are a deterministic function of the tile alone**, using the same 32-bit hash as Anno 1800 (`mix32`) with the same two constants `0xB0BF` (look) and `0x1617E` (turn). **No neighbour is read and no random number is used for the look of a placed pasture piece.**

- **Who picks:** the ghost-validation function `0x143502da0` calls **`0x1435088c0`** once per footprint cell/tile (`0x1435031b8 e8 03 57 00 00`). `0x1435088c0` writes the look index into `CBuildModeObject+0x8C` (placement key `+0x88`: `+0` skin slot, `+4`s Variation = `+0x8C`) and rotates the direction byte `+0x28`. The preview object `0x143505b00` then gets that Variation (`SetVariation 0x143383a80` at `0x143505ffc`) and that yaw; on left-click (`0x143509800` slot 21 → `PlaceObjects 0x143501570` with arg3=0) this preview object is handed to the manager (`0x14e869820`), so the placed piece keeps the hash look and yaw.
- **Gate (`0x1435088c0`, checked in this order after the dormant map lookup):**
  1. asset cfg exists; Building block (property 339, getter `0x1429f5210`) exists;
  2. `Building+0x144` **`BuildModeStartVariation` == -1** (default -1 from `properties.xml:2598`; no 117 asset sets it);
  3. `Building+0x190` **`VariationControl` == 1 `ByPlayer`** (enum table below; default `Static` = 0).
  If any fails, `0x1435088c0` returns without touching Variation or direction.
- **Look:** `look = H(x, z, 0xB0BF) % N`, `N` = number of `Object/Variations/Item` of the asset for the current skin slot (`0x1437948d0` → `0x150198a90`; skin slot 0 = default list: 3 for 11 of the 12 modules, 2 for Blue Lotus 152108). If `N = 0` → Variation 0.
- **Turn:** `q = 0`; if `BuildModeRandomRotation` (`Building+0x8C`) == 90 → `q = H(x, z, 0x1617E) & 3`;
  if == 180 → `q = (H(x, z, 0x1617E) & 1) * 2`;
  else 0. Each unit of `q` subtracts **2 octants = 90°** from the direction byte (table `[6,7,0,1,2,3,4,5,8]`, i.e. `dir → (dir−2) mod 8`):
  **`dir_final = (dir_base − 2*q) mod 8`, `yaw = base_yaw − 90°*q (mod 360°)`**; `dir_base` is the build-mode/player direction in `+0x29` (restored to `+0x28` at `0x14350314e` before the hash call). Final placement quantizes to the 45° octant table `(0, π/4, π/2, 3π/4, π, 5π/4, 3π/2, 7π/4)` and recomputes `floor((yaw+π/8)/(π/4))*π/4 mod 2π` (`0x14351bd75..0x14351bdca`).
- **Neighbours:** not read for any field/pasture module. `InfluencedByNeighbors` exists only on 8 residence assets in 117 (3087, 3141, 3142, 3145, 150586, 150587, 6475, 6514), none field/pasture; the neighbour chooser `0x143706710` is only called for such buildings (not decoded here).
- **Random fallback (`0x14f907c80`, LCG `rand15 % N`) is NOT the placed pasture look:** it only sets the build-mode object's initial look on entering build mode (`0x1434fce80`, force=1) and the *next* ghost's starting look after a commit (`0x143501570` commit block, force=0, only when arg3=0). While hovering a tile for a `ByPlayer` field, `0x143502da0` → `0x1435088c0` overwrites `+0x8C` with the tile hash before the preview is created/updated; the placed object keeps that preview. It matters for `VariationControl` 0/5/6 buildings (and is skipped for 2 Religion, 3 MonumentEvent, 4 AqueductConsumer) and for the initial look of assets whose `VariationControl` is not `ByPlayer`. **Marked 2026-12-29 (Job 160): its exact draw is `Variation = (RNG15() + old) %u N`, `old = i[CBuildModeObject+0x8C]` before the store (`0x14f907d2a add eax,[rdi+8Ch]`, `0x14f907d32 div eax,esi`; 0 on a fresh build-mode object from ctor `0x1434fb090` zeroing qword `+0x88` at `0x1434fb0f4`); the three silos are `VariationControl Static` (0) and take their 0/1 look from this draw — see "Job 160" below.**
- **Plant fields (`ModulePolygonField`, 33 assets, e.g. Roman Oats 2200/module 2220):** these carry **no `Object/Variations`** (0 looks; their appearance is the `Polygon/Path` polygon mesh built by the polygon field manager `0x143070960`, subtiles counted by `AddPolygonSubtiles 0x1436050d0`). They do carry `VariationControl ByPlayer` and `BuildModeRandomRotation` (template 180; 21 of 33 assets override 90), but the per-tile Variation picker has nothing to index; no per-tile CGameObject look/turn picker was found on the polygon path.
- **MarshBuilding override (`0x14f930a70`):** when a placed asset carries property **356** (block fields `+0x10` bool, `+0x14/+0x18` assets; matches `MarshBuilding` `CanBePlacedOnNonMarsh`/`AllowLandPlacement`/`AllowMarshPlacement`, INFERRED name) with `+0x10 != 0`, record Variation is overwritten with 0/1 from the world water/marsh grid test `0x14304d580`. 9 shipped assets set `CanBePlacedOnNonMarsh 1` (4 Production Marsh, 3 CityInstitutionBuilding_Marsh, MeshlessConstructable, Slot_Marsh; templates `IrrigationPropagationSource_Marsh`, `Warehouse_Marsh`). **None of the 12 pasture/marsh modules is affected**: `ModuleField`/`ModuleIrrigatedPasture`/`ModulePolygonField` have no MarshBuilding block; `ModuleMarshField` 5861 inherits an empty `<MarshBuilding />` (default `CanBePlacedOnNonMarsh` false).

### Whole formulas (order, units, ranges; all arithmetic uint32 wrapping)

Let tile coordinates be the integer/floored world tile `(x, z)` (the engine passes `int(x)`, `int(z)` by `cvttss2si`; map tiles are non-negative, so int = floor).

```
H(x, z, c):                       # 117 0x1435088c0; identical sequence to 1800 0x140b33930 / quay_1800::mixed
    n = uint32(x) + (uint32(z) << 16) + c
    n = n + ~(n << 15)          # bytes: lea ecx,[r8+C]; mov eax,ecx; shl eax,15; not eax; add ecx,eax
    n = (n ^ (n >> 10)) * 9
    n = n ^ (n >> 6)
    n = n + ~(n << 11)
    return n ^ (n >> 16)

look_raw = H(x, z, 0xB0BF)        # 0xB0BF at 0x1435089aa
look     = (N == 0) ? 0 : (look_raw %u N)      # unsigned div at 0x143508a9e; N from 0x1437948d0/0x150198a90

turn_raw = H(x, z, 0x1617E)       # 0x1617E at 0x1435089f8
R = Building+0x8C (BuildModeRandomRotation, integer degrees)
q = 0
if R == 90 : q = turn_raw & 3
elif R == 180: q = (turn_raw & 1) * 2
dir_final_octant = (dir_base_octant - 2*q) mod 8     # table [6,7,0,1,2,3,4,5,8], 0=0°,1=45°,...,7=315°
yaw_final = wrap(base_yaw - 90° * q, 360°)            # final placement rounds to nearest 45° (same value here)
```

`0x1435088c0` exact control flow:
1. Resolve asset cfg `vt3(assetId)`; `Object = 0x1429fa990(cfg)` (r15); `Building = 0x1429f5210(cfg)` (rsi).
2. Look up `(x,z)` in **dormant vector** `CBuildModeObject+0x2B0` (binary search `0x143572190`; 16-byte entries `{i32 x, i32 z, i32 Variation, u8 dir}`). If found: `+0x8C = entry+8`, `+0x28 = entry+0xC`, return (no hash). No writer of this vector was found (ctor `0x1434fb090` sets begin/end/cap null at `0x1434fb42f/436/43d`; dtor `0x1434fba00` frees it at `0x1434fbcdf`; only readers `0x1435088c0` and `0x143505b00`) → dormant/UNKNOWN, never hits in shipped code.
3. If `Building == 0` return; if `i[Building+0x144] != -1` return; if `w[Building+0x190] != 1` return.
4. Compute `look_raw` from `(x,z,0xB0BF)` and store to `+0x8C` (`0x1435089db`).
5. If `Object == 0` → store `+0x8C = 0`, return (no turn hash).
6. `R = i[Building+0x8C]`; if `R != 0`: compute `turn_raw`; `R-90 == 0` → `q = turn_raw & 3`; else `R-90 == 90` → `q = (turn_raw & 1)*2`; else q=0; apply `dir −= 2` q times to `b[obj+0x28]` (table at `[rsp+0x20] = 06 07 00 01 02 03 04 05 08`).
7. `N = 0x1437948d0(assetId, i[obj+0x88])` → `0x150198a90(asset, skinSlot)`: if asset has property 384 `MeshGraphStyle` → returns 1 (forces skin 0); else skinSlot 0 → `(Object_prop409.Variations.end − begin)/8`; skinSlot >0 → count of that skin's look list (property 418). If `N == 0` → `+0x8C = 0`; else unsigned `look_raw % N` → `+0x8C`.

Random fallback (`0x14f907c80`, called via thunk `0x1434fde00`):
```
if !force and BuildModeStartVariation != -1: return
if Building exists and VariationControl in {2 Religion, 3 MonumentEvent, 4 AqueductConsumer}: return
Variation = 0; N = skinLookCount(asset,skinSlot); if N == 0: return
if force && BuildModeStartVariation != -1 && (u32)BuildModeStartVariation < N:
    Variation = BuildModeStartVariation
else:
    Variation = RNG15() %u N   # WRONG/incomplete, 2026-12-29 (Job 160): raw 0x14f907d2a add eax,[rdi+8Ch] then 0x14f907d32 div eax,esi -> Variation = (RNG15() + old) %u N, old = i[CBuildModeObject+0x8C] before store (0 on a fresh ctor: 0x1434fb0f4 zeroes qword +0x88); first draw = RNG15() % N, after a placement = (placed + RNG15()) % N
b[obj+0x94] = 0
RNG15 (0x155c6eeb0 via 0x144f4c270):
    state = dword [threadRandomBlock(0x144f5dc60) + 0x28]
    state = state * 0x343FD + 0x269EC3          # 214013, 0x269ec3
    [block+0x28] = state
    return (state >> 16) & 0x7FFF
```
Seed/initialisation of `[block+0x28]`: block is TLS (`0x144f5dc60`; first-time init `0x144f5da10` → `0x155d59760`); the actual seed value/source was not traced → **UNKNOWN** (does not affect placed pastures). Its call sites: `0x1434fce80` at `0x1434fcf4f` (`force=1`, build-mode entry) and `0x143501570` at `0x143501ae6` (`force=0`, click commit, after the preview object was handed to the manager, to set the next ghost's start variation).

Base direction (`0x1434fd070`, 689 B): called at ghost create `0x1434fce80` (`0x1434fcfe1`) and click commit end `0x143501570` (`0x143501efa`, only arg3=0 path): takes remembered per-area direction (`0x14e8695a0` keyed by u16 handle/tile, map at manager `+0xF0` also written by `0x1431508a0`→`0x14e867920` with `b[q[r1]+0x14]=dir`) or an existing clicked object's yaw octant; if neither resolves uses default `R = 90`; then if `R` is 90/180 rotates `b[+0x28]` by RNG `0x1482fa620(q[0x142d09730()+0x50])` quarter-turns (`>>30` for 90, `(>>31)*2` for 180) with the same `[6,7,0,1,2,3,4,5,8]` table; stores `+0x28` and copies `+0x29 = +0x28`. For the viewer the equivalent base is the user's `R` turn; the game's extra base randomness is a separate per-placement-sequence orientation (area-cached direction still gets a random turn by `BuildModeRandomRotation`).

### Shipped data examples

`properties.xml`: `Building/BuildModeStartVariation -1` (line 2598); `Building/VariationControl Static` (line 2606). `assets.xml` has 235 `VariationControl` elements: `ByPlayer` 219, `Marsh` 10, `Religion` 6; **no 117 asset sets `BuildModeStartVariation`**. `BuildModeRandomRotation`: 386 asset elements (180 ×266, 90 ×120) + 5 template entries ×180.

All 12 single-tile pasture/marsh modules (all effective `VariationControl ByPlayer`, all effective `BuildModeRandomRotation 180`, all `BuildModeStartVariation -1`):

| GUID | Name | Template | VC source | Looks N (`Object/Variations`) |
|---|---|---|---|---|
| 2787 | Module Pasture Roman Wool | ModuleField | asset `ByPlayer` | 3 (`pasture_wool_module_01..03.cfg`) |
| 2788 | Module Pasture Roman Pigs | ModuleField | asset `ByPlayer` | 3 |
| 2789 | Module Pasture Roman Horses | ModuleField | asset `ByPlayer` | 3 |
| 8168 | Module Pasture Celtic Wool | ModuleField | asset `ByPlayer` | 3 |
| 8426 | Module Pasture Roman Celtic Pigs | ModuleField | asset `ByPlayer` | 3 |
| 15515 | Module Pasture Roman Celtic Horses | ModuleField | asset `ByPlayer` | 3 |
| 152108 | Module Pasture Egyptian Blue Lotus | ModuleField | asset `ByPlayer` | **2** (`blue_lotus_module_01..02.cfg`) |
| 152013 | Module Pasture Egyptian Camels | ModuleIrrigatedPasture | template `ByPlayer` | 3 |
| 152260 | Module Pasture Greco Roman Sheep | ModuleIrrigatedPasture | template `ByPlayer` | 3 |
| 152261 | Module Pasture Greco Roman Sanga Cows | ModuleIrrigatedPasture | template `ByPlayer` | 3 |
| 152262 | Module Pasture Greco Roman Horses | ModuleIrrigatedPasture | template `ByPlayer` | 3 |
| 5861 | Module Marsh Pasture Celtic Aurochs | ModuleMarshField | asset `ByPlayer` | 3 (`marsh_aurochs_module_01..03.cfg`) |

Templates: `ModuleField` (`BuildModeRandomRotation 180`), `ModuleMarshField` (`...180`, `<MarshBuilding />`), `ModuleIrrigatedPasture` (`...180`, `<VariationControl>ByPlayer</VariationControl>`), `ModulePolygonField` (`...180`; assets set `ByPlayer`; 21 override 90; **no `Object/Variations`**, instead `Polygon/Path`).

Computed examples (same hash verified against the 1800 `field_looks_1800` test vector for N=7: tiles (0,0),(1,0),(0,1),(12,18) → looks 1,6,0,2):

| tile (x,z) | `H(x,z,0xB0BF)` | look3 (2787 etc) | look2 (152108) | `H(x,z,0x1617E)` | q for 180 | q for 90 |
|---|---|---|---|---|---|---|
| (0,0) | 3679471279 | 1 | 1 | 152567071 | 2 (−180°) | 3 (−270° = +90°) |
| (1,0) | 99635374 | 1 | 0 | 2835680980 | 0 | 0 |
| (2,0) | 544038178 | 1 | 0 | 1308206924 | 0 | 0 |
| (3,0) | 22412675 | 2 | 1 | 1918801882 | 0 | 2 (−180°) |
| (4,0) | 623772780 | 0 | 0 | 318908821 | 2 (−180°) | 1 (−90°) |
| (0,1) | 1862395045 | 1 | 1 | 1554803353 | 2 (−180°) | 1 (−90°) |
| (12,18) | 3076091454 | 0 | 0 | 3051709047 | 2 (−180°) | 3 (−270° = +90°) |

### Address / byte table (what it does · viewer use · what finds it again)

| Address / bytes | What it does in the engine | Viewer use today | Finds again after an update |
|---|---|---|---|
| `0x1435088c0` (518 B) | Tile look/turn picker for `VariationControl ByPlayer`, `BuildModeStartVariation -1`; sets `CBuildModeObject+0x8C` look and `+0x28` direction; only caller `0x143502da0` at `0x1435031b8`. | Not used; `rust/app/src/desk/plot.rs` today takes first shipped look (`Kind::read`, line 258). | Hash bytes `41 c1 e6 10 45 8d 04 2e 41 8d 88 bf b0 00 00` at `0x1435089a2`; `41 8d 88 7e 61 01 00` at `0x1435089f8`; rotation table `c7 44 24 20 06 07 00 01 c7 44 24 24 02 03 04 05 c6 44 24 28 08` at `0x143508a50`; call `0x1437948d0` at `0x143508a8a`, `div eax,ecx` at `0x143508a9e`; call site `0x1435031b8`. |
| `0x143502da0` (8578 B) | Ghost validation/preview; restores `+0x28=+0x29` (`0x14350314e`); per footprint cell calls `0x1435088c0` (`0x1435031b8`, guarded by footprint span counts `s+0x70/+0x74`); calls preview `0x143505b00` (`0x14350330f/0x1435035c8`). Only caller `PlaceObjects 0x143501570` (`0x143501a12`), gated by `b[obj+0xD1]!=0 && errorMask==0`. | Not used. | Call `0x1435088c0` at `0x1435031b8`; call `0x143505b00` at `0x14350330f`; single caller `0x143501a12`. |
| `0x143501570` PlaceObjects (2720 B, 659 insns; log text `rdgs::CBuildModeObject::PlaceObjects` `0x145741c98`) | Builds local record `0x143509c80`; preview update; when arg3 flag == 0 (slot 21 left-click `0x143509800` at `0x143509904`; slot 11 `0x1434fc110` calls with arg3=1 at `0x1434fc3fe`): commit block `0x143501a8b..0x143501b7b` hands preview objects to manager (`0x14e869820`), clears preview pool (`0x149e052a0`), calls `0x14f907c80(obj,0)` at `0x143501ae6`, re-rotates direction by hash2 via `0x142fb3a60(b[+0x28],2,q)` at `0x143501b65`, writes manager map dir `0x1431508a0` at `0x143501b7b`. | Not used. | String `rdgs::CBuildModeObject::PlaceObjects` `0x145741c98`; callers `0x1434fc3fe`, `0x143509904`, `0x14350bedb`; hash2 bytes `81 c2 7e 61 01 00` at `0x143501b08`. |
| `0x1434fce80` (485 B) | Build-mode object init: calls `0x14f907c80(obj,1)` (`0x1434fcf4f`, initial random/start Variation) then `0x1434fd070` (`0x1434fcfe1`, base direction). | Not used. | Calls at `0x1434fcf4f` / `0x1434fcfe1`, bytes `B2 01` before call and `e8 ...` at those addresses; factory `0x14314e9c0` at `0x14314ea4f`. |
| `0x14f907c80` (216 B; thunk `0x1434fde00`) | Random/start Variation chooser: skips when `BuildModeStartVariation != -1` (unless force); skips `VariationControl` 2/3/4; N = look count; uses startVariation if force & valid, else `RNG15 % N`; stores `+0x8C`, `+0x94=0`. | Not used for fields (hash wins); fallback only for non-ByPlayer ghost initial look. | Thunk `0x1434fde00`; `sub ecx,2 / je / sub ecx,1 / je / cmp ecx,1 / je` gate at `0x14f907ce0..ed`; call `0x1437948d0` `0x14f907d0b`; call `0x144f4c270` `0x14f907d25`; store `89 9F 8C 00 00 00` `0x14f907d36`. |
| `0x155c6eeb0` / `0x144f4c270` / `0x144f5dc60` | Thread-local LCG random: `state = state*214013 + 0x269EC3; return (state>>16)&0x7FFF`; state at block `+0x28`; block from TLS helper `0x144f5dc60`. Seed init UNKNOWN. | Not used. | `69 48 28 FD 43 03 00` at `0x155c6eeb9`, `81 C1 C3 9E 26 00` at `0x155c6eec0`, `shr 16; and 7FFF` at `0x155c6eec9..cc`; thunk `0x144f4c270 E9 3B 2C D2 10`. |
| `0x143505b00` (1882 B) | Creates/updates real preview CGameObject (StateBits 8) via factory `0x14e35edf0` at `0x143505e68`; reads placement key arg6 (`+4` Variation) and sets Variation via `SetVariation 0x143383a80` at `0x143505ffc`; applies yaw passed as `farg4` (angle table indexed by `b[obj+0x28]` in caller). Dormant map `+0x2B0` check at `0x143505ba2`. | Not used. | Call `0x143383a80` at `0x143505ffc`; factory call `0x14e35edf0` at `0x143505e68`; callers `0x14350330f`, `0x1435035c8`, `0x14350513b`, `0x143505245`, `0x14351c32c`. |
| `0x14351b640` (9946 B) | Placement finalization (records at manager+0x170, vector `+0x20` at manager+0x190): computes octant yaw (`0x14351bd75..bdca`), calls `0x14f930a70` (`0x14351bdde`), creates objects (StateBits `0x0A`, `0x14351becd`; factory `0x14351befd`) with placement key `{skin=record+0x10, Variation=record+0x14}` (`0x14351bea4/beae`), updates existing via `SetVariation` (`0x14351be83`), Move (`0x14351be6f`). | Not used. | Callers `0x1434fc463`, `0x14351ea2a`; bytes `C7 44 24 38 0A 00 00 00` at `0x14351becd`; call `0x14f930a70` at `0x14351bdde`. |
| `0x14f930a70` (256 B; thunk `0x14350a110`) | MarshBuilding property 356 override: requires block `+0x10` (`CanBePlacedOnNonMarsh`) nonzero and source asset Building/Object blocks, tests `0x14304d580(islandGrid, {tileX,tileZ}, 0)` and writes 0/1 as Variation; called at `0x14350a03b` (record builder `0x143509c80`) and `0x14351bdde`. | Not used; does not affect the 12 pasture modules. | Getter `0x14c4fe100` (`home_8=356` at `0x14c4fe12a`); block offsets `+0x10/+0x14/+0x18`; call `0x14304d580` at `0x14f930b38`; 9 assets with `CanBePlacedOnNonMarsh 1` (`about CanBePlacedOnNonMarsh`). |
| `0x1434fb090` ctor constants / map `+0x2B0` | Ctor zeroes `CBuildModeObject+0x2B0/+0x2B8/+0x2C0` (`0x1434fb42f/436/43d`), `+0x2C8=0`, etc.; dtor `0x1434fba00` frees `q[+0x2B0]` (`0x1434fbcdf`); binary search `0x143572190` used only by `0x1435088c0`/`0x143505b00`. No writer found → dormant. | Not used. | Bytes `48 C7 87 B0 02 00 00 00 00 00 00` at `0x1434fb42f`; `call 0x143572190` at `0x14350893e` / `0x143505ba2`. |
| `0x1434fd070` (689 B) | Base direction: area-remembered/cached direction (`0x14e8695a0` per u16 key), else clicked object yaw octant, else default 90; random quarter turn from protected RNG `0x1482fa620(q[0x142d09730()+0x50])` for `BuildModeRandomRotation` 90/180 via table `[6,7,0,1,2,3,4,5,8]`; stores `+0x28/+0x29`. | Not used (viewer uses user turn as base). | Callers `0x1434fcf...`/`0x1434fcfe1` and `0x143501efa`; table bytes `c7 45 e0 06 07 00 01 c7 45 e4 02 03 04 05 c6 45 e8 08` at `0x1434fd1fc`; calls `0x1482fa620` at `0x1434fd1c9/1e4`. |
| `0x1437948d0` / `0x150198a90` (220 B) | Look count N per asset+skin: `MeshGraphStyle` (prop 384) → 1; skin 0 → `Object/Variations` count; skin k>0 → skin property 418 list count. | `rust/files` builds look lists itself; count should match. | Getters `0x14c52fc60` (384), `0x1429fa990` (409), `0x14282c8e0` (418); `(end-begin)>>3` at `0x150198b17`. |
| `0x143794ac0` (410 B) | Resolves look string from Variation: skin 0 list, `v %u N` when v >= N (`0x143794b44..51`); negative/empty → fallback handled in `0x143383f40`. | Already mirrored by `rust/files/src/layouts.rs` (Job 97(e)); confirmed today via `short` 2026-12-29. | Calls from `0x143394410`/`0x143391670`; `div`/`%u t1` at `0x143794b51`; call `0x143794ac0` at `0x1435019ac`, `0x14350a0b5`. |
| `0x142a78c40` Building reader | Reads `BuildModeRandomRotation` (`0x14568eb48` → `+0x8C` at `0x142a799e8/f6`), `VariationControl` (`0x14568a008` → string read `0x142a7aa44`, enum mapper `0x1428e55b0` at `0x142a7aa94`, store word `+0x190` at `0x142a7aa99`), `BuildModeStartVariation` (`0x14568ebd8` → `+0x144` at `0x142a79e03/18`). | Not used yet; `rust/files` should read these three fields for 117. | Strings `VariationControl` `0x14568a008`, `BuildModeRandomRotation` `0x14568eb48`, `BuildModeStartVariation` `0x14568ebd8`; call sites above. |
| `0x1428e55b0` + table `0x145670520` | Maps `VariationControl` string to enum word: table of 7 qword string pointers at `0x145670520` = **0 Static, 1 ByPlayer, 2 Religion, 3 MonumentEvent, 4 AqueductConsumer, 5 Marsh, 6 Slot** (`0x1456543c0`, `0x145670490`, `0x1454cacc8`, `0x14550aca0`, `0x14563bd28`, `0x14555a964`, `0x14553f370`); `[NONE]`/`invalid` → -1; unknown keeps prior. | Not used; matches `VariationControl==1` numeric gate in `0x1435088c0`. | String `VariationControl` `0x14568a008`; table address `0x145670520`; loop bound `v6+1 <u 7` at `0x1428e5695`. |
| `0x14337eab0` (387 B) | Mesh visible-flag chooser for `UseRandomVariationVisibleFlags` (5 117 residence assets, e.g. 149684); hash `t1 = int(f[pos+4])*65536 + assetId*0xB0BF + int(f[pos])`; picks bit `1 << flags[((h>>16)^h) % count]`; NOT the look/Variation. | Not used for fields. | Callers `0x14337a16c` (CGameObject::Create) and `0x143505e05` (preview); constants `0xB0BF` (`45247`) and `0x10000`; `about UseRandomVariationVisibleFlags` 5 assets. |
| `0x143706710` (2600 B) | Neighbour-influenced Variation chooser; only buildings with `InfluencedByNeighbors` (8 117 residence assets, none field/pasture); **not decoded in this job**. | Not used for fields. | `about InfluencedByNeighbors`; callers in `0x143385370`, `0x14f1c8910`, `0x14f93c2a0`. |
| `0x1434fe20`/`0x1434ffe20`? / `0x143509800` slot 21 | Input handler on CBuildModeObject vtable `0x145740910` slot 21 (`+0xa8` = `0x1457409b8`): on mouse-click event calls `PlaceObjects 0x143501570(arg1, arg2, 0)` at `0x143509904`; the commit path above. (Entry actually `0x143509800`; slot table value `0x143509800`.) | Not used. | Vtable `0x145740910` slot 21; call `0x143501570` at `0x143509904`; preceding test `cmp edx,2` etc. |

### Leads confirmed / WRONG / UNKNOWN

- **Confirmed 2026-12-29 (read again in today's `Anno117.exe`):** `0x1435088c0` hash sequence/constants and rotation table (raw `bytes` and `code`); `0x143502da0` call site and restore; `0x143501570` commit block and callers; `0x14f907c80`/`0x155c6eeb0`; `0x143794ac0` modulo look pick (`short`); `0x1434fd070` RNG-base rotation table and callers (`short`); Building reader tags and `VariationControl` enum table; `0x14351b640` finalization yaw quantization, `0x14f930a70` call and StateBits 0x0A creation; `0x14e869820` hands preview object into manager map at `+0x150` and stamps `+0x168`.
- **Not carried from 1800:** 117's picker is at `0x1435088c0`, not `0x140b33930`; its gate is `VariationControl == 1 (ByPlayer)` (not `InfluencedByNeighbors` empty); its rotation is explicitly only 90 (`&3` quarters) and 180 (`(&1)*2`), applied as −90° steps, not 1800's general `(hash&3)*R/90`; and 117 has the separate random fallback `0x14f907c80` plus the dormant map `+0x2B0` and MarshBuilding override.
- **Job 97(e) claim** (`Variation` is 0-based index into `Object/Variations`; default skin; modulo for out-of-range; negative/0 fallbacks) **confirmed 2026-12-29 via `short 0x143794ac0`**; no change.
- **UNKNOWN / not found:**
  1. No writer found for `CBuildModeObject+0x2B0` vector (16-byte entries `{x,z,Variation,dir}`); ctor nulls it, dtor frees it, only binary-search reads exist → dormant/unused in this build; why it exists is UNKNOWN.
  2. Initial seed and time/state of the thread-local LCG block returned by `0x144f5dc60` (`+0x28`) — not traced; not used by placed fields.
  3. The exact semantic name of property 356 is INFERRED `MarshBuilding` from field layout (`+0x10` bool, `+0x14/+0x18` asset) and matching `properties-meta.xml` fields; the 12 pasture modules do not activate it in shipped data.
  4. Polygon-field (`ModulePolygonField`) per-subtile mesh turn/look (if any) is inside the polygon mesh path (`Polygon/Path`, `0x143070960`), not a `Variation`/`Object/Variations` pick; not decoded in this job.
  5. `0x143706710` neighbour rule not re-read (only 8 residence assets; not fields).
  6. Exact return value of area-direction cache `0x14e8695a0` and why base direction still gets RNG rotation per `BuildModeRandomRotation`: candidate map doc lines 825-830 already mark old "protected/UNKNOWN" note WRONG and say area-cached direction is still randomly turned; we re-read the rotation part in `0x1434fd070` today but not the cache function's body.

### Viewer consequence (`rust/app/src/desk/plot.rs`)

For laying Anno 117 pasture/module kinds in plot: read `Building` fields `VariationControl` (default 0 Static), `BuildModeStartVariation` (default -1), `BuildModeRandomRotation` (0/90/180) from asset + template inheritance. For a piece at tile `(x,z)` with `N` looks (`Object/Variations` count, default skin) and `VariationControl == 1` (`ByPlayer`), `BuildModeStartVariation == None` (`-1`):
- `look = H(x,z,0xB0BF) % N`;
- `turn_octants = (self.turn - 2*q).rem_euclid(8)` where `q = (rot == 180) ? (H(x,z,0x1617E) & 1)*2 : (rot == 90) ? (H(x,z,0x1617E) & 3) : 0` (and `Placed.turn = turn_octants * 45°`); or keep `self.turn` when not ByPlayer/start variation set. No neighbour and no RNG enters this formula. For `ModulePolygonField` plant fields there are no `Object/Variations` (polygon path), so unchanged until polygon rendering is handled separately.


## Job 142: which pieces a slantwise field takes, and who shares its fence (Anno 117, 2026-12-29)

Read by `checks` in today's `Anno117.exe` (`short`, `code`, `callers`). Built from it on 2026-12-29 by `drawing`, who read the named instructions again (confirmed 2026-12-29): `rust/files/src/layouts.rs` (`Drawn::is_diagonal`),
`rust/files/src/modules.rs` (`Module::diagonal`) and `rust/app/src/fields.rs`; rows of lavender and grapes laid slantwise run slantwise. 41 of the 418 drawn fields of the shipped cities are laid so.

**Short:** a drawn field that was laid slantwise (`IsDiagonal` 1 in the save) takes the pieces of the folder `PathDiagonal` instead of `Path`, if its asset has `IsDirected` 1. All else, the fence too, stays the same.

- **The list of folders, once for each region: `0x1438c7f30`** (PROVEN; found again by its asset block 426, `Polygon`, and by the `neg` below). It goes through all assets with that block that belong to the region (bit at +0x90) and have a `Path` or a
  `FencePath`. Each gets the next number `n` (`[region + 0xb0]`), kept in a map at `region + 0xa8` under its asset number, and a record for the drawing with `Path` (+0x10), `FencePath` (+0x20) and `IsDirected` (+0x28)
  (`0x1438c811c`, call of `0x14a2999e0`). If `IsDirected` is not 0 (`0x1438c8126`) there is a second record `n + 1` with `PathDiagonal` (+0x18) and the same fence, kept under **minus** the asset number (`neg` at `0x1438c8140`). An asset without
  `IsDirected` has none, whatever its `PathDiagonal` says.
- **The choice: `0x142c77650`** (PROVEN; sets up a drawn field for the drawing, called when it is made or changed; found again by its call of `0x1438c7ea0`). It hands `IsDiagonal`, byte +0x79 of the field (written by the reader of the save at `0x142c760e1`), to
  `0x1438c7ea0` -> `0x1506816b0` (`0x142c777b0`). That looks for `key = IsDiagonal ? -asset : asset`; if there is none it looks once more for `asset`; still none: 0. The number goes into +0xc of the order and comes to
  +0x18 of the field's record (`0x14b019f9e`), which says whose pieces are laid. `IsDiagonal` itself goes to +0x1c of the record (`0x142c777f5`, `0x14b019fa5`); who reads that: UNKNOWN.
- **Who shares a fence** (PROVEN; +0x14 of the record, which was UNKNOWN): the number of the building that owns the field. `0x142c77650` takes the `ModuleOwner` of the save (field +0x68, `0x142c7605f`), checks it with `0x1437c4a40` and writes its number into +0x10 of the
  order, or 0 if there is no such building (`0x142c777e4`, `0x142c777e9`); `0x14b019f98` copies it into the record. `0x14b022300` then takes every other field with the same owner whose rectangle touches: the asset of the field plays no part. Not followed: the owner of
  the ground of a pasture, which is laid another way.
- **Order of the files of a folder** (PROVEN): by name. `0x142640ba0` lists them with `0x1482ef4b0`, which puts the paths into a tree (`0x1403e4680`) that compares letter by letter, the shorter one first (`0x1403afe70`), and reads it out in order.

NOT checked: no picture, and no slantwise field of a shipped city was looked at.


## The looks of all modules (Anno 117, 2026-12-29, shipped assets, templates and `properties.xml`, read by `anno_files::modules`; job W31)

The buildings of Anno 117 have 59 modules: 43 fields with a drawn border, which name a folder of 13 to 28 pieces and no list of looks;
12 pastures and 3 silos with several looks; and 1 module with one look. By the rule that picks the look when it is laid:

- **by its tile / any: the 12 pastures** (`VariationControl` is `ByPlayer`). Laid many in one go, each gets the look of its tile
  (0x1435088c0, asked at 0x1435031b8; whole formula and what finds it again: `rust/files/src/field_looks.rs`). One click keeps the
  look in the hand, and the next one is drawn anew after it (0x143501ae6 asks 0x14f907c80; confirmed 2026-12-29).
- **the 3 silos: NOT DECODED** which look the game takes. They are added once, and we show the first one. **Answered 2026-12-29 (Job 160): chance — `look = (RNG15() + old) % 2` from `0x14f907c80` (VariationControl `Static` 0, so `0x1435088c0` returns early); no tile, farm, stored good or fill link; see "Job 160" below.**
- **drawn fields**: which piece lies where is a rule of its own (`rust/app/src/fields`).

What the game ships already laid says its looks itself (`Variation` in its cities): these we take as they stand.

| Asset | Name | Looks (shipped) | Player may change it | Start look | Turns | Which look it gets |
|---|---|---|---|---|---|---|
| 77954 | Module Silo Roman | 2 | no such tag read | - | - | NOT DECODED, first look (**Job 160: chance, `(RNG15()+old)%2` from `0x14f907c80`; Static 0**) |
| 77955 | Module Silo Roman Celtic | 2 | no such tag read | - | - | NOT DECODED, first look (**Job 160: chance, `(RNG15()+old)%2` from `0x14f907c80`; Static 0**) |
| 152268 | Module Silo Greco Roman | 2 | no such tag read | - | - | NOT DECODED, first look (**Job 160: chance, `(RNG15()+old)%2` from `0x14f907c80`; Static 0**) |
| 2787 | Module Pasture Roman Wool | 3 | no such tag read | - | half round | by its tile / any |
| 2788 | Module Pasture Roman Pigs | 3 | no such tag read | - | half round | by its tile / any |
| 2789 | Module Pasture Roman Horses | 3 | no such tag read | - | half round | by its tile / any |
| 5861 | Module Marsh Pasture Celtic Aurochs | 3 | no such tag read | - | half round | by its tile / any |
| 8168 | Module Pasture Celtic Wool | 3 | no such tag read | - | half round | by its tile / any |
| 8426 | Module Pasture Roman Celtic Pigs | 3 | no such tag read | - | half round | by its tile / any |
| 15515 | Module Pasture Roman Celtic Horses | 3 | no such tag read | - | half round | by its tile / any |
| 152013 | Module Pasture Egyptian Camels | 3 | no such tag read | - | half round | by its tile / any |
| 152108 | Module Pasture Egyptian Blue Lotus | 2 | no such tag read | - | half round | by its tile / any |
| 152260 | Module Pasture Greco Roman Sheep | 3 | no such tag read | - | half round | by its tile / any |
| 152261 | Module Pasture Greco Roman Sanga Cows | 3 | no such tag read | - | half round | by its tile / any |
| 152262 | Module Pasture Greco Roman Horses | 3 | no such tag read | - | half round | by its tile / any |

## Job 145 (Anno 117, 2026-12-29, installed `Anno117.exe`, build 390,386,168 B: raw `short`/`code`/`bytes`/`callers`/`refs`/`about` + shipped 117 `.ifo`/`assets.xml`/`templates.xml`; subagent 145A, parent raw-verified `0x143270c80` head, `0x1509f03d0`/`0x1509f05cc`, bytes `0x1509f05cc`, `0x143296c2b`, `0x143270fa4`, `0x143271591`): where a cart's way ends at the building it delivers to — PROVEN unless marked

> **Read again by `checks` in today's `Anno117.exe`, 2026-12-29: that the cart stops at the last point of its path, the middle of a tile, and goes no further is confirmed. WRONG: that this tile belongs to the building.**
> Read: `0x14ee62530`, `0x143270c80`, `0x14226fca0`, `0x142270670`, `0x14229f7f0`, `0x14eed2f20`, `0x14ee62a50`, `0x143296270`, `0x1509f03d0`.
> - **WRONG, 2026-12-29: "first tile of the destination building's own cell set / blocked footprint".** It is the tile **outside, beside the wall**, as in Anno 1800 (proven here in this exe). `0x142270670` goes along the four
>   sides of the building's rectangle and hands over two places for each: the tile outside (`(x, z0 - 1)` and `(x, z1)`, `(x0 - 1, z)` and `(x1, z)`) and the one inside beside it. The function that takes them, `0x14eed2f20`
>   (plain code: five instructions, then `0x14ee62a50`), keeps the first, the outer one. Corners are not among them. Then places where one cannot drive are thrown out (`0x142cc6904`).
> - So the cart comes to the tile beside the wall that costs least on the way there, and stands in its middle, `(x + 0.5, z + 0.5)`. A building with a road piece of its own (`TileConnector`, bit 0) takes those tiles instead.
> - A building turned by 45 degrees goes another way (`0x14226fdf0`): not read to its end. Not read again: `0x143271440`, the choice among equal tiles, `0x143271880`. **(answered 2026-12-29 — Job 156:** the whole `0x14226fdf0` is read; see heading "Job 156" below.)**

**Short answer.** In Anno 117 the end point of a cart's path search at the destination building is **neither the destination's `transporter_spawn` dummy nor a fixed street tile**: it is the **centre of the first tile of the destination building's own cell set (WRONG, 2026-12-29: of the ring of tiles outside its wall, see the mark above) that the tile-grid path search reaches** (`0x143296ac0` / `0x143296d80`, cell centre `(x+0.5, z+0.5)` in `0x143271880`). That cell set is built per building by `0x14ee62530` from two functions:

- **`0x143271440`** — if the building has **TileConnector (component 364)** with type bit 0 set (`b[comp+0x88] & 1`, Street): its connector tiles from `marsh_street_connector`-type entries (`0x1436674d0(comp,0)`), kept only where `0x14308fd50` reports the street-connector network at all four sub-cell samples.
- **`0x143270c80`** — otherwise its **blocked/footprint tiles**: the object's **BuildBlocker** tile rectangle enumerated by `0x14226fca0` (rect via `0x14229f7f0` / `0x14229fee0`, enumerated by `0x14226fdf0` / `0x142270670`, callbacks `0x1432a5bc0` / `0x1432a5c00`); if the object has no component 338, just the single tile `(int(x), int(z))` of its world position.

The cart stops on the **last point of its route** = the target cell centre: `ArriveAtNextWaypoint 0x1509f03d0` sets `CTransporter+0x98 = last point of NextWaypointPath (+0x48)` (`0x1509f05cc`). No destination `transporter_spawn` is read (`"transporter_spawn"` at `0x14576eec8` has exactly two readers today: `0x143b30ac0` and `0x143b32e90`, both on the cart's owner ref `+0x18`).

**From there to the door:** there is **no extra leg to a destination door** in 117. The stop point *is* a tile centre of the destination's own BuildBlocker outline (or connector tile). At the source/owner building the cart's door point is `+0x98 = 0x143b30ac0(ownerRef)` (TileConnector 66 % point → `transporter_spawn` dummy world x,z → comp 403 centre → object origin). The only link between a door point and the route is one squared-distance rule in `PrepareLeaveWaypoint 0x143b31520`: if `|+0x98 − firstPathPoint|² > 5 tiles²`, the feedback unit is reset, `+0x98` is overwritten with the first path point (`0x142d496b0`), and a new move order is built (`0x150a14f90`); otherwise `+0x98` stays and the cart drives from where it stands.

### Full detail (call chain, today's exe)

1. **Cart reads its route from the building-ref path cache.**
   `CTransporter::PrepareLeaveWaypoint 0x143b31520` (788 B, vtable `0x145750298` slot 3) picks the first pending waypoint entry (`+0x30` vector, stride 0x68, `b[+0x28]==0`), takes its building ref (`q[v5]`, `q[v5+8]`) and the cart's current building ref (`+0x80/+0x88`, set to the owner at reset and to the arrived building at `ArriveAtNextWaypoint`), and calls `0x142cbf670` at `0x143b316ca` (`e8 a1 df 18 ff`).
   `0x142cbf670` (224 B) tail-calls `0x14d4b6a10` (248 B): resolves the island by `q[startRef]>>32` (`0x142d47820`), then calls `0x14d285a20(q[island+0x68], startRef, targetRef, 0, out)` at `0x14d4b6a93` — the **sync** `CPathCacheArea` (`+0x68`, "CurArea (Sync)"; `+0x70` is async).
   `0x14d285a20` (556 B) canonicalises the two refs (smaller first), binary-searches the pair (`0x14d275620`), copies the cached entry (`0x14d284540`), or inserts a new entry with `f[+0x10]=inf, f[+0x14]=-1` on miss (`0x142ca5c30` / `0x142ca6150`). **Not** a path planner.
2. **Where the cached path comes from (area path planner on building refs).**
   `CAreaPathManager` request path: `0x14306e2f0` calls `0x142c67d30(area, startRef, targetRefVec, range, out, missingVec, readOnly)` (sync `+0x68` read-only with arg7=1, async `+0x70` requesting with arg7=0); for missing targets `0x142c67d30` calls `0x14d27e8e0` at `0x142c6806e` (`e8 0d e7 ff ff`).
   `0x14d27e8e0` puts the start ref into `area+0x110` and calls the worker `0x14326f940` at `0x14d27ea52` (`e8 e9 0e ff f5`).
   `0x14326f940` (962 B): grid setup `0x14326fd60` at `0x14326fb07` (`e8 54 02 00 00`); checks `0x14326fad0` (needs area word `w[area+0x160]` with `&0x3f` and `>=0x2000`); search seed one of `0x143295440` / `0x143295d00` / `0x1432958e0` at `0x14326fbd7/fbfd/fc07`; path reconstruction `0x143271880` at `0x14326fc0f` (`e8 6c 1c 00 00`); result mapping `0x143271ee0` at `0x14326fc20` (`e8 bb 22 00 00`). Callback `0x142caad90` → `0x142c68130` copies the result path into the cache entry (`0x1403f5bb0(r2, result)` at `0x142c68698` `e8 13 d5 78 fd`), logs `Path calculated (...) -> (...)`.
3. **The end-point picker (destination cell set).**
   In `0x14326fd60`: start refs are expanded to cells into `planner+8` by `0x143271440` at `0x14326ff42` (`e8 f9 14 00 00`) and `0x143270c80` at `0x14326ff54` (`e8 27 0d 00 00`); target refs are expanded into `planner+0x680` via `0x14326fd10` → `0x14ee62530` at `0x14326ffb2` (`e8 59 fd ff ff`) and `0x14327019c` (`e8 6f fb ff ff`). `0x14ee62530` (80 B) calls `0x143271440` (`0x14ee62559`) and `0x143270c80` (`0x14ee62570`).
   - `0x143271440` (281 B, connector cells): resolves each ref, gets component 364, gets connector set 0 by `0x1436674d0(comp,0)` at `0x143271591` (`e8 3a 5f 3f 00`), for each 12-byte entry calls `0x14308fd50(entity,&out,entry)` at `0x1432715bd` (`e8 8e e7 e1 ff`), and inserts the cell only if the low bit of all four words at `out` is 1: bytes at `0x1432715c2` `0f b6 85 d2 a0 00 00 22 85 d0 a0 00 00 22 85 d6 a0 00 00 22 85 d4 a0 00 00 a8 01 0f 84 9f 00 00 00` (`and` four words, `test al,1`, `je skip`). `0x14308fd50` samples the connector network (`0x143532810(node+0x50, value)` → word `+0x2a`) at the four sub-cell indices `0,1,2,3` (`0x145706488`).
   - `0x143270c80` (1702 B, footprint cells; head verified today): resolves ref; if component 364 exists and `b[comp+0x88]&1` is set, skips (`0x143270dfe ff 50 10 48 85 c0 74 0d f6 80 88 00 00 00 01 0f 85 ...`); else tests component 338 (`0x143270e21 ff 50 10 48 85 c0 ... 0f 85`). If no comp 338: `int(f[obj+0x9C])`, `int(f[obj+0xA4])` (`0x143270e35 44 89 45 18 c5 7a 2c 8b a4 00 00 00 44 89 4d 1c`, `vcvttss2si` = truncation) inserted as one cell with ref `q[obj+0x80]`. If comp 338: builds shape with callbacks `0x1432a5c00` / `0x1432a5bc0` and calls `0x14226fca0` at `0x143270fa4` (`e8 f7 ec ff fe`); if asset block from `0x14c4fb490(q[obj+0x20])` has `b[+0x30]!=0`, also enumerates the linked object from `0x142d16b40` at `0x143270feb` (`e8 50 5b aa ff`). `0x14226fca0` computes the blocker tile rectangle with `0x14229f7f0` (tile-aligned) or `0x14229fee0` (direction-slanted: `(z+x)/2, (z-x)/2` form) and enumerates cells via `0x14226fdf0` / `0x142270670`.
   - Filters: `0x142cc6830` at `0x1432701c8` (`e8 63 66 a5 ff`) and `0x1432701df` (`e8 4c 66 a5 ff`) removes cells where the path layer query `(layer.vt2(cell)&3)==1` (`0x142cc68f9 ff 50 10 8b 44 24 58 24 03 3c 01 75 5d`). `0x142cc5b50` at `0x143270270` (`e8 db 58 a5 ff`) → `0x1404d5ef0` keeps only cells whose region number `(query>>2)&0xffffff` exists in both the start set and the target set (`0x1404d5fbc ff 50 10 ... 24 03 3c 01`, `0x1404d5ff2`). Main grid cells of the start list inside the rect get bit 0x40 (`0x14327044c 80 4c c8 04 40`), of the target list bit 0x20 (`0x1432704fe 80 4c c8 04 20`).
   - In the per-target loop (`0x1432705a3..`), each target ref is expanded again into `planner+0xe78`, and every cell whose main-grid byte has bit 0x20 (`0x1432707b6 f6 44 c8 04 20 75 14`) creates a 0x70-byte target entry at `planner+0xd10`: `+0 = ref`, `+8 = (int obj.x, int obj.z)`, `+0x10 = 0` (not found), `+0x14 = 0` (target cell), `+0x24` distance, `+0x68` path vector; bytes at `0x143270836` `c6 42 10 00 48 89 1a c4 c1 7a 2c c8 89 4c 24 20 c5 fa 2c cf 89 4c 24 24 48 8b 4c 24 20 48 89 4a 08`.
4. **The first reached target cell is the end point.**
   A* runs on the main grid (`planner+0xd48`) from start cells (state 1, bit 0x40) with 8 directions, cell cost `64 × ground(layer)` (diagonal `× 1.41421354`), heuristic `Manhattan(cell, current target cell) × 42` (`planner+0xe40 = 42`). When expansion reads a cell whose byte has bit 0x20 (`0x143296270`: `0x1432962f3 ... a8 20 74 1c`; call `0x143296ac0` at `0x14329630a` `e8 b1 07 00 00`; second variant `0x1432966a0`: call `0x143296d80` at `0x1432967c6` `e8 b5 05 00 00`), it looks the cell's ref list up in `planner+0x688/+0x690` and matches target entries by ref; the first match with `b[+0x10]==0` sets:
   - `b[entry+0x10] = 1`;
   - `q[entry+0x14] = {cell x = w[cell], cell z = i[cell]>>16}` — bytes `0x143296c2b 47 88 74 08 10 4b 89 4c 08 14` and `0x143296eeb 47 88 74 08 10 4b 89 4c 08 14`.
5. **Path polyline, cache, arrival.**
   `0x143271880` (1627 B): for each found target entry whose grid byte has bit 0x20 and state&3==2, sets `f[+0x24] = float(cost&0xffffff) * 0.015625` (`0x143271c0a 41 8b 04 d0 25 ff ff ff 00 ...`, 0.015625 @`0x146323828`), pushes first point `(float(cell_x)+0.5, float(cell_z)+0.5)` (`0x143271c31 c5 fa 2a c3 c5 fa 58 d6 c5 fa 11 95 28 01 00 00 c5 f0 57 c9 c5 f2 2a c9 c5 f2 58 c6 c5 fa 11 85 2c 01 00 00`, 0.5 @`0x146323af0`), then walks predecessor cells by direction `(byte>>2)&7` adding cell centres of corners only (same direction overwrites last point); >50000 steps (`0x143271dac 81 ff 50 c3 00 00`) clears the vector as no path (`0x143271db8 4b 8b 44 2c 68 48 8b 08 48 3b 48 08 74 04 48 89 48 08`). Cache vector order is `[targetCentre, …, startCentre]`.
   Callback `0x142c68130` copies the path into the cache entry (`0x1403f5bb0`, move of vector/refcount); later `0x14d285a20` / `0x14d284540` hands it to the cart. `PrepareLeaveWaypoint 0x143b31520` reverses the points into `+0x48` (`0x143b31720 49 8b 07 c4 c1 7a 10 44 00 fc 48 8b 4e 48 41 8b 44 00 f8 89 04 0a c5 fa 11 44 0a 04 41 ff`, pointer moves down from end) and stores cache entry `+0x14` into `f[+0x60]` (`0x143b31759 c5 fa 10 44 24 7c c5 fa 11 46 60`). So travel order = `[startCentre, …, targetCentre]`.
   `ArriveAtNextWaypoint 0x1509f03d0` (547 B; verified today): sets waypoint building ref into `+0x80/+0x88` (`0x1509f057f 48 89 86 88 00 00 00 48 8b 03 48 89 86 80 00 00 00`), and `d[+0x98] = last 8 bytes of +0x48` (`0x1509f05cc c5 fb 11 86 98 00 00 00`) = **target cell centre**. It then calls `CPropertyLogisticNode::OnReceiveTransporter 0x143754ac0` (called from `0x14e429450` at `0x14e429652`), which registers arrival on the target's LogisticNode and queues a wait timer via vtable slot 5 (`0x143b33c00` → obfuscated `0x150a1f8c0`, writes `+0xa8`/`+0xb0`).
6. **Door/source point and the only door↔path rule.**
   Owner spawn `0x143b30ac0` (1195 B, confirmed today): TileConnector branch `x'=ox+0.66·(fx+0.5−ox)`, `z'=oz+0.66·(fy+0.5−oz)` (`0x143b30ec3 c5 ea 5c c6 c5 fa 59 05 9d 2c 7f 02 c5 fa 58 ce c5 da 5c d7 c5 ea 59 05 8d 2c 7f 02 c4 c1 7a 11 0e ...`, 0.66 @`0x146323b6c`, 0.5 @`0x146323af0`); else `"transporter_spawn"` dummy lookup (`0x143b30dc1 48 8d 05 00 e1 c3 01`, len `0x11` at `0x143b30dd2 48 c7 44 24 48 11 00 00 00`, call `0x143387850` at `0x143b30df7 e8 54 6a 85 ff`, x,z from `out+0/+8` at `0x143b30f3c`); else component 403 (`0x143b30e86 ba 93 01 00 00`); else object origin. `0x1509eefc0` stores it into `+0x98` (`0x1509ef042 c5 fb 11 87 98 00 00 00`); `0x150a11c80` does the same at rest.
   In `PrepareLeaveWaypoint`: after filling `+0x48`, it tests the current `+0x98` (x) / `+0x9c` (z) against the first path point (`0x143b3176c..`): `vsubss` x/z diffs, `vandps` abs, `vmulss`/sum, `vcomiss xmm0, [0x146324270]` (5.0f = bytes `00 00 a0 40`), `jbe +0x30` skip. If `> 5`: `0x143b32ca0` (`0x143b317b0 e8 eb 14 00 00`; if `b[+0xe0]==0` calls `0x150a18330` then sets `b[+0xe0]=1`), copies first point into `+0x98` (`0x143b317bf 48 8d 8e 98 00 00 00 e8 ec 7e 21 ff` → `0x142d496b0`), clears `b[+0xe0]` and calls `0x150a14f90` at `0x143b317d7` (`e8 94 10 00 00`), which rebuilds the move order via `0x143b32e90` at `0x150a15122` (`e8 69 dd 11 f3`) with the path `+0x48` and speed `f[+0x60]`. `0x143b32e90` reads owner dummy yaw (`0x143b3342c`) and creates/updates the feedback unit (`0x1510e0e00` at `0x143b334a1`, stored `+0xd8` at `0x143b334a6`; or `0x143d6eb70` at `0x143b33599`). If `≤ 5`, no snap and `0x150a14f90` is not called here.

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What code does (engine) | Viewer today | Finds again after update |
|---|---|---|---|
| `0x14576eec8` `"transporter_spawn"` (len 17); `0x143b30dc1 48 8d 05 00 e1 c3 01`, `0x143b30dd2 48 c7 44 24 48 11 00 00 00`, `0x143b30df7 e8 54 6a 85 ff` | Building `.ifo` dummy name; only 2 readers: owner spawn/66 % (`0x143b30ac0`) and move-order yaw (`0x143b32e90`, `0x143b3342c`). Never read for the destination | not used; `front.rs` heuristic `"transporter"` marker only | exact string `"transporter_spawn"`; `refs 0x14576eec8` |
| `0x143b30ac0` (1195 B): `0x143b30ec3` 0.66 interpolation; `0x143b30e86 ba 93 01 00 00` comp 403; `0x143b30f3c c5 fa 10 44 24 60 c5 fa 10 4c 24 68` | CTransporter owner spawn x,z: TileConnector 66 % point → `transporter_spawn` dummy x,z → comp 403 x,z → object origin; stored `+0x98` by `0x1509eefc0` (`0x1509ef042 c5 fb 11 87 98 00 00 00`), ctor `0x1509ee3f0`, `0x150a11c80` (`0x150a11cfb`) | not used | 0.66 @`0x146323b6c`; dummy string/len; `0x143387850` call |
| `0x143b31520` (788 B, PrepareLeaveWaypoint): `0x143b316ca e8 a1 df 18 ff`; `0x143b31720 49 8b 07 … 41 ff`; `0x143b31759 c5 fa 10 44 24 7c c5 fa 11 46 60`; `0x143b317b0 e8 eb 14 00 00 … e8 ec 7e 21 ff 80 be e0 00 00 00 00 74 10 c6 86 e0 00 00 00`; `0x143b317d7 e8 94 10 00 00` | Fetches route from cache by `(current building ref, next waypoint ref)`, reverses it into `+0x48`, sets speed/route float `+0x60`; if squared offset between `+0x98` and first path point `> 5` tiles² resets unit, copies first point to `+0x98`, rebuilds move order | not used (no cart route code in `rust/`) | call `0x142cbf670` at `0x143b316ca`; `0x142d496b0` call; 5.0f @`0x146324270`; `0x150a14f90` call |
| `0x142cbf670` (224 B) → `0x14d4b6a10` (248 B): `0x14d4b6a93 e8 68 0d 7b f5` (via `0x142c67800` → `0x14d285a20`) | Wrapper + island lookup (`q[startRef]>>32`) of the sync `CPathCacheArea` (`q[island+0x68]`) | not used | call target `0x14d285a20`; `+0x68` of `q[session+0x1f0]+0x100` |
| `0x14d285a20` (556 B): `0x14d285aea e8 c1 04 9e f5` (→`0x14d275620`), `0x14d285b9b` copy `0x14d284540` | Sync route cache lookup by canonical ref pair, copies entry (points vector + `+0x10` + `+0x14` + `+0x34` direction flag); on miss inserts entry via `0x142ca5c30`/`0x142ca6150` | not used | `0x14d275620`, `0x14d284540`; `PathCacheArea.cpp` strings `0x142c67d30` etc. |
| `0x1509f03d0` (547 B, ArriveAtNextWaypoint): `0x1509f057f 48 89 86 88 00 00 00 48 8b 03 48 89 86 80 00 00 00`; `0x1509f05cc c5 fb 11 86 98 00 00 00` | Sets `+0x80/+0x88` = arrived building ref; `+0x98` = last point of `+0x48` = target cell centre; `+0xa0=1`, `+0x78=0`; caller `0x14e429450` then calls `0x143754ac0` OnReceiveTransporter | not used | log `rdgs::CTransporter::ArriveAtNextWaypoint`; store `+0x98` bytes; call from `0x14e429450`/`0x143b31060` |
| `0x142c67d30` (1021 B); `0x142c6806e e8 0d e7 ff ff` | CAreaPathManager path query/request: reads cache per ref pair, collects missing target refs, requests search (`0x14d27e8e0`) when arg7==0 | not used | `0x14d27e8e0` call; caller `0x14306e2f0` at `0x14306e515/53b/5a2` |
| `0x14d27e8e0` (465 B): `0x14d27ea52 e8 e9 0e ff f5` | Builds the search request: pushes start ref into `area+0x110`, passes target refs vector, range, area word; calls worker `0x14326f940` | not used | call bytes; `0x14326f940` |
| `0x14326f940` (962 B): `0x14326fb07 e8 54 02 00 00`, `0x14326fbd7/fbfd/fc07`, `0x14326fc0f e8 6c 1c 00 00`, `0x14326fc20 e8 bb 22 00 00` | Area path-planner worker: setup `0x14326fd60`, seed A* (`0x143295440`/`0x143295d00`/`0x1432958e0`), reconstruct paths `0x143271880`, map results `0x143271ee0` | not used | calls `0x14326fd60`, `0x143271880`, `0x143271ee0` |
| `0x14326fd60` (3872 B): `0x14326ff42 e8 f9 14 00 00`, `0x14326ff54 e8 27 0d 00 00`, `0x14326ffb2 e8 59 fd ff ff`, `0x14327019c e8 6f fb ff ff`, `0x1432701c8/e8 63 66 a5 ff`, `0x1432701df e8 4c 66 a5 ff`, `0x143270270 e8 db 58 a5 ff`, `0x14327044c 80 4c c8 04 40`, `0x1432704fe 80 4c c8 04 20`, `0x1432707b6 f6 44 c8 04 20 75 14`, `0x143270836 c6 42 10 00 48 89 1a c4 c1 7a 2c c8 …` | Builds start/target cell grids from refs (`0x143271440`+`0x143270c80`), filters by layer (`0x142cc6830`) and shared region (`0x142cc5b50`), marks start cells 0x40 / target cells 0x20 inside rect, creates 0x70-byte target entries at `+0xd10` `{ref, (int obj.x, int obj.z), found=0, cell=0, …}` | not used | calls and bytes above; `PathCacheArea`/`Pathplanner` strings |
| `0x14ee62530` (80 B): `0x14ee62559 e8 e2 ee 40 f4` (→`0x143271440`), `0x14ee62570 e8 0b e7 40 f4` (→`0x143270c80`) | Ref slice → cell container: calls connector-cell filler + footprint-cell filler for every ref | not used | both call bytes; called via `0x14326fd10` |
| `0x143271440` (281 B): `0x143271591 e8 3a 5f 3f 00` (→`0x1436674d0`), `0x1432715bd e8 8e e7 e1 ff` (→`0x14308fd50`), `0x1432715c2 … 22 85 d2 a0 00 00 22 85 d0 a0 00 00 22 85 d6 a0 00 00 22 85 d4 a0 00 00 a8 01 0f 84 9f 00 00 00` | Adds **TileConnector cells** (component 364 set 0 = `marsh_street_connector` 12-byte entries from `0x1436674d0(comp,0)`) for buildings with comp 364; keeps only entries where `0x14308fd50` returns low bit 1 in all four words | not used | calls `0x1436674d0`/`0x14308fd50`; `marsh_street_connector` string in `0x143667560` |
| `0x143270c80` (1702 B): `0x143270dfe ff 50 10 48 85 c0 74 0d f6 80 88 00 00 00 01 0f 85`; `0x143270e21 ff 50 10 48 85 c0`; `0x143270e35 44 89 45 18 c5 7a 2c 8b a4 00 00 00 44 89 4d 1c`; `0x143270fa4 e8 f7 ec ff fe`; `0x143270feb e8 50 5b aa ff` | Adds **footprint cells** of each ref: skip if comp 364 active (`b[+0x88]&1`); if comp 338 exists enumerates its blocker rect via `0x14226fca0` (and linked object `0x142d16b40` when asset block `0x14c4fb490` has `b[+0x30]!=0`); else one cell `(int(obj.x), int(obj.z))` | not used | component ids 364/338, calls `0x14226fca0`/`0x142d16b40`; `0x14226fca0` |
| `0x14226fca0` (333 B); `0x14229f7f0` (897 B) / `0x14229fee0` (496 B); `0x14226fdf0` (2171 B) | Computes blocker tile rect (tile-aligned `0x14229f7f0`; direction-slanted `0x14229fee0` yields `(z+x)/2,(z−x)/2` rect) and enumerates cells into callbacks (`0x1432a5bc0`/`0x1432a5c00`) | not used (`files/src/footprints.rs` reads `.ifo` `BuildBlocker` only for drawing) | calls in `0x143270c80`; `0x14229fee0`→`0x14229f7f0` jump path |
| `0x143296ac0` / `0x143296d80` (704 B each): `0x143296c2b 47 88 74 08 10 4b 89 4c 08 14`; `0x143296eeb 47 88 74 08 10 4b 89 4c 08 14` | On A* reaching a target cell (grid byte bit 0x20): matches cell ref list to target entry, sets `b[entry+0x10]=1` and `q[entry+0x14] = {w[cell], i[cell]>>16}` = **the end cell** | not used | calls from `0x143296270` at `0x14329630a e8 b1 07 00 00` and `0x1432966a0` at `0x1432967c6 e8 b5 05 00 00` |
| `0x143271880` (1627 B): `0x143271c0a … 25 ff ff ff 00`; `0x143271c31 c5 fa 2a c3 c5 fa 58 d6 c5 fa 11 95 28 01 00 00 c5 f0 57 c9 c5 f2 2a c9 c5 f2 58 c6 c5 fa 11 85 2c 01 00 00`; `0x143271dac 81 ff 50 c3 00 00 0f 8c`; `0x143271db8 4b 8b 44 2c 68 48 8b 08 48 3b 48 08 74 04 48 89 48 08` | Builds polyline of cell centres from target cell `(x+0.5,z+0.5)` back through corner cells to start cell (collinear points collapsed); path distance `(cost&0xffffff)/64`; >50000 steps clears | not used | 0.5 @`0x146323af0`, 0.015625 @`0x146323828`, `0xC350` limit |
| `0x143b32e90` (1897 B): `0x143b32fac/fb3` speed; `0x143b3342c` dummy yaw; `0x143b334a1 e8 0a b3 23 00` + `0x143b334a6 48 89 86 d8 00 00 00`; `0x143b33599 e8 d2 b5 23 00` | Builds the cart move order (speed `TransporterSpeed` 0.25 fallback, path vector arg2, owner dummy yaw → `M+0x1C`), creates/updates feedback unit (`+0xd8`) | not used | `transporter_spawn` lea at `0x143b3342c`; calls `0x1510e0e00`/`0x143d6eb70` |
| `0x143754ac0` (874 B, OnReceiveTransporter) | Target LogisticNode receives cart: logs `Received transporter from {:016x}`, registers arrival, computes wait time `0x143b319c0`, calls cart vtable slot 5 (`0x143b33c00`→obfuscated `0x150a1f8c0`, sets `+0xa8/+0xb0`), notifies object components | not used | log string; callers `0x143755060`/`0x14e429450` |
| `0x1436674d0` (139 B) | Returns component connector set `arg2` (0..4) at `comp + (arg2+(arg2+1)*2)*8`; 12-byte `{int x, int y, dir}` entries filled by `0x1436681e0` (`0x1436683c7/3cf`); set 0 from `marsh_street_connector` via `0x143667560` (`0x143668330 e8 2b f2 ff ff`) | not used | index switch `0x143667560` strings; `0x1436681e0` setting `b[+0x88] |= 1<<type` at `0x143668439` |

### Whole formulas

- **End point (path target cell centre).** Let `S(B)` be destination building B's cell set:
  - if B has component 364 with `b[+0x88] & 1`: `S = { (x,y) ∈ 0x1436674d0(comp,0) | (word[0]&1) & (word[1]&1) & (word[2]&1) & (word[3]&1) = 1 }` where `word[0..3]` are the four `0x14308fd50(obj,·,entry)` samples of the connector network;
  - else if B has component 338: `S = tiles of B's BuildBlocker rectangle` (tile-aligned `0x14229f7f0`, or direction-slanted via `0x14229fee0`, enumerated `0x14226fdf0`/`0x142270670`); **(45° case answered in Job 156 below.)**
  - else `S = { (trunc(f[B+0x9C]), trunc(f[B+0xA4])) }` (world tiles).
  Keep only cells with `(layerQuery(cell) & 3) != 1` and region number `r = (layerQuery(cell)>>2)&0xffffff` present in both start and target sets. Let `c* = argmin_{c ∈ S} pathCost(startCells → c)` under the A* (8-dir, step `64·g(layer)` tiles, diagonal `·1.41421354`, heuristic `42·(|Δx|+|Δz|)`); A* records the first reached `c*` as the target cell. Then **`x_end = cell_x + 0.5`**, **`z_end = cell_z + 0.5`** (world tiles; `0.5` @`0x146323af0`). Range: integer cell coordinates + 0.5.
- **Arrival.** `CTransporter+0x98.x = x_end`, `+0x98.z = z_end` (copy of last point of `+0x48`; `0x1509f05cc`). Units: world tiles.
- **Departure snap / door-to-route link** (`PrepareLeaveWaypoint`): with `dx = x(+0x98) − x_first`, `dz = z(+0x9c) − z_first` (tiles), `D² = |dx|·|dx| + |dz|·|dz|` (tiles², implemented `vandps` abs then `vmulss`/add):
  - if `D² > 5` (5.0f @`0x146324270`): if `b[+0xe0]==0` call `0x150a18330` (reset feedback unit), `b[+0xe0]=1`; `+0x98 := firstPathPoint` (`0x142d496b0`); `b[+0xe0]=0`; call `0x150a14f90` (new move order with path `+0x48` reversed route, speed `f[+0x60]`);
  - else: no snap, no move-order call here; cart stays at its current `+0x98`.
- **Owner spawn/door point** (`0x143b30ac0`, confirmed today):
  - TileConnector branch: `x_s = ox + 0.66·(fx + 0.5 − ox)`, `z_s = oz + 0.66·(fy + 0.5 − oz)` (ox,oz = owner world position tiles `+0x9C/+0xA4`; fx,fy = connector cell ints; 0.66f @`0x146323b6c`, 0.5 @`0x146323af0`; range = point 66 % from origin toward cell centre);
  - else dummy: `x_s = cos φ·x_d − sin φ·z_d + ox`, `z_s = sin φ·x_d + cos φ·z_d + oz` (φ owner yaw `+0xA8`, dummy local `x_d,z_d` from `.ifo`; `0x14f256ff0`, job 133 formula; yaw' = `wrap(φ+yaw_d, 2π)`);
  - else comp 403 centre `(x,z)` (`0x143761310`); else `(ox, oz)`.
- **Path geometry:** route points are cell centres `(cell_x+0.5, cell_z+0.5)`; collinear intermediate cell centres are removed (only points where direction changes are kept; single-point path possible when target cell adjoins start cell); every segment is axis-aligned or 45° between adjacent cell centres, so each segment length is `1` or `√2` tiles per cell step; A* cell cost `64·g` (diagonal `×√2`), distance stored `cost/64` (`×1/64`, `0.015625`).

### Shipped-data check (today's 117 files)

- `about transporter_spawn`: `.ifo` only, **350 files / 350 dummies**; exe readers exactly `0x143b30ac0` and `0x143b32e90` (`refs 0x14576eec8` = 2).
- `about marsh_street_connector`: `.ifo` only, **33 files / 42 dummies**; exe `0x143667560` (and `0x143dd72f0` via dummy lookup `0x14339c7a0`).
- `about TileConnector` / `ConnectorTypes`: `TileConnector` 49× in assets (13 `ConnectorTypes`: Street 6, empty 6, Canal 1; kinds ProductionEmbankmentModuleOwner, CityInstitutionBuilding_Marsh, WarehouseEmbankment, …); templates 15 `ConnectorTypes`: **Street 7** (e.g. `Production Marsh` line 5748, `Production Marsh Area`, `Production Marsh Pasture`), Aqueduct 6, Canal 2. Defaults `properties.xml:2554,2684`.
- `about BuildBlocker`: **2126 `.ifo` files, 2181** outlines.
- `marsh_aurochs` asset 5847 template `Production Marsh Pasture` (Street connector) — a real building with both `marsh_street_connector` dummy and TileConnector Street; ordinary factories/warehouses have no TileConnector and fall to the BuildBlocker branch.

### Leads confirmed / WRONG

- **Confirmed 2026-12-29 (job 133 re-read):** `transporter_spawn` exact string 350/350 and two readers on owner ref only; `0x143b30ac0` spawn branches and 0.66 formula; `ArriveAtNextWaypoint 0x1509f03d0` sets `+0x98` = last point of `+0x48` (`0x1509f05cc`).
- **Solved (job 133 "UNKNOWN: exact destination endpoint of path planner"):** the path planner is not protected; it is the readable area path search (`0x142c67d30` → `0x14d27e8e0` → `0x14326f940` / `0x14326fd60`, target cells `0x143271440` + `0x143270c80`, first reached target cell `0x143296ac0`/`0x143296d80`, polyline `0x143271880`). Destination's `transporter_spawn` is still never read.
- **WRONG, 2026-12-29 (today):** job 133 table line “`0x143b31520` (PrepareLeaveWaypoint) — plans NextWaypointPath via `0x142cbf670` at `0x143b316ca`”. Bytes today `0x143b316ca e8 a1 df 18 ff` call `0x142cbf670` → `0x14d4b6a10` → `0x14d285a20`, which is only the sync route-cache lookup/copy; it does not plan. Also job 133’s “`0x14d285a20`/`0x14d4b6a10` (protected/not decoded)” is wrong: both are readable (556 B / 248 B).
- **Not carried from Anno 1800:** no `transporter_spawn` at the destination, no 1800 addresses; the 117 rule uses building-ref route cache + tile A* target cell.

### UNKNOWN / not checked

- Exact class/name of component **338** (only its `vt2(338,0)` null test + blocker outline path proven; name not resolved by string in this job).
- Which `CAreaPathManager` caller fills the cart’s building-ref pair in the sync cache (`0x14306e2f0` has only two readable callers: `0x142cbf830` called from `0x143416190` and `0x143e1db70` from `0x143e1d570`; neither lies in `Transporter.cpp`), and how sync/async caches are synchronised after `0x14326f940` finishes; the cache format and end-point picker are the same regardless.
- Exact layer index/value `b[planner+0xdf8]` used for the cart cache and its ground-cost table (`planner+0x14f8+…+0xa0`); exact body of `0x14226fca0` for the `q[arg1+0x10]+0x10 == 0` (list) branch and the obfuscated cell callbacks `0x14eed2040`/`0x14eed2f20` (`0x1432a5bc0`/`0x1432a5c00`).
- What the feedback unit does between `+0x98` and `path[0]` when `D² ≤ 5` (handler `0x143e4cf10` / obfuscated move functions); the `b[+0x2c]` / `0x143b32e90` reset paths; vtable slot 5 `0x150a1f8c0` body (obfuscated; only writes `+0xa8` qword, `+0xb0` byte observed).
- Whether any building reaches the “no comp 338” single-position-tile fallback in shipped data (all 2126 .ifo blockers presumably give comp 338, not counted per asset).
- No game frame/run verified; docs only. Scratch `job145` removed.




## Job 143 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers` + shipped `properties.xml`/`assets.xml`; subagent 143A, parent raw-verified bytes `0x143e4d232`, `0x1510fc748`, `0x143b3175f`, `0x1432721d4`, `0x143272209`, `0x143532b44`, `0x143532b91`, `0x142d10631`, `0x142d10f20`): who writes `handler+0xA8` and the whole formula of a cart's step — PROVEN unless marked

> **Read again by `checks` in today's `Anno117.exe`, 2026-12-29: how `+0xA8` is filled and that it is 1 are confirmed. WRONG: that a cart drives 0.7 tiles in a second, and that the road does not matter.**
> Read: `0x143e4cf10`, `0x143e4c830`, `0x14e36c860`, `0x143532b00` (all twelve kinds of ground hold -1), `0x143b31520`, `0x1509eefc0`, `0x143b31840`, `0x1509fb140`, `0x14371bfb0`, `0x14d2adfe0`, `0x150a1d5c0`,
> `0x1509f0260`, `0x143296270`, `0x142d10e90`.
> - **What one sees goes by the time of the whole way.** `0.7 * 1` is only the speed for which the path is laid out (its corners and its slow start and end). Where the cart is follows from
>   `cursor = trunc(path_ms * clamp((now - departure) / (arrival - departure), 0, 1))` (`0x143e4c901`..`94f`). As he sets off, `arrival = now + D` (`0x143b3197d`); `departure = arrival - D`, because `0x1509fb140`
>   gives back `q[waypoint+0x18]`, which is `D` (it is **not** obfuscated: twenty plain instructions).
> - **D, whole (`0x14d2adfe0`, plain code too, `0x14d2adfe0`..`0x14d2ae01e`):** `D = trunc((C + 2) / speed * 1000) + 1000` in ms of the game; 0 when `C + 2` is not above 0.000001. `speed` = `TransporterSpeed` of the
>   data (0.7; without a block 0.25, `0x143754e30`), 2 is handed over at `0x14371c054`, 1000 stands at `0x1463245bc`. `C` = what the way costs / 64 (`pathResult+0x10`).
> - **C knows the road:** each step adds `trunc(f * 64)`, slanted `trunc(f * 1.41421354 * 64)` (`0x1432964e9`..`0x143296578`), `f = 1 / max(0.1, LogicisticSpeedFactor)` of the ground the step leaves (`0x142d10f37`;
>   the four classes at `+0xa0`..`+0xac`). A road of 1.5 costs 42/64 for one tile, a factor of 1 costs 1.
> - **For who builds it:** 20 tiles straight on a road of 1.5: `C = 13.125`, `D = 22607` ms, on average 0.88 tiles in a second; the same with a factor of 1: 32428 ms, 0.62. The way back takes the same `D` (`0x150a1d5c0`).
>   Wheels and legs have to follow this speed, not 0.7.
> - Not read again: the laying out of the path (`0x143d3cec0`), how the classes are merged when two differ by less than 0.05 (`0x142d1110f`), when the cart sets off.

### Short answer

**Who writes `handler+0xA8`:** it is not written per frame. It arrives with the move-order command by the handler's slot 36 copy (`0x143e4c760` → `0x1514f3430` → `0x143d72870` → `0x1510fc6e0`), which copies `command+0x60` into `handler+0xA8` (`dest = handler+0x48`; `dest+0x60 = handler+0xA8`, bytes `41 8b 43 60 89 43 60` at `0x1510fc748`).
`command+0x60` comes from `f[CTransporter+0x60]` (`0x143b3348c` / `0x143b3357f` pass `xmm12 = arg3 = f[CTransporter+0x60]` into the move order). `f[CTransporter+0x60]` is written by `PrepareLeaveWaypoint 0x143b31520` at `0x143b3175f` (`c5 fa 11 46 60`) from route-cache result `pathOut+0x14`.

**What the factor is:** `pathOut+0x14` is copied verbatim (`0x14d284540`: `i[arg1+0x10]=i[arg2+0x10]; i[arg1+0x14]=i[arg2+0x14]`) from the path-cache entry, which got it from the path result built in `0x143271ee0` (`0x1432721d4`–`0x143272209`): when the path request layer byte is `2` (Street layer), **result+0x14 = harmonic mean of per-cell blocking-profile factors over the path polyline**, computed by `0x14e36c860` (thunk `0x14306edb0`):
`F = 1 / ((Σ_cells (1 / f_cell)) / N) = N / Σ(1/f_cell)` with `f_cell = max(1, max over 4 sub-tile blocking-profile records f[rec+0x20])` (`0x14306ebd0`, records from `0x14308fbd0`). **Every blocking-profile record built by `0x143532b00` stores `f[+0x20] = -1.0f`** (constant `-1` @ `0x14632489c`, store `c5 fa 11 43 20` at `0x143532b91` and repeats), and no other writer of that field was found; clamped `≤0 → 1`, so **in shipped Anno 117 `F = 1.0` for every path**. Result+0x10 is `f[leg+0x24] = (cost & 0xFFFFFF)/64` (path cost/64, debug duration `int(0x10*1000)+1000`), not the speed multiplier.

**What the road kind (`Street.LogicisticSpeedFactor`) does:** it reaches the 64-byte per-street-asset type table at `+0x18` through getter `0x14c54cd10` (property **424 = Street**, `B8 A8 01 00 00`) called from callback `0x142d10600` (`8b 48 10 ... 89 4f 18`) while `0x142f0ed80` builds the street type table. It feeds the street graph edge weight `1 / max(0.1, f[cell+0x18])` (`0x142d10f20` `vmaxss xmm0,xmm8,[rbx+0x18]`, `0x142d10f25` `vdivss xmm6,xmm9,xmm0`) and the debug print `"Street [{}] (Speed: {})"` + `int(1/speed*64)` (`0x142d107e0`). It is **not** read in the cart feedback speed path: the cart's `+0xA8` factor is the blocking-profile factor `F`, which is `1.0` in shipped data, so the road kind does **not** change a cart's visual speed in 117 (WRONG, 2026-12-29: it does, through the time of the way, see the mark above) (unlike Anno 1800; not carried).

**Cart speed and step (shipped carts):** `v = speedFactor × F`; shipped cart assets 140887/140889/41672 are `SpeedSource Managed` → `speedFactor = f[handler+0x48] = Transporter7.TransporterSpeed` (default **0.7 tiles/s**, fallback 0.25), `F = 1.0` → **`v = 0.7 tiles/s`** (1 tile in 1428.57 ms). Planner pieces: `ms = max(1, trunc(dist_tiles / v * 1000))` (constant piece; ramp uses mean of `v0,v1`; total `path_ms = Σ piece_ms`). Per tick, with game time `now` in ms, `frac = clamp((now − departure_ms) / (arrival_ms − departure_ms), 0, 1)` once `now − departure_ms > 100 ms`, and the cart's path cursor is `handler+0x40 = trunc(path_ms × frac)` ms; position/yaw at that cursor is evaluated from the path pieces in `0x143d3e5e0`. `departure_ms = q[waypoint+0x20] − r3` (`r3 = 0x1509fb140(CTransporter)`, obfuscated), `arrival_ms = q[waypoint+0x20]`, passed as `arg4/arg5` into `0x143b32e90` and copied to `handler+0x50/+0x58`.

### Full detail

#### 1. Write chain of `handler+0xA8` (end to end, today's exe)

1. **`CTransporter+0x60`** (`PathCache` factor):
   - `PrepareLeaveWaypoint 0x143b31520` queries the pair cache with `0x14d4b6a10(v7, &srcRef, &targetRef, 0, &pathOut)` at `0x143b316ca`; when `pathOut` is non-null (`s_1f0 != 0`) it copies `pathOut+0x14` to `f[CTransporter+0x60]`: `0x143b31759 c5 fa 10 44 24 7c` (`vmovss xmm0,[rsp+7Ch]`), `0x143b3175f c5 fa 11 46 60` (`vmovss [rsi+60h],xmm0`).
   - `pathOut` was initialised before the query with `+0x10 = +inf`, `+0x14 = -1.0` (`0x143b3169d s_1e0=inf`, `0x143b316ab s_1dc=-1`). So `-1.0` is the "no path/untouched" sentinel, never written into `+0x60` on the no-path early exit (`0x143b316d7 if s_1f0 != 0 … else return 2`).
   - Ctor `0x1509ee3f0` zeroes `CTransporter+0x60` (`0x1509ee459 89 71 60`), so before the first `PrepareLeaveWaypoint` it is `0.0`.
2. **Pair path cache lookup `0x14d4b6a10` → `0x142c67800` → `0x14d285a20`**:
   - `0x14d4b6a10` gets the area's sync path cache `q[q[session+0x1f0]+0x100]+0x68` and calls `0x14d285a20(cache, ref1, ref2, arg4, &pathOut)`.
   - `0x14d285a20` orders the two refs (smaller first), binary-searches the pair map via `0x142c65fb0`→`0x14d275620`; per-target item list at entry+0x18 (8-byte `{i32 key, f32 value}`, count entry+0x30) is searched for `arg4` (`cmp [rdx+rax*8],esi`); a hit copies through `0x142c67760`→`0x14d284540(arg5, entry+8)`: shared_ptr path `+0/+8`, then `i[arg1+0x10]=i[arg2+0x10]`, `i[arg1+0x14]=i[arg2+0x14]` (`0x14d2845bf 41 8b 46 10 89 47 10 41 8b 46 14 89 47 14` at `0x14d2845bf..5ca`). Thus `pathOut+0x14 = cacheEntry+0x1c` (entry+8 + 0x14).
   - Entry per-target item semantics/range check uses `f[cacheTail+0x10]` (`0x14d285bca c4 c1 7a 10 41 10`, `0x14d285bd0 c5 f8 2f 42 04`) to decide whether a stored path is valid for the requested range; on miss the branch at `0x14d285bdf` only looks up the per-object pending map at cache+0x150 (`0x142ca5c30`), builds key `{ref, arg4, -1.0}` (`0x14d285c04` loads `-1.0`) and binary-searches it with `0x142ca6150`, leaving `pathOut` at defaults (`+0x14 = -1.0`).
3. **Who fills the cache entry (+0x10, +0x14):** `CPathCacheArea::AddOrUpdateTrack::<lambda_1> 0x142c66fc0` (thunk `0x142caade0`, vtable 0x1456c6110 slot2) receives the path result and, on update, calls `0x14d284540(r1, pathResult)` at `0x142c67704` (`e8 57 00 00 00`). It compares old/new path and `+0x10` (`0x142c6726d vmovss xmm0,[r15+10h]`, `0x142c67273 vucomiss xmm0,[r8+10h]`); on change it logs `Path calculated (...) duration int(f[result+0x10]*1000)+1000` (`0x142c673bc..0x142c673dd`). A second cache fill path `GetOrRecomputePaths::<lambda_1> 0x142c68130` copies the same two fields at `0x142c686a0`/`0x142c686a6`.
   - The path request is issued by `CPathCacheArea::AddOrUpdateTrack 0x142c66ba0` (caller `0x14306dd90` via `0x142c66ba0(q[arg1+0x68], arg2, arg3, 0, &s_48, ...)`), which builds the std::function lambda object at `0x142c66f3d` (vtable `0x1456c6110`) and calls `0x142c66780`→`0x14d27e8e0(cache, refPtr, cache+0xf8, targets, settings, &function)` (`0x142c66f93`).
   - `0x14d27e8e0` builds the planner settings: `mode=1` (`0x14d27e9a5 89 4c 24 48 88 4c 24 4c` → s_48=1, s_4c=1), range→`int(range*64)` (`0x14d27e9ac..9ba`), `0x14d27e9be c6 44 24 54 02` → **byte +0xc = 2 (planner layer 2 = Street)**, then calls `0x14326f940(job, cache, cache+0x110, targets, &settings, word, &callback)` at `0x14d27ea52`.
   - `0x14326f940` copies the 16-byte settings into `job+0xdec..+0xdfb` (`0x14326fa60 c5 f8 11 86 ec 0d 00 00`; `0x14326fa68 66 89 9e d8 0d 00 00` stores word `arg6`) so `b[job+0xdf0]=1` (trace/callback flag), `b[job+0xdf8]=2` (layer Street), `i[job+0xdec]=1` (mode). It runs the search and packs results in `0x143271ee0(job, cache, results, targets)` at `0x14326fc20`.
4. **Path result built in `0x143271ee0`** (1333 B; called only from `0x14326f940` at 0x14326fc20):
   - For each found leg `t6` (leg stride 0x70 = 112 B in `job+0xd10`): `0x143272105 cmp byte [r15+rbp+10h],0` (valid); `0x143272111 mov r12,[r15+rbp+68h]` (points shared vector).
   - `0x14327211f cmp byte [r14+0df0h],0` (`41 80 be f0 0d 00 00 00`) + `0x143272127 je 0x143272284`; when set (it is 1 for path-cache queries): allocates 40 B wrapper/holder for points shared_ptr (`0x14327214f call 0x144f1cbf0`, vtable 0x14571c3c0, copy via `0x143272186 call 0x1403f3a10`), sets **result+0x10 = f[leg+0x24]** (`0x14327213d c4 c1 7a 10 44 2f 24` `vmovss xmm0,[r15+rbp+24h]`; `0x143272144 c5 fa 11 44 24 58` `vmovss [rsp+58h],xmm0`), initialises **result+0x14 = -1** (`0x143272137 vmovss [rsp+5Ch],xmm6` where xmm6 = -1.0; later overwritten).
   - `0x1432721d4 41 80 be f8 0d 00 00 02` `cmp byte [r14+0df8h],2` → when layer is 2 it computes `area = q[TLS+0x1f0] ? q[session+0x100] : 0` (`0x1432721de..0x1432721ff`) and calls **`0x14306edb0(area, points)`** (`0x143272204 e8 a7 cb df ff` → thunk to `0x14e36c860`) and stores the returned float into **result+0x14** (`0x143272209 c5 fa 11 44 24 5c`); if layer != 2 it stores `1.0` (`0x143272211 c5 7a 11 44 24 5c vmovss [rsp+5Ch],xmm8`, xmm8 = 1.0).
   - Then it calls the stored callback through vtable slot 2 (`0x143272217 cmp q[r14+0e38h],0`; `0x143272243 ff 50 10 call [rax+0x10]` where `[rax+0x10]=0x142caade0` → `0x142c66fc0`) with pointers to the target ref and the result struct `{shared_ptr points @+0/+8, float +0x10, float +0x14}` (s_80/s_78/s_70/s_6c).
   - The 24-byte result entries in cache+0x110 are filled too: `0x143272289 43 c6 44 2c 14 01` (byte found=1), `0x14327228f 4b 89 5c 2c 08` (qword target ref), `0x143272294 41 8b 44 2f 24; 0x143272299 43 89 44 2c 10` (entry+0x10 = i[leg+0x24]), `0x14327229e 49 8b 44 2f 1c; 0x1432722a3 4b 89 04 2c` (entry+0 = q[leg+0x1c]).
5. **`f[CTransporter+0x60]` → `handler+0xA8`**:
   - `CTransporter` tick `0x1509eefc0` (also `0x150a14f90`, `0x150a19450`) passes `xmm2 = f[this+0x60]` (`0x1509ef1e4 c5 fa 10 57 60`), departure `&home_10 = wpArrival − r3` and arrival `&home_8 = wpArrival` to `0x143b32e90` at `0x1509ef210` (`e8 7b 3c 14 f3`). `wpArrival = q[this+0x30 + idx*0x68 + 0x20]`; `r3 = 0x1509fb140(this)` (at `0x1509ef1dc e8 4c 2b 14 f3`); only runs if waypoint exists, `wpArrival > now`, and transporter has waypoints.
   - `0x143b32e90` stores `M+0 = TransporterSpeed` (`0x143b32fbb c5 fa 11 45 c8`; read at `0x143b32fac c5 fa 10 40 14` from `Transporter7+0x14`, fallback `0x143b32fb3 c5 fa 10 05 19 0a 7f 02` → `0.25` constant `0x1463239d4`), `M+8 = q[arg4]` (departure; `0x143b330a5 49 8b 45 00 48 89 45 d0`), `M+0x10 = q[arg5]` (arrival; `0x143b330ac 48 8b 85 c0 00 00 00; 48 8b 08; 48 89 4d d8`), and passes `xmm12 = f[CTransporter+0x60]` as stack extra argument at `0x143b3348c c5 7a 11 64 24 20` (new order `0x143b334a1 e8 0a b3 23 00` → `0x143d6e7b0`→`0x1510e0e00`) and `0x143b3357f c5 7a 11 64 24 28` (update `0x143b33599 e8 d2 b5 23 00` → `0x143d6eb70`).
   - In `0x1510e0e00`/`0x143d6eb70` the order/command struct is built (`0x143d6ec3e s_b8=f[arg3]` speed; `0x143d6ec48 s_b0=q[arg3+8]`; `0x143d6ec51 s_a8=q[arg3+0x10]`; `0x143d6ece0 s_58=arg6` where arg6 is the stack extra = `f[CTransporter+0x60]` → command+0x60).
   - Update path `0x143d6eb70` calls `0x143d6e9c0`, which resolves the cart's handler and invokes handler virtual slot 36 (`vt36(handler, &command)` at `0x143d6eb32`). For the cart handler (table `0x145783e10`, made by case 15 `0x143e2af40`), slot 36 = `0x143e4c760` → `0x1514f3430`.
   - `0x1514f3430` calls `0x143d72870(handler+0x48, command)` at `0x1514f34a9 48 8d 4b 48 48 89 fa e8 bb f3 87 f2`; `0x1510fc6e0(dest=handler+0x48, src=command)` copies the header via `0x1510ff570` (speed/departure/arrival at dest+0/+8/+0x10 = handler+0x48/+0x50/+0x58) and visibly copies:
     - `src+0x30..0x63` to `dest+0x30..0x63`: `0x1510fc742 43 58 48 89 43 58` (qword +0x58), `0x1510fc748 41 8b 43 60 89 43 60` (**dword src+0x60 → dest+0x60 = handler+0x48+0x60 = handler+0xA8**).
   - **Only writer of handler+0xA8 found:** this copy (`0x1510fc74c`). `0x150fc0c20` (slot 36 of handler class table `0x145783e10`? actually `0x143d3a610`→`0x150fc0c20`) does the identical `0x1510fc6e0(arg1+0x48, command)` at `0x150fc0ca8`.

#### 2. What `+0xA8` is (the factor at `0x143e4d232`)

- `0x143e4cf10` (handler tick) at `0x143e4d228` calls `0x143d618a0(actor, seqId, f[handler+0x48], &speedFactorOut, &packedSeqOut)`; `0x143e4d22d vmovss xmm0,[rbp+70h]` (speedFactorOut); `0x143e4d232 c5 fa 59 9f a8 00 00 00` = `vmulss xmm3,xmm0,[rdi+0A8h]`: **`v = speedFactor × f[handler+0xA8]`**.
- `speedFactor` (`0x143d618a0`, 489 B; re-read today): initialise `f[arg4] = 0.25` (`0x143d618ba`); read `TrafficFeedbackUnit` property 466 (`0x14c590f40(asset)`); switch on `w[block+0x20]` (`SpeedSource`):
  - `1 TakeFromAsset`: `f[arg4] = f[block+0x24]` (`OverwriteSpeed`; `0x143d61a24 75 0e` branch, `0x143d61a2b f[arg4]=f[r5+0x24]`);
  - `0 TakeFromCFG`: look up sequence speed `0x143395110(actor+0x58, seqId)` → `f[entry+8]`, else 0.25 (`0x143d61a4a..69`);
  - any other value (incl. **Managed = 2**, shipped cart assets 140887, 140889, 41672): `f[arg4] = farg3` = `f[handler+0x48]` = **TransporterSpeed** (`0x143d61a69 f[arg4] = v6`, where v6=farg3 = xmm2 at call `0x143e4d21c vmovss xmm2,[rdi+48h]`).
- `f[handler+0xA8]` = `0x14e36c860(area, pathPoints)` for layer 2:
  - `0x14e36c860` (460 B; thunk `0x14306edb0`):
    - empty points → `1.0`.
    - one point → quantise to tile via `0x1424aabb0`, call `0x14306eb70`→`0x14e368c00`: returns `1.0` if no area/blocking grid, else `f1 = max(1, f[profileRec+0x20])` (clamp `0 >= x ? 1 : x` via `vcmpless`/`vblendvps`).
    - ≥2 points → for every segment `(int(f[v5+v4-8]), int(f[v5+v4-4])) → (int(f[v5+v4]), int(t2))` it calls cell-walk `0x142271980(startCell, endCell, &s_98)` (`0x14e36c985 e8 ...`) with callback `0x1430bf970` (`0x14e539360`: `f[q[arg3+0x18]] += 1.0/f1; i[q[arg3+0x10]] += 1`) and destructor/copy `0x1430bf930` (`0x14e5361d0` obfuscated, not called in normal flow); after all segments `xmm0 = sum`, `xmm1 = float(count)`, `vdivss xmm3, xmm0, xmm1` (`sum/count`), `xmm2 = 1.0`, `vdivss xmm0, xmm2, xmm3` (`1 / (sum/count)`) = **`count / sum = N / Σ(1/f_cell)`** (`0x14e36c9d7..0x14e36c9f8`); if `count <= 0` → 1.0.
  - `0x14e539360`: `f1 = 0x14306ebd0(arg1, arg2)` (`0x14e539374 e8 57 58 b3 f4`); `f[sum] += 1/f1` (`0x14e53938d`); `count++` (`0x14e539395`); returns 1.
  - `0x14306ebd0` (467 B): resolves 4 sub-cell blocking profile records at the packed tile coordinates (`0x60000000/0x40000000/0x20000000` sub-tile bits) via `0x14308fbd0` (`0x14306ec55 e8 76 0f 02 00`; `0x14306ec65 c5 fa 10 48 20` = `vmovss xmm1,[rax+0x20]`; same at four points `0x14306ed71`, `0x14306ed86`), each clamped `≤0 → 1`, final `vmaxss` with 1 (`0x14306ed88 vmaxss xmm0,xmm6,xmm7`) → **`max(1, max_{4 sub-tiles} max(1, f[rec+0x20]))`**.
  - `0x14308fbd0` (132 B): gets 16-bit profile index from the tile bitmap (`0x143531bb0(grid+0x98, coords)`) and returns record pointer from the 48-byte record table (`0x143532810(q[grid+0x50]+0x50, index)`).
  - `0x143532b00` (2313 B; called via `0x142cf1b20`): builds the 48-byte named blocking-profile records (None, "", Locker, Building, Building (Blueprint), Polygon, Polygon_FeedbackWalkable_Blueprint, Accept_Garden, …). For **every** record it sets `f[rec+0x20] = xmm6 = -1.0f` (constant `-1` @ `0x14632489c`, loaded at `0x143532b44 c5 fa 10 35 50 1d df 02`, stored `0x143532b91 c5 fa 11 43 20`, repeated for each record). +0x24 = -1, +0x28 = byte flag, +0x2a/+0x2c = masks. No other writer of record+0x20 was found in the exe.
  - Therefore in shipped 117: `f_cell = 1` for every sub-tile of every blocking profile → `0x14e36c860` returns `1.0` (single-point and multi-point); `result+0x14 = 1.0`; `pathOut+0x14 = 1.0`; `CTransporter+0x60 = 1.0`; `command+0x60 = 1.0`; `handler+0xA8 = 1.0`. The shipped `+0xA8` multiplier is effectively **1** for every cart using a normal path.

#### 3. What the road kind (`LogicisticSpeedFactor`) does

- Parser `0x14285a330` (Street property 424): `0x14285a375 48 8d 05 5c 71 e0 02` loads `"LogicisticSpeedFactor"` at `0x1456614d8`, length `0x15` at `0x14285a384`, calls `0x14042e8e0` at `0x14285a397 e8 44 45 bd fd` → writes `f[StreetBlock+0x10]`; also `ProvidesPrestige` `+0x14`, `PerSkinConfig` vector `+0x18`.
- Runtime getter of property **424** is `0x14c54cd10`: `0x14c54cd23 b8 a8 01 00 00` (`mov eax,1A8h`), property lookup via `0x142a91a10` at `0x14c54cd38`; used by `0x142d10600` (callback installed by `0x142d809a0` from `0x142d10470`'s call into `0x142f0ed80`): `0x142d10631 e8 1a b6 ce ff` calls `0x14c54cd10(asset)`; `0x142d1063f 8b 48 10` reads `f[StreetBlock+0x10]`; `0x142d10646 89 4f 18` writes `cell+0x18` (the 64-byte street-asset type cell; asset id +8, speed +0x18, direction node ids +0x20..+0x28).
- That table is logged/read by `0x142d107e0`: string `"Street [{}] (Speed: {})"` at `0x1456d77c0`; reads `cell+0x18` and computes `int(1/speed*64)` at `0x142d108d5 c4 e1 fa 2c c1 89 45 eb` (and stores it in the node text record); inserts 5 direction node keys via `0x143533410`.
- Street graph builder `0x142d10e90` (called from `0x142d10470` at `0x142d105d7`) computes edge weight `1 / max(0.1, f[cell+0x18])`: `0x142d10f20 c5 ba 5f 43 18` (`vmaxss xmm0,xmm8,[rbx+0x18]`), `0x142d10f25 c5 b2 5e f0` (`vdivss xmm6,xmm9,xmm0`). `cell+0x18` is also compared to 4 reference values at `arg1+0xa0..0xac` at the end (`0x142d111f0..0x142d11285`), so the road factor enters the graph's edge weights.
- **Not in the cart feedback path:** none of `0x143e4cf10`, `0x143d618a0`, `0x143d3cec0`, `0x14e36c860`, `0x14306ebd0` reads `StreetBlock+0x10` or cell+0x18. The cart's `+0xA8` is the blocking-profile factor `F`, always 1 in shipped data. Whether the obfuscated connection-duration pathfinder `0x14d2adfe0` / `0x14d2abf5f` (job 132) or the street graph weights affect connection **timing** (not visual speed) remains UNKNOWN.

#### 4. Whole cart step formula (units, order, range)

Definitions:
- `T` = `Transporter7.TransporterSpeed`, float in **world tiles/s** (reader `0x14bae30a0` stores tag `0x145664348` → `Transporter7+0x14`; shipped `properties.xml:8967` default **0.7**; code fallback **0.25** @ `0x1463239d4`). Stored as `f[handler+0x48]` for `Managed`, else `speedFactor` per `SpeedSource` above. Unit proof: planner distance in tiles, duration in ms, `ms = dist/speed*1000`.
- `F` = `f[handler+0xA8]` = path-cache result+0x14 = `0x14e36c860(area, points)` for layer 2. General formula:
  - per sampled point of each segment (cell walk `0x142271980`): `f_cell = max(1, max_{4 sub-tile blocking profiles} (v ≤ 0 ? 1 : v))`, where `v = f[profileRecord+0x20]`; `count += 1`, `sum += 1/f_cell`.
  - `F = count / sum` (harmonic mean); `F = 1` if no cells or one point with `v ≤ 0`.
  - Shipped: all `profileRecord+0x20 = -1.0` → clamped 1 → `F = 1.0` (range `[1, ∞)` only if a record had `+0x20 > 1`; never in shipped 117).
- **Speed used to plan the path:** `v = speedFactor × F` in tiles/s. Shipped carts: `v = 0.7 × 1.0 = 0.7 tiles/s` (one tile = 1428.57 ms; 10 tiles = 14285.7 ms) before ramp/corner caps; fallback `0.25 tiles/s`.
- **Movement descriptor** (`0x143d3cec0`, 2360 B): `xmm14 = xmm3` (`0x143d3cf14 c5 78 28 f3`); copies 64 B feedback movement config `[r13+0x6430..646f]` to `[rsp+0x100..13f]` (`0x143d3cfdc c4 c1 7c 10 85 30 64 00 00`; second ymm at `0x143d3cff7` / `[r13+0x6450]`), overwrites `desc+4 = BaseSpeed` with `xmm14` (`0x143d3d000 c5 7a 11 b4 24 04 01 00 00`), calls planner `0x1404ec3d0` (`0x143d3d530 e8 9b ee 7a fc`) or `0x1404ed6f0` (`0x143d3d56b e8 80 01 7b fc`) depending on descriptor flag bit1.
- **Piece times** (job 112 formulas, re-confirmed from job 131 bytes): guard `0 < desc.speed < 1e8`; constant piece `ms = max(1, trunc(dist / v × 1000))`; ramp piece `ms = max(1, trunc(dist / ((v0+v1)/2) × 1000))`; corner speed `= v × max(0.1, share)`; total **`path_ms = Σ piece_ms`** stored at path+0x20 (`0x1404f76f0 add [path+0x20],[piece+8]`).
- **Time step / cursor** (`0x143e4c830`, 298 B, called from `0x143d6e9c0`, `0x143e4c800`, `0x150fc0b40`):
  - `now`: if session/area object `i[+0x2c] ∈ {8,5,6}` → `q[session+0x618]`; else `q[[0x1472e6600]+0x98] + 100` (`0x143e4c8e2/0x143e4c8eb/0x143e4c8f2`; 100 = `0x64` ms). `now` is in **ms**.
  - `departure = handler+0x50` (`0x143e4c8f6 48 8b 4b 50`), `arrival = handler+0x58` (`0x143e4c90c`); both copied from command+8/+0x10 = M+8/M+0x10 = `q[arg4]`/`q[arg5]` passed by `0x1509eefc0`: `arrival = q[waypoint+0x20]`, `departure = arrival − 0x1509fb140(CTransporter)`.
  - `t = now − departure` (`0x143e4c8fa`); if `t <= 100 ms` (`0x143e4c8fd 48 83 f8 64; 7e 4f`) no update.
  - else: `raw = float(t) / float(arrival − departure)` (`0x143e4c907..0x143e4c91c c5 f2 5e d0`); `frac = 0 if raw < 0 else min(raw, 1)` (`0x143e4c924..0x143e4c937`, 1.0 @ `0x146323cb0`); `cursor = trunc(float(path_ms) × frac)` (`0x143e4c941..0x143e4c94a c4 e1 fa 2c c1`); store `i[handler+0x40] = cursor` (`0x143e4c94f 89 43 40`); `q[handler+0xb8] = arrival` (`0x143e4c888`); `w[handler+0xb0] = (u16 float bits of handler+0xa8)` (`0x143e4c896..9c`, debug only).
- **Position/yaw at cursor** (`0x143d3e5e0` vtable target, 1422 B, called from `0x143e4b410`, `0x150fd08e0`, `0x150fd1ac0`, `0x151086c70`, `0x1514f3fb0`): loads path `q[handler+0x20]` (`0x143d3e68f 4c 8b 4f 20`) and cursor `ebx = i[handler+0x40]` (`0x143d3e693 8b 5f 40`); checks cursor `0 ≤ cursor ≤ path+0x20`; walks piece pointer array at path+8 (`0x143d3e6e0 49 8b 34 c3 8b 4e 08 3b d9`: piece ms at `piece+8`) subtracting each piece's ms (`v7 -= [piece+8]`, `v8 += [piece+8]`), caches piece index at path+0x24 and accumulated ms at path+0x28 (`0x143d3e7cf 41 89 51 24 45 89 41 28`), calls piece virtuals `vt1(local_ms)` (position → `s_d8`), `vt2(local_ms)` / `vt3(local_ms)` (yaw/speed), plus optional jitter from `w[handler+0x2a/+0x2c]` when flag `b[config+0x6476]&8` (feedback movement config), and turn-rate limiting/flag bits. So the visible step is **not** a free-running integration: `cursor = int(path_ms × clamp((now−departure)/(arrival−departure),0,1))` and the piece at that cursor gives the transform.

### Address / byte table

| Address · bytes | What code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x143e4cf10`; `0x143e4d218 4c 8d 4d 70`; `0x143e4d21c c5 fa 10 57 48`; `0x143e4d224 48 8b 4f 10`; `0x143e4d228 e8 73 46 f1 ff`; `0x143e4d22d c5 fa 10 45 70`; `0x143e4d232 c5 fa 59 9f a8 00 00 00`; `0x143e4d26b e8 50 fc ee ff` | Cart feedback handler tick (called from `0x143e4c830`): reads `f[handler+0x48]` (speed), calls `0x143d618a0` for speedFactor (`home_8`), multiplies by `f[handler+0xa8]` (`vmulss xmm3,xmm0,[rdi+0A8h]`), passes result as speed to path builder `0x143d3cec0` (`xmm14 = xmm3`) | not used (no cart chain code in this tree; `rust/files/src/carts.rs:143` only reads `TransporterSpeed` data) | bytes `c5 fa 59 9f a8 00 00 00`; call rel to `0x143d618a0`; call rel to `0x143d3cec0` |
| `0x143e4c830`; `0x143e4c888` (`48 89 83 b8 00 00 00`), `0x143e4c8f6 48 8b 4b 50 48 2b c1 48 83 f8 64 7e 4f`, `0x143e4c91c c5 f2 5e d0`, `0x143e4c946 c5 fa 59 c9`, `0x143e4c94a c4 e1 fa 2c c1`, `0x143e4c94f 89 43 40` | Handler time step: `now` from session or global clock (+100 ms), departure `handler+0x50`, arrival `handler+0x58`; if `now−departure > 100 ms` computes `frac=clamp((now−departure)/(arrival−departure),0,1)`, sets `handler+0x40 = trunc(path_ms × frac)` (path_ms = `i[q[handler+0x20]+0x20]`) | not used | bytes `c5 f2 5e d0` + `c5 fa 59 c9` + `89 43 40`; callers `0x143d6e9c0`, `0x143e4c800`, `0x150fc0b40` |
| `0x1510fc6e0`; `0x1510fc742 43 58 48 89 43 58 41 8b 43 60 89 43 60`; `0x1514f34a9 48 8d 4b 48 48 89 fa e8 bb f3 87 f2` | Command copy into handler: `0x1514f3430` (slot36 `0x143e4c760`) calls `0x1510fc6e0(dest=handler+0x48, src=command)`; copies `command+0/+8/+0x10` (speed, departure, arrival) and `command+0x60` (`41 8b 43 60 89 43 60`) → `handler+0xA8`; also copies +0x30..+0x5f | not used | bytes `41 8b 43 60 89 43 60`; call `e8 bb f3 87 f2`; slot36 `0x143e4c760`; also `0x150fc0ca8` |
| `0x143b32e90`; `0x143b32fac c5 fa 10 40 14`; `0x143b32fb3 c5 fa 10 05 19 0a 7f 02`; `0x143b32fbb c5 fa 11 45 c8`; `0x143b330a5 49 8b 45 00 48 89 45 d0`; `0x143b330ac 48 8b 85 c0 00 00 00 48 8b 08 48 89 4d d8`; `0x143b3348c c5 7a 11 64 24 20`; `0x143b3357f c5 7a 11 64 24 28` | CTransporter move-order builder (called from `0x1509eefc0`, `0x150a14f90`, `0x150a19450`): reads `TransporterSpeed` from `Transporter7+0x14` (fallback 0.25), holds `M+0=speed`, `M+8=q[arg4]` departure, `M+0x10=q[arg5]` arrival, passes `xmm12 = f[CTransporter+0x60]` as command+0x60 via `0x1510e0e00` / `0x143d6eb70` | not used | bytes above; callers `0x1509ef210`, `0x150a15122`, `0x150a195d0` |
| `0x1509eefc0`; `0x1509ef1dc e8 4c 2b 14 f3`; `0x1509ef1e4 c5 fa 10 57 60`; `0x1509ef210 e8 7b 3c 14 f3` | CTransporter tick: for next waypoint `wp` `wpArrival = q[wp+0x20]`, proceeds only when waypoint exists, `wpArrival > now`, transporter has waypoints; `r3 = 0x1509fb140(this)`; calls `0x143b32e90(this, &path+0x48, f[this+0x60], &(wpArrival−r3), &wpArrival)` | not used | bytes `c5 fa 10 57 60`; call rels; `0x1509fb140` is obfuscated (inside 58 KB `0x1509f2fd1`) |
| `0x143b31520`; `0x143b31759 c5 fa 10 44 24 7c`; `0x143b3175f c5 fa 11 46 60` | `CTransporter::PrepareLeaveWaypoint`: after route query `0x14d4b6a10` copies path points into `+0x48`, writes `f[CTransporter+0x60] = pathOut+0x14` | not used | bytes `c5 fa 11 46 60`; log string `rdgs::CTransporter::PrepareLeaveWaypoint` `0x14576ee38` |
| `0x14d285a20`; `0x14d285bca c4 c1 7a 10 41 10`; `0x14d285bd0 c5 f8 2f 42 04`; `0x14d285b9b e8 c0 1b 9e f5`; `0x14d2845bf 41 8b 46 10 89 47 10 41 8b 46 14 89 47 14`; `0x14d285c04 c5 fa 10 05 90 ec 09 f9` | Route-cache lookup for a ref pair: orders refs, binary-searches pair map (`0x14d275620`), checks per-target item against range (`f[+0x10]` vs `[rdx+4]`), copies cached shared_ptr path and floats `+0x10/+0x14` through `0x142c67760`→`0x14d284540` into `pathOut`; miss leaves `pathOut` at `+0x10=inf,+0x14=-1` defaults (filled by caller `0x143b31520` at `0x143b3169d/ab`); per-object pending map at cache+0x150 searched `0x142ca5c30`/`0x142ca6150` | not used | bytes above; callers `0x14d4b6a10`, `0x142c67800`, `0x1434148b0` |
| `0x142c66fc0`; `0x142c67704 e8 57 00 00 00`; `0x142c6726d c4 c1 7a 10 47 10`; `0x142c67273 c4 c1 78 2e 40 10`; `0x142c673bc..0x142c673dd` | `CPathCacheArea::AddOrUpdateTrack` completion lambda (thunk `0x142caade0`, vtable `0x1456c6110` slot2): receives path result `{shared_ptr points, f+0x10, f+0x14}`, updates cache entry via `0x14d284540`, compares old/new path and `+0x10`, logs `Path calculated (...) duration …` | not used | bytes/call rels; vtable `0x1456c6110`; log strings `0x1456c4740`/`0x1456c47d0` |
| `0x142c66ba0` (`0x142c66f3d e8 ae 5c 2b 02`, `0x142c66f42 48 8d 0d c7 f1 a5 02` vtable `0x1456c6110`, `0x142c66f93 e8 e8 f7 ff ff`); `0x14d27e8e0` (`0x14d27e9a5 89 4c 24 48 88 4c 24 4c`, `0x14d27e9be c6 44 24 54 02`, `0x14d27ea52 e8 e9 0e ff f5`) | `CPathCacheArea::AddOrUpdateTrack`: builds lambda callback, calls `0x14d27e8e0(cache, ref, targets, settings, callback)`; settings `mode=1`, trace flag `+4=1`, `layer byte +0xc = 2 (Street)`, `arg6` word `1` | not used | bytes above; caller `0x14306dd90` via `0x142c66ba0`; vtable `0x1456c6110` |
| `0x14326f940` (`0x14326fa60 c5 f8 11 86 ec 0d 00 00 66 89 9e d8 0d 00 00`; `0x14326fc20 e8 bb 72 ff ff` calls `0x143271ee0`; `0x14326fa8a..faa6` copies callback into `job+0xe00`), `0x143271ee0` | Path planner entry (`0x14326f940`, called from `0x14d27e8e0` at `0x14d27ea52`): copies 16-byte settings into `job+0xdec..+0xdfb` (`i+dec=1`, `b+df0=1`, `i+df4=range*64`, `b+df8=2`), runs search, packages results in `0x143271ee0(job, cache, results, targets)` | not used | bytes `c5 f8 11 86 ec 0d 00 00`; `66 89 9e d8 0d 00 00` |
| `0x143271ee0`; `0x14327211f 41 80 be f0 0d 00 00 00`; `0x14327213d c4 c1 7a 10 44 2f 24`; `0x143272144 c5 fa 11 44 24 58`; `0x1432721d4 41 80 be f8 0d 00 00 02`; `0x143272204 e8 a7 cb df ff`; `0x143272209 c5 fa 11 44 24 5c`; `0x143272243 ff 50 10`; `0x143272289 43 c6 44 2c 14 01` | Result packager: for each valid leg (leg struct 112 B in `job+0xd10`): `result+0x10 = f[leg+0x24]` (cost/64), `result+0x14 = (layer==2) ? 0x14e36c860(area, points) : 1.0`, builds 40 B points holder (`0x144f1cbf0`, vtable `0x14571c3c0`, `0x1403f3a10`), invokes callback `q[job+0xe38].vt2(&targetRef,&result)` at `0x143272243`; also fills 24-byte result entries `{qword @0, target ref @8, i leg+0x24 @0x10, found byte @0x14}` | not used | bytes above; callers `0x14326f940` at `0x14326fc20` |
| `0x14e36c860` (thunk `0x14306edb0`); `0x14e36c9d7 c5 f0 57 c9 c5 f2 2a c8 ... c5 fa 5e d9 ... c5 ea 5e c3`; `0x14e36c985 e8 ...` cell-walk call; `0x14e36c8a5..8ad` single-point path | Route polyline factor: empty → 1.0; one point → `0x14306eb70`→`0x14e368c00` = `max(1, f[blockingProfileRec+0x20])`; ≥2 points walks each segment with `0x142271980` and accumulates count/Σ(1/f_cell) via `0x14e539360`; returns `1 / ((Σ1/f)/count) = count/Σ(1/f)` (harmonic mean); `count≤0 → 1.0` | not used | bytes `c5 ea 5e c3` (`1/(sum/count)`); call rel; called from `0x143272204`, `0x14373a130`, `0x14373aae0`, `0x14373afd0`, `0x143046890` |
| `0x14e539360`; `0x14e539374 e8 57 58 b3 f4`; `0x14e53938d`; `0x14e539395 48 8b 43 10 ff 00` | Cell-walk callback (called by `0x142271980` from `0x14e36c860`): `f1 = 0x14306ebd0(arg1,arg2)`; `sum += 1/f1`; `count += 1`; returns 1 | not used | bytes `e8 57 58 b3 f4`; `ff 00` count increment |
| `0x14306ebd0`; `0x14306ec55 e8 76 0f 02 00`; `0x14306ec65 c5 fa 10 48 20`; `0x14306ed71 c5 fa 10 48 20`; `0x14306ed88 c5 fa 5f c7` | Cell factor: resolves 4 sub-tile blocking-profile records via `0x14308fbd0`; loads `f[rec+0x20]`, clamps `≤0→1`, takes max over four and over 1; returns max(1, max f[rec+0x20]) | not used | bytes above; callers `0x14e539360`, `0x1430ce490` |
| `0x14308fbd0`; `0x14308fc06 e8 ...` (`0x143531bb0`), `0x14308fc20 e8 ...` (`0x143532810`) | Blocking-grid profile lookup: gets 16-bit profile index from tile bitmap at `grid+0x98`, returns 48-byte record from table (`0x143532810`) | not used | call rels; callers `0x14306ebd0`, `0x143728410`, etc. |
| `0x143532b00`; `0x143532b44 c5 fa 10 35 50 1d df 02` (load `-1.0` @ `0x14632489c`), `0x143532b91 c5 fa 11 43 20` (store `f[rec+0x20]=-1.0`) and repeats `0x143532c2d`, `0x143532ce1`, `0x143532d7f`, `0x143532eef` | Builds the 48-byte named blocking-profile records (None, Locker, Building, Building (Blueprint), Polygon, Polygon_FeedbackWalkable_Blueprint, Accept_Garden …); every record gets `f[+0x20] = -1.0f`, `i[+0x24] = -1`, byte `+0x28`, masks `+0x2a/+0x2c`; called from `0x142cf1b20` | not used (viewer's work_area treats polygon/terrain from other rules) | bytes `c5 fa 10 35 50 1d df 02` + `c5 fa 11 43 20` + constant `0x14632489c` |
| `0x14c54cd10`; `0x14c54cd23 b8 a8 01 00 00`; `0x14c54cd38 e8 d3 4c 54 f6` | Runtime getter for property **424 = Street**: lookup `0x142a91a10` returns Street block (`LogicisticSpeedFactor +0x10`, `ProvidesPrestige +0x14`, `PerSkinConfig +0x18`) | not used (rust has no LogicisticSpeedFactor read) | bytes `B8 A8 01 00 00`; call rel; caller `0x1429fbc50`, used by `0x142d10600` |
| `0x14285a330`; `0x14285a375 48 8d 05 5c 71 e0 02`; `0x14285a384 48 c7 44 24 38 15 00 00 00`; `0x14285a397 e8 44 45 bd fd` | Street property parser: tag `"LogicisticSpeedFactor"` at `0x1456614d8` (len 0x15) → `f[StreetBlock+0x10]` via `0x14042e8e0` | not used | tag string `0x1456614d8`; bytes above |
| `0x142d10600`; `0x142d10631 e8 1a b6 ce ff`; `0x142d1063f 8b 48 10`; `0x142d10646 89 4f 18` | Callback installed by `0x142d10470`→`0x142f0ed80`→`0x142d809a0`: resolves street asset by `i[rec+8]`, calls `0x14c54cd10` (Street property 424), writes `f[streetTypeCell+0x18] = f[StreetBlock+0x10]` (and MeshGraphStyle fields from `arg3+0x8c/+0x90`); default was 1.0 | not used | bytes `8b 48 10 ... 89 4f 18`; call rel to `0x14c54cd10` |
| `0x142d107e0`; `0x142d108d5 c4 e1 fa 2c c1 89 45 eb`; string `0x1456d77c0` | Street type debug / graph-node text: prints `"Street [{}] (Speed: {})"` from cell asset id and `f[cell+0x18]`; computes `int(1/speed*64)` into node record; inserts 5 direction nodes via `0x143533410` | not used | string `"Street [{}] (Speed: {})"`; bytes `c4 e1 fa 2c c1` |
| `0x142d10e90`; `0x142d10f20 c5 ba 5f 43 18`; `0x142d10f25 c5 b2 5e f0` | Street graph edge build (called from `0x142d10470` at `0x142d105d7`): weight `1 / max(0.1, f[cell+0x18])`; later compares against 4 reference values `arg1+0xa0..0xac` (`0x142d111f0..0x142d11285`) and picks nearest index `i[cell+0x1c]` | not used | bytes `c5 ba 5f 43 18`, `c5 b2 5e f0`; call `0x142d10e90` at `0x142d105d7` |
| `0x143d3cec0`; `0x143d3cf14 c5 78 28 f3`; `0x143d3cfdc c4 c1 7c 10 85 30 64 00 00`; `0x143d3d000 c5 7a 11 b4 24 04 01 00 00`; `0x143d3d530 e8 9b ee 7a fc`; `0x143d3d56b e8 80 01 7b fc` | Feedback path builder: takes speed arg in `xmm14`/`xmm3`; copies 64 B feedback movement config `[r13+0x6430/+0x6450]` to `[rsp+0x100]`; overwrites `desc+4 BaseSpeed`; calls primitive planner `0x1404ec3d0` or accelerated `0x1404ed6f0` | not used (viewer has its own movement numbers in `rust/files/src/people/numbers.rs`, not this path for carts) | bytes `c5 78 28 f3`, `c4 c1 7c 10 85 30 64 00 00`, `c5 7a 11 b4 24 04 01 00 00`; callers `0x143e4d26b`, `0x143e4bcdb`, `0x143d3c9f1` |
| `0x143d3e5e0`; `0x143d3e693 8b 5f 40`; `0x143d3e6e0 49 8b 34 c3 8b 4e 08 3b d9`; `0x143d3e7cf 41 89 51 24 45 89 41 28` | Handler position/yaw evaluator at path cursor: loads path `q[handler+0x20]` and `cursor=i[handler+0x40]`; validates cursor ≤ path+0x20; walks piece pointer array at path+8 (piece ms at `piece+8`), caches piece index at path+0x24 and accumulated ms at path+0x28, calls piece vt1/vt2/vt3 at local time; result is the cart transform for that cursor | not used | bytes above; vtable target (20 tables) |

### Whole formulas (summary sheet)

- `F` (factor at `handler+0xA8`, from `0x14e36c860`, layer 2):
  - `f_cell = max(1, max_{q∈4 sub-tiles} max(1, f[blockingProfile[q]+0x20]))` (also `max(1, ...)` single point)
  - `F = N / Σ_{walked cells}(1 / f_cell)`, `N` = count of walked cells (`0x142271980` over each path segment, `int(x), int(z)` corner tiles); empty/zero count → `1.0`.
  - Shipped: `f[profile+0x20] = -1.0` for every record built by `0x143532b00` → `f_cell = 1` → **`F = 1.0`**.
  - Range: `F ∈ [1, ∞)` for possible factors ≥1 (never <1 due to clamp); shipped constant `1.0`.
- Speed: `speedFactor = 0.25` default → rewritten by `SpeedSource`: `1 → OverwriteSpeed f[block+0x24]`; `0 → f[seqEntry+8]` else `0.25`; others (incl. `Managed` shipped carts) → `f[handler+0x48] = TransporterSpeed` (shipped 0.7 tiles/s, fallback 0.25).
  `v_tiles_per_s = speedFactor × F`; shipped `0.7 × 1.0 = 0.7 tiles/s`.
- Planner piece times (`0x1404ed6f0`/`0x1404ec3d0`, descriptor `desc+4 = v`):
  - constant: `ms = max(1, trunc(dist_tiles / v * 1000))`
  - ramp: `ms = max(1, trunc(dist_tiles / ((v0+v1)/2) * 1000))`
  - corner: `v_corner = v × max(0.1, share)`
  - `path_ms = Σ piece_ms` (path+0x20; ms).
- Time step/cursor:
  - `departure_ms = q[wp+0x20] − r3`, `arrival_ms = q[wp+0x20]`, `r3 = 0x1509fb140(CTransporter)` (obfuscated; unit ms per subtraction against ms times; `r3` is the span `arrival − departure`).
  - `now_ms = (kind ∈ {8,5,6}) ? q[session+0x618] : q[[0x1472e6600]+0x98] + 100`.
  - if `now_ms − departure_ms > 100`: `frac = clamp((now_ms − departure_ms)/(arrival_ms − departure_ms), 0, 1)`; `cursor_ms = trunc(path_ms × frac)` (`handler+0x40`); else unchanged.
  - position/yaw = evaluate piece at `cursor_ms` (piece array at path+8; accumulated piece ms at `piece+8`; cached index/time at path+0x24/+0x28).
- Road kind (`Street.LogicisticSpeedFactor`, Street property 424, block+0x10, default 1, 10 assets 1.5):
  - street type table cell `+0x18` = value (callback `0x142d10600` → getter `0x14c54cd10`);
  - street graph edge weight `w = 1 / max(0.1, cellSpeed)` (`0x142d10e90` at `0x142d10f20/f25`), debug `int(1/speed*64)`; cell+0x1c picks nearest of 4 reference values `arg1+0xa0..0xac`;
  - not a term in cart `v` or `F`; its effect on connection timing/pathfinder `0x14d2adfe0` is UNKNOWN (body obfuscated).

### Checked with shipped 117 data (2026-12-29)

- `properties.xml:8967` `Transporter7/TransporterSpeed = 0.7` (only setting; default in 117); no 117 asset overrides `TransporterSpeed` (`about TransporterSpeed`).
- `Street.LogicisticSpeedFactor`: `properties.xml:2476` default `1` (Street block); `assets.xml` 10 assets set `1.5` (e.g. 23996 "Street Roman Paved Road" line 14988, 24357 line 15457, 28602 line 16615; all 10 are 1.5 per `about LogicisticSpeedFactor`). Street property id **424 (0x1A8)** registered at `0x143add07b/08c` (`mov dword [rbp+5B4h],1A8h; lea rdx,"Street"`).
- Blocking profile records: `0x143532b00` builds all 48-byte records with `f[+0x20] = -1.0f` (constant `-1` @ `0x14632489c`); no record sets >1; no other writer found → `0x14e36c860` = 1.0 for every shipped path; `handler+0xA8 = 1.0` for every shipped cart with a found route.
- Cart assets 140887, 140889, 41672 use `TrafficFeedbackUnit.SpeedSource = Managed` (property 466), so `TransporterSpeed` (0.7) is used unchanged.
- Viewer today: `rust/files/src/carts.rs:80,143` reads `transporter7/transporterspeed` (only data reading). No cart in `rust/app/src/chain_scene.rs` in this tree; no code reads `handler+0xA8`, the blocking-profile factor, `LogicisticSpeedFactor`, or the street graph weights.

### Leads confirmed / WRONG

- **Confirmed 2026-12-29 (job 131, checks mark 226df01):** `0x143e4d232 vmulss xmm3,xmm0,[rdi+0A8h]` = `speedFactor × handler+0xA8`; handler+0xA8 comes via command+0x60 ← `CTransporter+0x60` ← `PrepareLeaveWaypoint 0x143b31520` (`0x143b3175f c5 fa 11 46 60`) ← route cache `pathOut+0x14` (`0x14d285a20` / `0x14d284540`); `TransporterSpeed` 0.7 default, fallback 0.25, `Managed` hands it on unchanged; `0x142d10f20/f25` weight `1/max(0.1, cell+0x18)`.
- **Solved (the open point of 226df01):** `+0xA8` is **not** the road factor in 117. It is the route harmonic mean of per-cell blocking-profile speed factor `0x14e36c860` (result+0x14 in `0x143271ee0` at `0x1432721d4..209`), and every shipped blocking profile leaves `+0x20 = -1.0` (clamped to 1), so `+0xA8 = 1.0` in shipped 117. The road kind `LogicisticSpeedFactor` is confirmed to be `Street` property 424 block+0x10 → street type table `cell+0x18` via getter `0x14c54cd10` from callback `0x142d10600`; it feeds only the street graph weight/debug print found here.
- **WRONG old UNKNOWN (Job 131, lines 1143/1166):** "link writing Street+0x10 into cell+0x18 not found" — found today: `0x142d10631` calls `0x14c54cd10` (property 424 getter) and `0x142d1063f 8b 48 10` / `0x142d10646 89 4f 18` writes `cell+0x18`. "exact meaning/unit of route-cache float pathOut+0x14 UNKNOWN" — now `0x14e36c860` harmonic mean of blocking-profile factor (`=1.0` shipped; dimensionless, `v` multiplier).
- **Not carried from 1800:** 1800's `avgSpeedFactor` = harmonic mean of `Street.SpeedFactor`; in 117 the corresponding path-cache float is a blocking-profile factor (shipped 1.0), and 117's Street `LogicisticSpeedFactor` is in the street type table/graph weight instead. 1800 offsets `+0x1C`, `+0x58`, `+0xB8` etc not used.

### UNKNOWN / not checked

- Body of `0x1509fb140` (307 B function address inside 58,335 B obfuscated `0x1509f2fd1`): exact formula for `r3` subtracted from waypoint arrival `q[wp+0x20]` to get handler departure; only proven it reads `CTransporter+0x30/+0x38/+0x70/+0x78` and is subtracted from arrival time (ms) in `0x1509eefc0`/`0x150a14f90`.
- Whether any runtime code patches blocking-profile records' `+0x20` from data (none found in exe; only builder `0x143532b00` writes it, all -1).
- Meaning of `f[blockingProfile+0x20]` author-side field name (it is a blocking-profile speed factor/weight in `0x14306ebd0`/`0x14e368c00`; no tag name recovered; shipped -1).
- Whether `0x14d2adfe0`/`0x14d2abf5f` connection-duration pathfinder (job 132, obfuscated) uses street graph edge weights / street `LogicisticSpeedFactor`, and which consumer uses street graph weights from `0x142d10e90` beyond the graph itself.
- Exact piece interpolation formula inside piece virtuals `vt1/vt2/vt3(time)` (planner `0x1404ed6f0`/`0x1404ec3d0` job 112 formulas are separate; piece sample functions not re-read here) and the 100 ms fixed simulation tick (existing note `docs/anno117/engine/data-loading-speed.md:162`, not re-read today; handler own gate `0x64` is confirmed).
- Scratch `job143` deleted after answer.



## Job 147 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs` + shipped 117 `assets.xml`/`templates.xml`/`properties.xml`/`.cfg`/`.fc`; own work, scratch cleaned): how workers and animals come onto the fields of a farm in Anno 117 — PROVEN unless marked

> **Read again by `checks`, 2026-12-29** (`0x143d4a5d0`, `0x1436000d0`, `0x143605ef0`, `0x143e314f0`, `0x143e31910`, `0x143e316e0`,
> `0x143e1a8e0`, `0x143d62f30`).
> - confirmed 2026-12-29: how many workers (the whole formula, rounded to the nearest, a half away from zero), the gate (only a building
>   that is in `FarmFieldConfig` and whose field type is 1), the work time between Min and Max, sequence event 7 for the work, the way
>   of 0.5 to 3 tiles with five tries.
> - WRONG, 2026-12-29: "true -> keep working (return 2)". The 2 ends the worker: `0x143d6349f` asks for it and `0x143d634a4` calls
>   `0x151084ed0`, by which an actor leaves. So: after each piece of work a number of 0 to 100 is drawn; below 5 x the pieces done so far
>   the worker leaves the field (a new one comes for it, as the count is short then), else it walks to another place and works there. The
>   chance grows by about 5 % with each piece. The same 2 comes when the place under the worker is no longer good (asked once a second).
> - Not read again: where on the field a worker appears (`0x143d49790`), the pastures (part b), the shipped lists.

**Short answer.** In 117 there are **two different mechanisms**:
1. **Crop fields (`ModulePolygonField`, PlantFarm):** field workers do **not** walk from the farmhouse. The farm building's component tick (`0x1436000d0`, when the building is active and FarmType is `PlantFarm` with the building GUID in the region `FarmFieldConfig` map `B+0xc180`) calls `0x143605f60` → `0x143e2c810(areaManager, 10)` → `0x143e47b40` spawner (vtable `0x1457819c0`) attached to the farm building. Its desired count comes from `0x143d4a5d0`: `round( Σ Amount_Default × max(min(2, trunc(AmountNonIrrigatedModulesRequiredForInfolayer/4) / MainLimit), clamp(CurrentProductivity,1,2)) × min(1, CurrentProductivity) )`; each spawn (`0x143d4a440`) picks a unit class by weighted `Amount_Default`, draws a position **directly on the field's free shape** (`0x143d49790`) and yaws toward the owner; the visible handler is `INTERNAL_FarmWorker` case 5 (`0x143e463f0`, 1664 B, vtable `0x14578ceb0`) whose state machine starts at state 2, walks to random points on the field shape 0.5–3 tiles away (`0x143e316e0`), works for a random `[WorkingSequenceTimeMin, WorkingSequenceTimeMax]` ms (`0x143e31b07`), plays sequence event 7 = `CitylifeWorking` → `Work/Neutral/1` = **251691777** (packed `0x0F008301`), and never walks back to the building.
2. **Pastures / animals (AnimalFarm, `ModuleField`):** the farm building and its `ModuleField` modules carry `.fc` feedback configs (reader `0x14456edb0`, runtime `0x144576c00`, spawner `0x143c2d470`, host `0x145779b30`), configured per region/asset by `FeedbackDescription` (`FarmFieldConfig` is only the worker list; pastures use `FeedbackSessionDescription` + per-module `.fc`). Each module `.fc` lists `FeedbackDefinition`s with `ActorCount`/`MaxActorCount`/`CreateChance`/`MultiplyActorByDummyCount`/`AssetVariationList`/`FeedbackLoops` (map sequence-type → definition). The module's own `FeedbackController` component 399 (`0x1437238a0`/`0x143724630`/`0x143725800`) spawns actors at dummies or at the owner when the building is working; `0x143726370` propagates the farm's working bit (`0x143725930`) to module controllers, so the module's `.fc` state switches with production. Shipped animals stay in the module tile / move between the module's dummy points; **no farm↔pasture travel**.

### (a) PlantFarm field workers

- **Gate and call chain.** Farm component tick `0x1436000d0` (table `0x14574dd80`, 55 B: `if arg2==0 and b[host+0xb4]&1`): calls `0x143605ef0(host)` (97 B; `0x143605ff9 E8 12 68 82 00` calls `0x14c4ec090(hostAsset)` module-owner block and returns true only if `w[block+0x6c]==1` (PlantFarm) and host asset GUID `i[host+8]` is a key in the region `FarmFieldConfig` map at `B+0xc180`; lookup `0x1435f2220`). If true calls `0x143605f60` (293 B): gets area behaviour manager, `0x143e2c810(areaManager, 10)`; in `0x143e2c810` case 10 (`0x143e2cd21`) calls `0x143e47b40(manager+0x460)` creating a 704 B area spawner with vtable `0x1457819c0`; takes owner/ref via `0x14d3197d0`, increments ticket `i[t5+0x180]++`, stores it at spawner `+0x80` and comp `+0xc8`, attaches via `0x143c353f0`.
- **Desired count `0x143d4a5d0`** (called from spawner tick): early return 0 if `0x140a9be80()`→`0x142cd7d50()` (region block `w[+0x10]==3 && f[+0xec]/f[+0xf0] > 0.5`), or `0x142c9cd30()`, or `0x14318a020(obj, trunc(ownerXY),1)` (tile map byte==1). Otherwise:
  ```
  L0       = i[r9]                              // Main limit (ModuleOwner block +0x10)
  r6       = vt2(346,1)                         // owner's ModuleOwner data block
  M        = trunc(i[r6+0x70] / 4)              // AmountNonIrrigatedModulesRequiredForInfolayer/4
  P        = f[Factory7+0x1c8]                  // CurrentProductivity
  N_total  = Σ over FarmFieldConfig entries Amount_Default      // (for this building GUID)
  count    = round_half_away( N_total * max(min(2, M/L0), clamp(P,1,2)) * min(1,P) )
  ```
  null module-owner/productivity objects → 0. The count is steps of 100 ms; each spawn creates one worker up to `count`.
- **FarmFieldConfig dataset.** Region property **463 `FeedbackSessionDescription`** (reader `0x14291c1c0`, defaults `0x14291a220`). XML `FeedbackDescription > FarmFieldConfig > FarmFieldBuildings > Item { Building GUID, PersonSpawner entries { UnitClass GUID, Amount_Default (default 8), WorkingSequenceTimeMin (default 10000), WorkingSequenceTimeMax (default 40000) } }`. `0x143c49420` builds the map at region `B+0xc180` keyed by building GUID with `{MainLimit from ModuleOwner block+0x10, vector<PersonSpawner> entries 0x14 B each: u8 class at +4, Amount_Default i32 +8, Min i32 +0xc, Max i32 +0x10}`. Lookup `0x1435f2220`.
- **Spawn one worker `0x143d4a440` (704 B spawner vtable `0x1457819c0`):**
  1. **class** — `0x143d4a280` builds a vector `{class, Amount_Default}` and calls `0x143d6df20(rng, {total,1}, vec, callback 0x145781540)`: draw `u = 0x140458ad0(rng, 0, total)` uniform, pick first entry whose cumulative `Σ Amount_Default > u` (weighted chance; total 0 → none).
  2. **position** — `0x143d49790(behaviour, &home_10)` (see formula below); yaw `wrap(atan2(home.z−owner.z, home.x−owner.x), 2π)`; unit class record `0x150ccccd0(B, cls)`; handler created by factory `0x143e2af40(q[area+0xf0], w[unitClass+4], 0)` — `DefaultBehaviour` place **5 = FarmWorker** (dataset counted by place; XML `FarmWorker` place 5) → case 5 creates `0x143e463f0` (1664 B) vtable `0x14578ceb0`; actor spawned/attached `0x143d419b0`, y from terrain `0x142d26880`.
  3. **free shape point formula `0x143d49790`:** query owner ref/obj at `q[beh+0xa0/+0xa8]`, rng `q[island+0x118+0x58]`. `0x143e4a750(q[t1+0x40]+0x88, query)` binary-searches sorted 0x178-B shape records with predicate `0x143e5b770` (compares `i[+0]`, `q[+8..+0x10]`, `i[+0x18/+0x1c/+0x20]`); requires `w[query+0x148] <= 6` and `b[i16(idx)*48 + record + 0x50] != 0`; collects shape point subrecords (32 B; vector of 16-B `{float x, float z}` at +8), **scales points by `r4 = 0x143e23390(idx)`** (4 for types 1..6 else 1), truncates to int cells, hashes `(x,z)` with FNV `0x142ca4fd0` (8 bytes) into a dedup set; shuffles candidate indices with `0x1482fa620` RNG, accepts first whose truncated cell hash is not already in the set, writes world `(x,z)` to `home_10`. Exact shape point-array source/geometry semantics UNKNOWN.
- **FarmWorker handler `0x143e463f0` (vtable `0x14578ceb0`):** ctor sets state `+0x48 = 2`; slot 4 `0x143e314c0` sets state 1, timer/duration 0 while `0x150fcb180` nonzero; slot 28 tick `0x143e314f0`:
  - if actor+0x55 == 3 return (leaving);
  - state 1: `+0x50 += 100 ms`; each 1000 ms calls `0x143e1a060` ctx and `0x143e1a3a0(&ctx,&actorPos)` zero-or-valid; when `+0x50 > +0x58` duration, draws uniform `t4` with `0x1482fa620(rng+0x58)` and tests `((i[t4 + i[t4]*4 + 8] * 101) >> 32) >= i[arg1+0x60]*5`; true → keep working (return 2), false → switch state 0;
  - state 0: calls vt5 `0x143d3de70` (returns 0 if `i[+0x40] == -1`, else 1) → desired state 1 if vt5 == 0; switch to 1 calls `0x143e31910` (start work); switch to 0 calls `0x143e316e0` (wander) or `0x143e31910` directly if position valid;
  - failure marks actor leave `0x151084ed0`: actor+0x55 = 3, actor+0x30 = `now − (−int(f1*1300) + 0x514) + 0x64`.
- **Work start `0x143e31910`:** guard actor+0x55 != 3 and `q[actor+0x58] != 0`; `0x14497a740(&out, 7, ...)` resolves SequenceEvent enum index 7 = **CitylifeWorking** (XML `<SequenceEvents>` place 6; enum index 0 `TestEvent` is absent in XML so code index = XML place + 1: verified XML `MeshFeedbackIdle` place 67 = code 68, `MeshFeedbackWork` place 68 = code 69; byte check `0x143e319b0`); packed sequence ID `0x0F008301` = action 15 `Work`, info 131 `Neutral`, variant 1 → **251691777 `Work Neutral 1`**; applied `0x143d61640(actor, packed, ...)`; sets `+0x50 = 0`; finds the FarmFieldConfig record by actor owner asset `i[r1+8]` and actor class `b[actor+0x54]` (binary search entries `b[entry] <= class`, first `>= class` at `v16`, stride 0x14); duration draws `0x1482f3710(rng, i[v16+0xc], i[v16+0x10])` uniform ms in `[Min, Max]`; stores `+0x58 = duration`, `i[+0x60]++`; missing record/data → duration 0.
- **Wander `0x143e316e0`:** `R = 0x140458ad0(rng, 0.5, 3)` uniform tiles in `[0.5,3]`; `0x143e1a8e0(..., &actorPos, R, 5)` draws triangular radius factor `v5∈[0,1]`: `t1 = r3/32767 + r2/32767; if t1 > 1: v5 = 2 − t1`, angle `θ` uniform `[-π, π]` (`r1/32767*2π − π`), offset `x = approx_sin(θ+π/2)*v5*R + pos.x`, `z = approx_sin(θ)*v5*R + pos.z` with `sin(t) ≈ 1.27323949 t − |t|·0.405284703 t`; tries up to 5 candidates accepted when `0x143e1a3a0` returns 0 (walkable/field cell) or terrain helper; orders move `0x143d3c2f0(beh,&pos, ..., 2,1,2,-1f,0,0,0,1)`.
- **Shipped field-worker data.** Classes: **159811** `Roman Farm Workers Baskets` (UnitAssets 159812/179710), **159815** `Roman Farm Workers Kneeling` (159813/179711), **159816** `Roman Farm Workers Shovels` (159814/179712), **179715** `Roman Farm Workers Baskets Up` (179713/179714); `DefaultBehaviour FarmWorker`, `SpecialPathPlannerLayer FarmFields`; unit cfgs `data/base/graphics/roman/units/inhabitants/production/field_worker/field_worker_{basket,kneeling,shovel,standing_basket_up}_lean_{m,f}_01.cfg`; shovel cfg sequences: **100691457** `Neutral Idle 1` (speed 1 loop, TrackID1 anim0 `free_idle_neutral_01`, 8634 ms; TrackID2 Type2 Condition 64), **100694785** `WalkSequence` (speed 0.3 loop, anim53 `free_walk_neutral_01`, 308 ms), **251691777** `Work Neutral 1` (speed 1 loop, anim50 `work_shovel_01`, 3333 ms; TrackID2 Type2 Condition 32). Roman `FarmFieldConfig` asset **2001096** buildings: 2200→159816 Shovels ×4 + 179715 Baskets Up ×4; 31750→159811 ×3 + 179715 ×3; **2693** (Production Field Roman Wheat)→179715 ×14; 2694→159811 ×5 + 179715 ×5; 2698→159815 ×18; 2699→159816 ×16; 2669→159815 ×14; 8579→159816 ×12. Celtic `FeedbackDescription` 27539 (25 entries) and Egyptian 150391 (17 entries) also ship.

### (b) Pastures and animals (`.fc` feedback system)

- **`.fc` files** (117's own format, not 1800's): each `ModuleField` cfg has a sibling `.fc`; read by `0x14456edb0` (FeedbackDefinition list; config size 0xa8 B) and runtime update `0x144576c00`. Fields: `ActorCount` +0x94 default 1; `MaxActorCount` +0x98 default 1; `CreateChance` +0x9c default 100; `MultiplyActorByDummyCount` +0x80; `AssetVariationList` GUID vector; `FeedbackLoops` map key sequence type (0 Default, 1 Work) at +0x20/+0x1c → definition index at +0x20; lookup `0x14456f520(config, type, slot)`.
- **Spawner `0x143c2d470`:** iterates configs; if `(b[cfg+0xa4] & 1)==0` rolls `CreateChance` with `0x14863d240(rng)`; count = dummies of named DummyRoot group when `MultiplyActorByDummyCount` non-empty (host slot vt26/`0x14f252330`), else uniform `[ActorCount, MaxActorCount]` via `0x142263280`; per-actor chance filter when `(b[cfg+0xa4] & 5)==0`; creates tracker/actor via host `0x145779b30` slot 6 `0x143c2de50` DefaultState, slot 7 `0x143c2d040` actor factory, slot 8 `0x143c2e4c0` dummy-group name `"%s_%d"`. Bytes verified: `0x143c2d586` call, `0x143c2d6aa`, `0x143c2d6be`.
- **Trigger chain:** component 399 (FeedbackController) tick `0x1437238a0` calls spawner at `0x143723998` if host `q[ctrl+0x30]==0`, definition at object info +0x250, camera gate `0x143724240`; host create `0x143724630` calls spawner at `0x143724786` after building host `0x145779b30`; restart `0x143725800` calls spawner at `0x143725892`. Owner building apply `0x143726370` propagates the working bit to module controllers: `ModuleOwner` 346 loop over modules (skip own Factory7 854, skip module without Mesh 403); if module has component 399 → `0x143725930(moduleCtrl, ownerWorking)` at `0x143726561`; else Mesh-only module copies the owner packed sequence via `0x14375e900` at `0x143726588`; work-area loop `0x1437265a4..`.
- **Shipped pasture `.fc` examples:** `pasture_wool_module_01.fc`: DummyRoot groups `idle_sheep_01=7`, `walking_sheep_01=7`, `walking_sheep_02=5`, `idle_unit_01=2`; 4 configs: cfg0 Multiply `idle_sheep_01` (7 sheep, chance 100, loops k0→0/k1→0); cfg1 `walking_sheep_01_0` (1, 100, WalkSequence 100694785 speed 0.5); cfg2 `walking_sheep_02_0` (1, 100, walk speed 0.4); cfg3 `idle_unit_01_0` (1, chance 70). `module_02`: groups `idle_sheep_01=5`, `walking_sheep_01=6`, `walking_sheep_02=5`, `talking_unit_01=2`, `working_unit_01=2` (5 configs; cfg3/4 Multiply talking/startGroup working, chance 30/100). `module_03`: `idle_sheep_01=7`, `walking_sheep_01=5`, `walking_sheep_02=6`, `idle_unit_01=1` (4 configs). Main `pasture_wool.fc`: 9 configs all loops only k1→0 (`static_worker_01`, sitting, walking_unit, idle_sheep_01, walking_sheep_01/02, talking_worker_barrier_01/02, static_play_10 chance 50; dummies static_worker_01=2, talking_worker_barrier_01=2, _02=4, walking_unit_01=12, idle_sheep_01=5 etc). So 117 pasture animals stay on the module tile at dummy points and walk between them (`WalkSequence 100694785`, speed factor 0.4–0.5), work/rest both map to the same definition; no farm↔pasture travel. 11 AnimalFarm buildings exist in 117 (e.g. 2786 `Production Pasture Roman Sheep` with `ModuleField` modules 2787/2788/2789 using `pasture_wool_module_01..03.cfg` + `.fc`; also Celtic Aurochs, Egyptian Camels, Greco-Roman Sheep/Cows/Horses).

### Address / byte table (what · viewer today · finds again)

| Address / bytes | What the code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x1436000d0` (55 B; table `0x14574dd80`), `0x143605ef0` (97 B; `0x143605ff9 E8 12 68 82 00`), `0x143605f60` (293 B) | PlantFarm host tick gate: `w[block+0x6c]==1` and host asset GUID in region FarmFieldConfig map `B+0xc180`; creates area spawner via `0x143e2c810(...,10)` → case 10 `0x143e2cd21` → `0x143e47b40` (704 B, vtable `0x1457819c0`), ticket +0x80/+0xc8, attach `0x143c353f0` | not used (new `rust/app` farm field workers) | `b[host+0xb4]&1`, string `add {} polygon module subtiles` not here; call `0x14c4ec090`, map `B+0xc180`, slot 16/17/18/32 of vtable `0x1457819c0` |
| `0x143d4a5d0` (desired count), `0x143d4a440` (spawn one), `0x143d4a280` (class pick) | desired count formula above; spawn: weighted class by `Amount_Default`, position `0x143d49790`, yaw toward owner, unit class `0x150ccccd0`, handler factory `0x143e2af40` case 5, actor attach `0x143d419b0` | not used | bytes `0x143d4a73c`/`0x143d4a7b2` (`vdivps`, `vmulps` in count), `0x143d4a5fd` call `0x143d4a280`?; table `0x1457819c0` slots 16/17/18/32 (`0x143d4a5d0`, `0x143d41910`, `0x143d4a440`) |
| `0x143d49790` (position on free shape), `0x143e4a750`, `0x143e5b770`, `0x143e23390`, `0x142ca4fd0` | picks a shuffled free shape point from the owner's polygon shape records, scaled by type (4 for types 1–6 else 1), dedup hashed by FNV over 8 bytes | not used (needs shape point data from `rust/files` or engine data) | `0x143e4a750(q[t1+0x40]+0x88, query)`, `w[query+0x148]≤6`, `b[i16*48+rec+0x50]!=0`, hash call `0x142ca4fd0` |
| `0x143e463f0` (1664 B, vtable `0x14578ceb0`), slot 4 `0x143e314c0`, slot 28 `0x143e314f0`, `0x143e31910` (work), `0x143e316e0` (wander) | FarmWorker handler: initial state 2; state 1 timer 100 ms; work duration `[Min,Max]` uniform; sequence event 7 `CitylifeWorking` → packed `0x0F008301` = 251691777 `Work Neutral 1`; wander radius `[0.5,3]` triangular point, 5 tries; leave flag actor+0x55=3 | not used | bytes `0x143e319b0`, `0x143e31b07`, `0x143e317a1`, `0x143e316e0` start; strings `CitylifeWorking` reader `0x14497a740`; packed `0x0F008301` |
| `0x14456edb0`, `0x144576c00`, `0x14456f520`, `0x143c2d470`, `0x145779b30`, `0x143c2de50`, `0x143c2d040`, `0x143c2e4c0` | 117 `.fc` reader/update (config 0xa8 B: ActorCount +0x94, MaxActorCount +0x98, CreateChance +0x9c, MultiplyActorByDummyCount +0x80, FeedbackLoops +0x1c/+0x20, AssetVariationList), spawner (chance roll, dummy count or uniform [ActorCount,Max], actor create/track, dummy group `%s_%d`) | not used (pasture actors) | vtable `0x145779b30`, config fields, `0x14863d240`/`0x142263280`, bytes `0x143c2d586/6aa/6be` |
| `0x1437238a0` (`0x143723998`), `0x143724630` (`0x143724786`), `0x143725800` (`0x143725892`), `0x143726370` (`0x143726561`, `0x143726588`) | FeedbackController component 399 tick/create/restart call spawner; owner apply propagates working bit to module controllers `0x143725930` (or Mesh-only packed sequence copy `0x14375e900`) | not used | bytes above; component 399, ModuleOwner 346, skip Factory7 854/Mesh 403 |

### Shipped data / formulas

- `FarmFieldConfig` class/dataset counted by place: `0x142112aa0` 35-name table `0x1452d2690`; place 7 `FarmWorker`, place 8 `FarmWorkerMotorized`, place 18 `INTERNAL_TransportationStreet`; `FeedbackBehaviour` place 5 = `FarmWorker` (job 147 handler), place 23 = `INTERNAL_Woodcutter`. 117 `SequenceEvents`: enum index = XML place + 1 because `TestEvent` at enum 0 absent in XML (`CitylifeWorking` XML place 6 = code event 7).
- `FarmFieldConfig` region assets: Roman 2001096 (buildings 2200, 31750, 2693, 2694, 2698, 2699, 2669, 8579, ...), Celtic 27539 (25 entries), Egyptian 150391 (17 entries). `WorkingSequenceTimeMin` default 10000 ms, `WorkingSequenceTimeMax` default 40000 ms, `Amount_Default` default 8.
- Worker sequence IDs: 251691777 Work Neutral 1, 100694785 WalkSequence, 100691457 Neutral Idle 1; pasture animal walk sequence 100694785 with speed factor 0.4–0.5; farm module `.fc` configs 0–9 as listed.

### Old-doc marks (confirmed / WRONG)

- **WRONG, 2026-12-29 — `ANNO117-OBJECT-CONDITION-BITS.md:808`:** old line "`0x143605ef0`/`0x143605f60`/`0x1436000d0`: `FarmType == 1` PlantFarm gate for irrigation/watered state (island water/field registry `0x142cf8910`/`0x1435f2220`); no placement/layout role." The gate is the **field-worker spawner** (host asset GUID in region `FarmFieldConfig` map `B+0xc180`, `0x143e2c810(...,10)` → spawner vtable `0x1457819c0`), not irrigation/watered state. Irrigation is the separate `0x14373fea0` path (bit 26).
- **Clarified 2026-12-29 — `ANNO117-OBJECT-CONDITION-BITS.md:1532`:** `0x143605ef0/0x143605f60/0x1436000d0` are the farm-field worker spawner gate/start (see above), not a watered/field-registry gate.
- **Confirmed 2026-12-29:** 117 pasture `.fc` spawner/host/field controller chain (`0x143c2d470`, `0x145779b30`, `0x1437238a0`, `0x143726370`) and FarmFieldConfig reader chain as in old `feedback-actors-timing.md` §12.4/§19; gaps closed: worker position on field shape, wander/duration, sequence event 7, count formula, no travel.

### UNKNOWN / not checked

- Exact shape-point geometry and semantics of the 0x178-B records read in `0x143d49790`/`0x143e4a750` (which polygon/field shape type; how points are generated); only the point selection/hash/scale dedup is proven.
- Meaning of the `0x14318a020` / `0x142cd7d50` early-return gates in `0x143d4a5d0` (their object/region flags; likely infolayer/irrigation) and of `0x143e1a060`/`0x143e1a3a0` terrain/walkable test internals.
- Writer of `i[area+0x94]` WoodworkerType for woodcutters not part of this job; for FarmWorker `DefaultBehaviour` place 5 confirmed via table by place.
- No game frame observed; proof is exe code + shipped data only. Scratch `job147` deleted after answer.



## Job 156 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `code`/`short`/`bytes`/`about`; own work): where a cart stops at a building turned by 45 degrees — the whole of `0x14226fdf0`

> **Read again by `checks`, 2026-12-29** (`0x14226fdf0`, `0x1422674c0`, `0x143090870`, `0x143090b30`, `0x14ee62a50`, the end of
> `0x14229fee0`; the table at `0x1463294a0`).
> - confirmed 2026-12-29: the rectangle `u0, v0, u1, v1` with `u = x + z`, `v = z - x`; the four edges; the helper with its four modes; the pair is
>   one and the same tile with two direction codes. In plain words: the wall cuts the tile from corner to corner, each code names one of
>   its four quarters (0: +x, 1: +z, 2: -x, 3: -z), the main one lies outside the wall, the other one inside.
> - The whole rule for a stop, all divisions exact or towards zero. `even` means that `u - v` of the unit is even:
>
>   | Edge | Unit outside | Tile and code when even | Tile and code when odd |
>   |---|---|---|---|
>   | `v = v0`, each `u` | `(u, v0-1)` | `((u-v)/2 - 1, (u+v)/2)`, 0 | `((u-v)/2, (u+v)/2 + 1)`, 3 |
>   | `v = v1`, each `u` | `(u, v1)` | `((u-v)/2, (u+v)/2)`, 2 | `((u-v)/2, (u+v)/2)`, 1 |
>   | `u = u0`, each `v` | `(u0-1, v)` | `((u-v)/2, (u+v)/2)`, 2 | `((u-v)/2, (u+v)/2 + 1)`, 3 |
>   | `u = u1`, each `v` | `(u1, v)` | `((u-v)/2 - 1, (u+v)/2)`, 0 | `((u-v)/2, (u+v)/2)`, 1 |
>
>   The tile itself is half wall, so the stop is that tile plus the step of its code (`0x1430909b5`); when that one is not free, the
>   same less the step of the inner code (`0x143090a9d`). The stop is the middle of the tile found.
> - WRONG, 2026-12-29: "no bit 9/11 -> accepts, if not, it adds the offset". Bit 11, or bit 0 missing in a quarter, leads on to the
>   next tile; bit 9 in all four quarters rejects the stop at once, without a second try (`0x143090956`, `0x143090a12`).
> - Missing in it: before all this the filter looks at the outer quarter alone (`0x1430908a0`). When it is not free, `0x143090b30` takes the
>   first free quarter that touches it and lies in another tile; none: no stop (`0x1430908d3`).
> - WRONG, 2026-12-29: `(-1, 1)` is not in the table at `0x1463294a0`, which has the four steps only; the code writes it (`0x143090998`).
> - Not read again: which of the eight directions count as turned, `0x14229e4d0` and `0x14229e310`.

**Short answer.** For a building whose blocker is axis-aligned (even direction), `0x14229f7f0` returns the tile rectangle `{x0,z0,x1,z1}` and `0x142270670` enumerates the four sides: for every side step it hands over a **pair** of cells, first the outer side tile, second the inner tile beside it (`(x, z0−1)`/`(x, z0)` along the two z sides, `(x0−1, z)`/`(x0, z)` and `(x1, z)`/`(x1−1, z)` along the x sides), corners excluded. For a building **turned 45°** (odd direction; flag byte at `obj+8` in `0x14229fee0`), `0x14229fee0` returns the blocker rectangle in **rotated lattice coordinates** `(u,v)` (built from `0x14229e4d0`/`0x14229e310` and rounded with `0x1451dae3c`: `t7=(int(f3)+int(f4))/2`, `t8=(int(f3)−int(f4))/2`, `x0=t7,z0=t8,x1=t7+home_20,z1=t8+home_24`; `f3=round(2*t6)`, `f4=round(2*t5)`), and **`0x14226fdf0`** walks that rotated rectangle's four sides in `(u,v)`. For each step it converts `(u,v)` back to a tile cell by the half-sum/difference transform (integer division truncating toward zero) and emits a **pair of same-position cells carrying different 3-bit direction codes** (`0x20000000`, `0x40000000`, `0x60000000`); the callback chain `0x1422762d0 → 0x14226fc20` collects a 56-byte record `{main cell, vector{alternate cell}}`, and `0x14eed2f20 → 0x14ee62a50 → 0x143090870` tests the main cell in the path-layer grid; if it is not drivable it adds a direction offset from table `0x1463294a0` (`(1,0)`, `(0,1)`, `(−1,0)`, `(0,−1)`, `(−1,1)`) selected by the cell's high 3 bits, then tries the alternate direction from the vector, keeping the first valid cell (the outer side tile). The result is the **staircase ring of drivable tiles outside the 45° blocker**, instead of the four straight side rows; the cart then comes to the first reached target cell and stops in its centre `(cell_x+0.5, cell_z+0.5)` exactly as in the straight case (Job 145).

### The whole function `0x14226fdf0` (2171 B, `short`/`code` verified today)

Input: `arg1` = rotated rect `{int x0=u0 at +0, int z0=v0 at +4, int x1=u1 at +8, int z1=v1 at +0xc}`; `arg2` = callback object (first qword vtable fn = `0x1422762d0`, context at `+0x10`). Output: repeated calls `fn(rcx=&cellMain (8 B), rdx=&vectorHeader (cell alt in vector), r8=callbackObj)`; function stops early and returns 0/1 if a callback returns false.

1. **First loop — the two `v` edges (`v=v0` and `v=v1`), `u = u0 … u1−1`:**
   - Running `r15 = u`; `r14 = u + v0 − 1`; constant `edx = −2·(v0−1)`.
   - **Cell for edge `v=v0`:** `A = u − v0 + 1`, `B = u + v0 − 1`:
     - if `A,B` both even (`u−v0` odd): `cellMain = (A/2 − 1, B/2)`; else (both odd, `u−v0` even): `cellMain = (A/2, B/2 + 1) | 0x60000000` on z (all divisions truncate toward zero). This is the tile cell `(floor((u−v0)/2), floor((u+v0)/2))` for non-negative coords.
     - Alternate cell (same coords): `t = u−v0`, `s = u+v0`: if `t,s` even → `(t/2, s/2 | 0x40000000)`; if odd → `(t/2, s/2 | 0x20000000)`. Both are written into the record `{main, vector{alt}}` by the callback.
   - **Cell for edge `v=v1`:** calls `0x1422674c0({u, v1}, mode 0)`; if invalid (odd parity) computes fallback `(t/2, s/2 | 0x20000000)` with `t=u−v1, s=u+v1`; alternate cell built via `0x1422674c0({u, v1−1}, mode 2)` and, if invalid, mode 1. Both give the same transformed tile `(floor((u−v1)/2), floor((u+v1)/2))` with complementary direction flags (codes 2/1/0/3).
2. **Second loop — the two `u` edges (`u=u0` and `u=u1`), `v = v0 … v1−1`:** symmetric walk over `v`; cells built from `(u0, v)` and `(u1, v)` through the same transform helper (mode 0/2/1/3) and emitted as main + vector alternate with direction codes; left/right staircase tiles around the rotated rectangle.
3. **Transform helper `0x1422674c0(x, z, mode)` (323 B):**
   ```
   t = x − z;  s = x + z              // truncated division toward zero
   if (t & 1)==0 and (s & 1)==0:
       mode 0 → ( t/2,  s/2 | 0x40000000 )
       mode 2 → ( t/2 − 1, s/2 )
   else if (t | 1) odd and s odd:
       mode 1 → ( t/2,  s/2 + 1 | 0x60000000 )
       mode 3 → ( t/2,  s/2 | 0x20000000 )
   else invalid (invalid also for unknown mode)
   ```
   `0x14226fdf0` inlines the same transform for the `v`-edge pairs and calls the helper for `u`-edge / `v1` pairs.
4. **Direction encoding and consumer (`0x14226fc20`, `0x14eed2f20`, `0x14ee62a50`, `0x143090870`):**
   - High 3 bits of the packed cell's `z` dword (`>>29`) are the direction code; the offset table loaded at `0x1463294a0` gives:
     `code 0 → (+1,0)`, `code 1 (0x20000000) → (0,+1)`, `code 2 (0x40000000) → (−1,0)`, `code 3 (0x60000000) → (0,−1)`, `code 4 → (−1,+1)`.
   - `0x143090870` first samples the path-layer grid (`0x14308fd50`) at the main cell's coordinates `((cell<<3)>>3, ((cell>>32)<<3)>>3)`: all four quarter flags present and no bit 9/11 → accepts the main cell unchanged. If not, it adds the offset of the main direction code and samples again; if still not, and the vector has exactly one cell and same coordinate, it uses the alternate direction code from the vector (`i[q[vector+0x10]+4] >> 29`) and samples the offset-difference cell; only then rejects (returns byte 0). So for a 45° blocker the outer tile is picked among the staircase cell and its direction neighbours; the first accepted cell enters the target cell set.
   - The later filters (`0x142cc6830`/`0x1432701df`, job 145) and A* (`0x143296ac0`/`0x143296d80`) then choose the first reached target cell; `ArriveAtNextWaypoint 0x1509f03d0` stores its centre (`x+0.5,z+0.5`).

**What differs from the straight case (job 145, checks mark 2026-12-29):**

| | Straight building (even direction) | Building turned 45° (odd direction) |
|---|---|---|
| Rect source | `0x14229f7f0` → axis-aligned tile rect `{x0,z0,x1,z1}` | `0x14229fee0` → rotated rect in `(u,v)` coords `{u0,v0,u1,v1}`, built via `0x14229e4d0`/`0x14229e310` + rounding |
| Enumerator | `0x142270670` (976 B) | `0x14226fdf0` (2171 B) |
| Side loop | `x=x0..x1−1` and `z=z0..z1−1` | `u=u0..u1−1` (edges `v=v0,v1`) and `v=v0..v1−1` (edges `u=u0,u1`) — 4 loops in `(u,v)` |
| Emitted pair | main outer tile `(x, z0−1)` / `(x, z1)` / `(x0−1, z)` / `(x1, z)`, vector inner tile `(x, z0)` / `(x, z1−1)` / `(x0, z)` / `(x1−1, z)`; codes 1/3/2/.. | main + vector alternate **same tile** `transform(u,v,mode)` with parity-dependent direction codes 0..3 (half-sum/half-difference, integer trunc) |
| Shape of candidate set | four straight side rows (corners excluded) | staircase ring around the diamond; each side step is one tile along the diagonal line `v=const` or `u=const`, offset to the outside by the direction table when the boundary tile is blocked |
| Filter | `0x143090870` tests main, then direction offset; keeps first outer tile | same consumer, but uses the alternate cell's direction code from the callback vector for the second shift (`0x14eed2f20` keeps first valid) |
| Stop point | centre `(x+0.5,z+0.5)` of first reached target tile | same: centre `(x+0.5,z+0.5)` of first reached target tile (no separate door leg) |

### Address / byte table (what · viewer today · finds again)

| Address / bytes | What the code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x14226fdf0` (`0x14226fe0d` inputs; loops `0x14226fe80`, `0x1422702c1`; callback `0x142270031`/`0x14227004c`, `0x1422701f2`) | Rotated-rectangle side enumerator: 4 loops in `(u,v)`, emits main + vector alternate tile pairs with direction codes | needed for slantwise cart stop in 117 (`chain_scene`); not used yet | start bytes `48 89 54 24 10 55 53 56 57 41`; callers `0x14226f87c` (`0x14226f790`) and `0x14226fd0e` (`0x14226fca0`) |
| `0x14229fee0` (`0x1422a0065` store `t7`, `0x1422a0072` `t8`, `0x1422a007b/81` x1/z1) | Rotated blocker rect in `(u,v)` coordinate frame for odd directions: `t7=(int(round(2*t6))+int(round(2*t5)))/2`, `t8=(int(round(2*t6))−int(round(2*t5)))/2`, `u1=t7+home_20`, `v1=t8+home_24` | needed for 45° building | callers `0x14226f826`, `0x14226fcf7`; constants `0x14229e4d0`/`0x14229e310`/`0x1451dae3c`; bytes `0x1422a0065 44 89 0f ...` |
| `0x14229f7f0` (897 B) | Axis-aligned blocker tile rectangle for even directions | needed | callers `0x14226f8a3`, `0x14226fd1a` |
| `0x14226fca0` (333 B; `0x14226fcf7`/`0x14226fd0e` vs `0x14226fd1a`/`0x14226fd31`) | Chooses slanted vs straight enumerator: `b[obj+0x10+0x10] != 0` and direction table byte at `obj+8` → `0x14229fee0` + `0x14226fdf0`; else `0x14229f7f0` + `0x142270670` | dispatcher | callers `0x143270fa4`, `0x143271093` (`0x143270c80`) |
| `0x142270670` (976 B) | Straight rect side enumerator: loops x0..x1−1 / z0..z1−1, emits outer+inner cell pairs | straight case | caller `0x14226fd31`; start bytes `48 89 5C ...` |
| `0x1422674c0` (323 B) | Transform helper `(x,z,mode)` → `(t/2, s/2)` with parity modes 0/2/1/3 and flags 0x20000000/0x40000000/0x60000000 | needed for 45° cell formula | called at `0x142270093/110/12c`; start bytes `8b 02 4c 8b d1 8b 52 04 44 8d` |
| `0x1422762d0` → `0x14226fc20` (104 B) | Callback: appends 56-byte record `{main cell, vector alternate cell}` to the collector (`0x142275c00`, `0x142273ae0`) | record shape | callers `0x1422762dd`; record copy `0x142275fe0` |
| `0x14eed2f20` (5 instructions + jmp `0x14ee62a50`; bytes `4c 89 c0 49 89 d0 48 89 ca 48 8b 48 10 e9 ...`) | Callback wrapper that forwards context + main cell + vector to `0x14ee62a50`; plain code (not obfuscated) | needed | caller `0x1432a5c00` |
| `0x14ee62a50` (235 B) → `0x143090870` (690 B) | Direction-aware validity filter: tests main cell in path grid (`0x14308fd50`), else shifts by direction table offset, else uses alternate vector direction; accepts first valid outer cell | needed for slantwise side tile choice | offset table `0x1463294a0` loaded at `0x14309097f`; table bytes `(1,0),(0,1),(−1,0),(0,−1),(−1,1)` |
| `0x143270c80` (`0x143270fa4`, `0x143271093`; `0x143270f33` fn `0x1432a5c00`; `0x143270f2f` fn `0x1432a5bc0`) | Footprint/blocker cell collector for destination building; calls `0x14226fca0` for each ref/source with callback | not used | call bytes `0x143270fa4`, `0x143271093` |

### Shipped data / checks

- No shipped data changes here: geometry comes from `.ifo` `BuildBlocker` and object direction `f[obj+0xa8]` quantised by `0x142266620` (pi/8, pi/4 constants). Rust viewer: for slantwise buildings use the `(u,v)` transform above; for straight use the side-row rectangle; both end at the centre of the first reachable outer target tile (Job 145).
- **Checks mark on job 145 (2026-12-29)** is confirmed/answered: `0x142270670` hands over outer+inner (`0x14eed2f20` keeps first outer), straight case keeps outer ring; this job reads `0x14226fdf0` to its end for the 45° case.

### UNKNOWN / not checked

- Exact mapping of the 8-bit direction table index in `0x14229fee0` (the `b[&s_5f + b[obj+8] - 0x29]` table) to the four cardinal/45° directions; only odd directions enter `0x14226fdf0`, even enter `0x142270670`.
- Exact formulas of `0x14229e4d0`/`0x14229e310` alignment offset helpers beyond their use as `home_8/home_18`; and internal reason for the `0x143090870` second fallback direction subtraction (`t5 − offset[altDir]`) verified only as code path.
- No game frame observed; proof is exe code + shipped data only. Scratch files `job156_*` deleted after answer.



## Job 160 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped 117 `assets.xml`/`templates.xml`/`properties.xml`/silo cfgs/`.fc`; own work): which look a silo gets

**Short answer.** The three two-look silos — **77954** `Module Silo Roman`, **77955** `Module Silo Roman Celtic`, **152268** `Module Silo Greco Roman`, all Template **`ProductionModuleSilo`** (`ModuleType AdditionalModule`) — are **Static** buildings, so their look is **chance, not the tile**: the tile-hash picker `0x1435088c0` returns early because their `VariationControl` is not `ByPlayer` (1), and the build-mode random chooser `0x14f907c80` draws look index 0 or 1 from the shared thread-local LCG at build-mode entry (`0x1434fce80` → `0x14f907c80(obj,1)` at `0x1434fcf4f`) and re-draws the next ghost after each placement (`0x143501570` → `0x14f907c80(obj,0)` at `0x143501ae6`). Nothing depends on the tile, the owner farm, the stored good or its fill.

### Why the tile hash does not apply
- Shipped values: all three silo assets' `<Building>` blocks carry only `BuildingType`, `BuildingCategoryName`, `FunctionalEffects` (no `VariationControl`, no `BuildModeStartVariation`, no `BuildModeRandomRotation`); Template `ProductionModuleSilo` (`templates.xml` line 6215) has an empty `<Building />`; `properties.xml` Building defaults: **`VariationControl Static`** (0, line 2606), **`BuildModeStartVariation -1`** (line 2598). All three assets have `<Object><Variations>` with **2** items, both `data/base/graphics/roman/buildings/production/pasture/modules/production_module_silo_01.cfg` and `production_module_silo_02.cfg` (assets lines 295754/295757, 320303/320306, 1709280/1709283; the `roman_celtic` silo cfg files exist in the archives but **no 117 asset references them**).
- `0x1435088c0` (the `ByPlayer` tile look/turn picker, job 141) checks `if w[Building + 0x190] != 1 goto return` (short `0x14350899c`, bytes `0f 85 …`); for the silos `w[Building+0x190] = 0` (Static) → returns without writing `+0x8C`/direction. So `look = H(x,z,0xB0BF) % N` is **not** used for a silo.
- 4th `ProductionModuleSilo` asset **153816** `Module Dovecote Egyptian` has only **1** look (`data/dlc03/graphics/roman_egypt/buildings/production/field/dovevote/egypt_dovecote_01.cfg`), so no choice there (`N = 1`).

### What picks the silo look: `0x14f907c80` (chance), whole formula
`0x1434fce80` (build-mode object init) sets the current asset id into `CBuildModeObject+8` (`0x1434fcf49`) and calls `0x14f907c80(obj, force=1)` at `0x1434fcf4f`; `0x143501570` (`PlaceObjects`) calls `0x14f907c80(obj, force=0)` at `0x143501ae6` after a placement (unless `0x1431509f0(...)` returns nonzero at `0x143501adb`; what `0x1431509f0` asks is not read here, as in job 141). `0x14f907c80` (216 B; thunk `0x1434fde00`; only these two call sites):

```
rng15():                                  # 0x155c6eeb0 (thunk 0x144f4c270)
    block = TLS_random_block()            # 0x144f5dc60; state dword at block+0x28
    state = state * 0x343FD + 0x269EC3    # 214013, 0x269ec3; 32-bit wrap
    block.state = state
    return (state >> 16) & 0x7FFF         # 0..32767; seed source UNKNOWN
```

`0x14f907c80(obj, force)`:
1. `assetId = i[obj+8]`; `Building = 0x1429f5210(cfg(assetId))` (0 if none); `start = i[Building+0x144]` (`BuildModeStartVariation`, or -1 if none) — reads at `0x14f907ca2..cb5`.
2. if `!force && start != -1` → return (no change); if `Building` exists and `w[Building+0x190] ∈ {2 Religion, 3 MonumentEvent, 4 AqueductConsumer}` → return (`0x14f907ce3..ced`). **Static (0) passes both** (silo).
3. `i[obj+0x8C] = 0`; if `assetId == 0` → return; `N = 0x150198a90(assetId, i[obj+0x88])` (skin slot 0; `0x1437948d0` → `0x150198a90`: MeshGraphStyle prop 384 forces 1, else `(Object/Variations.end − begin)/8` — `0x150198b17`). If `N == 0` → return. For silos `N = 2`.
4. if `force && start != -1 && (u32)start < N` → `V = start` (`0x14f907d23..d36` with `ebx = start`); else:
   **`V = (rng15() + old) %u N`**, where `old = i[obj+0x8C]` before the store (`0x14f907d25 call rng15`; `0x14f907d2a 03 87 8c 00 00 00 add eax,[rdi+8Ch]`; `0x14f907d30 xor edx,edx`; `0x14f907d32 f7 f6 div eax,esi`; `0x14f907d34 mov ebx,edx`; `0x14f907d36 89 9f 8c 00 00 00 mov [rdi+8Ch],ebx`).
5. `i[obj+0x8C] = V`; `b[obj+0x94] = 0`; return `V` in the placement key: key `CBuildModeObject+0x88` has `+0` skin slot, `+4` Variation = `+0x8C` (job 141, line 1573).

**For a fresh build-mode object `old = 0`**: the constructor `0x1434fb090` zeroes the qword at `+0x88` (`0x1434fb0f4 48 89 b3 88 00 00 00`, and short `q[arg1+0x88] = 0`), so the first silo drawn gets **`V = rng15() % 2`** (uniform 0/1 over the LCG period: bit 16 of a full-period LCG is balanced). After a placement the stored `+0x8C` is the variation just placed, so the next ghost/silo in the same session gets **`V_next = (V_placed + rng15()) % 2`** — still 50/50 chance, not tile. If the build-mode object is re-initialised while `+0x8C` holds an old value, the same `(old + rng15()) % 2` applies. The TLS LCG seed (`0x144f5dc60` block `+0x28`, init `0x144f5da10` → `0x155d59760`) is **UNKNOWN**, so the exact look of one silo is not predictable from data; only the 0/1 chance formula is.

### How that variation reaches the placed silo
- Preview: `0x143502da0` (ghost validation) calls `0x143505b00(..., arg6 = arg1+0x88, ...)` at `0x14350330f`; inside, `i[arg6+4]` (= `CBuildModeObject+0x8C`, the value from `0x14f907c80`) is passed to **`SetVariation 0x143383a80(obj, i[arg6+4], 0)`** at `0x143505ffc` (short line `0x143505ff4`/`0x143505ffc`; it only overwrites key+4 from the dormant map at `CBuildModeObject+0x2B0` when a tile entry exists at `0x143505bee` — no writer of that map in this build, job 141 UNKNOWN 1). `0x143383a80` stores the raw index into object `+0x90` and rebuilds the model list (`0x143383b33`).
- Placement: `0x143501570` builds the placement record (`0x143509c80`, copy `v[arg2+0x14] = v[arg1+0x88]` at `0x143509d03`) and finalization `0x14351b640` calls `SetVariation 0x143383a80(t14, i[v14+0x14], 0)` at `0x14351be83` with that recorded variation. So the silo object keeps the drawn index 0 or 1.
- Other `SetVariation` callers (19 functions) are generic UI/skin/placement/save paths, not a silo rule; the silo asset has no `VariationControl` tag, so no UI "player may change it" was found either (table line 1758 "no such tag read").

### What does NOT pick it (each checked)
- **Tile:** not used (above: `VariationControl = Static (0)`, `0x1435088c0` early return at `0x14350899c`).
- **Owner farm / culture:** the owner farm's `ModuleOwner/AdditionalModule` selects **which asset** is built (77954 for Roman farms, 77955 for Roman Celtic farms, 152268 for Greco-Roman/Egyptian farms; job 138 (e) counts 3/3/4 owners), not which of the two looks within that asset; `0x14f907c80` reads only `obj+8` asset id, `obj+0x88` skin slot, `obj+0x8C` old; `0x150198a90(assetId, skinSlot)` reads only asset/skin. No owner handle is passed.
- **Stored good / fill:** all three silo assets declare the same `FactoryInputs Product 2069 "Good Wheat" Amount 1 StorageAmount 5`, `CycleTime 300`, `MaxTransporterRange 30`; the look is chosen at placement from the asset's 2-item `Object/Variations`; silo cfgs `production_module_silo_01.cfg`/`_02.cfg` contain 0 sequences (only `Conditions 0 x4` / `0 x6`, i.e. condition 0), and their `.fc` files contain only worker feedback groups (`static_shovel_01`, `static_farm_02`, `static_sit_03`, `walk_inspect_04`, …), 0 sequences — no look switch by production state, fill or stored product. `CSiloConsumptionData`/`SiloConsumption` (`SiloConsumption` block read by `0x14220e780`) are economy/UI data, not a Variation setter (no silo-specific `SetVariation` caller found).
- **Night/other states:** not linked to variation; silo cfgs carry no `Conditions` other than 0.

### Viewer consequence (`rust/app/src/desk/plot.rs`)
When a silo (or any `VariationControl Static` asset without `BuildModeStartVariation`) is placed, the look should be **chance 0..N−1**, not the tile hash and not always 0: `look = random 0/1` (50/50; or the engine's `(rng15()+old)%2` if a game-like RNG stream is kept). The tile formula `H(x,z,0xB0BF)%N` stays only for `VariationControl ByPlayer` assets (pastures, job 141). Exact per-click reproduction of the retail game is not possible without the unknown TLS LCG seed; the distribution is uniform 0/1.

### Address / byte table (what · viewer today · finds again)

Viewer today: `rust/app/src/desk/plot.rs` keeps the first look of all modules; none of the silo functions below is read.

| Address / bytes (today's `Anno117.exe`) | What the code does in the engine | Viewer | Finds again |
|---|---|---|---|
| `0x14f907c80` (216 B; thunk `0x1434fde00`; call sites `0x1434fcf4f`, `0x143501ae6`) | Random/start Variation chooser: skips on `!force && BuildModeStartVariation != -1` and on `VariationControl ∈ {2,3,4}`; sets `+0x8C = 0`; `N = 0x150198a90(assetId, skinSlot)`; uses `start` if force & valid, else **`(rng15() + old) % N`** (`0x14f907d2a` add `[rdi+8Ch]`, `0x14f907d32` div), stores `+0x8C`, clears `+0x94`. | not used | bytes at `0x14f907d2a 03 87 8c 00 00 00`, `0x14f907d32 f7 f6 89 d3 89 9f 8c 00 00 00`; calls `0x144f4c270`, `0x1437948d0`, `0x1429f5210`; call sites `0x1434fcf4f` / `0x143501ae6` |
| `0x155c6eeb0` (41 B; thunk `0x144f4c270`), `0x144f5dc60` | Thread-local LCG: `state = state*0x343FD + 0x269EC3; return (state>>16) & 0x7FFF`; state at TLS block `+0x28`; seed/init UNKNOWN. | not used | constants `0x343fd`, `0x269ec3`; call `0x144f5dc60` at `0x155c6eeb4` |
| `0x150198a90` (220 B; via `0x1437948d0`) | Look count N: MeshGraphStyle prop 384 → 1; skin slot 0 → `(Object/Variations.end − begin)/8` (`0x150198b17`); skin k > 0 → property 418 list count. Silo assets return 2 (dovecote 153816 returns 1). | count already built in rust/files | `0x150198ab5` call `0x14c52fc60`, `0x150198ae6` call `0x1429fa990`; `shr 3` at `0x150198b17` |
| `0x1435088c0` (518 B) gate `0x14350899c 0f 85 10 01 00 00` | ByPlayer tile hash picker: returns unless `w[Building+0x190] == 1`; silos are Static (0) so never reach the hash; pastures use it (job 141). | not used for silos | gate compare `w[v2+0x190] != 1`; string classes from `0x145670520` |
| `0x1434fb090` ctor; `0x1434fb0f4 48 89 b3 88 00 00 00` | Build-mode object ctor zeroes qword at `+0x88` (skin slot + Variation `+0x8C` start at 0) and byte `+0x94`. | not used | byte at `0x1434fb0f4`; short `q[arg1+0x88] = 0` |
| `0x1434fce80` (485 B) build-mode init; call `0x14f907c80(arg1,1)` at `0x1434fcf4f` | Init of CBuildModeObject for the chosen asset: sets `+8` asset id, calls random Variation with force=1, base direction `0x1434fd070`. | not used | call at `0x1434fcf4f`; bytes `e8 ac 0e 00 00` |
| `0x143501570` (2720 B) PlaceObjects; call `0x14f907c80(arg1,0)` at `0x143501ae6`; `0x143501adb` guard | Click placement: commits preview objects, clears preview pool, re-rolls the next ghost's Variation with force=0 (unless `0x1431509f0` returns nonzero), then re-hashes direction if `BuildModeRandomRotation != 0`. | not used | call at `0x143501ae6`; `0x143501adb` guard; record builder `0x143509c80` |
| `0x143505b00` (1882 B) preview; `0x143505ffc e8 7f da e7 ff`; `0x143505bee` | Creates/updates preview object with placement key `arg6 = CBuildModeObject+0x88`: reads `key+4` Variation (`+0x8C`) and calls `SetVariation 0x143383a80` at `0x143505ffc`; dormant map `+0x2B0` can override key+4 at `0x143505bee` (map has no writer). | not used | call at `0x143505ffc`; key read `i[arg6+4]`; call from `0x14350330f`/`0x1435035c8` |
| `0x14351b640` (9946 B) finalization; `0x14351be83` call `0x143383a80(t14, i[v14+0x14], 0)` | Creates placed objects from the placement record and sets each object's variation from record `+0x14` (copied from key `+4` by `0x143509c80`). | not used | call at `0x14351be83`; `0x143509d03` copy |
| `0x143383a80` (354 B) `SetVariation` | Stores raw variation index into object `+0x90` and rebuilds the model/variation selection; callers 19 generic paths, none silo-specific. | not used | store `0x143383b33 89 af 90 00 00 00`; caller list |
| `0x1429f5210` / `0x14568a008` / `0x14568eb48` | `Building` block getter + `VariationControl` / `BuildModeRandomRotation` readers (job 141 table); silo assets/template omit them → defaults `Static` (0), `BuildModeStartVariation -1` (properties.xml lines 2598/2606). | used by rust/files? (fields not read for silo) | strings `VariationControl` `0x14568a008`, `BuildModeRandomRotation` `0x14568eb48` |

### Shipped data examples (re-read 2026-12-29)

- `assets.xml`: 77954 line 295711 (`ProductionModuleSilo`, `Module Silo Roman`), 77955 line 320262, 152268 line 1709238, 153816 line 1709355 (Dovecote, 1 look). The three silos' `<Object><Variations>` each list exactly `production_module_silo_01.cfg` and `production_module_silo_02.cfg` under `data/base/graphics/roman/buildings/production/pasture/modules/`; no `VariationControl`, `BuildModeStartVariation` or `BuildModeRandomRotation` tag in their `<Building>` block; `ProductionModuleSilo` template `<Building />` empty (`templates.xml` line 6215); `properties.xml` lines 2598 (`BuildModeStartVariation -1`) and 2606 (`VariationControl Static`).
- `assets.xml` silo `FactoryInputs`: Product 2069 `Good Wheat` (`assets.xml` GUID 2069 line ~?; `<Name>Good Wheat</Name>`), Amount 1, StorageAmount 5, CycleTime 300, MaxTransporterRange 30 (same all three).
- `production_module_silo_01.cfg` (16,425 B) / `_02.cfg` (24,306 B) in `graphics_roman.rda`: 0 `<Sequence>`; `<Conditions>` value 0 (4 and 6 occurrences); models `basket_02.cfg` + `production_module_silo_02_main`/`_wall`, material textures `production_module_silo_pottery_grain_*`; `.fc` 25,505 / 29,194 B with 5 dummies/groups of static farm workers, 0 sequences.
- `AssetPool All Silos` 83609 lists 77954, 77955, 152268 (line 1386670); referenced as `<Wonder>83609</Wonder>` by Patron Epona (line 1264631) — not a look rule.

### Old-doc corrections (placed at the old lines)

- `ANNO117-OBJECT-CONDITION-BITS.md` Job 141 formula lines 1623-1632, line 1585: **WRONG/incomplete, 2026-12-29 (Job 160):** the random path is **`Variation = (RNG15() + old) %u N`**, where `old = i[CBuildModeObject+0x8C]` before the store (`0x14f907d2a add eax,[rdi+8Ch]`; `0x14f907d32 div eax,esi`; `0x14f907d36` store), not `RNG15() %u N` alone. On a fresh build-mode object `old = 0` (ctor `0x1434fb090` zeroes qword `+0x88` at `0x1434fb0f4`), so the first draw equals `RNG15() % N`; after a placement/re-init the previous index is added mod N. The rest of Job 141 (ByPlayer tile hash, gates, preview/commit) stands confirmed 2026-12-29.
- `ANNO117-OBJECT-CONDITION-BITS.md` "The looks of all modules" lines 1751 and 1758-1760: **answered 2026-12-29 (Job 160):** the 3 silos get look index 0 or 1 by **chance** from `0x14f907c80` (`RNG15() + old) % 2`, N = 2; they are `VariationControl Static` (0), so the tile hash `0x1435088c0` returns early; no dependence on tile, farm, stored good or fill; first look in the viewer should become a 50/50 choice at placement.

### UNKNOWN / not checked

- TLS LCG seed/source (`0x144f5dc60` +0x28, init `0x155d59760`) remains UNKNOWN (job 141); only the draw formula and the uniform 0/1 distribution over the LCG period are proven. Exact retail outcome of one placement therefore not predictable from data.
- `0x1431509f0` guard at `0x143501adb` (whether the next ghost's Variation re-roll is skipped in some placement mode) not read; its effect is only on the next piece in the same build session, not on the already-placed silo (which got the entry draw).
- Whether the game reuses one `CBuildModeObject` across different building-mode entries (so `old` at build-mode entry could carry a previous asset's index) was not traced; formula handles both (`old=0` fresh, `(old+RNG)%N` reused), and both keep the look chance-only.
- `CSiloConsumptionData`/`SiloConsumption` UI code not traced; no Variation write found in its readers from the string xrefs.
- No game frame or live run observed; proof is installed exe code + shipped 117 data.

## Job 172 — Anno 117: mouse pointers, root mouse dispatch, and the place tool's mouse path (2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs` + shipped `assets.xml`/`properties.xml`; subagent 172A, parent raw-verified `0x142df57ca`, `0x142e57538`, `0x1435098fb`, `0x1434fc3f4`, `0x143501943`, `0x143506709`, `0x1435055bb`, `0x142df57c0` loop) — PROVEN unless marked; static exe/data only, nothing runtime-tested

### (a) Mouse pointers and who sets each

- **Setter `0x142df57c0(ui, cursorGuid, slot)`:** writes `i[ui+0x40+slot*4] = guid` (bytes `0x142df57ca 89 54 81 40 33 c0 48 8d 51 40 83 3a 00 75 10 ff c0 48 83 d2 04 83 f8 04 7c f0 …`), walks the **4** slots 0..3, takes the lowest non-zero; window `0x14746f2c0` fields `+0x48`, `+0x128`, `+0x12c` are updated on change. **Formula:** `win = min {s in 0..3 : ui.slot[s] != 0}`. **Finds again:** loop bound `83 f8 04` with `83 3a 00` zero test and `+0x40` array. Anno 117 has **no MouseCursorMode dataset**; slot meanings come from setters only.
- **Who sets each slot (callers of `0x142df57c0`):**

| Caller | Slot | Cursor set | Meaning |
|---|---|---|---|
| `0x142d3b930` (WorldMapSelectionManager ProcessMouseEvent) | 3 | `2001026` Default when nothing selected | world-map default |
| `0x142df4eb0` | 0 | `2001059` InvisibleCursor if `control+0x14` | hide cursor (control flag) |
| `0x142df5920` | 0 | `2001059` InvisibleCursor | hide cursor |
| `0x142fcf250` | 3 | cursor chosen by **`0x142fcfc00`** from Target asset fields `+0xf0/+0xf4/+0xf8/+0xfc/+0x100` | hovered target cursor (also called from `0x140f4f5e0`) |
| `0x142ff4710`, `0x142ff47c0` | 3 | target/tool cursor | selection/tool feedback |
| `0x143157630` | 1 | camera cursor `2001195/2001196/2001197` (Pan/Rotate/Zoom) | camera navigation |
| `0x14933581f` | — | inline caller path | not decoded |

- **Build/tool cursors:** `2001203 CursorBuild` used at `0x1435055bb` (`05 33 89 1e 00` = add eax,0x1E8933 = 2001203, inside `0x143505080`) and `0x14351150b` (inside `0x1435113d0`); `97653 CursorDisabled` stored in ghost cursor field `+0x90` as fallback; `0x143505592–0x1435055e9` selects among `0x1e8933` / `0x1e8939` / `0x2d2bd` or `97653` from cost/blueprint status and stores it at `cursor+0x90` via `0x1434efb10` (inside `0x143505080`). **Finds again:** immediates `97653` / `2001203` next to `call 0x142df57c0`.
- **Target ⇄ cursor map in shipped data (25 Target assets carry cursor fields):**
```
18552 Default T=2001034 D=97653 M=2001028 Pos=2001028 PosDis=97653
2001296 Attack T=2001298 D=97653 M=97653 Pos=2001297 PosDis=97653
141040 CannotAttack T=97653 D=97653 M=97653 Pos=97653 PosDis=97653
7735 BrushMode (Disable=97653 PosDis=97653)
501679 CannotCollect T=97653 D=97653 M=97653 Pos=97653 PosDis=97653
2001294 Collect T=2001385 D=97653 M=2001372 Pos=97653
2001303 CollectOnClick T=2001035 D=97653 M=2001029 Pos=2001029 PosDis=97653
501863 CoopPing T=501927 D=97653 M=501927 Pos=501927 PosDis=97653
140561 CreatePatrol T=501851 D=97653 M=501851 Pos=501851 PosDis=97653
4195 Customize T=24509 D=97653 M=24508 Pos=24509 PosDis=97653
2001044 Delete T=2001036 D=97653 M=2001030 Pos=2001036 PosDis=97653
31829 Disembark T=2001384 D=97653 M=2001371 Pos=2001384 PosDis=97653
31827 Embark T=129645 D=97653 M=2001372 Pos=2001372 PosDis=97653
131598 CannotEmbark T=97653 D=97653 M=97653 Pos=97653 PosDis=97653
152962 Multi Embark T=129645 D=97653 M=129645 Pos=129645 PosDis=97653
2001352 Escort T=2001383 D=97653 M=2001370 Pos=2001370 PosDis=97653
2001042 MoveBuilding T=2001035 D=97653 M=2001029 Pos=2001035 PosDis=97653
2001043 Stamp T=185021 D=97653 M=185022 Pos=185021 PosDis=97653
502193 Downgrade T=502195 D=97653 M=502194 Pos=502195 PosDis=97653
412 Upgrade T=502405 D=97653 M=502404 Pos=502405 PosDis=97653
2001244 SetRallyPoint T=501558 D=97653 M=501558 Pos=501558 PosDis=97653
2001744 UseItem T=2001297 D=97653 M=2001297 Pos=2001297 PosDis=97653
2001000 Move T=2001038 D=97653 M=2001038 Pos=2001038 PosDis=501558
43180 MoveFormation T=43186 D=97653 M=43186 Pos=43185 PosDis=43185
150267 Note T=159498 D=159498 M=159498 Pos=159498 PosDis=159498
```
- **All 56 MouseCursor assets of Anno 117** (id, name, image under `data/base/graphics/ui/cursors/`):
```
2001026 Default cursor_standard.png; 2001059 InvisibleCursor cursor_invisible.png; 2001191 GuiCursor cursor_standard.png; 25000237 GuiButtonCursor animated/default.ani; 25000236 GuiTextInputCursor animated/type_tool.ani; 41594 GuiContextMenuCursor animated/context.ani;
97653 CursorDisabled animated/disabled.ani; 2001196 CursorRotate animated/rotate.ani; 2001195 CursorPan animated/move.ani; 2001197 CursorZoom animated/zoom.ani;
2001028 CursorSelect cursor_standard.png; 2001034 CursorSelectActive animated/default.ani;
2001203 CursorBuild build_possible.png; 2001204 CursorBuildActive animated/build.ani; 2001030 CursorDelete cursor_delete.png (HotSpotY 16); 2001036 CursorDeleteActive animated/distruct.ani;
2001031 CursorPipette cursor_copy.png (HotSpotY 32); 2001037 CursorPipetteActive animated/picker.ani; 2001029 CursorMoveBuilding grab.png; 2001035 CursorMoveBuildingActive animated/grab_active.ani; 2001209 CursorRelocate cursor_move.png; 2001210 CursorRelocateActive animated/grabbed.ani;
2001038 CursorWalk cursor_ship_active.png; 501558 CursorWalkActive Animated/arrows_in.ani;
2001371 CursorDrop animated/disabled.ani; 2001384 CursorDropActive animated/unload.ani; 2001372 CursorPickup ship_pickup.png; 2001385 CursorPickupActive animated/pick_up.ani;
501592 CursorRepair repair_ship.png; 501591 CursorRepairActive animated/repair.ani; 2001370 CursorEscort ship_follow.png; 2001383 CursorEscortActive animated/follow.ani; 501850 CursorPatrol patrol.png; 501851 CursorPatrolActive animated/patrol.ani; 501926 CursorCoopPing ping.png; 501927 CursorCoopPingActive animated/ping.ani;
502194 CursorDowngrade downgrade.png; 502195 CursorDowngradeActive animated/downgrade.ani; 502404 CursorUpgrade upgrade_roman.png (HotSpotX 16); 502405 CursorUpgradeActive animated/upgrade_active.ani;
24508 CursorSkin brush.png (HotSpotY 32); 24509 CursorSkinActive animated/brush.ani; 43185 CursorMoveFormation animated/move_formation.ani; 43186 CursorMoveFormationActive animated/move_formation.ani;
2001297 CursorAttack aim.png; 2001298 CursorAttackActive Animated/crrosshair.ani; 93592 CursorMeleeAttack melee.png; 93593 CursorMeleeAttackActive animated/melee.ani; 2001868 CursorUseActive animated/gear.ani;
97616 CursorEnqueueWalkActive Animated/arrows_in.ani; 97617 CursorOpenTransferGoodsMenuActive Animated/arrows_in.ani; 129645 CursorEmbarkShip animated/unload.ani; 159498 CursorNoteActive animated/note.ani; 159499 CursorNote note.png;
185021 CursorStampActive animated/stamp.ani; 185022 CursorStamp stamp.png (HotSpotY 32)
```

### (b) Root mouse dispatch and all tools it hands to

- **Event struct** (formatter `0x142e86e70`): `+0x08` consumed byte; `+0x10` type (0 move, 1 down, 2 up, 3 dbl, 4 wheel); `+0x14` button; `+0x18`/`+0x1c` x/y; `+0x20`/`+0x24` dx/dy; `+0x28` wheel delta (proven separately in the 117 exe).
- **Dispatcher `0x142e57480(EventSystem, source, event*)`:** called from `0x142e45d90` (called from `0x142dea410`/`0x142dea6c0`/`0x142dea840`, which forwards non-mouse channels to vt 7/4/6/2/1 and mouse events to `0x142e57480`). Channel vector at `arg1 + i[source+8]*24 + 0xb8`; entries 0x18 B `{ptr, name, type +0x10, active +0x14}`. For each active entry calls **slot 5** `q[v13].vt5(q[v13], event, 0)` (bytes `0x142e57538 ff 50 28 80 7f 08 00 75 0b 48 83 83 18 …`) and stops when `b[event+0x08] != 0`. **Formula:** `for p in active(channel[source].list): p.vt5(event,0); if event.consumed: break`.
- **Registration:** push `0x14dd81630`; input base `q[0x14746ecc0]-8`, device object `q[base+0x40]`, lists at `+0xa0`/`+0xb8`. Known entries: **"BuildMode"** (pointer = CBuildModeManager `+0x888`), **"BuildModeManager"** (pointer = manager `+0x48`), type 7, registered in `0x14e84d080`; **"TargetManager"** type 8 in `0x14d6628b0`; **"ShortcutManager"** string `0x1456efed8` in `0x1440a5ee0`. Other names (camera, UI, popup) not enumerated in 117.
- **Tool objects BuildMode creates** (factory `0x14314e9c0`, 9 cases):

| Case | Size | Ctor | Vtable | What is known |
|---|---|---|---|---|
| 0 | 832 B | `0x1434fb090` (init `0x1434fce80`) | `0x145740910` CBuildModeObject | **place/build tool** — slots 1 `0x1434fbfc0`, 5 `0x1434fbdb0`, 7 `0x1434fbfb0`, 10 `0x1434fce40`, 11 `0x1434fc110`, 17 `0x1434fce80`, 19 `0x1434fd330`, 21 `0x143509800`, 26 `0x14350a8c0` |
| 1 | 152 B | `0x143513000` | `0x145741238` | class role UNKNOWN |
| 2 | 1408 B | `0x14355c1f0` | `0x145740c38` | `meshgraph::CBuildModeGraphBase<0>::TryApplyPreview` `0x14355e2d0` |
| 3 | 1400 B | `0x14353b7a0` | `0x145741548` | graph base `<1>` `0x14353e7a0` |
| 4 | 1400 B | `0x143563600` | `0x145741038` | graph base `<2>` `0x143565660` |
| 5 | 1400 B | `0x1435464e0` | `0x145741748` | graph base `<3>` `0x143548560` |
| 6 | 392 B | `0x14f980060` | `0x145740ab0` | role UNKNOWN |
| 7 | 1400 B | `0x14354d7e0` | `0x145741970` | graph base `<4>` `0x14354f830` |
| 8 | 1400 B | `0x143554c40` | `0x145740e38` | graph base `<5>` `0x143556e40` |

- **Manager:** CBuildModeManager RTTI `0x145780a70`, `SetBuildMode 0x14314d520`, `BuildGameObject 0x143150c30` (+ helpers `0x143199d40`, `0x14319a0f0`, `0x14319a700`); polygon tool `0x14350d070` (field placement, quota `0x143603c60`, subtile counts).

### (c) Place tool: one mouse move in call order, formulas, cursor/blueprint status

1. **`0x142e57480`** dispatch → "BuildMode" = CBuildModeObject (manager `+0x888`) → slot 5 **`0x1434fbdb0`**.
2. **`0x1434fbdb0(tool,event)`:** if `i[event+0x10] == 4` (wheel): rotate by `i[event+0x28] mod 4` (90° steps); else screen→ground, two paths:
   - **Path A** (`0x140b5e120()+0x10 == 1`): camera `0x140f57bb0()` (`+0x70` x/z, `+0x78` height) → `0x142d26880(world, out{x,y,z,valid}, pos{x,z}, 0x145741b80, 0)`.
   - **Path B** (else): `0x14d686e10(world, screenFloat{x,y}, &s_48, 1, &max)` using camera `0x140a9b720` and `0x143157d80(camera, sx, sy, &p0, &p1, matrix)` (unproject), then normalize `p1-p0` and `0x142d1ee20(world, p0, dir, &hit, …)` (raycast); no hit → centre fallback `0x140a9b6c0()+0x7c / +0x84`.
   - Calls **slot 21 `0x143509800(this, &point{x,z,h}, i[event+0x10], i[event+0x14])`** at `0x1434fbf8a` / `0x1434fc0ed`.
3. **Slot 21 `0x143509800(tool, point*, type, button)`:** mouse up + left (`type == 2`, `button == 0`) → **`0x143501570(this, event, 0)`** (commit) at `0x143509904` (bytes `0x1435098fb 45 33 c0 48 8b d6 48 8b cb e8 67 7c ff ff`); hover path calls `0x14f90fb50`.
4. **Per-frame ghost tick, slot 11 `0x1434fc110`:** reads cursor tile handle `0x1432e4640(app+0x78)` at `0x1434fc28a`; builds point and calls **`0x143501570(this, &point, 1)`** (preview/update) at `0x1434fc3fe` (bytes `0x1434fc3f4 41 b0 01 48 8d 55 98 48 8b ce e8 6d 51 00 00`); commit finalisation `0x14351b640` at `0x1434fc463`; direction pick `0x1434fd070`; pipette call `0x14350be10` → `0x143501570` at `0x14350bedb`; `0x14351e8a0` CPipetteInfo::PlaceObjectsFinal.
5. **`0x143501570` PlaceObjects (commit arg3=0, preview arg3=1):** (a) residual module quota `0x143603c60` at `0x143501943` (divided by 4); (b) general check `0x143500c90` at `0x1435019ea`; (c) tile from float: `tile.x = floor(p+0x74)`, `tile.y = floor(p+0x7c)` at `0x143501c7c` / `0x143501c8a`; (d) ghost validation `0x143502da0` (and `0x143505080` variant) for the preview, flags packed via `0x14f92da30` from `0x1435043d6`; (e) preview object `0x143505b00` (StateBits 8 via factory `0x14e35edf0` at `0x143505e68`; `SetVariation 0x143383a80` at `0x143505ffc`); (f) **`0x1435066e0(obj, blueprintFlag, status, buildObj+0x238, …)`** → calls `0x143508d70` at `0x143506709` (ghost status/colour hook — job 173); (g) cursor `0x143505080` / `0x1435113d0` select status GUID among `0x1e8933` / `0x1e8939` / `0x2d2bd` or `97653 CursorDisabled` and store it at cursor `+0x90` (via `0x1434efb10`, sites `0x143505592–0x1435055e9`, `0x1435055bb`, `0x14351150b`).
6. Current build asset id is read via `0x140b256b0()+0x64/+0x68`.

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x142df57c0`; `0x142df57ca 89 54 81 40 33 c0 48 8d 51 40 83 3a 00 75 10 ff c0 48 83 d2 04 83 f8 04 7c f0` | set cursor slot 0..3, lowest non-zero wins, updates window `0x14746f2c0` `+0x48/+0x128/+0x12c` | not used yet | `83 f8 04` loop + `+0x40` array |
| `0x142fcfc00` | Target asset cursor chooser (fields `+0xf0..+0x100`), called from `0x142fcf250` at `0x142fcf572` and `0x140f4f5e0` | not used yet | callers of `0x142fcf250` / `+0xf0` reads |
| `0x142e57480`; `0x142e57538 ff 50 28 80 7f 08 00 75 0b 48 83 83 18 …` | root mouse dispatch per channel, stops on `event+8` | not used yet | `ff 50 28` + `80 7f 08 00` in `0x142e57xxx` |
| `0x142e45d90` | dispatches all channels, mouse → `0x142e57480` | not used yet | callers `0x142dea410`/`6c0`/`840` |
| `0x142e86e70` | event→text formatter | — | string refs |
| `0x14e84d080` | registers "BuildMode" (`manager+0x888`) and "BuildModeManager" (`manager+0x48`), type 7 | not used yet | strings `"BuildMode"` / `"BuildModeManager"` |
| `0x14314e9c0` | 9-case tool factory | not used yet | RTTI `0x145780a70` manager vt |
| `0x1434fbdb0` | CBuildModeObject slot 5 mouse listener (wheel rotate, screen→ground, slot 21) | not used yet | vtable `0x145740910` slot 5 |
| `0x1434fc110` | slot 11 per-frame ghost tick (`0x143501570(...,1)` at `0x1434fc3fe`; finalise `0x14351b640` at `0x1434fc463`) | not used yet | vtable `0x145740910` slot 11 |
| `0x143509800` (call at `0x143509904`) | slot 21 input handler; up+left → `0x143501570(this,event,0)` | not used yet | vtable slot 21 |
| `0x143501570` | PlaceObjects (preview arg3=1 / commit arg3=0) | not used yet | callers `0x143509904`, `0x1434fc3fe`, `0x14350bedb` |
| `0x14d686e10`, `0x143157d80`, `0x142d1ee20` | screen→ground wrapper, unproject, raycast (Path B) | not used yet | calls inside `0x1434fbdb0` |
| `0x142d26880` | ground from camera position (Path A) | not used yet | call inside `0x1434fbdb0` |
| `0x143501943`, `0x1435019ea`, `0x143501c7c`/`8a` | quota `0x143603c60` (/4), general check `0x143500c90`, floor tile | not used yet | inside `0x143501570` |
| `0x143502da0`, `0x143505080`, `0x1435113d0` | ghost validation, CursorBuild 2001203 + status cursor `+0x90` | not used yet | callers of `0x142df57c0` with `2001203`/`97653` |
| `0x143505b00` (factory `0x14e35edf0` at `0x143505e68`; `0x143383a80` at `0x143505ffc`) | preview object, StateBits 8, SetVariation | not used yet | inside `0x143501570` |
| `0x1435066e0` → `0x143508d70` (call at `0x143506709`) | ghost status / blueprint flag hook | not used yet (job 173) | callers of `0x1435066e0` |

**Old notes:** addresses `0x143501570`, `0x143501943`, `0x1435019ea`, `0x143501c7c/8a`, `0x143502da0`, `0x143505080`, `0x1435113d0`, `0x143505b00`, `0x1435066e0`, `0x143508d70` **confirmed 2026-12-29**; 117 has no `MouseCursorMode` dataset. **UNKNOWN:** blueprint colour formula in 117 = job 173; roles/class names of factory cases 1 and 6 and graph-base variants 2–5, 7, 8 beyond `TryApplyPreview`; complete 117 processor registration list (camera/UI/popup beyond BuildMode, TargetManager, ShortcutManager); `0x14933581f` and `0x14f90fb50` bodies not read; nothing run in viewer. Scratch `job172` deleted.

