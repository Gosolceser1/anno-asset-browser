# ENGINE-117-ANIMATION-MAP — Anno 117 animation config, transforms and clocks

Anno 117's animation map (the 117 counterpart of `docs/anno1800/engine/rendering/ANNO1800-ANIMATION-MAP.md`).
Related: `docs/anno117/engine/resources/ANNO117-05-CONFIG.md` (the CONFIG tree: kind 14 `ANIMATION_TRANSFORM`, kind 20
`ORIENTATION_TRANSFORM`, their pools and readers), `docs/shared/fixes/animation-and-feedback.md` (117 sequence/feedback
notes), `docs/shared/fixes/cloth-and-plants.md` job 64 (alignment modes of both games).

## Job 115 (Anno 117, 2026-12-28, installed exe raw `short`/`code`/`bytes`/`about` + shipped cfg census): what turns the hands of a clock on a building — code PRESENT, shipped content NOT PRESENT

**Short answer.** The Anno 117 executable contains the same `ANIMATION_TRANSFORM` `<Alignment>` clock code path as Anno
1800 (reading `<Alignment>` into the step byte `+0x58`, jump table `0x142319ad8`: **5 = hour+minute, 6 = minute, 7 =
second**), and it uses the **PC's local wall-clock time** (`GetSystemTimeAsFileTime` → `_time64` → `_localtime64_s`,
Windows local timezone and DST included), not the game's time of day. **No shipped Anno 117 file uses alignment 5, 6 or
7** (`anno_research 117 about Alignment`: 0 = 9,000, 3 = 81, 2 = 42, 4 = 4 occurrences in 1,793 `.cfg`), and no shipped
117 asset, model, cloth, texture or text names a clock or sundial building. So the engine code is **PRESENT** (generic),
the shipped content is **NOT PRESENT**. **Viewer today:** `rust/files/src/turning.rs::aligned` already implements 117
clock modes 5/6/7 (`clock` base 5 for `Which::Anno117`) with `about_z(angle) = unit(multiplied(own, [0, 0, -sin(angle/2),
cos(angle/2)]))` and angles read from the 117 exe; `rust/app/src/shown.rs` `aims` passes `clock: Some(saved::hands())`
from Win32 `GetLocalTime` (`rust/app/src/saved.rs::hands`). Since 117 data never selects 5/6/7, the viewer's clock path
runs only on Anno 1800 data, not on 117 data. *Not checked by DeepSeek:* no viewer/window run, no test run.

### (a) Which data marks a clock and its hands — NOT PRESENT (evidence of absence)

- **Tag and place:** `<Transformer><Config><ConfigType>ANIMATION_TRANSFORM</ConfigType>...<Alignment>N</Alignment>` inside a
  `MODEL` (or other transform owner). Reader `0x14a477830` (animation-step reader; called from `0x14a477ab0` with string
  `Alignment` at `0x14543f9b8`) stores one byte into step/config **`+0x58`** through `0x1404fcdb0(arg2,&s_18,arg1+0x58)`
  at `0x14a477abb`. *What it does:* reads the XML `<Alignment>` value of an `ANIMATION_TRANSFORM` step into the step
  record. *Viewer:* `rust/files/src/turning.rs` reads this tag for the turning rules; `rust/app/src/cloth/in_wind.rs`
  checks `<alignment>2<` for wind cloth. *Finds again:* string `0x14543f9b8`, reader `0x14a477830`, call at `0x14a477abb`.
- **Shipped values (census of all 34,483 text files of the installed 117 `maindata`; `anno_research 117 census` +
  `about Alignment`):** `<Alignment>` occurs 9,127 times in 1,793 `.cfg` files, in `ANIMATION_TRANSFORM` only:
  **0 → 9,000; 2 → 42 (weather wind, 27 files); 3 → 81 (camera, 77 files); 4 → 4 (camera upright)**; **1, 5, 6, 7 → 0**.
  *Per-file split of 0/1/2/3/4 is the job-64 count for 0/2/3/4; occurrence counts re-read today.*
