# Anno 117 — volcano phase effects (E17)

Working notes from the installed `Anno117.exe` read with
`anno_research 117 code` on 2026-12-26. This extends the volcano findings in
`docs/shared/fixes/particles-and-effects.md`.

## What is now read

- `FadeTime` is used by three readers:
  `0x142327D10` (the general effect/gate reader), `0x142BC6930`, and
  `0x14A4C9370` (the day/night transform reader). This round inspected
  `0x142BC6930`.
- **`0x142BC6930` is the `VisualEffectConfig`-side reader.** It reads
  `DummyVisibilityCondition` (`0x1456A4A78`), `ActiveTimes`
  (`0x1456A4AA8`), `MinTimeBetweenEffects` (`0x1456A5888`),
  `MaxTimeBetweenEffects` (`0x1456A58A0`) and `FadeTime` (`0x14556A1A8`).
  The last three are written into the object at **+0x78, +0x80 and +0x88**
  (instruction ranges `0x142BC7795..0x142BC77F6` for the three reader calls).
- The constructor at `0x142BC3840` sets the vtable `0x145687AA0`; its
  `FadeTime` store is a float-sized **8-byte** reader argument, so the field is
  the usual time value used by this config family. The general `FadeTime`
  semantics (alpha/scale over elapsed seconds) were already decoded for
  day/night and lamps in `docs/shared/fixes/rendering-and-materials.md`.
- The `VisualEffectConfig` objects are the assets named by the volcano's
  `.ifo` dummy `MetaTags`; the existing `phase_effects_117.py` notes establish
  that a phase names `PhaseSequence` and an effect asset names its phases,
  seconds and CFG list. The *runtime* place that reads `[config+0x88]` for
  `DummyVisibilityCondition == VolcanoPhase` is in the next section.

## Which file is shown, and when — PROVEN, installed Anno117.exe, 2026-12-26

`CDummyVisualEffectsManager`: update of its entries 0x143170060, entries that always run 0x14316fdd0, "is it due"
0x1431711a0, ends 0x14316fc50. Fields of VisualEffectConfig: CFGs +0x48 to +0x50 (0x10 each), IsLooping +0x68,
AverageEffectDuration +0x70, MinTimeBetweenEffects +0x78, MaxTimeBetweenEffects +0x80, FadeTime +0x88. Times are 64-bit
milliseconds.

- **File:** drawn by lot at each start, a number from 0 to count - 1 (0x143170871 and 0x14316fe96, both through
  0x1482f3710, which includes both limits).
- **End:** entry +0x70 = start + AverageEffectDuration (0x14316ffea); 0x14316fd00 takes it out when that time has come.
  So the old effect stays beside the next one.
- **Pause:** once now + FadeTime is past that end (0x143171448), a pause is drawn from Min- to MaxTimeBetweenEffects
  (0x1431714fb to 0x143171505); the next start is now + pause (entry +0x78), due when that is smaller than now
  (0x143171526). FadeTime does nothing else here; no code read so far changes a transparency with it.
- **Without IsLooping** (entry +0x69 = 0): begins once and stays.
- **Kinds of an entry (+0x2c):** 2 is the time of day (compared with the hour at 0x1431711d9; past its ActiveTimes the effect
  ends at once, 0x143171219), 3 is always due (0x143171240), else a phase.

Built in `rust/files/src/phases.rs`, for the phases. NOT built: kinds 2 and 3, because no object needs them: the five assets with
them (182943 sand storm, 182951 gust, 184623 sand devil, 184625 and 184627 flying animals) are named by none of the
12,769 shipped .ifo files (volcano numbers are found by the same search). What places them on a map: UNKNOWN.

- **Kinds by number** (names in their order at 0x1439bb120): 0 FloodingSeason, 1 VolcanoPhase (runs only with DLC 67902,
  0x142d2de20), 2 Daytime, 3 None.
- **How many begin at once:** in one update at most ceil(objects with dummies x share) effects of a kind begin (0x143170795 to
  0x1431707be, counted at 0x1431709c3). They are mixed by lot first (0x143170710 on). The share is drawn from 0.3 to 1 (0x143170578), for the volcano it is
  1 - |C - P| / |P|, P the place of the volcano, C the middle of a rectangle (0x14317060d to 0x1431706cf; whose: UNKNOWN). The list is made
  anew in each update, so what did not begin is still due in the next: the limit spreads the starts, it leaves none out.

## Shaking the camera (`CameraShakeConfig`) — PROVEN, installed Anno117.exe, 2026-12-26

- Reader: 0x142a867d0 (`TranslationConfig`, `RotationConfig`, `EasingConfig`, `OriginDistanceConfig`); 0x142a86290 reads `MaxIntensity` (+0) and
  `OscillationSpeed` (+4) of the first two. A shake starts at 0x143158ec0: its start and its length are kept in milliseconds (x 1000, 0x143158fa3).
- Each picture: 0x1435370a0. For all shakes that run, 0x143537630 works out a strength of 0 to 1: comes in over the first share of the time
  (+0x18, curve +0x10), goes out from the share +0x1c on (curve +0x14), and less with the distance from where it began (+0x20, curve +0x24).
  Of several starts of one shake the strongest counts. Then the strongest of all shakes wins, for moving and for turning apart: they do not add up.
