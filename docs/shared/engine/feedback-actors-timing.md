# Feedback actors: timing, movement and placement (Anno 1800 + Anno 117)

Status: research complete for the 1800 runtime and for both games' data and element readers. The installed 117
build now has its tick/loop-start/event runtime and element factory/readers decoded (§12); its spawner/placer
functions are still not located; see §10. Every claim is tagged **PROVEN**, **INFERRED** or **UNKNOWN**.
The evidence column cites the executable function, the shipped-data query, or the reference file. Measured
2026-12-12 against the installed games (Anno 1800, Anno 117: Pax Romana) through the project's own archive index
(`%LOCALAPPDATA%\anno-rda-extract\browser-cache`, `core.Reader`/`core.entry_bytes`) and `app/fc_codec.read_fc`.

The single most important correction to the current viewer model: **an actor's loop is a compiled path with a
duration, not a still frame.** Each element contributes a timed segment (walk/turn/wait/play-sequence) or an event
(show/hide, scale, barrier, sequence start) at a cursor in milliseconds; Loop0 is an intro run once, Loop1 repeats,
Loop2 is an outro run once (§4). The second correction: when a DefaultState name is not a dummy, the engine falls
back to a **spline** in the `.fc` `SplineData` (156 names in 1800, 49 in 117), not to an `.ifo` dummy — the `.ifo`
fallback exists in the shared name map but resolves **zero** shipped names (§6).

---

## Contents