- **The 4 files with Alignment 4** (not clocks; UI infolayer markers): `data/base/graphics/ui/infolayer3d/infolayer_icon_marsh_slot.cfg`,
  `.../infolayer_icon_mountain_slot.cfg`, `.../infolayer_icon_river_slot.cfg`, `.../library/simple_marker_01.cfg`.
  All 19,444 `.cfg` files were extracted and searched: **0 files** contain `<Alignment>5|6|7</Alignment>`, and 0 contain
  clock-hand model names (`hour_hand|minute_hand|hand_hour|hand_minute|zeiger|hours_lod|minutes_lod|hour_pointer|minute_pointer`).
- **No clock/sundial content in shipped 117 data:**
  - `anno_research 117 about clock`: only 3 texts in `texts_english.xml` (lines 23787, 30983, 87134), no asset and no exe
    string; `about sundial`: one flavour text (line 96480), no asset; `about "water clock"`: two texts (30983, 87134);
    `about gnomon`, `about hourglass`, `about "sun dial"`: nothing in any file or text.
  - File names: `sundial` 0 files; `gnomon` 0; `horolog` 0; `clock` 6 files all UI/script: `data/script/types/generated/rdgs/cgameclockluabindings.lua`
    and five UI icon textures (`data/ui/2kimages/main/3dicons/ornaments/airport/icon_airport_clock_nw_0.dds`,
    `icon_airport_clock_ow_0.dds`, `.../cosmetic_dlc03/icon_clock_01_0.dds`, `icon_clock_02_0.dds`,
    `.../cosmetic_dlc05/icon_archway_clock_0.dds`); `hourglass` only `data/ui/2kimages/main/icons/icon_hourglass_0.dds`.
  - `heron_sun_sial_01..04.cfg` / `heron_sun_sial_02_blue.cfg` (`data/dlc03/graphics/library/modular_level_kits/heron/`)
    are **cloth sun sails**: `<Clothes><Config><ConfigType>CLOTH</ConfigType>` with
    `<FileName>data\base\graphics\library\modular_level_kits\diana_island\rdm\3rd_party_sun_sail_01.rdm</FileName>`,
    `<Name>3rd_party_sun_sail_01</Name>`, diffuse `heron_sun_dial_diff.psd`, normal `3d_party_sun_sail_normal.psd`, and
    only an `ORIENTATION_TRANSFORM` — not a sundial and no moving hands.
  - 117's shader time-of-day (`cTimeOfDay`/`cDayNight` in `cbPerFrame`, `ANNO117-ENGINE-MAP.md` §8, not re-read today)
    lights the sky/lamps/night glow, not clock hands; no shader system-time read was found.

### (b) The 117 clock code path and formulas (proven in code; unused by shipped files)

- **Evaluator and where alignment runs.** `ANIMATION_TRANSFORM` runtime evaluator **`0x14a471360`** (356 B; config
  `q[arg1+0x10]`; reads object flag `b[arg2+0x38] & 0x20` at `0x14a4713bb` to skip alignment; calls alignment
  **`0x142318f60(arg1,arg2,t3)`** at `0x14a471415` when config byte `+0x58 != 0` (`0x14a47140a`), spring `0x1423188f0`
  at `0x14a471401`, position offset `0x1423180d0` at `0x14a471457`, rotation `0x1423184a0` at `0x14a471490`). **[Job 246, confirmed 2026-12-31: evaluator `0x14a471360` calls spring `0x1423188f0` at `0x14a471401` when SpringEnabled +0x48 != 0 (checked `0x14a4713ec`); spring formula/state in rendering-and-materials.md Job 246.]**
  `0x14a471360` is entered through stub **`0x142317f70`** (`jmp 0x14a471360`, 47 B) which is slot 29 (`+0xe8`) of the
  32-slot class vtable **`0x14556d770`** (slot address `0x14556d858`; referenced at `0x14a46b3ce lea rax,[0x14556d770]`).
  *What it does:* per evaluation of one animated transform, applies its alignment/spring/offset/rotation to the
  transform state at `arg2`. *Viewer:* `rust/files/src/turning.rs` mirrors the steps; the address itself is not cited.
  *Finds again:* `0x14a471360`, stub `0x142317f70` in vtable `0x14556d770` slot 29, byte test `b[t3+0x58]` at `0x14a47140a`.
