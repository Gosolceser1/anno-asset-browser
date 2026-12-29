# Anno 1800 object state map (conditions, sequences, placement gates)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Object condition mask and sequence (placement gates)](#object-condition-mask-and-sequence-placement-gates)
- [Data census (.cfg / gamedata)](#data-census-cfg--gamedata)
- [Ground height and terrain tilt of a placed object (E2, in progress)](#ground-height-and-terrain-tilt-of-a-placed-object-e2-in-progress)
- [Dust when an object is built or falls (2026-12-26)](#dust-when-an-object-is-built-or-falls-2026-12-26)
- [Which turret stands on which ship dummy (E45 `mounts.rs`, PROVEN, installed exe, 2026-12-26)](#which-turret-stands-on-which-ship-dummy-e45-mountsrs-proven-installed-exe-2026-12-26)
- [Job 73: which guns a skin of a ship gets (2026-12-27, installed Anno 1800 exe + shipped files, raw `code`)](#job-73-which-guns-a-skin-of-a-ship-gets-2026-12-27-installed-anno-1800-exe--shipped-files-raw-code)
- [Cut-out holes and gated parts (job 23, PROVEN, installed exe, 2026-12-26)](#cut-out-holes-and-gated-parts-job-23-proven-installed-exe-2026-12-26)
- [A sequence without animation, and a model without joints (job 36, 2026-12-26, PROVEN in installed Anno1800.exe)](#a-sequence-without-animation-and-a-model-without-joints-job-36-2026-12-26-proven-in-installed-anno1800exe)
- [Where a gun's projectile starts (job 39, 2026-12-27, PROVEN, installed Anno1800.exe)](#where-a-guns-projectile-starts-job-39-2026-12-27-proven-installed-anno1800exe)
- [From which side a moving object goes forward (job 43, 2026-12-27, installed Anno1800.exe, PROVEN)](#from-which-side-a-moving-object-goes-forward-job-43-2026-12-27-installed-anno1800exe-proven)
- [Modules of a building (job 96, Anno 1800, 2026-12-28)](#modules-of-a-building-job-96-anno-1800-2026-12-28)
- [Job 119 (Anno 1800, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`properties.xml`/`templates.xml`): how a building with FreeAreaProductivity gets its productivity — PROVEN unless marked](#job-119-anno-1800-2026-12-29-installed-exe-raw-shortcodebytesabout--shipped-assetsxmlpropertiesxmltemplatesxml-how-a-building-with-freeareaproductivity-gets-its-productivity--proven-unless-marked)
- [Job 123 (Anno 1800, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`properties.xml`/`templates.xml`/texts): what else decides whether a module may stand, beyond the radius — PROVEN unless marked](#job-123-anno-1800-2026-12-29-installed-exe-raw-shortcodebytesabout--shipped-assetsxmlpropertiesxmltemplatesxmltexts-what-else-decides-whether-a-module-may-stand-beyond-the-radius--proven-unless-marked)
- [Job 129 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`.ifo`): where a cart starts and stops at a building — PROVEN unless marked](#job-129-anno-1800-2026-12-29-installed-anno1800exe-raw-shortcodebytesaboutrefscallersfiles--shipped-assetsxmltemplatesxmlpropertiesxmlifo-where-a-cart-starts-and-stops-at-a-building--proven-unless-marked)
<!-- contents: end -->

Anno 1800 per-object runtime state: condition mask, running sequence, transformer gates. Entries migrated from Old docs are leads until confirmed in Anno1800.exe (AGENTS.md 3).

## Object condition mask and sequence (placement gates)
- Mesh component serializer 0x141067810: FUN_1400997c0(ar, "Conditions" 0x1450f6878, comp+0x14, 0) default 0; same function Flags, DyeColorDetail, Damage (+0x2d default 0), Scale (+0x40 default 1.0), Orientation (+0x30); SequenceData default 0xffffffff (uStack_f8 = 0x3f800000ffffffff) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:18
- 0x141064f09 CALL 0x141c58f00 (render API posts opcode 0x50 OBJECT_SET_CONDITIONS) with R8=[comp+0x10] object id, R9=[comp+0x14] value, mask 0xffffffff; handler 0x141c5fce0: object+0xac = (~mask & old) | (value & mask); opcode names at 0x1451f0d10; case table 0x141c53648 (0x50 -> 0x141c48ee2) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:19
- VISIBILITY test 0x141cca420: Conditions==0 -> visible else (ctx+0x34 & Conditions) != 0 (TEST [RDX+0x34],R8D at 0x141cca43a); apply 0x141ccb080 fades by AnimationTime, mode 1 alpha / 2 scale — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:20
- COLOR apply 0x141c952b0: unapplied when ApplyAlways (bit0 of +0x20) is 0 and ctx+0x30 < 0; mask zeroed unless Conditions & mask; first state with Condition & mask != 0 (or Condition==0 for mask 0) is target colour else white — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:21
- Transformer readers: VISIBILITY 0x141ccb370 (+0x18 Conditions, +0x20 AnimationTime, +0x24 AnimationMode); COLOR 0x141c95780 (+0x18, +0x20 ApplyAlways/StartInvisible bits, states +0x28 stride 0x1c, Condition +0x14); DAMAGE 0x14f918080; DAYNIGHT 0x14f91acf0; transformer type ids 0x145f047c0 (31 names; VISIBILITY = 25) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:22
- ctx+0x30 in COLOR apply = running sequence (default -1); ctx+0x34 = object mask object+0xac (0x141c7493d passes +0xac to per-object call) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:31
- NOT FOUND: gameplay code setting further condition bits (single-bit producers 0x140ad76c0/0x140ad7b60, four call sites), BONELINK_TRANSFORM bone pose, event starting one-shot .rdp, DAYNIGHT_TRANSFORM effect; ORIENTATION_TRANSFORM composition order not re-confirmed in exe — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:33
### Which bit is which (2026-12-26, found with anno_research and dumpbin)
- Each condition bit is `1 << (number - 1)`, the number from the global settings (`[0x1462da328]`): `dec ecx; shl` after `mov ecx,[rax+0x830]` (0x140ad7d48), `+0x834` (0x141b4fa0e), `+0x838` (0x141b4fa3c), `+0x82c` (0x140cea1cd), or by index `[r8+rcx*4+0x7e0]` (0x1410a1ed6) and `[rcx+rbx*4+0x7c8]` (0x140aba8f6). The component keeps the mask at +0x14 and sends it with 0x141065f50 -> 0x141c58f00 - [PROVEN]
- The numbers are shipped: `RenderConditionIDs` in `data/config/export/main/asset/properties.xml` (28 `GroundDecalDefault`, 29 `GroundDecalVariation`, 26 `Ruin`, 21 `EffectBurn`, 23 `Riot`, 27 `Irrigated`, 30 `Electricity`), described as "RenderCondition IDs to communicate with renderEngine when modifying CFG states"; dataset `RenderCondition` in datasets.xml; read by 0x14225baf0 - [PROVEN: data]. That the array begins at +0x7c8 in the order of the file fits all offsets above, but the reader was not followed to the offset - [INFERRED]
- 0x141b4f8f0 changes the ground decal: with bit +0x834 up it takes that down and +0x838 up; without it, the other way round. So 134217728 (28) of the island files is **the usual ground decal**, and 0x10000000 (29) the other one: not "intact" and "burned", as the Python program said - [PROVEN]
- The Rust program raises `GroundDecalDefault` for what it shows (`rust/files/src/placed.rs`), as the islands have it; every object begins like that [PROVEN]: its constructor 0x1410640a0 sets bit 27 (0x1410640fb), and the loader sets it when an object has neither decal bit (0x141067777 to 0x141067799). Anno 117: OPEN.

### Gates re-read in the installed exe (job 21, 2026-12-27): ApplyAlways, colour blend, visibility fade, mask update

All addresses are installed `Anno1800.exe`; bytes checked at the cited addresses. Frame time: `A = [q[0x1462bc7d0]+0x4d60]` (the active BACQ block, see `ANNO1800-LIGHTING-MAP.md` §J); `dt_seconds = float(u32(i[A+0x3c])) / 1000` and the frame counter is `i[A+0x3e8]`.

- **Condition-mask update (PROVEN).** Opcode 0x50 handler `0x141c5fce0` (called from `0x141c48f8b` in `0x141c46150`) only when the object index is in `object+0x178..0x180`, the object pointer is non-null, and flags byte `[object+0x190]` has neither bit 5 (`0x20`) nor any of bits 0..4 set (`0x141c5fd0c..0x141c5fd1a`): writes `i[object+0xac] = (i[object+0xac] & ~mask) | (value & mask)` (`0x141c5fd2d`, bytes `23 81 ac 00 00 00 | 41 0b c0 89 81 ac 00 00 00`). Condition bits are `1 << (number-1)` from the global `RenderConditionIDs` table (`[0x1462da328]`); producers write single bits with `0x141c58f00` (callers include `0x141064f09`, `0x140ad782d`, `0x141b4f8f0`). Gameplay examples decoded: `0x140ad76c0` sets bit `1 << ([0x1462da328]+0x830 - 1)` on an object through `0x141c58f00` at `0x140ad782d`, and its siblings use `+0x834`/`+0x838` (`0x141b4fa0e`/`0x141b4fa3c`) and `+0x82c` (`0x140cea1cd`); these are the damage/riot/burn/ruin-style states the viewer does not simulate.
- **Condition gate `0x141cca420` (PROVEN; applies to VISIBILITY, COLOR, ANIMATION_TRANSFORM and others).** `if config+0x10 == 0` (null) -> visible; `Conditions = i[config+0x18]`; if `Conditions == 0` -> visible; else `(i[ctx+0x34] & Conditions) != 0` is visible (`0x141cca43e`, bytes `44 85 42 34`; `ctx+0x34` carries the object's mask `object+0xac`, doc line 11 now confirmed by `0x141c7493d`). On a visible transition it sets runtime flag bit 0 of `runtime+0x18` and calls vtable slot 27 with `visible=1`; on hidden it clears bit 0 and calls slot 27 with `0` (`0x141cca442..0x141cca491`).
- **VISIBILITY_TRANSFORM `0x141ccb080` (PROVEN).** Runtime object: config pointer `+0x10` (config: Conditions `+0x18`, AnimationTime float `+0x20`, AnimationMode byte `+0x24`), visible/gate bit `+0x18` bit 0, 15-bit hold counter `+0x1c`, fade float `+0x20`, last frame counter `+0x24`. It runs the gate above, then:
  - Mode 0: fade stays as it is; visible/hidden goes straight to the hold step.
  - Mode != 0 (visible): if fade < 1, it advances **only when the previous update was the immediately preceding frame** (`i[runtime+0x24] == frame-1`): `fade = min(1, fade + dt_seconds / AnimationTime)`; otherwise `fade = 1` (no jump after a pause). Hidden: if fade > 0, with the same consecutive-frame test and AnimationTime > 0, `fade = max(fade - dt_seconds / AnimationTime, 0)`; otherwise `fade = 0`. It stores the frame counter in `runtime+0x24`.
  - Mode 1: multiplies the render state's alpha byte (`state+0x27`) by fade (rounding `alpha/255*fade*255 + 0.5`, `0x141ccb198` region). Mode 2: scales the render state's scale float (`state+0x1c`) by `max(fade * fade * scale, 0.01f)` (`0x141ccb18e`, constant `0.00999999978` at `0x14550d4bc`).
  - Hold step `0x141cca4a0(runtime, visible, state)`: if visible, ORs the low 15 bits of `runtime+0x1c` with `0x7fff` (`0x141cca4b9 41 81 c9 ff 7f 00 00`, store at `0x141cca4c1 44 89 49 1c`) and returns true. If hidden: low15 == 0 -> false; low15 == 0x7fff -> ask `runtime+8` vtable slot 7 for a duration `r1` and if non-zero set `low15 = r1 & 0x7fff`, set `state+0x38 |= 1`, return true, else clear and false; otherwise `low15 > dt_ms (i[A+0x3c])` -> subtract dt from low15, set `state+0x38 |= 1`, return true; else clear and return false (`0x141cca530..0x141cca574`). The slot-7 callback is not named (UNKNOWN).
- **COLOR_TRANSFORM `0x141c952b0` (PROVEN; interpolation over `Time`, not an on/off switch).** Runtime object: config pointer `+0x10`, current state index `+0x20`, current float4 colour `+0x24..+0x30`, elapsed seconds `+0x34`. Config: Conditions `+0x18`, ApplyAlways byte `+0x20` bit 0, state list `+0x28..+0x30`, stride `0x1c`, each state `{Color float4 +0x00..+0x0c, Time float +0x10, Condition +0x14, Multiply byte +0x18}`.
  - Skip: returns 1 when config null or (`ApplyAlways` bit 0 == 0 and render `state+0x30` has sign bit 31 set) (`0x141c952cd f6 43 20 01 75 0a 83 7a 30 00 0f 8c ...`).
  - Target state: `t3 = (config.Conditions & ctx+0x34) == 0 ? 0 : ctx+0x34`; the first state with `(state.Condition & t3) != 0` (or, when t3 == 0, `state.Condition == 0`) wins; else index = count (state past the end -> target colour all 1, Time 1). If the index changed, store it and reset elapsed to 0 (`0x141c95393..0x141c95399`).
  - Blend (`0x141c9539d..0x141c954a4`): target colour and `T = state.Time` (if T > elapsed): `remain = 1 - elapsed/T`; `step = min(dt_seconds, remain)`; `elapsed += step`; `share = (step/T) / remain`; `current = current * (1-share) + target * share` (`0x141c95491`). If T <= elapsed, `current = target`. So the engine linearly blends the colour over Time using the per-frame dt; the viewer's earlier switch-on/off gap is real for old code.
  - Apply to render state (`0x141c954b9..0x141c95631`): **Multiply** path if `state+0x30` sign bit 31 is set (an earlier transform ran this frame) OR the chosen state has `Multiply != 0`: `new channel = old render channel/255 * current channel`. **Replace** path otherwise (first transform, or past-end white): `t9 = old_alpha/255; new channel = current channel * t9` — note this multiplies RGB by the old alpha too. Channels and alpha clamp 0..1, round `*255 + 0.5`, pack into `i[state+0x24]`, set `state+0x30 |= 0x80000000`, return alpha != 0 (`0x141c9561c 89 57 24 ... c1 ea 18 84 d2 0f 95 c0`).
- **ANIMATION_TRANSFORM motion gate (PROVEN in `ANNO1800-ANIMATION-MAP.md` §2b).** Per-frame evaluator `0x141c8c110` (runtime vtable `0x1451efeb0` slot 26) runs only when `0x141cca420` passes and object flags `& 0x20` / object state 5 are clear, then applies Spring/Alignment/Rotation steps; its config `Conditions` is `+0x18`.
- **Viewer status (checked in `rust/files/src/gate.rs`, 2026-12-27).** `colors_of` now implements the ApplyAlways rule, `Blend` blends over Time using seconds, and `Running` fades visibility (alpha and scale) over AnimationTime; the old plan text "ApplyAlways is ignored, meshes switch on or off" is stale. Remaining differences: `gate.rs:167` says the first (non-Multiply) colour does NOT multiply RGB by the old alpha, while the engine's replace path does (`0x141c9553c`, formula above); and no gameplay source raises the damage/riot/upgrade condition bits, only `GroundDecalDefault` in `placed.rs` (viewer gap, not an engine unknown).

## Data census (.cfg / gamedata)
- Mesh/SequenceData/CurrentSequenceID on 9,686 placements (39 ids); Mesh/Conditions on 29,124 placements (117 islands), always 134217728, absent elsewhere; 93,195 placements, 303 field paths — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:23
- SEQUENCE TrackElement Type 1 ParticleID indexes the document particle list (residence_tier01_normal_m_01.cfg SEQUENCE 1053, ParticleID 0 riot_torch.rdp, 1319-4318 ms); OBJECTLINK_TRANSFORM ModelID indexes MODEL list (residence_tier04_07.cfg); PROPCONTAINER carries own ORIENTATION_TRANSFORM (3rd_party_10_firebowl_fire_daynight.cfg Scale 0.160295; 7,917 placed containers non-identity on 45 islands) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:24
- Viewer rule (ParticleGate) and population counts: 20,463 placed PARTICLE entries; 277,706 placed drawables, 8,581 held back (PROP BONELINK 7,397 etc.); ambassador_ship.cfg hull needs bit 64 not in stored mask (134217728, sequence 1000) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:37
- Particle pass in viewer was hand-ported Waterfall.hlsl, not shipped particle.fxo — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ANNO1800-PLACEMENT-GATES-2026-11-26.md:81

## Ground height and terrain tilt of a placed object (E2, in progress)

Build read: installed Anno 1800 `Bin/Win64/Anno1800.exe`, read through `anno_research 1800` and
`dumpbin`; this is the same executable as the project's Anno 1800 database.

`0x141CA40F0` adjusts a placement record `rdx` from its render flags. Its position is an X/Y/Z
float triplet at `+0x00/+0x04/+0x08`; the quaternion starts at `+0x0C` (four floats). The
render flags are the DWORD at `+0x30`.

The terrain-height branch, read from the installed exe:

| Address | Bytes | Instruction |
|---|---|---|
| 0x141CA4136 | `44 8B 72 30` | `mov r14d,dword ptr [rdx+30h]` |
| 0x141CA413A | `41 8B C6` | `mov eax,r14d` |
| 0x141CA413D | `24 05` | `and al,5` |
| 0x141CA413F | `3C 01` | `cmp al,1` |
| 0x141CA4141 | `75 2C` | `jne 0x141CA416F` |
| 0x141CA4143 | `F3 0F 10 52 08` | `movss xmm2,dword ptr [rdx+8]` |
| 0x141CA414B | `F3 0F 10 0A` | `movss xmm1,dword ptr [rdx]` |
| 0x141CA414F | `E8 3C 8E 12 00` | `call 0x141DCCF90` (terrain height at x,z) |
| 0x141CA4154 | `41 0F BA E6 1A` | `bt r14d,1Ah` (bit 26) |
| 0x141CA4159 | `73 0A` | `jae 0x141CA4165` |
| 0x141CA415E | `F3 0F 5F C8` | `maxss xmm1,xmm0` (clamp to 0) |
| 0x141CA4165 | `F3 0F 58 43 04` | `addss xmm0,dword ptr [rbx+4]` |
| 0x141CA416A | `F3 0F 11 43 04` | `movss dword ptr [rbx+4],xmm0` |

So when `(RenderFlags & 5) == 1` the object's own Y is increased by the terrain height at its
**own** XZ place (not at four footprint corners). Bit 26 clamps that sampled height to at least
zero before it is added.

After that branch, the same function selects exactly one tilt mode:

| Address | Bytes | Instruction | Mode |
|---|---|---|---|
| 0x141CA41A9 | `A8 18` | `test al,18h` | flags 3 or 4: call `0x141CA4660` |
| 0x141CA41B3 | `E8 A8 04 00 00` | `call 0x141CA4660` | floats on waves |
| 0x141CA41BD | `A8 04` | `test al,4` | bit 2: call `0x141CA5330` |
| 0x141CA41C7 | `E8 64 11 00 00` | `call 0x141CA5330` | four terrain probes |
| 0x141CA41D1 | `A8 02` | `test al,2` | bit 1: terrain-normal tilt |
| 0x141CA4324 | `0F BA E0 17` | `bt eax,17h` | bit 23: clamp to water |
| 0x141CA4344 | `E8 D7 39 07 00` | `call 0x141D17D20` | water height at x,z |
| 0x141CA434E | `F3 0F 5D C8` | `minss xmm1,xmm0` | `y = min(y, water)` |

### Tilt modes, probes and quaternion (PROVEN, installed exe, 2026-12-26)

The placement record `R` (`rdx` of `0x141CA40F0`) is 0x40 bytes: x/y/z at `+0x00/+0x04/+0x08`,
quaternion `(x,y,z,w)` at `+0x0C/+0x10/+0x14/+0x18`, half-extent scalar `r` at `+0x1C`,
render flags at `+0x30`. `0x141CA40F0` first does the height branch above, then exactly one of
three tilt modes from the flags (the wave path `0x141CA4660` is still open):

- **Bit 1 (`flags & 2`, bit 2 clear) - terrain-normal tilt.** `0x141DCD040` (rcx = terrain object
  `[[this+0x60]+0x80]`, x, z, out 3 floats at `rbp-0x59`) returns the terrain normal `N`.
  `0x141FB0540(rcx=out, rdx=(0,1,0), r8=N)` builds the shortest-arc quaternion `Q` that rotates
  +Y to `N` (`dot > 0.99999988` -> identity; `dot < -0.99999988` -> 180 degree fallback; helper
  uses `sqrtf`). The record quaternion becomes `Q * R`: the code at `0x141CA4223..0x141CA431D`
  computes exactly `x = Qw*Rx + Qx*Rw + Qy*Rz - Qz*Ry`,
  `y = Qw*Ry + Qy*Rw - Qx*Rz + Qz*Rx`, `z = Qw*Rz + Qz*Rw + Qx*Ry - Qy*Rx`,
  `w = Qw*Rw - Qx*Rx - Qy*Ry - Qz*Rz`, stores at `R+0x0C` (same product at
  `0x141CA5E68..0x141CA5F65`). It does not change `R.y` for bit 0
  clear; with bit 0 set the earlier own-XZ height branch already ran.
- **Bit 2 (`flags & 4`, bits 3/4 clear) - four terrain probes, smoothed.** `0x141CA5330(S, R)`
  looks up a state node `B` in the list at `S+0x30` with `[B+0x10] == 1` (creates one from the
  free list at `[0x1462BC7E8]+0x44A0` if absent). Node layout: `+0x18` last clock (int),
  `+0x1C` last x, `+0x20` last z, `+0x24..+0x30` four smoothed heights `h0..h3`,
  `+0x34..+0x40` four velocity/fall scalars `v0..v3`. The local corner offsets are
  `(sx*r, 0, sz*0.8*r)` with `h0=(+,+)`, `h1=(+,-)`, `h2=(-,+)`, `h3=(-,-)` (checked with the
  identity quaternion: first call at `0x141CA58B3` gets `(x+r, z+0.8r)`, second at
  `0x141CA5945` `(x+r, z-0.8r)`); the offsets are rotated by the record quaternion (inverse via
  conjugate/norm squared `0x141CA55A1..0x141CA55D0`, then multiplied back) and added to `R.x/R.z`.
  The four calls to terrain height `0x141DCCF90` at `0x141CA58B3`, `0x141CA5945`, `0x141CA59C1`,
  `0x141CA5A47` sample these XZ points in order `h0,h1,h2,h3`.
  - Clock/smoothing: `clock = [[0x1462BC7D0]+0x4D60]+0x34`; `delta = min(clock - B+0x18, 500)`,
    `steps = delta >> 4`, `B+0x18 += steps * 16` (`0x141CA5A50..0x141CA5A87`; max 31 steps).
    If `(R.x - B+0x1C)^2 + (R.z - B+0x20)^2 >= 1.0` (`0x14550D868`) it teleports: sets
    `h0..h3 = sampled heights`, `v0..v3 = 0` (`0x141CA5D10..0x141CA5D3D`). If `steps == 0` it
    only refreshes `B+0x1C/+0x20`.
  - Each step uses `d = ([S+0x10]+0x78) * 0.0149999997 * 0.0160000008` (`0x141CA5AC5..0x141CA5AE6`)
    and for each probe `i` with target `ti` (sampled height):
    if `hi > ti`: `vi -= d; hi = max(hi + vi, ti)`;
    else: `hi_new = 0.7*hi + 0.3*ti; vi_new = (ti - hi) * 8 * 0.016 * 0.952 + 0.048*max(0, vi)`
    (`0x141CA5B30..0x141CA5CF5`, constants `0.7`/`0.3`/`8`/`0.016`/`0.952`/`0.048` at
    `0x14550D794/D630/DC80/D4D0/D824/D52C`). The loop runs `steps` times.
  - After smoothing (`0x141CA5D56..0x141CA5E63`): with `h0=B+0x24, h1=B+0x28, h2=B+0x2C,
    h3=B+0x30` and `r = R+0x1C`,
    `A = (h2+h3)/2 - (h0+h1)/2`, `C = (h1+h3)/2 - (h0+h2)/2`;
    normal `N = normalize(A, 2*r, C/0.8)` (zero vector if length 0). The same helper
    `0x141FB0540` builds `Q` from +Y to `N`; `R.quaternion = Q * R` (`0x141CA5E68..0x141CA5F65`).
  - If `flags & 1` is set (`0x141CA5F6A..0x141CA5FB3`), `R.y = (h0+h1+h2+h3)/4` (average of the
    smoothed probe heights); otherwise `R.y` is left as it came from the earlier height branch.
    (Flags 5 = bit 0 + bit 2 therefore stand on the average of the four corners, flags 4 only
    tilt while keeping the placed y, flags 1/3 use the own-XZ height branch.)
- **Bits 3/4 (`flags & 0x18`)**: `0x141CA4660` wave/float path, not decoded here.
- **No height-difference rejection in 1800 (job 21, checked 2026-12-26).** The 117 asset tag
  `SteepnessMaxHeightDiff` (`0x14568E7E0`, reader `0x142A78C40` at asset building `+0x1A4`, placement
  check `0x142FDE748`, highest-ground stand `0x143529200`) has no counterpart in Anno 1800: no such
  string in Anno1800.exe (`SteepnessMaxHeightDiff`, `HeightDiff`, `SteepnessMax` = 0 hits), and no
  `Steepness|HeightDiff|TerrainHeightDifference|MaxSlope` tag in the 289,292,488-byte shipped
  `assets.xml`. Anno 1800 stands on uneven ground only by the render-flag modes above (`0x141CA40F0`:
  own-XZ height, terrain-normal tilt, four smoothed probes, wave). The viewer's `cast.rs` limits
  `[None; 2]` therefore have no engine value to read; `Reach::of` falls back to the object's
  foundation depth both ways, which is the viewer's preview slider, not a missing 1800 rule.

Per-object carrier of the flags: the record is the embedded 0x40-byte block at `S+0x78`
(`0x141CA67E0` copies it to the stack before calling `0x141CA40F0`); `RenderFlags` comes from
the feedback config (+0xB4 in 1800, +0xA0 in 117; see `feedback-actors-timing.md` §17: 3 in 284
1800 configs, 8 in 8 configs). The exact config-to-record copy and which carrier sets 8 are still
open; the wave path and 117 counterpart `0x1424ABEC0` were not checked again here.

## Dust when an object is built or falls (2026-12-26)

PROVEN, `0x141cc4080` (called from `0x141c60f0f`), entered with the new state and the place of the object:

- State 5 (`0x141cc45c5` cmp r14b,5) starts `data/graphics/effects/feedback/collapse_smoke.cfg` (`0x141cc461d`) once, at the place and turn
  of the object. State 2 (`0x141cc4372`) starts `construct_dust.cfg` (`0x141cc458d`), or `construct_dust_rect.cfg` (`0x141cc454a`)
  when one of x and z of the object's extent (+0x68, +0x70) is at least 1.3 times (`0x14550d8c8`) the other; turned by 45 degrees more
  when x is the longer.
- Size: the scale of the object is multiplied with `MeshRadius` of its file when that is over 0 (`0x141cc45f5` reads +0x74, `0x141cc4608`
  mulss; +0x74 is written by the reader of the tag at `0x141cc6017`).
- Files that are part of the object get the state too but start no dust of their own (`0x141cc432a` hands 1 on, `0x141cc4365` leaves).
- State 2 confirmed 2026-12-28, with one correction. WRONG, 2026-12-28: "turned by 45 degrees more". The engine multiplies the object's
  quaternion with (0, sin(-0.785398), 0, cos(0.785398)) (`0x141cc444b` the sine, `0x141cc4469` the cosine), and a quaternion holds half
  the angle: the dust of a long building is turned by **90 degrees** about the upright, so that its long side (z in the file) lies along x.
- The rule as a formula, x and z being the object's size (MeshExtent of the first part of its .cfg; Extent when one of its three is
  missing, `0x141cc5fed`; MeshRadius missing: the length of that size, `0x141cc6059`), all in the units of the file:
  `long = x >= 1.3 * z or z >= 1.3 * x`; `file = long ? construct_dust_rect.cfg : construct_dust.cfg`; `turn = long and x > z ? -90 degrees : 0`;
  `scale = scale of the object * (MeshRadius > 0 ? MeshRadius : 1)` (`0x141cc43a2` to `0x141cc43b9`).
- **What our program uses it for:** `rust/app/src/site_dust.rs`, Show > "Blueprints of the game": the dust that rises as the plan is put
  down and as the building begins. The 1.3, the angle and both paths are read from the exe at these places at run time. **Found again
  after an update** by the texts of the two paths, which are used in this function alone.

## Which turret stands on which ship dummy (E45 `mounts.rs`, PROVEN, installed exe, 2026-12-26)

The engine rule in Anno 1800 is **index pairing, with no name, number or id comparison**:
turret entry `i` of the placed asset's attacker data goes to turret dummy `i` returned
by the dummy query. Instructions, installed `Anno1800.exe`:

1. `rdgs::CPropertyAttacker::CreateTurrets` `0x140cff840` gets the attacker data
   (`[attacker+8]`), reads the turret count/context word at `+8` into `r12d` and the
   dummy-owner/variation pointer at `+0x30` into `r15` (`0x140cff9b0..9b8`); if `r15 == 0` [WRONG wording, 2026-12-27 (job 73, raw `code`): `[attacker+8]` is not an attacker data struct but the owner `CGameObject` (`0x140cff9ac 49 8B 56 08 mov rdx,[r14+8]`); its `+8` is the ship asset GUID (`0x140cff9b0 44 8B 62 08 mov r12d,[rdx+8]`), not a count, and its `+0x30` is the current hull variation/object-info pointer (`0x140cff9b4 4C 8B 7A 30 mov r15,[rdx+30h]`, skin-dependent via `0x140c18810`/`0x140ca71d0`).]
   it returns. It allocates a 0x1A8-byte turret block and calls `0x1418e69f0`
   (`0x140cffa92`) with `rcx = block`, `rdx = r15`, `r8d = r12d`.
2. `0x1418e69f0` asks the variation/object info for the `"turret"` dummy group:
   `0x1418e6a3e lea rax,[0x14519f2b8]` (`"turret"`), length 6 at `0x1418e6a4a`,
   `0x1418e6a72 call 0x140cac9e0(rcx = object info, rdx = output vector at rbp+10h,
   r8 = &{"turret",6}, r9 = scratch, arg5 = 0)`. `arg5` is set to `sil = 0` at
   `0x1418e6a5d`.
3. `0x140cac9e0` resolves the group with `0x140cace80`: it hashes the exact key with
   FNV-1a (`0x140cba710`: seed `0x811C9DC5`, prime `0x01000193`) and finds the value in
   the map at object-info `+0x270` (`0x140cd6180`; compares hash then bytes with
   `0x1443d8d00`, so the key is byte-exact/case-sensitive). If absent it returns the
   empty list `0x1462C2668`. The group list is a vector of dummy pointers at
   `group+0x40..+0x50`. **Because arg5 == 0**, `0x140caca50 cmp byte [rbp+7Fh],0`
   takes `je 0x140caccce` and iterates that vector **as stored, without sorting**
   (the other branch, `0x140caca5a..0x140cacc79`, would copy and sort the pointers by
   dummy name with `0x140ce1e70` / comparator `0x14004e920`, but the turret caller never
   asks for it). Each dummy is copied to a 0x2C-byte output record
   (`0x140cacd17..0x140cace18`; position/rotation fields from dummy +0x20..+0x48, and
   `0x140cacc5e` writes `dword [dummy+0x44]` to record +0x28). Output count is at
   output+0x44C (`0x140cacc4b`), read back at `0x1418e6a78` as `ebx`.
4. Group membership/order is built by **`0x140cac0e0`** after the variation is loaded:
   it clears map `+0x270` (`0x140cba360`), then calls `0x140cae1c0(owner, [owner+0x2C8])`
   first, then walks the `.ifo` dummy vector `[owner+0x2B0]..[owner+0x2B8]`
   (`0x140cac10d..0x140cac132`) calling `0x140cabe00` on each dummy. Both adders use
   `0x1400559e0` with the 11-character set `"0123456789_"` (`0x140cabe3f..55`,
   `0x140cae229..3f`) to strip trailing digits and underscores: the group key is the
   name up to its last character not in that set (so `turret`, `turret0`, `turret_1`,
   `turret_01`, `turret__` all join group `"turret"`). `0x140cae1c0` appends the node's
   own dummies `[node+0x38]..[node+0x40]` in vector order, then recurses into children
   `[node+0x20]..[node+0x28]` in order (depth-first). Consequently the query order is:
   **`.fc` tree dummies (own first, then children) in file order, followed by `.ifo`
   `<Dummy>` entries in `.ifo` document order**, filtered to the stripped key `"turret"`.
5. Asset side and leftovers (`0x1418e69f0`): global `[0x1462DA330]` slot `+0x18` is
   called with `edx = r8d` (`0x1418e6a7e..8a`, `0x1418e6a88`), its result is passed to
   `0x14200de90`, which returns a structure whose turret vector is at `+0x30..+0x38`
   with **0x10-byte entries** (`0x1418e6aab..b3 sar rcx,4`), each entry's first dword
   being the turret/TurretCfg id (`0x1418e6bdd mov eax,[r14+r12]` -> output `+0`).
   The count is capped to the smaller of dummy count `ebx` and turret count `ecx`
   (`0x1418e6ab7 cmp ecx,ebx; 0x1418e6abb cmovl ebx,ecx`); the loop
   `0x1418e6b00..0x1418e6e35` advances the dummy record by **0x2C** (`0x1418e6e1f`) and
   the asset turret entry by **0x10** (`0x1418e6e14`), pairing index `i` with index `i`
   and copying the dummy's position data into output record +0x20..+0x2C
   (`0x1418e6c19..c3c`). If turrets exceed dummies, the extra turrets are simply never
   visited; if dummies exceed turrets, the remaining dummies stay unused; when either
   count is 0 the loop is skipped (`0x1418e6acf..d2 jle 0x1418e6e44`). No search,
   wrap, name check or numeric sorting exists anywhere in the loop.
6. The old note in `assets-and-packages.md` had the two strides swapped: dummy record
   = 0x2C, asset turret entry = 0x10 (confirmed by the count `>>4` at `0x1418e6ab3`
   and the loop increments above).

**Viewer impact (`rust/files/src/mounts.rs` `turrets`, line 232).** The "i-th TurretCfg
on the i-th turret dummy" guess is the engine rule. Two details in the viewer are not
the engine's: (a) the engine group order puts `.fc` dummies before `.ifo` dummies and
uses the exact lowercase key `"turret"` (byte-exact), while `mounts.rs::dummies` reads
only `.ifo` order and `is_wanted` strips digits/`_` case-insensitively; (b) when several
assets share one `.cfg`, the engine creates turrets from the **placed asset's own**
attacker data/variation, whereas `turrets()` picks the asset with most turrets in the
CFG folder (a viewer convenience, not an engine choice). Anno 117 has no `"turret"`
text/turret dummy pairing: its guns (Catapult, Scorpion, Archers, …) are ship modules
placed on `ShipModuleOwner` places by the module placement rules, see
`docs/anno117/engine/runtime/ANNO117-SHIP-MODULES.md` and
`docs/shared/fixes/assets-and-packages.md` (2026-12-23).

## Job 73: which guns a skin of a ship gets (2026-12-27, installed Anno 1800 exe + shipped files, raw `code`)

- **(a) Function that makes the turrets and from which asset each `TurretCfg` is taken with a skin on.** Maker `rdgs::CPropertyAttacker::CreateTurrets` **`0x140cff840`** (called by state handler `0x140cf8720` for states 0/1/3 at `0x140cf8735`): owner = `[CPropertyAttacker+8]` (`0x140cff9ac 49 8B 56 08 mov rdx,[r14+8]`), ship asset GUID = `[owner+8]` (`0x140cff9b0 44 8B 62 08 mov r12d,[rdx+8]`), hull variation/object-info pointer = `[owner+0x30]` (`0x140cff9b4 4C 8B 7A 30 mov r15,[rdx+30h]`; if 0 returns at `0x140cff9bb je 0x140cffa9a`). It allocates a 0x1A8-byte turret block and calls **`0x1418e69f0(block, owner+0x30, owner+8)`** at `0x140cffa92` (`0x140cffa89 r8d=r12d`, `0x140cffa8c rdx=r15`). `0x1418e69f0` gets the asset record via `[0x1462da330]` slot +0x18 with `edx=asset GUID` (`0x1418e6a7e..8a`), calls `0x14200de90` at `0x1418e6a99` -> component 316 (`Attacker`) of that asset; turret vector `[comp+0x30..+0x38]` stride 0x10, path string at entry+8 (`0x1418e6c73`, wstring `0x1418e6c90`, looked up via `0x140ca5e10` at `0x1418e6ce2`). Model loading/spawning is **`0x1418e6f70`** (called by state 3 of `0x140cf8490` at `0x140cf86e2..ef`): same owner asset-GUID lookup (`0x1418e6f8d mov rcx,[0x1462da330]`, `0x1418e6f94 8B 52 08 mov edx,[rdx+8]`, `0x1418e6f9a call [rax+18h]`, `0x1418e6fb1 call 0x14200de90`), path pointer `[comp+0x30]+entry+8` (`0x1418e721e 48 8B 40 30`, `0x1418e7222 48 8B 5C 03 08`), passed unchanged at `0x1418e7255`/`0x1418e725a call 0x141c587d0`. **Each `TurretCfg` comes from the placed ship own asset (WarShip asset), never from the Skin asset:** a `Skin` asset (Template `Skin`, e.g. 642/24322/133344/133376) has only Standard, Skin, Locked, Text and no Attacker; the skin enters only through `0x140ca60e0` -> `0x140ab28d0` (`0x140ca61a7`) resolving `Object/Skins/SkinList` -> skin asset `SkinVariations`, and `0x140ca71d0` (`0x140ca71f5`) producing `[owner+0x30]` (hull variation via `0x140c18810`). So the skin changes which hull CFG/IFO supplies the `turret` dummies, not the Attacker component. Data proof: 100442 and 7076 share skins 642/24322, yet 100442 has `battle_cruiser_turret_01.cfg` x3 and 7076 has `pyro_ship_02_turret_back.cfg` x2 + `armor_piercing_cannon.cfg` x1.
  - **confirmed 2026-12-27 (checks, read again in today's exe):** `0x140cff9ac`..`9b8`, `0x140cffa89`..`92`, `0x1418e6a7e`..`a99`, `0x1418e6f8d`..`6fb1`, and the two states that call them (`0x140cf8735`, `0x140cf86ef`). Files: `TurretCfg` stands in no asset of the kind `Skin` (96 places in `assets.xml`: HarborBuildingAttacker, WarShip, HarborWarehouse7, ScannerObject, WarAirShip, QuestObjectHarborBuildingAttacker, 24 without a kind).
- **(b) Path for a skin: taken as it stands, no rewrite branch.** The exe has no `"battle_cruiser_turret_01.cfg"` string. `0x1418e6f70` builds only a 16-byte {ptr,len} string view from the attacker entry (`0x1418e7102 4A 8B 4C 03 08 mov rcx,[rbx+r8+8]`, length scan `0x1418e710c..11b`, `0x1418e7140 E8 CB EC 3B FF call 0x140ca5e10`), and passes the same unchanged pointer `rbx` as cfg string at `0x1418e7255 48 89 5C 24 20 mov [rsp+20h],rbx` / `0x1418e725a E8 71 15 37 00 call 0x141c587d0`. `0x1418e69f0` copies the raw string (`0x1418e6c90`) and calls `0x140ca5e10` at `0x1418e6ce2`; neither checks skin GUID/index or hull cfg path. Property reader `0x14206b710` stores the XML string verbatim (`0x14206baa7/bab4` descend `"Turrets"`, `0x14206bf5d lea rdx,[0x1452b20a0] ; "TurretCfg"`, `0x14206bf67 call 0x1420a1800` into entry+8). Skin-folder files `data/cdlc05/graphics/vehicles/battle_cruiser_2070/battle_cruiser_turret_01.cfg` (skin 642) and `data/eoy21/graphics/vehicles/battlecruiser/battle_cruiser_turret_01.cfg` (skin 24322), plus `_02`, exist but **no asset names them** (0 `TurretCfg` paths with cdlc05/eoy21/battle_cruiser_2070/battlecruiser; `1800 about battle_cruiser_turret_01.cfg` finds 6 refs, all the base path: 100442 x3 + 102644 x3); they are never loaded by the turret path (dev leftovers; eoy21 copy even points to unshipped `test_data/graphics/dummy/janrike/eoy21/battlecruiser/maps/battle_cruiser_2million_*.psd`). On every skin, 100442 turrets resolve to base `data/graphics/vehicle/battle_cruiser/battle_cruiser_turret_01.cfg`.
  - **confirmed 2026-12-27 (checks):** `0x1418e7102`..`7140` and `0x1418e7222`..`725a` hand on the string of the entry as it is. More than that: `0x140ca5e10` is given only its manager and that string and looks it up in a map (`0x140ca5e90`), so no skin can come into it there. The exe has no text `battle_cruiser_turret`. Not read again: the insides of the six turret `.cfg` files (last point below).
- **(c) Which dummy of the hull `.ifo` gets the Nth turret: index/order only, not by parsing N from `turret_N`.** A dummy joins group `"turret"` when its name with trailing characters in `"0123456789_"` cut off is exactly `"turret"` (byte key): `0x1400559e0` with set `0x145112a00` (calls `0x140cabe48`/`0x140cae232`, length 11), key hash `0x140cba710`/map `0x140cace80`; group order `.fc` tree dummies first (`0x140cae1c0`: own `+0x38`, then children `+0x20`), then `.ifo` `<Dummy>` entries in document order (`0x140cabe00`); builder `0x140cac0e0`; query `0x140cac9e0` with arg5=0 (`0x1418e6a5d 40 88 74 24 20 mov [rsp+20h],sil`) takes unsorted path `0x140caca50 cmp byte [rbp+7Fh],r12b / 0x140caca54 je 0x140caccce`; count capped to `min(asset turret count, dummy count)` at `0x1418e6ab7 3B CB cmp ecx,ebx` / `0x1418e6ab9 74 03` / `0x1418e6abb 0F 4C D9 cmovl ebx,ecx`; pairing loop `0x1418e6b00..0x1418e6e35` walks asset entry i (stride `0x1418e6e14 add r14,10h`, dword 0 = TurretCfg id at `0x1418e6bdd`) and dummy output record i (stride `0x1418e6e1f add [rbp+4A8h],2Ch`, position copied to record `+0x20..+0x2C`), index against index, no name/number check (only string in function is `"turret"` at `0x1418e6a3e lea rax,[0x14519f2b8]`, length 6 at `0x1418e6a4a`). Excess turrets are never spawned, extra dummies unused, zero count skips loop. Shipped hull `.ifo`s (base, cdlc05, eoy21, cdlc04 skinpack_ships_01/02, dlc05 battle_cruiser_02) each have exactly three members `turret_0`, `turret_1`, `turret_2` in document order (base lines 99/118/137, positions 2.183117/1.300817/0.008972526, 3.466894/1.144441/0.008972526, -3.476551/1.299314/0.014386); names and document order coincide, but the engine pairs by group index. (The earlier section above holds; its old wording "attacker data / count" is marked WRONG in place.)
  - **confirmed 2026-12-27 (checks):** the smaller of the two counts (`0x1418e6ab7`..`abb`), both lists stepped together (`0x1418e6e14`, `0x1418e6e1f`), the unsorted way (`0x140caca54`). An entry without a file keeps its place and gets nothing (`0x1418e6c06`..`c13`). Not read again: how the group is built (`0x140cac0e0`, `0x140cabe00`, `0x140cae1c0`).
- **Shipped files (job 73, data evidence):** 100442 Battle Cruiser (`assets.xml` line 604627, `assetspc.xml` 369925; Template WarShip; `Object > Variations > Item > Filename` `data/graphics/vehicle/battle_cruiser/battle_cruiser.cfg`; `Object > Skins` DefaultSkinName 100442, DefaultSkinCategoryName 7312, SkinList 5 items in order **80142, 133344, 133376, 642, 24322**; `Attacker`: ShootingTracking TurretFixed, BaseDamage 280, ReloadTime 70, AttackRange 84, LineOfSightRange 100, ProjectileAsset 102033, MuzzleEffectAsset 102228; `Attacker > Turrets` 3 Items, each `TurnSpan 300` and `TurretCfg data/graphics/vehicle/battle_cruiser/battle_cruiser_turret_01.cfg` at `assets.xml` 604732/604736/604740 and `assetspc.xml` 370028/370032/370036 — all base folder). `battle_cruiser_turret_01.cfg` named 6x in `assets.xml` (100442 x3 + ScannerObject 102644 x3 at 615969/615973/615977) and 6x in `assetspc.xml`; `_02` 0x in all four files. 7076 Siege Cruiser (`assets.xml` 605916) is WarShip with base `battle_cruiser.cfg`, same 5-item SkinList incl. 642, turrets `pyro_ship_02_turret_back.cfg`, `armor_piercing_cannon.cfg`, `pyro_ship_02_turret_back.cfg`; absent from `assetspc.xml`. Templates: `Skin` (templates.xml 7955, templatespc 7623) has Standard, Skin, Locked (Scope Account), Text; `WarShip` template (6692) has Attacker defaults (ProjectileAsset 100501, TurretExplosionEffectAsset 101994) but no Turrets; only template with `TurretCfg` is HarborWarehouse7 (37039). Skin 642 (`assets.xml` 2689149/2689152, `assetspc.xml` 4168521) = Template Skin, Name AnnoversatySkin Type01 Cruiser, SkinName 638, SkinDescription 639, `SkinVariations > Item > FileName` `data/cdlc05/graphics/vehicles/battle_cruiser_2070/battle_cruiser_2070_01.cfg`, Locked/DefaultLockedState 0; named by 100442 SkinList (604652), 7076 SkinList (605941), GlobalBalancing asset 2001270 `UnlockAssetsOnAccountLoaded > GUIDToUnlock 642` (741084). All 5 skins: 80142 CommandoSkin Battle Cruiser -> `data/dlc05/graphics/vehicle/battle_cruiser_02/battle_cruiser_02.cfg` (no own turret cfg); 133344 Skin Type01 Cruiser -> `data/cdlc04/graphics/vehicles/skinpack_ships_01/battle_cruiser/battle_cruiser.cfg` (none); 133376 Skin Type02 Cruiser -> skinpack_ships_02 (none); 642 -> `battle_cruiser_2070/battle_cruiser_2070_01.cfg` (own `battle_cruiser_turret_01.cfg/.ifo/.bfg` and `_02`); 24322 eoy21_battlecruiser -> `data/eoy21/graphics/vehicles/battlecruiser/battle_cruiser.cfg` (own `_01` and `_02` cfg/ifo/bfg). There is no asset GUID 2070 ("2070" is only folder/icon suffix); eoy21 skin GUID is 24322. All six turret cfg files (base/cdlc05/eoy21 x 01/02) are visual model cfgs only: ConfigType MAIN x1, MODEL x1, ORIENTATION_TRANSFORM x1, VISIBILITY_TRANSFORM x1, MATERIAL x1, ANIMATION x2, SEQUENCE x4; no GUN/ATTACHMENT ConfigType or dummy names; mesh/anims always base folder (`data\graphics\vehicle\battle_cruiser\rdm\battle_cruiser_turret_lod0.rdm`, `shoot_turret_01.rdm` Scale 0.3, `turret_idle.rdm`; `_02`: `battle_cruiser_turretb_lod0.rdm`, `shoot_turret_02.rdm` Scale 0.4, `turret_idle02.rdm`); textures .psd paths (cdlc05 maps exist; eoy21 points to unshipped `test_data/dummy/janrike/eoy21/battlecruiser/maps/battle_cruiser_2million_*`). Dummy names live in the turret `.ifo`, not the cfg: `_01` has `shootTurret_0`/`shootTurret_1`, `_02` has `shoot_2`/`shoot_3`; eoy21 `_01` bbox center x differs (0.4007611 vs 0.3826947).
- **Viewer impact (`rust/files/src/mounts.rs`):** `add_turrets` maps each asset's turret list to the asset's own cfg files; `on()` looks up `self.turrets.get(&cfg)` by the placed hull cfg. A skinned ship uses the skin hull cfg (e.g. `.../battle_cruiser_2070_01.cfg`), for which no ship asset lists turrets, while the engine reads the same WarShip asset's `Attacker` turrets regardless of skin and resolves the base-path `TurretCfg` as-is. Fix belongs to files helper; not changed here.
  - **Out of date, 2026-12-27 (checks):** built since then in `rust/files/src/turrets_1800.rs` (commit 48fc12a): a skin has the turrets of its ship. Two ships can share a skin (100442 and 7076 share 642) and have other guns; which of them is shown is our own choice (the first that lists it), and the log says so.

## Cut-out holes and gated parts (job 23, PROVEN, installed exe, 2026-12-26)

- **The CutOut pass draws ordinary model parts.** Pass `#5` `0xb` `"CutOut (Z Pre-Pass)"`
  (`0x141C39350` -> `0x141ED5410`) requests pass mask `0x40` from the model renderer:
  `0x141ED557F` `BA 40 00 00 00` (`mov edx,40h`), `0x141ED5587` call `0x141F1DFF0` with the view
  mask and callback `0x141ED6BA0`; `CutOut Shadow` (`0x141ED55C0`) uses the same model pass in its
  own mode. `0x141F1E100` draws exactly the entries of that pass (`0x141F2A730` / `0x141F2A910`).
- **Pass lists are rebuilt each picture with two masks** (`0x141E0A2E0`): per visible object it asks
  interface `+0x48` slot `+0x18` (`0x141452300`, returns object pass mask `[obj+0x90]`) and tests
  the pass bucket at `0x141E0A387` `85 45 00` (`test [rbp],eax`); per part it asks slot `+0x20`
  (`0x141CAB7B0`) and tests `0x141E0A3BF` `85 45 08` (`test [rbp+8],eax`). `0x141CAB7B0`: ShaderID 4
  or 5 (`ecx = [part+0x40]`, compares at `0x141CAB8B4..BC` -> `0x141CAB8ED`) returns `0x40`
  (`0xC0` when object mask `& 0x2070 != 0`, `0x141CAB8ED..0x141CAB902`), so exactly CutOut material
  parts enter the mask `0x40` bucket.
- **Condition gate `0x141CCA420`: `Conditions` vs state.** It loads `[config+0x10]+0x18`
  (`0x141CCA424..434`); if zero -> returns true. Else `test dword ptr [rdx+34h],r8d` at
  `0x141CCA43A` (`74 1E` -> miss). Match: sets node byte `+0x18` bit 0, calls vfunc
  `[node.vtable+0xD8]` with `dl=1` (`0x141CCA444..451`), returns true; miss: clears bit 0, calls
  vfunc +0xD8 with `dl=0` (`0x141CCA45E..475`), returns false. `VISIBILITY_TRANSFORM` runtime
  `0x141CCB080` calls the gate at `0x141CCB0BA`, moves its fade `[node+0x20]` toward 1 or 0 by
  `AnimationTime` (`0x141CCB0F9..157`), and ends at `0x141CCA4A0` with `dl = fade > 0`
  (`0x141CCB24A..26F`).
- **Why no hole:** model colour alpha reaches `model_cutout.fx` `vsCutOutMarkStencil`/`vsCutOutSetDepth`
  as `output.Alpha = GetObjectColor(modelConstant).a` (`model_cutout.fx:143`, `:170`); `psCutOut`
  dithers `saturate(alpha - 0.5) * 2` (`model_cutout.fx`), so at alpha 0 (`fade = 0`) every
  fragment is clipped: no stencil mark, no z write, no hole. Also the conditions gate runs at the
  start of the per-class virtual methods (12 callers listed at `0x141CCA420`, e.g. `0x141CB7CB0`
  `0x141CB7D15..D1C` returns immediately when false); `0x141CBF0E0` ORs `[config+0x10]+0x20` into
  `[rdx+0x30]` only after the gate passes (`0x141CBF0F0..105`).
- Shipped files: no 1800 `.cfg` has a CutOut part that waits for a condition (0 of 398 cut
  objects); Anno 117 has two ships. See `docs/shared/fixes/rendering-and-materials.md` E24.

## A sequence without animation, and a model without joints (job 36, 2026-12-26, PROVEN in installed Anno1800.exe)

**Built (2026-12-27, `rust/app/src/figure.rs`, `Reads::rests`):** a clip counts in Anno 1800 only if it binds a joint of the model (`Skeleton::bind`), and a sequence without clips draws none of the models that sequences name (`files/src/sequence.rs`, `puts_away`). Checked again in the exe: 0x1423a8b14, 0x1423a8b1c, 0x141dbc7f5, 0x141cc7a9e, 0x141caa636. Counted in the shipped files: of 29,022 clips that sequences give to models 4 move no joint (`animal_handler_colony_02_01_var_2_back_running.cfg`, sequences 1000, 1001, 2000; `dam_construction_site_2.cfg`, sequence 5102), all because no name of a joint is in both; no model lacks joints. No file opens with an empty sequence, 94 have one among others.

Read with `anno_research 1800 code/short/refs`; addresses are the installed `Anno1800.exe`.

### (a) A model without joints, named by an animation in the sequence: the animation does NOT count, and the model is NOT drawn

- **Where the count sits:** each MODEL node of a CFG carries its clip-use counter at node `+0x38` object, byte
  `+0x40` (ANIMATION-MAP, "Held models and running clips"; setup `0x141cc10d0` sets every MODEL to 0xFF, then sets
  0 for every MODEL named by a type-0 element of any SEQUENCE; the type-0 clip start `0x141dbc620` increments it; stop
  `0x141dbc550` decrements it).
- **Clip start needs a model with joints:** `0x141dbc620(node, element)` resolves ModelID → ANIMATION entry `t5`, requires
  `t6 = [t5+0x40]` (loaded clip data) non-null, `f[t5+0x3c]` (Scale) non-zero, `b[t6+0x10] & 1`, `q[r1+0x60]` (the
  model's animation instance) and `q[t6+8]` non-null (0x141dbc73c..756), then calls `0x142398460`. The animation
  instance is made in `0x141cabb40` from the model's animation vector (`config+0xb8..+0xc0` non-empty, 0x141cabb5b..)
  and `[LOD+0x38]` (0x141cabb86..); `0x1423997f0` sizes per-joint pose records from `[LOD+0x38]+0x90..+0x98` (8-byte
  pointers = joints; `([arg2+0x98]-[arg2+0x90])>>3`, 0x1423998fe..).
- `0x142398460` → `0x142398730(manager, clipSkeleton=[clip+8], modelMesh=[instance+0x10]=[LOD+0x38], ...)` →
  `0x1423a8ac0(clipSkeleton, modelMesh)`. `0x1423a8ac0` returns 0 at once when the clip skeleton has no tracks
  (`([arg1+0xb0]-[arg1+0xa8])>>3 == 0`, `0x1423a8b14`) **or the model has no joints**
  (`([arg2+0x98]-[arg2+0x90])>>3 == 0`, `0x1423a8b1c`; both jump to `0x1423a909d` return 0).
- Then `0x142398730` returns 0, `0x142398460` returns 0, `0x141dbc620` goes to `0x141dbc7ef` (`[event+0x18]=0`,
  returns false) and never reaches the `+1` call (`0x141dbc7de..e8`). The counter stays 0.
- **Draw test:** `0x141caa610` at `0x141caa636 80 79 40 00 cmp byte [rcx+40h],0`, `0x141caa642 41 0F 97 C1 seta r9b`,
  `0x141caa649` calls `0x141c9b1e0(node, ..., r9b = count>0)`. `0x141c9b1e0` returns false when `count == 0` unless
  bit 1 of the engine flag word `[0x1462d7748]+0x310` is set (`0x141c9b212..229`; bit 2 then tints the model red,
  `0x141c9b2a7..ae`) — a debug-like global flag, not normal rendering — so `0x141caa650 je 0x141cab2dd` leaves the
  node out.
- **Answer (a) 1800:** an animation named for a model with no joints cannot start, so it does not count; the model is
  not drawn for that sequence (and stays hidden while that sequence is the one playing), because its counter stays 0.
  A model that no sequence of its CFG names keeps 0xFF and is always drawn.

### (b) A placed object whose sequence is empty (or unset): the render player does not substitute; activation chooses the idle sequence when the current id is not in the map

- **Player starts exactly the id it is given, no content test:** `0x141cc1370(player, sequenceId, offset, speed, ...)`
  walks the player's active children for a node whose slot +8 returns 10 (SEQUENCE) and `[config+0x18] == sequenceId`
  (`0x141cc13cb..13e2`, `0x141cc1460..1484`); for the one found it calls `0x141cc1d50` (fills start `+0x20`, end
  `+0x24 = 0x7ffffffe`, speed `+0x2c = caller * config Speed(+0x24)`, weight scale `+0x30`, words `+0x28/+0x2a`,
  times; no look at Track/Element count). Missing id → returns false, nothing starts.
- **Tick of an empty sequence:** `0x141dbb960` + event loop `0x141dbc1d0` only dispatch elements in the node's event
  map `+0x48` (built by SEQUENCE finalize `0x141cc9800`; empty SEQUENCE → empty map). For a non-looped sequence the
  time is clamped to `duration - 0.001` only when `duration > 0` (`0x141dbba5d..6e`); with `duration == 0` local time
  is set to 0 (`0x141dbbaa6 i[arg1+0x3c]=0`). No type-0 clip starts, so no counter is incremented; no other sequence is
  started by the player.
- **What is drawn then:** every MODEL named by any sequence of the CFG was reset to 0 at setup (`0x141cc10d0` sets
  all to 0xFF; `0x141cc7980` at `0x141cc7a91..a9e` sets named MODELs to 0); with no clip started they stay 0 →
  hidden by `0x141caa610`/`0x141c9b1e0`. A MODEL no sequence of the CFG names keeps 0xFF (the +1 clamps at 0xFF,
  `0x141dbc7e2..e8`) → always drawn. So a cfg whose sequences name no animation draws none of its models that are
  named by a sequence; models no sequence names still show.
- **Who chooses another sequence (activation):** `0x141069cf0(obj)` runs at draw-object creation from `0x141066ea0`
  (call at `0x1410670ab`, after OBJECT_CREATE opcode `0x45` and the mode byte `+0x2C`):
  1. Idle: if IdleSequenceID (state block `+0x10`) is not in the cfg's sequence map (`0x140ca88c0`), it looks up the
     asset component (`0x14200f490` from object description) and reads
     `[0x1462da328] + (signed short [asset+0x16])*4 + 0xea0` (`0x141069d43..5d`); if that id is in the map it uses it
     (`0x141069d74..8c`); else if the map is non-empty it takes the first node's key (`rax=[rbx+0x30]; rcx=[rax];
     if rcx != rax; edx=[rcx+0x10]`, `0x141069d7d..89`); stores it with `0x141069570`.
  2. Current: if CurrentSequenceID (state block `+0x00`) is not in the map, IdleSequenceID is copied to Current and
     Dirty (`+0x14`) set to 1 (`0x141069d94..dc1`).
  3. If CurrentSequenceID != -1 and StartTime (block `+0x08`) equals the unset sentinel `0x1462c2ee0`: sequence info
     `0x140ca8820` gives duration/looped/speed; looped → StartTime = (clock+0x64) − rand(0,duration) (`0x141fa95d0`,
     `0x141069e14..6e`); else or no info → clock+0x64 (`0x141069e73..98`); set start (`0x141069500`); Play
     `0x1410692b0(obj, Current, StartTime, Speed)` at `0x141069ece` (writes block, sets dirty).
- **Answer (b) 1800:** a placed object whose stored CurrentSequenceID is absent or not a key of its cfg's sequence
  map DOES go on with another sequence at activation: IdleSequenceID — from the asset table `[0x1462da328]+0xea0+short
  (+0x16)*4` if present in the map, else the first node's key in the sequence map (hash-map list order, key at +0x10);
  if the map is empty or Idle stays -1, no sequence starts (models no sequence names show, never-named keep 0xFF).
  If CurrentSequenceID IS a valid map key whose SEQUENCE has no elements, that empty sequence is played and there is
  no fallback by content: nothing named by a sequence is drawn. Runtime change `0x141069150` accepts a new id only
  if it is in the map (`0x1410691bb..1c2`).

## Where a gun's projectile starts (job 39, 2026-12-27, PROVEN, installed Anno1800.exe)

**Built (2026-12-27, `rust/files/src/muzzles.rs`):** the two names and the letters left out at the end of a name are read from the exe (0x140cab4fb, 0x1418e6a3e, 0x140cabe48; checked again), upper and lower case count.

- A gun's launch point is a **static `.ifo` (or `.fc` DummyRoot) `<Dummy>`** named `shootFront`, `shootLeft`,
  `shootRight` or `shootTurret`; trailing digits and `_` are stripped into the group key (`0x1400559e0` with
  `"0123456789_"` at `0x145112a00`; map at object-info `+0x270`, FNV-1a `0x140cba710` + exact compare `0x1443d8d00`,
  case-sensitive). For this launch-point offset no RDM bone and no coordinate in `assets.xml` is read (`assets.xml` is
  read for `TurretCfg` and `ShootingTracking`).
- **Names and collection.** `0x140cab4a0` (called after `LoadFcFile` at `0x140ca7de8` / `0x140ca8723`) loops four
  groups: `shootFront` `0x1451127c0` (`0x140cab516` `48 8D 0D A3 72 46 04`), `shootLeft` `0x1451127d0`
  (`0x140cab50d` `48 8D 0D BC 72 46 04`), `shootRight` `0x1451127a0` (`0x140cab504` `48 8D 0D 95 72 46 04`),
  `shootTurret` `0x1451127b0` (`0x140cab4fb` `48 8D 0D AE 72 46 04`; loop compare `0x140cab658` `41 83 FE 04`). The
  string `shootTurret` has only this user (`refs` hit at `0x140cab4fe` inside the lea). Each Dummy's `<Position>`
  x,y,z (`+0x20/+0x24/+0x28`, written at `0x140cac1db` `F2 0F 11 47 20` and `0x140cac1e3` `89 47 28`) is copied as
  12 bytes into `CGUIDVariation` vectors **`+0x2D0` Front, `+0x2E8` Left, `+0x300` Right, `+0x318` Turret**
  (`0x140cab610` `48 83 06 0C`), sorted by `0x140ce1a60` (tolerant y-order: `|Δy|<0.2` at `0x14550d604`
  loaded at `0x140ce1b74`, tie-broken by x in branch `0x140ce1bb1` -> `0x140ce1cfc`).
  In the engine, lowercase `shootturret` matches nothing (byte-exact key; the viewer's own dummy lookup is
  case-insensitive, see Viewer impact); the group reader `0x140cad810(info,index,out)` takes index 0/1/2/3 from those
  vectors (`0x140cad81f..32`).
- **Shipped files.** `data/graphics/buildings/special/harbor_06/harbor_06_turret.ifo` has
  `<Dummy><Name>shootTurret_0</Name><Position><xf>1.328553</xf><yf>2.070457</yf><zf>-0.001056716</zf>`; its mount
  `turret_0` is in `harbor_06.ifo` at `1.744074, 0.5532259, -0.0001719594` (asset `1010524`, `assets.xml:515219`
  `TurretCfg` -> `harbor_06_turret.cfg`). `data/graphics/vehicle/battle_cruiser/battle_cruiser.ifo` has
  `turret_0..2`, `shootLeft_0`, `shootRight_0`; `data/graphics/vehicle/battle_cruiser/battle_cruiser_turret_01.ifo`
  has `shootTurret_0/1` (`1.213568, 0.31, 0.08617412` and `1.208177, 0.3093891, -0.088791`; copies in eoy21/cdlc04/
  cdlc05 match the base values). No lowercase `shootturret` in any shipped `.ifo`/`.fc`; shipped files do have
  `<Name>shoot_0..shoot_39</Name>` (e.g. `colonialist_ship.ifo`, `gun_boat_cannon_02.ifo`, `attraction_booth_02.fc`,
  group key `shoot`), but the exe has only the four `shootFront/Left/Right/Turret` strings, so `shoot_*` has no use
  found here.
- **How a shot chooses the group.** Launch-point builder `0x140cf9650`: info at `[attackerData+0x30]`
  (`0x140cf96a8`). `0x140cf96d3` `66 83 78 12 02` reads word `+0x12` of the attacker config object returned by
  `0x14200de90(r1)` (not `r1` directly); `0x14206b710` reads tag `ShootingTracking` (case-insensitive compare
  `0x140051370`) and stores table index 0=`Side`, 1=`Front`, 2=`TurretFixed` at `+0x12` (`0x14206ba01`; absent/
  `[NONE]` keeps the previous word).
  - `TurretFixed` (2): walks turret records `[attacker+0x10]` (count `+0x1A0`, stride `0x68`; with count <=4 the
    entries are inline in the container, entry begin/end pointers at `+8`/`+0x10`; only `[entry+0x61]!=0`), and for
    each 12-byte point in entry vector `+8..+0x10` computes `x' = x·cos θ − z·sin θ + entry[+0x20]`,
    `y' = y + entry[+0x24]`, `z' = x·sin θ + z·cos θ + entry[+0x28]`, `θ = entry[+0x34] + entry[+0x2C]`
    (`0x140cf9740..`). The entry vector comes from the turret cfg's `shootTurret` group: `0x1418e69f0` resolves the
    variation via `0x140ca5e10` (`0x1418e6ce2`) and calls `0x140cad810(info, 3, out)` at `0x1418e6d57`
    (`E8 B4 6A 3C FF`; `mov edx,3` `BA 03 00 00 00` at `0x1418e6d4f`), zero fallback `0x1418e6d7d..9c`.
  - Otherwise (Side/Front): side 0 -> index 1 `shootLeft`, side 1 -> index 2 `shootRight`, side 2 -> indices 0+1+2
    `shootFront`+`shootLeft`+`shootRight` (`0x140cf987a..0x140cf98d3`); an empty group falls back to `(0,0,0)`
    (`0x140cfc278..b1`).
- **Stored launch and world start.** `0x140cfbeb0` writes 0xA8-byte `ProjectileLaunchinformation` records at
  attacker `+0x68`; launch offset `+4/+8/+0xC` (`0x140cfcbf1` `F2 0F 11 85 84 00 00 00`, `0x140cfcbf9`; copies
  `0x140d70743`/`0x140d7074b`), record stride `0x140cfcdff` `49 81 45 70 A8 00 00 00` (`add qword [r13+70h],0A8h`).
  On due time `0x140cffdc0` -> `0x1413b5200` rotates record `+4/+8/+0xC` by attacker yaw (`+0x4C`; reads
  `0x1413b5309` `F3 0F 10 5E 0C`, `0x1413b5350`) and adds world base position: normally attacker
  `+0x40/+0x44/+0x48`, but conditional at `0x1413b52ad..0x1413b52d8` if `[attackerData+0x18] != 0` and vtbl slot 338
  returns non-null the base comes from `0x14106c3d0(r2,&s_118)`. It creates the object (`0x14088ae60` at
  `0x1413b56a3`) and `0x140d8dff0` stores the world start at `CPropertyProjectile+0xA0..+0xA8` (`0x140d8e03b`
  `F2 0F 11 81 A0 00 00 00`, `0x140d8e047` `89 81 A8 00 00 00`), the direction quaternion at `+0xAC..+0xB8`, and
  the target points at `+0x20..+0x34`.

**Viewer impact:** `rust/app/src/artillery.rs` uses `AT_MUZZLE="shootturret"` and `ON_TOWER="turret"`. Its `dummy()`
(`artillery.rs:186-190`) strips trailing digits/`_` and compares ASCII-case-insensitively, so it finds the same
`shootTurret_0`/`turret_0` dummies: **INFERRED before, now PROVEN, no visible change.** The engine names are
`shootTurret` (byte-exact/case-sensitive) on the turret model and `turret` on the hull; the viewer's case-insensitive
match is wider than the engine's. The 0.2 comparator constant `0x14550d604` in the sort `0x140ce1a60` is the same
float used by the lighting code.

## From which side a moving object goes forward (job 43, 2026-12-27, installed Anno1800.exe, PROVEN)

Anno 1800 only. All addresses and bytes below were checked in the installed `tools\Anno1800.exe`. Answer: a moving
object goes along its **local +X** axis; **no quarter is added** by the engine's heading/turning code; the object's
rotation is a yaw about **+Y** by `-yaw` (with an optional leaning roll about local **+X** from the `Walking`
property's runtime `Leaning`), where `yaw = atan2(dz, dx)` of the movement direction. No asset or template field
changes this forward axis or adds a quarter; the `Walking` property only supplies movement/leaning parameters.

### 43.1 Heading: `yaw = atan2(dz, dx)` from path points (PROVEN)

- `CPropertyWalking` path compile `0x141c07de0` calls the path planner **`0x141c17090`** at `0x141c0815d`
  (`e8 2e ef 00 00`), and the related planners `0x141c16820` (forced primitive) at `0x141c0811a` and `0x141c19920`
  (spline) at `0x141c080d2`. Way points are 12-byte `{float x; float y; float z;}` records (stride proved by
  `0x141c19920`: point 0 at `+0,+4,+8`, next at `+0xc,+0x10,+0x14`).
- **Planner heading (`0x141c17090`):** at **`0x141c17392`** (`e8 71 32 d8 02` = call `0x14499a608`, atan2) on
  `f[q[arg4] + 0x14] - f[q[arg4] + 8]` = `z1 - z0` and `f[q[arg4] + 0xc] - f[q[arg4]]` = `x1 - x0`, wrapped into
  `[0, 2π)` by `0x144b9bb0c` with `6.28318548` at `0x141c173a4`: **`yaw = wrap(atan2(z1 - z0, x1 - x0))`**.
  `0x141c174ca` calls the same `0x14499a608` on the direction to the next point; `0x141c19920` at
  `0x141c19bcb` (`e8 38 0a d8 02`) computes the first leg's heading the same way from `+0xc/+0x14` to
  `+0x18/+0x20` (atan2 of `dz, dx`).
- The feedback actor path planner is this same `0x141c17090` (also the compiler for `.fc` walks; see
  `docs/shared/engine/feedback-actors-timing.md` §5.2/§5.6 and `docs/shared/fixes/animation-and-feedback.md`
  line 111), so `.fc`-driven people, animals and small ships use the same heading convention.

### 43.2 From path yaw to the object's transform (PROVEN)

- **`CPropertyWalking` tick `0x140ddbc40`** reads the movement state at `q[arg1 + 0x30]`: position
  `d[state + 0x50]` and `i[state + 0x58]`, yaw `f[state + 0x6c]` (`0x140ddbca6..0x140ddbcb8`), and calls
  **`rdgs::CGameObject::Move` `0x140c12940`** at **`0x140ddbcd1`** (`e8 6a 6c e3 ff`) with
  `(owner, &pos, &yaw, flags, 1, 3)`.
- `CGameObject::Move` calls **`SetPositionAndDirection` `0x140c18f40`** at **`0x140c12d4a`** (`e8 f1 61 00 00`);
  the yaw is loaded into `xmm2` at `0x140c12d3f` (`f3 41 0f 10 17`) and passed as `farg3` through
  `0x140c12d44..4a`.
- `SetPositionAndDirection` stores the position and calls `SetDirection`: `movsd [rdi+40h],xmm0`
  (`0x140c193b4`, x and y), `mov [rdi+48h],eax` (`0x140c193bc`, z), then
  **`0x140c193cd` `e8 9e 00 00 00` call `0x140c19470`**.
- **`rdgs::CGameObject::SetDirection` `0x140c19470`** stores the yaw at object **`+0x4c`**:
  `0x140c19583 f3 0f 11 77 4c movss [rdi+4Ch],xmm6`. If the object has properties (`q[obj+0x18] != 0`), it
  fetches component **0x152 = 338 (Mesh)** (`0x140c19592 mov edx,152h`, `0x140c1959e ff 50 18 call [rax+18h]`)
  and calls **`0x141065bb0(mesh)`** at `0x140c195a9` (`e8 02 c6 44 00`).
- **`0x141065bb0`** computes a quaternion with **`0x14106d9e0`** (`0x141065bcf e8 0c 7e 00 00`) and writes its
  16 bytes into the Mesh component's rotation at **`mesh+0x30`**: `0x141065bd9 0f 11 43 30 movups [rbx+30h],xmm0`.
  `0x1410663d0` copies mesh `+0x30` into the placement record `+0x0c` (`0x141066447`) and the render object
  copies that into its 0x40-byte state (`state+0x0c`; see `ANNO1800-04-RDM-MESH-SKELETON.md` lines 725-734).
  Thus this quaternion is what turns the drawn object.

### 43.3 Rotation formula: local +X on the way, +Y yaw, optional +X lean (PROVEN)

- **`0x14106d9e0(mesh, &q)`** gets the owner from `mesh+8`, then fetches owner component **0x16F = 367
  (`Walking`)** (`0x14106d9fe ba 6f 01 00 00 mov edx,16Fh`; property table slot `0x145f0ac88` → `0x1450dc220`
  `"Walking"`). If the component, its `q[+0x30]` and byte `[+0x29]` are non-zero, it reads
  `lean = f[q[comp+0x30] + 0x18]` at `0x14106da61`; otherwise `lean = 0`. This is the movement state's
  **`Leaning`** field (serialized as `"Leaning"` at state `+0x18` by `0x141c08eb0`; see
  `ANNO1800-FEEDBACK-MAP.md` §20.6).
- It reads **`yaw = f[owner + 0x4c]`** at `0x14106da81` (`f3 0f 10 78 4c`). Both angles are halved with
  `mulss [0x14550d700]` (0.5) at `0x14106da67` (lean) and `0x14106da86` (yaw). Cos/sin calls are at
  `0x14106da74` (cos lean/2), `0x14106da91` (cos yaw/2), `0x14106da9d` (cos 0 = 1), `0x14106daa9` (sin lean/2),
  `0x14106dab5` (sin yaw/2), `0x14106dac0` (sin 0 = 0).
- Stores: `q.x` at `0x14106db5f f3 0f 11 17`, `q.y` at `0x14106db68 f3 0f 11 4f 04`, `q.z` at
  `0x14106db4f f3 44 0f 11 4f 08`, `q.w` at `0x14106db63 f3 0f 11 6f 0c`. Expanded result for `y = yaw`,
  `l = lean`:

  ```text
  qx = -cos(y/2) * sin(l/2)
  qy = -sin(y/2) * cos(l/2)
  qz = -sin(y/2) * sin(l/2)
  qw =  cos(y/2) * cos(l/2)
  ```

  This is the product of a rotation about **+Y by `-y`** and a rotation about **+X by `-l`** (`Ry(-y)·Rx(-l)`).
  With no lean (`l = 0`): **`q = (0, -sin(y/2), 0, cos(y/2))`**.
- That quaternion agrees with the engine's own yaw transform (proved for dummies in
  `ANNO1800-FILE-TYPE-ENGINE-MAP.md` line 818, `0x140ed6140`/`0x140ed69a0`): for yaw `a`,
  `x' = x cos a - z sin a + ox`, `z' = z cos a + x sin a + oz`. The local axis `(1,0,0)` therefore maps to
  **`(cos a, 0, sin a)`**. Feeding `a = atan2(dz, dx)` gives `(cos a, sin a) = (dx, dz) / length`:
  **local +X lies on the way**. Yaw 0 is the identity quaternion; no quarter-turn constant or added angle is
  present in `0x14106d9e0` or in the planning step (besides the explicit `TurnAngle`/`TurnToDummy` of turn
  elements, which is user-authored turning, not a model-orientation offset).

**Check with headings put in (lean = 0):**

| movement `(dx, dz)` | `yaw = atan2(dz, dx)` | quaternion `(x, y, z, w)` | image of local +X |
|---|---:|---|---|
| `(1, 0)` (+X) | `0` | `(0, 0, 0, 1)` | `(1, 0, 0)` |
| `(0, 1)` (+Z) | `π/2 = 1.57079633` | `(0, -0.70710678, 0, 0.70710678)` | `(0, 0, 1)` |
| `(-1, 0)` (−X) | `π = 3.14159265` | `(0, -1, 0, ≈0)` | `(-1, 0, 0)` |
| `(1, 1)/√2` | `π/4 = 0.78539816` | `(0, -0.38268343, 0, 0.92387953)` | `(0.70710678, 0, 0.70710678)` |

### 43.4 Ships, wagons, people, animals; can an asset or a template change it? (PROVEN)

- **Who uses this path.** In shipped `templates.xml` (1,532 templates) 30 templates carry `<Walking>` — among
  them `TradeShip`, `WarShip`, `AirShip`, `EventTradeShip`, `DivingBellShip`, `IceFloeDestroyer`,
  `FeedbackVehicle`, `FeedbackVehiclePatrol`, `FeedbackVehicleWithTrailer`, `SimpleVehicle`, `QuestVehicle`,
  `TradeFeedbackVehicle`, `Inhabitant`, `LandSpy`, `Painter`, `LandAnimal`, `ThreeHeadedAnimal`, `Bird`, `Fish`;
  3 carry `<AnimalBase>` (`Herd`, `Flock`, `FishShoal`); 1 carries `<TrafficFeedbackUnit>`. The `Walking`
  component is property id **367 = 0x16F** (name `0x1450dc220` `"Walking"`, table slot `0x145f0ac88`, reader
  `0x142126d40` per `ANNO1800-FEEDBACK-MAP.md` §20.6). All `Walking` objects (player ships, land vehicles,
  people and land animals) go through the same `CPropertyWalking` → `CGameObject::Move` → `SetDirection` →
  `0x14106d9e0` chain above; `.fc` feedback actors and animals use the same `0x141c17090` planner and +X
  convention. **Ships, wagons/pulled vehicles and people therefore share the same forward axis and formula.**
- **Street-life `TrafficFeedbackUnit` (ambient people/vehicles/trailers):** its template inserts property 393
  (`TrafficFeedbackUnit`); assets carry only `UnitType`/`CfgPath` (e.g. FishingBoat GUID 141661) and have **no**
  `Walking`/`ForwardSpeed`; they are spawned by `0x140c05300`/`0x140c0ab40` as render command 0x45 records driven
  by feedback/unit simulation (`ANNO1800-FEEDBACK-MAP.md` lines 545-568; `ANNO1800-ANIMATION-SELECTION.md`
  lines 181-187). Their own path heading was not traced to a function in this job (UNKNOWN); the `.fc`/feedback
  actor paths that use `0x141c17090` use the proven +X convention.
- **Asset/template effect.** The shipped `properties.xml` `<Walking>` block (lines 2489-2523) holds only movement
  parameters: `WalkSequence`, `IdleSequence2`, `ShortenSailsAfter`, `DiscoverRadius`, `PathPlannerLayer`,
  `TurnAroundRadius`, `Acceleration`, `Deceleration`, `TurnRadius`, `TurnSpeed`, `TurnSpeedInPlace`,
  `TurnDeceleration`, `TurnMovement`, `LeaningSpeed`, `LeaningDamping`, `ForwardSpeed`,
  `WindMinSlowdownFactor`, `WindSlowdownEffectOnTurningSpeed`, `WindMaxSpeedupFactor`,
  `WindSpeedupEffectOnTurningSpeed`, `CargoThreshold`, `CargoStartFactor`, `CargoFullFactor`,
  `DamageThreshold`, `DamageStartFactor`, `DamageFullFactor`, `MinSlowdownFactor`,
  `SessionTransferSpeedFactor`, `IgnoreWeightFactor`, `IgnoreDamageFactor`, `CreatePathPlannerUnit`,
  `CurveSegmentDensity`, `ShipDoubleClickSelectionRange` (35 fields). None is a forward axis, quarter turn or
  orientation offset. Assets/templates can override these values (e.g. TradeShip GUID 101321 has
  `<Walking><PathPlannerLayer>Water</PathPlannerLayer><ForwardSpeed>4.4</ForwardSpeed></Walking>`;
  `LeaningMaxAngle` is set on ships per `ANNO1800-FEEDBACK-MAP.md` §20.6), so they change speed, turning,
  path layer and leaning, **never which local axis is forward or a quarter added**.
- **Mesh orientation of static placements is separate.** The Mesh component's `Orientation` (`+0x30`,
  serialized by `0x141067810`; `ANNO1800-FILE-TYPE-ENGINE-MAP.md` lines 420-425) is used for static/placed
  objects where `Direction` does not enter mesh rotation. For a moving object `SetDirection` overwrites
  `mesh+0x30` every time (`0x141065bd9`), so a cfg `Mesh/Orientation` cannot offset the walking heading.

### 43.5 Viewer status and limits

- `rust/files/src/facing.rs` marks moving cfg files from the same three template properties (`walking`,
  `trafficfeedbackunit`, `animalbase` for 1800) and records forward = +X from 7 pictures (INFERRED for others).
  The engine proof above upgrades **+X forward** to PROVEN for all `Walking` and `.fc`-walker objects, and gives
  the exact rotation to use: `q = (0, -sin(yaw/2), 0, cos(yaw/2))` with `yaw = atan2(dz, dx)` plus
  `Rx(-lean)` when a Walking lean is present. `rust/app/src/front.rs` uses `Facing::moves` only to choose the
  viewer's opening camera side ("it goes that way"), which is a viewer choice, not an engine rule; static opened
  objects keep their placement/orientation. No viewer code change is part of this doc-only job.
- **Residual UNKNOWNs:** the simulation tick that turns curvature/speed and `LeaningSpeed`/`LeaningDamping`/
  `LeaningMaxAngle` into `Walking` state `Leaning +0x18` (`ANNO1800-FEEDBACK-MAP.md` §20.6); the exact heading
  code of street-life `TrafficFeedbackUnit` path simulation; full `CPropertyWalking` runtime state layout beyond
  `+0x18/+0x29/+0x30/+0x50/+0x58/+0x6c`; whether any shipped moving model is authored facing another axis
  (not surveyed here). No runtime/picture comparison was made.

## Modules of a building (job 96, Anno 1800, 2026-12-28)

confirmed 2026-12-28 by `checks`, read again in today's exe:
- (e) 0x140ca60e0 picks the look of a placed object: look = list[v mod N] for the skin 0, v taken without a sign, N the number of `Object/Variations` (0x140ca617f to 0x140ca6187); an empty list
  gives none. Our program: `rust/files/src/layouts.rs` takes the same place in the list, but leaves a number past the end out where the game wraps it. Found again by `F7 F1` after `C1 F9 03`.
- (f) 0x140b453e0 sets down what a stamp holds. t = Direction of the base - turn of the stamp (radians); x = sx cos t - sz sin t + bx + 0.5; z = sz cos t + sx sin t + bz + 0.5 (tiles);
  turn = floor((wrap(t + Dir) + pi/4) / (pi/2)) * pi/2, kept in 0 to 2 pi. Ours: `Layout::beside` for the fields of a farm. Found again by the two numbers at 0x140b45ad6.
- (g) 0x140b33930 chooses the look of a field that a player lays: h = mix32(x + z * 65536 + 0xB0BF), look = h mod N; the turn from mix32(x + z * 65536 + 0x1617E) in quarters. Not used by us: our layouts come from shipped files.
- (h) 0x14108e6d0 gives the limit of the main modules: limit + sum of the bonuses * limit / 100, whole numbers (144 + 50 % = 216). 0x140beec00 says how many tractors and people drive and walk
  on the fields: both formulas stand below as in the exe, with 20 fields as the least for a vehicle. Not used by us yet.
- (a) only `HardFarmsConfig` at +0x90 (0x1422c973f). Not read again: the rest of (a), (b) to (d), the fence, the spawners of (h).

- **Shipped data read today (2026-12-28, `data/config/export/main/asset/assets.xml`, 289,292,488 B, `data33.rda`):** 61 assets carry `<ModuleOwner>`: templates FarmBuilding 31, RecipeFarm 9, CultureBuilding 4, CultureBuildingColony 3, FarmBuilding_Arctic 3, Actions 2, AirshipPlatform 2, no template 2, DocklandMain 1, FarmBuilding_BuildPermit 1, FarmBuilding_Electrifiable 1, Hacienda 1, Palace 1.
  - **`<HardFarmsConfig>` appears 12 times:** value 1 on 7 assets — Grain Farm 1010262 (limit 144, module 1010270), Bell Pepper Farm 100654 (108, 100656), Sugar Cane Farm 1010329 (128, 1010334), Tobacco Farm 1010330 (192, 1010335), Banana Farm 101263 (128, 101280), and Grain Farm variants 269850/269851 (limit 144, module 1010270; AdditionalModule 270041 / 269839); value 2 on 5 assets — Hop Farm 1010264 (96, 1010272), Vineyard 100655 (128, 100657), Cocoa Farm 1010332 (128, 1010337), Caoutchouc Farm 1010333 (144, 1010338), Coffee Beans Farm 101251 (168, 101253); all HardFarmsConfig assets are PlantFarm with ModuleBuildRadius 0 and `Main/Limit` 96..192.
  - **Plant farms without HardFarmsConfig:** e.g. Potato Farm 1010265 (limit 72, module 1010273, AdjustModuleOrientationOnceSpecialModuleWasPlaced 1), Corn 101270 (168, 101282), Flax 114448 (96, 114490), Hibiscus 114447 (144, 114488), Teff 114450 (168, 114492), Indigo 114451 (144, 114494), Spice Grower 114452 (128, 114495), Beekeeper 114453 (192, 114496), Herb 5463 (128, 5464), Orchid 5814 (128, 5815); the nine Hacienda RecipeFarm assets 24794..25128 have limit 64, ModuleBuildRadius 0, FarmType PlantFarm, no HardFarmsConfig.
  - **Animal farms:** limit = number of modules (4..6) and **`ModuleBuildRadius` 7, 9 or 12** (Cattle 1010263 limit 4 radius 7 module 1010271; Sheep 1010267 3/7/1010275; Pig 1010269 5/7/1010277; colony Cattle 101269 6/7/101281; Alpaca 101272 4/7/101283; colony02 Goat 114456 4/7/114498; Sanga 114439 5/9/114499; arctic Goose 112676 5/7/112677; Husky 112682 4/7/112683; Nandu 5457 4/7/8026; Aquafarm 24658 5/7/1010277; Test factory_Scenario02_Fuel 24836 3/12/100524; Cyanide Leacher 24844 8/12/24845), `FarmType AnimalFarm`, no HardFarmsConfig.
  - **No Limit / no FarmType / no HardFarmsConfig:** CultureBuilding Zoo 1010470, Museum 1010471, BotanicalGarden 110935; CultureBuildingColony Zoo 102282, Museum 102283, BotanicalGarden 114141; Palace 249947 (6 module GUIDs: 249950, 269086, 269083, 269549, 269084, 269085); DocklandMain 601470 (6 GUIDs); AirshipPlatform 962/963/4258; Oil Heavy Industry 101331/1010561; Gas Mine 112690; Hacienda 24768 (limit 999, 9 GUIDs); test Fake Ornament 100448 (limit 0).
  - GPU/engine rule answer, formulas and the Palace/zoo proof follow in the job 96 answer (subagents on reader `0x1422c8fb0` and the field layout functions).

### (a) Reader of `ModuleOwner` in Anno 1800 and what it stores (2026-12-28, job 96, raw `code` verified)

- **The block and its reader.** `ModuleOwner` is property **0x123 (291)** (`0x14200c590`: `0x14200c5a6 B8 23 01 00 00 mov eax,123h` ... `0x14200c5bb call 0x14209ef50`; returns the property block or 0). Its value block is **0xD0 bytes**: ctor `0x1422c8c30` writes vtable **`0x1452eaa70`** at `0x1422c8c52` and stores the owner pointer at `+0x08` (`0x1422c8c47 48 89 51 08 mov [rcx+8],rdx`); clone slot 8 `0x1422c9f90` allocates `0xD0` (`0x1422c9fa0 B9 D0 00 00 00 mov ecx,0D0h`, `0x1422c9fa5 call 0x1443d5968`) and copies; dtor `0x1422c8cc0`; factory `0x141feb9b0` allocates `0xD0` and calls ctor with owner at `0x141fedfce..fe2` (switch `cmp eax,39Dh` at `0x141feba2d`). Accessor **`0x14108c840`** returns the owning object's block: `0x14108c844 mov rax,[rcx+8]`, `0x14108c856 call 0x14200c590`; if absent, builds the all-default static block `0x14641c1a0` with `0x14108c8a6 call 0x1422c8c30`. **XML reader `0x1422c8fb0`** (3922 B; slot 1 of vtable `0x1452eaa70` at `0x1452eaa78`): `bool reader(block* arg1, Parser* arg2)`; saves block in `rsi`, parser in `r13`; starts by calling vtable slot 3 (`0x1422c8fe2 FF 50 18 call [rax+18h]` → **`0x1422c8d30`**) to copy the inherited parent block (or fill zero defaults), resolves the parent block pointer with `0x1422c8fe8 call 0x1422c9f10` (follows `this+8`, `+0x40`, property `0x123` lookup `0x14200c590`), then overwrites only tags present; returns `al=1` (`0x1422c9e62 B0 01`). *What it does:* parses the `ModuleOwner` element of an asset (or inherited block) into the 0xD0-byte property value used by module placement and farm code. *Viewer use:* job 96/97 needs it for `rust/files` to read the module rules; not built yet. *Finds it again:* vtable `0x1452eaa70` slot 1 (`0x1452eaa78`), property id `123h` (`0x14200c5a6`), tags/texts below.
- **Fields stored (all offsets from block base; inherited from parent block unless overwritten):**
  - **`+0x10..+0x4F` int32 `ModuleLimits[16]`** (tag `"ModuleLimits"` `0x1452e7fe0` at `0x1422c8ff7`; loop `i=0..15` `0x1422c90bf..c8`; each slot name from pointer table **`0x145147d10`** at `0x1422c904b`; child `"Limit"` `0x1450e16c4` read at `0x1422c9075`, stored `[rsi+0x10+4*i]` at `0x1422c9037`):
    0 `Main` (`0x145149860`), 1 `Pavilion` (`0x145149868`), 2 `Connector` (`0x145147cb8`), 3 `Palace` (`0x145149ae8`), 4 `AdditionalModule` (`0x145148950`), 5 `DocklandModuleStorage` (`0x145147ca0`), 6 `DocklandModuleItem` (`0x145147c88`), 7 `DocklandModulePier` (`0x145147c70`), 8 `DocklandModuleExport` (`0x145147c58`), 9 `DocklandModuleRepair` (`0x145147c40`), 10 `DocklandModuleSpeed` (`0x145147de8`), 11 `FertilizerModule` (`0x145148968`), 12 `PlatformItem` (`0x145147dd8`), 13 `PlatformPassenger` (`0x145147dc0`), 14 `PlatformPost` (`0x145147db0`), 15 `PlatformWorkforceTransfer` (`0x145147d90`).
  - **`+0x50` int32 `ModulesRequiredForFullProductivity`** (`0x1422c9115`, text `0x1452e8020`).
  - **`+0x58/+0x60/+0x68` `std::vector<int32>` `ModuleGUID`** from `ConstructionOptions` (`0x1452e7fc8`; presence clears vector `0x1422c9131 mov [rsi+60h],rax`; each child `"Item"` `0x1451405ac` or `"Item "` `0x1452b0f40` accepted at `0x1422c926d/92d7`; optional `VectorElement` `0x1452b0f20` + `InheritedIndex` `0x1452b0f30` default `-1` at `0x1422c933f`: if valid index into parent's vector take parent's entry, else default 0; append int32; then read child `"ModuleGUID"` `0x1452e79c8` into the appended element at `0x1422c9567`). Grain farm 1010262 → `[1010270]`.
  - **`+0x70` int32 `AdditionalModule`** (`0x1422c9626`, text `0x145148950`); **`+0x74` u8 `AdditionalModuleMustBeMainBuildingAdjacent`** (`0x1422c963c`, text `0x1452e8080`); **`+0x75` u8 `AdjustModuleOrientationOnceSpecialModuleWasPlaced`** (`0x1422c9652`, text `0x1452e8048`).
  - **`+0x78` int32 `FertilizerModuleData.Module`** and **`+0x7C` u8 `MustBeMainBuildingAdjacent`** (`0x1422c9662..96ad`, text `0x1452e8008`, `0x14515aa6c`, `0x1452e79a8`; inherited by copy from parent `+0x78/+0x7C`).
  - **`+0x80` int32 `ModuleBuildRadius`** (`0x1422c96f5`, text `0x1452e7f18`); **`+0x84` u8 `AllowModulesInSameHarbor`** (`0x1422c970e`, text `0x1452e7ef8`); **`+0x88` int32 `ImplicitProductivityModules`** (`0x1422c9724`, text `0x1452e7f40`); **`+0x8C` int32 `AddModuleLimit`** (`0x1422c973a`, text `0x1452e7f30`); **`+0x90` int32 `HardFarmsConfig`** (**`0x1422c973f 4C 8D 86 90 00 00 00 lea r8,[rsi+90h]`**, **`0x1422c9750 E8 EB 70 DC FD call 0x140090840`**, tag `"HardFarmsConfig"` `0x1452e7f80`; typed int32 store via `0x14008b900` at `0x14008b9e3 89 03 mov [rbx],eax`; inherited copy `0x1422c8e5b/61`, zero default `0x1422c8f84`); **`+0x94` u8 `EnableIrrigationFertilizer`** (`0x1422c9769`, text `0x1452e7f60`).
  - **`+0x98` int32 bitmask `IrrigationLevelsWorking`** and **`+0x9C` int32 bitmask `IrrigationLevelsBoosting`** (texts `0x1452e7fb0`, `0x1452e7f90`): semicolon-separated tokens (`";"` `0x1451eb9d0`, split `0x1400506f0`), `"[NONE]"` (`0x1452bc58c`) sets no bit, names table **`0x1452d1000`**: 0 `NoWater`, 1 `LowWater`, 2 `MediumWater`, 3 `HighWater`, 4 `FullWater`; matching token `i` sets bit `1 << i` (`or [r8+98h],edx` at `0x1422c990c`, `or [r8+9Ch],edx` at `0x1422c9b66`); mask range bits 0..4 (0..31).
  - **`+0xA0` u8 `DestroyModulesDuringMoveAllowed`** (`0x1422c9c52`, text `0x1452e8138`); **`+0xA4` float `MaxProductivityBoostForBoostedModules`** (`0x1422c9c68`, text `0x1452e8110`); **`+0xA8` u16 `FarmType`** (`0x1422c9c94` string read text `0x1452b0c68`, enum `0x142146020`, stored `0x1422c9ca9 66 89 86 A8 00 00 00 mov [rsi+0A8h],ax`; table `0x1452d2670`: 0 `NoFarm` `0x1452ce09c`, 1 `PlantFarm` `0x1452ce0a8`, 2 `AnimalFarm` `0x1452ce0b8`; `[NONE]` → `0xFFFF`; unknown keeps previous/inherited; absent 0); **`+0xAC` int32 `AmountNonIrrigatedModulesRequiredForInfolayer`** (`0x1422c9cc1`); **`+0xB0` int32 `MissingIrrigationInfolayerIcon`** (`0x1422c9cd7`); **`+0xB4` u8 `UseSingleModuleUpgrading`** (`0x1422c9cf0`).
  - **`+0xB8/+0xBC/+0xC0/+0xC4` int32 + `+0xC8` u8 `BlueprintModuleOption`** (`0x1422c9d39/9d48`, helper `0x1422c8950`): `ModuleButtonIcon` (`0x1452e79d8`), `ModulePopupDescription` (`0x1452e7a08`), `ModulePopupHeader` (`0x1452e79f0`), `ModuleButtonInfotip` (`0x1452e7a40`), `ShowRemainingModuleCount` (`0x1452e7a20`).
- **Formulas/rules in this reader:** (1) inheritance: block starts as copy of parent block via `0x1422c8d30`; a missing tag leaves inherited value (no tag → default from parent's `properties-toolone.xml` block). (2) `ModuleLimits[i]` for `i` 0..15 named by table `0x145147d10[i]`; only present `Limit` overwrites. (3) `ModuleGUID`: clear vector when `ConstructionOptions` present; for each `Item`: `guid = (InheritedIndex in [0, parent_count) ? parent_vector[index] : 0)`, then overwrite by child `ModuleGUID` if present; vector length = number of `Item` entries. (4) `IrrigationLevelsWorking/Boosting` = 5-bit masks, bit `i` if token equals name `i` (case-insensitive), `[NONE]` none. (5) `FarmType` = enum index in [0..2] or `0xFFFF` for `[NONE]`; unknown keeps old; absent 0. (6) `HardFarmsConfig` = int32 at `+0x90`, default 0; shipped 1800 values 1 (7 assets) and 2 (5 assets) only.

### (e) Is `Variation` of a placed module its place in the asset's list of looks? Anno 1800 (2026-12-28, raw `code`/`bytes` verified)

- **Answer: YES for the normal skin (skin index 0): `Variation` is the 0-based index into the asset's resolved `Object/Variations` list (`Item/Filename`, document order). Out-of-range is wrapped modulo the list length (unsigned); empty list gives no look, caller falls back to placeholder. Skin index != 0 uses the skin asset's `SkinVariations` list with strict `variation < count` (no wrap).**
- **Storage:** object field `CGameObject+0x38` signed int32 `Variation` (default 0); `+0x3c` skin index (0 = default); island object record `0x140c102a0` reads/writes `Variation` at `+0x38` (tag `"Variation"` `0x145102b10` at `0x140c102fc 48 8D 15 0D 28 4F 04`, helper `0x140099720` default 0, type-4 int32 written only if != default) and `Direction` at `+0x4c`; stamp `BuildingInfo` record `0x140b4c500` stores `Variation` at `+0x14` (`0x140b4caab 4C 8D 46 14 lea r8,[rsi+14h]`, `0x140b4cab2` tag, `0x140b4cabc call 0x140099720`; record `+0x0c` GUID, `+0x10` Skin, `+0x14` Variation, `+0x08` Dir, `+0x00` Pos, `+0x18` IsBluePrint, `+0x44` ComplexOwnerID). Both island record and factory feed the same `CGameObject+0x38`: `Create 0x140c0cfe0` (`0x140c0d0bd 89 41 3C` low dword skin, `0x140c0d0c4 89 41 38` high dword variation).
- **Look selector `0x140ca60e0(out, assetGuid, packed={low32 skinIndex, high32 variation})`:** asset lookup via `[0x1462da330]` slot +0x18; `Object` block property **345 (`0x159`)** via `0x14200fb90` (`0x14200fba6 B8 59 01 00 00`); if absent falls back to property **363 (`0x16B`, `Street`)** via `0x142010d90` single `CfgFileName +0x18` ignoring variation. Base path (`skinIndex == 0`, `0x140ca615f 85 DB test ebx,ebx`): `N = (q[Object+0x20] - q[Object+0x18]) >> 3` (8-byte entries); if `N == 0` returns empty `{0,0}` (`0x140ca61fb`); `V = uint32(variation)` (`0x140ca6174 8B 44 24 44`); if `N > V` direct index `V` (`0x140ca617f 3B C8`, `0x140ca6181 77 12 ja`, `0x140ca6195 49 8D 0C C0 lea rcx,[r8+rax*8]`); else **unsigned modulo `V %u N`** (`0x140ca6183 33 D2`, `0x140ca6185 F7 F1 div ecx`, `0x140ca6187 49 8D 0C D0 lea rcx,[r8+rdx*8]`). **Formula: `idx = uint32(variation) %u N` for `N > 0`** (0-based, no clamp; negative int32 becomes huge unsigned then modulo). Skin path (`skinIndex != 0`): resolves skin asset GUID via `0x140ab28d0`, reads property **361 (`0x169`, `Skin`)** via `0x142010b90` → `0x14fa8f110`, vector `+0x18..+0x20` of `SkinVariations`; if `N <= uint32(variation)` → fail/empty (`0x140ca61e8 48 3B C2 cmp rax,rdx`, `0x140ca61eb 76 0E jbe`) no modulo; else direct `variation`. Result empty/failed → `0x140c18810` falls back to placeholders `1000101`/`1000014` (`0x140c18a17` → `0x140ca7230`). *What it does:* picks the model path of a placed object/module from its asset's look list by Variation; *viewer:* `rust/files/src/layouts.rs::file` direct get matches in-range shipped data; engine wraps out-of-range modulo and falls back on empty (viewer currently `None`); *finds it again:* `0x140ca6185 F7 F1`, `0x140ca617f 3B C8`, `0x140ca61e8/eb`, tags `0x145102b10`, getters property `159h`/`169h`/`16Bh`.
- **List order:** `Object` property XML reader `0x1422fe460` reads `"Variations"` `0x1452f2c60`, each child `Item`/`Item ` with optional `VectorElement`/`InheritedIndex`, and `"Filename"`/`"Filename "`; appends strings to vector `+0x18..+0x20` in item order (`0x1422fe5dd..0x1422feaac`). *Viewer:* list order and `InheritedIndex` source; `inherited.rs`/`looks.rs` approximate same list.
- **Writers:** `SetVariationAndDirection 0x140c18180` writes `object+0x38 = variation` (`0x140c183bc 44 89 67 38`), `+0x4c = direction` (`0x140c18460`), refreshes `+0x30` via `0x140c18810` and Mesh quaternion `0x141065bb0`; `SetVariation 0x140c18020` stores `+0x38` (`0x140c180c6 89 6F 38`) and refreshes via `0x140c18810`; `SetSkin 0x140c18a40` stores skin at `+0x3c` (`0x140c18b4f 89 77 3C`) and reduces variation `(uint32)variation %u count` (`0x140c18b57 41 F7 F7 div`; skipped if count 0); `0x140ab31e0` returns variation count for asset+skin (base list or skin asset's `Object/Variations` count, 1 if skin index 0); stamp placement `0x140b453e0` iterates `BuildingInfo` records stride 0x50 (`arg1+0x60..+0x68`), passes record `Variation` as arg4 (`0x140b45c78 45 8B 4E 14 mov r9d,[r14+14h]`) and `GUID` (`0x140b45c7c 45 8B 46 0C`) to object factory `0x1407b9720` (`0x140b45c83 E8 98 3A C7 FF call 0x1407b9720`), and when reusing existing object writes back `i[existing+0x38]` into record `+0x14` (`0x140b46149 8B 43 38`, `0x140b4614c 41 89 46 14`); module create-or-reuse `0x140b2f980` uses `arg1+0xa4` variation / `+0xa0` skin and calls setters (`0x140b2fe50/6a`); object factory `0x1407b9720` passes `(0, variation)` to `Create` (`0x1407b98fb/998a`). *Viewer:* `layouts.rs` reads shipped stamp/island Variation directly; runtime writers not called. *Finds it again:* `44 89 67 38`, `89 6F 38`, `89 77 3C`, `41 F7 F7`, `45 8B 4E 14`, `41 89 46 14`.
- **Shipped data proof:** `data/config/defaultstamp/the_old_world/default/potato_farm` (data27.rda): `BuildingInfo` fields `1010273` with `Variation` values `1..9` (type-4 int32, absent = 0), owner `1010265`/1001294 no Variation (0); all 0-based places in the field asset's look list. Viewer direct `files.get(variation)` matches where values fit.

### (f) Does `Dir` of a stamp turn an object as `Direction` of a placed object does? Anno 1800 (2026-12-28, raw `code` verified)

- **Answer: Yes for unit, zero and sense — both are float32 radians, yaw 0 = identity (+X forward on +X), +yaw turns +X toward +Z, quaternion `(0, -sin(a/2), 0, cos(a/2))`.** Two real differences: (1) stamp placement adds `Dir` to `(base object Direction − stamp container +0x88)` and **snaps to the nearest 90° (`π/2`) quarter turn** before passing it as the object Direction; (2) the generic FileDB angle reader `0x140099ae0` would convert a type-8 fixed-point field named `Dir` from degrees to radians (except names `Direction`/`LastDirLogic`), but shipped defaultstamps store `Dir` as **type-4 IEEE float32 radians** (verified `potato_farm`: `db 0f 49 40` = π, `db 0f c9 3f` = π/2), so no conversion happens on shipped data.
- **Stamp reader `0x140b4c500`:** `Dir` at record `+0x08` read/written via `0x140099ae0` (tag `"Dir"` `0x1451083c0` at `0x140b4c566`, default 0 `xorps xmm3,xmm3`), writer stores type-4 raw dword (`0x140b4c9ff C7 45 67 04 00 00 00`). `0x140099ae0`: type 4 copies dword raw (`0x140099bdd 8B 40 08`, `0x140099be0 89 07`); type 8 `x = float(qword) * 2^-12` (`0x14550d450` = 0.000244140625), then checks field name `"Direction"`/`"LastDirLogic"`; if neither: `x = wrap_2π(x * π / 180)` (constants `3.14159274`, `180`, fmod `6.28318548` `0x14550dc44`). *Viewer:* `layouts.rs` reads stamp `Dir` as float; this is the angle rule; not called directly.
- **Stamp placement `0x140b453e0`** (called from stamp apply `0x140b47cb0` at `0x140b47ddb` and building placement hook `0x140b28c00` at `0x140b28d71`): iterates `BuildingInfo` records (`arg1+0x60..+0x68`, stride 0x50), base object `arg3` with `Direction` at `+0x4c`, `Position` at `+0x40/+0x48`. All angles radians:
  - `t = f[base+0x4c] − f[container+0x88]` (`0x140b45af0 F3 44 0F 10 43 4C movss xmm8,[rbx+4Ch]`, `0x140b45af6 F3 45 0F 5C 85 88 00 00 00 subss xmm8,[r13+88h]`); `sin t` via `0x14499aa00` at `0x140b45b0d`, `cos t` via `0x144999cf0` at `0x140b45b19`; constants 2π `0x14550dc44`, π/4 `0x14550d7bc`, π/2 `0x14550d938`.
  - Position of record `Pos=(sx,sz)` relative to base `(bx,bz)`: `x' = sx·cos t − sz·sin t + f[base+0x40] + 0.5`; `z' = sz·cos t + sx·sin t + f[base+0x48] + 0.5` (`0x140b45b1e..5e`).
  - Direction of record: `a = wrap_2π(t + Dir_record)` (`0x140b45b63 F3 45 0F 58 46 08 addss xmm8,[r14+8]`, wrap via `0x144b9bb0c fmodf` at `0x140b45b71`); **`q = wrap_2π( floorf((a + π/4) / (π/2)) · (π/2) )`** (`0x140b45b8d F3 41 0F 58 C2 addss xmm0,xmm10`, `0x140b45b92 F3 0F 5E C1 divss`, `0x140b45b97 E8 AC 53 0C 04 call 0x144c0af48` = floorf, `0x140b45b9c mulss`, `0x140b45ba5 fmodf`, store `0x140b45bc1`); range `q ∈ {0, π/2, π, 3π/2}`. Formula: quarter-turn snap: `q = round(a / (π/2)) · (π/2)` wrapped to `[0,2π)`.
  - This `q` is passed to new object `0x1407b9720` at `0x140b45c83` (`arg7 = q`; array `0x140b45c63 F3 0F 11 44 24 30`) or existing object move `0x140c12940` at `0x140b45c30`; also passes record `Variation`/`GUID`/`Skin` (`Skin` change calls `0x140c18a40` SetSkin at `0x140b45d73`).
- **Placed object `Direction`:** island loader/writer `0x140c102a0` reads/writes tag `"Direction"` `0x145050d88` (`0x140099ae0`, default 0) into `+0x4c`, then wraps to `[0,2π)` only: `0x140c11003 F3 0F 10 46 4C movss xmm0,[rsi+4Ch]`, `0x140c11008 E8 FF AA F8 03 call 0x144b9bb0c`, add 2π if negative, 2π → 0, `0x140c11020 F3 0F 11 46 4C movss [rsi+4Ch],xmm0`; **no quarter-turn snap**. `Create 0x140c0cfe0` stores `Direction` at `object+0x4c` (`0x140c0d0d4 F3 0F 11 41 4C`) and builds static quaternion for component 351 (`0x15F`): `h = Direction × 0.5` (`0x140c0d42d mulss [0x14550d700]`), `sin h`/`cos h`, `q = (0, -sin h, 0, cos h)` stored at comp `+0x20..+0x2c` (`0x140c0d521 0F 11 47 20`), byte `+0x51 = 1`. Walking path `SetDirection 0x140c19470` writes `+0x4c` (`0x140c19583 F3 0F 11 77 4C`) and `0x141065bb0` → `0x14106d9e0` builds quaternion `(0, −sin(y/2), 0, cos(y/2))` for lean 0; no quarter-turn added. Rotation formula: `x' = x·cos a − z·sin a`, `z' = z·cos a + x·sin a` (right-handed about +Y by −a; quaternion y `−sin(a/2)`). *What it does:* turns placed objects by Direction; stamp Dir is first snapped to nearest quarter; *viewer:* `layouts.rs` Direction/Dir handling; for stamps the game snaps to 90°, islands do not; *finds it again:* `0x140b45af6`, `0x140b45b63`, `0x140b45b97`, constants `0x14550d7bc`/`0x14550d938`, `0x140c11008`, `0x140c0d42d`, `0x140c0d521`.
- **Not checked / UNKNOWN:** stamp container `+0x88` = 0 in ctor `0x140b44470` and copied by copy-ctor `0x140b447f0`; no runtime writer found in `0x140b...` range (if nonzero it subtracts from base direction before adding Dir); component 351 name unresolved; Mesh component `338` `+0x30` static orientation relation beyond existing layouts data not traced.

### (b) Who reads `HardFarmsConfig` (+0x90), how fields get their tile and turn, limits and radius (Anno 1800, 2026-12-28, raw `code`/`bytes` verified)

- **Correction to earlier lead:** the sole read of `ModuleOwner+0x90` is **`0x1402968b3 48 63 98 90 00 00 00 movsxd rbx,dword ptr [rax+90h]`** inside **`0x1402965b0`**; `0x140296917` is a `call 0x1410b7fb0` copy helper, not the read.
- **What reads `+0x90` — `0x1402965b0` (HardFarmParams selector / fertility noise), PROVEN:**
  - Caller **`0x141089d80`** calls it at `0x141089e74 call 0x1402965b0`; result becomes object condition bit 26: `0x141089fc6 BA 1A 00 00 00 mov edx,1Ah`, `0x141089fcf 48 8B CE`, `0x141089fd2 E8 F9 D4 FD FF call 0x1410674d0` (sets condition bit 26 = returned bool).
  - **Feature gate:** `HardFarmsEnabled` is parsed by `0x158352480` (`0x1583524b3 call 0x140077d90` tag `"HardFarmsEnabled"` `0x1452e0f50` → `arg1+0x10`). Shipped asset **142553 `HardFarmsBalancing`** (`HardFarmsFeature`) has `<HardFarmsEnabled>0</HardFarmsEnabled>`. WorldManager ctor `0x140291690` loads it via `0x142014290`→`0x14fa9bba0` on asset `0x22CD9` (142553), reads `byte [rax+0x10]` at `0x140291af4 0F B6 40 10`, stores `World+0xD8` at `0x140291af8 88 86 D8 00 00 00 88 86 D8`. Caller gate: `0x141089e0f call 0x140231c50` (WorldManager), `0x141089e2c 45 38 AF D8 00 00 00 cmp byte [r15+0D8h],r13b` (r13b=0), `0x141089e33 0F 84 43 02 00 00 je 0x14108a07c` skips when shipped HardFarmsEnabled=0. Override `0x141089e26 44 38 68 38 cmp byte [rax+38h],r13b` on `0x1408a5500()` forces evaluation if non-zero (purpose UNKNOWN/INFERRED).
  - Inside `0x1402965b0`: if `World+0xD8 != 0` returns 1 immediately (`0x140296844 0F 85 C0 04 00 00 jne 0x140296d0a`, `0x140296d0a B0 01`); if `config+0x80` (ModuleBuildRadius) > 0 also returns 1 (`0x1402968ad jg 0x140296d0a`).
  - **Selection of HardFarmParams item** from `[rax+0x90]` (`v`): `0x14029692b test ebx,ebx`, `0x140296939 48 3B D9 cmp rbx,rcx`, `0x14029693c 72 0C jb`, else `0x140296948 FF CB dec ebx`; index `r15 = ebx`; `t15 = s_118 + 16*index`; invalid/out-of-range uses last item. With shipped 3-item tier vectors, values 1 and 2 select item 1 / item 2 (0-based).
  - **Noise formula (3 octaves, PROVEN):** selected floats `MainSize = f[t15+0]`, `LocalSize = f[t15+4]`, `LocalInfluence = f[t15+8]`, `Chance = f[t15+0xC]`.
    - `invMain = 1 / MainSize` (`0x1402969c7 divss xmm1,[r15]`, 1.0 at `0x14550d868`); `stepRatio = sqrt(LocalSize / MainSize)` (`0x1402969d8 divss`, `0x1402969e8 sqrtss`); `ampDecay = LocalInfluence * 0.01` (`0x140296a01 mulss [0x14550d4bc]` = 0.01); `threshold = Chance * 0.0025 * (1 + LocalInfluence*0.01)` (`0x140296a10 mulss [0x14550d474]` = 0.0025, add 1, mul; stored rsp+48).
    - Seed hash: `h = mix( (sessionSeed<<16) + assetId + hardFarmsConfig*0xB0BF )` where mix is Jenkins-style: `x += ~(x<<15); x ^= x>>10; x *= 9; x ^= x>>6; x += ~(x<<11); x ^= x>>16` (`0x14029697e call [rdx+1E8h]` session seed, `0x140296984 shl eax,16`, `0x140296987 imul ecx,ebx,0B0BFh`, adds assetId `r13d`, mix `0x140296992..9ba`).
    - Three octaves (`v16=3`, `0x140296a50..0x140296c7a`): per octave `seed += 0xB0BF` (`0x140296c5c add ebx,0B0BFh`); lattice cells `floor/ceil(coord*step + 333)` (`333.0` at `0x14550de8c`; floorf `0x144c0af48`, ceilf `0x14499c1dc`); cell value `(hash & 0xfff) * 0.000244140625` (`2^-12`, constant `0x14550d450`); bilinear blend; octave contribution `(noise - 0.5) * amp` (0.5 at `0x14550d700`); then `amp *= ampDecay`; `step /= stepRatio` (`0x140296c4b divss`).
    - Final: `s = sum over 3 octaves`; `0x140296c82 andps xmm14,[0x14550f880]` = `abs(s)`; if threshold >= 0 return `abs(s) < threshold` (`0x140296cb4..b8 comiss/cmova`), else return `abs(s) > -threshold` (`0x140296c9a..a8`); return `movzx eax,bl` (`0x140296d05`).
  - **Shipped HardFarmParams (asset 142553, tiers Low/Medium/High, items 0..2 as `(MainSize, LocalSize, LocalInfluence, Chance)`):** Low `(17,6,75,85), (16,4,90,85), (25,3,100,75)`; Medium `(18,8,75,105), (17,7,75,95), (16,6,75,85)`; High `(18,8,50,135), (18,7,60,120), (18,6,70,105)`.
  - **Consequence:** `HardFarmsConfig` does NOT lay out fields in the shipped game: it only feeds this fertility-noise condition bit 26 evaluation, which returns 1 early unless `HardFarmsEnabled=1` (shipped 0) and ModuleBuildRadius==0. *Viewer:* not used; *finds it again:* `movsxd rbx,[rax+90h]` `0x1402968b3`, tag `"HardFarmsEnabled"` `0x1452e0f50`, asset `0x22CD9`, constants `0x14550d4bc`/`0x14550d474`/`0x14550de8c`/`0x14550d450`.

- **The only automatic field layout in Anno 1800 — AI construction-plan field step (PROVEN):**
  - **Step factory `0x141a54960` case 2 (`0x141a54b20`):** allocates 0x320 (800) bytes (`0x141a54b20 B9 20 03 00 00`, `0x141a54b25 call 0x1443d5968`), writes vtable **`0x1451c0bd8`** (`0x141a54b7c lea rax,[0x1451c0bd8]`, `0x141a54b83 mov [rdi],rax`). Vtable slot +0x10 = **`0x14189bf70`** (target selection), slot +0x38 = **`0x14189c7c0`** (turn/placement generation). *What it does:* builds and runs one AI field-laying plan step; *viewer:* the layout rule the viewer needs; *finds it again:* vtable bytes `30 47 a5 41 01 00 00 00 … 70 bf 89 41 01 00 00 00` at `0x1451c0bd8..0x1451c0be8`.
  - **When fields are planned `0x1418cf090`:** gate `0x1418cf158 66 83 BE 34 01 00 00 00 cmp word [rsi+134h],0` / `0x1418cf16a jle` (Main limit must be >0); `0x1418cf16c F6 86 73 01 00 00 01 test byte [rsi+173h],1` / `0x1418cf173 je`; `0x1418cf175 80 BE 72 01 00 00 04 cmp byte [rsi+172h],4` / `0x1418cf17c jne`; then `0x1418cf187 E8 24 A0 01 00 call 0x1418e91b0` (→ `0x14f800c20`) queues the field module GUID/id. No player-facing consumer found; AI plan step. *Viewer:* provenance of auto fields; *finds it again:* bytes `66 83 BE 34 01 00 00 00`, `80 BE 72 01 00 00 04`.
  - **AI record fields `0x1418ccad0`:** `R+0x134` = `max(1, MainLimit)` word (`0x1418ccfe1..ff3` cmp/cmovg, `0x1418ccff3 66 89 8E 4C 01 00 00`); `R+0x130` = first ConstructionOptions GUID (`0x1418ccfe4 8B 18`, `0x1418cd007 89 9E 48 01 00 00`); `R+0x136` = `min(255, ModuleBuildRadius)` byte (`0x1418ccfe6 8B 82 80 00 00 00`, clamp `0x1418cd003 cmova eax,r8d` r8d=0xFF, `0x1418cd00d 88 86 4E 01 00 00`); category fields `R+0x170..0x173`: for parent category <=20 sets `R+0x173 |= 1`, `R+0x172 = 4`, `R+0x170 = parentCategory` (`0x1418cd4a7..4bc`), or `R+0x172 = 3` on property 0x14200cb90 branch (`0x1418cd495`), initial 0/2 from terrain-type switch `0x1418ccd2b`. *Viewer:* input fields of the layout rule; *finds it again:* `66 89 8E 4C 01 00 00`, `88 86 4E 01 00 00`, `C6 86 8A 01 00 00 04`.
  - **Target selection `0x14189bf70`:** requires `R+0x172 == 4` (`0x14189c034 80 BE 72 01 00 00 04`, `0x14189c03b jne`); reads radius `R+0x136` (`0x14189c107 0F B6 86 36 01 00 00`); center from `[info+0xe0]+0xf0` and step position; scans existing records of type tag `0x1462c3210` (`0x14189c097 48 8B 05 72 71 A2 04 mov rax,[1462C3210h]`); candidate filter `0x141a4a4e0` (records stride 0x60, category `R+0x170` at record `+0x5C` compare `0x141a4a551 66 44 39 67 5C`, tag `+8` compare `0x141a4a55c..63`, circle `(x-cx)²+(z-cz)² <= radius²` `0x141a4a56d..599`, store up to 12 inline `0x141a4a5a6`, else heap); appends candidates to step+0x228 with position `(f[record+0x20], f[record+0x24])`, turn `b[record+0x1c]`; footprint `0x14189c416 call 0x141466990` → rect at `[step+0x218]` (`0x14189c436`), turn byte `[step+0x220]` (`0x14189c43d`), chosen record id `[step+0x208]` (`0x14189c444`); returns 2 (none → `with_low(v17,4)` at `0x14189c25b/0x14189c28c`). *What it does:* picks nearby AI field records inside the farm’s radius and their turn/footprint; *viewer:* candidate selection; *finds it again:* `80 BE 72 01 00 00 04`, `0F B6 86 36 01 00 00`, `48 8B 05 72 71 A2 04`.
  - **Turn/placement generation `0x14189c7c0`:** initial target placement `0x14189c83a call 0x141bb6bc0`; if `R+0x172==4` use RNG state `r14 = [info+0xe0]+0xb0` (`0x14189c841..848 cmove rcx,r14`), builds placement record `0x14189c86b call 0x141bb65b0`; per candidate: turn via `0x14189ca97 call 0x141a57380` (if RNG non-null else candidate byte), odd turn swaps offset components (`0x14189caab test r12b,0FDh`), rotate via `0x14189cb0a call 0x141a572c0`; final position `(anchor.x − rotated.x, anchor.z − rotated.y)` (`0x14189cb0f subss xmm3,[rax+4]`, `0x14189cb14 subss xmm2,[rax]`); appends placement (vtable `0x145173a20`, id, pos, turn) and submits via `0x14189d051 call 0x1414964c0`; post: if `b[+0x120]&1` call `0x14189d0a7 call 0x141a5e5e0` (→ `0x14f836c20`); if `b[+0x120]&2` builds footprint rect and calls `0x14189d164 call 0x141a66e30(area=[info+0xe0]+0xc8, rect, 0, mask 0xf0011e11 from 0x14550fbd8)`; *What it does:* creates the placed-field entries with snapped turns and centered positions; *finds it again:* calls `0x141bb65b0`, `0x141a57380`, `0x141a572c0`, `0x1414964c0`, mask `0x14550fbd8`.
  - **Turn rotation `0x141a572c0(dst, pair, turn)` (quarter turns):** turn 0 `(x,y)`; turn 1 `(-y,x)`; turn 2 `(-x,-y)`; turn 3 `(y,-x)`; other `(-1,-1)` (`0x141a572d5..0x141a5736c`; bytes `0x141a572ed C7 01 00 00 80 BF`, stores `0x141a5736c movsd`). *Viewer:* tile turn; *finds it again:* `0x141a572c0` jump table branches 0..3.
  - **Turn RNG `0x141a57380(state, baseTurn, flag)`:** PRNG refill `0x141fa9710`; flag 0: `(rand32*4)>>32` = 0..3 (`0x141a5739a..a5`); flag 1: if random word zero then `(baseTurn − 2) & 3`, else `baseTurn` (`0x141a573c6 add rdx,rdx; shr rdx,20h; test edx,edx; jne base; lea eax,[rbx-2]; and al,3; movzx eax,bl`). *Viewer:* random turn; *finds it again:* `0x141a57380..e1`.
  - **Footprint rectangle `0x141466990(sizePair, outRect, turn, pos)`:** rotates offset (`0x1414669c1 call 0x141a572c0`), adds pos (`0x1414669d6/9dc`), swaps w/h on odd turn (`0x1414669e7 test r8b,0FDh`, exchanges dwords), `w2 = w*0.5`, `h2 = h*0.5`, `x0 = floor(pos.x+rot.x − 0.5*w + 0.5)`, `z0 = floor(pos.y+rot.y − 0.5*h + 0.5)` (`0x141466a00 movss xmm7,[0x14550d700]` = 0.5, `0x141466a16..a48`, floorf `0x144c0af48`), stores rect `[x0, z0, x0+w, z0+h]` (`0x141466a64..a7a`). *Viewer:* field footprint; *finds it again:* `0x141466990` bytes `0x141466a16 mulss`, `0x144c0af48` calls.
  - **Placement record builder `0x141bb65b0(out, offsetStruct, size, turn, rng)`:** if RNG non-null calls `0x141a57380` (`0x141bb65ec`); odd-turn size swap (`0x141bb6600 test r10b,0FDh`); rotates offset `q[rdx+0x10]` via `0x141a572c0` (`0x141bb6629`); centered pos `(0.5*w + P.x − rot.x, 0.5*h + P.y − rot.y)` (`0x141bb6642 mulss 0.5`, `0x141bb664d..666e`); stores vtable `0x145173a20` (`0x141bb667a`), id `[rbx]` at `+8`, `-1` at `+0xC`, pos `+0x10/+0x14`, turn byte `+0x18` (`0x141bb669c 44 88 57 18`). *Viewer:* initial/offset placement record; *finds it again:* `0x141bb65b0`, `mov byte [rdi+18h],r10b`.
  - **`BuildsRectengularFreeformFields`:** property reader `0x1421877c0` reads tag `"BuildsRectengularFreeformFields"` `0x1452d4560` into Building/Feature config `+0x9E8` (`0x142187900 lea r8,[r14+9E8h]`, `0x142187914 call 0x140077d90`), clone copy `0x142187e30` (`0x142187e81/8f`); consumer choosing radial vs rectangular ordering **NOT FOUND / UNKNOWN**; shipped 0 on AI profiles 47, 80, 11; template default 1 on Profile_2ndParty. *Viewer:* unbuilt flag; *finds it again:* string `0x1452d4560`, offset `+0x9E8`.
- **Module limit and radius rules when a module/farm is placed (player/build path, PROVEN):**
  - **Limit dispatcher `0x14108eaa0(ownerComp, category)`** (vtable of category checks): category >15 → 0 (`0x14108eaab cmp dx,0Fh`, `cmova bx,ax`); jump table `0x14108eb38`: category 0 → `0x14108e6d0`, 5..10 → `0x14108e930`, 3 → `0x14109c520`, others direct `i[config+0x10+4*cat]` (`0x14108eb23`).
  - **Main limit `0x14108e6d0`:** `base = i[config+0x10]` (`0x14108e712 8B 68 10`); property 846 bonus list (`0x14108e705 mov edx,34Eh`, `0x14108e71f`), `sum += i[0x14202e390(entry)+0x10]` (`0x14108e744..74e`); formula **`limit_eff = base + (sum * base) / 100`** (signed integer divide by 100 via magic `0x51EB851F` `0x14108e75f..776`, `0x14108e778 add eax,ebp`); returns 0 if no config.
  - **Categories 5..10 `0x14108e930`:** base = `i[config+0x10+4*cat]` (`0x14108e99f..9a7`); component 284 via `0x14200be90` (`0x14108e9ae`); 5 bonus ints loaded `movups xmm0,[rax+0A4h]`, `[rax+0xB4h]` (`0x14108ea08..14`); **`limit_eff = base + Σ_{k=0..4} i[comp284 + 0x10 + 4*cat + k*0x40] * bonus[k]`** (`0x14108ea40..54`, `add ecx,edi` `0x14108ea56`).
  - **Counter `0x14108ec20(comp, cat, mask)`:** stride 20 per category, 16-byte block at `comp + 0x58 + 20*cat` (`0x14108ec2f lea rdx,[rax+rax*4]`, `0x14108ec33 movups xmm0,[rcx+rdx*4+58h]`); adds `+0x58` for mask bit1, `+0x5c` bit2, `+0x60` bit4, `+0x64` bit8, `+0x68` bit16 (`0x14108ec40..6b`).
  - **Remaining-slot / construction check `0x14108e400(ownerComp, moduleGuid, flag arg3)`:** accepted only if GUID in `ModuleGUID` vector `[config+0x58..0x60)` (`0x14108e44f..487`, scan `0x140a6d020`) or equals `config+0x70` AdditionalModule or `config+0x78` FertilizerModuleData.Module (`0x14108e47c/482`), else 0; `count = 0x14108ec20(ownerComp, cat, 7)` (`0x14108e4cb`), `limit = 0x14108eaa0(ownerComp, cat)` (`0x14108e4d8`); category 0 adds two linked-building bonus (`arg1+0x28`, `arg1+0x38` via `0x140ae19a0`, sums int at `+0x10` of `0x14202e390` result, formula `base + sum*base/100` `0x14108e637..650`); if `flag arg3 != 0` and category 0: `limit += min(i[config+0x8c] AddModuleLimit?, 0x14108eea0 result)` (`0x14108e668 call 0x14108eea0`, `cmp eax,ebx`, `cmovl ebx,eax`, `add edi,ebx` — note 96B reads config `+0x8c`, AddModuleLimit); zero limit: if `L==0` and category !=3 returns `0x7FFFFFFF` (`0x14108e678 cmp word [r15+14h],3`, `0x14108e680 mov eax,7FFFFFFFh`); if `count >= limit` returns 0 (`0x14108e695 cmp r12d,edi`, `jge`), else returns `limit - count` (`0x14108e69a sub edi,r12d`). **Full flag `0x140b35640`:** `count = 0x14108ec20(config, cat, 5)` (`0x140b356fd call 0x14108ec80`), `limit = 0x14108eaa0` (`0x140b35740`), returns `count >= limit` (`0x140b35747 cmp edi,ebx`, `setge al`).
  - **Callers:** build-command placement `0x140b30390` calls `0x14108e400` at `0x140b304a1` (non-zero rejects `0x140b304a8 jne`); placement tick/preview `0x140b2c650` at `0x140b2c8d7`; validation `0x140b453e0` at `0x140b4645f`; owner setter `0x140b2a2a0` at `0x140b2a307` stores owner handle `+0x140`, calls `0x140b35640`, stores full flag `+0x2E9` (`0x140b2a40b/410`).
  - **Radius rule `0x14108f3b0(config, rect*, center*, sameTileFlag = config+0x84)`:** same-tile branch (`0x14108f3c8 test r9b,r9b`, `je 0x14108f45d`): compares tile of center vs rect midpoint via island grid `0x141438870` (`0x14108f410/44a`, `0x14108f452 cmp bp,si`, `sete al`), returns same tile; circle branch: `R = arg3` int, `R² = R*R` float (`0x14108f835..849 cvtdq2ps`), for each rect cell `(x,z)` test `(x+0.5−cx)² + (z+0.5−cz)² <= R²` (`0x14108f85e addss 0.5` from `0x14550d700`, `0x14108f86e comiss`, cmovbe count in/out); final `0x14108f931 41 3B C8 cmp ecx,r8d`, `0x14108f934 setge al` → **returns true iff at least half of the rect’s cell centres are inside the circle** (inside ≥ outside). Callers `0x140b36080` at `0x140b360e9`, `0x140b2d460` at `0x140b2da03` (rejects on 0). **confirmed 2026-12-28 (job 104, raw code):** the center is the **owner object Position** `f[ownerObj+0x40/+0x48]` (`0x140b360c2/cb`, wrapper `0x140b36080`); the rect is the **candidate module's** footprint tile rect; R (`ModuleBuildRadius` at block+0x80) is in tiles; `R*R` is int32 before float (`0x14108f566`); full formula in Job 104 (c) below.
- **(c) Island grid / free tiles vs empty flat ground:** the player build/placement path uses the island tile/grid data: `0x140b47cb0` indexes island map `int(pos)/16` (`0x140b47d2c..8d` rows `+0xf8/+0xfc/+0x100/+0x108`), terrain config `0x14025fd30` (`0x140b47d9d`), validates via `0x140b453e0` (`0x140b47ddb`) with radius `0x140b36080` (`0x140b462c9`) and quota `0x14108e400` (`0x140b4645f`); `0x140b47cb0` validates one placement then `0x140b47a30`. **The AI field layout step (`0x14189bf70`/`0x14189c7c0`) does NOT use the island grid or player free-tile check:** no calls to `0x141438870`, `0x140b453e0`, `0x140b36080` or `0x14108f3b0`; candidate filtering uses only AI info records (tag `0x1462c3210`, stride 0x60) and the circle distance test `0x141a4a599`. Optional AI area grid call `0x14189d164 call 0x141a66e30(area=[info+0xe0]+0xc8, footprintRect, 0, mask 0xf0011e11)` only when `b[cfg+0x120]&2`: `0x141a66e30` tests 6-bit cell flags `(grid byte & 0x3f)` with mask (`0x141a66f41..f83`, row stride `[+0x24]`, byte array `[+0x30]`, bounds `[+0x14/+0x18/+0x1c/+0x20]`, nearest-cell fallback `0x141beeec0`/`0x141a682c0` at `0x141a67021/709d`); meaning of 6-bit flags / free-tile semantic **UNKNOWN/INFERRED** (not the `0x141438870` island object grid). HardFarmsConfig noise hashes tile coordinates only, no free-tile check. So the **layout rule works on empty flat ground** (pure records + radius/circle), while the player placement path depends on island grid/terrain. *Viewer:* auto-layout can run without island occupancy; *finds it again:* call sites `0x14189d164`, `0x141a66e30`, `0x1414a4e0`.
- **(d) Palace and zoo: no auto-layout — one sentence with the place:** Palace and zoo modules are never auto-laid because the only automatic layout is the AI construction-plan field step (factory `0x141a54960` case 2 → vtable `0x1451c0bd8`, methods `0x14189bf70`/`0x14189c7c0`), and its queue gate `0x1418cf090` requires `R+0x134` (Main limit) > 0, `R+0x173 & 1`, and `R+0x172 == 4` (`0x1418cf158..0x1418cf17c`), while **Palace 249947** ModuleOwner has no `ModuleLimits` at all (assets.xml lines 3106476–3106503) and **Zoo 1010470** has only `<Connector><Limit>500</Limit>` with no Main limit (assets.xml lines 501819–501824), so for both Main limit at config `+0x10` is 0 and the first check `0x1418cf158 66 83 BE 34 01 00 00 00 cmp word [rsi+134h],0` / `0x1418cf16a jle` rejects them. Supporting: player placement creates only the selected object (no module loop, `0x140b47cb0` → validate → `0x140b47a30`); field modules are placed manually (tutorial 151330 `Farmfields Wheat` context 1010262; grain farm module 1010270; module build mode sets owner via `0x140b2a2a0` at `0x140b2a307`); module registration helper `0x14108c8d0` (`rdgs::CPropertyModuleOwner::ChangeModuleRegistration`) called from existing-module update paths `0x140d1a590/0x140d1a7c0/0x140d1a7b0/0x140d1a840/0x141089b10` only walks/recalculates existing module objects, spawns none. *Viewer:* Palace/Zoo show no auto fields; *finds it again:* `0x1418cf158/16a/17c` gate bytes, vtable `0x1451c0bd8`, assets.xml lines above.
- **UNKNOWN / open:** consumer/effect of `BuildsRectengularFreeformFields` (`+0x9E8`) not found; purpose of override `0x1408a5500()+0x38` forcing noise while `World+0xD8=0`; semantic name of `0x141a66e30` area cell grid and its 6-bit flags; later engine validation after AI step enqueues placement via `0x1414964c0`/`0x141a66e30`.

### (g) The fence around the field block, and the baskets / pits: Street ground decal + field Variation cfgs (2026-12-28, subagent 96G, raw `code`/`short`/`bytes` verified)

- **Fence is not a field Variation or a separate module asset.** Cotton Field `1010336` (`agriculture_colony01_03_field`) has `Blocking/GroundDecalAsset 101058` (`HasBuildingBaseTiles 1`) → Street `101058` `BasePlateFenceAgriculture04` (`CfgFileName data/graphics/buildings/production/agriculture_04/props/agriculture_04_fence_system.cfg`, `DecalMapping data/config/street/fencesdecal.txt.bin`, `DecalVariation data/config/street/fencesdecal_var.txt`, `InternalID 21`, `IsGroundDecal 1`, `IsPlazza 1`, `IsLogicRoad 0`, `AdaptGroups FenceBasePlate_And_HiddenFences`, no `NeighborsThatMakeUsAdapt`, StyleRows/Cols default 9 rows × 4 cols). One Street 101058 tile is laid under every field tile (1×1 `BuildBlocker`) and the per-tile 8-neighbour mask picks the fence prop.
- **Ground-decal layout `0x140d07c30`** reads `Blocking` desc, visible asset via `0x140d06900` (`+0x1c`, `GroundDecalAsset`, 0x140d06925 bytes), tests `HasBuildingBaseTiles` (`+0x35`, `0x140d07de1 80 78 35 00`), lays Street on every BuildBlocker tile for objects without `QuayArea` (`0x140d08690`, `0x140c5f3f0`). Viewer already implements this in `rust/files/src/quay_1800.rs` (`lay/laid`). **Viewer:** reused for field tiles; finds it again: `0x140d06925`, `0x140d07de1`.
- **8-neighbour mask `0x140c68f00`:** offsets in `0x1451116f0` bit i=0..7: NW(−1,+1), N(0,+1), NE(+1,+1), E(+1,0), SE(+1,−1), S(0,−1), SW(−1,−1), W(−1,0); a neighbour counts iff same Street record OR `(this record+0x18 & neighbour record+0x14) != 0` (`0x140c69073..8f`); for 101058 `+0x18 = 0` → only same Street GUID (any field tile with GroundDecalAsset 101058, diagonals included). `mask = Σ(counts_i ? 1<<i : 0)` 0..255. Then `picture = fencesdecal.txt.bin[2*mask]`, `turn = file[2*mask+1] & 3` (512 B = 256 pairs). `0x140c6aaa0` special rule only touches Street InternalID 11/12/30/31 (not 101058, ID 21). **Viewer:** already `Numbers::read`/`Quays::laid`, matches.
- **DecalVariation `0x140c6a3c0` → `0x140c71280` … parser `0x140c71390`:** parser reads tokens, accepts only length-1 tokens `S`/`M`/`C` (`0x140c71835 48 83 f9 01`, `0x140c7183f 80 38 53`); shipped `fencesdecal_var.txt` has only `#S ...` lines → zero entries parsed → fence uses `.bin` picture/turn directly, **no hash/random on fences**. (Viewer `Variations::read` also ignores `#S`.)
- **Picture → prop (`0x141dc7cf0` → `0x141dc7f40` → `0x141e05400` builds 72-byte prop slots per grid cell; spawner `0x141dc7350`):** `row = picture / 4`, `col = picture % 4`; spawner reads `node+0xc`: `style = low byte`, `picture = (>>15)&0x3ff`, `turn = (>>25)&3`; if no prop at `style+0x38[picture]`, nothing spawned; else prop at tile with rotation `(0, sin(−turn·π/4), 0, cos(turn·π/4))` (Y by −turn·90°) + cfg base transform. Shipped pictures 0..14 map: 0→prop_01, 1→prop_02, 2→prop_03, 3→prop_04, 4→prop_06 (cfg base +90° Y), 5 none, 6→prop_05, 7→prop_06, 8→prop_06 (base −90° Y), 9 none, 10→prop_07, 11-14 none. Interior tiles (4 orthogonal neighbours, pictures 5/9/11/12/13/14) have no prop → **only outer edge gets fence props**. *Viewer:* `Street::props` already maps cell = row*cols+col and offset; mesh paths `data/graphics/buildings/production/agriculture_04/props/rdm/agriculture_04_prop_01..07_lod0.rdm`.
- **Baskets / crates / barrels ("pits"):** field module `1010336` has 7 `Object/Variations` in document order: `field_01, field_02, field_03, field_04, field_07, field_06, field_05` (note order). Only **Variation index 2 = field_03** (two `wooden_box_empty_01.prp` + `basket_pile_v1.prp`) and **index 5 = field_06** (two `barrel_colony_02.prp` + `basket_pile_v1.prp`) carry extra non-crop props, as static PropContainers in the cfg (`VariationEnabled 0`, `VariationProbability 100`); **not spawned at runtime**. Prop meshes `data/graphics/props/storage/rdm/{wooden_box_empty_01,basket_pile_v1,barrel_colony_02}_lod0.rdm`. No asset/prop/string "pit" exists in 1010336/its cfgs; the "pits" are most likely the two open `wooden_box_empty_01` crates (whether var3/var6 RDM meshes contain more is UNKNOWN, not opened).
- **How a field tile gets its Variation (deterministic tile hash):** Farmfield template has `BuildingModule/PlazaSize 20` → build mode mouse-down `0x140b34670` → `0x140b2b5c0` sees `BuildingModule+0x10 > 0` (property 793 via `0x14200b790` at `0x140b2b6d5`) and sets area flag `+0x173=1`, `+0x174=min(20,40)` (`0x140b2b717`); ghost update `0x140b2c650` takes `0x140b2d460` (area) at `0x140b2ca89`, loops cells and per cell `0x140b33930(arg1, int(x), int(z))` at `0x140b2d7a5`, then create/reuse module `0x140b2f980` (factory `0x1407b9720` → `Create 0x140c0cfe0` skin 0 variation arg4; existing object `SetVariation 0x140c18020`). **`0x140b33930` hash:** if `Building+0x38..+0x40` (`InfluencedByNeighbors`) empty and `Building+0x124` (`BuildModeStartVariation`) == −1 (both true for Farmfield): `variation_raw = mix32(uint32(x) + (uint32(z)<<16) + 0xB0BF)` (`0x140b339aa lea edx,[rbp+0B0BFh]`), stored `+0xa4`, then `variation = variation_raw %u N` (`0x140b33b01 div`, rem to `+0xa4`, `0x140b33b03`), N=7. Same mix32 function as (g)/(a); samples (0,0)→1, (1,0)→6, (0,1)→0, (12,18)→2. Direction also from `mix32(x+(z<<16)+0x1617E)` (`0x140b33a13`), `angle += (h&3)*(π/2)*BuildModeRandomRotation/90`, snapped to quarter turns (`floor((angle+π/4)/(π/2))*(π/2)`, wrap 2π). **Fallback single-object slot `0x140b29d40`:** `BuildModeStartVariation` valid else `(rand()+cur) %u N` (thread CRT rand `0x1443f7aac`); manual Change Variation slot 19 `0x140b2b050` (`AllowChangeVariation +0x121`). *Viewer:* not yet implemented (job 96 layout); *finds again:* `0x140b339aa`, `0x140b33b01`, `0x140b2b6d5`, `0x140b2d7a5`.
- **New data correction to (b):** Cotton Farm **1010331** also has `HardFarmsConfig 1` (assets.xml L548188), `AdditionalModule 269848` (L548182), `ModuleGUID 1010336` (L548179) — the earlier HardFarmsConfig asset list in (b) omitted it. Field `1010336` has `HardFarmsConfig` absent, `BuildModeRandomRotation 180`, `AllowChangeVariation 1`, `PlazaSize 20`. `101058` `DecalVariation` empty in effect. *Finds again:* asset lines 548179/182/188.
- **Left over:** which RDM mesh is straight/corner/end (not rendered); other crop fields' GroundDecalAsset streets not surveyed (101200/101201/101202/102507 have their own `agriculture_0X_fence_system.cfg`).

### (h) The silo and the tractor barn; where they stand; what puts the tractor on the fields (2026-12-28, subagent 96H, raw `code`/`short`/`bytes` verified)

**Shipped data — Cotton Farm 1010331 `ModuleOwner` (assets.xml lines 548171–548190, 548235–548237):** `ModuleLimits/Main/Limit 144`; `ConstructionOptions/Item/ModuleGUID 1010336` (Cotton Field, Farmfield); **`AdditionalModule 269848` `colony01_tractor_module_01 (Tractor)`** ("Tractor Barn", `BuffFactoryModule`); `AdjustModuleOrientationOnceSpecialModuleWasPlaced 1`; **`FertilizerModuleData/Module 25241` `Farm Fertilizer Module Colony01`** ("Fertiliser Silo", `BuffFactoryModule`); `ModuleBuildRadius 0`; `HardFarmsConfig 1`; `FarmType PlantFarm`; `Motorizable/MotorizableType Tractor`. Adjacency flags (`AdditionalModuleMustBeMainBuildingAdjacent`, `FertilizerModuleData/MustBeMainBuildingAdjacent`) absent → 0 (no shipped asset sets either; ctor `0x1422c8c30` zeroes `+0x78/+0x7C` bytes `89 4b 78 88 4b 7c` at `0x1422c8c89`, copy default `0x1422c8d30` `88 43 74 … 88 43 7c` at `0x1422c8e13`). Defaults from properties.xml `DefaultValues/ModuleOwner` (line 2714): **`AdditionalModule` limit 1, `FertilizerModule` limit 1** (also `AddModuleLimit 100`, `ImplicitProductivityModules 1`, `DestroyModulesDuringMoveAllowed 1`); Template FarmBuilding has `ModuleBuildRadius 10`, overridden to 0 by the farm.
- **Tractor barn 269848:** model `data/dlc05/graphics/buildings/production/agriculture_tractor_modules/tractor_module_2x3/tractor_module_colony_01_2x3_01.cfg`; `BuffFactory`: `ProductionBuffs/ProductivityBuff 269979`, `BaseBuff 269980`; `FactoryInputs/Product 270042` (amount 1, storage 10), `CycleTime 300`; `<FeedbackController />` empty.
- **Fertiliser Silo 25241:** model `data/dlc10/graphics/buildings/production/agriculture_silo_02/agriculture_silo_colony_02_01.cfg`; `BuffFactory/ProductionBuffs/ProductivityBuff 25713`; `FactoryInputs/Product 24808` (1, storage 5), `CycleTime 300`; `<FeedbackController />` empty.
- **Buffs:** 269980 "TractorBuff_Fields" `ModuleOwnerUpgrade/ModuleLimitPercent 50`; 269979, 269978 (SiloBuff), 25713 (Fertilizer_Buff) have empty `ModuleOwnerUpgrade` → 0. (Reader `0x1422c8fb0`: `+0x70 AdditionalModule`, `+0x74 Adjacent`, `+0x75 AdjustModuleOrientation`, `+0x78 FertilizerModuleData.Module`, `+0x7C Adjacent`, `+0x80 ModuleBuildRadius`, `+0xA8 FarmType`, `+0xB4 UseSingleModuleUpgrading`; tags `AdditionalModule`, `Module`, `MustBeMainBuildingAdjacent`; `short 0x1422c8fb0` lines `0x1422c9626..9cf0`.)

**Where the silo / barn may stand (slots + rules, PROVEN):**
- **Slot recognition `0x14108c8d0` `rdgs::CPropertyModuleOwner::ChangeModuleRegistration`:** on register/unregister compares module GUID with owner block `+0x70` (`0x14108cb1a 44 39 40 70 cmp [rax+70h],r8d`) and `+0x78` (`0x14108cc16 39 48 78 cmp [rax+78h],ecx`); caches the module building wrapper in runtime property `+0x28/+0x30` (AdditionalModule) or `+0x38/+0x40` (FertilizerModule), clearing on removal. Accessor `0x14108c840` returns the 0xD0-byte value block (`48 8b 41 08` at `0x14108c844`).
- **Can add? `0x14108e400(ownerProp, moduleGuid, flag)`:** accepted if GUID in `ModuleGUID` vector or equals `+0x70`/`+0x78` (`0x14108e478..482`); `type = BuildingModule/ModuleType` word +0x14 of module asset; `count = 0x14108ec20(owner, type, 7)` (counters stride 20 bytes per category at comp+0x58; first int [owner+0x58] = built Main fields); `limit = 0x14108eaa0(owner, type)` (dispatcher: >15→0, 0→`0x14108e6d0`, 3→`0x14109c520`, 5..10→`0x14108e930`, else `i[block+0x10+4*cat]`; bytes `66 83 fa 0f` at `0x14108eaa8`, `8b 44 81 10` at `0x14108eb23`). For Main (type 0) only: `limit_eff = limit + (sumPct * limit) / 100`, `sumPct` = `ModuleLimitPercent` (+0x10 of property 0x341 ModuleOwnerUpgrade, getter `0x14202e390`) of BaseBuff of the alive linked AdditionalModule barn (`BuffFactory+0x30`) and alive linked FertilizerModule silo (`0x140ae19a0`, building `+0x58` bit 0). If `flag!=0` and type 0 adds `min(0x14108eea0(), block+0x8C AddModuleLimit)`. If effective limit 0 and type !=3 → 0x7FFFFFFF; count >= limit → 0; else returns limit − count. **Cotton:** AdditionalModule limit 1, FertilizerModule limit 1 (one barn, one silo); Main limit 144, barn BaseBuff 269980 +50% → **`limit_eff = 144 + 50*144/100 = 216`** (the game's "144 of 216 fields"). Callers `0x140b304a1`, `0x140b2c8d7`, `0x140b4645f`, `0x140b2a307`.
- **Placement geometry `0x14108dcc0(ownerProp, list, refObject, outList, arg5, arg6)`:** reads `+0x70/+0x74` (`v6`) and `+0x78/+0x7C` (`v7`) at `0x14108ddd6..ddf8`; if either set, splits touching candidates (GUID == `+0x70`/`+0x78`, `0x140d04780` touching test: both 1×1 → `|x1−x2|+|z1−z2| == 1`, else oriented-rect `0x141faa980`) into outList; if `+0x80 ModuleBuildRadius != 0` **or** `+0x84 AllowModulesInSameHarbor != 0` (`0x14108df28 41 83 be 80 00 00 00 00 75 0e …`), applies `0x14108f3b0` (sameHarbor → same island tile as rect midpoint via `0x141438870`; else with `R = arg3`, counts cell centres `(x+0.5−cx)^2 + (z+0.5−cz)^2 <= R^2` over rect, true iff inside ≥ outside). **For Cotton Farm 1010331 `+0x74=+0x7C=+0x80=+0x84=0`** (shipped/defaults): ModuleOwner applies **no adjacency or radius restriction** to its barn/silo; any tighter snapping must come from generic build placement (`0x140b32690`/`0x140b453e0`) or UI (UNKNOWN). Callers `0x140b32e28`, `0x140b46752`, `0x140b46d87`. **WRONG, 2026-12-28 (job 104, raw code):** inside `0x14108dcc0` itself the candidate loop runs only when `+0x84 != 0` (`0x14108df4a cmp byte [r14+84h],0; 0x14108df52 je 0x14108e05e`) and calls `0x14108f3b0` with flag=1 (same-island-tile branch, R unused, `0x14108dff8`); the circle branch is used by `0x140b36080`, `0x140b2d460`, `0x140b31da0`, `0x140b32690` on their `+0x84==0` path. See Job 104 (c) below.
- **Orientation snap `0x14108a240`:** when a module is registered (`0x141089d80` at `0x14108a1fb`), if owner FarmType == PlantFarm (`w[+0xa8]==1`) and module type is 4 (AdditionalModule) or 11 (FertilizerModule), the other special slot is not alive, and `+0x75 != 0` (`b[r2+0x75]` at `0x14108a365`), main modules are snapped to axis-aligned quarter turns (RNG picks 0/π or ±π/2, `0x140c19470 SetDirection`, `0x14108a497/0x14108a630`; Cotton has AdjustModuleOrientation = 1).
- **UI helpers (not spawners):** `0x140b280a0` gets owner property 291/block via `0x14108c840`, if `+0x70 != 0` returns record for AdditionalModule GUID (`0x140b280e6`). `0x141098ca0` returns `MotorizableType` word (`word[MotorizableBlock+0x10]`, block via `0x14202b190` property 783; 0xFFFF absent; bytes `0x141098caf..cc3`); `0x14240b960` requires type 1 Tractor + FeatureUnlock 269832 `TractorUnlock`, `0x14240bc10` type 2 Silo + 269999 `SiloUnlock` (animal-farm silo in AdditionalModule +0x70), check BuffFactory `0x142029f90`, set UI flags/hashes `TractorGoingActive`/`TractorIsActive`/`TractorGoingInactive`/`TractorIsInactive` (`0x1441b5630` lazily builds text table, not spawner).

**What puts the tractor on the fields — the region's feedback spawners, not the barn/farm FeedbackController (PROVEN):**
- All three assets 269848/25241/1010331 have empty `<FeedbackController />`. Region South America **5000001** has `FeedbackDescription 141486` (`FeedbackBalancingSouthAmerica`, base 2001096 `FeedbackBalancingModerate`); its `FeedbackSessionDescription/FarmFieldConfig/FarmFieldBuildings/Item Building 1010331` (lines 694412–694430): `PersonSpawners`: `UnitClass 141706` (SA | FarmWorker), `Amount_Default 12`, `Amount_RegularTractor 6`; `VehicleSpawners`: `UnitClass 269966` (no VehicleType → default Tractor; no ShrinksFieldsOnTouch), `UnitClass 25312 VehicleType Fertilizer`.
- properties.xml `DefaultContainerValues/…/VehicleSpawners` (line 4539): `Amount_BaseModulesCount 1`, `Amount_AdditionalModulesCount 2`, `DrivesRegularPattern 1`, `DrivesRectengularInGrid 1`, `VehicleType Tractor`; `PersonSpawners` defaults: `Amount_Default 8`, `Amount_RegularTractor 4`, `WorkingSequenceTimeMin 30000`, `Max 60000`. Unit classes: **269966** FeedbackUnitClass `DefaultBehaviour FarmWorkerMotorized`, `UnitAsset 269969`, `SpecialPathPlannerLayer FarmFields_Vehicle`; **269969** TrafficFeedbackUnit cfg `data/dlc05/graphics/vehicle/agricultural_vehicle/agriculture_vehicle_01_colony_01_front.cfg`, `OverwriteSpeed 0.25`, `TrailerCount 1` trailer `trailer_01_transport_colony_01_back.cfg`; **25312** `FertilizerTractorClass_SouthAmerica` → UnitAsset 25256 cfg `fertilizer_vehicle_tractor_colony.cfg`, trailer rear, same behaviour/layer.
- **Parsers:** `0x142233e80` VehicleSpawners entry: UnitClass +0, Amount_BaseModulesCount +4, Amount_AdditionalModulesCount +8, DrivesRegularPattern +0xC, DrivesRectengularInGrid +0xD, ShrinksFieldsOnTouch +0xE, VehicleType string → dataset word +0x10 (tags `"UnitClass"`, `"Amount_BaseModulesCount"`, `"Amount_AdditionalModulesCount"`, `"ShrinksFieldsOnTouch"`, `"VehicleType"`). `0x142233a00` PersonSpawners entry: UnitClass +0, Amount_Default +4, Amount_RegularTractor +8, Amount_FertilizerOrHarvester +0xC, SuitableWorkSequences bitset +0x10.., WorkingSequenceTimeMin +0x20, Max +0x24. `0x142234170` parses one FarmFieldBuildings/Item (0x38 B: Building +0, person vector +8/+0x10/+0x18, vehicle vector +0x20/+0x28/+0x30) into 0x50-B record. `0x142234f00`/`0x142239600` parse FarmFieldConfig into FeedbackSessionDescription block: vector **+0x288/+0x290**, MemoryLimitGroup word **+0x2A0** (`0x142239cfe..d2a`). Getter `0x142012890` property **390 (0x186)** FeedbackSessionDescription (`0x1420128a6 b8 86 01 00 00`).
- **Init `0x1408f6b20`** loads global asset 2002022 and the region's FeedbackDescription via region config `+0x20`, gets the SessionDescription block with `0x142012890` (`0x1408f6bd1`), calls **`0x140ee43a0(unitManager, block, regionField)`** at `0x1408f6c67`.
- **`0x140ee43a0` builds per-building spawner records** in unit manager map **+0x6BA48**: loops `FarmFieldBuildings` (`block+0x288..+0x290`, stride 0x38), resolves UnitClass indices (unknown dropped), stores person records stride 0x30 and vehicle records stride 0x18 (key index +0, UnitClass +4, Amount_Base +8, Amount_Additional +0xC, Drives* +0x10/+0x11, Shrinks +0x12, VehicleType word +0x14). Per building reads ModuleOwner block (`0x14200c590`): **`+0x40 MainLimit = i[block+0x10]`** (`0x140ee656a`); **bonusA** from `Motorizable` block (`0x14202b190` property 783): type 1 Tractor loads assets 269980 (`0x41E9C`) and 269979 (`0x41E9B`), sums `i[0x14202e390(asset)+0x10]` (`ModuleLimitPercent`), type 2 Silo loads 269978 (`0x41E9A`), else 0; **`bonusA = trunc(sum * MainLimit / 100)`** (`0x140ee664c..61`, signed magic `0x51EB851F` `sar 5`) → **record+0x44** (high dword +0x48 = 0); **bonusB**: if `block+0x78` != 0, gets silo asset's BuffFactory block (`0x142029f90` property 0x2FD): if `BaseBuffScope` word +0x34 == 1 adds BaseBuff `ModuleOwnerUpgrade+0x10` (+0x30 vector), if `ProductionBuffScope` word +0x28 == 1 adds the last ProductionBuff in vector +0x10..+0x18; **`bonusB = trunc((basePct + prodPct)/100.0 * MainLimit)`** (`0x140ee676b..78a`) → **record+0x4C**. Writes `+0x40=144`, `+0x44=72`, `+0x48=0`, `+0x4C=0` for Cotton (`i[r70+0x40]=s_208`, `d[r70+0x44]=s_204` at `0x140ee67cb/d3`).
- **`0x140ee8c50`** fills unit manager hash map **+0x6D0F8** per building GUID: bit 1 (2) if PersonSpawners non-empty, bit 2 (4) if VehicleSpawners non-empty; lookup **`0x140ef8600`** returns flags word.
- **`0x140bee030`** builds area spawn-slot list (entries 0x30 B): person slot `+0x29=0`; vehicle slot **`+0x29=1`**, **`+0x2A` word VehicleType** from record+0x14 (`0x140bee5b8..d5`).
- **Target recompute `0x140beeb00` / `0x140beeea0` / `0x140beec00`:** `0x140beeb00` calls `0x140beeea0` and sums person targets × quality factor `0x140ee4340` (vector +0x624C0, shipped 0.3/0.6/1/1.2/1.5) into area +0xC0. Mask bits: **bit 0** = AdditionalModule (+0x28 pair) alive/working and building record has VehicleSpawner VehicleType 0 (Tractor); **bit 1** = same VehicleType 1 (Harvester); **bit 2** = FertilizerModule (+0x38 pair) alive/working. alive = `0x140ae19a0(handle)` and `b[moduleObj+0x58]&1`; working = `0x140c0fe70(moduleObj)` non-null, `b[+0x200]==0`, `f[+0x13C] > 0`; farm factor `xmm7 = b[obj+0x200]!=0 ? 0 : f[obj+0x13C]`. `arg3 = i[ModuleOwnerObject+0x58]` = built Main fields count (`0x140bef031..1a8`).
  - **Vehicle count formula (`0x140beec00`):** `t = w[slot+0x2A]`; if `t >= 3` throw; if `mask bit t == 0` → 0; if `builtFields < 20` → 0; `base = i[record+0x40]`; `cap = base + Σ_{k=0..2, bit k in mask} i[record+0x44+4k]`; if `cap > base`: `v4 = clamp((builtFields − base) / (cap − base), 0, 1)` else `v4 = 1`; `r = 0x140c39b60(record, unitClassIndex)`; `B = i[r+4]` (Amount_BaseModulesCount), `A = i[r+8]` (Amount_AdditionalModulesCount); **`total = round( ((1−v4)*B + v4*A) * min(1, productivity) )`** (`0x140beed5a f2 = 0x14499c6a4(...)`); if `min(1, productivity) > 0.2` and `B > 0` and `total < 1` → `total = 1` (`0x140beed6b..6f`); distribute `total` round-robin one by one over active types in order k=0,1,2 (bits in mask), return count for slot type t (`0x140beed7d..de7`).
  - **Person count formula:** `r = 0x140c39c00(record, unitClassIndex)`; `factor = max(clamp(productivity,1,2), min(2, builtFields/base)) * min(1, productivity)`; `amount = (mask & 6) ? i[r+0xC] Amount_FertilizerOrHarvester : (mask & 1) ? i[r+8] Amount_RegularTractor : i[r+4] Amount_Default`; `count = round(amount * factor)` (`0x140beee17..7c`).
  - **Why 144 of 216:** Cotton cap = `144 + 72 (bit0) + 0 (bit1) + 0 (bit2) = 216`. At builtFields 144, `v4 = 0` → `total = round(1 * min(1,prod)) = 1` when productivity ≥ 1; active types bits 0 and 2 → round-robin gives 1 Tractor, 0 Fertilizer. At builtFields ≥ 180 ratio ≥ 0.5 → `(0.5*1 + 0.5*2) = 1.5` → round 2 → 1 Tractor + 1 Fertilizer; at 216, `v4=1` → total 2 → 1 each. Only barn active (no silo) → all to Tractor (1 at 144, 2 high). Barn/silo not working → mask bits 0 → target 0.
- **Spawner tick `0x140bef4e0`** (table slot `0x14510fc70`): picks buildings with spawn slots below target; for motorized slots (`b[slot+0x29]!=0`) requires `now − buildingEntry+0x48 >= 10000 ms` (`0x140bef72f 48 3D 10 27 00 00 cmp rax,2710h`) since last spawn; resolves UnitClass via `0x140ee4160`/`0x140eff800`, spawns feedback unit via `0x141888b90`.
- **Where the tractor drives:** `FarmWorkerMotorized` behaviour + `SpecialPathPlannerLayer FarmFields_Vehicle` (unit classes 269966/25312); `ShrinksFieldsOnTouch`, `DrivesRegularPattern`, `DrivesRectengularInGrid` are stored in the vehicle record (+0x10/+0x11/+0x12) but their path consumers were not traced (UNKNOWN); `ShrinksFieldsOnTouch` absent on Cotton's 269966 (present on Harvester entries of other farms e.g. Caoutchouc 1010333 using 269967).
- **Viewer:** draw barn/silo as one AdditionalModule + one FertilizerModule slot (ModuleBuildRadius 0 → no ModuleOwner radius check); max fields with working barn = `MainLimit + trunc(50*MainLimit/100)` = 216; tractor/fertilizer unit counts from spawner records + formulas above; motorized spawn interval ≥ 10 s. *Finds it again:* `0x14108cb1a`/`0x14108cc16` (slot match), `0x14108e478` (`+0x70` compare), `0x140ee664c`/`0x140ee676b` (bonus), `0x140beed5a`/`0x140bef72f` (counts/10 s), `0x1420128a6` (property 390), strings `TractorUnlock`/`SiloUnlock`/`FarmFieldConfig`/`VehicleSpawners`.
- **Left over / UNKNOWN:** semantic names of Factory7/BuffFactory fields `+0x200` and `+0x13C` (gate/factor); VehicleType enum order (0 Tractor / 1 Harvester / 2 Fertilizer) inferred from dataset order/defaults; consumers of `ShrinksFieldsOnTouch`/`DrivesRegularPattern`/`DrivesRectengularInGrid` and the field-tile path planner; oriented-rect interior formula of `0x141faa980`; UI snapping beyond ModuleOwner for Cotton (no ModuleOwner-level constraint active).

### Job 104 (c) `ModuleBuildRadius` in Anno 1800: unit and points measured (2026-12-28, raw `code`/`bytes` verified) — **confirmed 2026-12-29 (job 123): radius predicate `0x14108f3b0` inside>=outside, `0x140b36080` returns 1 when +0x80==0 && +0x84==0, `0x14108e400` GUID/count/limit formula and Cotton 216; radius skipped in `0x140b2d460`/`0x140b31da0` when R=0; web lead "fields must touch" WRONG for 1800 player placement (no Main-module adjacency test); see Job 123 below.**

confirmed 2026-12-28 by `checks`, read again in today's exe: the middle is the owner's position (0x140b360dd, 0x140b360e3) and a
module is allowed when at least as many of its tiles' middles lie inside the circle as outside (0x14108f3b0, end 0x14108f929 to
0x14108f937). NOT read again: the reader of the tag and how the rectangle of the module is made.
confirmed 2026-12-28 by `files`, read again in today's exe: the count of the tiles inside and outside (0x14108f3b0, the end 0x14108f931), the place of the building as the middle (0x140b360c2 to 0x140b360e9), and that the box of the module is that of its `BuildBlocker` (0x140caabdd, written to +0x80 before 0x140caad18). Used in `rust/files/src/placement.rs` (`Placement::reach`, `is_near`). Not read again: the other callers.


**Answer in short.** In Anno 1800 `ModuleBuildRadius` counts **tiles** (1 unit = 1 island tile, the same coordinate unit as the tile grid and object Position), stored as signed int32 at `ModuleOwner` block **`+0x80`** (reader `0x1422c8fb0`; `0x1422c96e4 lea r8,[rsi+80h]; 0x1422c96eb lea rdx,[0x1452e7f18] "ModuleBuildRadius"; 0x1422c96f5 call 0x140090840`). Default 0 (absent tag inherits parent; no `ModuleBuildRadius` in `properties.xml` `DefaultValues/ModuleOwner` line 2714; `properties-toolone.xml` description: "set to 0 if modules have to be build adjacent"). The radius is measured **from the owner object's Position field `(f[ownerObj+0x40], f[ownerObj+0x48])`** (its world tile coordinate / origin anchor; for ordinary symmetric footprints this is the footprint middle; not rim/edge/corner and not a module anchor) to the **centres `(x+0.5, z+0.5)` of the candidate's footprint tiles** (`rect` from `0x140caea10`/`0x140c11c60`). With `AllowModulesInSameHarbor` (`block+0x84`) = 0: `R2 = float(int32_mul(R,R))`; count candidate rect cells `x=minX..maxX-1`, `z=minZ..maxZ-1` whose centre is inside (`dx²+dz² <= R2`, centre exactly on circle counts inside); return `inside >= outside` (tie accepted; at least half the candidate's footprint tiles inside the radius). With `block+0x84 != 0` the radius is ignored: compare the island tile id of `int(ownerPos)` with that of the candidate rect midpoint `((minX+maxX)/2, (minZ+maxZ)/2)` (`0x141438870`, 16x16 blocks, 0xFFFF outside). `0x14108dcc0` uses the circle branch only through callers with `+0x84==0`? **WRONG, 2026-12-28 (job 104):** as written in job 96 line 688, inside `0x14108dcc0` itself the candidate loop runs only when `+0x84 != 0` (`0x14108df4a cmp byte [r14+84h],0; 0x14108df52 je 0x14108e05e`) and then calls `0x14108f3b0` with flag=1 (same-island-tile branch, R unused); the circle branch is used by `0x140b36080`, `0x140b2d460`, `0x140b31da0`, `0x140b32690` (and only through their `+0x84==0` path).

**Evidence / formulas.**
- **Radius rule `0x14108f3b0(center*, rect*, R:int32, sameHarbor:u8)` (1434 B):** inputs `center=(f[arg1],f[arg1+4])`; `rect=i32[4]` at arg2 `{minX,minZ,maxX,maxZ}` (max exclusive, floor/ceil of rotated candidate footprint, built by `0x140caea10`/`0x140c11c60` at `0x140caea67..`, `0x140c11c60`); `R=arg3`; `flag=arg4`. If `flag==0` (`0x14108f3c8 45 84 C9; 0x14108f3cb je 0x14108f45d`): `R2 = float(R*R)` (`0x14108f564 8B C6; 0x14108f566 0F AF C6 imul eax,esi; cvtdq2ps`), loops rect cells; `dx = px - (float(x)+0.5)`, `dz = pz - (float(z)+0.5)` (`0.5` const `0x14550d700`, loaded `0x14108f47e`); `inside += (dx²+dz² <= R2)` (`comiss`/`cmovbe`), else `outside++`; return `inside >= outside` (`0x14108f931 41 3B C8; 0x14108f934 0F 9D C0 setge al`). If `flag!=0` (`0x14108f3d1..0x14108f458`): `tileOwner = 0x141438870(grid, int(px), int(pz))` (`0x14108f410`; trunc); `mid = ((minX+maxX)/2, (minZ+maxZ)/2)` integer trunc (`0x14108f41c..432`); `tileRect = 0x141438870(grid, mid.x, mid.z)` (`0x14108f44a`); return `tileOwner == tileRect` (`0x14108f452 cmp bp,si; sete al`). `0x141438870` maps tile to 16x16 block (`row=z/16, col=x/16`, block ptr `grid+0x10`, inside block `((x&15)|((z&15)<<4))*2`, 0xFFFF if block null). Range: R shipped 0,7,9,10,12, AI clamp min(255,…); float32 SSE arithmetic; `R*R` int32 before float. *What it does:* decides whether a candidate module stands within the owner's ModuleBuildRadius. *Viewer:* not used yet; `rust/files/src/modules.rs:59,213` reads raw value and comment says unit not looked up; `rust/app/src/owned.rs:92` prints it. *Finds it again:* `45 84 C9 0F 84 8C 00 00 00` at `0x14108f3c8`, `8B C6 0F AF C6` at `0x14108f564`, `41 3B C8 0F 9D C0` at `0x14108f931`, const `0x14550d700`.
- **Owner point wrapper `0x140b36080(obj, item, ownerObj)` (138 B):** returns 1 if ownerObj null / no `ModuleOwner` block (`0x14200c590` property 0x123) / (`+0x80==0 && +0x84==0`); else loads `f[ownerObj+0x40]` (`0x140b360c2 F3 0F 10 43 40`), `f[ownerObj+0x48]` (`0x140b360cb F3 0F 10 4B 48`), stores to local centre `[rsp+30/+34]`, passes `rect = item+8`, `R=i[block+0x80]`, flag `b[block+0x84]` (`0x140b360d5`) and calls `0x14108f3b0` (`0x140b360e9 E8 C2 92 55 00`). *What it does:* supplies the owner Position as circle centre. *Viewer:* not used; *finds it again:* `0x140b360c2..e9`, bytes `44 8B 80 80 00 00 00`/`44 38 80 84 00 00 00`; callers `0x140b2c26d`, `0x140b462c9`.
- **`CGameObject` Position meaning:** x `+0x40`, y `+0x44`, z `+0x48`, yaw `+0x4c` (stored in `Create 0x140c0cfe0`: `0x140c0d0e4` d[+0x40], `0x140c0d0ec` i[+0x48]); the same units as tile grid (`int(pos)` feeds `0x141438870` tile lookup); it is the object's origin/anchor; footprint local bounds are stored separately around it (`0x140caea10` rotates local bounds then adds position), AI record computes centre offset `((minX+maxX)/2,(minZ+maxZ)/2)` separately at `0x1418cd71c` rather than replacing Position; footprint generator `0x140d13e80` sets symmetric bounds `-w*0.5/+w*0.5`, `-1.5/+1.5` (e.g. `f[+0x80]=-w*0.5, f[+0x88]=+w*0.5, +0x84=-1.5, +0x8c=+1.5`); rotation compensation `0x140c18180` shifts Position by (old centre - new centre) to keep footprint in place. *What it does:* defines the owner reference point as object Position. *Viewer:* layouts.rs/saves writes Position/Direction; not used for radius; *finds it again:* `0x140b360c2/cb`, `0x140c0d0e4/0ec`, `0x140d13e80`, `0x140c18180`.
- **Candidate rect:** footprint info at `candidateObj+0x30`; local bounds `f[+0x80]=minX`, `f[+0x84]=minZ`, `f[+0x88]=maxX`, `f[+0x8c]=maxZ`; `0x140caea10(fpInfo, rectOut, position{x,z}, yaw)` rotates four corners by yaw (quarter-turn shortcut 0/90/180/270 else sin/cos), adds position directly, then `floorf(min)`/`ceilf(max)` (`0x144c0af48`/`0x14499c1dc`) to integer rect; `0x140c11c60(obj, rectOut, 0)` does the same from `obj+0x30/+0x40/+0x48/+0x4c`. *What it does:* gives the candidate module's tile rectangle checked against radius. *Viewer:* not used; *finds it again:* `0x140caea10`, `0x140c11c60`.
- **Consumers of `ModuleBuildRadius` (+0x80):** central predicate `0x14108f3b0` plus:
  - `0x140b36080` (above; callers `0x140b2c190` ghost item error bit `0x10` at `0x140b2c276 or edi,10h`, call `0x140b2c26d`; `0x140b453e0` stamp placement at `0x140b462c9`, clears record valid at `0x140b462d2`; `0x140b2d460` area/farm-field drag cell check at `0x140b2da03`; `0x140b31da0` cell validity error 16 at `0x140b3264c/659`; `0x140b32690` candidate filter at `0x140b32c66`).
  - `0x140b2c190` (628 B): build-mode ghost/cursor per-item validity bitmask; builds candidate centre/rect (`0x140caea10`/1x1), calls `0x140b36080` (`0x140b2c26d E8 0E 9E 00 00`); false sets bit `0x10` (`0x140b2c276 83 CF 10`); called from ghost update `0x140b2c650` (`0x140b2ca56`). *Viewer:* not used; *finds it again:* `0x140b2c26d/276`.
  - `0x140b2d460` (4871 B): dragged area/farm fields; loops dragged cells, gets ModuleOwner block for `v49=q[v30+0x18]`; if `+0x80!=0 || +0x84!=0` calls `0x14108f3b0(center=f[v49+0x40/+0x48], rect from look info q[v30+0x48] via 0x140caea10 or 1x1 cell, R, flag)` (`0x140b2da03`); failure rejects cell (`0x140b2da0a je 0x140b2dc01`), success creates/reuses field `0x140b2f980`; called `0x140b2c650` at `0x140b2ca89`. *Viewer:* not used; *finds it again:* `0x140b2d9d1/9e6`, `0x140b2da03`.
  - `0x140b31da0`: per-cell area-drag validity, returns code in i[arg2] (4 overlap, 16 radius): calls `0x14108f3b0(center=q[v1+0x20]+0x40/+0x48, rect=arg3+8, R=block+0x80, flag=block+0x84)` at `0x140b3264c`; false stores 16 at `0x140b32659`. *Viewer:* not used; *finds it again:* `0x140b3264c/659`.
  - `0x140b32690`: gathers/filters candidate modules of owner (`arg1+0xb8`/`+0x140`), rect `0x140c11c60`, centre `home_18+0x40/+0x48`, call `0x14108f3b0` at `0x140b32c66`; failing skipped; later filtered by `0x14108dcc0` at `0x140b32e28`; called from `0x140b34ef0` (`0x140b350ca`). *Viewer:* not used; *finds it again:* `0x140b32c66/2e28`.
  - `0x140b453e0`: stamp placement; builds record pos `x'=sx cos t - sz sin t + base+0x40 + 0.5` (and z), rect `0x140caea10`/1x1, calls `0x140b36080` at `0x140b462c9`; fail clears valid `b[v60+0x40]=0` (`0x140b462d2`); also `0x14108dcc0` at `0x140b46752/0x140b46d87`, quota `0x14108e400` at `0x140b4645f`. *Viewer:* not used; *finds it again:* `0x140b462c9/d2`, `0x140b4628e`.
  - `0x14108dcc0`: candidate partition around owner (adjacency/extra flags; reads `+0x80/+0x84` at `0x14108df28/df32`); **only when `+0x84 != 0`** loops candidates (`0x14108df4a cmp byte [r14+84h],0; 0x14108df52 je 0x14108e05e`), rect `0x140c11c60`, centre `q[arg1+8]+0x40/+0x48`, calls `0x14108f3b0(...,R,+0x84=1)` at `0x14108dff8` (same-island-tile branch, R unused). When `+0x84==0` no radius loop in this function. *Viewer:* not used; *finds it again:* `0x14108df4a/52`, `0x14108dff8`.
  - Non-placement `+0x80` readers: `0x1402965b0` HardFarmParams selector returns 1 early when `i[block+0x80]>0` (`0x1402968ad`, called `0x141089d80` at `0x141089e74`, sets object condition bit 26 via `0x1410674d0`); `0x1418ccad0` AI construction-plan record builder clamps `i[block+0x80]` to 255 into byte at `t7+0x14e` (`0x1418cd007` compare 0xFF cmova, `0x1418cd00d` byte store). *Viewer:* not used; *finds it again:* those addresses.
- **Shipped data:** `templates.xml`: `ModuleBuildRadius 10` 5× (FarmBuilding L31208, FarmBuilding_BuildPermit L31339, FarmBuilding_Electrifiable L31471, RecipeFarm L33071, FarmBuilding_Arctic L36336); `assets.xml` overrides: 0 (32×), 7 (8×), 12 (3×), 9 (1×), 10 asset 859 Special_Fuel_GGJ L1445; examples 1010262 Grain Farm 0 L485699, 1010263 Cattle Farm 7 L485902, 1010264 Hop Farm 0 L486110, 1010269 Pig Farm 7, 114439 Sanga 9 L3264407, 24836 L4253772 12 (`about ModuleBuildRadius` counts match). *Viewer:* raw numbers in modules.rs; *finds it again:* tag text `0x1452e7f18` and assets/templates lines.

**UNKNOWN (c):** how the AI record byte `t7+0x14e` is used; exact world-scale definition beyond "1 tile = 1 unit" (same coordinate unit as island tile indices and stamp Pos in tiles); precise vertex meaning of non-symmetric footprint local bounds (radius test never uses their centre).

## Job 119 (Anno 1800, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`properties.xml`/`templates.xml`): how a building with FreeAreaProductivity gets its productivity — PROVEN unless marked

confirmed 2026-12-29 by `checks`, read again in today's exe: where the parser puts the tags (0x1422474a0), flat then percent with the
clamp by sign (0x1422471d0), the target of trees (0x140d5dedc), the productivity (0x140d5dee0 to 0x140d5df31), the radius of at most
30, the circle <= R * R, a tile shared as 1 / cover (0x140d5d765, 0x140d5d770) and taken by a higher Prio (0x140d5d80b).
WRONG, 2026-12-29: the half tile is the other way round. x and z each on their own get 0.5 when the building's coordinate IS whole
(0x140d5d04e to 0x140d5d055 sets the flag when float(int(x)) == x, 0x140d5d150 to 0x140d5d157 adds the half when it is set; the same
test in 0x140d61e72 to 0x140d61eb2). R = 9 has 253 tiles without a half, 250 with one and 256 with both. Our
`rust/files/src/work_area.rs` has it right.
WRONG, 2026-12-29: the comparison of the two objects' ids is not without use. It changes no weight, but where the other's id is lower
the flag becomes 0 (0x140d5d7d7 to 0x140d5d7de), and with 0 the building lays no `AdditionalTreeProp` there (0x140d5da93, the call
0x140d5db35): on a shared tile only the building with the lowest id lays it. Not used by our program.
confirmed 2026-12-29 by `files` (F47): N counts every tile of the circle before any test (0x140d5d198, 0x140d5d19e), so also those under the
building; a hit of the query for a tile ends that tile and is not compared with the building itself (0x140d5d45b); the middle of another
area is moved half a tile by its own flags (0x140d5d726 to 0x140d5d75f). Our program uses it: `Areas::counted` in `rust/files/src/work_area.rs`
gives the free tiles and the productivity for the card.
NOT read again: the hash of `PlantPercent` beyond its formula in `short`, and the counts of the shipped files.

**Short answer.** `FreeAreaProductivity` (`CPropertyFreeAreaProductivity`) is parsed by `0x1422474a0`; the tick `0x140d5ca40` builds the tile/quarter grid in radius `R = min(trunc(InfluenceRadius), 30)`, counts the `N` cells of the circle, tests each free-land cell against blockers/terrain/buildings, weights free cells `S = Σ 1/(1+cover)` (overlap sharing; **not** "placed first"), and computes `area% = S * 100 / N`. `NeededAreaPercent` (`+0x14`, default 60) plus item modifiers is the threshold; productivity is `1.0` if `area% >= needed`, `MinProductivityFactor` if `area% <= 0`, else `Min + (1 - Min) * area% / needed`, stored at `prop+0x18`. When `target = trunc(needed) * asset[+0x38] * N / 10000` is 0, no free-queue exists (`i[prop+0x1c] == 0`) and `PlantTree` (`+0x3e`) is 0, productivity is forced to 0. `prop+0x1c` is the count of good-tree tiles (not the numerator of `area%`). **Viewer today:** `rust/files/src/work_area.rs` reads `influenceradius`/`neededareapercent`/`freeareatype` and mirrors the circle rule; `desk/whole.rs` prints the static line only; no share/productivity computation, no card "188 of 240 tiles" yet.

### (a) Reader, tick, and the formula whole

- **Parser `0x1422474a0`** (839 B, `BBGH::vfunc1`, class table entry `0x1452ed958`): reads each field with the named XML accessor (`0x140090960` float/int, `0x140090840` int, `0x140090ab0` int64, `0x140077d90` bool, `0x140077b40` string→enum). Field layout (all offsets verified by tag string + store in today's exe):
  - `+0x10` `InfluenceRadius` f32 (`0x1422474d3` call, tag `"InfluenceRadius"` @`0x1452defc0`);
  - `+0x14` `NeededAreaPercent` f32 (`0x1422474e6` call, tag `"NeededAreaPercent"` @`0x1452defa8`);
  - `+0x18` `MinProductivityFactor` f32 (`0x1422474f9`, tag @`0x1452defe0`);
  - `+0x1c` `FreeAreaType` i16 (`0x142247641` `w[arg1+0x1c] = v2`; string→enum against the 20-entry table `0x1452d1fb0` at `0x142247590…0x142247627`, loop `< 20`; `[NONE]`/invalid → −1; default when absent = the 20-name table's default; shipped values: `None`=0 … `CypressTrees`=10, `Lumberjack` default; see UNKNOWN for `[NONE]`);
  - `+0x20` `GrowingTime` i64 (`0x142247654`, tag @`0x1452defd0`);
  - `+0x28` `MaxWorkerAmount` i32 (`0x142247667`, @`0x1452df018`);
  - `+0x2c` `AdditionalWorkerForForestation` i32 (`0x14224767a`, @`0x1452deff8`);
  - `+0x30` `WorkerPause` i64 (`0x14224768d`, @`0x1452def20`);
  - `+0x38` `InitializeForestMinTreeAreaPercent` i32 (`0x1422476a0`, @`0x1452deef8`);
  - `+0x3c` `CutTree` bool (`0x1422476b6`, @`0x1452def40`), `+0x3d` `CleanWrongTree` bool (`0x1422476cc`, @`0x1452def30`), `+0x3e` `PlantTree` bool (`0x1422476e2`, @`0x1452def60`), `+0x3f` `ShowCollectFeedback` bool (`0x1422476f8`, @`0x1452def48`);
  - `+0x40` `WayTime` i64 (`0x14224770b`, @`0x1451e2268`);
  - `+0x48` `AdditionalTreePropPercent` i32 (`0x14224771e`, @`0x1452def88`); `+0x50` `AdditionalTreeProp` (`0x14224772d`, presence test `0x14008cbc0` @`0x1452def70`); `+0x58` `HideGrassInRange` bool (per parser tail; reader confirmed by summary, field listed in data defaults).
  - *What it does:* parses one all-area's rules from the asset property block. *Viewer:* `work_area.rs` reads the same tags statically. *Finds again:* tag strings above and calls at `0x1422474d3`/`0x1422474e6`/`0x1422474f9`/`0x142247654`… inside `0x1422474a0`.

- **Tick `0x140d5ca40`** (5952 B; called from `0x140d5e3d0` at `0x140d5e450` as `0x140d5ca40(arg1, 0, arg1+0x18, arg1+0x1c, 0, 0)`, and second caller `0x140260610` at `0x14026090c` with mode flag 1). Signature: `arg1` = component, `arg2` = mode byte, `arg3` = out productivity f32 (`comp+0x18`), `arg4` = out good-tree count i32 (`comp+0x1c`), `arg5` = extra percent f32 (0 in real update), `arg6` = extra. Initialises output `f[arg3] = 1.0` at `0x140d5cac0` (`41 C7 00 00 00 80 3F`).
  - **Radius and cells:** `R = min(trunc(InfluenceRadius), 30)`; grid loop uses `max(R, 1)`; circle cells `(bx+i+fx, bz+j+fz)` for `i,j` in `[-R..R]`; `fx = fz = 0.5` if building coordinate is not on a whole tile else 0; a cell is inside iff `(i+fx)^2 + (j+fz)^2 <= R^2`; `N` = number of cells inside (`tiles in circle`, `v315`).
  - **Free cells:** a cell in the circle contributes to `S` only if it passes all pre-count checks: same land record (`0x140afded0`); tile flag bit 0 (`0x140aff4a0`) = `height > MinimumStreetHeight (0.1)` and world bit 0; island grids `q[island+0x70]` bit = 1 and `q[island+0x88]` bit = 0 (`0x140d5d222..2b6`, `0x140d5d37d..3d3`); island `+0x40` record `+0x34` bit 2; preview exclusion; no building (`0x140cb2780`); overlap tests (below). For each free cell, weight `w = 1/(1+cover)`, `S += w`, `cover` = number of same-type overlapping areas covering the cell (starting 0 for self).
  - **Area percent:** `area% = S * 100 / float(N)` (`0x140d5df04`: `t52 = v48 * 100 / float(v315)`, then `comiss xmm12, xmm0; jae`).
  - **Needed percent:** `base = NeededAreaPercent` (`f[prop+0x14]`) + item modifiers via `0x1422471d0(asset, bonusList)` (property 846 `FactoryUpgrade` list: additive entries `Value i16 +0x68` with `Percental byte +0x6a == 0` and percent entries `+0x6a == 1`: `baseMod = base + flat; needed = baseMod + baseMod * pct / 100`; sign clamp keeps the sign of `baseMod`; then `needed_eff = needed + arg5`; in the real tick `arg5 = 0`). `f34 = 0x1422471d0(...)` returns the modified needed percent; `needed_eff = f34 + float(arg5)`.
  - **Target tree count:** `target = trunc(needed_eff) * i[asset+0x38] * N / 10000` (`0x140d5dedc`: `f3 0f 2c c8` = cvttss2si of needed, `imul ecx, [rbx+38h]`, `imul ecx, [rsp+0x30]` (`N`), `* 10000` magic division `0x68f7e9` shift 12) stored at `prop+0x20` (`i[v47+0x20] = t51`). Also earlier: if `q[0x1462d5b88]` is non-zero and not 8 and `b[q[q[0x1462d5b88]+0x28]+0x93] != 0`, `prop+0x20` is zeroed at `0x140d5deb8`.
  - **Productivity branch (whole):**
    1. If `target == 0` AND `i[prop+0x1c] == 0` AND `b[asset+0x3e] == 0` (`PlantTree == 0`) → `f[arg3] = 0` (`0x140d5dee0..defb`: `i[home_20] == 0`, `b[t50+0x3e] == 0`, then `mov dword [rax], r14d` = 0) and skip to end of branch (`0x140d5df36`).
    2. Else if `area% >= needed_eff` → keep initial `1.0` (no store; jumps to `0x140d5df36`).
    3. Else `Min = f[asset+0x18]`; `f[arg3] = Min` (`0x140d5df12`); if `area% > 0` then `f[arg3] = (1 - Min) * area% / needed_eff + Min` (`0x140d5df31`: `(1 - f[t50+0x18]) * t52 / (f34 + float(arg5)) + t53`); if `area% <= 0` leave `Min`. (Range with `Min` in `[0,1]`: `[Min, 1]`; if `Min` default 0 → linear `area%/needed`, floor 0; the code also writes `f[arg3] = Min` for `area% <= 0`.)
  - **`prop+0x1c`** is the good-tree tile count (incremented when a tile becomes a valid tree slot; updated in `0x140d5e180` on tile change), **not** the `area%` numerator; `prop+0x20` is the target; `prop+0x18` is the productivity factor. *What it does:* computes an all-area building's productivity factor from free-land share in its circle. *Viewer:* not computed today; `work_area.rs` only parses tags and geometry. *Finds again:* `0x140d5ca40`, constants/bytes at `0x140d5cac0` (`3F800000`), `0x140d5dee0..0x140d5df31`, `0x140d5dedc`, helper `0x1422471d0`.

### (b) How two overlapping areas share tiles

- Overlap query message `0x304` (772) built by `0x140d60cc0` (458 B; called at `0x140d5cc4a` inside the tick), functor vtable `0x145121668`, observer `0x140d76890` (304 B; table entry `0x145121678`).
- Filter: another area of the **same `FreeAreaType`** is a candidate (cover++ for each); a **different** type is a candidate only if `Prio_B > Prio_A` and distance `<= R_A + R_B`; a higher-Prio different type **skips the tile for A** (takes it fully: A does not count it and gives it weight 0? code skips the cell for A); equal- or lower-Prio different types do not interact. Same type overlaps share the cell as `1/(1+cover)` per area. `Prio` comes from the region `Trees` table (below). The old note "a tile is left out when ... that building was placed first" is **WRONG** (`free-area.md` line 116 marked 2026-12-29).
- *What it does:* resolves overlapping work areas by type priority and equal sharing. *Viewer:* not implemented. *Finds again:* message `0x304`, functor vtable `0x145121668`, observer `0x140d76890`, call `0x140d60cc0` at `0x140d5cc4a`.

### (c) What FreeAreaType changes

- `FreeAreaType` (`i16 +0x1c`, 20-name string table `0x1452d1fb0`, default Lumberjack) selects the region `Trees` entry used for tree planting: region config `0x142026190(0x142368600(regionGUID))`, fixed table 20 entries × 12 B at `+0x1140`: `GUID`, `Prio +0x1144`, `PlantPercent +0x1148`. `PlantPercent` drives the tree-slot mask `prop+0x60` by the mix32/hash at `0x140d5dc4b`..`0x140d5dc72` (`seed*0xB0BF (45247) + int(x)<<16 + int(z)`, then xor-shift; keep tile if `hash % 100 < PlantPercent`); tree slot tiles and target `+0x20` drive the worker/tree system (job 121). `None` (index 0) and `[NONE]` (−1) have no shipped tree asset. `Prio` in the same entry feeds the overlap rule in (b). Also `FreeAreaType` selects `Trees[type]` tree asset for planting (`0x1408d4e50` / job 121).
- *Viewer:* `work_area.rs` reads `freeareatype`; region `Trees` table parsed in `work_area.rs`? (work_area reads tags; tree marking per job 100/103). *Finds again:* enum table `0x1452d1fb0`; region table offsets `+0x1140/+0x1144/+0x1148`; hash `0x140d5dc4b..0x140d5dc72`.

### Shipped data checked

- `properties.xml:13312` `FreeAreaProductivity` DefaultValues: `NeededAreaPercent 60`, `FreeAreaType Lumberjack`, `GrowingTime 480000`, `InitializeForestMinTreeAreaPercent 20`, `CutTree 1`, `CleanWrongTree 1`, `PlantTree 1`, `HideGrassInRange 1`.
- `assets.xml`: `FreeAreaProductivity` blocks set `NeededAreaPercent` 80 on 13 buildings, 30 on 1; defaults fill the rest. Lumberjack 1010266 (`agriculture_05` Timber Yard): `InfluenceRadius 9`, `NeededAreaPercent 80`, `MaxWorkerAmount 3`, `AdditionalWorkerForForestation 9`, `WorkerPause 10000` → circle R=9 has 253 tiles; target `80 * 20 * 253 / 10000 = 40` trees; minimal needed free share 80 %.
- Card's "188 of 240 tiles, 98 %" numbers: `240`/`188` remain UNKNOWN as literal card inputs (the engine's `N` for R=9 is 253 cells of the circle; the card text source not found).

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What code does | Viewer today | Finds again |
|---|---|---|---|
| `0x1422474a0` 839 B, table `0x1452ed958`; calls `0x1422474d3` (`InfluenceRadius` +0x10), `0x1422474e6` (`NeededAreaPercent` +0x14), `0x1422474f9` (`MinProductivityFactor` +0x18), `0x142247641` store FreeAreaType `+0x1c`; `0x142247654` `GrowingTime` +0x20; `0x142247667` `MaxWorkerAmount` +0x28; `0x14224767a` `AdditionalWorkerForForestation` +0x2c; `0x14224768d` `WorkerPause` +0x30; `0x1422476a0` `InitializeForestMinTreeAreaPercent` +0x38; `0x1422476b6/6cc/6e2/6f8` bools +0x3c..+0x3f; `0x14224770b` `WayTime` +0x40; `0x14224771e` `AdditionalTreePropPercent` +0x48 | Parses one FreeAreaProductivity property block into offsets `+0x10..+0x58`; enum via 20-name table `0x1452d1fb0` loop `< 20` | `work_area.rs` reads tags statically; no formula | tag strings + accessor calls; class table `0x1452ed958` |
| `0x140d5ca40` 5952 B, callers `0x140d5e450` (in `0x140d5e3d0`, args `arg1,0,arg1+0x18,arg1+0x1c,0,0`) and `0x14026090c`; `0x140d5cac0 41 C7 00 00 00 80 3F` | `CPropertyFreeAreaProductivity` tick: builds circle grid, counts free cells weighted `1/(1+cover)`, computes `area%`, `needed_eff`, `target` and productivity factor | not computed; tags/circle only | start bytes; `0x140d5cac0`, `0x140d5dee0..df31` |
| `0x140d5df04 44 0F 2F E0; 73 30` (`comiss xmm12,xmm0; jae`) + `0x140d5df31` (`(1 - f[t50+0x18]) * t52 / (f34 + float(arg5)) + t53`); `0x140d5df12` `Min` | `area% = S*100/N`; branch `area% >= needed_eff` → 1.0; else `Min + (1−Min)·area%/needed`; `area% <= 0` → `Min` | not implemented | `0x140d5df04..31`, `short 0x140d5ca40` |
| `0x140d5dee0..defb` (`if t51==0`, `i[home_20]==0`, `b[t50+0x3e]==0`, `mov [rax],r14d` 0) | special zero-productivity condition: `target==0 && good-tree count==0 && PlantTree==0` → factor 0 (old note said `PlantTree != 0`, **WRONG**) | not implemented | bytes above, `short` lines |
| `0x140d5dedc` `f3 0f 2c c8 … imul ecx,[rbx+38h] … imul ecx,[rsp+30h] … 10000` | `target = trunc(needed_eff) * asset[+0x38] * N / 10000` stored `prop+0x20` | not implemented (viewer computes static only) | `0x140d5dedc`, `0x140d5deb8` zero path |
| `0x140d5dc72` hash: `i[q[seed+0x30]+0x94] * 45247 + int(x)<<16 + int(z)` + xor-shift | sets tree-slot mask `prop+0x60` from region `PlantPercent` (`hash % 100 < PlantPercent`) | job 100 viewer hash mirrors | bytes `0x140d5dc6e..`, `short 0x140d5ca40` |
| `0x140d60cc0` 458 B, msg `0x304`; functor `0x145121668`; observer `0x140d76890` | overlap query/list for sharing: same type share `1/(1+cover)`, different type only if `Prio_B > Prio_A` and dist ≤ sum radii (higher takes tile); old "placed first" WRONG | not implemented | `0x140d60cc0` call `0x140d5cc4a`, message 772, vtable `0x145121668` |
| `0x1422471d0` 125 insns | needed-percent modifiers from property 846 list (`i16 Value +0x68`, `Percental +0x6a`): flat add, percent on `base+flat`, sign clamp, +arg5 | not implemented | `0x1422471d0` (`about`), `100` constant |
| region `Trees` table `regionCfg+0x1140`, entry 12 B (`GUID`, `Prio +0x1144`, `PlantPercent +0x1148`), 20 entries | picks tree asset/priority/density per FreeAreaType (`0x142026190(0x142368600(regionGUID))`) | `work_area.rs` reads region trees per type (job 100) | offsets `+0x1140/+0x1144/+0x1148` |
| `0x1422474a0` 20-name enum table `0x1452d1fb0`; `[NONE]` string `0x1452bc58c` | FreeAreaType string→index (None=0 … CypressTrees=10; `[NONE]`→−1) | static read | `0x142247590`..`0x142247641`, table `0x1452d1fb0` |

**Leads confirmed / WRONG (2026-12-29):** confirmed parser field layout `+0x10` InfluenceRadius, `+0x14` NeededAreaPercent, `+0x18` MinProductivityFactor, `+0x1c` FreeAreaType, `+0x20` GrowingTime; confirmed circle rule `(i+fx)^2+(j+fz)^2 <= R^2`, half-tile offset, radius cap 30, `target` at `+0x20`, `area% = S*100/N`; **WRONG** old `free-area.md` "placed first"/"grid bit +0x60"/"good tree tiles as numerator" (marked at old lines 114–116, 121); **WRONG** old `animation-and-feedback.md` special branch (`PlantTree!=0` should be `==0`, marked at line 750); old note's "Min default unproven" stays UNKNOWN.

**UNKNOWN:** effective default of `MinProductivityFactor` unset in shipped data (code initialises output to 1.0 and never reads a constructor default here; zero-owned field not proven); exact semantics of the 20-entry grid flags / land-record checks (only conditions listed in job 119 summary); card's literal `240`/`188` numbers; purpose of the second tick caller `0x140260610` (mode flag 1) and its arg5; meaning of `[NONE]` negative index behavior; exact per-blocker bits of the free-tile checks. Old viewer `rust/files/src/work_area.rs` reads tags only; `desk/whole.rs` prints static line.

## Job 123 (Anno 1800, 2026-12-29, installed exe raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`properties.xml`/`templates.xml`/texts): what else decides whether a module may stand, beyond the radius — PROVEN unless marked

**Short answer.** A module placement is tested by one chained build-mode validator that fills a **32-bit refusal mask (bits 0..11)**, not by one function alone: `0x140b2c650` (ghost tick) runs `0x140b34a90` (slot snap), `0x140b2c190` (single-item checks), then either `0x140b2d460` (drag-area = fields/streets) or `0x140b2e770` (single module, which calls `0x140b2c410`, `0x140b34ef0`, `0x140b30390`). The mask is turned into a preview colour by `0x140b33f20` and into a refusal text by `0x140b362e0` (highest set bit wins). The module count against `ModuleLimit` is `0x14108e400` (called from `0x140b30390` at `0x140b304a1` and pre-checked in `0x140b2c650` at `0x140b2c8d7`, where its zero result becomes placement-record `+0x28` = "limit reached"). Radius is only one test and is skipped entirely when `ModuleBuildRadius` (`+0x80`) and `AllowModulesInSameHarbor` (`+0x84`) are 0. **There is no test that Main modules (fields) touch the farm or each other**; touching is only checked for `AdditionalModule`/`FertilizerModuleData.Module` when the adjacency flags `+0x74`/`+0x7C` are set, and no shipped asset sets them. **Viewer today:** `rust/files/src/placement.rs` implements only the radius predicate (`Reach`/`is_near`); all other tests (free tiles, region, unique building, optimization, irrigation, slot, module count, adjacency, refusal texts) are NOT used; `rust/files/src/modules.rs` reads raw `ModuleLimits`/`ModuleBuildRadius`/`AllowModulesInSameHarbor`.

> **WRONG in the paragraph above, 2026-12-29 (checks): "no test that Main modules (fields) touch the farm or each other".** There is
> one, and it is what bit 2 "Not Adjacent" tells; see the mark under "Web lead" below.

### (a) Refusal mask bits and their game texts (mapped by `0x140b362e0(mask, slotFlag, guid)`)

`0x140b362e0` (492 B; called at `0x140b2e212` in `0x140b2d460` and `0x140b2f05b` in `0x140b2e770`) scans bits 11..0 (`bt r8d,eax` at `0x140b362f5 41 0F A3 C0`), takes the first (highest) set bit through jump table `0x140b364a4`, returns `{textId, found}` at `[rdi]`/`[rdi+4]`. Bits 3, 8, 10, 11 return `found=0` (no text, still refused/coloured).

| bit | mask | set by (address) | condition as read | text id and name (Text asset) |
|---|---|---|---|---|
| 0 | 0x1 | `0x140b2c4ec` / `0x140b2d...` (from `0x140b357c0`), `0x140b324ae` (code 1), `0x140b2eb11` | free tile / ground blocker test fails, or area-cell overlap code 1 | `10198` "Coast blocked" if Building(276)+0x34 TerrainType==2; `10199` "Harbor blocked" if 1 or 3; else `163101` "Area blocked" (`0x140b363da/f4/401`) |
| 1 | 0x2 | `0x140b34b86` (`83 0A 02`) | `Slot` block (+0x10 `SnapsToSlot` seen) has no matching slot partner within 5 tiles (`0x1468bc3a0`) | slotFlag==0: `163106` "Module Limit reached" (`0x140b363a9`); slotFlag!=0 by Slot(297)+0x12 `SlotType`: 2 `163109` "No fitting Slot Coast", 15 `10593` "No fitting Slot Oil", 16 `22255` "No fitting Slot Gas", else mine `163108` "No fitting Slot Mine" (`0x140b36356/69/7c/98`) |
| 2 | 0x4 | `0x140b325bb`/`0x140b3260b` (code 4) | candidate tile position equals an existing module of the same owner (or ghost already in owner's module list) | `163107` "Not Adjacent" (`0x140b363b6`) |
| 3 | 0x8 | `0x140b2c4af` (`83 0b 08`) | ghost/preview object state fails `0x140b22490` | none |
| 4 | 0x10 | `0x140b2c274`, `0x140b2c4da`, `0x140b2c3d7`, `0x140b32659` (code 16) | `ModuleBuildRadius`/same-harbour rule fails (`0x14108f3b0`/`0x140b36080`), or property 381 asset farther than `KontorBalancing`+0x1c (default 30 tiles) from owner | `100351` "Too far away" (`0x140b3640b`) |
| 5 | 0x20 | `0x140b2c34d` (from `0x140e58950`) | property 278 unique-building limit list fails | `0x140e58730`: `2359` "Building duplicate Area", `23214` "Building duplicate Session", `23215` "Building duplicate Game" |
| 6 | 0x40 | `0x140b2e1f3` / `0x140b2eb2a` | drag cells requested but none built (resource/cost/blueprint) or ground-decal flag path | `10200` "Resource shortage" (`0x140b3646c`) |
| 7 | 0x80 | `0x140b2c30d` (`bts edi,7`, from `0x140b331c0`) | property 740 (0x2E4) +0x20==2 / +0x28!=0 optimization-radius overlap check fails | `13497` "Overlapping optimization radius not allowed" (`0x140b36476`) |
| 8 | 0x100 | `0x140b2c1d8..df` (from `0x140d189e0`) | asset not in island/region allowed building list (`0x140d18a70`: Building(276)+0x70 bitset or region(278)+0x170 list) | none |
| 9 | 0x200 | `0x140b2c5f8` (`81 0b 00 02 00 00`) | property 781 (0x30D) +0x10 irrigation-needer and tile not in irrigation coverage mask (`0x1407a4d00`) | `23455` "Missing Irrigation" (`0x140b36480`) |
| 10 | 0x400 | `0x140b2c62e` (`81 0b 00 04`) | no owner and `0x140783ab0` (blueprint/research unlock) false | none |
| 11 | 0x800 | `0x140b2c313..31b` (`0F BA EB 0B`) | placement-record `+0x28` = module-limit-reached flag (pre-check `0x14108e400`==0 in `0x140b2c650`) | none |

### Ordered tests for a placed module / dragged field

1. **`0x140b34a90` slot snap** (called by `0x140b2c650` at `0x140b2c9b7`): reads Slot block (`0x14200cb90`, property 297): if `+0x10 SnapsToSlot` != 0, finds an existing building matching SlotType/template within 5 tiles on matching tile terrain (`0x1468bc3a0`, using `0x140231d10`/`0x14026b970`); none → mask bit 1 (0x2); if found copies pose/skin from it (skip `0x140b2c190`).
2. **Module-limit pre-check** (`0x140b2c650` at `0x140b2c8d7`): if a selected owner exists and GUID != 117653, calls `0x14108e400(ownerComp, guid, 0x140b35770(manager))`; result `{remaining, queried}` → record byte `+0x28` = `queried && remaining==0`; in `0x140b2c190` this becomes mask bit 11 (0x800).
3. **`0x140b2c190(manager, outMask, placementRecord)`** (single-item checks, at `0x140b2ca56`, 628 B), in order:
   - GUID 117653 → mask 0 immediately (`0x140b2c1c6`).
   - `0x140d189e0(guid)` (region/island allowed building list) false → bit 8 (0x100) (`0x140b2c1d0`).
   - if owner (`record+0x18`) != 0: radius/same-harbour `0x140b36080(manager, &rect, owner)` false → bit 4 (0x10) (`0x140b2c26d/274`); rect from candidate footprint `0x140caea10` or 1×1 rect at position.
   - `0x140b331c0(pos, guid, record+0x12, &list)` (property 740 optimization-radius overlap hook) false → bit 7 (0x80) (`0x140b2c2b3/30d`).
   - `record+0x28 != 0` (limit reached) → bit 11 (0x800) (`0x140b2c311..31b`).
   - `0x140e58950(guid, record+0x12, ownerObj)` (property 278 unique-building limits: types 1/2/3 = area/session/game list compare against region data `0x140e597e0`) false → bit 5 (0x20) (`0x140b2c346/34d`).
   - if `record+0x29 != 0` (asset has property 381, `0x142011f90`): distance from candidate pos to owner pos > `i[KontorBalancing140994 +0x1c]` (default 30 if asset missing, `0x140b2c38a`) → bit 4 (0x10) (`0x140b2c3d7`).
4. **Branch** (`0x140b2c650` at `0x140b2ca68`): if mask==0 and `manager+0x173 != 0` (area-drag, PlazaSize>0 fields/streets) → **`0x140b2d460`**; else → **`0x140b2e770`**.
5. **Area drag, fields (`0x140b2d460`, 4871 B)**: per dragged cell: if owner ModuleOwner block `+0x80` (`ModuleBuildRadius`) > 0 or `+0x84` (`AllowModulesInSameHarbor`) != 0 → `0x14108f3b0(ownerPos, cellRect, R, +0x84)` at `0x140b2da03`; fail → cell skipped (no ghost). Both 0 (all plant farms shipped) → no distance test at all. Cells that pass create/reuse module ghost `0x140b2f980` (ghost list at `manager+0x70`). Per ghost cell: `0x140b357c0(buildManager, ghostObj)` island free-tile/ground test; fail → bit 0 (`0x140b2df73/7a`). Then `0x140b31a40(manager, &codes, ghostList)` → per-cell codes from `0x140b31da0` (`0x140b2ded6`): 1 overlap (bit 0), 4 duplicate-position/object (bit 2 = "Not Adjacent" text), 16 radius (bit 4). Then resource/blueprint check may set bit 6 (0x40). If valid: `0x140b30390` (`0x140b2e118`) → inside `0x14108e400` at `0x140b304a1`; remaining==0 → no build. Preview colour `0x140b33f20` inlined `0x140b2dfc2..dff6` and `0x140b30b00`; refusal text `0x140b362e0` at `0x140b2e212`.
6. **Single module (`0x140b2e770`, 3585 B)**: creates/reuses ghost `0x140b2f980`, attaches to selected owner `0x14f4efd20`. **`0x140b2c410(manager, outMask, ghost, ?, record)`** at `0x140b2ec31` (575 B), in order:
   - a. selected ghost state `0x140b22490` false → bit 3 (0x8) (`0x140b2c4af`).
   - b. owner present and `w[owner+0x2c] != record+0x12` and `record+0x29==0` → bit 4 (0x10) (`0x140b2c4da`; owner/kind mismatch).
   - c. `0x140b357c0` free tiles/ground false → bit 0 (0x1) (`0x140b2c4ec 83 0B 01`).
   - d. if `record+0x38 == 0` and GUID != 117653: `0x140b31880(manager, &code, cell)` → `0x140b31a40` → `0x140b31da0` codes 1/4/16 → bits 0/2/4 (`0x140b2c56d/579`).
   - e. if `record+0x2a != 0` (asset property 781 +0x10): irrigation coverage `0x1407a4d00(player+0x50, tile)` false → bit 9 (0x200) (`0x140b2c5f8`).
   - f. if `0x1402b2560()+0x74 == 0`, no owner, `0x140783ab0(manager, guid)` false → bit 10 (0x400) (`0x140b2c62e`).
   - Preview colour `0x140b33f20(mask, hasTarget)`: bit0&bit6 → 2; bit0 → 0; any of 0x4, 0x2, 0x10, 0x20, 0x100, 0x200, 0x400, int8<0 → 0 (red); 0x40 or 0x8 → 1; 0x800 → 3; else 4 (or 5 green when target) (`0x140b33f20`, 100 B); colour written by `0x140b30b00` → `0x140b33f90`.
   - **`0x140b34ef0`** (linked/extra modules) at `0x140b2ef76`: walks owner module objects, filters candidates with `0x140b32690` (radius filter `0x14108f3b0` at `0x140b32c66` then adjacency partition `0x14108dcc0` at `0x140b32e28`), preview colours, builds valid ones with `0x140b30390` at `0x140b3543c`.
   - refusal text `0x140b362e0` at `0x140b2f05b` with `slotFlag = record+0x38`.
7. **Module GUID + count (`0x140b30390` → `0x14108e400`, 705 B)** (called `0x140b304a1`, 1192 B build command):
   - accepted GUID only if in owner block `ModuleGUID` vector (`+0x58..+0x60`) or == `+0x70 AdditionalModule` or == `+0x78 FertilizerModuleData.Module` (`0x14108e478 41 39 7E 70 74 0F 41 39 7E 78`, `0x14108e482`), else return 0.
   - category `cat = BuildingModule(274) block +0x14` (`0x14200b790`), count = `0x14108ec20(ownerComp, cat, 7)` (three ints of 20-byte category counter at comp+0x58+20*cat, bits 1/2/4), limit = `0x14108eaa0(ownerComp, cat)` (cat0 `0x14108e6d0`: base + `sum*base/100` from property 846 bonus list; cat3 `0x14109c520`; cat5..10 `0x14108e930`; else block+0x10+4*cat; >15 → 0).
   - for cat0, `0x14108e400` adds `trunc(sumPct*base/100)` where `sumPct` = `ModuleLimitPercent` (ModuleOwnerUpgrade property 0x341 +0x10 via `0x14202e390`) of alive linked AdditionalModule barn (`comp+0x28/+0x30`, BuffFactory+0x30) and alive linked Fertilizer silo (`comp+0x38/+0x40`); formula `t2 = r6 + v6*r6/100` (`0x14108e657`).
   - if flag arg3!=0 and cat0 adds `min(block+0x8C AddModuleLimit, 0x14108eea0())` (`0x14108e668`); if effective limit 0 and cat!=3 → `0x7fffffff` (`0x14108e680 b8 ff ff ff 7f`); if `count >= limit` → 0 (`0x14108e695 44 3B E7 7D 15`), else `return limit - count` (`0x14108e69a 41 2B FC 8B C7`). Zero = refused; build command cancels (`0x140b304a8` path). Cotton Farm 1010331: Main base 144, barn BaseBuff 269980 +50% → 216; AdditionalModule 1; FertilizerModule 1.
8. **Connection/touching (`0x14108dcc0`)**: reads owner block `+0x70 AdditionalModule` & `+0x74` flag, `+0x78 FertilizerModuleData.Module` & `+0x7C` flag (`0x14108ddd6..ddf8`). `v6 = (+0x70!=0 && +0x74!=0)`, `v7 = (+0x78!=0 && +0x7C!=0)`; if either, candidates with GUID==+0x70 (v6) or +0x78 (v7) are tested with `0x140d04780(ownerObj, candidate)`: both 1×1 → `|dx|+|dz| == 1`; else oriented-rect `0x141faa980`; touching candidates go to outList, non-touching stay (`0x14108de50..df0f`). If `+0x80!=0` or `+0x84!=0` and arg6==0: only when `+0x84!=0` removes candidates whose rect midpoint is not in the same island tile as owner position (`0x14108f3b0(...,R,flag=1)` at `0x14108dff8`; with `+0x84==0` no radius loop here). Shipped: no asset sets `+0x74`/`+0x7C`; `AllowModulesInSameHarbor=1` only Dockland-Main 601470; all farms have both 0 → no connection test for fields, barn or silo. **[WRONG, 2026-12-29 (checks, read again in today's exe): the second half of `0x14108dcc0` (`0x14108e0a5`..`0x14108e2d2`) is the touch chain for Main modules without radius: queue starts at farm (`0x14108dd86`), tests each module with `0x140d04780` (`0x14108e1e2`), touching ones enter queue and leave list (`0x14108e264`/`0x14108e269`); what comes back hangs on nothing → code 4/bit 2/text 163107 "Not Adjacent" (`0x140b325bb`); radius empties the list (`0x14108e07b`). See the checks mark below.]**

**Web lead ("fields must touch the farm or each other"): WRONG for Anno 1800 player placement.** **[WRONG itself, 2026-12-29 (checks): the web lead is right; this paragraph is the wrong claim — fields do hang on the farm via the touch chain in `0x14108dcc0`'s second half and bit 2 "Not Adjacent"; see the checks mark immediately below.]** No code in the player path tests adjacency for Main modules: `0x14108e400` only checks GUID membership + counts, `0x14108dcc0` only handles +0x70/+0x78 Additional/Fertilizer with +0x74/+0x7C, `0x140b2d460` checks radius only when +0x80/+0x84 nonzero (plant farms 0 → none), and `0x14108f3b0` returns 1 immediately when R=0 and flag=0. Fields are refused only by free tiles/ground (`0x140b357c0`), overlap/duplicate/radius codes (`0x140b31da0`), module count (`0x14108e400`), region/unique/optimization/irrigation on the single-module path.

> **WRONG, 2026-12-29 (checks, read again in today's exe): the web lead is right, fields do have to touch.** With
> `ModuleBuildRadius` 0 and `AllowModulesInSameHarbor` 0 (all plant farms) a module has to hang on the farm: it touches it, or a
> module that hangs on it. How the code does it:
> 1. `0x140b32f00` lists the modules the farm has and the ones in the player's hand, and gives the list to `0x14108dcc0`
>    (`0x140b33192`), whose second half (`0x14108e0a5` to `0x14108e2d2`) was not described above. It starts a queue with the farm
>    (`0x14108dd86`), takes the first of the queue, tests every module left on the list against it (`0x14108e1e2 call 0x140d04780`,
>    the touch test), and what touches goes into the queue and **off the list** (`0x14108e264`, `0x14108e269 add qword [r12+8],-8`),
>    until the queue is empty. So the list that comes back holds the modules that hang on nothing.
> 2. `0x140b31da0` (called for each place, `0x140b31bb3`) compares the place with that list: `x == f[module+0x40]` and
>    `z == f[module+0x48]` (`0x140b3259d` to `0x140b325a9`). On it: code 4 (`0x140b325bb`), bit 2, text 163107 "Not Adjacent".
>    The name fits: it is no test for the same place twice.
> 3. With a radius (`+0x80` not 0, `+0x84` 0) `0x14108e07b` empties the list, so touching is not asked there.
>
> A module that is only planned (bit 5 of `i[object+0x58]`; that this bit means planned is INFERRED) does not carry a built one
> (`0x14108e1cd` to `0x14108e1d4`). **Our program:** `rust/files/src/plot.rs` (`Why::Loose`) does it this way.
> **Finds it again:** the callers of `0x140d04780`; text 163107.

### (b) Formulas, bytes

- **Radius predicate `0x14108f3b0(center*, rect{minX,minZ,maxX,maxZ}, R:int32, sameHarbor:u8)`:** flag==0: `R2 = float32(int32(R*R))` (`0x14108f564 imul eax,esi; cvtdq2ps`); for each tile `x=minX..maxX-1`, `z=minZ..maxZ-1`: `dx = center.x - (x+0.5)`, `dz = center.y - (z+0.5)`; count `inside` if `dx*dx + dz*dz <= R2`, else `outside`; return `inside >= outside` (`0x14108f931 41 3B C8 0F 9D C0`). flag!=0: `tileOwner = islandTile(trunc(center.x), trunc(center.y))`, `mid = ((minX+maxX)/2, (minZ+maxZ)/2)` int trunc, return `tileOwner == islandTile(mid.x, mid.y)`. Range: R shipped 0,7,9,10,12, 10 on Special_Fuel_GGJ; rect from rotated footprint `0x140caea10`/`0x140c11c60` (floor/ceil); 0.5 at `0x14550d700`.
- **`0x140b36080(manager, rect*, ownerObj)`:** returns 1 if ownerObj==0 / no ModuleOwner block (property 291) / (`+0x80==0 && +0x84==0`); else centre = `f[ownerObj+0x40], f[ownerObj+0x48]` and calls `0x14108f3b0(centre, rect, i[block+0x80], b[block+0x84])` (`0x140b360c2..e9`).
- **Free tiles `0x140b357c0(manager, ghostObj)`:** returns 1 if `0x140b2a5d0` fails or Building block `0x14200b490` (property 274 Blocking) missing; else builds blocker rect (`0x140c1c8c0`), unions with manager+0x340..+0x348 blocked rects, calls island-grid query `0x141432f90(session+0x58, rect, params, list, set)`; returns `result == 0` (`0x140b3601f`); result!=0 appends rect to blocked list and returns 0. `0x141432f90` checks terrain flag bit 3 in terrain-type table +0x34 and existing objects (`0x140d04680` test), returns 0 when clear.
- **Module count `0x14108e400`:** see (a)7; bytes `0x14108e478 41 39 7E 70 74 0F 41 39 7E 78`, `0x14108e4cb call 0x14108ec20`, `0x14108e4d8 call 0x14108eaa0`, `0x14108e678 66 41 83 7F 14 03 74 15 B8`, `0x14108e680 B8 FF FF FF 7F`, `0x14108e695 44 3B E7 7D 15`, `0x14108e69a 41 2B FC 8B C7`.
  - confirmed 2026-12-29 (checks), as a formula: `left = max(0, limit - count)`; a limit that comes out as 0 lets any number stand
    (`0x14108e674 test edi,edi` to `0x14108e680 mov eax,7FFFFFFFh`), but not for modules of category 3
    (`0x14108e678 cmp word [r15+14h],3`), for which 0 means none.
- **Touch test `0x140d04780(a,b)`:** both footprints round(width)==1 and round(height)==1 (`+0.5` int) → `|z1-z2| + |x1-x2| == 1` (`0x140d04863`); else oriented-rect `0x141faa980` (`0x140d048b2`).

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What code does | Viewer today | Finds again |
|---|---|---|---|
| `0x14108f3b0` (1434 B) | radius/same-tile predicate: inside>=outside count, or same island tile for harbour | `placement.rs` `Reach`/`is_near` (loads half at `0x14108F47E`; 1800 inside>=outside count; axis-aligned local outlines, no yaw rotation/rect floor-ceil difference) | `45 84 C9 0F 84 8C 00 00 00` at `0x14108f3c8`, `8B C6 0F AF C6` at `0x14108f564`, `41 3B C8 0F 9D C0` at `0x14108f931`, const `0x14550d700` |
| `0x140b36080` (138 B) | owner-position wrapper to radius predicate; returns 1 when +0x80==0 && +0x84==0 | not used | `0x140b360c2 F3 0F 10 43 40`, `0x140b360e9 call 0x14108f3b0` |
| `0x140b2c650` (2203 B) | build-mode ghost update tick; record+0x28 from `0x14108e400`, slot snap, `0x140b2c190`, then `0x140b2d460` or `0x140b2e770`, preview/cursor | not used | `0x140b2c8d7 call 0x14108e400`, `0x140b2ca56 call 0x140b2c190`, `0x140b2ca89 call 0x140b2d460`, `0x140b2caa4 call 0x140b2e770` |
| `0x140b34a90` | slot-snap placement (Slot `SnapsToSlot` +0x10; nearest matching slot building `0x1468bc3a0` within 5 tiles; fail sets mask bit 1/0x2) | not used | `0x140b34b86 83 0A 02` (`or dword [rdx],2`), call `0x1468bc3a0` at `0x140b34b73` |
| `0x140b2c190` (628 B) | single-item ghost checks (region list 0x100, radius 0x10, prop 381 distance 0x10, prop 740 optimization 0x80, limit flag 0x800, prop 278 duplicate 0x20) | not used | `0x140b2c1d8 B9 00 01 00 00`, `0x140b2c274 75 03 83 CF 10`, `0x140b2c30b 74 04 0F BA EF 07`, `0x140b2c313 0F BA EB 0B`, `0x140b2c34d 75 03 83 CB 20`, `0x140b2c3d7 76 03 83 CB 10` |
| `0x140b2c410` (575 B) | single-module checks (ghost state 0x8, owner mismatch 0x10, free tiles 0x1, cell codes, irrigation need 0x200, research 0x400) | not used | `0x140b2c4af 83 0B 08`, `0x140b2c4da 83 0B 10`, `0x140b2c4ec 83 0B 01`, `0x140b2c5f8 81 0B 00 02 00 00`, `0x140b2c62e 81 0B 00 04` |
| `0x140b2d460` (4871 B) | drag-area (fields/streets): radius per cell if R/+0x84 nonzero, ghosts 0x140b2f980, free tiles 0x140b357c0, cell codes 0x140b31a40, build 0x140b30390, preview/refusal | not used | `0x140b2da03 call 0x14108f3b0`, `0x140b2df73 call 0x140b357c0`, `0x140b2ded6 call 0x140b31a40`, `0x140b2e118 call 0x140b30390`, `0x140b2e212 call 0x140b362e0` |
| `0x140b2e770` (3585 B) | single module ghost update: 0x140b2c410, preview, 0x140b34ef0 linked extras, 0x140b30390 build, refusal | not used | `0x140b2ec31 call 0x140b2c410`, `0x140b2ef76 call 0x140b34ef0`, `0x140b2f05b call 0x140b362e0`, `0x140b2f1ae call 0x140b30390` |
| `0x140b357c0` | free tiles/ground blockers: Blocking rect vs island grid `0x141432f90` (+ manager blocked-list); returns 1 free / 0 blocked | not used | `0x140b35f49 call 0x141432f90`, `0x140b3601f v36 = r13 == 0` |
| `0x141432f90` | island-grid footprint query: terrain flags (+0x34 & 8), blockers list, existing object tests (`0x140d04680`), returns 0 when clear | not used | call at `0x140b35f49`, `0x141433318 call 0x140d04680` |
| `0x140b31a40`/`0x140b31880`/`0x140b31da0` | per-cell validity vector; codes 1 (overlap/area mode), 4 (duplicate position/object), 16 (radius), 0 accept; code set at `0x140b324ae`/`0x140b325bb`/`0x140b3260b`/`0x140b32659` | not used | `0x140b31a40 call 0x140b31da0` at `0x140b31bb3`; `0x140b31da0 41 C7 04 24 01/04/10` |
| `0x140b30390` (1192 B) | module build command; checks `0x14108e400` at `0x140b304a1`, cancels when 0, else blueprint/build path state 14 (`0x140c13f10`) | not used | `0x140b304a1 e8 5a df 55 00 85 c0 75 46` |
| `0x14108e400` (705 B) | module GUID acceptance + count vs limit (+Main bonuses, AddModuleLimit); returns remaining or 0/0x7fffffff | not used (only raw limits read: `rust/files/src/modules.rs` ModuleLimits/ModuleBuildRadius/AllowModulesInSameHarbor; `facts/mod.rs:102` main limit; `rust/app/src/owned.rs:92` prints radius) | `0x14108e478 41 39 7E 70 74 0F 41 39 7E 78`, `0x14108e4cb/4d8`, `0x14108e695 44 3B E7 7D 15` |
| `0x14108dcc0` | Additional/Fertilizer touching partition (`0x140d04780`) and same-harbour filter (`0x14108df4a 41 80 BE 84 00 00 00 00 0F 84`) | not used | callers `0x140b32e28`, `0x140b46752`, `0x140b46d87`; `0x14108dff8 call 0x14108f3b0` |
| `0x140d04780` | touching test: 1×1 Manhattan ==1 else oriented rect `0x141faa980` | not used | `0x140d04863`, `0x140d048b2 call 0x141faa980` |
| `0x140b362e0` (492 B) | refusal text from mask (bit 11..0, table `0x140b364a4`), returns {textId, found} | not used (no refusal texts in viewer) | `0x140b362f5 41 0F A3 C0`, table `0x140b364a4`, immediates `0x140b363a9/3b6/3da/3f4/401/40b/46c/476/480` |
| `0x140b33f20` (100 B) | mask -> preview colour state 0..5 | not used | `0x140b33f20 f6 c1 01 74 0b f6 c1 40 74 57`, `0x140b33f3d/46/5d/70` |
| `0x140e58950`/`0x140e58730` | property 278 unique-building limits (Area/Session/Game), texts 2359/23214/23215 | not used | `0x140e58a30` loop, getter property 278 `0x14200b890 mov eax,116h` at `0x14200b8a6` |
| `0x1407a4d00` | irrigation coverage bitmap test (property 781 needer tile) → "Missing Irrigation" | not used | `0x1407a4d00` (bitmap at block+0x80, dims +0x70/+0x74, +0x41 gate) |
| `0x14200b690` (276 Building, TerrainType +0x34, BuildModeRandomRotation +0x6c), `0x14200cb90` (297 Slot; reader `0x1420d13f0`), `0x14200b890` (278), `0x142011f90` (381), `0x14202af90` (781), `0x142028690` (740), `0x14200c590` (291) | property getters; data flags used by validator | viewer reads ModuleOwner tags itself (`rust/files/src/modules.rs`) but not these flags | `mov eax` ids in each getter (`0x14200b6a6` 114h, `0x14200cb90` 129h, `0x14200b8a6` 116h, `0x142011fa6` 17Dh, `0x14202afa6` 30Dh, `0x1420286a6` 2E4h, `0x14200c5a6` 123h) |

**Shipped checks:** `about AllowModulesInSameHarbor`: 1 use in assets.xml (line 3939138, Dockland-Main 601470 = 1); `AdditionalModuleMustBeMainBuildingAdjacent`/`MustBeMainBuildingAdjacent` only property definitions (no asset sets them). `about ModuleBuildRadius`: Grain Farm 1010262=0, Cattle 1010263=7, Hop 1010264=0, template FarmBuilding=10, 44/43 uses; Animal farms 7/9/12; all plant farms 0. Cotton 1010331 / Grain 1010262 / Hop 1010264 facts cited from job 96/104 confirmed today by `about` (Main limits 144/96, module GUIDs 1010336/1010270/1010272). Text assets via `about`: 163101 "Area blocked", 10198 "Coast blocked", 10199 "Harbor blocked", 163106 "Module Limit reached", 163107 "Not Adjacent", 100351 "Too far away", 10200 "Resource shortage", 13497 "Overlapping optimization radius not allowed", 23455 "Missing Irrigation", 23215/23214/2359 "Building duplicate Game/Session/Area", 163109/10593/22255/163108 "No fitting Slot Coast/Oil/Gas/Mine"; KontorBalancing 140994 exists, default distance 30 in code when missing (`0x140b2c38a`).

**UNKNOWN:** what sets mask bit 6 (0x40) in `0x140b2e770` via ground-decal path (`0x140b2a5d0`) vs `0x140b2d460` resource-shortage path (both read 0x40, both map text 10200; 0x140b2e770 branch exact meaning ground-decal flag at session+0x42 not fully traced); why mask bit 2 (code 4) text is "Not Adjacent" although code compares exact module position/object identity against owner's module list (another writer/UI using same text for real adjacency not found); tag names for properties 278, 381, 740, 781 not resolved from properties.xml (only ids and consumers/texts proven), `0x140b331c0`/property 740 full overlap rule not expanded; `0x141432f90` internal return codes beyond 0=clear and terrain-flag bit names not fully named; `0x140b31da0` first-loop (`manager+0x173` area mode) exact iteration source; exact writer count for every bit in other callers (stamp `0x140b453e0` uses `0x14108e400`/`0x14108dcc0`/`0x140b36080` but sets record valid flags not same mask).

**Leads confirmed / WRONG (2026-12-29):** confirmed `ModuleBuildRadius` counted in tiles; `0x14108f3b0` inside>=outside rule and same-harbour branch; `0x140b36080` returns 1 when radius 0 & +0x84 0 (`0x140b360b7`); `0x14108dcc0` only loops radius when `+0x84!=0` (`0x14108df4a/52`; job 104 correction stands); `0x14108e400` GUID/count/limit formula and Cotton 216; radius 0 plant farms skip radius in drag `0x140b2d460` (`0x140b2d9d1/da`) and in `0x140b31da0` (`0x140b3240a..26`). **WRONG (web lead):** fields must touch the farm or each other — not in 1800 player code (no adjacency test for Main modules; adjacency tags never set in shipped assets). **New/added:** refusal mask bits 0..11 with texts via `0x140b362e0`; slot-snap bit 1 from `0x140b34a90`; duplicate-building property 278 `0x140e58950` → bit 5; irrigation property 781 `0x1407a4d00` → bit 9; limit-precheck flag record+0x28 → bit 11; free-tile query `0x140b357c0`/`0x141432f90`; cell codes `0x140b31da0` 1/4/16; preview colour map `0x140b33f20`; `0x140b2c410` single-module checks.

## Job 129 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`about`/`refs`/`callers`/`files` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`.ifo`): where a cart starts and stops at a building — PROVEN unless marked

**Short answer.** The place is **not a settings tag**. It is the **`transporter_spawn` Dummy in the building model's `.ifo`** (`<Dummy><Name>transporter_spawn</Name><Position>xf/yf/zf</Position>…`). The Anno 1800 exe reads it itself: **`0x1410fd4c0`** (275 B, `rdts::CTransporter` helper, unnamed in function table) asks the building object for dummy `"transporter_spawn"` through generic dummy lookup **`0x140c1c8c0`** and returns its **world x,z in tiles** (y and dummy yaw discarded). It is stored as the cart's **`CurrentFeedbackPosition` (`CTransporter+0x98`)** at construction (`0x1410fc820`), at reset/return (`0x1410fd240`), and in `0x1410ffef0`. If the building model has no such dummy: property **338 (0x152, object-place block)** → **`0x14106c3d0`** (object's own place, not box centre), else object origin `[+0x40]/[+0x48]`; x,z only. No entry/exit pair or side tag: one `transporter_spawn` per `.ifo` (358 files / 358 occurrences), rotated by building yaw.

### Data and what is NOT the place
- `transporter_spawn` exists **only in `.ifo`**: 358 files, 358 occurrences (one `<Dummy>` each; `about transporter_spawn`; `refs 0x14514e538` = 1 use, `0x1410fd50b` inside `0x1410fd4c0`). Not in `assets.xml`, `templates.xml` or `properties.xml`. Example `data/graphics/buildings/production/factory_colony_01_04/factory_colony_01_04.ifo` (3810 B): `<Dummy>` lines 94–111, `<Name>transporter_spawn</Name>`, `<Position>xf 0.7578484 / yf 0 / zf -2.320455</Position>`, `<Rotation>yf 0.99984 / wf 0.01947728</Rotation>` (local to building model).
- `.ifo` parser **`0x140ca9660`** sees tag `"Dummy"` (`0x145112968`, compare at `0x140ca9ad1`, len 5) and calls `0x140cac150` at `0x140ca9ae6`; placed object keeps dummy table at `owner+0x30` (used by `0x140c1c8c0` at `0x140c1c991`).
- **`TransporterAsset`** (`LogisticNode` asset `+0x14`, reader `0x1422a8190` at `0x1422a81f1`): names the **cart asset** (default `1010104 FactoryTransporter`; `120062 TractorTransporter` on Fuel Stations; `120025 TrainTransporter`, `120027/120028` electric), not the place.
- Cart asset's **`Transporter7`** block (property id **796/0x31C**, getter `0x14202be90` immediate `0x31C` at `0x14202bea4`: `b8 1c 03 00 00`; reader `0x142116950`) gives `TransporterCapacity +0x10`, `LoadingTime +0x14`, `UnloadingTime +0x18`, **`TransporterSpeed +0x1c`** (default `0.7`; assets `120028/120027` 1.4, `120025` 2.5; read in motion `0x141100520` at `0x1411006f0`), `FeedbackType +0x20`, `MinWagonCount/MaxWagonCount/NewWagonThreshold +0x24/+0x28/+0x2c`. Not the place. (Note: Anno 117 has different Transporter7 offsets; do not carry.)
- **`PathLayers`** (`LogisticNode` asset `+0x2c` bit mask; reader `0x1422a8190` at `0x1422a8421` with `";"` split `0x1400506f0`): picks Street/Railway/Air path layer, not a point. **`InfoTipHeight`** (`ProductionChain +0x30`): UI tip height only.

### Reader `0x1410fd4c0` and formula whole
1. `0x140ae19a0(buildingRef)` must succeed; object = `q[buildingRef+8]`; else writes `0,0` (`0x1410fd4e6`).
2. Builds string `"transporter_spawn"` (length `0x11` at `0x1410fd502 48 C7 44 24 48 11 00 00 00`; pointer `0x14514e538` at `0x1410fd50b 48 8D 05 26 10 05 04`) and calls **`0x140c1c8c0(object, &res, &"transporter_spawn", 0, 0)`** at `0x1410fd537 E8 84 F3 B1 FF` (bytes verified `0x1410fd500`: `4e 08 48 c7 44 24 48 11 00 00 00 48`; `0x1410fd534`: `5c 24 20 e8 84 f3 b1 ff`).
3. `0x140c1c8c0` (300 B) builds base from object (`owner+0x18` model exists and `vt3(338)` exists → `0x14106c3d0(comp338,&p)` at `0x140c1c924`; else object `d[obj+0x40]`+`i[obj+0x48]` at `0x140c1c935`), looks dummy up by name in `q[obj+0x30]` (`0x140cac880` at `0x140c1c991`, handles optional numeric/`_` suffix via `"0123456789_"`), transforms with **`0x140cacf40`** at `0x140c1c9ad`, sets found flag `+0x2c=1` (`0x140c1c9cd C6 47 2C 01`).
4. `0x1410fd4c0` tests result byte `+0x2c` (`0x1410fd53c 38 5C 24 7C 75 64`): found → x = `f[res+0]` (`0x1410fd5a6`), z = `f[res+8]` (`0x1410fd5ac`); not found → property 338 block (`0x1410fd559 mov edx,152h; … call [rax+18h]`) → `0x14106c3d0` (`0x1410fd577 E8 54 EE F6 FF`; x=`[rsp+40]`, z=`[rsp+48]`), else object origin (`0x1410fd592 8B 43 48 / F2 0F 10 43 40`).
5. Writes two floats at `out[0]=x`, `out[4]=z` (`0x1410fd5b2 F3 0F 11 07 F3 0F 11 4F 04`; bytes at `0x1410fd5b0`: `24 58 f3 0f 11 07 f3 0f`). **Units: world tiles (float); y ignored.**

**Dummy local → world formula (`0x140cacf40`, 804 B):** owner base `(ox,oy,oz)` and yaw `φ = owner+0x4c` (f32 radians; sinf `0x14499aa00` at `0x140cacff4`, cosf `0x144999cf0` at `0x140cacfff`); dummy local position `(dx,dy,dz)` = `<Position>` xf,yf,zf (`+0x20/+0x24/+0x28`).
```
x' = dx·cos φ − dz·sin φ + ox          (0x140cad024 subss, 0x140cad034 addss, 0x140cad050 store)
y' = dy + oy                            (0x140cad024 addss [base+0xc])
z' = dx·sin φ + dz·cos φ + oz          (0x140cad02b..0x140cad03b)
yaw' = wrap(φ + dummy_yaw, [0, 2π))     (0x140cad06c call 0x144b9bb0c fmodf, 6.28318548 @0x14550dc44)
```
`0x1410fd4c0` keeps only `x'`, `z'` (cart heading/yaw not from `transporter_spawn`; y discarded). Range x,z: Anno world tile grid floats; yaw `[0,2π)`.

**Where value goes (`CTransporter`, RTTI/vtable `0x14514b7f8`, ≥0xE8 bytes; saved tag `"CurrentFeedbackPosition"` @`0x14514e280` → `+0x98` via `0x140aa72b0` in save reader `0x1410fca50`):**
- Constructor **`0x1410fc820`** (called by `0x14110bf90` types 0/1 and `0x14110c050` cart type 2, from `CLogisticNode::CreateTransporterImpl 0x1410f3790`): sets owner building ref `+0x18/+0x20` from arg4 (`+0x18` saved as `"Owner"` @`0x1450df6b4`), current building ref `+0x80/+0x88 = +0x18/+0x20`; calls `0x1410fd4c0` at `0x1410fc8b3` and stores x,z to `+0x98` (`0x1410fc8bc F2 0F 11 87 98 00 00 00`; bytes at `0x1410fc8b0`: `4c 24 48 e8 08 0c 00 00 f2 0f 10 00 f2 0f 11 87`).
- Reset/park **`0x1410fd240`** (553 B; called by `ArriveAtNextWaypoint 0x1410fd7a0` fallback, `LeaveWaypoint 0x1410fe540`, `AreaTransporterManager::AreaGameTick 0x1409820f0`, `HandOverTransport 0x1409829f0`, `0x140983610`, `0x140d4b760`, `0x1410e7000`, `0x14111be40`): current building ref back to owner (`+0x80/+0x88 ← +0x18/+0x20`), calls `0x1410fd4c0` at `0x1410fd2b8` (bytes `0x1410fd2b8`: `e8 03 02 00 00 f2 0f 10 00 f2 0f 11 87 98`), stores to `+0x98` (`0x1410fd2c1`), clears path/order vectors (+0x30, +0x48, +0xc0).
- **`0x1410ffef0`** (148 B, virtual slot in 6 class tables; called by `0x1410ef5d0` at `0x1410ef65e` and `0x1410f0b50` at `0x1410f0bc1`): calls `0x1410fd4c0` at `0x1410fff50`, stores `+0x98` (`0x1410fff60`), then `0x141100390` repositions cart's visual unit at `+0x98` (`0x1411003e3` reads `d[+0x98]` into a 1-point path and calls `0x141100520` with speed 1).
- **Arrival at another building:** `ArriveAtNextWaypoint 0x1410fd7a0` (887 B) finds next building entry in `+0x30` (stride 0x68, byte `+0x28==0`), checks logistics/incident, sets current building ref `+0x80/+0x88`, and sets `+0x98 = d[q[+0x50]−8]` (`0x1410fdae9`) = last point of path vector `+0x48` (from path planner `0x1407bb380` via `0x1408cc690` in `PrepareLeaveWaypoint 0x1410fdf50`, called with building refs `+0x80/+0x88` and next building `+0x30`). Dummy proven for cart's **owner/home** building (construction, reset, off-path); whether destination stop equals destination's `transporter_spawn` is **UNKNOWN** (`0x1410fd4c0` receives `arg1+0x18` owner ref only at all 3 call sites; arrival uses last path point `0x1410fdae9`).

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What code does | Viewer today | Finds again |
|---|---|---|---|
| `0x1410fd4c0` (275 B) | Cart helper: reads owner building's `transporter_spawn` dummy x,z; fallback property 338 place `0x14106c3d0`, else object origin | not used; `rust/files`/`rust/app` have no cart placement (`chain_scene.rs` not in this tree); `front.rs` only matches marker-name prefix `"transporter"` | `text "transporter_spawn"`; call `0x1410fd537`; bytes `0x1410fd5a6 F3 0F 10 44 24 50 / F3 0F 10 4C 24 58` |
| `0x1410fd502` / `0x1410fd50b` | length `0x11` and string ptr `0x14514e538` `"transporter_spawn"` | exe constant; `front.rs` prefix is looser (INFERRED heuristic) | `48 C7 44 24 48 11 00 00 00`, `48 8D 05 26 10 05 04`; about `0x14514e538` |
| `0x1410fd537` | call dummy lookup `0x140c1c8c0(object,&res,&name,0,0)` | not used | bytes `E8 84 F3 B1 FF` |
| `0x1410fd53c` | checks dummy-found byte `res+0x2c` | not used | `38 5C 24 7C 75 64` |
| `0x1410fd559`–`0x1410fd590` | fallback: `vt3(338)` → `0x14106c3d0` → x,z; else object `+0x40/+0x48` | not used | `BA 52 01 00 00 … FF 50 18`, `E8 54 EE F6 FF`, `8B 43 48 F2 0F 10 43 40` |
| `0x1410fd5b2` | stores `(x,z)` to out (x=res+0x50, z=res+0x58) | not used | `F3 0F 11 07 F3 0F 11 4F 04` |
| `0x140c1c8c0` (300 B) | generic dummy-by-name lookup on object: base (comp 338 `0x14106c3d0` or obj pos), name search, world transform | not used (new info) | `0x140c1c914 FF 50 18`, `0x140c1c991 E8 EA FE 08 00`, `0x140c1c9ad E8 8E 05 09 00`, `0x140c1c9cd C6 47 2C 01` |
| `0x140cac880` (346 B) | name lookup in `owner+0x30` dummy table; compares exact bytes (`0x1443d8d00`), strips numeric/`_` suffix via `"0123456789_"` (`0x145112a00`, len 11) | not used | calls `0x1400559e0`/`0x1443d8d00` |
| `0x140cacf40` (804 B) | dummy local pos+yaw → world: `x'=dx·cosφ−dz·sinφ+ox`, `y'=dy+oy`, `z'=dx·sinφ+dz·cosφ+oz`, yaw'=wrap(φ+yaw,2π) | not used | sinf `0x14499aa00`/cosf `0x144999cf0` at `0x140cacff4/fff`; stores `0x140cad050`; wrap `0x140cad06c` |
| `0x14106c3d0` (251 B) | object place: obj x,z (+0x40/+0x48), y = terrain `0x14116dda0` when comp+0x24 bit0, 0 when bit3, else obj y; not box centre | not used for carts; sound place note corrected | `0x140db852d` call; `0x14116dda0` call; `vt3(338)` |
| `0x140ca9660` `.ifo` parser | `"Dummy"`@`0x145112968` at `0x140ca9ad1` → `0x140cac150` at `0x140ca9ae6` (fills object dummy table) | viewer `markets`/markers read dummies separately | string "Dummy"; `E8 65 26 00 00` at `0x140ca9ae6` |
| `0x1422a8190` (1633 B) | `LogisticNode` reader: `TransporterCountMax +0x10`, `TransporterAsset +0x14` (`0x1422a81f1`), `TrainAsset +0x18`, `PathLayers +0x2c` (`0x1422a8421..`) | not used | tags `TransporterAsset`, `PathLayers`; calls `0x140090840`/`0x14008cbc0` |
| `0x14202be90` / `0x142116950` | getter property 796 (`0x31C`) `Transporter7` block; reader Capacity/speeds/FeedbackType/wagons (+0x10..+0x2c, Speed +0x1c) | not used | immediate `1C 03 00 00` at `0x14202bea4`; tags `TransporterSpeed`/`TransporterCapacity` |
| `0x1410fc820` (276 B) / `0x1410fd240` (553 B) / `0x1410ffef0` (148 B) | CTransporter ctor / reset-park / visual reset: call `0x1410fd4c0(&ref+0x18)` and store to `+0x98` | not used | calls `0x1410fc8b3`, `0x1410fd2b8`, `0x1410fff50`; store `F2 0F 11 … 98 00 00 00` |
| `0x1410fd7a0` (887 B) | `rdgs::CTransporter::ArriveAtNextWaypoint`: on arriving at next building sets `+0x98 = last point of path +0x48` (`0x1410fdae9`) | not used | log `"ArriveAtNextWaypoint"`; bytes `0x1410fdae9` |
| `0x1410f3790` (1217 B) | `CLogisticNode::CreateTransporterImpl`: chooses type 0/1/2 and cart asset, constructs CTransporter (`0x14110bf90`/`0x14110c050` → `0x1410fc820`) | not used | log `"Create new transporter type {}"`; calls `0x14110bf90/0x14110c050` |

**Checked with shipped data:** `about transporter_spawn`: `.ifo` only, 358 files, 358 times by `Name`; exactly one per file → no entry/exit or side variant. Extracted `factory_colony_01_04.ifo` (data8.rda, 3810 B): `Dummy transporter_spawn` at line 94 with `Position 0.7578484 / 0 / -2.320455`, `Rotation y 0.99984 w 0.01947728` (near building edge). `about TransporterSpeed`: assets.xml 4 elements (120028/120027 1.4, 120025 2.5), properties.xml default `0.7`; reader `0x142116950` stores it at `+0x1c`; `Transporter7` block via property 796. `about TransporterAsset`: default `1010104 FactoryTransporter`, `120062 TractorTransporter` on Fuel Stations, `120025 TrainTransporter`; `PathLayers` default `Street`, values Street/Railway/Street;Railway/Air. `InfoTipHeight` only in `ProductionChain` (36 places, default 400). Viewer: `rust/app/src/front.rs` treats `.ifo` Dummy names starting with `transporter` as side carts leave the plot (`carts()`, lines 173–185) and test feeds `"Transporter_spawn"`; no cart path/start-stop code in tree (`chain_scene.rs` not present).

**UNKNOWN:** whether destination stop uses destination's `transporter_spawn` (`0x1410fd4c0` called only with `CTransporter+0x18` owner ref in all 3 call sites; at arrival `0x1410fdae9` sets `+0x98` to last point of path-planner vector `+0x48`; path planner's own building street-connection geometry not decoded here); exact `.ifo` dummy → object table structure (`0x140cac150` layout; 0x60-byte record; offsets +0x20..+0x48 seen in `0x140cacf40`); who calls `0x1410ffef0`'s two virtual wrappers (`0x1410ef5d0`, `0x1410f0b50`) at gameplay level; which building variations/`.ifo` lack `transporter_spawn` and hit fallback (only total 358 known).

**Leads confirmed / WRONG:** **WRONG (Anno 1800), `docs/shared/engine/hand-written-values.md:881` and `:999`:** `"transporter"`/`transporter_spawn` is **not** "a name checker, no exe constant"; in today's 1800 exe exact string is at `0x14514e538` (length 17) and `0x1410fd4c0` reads it at `0x1410fd50b`/`0x1410fd537` (marked at old lines). Confirmed `docs/shared/fixes/app-and-tools.md:1587`: 1800 asks building for `transporter_spawn` through `0x1410fd4c0` (re-read today: string ref, dummy lookup `0x140c1c8c0`, three call sites); `feedback_door` not re-read. Confirmed `sound.md:3312` correction: `0x14106c3d0` gives object's place with ground height (bit0 +0x24)/0 (bit3), not box centre; reused as cart fallback (`0x140c1c8c0` at `0x140c1c924`, `0x1410fd577`). Confirmed job 108: `TransporterAsset`/`PathLayers`/`QueueConfiguration` read by LogisticNode reader `0x1422a8190`; do not name cart's place.