- [0. Evidence index (function addresses)](#0-evidence-index-function-addresses)
- [1. Census (measured on every shipped `.fc`)](#1-census-measured-on-every-shipped-fc)
- [2. The `.fc` data model (PROVEN from the readers + shipped data)](#2-the-fc-data-model-proven-from-the-readers--shipped-data)
- [3. Element types](#3-element-types)
- [4. The loop / timeline model](#4-the-loop--timeline-model)
- [5. Movement and rotation](#5-movement-and-rotation)
- [6. Name resolution and the fallback chain](#6-name-resolution-and-the-fallback-chain)
- [7. Asset-group actors and configs without a `GuidVariationList`](#7-asset-group-actors-and-configs-without-a-guidvariationlist)
- [8. Anno 1800 vs Anno 117](#8-anno-1800-vs-anno-117)
- [9. Implementation recommendation](#9-implementation-recommendation)
- [10. Open questions](#10-open-questions)
- [Appendix: how the census was taken](#appendix-how-the-census-was-taken)
- [11. Viewer port, phase 2 (2026-12-12): what the app now plays](#11-viewer-port-phase-2-2026-12-12-what-the-app-now-plays)
- [12. Installed Anno 117 build (390,386,168 B): feedback runtime and readers decoded (2026-12-19)](#12-installed-anno-117-build-390386168-b-feedback-runtime-and-readers-decoded-2026-12-19)
- [13. Viewer port, phase 3 (2026-12-21): Anno 1800 plays the decoded rules](#13-viewer-port-phase-3-2026-12-21-anno-1800-plays-the-decoded-rules)
- [14. Anno 117: the height of a dummy (2026-12-21)](#14-anno-117-the-height-of-a-dummy-2026-12-21)
- [15. Anno 1800: the height of a dummy (2026-12-22)](#15-anno-1800-the-height-of-a-dummy-2026-12-22)
- [16. Random numbers (2026-12-22)](#16-random-numbers-2026-12-22)
- [Anno 117 `.fc` files read three ways (2026-12-24)](#anno-117-fc-files-read-three-ways-2026-12-24)
- [17. The building's own script, night, hidden actors, placement flags, thinning (2026-12-25)](#17-the-buildings-own-script-night-hidden-actors-placement-flags-thinning-2026-12-25)
- [18. Anno 1800 job 2: host UTN/UUC, track, queue, loop repeat and the two-minute question (2026-12-27)](#18-anno-1800-job-2-host-utnuuc-track-queue-loop-repeat-and-the-two-minute-question-2026-12-27)

## 0. Evidence index (function addresses)

### Anno 1800 (`Anno1800.exe`)

| What | Address | Notes |
| --- | --- | --- |
| `.fc` path rule | `0x140ca8960` | lowercased object path, `.cfg`/`.prp` → `.fc`, same with `.ifo` (engine map) |
| `.fc` root reader | `0x140cab680` | `DummyRoot` → object info +0x2c8, `SplineData` → +0x330, `FeedbackDefinition` → +0x340 |
| `FeedbackConfigs` reader | `0x14402d200` | AssetVariationList, MainObject, FeedbackLoops +0x38, SequenceDefinitions +0x48, ActorCount +0xa8, MaxActorCount +0xac, CreateChance +0xb0, RenderFlags +0xb4, flags +0xb8, MultiplyActorByDummyCount +0x88, BoneLink +0x68, GlobalUnitDefinition +0x60 |
| `SequenceDefinitions` reader | `0x144037980` | definition object holds `Loop0/1/2` pointers at +8/+0x10/+0x18 |
| loop reader | `0x14402cbb0` | calls `0x14402d050` for `DefaultState` at loop+0x10, `0x1440378e0` for `ElementContainer` at loop+0x60 |
| `DefaultState` reader | `0x14402d050` | DummyName +0, DummyId +0x20, SequenceID +0x24, ForceSequenceRestart +0x28, Visible +0x29, FadeVisibility +0x2a, ResetToDefaultEveryLoop +0x2b, StartDummyGroup +0x30 |
| `FeedbackLoops` lookup | `0x14402d800` | map key = FeedbackSequenceType, value = definition index; returns `definition+8+loop*8`, loop ≤ 2 only |
| element deserializer | `0x144038290` | reads `elementType`, calls factory, then the element's virtual slot 4 |
| element factory | `0x14402b070` | switch `elementType` 0..0xf; one C++ class per type (see §3) |
| spawner | `0x140ed4ab0` | CreateChance roll, actor count, per-config actor list |
| actor create / variant pick | `0x140ed45f0` | random `GuidVariationList` entry unless a forced variation |
| track (actor) tick | `0x144033e10` `rdlf::CFeedbackTrack::TickFeedback` | queue, loop start/end, repetition, way-step playback |
| loop start | `0x144032940` | applies DefaultState, compiles the loop, sets duration |
| DefaultState applier | `0x140ed52a0` (`UTN::vfunc6`) | placement, visibility/fade, sequence start |
| dummy name lookup | `0x140ed69a0` (`UTN::vfunc1`; `0x140ed6140` is the sibling class `UUC`) → `sub_140cac880` | .fc and .ifo dummies share the name-group map at object info +0x270 |
| random dummy of a group | `0x140ed62e0` | `DummyGroup` blob path (unused in 1800 data) |
| spline-by-name fallback | `0x140ed65c0` (`UTN::vfunc3`) → `sub_140cadd30` | reads the map at object info +0x330 = `.fc` `SplineData` |
| element container compile | `0x14402dfa0` `CreateWayStepList` | iterates elements (virtual slot 1), accumulates way steps and duration |
| event insert | `0x144032be0` | inserts `{int64 time, event*}` into the state's sorted event vector (+0x38) |
| event dispatch / state reset | `0x144032cc0` | queues events into the engine command lists, resets cursor/event state |
| loop-progression state machine | `0x144033c00` | decides the next loop index from the current loop and the queued request |
| request flush | `0x144035150` | pushes a pending sequence request into the track queue |
| random: percent / int range / float | `0x140cdaa00` / `0x14402b6e0` / `0x141e20bb0` | one Mersenne Twister per feedback manager, seeded from `time()` (constructor `0x14402abf0`); see §16 |

### Anno 117 (`Anno117.exe`)

> The addresses in this table were collected from an older Anno 117 build. The installed build
> (`390,386,168 B`, SHA-256 `4FCB96B3…`) shifted several functions; verified installed addresses for the
> feedback runtime, element factory, readers and compile/event code are in §12.

| What | Address | Notes |
| --- | --- | --- |
| `.fc` root reader | `sub_14f1d83c0` | reads `DummyRoot` / `FeedbackDefinition` (found by string; the 117 file-type map only knew the `.fc` referencer `sub_14072b470`) |
| `FeedbackConfigs` reader | `0x151ed4fe0` | per config calls `0x14456a6f0` |
| config reader | `sub_14456a6f0` | **same field set as 1800**; reads AssetVariationList, MainObject, FeedbackLoops, SequenceDefinitions, GlobalUnitDefinition, IgnoreRootObjectXZRotation, IsAlwaysVisibleActor, ApplyScaleToMovementSpeed, ActorCount, MaxActorCount, CreateChance, BoneLink, RenderFlags, MultiplyActorByDummyCount, IgnoreForceActorVariation, IgnoreDistanceScale; ends with `MaxActorCount = max(ActorCount, MaxActorCount)` |
| loop reader | `sub_151e943b0` | `DefaultState` at loop+0x10, `ElementContainer` at loop+0x28 |
| `DefaultState` reader | `sub_151e99680` | DummyName +0, SequenceID +0x10, ForceSequenceRestart +0x14, Visible +0x15, FadeVisibility +0x16, ResetToDefaultEveryLoop +0x17, StartDummyGroup; **DummyId is not read** |
| `GuidVariationList` payload reader | `sub_151e8c0b0` | called from the config reader |
| type 0 walk reader | `sub_14456c2a0` (+ base `sub_14456daf0`) | StartDummy/TargetDummy/WalkFromCurrentPosition/UseTargetDummyDirection/DummyGroup; base WalkSequence/SpeedFactorF |
| type 1 play-sequence reader | `sub_151eaa240` | m_IdleSequenceID, Min/MaxPlayCount, Min/MaxPlayTime, ResetStartTime |
| type 2 wait reader | `sub_151eb7d00` | MinTime, MaxTime |
| type 3 branch reader | `sub_151ea4d20` | BranchList |
| type 6 show reader | `sub_151ebbb10` | ShowObject, **WaitForFading** (117-only field), FadingMode, TimeOffset |
| type 9 scale reader | `sub_151eb20e0` | m_MinScaleFactor, m_MaxScaleFactor |
| type 10 turn reader | `sub_151eb89d0` | TurnAngleF, TurnSequence, TurnToDummy, TurnToDummyId |
| type 11 random-walk reader | `sub_14456d100` | CenterDummy, RandomRadiusF, WalkSequence, WalkFromCurrentPosition, UseTargetDirection, SpeedFactor, TargetDirectionF |
| type 12 sequence-list reader | `sub_151eabae0` | **SequenceEventID** (117-only), m_SequenceIds, Min/MaxPlayCount, Min/MaxPlayTime |
| type 13 wander reader | `sub_14456ffc0` | CenterDummy, RandomRadiusF, WalkSequence, UseRandomDirection, RotationY (class exists; unused in 117 data) |
| spline-stops reader | `sub_14456edc0` | SplineName, WalkSequence, MoveToSplineStart, FollowBackwards, SpeedFactor, SequenceEventID, SequenceIds, StopIndices, RandomStops (the 117 element-type id for this class was not confirmed; unused in 117 data) |
| asset-group file | `data/config/game/feedbackconfigdata.xml` = `<AssetGroups></AssetGroups>` (empty) | `data/base/config/game/feedbackconfigdata.xml` = `<AssetGroups></AssetGroups>` (empty); the 117 exe does not contain the string `FeedbackConfigData` (string search), so how 117 loads it is UNKNOWN |

---

## 1. Census (measured on every shipped `.fc`)

| item | Anno 1800 | Anno 117 |
| --- | ---: | ---: |
| `.fc` entries in the archive index | 2,017 | 1,292 |
| parsed as XML | 2,016 | 1,292 |
| malformed | 1 (`data/dlc12/.../dam_construction_state_01.fc`) | 0 |
| `DummyRoot` dummies | 50,430 | 55,444 |
| dummies with `RotationY` | 50,430 (100 %) | 55,444 (100 %) |
| distinct top-level dummy-group names / nested groups | 400+ (census cap) / 1 | 400+ (census cap) / 2 |
| `FeedbackConfigs` (counted again 2026-12-25) | 7,949 | 8,934 |
| configs with a non-empty `GuidVariationList` | 7,526 | 8,929 |
| `GuidVariationList` pairs | 38,586 | 18,936 |
| configs without `GuidVariationList` | 423 | 5 |
| … of those `MainObject=1` | **423 (all)** | **5 (all)** |
| `SequenceDefinitions` entries | 8,989 | 8,973 |
| loops (loop objects present, any of `Loop0/1/2`) | 19,586 | 24,430 |
| elements | 78,482 | 116,311 |
| actors the current plan rule places (Work else Default) | 15,228 | 16,482 |
| actors at a resolved dummy | 14,646 | 16,369 |
| actors whose shown loop contains a walk | 2,332 | 2,447 |
| actors whose shown loop contains a play-sequence | 14,840 | 14,604 |
| actors with neither walk nor play in the shown loop | 75 | 1,461 |
| `.fc` files with at least one walk anywhere | 760 | 651 |
| DefaultState names (all loops, all actor indices) resolving to a spline | 156 | 49 |
| DefaultState names resolving to an `.ifo` dummy | **0** | **0** |
| DefaultState names resolving to nothing (object origin) | 438 | 21 |

Definitions by loop shape (`0`,`1`,`2` = present, `-` = absent):

| shape | 1800 | 117 |
| --- | ---: | ---: |
| `01-` (intro + main loop) | 4,362 | 2,226 |
| `012` (intro + main + outro) | 3,116 | 6,615 |
| `-1-` (main loop only) | 1,107 | 131 |
| `0--` (single run-once loop) | 401 | 0 |
| `0-2` | 3 | 0 |
| `-12` | 0 | 1 |

`FeedbackLoops` map keys (FeedbackSequenceType → definition index), configs:

| keys | 1800 | 117 |
| --- | ---: | ---: |
| `0>0` (Default) | 3,756 | 5,237 |
| `1>0` (Work) | 2,435 | 2,915 |
| `0>0,1>1` | 902 | 20 |
| `0>0,1>0` | 629 | 713 |
| `0>1,1>0` | 103 | 19 |
| empty map | 19 | 0 |
| other (incl. type 2 LowProductivity, 3 Cheer, 4 Boosted, 5 Riot, 6-8 RiotSpecial) | 92 | 30 |

Element types (occurrences):

| id | 1800 | 117 |
| ---: | ---: | ---: |
| 0 | 25,040 | 49,941 |
| 1 | 17,575 | 22,614 |
| 2 | 1,131 | 826 |
| 3 | 3,432 | 5,116 |
| 4 | 418 | 288 |
| 6 | 11,371 | 16,945 |
| 7 | 493 | 1,145 |
| 8 | 2 | 0 |
| 9 | 7,628 | 218 |
| 10 | 682 | 9 |
| 11 | 605 | 394 |
| 12 | 10,041 | 18,815 |
| 13 | 36 | 0 |
| 15 | 28 | 0 |
| 5, 14 | 0 | 0 |
| total | 78,482 | 116,311 |

Element mix per loop index (1800 / 117 counts, from the same census):

| type | Loop0 1800 | Loop1 1800 | Loop2 1800 | Loop0 117 | Loop1 117 | Loop2 117 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 walk | 400 | 23,164 | 413 | 18 | 46,166 | 22 |
| 1 play seq | 2,824 | 5,796 | 3,026 | 3,099 | 9,467 | 3,310 |
| 2 wait | 312 | 809 | 0 | 13 | 808 | 0 |
| 3 branch | 2,969 | 454 | 0 | 2,955 | 1,971 | 0 |
| 4 spline | 2 | 416 | 0 | 1 | 287 | 0 |
| 6 show | 2,979 | 2,077 | 3,070 | 5,132 | 2,495 | 6,494 |
| 7 barrier | 120 | 305 | 66 | 0 | 1,120 | 0 |
| 8 lock dir | 0 | 2 | 0 | 0 | 0 | 0 |
| 9 scale | 7,624 | 3 | 0 | 203 | 0 | 2 |
| 10 turn | 5 | 510 | 2 | 0 | 9 | 0 |
| 11 rand walk | 4 | 559 | 0 | 12 | 357 | 0 |
| 12 seq list | 107 | 9,119 | 144 | 3,019 | 7,318 | 3,226 |
| 13 wander | 30 | 0 | 0 | 0 | 0 | 0 |
| 15 spline stops | 0 | 28 | 0 | 0 | 0 | 0 |

Reading: Loop0 is setup (show/hide, scale, branch, idle), Loop1 is the visible main loop (walks, idles, turns),
Loop2 is teardown (show/hide, idle) — consistent with the engine's loop progression (§4.7).

### Value ranges (both games unless noted; from the element census)

| field | values seen |
| --- | --- |
| `ActorCount` / `MaxActorCount` | 0..12 (1800), 1..7 (117); engine clamps `MaxActorCount = max(ActorCount, MaxActorCount)` |
| `CreateChance` | 0..100; absent in 78 (1800) / 10 (117) configs |
| `MultiplyActorByDummyCount` | non-empty in 4,341 (1800) and 5,219 (117) configs, e.g. `sweeper`, `talking_group_01` |
| DefaultState `SequenceID` | 1800: `-1` ×9,154, `1000` ×9,245, `0` ×8, others 1000..6000; 117: `0` ×22,556, `-1` ×81, else 117 sequence ids (`100691457` ×730, …) |
| DefaultState `Visible` / `FadeVisibility` / `ForceSequenceRestart` / `ResetToDefaultEveryLoop` | 0/1 |
| `StartDummyGroup` present | 10,408 (1800) / 14,962 (117) loops; a matching `<group>_0` dummy exists in 9,010 / 13,348 |
| `DummyName` non-empty | 7,432 / 9,390 loops |
| `WalkSequence` (walk elements) | 1800 1000..6001; 117 1000..201,403,905 (117 sequence ids) |
| `SpeedFactorF` / `SpeedFactor` | 0 .. 50; 117 0 .. (0.05..5 typical) — dimensionless multiplier |
| `m_IdleSequenceID` | -1/0 = none, else a CFG sequence id |
| `m_SequenceIds` | lists of 1..8 sequence ids |
| `MinPlayTime` / `MaxPlayTime` | 0..1,800,000 (1800), 0..140,000 (117) — milliseconds |
| `MinPlayCount` / `MaxPlayCount` | 0..45 (1800), 0..30 (117) |
| `MinTime` / `MaxTime` (wait) | 0..1,200,000 ms (1800), 0..(small) (117) |
| `TurnAngleF` | -180..180 (1800); engine adds it to the yaw as radians (see §5.6) |
| `m_MinScaleFactor` / `m_MaxScaleFactor` | 0.15..2.7; mostly equal (e.g. 0.5/0.5) |
| `TimeOffset` (show/barrier) | -300..300 (barrier), 0..300 (show) — ms |
| `FadingMode` | 0, 1, 2 |
| `ShowObject` | 0/1 |
| `BranchList pair1` (percent) | 0..100; 100 = 4,488 (1800) / 6,157 (117) branches |
| `BarrierId` | 0..4 |
| `LockDirection` | 1 (2 elements in 1800) |
| `SequenceEventID` (117 only) | 124..151 |

`ValidSequenceIDs` (a `.fc`-level list under `FeedbackDefinition`) is present in 1,644 1800 files with values
`0` (1,532), `1` (715), `2` (11), `4` (5), `3` (5), `5` (1), and in 1,213 117 files with `0` (976), `1` (349),
`5` (6), `3` (1). Meaning: the FeedbackSequenceTypes this object supports — **INFERRED** from the name and from
the `FeedbackLoops` key distribution.

---

## 2. The `.fc` data model (PROVEN from the readers + shipped data)

```
DummyRoot
  Name, Id, Groups[i]{ Name, Id, Groups[], Dummies[i] }, Dummies[i]
    dummy: Name, Position{x,y,z}, Orientation{w,x,y,z}, Extents{x,y,z},
           RotationY (radians), Id, HeightAdaptationMode, Transformer?
SplineData: map <k>name</k> -> <v>{ Name, SegmentLength, ControlPoints[i]{x,y,z} }
FeedbackDefinition
  ValidSequenceIDs: int list
  FeedbackConfigs[i]
    Description, AssetVariationList{ GuidVariationList(int32 GUID, int32 variation pairs),
      AssetGroupNames[] }, MainObject, FeedbackLoops{ <k>type</k><v>definitionIndex</v> },
    SequenceDefinitions[i]{ Loop0, Loop1, Loop2 }
      LoopN: DefaultState{ DummyName, DummyId, SequenceID, ForceSequenceRestart, Visible,
                           FadeVisibility, ResetToDefaultEveryLoop, StartDummyGroup }
             ElementContainer{ Elements[i]{ elementType, <fields>, BranchList? } }
    ActorCount, MaxActorCount, CreateChance, MultiplyActorByDummyCount, BoneLink,
    RenderFlags, IgnoreRootObjectXZRotation, IsAlwaysVisibleActor,
    ApplyScaleToMovementSpeed, IgnoreForceActorVariation, IgnoreDistanceScale,
    GlobalUnitDefinition
```

- The config-level `Description` exists in **every** config (7,936 / 8,934); 23 distinct values in 1800
  (`walking sheep`, `standing cattle`, `Foreman`, `shovelers`, …) and only the empty string in 117. It is a
  human label; the engine reader was not traced for it. Useful for debug output. **INFERRED** (label only).
- `DummyId` exists in every loop in both games but 1800's applier never uses it (the engine map: "`DummyId` is read
  but no runtime consumer was found"); 117's `DefaultState` reader does not read it at all. **PROVEN** (readers).
- All 50,430 / 55,444 shipped dummies carry `RotationY`; the `Direction`-derived yaw fallback in the dummy reader
  (`0x14402c664`) never triggers. **PROVEN** (data).

---

## 3. Element types

Element ids are the `.fc` `elementType`; the class names are the engine's RTTI codes (BRD…). The reader is the
element's virtual slot 4; the timing behaviour is its virtual slot 1 (way steps) / slot 2 (events), both decompiled.
Status refers to the *meaning*; the fields themselves are PROVEN from the readers.

| id | class | 1800 | 117 | fields read by the engine (in read order) | meaning | status |
| ---: | --- | ---: | ---: | --- | --- | --- |
| 0 | BRDD | 25,040 | 49,941 | `WalkSequence`, `SpeedFactorF`/`SpeedFactor`, `StartDummyId`, `TargetDummyId`, `StartDummy`, `TargetDummy`, `WalkFromCurrentPosition`, `UseTargetDummyDirection`, `DummyGroup` | walk to a dummy, playing `WalkSequence` | **PROVEN** (reader `0x14402e790` + `0x14402fb50`, walk resolver `0x14402eb70`) |
| 1 | BRDI | 17,575 | 22,614 | `m_IdleSequenceID`, `MinPlayCount`, `MinPlayTime`, `MaxPlayCount`, `MaxPlayTime`, `ResetStartTime` | play one sequence for N ms or N plays | **PROVEN** (reader `0x14402f6c0`, compile `0x14402f570`); the play-count randomiser is partly decompiled |
| 2 | BRDJ | 1,131 | 826 | `MinTime`, `MaxTime` | stand still for a random time | **PROVEN** (reader `0x15889e040`, compile `0x144031b90`) |
| 3 | BRDG | 3,432 | 5,116 | `BranchList[i]{ pair1 (percent), pair2{Elements} }` | random branch: take the first branch whose percent > rng(100) | **PROVEN** (reader `0x14402dd50`, compile `0x14402dca0`) |
| 4 | BRDH | 418 | 288 | base walk fields + `SplineName`, `MoveToSplineStart`, `FollowBackwards`, `Id` | walk along a named spline | **PROVEN** fields (`0x15889c210`), movement **INFERRED** (same walk compiler as type 0) |
| 5 | BRDZ | 0 | 0 | nested `<Elements>` list | nested `ElementContainer`: runs its child elements in order | **PROVEN** (factory case 5 builds `CFeedbackElementContainer`; reader `0x14402e1d0` tag `Elements` `0x145209a48` -> generic list reader `0x144038290`) |
| 6 | BRDM | 11,371 | 16,945 | `ShowObject`, `FadingMode`, `TimeOffset` (117 also `WaitForFading`, default 1) | show/hide the actor, optional 1200 ms fade | **PROVEN** (reader `0x144032450`, compile `0x144032270`); the event is at `cursor+TimeOffset`, the cursor advances by the fade (1200 ms) or 1 ms |
| 7 | BRDN | 493 | 1,145 | `BarrierId`, `TimeOffset` | add a path barrier for other actors | **PROVEN** fields/compile (`0x14402daf0`, `0x14402d9c0`); gameplay effect **INFERRED** from name |
| 8 | BRDK | 2 | 0 | `LockDirection` | freeze facing during the next move | **PROVEN** field (`0x14402f9e0`); effect **INFERRED** from name |
| 9 | BRDL | 7,628 | 218 | `m_MinScaleFactor`, `m_MaxScaleFactor` | set the actor scale, drawn in [min,max] | **PROVEN** (reader `0x144031390`, compile `0x1440311d0`: random in [min,max], event at cursor, +1 ms) |
| 10 | BRDQ | 682 | 9 | `TurnAngleF`(`TurnAngle`), `TurnSequence`, `TurnToDummy`, `TurnToDummyId` | turn in place to an angle or a dummy, playing `TurnSequence` | **PROVEN** (reader `0x15889ff40`, compile `0x144031da0`) |
| 11 | BRDR | 605 | 394 | `CenterDummy`, `CenterDummyId`, `RandomRadiusF`(`RandomRadius`), `WalkSequence`, `WalkFromCurrentPosition`, `UseTargetDirection`, `TargetDirectionF`, `SpeedFactor` | walk to a random point inside a radius around a dummy | **PROVEN** (reader `0x15889d050`, compile `0x14402ef70`) |
| 12 | BRDO | 10,041 | 18,815 | `m_SequenceIds` (int list), `MinPlayCount`, `MinPlayTime`, `MaxPlayCount`, `MaxPlayTime`; 117 also `SequenceEventID` | play a random sequence from the list, same timing rule as type 1 | **PROVEN** (reader `0x144030250`, compile `0x144030060`); `SequenceEventID` meaning **UNKNOWN** |
| 13 | BRDP | 36 | 0 | `CenterDummy`, `CenterDummyId`, `RandomRadiusF`, `UseRandomDirection`, `RotationY`, `WalkSequence` | wander around a center dummy, random direction or fixed yaw | **PROVEN** fields/compile (`0x144031a00`, `0x144031740`); effect **INFERRED** |
| 14 | BRCV | 0 | 0 | composite: ShowObject element + play-sequence element + lock-direction element + string | unknown composite | **UNKNOWN** (not shipped) |
| 15 | BRCW | 28 | 0 | `SplineName`, `FollowBackwards`, `MoveToSplineStart`, `WalkSequence`, `SpeedFactor`, `Id`, `SequenceIds`, `StopIndices`, `RandomStops` | walk a spline, play sequences at stop indices, optional random stops | **PROVEN** fields/compile (`0x144030860`, `0x144030370`); stop semantics **INFERRED** |

Shipped-data notes:

- Type 0 `DummyGroup` is `CDATA[12 -1 -1 -1]` in 25,040/25,040 1800 elements and 49,925/49,941 117 elements;
  16 117 elements carry real child indices (`1 0 -1`, `1 3 -1`, `1 4 -1`), i.e. the random-dummy-group target path is
  basically unused but **does** run in 117. **PROVEN** (data + engine map `0x140ed62e0`).
- Type 3 branches: 6,824 branch entries in 1800 (2 per list mostly), 11,650 in 117 (up to 7 per list). A threshold
  of 0 can never be taken (the draw is 0..99 and the test is `draw < threshold`).
- Type 9 scale appears mostly in Loop0 (7,624 1800 elements) and 1800 uses it in only 64 shown-loop actors; 117
  has none in a shown Loop1. The viewer must apply it at Loop0 and keep it for the rest of the sequence.
- Types 13/15 are 1800-only in shipped data; type 8 exists twice in 1800 only.

---

## 4. The loop / timeline model

### 4.1 Spawn (per config, in file order) — PROVEN (`0x140ed4ab0`)

1. Unless config flag `+0xb8 & 1` (`MainObject`): draw `rng(100)`; if `draw > CreateChance` the config spawns
   nothing.
2. Count:
   - if `MultiplyActorByDummyCount` is a non-empty string: the number of **own dummies** of the `DummyRoot` child
     group with that name (only top-level children; if not found, the name-group lookup over all dummies);
   - otherwise a uniform int in `[ActorCount, max(ActorCount, MaxActorCount)]`.
3. Per actor, unless `MainObject` or `IsAlwaysVisibleActor`: an acceptance draw whose test never rejects
   (`rng_float() > 1` is false) — effectively always spawns.
4. Each spawned actor gets an index `0..count-1`; the index selects `StartDummyGroup_<index>`.

### 4.2 The actor asset — PROVEN (`0x140ed45f0`)

A random entry of `GuidVariationList` (the C# `FeedbackRandom`, seeded from `time()`); a forced variation from
gameplay (`context[0xa]`) overrides unless `IgnoreForceActorVariation`. Because it is random, a group of N actors
shows a random mix of the listed assets; the viewer draws them the same way (§16).

### 4.3 Which loop plays — FeedbackSequenceType

- The config's `FeedbackLoops` map selects the definition index for the object's current feedback sequence type
  (0 Default, 1 Work, 2 LowProductivity, 3 Cheer, 4 Boosted, 5 Riot, 6-8 RiotSpecial01-03, table `0x145123a00`).
  **PROVEN** (`0x14402d800` reads the map, key = type, value = definition).
- The type is a **gameplay state**, not a static asset property: the asset's `FeedbackController/DefaultFeedbackSequence`
  is read at `0x1422115a0` and defaults to `Default` (1800 `properties.xml`, 117 `data/base/config/export/properties.xml`);
  only 20 (1800) / 5 (117) assets in `assets.xml` override it to `Work`/`Riot`. Production/riot/etc. states switch it
  at runtime through the Lua-bound `SetLocalFeedbackSequence`/`StartLocalFeedbackSequence`. **PROVEN** (data), the
  runtime switch **INFERRED** (binding exists, no trace).
- For the viewer (1800): Work when the asset has a productivity property (`0x140c0fe70`, `0x140d569a0`) or is a module
  of such a building (`0x14108b430`), else its `DefaultFeedbackSequence` (`0x140d57080`); both only when
  `ValidSequenceIDs` accepts them. See §13. Anno 117 is not decoded: Work stays a viewer choice there.

  **The property numbers tested in 1800 (installed exe, read 2026-12-26).** The implementation does
  not use the seven typed names in `rust/files/src/people/assets.rs`: it asks the property
  object by **ten numeric ids**. `0x140C0FE70` calls the virtual property getter
  (`[rax+18h]`) with `edx` = `0x301`, `0x315`, `0x124`, `0x306`, `0x2FD` and returns true on
  the first non-null result (`0x140C0FE76..0x140C0FEEA`). `0x140D569A0` asks `[rcx+8]` with
  `0x319` (`0x140D569B3`), `0x13B`, `0x15B`, `0x128`, `0x12E` and further fields.

  **The property names (PROVEN, installed Anno 1800 exe, 2026-12-26):** the exe has a static
  pointer table at `0x145f0a110`; entry `[0x145f0a110 + 8*id]` points to the property name string.
  The ten ids resolve as:

  | id | table slot | name string address | name |
  |---|---|---|---|
  | 0x301 | 0x145f0b918 | 0x14511f8e8 | Factory7 |
  | 0x315 | 0x145f0b9b8 | 0x1451428e0 | Powerplant |
  | 0x124 | 0x145f0aa30 | 0x145149d78 | Monument |
  | 0x306 | 0x145f0b940 | 0x14507c0a0 | HeatProvider |
  | 0x2FD | 0x145f0b8f8 | 0x14511d5e0 | BuffFactory |
  | 0x319 | 0x145f0b9d8 | 0x1451284d8 | Residence7 |
  | 0x13B | 0x145f0aae8 | 0x1450dc1d0 | Attackable |
  | 0x15B | 0x145f0abe8 | 0x145146138 | Pausable |
  | 0x128 | 0x145f0aa50 | 0x145129520 | Shipyard |
  | 0x12E | 0x145f0aa80 | 0x145127880 | WorkforceConnector |

  Code references to the table base include `0x140c260d4`, `0x141ff40d5`, `0x1420f116f`,
  `0x1422b222c`. So the seven-name list in `rust/files/src/people/assets.rs` is incomplete: it
  lacks Residence7, Attackable and Pausable.

### 4.4 Loop start — PROVEN (`0x144032940`)

1. `DefaultState` is applied (see 4.5); the applier reads its block at `loop+0x10`.
2. A `ShowObject` element is synthesised at time 0 when `FadeVisibility` is set and the actor's visibility differs
   from `DefaultState.Visible` (fade in/out).
3. The loop's `ElementContainer` (loop+0x60) is compiled: `CreateWayStepList` walks the elements in file order, each
   contributing way steps and/or events, then the accumulated path and duration are stored on the actor state.
4. `state+0x28` = loop duration (ms); `state+0x88` = compile success flag.

### 4.5 DefaultState application — PROVEN (`0x140ed52a0`)

- Placement: `StartDummyGroup` set → name `"%s_%d"` with the actor index; else `DummyName`. Both go through the
  dummy name lookup (`0x140ed69a0`). If neither is found → **spline by name** (`0x140ed65c0`, §6); if that fails →
  object position and yaw.
- Visibility: set the actor visible/hidden (fade when `FadeVisibility`).
- Sequence: when `SequenceID != -1` (1800; 117 writes 0 for none, **INFERRED**), start that sequence on the actor
  (actor vtable +0x20 set id, +0x80 `OBJECT_START_SEQUENCE`).
- CORRECTED 2026-12-26, PROVEN in both exes: the state is applied when `ResetToDefaultEveryLoop` is set, bit 3 of
  the actor's `+0x44` is up, or the **definition index** of the loop (4 bytes at `loop+8`) differs from the one the
  actor has at `+0x40`. The loop number at `loop+0xc` is not compared, so going from Loop0 to Loop1 of one definition
  applies nothing by itself. 1800 `0x140ed52e8` to `0x140ed5300`; 117 (installed exe) `0x143c2de96` to `0x143c2dead` in
  the applier `0x143c2de50` (`0x143c2a7e0` in older lines is another build). Case: the musicians of the Tavern (117) are
  hidden in Loop0, fade in, and stay seen in Loop1, whose `Visible` is 0 without a reset. `track.rs` does this.

### 4.6 Element timing — PROVEN duration rules

The compile cursor is in **milliseconds**. Rules per element type (compile functions in §3):

| element | duration added to the cursor | starts an event at the cursor |
| --- | --- | --- |
| 0 walk | length/speed of the path from start to target (engine path builder, §5.6) | `WalkSequence` on the actor |
| 1 play seq | if `MinPlayTime > 0`: `MinPlayTime + rng[0, MaxPlayTime−MinPlayTime]` (inclusive), else if `MinPlayCount > 0`: `MinPlayCount × sequence length` plus a random-play draw; the exact play-count drawing is partly decompiled | the sequence id |
| 2 wait | `MinTime` + rng[0, MaxTime-MinTime], or nothing if `MinTime < 0` | none (holds position) |
| 3 branch | the chosen branch's elements, recursively | none |
| 4 spline walk | path length along the spline | `WalkSequence` |
| 6 show | `1200` if `FadingMode == 2`, else `1` | show/hide with the fade |
| 7 barrier | `1` | barrier id |
| 8 lock dir | `1` (INFERRED from the same pattern; not decompiled) | none |
| 9 scale | `1` | scale value |
| 10 turn | duration of the turn path (turn clip) | `TurnSequence` |
| 11 random walk | path length to the random point | `WalkSequence` |
| 12 seq list | same rule as 1 for a random `m_SequenceIds` entry | the chosen sequence |
| 13 wander | path length to the random point | `WalkSequence` |
>
> **Job 216 / 216A, 2026-12-30:** type 13 wander is an **instant 1 ms placement** at `(Cx+R(2u1−1), Cy, Cz+R(2u2−1))` (square), no walk and no walk sequence event (`0x141bdfbf0` sets node length 1 ms, `0x141c20100` adds 1 ms); viewer `script.rs::random_place` already matches. Type 11 random walk is the disk walk (uniform radius). Mark placed in `ANNO1800-FEEDBACK-MAP.md`.
| 15 spline stops | path length along the spline | `WalkSequence`, stop sequences |

The loop duration is the sum of the per-element durations (`CreateWayStepList` accumulates `arg4+0x20` into
`state+0x28`). A loop with only instantaneous elements has duration 1–2 ms and ends immediately.

### 4.7 Loop order, repetition and end — PROVEN for 1800

- CORRECTED 2026-12-21: with no request pending, `Loop0` plays once and `Loop1` then repeats for ever, each pass
  compiled anew with new random draws; `Loop2` plays only when the state changes. A config without a definition for
  the state shows nothing: there is no fallback to Default.
- `Loop0` runs once, `Loop1` repeats, `Loop2` runs once. Evidence: TickFeedback's repeat test uses
  `*(loop+0xc) & 0xfffffffd` (loop index bit0: only odd indices 1 and 3 repeat) and the pre-computed `rdx_13`
  repeat flag; the applier compares `loop+0x8` with the actor's current tag, and the loop object is tagged
  `(definition index, loop number)` in `loop+0x8`/`loop+0xc` (C# decode of `0x144037980`, `FeedbackDocument.cs`).
  This matches the C# port's `(loop & ~2) == 0` end test.
- The runtime never looks up a loop index > 2 (`0x14402d800` returns null for loop 3): the index `3` set on a fresh
  track (`track+0x64 = 3`, `0x140ed4ab0`) is a **sentinel** meaning "no loop yet" / "stay on the current state".
- The **progression** when the queue processes a request (`0x144033c00`): with the same sequence (or no request)
  `0 → 1 → 2 → 3` (1→2 and 2→3 only while a request is pending, 2→0 when none); with a new sequence, a loop 2/3
  state switches to the new sequence at loop 0 and consumes the request, otherwise the loop index becomes 1 or 2.
  The queue is gameplay-driven: `0x144035150` pushes the object's pending FeedbackSequenceType. That a track only
  starts a loop when the queue has a request is **INFERRED** from the TickFeedback gate (the exact gate operands
  were not fully resolved).
- The actor is **re-placed** at each loop start only when the definition changes (4.5) or `ResetToDefaultEveryLoop` is set;
  a walker that ends its loop mid-way is put back on the DefaultState dummy before the next loop.
- A definition without `Loop1` (shape `0--`, 401 definitions in 1800) has no loop for index 1, so the engine's
  lookup returns null when loop 0 ends and the track waits for the next request instead of restarting the loop.
  **INFERRED** from the lookup (`0x14402d800` returns null for a missing loop) and the runner's null branch.

Viewer model that follows from this: play Loop0 once, then Loop1 repeatedly (§13). Loop durations come from 4.6; each
element's start time is its cursor offset; an event at or after the loop's duration never fires.

### 4.8 What is still UNKNOWN in the timeline

- The exact request/queue protocol (which gameplay events set which FeedbackSequenceType) is not decoded; only the
  queue state machine is.
- The 117 spawner/placer were not located. Installed-build 117 TickFeedback `0x1445755d0` and loop start
  `0x144575910` are decoded (§12) and follow the same loop wrap/event/active-list rules as 1800; §4.1–4.3 and
  the exact loop-progression request state machine remain INFERRED identical.
- Element 8 (`LockDirection`) timing and effect; element 7 (barrier) gameplay effect; element 14 (composite);
  `SequenceEventID` (117).

---

## 5. Movement and rotation

### 5.1 Placement at spawn — PROVEN (`0x140ed69a0`)

The dummy is read in the object's local frame (`Position` at +0x20, `RotationY` at +0x48, radians). With object
origin `(ox,oy,oz)` and object yaw `a`:

```
x' = x·cos a − z·sin a + ox
y' = y + oy
z' = z·cos a + x·sin a + oz
yaw' = fmod(a + RotationY, 2π)
```

No object scale is applied (engine map: "no scale"). This is exactly the viewer's
`T(position) · Ry(−RotationY)` in the object frame: `Ry(−θ)` maps `(x,z)` to `(x cosθ − z sinθ, x sinθ + z cosθ)`.
**PROVEN** for both the formula and the no-scale rule. Scale comes only from element 9.

### 5.1a Doors: the dummies named `feedback_door` (each game in its own exe, read 2026-12-27)

- **Anno 1800.** `0x141875d40` asks a building for its dummies named `feedback_door` (`0x141875f87`: the text at `0x14519a2e0`, handed to
  `0x141877310`). **PROVEN** that the name is asked for; which of several doors an actor takes was not read: **UNKNOWN**.
- **Anno 117.** `0x143d52250` asks for the dummies named `feedback_door` (`0x143d5255b`: the text at `0x145780ed0`, 13 letters; the list comes from
  `0x14f252330`). With no door it goes on without one (`0x143d5258a`). With several it takes door number `r % count`: `count` = (end - begin) >> 3 of
  the list, and `r` = (a number of the random table * 100001) >> 32, so 0..100000 (`0x143d524a8`, `0x143d525ae`). Second exact user:
  `0x143d47d80` (`0x143d488ff` name, len 13) -> `0x14339f5d0` (`0x14339f5f0` -> `0x14f252330`, picks `arg4 % count` at `0x14339f63f`).
  **PROVEN.**
- **The name counts whole, in both games (PROVEN 2026-12-27).** Both look the name up by a hash of all its letters and compare it then (Anno 117 `0x14f252370` to `0x14f252412`; Anno 1800 `0x140cace80`). In 117 the exact 13-letter `feedback_door` has only the two callers above; all 17 callers of thunk `0x14339cc90` (which reaches `0x14f252330`) were checked and none passes a `feedback_door_*` name.
- **Numbered/time groups are read only through the prefix `feedback_` (PROVEN call sites 2026-12-27).** `0x14f257b10` (thunk `0x14339d630`, `jmp 0x14f257b10`) is called with prefix `"feedback_"` (`0x1456e7a78`, len 9) by exactly two functions: (a) overlay/marker drawing `0x143665260` -> `0x143665860` (called from `0x143663ed0`/`0x142cf9310`), which strips `feedback_`, truncates at the first `_` (`0x14543d3c8`) and passes only the type word (`door`) to `0x1513ebdc0`, ignoring every suffix; (b) feedback-dummy registry `0x143e150f0` (callers `0x14302c250`, `0x14e2b9100`; removal `0x143705ad0` -> `0x143e157c0`), which passes the full group name to classifier `0x1513ebdc0` via thunk `0x143e14620` (protected `.code`, not read). In the readable 1800 twin (`0x140eea260`/`0x140eea5b0`) tokens ending in `ms` are parsed as decimal milliseconds and non-`ms` tokens ignored; 117 ms parsing is INFERRED (record vtable `0x14578bbf8`, expiry slot `0x143e14020`, default `-1` stored from classifier). No exe literal/format/prefix-built `feedback_door_*` exists (`117 text` 0 hits; `about` no exe `feedback_door_`). How often there are doors (shipped files, every .cfg under `/buildings/` with a .fc beside it):
  Anno 1800: 619 of 1,807 buildings, 348 with several, of which 109 look to opposite sides and cancel each other; Anno 117: 380 of 792, 226 with several, 87 cancel.
- So a building has no main door in either game: every `feedback_door` is one way out. The viewer uses all of them, for the walking people and for
  the view an object of Anno 117 opens from (`rust/app/src/front.rs`).
- **Anno 117 door groups census (job 40, 2026-12-27, PROVEN from shipped files).** 792 buildings = visible `.cfg` under
  `/buildings/` with same-stem `.fc`; 799 `.fc` there (7 without `.cfg`). **568 of 792** have one `feedback_door*`
  group in `.fc` DummyRoot (572 groups in 572 `.fc` files incl. `.fc`-only): **381 plain `feedback_door`** (380
  non-empty + 1 empty `egypt_dovecote_01.fc`; 380 = 154 with one door + 226 with several, 1086 children), **124
  numbered `feedback_door_NN`** (two digits, 16 names 01..25 missing 02/03/05/17/19/20/21/22/24; 285 children),
  **63 time-suffixed `feedback_door_<n>ms`/`_10000ms_0`** (7 names: 1000, 2000, 3000, 4000, 5000, 10000 ms, plus
  `feedback_door_10000ms_0`; 155 children). The earlier "504 with numbered" = 380 plain + 124 NN (excludes 63 time);
  max plain doors 26 (`coliseum` plain and `_16`). Every child is `<GroupName>_<k>`, k=0..N-1 contiguous.
- `.fc` holds 578 files game-wide mentioning `feedback_door*` (2133 `<Name>`; 572 under `/buildings/`, 6 outside);
  `.ifo` only 19 files/30 flat Dummies (12 Egyptian buildings with `feedback_door`, `_1`, `_2`, `_01`, `feedback_door1`,
  plus 7 Heron modular kits `feedback_door_1..4`); `.cfg` 0; Lua scripts/assets.xml/properties/templates 0. Within the
  572 `.fc`, 0 occurrences outside `<Name>`, 0 in `ActorNames`, and 0 of 1548 door dummies referenced by
  `DummyId`/`StartDummyId`/`TargetDummyId` (vs 19,623/45,687 other grouped dummies). Other door-named groups
  `small_door_01`, `large_animated_door` (kontor/warehouse) and `door_guards_01` ARE used by `StartDummyGroup`/actor
  data; near-miss typos `feeback_door`, `feeback_door_12`, `feeedback_door_13` exist.
- `feedback_door_5000ms` is on 18 buildings (1 Roman `coast_salt`, 17 Romano-Celtic productions/modules/school);
  `_<n>ms` is a general feedback-group suffix (`feedback_talk_10000ms`, `feedback_trade_10000ms`,
  `feedback_workThink_5000ms`); no data field states a timing meaning (INFERRED designer timing labels; the numbers of
  NN look like per-asset/revision variant labels, INFERRED). Exe: the exact 13-letter `feedback_door` string
  (`0x145780ed0`) has only two 117 users (`0x143d488fb` in `0x143d47d80`, `0x143d52557` in `0x143d52250`); 117 exe
  text has no `feedback_door_` or `5000ms` (`anno_research 117 text`); whole-name lookup is proven in both games
  above. Numbered/time groups are not asked by that exact-name lookup; they are read only by the prefix `feedback_`
  query (`0x14f257b10`) in overlay drawing (type word `door`) and the feedback-dummy registry (classifier; ms parsed
  as milliseconds in the 1800 twin, INFERRED for 117).

- **Checked by the renderer chat, 2026-12-27:** the exact name for who comes out and the counts HOLD. The numbered and time groups are doors too for the registry of
  `feedback_` groups, in both games (117 `0x1513ebe5a`, readable; 1800 `0x140eea260`). Bytes: `ANNO117-ENGINE-MAP.md` 5.7.

### 5.2 Walk path (type 0) — PROVEN

`BRDD::vfunc9` (`0x14402eb70`) appends, in order:

1. the start point: if `WalkFromCurrentPosition == 1`, the actor's current position/heading; otherwise the
   `StartDummy` (looked up by name). If the start dummy is missing the walk starts from the current position.
2. the target point: `TargetDummy`, or a random dummy when `DummyGroup` holds a count ≥ 0 (not in 1800 data);
   missing target → no walk.

Each point is `{float x, float z, float yaw}` (12-byte way step, confirmed by the 0xc stride arithmetic in
`0x144032ed0` and the point transforms in `0x140ed65c0`). The final yaw is the direction of travel, or the target
dummy's `RotationY` when `UseTargetDummyDirection == 1`. The actor is moved by the engine along the way steps at the
speed derived from the walk sequence and `SpeedFactorF`; it is not clip root motion as far as the evidence shows
(a walk sequence is *started* on the actor and the path is engine-side). **INFERRED** for the "not root motion" part.

### 5.3 Spline fallback for a start name — PROVEN (`0x140ed65c0` → `sub_140cadd30`)

When the DefaultState name is not a dummy, the engine looks it up in the map at object info +0x330 — the `.fc`
`SplineData` map. It uses the spline's `ControlPoints` (stored at `+0x40`/`+0x48` of the spline object, or `+0x28`
when empty):

- flag 0 → the actor is placed on the **first point** (the engine map: first point, yaw = atan2 of the first
  segment), then the loop's walk elements move it along the spline;
- flag 1 → the point list is appended in reverse — **INFERRED**: used for walking a spline backwards / from the far
  end.

Shipped names that hit this path: 156 in 1800 (e.g. `spline_01` in `production_colony02_02.fc`, `Spline0` in
`service_01.fc`, `ice rink_0` in `ice_rink.fc`) and 49 in 117 (e.g. `fish_group.fc`, `celtic_townhall.fc`). **PROVEN**
by name resolution census + the reader.

### 5.4 Spline walks (types 4 and 15) — fields PROVEN, motion INFERRED

Type 4 (`SplineName`, `MoveToSplineStart`, `FollowBackwards`, `Id`) and type 15 (adds `SequenceIds`, `StopIndices`,
`RandomStops`) walk the named spline; `MoveToSplineStart` first walks to the spline start, `FollowBackwards` reverses
the point order, type 15 plays `SequenceIds` entries at the `StopIndices` (or at `RandomStops` random stops). The
exact stop/sequence pairing is **INFERRED** from the names + the compile code (`0x144030370`, `0x144030980`,
`0x144030e30`).

### 5.5 Turns (type 10) — PROVEN

Target yaw = current yaw + `TurnAngleF` when `TurnToDummyId == 0` (or `TurnToDummy` empty), else the direction of
`TurnToDummy` from the actor (`atan2`). `TurnSequence` is started; the turn contributes a way step whose duration is
the turn path's length (`sub_141bdebd0`). Applied yaw = `fmod(target, 2π)`. **PROVEN** (`0x144031da0`).

### 5.6 Speed, duration and units

- The walk compile passes the element's `WalkSequence` (`+0x50`) and `SpeedFactorF` (`+0x58`) to the engine path
  builder (`0x141c17090` / `0x141c16820`); the builder returns the segment duration, which is added to the loop
  clock. **PROVEN** that these two values are the inputs (`0x14402fd40` loads `[element+0x50]` and `[element+0x58]`);
  the base speed is the asset's `Walking/ForwardSpeed`; the formulas are in §13.
- `SpeedFactorF` is a dimensionless multiplier (0..50 in the data; 0.2 and 0.23 are the most common). The legacy
  `SpeedFactor` field is fixed-point (`/4096`) in the type-0 base reader but is never used by type-0 shipped data;
  type 11's `SpeedFactor` is a plain float. **PROVEN** (readers + value ranges).
- Angles: dummy `RotationY` and `TurnAngleF` are consumed as **radians**; `TurnAngle`/`TargetDirection`/`RandomRadius`
  (legacy) are fixed-point ints (`/4096`) and degrees→radians. Shipped data contains only the `…F` variants except
  type 11's plain `SpeedFactor`/`TargetDirectionF`. **PROVEN** (readers).
- Times are **milliseconds** throughout: play times, wait times, `TimeOffset`, and the 1200 ms fade. **PROVEN** for
  the fade (engine map) and strongly implied by the 1,000..1,800,000 play-time values.

---

## 6. Name resolution and the fallback chain

Order for a DefaultState name (and for walk start/target names through the same dummy lookup), PROVEN:

1. **Dummy by name** — `sub_140cac880`: the name's group is the name cut after the last character outside
   `[0-9_]`; the group holds the `.fc` `DummyRoot` dummies (tree order) then the `.ifo` dummies (both are added to
   the same map at object info +0x270 by `sub_140cac0e0`/`sub_140cae1c0`); first exact match wins.
2. **Spline by name** — `sub_140cadd30` over `.fc` `SplineData` (+0x330); first point, yaw from the first segment.
3. **Object origin and yaw** — `0x140ed65c0` falls through with no point; the applier uses the object's position
   and yaw.

Measured over every actor name of every loop in both games:

| resolution | 1800 | 117 |
| --- | ---: | ---: |
| `.fc` dummy | 59,026 | 16,239 |
| `.fc` spline | 156 | 49 |
| `.ifo` dummy | **0** | **0** |
| nothing (object origin) | 438 | 21 |
| empty name (DefaultState has neither group nor name) | 3,821 | 574 |

The `.ifo` fallback therefore **exists in code but never resolves a shipped feedback name**; the current viewer's
`.ifo` lookup is harmless but the spline lookup is the one that matters. The 438/21 unresolved names are mostly
`StartDummyGroup_<index>` indices beyond the group's dummy count (e.g. `talking_person_2` with only `_0`/`_1`).

---

## 7. Asset-group actors and configs without a `GuidVariationList`

- **No shipped config uses `AssetGroupNames`** (0 in 1800, 0 in 117), and both games ship the asset-group store empty:
  1800 `data/config/game/feedbackconfigdata.xml` and 117 `data/base/config/game/feedbackconfigdata.xml` are both
  literally `<AssetGroups></AssetGroups>`. **PROVEN** (data). So the "asset-group actor" case is moot: a config with
  no `GuidVariationList` and no group spawns no actor. (The 117 exe does not contain the string `FeedbackConfigData`;
  how 117 loads that file is **UNKNOWN**, but an empty list cannot create an actor either way.)
- 1800's 423 list-less configs are **all `MainObject=1`**: the *object itself* is the actor; its loops apply
  sequences/scale/visibility to the placed building, not to a spawned unit. **PROVEN** (data: MainObject=1 in
  423/423, BoneLink is `NoLink` everywhere).
- 117's list-less configs are 5, all `MainObject=1`. CORRECTED 2026-12-25: the 2,504 others of the first census were a
  fault of that count. Their list is there, as `CDATA[bytes guid variation]` with a byte count in front; the app has
  always read it (`feedback_actors.read`), so nobody was missing.
- `BoneLink` is the string `NoLink` in every shipped config (7,936/8,934), so bone-attached actors do not occur in
  shipped data.
- `GlobalUnitDefinition` reader `0x144037d60` (base `0x14402d8b0`, config field +0x60) is decoded: `SearchRadius`
  +0x8, `MinRepeatTime` +0xc, `MaxRepeatTime` +0x10, `UnitCreationMode` +0x14, `Priority` +0x18, `WalkSequence`
  +0x1c, `WalkHome` bool +0x20, `WalkHomeSequence` +0x24, `RequiresStreetConnection` bool +0x21; absent in shipped
  1800 `.fc` (0/2,017) and 117. The runtime consumer of these fields is still **UNKNOWN**; `feedback_actors.Config`
  now carries the parsed `global_unit` dict.

---

## 8. Anno 1800 vs Anno 117

| | 1800 | 117 |
| --- | --- | --- |
| `.fc` count / parse | 2,017 / 2,016 (1 malformed) | 1,292 / 1,292 |
| element type ids shipped | 0,1,2,3,4,6,7,8,9,10,11,12,13,15 | 0,1,2,3,4,6,7,9,10,11,12 |
| "no sequence" SequenceID | `-1` | `0` (22,556 loops; `-1` ×81) — **INFERRED** |
| extra element fields | — | `WaitForFading` (type 6), `SequenceEventID` (types 12/15), `UnitCreationMode`/`MinRepeatTime`/`WalkHome`/`SearchRadius` on an unshipped walk type |
| DefaultState `DummyId` | read, unused | not read |
| Loop shapes | mostly `01-` and `012`, 401 `0--` | mostly `012`, no `0--` |
| `GuidVariationList` pairs | 38,529 (≈5 per config) | 13,704 (≈2 per config) |
| actors placed (current rule) | 15,228 | 16,482 |
| start sequences | legacy ids (1000 idle, 2000 walk, 3000 work …) | encoded ids (`100691457` Neutral Idle, `100694785` walk, …) plus some legacy |
| `Loop2` loops present / `Visible=1` | 3,119 / 2,966 | 6,616 / 6,562 |
| loop reader / DefaultState reader | `0x14402cbb0` / `0x14402d050` | `sub_151e943b0` / `sub_151e99680` |
| elements per loop | ~4 | ~4.8 |
| spawner/applier/runner | decoded (`0x140ed4ab0`, `0x140ed52a0`, `0x144033e10`) | decoded: spawner `0x143c2d470`, DefaultState `0x143c2a7e0`, loops `0x144576c00`, barriers `0x14456f780` (analysed copy) |

117's `SequenceID` encoding is the single most important porting trap: the 1800 applier tests `SequenceID != -1`,
the 117 data writes `0` for "none", and 117 uses large encoded ids for real sequences. A shared reader must normalise
"none" per game (INFERRED from the data; the 117 applier was not found to confirm the test).

---

## 9. Implementation recommendation

### 9.1 Smallest faithful data model

```
Document: dummies{name: (x,y,z,rotation_y)}, groups{name: [dummy names]}, splines{name: [points]},
          configs[...]
Config:   actors[(guid,variation)], loops{type: definitionIndex}, definitions[[Loop|None]*3],
          actor_count, max_actor_count, create_chance, multiply_by, main_object, flags
Loop:     state{dummy_name, start_group, sequence_id, visible, fade, reset_each_loop, force_restart},
          elements[(type, fields, branches)]
Element:  keep every field as read (do not normalise unknown ones); add a typed view only where used.
```

The existing `app/feedback_actors.py` model is close; add: `splines` (parse `SplineData`), the element's branch
list, and keep the element fields verbatim (walk speed, min/max times, play counts, turn target, show fade).

### 9.2 Playback timeline

```
actor := spawn(config, index)          # count, CreateChance, random GuidVariationList entry
seq_type := asset DefaultFeedbackSequence (default "Default")   # or viewer's Work pick
definition := loops[seq_type] or loops[Default]
loop := definition[0]                  # Loop0 once
t := 0
repeat:
    place(actor, loop.state)           # when loop tag changes or reset_each_loop
    events := []
    for element in loop.elements (file order):
        element_start = t
        apply element at element_start:
            show/hide at start+TimeOffset (fade 1200 ms when FadingMode 2)
            scale at start (draw uniform [min,max])
            play sequence at start, for duration(play_time/play_count)
            walk from start point to target over duration(distance/speed) playing WalkSequence
            turn to yaw playing TurnSequence over the turn duration
            branch: draw rng(100), execute the first branch with percent > draw
        t += duration(element)         # ms; 1 ms for instantaneous
    if loop is Loop0: next = Loop1
    elif loop is Loop1: next = Loop1  # repeat
    elif loop is Loop2: next = stop / Loop0 on a new state
```

Play Loop0 once, Loop1 forever, Loop2 once on state exit. If Loop1 is missing, play the single loop once and hold
(INFERRED; the C# viewer used "Loop1 or the only loop present"). Normalise "no sequence": 1800 `-1`, 117 `0`.

### 9.3 Units, coordinates and ordering traps

- **Milliseconds** for every time field; fade = 1200 ms; the loop cursor starts at 0 each loop.
- `RotationY` and `TurnAngleF` are **radians** in the engine; the shipped `TurnAngleF` values include ±180/±90,
  which look like degrees — verify before using them as radians (UNKNOWN; the engine adds the raw value, §5.6).
- Placement: object transform × `T(dummy.Position) × Ry(−RotationY)`; **no object scale**; actor scale from element 9.
- Actor random draws are real: `CreateChance`, the `[ActorCount, max]` count, the `GuidVariationList` pick and the
  `[min,max]` scale/time draws. The game draws them anew each session; so does the viewer (§16).
- Element order is file order and **matters**: Loop0's scale/show/branch elements run before Loop1's walk.
- Loop1 is where walking happens (23,164 of 25,040 1800 walk elements); a viewer that only plays Loop0 shows almost
  no movement.
- Do not multiply the loop duration by a guessed frame rate; the durations are the engine's ms values.
- Walk duration is the one genuinely missing number: the engine uses the walk sequence + `SpeedFactorF` in its path
  builder. Suggested faithful fallback: duration = path_length / (walk clip's root speed × SpeedFactorF) if the clip
  carries root motion, else duration = walk clip length per segment, calibrated once per actor asset; label it
  INFERRED.
- Performance: compile the loop timeline once per (actor asset, loop) and cache it; the per-frame work is then a
  cursor compare against a few events per loop. Do not re-parse `.fc` per frame; `fc_codec.read_fc` + ElementTree
  for one file is ~1 ms, and 2,017/1,292 files are read in a few seconds total.

### 9.4 What the viewer should show for the current bug

The current viewer stands the actor at the shown loop's DefaultState dummy and plays one sequence. Minimum faithful
upgrade: (1) resolve the DefaultState name through dummy → spline → origin; (2) play Loop0 once then Loop1 repeatedly,
with Loop2 on exit; (3) schedule the element events of each loop at their cursor times (show/hide, scale, sequence
start); (4) move the actor along the compiled way steps during walk/turn elements, playing `WalkSequence` /
`TurnSequence`; (5) draw the random values from `CreateChance`/count/scale/time as the game does (§16).

---

## 10. Open questions

1. The exact speed/duration formula of the engine path builder (`0x141c17090`/`0x141c16820`) and whether walk clips
   carry root motion. Needed for exact walk speed.
2. ANSWERED 2026-12-21: the 117 spawner is `0x143c2d470` (analysed copy), its DefaultState applier `0x143c2a7e0`;
   both came out as in 1800, without `DefaultActorVariation` (`feedback_spawn_117.py`).
3. The FeedbackSequenceType request protocol (which gameplay event requests Work/Riot/…), and whether Loop2 plays at
   the end of a request or only when the request changes.
4. Meaning of `Id` (spline elements) and `GlobalUnitDefinition`. ANSWERED 2026-12-25 (§17): `RenderFlags`,
   `ApplyScaleToMovementSpeed`; `IgnoreDistanceScale` has no reader in either exe. `SequenceEventID` (117) is decoded as a timed host
   event lookup (§12): enum -> name/hash -> host vtable +0x50 check -> event +8, fired on host vtable +0x20.
5. Type 8 (lock direction) timing, type 14 (composite). The `DummyGroup` rule of 117 is decoded (`0x144570e20`, 16 elements).
   `GlobalUnitDefinition` fields are parsed (reader `0x14402d8b0`), consumer **UNKNOWN**; type 5 nested `Elements`
   is parsed and played by `feedback_actors._walk_elements` (unshipped in both games). In 117 the
   `SequenceEventID` is read at element +0x10 by installed reader `0x15216bae0` and consumed in type12 compile
   `0x1445726b0` via helper `0x144572a00` (§12).
6. The `.ifo` dummy rotation: the shared record has a quaternion but no `RotationY`; whether the engine derives yaw
   from the quaternion for `.ifo`-placed actors is untested (0 shipped names use it).
7. 117: what reads a spline's `Closed` (20 of 79 shipped splines, 12 files), and whether a dummy's `Orientation` counts
   beside `RotationY`. MEASURED 2026-12-24 over all 1,292 `.fc` files: both give the same heading for all 50,343 upright
   dummies in use; 2 dummies in use and 18 others are tilted.

---

## Appendix: how the census was taken

Read every `.fc` in the browser index with `core.entry_bytes`, convert with `app/fc_codec.read_fc`, parse the text
with `xml.etree.ElementTree`, and count. `elementType` occurrences and field/value statistics come from every leaf
child of each `Elements/i` (and recursively from `BranchList/i/pair2/Elements`). The playback census reproduces the
current viewer rule (Work definition if mapped, else Default; shown loop = Loop1 else the first present loop;
count = the `MultiplyActorByDummyCount` group's own dummies else `ActorCount`), which is why its actor totals
(15,228 / 16,482) match `docs/shared/fixes/animation-and-feedback.md`. The name-resolution census resolves every actor index of every loop
over all configs (not only the shown loop), hence the larger 63,441 / 16,883 name totals.

---

## 11. Viewer port, phase 2 (2026-12-12): what the app now plays

Implemented in `app/feedback_actors.py` (timeline), `app/package_glb.py` (`annoFeedback` node extras),
`app/mesh_viewer.py` (`GlbModel.step_feedback_actors`) and the browser's feedback hunks. Every rule below names the
evidence; what only the port assumes is tagged INFERRED.

**PROVEN and implemented**

1. Loop order and the phases: `Timeline` carries Loop0 (`intro`), Loop1 (`steps`/`loop`, repeating) and Loop2
   (`outro`), with `loop_repeat=False` advancing into the outro and then holding the last pose. DefaultState
   placement is re-applied when a phase starts, so the intro/outro start from the placement transform again
   (`0x140ed52a0`, §4.5). Tests: `TimelineTest` phase/outro/wrap cases.
2. Element timing in milliseconds, per §4.6: play/idle and sequence-list durations follow
   `MinPlayTime + rng[0, Max-Max]` ms or `MinPlayCount..MaxPlayCount` x the clip (stand-in constant when the clip
   length is unknown here); wait `MinTime..MaxTime`; show/hide 1200 ms with `FadingMode 2` else 1 ms, at
   `cursor + TimeOffset`; branch re-rolls 0..99 per entry in file order; scale draws in `[min,max]` and adds 1 ms;
   turn targets `+TurnAngleF` or the direction to `TurnToDummy`; walk/random-walk/spline durations are path length
   over speed.
3. A show/hide changes the actor's visibility for every following step (a hide stays hidden until the next show);
   a fade is carried as its 1200 ms window and a ramp is only drawn when the state really changes (a `ShowObject 1`
   on an already visible actor is a timed no-op).
4. Splines: `SplineData` is decoded (`ApproximationPoints`, else `ControlPoints`, plus `SegmentLength`), and both
   uses in §5.3/§5.4 are implemented: a DefaultState name that is not a dummy places the actor on the spline's first
   point with the first segment's yaw, and element types 4 and 15 walk the polyline as one path step (types 15's
   `SequenceIds` play after the walk).
5. Per-step clip windows: `Timeline.cycle_extras()` gives the browser the steps on the viewer clock; it builds one
   `timing["clips"]` window per step (`AssetBrowser._feedback_step_timing`) and `rdm_skin.sequence_pose` switches
   clips. Checked headlessly on 117 `institution_01`: 32 steps -> 29 windows, and the live clip matches the step's
   sequence at 0.5 / 10 / 30 s (100691457 idle -> 100739330 idle -> 100694785 walk).

**INFERRED (the port's stand-ins)**

1. Walk/turn speed: the engine turns `SpeedFactorF x base speed` into a trapezoidal profile (accelerate, cruise,
   decelerate) inside `0x141c17090`/`0x141c16820`; it divides by a rate from the movement descriptor at +0x34 and
   weighs `_mm_max_ss(0x3dcccccd, ...)`. The base speed comes from a global settings component
   (`sub_14402c010` copies +0x60 and +0x2c..+0x48), not from gamedata, so `WALK_SPEED_METRES_PER_SECOND = 5.0` and
   `TURN_RADIANS_PER_SECOND = pi` stay stand-ins and the acceleration overhead is not reproduced.
2. The preview repeats Loop0 with Loop1 (one cycle = intro + loop) because every actor part of a package shares the
   viewer's single animation clock, and the step clip windows only line up when the intro leads each cycle. The
   engine runs Loop0 once; Loop2 is carried but unreachable while the loop repeats.
3. The 1200 ms show/hide fade is drawn as a scale ramp: a viewer part has no per-instance alpha.
4. Spline polylines are decimated to 1 m before becoming a path step (a fish loop would otherwise carry hundreds of
   steps per actor; worst actor extras after decimation: 23 KB, 117 town_hall).
5. An actor is scaled from the first scale element of the loop (else of the intro); later scale steps are carried in
   the timeline and applied by the delta, but the placement scale is the one the package was built with.

**Measured (port, 2026-12-12)**

- Census after the port (same rule as the appendix): 117 775 `.fc` / 16,482 actors / 2,430 with movement / 38,785
  walk, 23,084 play and 2,137 show steps; 1800 1,260 / 15,228 / 2,426 / 20,580 walk, 19,038 play, 3,170 show.
  Spline data: 49 1800 and 19 117 files carry `SplineData`; 108 1800 / 39 117 planned actors are placed by a spline.
- Per-frame cost of `step_feedback_actors` (100 actors, 60 joints each): 0.06-0.10 ms with none walking, 0.18-0.21 ms
  with 10 walking, 0.88-1.04 ms with all 100 walking a 39-point spline path. Per-frame work is one bisect and one
  matrix product per root joint of a *moving* actor; idle actors cost a comparison.


---

## 12. Installed Anno 117 build (390,386,168 B): feedback runtime and readers decoded (2026-12-19)

Decoded from the **installed** `Anno117.exe` (SHA-256 `4FCB96B3…`); addresses in the old 117 table above did
not all match this build. All claims below are PROVEN by disassembly unless marked.

### 12.1 Element factory, readers, compile and event classes

- Element deserializer `0x14457c310`: reads `elementType` (`0x1457c50e0`), calls factory `0x14456c630`
  (jump table `0x14456c964`, 16 entries, elementType 0..15), then calls class virtual slot `+0x28` (reader)
  and on read failure frees the object through slot 0.
- Factory constructors and vtables (first qword of each object):
  - type 0 `0x14456c653` vtable `0x1457c4ab0`; type 1 `0x14456c697` `0x1457c4a58`; type 2
    `0x14456c6cc` `0x1457c47d0`; type 3 `0x14456c6f3` `0x1457c4dc0`; type 4 `0x14456c722`
    `0x1457c4b28`; type 5 `0x14456c783` `0x1457c4d68`; type 6 `0x14456c7b2` `0x1457c4768`;
    type 7 `0x14456c7e2` `0x1457c4e30`; type 8 `0x14456c809` `0x1457c4d00`; type 9
    `0x14456c830` `0x1457c4ba0`; type 10 `0x14456c861`; type 11 `0x14456c87e` `0x1457c4f00`;
    type 12 `0x14456c8b4` `0x1457c4ca8`; type 13 `0x14456c8f6` `0x1457c4ea8`.
  - Vtable slot `+0x18` (slot 3) is the element compile (duration/event), slot `+0x20` (slot 4) returns the
    element type id (`mov eax, 12; ret` for type 12 at `0x140509c70`), slot `+0x28` (slot 5) is the reader,
    slot `+0x38` (slot 7) is clone (`0x144572940` for type 12 copies +0x10/+0x18 vector/+0x30..0x3c).
- Type 12 (`BRDO` random sequence list, vtable `0x1457c4ca8`):
  - reader slot `0x144572810 -> jmp 0x15216bae0`: fields `SequenceEventID` +0x10 (default `-1`, dword; low word
    used), `m_SequenceIds` +0x18 (vector), `MinPlayCount` +0x30, `MinPlayTime` +0x34, `MaxPlayCount` +0x38,
    `MaxPlayTime` +0x3c.
  - compile `0x1445726b0`: calls `0x144572a00` for the optional `SequenceEventID` event; allocates the generic
    event `0x14456caf0`, sets `[event+8]=id`, `[event+0xc]=cursor_ms`, `[event+0x10]=1`, inserts it at cursor
    through `0x144575b00`, stores id on state +0x3c; then uses the same random sequence/duration rule as type 1
    (`0x144576090`, `0x1445760f0`, `0x1404c7740`, `0x1404f76f0`) and advances state cursor `+0x20` by `esi` ms.
    The element's `SequenceEventID` adds a timed event; it does not add cursor time.
- Type 6 (`BRDM` show/hide, vtable `0x1457c4768`):
  - reader slot `0x144575380 -> jmp 0x152179db0`: `ShowObject` byte +0x10, `WaitForFading` byte into a local:
    when present and nonzero it writes word `[this+0x12]=2`, when present and zero writes `1`; then
    `FadingMode` is read into word `[this+0x12]`. Constructor `0x14456c7b2` initializes byte +0x10=1,
    word +0x12=1, dword +0x14=0. Thus **WaitForFading is a default for FadingMode, not a separate flag**, and
    an explicit `FadingMode` overrides it.
  - compile `0x144575200`: event at `cursor + TimeOffset (+0x14)`; show/hide event class vtable
    `0x1457c4528` (+8 show bool, +0x10 time, +0x18/+0x19 state/fade flag); cursor advances `0x4b0` (1200 ms)
    when FadingMode (+0x12) == 2, else 1 ms.
  - event Execute `0x144577b00`: mode 0 applies visibility immediately through actor vtable +0x60/+0x58; mode
    !=0 fades over `0x3e8` ms (1000 ms) from event time, polling through the active event list (`state+0x90`,
    count `+0x98`) until the ramp reaches 0/1; it removes itself from the active list at completion. 1800's
    equivalent show/hide event Execute `0x1440354a0` also uses `0x3e8` ms (1000 ms), while its compile
    `0x144032270` also advances the cursor `0x4b0` ms for FadingMode 2.
  - Installed 117 shipped `.fc` census: `WaitForFading` **0 occurrences**; type 6 `FadingMode` values
    `2` 16,857, `0` 64, `1` 24; `TimeOffset/FadingMode` pairs: (2,30) 16,046, (2,20) 486, (2,0) 164,
    (2,10) 149, (0,0) 42, (0,3) 16, (1,30) 15, (2,1) 12, (1,0) 7, (0,30) 6, (1,10) 2.

### 12.2 SequenceEventID consumer chain (PROVEN)

- `0x144572a00` (called only by type 12 compile `0x1445726b0` at `0x1445726e6`):
  1. reads `r11w = word [element+0x10]`; if bit 15 is set (default `-1`) or the value is not found in the
     232-word table at `0x1456727d0` (0..0xe7), returns false and no event is created;
  2. calls `0x14497a740(index)` to resolve the table entry into a name/object, `0x144979840` to get an id
     (`eax`) stored at `[out1]`;
  3. loads `host = [context+0x10]`, calls `host->vtable+0x50(id)` and stores the result at `[out2]`;
     returns `result > 0`.
- The id from step 2 is stored on the generic event `[event+8]`, the cursor ms at `[event+0xc]`, byte
  `[event+0x10]=1`; generic event vtable `0x1457c4560` Execute `0x144577aa0` reads host `[state+8]` and calls
  `host->vtable+0x20(edx=id, r8=event_ms + host[+0x30], r9=flag)`; IsDone slot2 `0x140392b10` returns false.
- Installed 117 data: `SequenceEventID` occurs 18,800 times in 830 `.fc` files (values 124..158 in the
  common prefix; table range 0..0xe7). Its host-side effect (vtable +0x20) is not an actor-timeline change;
  the viewer timeline ignores it as before.

### 12.3 117 TickFeedback, loop start, reset and event scheduling

- TickFeedback `0x1445755d0`: `state` in rcx, actor/update record in rdx. Elapsed
  `r14 = [rdx+0x10] - [player+0x30]`. While `r14 > 0` and loop duration `[state+0x28] != 0`: when
  `r14 >= loop_duration`, calls `0x144575d60` (end-of-loop dispatch), takes `r14 %= loop_duration`, calls
  loop start `0x144575910(state, [rdx+0x10])`, sets `[actor+0x30] = [rdx+0x10] - r14`, repeats. Events in
  sorted list `[state+0x38]..[state+0x40]` with `event_time <= elapsed` execute through event vtable
  `+8(actor, state)`; active events in list `[state+0x90]` (count `+0x98`) are polled each tick through
  vtable `+0x10` (active flag) and `+8` (Execute). `[state+0x2c]`/`[state+0x30]` are event-list index/offset.
- Loop start `0x144575910`: resets events `0x144575bf0` (clears sorted/active lists, resets +0xb8/+0xbc to
  -1, +0x98=0), calls host vtable `+0x30`; if actor visibility `[actor+0x44]>>2 &1` differs from loop
  DefaultState `Visible` (`[loop+0x25]`) and `FadeVisibility` (`[loop+0x26]`) is set, builds a synthetic type 6
  show element on the stack (vtable `0x1457c4768`, ShowObject=Visible, FadingMode=1, TimeOffset=0) and
  compiles it with `0x144575200`; inserts its event and advances the event cursor; then calls loop
  ElementContainer vtable `+0x18` at `loop+0x28` (compile), storing success at `[state+0x88]`.
- Event insertion `0x144575b00` inserts `{int64 time, event*}` into sorted vector at `state+0x38`..;
  `0x14456caf0` frees-list allocates the generic event and sets vtable `0x1457c4560`, `[+8]=-1`,
  `[+0xc]=0`, byte `[+0x10]=1`.
- The feedback spawner and DefaultState applier were found later in the analysed copy: §8 and §10.


### 12.4 117 `.fc` root, loop lookup, request/loop progression and track lifecycle (installed build)

- `.fc` root reader `0x14f243e80`: reads `DummyRoot` into object info `+0x238`, `SplineData` into `+0x240`
  (the generic reader `0x1433b2550`), and allocates the 0x40-byte `FeedbackDefinition` object (vtable
  `0x1457c4d58`, fields zeroed, byte `+0x38=0`) at `+0x250`; reads the `FeedbackDefinition` block through
  `0x1433bf1c0` (branches at `0x14f244091` / `0x14f24412d`). At the end it calls `0x1432f03d0` (global
  manager), sets `[+0x38]=1` when any definition entry has flag byte `+0xa4 & 4` set, and calls
  `0x143399d20(object_info)` (spline-related tables at `+0x240`).
- FeedbackLoops lookup `0x14456f520(config, sequence_type edx, slot r8d)`: walks `config+0x20` map
  (`byte +0x19` sentinel, key `+0x1c`, value `+0x20` definition index; `edx` is compared against `+0x1c`),
  indexes definition array `[config+0x30..+0x38]` and returns `[definition + 8 + r8*8]` for `r8 <= 2` (Loop0/1/2),
  else null. This is the 117 equivalent of 1800 `0x14402d800`.
- Loop progression state machine `0x144576a50(rcx=state, rdx=&current_seq, r8=&loop_index, r9=&request_seq,
  stack=has_pending)`: `request = *r9`, `loop = *r8`; with `request == -1` and `(loop & ~2) != 0` it waits
  while `[state+0x28]` exists, `[loop_def+0x48] != 0` and `loop != 3`; on a new request it switches
  `*rdx = request`, sets `*r8 = 0`, `*r9 = -1` when `loop` is 2/3, or sets the loop index 1/2 depending on
  `has_pending`; with the same sequence or no request: loop 0 -> 1 (or waits with no pending), loop 1 ->
  2 when pending, loop 2 -> 3 when pending else 0, loop 3 waits; returns nothing. Wrapper `0x144576840`
  calls it and, when the sequence changed, pops the pending request node from `[state+0x10]` and updates
  `[state+0x18]`, `[state+0x30]`.
- Per-object feedback update function `0x144576c00` (calls `0x144576840` at `0x144576e13`/`0x144576ed5`/
  `0x144577673`, `0x14456f520` at `0x144576e26`/`0x144576f36`/`0x144577691`, track creation `0x14456e420`
  at `0x144576f9e`/`0x14457745b`/`0x144577706`, and TickFeedback `0x1445755d0` at `0x144577617`/`0x1445777b6`):
  selects the loop via `0x14456f520` for the current sequence type `+0x60` / definition `+0x64`; if a track
  exists, applies request progression (`0x144576840`), stops/recreates the track on sequence/loop change,
  computes the time offset and calls TickFeedback; if no track exists and a loop is selected it creates one
  with `0x14456e420` and primes event offset with `0x144575e00`.

- Installed FeedbackDefinition reader `0x152150260`: reads `FeedbackConfigs` through generic list reader `0x144579830`
  and `ValidSequenceIDs` through `0x1404ffc50`, sets byte `+0x38=0`. Its FeedbackConfigs list element reader
  allocates a 0xa8-byte config at `0x1521882c8..0x1521883a0` with vtable `0x1457c4e98` and engine constructor
  defaults (PROVEN at `0x152188367..0x152188397`): `+0x90=0`, `ActorCount +0x94=1`, `MaxActorCount +0x98=1`,
  qword `+0x9c=100` (CreateChance `+0x9c=100`, RenderFlags `+0xa0=0`), flags byte `+0xa4 = (&0xc2) | 2`;
  then calls the installed config reader `0x14456edb0` at `0x1521883ba` / `0x152188409`.
- Track create/init `0x14456e420(rcx=loop_or_config, rdx=?, r8=placement/update struct, r9d=id)`:
  allocates the 0xc8-byte state from the manager pool (`[manager+0x13b8]`), sets vtable `0x1457c47c0`,
  zeroes `+0x08..+0x50` / `+0x58..+0xc4`, copies the 0x28-byte update/placement block `r8` to `+0x58..+0x80`
  (host object, actor/object pointers, event-state pointer, cursor), stores the loop/config in `+0x50` and
  `r9d` in `+0xc4`, calls reset `0x144575bf0`, invokes host vtable `+0x30` (DefaultState applier), synthesises
  and compiles the initial fade show element (same code as loop start at `0x14456e600..0x14456e736`), then
  compiles the loop's ElementContainer and stores success at `+0x88` (continues at `0x14456e736`).


### 12.5 Viewer reader completeness (installed 117)

- `app/engine_runtime.py::feedback_config_defaults` reads the constructor defaults at run time from the installed
  executable with checked instruction bytes: ActorCount 1, MaxActorCount 1, CreateChance 100, RenderFlags 0
  (1800 `0x144039450`/`0x14403945a`/`0x144039464`; 117 `0x15218836d`/`0x152188377`/`0x152188381`).
  `feedback_actors.read` fills absent tags from them, resolves `MaxActorCount = max(ActorCount, MaxActorCount)`,
  and `plan` skips `MainObject` configs.
- Show/hide `TimeOffset` is ported into `Step.delay`/`prior_visible`: the event fires at `cursor + TimeOffset`
  ms while the cursor advances the fade duration; `Timeline.delta` keeps the previous visibility during the delay
  and starts the 1,000 ms fade ramp at the event time. A `TimeOffset` longer than the 1 ms cursor advance of
  FadingMode 0/1 lies in the next step and is still reported as an open limitation.


`app/feedback_actors.py` now keeps every field the FeedbackConfigs/config readers read even where no runtime
consumer is decoded yet: `Config.description`, `asset_group_names`, `main_object`, `max_actor_count`,
`create_chance`, `bone_link`, `render_flags`, `ignore_root_object_xz_rotation`, `is_always_visible_actor`,
`apply_scale_to_movement_speed`, `ignore_force_actor_variation`, `ignore_distance_scale`, plus
`Document.valid_sequence_ids` from `FeedbackDefinition/ValidSequenceIDs` and the previously parsed
`global_unit`. Existing timeline behaviour and viewer choices are unchanged (the viewer still uses the lower
actor bound and work-else-default preview), and `test_feedback_actors` still passes 78 tests.

## 13. Viewer port, phase 3 (2026-12-21): Anno 1800 plays the decoded rules

`feedback_actors.plan` (§11) was used for Anno 117 until `feedback_spawn_117.py` replaced it. For 1800
`AssetBrowser._feedback_plan` uses:

| File | Responsibility | Engine |
| --- | --- | --- |
| `feedback_constants_1800.py` | the numbers, read from the installed exe with their instruction bytes checked; one NOT FOUND = older plan, logged | planner constants |
| `feedback_motion.py` | walks and turns as timed pieces | `0x141c17090`, `0x141c16820` (`ForcePrimitiveMovement`) |
| `feedback_compile_1800.py` | one pass of a loop: pieces, events, barriers | `0x14402dfa0` and the element classes |
| `feedback_spawn_1800.py` | who is spawned, Loop0/Loop1, barriers between actors, the recording | `0x140ed4ab0`, `0x144033e10`, `0x144032ed0` |
| `feedback_state_1800.py` | the state an asset shows and its forced actor | `0x140d57080`, `0x140c0fe70`, `0x14108b430` |
| `feedback_sources_1800.py` | lengths from the actor's `.ifo` (`0x140ca9660`), movement from its asset | |
| `feedback_timeline.py` | the record a package node carries, and its playback | |

PROVEN and now played (addresses in the modules):

- Movement: acceleration, braking, rounded corners (`TurnRadius`, `CurveSegmentDensity`), start turn, end turn; two
  walks that follow on are one path. No matching of clip speed to walking speed: the engine has none.
- Spawn: `rng(100) > CreateChance` skips; a random entry of the actor list; `DefaultActorVariation` forces one.
- Barriers: an actor waits until every barrier element with that id, in every state of the object, is reached.
- Clips: a sequence starts at 0 when it is set and is not restarted by the same number unless `ForceSequenceRestart`;
  cross-fade 166 ms (`0x140ed768c`).
- Cross-fade (`0x141dbc810`): a clip rises from the floor weight (1/1024, `0x141dbc9d1`) to 1; once replaced it falls
  from the weight it had. A sequence that does not loop and is replaced exactly at its end is cut (`0x141dbc967`).
  `clip_crossfade.py` does this also where the recording repeats.
- End of a walk without a given heading: the actor turns to the last leg of the raw path, also when the planner dropped
  that leg (`0x14402ee50`, `0x141c18a10`).
- Fades: opacity runs straight for 1,000 ms. Shadows of see-through objects are dithered (model_footer.fxh psShadow,
  `DitheredClip`). The colour pass is APPROXIMATE: the shipped one blends with alpha, the viewer dithers.
- Work also shows on the work area of a mine or river building (`0x140c1dce0`, `0x14026c1f0`, `0x140d57260`).
- `HeightAdaptationMode`: §15; the preview's ground is flat, at the height the Ground slider gives it.

Viewer choices: a recording of at least 120 s or at most 40 passes that then repeats (`PREVIEW_MS`, `MAX_PASSES`).
The random numbers are the game's own (§16).

PROVEN (2026-12-24): a new actor is visible, at full size and not see-through, until its first loop says otherwise. 1800
`0x140ed45f0` ends with `+0x44 = (+0x44 & 0xcc) | 0xc` (4 = visible, 8 = apply the start state) and `+0x24 = 0xffff`; 117
`0x143c299d0` does the same and sets a third fade byte (+0x26). So an actor that starts hidden with a fade is there for the
first second, before a `Scale` element made it smaller. Viewer choice (`crowd_start.py`): a building opens at the first
second at which most of its people are there and still are a second later. Until then 75 of 1,465 files of 1800 and 2 of
1,196 of 117 opened in that first second, for example `christmas_carousel` with its visitors twice as large.

That a building works at all is a viewer choice too; a shipyard, for one, does so only while it builds a ship
(`0x140d56b36`). Actors that meet at barriers are recorded up to `MEETING_MS` for a common repeat; without one they all
jump at the same time.

MEASURED over all 2,015 1800 objects with a `.fc`, planned with real lengths, movement and states: no errors, 20,660
actors, 2,737 of them moving. 593 objects show Work, 1,422 Default. 967 recordings jump when they repeat (random walks
do not come back to where they began). 33 actors wait for ever: 32 in `service_colony02_02.fc`, whose partners exist
only in other states, and 1 in `cultural_01_module_04_felines.fc`.

CHECKED against separate simulations written from the disassembly: 152 groups of actors stepped 1 ms at a time (at most
25 s each, two seeds) and 15,687 distinct walks, no differences.

LIMITS: the sound of a clip that plays across the repeat starts again there. The names of the states and of the
properties that make a building work are typed in the code; their tables in the exe are not decoded.

Then not done, done or decoded on 2026-12-25 (§17): the building's own animation from `MainObject` configs, the night rule
(`NightBehavior`), `RenderFlags`. Anno 117's planner and spawner: `feedback_spawn_117.py`, `feedback_compile_117.py`.

## 14. Anno 117: the height of a dummy (2026-12-21)

Addresses are those of the older Anno 117 build (SHA-256 `12C74B5C...`) unless marked *installed*, which is `tools/Anno117.exe`. Code: `feedback_spawn_117.stand`,
`building_floor_117.py`.

**Corrected in §19 (installed exe, 2026-12-27):** the dummy reader is `0x14456d6b0`; the height apply is `0x14339d130`
(old `0x14339b8e0` lies in the `.ifo` shape reader `0x14339b570`); flags `0x81`/`0x3bf` are at `0x145725654`/`0x145725658`;
the flag bits 8/9 test is `0x142d28c14..0x142d28c38` in `0x142d289d0`; the floor query is `0x142d262b0`; the sampler is `0x1433a0520`
and the `-5` compare is `0x142d26521..0x142d26524` (constant `0x146324980`). Old addresses `0x142d27300`, `0x142d24be0`,
`0x14339ecd0`, `0x14244d9d0` and `0x143c2c140` do not belong to these steps in the installed exe. `RenderFlags` bit 0 is no
longer INFERRED: see §19.1-19.2. Shipped census there: 1,292 `.fc`, 55,444 dummies (not 1,293 / 55,527).

PROVEN, `HeightAdaptationMode` (dummy `+0x38`, read by `0x144568ff0`, applied by `0x14339b8e0` when an actor is placed):

| Mode | Height | Viewer |
| --- | --- | --- |
| 0 | object + y | the same |
| 1 | ground + y (flags `0x81`: no building floor) | the same on flat ground |
| 2 | ground or building floor, the higher one, + y (flags `0x3bf`) | `building_floor_117` |
| 3 | max(ground, object + y) (flags `0x81`) | the same on flat ground |
| 4 | the dummy's transformer, mode 1 without one | the same on flat ground (see below) |

PROVEN, the building floor (`MeshHeightmap` of the `.ifo`):

- Flag bits 8 and 9 (`0x142d27300`) ask for it. They demand the asset's `Blocking` switches
  `ProvideLocalHeightForFeedbackLayer` and `ProvideLocalHeightForStreetLayer`; an object without `Blocking` gives none.
- It counts only inside the rectangle around all `BuildBlocker`s of the object (`0x142d24be0`, box `0x14f167270`, built by
  `0x14229d4c0`). A grid that reaches further is ignored there.
- Sampling `0x14339ecd0`: bilinear, neighbours held at the edge. A cell without `Height` is -5 (`0x14244d9d0`), and
  exactly that value means "no floor" (*installed* `0x142d2634c`, where the viewer reads it).

Mode 4: `walking_unit_01_13` of `residence_tier03_estate02.fc` and of its moss skin are the only shipped ones, both with
`Transformer/Flags` 8. That branch of `0x142421c40` takes the height from `0x143c2c400` (-> `0x1509c6cd0`, flags `0x81` at
`0x145775318`: no building floor), so on flat ground it is mode 1.

Groups: a 117 walk may go to a dummy of a group (`0x144570e20`). Those dummies now follow the same rule; before, only
the named ones did.

MEASURED on all 1,293 shipped `.fc`: 11 use mode 2, 7 of them have a floor. 2 of 55,527 named dummies stand higher than
before, by 0.04 and 0.06 (`field_hemp.fc`). 8 walks in 4 files (wheat and oats fields) go to group dummies that were
below the ground. Planned through the app in the Work state, workers there stood too low by up to 0.59 (DLC wheat), 0.58
(DLC oats), 0.34 (wheat) and 0.13 (oats); now none is more than 0.002 below the ground.

LIMITS: the viewer takes the `Blocking` switches as on. They are by default; the one asset that turns them off is an
editor placeholder (GUID 153981). `RenderFlags` is the config's `+0xa0` (PROVEN, reader
`0x14456a6f0`), and `0x143c2b550` returns its bit 0; it is slot `+0x78` of the class whose slot `+0x8` places the actors
(`0x143c2c140`). INFERRED: that the bit turns the modes off as in Anno 1800 (its caller was not traced). It changes
nothing today: 405 shipped configs set it, none of them names a dummy that mode 2 or 3 would move.

## 15. Anno 1800: the height of a dummy (2026-12-22)

Addresses are those of `Anno1800.exe.bndb`. Code: `feedback_spawn_1800._stand`, `building_floor_1800.py`.

PROVEN, `HeightAdaptationMode` (dummy `+0x58`, read by `0x14402c4d0`, applied by `0x140cad270`, called from `0x140ed69a0`):

| Mode | Height | Viewer |
| --- | --- | --- |
| 0 | object + y | the same |
| 1 | terrain + y (`0x140cad694`) | the same on flat ground |
| 2 | terrain or building floor, the higher one, + y (`0x140cad5da`, sum at `0x140cad67c`-`0x140cad680`) | `building_floor_1800` |
| 3 | max(terrain, object + y) (`0x140cad5c6`) | the same on flat ground |
| 4 | the dummy's `Transformer` (`+0x50`), mode 1 without one (`0x140cad33d`) | the same on flat ground |

PROVEN, the building floor (`MeshHeightmap` of the `.ifo`, read by `0x140ca9660` into the object info's `+0x3e8`):

- `0x14028a230` takes the highest floor under the point, never less than the terrain. Mode 2 passes 0 as its last
  argument, so no switch of the asset is asked.
- It counts only inside the rectangle around all `BuildBlocker`s (info `+0x80`; rounded out to whole tiles by
  `0x140c11c60`). All 355 aligned grids need no rounding; of 377 shipped, 17 have no blocker and 5 are off the half tile,
  none of these 22 with a mode 2 dummy.
- Sampling `0x140c11790`: bilinear, neighbours held at the edge; a result of exactly -5 (`0x140c11ad7`) means "no floor".
- Under water `0x14028a230` can raise the point to the water level. The preview has no water there: NOT DONE.

PROVEN, the `Transformer` block matters in mode 4 only (`0x140cad4a6` -> `0x141e009f0`). It replaces the object's height by
the terrain's under the dummy (flag 8) or under its box (flag 1), so on flat ground it changes nothing. The 6 shipped
mode 4 dummies are all `FireDummy_10` of tier 5 residences, used while a building burns.

The modes are skipped, and the plain y is used, when `RenderFlags` bit 0 is set, when the config has a `BoneLink` (all
1,552 configs of the files with mode 2 or 3 say `NoLink`), or when the owner has component `0x16f` (`0x140ed6cc0`; its
actors are attached to it. INFERRED: moving carriers, not buildings).

MEASURED on all 103 shipped `.fc` with mode 2, every state, planned through the app: 9 of 873 actors stand or walk to a
higher place than before, each in another building.

- Up to their floor: harbor_09_03 and harbor_09_colony01_01 (0.115), mining_04 (0.053), mining_02 and mining_colony01_03
  (0.014).
- Above their floor: heavy_07 (by 0.217), workshop_02 (0.148), and by about 0.06 mining_colony01_01 and
  mining_colony03_01. Their dummies already hold the floor's height and the engine adds it again. Kept as the exe does
  it; NOT CHECKED in the running game.

---

## 16. Random numbers (2026-12-22)

PROVEN, each game in its own exe (117 addresses: analysed copy; the viewer reads the installed one). Code:
`feedback_random.py` (shared generator), `feedback_random_1800.py`, `feedback_random_117.py`.

- **There is no value per object.** One mt19937 belongs to the feedback manager; its constructor (1800 `0x14402abf0`,
  117 `0x1445679b0`) seeds it from the clock in whole seconds (`0x14402ae41`, `0x144567be6`). All objects draw from it in
  turn, so people differ each session. The viewer does the same: one generator per game and app run; an object keeps the
  numbers of its first plan while the app runs, so a moved ground or the animation report does not roll them again.
- Whole number below n: 1800 `0x140cdaa00`, remainder of a draw, drawn again in the last incomplete round, no draw for
  n = 1. 117 `0x142262150`, upper half of draw x n, drawn again when the lower half is below 2^32 mod n; draws for n = 1 too.
- Part of one: 1800 `0x141e20bb0`, float(draw) / 2^32; 117 `0x144568370`, (draw >> 8) / 2^24.
- Per actor both games draw one more part that never refuses anybody (skipped for MainObject and IsAlwaysVisibleActor).
- 117 sequence event (`0x14456e340` -> `0x144975b50` -> `0x144976980`): a whole number below 1,000,001 seeds a RANROT-B
  generator of 17 words (`0x1482d9ed0`, step `0x1482e3ef0`); its first value in 1,000,001 steps, times the sum of the
  weights, picks the first entry whose running sum reaches it.
- DIFFERENCE: the engine picks an actor's asset when it creates the actor, the viewer while it plans it. The draws are
  independent and uniform, so only the order differs, not the chances.
- 117's per-model number (clothing, windows) and 1800's (windows, `VariationEnabled` props) come from scrambled memory
  addresses, not from this generator: `model_random.py`.

## Anno 117 `.fc` files read three ways (2026-12-24)

Every tag in the 1,292 shipped files, against what the exe's readers take and what the app reads. No file failed; 227
different tag paths, 8,934 configs, 24,430 loops, 85 splines.

- **CORRECTED 2026-12-27 (§19.1):** a dummy's shipped `Transformer` (27,519) IS read into dummy `+0x30` in the installed
  exe, not ignored. `0x15214d1b0` (installed) in its streaming path (`tree+0x91 == 0`) uses the tag `Transformer` (11 chars,
  0x14556a008; read at `0x15214d2bd`) and `0x142422d20` reads `Flags` (+0) and `Pivot` (+4); its other (`tree+0x91 != 0`)
  path uses `Transform` (9 chars, `0x15214d1d2`). Dummy reader `0x14456d6b0` (installed; old `0x144568ff0`); spline reader
  `0x15214dac0` (installed; old `0x151e8b7a0`).
- Read by the engine and not used by the app: a dummy's `Orientation` and `Extents` (both read by `0x14456d6b0` and used
  by dummy-attached effects, §19.4; not by feedback standing), a dummy's `Transformer` (mode 4), a spline's `Closed`
  (**NOT read at all** in 117: the spline record has no such field, §19.3), `AssetGroupId` (0 in every file).
- For the game's editor only: `ActorNames`, `IdCounter`, `AssetGroupNames`, the `*DummyId` fields, `SegmentLength`.
- Elements by type: 0 49,941; 1 22,614; 2 826; 3 5,116; 4 288; 6 16,945; 7 1,145; 9 218; 10 9; 11 394; 12 18,815. None of
  type 5, 8, 13, 14 or 15.

## 17. The building's own script, night, hidden actors, placement flags, thinning (2026-12-25)

Each rule was read in each exe on its own; both games came out the same unless said. 117 addresses: analysed copy.

**The building's own script (`MainObject`, 423 configs of 1800, 5 of 117).** PROVEN: no actor is made; the object's own
component plays the loops (1800 `0x140ed45f0` -> slot +0xd8 `0x140ed6af0`, class table `0x145134230`, sequence `0x140ed81c0`
-> `0x1410696c0`, `0x140ca88c0`; 117 `0x143c2c2a0`, table `0x145774d38`, slots `0x143c2e390`, `0x143c2e6a0` -> `0x14375b0f0`,
`0x1433939d0`). It never moves the building. While another sequence plays only the order is kept (`0x141069570`,
`0x141069150`). Now used for the sequence a building opens with: `sequence_models.scripted_sequence`,
`feedback_actors.ordered_sequences`. MEASURED: 411 of 423 files of 1800 open as before, 12 change (harbor_07 and its two
colony kinds and camp 3000 -> 1000; basin_stage_01 and monument_01_01/_02/_03 1000 -> 3000; 3rd_party_07_platform_01 and
monument_01_04 3000 -> 0; institution_03 1000 -> 0; specialist_01 1000 -> 1005). NOT DONE: a script that changes the
sequence while it runs is shown by its first lasting one; objects inside a scene still open by the older rule.

**Night.** PROVEN: `FeedbackController/NightBehavior` of the building (HideAll, HideRand, HideNone) and the actor's own
`UnitNightBehavior`. Once per actor and tick (100 ms): out while `least + (1 - least) * day > lot`, the lot being the
remainder of the actor's address by 37, over 37; HideAll takes least 0 and counts the day double; the opacity goes by 15 of
255 a tick. 1800: tick `0x140d55c80` -> `0x140ed4fb0`, asset `0x14200ed90` +0x16, least +0x624b4 (`0x1408f6b20`, reader
`0x142239647`), day `[0x1462d6e38]-8` +0x40 (`0x14f466d40`) **[Job 185, confirmed 2026-12-29: `0x140ed50bc` load, `0x140ed50c8 add rax,-8`, `0x140ed50ef movss xmm2,[rax+40h]`; see "Job 185".]**, names `0x1452d0f30`, `0x1452d1df8`. 117: tick `0x143720020`
(looks 100 ms ahead) -> `0x143c2a420`, `0x142cfc6f0`, asset `0x1429f8600` +0x16, unit slot +0xe0 `0x143c298c0` (1 only at
night, 2 only by day, 3 always), least session +0x6400 (`0x142cfbc70`, reader `0x14291aab0` +0x18), day
`[0x147469418]-8` +0x4c, names `0x1456530f0`. Built: `night_people.py`. MEASURED in the app: 117 small_bathhouse_01 17 -> 0,
coast_oysters 31 -> 13, theatre_01 96 -> 96; 1800 production_colony02_26 35 -> 4, monument_05_01 137 -> 134. LEFT OUT: people hidden by
a volcano or a threat (117 area +0x1fb), quests that overrule a building (117 +0x2a). UNKNOWN: whether audiences in the
stands and `Performers/NightBehavior` follow it.

**Who cannot be seen cannot be heard.** PROVEN: the tick asks each actor for its opacity (script x night x distance) and only
above 0 keeps its sounds on: 1800 `0x140ed7450` -> `0x140c54270` -> `0x141c59700`; 117 `0x143c2d840` -> `0x143267170` ->
`0x1422e3aa0` -> `0x1424cd9c0` (graphic object +0x44 bit 11, looped sounds `0x14a8cc5f0`), off after 100 ms without it
(`0x143266f70` -> `0x1424cda50`). The same step asks for a squared distance to the listener of at most 6400 (80 m). Built:
`actor_sounds.Acted`, `sequence_sounds.PlaybackClock.gone`. NOT DONE: the 80 m, as the app has no falloff by distance.

**`RenderFlags`** (config +0xb4 in 1800, +0xa0 in 117). PROVEN, 1800 `0x141ca40f0`, 117 `0x1424aae60`: `flags & 5 == 1` adds
the terrain's height; `flags & 0x18` floats on the waves (1800 `0x141ca4660`, 117 `0x1424ab3d0`); else bit 2 tilts by four
terrain probes at the box corners, smoothed over time (`0x141ca5330`, `0x1424abec0`); else bit 1 tilts to the terrain's
normal; 1800 bit 23 keeps y at or under the water. CARRIERS: 8 in 117: the boat of coast_mackerels and coast_sardines;
8 in 1800: 8 configs (small ship, narwhals, nets, planks); 3 in 1800: 284 configs (animals, residents, workers). NOT DONE:
waves; the preview's ground is flat and its water still, so both leave everything as it is. Slopes are now decoded for
1800 (`ANNO1800-OBJECT-STATE-MAP.md`, E2): terrain-normal quaternion and four-corner probe smoothing with the
quaternion product `Q * R`; wave path `0x141CA4660` remains.

**What stands on the water** (2026-12-26). PROVEN in each game on its own: `MeshPlacement` in the `Mesh` of an asset, else of its template
(default `Default`), is one of seven names: 0 Default, 1 OnTerrain, 2 OnTerrainPhysics, 3 OnTerrainSlope, 4 OnWater, 5 OnWaterSlope,
6 IgnoreTerrain. Only 4 and 5 get the height 0, that of the water; 6 keeps its height, all others that of the terrain. 1800: names
`0x1452d0830`, read at `0x1422b2729` into +0x12, used at `0x140cb89c8`-`0x140cb89e1`; 117: names `0x145657f68`, read at `0x1429afb53`
into +0x12, used at `0x1431845de`-`0x1431845ee`, and `0x143760830` answers only "is it 4 or 5". CARRIERS: 98 `.cfg` files in 1800
(ships, fish, wrecks, ice), 34 in 117. Built: `rust/files/src/on_water.rs`, `Catalogue::is_on_water`; a show on such an object throws up
water and splinters instead of dust (`rust/effects/src/wet.rs`).

**Debris that falls into water.** PROVEN: each game throws small pieces where something is destroyed (1800 `0x141e81f40`, debris01-05 by
the table `0x145207dc0`; step 1800 `0x141e82870`, 117 `0x1425b16a0`). In every step the corners are held against the terrain; a hit harder
than 3 marks the piece (2). With no corner in the ground, the water height above its place (1800 `0x141d17d20`, 117 `0x142354090`) and
falling (vertical speed below 0) marks it as gone under (0x14: 1800 `0x141e835c7`, 117 `0x1425b22b8`). Then one of five files is started
once at its place, by lot: dust for mark 2 (1800 table `0x145207cb0` at `0x141e83bc2`, 117 `0x145596908` at `0x1425b281f`), a splash for
mark 4 (1800 `0x145207cd8` at `0x141e83c63`, 117 `0x145596930` at `0x1425b29dd`). As shipped the splashes show nothing: those of 1800 name
`data/graphics/effects/event_sessions/water_splash.cfg`, which is not there, and splash01.cfg of 117 has an empty name. What a shot
into the water shows instead: 1800 `military/explosions/water_impact_01.cfg` (`AnimalFrightAdditionalWaterCfg` of the balancing), 117
`library/effects/water/impact_splash_radial_01.cfg` (`ImpactEffects/Water` of the projectiles).

**Config switches** (1800 +0xb8, 117 +0xa4): bit 0 MainObject, 1 IgnoreRootObjectXZRotation, 2 IsAlwaysVisibleActor,
3 ApplyScaleToMovementSpeed, 4 IgnoreForceActorVariation, 5 IgnoreDistanceScale. PROVEN: bit 3 becomes the actor's +0x44
bit 4 and multiplies the walking speed by the size (1800 `0x140ed6f40`, 117 `0x143c2d2b3`, `0x143c2e272`); the app does this for
both (`feedback_spawn_1800.Track.mover`). NOT FOUND: a reader of bit 5 (6 configs in both games: market animals and two heavy
modules), so nothing is done with it.

**Thinning by distance.** PROVEN, 1800 `0x141864f40`, 117 `0x143e2e500` (installed build of 2026-12-26; `0x143e2ae90` before): each actor has its own reach between ClipDistanceMin and
ClipDistanceMax by its address (the lot above) and is gone beyond it; over the last FadeRange its share falls (on the squared
distances); while the share is at least 0.8 (a double, 1800 `0x14550d9d8`, 117 `0x146323f60`) its opacity rises by 30 of 255 a tick,
else it falls (1800 `0x140ed4fb0`, 117 `0x143c2da90`). The distance is that to the box of the building in its own space, squared, times
the factor of the camera, so all at one building have the same (1800 `0x140d560a0`, +0x44; 117 `0x143724240`, +0x64). The kind is
`Mesh/LocalFeedbackObjectSizeCategory` (default Person); who is always visible counts as HugeVehicle (kind 3). Classes and distances: `ClippingInfos` of asset 2002022 by quality level (people 100-110 m, carts
120-150 m, small animals 50-55 m in 117 and 25-30 m in 1800 at the highest). Built 2026-12-26: `rust/files/src/people/reach.rs`,
`rust/app/src/figure.rs`; shows, films and an open model keep everybody; off with `--still people`.
Who is not seen begins no sound, and a sound that runs goes on: the loop over the actors leaves out whoever's whole opacity (own, state and
distance multiplied) is not above 0 (1800 `0x140d55e08` in `0x140d55c80`, 117 `0x143723b24` in `0x1437238a0`), and with them the call that
starts a waiting sound (1800 `0x140ed74a9` in `0x140ed7450`, bit 0 of +0x150; 117 `0x143c30f3d` in `0x143c30eb0`, bit 0 of +0x178).
The quality level: names in the order Low, Medium, High, VeryHigh, UltraHigh (1800 table `0x1450ec5c8`, 117 `0x145673ae0`). The
distances of the chosen level are copied by `0x14f677d10` in 1800 (called at `0x140ee80c1`; level byte +0xB of the preset object
`[0x1462BC270]`, ViewDistance = entry 11 of the option table `0x145f046a0`; 5 and more count as 0; 4 kinds, stride 0x2c, to +0x6cf90 of the
settings) and by `0x150cd4830` in 117 (called at `0x143c4cbf1`; `[0x1472E6638]`+0x44 preset, records of 0x1c from +0x48, byte 8 = ViewDistance
by the name table `0x146bdb240`; the same limit of 5; to +0x16268). A number that the asset leaves out comes from `properties.xml` (1800
`0x142066c90`, 117 `0x142908870`). CHECKED 2026-12-26 by a test with the files of each game: 93 actors of `monument_05_01.cfg` (1800) and 73
of `theatre_01.cfg` (117) are all there up to 96 m; at 98 m 87 and 69 are left, at 100 m 69 and 55, at 102 m 49 and 39, at 104 m 32 and 25, at 106 m 12 and 10, from 108 m on none.

---

## 18. Anno 1800 job 2: host UTN/UUC, track, queue, loop repeat and the two-minute question (2026-12-27)

Read in the installed Anno 1800 executable (`Anno1800.exe`, 430,808,600 B, 2026-11-26; `tools\Anno1800.exe`
has the same size and bytes at every address quoted below). All claims are **PROVEN** by disassembly
(`tools\dev\anno_research.exe 1800 code/bytes/slots/short`) unless marked **INFERRED**, **VIEWER** or
**NOT FOUND**. Quoted bytes start at the stated address.

### 18.1 Host classes UTN and UUC, and "objects inside a scene"

Two owner tables share 21 of their 33/30 slots (the slots the track runner uses are the same):

| slot | UTN vtable `0x145133ff0` | UUC vtable `0x145134330` |
| ---: | --- | --- |
| 0 | `0x140ed6950` dtor | `0x140ed4500` dtor |
| 1 | `0x140ed69a0` dummy lookup, applies `HeightAdaptationMode` via `0x140cad270` | `0x140ed6140` raw dummy position; no height mode; its placement path calls slots 24/25 (pure abort in UUC) |
| 2 | `0x140ed62e0` dummy group | same |
| 3 | `0x140ed65c0` spline by name | same |
| 6 | `0x140ed52a0` DefaultState applier | same |
| 7 | `0x140ed45f0` actor create | same |
| 8 | `0x140ed57e0` placement with `StartDummyGroup_%d` | same |
| 9 | `0x140ed6cc0` component `0x16f` test | `0x1400783c0` return false |
| 10 | `0x140ed5a30` way-step/barrier notify | same |
| 14 | `0x140ed6cf0` debug name from object info +8 | `0x144033870` `"Unknown FeedbackObject. GetDebugName() not implemented"` |
| 15 | `0x140ed5d70` config `RenderFlags +0xb4 & 1` | same |
| 16 | `0x140ed59c0` enqueue a request to every track | same |
| 21/22 | `0x140ed5d00` / `0x140ed60c0` flush pending requests | same |
| 24 | `0x140ed6ba0` position from object component `+0x58` | `0x1443d7da0` pure-virtual abort |
| 25 | `0x140ed6be0` object `f[+0x58+0x4c]` | `0x1443d7da0` abort |
| 26 | `0x140ed6ae0` `q[q[+0x58]+0x30]` (object info) | `0x1443d7da0` abort |
| 27 | `0x140ed6af0` MainObject script wrapper | `0x1443d7da0` abort |
| 29 | `0x140ed6c00` component `0x152` int `+0x10` else -1 | `0x140069630` return -1 |

- **UUC is only the base-construction stage; it is never a live host.** The only constructor/builder,
  `0x140d56500`, sets the UUC vtable transiently (`0x140d565f2: 48 8d 05 37 dd 3d 04` -> `0x145134330`,
  stored at `0x140d565f9: 49 89 04 24`), initializes the fields, then overwrites it with the UTN vtable
  (`0x140d56650: 48 8d 05 99 d9 3d 04` -> `0x145133ff0`, stored at `0x140d56657: 49 89 04 24`). UUC cannot
  run a track: its slot 26 (asked by the spawner at `0x140ed4b80` for object info) is the pure-virtual abort
  `0x1443d7da0` (`48 83 ec 28 e8 ef ff ff ff ...`), and slots 24/25 are the same abort.
- **UTN is the concrete host.** `0x140d566dc: 48 8b 45 08 48 89 41 58` stores the owning game object
  (`component + 8`) in UTN `+0x58`; slots 9, 24-27, 29 read that pointer. `0x140d56576..0x140d5658e` takes the
  object's `FeedbackDefinition` from object info `+0x340` and skips when its config vector is empty;
  `0x140d566ea: e8 c1 e3 17 00` calls the spawner `0x140ed4ab0(UTN, FeedbackDefinition)`. After spawning, if
  a start state must be applied, `0x140d567c8: ff 90 80 00 00 00` calls owner slot 16 with
  `(sequence type, time, 0, ...)`, which queues the request on every track.
- **Objects inside a scene:** one UTN belongs to one live feedback component / one game object (`+0x58`), and
  its tracks are the pointers in `owner+0x28..+0x30` (ticked by `0x140d55c80` -> `0x140ed4fb0`, which loops
  that list and calls `0x144033e10`). There is no scene-level host, shared track or shared loop clock in the
  engine: separate game objects each get their own UTN, track list, actor states and clocks. A CFG `FILE`
  child inside another package is not a game object and has no feedback component of its own. Mapping this to
  the viewer's synthetic multi-object scene is **INFERRED** (the viewer's "scene" does not exist in the exe).

### 18.2 Spawner and the track object (`0x140ed4ab0`)

The spawner allocates one `0x78`-byte track per spawned actor (per config; `0x140ed4ab0` from
`0x140d56500`; also called from `0x140d558a0` / `0x140d56e50` on component events). Key stores:

- `0x140ed4d47: 48 8d 05 aa 58 5c 04` -> vtable `0x14549a5f8` at track `+0x00`;
  `0x140ed4d51: 48 8d 5f 40` -> embedded queue at track `+0x40`;
  `0x140ed4d5a: 48 8d 05 27 5a 5c 04` -> queue vtable `0x14549a788` at `+0x40`.
- `0x140ed4d71: e8 f2 0b 50 03` allocates the 32-byte queue sentinel; `0x140ed4d7d: 48 89 43 08` stores it
  at track `+0x48`; `0x140ed4d81: 48 89 73 18 c7 43 20 ff ff ff ff c7 43 24 03 00 00 00` sets track
  `+0x58 = 0`, `+0x60 = -1` (no sequence yet), `+0x64 = 3` (sentinel loop index).
- `0x140ed4d93: 48 89 73 28` clears track `+0x68`; `0x140ed4dcb: 48 89 5f 38 48 89 5f 68` sets track
  `+0x38` and `+0x68` to the config; `0x140ed4dd4: 4c 89 7f 18` sets track `+0x18` = owner UTN;
  `0x140ed4dd8: 44 89 67 08` sets track `+0x08` = actor index.

| track offset | size | content |
| ---: | ---: | --- |
| `+0x00` | 8 | vtable `0x14549a5f8` (dtor `0x144033d10` destroys actor/state/queue) |
| `+0x08` | 4 | actor index `0..count-1` (also the `StartDummyGroup_<index>` number) |
| `+0x10` | 8 | feedback manager (RNG pointer `manager+0xc`, state allocator `manager+0x13b8`, event pools `manager+0x1398..+0x13b0`, track pool `manager+0x13f0..`) |
| `+0x18` | 8 | owner UTN |
| `+0x20` | 8 | actor object, created lazily by tick through owner slot 7 (`0x140ed45f0`) |
| `+0x28` | 8 | current state object (`0xc8` bytes, see 18.4), created by `0x14402cda0` / tick |
| `+0x30` | 8 | current loop definition (Loop0/1/2 object), or 0 |
| `+0x38`, `+0x68` | 8 each | config (same pointer) |
| `+0x40` | 0x30 | queue: `+0x00` vtable `0x14549a788`; `+0x08` sentinel; `+0x10` count (qword); `+0x18` = track `+0x58`; `+0x20` = track `+0x60`; `+0x24` = track `+0x64`; `+0x28` = track `+0x68`; `+0x30` = track `+0x70` byte |
| `+0x58` | 8 | time (int64) of the request last popped from the queue |
| `+0x60` | 4 | current FeedbackSequenceType (int32; initial -1) |
| `+0x64` | 4 | loop index (int32; 0/1/2, initial and sentinel 3) |
| `+0x70` | 1 | queue flag byte (initial 0; copied from a popped node's `+0x1c`) |

### 18.3 Request queue and the loop-progression machine

A queue node is 32 bytes: `+0x00` next, `+0x08` prev, `+0x10` int64 time, `+0x18` int32 sequence type,
`+0x1c` byte flag. Enqueue is `0x144033a30(track+0x40, seq, time, flag)` called by owner slot 16
(`0x140ed59c0`, for every track in `owner+0x28..+0x30`) and by the flush `0x144035150`:

- Queue empty (`0x144033a47: 4c 8b 51 10 8b 41 20` count and current seq): if current sequence equals
  `seq`, return; else append a node. Payload copy `0x144033a9b: 0f 10 45 f0 0f 11 40 10` (16 bytes:
  time, seq, flag).
- Queue non-empty and current seq != `seq`: if the tail node's flag byte `+0x1c` is non-zero append a new
  node, else overwrite the tail node's time/seq/flag in place.
- Queue non-empty and current seq == `seq`: if tail flag != 0 append; else if count > 1 overwrite the tail;
  else (count == 1) remove the tail node and decrement the count (a single redundant request is cancelled).

Pop/progression is `0x144033990`: it reads the first node's `+0x18` sequence type (or -1 if empty) and calls
`0x144033c00(queue, &current_seq, &loop_index, &request_seq, queue_flag_byte)`. If `current_seq` changed,
it copies the node's `+0x10` time into track `+0x58` (`0x1440339e8..9ec: 48 8b 48 10 48 89 4f 18`), the
node's `+0x1c` byte into track `+0x70` (`0x1440339f0..9f7`), decrements the count and unlinks/frees the node.
`0x144033950(queue)` is the gate: it returns true if a queued node with seq != -1 exists, or loop index is
0 or 2; for loop index 1 or 3 with no queued request it returns false for shipped configs (see below).

`0x144033c00` (`45 8b 19 45 8b 10 41 83 fb ff ...`; bytes from `0x144033c00`) with
`request = *r9`, `loop = *r8`:

1. `request == -1` and loop 1 or 3: if `config+0x60 == 0` or loop == 3, return unchanged (wait); otherwise
   go to step 2 (corrected 2026-12-27, see 18.8). `config+0x60` is the `GlobalUnitDefinition` pointer (reader `0x144037d60`, constructor
   default 0 at `0x14403944c: 48 89 6f 60`); the tag is absent in all 2,017 shipped 1800 `.fc` (§7), so
   with shipped data this branch always ends here: Loop1 without a request stays Loop1.
2. If `request == current_seq` or `request == -1` ("same/no request"):
   loop 0 -> 1; loop 1 -> 2 only if `config+0x60 != 0`, else unchanged 1; loop 2 -> 3 if
   `config+0x60 != 0`, else 0; loop 3 unchanged.
3. If `request` differs from `current_seq` and `request != -1`:
   loop 2 or 3 -> `current_seq = request`, loop = 0, `request = -1` (request consumed); loop 0 -> loop = 2 if
   the queue flag byte (`queue+0x30` passed on the stack) is 0, else 1; loop 1 -> loop = 2.

Consequences for all shipped 1800 `.fc` (`config+0x60 == 0`), starting at `current_seq = -1, loop = 3`:

- First request: loop 2/3 branch -> sequence applied, loop 0, request consumed; Loop0 is started next.
- Loop0 end: progression loop 0 -> 1; Loop1 starts and repeats (loop 1 with no request stays 1).
- A new state request while Loop1 runs: loop 1 -> 2; the request stays queued (sequence not yet switched).
  At Loop2 end the still-queued request takes the loop 2/3 branch -> new sequence at Loop0; the node is
  popped and its time/flag become track `+0x58`/`+0x70`.
- Loop2 with no new request would go to 0 (for shipped configs); Loop3 is only reachable when a
  `GlobalUnitDefinition` exists (none shipped in 1800).
- Queue check `0x144033950` bytes (`0x144033950`): `48 83 79 10 00 ... 8b 41 24 a9 fd ff ff ff ... 48
  8b 51 28 ... 48 83 7a 60 00 74 05 83 f8 03 75 03 32 c0 c3 b0 01 c3`: with `config+0x60 == 0` it returns
  false for loop 1/3 without a pending sequence, true otherwise.

Flush `0x144035150` (owner slots 21/22 `0x140ed5d00` / `0x140ed60c0` call it for every track after clearing
the owner's pending list at `+0x18`/`+0x20`): destroys the state (`0x144033d80`), clears track `+0x30`
(`0x144035168: 33 ed 48 89 6b 30`), and if `track+0x60 != -1` appends a node `{time = track+0x58,
seq = track+0x60, flag = 0}` directly to `track+0x48` queue, then sets track `+0x60 = -1`, `+0x64 = 3`
(`0x1440351e6: c7 43 60 ff ff ff ff c7 43 64 03 00 00 00`). The next pop therefore replays the same
sequence through the loop 2/3 branch from Loop0.

### 18.4 State object (`0xc8` bytes), context `+0x58..+0x88`, loop start and resets

State objects are `0xc8` bytes, allocated by `0x144035750` (pool at manager+`0x13b8`, returned states at
manager+`0x13d8..0x13e8`) and initialised by `0x14402cda0` or inline in `0x144033e10`
(`0x14403420b`/`0x144034c04`). The constructor copies the 48-byte context to state `+0x58..+0x87`, stores
manager slot 1 result (`0x140ed6dd0: 48 8b 81 40 14 00 00 c3` = `q[manager+0x1440]`) in state `+0x08`,
loop definition in `+0x50`, and the track's actor index from track `+0x08` in state `+0xc4`
(`0x14403423e` / `0x144034c37`: `89 9f c4 00 00 00`).

| state offset | size | content |
| ---: | ---: | --- |
| `+0x00` | 8 | vtable `0x14549a510` |
| `+0x08` | 8 | global feedback settings (`q[manager+0x1440]`, manager slot 1 `0x140ed6dd0`) |
| `+0x10`..`+0x20` | 24 | vector of compiled element pieces (begin/end/cap) |
| `+0x28` | 4 | loop duration in ms (int32; zeroed on loop start) |
| `+0x2c`, `+0x30` | 4 each | compiled-piece cursor index / start-ms offset (int32; zeroed on loop start) |
| `+0x38`..`+0x48` | 24 | sorted event vector `{int64 time, event*}` (begin/end/cap) |
| `+0x50` | 8 | loop definition pointer |
| `+0x58` | 8 | context[0] = feedback manager |
| `+0x60` | 8 | context[1] = owner UTN |
| `+0x68` | 8 | context[2] = actor |
| `+0x70` | 8 | context[3] = pointer to `&state+0x08` (set each loop start, `0x1440329a1: 48 89 47 70`) |
| `+0x78` | 4 | context[4] = compile cursor in ms (reset to 0 at loop start, `0x144032999: 44 89 7f 78`) |
| `+0x7c` | 1+pad | context[5] byte / padding (zeroed at creation) |
| `+0x80` | 4 | context[6] float = actor scale (`actor vt15` `0x140ed72f0` returns `f[actor+0x128]`, else 1.0f) |
| `+0x84` | 4 | context[7] dword (zeroed at creation) |
| `+0x88` | 1 | 48-byte context ends here; compile success byte, written by loop start (`0x144032aaa: 88 87 88 00 00 00`) |
| `+0x90`, `+0x98` | 8, 8 | active-event list sentinel/head and count |
| `+0xa0`, `+0xa8` | 8, 8 | way-step array begin/end (12-byte entries), capacity `+0xb0` |
| `+0xb8` | 4 | current way-step index (-1 none) |
| `+0xbc` | 4 | active way-step id (-1 none) |
| `+0xc0` | 4 | active way-step field |
| `+0xc4` | 4 | actor index from track `+0x08` (passed as 5th arg to DefaultState applier) |

**Loop start `0x144032940`** (`48 89 5c 24 08 ...`): if `state+0x50 == 0` return; calls manager slot 1,
writes `state+0x70 = &state+8`, `state+0x78 = 0` (`0x144032999`), calls `0x144032cc0` to reset the state,
calls owner slot 6 (`0x140ed52a0`) with `(owner, actor, loopdef, time=arg2, actorIndex=state+0xc4)`
(`0x1440329c8..0x1440329dc`), synthesises a show element at time 0 when visibility differs and
`FadeVisibility` is set, calls ElementContainer compile (`0x144032aa7: ff 50 10`, vtable `+0x10`), stores
its return in `state+0x88`, writes `actor+0x30 = arg2` (int64 loop start time; `0x144032ab4: 48 89 70 30`),
and clears `actor+0x44` bit 0 (`0x144032ab8: 80 60 44 fe`).

`0x144032cc0` resets all per-pass playback data: `0x144032d8f: e8 dc d2 be fd` calls
`0x141c20070(state+8)`, whose bytes `0x141c2007f: 33 c0 48 8b f9 89 41 20 48 89 41 24` zero
`state+0x28` duration and `state+0x2c..+0x33` cursors and clear the compiled-piece vector; then
`0x144032d8b: 48 89 6e 40` clears the event vector (`state+0x40 = state+0x38`), `0x144032d9d: 48 89 86 a8
00 00 00` clears way steps (`state+0xa8 = state+0xa0`), sets `state+0xbc = -1` and `state+0xb8 = -1`, and
clears the active-event list (`state+0x98 = 0`).

**What the DefaultState applier actually resets (`0x140ed52a0`).** It first tests three conditions at
`0x140ed52f0`:

- `45 38 66 2b 75 10` — byte `loop+0x3b` (`ResetToDefaultEveryLoop`) != 0;
- `f6 42 44 08 75 0a` — `actor+0x44` bit 3 (0x8) != 0;
- `44 3b 6a 40 0f 84 a5 04 00 00` — `loop+0x08` (definition index) != `i[actor+0x40]`.

If none holds it jumps to the return at `0x140ed57ab` and changes nothing: actor position, yaw, scale,
visibility and sequence are **not** reset at that loop start. If one holds, it places the actor
(`StartDummyGroup_%d` when set else `DummyName`, spline fallback, object origin), applies visibility/fade,
and when `SequenceID` (`loop+0x34`) != -1 starts the sequence through actor slot 4 (`0x140ed6fe0`) and slot
16 (`0x140ed75d0`); it then writes `actor+0x40 = loop+0x08` and clears actor+0x44 bit 3
(`0x140ed57a7: 80 67 44 f7`). The loop number `loop+0x0c` is not compared, so Loop0->Loop1 of one definition
does not reset by itself; tick sets actor+0x44 bit 3 before entering Loop0
(`0x14403417f`/`0x144034b7b: 49 8b 46 20 80 48 44 08`), so entry into Loop0 always applies DefaultState,
while ordinary Loop1 repeats do not unless `ResetToDefaultEveryLoop` is 1.

- **Default value rule (PROVEN):** the DefaultState reader `0x14402d050` passes 0 as the default for bool
  fields (`0x14402d0da: 4c 8d 43 2b 45 33 c9 48 8d 15 ...` calls `0x140077d90` with `r9d = 0`). An absent
  `ResetToDefaultEveryLoop` is therefore **false** (0), same for `ForceSequenceRestart`, `Visible`,
  `FadeVisibility`. (Viewer note for the code chat: `rust/files/src/people/document.rs` line 220 uses
  `state.value("resettodefaulteveryloop") != "0"`, which makes an absent tag **true**; that differs from
  the reader.)

### 18.5 Actor sequence start/repeat state

Sequence playback belongs to the actor object (`vtable 0x145134130`); the track only calls its start
methods from DefaultState application:

- `0x140ed6fe0` (actor slot 4, `StartSequence(actor, seqId edx, time r8 int64, ForceRestart r9b, ctx)`):
  calls actor vt9 `0x140ed7050` to get the sequence speed and stores it in `actor+0x38`; then bytes
  `0x140ed700b: 39 73 64 75 0b 40 84 ed 74 18 48 39 7b 68` test `actor+0x64 == seqId`, `ForceRestart == 0`
  and `actor+0x68 == time`. Only when the id differs, or `ForceRestart` is set and the time differs, does it
  set `actor+0x44 |= 2` (`80 4b 44 02`), store `actor+0x64 = seqId`, `actor+0x68 = time` (int64) and
  `actor+0x70 = 1.0f` (`c7 43 70 00 00 80 3f`). Same sequence without `ForceSequenceRestart` never restarts
  it; `ForceSequenceRestart` with the same start time is also ignored.
- `0x140ed75d0` (actor slot 16): if `actor+0x44 & 2` is set, computes the start time (applies the session
  clock offset when the session object exists: `0x140ed7624..7627: 48 2b f0 48 03 77 68`; clamps to >= 0),
  issues `OBJECT_START_SEQUENCE` through `0x141c59440` (`0x140ed76aa: e8 91 1d d8 00`) with
  `actor+0x58` (object/unit integer written by `0x140ed7710`, -1 when unset), `actor+0x64` sequence id, start time, `actor+0x70` speed, `-1`, and cross-fade
  `0xA6` = 166 ms (`0x140ed768c: c7 44 24 38 a6 00 00 00`), then clears bit 2
  (`0x140ed76af: 80 67 44 fd`).
- `0x140ed76c0` (actor slot 17) adds a delta to `actor+0x68` and sets the pending start bit when
  `actor+0x64 > 0`; it is used by other engine callers, not by TickFeedback.
- The repetition of a looped clip itself is the checked-in engine sequence's loop behaviour; the feedback
  track has no play counter and does not restart a sequence at Loop1 wraps unless DefaultState runs and its
  conditions above require a new start.

### 18.6 Time, counters and the ~2-minute answer

- **64-bit time, 32-bit durations, no 2-minute wrap.** `0x144033e10` receives `time` in `rdx` (int64) and
  saves it in its stack frame (`0x144033e10: 48 8b c4 44 89 40 18 48 89 50 10`). `actor+0x30` is the int64
  loop start (`0x144032ab4: 48 89 70 30`); elapsed is computed in 64 bits (`0x144034745: 4d 2b 78 30`), the
  loop duration is sign-extended from int32 (`0x144034749: 48 63 41 28`), and repeat alignment uses a 64-bit
  signed idiv (`0x144034e81..0x144034e86: 49 8b c6 48 99 48 f7 ff` — `mov rax,r14; cqo; idiv rdi`, remainder
  in `rdx`). Loop index `track+0x64` is an enum 0/1/2/3, not a pass counter; queue count is qword; event
  cursor `state+0x2c/+0x30` is int32 and is zeroed at every loop start (`0x141c2007f`). Nothing wraps or
  counts at 120,000 ms.
- **Search for a two-minute constant in the feedback code:** `anno_research 1800 number 120000` finds only
  one float `120000` at `0x14550dfe0`, used only at `0x14146be3f` inside `0x14146bb10` (a non-feedback
  building/lighting function with 60/120/180/420 s thresholds); byte-pattern scans for int32 `120000`
  (`c0 d4 01 00`) and float `120000` (`00 00 ea 47`) in `0x14402a000..0x144036000` give 0 hits. **NOT
  FOUND:** a ~2-minute timer, reset, counter wrap or recording loop in the engine feedback runtime.
- **What actually changes each pass (and is not reset):** every loop start recompiles the loop's
  ElementContainer (`0x144032aa7` -> element container compile; random elements draw from the manager's
  single mt19937 at manager+`0xc`, constructor `0x14402abf0`, which is not reset at loop start). So each
  Loop1 pass gets fresh random branch/play/walk/wait/scale draws (`§16`) and can differ in duration,
  sequence and path; actor position/scale/visibility/sequence persist across wraps unless DefaultState
  applies as in 18.4. The engine plays forever with no repeat boundary and no visible jump back to the
  start.
- **Cause of the viewer's ~2-minute jump (VIEWER evidence, not engine):** the viewer records a finite
  performance of a package and repeats the recording. In `rust/files/src/people/together.rs`:
  `PREVIEW_MS: i64 = 120_000` (line 11), `MEETING_MS = 3 * PREVIEW_MS` (line 13), `MOST_ROUNDS: usize =
  40` (line 14). `is_long_enough` (lines 136-148) stops once every playing track's `now >= 120_000` or any
  has `> 40` rounds, then `close` (lines 178-193) / `Track::close` (`track.rs` lines 352-355) / `stretch`
  (`track.rs` lines 385-394) pick the longest stretch between two equal `Mark`s (position, yaw, scale,
  opacity in thousandths, last sequence; `mark`, lines 237-242). When no equal marks exist, `stretch`
  returns the first..last mark span with `jumps = true`; the timeline repeats that span
  (`timeline`, lines 357-381), and because its endpoints differ, the actor visibly jumps at the repeat.
  That 120,000 ms number is the viewer's recording horizon, exactly about two minutes; it is not an engine
  value (the engine has no 120,000-ms constant, as above).

### 18.7 Open points checked

- **NOT FOUND:** engine cause of the ~2-minute repeat jump (no timer/wrap/counter; viewer's `PREVIEW_MS =
  120_000` is the cause, above).
- **UNKNOWN:** the gameplay writer that sets FeedbackSequenceType requests beyond the initial/owner slots;
  the exact semantic name of the queue flag byte at `queue+0x30`/node `+0x1c` beyond its use in the
  overwrite/append rule and `0x144033c00` loop-0 branch; the state `+0x7c` byte and `+0x84` dword are zeroed
  at creation but not read in the decoded paths; which exact viewer scene stand corresponds to a separate
  game object is a viewer-code mapping, not an engine structure (**INFERRED** above).

### 18.8 Checked by the people chat (2026-12-27)

Read again in the installed exe: `0x144033c00`, `0x140ed52a0`, `0x14402d050`. Not read again: 18.1, 18.2, the sizes of 18.4, 18.5.

- **HOLDS:** Loop1 plays on until a request comes, then Loop2, then the new sequence from Loop0; DefaultState counts only with
  `ResetToDefaultEveryLoop`, bit 3 of `actor+0x44` or another definition (`0x140ed52f0`..`0x140ed5300`); an absent tag is 0
  (`0x14402d0eb`, fourth argument 0). There is no two-minute limit in the functions read.
- **WRONG, corrected above:** the wait condition of 18.3 step 1 stood the wrong way round. `0x144033c15` `48 8B 41 28 | 48 85 C0 | 0F 84 90 00 00 00 |
  48 83 78 60 00 | 0F 84 85 00 00 00 | 41 83 FA 03 | 74 7F`: without a `GlobalUnitDefinition` it returns unchanged. The consequences listed
  there were right all the same.
- **Anno 117, on its own proof:** its reader hands over 0 too (`0x152151f68` `45 31 C9`, call `0x140400350`).
- **What follows for our files.** `document.rs` takes an absent tag as 1: to be `== "1"`. Nobody sees it: each of the 19,625 DefaultStates of 1800
  and 24,430 of 117 has the tag. What one does see is the end of our recording (`together.rs`, `PREVIEW_MS`): where no two equal moments are
  found, people leap back after about two minutes. The game never repeats; the recording has to go on instead.

## 19. Anno 117 job 113: installed build — CGameObjectManager re-init, dummy heights and tilt, `.fc` `SplineData` `Closed` (2026-12-27)

All addresses are in the installed `tools/Anno117.exe` unless marked; bytes quoted at the cited address. Code at or above
`0x1478ed000` was **not inspected** (recorded UNKNOWN below). Scope: section 14 checked in the installed exe, the
CGameObjectManager re-init code, `.fc` / `.ifo` splines and a dummy's tilt. Viewer code checked: `rust/files/src/people`.

### 19.1 CGameObjectManager (dummies, feedback definition) — installed addresses

- **Names.** `CGameObjectManager` (`0x1457b9be8`, bytes `43 47 61 ...`) is loaded only by WeakReference assert helpers
  (`0x144253a90`..`0x144254150`, `0x14426b960`); source path `D:\Projects\Anno8\Source\Components\GameSession\Manager\Session\GameObjectManager.cpp`
  at `0x14570ca40`. **No vtable, constructor or manager global found**; the two methods survive as source-line strings of
  their lambdas. Old addresses: `0x14317799b` is inside map/hash lookup `0x143177920`; `0x14424f4a3` is inside WeakReference
  resolve `0x14424f420`; `0x1431ae466` (TSV) is inside thunk `0x1431ae400 -> 0x14ea9ec40` (target >= limit, **UNKNOWN**;
  called from `0x14e9d9320`, also >= limit). None of these is a ReInit body.
- **Asset-file-changed handler `0x14339ea70`** (in data table at `0x14572f630`; no direct callers found):
  - `.ifo` suffix: UTF-16 `.ifo` at `0x145584ec8`, length 4, pointer global `0x14572f600`; compared at `0x14339eb20..0x14339eb38`.
    It calls `0x143395aa0` (opens the file and calls the `.ifo` reader `0x143396160` at `0x143395bbc`), then
    `0x14339bd70` (thunk -> `0x14f247c20`, >= limit, called only), then `0x1433b2690` at `0x14339eba8`.
  - `.fc` suffix: UTF-16 `.fc` at `0x1457306b8`, length 3, pointer global `0x14572f610`; compared at `0x14339ebc3..0x14339ebdb`.
    It calls `0x143395c40` (opens the file and calls the `.fc` root reader `0x14f243e80` at `0x143395d5f`), then
    `0x14339bd70`, then walks the object map and calls the ReInit lambda `0x1431af8e0` at `0x14339ed3c`.
- **ReInitDummyPositions.** Lambda `0x143178df0` (assert name `rdgs::CGameObjectManager::ReInitDummyPositions::<lambda_1>::operator ()`
  `0x14570c5c0`, source line 2030 at `0x143179082`); called at `0x1433b27f1` in helper `0x1433b2690` (which walks the object
  list `arg1+0x70..0x270`). It matches `q[obj+0x88] == q[arg1]` (`0x143178e1c`); gets component 414 (`arg2.vt2(414)` at
  `0x143178e35` / `0x143178e4f`); for each 0x30-byte item with `i[item+0x28] != -1` (`0x143178e84`) gets component 403 and calls
  `0x14375ffe0(comp403, itemId, 2, 300)` (`0x143178eb4`), sets `i[item+0x28] = -1` (`0x143178eb9`), calls
  `0x14363a070(comp414, item)` (`0x143178ec6`). `0x14363a070` resolves the dummy with `0x14339c7a0`, copies its Position (`+8`),
  Orientation quaternion (`+0x14`, 4 floats), Extents (`+0x24`) into a record and updates component 403 via `0x1422d1a50` and
  `0x150094390` (`0x150094390` >= limit, called only, **UNKNOWN** internals); then the lambda posts `AssetFileChangedEvent`
  (string `0x14570c608`; `0x142ca1040` at `0x143179032`). Component 414/403 names **UNKNOWN**.
- **ReInitFeedbackAssetDefinition.** Lambda `0x1431af8e0` (assert name `0x14570c620`, source line 2008 at `0x1431afb4d`);
  walks the manager map `arg1+0x50..+0x310` (stride 0x58, `0x1431af950..0x1431afcc7`), matches
  `q[q[v7+0x28]+0x88] == q[arg2]` (`0x1431af979`: object whose object-info pointer equals the freshly loaded one), gets
  component 399 (`0x1431af98d` / `0x1431af9a3`) and calls `0x143725800(comp399)` at `0x1431af9a9`. `0x143725800` clears each
  track of the component (`q[track+0x38] = 0`, `q[track+0x68] = 0`, `0x143725870..0x143725882`), calls `0x150c4e120`
  (>= limit, called only), calls the spawner `0x143725892 0x143c2d470(comp, FeedbackDefinition-at-object-info+0x250)`, then
  component vtable `+0x80` (`0x1437258ca`, restart sequence), and posts `AssetFileChangedEvent`.
- **Feedback definition reader (installed).** `.fc` root `0x14f243e80`: `DummyRoot -> +0x238` (`0x1433b2550` at
  `0x14f243ee4`), `SplineData -> +0x240` (`0x1433e20a0` at `0x14f243f54` / `0x14f243fdb`), allocates the 0x40-byte
  `FeedbackDefinition` at `+0x250` (vtable `0x1457c4d58`, byte `+0x38 = 0`); reader `0x152150260` reads `FeedbackConfigs`
  and `ValidSequenceIDs`; config defaults at `0x15218836d` / `0x152188377` / `0x152188381` (`ActorCount 1`, `MaxActorCount 1`,
  `CreateChance 100`, `RenderFlags 0`); config reader `0x14456edb0` reads `RenderFlags` into `+0xa0` (tag site `0x14456f3dd`,
  string `0x145748aa8`). At the end `0x143399d20(object_info)` runs; flag `+0x38 = 1` if any config `+0xa4 & 4`.
- **Dummy record (`0x14456d6b0`, installed; old `0x144568ff0`).** Tags: `Name` (`+0`), `Position` (`+8`, 3 floats),
  `Orientation` (`+0x14`, 4 floats = x,y,z,w; reader `0x14a8f3520`, writes x to +0x14, y +0x18, z +0x1c, w +0x20),
  `Extents` (`+0x24`, 3 floats), `Id` (`+0x3c`, int, default 0; string `0x1456c2c14`), `HeightAdaptationMode` (`+0x38`, word;
  reader `0x1427a0490` at `0x14456d808`, string `0x1457c5188`), `RotationY` / `Direction` (`+0x44`, float; `0x14042e8e0`,
  `Direction` fallback converted `* 1/4096 * pi/180`; 0 `Direction` tags shipped), `Transformer` (`+0x30`, pointer; wrapper
  `0x15214d1b0`: tag `Transformer` 0x14556a008 at `0x15214d2bd` in the streaming path `tree+0x91 == 0`, tag `Transform`
  0x145584f58 at `0x15214d1d2` in the other path; `0x142422d20` reads `Flags` at +0 (int) and `Pivot` at +4 (3 floats)).
  Dummy name lookup `0x14339c7a0`: bucket key trims trailing `[0-9_]` via `0x1404126b0` with charset `"0123456789_"`
  (`0x145730468`) at `0x14339c800`, then exact case-sensitive full-name compare (`0x1451e6f50` at `0x14339c8ce`); no match = 0.
- **Feedback host class (installed).** Concrete vtable `0x145779b30` (32 slots; base `0x145779a40`, 29 slots; stored in
  `0x143724630` at `0x1437246f8` / `0x143724749`). Relevant slots of `0x145779b30`: 1 `+0x8` `0x143c2f7b0` dummy lookup (base
  `0x143c2efd0`); 3 `+0x18` `0x143c2f350` spline lookup; 6 `+0x30` `0x143c2de50` DefaultState applier; 7 `+0x38` `0x143c2d040`
  actor create; 8 `+0x40` `0x143c2e4c0` dummy-group lookup (`"%s_%d"`); 9 `+0x48` `0x143c2fad0` (base `0x140392b10` returns
  false); 14 `+0x70` `0x143c2fb20` debug name; 15 `+0x78` `0x143c2ebc0` returns `b[config+0xa0] & 1`; 24 `+0xc0` `0x143c2f9c0`
  object position fallback; 25 `+0xc8` `0x143c2fa00` object yaw fallback; 26 `+0xd0` `0x143c2f8f0` returns `q[host+0x60]`
  (owning object). The applier `0x143c2de50` is called from `0x14456e420` at `0x14456e5ea` (`vt6`).

### 19.2 The height rule in the installed exe (section 14 verified, RenderFlags bit 0 now PROVEN)

- **Flags passed to dummy lookup.** In applier `0x143c2de50` the 3-byte flags struct is at `[rbp+208h]`:
  - byte 0 (`+0`, skip height adaptation, raw dummy position, yaw = dummy RotationY without object yaw): set when the host's
    slot 9 (`0x143c2fad0`) returns true (`0x143c2e06c ff 50 48`; actor slot 18 `0x143c2e05b ff 90 90 00 00 00` is base
    `0x140392b10` returning false). `0x143c2fad0` tests `0x14337d450(obj)` — components 412 / 433 present
    (`0x1429c8620`), or component 403 with record word `+0x12` 4 or 5 (`0x1429fa210`), or component 385 with
    `0x1438011f0` false — or `0x1429f9d10(obj+0x20)` byte `+0x1c != 0`. Component/gameplay names **UNKNOWN**; this is the
    old "bone / moving host" skip.
  - byte 1 + word at `+2`: if actor slot 29 (`0x143c2e081 ff 90 e8 00 00 00` -> `0x143c316e0`: `0f b6 41 60 24 01 c3`,
    returns `b[actor+0x60] & 1`) is true, the applier writes byte 1 = 1 and word mode = 0 (`0x143c2e08b c6 85 09 02 00 00 01`,
    `0x143c2e092 66 89 b5 0a 02 00 00`). `actor+0x60` is the config's `RenderFlags` (`+0xa0`): `0x143c311e0` copies it at
    `0x143c312df 41 8b 8f a0 00 00 00; 0x143c312e6 89 4f 60` (config from the loop). **So RenderFlags bit 0 forces mode 0
    (PROVEN; old INFERRED).** Host slot 15 `0x143c2ebc0` is the same `+0xa0 & 1` getter for the config argument.
- **Dummy lookup `0x143c2f7b0`:** resolves the name with `0x14339c7a0`; if flags byte 0 != 0 copies Position `+8..+0x10` and
  `RotationY +0x44` and returns (`0x143c2f815..0x143c2f82d`). Otherwise mode = `w[flags+2]` if flags byte 1 != 0, else
  `w[dummy+0x38]` (`0x143c2f836..0x143c2f846`); yaw = wrap2pi(object yaw slot 25 `0x143c2fa00` + `RotationY +0x44`,
  `0x143c2f857 vmovss xmm6,[rax+44h]`, `0x143c2f862 call [rax+0C8h]`, `fmodf` with 2π `0x1463242b8`, store at `0x143c2f8b2`);
  position = `0x14339d130(&out, dummy, q[host+0x60], (1<<16)|mode)` (`0x143c2f8ba e8 71 d8 76 ff`). **`Orientation` (+0x14) is
  never read here.**
- **Height apply `0x14339d130`:**
  - object position from component 403 (`vt2(403,0)` -> `0x143761310`) or fields `+0x9c/+0xa0/+0xa4`; yaw `+0xa8`; scale
    3 floats from `0x14337e220`. Local = dummy Position (`+8`, `+0xc`, `+0x10`) * object scale. Rotation (cos `0x14076e070`,
    sin `0x14076e2d0`; `run`: cos(0)=1, sin(0)=0): `x' = cos(yaw)*x - sin(yaw)*z + obj_x`,
    `z' = sin(yaw)*x + cos(yaw)*z + obj_z`.
  - `if mode == 4 && q[dummy+0x30] == 0 -> mode = 1` (`0x14339d244 66 83 fb 04 ... 0x14339d251 bb 01 00 00 00`).
  - **Mode 0** (`0x14339d57e`): `y = obj_y + local_y`; x/z as above.
  - **Mode 1** (`0x14339d4b9`): query `0x142d26880(world, &h, &xz, flags=0x145725654, 0)` (`lea r9,[...]` at
    `0x14339d513`; bytes at `0x145725654`: `81 00 00 00` = `0x81`, no building floor bits); `0x14339d539` reads valid byte,
    `0x14339d552 vblendvps` yields `valid ? h : 0`; `y = that + local_y` (obj_y cancels at `0x14339d563..568`).
  - **Mode 2** (`0x14339d403`): flags `0x145725658` (`bf 03 00 00` = `0x3bf`, bits 8 and 9 set; lea at `0x14339d45d`).
    With world != 0: valid -> `y = h + local_y`; invalid -> default `obj_y + local_y` then the same
    `-obj_y + (obj_y + local_y)` gives `obj_y + 2*local_y` (bytes `0x14339d483..0x14339d4a1`). With no world: `xmm0 = 0`,
    so `y = local_y`.
  - **Mode 3** (`0x14339d341`): flags `0x145725654` (`0x81`); `y = max(h, obj_y + local_y)` (valid; invalid keeps
    `obj_y + local_y`; `0x14339d3eb vmaxss`); no world: `max(obj_y + local_y, 0)`.
  - **Mode 4** (`0x14339d28e`): falls to mode 0 if world null or `q[dummy+0x30] == 0`. Gets object quaternion via object
    `vt8` (`[rax+0x40]`, `0x14339d2b4`) and scale, calls `0x142422d90(transformer, &local, &objpos, &quat, scale, 0x143c2fa70)`
    at `0x14339d2e9`. Inside `0x142422d90`: `Flags & 1` (`0x142422dde`) samples the callback at `Pivot` (+4) rotated by the
    quaternion plus position; `Flags & 8` (`0x142422f50`) samples at the dummy's scaled/rotated offset; otherwise no
    replacement. Callback `0x143c2fa70` -> `0x150c5c6d0` (>= `0x1478ed000`, **not inspected**). Output x/z still rotated +
    object position. Shipped mode-4 dummies have Flags 8, Pivot (0,0,0).
- **Building floor (`MeshHeightmap`).** In `0x142d289d0((world, arg2=0, pos, flags, u16 handle, 0))`: bits 8/9 are tested at
  `0x142d28c14 72 06 0f ba e2 09 73 25` and passed as arg5/arg6 to `0x142d262b0` at `0x142d28c38`. `0x142d262b0` gathers
  nearby objects (`0x142d29220`), resolves them (`0x1437c4a40`), gets Blocking data (`0x1429f50d0`); if bit 8 and
  `b[blocking+0x3c] == 0` skip (tag `ProvideLocalHeightForFeedbackLayer` `0x14568dd70`, reader `0x142a75644` -> `+0x3c` in
  `0x142a752b0`); if bit 9 and `b[blocking+0x3d] == 0` skip (tag `ProvideLocalHeightForStreetLayer` `0x14568da40`, reader
  `0x142a7566a` -> `+0x3d`). Both default 1 in `properties.xml` (lines 2583/2584); the only asset setting 0 is 153981
  "Map Exit Blocker". Point-in-object and MeshHeightmap geometry tests call `0x14f1b1ea0` and `0x14a17e710` — both >=
  `0x1478ed000`, **internals UNKNOWN** (the old "rectangle around all BuildBlockers" cannot be confirmed here). The
  heightmap pointer is `q[q[obj+0x88]+0x258]` (allocated by the `.ifo` reader `0x143396160` at `0x143396f26`, MeshHeightmap
  tag `0x1457305c8`; default `+0x10 = 0.3` at `0x143396f61`); sampler `0x1433a0520` called at `0x142d26518`: clamps cell
  indices to `[0,width-1]` / `[0,height-1]` (neighbours held at edge), samples 4 corners through `0x142422d90` + callback
  `0x143c2fa70`, blends bilinearly with `(1-frac)`, returns 0 when no heightmap. `-5` result is rejected at
  `0x142d26521..0x142d26524` (constant `0x146324980` = `00 00 a0 c0` = -5.0); otherwise candidate = `h + obj_y`, max kept.
- **Shipped census (installed `.fc`, 1,292 files).** 55,444 dummies: mode 0 = 21,280; 1 = 27,739; 2 = 257; 3 = 6,166;
  4 = 2. 27,519 dummies carry `<Transformer>` (979 files). Mode 2: 257 dummies in 11 files (`coliseum_stage_0.fc` 236,
  three `field_hemp*.fc` 11, three `military_sails*.fc` 3, three `residence_tier03_estate07*.fc` 6,
  `crowd_kidsfighting_01.fc` 1). Mode 4: `walking_unit_01_13` only, in `residence_tier03_estate02.fc` and its moss skin
  `residence_tier03_estate02_skin_02.fc`, both Flags 8.

### 19.3 `.fc` `SplineData` `Closed` (and there are no `.ifo` splines in 117)

- **No `.ifo` splines.** All 12,769 shipped `.ifo` files (208 MB extracted from `maindata`) contain 0 `<Spline` and
  0 `<Closed`; the `.ifo` reader `0x143396160` has no Spline branch (its 20 child names: Info, BoundingBox, MeshBoundingBox,
  DisableFeedbackArea, IntersectBox, Dummy, BuildBlocker, PathBlocker, FeedbackBlocker, PriorityFeedbackBlocker, AirBlocker,
  WaterBlocker, UnevenBlocker, QuayArea, ExtraBlocker, Sequence, MeshHeightmap, VersionNumber, FeedbackArea,
  CreateFeedbackBlockingAsInverseFromFeedback); `117 tag Spline` = "string not in the exe". The "79 splines, 20 Closed" are
  `.fc` `SplineData` records, not `.ifo`.
- **`.fc` spline record reader.** `SplineData` map reader `0x1433e20a0` (called at `0x14f243f54` / `0x14f243fdb`) reads
  `<k>` into key `+0x20` and value through `0x1433eb190`; `0x1433eb190` allocates **72 bytes (`0x48`)** (`0x1433eb226`..,
  zeroed 9 qwords) and calls `0x15214dac0`, whose schema has exactly 3 tags: `ControlPoints` `+0x00` (`0x1457c51b8`),
  `ApproximationPoints` `+0x18` (`0x1457c51a0`), `ApproximationMapping` `+0x30` (`0x1457c51d8`). No `Closed`, `Name`,
  `Id` or `SegmentLength` field exists in this record and `0x15214dac0` reads none; `117 tag SegmentLength` = "string not in
  the exe"; `117 tag Closed` has only 5 readers, none in feedback: `0x140b4dc00` (debug UI), `0x142caa500` (another spline
  class: TangentScale/SegmentMinimum/SegmentThreshold/Minimum/Maximum/Closed +0x2c/BezierCurve/PathColor, used by tag
  `Path` reader `0x142c95490` and race `Track` reader `0x14396f900`), `0x1437ab730` and `0x1437abc60` (profiles/session),
  `0x144082740` (in `0x1440747c0`, rdsdk easing/keyframe config). The spline record therefore cannot carry `Closed` past the
  parser.
- **Spline lookup and walk.** Feedback host slot 3 `0x143c2f350` calls `0x14339e940 -> 0x14f25be20`
  (`0x143c2f3ce call 0x14339e940`). `0x14f25be20` finds the map node `0x1433bf300(object_info+0x240, name)`, takes
  `q[node+0x40]` = record, picks `ApproximationPoints` (`+0x18`) if its vector is non-empty else `ControlPoints` (`+0`),
  copies points (12 bytes each); if arg3 (`FollowBackwards` / reverse) is non-zero it pushes them in reverse. It never
  appends or wraps to the first point. DefaultState placement fallback (`0x143c2de50` at `0x143c2e24c`: `t3 = [host+0x18]`
  slot 3) and element type 4 walks use the same lookup (census 288 type-4 elements, 13 files). **Closed is ignored by the
  engine.**
- **Shipped `.fc` census.** 19 files have a non-empty `SplineData`: **85 splines**, of which **79 carry `<Closed>`**
  (**20 = 1**, 59 = 0) and 6 omit it (`fish_group.fc` Spline0..5); the 20 Closed=1 sit in 12 files. 24 splines are
  referenced by feedback in the same `.fc` (via `SplineName` or `DummyName` fallback): **8 Closed=1** (39 type-4 elements:
  `bardic_hall_01.fc`, `celtic_townhall.fc`, `sacred_celtic_tree_01_phase03.fc`, `bardic_hall_01_skin_02.fc`,
  `celtic_townhall_skin_02.fc`, `town_hall.fc`, `hippodrome.fc` 23 elements, `temple_thoth.fc`), 10 Closed=0
  (`fish_swarm.fc` 7, `pyramid_stage1..3.fc` 3), 6 no tag (`fish_group.fc`). All 8 used Closed=1 splines have their first
  point **exactly equal** to their last point (`dx=dy=dz=0`), so appending a closing point would add nothing anyway. The
  other 12 Closed=1 splines are 10 `first_person_path_flat*` paths in the two `roman_baths_01.fc` (first != last, gaps
  0.43..8.74 m), `coliseum_no_event.fc` `first_person_path_flat` (gap 4.06 m, not referenced by feedback) and `temple.fc`
  `Spline` (same 361-point loop, unused by feedback there); no feedback reader sees them. **Viewer (`document.rs` `Spline`:
  points, control_count, mapping) already ignores `Closed` — EXACT.**

### 19.4 A dummy's `Orientation` and the tilt of two dummies

- **Fields.** `Orientation` is a quaternion x,y,z,w at dummy `+0x14..+0x23` (`0x14a8f3520`); `RotationY` is the float
  heading at `+0x44`. For the 55,423 upright dummies (|x|,|z| < 1e-4) the quaternion yaw
  `-atan2(2(wy+xz), 1-2(y²+z²)) mod 2π` equals `RotationY` within **0.005°** (rounding; mean 0.00002°), so `RotationY` is the
  heading part of `Orientation`.
- **Feedback placement reads only `RotationY` (`+0x44`)** at `0x143c2f825` (raw path) and `0x143c2f857`
  (`c5 fa 10 70 44 vmovss xmm6,[rax+44h]`), adds object yaw slot 25 (`0x143c2fa00`) and wraps 2π; base host lookup
  `0x143c2efd0` likewise reads `+0x44` only. **A tilted dummy does not tilt the person standing on it: posture is upright,
  heading is `RotationY` (or object yaw + `RotationY`). Orientation is ignored by feedback.**
- **Other consumers of `Orientation`.** (a) `0x14363a070` (called by the ReInitDummyPositions lambda and `0x143639c60`)
  copies Position `+8`, Orientation quaternion `+0x14`, Extents `+0x24` into an effect/spawn record (`0x1422d1a50`) and
  updates component 403 (`0x150094390`, >= limit, called only). (b) `0x143c2b170` (effects/props on dummies, caller
  `0x143c2abd0`) reads Orientation `+0x14` (`v[q[v5]+0x14]`) and tests the vertical component against **0.707**
  (`0x146323f30`) at `0x143c2b3be`; `w[arg3+0x28] == 2` takes the quaternion unchanged, mode 0 may apply a 45° rotation
  (`0.785398185` at `0x146323bd4`, `0x143c2b3d1..0x143c2b41a`). Neither is feedback actor placement.
- **Shipped tilt census (55,444 dummies).** 21 have |x| or |z| > 1e-4; 20 have tilt > 1° (the 21st,
  `audience_positive_01_12`, is 0.38°: x=-0.002907, z=-0.001496). **Two tilted dummies are in use by feedback:**
  - `lounging_1` in `data/base/graphics/roman/units/ships/imperial_pleasure_boat/imperial_pleasure_boat_01.fc`:
    Orientation x=-0.008679, y=0.198445, z=-0.042821, w=0.979139, RotationY=5.883257, tilt **24.83°**, mode 0; member of
    group `lounging` (6 dummies `lounging_0..5`; `StartDummyGroup lounging`, `MultiplyActorByDummyCount lounging`).
  - `audience_positive_01_15` in `data/base/graphics/celtic/environment/third_party_feedback/military/audience_warriors_positive_01_pin.fc`:
    Orientation x=0.021417, y=0.966648, z=0.015549, w=0.254749, RotationY=3.6564791, tilt **3.14°**, mode 1; member of
    group `audience_positive_01` (16 dummies `_0.._15`; `StartDummyGroup audience_positive_01`,
    `MultiplyActorByDummyCount audience_positive_01`). (`audience_positive_01_12`, the 0.38° one, is in the same group.)
  - 18 others: 9 `FireDummy_*` in `data/base/graphics/celtic/buildings/villa/governors_villa.fc` and the same 9 in
    `data/base/graphics/roman/buildings/villa/governors_villa.fc` (tilts 85.8..180°), used by the fire/incident system,
    not feedback actors.

### 19.5 Viewer impact and what stays UNKNOWN

- **Viewer.** `rust/files/src/people/document.rs` parses dummy `yaw` from `rotationy` only, `height_mode`, and
  `Spline{points, control_count, mapping}` (no `Orientation`, no `Closed`, no `Transformer`); `mod.rs::standing` applies
  modes `ON_GROUND`/`ON_GROUND_TOO` (ground + y), `ON_FLOOR` (floor + y if floor >= ground else ground + y) and
  `ABOVE_GROUND` (max(ground, y)); mode 4 falls through unchanged (= mode 0) — matches the engine on flat ground for the two
  shipped mode-4 dummies, not on uneven ground (the callback is not decoded). It has no RenderFlags-bit-0 skip and no
  host-skip check; shipped data: 0 configs with RenderFlags bit 0 name a dummy modes 2/3 would move (old measurement, §14).
  The viewer's ignoring of `Closed`, `Orientation` and `RotationY`-only yaw is **EXACT** against the exe.
- **UNKNOWN / not inspected (>= `0x1478ed000`):** `0x150c5c6d0` (mode-4 terrain callback inside `0x143c2fa70`; old "flags
  0x81" inside it not confirmed); `0x14f1b1ea0` / `0x14a17e710` (point-in-object / MeshHeightmap geometry: the BuildBlocker
  rectangle claim of §14 is not confirmed in the installed exe); `0x150094390` (component 403 update after dummy refresh);
  `0x150c4e120` (called by `0x143725800` before respawn); `0x14f247c20` (`0x14339bd70` in the file-change handler);
  `0x14ea9ec40` (thunk `0x1431ae400` from the old ReInitFeedbackAssetDefinition address). Also **UNKNOWN:** CGameObjectManager
  vtable/constructor/global; gameplay names of component ids 414, 403, 399, 412, 433, 385; host slot 9 exact gameplay
  meaning; why 10 first-person bath paths carry `Closed=1` with differing ends (feedback never sees the flag); any other
  readers of dummy `Orientation` outside the two found.

### 19.6 Checked by the chat for people and shows (2026-12-27, installed exe)

- **Right, read again in the exe:** the five modes of `0x14339d130` (mode 4 without a transformer is mode 1); the lookup
  `0x143c2f7b0` takes the heading from `+0x44` alone, never the quaternion; the record of a spline (`0x15214dac0`) has three
  tags and no `Closed`. The program does all of it already: nothing to build.
- **The rectangle around the BuildBlockers is there after all (PROVEN)**, so 19.2 and 19.5 can drop that UNKNOWN: `0x14f1b1ea0`
  takes the object's own place record (`vt2(403..)`) or, without one, the box of the object info at `+0x80`..`+0x8c`, turned to the
  object's direction by `0x14229fee0` and rounded to whole tiles; `0x14a17e710` asks whether the point is in it, and only
  then `0x142d26518` reads the heightmap. `-5` is "no floor" (`0x142d26524`), and the highest floor counts (`max`), never less than
  the terrain. That is what `rust/files/src/people/floor.rs` does, without the rounding (no shipped mode 2 dummy needs it).

## 20. Anno 117 job 130: CSessionFeedbackManager, FeedbackParametersGlobal (asset 2002022), AreaFeedbackManager (2026-12-27)

All addresses are in the installed `tools\Anno117.exe` (390,386,168 B); bytes are quoted at the cited address.
Every instruction cited is below `0x1478ed000`. Call targets at or above `0x1478ed000` were **not inspected** and are
listed as UNKNOWN in 20.7. Shipped 117 data read: `data/base/config/export/assets.xml` lines 172858-173107 (asset
2002022, the only `FeedbackParametersGlobal`) and `data/base/config/export/properties.xml` lines 4128-4209 (defaults).
This checks and corrects the old name-table line of job 130.

### 20.1 CSessionFeedbackManager: class, vtables, session slot, fields

- **The five functions in the names table are Lua binding glue, not the manager.**
  `0x1442ccf20` (called at `0x1440ab6ac` in `0x1440a5ee0`, itself called at `0x143acfe98` in the script-system init
  `0x143acece0`) registers the Lua class in module `"rdgs"`: it calls helper `0x1442ed4e0` at `0x1442ccfaa` and binds
  four methods: `ToggleAllFeedbackUnits` (`0x1457bb5d0`) -> `0x1442cda70` (`0x1442cd3bb q[r4+0x10]=0x1442cda70`,
  name at `0x1442cd3d8`); `HideFeedbackInArea` (`0x1457bb5e8`) -> `0x1442cdb80` (`0x1442cd58b`/`0x1442cd5a8`);
  `UnHideFeedbackInArea` (`0x1457bb5a0`) -> `0x1442cdce0` (`0x1442cd75b`/`0x1442cd778`); `SetBehaviourFilter`
  (`0x1457bb5b8`) -> `0x1442cde20` (`0x1442cd8dc`/`0x1442cd8f8`). The wrappers resolve the current manager through
  weak-reference helpers `0x1442e33e0`/`0x1442e3490` (byte +4 == 1 -> session getter, == 2 -> weak-ref lookup; calls
  `0x142eb2660(&s_18, i[arg1])` then `0x142cf8910()`). The string `"CSessionFeedbackManager"` (`0x1457bb468`) is only
  their assert/log text; the MSVC RTTI name of the real vtable is obfuscated (COL `0x1464d9110` -> name at
  `0x1470b3968` `".?AVwJuuzbYhwQIrKAHwlPBcbbWVafBf..."`).
- **Session getter.** `0x142cf8910`: `t1 = q[thread[88]+0x1c0]` (current session), checks `t1.vt3(t1)` and the
  `0x1403f1d90(1,13)` guard, then returns `q[t1+0x4b0]` (`0x142cf8958 48 8b 83 b0 04 00 00 mov rax,[rbx+4B0h]`); else 0.
  So the manager is the pointer at **session + 0x4b0**.
- **Factory and constructor.** `0x142eae6c0` is the 186-kind manager factory (0..0xB9; jump table `0x142EB190C`;
  called by `0x140464e40` and from data table `0x1456f43a0`). Case 0x8F (jump entry at `0x142EB1B48` = dword
  `0x02eaef9b` -> `0x142eaef9b`) does `0x142eaef9b b9 38 03 00 00 mov ecx,338h`, allocator `0x144f1cbf0`, then
  `0x142eaefad` calls constructor **`0x142cf7e30`** (824 bytes, `0x338`). `0x38 + 0x8F*8 = 0x4b0`: it fits a manager
  pointer array at session+0x38 (INFERRED: base not read in 117).
- **Vtables.** Constructor stores primary vtable **`0x1456d2d70`** at +0 (`0x142cf7f44 48 89 06`, after the lea of
  0x1456d2d70) and secondary vtable **`0x1456d2f28`** at +0x48 (`0x142cf7f47 48 8d 05 da af 9d 02; 0x142cf7f4e
  48 89 46 48`). Primary vtable has 54 slots (0x1456d2d70..0x1456d2f20; unused slots are stub `0x140394bf0`);
  secondary 24 slots (slot 0 `0x142da69a0`). Relevant primary slots: 0 `0x142cf8620`->protected, 1 `0x142cf8970`->
  protected, 2 `0x142cf8b70`->protected, 4 `0x142cf9910`, 14 `0x142cf9310`, 15 `0x142cf98b0`, 24 `0x142cfd830`->
  protected, 25 `0x142cfda10`, 27 `0x142cfda70`, 33..37 `0x140472170/160/150/130/120`, 38 `0x142cfdb40`,
  45 `0x142cc7510` (`mov eax,301802h; ret`), 46 `0x142d54bc0` (`mov [rcx+40h],rdx; ret`), 47 `0x140534780`
  (`mov rax,[rcx+40h]; ret`), 48 `0x142cfea60`->protected, 49 `0x142cfebb0`, 51 `0x142cf8db0`->protected,
  52 `0x142cf9240`, 53 `0x142234b60` (`mov [rcx+38h],dl; ret`).
- **Fields of F (PROVEN in constructor `0x142cf7e30` unless said):**

| off | size | content |
| ---: | ---: | --- |
| `+0x00` | 8 | vtable `0x1456d2d70` |
| `+0x38` | 1 | byte 0 |
| `+0x48` | 8 | secondary vtable `0x1456d2f28` |
| `+0x50` | 8 | **B**, the 0x163F8-byte session unit/settings object: `0x142cf8470 call alloc(0x163F8)`, `0x142cf847c call 0x143c455c0`, `0x142cf8482 48 89 46 50 mov [rsi+50h],rax`. B's ctor writes vtable `0x145779628` at B+0 (`0x143c455df`; its one slot 0 `0x143c46160` -> protected `0x150cab250`) |
| `+0x58` | 8 | helper object, 0xc8 (200) bytes, vtable `0x14578bbb0`, back-pointer +0xc0 = F, defaults -100/1/0 (`0x142cf848b..0x142cf8527`); reset by slot 15 `0x142cf98b0`, updated by slot 14 `0x142cf9310` |
| `+0x60`, `+0x68` | 8 each | 80-byte object vtable `0x1456c94f8` (`0x142cf8557..`) and 24-byte vector (`0x142cf85bb`) |
| `+0x70` | — | area list / map used by `0x142cf9100`, `0x142cff710`, `0x142cf9240` (fields +0x78..+0xa8) |
| `+0xb0` | 1 | byte; gates the area setup in `0x142cff710` and the lookup `0x142cfdcb0` |
| `+0xc8` | 1 | byte 0 |
| `+0xd0` | 2 | word `0x0100` (`0x142cf7f6f w[arg1+0xd0]=256`): byte **+0xd0** = all-feedback-units toggle (20.2); byte **+0xd1** set to 1 after reload (`0x142cfdab0 c6 83 d1 00 00 00 01`) |
| `+0x2c8`, `+0x2c9` | 1 each | bytes 0 |
| `+0x2d0` | 8 | qword debug/command flag bits (slot 14 `0x142cf9310`: bits 1..63 each run a debug action; `0x143c420c4 48 8b 83 d0 02 00 00; shr rax,29h; test al,1`; `0x143c44b10` bit 45; `0x143e372ad` bit 21) |
| `+0x2d8` | 4 | **behaviour filter** (dword; low word written by Lua `SetBehaviourFilter`: `0x1442cde6c` `66 89 b3 d8 02 00 00 mov [rbx+2D8h],si`; ctor `0x142cf8541 i[arg1+0x2d8]=0`) |
| `+0x2da` | 2 | word 0; slot 14 writes it (`0x142cfdad0`: from area +0xd8 handle) |
| `+0x2dc` | 8 | qword 0; slot 14 writes it (`0x142cf9666`) |
| `+0x2e8` | 8 | qword 0 |
| `+0x2f0` | 8 | 10000000 (0x989680) |
| `+0x2f8` | 4 | 0; `+0x2fc` word 0; `+0x2fe` byte 0 |
| `+0x300`, `+0x308`, `+0x30c`, `+0x314` | 8/4/8/4 | init block (ctor `0x142cf841f..0x142cf8449`; constants at `0x1456d5320` and `0x1456d5328` (`0xff7fffff`)); no reader found in decoded paths |
| `+0x318` | 24 | vector (begin/end/cap; 712-byte records: `0x143c44b10` uses `(end-begin)/712`) |
| `+0x330` | 1 | byte 0 |
| `+0x298`, `+0x2a0`, `+0x2a8` and `+0x2b0`, `+0x2b8`, `+0x2c0` | 24 each | two vector triples; slot 4 `0x142cf9910` swaps them entry by entry when `b[F+0x38]!=0` |

- **What the readable methods do.**
  - **Slot 27 `0x142cfda70` = (re)load global settings.** Destroys the old B through B's vtable slot 0, allocates
    0x163F8 bytes and builds B with `0x143c455c0`, stores it at F+0x50 (`0x142cfdaa4 48 89 43 50`), calls
    `0x142cfd340(F)` (`0x142cfdaab`), sets `b[F+0xd1]=1` (`0x142cfdab0`), and tail-jumps to `0x142cff710`.
  - **`0x142cfd340(F)` = load asset 2002022 into B.** `t1 = q[F+0x50]`; fetches asset 2002022 via
    `q[0x14746f648].vt3(...,0x1e8c66)` (`0x142cfd369`), gets the settings struct through protected `0x14c5874e0`
    (`0x142cfd37d`), also fetches two other asset objects through protected `0x14c702240`/`0x14c58a0b0` and stores
    the fields it reads from their returned pointers at `t1+0x163f0` and `t1+0x63f8/+0x63fc/+0x6400`
    (internals of both protected callees UNKNOWN), calls protected `0x150cd4830(t1, settings)` (`0x142cfd406`), copies
    `b[settings+0x4a8] -> b[t1+0x6420]` (`0x142cfd429 0f b6 8d a8 04 00 00; 0x142cfd432 88 8f 20 64 00 00`) and
    `q[settings+0x4b0] -> q[t1+0x6428]` (`0x142cfd438 48 8b 85 b0 04 00 00; 0x142cfd440 48 89 87 28 64 00 00`), then
    calls `0x143c46aa0`, `0x143c471c0`, `0x143c47cd0`, `0x150cc1970`(protected), `0x143c47540`, `0x143c4ce20`,
    `0x143c4bf90`, `0x143c49420`, `0x143c4d1e0`, `0x143c4d9b0`.
  - **`0x142cfd4e0(F)`**: same fetch (2002022 -> protected `0x14c5874e0`) then calls protected `0x150cd2030(B, settings)`;
    called only from protected `0x14d595ed0`/`0x14d5971f0` (UNKNOWN).
  - **`0x142cff710(F)`**: returns unless `q[F+0x50]!=0`, `b[B+0x6420]!=0` (UseMemoryLimits) and `b[F+0xb0]!=0`; then
    walks the area list at `0x140472030()+0x80..+0x88` and calls `0x142cf9100(F+0x70, area+0x90's ...)`; finally
    tail-calls protected `0x14d5a1ed0(F,1)` (UNKNOWN).
  - **Slot 38 `0x142cfdb40`**: builds a `"Feedback..."` UI/debug record (qword `0x6b63616264656546` "Feedback" at
    `0x1456527b0`) and calls `0x143c40ee0`, `0x143c41840` (the behaviour-filter debug list, 20.2), `0x143c3f6d0`, then
    protected `0x148304ba0` (UNKNOWN).
  - **Slot 14 `0x142cf9310`**: debug/test command switch reading F+0x2d0 bits (bit 28 -> `0x142cf9c80`, bit 54 ->
    session+0x470, bit 55 -> `0x142cfb220`, bit 25 -> ground under cursor, bit 50 -> area walk); updates helper
    F+0x58 with camera/cursor (`0x140b5e120`, `0x140f57bb0`, `0x140a9bd40`) and calls protected `0x14d59da00` with
    functor table `0x1456c98e8` when detour bit 0 of F+0x2d7 is set (UNKNOWN).
  - **Slot 25 `0x142cfda10`** walks the session area list (`0x140472030()+0x80..+0x88`, 16-byte entries, entry+8 =
    area) through `0x142cfbac0(arg1, functor)` with callback table `0x1456c9c50`; its vt2 `0x142d880d0` resolves
    `w[area+0x160]` through `0x14ef3c720` (protected) and `0x143902580`/`0x1439026b0`, and stores `i[area+0x174]`.
    **Slot 52 `0x142cf9240`** walks the same list directly and calls `0x142cf9100(F+0x70, q[q[entry+8]+0x88]+0x90)`.
    Exact gameplay purpose UNKNOWN.
  - **B (F+0x50) defaults and fields proven directly.** B ctor `0x143c455c0` writes per-kind 12-byte clip records at
    B+0x16268: default `(FadeRange 20.0f, Min 50.0f, Max 50.0f)` four times (`0x143c45de6 c7 83 68 62 01 00 00 00
    a0 41` = 0x41a00000 20.0f at +0x16268; `+0x1626c 48 42` and `+0x16270 48 42` = 0x42480000 50.0f; repeated at
    +0x16274/+0x16278/+0x1627c/+0x16280...); +0x63f8/+0x63fc/+0x6400 default 1.0f; vector begin/end/cap
    +0x6408/+0x6410/+0x6418; +0x6420 byte 0; +0x6428 qword 0.

### 20.2 The four Lua methods (PROVEN effects; protected parts UNKNOWN)

- **`ToggleAllFeedbackUnits`** -> wrapper `0x1442cda70` -> **`0x142cfd150(F)`**: toggles byte F+0xd0
  (`0x142cfd15c 0f b6 91 d0 00 00 00; 0f 94 c0; 88 81 d0 00 00 00`) and then broadcasts event 5 via
  `0x142cfbac0(5, functor)`: functor table `0x1456c9990` holds `{vtable, F}`; `0x142cfbac0` walks every area in
  `0x140472030()+0x80..0x88` and calls callback vt2 `0x142d88290` -> `0x142cfd1b0(area+8, F)`, which hashes the
  area's map/list and calls protected `0x1510b9f30` per node. The F+0xd0 byte is read by no readable function found
  (its consumers lie in protected code -> UNKNOWN).
- **`HideFeedbackInArea`** -> wrapper `0x1442cdb80` -> `0x142cfe7d0` -> `0x142cfd720(pos)` (grid lookup in
  `0x140472030()` fields +0x98/+0xa0/+0xa8/+0x9c, 16-byte cells, resolves the 16-bit id via `0x142d47820`) ->
  **`0x14302c980(area, arg2..arg7)`**: checks the area bounds (`[area+0x90]+0x164/+0x16c` x/z), builds a ushort
  list of unit-type ids from the bool args (values 1 and 7), looks up/inserts an entry in the area's map at
  `area+0x50` keyed by arg2 (`0x1423b7450`, `0x1430ad990`), writes `b[entry+0x80]=1` (`0x14302cdf1`), stores the next
  id from `area+0x184` into `entry+0x30`, and sets `area+0x3b8` from the thread/session (+0x608+0x64) if
  `area+0x300` is null.
- **`UnHideFeedbackInArea`** -> wrapper `0x1442cdce0` -> **protected `0x14d59da00(F, functor)`** (functor table
  `0x1456c9cf8`; **UNKNOWN**, not inspected). Its readable callback table `0x1456c9cf8` has vt2 `0x142d88080` ->
  `0x14302cfd0(area, manager)`, which removes the ``area+0x50`` map entry by hashed key and calls `0x143c3c380(area+0x90, id)`.
- **`SetBehaviourFilter(n)`** -> wrapper `0x1442cde20` writes word F+0x2d8 (`0x1442cde6c 66 89 b3 d8 02 00 00`).
  Only two readable readers found: **`0x143c41840`** (called from slot 38 `0x142cfdb40`): when debug flag bit 41
  of F+0x2d0 is set, loops v6 = 0..31, formats `"Feedback:SetBehaviourFilter(%i)%hs"` (string `0x145778fd0`), tests
  `i16(w[F+0x2d8]) == v6` (`0x143c420ed 0f bf 83 d8 02 00 00; 3b c7; 41 0f 94 c6 sete r14b`), and passes the boolean
  to `0x140444870`; and **`0x143e36d90`** (called from `0x143e37940`): `r11 = 0x142cf8910(); t25 = w[r11+0x2d8]`
  (`0x143e3728f e8 ... call 0x142cf8910; 0x143e3729b 0f b7 98 d8 02 00 00`), and when F+0x2d0 bit 21 is set and
  `t25 == 21` takes an extra branch that builds a 200-valued/colour struct (`0x143e372b7..0x143e3737b`; not traced
  further). So in readable code the filter only feeds debug/behaviour visualization; a gameplay read in protected
  code cannot be excluded (UNKNOWN).

### 20.3 FeedbackParametersGlobal asset 2002022: how it is registered, read and stored

- **Corrections to the job line.** `0x143ad9d00` (33,497 B) is **not** the value reader: it is the generated
  property-tree registration; at `0x143add556` it registers the name `"FeedbackParametersGlobal"` (`0x14563ca38`,
  immediately after `"FogBank"` `0x14563ca30`, bytes `46 6f 67 42 61 6e 6b 00 46 65 65 64 62 61 63 6b 50 61 72 61
  6d 65 74 65 72 73 47 6c 6f 62 61 6c 00`) in the list after `FeedbackBuildingGroup`, id word `462` (`0x1CE`) at
  `s_99c`. `0x143727450` (70 B) is **not** a FeedbackParametersGlobal constructor: it writes the std::string
  `"FogBank"` into arg2 (`0x143727473 i[arg2]=0x42676f46`, `0x14372747c w[arg2+4]=0x6e61`, `0x143727487 b[arg2+6]=0x6b`,
  `q[arg2+0x10]=7`, `q[arg2+0x18]=15`, last bytes `0x14372748d b[arg2+7]=0`). The `about` hits on
  `0x14563ca38` inside it are overlapping immediates of `"FogBank\0"`.
- **Reader table and functions.** The handler table at `0x1456774b8` (3 slots) is
  `[0x142909e00, 0x140394bf0, 0x142909790]`. **`0x142909e00`** (4,151 B) is the asset value reader; it takes
  `(settings struct arg1, property-tree iterator arg2)` and calls `0x14290ae40(arg1)` for the inherited/parent
  settings struct. **`0x142909790`** (1,640 B) copies the parent struct into the child: +0x10/+0x14/+0x18, 4×0x2c
  clipping records, 25×0x20 interaction records, the +0x3f0 vector, the 8 memory-limit records at +0x408..+0x4a4
  (5 dwords/words each), then `b[+0x4a8]`, `i[+0x4ac]`, `q[+0x4b0]`, `f[+0x4b8]` (its disassembly writes these
  exact offsets at `0x142909ac0`/`0x142909adb`/`0x142909ae9`/`0x142909af6`), and the vector at +0x4c0..+0x4d0.
  **A second function `0x142909230`** (956 B, called at `0x1429d47b4` in the 31 KB defaults registrar `0x1429d2ba0`)
  parses only the defaults containers (ClippingInfos/InteractionInfos/UnitCountFactor/MemoryLimits/TransportGoods)
  from `properties.xml`-style trees into the thread-local default tables; it is not the asset reader.
- **Struct layout written by `0x142909e00` (PROVEN; fields and helper addresses):**

| off | type | tag (string addr; reader site) | reader/default rule |
| ---: | --- | --- | --- |
| `+0x10` | i32 | `SoundFadeOutDuration` `0x14567a800` (`0x142909e4c lea rax`; len 0x14 instr at `0x142909e58`; dest +0x10 at `0x142909e61 4d 8d 47 10`; reader call `0x142909e70`) | `0x140402180` int reader; properties.xml default 1000 |
| `+0x14` | i32 | `TrafficSoundEmitterCount` `0x14567a818` (`0x142909e75 lea`; len 0x18 at `0x142909e81`; dest +0x14 at `0x142909e8a 4d 8d 47 14`; reader call `0x142909e99`) | `0x140402180`; default 10 |
| `+0x18` | f32 | `FeedbackLeaning` `0x14567a838` (`0x142909e9e lea`; len 0x0f; dest +0x18 at `0x142909eb3 4d 8d 47 18`; reader call `0x142909ebf`) | float reader `0x14042e8e0`; default 1 |
| `+0x1c` | ClippingInfos[4] × 0x2c | `ClippingInfos` `0x145679570` (`0x142909ec4 lea`; loop `0x142909f03..0x14290a03b`, `0x142909f01 48 63 ce 48 6b c1 2c` stride 0x2c) | kinds table `0x14565a1c0` = SmallAnimal (`0x1456501a0`), Person (`0x1456501ac`), Vehicle (`0x14558a840`), HugeVehicle (`0x145650190`); one record: f32 FadeRange + 5 × (f32 ClipDistanceMin, f32 ClipDistanceMax) through `0x142908870` (tag `FadeRange` `0x1456795d0`; `ClipDistances` `0x1456795e0`; levels table `0x145673ae0` = Low `0x145442a64`, Medium `0x145442a70`, High `0x145442a68`, VeryHigh `0x145442a88`, UltraHigh `0x145442a78`; `0x142908710` reads Min `0x145679458` at +0, Max `0x145679468` at +4 with float reader `0x14042e8e0`). Missing fields copy the inherited record or the thread-local default built by `0x142908b40`/`0x142908a70` (zeros) |
| `+0xd0` | InteractionInfos[25] × 0x20 | `InteractionInfos` `0x145679580` (loop `0x14290a0c8..0x14290a1e4`; names table `0x145659c10`, 25 entries) | subreader `0x142908c00`: `DummyIdentifier` (string token at +0), `DummyInteractionDurationMin` `0x145679600` (+8, i64 via `0x14042ead0`), `DummyInteractionDurationMax` `0x145679620` (+0x10, i64), `DummyFadeOutInteraction` `0x145679640` (+0x18 bool via `0x140400350`), `ApproachInDummyDirection` `0x145679658` (+0x19 bool) |
| `+0x3f0` | vector<f32> (begin/end/cap) | `UnitCountFactorByQualitySetting` `0x145679598` (`0x14290a23f`; vector clear at `0x14290a26c..0x14290a26e`; loop `0x14290a275..0x14290a688`; item tag `Item` `0x14547bbdc`/`Item ` `0x14563efd0`; value tag `UnitCountFactor` `0x145679678` at `0x14290a628`; push `0x1428d1910` at `0x14290a61c`) | float reader `0x14042e8e0` into the vector end (`0x14290a649`) |
| `+0x408` | MemoryLimitsConfig[8] × 0x14 | `MemoryLimitsConfig` `0x1456795b8` (`0x14290a6d0`; loop `0x14290a6f6..0x14290a86b`; `t9 = base + (idx*5+0x102)*4` = +0x408 + idx*0x14 at `0x14290a730`; names table `0x145659ce0`: NoLimit `0x145650288`, Tourists `0x145650330`, Productions `0x145650340`, ProductionsNonScaling `0x145650308`, Inhabitants `0x145650320`, Vehicles `0x1456502e8`, Farmfields `0x1456502f8`, Event `0x145490f00`) | subreader `0x142908e20`: `Limit` `0x1456404bc` (+0 i32), `Category` `0x1454cddf8` (+4 word, string mapped by `0x1427b6870`), `DespawnUnitsOnLimitPercent` `0x145679520` (+8 i32), `DespawnFactor` `0x145679540` (+0xc i32), `KeepUnitsCount` `0x145679550` (+0x10 i32); copied at `0x14290a730..0x14290a754` |
| `+0x4a8` | bool | `UseMemoryLimits` `0x14567a848` (`0x14290a872`; dest `0x14290a880 4d 8d 87 a8 04 00 00`; reader `0x140400350` call at `0x14290a892`) | `0x140400350` bool |
| `+0x4ac` | i32 | `MaxUnitSpawnPerAreaPerTick` `0x14567a858` (`0x14290a89e`; dest `0x14290a8ac 4d 8d 87 ac 04 00 00`) | `0x140402180` |
| `+0x4b0` | i64 | `DeleteInactiveSessionUnitsAfter` `0x14567a878` (`0x14290a8ca`; dest `0x14290a8d8 4d 8d 87 b0 04 00 00`; reader `0x14042ead0` call at `0x14290a8e7`) | `0x14042ead0` |
| `+0x4b8` | f32 | `TargetUnitCountFactor_OutOfFrustum` `0x14567a898` (`0x14290a8f3`; dest `0x14290a901 4d 8d 87 b8 04 00 00`; float reader call at `0x14290a910`) | `0x14042e8e0` |
| `+0x4c0` | vector (begin/end/cap, 4-byte items) | `TransportGoodsToRenderConditions` `0x14567a7d8` (`0x14290a91c`; loop `0x14290a952..0x14290ad8c`; push `0x1428cc6a0` at `0x14290ad07`, parse helper protected `0x14bd95fb0` at `0x14290ad1a`) | two 16-bit tokens per 4-byte item; `0x14290ad1f` compares 2 words |

  Struct extends through +0x4d0 (vector cap); no field beyond +0x4d0 exists in this reader. **There is no
  `UnitScaleFactor` field in 117**: `anno_research 117 tag UnitScaleFactor` = "string not in the exe", and the 117
  reader never reads or writes a size scale.
- **Shipped 117 values (assets.xml lines 172858-173107, asset 2002022 "Feedback Parameters Global", GUID 2002022):**

  - `ClippingInfos` effective values (asset overrides merged over properties.xml defaults lines 4128-4209; defaults
    there: SmallAnimal absent, Person FadeRange 10 / Low 30-40 / Medium 30-55 / High 30-80 / VeryHigh 30-85 /
    UltraHigh 30-90, Vehicle FadeRange 20 / Low 70-90 / Medium 70-120 / High 90-160 / VeryHigh 100-180 /
    UltraHigh 110-200, HugeVehicle FadeRange 40 / Low 130-130 / Medium 200-200 / High 400-400 / VeryHigh 450-450 /
    UltraHigh 500-500):

| kind | FadeRange | Low | Medium | High | VeryHigh | UltraHigh |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SmallAnimal | 2 | 15/20 | 15/20 | 25/30 | 40/45 | 50/55 |
| Person | 3 | 30/40 (default) | 30/40 (asset max 40) | 50/60 | 80/90 | 100/110 |
| Vehicle | 10 | 45/55 | 70/80 (asset max 80) | 100/130 | 110/140 | 120/150 |
| HugeVehicle | 40 (default) | 130/130 | 200/200 | 400/400 | 450/450 | 500/500 |

  - `InteractionInfos` asset sets 16 entries (of 25 possible): DummyTalk `talk` 4000-7000; DummyTrade `trade`
    8000-13000; DummyVanish `vanish` 1000-1000 `DummyFadeOutInteraction` 1; DummyLayDown `layDown` 10000-20000;
    DummyFish `fish` 8400-8400; DummyPray `pray` 7800-7800; DummyCelebrate `celebrate` 12000-20000; DummyReact
    `react` 5000-10000; DummySit `sit` 10000-25000 `ApproachInDummyDirection` 0; DummyWorkHammerWall `workWall`
    5000-10000; DummyWorkHammerFloor `workFloor` 5000-10000; DummyWorkShovel `workShovel` 5000-10000;
    DummyWorkThink `workThink` 8000-12000; DummyWorkHands `workHands` 7000-9000; DummyIdle_Vehicle `idle_vehicle`
    5000-15000; DummyDrink_Vehicle `drink_vehicle` 5000-15000. properties.xml `DefaultContainerValues`
    (lines 3926-3934) sets `ApproachInDummyDirection` 1.
  - `UnitCountFactorByQualitySetting`: 0.3, 0.6, 1, 1.2, 1.5 (five Items, Low..UltraHigh).
  - `MemoryLimitsConfig` (8 groups, Limit/percent/factor/keep): NoLimit limit -1, despawn percent -1 (template),
    `DespawnFactor` 10, KeepUnitsCount -1; Tourists 40, Category `SpawnGroupInstance`, DespawnFactor 1, KeepUnitsCount
    -1; Productions 1500, 75 %, DespawnFactor 5, KeepUnitsCount -1; ProductionsNonScaling 100, 75 %, 5, -1;
    Inhabitants 3000, 75 %, 5, -1; Vehicles 750, 80 %, 2, -1; Farmfields 750, 75 %, 2, -1; Event 1000, 75 %, 4, -1.
  - `UseMemoryLimits` 1; `MaxUnitSpawnPerAreaPerTick` 75; `DeleteInactiveSessionUnitsAfter` 60000;
    `TargetUnitCountFactor_OutOfFrustum` 1; `TransportGoodsToRenderConditions` 4 Items: (no good) `Common04`;
    `Intermediate` `Common05`; `Needs` `Common06`; `Material` `Common07`.
  - properties.xml defaults (not in the asset): SoundFadeOutDuration 1000, TrafficSoundEmitterCount 10,
    FeedbackLeaning 1, plus the ClippingInfos rows above.

### 20.4 Which fields are consumed by readable code (and by what)

- **Direct from the asset settings struct (fetched each call with asset 2002022 + protected property getter
  `0x14c5874e0`):**
  - `+0x4ac` `MaxUnitSpawnPerAreaPerTick` and `+0x4b8` `TargetUnitCountFactor_OutOfFrustum`:
    **`0x143c35da0`** (called from `0x14302c250`) reads `i[r5+0x4ac]` at `0x143c360bd` (`home_10 = i[v25+0x4ac];
    if <= 0 -> 0x7fffffff`, used at `0x143c36499` as `float(i[..])/float(v26) * float(home_10)`), and
    `f[r5+0x4b8]` at `0x143c362ca` (`t6 = float(v51) * f[home_20+0x4b8]`). This is the area spawn budget/out-of-frustum
    target used by the street-life unit manager.
  - `+0x4a8` `UseMemoryLimits` and `+0x4b0` `DeleteInactiveSessionUnitsAfter`: **`0x142cfd340`** copies them to
    B+0x6420 / B+0x6428 (20.1). Readable readers of B+0x6420: `0x142cff710`, `0x142cfdcb0`, `0x143c38a80`,
    `0x143d42220` (all gate unit-list/limit work on UseMemoryLimits!=0). B+0x6428 has no readable reader (only
    protected `0x14d5a0070` reads it -> UNKNOWN; field name says inactivity deadline in ms).
  - `+0x408` `Limit` (memory group `idx`): **`0x143d430d0`** (`t2 = float(i[v1 + t1*20 + 0x408])`, optionally ×
    float arg2 quality factor, returned as int; called from area logic; `0x143d43180` also reads `+0x40c`).
  - `+0x40c` `Category` word: **`0x143d42f60`** (`t2 = i16(w[v1 + t1*20 + 0x40c])`; branches 1/2/3 build a key from
    area/spawn-group/spawn-group-instance) and **`0x143d43180`** (same word; formats
    `"{} Area {} SpawnGroupType {} ID {}"` for the category).
  - `+0x410` `DespawnUnitsOnLimitPercent`: **`0x143d42220`** (`t2 = i[v2 + (t1 + (t1+0x34)*4 + 0x34)*4]` =
    idx*20 + 0x410), stored at `[v3+0x3c]`, and **`0x143d41370`** (`i[t8+0x410]` at `0x143d4153d`).
  - `+0x414` `DespawnFactor`, `+0x418` `KeepUnitsCount`: **`0x143d41370`** (`t10 = i[t8+0x414]`, `t11 =
    i[t8+0x418]`; compares `100 - 100*current/limit` with DespawnUnitsOnLimitPercent, applies DespawnFactor and
    KeepUnitsCount; returns flag/count into `arg1+0x98`).
  - `+0xe9` `InteractionInfos[i].ApproachInDummyDirection`: **`0x143e30af0`** (at `0x143e30bfc 42 0f b6 84 00 e9 00
    00 00 movzx eax, byte [rax+r8+0E9h]`; sets area-unit behaviour `b[+0x68] = (ApproachInDummyDirection!=0)+1`),
    **`0x143c39820`** (at `0x143c3a4ef`), and overlay marker drawing **`0x143665860`** (at `0x143665d8e b[i16(r10)*32
    + r9 + 0xe9]`, flips the ±0.3 m offset).
  - `+0xe8` `InteractionInfos[i].DummyFadeOutInteraction`: **`0x143e30d70`** (at `0x143e31166 42 0f b6 94 00 e8 00 00
    00 movzx edx, byte [rax+r8+0E8h]`; toggles actor flag bit 0 at `+0x44`: `0x143e31178 xor byte [rdi+44h],cl`).
  - **`0x143d3b1e0`** fetches the settings struct and passes it in a callback functor (vtable `0x14578a8f8`) into
    protected `0x1513ed8e0`; its vtable slots 0/2 go to protected `0x151538710`/`0x151535820`, slot 3
    `0x143e5f030` returns a constant data pointer `0x146e26080`. Which offsets are read there is **UNKNOWN**
    (protected).
  - Remaining asset-2002022 takers go into protected code at/above the limit: `0x14d598890` (0x14d598a19),
    `0x14ef89500` (0x14ef89543), `0x1513ebdc0` (0x1513ebe27). Their field use is **UNKNOWN**.
- **From the session copy in B (F+0x50):**
  - **B+0x16268 / +0x1626c / +0x16270 = (FadeRange, ClipDistanceMin, ClipDistanceMax) for one kind**, 12-byte records
    (kind index 0..3 = SmallAnimal, Person, Vehicle, HugeVehicle; chosen quality level). Readable consumers:
    - **`0x143e2e500(dist2, arg2 seed, kind arg3, out arg4)`**: `r1 = 0x142cf8910()`; `t3 = q[r1+0x50] +
      i16(arg3)*12`; `t4 = (1-lot)*f[t3+0x1626c] + lot*f[t3+0x16270]`, `lot = ((arg2 & 0xfff) mod 37)/37`
      (`0x143e2e581`, constant `0.0270270277` at `0x146323864`); if `dist2 > t4*t4` -> out = 0, returns gone; else
      `t5 = t4 - f[t3+0x16268]`, `t6 = t5*t5`; if `t6 > dist2` -> out = 1.0; else `share = 1 - min(1,
      (dist2 - t6)/(t4*t4 - t6))` (`0x143e2e584 c5 fa 5c 9c 88 68 62 01 00 vsubss xmm3,xmm0,[rax+rcx*4+16268h]`).
      Called from `0x143157670` (arg8 != 0), which else tests only max (`0x143157764`).
    - **`0x143724240(arg1, arg2)`**: computes squared distance from camera to the building box × camera factor
      `f[camera+0x64]`; takes `kind = b[ptr->+0x38]!=0 ? 3 : 1`, then
      `t35 = f[q[F+0x50]+kind*12+0x16270]` (`0x143724600 c5 fa 10 84 88 70 62 01 00`), returns dist2 <= t35².
      Called from `0x1437238a0`.
    - **`0x143157670`** (called from `0x143d57e90`, `0x143d64540`): max test `f[q[F+0x50]+kind*12+0x16270]` at
      `0x143157764`, or `0x143e2e500` fade share when arg8 != 0.
    - **`0x143d6f560`** and **`0x143d70cf0`**: camera-box distance test against
      `f[q[F+0x50]+i16(arg1+0xa2)*12+0x16270]` (`0x143d6f6aa`, `0x143d70e3a`).
    - Relation to clipping: the destination layout/roles are proven by the consumers above and by B's ctor defaults
      (`+0x16268..+0x16270`). That the 12 bytes come from the asset's 44-byte ClippingInfos records for the chosen
      quality level is **INFERRED** (the copy loop is in protected `0x150cd4830`/`0x150cd2030`, **UNKNOWN**; the older
      analysed-build note `data-loading-speed.md` says the copy selects the quality level and packs 4×12 bytes, lead
      only).
  - **B+0x6408/+0x6410 (vector of quality factors; INFERRED copy of UnitCountFactorByQualitySetting):** **`0x143c48e40`**
    (called from `0x143d42220` at `0x143d422da`): reads global `0x1472e6638`, `0x14746ec58` +0x44 -> record +0x60
    index, bounds against `(q[B+0x6410]-q[B+0x6408])>>2`, returns `f[q[B+0x6408] + idx*4]` (`0x143c48e6a 48 8b 89 08
    64 00 00; 0x143c48e7a 49 8b 81 10 64 00 00; 0x143c48e88 c5 fa 10 04 91 vmovss xmm0,[rcx+rdx*4]`), else 1.0f. It is
    the quality factor used to scale crowd/unit limits (e.g. in `0x143d430d0` via arg2); the copy from asset
    +0x3f0 into this vector is inside protected `0x150cd4830` (UNKNOWN).
  - **B+0x6420 (UseMemoryLimits)** gates `0x142cff710` (area list setup) and `0x142cfdcb0` (a hash lookup returning
    `0x7fffffff` when off); also read at `0x143c38a80` and `0x143d42262`.
  - **No readable consumer found (NOT FOUND in readable code; `0x10`/`0x14`/`0x18` could only be read inside the
    protected copy/getter functions, UNKNOWN):** `+0x10` SoundFadeOutDuration, `+0x14` TrafficSoundEmitterCount,
    `+0x18` FeedbackLeaning, `+0x4c0` TransportGoodsToRenderConditions, and the InteractionInfos duration fields
    +0xd8/+0xe0.

### 20.5 AreaFeedbackManager (RTTI string 0x1456f9a10)

- `anno_research 117 text "AreaFeedbackManager"` finds the string at `0x1456f9a10` and **one** user:
  `0x14e2b0e41` in function `0x14e2b0de0`. Both are at/above `0x1478ed000`; **not inspected**. Therefore
  AreaFeedbackManager's vtable, constructor, fields and methods are **UNKNOWN**; no claim is made about its internals.
- What readable code shows about the area side (not claimed to be named AreaFeedbackManager): the session area
  list is reached via `0x140472030()` returning `q[session+0x288]` (`0x14047204e..0x140472084`), with vector of
  16-byte entries at `+0x80..+0x88` (entry+8 = area object).
  - `0x142cfbac0` walks that list and calls callback vt2 on each area.
  - `0x14302c980` / `0x14302cfd0` (Lua Hide/UnHide) manipulate `area+0x50` map entries (byte +0x80 flag, id at
    +0x30) and call `0x143c3c380(area+0x90, id)`; `area+0x90` is the per-area unit manager, with fields
    +0x164/+0x16c bounds (used at `0x14302c9ee..0x14302ca32`), +0x184 next id, +0x2b8 list, +0x2f0 map, +0x300/308,
    +0x320, +0x3b8. Its class name is **UNKNOWN**; a protected function `0x14e2b0de0` is the only string tie to
    "AreaFeedbackManager".
  - `0x143d3ec40` (vtable target in 20 tables) computes `q[F+0x50] + i16(w[group+0x64])*0x74` (`0x143d3ecb3 4c 8b 70 50;
    0x143d3ecd6 48 6b c9 74 imul rcx,rcx,74h`); what that pointer is used for was not decoded.

### 20.6 Viewer impact: what to apply for 117 people, units and crowds

- **Size:** 117 has **no UnitScaleFactor** (tag absent from exe, asset silent, reader has no such field). Do not apply
  any global size factor from FeedbackParametersGlobal to 117 people, units or crowds. Building feedback actors keep
  their `.fc` scale (element 9); street-life unit size has no FeedbackParametersGlobal input in 117.
- **Distance thinning (people/units):** the global distance rule for 117 is the ClippingInfos table above, copied to
  the session manager per chosen quality level. For local feedback actors and other feedback units the engine uses
  per-actor reach `reach = (1 - lot)*ClipDistanceMin + lot*ClipDistanceMax`, `lot = (actor_seed & 0xfff) / 37`
  (`0x143e2e500`), fade share over `[reach - FadeRange, reach]`, gone beyond reach, and the near test uses
  `ClipDistanceMax` (`0x143724240`, `0x143157670`, `0x143d6f560`, `0x143d70cf0`). The viewer's existing `reach.rs`
  already reads `ClippingInfos` per kind/level and applies this formula (§17); for 117 the effective numbers are the
  table in 20.3 (notably Person FadeRange 3, High 50/60, VeryHigh 80/90, UltraHigh 100/110; Vehicle fade 10, High
  100/130, VeryHigh 110/140, UltraHigh 120/150; SmallAnimal fade 2, High 25/30, VeryHigh 40/45, UltraHigh 50/55;
  HugeVehicle defaults fade 40, 130..500). Nothing in this job requires a new per-person size or lean.
- **Leaning:** parsed/stored (`FeedbackLeaning`, default 1, `+0x18`), but no readable 117 consumer was found; do not
  drive actor leaning from it (protected copies are UNKNOWN; the 1800 twin note also says dead, but that is 1800
  evidence only). SoundFadeOutDuration and TrafficSoundEmitterCount are likewise stored without a readable consumer.
- **Crowds / street life / parades (not needed for a single asset):** the rest of the asset is the global
  crowd/unit manager control: `UnitCountFactorByQualitySetting` 0.3/0.6/1/1.2/1.5 (via `0x143c48e40` and limit
  scaling in `0x143d430d0`), `MemoryLimitsConfig` (8 groups: session/area/spawn-group limits, despawn percent,
  despawn factor, keep count; read by `0x143d41370`, `0x143d430d0`, `0x143d42220`, `0x143d43180`, `0x143d42f60`),
  `UseMemoryLimits` 1 (gates limits), `MaxUnitSpawnPerAreaPerTick` 75 (`0x143c35da0`), `DeleteInactiveSessionUnitsAfter`
  60000 (B+0x6428, protected consumer), `TargetUnitCountFactor_OutOfFrustum` 1 (`0x143c35da0`). If street crowds are
  ever shown, these are the counts/limits to apply; local `.fc` actors are not limited by them.
- **Lua controls:** `ToggleAllFeedbackUnits`, `HideFeedbackInArea`, `UnHideFeedbackInArea`, `SetBehaviourFilter`
  are script/debug hooks (hide/show feedback units in an area, behaviour debug visualisation, debug flag bits) — not
  needed for the viewer's single-asset preview; `SetBehaviourFilter` feeds only debug overlays in readable code.
- **Not needed for viewer today:** InteractionInfos bools affect street/area unit behaviour (0x143e30af0/0x143e30d70)
  and overlay markers (0x143665860); durations are stored but no readable consumer found (protected consumers
  UNKNOWN). Building `.fc` actor timeline is unaffected.

### 20.7 UNKNOWN / not inspected (targets >= 0x1478ed000)

- AreaFeedbackManager string user and function: `0x14e2b0de0` (`0x14e2b0e41`) — class/vtable/ctor/fields UNKNOWN.
- CSessionFeedbackManager protected vtable slots: 0 `0x142cf8620` -> `0x14d590080` (secondary vtbl slot 0
  `0x142da69a0` -> same), 1 `0x142cf8970` -> `0x14d595ed0`, 2 `0x142cf8b70` -> `0x14d5971f0`, 24 `0x142cfd830` ->
  `0x14d59e160`, 48 `0x142cfea60` -> `0x14d5a0070`, 51 `0x142cf8db0` -> `0x14d5979e0`; B vtable slot 0 `0x143c46160`
  -> `0x150cab250`; `0x142cff710` tail -> `0x14d5a1ed0`; `0x142cfdb40` -> `0x148304ba0`; `0x142cf9310` bit 28/55 ->
  `0x14d59da00`; `0x142cfbac0` callback -> `0x142cfd1b0` -> `0x1510b9f30`; `0x142cfd340` -> `0x150cd4830`;
  `0x142cfd4e0` -> `0x150cd2030`; all asset 2002022 property structs go through `0x14c5874e0` (protected).
- Asset-2002022 consumers in protected code: `0x14d598890`, `0x14ef89500`, `0x1513ebdc0`; `0x143d3b1e0` callback
  targets `0x151538710`, `0x151535820` (via `0x1513ed8e0`).
- Lua `UnHideFeedbackInArea` -> protected `0x14d59da00`; `0x1442ed4e0` helper (423 instructions, Lua class setup)
  internals beyond the four method bindings were not decoded; `HideFeedbackInArea`'s `0x1423b7450`/`0x1430ad990`
  semantics (string/list flags) not fully traced.
- Unproven: whether protected copies or consumers read `+0x10`/`+0x14`/`+0x18`, `+0x4c0`, InteractionInfos
  durations +0xd8/+0xe0; semantics of B+0x6428 (DeleteInactiveSessionUnitsAfter) and of F+0xd0/+0xd1/+0x2d8 in
  protected gameplay code; exact link between the property name registration `0x143ad9d00` (id 462) and table
  `0x1456774b8`; how the property loader fills arg1/arg2 of `0x142909e00` (INFERRED through the table slot 0).