- **Dispatch in `0x142318f60`** (2964 B): `0x142318f7d 41 0F B6 40 58 movzx eax,byte ptr [r8+58h]`; `0x142318f85 FF C8
  dec eax`; `0x142318f87 83 F8 06 cmp eax,6`; `0x142318f8a 0F 87 3B 0B 00 00 ja 0x142319acb`; table base `0x142318fe7
  48 8D 15 12 70 CE FD lea rdx,[0x140000000]`; `0x142318ffe 8B 8C 82 D8 9A 31 02 mov ecx,[rdx+rax*4+2319AD8h]`;
  `0x142319005 48 03 CA add rcx,rdx`; `0x142319008 FF E1 jmp rcx`. Jump table **`0x142319ad8`** (7 relative dwords
  `0A 90 31 02`, `11 91 31 02`, `8F 91 31 02`, `E9 91 31 02`, `DA 96 31 02`, `1E 98 31 02`, `2F 99 31 02`): tags 1..7 →
  `0x14231900a` (light), `0x142319111` (weather wind), `0x14231918f` (camera), `0x1423191e9` (camera upright),
  **`0x1423196da` (hour+minute)**, **`0x14231981e` (minute)**, **`0x14231992f` (second)**. *What it does:* chooses which
  alignment target an `ANIMATION_TRANSFORM` looks at. *Finds again:* bytes `41 0F B6 40 58 … FF C8 83 F8 06 0F 87`,
  table at `0x142319ad8`.
- **Local time (PC wall clock, not game time):**
  - **`0x144f4c2b4`** (113 B) = MSVC `_time64`: `call qword ptr [0x14534ba98]` (IAT slot bytes `ee dd b9 06 00 00 00 00`
    = RVA `0x6b9ddee` → hint string `GetSystemTimeAsFileTime` at `0x146b9ddee`), then computes
    `t = (FILETIME + (-116444736000000000)) / 10000000` (`0xFE624E212AC18000`, magic `0xD6BF94D5E57A42BD`, `sar 23`),
    returning **seconds since 1970-01-01 UTC** (time_t; clamps above `0x793582AFF` = 3000-12-31 23:59:59 to −1).
    *What it does:* reads the OS wall clock as Unix seconds. *Viewer:* not called; viewer uses `GetLocalTime`.
    *Finds again:* IAT hint `GetSystemTimeAsFileTime`, constants `-116444736000000000`, `0xD6BF94D5E57A42BD`, `0x793582AFF`.
  - **`0x144f4cda8`** (765 B, reached through 5-byte thunk **`0x144f4d0f0`** `E9 B3 FC FF FF` = jmp `0x144f4cda8`) =
    MSVC `_localtime64_s`: rejects null/negative/>`0x793582AFF` with errno 22, calls `0x144f61d34` (tz init),
    `0x144f61138/0x144f61168/0x144f61198` (timezone/daylight flags), `0x144f55cdc` (408 B, seconds → calendar fields),
    writes a `struct tm` at `arg1`: **+0x00 `tm_sec` 0..59, +0x04 `tm_min` 0..59, +0x08 `tm_hour` 0..23**, +0x0c mday,
    +0x10 mon, +0x14 year, +0x18 wday, +0x1c yday, +0x20 `isdst` (mod 60/24 code at `0x144f4cf39/0x144f4cf84/0x144f4cfdb`).
    *What it does:* converts the time_t to **the PC's local date/time** with the Windows timezone and DST.
    *Viewer:* not called; viewer reads local PC time directly. *Finds again:* thunk `0x144f4d0f0`, `0x144f4cda8`, range
    `0x793582AFF`, field stores modulo 60/24.
  - **Time is re-read on every evaluation:** each clock branch calls `0x144f4c2b4` + `0x144f4d0f0` freshly; no cached
    time field is read or written in the node, and nothing in `0x142318f60` throttles it. The scene-graph caller loop that
    calls vtable slot 29 (`0x142317f70`) and its frame/tick timing was **not traced** (UNKNOWN; each evaluation uses the
    current PC second).
