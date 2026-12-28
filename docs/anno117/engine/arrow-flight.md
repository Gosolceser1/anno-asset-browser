# Anno 117: how an arrow flies

Decoded 2026-12-24 in the analysed `Anno117.exe` and the shipped data; re-checked 2026-12-27 in the installed
`Anno117.exe` (390,386,168 bytes, 2026-12-10, SHA-256 `4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`,
identical to `tools\Anno117.exe`). PROVEN unless a line says otherwise. Nothing here is evidence for Anno 1800.

**Build note (installed exe, 2026-12-27):** the addresses `0x143285910`, `0x143bbfa50`, `0x143bc2890` and
`0x142784670` of the older sections below belong to the analysed copy; in the installed exe they lie in unrelated
functions (`0x1432855e0` cheat/log, `0x143bbf900` trail, `0x143bc2660` property reader, `0x1427844a0` ImpactEffects
parser; `0x143285910` is not the height formula and `0x143bc2890` is not the flight function). The flight code is
`0x143bc5f00`, the height helper `0x1432870c0`; the field offsets and formula are unchanged.

**The projectile's asset**

- Reader in the analysed copy `0x142784670`: ProjectileSpeed +0x10, ShotAngle +0x14, RotationMode +0x18,
  RandomRotationOnImpact +0x1a, TraversalMode +0x1c (installed enum-name table at `0x145673a38/a40/a48`: Linear 0
  `0x14564FEE4`, InverseEaseInOut 1 `0x14566C000`, EaseInOut 2 `0x14566C018`; `0x14566ed48` is inside
  `VideoCameraSequence`). The installed exe reads TraversalMode as a signed 16-bit word (`0x143bc60cf` `0F BF 4D 1C`)
  and uses the same asset offsets in `0x143bc5f00` (ShotAngle `[rbp+0x14]` degrees) and `0x143b8e410`
  (ProjectileSpeed -> `Velocity`); the installed asset reader's address was not searched. No shipped asset sets
  TraversalMode; INFERRED: Linear.
- Asset 51195 "Projectile Arrow Burning" (base 31826): `<Projectile />` is empty, so speed 10 and angle 30 are
  inherited from base 31826; `projectile_arrow_burning_01.cfg`. The Roman tower archer (41151) shoots it at ships:
  AttackBehaviorTorch/ProjectileGUID.

**Where a shot leaves (muzzle): the dummies `projectile_ranged` and `projectile_torch` — PROVEN**

- Shipped rule: `data/base/config/game/datasets.xml`, DataSet `SequenceMarker` (Id 2615), Item `FireProjectile`
  Id 2: *"Will spawn projectile one frame in the future of this time in the sequence at the position of the dummy
  \"projectile_torch\" and/or \"projectile_ranged\"."*
- Shipped files: `data/base/graphics/roman/units/army/onager/onager.ifo` has `<Dummy><Name>projectile_ranged</Name>`
  at `(-0.18070637, 1.5513191, 0.0052772276)`; its sequences `16803329` (Duration 3966) and `302016001` (Duration
  3971) carry `<SequenceMarkerID>2</SequenceMarkerID>` at 1566 / 1600 ms.
  `data/base/graphics/roman/units/army/scorpion/scorpion_large_01.ifo` has `projectile_ranged` at
  `(-0.08933525, 0.29383117, 0)` (the `library/props/decoration/military` copy has no `Dummy`; ballista tower asset
  50973 and ShipModuleElement Scorpion); `archer_stationary_01.ifo` has both `projectile_ranged` and
  `projectile_torch` at `(0.08909473, 0.42554885, -0.015552215)`, marker ID 2 at 900 ms. ShipModuleElement
  Catapult uses `onager.cfg` (onager.ifo dummy); asset 31822 "Soldier Roman Onager" has ProjectileGUID 49808.
  `shootTurret` and `shootturret` are absent from `Anno117.exe`, and there is no dummy/asset/identifier named
  `turret` (the lowercase bytes `turret` occur only inside a 114-byte gibberish token at `0x146D03085` within
  `0x146D03050`).
