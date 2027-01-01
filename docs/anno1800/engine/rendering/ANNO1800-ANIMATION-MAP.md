# Anno 1800: animation map (started 2026-12-02)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. What ships (live files, all archives, memory-resident blocks included)](#1-what-ships-live-files-all-archives-memory-resident-blocks-included)
- [2. Engine structure (PROVEN)](#2-engine-structure-proven)
- [2b. ANIMATION_TRANSFORM decoded (2026-12-02, PROVEN)](#2b-animation_transform-decoded-2026-12-02-proven)
- [2c. Sequence player decoded (2026-12-02, PROVEN unless marked)](#2c-sequence-player-decoded-2026-12-02-proven-unless-marked)
- [3. Next](#3-next)
- [Sequence track elements and who starts a sequence (PROVEN, 2026-12-03)](#sequence-track-elements-and-who-starts-a-sequence-proven-2026-12-03)
- [Object creation state (Anno 1800, PROVEN 2026-12-03)](#object-creation-state-anno-1800-proven-2026-12-03)
- [4. Migrated from Old docs (2026-12-12; leads to confirm in Anno1800.exe unless labelled otherwise)](#4-migrated-from-old-docs-2026-12-12-leads-to-confirm-in-anno1800exe-unless-labelled-otherwise)
- [Colour of a mesh (Anno 1800, 2026-12-26)](#colour-of-a-mesh-anno-1800-2026-12-26)
- [Transform state, COLOR_TRANSFORM callers and prop colour (E40, E42, 2026-12-26)](#transform-state-color_transform-callers-and-prop-colour-e40-e42-2026-12-26)
- [Installed-exe track weights (E3, 2026-12-26)](#installed-exe-track-weights-e3-2026-12-26)
- [Held models and running clips (jobs 3 and 13, solved, 2026-12-26)](#held-models-and-running-clips-jobs-3-and-13-solved-2026-12-26)
- [Several clips at once on one model (job 25, 2026-12-26, PROVEN in installed Anno 1800 exe)](#several-clips-at-once-on-one-model-job-25-2026-12-26-proven-in-installed-anno-1800-exe)
- [Mixing joint rotations when one clip has no track (job 47, 2026-12-27, installed Anno 1800 exe, PROVEN)](#mixing-joint-rotations-when-one-clip-has-no-track-job-47-2026-12-27-installed-anno-1800-exe-proven)
- [Job 98 (Anno 1800): how a sequence runs through the files mounted on an object (2026-12-28, installed exe raw `code`, PROVEN unless marked)](#job-98-anno-1800-how-a-sequence-runs-through-the-files-mounted-on-an-object-2026-12-28-installed-exe-raw-code-proven-unless-marked)
- [Job 106 (Anno 1800): which sequence a production building plays in which state (2026-12-28, installed `Anno1800.exe` raw `short`/`code` verified + subagent 106A, own checks 21:09-21:14)](#job-106-anno-1800-which-sequence-a-production-building-plays-in-which-state-2026-12-28-installed-anno1800exe-raw-shortcode-verified--subagent-106a-own-checks-2109-2114)
- [Job 115 (Anno 1800, 2026-12-28, installed exe raw `short`/`code`/`bytes`/`about` + shipped cfg census): what turns the hands of a clock on a building — PROVEN](#job-115-anno-1800-2026-12-28-installed-exe-raw-shortcodebytesabout--shipped-cfg-census-what-turns-the-hands-of-a-clock-on-a-building--proven)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/render/src/bones.rs`, `rust/render/src/poses.rs`.

Every kind of motion in the shipped data, the exe code that reads it, and what the viewer does with it. Sources: the
full archive census (`tools/re-scan/rda/rda_files.py`, 20,153 live `.cfg/.fc/.ifo`), Binary Ninja on Anno1800.exe.
Labels: PROVEN / INFERRED / NOT FOUND.

## 1. What ships (live files, all archives, memory-resident blocks included)

| Config type | Files | What it does | Viewer today |
| --- | --- | --- | --- |
| ANIMATION (13) | 1,818 | skinned clip: FileName (.rdm under `/anim/`, 1,778 shipped), LoopCount, Scale | plays the clip for parts `ShippedModelAnimation` pairs; the rest (log: flags, 1 of 20 ShaderID 8 parts) stay in bind pose |
| SEQUENCE (10) | 4,230 | SequenceID, Looped, Speed, Tracks of TrackElements (Type 1 = particle) | used to gate particles (ParticleGate) |
| ORIENTATION_TRANSFORM (23) | 5,349 | static offset: Position, Rotation, Scale | composed into placement |
| ANIMATION_TRANSFORM (17) | 631 | procedural motion: Rotation axis, RotationSpeed, Oscillation, Spring{Enabled,Min,Max,Offset}, Alignment | rotation step EXACT transliteration (`Animation/AnimationTransformRule.cs`, applied per frame by `Dx12Viewer.Spin.cs`); spring/alignment NOT FOUND, counted (RO-ANIMATION-TRANSFORM) |
| COLOR_TRANSFORM (20) | 1,239 | State list {Color, Time, Condition, Multiply} | gating only; its colour on a mesh: see "Colour of a mesh" at the end |
| VISIBILITY_TRANSFORM (25) | 1,191 | AnimationTime, AnimationMode (0: 2,704 / 1: 1,437 / 2: 168 occurrences) | gating only |
| DAYNIGHT_TRANSFORM (28) | 484 | FadeTime, ApplyRandomOffset, TimeSlice | not applied (both copies draw) |
| BONELINK_TRANSFORM (21) | 514 | attach to ModelID/SkeletonID/BoneID | not applied (state-gated parts skipped) |
| CLOTH | 415 | flags, sails | not simulated |
| DISTANCESCALE (26) | 207 | scale by camera distance | not applied |
| DAMAGE (18) | 177 | damage-driven scale | not applied (no damage state) |
| UNEVENTERRAIN (29) | 163 | terrain flags | gating only |
| OBJECTLINK (22) | 73 | attach to another model | gating only |
| .fc feedback | SequenceDefinitions 1,646, BoneLink 1,646, m_IdleSequenceID 1,525, WalkSequence 986 | people/animals/units | not drawn |

## 2. Engine structure (PROVEN)

- Each ConfigType has a **config data class** in the vtable cluster `0x1451ec000..0x1451f1000`: slot 1 = type getter
  (`mov eax, type; ret`, shared/folded), slot 7 = serializer, slot 9 = property pointer by id, slot 10 = property op.
- ORIENTATION_TRANSFORM (vtable `0x1451ee0e0`): slot 9 `0x141cb3720` / slot 10 `0x141cb37e0` expose property ids
  0x127 Position, 0x128 Rotation (quat), 0x129 Scale and ops 0x12a add position, 0x12b multiply rotation (quaternion
  product), 0x12c multiply scale. Anything that animates an orientation does it through these ops.
- ANIMATION_TRANSFORM: config class vtable `0x1451f0408` (serializer slot 7 = `0x141c8da50`, a jump thunk to the
  `.text1` serializer `0x14f9141c0`, so EngineConfigSchema's address is right), runtime class vtable `0x1451efeb0` (slot 10
  `0x141c8c0d0` = state reset: zeroes +0x8..+0x30). The per-frame evaluator is NOT FOUND yet. — **Updated 2026-12-28 (job 115): the per-frame evaluator is `0x141c8c110` (runtime vtable `0x1451efeb0` slot 26, called from model-node update `0x141c9b1e0` ← `0x141caa610`); see §2b and Job 115 below.**
- Same pairs: DAYNIGHT config `0x1451eeda0` / runtime `0x1451eeee0`; BONELINK config `0x1451efca0` / runtime
  `0x1451efbb8`; DAMAGE config `0x1451eefc8` / runtime `0x1451ef030`.
- Static search for builders of the 0x127..0x12c messages found none: the senders are not plain immediates.

- ANIMATION_TRANSFORM record layout (serializer `0x14f9141c0`, PROVEN): Conditions +0x18, Rotation axis +0x20/+0x24/+0x28,
  RotationSpeed +0x2c, Oscillation +0x30, SpringEnabled +0x34 (bool), SpringMin +0x38, SpringMax +0x3c, SpringOffset +0x40,
  Alignment +0x44.
- Evaluator search so far (all negative): `tools/re-scan/pe/lgroup.py 0x20 0x24 0x28 0x2c 0x30 0x38 0x3c 0x40` gives 18
  `.pdata` functions; none tests the +0x34 bool, the only one calling sinf (`0x141df73b0`) is a 64-sample hemisphere AO
  bake. A window scan of `.text1` for a +0x34 test near +0x2c/+0x30/+0x38/+0x3c loads finds nothing. No static builder of
  property ops 0x12a..0x12c exists (16-bit, 32-bit and register immediates searched). The runtime class slot 8
  `0x141c968c0` only walks a child list calling slot 9. So the evaluator copies the record into another object (other
  offsets) or reaches it through a dispatch not visible statically: next lead = who reads config slot 9 (`+0x48`)
  property pointers for ids 0x127..0x129 and who calls config slot 10 (`+0x50`).

## 2b. ANIMATION_TRANSFORM decoded (2026-12-02, PROVEN)

- Per-frame update = runtime vtable `0x1451efeb0` slot 26 `sub_141c8c110`: config record = runtime +0x10; active when
  the Conditions gate `sub_141cca420` passes and not (object flags & 0x20 or object state 5). Then SpringEnabled (+0x34)
  -> `sub_141c8c6d0`, Alignment (+0x44) -> `sub_141c8ce80`, and a non-zero Rotation.x/y/z -> `sub_141c8c220`. (confirmed 2026-12-27, job 64: switch `0x141c8ce80` on step+0x44, table `0x141c8d824`: mode 2 = weather wind `0x141c8cfef`, mode 1 = light `0x141c8cf0c`, 0 none, 3 camera, 4/5/6 clock) — **confirmed 2026-12-28 (job 115): switch bytes `41 0F B6 40 44 … FF C8 83 F8 05 0F 87`, table `0x141c8d824` entries `0C CF C8 01 … 50 D6 C8 01` → `0x141c8cf0c/0x141c8cfef/0x141c8d054/0x141c8d3bd/0x141c8d546/0x141c8d650`; clock formulas whole in Job 115 below.**
  (Runtime slot 10 `sub_141c8c0d0` resets the state; slot 21 `sub_141c8d860` forwards to the child and clears the phase
  on property ids 0x107/0x108.)
- Rotation step `sub_141c8c220`: q0 from the half angles of Rotation.y/.x/.z ([0x14550d700]) with the sign pattern at
  0x141c8c2ff..0x141c8c38a, normalised (zero length -> (0,0,0,0)); angle0 = fmod(acos(q0.w) * [0x14550e200],
  [0x14550dc44]), wrapped into (-pi, pi] ([0x14550db50]); while active phase = fmod(ambient+0x3c frame ms /
  [0x14550df10] * angle0 * RotationSpeed + phase, 2pi) into runtime +0x20; angle = phase, or sin(phase) * Oscillation *
  [0x14550d4ac] when Oscillation != 0; r = (axis * sin(-angle/2), cos(angle/2)); target rotation (+0xc..+0x18) =
  target * r (Hamilton, target first).
- Viewer: the MODEL keeps its own rotation and its parent rotation apart (PlacementPart.SpinModelRotation /
  SpinParentRotation); each frame the instance rotation is ((model * r) * parent) * placement. INFERRED: the target
  restarts from the authored orientation every frame; the active test treats a placed island object as active.

## 2c. Sequence player decoded (2026-12-02, PROVEN unless marked)

Track elements in the shipped `.cfg` (all live files): Type 0 clip {ModelID, AnimationID} 32,306; Type 3 attached
object {GUID, Looped, ModelID, SkeletonID, BoneID} 5,342; Type 2 condition window {Condition} 4,266; Type 1 particle
{ParticleID} 2,515. Every element has StartTime/EndTime. SequenceIDs are gameplay states (1000 x2,505, 0 x1,931,
2000 x1,600, 3000 x1,182, 1001, 1010, 2100, ...).

- SEQUENCE runtime class (vtable `0x1451ecb90`) is a property front-end (slot 20 `sub_141cc7c70` get ids 0xbb/0xc9..0xcc,
  slot 21 `sub_141cc7e40` set ids 0xbd..0xcb) onto the object's **sequence player** (runtime +8); the sequence config
  carries SequenceID +0x18, length +0x1c (ms, float), Looped +0x20, Speed +0x24.
- Play: `sub_141cc1d50` links an active node into player +0x28: start +0x20 = game clock ms (ambient +0x34; when it
  replaces the same sequence the start is shifted to keep the phase), speed +0x2c = caller speed * config Speed, end
  +0x24 = 0x7ffffffe (until stopped), local ms +0x3c = 0, prev +0x38 = -1, last +0x40 = -1.
  Wrapper `sub_141cc1370(player, id, startOffset, speed, ...)`; stop/reset `sub_141cc09f0` / `sub_141cc10d0`.
- Per-frame node tick `sub_141dbb960`: now = game clock ms; nothing before start; time +0x34 += (now - last) * speed;
  not looped -> time = min(time, length - 0.001) and finished flag; looped -> local +0x3c = fmod(time, length), loop index **[Job 191, clarified 2026-12-29: local and loopIdx are written for Looped=0 too (`0x141dbba8c/94/9f`); Looped=0 gives local=S.time clamped and loopIdx=0; see "Job 191".]**
  +0x44 = time / length (a new loop rebuilds the events, `sub_141dbbd40`); then the event loop; now >= end stops the node
  (`sub_141dbbba0`, `sub_141dbcda0`); last = now.
- Event loop `sub_141dbc1d0`: each event (node +0x48 list) whose time is reached is dispatched by element type:
  0 -> `sub_141dbc620` starts the skeletal clip (absolute start = event time / speed + node start, clip speed = node
  speed / animation +0x3c, instance by `sub_142398460`); 1 -> particle system via `sub_141cb48b0` at (node local -
  StartTime) and node speed; other types -> `sub_141dbc3a0`; events past their end are stopped (`sub_141dbc550`).
- Who chooses the sequence: gameplay. Set-sequence command `sub_141c555f0(objects, index, id, time, ...)` (deferred job
  when the player is not ready) is reached through `sub_141c59440` from 27 gameplay functions (buildings, units, quests).
  Object rebuild `sub_141e5f470` re-plays the previously active sequence from saved {id, time, speed} records (-1 = none).
  So a freshly created object plays **no sequence** until gameplay sets one (PROVEN for the paths above; the gameplay
  state -> SequenceID mapping is NOT FOUND yet). **Update 2026-12-28 (job 106):** for production buildings the state → SequenceID
  mapping is now proven: `FeedbackController` chooser `0x140d57080` picks `work01` 3000 when `f[Factory7+0x1F4] > 0`
  else `idle01` 1000 (Shipyard progress: `work03` 3002); see "Job 106" below. Other gameplay callers of `0x141c59440` remain leads.

## 3. Next

0. Sequence player in the viewer: tick, event loop and the type 0/1 handlers are decoded; types 2 and 3
   (`sub_141dbc3a0`) and the gameplay state -> SequenceID mapping (the 27 callers of `sub_141c59440`) are next.
   **Update 2026-12-28 (job 106):** production-building part done — `FeedbackController` `0x140d57080` + working flag
   `Factory7+0x1F4 > 0`; the other 27 callers of `0x141c59440` are still open (leads).

1. Field offsets of the ANIMATION_TRANSFORM config record (serializer `0x141c8da50`), then the reader of those
   offsets = the evaluator (rotation per second, oscillation, spring).
2. Same for COLOR / VISIBILITY / DAYNIGHT (their config readers are known; find the readers of their fields).
3. Skinned clips: list why each unpaired part stays in bind pose (FileName pairing rule).

## Sequence track elements and who starts a sequence (PROVEN, 2026-12-03)

- SEQUENCE serializer `0x141cc8330`: SequenceID +0x18, Looped +0x20, Speed +0x24, DisableEffects +0x28, RestartEffects
  +0x29, Track list (`0x141cc8f30`: TrackID, Track) -> TrackElement list (`0x141cc93d0`): integer `Type` -> factory
  `sub_141e5d2a0` (types 0..3, pooled), the element's vtable slot 3 is its serializer:
  - 0 ZKL vtable `0x1451fa5e8`, serializer `0x141dbb470`: StartTime +0x8, EndTime +0xc, ModelID +0x10, AnimationID;
  - 1 ZKH `0x1451fa620`, `0x141dbb790`: StartTime, EndTime, ParticleID +0x10;
  - 2 ZKK `0x1451fa658`, `0x141dbb5d0`: StartTime, EndTime, Condition;
  - 3 ZKI `0x1451fa5b0`, `0x141dbd170`: ... GUID +0x10, Looped +0x14, ModelID +0x18, SkeletonID +0x1c, BoneID
    (attached object).
- A sequence is started by `sub_141c59440(0, player, object, sequenceId, startTime, ...)` (27 callers). Feedback actors:
  `sub_140ed75d0` (actor +0x58 object, +0x64 sequence, +0x68 start time, +0x70; flag bit 2 of +0x44) and
  `sub_140ed3db0` (creates the actor through `sub_141c587d0`, then starts its sequence). The actor's sequence id comes from
  the `.fc` loop elements (m_SequenceIds / m_IdleSequenceID readers `0x14402f6c0`, `0x144030250`) - next to decode.
- Run evidence (colony01_3rdparty04_01, build 64): ~300 of 347 unused declared files were animation clips (residents'
  shared_animations, crane/flag anims) because no SequenceID was started. The 2026-12-05 `campaign_colony01_prologue`
  run now records `sequence wiring: 276 placement(s) … 332 registered`, `sequence player: 332 play`, and
  `model/sequence-palette/ok` for the fishing boat (`fishing_boat_walk_01.rdm`, 15 joint palettes, sequence 0) and the
  workforce ship (`idle01.rdm`, 2 joint palettes, sequence 1000). The sequence tables were lost in the vegetation
  `RunShippedPropGenerate` scene rebuild; that rebuild now carries `Sequenced`, `Spinning`, tints and slush.

### Sequence start command and applied types (PROVEN, 2026-12-03)

- `sub_141c59440(manager [0x1462d6d58], player, objectIndex, sequenceId, startTime(int64), float, -1, 0xa6)`: writes
  command 0x59 to the player's stream (manager+0x70[player]) or runs `sub_141c555f0` directly; that indexes the object
  table manager+0x178 (flags +0x190) and calls `sub_141cc1370(node, sequenceId, time - clock, ...)`, which walks the
  node's children (+0x18 array, +0x20 count) and starts the child of ConfigType 10 (SEQUENCE, table 0x145f047c0) whose
  config+0x18 (`SequenceID`, serializer 0x141cc8330) equals sequenceId. So the 4th argument is the .cfg SequenceID.
- Track element offsets completed from the disassembly: type 0 AnimationID +0x14 (0x141dbb4c2), type 3 BoneID +0x20
  (0x141dbd204), both via tail-jump to the int reader 0x1400903e0.
- These structures are applied in the Binary Ninja database as user types: `tools/binja/types/anno1800_engine.h`
  (each field with its proving instruction), applied by `tools/binja/bridge/apply_types.py`; log
  `work/engine/scan/bn/apply-types.tsv`.

## Object creation state (Anno 1800, PROVEN 2026-12-03)

- Mesh component serializer `sub_141067810`: `Conditions` -> component +0x14, default 0 (`xor r9d, r9d` 0x141068092).
  SequenceData serializer `sub_14106a1c0`: `CurrentSequenceID` (-1), `CurrentSequenceSpeed` (1.0),
  `CurrentSequenceStartTime`, `IdleSequenceID` (-1), `Dirty` (0). No shipped island stores any of them (FileDB census).
- Creation path `sub_141064bc0`: OBJECT_SET_GLOBAL_FLAGS (0x4f, `sub_141c58e60`) with `Mesh/Flags` (698 island files carry
  it; viewer does not read it yet), OBJECT_SET_CONDITIONS (0x50, `sub_141c58f00`: obj +0xac = (old & ~mask) | (value &
  mask)) with mask 0xffffffff and component +0x14, and OBJECT_START_SEQUENCE (0x59, `sub_141c59440`) only when the
  sequence block is present and Dirty. So a pre-placed object starts at mask 0 with no sequence, as in the viewer.
- Feedback actors: the DefaultState applier `sub_140ed52a0` reads its block at DefaultState - 0x10 (state+0x34 =
  SequenceID, +0x38 ForceSequenceRestart, +0x39 Visible, +0x3a FadeVisibility, +0x3b ResetToDefaultEveryLoop) and, when
  SequenceID is not -1, calls actor vtable (`0x145134130`) +0x20 `sub_140ed6fe0` and +0x80 `sub_140ed75d0`
  (OBJECT_START_SEQUENCE). The viewer gives every feedback actor its DefaultState sequence (`FeedbackActors.cs`).

## 4. Migrated from Old docs (2026-12-12; leads to confirm in Anno1800.exe unless labelled otherwise)

Old-doc paths are relative to the Old docs tree (`Old docs/anno1800/...`). Old labels are kept as written.

### 4.1 Shipped-data counts and sequences (data side)

- Already in §1/§2c/"Sequence track elements": `.ifo` `<Sequence>` Id/Duration/Looped/Speed; `.cfg`
  `<Sequences><Config ConfigType SEQUENCE>` SequenceID, Looped, Speed, DisableEffects, Track/TrackID/TrackElement (Type,
  StartTime, EndTime, Condition, GUID, Looped, ModelID, SkeletonID, BoneID). Added evidence: every cfg SequenceID has an
  `.ifo` Id; `.ifo` Duration = clip length — [PROVEN (data)] — src: ANNO1800-18-CAMERA-WINDOW-INPUT.md:328-342;
  archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:128
- Already in §2c: TrackElement types 0 animation (ModelID, AnimationID), 1 particle (ParticleID), 2 timed span
  (= condition window), 3 bone attach (= attached object) — [INFERRED (observed)] — src:
  ANNO1800-18-CAMERA-WINDOW-INPUT.md:344-346; CAMERA-SEQUENCES.md:162
- 244 models / 3,459 instances on one island; 23,790 `.rdm` with a 32-byte key layout — [LEAD (old doc, unconfirmed)] —
  src: ANNO1800-18-CAMERA-WINDOW-INPUT.md:368-369; CAMERA-SEQUENCES.md:203
- Clips: 2,338 `.rdm` with meta==0 && metaAnim!=0 — [CONFIRMED (data), old label] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:52
- `.cfg` SEQUENCE/ANIMATION/..._TRANSFORM tag counts not consumed by the old viewer (481,312 / 111,600 ...) — [CONFIRMED
  (data), old label] — src: ANNO1800-03-CFG-OBJECT-CONFIG.md:364-382. These are tag-occurrence counts, not the per-file
  counts of §1.

### 4.2 `.rdm` skeleton and BONELINK

- `.rdm` root `+0x0C` -> one 32-byte record per skeleton; word 0 points to a block of 84-byte joints: `+0x00` name,
  `+0x04` float3 translation, `+0x10` float4 quaternion (x,y,z,w), `+0x20` int32 parent (-1 = root), `+0x24`/`+0x30`
  two float3 — [PROVEN (shipped bytes, no exe)] — src: engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:207-209;
  ANNO1800-04-RDM-MESH-SKELETON.md:471-475, :880
- A joint stores its inverse bind pose (two data checks: the biped chain fits the mesh bounds only when inverted; the
  airship rotors, t.y -1.58, lie inside the hull only at -t). Rest pose = `q^-1`, `-(q^-1 * t)`. Mirrored joints (e.g.
  `Bip01 L Hand` y -0.504 vs R +0.521) cannot be inverted from the quaternion — [INFERRED (two data checks)] — src:
  ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:211-215
- Inverse-bind data checks in numbers: the resident biped chain Pelvis 0.327 -> ... -> HeadNub 0.652 lands inside the mesh
  bounds (y 0 ... 0.642) only when inverted; the airship rotors (identity rotation, t.y -1.58) lie inside the hull
  (y -0.877 ... 5.617) only at -t. The joint record is the same (name, translation, quaternion) triple as the runtime
  link record. The viewer rejects a rest position outside the mesh bounds and keeps that entry held, printed. On
  `campaign_colony01_prologue` the 27 placed links held 0; hats sit on `Bip01 Head` (y 0.515-0.564), carried goods on
  `Bip01 Spine/Spine1` (y 0.353-0.429) — [PROVEN (shipped bytes); viewer behaviour] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:67-80
- BONELINK = MODEL `ModelID` frame ∘ bone rest pose. Viewer: `RdmSkeleton.cs`, `ObjectConfig.BoneFrame`; on
  `campaign_colony01_prologue` held parts 402 -> 15 (the 15 are VISIBILITY gates), 27 links placed. That the engine draws
  non-animated objects at the rest pose is INFERRED; frame 0 of the running sequence would be the exact answer — src:
  ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:217-221
- `.rdm` joint block readers FUN_141c15fc0 / FUN_141c272f0 / FUN_141c2d860: ParentJointOffset (float +0x00),
  ChildJointOffsetOS (vec3 +0x04), Stiffness (+0x0c) — [LEAD (old doc, unconfirmed)] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:463-467; archive/.../testings/RD3D-ANIMATION.md:186

### 4.3 Mesh manager, animation instance and tracks (skeletal clips)

Status 2026-12-27 (job 41): these leads were checked in the installed Anno 1800 exe. Proven/corrected statements are
marked below; the full decode (0.1 s baked table, track stepping, crossfade, per-bone accumulation, bone matrices and
link layout) is in §4.3.1.

- CRDMeshManager ctor 0x142397940 (found from the log string `CRDMeshManager::m_AnimationInstanceCriticalSection`
  0x1452fa030), vtable 0x1452fa0b0; name `SkeletonLinks` (0x1452fa068) stored at +0xc8 — [PROVEN 2026-12-27, with
  correction: the 32-byte object at manager+0 has vtable 0x1452fa0b0 (slot 1 0x1423aab60 = 2048 x 0x58 link block
  allocator); +0x38 embeds a second allocator with vtable 0x1452fa1d0 (slot 1 0x1423af8d0 = 1024 x 0x50 track-node
  block); +0xc8 = pointer to literal `SkeletonLinks`, +0xc0 = object with the critical-section string — see §4.3.1] —
  src: ANNO1800-04-RDM-MESH-SKELETON.md:430, :443-444; RD3D-ANIMATION.md:133; engine/ENGINE-TREE.md:1876-1877
- Instance (FUN_141cab980, FUN_142399c10): +0x10 mesh/model, +0x10->+0x90 per-sub-object bone-link arrays, +0x18/+0x20
  vector of 0x20-byte pose accumulators, +0x30 std::map of tracks (FUN_142399ab0), +0x60 container used by the model
  instance — [PROVEN/CORRECTED 2026-12-27: +0x60 is on the model/draw object and points to the animation instance;
  the animation instance itself has +0x10 = mesh, +0x18..+0x20 = 0x20-byte accumulators, +0x30 = track map, +0x40 =
  owner object, +0x48 = callback; +0x5d bit 0 of the object selects baked (1, default) or live (0) — see §4.3.1] —
  src: ANNO1800-04-RDM-MESH-SKELETON.md:448-453; RD3D-ANIMATION.md:142
- Pose accumulator 0x20 B: +0x00 ptr to count x 0x1c per-bone values, +0x08 end, +0x18 weight; per-bone value 0x1c =
  float3 translation + float4 quaternion — [PROVEN 2026-12-27; add +0x10 = cap pointer; records +0x00/+0x04/+0x08 t,
  +0x0c/+0x10/+0x14/+0x18 q — see §4.3.1] — src: RD3D-ANIMATION.md:149
- Track node: +0x10 clip ptr, +0x18 start frame, +0x1c end frame (expired when < frame), +0x24 speed, +0x28 weight
  scale, +0x30 current time, +0x34 last frame, +0x38 blend start, +0x3c blend length, +0x40/+0x44 blend from/to weight,
  +0x48 resulting weight; channel sampled by FUN_142398f80 — [CORRECTED/PROVEN 2026-12-27: node size 0x50; +0x00 =
  mesh object, +0x08 = clip data, +0x10 = skeleton mapping object (live) whose +0x28 is the baked pose table, +0x18 =
  start frame, +0x1c = end frame (0x7fffffff at start; expires when < frame), +0x20 = loop limit, +0x24 = speed, +0x28 =
  weight scale, +0x2c..+0x33 = 0, +0x30 = time ms, +0x34 = last frame, +0x38 = blend start, +0x3c = blend length,
  +0x40 = 1/1024, +0x44 = 1.0, +0x48 = result; live channel sampler 0x142398f80, baked table sampler 0x142398ce0 /
  0x142399490 — see §4.3.1] — src: ANNO1800-04-RDM-MESH-SKELETON.md:455-459; RD3D-ANIMATION.md:153
- Time advance: t += (frame - lastFrame) * speed; f = clamp((frame - blendStart)/blendLen, 0, 1); weight = ((1-f)*w0 +
  f*w1) * weightScale; acc+0x18 += weight — [PROVEN 2026-12-27 for 0x142399c10 and 0x14239a920 (0x141cab980 repeats
  it for expiry); in the baked path the weight goes into the stack total W, not acc+0x18; bytes and gates in §4.3.1] —
  src: same, RD3D-ANIMATION.md:167
  - Conflicting leads (from Old docs): RD3D-ANIMATION.md:167 says this time is "driven by render frame counter". The doc
    (§2c) has the sequence node tick on the game clock ms (ambient +0x34) and the clip started by `sub_142398460`; keep
    the §2c statement. [PROVEN 2026-12-27: frame = int32 `*[[0x1462BC7D0]+0x4D60]+0x34` ms, not a render counter; the
    same clock feeds 0x141cac500 -> 0x14239a920 (baked) or 0x142399c10 (live) and 0x141cab980.]
- Skeleton link 0x58 B (pool FUN_1423aab60, blocks 0x800 x 0x58 = 0x2c008): +0x00 float3 local t (scaled 1/weight),
  +0x0c float4 q (renormalised), +0x3c int32 parent (-1 root), +0x40 float3 centre, +0x4c float3 extent; +0x1c..+0x3c
  NOT RESOLVED — [CORRECTED/PROVEN 2026-12-27: pool 0x1423aab60 allocates 2048 x 0x58 (0x2c008 = 8-byte header +
  2048 x 88) confirmed; the link layout is +0x00..+0x1f = 32-byte std::string joint name, +0x20/+0x24/+0x28 = float3,
  +0x2c/+0x30/+0x34/+0x38 = float4 (bind triple read by 0x14239b800), +0x3c = int32 parent (-1 root), +0x40..+0x48 =
  float3 centre, +0x4c..+0x54 = float3 extent; nothing in +0x1c..+0x3c is unresolved (+0x1c..+0x1f is the upper half of
  the string's +0x18 capacity qword). The old +0x00 float3 t / +0x0c float4 q fields are the 0x1c per-bone accumulator
  record, not the link — see §4.3.1] — src: ANNO1800-04-RDM-MESH-SKELETON.md:463-467; RD3D-ANIMATION.md:172
- Per-object authored params read by FUN_141ccb370: Conditions +0x18, AnimationTime +0x20, AnimationMode +0x24 (the
  VISIBILITY_TRANSFORM fields of §1) — [LEAD] — src: RD3D-ANIMATION.md:469

### 4.3.1 CRDMeshManager, baked 0.1 s pose table and live clip stepping (job 41, 2026-12-27, PROVEN in installed Anno1800.exe)

Read with `anno_research 1800 code/bytes/short`; all addresses are the installed Anno 1800 exe. This supersedes the
old "leads" in §4.3 and corrects E4's "record-driven step" statement (the step is the caller's literal `0.1f`).

**Manager, pools, instance and node layouts (PROVEN).**
- `CRDMeshManager` ctor `0x142397940`, global manager pointer `0x1462da348` (loaded at `0x142398483`
  `4C 8B 35 BE 1E F4 03` = `mov r14,[0x1462da348]`): `0x142397971..0x14239799b` allocates a 0x20-byte object and stores
  vtable `0x1452fa0b0` (`0x14239798c`) into manager+0. Its slot 1 `0x1423aab60` (`[arg2]=2048` at `0x1423aab6d`,
  `call 0x1443d5968(0x2C008)` at `0x1423aab82`, vector ctor stride 88 count 2048 at `0x1423aabb8`) allocates blocks of
  2048 x 0x58-byte skeleton links (`0x2c008 = 8 + 2048*88`). `0x1423979b3` stores vtable `0x1452fa1d0` at manager+0x38;
  its slot 1 `0x1423af8d0` (`[arg2]=1024` at `0x1423af8d9`, `call 0x1443d5968(0x14000)` at `0x1423af8e5`) allocates
  blocks of 1024 x 0x50-byte track nodes. `0x142397a82` calls `0x1443f16a0` with the string
  `CRDMeshManager::m_AnimationInstanceCriticalSection` (`0x1452fa030`, bytes checked) and stores the 0x30-byte object at
  manager+0xc0; `0x142397a8e/95` loads literal `SkeletonLinks` (`0x1452fa068`, bytes `53 6b 65 6c 65 74 6f 6e 4c 69 6e 6b 73 00`)
  and stores it at manager+0xc8.
- Track node allocation in `0x142398460`: manager+0x58..+0x60 is a free vector of 0x50-byte node pointers
  (`0x1423984ee..0x1423984fd`); when empty it calls slot 1 of the manager+0x38 allocator
  (`0x142398508..0x142398515: call qword ptr [rax+8]`), pushes `count` pointers at stride 0x50
  (`0x142398570..0x1423985a3`), pops one at `0x1423985a7..0x1423985b2`; returned nodes come from `0x142398670`.
- **Model/draw object vs animation instance (corrects the §4.3 instance lead):** the argument of `0x141cac500` and
  `0x141cab980` is the model/draw object: `+0x10` mesh (override `+0xb0`), `+0x5c` flags (LOD level bits 1..3),
  `+0x5d` bit 0 = baked/live mode, `+0x60` animation-instance pointer, `+0x68` bone output vector, `+0x50` bits 0..19
  = palette base index (`0x141cabb1c..0x141cabb29`). The animation instance is `[obj+0x60]` (`0x141cac63b`):
  `+0x10` mesh object (`0x142399822`), `+0x18/+0x20` vector of 0x20-byte pose accumulators,
  `+0x30` std::map of track nodes (`0x142399cb0: mov rax,[r14+30h]`; root/tree walk in `0x142399c10` and
  `0x142399ab0`), `+0x40` owner object, `+0x48` callback `0x14004ee00` (`0x14239982b/834/13..`; see `0x1423997f0`).
  Accumulators are sized only in live mode (arg4 byte of `0x1423997f0`), one per `mesh+0x90` entry, each with a
  jointCount x 0x1c bone record vector (`0x142399879..0x1423999f0`).
- **Running-clip mode (`0x141cac500`):** `0x141cac51e` `F6 41 5D 01` (`test byte [rcx+5Dh],1`) branches at
  `0x141cac52b` `0F 84 F9 00 00 00` to the live path (`0x141cac62a`) when bit 0 is 0; bit 0=1 is the baked path
  (`0x141cac531..`). Setter `0x141caa3a0` at `0x141caa3cc` sets bit 0 to NOT bit 26 of `[[obj+8]+0x10]+0x38`, so
  bit 26 clear -> baked (default), bit 26 set -> live (343 CFGs, game-data-scan).
- **Frame clock (PROVEN, resolves the "render frame counter" conflict):** `0x141cac62a..0x141cac63b`:
  `mov rax,[0x1462BC7D0]` (`48 8B 05 9F 01 61 04`), `mov rcx,[rax+4D60]` (`48 8B 88 60 4D 00 00`),
  `mov edx,[rcx+34]` (`8B 51 34`), then `0x141cac63f E8 CC D5 6E 00` call `0x142399c10` (live) or
  `0x141cac5bf` stores `r12d` (same `[ambient+0x34]`, loaded at `0x141cac56b..0x141cac58b`) as the 6th stack argument
  to `0x14239a920` (baked). `0x141cab980` loads the same clock at `0x141cab999..0x141cab9ab`:
  `mov rax,[0x1462BC7D0]; mov rdx,[rax+4D60]; mov r9d,[rdx+34]`. The integer is game-clock milliseconds, not a
  render frame count.
- **Track node (0x50 B, filled by `0x142398460` at `0x1423985bb..0x142398623`):**
  `+0x00` mesh object (arg3, `0x1423985bb`), `+0x08` clip data (arg2, `0x1423985be`), `+0x10` mapping object
  (`0x1423985c2`), `+0x18` start frame (arg5, `0x1423985cd`), `+0x1c = 0x7FFFFFFF` end frame (`0x1423985da`),
  `+0x20` loop limit (arg6, `0x1423985d7`), `+0x24` speed (arg7, `0x1423985ea`), `+0x28` weight scale (arg8,
  `0x1423985f8`), `+0x2c..+0x33 = 0` (`0x1423985fd`), `+0x30` running time ms, `+0x34` last frame = start frame (arg5,
  `0x142398605`), `+0x38` blend start (arg9, `0x14239860f`), `+0x3c` blend length (arg10, `0x142398619`),
  `+0x40 = 0x3A800000` (1/1024 at `0x14239861c`), `+0x44 = 1.0f` and `+0x48 = 0` (`qword 3F800000h` at `0x142398623`).
  Node size 0x50 (`add rdi,50h` at `0x14239859a`). `0x141cab980` advances time/weight of every node with the same
  formula and calls expiry `0x142399ab0(inst, frame)` at `0x141cabaa0` (`E8 0B E0 6E 00`); `0x142399ab0` removes a node
  when `cmp [node+0x1C], frame; jae keep` (`0x142399ae0..0x142399aeb`: `48 8B 7B 20 48 8B 43 10 39 6F 1C 0F 83 AB 00 00 00`).
- **Pose accumulator (0x20 B):** `+0x00` begin ptr, `+0x08` end, `+0x10` cap, `+0x18` total weight W. Per-bone record
  size 0x1c: `t.x/t.y/t.z` at +0x00/+0x04/+0x08, `q.x/q.y/q.z/q.w` at +0x0c/+0x10/+0x14/+0x18. Cleared each live
  update at `0x142399c60..0x142399cae` (`memset(begin, 0, count*0x1c)` at `0x142399c8b`; `[acc+0x18]=0` at `0x142399c90`
  `44 89 64 1F 18`).

**In the program (built 2026-12-27, not installed yet: third package of the chat for people and shows).** `files/src/skeleton.rs`
`Rule::Baked { step }` keeps the poses of a clip at every 0.1 s **[Job 192, WRONG wording, 2026-12-29: entries are at k*T/N, N=ceil(T/0.1), spacing <=0.1 s; matrix blending confirmed; see animation-and-feedback.md "Job 192".]** (the number is read from the exe, `files/src/animation.rs`) and mixes the
matrices of the two beside the moment, as the baked path does; objects with bit 26 stay `Rule::Live`. Measured on 8,476 clips and
101,712 poses of shipped objects against the clip itself: 3,632 poses differ by more than 1 cm, 483 by more than 5 cm, at the most
0.86 (a talking portrait). Taking the poses 1.54 s for all clips once, mixing them 0.053 s against 0.408 s from the clips.

**0.1 s pose table: where the constant comes from (PROVEN, corrects E4).**
- `0x142398730(manager, clipSkeleton, modelMesh, buildByte)` creates or finds a name-mapped skeleton-mapping object
  (`0x1423a8ac0`, mapping entry layout below) and caches it under the manager tree; the mapping's `+0x28` is the baked
  pose table (0 at creation, `0x1423a8bcd`).
- At the end of `0x142398730`: `0x142398934 45 84 E4` (`test r12b,r12b` = buildByte), `0x142398937 74 17` (skip if 0),
  `0x142398939 48 83 7F 28 00` (`cmp qword [rdi+28h],0`), `0x14239893D 75 10` (skip if table already built),
  `0x142398940 F3 0F 10 0D 38 4C 17 03` loads `0.1f` from `0x14550d580` (bytes `CD CC CC 3D`),
  `0x142398948 48 8B CF`, `0x14239894B E8 30 0B 01 00` calls `0x1423a9480(mapping, 0.1f)`. This is the **only** call
  to `0x1423a9480` in the exe. The real clip-start caller `0x141dbc620` passes `buildByte=1`
  (`0x141dbc763 41 B1 01` = `mov r9b,1`, call at `0x141dbc79b E8 C0 BC 5D 00` to `0x142398460`); helper `0x14239c340`
  passes `buildByte=0` at `0x14239c40a`, so only real clip starts bake the table.
- The step is passed physically through registers/stack: `0x142398940` loads xmm1=0.1; `0x142398948 48 8B CF` puts the
  mapping object in rcx; `0x14239894b` calls `0x1423a9480(mapping, xmm1)`. `0x1423a9480` keeps it in xmm6
  (`0x1423a9499 0F 28 F1`) and stores it as the 5th stack argument at `0x1423a9631 F3 0F 11 74 24 20`
  (`movss [rsp+20h],xmm6`) before `0x1423a963B E8 F0 00 00 00` (`call 0x1423a9730`). In `0x1423a9730` prologue
  `rbp = rsp_entry-0x128`, so `[rbp+0x150]` is exactly that 5th argument, and
  `0x1423a97F8 F3 0F 5E 85 50 01 00 00` (`divss xmm0,[rbp+150h]`) divides duration by the step. **Correction to E4:**
  the later `movss xmm0,[rdx+rcx+28h]` at `0x1423a9c11` and `movss [rbp+150h],xmm0` at `0x1423a9c17` are a child matrix
  element and a spill that reuses the dead step slot; the step is not record-driven. The 0.1 s is a literal in
  `0x142398940`, not loaded from any data record.
- **Clip start and crossfade fields (PROVEN addresses; sequence overlap/takeover rules are in the "Several clips at
  once" section):** the real start caller `0x141dbc620` calls `0x142398460` at `0x141dbc79b` with `r9b=1` (bake) and sets
  node fields: arg5 = start frame (`node+0x18` and `+0x34`), arg6 = loop limit (`+0x20`), arg7 = clip speed
  (`+0x24`), arg8 = weight scale (`+0x28`), arg9 = blend start (`+0x38`, `max(start_frame, game_clock_ms)` at
  `0x141dbc770..0x141dbc780`), arg10 = blend length (`+0x3c`, `trunc((element+0x18 - element.StartTime) * S+0x2C)`
  or sequence fallback word at `S+0x28`). Node init at `0x1423985bb..0x142398623` sets from weight `+0x40=1/1024`
  (`0x3A800000`), to weight `+0x44=1.0f`, result `+0x48=0`; the per-frame weight formula below therefore ramps
  `1/1024 -> 1` over the blend window times weight scale, and overlapping clips are mixed by their resulting weights.

**Baked table build `0x1423a9480` / `0x1423a9730` (PROVEN; default path).**
- `0x1423a9480` allocates the 0x18-byte table object at mapping+0x28 (vector header begin/end/cap of 0x18-byte
  subobject headers), sized to the model mesh's `mesh+0x90` count
  (`(q[mesh+0x98]-q[mesh+0x90])>>3`; `0x1423a9506..0x1423a9518`), zero-initialised (`0x1423ad370`). For each subobject
  index `i` (`rbx`, `0x1423a95e0..0x1423a9648`): find the first mapping entry (stride 0x20 in `mapping+0x10..+0x18`,
  `cmp dword [rdx+4], ebx` at `0x1423a9601`) with `[entry+4]==i`; if `[entry] < (clip+0xB0-clip+0xA8)/8`, call
  `0x1423a9730(subHeader_i, entry, meshLinkHolder_i, clipLink_[entry], 0.1f)` at `0x1423a963b` (args: `rcx=q[table]+i*24`,
  `rdx=entry`, `r8=q[mesh+0x90][i]`, `r9=q[q[clip+0xA8]+entry[0]*8]`, stack `0.1f`).
- `0x1423a9730`: `0x1423a97DF 66 0F 6E 77 38` (`movd xmm6,[rdi+38h]` = int32 duration ms of the clip link),
  `0x1423a97E4 0F 5B F6` (`cvtdq2ps`), `0x1423a97E7 F3 0F 59 35 71 3C 16 03` (`mulss xmm6,[0x14550d460]`, bytes
  `6F 12 83 3A` = 0.001f) -> duration T seconds; `0x1423a97F8` divides by step; `0x1423a9800 E8 D7 29 5F 02`
  calls `0x14499c1dc` (ceilf); `0x1423a9805 F3 48 0F 2C C0` (`cvttss2si rax,xmm0`) = N;
  `0x1423a980E 44 8D 78 01` (`lea r15d,[rax+1]`) = N+1 samples. So **N = (int)ceilf(T / 0.1)**, sample count
  **N+1** (not floor+1; e.g. T=1.0 s -> N=10, 11 entries; T=0.33 s -> N=4, 5 entries).
- Per-joint tables: jointCount = `(q[meshLinkHolder+8]-q[meshLinkHolder])/88`. For each joint j
  (`r14d = 0..jointCount-1`, loop `0x1423a9840..0x1423a9b2c`), the per-joint header (0x18 B vector header, array
  base at `q[subHeader] + j*0x18`) is resized to N+1 entries of 0x40 bytes
  (`0x1423a98c2` `sar rcx,6`, `0x1423a98c4..0x1423a990d`; entries are zeroed). The mapping entry's pair list
  (`entry+0x08..+0x18`, 4-byte pairs of u16, sorted) is scanned for the first pair whose **word1 == j**
  (`0x1423a9860 0F B7 41 02`, `0x1423a9864 41 3B C6`); **word0** is the clip track record index
  (`0x1423a9877 44 0F B7 01`), accepted when `< (clipLink+0x28-clipLink+0x20)/72` (`0x1423a989a 44 3B C2`), and
  `trackRecord = clipLink+0x20 + word0*72` (`0x1423a98A3 4B 8D 0C C0`, `0x1423a98A7 4D 8D 24 C9`). No pair -> the
  joint's vector stays empty (empty table = identity at runtime, below).
- Sampling each table entry k=0..N: `time_sec = float(k) * T / float(N)` (`0x1423a9922..0x1423a993B`, exact instruction
  bytes: `8B C7 0F 57 DB F3 48 0F 2A D8 F3 0F 59 DE 41 8B C5 0F 57 C0 F3 48 0F 2A C0 F3 0F 5E D8`), quaternion
  seed `(0,0,0,1)` from `0x14550f350` (`0x1423a993f..0x1423a9946`), call `0x142399210(trackRecord, &t3, &q4, time_sec)`
  at `0x1423a9957 E8 B4 F8 FE FF`. Then it builds a 4x4 row-major matrix: three rotation rows at +0/+0x10/+0x20 from the
  sampled quaternion (4th component 0; `0x1423a995c..0x1423a9ad4`) and translation row at +0x30 = `(tx,ty,tz,1.0f)`
  (`mov dword [rsp+6Ch],3F800000h` at `0x1423a9a27`), stored at `table.begin + k*0x40`
  (`0x1423a9a64 0F 11 0C 03`, `0x1423a9a8c`, `0x1423a9ab6`, `0x1423a9add`). Thus the table's **sample times are
  k*T/N, evenly spaced at T/N <= 0.1 s**, and each entry is a sampled local rotation+translation matrix, not a key.
- **Parent pass (single forward pass, `0x1423a9b32..0x1423aa06e`):** for j=0..jointCount-1 in link order:
  `parent = dword [meshLink[j]+0x3C]` (`0x1423a9b56 49 63 4C 03 3C`; `cmp ecx,-1` at `0x1423a9b5b 83 F9 FF`,
  `jle` at `0x1423a9b5e` skips root); skip if joint's vector is empty (`0x1423a9b71 48 3B D1`, `0x1423a9b74`) or
  parent's vector is empty (`0x1423a9b7F 4B 39 04 D0`, `0x1423a9b83`). For each k=0..N:
  `table[j][k] = table[j][k] x table[parent][k]` (standard row-major product: result row i = child row i times
  parent matrix; code `0x1423a9ba0..0x1423aa05c`, e.g. `0x1423a9c50 41 0F 28 CA / 0x1423a9c54 F3 0F 59 CA`,
  store at `0x1423a9c7C F3 0F 11 0C 0A`). It is one pass in link order (no fixpoint); a parent link that appears
  after its child would be only one level (order assumption not checked on shipped skeletons).
- **Bind pass (`0x1423aa07a..0x1423aa515`):** calls `0x14239b800(&bindVec, meshLinkHolder)` at `0x1423aa09D E8 5E 17 FF FF`;
  for each joint it builds a 4x4 matrix from the link's stored pose triple: translation row `(link+0x20,link+0x24,link+0x28,1)`
  and quaternion components read from `+0x2C/+0x30/+0x34/+0x38` at `0x14239b9B0..0x14239b9E6` (the `+0x38` fourth
  component is sign-flipped by `xorps xmm13,xmm3` with xmm3 = `-0` from `0x14550f8c0`), normalised with sqrt and turned
  into rotation rows at +0/+0x10/+0x20 (`0x14239b9b0..0x14239bc87`). Then for each joint j with a non-empty table and
  each k=0..N: **`table[j][k] = bindVec[j] x table[j][k]`** (code `0x1423aa0B0..0x1423aa4FF`: bind rows loaded from
  `[s_168 + j*0x40]` at `0x1423aa0BE`, result element 0 = `E[0]*B[0]+E[0x10]*B[1]+E[0x20]*B[2]+E[0x30]*B[3]` at
  `0x1423aa16A..0x1423aa19A F3 0F 11 10`). The link triple `+0x20..+0x38` is the same (translation, quaternion) triple
  as the .rdm joint record of §4.2 (whose data checks identify it as the inverse bind pose); the code fact is that
  `0x14239b800` builds the matrix from this triple and `0x1423a9730` left-multiplies the composed table entry by it.
  Final table record layout: `mapping+0x28` -> vector of 0x18-B subobject headers (one per `mesh+0x90` entry) ->
  each 0x18-B joint header array (one per mesh link) -> each 0x18-B vector of **N+1 x 0x40-B matrices**.

**Baked pose per frame (PROVEN).**
- `0x141cac531..0x141cac623` loops `v4=0..(LOD+0x90 entries)-1` and calls
  `0x14239a920(instance, out + offset, jointCount, subobj, objectMatrix, clockFrame)` at `0x141cac606 E8 15 E3 6E 00`.
  The table is not re-sampled from keys per frame; the pose is taken from the baked matrices.
- `0x14239a920` (`0x14239a920..0x14239b0c8`): checks arg3 == jointCount (`0x14239a982` jne), allocates a zeroed
  `jointCount*0x40` stack buffer (`0x14239a98b..0x14239a9ac`, call `0x141c72c50`). First track-map walk:
  for each node, if `[node+0x18] > frame` (`0x14239a9DA 39 7A 18`, `ja 0x14239aa43`) use stored
  `[node+0x48]` without advancing; else advance exactly as the live path: `delta=frame-[+0x34]` stored, time
  `+0x30 += float(delta)*[+0x24]` (`0x14239a9E7..0x14239aa09`: `2B 42 34`, `F3 0F 59 42 24`,
  `F3 0F 58 42 30`, `F3 0F 11 42 30`), blend `f=clamp((frame-[+0x38])/float([+0x3C]),0,1)`
  (`0x14239aa16..0x14239aa21`), `weight=(((1-f)*[+0x40])+f*[+0x44])*[+0x28]` stored at `+0x48`
  (`0x14239aa25..0x14239aa3C`, `F3 0F 11 42 48`). `addss xmm6,xmm0` at `0x14239aa4C F3 0F 58 F0` adds each node's
  weight to **W** (sum over all nodes in the map). If W == 0 jump `0x14239afe9`: copy the transposed object matrix
  arg5 into every bone (3x4, 0x30 B per bone; `0x14239afe9..0x14239b0aa`), i.e. rigid bind pose.
- Second track-map walk: for each node calls `0x142398ce0(node, buffer, subobj, W)` at `0x14239aad0 E8 0B E2 FF FF`.
  `0x142398ce0` returns early if `[node+0x10]==0`, `[node+0x48] <= 0` (`0x142398d16..0x142398d19`), `[mapping+0x28]==0`,
  or no mapping entry with `[entry+4]==subobj` (`0x142398d52 39 58 04`). It computes ratio = node weight / W
  (`0x142398d11 F3 0F 10 71 48` movss xmm6,[rcx+48h]; `0x142398db5 F3 0F 5E F7` divss xmm6,xmm7) and normalised
  time `s = 0x142399760(node, clipLink)` at `0x142398d9b E8 C0 09 00 00`. `0x142399760`: duration = float(int32
  clipLink+0x38) ms (`0x14239976E..0x142399773`), t = fmodf(node+0x30, duration) (`0x142399786 E8 81 23 80 02` to
  fmodf) and if loop limit `[node+0x20]!=0` and `int(time/duration) >= limit` (`0x14239978B..0x14239979F`) t=duration;
  returns `t/duration` (`0x1423997A7 F3 0F 5E C6`) in [0,1]. **[Job 192, confirmed 2026-12-29 with nuance: compare is unsigned `jb` at `0x14239979d` (negative time with limit clamps to 1.0); normal range `[0,1)` fmod or `1.0` clamp; see "Job 192".]** Then for each joint header (0x18 B, count = joints) it
  calls `0x142399490(&tmp, jointHeader, s, ratio)` at `0x142398df7 E8 94 06 00 00` and adds its 16 floats into
  `buffer + joint*0x40` (`0x142398e06 F3 0F 58 04 1F`, `0x142398e11 F3 0F 11 04 1F`; loop 0x142398de0..f26).
- `0x142399490` (matrix table interpolation, `0x142399490..0x142399754`):
  - Empty per-joint header (`0x1423994A8 4D 3B D1; 0x1423994AB 75 65`) -> copies identity from `0x145e64e90..ec0`
    (`0x1423994AD..0x1423994D7`) and scales its four diagonal entries by arg4 ratio
    (`0x1423994DE F3 0F 59 01`, `0x1423994E2`, `0x1423994E7`, `0x1423994F3`, stores `0x1423994EC/4F8/4FD/502`)
    -> **ratio x Identity**. So a clip whose skeleton omits a joint contributes `weight/W * I` (bind pose for that
    joint), not "no contribution"; with one clip W=weight ratio=I. This answers the open "clip omits a joint" case
    for the baked path. (Live path instead gives that joint local identity, i.e. passes the parent frame.)
  - Non-empty: count = `(end-begin)/0x40` (`0x14239951F 49 C1 F9 06`), N = count-1 (`0x14239952B 45 8D 41 FF`);
    `x = float(N) * s` (`0x142399535 F3 48 0F 2A F0`, `0x14239953A F3 0F 59 F2`); `i0 = trunc(x)`, `i1 = i0+1`,
    both clamped to N (`0x14239953E..0x142399559`; `cmovb edi,ecx` at `0x14239954C`, `cmovb r8d,edx` at `0x142399559`);
    `frac = x - floorf(x)` (`0x142399567 E8 DC 19 87 02` floorf; `0x142399574 F3 0F 5C F0`); weights
    `w1 = frac*ratio`, `w0 = (1-frac)*ratio` (`0x142399578..0x14239957C`; 1.0 from `0x14550d868`);
    result = `w0*entry[i0] + w1*entry[i1]` component-wise over all 16 floats (`0x142399583..0x14239974B`; e.g.
    `0x142399583 F3 0F 59 23`, store first row at `0x1423995FA 0F 11 26`). This is **linear interpolation of the 4x4
    matrices** (not quaternion nlerp, not key interpolation **[Job 192, confirmed 2026-12-29: exact blend, unsigned cmovb clamp, s=1 gives ratio*entry[N], negative-s quirk not shipped; see "Job 192".]**).
- After the second walk, `0x14239a920` multiplies each bone's accumulated 0x40 matrix by the 16-float object transform
  arg5 (built in `0x141cabde0` from the model's rotation/translation) and writes 0x30 bytes (3 rows of 4 floats, the
  3x4 palette) per bone (`0x14239ab95..0x14239af8c`; stores `0x14239af38 0F 11 03`, `0x14239af5c 0F 11 43 10`, ...).

**Live path: frame-exact keys, per-track sampling and accumulation (PROVEN).**
- `0x142399c10(instance, frame)` (`0x142399c10..0x142399e91`): clears every 0x20-byte accumulator
  (`0x142399c60..0x142399cae`, `memset` count*0x1c at `0x142399c8b`, weight 0 at `0x142399c90`). Tree walk
  (`0x142399cb0..0x142399e73`) with node `rsi = [treeNode+0x20]`: skip if mapping null `[node+0x10]==0`
  (`0x142399ce4 4C 39 66 10`, `je` `0x142399ce8`) or `frame < [node+0x18]` (`0x142399cee 44 39 7E 18`,
  `0x142399cf2 0F 87 1A 01 00 00`). Then the same time/crossfade formula in exact bytes:
  `0x142399d01 2B 46 34` (`frame - [node+0x34]`), `0x142399d04 cvtsi2ss`, `0x142399d17 F3 0F 59 46 24` (*speed),
  `0x142399d1C F3 0F 58 46 30`, `0x142399d21 F3 0F 11 46 30` (store +0x30);
  `0x142399d09..0x142399d2E` computes `(frame - [+0x38]) / float([+0x3C])`; `0x142399d35 maxss` 0,
  `0x142399d39 minss` 1; `0x142399d41 F3 0F 59 4E 44` (*to), `0x142399d46 F3 0F 59 46 40` (*from),
  `0x142399d4B addss`, `0x142399d4F F3 0F 59 46 28` (*weightScale), `0x142399d57 F3 0F 11 46 48` store +0x48;
  `0x142399d54 comiss` 0, `0x142399d5C 0F 86 AC 00 00 00` skip sampling if weight <= 0. Clip data subobjects:
  count `(clip+0xB0-clip+0xA8)/8`, loop subobject index `edi`; scan mapping entries (`[node+0x10]+0x10..0x18`,
  stride 0x20) for first `[entry+0]==edi` (`0x142399db0 41 39 38`, `je` at `0x142399db3`); accumulator index =
  `[entry+4]` (`0x142399dcb 41 8B 48 04`); if `< accCount`:
  `acc[+0x18] += node weight` (`0x142399de9 F3 0F 10 42 18`, `0x142399dee F3 0F 58 46 48`,
  `0x142399df3 F3 0F 11 42 18`), weight pushed as 5th arg to sampler (`0x142399dfd F3 0F 11 44 24 20`),
  call `0x142398f80(node, accPtr, entry, clipLinkIndex=edi, weight)` at `0x142399e03 E8 78 F1 FF FF`;
  after loop store `[node+0x34]=frame` at `0x142399e0e 44 89 7E 34` (also when weight<=0, but not when frame<start).
- Channel/key sampler `0x142398f80` (`0x142398f80..0x14239920c`): clip link = `q[q[node+8]+0xA8][arg4]`
  (`0x142398fbb..0x142398fc2`); duration = float(int32 clipLink+0x38) (`0x142398fc6`); t = fmodf(node+0x30,duration)
  (`0x142398fd2 E8 35 2B 80 02`), if loop limit != 0 and `int(time/duration) >= limit` t = duration
  (`0x142398fd7..0x142398fef`); seconds = t * 0.001 (`0x142398ffb F3 44 0F 59 0D 5C 44 17 03`). Track records are
  `clipLink+0x20..+0x28` stride 0x48; mapping pairs (`entry+0x08..0x10`, four bytes each: word0=track record index,
  word1=joint index) are scanned in sorted word0 order (`0x142399050..0x14239908F`: `movzx ecx,word [rax]`,
  `cmp ecx,esi` ... `movzx eax,word [rax+2]`). Destination bone record = `acc.begin + joint*0x1c`
  (`0x1423990A4 imul r14,rax,1Ch`, `0x1423990B4 add r14,[r12]`). Calls
  `0x142399210(trackRecord, &t3, &q4(0,0,0,1), seconds)` at `0x1423990B8 E8 53 01 00 00`. Then sign-align against the
  running sum: dot = q_sampled . q_acc (+0xc..+0x18); `0x14239910A 44 0F 2F DA` (`comiss xmm11,xmm2` with xmm11=0),
  `0x14239910E 76 0C` (`jbe`) and four `xorps` with `-0` at `0x142399110..0x142399119` negate all q components if
  dot < 0. Add weighted: `0x14239912E..0x142399138` multiply t and q by weight xmm10; `0x142399148..0x1423991AE`
  (`addss`/`movss`, e.g. `0x142399148 F3 41 0F 58 06` addss xmm0,[r14], store `0x14239916A F3 41 0F 11 06`).
  The sampler walks all track records in order; the running sum sign check makes the result order-dependent.
- **Key channel sampling `0x142399210` (`0x142399210..0x14239948D`):** track key records are stride 0x20 at
  `trackRecord+0x20..+0x28` (`0x14239925C` masks count to `&~31 >>5`): quaternion `+0x00/+0x04/+0x08/+0x0C`,
  translation `+0x10/+0x14/+0x18`, time seconds `+0x1C`. Upper-bound binary search for `t` (`0x142399260..0x142399295`,
  compares key time `[mid+0x1C]` > t) gives next key; last-key/prev clamps at `0x142399297..0x1423992BE`
  (`cmove r8,r10-0x20`; `lea rax,[r8-0x20]`, `cmove rax,r8`). `prev = next-0x20` unless next is the first key
  (then prev=next gives alpha=1). Alpha = `(t-prev.t)/(next.t-prev.t)`, or 1 if equal (`0x1423992BE..0x1423992D4`,
  `ucomiss`/`jne`, `movaps xmm3,xmm6` 1.0). Translation is linear `(next-prev)*alpha+prev`
  (`0x142399371..0x14239938C/395`). Quaternion: **both** bracketing quaternions have their 4th component
  sign-flipped before the blend (`xorps xmm1,[0x14550f8c0]` at `0x14239932F` for prev `+0x0C` and at `0x142399364`
  for next `+0x0C`; bytes `0F 57 0D 8A 65 17 03`), then `0x141420b10(prev,next,alpha)` at `0x14239939A E8 71 77 08 FF`
  does shortest-arc nlerp (`0x141420ba0`: dot = prev.next; if dot<0 negate next; result = (1-alpha)*prev +
  alpha*next at `0x141420c6c`), stored to output quaternion (`0x1423993E3 44 0F 11 13`) and normalised
  (`0x1423993E7..0x14239944F`; norm<=0 -> zero).
- **Bone matrix composition live `0x142399ea0(instance, out, subobj, objectMatrix)` (`0x142399ea0..0x14239a915`):**
  W = accumulator `[subobj*0x20 + instance+0x18]+0x18` (`0x142399f29` branches on W). If W == 0: writes objectMatrix
  transposed into 3x4 (0x30 B) for every bone (`0x142399fba..0x142399ff0`: first row
  `(arg4[0],arg4[0x10],arg4[0x20],arg4[0x30])`, second `(arg4[4],arg4[0x14],arg4[0x24],arg4[0x34])`, third
  `(arg4[8],arg4[0x18],arg4[0x28],arg4[0x38])`, then copy the first 0x30 bytes to every bone), returns AL=0
  (`0x142399ff3 32 C0`); caller
  `0x141cac706 test al,al; je 0x141cac71c` then skips `0x14239b0d0`. Else for each joint:
  - q = acc record +0x0C..+0x18. If all four q components zero (`0x14239a0b5`), sets q.w=1
    (`0x14239a0b7 C7 47 04 00 00 80 3F`) -> q=(0,0,0,1) identity local; otherwise normalises q
    (norm^2=sum squares, sqrt `0x144c0b370`, divide if >0 else zeros; `0x14239a0f7..0x14239a152`).
  - t = acc translation / W (`0x14239a19C F3 41 0F 5E 44 24 18` computes 1/W; multiplies t.x/y/z at
    `0x14239a1C3..0x14239a1ED`).
  - parent = dword `[meshLink[j]+0x3C]`; parent == -1 -> root branch `0x14239a4FC` composes local rotation/translation
    with objectMatrix arg4; else parent branch `0x14239a345` loads `out[parent]` at `parent*48+out` (0x30 stride) and
    composes local with the parent's 3x4. Output is 12 floats (3x4, translation column 3) per joint at
    `out + joint*0x30` (`0x14239a820 44 0F 11 3E`, `0x14239a866`, `0x14239a88e`); returns AL=1 at `0x14239a8F0 B0 01`.
  - Returns true -> caller `0x141cac70a..0x141cac717 E8 B4 E9 6E 00` calls `0x14239b0d0(instance, outSubobj, subobj,
    LOD+0x98 subobj record)`; `0x14239b0d0` multiplies each joint's 3x4 by that subobject's per-joint 4x4 matrix
    from the record's vector at `q[arg4]` (`0x14239b116..0x14239b49e`: reads 16 floats at `v2+q[arg4]`, stride 0x40;
    row x M formula at `0x14239b423..0x14239b493`). This is the live path's bind/start-pose step; baked tables already
    include the bind matrix.

**Mapping object and skeleton link records (PROVEN; resolves the §4.3 skeleton-link lead).**
- Mapping object (created by `0x1423a8ac0`, stored in manager tree, returned by `0x142398730`): `+0x00` clip data,
  `+0x08` mesh; `+0x10..+0x20` vector of 0x20-byte entries; `+0x28` baked table. Each 0x20-byte entry:
  `+0x00` clip link index (index into `clip+0xA8`), `+0x04` mesh link/subobject index (index into `mesh+0x90`),
  `+0x08..+0x18` vector header of 4-byte pairs `(u16 clip track record index, u16 joint index)` sorted by word0.
  (`0x1423a8b50..0x1423a8d98` creation; `0x1423a8ca2/0x1423a8ca5` store the two indices; `0x1423a90e0` builds pairs
  by comparing the clip link's joint name and the mesh link's name with `0x14004e920`, which compares MSVC std::string
  contents (`0x14004e920`: capacity at +0x18 selects inline buffer or `q[arg]` pointer, length at +0x10, memcmp
  0x1443d8d00 of the shorter length then length compare), so matching is exact byte/case and first equal name wins.)
- Skeleton link 0x58 B (allocator `0x1423aab60`: 2048 entries per 0x2c008 block, vector stride 88):
  `+0x00..+0x1F` = 32-byte MSVC std::string joint name (compared in `0x1423a90e0` via `0x14004e920` at record base
  `0x1423a91F5`/`0x1423a9245`); `+0x20/+0x24/+0x28` = float3 and `+0x2C/+0x30/+0x34/+0x38` = float4 bind triple read by
  `0x14239b800` (`0x14239b9B0`..`0x14239b9E6`; 4th component sign-flipped); `+0x3C` = int32 parent (-1 root;
  `0x1423a9b56` `49 63 4C 03 3C`); `+0x40/+0x44/+0x48` = float3 centre and `+0x4C/+0x50/+0x54` = float3 extent (bounds
  pool `0x14239c340`, read at `0x14239c66a..0x14239c688` and transformed by `0x141fb07e0`). Size 0x58; nothing in
  `+0x1C..+0x3C` is unresolved. The old "+0x00 float3 local t (scaled 1/weight), +0x0C float4 q (renormalised)" is
  actually the live accumulator's 0x1C-byte per-bone record (t at +0x00, q at +0x0C, scaled/normalised in
  `0x142399ea0`), not the link.

**Consequences / limits.**
- The baked (default) path does not play keys per frame: at first clip start it samples keys at `k*T/N`
  (`N=ceil(T/0.1)`, spacing <=0.1 s), converts each sample to a rotation+translation matrix, composes parents
  (`child x parent`, one forward pass) and multiplies by the link bind matrix, then per frame linearly blends the
  two neighbouring matrices (`0x142399490`) and blends clips by weight/W as 4x4 matrices, finally multiplying by the
  object transform. Thus fast motion is sampled at a coarse <=0.1 s grid and linearly matrix-blended between grid
  points; a viewer that samples the exact keys every frame differs by construction.
- The live path (`bit 0` of obj+0x5D = 0, config word +0x38 bit 26 set) samples keys exactly each frame
  (translation linear, quaternion shortest-arc nlerp + normalization), accumulates weighted quaternion/translation
  with hemisphere alignment against the running sum, normalises once, composes the hierarchy and applies the LOD+0x98
  starting-pose matrix (`0x14239b0d0`).
- Shipped CFGs: 343 of 7,927 set bit 26 (313 with animations) -> those take the live path; the rest take baked
  (game-data-scan). Not checked here by a viewer run or a picture: this section is code proof only. Not decoded:
  the creator/contents of the LOD+0x98 starting-pose matrices, whether shipped skeleton link arrays always list
  parents before children (the parent pass is single-pass), and the non-animation meaning of the remaining clip-link
  object fields. Correction to E4 ("Installed-exe pose-table read"): the table step is the literal 0.1f from
  `0x142398940`, not a field of a sampled record; `[rbp+0x150]` is the 5th stack argument at `0x1423a97f8` and is
  later reused as a spill at `0x1423a9c17`.

**Checked in the installed exe by the people chat, 2026-12-27: the table and its use HOLD, one statement is WRONG.**
- Holds: `0x142398940` `F3 0F 10 0D 38 4C 17 03` loads 0.1 and `0x14239894b` is the only call of `0x1423a9480`; `0x1423a97df..0x1423a980e` makes `ceil(length / 0.1)` steps and one entry more, at even times; parents first, the resting place last. `0x142399490` mixes the two entries number by number (`0x142399535 F3 48 0F 2A F0 | F3 0F 59 F2`, `0x142399574 F3 0F 5C F0`), and gives a joint without a track the unmoved matrix times its share (`0x1423994ad..0x142399502`). `0x142398ce0` adds clips with `weight / sum` (`0x142398df7`), `0x14239a920` has the sum.
- **Wrong: "only real clip starts bake the table".** `0x142398730` has two callers: `0x142398460` and `0x14239b620` (call at `0x14239b689`), and the second also hands over 1.
- **A clip with a LoopCount that is replaced before its end is cut at once, also in Anno 1800 (PROVEN, new):** `0x141dbc954` `39 79 38 | 76 06 | 41 3B C2 | 0F 42 D7` (LoopCount `+0x38` above 0 and the end of the sequence before that of the event: span 0), before the known cut at `0x141dbc967`. Shipped: 174 of 37,200 ANIMATION entries.
- Not read again: the live sampler, the nodes, the pools.
What follows for our files: `skeleton.rs` mixes clips by turns and places of each joint, also for `Rule::Baked`. **[Job 192, WRONG for current code, 2026-12-29: `skeleton.rs:181-208` already builds and mixes the baked table as matrix sum; missing joint adds share*Identity (195-197); see "Job 192".]** The game adds the finished matrices. So during a change of movement (166 ms) limbs take another way than in the game, and a joint that one of the clips does not move is wrong while both run. To be built for `Rule::Baked` of Anno 1800 only, table and sum together; this also answers job 47 for the baked way.

### 4.4 Bone matrices, palette and skinning input

- Bone matrix FUN_142399ea0(instance, out, subObj, objMatrix): accumulator weight 0 -> every bone = objMatrix; else per
  bone normalise q, t /= weight, M = parent == -1 ? M3 * objMatrix : M3 * out[parent]; 12 floats per bone (0x30) —
  [LEAD] — src: ANNO1800-04-RDM-MESH-SKELETON.md:479-485; RD3D-ANIMATION.md:190
- ModelMatrixBuffer (old names cModelMatrixBuffer / CMiscRenderer): CPU vector +0xc0..+0xc8 of 0x30 matrices grown in
  FUN_141cab980 via FUN_141ced200 by *(int*)(model+0xc8+lod*0xa0) (bones per LOD, LOD stride 0xa0); FUN_141d94110 (slot
  8) creates the buffer, capacity (count+0xfff)&~0xfff, stride 0x30, name `ModelMatrixBuffer` (0x1451fe1b8), cached by a
  capacity map +0xd8, buffer +0xe8; FUN_141d944d0 (slot 11) uploads once per frame: transition state 0xc (COPY_DEST),
  Map/memcpy/Unmap, BindSRV(+0xb0, +0xe8, slot 3); no compute skinning — [CONFIRMED layout (old label)] / [LEAD] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:489-506; RD3D-ANIMATION.md:211; RENDER-FEATURE-INVENTORY.md:403
- Palette element float3x4 row-major, translation in column 3, row-vector convention; shader reads palette[base +
  BoneID]; base index = bits 0..19 of instance+0x50; up to 16 influences — [LEAD] — src: RD3D-ANIMATION.md:236;
  RENDER-FEATURE-INVENTORY.md:403
- NumBonesPerVertex from `.rdm` clamped to 16, injected as define NUM_BONES_PER_VERTEX (FUN_141ca86b0) — [LEAD] — **Job 288, 2026-12-31: today the source byte `mat+0x68` is written by the `.cfg` MATERIAL tag `NumBonesPerVertex` via `0x141ca8e70`→`0x141c24310` at `0x141ca8f02`; define `min(byte+0x68,16)` confirmed `0x141ca87c7..e3`; whether `.rdm` header also writes `+0x68` UNCHECKED (wording "from .rdm" not confirmed).** — src:
  RD3D-ANIMATION.md:244
- Skinned bounds FUN_14239c340 evaluates frames 0, 100, 200, ..., transposes to 4x4 and transforms link +0x40 centres
  to an animated AABB — [LEAD] — src: ANNO1800-04-RDM-MESH-SKELETON.md:508-509; RD3D-ANIMATION.md:236, :247
- Sub-mesh descriptor FUN_141ca8e70: +0x20 Name (DAT_145050348), +0x40 ShaderID/ShaderIndex, +0x48 VertexFormat, +0x68
  NumBonesPerVertex, +0x70 material/technique (FUN_141ec99b0) — [LEAD] — src: RD3D-ANIMATION.md:255
- Input layout FUN_141ce2090 from compiled shader reflection; semantic table `.xtext` 0x1451ec520..0x1451ec668
  (SV_POSITION 0, NORMAL 1, TANGENT 2, BINORMAL 3, TEXCOORD 4, COLOR 5, BLENDWEIGHT 6, BLENDINDICES 7); type literals
  float 0x14509637c, sint 0x1451ea76c, uint 0x1451ec64c; float -> FLOAT (n-1), sint +10, uint +14 — [LEAD] — src:
  RD3D-ANIMATION.md:265
- `.rdm` vertex byte layout of BLENDINDICES/BLENDWEIGHT is not in the binary (from shader reflection); the VertexFormat
  decoder at mesh +0x48 NOT FOUND — src: RD3D-ANIMATION.md:482

### 4.5 Animation descriptor 0x28 B (FUN_141dbd170)

- Name-keyed reader (FUN_1400903e0 value by name, FUN_140077d90 bool by name): +0x08 StartTime (DAT_1450df3b0) float,
  +0x0c EndTime (DAT_14510ba68) float, +0x10 GUID (DAT_1450580ec), +0x14 Looped bool, +0x18 ModelID, +0x1c SkeletonID,
  +0x20 BoneID; config-reader nature INFERRED — [LEAD] — src: ANNO1800-04-RDM-MESH-SKELETON.md:439-442;
  RD3D-ANIMATION.md:118
  - Conflicting leads (from Old docs): the Old docs call 0x141dbd170 an ".rdm animation descriptor". This doc
    ("Sequence track elements", PROVEN) has 0x141dbd170 as the serializer of TrackElement type 3 (attached object, vtable
    0x1451fa5b0); keep that identity. The field offsets agree.

### 4.6 Time source

- *(DAT_1462bc7d0+0x4d60): +0x34 frame index, +0x3c time (x DAT_14550d460 -> seconds in the wind code), +0x30 also time
  (FUN_141d86930); owner/writer NOT FOUND (only reads) — src: ANNO1800-04-RDM-MESH-SKELETON.md:548-553, :905;
  RD3D-ANIMATION.md:461
  - Conflicting leads (from Old docs): the Old docs read +0x34 as a frame index. §2b/§2c (PROVEN) use ambient +0x34 as the
    game clock ms and +0x3c as the frame ms; keep those.
- No dedicated time constant buffer found; time reaches the GPU via cbCloth and ModelMatrixBuffer — [NOT FOUND] — src:
  RD3D-ANIMATION.md:471

### 4.7 Cloth (CPU simulation)

- Corrected identity: cloth renderer = vtable 0x1451fd108, id 0x05 (slot 2 0x141d860b0 constants_cloth.fxh, slot 8
  0x141d863b0 UpdateLOD, slot 9 0x141d866a0 -> 0x14f97a4b0); 0x1451fcd60 = debug renderer id 0x0f (older label
  CClothRenderer superseded) — [CONFIRMED (both vtables dumped), old label] — src: ANNO1800-04-RDM-MESH-SKELETON.md:557-561, :878
- id-0x0f object: secondary vtable 0x1451fcd40, ctor 0x141d887f0, dtor 0x141d889d0 (0x150), created at 0x141c3f1c5;
  source literal ClothRenderer.cpp; passes Cloth Shadow/Reflection/Cloth/Transparent Cloth (pass id 7); 25-slot vtable;
  slot 22 binds cGhostDiffuseTex + cbGhost; ctor defaults +0x124..+0x12c 0.5f, +0x144/+0x148 1.0f — [LEAD] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:565-577
- Cloth renderer functions: InitEffect 0x141d860b0 (pass id 7 twice, config {4,1,8,4,0x100,8,0x10,2},
  constants_cloth.fxh -> +0x70); UpdateLOD 0x141d863b0 (cap 0x42, budget 320000, mask 0x70000000000000; 0x141d88020,
  0x141d88420); UpdateWind 0x141d86930; pass executor 0x141d87060; BindClothResources 0x141d872a0 (cClothSimVertices
  0x1451e9ee0, cbCloth 0x1451e9ed8); UpdateClothSimVertexSB 0x141d87840 (thunk 0x141d866a0); Resize 0x141d87cc0;
  overdraw binders 0x141d896f0/0x141d89c70; cloth.fx literal 0x1451e37e0 ref 0x141c37150 — [LEAD] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:581-593 (the numbers here are leads to read from the exe, not values to type in)
- CClothManager ctor 0x141e504a0, vtable 0x145208b38, global DAT_1462bc7f0; wind zones +0x130 (0x14 B); global wind
  DAT_1462bc7c8+0x28..0x30; Update FUN_141e50a00; cloth object fields: +0x40 bind matrix, +0xa0 sim, +0xc0 LOD cap 66,
  +0x138 24 B vertices, +0x150 constraints 0x20 B, ... — [LEAD] — src: ANNO1800-04-RDM-MESH-SKELETON.md:597-609
- Sim step FUN_141c850e0(cloth, dt): LOD propagation, bind, forces, pin relaxation, gravity + wind FUN_141c830a0,
  distance constraints, iterations n = (int)(pow(DAT_14550da28, lod) * DAT_14550da60 - DAT_14550d9f8), Verlet
  FUN_141c83590, normals FUN_141c848a0; CClothEdgeTessellator::TessellateEdges 0x141c7c330 — [LEAD] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:613-624
- Wind FUN_141d86930: in a zone dir * (1 - d/(r*k)) * strength, else global wind x sin/cos(time) — [LEAD] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:628-630
- m_pClothSimVertexSB 0x1451fdd00 stride 0x18, capacity next_pow2 with minimum 0x1000, Map/memcpy/Unmap per frame,
  lod <= 10; no compute dispatch — [LEAD] — src: ANNO1800-04-RDM-MESH-SKELETON.md:634-640
- Direct callers of UpdateClothSimVertexSB / BindClothResources not found (function-pointer table) — [NOT FOUND] — src:
  ANNO1800-04-RDM-MESH-SKELETON.md:910-912

### 4.8 Object quality setting (graphics option 10, +0x74, max 4) and model LOD

- Body 0x14f8da980 reads +0x74 at 0x14f8da98b; tiers t0..t4 write +0x80 (2/1/0/0/0), +0x88 (50/60/70/85/100), +0x8c
  (3.0/2.5/1.8/1.4/1.0); flag 0x800 (0x14f8daa65..0x14f8daa80) — [PROVEN] — src: ANNO1800-17-GRAPHICS-SETTINGS.md:922-930
  (values to be read from the exe at those addresses, not typed in)
- +0x80 is a LOD floor: 0x141cc204d..0x141cc2057 level = max(level, +0x80); also 0x141e7eecd / 0x141e7ef03 / 0x141e92add
  — [PROVEN] — src: ANNO1800-17-GRAPHICS-SETTINGS.md:935-945
- Integer = trunc(10240 * (1 + 0.15*vdTier^2) * (0.5 + 0.01*pct) * (1 + 0.4/f^2)) at 0x141da0fde..0x141da107a (constants
  0x14550da48, 0x14550d5cc, 0x14550d868, 0x14550d4bc, 0x14550d700, 0x14550d694, 0x14550df98; second term x2048
  0x14550df50) — [PROVEN]; its later use [UNKNOWN] — src: ANNO1800-17-GRAPHICS-SETTINGS.md:946-973
- Other consumers: 0x141efd7bf (+0x88 to 0x141efffd0), 0x141e954f4 (+0x8c); slot gate 0x141c9dc5e CMP +0x74,2 —
  [PROVEN] — src: ANNO1800-17-GRAPHICS-SETTINGS.md:933, 973-974
- +0x84 is not written by the helper (ctor 0xffffffff, 0x141c465be, 0x141c40f13, EndFrame reset) — [PROVEN] — src:
  ANNO1800-17-GRAPHICS-SETTINGS.md:930-932
- The object-quality option writes none of the ViewDistance record; the old viewer's reading is superseded — [PROVEN] —
  src: ANNO1800-17-GRAPHICS-SETTINGS.md:974-975, 2248
- **ANIMATION_TRANSFORM alignment mode 2 ported (run `46d9757b`, 3840x2400):** `sub_141c8ce80` mode 2 reads weather +0x2c/+0x30 and calls `0x141fb03b0` to build the shortest-arc quaternion from (1,0,0) to that direction; the common block left-multiplies the current rotation (Hamilton `alignment * current`), then `0x141c8c220` applies the rotation step. Implemented for mode 2 only; spring and modes 1/3..6 are still counted as not implemented. **confirmed 2026-12-27 (job 64): 1800 mode 2 = weather wind (tag `Alignment` 2 -> jump table `0x141c8d824` tag 2 -> `0x141c8cfef`, reads weather `[0x1462bc7c8]+0x2c/+0x30` at `0x141c8d020/34`, calls `0x141fb03b0` at `0x141c8d03a`); mode 1 = light `0x141c8cf0c`, mode 3 = camera `0x141c8d054`, 4/5/6 = clock hour+minute/minute/second; 117 `0x142318f60` table `0x142319ad8` tag 2 = wind `0x142319111` (`env+0x54/+0x58` at `0x14231912d/132`); 46 files (1800) and 27 files (117) carry `<Alignment>2</Alignment>`.** Run: 7 instances on the animation path (one MODEL node, `Alignment=2`, rotation zero); the mode-2 alignment is identity at the shipped initial wind (1,0) on this island. 827 tests pass.

## Colour of a mesh (Anno 1800, 2026-12-26)

- PROVEN: `CModelConfig::BuildInstanceData` 0x141caa610 packs an 8-bit ARGB colour into 16 bits: the top four bits of
  each channel (`and 0F00000h` / `0F000000h` / `0F000h` / `0F0h` with shifts, 0x141caad82 to 0x141caadc8). The second
  colour, for the dye, is packed the same way without alpha (0x141caada9 to 0x141caade5).
- PROVEN (shipped shader): `GetObjectColor` (model_base.fxh:98) gives nibble / 15 and squares r, g and b
  (`FastGammaToLinear`, functions.fxh:113). model_common.fxh:562 multiplies the albedo by it, :634 the alpha.
  Where the material is dyed, :551 and :557 put the dye colour in its place.
- PROVEN: the 8-bit colour is that of the COLOR_TRANSFORM: this function reads it from the state at +0x24 (0x141caa831).
- PROVEN, `0x141c952b0`: each COLOR_TRANSFORM takes the target of its state (white if none fits) and goes there over
  `Time`. Byte +0x18 of a state (28 bytes long; the only one left for `Multiply`) and the sign bit of ctx+0x30 decide:
  the first colour replaces r, g, b and a, each times the old alpha (0x141c9553c); with `Multiply` set, or when one was
  applied before, it is multiplied by the old colour channel by channel (0x141c954d2). Then the sign bit is set
  (0x141c955b5), and from then on a step without `ApplyAlways` is left out (0x141c952cd to 0x141c952d7).
- PROVEN: rounding to eight bits: clamp to 0..1, times 255 (0x14550de68), plus the float at 0x14550d700, cut off
  (0x141c955a0 to 0x141c95609), stored as ARGB in ctx+0x24.
- PROVEN (main chat, 2026-12-26): colour and sign bit go with the state from a file to what it holds. Between 0x141c80000 and
  0x141e80000 only one place takes the sign bit away: 0x141cb59d0, in the update of a PARTICLE. The updates of a FILE
  (0x141c9d590, table 0x1451eee60) and of a MODEL (0x141c9b1e0, called at 0x141caa64a) do not. So an effect in a coloured file
  takes only its alpha and begins with a colour of its own or with white (0x141cb5a2e); a lamp takes the whole colour
  (0x141ca2216), and so does a model. Read only in part: how the state is copied for the children behind 0x141c9d8b5.
- **Shipped (7,927 `.cfg`):** entries with a COLOR_TRANSFORM: PARTICLE 1,642, MODEL 644, PROPCONTAINER 563, FILE 280 (12 hold
  particles, 41 something with a colour of its own), LIGHT 124, CLOTH 73, DECAL 69. `Multiply` is 1 in 76 states of 5,597.
  19 entries have several steps; the ten smokes of heavy_colony01_01.cfg get 0.6 x 0.1 = 0.06 of alpha.
- **Built:** `colors_of` and `shaded` in `rust/files/src/gate.rs` (2026-12-26). LEFT OUT: the alpha that was there before does
  not dim red, green and blue of a first colour; seen only while something fades.
- **Held files and attached models: the 0x40-byte state in the link (E45 `parts.rs` / `shaded`, PROVEN 2026-12-26).**
  The draw part of a model is `this` = object+0x50 (vtable `0x1451eec18`: slot 2 = `0x141ca6010` update, slot 3 =
  `0x141ca61d0` draw). Its attached objects hang in the list at `this+0xC8` (= object base +0x118). Each 0x68-byte list
  node (`0x141ca7330` allocates it at `0x141ca73c0..0x141ca740b` from pool `[0x1462BC7E8h]+0x44D8/+0x44E0/+0x44E8/+0x44F0`,
  zeroes it at `0x141ca742f..0x141ca7446`) has:
  - `+0x10` child draw object (argument `rdx`), `+0x18` shown byte (0 at creation, set to the child vtable `+0x10`
    return at `0x141ca76d7`), `+0x5C`/`+0x60` flag masks from the two creation arguments `r8d`/`r9d`
    (`0x141ca749d`/`0x141ca748e`), `+0x64` dword from the 5th argument (`0x141ca7496`);
  - **`+0x1C..+0x5B` is the 0x40-byte transform/render state** (same layout as the state at `+0x00` pos, `+0x0C` quat,
    `+0x1C` scale, `+0x24` packed ARGB colour, `+0x30`/`+0x38` flags). **`0x141ca7330` fills all 0x40 bytes at
    creation by copying the holder's state at object+0x78, +0x88, +0x98, +0xA8 into node+0x1C, +0x2C, +0x3C, +0x4C**
    (`0x141ca7469..0x141ca7499`: four `movups xmm`), then links the node into object+0x118 (`0x141ca74a1..0x141ca74b1`).
    Callers: `0x141c62160` (model indices resolved from arrays at `+0x178`/`+0x180`/`+0x190`, calls at 0x141c622f1/...
    from `0x141c46150` and `0x141c59990`) and `0x141e5f470` (object rebuild, saved 0x18-byte records `{child, r8d, r9d,
    dword}` at `+0xF0`, call at `0x141e5f97b`).
  - **The half at link+0x20..+0x3F (state+0x20..+0x3F, node+0x3C..+0x5B) is refreshed each update by `0x141ca7550`**
    (called from `0x141ca6010` at `0x141ca60c5` when the list is not empty; it saves the child's old state at
    `0x141ca75a1..0x141ca75c9`, writes the node state into child+0x78, calls child vtable `+0xD0`, and restores):
    - state+0x20 byte (node+0x3C, `0x141ca75dd`): holder state+0x20 byte (`[rsi+0x98]`) when `node+0x64 & 8` is set,
      else the low byte of child state+0x20 (`[rdi+0x98]`); state+0x21..0x23 stay from the creation copy;
    - state+0x24 **colour** (node+0x40, `0x141ca75e0..0x141ca762a`): holder state+0x24 (`[rsi+0x9C]`), or child
      state+0x24 (`[rdi+0x9C]`) when child state+0x30 has bit 31 and bit 30 set (`test r8d,r8d` + `bt r8d,1Eh`, from
      xmm1 = `[rdi+0xA8]`);
    - state+0x28 (node+0x44) = holder state+0x28 (`[rsi+0xA0]`); state+0x2C (node+0x48) = holder state+0x2C
      (`[rsi+0xA4]`);
    - state+0x30 flags (node+0x4C) = `(holder state+0x30 & node+0x5C) | (node+0x60 & child state+0x30)`;
    - state+0x34 (node+0x50) = child state+0x34 (`[rdi+0xAC]`, set at `0x141ca76e8`);
    - state+0x38 (node+0x54) = `(child state+0x38 & 0x0F430E80) | (holder state+0x38 & 0xF0BCD10F)`
      (`0x141ca763a..0x141ca7657`);
    - state+0x3C (node+0x58) is not written by `0x141ca7550`; it keeps the creation copy of holder state+0x3C.
  - **Place half:** `0x141ca7780` writes only state+0x00..+0x1F (pos `+0x00/+0x04/+0x08`, quat `+0x0C`,
    scale `+0x1C`; writes at `0x141ca77e4`, `0x141ca7a08..0x141ca7a12`, `0x141ca7b32`/`0x141ca7d9b`) from child state
    (`[rbx+0x10]+0x78`) and holder state (`[rsp+40]`), called by draw `0x141ca61d0` at `0x141ca65a6` (rdx = node+0x1C,
    5th arg = node+0x64); the same draw then copies all four xmmwords of the node state into the child's state at
    `[r14+0x78..+0xB8]` (`0x141ca65af..0x141ca65fe`) before calling the child vtable `+0xD0`. A second caller of
    `0x141ca7780` is `0x141cd33c5` in `0x141cd3160` (temporary place in a separate pass, not the node).
  - **Relevance to `shaded`:** a held file/model inherits the holder's packed ARGB colour at state+0x24 unless its own
    state+0x30 has both bit 31 and bit 30 set, and inherits a masked mix of the 0x30/0x38 flags; the colour half of the
    held link is therefore not independent of the holder.

## Transform state, COLOR_TRANSFORM callers and prop colour (E40, E42, 2026-12-26)

Read in the installed Anno 1800 exe with `anno_research 1800 code` / `refs` / `bytes`.

### The state that `0x141c952b0` changes

- `0x141c952b0` (COLOR_TRANSFORM apply) takes `rcx` = runtime COLOR_TRANSFORM object and `rdx` =
  a shared **transform/render state** (also `rdi` inside the function), not a private context. That
  state is what the node update passes to every transformer and what the draw-data builders read:
  - `+0x00..+0x0B`: three floats (position), `+0x04`, `+0x08` used in distance/fade math; `+0x1C`
    float (scale/fade factor); `+0x24` **packed ARGB colour** (`0xAARRGGBB`: bytes +0x24=B, +0x25=G,
    +0x26=R, +0x27=A); `+0x30` dword flags (bit 31 = a colour transform was applied this frame,
    bit 30 tested at `0x141cb5a28`, bit 24 tested at `0x141cb5ab7`); `+0x38` dword flags (bit 0,
    `0x5000`, bit 25 `0x2000000`).
  - `0x141c952b0` writes the packed colour back at `0x141c9561c mov dword ptr [rdi+24h], edx`, sets
    bit 31 of `[rdi+0x30]` at `0x141c955b5 bts r9d,1Fh` and returns `al = (alpha byte != 0)`
    (`0x141c9561f..0x141c95631`).
- Runtime transform object `rcx`: `+0x10` = COLOR_TRANSFORM config (states at `+0x28`, stride 0x1C),
  `+0x20` = current state index, `+0x24..+0x30` = float4 colour of the current state,
  `+0x34` = elapsed time in the state (all read at `0x141c953a2..0x141c953bc` and written at
  `0x141c9549d`/`0x141c954a4`).
- **The loop that calls slot `+0xD0` (PROVEN), of a PARTICLE only:** **[Job 188, confirmed 2026-12-29: `0x141cb5920`/call at `0x141cb5a10`; see animation-and-feedback.md "Job 188".]** `0x141cb5920` (called at `0x141cb4a2f` from the update
  of a particle's node, `0x141cb49d0`; FILE, MODEL and LIGHT have their own loops and keep the mark): `0x141cb59c6..0x141cb59d7` clears bit 31 of `state+0x30`
  (`mov edx,[rbx+30h]; btr edx,1Fh; mov [rbx+30h],edx`); if `[node+0x18] & 1` is set the loop is
  skipped (`0x141cb59da..0x141cb59e8`); else it runs `i = 0 .. [node+0x28]-1` over the pointer vector
  `[node+0x20]`:
  `0x141cb5a00 mov rax,[rdi+20h]; mov rdx,rbx; mov rcx,[rax+rcx*8]; mov rax,[rcx]; call qword ptr
  [rax+0D0h]` (`0x141cb5a10`). A return of `al = 0` stops the loop and hides the node
  (`0x141cb5a16..0x141cb5a18`). After the loop: if bit 31 of `state+0x30` is 0 and bit 30 is 0, it
  does `or dword ptr [state+24h], 00FFFFFFh` (`0x141cb5a2e`) – RGB becomes white, alpha keeps
  whatever the caller put there.
- **The transform object class (ZCL, RTTI COL `0x1456675e8`, vtable at `0x1451edea0`, secondary at
  `+0x30`/`+0x38`, constructors `0x141cb3a60`/`0x141cb3b40`, object size > 0xD8):** node fields read
  by `0x141cb5920`/`0x141cb49d0`: `+0x10` config, `+0x18` flags byte, `+0x20` transformer vector,
  `+0x28` count, `+0x40`, `+0x48`, `+0x4C`, `+0x54`, `+0xD8`, and `[config+0x88]` (schedule/gate),
  `[config+0xCC]`. The node update copies the 0x40-byte state into `node+0x5C` (`0x141cb4d59..`) and
  pushes `node+0x30` into the output vector (`0x141cb4d8f`).
- **Start colour and `+0x30` (E40):** the state is filled by the caller before the node update: the
  loop clears bit 31 of `+0x30`, and `COLOR_TRANSFORM` at its top skips when `ApplyAlways`
  (`config+0x20` bit 0) is 0 and `state+0x30` is negative (`0x141c952cd..0x141c952d7`); after the
  loop RGB is forced to white if no transform set bit 31. So the starting RGB is irrelevant (white
  default), the starting alpha (`+0x27`) is kept, and bit 31 is the per-frame "a colour transform
  ran" marker. When bit 31 is already set (a previous transform ran this frame, `0x141c954ae..
  0x141c954cb`), the next transform takes the multiply path (old colour x new colour channel by
  channel, `0x141c954d2`); the same multiply path is taken when the state's `Multiply` byte
  (config state `+0x18`) is set. The first transform on a clear bit 31 takes the replace path
  (`0x141c9553c`: new colour x old alpha/255). This explains the two COLOR_TRANSFORM of the
  `heavy_10` PARTICLE cfg: state 1 (`ApplyAlways 0`, alpha 0.6, `Multiply 0`) replaces with
  (1,1,1,0.6) and sets bit 31; state 2 (`ApplyAlways 1`, alpha 0.1, `Multiply 0`) is allowed by
  `ApplyAlways` despite the set bit and multiplies to alpha 0.6*0.1 = 0.06.
- **Where `state+0x24` goes (PROVEN for MODEL):** `0x141caa610` (`CModelConfig::BuildInstanceData`)
  reads `mov esi, dword ptr [rbp+24h]` (`0x141caa831`, `rbp` = its `rdx` state argument) and packs
  the top 4 bits of each channel into 16 bits (`0x141caad82..0x141caade5`); alpha nibble is stored
  in instance `+0x9c` (see "Colour of a mesh" above). So the model's instance colour is the state
  colour after all COLOR_TRANSFORM objects of its node ran.

### E42 — COLOR_TRANSFORM on a PROPCONTAINER: colour of each prop (ANSWERED, installed exe)

Read in the installed `Anno1800.exe` with `anno_research 1800 code`; all addresses below are installed addresses.
The answer is: the transform colour is **multiplied** with the prop entry's own colour, and the CPU
**halves RGB when packing** (`* 0.5 * 255`), so the shader's `/127.5` restores the 0..1 factor; it does not double it.

1. **Container update copies the state colour into the container.** `0x141cbcc50` (table slot `0x1451edad0`)
   is the PROPCONTAINER transform-state update. Its state argument `rdi` is the shared 0x40-byte state
   (`+0x00` position xyz, `+0x0C` quaternion, `+0x1C` uniform scale, `+0x24` packed ARGB, `+0x30` flags,
   `+0x38` flags, `+0x3C` fade flags). It runs the node's transformers through slot `+0xD0` (the COLOR_TRANSFORM
   step `0x141c952b0`), and after the loop, if neither bit 31 (a colour transform ran) nor bit 30 is set in
   `state+0x30`, it forces RGB white with `or dword ptr [rdi+24h], 00FFFFFFh` at `0x141cbcd54`. It then copies
   the state into the container node: `mov eax,[rdi+24h]` at `0x141cbd1d6`, compare/store `[rbx+70h]` at
   `0x141cbd1d9..0x141cbd1e2`. So container `node+0x70` = the packed ARGB state colour after all
   COLOR_TRANSFORM steps, with alpha already adjusted by the transform's replace/multiply path.
2. **Container spreads its state to every prop (`0x141cbbcf0`).** Called from the dirty-flush `0x141cbd250`
   (table slot `0x1451ede80`, `call 0x141cbbcf0` at `0x141cbd26c`) and from the component message handler
   `0x141cbe490` (`0x141cbe55e`). For each entry in the config's `Props` vector it composes the container
   transform into the prop placement (`rdi`):
   - reads the container's packed colour `ecx = [rbx+70h]` at `0x141cbc560`; splits bytes `R=(ecx>>16)&0xFF`,
     `G=(ecx>>8)&0xFF`, `B=ecx&0xFF`, `A=ecx>>24` (`0x141cbc566..0x141cbc5b4`);
   - divides each by 255 (`divss ..., 255.0` at `0x141cbc5c7..0x5df`), then multiplies each by the config
     `PROP` entry's float4 colour at `[rsi+0x68..+0x74]`:
     `R * [rsi+0x68]` at `0x141cbc5d0`, `G * [rsi+0x6C]` at `0x141cbc5e3`, `B * [rsi+0x70]` at
     `0x141cbc5e8`, `A * [rsi+0x74]` at `0x141cbc5d5`; results go to stack `+0x48..+0x54`
     (`0x141cbc5ed..0x141cbc600`);
   - writes the product back into the prop placement's float4 colour at `+0x68..+0x74` together with the
     composed transform (`movups [rdi+60h]` at `0x141cbc92b`, `movsd [rdi+70h]` at `0x141cbc92f`).
   The config `PROP` colour defaults to white (`0x141f30c20` initialises `+0x68..+0x74` to `1.0f` at
   `0x141f30c84..0x141f30c99`), matching the shipped data (no CFG `<Prop>` carries its own colour). Thus for
   shipped CFG prop containers the placement colour equals the container's COLOR_TRANSFORM colour; it is
   still a **multiply**, not an assignment.
3. **The packer halves RGB and writes `data3.x` (`0x141d83480`).** Called from `0x141da0dc0` at
   `0x141da0e4b` (table `0x1451fc0d0`). It copies the placement float4 from `[rcx+0x68]` (`movups xmm0,[rcx+68h]`
   at `0x141d8348d`), optionally multiplies it by the `.prp` `<Colors>` palette pick through `0x141f06d90`
   (`call` at `0x141d834bf`; pick = `([rcx+0x80]>>6)&0xF`), clamps alpha to
   `min(alpha, byte[rcx+0x29]/255)` (`0x141d834d5..0x141d834ea`), and packs:
   `RGB = trunc(c * 0.5 * 255 + 0.5)` (`mulss xmm0, 0.5; mulss xmm0, 255; addss 0.5; cvttss2si` at
   `0x141d835e8..0x141d83632`), `A = trunc(a * 255 + 0.5)` (`0x141d835ed..0x141d83615`), word
   `(A<<24)|(R<<16)|(G<<8)|B`, then clears the two lowest bits of blue (`and edx,0FFFFFFFCh` at
   `0x141d8367e`, the partition-index bits). So the normal 0..1 colour goes into 0..127.5 byte steps, and the
   lower half of the byte range is the 0..1 range; values 1..2 use the upper half.
4. **Shader restores exactly that factor.** `functions_prop.fxh:101-110` `UnpackPropColor` takes
   `R = ((p>>16)&0xFF)/127.5`, `G = ((p>>8)&0xFF)/127.5`, `B = (p&0xFF)/127.5`, `A = (p>>24)/255`, then
   `GammaToLinear` (pow 2.2). Because the CPU multiplied RGB by 127.5, the shader recovers the product
   (state colour x prop colour x palette pick), not twice it. The earlier open question "state word written
   unchanged or halved" is answered: **halved (0.5 * 255) in the packer**, with the palette pick applied
   immediately before the pack. The `GammaToLinear` afterwards is the normal shader colour-space step.
5. **What this means for the viewer (`gate.rs` `shaded`, `material.rs`, `parts.rs`):** a COLOR_TRANSFORM on a
   PROPCONTAINER multiplies the prop's base colour by the transform colour (state colour replaces only because
   the CFG prop's own colour is white), alpha included, and the result is linearised by the shader's
   pow 2.2 as for any prop colour. The prop's `.prp` palette still multiplies on top. The fade-only fields
   `+0x74`/`+0x78` (defaults `1.0f`/`0.0f`, `0x141cbcde8` and `0x141cbc570`, set by `0x141cbcc50` when
   state bit `+0x3C` bit 0 runs a fade type) can further scale the colour/position during that fade; normal
   COLOR_TRANSFORM without that fade uses the path above unchanged.

## Installed-exe track weights (E3, 2026-12-26)

Read with `anno_research 1800 code 0x142399C10` and `0x142398F80`; these are
installed-executable addresses. `0x142399C10` walks each active track node
`rsi`; `r15d` is the current integer frame. The node fields read by this code
are `+0x10` clip pointer, `+0x18` end frame, `+0x24` speed, `+0x28` weight
scale, `+0x30` running time, `+0x34` previous frame, `+0x38` blend start,
`+0x3c` blend length, `+0x40` from-weight, `+0x44` to-weight, `+0x48` result.

For a non-null clip whose end frame has not passed:

1. `time += (frame - previous_frame) * speed` (`0x142399D01..0x142399D21`:
   `sub eax,[rsi+34h]`, `mulss xmm0,[rsi+24h]`, `addss xmm0,[rsi+30h]`,
   stored at `[rsi+30h]`).
2. `f = clamp((frame - blend_start) / blend_length, 0, 1)`
   (`0x142399D09..0x142399D3D`; the bounds are 0 in `xmm6` and 1 in `xmm7`,
   with `maxss` then `minss`).
3. `weight = (((1 - f) * from_weight) + (f * to_weight)) * weight_scale`
   (`0x142399D41..0x142399D57`: multiply by `[rsi+44h]` and `[rsi+40h]` in
   that order, add, multiply by `[rsi+28h]`, store at `[rsi+48h]`). If the
   weight is zero or negative (`comiss` at `0x142399D54`, `jbe` at
   `0x142399D5C`) that track is skipped.
4. The sampler `0x142398F80` is called with this weight. It advances the
   sample time in milliseconds by `0.001` (`0x142398FFB`) and accumulates a
   weighted per-bone value into the destination (weight passed at
   `[rsp+0F0h]` is held in `xmm10`; accumulation at
   `0x142399148..0x142399191`; sign handling at `0x14239910E..0x142399119`).
   The caller adds the same weight to an accumulator (`0x142399DE9..0x142399E03`).

Later read with the installed executable: `0x142398460` is the track start
function. At `0x14239860F` it stores stack argument `[rsp+B0h]` into
`[rdi+38h]` (blend start) and `[rsp+B8h]` into `[rdi+3Ch]` (blend length).
It initializes `from_weight [rdi+40h] = 0x3A800000` = 1/1024 = 0.0009765625,
`to_weight [rdi+44h] = 1.0`, and result `[rdi+48h] = 0`.

There are two callers:

- `0x14239C40A` (`0x14239C340`) passes blend start 0 and blend length 0 along
  with from=1, to=1; this is the immediate/no-fade start.
- `0x141DBC79B` (`0x141DBC620`) is the transition path. It passes blend start
  `max(current, session[+0x34])` (`[rsp+40h]`, from `0x141DBC776..0x141DBC780`)
  and a length in `[rsp+48h]`. That length is `r11d` when nonzero, otherwise
  the 16-bit value at `[rdi+28h]` (`0x141DBC728..0x141DBC72D`). `r11d` comes
  from `int((float)[rsi+18h] - (float)[rsi+8]) * [rdi+2Ch]`
  (`0x141DBC6C9..0x141DBC6F8`). The exact meaning of these two time-like
  fields and the 117 rule are still open for E3.

Cross-check from the event loop `0x141DBC1D0`: at `0x141DBC2EF..0x141DBC2F6`
it passes `rcx = rsi` (the runtime sequence node, loaded at entry from the
caller's `rcx`) and `rdx = rbx+0x10` (the type-0 event element) to
`0x141DBC620`. So the transition caller's `rdi` is the runtime sequence node,
not the config reader's SEQUENCE object. The config reader's `DisableEffects`
at config `+0x28` does not determine what the runtime node keeps at
`+0x28`; the transition fallback `word [node+0x28]` is a separate field and
is still unnamed. (The earlier doubt about the caller identity is resolved;
the fallback is not yet proven to be milliseconds.)

### Installed-exe pose-table read (E4, 2026-12-26)

Read `0x1423A9480` in the installed 1800 exe. It allocates a `0x18`-byte
object, stores it at `[clip-or-instance+0x28]`, counts records from
`[[s+0x90], [s+0x98])` (`0x1423A9506`) and for each calls **`0x1423A9730`**
(`0x1423A963B`) with the table entry, clip data and a float argument.

`0x1423A9730` covers one recorded track:

- It loads the clip duration at `[rdi+0x38]` in ms, multiplies by `0.001`
  (`0x1423A97DF..0x1423A97EF`) and divides by `[rbp+0x150]`
  (`0x1423A97F8`), then floors the result and adds one (`0x1423A9805..0x1423A9815`).
  So the entry count is `floor(duration_seconds / step) + 1`.
- `[rbp+0x150]` is not a literal: it is read from `[rdx+rcx+0x28]` for the
  sampled record (`0x1423A9C11..0x1423A9C17`), so the table step is
  **record-driven**, not a hard-coded `0.1`. Where the loader puts `0.1` into
  that record, how `0x142399490` mixes adjacent entries, and what happens for
  a clip that omits a joint are still open.

## Held models and running clips (jobs 3 and 13, solved, 2026-12-26)

Read with `anno_research 1800 code`; installed-exe addresses.

- **Track start `0x142398460` (PROVEN).** Looks up/creates the track node through `0x142398730` (clip bound to skeleton; returns the node), stores in the node: `+0x18` = stack arg (start frame/time), `+0x1c = 0x7FFFFFFF` (`0x1423985da`), `+0x20` = second stack arg, `+0x24` = speed float, `+0x28` = weight scale float, `+0x2c = 0`, `+0x30` = current time, `+0x34` = previous frame, `+0x38` = blend-start (stack arg at `[rsp+B0h]`, `0x14239860f`), `+0x3c` = blend length (stack arg at `[rsp+B8h]`), `+0x40` from weight = `1/1024` (`0x3A800000`), `+0x44` to weight = `1.0`, `+0x48` result = `0`. Adds the node to the instance's track container `+0x30`.
- **Track update `0x142399c10` (PROVEN; corrects the older wording).** Per active node `rsi`, current integer frame `r15d`: skips when the clip pointer `[rsi+0x10] == 0` (`0x142399ce4`) or `[rsi+0x18] > r15d` (`0x142399cee cmp dword [rsi+18h], r15d; 0x142399cf2 ja 0x142399e12`). So the gate runs the update once the frame has reached `[+0x18]`; `[+0x18]` behaves as the start frame. `+0x1c` is `0x7FFFFFFF` from the start function and no end-frame test appears in this function. Then time `+= (frame - [+0x34]) * [+0x24]`; `f = clamp((frame - [+0x38]) / [+0x3c], 0, 1)`; `weight = ((1-f)*[+0x40] + f*[+0x44]) * [+0x28]`; weight <= 0 skips the sampler; otherwise adds weight to the pose accumulator `[r8+0x18]` and calls `0x142398f80` with the weight, and stores `[+0x34] = frame`. So a null clip simply gets no track sample, and a not-yet-started track is left alone.
- **Held models: the clip-use counter (job 13, PROVEN in installed exe).**
  - **Which field puts a MODEL into a sequence:** no field on the MODEL itself. A SEQUENCE's `TrackElement` of type 0 names `<ModelID>` (element `+0x10`, reader `0x141dbb470`: StartTime `+0x08`, EndTime `+0x0C`, ModelID `+0x10`, AnimationID `+0x14`). When the sequence reaches that element, `0x141dbc620` resolves `ModelID` through `0x141cbfb90(modelList, 2, ModelID)` (at `0x141dbc660..665`) and starts its clip. So a held MODEL is shown in sequence S exactly while at least one active type-0 element of S has its ModelID.
  - **Counter byte:** each resolved MODEL (and PARTICLE, type 5) node has a counter object embedded at `+0x38`, with its count byte at node `+0x40` and a notify vfunc at `+8` (`lea rcx,[rdi+0x38]`; `mov byte [rcx+8],...`; `call [rax+8]`).
  - **Reset/setup `0x141cc10d0`:** walks every node of the CFG layer and sets the count of every MODEL (type 2) to `0xFF` (`0x141cc113b..1148`: `cmp byte [rsi+0x40],0xFF; ... mov byte [rcx+8],0xFF`) and every PARTICLE (type 5) to `0xFF` (`0x141cc11ea..11f8`). Then for every SEQUENCE node (type 10) it calls `0x141cc7980` (`0x141cc129b`). `0x141cc7980` walks the sequence's tracks; for each type-0 clip (target type 2) and type-1 element (target type 5) it resolves the target node and writes its count byte `0` if it was not `0` (`0x141cc7a91..7a9e`, `0x141cc7a91 cmp byte [rdi+40h],0; ... mov byte [rcx+8],0`). So after setup, a model named by **any** sequence of the CFG starts at `0`; a model no sequence of the CFG names stays at `0xFF` and is always drawn. `0x141cc09f0` (sequence stop/reset) resets the same way at its tail (`0x141cc0b71`).
  - **+1 on clip start (`0x141dbc620`):** stores the target counter pointer into the event runtime `+0x20` (`0x141dbc6b8 mov [rbx+20h],rax` where `rax = r9+0x38`), then at the end reads `al = [rcx+8]` (node `+0x40`), if `al < 0xFF` increments it, stores it and calls vfunc `+8` (`0x141dbc7d4..7e8`).
  - **-1 on clip stop (`0x141dbc550`):** if event `+0x20` exists, reads `al = [rcx+8]`; if `al != 0` decrements it, stores it and calls vfunc `+8` (`0x141dbc566..582`). Called from the event loop `0x141dbc1d0` at `0x141dbc362` and from sequence stop `0x141dbbba0` at `0x141dbbbdc`.
  - **Draw test (`0x141caa610`):** at `0x141caa636` `cmp byte [rcx+0x40],0`; `seta r9b` (`0x141caa642`) passes `count > 0` to `0x141c9b1e0` (`call 0x141caa649`). In `0x141c9b1e0`, `test byte [rcx+0x18],1` returns false immediately if set (`0x141c9b1fa..20c`); if `r9b` is false (count == 0) it checks bit 1 of the global byte `[0x1462D7748]+0x310` (`0x141c9b212..229`): if that bit is clear it returns false (`0x141c9b2de`), otherwise it continues. `0x141caa650` then leaves the node out (`je 0x141cab2dd`). The same call also runs the node's transformers (slot `+0xD0`), so visibility/color transformers still apply.
  - **What happens before, during, after, or without a clip (PROVEN):** before a clip's StartTime the counter is `0` -> hidden; the type-0 event starts at StartTime -> `+1` -> drawn; at EndTime the stop handler decrements -> back to `0` -> hidden again unless another overlapping clip of the same model keeps it > 0. In a sequence with no type-0 element naming that model the counter stays `0` -> hidden for the whole sequence. A model never named by any sequence of its CFG keeps `0xFF` -> always drawn (the counter saturation at `0xFF` in `+1` leaves it untouched). A type-0 clip with `StartTime == 0` and its ANIMATION `LoopCount == 0` is held active (`0x141dbc040`: `[rbx+8] == 0` and `[anim+0x38] == 0` at `0x141dbc16b/175`, then it sets event duration `0x7FFFFFFE` at `0x141dbc1b6`) instead of ending at EndTime.
- **Correction to the earlier LOD-count guess (job 13, PROVEN):** the 12-byte vector at `LOD+0x68..0x70` is **not** the running-clip list and `0x141cab980`'s count test is not the held-model rule; it is the per-LOD mesh-part vector (a drawable LOD needs `[LOD+0x38] != 0` and a non-empty vector). `0x141ced200` resizes a 48-byte-per-element bone vector (`lea rax,[r8+r8*2]; shl rax,4`), called with the bone count `[LOD+0xC8] + offset` at `0x141cabb17`.
- **Track advance and visibility bookkeeping (PROVEN addresses):**
  - Model per-frame update `0x141cab300` (slot 0 callback; also handles the color/scale state) calls `0x141cabbd0` at `0x141cab315`; `0x141cad70f` calls it too. `0x141cabbd0` picks the current mesh LOD (bits 4..6 of byte `[obj+0x5C]`, LOD stride `0xA0`, availability byte `[model+level+8]`), then for the chosen LOD `r8 = model + level*0xA0` computes `edx = ([r8+0x70] - [r8+0x68]) / 12` (`0x141cabce9..0x141cabd02`, `imul 2AAAAAAAAAAAAAABh`). When `edx > 0` and the object's animation instance slot `[obj+0x60]` exists it creates/replaces the instance through `0x1423980a0(obj, [r8+0x38], ...)` (old instance released by `0x14239b620` + `0x142398240`); when `edx <= 0` it skips creation, calls `0x141ced200([obj+0x68], 0)` and clears bit 0 of `[obj+0x5C]` (`0x141cabd5d..0x141cabd6d`). The instance holds the track list updated by `0x142399c10`.
  - Visibility/selection step `0x141caa610` (slot 11, in the per-batch job before the object's part is added to the result list) resolves the mesh LOD (`[obj+0x10]` / `[obj+0xB0]` -> mesh `+0xD0`, LOD stride `0xA0`), requires `[LOD+0x38] != 0`, computes `edx = ([LOD+0x70] - [LOD+0x68]) / 12` at `0x141caa6f1..0x141caa716`, and if `edx == 0` jumps to `0x141cab2dd` (`je` at `0x141caa718`) before the on-screen-size check and tint work.
  - **Track advance and expiry of a visible skeleton object (`0x141cab980`, PROVEN).** Called per object from renderer step `0x141d94110` at `0x141d94156`. If `[obj+0x60]` (animation instance) is 0 it only resizes the bone buffer; otherwise it reads the game clock `r9d = [[0x1462BC7D0]+0x4D60]+0x34` (ambient state `+0x34`), walks every node of the track tree `[inst+0x30]`, advances time/weight with the same formula as `0x142399c10` (time `+= (frame - [+0x34]) * [+0x24]`; `f = clamp((frame - [+0x38])/[+0x3c],0,1)`; `weight = ((1-f)*[+0x40] + f*[+0x44]) * [+0x28]`, stored at `[+0x48]`; `[+0x34] = frame`), and then calls `0x142399ab0(inst, frame)` at `0x141cabaa0`. Finally it resizes the bone buffer `0x141ced200` to `[LOD+0xC8] + offset` (bone count per LOD plus the renderer's running matrix offset from `[0x1462BC6B0]+0xC0..0xC8 / 12`).
  - **After a clip ends (`0x142399ab0`, PROVEN).** Iterates the track tree `[inst+0x30]`; for each track node whose **end frame** `[node+0x1c]` is less than the current frame (`cmp [node+0x1c], edx; jae keep` at `0x142399ae8`; the node data pointer is `[rbx+0x20]`) it removes the node from the tree (`0x140070370`/`0x1443d5960`) and returns it through `0x142398670(node)` to the animation manager `[0x1462DA348]` pool. Nodes with `end >= frame` stay. So an ended clip's track disappears; a sub-object with no remaining track has pose weight 0, and `0x142399ea0` copies the object matrix to every bone (rest/rigid pose).
  - The start function sets `[node+0x1c] = 0x7FFFFFFF` (`0x1423985da`), so the end frame must be written by another path (only the start path was decoded here); the advance gate `[+0x18]` is the start frame. `0x142399c10` itself performs no expiry; expiry is `0x142399ab0` from `0x141cab980`.
  - The held-model rule is the counter above (`+0x40`), not a per-model LOD count. Solved by job 13 (2026-12-26).

## Several clips at once on one model (job 25, 2026-12-26, PROVEN in installed Anno 1800 exe)

Read with `anno_research 1800 code/refs/fields/pattern/bytes`; addresses are the installed `Anno1800.exe`.
This also names the two fallback fields left unnamed in E3 (`word [S+0x28]` and `word [S+0x2A]`) and corrects the
old node layout: `+0x08` is the clip data (`[clip+0xA8]` vector of skeleton links), `+0x10` is the skeleton/mapping
object returned by `0x142398730` (vector of `0x20`-byte subobject entries at `+0x10..+0x18`), and `+0x10 != 0`
is the gate in `0x142399c10`.

### Where the running clips of one model are collected

- A model instance owns the pose accumulators at `+0x18..+0x20` (`0x20` bytes each: vector of `0x1c`-byte per-bone
  records plus total weight float at `+0x18`) and a `std::map` at `+0x30` keyed by the track-node pointer
  (`key` at tree node `+0x20`, value word `+0x18`; insertion `0x141ceeaa0`, called from `0x141dbc620` at
  `0x141dbc7be`). Every type-0 clip event adds a node; there is **no per-model current-clip slot and no replacement
  of the old clip by the new one**.
- Type-0 event `0x141dbc620` starts one clip: it resolves `ModelID` through `0x141cbfb90(modelList, 2, ModelID)`,
  picks `AnimationID` from the model's animation vector `[modelConfig+0xB8..+0xC0]`, reads `Scale+0x3C`,
  `LoopCount+0x38` and the clip data, then calls `0x142398460`. Start frame `node+0x18` =
  `S+0x20 + trunc(event_time / S+0x2C)` (`0x141dbc6bf..0x141dbc6e7`). `node+0x34` starts at that start frame.
- Track node (`0x50` bytes, allocated from manager `[0x1462DA348]` free vector `+0x58`, growing blocks; **no
  fixed count cap**): `+0x00` owner/clip handle (not read by update/sampler), `+0x08` clip data, `+0x10` skeleton
  mapping (`0x142398730`), `+0x18` start frame, `+0x1C` end frame (`0x7FFFFFFF` initially, `0x1423985da`),
  `+0x20` loop limit (`0x141dbc620` takes `ANIMATION.LoopCount`; if 0 and sequence `Looped==0` it forces 1 at
  `0x141dbc70d..721`), `+0x24` speed = `S+0x2C / ANIMATION.Scale` (`0x141dbc724`), `+0x28` weight scale =
  `S+0x30`, `+0x2C..+0x33 = 0`, `+0x30` running time (ms), `+0x34` last frame, `+0x38` blend start,
  `+0x3C` blend length, `+0x40` from weight (`1/1024`, `0x3A800000`), `+0x44` to weight (`1.0`), `+0x48` result.
- Blend start `+0x38 = max(start_frame, game_clock_ms)`; blend length `+0x3C = trunc((element+0x18 -
  element.StartTime) * S+0x2C)`; if that is 0 it uses `word [S+0x28]` (`0x141dbc6e8..0x141dbc72d`).
  `element+0x18` is written by SEQUENCE finalize `0x141cc9800`: for each type-0 element in TrackID order it
  sets `element+0x18 = max(previous_same_ModelID_element.EndTime, element.StartTime)` (first one for that
  ModelID: `= element.StartTime`, `0x141cc9b06`). So consecutive overlapping clips blend during the overlap;
  a lone or simultaneous clip whose overlap is 0 uses the sequence-start fallback `word [S+0x28]`.
- Sequence node `S` (created/started by `0x141cc1d50`, reset shape `0x141dbb7f0`): `+0x20` start, `+0x24` end
  (`0x7FFFFFFE`), `+0x28` word fallback blend-in length = caller arg8 clamped to `0xFFFF` (`0x141cc1e83`),
  `+0x2A` word fade-out length on takeover = 0 initially (`0x141cc1e8e`), `+0x2C` sequence speed =
  `SEQUENCE.Speed * object speed factor`, `+0x30` weight scale = caller arg5 (the `0x141cc1370` wrapper passes
  the constant `1.0` from `0x14550d868` at `0x141cc14b8`; object path `0x141cc14f0` passes caller values),
  `+0x34` time, `+0x38` last time, `+0x3C` local time, `+0x40` last clock, `+0x44` loop index.
- Sequence takeover: `0x141cc1370` calls `0x141cc1f00`, which walks active sequence nodes; when the new start
  time (`0x141dbbc90` when its flag byte is set, else raw time) is earlier than an active node's end, it
  truncates `S+0x24 = new_time` and stores the fade-out span in `word [S+0x2A] = min(caller_arg, 0xFFFF)`
  (`0x141cc1f4d..0x141cc1f60`). The old sequence's clips therefore fade over `S+0x2A` while the new
  sequence's clips start with their own blend.
- Event stop `0x141dbc550`: flag `r8b=1` removes immediately; flag 0 for type 0 jumps to `0x141dbc810`.
  `0x141dbc810` schedules the fade-out on the still-existing track node: from weight `+0x40 = +0x48 / +0x28`,
  to weight `+0x44 = 1/1024`, blend start `max(event_end, now)`, blend length `word [S+0x2A]` (zeroed when
  `[model+0x38] > 0` and the event was cut short before its natural end, or when a non-looped sequence ends
  exactly at `SEQUENCE` duration), new end frame `+0x1C = blend_start + blend_length`, and detaches the event
  (`event+0x18 = 0`, `0x141dbc9aa..9d8`). Sequence stop `0x141dbbba0(dl)` stops all events with that flag.
- Per-frame update `0x142399c10(instance, frame)` (called from model update `0x141cac500` at `0x141cac63f`
  with `frame = [[0x1462BC7D0]+0x4D60]+0x34`; overflow update `0x141cab980` uses the same clock):
  1. Zero every subobject accumulator's per-bone records and its weight `+0x18 = 0` (`0x142399c60..0x142399cae`).
  2. For every track node in the `+0x30` map: skip if `+0x10 == 0` (`0x142399ce4`) or `frame < +0x18`
     (`0x142399cee`). Advance `+0x30 += (frame - +0x34) * +0x24`. Compute
     `f = clamp((frame - +0x38) / +0x3C, 0, 1)` (`maxss/minss` with 0 and 1, `0x142399d09..d3d`) and
     `weight = (((1 - f) * +0x40) + (f * +0x44)) * +0x28`, stored at `+0x48` (`0x142399d41..d57`). If
     `weight <= 0`, skip sampling (still store `+0x34 = frame` at `0x142399e0e`).
  3. For each subobject of the clip skeleton (`[clip+0xA8]` vector count): find the **first** entry in the
     mapping vector (`node+0x10 -> +0x10..+0x18`, stride `0x20`) whose dword `+0 == subobject index`; take
     accumulator index at entry `+0x04`. If it is in range, add `weight` to that accumulator's `+0x18` and
     call `0x142398f80(node, accumulator, mappingEntry, subobjectIndex, weight)`. Store `+0x34 = frame`.
- **Maximum / what goes when there are more:** no cap, count limit or eviction on insert in 1800. Every active
  clip node in the model map contributes. A node leaves only when `0x142399ab0` sees `node+0x1C < frame`
  (strict; called from `0x141cab980` at `0x141cabaa1`), then removes it from the map and returns it to the
  manager pool through `0x142398670` (`0x142399ae0..b95`). Old clips end by their event `EndTime` (fade span
  `S+0x2A`, often 0 -> gone next frame) or earlier by sequence takeover (`S+0x24` truncated + fade `S+0x2A`),
  or immediately when a stop call passes flag 1. So "more clips" means all of them are mixed; nothing is
  dropped to make room, and only blend/fade lengths are limited by the store width (16-bit words, clamped
  `0xFFFF`).

### How one joint is mixed (weights are not normalised at the track field)

- Sampler per track record (`0x142398f80`, track records at link `+0x20..+0x28`, stride `0x48`; mapping pairs
  are two `u16`: `word0 = clip track record index`, `word1 = accumulator bone index`, sorted by `word0`,
  `0x142398f80` `0x142399050..0x14239908f`):
  - Local clip time: `duration_ms = link+0x38`, `t = fmod(node+0x30, duration_ms)`; if loop limit `+0x20 != 0`
    and `floor(time/duration) >= limit` then `t = duration_ms` (end clamp, `0x142398fd7..fef`); seconds =
    `t * 0.001` (`0x142398ffb`). If `node+0x30` is already in ms.
  - Key sample `0x142399210`: records stride `0x20`: quaternion at `+0x00..+0x0C` (the sampler negates the
    fourth component of both bracketing keys before the blend, `0x14239932a..36b`), translation at
    `+0x10..+0x18`, key time in seconds at `+0x1C`. Binary search finds `prev` with `time <= t` and `next`
    with `time > t`; ends clamp to first/last key; `alpha = (t-prev.t)/(next.t-prev.t)` or 1 when times equal.
    Translation is linear `(1-alpha)*prev + alpha*next`. Quaternion is shortest-arc **nlerp**:
    dot = q_prev·q_next; if dot < 0 negate q_next; `q = (1-alpha)q_prev + alpha*q_next`; then normalise
    (`0x141420b10` returns the sum, `0x14239939f..44f` normalises; norm <= 0 gives zero).
  - Accumulate into the destination bone record (`0x1c` bytes: `t.xyz +0..+8`, `q.xyzw +0xC..+0x18`):
    `dot = q_sampled · q_acc`; if `dot < 0` negate all four sampled q components (`comiss 0,dot; xorps -0`
    at `0x14239910a..119`). Then `t_acc += weight * t`, `q_acc += weight * q`
    (`0x142399122..1ae`). This sign check is against the **accumulated sum**, so the result order depends on
    map/iteration order, not on clip start order.
- Build `0x142399ea0(instance, out, subobject, objectMatrix)` (for each skeleton bone, stride `0x58`; out
  matrices `0x30` bytes each):
  - If accumulator total weight `+0x18 == 0`: copy the object matrix `objectMatrix` (12 floats) to every bone
    and return false (`0x142399f2f..ff3`).
  - Otherwise per bone: if all four `q_acc` components are 0, set `q = (0,0,0,1)` (`0x14239a0af..0c2`);
    else normalise `q_acc` (norm > 0 -> divide, else zero). Divide translation `t_acc` by total weight
    (`divss 1.0, +0x18` at `0x14239a19c`, multiplied into t at `0x14239a1b9..1e6`). Build the 3x4 rotation
    matrix from `q` and put the averaged translation in its translation column (`0x14239a18c..29c`). Parent
    index from skeleton link `+0x3C`; parent `-1` multiplies local matrix by the object matrix
    (`0x14239a4fc` path), else by `out[parent]` (`0x14239a2a9..` path). Returns true.
- **Consequences:** weights are not made to sum 1 at `+0x48`; normalisation is in the accumulation
  (`t / W`, `q / |q|`). With one clip on a subobject, `W = w`, `t = w*t / w = t`, `q = normalize(w*q) = q`
  (exact pose, independent of w). With two clips, place is the weight-ratio linear average; turning is the
  weight-ratio component sum with shortest-arc sign alignment then renormalised (weighted nlerp per joint,
  not matrix blending and not SLERP). Size is not mixed or animated by these tracks: the sampler produces only
  3-float translation and 4-float quaternion; no scale keys exist in the track record. A bone whose
  subobject has `W > 0` but whose destination index appears in no clip mapping gets `t = 0`, `q = 0` ->
  identity local transform, so its final matrix equals its parent's matrix (root: object matrix). A whole
  subobject with `W == 0` gets the object matrix for all bones.

### Tags and defaults (Anno 1800 .cfg)

| Config / element | Reader / reset | Tag | Field | Default |
|---|---|---|---|---|
| SEQUENCE | reader `0x141cc8330`, reset `0x141cc8210` | `SequenceID` | i32 `+0x18` | 0 |
| SEQUENCE | same | `Looped` | bool `+0x20` | 1 (`0x141cc82f3`) |
| SEQUENCE | same | `Speed` | f32 `+0x24` | 1.0 (`0x141cc82f7`) |
| SEQUENCE | same | `DisableEffects` | bool `+0x28` | 0 |
| SEQUENCE | same | `RestartEffects` | bool `+0x29` | 0 |
| SEQUENCE | same | duration `+0x1C` | computed | max `EndTime` over all elements (`0x141cc9922..9931`) |
| Track / TrackElement | `0x141cc8f30` / `0x141cc93d0`, `Type` picks class | `TrackID`, `TrackElement`, `Type` | — | map/list empty; type 0 = SKN clip |
| TrackElement type 0 | reader `0x141dbb470` (vtable `0x1451fa5e8`) | `StartTime` | i32 `+0x08` | 0 (`r9d=0` passed to Value reader, `0x141dbb48e..491`) |
| TrackElement type 0 | same | `EndTime` | i32 `+0x0C` | 0 |
| TrackElement type 0 | same | `ModelID` | i32 `+0x10` | 0 |
| TrackElement type 0 | same | `AnimationID` | i32 `+0x14` | 0 |
| ANIMATION | reader `0x141c8ba80`, reset `0x141c8ba20` | `FileName` | string `+0x18` | empty |
| ANIMATION | same | `LoopCount` | i32 `+0x38` | 0 (`0x141c8ba56`) |
| ANIMATION | same | `Scale` | f32 `+0x3C` | 1.0 (`0x141c8ba63`) |

Runtime-only (not cfg tags): `S+0x28` fallback blend-in word and `S+0x2A` takeover fade-out word, both
caller arguments clamped to `0xFFFF`; weight scale `S+0x30` from caller arg5 (`0x141cc1370` passes 1.0;
`0x141cc14f0` passes its caller's floats/0xA6=166 for the object sequence path at `0x141cc1604`,
`0x141cc16cf..16d1`). `SEQUENCE` has no blend/weight/priority tag in the shipped format; all clip overlap
timing comes from these StartTime/EndTime plus the finalize rule.

### Shipped example: `cheering_crowd.cfg`, ModelID 6, sequence 0

File `data/dlc06/graphics/quest/quest_storyislands/storyisland_02/cheering_crowd.cfg` (extracted from
installed archives). Sequence 0: `Looped 1`, `Speed 1.0`, `DisableEffects 0`, `RestartEffects 0`.
ModelID 6 has two ANIMATION entries, both `Scale 1.0`, `LoopCount 0`:
- `AnimationID 5` = `data\graphics\units\inhabitants\shared_animations\normal\cheer\m_resident_normal_cheer_03.rdm`
- `AnimationID 4` = `data\graphics\units\inhabitants\shared_animations\normal\cheer\m_resident_normal_cheer_02.rdm`

Two type-0 TrackElements name ModelID 6 (TrackID order):
- Track 7: `AnimationID 5`, `StartTime 0`, `EndTime 2200` -> finalize `element+0x18 = 0` (first for Model 6).
- Track 10: `AnimationID 4`, `StartTime 0`, `EndTime 3000` -> previous ModelID-6 `EndTime = 2200`, so
  `element+0x18 = max(2200, 0) = 2200`.

With object sequence speed 1.0 and `S+0x2C = 1.0`: clip 5 blend length = `(0-0)` -> fallback `S+0x28`;
clip 4 blend length = `(2200-0)*1 = 2200 ms`. Both start at the same start frame `s = S+0x20`, speed
`+0x24 = 1.0/1.0 = 1.0`, weight scale `+0x28 = 1.0`, end frames 2200 and 3000. Weights by hand:

- **Moment 1, frame `s` (sequence-local 0 ms):** both have `f = 0/(blend length) = 0` (clip 5 with any
  positive fallback; if fallback is 0 the `0/0` maxss path still yields `f=0`). `w5 = w4 = (1-0)*(1/1024) +
  0*1 = 1/1024 = 0.0009765625`. Total `W = 2/1024 = 0.001953125`. Normalized share of each = `0.5`;
  translation = `0.5*(t5+t4)`; quaternion = normalise of the sign-aligned `w5*q5 + w4*q4`, i.e. equal-weight
  shortest-arc blend of the two clips at their local 0 ms poses.
- **Moment 2, frame `s + 2300`:** clip 5's event ended at 2200 and its node end frame was 2200; at frame
  2201 `0x142399ab0` removes it (`2200 < 2201`). Clip 4 has `f = clamp(2300/2200,0,1) = 1`, so
  `w4 = (1-1)*(1/1024) + 1*1 = 1.0`, `W = 1.0`, normalized share clip 4 = 1.0 and clip 5 = 0; the joint
  takes clip 4's full pose (`t4`, `q4`).
- Intermediate for any fallback `S+0x28 <= 1650 ms`: at frame `s + 1650`, clip 5 has `w5 = 1.0`, clip 4 has
  `f = 1650/2200 = 0.75`, `w4 = 1/1024 + (1-1/1024)*0.75 = 0.750244140625`, `W = 1.750244140625`;
  normalized shares clip 5 = 0.57134886, clip 4 = 0.42865114; translation = `(1.0*t5 + 0.75024414*t4)/W`,
  quaternion = normalise(sign-aligned `1.0*q5 + 0.75024414*q4`).

## Mixing joint rotations when one clip has no track (job 47, 2026-12-27, installed Anno 1800 exe, PROVEN)

**Built and counted (2026-12-27, `rust/files/src/skeleton.rs`, `Rule::LIVE_1800`; test `joints_that_only_some_clips_turn`):** hardly
anything shipped shows this rule. 343 .cfg are posed live, 536 of their models have several clips, and in 6 of these a joint is
turned by one clip and left alone by another: the wheel `SKN_wheel_01` of `railway_oil_01.cfg` and `railway_oil_02.cfg` (two clips,
`walk01` and `idle01`), `Bip01 R Finger0Nub` of `production_colony02_15_main_01_left.cfg` and `_right.cfg` (model 3) and
`Bip01 L Toe0Nub` of `scooter_unit_transport_animated.cfg` and `scooter_unit_03_animated.cfg` (model 1), the ends of a finger and a
toe. No arm and no head is among them. Not looked at: whether vertices hang on those ends.

Read with `anno_research 1800 code/bytes/short` on `tools\Anno1800.exe`; all addresses and bytes below are the
installed exe. This answers job 47 for the **live** path (`0x142399c10 -> 0x142398f80 -> 0x142399ea0`), which is
the path that contains `0x14239a19c`: selected when bit 26 of the config word `+0x38` is set (`0x141caa3bf..0x141caa3cc`:
`shr eax,1Ah`, `not al`, stores `obj+0x5d` bit 0 = 0); `0x141cac51e F6 41 5D 01` tests bit 0, `0x141cac52b
0F 84 F9 00 00 00 je 0x141cac62a` takes the live branch, which calls `0x142399c10` at `0x141cac63f E8 CC D5 6E 00`
and `0x142399ea0` at `0x141cac701 E8 9A D7 6E 00`. The baked path (default, bit 26 clear) is the matrix sum of
§4.3.1: there an empty per-joint table contributes `ratio * I` (`0x1423994ad..0x142399502`, called from
`0x142398df7 E8 94 06 00 00`, ratio = node weight / W from `0x142398db5 F3 0F 5E F7`, W summed in `0x14239a920`
at `0x14239aa4c F3 0F 58 F0`), so for baked a clip without a track for joint j adds an identity matrix weighted
`w / W`. For the live path the answer is different:

### A clip without a track for a joint adds nothing to the live turn and place sums

- **Clear:** `0x142399c10` zeroes every accumulator bone record (`memset(begin, 0, count*0x1c)`: count
  `0x142399c85 4C 6B C2 1C imul r8,rdx,1Ch`, `xor edx,edx` at `0x142399c89`, call `0x142399c8b E8 D0 EE 03 02`
  to `0x1443d8b60`) and sets the accumulator total weight W at `+0x18` to 0 (`0x142399c90 44 89 64 1F 18
  mov dword ptr [rdi+rbx+18h],r12d`, with `r12d = 0` from `0x142399c32 45 33 E4 xor r12d,r12d`). Every bone
  record therefore starts at `t = (0,0,0)` at +0x00..+0x08 and `q = (0,0,0,0)` at +0x0c..+0x18; no rest/bind
  quaternion is loaded into the accumulator.
- **Raw weights, W counts every mapped clip:** the node weight is computed at `0x142399d3d..0x142399d57`
  (`weight = (((1-f)*[node+0x40] + f*[node+0x44]) * [node+0x28])`, stored at `[node+0x48]`:
  `0x142399d4f F3 0F 59 46 28 mulss xmm0,[rsi+28h]`, `0x142399d57 F3 0F 11 46 48 movss [rsi+48h],xmm0`) and
  used **unnormalised**. For every clip link index `i` in the clip's `clip+0xA8` vector, `0x142399c10` finds the
  first `0x20`-byte mapping entry with `[entry+0] == i` (`0x142399db0 41 39 38 cmp dword ptr [r8],edi`,
  `0x142399db3 74 0E je 0x142399dc3`), takes the accumulator index `[entry+4]` (`0x142399dcb 41 8B 48 04
  mov ecx,dword ptr [r8+4]`) and, if in range, adds the raw weight to that accumulator once:
  `0x142399de9 F3 0F 10 42 18 movss xmm0,[rdx+18h]`,
  `0x142399dee F3 0F 58 46 48 addss xmm0,[rsi+48h]`,
  `0x142399df3 F3 0F 11 42 18 movss [rdx+18h],xmm0`;
  then passes the same raw weight as fifth argument (`0x142399df8 F3 0F 10 46 48`,
  `0x142399dfd F3 0F 11 44 24 20`, `0x142399e03 E8 78 F1 FF FF call 0x142398f80`). This W add is per
  (clip link, mapped mesh sub-object/accumulator) and does **not** inspect the joint pairs: a clip that has no
  track for joint j still adds its weight to that sub-object's W.
- **Track loop:** `0x142398f80(node, acc, entry, clipLinkIndex, weight)` takes the clip link
  `q[q[node+8]+0xA8][arg4]` (`0x142398fbb 4C 8B 88 A8 00 00 00`, `0x142398fc2 4F 8B 2C D1`) and loops over its
  track records `[link+0x20]..[link+0x28]` stride `0x48`: `0x142398ff3 49 8B 5D 20 mov rbx,[r13+20h]`,
  `0x142398ff7 33 FF xor edi,edi`, `0x142398ff9 8B F7 mov esi,edi` (track index 0),
  `0x142399004 49 3B 5D 28 cmp rbx,[r13+28h]`, `0x142399008 0F 84 D8 01 00 00 je return`; advance
  `0x1423991b4 48 83 C3 48 add rbx,48h`, `0x1423991b8 FF C6 inc esi`, `0x1423991ba 49 3B 5D 28`,
  `0x1423991be 0F 85 8C FE FF FF jne 0x142399050`.
- **Mapping pairs:** `entry+0x08..0x10` is a vector of 4-byte pairs `{u16 word0 = track record index, u16 word1
  = joint index}`, built in `0x1423a90e0` by exact name comparison (clip track name against the skeleton-name map
  with `0x14004e920`): word0 = running track record index `r14w` (`0x1423a939c 66 44 89 75 50 mov word
  [rbp+50h],r14w`), word1 = joint index at map node `+0x28` (`0x1423a93a1 0F B7 46 28 movzx eax,word [rsi+28h]`,
  `0x1423a93a5 66 89 45 52 mov word [rbp+52h],ax`), pushed as one dword (`0x1423a93b3 8B 45 50`,
  `0x1423a93b6 89 02`). A clip that has no track for joint j produces no pair with word1 = j.
- **Search miss adds nothing:** for each track index `esi`, `0x142398f80` scans the pairs for word0 == esi:
  `0x142399070 0F B7 08 movzx ecx,word ptr [rax]`, `0x142399073 3B CE cmp ecx,esi`,
  `0x142399075 74 18 je 0x14239908f`, `0x142399077 0F 87 37 01 00 00 ja 0x1423991b4`; a miss or the end of
  the pair list jumps to `0x1423991b4` (next track record, `0x14239908a E9 25 01 00 00 jmp 0x1423991b4`). The
  sampler has **no loop over all joints** and writes no default/identity for a joint missing from the clip.
  Therefore a clip without a track for joint j contributes exactly 0 to both `t_acc` and `q_acc` of j.
- **When a pair is found:** `0x14239908f 0F B7 40 02 movzx eax,word [rax+2]` is the joint index;
  `0x1423990a4 4C 6B F0 1C imul r14,rax,1Ch`, `0x1423990b4 4D 03 34 24 add r14,[r12]` point at the 0x1c-byte
  bone record in the accumulator. It seeds `[rsp+30h]` with `(0,0,0,1)` from `0x14550f350` (bytes
  `00 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3f`; `0x142399098 0F 28 05 B1 62 17 03`,
  `0x1423990ac 0F 11 44 24 30`) and calls the key sampler `0x142399210` at `0x1423990b8 E8 53 01 00 00`; the
  sampler overwrites and normalises the sampled key quaternion into `[rsp+30h]` (`0x1423993e3 44 0F 11 13`,
  `0x1423993f5..0x142399481`). Back in `0x142398f80`, sign alignment against the running accumulated
  quaternion: dot at `0x1423990c3..0x142399106`, then `0x14239910a 44 0F 2F DA comiss xmm11,xmm2` (0 against
  dot), `0x14239910e 76 0C jbe 0x14239911c`; if dot < 0 the four sampled q components are negated by `xorps`
  with the sign bit in `xmm7` (`0x142399110 0F 57 E7`, `0x142399113 0F 57 DF`, `0x142399116 0F 57 EF`,
  `0x142399119 0F 57 F7`; `xmm7 = [0x14550f8c0]` bytes `00 00 00 80`, loaded `0x14239900e`). Then the weight
  `xmm10` (fifth argument, loaded `0x142399026 F3 44 0F 10 94 24 F0 00 00 00`) multiplies t and q
  (`0x14239912e..0x142399138` for t; `0x14239913d` q.x, `0x14239916f` q.y, `0x14239918c` q.z, `0x142399191`
  q.w) and adds into the bone record: `t_acc += w * t` (`0x142399148`, `0x142399158`, `0x142399164`, stores
  `0x14239916a`, `0x142399174`, `0x14239917a`), `q_acc += w * q` (`0x142399153`, `0x142399180` store q.x at
  +0x0c, `0x142399186`, `0x142399196` store q.y at +0x10, `0x14239919c`, `0x1423991a2` store q.z at +0x14,
  `0x1423991a8`, `0x1423991ae` store q.w at +0x18).

### How the live result is normalised: after the sum, not before, and the turn is not divided by W

- **W check:** `0x142399ea0(instance, out, subobj, objectMatrix)` forms the accumulator pointer
  `r12 = instance+0x18 + subobj*0x20` (`0x142399ed5 49 C1 E4 05`, `0x142399edd 4C 03 61 18`), loads
  `W = [r12+0x18]` (`0x142399ef2 F3 41 0F 10 44 24 18 movss xmm0,[r12+18h]`) and tests it against 0
  (`0x142399f1c 41 0F 2E C7 ucomiss xmm0,xmm15`, `0x142399f23 0F 8A D1 00 00 00 jp 0x142399ffa`,
  `0x142399f29 0F 85 CB 00 00 00 jne 0x142399ffa`). If W == 0, every bone gets objectMatrix transposed
  (`0x142399f2f..0x142399ff0`) and the function returns AL=0 (`0x142399ff3 32 C0 xor al,al`); the caller then
  skips `0x14239b0d0` (`0x141cac706 84 C0 test al,al`, `0x141cac708 74 12 je 0x141cac71c`).
- **Turn: unit length after the weighted sum, not /W:** per bone (`rdi = record + 0x14`), `q_acc` is at record
  +0x0c/+0x10/+0x14/+0x18. The code computes its squared length `q.x²+q.y²+q.z²+q.w²` (`0x14239a070..0x14239a0ab`;
  absolute-value mask `0x7fffffff` from `[0x14550f880]` bytes `ff ff ff 7f`, loaded
  `0x14239a002 F3 0F 10 1D 76 58 17 03`) and compares it to zero (`0x14239a0af 41 0F 2E D7 ucomiss xmm2,xmm15`,
  `0x14239a0b3 7A 12 jp 0x14239a0c7`, `0x14239a0b5 75 10 jne 0x14239a0c7`). If all four components are zero:
  `0x14239a0b7 C7 47 04 00 00 80 3F mov dword ptr [rdi+4],3F800000h` writes `q.w = 1.0` (q = (0,0,0,1)),
  `0x14239a0be 45 0F 28 D3 movaps xmm10,xmm11` takes 1.0 (`xmm11 = 1.0` from `[0x14550d868]` bytes
  `00 00 80 3f`, loaded `0x14239a049`), and `0x14239a0c2 E9 C5 00 00 00 jmp 0x14239a18c` goes to the matrix
  build. Otherwise squared length -> sqrt (`0x14239a0f7 F3 0F 51 C2 sqrtss xmm0,xmm2`, fallback
  `0x14239a105 E8 66 12 87 02 call 0x144c0b370`); if norm > 0, `1/norm` is computed at
  `0x14239a116 41 0F 28 CB movaps xmm1,xmm11`, `0x14239a11a F3 0F 5E C8 divss xmm1,xmm0`, and each component is
  multiplied by `1/norm` (`0x14239a11e..0x14239a12a`: `mulss xmm6,xmm1`, `xmm5`, `xmm7`, `xmm8`) and stored back
  (`0x14239a16f 0F 11 77 F8`); if norm <= 0 all four q components are set to 0 (`0x14239a131..0x14239a14c`,
  which gives the identity rotation matrix). **W does not enter this path.** Thus the turn is normalised after
  the weighted sum by `|q_acc|`, not by the weight sum W, and the weights are not made to sum 1 beforehand.
- **Place: divided by W after the sum:** `0x14239a198 41 0F 28 C3 movaps xmm0,xmm11` (1.0),
  `0x14239a19c F3 41 0F 5E 44 24 18 divss xmm0,[r12+18h]` computes `1/W`; `0x14239a1b2 0F 28 C8 movaps xmm1,xmm0`,
  `0x14239a1b9 F3 0F 59 4F EC mulss xmm1,[rdi-14h]` (`t.x/W`), `0x14239a1c3 F3 0F 11 4F EC movss [rdi-14h],xmm1`;
  `0x14239a1ce 0F 28 C8 movaps xmm1,xmm0`,
  `0x14239a1d1 F3 0F 59 47 F4 mulss xmm0,[rdi-0Ch]` (`t.z/W`),
  `0x14239a1d6 F3 0F 59 4F F0 mulss xmm1,[rdi-10h]` (`t.y/W`), stored by
  `0x14239a1db F3 0F 11 47 F4 movss [rdi-0Ch],xmm0` and `0x14239a1ed F3 0F 11 4F F0 movss [rdi-10h],xmm1`.
  The quaternion builds the 3x4 rotation rows at `0x14239a1f2..0x14239a29c`; `0x14239a2a0 83 F8 FF cmp eax,-1`,
  `0x14239a2a3 0F 84 53 02 00 00 je 0x14239a4fc` composes a root with objectMatrix, otherwise the parent branch
  composes with `out[parent]`; output is stored at `0x14239a820`, `0x14239a866`, `0x14239a88e`, AL=1 at
  `0x14239a8f0 B0 01`. The caller then multiplies by the per-joint starting/bind pose matrix through
  `0x14239b0d0` at `0x141cac717 E8 B4 E9 6E 00` (only when AL=1).

### Formula (Anno 1800 live path, one joint j on one accumulator)

- Per active clip i mapped to that sub-object/accumulator: raw weight `w_i = [node_i+0x48]` (from
  `0x142399d3d..0x142399d57`), and if it has a track for j the sampled unit quaternion `q_i` and translation
  `t_i` (`0x142398f80`/`0x142399210`). A clip without a track for j supplies no `q_i` and no `t_i`.
- `W = Σ_i w_i` over **all** active clips mapped to the accumulator (including clips without a track for j);
  `q_acc = Σ_{i with track for j} s_i w_i q_i` with `s_i = -1` if `q_i · q_acc_running < 0` else `+1`
  (`0x14239910a..0x142399119`; for the first tracked clip `q_acc_running = 0`, so dot = 0 and `s = +1`);
  `t_acc = Σ_{i with track for j} w_i t_i`.
- Output when `W > 0`: `q = q_acc / |q_acc|` if `q_acc != 0` (`0x14239a0f7..0x14239a152`), else `(0,0,0,1)`
  (`0x14239a0b7`); `t = t_acc / W` (`0x14239a19c..0x14239a1ed`).
- Units: `w_i` dimensionless (blend of `+0x40`/`+0x44` times `+0x28`); `q` unit quaternion (x,y,z,w) in local
  joint space; `t` local translation in model units (3 floats). **Answer to the question:** a missing track
  contributes **nothing** (not "no turn", not identity weighted by its share, not the rest/bind turn) to both
  q_acc and t_acc. It only increases W, so it dilutes the place towards local translation 0 (`t_i` of the
  missing clip is 0), while it does not dilute the turn at all. If at least one clip tracks j, the turn is the
  normalised weighted sum over only the clips that have the track (with one tracked clip, exactly its `q_i`
  regardless of weight). If no clip tracks j, q_acc = 0 becomes local identity `q = (0,0,0,1)` ("no turn", not
  rest pose) and `t = 0`; the bind/starting pose is applied later by `0x14239b0d0`, not inside the mix. The
  weight sum is not made one beforehand; the only "made one" steps happen after the sums, `t_acc / W` for the
  place and `q_acc / |q_acc|` for the turn (never `q_acc / W`).

### Numerical check: two clips with weights 0.25 and 0.75, one without the track

Clip A has a track for joint j with unit turn 90° about z: `q_A = (0, 0, 0.70710678, 0.70710678)`, and
`t_A = (1, 2, 3)`. Clip B has no track for j, but is mapped to the same sub-object/accumulator. The two shares
sum to 1, so `W = 1.0` (with raw weights the formulas below use `W = w_A + w_B = 1.0`).

1. Clear (`0x142399c8b`, `0x142399c90`): `q_acc = (0,0,0,0)`, `t_acc = (0,0,0)`, `W = 0`.
2. Clip A with `w_A = 0.25`: W += 0.25 at `0x142399dee..0x142399df3`; the pair with word1 = j is found, q_A is
   sampled; dot = q_A · 0 = 0, so no sign flip (`0x14239910a..0x142399119`); weighted add gives
   `q_acc = 0.25 * (0, 0, 0.70710678, 0.70710678) = (0, 0, 0.17677670, 0.17677670)` and
   `t_acc = 0.25 * (1, 2, 3) = (0.25, 0.50, 0.75)`.
3. Clip B with `w_B = 0.75`: W += 0.75 -> `W = 1.0` (`0x142399dee..0x142399df3`); inside `0x142398f80` no pair
   with word1 = j exists, the pair scan misses / ends and jumps to `0x1423991b4` (`0x142399077`, `0x14239908a`);
   `q_acc` and `t_acc` stay unchanged.
4. Build with `0x142399ea0`: `q_acc != 0`; `|q_acc|² = 2 * 0.17677670² = 0.0625`; `|q_acc| = 0.25`;
   `1 / |q_acc| = 4.0`; `q = (0, 0, 0.70710678, 0.70710678) = q_A`, i.e. **90.0000° about z**. Translation:
   `1/W = 1.0` at `0x14239a19c`; `t = (0.25, 0.50, 0.75) / 1.0 = (0.25, 0.50, 0.75) = 0.25 * t_A`.
5. Reversed shares (`w_A = 0.75`, `w_B = 0.25`): `W = 1.0`; `q_acc = (0, 0, 0.5303301, 0.5303301)`,
   `|q_acc| = 0.75`, `q = q_A` (**90.0000°**); `t_acc = (0.75, 1.50, 2.25)`, `t = (0.75, 1.50, 2.25) =
   0.75 * t_A`. In both cases the turn is A's full 90° independent of A's share; only the place scales with A's
   share.
6. Contrast (what the code does not do): if B added identity `(0,0,0,1)` with weight 0.75, then
   `q_acc = (0, 0, 0.17677670, 0.92677670)`, `|q_acc| = 0.9434856`, `q = (0, 0, 0.18736555, 0.98229026)` =
   **21.5982°** about z. If neither clip had a track for j: `q_acc = (0,0,0,0)` -> `0x14239a0b7` sets
   `q = (0,0,0,1)` (**0°**) and `t_acc/W = 0`.

Worked out in single precision by the instructions above: the 0.25 case gives
`q = (0, 0, 0.7071068, 0.7071068)`, `t = (0.2500, 0.5000, 0.7500)`; the reversed case gives
`q = (0, 0, 0.7071068, 0.7071068)`, `t = (0.7500, 1.5000, 2.2500)`, largest difference from the exact
values ~1e-7 (float rounding). No viewer run or picture was used: this is code proof plus arithmetic from the
instructions.

### Viewer status and gaps

- `rust/files/src/skeleton.rs` `mixed()` (lines 150-172, read only) currently gives a layer without the joint's
  track `own.unwrap_or(([0,0,0,1], [0,0,0]))` (line 164), adds `other * share` into `turned` (lines 165-167) and
  always `sum += layer.share` (line 168), then returns `standing(unit(turned), moved / sum)` (line 171). For
  Anno 1800 live mixing this is wrong for the turn: with A = 0.25 (90° about z), B = 0.75 missing, the viewer's
  `turned = 0.25 q_A + 0.75 (0,0,0,1)` normalises to `(0, 0, 0.1873655, 0.9822902)` = **21.60°**, not 90.00°.
  The place already matches: the viewer adds 0 translation for the missing layer and divides by the sum
  including its share, the same as the engine's `t_acc / W` (0.25 t_A in case 2; 0.75 t_A in case 5). The
  remark "CLOSE in 1800 ... it counts for the place ... but not for the turning" is therefore exactly the
  missing turn rule: for Anno 1800's live turn sum, a layer without the track must be skipped in the quaternion
  sum (not add its share as identity); if no layer has the track, the zero sum already yields `(0,0,0,1)`
  through `unit` (`rust/files/src/clip.rs:109-112`), matching `0x14239a0b7`. (Anno 117 is a separate rule and
  was not decoded here; per the project rule it must not be changed by this 1800 finding.)
- **Baked path (`Rule::Baked`, default Anno 1800 path, bit 26 clear):** unchanged by this job; as already stated
  in §4.3.1, the engine adds finished matrices and a joint missing from a clip's table contributes
  `(w/W) * I` (`0x1423994ad..0x142399502`). `skeleton.rs` mixing turns/places is still approximate there.
- Residual UNKNOWNs: (1) creator/contents of the per-joint `LOD+0x98` matrices multiplied by `0x14239b0d0` after
  the live pass (already open in §4.3.1); it does not change the zero contribution of a missing track to the
  accumulator. (2) Behaviour of a track record whose name matches joint j but whose key list is empty
  (`0x142399210` with zero keys) was not decoded; the job's "no track" case has no pair and adds nothing. (3)
  Which shipped CFGs of people and animals select the live path (bit 26 of config word `+0x38` set; §4.3.1
  reports 343 of 7,927 CFGs, 313 with animations, not recounted here). (4) Order dependence of the sign
  alignment when two or more clips that both have the track run is as in §4.3.1; with one tracked clip (the
  check) the result is independent of clip iteration order.
- Not checked: no viewer/application run, no tests, no picture; only installed-exe instructions, their bytes
  and the single-precision arithmetic check above.

## Job 98 (Anno 1800): how a sequence runs through the files mounted on an object (2026-12-28, installed exe raw `code`, PROVEN unless marked)

confirmed 2026-12-28 by `checks`, read again in today's exe: 0x141dbb960 moves a running sequence on: time += (now - last) * speed, both in ms; one that does not loop stops at its length - 0.001 ms and
is marked as over; one that loops counts its rounds as time / length. (a) and (b) were read by `files` too. Ours: the length and the looping of the timeline in `rust/app/src/plays.rs`. Not read again: (c), (d).

### (a) `0x141cc1370` and the FILE children

- **Function `0x141cc1370(node, sequenceId, startSceneTime, speed, flag, phaseId, fadeArg)`** (374 B, called directly from command `0x141c555f0` at `0x141c55694`, rebuild `0x141cc0860` at `0x141cc09a1`, itself `0x141cc1403`, `0x141cc2f40` at `0x141cc30e2/0x141cc320f`, `0x141e56680`/`0x141e56d40`/`0x141e5f470`/`0x141e81a90`): starts the SEQUENCE children matching one id on a config node (a live instance tree node with children vector `+0x18` begin / `+0x20` count and its own active-sequence ring `+0x28`). *What it does:* returns OR of whether any sequence was started; *viewer use:* sequence start/play for mounted files (`rust/app/src/plays.rs`); *finds it again:* prologue `48 89 5C 24 10 48 89 6C 24 18 48 89 74 24 20 48 89 4C 24 08 57 41 54 41 55 41 56 41 57 48 83 EC 50`, `call [rax+8]` compare `eax,1` at `0x141cc13d3..d6`, compare `eax,0Ah` at `0x141cc146e..71`.
- **Step 1 — FILE children are recursed first, with the same id, start time, speed, flag, phaseId and fadeArg:** raw loop `0x141cc13c5..1412` over `q[arg1+0x18] .. q[arg1+0x18] + i[arg1+0x20]*8`: `rbx = q[rdi]`; `rax = q[rbx]`; `vt1(rbx)` (`0x141cc13d3 FF 50 08 call [rax+8]`); `cmp eax,1` (`0x141cc13d6 83 F8 01`); if type **1** and `q[rbx+0x30] != 0` (`0x141cc13db 48 8B 4B 30 mov rcx,[rbx+30h]`, test at `0x141cc13df`), it calls itself with `rcx = q[rbx+0x30]` (`0x141cc1403 E8 68 FF FF FF call 0x141cc1370`) and the same `edx = sequenceId`, `r8 = startSceneTime`, `xmm3 = speed`, stack byte `flag`, dword `phaseId`, dword `fadeArg`, ORing the return into `sil` (`0x141cc1408 40 0A F0 or sil,al`). Type 1 is **FILE** (config-type name table index 1 `"FILE"` at `0x1451ea814`; FILE type getter `0x1400d0b60 b8 01 00 00 00 c3 mov eax,1; ret`). The pointer at FILE instance `+0x30` is the live instance of the mounted file: FILE runtime update `0x141ca0c30` loads `t2 = q[q[arg1+0x10]+0x88]` (config's mounted-file config pointer), `vt1(t2)` gives its type, creates it with `0x141ca0c7f E8 0C 7B 1B 00 call 0x141e58790` (instance factory wrapper) and stores `0x141ca0c84 48 89 43 30 mov [rbx+30h],rax`; when changed it releases the old at `0x141ca0c56 call 0x141e58890`. The mounted instance has the same layout (children `+0x18`/`+0x20`, active ring `+0x28`), so recursion also walks nested FILE children. *What it does:* starting a sequence id on an object starts it in every mounted file that contains that id; *viewer use:* play the same sequence id in each mounted cfg file; *finds it again:* `cmp eax,1` at `0x141cc13d6`, `mov rcx,[rbx+30h]`, `call 0x141cc1370` at `0x141cc1403`, `mov [rbx+30h],rax` at `0x141ca0c84`.
- **Step 2 — takeover / truncation of the node's running sequences (`0x141cc1f00`):** after the FILE recursion, `v8 = (phaseId == -1) ? startSceneTime : i[[q[0x1462bc7d0]+0x4d60]+0x34]` (`0x141cc141c..1435`, `phaseId` is `arg6`; `A+0x34` = scene clock ms, `A+0x40` = scene-clock offset, game time = `A+0x34 + A+0x40`; command computes `startTime - A+0x40` at `0x141c5567b 4C 2B 4A 40 sub r9,[rdx+40h]`), then `0x141cc144e E8 AD 0A 00 00 call 0x141cc1f00(arg1, v8, u8(flag), fadeArg)`. `0x141cc1f00` (139 B) walks the node's active-sequence ring at `q[arg1+0x28]` (self-linked via `+0`/`+8`), and for each active node `N` whose bit 0 of `b[N+0x1c]` is set (`0x141cc1f47 F6 43 1C 01 test byte [rbx+1Ch],1`) and `newTime < i[N+0x24]` (end, `0x141cc1f4d 3B 43 24 cmp eax,[rbx+24h]`): sets `i[N+0x24] = newTime` (`0x141cc1f52 89 43 24`) and `word[N+0x2A] = min(fadeArg, 0xFFFF)` (`0x141cc1f55..1f60`, `cmovae ax,0FFFFh`). If `flag` != 0, `newTime` is first converted per active node by `0x141dbbc90(N, arg2)` (`0x141cc1f3e call 0x141dbbc90`); `0x141dbbc90` (167 B): if `offset > A+0x34` or `offset > 0` return `offset`; else `period = length / max(speed, 1e-6)` (`length = i[q[N+0x10]+0x10 + 0x1c]`, `speed = max(f[N+0x2c], 1e-6)` at `0x14550d424`); `r = fmod(A+0x34 - offset, period)` (`0x144c0afd0`); if not looped (`b[cfg+0x20]==0`) and `r > period`: `r += period`; return `A+0x34 - trunc(r)` (or 0 when equal). *What it does:* cuts every running sequence on that node at the new start time with a fade span; *viewer use:* stop/fade old sequence timelines at the new start; *finds it again:* `test byte [rbx+1Ch],1`, `mov [rbx+24h],eax`, `mov word [rbx+2Ah],ax`, `call 0x141dbbc90`, `fmod` call `0x144c0afd0`.
- **Step 3 — only the last matching SEQUENCE child is started:** raw `0x141cc1453..14e1`: `i = i[arg1+0x20]-1` down to 0 (`0x141cc145a movsxd rbx,eax`, `sub rbx,1`, `jns`); `rdi = q[q[arg1+0x18] + i*8]`; `vt1(rdi)` (`0x141cc146e FF 52 08 call [rdx+8]`); `if (eax != 10) break` (`0x141cc1471 83 F8 0A cmp eax,0Ah`, `jne 0x141cc1486`); `rcx = q[rdi+0x10]` (config pointer); `cmp i[rcx+0x18], sequenceId` (`0x141cc147a 44 39 71 18`); on equal: `0x141cc14dc call 0x141cc1d50(arg1, rdi, startSceneTime, speed, 1.0f, flag, phaseId, fadeArg)` where 1.0f is `0x14550d868` (`0x141cc14b8 F3 0F 10 05 A8 C3 84 03 movss xmm0,[14550d868h]`), ORs result, returns. Type 10 = SEQUENCE (table index 10 `"SEQUENCE"` `0x1451ea890`; config `+0x18` = SequenceID from serializer `0x141cc8330`). If no child matches, the loop ends and returns `sil` (the FILE recursion results) — nothing new starts on this node. *What it does:* starts one active node for the matching SEQUENCE config (last in child order if duplicates); *viewer use:* pick the sequence by id per node; *finds it again:* `cmp eax,0Ah`, `cmp [rcx+18h],r14d`, `movss xmm0,[0x14550d868]`, `call 0x141cc1d50`.
- **`0x141cc1d50` (start one active sequence node):** `0x141cc1dcc call 0x141e5d120` allocates from pool; if `phaseId == -1` (`0x141cc1d8b 41 83 FA FF`) start = `startSceneTime` (`41 8B D6`-style path `v2 = arg3`); if `phaseId != -1` it walks the active ring at `arg1+0x28` to find an existing node whose config `SequenceID` equals `phaseId` (`0x141cc1da7..1db6`: `i[q[q[v5+0x10]+0x10]+0x18] == arg7`): if found it starts at a phase-shifted time (`0x141cc1dde..1e13`: `oldD = i[oldCfg+0x1c]`, `oldT = trunc(f[N+0x3c])`, `phaseMs = oldD==0 ? 0 : (i64(newD)*i64(oldT))/oldD`, `start = A+0x34 - trunc(float(phaseMs)/(speed*f[newCfg+0x24]))`); if `phaseId != -1` and NO matching active node exists, **start = 0** (`0x141cc1dc6 49 8B FE mov rdi,r14` with `r14=0`, `v2=0` at `0x141cc1dc9`); then if `flag != 0` start = `0x141dbbc90(active, start)` (`0x141cc1e35..1e43`). Then sets `b[S+0x1c] = (b & 0xFD) | 1` (`0x141cc1e68 88 43 1C`: bit0 active, bit1 clear), `f[S+0x30] = 1.0f` weight scale (`0x141cc1e72`), `i[S+0x20] = start` (`0x141cc1e77`), `f[S+0x2c] = speed * f[cfg+0x24]` (`f3 0F 59 71 24; f3 0F 11 73 2C` at `0x141cc1e7e`), `w[S+0x28] = min(arg8,0xFFFF)` fallback blend length (`0x141cc1e83`), `i[S+0x24] = 0x7FFFFFFE` end (`0x141cc1e87`), `w[S+0x2A] = 0` fade (`0x141cc1e8e`), `i[S+0x34]=0`, `f[S+0x38]=-1.0f`, `f[S+0x3C]=0`, `i[S+0x40]=-1`, `i[S+0x44]=0` (`0x141cc1e93..1ea9`), event list at +0x48 initialized (`0x141cc1ead call 0x141e041b0`), then inserts S into the ring `arg1+0x28`. *What it does:* creates the active sequence node S with start, speed, blend and fade fields; *viewer use:* start of a sequence timeline; *finds it again:* `call 0x141e5d120`, `mov [rbx+24h],7FFFFFFEh`, `mov [rbx+20h],edi`, `movss [rbx+2Ch],xmm6`, `mov rdi,r14` after `cmp r10d,-1`.
- **A FILE child without that sequence id (answer in one line):** the recursion still reaches it and runs `0x141cc1f00` on the mounted file node with the new start time: every sequence of that file that is still running is cut at the new start time (its end `N+0x24` set to the new time, fade span `N+0x2A = min(fadeArg,0xFFFF)`) and then stops with that fade; no new sequence starts in that file. If it has no running sequence, nothing changes there. It does not keep its own past the new start and does not take id 0. (PROVEN from the recursion + `0x141cc1f00` above; `fadeArg` shipped values 166 or `0xFFFFFFFF`→`0xFFFF` from `0x141c59440` callers.)

### (b) Sequence length, `Looped` 1, and the clock per mounted file (PROVEN; independent subagent, key bytes re-read raw)

- **Length of a sequence = largest `EndTime` over all TrackElements of all Tracks (ms).** `0x141cc9800(config)` finalize (1171 B): initializes `i[config+0x1C] = 0` (`0x141cc9837 33 F6 xor esi,esi`, `0x141cc9839 89 73 1C mov [rbx+1Ch],esi`), loops every TrackElement pointer of every Track (`[node+0x28]..[node+0x30]`), and for each does `ecx = i[element+0x0C]` (EndTime); `if i[config+0x1C] < ecx then i[config+0x1C] = ecx` — raw `0x141cc9922 41 8B 4E 0C`, `0x141cc992b 0F 43 4F 1C cmovae ecx,[rdi+1Ch]`, `0x141cc9931 89 4F 1C` = `max(old, EndTime)`. Same finalize builds `config+0x40` map keyed by `StartTime` (`mov [rax+20h],edi; mov [rax+28h],r14`) and sets each type-0 element `+0x18 = max(StartTime, previous EndTime of same ModelID)` (first for ModelID = StartTime, `0x141cc9b09 8B 46 08 89 46 18`). *What it does:* computes the sequence duration and clip overlap starts; *viewer use:* sequence length and blend; *finds it again:* byte block `41 8B 4E 0C 48 8B 7D 40 39 4F 1C 0F 43 4F 1C 89 4F 1C`.
- **Tags and reset:** serializer `0x141cc8330` reads `SequenceID → +0x18` (`0x141cc8365`), `Looped → +0x20` (`0x141cc837b`), `Speed → +0x24` (`0x141cc838e`), `DisableEffects → +0x28` (`0x141cc83a4`), `RestartEffects → +0x29` (`0x141cc83ba`), then Tracks (`0x141cc8f30`); it never writes `+0x1C` (duration only from finalize). Reset `0x141cc8210` sets `+0x18=0` and `+0x1C=0` (`0x141cc82e7 48 89 75 18 mov qword [rbp+18h],rsi`), `+0x20 = 1` (`0x141cc82f3 C6 45 20 01`), `+0x24 = 1.0f` (`0x141cc82f7 C7 45 24 00 00 80 3F`), `+0x28/+0x29 = 0` (`0x141cc82eb 66 89 75 28`). **Old line 96 "length +0x1c (ms, float)" is WRONG:** it is i32/u32 ms, converted `cvtsi2ss` where used.
- **Tick of one active sequence node `0x141dbb960(S, arg2, arg3)`** (563 B, sole direct caller `0x141cbf5d0` at `0x141cbf621`): reads `C = i[A+0x34]` (`0x141dbb9b4 8B 71 34`, A = `q[q[0x1462bc7d0]+0x4d60]`). Guards: null config/seq → return 0; `C <u i[S+0x20]` (start) → return 1 (`8B 4F 20 3B F1 0F 82`); `C <s i[S+0x40]` (last clock) → return 1 (`8B 47 40 3B F0 0F 8C`). First tick (`last == -1`, `83 F8 FF 75 23`): `last = start`, optional `0x141dbcb70(S)` when runtime config byte `+0x48 & 4`, and if `RestartEffects` (`b[cfg+0x29] != 0`) clears runtime field `i[[[S+0x10]+8]+0x40] = 0`.
  - **Time increment formula:** `Δt = float(C) - float(S.last)` (ms); `delta = Δt * f[S+0x2C]` (`f[S+0x2C] = speed_caller * SEQUENCE.Speed`); `time_new = f[S+0x34] + delta`; store `f[S+0x34]` (`0x141dbba2e F3 0F 11 5F 34`).
  - **Finished bit (bit1 of `b[S+0x1C]`):** `bit1 = old_bit1 OR (time_new >= float(D))` where `D = u32[cfg+0x1C]`; store `(b & 0xFD) | (bit1 ? 2 : 0)` (`0x141dbba3b..52`).
  - **`Looped == 0`:** clamp `f[S+0x34] = min(time_new, float(D) - 0.001f)` (`0x14550d460` = 0.001; `F3 0F 5C 05 ... F3 0F 5D D8`); local `f[S+0x3C] = 0`; loop index unchanged, no restart. **[Job 191, WRONG, 2026-12-29: `0x141dbba8c` computes fmodf and `0x141dbba94/9f` store loopIdx/local for both Looped values; Looped=0 normal gives loopIdx=0 and local=S.time clamped at D-0.001; only D<=0 writes 0 (`0x141dbbaa6`); see "Job 191".]**
  - **`Looped != 0`:** if `D > 0`: `loopIdx = trunc(f[S+0x34] / float(D))` (single-precision div then `cvttss2si`; raw `F3 0F 5E FE ... F3 0F 2C C7`); `local = fmodf(f[S+0x34], float(D))` (`call 0x144b9bb0c`); `restarted = loopIdx >u old i[S+0x44]` (`3B 5F 44 ... 0F 97 C0`); store `i[S+0x44] = loopIdx`, `f[S+0x3C] = local`. If `D == 0`: local = 0, restarted = false. **At the end of a loop with `Looped != 0` nothing stops:** time keeps growing, `local` wraps modulo `D`, loop index increments, and when `restarted` and `RestartEffects != 0` runtime field `[[[S+0x10]+8]+0x40] = 0` (`0x141dbbabc 41 C7 46 40 00 00 00 00`). The node ends only when `C >= i[S+0x24]` (`0x7FFFFFFE` default or truncated by takeover) in the stop path: `0x141dbbba0(S,0)` stops all events, then `0x141dbcda0(S)` removes/recycles the node, bit0 cleared and bit1 set (`flags = (flags & 0xFE) | 2`).
  - Side call: if `delta > 0`, `0x141dbce60(S, arg2)` (`0x141dbbacf`, model placement/bone-update); event windows: if `C <u end` and (`loopIdx == 0` or `Looped != 0`) and (`delta != 0` or first tick): `0x141dbbd40(S)` adds loop-adjusted event entries then `0x141dbc1d0(S, arg3)` dispatches (`0x141dbbaf5`/`0x141dbbb00`); otherwise only `0x141dbc1d0(S, arg3)` runs (end stopping); snapshot `f[S+0x38] = f[S+0x34]`, `i[S+0x40] = C`, `flags &= 0xF3`.
- **Only one ticker over all mounted files: `0x141cbf5d0(node, arg2, arg3)`** (409 B, called from object update `0x141ca6010` at `0x141ca60f5`): clears `b[node+0x48]` bit1; loops the node's ring `node+0x28`: `0x141dbb960(S, arg2, arg3)` (`0x141cbf621`); if `b[S+0x1c] & 1 == 0` unlinks S from the ring and calls `0x141dbb8f0(S)` to reset/return it to pool (`0x141cbf62a..664`); otherwise if `S.start < C` and config `DisableEffects` (`b[cfg+0x28]`) sets `b[node+0x48] |= 2` (`0x141cbf6d9`); adds frame delta `i[node+0x40] += i[A+0x3c]` when parent bit1 clear; then loops children `node+0x18..+0x20`, for child type 1 (FILE, `0x141cbf72c FF 50 08 83 F8 01 75 27`) with `[child+0x30] != 0`, recurses `0x141cbf5d0(child+0x30, arg2, arg3)` (`0x141cbf740..746`). *What it does:* ticks every active sequence of the object and of every mounted file node each frame; *viewer use:* tick each file's active ring separately; *finds it again:* `e8 3A C3 0F 00` at `0x141cbf621`, `F6 43 1C 01 0F 85`, `FF 50 08 83 F8 01 75 27`.
- **Per file or per object: per mounted file.** Every node (root object node and every FILE child's live instance at `child+0x30`, nested too) owns its own active ring `+0x28`; `0x141cc1d50` links each started sequence into that node's ring; `0x141cbf5d0` ticks each ring separately; each active node S (0x70-byte pool block) carries its own `+0x20` start, `+0x2C` speed, `+0x34` time, `+0x38` previous time, `+0x3C` local time, `+0x40` last clock, `+0x44` loop index and `+0x48` event list. Starting id X on the object starts one active node per mounted file that has a SEQUENCE child X; each loops with its own length and loop index. A file without X gets running sequences cut at the same start time (fade) and starts nothing (see (a)).
- **Old lines checked:** `ANNO1800-ANIMATION-MAP.md` line 96 "length +0x1c (ms, float)" WRONG (i32/u32 ms); line 97 "start +0x20 = game clock ms (+0x34); when it replaces the same sequence..." WRONG generally (`+0x28` is per node/file instance; start = arg3 = command's `startTime - A+0x40`; phase match only when phaseId != -1; if no matching active node start = 0; flag != 0 snaps via `0x141dbbc90`); line 101 tick incomplete (first tick last == -1 sets last = start; skips C < last signed; C < start unsigned); line 102 imprecise (`fmodf`, trunc loop index, restart when new loop > old, `0x141dbbd40` adds entries not clear/rebuild); lines 150-152 incomplete (FILE recursion first, `0x141cc1f00` truncation, reverse scan starts last matching type-10 child, no fallback id 0).

### (c) Event loop and element types 1, 2, 3 (Anno 1800 sequence player; raw `code` verified)

- **Layer model:** each mounted file / config layer `Z = q[q[S+0x10]+8]` owns `+0x18/+0x20` child vector, `+0x28` active-sequence ring, `+0x40` i32 **effect clock** (ms), `+0x48` flags byte (bit0 in use, bit1 DisableEffects active this frame, bit2 effects/sounds initialised). Sequence config `C = q[q[S+0x10]+0x10]`: `+0x18` SequenceID, `+0x1C` duration D, `+0x20` Looped, `+0x24` Speed, `+0x28` DisableEffects, `+0x29` RestartEffects, `+0x30` track map, `+0x40` finalize map StartTime→element, `+0x50` type-3 element set. Active node S (0x70-byte pool block, `0x141e5d120` allocates; `+0x10` = SEQUENCE runtime child, `+0x18` = its SequenceID, `+0x20` start, `+0x24` end, `+0x28` blend word, `+0x2A` fade word, `+0x2C` speed, `+0x30` weight, `+0x34` time, `+0x38` prev time, `+0x3C` local time, `+0x40` last clock, `+0x44` loop index, `+0x48` event list head, `+0x50` event count, `+0x58..+0x60` sound source records stride 0x18).
- **Event loop `0x141dbc1d0(S, ctx)`** (452 B, called from tick `0x141dbb960` at `0x141dbbb00`/`0x141dbbb4b`): walks 56-byte event list at `S+0x48` (record `0x141e04210`: `+0x10` startAbs, `+0x14` endAbs, `+0x18` flags: bit0 started/active, bit1 persistent, bit2 particle paused, bit3 initial wrap tail; `+0x20` element, `+0x28` clip track ptr, `+0x30` particle state ptr). If `float(E.endAbs) > S.time`: if flags bit0 set → call `0x141dbc3a0(S, E+0x10, ctx)` every tick; else dispatch by element type `vt1()`: **0** → `0x141dbc620` clip start (sets flags |= 1 `0x141dbc2ff`), **1** → particle start branch (flags |= 1), **2** → `0x141dbc3a0` and flags |= 1, **3** → nothing (`0x141dbc24d 0F 85 B0 00 00 00 jne 0x141dbc303`; never sets flags, never reaches `0x141dbc3a0`). Else (end): if bit1 persistent skip; if bit0 set call `0x141dbc550(S, E+0x10, 0)` (`0x141dbc361`); unlink/free. *What it does:* dispatches starts, active updates and ends of type events; *viewer:* sequence event scheduler; *finds it again:* `F6 43 18 01` at `0x141dbc229`, `call 0x141dbc3a0` at `0x141dbc25d`, flags store `83 4B 18 01` at `0x141dbc2ff`.
  - **Old text checked (WRONG): `ANNO1800-ANIMATION-SELECTION.md` L119-121 says "type-3 to `sub_141dbc3a0`"; corrected above: type 3 does nothing in the event loop at start; only type 2 is routed to `0x141dbc3a0` (`0x141dbc25d`), type 1 has its own branch (`0x141dbc26b`), type 0 `0x141dbc620`.** Old L101-104 of this file: event loop compares only EndTime (start enforced by builder inserting event); `0x141dbbd40` does not clear/rebuild but appends new-loop events; Looped=0 does not stop the node at length (clamps time to D−0.001, bit1 set, end stays 0x7FFFFFFE; events EndTime==D never end until stop/takeover).
- **Event builder `0x141dbbd40(S)`** (754 B, called by tick at `0x141dbbaf5`): if D==0 return; `P = S.prevTime`, `τP = fmodf(P, D)`, `prevLoop = trunc(P/D)`. No loop wrap (`prevLoop >= k = S.loopIndex`): scan StartTime-sorted map `cfg+0x40` from `lower_bound(trunc(local))` **[Job 191, WRONG lookup key, 2026-12-29: no-wrap key is `trunc(τP)` (`0x141dbbee2`), not trunc(local); scan checks S.local>=StartTime (`0x141dbbf2d`), StartTime+D·k>=τP (`0x141dbbf59`), S.time>=Start+D·k (`0x141dbbf64`); wrap tail from lower_bound(trunc(max(local,τP))) flags=8 (`0x141dbbe49`); see "Job 191".]**, entries with `StartTime + D·k >= τP` and `S.time >= Start+ D·k` → probe `0x141dbc040(S, {startAbs, endAbs, flags=0, element})`; if 1 append via `0x141e04210`. Loop wrap (`prevLoop < k`): first scan tail from `trunc(max(local, τP))` for zero-duration one-shots (`startAbs == endAbs`) with initial flags=8; then normal scan from lower_bound(-1) up to `key <= local` for new-loop start events. *What it does:* appends events for current/new loop; *viewer:* event windows per loop; *finds it again:* `call 0x144b9bb0c` at `0x141dbbd9b` (fmodf), constant −1 `0x14550e1b0`, calls `0x141dbc040` at `0x141dbbe5c`/`0x141dbbf91`.
- **Event probe `0x141dbc040(S, probe)`:** type 0 clip: resolves ModelID/AnimationID; if `ANIMATION.LoopCount==0 && element.StartTime==0` and (`k==0 && S.time < endAbs || S.prevTime == -1.0f`) → persistent: `flags|=2`, `endAbs=0x7FFFFFFE`, return 1; else return `S.time < endAbs`. Type 1 particle: lookup particle type 5 by ParticleID; if missing or `q[particle+0x10]+0x88 == 0` return 1; if `.rdp` Looped byte `[q[q[particle+0x10]+0x88]+0xC] != 0` → persistent path; **[Job 191, confirmed 2026-12-29 but incomplete: persistent only if `(loopIdx==0 && S.time<endAbs) || S.prevTime==-1.0f` (`0x141dbc17f..1a6`, exact float -1.0f at `0x14550e1b0`), setting flags|=2 and endAbs=0x7FFFFFFE (`0x141dbc1b2..b6`); see "Job 191".]** else `S.time < endAbs`. Type 2: return 1. Type 3: if `element.Looped +0x14 != 0` return 1; else calls `0x141dbca00(S, element)` immediately (posts one-shot during builder scan) and returns its result. *What it does:* filters/starts type-specific event copies; *finds it again:* `call 0x141dbca00` at `0x141dbc09e`, persistent store `83 4B 08 02 … C7 43 04 FE FF FF 7F` at `0x141dbc1b2..b6`.
- **Type 1 particle (ParticleID `element+0x10`) on/off:** ON at StartTime (`0x141dbc26b..2e5`): `particle = 0x141cbfb90(Z, 5, ParticleID)`; if `byte[particle+0x40] == 0`: call `0x141cb48b0(particle, max(0, trunc(S.local) − element.StartTime), S.speed)` at `0x141dbc2bd` — sets `f[particle+0x4c] = 1.0/speed` and if `.rdp` not Looped back-dates `i[particle+0x48] = now − offset`; if `S.speed > 0` and count<255: `inc count` at `particle+0x40` (`0x141dbc2d8..da FE C0 88 41 08`), notify state vt1 (`0x141dbc2e0 FF 50 08`); if speed<=0 set `E.flags |= 4`. OFF at EndTime/stop (`0x141dbc550` type 1): if state non-null and count!=0: `dec count` (`0x141dbc57a FE C8 88 41 08`, notify `0x141dbc582 FF 50 08`); particle runtime reads count `byte[particle node+0x40]` to hide/expire (`0x141cb593b cmp byte [rcx+40h],0`). **[Job 191, clarified 2026-12-29: count=0 clears visible but node still updates/submits while node+0xd8 or node+0x54 nonzero (`0x141cb593b..5960`); non-looped hidden by `elapsed >u limit` (`0x141cb59be..c0` -> `0x141cb5cdc`), then `0x141cb49d0` clears timer/returns 0; see "Job 191".]** Pause/resume when sequence speed changes (`0x141cc1810` sets S speed, node flag bit2): active dispatch `0x141dbc3a0` type1 (`0x141dbc40a test byte [rdi+1Ch],4`; `0x141dbc439 FE CA dec`; `0x141dbc480 FE C2 inc`): speed==0 & !paused → decrement count, flags|=4; speed>0 & paused → increment count, flags&=~4. *What it does:* switches a particle system on at StartTime and off at EndTime by a reference count; *viewer:* particles gating; *finds it again:* `0x141cb48b0` call at `0x141dbc2bd`, `FE C0 88 41 08`, `F6 47 1C 04`, `FE CA`, `FE C2`.
- **Type 2 condition (`element+0x10`)** raised/dropped: `0x141dbc3a0` case 2 (`0x141dbc3ef..409`): `rax = element; ecx = i[rax+0x10] Condition; 0x141dbc3f8 09 0E or dword [rsi], ecx` with `rsi = ctx = Z+0xac` (layer state `+0x34` = object condition mask). Raised when event starts and re-ORed every active tick; **never cleared by the sequence**: at end/stop `0x141dbc550` type 2 returns `0x141dbc5a2 B0 01` without clearing; bit stays until an external mask write (e.g. object command `0x50` handler `0x141c5fce0`). Condition 0 no-op; values used directly (e.g. 32/64/128/256). *Viewer:* set condition bit on start, keep after end; *finds it again:* `09 0E` at `0x141dbc3f8`, `B0 01` at `0x141dbc5a2`.
- **Type 3 (GUID `+0x10`, Looped `+0x14`, ModelID `+0x18`, SkeletonID `+0x1c`, BoneID `+0x20`) = Wwise-audio event at a model/bone, not a visual attached object.** Interface `I = q[[0x1462d7748]+0xe8]` vtable `0x145111888` slots 0..7: slot1 `0x140c49190` type0 add source; slot2 `0x140c49240` type1 remove source; slot3 `0x140c492f0` type2 post GUID; slot5 `0x140c494e0` type4 stop source; slot6 `0x140c49590` type5 position. **Attach/build once `0x141dbcb70(S)`** (called at object activation `0x141cc1b00` at `0x141cc1b23` and on first tick if `b[Z+0x48]&4` at `0x141dbb9ea..f4`): if `q[S+0x58] != q[S+0x60]` return; grows 24-byte records for `cfg+0x50` set, dedup key `{ModelID, SkeletonID, BoneID}`, resolves model `0x141cbfb90(Z,2,ModelID)`, registers via slot1 (`0x141dbcd0e 41 FF D1`), posts Looped type-3 via `0x141dbca00` (`0x141dbcd1d`). **Post/locate `0x141dbca00(S,E)`**: find record `0x141dbd0c0`; if non-looped and `int(S.local) − E.StartTime > 100` drop (`0x141dbca4d..52`); find MAIN config node by walking parent chain from Z (`vt1()!=11`), position `(d[v+0x78], i[v+0x80])`; slot6 force position (`0x141dbcb0e 41 FF D2`), slot3 post GUID (`0x141dbcb44 41 FF D2`). **Per-tick position `0x141dbce60(S, ctx)`** (called at `0x141dbbacf` when `Δ > 0`): per record resolve bone pose `0x141cac750(model, SkeletonID, BoneID, &out, 1)` (`0x141dbcf23`), else model pose `0x141caef40` (`0x141dbd024`), else context point; slot6 (`0x141dbd05c`). **Stop/remove:** sequence stop `0x141dbbba0(S,flag)` calls `0x141dbc550` per event then slot5 stop per record (`0x141dbbc5d`) and clears event list; node reset/removal `0x141dbcda0(S)` calls slot2 remove per record (`0x141dbce2d`) and empties `S+0x58..+0x60` (`0x141dbce48`). Looped type-3 posted once (guarded by `S+0x58 != S+0x60`), loops inside audio engine; non-looped one-shot (typ. StartTime==EndTime) re-posted per loop by builder probe `0x141dbc040` if within 100 ms. *What it does:* plays an Audio asset at a bone; *viewer:* sound/event record or skip; *finds it again:* calls `0x141dbcb70`, `0x141dbca00`, `0x141dbce60`, `0x141dbcda0`; interface vtable `0x145111888`; global clock `[0x1462bc740]+8 +0x40`.
  - **Old text checked: `ANNO1800-ANIMATION-SELECTION.md` L193 "type-3 events are Wwise-audio" confirmed; its ModelID/SkeletonID/BoneID fields are real and read (`0x141dbcb70` builds 24-byte sound records, `0x141dbce60` positions them) — not an unused inference; L147 confirmed: stop handler returns at `0x141dbc5a2`, type-2 condition bits never cleared by the sequence.**
- **Shipped fireworks example (in-memory read of `data27.rda`):** `firework_platform_01.cfg` (asset 10293) mounts FILE `anno_fireworks.cfg` + `firework_platform_01_no_effects.cfg`; own SEQUENCE 0 Looped 1 no tracks ⇒ D=0. `anno_fireworks.cfg` SEQUENCE 0: Looped 1, Speed 1, Disable/RestartEffects 0; 17 type-1 windows (ParticleID 0..16, Start 2057..19491, End 11123..24111), 5 type-2 windows (Condition 0 @0..24111; 64 @5620..8794; 128 @10824..15648; 256 @19976..22325; 32 @4587..8794), 5 type-3 one-shots (GUID 201779/201781 = Audio `wwe_sfx_jp_firework_big`/`wwe_sfx_jp_firework_launch`, Looped 0, Start==End 4985/8691/10942/17560/20560, ModelID/SkeletonID/BoneID e.g. 77/1/6592, 77/257/6592, 77/0/6592); D = max EndTime = 24111 ms. Each mounted FILE layer loops independently (24.111 s fireworks; flag files their own).

### (d) `RestartEffects` and `DisableEffects` (Anno 1800; raw `code` verified)

- **`RestartEffects` (`cfg+0x29`):** exactly two reads in node tick `0x141dbb960`: (1) first tick (`S.lastClock == -1`): if nonzero → `i[Z+0x40] = 0` (`0x141dbb9fd..9ff 41 C7 46 40 00 00 00 00`); (2) after local/loop update: if nonzero AND `Looped != 0` AND loop index increased (`k' > k`) → `i[Z+0x40] = 0` (`0x141dbbaad..abc 41 C7 46 40 00 00 00 00`). **Effect: resets the layer's 32-bit effects clock `Z+0x40` to 0 at sequence start and at every new loop.** **[Job 191, confirmed 2026-12-29: `0x141dbb9ff/abc`; no particle timer/restart touched; see "Job 191".]** Nothing else is restarted by the sequence player (particles, clips, conditions, type-3 records untouched). *Viewer:* reset layer effect clock; *finds it again:* `44 38 65 29` at `0x141dbb9f9`, `80 7D 29 00` at `0x141dbbaad`, stores `41 C7 46 40 00 00 00 00`.
- **`DisableEffects` (`cfg+0x28`):** one runtime read only in `0x141cbf5d0` at `0x141cbf6d3` (`80 79 28 00 cmp byte [rcx+28h],0`), after a node stays alive and only if `S.start < now`: sets layer flag `b[Z+0x48] |= 2` (`0x141cbf6d9 80 4E 48 02`), cleared each call entry (`0x141cbf5dc 80 61 48 FD`). Post-loop: if bit1 set skip adding frame delta to `Z+0x40`; else `Z+0x40 += i[A+0x3c]` (`0x141cbf6ea F6 46 48 02`, `0x141cbf70d 8B 41 3C`, `0x141cbf710 01 46 40`). So it **freezes the layer's effect clock `Z+0x40`** while any started active node has it set (per layer). The clock/flag reaches the shader as `EffectsEnabled = ~((b[Z+0x48]>>1)) & 1` at `0x141caade8..df3` in `0x141caa610` (day glow multiplies by it; `0x141caa610` also reads `byte[Z+0x40] != 0` as arg4 to `0x141c9b1e0`). It does **not** stop particles, conditions or type-3 sound records; the `b[Z+0x48] & 4` test at `0x141dbb9ea` that calls `0x141dbcb70` is bit2 (`4`) “effects initialised”, set by `0x141cc1b00` (`0x141cc1b37 80 4F 48 04`), cleared by `0x141cc1b90` (`0x141cc1bc7 80 67 48 FB`), not DisableEffects. *What it does:* pauses the layer effect clock and clears shader EffectsEnabled; *viewer:* day glow gate/config layer clock; *finds it again:* `80 79 28 00 74 04 80 4E 48 02` at `0x141cbf6d3..d9`, `8B 41 3C`/`01 46 40` at `0x141cbf70d..710`, `shr/shr/not/and` at `0x141caade8..df3`.
  - **Old text checked: `docs/shared/fixes/rendering-and-materials.md` L152-156 confirmed 2026-12-28 (one read `0x141cbf6d3`, freezes `Z+0x40`, EffectsEnabled bit16; no particle suppression); added distinction: bit 4 (`0x141dbb9ea`) is separate “effects initialised” flag `0x141cc1b00`, not DisableEffects.**
- **Node speed/weight change helpers:** `0x141cc1810` sets node speed = arg3 × cfg.Speed and node flag bit2 (`0x141cc1852/1857`), recursing FILE layers; `0x141cc18d0` sets weight `+0x30` and flag bit3 (`0x141cc18ff/1903`). `0x141cc1a60` reports finished (bit1 of node flags) for a SequenceID on layer and mounted FILE children (`0x141cc1a87 F6 40 1C 02`); called from property getter `0x141cc7c70`.

## Job 106 (Anno 1800): which sequence a production building plays in which state (2026-12-28, installed `Anno1800.exe` raw `short`/`code` verified + subagent 106A, own checks 21:09-21:14)

confirmed 2026-12-28 by `checks`, read again in today's exe: 'working' is +0x1F4 above 0 (0x140d57058 to 0x140d57066); the chooser
0x140d57080 with its three numbers (+0xF7C at work, +0xEA4 else, +0xF84 for a shipyard with progress), `PauseMeshSequence` and
`UpdateMeshSequence`; the modules 0x14108b430 (one that works by itself is left out, one with its own feedback chooses itself, another
takes the owner's number). NOT read again: the start 0x140d57260, the path of the work area, and all of (b).
confirmed 2026-12-28 by `files`, read again in today's exe: the question whether it works (0x140d56f70 to 0x140d5706e, +0x1F4 above 0), the pick (0x140d57080: the pause 0x140d570d2, the type 0x140d5716f, the places 0x140d57191 and 0x140d57196, `UpdateMeshSequence` 0x140d571ab, the shipyard 0x140d571be to 0x140d571e7) and the table (0x141069d5d). Used in `rust/files/src/states_1800.rs` (`States::read`) and `rust/app/src/plays.rs`: which animation a building is shown with, and "at work" or "at rest" behind its name in the Animation box. NOT read again: how the pick is applied (0x140d57260), the `.fc` part, the production fields of (b) and the modules of (c).

**Short answer.** A production building has no per-state sequence table of its own: its mesh sequence is driven by the
`FeedbackController` (`0x14B`) from one boolean **"working" = `f[Factory7+0x1F4] > 0`**. Working plays `work01` **3000**;
everything else (idle, waiting for input, output full, no workers, paused, finished cycle waiting to start) gives
`idle01` **1000**; a Shipyard with progress has one extra id `work03` **3002**. The `.fc` feedback track plays
`FeedbackSequenceIDs[type]` with type Work `1` when working, else the asset's `DefaultFeedbackSequence` (usually Default
`0`). Overrides (Riot, Cheer, LowProductivity, …) come from incidents/quests, not from production. `PauseMeshSequence`
keeps the current sequence and only freezes it (speed 1.0 working / 0.0 not working).

### (a) The function that picks the sequence, and the table

- **Driver `0x140d56f70` (265 B) — "Is it working?".** *What it does:* gates host object `q[ctrl+8]`, track
  `q[ctrl+0x30]`, `b[host+0x58]&1`, override `i[ctrl+0x28] == -2`; resolves the working property through `0x140c0fe70`
  (tries component ids `0x301` Factory7, `0x315` Powerplant, `0x124` Monument, `0x306` HeatProvider, `0x2FD` BuffFactory,
  with work-area fallback `0x140c1dce0`/`0x140885340`/`0x14088a570`), sets `i[ctrl+0x18] = -1` and calls
  **`0x140d57080(ctrl, working)`** with `working = f[prop+0x1F4] > 0` (`0x140d5704e C7 47 18 FF FF FF FF`;
  `0x140d57058 F3 0F 10 88 F4 01 00 00 movss xmm1,[rax+1F4h]`; `0x140d57063 0F 2F C8 comiss`; `0x140d57066 0F 97 C2 seta dl`;
  `0x140d5706e` jumps to `0x140d57080`). Called from `0x140d55c10`, `0x140d569a0` (10 building ticks), `0x140d52cc0`,
  `0x14088c330`, `0x140c16d20`. *Viewer:* not used (today `rust/app/src/plays.rs` `Names::preferred` picks its own
  `["work01","idle01"]`, labelled INFERRED). *Finds again:* bytes `C7 47 18 FF FF FF FF` + `F3 0F 10 88 F4 01 00 00`
  + `0F 2F C8 0F 97 C2` in one function.
- **State chooser `0x140d57080(ctrl, working)` (469 B).** *What it does:* picks the planned feedback type and mesh
  SequenceID and queues the change. Raw verified at `0x140d570d2..0x140d57237`; *viewer:* this rule replaces
  `Names::preferred`; *finds again:* bytes `B9 A4 0E 00 00` / `BA 7C 0F 00 00` / `0F 45 CA` / `8B 2C 11` / `80 78 1B 00`,
  calls `0x141c59670`, `0x141069650`, `0x140d567f0`, `0x14108b430`; constants `0xEA4`, `0xF7C`, `0xF84`, `0x4E4`,
  `0x14550d868` (1.0f). Steps:
  1. Asset settings = `0x14200ed90(host.asset)` (FeedbackController data `+0x12 PauseMeshSequence`, `+0x13
     UpdateMeshSequence`, `+0x10 DefaultFeedbackSequence`, `+0x1B StopOldSequenceWhenStartingNewOne`).
  2. **`PauseMeshSequence` (`+0x12`) != 0** (`0x140d570d2 80 78 12 00`): Mesh component `338` (`0x152`) must exist and
     `i[Mesh+0x10] != -1`; calls `0x141c59670([0x1462d6d58], u16(player), i[Mesh+0x10], i[q[Mesh+0x18]], working ? 1.0 :
     0.0)` (`0x140d57165`). **No sequence change, only its speed: 1.0 working, 0.0 not working.**
  3. **Planned `FeedbackSequenceType`** = `working ? 1 : w[assetFC+0x10]` (`0x140d5716f..17f`).
  4. **Mesh SequenceID** (`UpdateMeshSequence` `+0x13`, default 1): if 0 keep `i[ctrl+0x24]`; else `ecx = working ?
     0xF7C : 0xEA4` (`0x140d57191 B9 A4 0E 00 00`, `0x140d57196 BA 7C 0F 00 00`, `0x140d5719E 0F 45 CA cmovne`), then
     `seqId = i[[0x1462da328] + ecx]` (GlobalConfig object, asset 2001270 GlobalBalancing). **Shipyard exception**
     (`host.vt3(0x128)`): if exists, not working, `q[Shipyard+0x28] != 0`, and
     `(f[q[q[Shipyard+0x20]]+0x18] - f[q[q[Shipyard+0x20]]+0x14]) / f[q[q[Shipyard+0x20]]+0x18] > 0` →
     `seqId = i[[0x1462da328] + 0xF84]` (`0x140d571e7 8B AA 84 0F 00 00`).
  5. If `w[ctrl+0x2c] == plannedType && i[ctrl+0x24] == seqId && b[ctrl+0x39] != 0` do nothing; else lock thread byte
     `+0x1570`, set `b[+0x39] = 1`, `i[+0x20] = 0x140d57620()` (random delay `0..20`, `((rng word * 21) >> 32)`),
     `w[+0x2c] = plannedType`, `i[+0x24] = seqId` (`0x140d571ed..237`). *Note:* the random delay is 0..20 holder ticks;
     the holder tick `0x140ccd830` decrements `+0x20` and calls apply `0x140d57260` when `<= 0` (`0x140ccd8b6..8c2`);
     tick period UNKNOWN (100 ms INFERRED from the game's 100 ms tick, not a game value).
- **Apply `0x140d57260(ctrl)` (955 B, only caller `0x140ccd830` at `0x140ccd8c2`; raw `short` verified `0x140d57260..57637`).** *What it does:* applies the planned state when the
  countdown reaches 0; only caller `0x140ccd830`. Steps (raw `short` verified):
  - If override `i[+0x28] != -2`: stores `i[+0x28] = i16(w[+0x2c])` and returns without visible change (`0x140d572ac..bf`).
  - `stopOld = b[assetFC+0x1B]` (`0x140d572e9 80 78 1B 00`); if `i[+0x24] != 0` and Mesh: `0x141069650(Mesh, i[+0x24],
    1.0)` (`0x140d57319`) sets Mesh `IdleSequenceID` and, if `CurrentSequenceID` was the old idle, switches current to it
    (`0x1410696c0` → `0x141069150(player, id, now+100, 0, speed)`); looped start uses `now + 100 - rand(0, duration)` in
    `0x141069cf0`, job 20. `now+100` = session clock `q[[thread+0x88]+0x1580]+0x508 + 0x64`.
  - Feedback track: `0x140d567f0(ctrl, plannedType, stopOld)` (`0x140d57329`). If `stopOld` reset track via
    `0x14f66e120` (`0x140d56837`); **`seq = i[[0x1462da328] + 0x4E4 + plannedType*4]`** (`0x140d56867`); time =
    `q[session+0x508] + 0x64` if session clock else 0 (`0x140d56850..5d`); `0x140d56890(ctrl, seq, time)` starts it on
    the `.fc` track (`track.vt+0x80`), stores `i[+0x18] = seq`, `i[+0x10] = time` (validated: ids 0..7 bitmask `0x91` or
    in the track's `ValidSequenceIDs`).
  - Modules and work-area objects: see (c).
- **Work-area path / rail / channel object `WorkAreaPath` (`0x183`, render-object id at `+0x50`) — second sequence
  rule:** `0x140d52710(prop, arg2, arg3)` (132 B) recomputes `f[+0x1F4] = 0x140d4e790(...)` and on a change
  (threshold `1e-6` at `0x14550d424`) calls `arg1.vt45(arg1, v2, |t1 - f1|)` = slot 45 `+0x168` = `0x140d52c10`
  (`0x140d5277e`), where `v2 = 1` iff the sign of `> 0` flipped. `0x140d52c10` → `0x140d52cc0` (566 B): finds the work
  area's `WorkAreaPath` (`0x14200cb90`, work-area lookup, component `387`); if found, `i[+0x50] != -1`, `b[+0xa4] == 0`
  (RuinState): if `f[Factory7+0x1F4] <= 0` (`comiss 0,xmm6; cmovae` at `0x140d52db6..b9`) choose `[0x1462da328]+0xEA4`
  (idle01 1000) else `+0xF7C` (work01 3000) (`0x140d52da9..c3`), and start it on object index `i[WorkAreaPath+0x50]`:
  `0x141c59440([0x1462d6d58], u16(playerId), i[+0x50], seqId, now+100, 1.0f, -1, 0xA6)` (`0x140d52e40`). *Viewer:* not
  used. *Finds again:* `B9 7C 0F 00 00`, `B8 A4 0E 00 00`, `0F 57 C0`, `0F 2F C6`, `0F 43 C8`,
  `mov rax,[1462DA328h]`, call `0x141c59440`.

**State -> SequenceID table (all numbers from the exe/GlobalBalancing asset 2001270):**

| state / condition | what is played | number and source |
|---|---|---|
| working: `f[Factory7+0x1F4] > 0` | mesh seq **work01**; `.fc` type **Work (1)** | **3000** = `i[[0x1462da328]+0xF7C]`; `SequenceIDs work01 3000` asset 2001270 GlobalBalancing (`about work01` confirmed 2026-12-28), SequenceType dataset Id 55 `work01` |
| not working (any reason below) | mesh seq **idle01**; `.fc` asset `DefaultFeedbackSequence` (default 0 Default, 19 assets Work) | **1000** = `i[[0x1462da328]+0xEA4]`; `SequenceIDs idle01 1000`, SequenceType Id 1 |
| Shipyard (0x128) present, not working, `[+0x28]!=0`, progress `(f[+0x18]-f[+0x14])/f[+0x18] > 0` | **work03** | **3002** = `i[[0x1462da328]+0xF84]`; `SequenceIDs work03 3002` (`about work03` confirmed), SequenceType Id 57 |
| `PauseMeshSequence` (`+0x12`) nonzero | keep current Mesh seq id `Mesh+0x10`; speed `working ? 1.0 : 0.0` | `0x141c59670`; tag `PauseMeshSequence` |
| `UpdateMeshSequence` (`+0x13`) = 0 | keep previous `ctrl+0x24` | tag, default 1; 4 assets set 0 |
| `.fc` feedback loops | `FeedbackSequenceIDs[type]` | `i[[0x1462da328]+0x4E4+type*4]`; properties.xml defaults Work 1, LowProductivity 2, Cheer 3, Boosted 4, Riot 5, RiotSpecial01 6, RiotSpecial02 7, RiotSpecial03 8 (Default entry 0 stays 0; names table `0x145123a00`) |

Note: global `0x1462da328` is the GlobalConfig runtime struct; its `+0xEA0` table is indexed by SequenceType enum
(`i[GC+0xEA0+id*4]` at `0x141069d74`); `+0x4E4` is FeedbackSequenceIDs (index 0..8). Assets: asset 2001270
GlobalBalancing, properties.xml lines 3553 and 3697, templates.xml GlobalConfig, datasets.xml DataSet 282 SequenceType.

### (b) The production states, their fields and switches (runtime `Factory7`, property id `0x301`)

Runtime object = component **Factory7** (property id `0x301`, name string `0x14511f8e8`, vtables `0x145122638`/
`0x1451180d8`; ctor/init `0x140d47490`; asset data = **FactoryBase** component reader `0x14220e360`: `CycleTime`→`+0x40`,
`IsMainFactory`, `FactoryInputs`, `FactoryOutputs`, `BaseProductivity`, `ProductivityTimeMultiplier`, `ProductivityPoints`,
`OutputAmountFactor`, `WarehouseTransporterAsset`, `MissingConnectionInfolayer`; defaults properties.xml: CycleTime 30,
BaseProductivity 100, ProductivityTimeMultiplier 5, ProductivityPoints 30, OutputAmountFactor 100). Offsets below are
Factory7 instance fields (all PROVEN, raw `short` at `0x140d475..`):

- `+0x130` u8 **InProgress** (save tag `InProgress`, default 0, `0x140d475c2`).
- `+0x134` f32 **RemainingTime** ms (tag `RemainingTime`, default 0, `0x140d475c9`).
- `+0x13C` f32 Productivity save block (tag `Productivity`, `0x140d4e8c0`), default 0.
- `+0x1F4` f32 **CurrentProductivity** (tag `CurrentProductivity`), init `-1.0f` (`0x140d47677`), written only by
  `0x140d52710` (`0x140d52756`) and `0x140d48fd0` case 1 (`0x140d49024` from `0x140d4e790`). **This is the value the
  sequence picker tests `> 0`.**
- `+0x1F8` i64 **cycle time ms** (`0x140d50ad0` at `0x140d50b62`): `int(float(i[CycleTime]+0x40) * 1000)`, else
  `0x7FFFFFFFFFFFFFFF` if asset absent. Debug text `0x140d48170` prints `Production State:` → `Idle` when `+0x130==0`,
  else `floor((q[+0x1F8]-f[+0x134])/q[+0x1F8]*100)%`.
- `+0x148..+0x150` vector of 8-byte **inputs** `{productId, amount}` (copied from FactoryBase inputs by `0x140d50cd0`);
  `+0x168` i32 **output product**, `+0x16C` i32 **output amount** (`0x140d50e00` from FactoryBase outputs).
- `+0x200` u8 **paused/blocked**; `+0x201` u8 (bit probe of Pausable flags); `+0x203` u8 `(Pausable+0x10 >> 10) & 1`;
  writer `0x140d49560`. `+0x202` u8 **waiting for inputs / incident-blocked**; written each tick `0x140d49a10`
  (`0x140d49ac4`=1, `0x140d49acd`=0). `+0x204` i32 workforce/condition id (`0x140d50280`); `+0x208` u8 **working
  conditions satisfied** (writer `0x140d50280`: `0x140d50338/373/3f0/407`).
- `+0x218` has Monument(0x124), `+0x219` has Powerplant(0x315), `+0x21A` = `0x140c208e0(host)`, `+0x21B` has
  HeatProvider(0x306), `+0x21C` has BuffFactory(0x2FD), `+0x21D` has prop 762, `+0x21E` asset bool
  (`0x142029c90+0x14`), `+0x21F` per-terrain-type flag from table `[0x1462da320]+0x11bb+type` — all set in
  `0x140d50ad0` (`0x140d50bc2..0x140d50cbc`).
- Factors `+0x1D0..+0x1F0` computed each tick by `0x140d523b0` (called at `0x140d49ad7`): base `+0x1EC =
  float(0x14220e270(FactoryBase))/100` (`0x140d50ba2`), `+0x1D4` island factor `0x140d50550`, `+0x1D8` component 768
  bonus, `+0x1DC` `0x140d4b620`, `+0x1E0` main-module bonus `float(min(i[+0x50], 0x14108e6d0(prop291))) * f[asset+0xa4]/
  limit/100` (`0x140d52506`), `+0x1E4` condition factor from comp 772 (`1` if null; `0` if `i[+0x20]>i[+0x1c]`; `-1` if
  `host+0x58&1 == 0`; else `f[+0x18]`), `+0x1E8` = `0x1410632c0(comp 779)` × asset factor `0x14202b790` (default 1), and
  **`f[+0x1F0] = max(0, ((f[+0x1D4] + f[+0x1EC] + f[+0x1D0]) + f[+0x1D8] + f[+0x1E0]) * f[+0x1DC] * f[+0x1E4])`**
  (`0x140d5267b`).
- **Productivity formula `0x140d4e790(arg1, arg2, arg3)` (297 B)** (raw `short` confirmed; called from `0x140d52710`,
  `0x140d48fd0` case 1, `0x141b2b470`):
  ```
  if b[+0x21F] != 0: return 1.0                       // 0x140d4e7a0
  s = ([[0x1462d5b88]+0x28]+0x93 byte) if 0x1462d5b88 not 0/8 else 0 **[Job 163, confirmed 2026-12-29: `+0x93` = `CGameSetup.CreativeMode` (string `0x1452cbe88`), same object as `+0x94` `GameSeed`.]**
  v1 = s
  if (b[+0x130] == 0 && arg2 == 0): return 0.0        // not InProgress (tick passes arg2=0)
  if (b[+0x200] != 0 && arg2 == 0): return 0.0        // paused
  if b[+0x208] == 0: return 0.0                       // workforce/conditions missing
  p = f[+0x1F0] * f[+0x1E8]                           // 0x140d4e818
  if s == 0:
      if b[+0x203] == 0 and host.vt3(773) != 0:       // 0x140d4e820..6e
          p *= (f[0x14202a790(asset)+0x14] or 1.0)
  if q[+0x228] != 0:                                  // incident/production effect
      r4 = 0x14022e6e0(q[+0x228]); if r4 != 0 or u8(r4)==b[+0x130]: p *= float(r4)
  if q[+0x230] != 0: p *= f[q[+0x230]+4]
  return p
  ```
  Range: `p >= 0` (`+0x1F0` clamped to `max(0, ·)` before returning; `+0x1E8`, `+0x1DC`, `+0x1E4` can drive it to 0);
  all factors are unitless productivity factors, `1.0` = 100 %.
- **Tick `0x140d49a10` (646 B; called from `0x140ccd750`, `0x140d152c0`, `0x1410aa9e0`).** *What it does:* Factory7
  per-tick production update (`0x140d49a26` host gate `host+0x58 & 1`, skip if `0x140c1d550(host)==8`). Steps:
  1. **Input check → `+0x202`**: loops inputs `+0x148..+0x150`; per entry queries
     `(LogisticNode(0x30A)+0x18).vt11(&home_8, productId, 48)`; if `home_8 < amount` → `+0x202 = 1`
     (`0x140d49ac4`); also `+0x202 = 1` if `q[+0x228]` and `0x14022e6d0(q[+0x228]) > 0`; else 0 (`0x140d49acd`).
  2. `0x140d523b0(arg1)` recomputes factors `+0x1D0..+0x1F0`.
  3. `0x140d52710(arg1, 0)` recomputes `+0x1F4` via `0x140d4e790`; if changed (or sign flipped) calls `vt45` →
     `0x140d52c10` → rail sequence update (see (a)).
  4. **Cycle countdown**: if `+0x130 != 0` and `|f[+0x1F4]| >= 1e-6` (`0x140d49b13`, constant `9.99999997e-07` at
     `0x14550d424`): `t3 = f[+0x1F4] * 100` (ms per tick; constant 100 at `0x14550dde8`); `f[+0x134] -= t3`
     (`0x140d49b2c`); if `f[+0x134] <= 0` → call `arg1.vt44(arg1, ...)` (`0x140d49b3c`) = slot 44 `+0x160` =
     **`0x140d527a0` (OnProductionFinish)**.
  5. `0x140d4c5d0` (TryStartDelivery), `arg1.vt42` (slot 42 `+0x150` = `0x140d54560`), pending-rate list `+0x110..+0x118`
     update, `0x140d4e2c0` if `+0x202`, `vt47` (`0x140d4e500`), `0x140d533d0` (transport scheduling: goods/min =
     `60000 / f[+0x1F8] * i[output amount] * f[+0x1F0]` at `0x140d5347d`/`0x140d53591`, constant 60000 at
     `0x14550dfc4`), `vt48` (`0x140d505c0`), `0x140d54560`, `0x14022db60`/`0x140d55110` for `+0x228`/`+0x230`.
- **Start of cycle `0x140d521e0` (454 B, vtable slot 43 `+0x158`)**: calls `vt19` for each scheduled job in
  `+0x148..+0x150`, then **`b[+0x130] = 1`** (`0x140d52377`) and **`f[+0x134] = float(q[+0x1F8])`** (`0x140d5238a`).
  Called directly from `0x141091620` (Monument phase check `i[+0x238] < i[asset+0x18]`) and via `vt43` from
  **`0x140d52130` (TryStartNextCycle, slot 42 `+0x150`)**: returns if `+0x130 != 0`; if (`+0x202 != 0` and session byte
  `+0x93 == 0`) return; if `+0x200 != 0` return; if `+0x21A != 0` return; if `i[+0x168] != 0` (output product):
  `r1 = 0x140d4c2c0(arg1,...)`; if `r1 != 0 && session byte +0x93 == 0` return (output full); else `vt43` starts.
  `0x140d4c2c0` (217 B): with `+0x168==0` returns 0; queries output storage via `(LogisticNode+0x18).vt15(..., i[+0x168],
  47)` (or through `vt8` sub-object when asset component `+0x8c != 0`) and returns `value <= 0` (no room / full). Else (no
  output id): requires one of `+0x218/+0x219/+0x21B/+0x21C`, then checks `0x140d4c2c0` and session byte, then starts.
- **Finish of cycle `0x140d527a0` (1133 B, slot 44 `+0x160`)**: clears `b[+0x130] = 0` (`0x140d527c2`), builds event list
  from `i[+0x168]/i[+0x16c]`, calls `vt42` (`0x140d52130`), `0x140d51070`/`0x140d53ba0`, incident sync (`+0x228`), then
  `host.vt3(772)` flag `+0x24=1` if `i[+0x20]==0`.
- **Remaining writers:** `0x140d49560` (350 B; called from `0x140d48cb0`, `0x140d48fd0` cases 2/4/5/7, `0x140d49160`,
  `0x14108fdf0`): reads Pausable `0x15B` (`347`) and session byte `+0x93`, writes `+0x200/+0x201/+0x203`
  (`0x140d49602/60c/631/63f`); normal session (`+0x93==0`): `+0x200 = 1` unless `+0x21E != 0` or
  `0x1410a6870(Pausable) != 0`; `+0x203 = (i[Pausable+0x10] >> 10) & 1`; special session (`+0x93 != 0`): `+0x200` =
  bit-test of a 2-dword list against `Pausable+0x10`, `+0x203 = 0`, `+0x201` = another bit-test. `0x140d50280` (404 B):
  writes `+0x204` (asset property `0x14202a390` `i[+0x10]`, default 0) and `+0x208` = 1 if `+0x218..+0x21C` or `+0x93 != 0`
  or `+0x204 == 0` or `0x140b0eec0(playerArea, +0x204) != 0` or an UpgradeList `0x34E` (`846`) entry has `i[+0x14] ==
  +0x204`, else 0. `0x140d48cb0(arg1, arg2)` reset/rebuild (arg2==0 clears `+0x130/+0x134/+0x13C` at `0x140d48cce..dbb`,
  then `0x140d50ad0`, `0x140d50280`, `0x140d50cd0`, `0x140d50e00`, `0x140d50e70`, `0x140d49560`, `+0x209=1`);
  `0x140d48fd0(arg1, op, ...)` slot 2 dispatch ops 1..8 (1 recompute productivity; 2/4/5 full rebuild; 7 `0x140d49560`).

**The states in plain terms:**

1. **Working** — `InProgress` (`+0x130`)=1, not paused (`+0x200`=0), conditions ok (`+0x208`=1) and `max(0, f[+0x1F0] *
   f[+0x1E8] * …) > 0` → `+0x1F4 > 0` → `work01` 3000; feedback type Work 1. Time progresses `RemainingTime -=
   100 * CurrentProductivity` ms per tick.
2. **Idle / not in a cycle** — `+0x130 == 0` → `0x140d4e790` returns 0 → `idle01` 1000.
3. **Waiting for input** — `+0x202 = 1` (input stock query type 48 < required amount, or `q[+0x228]` incident factor > 0):
   blocks start (`0x140d52130`); once a cycle ended the building stays `idle01`. Mid-cycle it does not zero `+0x1F4`
   (`0x140d4e790` never reads `+0x202`).
4. **Output full** — `0x140d4c2c0` true (output storage room/query type 47 <= 0): blocks start; building stays `idle01`.
5. **No workers / working conditions missing** — `+0x208 == 0` (from `0x140d50280`): `0x140d4e790` returns 0 → `idle01`.
6. **Paused** — `+0x200 != 0` (from Pausable `0x15B` via `0x140d49560`): productivity 0 → `idle01`; start blocked.
7. **Special/non-worker types** — `+0x218..+0x21C` (Monument, Powerplant, `0x140c208e0`, HeatProvider, BuffFactory) skip
   workforce/delivery gates; `+0x21F != 0` forces productivity 1.0 (`0x140d4e790` first test; table
   `[0x1462da320]+0x11bb+type`).
8. **Override / event states** — `FeedbackController +0x28 != -2` (set by `IIncident::AddBuilding` `0x140aba110`,
   scripted state machine `0x140de6d50` → LowProductivity 2, quest action `0x141543cd0`/`0x14154ba60`, item socket
   `0x1402edd00`, console `0x141600d90`; cleared by `0x140d56920`): `0x140d57260` only records the planned type and does
   not switch the visible sequence; `.fc` track plays NonDefault types only when set as override or by incident.
9. **Shipyard progress** — `Shipyard` property `0x128` present, not working, `[+0x28]!=0`, progress fraction > 0 →
   `work03` 3002.
10. **`PauseMeshSequence`** — sequence unchanged, speed 1.0 working / 0.0 stopped (`0x141c59670`).

**UNKNOWN (b):** semantics of session byte `[q[0x1462d5b88]+0x28]+0x93` (uses proven: bypasses pause/input/output/worker **[Job 163, confirmed 2026-12-29: the byte is `CGameSetup.CreativeMode` at `CGameSetup` (`[q[0x1462d5b88]-8]+0x30`) +0x93; addressed at `0x140d5deaf`.]**
gates and picks the `+0x200` test branch); exact names of numeric properties 762 (0x2FA), `0x14202a390` (workforce?),
773 (0x305), 768, 779, 772, 778, 846 (UpgradeList); exact semantics of LogisticNode `vt15(...,47)` / `vt13` (full when
value <= 0 INFERRED); holder tick period for the random 0..20 delay (100 ms INFERRED); meaning/writer of `+0x210` retry
timer (300000 ms set in `0x140d546f0`, decremented in `0x140d54560` calling `0x140d54780`).

### (c) What a module (a field, a pump) plays with its owner (own piece of job 106; raw `short` at 21:12-21:14)

The owner's FeedbackController apply `0x140d57260` propagates the owner's new sequence/working state to two sets of
child objects: **modules** (`ModuleOwner`, property `0x123` = 291) and **work-area objects** (fields and the objects
standing in the work area). All three rules are proven in the installed exe:

1. **Modules of `ModuleOwner` (0x123): `0x14108b430(owner, seqId, plannedType, slot)` (424 B).** Called from apply at
   `0x140d57362` (flag `b[ctrl+0x3a] != 0`: loop slots `v7 = 1..15`, `0x140d57350..36c`) or `0x140d57380` (one call with
   `slot = 0xffffffff` = all slots). *What it does:* walks the owner's module vector `q[owner+0x10]..q[owner+0x18]`,
   resolves each module object with `0x14088a570(area, modulePtr, 33)` (`0x14108b50a`), reads the module asset
   `0x14200b790(moduleObj+0x18)` (`0x14108b51f`): if `slot != 0xffff` the module's asset word `+0x14` must equal `slot`
   (`0x14108b533`). Then:
   - **Skip if it has its own working property** `0x140c0fe70(moduleObj) != 0` (`0x14108b538..540`). Such a module (one
     of the working-component ids tested by `0x140c0fe70`) chooses its own state through `0x140d56f70`; the owner does
     not overwrite it.
   - **Skip if it has no Mesh** `component 338` (`0x14108b550..559`).
   - **Has its own FeedbackController `331`** (`0x14108b56d`): recurse **`0x140d57080(childCtrl, plannedType == 1)`**
     (`0x14108b584`), i.e. the module's controller runs the same working/idle chooser with `working = (owner's planned
     type == 1)`: the module's own `DefaultFeedbackSequence`, `PauseMeshSequence`, `UpdateMeshSequence`,
     `StopOldSequenceWhenStartingNewOne` and its own `.fc` track are used, with the owner's working flag.
   - **Has no FeedbackController**: `0x14108b599 0x141069650(childMesh, ownerSeqId, 1.0)` — the module's own Mesh gets
     the **owner's Mesh SequenceID** (`i[ctrl+0x24]`: `3000 work01`, `1000 idle01` or `3002 work03`), i.e. a module
     without its own controller plays exactly the owner's sequence (and `0x141069650` sets the module Mesh's
     `IdleSequenceID` and switches its current sequence if it was the old idle).
   *Meaning for a field/pump:* a module with a Mesh only mirrors the owner's `work01`/`idle01`; a module with its own
   FeedbackController (and no working property of its own) runs its own feedback logic on the owner's working flag; a
   module that is itself a working component (has its own Factory7/…, e.g. an independent producer like a pump-line
   working property) is left to its own driver. *Viewer:* not used (no module play in `rust/files` or `rust/app` today).
   *Finds again:* `0x14108b430` called at `0x140d57362`/`0x140d57380`; bytes around `0x14108b584` (`E8 ...` call
   `0x140d57080`) and `0x14108b599` (`E8 ...` call `0x141069650`); `0x14200b790` asset read at `0x14108b51f`.
2. **Work-area objects (fields etc.) in the apply `0x140d57385..0x140d57595`.** *What it does:* after modules, `0x140d57260`
   gets `0x140231d10()` → `0x140232620()`, `0x14026b970(r6, &home_10, q[q[owner]+0x28])`, object list through
   `0x140c21ee0(q[thread+0x558], home_10)` (`0x140d57385..3f8`); for each placed object `0x14088a570(r7, q[v+0x1c], 1)`
   (`0x140d5742d`) it checks the owner association (instance id compare `0x140d5748c`), resolves its work-area path
   `0x14200cb90` (`0x140d5749b`) and matches `s_78`. For each matching object:
   - if it has Mesh `338` and owner seqId `i[ctrl+0x24] != 0`: **`0x141069650(objMesh, ownerSeqId, 1.0)`**
     (`0x140d574f8`) — the field object plays the owner's Mesh sequence (`work01`/`idle01`/`work03`);
   - if it has FeedbackController `331`: lock thread `+0x1570`, **`0x140d56890(objCtrl, i[[0x1462da328] + plannedType*4 +
     0x4e4], time)`** (`0x140d57564`) — the field's controller plays **`FeedbackSequenceIDs[plannedType]`** (type 1 = 1
     Work when owner works, or the owner's planned type such as 2/3/… overrides) at session time `q[session+0x508]+
     0x64` or 0. *Viewer:* not used. *Finds again:* calls at `0x140d574f8` (`0x141069650`) and `0x140d57564`
     (`0x140d56890` with global `0x1462da328` + `0x4e4`).
3. **`WorkAreaPath` object (mine rail / channel, property `0x183`):** the separate `0x140d52710`/`0x140d52cc0` path in (a)
   drives the object at index `i[WorkAreaPath+0x50]` directly from `f[Factory7+0x1F4] > 0` (idle01 1000 / work01 3000) via
   `0x141c59440`, independent of the ModuleOwner list. *Viewer:* not used. *Finds again:* as in (a) "Work-area path".
4. **No second work-area loop was found in 1800's apply** (the 117 apply `0x143726370` has a second loop `0x1437265a4..`
   in its own exe, job 107; do not carry it into 1800). The 1800 propagation is the two paths above plus `0x14108b430`.

**Summary for the viewer builder:** on a production building, take `working = f[Factory7+0x1F4] > 0`; play
`work01` 3000 / `idle01` 1000 (shipyard `work03` 3002 when progress > 0); a Mesh-only module shows the same sequence
number as the owner; a module with its own FeedbackController runs the chooser (same working flag); a module with its own
working property is independent; fields in the work area get the same owner sequence number through `0x141069650` and
`FeedbackSequenceIDs[type]` on their controllers. *Not checked:* no game frame was observed; `rust/app/src/plays.rs`
still plays `work01` then `idle01` unconditionally today (viewer change not done by DeepSeek).

## Job 115 (Anno 1800, 2026-12-28, installed exe raw `short`/`code`/`bytes`/`about` + shipped cfg census): what turns the hands of a clock on a building — PROVEN

**Short answer.** Anno 1800 shows the **PC's local wall-clock time** (Windows timezone and DST included) on building
clocks. The hands are ordinary separate `MODEL` meshes (no skeleton, no SEQUENCE/keyframes): each hand is its own
`MODEL` inside the building's `.cfg` with a `<Transformer>` holding an `ORIENTATION_TRANSFORM` (static Position/
Rotation/Scale) and an `ANIMATION_TRANSFORM` whose `<Alignment>` is **4 (hour hand, hour+minute), 5 (minute hand) or
6 (second hand)** (`<Rotation.x/y/z>` all 0). The per-frame model-node update `0x141caa610` → `0x141c9b1e0` runs each
transformer's vtable slot 26; for `ANIMATION_TRANSFORM` that is `0x141c8c110`, which calls alignment `0x141c8ce80`;
its jump table `0x141c8d824` routes Alignment 4/5/6 to `0x141c8d3bd`/`0x141c8d546`/`0x141c8d650`. Each clock branch
calls `0x1443f3c94` (`_time64`: `GetSystemTimeAsFileTime` → Unix seconds UTC) and `0x1443f3d04` (`_localtime64_s`:
PC local `struct tm` with timezone/DST), builds `a `(hour+minute: `(h*30 + m*0.5)°`, with `h>12 → h-12`; minute:
`m*6°`; second: `s*6°`) and right-multiplies the local **+Z** rotation `q_new = q_old ⊗ (0, 0, sin(−a/2), cos(a/2))`
(rotation by `−a` about local +Z = clockwise seen from local +Z). Time is re-read on every evaluation (nothing cached;
integer seconds; second hand steps once per second); shipped clock hands have Rotation 0 so the rotation step
`0x141c8c220` is skipped. **Data:** 48 `.cfg` use value 4 (83 times), 47 use value 5 (81), 2 use value 6 (2); total 50
distinct clock `.cfg` (38 have both 4 and 5, etc.). **Viewer today:** `rust/files/src/turning.rs::aligned` already
implements alignment 4/5/6 with `about_z(angle) = unit(multiplied(own, [0, 0, -sin(angle/2), cos(angle/2)]))` and
reads the constants from the exe (`Rules::read`); `rust/app/src/shown.rs::aims` passes `clock: Some(saved::hands())`
from Win32 `GetLocalTime` (`rust/app/src/saved.rs::hands`); the model draw path that misses `aims`/`sees` was **not**
investigated (no code change allowed; no viewer/window/test run by DeepSeek).

**Lead checked — `3rd_party_02_admin_front.cfg` (GUID 101730, VisualObject):** this file itself has **no clock**: one
`MODEL` `3rd_party_02_admin_front_lod0.rdm`, no `Transformer` and no `<Alignment>`. The clock of that building set is
attached elsewhere: `data/graphics/buildings/3rd_party/3rd_party_02_kontor/3rd_party_02_kontor.cfg` includes
`data\graphics\props\decoration\clock_pointers.cfg` three times (lines 33, 50, 67), and that file has the hour hand
(`data\graphics\buildings\production\workshop_06\rdm\hours_lod0.rdm`, Alignment 4, line 31/80) and minute hand
(`...\minutes_lod0.rdm`, Alignment 5, line 95/144) plus a decal model with no alignment. No cfg tag contains `clock`,
`Clock`, `Zeiger` or `Hand` as an element (all 7,927 `.cfg` scanned); `about clock` reports the exe string `clock` at
`0x1454abd04` is not taken by code; no shader-constant clock mechanism found (shaders not exhaustively scanned →
UNKNOWN for any GPU-side time).

### (a) Which data marks a clock and its hands

- **Only marker: `<Alignment>` inside `ANIMATION_TRANSFORM`.** Serializer `0x14f9141c0` (276 B; per `about Alignment`,
  called via jump thunk `0x141c8da50`) reads tag `Alignment` (string `0x1451ea380`) and stores the byte to step
  `+0x44` (`0x14f9142a7 4C 8D 47 44 lea r8,[rdi+44h]`, `0x14f9142ad lea rdx,[0x1451ea380]`, call `0x141c24310` at
  `0x14f9142b5`). Region: `MODEL > Transformer > Config(ANIMATION_TRANSFORM) > Alignment 4|5|6`; every one of the 166
  occurrences of 4/5/6 is in an `ANIMATION_TRANSFORM` inside `Models` (the other config siblings are
  `ORIENTATION_TRANSFORM` with Position/Rotation/Scale and sometimes `UNEVENTERRAIN_TRANSFORM`). *What it does:* reads
  the alignment choice of an animated transform. *Viewer:* `rust/files/src/turning.rs::Motion::of` reads the
  `Alignment` element; `turning.rs::aligned` dispatches it. *Finds again:* string `0x1451ea380` in
  `0x14f9141c0`, `about Alignment` lists the reader; step byte `+0x44` tested at `0x141c8ce9d`.
- **Census of `<Alignment>` in the installed 1800 maindata (24,433 text files, `anno_research 1800 census` + all 7,927
  `.cfg` extracted and searched):** 631 `.cfg` / 1,429 occurrences: 0 = 1,159 (497 files), 1 = 2 (1 file, light), 2 = 56
  (46 files, wind), 3 = 46 (46 files, camera), **4 = 83 (48 files, clock hour+minute), 5 = 81 (47 files, clock minute),
  6 = 2 (2 files, clock second)**. **50 distinct files** carry 4/5/6 (38 have both 4 and 5; 8 have 0,4,5; 1 has 4,6; 1
  only 4; 1 only 5; 1 only 6).
- **Hand mesh families (own `.rdm`, Alignment 4 = hour+minute / 5 = minute / 6 = second):**
  - `clock_02_hand_hour_lod0.rdm` / `clock_02_hand_minute_lod0.rdm` (4/5): Investor residences `residence_tier05_*`
    (data/graphics + cdlc06/cdlc09/cdlc14/cdlc16 skins; e.g. `data/graphics/buildings/residence/residence_tier05_03/
    residence_tier05_03.cfg`, `..._04.cfg`, `..._05.cfg`; cdlc15 `kontor_01_01.cfg`), decoration
    `data/graphics/props/decoration/clock_02.cfg` (4 pairs of hands in one file).
  - `clock_01_hand_hour_lod0.rdm` / `clock_01_hand_minute_lod0.rdm` (4/5): `3rd_party_05_kontor_v2.cfg`,
    `3rd_party_06_tower_02.cfg`, `dlc01/.../3rd_party_06_clock_tower_01.cfg`, `dlc01/.../3rd_party_06_kontor_02.cfg`
    (4 copies each of hour+minute = 8 per file), `visitor_pier_upgrade.cfg`, `harbor_09_03.cfg`,
    `harbor_09_colony01_01.cfg`, decoration `clock_01.cfg` (2 pairs).
  - `zeiger_hours_lod0.rdm` / `zeiger_minutes_lod0.rdm` (4/5; German "Zeiger" = hand): `logistic_04.cfg`,
    `logistic_05.cfg`, `logistics_colony01_03.cfg`, `kontor_03.cfg`, `kontor_04.cfg`, `cdlc15/.../kontor_01_01/02/03/04.cfg`,
    `cdlc03/.../kontor_colony03_03.cfg`.
  - `hour_hand.rdm` / `minute_hand.rdm` (4/5): `data/graphics/buildings/public/service_02/service_02.cfg` and
    `data/cdlc09/graphics/buildings/public/service_02/service_02.cfg` (asset 1010360 "service_02 (School)" and skin).
  - `service_07_zeiger_hours_lod0.rdm` / `service_07_zeiger_minutes_lod0.rdm` (4/5):
    `data/graphics/buildings/public/service_07/service_07.cfg` (asset 1010362 "service_07 (University)").
  - `hours_lod0.rdm` / `minutes_lod0.rdm` (4/5): `clock_pointers.cfg` (used by `3rd_party_02_kontor.cfg`, etc.).
  - `hour_pointer.rdm` / `minute_pointer.rdm` (4/5): `cdlc14/.../mechanic_ad_pillar/ad_pillar_pointers.cfg`.
  - `cdlc14/.../steam_oclock/`: `clock_wheel_a.cfg` `minutes_wheel_lod0.rdm` **Alignment 6**; `clock_wheel_b.cfg`
    `hours_wheel_lod0.rdm` Alignment 4; `clock_wheel_c.cfg` `month_wheel_lod0.rdm` Alignment 5; `clock_wheels.cfg`
    has 6=`minutes_wheel_lod0.rdm`, 4=`hours_wheel_lod0.rdm`, 4=`month_wheel_lod0.rdm` (the only two files with 6).
  - Other ornamental clocks include hands by `<Files>` FILE references: `data/graphics/buildings/ornamental/cdlc03/clocks/clock_01.cfg`,
    `clock_02.cfg`, `cdlc05/.../lamppost/lamppost_clock_01.cfg`. `airport_clock.cfg` has one static model with no hand
    alignment. Building types with hands: Investor residences (tier 5/estates), kontors/warehouses, harbors/pier,
    school (`service_02`), university (`service_07`), logistics, clock tower/tower, steam clock ornamental, mechanic
    ad pillar, decoration clocks.

### (b) The function that sets the hands, the whole formula

- **Update chain and frequency.** Every render frame's model-node update **`0x141caa610`** (3299 B; model draw object
  slot 11, table entry `0x1451ee688`) calls MODEL node update **`0x141c9b1e0`** (283 B) at `0x141caa649` (`E8 92 0B FF
  FF`). `0x141c9b1e0` iterates the node's transformer vector in file order and calls each transformer's vtable slot 26
  (`+0xD0`) with the 0x40-byte transform state `arg2` (`0x141c9b24e r1 = t1.vt26(t1, arg2)`). For `ANIMATION_TRANSFORM`
  slot 26 = **`0x141c8c110`** (vtable **`0x1451efeb0`** slot 26 at `0x1451eff80`). `0x141c8c110` tests Conditions/
  visibility (`0x141cca420`; skip if config conditions fail or object flags & 0x20 or state 5), runs spring
  `0x141c8c6d0` if `+0x34`, runs alignment **`0x141c8ce80`** at `0x141c8c1a9` (`E8 D2 0C 00 00`) when step byte `+0x44`
  is non-zero (`0x141c8c19a 80 7B 44 00`), then runs rotation step `0x141c8c220` only when `Rotation.x/y/z` are not all
  zero. Clock hands have Rotation 0 (`0x141c8c1b3..` checks), so `0x141c8c220` is skipped. This is not an animation/clip
  tick and not tied to the game clock: each model update per frame calls `_time64`/`_localtime64_s` again; nothing is
  cached between calls, so the hands follow PC time every frame, read as integer seconds (second hand steps once per
  second, no sub-second sweep). *What it does:* runs the model's transforms on the state quaternion `+0x0C`, including
  the clock alignment. *Viewer:* `rust/files/src/turning.rs` mirrors the transform pipeline; turning happens per frame
  in the viewer's own update. *Finds again:* `0x141caa610` in table `0x1451ee688`, call `0x141caa649` to `0x141c9b1e0`,
  `t1.vt26(t1,arg2)` at `0x141c9b24e`, vtable `0x1451efeb0` slot 26 = `0x141c8c110`.
- **Dispatch in `0x141c8ce80`** (2492 B): `0x141c8ce9d 41 0F B6 40 44 movzx eax,byte ptr [rax+44h]` (`arg3+0x44`),
  `48 8B DA`, `FF C8 dec eax`, `83 F8 05 cmp eax,5`, `0F 87 68 09 00 00 ja 0x141c8d818`; jump table **`0x141c8d824`**
  (6 relative dwords: `0C CF C8 01`, `EF CF C8 01`, `54 D0 C8 01`, `BD D3 C8 01`, `46 D5 C8 01`, `50 D6 C8 01`) via
  `0x141c8cf00 8B 8C 82 24 D8 C8 01 mov ecx,[rdx+rax*4+1C8D824h]; 0x141c8cf07 48 03 CA add rcx,rdx; 0x141c8cf0a FF
  E1 jmp rcx` (`rdx = 0x140000000` at `0x141c8ceb4`): Alignment 1 → `0x141c8cf0c` (light), 2 → `0x141c8cfef` (weather
  wind), 3 → `0x141c8d054` (camera), **4 → `0x141c8d3bd` (hour+minute)**, **5 → `0x141c8d546` (minute)**, **6 →
  `0x141c8d650` (second)**. *What it does:* chooses which alignment target the transformed model looks at. *Viewer:*
  `turning.rs::aligned` dispatches the same modes (`Which::Anno1800` clock base 4). *Finds again:* bytes
  `41 0F B6 40 44 48 8B DA FF C8 83 F8 05 0F 87`, table `0x141c8d824`.
- **Time source (`0x1443f3c94` + `0x1443f3d04`):** every clock branch calls `0x1443f3c94(&[rbp+40h])` (at
  `0x141c8d3c1 E8 CE 68 76 02` etc.) and then thunk **`0x1443f4048`** (`E9 B7 FC FF FF` = jmp `0x1443f3d04`) — `short`
  resolves it directly to `0x1443f3d04(&tm at [rsp+50h], &time_t at [rbp+40h])`. **`0x1443f3c94`** (109 B) = UCRT
  `_time64`: `call qword ptr [0x144ec9778]` (IAT slot bytes `28 1B E5 05 00 00 00 00` → RVA `0x5e51b28`, hint/name
  `GetSystemTimeAsFileTime` at `0x145e51b28`: bytes `F3 02 47 65 74 53 79 73 74 65 6D 54 69 6D 65 41 73 46 69 6C 65
  54 69 6D 65 00`), subtracts `0xFE624E212AC18000` (= −116,444,736,000,000,000, the 1601→1970 100 ns offset), divides
  by 10,000,000 with magic `0xD6BF94D5E57A42BD` (`imul`, `sar rdx,0x17`), range-checks `home_8 + offset >=
  0x483F078DD478000` (out of range → −1), giving **integer Unix seconds UTC** (stored at arg1 if non-null). No
  timezone logic here, no caching. **`0x1443f3d04`** (763 B) = UCRT `_localtime64_s(struct tm* arg1, const __time64_t*
  arg2)`: prologue `40 55 53 57 48 8B EC`; rejects `*arg2 < 0` or `> 0x793582AFF` with errno 22 (`0x16`), calls
  `0x144406b28` (CRT tzset), reads timezone/daylight/bias via `0x144405c00/0x144405c30/0x144405c60` (CRT globals
  `0x1462960ec/0x1462960f0/0x1462960e8`), converts with `0x144405fac → 0x144405c90` (408 B seconds→calendar), tests DST
  with `0x144406b68` and when active subtracts the DST bias and sets `tm_isdst`, fills **`struct tm` at arg1:
  `tm_sec` +0x00, `tm_min` +0x04, `tm_hour` +0x08 (0..23)**, `tm_mday` +0x0C, `tm_mon` +0x10 (0..11), `tm_year` +0x14,
  `tm_wday` +0x18, `tm_yday` +0x1C, `tm_isdst` +0x20; returns 0 or errno. So the time is **the PC's local time
  (Windows timezone + DST via the CRT)**, not UTC and not the game's time of day. *What it does:* obtains PC wall clock
  seconds then local calendar fields for the clock angles. *Viewer:* `saved.rs::now()` uses Win32 `GetLocalTime`
  directly (same local PC clock; equivalent result). *Finds again:* IAT hint `GetSystemTimeAsFileTime` / slot
  `0x144ec9778`; constants `-116444736000000000`, `0xD6BF94D5E57A42BD`, `0x793582AFF`; prologue `40 55 53 57 48 8B EC`;
  thunk `0x1443f4048`.
- **Formulas (whole):** constants loaded by the branches: `0.5` at `0x14550d700`, `1.0` at `0x14550d868`, `30.0` at
  `0x14550dd38`, `6.0` at `0x14550dc2c`, `0.0174532924` (= π/180 f32) at `0x14550d4dc`, `-0` sign mask at
  `0x14550f8c0`; `sinf` `0x14499aa00`, `cosf` `0x144999cf0`.
  1. **Hour hand — Alignment 4, `0x141c8d3bd`:** `h = tm_hour` (`[rsp+58h]`), `m = tm_min` (`[rsp+54h]`); `if h > 12
     then h = h - 12` (`0x141c8d3d4..dd` `83 F8 0C 7E 03 83 E8 0C`; h=12 stays 12 → 360° on the hour term, and q=−q
     makes it the same rotation as 0°). `a_h = (h * 30.0 + m * 0.5) * 0.0174532924` rad (order: hour `*30`
     `0x141c8d40c`, minute `*0.5` `0x141c8d401`, each `*deg2rad` `0x141c8d414/0x141c8d41c`, `addss` `0x141c8d424`);
     range h 0..12, m 0..59 → 0..389.5° (0..6.798 rad). `a = a_h`; `S = sinf(-a * 0.5)` (`xorps` −0 at `0x141c8d45d`,
     `*0.5` at `0x141c8d467`, `call 0x14499aa00` at `0x141c8d46b`), `C = cosf(a * 0.5)` (`0x141c8d481 call 0x144999cf0`).
     New quaternion `q' = q ⊗ (0, 0, S, C)` = `q ⊗ (0, 0, sin(-a/2), cos(a/2))` (proven by scalar algebra
     `0x141c8d486..0x141c8d541` and `0x141c8d4e5..0x141c8d7bc`): `x' = x*C - y*sin(a/2)`, `y' = x*sin(a/2) + y*C`,
     `z' = z*C - w*sin(a/2)`, `w' = w*C + z*sin(a/2)`. Minutes move the hour hand; seconds do not.
  2. **Minute hand — Alignment 5, `0x141c8d546`:** `a_m = tm_min * 6.0 * 0.0174532924` rad (`0x141c8d576` ×6,
     `0x141c8d566` loads tm_min `[rsp+54h]`, `0x141c8d57e` ×deg2rad); range 0..354°, step 6°. Same delta quaternion
     `q' = q ⊗ (0, 0, sin(-a_m/2), cos(a_m/2))` (sinf `0x141c8d5cd`, cosf `0x141c8d5e7`, jumps into shared code
     `0x141c8d5ec..0x141c8d64b` → `0x141c8d4e5`). Seconds do not affect it.
  3. **Second hand — Alignment 6, `0x141c8d650`:** `a_s = tm_sec * 6.0 * 0.0174532924` rad (`0x141c8d680` ×6,
     `0x141c8d670` loads tm_sec `[rsp+50h]`, `0x141c8d688` ×deg2rad); range 0..354°, step 6° (integer seconds). Same
     delta quaternion `q' = q ⊗ (0, 0, sin(-a_s/2), cos(a_s/2))` (sinf `0x141c8d6d7`, cosf `0x141c8d6f1`, assembled
     `0x141c8d6f6..0x141c8d7a8`).
  4. **Write-back:** all three converge at `0x141c8d7ad`, store 16 bytes to `[arg2+0x0C]` at `0x141c8d7bc 44 0F 11 43
     0C`; no renormalisation in this path; modes 4–6 skip the common tail `0x141c8d0a3` of modes 1–3.
  5. **Axis/direction:** `(0, 0, -sin(a/2), cos(a/2))` is a rotation about the hand model's **local +Z by −a**
     (the rotation is right-multiplied, so in the hand's own frame). With the standard right-handed convention (+Z
     toward the observer) increasing time `a` turns **clockwise seen from local +Z**; which way local +Z faces on the
     wall is set by the `ORIENTATION_TRANSFORM` (and the hand mesh, not opened → UNKNOWN whether a hand's long axis is
     +X or −X).
- **To the GPU:** `0x141caa610` copies the 0x40-byte state quaternion (`state+0x0C`) into the model draw node at
  `node+0x7C` (`0x141caa8ef 0F 11 47 7C`); `node+0x70/+0x74/+0x78/+0x8C/+0x9C..+0xA8` receive position/scale/colour/model
  constant words. Shipped model shaders read the world matrix from `cModelMatrixBuffer[GetWorldMtxIndex(modelConstant)]`
  (`constants_model.fxh:47-53`, `StructuredBuffer<float4x3> cModelMatrixBuffer : register(t1, space3)`; functions
  `GetWorldMatrixRigid`/`GetWorldMatrix` in `model_base.fxh:401/307`). The exact per-frame function converting
  `node+0x7C` to the 0x30-byte float4x3 and uploading the `ModelMatrixBuffer` CPU vector was **not traced today**
  (UNKNOWN; prior notes name upload `0x141d944d0`, not re-read today). *Viewer:* `rust/app` builds the model transform
  from the state quaternion; no code change here.

### (c) Shipped buildings with clocks, viewer, UNKNOWN

- **Buildings/configs with clock-hand MODELs (50 cfg files; all use values 4/5 except the two value-6 steam wheels):**
  Investor residences `residence_tier05_*` (data/graphics + cdlc06/cdlc09/cdlc14/cdlc16 skins; `clock_02_hand_*`),
  `3rd_party_02_kontor.cfg` via `clock_pointers.cfg` (`hours_lod0`/`minutes_lod0`; 3rd_party_02 set),
  `3rd_party_05_kontor_v2.cfg`, `3rd_party_06_tower_02.cfg`, `3rd_party_06_clock_tower_01.cfg`,
  `3rd_party_06_kontor_02.cfg`, `visitor_pier_upgrade.cfg`, `harbor_09_03.cfg`, `harbor_09_colony01_01.cfg`,
  `service_02` (School, `hour_hand`/`minute_hand`), `service_07` (University, `service_07_zeiger_*`),
  `logistic_04/05.cfg`, `logistics_colony01_03.cfg`, `kontor_03/04.cfg` (+ cdlc15 `kontor_01_01/02/03/04`, cdlc03
  `kontor_colony03_03`), `cdlc14/.../mechanic_ad_pillar/ad_pillar_pointers.cfg`, `cdlc14/.../steam_oclock/clock_wheel_a/b/c.cfg`
  + `clock_wheels.cfg` (value 6 = `minutes_wheel_lod0.rdm`), decoration `clock_01.cfg`, `clock_02.cfg`,
  `clock_pointers.cfg`.
- **Viewer status (read-only, 2026-12-28):** `rust/files/src/turning.rs::aligned` has the clock modes for
  `Which::Anno1800` (base 4): `about_z(angle)` = `unit(multiplied(own, [0, 0, -sin(angle/2), cos(angle/2)]))`; hour
  `((hour % 12.0)*30 + minute*0.5)`, minute `minute*6`, second `second*6`, all × `degree = π/180`; `Rules::read`
  reads constants 30, 6, 0.5, π/180 from the exe instructions; `rust/app/src/shown.rs::aims` calls
  `living.sees(View { wind, light, camera: None, clock: Some(crate::saved::hands()) })`; `rust/app/src/saved.rs::hands`
  reads `GetLocalTime` (Win32 local time, hour/minute/second). So the viewer already applies the proven rule to 1800
  clock hands; the draw path that could still miss `aims`/`sees` (why the user may still see standing hands) is **not
  investigated here** (no viewer/window/test run by DeepSeek; code change is not DeepSeek's part).
- **UNKNOWN / not checked:** exact function converting `node+0x7C` to the float4x3 and uploading
  `ModelMatrixBuffer`; local-Z sign vs the hand mesh / ORIENTATION_TRANSFORM (axis proven = model local +Z, delta −a;
  hand mesh axis not opened); other `Alignment` string readers `0x144207940`, `0x1442095e0` (not traced); any GPU/
  shader time mechanism (none found in cfg/exe; shaders not exhaustively scanned); why the viewer may still draw
  standing hands despite the existing `turning.rs`/`saved.rs`/`shown.rs` path; no game frame observed.

### Address / byte table (Anno 1800, 2026-12-28; what · viewer · find again)

| Address / raw bytes | What the engine code does | Viewer use today | Find again after an update |
|---|---|---|---|
| `0x14f9141c0`; `0x14f9142a7 4C 8D 47 44` (`lea r8,[rdi+44h]`), `0x14f9142ad 48 8D 15 CB 60 8D F5` (`lea rdx,[0x1451ea380]`), call `E8 56 00 31 F2` | ANIMATION_TRANSFORM config reader: reads `<Alignment>` into step byte `+0x44` (string `0x1451ea380`) | `rust/files/src/turning.rs::Motion::of` reads `Alignment` | string `Alignment`, `about Alignment` lists the reader; pattern `48 8D 47 44` + `48 8D 15 ?? ?? ?? ??` |
| `0x141c8ce80`; `0x141c8ce9d 41 0F B6 40 44 48 8B DA FF C8 83 F8 05 0F 87`; `0x141c8cf00 8B 8C 82 24 D8 C8 01`; `0x141c8cf07 48 03 CA`; `0x141c8cf0a FF E1`; table `0x141c8d824` (6 dwords `0C CF C8 01 … 50 D6 C8 01`) | alignment evaluator: `t=b[arg3+0x44]−1`, if t>5 return; jump table `0x141c8d824` → light `0x141c8cf0c`, wind `0x141c8cfef`, camera `0x141c8d054`, clock h+m `0x141c8d3bd`, minute `0x141c8d546`, second `0x141c8d650` | `turning.rs::aligned` dispatches same modes | byte pattern and table `0x141c8d824` |
| `0x141c8d3bd` / `0x141c8d546` / `0x141c8d650` | the three clock branches: local time → angle → rotation; `0x141c8d3c1 E8 CE 68 76 02` call `_time64`, `0x141c8d3cf E8 74 6C 76 02` call localtime thunk; tm_hour `[rsp+58h]`, tm_min `[rsp+54h]`, tm_sec `[rsp+50h]`; hour `>12` `sub 0Ch`; ×30/0.5/6 and deg2rad; sin(−a/2)/cos; quaternion store `0x141c8d7bc 44 0F 11 43 0C` | `turning.rs::aligned` modes 4/5/6; clock from `saved.rs::hands()` via `shown.rs::aims` | branch patterns `E8 ?? ?? ?? ??` ×2 then `mov` from `[rsp+58h]/[rsp+54h]/[rsp+50h]`, constants 30/0.5/6/deg2rad, final `44 0F 11 43 0C` |
| `0x14550d700`=0.5, `0x14550d868`=1.0, `0x14550dd38`=30.0, `0x14550dc2c`=6.0, `0x14550d4dc`=0.0174532924, `0x14550f8c0`=−0 mask | numbers used by the clock formulas | `turning.rs::Rules::read` reads them from the instructions (`0x141c8d40c`, `0x141c8d576`, `0x141c8d414` etc.) | locate via loading instructions (`F3 0F 59 35 …` at 30, `F3 0F 59 3D …` at 6, `F3 0F 59 0D …` at deg2rad) |
| `0x1443f3c94`; `FF 15 CA 5A AD 00` (call `[0x144ec9778]` → RVA `0x5e51b28`, `F3 02 GetSystemTimeAsFileTime` at `0x145e51b28`); `48 B9 00 80 C1 2A 21 4E 62 FE`; `48 B8 BD 42 7A E5 D5 94 BF D6`; compare `0x483F078DD478000` | UCRT `_time64`: GetSystemTimeAsFileTime (100 ns since 1601) → subtract 1601→1970 offset → divide 1e7 → Unix seconds UTC (out of range −1), optional store at arg1 | `saved.rs::now()` uses Win32 `GetLocalTime` instead (same local PC time) | IAT slot/hint string, constants `-116444736000000000`, `0xD6BF94D5E57A42BD`, prologue `40 53 48 83 EC 20 48 83 64 24 30 00` |
| `0x1443f3d04` (thunk `0x1443f4048 E9 B7 FC FF FF`); prologue `40 55 53 57 48 8B EC`; range `0x793582AFF` | UCRT `_localtime64_s`: validates time_t, CRT tzset `0x144406b28`, timezone/DST bias (`0x144405c00/30/60`), converter `0x144405c90`, fills `struct tm` (sec +0, min +4, hour +8 at +0x0C..+0x20) | not used (viewer uses Win32 local time) | prologue, range constant, calls `0x144406b28`, `tm` field stores |
| `0x141c8c110`; `0x141c8c1a9 E8 D2 0C 00 00` (call alignment); `0x141c8c19a 80 7B 44 00` (test +0x44); vtable `0x1451efeb0` slot 26 (`0x1451eff80`) | per-frame ANIMATION_TRANSFORM evaluator: conditions `0x141cca420`, spring `+0x34`, alignment `+0x44`, rotation `0x141c8c220` only when Rotation ≠ 0 | `turning.rs` implements same pipeline | vtable `0x1451efeb0` slot 26, call pattern guarded by `80 7B 44 00` |
| `0x141c8c220` (called only from `0x141c8c1e7`; guarded by three `ucomiss` against 0 at `0x141c8c1b3`) | rotation step on game clock (`[0x1462bc7d0]`); **skipped for shipped clock hands (Rotation = 0,0,0)** | `turning.rs::Turn::turn` | call site guarded by three compares to 0 |
| `0x141c9b1e0`; `0x141c9b24e r1 = t1.vt26(t1, arg2)`; caller `0x141caa610` at `0x141caa649 E8 92 0B FF FF`; `0x141caa8ef 0F 11 47 7C` (`movups [rdi+0x7C],xmm0`); `0x141caa610` in table `0x1451ee688` | MODEL node update: runs every transformer of the model in order with the 0x40-byte state, then copies state quaternion `state+0x0C` to node `+0x7C` and packs model constant words | `rust/app` model update corresponds to this path | `call 0x141c9b1e0` in `0x141caa610`, `vt26` loop at `0x141c9b24e`, `movups [rdi+7Ch],xmm0` |
| `0x1454abd04` (exe string `clock`) | exe string `clock`; `about clock`: no code takes it by itself | none | string search `clock`; not a clock mechanism |