- **Clock branch formulas (whole):** inputs `h = tm_hour`, `m = tm_min`, `s = tm_sec` from `_localtime64_s`.
  - **Value 5, hour+minute, `0x1423196da`:** `0x144f4c2b4(&tp)` at `0x1423196de`, `0x144f4d0f0(&tm,&tp)` at `0x1423196ec`;
    `h' = h` if `h <= 12` else `h - 12` (`0x1423196f1..6fd`, `mov eax,[rsp+68h]; cmp eax,0Ch; jle; sub eax,0Ch`; h=12 stays
    12 → 360° which is the same rotation as 0°); **`a_h = (h' * 30 + m * 0.5) * (π/180)` rad** (`0x142319709 vmulss
    [0x1463243f0] = 30.0`, `0x142319711 * [0x146323838] = 0.0174532924`, minute ×0.5 at `[0x146323af0]`, sum at
    `0x142319730`). Range: h' 0..12, m 0..59 → 0..389.5° (0..6.798 rad). `c = cosf(a_h/2)` (`0x14076e070` at
    `0x142319739`), `f = sinf(-a_h/2)` (`0x14076e2d0` at `0x14231974c`). Rotation quaternion around **+Z**:
    `r = (0, 0, f, c)`; new orientation = **`q_own' = q_own ⊗ r`** (Hamilton product, `q_own` first, in place at
    `arg2+0x0c..0x18`): `x' = c*x + f*y`, `y' = c*y - f*x`, `z' = c*z + f*w`, `w' = c*w - f*z` (bytes
    `0x142319795..0x142319819` and store `0x1423197d3..0x142319800`; same right-multiplication in all three clock
    branches, position `arg2+0..8` untouched). This is a rotation of angle **−a** about +Z (right-hand rule: clockwise
    seen looking from +Z toward the origin), on top of the model's existing quaternion.
  - **Value 6, minute, `0x14231981e`:** fresh `_time64`/`_localtime64_s` (`0x142319822/830`);
    **`a_m = m * 6 * (π/180)` rad** (`0x14231983f vmulss [0x146324298] = 6.0`, `* 0.0174532924`; m 0..59 → 0..354°);
    same `r = (0, 0, sin(-a_m/2), cos(a_m/2))`, `q_own' = q_own ⊗ r`.
  - **Value 7, second, `0x14231992f`:** fresh `_time64`/`_localtime64_s` (`0x142319933/941`);
    **`a_s = s * 6 * (π/180)` rad** (`0x142319950 vmulss [0x146324298] = 6.0`, `* 0.0174532924`; s 0..59 → 0..354°);
    same `q_own' = q_own ⊗ r`.
  - **Where the result goes:** the in-place update at `arg2+0x0c..+0x18` is the transform state that the offset
    `0x1423180d0`, rotation `0x1423184a0` and spring `0x1423188f0` also read/modify; `arg2+0x38` is a flag byte (bit
    0x20 skips alignment, `0x14a4713bb`) and `arg2+0x3c` a condition mask tested by `0x14abba0f0` at `0x14a4713d7`.
    How `arg2` is packed into per-instance/world matrices or VAT/cbuffers was **not traced** (UNKNOWN).
- **Viewer parity check (read-only, 2026-12-28):** `turning.rs::aligned` uses `about_z(angle) = unit(multiplied(own,
  [0.0, 0.0, -sin(angle/2), cos(angle/2)]))` — the same `q_own ⊗ r` with `r=(0,0,-sin(a/2),cos(a/2))`; hour `(hour % 12)*30
  + minute*0.5`, minute `minute*6`, second `second*6`; `hour % 12` is equivalent to the exe's `h > 12 ? h-12 : h` as a
  rotation (12 vs 0 → 360° ≡ 0°, and q = −q for the half-angle sign). Viewer clock source: `saved::hands()` =
  `GetLocalTime` hour/minute/second → `View.clock` → `shown.rs::aims` `living.sees(View{..., clock: Some(...)})`.

### Address / byte table (Anno 117, 2026-12-28; what · viewer · find again)