- Exe: `0x143595be0` processes sequence markers; slots 2 and 3 call `0x1435969b0(&s_98, u16(kind))` at
  `0x1435962ad` (`e8 fe 06 00 00`) and `0x143596427` (`e8 84 05 00 00`). Slot 2 matches FireProjectile Id 2;
  slot 3 selects the other dummy (`projectile_torch`; slot 3's marker name is unresolved/INFERRED).
- `0x1435969b0` calls `0x1435968c0` at `0x143596ac4` (`e8 f7 fd ff ff`; the only call site of `0x1435968c0`) with
  the 16-byte model string view copied from `[object+0x4f8]` and the marker kind. An inlined duplicate loop at
  `0x143596b60..c40` repeats the lookup (`0x143596ba9`/`0x143596beb`) and calls append `0x1423c7640` at
  `0x143596c34` (`e8 07 0a e3 fe`), not `0x1435968c0`.
  `0x1435968c0`: `0x1435968d1` `48 8D 05 38 D6 1A 02` -> `0x145743f10` `"projectile_ranged"`;
  `0x1435968de` `66 41 83 F8 02` (`cmp r8w,2`); `0x1435968e3` `48 8D 3D 3E D6 1A 02` -> `0x145743f28`
  `"projectile_torch"`; `0x1435968f8` `48 0F 44 F8` (`cmove rdi,rax`) -> kind 2 gives `projectile_ranged`, else
  `projectile_torch`. Lookup: global `[0x1472E6630]` -> `0x143391670` (miss creates the 3144-byte model object with
  `0x143393ee0` -> `0x143395aa0` -> `0x143396160`, which reads `.ifo` tag `"Dummy"` at `0x143396587`; `0x14339bfe0`
  reads `Name`/`Position`) -> `0x14339c7a0` (trims trailing `[0-9_]` only for the bucket key at `0x14339c800`, then
  full-name length + memcmp via `0x1451e6f50`: byte-exact, case-sensitive). Position = `[entry+8]` qword (x,y) +
  `[entry+0x10]` dword (z) (`0x14359696c/971/974/978`); dummy rotation is not read here. Fallback when the global,
  object or dummy is missing: `(0, 0.5, 0.35)` (`0x14359697d..985`, constants `0x146323af0`=0.5,
  `0x146323a4c`=0.35). Returned local offset is appended by `0x1423c7640` (`0x143596aed`) and stored by
  `0x143596e10` (`0x143596764`); world-space transform of the offset is unresolved/OPEN.
- Viewer: `rust/app/src/artillery.rs:39-40` `ON_TOWER="turret"` / `AT_MUZZLE="shootturret"` are used only by
  `of_1800`; Anno 117 has neither string, its guns' `.ifo` files use `projectile_ranged` / `projectile_torch`.
  `of_117` (current lines 341-378) currently guesses the muzzle from the vanishing stone animation (lines 356-372,
  stone sampled 361-366; `of_1800` is lines 304-339); the game's onager muzzle is the `projectile_ranged` dummy
  above. Viewer `dummy()` compares ASCII-case-insensitively (`artillery.rs:186-190`); the exe's dummy names are
  byte-exact/case-sensitive.

**Built (2026-12-27, `rust/files/src/muzzles.rs`, `Leaves`):** the name and the number of the mark are read at 0x1435968d1 (checked again: `lea rax`, `cmp r8w,2`, `cmove`), the place and the second from the `.ifo`;
`artillery.rs` (onager) and `burn/troop.rs` (archer) use them, and the animation only for the way in which it lies there. Measured side by side: the stone of the onager is gone at 1.567 s, last at [0.212, 1.401, 0.015]; the game's leaves at 1.600 s from [-0.181, 1.551, 0.005].
The "one frame in the future" of the rule is left out: how long a frame is, is not in the files.

**Fields of the running projectile (PROVEN, installed exe)**

- `0x143b56a50` binds into the sub-struct at parent+0x10: `"ProjectileGUID"` 0x14568d3a0 -> +0x10,
  `"LaunchPositionWS"` 0x145771688 -> +0x14, `"LaunchRotationWS"` 0x1457716a0 -> +0x20, `"AimAtPositionWS"`
  0x145771660 -> +0x30, `"ImpactAtPositionWS"` 0x145771670 -> +0x3c, `"ImpactAtAnything"` 0x145771638 -> +0x48.
- `0x143bc2660`: `"LaunchTime"` 0x1457446c8 -> +0xa0; `"Velocity"` 0x14544b018 -> +0xa8.
- `0x143b8e410` fills the record: `LaunchTime` = delay + now ms (`0x143b8e5dc..5e3`), `Velocity` =
  `max(ProjectileSpeed, 1.0)` (`0x143b8e5ea..5f9`, 1.0 at `0x146323cb0`), state `[rbx+0x98] = 0` (`0x143b8e589`).

**The place on the way, every frame** (`0x143bc2e00` -> `0x143bc30c0` -> `0x143bc5f00`; changed from the analysed
copy's `0x143bbfa50`/`0x143bc2890`)

- Per-frame position/end `0x143bc5f00` (767 bytes; called from `0x143bc30c0` at `0x143bc31d8`):
  - `d = |AimAt.xz - LaunchPos.xz|` (`0x143bc5f6a`, `0x143bc5f74`, `0x143bc5ff6..6013`), `h = AimAt.y - LaunchPos.y`
    (`0x143bc5fc8`), `time_aim = d / Velocity` (`0x143bc6013`), `time_impact = |ImpactAt.xz - LaunchPos.xz| /
    Velocity` (`0x143bc6036`, `0x143bc5f95..6036`), `elapsed = (now ms - LaunchTime) / 1000` (`0x143bc6075..608d`).
  - `t = clamp(elapsed / time_impact, 0, 1)`; TraversalMode `[assetConfig(rbp)+0x1c]` (signed 16-bit word) eases
    t: 0 linear; 1 `acos(1 - 2*t)/pi` (`0x143bc60d7..6104`, `0x14227f3f0` arccos); 2 `(1 - cos(pi*t))/2`
    (`0x143bc60e1`, `0x14076e070` cos; `0x143bc60a1..6111`). x,z interpolate LaunchPos -> ImpactAt by the eased share
    (`xmm6`, `0x143bc6144..617f`); `x_way = eased_t * |ImpactAt.xz - LaunchPos.xz|` (`0x143bc6126`).
  - Height helper `0x1432870c0(x, angle rad, d, h)` (113 bytes): score = `tan(angle)*x +
    min(-0.0005, (h - tan(angle)*d) / d^2) * x^2` (`0x1432870e6 call 0x1432b3cd0` = tanf; `0x1432870f3` loads
    -0.0005 from `0x1463247a0`; `0x143287101` d^2; `0x143287114 vminss`; `0x143287128 vaddss`; checked numerically:
    x=2, angle=0.5235987756, d=10, h=3 -> 1.0437604). Called at `0x143bc6135` with angle =
    ShotAngle `[rbp+0x14]` degrees * 0.0174532924 (`0x143bc6119..1e`, `0x143bc6135`); y = score + LaunchPos.y
    (`0x143bc613a`). The arrow leaves at its angle and falls so that it hits; there is no gravity. The -0.0005 only
    counts for targets so high that the straight line at the angle passes under them; those are missed.
- End rule: `vaddss` at `0x143bc6183` forms time_impact + 0.1, `vaddss` at `0x143bc619d` forms time_aim + 0.1
  (0.1 at `0x1463238f4`); the compares are `vcomiss` at `0x143bc6191` (flags read by `seta al` at `0x143bc61ab`) and
  `vcomiss` at `0x143bc61ae` (`ja` at `0x143bc61bd`). If `elapsed > max(time_aim, time_impact) + 0.1`, `0x143bc5f00`
  returns 2 and copies ImpactAtPositionWS verbatim (`0x143bc61e2` `C5 FB 10 43 3C` etc -> `+0` output,
  `0x143bc61f1 mov eax,2`); return 1 if only time_aim + 0.1 is exceeded (`0x143bc61f8`), else 0. `0x143bc2e00` sets
  state `[proj+0x98] = 2` iff collision != 0 OR flight == 2 OR (`[proj+0xe6] != 0` AND (`[proj+0xe4] != 0` OR
  `[proj+0xe5] != 0`)) (`0x143bc3065..3093`, compare `0x143bc3072 41 83 FF 02`; branch `0x143bc3078..3091`).
- **Landing height and aim point:** launch handler `0x143b8e9e0` (mode 0) calls `0x143bc3fd0` at
  `0x143b8eb75`; for the default point target (`b[request+0x18] != -1`) `0x143bc3fd0` samples ground height at xz
  with `0x142d26880` at `0x143bc4169` (valid byte `[rsp+34h]`, invalid -> 0.0: `0x143bc4172..418a vblendvps`,
  xmm8=0), gets target entity with `0x1435b71a0` (`0x143bc41a4`), computes
  `y = ground + 0.6 * [target entity+0x4C0]` (`0x143bc41a9..41be`, `0.6` at `0x146323b40`; `0x143bc41be vaddss`),
  x,z jittered +-0.03 (`0x143bc40bb..40ef`); branch `b[request+0x18] == -1` (`0x143bc41d8`) aims at a game
  object's position. Impact point `0x143bc4730` normally equals the aim point (flag 1 = ImpactAtAnything); mode 1
  extension/cell-walk `0x142271980` is open/UNRESOLVED.
- **Collision with world/objects:** `0x143bc36b0` calls `0x143bc7570` at `0x143bc38f9`; `0x143bc7570` for each
  grid candidate computes trajectory y with `0x1432870c0` (`0x143bc78c2`) + LaunchPos.y (`0x143bc78c7`), subtracts
  ground height `0x142d26880` (`0x143bc78e9..790d`, invalid -> 0.0 via `0x143bc7799`/`0x143bc7907`), skips while
  trajectory height above ground > `[candidate entity+0x4C0]` (`0x143bc791d` `C5 F8 2F B0 C0 04 00 00`,
  `0x143bc7925 77 7A ja`), else calls `0x143bc81e0` for the exact hit check (`0x143bc7972`).
- **`0x143529200` is not in the projectile path:** building stand height (highest ground over footprint) is called
  only from placement code (`0x143502da0`, `0x143509c80`, `0x14351b640`, `0x143f4db80`), never by launch, flight or
  collision. The ground the arrow uses is the heightmap sample `0x142d26880` (null/out-of-bounds returns valid=0;
  otherwise `f[arg2]=0x142d29050(...)` and valid=1 at `0x142d26a56`).

**The archer** (`roman/units/army/archer_stationary_01`): "Ranged Attack 1" (302016001) has FireProjectile marker
ID 2 at 900 ms; its hand shows the arrow (condition 256) until 901 ms (analysed copy).

**Used by the viewer**: the archers who light the burning hole (`arrow_flight_117.py`, `archers_117.py`,
`volley.py`, Rust twins `burn/flight.rs`, `burn/volley.rs`), who stand far enough away for the -0.0005 never to
count. `burn/flight.rs` comment cites the stale addresses; its twin `arrow-flight.md` above now gives the installed
ones (`0x143bc5f00` flight, `0x1432870c0` height). `burn/volley.rs:25` `GROUND = 0.0` is INFERRED/APPROXIMATE, not
the engine rule: 0.0 is only the engine's invalid-heightmap fallback; the engine's ground is terrain/stand height
and its aim height is `ground + 0.6 * target height` (`0x143bc41be`); the viewer uses `GROUND` only for the
archers' feet and minimum stand distance (lines 142-145).
