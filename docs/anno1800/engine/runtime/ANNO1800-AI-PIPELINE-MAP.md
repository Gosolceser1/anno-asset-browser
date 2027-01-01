# Anno 1800 AI pipeline map

Runtime map of the Anno 1800 AI: participant identity and registry, profile data, readers, ticks, target providers, global AI assets and scripting.
Labels follow AGENTS.md section 3; entries marked LEAD come from Old docs and still need confirmation in Anno1800.exe
and the shipped data. Old doc labels (VERIFIED/EXPERIMENTAL) are kept as written and are leads until re-proven.
Participant sections merged from the former ANNO1800-PARTICIPANTS-AI-MAP.md (migrated from Old docs CUSTOM-NPC.md; old-doc findings are leads to reconfirm per AGENTS.md section 3).

## AI model
- An Anno 1800 AI is native decision code reading data parameters; data owns numbers/lists/weights (pacing, palette weights, ship composition, target priorities, defence, budgets, diplomacy thresholds, share strategy), code owns the decision tree — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:18
- `DiplomaticAction` dataset has 19 fixed entries (no hire-pirate/mercenary/protection); `AITargetType` 7 entries; `AttackCondition` 8 entries — [VERIFIED (data, datasets.xml)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:31, :99, :193
- Participant slots `Mod1`…`Mod20` exist for new NPCs; participant enum has 169 entries — [VERIFIED] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:37, :153

## Participant identity, profile reader, registry (exe sha256 c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7)
- Participant table 169 `char*` at 0x14506e1e0: Human0-7, Neutral, General_Enemy, Test_Doedel, advisors, 3rd parties, Second_ai_01_Jorgensen..Second_ai_10_Hunt (25-34), Second_ai_11_Mercier (64), Mod1..Mod20 (149-168); matches datasets.xml dataset ParticipantID (id 349, "DO NOT CHANGE ORDER!") 169/169, 0 differences — [PROVEN] — src: Old docs/anno1800/CUSTOM-NPC.md:283-307,649
- `FUN_142092440` reads `AIParticipantID` via `FUN_140077b40`; "[NONE]" -> 0xffff; loop i < 0xa9; stores u16 at this+0x10; also reads `AILogoGuid` — [PROVEN] — src: Old docs/anno1800/CUSTOM-NPC.md:286-296,650
- `0x142092440` reads `AIParticipantID` (`[NONE]` -> `0xffff`), walks 169 entries, stores u16 at `+0x10`; also reads `AILogoGuid` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/CUSTOM-NPC.md:650
- Unknown participant string: loop finds no match, field keeps previous value (0xffff on fresh profile), no error/log — [PROVEN (code) / INFERRED (no log)] — src: Old docs/anno1800/CUSTOM-NPC.md:309-311
- Profile reader `FUN_14233ca90` (vtable slot 0x1452f0d38): ProfileType 4-entry loop `14233cc5f CMP R13D,0x4` table 0x1452c4fd8 stored +0x20; ParticipantID 169 loop `14233cdc7 CMP R13D,0xa9` table 0x14506e1e0 stored +0x2c (u16); DefaultColor 16-entry table 0x14506e7d0; also reads ProfilePicture (0x1452f64c8), NotificationBackground (0x1452f6510) not listed in properties.xml MetaProfile — [PROVEN] — src: Old docs/anno1800/CUSTOM-NPC.md:102-106,313-325,651
- `0x14233ca90` is the `Profile` reader: `ProfileType` 4-entry loop (`0x14233cc5f CMP R13D,0x4`), `ParticipantID` 169-entry loop (`0x14233cdc7 CMP R13D,0xa9`), `DefaultColor` 16-entry table `0x14506e7d0` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/CUSTOM-NPC.md:651
- Registry: `CSessionParticipantManager::CreateParticipant` 0x1402655c0 (short id): `140265842 MOV RCX,[0x1462da320]` singleton, `140265849 CALL 0x142042ab0`; `FUN_142042ab0` binary search of 0x20-byte records between registry+0xf60 and +0xf68 keyed by u16 at +0; returns 0 if absent; `CParticipantManager::CreateParticipant_IfNecessary` 0x1409b9840 calls lookup at 0x1409b9ae8; special branch `param_2 != 0x40 || FUN_14031f8c0()` for participant 64 (Mercier DLC) — [PROVEN] — src: Old docs/anno1800/CUSTOM-NPC.md:327-346,652-655
- `rdgs::CPropertyConstructionAI` string 0x145077878, `rdgs::CPropertyMilitaryAI::OnGameTick` 0x145144508; methods GrantSettlePermission, StartAttack, TryFindFittingTarget, UpdateFleet, StartDefend, StartEscort; `ConstructionAI2` sub-object — [INFERRED (strings)] — src: Old docs/anno1800/CUSTOM-NPC.md:350-356,656
- `Profile_2ndParty` string absent from exe; property strings CPropertyTrader 0x145077c41, CPropertyPirate 0x145077b89, CPropertyItemCrafter 0x145077a91; MilitaryAI text "Currently Only supported for ConstructionAIs" 0x145144dc8 loaded at 0x141076e3c next to Pirate 0x145144dbc; template names are data — [INFERRED] — src: Old docs/anno1800/CUSTOM-NPC.md:709-714
- Whether Trader/Pirate run on a participant that also has ConstructionAI — [NOT FOUND] — src: Old docs/anno1800/CUSTOM-NPC.md:712-713
- `ts.` API: 290 distinct `TextSources.TextSourceRoots.*` strings incl. AiConstruction.Cheats.SetSkinGuid/ResetSkins/SetDebugParticipant, AreaManager.Railway.SetRandomSkin, Participants.SetChangeParticipantReputationTo, Discovery.ShowParticipant/HideParticipant, Participants.GetParticipant(i).ConstructionAI2.MetaShipHandler.*, CheatEnterSession, Trader.ForceBuild, Pirate.DebugIncreaseAreaOfActivityRange, Contracts.SetTraderGUID, ScenarioItemTrade.SpawnItemTraderAtSelection — [PROVEN (strings)] — src: Old docs/anno1800/CUSTOM-NPC.md:724-737
- `SetSkinGuid(building, skin)` repaints every building of that type the participant owns, immediately (live) — [SUSPECT (capture)] (live game observation) — src: Old docs/anno1800/CUSTOM-NPC.md:812-818
- AI construction picks skins by itself (pirate look without script) — [INFERRED] — src: Old docs/anno1800/CUSTOM-NPC.md:766-772
- `ActionExecuteScript` + `ScriptFileName` runs Lua; no log line for it or Lua errors — [PROVEN data; run NOT FOUND from log] — src: Old docs/anno1800/CUSTOM-NPC.md:722-723,771-772

## Participant data model (game data)
- Asset chain: 167 Profile_MASTER_Template_2ndParty (Template Profile_2ndParty, templates.xml line 21258); 168/169/170 Easy/Medium/Hard; 47 Bente (base 168), 85 Margaret (base 170); concrete rival has no Template, inherits via BaseAssetGUID; ProfileType dataset id 350 (4 values); ParticipantColors 16; Profile_2ndParty 17 blocks (BuyShares ConstructionAI Diplomacy Interaction KontorOwner Locked MetaBuffHandler MetaInfluence MilitaryAI Object ParticipantMessageObject ParticipantMessages Profile ProfileCounter Standard Text UniqueBuildingHandler) — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:44-71,663,703-707
- Profile fields declared in properties.xml MetaProfile; Bente block example; leaf counts per section; Medium 400 / Hard 440 ConstructionAI elements — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:75-125
- InitialRelation/Exceptions indexed against master 167's 13-entry list (0 Bente…12 Mercier); rivals use VectorElement/InheritedIndex + InheritanceMapV2 (Index = InheritedIndex); DiplomacyState values Peace, TradeRights, Alliance, War, CeaseFire, NonAttack — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:229-243
- DifficultySettings 2002450 AvailableSecondParties (Profile + Points 10/15/20; PointsNeeded Normal 130, Hard 260, Classic 999); DifficultySetup rosters 141148/141149/141150/142654 — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:360-374
- Text: text GUID = asset GUID; 57,469 assets with inline name all resolve; 13,535 differ (inline LocaText stale); LineID not the runtime key; no language fallback — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:391-399
- Shipped scripts: 32 .lua under data/dlc*/scenario*/ (camera sequences + ts.* starts), none creates participants; 4,341 .py bridge/benchmark scripts — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:431-436
- Building skins: 75 building types / 109 skin entries; 131 Skin assets, 48 with DLCDependency; every skin's SkinVariations count equals its building's variation count (23 skins); house tiers 1010343..1010347 variations 4/5/4/8/7 — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:751-755,827-838
- Quests: 550 Quest, 909 TriggerQuest, 316 QuestPool; 315 pools carry Groups/Quests/SubPools, only 1385 Paloma_DLC11_Reactions (DisabledByDefault) empty; 159 delivery quests deliver to starter object, 0 use HasStarterObject None; A7_QuestDeliveryObject default QuestGiver — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:412,609-614,686
- Mod PoC (mods/ASAI_CustomNPC_Test) results, Nightmare tuning tables, live tests — progress/mod content, not engine decoding; skipped except the engine facts above — [skipped: mod/progress] — src: Old docs/anno1800/CUSTOM-NPC.md:169-227,245-275,456-693,739-844

## Profile data blocks and consumers
- `ConstructionAI` → `CPropertyConstructionAI`, `CConstructionAI`; `MilitaryAI` → `CPropertyMilitaryAI`; `Diplomacy` → `CPropertyDiplomacy`; `BuyShares` → `CMetaPropertyBuyShares`; `ParticipantMessages` → message manager; `Profile` → profile reader `FUN_14233ca90` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:50-57
- Profile/property readers are the generic XML-property machinery; unknown field names silently dropped — [INFERRED] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:59

## Runtime call graph (addresses from engine-tree.tsv, decompiled ticks 14106f9c0, 14148e710)
- `CGameSessionManager::SpawnStartShips` 0x140891d70 → `CSessionParticipantManager::CreateParticipant` 0x1402655c0 → profile registry lookup 0x142042ab0 (call at 0x140265849) — [VERIFIED (old label)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:71-74, :250
- `CPropertyMilitaryAI::OnGameTick` 0x14106f9c0 calls UpdateStrengthLevel 0x141072ad0, UpdateFleet 0x14107b640, StartAttack 0x141077230, StartDefend 0x141079b20, StartEscort 0x14107a300, TryStartBombardement 0x141084a70 — [VERIFIED] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:77-80, :244
- Target providers: GetKontorTargets 0x14107c860, GetTradeShipTargets 0x14107c400, GetWarShipTargets 0x14107bee0, GetMilitaryTakeoverTargets 0x14107e920, GetAnyHarbourBuildingTargets 0x14107de40, GetDefenseBuildingTargets 0x14107d2b0; consume `MilitaryAI/Attack/AttackTargetPrio` (AITargetType, AttackCondition, skip probability, cap); scoring native — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:82-84, :98-101
- `CConstructionAI::GameSyncTick` 0x14148e710 → FinalizeAllPendingRequests 0x141495460 → CConstructionArea: CreateInitialKontor 0x140b0bc80, BuyShare 0x140b07b70, SellShare 0x140b06990, ReleaseShares 0x140b077a0, ChangeOwner 0x140b0e270; settle permission `CPropertyConstructionAI::GrantSettlePermission` 0x140d3dd40 — [VERIFIED] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:86-92, :245-249
- `CPropertyDiplomacy::ChangeStatistics` 0x140d40310; `CMetaPropertyBuyShares` SetCalcPrio text source 0x14512c490 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:94-95
- `TryFindFittingTarget` decides whether/how to attack (named, no address) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:183

## Global AI assets
- `GlobalConstructionAIBalancing` GUID 141032 holds `PlacementScoreTypes` (one `PlacementScore` per building category); `ConstructionAIFeature` GUID 140784; both per-game, placement scoring global — [VERIFIED (assets.xml)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:107-112
- AI uses production chains flagged `SecondPartyRelevant`, `IsConsideredByAI` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:191
- Diplomacy AI trigger list: 5 special + 2 reputation triggers (`DiplomacyAITrigger`, `DiplomacyAISpecialTrigger`) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:161, :258
- Quest assets 5,941 (`Quest`, `TriggerQuest`, `QuestPool`) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:162

## Which way the building AI turns a building: `BuildingRotationOffset` (read in the exe 2026-12-27)
- The files of Anno 1800 name a front for four buildings only, and only for the building AI: `GlobalConstructionAIBalancing` (GUID 141032,
  assets.xml line 748873) > `BuildingRotationOffset`: buildings 110935 and 114141 `_270` (the botanical gardens), 1010471 and 102283 `_180` (the
  museums). The default in `properties.xml` is `Building 0, Offset _0`; the element stands nowhere else in the files (the zoo has no entry) —
  [PROVEN (game data: `anno_research.exe both about BuildingRotationOffset`)]
- Reader `0x14225fb50` (the reader of `GlobalConstructionAIBalancing`; it takes `BuildingRotationOffset` and its `Item`s) keeps the list at +0xC0/+0xC8.
  `0x1418c7c70` (at `0x1418c81af..0x1418c828b`) looks a building up in it and writes the offset as quarter turns 0..3 into the byte +0xB4 of the
  building's record — [PROVEN]
- `0x141b90ce0` places the main building of a culture compound. It takes the angle from the middle of the block to the middle of the city
  (`0x14499a608`, brought into 0..2π by `0x144b9bb0c` with 6.28318548 at `0x14550dc44`) and makes a quarter of it: up to 0.785398185
  (`0x14550d7bc`) or above 5.49778748 (`0x14550dc20`) it is 2 (`0x141b90ee0`); above 2.3561945 (`0x14550daa0`) and up to 3.92699099
  (`0x14550dbd4`) it is 0 (`0x141b90f6f`); above 0.785398185 and up to 2.3561945 it is 3 (`0x141b90fb7`); above 3.92699099 and up to 5.49778748 it is 1
  (`0x141b91005`). Then `0x141b91077`: turn = (that quarter + byte [record+0xB4]) & 3, handed as the third value to `0x141a7ede0` at `0x141b9143d`; the
  quarter itself is kept in the compound at +0x378 (`0x141b91489`). The four angles of a turn: table `0x1451fa370` = 0, π/2, π, 3π/2 — [PROVEN]
- So the offset says which side of a model the AI turns to the city. That this side is what a person calls the front was checked on pictures of three of
  the four buildings (3 of 3) — [PROVEN for the rule; INFERRED that every such side is a front]
- Houses: `0x141a7a250` tries the turns 0 and 1 only. The player's own placing `0x140b29d40` begins with a random quarter (0..3, times 90°). Neither
  reads a front, and no other asset names one — [PROVEN]
- Viewer: `rust/app/src/front.rs` opens an object of Anno 1800 from before the side -x turned by its `BuildingRotationOffset`, which it reads from the
  game's assets at run time. For every building without an entry that side is the viewer's own choice, not a rule of the game — [CLOSE]

## Build-mode start direction and building pictures (job 41, read in installed Anno1800.exe 2026-12-27)

### With which direction the player's ghost begins
- The build-mode object is the 856-byte object with vtable `0x145106aa8` (CBuildModeObject family; slot 14 = `0x140b29d40`,
  slot 23 = `0x140b2b150`). `CBuildModeManager` (`0x1450ec050`, factory slots 54/55) creates type 0 in `0x140872c80`:
  856-byte alloc, ctor `0x140b281e0`, vtables `0x145106aa8`/`0x145106a98`, then `0x140872f5f E8 DC 6D 2B 00` calls
  `0x140b29d40(obj, guid)`; the manager's create call is `0x140872a1e FF 90 B8 01 00 00` (slot 55). The object's `+0x08`
  is the building asset GUID, **`+0x6C` is the direction in radians** (float, multiples of pi/2); `0x140b2e819`/`0x140b2c190`
  use `f[+0x6C]` for the placement footprint/check — [PROVEN]
- `0x140b29d40` (slot 14, `+0x70`) with `guid != 0` (`arg2`):
  - `0x140b2a017 C7 47 6C 00 00 00 00` writes 0 to `+0x6C` as a temporary base — [PROVEN].
    `0x140b29ff1` calls `0x1402667e0()` (simulation RNG, vector at `+0x40`); `0x140b29ffd` calls `0x141fa9710` (draw);
    `0x140b2a011 69 C1 9D 00 00 00` makes `q1 = (word >> 30) ∈ 0..3` and `q1 * 157` (`0x9D`); multiplying by
    `0.00999999978` (`0x14550d4bc`) gives `q1 * 1.57` rad ≈ 0/90/180/270 degrees — [PROVEN].
  - `0x140b2a025` gets the manager with `0x1408718e0`; `0x140874f90` tail-jumps to `0x14f401d30(manager, guid, &value)`:
    per-GUID table (sentinel `+0xD8`, count `+0xE0`, buckets `+0xE8`, mask `+0x100`) expires entries older than `0x2BF20`
    ms (180 s, `0x14f401dd7 add rax,2BF20h`), compares the low GUID dword at node `+0x10`, and on a hit writes node `+0x18`
    into `value` and returns 1 (`0x14f401f3c 8B 48 18`, `0x14f401f41 41 89 0E`); miss leaves `value = q1 * 157`, returns 0
    — [PROVEN].
  - If the table hit (and Building component from `0x14200b690` is non-null): `0x140b2a052..0x140b2a087` draws a second
    `q2 ∈ 0..3` and adds `q2 * 1.57079637 * i[Building + 0x6C] / 90` to `f[object+0x6C]` (`F3 0F 11 4F 6C` at `0x140b2a087`;
    the integer read is `movd xmm0,[rsi+6Ch]` + `cvtdq2ps` at `0x140b2a05a..5f`). Building `+0x6C` is the asset property
    **`BuildModeRandomRotation`** (integer degrees), read by `0x14207af50` at `0x14207bf8e` (call `0x140090840` with tag
    name `0x1452b2d40`) — [PROVEN]. Always (when `guid != 0`) adds `value * 0.01` rad
    (`0x140b2a08c..0x140b2a0a5`, `F3 0F 11 47 6C` at `0x140b2a0a5`): on a miss this is `q1 * 157 * 0.01` rad; on a hit the
    cached value is already `int(direction*100)` written by `0x140874f10` (`0x140874f7d 0F 11 41 18` stores at node `+0x18`;
    called from placement checks `0x140b2bf54` and ghost updates `0x140b2cc14`), so it is the remembered quarter — [PROVEN].
  - If `guid == 117653` (`0x1CB95`, asset `MultiCopyDummy`, MeshlessConstructable): `0x140b2a0aa 41 81 FE 95 CB 01 00`
    and `0x140b2a0b3 C7 47 6C 00 00 00 00` force direction 0 — [PROVEN].
  - Final normalisation and quantisation `0x140b2a1c7..0x140b2a240`: normalise `f[+0x6C]` to `[0, 2pi)` (`fmodf` `0x144b9bb0c`,
    `6.28318548` at `0x14550dc44`), add `pi/4` (`0x14550d7bc`), divide by `pi/2` (`0x14550d938`), `floorf` `0x144c0af48`,
    multiply by `pi/2`, normalise again, store `f[+0x6C]` (`0x140b2a240 F3 0F 11 47 6C`) — [PROVEN].
- **Result:** on first use of a building GUID (no table entry, or entry older than 180 s) `q1` is a uniform random quarter
  `0..3`: the ghost starts in a **random cardinal direction**, not 0 and not a front. Later picks of the same GUID within
  180 s replace `q1` with the remembered direction (written back every update at `0x140b2bf54`/`0x140b2cc14`), then add
  `q2 * 90 deg * BuildModeRandomRotation/90` when the property exists: `0` keeps the remembered direction, `90` gives any
  of the four quarters, `180` gives 0/180 relative to it. `BuildModeRandomRotation` exists in `assets.xml`: 90 (428 assets),
  180 (328), 0 (1), e.g. `residence_tier01` 1010343 = 90, `agriculture_01` 1010262 = 180; templates `AdditionalModule`/
  `Busstop`/`Farmfield` = 180; default/reset function `0x14207acb0` (branch when `0x14207c990` returns null) has qword
  store `0x14207aebb` clearing `+0x6C..+0x73` (not inside reader `0x14207af50`) — [PROVEN code/data; INFERRED that
  untagged root assets keep 0].
- **confirmed 2026-12-29** (read again in `0x140b29d40` and `0x14f401d30`): direction = r * 1.57 rad without an entry (r = 0..3 by chance); with one
  that is at most 180 s old (`0x14f401dd7 48 05 20 BF 02 00`, in ms): remembered + r2 * 90 deg * `BuildModeRandomRotation` / 90, r2 = 0..3 by chance;
  then to the nearest quarter. Turning by the player writes the entry too (`0x14f4e822a`), so the 180 s begin anew. Ours:
  `rust/app/src/desk/town.rs`, "Build on one ground": how a building begins to hang on the mouse. The branch for coast and water is left out there.
- **`BuildModeStartDirectionOffset`** (Building `+0x128`, reader `0x14207af50` at `0x14207c24e` with name `0x1452b3318`;
  shipped values `GG_Graveyard_Cobblestone_01` 6871 = 360, `Dockland_Module_Pier` 601460 = 90, dockland storage/repair =
  -90) is read in `0x140b29d40` only in branch `0x140b2a0ba..0x140b2a1c2`: requires non-null `0x140231cb0()`,
  non-null `0x1400ea2a0()`, a Building component whose `TerrainType` `+0x34` is 1..3 (dataset `BuildingTerrainType`
  id 257: 1 Water_Including_Coast, 2 Coast, 3 Water_Excluding_Coast; 0 Terrain), and an entity found at the water/world
  point (`0x140afe650`, `0x1408b22c0 -> 0x14f419350`, `0x14088a570`, component lookup 379 at `0x140b2a18c`,
  `0x14f5e2d90` writing byte `+0xC`). If `byte +0xC != 0`, `0x140b2a1a8 66 0F 6E 86 28 01 00 00` loads `+0x128`, scales by
  `pi/2 / 90`, adds stack value `s_60` (from `[0x140231cb0()+0x58]`), and `0x140b2a1c2` overwrites `+0x6C`; this
  overwrites the random quarter for water/coast buildings. The meaning of component 379's byte `+0xC` and `s_60` is
  [OPEN]; the branch and inputs are [PROVEN].
- Other writers of `+0x6C` on this class (storers): vtable slot 23 `0x140b2b150` (`F3 0F 11 49 6C`, `f[+0x6C]=xmm1`,
  `i[+0xA4]=arg3`), which `0x140872930` calls at `0x140872bb4 FF 90 B8 00 00 00` when manager byte `+0x80` is set,
  applying queued `f[+0x78]`/`i[+0x7C]` (set after multi-place/area completion at `0x140282600`/`0x1402833f5`);
  `0x140b34670` (`f[+0x6C]=arg7`, called from vt slots 1/5 and script `0x141604a90`); per-frame multi-place rotation in
  `0x140b2c650` (`0x140b2caf3..0x140b2cbfc`, adds a hash quarter × `BuildModeRandomRotation/90`); `0x140b2d460`;
  `0x140b33930`; `0x140b2a630` (copies entity direction); reset `0x140b2b3d0` (zeroing store `0x140b2b46c`) — [PROVEN
  addresses/functions; exact R-key handler [OPEN]; input-action lead `BuildModeRotateActionPress` `0x145079240` hash
  `0x521C9CAE -> action id 0x16` **[Job 171, WRONG 2026-12-29: hash 0x521C9CAE belongs to BuildModeSecondaryActionRelease (name 0x1450792a0, hash stored 0x14425ba2f), ordinal 22; BuildModeRotateActionPress name 0x145079240 has hash 0x51C38609 -> ordinal 23; see ANNO1800-OBJECT-STATE-MAP.md "Job 171".]** at `0x14247b01a`/`0x14247b020` is not decoded].

### Build-menu picture and statistics picture: where the camera looks from
- **No camera in Anno 1800 renders a building for the build-menu picture or the statistics screen — [NOT FOUND in exe /
  NOT PRESENT in building assets].** Building pictures are shipped static images:
  - `0x1420e1870` reads `IconFilename` (`0x1452b2b20`) into `+0x20`; e.g. grain farm 1010262 (`assets.xml:485565`)
    `data/ui/2kimages/main/3dicons/icon_cereals_2.png` -> shipped `.../icon_cereals_2_0.dds` (22,020 B, `data2.rda`;
    `_1.._3` in `data19.rda`/`data2.rda`); `residence_tier02` 1010344 (`assets.xml:484014`)
    `data/ui/2kimages/main/3dicons/icon_resident.png` -> `.../icon_resident_0.dds` (22,020 B) — [PROVEN data].
  - `Constructable.ConstructionMenuIcon` reader `0x14217e390` at `0x14217e649` writes `+0x18`; `residence_tier02` 1010344
    has `ConstructionMenuIcon 15000001` (PopulationLevel7, "Moderate Population 2", `assets.xml:667188`; its `IconFilename`
    at line 667190 is `data/ui/2kimages/main/3dicons/resident/icon_resident_worker.png`; shipped `..._0.dds` in
    `data13.rda`) — [PROVEN data]. Statistics UI class `rdui::CStatisticsProductionBuildingsBtn` (`0x1431b81d0` builder,
    UI registration `0x1431b7380`) carries string properties `SessionIcon`, `BuildingName`, `IncidentIcon`, `WorkforceIcon`,
    `ProductivityPercentage` etc., no camera or model field — [PROVEN UI properties].
  - The only live picture-camera resource found is for **character Portrait assets, not buildings**:
    `PortraitCameraAmbientConfig` reader `0x1423343f0` reads `AmbientName` and `CamFile` (`CamFile -> [rdi+8]`); **[Job 293, confirmed/refined 2026-12-31: `0x1423343f0` is the defaults/template reader (reads default item into 0x1423342f0; also VideoPresentation/Idle/Talk sequences); `0x142334c70` is the full Portrait asset reader (Idle/Talk sequences, PortraitName/Color, 2 VideoPresentation entries +0x30, 36 PortraitCameraAmbientConfig entries +0x50 stride 24, IsFemale +0x3b0; not "IdleSequences only")]**
    `0x142334c70` reads `IdleSequences` (only class via `0x14008c250`/`0x14008b280`). 44 `<PortraitCameraAmbientConfig>`
    elements in main `assets.xml` (88 open/close tag lines) are all inside `<Template>Portrait</Template>` assets. 84
    `data/config/portraitcam/*.portraitcam*` files (132 B each; **[Job 293, 2026-12-31: 84 files count confirmed, sizes NOT all 132 B: some 224 B e.g. yaosca.portraitcamright]** real shipped names include `default.portraitcamleft`/
    `default.portraitcamright`; `default.portraitcam` appears only as a default path string in `properties.xml:11088`; **[WRONG, 2026-12-31 Job 293: `data/config/portraitcam/default.portraitcam` is shipped (data16.rda, 132 B)]**
    tags `ViewDescription`, `Direction`, `Up`, `From`, `At`, `FoV`); loader `0x144227240` calls parser `0x141e01fe0`
    (reads `FoV` default `0.790000021` near `0x145202b48`, `From`, `At`, `Up`, `Direction`, `ViewDescription`
    `0x145202b38`) — [PROVEN data/exe; no building asset names a portraitcam].
  - `IconRotation` (string `0x145354e50`) is a 2D UI icon property, not a camera (Lua registration `0x14292b3a0`, setter
    class `0x143eb9ae0`, `rdui::CProgressBar_IconObject` registration `0x143fda850`) — [PROVEN]. `Portrait3D`
    (`0x145345580`) is a Bool property on UI classes `rdui::CActiveTradeObject` (`0x143bc75b0`; its pointer property
    registration `0x142db2410`) and `rdui::CActiveTradeObjectConsole` (`0x142db4930`; class function `0x143bc80e0`),
    unrelated to building icons — [PROVEN registration; its scene not followed]. Old capture lead "3D icons stencil 0x88"
    (`ANNO1800-FRAME-PASS-MAP.md:325`) is a capture observation only and not tied to building icons here — [SUSPECT
    capture, OPEN].
- **Viewer impact:** `rust/app/src/front.rs` cannot derive a build-menu front for general Anno 1800 buildings: the
  player's ghost starts at a random quarter, and the only asset-driven turns are `BuildModeRandomRotation`,
  `BuildModeStartDirectionOffset` (water/coast branch) and the AI-only `BuildingRotationOffset` for four culture
  buildings; no build-menu or statistics camera direction exists to copy.

### Checked by the renderer chat, 2026-12-27 (installed Anno1800.exe, `code` of each address)
- **HOLDS: a newly picked building begins at a random quarter.** `0x140b29ffd E8 0E F7 47 01` draws, `0x140b2a009 48 C1 E1 02` and `0x140b2a00d 48 C1 E9 20`
  keep the two highest bits (0..3), `0x140b2a011 69 C1 9D 00 00 00` times 157, `0x140b2a017 C7 47 6C 00 00 00 00` sets +0x6C to 0, `0x140b2a098 F3 0F 59 05`
  times 0.01 (`0x14550d4bc`), `0x140b2a0a5 F3 0F 11 47 6C` writes the sum. It happens for every building, with or without `BuildModeRandomRotation`.
- **HOLDS: the memory of 180 s, one direction for each building GUID.** `0x14f401dd7 48 05 20 BF 02 00`, `0x14f401efc 3B 68 10` compares the GUID,
  `0x14f401f3c 8B 48 18` and `0x14f401f41 41 89 0E` hand the direction over; `0x140874f7d 0F 11 41 18` stores it, called with `int(direction * 100)`.
- **HOLDS: `BuildModeRandomRotation`** (Building +0x6C, `0x14207bf7f 4D 8D 44 24 6C`) counts only when the memory knows the building (`0x140b2a03f 74 4B`): then
  another draw of 0..3 times pi/2 times its value / 90 is added (`0x140b2a075` to `0x140b2a087`). Values shipped: 90 (428), 180 (328), 0 (1).
- **HOLDS: only `TerrainType` 1 to 3 is turned to the coast** (`0x140b2a0d4 0F B7 4E 34`, `dec cx`, `0x140b2a0db 66 83 F9 02`), with `BuildModeStartDirectionOffset`
  (`0x140b2a1a8 66 0F 6E 86 28 01 00 00`), which 5 assets have. Then `0x140b2a1c2` replaces the random quarter.
- **HOLDS as far as looked: no camera for building pictures.** Every asset that `about CamFile` shows is a Portrait. No text with Thumbnail, Icon3D, IconCamera,
  RenderTexture or BuildingPreview is in the exe. That is no proof that none exists: the classes of the statistics screen were NOT CHECKED.
- NOT CHECKED: component 379 of the water branch, the other writers of +0x6C, the key for turning.

## Scripting
- Lua 5.3 embedded: string `"Lua 5.3"` 0x1454aa9a0; `rdgs::CScriptEngineLUA::RunScriptFile` 0x145182030; also RequireScriptFile, RunScript, ScriptGame/ScriptGameSession/ScriptNet/ScriptUI — [VERIFIED] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:166-168
- `ActionExecuteScript` quest action has `ScriptFileName` (e.g. data/dlc11/scenario03/sessions/maps/scenario_03_colony_01/scenario_03_start.lua); 32 shipped scripts — [VERIFIED (data)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:169-170, :213
- Python 3.5 bridge: `scriptengine.ScriptEngine` (get_data/set_data/isFileExisting/debugOutput), `Console.startScript` (`Anno6` module); `PyInit_scriptengine` body 0x1415f0f50; `open_console` string 0x144ff07e8; DebugInfoServer port 1800 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:171-172, :233, :253-254
- Mod loader Lua Init/Load/Tick hooks are 117-only, absent in 1800 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:172-174

## Experiments (mod data, not engine)
- Mod profile 2001000004 / 2001000001 loaded by official loader (mod-loader.log 2026-11-15, 0 errors); quest building needs `.cfg` + `.ifo` + `.bfg` siblings, with only `.cfg` it never loads — [EXPERIMENTAL] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:142-145, :228-231
- Lua/Python scripting, live combat doctrine: not run — [NOT FOUND (not run)] — src: Old docs/anno1800/AI-PIPELINE-AND-LIMITS.md:232-233