| Address / bytes | What the engine does there | Viewer use | Find again |
|---|---|---|---|
| `0x142318f7d 41 0F B6 40 58`; `0x142318f85 FF C8 83 F8 06 0F 87 3B 0B 00 00`; `0x142318ffe 8B 8C 82 D8 9A 31 02`; `0x142319008 FF E1` | reads Alignment byte `+0x58`, switches tags 1..7 via jump table `0x142319ad8` | parity in `turning.rs::aligned` | byte pattern + table `0x142319ad8` |
| `0x142319ad8` 7 dwords (`0A 90 31 02 … 2F 99 31 02`) | targets tags 1..7 → `0x14231900a/111/18f/1e9/6da/81e/92f` | — | 7 consecutive dwords before `0x142319af4` |
| `0x1423196da`, `0x14231981e`, `0x14231992f` | hour+minute / minute / second clock branches: local time → angle → rotation about +Z | `turning.rs` modes 5/6/7 | calls `_time64`/localtime + constants 30, 6, 0.5, deg2rad |
| `0x1423196de E8 D1 2B C3 02`, `0x1423196ec E8 FF 39 C3 02` (also `0x142319822/830`, `0x142319933/941`) | calls `_time64(&tp)` then `_localtime64_s(&tm,&tp)` | `saved::hands()` PC clock | relative call bytes + `lea rcx,[rsp+60h]` |
| `0x144f4c2b4` (`FF 15 CA F7 3F 00`, IAT `0x14534ba98` → RVA `0x6b9ddee` hint `GetSystemTimeAsFileTime` at `0x146b9ddee`) | MSVC `_time64`: GetSystemTimeAsFileTime → seconds since 1970 UTC (clamp `0x793582AFF`) | none (viewer uses GetLocalTime) | IAT slot/hint string, constants `-116444736000000000`, `0xD6BF94D5E57A42BD` |
| `0x144f4cda8`, thunk `0x144f4d0f0 E9 B3 FC FF FF` | MSVC `_localtime64_s`: time_t → local `struct tm` (sec/min/hour at +0/+4/+8; tz/DST) | none | `0x793582AFF` checks, modulo 60/24 chain |
| `0x14076e070`, `0x14076e2d0` | `cosf`, `sinf` | Rust `sin_cos` | calls in the three branches |
| `0x1463243f0`=30.0, `0x146324298`=6.0, `0x146323af0`=0.5, `0x146323838`=0.0174532924 | angle constants | `Rules::read` reads them from the 117 exe | values via `floats`/`bytes` |
| `0x14a471360`, stub `0x142317f70` (vtable `0x14556d770` slot 29 at `0x14556d858`, ref `0x14a46b3ce`) | runtime ANIMATION_TRANSFORM evaluator: alignment, spring, offset, rotation | `turning.rs` motion math | vtable slot and `b[t3+0x58]` test at `0x14a47140a` |
| `0x14a477830` (`0x14a477ab0` string 0x14543f9b8, `0x14a477abb` → `0x1404fcdb0(arg2,&s_18,arg1+58)`) | reads `<Alignment>` into step/config byte `+0x58` | `cfg.rs`/`turning.rs` reads `<alignment>` | string `0x14543f9b8`, reader `0x14a477830` |
| `0x14543f9b8` `Alignment` | tag string read by `0x14a477830`; no clock/Alignment-5..7 data in 117 | `turning.rs` reads `<alignment>` | string search; shipped cfg census (0 uses of 5/6/7) |

**Shipped files (117):** `data/base/graphics/ui/infolayer3d/infolayer_icon_{marsh,mountain,river}_slot.cfg` and
`.../library/simple_marker_01.cfg` (Alignment 4 only); sun sails `data/dlc03/graphics/library/modular_level_kits/heron/heron_sun_sial_0{1,2,3,4}.cfg`
and `heron_sun_sial_02_blue.cfg`; UI icons `data/ui/2kimages/main/.../icon_clock_*.dds`, `icon_hourglass_0.dds`.

**UNKNOWN / not checked:** caller loop and tick frequency of vtable slot 29 (`0x142317f70`); downstream packing of
`arg2+0xc..0x18` into world/instance matrices; whether the CRT localtime conversion uses the OS Windows timezone (the
code path with `0x144f61d34`/`0x144f61138` is MSVC `_localtime64_s`; `run` cannot emulate the OS call, only read it);
per-file split of the 0/2/3/4 counts (occurrence counts re-read today); the 3 non-ANIMATION_TRANSFORM takers of
`Alignment` (`0x1418fb1e0`, `0x15429f850`, `0x1554288d0`); shader time-of-day (docs only, not re-read).
