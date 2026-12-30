# Anno 1800 animation selection (which clip, when) — exe decode

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. String anchors (file offset -> VA via section table)](#1-string-anchors-file-offset---va-via-section-table)
- [2. Config readers (.cfg nodes)](#2-config-readers-cfg-nodes)
- [3. Runtime: per-object sequence state](#3-runtime-per-object-sequence-state)
- [4. Feedback (.fc) idle actor](#4-feedback-fc-idle-actor)
- [5. Desync](#5-desync)
- [6. Viewer impact](#6-viewer-impact)
- [7. Placement gates: condition mask and running sequence (from Old docs, batch-09)](#7-placement-gates-condition-mask-and-running-sequence-from-old-docs-batch-09)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/render/src/poses.rs`.

Anno 1800 only (`Anno1800.exe`, Steam build in `Bin\Win64`). Ghidra project `ghproj_anim`, decompiler + disassembly.
Status labels: PROVEN (read in code at the cited address), INFERRED (layout/name match, consumer not read),
UNKNOWN (not traced yet), NOT PRESENT (looked for, absent).

## 1. String anchors (file offset -> VA via section table)

| String | VA | Code refs |
|---|---|---|
| `SEQUENCE` | 0x1451ea890 | type-name tables only (0x144fc0c80, 0x144fd55f0, 0x145f04810) |
| `ANIMATION` | 0x1451ea8a0 | type-name table 0x145f04828 |
| `SequenceID` | 0x14516e778 | 0x141cc835b (SEQUENCE reader), 0x14402d08c (feedback DefaultState), others |
| `Track` / `TrackID` / `TrackElement` / `Type` | 0x1451ebca8 / 0x1451eb7d8 / 0x1451eb7c8 / 0x145058714 | 0x141cc8f30, 0x141cc93d0 |
| `LoopCount` | 0x1451ea2f0 | 0x141c8babe (ANIMATION reader) |
| `StartTime` / `EndTime` | 0x1450df3b0 / 0x14510ba68 | track element readers 0x141dbb470.. |
| `CurrentSequenceID` / `CurrentSequenceSpeed` / `CurrentSequenceStartTime` / `IdleSequenceID` | 0x145144078 / 0x145144198 / 0x145144178 / 0x145144168 | 0x14106a1c0 (per-object state serializer) |
| `DefaultFeedbackSequence` | 0x1452d9fe8 | 0x1422115ec |
| `Animations`, `AnimationLodLevel`, `BlendTime`, `Speed` as an ANIMATION field | — | `Animations` only as a table entry (0x1451ef808); `AnimationLodLevel`, `BlendTime`, `LoopCount` in SEQUENCE: NOT PRESENT as strings / fields read |

## 2. Config readers (.cfg nodes)

### 2.1 SEQUENCE — PROVEN
Vtable 0x1451ecaa8 (RTTI ptr at 0x1451ecaa0). Reset 0x141cc8210, reader 0x141cc8330 (after base reader 0x141c96fc0),
finalize 0x141cc9800 (vtable slot +0x10 at 0x141cc8320 sets flag `[+0x14] |= 4` then jumps to it).

| Offset | Field | Type | Default (reset 0x141cc8210) |
|---|---|---|---|
| +0x18 | `SequenceID` | i32 | 0 |
| +0x1c | (duration, computed) | u32 ms | 0, set by finalize |
| +0x20 | `Looped` (string 0x1451127e8) | bool | 1 |
| +0x24 | `Speed` (0x14507ba34) | f32 | 1.0 |
| +0x28 | `DisableEffects` (0x1451ebc68) | bool | 0 |
| +0x29 | `RestartEffects` (0x1451ebcc0) | bool | 0 |
| +0x30 | `Track` map: key `TrackID` (u32) -> vector of TrackElement* | map | empty |
| +0x40 | multimap StartTime -> element (built by finalize) | | |
| +0x50 | set of type-3 elements (built by finalize) | | |

Tracks: `Track` nodes (0x141cc8f30) each with `TrackID`, then `TrackElement` list (0x141cc93d0); each element's
`Type` int picks the class in factory 0x141e5d2a0 and the element's vtable +0x18 reads it.

Finalize 0x141cc9800 (PROVEN): `duration(+0x1c) = max over all elements of EndTime(+0xc)`; elements inserted into the
+0x40 multimap keyed by StartTime; for type-0 elements on the same `ModelID`, element+0x18 =
max(previous element's EndTime, own StartTime) (INFERRED: a hand-over / blend start; no blend-time field exists).

Editor property path 0x141cc9f90 (ids 0xba..0xc7) multiplies element StartTime/EndTime by `Speed` when Speed != 1 and
the getter 0x141cc8c00 divides them back (PROVEN for the editor path; whether loaded files are pre-scaled is UNKNOWN —
the file reader 0x141dbb470 stores raw values).

### 2.2 TrackElement types — PROVEN (factory 0x141e5d2a0, readers via vtable +0x18)

| Type | Vtable | Reader | Fields (offset) |
|---|---|---|---|
| 0 animation | 0x1451fa5e8 | 0x141dbb470 | StartTime +8, EndTime +0xc, ModelID +0x10, AnimationID +0x14 |
| 1 particle | 0x1451fa620 | 0x141dbb790 | StartTime +8, EndTime +0xc, ParticleID +0x10 |
| 2 condition | 0x1451fa658 | 0x141dbb5d0 | StartTime +8, EndTime +0xc, Condition +0x10 |
| 3 attachment | 0x1451fa5b0 | 0x141dbd170 | StartTime +8, EndTime +0xc, GUID +0x10, Looped +0x14, ModelID +0x18, SkeletonID +0x1c, BoneID +0x20 |

So a clip is chosen by a type-0 element: `ModelID` (which model in the cfg) + `AnimationID` (index into that model's
ANIMATION list — INFERRED, the indexer is not traced), active from StartTime to EndTime (ms, INFERRED unit) inside
the sequence.

### 2.3 ANIMATION — PROVEN
Vtable 0x1451eff98, reset 0x141c8ba20, reader 0x141c8ba80:
`FileName` (string) +0x18, `LoopCount` i32 +0x38, `Scale` f32 +0x3c. No Speed / StartTime / BlendTime field.
Default values of LoopCount/Scale: reset 0x141c8ba20 not decoded (UNKNOWN).

### 2.4 Related node read at 0x141ccb370 (vtable 0x1451ecf58) — PROVEN fields, role UNKNOWN
`Conditions` +0x18, `AnimationTime` f32 +0x20, `AnimationMode` +0x24.

## 3. Runtime: per-object sequence state

Per placed object (component at `obj`): `obj+0x18` -> 0x18-byte block (grown to 0x48 by 0x141069c10), PROVEN by
setters 0x141069410 / 0x141069480 / 0x141069500 / 0x141069570 / 0x1410695e0 and savegame reader 0x14106a1c0:

| Block off | Field | Default |
|---|---|---|
| +0 | CurrentSequenceID | -1 |
| +4 | CurrentSequenceSpeed | 1.0 |
| +8 | CurrentSequenceStartTime (i64) | sentinel global 0x1462c2ee0 ("unset") |
| +0x10 | IdleSequenceID | -1 |
| +0x14 | dirty byte | 0 |

Sequence info lookup 0x140ca8820 (PROVEN): FNV-1a hash map on the object's cfg resource (`objdesc+0x30`) keyed by
sequence id, returns `node+0x14` = {+0 duration i32, +4 looped byte, +8 speed f32}. INFERRED: this is a copy of
SEQUENCE +0x1c/+0x20/+0x24 (offsets and types match; 0x140c06290 returns +8 as a float with 1.0 fallback). The map
insert site is UNKNOWN. 0x140ca88c0 = "has sequence id" on the same map.
>
> **Job 216 / 216A, 2026-12-30:** `0x140ca8820` sequence map source refined: `.ifo` reader `0x140ca9660` reads `<Sequence> Id/Duration/Looped/Speed` into a map with matching record layout (`0x140caa76c..0x140caa804`), and `.ifo Duration = maxEndTime/Speed` (9 checked Speed≠1 sequences); exact map identity between `0x140caa7dc..0x140caa804` and `0x140ca8820` still INFERRED. Viewer reads `.ifo Duration` directly.

### 3.1 Selection + start rule — PROVEN, 0x141069cf0 (activation)
1. If IdleSequenceID is not in the cfg's sequence map, look up the object's asset component (0x14200f490, component
   0x152) and take `table[0x1462da328 + 0xea0 + asset.short(+0x16)*4]`; if that id exists in the map **or the map is
   non-empty**, set IdleSequenceID to it (0x141069570). The contents of the global id table at 0x1462da328 are UNKNOWN
   (not traced to its loader).
2. If CurrentSequenceID is not in the map, CurrentSequenceID = IdleSequenceID.
3. If CurrentSequenceID != -1 and StartTime is unset:
   - `now = [[GS:0x58][0] + 0x1580] + 0x508` (game clock; INFERRED ms).
   - not looped (or no info): `StartTime = now + 100`.
   - looped: `StartTime = now + 100 - rand(0, duration)` with 0x141fa95d0 (uniform int, inclusive bounds, global
     RNG from 0x1402667e0()+0x40).
4. Play: 0x1410692b0(obj, CurrentSequenceID, StartTime, Speed) (writes the block, sets dirty).

Changing sequence: 0x141069150 / 0x1410691e0 (same id -> only speed changes; different id -> only if in map, then
0x1410692b0). Idle change: 0x1410696c0 (if current == old idle, switch current to the new idle).
State 8/9/0xd/0xe in 0x141069ef0 resets StartTime to unset and Current = Idle when Current == -1.
Savegame/net sync 0x141068150: if StartTime > 65000, `StartTime %= duration` (or 1 if that leaves it unset/0 duration).

### 3.2 Clip evaluation inside the sequence — PROVEN (reader -> player -> clip)

The evaluator is the sequence-player node tick, not a separate "clip picker":

1. `sub_141cbf5d0(player, …)` walks the active node list at player+0x28 and calls `sub_141dbb960(node, …)`
   for each node (0x141cbf5d0-0x141cbf768).
2. `sub_141dbb960(node, …)` is the node clock. It reads the game clock `[0x4d60]+0x34`, node start +0x20,
   speed +0x2c, time +0x34, local time +0x3c, last +0x40 and loop index +0x44. It adds
   `(now - last) * speed` to +0x34, clamps a non-looped node to `duration - 0.001` (subss at
   0x141dbba62), computes `loopIndex = time / duration` and `local = fmod(time, duration)`, then calls
   `sub_141dbbd40` (clip chain update as the time crosses an event boundary) and `sub_141dbc1d0` (event
   dispatch). The node length +0x1c is the finalize value from `sub_141cc9800` (max EndTime).
3. `sub_141dbc1d0(node, …)` walks the element map at node+0x48 in StartTime order. A type-0 element at or
   before the node's local time is started by `sub_141dbc620`; a type-1 element goes to
   `sub_141cb48b0`, type-2 to `sub_141dbc3a0`, type-3 to `sub_141dbc3a0` (0x141dbc1d0-0x141dbc393). **WRONG, 2026-12-28 (job 98): type 3 is not sent to `0x141dbc3a0`; the event loop does nothing for type 3 at start (`0x141dbc24d`), only type 2 goes to `0x141dbc3a0` at `0x141dbc25d`; type 1 has its own branch `0x141dbc26b`, type 0 `0x141dbc620`. See `ANNO1800-ANIMATION-MAP.md` Job 98 (c).**
4. `sub_141dbc620(node, element)` resolves the element's ModelID through `sub_141cbfb90(modelList, 2,
   ModelID)`, indexes the model's ANIMATION list at `model+0xb8` with the element's AnimationID
   (`*(element+0x14)`), reads the ANIMATION `LoopCount` +0x38 and `Scale` +0x3c, and calls
   `sub_142398460` with the node start, event start/end, speed/scale and blend value. That call is what
   starts the sampled clip (0x141dbc620-0x141dbc80c).

So the active clip is the type-0 element whose [StartTime, EndTime) contains the node's local time; the
clip's own time is `(local - element.StartTime) / ANIMATION.Scale`, wrapped by the clip duration while
the event remains active. `sub_142398460` is the animation player; it receives the sequence node, the
MODEL's ANIMATION entry and the clip chain value at element+0x18.

The viewer's `Animation/SequencePlayer` is a transliteration of this chain (tick fields +0x34/+0x3c/
+0x44, event map, type-0 start). It is not a viewer-side clip picker. The clip sampler itself
(`RdmAnimationJoint.Sample`) brackets the time between the key on either side (`[lo, lo + 1]`); before
the 2026-12-05 fix it sampled `[lo - 1, lo]`, so every time between two sparse keys returned the earlier
key unchanged and the fishing boat stood still between its 0 s and 3.4 s keys.

### 3.3 Type-2 condition events — PROVEN and applied at sequence start

`sub_141dbc3a0` dispatches on the element type:
- type 1 enters the particle refcount/visibility path at `0x141dbc40a`;
- **type 2** at `0x141dbc3ef` executes `or dword ptr [arg3], [element + 0x10]` — the element's
  `Condition` is OR-ed into the object's condition mask;
- type 3 is the attached-object path.

The stop handler `sub_141dbc550` returns immediately for type 2 (`0x141dbc5a2`): it does **not** clear the (confirmed 2026-12-28, job 98; see `ANNO1800-ANIMATION-MAP.md` Job 98 (c))
bit. A condition, once set, stays set for the object's lifetime. For the shipped sequences the relevant
type-2 elements start at 0, so `SequenceConditions.AtStart` ORs those conditions into the placement's
`Mesh/Conditions` before the particle/visibility gates are evaluated. On the fishing boat
(`fishing_boat_campaign.cfg`, `CurrentSequenceId 0`) this sets bit 32 and lets `ship_smoke01.rdp` and
`water_wave_ship_move_01_loop.rdp` pass the `VISIBILITY_TRANSFORM Conditions 32` gate. The smoke render
was verified in the 2026-12-05 `boat-mask` run. Conditions set by a type-2 element that starts later in
the sequence are not re-evaluated after load.

**Hull motion blocker:** `fishing_boat_walk_01.rdm` animates the 15-bone rig; `SKN_root` translation is
constant and `SEQUENCE 0` has no root translation. The island placement carries no path, waypoint or movement
record, and no navigation component is decoded. The hull therefore cannot be animated from this object's
animation data; moving it would require the engine's navigation/movement producer, which is **UNKNOWN / NOT
FOUND** in this dataset. This is a data/engine gap, not a clip-selection gap.

**Click / movement (viewer vs engine):** the viewer's click path is `ObjectInspector.Pick` plus
`Dx12Viewer.SelectAt`, i.e. a viewer-side ray pick that publishes Object Info. It is not the engine's input or
selection system, and no Shift+click/placement move is implemented. The shipped gamedata for Guid `101198` is a
static `AreaObjectManager` record: `Position`, `Direction`, `Scale`, `Mesh/Conditions`, `Mesh/SequenceData`,
`MeshFlags`; `fishing_boat_campaign.cfg` has only `MAIN`, `MODEL`, `MATERIAL`, `PARTICLE` and `SEQUENCE` blocks.
There is no `UNIT`, `Navigation`, `Path`, `Waypoint`, `Movement`, `Speed` or command component in either the
record or its config tree.

The engine's controllable-unit path is decoded separately:
`rdgs::CPropertyCommandQueue::GoToPosition` `0x140d6b400`, `AddCommand` `0x140d2e410`, `SetCommand`
`0x140d2e850`, `ClearCommands` `0x140d2eaa0`, `RegisterControllableVehicle` `0x140d33860`, and
`rdgs::IBaseCommand::GoToPosition` `0x1413b6b80`. The move itself is
`rdgs::CCommandGotoPosition::WalkToWaypoint` `0x1413bfbf0` and the `Walking` property:
`CPropertyWalking::Goto` `0x140df9190`/`0x140df98b0`, `OnStartMoving` `0x140dfa190`,
`UpdateStaticMovementParameters` `0x140dd9ea0`, `OnFinishMoving` `0x140dddfe0`, `Stop` `0x140ddfa70`.
Movement is the `Walking` component's `PathPlannerLayer`. The gamedata that carries those components is a player
ship asset: the `TradeShip` asset GUID `101321` (Tourism Ship) has `<Selection>`, `<Walking>` with
`<PathPlannerLayer>Water</PathPlannerLayer>` and `<ForwardSpeed>4.4</ForwardSpeed>`, and `<CommandQueue>`.

The `FishingBoat` unit asset GUID `141661` (`TrafficFeedbackUnit`, `UnitType Ship`, cfg
`data/graphics/vehicle/fishing_boat/fishing_boat.cfg`) has only `UnitType` and `CfgPath`; its class GUID
`141657` (`FeedbackUnitClass`) is `DefaultBehaviour FishingBoat`, `SpecialPathPlannerLayer Fishery`,
`ClassFlags IsChild`. That is the ambient traffic-feedback system, not a player-controllable unit: it has no
`Selection`, no `CommandQueue`, no `Walking`/`ForwardSpeed`, and its `FishingBoat` behavior is driven by the
fishery's feedback graph. A click cannot move the placed fishing-boat prop, and the traffic unit itself is not a
command target. A click-move test needs a real `TradeShip`/`WarShip` asset with a command queue, not this prop.

### 3.4 Still not applied

- **Type-1 particle events**: `sub_141cb48b0` starts the particle system, but the viewer’s sequence
  player still dispatches only type-0 clips and the load-time condition mask.
- **Type-3 events are Wwise-audio, not attached-object visual actions (run `cbfa324b`):** the three type-3 elements in selected sequences carry GUIDs `239298` and `239301`, which resolve in `assets.xml` to `wwe_sfx_fbd_ani_hammer_os` and `wwe_sfx_fbd_ani_axe_os` (Template Audio). The engine's event switch `sub_141dbc3a0` reaches case 3 at `0x141dbc530`, restores the frame and returns true without touching a model or bone (the earlier `{ModelID, SkeletonID, BoneID}` reading was an inference). **confirmed 2026-12-28 (job 98): type 3 is Wwise-audio, but the `{ModelID +0x18, SkeletonID +0x1c, BoneID +0x20}` fields ARE real and read: `0x141dbcb70` builds 24-byte sound source records from them and `0x141dbce60` positions them at the bone/model; one-shots are posted by `0x141dbca00` during the builder probe `0x141dbc040`, not by the event loop; see `ANNO1800-ANIMATION-MAP.md` Job 98 (c).** The viewer therefore counts them as audio events in the sequence audit, not as an unimplemented visual rule; no pixels are omitted.
- **Clip blend window**: element+0x18 is passed to `sub_142398460`; the viewer starts the clip at the
  element's StartTime and does not blend the preceding clip.
- **Looped phase**: 0x141069cf0 starts a looped sequence at `now + 100 - rand(0, duration)` through
  `sub_141fa95d0`; the viewer starts at the scene clock without the engine RNG phase. The 27 gameplay
  callers of `sub_141c555f0` are still not decoded; the island document's `CurrentSequenceID` is used
  as the object state instead.
- **WaveParticle water interaction** **[Job 189, engine facts confirmed 2026-12-29; see "Job 189".]** : a `WaveParticle 1` material goes through the engine's own **pass type 9
  "Wave Particles"** (`0x141c39390` → `sub_141edfa10`), not the colour pass. The shipped `ParticleWave` technique
  declares `RenderTarget[0] = RTT_PHYSICAL_WAVES_COLOR_1` (`particle.fx:1249`), RTT index 13; `FUN_141ec4440`
  creates it as the `RT_PHYSICAL_WAVES_1` + `RT_PHYSICAL_WAVES_NORMAL` set at `this+0xd8`, but the runtime target is
  **dynamic**: pass 9's vtable `+0x28` bind `0x141dae490` binds `bundle[wp]` with `wp = [watermgr+0x194]&3` (the
  compute input pair); see `ANNO1800-WATER-ENGINE-MAP.md` §6.3 (job 1, 2026-12-26). The executor writes
  `cParticlePhysicalWavesArea` from the surf previous/input window (`[watermgr+0x1a8], [+0x1ac], 1/[+0x1b0]`) and
  selects the mode-6 technique `sub_141cb6f40` / `PARTICLE_WAVE_PARTICLE`. The viewer now builds that PSO and draws it into the
  physical-wave read parity before the surf dispatch, but the A/B frame diff and the `cPhysicalWavesMap0` readback
  are still identical with the draw enabled and disabled; the wake is therefore **not yet visible**, and the viewer
  status is CLOSE/BLOCKED rather than PROVEN. The remaining work is the draw's shader output/area binding, not the
  pass target.

## 4. Feedback (.fc) idle actor
- Loop DefaultState fields (0x14402d050) incl. `SequenceID` +0x24, `ForceSequenceRestart` +0x28: PROVEN (existing
  viewer notes).
- Applier 0x144032940: calls `[runner+0x60]->vtable[0x30]` (PROVEN call site; target class not resolved — UNKNOWN),
  then elements via 0x144032270, then `loop+0x60` element container vtable +0x10.
- What an idle actor plays: UNKNOWN beyond "the DefaultState SequenceID of the running loop". INFERRED it goes through
  the same per-object sequence block (Section 3), since the actor is a cfg object with a SEQUENCE map; not traced.
- `DefaultFeedbackSequence` is read at 0x1422115ec (properties default; consumer UNKNOWN).

## 5. Desync
- Object sequences: random phase for **looped** sequences only, `rand[0, duration]` subtracted from the start time
  (0x141069cf0 + 0x141fa95d0). Non-deterministic (global RNG), not address-hashed. PROVEN.
  **Re-read in the installed exe (job 20, 2026-12-27):** in `0x141069cf0` (`0x141069e2e`) the RNG comes from
  `0x1402667e0()` (returns the session RNG component `q[session+0x3e8]` when present; the generator object is at
  `+0x40`); the draw at `0x141069e3c` is `0x141fa95d0(rng, 0, i[seqInfo])` inside the sequence cache object
  (`0x140ca8820` returns duration at `+0`, looped at `+4`). `0x141fa95d0` re-reads the 93-byte function: it
  advances the generator via `0x141fa9710` and returns `((u32draw * (max-min+1)) >> 32) + min`, i.e. a uniform
  **integer** 0..duration (ms) inclusive, not a float. The start saved at `0x141069500` is
  `start = clock + 100 - draw` for looped sequences (`0x141069e61..0x141069e6e`: session clock
  `[[thread[0x88]+0x1580]+0x508]` plus `0x64`); for non-looped sequences `start = clock + 100`
  (`0x141069e73..0x141069e98`). The start is then handed to `0x1410692b0` (`0x141069ece`). The inspectable RNG
  state update (`0x141fa9710`) and the seed source of the session generator were not decoded here — UNKNOWN.
- **Re-read in the installed exe again (job 65, 2026-12-27, raw `code`):** `0x141069e2e call
  0x1402667e0` (session RNG component, generator object at `[rax+0x40]`), `0x141069e33 mov r8d,ebp`
  (duration from `0x140ca8820`), `0x141069e36 xor edx,edx`, `0x141069e3c call 0x141fa95d0`; and
  `0x141069e6a add rbx,64h` / `0x141069e6e sub rbx,r8` (`start = clock + 100 - draw` for looped only).
  `0x141fa95d0` returns `((u32draw * (max - min + 1)) >> 32) + min` (`0x141fa962c`), a uniform integer
  0..duration (ms) inclusive. Confirmed; used as the Anno 1800 lead in job 65.
- Non-looped sequences start at `now + 100` (no desync). PROVEN.
- Looped effects: `((ptr & 0xfff) % 37) / 37` at 0x141cb48f0 (earlier decode, unchanged).

## 6. Viewer impact
1. Read SEQUENCE with the engine's fields (SequenceID/Looped/Speed/DisableEffects/RestartEffects, Track/TrackID/
   TrackElement/Type) and defaults from 0x141cc8210 (SequenceID 0, Looped 1, Speed 1.0); compute duration = max EndTime.
2. Read type-0 TrackElements (StartTime, EndTime, ModelID, AnimationID) — this is the clip selection; ANIMATION only
   supplies FileName/LoopCount/Scale.
3. Current sequence: the island document's `Mesh/SequenceData/CurrentSequenceID` is the object state the savegame
   reader 0x14106a1c0 restores; `sub_141069cf0` validates it against the config's sequence map and falls back to the
   asset idle id. The idle table at 0x1462da328+0xea0 is still UNKNOWN, so an object with no CurrentSequenceID plays
   no sequence and the viewer reports that state; it does not invent an idle clip.
4. Start time: looped -> random phase in [0, duration] (uniform integer ms, `clock + 100 - draw`); non-looped ->
   start at activation (`clock + 100`). The viewer starts each copy at the scene clock instead; to match the engine
   it must give each placed copy its own uniform integer draw in 0..duration for looped sequences (the engine's
   generator is a global session RNG, not an address hash; its internal state update is UNKNOWN).
5. Sequence time evaluation is the chain in 3.2, not a viewer formula: node +0x34/+0x3c/+0x44, type-0 event at
   [StartTime, EndTime), clip time `(local - StartTime) / ANIMATION.Scale`, wrapped by clip duration.
6. Feedback actors: keep DefaultState SequenceID as the sequence to play; the applier target is UNKNOWN.
7. The sequence tables (`PropScene.Sequenced`, `Spinning`, tints, slush) must survive the vegetation
   `RunShippedPropGenerate` reconstruction. That step builds a new `PropScene` with the generated instances appended;
   in the recovered build it omitted `Sequenced`, so the loader registered 332 players and the first frame saw none.
   The 2026-12-05 run now logs `sequence wiring: … 332 registered` and `sequence player: … 332 play`.

## 7. Placement gates: condition mask and running sequence (from Old docs, batch-09)

Role of the 0x141ccb370 node in 2.4: it is the VISIBILITY transformer reader (see below). Labels and `src:` citations are kept from the old docs.

- `Mesh/Conditions`: Mesh component serializer `0x141067810`, `FUN_1400997c0(ar, "Conditions" 0x1450f6878, comp+0x14, 0)` default 0; same function reads `Flags`, `DyeColorDetail`, `Damage` (+0x2d, 0), `Scale` (+0x40, 1.0), `Orientation` (+0x30) — [PROVEN] — src: 07:1175
- Mask reaches render object: `0x141064f09 CALL 0x141c58f00` (opcode 0x50 `OBJECT_SET_CONDITIONS`, R8 object id `[comp+0x10]`, R9 `[comp+0x14]`, mask `0xffffffff`); handler `0x141c5fce0`: `object+0xac = (~mask & old) | (value & mask)`; names `0x1451f0d10`; case table `0x141c53648` (0x50 -> `0x141c48ee2`) — [PROVEN] — src: 07:1176
- VISIBILITY test `0x141cca420`: Conditions 0 -> visible, else `(ctx+0x34 & Conditions) != 0` (`TEST dword [RDX+0x34],R8D` at `0x141cca43a`); apply `0x141ccb080` fades by `AnimationTime`, mode 1 alpha / 2 scale — [PROVEN] — src: 07:1177
- COLOR apply `0x141c952b0`: unapplied when `ApplyAlways` (bit 0 of +0x20) is 0 and `ctx+0x30 < 0`; first state with `Condition & mask != 0` is the target, else white — [PROVEN] — src: 07:1178
- Transformer readers: VISIBILITY `0x141ccb370` (+0x18 Conditions, +0x20 AnimationTime, +0x24 AnimationMode); COLOR `0x141c95780` (states +0x28 stride 0x1c, Condition +0x14); DAMAGE `0x14f918080`; DAYNIGHT `0x14f91acf0`; type ids `0x145f047c0` (31 names, VISIBILITY = 25) — [PROVEN] — src: 07:1179
- Running sequence per placement `Mesh/SequenceData/CurrentSequenceID` (9,686 placements, 39 ids); default `0xffffffff` (`0x141067810`, `uStack_f8 = 0x3f800000ffffffff`) — [PROVEN / MEASURED] — src: 07:1180
- SEQUENCE plays PARTICLE by index: `residence_tier01_normal_m_01.cfg` SEQUENCE 1053, TrackElement Type 1, ParticleID 0 (`riot_torch.rdp`), 1319-4318 ms — [PROVEN (data)] — src: 07:1181
- `OBJECTLINK_TRANSFORM ModelID` indexes the MODEL list (`residence_tier04_07.cfg`: 3 MODELs, 5 containers -> ModelID 0-2) — [PROVEN (data)] — src: 07:1182
- `PROPCONTAINER` has its own ORIENTATION_TRANSFORM (`3rd_party_10_firebowl_fire_daynight.cfg`: pos (-0.0498, 0.01, 0.1056), Scale 0.160295); 7,917 placed containers non-identity on 45 islands (2,154 scaled) — [PROVEN (data)] — src: 07:1183
- Data: 93,195 placements, 303 field paths; `Mesh/Conditions` on 29,124 placements (117 islands), always `134217728` — [MEASURED] — src: 07:1185-1186
- INFERRED: `ctx+0x30` = running sequence; `ctx+0x34` = `object+0xac` (`0x141c7493d`) — [INFERRED] — src: 07:1186
- NOT FOUND: later gameplay condition-bit producers (`0x140ad76c0`/`0x140ad7b60`, four call sites), `BONELINK_TRANSFORM` pose, one-shot `.rdp` trigger, `DAYNIGHT_TRANSFORM` effect — [NOT FOUND] (O26) — src: 07:1187-1188, 07:4811
- Viewer `ParticleGate` rule and population (20,463 PARTICLE entries, 14,616 drawn on 171 islands; held back VISIBILITY 2,195, OBJECTLINK 1,281, SEQUENCE 870, DAMAGE 510, BONELINK 478, COLOR 412, one-shot 59, ANIMATION 39, ORIENTATION 3; placed models 277,706, 8,581 held back on 45 islands) — [LEAD (viewer state)] — src: 07:1190-1199
- Render observation: `moderate_3rdparty02_01` ambassador ship (mask 134217728, sequence 1000) not drawn — hull asks bit 64 — [LEAD (viewer render, not engine proof)] — src: 07:1200-1202
- Open: DAYNIGHT not applied; AdaptTerrainHeight/`UNEVENTERRAIN_TRANSFORM` not applied on particles; particle pass is hand-ported `Waterfall.hlsl` not `particle.fxo`; ORIENTATION composition order not re-confirmed in exe — [UNKNOWN] — src: 07:1202-1204
- Object `FeedbackController/{CurrentSequence -1, OverrideSequence, SequenceStartTime}` on 5,403 objects (moderate_c_01); `Mesh/SequenceData/{CurrentSequenceID, IdleSequenceID}` 169 (1000 ×83, 3000 ×12, 0 ×73), `Dirty` — engine read sites NOT FOUND (except CurrentSequenceID above) — [MEASURED / NOT FOUND] — src: 07:921-923, 07:4810

> Conflicting leads (from Old docs): the old note says engine read sites for `IdleSequenceID`/`CurrentSequenceSpeed`-family fields are NOT FOUND except `CurrentSequenceID`; this doc (Section 3) keeps its statement that savegame reader 0x14106a1c0 and setters 0x141069410..0x1410695e0 read/write `IdleSequenceID` (PROVEN). Old doc also labels the sequence default `0xffffffff` from component serializer 0x141067810, consistent with Section 3 default -1.
