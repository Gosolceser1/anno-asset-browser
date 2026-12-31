# ENGINE-117-RENDER-CORE — the Anno 117 render frame, pass registry, culling, streaming and submission

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [0. Short answer table](#0-short-answer-table)
- [1. The frame structure](#1-the-frame-structure)
- [2. Culling and LOD](#2-culling-and-lod)
- [3. Streaming and residency](#3-streaming-and-residency)
- [4. Draw submission](#4-draw-submission)
- [5. What contradicts "117 is 1800 with a deferred terrain pass"](#5-what-contradicts-117-is-1800-with-a-deferred-terrain-pass)
- [6. Viewer implications — what a 117 renderer must do differently](#6-viewer-implications--what-a-117-renderer-must-do-differently)
- [7. Reproduce](#7-reproduce)
- [8. What could NOT be established, and what was tried](#8-what-could-not-be-established-and-what-was-tried)
- [9. Evidence index (one line per finding)](#9-evidence-index-one-line-per-finding)
- [10. MT_MATERIAL: CMaterialManager / CMaterialManagerFS, the 23 `.fxm` blueprints and how components/options reach shaders (job 114, 2026-12-27, installed exe + shipped files)](#10-mt_material-cmaterialmanager--cmaterialmanagerfs-the-23-fxm-blueprints-and-how-componentsoptions-reach-shaders-job-114-2026-12-27-installed-exe--shipped-files)
- [11. MT_DECAL: CDecalManager, the DECAL config and render objects (job 93, 2026-12-27, installed exe + shipped data)](#11-mt_decal-cdecalmanager-the-decal-config-and-render-objects-job-93-2026-12-27-installed-exe--shipped-data)
- [12. MT_LIGHT screen-space reflections (job 120, 2026-12-27, installed exe + shipped shader) **[Job 238 confirmed 2026-12-30: `cHiZBuffer` = packed max-reversed-Z depth pyramid `"HiZ Max Texture"` (`renderer+0x948`), atlas `(3w/4)×(h/2)`, built by pass 0x16 "Hierarchical Z Generation" `0x1426531d0` using `depth_occlusion.fx`; SSR pass `0x142525300`; terrain `RaymarchTerrain` fallback in `functions_terrain.fxh:908-1020`; see `shared/fixes/rendering-and-materials.md` Job 238.]**](#12-mt_light-screen-space-reflections-job-120-2026-12-27-installed-exe--shipped-shader-job-238-confirmed-2026-12-30-chizbuffer--packed-max-reversed-z-depth-pyramid-hiz-max-texture-renderer0x948-atlas-3w4h2-built-by-pass-0x16-hierarchical-z-generation-0x1426531d0-using-depth_occlusionfx-ssr-pass-0x142525300-terrain-raymarchterrain-fallback-in-functions_terrainfxh908-1020-see-sharedfixesrendering-and-materialsmd-job-238)
- [13. Hand-over of a finished picture to the screen (v-sync, job 58, 2026-12-27, installed exe)](#13-hand-over-of-a-finished-picture-to-the-screen-v-sync-job-58-2026-12-27-installed-exe)
- [14. Job 59 (2026-12-27): the time of a frame and the FPS limit (Anno 117, PROVEN in installed exe)](#14-job-59-2026-12-27-the-time-of-a-frame-and-the-fps-limit-anno-117-proven-in-installed-exe)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/render/src/renderer.rs`, `rust/render/src/mirror.rs`.

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> Brought over on 2026-12-25 from `IslandEditor-Old/Old docs/anno117/ENGINE-117-RENDER-CORE.md`. Older than the engine maps: a lead, to be proven in the exe or the shipped files before it is used.

Game: 117        Topic: engine
Status: current
Last verified: 2026-11-14
Supersedes: -        Superseded by: -

**Date:** 2026-11-14. **Game:** Anno 117, `Bin\Win64\Anno117.exe` (396,163,064 B, image base
`0x140000000`, sha256 `7a95636a8c8818e3e9be25d08753cc84ce64221e862f8f54a26afc4013493e6f`).
**Project:** `ghproj_117` — `ghidra.ps1 --game 117 info` verdict `OK`, `functions 208384`,
`instructions 0` (no pre-analysis), `strings 1359` defined, so every decompile below was made
**on demand** and every function boundary was resolved through `.pdata`
(`python -I tools\annore\pe_unwind.py <exe> <rva>`) before it was called a function.

Nothing under `src\` was modified, and no file under `tools\annore\` was edited; the only writes were
this document and the two tables next to it:
audit/pass-registry-117.csv (`audit/pass-registry-117.csv`, not in this project) (the 162 registrations) and
audit/pass-impl-117.csv (`audit/pass-impl-117.csv`, not in this project) (the same rows joined to their thunk,
implementation target and variant, §1.2c). (The Ghidra install in
`tools\Ghidra_12.3-DEV_2026-11-24` — then `tools\ghidra_12.2_PUBLIC` — may have written its own
language cache/lock files, e.g. `x86-64.sla.lock`, as
it always does when a processor module is used.) No game was launched, no debugger attached, no
`ReadProcessMemory`. Scratch artefacts (decompiled bodies, disassemblies, the parsed registration
table, the decoded thunk list) are in `%TEMP%\re117\`.

This document is the 117 counterpart of
ENGINE-PERFORMANCE-2026-11-13.md (`../audit/ENGINE-PERFORMANCE-2026-11-13.md`, not in this project) (1800). It does **not**
re-derive anything about 1800; every 1800 address below is quoted from that document and marked
*ADOPTED*.

Confidence labels are those of [RULES.md](../../../shared/rules/RULES.md): **CONFIRMED** = the instruction (or the
shipped string/data) proves it and a second method agrees; **INFERRED** = read from proven
instructions but a branch, caller or consumer was not observed; **NOT FOUND** = searched, and the
search is listed in §8.

### Verification status of the claims in this document

RULES rule 1 requires an instruction, not pseudo-C. These claims were checked with
`ghidra.ps1 verify` / `disasm` and the instructions are quoted at each site:

| claim | verified by |
|---|---|
| pass dispatch = byte list at `engine+0x270` + `vtable+0x18` | `verify 0x1422b67b0` (`0x1422b694f…0x1422b6987`) |
| registration argument roles (pass id / MT slot) | `disasm 0x1422b2700 0x1422b27d0` |
| frame stage markers and their order | `hex 0x1455c79e0` + the six `LEA RDX,[…]` sites |
| `BeginFrame` MT-slot loops, `engine+0x240` loop | `verify 0x1422b6180` |
| "at most 3 mesh-cluster loads in flight" | `verify 0x1423e73b0` (`1423e73fc CMP dword ptr [RSI+0x2c],0x3`) |
| visibility-tree stride and visitor slots | `verify 0x14a813540` |
| LOD constants 2,304,000 / 1200 / 512 | `const 0x14638cf10 0x14638cde8 0x14638cd9c` |
| texture residency budget | `verify 0x1423fd460` (instruction list in §3.5) |
| geometry submit call | `verify 0x1424384a0` (`1424388ae CALL qword ptr [RAX + 0x58]`) |
| per-kind container scaling `(kind+0x46)*0x10` | `verify 0x142432860` (`142432891 LEA`, `142432895 SHL`) |
| `Terrain Shadow` gate | `disasm 0x1423ef9b0` (instruction list in §4.5) |

The following are **decompiled-body only** — the decompiler's reading of P-code — and are labelled
that way where they appear: the six rows of the tiled-resolve table (§1.5b), the cluster-tree record
stride and field offsets (§3.1), the 0x30-byte record's field order (§1.2), the resolve work-item model
(§1.5b), the five-slice loop and the meanings of the `0x198`/`0x1a8`/`0xe0`/`0xe8` slots, the
object-container node layout and the per-node emit of the shadow pass (§4.5), the `settings+0xe8` /
`settings+0x1dc` offsets in §2.4b, and the record walk
inside the emit (§4.4). The `Terrain Shadow` container
offset that was previously written as `+0x4b0` is **withdrawn** — the instructions do not contain it
(§4.5).

Function-entry claims follow RULES rule 2: every address called a function was resolved with
`pe_unwind.py` (`.pdata`) or is the target of a `CALL`/`JMP`. A random sample of 15 of the 94 thunk
targets gives **14 `.pdata` begins**; the fifteenth (`0x14230bd30`) has **no `RUNTIME_FUNCTION`**, i.e.
it is an entry reached by tail jump without unwind data, not a mid-function address on the evidence
available.

---

## 0. Short answer table

| question | answer | confidence |
|---|---|---|
| **frame structure** | `CRenderEngine::BeginFrame` walks a **49-entry `MT_*` slot array** at `engine+0x90`; the pass dispatch itself is in `CRenderEngine::ExecuteRenderPasses`, which **`CRenderInterface::EndFrame` calls** (`1422c928f`), walking a **byte array of pass indices** at `engine+0x270..+0x278` and calling `pass->vtable[0x18]`. The ordered stage markers inside it are `PRERENDER (Main)` → one `PRERENDER: <MT_…>` per slot → `EXECUTE_RENDER_PASSES` → `POST_RENDER` → `RESET` → `PRESENT`. 162 `(pass, MT)` bindings are registered once at `0x1422a9fa0` over **29 pass ids**, and each binding carries its own **variant thunk** into one of **94 implementations** (§1.2c). | **CONFIRMED** |
| **culling** | CPU: `rd3d::CVisibilityTree::ForAllObjects` (0x14a813540) walks 0x50-byte nodes and calls a visitor per object. GPU: `model_culler.fx` (`ModelGPUCull_*`, `MODEL_CULLER_THREAD_GROUPS_X`), a **terrain-shadow cull** result buffer + draw args, and grass indirect draw args. | CONFIRMED (existence and shape); **the per-node terrain predicate is NOT FOUND** |
| **LOD** | **117 has its own projected-size predicate, not 1800's — see §2.4c (correction, 2026-11-15).** `FUN_1423ed940` (the cluster-tree descent) accepts a cluster when `P <= 1.0` or `level == 0`, and adds an **expand arm at `P >= 2.0`**. `P = (error / (max(0.001, d) · 2tan(fov/2))) / K`, with `K = 2^bias · 512 / h`, `h` shrunk by `sqrt(factor·2,304,000 / area)` and floored at **1200** (`FUN_1423eeef0`, `FUN_1423ef0b0`, `FUN_1423ef120`; constants `2304000.0` `0x14638cf10`, `1200.0` `0x14638cde8`, `512.0` `0x14638cd9c`). Level ladder from `island+0xd0` (min) / `+0xd4` (max), resolution `baseRes << level`. | **CONFIRMED** (predicate) / **INFERRED** (the 0.5/0.125 output scale and the `[0x14735b590]+0x160` multiplier) |
| **streaming** | the terrain streaming unit is a **mesh cluster** (`CTerrainMeshClusterTree::LoadMeshCluster(uint,uint,uint,bool,bool)`), with **at most 3 loads in flight** (`0x1423e73fc CMP dword ptr [RSI+0x2c],0x3`); textures use `CStreamedTexture` / `StreamedPage`. The texture residency budget **does** exist but is per-tier and computed: `rd3d::CTextureStreaming::UpdateEngineSettings` (`FUN_1423fd460`) sets `{0x600,0x28a,500}[tier] × 1 MiB` = **1536 / 650 / 500 MiB** into `streaming+0x148` (plus a 250 MiB reduction mode and an above-8 GiB allowance); 1800's literal `0x5000000` compare shape is absent. | 3-in-flight CONFIRMED; **texture budget CONFIRMED**, mesh budget absent |
| **batching / submission** | instance buffers (`cModelInstanceDataBuffer`, `cInstanceDataBuffer`, `cModelGPUCulledInstanceData`) + GPU produce draw args (`cDrawArgs`, `ModelGPUCull_DrawArgs`) consumed by `ExecuteIndirect`; bindless material tables (`CreateBindlessMaterialTables`). The submit site is now known: **one indirect call `[ctx+0x58]` per instance record**, `ctx` = a thread-local render context (§4.4). The **CPU merge key was not found** — 117 has no `OptimizeProps` analogue by name; and the concrete D3D12 primitive behind `[ctx+0x58]` is UNKNOWN. | indirect path + submit site CONFIRMED; **merge key and primitive UNKNOWN** |
| **deferred terrain** | **there is no `psTerrainDeferred` in the 117 binary.** Terrain is one of several `MT_` types with three registered variants — `Terrain (G-Buffer)`, `Terrain (Forward PreZ)`, `Terrain (forward)` — plus `Terrain Depth (G-Buffer)`; the resolve is **tiled and clustered** deferred shading (`Prepare Tiled Deferred Shading` → `Deferred Shading` → `Bind aliased MRT after Deferred Shading`), with a **16×16 tile grid** (`(w+0xf)>>4`, `0x14264c09f`), a dispatch at `[ctx+0xe8]` in a 5-slice loop, and a **non-tiled fallback** (`FUN_1424fb720`) chosen by `[0x14735b640]+0xbf0 & 1` (§1.5b). | **CONFIRMED** |

The one-sentence version: **117 is not 1800 with a deferred terrain pass.** It is a 49-slot
"render type" machine with 29 pass implementations, three geometry paths (G-Buffer, Forward-PreZ,
forward), a tiled + clustered deferred resolve, GPU culling with indirect submission, hi-Z,
raytracing passes and bindless materials. §5 lists the contradictions item by item.

---

## 1. The frame structure

### 1.1 The singleton and the entry points

The render engine is one global object:

```
1422b67c9  MOV RDI,qword ptr [0x1474f54b8]      ; in CRenderEngine::ExecuteRenderPasses
1422b61a7  MOV RSI,qword ptr [0x1474f54b8]      ; in CRenderEngine::BeginFrame
```

`0x1474f54b8` is read at the top of `CRenderEngine::BeginFrame` (`1422b61a7`) and of
`CRenderEngine::ExecuteRenderPasses` (`1422b67c9`), and `CRenderInterface::BeginFrame` writes
through it (`lRam00000001474f54b8 + 0x218`, decompiled body). The device object it is paired with is
`[0x14735b558]` (`1422b61cf`, `1422b6373`). **CONFIRMED** (instruction + the same global in three
functions).

The 117 engine's own log names for this layer — every one is an ASCII string in `.tls$`, found with
`ghidra.ps1 --game 117 find rd3d` (176 matches) and cited here by address:

| address | string | role |
|---|---|---|
| `0x1455c7c68` | `rd3d::CRenderEngine::Create` | construction |
| `0x1455c7aa8` | `rd3d::CRenderEngine::BeginFrame` | per-frame begin |
| `0x1455c7b90` | `rd3d::CRenderEngine::PrepareNextFramePass` | frame/pass pacing gate |
| `0x1455c76c8` | `rd3d::CRenderEngine::DefineRenderPassIO` | per-pass resource IO declaration |
| `0x1455c78a0` | `rd3d::CRenderEngine::UpdateEngineSettings` | settings |
| `0x1455c8a98` | `rd3d::CRenderInterface::EndFrame` | interface end |
| `0x1455c8d40` | `rd3d::CRenderInterface::BeginFrame` | interface begin |

There is **no `ExecutePassList` string in 117** (`find ExecutePassList` → 0 hits over the inventory's
133,132 strings). The equivalent marker is `EXECUTE_RENDER_PASSES` (`0x1455c7a28`, UTF-16), see §1.3.

One more entry-point fact, because it is where the engine's settings come from: `FUN_1422b8360`
(called from `CRenderEngine::Create`) selects one of **two shipped engine-settings documents** by a
boolean — `data/base/config/engine/enginesettings/default.xml` (UTF-16 at `0x1455c7900`) when the
flag is 0, `…/enginesettings/extended.xml` (UTF-16 at `0x1455c7970`) otherwise — records the flag
into bit 2 of `engine+0x81` (`*(byte*)(param_4+0x81) = … & 0xfb | flag << 2`) and loads it with
`FUN_140395120(engine, 0, <path>, …, flag + 0x32)`. **CONFIRMED** for the two paths and the bit; the
`0x32 + flag` argument and whether both documents are actually present in `maindata` are **not**
established here.

The call chain, each arrow confirmed by a byte-scan caller (`ghidra.ps1 callers`):

```
CRenderInterface::BeginFrame  0x1422c8890
  -> CRenderEngine::PrepareNextFramePass 0x1422b5b50      (gate; 0 -> fastfail path)
  -> CRenderEngine::BeginFrame 0x1422b6180                (1422c898a <- 1422c8890)
CRenderInterface::EndFrame    0x1422c8c20
  -> CRenderEngine::ExecuteRenderPasses 0x1422b67b0        (1422c928f <- 1422c8c20)
```

**The passes are executed from `EndFrame`, not from `BeginFrame`.** `BeginFrame` sets up the per-MT
slots; the byte-list dispatch of §1.3 runs later, inside `EndFrame`
(`1422c928f <- 0x1422c8c20`, byte-scan caller), and the whole marker sequence of §1.4 — including
`PRESENT` — is inside `ExecuteRenderPasses`. That is why the first marker is `PRERENDER`: the engine
prepares and walks the pass list for the frame it is about to present while it holds the current
frame's state. **CONFIRMED** for the call edge; **INFERRED** for the "prepare-next / present-current"
reading of it (the double-buffered state itself was not mapped).

`CRenderInterface::BeginFrame` failure path (decompiled body): when `FUN_1422b5b50` returns 0 it
executes `uRam0000000000000000 = 0xc; func_0x000144f94854();` then `swi(3)` — a deliberate
`__fastfail(0xc)`-shaped abort, i.e. **the engine treats "no pass prepared" as fatal**. Marked
INFERRED for the exact intrinsic (`func_` = call through an unanalysed thunk).

### 1.2 The pass registry: 162 `(pass, MT)` bindings over 29 pass implementations

`0x1422a9fa0` (`.pdata begin=0x22a9fa0 end=0x22ab7de`) is one function consisting almost entirely of
**162 calls to `FUN_1422b2700`**. `ghidra.ps1 --game 117 callargs 0x1422a9fa0 0x1422b2700` prints
`162 call site(s)`. One caller: `0x1422b4311` inside `FUN_1422b38a0` (byte-scan caller) — i.e. it
runs once on the render-engine create path, not per frame.

Each call site loads five values. The instruction-level shape (read out of the disassembly of the
first four sites, `0x1422a9fbe..0x1422aa059`):

```
1422a9fbe  LEA RAX,[0x1455c6da8]          ; -> stack arg 5 : the pass's log name
1422a9fcd  LEA R9,[0x1422ab7e0]           ; -> arg 4      : a per-binding descriptor blob
1422a9fd4  MOV R8B,0xf                    ; -> arg 3      : MT slot  (see below)
1422a9fdc  MOV DL,0x10                    ; -> arg 2      : pass id
1422a9fd7  MOV qword ptr [RSP+0x20],RAX
1422a9fe1  CALL 0x1422b2700
```

and the callee's use of the two byte arguments, instruction by instruction
(`ghidra.ps1 --game 117 disasm 0x1422b2700 0x1422b27d0`):

```
1422b270d  MOV RAX,qword ptr [RCX + 0x260]        ; RCX = engine
1422b2717  SUB RAX,qword ptr [RCX + 0x258]
1422b2721  SAR RAX,0x3                            ; passCount = len(engine+0x258)
1422b2725  MOVZX ESI,DL                           ; ESI = arg2  (pass id)
1422b2728  MOVZX EDI,R8B                          ; EDI = arg3  (MT slot)
1422b272c  CMP RSI,RAX / JNC exit                 ; pass id bounds-checked against the vector
1422b273a  LEA RBX,[RCX + 0x228]                  ; a second vector, also indexed by the pass id
1422b2766  CMP qword ptr [RAX + RSI*0x8],0x0      ; lazily allocate {begin,end,cap} (0x18 B) per pass
1422b278b  MOV RAX,qword ptr [RBP + 0x258]
1422b2792  MOV R14,qword ptr [RAX + RSI*0x8]      ; R14 = the pass object for this id
1422b27a6  MOV RAX,qword ptr [RCX] / 1422b27ad CMP RAX,RDX   ; walk a 0x30-byte record list
1422b27b2  CMP byte ptr [RAX],DIL                 ; compare the record's BYTE 0 with the MT slot
1422b27b7  ADD RAX,0x30                           ; record stride 0x30
1422b27cd  MOV RCX,qword ptr [RBP + RDI*0x8 + 0x90]   ; the MT slot object
```

so: **arg2 = pass id into the pass-object vector at `engine+0x258`** (29 distinct values,
`0x01..0x1d`), **arg3 = the `MT_` slot index into `engine+0x90`** (27 distinct values used of 49),
**arg5 = the pass's logged name**, and each `(pass id, MT)` pair appends one **0x30-byte record**
into the per-pass list at `engine+0x228[passId]`; the record's **byte 0 is the MT slot** (that is
the field the lookup compares, `1422b27b2`), and the decompiled append writes `{MT byte, arg6,
created object, flag, name-arg, …}` into it — the field *order* beyond byte 0 is **INFERRED** from
the decompiled stores, only the stride (0x30) and byte 0 are instructions.
**CONFIRMED** for the argument roles (bounds check on one, unbounded array index on the other, and
the byte-compare on the record).

The 49-entry slot array at `engine+0x90` is identified by its label table
`0x1455cf9b0..0x1455cfb38` (49 × 8 B, `ghidra.ps1 --game 117 ptrstr 0x1455cf9b0 49`):

```
MT_COMMAND MT_STATISTICS MT_BUFFER MT_TEXTURE MT_SHADER MT_MATERIAL MT_CONSTANTS MT_RAYTRACE
MT_SESSION MT_LIGHT MT_CAMERA MT_SCENE MT_SHADOW MT_PHYSICS MT_PARTICLE MT_MODEL MT_PROP MT_CLOTH
MT_COLLISION MT_DECAL MT_GHOST MT_DEBUG MT_CONFIG MT_AMBIENT MT_SSAO MT_PROBEGRID MT_SPRITE
MT_TERRAIN MT_SPLINE MT_STREET MT_WATER MT_INLANDWATER MT_SKY MT_BORDERLINE MT_MISC MT_ENVIRONMENT
MT_UNDISCOVERED MT_DISTANCECLUSTER MT_POSTEFFECT MT_GUI MT_HOUDINI MT_SIMPLYGON MT_LOCALSHADOW
MT_PROTOTYPE MT_PHOENIX MT_PATHTRACE MT_ANIMATION MT_POLYGON MT_GRADIENT_CIRCLE
```

**The `MT_` slot → name mapping is the label table itself** (49 entries read as bytes). That the 27
slots actually *used* by the registry line up with the semantics their pass names claim is the
independent check — ~30 agreements: `Model Shadow`
→ `MT_MODEL`, `Cloth Reflection` → `MT_CLOTH`, `Terrain Reflection` → `MT_TERRAIN`, `Particle
Reflection` → `MT_PARTICLE`, `Physics Shadow` → `MT_PHYSICS`, `Ghost Shadows` → `MT_GHOST`,
`Decals before Streets` → `MT_DECAL`, `Distance Cluster` → `MT_DISTANCECLUSTER`, `Local lights
shadow` → `MT_LOCALSHADOW`, `Undiscovered` → `MT_UNDISCOVERED`, `BorderLine` → `MT_BORDERLINE`,
`Gradient Circles` → `MT_GRADIENT_CIRCLE`, `Ocean water rendering` → `MT_WATER`, `Render Inland
Waters` → `MT_INLANDWATER`, `Sky Moon and Stars` → `MT_SKY`, `Clear GUI MRT`/`ImGui` → `MT_GUI`,
`Phoenix` → `MT_PHOENIX`, `Path Tracing` → `MT_PATHTRACE`, `Build TLAS` → `MT_RAYTRACE`,
`Read back Texture Feedback` → `MT_TEXTURE`, `Compute Animations` → `MT_MODEL`. **CONFIRMED**
(two independent methods: the label table read as bytes, and the pass names against the slots).

The full 162-row table (registration address, pass id, MT id + name, logged name, flags) is
audit/pass-registry-117.csv (`audit/pass-registry-117.csv`, not in this project). Grouped by pass id, in registration
order (the groups are contiguous address ranges in `0x1422a9fe1..0x1422ab7ba`; `/` separates
registrations, `[…]` is the MT slot):

| pass id | registrations (as logged by the binary) |
|---:|---|
| `0x01` (12) | Clear GUI MRT [MT_GUI]; Debug Overlays [MT_POSTEFFECT]; Phoenix [MT_PHOENIX]; GUI [MT_GUI]; ImGui [MT_GUI]; Compositing and Color Space Conversion [MT_GUI]; Sets Render Targets for Frame Gen [MT_GUI]; Copy Depth After Transparent [MT_SHADOW]; Read back Texture Feedback [MT_TEXTURE]; Read back Raytrace Hit Feedback [MT_RAYTRACE]; Clear Last Orientation Indices [MT_MODEL]; Path Tracing Screenshot Accumulation [MT_PATHTRACE] |
| `0x02` (16) | Volumetric Shadow [MT_ENVIRONMENT]; Render Inland Waters (prevent ocean) [MT_INLANDWATER]; Ocean reflection mask [MT_WATER]; Raytrace Reflections [MT_LIGHT]; Deferred Shading [MT_POSTEFFECT]; Path Tracing [MT_PATHTRACE]; Copy Pathtrace depth [MT_POSTEFFECT]; Bind aliased MRT after Deferred Shading [MT_POSTEFFECT]; Bind aliased MRT [MT_POSTEFFECT]; Terrain (forward) [MT_TERRAIN]; Model Skin [MT_MODEL]; Model before decals (forward) [MT_MODEL]; Decals before Streets (forward) [MT_DECAL]; Model Streets (forward) [MT_MODEL]; Decals after Streets (forward) [MT_DECAL]; Grass (forward) [MT_ENVIRONMENT] |
| `0x03` (3) | Bind aliased MRT [MT_POSTEFFECT]; Model (forward) [MT_MODEL]; Unbind aliased MRT [MT_POSTEFFECT] |
| `0x04` (12) | Bind aliased MRT [MT_POSTEFFECT]; Model decals (forward) [MT_MODEL]; Cloth (forward) [MT_CLOTH]; Distance Cluster (forward) [MT_DISTANCECLUSTER]; Vehicle Track Decals [MT_DECAL]; Ghost Opaque [MT_GHOST]; Debug [MT_DEBUG]; Sky Moon and Stars (after opaque) [MT_SKY]; Transparent Models before Water [MT_MODEL]; Early Particles [MT_PARTICLE]; Opaque Arrows (e.g. under-water) [MT_MISC]; Unbind aliased MRT [MT_POSTEFFECT] |
| `0x05` (27) | Render Inland Waters [MT_INLANDWATER]; Refractive Particles [MT_PARTICLE]; Transparent Models [MT_MODEL]; Transparent Cloth [MT_CLOTH]; Transparent Physics [MT_PHYSICS]; Transparent Light Volumes [MT_LIGHT]; Update Water Effects [MT_WATER]; Copy Default Depth [MT_POSTEFFECT]; Render Water Effects [MT_WATER]; Ghost Transparent [MT_GHOST]; Downsample Depth Buffer [MT_ENVIRONMENT]; Particles Volume Blended [MT_PARTICLE]; Transparent Environment [MT_ENVIRONMENT]; Particles After Transparent [MT_PARTICLE]; GPU Particles [MT_PARTICLE]; Particles Composite [MT_PARTICLE]; Render Model Outline Mask [MT_MODEL]; Render Decal Outline Mask [MT_DECAL]; Compute Outlines [MT_POSTEFFECT]; Composite Outlines [MT_POSTEFFECT]; Gradient Circles [MT_GRADIENT_CIRCLE]; Misc (Arrows etc.) [MT_MISC]; Transparent Debug [MT_DEBUG]; BorderLine [MT_BORDERLINE]; Undiscovered [MT_UNDISCOVERED]; RenderDesaturationMask [MT_POSTEFFECT]; Desaturate [MT_POSTEFFECT] |
| `0x06` (1) | Terrain Shadow [MT_TERRAIN] |
| `0x07`, `0x08`, `0x09`, `0x0a` (5 each) | **four shadow cascades**, identical sets: CutOut Shadow [MT_MODEL]; Cloth Shadow [MT_CLOTH]; Distance Cluster Shadow [MT_DISTANCECLUSTER]; Physics Shadow [MT_PHYSICS]; Ghost Shadows [MT_GHOST] |
| `0x0b` (1) | Model Shadow [MT_MODEL] |
| `0x0c` (4) | Model Reflection [MT_MODEL]; Terrain Reflection [MT_TERRAIN]; Cloth Reflection [MT_CLOTH]; Particle Reflection [MT_PARTICLE] |
| `0x0d` (2) | Wave Particles [MT_PARTICLE]; Churn Particles [MT_PARTICLE] |
| `0x0e` (14) | Model (G-Buffer); Model Water Cutout (G-Buffer); Model decals (G-Buffer); Cloth (G-Buffer); Distance Cluster (G-Buffer); Model (Forward PreZ); Cloth (Forward PreZ); Distance Cluster (Forward PreZ); Bind RTT_NORMALS_WITHOUT_VELOCITY (Forward PreZ) [MT_POSTEFFECT]; Model decals (Forward PreZ); Unbind RTT_NORMALS_WITHOUT_VELOCITY (Forward PreZ) [MT_POSTEFFECT]; Render Inland Wetness Mask [MT_INLANDWATER]; Render Ocean Wetness Mask [MT_WATER]; Apply Wetness Deferred [MT_INLANDWATER] |
| `0x0f` (21) | Infinite Ground (G-Buffer) [MT_POSTEFFECT]; Terrain Depth (G-Buffer) [MT_TERRAIN]; CutOut (G-Buffer); Model Depth (G-Buffer); **Terrain (G-Buffer)** [MT_TERRAIN]; Model before decals (G-Buffer); Decals before Streets (G-Buffer); Model Streets (G-Buffer); Decals after Streets (G-Buffer); Grass (G-Buffer); Infinite Ground (Forward PreZ); **Terrain (Forward PreZ)** [MT_TERRAIN]; Model before decals (Forward PreZ); Bind RTT_NORMALS_WITHOUT_VELOCITY (Forward PreZ); Model decals before decals (Forward PreZ); Decals before Streets (Forward PreZ); Model Streets (Forward PreZ); Decals after Streets (Forward PreZ); Unbind RTT_NORMALS_WITHOUT_VELOCITY (Forward PreZ); CutOut (Forward PreZ); Grass (Forward PreZ) |
| `0x10` (1) | Compute Animations [MT_MODEL] |
| `0x11` (2) | Inland Water Reflection mask [MT_INLANDWATER]; Transparent object Reflection mask [MT_MODEL] |
| `0x12` (1) | SDSM Screen-Space Analysis [MT_SHADOW] |
| `0x13` (2) | Copy Default Color [MT_POSTEFFECT]; Copy Default Depth [MT_POSTEFFECT] |
| `0x14` (1) | Ocean water rendering [MT_WATER] |
| `0x15` (1) | Build TLAS [MT_RAYTRACE] |
| `0x16` (2) | **Hierarchical Z Generation** [MT_POSTEFFECT]; SSR computation [MT_LIGHT] |
| `0x17` (1) | SSAO [MT_SSAO] |
| `0x18` (1) | Screen Space Shadows [MT_SHADOW] |
| `0x19` (6) | Update GPU Particles; Water FFT simulation [MT_WATER]; Compute River Waves Gradient [MT_INLANDWATER]; Physical Waves Simulation [MT_WATER]; **Prepare Tiled Deferred Shading** [MT_POSTEFFECT]; Raytrace AO/GI [MT_LIGHT] |
| `0x1a` (2) | Antialiasing (Default); Antialiasing (Portrait) — both [MT_POSTEFFECT] (SMAA T2x temporal, handlers `0x142652b10` / `0x142652c40`; see `ANNO117-TAA.md`) |
| `0x1b` (1) | Local lights shadow [MT_LOCALSHADOW] |
| `0x1c` (2) | Pre Upscale; Upscale — both [MT_POSTEFFECT] |
| `0x1d` (6) | Post Upscale; Post Effects; Rain [MT_ENVIRONMENT]; Debris, Snow etc. [MT_ENVIRONMENT]; Compute Eye Adaptation; Bloom [MT_LIGHT] |

**Hot air (PROVEN, installed exe, 2026-12-26).** "Refractive Particles" (registered at 0x1422adb01, callback 0x1422aeb20) is a pass of its own: after
"Copy Default Color" (0x1422ada67), "Copy Default Depth" (0x1422ada8c), "Ocean water rendering" (0x1422adab1) and "Render Inland Waters" (0x1422adad9),
before "Transparent Models" (0x1422adb26) and long before "Particles After Transparent" (0x1422adcc5). The copy it bends holds no water, glass or smoke, and
glass and smoke are drawn over the bent picture. (Anno 1800 bends after glass, among its smoke.) The state `sbRefractiveParticle`
(`particle_bindless.fx:2532` and on) leaves out the dots of water. *Viewer:* `Particles::bends_first` in `rust/render/src/particles.rs`.

**INFERRED:** that a pass id is a *pass implementation* (one object shared by several `MT` types)
and that the 0x30-byte records are its per-MT instances. What is CONFIRMED is the shape: one object
per pass id at `engine+0x258`, a per-pass record list at `engine+0x228`, and a per-MT slot object at
`engine+0x90[MT]` whose vtable slot `+0xc0` creates the instance (`1422b27cd` then the `+0xc0` call
in the decompiled body).

**All 162 names are recovered.** Seven of them are not loaded with an adjacent
`LEA RAX,[string]` (they reach the stack argument through a callee-saved scratch register), so they
needed a second pass over the disassembly; each was then read out of memory directly:

| registration | pass / MT | name string | hex at that address |
|---|---|---|---|
| `0x1422aa6ab` | `0x17` / MT_SSAO | **`SSAO`** | `0x1455c6448`: `53 53 41 4f` |
| `0x1422aa84e` | `0x07` / MT_DISTANCECLUSTER | **`Distance Cluster Shadow`** | `0x1455c6348` |
| `0x1422aa8f5` | `0x08` / MT_DISTANCECLUSTER | **`Distance Cluster Shadow`** | same `0x1455c6348` |
| `0x1422aa98e` | `0x09` / MT_DISTANCECLUSTER | **`Distance Cluster Shadow`** | same |
| `0x1422aaa27` | `0x0a` / MT_DISTANCECLUSTER | **`Distance Cluster Shadow`** | same |
| `0x1422ab565` | `0x1d` / MT_ENVIRONMENT | **`Rain`** | `0x1455c7844` |
| `0x1422ab674` | `0x01` / MT_GUI | **`GUI`** | `0x1455c5c18` |

**CONFIRMED** (the four `hex` dumps of `0x1455c5c00..0x1455c6460` and `0x1455c7800..0x1455c7900`
show each literal at exactly the pointer the registration loads). The four `Distance Cluster Shadow`
rows are the same name registered against the same MT slot in the four shadow-cascade passes
`0x07..0x0a`, which is consistent with §1.2's cascade group (`CutOut Shadow` / `Cloth Shadow` /
… / `Physics Shadow` / `Ghost Shadows`).

### 1.2c What each registration carries: a code thunk with a variant parameter

The **4th** argument of every `FUN_1422b2700` call is a pointer into one contiguous code blob,
`0x1422ab7e0` … `0x1422ac3a0`. Dumping it shows it is **not data**: each entry is a 16–48-byte
function that sets one immediate and tail-jumps to a shared implementation, `0xCC`-padded:

```
1422ab850  ba 00 00 08 00     MOV EDX,0x80000       ; the variant parameter
1422ab855  e9 06 7d 37 00     JMP 0x142623560       ; -> the shared implementation
1422ab9a0  ba 00 01 00 00     MOV EDX,0x100
1422ab9a5  e9 …               JMP 0x142623560
```

Decoding the 129 thunks in the first `0x2c0` bytes of the blob (`hex 0x1422ab7e0 0xbc0`, then the
`MOV EDX,imm32` + `JMP rel32` pairs) gives **94 distinct implementation targets**. About twenty
registrations share one implementation, `FUN_142623560`, distinguished only by the immediate, and
those immediates are a **bitmask of geometry kinds**:

```
0x80000  0x40000  0x20000  0x10000  0x4000  0x2000  0x1000  0x800  0x400  0x200
0x100    0x80     0x40     0x20     0x10    0x8     0x4     0x2    0x1    0x200000
```

Not all are masks: the three grass variants use enum values `0x19` / `0x1b` / `0x1c`, and the
`Bind`/`Unbind RTT_NORMALS_WITHOUT_VELOCITY` thunks pass `EDX` `0x1`/`0x2`/`0x3` with `R8D = 1`
(`0x1422aba42`, `0x1422aba70`, `0x1422abc40`).

`FUN_142623560` (`funcs` → `CALLERS=0`: it is reachable only through these thunks) copies a state
record into the pass object. It writes the mask at `+0x124`, zeroes `+0x100/+0x108/+0x110`, and maps
the mask through a **u32 index table at `0x1455d3d40`**:

```c
uVar8 = spread(mask);                                  // mask | mask>>1 | >>2 | >>4 | >>8
idx   = *(uint *)(0x1455d3d40 + (((uVar8 >> 0x10 | uVar8) * 0x7c4acdd) >> 0x1b) * 4);
if (… && idx < 0x18) {                                 // 24 valid records
    lVar10 = idx * 0x48;                               // <-- RECORD STRIDE 0x48, in the settings block
    if ([0x1474f54b8] + 0x3bc == 2)
        u = *(uint *)(*(long *)([0x14735b648] + 0x1558) + 0x44 + lVar10);
    else
        u = *(uint *)(lVar10 + 0xe84 + [0x14735b648]);  // = 0xe40 + 0x44
    …
}
```

Two things this fixes, and both matter: **`0x1455d3d40` is not the record array.**
`hex 0x1455d3d40 0x120` shows 4-byte entries holding small indices
(`00 09 01 0a 0d 15 02 1d 0b 0e 10 12 16 19 03 1e 08 0c 14 1c 0f 11 18 07 13 1b 17 06 1a 05 04 1f`),
i.e. a **hash-to-index map**; and the **records are 0x48 bytes inside a settings block** — base
`[0x14735b648] + 0xe40`, or `[[0x14735b648]+0x1558]` when the mode byte is 2 — with the field the code
reads at **record+0x44**. **CONFIRMED** for the index table (structure and hex bytes), the `< 0x18`
bound, the 0x48 stride and the two bases; **INFERRED** for what the record contains (its fields were
not named) and for the two bases being two quality sets.

The consequence is structural: **a 117 pass binding is three things** — an `MT_` slot, a log name,
and a **variant thunk**. "The same pass" for terrain and for models is not the same code path, and a
renderer that reproduces only the names and the slots has reproduced the *schedule*, not the
*shading*.

Two sizes of thunk exist, and the difference matters:

- **119 of the 162** are pure selectors: `MOV EDX,<variant>` + `JMP <implementation>`. For those the
  binding is exactly *(implementation, variant)*.
- **43 of the 162** are **real functions with a frame** that bind state and then tail-jump or return.
  Example: `Terrain (G-Buffer)` → thunk `0x1422ab870` = `40 53 48 83 ec 20 ba 02 00 00 00 48 8b d9
  44 8b c2 e8 … e9 …` (prologue, `EDX = 2`, three `CALL rel32`, then `JMP rel32`). For those the
  **thunk address itself is the pass entry**, not a selector.

Both files are published:

| file | what it adds |
|---|---|
| audit/pass-registry-117.csv (`audit/pass-registry-117.csv`, not in this project) | the 162 registrations: address, pass id, `MT_` id + name, logged name, flag word |
| audit/pass-impl-117.csv (`audit/pass-impl-117.csv`, not in this project) | the same rows plus **`thunk`** (4th argument), **`implTarget`** (decoded jump target, 119 rows) and **`variantEdx`** |

Examples from the join: `Hierarchical Z Generation` → `0x142650890`, `Prepare Tiled Deferred Shading`
→ `0x14264b790`, `Deferred Shading` → `0x14264bcd0`, `Terrain Shadow` → `0x1423ef9b0` (inside the
cluster-tree module of §2.4b), `Compute Animations` → `0x142622ba0`, and the ~20 mask-driven
registrations → `0x142623560`.

**UNKNOWN** (§8): which field of the 0x30-byte record holds the thunk pointer. The executor of §1.3
calls `pass->vtable[0x18]` on the object at `engine+0x258`, and that object's `+9` byte is the MT id,
so the thunk is reached *through* the per-binding object rather than directly; the store that links
them was not identified.

### 1.3 How the pass list executes — a byte array of pass indices, `vtable+0x18`

`CRenderEngine::ExecuteRenderPasses` (`0x1422b67b0`, `.pdata 0x22b67b0..0x22b6ec2`) contains the
`EXECUTE_RENDER_PASSES` marker and the dispatch loop. The loop, verbatim
(`ghidra.ps1 --game 117 verify 0x1422b67b0`):

```
1422b694f  MOV RSI,qword ptr [RDI + 0x278]        ; RDI = engine;  end of a BYTE array
1422b6956  MOV RBX,qword ptr [RDI + 0x270]        ;                begin
1422b695d  CMP RBX,RSI / JZ done
1422b6962  MOVZX ECX,byte ptr [RBX]               ; <-- the pass id, one byte per entry
1422b6965  MOV RAX,qword ptr [RDI + 0x258]        ; the pass-object vector
1422b696c  MOV RCX,qword ptr [RAX + RCX*0x8]      ; the pass object
1422b6970  TEST RCX,RCX / JZ next
1422b6975  MOVZX EAX,byte ptr [RCX + 0x9]         ; the pass's own MT slot byte
1422b6979  CMP qword ptr [RDI + RAX*0x8 + 0x90],0x0   ; skip when that MT slot is not live
1422b6982  JZ next
1422b6984  MOV RAX,qword ptr [RCX]                ; pass vtable
1422b6987  CALL qword ptr [RAX + 0x18]            ; <-- EXECUTE
1422b698a  INC RBX / CMP RBX,RSI / JNZ 0x1422b6962
```

This is the 117 equivalent of 1800's `ExecutePassList 0x141c42170` (*ADOPTED*: "iterates
`ctx+0x10..+0x18` and calls `pass->vtable[0x28]`"). **Three differences, all instruction-level:**

1. the list is a **byte array** at `engine+0x270..+0x278`, not a pointer vector — one byte per
   entry, its length is runtime data, and each byte is an index into `engine+0x258`;
2. the execute slot is **`vtable+0x18`**, not `+0x28`;
3. every dispatch is **gated on the pass's MT slot** being live (`engine+0x90 + MT*8 != 0`).

**CONFIRMED** (the whole loop is read from the instructions, and the same `engine+0x258` /
`engine+0x90` pair is used by the registration function of §1.2).

The same function runs the per-MT phases around the dispatch. `0x1422b6821 MOV EBP,0x31` and
`0x1422b681a LEA RBX,[RDI+0x90]` give a **49-iteration** loop over the MT slots; the slot calls are:

| slot | address | meaning |
|---|---|---|
| `+0x70` | `1422b6833` `CALL qword ptr [RAX+0x70]` | per-MT begin |
| `+0x90` | `1422b6908` `CALL qword ptr [RAX+0x90]` | per-MT phase, with the MT label from table `0x1455cf9b0` (loop `1422b68c9..1422b691c`) |
| `+0x98` | `1422b6b1b` `CALL qword ptr [RAX+0x98]` | per-MT end |
| `+0xa0` | `1422b6b7d` `CALL qword ptr [RAX+0xa0]` | post-present per-MT hook |

**CONFIRMED** (each is the exact instruction that reaches the slot, inside a 49-iteration loop over
`engine+0x90`).

`CRenderEngine::BeginFrame` (`0x1422b6180`) runs its own MT-slot and sub-object loops:

```
1422b621b  CALL qword ptr [RAX + 0x30]      ; per-MT "does this slot want to run?" gate
1422b65d3  MOV RDI,qword ptr [RSI + 0x248]  ; a vector at engine+0x240 .. engine+0x248
1422b65da  MOV RBX,qword ptr [RSI + 0x240]
1422b65ec  CALL qword ptr [RAX + 0x28]      ; <-- the 1800-shaped vtable+0x28 dispatch
1422b65ff  MOV EDI,0x31                     ; 49
1422b6612  CALL qword ptr [RAX + 0x78]
1422b663b  CALL qword ptr [RAX + 0x80]
```

so **`engine+0x240..+0x248` is a second, independent pass-ish vector that *is* dispatched at
`vtable+0x28`** — but from `BeginFrame`, not from `ExecuteRenderPasses`. What those objects are is
**UNKNOWN** (§8); the 1800 slot number alone is not evidence, and this document does not treat it as
one.

### 1.4 The frame stage order

The stages are GPU-marker labels; the label pointer is the 2nd/3rd argument of
`FUN_1422a7e70`, which forwards to the device's marker slots
(`(**(code **)(*plRam000000014735b558 + 0x1b8))(...)`, decompiled body) — INFERRED as
Begin/End-marker, CONFIRMED as "the label the frame is annotated with". All six occur inside
`ExecuteRenderPasses` (`0x1422b67b0`), which `CRenderInterface::EndFrame` calls at `1422c928f`, in
this address order:

| order | marker string | address of string | loaded at |
|---:|---|---|---|
| 1 | `PRERENDER (Main)` (string begins `PRERENDER (M…`) | `0x1455c7a78` | `1422b68b4 LEA RDX,[0x1455c7a78]` |
| 2 | `PRERENDER: %hs` — one per MT slot, `%hs` = the `MT_*` name | `0x1455c7a58` | `1422b68e3 LEA RDX,[0x1455c7a58]` |
| 3 | **`EXECUTE_RENDER_PASSES`** | `0x1455c7a28` | `1422b6a9b LEA RDX,[0x1455c7a28]` |
| 4 | `POST_RENDER` | `0x1455c7a10` | `1422b6af0 LEA RDX,[0x1455c7a10]` |
| 5 | `RESET` | `0x1455c7a00` | `1422b6b56 LEA RDX,[0x1455c7a00]` |
| 6 | `PRESENT` | `0x1455c79f0` | `1422b6c88 LEA RDX,[0x1455c79f0]` |

Hex read of `0x1455c79e0..0x1455c7a90` confirms the UTF-16 literals (`P.R.E.S.E.N.T`, `R.E.S.E.T`,
`P.O.S.T._.R.E.N.D.E.R`, `E.X.E.C.U.T.E._.R.E.N.D.E.R._.P.A.S.S.E.S`, `P.R.E.R.E.N.D.E.R.:. .%.h.s`).
**CONFIRMED** (address + the `LEA` that loads it).

The present call itself is on a different object than the engine:

```
1422b6c16  CALL qword ptr [RAX + 0x108]     ; RAX = *[0x14735b620]  (the device/swap-chain object)
```

with `[0x14735b620]` loaded at `1422b6bfa`. The engine also stamps a **frame-stage counter**
`engine+0x358` with 2,3,4,5,6 as it advances (`1422b67ef`, `1422b67ff`, `1422b6890`, `1422b6a5e`,
`1422b6ae6`) — **CONFIRMED**.

### 1.5 The deferred passes, the G-buffer and the three geometry paths

This is where the "117 = 1800 + a deferred terrain pass" assumption fails hardest (see §5).

**G-buffer targets**, from the resource names in the binary (`find gbuffer` / `find GBuffer`):

| address | resource name |
|---|---|
| `0x1455ffe40` | `RT_GBUFFER_0_NORMALS` |
| `0x1455ffe58` | `RT_GBUFFER_1_ALBEDO` |
| `0x1455ffad0` | `RT_GBUFFER_2_GLOSS` |
| `0x1455ffae8` | `RT_GBUFFER_3_VELOCITY` |
| `0x1455eec70` / `0x1455eec60` / `0x1455eec50` | `cGBuffer0` / `cGBuffer1` / `cGBuffer2` |
| `0x145605160` | `cGBufferNormal` |
| `0x1455fd850` / `0x1455fd9a0` | `cGBufferAlbedoRW` / `cGBufferGlossRW` |
| `0x1455c75f0` / `0x1455c75e0` / `0x1455c75d0` / `0x1455c75c0` | `gbufferNormal` / `gbufferAlbedo` / `gbufferGloss` / `gbufferVelocity` |
| `0x1455caf10` / `0x1455caf00` | `GBufferModels` / `GBufferOther` |

**Deferred resolve — tiled *and* clustered**, not a single full-screen lighting pass:

| address | string | meaning |
|---|---|---|
| `0x145605ab0` (UTF-16) | `data/shaders/fx/deferred_shading.fx` | the resolve shader |
| `0x1456016b8` | `USING_DEFERRED_SHADING` | shader define |
| `0x145605bb0` / `0x145605bd0` | `DEFERRED_SHADING_TILE_SIZE_X` / `_Y` | tile size |
| `0x145605a88` | `Deferred_TileClassificationBuffer` | per-tile material classification |
| `0x145605b70` | `Deferred_TileIndexBuffer` | per-tile light index list |
| `0x145605b90` | `Deferred_DispatchArgsBuffer` | **indirect dispatch args for the resolve** |
| `0x1455ee358` | `rd3d::CClusteredShading::Create` | clustered light grid |
| `0x1455ee2b8` / `0x1455ee378` / `0x1455ee3a0` | `ClusteredShading m_pClusterBuffer` / `m_pPointLightsBuffer` / `m_pIndexTex` | its resources |
| `0x1455de620` | `RENDER_PASS_CANNOT_NEST_RENDER_PASSES` | passes may not nest |

The registered deferred chain is `Prepare Tiled Deferred Shading` (`0x1422aa78f`, pass `0x19`)
→ `Deferred Shading` (`0x1422aac06`, pass `0x02`) → `Bind aliased MRT after Deferred Shading`
(`0x1422aac87`, pass `0x02`). **CONFIRMED** (registration call + the logged names + the shipped
shader path).

**Three geometry paths exist, and terrain appears in all three** (from §1.2's table):

| path | terrain registration | other geometry registered with it |
|---|---|---|
| **G-Buffer (deferred)** | `Terrain (G-Buffer)` `0x1422aa0d5`, `Terrain Depth (G-Buffer)` `0x1422aa059` | `Infinite Ground (G-Buffer)`, `Model before decals`, `Model Streets`, `Decals …`, `Grass (G-Buffer)`, `CutOut (G-Buffer)`, `Model Depth (G-Buffer)` |
| **Forward PreZ** | `Terrain (Forward PreZ)` `0x1422aa1f1` | the same set, plus `Bind/Unbind RTT_NORMALS_WITHOUT_VELOCITY (Forward PreZ)` |
| **forward** | `Terrain (forward)` `0x1422aacd7` | `Model Skin`, `Model before decals (forward)`, `Decals … (forward)`, `Grass (forward)` |

So the choice between deferred and forward is **per-registration, made once on the create path**, not
a single engine-wide mode: all three are registered into the same table, and at frame time the byte
list at `engine+0x270` decides what actually runs. **CONFIRMED** for the registrations; **INFERRED**
for "the byte list selects between them" (the list itself was not dumped from a running process).

**`psTerrainDeferred` does not exist in 117.** Searches: `find psTerrain` (0 hits),
`find TerrainDeferred` (0), `find TerrainPass` (0), over the inventory's 133,132 raw-scanned
strings. `find deferred` returns 26 hits, and none of them is a `ps`-prefixed terrain pass name —
they are the tiled-deferred resources above plus unrelated UI/telemetry strings.

### 1.5b What the tiled-deferred pair actually does

Both implementations are reached through the registry's thunks, so each is a single function:
`Prepare Tiled Deferred Shading` → `0x14264b790` (thunk `0x1422abbb0`), `Deferred Shading` →
`0x14264bcd0` (thunk `0x1422abdb0`).

**Tier block selection (both functions, identical preamble).** The mode byte
`[0x1474f54b8]+0x3bc == 2` selects the resource-table base: `0x368` when it is 2, `0x2c0`
otherwise (`lVar8 = 0x368` / `0x2c0`, then `pcVar1 = (char *)(lVar8 + in_RCX)` where `in_RCX` is the
tier index passed in). So **there are per-tier resource blocks at two bases, and the function's own
argument is the tier** — which is how the thunk's immediate reaches the implementation.

**`Prepare Tiled Deferred Shading` (`0x14264b790`)**: ~15 early-out guards, then

```c
plVar2 = *(long **)(*(long *)([gs:0x58] + 0x180) + 0x10);   // the thread-local render context
(**(code **)(*plVar2 + 0x1a8))();  (…+0x1a8)();  (…+0x1a8)();  // three calls, same slot
```

and a 4-way quality tier from `[0x14735b640]+0x4e8` → `+0x78` / `+0x80` / `+0x88` / `+0x3f4`.
**CONFIRMED** for the guards, the three `+0x1a8` calls and the four-way selector.

**`Deferred Shading` (`0x14264bcd0`) — this is the one that proves the tiling:**

```c
… guards on [0x14735b640]+0xc00/+0xc08 (the tier resource), +0x598, +0x560 and the same three
  tile buffers +0xc10 / +0xc18 / +0xc20 …
(**(code **)(*plVar13 + 0x198))(…, 5, 0xffffffff);      // barrier-ish, slot 0x198, arg5 = 5
(**(code **)(*plVar13 + 0x198))();
(**(code **)(**(long **)(pcVar1 + 0x10) + 0x10))();     // six tier resources
… +0x18, +0x20, +0x30, +0x40, +0x48 …
if (([0x14735b640] + 0xbf0 & 2) != 0) (**(code **)(*plVar13 + 0x78))();
…
uVar14 = ((int)width  + 0xf) >> 4;                       // <-- 16-pixel TILES, ceil divide
*(u64 *)(pcVar1 + 0x88) = { (height + 0xf) >> 4, uVar14 };// the tile grid, stored per tier
*(u32 *)(pcVar1 + 0xa4) = ([0x1474f54b8] + 0x3c0 != 0);
FUN_14266c380();
if (([0x14735b640] + 0xbf0 & 1) == 0) {
    FUN_1424fb720();                                     // <-- FALLBACK resolve (non-tiled)
} else if ((buf+0xc10 != 0) && (buf+0xc20 != 0) && (buf+0xc18 != 0)) {
    (**(code **)(*plVar13 + 0x1a8))();                   // barrier
    (**(code **)(**(long **)(pcVar1 + 0x58) + 0x10))();  // two more tier resources
    (**(code **)(**(long **)(pcVar1 + 0x38) + 0x10))();
    for (uVar14 = 0; uVar14 < 0x3c; uVar14 += 0xc) {     // five 12-byte slices
        if (FUN_1424e6b70() == 1 && FUN_1424e6c50() != 0) {
            (**(code **)(*plVar13 + 0xe8))();            // <-- THE TILED DISPATCH
            FUN_1424e6d30();
            *(u64 *)(ctx + 0x1b0) = 0;
        }
    }
}
```

So, tied to addresses:

| fact | evidence |
|---|---|
| the resolve tile is **16×16**, grid `= ((w+0xf)>>4, (h+0xf)>>4)` | `0x14264c09f` region: `uVar14 = (int)uVar12 + 0xfU >> 4`, `in_stack_00000018 + 0xf >> 4`, stored to `pcVar1+0x88` |
| the tile grid and viewport are stored **per tier** at `tier+0x88` / `tier+0x80`, with two 64-bit values at `tier+0x70` / `tier+0x78` | the four stores after the divide |
| the tiled path needs **all three** tile buffers (`+0xc10`, `+0xc18`, `+0xc20`) | the `else if` guard |
| the tiled resolve is **conditional on `[0x14735b640]+0xbf0 & 1`**, with `FUN_1424fb720()` as the non-tiled fallback | the `if (… & 1) == 0` branch |
| the dispatch is `[ctx+0xe8]`, issued in a **5-slice loop** (`uVar14 = 0; < 0x3c; += 0xc`) | the loop and the call |
| the thread-local render context is the **same object** used for geometry submission (§4.4) | `plVar13 = *(long **)(*(long *)([gs:0x58] + 0x180) + 0x10)` in both |

**Evidence level: decompiled body only** — none of these six rows has been verified at instruction
level (RULES rule 1); they are the decompiler's reading of `FUN_14264bcd0`. **INFERRED**: that
`+0x198`/`+0x1a8` are barriers and `+0xe8` is the dispatch — the slot numbers are instructions, their
*meaning* is read from their position (before binds / inside the tile loop) and from the fact that no
raw D3D12 `Dispatch` slot appears in the function. Also **INFERRED**: that the five 12-byte slices are
quality/cascade slices rather than something else.

**The fallback has its own dispatch slot.** `FUN_1424fb720` (taken when `[0x14735b640]+0xbf0 & 1` is
clear) does:

```c
if ((param_5 * param_6 != 0) && ((n = FUN_1424e6b70(...)) != 0)) {
    ctx = *(long **)(*(long *)([gs:0x58] + 0x180) + 0x10);
    for (u = 0; u < n; u++)
        if (FUN_1424e6c50() != 0) {
            (**(code **)(*ctx + 0xe0))();       // <-- the NON-TILED resolve dispatch
            … clear ctx+0x1b8 / ctx+0x1e8 …
        }
    *(u64 *)(ctx + 0x1b0) = 0;
}
```

so **the tiled path dispatches through `[ctx+0xe8]` and the non-tiled path through `[ctx+0xe0]`** —
two different slots, one for each resolve. Both consume the item count from `FUN_1424e6b70` (the
tiled path iterates a fixed five entries, the fallback iterates `n`), and both clear the
`ctx+0x1b0` pending-item pointer afterwards. **CONFIRMED** for the two slots, the two loop shapes and
the `ctx+0x1b0` writes.

**What the resolve actually iterates (this corrects an earlier reading).** `ctx+0x1b0` is **not a
flag** — it is a **pointer to the pending work item**, and `ctx+0x1b8` is the current sub-item:

```c
long FUN_1424e6b70(index, list)            // "take a work item"
{
  if (index < (list+0x40 - list+0x38)/8                       // list is a pointer array at +0x38
   && (ctx = …[gs:0x58]+0x180→+0x10, *(long *)(ctx + 0x1b0) == 0)   // nothing pending
   && (item = list[index]) != 0
   && (n = (item+0x38 - item+0x30)/8) != 0)                   // item holds a sub-item array at +0x30
  { *(long *)(ctx + 0x1b0) = item;  return n; }               // <-- a POINTER is stored
  return 0;
}
undefined8 FUN_1424e6c50(i)                // "does sub-item i want to run?"
{
  item = *(long *)(ctx + 0x1b0);
  if (i < (item+0x38 - item+0x30)/8 && *(long *)(ctx + 0x1b8) == 0
   && (sub = item->sub[i]) != 0
   && (**(code **)(*sub + 0x28))() != 0)                      // <-- the sub-item's own predicate
  { *(long *)(ctx + 0x1b8) = sub;  return 1; }                // <-- a POINTER is stored
  return 0;
}
void FUN_1424e6d30(void)                   // "retire the sub-item"
{
  if (*(long *)(ctx + 0x1b8)) (**(code **)(**(long **)(ctx + 0x1b8) + 0x30))();
  *(u64 *)(ctx + 0x1b8) = 0;  *(u64 *)(ctx + 0x1e8) = 0;
}
```

So the deferred resolve walks **a list of work items, each holding a list of sub-items**, and per
accepted sub-item it dispatches and then retires it through the sub-item's **`vtable+0x30`**, with the
sub-item's **`vtable+0x28`** as the accept predicate. **CONFIRMED** for the pointer stores, the two
sub-item slots and the array bounds. **INFERRED**: that a "work item" is a light/probe group and a
"sub-item" one light or one view — the objects' own types were not resolved, and the two predicates
(`+0x28`, `+0x30`) are unnamed.

The consequence for the earlier text: `Deferred Shading` is **not** a single full-screen resolve — it
is a resolve over an item list, and only the *tiled* form has the fixed five-slice loop
(`uVar14 = 0; uVar14 < 0x3c; uVar14 += 0xc`).

**Why the two slots differ — a direct/indirect pairing (INFERRED).** The slot used for a compute
dispatch in this engine is `[ctx+0xe0]`: the non-tiled resolve uses it, and so does the **hi-Z level
loop** (§2.3, `FUN_142650890`, one dispatch per level). The tiled resolve alone uses `[ctx+0xe8]`, and
it is also the only one of the three that is guarded on a **draw-args buffer**
(`Deferred_DispatchArgsBuffer`, §1.5) and on all three tile buffers. The natural reading is
**`0xe0` = `Dispatch`, `0xe8` = `DispatchIndirect`** (the tile classification writes the group counts,
the indirect dispatch consumes them). That is **INFERRED**, not confirmed: no import or vtable was
resolved to the D3D12 entry points.

### 1.6 `DefineRenderPassIO` — passes declare their resources

`FUN_1422b2870` (`rd3d::CRenderEngine::DefineRenderPassIO`, log string `0x1455c76c8`) writes a
**0x40-byte IO record** into a per-pass vector at `pass+0x88..+0x90/+0x98`
(decompiled body: `if (plVar4 != *(long **)(lVar3 + 0x98)) { *plVar4 = …; plVar4[5] = (long)&UNK_1455c76c8; …; *(long *)(lVar3 + 0x90) += 0x40; }`).
The record's two leading ints are used by the lookup loop as (a) a value restricted to `0..3` and
(b) an exact-match key against the caller's second argument:
`iVar2 = (int)plVar6[-1]; if (((iVar2 == iStack_58) && (((iVar2 == 0 || (iVar2 == 1)) || (iVar2 == 2)) || (iVar2 == 3))) && (*plVar6 == lStack_40)) break;`
**CONFIRMED** for the record size, the vector offsets, the `0..3` domain and the exact-match field;
the *meaning* of the two ints (resource kind? read/write?) is **INFERRED** (they behave like a
bounded enum plus an id).

1800 has no equivalent: the 1800 pass list is flat and the pass binds its own state through
`vtable+0x248` (*ADOPTED*). 117's passes **declare** their IO up front and the engine refuses
nested passes (`RENDER_PASS_CANNOT_NEST_RENDER_PASSES`, `0x1455de620`).

---

## 2. Culling and LOD

### 2.1 The CPU visibility tree

117 replaces 1800's per-node chunk selection (*ADOPTED*: `SelectVisibleTerrainChunks 0x141da64b0`,
priority heap, per-frame chunk-cap `settings+0x170`) with a **generic visibility tree**:

| address | string |
|---|---|
| `0x1455d3eb8` | `rd3d::CVisibilityTree::~CVisibilityTree` |
| `0x1455d43d0` | `rd3d::CVisibilityTree::ForAllObjects` |

`ForAllObjects` is `0x14a813540` (`.pdata begin=0xa813540 end=0xa8137b0`), resolved from the string
xref `0x14a813612`. Its traversal, at instruction level (`verify 0x14a813540`):

```
14a813574  MOV R8,qword ptr [RCX + 0x28]      ; node array end
14a813578  SUB R8,qword ptr [RCX + 0x20]      ; - begin
14a8135be  MOV RDI,qword ptr [RCX + 0x20]
14a8135c5  MOV ESI,dword ptr [RDI + 0x48]     ; per-node object count
14a813735  CALL qword ptr [RAX + 0x10]        ; <-- the visitor, once per object
14a813741  ADD R13,0x50                       ; <-- node stride 0x50
14a813769  CALL qword ptr [RAX + 0x20]        ; visitor finish
```

So the culling framework is: a flat array of **0x50-byte nodes** (`+0x20..+0x28`), each carrying an
object count at `+0x48`, and a **visitor object** whose `vtable+0x10` decides per object and whose
`vtable+0x20` closes the pass. **CONFIRMED** (stride, count offset, and both visitor slots are
instructions). What the visitor *decides* (frustum? distance? hi-Z result?) is per-caller and was not
traced — **UNKNOWN** (§8).

There is **no `SelectVisibleTerrainChunks`, no `CQuadTree` and no `MeshLevel`-named selection
function** in the 117 string inventory (`find SelectVisible` 0 hits, `find CQuadTree` 0 hits).

### 2.2 GPU culling — yes, and it covers more than props

117 culls on the GPU and feeds indirect draws. The resources and shaders are named in the binary:

| address | string | what it implies |
|---|---|---|
| `0x1455fecd0` (UTF-16) | `data/shaders/fx/model_culler.fx` | the model/instance cull compute shader |
| `0x1455fe8d8` / `0x1455fe8f0` / `0x1455fe910` / `0x1455fe928` | `ModelGPUCull_Input` / `ModelGPUCull_InputDrawArgs` / `ModelGPUCull_Output` / `ModelGPUCull_DrawArgs` | its in/out and draw-args buffers |
| `0x1455fe968` | `cModelGPUCulledInstanceData` | the culled instance stream |
| `0x1455fee60` | `MODEL_CULLER_THREAD_GROUPS_X` | its thread-group define |
| `0x1455c6f38` | `terrainShadowCullDrawArgs` | **terrain shadow culling has its own draw args** |
| `0x1456024c8` | `Terrain_ShadowCull_DrawArgsBuffer` | |
| `0x1455e3d10` | `cTerrainShadowCullResultBuffer` | the culler's output |
| `0x145603400` | `cShadowCullDrawArgsBuffer` | |
| `0x1455c7020` / `0x1455fcdb0` | `grassIndirectDrawArgs` / `GrassIndirectDrawArgsBuffer` | grass is drawn indirectly |
| `0x1455d58a8` | `ExecuteIndirect` (`rd3d::CCommandContextFS`) | the submission call |
| `0x145605100` | `GpuParticleDrawArgs` | particles too |

**CONFIRMED** (existence + naming in the binary). The dispatch site was **not** decompiled, so
"which pass issues `ExecuteIndirect`" is **UNKNOWN** (§8).

**`prop_culler.fx` does not exist in 117**: `find prop_culler` → 0 hits, `find GPUCull` → only the
five `ModelGPUCull_*` strings, `find Culler` → `MODEL_CULLER_THREAD_GROUPS_X` and
`model_culler.fx` only. 1800 shipped *two* cullers (`prop_culler.fx` and `model_culler.fx`,
*ADOPTED*); 117 ships one. That is the second-strongest structural difference after the pass
registry (§5).

### 2.3 hi-Z exists in 117 and did not exist in 1800

`Hierarchical Z Generation` is a registered pass (`0x1422aa65b`, pass id `0x16`, slot
`MT_POSTEFFECT`), and the same pass id also carries `SSR computation` (`0x1422aa683`, `MT_LIGHT`).
In 1800, ENGINE-PERFORMANCE-2026-11-13 §5.3 records **no hi-Z / occlusion-cull pass found**
(*ADOPTED*). 117 also registers `Screen Space Shadows` (`0x1422aa6d3`, pass `0x18`) and
`SDSM Screen-Space Analysis` (`0x1422aa5ec`, pass `0x12`).

**CONFIRMED** for 117 (registration + name). Whether the generated hierarchy is *consumed* by the
visibility test of §2.1 was not traced (**UNKNOWN**, §8).

**The implementation, followed through its thunk** (`0x1422abb10` → `0x142650890`), shows it really is a
pyramid build:

```c
ctx = *(long **)(*(long *)([gs:0x58] + 0x180) + 0x10);          // the thread-local context
(**(code **)(**(long **)(param + 0x210) + 0x10))();             // three bindings
(**(code **)(**(long **)(param + 0x220) + 0x10))();             //   +0x210 / +0x218 / +0x220
(**(code **)(**(long **)(param + 0x218) + 0x10))();
(**(code **)(*ctx + 0xe0))();                                   // one dispatch
levels = *(int *)(ctx + 8) + 9;                                 // the level count, +9
… do { … (**(code **)(*ctx + 0xe0))(); … } while (… < levelCount);
*(u64 *)(ctx + 0x1b0) = …;                                      // store the pending work item (pointer)
```

so the pass **dispatches once per level of a hierarchy whose count is derived from `ctx+8` plus 9**, all
through the same `[ctx+0xe0]` slot the non-tiled deferred resolve uses, and it sets the same
`ctx+0x1b0` pending-item pointer. **CONFIRMED** for the per-level loop, the level-count expression and the
three bindings; **INFERRED** that the levels are the hi-Z mip chain (the name, the per-level
dispatch and the level-count shape agree, but no mip chain was traced).

### 2.4 LOD

117 reads the same two shipped fields as 1800, but through its own field table. `FUN_1422f5260`
(`.pdata 0x22f5260..0x22f5722`) is the `rd3d.data` header field reader; each field is one
`FUN_1403fcbb0(nameString, nameLen, const32, …)` call — the third constant is a per-field
32-bit value whose meaning (a field id? a hash?) was **not** established, so it is not called a hash
here:

```
# the header field table (FUN_1422f5260): one FUN_1403fcbb0(nameString, nameLen, const32, ...) per field
0x1455ca758 "MinMeshLevel"  len 0xc   (the MinMeshLevel registration, at 0x1422f5505)
0x1455ca748 "MaxMeshLevel"  len 0xc   (the MaxMeshLevel registration, at 0x1422f5546)
# neighbours in the same table, address / name / length argument:
0x1455ca368 PageSize 8        0x1455ca378 GritMapHeight 0xd   0x1455ca388 GritMapWidth 0xc
0x1455ca398 MaterialIDBlockSize 0x13   0x1455ca3b0 MaterialMapHeight 0x11
0x1455ca3c8 MaterialMapWidth 0x10      0x1455ca3e0 UnitScale 9
0x1455c9710 GridWidth 9       0x1455c9700 GridHeight 0xa
```

**CONFIRMED** (the reader's `LEA` of each name string, plus the length argument: `MinMeshLevel` →
`0xc`, `MaxMeshLevel` → `0xc`, `PageSize` → `8`, `UnitScale` → `9`, `GridWidth` → `9`,
`GridHeight` → `0xa`, `GritMapWidth` → `0xc`, `GritMapHeight` → `0xd`, `MaterialMapWidth` →
`0x10`, `MaterialMapHeight` → `0x11`, `MaterialIDBlockSize` → `0x13` — **11 of 11 equal
`strlen(name)`**). So a 117 island carries `MinMeshLevel` / `MaxMeshLevel`
exactly as a 1800 island does, and 117's own reader is at `0x1422f5260` — **not** 1800's
`0x141c72510` (*ADOPTED*), which is why a cross-game LOD rewrite must re-derive the consumer side.

Per-model LOD is a separate, named system in 117:
`rd3d::CModelManager::LoadModelObjectLOD` (`0x1455feb70`, with lambda `0x1455fec20`) and
`rd3d::CModelObject::InitLOD` (`0x145604758`). **CONFIRMED** (strings); their predicates were not
read (**UNKNOWN**).

#### 2.4b The terrain LOD selector — 117 keeps the 1800 predicate

**The projected-size predicate does exist in 117**, and it is 1800's, almost line for line. It is
reached from `LoadMeshCluster` (§3.1): `callers 0x1423e73b0` gives `FUN_1423ed940` (2 sites) and
`FUN_1423ef820` (4 sites). `FUN_1423ed940` is the **terrain mesh-cluster LOD descent** — it walks a
cluster tree, decides per cluster whether to accept it or to descend, and calls `LoadMeshCluster`.

The level ladder is four fields of the island object (all read in `FUN_1423ed940`, decompiled body;
the same fields 1800 keeps at `+0xac/+0xb0/+0xd8/+0xdc`, *ADOPTED* — **the 117 offsets are
different, do not carry them**):

| 117 offset | use in `FUN_1423ed940` | meaning |
|---|---|---|
| `island+0xa4` | `fVar11 = (float)*(uint *)(lVar42 + 0xa4) * *(float *)(lVar42 + 0xb0)` | base resolution, x |
| `island+0xa8` | `fVar53 = (float)*(uint *)(lVar42 + 0xa8) * *(float *)(lVar42 + 0xb0)` | base resolution, y |
| `island+0xb0` | the multiplier in both lines above | unit scale (float) |
| `island+0xd0` | `uStack_358 = *(uint *)(lVar42 + 0xd0)`; then `if (uStack_358 < ((uStack_380 >> 0x16) & 0xf))` descend | **MinMeshLevel** |
| `island+0xd4` | `uVar3 = *(uint *)(lVar42 + 0xd4)`; then `if ((uVar30 <= uVar3) && (plVar22 == 0)) goto …` | **MaxMeshLevel** |

and the per-level resolution is the 1800 expression, built by a shift:
`fVar45 = (float)(uint)((int)plVar34[1] << ((uVar28 >> 0x16) & 0xf))` — **`baseRes << level`**.
The cluster key is a packed 32-bit word: `(level & 0xf) << 0x16 | (x & 0x7ff) | (y & 0x7ff) << 0xb`
(the `CONCAT` in the decompiled body: `… << 0x16 | uVar30 & 0x7ff | (uStack_384 & 0x7ff) << 0xb`),
so **level = bits 22–25, x = bits 0–10, y = bits 11–21** — the same 11-bit cell fields 1800 uses
(`cell & 0x7ff`, `cell >> 0xb & 0x7ff`, *ADOPTED*), plus an explicit level field.

The accept/split test, verbatim from the decompiled body of `FUN_1423ed940`:

```c
uVar30 = (uVar28 >> 0x16) & 0xf;                 // this cluster's level
uVar21 = FUN_1423eeef0();                        // the projected-size metric P
fVar48 = (float)uVar21;
if ((fVar48 <= 1.0) || ((uVar28 >> 0x16 & 0xf) == 0))   // ACCEPT: P <= 1.0, or already at level 0
    bVar7 = true;
if (plVar22 == 0) {
    if (*plVar34 != 0) FUN_1423e73b0();                              // load this cluster
    if ((2.0 <= fVar48) && ((uStack_380 & 0x3c00000) != 0))           // EXPAND: P >= 2.0 and level != 0
        FUN_1423ef820();
}
```

So 117 has the same `P <= 1.0` accept and the same "level 0 always accepts" floor as 1800
(`0x141de2cb7`/`0x141de2cba`, *ADOPTED*), **plus a second threshold at `P >= 2.0`** that triggers an
expand/prefetch path (`FUN_1423ef820`) instead of only descending. That second threshold is new
relative to the 1800 document and is the only structural addition at the top of the predicate.

`FUN_1423eeef0` is the `P` function. Its body is 1800's chain with 117's own factor functions:

```c
res  = *(int *)(param_4 + 8) << level;                 // SHLX ECX,[RSI+8],EBP at 0x1423eefed / 0x1423ef00a
geom = (float)res;                                     // or  res + (a+0x10 - a+4) * 0.25   when bit 2 of the flags is set
f    = FUN_1423ef0b0();                                // 2 * tan(fov/2)
d    = max(0.001f, <depth-ish arg>);                   // 0x3a83126f in the decompiled body = 0.001
P    = geom / (d * f);
P    = P / FUN_1423ef120();                            // / K  (the pixel scale)
if (!(flags & 4)) P *= ((flags & 1) ? 0.5 : ((flags & 8) ? 0.5 : 0.125));
return P * *(float *)([0x14735b590] + 0x160);          // a global multiplier
```

The `max(0.001, d)` constant is `0x3a83126f` — **exactly the 1800 constant** (`141de2c80
MOVSS XMM1,[0x14550d460] ; 0.001` + `MAXSS`, *ADOPTED*). The final `0.5 / 0.125` output scale and
the `[0x14735b590]+0x160` multiplier have **no 1800 counterpart** in the adopted description —
INFERRED to be the LOD pixel-density tuning (the exact selection rule is inferred from the
`vblendvps` arms, not observed).

The two factor functions are also 1800's, with 117's own offsets:

| function | body | matches 1800 |
|---|---|---|
| `FUN_1423ef0b0` | `fVar2 = FUN_14523ab40(*(float *)(view + 0xac) * 0.5); return fVar2 + fVar2;` where `view = [0x14735b550]+0x40 + *(uint*)([0x14735b550]+0x20) * 0x13e0` | `2·tan(fov/2)` — 1800's `0x141eba1a3`/`0x141eba1c1` (*ADOPTED*); the fov lives in a **0x13e0-byte per-view record at `+0xac`**, indexed by the active-view index at `+0x20` |
| `FUN_1423ef120` | `budget = *(float*)(settings+0xe8) * 2304000.0`; `h = h * sqrt(budget / (w*h))` when `budget < w*h`; `h = min(h, 1200.0)`; `K = 512.0 / h`; bias `= *(float*)(settings+0x1dc)` with `+0.75` / `+1.5` arms selected by `*(byte*)([0x1474f54b8]+0x3bd)` | **the same three numbers as 1800**: budget factor × 2,304,000 (`0x14638cf10` = `2304000.0`), floor 1200 (`0x14638cde8` = `1200.0`), numerator 512 (`0x14638cd9c` = `512.0`); 1800 had the same three at `0x141de3b82`/`0x141de3bcc`/`0x141de3bf1` (*ADOPTED*) |

The viewport size comes from two `CALL qword ptr [RAX + 0xd0]` calls (`1423ef154`, `1423ef183`) on the
device object `[0x14735b558]` — **CONFIRMED** (the call sites and the resulting multiply
`1423ef1ad VMULSS XMM1,XMM7,XMM6`).

**Net conclusion for §2.4: the 117 terrain LOD predicate is the 1800 predicate.** What differs is
(a) the *offsets* (`+0xa4/+0xa8/+0xb0/+0xd0/+0xd4` in 117 vs `+0xac/+0xb0/+0xd8/+0xdc` in 1800),
(b) the explicit 4-bit level field in the cluster key, (c) the `P >= 2.0` expand arm, and (d) the
0.5/0.125 output scale with the `[0x14735b590]+0x160` multiplier. A 117 renderer can port the
predicate — it cannot port the addresses, and it must not drop the expand arm without checking what
it does.

#### 2.4c Correction (2026-11-15): the two predicates are **not** the same rule, and the viewer now
splits them

Re-read at instruction level (`verify 0x1423ed940`, `verify 0x1423eeef0`, `verify 0x1423ef120`;
decoded constants by `const`). Everything below is the instruction, not the decompiler's paraphrase.

| claim | instruction | label |
|---|---|---|
| 117 **accepts** at `P <= 1.0` (or at the floor level) | `1423ee4c0 VMOVSS XMM0,[0x14638c4c8]` (1.0f) / `1423ee4c8 VCOMISS XMM0,XMM6` / `1423ee4cc JNC 0x1423ee4d8` / `1423ee4d3 TEST R12D,R12D` (level) / `1423ee4d8 MOV byte [RSP+0x43],0x1` | CONFIRMED |
| 117 **splits** only at `P >= 2.0`, and only while `level != 0` | `1423ee4dd VCOMISS XMM6,[0x14638c830]` (2.0f) / `1423ee4e5 SETNC R14B` / `1423ee527 TEST R14B,R14B` / `1423ee531 TEST R14D,0x3c00000` (level) / `1423ee563 CALL 0x1423ef820` (children) | CONFIRMED |
| between 1.0 and 2.0 neither arm fires: the node keeps its current level | the accept flag stays 0 and no child is pushed; the load at `1423ee522` still happens for every visited node | CONFIRMED |
| 1800 splits as soon as `P > 1.0` (one threshold, no deadband) | `0x141de2cb7 COMISS XMM0,XMM6` / `0x141de2cba SETNC` | CONFIRMED |

So 117 is **not** 1800's rule with an extra arm: 1800 has a single threshold at 1.0 and 117 has a
hysteresis deadband `[1.0, 2.0)` in which the level does not change. A port of the 1800 form in a
117 session is the cross-game substitution `AGENTS.md` forbids, which is why the viewer now carries
both (`TerrainNodeSelection` for 1800, `TerrainNodeSelection117` for 117) behind
`RenderPathCapability.TerrainQuadTree1800` / `TerrainRefinement117` — each `Require`s its own
capability, so a wrong-game call throws instead of drawing.

The metric itself (**CONFIRMED**, `FUN_1423eeef0`):

```
geom = (int)[tree+8] << level                       1423eefed SHLX ECX,[RSI+8],EBP
       (+ (a[0x10]-a[0x4]) * 0.25 when flags&4 && no neighbour mesh; 1423eefe1-0x1423eefd1)
f    = 2*tan(fov/2)                                 1423ef019 CALL 0x1423ef0b0
d    = max(0.001f, distance-to-node-box)            1423ef01e/1423ef026 VMAXSS  [0x14638bfbc] = 0.001f
P    = geom / (d * f) / K                          1423ef02c VMULSS / 1423ef030 VDIVSS / 1423ef039 VDIVSS
K    = 2^bias * 512 / min(hEff, 1200)               1423ef1d8 VMINSS [0x14638cde8] = 1200.0f, 1423ef1e7 512.0f
P   *= 0.5 | 0.125 (only when flags&4 is clear)     1423ef03d JNZ skips it; [0x14638c308]=0.5, [0x14638c144]=0.125
P   *= CTerrainManager+0x160                        1423ef091 VMULSS
```

Two of those terms are not stated by the binary and are therefore **neutral in the viewer, printed as
`RenderOmission lod.refine.117`**: the neighbour-gap arm (needs the per-level `HasMesh` bitmask at
`tree+0x68`), and `CTerrainManager+0x160` (written from the live scene settings object at
`0x142563bc5` → `0x1425825a0` = `[[0x1474f5a08]+0x50]+0x18`, initialised to `1.0f` at
`0x1425f67a2`).

**Correction applied 2026-11-15** (was an open item, now closed): `0x1423ef1d8 VMINSS` *caps* the effective
height at 1200, and 1800's `GetTerrainLodPixelScale` caps identically by branch —
`141de3bcc MOVSS XMM0,[0x14550df24]` (1200.0) / `141de3bd4 COMISS XMM0,XMM6` (XMM6 = hEff) /
`141de3bd7 JA 0x141de3bdc` / `141de3bd9 MOVAPS XMM6,XMM0`. The jump is *away* from the move when
1200 > hEff, so the move runs when hEff >= 1200: `min(hEff, 1200)`, VERIFIED against the bytes, not
read from the decompiler.

The viewer's 1800 port had it as `MathF.Max(h, 1200f)`, a floor, so it evaluated a 720-px viewport as
1200 and refined ~1.67x more eagerly than the game (`P` is proportional to `hEff`). Fixed in
`TerrainNodeSelection.PixelScale`; both games now produce the same `K`, and the games differ only in
the predicate (1800 splits above 1.0; 117 has the 1.0/2.0 deadband).

Consequence for the references: 1800's identity frame changed and the old value is retired. It was
also **mislabelled in earlier notes as a 1280x720 frame** — `EEFA4EFE…` is 640x360 (proved by the IHDR
of every PNG that carried it). The current 1800 no-props reference set, `--scene-time 100 --warmup 1`:

| size | hash |
|---|---|
| 640x360 | `6AB7326AE571FC7B08E17F6B902EA6FA` |
| 1280x720 | `F28680C0D50311FE8D727F5A51418324` |

Floor-to-cap changes 17.26 % of the 640x360 frame (39,766 / 230,400 px, mean |dRGB| 10.22 over them,
max 209, bbox x106..503 y75..359 — island only, sky untouched), with the island fully tiled and no
holes.

---

## 3. Streaming and residency

### 3.1 The streaming unit is a mesh cluster, with 3 loads in flight

The 117 terrain streams **mesh clusters**, not pages. The class is
`rd3d::CTerrainMeshClusterTree`, its source path is leaked at `0x1455e3fb0`
(`D:\Projects\Anno8MS\Source\Components\RenderEngine\Common\Terrain\TerrainMeshClusterTree.cpp`),
and its loader signature is the string at `0x1455e3de0`:

```
void __cdecl rd3d::CTerrainMeshClusterTree::LoadMeshCluster(unsigned int,unsigned int,unsigned int,bool,bool)
```

The loader's body is `0x1423e73b0` (`.pdata begin=0x23e73b0 end=0x23e76cc`), reached from the string
xref `0x1423e754a`. Its throttle, at instruction level (`verify 0x1423e73b0`):

```
1423e73e6  MOV RSI,qword ptr [RAX + 0x168]        ; RAX = [0x14735b590]; RSI = the load manager
1423e73f6  CMP byte ptr [RSI + 0x20],0x0          ; "loading enabled"
1423e73fc  CMP dword ptr [RSI + 0x2c],0x3         ; <-- AT MOST 3 IN FLIGHT
1423e743d  INC dword ptr [RSI + 0x2c]             ;     count the new load
```

**CONFIRMED.** The number **3** is the same in-flight limit 1800 applies to `.tmc` page loads
(*ADOPTED*: `0x141dde030`, `if (… || *(int *)(lVar1 + 0x3088) < 3)`), but the **object being
throttled is a mesh cluster, not a page** — that is the difference that matters, because a cluster's
identity is `(level, x, y)` in a tree, not a page index in a cache.

How a cluster is addressed, from the two call sites in the LOD selector
(`callargs 0x1423ed940 0x1423e73b0`):

```
1423ee511  ADD RCX,0xe8        ; arg1 = the tree sub-object (this + 0xe8)
1423ee50c  SHRX EDX,ESI,EAX    ; arg2 = one coordinate, shifted by the level
1423ee507  SHRX R8D,EBX,EAX    ; arg3 = the other coordinate, shifted by the level
1423ee504  MOV R9D,R12D        ; arg4
```

so the two leading `unsigned int` arguments are **level-relative grid coordinates** derived from the
parent's by a shift, not global page indices. **CONFIRMED** (both call sites show the same pair).

Inside the tree the per-level data is a **0x80-byte record per level**: the selector computes
`lVar41 = (level) * 0x80` (decompiled body of `FUN_1423ed940`; the same `* 0x80` appears twice there
and once in `FUN_1423eeef0` as `(ulong)level * 0x80 + *(long *)(param_4 + 0x10)`), and indexes the
level record with fields at `+0x58`, `+0x5c` (a width and a height), `+0x60` (a row stride), `+0x68`
(a bitmask row base, tested with `>> (x & 0x1f) & 1`), `+0x70` and `+0x74` (two counts).
**Evidence level: decompiled body only** — the stride and the field offsets appear in the decompiled
bodies of
`FUN_1423ed940` / `FUN_1423eeef0`); their individual names are **UNKNOWN**.

The loader also passes a job to the engine's job system: it builds a job record and calls
`FUN_1424313e0` with `{0x10000001e5, &UNK_1455e3fb0, &UNK_1455e3de0}` (the two leaked strings above)
— i.e. **the load is asynchronous and named after its source file**. **CONFIRMED** (the literals are
the two string addresses).

### 3.2 Textures stream as `StreamedPage`

| address | string |
|---|---|
| `0x1455e3720` | `D:\Projects\Anno8MS\Source\Components\RenderEngine\Common\Terrain\StreamedTexture.cpp` |
| `0x1455e38a0` | `void __cdecl rd3d::CStreamedTexture::DoActualSplitImageDataLoading(struct rd3d::StreamedPage &)` |
| `0x1456034b8` (UTF-16) | `StreamedPage.pHeightTexture {}` |
| `0x145603500` (UTF-16) | `StreamedPage.pTexture (NormalMap) {}` |
| `0x1455e1540` | `…\RenderEngine\Fusion\Manager\TextureManagerFS.cpp` |

The streaming policy updater is `rd3d::CTextureStreaming::UpdateEngineSettings` (present in the
`rd3d::` string list of §7; its address was not recorded here, which is why it has no row above —
do not read the neighbouring rows as its address).

So a 117 terrain texture page is a `StreamedPage` with a **height texture** and a **normal-map
texture** target, filled by a **split-image load** (`DoActualSplitImageDataLoading`) that is handed
the page by reference. **CONFIRMED** for that structure (strings + the `StreamedPage &` parameter
form); how a page is subdivided between the two targets, and who issues the load, is **UNKNOWN**.

### 3.3 The 1800 residency budget shape is not present in 117

1800's budget is `14f993842 CMP dword ptr [RDI + 0x24],0x5000000` (80 MiB, *ADOPTED*). In 117:

- the three most likely encodings of that compare were searched byte-for-byte —
  `81 7F 24 00 00 00 05` (`cmp [rdi+0x24],0x5000000`), `81 7B 24 00 00 00 05` (`[rbx+0x24]`),
  `81 7E 24 00 00 00 05` (`[rsi+0x24]`) — **0 hits each** over the whole image;
- `B9 00 00 00 05` (`mov ecx,0x5000000`) has **4 hits, all in the data region `0x145exxxxx`**, none
  on an instruction boundary in a code block;
- the string inventory has **no engine symbol** for `Residency`, `Budget`, `Streaming` or
  `PageCache` (`find` on each: `Residency` → 2 D3D12 debug-layer enum names; `Budget` → 31 hits, all
  gameplay/trade/telemetry; `Streaming` → 0; `PageCache` → 0).

**NOT FOUND** for a *mesh* budget. The honest consequence: **do not carry the 1800 80 MiB constant into
a 117 renderer.** 117 also does not appear to need it in the same place, because the unit it streams (a
mesh cluster) is a different size class — and for *textures* 117 does have a budget, but a computed
per-tier one: **§3.5**.

### 3.4 Is a request issued from the visibility test?

In 1800 the page request sits **inside** the per-node visibility test (`ComputeTerrainNodeVisibility
AndTransform 0x141dcfe00` calls `FUN_141dcfb40`, *ADOPTED*). For 117 this was **not** established:
`LoadMeshCluster`'s callers were not enumerated beyond its own lambda, and no call site of
`0x1423e73b0` from a visibility visitor was observed. **UNKNOWN** (§8).

### 3.5 The residency budget **does** exist in 117 — per tier, computed, and not a literal

§3.3 records that 1800's `0x5000000` compare has no 117 counterpart. That is still true, but 117 has
a budget — it is simply **derived per texture-quality tier** instead of being compared against a
literal. `rd3d::CTextureStreaming::UpdateEngineSettings` is `FUN_1423fd460` (string `0x1455e4a08`,
its only xref `0x1423fd4d7`; `.pdata 0x23fd460..0x23fd70b`). Its body is:

```c
tier = *(uint *)([0x14735b4f0] + 0x1e8);            // texture-quality tier
… log "rd3d::CTextureStreaming::UpdateEngineSettings" with the tier …
plStack_68 = 0x600;  pplStack_60 = 0x28a;  uStack_58 = 500;      // three per-tier multipliers
t   = (tier > 2) ? 2 : tier;                                     // clamped at 2
m   = (&plStack_68)[t];
budget = (long)m * 0x100000;                        // <-- MULTIPLIER × 1 MiB
*(u64 *)(streaming + 0x148) = budget;               // the budget field
if (streaming + 0x16dc) {                            // "reduced budget" mode
    a = budget - 0xfa00000;                          //   budget − 250 MiB
    b = (m & 0xfffffffffff) << 0x13;                 //   m × 0.5 MiB
    *(u64 *)(streaming + 0x148) = (a < b) ? a : b;
}
if (streaming + 0x16db && !reduced && [0x1474f56c8]+0x161 == 0 && [0x1474f56c8]+0x128 > 0x200000000) {
    // allowance from memory above 8 GiB (0x200000000)
    *(u64 *)(streaming + 0x148) = ([0x1474f56c8]+0x128 - 0x200000000) / {0xa,0x14,0x28}[t] + budget;
}
*(u32 *)(streaming + 0x16c8) = {5,4,3}[t];
*(u32 *)(streaming + 0x16cc) = {2,3,4}[t];
*(u32 *)(streaming + 0x16d0) = {5,6,7}[t];
```

All three tables are **instruction-verified**, and so is the clamp value: the code does
`1423fd494 CMP ESI,R13D` / `1423fd5bd CMP ESI,0x2` / `1423fd5c0 CMOVA ESI,R13D`, i.e. `R13D = 2`, and
the three stores read `[RBP-0x29 + t*4]` / `[RBP-0x19 + t*4]` / `[RBP-0x9 + t*4]` into
`+0x16c8` / `+0x16cc` / `+0x16d0` (`1423fd6b8`–`1423fd6d0`), with the array cells set at
`1423fd68a` = 3 (`[RBP-0x21]`), `1423fd691` = `R13D` (`[RBP-0x19]`), `1423fd695` = 3, `1423fd69c` = 4,
`1423fd6a3` = 5, `1423fd6aa` = 6, `1423fd6b1` = 7.

So the 117 texture-residency budget is:

| quality tier | multiplier | budget |
|---:|---:|---:|
| 0 | `0x600` | **1536 MiB** |
| 1 | `0x28a` | **650 MiB** |
| 2 (also 3+) | `500` | **500 MiB** |

stored in the streaming object at **`+0x148`**, with a reduced mode (`+0x16dc`) that takes
`min(budget − 250 MiB, tier × 0.5 MiB)`, and an *additional* allowance when
`[0x1474f56c8]+0x128` (a memory figure) exceeds **8 GiB** (`0x200000000`), divided by
`{10, 20, 40}` per tier.

**CONFIRMED at instruction level** (`verify 0x1423fd460`): `1423fd488 MOV ESI,dword ptr [RAX + 0x1e8]`
(the tier), `1423fd5bd CMP ESI,0x2` + `1423fd5c0 CMOVA ESI,R13D` (the clamp),
`1423fd5a5 MOV qword ptr [RBP - 0x9],0x600` / `1423fd5ad … ,0x28a` / `1423fd5b5 … ,0x1f4`
(the three multipliers; `0x1f4` = 500), `1423fd5c9 SHL R8,0x14` (**× 0x100000**),
`1423fd5cd MOV qword ptr [RBX + 0x148],R8` (the budget store),
`1423fd5f1 LEA RAX,[R8 - 0xfa00000]` + `1423fd5fe CMOVC RCX,RAX` + `1423fd60b MOV [RBX + 0x148],RCX`
(the 250 MiB reduction mode), `1423fd637 MOV RAX,0x200000000` + `1423fd675 MOV [RBX + 0x148],RAX`
(the 8 GiB allowance) and `1423fd6bc MOV dword ptr [RBX + 0x16c8],EAX` (the first per-tier integer).
**INFERRED**: that `+0x148` is the texture-streaming byte
budget (the class name and the field's use are the evidence; no consumer of `+0x148` was decompiled),
and that the three per-tier integers are mip/LOD or resolution limits — their **values** are verified
as `{5,4,3}` / `{2,3,4}` / `{5,6,7}` by tier (the array cells at `1423fd68a/691/695/69c/6a3/6aa/6b1`
and the three reads at `1423fd6b8/6c2/6cc`), their **meaning** is not.

**This is the one place where the 1800 and 117 numbers must not be mixed up:** 1800 caps *mesh page
payload* at 80 MiB (`0x5000000`); 117 caps *textures* at 500–1536 MiB depending on the quality tier,
and its mesh streaming is throttled by a **count** (3 in flight, §3.1), not by a byte budget.

---

## 4. Draw submission

### 4.1 Instance buffers, GPU-produced draw args, `ExecuteIndirect`

117's submission is buffer-driven. Every buffer is named in the binary:

| address | string |
|---|---|
| `0x1455fea50` | `cInstanceDataBuffer` |
| `0x1455feca8` | `cModelInstanceDataBuffer` |
| `0x1456048b0` / `0x145604890` | `ModelInstanceDataBuffer` / `ModelInstanceDataUpdateBuffer` |
| `0x1455fe968` | `cModelGPUCulledInstanceData` |
| `0x145600a28` | `PropObjectStagingBuffer%u` |
| `0x1455fea40` / `0x1455fea20` | `cDrawArgs` / `cInputDrawArgs` |
| `0x1455fe928` | `ModelGPUCull_DrawArgs` |
| `0x1455ed500` | `cIndirectDrawArgs` |
| `0x1455e2fc8` / `0x1455fe9e8` | `SplineInstanceDataBuffer` / `cSplineCullInstanceDataBuffer` |
| `0x1455d58a8` | `ExecuteIndirect` |

The flow the names describe — instance data → GPU culler → draw args → `ExecuteIndirect` — is
**CONFIRMED** as the set of objects that exist and are bound by name; the *code* that issues the
`ExecuteIndirect` was not decompiled (**UNKNOWN** which pass, and whether any path still issues a
plain `DrawIndexedInstanced`).

**`PropObjectStagingBuffer%u`** is a *numbered* staging buffer — INFERRED: props are staged per
frame/slot into rotating buffers, consistent with `cModelGPUCulledInstanceData` carrying them as
"models".

### 4.2 Bindless material tables

`rd3d::CMaterialManagerFS::CreateBindlessMaterialTables` (`0x1455e1810`) with
`cBindlessTextures` (`0x1455d53d8`), `BindlessTables` (`0x1455e0dd0`),
`BindlessDescriptorTableTypes` (`0x1455e06b8`), `cCurrentBindlessTextureLODs` (`0x1455d4628`) and
`INVALID_BINDLESS_TEX_INDEX` (`0x145602fb8`). The effect-file grammar even has a `EF_BINDLESS` token
(`0x145615ea0`) and the engine rejects "arrays of resources" outside a bindless table
(`0x1455e0170`: *"We currently only support arrays of resources in bindless descriptor tables!"*).

**CONFIRMED.** Consequence: 117 material binding is **index-based into bindless tables**, so a
per-draw root-constant rewrite per material is not the 117 model.

### 4.3 The batching / merge key is not established

1800 merges prop instances by **(mesh, material id)** in `rd3d::OptimizeProps 0x141df4470`
(*ADOPTED*). 117 has **no `OptimizeProps` string** (`find OptimizeProps` → 0 hits); the only
`Optimize*` names in the `rd3d::` method sweep are `rd3d::OptimizeTransformers`
(`0x1455e5610`), `rd3d::OptimizeFileConfig` (`0x1455e5630`) and `rd3d::OptimizeCfg`
(`0x1455e5f58`) — all config/transform transformers, unrelated to draw merging. **NOT FOUND** — but
note that a name's absence is weak evidence (§8): the 1800 name came
from a symbol table, and 117's symbol table is not usable (RTTI obfuscated to four-letter codes,
10-GHIDRA.md (`10-GHIDRA.md`, not in this project) §4).

What *is* established is the shape: a `cInstanceDataBuffer` per (whatever the group is) plus GPU
culling into `cDrawArgs` — i.e. **117 batches by instance buffer, not by per-instance draw calls**.

### 4.4 The emit path, followed from the thunk to the per-object submit

This is the furthest the chain could be followed this pass; it stops at an indirect call, and says so.

**Step 1 — the pass body.** The thunks for `CutOut (G-Buffer)`, `Model before decals (G-Buffer)`,
`Terrain (G-Buffer)` and the other shared registrations all jump to `FUN_142432860` (§1.2c). Its body
(decompiled) is:

```c
if ((*(char *)(pass + 0x80) != 0) &&
    ((kindTable = ((kind + 0x46) * 0x10 + [0x14735b590])), kindTable[1] != 0))
{
    (**(code **)(**(long **)(pass + 0x90) + 0x10))();     // five state/RT bindings
    (**(code **)(**(long **)(pass + 0x98) + 0x10))();
    (**(code **)(**(long **)(pass + 0xa0) + 0x10))();
    (**(code **)(**(long **)(pass + 0xa8) + 0x10))();
    (**(code **)(**(long **)(pass + 0xb0) + 0x10))();
    if ([0x14735b5a8]+0x20 != 0 && *([0x14735b5a8]+0x20) + 0x60 != 0)
        (**(code **)(**(long **)(pass + 0x38) + 0x10))(); // one conditional binding (shadow?)
    node = *(*(long **)kindTable);                        // an intrusive tree, 0x19 = the leaf/color byte
    while (!node->leaf) { … in-order walk …; if (node[5] != node[6]) FUN_1424384a0(); }
}
```

So **the per-geometry-kind container is at `[0x14735b590] + 0x460 + kind * 0x10`** (the `(kind + 0x46) *
0x10` expression), the walk is an intrusive tree, and one object is emitted per non-empty node.
**CONFIRMED** (the expression, the five `+0x90..+0xb0` bindings, the `+0x38` conditional, and the tree
walk with the `0x19` leaf byte are all in the decompiled body).

**Step 2 — the per-object emit.** `FUN_1424384a0(pass, ?, island, node, list, kind)`. It
(a) gates on eleven conditions — the `+0x390` bit 2 of the object, `+0x250`, `*(+0x21c)`, a table at
`[0x14735b590] + 0x520 + *(int*)(obj+0x1e8)*8`, `obj+0x155`, `pass+0x10`, `pass+0x80`;
(b) queries `FUN_1424e6b70(...)` for a count and iterates it;
(c) writes the object's constants into the pass block:

| pass field | value | source |
|---|---|---|
| `pass+0x40` (16 B) | `obj+0x44` packed with `obj+0x4c` | object origin |
| `pass+0x50` (16 B) | `obj+0x50` packed with `obj+0x58` | object extent |
| `pass+0x60`, `+0x64` | `(float)*(uint*)(obj+0xa4) * *(float*)(obj+0xb0)`, and `obj+0xa8` likewise | **the same island resolution/scale pair as the LOD** (§2.4b) |
| `pass+0x68` | `*(u32*)(obj+0xb0)` | the unit scale again |
| `pass+0x6c`, `+0x70` | `x/(2x+2y)` and `y/(2x+2y) + 0.5/(2x+2y)` from `obj+0x280` / `obj+0x288` | a 0..1 mapping of the object inside its page |
| `pass+0x74`, `+0x78` | `[0x14735b590]+0x370` / `+0x374` | a global pair |

(d) then walks the instance list `*list .. list[1]` and, per record, branches on bits **`>>0x1a & 1`**
and **`>>0x1b & 1`** of the record's first dword before calling
`(**(code **)(*ctx + 0x58))()` — where `ctx = *(long *)(*(long *)([gs:0x58] + 0x180) + 0x10)`, i.e. a
**per-thread render context**. The call itself is **instruction-verified**:
`1424388ae CALL qword ptr [RAX + 0x58]`, with `142438724 VMOVSS dword ptr [RDI + 0x60],XMM0` for the
constant write and `142438bd0 MOV RCX,qword ptr [RCX + 0x1b8]` tying the emit to the pending sub-item of
§1.5b. **decompiled-body only** for the record walk and the two branch bits; the branch targets
(`code_r0x00014243888e`, `code_r0x000142438c13`) were not decompiled.

**Where this stops.** The submit is an **indirect call, `[ctx+0x58]`**, on a thread-local object whose
vtable was not resolved. No raw D3D12 slot appears in the function at all — a targeted
`searchbytes` for `call [rax+0x68]` (D3D12 `DrawIndexedInstanced`, slot 13), `call [rax+0x1d8]`
(`ExecuteIndirect`, slot 59) and `call [rax+0x70]` (`Dispatch`) **inside `0x1424384a0..0x142439100`
returns 0 hits each**, which is consistent with the engine routing every submit through its own
wrapper. **So "117 issues instanced or per-instance draws" is still UNKNOWN**; what is now proven is
*where* the submit happens (`[ctx+0x58]` per instance record) and *what* state precedes it.

### 4.5 The object container, and the shadow variant of the same pass

Both `FUN_142432860` (geometry) and `FUN_1423ef9b0` (`Terrain Shadow`, thunk `0x1422abbd0`) walk the
**same container layout**, which pins the object tree down:

```
container node:  +0x00 / +0x08 / +0x10   tree links (left / right / parent)
                 +0x19                   leaf/colour byte (walk ends when != 0)
                 +0x20                   instance descriptor A (passed to the context)
                 +0x28                   tested non-null before the emit
                 +0x30 / +0x40           further descriptors, selected by the +0x54 flag
                 +0x54                   bit 0 selects descriptor +0x40 instead of +0x30
```

**Instruction-verified** in `FUN_1424384a0`: `142438894 CMP qword ptr [RSI + 0x28],0x0`,
`1424388a2 LEA R8,[RSI + 0x20]`, `1424388c4 LEA RDX,[RSI + 0x30]`,
`1424388d0 TEST byte ptr [RSI + 0x54],0x1`, `1424388d6 LEA RDX,[RSI + 0x40]`. The tree walk itself
(links at +0x00/+0x08/+0x10, the `0x19` leaf byte, `node[5] != node[6]` in the decompiled body) is
**decompiled-body only**; the offsets above are the ones the instructions touch.
**Correction (2026-11-15).** An earlier revision of this table put the instance vector at
`+0x28..+0x30`. That was the decompiler's `plVar5[5] != plVar5[6]`, which is relative to the
*container root*, not to the node. The instructions show the node's descriptors at **+0x20 / +0x28 /
+0x30 / +0x40** with the selector at **+0x54**, and that is what the table now says.

**The submit call, in full (instruction-verified).** The receiver really is the thread-local context,
and the chain is exactly four loads:

```
142438594  MOV RCX,qword ptr GS:[0x58]        ; the TLS pointer array
1424385b1  MOV RCX,qword ptr [RCX]            ; the engine TLS block
1424385ac  MOV EAX,0x180
1424385cb  MOV RCX,qword ptr [RAX + RCX*0x1]  ; block + 0x180   -> the per-thread object
1424385e1  MOV R14,qword ptr [RCX + 0x10]     ; R14 = ctx
…
142438894  CMP qword ptr [RSI + 0x28],0x0     ; node has an instance descriptor?
142438899  JZ  skip
14243889f  MOV RAX,qword ptr [R14]            ; ctx vtable
1424388a2  LEA R8,[RSI + 0x20]                ; arg3 = &node[+0x20]
1424388a6  XOR R9D,R9D                        ; arg4 = 0
1424388a9  XOR EDX,EDX                        ; arg2 = 0
1424388ab  MOV RCX,R14                        ; arg1 = ctx
1424388ae  CALL qword ptr [RAX + 0x58]        ; ctx->vtable[0x58](ctx, 0, &node+0x20, 0)
```

so the submit is **one call per node**, not per instance, and it is handed a *descriptor pointer*
(`node+0x20`). A second call at `1424388e6` (`MOV RAX,[R14]`, `XOR R8D,R8D`, `MOV RCX,R14`) passes
`node+0x30` or `node+0x40` (chosen by `[RSI+0x54] & 1`) — a second descriptor on the same context.
**CONFIRMED** for the chain, the argument setup and both call sites.

The two differ in exactly three places:

| | geometry pass `FUN_142432860` | `Terrain Shadow` `FUN_1423ef9b0` |
|---|---|---|
| container | per-kind table, **instruction-verified**: `142432891 LEA RBX,[RSI + 0x46]` + `142432895 SHL RBX,0x4` (i.e. `(kind + 0x46) * 0x10`, added to `[0x14735b590]`) | a **single fixed container** — the decompiled body renders it as `[0x14735b590] + 0x4b0`, but **`0x4b0` does not appear in the instructions** (`disasm 0x1423ef9d0..0x1423efa40` shows only the gate), so the offset is **UNVERIFIED** and must not be quoted |
| extra setup | — | `1423efa1f MOV RCX,[RCX + 0x120]` then `1423efa39 CALL qword ptr [RAX + 0x10]` with `R8B = 3`, `[RSP+0x20] = 0xff`, `[RSP+0x28] = 0`, `R9D = 0`; then `1423efa3c MOV EDX,0x6` before the setup call. **Instruction-verified.** |
| per-node emit | `FUN_1424384a0` (its `CALL qword ptr [RAX + 0x58]` at `1424388ae` is the submit) | `FUN_142438cc0` — **decompiled body only**, not instruction-verified |

`Terrain Shadow`'s gate is **instruction-verified** in full (`disasm 0x1423ef9b0`):
`1423ef9da MOV RAX,[0x14735b590]`, `1423ef9e1 MOV RDX,[RAX+0x540]` + `1423ef9ed CMP byte [RDX+0x155],0`,
`1423ef9f6 CMP byte [RAX+0x548],0`, `1423ef9ff CMP qword [RAX+0x578],0`,
`1423efa09 MOV RDX,[RAX+0x580]`, `1423efa15 CMP qword [RAX+0x588],0` — each followed by
`JZ 0x1423efa67` (the early-out). The three-buffer triple is the same shape as §1.5b's tile buffers
and the family §2.2 names (`terrainShadowCullDrawArgs`, `Terrain_ShadowCull_DrawArgsBuffer`,
`cTerrainShadowCullResultBuffer`). **CONFIRMED** for the gate; **not established** for the container
offset.

**And the shadow emit uses the same submit slot.** `FUN_142438cc0` (decompiled) ends in
`(**(code **)(*plVar5 + 0x58))()`, with `plVar5` taken from the same thread-local chain
(`**(long **)([gs:0x58]) → +0x180 → +0x10`), and writes the shadow-specific constants
`param_4+0xe0` / `param_4+0xe8` first. So **all opaque geometry — main pass and shadow casters —
is submitted through one entry, `[ctx+0x58]`**, and only the resolve/dispatch slots (`0xe0`, `0xe8`)
differ between paths. **CONFIRMED** (call site + the TLS chain).

---

## 5. What contradicts "117 is 1800 with a deferred terrain pass"

Each item below is a place where carrying 1800's forward path (or an "1800 + psTerrainDeferred"
model) into 117 would be wrong. Every one is tied to the finding above.

1. **There is no `psTerrainDeferred`.** §1.5. The terrain is `Terrain (G-Buffer)`,
   `Terrain (Forward PreZ)` and `Terrain (forward)` — three registered variants of one `MT_TERRAIN`
   slot. A 117 renderer must choose a *path*, not add a pass.
2. **The pass model is two-level, not a flat list.** §1.2–1.3: 29 pass implementations × 27 `MT_`
   slots = 162 bindings, dispatched by a **byte array** through **`vtable+0x18`**, gated on the MT
   slot being live. 1800's `ctx+0x10..+0x18` vector + `vtable+0x28` (*ADOPTED*) has no 117 analogue.
3. **There are 49 `MT_` render-type slots**, not 26 renderers + 40 managers (*ADOPTED* for 1800).
   §1.2. `MT_TERRAIN`, `MT_MODEL`, `MT_PROP`, `MT_CLOTH`, `MT_DECAL`, `MT_GHOST`, `MT_RAYTRACE`,
   `MT_POSTEFFECT`, `MT_GUI`, … — culling, sorting and markers are all keyed by this enum, so a
   renderer that does not reproduce it cannot reproduce the frame order.
4. **The deferred resolve is tiled *and* clustered**, with a compute tile-classification pass and an
   **indirect dispatch** (`Deferred_DispatchArgsBuffer`), plus `CClusteredShading`. §1.5.
5. **117 has hi-Z, SSR, screen-space shadows, raytracing and path tracing.** §2.3, §1.2
   (`Hierarchical Z Generation`, `SSR computation`, `Screen Space Shadows`, `Build TLAS`,
   `Raytrace AO/GI`, `Raytrace Reflections`, `Path Tracing`, `Path Tracing Screenshot
   Accumulation`). 1800's absence of hi-Z is *ADOPTED*; do not re-use that scan result for 117.
6. **117 has one GPU culler, not two.** §2.2: `model_culler.fx` exists, `prop_culler.fx` does not.
   Props are staged as models (`PropObjectStagingBuffer%u` → `cModelGPUCulledInstanceData`).
7. **Culling is a visitor tree, not a priority heap with a chunk cap.** §2.1: `CVisibilityTree::
   ForAllObjects`, 0x50-byte nodes, visitor slots `+0x10`/`+0x20`. 1800's
   `SelectVisibleTerrainChunks` + `settings+0x170` cap (*ADOPTED*) has no 117 counterpart found.
8. **Streaming is clustered, not paged, and there is no 80 MiB budget.** §3.1, §3.3. The only
   number that survived is the **3-in-flight** limit — and it now throttles mesh clusters.
9. **Materials are bindless.** §4.2. 1800's per-material binding model is not the 117 model.
10. **117 ships frame generation, upscaling and vendor SDKs in the render path**: `rd3d::CDLSS`
    (`EnableFrameGen`/`DisableFrameGen`/`RunUpscaling`), `CFSR`, `CXeSS`,
    `rd3d::CUpscaling::SelectUpscaler`, `rd3d::CStreamlineSDK`, plus the settings keys
    `FrameGeneration` (`0x1455ca430`), `AntiLag` (`0x1455ca440`), `Reflex` (`0x1455ca450`),
    `DLSSRayReconstruction` (`0x1455ca458`); as passes, `Sets Render Targets for Frame Gen`
    (pass `0x01`), `Pre Upscale`/`Upscale`/`Post Upscale` (passes `0x1c`/`0x1d`). A renderer that
    ignores them still renders, but not at the same resolution ladder.
11. **Provenance differs.** 117 leaks its own source tree: `D:\Projects\Anno8MS\Source\Components\
    RenderEngine\…` (9 `.cpp` paths, listed by the `find Anno8MS` command in §7) plus
    `E:\p4\anno8\Source\…` for the two grammars. The internal project
    is **`Anno8MS`**, and the `…FS` class suffix matches `Components\RenderEngine\Fusion\…` —
    INFERRED: `FS` = *Fusion* layer (the D3D12 abstraction: `CDevice3DFS`, `CCommandContextFS`,
    `CEffectFilePassFS`, `CPSOCreatorFS`). No 1800 equivalent of the `Fusion` split is claimed here.
12. **The deferred resolve has *two* paths and per-tier resource blocks.** §1.5b: the tiled resolve is
    taken only when `[0x14735b640]+0xbf0 & 1` is set and all three tile buffers (`+0xc10/+0xc18/+0xc20`)
    are non-null; otherwise `FUN_1424fb720()` runs. Both implementations pick their resource table by
    the mode byte `[0x1474f54b8]+0x3bc == 2` (base `0x368`) or not (base `0x2c0`) and are entered with
    the **tier index as their argument**, and the resolve itself is a **16×16** tile grid
    (`(w+0xf)>>4`). A renderer that implements "one deferred lighting pass" has implemented neither.
13. **The terrain LOD *math* survived; the *offsets* and *thresholds* did not.** §2.4b. 117 uses
    the same `max(0.001, d)`, the same `2·tan(fov/2)`, the same `K = 2^bias·512/h` with the same
    `2,304,000` budget and the same `1200` floor as 1800 — but `MinMeshLevel`/`MaxMeshLevel` are at
    `+0xd0`/`+0xd4` (1800: `+0xd8`/`+0xdc`), the resolution is at `+0xa4`/`+0xa8` (1800: `+0xac`),
    the pixel budget factor is `settings+0xe8` (1800: `+0xb0`) and the bias is `settings+0x1dc`
    (1800: `+0x16c`). And 117 adds a **`P >= 2.0` expand arm** plus a `0.5`/`0.125` output scale that
    1800's documented predicate does not have. So this is the one subsystem where "port the
    1800 rule" is right *in form* and wrong *in every constant's location*.

---

## 6. Viewer implications — what a 117 renderer must do differently

Each item names the finding it follows from. `src\` line numbers are read from the current tree
(2026-11-14); the engine side is §1–§4. Where the finding is UNKNOWN, the item says so instead of
inventing a rule.

1. **Do not model 117 as "1800 forward + a terrain deferred pass".** §1.5, §5.1. The minimum correct
   shape is: one geometry pass per `MT_` slot with a **path flag** (G-Buffer | Forward PreZ |
   forward), then a tiled+clustered deferred resolve. The viewer today has a fixed pass set
   (`src/IslandEditor.Viewer/Passes/`: `PropPass.cs`, `ShadowPass.cs`, `SkyPass.cs`, `WaterPass.cs`,
   `ReflectionPass.cs`, `PostChain.cs`, …) with no path flag.
2. **Reproduce the `MT_` enum before anything else.** §1.2. The 49 names are known
   (`0x1455cf9b0`), the 162 bindings are in audit/pass-registry-117.csv (`audit/pass-registry-117.csv`, not in this project).
   Without the enum, draw order, culling groups and markers cannot match; the viewer's per-feature
   `Pass` classes do not encode it.
3. **Dispatch through a pass-id byte list, not a hand-ordered `List<RenderPass>`.** §1.3:
   `engine+0x270..+0x278` is a byte array of pass ids, executed via `vtable+0x18`, gated on the MT
   slot. The viewer's `Passes/RenderPass.cs` is a base class with no id/MT and no byte-list
   scheduler.
4. **Port the LOD predicate, re-point its inputs.** §2.4b: `P = (error / (max(0.001, d) ·
   2tan(fov/2))) / K`, accept at `P <= 1.0` (or level 0), `K = 2^bias · 512/h` with
   `h = min(h·sqrt(factor·2,304,000 / area), 1200)`. 117 reads the ladder from `island+0xd0`
   (`MinMeshLevel`) / `+0xd4` (`MaxMeshLevel`) and the level resolution as `baseRes << level`; the
   class names are the shipped `rd3d.data` fields that 117's own reader table at `0x1422f5260`
   registers. The viewer already reads a terrain header, but the 117 constants
   (`MaterialMapWidth = GridWidth/4`, `MaxMeshLevel = 12`) differ from 1800
   (16-PORT-ENGINE.md (`16-PORT-ENGINE.md`, not in this project) §5.1, *ADOPTED* — measured there, not re-measured here),
   and the `P >= 2.0` expand arm has no viewer equivalent: the ladder must be re-derived, not copied.
5. **Add an indirect path for models, grass, particles and terrain shadows.** §2.2, §4.1. The
   viewer currently issues **one draw call per instance for props and terrain**: `0` occurrences of
   `ExecuteIndirect` in any `*.cs` under `src\`, and 16 `DrawIndexedInstanced` call sites, 14 of
   which pass a literal `1` for the instance count (`Dx12Viewer.Props.cs:1077,1239`,
   `Dx12Viewer.Terrain.cs:1377`, `Dx12Viewer.ShippedTerrainDraw.cs:468`,
   `Dx12Viewer.ShippedTerrainBake.cs:389`, `Dx12Viewer.Diagnostics.cs:277`,
   `Dx12Viewer.Frame.cs:38,50`, `Passes/ShadowPass.cs:258,333`, `Passes/SkyPass.cs:369`,
   `Passes/WaterPass.cs:735,740`, `Water/OceanPatchMesh.cs:308`). Only
   `Dx12Viewer.ShippedPlants.cs:924` and `PropGrassEffect.cs:618` are instanced (both pass a
   runtime `count`).
6. **Treat props as models for culling.** §2.2, §5.6. `Passes/PropCuller.cs` is a CPU culler; 117
   has no `prop_culler.fx` and stages props into the model instance stream. The GPU cull is
   `model_culler.fx` + `MODEL_CULLER_THREAD_GROUPS_X`.
7. **Do not port the 1800 residency budget — and do not replace it with 80 MiB.** §3.3/§3.5: the
   `0x5000000` compare shape is absent, and 117's actual budget is a **computed per-tier texture
   budget** (`{0x600,0x28a,500}[tier] × 1 MiB` into `+0x148`, with a 250 MiB reduction mode and an
   above-8 GiB allowance). A renderer that hard-codes either 80 MiB or 1536 MiB would be typing a
   number with no 117 source; the budget must be derived from the quality tier and the memory figure
   exactly as §3.5 shows, or printed as `RenderOmission`/`NOT FOUND`.
8. **Stream mesh clusters with the 3-in-flight throttle.** §3.1. The number is confirmed
   (`0x1423e73fc`), the unit is a cluster, and the load is a named async job; the viewer's current
   model builds the island up front (ENGINE-PERFORMANCE §8 W1, *ADOPTED* for 1800 — unchanged here
   because no 117 whole-island path was inspected).
9. **Expect hi-Z to change the culling result.** §2.3. 117 registers `Hierarchical Z Generation`
   and `SSR computation` on the same pass id; the viewer has no depth pyramid. Whether the culled
   set depends on it is **UNKNOWN** (§8) — this is a "must investigate before matching frames"
   item, not a rule to implement blind.
10. **Bind materials through bindless tables.** §4.2. `cBindlessTextures`,
    `CreateBindlessMaterialTables`, `EF_BINDLESS`. The viewer's per-draw constant write
    (`Dx12Viewer.Props.cs:1068` region as recorded in ENGINE-PERFORMANCE §W3, *ADOPTED*) is the
    1800-era cost model.
11. **Upscaling/frame-gen passes exist and are registered as passes `0x01`/`0x1c`/`0x1d`.** §5.10.
    A 117 renderer must at least know the resolution ladder; the exact behaviour is **UNKNOWN**.

---

## 7. Reproduce

All commands from the repository root; `ghidra.ps1` defaults to a single PyGhidra session.

```
# project facts (§0)
.\tools\annore\ghidra.ps1 --game 117 info

# 1. the pass registry (162 bindings) and its function boundaries
python -I tools\annore\pe_unwind.py "C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana\Bin\Win64\Anno117.exe" 22a9fa0
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1422a9fa0
.\tools\annore\ghidra.ps1 --game 117 callargs 0x1422a9fa0 0x1422b2700
.\tools\annore\ghidra.ps1 --game 117 disasm 0x1422a9fa0 0x1422ab7de
.\tools\annore\ghidra.ps1 --game 117 disasm 0x1422b2700 0x1422b27d0        # arg roles
.\tools\annore\ghidra.ps1 --game 117 ptrstr 0x1455cf9b0 49                  # the MT_ labels

# 2. the frame and its stage markers
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1422b6180 0x1422c8890 0x1422c8c20
.\tools\annore\ghidra.ps1 --game 117 verify 0x1422b67b0                     # byte list + vtable+0x18
.\tools\annore\ghidra.ps1 --game 117 verify 0x1422b6180                     # +0x240 loop, +0x78/+0x80
.\tools\annore\ghidra.ps1 --game 117 hex 0x1455c79e0 0xb0                   # PRESENT..EXECUTE_RENDER_PASSES
.\tools\annore\ghidra.ps1 --game 117 refs 0x1455c7a28 0x1455c7a58 0x1455c79f0
.\tools\annore\ghidra.ps1 --game 117 callers 0x1422b67b0 --depth 1      # EndFrame -> ExecuteRenderPasses

# 3. DefineRenderPassIO / deferred resources
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1422b2870
.\tools\annore\ghidra.ps1 --game 117 find deferred
.\tools\annore\ghidra.ps1 --game 117 find gbuffer
.\tools\annore\ghidra.ps1 --game 117 find psTerrain                # 0 hits

# 4. culling / streaming / submission vocabulary
.\tools\annore\ghidra.ps1 --game 117 find "rd3d::" --limit 250
.\tools\annore\ghidra.ps1 --game 117 find Anno8MS --limit 60       # the leaked source tree
.\tools\annore\ghidra.ps1 --game 117 find ExecuteIndirect
.\tools\annore\ghidra.ps1 --game 117 find DrawArgs
.\tools\annore\ghidra.ps1 --game 117 find GPUCull
.\tools\annore\ghidra.ps1 --game 117 find prop_culler               # 0 hits
.\tools\annore\ghidra.ps1 --game 117 find Bindless

# 5. visibility tree and mesh-cluster streaming
.\tools\annore\ghidra.ps1 --game 117 refs 0x1455d43d0
python -I tools\annore\pe_unwind.py "<117 exe>" a813540
.\tools\annore\ghidra.ps1 --game 117 verify 0x14a813540             # 0x50 stride, visitor slots
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1423e73b0
.\tools\annore\ghidra.ps1 --game 117 verify 0x1423e73b0             # CMP [RSI+0x2c],0x3

# 6. the 117 rd3d header field table (MinMeshLevel / MaxMeshLevel)
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1422f5260
.\tools\annore\ghidra.ps1 --game 117 refs 0x1455ca748 0x1455ca758

# 6b. the terrain LOD selector and its three functions
.\tools\annore\ghidra.ps1 --game 117 callers 0x1423e73b0 --depth 2      # -> FUN_1423ed940 / FUN_1423ef820
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1423ed940                # the descent + the 1.0 / 2.0 tests
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1423eeef0                # P
.\tools\annore\ghidra.ps1 --game 117 decomp 0x1423ef0b0 0x1423ef120    # 2tan(fov/2) and K
.\tools\annore\ghidra.ps1 --game 117 verify 0x1423ef120 | Select-String "0x14638"
.\tools\annore\ghidra.ps1 --game 117 const 0x14638cf10 0x14638cde8 0x14638cd9c 0x14638c5e4 0x14638c3d4 0x14638c830
.\tools\annore\ghidra.ps1 --game 117 callargs 0x1423ed940 0x1423e73b0 # cluster (x,y) shifted by the level

# 7. the recovered pass names (the seven that are not LEA'd next to their call)
.\tools\annore\ghidra.ps1 --game 117 hex 0x1455c5c00 0x860
.\tools\annore\ghidra.ps1 --game 117 hex 0x1455c7800 0x100

# 7. the searches that failed (absence claims, §8)
.\tools\annore\ghidra.ps1 --game 117 searchbytes "81 7F 24 00 00 00 05"
.\tools\annore\ghidra.ps1 --game 117 searchbytes "81 7B 24 00 00 00 05"
.\tools\annore\ghidra.ps1 --game 117 searchbytes "81 7E 24 00 00 00 05"
.\tools\annore\ghidra.ps1 --game 117 searchbytes "B9 00 00 00 05"
.\tools\annore\ghidra.ps1 --game 117 find Residency ; ... find Budget ; ... find Streaming ; ... find PageCache
```

The registration table in this document and in `audit/pass-registry-117.csv` was produced by
parsing the `disasm 0x1422a9fa0 0x1422ab7de` output with the string table
`%TEMP%\opencode\annore\inventory-117\strings.tsv`; the parser is a throwaway script in
`%TEMP%\re117\` (not added to `tools\`).

---

## 8. What could NOT be established, and what was tried

| item | status | what was tried |
|---|---|---|
| which pass issues `ExecuteIndirect`, and whether a plain `DrawIndexedInstanced` path survives | UNKNOWN | the chain is now followed to the submit (§4.4): thunk → `FUN_142432860` (per-kind container at `[0x14735b590]+0x460+kind*0x10`) → `FUN_1424384a0` (per-object constants) → `(**(code **)(*ctx + 0x58))()` per instance record, with `ctx = *(long*)(*(long*)([gs:0x58]+0x180)+0x10)`. The **vtable of that thread-local context was not resolved**, so the primitive is unknown. `searchbytes` for the raw D3D12 slots `+0x68` / `+0x1d8` / `+0x70` inside the emit function → 0 hits each. Earlier attempts: `find ExecuteIndirect` (1 hit, no xref), `find DrawArgs` (12), `find GPUCull` (5, all `ModelGPUCull_*`) |
| the **CPU merge/batch key** (1800: mesh + material id, `OptimizeProps 0x141df4470`) | NOT FOUND | `find OptimizeProps` → 0 hits; the `rd3d::` method sweep (176 matches) holds only `OptimizeTransformers` / `OptimizeFileConfig` / `OptimizeCfg`; no `Merge`/`Batch` engine symbol was located. 117's symbol table is unusable (RTTI obfuscated, 10-GHIDRA.md (`10-GHIDRA.md`, not in this project) §4), so an unnamed equivalent cannot be excluded |
| ~~the **residency budget**~~ | **RESOLVED for textures** (§3.5) | found by following the one xref to `rd3d::CTextureStreaming::UpdateEngineSettings` (`0x1455e4a08` → `0x1423fd4d7` → `FUN_1423fd460`): budget = `{0x600,0x28a,500}[tier] × 1 MiB` at `+0x148`. A **mesh** byte budget is still not found: three `cmp dword [r+0x24],0x5000000` encodings (0 hits each), `mov ecx,0x5000000` (4 hits, all in data), `find Residency`/`Budget`/`Streaming`/`PageCache` (no engine symbol) |
| ~~the **terrain LOD predicate**~~ | **RESOLVED** (§2.4b) | found in `FUN_1423ed940` by following `callers 0x1423e73b0`; `P <= 1.0` accept + `P >= 2.0` expand, `max(0.001,d)`, `2tan(fov/2)`, `K = 512/h` with the 2,304,000 budget and the 1200 floor. The earlier scan for a *named* LOD function failed because there is none: the selector is an un-named member of the cluster-tree module (`…\Terrain\TerrainMeshClusterTree.cpp`, `0x1455e3fb0`) |
| the **per-frame chunk/object cap** (1800: `settings+0x170`) | NOT FOUND | no counterpart found in the `CVisibilityTree` traversal (`ForAllObjects` has no counter), and no `ChunkBudget`/`BakeLimit` symbol in the inventory |
| whether the hi-Z pyramid **feeds** the visibility test | UNKNOWN | `Hierarchical Z Generation` is a registered pass (`0x1422aa65b`); no consumer traced. `refs` on the pass name string gives only the registration site |
| what the `engine+0x240..+0x248` vector holds (dispatched at `vtable+0x28` in `BeginFrame`) | UNKNOWN | instruction-level loop found (`0x1422b65d3`/`0x1422b65ec`); the vector's writers were not located. **Do not read it as "the pass list"** — the pass list is `engine+0x270` |
| the meaning of the registered **flag** word (values 0,1,2,4,8,0x10,0x14,0x18,0x20,0x32,0x36,0x64,0x72,0x200) | UNKNOWN | it is the 6th argument and the decompiled body writes it into the 0x30-byte record (`FUN_1422b2700`); no consumer of that field was read |
| ~~the **7 unparsed pass names**~~ | **RESOLVED** (§1.2) | the seven names are loaded through callee-saved registers; a second pass over the same disassembly plus `hex` of `0x1455c5c00..0x1455c6460` and `0x1455c7800..0x1455c7900` recovered all of them: `SSAO`, `Distance Cluster Shadow` ×4, `Rain`, `GUI`. The CSV is updated — **162/162 names** |
| what the `P` output scale (0.5 vs 0.125) and the `[0x14735b590]+0x160` multiplier are for | INFERRED | read from `FUN_1423eeef0`'s `vblendvps` arms and its final `MULSS`; no 1800 counterpart exists in the adopted description, and no consumer of the scaled value other than the `1.0`/`2.0` compares in `FUN_1423ed940` was found |
| the meaning of `island+0xa4` / `+0xa8` (two resolutions) beyond their use | INFERRED | the *uses* are proven in `FUN_1423ed940` (§2.4b); that they are a width/height pair is an inference from the two symmetrical expressions (`*(uint*)(lVar42+0xa4)*scale` and `*(uint*)(lVar42+0xa8)*scale`) |
| whether `island+0xd0` / `+0xd4` are the *shipped* `MinMeshLevel` / `MaxMeshLevel` (the names come from field use, not from a traced store) | INFERRED | `uStack_358 = *(uint*)(lVar42+0xd0)` gates descent and `uVar3 = *(uint*)(lVar42+0xd4)` gates the ceiling — consistent with min/max level; the store from the `0x1422f5260` reader into these offsets was **not** traced |
| whether the 162-byte list at `engine+0x270` is static per session or rebuilt per frame | UNKNOWN | the executor only reads it (`0x1422b694f`/`0x1422b6956`); its writer was not found |
| `CTerrainMeshClusterTree`'s cluster geometry (how a cluster maps to `.tmc` pages) | UNKNOWN | `LoadMeshCluster(uint,uint,uint,bool,bool)` is known by signature only; the tree's `Load` path is a job, and the job body was not decompiled |
| which field of the 0x30-byte registration record holds the variant thunk | UNKNOWN | the thunk is the 4th argument (`R9`) and the 129 thunks decode to 94 targets (§1.2c), but the store from that argument into the record/object was not located; the executor calls `pass->vtable[0x18]`, not a thunk |
| the meaning of the context slots `+0x58` / `+0x78` / `+0xe0` / `+0xe8` / `+0x198` / `+0x1a8` | INFERRED (positional) | the slots are instructions (§1.5b, §4.4); that `+0x198`/`+0x1a8` are barriers, `+0xe8`/`+0xe0` are the tiled/non-tiled dispatch and `+0x58` is the geometry submit is read from their position, not from a resolved vtable |
| the fields of the 0x48-byte state record | UNKNOWN | the stride (0x48), the two bases (`[0x14735b648]+0xe40` and `[[0x14735b648]+0x1558]`) and the field read at `record+0x44` are read out of `FUN_142623560`; the index map at `0x1455d3d40` was corrected from "record array" to "u32 index map" by `hex 0x1455d3d40 0x120` (§1.2c). No other field of the record was named |
| the present `SyncInterval` | See §13 (job 58): device slot 19 `0x14236ab00` calls IDXGISwapChain slot 8 `Present([wrap+0x40], [wrap+0x44])` at `0x14236abad`; SyncInterval comes from `CEngineSettings+0x70` via `0x1423693b0..b4`/`0x144995906..909`. Earlier note `CALL [RAX+0x108]` on `[0x14735b620]` (`0x1422b6c16`) is a different callback/path (INFERRED) |

---

## 9. Evidence index (one line per finding)

| finding | evidence |
|---|---|
| engine singleton | `0x1422b67c9 MOV RDI,[0x1474f54b8]` (ExecuteRenderPasses), `0x1422b61a7 MOV RSI,[0x1474f54b8]` (BeginFrame) |
| 117 engine log names | strings `0x1455c7c68` `0x1455c7aa8` `0x1455c7b90` `0x1455c76c8` `0x1455c7c18` `0x1455c8a98` `0x1455c8d40` |
| no `ExecutePassList` in 117 | `find ExecutePassList` → 0 hits (133,132 strings) |
| 162 pass registrations | `callargs 0x1422a9fa0 0x1422b2700` → "162 call site(s)" |
| registration arg roles | `0x1422b2725 MOVZX ESI,DL` / `0x1422b2728 MOVZX EDI,R8B` / `0x1422b272c CMP RSI,RAX` / `0x1422b2792 MOV R14,[RAX+RSI*8]` / `0x1422b27cd MOV RCX,[RBP+RDI*8+0x90]` |
| 29 pass ids, 27 MT slots | derived from the 162 rows (CSV), `0x1422b2721 SAR RAX,0x3` bound |
| the 49 `MT_` labels | `ptrstr 0x1455cf9b0 49`; `0x1422b6821 MOV EBP,0x31`, `0x1422b681a LEA RBX,[RDI+0x90]` |
| pass execute = `vtable+0x18`, byte list at `+0x270` | `0x1422b694f`/`0x1422b6956`/`0x1422b6962`/`0x1422b696c`/`0x1422b6975`/`0x1422b6987` |
| frame stage order | `0x1422b68b4` (PRERENDER (Main)) → `0x1422b68e3` (PRERENDER: %hs) → `0x1422b6a9b` (EXECUTE_RENDER_PASSES) → `0x1422b6af0` (POST_RENDER) → `0x1422b6b56` (RESET) → `0x1422b6c88` (PRESENT) |
| passes execute in `EndFrame` | `callers 0x1422b67b0` → `0x1422c928f <- FUN_1422c8c20`; `callers 0x1422c8c20` → `0x1422be337`, `0x1422cc903`, `0x142425f08` |
| present | `0x1422b6c16 CALL [RAX+0x108]`, `RAX = *[0x14735b620]` |
| per-MT slot calls | `+0x70` `0x1422b6833`, `+0x90` `0x1422b6908`, `+0x98` `0x1422b6b1b`, `+0xa0` `0x1422b6b7d` |
| `engine+0x240` loop at `vtable+0x28` | `0x1422b65d3`/`0x1422b65da`/`0x1422b65ec` |
| `DefineRenderPassIO` writes 0x40 B records | decompiled `FUN_1422b2870`; string `0x1455c76c8` |
| G-buffer targets | `RT_GBUFFER_0_NORMALS` `0x1455ffe40` … `RT_GBUFFER_3_VELOCITY` `0x1455ffae8`; `cGBuffer*` `0x1455eec50..70` |
| tiled deferred | `data/shaders/fx/deferred_shading.fx` `0x145605ab0`; `DEFERRED_SHADING_TILE_SIZE_X` `0x145605bb0`; `Deferred_TileClassificationBuffer` `0x145605a88`; `Deferred_DispatchArgsBuffer` `0x145605b90` |
| clustered shading | `rd3d::CClusteredShading::Create` `0x1455ee358`; resources `0x1455ee2b8..0x1455ee3a0` |
| no `psTerrainDeferred` | `find psTerrain` / `find TerrainDeferred` / `find TerrainPass` → 0 hits |
| three terrain paths | registrations `0x1422aa0d5`, `0x1422aa1f1`, `0x1422aacd7` |
| visibility tree | `rd3d::CVisibilityTree::ForAllObjects` `0x1455d43d0` → `0x14a813540`; `0x14a813578`, `0x14a8135c5`, `0x14a813735`, `0x14a813741`, `0x14a813769` |
| model GPU culler + no prop culler | `model_culler.fx` `0x1455fecd0`; `ModelGPUCull_*` `0x1455fe8d8..928`; `find prop_culler` 0 hits |
| terrain shadow culling | `terrainShadowCullDrawArgs` `0x1455c6f38`; `cTerrainShadowCullResultBuffer` `0x1455e3d10` |
| hi-Z pass | registration `0x1422aa65b` ("Hierarchical Z Generation") |
| LOD fields read by 117 | `MinMeshLevel` `0x1455ca758` used at `0x1422f5505`; `MaxMeshLevel` `0x1455ca748` at `0x1422f5546` |
| mesh-cluster streaming, 3 in flight | `0x1423e73e6`, `0x1423e73fc CMP [RSI+0x2c],0x3`, `0x1423e743d INC`; signature string `0x1455e3de0` |
| texture streamed pages | `StreamedPage` `0x1455e38a0`, `0x1456034b8`, `0x145603500` |
| no 80 MiB residency compare | three `searchbytes` patterns (0 hits), `B9 00 00 00 05` (4 data hits), four `find`s (no engine symbol) |
| instance buffers / indirect | `cInstanceDataBuffer` `0x1455fea50`; `cDrawArgs` `0x1455fea40`; `cIndirectDrawArgs` `0x1455ed500`; `ExecuteIndirect` `0x1455d58a8` |
| bindless materials | `CreateBindlessMaterialTables` `0x1455e1810`; `cBindlessTextures` `0x1455d53d8`; `EF_BINDLESS` `0x145615ea0` |
| leaked 117 source tree | `find Anno8MS` → 326 hits; 9 `RenderEngine` paths, e.g. `0x1455e3fb0` (`TerrainMeshClusterTree.cpp`), `0x1455e3720` (`StreamedTexture.cpp`), `0x1455e1540` (`Fusion\Manager\TextureManagerFS.cpp`) |
| terrain LOD selector | `FUN_1423ed940`; accept `if ((fVar48 <= 1.0) \|\| (level == 0))`, expand `if ((2.0 <= fVar48) && ((key & 0x3c00000) != 0)) FUN_1423ef820()`; reached from `callers 0x1423e73b0` |
| LOD level ladder (117 offsets) | `uStack_358 = *(uint *)(lVar42 + 0xd0)` (min), `uVar3 = *(uint *)(lVar42 + 0xd4)` (max), `fVar11 = (float)*(uint *)(lVar42 + 0xa4) * *(float *)(lVar42 + 0xb0)`, `fVar45 = (float)(uint)((int)plVar34[1] << level)` |
| LOD P function | `FUN_1423eeef0`: `max(0.001, d)` (`0x3a83126f`), `/ (d * FUN_1423ef0b0())`, `/ FUN_1423ef120()`, `* 0.5 or 0.125`, `* [0x14735b590]+0x160` |
| `2 tan(fov/2)` | `FUN_1423ef0b0`: `fVar2 = FUN_14523ab40(*(float *)(view + 0xac) * 0.5); return fVar2 + fVar2;`, `view = [0x14735b550]+0x40 + *(uint*)([0x14735b550]+0x20) * 0x13e0` |
| pixel scale K | `FUN_1423ef120`: `1423ef1a5 VMULSS XMM2,XMM0,[0x14638cf10]` (2304000.0), `1423ef1d8 VMINSS XMM1,XMM7,[0x14638cde8]` (1200.0), `1423ef1e7` [0x14638cd9c] (512.0), `1423ef19d MOVSS [RBX+0xe8]`, `1423ef1f3 MOVSS [RBX+0x1dc]`, area via `1423ef154`/`1423ef183 CALL [RAX+0xd0]` |
| cluster key layout | `(level & 0xf) << 0x16 \| (x & 0x7ff) \| (y & 0x7ff) << 0xb` (decompiled body of `FUN_1423ed940`) |
| cluster addressing | `callargs 0x1423ed940 0x1423e73b0`: `1423ee511 ADD RCX,0xe8`, `1423ee50c SHRX EDX,ESI,EAX`, `1423ee507 SHRX R8D,EBX,EAX` |
| the seven recovered pass names | `hex 0x1455c5c00 0x860` → `SSAO` @`0x1455c6448`, `Distance Cluster Shadow` @`0x1455c6348`, `Rain` @`0x1455c7844`, `GUI` @`0x1455c5c18` |
| variant thunks per registration | `hex 0x1422ab7e0 0xbc0` → 16-48 B thunks (`1422ab850 ba 00 00 08 00` + `e9 06 7d 37 00`), 129 thunks / **94 distinct targets** (decoded in `%TEMP%\re117\thunks.csv`) |
| the shared mask implementation | `FUN_142623560` (`funcs` → `CALLERS=0`): mask at `+0x124`, `idx = *(uint*)(0x1455d3d40 + ((s*0x7c4acdd)>>0x1b)*4)`, accepted if `< 0x18`, record at `idx*0x48` inside `[0x14735b648]+0xe40` (or `[[0x14735b648]+0x1558]` when `[0x1474f54b8]+0x3bc == 2`), field read at `record+0x44` |
| the geometry pass body | `FUN_142432860`: five bindings at `pass+0x90/0x98/0xa0/0xa8/0xb0` (each `CALL [reg+0x10]`), conditional `pass+0x38`, per-kind container `((kind+0x46)*0x10 + [0x14735b590])`, intrusive-tree walk with the `0x19` leaf byte, `FUN_1424384a0` per non-empty node |
| the per-object emit | `FUN_1424384a0`: `pass+0x40/+0x50` from `obj+0x44/0x4c/0x50/0x58`, `pass+0x60/+0x64` from `obj+0xa4/+0xa8 × obj+0xb0`, `pass+0x6c`/`+0x70` from `obj+0x280/+0x288`, `pass+0x74/+0x78` from `[0x14735b590]+0x370/+0x374`, then `(**(code **)(*ctx + 0x58))()` per instance record with `ctx = *(long*)(*(long*)([gs:0x58]+0x180)+0x10)` |
| no raw D3D12 draw slot in the emit | `searchbytes "FF 90 68 00 00 00"` / `"FF 90 D8 01 00 00"` / `"FF 90 70 00 00 00"` over `0x1424384a0..0x142439100` → 0 hits each |
| the deferred tile size | `FUN_14264bcd0` (`0x14264c09f` region): `uVar14 = (int)width + 0xf >> 4`, `height + 0xf >> 4`, stored as a pair at `tier+0x88` — **16×16 tiles** |
| the tiled dispatch and its gate | `FUN_14264bcd0`: `if (([0x14735b640]+0xbf0 & 1) == 0) FUN_1424fb720(); else if (+0xc10 && +0xc20 && +0xc18) { … for (u=0; u<0x3c; u+=0xc) { if (FUN_1424e6b70()==1 && FUN_1424e6c50()) (**(code **)(*ctx+0xe8))(); } }` |
| the per-tier resource bases | `FUN_14264b790` / `FUN_14264bcd0`: `if ([0x1474f54b8]+0x3bc == 2) {base = 0x368; res = +0xc08} else {base = 0x2c0; res = +0xc00}`; entries `base+0x10/0x18/0x20/0x30/0x38/0x40/0x48/0x58/0x70/0x78/0x80/0x88/0xa4` |
| the shared thread-local context | `*(long **)(*(long *)([gs:0x58] + 0x180) + 0x10)` — used for geometry submit `[+0x58]` (§4.4) and for the deferred barriers/dispatch `[+0x198]`/`[+0x1a8]`/`[+0xe8]` (§1.5b) |
| the two resolve dispatch slots | tiled: `FUN_14264bcd0` `(**(code **)(*ctx+0xe8))()` inside `for (u=0; u<0x3c; u+=0xc)`; non-tiled: `FUN_1424fb720` `(**(code **)(*ctx+0xe0))()` inside `for (u=0; u<n; u++)` |
| the pending work item | `ctx+0x1b0` holds a **pointer** to the item being resolved (`FUN_1424e6b70`: `*(long *)(ctx + 0x1b0) = item`), `ctx+0x1b8` the current sub-item (`FUN_1424e6c50`), retired by `FUN_1424e6d30` via the sub-item `vtable+0x30`; both cleared by the resolve paths |
| hi-Z is a per-level pyramid build | `FUN_142650890` (thunk `0x1422abb10`): three bindings at `param+0x210/0x218/0x220`, `levels = *(int *)(ctx + 8) + 9`, `do { … (**(code **)(*ctx + 0xe0))(); … } while (… < levelCount)`, then `*(u64 *)(ctx + 0x1b0) = …` |
| the `0xe0` vs `0xe8` dispatch pairing (INFERRED) | `0xe0` used by `FUN_1424fb720` (non-tiled resolve) and `FUN_142650890` (hi-Z, per level); `0xe8` used only by the tiled resolve `FUN_14264bcd0`, which is also the only path gated on the draw-args buffer (`Deferred_DispatchArgsBuffer`) and the three tile buffers |
| the object container layout | both `FUN_142432860` and `FUN_1423ef9b0` walk nodes with tree links `+0x00/+0x08/+0x10`, leaf byte `+0x19`, instance vector `+0x28..+0x30`, emitting iff `node[5] != node[6]` |
| the shadow variant of the pass | `FUN_1423ef9b0` (`Terrain Shadow`, thunk `0x1422abbd0`): gate instruction-verified (`1423ef9e1 MOV RDX,[RAX+0x540]`, `1423ef9f6 CMP byte [RAX+0x548],0`, `1423ef9ff`/`1423efa09`/`1423efa15` for `+0x578/+0x580/+0x588`); setup binding `1423efa1f MOV RCX,[RCX+0x120]` + `1423efa39 CALL [RAX+0x10]` (R8B=3, [RSP+0x20]=0xff), then `1423efa3c MOV EDX,0x6`. Its container offset is **not** instruction-verified (§4.5) and the `+0x4b0` reading is withdrawn |
| the resolve work-item model | `FUN_1424e6b70` stores a **pointer** at `ctx+0x1b0` and returns the sub-item count; `FUN_1424e6c50` stores the accepted sub-item at `ctx+0x1b8` after its `vtable+0x28` returns non-zero; `FUN_1424e6d30` retires it via `vtable+0x30` and clears `ctx+0x1b8`/`ctx+0x1e8` |
| one submit slot for all opaque geometry | `FUN_142438cc0` (shadow emit) ends in `(**(code **)(*plVar5 + 0x58))()` with the same `[gs:0x58] → +0x180 → +0x10` context as `FUN_1424384a0` (main emit, §4.4); shadow constants go to `param_4+0xe0`/`+0xe8` first |
| the texture residency budget | `FUN_1423fd460` (`rd3d::CTextureStreaming::UpdateEngineSettings`, string `0x1455e4a08`, xref `0x1423fd4d7`): tier `[0x14735b4f0]+0x1e8` clamped at 2, multipliers `0x600`/`0x28a`/`500`, `× 0x100000`, stored at `+0x148`; reduced mode `+0x16dc` = `min(budget-0xfa00000, m<<0x13)`; above-8 GiB allowance from `[0x1474f56c8]+0x128` divided by `{0xa,0x14,0x28}` |
| the terrain-shadow cull gate | `FUN_1423ef9b0` requires `[0x14735b590]+0x540` (with `+0x155` set), `+0x548`, and `+0x578`/`+0x580`/`+0x588`, then binds `param+0x120` and calls `FUN_142432ac0()` |
| the shadow emit submits through the same slot | `FUN_142438cc0`: `(**(code **)(*plVar5 + 0x58))()` with `plVar5` from `[gs:0x58] → +0x180 → +0x10`, after writing `param_4+0xe0`/`+0xe8` |
| the submit call arguments (verified) | `14243889f MOV RAX,[R14]`, `1424388a2 LEA R8,[RSI+0x20]`, `1424388a6 XOR R9D,R9D`, `1424388a9 XOR EDX,EDX`, `1424388ab MOV RCX,R14`, `1424388ae CALL qword ptr [RAX+0x58]` — `ctx->vtable[0x58](ctx, 0, &node+0x20, 0)` |
| the thread-local context chain (verified) | `142438594 MOV RCX,GS:[0x58]`, `1424385b1 MOV RCX,[RCX]`, `1424385ac MOV EAX,0x180`, `1424385cb MOV RCX,[RAX+RCX]`, `1424385e1 MOV R14,[RCX+0x10]` |
| node descriptor offsets (verified) | `142438894 CMP qword [RSI+0x28],0`, `1424388a2 LEA R8,[RSI+0x20]`, `1424388c4 LEA RDX,[RSI+0x30]`, `1424388d0 TEST byte [RSI+0x54],1`, `1424388d6 LEA RDX,[RSI+0x40]` |
| viewer has no indirect path | `ExecuteIndirect` 0 hits over every `*.cs` under `src\`; 16 `DrawIndexedInstanced` call sites, 14 with instance count `1` |

---

## 10. MT_MATERIAL: CMaterialManager / CMaterialManagerFS, the 23 `.fxm` blueprints and how components/options reach shaders (job 114, 2026-12-27, installed exe + shipped files)

**Scope and evidence.** All addresses below were re-read in the installed `Anno117.exe` (bytes, strings, `short`/`code` dumps); every finding is **PROVEN** unless marked **INFERRED**/**UNKNOWN**. Code at addresses `>= 0x1478ed000` (section `.code` = Protected) was **not** inspected: such targets are recorded as UNKNOWN. The 23 shipped `data/shaders/materials/*.fxm` files are from `shaders.rda` (extracted via `anno_research 117 files`; 23 files, 77,284 bytes total). The shipped shader sources compared are 154 `.fxh` in `data/shaders/include/` and 119 `.fx` in `data/shaders/fx/`; `.fx` MaterialRef census covers all 119.

### 10.1 Manager identity, globals, vtables, methods (installed exe)

- **Factory (PROVEN).** Device factory `0x14235a470` (table-driven, cases 0..6/39 explicit) case **5** at `0x14235a73a`:
  - `0x14235a73a B9 70 1F 00 00` = `mov ecx,0x1f70` (8048 bytes), `0x14235a73f E8 AC 24 BC 02` = `call 0x144f1cbf0` (allocator), `0x14235a74f E8 9C 07 23 00` = `call 0x14258aef0` (constructor).
  - `0x14235a75c` writes primary vtable **`0x145570808`** (`48 89 03`), `+0x20` = **`0x145570910`**, `+0x240` = **`0x1455707d0`**. Factory field init: `+0x250=-1`, `+0x254=0`, `+0x248=-1` (qword), `+0x258=0`, `+0x268=-1`, `+0x26c=0`, `+0x260=-1` (qword), `+0x270=0`, `+0x280/+0x288/+0x290` vector zero, `+0x298` and `+0x9e8` built by `0x1423b68b0`, `+0x1138=0`, `+0x1140` hash table `0x144f1cfdc(rcx,0x40,0x18,...)`, `+0x1740` 24 qwords = 0, `+0x1800` 24 qwords = `0xFFFFFFFFFFFFFFFF`, `+0x1920..+0x1950` zero, `+0x1958=0`, `+0x195c=0`, `+0x1960` 24 x 0x40 array via `0x144f1cfdc(...,0x40,0x18,ctor 0x14238d600,dtor 0x14238d730)`, `+0x1f60/+0x1f68=0`, `+0x278[i32]=esi`.
  - **Global 1:** `0x14235a8d7 48 89 1D A2 49 11 05` = `mov [0x14746F280h], rbx` → **`[0x14746f280]` = manager object**; cleared in `0x14238d630` at `0x14238d667 48 C7 05 0E 1C 0E 05 00 00 00 00`.
  - **Global 2:** constructor `0x14258aef0` stores itself at **`[0x14746f5d8]`**: `0x14258b299 4C 89 35 38 43 EE 04` (`mov [0x14746F5D8h], r14`); helper `0x14258b310` zeroes it at `0x14258b326` (`mov qword [14746F5D8h],0`). Both globals sit in the BSS gap between `.impdata` (ends `0x1472d4c00`) and `.sbss` (starts `0x1474fc000`), so they are zero in the file and "no such address" in static dumps.
- **Class names.** String `"CMaterialManager"` `0x14559d1a0`; method-name strings `rd3d::CMaterialManager::CollectMaterialComponents` `0x14559d2b8`, `CollectFromAllEffectFiles` `0x14559d350`, `GetMaterialThreadSafe` `0x14559d388`, `OnFileWatchEvent` `0x14559d488`, `ParseMaterialBlueprint` `0x14559d3f8`, `CMaterialManagerFS::CreateBindlessMaterialTables` `0x145580100`, `BuildMaterialStructures` `0x1455802a0`. One object implements both roles.
- **Vtables (PROVEN, `slots`).**
  - Primary **`0x145570808`**, 32 slots: `+0x0 0x14238d630` dtor; `+0x8 0x1403d4d70`; **`+0x10 0x14238d750 → 0x14a64da30` (Protected, UNKNOWN)**; **`+0x18 0x14238d830 → 0x14a650780` (Protected, UNKNOWN)**; `+0x20 0x14238d950`; `+0x28 0x14238db00 → 0x14258b5c0`; `+0x30 0x142390370`; `+0x38..+0x48` stubs `0x140394bf0`; **`+0x50 0x14238db10`** (material buffers/index-table upload + bind); `+0x58..+0x88` stubs (`0x140394c00` at `+0x88`); `+0x90 0x142525fe0`; `+0x98 0x142392570` (generic vector release); `+0xa0 0x14238afc0` (generic vector release); **`+0xe8 0x14238faf0 → 0x14a653d80` (Protected)**; **`+0xf0 0x14238fdb0 → 0x14a656c40` (Protected)**; `+0xf8 0x14238e5b0` (frees layout/rebuilds via `0x14238e780`).
  - Secondary **`0x145570910`**, 15 slots: `+0x0 0x1423cdd64` thunk (calls `0x14238d630(arg1-0x20)`), `+0x8 0x14228a240`, `+0x50 0x142590040` (OnFileWatchEvent), `+0x70 0x140392b10`.
  - Tertiary **`0x1455707d0`**, 6 slots: `+0x0 0x1423cdd1c`, `+0x8 0x14238e4f0 → 0x14a653070` (Protected), `+0x10 0x14238e510 → 0x14a653300` (Protected; this is the only user of string `cGlobalMaterialIndex` `0x145580158`), `+0x28 0x140394c00`.
- **Objective fields (from ctor `0x14258aef0`, 978 B, and use sites).** `+0x00/+0x20/+0x240` vtables; `+0x60` hash map of material components (root sentinel; lookup via `0x140410690`), `+0x70` second component map; `+0xb8/+0xc8..+0xe8` hash map (effect/blueprint paths/cache; `+0xe8` bucket count); `+0xf8/+0x108..+0x128` hash map (effect path → material definition, used by `GetMaterialThreadSafe`); `+0x130` pointer to shared `CMaterialParser` (lazily allocated); `+0x138/+0x178` strings; `+0x140`/`+0x180`/`+0x190` material render-set maps/lists (used by `0x14258b970` cache eviction; `+0x148..+0x1a8` sizes/counters); `+0x1b8` ref-counted pointer set by protected code; `+0x208` 32-byte pool (`0x145593e88`), `+0x210/+0x218` free stack, `+0x228/+0x230` live cache vector; `+0x278[i32]` = parameter-set index (incremented in `0x14238e1f0` `(i[+0x278]-1)&1`); `+0x280..+0x290` vector of **0x60-byte component layout records** (max 24); `+0x298` and `+0x9e8` name→slot trees (built by `0x1423b68b0`); `+0x1138[i32]` = used bytes of `MaterialComponentIndexTable` row (`components*4`), `+0x113c[i32]` = row stride/capacity (aligned), `+0x1140` 64-bucket field map, `+0x1740` 24 pairs `{size[i32], stride[i32]}` per component, `+0x1800` 24 pairs `{range_start, range_end}` per component descriptor-table range, `+0x18c0/+0x18e0/+0x1900` three 24-dword slot tables (active index; `-1` when unused), `+0x1938..+0x1950` CPU vector for index-table rows, `+0x1950` GPU buffer handle, `+0x1958[i32]`, `+0x195c[byte]`, `+0x1960` **24 x 0x40-byte staging records** (`+0x18` data begin ptr, `+0x20` end, `+0x38` cap, `+0x30` GPU handle, `+0x3c` dirty byte; offsets `0x1978` and `0x199c` are `+0x18` and `+0x3c` of slot 0), `+0x1f60/+0x1f68`.
- **Methods (installed addresses, all named from strings or verified).**
  - `CMaterialManager::CMaterialManager` `0x14258aef0` (978 B); dtor `0x14238d630` (235 B), cleanup helper `0x14258b310`/`0x14258b5c0`.
  - `CollectMaterialComponents` **`0x14258c9f0`** (3935 B): enumerates `data/shaders/materials/*.fxm` (non-dev path string `0x14559d160` at `0x14258cafb`; dev path branch `0x14258ca46` joining `0x14559d130` + `".fxm"` `0x14559d228`), normalizes paths with `0x142590b50`, creates 112-byte component records (`0x144f1cbf0(112)` at `0x14258d0ce`), registers them in manager maps (`0x14258d2a1`, `0x14258d367`), logs `"Parsing material file {} failed"` (`0x14559d1b8`, at `0x14258d665`) and `"Error while parsing material file {} - Material {} already exists"` (`0x14559d1e0`, at `0x14258d52c`).
  - `CollectFromAllEffectFiles` **`0x14258d950`** (3509 B): enumerates `data/shaders/fx/*.fx` (`0x14559d320`; dev `0x1455852a0` at `0x14258d9e5`), builds 56-byte request objects (vtable `0x145595988`) and posts each via `0x140420f40(q[0x1472e65d0], home_10, obj, i, 0)` at `0x14258e031`.
  - `ParseMaterialBlueprint` **`0x14258bd00`** (2914 B; caller handler `0x1426b28c0` at `0x1426b290e`) and **`0x14258e710`** (1779 B; caller handler `0x1426b2610` at `0x1426b2676`): parse blueprint/effect material text with `CMaterialParser::Parse`, validate component/option names against the manager registry, log `"FX file {} references unknown material component {}"` (`0x14559d238` at `0x14258c120` / `0x14258e9a3`) and `"FX file {} references unknown option {} from material component {}"` (`0x14559d270` at `0x14258c3de` / `0x14258ec35`). `0x14258bd00` checks the `.fxh` suffix (`0x14543fef8`, `0x14258bd5d..88`), normalizes with `0x142590b50`, hashes (FNV-1a 64) into manager maps, calls `0x14258ee10` at `0x14258c5ca`. `0x14258e710` lazily creates the 136-byte `CMaterialParser` (vtable `0x145595a70`, `0x14afd0580` ctor, `0x14258e7d5`) or reuses manager `+0x130`; its verification loops walk root children (`+0x20..+0x28`) and per-component option lists.
  - `GetMaterialThreadSafe` **`0x14258f630`** (1164 B): normalizes the request name, hashes into map `+0xf8/+0x108` (mask `+0x120`); on miss it takes a cached object from the free vector `+0x210..+0x218` (calling `0x142692fb0` on the pool at `+0x208` when at least one entry is free, `0x14258f7a3..7b8`), pushes it into the live vector `+0x228`, writes its live index at `+0x90`, clears bit 3 at `+0x8c`, stores the config pointer at `+0x80`, and runs **`0x14afc6da0` (Protected, UNKNOWN)** at `0x14258f803`, logs `"Failed to get material for effect file {}"` (`0x14559d428` at `0x14258f938..957`). Caller `0x142569730` requests `"data/shaders/fx/decal_pbr.fx"` at `0x142569971` and stores the result at `+0x1d0`.
  - `OnFileWatchEvent` `0x142590040` (2822 B), `0x14258f3d0`/`0x14258ee10` (blueprint reload/insert), `0x14258b970` (material cache eviction; calls protected `0x14a656c40`/`0x14a653d80` at `0x14258ba12`/`0x14258ba21`, `0x142613a30` at `0x14258ba29`).
  - `rd3d::CMaterialParser::Parse` **`0x142615250`** (1020 B; `"Material parsing failed ({})"` at `0x1426154f1`), `ExecuteToken` **`0x142615660`** (5452 B; property errors `0x142615ebb` Texture, `0x142616329` Numeric, `0x1426167a6` Define), `rd3d::NewMaterialParameter` **`0x142616dc0`** (5000 B; type-mismatch/unknown-type/missing-field errors at `0x14261770b`, `0x1426179cc`, `0x142617ef3`, `0x142616f61`). Helper `0x142618150` (241 B) searches a component's parameter records by constant-name string and returns the parameter index (`0xFFFFFFFF` if absent); `0x142618250` (192 B) maps a config value type id to a material value type; `0x142618770` (724 B) copies/converts typed values.
  - `CMaterialManagerFS::BuildMaterialStructures` **`0x14238e780`** (4914 B; callers `0x14238e5b0` and Protected `0x14a64da30`), `CreateBindlessMaterialTables` **`0x14238dcb0`** (1340 B; caller Protected `0x14a650780`), upload/bind **`0x14238db10`** (405 B, vtable `+0x50`) with `0x14261b590` (127 B) → `0x1424703d0` (488 B) and `0x14238e1f0` (760 B). Value setters `0x1423901b0` (438 B, DefineFlags bit), `0x142390390` (116 B, store bytes), conversion `0x14238fee0` (712 B), material-apply helpers `0x1426140b0` (268 B), `0x142614f00` (159 B), `0x142613a30` (355 B, texture parameters → bindless ids).
  - Shader-source generator **`0x14237a160`** (236 B, helper) and **`0x14237a260`** (5181 B; caller `0x1423769d0`, table `0x1455715b8`).
- **Old §5.5 / §4.2 addresses corrected (PROVEN in installed exe; old notes are leads only).**
  - `0x14556b7e8` is **not** a manager vtable: it is slot 4 of the 6-slot table `0x14556b7c8` (`[0x142343180, 0x142343180, 0x142343120, 0x142343110, 0x140424bc0, 0x1403aa8a0]`), named by `0x1422f3120` and `0x142343180`. Real manager vtable: `0x145570808`.
  - Old ctor `0x142589da0` now lies in a scrambled/protected stub: function start `0x142589d52` is `FC E9 DE E0 D1 01` (`cld; jmp 0x1442a7e36`), bytes at `0x142589da0` are garbage (`69 0F 8A BF 57 82 FF ...`); real ctor is `0x14258aef0`.
  - Old `sub_14258abb0` (ParseMaterialBlueprint) now lies inside helper `0x14258aa20` (508 B); installed named functions are `0x14258bd00` and `0x14258e710`. Old `sub_14258b8a0` (scan) lies inside `0x14258b860` (82 B, cleanup); installed `CollectMaterialComponents` is `0x14258c9f0`, `CollectFromAllEffectFiles` `0x14258d950`.
  - Old `CreateBindlessMaterialTables 0x14238cb80` → installed **`0x14238dcb0`**; old `BuildMaterialStructures 0x14238d650` → installed **`0x14238e780`**.
  - Old §5.5 material-set chain targets now lie inside other functions (not re-decoded here): `0x1422e6980→0x1422e6640`, `0x1422e7630→0x1422e74a0`, `0x1422bf9b0→0x1422bf5e0`, `0x14247b0e0→0x14247afe0`, `0x1423e34e0→0x1423e3160`, `0x1425fc8d0→0x1425fc8a0` (named `CTerrainManager::LoadMaterialSet` `0x1425fda20`; callers `0x1422e8760`, `0x14247c7b0`, Protected `0x14aa4d450`), `0x1423f8b30→0x1423f8470`, `0x142602b60→0x142602b20`, `0x14269e980→0x14269e8b0`, `0x1426b4bf0→0x1426b4a60`, `0x1426908a0→0x1426906e0`, `0x1425fd370→0x1425fd160`. **UNKNOWN:** the material-set (texture-set) path was not re-proven in the installed build; it is a separate mechanism from the `.fxm` material components documented here.
  - Old §4.2 string addresses hold 32-bit data now (`0x1455d53d8` = `21 00 00 00` repeated, `0x145615ea0` = `3f 00 00 00` repeated, etc.). Current strings: `cBindlessTextures` `0x1455739a8`, `BindlessTables` `0x1455804f8`, `BindlessDescriptorTableTypes` `0x14557eac8`, `cCurrentBindlessTextureLODs` `0x145573f08`, `INVALID_BINDLESS_TEX_INDEX` `0x1455a29c0` (used by `0x142603afa`/`0x142603b87` in `0x142603ac0`), `EF_BINDLESS` token `0x1455b4b98` (vocabulary string `0x1455a7a00`), `"We currently only support arrays of resources in bindless descriptor tables! ('%s')"` `0x14557e9d0` (used at `0x142377e5e`/`69`/`0x142378ae4` in `0x142377df0`). Material-specific names: `BDT_MATERIALS` `0x145572d70`, `MaterialComponentIndexTable` `0x145572ae0`, `cMaterialComponentIndices` `0x145572b00`, `Material Component Index Table` `0x145580138`, `cGlobalMaterialIndex` `0x145580158`, `cbMaterialIndex` `0x1455811e0`, `m_UseMaterialIndexRootConstant` `0x145580520`.

### 10.2 What the 23 shipped `.fxm` blueprints contain and what the engine reads

**File census (shipped `shaders.rda`, `data/shaders/materials/`, 23 files, 77,284 B):** all 23 files are UTF-8 text. Grammar (verified across all files; parser/error strings in `CMaterialParser`, `NewMaterialParameter`):

```
material <Class> [option: <OPT>]... {
  section <Name> [required: <OPT>[, <OPT>...]] {
    <kind> <Name> { type = ..., name = "...", desc = "...", min = ..., max = ..., default = ..., define = <OPT> }
  }
}
```
`<kind>` ∈ `define`, `bool`, `int`, `float`, `float2`, `float3`, `float4`, `color`, `Texture2D`. `define` decls carry `type = bool|int` (the `[option:]`/section gate names used by `.fx` MaterialRefs are declared as `define`, e.g. `MULTI_DYE_CHANNEL_COUNT` is `define` with `type=int default=1`). 37 distinct `[option:]` names exist: **ModelCommon 31** (`ENABLE_NORMAL_MATERIAL_PARAMETERS`, `ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS`, `ENABLE_ALPHA_BLEND_MATERIAL_PARAMETERS`, `ENABLE_OPACITY_MATERIAL_PARAMETERS`, `ENABLE_TEXTURE_SCROLLING_MATERIAL_PARAMETERS`, `ENABLE_DYE_MASK_MATERIAL_PARAMETERS`, `ENABLE_HEIGHT_MAP_MATERIAL_PARAMETERS`, `ENABLE_WATER_CUTOUT_MATERIAL_PARAMETERS`, `ENABLE_RENDER_BEFORE_DECALS_MATERIAL_PARAMETERS`, `ENABLE_TERRAIN_ADAPTION_PARAMETERS`, `ENABLE_ALIGN_TO_TERRAIN_NORMAL_MATERIAL_PARAMETERS`, `ENABLE_TERRAIN_TINTING_MATERIAL_PARAMETERS`, `ENABLE_TERRAIN_GRIT_MATERIAL_PARAMETERS`, `ENABLE_MODEL_GLOW_MATERIAL_PARAMETERS`, `ENABLE_NIGHT_GLOW_MATERIAL_PARAMETERS`, `ENABLE_WINDOW_INTERIOR_PARAMETERS`, `ENABLE_WIND_RIPPLES_MATERIAL_PARAMETERS`, `ENABLE_BACKFACE_MATERIAL_PARAMETERS`, `ENABLE_SHADOW_ALPHA_REF_MATERIAL_PARAMETERS`, `ENABLE_CAM_DEPEND_ALPHA_MATERIAL_PARAMETERS`, `ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS`, `ENABLE_SHEEN_MATERIAL_PARAMETERS`, `ENABLE_MATERIAL_BLEND_MATERIAL_PARAMETERS`, `ENABLE_FARM_FIELD_MATERIAL_PARAMETERS`, `ENABLE_SUN_LIT_SPOT_MATERIAL_PARAMETERS`, `ENABLE_HEIGHT_MAP_BASED_WETNESS_PARAMETERS`, `ENABLE_ALPHA_TEXTURE_PARAMETERS`, `ENABLE_ICON_VISIBILITY_PARAMETERS`, `ENABLE_DAMAGE_PARAMETERS`, `ENABLE_WORLD_SPACE_TILING_PARAMETERS`, `ENABLE_SPLAT_MAP_PARAMETERS`), **ModelDecal 3** (`ENABLE_TEXTURE_ATLAS_PARAMETERS`, `ENABLE_GBUFFER_BLENDING_PARAMETERS`, `ENABLE_ADJUST_DECAL_TO_GRID_PARAMETERS`), **Flipbook 1** (`ENABLE_FLIPBOOK_TILING_MATERIAL_PARAMETERS`), **ModelPlant 1** (`ENABLE_PLANT_EXPERIMENTAL_MISC_MATERIAL_PARAMETERS`), **PhysicallyBasedSubstance 1** (`ENABLE_HIGH_QUALITY_SELF_SHADOW_MATERIAL_PARAMETERS`). The last one is referenced by **no** shipped `.fx` MaterialRef and by **no** shipped shader text (declared only). All other 36 option names occur in `.fx` MaterialRefs; 25 `ENABLE_*_MATERIAL_PARAMETERS` names occur in shipped shader `#ifdef`/`#if` text.

**Totals (311 declarations across 23 files):** 82 `define`, 50 `bool`, 92 `float`, 11 `int`, 7 `float2`, 4 `float3`, 1 `float4`, 16 `color`, 48 `Texture2D`. Per class (file): Cloth 23 (cloth.fxm), CutOut 7 (cutout), Flipbook 6 (flipbook), FrameCycle 11 (frame_cycle), LowPoly 5 (low_poly), ModelCommon 109 (model_common), ModelDecal 16 (model_decal), ModelGlass 1 (model_glass), ModelHair 5 (model_hair), ModelPlant 21 (model_plant), ModelSkin 4 (model_skin), TechArtist01..04 1 each (`model_tech_artist_01..04`), TechArtistExample 17 (model_tech_artist_example), TechArtistInternal 2 (model_tech_artist_internal), ModelVAT2 29 (model_vat2), ModelVAT3 19 (model_vat3), ModelWater 18 (model_water), PhysicallyBasedSubstance 2 (physically_based_substance), TerrainDecal 10 (terrain_decal), VolumeCutout 2 (volume_cutout).

**How the parser reads it (PROVEN).** `CMaterialParser::Parse 0x142615250` tokenizes the text (token handler `0x142615660`, switch over token ids 0xd..0x40 via byte map at `0x142616b78` and dword jump table at `0x142616b58`; only ids `0xd, 0x20, 0x24, 0x25, 0x26, 0x2b, 0x40` have explicit handlers, all other ids fall through to `0x142616890`), `NewMaterialParameter 0x142616dc0` builds the 0x120-byte parameter record from the AST fields it looks up by their display names: `"Constant Name"` `0x1455a2af0` (stored +0x00), `"Displayed Name"` `0x1455a2b00` (+0x20), `"Description"` `0x14543f980` (+0x40), `"Default Value"` `0x1455a2b10`, `"Min Value"` `0x1455a2b20`, `"Max Value"` `0x1455a2ab8`, plus the `define` dependency (stored +0x60; empty string `0x14543b5b5`), the value-type enum stored at +0xb8 and the define/parameter class byte at +0x98. It validates `default`'s parsed type against the declared `type` (`0x142618250` maps config value types to material value types; type names `Int2/Int3/Float2/Float3/Float4/Texture1D/Texture2D/Texture3D/TextureCube/TextureFile` at `0x1455a2ae4..0x1455a2bd0`; errors `"Material parameter {}'s default type '{}' doesn't match the actual value type '{}' ({})"`, `"MVT_TEXTURE_FILE not allowed here ({})"`, `"'{}' has an unknown material value type ({})"`, `"Missing parameter field '{}' ({})"`). `min`, `max`, `name`, `desc` are stored on the parameter record; only `type`/`default`/`define` (and section membership) are consumed on the runtime/GPU path described in 10.4 — **INFERRED** for name/desc/min/max being editor/UI metadata only (no runtime reader found in the plain material code). `0x14258ee10` inserts/updates a component definition from the parsed AST: component records are 112 B (`0x144f1cbf0(112)` at `0x14258d0ce`), sections are 0x50 B (`0x14238e9ed`, `0x14238ebf7`), parameters 0x120 B (`0x14238e9ce`, `0x14238ec64`); component name/option lookups are hashed (`0x1451e6f50` comparison; FNV-1a-64 in blueprint/effect maps). On reload `0x14258f3d0` re-reads cached source from manager map `+0xb8` and calls `0x14258ee10`.

**`MaterialRef` in the 119 shipped `.fx` files (PROVEN by extraction + parser code).** 28 of 119 `.fx` files declare MaterialRefs: 59 refs total, covering all 23 components. Counts: ModelCommon 17, PhysicallyBasedSubstance 11, TechArtistInternal 5, ModelPlant 4, ModelDecal 3, Flipbook 2, and 1 each for Cloth, TechArtistExample, TechArtist01..04, ModelWater, ModelVAT2, TerrainDecal, ModelSkin, ModelHair, ModelGlass, LowPoly, FrameCycle, CutOut, ModelVAT3, VolumeCutout. Syntax `MaterialRef <Component>;` or `MaterialRef <Component>[<Option>, ...];`. Shipped options used: ModelCommon 31, ModelDecal 3, Flipbook 1, ModelPlant 1 (36 names). `ParseMaterialBlueprint 0x14258bd00`/`0x14258e710` validate every component and option against the `.fxm` registry and log the two `FX file {} references unknown ...` messages on mismatch. The shader sources test these names with `#ifdef ENABLE_...` (e.g. `model_common.fxh:51,57,63`); how the effect compiler turns the MaterialRef option list into preprocessor defines is **INFERRED** (the validation and `#ifdef` usage are PROVEN; the compiler step is in protected/effect code).

**Every component and option in the shipped `.fxm` files (PROVEN from files; `[no-viewer]` = the name occurs nowhere in the Rust viewer's `.rs/.glsl/.frag/.vert` sources).** `dep=` is the option's `define` dependency in the `.fxm`. Default paths abbreviated `dbg/` = `data/base/graphics/`.

#### Cloth
- **Common** (diffuse/normal/metallic/dye textures + tint/gloss): `DIFFUSE_ENABLED` bool=false; `cClothDiffuseTex` Texture2D; `NORMAL_ENABLED` define=false [no-viewer]; `cClothNormalTex` Texture2D dep=NORMAL_ENABLED; `cDiffuseColor` color=color(1.0); `cGlossinessFactor` float=0.5; `METALLIC_TEX_ENABLED` define=false [no-viewer]; `cClothMetallicTex` Texture2D=dbg/engine/default_model_mask.png dep=METALLIC_TEX_ENABLED; `DYE_MASK_ENABLED` define=false; `cClothDyeMask` Texture2D dep=DYE_MASK_ENABLED
- **Atlas** (flag/customization; `cloth.fx` only): `LOGO_ATLAS_ENABLED` define=false; `INVERSE_LOGO_COLORING` bool=false; `FLAG_CUSTOMIZATION_ENABLED` define=false [no-viewer]; `cStripesAreaX` float=0.3 dep=FLAG_CUSTOMIZATION_ENABLED [no-viewer]; `cStripesAreaY` float=0.2 dep=FLAG_CUSTOMIZATION_ENABLED [no-viewer]
- **RimEffect** (rim light `cloth.fx`): `cRimColor` color=color(1.0); `cRimIntensity` float=1.0
- **Ripples** (wind ripples): `RIPPLES_ENABLED` define=false; `cClothRippleTex` Texture2D dep=RIPPLES_ENABLED; `cRippleTiling` float=0.5 dep=RIPPLES_ENABLED; `cRippleSpeed` float=1.0 dep=RIPPLES_ENABLED; `cRippleNormalIntensity` float=0.2 dep=RIPPLES_ENABLED
- **TerrainAdaption**: `ADJUST_TO_TERRAIN_HEIGHT` bool=false
#### CutOut
- **Common** (stencil cut-out drivers `model_cutout.fx`/`model_volume_cutout.fx`): `CUT_OUT_TERRAIN` define=true; `CUT_OUT_WATER` define=true
- **TerrainAdaption**: `cAdjustToTerrainHeight` bool=false; `VERTEX_COLORED_TERRAIN_ADAPTION` define=false; `VERTEX_COLORED_LOCAL_PIVOTS` define=false; `ABSOLUTE_TERRAIN_ADAPTION` define=false; `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION` bool=false [no-viewer]
#### Flipbook
- **Common** (texture-array frame animation `model_frame_cycle.fx`, `model_water.fx`): `FLIPBOOK_ENABLED` define=false; `cNumSubImagesX` int=1 dep=FLIPBOOK_ENABLED; `cNumSubImagesY` int=1 dep=FLIPBOOK_ENABLED; `cNumFrames` int=1 dep=FLIPBOOK_ENABLED; `cFrameDuration` float=0.1 dep=FLIPBOOK_ENABLED; `cFlipbookTiling` float2=float2(1.0, 1.0) dep=FLIPBOOK_ENABLED
#### FrameCycle
- **Common** (frame-cycle/ramp shader `model_frame_cycle.fx`): `cModelDiffTex` Texture2D; `cEnableDiffuseRamp` bool=false [no-viewer]; `cDiffuseRampTex` Texture2D=dbg/effects/pure_white.png [no-viewer]; `cEnableEmissiveRamp` bool=false [no-viewer]; `cEmissiveRampTex` Texture2D=dbg/effects/pure_black.png [no-viewer]; `cEmissiveIntensity` float=1.0 [no-viewer]; `cDiffuseColor` color=color(1.0); `cOpacity` float=1.0; `cAlphaBlendEnabled` bool=false [no-viewer]; `cTexScrollSpeed` float2=float2(0.0, 0.0); `cTexTiling` float2=float2(1.0, 1.0)
#### LowPoly
- **Common** (`model_lowpoly.fx`, ray-trace path `functions_raytrace_model.fxh`): `cDiffuseColor` color=color(0.6); `cGlossinessFactor` float=0.0; `cMetallicLowPoly` float=0.0 [no-viewer]; `cGlow` float=0.0; `ADJUST_TO_TERRAIN_HEIGHT` bool=false
#### ModelCommon
- **Common** (diffuse/tint; `model_common.fxh`, `model_base.fxh`): `DIFFUSE_ENABLED` define=false; `cModelDiffTex` Texture2D=dbg/engine/default_model_diffuse.png dep=DIFFUSE_ENABLED; `cDiffuseColor` color=color(1.0); `PUDDLES_ENABLED` define=true [no-viewer]
- **Normal** (`functions_parallax.fxh`, `functions_pbr.fxh`, `model_base.fxh`): `NORMAL_ENABLED` define=false [no-viewer]; `cModelNormalTex` Texture2D=dbg/engine/default_model_normal.png dep=NORMAL_ENABLED
- **GlossFactor** (`model_common.fxh`, `functions_pbr.fxh`): `cGlossinessFactor` float=1.0 **[Job 187, confirmed 2026-12-29: default 1.0 (`model_common.fxm:93-100`, range 0..2); declaration is in `model_common.fxm:90-101`; read `model_base.fxh:52-55` + `model_common.fxh:931-934`; only `model_glass.fx:24`, `model_skin.fx:17`, `model_water.fx:46`, `decal_pbr.fx:61` enable the option, `model_pbr.fx:41-61` does not; see "Job 187".]**
- **AlphaBlending** (pass selection / `ALPHA_BLEND_ENABLED` in `model_base.fxh`): `ALPHA_BLEND_ENABLED` define=false
- **Opacity**: `cOpacity` float=1.0
- **TextureScrolling**: `cTexScrollSpeed` float=0.0
- **DyeMask** (owner colour / multi-dye): `DYE_MASK_ENABLED` define=false; `cDyeMask` Texture2D dep=DYE_MASK_ENABLED; `MULTI_DYE_ENABLED` define=false; `cMultiDyeColorVariationTex` Texture2D dep=MULTI_DYE_ENABLED; `MULTI_DYE_CHANNEL_COUNT` define=1
- **HeightMap** (parallax/wetness): `HEIGHT_MAP_ENABLED` define=false; `cHeightMap` Texture2D=dbg/engine/default_height.png dep=HEIGHT_MAP_ENABLED; `cParallaxScale` float=1.0; `PARALLAX_MAPPING_ENABLED` define=true; `SELF_SHADOWING_ENABLED` define=false; `HEIGHT_MAP_BASED_WETNESS_ENABLED` define=false dep=HEIGHT_MAP_ENABLED [no-viewer]; `cMaxWaterLevel` float=0.45 dep=HEIGHT_MAP_BASED_WETNESS_ENABLED [no-viewer]; `cHeightmapLowestPoint` float=0.40; `cHeightmapHighestPoint` float=1.0; `HIGH_QUALITY_PARALLAX` define=false
- **AlphaTexture**: `ALPHA_TEXTURE_ENABLED` define=false; `cAlphaTex` Texture2D=dbg/engine/default_model_diffuse.png dep=ALPHA_TEXTURE_ENABLED; `HEIGHTMAP_BASED_ALPHA_BLENDING` define=false dep=HEIGHT_MAP_ENABLED
- **Icon** (`model_icon.fx`): `ENABLE_ICON_VISIBILITY` define=false [no-viewer]; `ENABLE_ICON_DEPTH_BIAS` define=false [no-viewer]; `cIconDepthBias` float=0.0 dep=ENABLE_ICON_DEPTH_BIAS [no-viewer]
- **WaterCutout** (`model_common.fxh` stencil cut-out): `WATER_CUTOUT_ENABLED` define=false [no-viewer]
- **RenderBeforeDecals** (pass ordering): `RENDER_BEFORE_DECALS` bool=false
- **TerrainAdaption** (vertex deform `model_common.fxh`, `model_cutout.fx`): `ADJUST_TO_TERRAIN_HEIGHT` bool=false; `VERTEX_COLORED_TERRAIN_ADAPTION` define=false; `VERTEX_COLORED_LOCAL_PIVOTS` define=false; `ABSOLUTE_TERRAIN_ADAPTION` define=false; `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION` define=false [no-viewer]; `cAlignToTerrainNormal` bool=false [no-viewer]
- **TerrainTinting**: `cUseTerrainTinting` define=false [no-viewer]; `cTerrainTintIntensity` float=1.0 [no-viewer]; `cBoostTerrainTinting` bool=true [no-viewer]; `cUseTerrainGrit` define=false
- **Glow** (`functions_pbr.fxh`, `model_common.fxh`): `GLOW_ENABLED` define=false; `cEmissiveColor` color=color(2.0) dep=GLOW_ENABLED
- **NightGlow** (night glow + window interiors): `NIGHT_GLOW_ENABLED` define=false; `cNightGlowMap` Texture2D dep=NIGHT_GLOW_ENABLED; `WINDOW_INTERIOR_ENABLED` define=false; `cWindowInteriorDistance` float=0.2 dep=WINDOW_INTERIOR_ENABLED; `cWindowInteriorScale` float=2.0 dep=WINDOW_INTERIOR_ENABLED; `cWindowInteriorOffset` float2=float2(0.0, 0.0) dep=WINDOW_INTERIOR_ENABLED
- **WindRipples** (`functions_pbr.fxh`, rain ripples): `WIND_RIPPLES_ENABLED` define=false; `cWindRippleTex` Texture2D=dbg/engine/cloth/clothripple01_1404.psd dep=WIND_RIPPLES_ENABLED; `cWindRippleTiling` float=0.2 dep=WIND_RIPPLES_ENABLED; `cWindRippleSpeed` float=1.0 dep=WIND_RIPPLES_ENABLED; `cWindRippleNormalIntensity` float=0.2 dep=WIND_RIPPLES_ENABLED; `cWindRippleMeshIntensity` float=0.2 dep=WIND_RIPPLES_ENABLED; `VERTEX_COLOR_WIND_RIPPLES_ENABLED` define=false
- **BackFace**: `DOUBLE_SIDED` define=false; `cFlipBackFaceNormal` bool=false dep=DOUBLE_SIDED
- **Transparency**: `cShadowAlphaRef` float=0.3; `ENABLE_CAM_DEPEND_ALPHA` define=false; `cRayTraceTransparency` float=0.0 [no-viewer]
- **UVMappingTransform** (`model_common.fxh:1129-1191`): `ENABLE_UV_TRANSFORM` define=false; `cTexTiling` float2=float2(1.0, 1.0) dep=ENABLE_UV_TRANSFORM; `cTexFlipU` bool=false dep=ENABLE_UV_TRANSFORM; `cTexFlipV` bool=false dep=ENABLE_UV_TRANSFORM; `cTexOffset` float2=float2(0.0, 0.0) dep=ENABLE_UV_TRANSFORM; `cTexRotation` float=0.0 dep=ENABLE_UV_TRANSFORM; `cTexRotateAboutCenter` bool=false dep=ENABLE_UV_TRANSFORM
- **Sheen**: `SHEEN_ENABLED` define=false; `cSheenIntensity` float=0.5 dep=SHEEN_ENABLED; `cSheenFalloff` float=8.0 dep=SHEEN_ENABLED; `cSheenColor` color=color(0.5) dep=SHEEN_ENABLED
- **MaterialBlending** (`model_common.fxh:670-681,1220`): `MATERIAL_BLEND_ENABLED` define=false; `c2ndModelDiffTex` Texture2D=dbg/engine/default_model_diffuse.png dep=DIFFUSE_ENABLED; `MATERIAL_BLEND_NORMAL_MAP_ENABLED` define=false; `c2ndModelNormalTex` Texture2D=dbg/engine/default_model_normal.png dep=DIFFUSE_ENABLED; `cMaterialBlendModifier` float=0.0 dep=MATERIAL_BLEND_ENABLED
- **FarmField**: `FARM_FIELD_WIND` define=false; `cWindColorBoost` float=3.0; `PROP_TINT_ENABLED` define=false; `cPropTintTex` Texture2D dep=PROP_TINT_ENABLED; `cPropTintTiling` float=1.0; `cPropTintIntensity` float=1.0
- **Vegetation**: `cSunLitSpot` bool=false
- **Damage** (`functions_pbr.fxh`): `cApplyDamageDirt` bool=true [no-viewer]
- **WorldSpaceTiling** (`model_common.fxh:743`): `cEnableWorldSpaceTiling` bool=false; `cWorldSpaceTilingScale` float=1.0; `cEnableAQTiling` bool=false
- **SplatMap** (`model_common.fxh:1253-1360`): `SPLAT_MAP_ENABLED` define=false; `cSplatTiling` float4=float4(1, 1, 1, 1); `cSplatWorldTiling` bool=false; `SPLAT_SCALE_INVARIANT` define=false [no-viewer]; `cSplatMixAlbedo` bool=false; `cSplatMixNormal` bool=false; `cModelSplatMap` Texture2D=dbg/engine/default_model_diffuse.png dep=SPLAT_MAP_ENABLED; `SPLAT_RED_ENABLED` define=true; `cModelSplatDiffTexR` Texture2D=dbg/engine/default_model_diffuse.png dep=SPLAT_MAP_ENABLED; `cModelSplatNormalTexR` Texture2D=dbg/engine/default_model_normal.png dep=SPLAT_MAP_ENABLED; `SPLAT_GREEN_ENABLED` define=false; `cModelSplatDiffTexG` Texture2D=dbg/engine/default_model_diffuse.png dep=SPLAT_MAP_ENABLED; `cModelSplatNormalTexG` Texture2D=dbg/engine/default_model_normal.png dep=SPLAT_MAP_ENABLED; `SPLAT_BLUE_ENABLED` define=false; `cModelSplatDiffTexB` Texture2D=dbg/engine/default_model_diffuse.png dep=SPLAT_MAP_ENABLED; `cModelSplatNormalTexB` Texture2D=dbg/engine/default_model_normal.png dep=SPLAT_MAP_ENABLED; `SPLAT_ALPHA_ENABLED` define=false; `cModelSplatDiffTexA` Texture2D=dbg/engine/default_model_diffuse.png dep=SPLAT_MAP_ENABLED; `cModelSplatNormalTexA` Texture2D=dbg/engine/default_model_normal.png dep=SPLAT_MAP_ENABLED
#### ModelDecal
- **TextureAtlas**: `TEXTURE_ATLAS_ENABLED` define=false
- **GBufferBlending** (`decal_pbr.fx`, `model_decal.fx`, `model_ocean_decal.fx`): `cDontRenderDiffuse` bool=false; `cDontRenderNormal` bool=false; `cDontRenderMisc` bool=false [no-viewer]
- **DepthBias** (`model_decal.fx`): `cDisableDepthBias` bool=false [no-viewer]; `cHigherDepthBias` bool=false [no-viewer]
- **AdjustDecalToGrid** (`model_decal.fx` / `decal_pbr.fx`): **[Job 206, confirmed 2026-12-30: defaults/names confirmed; 117 `model_decal.fx` has no AdjustDecalToGrid code, only `decal_pbr.fx` uses it; see ANNO117-06-SHADERS.md "Job 206".]** **[Job 180, defaults/names confirmed 2026-12-29 from shipped 117 `model_decal.fxm:60-142`, but WRONG file attribution: shipped 117 `model_decal.fx` contains no `AdjustDecalToGrid`/`FadeDecalBorder` code; the fade is used only in `decal_pbr.fx` (533-582, 708-720); see ANNO117-OBJECT-CONDITION-BITS.md "Job 180".]** `cEnableBorderFadeout` bool=false; `cFadeOutDiastance` float=0.2; `cHeightMapFadeoutThreshold` float=0.45; `cHeightMapFadeoutFalloff` float=0.1; `cNoDecalCutoffInOutlineShader` bool=false [no-viewer]; `cExperimentalEnableAlphaBasedFade` bool=false; `cExperimentalAlphaFadeoutBorderDistance` float=0.25; `cExperimentalAlphaFadeoutFadeDistance` float=0.1; `cExperimentalAlphaFadeoutMinAlpha` bool=false [no-viewer]; `cExperimentalEnableAlphaFadeoutDebugView` bool=false [no-viewer]
#### ModelGlass
- **Common** (`model_glass.fx:67`): `cGlassReflectivity` float=0.1
#### ModelHair
- **Hair** (`functions_pbr.fxh`): `cSpecAnisotropy` float=0.0 [no-viewer]; `cPrimarySpecGloss` float=1.0 [no-viewer]; `cSecondarySpecGloss` float=1.0 [no-viewer]; `cSpecularMix` float=0.5 [no-viewer]; `cSpecularDistance` float=0.2 [no-viewer]
#### ModelPlant
- **Wind** (`functions_wind.fxh`): `cWindRipplesMode` int=3 [no-viewer]; `cGlobalWindHeightExponent` float=1.5; `cGlobalWindMoveDistance` float=0.2; `cGlobalWindFrequency` float=0.2; `cGlobalWindDirectionalAdherence` float=0.5; `cBranchWindMoveDistance` float=0.03; `cLeafRipplesFrequency` float=1.0; `cLeafRipplesMoveDistance` float=0.2
- **RiverPlant**: `ENABLE_RIVER_PLANT` define=false; `cMoveFrequency` float=5.0; `cMoveAmount` float=0.4
- **PlantAO**: `PLANT_VERTEX_AO_ENABLED` define=false; `cPlantAOIntensity` float=1.0; `cPlantAoOnAlbedo` float=0.0
- **PlantExperimentalMisc** (option `ENABLE_PLANT_EXPERIMENTAL_MISC_MATERIAL_PARAMETERS`): `PLANT_OLD_MSAA_TEX_ENABLED` define=false [no-viewer]; `PLANT_BOOST_A2C_OPACITY` bool=false [no-viewer]; `cPlantExperimentalShadowTextureBias` float=0.0 [no-viewer]; `cPlantExperimentalShadowBlur` float=0.0 [no-viewer]; `cPlantExperimentalShadowDepthBiasWS` float=0.0 [no-viewer]; `cPlantExperimentalSilhouetteEnhancement` float=0.0 [no-viewer]; `cPlantExperimentalInnerDarkening` float=0.0 [no-viewer]
#### ModelSkin
- **Skin** (`model_skin.fx`): `cTranslucency` float=0.05 [no-viewer]; `cTranslucencyColor` color=color(1.0, 0.2, 0.1) [no-viewer]; `cSkinBlurRadius` float=0.2 [no-viewer]; `cSkinBlurColor` color=color(1.0, 0.5, 0.05) [no-viewer]
#### TechArtist01
- **Common**: `cAlbedoColor` color=color(1.0) [no-viewer]
#### TechArtist02
- **Common**: `cAlbedoColor` color=color(1.0) [no-viewer]
#### TechArtist03
- **Common**: `cAlbedoColor` color=color(1.0) [no-viewer]
#### TechArtist04
- **Common**: `cAlbedoColor` color=color(1.0) [no-viewer]
#### TechArtistExample
- **Common** (`model_tech_artist_example.fx`): `cAlbedoTexture` Texture2D [no-viewer]; `cAlbedoColor` color=color(1.0) [no-viewer]; `cAlphaFactor` float=1.0 [no-viewer]; `cGlowIntensity` float=0.0 [no-viewer]
- **NormalMap**: `NORMAL_MAP_ENABLED` define=false [no-viewer]; `cNormalTexture` Texture2D dep=NORMAL_MAP_ENABLED [no-viewer]
- **UVScrolling**: `cUVScrollEnabled` bool=false [no-viewer]; `cUVScrollDirection` float2=float2(0.0, 0.0) [no-viewer]; `cUVScrollSpeed` float=1.0 [no-viewer]
- **Overview**: `cColor` color=color(0.5) [no-viewer]; `cFloatValue` float=0.0 [no-viewer]; `cIntValue` int=50 [no-viewer]; `cBoolValue` bool=false [no-viewer]; `cTexture` Texture2D [no-viewer]; `BOOL_DEFINE` define=false [no-viewer]; `INTEGER_DEFINE` define=0 [no-viewer]; `cFloat3Value` float3=float3(0.0) [no-viewer]
#### TechArtistInternal
- **Internal** (`model_tech_artist_footer.fxh`): `MODEL_TECH_ART_ALPHA_BLEND` define=false [no-viewer]; `MODEL_TECH_ART_DOUBLE_SIDED` define=false [no-viewer]
#### ModelVAT2
- **Houdini_VAT_2** (`functions_vat2.fxh`, `model_vat2.fx`): `VTX_ANIMATION_TEXTURES_ENABLED` define=false; `VTX_ANIMATION_TEXTURES_TYPE` define=0; `cVtxAnimPosMax` float=0.0 dep=VTX_ANIMATION_TEXTURES_ENABLED; `cVtxAnimPosMin` float=0.0 dep=VTX_ANIMATION_TEXTURES_ENABLED; `cVtxAnimNumFrames` float=1 dep=VTX_ANIMATION_TEXTURES_ENABLED; `cVtxAnimSpeed` float=0.33 dep=VTX_ANIMATION_TEXTURES_ENABLED; `VTX_ANIM_PACK_NORM` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `VTX_ANIM_DOUBLE_TEX` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED; `VTX_ANIM_PAD_POW_2` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED; `cVtxAnimTexSizeX` int=128 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cVtxAnimTexSizeY` int=128 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cVtxAnimPaddedSizeX` int=128 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cVtxAnimPaddedSizeY` int=128 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cVtxAnimPosTex` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED; `cVtxAnimPosTex2` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cVtxAnimColorTex` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `DOUBLE_SIDED` define=false; `VTX_ANIM_SEQUENCE_CONTROLLED` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `VTX_ANIM_LOOPED` bool=true dep=VTX_ANIMATION_TEXTURES_ENABLED; `VTX_ANIM_SKIP_FIRST_FRAME` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED; `VTX_ANIM_RANDOM_ANIMATION_OFFSET` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED
- **VAT2_Soft_Cloth**: `cVtxAnimNormalTex` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]
- **VAT2_Rigid_Debries**: `cVtxAnimPivMax` float=0.0 dep=VTX_ANIMATION_TEXTURES_ENABLED; `cVtxAnimPivMin` float=0.0 dep=VTX_ANIMATION_TEXTURES_ENABLED; `VTX_ANIM_INTERPOLATE_KEY_FRAMES` define=true; `cVtxAnimRotTex` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED
- **VAT2_Troubleshooting**: `VTX_ANIM_AXIS_MODE` define=0; `VTX_ANIM_FLIP_UV2_Y` define=false; `VTX_ANIM_FLIP_Z` define=false
#### ModelVAT3
- **Houdini_VAT3** (`houdini_vat3_softbody.fxh`, `model_vat3.fx`): `VTX_ANIMATION_TEXTURES_ENABLED` define=false; `VAT_TYPE` define=0 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cPositionTexture` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cPositionTexture2` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cRotationTexture` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cColorTexture` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cSpareColorTexture` Texture2D dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cPlaybackSpeed` float=1.0 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cHoudiniFPS` int=24 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cFrameCount` int=1 dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cInterframeInterpolation` bool=true dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cInterpolateColor` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cInterpolateSpareColor` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cSupportSurfaceNormalMaps` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `cAdditionalObjectSpaceOffset` float3=float3(0.0) dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]; `DOUBLE_SIDED` define=false; `VTX_ANIM_SEQUENCE_CONTROLLED` bool=false dep=VTX_ANIMATION_TEXTURES_ENABLED [no-viewer]
- **VAT_Internal**: `cMeshBoundMin` float3=float3(0.0) [no-viewer]; `cMeshBoundMax` float3=float3(0.0) [no-viewer]
#### ModelWater
- **Common** (water shading `model_water.fx`, `functions_wetness.fxh` etc.): `cFlowNormalIntensity` float=1.0; `cWaterTexScale` float=1.0; `cWaterDistortion` float=0.50; `cWaterDepthFade` float=0.05; `cAbsorption` float=8.0; `cScattering` float=1.0; `cWaterFoam` float=0.0; `VERTEX_COLOR_FOAM` define=false; `cAlphaBlendsOpaque` bool=true; `cOpaqueAlpha` float=0.0
- **FlowMap**: `FLOW_MAP_ENABLED` define=false; `cWaterFlowTex` Texture2D dep=FLOW_MAP_ENABLED; `cFlowSpeed` float=0.25 dep=FLOW_MAP_ENABLED
- **OceanWaveTexture**: `USE_SMALL_WAVE_TEXTURE` define=false; `cSmallWaveTexScale` float=1.00 dep=USE_SMALL_WAVE_TEXTURE
- **DetailMap**: `DETAIL_MAP_ENABLED` define=false; `cWaterDetailTex` Texture2D=dbg/engine/default_model_transparent_diff.psd dep=DETAIL_MAP_ENABLED; `cWaterDetailNormTex` Texture2D=dbg/engine/default_model_normal.png dep=DETAIL_MAP_ENABLED
#### PhysicallyBasedSubstance
- **Common** (metallic map; `functions_pbr.fxh`, cloth/skin): `METALLIC_TEX_ENABLED` define=false [no-viewer]; `cModelMetallicTex` Texture2D=dbg/engine/default_model_mask.png dep=METALLIC_TEX_ENABLED
#### TerrainDecal
- **Common** (`decal_terrain.fx`): `cModelDiffTex` Texture2D=dbg/engine/default_model_diffuse.png; `HEIGHT_MAP_ENABLED` define=false; `cHeightMap` Texture2D=dbg/engine/default_height.png dep=HEIGHT_MAP_ENABLED; `cDisplacementFloor` float=-0.2 [no-viewer]; `cDisplacementCeil` float=0.2 [no-viewer]; `cDiffuseColor` color=color(1.0); `cDiffuseOpacity` float=1.0; `cGlossinessFactor` float=0.0; `GLOSS_TEX_ENABLED` define=false [no-viewer]; `cGlossTex` Texture2D=dbg/engine/default_diffuse.png dep=GLOSS_TEX_ENABLED [no-viewer]
#### VolumeCutout
- **Common** (`model_volume_cutout.fx`): `CUT_OUT_TERRAIN` define=true; `CUT_OUT_WATER` define=true

### 10.3 Material instances from `.cfg`, resolution and material sets

- **Shipped instance form.** A material in an object `.cfg` is a `<Config><ConfigType>MATERIAL</ConfigType>` node inside `<Materials>`: tags `Name`, `ShaderID`, `VertexFormat`, `NumBonesPerVertex`, then one group per component: `<Common [ModelCommon]>…</Common [ModelCommon]>` containing field tags `DIFFUSE_ENABLED`, `cModelDiffTex`, `cDiffuseColor.r/.g/.b`, `cOpacity`, … (e.g. `3rd_party_questobject_lighthouse.cfg`; all 117 files follow this). The bracketed class name selects the `.fxm` component; each field tag names a parameter/define of that component.
- **Engine config reader (partly Protected/UNKNOWN).** Tag `ShaderID` (`0x145589bc0`) is read at `0x14ab3270a` in **Protected** function `0x14ab326b0` (fields: `ShaderID` → `arg1+0x68`, `VertexFormat` → `arg1+0x40`, `NumBonesPerVertex` → `arg1+0x6c`; UNKNOWN internals). Plain helper `0x1424b1460` (237 B, called from `0x1424b1a90` and `0x1424b1f70`, which are table slots of the material serializer handler table `0x145591570`) fetches the effect path string and calls `0x14258f630 GetMaterialThreadSafe(this, path, config)`; stores the result at `+0x60`.
- **Per-effect material resolution (PROVEN).** `GetMaterialThreadSafe 0x14258f630` normalizes the effect path (`0x142590b50`: lowercase except drive letter, `\`→`/`, strips extension?/prefix, FNV-1a-64) and looks in manager map `+0xf8/+0x108` (mask `+0x120`). Miss → reuses a material cache slot (`+0x208/+0x210/+0x218`, live vector `+0x228/+0x230`; if >8, last entry is recycled via `0x142692fb0`) and initializes the material object from the per-effect definition pointer `q[v45+0x30]` through `0x14afc6da0` (**Protected**, UNKNOWN). Failure logs `0x14559d428`.
- **Applying config values (PROVEN plain helpers).** The serializer handler vtable `0x145591570` (`+0x18 0x1424b1a90`, `+0x20 0x1424b1f70`) dispatches MATERIAL config nodes; `0x1424b2900` (1607 B) handles node type 214 (0xD6), looks up a material parameter with `0x142613fb0`, and calls `0x1426140b0` (268 B) → `0x142618770` (typed value copy: types 0..15; strings/textures 9,14/10..13) → `0x142614f00` (159 B): define/flag params → **`0x1423901b0`** (sets/clears a bit in `DefineFlags`), numeric/color params → **`0x14238fee0`** (712 B; type 0 bool→0/1, 1 int, 2 int2, 3 int3, 4 float, 5 float2, 6 float3, 7 float4/16 B, **8 color → pow(x,2.2) per channel via `0x1451db860` at `0x142390106/11d/134`**; sizes at table `0x1455727e8` = 4,4,8,12,4,8,12,16,12) → **`0x142390390`** (stores bytes, marks dirty). Texture params (types 10..14) are resolved in `0x142613a30` (355 B, called from `0x14258b970`, `0x14258bd00`, `0x142590040`, `0x1424723e0`): takes the texture object from the material entry, obtains its bindless id via **`0x142402e10([0x1472e7300]+0x60, texture, 1, 0)`** (`0x142613b11`) and stores that u32 with `0x142390390(..., type 4, &id, 4)`; texture **loading by path** is in CTextureManager (`[0x1472e7300]`; job 119) — the apply-side request call `0x14afcdca0` is **Protected/UNKNOWN**.
- **Material object layout used by these helpers.** Material entry vector at `material+0x10..+0x18`, stride **0x30 B**: value bytes at `+0`, value type at `+0x18` (source value records read by `0x142618770`; the material entry itself has type at `+0x20`, component slot at `+0x28`, flag at `+0x2c`), index in `MaterialComponentIndexTable` rows at `material+0x88[i32]`, flags `+0x8c[byte]` (bit 4 = texture-list changed, bit 3/1/0), material handle `+0x60`, config index `+0x68[i32]`. `0x1424b1f70` handles node types 198 (copies name into `+0x20`) and 199 (sets `+0x68` and re-fetches material via `0x1424b1460`).
- **Material sets vs `.fxm` materials.** `MaterialSet` (`0x145585248` string; `CTerrainManager::LoadMaterialSet 0x1425fda20`; callers `0x1422e8760`, `0x14247c7b0`, Protected `0x14aa4d450`) is a **separate texture-set mechanism** from `.fxm` material components: it normalizes a set name/path, hashes into a cache tree with `0x142336e80`/`0x1426906e0`-area handlers, and is invoked by the render command path (old §5.5). Its installed-build internals were not re-decoded here (**UNKNOWN** beyond the caller list); do not conflate it with `MaterialComponentIndexTable` / `c<Component>` buffers.

### 10.4 How components and options reach the GPU and shaders (PROVEN)

**Shader-side contract** (`data/shaders/include/constants_material.fxh`, shipped):
```
bindless StructuredBuffer<MaterialComponentIndexTable> cMaterialComponentIndices;
bindless StructuredBuffer<ClothStruct> cCloth; ... (23 classes in order: Cloth, CutOut, Flipbook,
 FrameCycle, LowPoly, ModelCommon, ModelDecal, ModelGlass, ModelVAT2, ModelVAT3, ModelWater, ModelSkin,
 ModelHair, ModelPlant, PhysicallyBasedSubstance, TerrainDecal, VolumeCutout, TechArtist01..04,
 TechArtistExample, TechArtistInternal; buffer/table also knows a 24th, cModelVoxelTextures)
shared root_constant cbuffer cbMaterialIndex { uint cGlobalMaterialIndex; };
#define MATERIAL_CONSTANT(m, c)   c##m[cMaterialComponentIndices[cGlobalMaterialIndex].m##Index].c
#define MATERIAL_TEX_INDEX(m, t)  c##m[cMaterialComponentIndices[cGlobalMaterialIndex].m##Index].t##
#define HAS_MATERIAL_COMPONENT(m, i) (cMaterialComponentIndices[i].m##Index != 0xFFFFFFFF)
#define MATERIAL_CONSTANT_EX / MATERIAL_TEX_INDEX_EX  (same with explicit materialIndex)
```
Usage in shipped shaders (occurrences): `MATERIAL_CONSTANT`: ModelCommon 74, ModelWater 28, ModelDecal 20, Cloth 19, Flipbook 14, ModelVAT3 12, ModelPlant 11, FrameCycle 8, CutOut/LowPoly/ModelHair 5, ModelSkin 4, TerrainDecal 3, ModelGlass 1, TechArtistExample 1. `MATERIAL_TEX_INDEX`: ModelCommon 48, Cloth 7, ModelWater 7, FrameCycle 5, ModelVAT3 5, PhysicallyBasedSubstance 2, TerrainDecal 2. `model_common.fxh:49-70` uses direct `cModelCommon[cMaterialComponentIndices[cGlobalMaterialIndex].ModelCommonIndex].<field>` forms (`ADJUST_TO_TERRAIN_HEIGHT`, `cAlignToTerrainNormal`, `cTexScrollSpeed`, `cOpacity`, `cModelDiffTex`). `functions_raytrace_model.fxh` uses `MATERIAL_CONSTANT_EX`-style direct indexing with explicit material ids (`rgi.MaterialIndex`, `materialID`).

**The 25-entry static buffer table (PROVEN).** Table `0x145572130`, 25 records of 16 B `{char* name; ...; u32 kind at +0xc}`: entry 0 `cMaterialComponentIndices` (0x145572b00), entries 1..23 `cCloth`, `cCutOut`, `cFlipbook`, `cFrameCycle`, `cLowPoly`, `cModelCommon`, `cModelDecal`, `cModelGlass`, `cModelVAT2`, `cModelVAT3`, `cModelWater`, `cModelSkin`, `cModelHair`, `cModelPlant`, `cTechArtist01..04`, `cTechArtistExample`, `cTechArtistInternal`, `cPhysicallyBasedSubstance`, `cTerrainDecal`, `cVolumeCutout`, entry 24 `cModelVoxelTextures` (0x145573de8, kind 0x701); all others kind 3. `CreateBindlessMaterialTables 0x14238dcb0` builds `"c{}"` (`0x14557fe14`) from a component name and scans this 25-entry table to find the descriptor range (logs `"Could not find range for material component {} in material descriptor table"` `0x1455800b0` at `0x14238dfa7..` if absent), storing two ints into manager `+0x1800[slot*8]` (`0x14238dffb/0x14238e007`). It binds component buffers into the bindless descriptor table `q[q[0x14746f2d0]+0x170]` via `0x1423cddc0(<descriptor/device object>, q[q[0x14746f2d0]+0x170], slot, &view, 1, range)` in `0x14238e1f0` (`0x14238e359`; first bind at `0x14238e2b7`; slot 24 / `cModelVoxelTextures` via `q[q[0x1472e71c0]+0x2c8]+0x90` at `0x14238e184..1b8`; default texture view `0x1423a5910` at `0x14238e3eb..42c`).

**CPU/GPU structures and upload (PROVEN).**
- `BuildMaterialStructures 0x14238e780`: counts active components from manager `+0x280` (0x60-byte records, flag `+0x40`); if count `> 24` (`0x14238eee1 49 83 FD 18 0F 86 ...`, log `0x145580170` `"Number of material components {} exceeds MAX_MATERIAL_COMPONENTS..."`) → **MAX_MATERIAL_COMPONENTS = 24** (fixed maps: `+0x1740`, `+0x1800`, `+0x18c0`, `+0x1960` are 24 entries). For each component it computes byte layout of its sections/parameters, assigns field offsets via `0x1423bc1b0` (stored at parameter `+0x30` and lookup map `manager+0x1140`), builds `DefineFlags` word allocation (`+0x1740` = size, `+0x1744` = aligned stride: min 16/pow2 up to 128, else 128-aligned), writes index-table sizes `manager+0x1138 = active*4` and `manager+0x113c = aligned row stride` (`0x14238f4a6/f4f6`), resets/rebuilds slot map `+0x18c0` (24 dwords, `-1` inactive) and `+0x9e8` name→slot tree, and logs `"Material component {} not found in bindless material descriptor table!"` (`0x145580200` at `0x14238f96c`) or `"Material component {} is not a structured buffer in material descriptor table!"` (`0x145580250` at `0x14238f836`).
- **Staging records:** `manager+0x1960` has 24 x 0x40 B; each has `+0x18` data pointer/vector, `+0x20` end, `+0x30` GPU handle, `+0x3c` dirty byte. `0x142390390` computes the row index from `cMaterialComponentIndices` row `manager+0x1938` at `arg2*[+0x113c] + active_index*4` (`0x1423904a9..`), checks type-size equality against `0x1455727e8`, and copies `arg7` bytes to `staging[slot].data + stride([+0x1744])*row + field_offset` (`0x14239054a`), setting dirty `+0x199c` = 1 (`0x14239054f`). `0x1423901b0` computes word/bit from layout `+0x30` (`>>5`, `&0x1f`) and sets/clears that bit in the same staging row (`0x142390307..0x14239033b`), sets dirty.
- **Upload/bind `0x14238db10` (vtable `+0x50`)**: when byte `+0x195c` is set, uploads the index-table CPU vector at `manager+0x1938` (size `+0x1940-+0x1938`, row stride `+0x113c`, display name `"Material Component Index Table"` `0x145580138`): `0x1424703d0(ctx, &handle +0x1950, i[+0x113c], {size,ptr}, 20, name, 5, 1.5f, 1024, 0x4000)` at `0x14238dbb7..0x14238dbdd`, then clears `+0x195c`; then for each of the 24 component staging records whose dirty byte `+0x3c` is set calls `0x14261b590` → `0x1424703d0(ctx, handle+0x30, stride(+0x1744), {data,size}, 20, 0x14543b5b5(empty), 5, 1.5f, 1024, 0x4000)` (`0x14261b5fe`) and clears dirty; finally always calls `0x14238e1f0` at `0x14238dc88` to bind the 24 component ranges (and slot 24). (`0x1424703d0`: `arg3` row alignment, `arg4` `{size,ptr}`, `arg5=20` constant — meaning of 20 UNKNOWN.)
- **Generated shader header `0x14237a260`** (called from `0x1423769d0`, table `0x1455715b8`): emits `// (Generated) structs for material components` (`0x14557fd10`), `struct MaterialComponentIndexTable { uint <Comp>Index; ... uint _padding<i>; }` with one `uint` per active component and `(0x113c-0x1138)/4` padding `uint`s (`_padding{}` `0x14557fd40`, `0x14237a3b0..a552`), then one `struct <Comp>Struct { ... }` per component with fields typed from table `0x1455716c0` (names: float, int, int2, int3, float2, float3, float4, uint, ERROR_TYPE, ...) and `DefineFlags<word>` / `Define_<name>` fields (`DefineFlags{}` `0x14557fd50`, `Define_{}` `0x14557fd60`), padding from table `0x1455727e8`, and `bool Has_<Name>(in <Comp>Struct matStruct) { return matStruct.DefineFlags<word> & (1u << <bit>); }` (`0x14557fd70`/`0x14557fd98`, `0x14237b357..0x14237b530`). Inputs: component records `manager+0x280` (0x14235a240) and 0x1740 layout arrays (0x14235a290), plus `manager+0x1138/0x113c`; bit/word indices come from parameter record `+0x30`.
- **Root constant.** `cbMaterialIndex` (string `0x1455811e0`; used by effect root-signature parser `0x142380730` and Protected `0x14afbbe40`), `cGlobalMaterialIndex` (string `0x145580158`; referenced by Protected `0x14a653300`, tertiary vtable `+0x10`), `m_UseMaterialIndexRootConstant` (string `0x145580520`; referenced only by Protected `0x14a62a790`), effect keys `GlobalTableIndex` `0x1455804e0`, `BindlessTables` `0x1455804f8`, `UseStaticSamplers` `0x145580508`, `TableIndex`/`TableOffset`/`RangeIndex`/`RangeOffset` `0x145580668..698`. The per-draw write of `cGlobalMaterialIndex` is **Protected/UNKNOWN**; the data path proves the root constant is how a draw selects its row in `cMaterialComponentIndices` (which then indexes each `c<Comp>` structured buffer). `BDT_MATERIALS` `0x145572d70` is the bindless descriptor-table type for these component buffers.
- **Identifier chain (summary):** `.fxm` blueprint → component/parameter records (`0x14258ee10`/`0x142616dc0`) → component layouts (`BuildMaterialStructures`: field offsets, DefineFlags bits, 24 max) → `.cfg` material values copied by `0x1426140b0` → setters `0x1423901b0`/`0x142390390` into CPU staging rows (component instance row from `MaterialComponentIndexTable`) → `0x14238db10`/`0x14261b590` upload to GPU structured buffers + `Material Component Index Table` → `CreateBindlessMaterialTables`/`0x14238e1f0` bind 24 buffers into descriptor table `BDT_MATERIALS` → per draw `cbMaterialIndex.cGlobalMaterialIndex` selects row of `cMaterialComponentIndices`, shader macro indexes `c<Comp>[row.<Comp>Index].<field>`; `DefineFlags` bits are tested by generated `Has_*` / shader defines.

### 10.5 Viewer today: what is drawn and what the ignored options mean (user-visible gap)

- **Viewer `.fxm` handling (PROVEN from Rust):** `rust/files/src/templates.rs` reads all 23 `.fxm` files and extracts **only `default` values** (by lowercased name), keyed by material class (`ModelCommon` etc.) and field name; it ignores `[option:]`, `[required:]`, `type`, `define` dependency, `min`, `max`, `name`, `desc`, and does not build components/DefineFlags/indirection tables. `rust/files/src/material.rs` reads a subset of `.cfg`/default fields into its own `Material` struct (`Fields::value/number/is_on/color`) and `rust/render` draws with its own GLSL shaders (not the shipped `.fxo`). No viewer code uses bindless component buffers, `cbMaterialIndex`, or the generated structs.
- **Numbers:** of 311 shipped `.fxm` declarations, **106 names appear nowhere in the viewer's Rust/GLSL sources** (85 parameters + 21 defines; list below). **20 declarations have zero references in shipped shader source** (15 of them are the `TechArtistExample` example params, plus `ModelCommon:RENDER_BEFORE_DECALS`, `ModelCommon:FARM_FIELD_WIND`, `ModelDecal:cExperimentalAlphaFadeoutMinAlpha`, `TerrainDecal:cDisplacementFloor`, `TerrainDecal:cDisplacementCeil`). The viewer does read/draw many options (205 names appear somewhere; e.g. all 18 ModelWater options, most ModelCommon diffuse/normal/parallax/dye/glow/window/ripple/uv/sheen/splat options, ModelPlant wind/AO, ModelVAT2 controls, Cloth texture/rim/ripples, ModelDecal GBuffer/border fade, Flipbook, FrameCycle diffuse/opacity/scroll/tiling, ModelGlass reflectivity, LowPoly gloss/glow, PBas metallic map, TerrainDecal diffuse/height). "Touched" only means the name exists in viewer code; some are partial/stricter. `[no-viewer]` in 10.2 is the exact **no literal reference** list:
  - **Cloth:** `NORMAL_ENABLED`, `METALLIC_TEX_ENABLED`, `FLAG_CUSTOMIZATION_ENABLED`, `cStripesAreaX`, `cStripesAreaY` → flag stripe customization and define-gated normal/metallic paths are not implemented.
  - **CutOut:** `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION`.
  - **FrameCycle:** `cEnableDiffuseRamp`, `cDiffuseRampTex`, `cEnableEmissiveRamp`, `cEmissiveRampTex`, `cEmissiveIntensity`, `cAlphaBlendEnabled` → frame-cycle palette/emissive ramps and blend toggle ignored.
  - **LowPoly:** `cMetallicLowPoly`.
  - **ModelCommon:** `PUDDLES_ENABLED`, `NORMAL_ENABLED`, `HEIGHT_MAP_BASED_WETNESS_ENABLED`, `cMaxWaterLevel`, `ENABLE_ICON_VISIBILITY`, `ENABLE_ICON_DEPTH_BIAS`, `cIconDepthBias`, `WATER_CUTOUT_ENABLED`, `RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION`, `cAlignToTerrainNormal`, `cUseTerrainTinting`, `cTerrainTintIntensity`, `cBoostTerrainTinting`, `cRayTraceTransparency`, `cApplyDamageDirt`, `SPLAT_SCALE_INVARIANT` → puddles/height-map wetness (water level), terrain tint/grit, icon depth bias, terrain-normal alignment, damage dirt, raytrace transparency, water-cutout stencil ignored (some are indirect via viewer's own shader logic, e.g. normal/metallic textures, but the option switch itself is not read).
  - **ModelDecal:** `cDontRenderMisc`, `cDisableDepthBias`, `cHigherDepthBias`, `cNoDecalCutoffInOutlineShader`, `cExperimentalAlphaFadeoutMinAlpha`, `cExperimentalEnableAlphaFadeoutDebugView` → decal G-buffer misc toggle/depth bias/outline behavior ignored.
  - **ModelHair:** `cSpecAnisotropy`, `cPrimarySpecGloss`, `cSecondarySpecGloss`, `cSpecularMix`, `cSpecularDistance` → all hair shading parameters ignored (hair drawn as ordinary surface).
  - **ModelPlant:** `cWindRipplesMode`, `PLANT_OLD_MSAA_TEX_ENABLED`, `PLANT_BOOST_A2C_OPACITY`, `cPlantExperimentalShadowTextureBias`, `cPlantExperimentalShadowBlur`, `cPlantExperimentalShadowDepthBiasWS`, `cPlantExperimentalSilhouetteEnhancement`, `cPlantExperimentalInnerDarkening` → experimental plant shadow/silhouette/inner-darkening and A2C alpha boost ignored.
  - **ModelSkin:** `cTranslucency`, `cTranslucencyColor`, `cSkinBlurRadius`, `cSkinBlurColor` → subsurface skin shading/portrait blur ignored.
  - **ModelVAT2:** `VTX_ANIM_PACK_NORM`, `cVtxAnimTexSizeX`, `cVtxAnimTexSizeY`, `cVtxAnimPaddedSizeX`, `cVtxAnimPaddedSizeY`, `cVtxAnimPosTex2`, `cVtxAnimColorTex`, `VTX_ANIM_SEQUENCE_CONTROLLED`, `cVtxAnimNormalTex` → packed-normal/secondary position/color/normal textures and sequence control ignored.
  - **ModelVAT3:** `VAT_TYPE`, `cPositionTexture`, `cPositionTexture2`, `cRotationTexture`, `cColorTexture`, `cSpareColorTexture`, `cPlaybackSpeed`, `cHoudiniFPS`, `cFrameCount`, `cInterframeInterpolation`, `cInterpolateColor`, `cInterpolateSpareColor`, `cSupportSurfaceNormalMaps`, `cAdditionalObjectSpaceOffset`, `VTX_ANIM_SEQUENCE_CONTROLLED`, `cMeshBoundMin`, `cMeshBoundMax` → VAT3 (Houdini VAT 3.0) has no viewer equivalent at all (the viewer only implements VAT2).
  - **PhysicallyBasedSubstance:** `METALLIC_TEX_ENABLED` (viewer reads `cModelMetallicTex` directly, not the define).
  - **TechArtist01..04:** `cAlbedoColor` (all 4) → albedo tint ignored.
  - **TechArtistExample:** `cAlbedoTexture`, `cAlbedoColor`, `cAlphaFactor`, `cGlowIntensity`, `NORMAL_MAP_ENABLED`, `cNormalTexture`, `cUVScrollEnabled`, `cUVScrollDirection`, `cUVScrollSpeed`, `cColor`, `cFloatValue`, `cIntValue`, `cBoolValue`, `cTexture`, `BOOL_DEFINE`, `INTEGER_DEFINE`, `cFloat3Value` → example/debug shader not drawn.
  - **TechArtistInternal:** `MODEL_TECH_ART_ALPHA_BLEND`, `MODEL_TECH_ART_DOUBLE_SIDED`.
  - **TerrainDecal:** `cDisplacementFloor`, `cDisplacementCeil`, `GLOSS_TEX_ENABLED`, `cGlossTex` → displacement bounds and gloss map ignored.
- **Other gaps independent of single options:** the viewer does not gate shader features by `.fxm` `[option:]`/section `[required:]`; does not use the engine's `DefineFlags` bitfield (`0x1423901b0`) or `MaterialComponentIndexTable` indirection; does not resolve material textures through `CTextureManager` bindless ids (`0x142402e10`); uses its own shader formulas rather than compiled `.fxo` and generated component structs; material-set (`MaterialSet`) texture entries are not part of this `.fxm` path (viewer reads cfg materials directly).

**Checked against our code and all shipped files (2026-12-27, archives chat; 90,333 materials).** The list above goes by names in the
source as it was then. What counts is a field that shipped files set to something else than its default, in an effect that reads it.
Shader lines are of the shipped sources; which of them the exe binds, and with which defines, was not looked at for this table.

| # | Field | Set in the files | What the game does | What one would see | Ours |
|---|---|---|---|---|---|
| 1 | `cApplyDamageDirt` (ModelCommon, default ON) | on in 69,810 of 70,063, off in 253 (ruins) | `functions_pbr.fxh:394-416`, defined by `model_pbr`, `model_decal`, `decal_pbr`: noise from three sides, `smoothstep(0, 0.6, damage)`, colour to (43, 35, 32)/255, gloss to 0 | a damaged building gets brown, dull patches | MISSING |
| 2 | `ModelSkin.*`, `ModelHair.*` | 98 and 45 materials, portraits | `model_skin.fx`, `model_hair.fx` | light under the skin, two shines in the hair | MISSING, on the renderer chat's list |
| 3 | `cMetallicLowPoly`, `cGlow` (LowPoly) | 37 and 9 | `model_lowpoly.fx:136, 137` | metal of the timber bridge, the chariot and the unit banners; glow of banners | metal and glow written 2026-12-27 (`Surface::plain_metal`, `plain_glow`), waits for the hand-in; that the glow stops at 1 is INFERRED |
| 4 | `cDontRenderMisc` (ModelDecal) | 209 | `model_decal.fx:97`, `decal_pbr.fx:635`: gloss, metal and AO of what lies below stay | shine of quays and a few houses under a decal | MISSING (normal and diffuse are read). The viewer lights a decal by itself and has no G-buffer, so the shine of what lies below is not there to keep |
| 5 | `GLOSS_TEX_ENABLED` (TerrainDecal) | 10 (cliff caves) | `decal_terrain.fx:106` | uneven shine of these decals; the three cliff caves have a factor of 1 and are smooth as a mirror without it | written 2026-12-27 (`Material.gloss`, `u_gloss_in_red`), waits for the hand-in (rule PROVEN below) |
| 6 | `SPLAT_SCALE_INVARIANT` (ModelCommon) | 49 | `model_common.fxh:1269`: places times the mean scale | finer sand on scaled Egyptian dunes: 7 files scale the mesh by 8, 16 places in the horizon islands by 0.23 to 1.10 | written 2026-12-27 (`layers::sized`) |
| 7 | `WATER_CUTOUT_ENABLED` | 1,040, mostly ships | `model_common.fxh:1411`: marks where no water is drawn | no sea inside a hull; we draw no sea, 39 files also have a basin | not looked at in those 39 |
| 8 | `PUDDLES_ENABLED`, `cMaxWaterLevel` | 310, 266 | `functions_wetness.fxh:36-52` | puddles in rain | we have no rain |
| 9 | `cBoostTerrainTinting`, `cTerrainTintIntensity` | 8,006, 1,361 | tint by the ground of the island | needs an island | not drawn |

Number 5 is used in the game (PROVEN): `decal_terrain.fx` itself is only for BobNet, but 0x1423f7ec0 reads the decals of that effect for the baking of the ground: it sets
bit 2 for `GLOSS_TEX_ENABLED` (0x1423f8005) and bit 1 for `HEIGHT_MAP_ENABLED` (0x1423f8084). `terrain_baking.fx:914` then takes gloss = red of `cGlossTex` x
`cGlossinessFactor`, without the bit the factor alone.

No gap: `cWindRipplesMode` (564 set it; `ComputeCurrTreeWind`, the only reader, is called by no shipped source); `VTX_ANIM_SEQUENCE_CONTROLLED`
(on in every file, and our pieces follow the sequence too); the ramps of `FrameCycle` (built, in the next version). The colour of a
material is raised to 2.2 by the game (0x142390106, 0x14239011d) and by us. 59 of the unread names keep their default in every file.

**How the damage of a MODEL reaches the shader (PROVEN 2026-12-27, plain code of the installed exe).** The same byte as for cloth
(`ANNO117-CLOTH.md`: 0 whole, 255 no hit point left) comes in the same 72-byte record at +0x28. 0x1424b3870 (called at 0x1424b452b) takes
`byte >> 4`: 0x1424b392e `movzx r13d, byte [rdx+28h]`, 0x1424b3933 `shr r13d, 4`; it is 0 when bit 0x8000 of the record's +0x38 is set
(0x1424b3927). **Cloth adds 7 before the shift, a model does not.** It stands in bits 28 to 31 of the mesh's +0x50 (0x1424b3d44, 0x1424b3d68).
0x1424b3df0 puts it into bits 0 to 3 of the second word (0x1424b3e98, 0x1424b40ed), 0x1424b5780 copies that to `ModelInstanceData` +0x14.
The shader: `GetDamage` = `(Data.y & 0xF) / 15` (`functions_model.fxh:102`), so 0 to 1 in 16 steps. No name of a constant: it is a field of the
buffer `cModelInstanceDataBuffer`. `cApplyDamageDirt` itself is a field of the material (`MATERIAL_CONSTANT`). Anno 1800 was not looked at.

### 10.6 Residual UNKNOWNs (job 114)

- **Protected code (>= 0x1478ed000), not inspected:** vtable `+0x10`/`+0x18` wrappers `0x14a64da30`/`0x14a650780` (when and how often collect/build/tables run; per-frame schedule); `+0xe8`/`+0xf0` wrappers `0x14a653d80`/`0x14a656c40` (material record release/update); `0x14a653070`/`0x14a653300` (`cGlobalMaterialIndex` root-constant writer); `0x14ab326b0` (cfg material reader for ShaderID/VertexFormat/NumBonesPerVertex); `0x14afbbe40` (effect root-signature `cbMaterialIndex`); `0x14afc6da0` (material object initialization/defaults copy); `0x14afcdca0`/`0x14afcca60` (material-instance apply / texture request publication). All remain UNKNOWN.
- **Index-table row allocation:** who writes component instance indices into rows of `manager+0x1938` (`cMaterialComponentIndices` contents) was not found in plain code (`0x1423901b0`/`0x142390390` only read rows); likely Protected apply path (UNKNOWN).
- **`MaterialSet` path:** old §5.5 chain addresses shifted into other functions; the installed material-set record parser, handler, and texture loader chain were only located by containing function, not re-decoded (UNKNOWN).
- **Blueprint metadata use:** whether `min`/`max`/`name`/`desc` are used only by editor/UI is INFERRED; no runtime reader found. Whether `[required:]` gates field inclusion/layout or is only validation metadata is UNKNOWN.
- **Misc constants:** meaning of constant `20` passed to `0x1424703d0`; full enum mapping for config type ids 9/10/11/12/13/14/15 and layout type table `0x1455716c0` beyond observed entries; exact preprocessor step that turns `.fx` MaterialRef options into `#define`s (INFERRED); `GetMaterialThreadSafe` cache eviction (`0x142692fb0`) details and `0x14258b970` cache release policy.
- **Viewer:** the per-option "drives" mapping in 10.2 is from shipped shader/section names and file references, not a line-by-line audit of every viewer consumer; the exact 106-name no-viewer list is literal-name based (some effects may be approximated indirectly, but the option value itself is not read).

## 11. MT_DECAL: CDecalManager, the DECAL config and render objects (job 93, 2026-12-27, installed exe + shipped data)

### 11.1 Manager identity and layout

- **PROVEN** `MT_DECAL` is render-engine manager **id `0x13`**, size **0x340** (`DecalUpdateContextPool` name in
  `ANNO117-MANAGER-MAP.md`), constructor **`0x1425690a0`**, singleton **`[0x1472e7290]`** stored at
  `0x1425694ac` (`48 89 35 dd dd d7 04`). Primary vtable **`0x145598d88`**; secondary vtables
  `+0x20 = 0x145598d18`, `+0x28 = 0x145598d50`. Other owned objects installed by the ctor:
  `+0x80` vtable `0x145593dc8` (object 32 bytes), `+0xb8` vtable `0x145593f38`, `+0xf0` vtable `0x145593f90`,
  `+0x128` vtable `0x145592be0`, `+0x150` vtable `0x145593ab0`, `+0x2b0` vtable `0x145593a58`.
  `+0x148` is the update-context pool created by the constructor through protected
  `0x155c4f8a4(obj, 23, "DecalUpdateContextPool"@0x14559a958)` (body UNKNOWN). Lists/vectors at
  `+0x80/+0x88`, `+0xb8/+0xc0`, `+0xf0/+0xf8` are the three per-type render-object pools; `+0x130/+0x138/+0x140`
  hold the released-object list/count; `+0x1a8..+0x1b8` is a hash map used by release; `+0x68 = -1`, `+0x6c = 0`.
- **Vtable `0x145598d88` (29 slots)** — plain / delegated targets:
  `0 dtor 0x142569510`; `1 0x142569020`; `3 0x142569730`; `4 0x142569ec0`; `5 0x14256a190`;
  `6 0x14256a200`; `10 0x14256a230` thunk → protected `0x14add8540`; `11 0x14256a330`;
  `15 0x14256a340` thunk → protected `0x14addafd0`; `18 0x14256a660` thunk → protected `0x14addb360`
  (the per-frame/update-context walker); `19 0x142392570`; `20 0x14256a750`; `24 0x14258a5b0`;
  `25 0x14258a610`; `27 0x14256d620`; `28 0x14252d480`; other slots return constants/no-ops
  (`0x140394bf0`, `0x140394c00`, `0x1403d4d70`).

### 11.2 The DECAL config reader `0x14232afa0`

The installed DECAL class reader is **`0x14232afa0`** (table slot `0x14556bd78`, 1281 B; it gates on
protected `0x14a4b2540`). It first checks `Type` against the **3-entry table `0x1455916f8`**
(`Terrain`, `Vehicle`, `Terrain-Baked`), stores the matched index at **`+0x70`** (the second read branch
writes the type name back from that index, `0x14232b3d6..`), then reads:

| tag | offset | reader |
|---|---|---|
| `Name` | `+0x78` string | `0x140402050` at `0x14232b0ee` |
| `Extents.x/.y/.z` | `+0x98/+0x9c/+0xa0` float | `0x14042e8e0` at `0x14232b114..160` |
| `TexCoords.x/.y/.z/.w` | **`+0xa4/+0xa8/+0xac/+0xb0` float** | `0x14042e8e0` at `0x14232b16c..1b8` (the `0x142329e70` address in old notes lies inside function `0x142329e60`, see §11.4; it is not the DECAL config reader) |
| `OnStreets` | **`+0xb4` bool** | `0x140400350` at `0x14232b221` |
| `FadeDuration` | `+0xb8` float | `0x14042dec0` at `0x14232b273` |
| `HasDetails` | `+0xbc` bool | `0x140400350` at `0x14232b29c` |
| `DetailMeshEmpty` | `+0xbd` bool | `0x140400350` at `0x14232b2c5` |
| `DetailColorKey` | `+0xc0` float3 | `0x1404fbe60` at `0x14232b2d1..2eb` |
| `DetailColorTolerance` | `+0xcc` float3 | `0x1404fbe60` at `0x14232b2f7..311` |
| `DetailAlphaRef` | `+0xd8` float | `0x14042e8e0` at `0x14232b31d..337` |
| `DetailDensity` | `+0xdc` float | `0x14042e8e0` at `0x14232b343..35d` |
| `DetailScaleRange` | `+0xe0` | protected `0x148494be0` at `0x14232b36d..383` (value UNKNOWN) |
| `DetailTemplateFileName` | `+0xe8` wide string | `0x1404004d0` at `0x14232b3a9` |
| `GenerateGrassOnDecal` | **`+0x108` bool** | `0x140400350` at `0x14232b256` |

The old audit counted 4,311 shipped DECAL entries (`Terrain` 3,153 + 1,006, `Terrain-Baked` 74 + 47,
`Vehicle` 31) with `TexCoords.x = y = 0`, `z = 1`; `w` was not counted. `0x14232afa0` has no branch that
uses `TexCoords` itself; no consumer of `+0xa4..+0xb0` was found in the manager/render-object path read
here (UNKNOWN whether a shader or protected update uses it).

### 11.3 Decal render objects, pass selection, sort key and release

- **Creation `0x14256b230`** (called from protected `0x14a4d3050` at `0x14a4d30ca` with
  `manager = q[config+0x40]`, `type = b[config+0x70]`, `owner = q[q[q[config+0x40]]+0x60]`,
  `OnStreets = b[config+0xb4]`):
  - selects one of three pools by `type`: type 0 grows pool `manager+0x80` (`0x142693800`), type 1 pool
    `manager+0xb8` (`0x142693630`), type 2 pool `manager+0xf0` (`0x1426933d0`), pops the next context
    record, and records the slot index at context `+0xa8` (types 0/2) or `+0x60` (type 1);
  - initializes the render object with vtables **`0x14558fef0`** and `+8 = 0x14558ff50`, `+0x10 =
    0xffffffff3fffffff`, `+0x18 = +0x20 = 0`, `+0x28 = 0xff000001`, `+0x2c = 0`, `+0x30 = context ptr`,
    `+0x38 = owner` (or `[manager+0x1d0]` when arg3 is null), `+0x50 = +0x5c = +0x64 = 0`, `+0x6c = -1024f`,
    `+0x70 = 4`, `+0x74 = -1` (fade state/sentinel), `+0x75 = flags & 0xf8`, `+0x78 = -1`, `+0x80 = 0`;
  - writes `OnStreets` into bit 0 of context byte `+9` (`0x14256b489..8d`).
- **Pass selection `0x1424dd6f0`** (table `0x14558ff10`): **[Job 206, confirmed 2026-12-30: pass selection and `0x14232afa0` config offsets re-read; protected callers remain protected; see ANNO117-06-SHADERS.md "Job 206".]** if `q[obj+0x30] == 0` or
  `f[q[obj+0x30]+0x20] == 0` returns 0 (not drawn). If context type byte `[+8] == 1` (Vehicle) returns
  `0x40` ("Vehicle Track Decals") when `obj+0x74 == -1`, else `0x140` (`0x40 | 0x100`). Otherwise with
  `t2 = settings+0x13c != 0` (forward path): `t3 = ([context+9] & 1 ? (t2 ? 0x28 : 0x02) : (t2 ? 0x14 : 0x01))`
  (`OnStreets` → pass 2 / 0x28, else pass 1 / 0x14), and returns `t3` or `t3 | 0x100` when `obj+0x74 != -1`
  (old note INFERRED bit 0x100 as the moving/PreZ pass; the state itself is `+0x74`). The pass order,
  registration and OnStreets/forward mapping are in `ANNO117-OPTIMIZATION-MAP.md` §"Ground pictures".
- **Sort key `0x1424dd6b0`** (table `0x14558fef8`): `out[0] = q[obj+0x38]` (owner) and
  `out[8] = ((b[context+9] & 1 | b[context+8]*2) * 4 | (b[context+0x10] & 3)) * 8`
  (`(type*2 | OnStreets) << 2 | field(+0x10) & 3`, then `<< 3`); job `0x1426771b0` sorts by it rising
  (materials made first drawn last, §optimization map).
- **Release `0x14256b4b0`** (`rd3d::CDecalManager::ReleaseRenderObject`, 1010 B; called from `0x142328200`
  and `0x14247a311`): resets the object, looks up its record in the manager hash map `+0x1a8`
  (FNV-1a64 hash of the object pointer/word), calls `0x1426646a0` with the frame clock
  `[0x14746f0c8]+0x320`, `obj+0x30+0x20` and arg3, computes the doubled maximum extents
  `2*max(+0x5c,+0x60,+0x64)` and uploads/updates the GPU record through `0x14234cc40([context+0x18]+0x50,
  context+8, 1, context+0x50, size, 4*maxExtent)` (`0x14256b78e`); logs through `0x14056a730`/`0x1403d5d50`
  with name `"rd3d::CDecalManager::ReleaseRenderObject"` when a slot/effect is missing; then resets the
  object fields (vtables `0x14558fef0`/`0x14558ff50`, `+0x74 = -1`, `+0x78 = -1`) and pushes it onto the
  released list `manager+0x130/+0x138/+0x140`.

### 11.4 Update-context data and the `0x142329e60` correction

The function around `0x142329e70` is **`0x142329e60`** (table `0x14556cdf0`, 264 B). It is a callback for
decal update-context record type words `arg2+2`:
- `49` → returns the global vector `0x1474b3be8` after calling `arg1.vt14`;
- `50` → returns the global vector `0x1474b3bf8` after calling `arg1.vt15`;
- `51` → returns the global integer `0x1474b3c04` from `arg1.vt16` (length 4).
It is not the config reader and does not read `TexCoords`; the `DecalUpdateContextPool` itself is created
in the protected constructor call (`0x155c4f8a4`), and the manager's update walker (`slot 18` →
protected `0x14addb360`) is UNKNOWN.

### 11.5 Viewer impact and residual UNKNOWNs

**Checked by the renderer chat, 2026-12-27.** The order agrees with ours: sort key `0x1424dd6b0`, sorted at `0x1426771b0`.
Not missing, but nothing to build for one object: `GenerateGrassOnDecal` (753 decals in 730 files) only shows or hides grass
that the island has already, and no reader of the detail settings was found (72 decals have `HasDetails` 1); both with their
proofs in `docs/shared/fixes/cloth-and-plants.md`, "GenerateGrassOnDecal" and the lines above it.

- The viewer's pass order for ground decals is already built (`Turn` in `rust/files/src/material.rs`,
  following `0x1424dd755`/`0x1424dd6f0` in `ANNO117-OPTIMIZATION-MAP.md`), and flat planes/proportions
  match the `Extents` model. Still missing or unverified in the viewer: the **detail system**
  (`HasDetails`, `DetailMeshEmpty`, `DetailColorKey`, `DetailColorTolerance`, `DetailAlphaRef`,
  `DetailDensity`, `DetailScaleRange`, `DetailTemplateFileName`), **`GenerateGrassOnDecal`**, the
  `FadeDuration`/`+0x74` fade state, the vehicle moving pass `0x40|0x100`, and any use of
  `TexCoords.w` (engine consumer UNKNOWN too). The protection limit of this job is protected caller
  `0x14a4d3050` (only its argument expression at the call was read), update walkers `0x14addb360`,
  `0x14add8540`, `0x14addafd0`, pool ctor `0x155c4f8a4`, `0x14a4b2540` and `0x148494be0`.
- **UNKNOWNs:** exact `DecalUpdateContextPool` update/fade at `0x14addb360`, the meaning of context
  fields `+0x10`, `+0x18`, `+0x20` (only their uses in pass/sort keys are proven), the consumer of
  `TexCoords` and `w`, the detail-mesh/colour generation algorithm, and how `GenerateGrassOnDecal` places
  grass.
- **confirmed 2026-12-30 (Job 220C):** the DECAL reader `0x14232afa0` stores `FadeDuration` into `+0xb8` (`0x14232b262 lea r8,[rsi+0b8h]`, call `0x14232b273`); its consumer remains **UNKNOWN** (protected `0x14addb360` walker not read). No proof that `FadeDuration` is a removal fade.

---

## 12. MT_LIGHT screen-space reflections (job 120, 2026-12-27, installed exe + shipped shader) **[Job 238 confirmed 2026-12-30: `cHiZBuffer` = packed max-reversed-Z depth pyramid `"HiZ Max Texture"` (`renderer+0x948`), atlas `(3w/4)×(h/2)`, built by pass 0x16 "Hierarchical Z Generation" `0x1426531d0` using `depth_occlusion.fx`; SSR pass `0x142525300`; terrain `RaymarchTerrain` fallback in `functions_terrain.fxh:908-1020`; see `shared/fixes/rendering-and-materials.md` Job 238.]**

**Scope and labels.** All addresses are the installed `Anno117.exe` (`4FCB96B3...`) unless marked
*older build*. Code at `>= 0x1478ed000` was **not inspected** (Protected); such targets are listed in
12.8. PROVEN = read in installed exe bytes or shipped shader source (`data/shaders/fx/ssr.fx`,
`include/amd_ffx_*.fxh`, `functions_lighting_base.fxh`, `model_water.fx`, `water_inland_water.fx`,
`water_ocean.fx`); INFERRED is said as such. Older notes were leads only:
the old callback address `0x1425241b0` is **inside** the installed function `0x1425232e0` (not a function
start), the old "returns at once when byte +0x1c9 is off" belongs to the pass body `0x142525300`
(`0x142525308`), and the old registrations `0x1422aa65b`/`0x1422aa683` now lie inside the settings writer
`0x1422aa410`; installed registrations are `0x1422ad0cb`/`0x1422ad0f3` (below).

### 12.1 Manager, object creation and pass identity

- **MT_LIGHT manager (id 9).** Vtable `0x145598150` (`slots 0x145598150 40`), ctor stub `0x142581110`
  (`f1 = 0x14ae3b910(arg1)`, target Protected), manifest `[0x14746f608]` (cleared by base dtor
  `0x1425814f0` at `0x142581514`). Slots used by SSR:
  - `+0x18` `0x142581680`: init (creates `manager+0x40`, calls `0x142583d30` at `0x1425817de`, loads
    `light.fx`, creates the global-table wrappers `+0x60 cPrefilteredBRDF`, `+0x160 cReflectMap`
    (`0x142581cad`), `+0x168 cReflectTransparentDepth` (`0x142581da6`), `+0x170 cRTDiffuseTex`,
    `+0x178 cRTViewZ`).
  - `+0x50` `0x142582f10`: per-frame global texture bindings (`cReflectMap`, `cReflectTransparentDepth`,
    `cRTDiffuseTex`, `cRTViewZ`) — 12.5.
  - `+0x60` `0x142583130`: lamp upload (E13b in `data-loading-speed.md`), not SSR.
  - `+0x70` `0x1425845d0`: fills the 0x50-byte light/environment constants at `manager+0x68..+0xb4` from
    local context `[[0x14746f610]+0x3dc8]` fields `+0x3ca8..+0x3cd8` (smoothstep 2.2 at `0x1451db860`)
    and re-binds `cPrefilteredBRDF` (`+0x60` <- `+0x118`, `prefiltered_environment_brdf.dds`); not SSR.
  - `+0x78` `0x1425827a0`: per-frame SSR / RT-reflection update and the `+0x1c9` gate — 12.4.
  - `+0x90` `0x142525fe0`: shared helper walk.
  - `+0xa8` `0x142583590`: global shader defines (`ENABLE_SSR`, `ENABLE_RAYTRACED_REFLECTIONS`, ...) —
    12.6.
  - `+0xb0` `0x1425845a0` -> Protected `0x14ae3e4d0` (settings-changed hook; stub only inspected).
- **Pass 0x16 registration (PROVEN, installed).** In `0x1422aca10`:
  - `0x1422ad0cb`: `0x1422b5170(engine, 22, 38, 0x1422ae580, "Hierarchical Z Generation", 0)` — pass id
    `0x16`, MT slot 38 `MT_POSTEFFECT`, thunk `0x1422ae580` -> `0x1426531d0`.
  - `0x1422ad0f3`: `0x1422b5170(engine, 22, 9, 0x1422ae590, "SSR computation", 2)` — pass id `0x16`,
    MT slot 9 `MT_LIGHT`. Thunk `0x1422ae590` (21 bytes):
    `48 8b 05 71 10 1c 05` (`mov rax,[0x14746f608]`) `48 8b 48 48` (`mov rcx,[rax+0x48]`)
    `48 85 c9` `0f 85 5c 6d 27 00` (`jne 0x142525300`, the real body) `c3`. So the pass body is
    **`0x142525300`** and runs only when `[[0x14746f608]+0x48]` (SSR object) exists.
  - Pass id `0x11` feeds the reflection mask: `0x1422ad012` `"Inland Water Reflection mask"` (slot 31,
    thunk `0x1422ae530` -> Protected `0x14ac599c0`, UNKNOWN) and `0x1422ad037` `"Transparent object
    Reflection mask"` (slot 15 `MT_MODEL`, thunk `0x1422ae540` -> `0x142625ea0(engine, 0x200000)`, which
    draws the material pass/variant bit `0x200000`). Shipped shaders with a non-empty SSR technique:
    `model_water.fx` `ScreenSpaceReflect` (`psModelWaterSSR`, `sbModelWaterSSR`, `RTT_REFLECTION_MASK`,
    writes `float4(0.5+0.5*normalWS, 0.5*roughness)`), `water_inland_water.fx`
    `ScreenSpaceReflectTriList`/`TriStrip` (`psSSRLake`/`psSSRRiver`, `sbInlandWaterSSR`,
    `RTT_REFLECTION_MASK`), `water_ocean.fx` `MaskPatchInner`/`MaskPatchBoundary` (+ wireframe).
    The `ModelSSR`/`ModelVATSSR` techniques of 12 other model `.fx` files are empty (`// Nothing`).
- **Creation of the SSR object (PROVEN).** `0x142583d30` runs from init `0x142581680` (`0x1425817de`) and
  from the settings-changed slot (`+0xb0`). It first releases old `manager+0x50/+0x58/+0x48/+0x150`, then:
  - `settings+0x1f4` (RTAO) or `+0x1f5` (RTGI) != 0 -> alloc 1080 B vtable `0x14558ed88` ->
    `manager+0x50` (RT AO/GI object; job 121).
  - `settings+0x1f3` (ray-traced reflections) != 0 -> alloc 1048 B vtable `0x14558ed18` ->
    `manager+0x58` (RT reflections object; job 121).
  - `settings+0x1fc` (`ENABLE_SSR`) != 0 -> **`0x142583fb6 44 38 b6 fc 01 00 00` (`cmp byte [rsi+0x1fc],r14b`)
    `0f 84 e8 00 00 00` (`je`)**: alloc 464 B (`0x1d0`) via `0x144f1cbf0`, vtable `0x14558eca8`,
    inlined ctor at `0x142583ff0..0x1425840a2`, stored `[manager+0x48]` at `0x1425840a6`
    (`48 89 5f 48`), then `0x1425840ab` calls **`0x1425230a0`** (loads `ssr.fx`, creates global buffers,
    copies `cSSRDownscale`).
  - then `0x1425840d0(manager)` = `manager+0x150` TransparentMaskDummy target — 12.5.

### 12.2 SSR object layout (PROVEN, ctor `0x142583ff0..0x1425840a2` + use in `0x142525300`/`0x1425232e0`)

| offset | contents |
|---|---|
| `+0x00` | vtable `0x14558eca8` (slots: `+0x00 0x142522fc0` dtor, `+0x08 0x142523280` listener release/reset, `+0x10 0x1425232e0` effect-ready resource lookup, rest stubs/`0x140394bf0`) |
| `+0x08` | second effect pointer for branch A of `0x1425232e0`; ctor writes 0 (`0x1425840a2`), no writer found in readable code (12.3) |
| `+0x10` | byte, branch A all-found flag |
| `+0x18..+0x58` | branch A bindings: `+0x18 cNormalsBuffer`, `+0x20 cMetallicGlossBuffer`, `+0x28 cDepthBuffer`, `+0x30 cSSRInput`, `+0x38 cSSRHistory`, `+0x40 cSSRTarget`, `+0x48 cHiZBuffer`, `+0x50 cTransparentDepth`, `+0x58 cLastFrameColor` |
| `+0x60` | `CEffectFile*` of `data/shaders/fx/ssr.fx` (filled by `0x1425230a0`; ctor zeroed it) |
| `+0x68` | byte, branch B all-found flag (checked at `0x14252544b 44 38 5f 68`) |
| `+0x70` | effect binding object for `cbSSR` (found as 4-byte key `"cbSS"` + `'R'` in effect maps: `0x53536263`, `0x52` at `0x142523684..0x142523691`) |
| `+0x78` | `cRayCounterRW` |
| `+0x80` | `cRayListRW` |
| `+0x88` | `cTileMetaDataMaskRW` |
| `+0x90` | `cTemporalVarianceMaskRW` |
| `+0x98` | `cIntersectionResultRW` |
| `+0xa0` | `cSpatiallyDenoisedRW` |
| `+0xa8` | `cTemporallyDenoisedRW` |
| `+0xb0` | `cNormalRoughHistoryRW` |
| `+0xb8` | `cRayLengthsRW` |
| `+0xc0` | `cBlurredRW` |
| `+0xc8` | `cDispatchArgsRW` |
| `+0xd0` | `cHiZBuffer` |
| `+0xd8` | `cLastFrameColor` |
| `+0xe0` | `cRayList` |
| `+0xe8` | `cTileMetaDataMask` |
| `+0xf0` | `cNormalsBuffer` |
| `+0xf8` | `cMetallicGlossBuffer` |
| `+0x100` | `cDepthBuffer` |
| `+0x108` | `cTransparentMask` |
| `+0x110` | `cTransparentDepth` |
| `+0x118` | `cIntersectionResult` |
| `+0x120` | `cSpatiallyDenoised` |
| `+0x128` | `cReflectionHistory` |
| `+0x130` | `cNormalRoughHistory` |
| `+0x138` | `cVelocityBuffer` |
| `+0x140` | `cRayLengths` |
| `+0x148..+0x15f` | `cbSSR` staging block, 24 B uploaded at `0x1425259e3` (below) |
| `+0x160` | `SSRTarget0` (current / `cIntersectionResultRW`, also `cTemporallyDenoisedRW`) |
| `+0x168` | `SSRTarget1` (`cBlurredRW`, `cSpatiallyDenoisedRW`) |
| `+0x170` | `SSRRayLengths` |
| `+0x178` | `SSRReflectionHistory` (= consumer `cReflectMap`) |
| `+0x180` | `SSRNormalRoughHistory` |
| `+0x188` | buffer `SSRRayList` (size `w*h*4` B, stride 4) |
| `+0x190` | buffer `SSRRayCounter` (8 B) |
| `+0x198` | buffer `SSRTileMetaData` (size `ceil(w/8)*ceil(h/8)*4` B, stride 4) |
| `+0x1a0` | buffer `SSRTemporalVariance` (size `ceil(w/8)*ceil(h/8)*8` B) |
| `+0x1a8` | buffer `SSRDispatchArgs` (16 B) |
| `+0x1b0` | u32 `cSSRDownscale` = `[settings+0x200]` (copied at init `0x1425231b7 8b 88 00 02 00 00`, store `0x1425231bd`) |
| `+0x1b4` | byte 1 = run SpatialResolve (`0x142525c75`) |
| `+0x1b5` | byte 1 = run TemporalResolve (`0x142525d2f`) |
| `+0x1b6` | byte 0 = run Blur (`0x142525e89`; stays 0 -> Blur off) |
| `+0x1b8` | float `0.325` (`0x3ea66666`) -> `cbSSR.cSSRRoughnessThreshold` |
| `+0x1bc` | u32 `1` -> `cbSSR.cSSRSamplesPerQuad` |
| `+0x1c0` | float `5.0` (`0x40a00000`) -> `cbSSR.cSSRDepthThicknessScale` |
| `+0x1c4..+0x1c7` | bytes `1,0,0,1` (`0x01000001`): +0x1c4 temporal-variance enable base; +0x1c5 one-shot cleared in pass; +0x1c6 freeze switch (never set to 1 in readable code); +0x1c7 `cSSREnableOnGBuffer = 1` |
| `+0x1c8..+0x1c9` | word `1`: +0x1c8 = 1 (format switch in `0x1425244d0`, clears bit 3 of descriptor flags: `0x5e/0x9e -> 0x56/0x96`, buffer flags `0x1e1e -> 0x1616`); +0x1c9 = run flag, set/cleared per frame in `0x1425827a0` |

**Init `0x1425230a0` (PROVEN).** Builds a 0x40-byte define entry `"SSR_NEIGHBOR_WATER_CHECK"`
(`0x1425230d2`, `0x14243c250`; its inner ctor `0x14a9584a0` is Protected; the shipped `ssr.fx:345`
has `// #define SSR_NEIGHBOR_WATER_CHECK` commented out, and the `0x1425deb40` call passes a null local
define vector `r9d=0` at `0x142523140/0x14252314f`), then loads `"data/shaders/fx/ssr.fx"` (literal
`0x14558ce00`, len `0x16`) through `CShaderManager::LoadEffectFile 0x1425deb40` with out `&ssrObj->+0x60`
(`lea rdx,[rbx+60h]` at `0x142523117`) and **the SSR object itself as listener** (stack arg7 = `rbx` at
`0x14252312a`). Then copies `[settings+0x200]` -> `+0x1b0` and calls `0x142524230`.

**Global buffers `0x142524230` (PROVEN).** Creates with device `[0x1472e71f8]` vt+0x30: `"SSRRayCounter"`
(ASCII `0x14558d980`, 8 B, stride 4, flags `0xc000142`/`7710`) -> `+0x190` and `"SSRDispatchArgs"` (ASCII
`0x14558da18`, 16 B) -> `+0x1a8`; clears state bit `0x48 &=~2` and calls context vt+0xA8(buffer, 0, 1).
`0x142524470` releases both (dtor).

**Targets `0x1425244d0` (PROVEN).** Called from `0x1425827a0` when size differs; releases old `+0x160..+0x1a0`
(`0x1425251c0`), then creates via texture manager `[0x1472e7300]` vt+0x34:
`SSRTarget0` (UTF-16 `0x14558da00`) -> `+0x160`, `SSRTarget1` (UTF-16 `0x14558d9e8`) -> `+0x168`,
`SSRRayLengths` (UTF-16 `0x14558d9c8`) -> `+0x170`, `SSRReflectionHistory` (UTF-16 `0x14558da78`) ->
`+0x178`, `SSRNormalRoughHistory` (UTF-16 `0x14558da48`) -> `+0x180`; buffers via `[0x1472e71f8]` vt+0x30:
`SSRRayList` (ASCII `0x14558da38`, `((w+7)>>3)*((h+7)>>3)*8` B) -> `+0x188`, `SSRTileMetaData` (ASCII
`0x14558da28`, tiles*4 B) -> `+0x198`, `SSRTemporalVariance` (ASCII `0x14558daa8`, tiles*8 B) -> `+0x1a0`.
Then clears `0x48 &=~2` on all, calls context vt+0x18(`+0x178`, `0x14556e2a8`, 0,0,1) twice (for `+0x178`
and `+0x180`), and sets **`+0x1c5 = 1`** (`0x1425250d0`; makes the next pass upload
`cSSRTemporalVarianceEnabled = 0` once, then `1` from the following frame). Shader-side formats
(`ssr.fx:29-35`): `cIntersectionResultRW/cSpatiallyDenoisedRW/cTemporallyDenoisedRW/cBlurredRW` = `rgba16f`,
`cNormalRoughHistoryRW` = `rgba8`, `cRayLengthsRW` = `r16f`. Exact DXGI format fields of the descriptor are
UNKNOWN (not decoded).

### 12.3 Effect-ready resource lookup `0x1425232e0` (vtable +0x10)

Gates: `arg2 == 0` or `byte[arg2+0x154] == 0` -> return (`0x1425232e0..0x142523300`).
- **Branch B (PROVEN, runs on the `ssr.fx` effect):** `arg2 == [arg1+0x60]` (`0x142523673 48 3b 59 60`).
  `0x1425232e0` is the listener callback CEffectFile notifies when it becomes ready (`CEffectFile`
  listener vector `+0x110`, notify sites in `ANNO117-06-SHADERS.md` §12). It looks up in the effect's own
  name maps (search map `+0xc8/+0xd0` via `0x1424e9c40`, map `+0xf8/+0x100` via `0x1424e9d20`, fallback
  global table `[0x1472e72c8]+0x420` via `0x142564a30`) all 26 names `cRayCounterRW` .. `cSpatiallyDenoised`
  into `+0x78..+0x140`, and scans effect maps `+0xc8`, `+0x98`, `+0xb0` for `"cbSSR"` (`0x1425236ac..`
  `0x142523780`) into `+0x70`. `byte[+0x68] = 1` only when every one is non-null
  (`0x142523617..0x142523672`). Branch B gates the pass (`0x14252544b`, `0x14252545c/[+0x60]`,
  `0x142525462/[effect+0x155]` ready byte).
- **Branch A (probably dead/legacy):** `arg2 == [arg1+8]` (`0x14252330b 48 3b 51 08`), only if `+8`
  is non-zero; resolves `cNormalsBuffer`, `cMetallicGlossBuffer`, `cDepthBuffer`, `cSSRInput`,
  `cSSRHistory`, `cSSRTarget`, `cHiZBuffer`, `cTransparentDepth`, `cLastFrameColor` into `+0x18..+0x58`
  and sets `byte[+0x10]`. `+8` is 0 from the ctor (`0x1425840a2`) and no writer was found below the
  threshold; none of `cSSRInput/cSSRHistory/cSSRTarget` occurs in the shipped `.fx/.fxh` sources
  (searched all 119 `.fx`/154 `.fxh`). Writer/consumer UNKNOWN.
- **Old note corrected:** old `0x1425241b0` is at `+0xed0` inside this function (it resolves
  `cSpatiallyDenoised`), not a function and not the `+0x1c9` gate.

### 12.4 Per-frame update `0x1425827a0` (slot +0x78) and the gates

1. `f[manager+0x2d8] = 2*height / atan(tan(fov/2)*0.5)`-like scalar (helper `0x1451ddac0`, input
   `f[view+0xac]*0.5`; resolution height from device/renderer); not used by SSR code read here.
2. **SSR gate byte `+0x1c9` (PROVEN):**
   `0x1425829c9 0f b6 8e c6 01 00 00` (`t = b[ssr+0x1c6]`) `0f 94 c0` `88 86 c9 01 00 00`
   (`b[ssr+0x1c9] = (t == 0)`). Since `+0x1c6` is never set to 1 in readable code, `+0x1c9` starts as 1
   each frame. If `t != 0` the target size sync is skipped; else:
   resolution = when `settings+0x80 == 0` device vt+0xD0, else from renderer `+0x4e8`: 1 ->
   `q[renderer+0x78]+0x20`, 2 -> `q[renderer+0x80]+0x10`, 3 -> `q[renderer+0x88]+0x10`, 4 ->
   `renderer+0x3f4`; shift right by `b[ssr+0x1b0]` with floor 1; if `[ssr+0x160]` null or its
   `word[+0x90]`/`word[+0x92]` differ -> `0x1425244d0(ssr, w, h)` (`0x142582ace`).
   Then `0x142582ada..0x142582b03`: `if b[engine+0x3c0] == 0` (not main view) **and**
   `((q[engine+0x220] >> 40) & 1) == 0` (`0x142582ae1/0x142582ae8`, engine `[0x14746f0c8]`) ->
   `b[ssr+0x1c9] = 0`. So SSR runs only in the main view or when engine `+0x220` bit 40
   (`0x10000000000`, purpose UNKNOWN) is set.
3. RT reflections object (`manager+0x58`, only if settings `+0x1f3`): if `b[settings+0x1f3]`,
   `b[[0x1472e7270]+0x40]`, `b[engine+0x3c1]` -> `0x142522820(rtObj)` (job 121); flags `+0x120` bit 5
   path `0x142464e80`.

**Pass body `0x142525300` early gates (PROVEN).** Returns when `b[arg1+0x1c9] == 0`
(`0x142525308 80 b9 c9 01 00 00 00`, `0x142525312 je`); requires `b[+0x68] != 0`, `[+0x60] != 0`,
`b[[+0x60]+0x155] != 0` (effect ready) (`0x14252544b..0x14252546b`), plus non-null view/renderer sources
checked at `0x142525407..0x142525445` (main view G-buffer/depth/hi-Z/transparent depth/last-frame colour
from renderer fields `+0x598`, `+0x560`, `+0x948`, `+0xf48`/`+0x898`; `[engine+0xc8]` etc. are
renderer-internal handles, only their null tests are proven).

### 12.5 What the pass `0x142525300` does (PROVEN addresses, shipped `ssr.fx`)

**Bindings before the passes (resource names from the effect, targets from 12.2; `q[arg1+off].vt+0x10`
= set resource):**

- `+0xf0 cNormalsBuffer` <- `q[q[renderer+0x598]+8]`; `+0xf8 cMetallicGlossBuffer` <-
  `q[q[renderer+0x598]+0x18]` only when `settings+0x13c == 0` (deferred); forward (`+0x13c = 1`) binds
  null (shader then reads gloss from `cNormalsBuffer.a`, `ssr.fx:384-400`).
- `+0x100 cDepthBuffer` <- `q[renderer+0x560]+0x48`; `+0xd0 cHiZBuffer` <- `q[renderer+0x948]`;
  `+0x138 cVelocityBuffer` <- `q[q[renderer+0x598]+ (deferred?0x20:0x10)]`.
- `+0x108 cTransparentMask` <- `[manager+0x150]+8`; `+0x110 cTransparentDepth` <- `[manager+0x150]+0x48`
  (`0x1425253be..0x1425253d4`, `0x142525532..0x142525574`).
- `+0xd8 cLastFrameColor` <- `q[renderer+0xf48]` if `settings+0x80 != 0` else `q[renderer+0x898]`
  (deferred), or `q[renderer+0x560]+8` (forward).
- Effect targets: `+0xc8 cDispatchArgsRW` <- `+0x1a8`; `+0x78 cRayCounterRW` <- `+0x190`;
  `+0xe0 cRayList` and `+0x80 cRayListRW` <- `+0x188`; `+0x88 cTileMetaDataMaskRW` and
  `+0xe8 cTileMetaDataMask` <- `+0x198`; `+0x90 cTemporalVarianceMaskRW` <- `+0x1a0`;
  `+0x128 cReflectionHistory` and `+0xb0 cNormalRoughHistoryRW` <- `+0x180`;
  `+0x130 cNormalRoughHistory` <- `+0x180`; `+0x140 cRayLengths` and `+0xb8 cRayLengthsRW` <- `+0x170`;
  `+0x98 cIntersectionResultRW`, `+0xa8 cTemporallyDenoisedRW`, `+0x118 cIntersectionResult` <- `+0x160`;
  `+0xc0 cBlurredRW`, `+0xa0 cSpatiallyDenoisedRW`, `+0x120 cSpatiallyDenoised` <- `+0x168`.
  Every resource bind passes `r9b = 0xff` when `byte[resource+0x9a] == 4` else 0 (meaning UNKNOWN).

**`cbSSR` upload (24 B at `+0x148..+0x15f`, `0x142525912..0x142525982`, upload to `+0x70` at
`0x14252598c..0x142525a56`):**

| cbSSR offset | shader field | value copied from |
|---:|---|---|
| 0 | `cSSRRoughnessThreshold` (float) | `f[+0x1b8]` = `0.325` (`0x14252592c/0x142525932`) |
| 4 | `cSSRTemporalVarianceEnabled` (uint) | `(b[+0x1c4] != 0 && b[+0x1c5] == 0) ? 1 : 0` (`0x142525912..0x142525966`), then `b[+0x1c5] = 0` (`0x142525982`); `0x1425244d0` re-sets `+0x1c5 = 1` on target creation -> first frame 0, later frames 1 |
| 8 | `cSSRSamplesPerQuad` (uint) | `u[+0x1bc]` = 1 (`0x142525938/0x14252593e`) |
| 12 | `cSSRDepthThicknessScale` (float) | `f[+0x1c0]` = `5.0` (`0x142525920/0x142525926`) |
| 16 | `cSSREnableOnGBuffer` (uint) | `b[+0x1c7]` = 1 (`0x14252596c/0x142525973`) |
| 20 | `cSSRDownscale` (uint) | `u[+0x1b0]` = `[settings+0x200]` (`0x142525979/0x14252597c`) |

Upload path: `rbx = [ssr+0x70]` (cbSSR binding); `test byte [rbx+0x141], 1`; vt+0x48(ptr, 24),
vt+0x30(24) -> memcpy 16 B + 8 B to both mapped pointers, vt+0x38, vt+0x50 (`0x14252598c..0x142525a56`).
Then calls `0x14246fbc0` at `0x142525a69` for the current display/render resolution (device vt+0xD0, or
the upscaler/renderer target choice from `renderer+0x4e8`), computes `ssrW = max(1, w >> b[+0x1b0])`,
`ssrH = max(1, h >> b[+0x1b0])` (`0x142525a69..0x142525aa4`) and compares with `SSRTarget0`
`word[+0x90]`/`word[+0x92]`; mismatch -> return.

**The seven passes (technique index = 2nd argument of `0x1424e9790(effect, n)`, begin
`0x1424e9870(effect, 0, 255, 1, 0, 0)`, dispatch `[ctx+0xe0]`; `0x1424e9950`/`0x1424e9830` end):**

| n | technique in `ssr.fx` | dispatch | gates / notes (`0x142525300`) |
|---:|---|---|---|
| 0 | `SSRClassify` (`csClassifyTiles`, 8x8) | `((w+7)>>3, (h+7)>>3, 1)` | `0x142525ac9..0x142525b0a` |
| 1 | `SSRPrepareIndirect` (`csPrepareIndirect`, 1x1x1) | `(1,1,1)` | `0x142525b78..0x142525bb0`; before it binds `+0x160` (vt+0x1D0) and buffers `+0x190`, `+0x188`, `+0x198` (vt+0x1D8) |
| 2 | `SSRTrace` (`csTraceSSR`, 8x8) | indirect via `SSRDispatchArgs`: `vt+0x53(+0x1a8, 10, 0)` at `0x142525c02`, then `[ctx+0xe8](+0x1a8, 0)` at `0x142525c39` | `0x142525bde..0x142525c3f`; after: vt+0x1D0(`+0x170`), vt+0x1D0(`+0x160`) |
| 3 | `SSRSpatialResolve` (`csSpatialResolve`, 8x8) | `(ssrW+7)>>3, (ssrH+7)>>3, 1` | only if `b[+0x1b4] != 0` (`0x142525c75 80 bf b4 01 00 00 00`); before: binds `+0x118 cIntersectionResult` <- `+0x160`; after: vt+0x1D0(`+0x168`) |
| 4 | `SSRTemporalResolve` (`csTemporalResolve`, 8x8) | same | only if `b[+0x1b5] != 0` (`0x142525d2f`); before: binds `+0x120 cSpatiallyDenoised` <- `+0x168`; after: vt+0x1D0(`+0x160`), vt+0x1D8(`+0x1a0`) |
| — | CopyResource `SSRReflectionHistory (+0x178) <- SSRTarget0 (+0x160)` | `[ctx+0x178](dst, 0, 0, src, 0, 0, 1)` at `0x142525e09..0x142525e26` | unconditional; this is what consumers see as `cReflectMap` |
| 5 | `SSRPackNormalRoughness` (`csPackNormalRoughness`, 8x8) | same | unconditional (`0x142525e38..0x142525e79`); after: vt+0x1D0(`+0x168`) |
| 6 | `SSRBlur` (`csSSRBlur`, 8x8) | same | only if `b[+0x1b6] != 0` (`0x142525e89 80 bf b6 01 00 00 00`); **off** (ctor 0); binds `+0x128 cReflectionHistory` <- `+0x178` when on |

### 12.6 Shipped `ssr.fx` algorithm (PROVEN from source, constants from the shipped includes) **[Job 238 confirmed 2026-12-30: constants/steps/FFX_SSSR_HierarchicalRaymarch/ValidateHit/terrain fallback confirmed; clarified: `hiZMipOffsets` 16 entries but only 1..15 packed mips, `hiZMaxLevel` caps traversal, `ComputeWaterBias` defined not called, `SSR_Raymarch` dead; see Job 238]**

`ssr.fx` includes `amd_ffx_sssr.fxh`, `amd_ffx_denoiser_reflections_{classify_tiles,resolve_spatial,resolve_temporal,blur}.fxh`;
`#define SSR_DEPTH_SIGMA 0.1`, `SSR_ROUGH_SIGMA_MIN 0.01`, `SSR_ROUGH_SIGMA_MAX 0.05`, `FFX_SSSR_INVERTED_DEPTH_RANGE`.
The viewer reads 38 shader constants by name from these sources (`rust/files/src/mirror_rules.rs` `NUMBERS_117`):
`LIFT 0.05`, `STEPS 128`, `FIRST_LEVEL 1`, `LEVELS_LEFT 4`, `BRIGHTEST 5`, `ROUGH_FADE 0.1`, `MIRROR 0.01`,
blue-noise primes `8821/13487`, `BEHIND`, `OVERSHOOT 0.005`, `NEAREST_HIT 2`, `BORDER 0.05`, `BORDER_POWER 0.5`,
`THICKNESS_START 0.8`, smooth thresholds, `KEEPS 0.99`, `VARIES 0.001`, `SPREAD 2.2`, `NORMAL_SCALE 1.1`, etc.

1. **`SampleSSRData` (`:328-417`).** For a texel at SSR resolution (`cRenderBufferSize >> cSSRDownscale`):
   `gbufDepth = cDepthBuffer[texel << cSSRDownscale]`; `transparentDepth = cTransparentDepth[texel]`.
   If `transparentDepth > gbufDepth` (optional `SSR_NEIGHBOR_WATER_CHECK` 3x3 halo if compiled; source
   comment only): surface = transparent mask `float4(0.5+0.5*n, roughness)`, `normalWS = normalize(-1+2*alpha.rgb)`,
   `roughness = alpha.a`, `depth = transparentDepth`, returns false. Else G-buffer: normal from
   `cNormalsBuffer` (or alpha in forward), gloss from `cMetallicGlossBuffer.r` (deferred) or `cNormalsBuffer.a`
   (forward), `roughness = 1 - gloss` (debug override `GCF_OVERRIDE_GLOSSINESS`/`cOverrideGlossinessValue`). **[Job 187, confirmed 2026-12-29: `functions_lighting_base.fxh:227`; `deferred_shading.fx:203,259`; see "Job 187".]**
2. **`csClassifyTiles` (pass 0).** `isGBuffer && !cSSREnableOnGBuffer` forces roughness 1000 (only
   transparent mask) — with shipped `cSSREnableOnGBuffer = 1` both opaque G-buffer and transparent mask
   pixels qualify. `FFX_DNSR_Reflections_HasReflection(r) = r < cSSRRoughnessThreshold (0.325)`;
   `NeedsFullResTracing(r) = r <= 0.01`; `NeedsTemporalResolve` always true; `NeedsSpatialResolve` false
   only at `r <= 0.01`, else `blurFactor = LinearStep(0.01, 0.2, r)`. Base rays: `cSSRSamplesPerQuad = 1`
   keeps only texels with `((x&1)|(y&1))==0` (1 ray per 2x2 quad; mirror surfaces keep every pixel).
   Temporal variance guidance (`cSSRTemporalVarianceEnabled`, on after target creation): a texel that
   changed much in the last frame (mask `cTemporalVarianceMaskRW`, 2 words per 8x8 tile) shoots its own
   ray too. Compacted into `cRayListRW` (15-bit x, 14-bit y, copy-H/V/diag bits), `cRayCounterRW[0]` =
   count, per-tile `needs_denoiser` flag into `cTileMetaDataMaskRW`. Clears `cIntersectionResultRW[texel] = 0`.
3. **`csPrepareIndirect` (pass 1).** `cDispatchArgsRW = ((count+63)/64, 1, 1)`; resets counter word 0 to
   0 and stores total count at word 4 (read by `csTraceSSR`).
4. **`csTraceSSR` (pass 2).** Per ray: unpacks coords; loads surface; `uv = (coords+0.5)/ssrSize`;
   view ray from `cCameraBuffer[CAMERA_JITTERED]`; `SampleReflectionVector`: GGX VNDF importance sample
   (`Sample_GGX_VNDF_Hemisphere`, roughness, blue noise `cBlueNoiseTexRG` at `(texel + ++seed*frameCounter*primes) % 64`),
   perfect mirror if `#ifdef PERFECT_REFLECTIONS`; projects reflection direction to screen and lifts origin
   by `0.05 * dir`; `FFX_SSSR_HierarchicalRaymarch` against `cHiZBuffer` (mip offsets built for 16 levels,
   `most_detailed_mip = 1`, `hiZMaxLevel = max(max(log2(w),log2(h))-4, 1)`, max 128 steps, min occupancy 4,
   inverted depth range, cell-boundary march, screen-size border/bounds -> invalid); `FFX_SSSR_ValidateHit`:
   reject outside screen, reject `manhattan_dist < 2/screen_size` (scaled by `2^cSSRDownscale`), reject
   background (`surface_z == 0` under inverted depth), border fade `smoothstep(0,0.05*aspect,...)`^0.5,
   thickness `cSSRDepthThicknessScale` (5.0): `confidence = (1 - smoothstep(0.8*thick, thick, distance))^2`.
   Colour fetch on hit: `prevHit = WorldSpaceToScreenSpacePrevious(world_hit)` using
   `cCameraBuffer[CAMERA_MAIN].MtxViewPrev/MtxProjPrev`; `cLastFrameColor[prevHit.xy * ssrSize << downscale]`
   (MSAA: texel fetch; else bilinear `cLinearClampSampler`); radiance clamped to length 5, NaN -> 0.
   If `confidence < 1 && !isGbuf` -> **terrain fallback** `RaymarchTerrain(terrainColor, rayStartWS,
   rayDirWS, coords)` from `functions_terrain.fxh`; hit colour lerps into radiance and confidence = 1.
   `confidence *= LinearStep(cSSRRoughnessThreshold, cSSRRoughnessThreshold-0.1, roughness)`.
   Writes `cRayLengthsRW[coords] = world_ray_length` (float, metres), `cIntersectionResultRW[coords] =
   float4(radiance, confidence)` and copies to the 3 quad partners marked in the packed ray coords.
5. **`csSpatialResolve` (pass 3).** If tile needs denoiser: loads 16x16 group-shared radiance/normal/depth
   (4x MSAA-style neighbourhood), if `roughness > 0.01` blurs with `blurFactor = LinearStep(0.01,0.2,r)`
   over the AMD `reuse_offsets` list using normal weight `pow(clamp(1.1*dot(n_p,n_q),0,1), sigma)`,
   depth gauss `SSR_DEPTH_SIGMA = 0.1`, roughness weight `1 - smoothstep(0.01,0.05,|Δr|)`, else copies;
   writes `cSpatiallyDenoisedRW` (SSRTarget1).
6. **`csTemporalResolve` (pass 4).** Loads spatially denoised; neighbourhood std-dev `* 2.2` as clipping box;
   reprojects surface with `LoadHistoryUV` (`cVelocityBuffer` when `velocity.x<=2 && velocity.y<=2 && isGbuf`,
   else manual camera reprojection `ReprojectCamera(CAMERA_MAIN, ps)`); reprojects hit point with
   `GetHitPositionReprojection(uv, ray_length)`; uses hit reprojection when `roughness <= 0.25`, else
   surface reprojection; samples `cReflectionHistory` with normal/roughness/colour-clip weights and
   `temporalStability = 0.99`, `temporalVarianceThreshold = 0.001`, mixes `lerp(radiance, reprojection,
   weight)`, writes `cTemporallyDenoisedRW` (SSRTarget0, NaN skipped), writes temporal variance mask
   (`cTemporalVarianceMaskRW`) when relative luminance change > 0.001.
   Then `SSRTarget0` is copied to `SSRReflectionHistory` (12.5).
7. **`csPackNormalRoughness` (pass 5).** Writes `cNormalRoughHistoryRW = float4(0.5+0.5*normal, roughness)`
   (rgba8) for the next frame's temporal normal/roughness history.
8. **`csSSRBlur` (pass 6, off in shipped exe).** AMD blur over `cReflectionHistory` -> `cBlurredRW`;
   `ssrObj+0x1b6` stays 0 so it never runs.

Notes from source: `ComputeWaterBias()` (`10*exp(-5*|CamDirection.y|)`, `:298`) and `FFX_SSSR_LoadDepth`
mip-offset helpers exist; `FFX_SSSR_Raymarch`/`SSR_*` cell helpers are dead alternatives to
`FFX_SSSR_HierarchicalRaymarch` (commented call in `csTraceSSR`). The comment in `psModelWaterSSR`/`psSSRLake`
says roughness is "later remapped from [0,0.5)->[0,1)", but no such remap exists in the shipped `ssr.fx`
`SampleSSRData` (it assigns `roughness = transparent.a`); where/whether it is done is UNKNOWN.

### 12.7 How SSR reaches pixels: `ENABLE_SSR`, G-buffer/roughness, opt-outs, consumers

- **`ENABLE_SSR` is a global shader define, not a material option (PROVEN).** `MT_LIGHT` slot `+0xa8`
  `0x142583590` (called on settings change) at `0x14258393f` calls `0x1425daf20` with name
  `"ENABLE_SSR"` (`0x14559c758`, len 10) added when `byte[settings+0x1fc] != 0` else removed. The same
  function adds/removes `ENABLE_LOCAL_SHADOWS` (`+0x141`, name `0x14559c740`), `SHADOW_VOLUME_DAMAGE`
  (`+0x144`), `DISABLE_GLOBAL_ILLUMINATION_PROBES` (`+0x1ed == 0`), `DISABLE_LSAO_SAMPLING` (`+0x1ec == 0`),
  `DISABLE_LSSO_SAMPLING` (`+0x1ee == 0`), `ENABLE_RAYTRACED_REFLECTIONS` (`+0x1f3`, `0x1425839f8` call),
  `ENABLE_RTAO` (`+0x1f4`), `ENABLE_RTGI` (`+0x1f5`), `ENABLE_AREA_LIGHT` (`+0x148`). Settings
  `+0x1fc` is 1 only at `Lighting` levels 2 and 3 (`ANNO117-ENGINE-SETTINGS.md`; its writers are
  Protected, not re-inspected). No `.fxm` blueprint declares an SSR option (23 `.fxm`, 311 declarations,
  37 options, `ANNO117-RENDER-CORE.md` §10.2), and `ENABLE_SSR` appears in shipped shader source only in
  `functions_lighting_base.fxh`, `model_water.fx`, `water_inland_water.fx` (plus `ssr.fx`'s own cbuffer).
- **So which surfaces reflect the scene:** every opaque G-buffer pixel with `roughness = 1 - gloss <
  0.325` (or whatever `cMetallicGlossBuffer` / forward normal alpha holds) that is not flagged
  `BRDF_FLAG_DISABLE_REFLECTIONS`; polished marble is an ordinary opaque model material with low
  roughness and therefore gets SSR in the engine (the "only sky" symptom is viewer-side, 12.9). Plus water
  / transparent-mask pixels with mask roughness < 0.325 when the mask/depth marks them
  (`SampleSSRData`, `SampleSpecular` depth test). Flags that opt out in shipped source:
  `model_glass.fx:167` (glass), `cloth.fx:629/635/1015`, `debug.fx:369`, `ghost.fx` (5 sites),
  `functions_pbr.fxh:44/50` (`SetModelPbrBrdfFlags`: `SHADER_COMPLEXITY_SIMPLE` = ocean reflection,
  `SHADER_COMPLEXITY_TRANSPARENT` = transparent objects; called by model_hair/model_icon/model_ocean_decal/
  model_vat2/vat3 etc.), `water_inland_water.fx:1504` (lava rock parts), `deferred_shading.fx:242`
  (`GBUFFER_MATERIAL_ID_DAMAGE`). `model_vat2/vat3` undef only `ENABLE_RAYTRACED_REFLECTIONS`, not
  `ENABLE_SSR`.
- **Consumers (shipped source):**
  - `functions_lighting_base.fxh:627-641` `SampleReflectionMap`: under `ENABLE_SSR`:
    `size = GetTextureSize(cReflectMap) << cReflectionDownscale; return SAMPLETEXTURE2D_LOD(cReflectMap,
    cLinearClampSampler, float2(pixelPos+0.5)/size, 0)`. Under `ENABLE_RAYTRACED_REFLECTIONS`:
    `TEXELFETCH2D(cReflectMap, pixelPos, 0)`.
  - `functions_lighting_base.fxh:647-696` `SampleSpecular` (called from `PbrLighting` at `:597`):
    `envMap = GetAmbientLightSpecular(reflDir, maxLod*roughness)` (times `specOcclusion` unless RT
    reflections); if `IsGlobalFlagSet(GCF_BACKBUFFER_PASS) && !(brdfInput.Flags &
    BRDF_FLAG_DISABLE_REFLECTIONS)`: `viewZ`, `depth = ViewZToDepthInf(cCameraBuffer[CAMERA_MAIN].ProjDesc.x,
    viewZ)`, `transparentDepth = TEXELFETCH2D(cReflectTransparentDepth, pixelPos >> cReflectionDownscale,
    0).r`; if `depth >= transparentDepth` -> `reflSample = SampleReflectionMap(pixelPos)` (RT unpack under
    RT define), `reflSample.a *= (1 - cReflectionsFadeout)`, else `reflSample.a = 0`; returns
    `lerp(envMap, reflSample.rgb, reflSample.a)`.
  - `model_water.fx:375-397` and `water_inland_water.fx:1141-1166` `SampleReflection`: under
    `ENABLE_SSR || ENABLE_RAYTRACED_REFLECTIONS`, if `GCF_BACKBUFFER_PASS`:
    `reflSample = SampleReflectionMap(pixelPos)`, `reflSample.a *= (1 - cReflectionsFadeout)`; return
    `lerp(envMap, reflSample.rgb, reflSample.a)`. (No transparent-depth test here; the water pixel
    itself is the reflector.)

### 12.8 Frame constants, global texture bindings, and the ray-tracing switch

- **Global textures `0x142582f10` (slot +0x50, PROVEN):** starts by clearing `+0x170 cRTDiffuseTex`,
  `+0x178 cRTViewZ`, `+0x168 cReflectTransparentDepth`, `+0x160 cReflectMap` to null (`0x142582f35..0x142582f92`).
  Only when `b[engine+0x3c0]` (main view):
  - RT AO/GI object `+0x50`: `cRTDiffuseTex (+0x170)` <- `rtObj[(flags&1)? +0x20]`, `cRTViewZ (+0x178)`
    <- `rtObj+0x30`;
  - SSR object `+0x48` and `b[ssr+0x1c9] != 0` (`0x14258302f..0x14258309a`): `cReflectTransparentDepth
    (+0x168)` <- `[manager+0x150]+0x48`; **`cReflectMap (+0x160)` <- `q[ssr+0x178]` (SSRReflectionHistory)**;
  - RT reflections object `+0x58`: `cReflectTransparentDepth (+0x168)` <- `[manager+0x150]+0x48`;
    `cReflectMap (+0x160)` <- `rtObj + ((flags & 0x20) == 0 ? 8 : 0x10)` (`0x1425830d5..0x142583118`).
  So `cReflectMap`/`cReflectTransparentDepth` are shared between SSR and RT reflections and
  `0x142582f10` picks the source; when SSR is active it is SSRReflectionHistory.
- **TransparentMaskDummy `manager+0x150` (`0x1425840d0`, PROVEN):** runs at end of `0x142583d30`. Releases
  old; if `settings+0x7c == 4` (path trace) **or** `+0x1f3` **or** `+0x1fc`: scale
  `v1 = 1/(1 << b[ssr+0x1b0])` when `+0x1fc != 0`, else 1 (`0x142584165..0x14258418d`); descriptor
  with two channels (+8, +0x10) and +0x48; if `settings+0x1fc != 0` or `settings+0x13e != 0` it is named
  `"TransparentMaskDummy"` (`0x14559c100`, 20 chars) else default; creates via `0x1426053f0([0x1472e7300],
  desc, desc, 0xb)` (`0x142584476`), stores at `[manager+0x150]` (`0x14258447c`), clears `0x48 &=~2` on
  its channels. The SSR pass binds its `+8` as `cTransparentMask` and `+0x48` as `cTransparentDepth`
  (`0x142525532..0x142525574`). INFERRED: this is the target of `RTT_REFLECTION_MASK` pass `0x11`
  (also used by RT reflections and path tracing; RTT id `0xb` meaning UNKNOWN).
- **`cbPerFrame` writer `0x142564bd0` (PROVEN, block base `rdi = rcx+0x80`; `cbPerFrame` layout in
  `constants.fxh:61-280`):**
  - `cReflectionDownscale` (cb+0x11c) = SSR object ? `u[ssr+0x1b0]` : 0 (`0x1425653e9: 74 08 8b 80 b0 01
    00 00 eb 03 41 8b c6`, store `0x1425653fd 89 87 1c 01 00 00`); set whenever SSR object exists, also
    when `+0x1c9` is off.
  - `cReflectionsFadeout` (cb+0x164) = manager `+0x58` (RT reflections object) ? `f[rtObj+0x124]` : 0
    (`0x142584ea0`, call `0x1425664dd`, store `0x1425664e2 c5 fa 11 87 64 01 00 00`). **0 under pure SSR.**
  - `cGlobalFlags` (cb+0xa4 = wrapper+0x124): `GCF_BACKBUFFER_PASS` bit 6 (`0x40`) set iff
    `b[engine+0x3c0]` main view (`0x1425652c4..0x1425652ce`, `83 c8 40` / `83 e0 bf`); `GCF_SSR` bit 0 set
    iff main block active and `ssrObj != 0` and `b[ssr+0x1c9] != 0` (`0x142565903..0x142565966`, `83 e0 fe`).
    `GCF_SSR` is read by no shipped shader text found (`GCF_BACKBUFFER_PASS` is the one `SampleSpecular` /
    `model_water` check).
- **Ray-traced reflections alternative (PROVEN):** `settings+0x1f3` `ENABLE_RAYTRACED_REFLECTIONS` creates
  the separate `manager+0x58` object (12.1) and its own `RTReflRaw` targets (`0x142522820`: names
  `RTReflRaw` `0x14558ccf0`, ping-pong at `+8/+0x10`, `+0x28`, `+0x30`; job 121); `+0x1fc` `ENABLE_SSR`
  creates `manager+0x48`. They share `cReflectMap`, `cReflectTransparentDepth`, `cReflectionDownscale`,
  `cReflectionsFadeout`, `SampleReflectionMap`/`SampleReflection` and the `TransparentMaskDummy` target,
  and are mutually exclusive in the shipped presets: `Raytracing = 3` sets `+0x1f3 = 1` and the lighting
  writer clears `+0x1fc` (`ANNO117-ENGINE-SETTINGS.md`, writers Protected, not re-inspected here);
  `Raytracing = 0..2,4` leave `+0x1f3 = 0` (`0x1422aa410` writes `+0x1f0 = 0x00010101` for level 4,
  `w[+0x1f4] = 0`, `+0x1f8 = RTGI_QUALITY 0`, `+0x1f3 = 0`). In shaders `ENABLE_SSR` and
  `ENABLE_RAYTRACED_REFLECTIONS` are exclusive `#if/#elif` branches of `SampleReflectionMap`; under RT
  reflections `SampleSpecular` unpacks `REBLUR_BackEnd_UnpackRadianceAndNormHitDist` and forces alpha 1.
  `0x1425840d0` (mask target) exists for `+0x1f3` too, and `0x142582f10` binds the RT object's texture to
  `cReflectMap`. The RT objects' own pass/algorithm is job 121 (not decoded here).

### 12.9 Viewer status and gaps (read-only check of current Rust/Python viewer)

**What is already there (2026-12-27):**
- `rust/files/src/mirror_rules.rs`: reads 117 constants from shipped `ssr.fx` + `amd_ffx_sssr.fxh` +
  `amd_ffx_denoiser_reflections_*.fxh` (38 names, `NUMBERS_117`), reads the SSR object's ctor constants
  from exe bytes `0x14258405B` (`MADE_117`: 0.325, 1, 5.0, the four switch bytes; `rays = 1`, `varies`,
  `walls = byte +0x1c7`), the light's `cSSRDownscale` (`+0x200`) via `HIGHEST_117`/`LOWER_117`/`OFF_117`
  statically (addresses in the Protected region, not re-inspected here), and `cBlueNoiseTexRG` path
  (`0x142563ABF`) + `resolve_spatial` reuse table. `mirror_rules::is_on` = `Lighting >= 2` (or the OFF
  byte != 0).
- `rust/render/src/mirror.rs` + `shaders/mirror_117_depth.glsl`, `mirror_117_nearest.frag`,
  `mirror_117_pyramid.frag`, `mirror_117_walls.frag`, `mirror_117.frag`, `mirror_117_place.frag`,
  `mirror_117_time.frag`: visually translates `SampleSSRData`/HI-Z/trace/ValidateHit/GGX VNDF/spatial
  resolve/temporal resolve; `csSSRBlur` omitted (matches `+0x1b6 = 0`). Water is drawn into `u_water_mask`
  (`scene.frag:2129-2137`, `mirror_117_walls.frag` equivalent for walls) and the mirror result is sampled
  by water (`u_water_mirror`) and by opaque model surfaces (`u_wall_mirror`/`u_has_wall_mirror`,
  `scene.frag:2329-2333`, gated by `material.corner.takes`, `u_kind == 0`, `u_plan.x < 0.5`).
- **Walls mirror exists in code:** `shown.rs:472-477` builds `renderer.walls_mirror` when
  `rules.size.walls` (from `b[+0x1c7]`); `renderer.corner` feeds `CornerShade::drawn()` (`[normals,
  roughness, depth]` of the 117 corner/normal pass) to `Mirror::walls` (`renderer.rs:1417-1423`); `scene.frag`
  applies it in the `SampleSpecular` block (`mirrored = mix(spec_cube*so, own.rgb, own.a)`). So the job
  line's "polished marble still mirrors only the sky" predates or understates this path; remaining
  differences are below.

**Gaps / differences against the engine path:**
1. **One engine pass vs two viewer paths.** Engine runs one `ssr.fx` pass over the view's G-buffer
   (deferred/forward normals+gloss+depth) plus `cTransparentMask`/`cTransparentDepth` mask, for all
   reflective surfaces; viewer splits into water mask + walls mirror fed by `CornerShade`. Any opaque
   surface not drawn into `CornerShade` (or with `corner.takes == false`, plan/build state, non-perspective
   corner views) gets no SSR even if low roughness.
2. **No transparent mask/depth target** (`cTransparentMask`, `cTransparentDepth`, TransparentMaskDummy /
   pass 0x11 `ScreenSpaceReflect*`); transparent reflective models and the engine's mask surfaces are not
   SSR reflectors/casters; viewer water mask alpha also differs (engine mask writers store `0.5*roughness`
   in `psModelWaterSSR`/`psSSRLake`/`psSSRRiver`; viewer `scene.frag:2136` stores `1.0 - water_gloss`;
   engine `SampleSSRData` uses `transparent.a` directly, so effective roughness limit differs by 2x unless
   the missing "remap" exists elsewhere — UNKNOWN).
   **Settled in the shipped text (renderer chat, 2026-12-27, PROVEN):** `ssr.fx` has no remap (`:370` `roughness = transparent.a`); only
   `raytrace_reflections.fx:436/445/646` and `pathtrace.fx` double it. So the screen-space mirror of water works with half its roughness, a
   flaw of the game that stays as shipped. The viewer follows it since v0.0.11 (`SAYS_ROUGH`, `mirror_rules.rs`), seen on `construction_concrete`.
3. **No terrain raymarch fallback** (`RaymarchTerrain` in `csTraceSSR`, `ssr.fx:877-895`): rays that miss
   G-buffer/transparent surfaces while `!isGbuf` fall back to terrain height march in the engine; viewer
   lets them contribute nothing (sky/env map only). `mirror.rs` header acknowledges this.
4. **No velocity buffer in reprojection.** Engine temporal pass uses `cVelocityBuffer` when valid
   (`<=2` and G-buffer pixel), else camera reprojection; viewer reprojects with previous camera
   matrices/plane only (`mirror_117_time.frag`), so reflections on/behind moving objects differ ("does
   not know the way of moving things").
   Read again (renderer chat, 2026-12-27): `validVelocity` needs `isGbuf` (`ssr.fx:1101`), so only a moving solid surface that mirrors
   is concerned; the mirror of water uses the camera only, in the game too. And only above a roughness of 0.25 (`resolve_temporal` line 230):
   a smoother one follows what it mirrors. Written so in `mirror_117_time.frag` (`u_went`); in use, confirmed 2026-12-29 in our code (`mirror.rs`).
5. **No `cNormalRoughHistory` pass / package layout.** Engine runs `csPackNormalRoughness` every frame
   and ping-pongs `SSRTarget0 -> SSRReflectionHistory`; viewer keeps its own before-mask/before-result
   targets (`mirror.rs` `mask_before`/`before`) with equivalent roles.
6. **Constant plumbing.** Engine passes `cReflectionDownscale` (cbPerFrame+0x11c) and the
   `GCF_BACKBUFFER_PASS`/`GCF_SSR` flags and samples the map at `size = GetTextureSize(cReflectMap) <<
   cReflectionDownscale`; viewer samples by full-res target size and runs whenever `mirror_rules::is_on`
   (no `engine+0x3c0` / `engine+0x220` bit 40 / `+0x1c9` / effect-ready gates).
7. **Engine-only switches/flags not modelled:** `b[+0x1c8]` format variant, `+0x1c6`, `b[+0x1c9]`,
   `TransparentMaskDummy` RTT id `0xb`, `GCF_OVERRIDE_GLOSSINESS` debug override, indirect dispatch via
   `SSRDispatchArgs` (viewer dispatches directly; same result).
8. `cReflectionsFadeout` is 0 in pure SSR in the engine anyway (12.8), so not a visual gap unless RT
   reflections (job 121) are implemented.

### 12.10 Residual UNKNOWNs (incl. Protected targets not inspected)

- **Protected (`>= 0x1478ed000`, NOT inspected; recorded UNKNOWN):** `0x14ae3b910` (MT_LIGHT ctor target
  called by `0x142581110`), `0x14ae3e4d0` (settings-changed hook target of stub `0x1425845a0`),
  `0x14ac599c0` (pass 0x11 "Inland Water Reflection mask" target), `0x14a9584a0` (inner ctor of the
  0x40-byte define record pushed by `0x14243c250`), `0x14a1e7bf0` / `0x14a079c20` (Lighting/Raytracing
  settings writers: `+0x1fc`, `+0x200`, `+0x1f3`, clear of `+0x1fc`; values here are cited from
  `ANNO117-ENGINE-SETTINGS.md` / `mirror_rules.rs`, not re-read), plus any protected effect-compiler /
  pipeline creation reached from `0x1425deb40`/`0x1424e9790`.
- Writer of `ssrObj+0x08` (branch A effect pointer) not found; branch A names `cSSRInput/cSSRHistory/
  cSSRTarget` absent from shipped `.fx/.fxh` -> branch A dead/legacy INFERRED; consumer of `+0x10/+0x18..
  +0x58` UNKNOWN.
- Meaning of `byte[effect+0x154]`, engine `+0x220` bit 40 (`0x10000000000`), target id `0xb` of
  `0x1426053f0`, `byte[ssr+0x1c6]` (freeze switch, never set), `+0x1c8` flag-bit-3 clear, resource
  `+0x9a == 4` channel check, context vtable slots `+0x1D0/+0x1D8/+0x53/+0x1A8` and cbuffer upload slots
  `+0x48/+0x30/+0x38/+0x50` (D3D12 semantics), and exact DXGI formats of `SSRTarget0/1/RayLengths/
  ReflectionHistory/NormalRoughHistory`.
- Whether `SSR_NEIGHBOR_WATER_CHECK` is compiled in the shipped precompiled `ssr.fx` variant (defines
  vector passed at `0x14252314f` is null `r9d=0`, but `0x1425230d2` builds the entry; `.fxo` not read).
- Where/if the transparent-mask roughness remap `[0,0.5)->[0,1)` is applied (comment in
  `model_water.fx:775` / `water_inland_water.fx`; not in shipped `ssr.fx` `SampleSSRData`).
- Whether `manager+0x150` TransparentMaskDummy is exactly the `RTT_REFLECTION_MASK` render target
  (INFERRED from role and bindings; pass 0x11 target resolution not traced).
- Transparent roughness/operations of RT reflections object (`manager+0x58`, `0x142522820`, jobs 121) and
  path-tracing reuse (`settings+0x7c == 4`) were not decoded here.

## 13. Hand-over of a finished picture to the screen (v-sync, job 58, 2026-12-27, installed exe)

Anno 117 only; every address checked with `tools\dev\anno_research.exe 117`. Protected code >= `0x1478ed000` was
not read (named UNKNOWN below).

- **(a) Present call and its two numbers (PROVEN).** The frame function `0x1422b9220` calls device
  `[0x1472e7210]` (`CDevice3D12`, vtable `0x145571c50`) slot 19 (`+0x98`) at `0x1422b9772`
  (`ff 90 98 00 00 00`) → `0x14236ab00`. Inside it the swap-chain Present is `0x14236abad`: `ff 50 40`
  (= IDXGISwapChain slot 8 `Present`) after `0x14236ab9f..ab3` loads `[dev+0x1b8]`, `[wrap+0x38]` =
  `m_SwapChain` (IDXGISwapChain3), `r8d=[wrap+0x44]` Flags, `edx=[wrap+0x40]` SyncInterval. So the call is
  **`Present(SyncInterval=[wrap+0x40], Flags=[wrap+0x44])`**.
  - **SyncInterval source:** `0x1423693a9` loads `[0x1472e71b0]` (`CEngineSettings*`), `0x1423693b0`
    `41 8b 40 70 mov eax,[rax+70h]`, `0x1423693b4` stores it to the swap-chain desc `+0x18`; then
    `0x144995906 8b 43 18; 89 47 40` copies desc+0x18 into `[wrap+0x40]`. So SyncInterval is
    `i[CEngineSettings+0x70]` (0 or 1).
  - **Flags source:** only 0 or `0x200` (`DXGI_PRESENT_ALLOW_TEARING`): `0x14499592c c7 47 44 00 02 00 00`
    when `desc+0x18 == 0` (SyncInterval 0) && `desc+0x1c == 1` (windowed = `(i[[0x14746f2c0]+0x40] & 0x10001)
    != 0x10001`, `0x1423693bb..3d7`) && tearing supported (`0x14499a550` → `0x1548872f0`); else
    `0x144995935 c7 47 44 00 00 00 00`. Frame generation / Reflex only by name: before Present,
    `0x14236ab92` calls IAT `[0x14534c6a0]` → thunk `0x146ba2608` `xefgSwapChainSetPresentId` when
    `b[dev+0x2c8]!=0 && b[[0x1472e72f0]+0x80]+0x65!=0`, args `(q[[0x1472e72f0]+0x80]+8,
    i[[0x14746f0c8]+0x338])`; it does not change sync/flags. Streamline `0x1423a7f90` only loads
    `slReflexGetState/SetOptions/Sleep` by name (`0x1423a8b6f`).
  - **Where options feed it:** `CEngineSettings+0x70` is written in `0x14a1e3be0` at `0x14a1e3d91`
    `i[t1+0x70]=i[arg2+0x30]` (`0x74`-byte render record), only called by `0x1422baed0`. Option source:
    DisplaySettings asset 40558 — `0x142e2b240` reads byte `[0x1472e6638]+0x158 == 1` (`0x1422be38`), click
    calls setter `0x142e1feb0` (stores byte +0x158 at `0x142e1ff03`); `engine.ini` `"Window":{"VSync":1}` is
    read by plain parser `0x143212c80` (`0x143213400`, reader `0x14225e210` at `0x14321340a`, `r8=rsi+0x150`
    with rsi=settings+8 ⇒ `[0x1472e6638]+0x158`); the file open `0x14ecd0ec0` at `0x143211a8d` is protected —
    stopped. `0x142bec400` is a string lookup ("VSync" at `0x142becfd2`), `0x144429f50` builds the option
    descriptor. **UNKNOWN:** the plain link from `[0x1472e6638]+0x158` to the render-record `+0x30` (likely
    protected).
- **(b) Swap-chain description.** **Creation and ResizeBuffers are protected:** `0x15484fd00` (CreateSwapChain
  lead) and `0x154858490` (ResizeBuffers lead) are >= `0x1478ed000`, not read. Plain thunks: `0x144995260`
  `e9 9b aa eb 0f` → jmp `0x15484fd00`; `0x144995950` `e9 3b 2b ec 0f` → jmp `0x154858490`. Plain caller
  `0x1423690c0` builds the desc at `dev+0x188` and picks 4 wrapper classes by mode index `i[dev+0x1c0]` 0..3
  (vtable `0x145871f98`; `0x14240f8f0` vt `0x1455866f8`; `0x14240fed0` + `0x6ba2624/64e` vt `0x1455866e8`;
  extended desc with literals `0x30005/96/4/1/flags (tearing<<11)|2` at `0x1423695fc..611`, helper
  `[0x14534c538]` at `0x14236968b`, vt `0x145586708`), then calls `0x144995260`. Values passed: Format
  `i[0x146bdb510 + b[dev+0xfc]*4]` (`0x142369274..283`; 34-dword table), +4 colour space (SetColorSpace1,
  INFERRED), +8 **BufferCount = 2** (`0x14236937d 41 c7 85 90 01 00 00 02 00 00 00`), +0xc/+0x10
  Width/Height `dev+0xc/+0x10`, +0x14 refresh (60 if 0 at `0x1423693e2`), +0x18 SyncInterval =
  `settings+0x70`, +0x1c windowed bool, +0x20 8 bytes `dev+0x1a8`, +0x28 ptr to copy of
  `q[[0x14746f2c0]+8]`. Resize plain helper `0x1449956b0`: ResizeBuffers flags `(tearing<<11)|2`
  (`0x1449956df..6e8`), call at `0x1449958c8`; `0x144995950` at `0x1449958eb`. **SwapEffect, Scaling,
  SampleDesc: not named in plain code (protected `0x15484fd00` consumes arg5) → UNKNOWN.** Window /
  borderless / full screen differ by mode index 0..3 and the windowed bool; FullscreenType is
  `[0x1472e6638]+0x154` (menu items 0/1/2 at `0x142e2b648/69f/6f9`).
- **(c) Between drawing end and Present: no sleep, wait or fps limit in plain code.** In `0x1422b9220`, from
  `POST_RENDER` `0x1422b956f` / `RESET` `0x1422b95d5` to `PRESENT`: only pass/MT hooks, `0x1422b9757`
  writes `[dev+0xf8]` from `engine+0x218 & 0x80000` and `b[[0x14746f5f8]+0x3a4]`, marker `vt15(dev,5)`, then
  Present. In `0x14236ab00` before Present: `0x14240c490(settings+0x68)` at `0x14236ab22`,
  `[dev+0x290]=(v-1)&1`, mode check `[dev+0x29c]`, optional `xefgSwapChainSetPresentId`; no sleep/wait.
  `MaxFPS`/`EnableMaxFps` (`[0x1472e6638]+0x168/+0x164`) are read in `0x14046e1d0` at `0x14046e4d9..4f7` into
  `i[arg1+0x44]` and enforced by the device limiter `0x142369af0` called from the loop pass `0x140469b00` at
  `0x14046a766` (not in the EndFrame → Present path itself: see **§14 (d)**, Job 59).
- **(d) Calls after Present.** In `0x14236ab00`: log callback `[0x1472f2ce0]` at `0x14236abc9` with return
  code; classification `0x14236abcc..be0` (`ret-0x87A0001 <= 1` → mode 0 else 2); if `b[dev+0x2c4]!=0` or
  mode 2 → `or dword [dev+0x298],1` (`0x14236ac0c 83 8b 98 02 00 00 01`) + tail-jmp `vt21`
  (`[rax+0xa8]`, "Present failed"). After Present in the frame function: `vt15(dev,6)` at `0x1422b9787`,
  `i[engine+0x338]++`, `b[engine+0x3c0]=0`, call `0x1422b8330` at `0x1422b979a` (stores
  `b[engine+0x3a5] = ([0x1472e71b0]+0x70) != 0` at `0x1422b859f..a6`), then `0x1422aaad0`.

## 14. Job 59 (2026-12-27): the time of a frame and the FPS limit (Anno 117, PROVEN in installed exe)

All addresses below are `< 0x1478ed000`; protected items are marked UNKNOWN and were not read.

- **(a) Where the loop takes the time; where the step lands.**
  - Timer handle: `0x142243b60` returns TLS timer `0x1474b3b10`. `b[timer+8]==0` → tick-count ms via IAT
    `[0x14534beb8]` (thunk `0x6b9d374`), else QPC via IAT `[0x14534beb0]` (thunk `0x6b9d384`). `0x142243b10`
    = `raw * 1000000 / q[timer+0x10]` µs; `0x1422bef30` = `raw / q[timer+0x18]` ms. Timer init `0x14a122010`
    is protected (>= `0x1478ed000`) → **UNKNOWN** how `+8/+0x10/+0x18` are filled.
  - Frame tick `0x1422bef30`, called by window job `0x14046e1d0` at `0x14046e38f`: `0x1422bef6f call
    0x142243b60`; `0x1422bef7d ff 15 35 cf 08 03` (`[0x14534beb8]`); `0x1422bef8d ff 15 1d cf 08 03`
    (`[0x14534beb0]`); `48 f7 77 18` div `[timer+0x18]`. Lands in engine `ctx = [0x14746f0c8]`
    (`CRenderEngine`, 0x3c8 B): `i[ctx+0x324] = dt ms` (0 on first), `i[ctx+0x320] = last ms`
    (`0x1422befe3..`), `f[ctx+0x32c] = float(dt)/1000` (s step; `0x1422befe3..0x1422bf03a`),
    `f[ctx+0x330] = float(now)/1000`, `f[ctx+0x328] += dt/1000` (wrapped mod 3600).
  - Game loop pass `0x140469b00` uses clock `[0x1472e6600]` (`0x140469b40 4c 8b 35 b9 ca e7 06`): raw
    seconds = `d[+0x10] - d[+8]` if `b[+0x18] != 0`, else `0x140454280(clock+8)` (QPC at `0x14045428e
    ff 15 1c 7c ef 04` → `[0x14534beb0]`, `/ q[+0x18]`); at `0x14046a04e` (`vcvttsd2si`) `int(sec*1000)`
    minus `q[clock+0x40]` → **`q[clock+0x48]` raw frame ms** (`0x14046a04e 49 89 46 48`), `q[clock+0x40] =
    now_ms` (`0x14046a052`); **`q[clock+0x50] = int(float(raw) * f[clock+0xb0] * f[clock+0xb4])`** game
    step ms (`0x14046a056..0x14046a083`). Window job `0x14046e1d0` takes time at `0x14046e1ef`/`0x14046e55a`
    only for profiling (`0x140471520`), not a step.
  - End of frame `0x1422b9220` → `0x1422b8330` at `0x1422b979a`: frame time in µs in `q[ctx+0x388]`,
    last timestamp `q[ctx+0x348]` (existing §"Values while the game runs", E38).
- **(b) What is done to the step.**
  - Fixed path: if `i[clock+0xb8] != 0`, step = `1000 / i[clock+0xb8]` (`0x14046a006..0x14046a015`:
    `33 d2 b8 e8 03 00 00 f7 f1`; clock not read).
  - Game-speed factor `f[clock+0xb0]`: `CPauseManager::ApplyGameSpeed 0x142e2e470` passes
    `x = b[session+0x1f8] != 0 ? 0.5 : f[asset 140416+0x7c]` (`0x142e2e83a..84e`); `0x143cbde40` also
    writes `+0xb0` with floor 0.1 (`0x143cbdf8d`). The clamp upper bound lies in protected code → UNKNOWN.
  - Second factor `f[clock+0xb4]`: `0x142e0f8c0` at `0x142e0fa29`: `1.0` if `i[owner+0x78] <= 1`, else
    `float(i[+0x78]-1) * 1.05`; `0x142e0c584` sets `1.0`.
  - Clamp before use, `0x14046a5c8..0x14046a634`: if `i[clock+0xb8] == 0`,
    `q[clock+0x58] = max(0, min(q[clock+0x50], q[clock+0x98] - q[clock+0x68] + 100))` (`add rcx,64h` at
    `0x14046a5e7`; `test/jns` min 0, `cmp/cmovg` max), and
    `q[clock+0x60] = max(0, min(q[clock+0x48], q[clock+0x88] - q[clock+0x70] + 100))`; else
    `q[+0x58] = q[+0x50]`; then `q[+0x68] += q[+0x58]`, `q[+0x70] += q[+0x60]`, `i[+0x78]++`.
    Largest step = remaining slack + **100 ms** (`0x64`); smallest = **0**.
  - `CGameClock::NextGameTick 0x142fb5580`: fixed tick **100 ms** (`+0x98/+0x1c8/+0x1d0/+0x1d8 += 0x64`,
    `+0xa8++`); real elapsed added to `+0x88/+0x90` clamped to **100 ms** (`0x142fb5776`, `0x142fb59f5`:
    `b9 64 00 00 00; 48 3b c1; 48 0f 4f c1`); a further **100 ms** clamp on `+0x1e0` at `0x142fb592f`.
  - **30-frame ring:** `0x14046a66a 49 63 86 b8 01 00 00` (idx = `i[clock+0x1b8]`);
    `49 89 8c c6 c8 00 00 00` stores `q[clock+0xc8 + idx*8]`; wrap < **30** (`83 f9 1e`); value =
    `int(now_sec*1000)` ms. Reader/average of this ring not found in plain code → UNKNOWN.
  - Mean over frames is used only by the device limiter: weighted mean of the last ≤ 4 intervals (§14 d).
- **(c) Camera.** Camera manager update `0x143155e90`: constants `100` (`0x143155ff3 41 bf 64 00 00 00`) and
  `5` (`0x143155ff9 41 bc 05 00 00 00`); `0x14315600d 48 8b 05 ec 05 19 04` → `[0x1472e6600]`;
  `0x143156014 48 8b 58 48` reads `q[clock+0x48]` (raw frame ms, **not** `+0x50/+0x58`); min 100
  (`cmp/cmovg` `0x143156018..1b`) and max 5 (`0x14315601f`). At `0x1431560a5 48 8b d3; 0x1431560a8
  ff 50 50` calls slot 10 (`0x143c6fc20`, controller `q[arg1+0x708]`, class vtable `0x14577b410`) with
  `rdx = clamp(raw frame ms, 5, 100)`. Same clamp passed to `q[arg1+0x738].vt2` at `0x143156117`.
  `0x143c6fc20` uses arg2 as ms: `0x143c6fd4b` `exp(-f[+0x30]*arg2/1000)`; `0x143c6fffb`
  `s_d0/1000 * float(arg2) * f[clock+0xb0]` (game-speed scaled motion); `0x143c702c1` `float(arg2)/1000`.
  Camera shake `0x1435370a0` computes its own raw ms `int((now-start)*1000)` from `clock+8/+0x10`
  (`0x143537187..198`, `0x1435373ff`). Engine camera sequence / film camera timing: UNKNOWN.
- **(d) Who reads `+0x164` and `+0x168`, where it waits, formula from MaxFPS.**
  - Option getters: `0x14447d950` reads `i[[0x1472e6638]+0x168]` at `0x14447d9e5`/`0x14447da31`;
    `0x14447d2e0` reads `b[[0x1472e6638]+0x164]` at `0x14447d376`/`0x14447d3c2`; their callers
    (`0x151f88436`, `0x151f6831f`) are protected → UNKNOWN. `engine.ini` parser `0x143212c80` maps
    `EnableMaxFps` → settings+0x164 (`0x14321344c`, `arg3+0x15c`) and `MaxFPS` → settings+0x168
    (`0x143213462`, `arg3+0x160`; `arg3 = settings+8`). Asset 40558 `FPSLimit`: `0x14442a100` registers
    callbacks `0x144460370 → 0x151f682e0`, `0x1444603c0 → 0x151f7ad50` (both protected → link to
    +0x164/+0x168 UNKNOWN); `0x144429f50` is only the VSync option.
  - Real reader: window job `0x14046e1d0` at `0x14046e4d9..0x14046e4f7` (verified bytes):
    `44 89 66 44` (`i[winjob+0x44] = 0`); `48 8b 05 54 81 e7 06` (`rax = [0x1472e6638]`);
    `80 b8 64 01 00 00 00` (`cmp b[rax+0x164], 0`); `74 0d`; `8b 80 68 01 00 00` (`eax = i[rax+0x168]`);
    `85 c0 7e 03`; `89 46 44` (`i[winjob+0x44] = eax`). So
    **`winjob+0x44 = (b[settings+0x164] && i[settings+0x168] > 0) ? i[settings+0x168] : 0`**.
  - Use: loop pass `0x140469b00` at `0x14046a763 8b 52 44; 0x14046a766 e8 35 47 e5 01` calls
    `0x1422beea0(q[0x14746f878], i[q[loop+8]+0x44])`. Inside `0x1422beea0`, when frame counter
    `[engine+0x338] != [iface+0x26c]`, at `0x1422bef09 ff 90 80 00 00 00` it calls `[dev+0x80]`
    (dev = `[0x1472e7210]`, vtable `0x145571c50`, slot 16 = `0x142369af0`) with `edx = MaxFPS`.
  - Limiter `0x142369af0`: `F = arg2`; if `i[dev+0xf8] != 0` then `min(i[dev+0xf8], arg2)` (or
    `[dev+0xf8]` when `arg2 == 0`) (`0x142369b18..2d`). `[dev+0xf8]` is set in frame function
    `0x1422b9757 89 81 f8 00 00 00` (rcx = `[0x1472e7210]`) to `0x78` (120) iff
    `(engine+0x218 & 0x80000) && b[[0x14746f5f8]+0x3a4] != 0 && b[engine+0x3c4] == 0`, else 0
    (`0x1422b9733..0x1422b9757`). `F` → `[dev+0x220]`; `F == 0` → no wait.
  - **Formula:** target period `v5 = floor(1,000,000 / F)` µs (`0x142369be1 b8 40 42 0f 00; f7 f1`;
    = `1000 / MaxFPS` ms). Smoothed interval `M` = weighted mean of the last ≤ 4 call intervals
    (history at `dev+0x1d0`, count `i[dev+0x1f0]`, `0x142369eda..0x142369f54`): n=1 `x0`; n=2
    `0.75*x1 + 0.25*x0`; n=3 `0.5*x2 + 0.25*x1 + 0.25*x0`; n≥4
    `0.5*x[n-1] + 0.25*x[n-2] + 0.125*x[n-3] + 0.125*x[n-4]`.
  - **Wait (`0x142369f57..0x142369ffc`):** if `M < v5`, loop until `v5 - M` µs have elapsed since start;
    each pass reads now µs via `0x142243b10(dev+0x1f8)` (`0x142369fdb..ff6` QPC path; tick-count path
    `0x142369fc5..d4`); remaining `t10 = v5 - M - elapsed`; if `t10 > 1500` (`0x142369f96 48 81 f9 dc 05
    00 00 cmp rcx,5DCh`) calls `0x140a4d990(&(t10-1500))` at `0x142369fb6 e8 d5 39 6e fe` →
    `0x1403daf00` (now ns + µs*1000) → sleep-until loop `0x14059c2d0`: `0x1403ebe60` converts ns to ms
    rounded up (`q/1e6 + (q%1e6 != 0)`), `0x144f27170` = **`Sleep(ms)`**; otherwise busy-spins
    (`0x142369fbd f3 90 pause`). So it sleeps `remaining - 1500` µs in `Sleep(ms)` chunks and spins the
    last **1500 µs**. If `M >= v5` or `F == 0`: no wait. No wait exists in the EndFrame → Present path
    itself (§13 c).
- **Checked by the main chat (2026-12-27, 17:15; `anno_research.exe 117 code`, the installed exe), before anything is built on it.**
  Read again, instruction by instruction, and as written: (a) the clock load `0x140469b40`, the raw step `q[+0x48]` at `0x14046a04e`,
  `q[+0x40]` at `0x14046a052`, the two factors `0x14046a05f`/`0x14046a068` and the store of `q[+0x50]` at `0x14046a083`; (b) the fixed
  step `0x14046a008..0x14046a013` (`1000 / i[+0xb8]`), both clamps `0x14046a5cc..0x14046a624` (`+0x58` from `+0x50`, `+0x60` from
  `+0x48`, each 0 .. slack + 100), the ring of 30 (`0x14046a66a`, `0x14046a671`, `0x14046a684`); (c) the camera's clamp to 5..100 ms of
  `q[+0x48]` (`0x143155ff3..0x143156022`, the same again at `0x1431560ea..ff`) and its two calls (`0x1431560a8` slot 10,
  `0x143156117` slot 2); (d) the reader `0x14046e4d9..0x14046e4f7` byte for byte, the hand-over `0x14046a763`/`0x14046a766`, the
  call of slot 16 at `0x1422bef09`, `0x142369af0` standing in a table at `0x145571cd0` (= `0x145571c50 + 0x80`), the period
  `1,000,000 / F` (`0x142369b76`, `0x142369be1`), the 1500 at `0x142369f96` and the wait call `0x142369fb6`. **Corrected above:** five
  addresses (four in (c), one of the ring) stood one to three bytes too high (the bytes were right). Not read again: the timer
  `0x142243b60` and the frame tick `0x1422bef30`, who writes the two factors, `NextGameTick`, the weights of the mean of four, the
  120 of `[dev+0xf8]`, and the chain from `0x140a4d990` down to `Sleep`.

## Job 187

> **Read again by `checks`, 2026-12-29, in the shader sources out of the installed Anno 117: right.**
> confirmed 2026-12-29: the metal map's red is the metal and its alpha the ambient occlusion (`functions_pbr.fxh:208`, `:211`); of the normal map red and green are the normal, blue the glow, alpha the gloss (`model_common.fxh:810` to `:818`); the limit by the shape with the power 0.5, where Anno 1800 has 0.333 (`functions.fxh:1162`); the 0.6 of the simple shader (`model_common.fxh:944`); that the list in `model_pbr.fx:41` to `:61` does not name the switch; and that the gloss is multiplied by `cGlossinessFactor` only where `ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS` is set (`model_base.fxh:52` to `:55`, `model_common.fxh:931`).
> NOT read again: which effects set that switch, ray tracing, skin, glass, cloth and water.

**Anno 117, shipped shader/material source only (PROVEN; no exe address/byte cited).** Sources extracted fresh from `maindata` (`273` `.fx`/`.fxh`/`.fxm`, 2026-12-29; parent re-extracted and re-read key lines). Paths below are under `data/shaders/`.

### Metal texture `cModelMetallicTex` (`PhysicallyBasedSubstance`)
- Material `materials/physically_based_substance.fxm:6-20`: `define METALLIC_TEX_ENABLED` (`:6`), `Texture2D cModelMetallicTex` (`:14`), name `"Metallic + AO Texture"` (`:16`), desc `"Is this material a dielectric (0.0, like plastic, concrete, wood) or a metal (1.0). Affects reflection. Alpha channel specifies ambient occlusion (AO)."` (`:17`), default `data/base/graphics/engine/default_model_mask.png` (`:18`), define `:19`.
- Forward/deferred model shading `include/functions_pbr.fxh:199-213` inside `ModelPbrShading` (`:153`):
  - defaults `metallic = 0.0`, `aoFactor = 1.0` (`:199-200`);
  - under `METALLIC_TEX_ENABLED`: `modelMetallicTexIndex = MATERIAL_TEX_INDEX(PhysicallyBasedSubstance, cModelMetallicTex)` (`:204`); `metallicSample = SAMPLE_BINDLESS_TEXTURE2D_UPSCALED_GRAD(modelMetallicTexIndex, cLinearWrapSampler, input.TexCoord.xy, psBase.DdX, psBase.DdY)` (`:206`);
  - **R = metallicity:** `metallic = metallicSample.r` (`:208`), range `[0,1]`;
  - **A = ambient occlusion:** comment `"Metallicity texture's alpha contains the ambient occlusion map"` (`:210`); `aoFactor = metallicSample.a` (`:211`), range `[0,1]`;
  - written to G-buffer: `output.Data.Gloss = saturate(psBase.Gloss)`, `output.Data.Metallic = metallic`, `output.Data.AO = aoFactor` (`:302-305`).
  - **G, B = not read by any shipped 117 `.fx/.fxh`.** Only `metallicSample.r` and `.a` occur (`functions_pbr.fxh:208,211`).
- Raytrace path reads **R only**: `float4 metalSample = SampleMaterialTexture(metalIndex, msd.UV, msd.TexSamplingInfo); msd.Metalness = metalSample.r;` (`include/functions_raytrace_model.fxh:905-910`; `fx/pathtrace.fx:3234-3239`); alpha AO is not read there.
- `fx/model_skin.fx:146-153`: under `METALLIC_TEX_ENABLED` samples the same texture with `cLinearWrapSampler` (`:148`); `const float metallic = 0.0;//metallicSample.r; // Ignore metallic (not useful for skin)` (`:150`); `const float ao = metallicSample.a` (`:151`); `skinExcludeMask = metallicSample.r; // Using metal channel for something else: A mask that excludes skin-specific rendering` (`:153`).
- Cloth has a separate texture `cClothMetallicTex` (`materials/cloth.fxm:59-65`: desc only `"Is this material a dielectric ... Affects reflection."`, no AO claim), sampled only `.r`: `metallic = SAMPLE_BINDLESS_TEXTURE2D_UPSCALED(MATERIAL_TEX_INDEX(Cloth, cClothMetallicTex), cLinearWrapSampler, input.TexCoord).r` (`fx/cloth.fx:532-533`).
- No exe address/byte used; grep `.fx/.fxh/.fxm` for `cModelMetallicTex` / `metallicSample.r` / `metallicSample.a` finds it again.

### Normal texture `cModelNormalTex` (material `ModelCommon`)
- Material `materials/model_common.fxm:1` `material ModelCommon`, option `[option: ENABLE_NORMAL_MATERIAL_PARAMETERS]` (`:2`), section `Normal [required: ENABLE_NORMAL_MATERIAL_PARAMETERS]` (`:70-88`): `define NORMAL_ENABLED` (`:73`), name `"Normal + Glow + Gloss Texture"` (`:83`), desc `"Normal XY, Glow in B and Glossiness in alpha"` (`:84`), default `data/base/graphics/engine/default_model_normal.png` (`:85`).
- Sampled in `include/model_common.fxh:735-862`:
  - `psBase.Gloss = 0.0` (`:736`);
  - under `NORMAL_ENABLED`: `float3x3 mtxTangent = TangentMatrix(input.Normal, input.PositionWS, texCoords)` (`:738-757`);
  - `normalTexIndex = materialParams.NormalTextureIndex` (`:760`; filled in `model_base.fxh:72` from `MATERIAL_TEX_INDEX(ModelCommon, cModelNormalTex)`); `normalTex = cBindlessTextures[normalTexIndex]` (`:769`);
  - `normalSample = SAMPLETEXTURE2D(normalTex, cAnisoWrapSampler, input.TexCoord.xy + texelOffset)` (`:797`; loop `:775-821`, simple breaks after first `:778-782`);
  - **B = glow:** `glowSample = FixBC7GlowArtifacts(normalSample.b)` (`:810`; comment `:815` `"the normal map's blue component specifies the glow factor, so we have to calculate normal.z from xy"`);
  - **R,G = two-channel tangent normal:** `float3 normalTS = UnpackTwoChannelNormalMap(normalSample.rgb)` (`:816`); `UnpackTwoChannelNormalMap` (`include/functions.fxh:2372-2379`): `result.xy = 2.0 * normalSample.xy - 1.0; result.z = sqrt(1.0 - saturate(dot(result.xy, result.xy)))`. Range x,y `[-1,1]`, z `[0,1]`.
  - **A = gloss:** `psBase.Gloss += normalSample.a` (`:818`); if `shaderComplexity != SHADER_COMPLEXITY_SIMPLE`: mean `/ SHADER_AA_SAMPLES` (`:827`) and `ResolveShaderAANormal(normalSamplesTS, normalTS, psBase.Gloss)` (`:831`); else `normalTS = normalSamplesTS[0]` (`:836`).
- **Formula, whole (order as in shader):**
  1. `g_i = texN_i.a` (`:818`);
  2. if not simple: `g = min( (1/N)·Σ g_i , 1 - AbsPow((dev.x + dev.y + dev.z)/3, 0.4) )`, `dev = (max_i(normalTS_i) - min_i(normalTS_i))/2`, `AbsPow(f,e)=pow(abs(f),e)` (`include/functions.fxh:30`, `ResolveShaderAANormal` `:1171-1206`: `:1195-1206`); if simple: `g = g_0`;
  3. `GlossinessFactor` (`materials/model_common.fxm:90-101`: section `GlossFactor [required: ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS]`, float, min 0, max 2, default 1.0): `model_base.fxh:48-56` sets `materialParams.GlossinessFactor = MATERIAL_CONSTANT(ModelCommon, cGlossinessFactor)` when `ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS`, else `1.0` (`:55`). Under `#ifdef ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS`: `psBase.Gloss = psBase.Gloss * materialParams.GlossinessFactor` (`model_common.fxh:931-934`).
     - **117 gate:** `fx/model_pbr.fx:39-61` lists `MaterialRef ModelCommon[...]` **without** `ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS`, so `GlossinessFactor = 1.0` and the factor does not alter `model_pbr.fx` gloss. Effects that enable it: `fx/model_glass.fx:24`, `fx/model_skin.fx:17`, `fx/model_water.fx:46`, `fx/decal_pbr.fx:61` (via `ModelPbrShading` call `:531`). (How MaterialRef options become defines is INFERRED per §10, `ANNO117-RENDER-CORE.md:1694`.)
  4. `maxGloss = GetMaxGeometryGloss(input.Normal)`: `Ndx=ddx(N_v)`, `Ndy=ddy(N_v)`; `roughnessGeo = pow(saturate(max(dot(Ndx,Ndx), dot(Ndy,Ndy))), 0.5)`; `maxGloss = 1 - roughnessGeo` (`include/functions.fxh:1157-1167`; exponent **0.5** in 117, unlike 1800's 0.333).
  5. `psBase.Gloss = min(psBase.Gloss, maxGloss)` (`model_common.fxh:937-939`); if `shaderComplexity == SHADER_COMPLEXITY_SIMPLE`: `psBase.Gloss *= 0.6` (`:941-945`).
  6. `output.Data.Gloss = saturate(psBase.Gloss)` (`functions_pbr.fxh:302`). Lighting (`PbrLighting`, `include/functions_lighting_base.fxh:192-233`): `diffuseColor = baseColor * (1.0 - metallic)`, `dielectricColor = 0.04`, `specularColor = lerp(dielectricColor, baseColor, metallic)`, `roughness = 1.0 - gloss` (`:224-227`; overrides `:215-217`). Deferred shading feeds `brdfInput.Gloss = unpacked.Gloss` and calls `PbrLighting` (`fx/deferred_shading.fx:203,259`). Bounds: gloss `[0,1]`, roughness `[0,1]`.
- Direct users of `cGlossinessFactor` in 117: `fx/model_glass.fx:144-163` (`gloss += normalSample.a` loop `:146`, mean `:149`, `gloss *= cGlossinessFactor` `:150`, `ResolveShaderAANormal` `:154`, else `gloss = cGlossinessFactor` `:160`, `gloss = saturate(gloss)` `:163`; normal xy `:141-142`, not B glow); `fx/model_skin.fx:101-144` (gloss init `:103`, add `:130`, mean `:133`, Resolve `:137`, `gloss = saturate(gloss * cGlossinessFactor)` `:144`; normal xy `:125-126`); `fx/model_water.fx:547,771` (`gloss = saturate(normalMapSample.a * cGlossinessFactor)`); `fx/cloth.fx:572-586,590` (`gloss = saturate(normalMap.a * MATERIAL_CONSTANT(Cloth, cGlossinessFactor))` `:575`, else `saturate(factor)` `:590`; `cGlossinessFactor` Cloth default 0.5, range 0.01..2, `materials/cloth.fxm:42-49`; `cClothNormalTex` desc `"Normal XY and Glossiness in alpha"` `:26-30`); `fx/model_lowpoly.fx:135` (`gbuffer.Gloss = MATERIAL_CONSTANT(LowPoly, cGlossinessFactor)`); `fx/decal_terrain.fx:110` (`gloss = saturate(gloss * cGlossinessFactor)`).
- Raytrace gloss: `functions_raytrace_model.fxh:972-973` / `fx/pathtrace.fx:3115-3116` set `msd.Gloss = matCommon.cGlossinessFactor` (`// TODO: only when ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS is set`); when a normal map exists `msd.Gloss = normalTS.a; // TODO: multiply?` overwrites it (`functions_raytrace_model.fxh:851`; `pathtrace.fx:3156`); roughness `saturate(1.0 - msd.Gloss)` (`pathtrace.fx:3257`). Raytrace normal: `normalTS.xy = 2.0 * normalTS.xy - 1.0; normalTS.z = sqrt(1.0 - saturate(dot(normalTS.xy, normalTS.xy)))`, world = `MUL(normalTS.xyz, MatrixFromRowVectors(msd.TangentWS, msd.BitangentWS, msd.NormalWS))` (`functions_raytrace_model.fxh:847-850`; `GenTangentFrame` `functions_raytrace.fxh:456-472` builds tangent along `+u`, bitangent along `+v`; `NormalMapTri` `:478-483`).
- **Tangent frame / green direction:** `include/model_base.fxh:14` unconditionally `#define NO_TANGENT_FRAME_EXPORT`, so `VERTEX_TANGENT` (`:16-18`) is not defined for model shaders (`model_common.fxh:88-91` negation and `:315-321` export are compiled out; `VSOutModel` has no Tangent/BiTangent fields under this define, `model_base.fxh:162-166`). `include/model_common.fxh:424-458` `TangentMatrix(normal,pos,uv)`: `dSTdx=ddx(uv)`, `dSTdy=ddy(uv)`; `det = dSTdx.x*dSTdy.y - dSTdx.y*dSTdy.x`; `signDet = det<0 ? -1 : 1`; `vT = normalize( normalize(dPdx - dot(dPdx,N)*N) * signDet*dSTdy.y + normalize(dPdy - dot(dPdy,N)*N) * (-signDet*dSTdx.y) )` (in code `invC0 = signDet*float2(dSTdy.y,-dSTdx.y)`, `sigmaX/Y`, `vT = sigmaX*invC0.x + sigmaY*invC0.y`, normalize `:437-453`; geometrically `vT` is the normalized tangent along `+U`); `vB = signDet * flipSign * cross(nrmBaseNormal, vT)` with `flipSign = 1.0` (`:445,:455`); `return MatrixFromRowVectors(vT, vB, nrmBaseNormal)` (`:457`). World normal `normalize(MUL(normalTS, mtxTangent))` (`:862`); `MUL=mul` (`include/defines.fxh:637`), rows `include/intrinsics_dx.fxh:69-78`. **Positive green = +B = `signDet * cross(N, vT)`; no unconditional green flip.**
- Optional normal UV transform: `ApplyUVTransformToNormalTS(normalTS)` (`model_common.fxh:859`), defined `:1155-1174` under `ENABLE_UV_TRANSFORM`: `uvFlip.x = cTexFlipU ? -1 : 1; uvFlip.y = cTexFlipV ? -1 : 1; rotSin,rotCos = sincos(-cTexRotation/180.0*PI); dirTS.xy = RotateVec2D(dirTS.xy * uvFlip, float2(rotCos,rotSin))` (`:1158-1173`). Material fields `materials/model_common.fxm:671-705`: `cTexFlipU` default false, `cTexFlipV` default false, `cTexRotation` default 0.0 (min -360, max 360), all under option `ENABLE_UV_TRANSFORM_MATERIAL_PARAMETERS` (`:651-653`; listed for `model_pbr.fx` `:51`). `model_glass.fx:121` and `model_skin.fx:105` use the same `TangentMatrix` and 2-channel unpack (`model_glass.fx:141-142`, `model_skin.fx:125-126`).

### Old-doc corrections (marks placed at actual lines)
- `ANNO117-RENDER-CORE.md:1716` `"GlossFactor (model_common.fxh, functions_pbr.fxh): cGlossinessFactor float=1.0"` — confirmed 2026-12-29 default 1.0 (`model_common.fxm:93-100`, min 0 max 2); declaration is in `model_common.fxm:90-101`; read `model_base.fxh:52-55` + `model_common.fxh:931-934`. Only `model_glass.fx:24`, `model_skin.fx:17`, `model_water.fx:46`, `decal_pbr.fx:61` enable the option; `model_pbr.fx:41-61` does not (factor 1.0).
- `ANNO117-RENDER-CORE.md:2276` `"roughness = 1 - gloss"` — confirmed 2026-12-29 (`functions_lighting_base.fxh:227`; `deferred_shading.fx:203,259`).
- `ANNO117-06-SHADERS.md:1392` `"metallic=0, AO = metal sample alpha, skinExcludeMask = metallicSample.r (line 153)"` — confirmed 2026-12-29 (`model_skin.fx:150-153`).
- `ANNO117-RENDER-CORE.md:1786` metallic map template listed; shipped `.fxm` default path is `data/base/graphics/engine/default_model_mask.png` (`physically_based_substance.fxm:18`) — path-normalization wording only.
- Confirmed 2026-12-29 from `rendering-and-materials.md:197-200` (except decal_pbr omission in line 199): `functions_pbr.fxh:206-211` reads R=metal, A=AO; `model_common.fxh:797,818` samples normal and adds A gloss; 117 `decal_pbr.fx:61` enables the factor and applies it via `model_common.fxh:931-934` (not in old line 199's shader list).

**UNKNOWN:** 117 `cModelMetallicTex` G/B purpose (no reader anywhere); raytrace path's AO source (metal alpha not read at `functions_raytrace_model.fxh:905-910`/`pathtrace.fx:3234-3239`); literal OpenGL/DirectX green label (only exact frame/math proven); `.fx` MaterialRef option → define step is INFERRED per `ANNO117-RENDER-CORE.md:1694`; 117 default-path wording above.

