# Anno 117 - ray tracing (MT_RAYTRACE and the ray-traced passes of MT_LIGHT)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. MT_RAYTRACE manager and ray-traced passes (job 121, 2026-12-27, installed exe + shipped data)](#1-mt_raytrace-manager-and-ray-traced-passes-job-121-2026-12-27-installed-exe--shipped-data)
  - [1.1 Short answer](#11-short-answer)
  - [1.2 Manager object, constructor and vtables](#12-manager-object-constructor-and-vtables)
  - [1.3 Activation gates: hardware feature, settings level, readiness](#13-activation-gates-hardware-feature-settings-level-readiness)
  - [1.4 Create/refresh of RT resources: `0x1425c8200` (slot +0x18)](#14-createrefresh-of-rt-resources-0x1425c8200-slot-0x18)
  - [1.5 Per-frame flow: `RT Prepare` (`0x1425c97b0`) and cleanup hooks](#15-per-frame-flow-rt-prepare-0x1425c97b0-and-cleanup-hooks)
  - [1.6 Step registration, pass ids and callbacks (installed exe)](#16-step-registration-pass-ids-and-callbacks-installed-exe)
  - [1.7 Acceleration structures: Build TLAS, BLAS and hit feedback](#17-acceleration-structures-build-tlas-blas-and-hit-feedback)
  - [1.8 The MT_LIGHT ray-tracing objects, targets and binds](#18-the-mt_light-ray-tracing-objects-targets-and-binds)
  - [1.9 Shipped ray-tracing shaders](#19-shipped-ray-tracing-shaders)
  - [1.10 How ray-traced results replace SSR / ambient / reflections in lighting](#110-how-ray-traced-results-replace-ssr--ambient--reflections-in-lighting)
  - [1.11 Path tracing (Raytracing level 4): MT_PATHTRACE (brief; different manager)](#111-path-tracing-raytracing-level-4-mt_pathtrace-brief-different-manager)
  - [1.12 Hardware vs software; failure behaviour](#112-hardware-vs-software-failure-behaviour)
  - [1.13 Viewer status and gaps (read-only check)](#113-viewer-status-and-gaps-read-only-check)
  - [1.14 Residual UNKNOWNs and Protected targets (`>= 0x1478ed000`, not inspected)](#114-residual-unknowns-and-protected-targets--0x1478ed000-not-inspected)
  - [1.15 Quick reproduction (tools in this repo)](#115-quick-reproduction-tools-in-this-repo)
<!-- contents: end -->

> **Scope and evidence.** Installed `Anno117.exe` (SHA-256 `4FCB96B3...`, the game's own file) and the
> shipped 117 shaders (`data/shaders/fx/raytrace_*.fx`, `pathtrace.fx`, `data/shaders/include/*raytrace*.fxh`,
> `functions_lighting_base.fxh`, `constants*.fxh`). Every address below is a run-time address of the
> installed exe unless marked *older build*. Code at `>= 0x1478ed000` was **not inspected** (Protected);
> such targets are recorded as UNKNOWN with their address in §1.13. **PROVEN** = read in the exe's
> instruction bytes or in the shipped shader/data text; **INFERRED** = said as such; INFERRED leads from
> older docs were re-checked where the installed exe allowed it. This document adds the ray-tracing half
> to the SSR/MT_LIGHT picture in [ANNO117-RENDER-CORE.md](ANNO117-RENDER-CORE.md) §12; the SSR job
> (120) is not repeated here. The two games never cross: nothing here is an Anno 1800 rule.

## 1. MT_RAYTRACE manager and ray-traced passes (job 121, 2026-12-27, installed exe + shipped data)

### 1.1 Short answer

| question | answer (installed exe) | label |
|---|---|---|
| What is MT_RAYTRACE? | Manager slot **id 7**. Factory `0x1422b5600` case 7 (`0x1422b564e`): `0x1451d90d4(3904, 64)` allocates **0xF40 bytes**, `0x1425c7640` constructs it; the engine stores it at `engine+0x90[7] = engine+0xc8`. Vtable **`0x145595b88`** (29 slots); secondary interface at `+0x20` vtable `0x145595c78` (6 slots). Global **`[0x1472e7270]`** (`mov [0x1472e7270], rsi` at `0x1425c7eb1`, bytes `48 89 35 b8 f3 d1 04`). | **PROVEN** |
| What gates it? | Hardware: device `[0x1472e7210]` vtable slot **+0x108** called with **2** (`0x1425c8228: 48 8b 01 ba 02 00 00 00 ff 90 08 01 00 00 84 c0`; same test in `0x1425d663a` and in the path-tracer factory case 45 at `0x1422b5f5d`). Software: settings byte **`[0x1472e71b0]+0x1f0 != 0`** (`0x1425c8241: 48 8b 05 6a ef d1 04; 80 b8 f0 01 00 00 00`). Pass both → `byte[manager+0x40] = 1` (`0x1425c8253`), otherwise `0` and no buffers are made. | **PROVEN** |
| Is `0x1422b44d0` the DXR test? | **No.** In the installed exe `0x1422b44d0` is a 45-byte getter callback used by `0x1422aee20`: it returns `q[q[[0x1472e72f0]+0x598]+0x18]` when `[[0x1472e72f0]+0x598] != 0` and `byte[settings+0x13c] == 0`, else 0. It is stored in a callback table at `0x1422aef56`. The hardware feature test is the device test above. | **PROVEN** |
| Which render passes belong to it? | Registered in the installed registry `0x1422aca10` via `0x1422b5170`: **Build TLAS** (pass `0x15`, MT 7, thunk `0x1422ae260` → **`0x1425d03b0`**, flags 8) and **Read back Raytrace Hit Feedback** (pass `0x01`, MT 7, thunk `0x1422aedf0` → **`0x1425d4b40`**, flags 72). MT_LIGHT (id 9) carries **Raytrace Reflections** (pass `0x02`, MT 9, thunk `0x1422ae810` → **`0x142520bc0`**, flags 10) and **Raytrace AO/GI** (pass `0x19`, MT 9, thunk `0x1422ae630` → **`0x1425203c0`**, flags 10). MT_PATHTRACE (id 45) carries Path Tracing / Screenshot Accumulation. | **PROVEN** |
| What does MT_RAYTRACE do each frame? | `CRenderEngine` calls **`0x1425c97b0`** once in `ExecuteRenderPasses` (call site `0x1422b93a9`, preceded by `0x1422b93a0: 80 bf be 03 00 00 00 74 05` = `cmp byte [rdi+0x3be],0; je`) with `rcx = [engine+0xc8]`. It logs `RT Prepare` (`0x14559f860`), updates the RT buffers and uploads the 80-byte `RaytraceInfo` block; then the registered steps run. Manager vtable `+0x90` (`0x142525fe0`) is only the shared step walk (all RT step objects have no-op `vtable+0x18`). | **PROVEN** |
| What does Build TLAS do? | Builds/updates BLASes ("Mesh BLASes", "Animate BLASes", "Cloth BLASes", "Terrain BLASes") in `0x1425d06e0`, binds TLAS/instance buffers and dispatches `raytrace_mesh_build.fx` techniques 13/14/15 (`AddHitboxes`, `AddModelInstances`, `AddClothInstances`) plus GPU update helpers in `0x1425cfd10`, then calls render-interface `vtable+0x100` (`vt32`) to build the TLAS from object `+0x48` with scratch `+0x120` and instances `+0xc8` (`0x1425d06bb: ff 90 00 01 00 00`). | **PROVEN** (structure, calls); BLAS HAL internals partial |
| What do the MT_LIGHT ray passes do? | Both are ordinary registered steps whose callback belongs to a large MT_LIGHT step object (`+0x1268`/`+0x12f8` enable bytes, `+0x1278..+0x1388` bound textures/constants). `0x1425203c0` runs `raytrace_gi.fx` (`RTGI_Raytrace` via vtable+0x120 `vt31`, or `RTGI_Inline` compute for RTGI quality 1/2) and optional NRD/ReBLUR denoise via `0x142465080`; `0x142520bc0` runs `Generate Rays` compute then `RT Reflections` (`RTRefl`) or the DLSS-RR path, then NRD when flag `0x20` is set. | **PROVEN** |
| How does the rest of the renderer get the result? | MT_LIGHT per-frame slot `+0x50` **`0x142582f10`** binds `cRTDiffuseTex` (`+0x170`) to `rtObj[(flags&1)*8+0x20]` (`RTDiffuseDenoised` at `+0x28` in the NRD path, `RTDiffuseRaw` at `+0x20` in the RR path), `cRTViewZ` (`+0x178`) to `rtObj+0x30`, and `cReflectMap` (`+0x160`) to SSR's `SSRReflectionHistory` or to RT reflections' `RTReflDenoised`/`RTReflRaw` (`+0x10` if flags bit 5, else `+8`). Shaders add `ENABLE_RAYTRACED_REFLECTIONS`, `ENABLE_RTAO`, `ENABLE_RTGI` from settings `+0x1f3/+0x1f4/+0x1f5` in MT_LIGHT `+0xa8` `0x142583590`. | **PROVEN** |
| What is missing in the viewer? | Everything ray-traced: the viewer is an OpenGL forward rasteriser with its own GLSL and no DXR/Ray Tracing, no TLAS/BLAS, no `cRTDiffuseTex`/RT reflection pass and no path tracer. Its Graphics menu answers the Raytracing row with "This program has no ray tracing." (`rust/app/src/desk/graphics.rs:80`). It only has the non-RT substitutes (SSR mirror for water/walls from job 120, environment cubes, probe volume, SSAO, contact shadows). | **PROVEN** |

### 1.2 Manager object, constructor and vtables

`MT_RAYTRACE` is a common manager (`0x1422b5600` case `7`, `0x1422b564e`):
`0x1422b5658: e8 77 3a f2 02` = `call 0x1451d90d4` with `ecx=0xF40, edx=0x40`, then
`0x1422b5669: e8 d2 1f 31 00` = `call 0x1425c7640`; `0x1422b5671` returns the object.
`0x1425c7eb1` stores it into the global **`0x1472e7270`**; the destructor `0x1425c7f30` clears that
global (`0x1425c7f54`). The engine's own copy is `engine+0x90[7] = engine+0xc8` (the 49 manager slots
start at `engine+0x90`; see `ANNO117-ENGINE-MAP.md`).

**Constructor `0x1425c7640` (2,193 bytes)** — fields of the 0xF40 object (**PROVEN**, offsets written
directly by the ctor; only the meaningful ones are listed, the rest are zeroed containers/pointers):

| offset | initial value / meaning (writer/consumer) |
|---|---|
| `+0x00` | vtable `0x145595b88` |
| `+0x08..+0x18` | vector of step objects (`begin, end, cap[8]`, used by manager `+0xc0/+0xc8/+0x90`), initially empty |
| `+0x20` | secondary vtable `0x145595c78` (mesh-build/listener interface) |
| `+0x108` | byte **1** (`0x1425c76cb`); TLAS-recreate/first-frame flag: `0x1425c97b0` calls `0x1425cf5a0` and clears it when set |
| `+0x40` | byte, **RT ready** (0 in ctor; 1 set at `0x1425c8253` when feature 2 + settings `+0x1f0`) |
| `+0x48` | TLAS acceleration-structure build object (made in `0x1425cf5a0`) |
| `+0x50` | TLAS wrapper made by `0x142578c50` (from buffer `+0x58`), bound as `cTLAS` index 0 |
| `+0x58` | `TLAS` buffer (made in `0x1425cf5a0`, `0x1425d4920(..., +0x58, v2, 512, "TLAS", 4, 4)`) |
| `+0x60..+0x98` | DXR build/prebuild description struct used in `0x1425c8696..0x1425c875e`: qword `+0x60=0`, `+0x68=0`, dword `+0x70 = 4/8`, qword `+0x78=1`, `+0x80=0`, `+0x88=1`, `+0x90=0`, filled via `0x14499b8b0` (readable helper) or a reference-counted clone via `0x14498b3b0` |
| `+0xc8` | `TLASInstances` buffer (8512-byte record helper / 64-byte stride flag 7) |
| `+0xd0` | dword `0x4000` |
| `+0x120` | `RTScratch` buffer (recreated in `0x1425cf5a0` with size `i[q[+0x68]+0x10]` or `(i[+0x98]+0xff)&~0xff`) |
| `+0x128` | `RTTempVert` buffer (8512, flag 8) |
| `+0x130..+0x1f0` | many vectors/pools of RT records (model/cloth/geometry/terrain/inland-water/decal/triangle lists; e.g. `+0x130/+0x138` 48-byte hit/update records, `+0x1e0/+0x1e8` 16-byte records, `+0x1f8/+0x238` hash maps/tables) |
| `+0x1a8` | `RTModelInstances` buffer (64-byte stride, flag 2) |
| `+0x2c8` | intrusive hash table / pool for acceleration structures (`+0x2d8, +0x2f0=7, +0x2f8=8`, `+0x2c0=0x1f`) |
| `+0x308` | `RTTmpUpdate` buffer (320 bytes/record helper, flag 8) |
| `+0x310` | `RTHitFeedback` buffer (4 bytes per model instance, flag 0) |
| `+0x318` | `RTHitboxes` buffer (4 bytes / grid cell, flag 4) |
| `+0x320` | `RTOutBLASCommand` resource (8192 bytes, format word `0x141`, created via device vt+0xF0 at `0x1425c85d1`) |
| `+0x328` | helper made by `0x1423a2030` (readback/state object) in `0x1425c999a` |
| `+0x338..+0x350` | bit-grid object (`0x142243c80`, width/height, `+0x350` pointer) for hitboxes |
| `+0x358..+0x370` | free-list/queue of acceleration-structure wrapper records (`0x142336d60` dtor) |
| `+0x378` | event/listener list (`+0x3a0` second list, `+0x3c8` map, `+0x460` vector) |
| `+0x478` | Fusion committed-resource wrapper (created at `0x1425c89cf..0x1425c8a93`; descriptor: `80000` bytes, `0x10001`, `1,1,4`, flag bit in `+0x1c8`) |
| `+0x488` | vector of pending mesh-BLAS build records (walked by `0x1425d06e0`, 0x70-byte stride) |
| `+0x4d0/+0x4d8` | vector of pending geometry records (32-byte stride, `RTGeomInis` source) |
| `+0x528` | `RTGeomInis` buffer (272-byte stride, flag 2) |
| `+0xb68` | `Raytracing Decal Matrices` source vector (64-byte records) |
| `+0xb98` | `Raytracing Decal Matrices` GPU buffer (`0x1424703d0`, 64-byte stride) |
| `+0xba0` | terrain instance vector (32-byte records) and `+0xbb8` GPU buffer `Raytracing Terrain Instance Data` (32-byte stride) |
| `+0xbd0` | inland-water instance vector (80-byte records) and `+0xc18` GPU buffer `Raytracing Inland Water Instance Data` (80-byte stride) |
| `+0xc20` | `CEffectFile*` for `data/shaders/fx/raytrace_mesh_build.fx` (loaded in `0x1425c8951`) |
| `+0xc30..+0xc50` | mesh-build effect bindings found by the listener `0x1425cea00` (`byte +0xc30` all-found flag; `+0xc38` 4-byte key `cbTe`; `+0xc40 cOutVertices`; `+0xc48 cSrcVertices`; `+0xc50 cOutIndices`; offsets `+0xc58..+0xc80` other bindings) |
| `+0xc98` | `RTBuildOps` resource (device vt+0xF0, size **`0x2c000` = 1024 × 176 bytes** = 1024 `RTMeshBuildOp` records, desc word `0x42` at +0x58 and type byte `0x1a` at +0x5b, name `0x14559f8a0`) |
| `+0xce0` | resource-list object (`0x14acbdf10`; used as first arg of `0x1425d4920` for `RTScratch`/`RTTempVert`) |
| `+0xce8` | second list object (holds the per-frame `cRTBuffers[]` list bound at indices 12+) |
| `+0xcf0` | `Info` buffer (`0x145589f90`; constant name `RaytraceInfo` at `0x145589f88`, descriptor `0x50`×`0x50`, created `0x1425c87e0`) = the 80-byte `RaytraceInfo` structured buffer |
| `+0xe00/+0xe10` | hash map of acceleration slots (`+0xe28=7,+0xe30=8`, init `0x144f1cbf0(48)`) |
| `+0xe38` | dword from `0x1425d45d0`/`0x14aef45d0` (protected target inside) |
| `+0xe40` | object made by `0x14aee0b60`/`0x1425cf520` (protected target) |
| `+0xe48` | object from `0x14aef4910` (box-BLAS holder; `0x1425d03b0` reads `q[q[q[+0xe48]+0x48]+0x20]` as `BoxBLASAddress`) |
| `+0xe50` | dword `2` |
| `+0xe54` | dword `122` (flags; bit 2 set by `0x1425d6610` when `[ctx+0x81]&2`; `0x1425d4b40` tests `&4`, `0x1425c97b0` tests `&5` for the `IsAnyInstance` gate) |
| `+0xe58` | qword `16` |
| `+0xe5c` | dword `0` in ctor (upper half of the qword `+0xe58 = 16`); `0x1425d6610` writes `2` when RT level ≤2, leaves it untouched otherwise |
| `+0xe60` | float `0.2` |
| `+0xe64 / +0xe68` | ctor `1 / 0x06400000`; `0x1425d6610`: level ≤2 → `1 / 0x06400000`, level ≥3 → `2 / 0x10000000` |
| `+0xe6c / +0xe70` | float `80.0 / 10.0` |
| `+0xe74` | dword `0x00010101` |
| `+0xe78..+0xe84` | bytes derived by `0x1425d6610`: `+0xe7f=[settings+0x1f1]`, `+0xe80=[+0x1f2]`, `+0xe82=+0xe78=+0xe84=+0xe83=(level>=3)`, `+0xe7d=+0xe7e=(level>=4)`; if `[0x14746f0c8]+0x81 & 2`: `+0xe54|=4`, `+0xe77=1`, `+0xe80=1` |
| `+0xe88` | qword `0x01000000` |
| `+0xe90..+0xeac` | eight thresholds: `1500, 200, 200, 20, 500, 100, 4000, 2000` (copied into `RaytraceInfo.Threshold*` in `0x1425c97b0`, see §1.5) |
| `+0xeb0..+0xf08` | counters/parameters (zeroed; `+0xec8/+0xee8` 16-byte pairs, `+0xf08` dword 0) |

**Vtable `0x145595b88` (29 slots)** — dumped with `anno_research 117 slots 0x145595b88 60`:

| slot | addr | role |
|---:|---|---|
| 0 | `0x1425c7ee0` | deleting destructor (`0x1425c7f30` + free) |
| 1, 2 | `0x1403f6450`, `0x1403d4d70` | base helpers (not decoded here) |
| 3 (+0x18) | `0x1425c8200` | **create/refresh RT resources** (gated; §1.4) |
| 4 (+0x20) | `0x1425c8dd0` | device/tree release-reset hook (1965 B walk; called from `0x1425caa70` and protected `0x14aed1080`) |
| 5 | `0x140394bf0` | `ret` |
| 6 (+0x30) | `0x1425c8d70` | **readiness test**: returns 0 iff feature 2 && `settings+0x1f0` && (`effect +0xc20 == 0` or `byte[effect+0xc20+0x155] == 0`), else 1 (§1.3) |
| 7-9 | `0x140394bf0` | `ret` |
| 10 (+0x50) | `0x1425c96d0` | deferred release queue drain (uses `ctx+0x338` frame counter, ring `+0x380..+0x398`) |
| 11-14 | `0x140394bf0` | `ret` |
| 15 (+0x78) | `0x1425c9580` | **per-frame release/rotation** (main view & ready): `0x14246ab10` waits for last use, rotates `+0x160/+0x178` and `+0x290/+0x2a8` vectors, calls `0x1425d5230`, `0x1425d5f60`, `0x1425d56c0` |
| 16,17 | `0x140394bf0`, `0x140394c00` | no-op / return-0 |
| 18 (+0x90) | `0x142525fe0` | shared **step walk** (`this+8..+0x10`, calls `vtable+0x18`; no-op for RT steps) |
| 19 (+0x98) | `0x142392570` | generic vector release (destroys step contexts) |
| 20 (+0xa0) | `0x1425ca8f0` | **reset**: releases steps/queues, clears perceptron lists, calls `0x154840550` (protected target) on `+0x60`, sets bit 0 of flags from `byte[+0xe89]` |
| 21 | `0x140394c00` | return-0 |
| 22 (+0xb0) | `0x1425cadc0` → **`0x14aed1080`** | protected thunk (UNKNOWN; calls plain `0x1425caa70`, which destroys/resets and re-runs ctor + `0x1425c8200`) |
| 23 | `0x140394bf0` | `ret` |
| 24 (+0xc0) | `0x14258a5b0` | generic **add step**: calls `vtable+0xd8` (`0x1425d61f0`) and appends to `this+8` vector |
| 25 (+0xc8) | `0x14258a610` | generic **remove step** (calls `vtable+0xe0` = `0x14252d480` delete helper) |
| 26 | `0x140394bf0` | `ret` |
| 27 (+0xd8) | `0x1425d61f0` | **make step object**: alloc 104 B (`0x68`), vtable `0x145595cb0`, all fields zeroed (§1.6) |
| 28 (+0xe0) | `0x14252d480` | generic release+delete helper |

**Secondary vtable `0x145595c78`** (6 slots): 0 `0x1426baaf4` (destructor thunk), 1
`0x1425ce930 -> 0x14aedf050` (protected, UNKNOWN), 2 **`0x1425cea00`** (mesh-build effect
listener: looks up `cOutVertices`, `cOutIndices`, `cSrcVertices`, `cbTerrainBuild`, `cbBuildOpID`
etc.; see §1.7), 3/4 `0x140394bf0`, 5 `0x140394c00`.

**Step object `0x1425d61f0`** (0x68 bytes): vtable `0x145595cb0` (slots: 0 dtor `0x1425a2410`,
1..5 `0x140394bf0`), fields `+0x08..+0x60` zeroed. It is the small per-registration data holder
for MT_RAYTRACE's two registered steps (Build TLAS / Read back feedback). Its `vtable+0x18` is a no-op,
so MT_RAYTRACE's PRERENDER walk does no GPU work — the work is in `0x1425c97b0` and the pass callbacks.

### 1.3 Activation gates: hardware feature, settings level, readiness

**Hardware feature test (PROVEN).** Device/interface global `[0x1472e7210]`, vtable slot `+0x108`
(index 33), called with `edx = 2`:
- `0x1425c8229: 48 8b 01 | ba 02 00 00 00 | ff 90 08 01 00 00 | 84 c0 | 0f 84 b4 0a 00 00`
  (`mov rax,[rcx]; mov edx,2; call qword [rax+0x108]; test al,al; je` to failure at `0x1425c8cf3`).
- Same call at `0x1425d663a` (inside `0x1425d6610`) and at factory case 45 for MT_PATHTRACE
  (`0x1422b5f4e..0x1422b5f5d`: `48 8b 0d bb 12 03 05 48 8b 01 ba 02 00 00 00 ff 90 08 01 00 00 84 c0 0f 84 ...`).
The docs call this "device answers yes to feature 2" (`data-loading-speed.md` line 418); on a
machine where it returns 0 the RT manager clears `+0x40 = 0` (`0x1425c8cf3: c6 46 40 00`) and every
RT pass callback returns at once (`if byte[[0x1472e7270]+0x40] == 0 return`). The path-tracer object
is not created either (slot 45 null and `[0x1472e7280]` stays 0), so the two MT_PATHTRACE registrations
are skipped (`0x1422ad682`, `0x1422ae205`).

**Correction on `0x1422b44d0`.** `0x1422b44d0..0x1422b44fc` (45 bytes) begins
`48 8b 05 d9 2c 03 05 0f b6 88 3c 01 00 00` (`mov rax,[0x1472e72f0]; movzx ecx,byte [rax+0x13c]`),
loads `[0x1472e72f0]+0x598`, tests the byte and returns `q[q[+0x598]+0x18]` or 0. It is one of the
feature/getter callbacks placed into the renderer table at `0x1422aee20` (pointer stored at
`0x1422aef56`, near `0x1422b4420/4440/4460/4480/44a0/4500/4540` which return other `+0x560/+0x578/
+0x588/+0x598/+0x598[+0x10]/+0x598[+0x16 or +0x20]/+0xc10` pointers). It is **not** a DXR capability
query; `0x1425d03b0` and `0x1425203c0` use the same `[renderer+0x598]` bundle for G-buffer/scene
views.

**Settings: Raytracing level `[0x1472e71b0]+0x7c` (0..4) → derived bytes (`0x1422aa410`, PROVEN).**
`0x1422aa40..` reads `mov ecx,[rbx+7Ch]` at `0x1422aa5d2`; `rbx = [0x1472e71b0]`. The branch chain
starts at `0x1422aa5e4` (`85 c9; je 6a3; 83 e9 01; je 679; 83 e9 01; je 64f; 83 e9 01; je 623;
cmp ecx,1; jne 6a3`) and writes:

| level | `+0x1f0` | `+0x1f1` | `+0x1f2` | `+0x1f3` ref | `+0x1f4` RTAO | `+0x1f5` RTGI | `+0x1f8` RTGI_QUALITY | writes at |
|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 0 | 0 | 0 | 0 | 0 | 0 | 0 | *unchanged* (`+0x1f8` not written) | `0x1422aa6a3: 32 c0 89 b3 f0 01 00 00 ... 66 89 b3 f4 01 00 00` |
| 1 | 1 | 0 | 0 | 0 | 0 | 1 | 1 | `0x1422aa679..0x1422aa6a1`, `0x1422aa6b0` |
| 2 | 1 | 0 | 0 | 0 | 0 | 1 | 2 | `0x1422aa64f..0x1422aa677`, `0x1422aa6b0` |
| 3 | 1 | 1 | 1 | 1 | 0 | 1 | 3 | `0x1422aa623: c7 83 f0 01 00 00 01 01 01 01; 66 c7 83 f4 01 00 00 00 01; c7 83 f8 01 00 00 03 00 00 00` |
| 4 | 1 | 1 | 1 | 0 | 0 | 0 | 0 | `0x1422aa608: c7 83 f0 01 00 00 01 01 01 00; 89 b3 f8 01 00 00`, then `0x1422aa6ad..6b0` writes word `+0x1f4 = 0` (clears both `+0x1f4/+0x1f5`) |

So `+0x1f0` is the master RT byte; `+0x1f1/+0x1f2` are 1 at levels 3 and 4; `+0x1f3` is 1 only at
level 3 (traced reflections), `+0x1f4` is **0 at every level** (RTAO never selected by a shipped preset),
`+0x1f5` is 1 at levels 1–3 (RTGI) and `+0x1f8` is the `RTGI_QUALITY` value 1/2/3 (0 at level 4).
Change detection at `0x1422aa6ba..0x1422aa704` sets bit `0x2000` of `[settings+0x250]` when any of
`+0x1f0..+0x1f8` changed. Water reflections: at `0x1422aa7b6` (`40 38 b3 f3 01 00 00 74 09`,
`cmp byte [rbx+0x1f3],sil; je`) `+0x1f3 != 0` clears the word at `settings+0x15c`
(`0x1422aa7bf: 66 89 b3 5c 01 00 00`), i.e. both planar-water-reflection enable bytes `+0x15c/+0x15d`.
The overlap clears (`+0x1ec`/`+0x1ee` when `+0x1f0`, and `+0x1fc` SSR when `+0x1f3`) are in the
Lighting applier (`ANNO117-ENGINE-SETTINGS.md` Raytracing table; the installed writer target is
protected — see §1.13). Reader list of `[settings+0x7c]` (installed, `ANNO117-ENGINE-SETTINGS.md`):
`0x142408960`, `0x14240cf50`, `0x1425840d0`, `0x1425aaa80` (path trace on/off), `0x1425d6610`.

**Manager-derived bytes in `0x1425d6610` (PROVEN).** Called from `0x1425c825a` and from the protected
reset path (`0x14aed10e1`/`0x14aed1100` in `0x14aed1080`); requires feature 2 and
`settings+0x1f0 != 0` first. Then copies `[settings+0x1f1] -> +0xe7f`,
`[+0x1f2] -> +0xe80`; sets `+0xe82=+0xe78=+0xe84=+0xe83 = (level>=3)`, `+0xe7d=+0xe7e=(level>=4)`;
selects `+0xe5c=2 / +0xe64=1 / +0xe68=0x06400000` if level ≤2 else `+0xe64=2 / +0xe68=0x10000000`;
and if `byte[[0x14746f0c8]+0x81] & 2` sets `flags +0xe54 |= 4`, `+0xe77=1`, `+0xe80=1`.
(Most of these bytes are not yet tied to a named consumer; see §1.13.)

**Readiness hook `0x1425c8d70` (slot +0x30, PROVEN).** `0x1425c8d88: ff 90 08 01 00 00; 84 c0;
74 2d` → returns **1** when feature 2 is false or `settings+0x1f0 == 0`; otherwise returns **0** if
`effect +0xc20 == 0` or `byte[effect+0xc20+0x155] == 0`, else **1**. (`+0x155` is the effect's loaded/
ready byte used throughout; see `data-loading-speed.md`.) It is the engine's "this manager is ready
or does not need to be" answer during the essential-loading test (`engine+0x3be`).

### 1.4 Create/refresh of RT resources: `0x1425c8200` (slot +0x18)

Called by the protected reset thunk path `0x14aed1080 -> 0x1425caa70` at `0x1425cad3a`; starts at
`0x1425c8231` with the feature-2 + settings-`+0x1f0` gate. On failure it writes
`byte[this+0x40] = 0` (`0x1425c8cf3`) and returns 1. On success (**PROVEN** step order):

1. `byte[this+0x40] = 1` (`0x1425c8253`), call `0x1425d6610(this)` (settings-derived bytes, §1.3).
2. Two descriptor/resource-list objects: `0x144f1cbf0(200)` + `0x14acbdf10` → `+0xce0` and `+0xce8`
   (`0x1425c8264..0x1425c829c`).
3. `0x1425d4920(q[+0xce0], this+0x120, 0x800000, 4096, "RTScratch", 4, 0)` (`0x1425c8440`) and
   `0x1425d4920(q[+0xce0], this+0x128, 0x800000, 8512, "RTTempVert", 4, 8)` (`0x1425c846e`).
   `0x1425d4920` (537 bytes) takes `(owner_list, &slot, desired_bytes, record_size, name, mask, flags)`;
   capacity = `max(desired_bytes, record_size*128)`, grows ×2 when `flags&8` or too small; creates via
   device `[0x1472e71f8]` vtable `+0xf0` with a descriptor carrying `0x1e1e1a00`/stride/format fields.
4. `RTBuildOps` resource: descriptor `{size=0x2c000 at +0x50, +0x54=0, word 0x42 at +0x58, byte 0x1a
   at +0x5b}` through device `[0x1472e71f8]` vtable `+0xf0` (`0x1425c8485..0x1425c84e1`), name
   `"RTBuildOps"` at `0x14559f8a0` → `+0xc98`; clears bit 1 of `[res+0x48]`.
5. `RTOutBLASCommand` resource: size `0x2000`, word `0x141` at +0x58, byte `0x1a` at +0x5b
   (`0x1425c8541..0x1425c85d1`), name `0x14559f8b0` → `+0x320`; clears bit 1 of `[res+0x48]`.
6. `dword[+0xd0] = 0x4000` (`0x1425c8635`). Builds the 0x38-byte DXR build-info struct at `+0x60`
   (`0x1425c863f..0x1425c875e`): first member `+0x70 = 4` if `byte[+0xe76] != 0` else `8`
   (`0x1425c8655: cmovne ecx,r13d`); the rest as in §1.2. If `[0x14746f2d0]+0x170` (D3D device wrapper)
   is usable it calls `0x14499b8b0(this+0x60, 8, &s_188, ...)` (`0x1425c86e8`), otherwise allocates a
   0x248-byte reference-counted clone via `0x14498b3b0` (`0x1425c86ef..0x1425c875e`).
7. Calls `0x1405136b0(this+0x4d0, dword[this+0x9d8])` (`0x1425c876f`; geometry list reserve).
8. Creates `Info` buffer (`RaytraceInfo`, 80 bytes, name constant `0x145589f88`/`0x145589f90`):
   descriptor `w=80,h=80`, device vt+0xF0 (`0x1425c878f..0x1425c87e0`) → `+0xcf0`.
9. Builds the define list for `raytrace_mesh_build.fx`: name `"HITBOX_CELL_SIZE"` (18? string
   `0x14559f8c8`, length 0x10 used) and value formatted `"%i"` with `r8d=16` (`0x1425c885b..0x1425c887c`,
   literal format at `0x1454b5de0` is `"%i"`) → pair in `+0x20..` define vector (`0x140400940`), destroys
   the temporary strings (`0x1425c88bd`). Then loads the effect path `data/shaders/fx/raytrace_mesh_build.fx`
   (`0x1425c8901`, literal at `0x14559f8e0`, len 0x26) through `CShaderManager::LoadEffectFile
   0x1425deb40` (`0x1425c8951: e8 ea 61 01 00`) with out pointer `this+0xc20`, defines `&+0x20`,
   listener `this+0x20`.
10. `0x1425d4920(this, +0x308, 0x800000, 320, "RTTmpUpdate", 4, 8)` (`0x1425c89c5`).
11. Allocates a 16-byte helper and creates a Fusion committed resource (80000 bytes; desc fields
    `0x13880`, `1`, `0x10001`, `1`, `1`, `4`) via `[0x14746f2d0]+0x170` vtable `+0xD0` / `+0xD8`
    (`0x1425c89cf..0x1425c8a93`), error check via `q[0x1472f2ce0]` with Fusion assert string
    `0x145872da0`; stores wrapper → `+0x478`, sets dwords `+0x458=-1`, `+0x438=-1`.
12. `0x1425d5d50(this)` → protected `0x14aef4910` (writes `+0xe48`).
13. Adds an empty 0x40-byte record to vector `+0xb68` (`0x1425c8ab6..0x1425c8ad9`);
    `0x1425d45d0(this)` → protected `0x14aef45d0` → dword `+0xe38`; `0x1425d4640(this, dword[+0xe38],
    &s_100)` (builds TLAS/AS record with 8-float blocks from `0x146c657c0`/`0x146c657e0` and
    `s_100 = q[[+0xe40]+0x48]`).
14. `0x1425d50..`/`0x14aee0b60`: `0x1425cf520`/protected `0x14aee0b60(this)` → `+0xe40`; then
    `0x142466270(obj, &s_b8, 4, &s_1b8, 6, 2, 0, "Ocean"@0x145588e20, len 5)` creates the box/sky
    acceleration helper (`0x1425c8b8a..0x1425c8bec`).
15. Finally `0x1425d4640(this, dword[+0xe38], &s_100)` (`0x1425c8ce2`) and deletes the temp vector
    (`0x1425c8cec`).

On the gate-failure branch (`0x1425c8cf3`) it sets `byte[this+0x40] = 0`; allocation-failure exits
(`0x1425c8d14`, `0x1425c8d29`, `0x1425c8d3e`, `0x1425c8d53`) call `0x144f3b534` (failure/throw
helper). Note the function does *not* allocate `RTModelInstances`/`RTClothInstances`/`RTGeomInis`/
`RTHitFeedback`/`RTHitboxes` data unless the corresponding lists exist; those are (re)allocated in
`0x1425c97b0` (next section).

### 1.5 Per-frame flow: `RT Prepare` (`0x1425c97b0`) and cleanup hooks

**Engine call (PROVEN).** Inside `CRenderEngine::ExecuteRenderPasses` at `0x1422b9220`, after the
49-manager PRERENDER loop and before `EXECUTE_RENDER_PASSES`, the engine does:
`0x1422b93a0: 80 bf be 03 00 00 00 74 05` (`cmp byte [rdi+0x3be],0; je +5`),
`0x1422b93a9: e8 02 04 31 00` (`call 0x1425c97b0`), with `rcx = [rdi+0xc8] = MT_RAYTRACE manager`.
So `+0x3be` (all managers ready) is a precondition.

**`0x1425c97b0` "RT Prepare" (4,411 bytes, valid once per frame, PROVEN):**

1. `if byte[this+0x40] == 0 return` (`0x1425c97dd`); `if byte[[0x14746f0c8]+0x3c0] == 0 return`
   (`0x1425c97f1`; main view only); starts GPU marker **`RT Prepare`** (`0x14559f860`,
   `0x1422aa8e0` at `0x1425c9802`).
2. Update list: if `byte[this+0xe8a] != 0` or `byte[this+0xe8d] != 0` (`0x1425c980f..18`), the
   vector at `+0x4b8` is emptied (`+0x4c0 = +0x4b8`); if both bytes are 0 it is kept. The
   `+0x4b8/+0x4c0/+0x4c8` triple is then moved to locals and zeroed (`0x1425c9849..0x1425c9863`).
3. Walks the moved update list (max 128 entries, only while dword `+0xebc < 0x400000`):
   each entry is a 48-byte record; reads camera/render-object `[obj+0x5c]` (24-bit index into
   `i[this+0x130] + idx*48 + 0x18`, masked `& 0x3f`) and `[obj+0x54] & 7` and calls
   `0x1424b9630(obj, ..., ...)` (`0x1425c98fa`; large RT culling/record function, 1,322 insns, not decoded
   line by line here) — the rest of the list is kept (up to 64 112-byte records in `+0x488`).
4. Returns the unused tail to `+0x4b8` (`0x140510e50`).
5. Builds/updates the per-frame GPU buffers using `0x1425d4920` (`0x1425c9a34..`):
   - `RTHitFeedback` at `+0x310`: `(i[+0x138]-i[+0x130])/48 * 4` bytes, record size 320, flag 0.
   - `RTModelInstances` at `+0x1a8`: `(i[+0x138]-i[+0x130])/48 * 64` bytes, record 272, flag 2.
   - `RTClothInstances` at `+0x300`: `(i[+0x1e8]-i[+0x1e0])>>4 * 3 * 32` bytes, record 272, flag 2.
   - `RTGeomInis` at `+0x528`: `(i[+0x4d8]-i[+0x4d0]) & ~31` bytes, record 272, flag 2.
   - `Raytracing Terrain Instance Data` at `+0xbb8`: size `(i[+0xba8]-i[+0xba0]) & ~31`, stride 32,
     call `0x1424703d0(t7, +0xbb8, 32, &data, 8, "Raytracing Terrain Instance Data"@0x14559f988, 26,
     0x1f, 1024, 0)` (`0x1425c9ba1`).
   - `Raytracing Inland Water Instance Data` at `+0xc18`: `(count)/80 * 5 * 16` bytes, stride 80
     (`0x1425c9bad..0x1425c9c21`).
   - `Raytracing Decal Matrices` at `+0xb98`: `(i[+0xb70]-i[+0xb68]) & ~63`, stride 64
     (`0x1425c9c2d..0x1425c9c85`).
   - `RTHitboxes` at `+0x318`: if `byte[+0x108]` was set, calls `0x1425cf5a0(this)` and clears `+0x108`
     (`0x1425c9c91..0x1425c9ca2`); then reads terrain size `w[q[[0x1472e7260]+0x20]+0x60 + 0x164/0x166]`
     (default 1×1), computes `ceil(w/16) * ceil(h/16) * 3 * 4` bytes (`t9=(w+0xf)>>4`,
     `t10=(h+0xf)>>4`) and calls `0x1425d4920(..., +0x318, t9*t10*3*4, 320, "RTHitboxes", 4, 4)`.
     If the new buffer exists it binds it via render-interface `vt21`; else if dimensions changed
     allocates a CPU grid `0x142243c80(this+0x338, t10, t9, 1)` and zeroes `+0x350`.
6. **Descriptor-set binding (PROVEN index order).** Creates/fetches the RT descriptor table
   `r3 = 0x142373000(q[0x14746f2a0]+0x310, ...)` and, when each source object is present with
   `i[obj+0x10] != -1`, calls `0x1423cddc0(q[r3+0x10], q[q[0x14746f2d0]+0x170], index, &obj, 1, 0)`
   (`0x1425c9e66..0x1425ca304`):
   - index **0** ← `this+0x50` (TLAS wrapper, `cTLAS`)
   - index **1** ← `this+0x1a8` (`RTModelInstances`)
   - index **2** ← `this+0x528` (`RTGeomInis`)
   - index **3** ← `this+0x300` (`RTClothInstances`)
   - index **4** ← `this+0xbb8` (terrain instances)
   - index **5** ← `this+0xc18` (inland water instances)
   - index **6, 7, 8** ← three terrain texture arrays from objects at `CTerrainManager`
     (`[0x1472e7248]`) `+0xc0`, `+0xd0`, `+0xd8` (each object's `+0x140` view; default view
     `0x1423a5910([device+0x2b0], 255, 255)` when absent; `cRTTerrainBakedDiffuse/Normal/Spec`)
   - index **9** ← `this+0xcf0` (`Info`/`RaytraceInfo`)
   - index **10** ← `this+0x310` (`RTHitFeedback`)
   - index **11** ← `this+0x318` (`RTHitboxes`)
   - index **12, 13, …** ← one per entry of `+0xce8` list via `t7.vt53(t7, resource, 8, 0)`
     (`0x1425ca330..0x1425ca3cb`): the `cRTBuffers[]` indexing for external vertex/index buffers.
   It also calls `vt53` for `+0xcf0`, `+0x1a8`, `+0x318`, `+0x310` at `0x1425ca851..0x1425ca8c1`.
7. **Uploads `RaytraceInfo` (80 bytes, PROVEN layout match to `shared_raytrace.fxh:298-320`).**
   Stack block `s_a8..` is filled at `0x1425ca749..0x1425ca82a` and passed as
   `t7.vt39(t7, q[this+0xcf0], 0, &s_a8, 80, 1, 4, 0x1f)` (`0x1425ca851`):
   - `+0x00` `BufferOffsetIndices`, `+0x04` `BufferOffsetVertices`, `+0x08`
     `BufferOffsetClothIndices`, `+0x0c` `BufferOffsetClothVertices` — computed from the four loop
     passes over the RT buffer lists at `0x1425ca3d5`, `0x1425ca4a7`, `0x1425ca587`, `0x1425ca667`
     (`home_18`, `home_20`, `s_b8`, `v51`; each list entry increments at `0x1425ca330..` by 1; the
     counts are also stored in `s_a8/s_a4/s_a0/s_9c`).
   - `+0x10` `_Pad0` = 0; `+0x14` `Flags` = `i[this+0xe54]`;
   - `+0x18` `NumModelInstances` = `(this+0x138 - this+0x130)/48`;
   - `+0x1c` `NumClothInstances` = `(this+0x1e8 - this+0x1e0)>>4`;
   - `+0x20` `BoxBLASAddress` = `q[q[q[this+0xe48]+0x48]+0x20]`;
   - `+0x28..+0x44` eight thresholds from `this+0xe90, +0xe94, +0xe98, +0xe9c, +0xea0, +0xea4, +0xea8,
     +0xeac` (ctor values 1500/200/200/20/500/100/4000/2000);
   - `+0x48..+0x4f` `uint2 _Pad1` = 0.
8. `return`.

**Manager per-frame slot `+0x78` `0x1425c9580` (331 bytes, PROVEN).** Runs only when
`byte[[0x14746f0c8]+0x3c0]` (main view) and `byte[this+0x40]` (ready). Calls `0x14246ab10` on the two
RT resource-list objects `+0xce8` and `+0xce0` (waits until last GPU use), clears `+0xeb0/+0xeb8`,
calls `0x1425d5230(this)` (rotates/retires compacted BLAS buffers), rotates the two vectors
`+0x160..+0x188` and `+0x290..+0x2b8` with `0x1484c5be0` (capacity/views), then calls
`0x1425d5f60(this)` (releases compacted BLAS records older than 500 frames: `i[v6+8]+0x1f4 <
frame_counter` at `0x1425d5fe9`, or over byte budget `+0x418 > +0xe68`; calls `0x1425cafb0` per
released item) and `0x1425d56c0(this)` (updates counts/indices `+0x114..+0x118`, `+0x328/+0x330`,
`+0xec0/+0xec4/+0xec8/+0xee8/+0xf08`; numbers 0.6 at `0x146323?`; reads `[0x1472e71d0]`,
`[0x14746f0c8]`, `[0x14746f2d0]`).

**Deferred release queue slot `+0x50` `0x1425c96d0` (PROVEN).** Main view + ready; pops entries from
the ring `+0x380` (mask `+0x390`, end `+0x388`, count `+0x398`) whose scheduled frame
`i[entry+8]+2 <= ctx+0x338`; calls entry vtable `+0x8`/`+0x4`; if the queue is empty reports
`0x1405a01f0` (fatal).

**Reset slot `+0xa0` `0x1425ca8f0`** destroys the step vector (`vtable+0x28`), collapses `+0xba0` and
`+0xf0` lists, calls protected `0x154840550(this+0x60, ...)`, clears `+0xca0`, walks the list at
`+0x200` clearing `byte[+0x1e0+idx*16+8]`, clears `+0x1f8`, and sets/clears bit 0 of `+0xe54` from
`byte[+0xe89]`.

**Scheduled 2-frame release (documented in `data-loading-speed.md` line 336).** The RT data buffers are
freed only two frames after last use: observed at `0x1425c85ff` in older notes; in the installed exe
the same logic is the `0x14246ab10` wait + `+0x1f4` 500-frame BLAS compaction pruning in
`0x1425c9580`/`0x1425d5f60`.

### 1.6 Step registration, pass ids and callbacks (installed exe)

**Where the 162 bindings moved.** The older `ANNO117-RENDER-CORE.md` §1.2 cites registration
`0x1422a9fa0` calling `FUN_1422b2700`. In the installed exe `0x1422a9fa0` and `0x1422b2700` are no
longer function starts (`0x1422a9fa0` lies inside `0x1422a9f20`, the Shadow applier; `0x1422b2700`
lies inside `0x1422aee20`, the renderer-create resource builder). The installed step-registration
function is **`0x1422aca10`** (6,206 bytes, called from `CRenderEngine::Create` `0x1422b6310` at
`0x1422b6d81`), which makes **162 calls to `0x1422b5170(engine, passId, mtSlot, thunk, name, flags)`**.
Its record shape (checked in `0x1422b5170` bytes at `0x1422b5170..0x1422b52d8`):

1. `mov rax,[rcx+0x260]; sub rax,[rcx+0x258]; sar rax,3` = pass count; `dl` = pass id, `r8b` = MT slot.
2. Per-pass list at `engine+0x228[passId]` holds 0x30-byte records:
   `{+0x00 MT slot byte, +0x08 callback thunk, +0x10 step object, +0x18 ready flag(1), +0x20 name ptr,
   +0x28 flags}` (proven in the append stores `y[...]=s_48` and `q[rec+0x10]=step`; the order beyond
   byte 0 matches the older §1.2 decompiled note).
3. `t2 = engine+0x90[mtSlot]` (the MT manager), `r2 = t2.vtable+0xc0(t2, currentEnd)` — i.e. the MT
   manager's **add-step** slot. For MT_RAYTRACE that is `0x14258a5b0`, which calls `vtable+0xd8`
   (`0x1425d61f0`) to make the 0x68-byte step and pushes it into `manager+8..+0x10`.
   For MT_LIGHT step objects come from MT_LIGHT's own `+0xc0` (the large objects with `+0x1268..+0x1388`).

**Relevant registrations in `0x1422aca10` (PROVEN: call-site bytes, argument immediates, names):**

| call site | pass id | MT id | thunk (bytes → target) | logged name (string) | flags | condition at registration |
|---|---:|---:|---|---|---:|---|
| `0x1422aca79` | `0x15` (21) | 7 MT_RAYTRACE | `0x1422ae260`: `48 8d 51 10 e9 47 21 32 00` → **`0x1425d03b0`** (passes `rdx = rcx+0x10`) | `Build TLAS` `0x1455652f0` | 8 | always |
| `0x1422ad227` | `0x19` (25) | 9 MT_LIGHT | `0x1422ae630`: `e9 8b 1d 27 00` → **`0x1425203c0`** | `Raytrace AO/GI` `0x1455653c0` | 10 | always |
| `0x1422ad64e` | `0x02` (2) | 9 MT_LIGHT | `0x1422ae810`: `e9 ab 23 27 00` → **`0x142520bc0`** | `Raytrace Reflections` `0x145565f80` | 10 | always |
| `0x1422ae1d1` | `0x01` (1) | 7 MT_RAYTRACE | `0x1422aedf0`: `48 8d 51 10 e9 47 5d 32 00` → **`0x1425d4b40`** (passes `rdx = rcx+0x10`) | `Read back Raytrace Hit Feedback` `0x1455659a0` | 72 (`0x48`) | always |
| `0x1422ad6a7` | `0x02` (2) | 45 MT_PATHTRACE | `0x1422ae830`: `48 8b 0d 49 8a 03 05 e9 d4 a9 2f 00` → **`0x1425a9210`** | `Path Tracing` `0x145565f58` | 1 | only if `q[0x1472e7280] != 0` (`0x1422ad682`) |
| `0x1422ae22a` | `0x01` (1) | 45 MT_PATHTRACE | `0x1422aee10`: `e9 3b 87 2f 00` → **`0x1425a7550`** | `Path Tracing Screenshot Accumulation` `0x145565958` | 1 | only if `q[0x1472e7280] != 0` (`0x1422ae205`) |

Related registrations in the same table (context/ordering): `SSR computation` pass `0x16`, MT 9, thunk
`0x1422ae590` (inline code, loads `[0x14746f608]+0x48`, jumps to `0x142525300`, flags 2) at
`0x1422ad0f3`; `Ocean reflection mask` pass 2 MT 30 flags 8 at `0x1422ad626`; `Prepare Tiled Deferred
Shading` pass `0x19` MT 38 flags 18 at `0x1422ad1ff`; `Deferred Shading` pass 2 MT 38 flags 18 at
`0x1422ad676`; `Bind aliased MRT after Deferred Shading` pass 2 MT 38 flags 16 at `0x1422ad6f7`.
Passes are dispatched from the runtime byte array at `engine+0x270..+0x278` through
`pass->vtable+0x18` with the MT slot live gate (`ANNO117-RENDER-CORE.md` §1.3). Note that **pass id is
a pass implementation group**, not a numeric frame order: `Raytrace AO/GI` shares pass id 25 with
`Prepare Tiled Deferred Shading` and four compute passes, and `Raytrace Reflections` shares pass id 2
with `Deferred Shading`; positions in the frame are set by the byte-list contents (not re-decoded
here, see §1.13).

**How a callback is entered.** For each pass, the engine calls the registered thunk with `rcx` = the
per-pass context/pass object, `rdx`, `r8`, `r9` set by the pass executor. The two MT_RAYTRACE thunks do
`lea rdx,[rcx+0x10]; jmp handler`; the handlers treat `arg2 = rcx+0x10` as the step binding block
(`b[arg2]` = enabled, `arg2+0x08` = effect/context object, `arg2+0x18/+0x20/+0x28/+0x30/+0x38/+0x40/
+0x48/+0x50/+0x58` = resource binding handles with `vtable+0x10 = bind(resource, slot, ...)`). The two
MT_LIGHT thunks jump directly to the handlers with `rcx = arg1` = MT_LIGHT's large step object
(fields `+0x1268`/`+0x12f8` enable, `+0x1278..+0x1368` bound resources, `+0x12d0..+0x12f0`/`+0x1370..`
constant blocks).

### 1.7 Acceleration structures: Build TLAS, BLAS and hit feedback

**`Build TLAS` callback `0x1425d03b0` (815 bytes, PROVEN structure).** Thunk passes `arg2 = rcx+0x10`.
1. `if byte[arg2] == 0 return` (`0x1425d03c9`).
2. Thread-local render interface `t3 = q[q[gs:0x58]+0x180]+0x10`; `v3 = q[0x1472e7270]` (manager).
3. Calls **`0x1425d06e0(v3)`** (`0x1425d0403`) — the large BLAS/instance builder (6,829 bytes, next).
4. Calls **`0x1425cfd10(v3, arg2)`** (`0x1425d040e`) — binds step descriptor slots and dispatches
   the GPU update passes:
   - bindings (step fields via `vt2` at `0x1425cfdc1..0x1425cfe24`): `+0x28 ← manager+0x528`
     (`RTGeomInis`), `+0x18 ← manager+0xc8` (`TLASInstances`), `+0x20 ← manager+0x1a8`
     (`RTModelInstances`), `+0x30 ← manager+0x300` (`RTClothInstances`);
   - `0x142668670(manager, arg2, arg3, manager+0x4e8, 255, &manager)` and `0x1426688a0`/`0x142668db0`
     (readable helpers; likely issue the GPU update/copy work for the TLAS instance stream; their
     internals are not decoded line by line here);
   - `vt21(t3, manager+0xc8, 0, 1, 255, &manager)` + `vt62(t3, manager+0xc8, 0)` (bind/unbind the
     TLAS instance buffer as raw/UAV range), `vt39(t3, manager+0xc8, 0, v3, i[+0x110]*64, 1)` bind
     as SRV with `i[+0x110]*64` bytes;
   - processes the vector `manager+0x190..+0x198` via `0x142340920` (4-int records); reads `manager+0x238`;
   - if `byte[manager+0xe8c] != 0`: binds `manager+0x528` as SRV with `(i[+0x4d8]-i[+0x4d0])&~31`
     bytes; binds `manager+0xc8` as SRV with an offset (`q[+0x90]` or `i[q[+0x68]+0xc]`); reads
     `manager+0x1a8` model-instance records into scratch (`0x1425d00c0..0x1425d0111`) and `vt21`s it
     back; then releases the temp vector `+0x4e8` (`0x140502740`).
5. Binds four step slots at `0x1425d049b..0x1425d04fe`:
   - `step+0x40 ← q[manager+0x318]` (`RTHitboxes`)
   - `step+0x18 ← q[manager+0xc8]` (`TLASInstances`)
   - `step+0x48 ← q[manager+0x320]` (`RTOutBLASCommand`)
   - `step+0x38 ← q[manager+0xb98]` (`Raytracing Decal Matrices`)
6. Dispatches `raytrace_mesh_build.fx` compute techniques through **`0x1424fe000(effect, techniqueIndex,
   countX, countY, divX, divY)`** (382 bytes: begins technique `0x1424e9790(effect, idx)`, dispatches
   `ceil(countX/divX) × ceil(countY/divY)`, ends):
   - technique **14** `AddModelInstances` with `(i[+0x138]-i[+0x130])/48` (`0x1425d054c`);
   - technique **15** `AddClothInstances` with `(i[+0x1e8]-i[+0x1e0])>>4` (`0x1425d0585`);
   - if `(byte[manager+0xe54] & 4) == 0` (not the "no-hitbox/RR-on" path): compute `t5 =
     ceil(w/16)*ceil(h/16)` from the weather object, store `dword[step+0x54]=t5`, call
     `0x142669260(q[step+8], step)` and dispatch technique **13** `AddHitboxes` with count `t5`
     (`0x1425d061a`).
7. Builds the TLAS build arguments at `0x1425d065a..0x1425d06b5`:
   - `s_48 = manager+0x60` (the DXR build/prebuild struct of §1.2);
   - `s_40 = (manager+0x120 == 0 ? 0x70 : manager+0x120-0x78)` (scratch resource from buffer wrapper);
   - `s_30 = (manager+0xc8 == 0 ? 0x70 : manager+0xc8-0x78)` (instance resource);
   - `s_38 = 0`, `s_28 = 0`; `s_18 = 0`.
   Calls **`t3.vt32(t3, q[manager+0x48], &s_48)`** — `0x1425d06bb: ff 90 00 01 00 00` = render
   interface method at vtable `+0x100`, with the TLAS acceleration-structure object (`+0x48`) and the
   build description (`+0x60` + scratch/instances). Purpose **INFERRED**: Fusion HAL
   `BuildRaytracingAccelerationStructure` (the name and the inputs match; the method's own body is a
   protected HAL target, see §1.13).

**`0x1425d06e0` BLAS/instance builder (markers and helper calls PROVEN).** Starts with four GPU-marker
groups, each opened with `0x1422aa8e0(&ctx, <name>)`:
- **`Mesh BLASes`** (`0x14559f7a8`, at `0x1425d09bb`): walks `manager+0x488` records (0x70 stride);
  for each calls `0x1425d2920(&ctx, q[record], 0)` and, per sub-record (0x38 bytes / 56 B at
  `q[record]+0x30..+0x38`), `0x1425d2580(&ctx, rec, i, ..., flags, ...)`; increments `+0xeb4`.
  `0x1425d2580` (200 insns) and `0x1425d2920` (387 insns) call protected HAL targets
  (`0x15483b2b0`, `0x14aeeb1e0`, `0x14b0b7ea0`, `0x15483ce70`, `0x14b0b2590`); their interiors are not
  inspected.
- **`Animate BLASes`** (`0x14559f7d0`, at `0x1425d11df`): updates skinned/moving BLASes via
  `0x1425d2ed0(&ctx, flag, ...)` and `0x1425d23c0(&ctx)` (9 helper calls).
- **`Cloth BLASes`** (`0x14559f7f0`, at `0x1425d1605`): cloth BLAS updates via `0x1425d23c0` and
  `0x1425cc540(manager, ...)` (reads `CTerrainManager` `[0x1472e7248]` and mesh-binding fields).
- **`Terrain BLASes`** (`0x14559f810`, at `0x1425d1d93`): calls `0x1425cc540(manager, ...)` on each
  terrain entry and `0x1425d2920`.
`0x1425d06e0` also reads/packs camera/view data into `+0xcf0`-related state and can call
`0x1425d23c0` after each group.

**`0x1425cf5a0` — TLAS buffers (510 bytes, PROVEN).** Called at `0x1425c9c96` when `byte[+0x108]` is
set (first frame / resize, when TLAS is recreated):
- releases old `+0x48` via protected `0x14aed3390`, zeroes it;
- `TLAS` buffer at `+0x58` via `0x1425d4920(..., v2, 512, "TLAS"@0x14559f78c, 4, 4)`, where `v2 =
  (i[+0x98]+0xff)&~0xff` (or `i[q[+0x68]+0xc]` on the alternate path if `(+0x70)` flag byte negative/bit 0x40);
- `TLASInstances` buffer at `+0xc8` via `0x1425d4920(..., v3, 8512, "TLASInstances"@0x14559f798, 4, 7)`,
  `v3 = (i[+0x88]>>1)*64` or `i[q[+0x68]+0xc]`;
- fills the `+0x358` acceleration record (refcounted: `+0x10` = resource view, `+0x20` = `vt11()` handle),
  `+0x48 = t3`, calls protected `0x14ae0e6b0` and `0x142578c50` to wrap `+0x58` into `+0x50` (TLAS
  object), sets `+0x360` link;
- recreates `RTScratch` at `+0x120` with size `v6` (`(i[+0xa0]+0xff)&~0xff` or `i[q[+0x68]+0x10]`).

**`Read back Raytrace Hit Feedback` callback `0x1425d4b40` (1,767 bytes, PROVEN gates/steps).**
Gates: `byte[arg2] != 0` (step enabled; from `0x1425d4b5d`); manager `v3 = [0x1472e7270]`;
`t3 = render interface`; skips the work block if `(byte[v3+0xe54] & 4) != 0` (`0x1425d4bb2`), or
`byte[v3+0xe8a] != 0`, or `byte[v3+0xc20+0x155] == 0` (effect not ready), or `byte[arg2] == 0`.
Then:
- binds step slots `+0x48 ← q[v3+0x320]` (`RTOutBLASCommand`), `+0x40 ← q[v3+0x318]` (`RTHitboxes`),
  `+0x20 ← q[v3+0x1a8]` (`RTModelInstances`) (`0x1425d4c00..0x1425d4c42`);
- reads crop/window size from weather object `[[0x1472e7260]+0x20]+0x60 +0x164/+0x166` (default 1×1);
- dispatches four `raytrace_mesh_build.fx` compute techniques with `0x1424fe000`:
  - **9** `AccumNodeHitFeedback` with model count `(i[v3+0x138]-i[v3+0x130])/48` (`0x1425d4cbb`);
  - calls `0x1423636e0(t3, q[v3+0x318], 0)` (clear/transition hitboxes);
  - **10** `ProcessNodes` with hitbox grid count `((w+15)>>4)*((h+15)>>4)` (`0x1425d4ccd..d10`);
  - **11** `AccumModelHits` with model count (`0x1425d4d53`);
  - **12** `ProcessModelInstances` with model count (`0x1425d4da8`).
- advances render-interface counters (`i[t3+0x4ac8]++`, `i[q[t3+0x210]+0x18]++`, sets
  `byte[q[q[t3+0x210]+0x10]+0x29] = 1` at `0x1425d4dad..0x1425d4dd1`);
- readback: `home_8 = i[q[v3+0x320]+0x50]`; tests readback/resource flags
  `(q[v3+0x320]-0xe8).vt12(...)` etc (`0x1425d4de7..0x1425d4f...`), fills an async readback descriptor
  (`s_50 = max(word[t6-0x84],1)`, `s_54`, `s_58` = three stack counts, `s_4c = i[q[q[t6-0x78]+0x10]+8]`,
  `home_8 = i[t7+0x10]`) and calls **`0x1449896d0(q[q[v3+0x210]+0x10], q[t6-0x70], &s_68, q[t7+8],
  &home_8)`** (`0x1425d4fa1`) to queue the GPU→CPU copy (returns a status byte; on failure exits
  through `0x1425d51f6`). The rest (`0x1425d51f6..`) is cleanup/return.

### 1.8 The MT_LIGHT ray-tracing objects, targets and binds

**Objects created by MT_LIGHT `0x142583d30` (919 bytes, PROVEN; same function as in RENDER-CORE §12.1).**
Called from MT_LIGHT init `0x142581680` (`0x1425817de`) and protected settings hook `0x14ae3e4d0`.
It first releases `manager+0x50/+0x58/+0x48/+0x150`, then:
1. `settings+0x1f4 (RTAO) || +0x1f5 (RTGI)` (`0x142583db9..0x142583dc8`):
   `r1 = 0x144f1cbf0(1080)`; vtable **`0x14558ed88`**; initial fields `dword +8=1, +0xc=1, +0x10=1`;
   `qword +0x14 = 2` (`flags`), `+0x20..+0x60 = 0`, `byte +0x148=0`, `float +0x150=0.5`, `+0x154=5.0`,
   `+0x158=0.1`; calls protected `0x14ac63d90(r1+0x160)` (NRD/denoiser context ctor); stores
   `q[manager+0x50] = r1`; calls **`0x14251e640(r1)`** to derive quality/flags and load the effect.
2. `settings+0x1f3 (ENABLED_RAYTRACED_REFLECTIONS, level 3)` (`0x142583e7a..0x142583e8d`):
   `r2 = 0x144f1cbf0(1048)`; vtable **`0x14558ed18`**; fields `+8..+0x30 = 0`, `byte +0x118=0`,
   `+0x120=0`, `float +0x128=0.1`, `+0x12c=0.15`, `+0x130..+0x138=0`, protected ctor
   `0x14ac63d90(r2+0x140)`; stores `q[manager+0x58] = r2`; sets `flags +0x120 |= 0xF`; calls
   `0x14240db80(renderer+0x68)` (upscaler query, readable 402 bytes: returns `[renderer+0x4b8]`,
   and for upscalers 1/2/3 checks bytes at `+0x4dd/+0x4de` -> selects upscaler record); if
   `== 1 && byte[[renderer+0x78]+0x65] != 0 && dword[settings+0x94] != 0` (DLSS Ray Reconstruction
   active) sets `flags |= 0x40` (`0x142583f3c`) and skips; otherwise sets `flags |= 0x20`,
   calls `0x142464750(r2+0x140, 3, &s_58)` (NRD descriptor/layout registration), sets
   `byte[+0x205] = flags&2`, `word[+0x3cc]=514`, `byte[+0x207]=1`; sets `float +0x1a8=500.0`;
   calls protected **`0x14ac73870(r2)`** (loads `data/shaders/fx/raytrace_reflections.fx` per names
   index `ANNO117-NAMES-FILES.md` line 1403) at `0x142583fa9`.
3. `settings+0x1fc (ENABLE_SSR)` creates the SSR object at `manager+0x48` (see RENDER-CORE §12.1).
4. Calls `0x1425840d0(manager)` (TransparentMaskDummy) at `0x1425840c2`.

**RT AO/GI config `0x14251e640` + effect load `0x14251f0d0` (PROVEN).**
`0x14251e640(r1)` (505 bytes):
- `dword[r1+0x10] = dword[settings+0x1f8]` (`RTGI_QUALITY`, 0..3);
- `if quality == 1`: `rdi = (settings+0x13c!=0 ? 3 : 2)` stored at `+8` (`TRACE_DIVISOR`), `rdi/edi =
  (settings+0x13c!=0 ? 1 : 2)` for `+0x3e0` (denoise divisor), `flags |= 4`;
- `if quality == 2`: `+8 = 2`, `flags |= 4`, `edi = (settings+0x13c!=0 ? 1 : 2)`;
- `if quality == 3`: `+8 = 2`, `edi = 1`;
- `if quality == 0`: leaves `+8 = 1`, `edi = 1`.
- Upscaler RR test `0x14240db80(renderer+0x68)==1 && byte[[renderer+0x78]+0x65]!=0 &&
  dword[settings+0x94]!=0`:
  - true: `edi *= dword[r1+8]`; `flags |= 8`; `dword[r1+0x1c8] = 20.0f`; if `settings+0x1f3 != 0`
    `flags |= 0x10`; jumps to `0x14251e81c` (keeps `+0x3e0` set by ctor? note `+0x3e0` is only stored
    in the false branch; see §1.13);
  - false: `flags |= 1`; `dword[r1+0x1c8] = 20.0f`; calls `0x142464750(r1+0x160, settings+0x1f5==0,
    &s_48)`; stores `dword[r1+0x3e0] = edi` (`0x14251e75e`); `word[r1+0x3ec]=0x1919`; sets
    `float[r1+0x3ac] = (edi>1 ? 0.04 : 0.02)` (constants `0x14632387c` and `0x146323844`), else
    `0.02`; `float[r1+0x214] = (edi>1 ? 0.05 : 0.01)` (`0x14632388c` / `0x146323810`);
    `byte[+0x227]=0`; if `settings+0x1f5==0`: `float[+0x200]=2.0`, `dword[+0x1e0]=60`,
    `dword[+0x1e4]=30`; if `settings+0x13e != 0`: `byte[+0x226]=1`.
- Calls `0x14251f0d0(r1)` (662 bytes): builds the effect-define vector (`s_58`) with
  `0x14253f640` (`DENOISE_DIVISOR` = `(flags&1) ? dword[r1+0x3e0] : 1`; helpers
  `0x14254e630` formats `"NAME=value"`), `0x14253f7b0` (`TRACE_DIVISOR` = `dword[r1+8]`),
  `0x14253f920` (`RAYS_PER_PIXEL` = `dword[r1+0xc]` = 1 from ctor), `0x14253fa90`
  (`RTGI_QUALITY` = `dword[r1+0x10]`); if `((flags&1) && dword[r1+0x3e0] > 1)` or
  `settings+0x13e != 0` pushes flag **`RTGI_WRITE_VELOCITY`** (`0x14251f1c6`, literal `0x14558d328`);
  chooses effect path **`data/shaders/fx/raytrace_gi.fx`** (`0x14558d2e8`) if `settings+0x1f5 != 0`
  else **`data/shaders/fx/raytrace_ao.fx`** (`0x14558d2a8`), loads via `0x1425deb40` into
  `r1+0x60` with listener `r1`, then sets `byte[r1+0x225] = (dword[r1+8] <= 1 ? 0 : 2)` and returns.

**Targets for RT AO/GI `0x14251ed20` (936 bytes, PROVEN, called from MT_LIGHT per-frame slot
`0x1425827a0` at `0x142582997` when `settings+0x1f4/+0x1f5`, `manager+0x40` ready, main view
`ctx+0x3c1`/`+0x3c0`):**
- gets display/render resolution (device vt+0xD0; with upscaling `settings+0x80 != 0` selects
  `renderer+0x4e8`: 1 → `[renderer+0x78]+0x20`, 2 → `[renderer+0x80]+0x10`, 3 → `[renderer+0x88]+0x10`,
  4 → `renderer+0x3f4`); helper `0x14251f370(&slot, w, h, format, ..., name)` Creates/reuses each
  persistent render target through `[0x1472e7300]` vtable `+0x34` (texture manager).
- **NRD path (`flags & 1`, `0x14251ee05..0x14251ef2a`):** `t5 = ceil(w / dword[r1+0x3e0])`,
  `t6 = ceil(h / dword[r1+0x3e0])`; `t7 = settings+0x1f5 ? 28 : 17`; creates
  `+0x20` **`RTDiffuseRaw`** (format 28/17), `+0x38` **`RTDiffuseNormalRough`** (format 33),
  `+0x28` **`RTDiffuseDenoised`** (format 28/17), `+0x30` **`RTDiffuseViewZ`** (format 17),
  `+0x40` **`RTDiffuseDownscaledVelocity`** (format 28, only if `flags&1` and (`dword[r1+0x3e0]>1`
  or `settings+0x13e != 0`)).
- **DLSS-RR path (`flags & 8`, `0x14251ef2f..0x14251f0b0`)**: full `(w,h)`: `+0x20` **`RTDiffuseRaw`**
  (format 28/17), `+0x48` **`RTDiffuseAlbedo`** (format 5), then unless `flags & 0x10`:
  `+0x38` **`RTDiffuseNormalRough`** (format 28), `+0x50` **`RTSpecularAlbedo`** (format 5),
  `+0x58` **`RTSpecularHitDist`** (format 17). (Note the format difference of `RTDiffuseNormalRough`:
  33 in NRD path, 28 in RR path; shader declares `cOutputPackedNormalRough` `rgb10a2`. The engine
  format IDs are proven; why RR asks for 28 is left in §1.13.)
- No targets when neither flag set.
- Format IDs observed: **28 = `rgba16f`**, **17 = `r16f`**, **33 = `rgb10a2`**, **5 = `rgba8`**
  (matched against the `RWTEX_FORMAT` macros of the outputs; exact DXGI enum values of the descriptor
  were not decoded).

**Targets for RT reflections `0x142522820` (782 bytes, PROVEN, called from `0x1425827a0` at
`0x142582b35` when `settings+0x1f3`, `manager+0x40`, `ctx+0x3c1`):**
- resolution selection identical (device vt+0xD0, or upscaler choice `renderer+0x4e8`), no downscale;
- `RTReflRaw` (`0x14558ccf0`, format 28) → `+0x08`, via helper `0x142522d40`;
- buffer `+0x28` (size `w*h*4 + 4`, name `RtReflRayList` ASCII `0x14558cce0`, stride 4, create via
  device `[0x1472e71f8]` vtable `+0x30` / resource structure `0x1a000140` = typed UAV);
- if `flags & 0x40` (**Ray Reconstruction path**): creates `+0x20` **`RTReflNormalRough`**
  (`0x14558ccb8`, format 28), `+0x130` **`RTSpecularAlbedo`** (`0x14558d1a0`, format 5),
  `+0x138` **`RTSpecularHitDist`** (`0x14558d178`, format 17);
- else if `flags & 0x20` (**NRD path**): creates `+0x10` **`RTReflDenoised`** (`0x14558cda8`, format 28),
  `+0x20` **`RTReflNormalRough`** (`0x14558ccb8`, format 33), `+0x18` **`RTReflViewZ`**
  (`0x14558cd90`, format 17 at the call at `0x142522af1`).
- Helper `0x142522d40` uses `[0x1472e7300]` texture manager vt+0x34, name string at stack +0x40,
  format in `r9b`, and name/length; on target creation it clears bit 1 of `[res+0x48]`.

**Per-frame MT_LIGHT slot +0x78 `0x1425827a0` (1,902 bytes, PROVEN RT parts).** Besides SSR (RENDER-CORE
§12.4), it:
- resizes/calls `0x14251ed20(manager+0x50)` for RT AO/GI (`0x14258296c..0x142582997`) if
  `settings+0x1f4 || settings+0x1f5`, `manager+0x40`, `ctx+0x3c1`;
- if RTGI object exists and `flags & 1`, calls `0x142464e80(rtgi+0x160)` (`0x1425829a7..0x1425829b0`)
  to resize the NRD/ReBLUR denoiser targets;
- if reflection object exists and `settings+0x1f3`, `manager+0x40`, `ctx+0x3c1`, calls
  `0x142522820(manager+0x58)` (`0x142582b13..0x142582b35`);
- if reflection object list exists and `flags & 0x20`, calls `0x142464e80(rtrefl+0x140)`
  (`0x142582b46..0x142582b4f`).
- `0x142464e80` (124 bytes) gets display size `0x14246fbc0`, computes `ceil(w / i[+0x280])`,
  `ceil(h / i[+0x280])`; if different from cached `+0x284/+0x288`, stores and calls protected
  `0x14a9d4230(this)` + `0x142464800(this)` to recreate denoiser outputs.

**MT_LIGHT slot +0x50 `0x142582f10` — global texture wiring (536 bytes, PROVEN, corrects §12.8).**
Clears four global-table wrappers to null first: `+0x170` (`cRTDiffuseTex`), `+0x178` (`cRTViewZ`),
`+0x168` (`cReflectTransparentDepth`), `+0x160` (`cReflectMap`) (`0x142582f35..0x142582f92`). Only in
main view (`byte[[0x14746f0c8]+0x3c0] != 0`):
- if `manager+0x50` (RT AO/GI object) != 0:
  - `cRTDiffuseTex (+0x170)` ← `q[rtgi + ((dword[rtgi+0x14] & 1) * 8) + 0x20]` (`0x142582fc7..0x142582fed`):
    flags bit 0 = 1 (NRD) → `rtgi+0x28` = **`RTDiffuseDenoised`**; bit 0 = 0 (RR) → `rtgi+0x20` =
    **`RTDiffuseRaw`**;
  - `cRTViewZ (+0x178)` ← `rtgi+0x30` = **`RTDiffuseViewZ`** (`0x142583002..0x142583025`).
- if `manager+0x48` (SSR object) != 0 and `byte[ssr+0x1c9] != 0`:
  - `cReflectTransparentDepth (+0x168)` ← `q[manager+0x150]+0x48` (`TransparentMaskDummy` depth);
  - `cReflectMap (+0x160)` ← `q[ssr+0x178]` = `SSRReflectionHistory`.
- if `manager+0x58` (RT reflections object) != 0 (`0x1425830a2..0x14258311b`):
  - `cReflectTransparentDepth (+0x168)` ← `q[manager+0x150]+0x48`;
  - `cReflectMap (+0x160)` ← `q[rtrefl + ((byte[rtrefl+0x120] & 0x20) == 0 ? 8 : 16)]`:
    NRD flag set (0x20) → `rtrefl+0x10` = **`RTReflDenoised`**; RR path (bit 0x20 clear) → `rtrefl+0x08`
    = **`RTReflRaw`**.
  This branch is after SSR and overwrites the SSR binding if both objects exist (shipped presets are
  mutually exclusive: level 3 clears `+0x1fc`).
- calls `0x142584970(manager)` at `0x142583123` (light constants; reads `[0x1472e7218]`,
  `[0x14746f610]`, `manager+{b8c,c0c}`).

**`cbPerFrame` RT fields (PROVEN writer `0x142564bd0`, block base `rdi = rcx+0x80`; see also RENDER-CORE
§12.8).** `0x142564bd0` copies the values into `cbPerFrame`:
- `cReflectionDownscale` (`+0x11c`): SSR object ? `dword[ssr+0x1b0]` : 0 (`0x1425653e9..0x1425653fd`).
- `cNoRTAmbientFactor` (`+0x120`): `dword[[0x14746f608]+0xa8]` (`0x142565aab`; MT_LIGHT field written from
  ambient config; `<NoRTAmbientFactor>` default 0.7 in the shipped ambient group, see
  `ANNO117-05-CONFIG.md` line 520).
- `cRaytraceDiffuseFadeout` (`+0x160`): `manager+0x50` exists ? `float[rtgi+0x18]` : 0
  (`0x142584e80`, call `0x1425664a0`, store `0x1425664a5`).
- `cReflectionsFadeout` (`+0x164`): `manager+0x58` exists ? `float[rtrefl+0x124]` : 0
  (`0x142584ea0`, call `0x1425664dd`, store `0x1425664e2`).
- `cRaytraceDiffuseDownscale` (`+0x170`): `manager+0x50` exists ? `(flags&1) ? dword[rtgi+0x3e0] : 1` : 0
  (`0x14251e290` called at `0x1425664b6`, store `0x1425664c0`).
- `cRaytraceDiffuseTraceDivisor` (`+0x174`): `manager+0x50` exists ? `dword[rtgi+0x8]` : 0
  (`0x1425664c6..0x1425664d6`).

**Raytrace AO/GI callback `0x1425203c0` (2,045 bytes, PROVEN).** Thunk `0x1422ae630` jumps with
`rcx = arg1` = MT_LIGHT step object.
- Gates: `byte[[0x1472e7270]+0x40] != 0` (`0x1425203e5`), then `settings+0x1f4 != 0 || settings+0x1f5 != 0`
  (`0x1425203f9: 75 0d 80 ba f5 01 00 00 00 0f 84 9d 07 00 00`), `[[0x14746f608]+0x50] != 0`, its
  effect pointer `+0x60 != 0` and `byte[effect+0x155] != 0`, `byte[arg1+0x1268] != 0` (step enabled),
  and `byte[rtgi+0x148] != 0 && rtgi+0x68 != 0` (scene/render-target provider;
  `0x142520466`). `v2 = q[q[0x14746f608]+0x50]` (RTGI config).
- Bindings to step object (via `vt2`):
  - `+0x1278 ← bundle[+8]`; `+0x1280 ← (settings+0x13c==0 ? bundle[+0x10] : 0)`;
    `+0x1288 ← (deferred ? bundle[+0x18] : 0)`; `+0x1290 ← (deferred ? bundle[+0x20] : 0)`;
    `+0x1298 ← bundle[+0x48]` (bundle = `q[[0x1472e72f0]+0x598]`);
  - optional outputs from `[0x1472e7300]+0x2078` (default/null) bound to `+0x12a8/+0x12b8/+0x12c0/
    +0x12c8/+0x12b0` first (`0x14252061b..0x14252072d`);
  - if `flags & 1`: `+0x12a8 ← rtgi+0x30` (`RTDiffuseViewZ`), `+0x12b8 ← rtgi+0x40`
    (`RTDiffuseDownscaledVelocity`), `+0x12b0 ← rtgi+0x38` (`RTDiffuseNormalRough`)
    (`0x142520735..0x14252081f`);
  - else if `flags & 8`: `+0x12c0 ← rtgi+0x48` (`RTDiffuseAlbedo`); if `(flags&0x10)==0` then
    `+0x12c8 ← rtgi+0x50` (`RTSpecularAlbedo`) and `+0x12b0 ← rtgi+0x38` (`RTDiffuseNormalRough`)
    (`0x142520778..0x14252081f`);
  - always `+0x12a0 ← rtgi+0x20` (`RTDiffuseRaw`; `0x142520822..0x142520853`).
- Constant block `cbRTAO` (36 bytes, stored at step `+0x12d0..+0x12f0`):
  `float4 cNRDHitDistParams = float4[rtgi+0x1c8]` (x = 20.0f); `uint cRTGIFlags = dword[rtgi+0x14]`;
  `float cRTGIEndTerm = dword[[0x14746f608]+0x144]`; `float cRTGISecondDistMin = float[rtgi+0x150]`
  (0.5); `float cRTGISecondDistMax = float[rtgi+0x154]` (5.0);
  `float cRTGISecondAmbientLightBase = float[rtgi+0x158]` (0.1). Uploaded via
  `v30.vt9(v30, step+0x12d0, 36)` (`0x142520913`) to constant-buffer slot **36**.
- Dispatch (PROVEN):
  - output/render size: from `ctx+0x2b0` if present (entries `+8`/`+0x48` words `+0x70/+0x72`, min 1),
    else device vt+0x26(`&w,&h`), with upscaler resolution override (same `renderer+0x4e8` table);
  - `targetW/H` = `ceil((scale * TRACE_DIVISOR * divisor?) / ...)` computed at
    `0x142520a80..0x142520ac8`: if `flags&1`: `num = dword[rtgi+8] * dword[rtgi+0x3e0]`,
    `den = dword[rtgi+8] * dword[rtgi+0x3e0]`, `home_18 = ceil(w / den)`; else `home_18 =
    ceil(w / dword[rtgi+8])` (same for height);
  - begins technique **`(flags >> 2) & 1`** (`0x142520ad8`): `0` = `RTGI_Raytrace` (or `RTAO_Raytrace`
    when `raytrace_ao.fx`), `1` = `RTGI_Inline` compute (used when `flags&4`, i.e. RTGI quality 1/2);
  - marker name **`RTAO GI Raytrace`** (`0x14558cf18`) if `settings+0x1f5 != 0` (RTGI), else
    **`RTAO Raytrace`** (`0x14558cf40`) (`0x142520b28`);
  - if `flags & 4`: calls `0x1423157d0(t6, (home_18, home_20), 0x400000008)` to dispatch the inline
    compute shader (helper sets up inline ray-tracing state; **INFERRED** wrapper around compute
    dispatch; 18 instructions + target protected); otherwise `t6.vt31(t6, (w+7)&~7, (h+7)&~7, v4, 0, 0)`
    (`0x142520b7c: ff 90 f8 00 00 00`) — render-interface `vtable+0xf8` = DispatchRays (marker
    "RTAO GI Raytrace"/"RTAO Raytrace");
  - if `flags & 1`: calls **`0x142465080(rtgi+0x160)`** (`0x142520ba0`) — NRD/ReBLUR denoise pass
    (described at end of this section).

**Raytrace Reflections callback `0x142520bc0` (1,851 bytes, PROVEN).** Thunk `0x1422ae810`, `rcx = arg1`
= MT_LIGHT step object.
- Gates: `byte[[0x1472e7270]+0x40] != 0` (`0x142520be2`), `settings+0x1f3 != 0` (`0x142520bf6:
  0f 84 e7 06 00 00 48 8b 05 05 ea f4 04 ... 80 ba f3 01 00 00 00 0f 84 e7 06 ...`),
  `q[[0x14746f608]+0x58] != 0` (RT reflection config), `q[config+0x30]` effect pointer non-null with
  `byte[effect+0x155] != 0` (at `0x142520c16..0x142520c4a`), `byte[arg1+0x12f8] != 0` (step enabled),
  and `(byte[config+0x118] == 0 ? 0 : config+0x38) != 0` (the second/WR effect object; `0x142520c60`).
  `v2 = config`.
- Bindings to step object:
  - `+0x1308 ← bundle+8`, `+0x1310 ← (deferred ? bundle+0x10 : 0)`, `+0x1318 ← (deferred ?
    bundle+0x18 : 0)`, `+0x1320 ← (deferred ? bundle+0x20 : 0)` (`0x142520d4d..dad`);
  - `+0x1328 ← TransparentMaskDummy+8`, `+0x1330 ← TransparentMaskDummy+0x48`
    (`0x142520ddc..0x142520dfd`);
  - defaults from `[0x1472e7300]+0x2078` to `+0x1368`, `+0x1358`, `+0x1348`, `+0x1360`
    (`0x142520e18..0x142520ef5`);
  - if `flags & 0x20` (NRD): `+0x1348 ← config+0x18` (`RTReflViewZ`) (`0x142520f05..0x142520fd3`);
  - else if `flags & 0x40` (RR): `+0x1368 ← config+0x138` (`RTSpecularHitDist`),
    `+0x1358 ← config+0x130` (`RTSpecularAlbedo`), and if `v5 = q[q[0x14746f608]+0x50]` (RTGI object)
    exists `+0x1360 ← q[v5+0x48]` (`RTDiffuseAlbedo` of RTGI object; `0x142520f17..0x142520fd3`);
  - `+0x1350 ← config+0x20` (`RTReflNormalRough`), `+0x1340 ← config+8` (`RTReflRaw`),
    `+0x1338 ← config+0x28` (`RTReflRayList` buffer, bound with type 3) (`0x142520fd6..0x14252106d`);
  - constant block `cbRtRefl` (28 bytes at step `+0x1370..+0x1388`):
    `float4 cNRDHitDistParams = float4[config+0x1a8]` (ctor x = 500.0f);
    `uint cRTReflFlags = dword[config+0x120]` (then clears bit 2 if `world+d6 == 4`: `0x142521097`);
    `float cMinWaterDenoiseRoughness = float[config+0x128]` (0.1);
    `float cMinPlantHeuristicRoughness = float[config+0x12c]` (0.15). Uploaded at
    `0x142521114/0x14252114f` via `v26.vt9(v26, step+0x1370, 28)` to constant-buffer slot **28**.
- Dispatch (PROVEN):
  - effect handle `home_20 = q[config+0x30]`; target `+8` (`RTReflRaw`) gives `t12 = (word[raw+0x90]+7)&~7`,
    `t13 = (word[raw+0x92]+7)&~7` (`0x1425211df`);
  - begin technique **0** `GenerateRays` (`0x1424e9790(home_20, 0)`); marker **`Generate Rays`**
    (`0x14558cf80`, `0x142521219`); `t6.vt28(t6, t12>>3, t13>>3, 1, 0, 0)` = compute dispatch
    `(w+7)/8 × (h+7)/8` (`0x142521237`); end `0x1424e9950`; unbind target with
    `t6.vt59(t6, q[v2+0x28], 0)` (`0x14252125b`);
  - begin technique **1** `RTRefl` (`0x1424e9790(home_20, 1)`); marker **`RT Reflections`**
    (`0x14558cf60`, `0x14252129f`); dispatch rays `t6.vt31(t6, t12, t13, v4, 0, 0)`
    (`0x1425212b3: ff 90 f8 00 00 00`); end;
  - if `(dword[config+0x120] >> 5) & 1` (NRD flag): calls **`0x142465080(config+0x140)`**
    (`0x1425212de`) — NRD/ReBLUR denoise on reflections. (RR path has `flags&0x40`, bit 5 clear; no
    NRD call — DLSS Ray Reconstruction takes raw outputs later in the upscaler pass.)

**NRD/ReBLUR integration `0x142465080` (3,163 bytes, readable but only high level decoded).** Called
from the three ray-trace callbacks with a sub-object (`rtgi+0x160` or `rtrefl+0x140`, built by the
protected `0x14ac63d90`). It resolves current resolution (`[0x1472e7218]`), copies/refreshes constants
from the world/camera objects, allocates descriptor tables from the transient pool
(`CTransientDescriptorTablePoolFS::AllocateDescriptorTable` at `0x145572cb0`, named in `names`), calls
protected NRD library helpers (`0x144be5120`, `0x144be6fa0`, ...) and effect passes for the denoiser
pipeline (NRD/ReBLUR names; the shipped shaders embed `REBLUR_FrontEnd_PackRadianceAndNormHitDist`,
`NRD_FrontEnd_PackNormalAndRoughness`, `REBLUR_BackEnd_UnpackRadianceAndNormHitDist` from
`functions_nrd.fxh`). `0x142464e80` re-creates its targets when the internal resolution divided by
`i[+0x280]` changes (calls protected `0x14a9d4230` + `0x142464800`); `0x142464750` registers a
descriptor/effect slot (5 call sites in readable code). The detailed NRD pass list and descriptor
contents inside `0x142465080` are **UNKNOWN** (not line-decoded; third-party NRD internals are not a
shipped shader file we can read).

### 1.9 Shipped ray-tracing shaders

All shipped source files were read under `data/shaders/fx/` and `data/shaders/include/` (extracted
archive; same files the exe names). Shaders bind by name through the engine's global/bindless tables;
the CB/shader names below are what the callbacks bind.

#### `raytrace_mesh_build.fx` (1,467 lines; effect pointer manager `+0xc20`; loaded in `0x1425c8951`)

- Defines: `USED_DISPLACEMENT_HEIGHT_MIP 2`, `ENABLE_BRITANNIA_SHADING`, `ENABLE_TERRAFORM`,
  `HITBOX_CELL_SIZE 16` (also passed as effect define by `0x1425c885b..0x1425c887c`), plus header
  `constants_raytrace.fxh` (bindless RT table).
- Resources: `ByteAddressBuffer cBuildOps` (the 0x2c000 `RTBuildOps` buffer), `ByteAddressBuffer
  cSrcVertices`, `RWByteAddressBuffer cOutVertices`, `cOutIndices`, `cBufferUpdateSrc`,
  `StructuredBuffer<float4x4> cDecalMatrices`, `RWByteAddressBuffer cTLASBufferDst`,
  `RWStructuredBuffer<RaytraceModelInstance> cModelInstanceDst`, `cGeomInstanceDst`,
  `cClothInstanceDst`, `globallycoherent RWByteAddressBuffer cHitboxes`, `cBLASCommands`;
  `cbuffer cbBuildOpID { uint cBuildOpID; }` root constant, `cbuffer cbTerrainBuild` (7 uints),
  `cbuffer cbBufferUpdate { uint cNumBufferUpdates; uint cNumHitboxes; }`.
- Structs (from `shared_raytrace.fxh`): `RaytraceModelInstance` 64 B (AABB, instance data ID,
  geometry offset, packed flags/mask/hitgroup/flags, entity offset, 64-bit BLAS address, first model
  instance, bone offset, Y offset, hit state), `RaytraceGeomInstance` 32 B, `RaytraceClothInstance`
  96 B (`float4x3 WorldMtx` + AABB + state/material + sim/index buffer + BLAS address + buffer ids),
  `RaytraceTerrainInstance` 32 B, `RaytraceInlandWaterInstance` 80 B, `RTMeshBuildOp` 176 B /
  `RTMeshBuildOpIndexed`, `TLASInstance` (non-PS5): `float4x3 Transform; uint4 Data` (Data.x =
  mask<<24 | instanceID, Data.y = flags<<24 | hitGroup, Data.zw = 64-bit BLAS address).
- Techniques/entry points (16 compute techniques, in order = the indices `0x1424fe000` uses):
  0 `ConvertVerticesIndexed` (`csConvertVerticesIndexed`, 64×1×1; transforms/skins/converts vertices
  into position-only RT vertices, handles terrain adaption/spline/VAT); 1 `ConvertClothVertices`;
  2 `TerrainTessellateVerts`; 3 `TerrainTessellateInds` (both 8×8 / 64×1); 4 `OceanVertices`;
  5 `UpdateTLASBuffer` (`csTLASInstanceUpdate`); 6 `UpdateModelInstanceBuffer`; 7
  `UpdateGeomInstanceBuffer`; 8 `UpdateClothInstanceBuffer`; 9 `AccumNodeHitFeedback`; 10
  `ProcessNodes`; 11 `AccumModelHits`; 12 `ProcessModelInstances`; 13 `AddHitboxes`; 14
  `AddModelInstances`; 15 `AddClothInstances`. The update techniques copy entries from
  `cBufferUpdateSrc` (record followed by 16-byte header with destination ID) into destination buffers;
  `csModelInstanceUpdate` preserves GPU-controlled `HitState` bits (downgrade stop, change-pending
  bit 31, 16-bit smoothed hit counter); `Add*` allocate a TLAS slot with `AllocateTLASIniID()` using
  `cBLASCommands.InterlockedAdd(0,...)` and bounds-check `cTLASBufferDst.GetDimensions()`; hitboxes
  are a grid of `HITBOX_CELL_SIZE` (16) world units over `cTerrainSize`, cell boxes start at y=0;
  `AddHitboxesToTLAS` adds hitbox instances with `hitMask = RIM_HITBOX (0x80)`, hit group `IHI_HITBOX
  (5)`, BLAS = box BLAS; model/cloth adds pack `hitMask`, `hitGroup`, flags (`RT_GEOM_FLAG_*`:
  non-PS5 `CULL_DISABLE=1`, `OPAQUE=4`).
- Bindless table (`constants_raytrace.fxh:50-69`): `bindless RaytracingAccelerationStructure cTLAS;
  bindless StructuredBuffer<RaytraceModelInstance> cRTModelInstances; cRTGeomInstances;
  cRTTerrainInstances; cRTInlandWaters; cRTClothInstances; bindless Texture2DArray
  cRTTerrainBakedDiffuse/Normal/Spec; globallycoherent bindless RWByteAddressBuffer cRTHitFeedback,
  cRTHitboxes; bindless StructuredBuffer<RaytraceInfo> cRTInfo; bindless ByteAddressBuffer
  cRTBuffers[];`.

#### `raytrace_gi.fx` (807 lines; loaded via `0x14251f0d0`; effect config `rtgi+0x60`)

- Includes `functions_raytrace_*.fxh`, `functions_nrd.fxh`, `gbuffer.fxh`.
- Quality defines (`#if RTGI_QUALITY`): **1** `RT_MODEL_AVERAGE_ALBEDO`, `RT_NO_SECONDARY`, max GI
  distance 8, `RT_OPT_FORCE_OPAQUE`; **2** `RT_SHADE_SUN`, secondary divisor 2, distance 8, force
  opaque, `RT_SHADE_EMISSIVE`, `RT_RIVER`; **3** `RT_SHADE_SUN`, `RT_SHADE_POINT_LIGHTS`,
  `RT_SHADE_SPOT_LIGHTS`, `RT_SHADE_EMISSIVE`, secondary divisor 1, distance 24, `RT_DECALS`,
  `RT_CLOTH`, `RT_RIVER`, force opaque 0. Common: `RT_SHADE_CHECK_NDOTL 1`, `RT_SHADE_LIGHT_RANGE_FAC
  0.50`, `DECAL_TABLE_OFFSET 7`, `RT_EMPTY_VIEWZ 20000`, `RECAST_RAY_ON_CUTOUT_HIT`,
  `DOWNSCALE_USE_MIN false`, `MAX_GI_DISTANCE_WS 16.0` (note file redefines after the quality table),
  `AMBIENT_GI_FACTOR/SUN_GI_FACTOR/LOCAL_LIGHT_GI_FACTOR/EMISSIVE_GI_FACTOR = 1.0`.
- `cbuffer cbRTAO`: `float4 cNRDHitDistParams; uint cRTGIFlags; float cRTGIEndTerm;
  float cRTGISecondDistMin; float cRTGISecondDistMax; float cRTGISecondAmbientLightBase;` (36 B;
  engine upload at slot 36).
- Resources (via includes + own): `cGBuffer0` (`Texture2D_PotentialMS<float4>`), `cDepthTex`,
  `cGBuffer1`, `cGBuffer2`, `cVelocity`, `cTransparentMask`/`cTransparentDepth` (in NRD includes),
  outputs: `cOutputTex` (rgba16f for `RT_DIFFUSE_GI`), `cOutputViewZ` (r16f),
  `cOutputPackedNormalRough` (rgb10a2), `cOutputVelocity` (rgba16f), `cOutputDiffuseAlbedo` (rgba8),
  `cOutputSpecularAlbedo` (rgba8); bindless `cRTInfo`, `cRTModelInstances`, `cRTGeomInstances`,
  `cRTTerrainInstances`, `cRTInlandWaters`, `cRTClothInstances`, `cRTTerrainBaked*`,
  `cRTHitFeedback`, `cRTHitboxes`, `cRTBuffers[]`, `cTLAS`.
- Techniques: **`RTGI_Raytrace`** (payload 16 B, attribute 8 B, recursion 1): raygen `rayGen` /
  `csRTGIInline` (`[numthreads(8,4,1)]` under `RTGI_Inline` with `PassthroughDefines =
  TRACE_RAY_INLINE`), miss `miss`, hit groups 0..14: 0 `chsModel/ahsModel` (alpha test), 1
  `chsModelCutout`, 2 `chsTerrain/ahsTerrain`, 3 `chsInlandWater/ahsInlandWater`, 4 ocean null,
  5 `chsHitbox`, 6 `chsCloth/ahsCloth`, decal table 7 `ahsModelDecal` (albedo blend only), shadow
  table 8 `chsModelShadow/ahsModel`, 9 `chsModelCutout`, 10 `chsTerrainShadow/ahsTerrain`, 11/12
  null, 13 `chsHitbox`, 14 null.
- Algorithm: per traced texel `rayGenImpl`: `denoiseTexel = drID * TRACE_DIVISOR`; jitter offset by
  `pcg3d` when `cRTGIFlags & RAF_USE_RR` (bit 3), else frame counter; bounds check; `SampleRTDiffuseInput`
  reads G-buffer/depth/velocity (and writes RR albedo outputs when `RAF_USE_RR`), `WriteEmptyDenoiseTexel`
  for empty texels (writes 0 radiance pack, viewZ `RT_EMPTY_VIEWZ`, normal/rough, velocity when
  `RTGI_WRITE_VELOCITY`); reconstructs world pos, normal bias `0.001 + min(dist/512,0.1)`, ray bias
  0.05 (+0.1 for plant), cosine-weighted hemisphere `RAYS_PER_PIXEL` samples in `ComputeGI` (max
  `MAX_GI_DISTANCE_WS`); `TraceGI` casts ray (flags skip procedural, cull back faces, quality force
  opaque; mask ALL), miss returns sky intensity at lod 2 (`AMBIENT_GI_FACTOR`); hit path does optional
  decal trace (`PLF_TRACE_DECAL`), re-casts on cutouts, evaluates shading (`ShadeRaytraceHit`) for
  quality 2/3 or the quick ambient+sun approximation for quality 1 (`RT_NO_SECONDARY`:
  `LinearStep(0.5,5.0,dist)` with `cRTGISecondAmbientLightBase` 0.1 → 1, plus sun dot); packs
  `REBLUR_FrontEnd_PackRadianceAndNormHitDist(gi * TRACE_DIVISOR^2, normHitDist)` into `cOutputTex`;
  hit shaders call `AddHitFeedback(instanceID)` (increments `cRTHitFeedback` unless
  `RTGF_VISUALIZE_HIT_FEEDBACK|RTGF_DISABLE_HIT_FEEDBACK` flags are set) and `chsHitbox` increments
  `cRTHitboxes` at `12*iniID` (hit feedback for BLAS/LiPaC).
- `0x1425203c0` runs it through `RTGI_Raytrace` (DispatchRays) for quality 3 and `RTGI_Inline`
  (compute, RayQuery `TraceRayInline` via `Sentence`/inline functions) for quality 1/2 (`flags&4`).

#### `raytrace_ao.fx` (466 lines; loaded when `settings+0x1f5==0`, i.e. RT level 4 or if RTAO were on)

- `MAX_AO_DISTANCE_WS 16.0`; `TEMPORAL_RAYGEN_OFFSETS`; `RT_EMPTY_VIEWZ NRD_FP16_MAX`;
  `cOutputTex` r16f, `cOutputViewZ` r16f, `cOutputPackedNormalRough` rgb10a2; cbuffer `cbRTAO`
  `{float4 cNRDHitDistParams; uint cRTAOFlags; float cRTAOUnused; float cRTAOUnused2..4;}`;
  `RAF_USE_NRD (1<<0)`, `RAF_PLANT_HEURISTIC (1<<1)`; `AOPayload {uint Flags; float Dist;}`.
- Technique `RTAO_Raytrace`: payload 8 B, attribute 8 B, recursion 1; raygen `rayGen` (cosine
  hemisphere `RAYS_PER_PIXEL` rays, ambient occlusion = hit fraction, writes NRD outputs when
  `cRTAOFlags & RAF_USE_NRD`, `cOutputVelocity` when `DENOISE_DIVISOR>1`); hit groups 0 model,
  1 cutout, 2 terrain, 3/4 null, 5 hitbox, 6 cloth (anyhit only). In shipped presets `settings+0x1f4`
  is always 0, so `0x1425203c0` returns before dispatch (`+0x1f4==0 && +0x1f5==0`); the effect is
  loaded at RT level 4 (`+0x1f5=0`) but the pass is gated off (level 4 uses path tracing / disables
  RTGI define). `0x1425e0390` ("CheckForPrecompiledShaders") also loads `raytrace_ao.fx`,
  `raytrace_ao_denoise.fx`, `raytrace_test.fx` at startup for PSO precompilation.

#### `raytrace_reflections.fx` (1,190 lines; loaded by protected `0x14ac73870`; config `rtrefl`)

- Defines at top: `ENABLE_16BIT_TYPES`, `RT_FULL_DIST`, `RT_FAST_SURFACE_EVAL`,
  `AMBIENT/SUN/LOCAL_LIGHT/EMISSIVE_GI_FACTOR 1.0`, `RT_SHADE_SUN`, `RT_SHADE_POINT_LIGHTS`,
  `RT_SHADE_SPOT_LIGHTS`, `RT_SHADE_CHECK_NDOTL 1`, `RT_SHADE_EMISSIVE`, `RT_SHADE_LIGHT_RANGE_FAC
  0.5`, `DECAL_TABLE_OFFSET 7`, `RECAST_RAY_ON_CUTOUT_HIT`, `RT_OPT_FORCE_OPAQUE 0`,
  `MAX_GI_DISTANCE_WS 1024.0`, `INF_T 64000.0`.
- `cbuffer cbRtRefl`: `float4 cNRDHitDistParams; uint cRTReflFlags; float cMinWaterDenoiseRoughness;
  float cMinPlantHeuristicRoughness;` (28 B, engine slot 28). Flag bits (`shared_constants.fxh:93-99`):
  `RTRF_RESPONSIVE_OCEAN 1`, `RTRF_VARIABLE_RATE 2`, `RTRF_NEIGHBOR_WATER_CHECK 4`, `RTRF_DECALS 8`,
  `RTRF_DEBUG_GROUND_MIRROR 16`, `RTRF_USE_NRD 32`, `RTRF_USE_RR 64`. The engine sets `0xF`
  (bits 0–3) in `0x142583d30`, then adds `0x20` (NRD) or `0x40` (RR) (`0x142583f3c/3f45`).
- Resources: `cGBuffer0` (normals), `cDepthTex`, `cGBuffer1`, `cGBuffer2`, `cTransparentMask`,
  `cTransparentDepth`, `globallycoherent RWByteAddressBuffer cRayBuffer` (the `RtReflRayList`),
  outputs `cOutputRadiance` (rgba16f), `cOutputViewZ` (r16f), `cOutputPackedNormalRough` (rgb10a2),
  `cOutputSpecularAlbedo`/`cOutputDiffuseAlbedo` (rgba8), `cOutputHitDistance` (r16f); plus bindless
  RT tables from `constants_raytrace.fxh` (`cTLAS`, instances, terrain/waters, `cRTBuffers[]`).
- Techniques: **`GenerateRays`** (`csGenerateRays`, `[numthreads(8,8,1)]`) writes a compact list of
  pixels that need tracing into `cRayBuffer` using `groupshared gs_Res`: samples depth vs
  `cTransparentDepth`, G-buffer forward/deferred (normal, roughness=1-gloss, metallic, albedo), skips
  background (`depth<=0 || viewZ>5000`), handles water/transparent mask (normal=(0,0,1), roughness
  from mask, `onOcean` if roughness>=0.5 with remap `2r-1`, `matID=2` when
  `RTRF_RESPONSIVE_OCEAN`), writes NRD front-end outputs (`cOutputPackedNormalRough = 
  NRD_FrontEnd_PackNormalAndRoughness`, `cOutputViewZ = viewZ`) when `RTRF_USE_NRD` or RR outputs
  (`cOutputSpecularAlbedo = EnvBRDFApprox2(...)`, `cOutputPackedNormalRough = float4(normal,
  roughness)`, `cOutputHitDistance=0`, `cOutputDiffuseAlbedo=0` on water) when `RTRF_USE_RR`; packs
  empty radiance (`REBLUR_FrontEnd_PackRadianceAndNormHitDist(0,0,true)`). Variable-rate tracing
  (`RTRF_VARIABLE_RATE`): picks 1×1 / 2×2 / 4×4 blocks from roughness (<=0.1 or water or
  metalness>0.4 → full res; <=0.75 → 2; else 4), `InterlockedMin(gs_Res,res)` per 8×8 group, writes
  debug overlay `DEBUG_OVERLAY_REFLECTION_RATE`; non-selected lanes only write the empty outputs.
  Ray list element type `uint` (comment in source shows bit layout x<<17 | y<<3 | ...; actual packing
  in the rest of the file not re-derived).
- **`RTRefl`** (payload 20 B, attribute 8 B, recursion 1): raygen `rayGen` (the file's raygen after
  `csGenerateRays` uses the compact ray list and `ComputeSpecular`/`TraceSpecular`), miss, hit groups
  0 model (`chsModel/ahsModel`), 1 model cutout, 2 terrain, 3/4 null, 5 hitbox, 6 cloth, decal table
  7 `ahsModelDecal`, shadow table 8–14 (model, cutout, terrain, null, null, hitbox, null).
  `SampleReflectionVector`: GGX VNDF hemisphere sampling (`Sample_GGX_VNDF_Hemisphere`), roughness
  squared, TBN from normal, reflected direction; `TraceSpecular` casts with `RAY_FLAG_*` and
  `MAX_GI_DISTANCE_WS 1024`, `traceSky = !onWater`, `lightProbFac = (roughness<=0.2 || onWater) ? 1 :
  8`, plant heuristic when `roughness >= cMinPlantHeuristicRoughness` (0.15), on cutout re-casts
  without terrain (`RECAST_RAY_ON_CUTOUT_HIT`), miss returns sky specular at lod 0 (or black with
  `NRD_FP16_MAX` on water); `ShadeRaytraceHit` lights the hit (sun, point/spot lights, emissive,
  shadow rays via hit groups 8+). Hit shaders evaluate `EvaluateSurfaceFast` (model: textures via
  `cMaterials`/`cRTBuffers`), shade terrain with baked arrays, cloth alpha test, add hit feedback.
- Output pack: `REBLUR_FrontEnd_PackRadianceAndNormHitDist(gi.rgb * blockSize^2, normHitDist, true)`
  into `cOutputRadiance`, `cOutputHitDistance = gi.a`.

#### `raytrace_ao_denoise.fx` (935 lines) and `raytrace_test.fx` (118 lines)

- `raytrace_ao_denoise.fx` is the pre-NRD raster/compute AO denoiser (hierarchy build, temporal blend
  with history, blur, depth-normal copy; techniques `RTAO_Denoise_BuildHierarchyFirstMip/
  OtherMips`, `BlendWithHistory`, `Blur`, `RTAO_CopyDepthNormal`; uses `RAYTRACED_RES_DIVISOR` and
  `RTAO_DENOISE_THREAD_GROUPS_X/Y`). In the installed exe its name is referenced only from
  `0x1425e0390` (`CheckForPrecompiledShaders`, called once at `0x1422b71de` during create), i.e. it is
  precompiled but not dispatched by any readable pass callback; no other use of its file name exists
  in the exe. **INFERRED** legacy/precompile-only, not on the runtime path.
- `raytrace_test.fx` (`cbRaytraceDebug`, technique `RT_TestRaytrace`) is likewise referenced only by
  `0x1425e0390` (precompile) — debug/test only.

### 1.10 How ray-traced results replace SSR / ambient / reflections in lighting

**Global defines (PROVEN in `0x142583590` and `0x142583d30`, plus RENDER-CORE §12.6).** MT_LIGHT's
slot `+0xa8` (`0x142583590`) adds/removes effect definitions via `0x1425daf20(name, sig)`:
`ENABLE_RAYTRACED_REFLECTIONS` (`0x14559c128`, len 28) iff `settings+0x1f3` (call at `0x1425839f8`);
`ENABLE_RTAO` (`0x14559c148`) iff `settings+0x1f4`; `ENABLE_RTGI` (`0x14559c158`) iff `settings+0x1f5`
(call sequence at `0x1425839b0..0x142583b90`); `ENABLE_SSR` (`0x14559c758`) iff `settings+0x1fc`,
`ENABLE_LOCAL_SHADOWS` (`0x14559c740`) iff `settings+0x141`, `SHADOW_VOLUME_DAMAGE` (`0x14559c168`)
iff `settings+0x144`, `DISABLE_*` flags when the corresponding bytes are 0, `ENABLE_AREA_LIGHT`
(`0x145589ef8`) iff `byte[pass+0x148] != 0`. Settings overlap (from `ANNO117-ENGINE-SETTINGS.md`,
writer protected not re-read): any RT level (`+0x1f0`) clears `+0x1ec` (adds `DISABLE_LSAO_SAMPLING`)
and `+0x1ee` (`DISABLE_LSSO_SAMPLING`); level 3 (`+0x1f3`) also clears `+0x1fc` (removes `ENABLE_SSR`).
`model_vat2.fx:48-50` and `model_vat3.fx:43-45` explicitly `#undef ENABLE_RTAO`, `#undef ENABLE_RTGI`,
`#undef ENABLE_RAYTRACED_REFLECTIONS` (those VAT models opt out of RT).

**Reflections (`functions_lighting_base.fxh:626-696`).**
- `SampleReflectionMap(pixelPos)`: `#if ENABLE_SSR` → samples `cReflectMap` with `cLinearClampSampler`
  at `(pixelPos+0.5)/ (GetTextureSize(cReflectMap) << cReflectionDownscale)`; `#elif
  ENABLE_RAYTRACED_REFLECTIONS` → `TEXELFETCH2D(cReflectMap, pixelPos, 0)` (full-res fetch);
  `#else 0`.
- `SampleSpecular`: `envMap = GetAmbientLightSpecular(reflDir, maxLod*roughness)`; if RT reflections
  are **not** defined, `envMap *= specOcclusion` (approximation only when no RT reflections);
  under `ENABLE_SSR || ENABLE_RAYTRACED_REFLECTIONS`, in main pass (`GCF_BACKBUFFER_PASS` bit 6) and
  not `BRDF_FLAG_DISABLE_REFLECTIONS`: compares linear depth with `cReflectTransparentDepth` at
  `pixelPos >> cReflectionDownscale`; if `depth >= transparentDepth`:
  `reflSample = SampleReflectionMap(pixelPos)`; with RT reflections additionally
  `reflSample = REBLUR_BackEnd_UnpackRadianceAndNormHitDist(reflSample); reflSample.a = 1.0;`
  (unpacks packed radiance/normal-hit-distance from `RTReflDenoised`; RR path gives raw radiance
  whose alpha is already 1); `reflSample.a *= (1 - cReflectionsFadeout)`; `specOcclusion = 1-a` (debug
  only); else underwater `reflSample.a=0`. Returns `lerp(envMap, reflSample.rgb, reflSample.a)`.
- Water surfaces (`model_water.fx:380-395`, `water_inland_water.fx:1151-1165`, `water_ocean.fx:620`):
  under `ENABLE_SSR || ENABLE_RAYTRACED_REFLECTIONS` sample `cReflectMap` directly and fade by
  `cReflectionsFadeout`; thus level 3 RT reflections replace SSR and the planar-water reflection target
  (settings `+0x15c/+0x15d` cleared by `0x1422aa7bf`). `cReflectMap` is wired to RT reflection object
  by `0x142582f10` (§1.8).

**Ambient / AO / GI (`functions_lighting_base.fxh:475-605`).** `ComputeAmbientLighting`:
- computes probe/SSAO ambient as before (`SampleAmbientOcclusion`, `lsao`);
- `#if ENABLE_RTAO`: in main pass and not `BRDF_FLAG_DISABLE_AO`, reads
  `rtao = TEXELFETCH2D(cRTDiffuseTex, pixelPos / cRaytraceDiffuseDownscale, 0).r`, combines with
  `inputAO` (`CombineOcclusionFactors`) and mixes with normal AO by `cRaytraceDiffuseFadeout`;
- `#ifndef DISABLE_GLOBAL_ILLUMINATION_PROBES`: adds probe GI;
- `#if ENABLE_RTGI`: in main pass and not `BRDF_FLAG_DISABLE_GI`, samples `rtgiSample` from
  `cRTDiffuseTex` (upscaled by `SampleUpscaleRaytracedLight` when `cRaytraceDiffuseDownscale > 1` and
  not MSAA, using `cRTViewZ`; otherwise `TEXELFETCH2D(cRTDiffuseTex, pixelPos /
  cRaytraceDiffuseDownscale, 0)`); rejects NaN/Inf; `rtgi =
  REBLUR_BackEnd_UnpackRadianceAndNormHitDist(rtgiSample).rgb`; then
  `aoFactor = lerp(rtgiSample.a * inputAO, aoFactor, cRaytraceDiffuseFadeout)`,
  `result.Diffuse = lerp(rtgi * inputAO, result.Diffuse, cRaytraceDiffuseFadeout)`; the `#else`
  multiplies `result.Diffuse *= cNoRTAmbientFactor` (0.7 from ambient config) when RTGI is not
  compiled; then `result.Diffuse *= diffuseColor`.
- `#if (ENABLE_RTAO || ENABLE_RTGI)`: without RT reflections, specular occlusion is approximated by
  `specOcclusion = specOccFac * pow(aoFactor, 2)` (where `specOccFac = cRaytraceDiffuseTraceDivisor^2`
  under `GCF_RAY_RECONSTRUCTION`, 1 otherwise; forced 1 for `BRDF_FLAG_DAMAGE_INTERIOR` or
  `ENABLE_ICON_VISIBILITY`); the comment in source calls it a rough hack for missing RT reflection
  specular occlusion.
- `cRTDiffuseTex` is written by `0x142582f10` from `RTDiffuseDenoised` (NRD) or `RTDiffuseRaw` (RR);
  `cRTViewZ` comes from `RTDiffuseViewZ`. `cRaytraceDiffuseFadeout`/`cReflectionsFadeout` are debug
  fade values from the RT objects' fields (`0x142584e80`/`0x142584ea0`); under normal code fields are
  not written in readable code (likely 0; writer UNKNOWN, §1.13).

### 1.11 Path tracing (Raytracing level 4): MT_PATHTRACE (brief; different manager)

- **Manager id 45 `MT_PATHTRACE`**: common factory `0x1422b5600` case 45 at `0x1422b5f4e`. It first
  calls device `[0x1472e7210]` vtable `+0x108(2)` (`0x1422b5f5d: ff 90 08 01 00 00; 84 c0; 0f 84 c6 02
  00 00`), then allocates **0xF08 bytes** (`0x1422b5f6d: b9 08 0f 00 00 e8 ...`), constructs the path
  tracer and stores it in **`[0x1472e7280]`** (`0x1422b6110: 48 89 1d 69 11 03 05`). If feature 2 is
  false the slot/global stay 0 and the two pass registrations are skipped (see §1.6).
- **Enable/toggle `0x1425aaa80` (634 bytes, PROVEN):** reads `settings+0x7c == 4` and
  `settings+0x13c == 0` (`0x1425aab2b: 75 0e 41 80 b8 3c 01 00 00 00 75 04 b0 01 eb 02 32 c0`), sets
  `byte[pt+0xe9c] = (caller_order ? arg2 : v3)` (1 = on). Also sets flags in `pt+0xe94` (bit 1 from
  upscaler RR conditions; otherwise bits 2 and 0x40000), and when on loads
  **`data/shaders/fx/pathtrace.fx`** (`0x14559e998`, len 28) at `0x1425aab9e` via `0x1425deb40`
  into `pt+0x28`, then calls `0x1425aad40(pt)` and registers three NRD descriptor contexts via
  `0x142464750(pt+0x608, 6, ...)`, `0x142464750(pt+0x8e0, 3, ...)`, `0x142464750(pt+0xbb8, 3, ...)`.
- **Pass handlers:** `Path Tracing` → `0x1425a9210` (3,296 bytes): gates on `pt+0xb8 != 0`,
  `pt+0x28 != 0`, `byte[effect+0x155] != 0`; selects context `pt+0x348` if `pt+0xe94 & 0x400` else
  `pt+0x260`; binds many scene/RT textures to the step (fields `+0xa8..+0x198` etc.), submits the
  path-trace passes; jitter counters read by TAA (`ANNO117-TAA.md` §6.3: 16 subframes × 9 strata =
  144-frame cycle, `pt+0xea8`..`0xeb0`). `Path Tracing Screenshot Accumulation` → `0x1425a7550`
  (1,537 bytes): returns at once unless `pt+0xeac != -1`; binds `pt+0x80` and renderer scene view,
  sets accum counters `+0x208/+0x238/+0x23c`, calls `0x142667b20(pt+0xc0, pt+0xb8)` and dispatches
  pass at `0x1424e9790(pt+0x28, 12)` (marker-less), increments `pt+0xea8`, compares with `pt+0xea4`;
  when done binds output `pt+0x88`, scene views, and per old `data-loading-speed.md` line 418 writes
  `pttest.dds` (not re-verified here; old build).
- `pathtrace.fx` (164,568 bytes) is a full path tracer (ray gen/hit/miss, hdr accumulation, NRD
  denoise) and is outside the MT_RAYTRACE/MT_LIGHT scope; only its load gate and pass identity are
  recorded here.

### 1.12 Hardware vs software; failure behaviour

**Hardware side (PROVEN as API-level calls, implementations protected/UNKNOWN):**
- Device capability query `[0x1472e7210]` vtable `+0x108` with `2` — DXR feature test; gates RT
  manager creation readiness (`0x1425c8231`, `0x1425d663a`) and path tracer existence
  (`0x1422b5f5d`).
- DXR/TLAS/BLAS and ray dispatch operations (protected Fusion HAL targets called from readable code):
  BLAS building/compaction (calls from `0x1425d06e0` to `0x15483b2b0`, `0x14aeeb1e0`, `0x14b0b7ea0`,
  `0x15483ce70`, `0x14b0b2590`; TLAS wrapper `0x142578c50`; build `vt32` = vtable `+0x100` at
  `0x1425d06bb`), DispatchRays (`vt31` = vtable `+0xf8` at `0x1425212b3`/`0x142520b7c`),
  compute inline RayQuery (`0x1423157d0`), NVAPI NRD library objects (protected `0x14ac63d90` etc.),
  `CreateCommittedResource`/typed UAV resources via Fusion/device wrappers.

**Software side (PROVEN):** settings mapping `+0x7c` → `+0x1f0..+0x1f8`
(`0x1422aa410`), manager gating/flags (`0x1425c8200`, `0x1425d6610`, `0x142583d30`, `0x14251e640`),
pass registration/order and per-pass gates (`0x1422aca10`, `0x1425d03b0`, `0x1425d4b40`,
`0x1425203c0`, `0x142520bc0`), buffer/target/RTInfo layout and descriptor binding (`0x1425c97b0`,
`0x14251ed20`, `0x142522820`, `0x142582f10`), defines (`0x142583590`) and all shipped shader
logic (algorithms, hit groups, payloads, packing, NRD front-end calls, lighting integration).

**Failure behaviour (PROVEN where stated, INFERRED otherwise):**
- Feature 2 false or `settings+0x1f0 == 0`: `0x1425c8200` sets `byte[manager+0x40]=0` and creates no
  buffers/effect; `0x1425c8d70` returns 1 (ready/not needed); all RT callbacks and `0x1425c97b0`
  return immediately; no path tracer object. **PROVEN** for the gates and manager fields.
- What the game UI does with `Raytracing` level on a non-DXR GPU (whether it clamps level or hides
  the row) is **UNKNOWN** (not traced; no hardware test run).
- If `settings+0x1f3` were forced while feature 2 is false, the shader define
  `ENABLE_RAYTRACED_REFLECTIONS` would still be added (settings writer is independent), but the RT
  reflection object is never created and `cReflectMap` would be null; `0x142582f10` would bind
  `cReflectMap` to null. Not reachable through shipped presets + normal UI (INFERRED; not tested).
- Level 4 on a DXR-capable machine: `+0x1f5=0/+0x1f3=0/+0x1f4=0`, RT GI/reflections disabled, and
  the MT_PATHTRACE update (`0x1425aaa80`) enables the path tracer when `+0x7c==4 && settings+0x13c==0`
  (i.e. AA level 0/deferred shading; with forward/MSAA AA the path tracer flag is 0). **PROVEN** for
  the flag test; path-tracer visuals not part of this job.

### 1.13 Viewer status and gaps (read-only check)

Read-only scan of `rust/`, `app/` on 2026-12-27:

- **No ray tracing anywhere in the viewer.** Grep for `raytrac|ray_trac|DXR|TLAS|BLAS|acceleration
  structure|VK_KHR_ray|NV_ray|rtx` over `rust/` and `app/` finds only:
  - `rust/app/src/desk/graphics.rs:78-82`: the Graphics menu explains the `Raytracing` row with
    `"This program has no ray tracing."` (test at `graphics.rs:532`). The viewer does not read or
    model the engine's Raytracing level (`settings+0x7c` → `+0x1f0..+0x1f8`) at all; a search for
    `Raytracing` in `rust/files` has no hit (the quality/options reader has no RT consumer).
  - `rust/render/src/poses.rs:5` only mentions `functions_raytrace_model.fxh` as the shipped shader
    source of pose formulas; `rust/research/src/named.rs:356` is a GPU-name string test.
- **Renderer is OpenGL forward rasterisation with hand-written GLSL** (`rust/render/src/renderer.rs`,
  `rust/render/shaders/scene.frag` 2,639 lines), not the D3D12 bindless/deferred engine:
  - Ambient: `scene.frag` uses sky/environment cubes (`u_env_diffuse`, `u_env_specular`), a 3D probe
    volume (`u_probe`, `probes.rs`: occlusion darkening, reflected-direction occlusion, bounced light),
    SSAO (`u_ssao`), contact/sun/lamp shadows. No `cRTDiffuseTex`, no `ENABLE_RTGI`/`ENABLE_RTAO`
    path, no NRD, no `RTDiffuseRaw/Denoised/ViewZ` targets, no `0x1425c97b0`-style instance/RTInfo
    upload.
  - Reflections: water and polished-wall SSRP mirror from job 120 (`mirror.rs`, `mirror_117*.glsl`
    feeding `u_water_mirror`/`u_wall_mirror`), plus environment specular cube when no mirror. No
    `cReflectMap` RT target, no `RTReflRaw/RTReflDenoised/RTSpecularAlbedo/HitDist/ViewZ`,
    no `ENABLE_RAYTRACED_REFLECTIONS` branch, no `REBLUR_BackEnd_UnpackRadianceAndNormHitDist`.
  - No acceleration structures: no BLAS/TLAS build, no `raytrace_mesh_build.fx` vertex conversion or
    TLAS-instance passes, no hit feedback (`cRTHitFeedback`/`cRTHitboxes`) or LiPaC model-LOD
    downgrade loop, no `raytrace_gi.fx`/`raytrace_ao.fx`/`raytrace_reflections.fx`/`pathtrace.fx`.
- **What the game shows that the preview lacks** (the job's symptom): on a DXR GPU with Raytracing
  level 1/2/3, the game replaces the normal ambient/probe contribution with ray-traced diffuse GI
  (and at level 3 also replaces SSR/planar water reflection with ray-traced reflections, including
  off-screen geometry, terrain, models, cloth, inland water and glass/mirror surfaces) plus
  specular occlusion from traced AO/GI. The viewer's SSR mirror only reflects what is on screen and
  only for pixels in its mirror/corner-shade passes; the environment/probe ambient stays non-traced,
  so no bounced colour from off-screen buildings/terrain, no accurate contact darkening in corners
  from traced GI, and no real reflections where SSR misses (off-screen, rough surfaces, foliage).
  A ray-traced implementation also needs the acceleration structure path (MT_RAYTRACE) and
  DXR-capable backend; OpenGL/GLSL cannot bind the shipped `.fxo` ray-tracing shaders directly.
- **What is already reusable:** the viewer already has the shader *inputs* the RT shaders need
  (normals, albedo/gloss/material data, depth, camera matrices, sky cube, terrain height/tint, probe
  volume) and a D3D12 path exists elsewhere in the project for some passes, but not for RT. Any
  future implementation must be driven by the engine rules proven here (settings +0x1f0..+0x1f8,
  flags, target formats, shader packing, NRD/RR branch, `cRaytraceDiffuse*` values) rather than
  typed approximations.

### 1.14 Residual UNKNOWNs and Protected targets (`>= 0x1478ed000`, not inspected)

**Protected targets called from readable code (recorded UNKNOWN, never read):**
- `0x14ac73870` — called at `0x142583fa9` with the 1048-byte RT reflection object; loads
  `data/shaders/fx/raytrace_reflections.fx` (per `ANNO117-NAMES-FILES.md` line 1403), creates its
  effect/listener (also calls `0x14253f920` at `0x14ac738fa`). Its effect define vector / listener
  setup and why `RTReflNormalRough` is format 28 in the RR path (see §1.8) are inside it: UNKNOWN.
- `0x14aed1080` — vtable `+0xb0` target (`0x1425cadc0`); calls readable `0x1425caa70` which resets
  and rebuilds the RT manager (`0x1425c8dd0`, `0x1425c7f30`, `0x1425c7640`, `0x1425c8200`).
- `0x14ae3e4d0` — MT_LIGHT settings-changed hook target (calls `0x142583d30`); `0x14ae3b910` —
  MT_LIGHT ctor target; `0x14a1e7bf0` / `0x14a079c20` / Lighting/Raytracing writers (values for
  `+0x1ec/+0x1ee/+0x1fc` overlap taken from `ANNO117-ENGINE-SETTINGS.md`, not re-read).
- Fusion HAL/D3D12 targets called from readable code: `0x15483b2b0`, `0x14aeeb1e0`, `0x14b0b7ea0`,
  `0x15483ce70`, `0x14b0b2590` (BLAS build/compact in `0x1425d06e0`), `0x14aef4910`/`0x14aef45d0`/
  `0x14aee0b60` (box/acceleration objects in `0x1425c8200`), `0x14aed3390` (release TLAS), `0x14ae0e6b0`
  (TLAS slot), `0x14aedf050` (secondary interface slot 1), `0x14ac63d90` (NRD/denoiser context init),
  `0x14a9d4230` (NRD target recreate), `0x14a9f61d0` (effect/binding helper), `0x14a9584a0` (define
  record ctor), `0x154840550` (RT reset helper), `0x14aef0f70` (RT buffer growth), `0x14ae...` etc.
- `0x14ae42880` (ambient config reader whose name strings `RTGIEndLight`/`NoRTAmbientFactor` are in
  the names index; treated as Protected/UNKNOWN here, no offsets or values are taken from it —
  `RTGIEndLight`/`NoRTAmbientFactor` defaults cited above come only from shipped/config docs and
  readable callers).

**Open questions (readable code or data still not decoded):**
1. `0x1425d06e0`: the four marker groups and the helper call graph are proven, but the line-by-line
   composition of BLAS descriptors, compaction/transfer queues and HAL call arguments inside
   `0x1425d2920`/`0x1425d2580`/`0x1425d2ed0`/`0x1425cc540` is not decoded. `0x1425d23c0`,
   `0x1425cf...` cleanup helpers were only read at summary level.
2. `0x1425d03b0`/`0x1425d4b40` helper `0x142668670`/`0x1426688a0`/`0x142668db0`/`0x142669260`
   and the async readback `0x1449896d0` are understood by role/signature, not decoded internally.
3. `0x142465080` NRD/ReBLUR runtime: which exact NRD passes/descriptors are issued and how the
   `rtgi+0x160`/`rtrefl+0x140` object maps to NRD passes is not decoded (readable function, 3,163 B;
   third-party NRD internals).
4. Writer/meaning of RT config fields `rtgi+0x18`, `rtrefl+0x124` (debug fade, likely 0), `+0x1cc..
   +0x1d4` other cNRDHitDistParams components, `+0x3e0` in the RR path (only stored in the non-RR
   branch of `0x14251e640`; its value in RR path was not written by readable code), `+0x200/+0x1e0/
   +0x1e4/+0x226/+0x227/+0x3ac/+0x214` consumers (some only used by protected NRD/effect code).
   Byte `[manager+0xe76]` (selects 4 vs 8 in build-info) has no writer found in readable code.
5. Meaning of flags `+0x1f1`/`+0x1f2` (manager copies to `+0xe7f/+0xe80`; also set in `0x1425d6610`
   when `ctx+0x81 & 2`), and consumers of manager bytes `+0xe5c/+0xe64/+0xe68/+0xe6c/+0xe70/+0xe74/
   +0xe77..+0xe84/+0xe88`; only their writes are proven.
6. `0x1425c8200` field `+0x108` initial 1 (recreate TLAS flag), `+0x98/+0x88/+0xa0` inputs to
   `0x1425cf5a0`, exact resource formats `RTBuildOps` (format word `0x42`) and `RTOutBLASCommand`
   (`0x141`), and the D3D12 descriptor field meanings of `0x1425d4920`/`0x14251f370` beyond names/
   sizes/strides.
7. Exact runtime pass byte order at `engine+0x270..+0x278` (not re-decoded here; RENDER-CORE §1.2/1.4
   has the registration groups and stage markers). Whether `Read back Raytrace Hit Feedback` runs
   before or after `Build TLAS` in the byte list is not re-derived; pass ids are 1 (with GUI/clear
   passes) and 0x15 respectively.
8. Whether RR path uses a different shader variant for `cOutputPackedNormalRough` (the format-28 vs
   format-33 difference and the `raytrace_reflections.fx` declared `rgb10a2` cannot both be literal;
   one of them must be remapped in the protected effect setup `0x14ac73870` or the `RWTEX_FORMAT`
   annotation is not enforced in the Fusion D3D12 binding — UNKNOWN). Also `RTReflNormalRough` RR
   path at `+0x20` vs `+0x10`/`+0x18` NRD fields.
9. Exact semantics of `vt32` (vtable `+0x100`), `vt31` (`+0xf8`), `vt39/vt53/vt59/vt2/vt9/vt21/vt59`
   (Fusion context methods: build AS, dispatch rays, bind SRV/UAV/cbuffer, copy/barriers) — inferred
   from argument shapes and names, method bodies are protected/unknown. `0x1423157d0` inline dispatch
   wrapper body (18 insns) not traced into its target.
10. Hardware fallback behaviour and UI clamping for Raytracing level without DXR (not tested).
11. Path tracing (`pathtrace.fx`, `0x1425a9210`, `0x1425a7550`, `0x1425aaa80`, `0x1425aad40`, `pttest.dds`)
    is only identified/gated here; it is a large separate subsystem (MT_PATHTRACE) and not decoded
    end to end.
12. `raytrace_ao_denoise.fx` and `raytrace_test.fx`: confirmed precompiled by `0x1425e0390`, no runtime
    dispatch found in readable callbacks; whether protected code dispatches them at runtime is
    UNKNOWN (INFERRED legacy/test only).

### 1.15 Quick reproduction (tools in this repo)

```powershell
tools\dev\anno_research.exe both about 0x1425c7640               # ctor, callers, notes
tools\dev\anno_research.exe 117 short 0x1425c7640                # ctor fields
tools\dev\anno_research.exe 117 slots 0x145595b88 60             # vtable
tools\dev\anno_research.exe 117 short 0x1425c8200                # gated init + resources + effect
tools\dev\anno_research.exe 117 short 0x1425c97b0                # RT Prepare (descriptors, RTInfo)
tools\dev\anno_research.exe 117 short 0x1425d03b0                # Build TLAS callback
tools\dev\anno_research.exe 117 short 0x1425d06e0                # Mesh/Animate/Cloth/Terrain BLASes
tools\dev\anno_research.exe 117 short 0x1425cfd10                # GPU instance/TLAS updates
tools\dev\anno_research.exe 117 short 0x1425d4b40                # Read back hit feedback
tools\dev\anno_research.exe 117 short 0x1425203c0                # Raytrace AO/GI
tools\dev\anno_research.exe 117 short 0x142520bc0                # Raytrace Reflections
tools\dev\anno_research.exe 117 short 0x142583d30                # RT object creation in MT_LIGHT
tools\dev\anno_research.exe 117 short 0x14251e640                # RTGI quality/flags/defines
tools\dev\anno_research.exe 117 short 0x14251ed20                # RTDiffuse targets
tools\dev\anno_research.exe 117 short 0x142522820                # RTRefl targets
tools\dev\anno_research.exe 117 short 0x142582f10                # cRTDiffuseTex/cReflectMap wiring
tools\dev\anno_research.exe 117 short 0x142583590                # ENABLE_RAYTRACED_REFLECTIONS/RTAO/RTGI
tools\dev\anno_research.exe 117 short 0x1425aaa80                # path-trace switch (level 4)
tools\dev\anno_research.exe 117 bytes 0x1422aa5ca 0x110          # settings level -> +0x1f0..+0x1f8
tools\dev\anno_research.exe 117 text "Raytrace AO/GI"            # registration sites
```

Shipped shaders read (extracted archive, `data/shaders/`): `fx/raytrace_mesh_build.fx`,
`fx/raytrace_gi.fx`, `fx/raytrace_ao.fx`, `fx/raytrace_reflections.fx`, `fx/raytrace_ao_denoise.fx`,
`fx/raytrace_test.fx`, `fx/pathtrace.fx`, `include/constants_raytrace.fxh`,
`include/shared_raytrace.fxh`, `include/functions_raytrace_*.fxh`, `include/functions_lighting_base.fxh`,
`include/constants.fxh`, `include/shared_constants.fxh`, `fx/model_water.fx`,
`fx/water_inland_water.fx`, `fx/water_ocean.fx`.