- **The movement is noise, no swing.** t = milliseconds x `OscillationSpeed` (0x1435373dc). With (a, b, c) = the place of the camera
  (rdx = camera + 8, the same 12 bytes that the distance is measured from, 0x14315614b to 0x14315615b)
  the shift is `MaxIntensity` x strength x [n(a+t, b+t, c+t), n(b+t, c+t, a+t), n(c+t, a+t, b+t)] (0x1435373ff to 0x143537448); n = 0x144de4c30, noise
  over a grid with 6t^5 - 15t^4 + 10t^3 between the points (Perlin). So `OscillationSpeed` counts cells of the noise in a millisecond.
- The turn takes `RotationConfig` in degrees (x [0x146323838] = pi / 180) and two noises the same way (0x143537453 to 0x1435374d5).
- The noise is Perlin's improved noise: table of 256 numbers laid out by 0x144de4f70, slopes 0x144de4b90 (hash & 15). The curves are 0x1422863a0,
  26 of them by number.
- The shake is an object of 0x70 at +0x6E0 of the camera manager (made at 0x143153eac, no constructor of its own): shift +0x48 to +0x50,
  there when +0x54 is 1 (0x14353743c, 0x14353744e); two turns in radians +0x58, +0x5c, there when +0x60 is 1 (0x1435374cf).
  0x143156740 writes its first float (0 or 1), 0x143159030 clears both flags (the step 0x1435370a0 runs from the camera update 0x143155e90 at
  0x14315615b).
- **Who reads it — PROVEN (2026-12-26):** the main game frame builder 0x14046e630 (the one that sends BeginFrame with kind 1, see
  `ANNO117-OPTIMIZATION-MAP.md` 3.4 switch 1). After 0x140a9b720 returns the active SessionCamera in rbx (0x14046e926..e92b) it copies
  the camera pose from [SessionCamera+0x6E8] into a local 0xA0 pose at [rbp+20h] (ctor 0x1435378b0 at 0x14046e920, copy 0x143537cf0 at
  0x14046e937..e942) and loads rax=[rbx+0x6E0] (0x14046e947):
  - **Shift (+0x48..+0x50), flag +0x54:** `vmovups xmm5,[rax+48h]` and `mov rcx,[rax+50h]` (0x14046e957..e95c) then `shr rax,32; test al,al;
    je` tests byte +0x54 (0x14046e960..e969; +0x50 low dword is shift.z, its high byte is the flag). When set, xmm5 and rcx.z are added to
    the eye (pose+8 = rbp+28/+2c/+30, 0x14046e96b..e970, 0x14046e984..e98d) and the same three numbers are added to the look-at target
    (pose+0x14 = rbp+34/+38/+3c, 0x14046e96b/e97a/e992..e9a6). Shift and target both get the identical world vector, so **the frame is the
    world frame (X, Y, Z of the pose): a pure translation of the whole camera, orientation unchanged** (the old INFERRED note is now PROVEN).
  - **Turns (+0x58, +0x5c), flag +0x60:** `vmovsd xmm0,[rax+58h]`, `cmp byte [rax+60h],0; je` (0x14046e9b7..e9c6); when set it calls
    0x143c6de50(rcx=&pose, xmm1=+0x58, xmm2=+0x5c) at 0x14046e9d4..e9d8.
    - **0x143c6de50:** axis 1 = normalize(cross(up, forward)) with up = pose+0x20 and forward = pose+0x30 (cross at 0x143c6df46..0x143c6df95,
      normalize 0x143c6e005..0x143c6e032); axis 2 = normalize(up) (0x143c6e084..0x143c6e0d7). Quaternion q1 = (cos(t1/2), axis1 *
      sin(-t1/2)) = rotation by **-t1** about axis1 (0x143c6df99..0x143c6dfc8, 0x143c6e032..0x143c6e05b); quaternion q2 =
      (cos(t2/2), axis2 * sin(-t2/2)) = rotation by **-t2** about axis2 (0x143c6e050..0x143c6e07f, 0x143c6e0ef..0x143c6e13d). So **+0x58 is a
      pitch (tilt about the camera's horizontal side axis `cross(up, forward)`) and +0x5C is a yaw (about the camera's up axis)**; the
      stored angle is applied with the opposite sign. The rotations are composed so that the first acts around axis1 and then the second
      around axis2 (the product is applied to the forward vector at 0x143c6e1b7..0x143c6e2c1). The new forward is normalized
      (0x143c6e2c5..0x143c6e31f); the target becomes eye + |target-eye| * forward' (distance eye→target computed at 0x143c6df99..0x143c6df4b,
      result at 0x143c6e31f..0x143c6e367); the eye and the up vector are not changed. The function writes pose+8..0x27 (eye, target, up.xy)
      and pose+0x28..0x3b (up.z, scalar, forward.xyz) back (0x143c6e36d..0x143c6e383).
    - The same helper is also called from 0x143c6d9f0 (a vtable-table entry, table 0x14577b360): it takes a tick count, divides by 1000
      (0x143c6da9a..0x143c6daaa) and passes the scaled turns of its state to 0x143c6de50 (0x143c6dac5) — a timed use of the same turn
      helper, separate from the camera step.
  - After the shake the frame builder passes pose+8 (0x34-byte camera transform) and pose+0x3C (0x28-byte camera params) to the render
    interface 0x1422d9500([0x14746F878], edx=0, r8=pose+8, r9=pose+0x3C) at 0x14046e9e5..e9f6 and destroys the pose copy at 0x14046ea00.
- In the viewer: `rust/files/src/shakes_117.rs` reads the numbers; `noise_117.rs` the noise and the curves, `rust/app/src/camera_shake.rs`
  shakes the picture with them (since 2026-12-26; a hit seen from 60 m moves the camera by 0.095 m and turns it by 0.049 degrees at most).
  The turns: `turn` of camera.rs, first up, then to the left, about the shifted eye.
