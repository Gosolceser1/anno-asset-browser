# Anno 1800 engine architecture — reconstruction map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [The whole run, from start to finished picture (Anno 1800, 2026-12-27)](#the-whole-run-from-start-to-finished-picture-anno-1800-2026-12-27)
- [1. Layer model (what the exe calls what)](#1-layer-model-what-the-exe-calls-what)
- [2. Bootstrap and lifetime (render engine)](#2-bootstrap-and-lifetime-render-engine)
- [3. Manager registry: the engine's systems (PROVEN type ids)](#3-manager-registry-the-engines-systems-proven-type-ids)
- [4. Render pass system (the frame graph)](#4-render-pass-system-the-frame-graph)
- [5. Resource pipeline (file → data → GPU)](#5-resource-pipeline-file--data--gpu)
- [6. Session/world layer (`rdgs`)](#6-sessionworld-layer-rdgs)
- [7. Cross-layer flows (the pipelines the reader must reproduce)](#7-cross-layer-flows-the-pipelines-the-reader-must-reproduce)
- [7b. Naming evidence in the database (2026-12-05)](#7b-naming-evidence-in-the-database-2026-12-05)
- [8. Coverage and open work (see the ledger for per-system status)](#8-coverage-and-open-work-see-the-ledger-for-per-system-status)
- [9. Migrated findings (from Old docs)](#9-migrated-findings-from-old-docs)
<!-- contents: end -->

Living engine map for Anno1800.exe. It records the engine's systems and their relationships, not single functions:
Engine → Systems → Managers → Components → Data loaders → Runtime objects → Execution pipelines. Every row cites
the exe evidence (function / vtable / global / instruction) and the shipped data it consumes. Per-system functional
reconstructions live in `docs/anno1800/engine/managers/ANNO1800-MGR-*.md` and the subsystem maps
(`ANNO1800-WATER-ENGINE-MAP.md`, `ANNO1800-FILE-TYPE-ENGINE-MAP.md`, `ANNO1800-WINDOW-MAP.md`, …); this file is the index and the relationships
between them.

Labels: **PROVEN** (instruction / shipped file, address given), **INFERRED** (what suggests it), **UNKNOWN**,
**NOT FOUND**. Viewer status in the reader columns: EXACT / CLOSE / APPROXIMATE / MISSING.
The machine-readable status of every system is
`research/anno1800/engine/tables/ANNO1800-ENGINE-LEDGER.tsv`. Regenerate the two
generated tables with `python -I work/engine/scan/manager_registry.py` (+ `manager_registry_names.py`,
`manager_ctor_names.py`) and `work/engine/scan/render_passes_tsv.py` / `render_pass_io.py`.

Generated tables cited below by their bare names live under
`research/anno1800/engine/{tables,managers/tables,resources/tables,audit/tables}`, plus
`research/anno1800/rendering/terrain/tables/` and `research/anno1800/world/tables/`.

## The whole run, from start to finished picture (Anno 1800, 2026-12-27)

One list of the whole run of `Anno1800.exe`, in the order things happen. Read with
`tools/dev/anno_research.exe 1800 code/short/callers/slots`. Anno 1800 only; the list of Anno 117 is in
`docs/anno117/engine/ANNO117-ENGINE-MAP.md`.

How to read a row:

- **Function**: the address where the function starts.
- **Name**: (T) = the name stands as a text in the exe, in or for this function; (o) = our own name, or one from the
  older notes that is not a text in the exe.
- **Called from**: the address of the call instruction, and the function it stands in. "slot" = the call goes through
  a table of functions; the address of the table slot that holds the function is given.
- **Label**: PROVEN = the call stands at that address and goes to that function (checked, see below). What a function
  does is told in a few words from its texts and its calls; where that is only read from texts it says "by its texts".
- "goes on to" = the first address only jumps to the second one.

**Check (2026-12-27):** every row was tested by a script against the exe: the function starts at its address, and the
instruction at the cited call address is a call or jump to it (or the cited table slot holds it, and the call
instruction uses that slot offset). Rows tested: 139 links in the 81 rows, 0 wrong. Not tested: row 1 (copy-protected code).

**Start**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 1 | Program entry | `0x159a40020` | PE entry (o) | Copy-protected stub. | Windows | The way from here to row 2 is UNKNOWN (protected code, not unpicked) | "Process startup chain" below |
| 2 | C runtime start | `0x1443d5c28` -> `0x1443d5ab4` | CRT start (o, by its shape) | Sets up the stack check value (`0x1443d6868`), runs the start-up lists, calls row 3, then the exit functions. | jump at `0x1443d5c35` | PROVEN | - |
| 3 | main | `0x14004ddb0` | game main (o) | Reads the arguments ("/wait", "/crash"), builds the client object on its stack (constructor `0x1400ddfd0` at `0x14004de57`, class table `0x145054b38` set at `0x14004de5d`; its field +0x10 is the window job object, class table `0x145054960`). | `0x1443d5bb5` in `0x1443d5ab4` | PROVEN | "Process startup chain" |
| 4 | Client object | `0x1400ddfd0` | client constructor (o) | Makes the window job object ("ScreenshotCS"). | `0x14004de57` in main | PROVEN | - |
| 5 | Run | `0x1400de180` | `CGameClient::Run` (o; source file `GameClient.cpp` is a text) | Refuses a second running game, then rows 6 to 36, at the end row 80. | `0x14004de78` in main (the older note said `0x14004de53`: wrong) | PROVEN | "Process startup chain" |
| 6 | SDK start | `0x141f769f0` | (o) | Job scheduler (object `[0x1462bc210]`) and base services ("GearCore", "AssertLock"; by its texts). | `0x1400de515` in Run | PROVEN | - |
| 7 | Crash and report settings | `0x1400df8a0` | (o) | "Anno7", "Anno 1800" (by its texts). | `0x1400de683` in Run | PROVEN | - |
| 8 | Before the load step | `0x140a6d1a0` | UNKNOWN | Uses the texts "DX11", "Default". Not read. | `0x1400de9c6` in Run | PROVEN link, purpose UNKNOWN | - |
| 9 | Load step | `0x1400e12e0` | load step (o) | Rows 10 to 33. | `0x1400de9cf` in Run | PROVEN | "Process startup chain" |
| 10 | Options and config | `0x140a71800` | (o) | "config", "Anno 1800" (by its texts). | `0x1400e1319` in the load step | PROVEN | - |
| 11 | Archives and file index | `0x1400e0db0`; archive open `0x14007e480` | boot (o) | `maindata/file.db`, `maindata/checksum.db`, `data/config/game/vanilla.txt`, the names of `assets.xml`; opens the `.rda` archives ("Resource File V2.2"). | `0x1400e1387` in the load step; `0x1400e10a6` | PROVEN | "Process startup chain", `data-loading-speed.md` |
| 12 | Console, DLC folders | `0x1400df2d0` | (o) | "data/console"; "data/dlc01" and so on (`0x142046a60` at `0x1400df5bd`); starts row 13. | `0x1400e1397` in the load step | PROVEN | - |
| 13 | assets.xml, templates, properties | `0x14203b760` -> `0x142047740` | data loader (o) | Reads `data/config/game/asset/assets.xml`, `templates.xml`, `properties.xml`. | `0x1400df689` in `0x1400df2d0`; `0x14203b780` | PROVEN | `data-loading-speed.md` |
| 14 | Rendering init | `0x1400e2320` | host boot (o) | Rows 15 to 29. | client slot `0x145054b48` (slot 2), called at `0x1400e14b6` in the load step | PROVEN | section 2 |
| 15 | Choice of DX11 or DX12 | `0x1400e2b00` | (o) | "DX12", "d3d12.dll" (by its texts). | `0x1400e23ae` in `0x1400e2320` | PROVEN | section 2 |
| 16 | Window | `0x1400e2860` -> `0x141d0d6b0` | `rd3d::COutputWindow::Create` (T) | Icon `data/graphics/ui/appicons/anno7.png`; RegisterClassExW (`0x141d0db2a`), CreateWindowExW (`0x141d0dbce`, import slot `0x144ec9c58`). | `0x1400e2467` in `0x1400e2320`; `0x1400e28d2` | PROVEN | `ANNO1800-WINDOW-MAP.md` |
| 17 | Render interface | `0x140728d40`; constructor `0x141c434e0` | `CRenderInterface` (T, lock name) | Makes the object that takes the render commands, global `[0x1462d6d58]`. | `0x1400e24f7` in `0x1400e2320`; `0x140728d60` | PROVEN | `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` ("Render command stream") |
| 18 | Engine made | `0x141c43a10` | `CRenderInterface::CreateEngine` (o) | Temp allocators, then row 19, queue 0, id manager. | `0x1400e2518` in `0x1400e2320` | PROVEN | - |
| 19 | Engine creation | `0x141c3f7b0` | `rd3d::CRenderEngine::Create` (o, from older notes; its source file `RenderEngine.cpp` is a text) | Rows 20 to 29. | `0x141c43ac2` in `0x141c43a10` | PROVEN | section 2 |
| 20 | Engine settings | `0x141c34cd0` | `CEngineSettings` (T) | Settings object; `data/config/engine/enginesettings/default.xml` or `extended.xml`. | `0x141c3f810` in Create | PROVEN | section 2 |
| 21 | Graphics device | DX11 `0x141d1d070`, DX12 `0x141d37730` | device init (o) | Engine slot 5 of the DX11 class table `0x1451f5638` or the DX12 one `0x1451f3fb8`. | slots `0x1451f5660`, `0x1451f3fe0`, called at `0x141c3f86d` | PROVEN | section 2 |
| 22 | Settings applied | `0x141c42600` | apply frame settings (o) | | `0x141c3f9f7`, `0x141c3fa0b` in Create | PROVEN | - |
| 23 | Managers | DX11 `0x141d1d0b0`, DX12 `0x141d378e0`; common `0x141c3dd70` | manager factory (o) | Engine slot 7, once per manager id. | slots `0x1451f5670`, `0x1451f3ff0`, called at `0x141c3fa29`; `0x141d1d416`, `0x141d37db7` | PROVEN | sections 2, 3 |
| 24 | Pass contexts | DX11 `0x141d1d480`, DX12 `0x141d37e10` | (o) | Engine slot 8. | slots `0x1451f5678`, `0x1451f3ff8`, called at `0x141c3fc46` | PROVEN | "From batch-41" |
| 25 | Renderers | `0x141d1d0a0` goes on to `0x141c3e920` | renderer factory (o) | Engine slot 6 (the same in both tables). | slot `0x1451f5668`, called at `0x141c3fe5d` | PROVEN | "From batch-41" |
| 26 | Pass objects | `0x141c37c30` | (o) | Makes the pass objects and puts them into the contexts. | `0x141c3fe71` in Create | PROVEN | "From batch-41" |
| 27 | Drawing steps (passes) | `0x141c389b0`; one step `0x141c3d9f0` | `RenderPasses_Register` (o); `RegisterPass` (o) | 70 call instructions of `0x141c3d9f0` (some stand in loops), with names like "Terrain (Z Pre-Pass)". | `0x141c3fe79` in Create; first `0x141c389ea` | PROVEN | section 4 |
| 28 | Inputs and outputs of the steps | `0x141c398e0`; `0x141c3db80` | `rd3d::CRenderEngine::DefineRenderPassIO` (T) | 149 call instructions, each with a resource name ("modelMatrices", ...). | `0x141c3fed7` in Create; first `0x141c3a244` | PROVEN | section 4 |
| 29 | Shaders | `0x141e9b9b0` | `Effect_Load` (o) | Loads an effect file; called from 56 functions, here first. | `0x141c3ff36` in Create | PROVEN | section 2 |
| 30 | After the rendering init | `0x1400e1e10` | UNKNOWN | Uses the texts "false", "true". Not read. | `0x1400e1517` in the load step | PROVEN link, purpose UNKNOWN | - |
| 31 | Render command queues | `0x1400e1800`; `0x141c43ef0` | (o) | Six calls of `0x141c43ef0`, each makes one queue. | `0x1400e153d` in the load step; first `0x1400e1881` | PROVEN | `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` |
| 32 | Interface | `0x1423bef40` | (o) | "Init UiCore", "Init Halo" (by its texts). | `0x1400e1542` in the load step | PROVEN | - |
| 33 | Scripts | `0x1407633e0` | (o) | Runs a `.lua` file; Run names `data/config/game/banana.lua`. | `0x1400e15fe` in the load step | PROVEN | - |
| 34 | Loop object | `0x1400e42f0` | loop constructor (o) | Class table `0x145054ac0`; +8 = the window job object; makes the jobs at +0x10 to +0x38 (rows 47 to 53). | `0x1400deaf5` in Run | PROVEN | - |
| 35 | Loop start | `0x1400e4620` | (o) | Makes queue 7 (`0x141c43ef0`), eight job queues with `0x1400c9920` (thread groups 6, 2, 3, 4, 5, 5, 5, 1 into loop+0x4c, +0x54, +0x50, +0x58, +0x60, +0x64, +0x5c, +0x68), queues the loop itself with `0x1400ca070` (`0x1400e4871`). Names of the thread groups: NOT FOUND as texts. | loop slot `0x145054ae8`, called at `0x1400deb05` in Run | PROVEN | - |

**Main loop**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 36 | The loop runs | `0x1400e4920` | (o) | Loop slot 7, calls row 37. If `[0x1462da2b0]` is set, Run takes another way through `0x141f646a0` with `0x1400edce0`: UNKNOWN. | loop slot `0x145054af8`, called at `0x1400dec6f` in Run | PROVEN | - |
| 37 | Scheduler | `0x1400c95e0` -> `0x1400cb840` -> `0x1400ca810` | `rdsdk::CScheduler::Run` (T) | The main thread takes jobs; `0x1400ca810` calls slot 2 of the job object (`0x1400ca838`). All "run" functions below are slot 2. | `0x1400e492b`; `0x1400c9650`; `0x1400cbc4b` | PROVEN | - |
| 38 | One pass of the loop | `0x1400e4940` | loop pass (o) | Game clock, decides whether a game tick is due, then rows 39 to 54. | loop slot `0x145054ad0` (slot 2) | PROVEN | "From batch-41" |
| 39 | Wait for the jobs of the last pass | `0x1400c9fe0` | wait for a queue (o) | Queues loop+0x54, +0x50, +0x58. | `0x1400e4c32`, `0x1400e4c41`, `0x1400e4c50` in the pass | PROVEN | - |
| 40 | Game clock | `0x1407241d0`; `0x140724510` | `rdgs::CGameClock::TryToStep` (o, from older notes) | Is a game tick due. | `0x1400e4fd8`; `0x1400e5084` in the pass | PROVEN | - |
| 41 | Sync point | `0x1400e54e0` | sync (o) | Rows 42 and 43, object slots 4, 5, 6, commits render queue 5. | `0x1400e5261` in the pass | PROVEN | - |
| 42 | Session loader step | `0x14072c710` | loader state step (o) | Jump table at `0x14072c7ce`; calls PublishSession (row 61) and commits render queues. Argument: `[[0x1462bc260]+0x2c8]`. | `0x1400e5bc6` in sync | PROVEN | `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` |
| 43 | Extra frame | `0x141c44be0`, `0x141c44880`, `0x1400e8640` | see rows 66, 67, 73 | Runs the queues, commits queue 0 and builds a whole frame inside the sync point (condition not read). | `0x1400e5c01`, `0x1400e5c0f`, `0x1400e5c28` in sync | PROVEN | - |
| 44 | Second part of the pass | `0x1400e6340` | (o) | Calls slots 7, 8, 9 of three objects; commits render queues 2, 3, 4, 6, 7. | `0x1400e5297` in the pass | PROVEN | - |
| 45 | Third part of the pass | `0x1400e71b0` | (o) | Argument: the job at loop+0x20. Not read further. | `0x1400e52ab` in the pass | PROVEN | - |
| 46 | Job: window and picture | `0x1400e8390` -> `0x1400e83b0` | window job (o) | Builds the frame, see rows 66 to 79. Object = loop+8. | slot `0x145054970`; `0x1400e8399`; queued at `0x1400e5368` (queue loop+0x4c) | PROVEN | "From batch-41" |
| 47 | Job at loop+0x18 | `0x1400e7c20` -> `0x1403db440` | (o) | Not read further. | slot `0x145054aa0`; `0x1400e7c29`; queued at `0x1400e5391` (queue +0x58) | PROVEN link | - |
| 48 | Job at loop+0x10 | `0x1400e6f50` | (o) | Calls slot 16, 17 and 18 of three objects. | slot `0x145054a70`; queued at `0x1400e53df` (queue +0x54), when not row 49 | PROVEN | - |
| 49 | Job at loop+0x28 | `0x1400e7e90` -> `0x1400e7c70` | (o) | Calls slot 12 of one object (`0x1400e7e26`). | slot `0x145054a10`; `0x1400e7eeb`; queued at the same `0x1400e53df` (queue +0x50), instead of row 48 | PROVEN | - |
| 50 | Job at loop+0x20 | `0x1400e7120` -> `0x1400e7900` | (o) | Calls slots 10 and 11 of two objects; queues its inner job (row 51) at `0x1400e7173`. | slot `0x145054a40`; `0x1400e7132`; queued at `0x1400e5411` (queue +0x50) | PROVEN | - |
| 51 | Inner job of row 50 | `0x1400e82c0` -> `0x1400e8090` | (o) | Not read further. | slot `0x1450549a0`; `0x1400e82c9`; queued at `0x1400e544a` | PROVEN link | - |
| 52 | Job at loop+0x30: game tick | `0x1400e40b0` -> `0x1400e40f0` | tick job (o) | Calls slots 13, 14, 15 of the objects it walks, with the byte job+9. That this is the game tick is INFERRED. | slot `0x145054b18`; `0x1400e40c6`; queued at `0x1400e5472` (queue +0x50) | PROVEN | - |
| 53 | Job at loop+0x38 | `0x1400e7f70` | (o) | Not read further. | slot `0x1450549d0`; queued at `0x1400e549c` (queue +0x60) | PROVEN link | - |
| 54 | The loop queues itself again | `0x1400ca070` | queue a job (o) | Puts the loop object into its own queue (loop+0x4c): the next pass. | `0x1400e54b6` in the pass | PROVEN | - |

**Loading a session and its islands**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 55 | Loader job made | `0x14072c4c0` | job constructor (o) | Class table `0x1450c5478`; the job is stored at session loader +0x2d0. | `0x1403605e2` in `0x140360460` | PROVEN | `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` ("Session loader job") |
| 56 | Loader step | `0x1403654e0` | loader slot 12 (o) | Calls rows 57, 60, 62 by the state of the job. That its caller is row 49 (slot 12 called at `0x1400e7e26`) is INFERRED from the slot number. | slot `0x1450bcfe0` of the loader table `0x1450bcf80` | PROVEN slot | same |
| 57 | Start | `0x14072d3b0`; `0x140730950` | `rdgs::CSessionLoaderJob::StartLoading` (T); `PrepareLoading` (T) | | `0x140365586` in `0x1403654e0`; `0x14072d72e` | PROVEN | same |
| 58 | The loading job | `0x140731c40` | `rdgs::CSessionLoaderJob::Execute` (T) | Run function of the job. Who queues it: UNKNOWN (no direct caller). | slot `0x1450c5488` | PROVEN slot | same ("Execute call order") |
| 59 | Template | `0x14072f8c0` | `rdgs::CSessionLoaderJob::LoadTemplate` (T) | | `0x14073282c` in Execute; also `0x14072e82c`, `0x14072f869` | PROVEN | same |
| 60 | Finish | `0x140731270`; `0x140731470` | `rdgs::CSessionLoaderJob::FinishLoading` (T); `InitAfterLoadComplete` (T) | | `0x140365577` in `0x1403654e0`; `0x1407312b8` | PROVEN | same |
| 61 | Publish | `0x14072cb60` | `rdgs::CSessionLoaderJob::PublishSession` (T) | | `0x14072cae7` in `0x14072c710` | PROVEN | same |
| 62 | Start the session | `0x140731980` | `rdgs::CSessionLoaderJob::StartSession` (T) | | `0x140365568` in `0x1403654e0` | PROVEN | same |
| 63 | Session, render side | `0x141c63200` | `ProcessSessionCreate` (o) | Render command SESSION_CREATE. | `0x141c4b566` in the dispatcher (row 74) | PROVEN | same ("Render opcode vocabulary") |
| 64 | Island, render side | `0x141c63b60` -> `0x141dbeb20` | `CSession::LoadIsland` (o; T inside: "Starting island loading ('{}')") | Render command SESSION_LOAD_ISLAND. | `0x141c4b7f3` in the dispatcher; `0x141c63bf4` | PROVEN | same ("Render-side session/island load") |
| 65 | Loading finished, render side | `0x141dbf970` | `DoFinalizeLoading` (o) | | `0x141c63ed7` in `0x141c63c20` | PROVEN | same |

**One picture**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 66 | Commit before the frame | `0x141c44880` | commit (o) | Window job: commits render queue 1, later queue 0 (`0x1400e8527`). | `0x1400e8512` in `0x1400e83b0` | PROVEN | `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` |
| 67 | Building the frame | `0x1400e8640`; `0x141c57bc0` | frame builder (o) | Posts the commands of one frame: rows 68 to 72; `0x141c57bc0` is called eleven times (first `0x1400e8674`). | `0x1400e851d` in the window job; also rows 43 and 80 | PROVEN | "Render loop", "From batch-41" |
| 68 | Settings of the frame | `0x141c42600` | apply frame settings (o) | | `0x1400e87ae` in the frame builder | PROVEN | "From batch-41" |
| 69 | Camera | `0x141c5ace0` | camera command (o) | | `0x1400e8890` in the frame builder | PROVEN | - |
| 70 | Begin of the frame is sent | `0x141c57c90` -> `0x141c5c930` | (o) | Posts the begin of the frame, or runs it at once. | `0x1400e88ac` in the frame builder; `0x141c57cfc` | PROVEN | - |
| 71 | BeginFrame, engine | `0x141c40ce0`; `0x141c40930` | `rd3d::CRenderEngine::BeginFrame` (T); `rd3d::CRenderEngine::TestDevice` (T) | Device test, managers and renderers begin the frame. No pass runs here. | `0x141c5c9e3` in `0x141c5c930`; `0x141c40d17` | PROVEN | section 2, "From batch-41" |
| 72 | End of the frame is sent | `0x141c54c40` | `CRenderInterface::EndFrame` (o) | Last call of the frame builder; the same function is the replay target of row 74. | `0x1400e89d0` in the frame builder | PROVEN | "From batch-41" |
| 73 | The commands are run | `0x141c44be0` -> `0x141c45f30` | queue tick, drain (o) | | `0x1400e8562` in the window job; `0x141c44daf` | PROVEN | `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` |
| 74 | Replay | `0x141c46150` | dispatcher (o) | 55876 bytes, one switch over the 339 render commands; calls row 70's `0x141c5c930` at `0x141c4643e` and row 72's `0x141c54c40` at `0x141c46456`. | `0x141c46070`, `0x141c460da` in the drain | PROVEN | "Every opcode", `runtime/ANNO1800-LOAD-SEQUENCE-MAP.md` |
| 75 | EndFrame, engine | `0x141c412f0` | `CRenderEngine::EndFrame` (o) | Managers and renderers end the frame, then rows 76 to 79. | `0x141c54de8` in `0x141c54c40` | PROVEN | "From batch-41" |
| 76 | Pass lists reset | `0x141c42b00` | (o) | | `0x141c414f6` in EndFrame | PROVEN | "From batch-41" |
| 77 | Drawing steps | `0x141c41f80` | pass graph entry (o) | Starts the jobs of the pass contexts (`0x1400ca070` at `0x141c4202c`) and waits for them. | `0x141c41520` in EndFrame | PROVEN | "From batch-41" |
| 78 | One pass list | `0x141c42170`; `0x141c423d0` | `ExecutePassList` (o) | Engine slot 2 in both class tables. | slots `0x1451f5648`, `0x1451f3fc8`, called at `0x141c4204f`; `0x141c420e3` | PROVEN | "From batch-41" |
| 79 | Present | device `[0x1462bc820]`, slot +0xb0 | present (o) | Which function the slot holds: UNKNOWN (device table not resolved here). | called at `0x141c41622` in EndFrame | PROVEN call, target UNKNOWN | "From batch-41" |

**Shutdown**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 80 | Shutdown | `0x1400e1970` | shutdown (o) | One last frame (`0x1400e8640` at `0x1400e19fa`), then deletes the game objects and the render interface. | `0x1400df06f` in Run | PROVEN | - |
| 81 | Loop object ends | `0x1400e4880`; `0x1400e4530` | (o) | Loop slot 6, then slot 0 deletes the loop. | slots `0x145054af0`, `0x145054ac0`, called at `0x1400e1af6`, `0x1400e1b0a` | PROVEN | - |

**Still UNKNOWN in this list (Anno 1800):** the way from the protected entry to `0x1443d5c28` (row 1); `0x140a6d1a0`
and `0x1400e1e10` (rows 8, 30); the other start path through `0x141f646a0` (row 36); names of the thread groups
(row 35); the condition of the extra frame (row 43); `0x1400e71b0` and the jobs of rows 47, 51, 53; who calls loader
slot 12 (row 56, INFERRED) and who queues `CSessionLoaderJob::Execute` (row 58); the function behind device slot
+0xb0 (row 79).

### Where to start looking for ... (Anno 1800)

| Looking for | Start at row |
|---|---|
| Program start, command line options | 3, 5, 10 |
| Archives, file index | 11 |
| Game data (assets.xml, templates, properties) | 12, 13 |
| Settings of the engine | 20, 22, 68 |
| Window, graphics device, DX11 or DX12 | 14, 15, 16, 21 |
| Managers and renderers of the engine | 23, 25, 71, 75 |
| Passes (drawing steps), their order and resources | 24, 26, 27, 28, 77, 78 |
| Shaders | 29 |
| Main loop, jobs, threads | 35 to 38, 46 to 54 |
| Game tick, game clock | 40, 52 |
| Loading a session, islands | 42, 55 to 65 |
| Camera | 69 |
| Render commands (who posts, who replays) | 17, 31, 66, 67, 73, 74 |
| Begin and end of a frame, present | 70 to 79 |
| Animation | 28 (resource names), 78 |
| Interface, scripts | 32, 33 |
| Shutdown | 80, 81 |

## 1. Layer model (what the exe calls what)

| Layer | Family (RTTI names, PROVEN by `rtti-class-names.tsv`) | Entry points | Feeds |
|---|---|---|---|
| Render engine `rd3d` | `rd3d::CDevice3D/11/12`, `rd3d::CCommandManager12`, `rd3d::CSession`, the 40 manager slots (§3), the render pass registry (§4) | `rd3d::CRenderEngine::Create` 0x141c3f7b0, `BeginFrame` 0x141c40ce0, `TestDevice` 0x141c40930 | GPU, every visual system |
| Game session `rdgs` | `rdgs::CGameSessionLoader`, `CSessionLoaderJob`, `rdgs::CAreaLoader`, the session managers (AIUnit, Path, Military, Quest, Incident, Participant, CameraSequence, Condition, GameEvent, MetaGame, Mod…), `rdgs::CAction*` (≈90 command classes), `rdgs::CEventRouter`, `CCommandCollect` | session load / tick | the world, the render engine's scene objects |
| Feedback/animation `rdlf` | `rdlf::CFeedbackElementContainer` | asset feedback definitions | animated props, walks, sequences |
| Network `rdnet` | `CBufferedSerializer`, `CConnectionTo`, `CSyncController`, `CUbiServicesController`, `CStormLogger` | session sync | commands/actions, saves |
| UI `rdui` | `rdui::CUiCore` | menus/HUD | — |
| Platform/services | `CBloombergInterface`, `CSoundInterfaceImpl`, `CrashAnalyser`, `Modio`, `nu::CNuggetsAPIImpl`, `CryptoPP`, `HttpXmlWriter`, `AttributeWriter` | boot/login | net, audio, crash reporting |

The game-data side of the map (extension → reader → consumer) stays in `ANNO1800-FILE-TYPE-ENGINE-MAP.md`; the
reader-gap census (`ANNO1800-READER-INVENTORY.md`) is the link to the C# reader.

## 2. Bootstrap and lifetime (render engine)

`rd3d::CRenderEngine::Create` 0x141c3f7b0..0x141c402da — PROVEN from the disassembly/HLIL:

1. `sub_141c40500(engine)` then `sub_141c402e0(&engine[1], config)` — engine state and its settings block.
2. `operator new(0x1b8)` → `sub_141c34cd0` = the `CEngineSettings` constructor (the same ctor the viewer runs as
   `EngineSettingsImage`); it reads `data/config/engine/enginesettings/default.xml`, or `extended.xml` when
   `engine+0xe5 & 2` is set (UTF-16 literals at 0x141c3f8ff path, PROVEN; the two literal addresses are the
   "…/enginesettings/default.xml" / "extended.xml" strings, water map §4.1).
3. `(*engine->vtable[5])(engine)` (call at `[arg1]+0x28`) — the concrete device/renderer init.
4. Further callees in the same body: `RenderPasses_Register` 0x141c389b0 (call 0x141c3fe79), the pass-I/O
   definitions `sub_141c398e0` (140 `DefineRenderPassIO` calls, §4), `Effect_Load` 0x141e9b9b0, `sub_141c37c30`,
   `sub_141c42600`, `sub_141cfdc80` (PROVEN call list).
5. `TestDevice` 0x141c40930 resets the device on demand; `BeginFrame` 0x141c40ce0..0x141c412b4 is the frame entry
   (called from `sub_141c5c930` 0x141c5c9e3 and `sub_141c612b0` 0x141c618de).

Device selection (PROVEN by the two manager factories):

**Render objects.** The engine object owns the render-object table: a vector at `engine+0x178..+0x180` and per-object
flag bytes at `engine+0x190` (PROVEN in the render-message handlers `sub_141c5fd90` OBJECT_SET_COLOR / `sub_141c5fde0`
and in `sub_141c5c930`, which resolves a render object through the same table). The handlers index the table by object
id, test the flag byte (bit 0x20 = dead, low bits = kind), then write the object's colour at `+0x9c` and clear flag bit
20 of `+0xb0`; `sub_141c5fde0` additionally lerps the colour over a time window from the game clock. The dispatcher
`sub_141c46150` (render interface, 0x153-entry jump table) is the entry for these messages and is called with the engine
as `rcx` (callers `sub_141c45f30` at 0x141c46070 / 0x141c460da).
- DX11 device factory `sub_141d1d0b0` (creates the ZIK-family managers; texture manager case 3 at 0x141d1d137).
- DX12 device factory `sub_141d378e0` (creates the ZEQ-family managers; texture manager case 3 at 0x141d37a44,
  size 0x540, vtable `ZEQ for ZIH`; PROVEN in `ANNO1800-MGR-TextureManager.md`).
- Both fall through to the common manager factory `sub_141c3dd70` for the API-independent managers (§3).

## 3. Manager registry: the engine's systems (PROVEN type ids)

The render engine owns a numbered manager registry. `sub_141d378e0` / `sub_141c3dd70` are one `switch` on a manager
type id: each case allocates the manager, runs its constructor, installs its vtable and stores it in a global.
40 type ids exist (0x00..0x27). Full table with constructor, object size and global instance:
**`ANNO1800-ENGINE-MANAGERS.tsv`**. The manager interface is the `ZJS` vtable family (create/release/reset/
per-frame/quality-change/shutdown slots); managers that also serve the resource loader implement `REZ` as a second
base (PROVEN: `CTextureManager` doc, `CConfigManager` bases `REZ, ZJS`).

Named so far (PROVEN by the constructor's own name string or by the class dossier; address = constructor):

| id | manager | ctor | bytes | global | evidence |
|---|---|---|---|---|---|
| 0x00 | `rd3d::CCommandManager12` | 0x141e52e50 | 0x5e0 | 0x1462bc608 | RTTI ZFM; rtti-class-names.tsv "rd3d::CCommandManager12" |
| 0x03 | `CTextureManager` (ZEQ/ZEH) | 0x141ebaf30 | 0x540 | 0x1462bc750 | ctor string "CTextureManager" (`ANNO1800-MGR-TextureManager.md` PROVEN) |
| 0x04 | `CShaderManager` (ZEP) | 0x141e97670 | 0x260 | 0x1462d7880 | ctor string "CShaderManager"; ctor also names "CShaderManager12" (PROVEN in the DX12 case) |
| 0x05 | `CMaterialManager` | 0x141e7a360 | 0xc0 | — | ctor string "CMaterialManager" |
| 0x06 | shared-constants/constant-buffer manager | 0x141e663e0 | 0x390 | 0x1462bc5f8 | ctor strings "Constants buffer", "Shared constants", "DECLARE_SHARED_TEXTURES"; class RTTI ZFV |
| 0x07 | `rd3d::CSession`-family object (name vote `CSessionManager`, class BACP) | case body | 0x30 | `g_WorldTerrainManagerHolder` | RTTI BACP; class-name vote INFERRED, BN global name and the vote disagree (open) |
| 0x08 | light singleton (`LightSingleton_ctor` 0x141e77c20) | 0x141e77c20 | 0x2f0 | `[0x1462bc798]` (readers in water map) | PROVEN by ctor name in the factory case |
| 0x09 | scene manager ("Default Scene") | 0x141e957a0 | 0x4e38 | — | ctor string "Default Scene"; class UNKNOWN |
| 0x0c | `CParticleManager` | 0x141e7f150 | 0x118 | — | ctor string "CParticleManager" |
| 0x0d | `CModelManager` | 0x141e7d1f0 | 0x120 | — | ctor string "CModelManager" |
| 0x0e | `CPropManager` | 0x141e8e870 | 0x83c0 | — | ctor string "CPropManager" |
| 0x0f | `CClothManager` | 0x141e504a0 | 0x148 | — | ctor string "CClothManager" |
| 0x10 | `CCollisionManager` | 0x141e52010 | 0x1e8 | — | ctor string "CCollisionManager" |
| 0x13 | `CConfigManager` (BADS) | 0x141e53930 | 0x4600 | — | ctor string "CConfigManager"; dossier `CConfigManager__BADS.md` PROVEN identity |
| 0x21 | underwater builder (BADL) | case body | 0x1e8 | 0x1462bc700 | RTTI BADL; water map §11.1 PROVEN (factory case 33, `underwater.xml` reader) |
| 0x22 | `CUndiscoveredManager` (BADK) | case body | 0x48 | 0x1462bc6f8 | RTTI BADK; rtti-class-names.tsv |
| 0x25 | `CPostEffectManager` | 0x141f0f3a0 | 0x360 | — | factory case named `CPostEffectManager_ctor`; class RTTI UNKNOWN |
| 0x23 | pool manager ("LowPolyDataPoolCS") | 0x141e70160 | 0x228 | — | ctor string; manager class UNKNOWN |

Unnamed ids (UNKNOWN, class code and global recorded in the TSV): 0x01, 0x02, 0x0a (BADV 0x1462bc808), 0x0b (BACU
0x1462bc770), 0x12 (BADB 0x1462bc7b8), 0x14, 0x15 (BADZ 0x1462bc828), 0x16 (BACV 0x1462bc730), 0x17, 0x18 (BADO
0x1462bc720), 0x19, 0x1a (BADQ 0x1462bc760), 0x1b, 0x1c (BADD 0x1462bc7b0), 0x1d (BACR 0x1462bc710), 0x1e, 0x1f
(BACX 0x1462bc7a0), 0x20, 0x24 (BADR 0x1462bc7d8), 0x26 (ZFW), 0x27.

Drive model: the manager interface's per-frame slot is called by the render engine each frame (PROVEN for the
**Manager hunt (how the remaining managers are found).** Three joins resolve a manager name to its RTTI class, all
evidence-based (tables in `ANNO1800-MANAGER-HUNT.tsv`):
1. *class attribution*: the name string's referencing function is a class member (dossier), a vtable slot, or a
   constructor that installs the class vtable (last vtable lea in its first 0x300 bytes);
2. *class-name hash table*: three switches map a 32-bit class-name hash to the name (`ANNO1800-CLASS-HASHES.tsv`, 103
   (hash, name) pairs; namer functions 0x1402ad140 with 48 names, 0x1402a4d80 with 41, 0x14120dfb0 with 19 - PROVEN
   from the `cmp eax, imm32` / name-lea blocks). **The hash function is CRC32 of the name string** (zlib crc32, no seed:
   all 103 pairs reproduced, `work/engine/scan/class_hash_identify.py`, PROVEN 2026-12-05), so the engine's class
   identity for save/network/messages is `crc32(class name)`. The same hash appears in the class's own methods, which
   attributes the name to that class;
3. the render-engine manager registry (above) for the rd3d managers.
Result 2026-12-05: the two joins resolve 169 of the 282 manager-like names; together with the earlier census
classes the union is **225 of 282 names (80 %) with a class owner**, and **35 names/classes were not in the earlier
census** (e.g. BEEW = CNewspaper/CNewspaperManager, GDM = CResearchManager, FWT = CExpedition, CJI =
CActionDelayedActions, CJP = CCameraControlFree, BCSX = CPropertyItemCrafter). The remaining 113 names split into 38
that the earlier census already resolved and **75 still UNKNOWN**: their names are not serialized-class hashes (the
CRC32 of ActionsManager, AdManager, BankManager, AreaFetchManager, ApplicationStateManager occurs nowhere in the data),
so the class registry cannot name them; they are script/manager-table names whose class needs another evidence path.

texture manager: ZIH slot 9 `0x141ebbe70` "per-frame update", slot 17 quality change `0x141ebc2b0`; the same slot
indices are shared by the ZJS interface family). Creation order is the device factory's case order; the global each
manager publishes is its reader contract for every other system.

## 4. Render pass system (the frame graph)

Pass registration `RenderPasses_Register` 0x141c389b0..0x141c39315 (called from `Create` at 0x141c3fe79) makes 90
registrations through `sub_141c3d9f0`; **`ANNO1800-RENDER-PASSES.tsv`** is the full generated list (pass type, render
queue, name). Each registration binds one *queue implementation* (from the objects at `engine+0x230`, one per render
queue) to one *pass type* (`engine+0x348`), storing an entry in the pass type's vector at `engine+0x318`
(PROVEN from the helper body):

```
engine+0x230  array of queue implementations      (vtable+0x80 creates the pass object)
engine+0x318  per-pass-type vector of {(u8 queue, pass object)}  (0x18-byte container, entries appended)
engine+0x348  vector of pass objects, indexed by pass type id
engine+0x350  end pointer of that vector
```

Pass types observed (PROVEN ids from the HLIL; meaning INFERRED from the composed names):

| pass type | composed of | meaning |
|---|---|---|
| 1 | Post Effects, Phoenix, GUI, ImGui, Post-GUI Post Effects, Copy Depth After Transparent, Copy SSR Source Targets | final / post / UI chain on the back buffer |
| 2 | Terrain, Decals before/after Streets, Streets, Debug, Models, Props, Cloth, Distance Cluster, Underwater, Physics, Opaque Ghost Effects, Sky (after opaque), Transparent Models before Water, Early Particles, Opaque Arrows, Copy Default | the scene (opaque + transparent parts) |
| 3 | Transparent Models/Props/Cloth/Physics/Light Volumes, Bind/Unbind ReadOnly Depth, Render Water Effects, Transparent Environment, Particles After Transparent, Ghost Transparent, Misc, Transparent Debug, BorderLine, Undiscovered, Light Lens-Flares, CloudLayer/Rain/Snow | forward transparent chain |
| 4..7 | the same seven stages (Terrain, CutOut, Cloth, Physics, Ghost, Model, Props) ×4 | the four shadow cascades (PROVEN four, loop at 0x141c38bf1; cascades INFERRED from the four ids and the per-cascade names) |
| 8 | Model, Prop, Terrain, Cloth, Particle Reflection | reflection map |
| 9 | Wave Particles | physical-wave particle map |
| 0xa | Model SSR (Z Pre-Pass), Model SSR, Inland Water SSR | screen-space reflection chain |
| 0xb | Terrain, Streets, Decals, CutOut, Model, Props (Z Pre-Pass) | z pre-pass |
| 0xd | SDSM Screen-Space Analysis | sun-shadow-mask analysis |
| 0xe | Dynamic vegetation generation | vegetation pass |
| 0x10 | Ocean water rendering | ocean |
| 0x12 | Water FFT simulation, Physical waves simulation, SSAO | compute passes |

Render queue ids (PROVEN constants, meaning from the names they appear with): 0 CutOut/Model, 1 Terrain, 2 Props,
3 Streets, 4 Decals, 5 Cloth, 7 SSAO, 8 Water (FFT/ocean), 9 Inland water, 0xa Particles, 0xb Sky, 0xc Copy/Post,
0xd GUI, 0xe Light volumes/lens flares, 0xf Debug, 0x10 Ghost, 0x11 Phoenix, 0x12 Physics, 0x13 BorderLine,
0x14 Arrows, 0x15 Clouds, 0x16 Underwater, 0x17 Undiscovered, 0x18 SDSM, 0x19 Distance cluster.

Pass I/O: `rd3d::CRenderEngine::DefineRenderPassIO` 0x141c3db80..0x141c3dcc5 appends one 0x40-byte entry
{16-byte key, arg4, resource-name pointer (arg7), id (arg8)} to the pass object's interface vector at
`pass+0xd8` (end `+0xe0`). The body first scans the vector for an equal key but does not branch on the result (a
duplicate is not rejected in this build); args 5/6 are copied into a stack debug structure only.
140 declarations exist, all from `sub_141c398e0`; the resource names are the
engine's render-target/buffer contract (**`ANNO1800-RENDER-PASS-IO.tsv`**, e.g. `defaultColor`, `defaultDepth`,
`modelMatrices`, `clothSimVertexSB`, `particlePerConfigData`, `modelGpuCullInput[i]`,
`modelGpuCullInputDrawArgs[i]`, `shadowMapDepth`). This table is the pass graph's resource interface: it names what a
pass consumes/produces and in which slot, and is the authoritative list for the reader's pass binding order.

## 5. Resource pipeline (file → data → GPU)

Classes carrying the pipeline (RTTI names PROVEN; per-class detail in the dossiers):

| Stage | Classes / entry points | Notes |
|---|---|---|
| File system / archives | `File`, `Data`, `FileData` (RTTI names; `FileData::GetBinaryData`, `Data::IsIncludedForSubType`), `IFileWatcher`, `GameFileWatchManager` | the viewer's `IslandEditor.Formats.Archive` mirrors this stage; archive index in `work/engine/scan/rda-index.tsv` |
| Config/property system | `CConfigManager` 0x141e53930 (BADS, 0x4600 bytes, 234 field offsets, 60 embedded objects) | owns the property readers/serializer set and the critical section named `CConfigManager::m_pPropertyCriticalSection`; the `.cfg/.prp/.rdp/.ifo` readers resolve through it |
| Resource loader | `REZ` interface (second base of `CConfigManager`, `CTextureManager`); texture manager's load queue `+0x160`/`+0xf8` (PROVEN) | asynchronous load + placement into GPU resources |
| Textures | `CTextureManager` (ZEQ) | quality suffix rewrite `%ls_%u.dds`, atlas array, streaming budget, named targets; `ANNO1800-MGR-TextureManager.md` |
| Shaders/effects | `CShaderManager` (ZEP) + `Effect_Load` 0x141e9b9b0, `CShaderManager12` case 4 | `.fxo` compiled effects; the viewer's `ShippedPipelines`/`EngineEffectLookup` consume the same `.fxo` |
| Materials | `CMaterialManager` 0x141e7a360 | material records; `sub_141ec99b0` material reader is the template check (water map) |
| Models | `CModelManager` 0x141e7d1f0 | `.rdm`/`.bfg`/`.fbx` resolver chain |
| Props | `CPropManager` 0x141e8e870 (0x83c0 bytes) | prop configs and instancing |
| Particles | `CParticleManager` 0x141e7f150 | `.rdp` bake, particle instances (water map §9) |
| Cloth | `CClothManager` 0x141e504a0 | `.fc` sim vertices (`ANNO1800-CLOTH` in the 117 folder for the twin) |
| Collision | `CCollisionManager` 0x141e52010 | physics shadow consumers |
| Post effects | `CPostEffectManager` 0x360 | default.pfx chain |
| Terrain/world | terrain manager object (id 7, `g_WorldTerrainManagerHolder`), `rd3d::CTerrainIsland` (0x141dd6890 serializer), island transform `IslandTransform_Build` 0x141dea7c0 | water map §5 / §2.5 |

## 6. Session/world layer (`rdgs`)

Session load: `rdgs::CGameSessionLoader`, `rdgs::CSessionLoaderJob`, `rdgs::CAreaLoader` (RTTI names PROVEN).
Session managers (all `rdgs::`): AIUnit, AreaTransporter, CameraSequence, Condition, GameEvent, MetaGame,
MetaGameObject, Military, Mod, Participant, Path, Quest, SessionMessage, SessionParticipant, Undiscovered (rd3d),
FirstPartyUnlock, Incident, LoadingPier, TradeRoute… (manager dossiers `research/anno1800/engine/managers/dossiers/*.md`; per-class
functional status in the ledger). Commands/actions: `rdgs::CAction*` ≈90 classes, registered by name in the
command-name table at 0x1452bfa18 (PROVEN: array of `char*`, e.g. "MoveRiverLevel" at 0x1452bc978 pointed to from
0x1452bfa68) and collected by `rdgs::CCommandCollect`/`CCommandManager`-family; the event path is
`rdgs::CEventRouter`. Gameplay-state → renderer messages go through the render-interface dispatcher
`sub_141c46150` (0x153-entry jump table; `ANNO1800-RENDER-MESSAGES.tsv`).
**Script bindings (Lua).** The engine registers its script-visible methods into Lua with a name + code-pointer +
arg-type pattern (e.g. the known `River.SetMoveRiverLevel` registration at 0x1412416e3: `lea rax,[0x141b851c0]`,
store to a stack struct, `lea rdx,["SetMoveRiverLevel"]`, call the binder). The pattern is recovered for the whole exe
by `tools/re-scan/tables/lua_bindings.py`: **2,387 distinct (method, function) bindings** in 2,750 registration sites
(`work/engine/scan/lua-bindings.tsv`), validated on the known binding; the table is the script-facing API of the engine
and the input of the database annotation pass `tools/binja/bridge/apply_lua_bindings.py` (`lua_<Name>` symbols + binding
comments). Binder helpers observed: 0x1412ec0b0, 0x14128fd30, 0x1412f9280, 0x1412f9360 (PROVEN call sites, role
INFERRED from the argument layout).
Game data: `gamedata.data` (`SessionSettings`, `TerrainManager`, `WorldManager`, `AreaManagerData` sections),
`.a7m/.a7t` island containers, `.a7minfo/.a7tinfo` (region, map size, placement grid) — reader map in
`ANNO1800-FILE-TYPE-ENGINE-MAP.md`.

**Hash-keyed message dispatch.** `sub_1402aa9b0` (0x2700 bytes; callers `sub_1402a87a0` and
`rdgs::CAbstractMessageTimer::ExecuteTimeEvents`) dispatches a message object by two 32-bit hashes stored at `+4`/`+8`:
the first is a **class-name hash** (the same values as `ANNO1800-CLASS-HASHES.tsv`), the second a message hash, and each
pair calls a handler (`sub_14152d7a0` etc.). 219 `(class hash, message hash) -> handler` triples are recovered in
`ANNO1800-CLASS-DISPATCH.tsv` (22 class hashes, 19 named). **Both values are CRC32 class-name hashes**: matching
each hash against the CRC32 of every printable string in the exe names 19 of the 22 class hashes (e.g.
`0xbdc23047 = CTradeContractManager`, `0x4ba2745b = CPauseManager`, `0xafe4f1b9 = CCorporationDlcUpgradeManager`) and
37 of the 219 message hashes, i.e. the pair is (owner class, payload class).
The extraction is from the decompiled nested equality tree; where one message hash appears with two handlers the nesting
is flattened and the second attribution is INFERRED.
**Island data coverage** (population audit, 301 bundles): every bundle and both FileDB documents parse (0
failures); of 408 distinct gamedata/rd3d paths the engine reads 407 and the viewer 144, and the 264 unread paths
are grouped with their engine readers in `ANNO1800-ISLAND-DATA-MAP.md` (largest: the ambient-mood grid
1.88M values, the gameplay area/spawn grids 173k, the street network 100k, animal herds 29k, the editor camera
states 25k - the only unread group that changes the frame). Table: `ANNO1800-ISLAND-PATHS.tsv`.

## 7. Cross-layer flows (the pipelines the reader must reproduce)

1. **Boot → renderer**: `Create` → `CEngineSettings` (engine.ini/quality) → device factory (DX11/DX12) → manager
   registry → `RenderPasses_Register` → `DefineRenderPassIO` → `Effect_Load` → frame loop `BeginFrame`.
2. **Data → GPU**: archive `File/Data/FileData` → `CConfigManager` property readers → manager create
   (texture/shader/material/model/prop/particle/cloth) → resource loader (`REZ`) → named GPU resource registered in
   the manager's map → pass I/O slot (`DefineRenderPassIO` name) → pass draw.
3. **Session → render**: `.a7m/.a7t` + `gamedata.data` → session load (`CGameSessionLoader`) → area/object creation
   → render object table (`+0x178` vector/`+0x190` flags, PROVEN in `sub_141c5fd90`/`sub_141c5c930`) →
   OBJECT_* render messages → manager render objects → pass execution.
4. **Gameplay → visual state**: commands/actions (`CAction*`, `CCommandCollect`) + `CEventRouter` → render messages
   (dispatcher 0x141c46150) → object colour/visibility/state (e.g. OBJECT_SET_COLOR → render object +0x9c).

## 7b. Naming evidence in the database (2026-12-05)

What the BinaryView's names rest on, and what is automated (all scripts in `tools/binja/`, how-to in its README):

| evidence | mechanism | functions named |
|---|---|---|
| PE imports, WARP library matcher | Binary Ninja built-in | 2,370 library functions |
| engine's own `__FUNCTION__` strings (3,161 distinct) | `names_from_strings.py` (user symbols; class names → comments) | 1,212 + 1,160 class comments |
| RTTI vtable membership | offline proposal `work/engine/scan/vtable_slot_names.py`, applied by `apply_vtable_names.py` | **41,917 `<Class>::vfuncN`** (1,543 resolved-class + 40,374 code-qualified); 42,107 candidates total |
| Lua method registrations | `tools/re-scan/tables/lua_bindings.py`, applied by `apply_lua_bindings.py` | 2,377 `lua_<Name>` + comments |
| signature matching (future builds, Anno 117) | SigKit `.sig` generated from this database | not generated yet |
| function → source file (`__FILE__` args) | `names_from_strings.py` | 4,683 functions mapped to `D:\Projects\Anno7\Source\…` |

Named functions in the database after these passes: **51,155 non-thunk names of 358,885 functions** (14 %; the rest
have no name evidence and are identified by decoding; the architecture map and ledger cite their addresses).

## 8. Coverage and open work (see the ledger for per-system status)

- Render engine manager registry: ids and constructors PROVEN for all 40 slots. **Names**: 9 managers bind their own
  name string in the constructor (0x03 CTextureManager, 0x04 CShaderManager, 0x05 CMaterialManager, 0x0c
  CParticleManager, 0x0d CModelManager, 0x0e CPropManager, 0x0f CClothManager, 0x10 CCollisionManager, 0x13
  CConfigManager); 2 are named by RTTI/dossier (0x00 rd3d::CCommandManager12 = ZFM, 0x22 rd3d::CUndiscoveredManager =
  BADK); 6 are named by role only (0x07 terrain/session holder - name disputed, 0x08 light singleton, 0x09 scene
  "Default Scene", 0x21 underwater builder BADL, 0x23 pool manager, 0x25 post-effect manager). 23 ids are UNKNOWN.
- Pass system: registration list (90) and I/O declarations (140) PROVEN; the per-pass *draw* code and the exact
  resource types/sizes per I/O entry are the next step (the I/O entry's a/b/c fields need decoding against the
  device's resource descriptors).
- Manager lifecycles: only TextureManager has a functional reconstruction so far; the other 16 named managers and
  the 22 unnamed ids need their per-frame slot, owned resources and data cross-reference (the FUNCTIONAL-BRIEF
  format).
- Session layer (`rdgs`): class inventory known; loaders/commands/events are decoded only where a subsystem map
  already covers them (islands, water, ambient, feedback, animation).
- Island data: 301/301 bundles parse; 144 of 408 paths have a viewer reader, 407 have an exe reader
  (`ANNO1800-ISLAND-DATA-MAP.md`). The editor camera states are read since 2026-12-05 (`IslandCameraStates`);
  the largest remaining render-side unknown is the street network (`WorldManager/StreetMap`).
- Anno 117: separate map, not started in this file (see `docs/anno117/engine/`; the 117 exe is packed, its data VAs
  are not BN VAs — correction commit 418000d).

## 9. Migrated findings (from Old docs)

Facts moved here from the retired `Old docs/` tree by the docs migration (`work/engine/docs-migration/extract/batch-*.md`).
Every line keeps its original evidence label and `src:` citation; old-doc labels such as LEAD/SUSPECT are leads to confirm in
the exe, not proof (AGENTS.md 3). Lines marked *(addresses also in §1-8)* cite only addresses the sections above already use:
they add the old-doc source as extra evidence. Where an old fact contradicts §1-8, §1-8 stands and the old statement is
kept under a **Conflicting leads (from Old docs)** note.

### From batch-00

#### Leads named in old doc titles/status cells (pointers into old corpus, each to be confirmed in exe)
- EndFrame chain at `0x141c56340` and the real GPU submit path (RD3D) — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:159
- Pass object 0; `engine+0x300` bit 0; `+0x360` pass membership; dead pass ids; pass 16 — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:163
- `cbPerFrame` filled by `0x141e678a0` (incl. post-effect tail) — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:234,247
- Session-loader job drives `FUN_1411762d0` — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:290
- Technique sets/pass contract: "contract PROVEN from the binary", five frame phases — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:306
- RD3D vtables list (CRenderEngine, CEngineSettings, renderers, managers); `rd3d::CShaderManager12` vtable and DX12 shader-load path — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:403,409
- Input-action id->name->ordinal table, 299 entries, shape proven at instruction level per old doc — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:268
- Python 3.5 binding surface: six module initialisers; `uiscenes` short names, `TextSources` property owners — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:280-282
- `CToolOneManager` live-state record stream and `/uset9export`; five items UNKNOWN — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:314
- Per-thread command queue class and drain (island load path) — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:368
- Shadow partition builder (SDSM default path) decoded "in progress" — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:302
- Participant id extension to 65,535 runtime patch, "live-verified at memory level" — [SUSPECT (capture)] — src: Old docs/INDEX.md:842

### From batch-01

#### Renderer core / frame
- `cbPerFrame` fill function at `0x141e678a0`, mapped field by field onto `constants.fxh` (orig. ANNO1800-CBPERFRAME-FILL.md) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:69
- **Conflicting leads (from Old docs)** — §8 states the registration list has 90 entries (PROVEN); old doc said: The render-pass registration table has 70 entries (orig. ENGINE-PASS-INVENTORY.md) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:76
- EndFrame chain is at `0x141c56340`, and the real D3D12 GPU submit path goes through it (AGENT-ENDFRAME / AGENT-SUBMIT) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:213
- Pass object 0 is gated by engine+0x300 bit 0. Pass membership is at +0x360. The dossier also covers dead pass ids and pass 16 (AGENT-PASS0) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:217
- Engine pass contract (technique sets `frame.setup` / `opaque` / `post`) (ENGINE-TECHNIQUE-SETS) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:84
- The post path substitutes four post-effect values with identity (ENGINE-POST-CONSTANTS) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:78
- `cExposureBuffer[0]` is derived by eye adaptation. `cLgtAmbient`/`cLgtDiffuse` production is in ENGINE-LIGHTING — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:74-75
- `engine.ini` render keys map to reader functions and the fields they fill (RD3D-CONFIG-KEYS) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:234
- Logger class is `rdsdk::CLogger` (levels, channels, file naming, console) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:59
- Tool-one live state: `CToolOneManager`, the record stream and `/uset9export` — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:64
- `.text1` section is about 320 MB of code, of which about 10% was analysed (TEXT1-COVERAGE) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:239
#### Performance / job system
- The old PERFORMANCE set holds a function/offset map of the job system, frame, LOD and culling ("Anno 1800 — confirmed map", ENGINE-PERFORMANCE-WHERE). It also has an index of eight decompiled dumps and an engine source tree rebuilt from path strings (ENGINE-PERFORMANCE-DECOMPILED). Its §4.4 findings were flagged as a merge risk — [LEAD (old doc, unconfirmed)] — src: Old docs/LAYOUT-PLAN.md:692-706
- Anno 117 uses a Jolt scheduler (confirmed 2026-11-13 per old doc). This belongs to 117 and goes to research/anno117 — [LEAD (old doc, unconfirmed)] — src: Old docs/LAYOUT-PLAN.md:698
#### Shaders
- The per-effect `#define` table location is in SHADER-DEFINE-TABLE. The defines `terrain.fx` is compiled with are in TERRAIN-DEFINES-RE. `.fxo` declares render targets but not their formats (FXO-RENDER-TARGETS) — [LEAD (old doc, unconfirmed)] — src: Old docs/README.md:87,89,225

### From batch-07

#### Executable identity
- `Bin\Win64\Anno1800.exe` 430,808,600 B, image base 0x140000000, entry 0x159a40020; sha256 c323fd6b…50da1e7 — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:22-23; Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:17
- Sections: .text RVA 0x1000 size 0x4ec8000; .xtext RVA 0x4ec9000 size 0xf8b400 (not executable, strings + vtables); .rdata 0x5e55000 size 0x43f600; .sxdata 0x64d4000; .sdata 0x6808000 size 0x24800; .text1 0x682d000 size 0x131fc600 (protected code); .data2 0x19a2a000 size 0xe600; .data 0x19a52000 size 0x333200; .pdata (data dir 3) RVA 0x19a52000 size 0x3330c0 = 279,568 RUNTIME_FUNCTION — [CONFIRMED (bytes)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:248-255
- .rdata RVA differs from file offset by 0xA00 — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:155
- Engine name is RD3D (`Anvil` 0 occurrences); source tree literal `D:\Projects\Anno7\Source\Components\...` — [CONFIRMED (strings)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1221; Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:419
- Tool caveat: pe_vtable.py hits in .pdata (e.g. VA 0x159a56af4 = .pdata entry 1599) are not vtables — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:309-311
#### Log-string leads (2026-11-07)
- `rdsdk::CInOutBinary::ReadFromFile` 0x145050dd8 (source InOutBinary.cpp 0x145050e00 line 0x813); `CResourceHandler::LoadResourceDirectImpl` 0x1452a1048; `CEXRLoader::Load` 0x1452a6580; `rd3d::CTerrainIsland::SerializeBinary` 0x1452014f8 (confirmed); `rd3d::CSession::LoadIsland` 0x1452010a8; `halo::CSceneLoader::LoadSceneInternal` 0x1454c4d40/0x1454c4de0; `rdgs::CGameObjectMapSerializer::LoadBinaryAdd` 0x145112590 (confirmed); `CGameSessionLoader::LoadGameSessionInternal` 0x1450c5d60; `CMetaGameObjectManager::SerializeBinary` 0x1450f76b0; `CGUIDVariation::LoadFcFile` 0x145112930; `CGameToolOneDataHelper::LoadScenario`/`LoadScenarioFinalize` 0x1450ff2a0/0x1450ff268; `CPostSequenceCompiler::ParseDefinesString` 0x14520f618; `rdnet::CBufferedSerializer::Read` 0x145057bd0 — [LEAD (old doc, unconfirmed) except where marked confirmed] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1206-1215
- In-exe tool strings: CToolOneManager 0x145077d30 (SetVariable 0x1450c9c18, property 0x14516ab80), CToolOneManagerTextSource 0x145167ee8/0x145153148, CGameToolOneDataHelper 0x1450fef18, Scenario3_Editor 0x14506df50/0x14506d79c, EditorObject 0x1450d6218, AddToEditorObjectGrid 0x1452f3258, IncludeEditorObjects 0x1450feb18, EditorSavedCameraStates 0x1450e0eb8, EditorChunkID 0x14510d938, EditorFlag 0x14510d948, OpenBuildTools 0x145079580, ToggleBuildToolMode 0x145079de8, CTradeRoutesEditorObject 0x1453e4e58, CSessionTransferEditorObject 0x145443db8, Phoenix::Tools 0x14504e7d8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1215-1220
#### Old subsystem index (navigation only)
- Old consolidated set of 25 subsystem docs (01..25) plus live docs `readers/ENGINE-READERS-CATALOG.md`, `readers/MAINDATA-CENSUS-2026-11-27.md`, `engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md`, `scene/GENERATED-PROP-PLACEMENT-2026-11-27.md` are the primary sources referenced by this batch (not in this batch) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-00-INDEX.md:13-45

### From batch-08

#### Render-pass graph (compact)
- CRenderEngine::Create 0x141c3f7b0 -> FUN_141c37c30 (26 renderers) -> FUN_141c389b0 (70 AddRenderPass via FUN_141c3d9f0; 91 after 4x shadow) -> FUN_141c398e0 (75 global targets, 149 DefineRenderPassIO); CRenderEngine ctor 0x141c376e0 (0x410) — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1448-1450,1327-1328
- Pass list with passId/material and callbacks; phases 1 post, 2 opaque, 3 transparent, 4-7 shadow, 8 reflection, 9 wave particles, 0xa SSR, 0xb Z pre-pass, 0xd SDSM, 0xe vegetation, 0x10 ocean, 0x12 compute; forward renderer with Z pre-pass — [PROVEN] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1450-1470
- DefineRenderPassIO record layout (0x40 B; a4/a5/a6, target name, func literal, line); arg5 not the format; 16-byte descriptor NOT FOUND; 75 targets listed; records per pass — [PROVEN / NOT FOUND] — src: Old docs/anno1800/ANNO1800-06-SHADERS-FXO.md:1472-1495

### From batch-09


#### `CEngineSettings+0x90` view-distance squares
- `FUN_141c72190` fills one 22-float tier record at `CEngineSettings+0x90` and squares: `ViewDistance` +0x90 -> +0x94 (`0x141c723e2`/`0x141c723e7 MULSS`/`0x141c723eb`), `ObjectViewDistance` +0x98 -> +0x9c, `ClusterStartDistance` +0xa0 -> +0xa4, `ClusterViewDistance` +0xa8 -> +0xac, `LOD0..LOD4` +0xc0..+0xd0 -> +0xd4..+0xe4 (`0x141c7241f..0x141c72469`); read sites `0x141c721b8`, `0x141c721cb`, `0x141c721de`, `0x141c721f4`, `0x141c72207`, `0x141c7221a`, `0x141c7222d`, `0x141c72240`, `0x141c72252` — [PROVEN] — src: 07:463-467
- Not squared: +0xb4 `DClusterCacheSizeFactor`, +0xb8 `MinimumObjectSizeInPixels`, +0xbc `PropFadeDistanceMultiplier` — [PROVEN] — src: 07:468-469
- Gate `0x141c723d5 CMP byte [RDI+0x91],0` / `0x141c723dc JZ 0x141c7246f`; +0x91 is read/write direction (`FUN_140090960`: ==0 -> `FUN_14008b120` writes name via stream `doc+0x138`, `FUN_14008bb90` formats with `FUN_140050d00(&str, DAT_14504cbd0,...)`; !=0 -> `FUN_1443f3c8c` strtod); squares recomputed on every load for all five tiers (`FUN_141c352e0`, `0x141c35339 MOV R12D,5`, call `0x141c35416`) — [PROVEN] (C9 corrects "stale-square quirk") — src: 07:469-473, 07:4768
- Consumers read squares: `0x141da6dbf MOVSS XMM6,[RAX+0x9c]` / `0x141da6dc7 DIVSS XMM6,[RAX+0xbc]`; `0x141e50380` (vs +0xd4 and +0x9c, `fVar7 - 10000.0`) — [PROVEN] — src: 07:473-474
- Island path does not touch singleton `DAT_1462bc5e8`; constructor `FUN_141c720f0` (from `FUN_141c34cd0`, called `0x141c3f810` in `rd3d::CRenderEngine::Create` `0x141c3f7b0`) writes consistent pairs (800.0f/640000.0f `0x44480000`/`0x491c4000`, 800/640000, 200/40000, 800/640000, LOD 20/60/140/200/400 with squares 400/3600/19600/40000/160000) — values are code constants of the constructor, read at run time, never typed — [PROVEN] — src: 07:474-478
- Scan: all 144 refs to `0x1462bc5e8`, 14-instruction windows, 17 store-shaped hits all elsewhere; not performed: emulation, `.text` MULSS->MOVSS scan outside windows — [PROVEN (scan) / not performed] — src: 07:478-479, 07:500-502

#### Exe identity and misc engine facts
- Steam build `Anno1800.exe` 430,808,600 bytes, image base `0x140000000`, image `0x140000000-0x15a056920`, entry `0x159a40020`, sha256 `c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7`; PE TimeDateStamp 2024-11-11 — [PROVEN] — src: 07:28-29, 07:4142-4143, 07:4700-4701, 07:4400
- Log category registrar `0x140440d90` (NUGGETS at `0x14033f155`, also SYSTEM, FILESYSTEM, ASSERTS, RENDERER, PATHPLANNER, TEXTENGINE, SOUNDENGINE) — [PROVEN] — src: 07:231-232
- `.pdata` has 279,568 `RUNTIME_FUNCTION` entries; data refs in `.pdata` are exception-table entries, not vtable slots (e.g. `0x159ae1844` #48,987; `0x159b2b8b4` #74,255) — [PROVEN] — src: 07:4177, 07:337-340
- Exe strings: `startSequence`, `startSequenceByAsset`, `startIslandSequence`, `recordCameraSequence`, `forceSequenceCamera`, `OnCameraSequenceEnd`, `CameraSequenceEventIdentifier`, `cameraSequenceID`, `MyCameraSequenceID`, `MaterialSetFileName`; `Lua 5.3` string present — [MEASURED (byte scan)] — src: 07:1138-1142
- ASCII scan of exe for `terrain.fx` returned 0 although another doc records it at `0x1451f5d18` — effect paths not contiguous ASCII — [CONTRADICTION recorded: scan 0 vs LEAD `0x1451f5d18`] — src: 07:1116-1118

#### RTTI class naming by named vtable slots
- RTTI class names are four-letter codes (`.?AVZED`); 237 vtables hold at least one named slot; 49 with one owner of 2+ votes; 188 single-vote candidates (175 of 237 single-vote per Limits — internal inconsistency recorded) — [INFERRED (vote method)] — src: 07:4604-4617, 07:4689
- Strong mappings: `VIS` `0x145149380` rdgs::CLogisticNode 7/7; `RSN` `0x14514bdb0` CLogisticNode 7/7; `SQR` `0x14510a298` rdgs::CEventRouter 6/6; `RSY` `0x1450f4048`, `SJQ` `0x145106cc0`, `VIS` `0x145149258`, `RSO` `0x14514b960`, `RSN` `0x14514bc88`, `SJV` `0x14514bff0` CLogisticNode 4/4; `EAQ` `0x14514b7c0` rdgs::CTrain 3/3; `ZFP` `0x1451f3b70` rd3d::CDevice3D12 3/3; `VHU` `0x1451484d8` CPropertyMonument 2/4; `SEV` `0x145104c80` IIncident 2/3; `BAEM` `0x1452a0610` CBloombergInterface 2/3; `0x1454a1598` ConnectionManager::FileConnection 2/3; `RFB` `0x1450ebe18` rdgs::CCameraSequenceManager 2/2; `RHV` `0x1450ec620` rdgs::CAIUnitManager; `RTN` `0x1450ee7e0`, `RTV` `0x1450fb4a8`, `RYH` `0x1450fb510` CTriggerDescription; `RVR` `0x1450f3ab8` CMetaGameObjectManager; `SEW`/`SEM`/`SEU`/`SEN` IIncident; `TZJ` `0x145115ac8` CPropertyResidence7; `TZF` `0x1451180d8`, `CZG` `0x145122638` CPropertyFactory7; `VIF` `0x145149a10` CPropertyIncidentResolver; `EAP` `0x14514b7f8` CTransporter; `ZDX` `0x1451ec688` rd3d::CDevice3D; `ZHY` `0x1451f2af8` rd3d::CGUIFontWin; `ZFT` `0x1451f32b0` rd3d::CPermanentGPUDescriptorPool12; `ZFM` `0x1451f34e0` rd3d::CCommandManager12; `ZFN` `0x1451f3d10` rd3d::CCommandContext12 (INFERRED; the voted pool name was inlined from TransientGPUDescriptorPool12.inl); `ZJA` `0x1451f5210` rd3d::CDevice3D11; `ZRC` `0x1452069c0` nu::CNuggetsAPIImpl; `BRCL` CAkIOHookBlockingImpl; `BREY`/`BRIP` MarkerVariableLengthWriter; `BREZ` HttpVariableLengthWriter; `BRHZ` CrashAnalyser (full list incl. other CLogisticNode vtables) — [INFERRED (named-slot votes; base-class slots can dominate)] — src: 07:4621-4670, 07:4685-4689
- Data: `research/anno1800/old-docs/engine/engine-vtable-names.tsv` (columns class_code, vtable, slots, named_slots, semantic_name, owner_votes, evidence) — [LEAD (data file)] — src: 07:4693

### From batch-10

#### Process startup chain
- PE entry 0x159a40020 (section .xtls); stub runs a relocation loop then jmp 0x159a3f000 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:60
- Protected entry body 0x159a3f000 is obfuscated/VM-style; decompiler reduces it to LOCK/UNLOCK + unreachable blocks; not analysable without unpacking — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:61
- Game main 0x14004ddb0 reads __argc/__argv (0x1443e9718, 0x1443e9720), scans tokens, calls 0x1400de180 at 0x14004de53; identified as main without a CRT edge (0 E8 callers, 0 absolute pointers) — [INFERRED] (looked up again 2026-12-27: the call stands at 0x14004de78, and the C runtime calls main at 0x1443d5bb5 in 0x1443d5ab4: PROVEN, rows 2 to 5 of "The whole run" near the top) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:62
- Game init 0x1400de180 (4,431 B) calls 0x1400e12e0 at 0x1400de9cf — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:63
- Load step 0x1400e12e0 (1,188 B) calls boot 0x1400e0db0 at 0x1400e1387 (ordinary call) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:64
- Boot 0x1400e0db0 (0x1400e0db0–0x1400e12d1, 1,313 B): 0x1400e0e0d lea rdx,[0x1450551f8] → 0x1400e0e18 call 0x140051850 (wstring) → 0x1400e0e29 call 0x14007d2a0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:65
- Function names like boot_load_filedb_and_config are SourceType.AI annotations, not evidence — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:69-70
- Binary Ninja inline string hints wrong here: BN shows 0x145051040 as properties.xml and 0x145052520 as templates.xml; real operands 0x145055280 / 0x145055220 (disp32 is the evidence). Same failure class as PyInit_TextSources, PyInit_Anno6, data_1462bc7b8 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:72-75
- BN Pseudo-C loses the rsi base in VFS_Open (sub_1400822d0(nullptr,…) is 0x14008076a mov rcx,rsi): never read a global-dependent call site from Pseudo-C alone — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:237-239
#### Sections and globals
- .text1: CODE|EXECUTE|READ|WRITE, RVA 0x682d000, virtualSize 0x131fc5c5, rawSize 0x131fc600 at file offset 0x62b7a00 (~320 MB); virtualSize 0x3b smaller is ordinary last-page case — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:280-282
- Entropy (64 KB samples): .text 6.06–6.54 bits/byte; .text1 6.72–6.84 uniform; .xtext 2.58–5.26 — obfuscated code, not encrypted — [INFERRED] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:282-284
- 0x159733930 (RVA 0x19733930) interns "NORMAL" via 0x144893e90, uses constant data_149ae98fa ^ 0xd0013e38, calls j_sub_1596c4860: .text1 reached through thunks — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:284-285
- No .pdata section: exception directory (RVA 0x19a52000, size 0x3330c0, 279,568 RUNTIME_FUNCTIONs) is the .data section; a 4-byte RVA there is a Begin field — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:286-287
- Binary stores function pointers as RVAs (call qword [data_144ec95d8] holds 0x5e516a2); RVA scans for 0x14007e480, 0x14007ee90, 0x14007c870, 0x14009f700, 0x1400757a0 hit only .pdata Begin fields — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:287-290
- Mutable globals live in .rdata (CODE|READ|WRITE, virtualSize 0x67f000 > rawSize 0x43f600, ~2.3 MB BSS tail): VFS 0x1462bc1b8 (.rdata+0x4671b8), engine 0x1462d7748, active engine 0x1462d7888, inland water 0x1462bc7b0; constants opcode names 0x1451f0d10 (.xtext+0x327d10), vertex formats 0x145f24520 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:291-295
#### Symbol recovery / Ghidra state (2026-11-08)
- 794 named IAT entries (CreateFileW, GetFileAttributesW, MapViewOfFile); 28,122 RTTI .?AV records with randomised names (.?AVBAB …) — zero class names — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:299-300
- 34 behavioural names applied (NameProven.java, SourceType.AI): main, game_init, game_load_step, boot_load_filedb_and_config, CFileTree_Load, CFileTree_ReadSections, CArchive_ReadDirectory, CArchive_Mount, VFS_Exists/Stat/Size/Open, PathTrie_Insert/Find, ArchiveFiles_At, CFileIO_OpenNode/Open, Rda_ReadHeader/NextBlock/LoadBlock, ModOverlay_Exists/Stat/Open, LoadXmlByPath, LoadFileWithHash, CFileIO_LoadAndHash, FileDb_ParseFooter/SelectChunk/ReadStringField/ReadString/ReadByte/WriteTag/WriteEnd — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:300-307
- Ghidra -noanalysis baseline: 213,148 functions, 214,510 symbols, 19 memory blocks; full auto-analysis hit 6 h timeout: 272,473 functions, 342,095 symbols, 67,511 strings, 37,889,831 instructions; Constant Reference analyzer 62.6 % of 21,599 s; warnings are unmapped addresses (0x05e5xxxx, 0x20cccccc, 0x1645c8948, 0x181575640) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:314
- ghproj_anim reports analysis none / instructions 0 — xrefs there are byte scans; work in a clone — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:788-790
- Plain xrefs fail in rd3d/rdgs regions: log formats ASCII, regions 0x14072xxxx/0x141cxxxx/0x141dbxxx/0x14f9xxxx held 1-byte placeholder functions in ghproj_isl; bodies rebuilt via RIP-relative operand scan (48/4C/8D|8B|89 mod=00 rm=101) + E8/E9 rel32 + forced linear sweep — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:798-803
- Extension literals in .xtext 0x144ec9000..0x145e54fff; shader names (cbWater, cbOceanFFT, cWaterFlowMap, cbInlandWaterClusterFlow, InlandWaterFlowMRT, PHYSICAL_WAVES_ENABLED, FFT_GRADIENTS_THREAD_GROUPS) at 0x145200b30..0x14520acb6 are technique names, not file selectors; most engine strings wchar_t (L"/meshes/", L"%ls%d/%d%s%d.tmc", L".brp", L".ctt" only by UTF-16 scan) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:803-807
- Case bodies 0x141c4b5cb, 0x141c4b8c3, 0x141c46190, 0x141c4ae50 have no function in Ghidra; force with DisassembleCommand — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:654-655

### From batch-13


#### 1.1 What renders the island (source: `engine/ENGINE-RENDERER.md`, 2026-11-07)
- Anno 1800 ships no separate viewer; the island is drawn by the render engine inside `Anno1800.exe`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:47
- layer: project / engine · name: **AnnoEngine** + game project **Anno 7** · evidence: `D:\Projects\AnnoEngine\Source\...` (313 strings), `D:\Projects\Anno7\Source\...`, `Anno 7`, `Anno7.exe` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:51
- layer: renderer · name: **rd3d** · evidence: `rd3d::CRenderEngine`, `rd3d::CDevice3D12`, `rd3d::CSessionTerrain`, `rd3d::CTerrainIsland` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:52
- layer: base SDK · name: rdsdk · evidence: `rdsdk::CLogger` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:53
- layer: UI · name: rdui · evidence: `rdui::C...SceneObject` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:54
- layer: online · name: Storm (Ubisoft backend, not the renderer) · evidence: `CStormManager is a facade to access all features Anno7 is using of Storm.` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:55
- 0 occurrences of `Anvil`/`AnvilNext`, 313 of `AnnoEngine` (**CONFIRMED**, byte scan). PCGamingWiki — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:57
- (`https://www.pcgamingwiki.com/wiki/Engine:RD3D`, `https://www.pcgamingwiki.com/wiki/Anno_1800`) names the engine RD3D — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:58
- (Related Designs; 1701, 1404, 2070, 1800; D3D11/12) — external lead only. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:59
- API on this install: **DirectX 12** (`engine.ini` `"RenderEngine": {"DeviceType": "DX12", "QualitySetting": "UltraHigh"}`), — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:61
- runtime log `rd3d::CDevice3D12::CreateDevice: Created DirectX12 device with feature level 12.0 for adapter 'NVIDIA GeForce RTX 4090'`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:62
- `rd3d::COutputWindow::Create: Display 0: 3840 x 2160 resolution` / `Clamped resolution: 3840 x 2160`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:63
- `rd3d::CDevice3D::Reset: BackBuffer size 3840x2160`, `rd3d::CShaderManager::InitDirectories: Using precompiled shader path`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:64
- `rdgc::CGameClient::Run` (`%USERPROFILE%\OneDrive\Documents\Anno 1800\log\Anno1800_LOGFILE_*.log`, 2026-11-03). The DX11 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:65
- backend (`rd3d::CDevice3D11`, `CByteAddressBuffer11`, `CVertexBuffer11`, `CFrameBuffer11`) is compiled in and not executed — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:66
- here; no static evidence distinguishes the two engine vtables, the log settles it in practice. DX12 path classes: — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:67
- `CCommandList12`, `CDescriptorHeap12`, `CFence12`, `CShaderManager12`, `CEffectFilePass12`, `CFrameBuffer12`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:68
- `root_descriptor12` bindings. App entry `rdgc::CGameClient::Run`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:69
- Shaders: hashed `.fxo` looked up in the user's `shaders/precompiled/`, then shipped `data/shaders/cache/` (56,832 `.fxo` in — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:71
- `data1.rda`), fallback to shipped source (89 `.fx` under `data/shaders/fx/`, 67 `.fxh` under `data/shaders/include/`; single — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:72
- variants such as `terrain_tundra.fx` may be absent) → `ANNO1800-06-SHADERS-FXO.md` (`SHADER-SOURCE-MAP.md`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:73
- `docs\anno1800\reference\testings\RUNTIME-LOG.md`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:74
- `Bin\Win64` DLLs: `dxcompiler.dll`, `dxil.dll` (DXIL), `d3dcompiler_47.dll` (DXBC), `GFSDK_Aftermath_Lib.x64.dll`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:76
- `amd_ags_x64.dll`, `bink2w64.dll`, `libcef.dll`, `python35.dll`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:77

#### 1.2 Namespaces (source: `engine/ENGINE-ARCHITECTURE.md`, 2026-11-07; byte scan of `rd\w+::C…`)
- namespace: `rdui` · refs: 6,063 · classes: 1,135 · role: UI / HUD — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:83
- namespace: `rdgs` · refs: 1,589 · classes: 294 · role: game session, gameplay, AI, economy — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:84
- namespace: `rdsdk` · refs: 139 · classes: — · role: `CLogger`, `CInOut` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:85
- namespace: **`rd3d`** · refs: **128** · classes: **55** · role: renderer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:86
- namespace: `rdse` · refs: 18 · classes: 1 · role: `CSoundEngine` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:87
- namespace: `rdnet` · refs: 15 · classes: — · role: `CConnectionTo` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:88
- namespace: `rdps` · refs: 12 · classes: 6 · role: Ubisoft platform services — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:89
- namespace: `rdgc` · refs: 5 · classes: 3 · role: `CGameClient`, `CAreaGameJob`, `CSessionGameJob` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:90
- namespace: `rdlf` · refs: 2 · classes: 2 · role: localisation feedback — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:91
- namespace: `rdbb` · refs: 1 · classes: 1 · role: `CBloombergInterface` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:92
- namespace: `rdto` · refs: 1 · classes: 1 · role: `CToolOneDataLoader` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:93
- namespace: `rdtxt` · refs: 1 · classes: — · role: text — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:94
- 1,526 distinct class symbols. `rdgs::CGameManager` exists (29 occurrences; the earlier "not found" came from the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:96
- incomplete `anno1800_strings.txt` dump). Full generated class tree: `ANNO1800-20-EXE-MAP-TOOLING.md` (`ENGINE-TREE`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:97

### From batch-15


#### Executable identity
- Anno1800.exe SHA-256 c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7, 430,808,600 B; installed copy `Bin\Win64\Anno1800.exe` byte-identical (2026-11-08) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:27
- e_lfanew 0xe0; machine 0x8664; image base 0x140000000; entry 0x159a40020 (RVA 0x19a40020 in `.xtls`, protection stub); subsystem 2 GUI; linker 14.22; TimeDateStamp 1731336610 = 2024-11-11 14:50:10 UTC; checksum 0x19ae9c1e matches recomputed; 18 sections; 11 of 16 data directories — [PROVEN, two parsers] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:71
- Exports 374 named/0 unnamed; imports 762 regular + 35 delay; DLLs 30 + 6 delay; `.pdata` 279,568 entries (3,354,816/12); relocations 1,165,488 (pefile agrees) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:82
- DOS/COFF/optional header field values (SizeOfCode 430,166,528; SizeOfImage 0x1a055000; SizeOfHeaders 0x600; SectionAlignment 0x1000; FileAlignment 0x200; Characteristics 0x22; DllCharacteristics 0x8160 = HIGH_ENTROPY_VA|DYNAMIC_BASE|NX_COMPAT|TERMINAL_SERVER_AWARE, GUARD_CF clear); Rich header DanS at 0x80, key 0xae73f3c7, 6 entries, 827 objects — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:93
- Section table (VA/virtual size/raw size/raw offset/chars/entropy/MD5) for .text 0x1000 82,608,128; .xtext 0x4ec9000 16,302,080; .rdata 0x5e55000 virt 6,811,648 raw 4,453,888 (MEM_WRITE, zero-fill tail); .sxdata 0x64d4000 (512 raw zero bytes, no directory points into it); .sdata 0x6808000; .text1 0x682d000 320,849,349 (RWX, 74.5% of file); .data2 0x19a2a000 58,596; .xdata; .idata; .debug$P; .edata; .udata 0x19a3f000; .xtls 0x19a40000; .reloc; .impdata 0x19a44000; .data 0x19a52000 3,354,816; .rsrc 0x19d86000; .link 0x19d90000 2,903,680 (discardable, holds basereloc); trailing 10,264 B = Authenticode — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:127
- Data directories: export 0x19a45920 (.impdata), import 0x19a4bb3c, resource 0x19d86000, exception 0x19a52000 size 0x3330c0 = exactly `.data` (linker merged `.pdata` into `.data`), security file offset 0x19ad7600 size 0x2818, basereloc 0x19d90000 (.link), debug 0x550ffa8, tls 0x5510000, load_config 0x5044c70 (GuardFlags 0x100), iat 0x19a44000, delay_import 0x5e48978; absent: architecture, globalptr, bound_import, clr, reserved — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:161
- Contradiction on section sizes: ENGINE-TREE/EXE-KNOWLEDGE gave page-rounded mapped sizes (.text1 320,851,968, .data 3,358,720, .data2 61,440); exact VirtualSize .text1 320,849,349, .data 3,354,816, .data2 58,596 — [PROVEN (PE table) vs older value superseded] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1592
- Exports: 274 `AK::` audio (SoundEngine, MusicEngine, StreamMgr, MemoryMgr, DynamicSequence, AkMixer), 59 antlr3*, 10 ANTLR* incl. ANTLREffectFileLexerNew/ParserNew, ANTLRMaterialLexerNew/ParserNew; 4 AkTls*; 6 PyInit_*; 21 remainder (fillBufferExt 0x141fdd9d0, g_pAKPluginList 0x1462b8488, CAkRTPCMgr/CAkRegistryMgr globals); ICF folds e.g. WriteBytesCount::Bytes → 0x140068c00 (3-byte ret), StreamMgr getters → 0x14004ee00; full table engine-exports.tsv — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:189 **[Job 271, 2026-12-31: WRONG address/non-code: g_pAKPluginList is import/export name string at 0x159a4b8be (name text 0x144f7d350), used by game helper 0x144a45f20; no exe address 0x1462b8488; see sound.md Job 271.]**
- Python exports: PyInit_Anno6 ord 308 0x1415ec250; PyInit_TextSources 309 0x14120de80; PyInit_anno7 310 0x1415f0b30; PyInit_rdmath 311 0x1415f06c0; PyInit_scriptengine 312 0x1415f0e30; PyInit_uiscenes 313 0x14295c460 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:212
- Imports per DLL (INT/IAT RVAs): kernel32 262, python35 141, user32 75, ws2_32 47 (29 by ordinal), libcef 46, upc_r2_loader64 37, bcrypt 21, gdi32 17, winhttp 15, steam_api64 12, … d3dcompiler_47 3, dxgi 2, d3d11 1, mfreadwrite 1, msvcrt 1, xinput9_1_0 1; 34 by-ordinal imports; no vcruntime/msvcp/ucrtbase, no CLR/JVM, no D3D9/10/OpenGL/Vulkan in import table — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:224
- Delay-load: amd_ags_x64 2, bink2w64 19, d3d12 2 (ordinal 101 → 0x62944d0), GFSDK_Aftermath_Lib.x64 3, libHAPI 3, MFPlat 6 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:268
- TLS directory at RVA 0x5510000: raw data 0x145835a60..0x145837df8, AddressOfIndex 0x146294fb0, callbacks array 0x159a3a000 → 0x159a39000, 0x1443d6274, 0x1443d62ec — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:288
- Entry stub 0x159a40020 touches one qword per 4 KB page from 0x140000000 to 0x159a43ed0, sets byte 0x159a40000=1, jumps to `.udata` 0x159a3f000; jump target behaviour OPEN — [PROVEN stub / UNKNOWN target] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:294
- Load config: GuardFlags 0x100 CF_INSTRUMENTED only (CFG not enabled); security_cookie 0x145e551e8; guard_cf_check 0x144eca7e8, dispatch 0x144eca7f8; XFG pointers non-zero (0x144eca7f0/7f8/808) though XFG_ENABLED clear — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:307
- Authenticode one WIN_CERTIFICATE PKCS#7, not verified; debug CodeView RSDS `Anno1800.pdb` GUID 7a47a979-96ec-46d8-ab55-1ee177df1125 age 2 (no PDB exists); VC_FEATURE and POGO entries; resources RT_ICON PNG 256×256, RT_VERSION product 21.35902.2.34201, InternalName `Anno7.exe`; manifest asInvoker, Common-Controls 6.0 — [PROVEN (signature NOT verified)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:338
- Relocations: 71,588 blocks; DIR64 1,129,789, ABSOLUTE 35,699 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:353
- Engine has no official name (Ubisoft DevBlog 2021); exe namespaces `rd3d::` (CSession, CMessageQueue, CTerrainIsland) are the only exe-supplied name; "Empire Engine" is Anno 117 only — [LEAD (old doc, unconfirmed); namespaces PROVEN from strings] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:380
- Runtimes: C++/MSVC engine; static C libs (zlib, OpenSSL 344 strings, libcurl, ANTLR3 effect grammar); Python 3.5 (python35.dll; maindata ships data/script/**/*.py + *.cpython-35.pyc); Lua 5.3 string 0x1454aa9a0 (benchmark.lua, json.lua); CEF/V8 embedded browser UI — [PROVEN (strings + imports)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:389
- Strings by raw scan: 110,261 = 106,433 ASCII + 3,828 UTF-16LE (name search must cover both); `anno1800_strings.txt` is incomplete (e.g. IslandBaseTexture is UTF-16) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:405
- Caveat: a name in a `.pyc` is a bytecode constant, not proof the exe registers it; `.fxo` hash2 = source bytes, hash3 = variant; shipped caches can be stale — [INFERRED] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:400
- Section table raw file offsets (PointerToRawData) and characteristics per section: .sxdata 0x6293000 (0x40000020), .sdata 0x6293200, .data2 0x194b4000, .xdata 0x194c2600 (0x60000020), .idata 0x194c2800 (0xc0000020), .debug$P 0x194c2a00, .edata 0x194c5400, .udata 0x194c5600, .xtls 0x194c5a00 (0xe0000020), .reloc 0x194c5c00, .impdata 0x194c8c00 (0x40000040), .data 0x194d6000, .rsrc 0x19809200, .link 0x19812600 (0x42000040); per-section MD5 hashes — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:127-146
- Last section raw end 0x19ad7600; file size 0x19ad9e18 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:153
- Data-directory file offsets: export 0x194ca520, import 0x194d073c, debug 0x550f5a8 (IMAGE_DEBUG_DIRECTORY x3), tls 0x550f600, load_config 0x5044270, iat 0x194c8c00 (6,336 B), delay_import 0x5e47f78 (224 B) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:161-173
- .pdata last entry begin 0x19a295b0 / end 0x19a295c4 / unwind 0x19a384dc; 4,096-entry sample 0 failures — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:180
- Export rows: antlr3dfaspecialStateTransition 0x140069630, antlr3read8Bit 0x141fdc980 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:219-220
- Per-DLL import INT/IAT RVAs (e.g. kernel32 INT 0x19a4c090 IAT 0x19a442e8; python35 0x19a4cb28/0x19a44d80; user32 0x19a4d1c0/0x19a45418; ws2_32 0x19a4d4d8/0x19a45730; libcef 0x19a4c8c8/0x19a44b20; ... 30 DLLs) and by-ordinal IAT slots (comctl32 345 -> 0x19a44110; oleaut32 9 -> 0x19a44d68, 8 -> 0x19a44d70; shlwapi 12 -> 0x19a45268; ws2_32 29 ordinals -> 0x19a45730..0x19a45810) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:229-265
- Delay-import descriptor RVAs / IAT: amd_ags 0x5e48ab0/0x6294418, bink2w64 0x5e48ac8/0x6294430, d3d12 0x5e48b68/0x62944d0, GFSDK_Aftermath 0x5e48a58/0x62943c0, libHAPI 0x5e48b80/0x62944e8, MFPlat 0x5e48a78/0x62943e0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:272-277
- Entry stub instruction-level listing 0x159a40020..0x159a40060 (cmp flag [rip-0x2f], page-touch loop add rax,0x1000, set flag, jmp 0x159a3f000) with bytes; stub 0x40 bytes after 0x20 NOP padding, .xtls VirtualSize 0x61 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:294-302
- Debug directory file offsets: CodeView RSDS at file 0x194d04d0; VC_FEATURE file 0x5834b50; POGO file 0x5834b64 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:342-344

#### Functions, call graph
- `.pdata` RUNTIME_FUNCTION 279,568 (`.text` 270,709 covering 93.3% of bytes; `.text1` 8,859 covering 1.3%) — binary fact; Ghidra counts (213,148/213,160/213,155/272,473/272,536) are project/analysis states — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:415
- Log-string symbols 2,866 → 546 classes → 23 namespaces; 2,851 resolve to a `.pdata` function (engine-tree.tsv); a name means "references that log string", not "is that method"; e.g. rd3d::CTerrainIsland::SerializeBinary → 0x141dd6890 (5,075 B, 2 callers/39 callees) — [PROVEN counts; naming rule INFERRED] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:418 *(addresses also in §1-8)*
- `.text1`: 316.6 MB without unwind records; code not ciphertext (entropy 6.91, E8 0.22%, mid-section prologues); obfuscation vs VM vs flag OPEN — [INFERRED / OPEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:427
- Direct call graph (E8 rel32, source in a body, target a `.pdata` start): 1,155,392 mapped calls, 761,622 unique edges, 105,742 called / 173,826 never; second independent scanner identical; no indirect/vtable calls; hubs file engine-callgraph-hubs.tsv; top fan-out 0x14120dfb0 4,692 (TextSources body); top fan-in 0x14004f460 33,701 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:433
- Contradiction: `.pdata` nesting — CORPUS says 66,456 begins lie inside another entry; INVENTORY says 0 nested; AGENTS.md says funclets/chained entries — OPEN (contradiction) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1624
- Largest-callee counts list (0x142436370 835, 0x1417dc170 746, 0x141250dc0 655, 0x141072e70 603, 0x1411b7bd0 555, 0x142871d40 518, 0x1441b0ea0 483, 0x1417e8900 476, 0x142869900 468, 0x140acd770 468, 0x1448f5e80 466) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:449-450
- Decompile corpus chunk table (24 ranges 0x140001000..0x159a295b0 with C bytes, dump seconds, failures) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:529-538
- Overlap-failure branch sites per failed function (0x140b4e4b6/0x140b4e4b5; 0x140c77606/0x140c77605 bytes e8 76 b6 71 ff; 0x14153825e/0x14153825d; 0x142e210d8/0x142e210d7) — [INFERRED computed branch] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:544-545

#### RTTI, vtables, class hierarchy
- TypeDescriptor {vftable, spare, name}; x64 locator {+0 sig=1, +4 offset, +8 cdOffset, +12 pTypeDescriptor, +16 pClassDescriptor, +20 pSelf} RVAs; vtable qword[-1] = locator; block in `.xtext` — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:465
- 30,000 TypeDescriptors (.?AV 28,122, .?AU 1,715), 24,963 locators/vtables, 22,427 classes own a vtable, 240,052 slots (max 422 `.?AVBFNI` 0x145340f88); names are obfuscated 3–4 letter codes; most reused slot 0x14004ee00 `_guard_check_icall` 36,625 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:471
- Code→name bridges: `.?AVZED` 0x1451f1a60 = rd3d::CMessageQueue (11 slots); ZFP = rd3d::CDevice3D12 (slot → 0x141d44780 Create); SQR = rdgs::CEventRouter; VIS/RSN = rdgs::CLogisticNode; 0x145207208 is slot 3 of 0x1452071f0, not a vtable start — [PROVEN (≥2 slots)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:488
- ClassHierarchyDescriptor/BaseClassDescriptor layouts; 38,493 edges, 667 roots, max depth 15 (BFQV…→FXH chain); largest bases BCBW 4,421, BCBV 4,402, NJF 3,720 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:503
- Decompiled corpus 213,160 functions, 24 chunks, 6 failed (overlap failures at 0x1408f1480, 0x140b4e020, 0x140c77050, 0x1415377d0, 0x142e20960 — INFERRED computed branch); ProcessRenderMessage 0x141c46150 (11,715 lines, needs timeout 900); ExecutePassList 0x141c42170 loops param_2+0x10..+0x18; RecordQueue_Dispatch 0x1402aa9b0 — [PROVEN counts; names LEAD] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:515

#### Storm / Phoenix module registry
- Builder FUN_1400010b0 (0x1400010b0..0x140001f74, static initialiser) writes 155 × 16-B records {u32 id; pad; char* name} RBP-relative, id first; consumer FUN_140073db0 inserts each; first record id 0x41200000 "Storm" at 0x14504e728 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:779
- Hash FNV-1a 64 over the 4 id bytes, basis 0xcbf29ce484222325, prime 0x100000001b3 (0x140073e00); map globals 0x1462bd390 max load 1.0f, 0x1462bd398 sentinel, 0x1462bd3a0 count, 0x1462bd3a8 buckets, 0x1462bd3c0 mask 7, 0x1462bd3c8 bucket count 8; duplicate keys skipped; dtor 0x144e738d0 via atexit; INFERRED MSVC std::unordered_map — [PROVEN fields / INFERRED type] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:785
- Composition: Phoenix 21 ids (root 0x41800000; Databinding 0x41800100, String, Rendering 0x41800300, Effect, Widget, Animation, Graffiti 0x41800800 and 0x41808000, Scene, Tools, Event, Profile, Pool, PoolManagement, Nest, Atom, Libtess, Client, PWL, UnitTests, PageAllocation); Storm 132 EAL ids by prefix (GENERAL…GRO, TEST/SAMPLE/TOOL/DEBUG 0x412f80d3…); table engine-phoenix-registry.tsv — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:810
- Traps: ten ids decompile as __builtin_strncpy; BN variable labels drift one slot (`-0x668` → var_678); earlier 148-row "mismatch" withdrawn; "Storm = Ubisoft networking/EAL middleware" rests on group names only — [PROVEN trap / INFERRED identity] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:806

#### Python 3.5 bridge
- All six PyInit_* : Py_GetVersion (IAT 0x144eca428), strncmp "3.5", HeapAllocate(0x68) PyModuleDef, PyModule_Create2(def, 0x3f5=1013); else PyErr_Format ImportError "Python version mismatch" — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1149
- Module table: Anno6 body 0x1415ec380 (362 rows: 22 classes/259 methods/81 constants); TextSources body 0x14120dfb0 (273,925 B, 4,353 rows); anno7 body 0x1415f0c50 (1 module); rdmath 0x1415f07e0 (Vector2 0x145180d48, Vector3, Point m_x/m_z); scriptengine 0x1415f0f50 (ScriptEngine: __init__ 0x14163a9b0, debugOutput 0x141620b40, isFileExisting, get_data, set_data, get_mtime); uiscenes 0x14295c590 (8,548 rows, 2,167 classes) — totals 13,285 rows (13,219 confirmed, 66 inferred); engine-python-api.tsv — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1155
- BN 6.0 export list misplaces PyInit_TextSources (0x14120ae80) and PyInit_Anno6 (0x1415ec258); PE export table authoritative — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1164
- pybind11 identified (`__pybind11_module_local_v3_msvc__` 0x145056c00); function_record +0x00 name, +0x30 dispatcher, +0x38 target, +0x59 flags, +0x68 scope; alloc 0x1400f2a10, cpp_function::initialize_generic 0x1400f2a70; class initialiser 0x1400f6d70 (PyObject_HasAttrString check); spill stub 0x140147040; property installer 0x140984870 → PyObject_SetAttrString — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1170
- Anno6 classes Console, Logger, Game, Session, GameObject, UI, Net, Render, Utils, GameEvents (23 events), constants incl. passes EFT_TERRAIN/EFT_WATER, cameras FPS/FREE/POSTCARD; 10 lowercase aliases set by FUN_1415f1c00 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1188
- uiscenes: Python sees C++-qualified names (rdui 1,133, phoenix 993, halo 41); magic-static descriptor {u32[4] hash; name; typeinfo; factory; u32 n} (0x30 B); scene-object type-registry ctor 0x14289b820 (561 registrations, std::map keyed on 16-B hash) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1238
- TextSources body linear (0 branches), 1,374 property rows → 194 owners confirmed (COptionsManagerTextSource 127, TextSourceRoots 111, CItemAssetTextSource 79); contradiction with BRIDGE count "292 owners / COptionsManager 360" = all members vs properties only, both kept — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1269
- Shipped scripts stale: benchmark/test1.py uses Anno6.Session.loadSession and onMenuOpened not registered — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1224
- python35.dll name string 0x145e510e2, IAT 0x159a503a6 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:393

#### CToolOneManager / live record stream (tooling surface, nothing to port)
- Thunks 0x1407c7990 → 0x14f3e1c10 (older note 0x14f3c1c10 wrong), 0x1407c7d90 → 0x14f3e2920; `.text1` thunk targets are ordinary x86 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1005
- GetVariable 0x140779ee0, SetVariable 0x140779fe0, SetVariableOp 0x14077a250 (op 0..3 = set,+=,*=,/=; floats, 7 slots bound CMP RDI,7); manager+0x30 sorted vector of 32-B records keyed by a TLS u16 (XOR keys 0x4830F5B5/0x4C241C21) — not readable by ReadProcessMemory — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1008
- Transport: producer FUN_1411b1830 (CRC-32("DebugVariable") 0xB272115D, classSID CRC-32("CToolOneManager") 0xD097C517, field id 0x000B4D3F not derivable — copy, do not compute); dispatch FUN_1402aa9b0; decode FUN_14152fa40 — [PROVEN / field-id derivation NOT FOUND] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1026
- `/uset9export` handler CmdLine_UseT9Export 0x1400e3970 sets byte [cfg+0x7a]=1; consumer FUN_1400df2d0 → FUN_142047740 next to rdto::CToolOneDataLoader::FinalizeLoad 0x1420479f0 — [PROVEN / purpose INFERRED] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1037
- annoD3.executeScript JS receiver NOT FOUND; queue [0x1462d5c50]+0x38 — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1053

#### Renderer core leads (from Ghidra workflow notes)
- CEngineSettings vtable 0x1451f1968 (0x1b8 B, ctor 0x141c34cd0); CRenderEngine 0x410 B, ctor 0x141c376e0, vtables 0x1451f5638 (device type 0) / 0x1451f3fb8 (type 1), created in CRenderInterface::CreateEngine 0x141c43a10; 40 manager slots +0xf0..+0x230, 26 renderer slots +0x230..+0x300 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1350
- CRenderEngine::Create chooses enginesettings/default.xml or extended.xml by `bVar1 & 2` → FUN_140051850 → FUN_141c35170; D3D12CreateDevice FL 0xc000 (12.0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1346
- Vtable 0x1451f5638 slots: 0x141d1d020, guard, 0x141c42170 (ExecutePassList, slot 2), …; DefineRenderPassIO 0x141c3db80 (149 callers), Create 0x141c3f7b0, TestDevice 0x141c40930, BeginFrame 0x141c40ce0; main 0x14004ddb0 → game init 0x1400de180 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1382

#### Live process reads (captures; suspects, not sources)
- Live process reads: pid 21820 base 0x7FF703DD0000 cbPerFrame 0x20E1909AAC0 (object+0x60); pid 27548 base 0x7ff68f4d0000; pid 27868 base 0x7FF7109B0000, CEngineSettings 0x14F3DC42F90, CAmbientSettings 0x14F3E9C5DE0, cbPerFrame 0x14F3E193E90 — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1060-1061,1115,1541-1544

### From batch-16


#### Render-side engine constants cited by the viewer audits (exe, `exe_bytes.py`)
- Shadow map size: ctor head 0x141e9da70 writes `0x141e9dac0/0x141e9daca` [rbx+0x1e4]/[+0x1e8] = 0x600, then `0x141e9dbc4/0x141e9dbce` = 0x800 (2048); copied by descriptor build 0x141ea05d0 at `0x141ea0604/0x141ea060e`; format D32 vs RT_SHADOW_DEPTH UNKNOWN — [LEAD (old doc, unconfirmed); audit says CONFIRMED at instruction boundaries] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:484-490,505,870,1645
- Shadow single-partition division f32 0,1,0,1 at 0x14550f3d0; shader-side shadow constants near 1.0/far 800 (shadow.fx:449-450), z padding 10 (:433), depth bias 0.0004 (functions_shadow.fxh:312), max distance 500 (:12), cascade overlap 1.1 (:23) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:495,1255-1260
- Residency budget 80 MiB: `0x14f993842 cmp dword [rdi+0x24],0x5000000` (+jle 0x14f99394f) in .text1 fn 0x14f9937f0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:491,893,899
- `CDevice3D12::SetupSwapChain 0x141d461d0`: `0x141d4627e mov dword [rbx+0x23c],2` FrameCount 2 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:498
- Prop type name table 0x1451f17f0 (9 entries SimplePBR, Plant, Grass, Pebble, Arctic, Decal, Terrain, Decal Detail, Impostor); slot 5 -> 0x1451e8d14 "Decal" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:497
- `0x14550de70` f32 256.0 used in `cNormalScale`; `0x141d60fda movss` boundary only, value not established — [LEAD / UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:494,499
- Unverified leads: 0x141e98a02 MSAA_ENABLED/AA_SAMPLES reads [rax+0x60]; `RENDERENGINE_SET_CLEARCOLOR` 0x141e59b0 is a push/pop thunk in .xtext; 0x141ee6030/0x141e678a0 cDarkeningFactor/cGammaAdjust = 1.0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:501-505
- Live-read addresses (live_read.py): `FUN_141e678a0`, `DAT_1462bc5e8`, `FUN_141d37919`, `0x390`, `DAT_1462bc5f8`, `FUN_141c719f0`, `DAT_1462bc7d0`; scan anchors 0.25/12.0 — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:247-249,300
- atmosphere_eval cites 0x141fc95f0, 0x141fc97e0, 0x141c6e610 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:241,304

#### Lighting / post / sky (shader source facts)
- Engine ambient is `(0.30,0.37,0.40)·albedo·cLgtAmbient` through PbrLighting (functions_pbr_lighting.fxh:356-360, :292; called functions_lighting_base.fxh:257/156; terrain.fxh:1560); props use same psPbrDefault stack (prop_plant.fx:626, prop_simple_pbr.fx:236, model_common.fxh:621); ALPHA_REF 0.3 (model_materials.fxh:39) — [PROVEN (shipped shader)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:745,757-764
- Eye adaptation `if (cUseEyeAdaptation)` posteffect_aa_bloom.fx:409-413; tone map gate `cToneMappingEnabled` :476 (`<ToneMappingEnabled>1</>` Moderate_01.xml:95); ToneMappingLite :41-59; `cExposureBuffer[0]` value UNKNOWN; eye-adaptation gate `[CPostEffectManager+0x330]` — [PROVEN shader; value UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:442,767,781-782,849
- Fog: extinction = 1-amount, inscattering = amount·sky (functions_scattering.fxh:119-128); WeatherFog fields are a weather bank — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:769-770,798
- Engine default cull is back-face (RD3D-PSO-CACHE +0x1cc = 0); plant two-sided (prop_plant.fx:1051,1062,1073,1085,1097) — [PROVEN (plant), LEAD rest] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:783-787
- Prefiltered cube selection Sunrise 0.25 / Sundown 0.75 / 1/13 (functions_pbr_lighting.fxh:21-36); sky cloud intensity 2.0 (sky.fx:228); scattering register count 28 (constants_scattering.fxh:18-33); `<SkyBoxPath>`->cCloudBoxSparse INFERRED, cCloudBoxDense UNKNOWN — [LEAD / INFERRED / UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:453,519,1262,1267
- Static samplers `DEFINESAMPLER` have full MaxLOD (defines.fxh:236-243) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:323
- Light direction producer / LightBoundToCamera azimuth -75.55°; sun disc state+0x868/0x86c/0x870 = 0.99639 / 283.624; cScatteringFactor 1/far, cbScattering+0x60, state+0x7f0 — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:328,438-440,472
- `cGammaAdjust` not in enginesettings/default.xml — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:853
- Shader DIFFUSE_ENABLED=0 value 0.5 (model_common.fxh:325,361); shipped defaults decal opacity 1 (prop_decal.fx:66-72), AlignOnWater 2 (:97-105), DepthBias 0.1 (:108-114), glossiness factor 1 (model_materials.fxh:89-95), normal skirt 0 (prop_terrain.fx:101-107), terrain Repetition 4 (prop_terrain.fx), plant cAlphaRef 0.3 (prop_plant.fx:125-140) — [PROVEN (shipped shader annotations)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:84-85,94-101,1268
- Prop culling on GPU (`prop_culler.fx`); `positionY_OS` per-instance pivot producer NOT FOUND (prop_simple_pbr.fx:142) — [LEAD / NOT FOUND] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:446,833; Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:57-58
- AdaptTerrainHeight samples height per vertex XZ (`AdjustToTerrainHeight` functions_terrain.fxh:295-303) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:59-60
- Transform composition `S(Mesh/Scale)·R(Mesh/Orientation)·T(Position)`, `<Prop>` child overrides Position/Rotation/Scale/Color (hex 4-byte floats); row-vector `part.Local * parent`; PropGrid `T·R·S` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:35-44
- Terrain gloss `roughness = 1 - GlossHeight.r` from material SpecFileName map — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:48-50
- EnvIrradiance DiffuseCubePath0/1/2 (R16G16B16A16_Float), PrefilteredCubeSelection.Select(<Time>), `<EnvironmentRotation>` as RotationY — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/CURSOR-TROUBLESHOOT.md:51-56

### From batch-18

#### Binary and Ghidra setup
- Anno1800.exe MD5 0b7edc7a7b1e1ce32ead3745c2cac177, image base 0x140000000; sections .text 82,608,128 B, .text1 320,851,968 B, .xtext 16,302,080 B — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:9
- Old Ghidra project had incomplete analysis (213155 functions, 258297 instructions); strings live in .xtext; repaired with AsciiFind/Where/ForceFunc/Decomp — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:21
#### CRenderEngine / CDevice3D12 functions
- String xrefs: CRenderEngine::BeginFrame 0x141c40e15,0x141c4126b; ::Create 0x141c3f902,0x141c3fafa,0x141c40041,0x141c401a8; ::TestDevice 0x141c40a21; ::DefineRenderPassIO 0x141c3dc3b; CDevice3D12::Create 0x141d44877.., ::Reset 0x141d44fc4.., ::CreateFrameBuffers 0x141d459cd, ::CreateDevice 0x141d45fa8, ::SetupSwapChain 0x141d46397 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:51
- Function bodies: DefineRenderPassIO 0x141c3db80..0x141c3dcc5; Create 0x141c3f7b0..0x141c402db; TestDevice 0x141c40930..0x141c40b51; BeginFrame 0x141c40ce0..0x141c412b4; CDevice3D12::Create 0x141d44780..0x141d44d03; Reset 0x141d44ef0..0x141d453c2; CreateFrameBuffers 0x141d45900..0x141d45b06; CreateDevice 0x141d45e50..0x141d461c6; SetupSwapChain 0x141d461d0..0x141d46572 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:69
- CreateDevice: D3D12CreateDevice(adapter, 0xc000 = FL 12_0, &UNK_1451f5840, ...); adapter from FUN_141d07680; device stored param_1+0x1f8, adapter +0xb8; UTF-8 code page 0xfde9 conversion — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:86
- DX12 class list (CCommandAllocatorPool12 ... CBreadcrumbBuffer12), CEffectFilePass12::CreateGraphicsPipelineStateObject, CShaderManager12::GetD3DRootSignature, CGPUInfo::DetermineFastestAdapter, CAftermath, CAmdGpuServices; error strings re swap chain/descriptor pools — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:104
- BeginFrame FUN_141c40ce0 walks manager arrays param_1+0x330..0x338, checks EssentialsLoaded, log fields (RenderEngine.cpp line 0x68b=1675), virtual calls +0x20,+0x28,+0x38,+0x178,+0x180,+0x188,+0x210,+0x400; switch over pass kinds 0..4 INFERRED CEffectFilePass12 dispatch — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:145
#### Render passes, targets, material types, vertex layouts
- Render pass name list next to DefineRenderPassIO (Terrain (Z Pre-Pass), Dynamic vegetation generation, ..., SDSM Screen-Space Analysis, Wave Particles, Water FFT simulation, Physical waves simulation, Ocean water rendering, Render Inland Waters, Post Effects, Post-GUI Post Effects, Transparent Cloth, Transparent Props, etc. — full list in source lines 163-225) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:160
- Interpretation: forward renderer with Z pre-pass, SDSM, SSR, reflection, water FFT, post effects, post-GUI pass — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:228
- Render target enum: RTT_DEFAULT, RTT_BACKBUFFER, RTT_NORMALS, ..., RTT_TERRAIN_BAKE, RTT_TERRAIN_BAKE_COMPRESS, RTT_TERRAIN_GRIT_BAKE, RTT_PROP_DENSITY_MAP, RTT_SCATTERING_VOLUMES, RTT_GI_SAMPLE, RTT_EQUIRECTANGULAR_COLOR, RTT_UNKNOWN (full list lines 234-261) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:233
- Material types MT_MODEL..MT_GUI (28 names) and vertex layout names (NuggetsVertex, OceanVertex, SkyVertex, WaterVertex, InlandWaterVertex, GUIxel etc.) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:266
#### Script layer
- data/script/system/__init__.py imports Anno6 classes (Category, Severity, Cheat, RenderEnableFlagType, SessionCameraControl, TextDisplayMode, LogLevel); benchmark.py uses render.benchmark*, session.startSequence, game.setBenchTag, game.fastQuit; anno6.pypredef exposes Console, Session.load/save etc.; no rd3d internals exposed — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CLASSES.md:471
#### Old-docs provenance (archive README)
- Archived reports' decompilation companions (RD3D-ANIMATION-DECOMPILED.txt, RD3D-CONFIG-KEYS-DECOMPILED.txt, RD3D-TERRAIN-BAKE-DECOMPILED.txt) stayed in docs\reference\testings\ (now research/anno1800/old-docs/...); RD3D-TERRAIN-DECOMPILED.txt cited by src TerrainHeightPages.cs, TerrainHeader.cs, CoarseHeightSampler.cs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/README.md:46
#### Render engine counts
- CRenderEngine 0x410 B, ctor 0x141c376e0, vtables 0x1451f5638/0x1451f3fb8; CEngineSettings 0x1b8 ctor 0x141c34cd0 vtable 0x1451f1968; 40 managers via CreateManager 0x141c3dd70; 26 renderers via CreateRenderer 0x141c3e920; 70 AddRenderPass calls in RegisterPasses 0x141c389b0 -> 91 registrations (7 shadow calls x4 cascades); 16 live pass ids; 75 distinct resource names in 149 DefineRenderPassIO records (0x141c398e0, IORecord 0x40 B, name at +0x20 -> FNV-1a map); RTT char*[29] at 0x145f04be0; device backends D3D12 0x330 B (0x141d37730) / D3D11 0x300 B (0x141d1fa40); EFormat->DXGI 46 entries table 0x145f04a70 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:13
- Correction: earlier "72 sub-passes, 29 targets, 48 formats" wrong (48 included adjacent RTT pointers) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:29
- Contradiction: format table address given as 0x145f04a70 (counts table, .fxo EFormat names) and 0x1451f5920 (enum->DXGI u32[46]); both recorded — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:27
#### Pass phases
- Phase ids: 0x0b Z pre-pass (6: Terrain, Streets, Decals, CutOut, Model, Props), 0x0d SDSM (1), 4-7 shadow cascades (7 each: Terrain, CutOut, Cloth, Physics, Ghost Shadows, Model, Props), 8 reflections (5), 9 wave particles, 0x0a SSR (3), 2 opaque (21), 0x10 ocean (1), 3 transparent (19), 0x12 compute (Water FFT, Physical waves, SSAO), 0x0e vegetation (1), 1 post + post-GUI (7 incl. Phoenix, ImGui, Copy Depth After Transparent, Copy SSR Source Targets) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:36
- "Dynamic vegetation generation" pass callback is 0x14004ee00 (3-byte ret) = no-op; vegetation produced by props GPU culler — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:142
#### 26 renderers (+0x230)
- Renderers are containers: RegisterPass stores renderer->vtable[0x80]() (AddChild 0x141da1a60) as pass target; enable bit n in CRenderEngine+0x304, disabled by bit n+8 in +0x308; 546 vtable slots, 217 unique — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:94
- Ids/vtables: 0x00 CMiscRenderer 1451fcbe0; 0x01 terrain 1451fc358; 0x02 props 1451fc0f0 (prop_culler.fx); 0x03 streets 1451fc400 (street.fx, 6 buckets); 0x04 decals 1451fcc90; 0x05 CClothRenderer 1451fd108; 0x06 empty 1451fd2a0; 0x07 SSAO 1451fbd88 (6-group compute, 16 slices); 0x08 water 1451fb800; 0x09 inland water 1451fc978; 0x0a CParticleRenderer 1451fcae8; 0x0b sky 1451fbe50; 0x0c copy/post 1451fc600; 0x0d ImGui 1451fca20; 0x0e light 1451fc890; 0x0f debug 1451fcd60; 0x10 ghost 1451fce28; 0x11 CPhoenixRenderer 1451fc4f0 (constants_phoenix_gui.fxh, PHOENIXDUMP); 0x12 physics 1451fc6d8; 0x13 borderline 1451fd1d8; 0x14 arrows/misc 1451fc7c8; 0x15 environment 1451fd010; 0x16 underwater 1451fc290; 0x17 undiscovered 1451fc1a0; 0x18 SDSM 1451fbf50; 0x19 distance cluster 1451fcef0; only 4 class names proven — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:102
- Correction: cloth is 0x05 (UpdateClothSimVertexSB literal ref from 0x141d87840 reached only via 1451fd108 slot 9); 0x0f is debug (contradicts RD3D-RENDER-MAP.md section 9 and RD3D-ANIMATION.md body) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:135
#### Render targets
- RTT index order (not string order): 0 BACKBUFFER,1 DEFAULT,2 DEFAULT_WITHOUT_DEPTH,3 NORMALS,4 SHADOW,5 REFLECTION,6 SSR,7 OVERDRAW,8 DEFAULT_DEPTH_COPY,9 POST_INTERMEDIATE,10 SSR_BLUR,11 SKY_CUBEMAP,12/13 PHYSICAL_WAVES_COLOR_0/1,14 WATER_REFLECTION,15 WATER_PARTICLES,16 FOAM_PARTICLES,17 TERRAIN_BAKE,18 TERRAIN_GRIT_BAKE,19 TERRAIN_BAKE_COMPRESS,20 PROP_VISIBILITY_MAP_BLURRED,21 PROP_DENSITY_MAP,22 PROP_DENSITY_MAP_BLURRED,23 SCATTERING_VOLUMES,24 SCATTERING_VOLUMES_DEPTH,25 UNDERWATER_BUILDER,26 EQUIRECTANGULAR_COLOR,27 GI_SAMPLE,28 UNKNOWN; table has zero RIP-relative code refs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:149
- IO record +0x20 resource name -> FNV-1a id; +0x10 patched at bind time with texture pointer; resource-name manager ctor 0x1442200f0 size 0x128 vtable 0x1454ca290 singleton DAT_1462daf30 getter 0x14253ade0 (process global) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:171
- IORecord a: 0 buffer, 2 texture UAV, 3/4 texture write target, 1 never; invariant a==0 => b==0x15; b EFormat 4 D32F(40), 5 R8G8B8X8(88), 8 R8G8B8A8_SRGB(29), 0x15 R32_UINT(42), 0x16 R16G16F(34); c 0 per-pass transient, 1 per-draw, 2 previous-frame, 4 next-frame ping-pong, 6 scratch (fftH0/fftOmega/fftHt/fftDxyz) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:495
- Predefined RT formats: CEffectFilePass12::SetupRenderTargetFormats 0x141d4c010; Type 2 dynamic formats from effect doc; Type 1 predefined from target object *(DAT_1462bc750+0x2a0+index*8): colour +0x38, depth +0x3c, MSAA flag +0x34==6 -> SampleDesc from DAT_1462bc600+0x318/+0x31c; format table 0x1451f5920 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:664
- Earlier routes exhausted: no descriptor table in exe; .fxo stores only RTT name; pso_cache.xml payload is GetCachedBlob (1,588 payloads, 0 desc signatures) — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:658
- Earlier claim (line 179) "per-target format not in EXE" superseded by later "formats are code immediates" (line 722) — both recorded — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:179
- MSAA: no sample-count field in targets; shader define MSAA_ENABLED / SHADER_AA_SAMPLES built by 0x141e98260; no reachable ResolveSubresource; but PSO SampleDesc uses DAT_1462bc600+0x318 when sub-target +0x34==6 (so configurable) — contradiction recorded — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:183
#### Device layer
- Flip-model swapchain FLIP_DISCARD 2 buffers, ALLOW_MODE_SWITCH, SCALING_STRETCH, ALPHA_MODE_IGNORE, SampleDesc {1,0}, MakeWindowAssociation(hwnd,7), Present(sync,0); FL 12_0 only; committed resources DEFAULT heap, COMMON buffers, DEPTH_WRITE depth; submit Close->ExecuteCommandLists->Signal; ResourceBarrier never called in device layer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:188
- Contradiction: device-layer section says 45 format mappings; counts table says 46 — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:194
#### Binding model
- No static register map in binary; root signatures built per effect from .fxo declarations (0x141d63cc0), FNV-1a-32 hashed, cached +0x238, D3D12SerializeRootSignature(v1); CBs resolved by name (cbPerFrame, cbCamera, cbPerContext, cbMaterial*, cbTerrainRenderParams, cbTerrainNode); effect language tokens at 0x145210570 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:199
- Pass state binder 0x141cdd* functions contain no D3D12 calls (TLS ctx +0x128/+0x130/+0x168 writes, 3 virtual dispatches); delegates to resource->vtable[0x50]; pass+0x30d8/+0x30e0/+0x30e4 single-entry redundant-bind cache (texture,state,subresource) init (0,-1,-1); no explicit barrier — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:485
- Render-state enums built by 0x141ce2c30 into DAT_1451f39a0 (47 entries): ZEnable 1, ZFunc 2, ZWriteEnable 3, FillMode 4, CullMode 5, AlphaBlendEnable 6, IndependentBlendEnable 7, AlphaToCoverageEnable 8, SrcBlend 9 ... ColorWriteEnable 0x21, sampler 0x22-0x2c; values Bool 0/1, Comparison NEVER 2..ALWAYS 9, BlendOp ADD 10..MAX 14, Blend ZERO 15..INV_SRC1_ALPHA 29, Cull CW 30->FRONT, CCW 31->BACK, NONE 32, StencilOp KEEP 33..INVERT 37, Fill SOLID 38/WIREFRAME 39, Address WRAP 40..BORDER 43, Filter POINT 44/LINEAR 45/ANISOTROPIC 46 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:522
- PSO state struct = D3D12_GRAPHICS_PIPELINE_STATE_DESC 0x290 B: +0x78 BlendState, +0x1c0 SampleMask, +0x1c4 Rasterizer, +0x1f0 DepthStencil, +0x240 NumRenderTargets, +0x244 RTVFormats[8], +0x264 DSVFormat, +0x268 SampleDesc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:541
#### Shader manager
- CShaderManager manager id 4, CRenderEngine12::CreateManager 0x141d378e0 case 4 new(0x260) ctor 0x141e97670 singleton DAT_1462d7880; vtables 0x1451f2fa0 (28) / 0x1451f3088 (15); +0x228 wstring->CEffectFile* map; +0x238 FNV1a32 root-sig cache; +0x248 static samplers stride 0x34; +0x200 PSO creator; slots Create 3 (141d57a40), Release 4 (141d57c60), Update 12 (141d57d80 flushes pso_cache.xml), SetShaderModelDefines 15 (141d581e0), CollectStaticSamplers 26 (141d5a6b0), UnloadEffect 27 (141d5a820) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:370
- No CreateVertexShader/PixelShader; DXBC into PSO desc; D3DCompile/D3DCreateBlob dead imports; input-layout semantics table 0x1451fd4a0 (8 names), formats 0x1451f4f30, slot class 0x1451f4038, element stride 0x20 (note: RD3D-ANIMATION gives semantic table at 0x1451ec520 — contradiction) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:387
- pso_cache.xml in <root>data/shaders/ (+0xe0), written when idle and >= 10,000 frames since last write; root-sig cache no cap/LRU; hot reload 141e98090 (slot 25) excludes names containing L"gui" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:395
#### .fxo schema
- EffectFile 0x1451eacf8 (FUN_141cdd660): GlobalDefines 0x1451ec398, LocalDefines 0x1451ec388 {Name,Value}; Shaders 0x1451ec3c0 {Name,Values,Type,NextType,SourceHash,ByteCodeSize,ByteCode}; RenderStateBlocks 0x1451ec3a8 (FUN_141f31db0); SamplerStateBlocks 0x1451ec3d8; LocalResourceConstants 0x1451ec2b8 {Name,Format,Type,Index} (FUN_141e31310); GlobalResourceConstants 0x1451ec340; LocalConstantBuffers 0x1451ec328; GlobalConstantBuffers 0x1451ec370; TemplateConstantBuffers 0x1451ec358; Techniques 0x1451ec3c8 (FUN_141d4f340 -> FUN_141e30890): Name, VertexLayout 0x1451ed5c8, Topology 0x1451ed540 (18-entry enum 0x145f04710, default PointList), RenderTargets0..7 (stride 0x28), Passes, RootSignatureName 0x1451f8570, RootSignature 0x1451ed580 {TemplateName,RootFlags,Parameters,ContainsGlobalDescTable}; Pass FUN_141e2b030 shaders VS/HS/DS/GS/PS/CS each {Name,PrecompiledShaderFileName,NextType,UniformParameterValues,SourceHash}, StateBlocks{StateBlockName0..7} — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:425
- RT slot 40 B (FUN_141f31e80): +0x00 Type (1 predefined, 2 dynamic), +0x04 Predefined RTT name or DynamicColor0..7 (+0x04..+0x20) + DynamicDepth (+0x24) as EFormat names (1 D16, 2 D24S8, 3 D32FS8, 4 D32F, 29 R32G32B32A32F, 45 NULL); RTT name->index FUN_141c43310; FUN_141e30890 is technique serializer, FUN_14009c2d0 u16->string getter (not a format source); predefined slot has no format field — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:451
#### .text1 coverage
- .text 82,608,128 B 217,630 functions 93.4% coverage; .text1 320,851,968 B RWX 54,705 functions 10.2%; thunks 0x14f9b28a0, 0x14f97a4b0, 0x14f931440 land there — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:705

### From batch-19

#### Exe constants checked at instruction boundaries (exe image base 0x140000000)
- Shadow-map constructor writes [rbx+0x1e4] and [rbx+0x1e8] = 0x800 at 0x141e9dbc4 / 0x141e9dbce (final value 2048); the same constructor (head 0x141e9da70) first writes 0x600 at 0x141e9dac0 / 0x141e9daca, 260 B earlier — [PROVEN] (exe_bytes disasm) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:109-110
- Shadow descriptor copies [r14+0x1e4] / [r14+0x1e8] at 0x141ea0604 / 0x141ea060e — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:111
- Residency budget compare `cmp dword ptr [rdi+0x24], 0x5000000` (80 MiB) + jle 0x14f99394f at 0x14f993842 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:112
- f32 2.2 (0x400ccccd) at 0x14550da78 used as gamma — [PROVEN value; consumer LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:113
- f32 0.5 at 0x14550d700 (coarse-height 2 texels per world unit) — [PROVEN value; consumer LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:114
- f32 256.0 at 0x14550de70 = the 256 normalisation in shipped cNormalScale — [PROVEN value; link LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:115
- f32 {0,1,0,1} at 0x14550f3d0 = single-partition shadow division — [PROVEN value; consumer LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:116
- Prop shader-type name table: 9-entry pointer table at 0x1451f17f0: [0]SimplePBR [1]Plant [2]Grass [3]Pebble [4]Arctic [5]Decal [6]Terrain [7]Decal Detail [8]Impostor; slot 5 -> 0x1451e8d14 "Decal" — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:118
- Swap-chain buffer count: `mov dword ptr [rbx+0x23c], 2` at 0x141d4627e inside CDevice3D12::SetupSwapChain 0x141d461d0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:119
- 0x141d60fda `movss xmm0,[rip+0x37ac886]`: boundary confirmed, loaded value not established — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:120
- 0x141e98a02 reads [rax+0x60] and branches (called MSAA_ENABLED/AA_SAMPLES in viewer ChooseMsaaSamples); meaning not established — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:122-124,229
- 0x141e59b0 (claimed RENDERENGINE_SET_CLEARCOLOR) bytes are a push/pop thunk in .xtext — [UNKNOWN; address likely mistyped] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:124-125
- cDarkeningFactor / cGammaAdjust = 1.0 claimed at 0x141ee6030 / 0x141e678a0 — not disassembled by this audit — [UNKNOWN (claim unverified)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:125-126,228
- Contradiction: viewer Dx12Viewer.cs:398-400 says those two post constants are UNKNOWN while PostEffects.cs:43-53 says verified 1.0 — [contradiction recorded] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:205-208
- ShadowPass MapFormat D32_Float vs engine RT_SHADOW_DEPTH: descriptor build at 0x141ea05d0 leaves both candidate slots self-consistent, create call is indirect virtual — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:227
- Shadow: six values from shipped shadow.fx / functions_shadow.fxh lines — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:148
- Sky scattering cbuffer: ScatteringRegisterCount 28 = constants_scattering.fxh:18-33 (0x70 B) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:146
- Lighting: Sunrise 0.25 / Sundown 0.75 / 1/13 from functions_pbr_lighting.fxh:21-36 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:153
- Shading takes ambient/diffuse independently of light direction: functions_pbr_lighting.fxh:54 `diffuse = EnvIrradiance(...)*diffuseColor*cLgtAmbient`; direction only in functions_lighting_base.fxh:1006 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DATA-VS-CODE-VIEWER.md:185-187
- Engine log severity strings (8 levels EMERGENCY..DEBUG) at 0x145e64870 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:79
- Engine ini has LoadRenderDocDLL switch (parsed by viewer EngineIni.cs:219, unused) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:164
- Engine log modules rd3d/rdsdk/rdui/rdgs/rdto/rdgc/rdnet — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:81
- Engine hashes file.db with MD5 in rdsdk::CInOutBinary::ReadFromFile 0x14009c4b0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-READER-SPEED-2026-11-07.md:237-238 (file line 30 of that file)
- Shipped samplers: DEFINESAMPLER sets no LOD range (defines.fxh:236-243) -> MaxLOD unbounded on 17 static samplers — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-NEXT-CHAT-2026-11-07.md:17
- Render message table: 339 render opcodes with names + dispatcher cases (tools/annore/render_opcodes.py; doc ANNO1800-RENDER-MESSAGES.md/.tsv) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-NEXT-CHAT-2026-11-07.md:32
- d3d12 message 989 (CheckFeatureSupport superseded under Agility 1.620) open warning — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-NEXT-CHAT-2026-11-07.md:41
#### Shader constants cited by viewer audit (HARDCODE-VIEWER-REST)
- shadow.fx:449 shadowNearPlane 1.0; :450 shadowFarPlane 800.0; :433 zOffset 10.0 (used :439-440) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:229-231
- functions_shadow.fxh:312 zBias = 0.0004*AbsPow(avgLength,1/3); :12 MAX_SHADOW_DISTANCE_WS 500.0; :23 SHADOW_CASCADE_OVERLAP_FACTOR 1.1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:232-234
- Shadow ctor 141e9da70 writes +0x1e4/+0x1e8 = 0x800; 141ea05d0 copies into descriptor — [LEAD; see exact instruction addresses above] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:228
- sky.fx:228 cloudIntensity 2.0; sky shader body from sky.fx / include/functions_sky.fxh / functions_scattering.fxh — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:236-238
- Ambient scalar graphs carry constant grey 0.627451 in rgb (moderate_global_03.xml:153-157) — [LEAD (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:239
- Model shader: DIFFUSE_ENABLED=0 -> constant 0.5 (include/model_common.fxh:325,361); ALPHA_REF 0.3 (include/model_materials.fxh:39) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:242-243
- Color grading LUT 32^3 laid out (0,0)-(1024,32) as 32 slices of 32x32 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:244
- Failure highlight config: engine.ini Debugging/FailureConfigFileName — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:247
- Quality LOD ladder: <LOD0>..<LOD4> in enginesettings/default.xml:3-77; UltraHigh 30/60/100/200/600; compiled fallback [20,60,140,200,400] at 0x141C720F0; FUN_141e50380 scans 5 slots, returns 5 (not drawn) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:216-217,249,321
- Tier names QualityLevel0..4 in document; English tier labels INFERRED — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:218,250
- Projection near/far pair is engine cProjDesc (constants.fxh:218); runtime values not recovered — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:263
- Engine render-target clear colour not recovered — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:206
- Sky sphere generator not recovered; dummy 4x4 BC3 cube bound behind cSkyParams flag — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:267-268
- Sky atmosphere producers not recovered (RelativeCameraHeight, CameraHeightFactor, SunCosOuterAngle, SunFalloff, SunFactor, Factor, TimeOfDay, DayNight) — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:269
- LinearToGamma 1/2.2 (include/functions.fxh:107-109, posteffect_aa_bloom.fx:465); psTerrain signed-chroma tint decode 0.701/0.172/0.357/0.886 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:281-282
- EyeAdaptationSettings fields from FUN_141e83f50 immediates; Bloom reads BloomBias/BloomBrightness/PostBlur from document — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:288
#### Struct / function identity notes (PROJECT-AUDIT-TOOLS)
- FUN_141c3f7b0 is NOT CEngineSettings (instruction-level evidence in tools/annore/apply_types.py:22-28, :367-374); FUN_141dab7f0 is bool f(void), 19 bytes, no params — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:249-263
- CEngineSettings struct fields in apply_types cited only as "map +0xNN" (no address); suggested citation form 0x141c34cd0 + offset (alloc 0x1B8) — [LEAD (unproven field map)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:244-255
- .text1 (0x14f9...) functions absent from decompiler corpus; decompiler "eliminate unreachable code" drops .text1 blocks — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:186-194; PROJECT-AUDIT-SEQUENCE.md:29-31

### From batch-23

#### Render message interface
- Gameplay posts to per-thread rd3d::CMessageQueue (begin(opcode) vtable +0x30, append +0x38, submit +0x40); frame thread drains; `ProcessRenderMessage 0x141c46150` (55,876 B; Ghidra decomp failed) dispatches via jump table — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:8 *(addresses also in §1-8)*
- Opcode name table `0x1451f0d10` (8-B char*, 0x153 entries); dispatcher cases `0x141c53648` (4-B RVA + 0x140000000, CMP EDX,0x152); names re-verified 339/339 vs exe sha256 c323fd6b…da1e7; name pool contiguous `0x1451e5330..0x1451e859d` in opcode order after ProcessSession* strings; opcodes 0x112 and 0x113 share name; raw TSV research/anno1800/old-docs/engine/ANNO1800-RENDER-MESSAGES.tsv; generator tools/annore/render_opcodes.py — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:16
- Group counts: OBJECT 40, PHOENIX 39, TERRAIN 22, MISC 21, RENDERENGINE 20, DEBUG 18, GUI 18, AMBIENT 15, PROP 13, SESSION 11, TEXTURE 10, CONFIG 10, STREET 9, ENVIRONMENT 8, MOVIE 7, SCENE 7, STATISTICS 7, BORDERLINE 5, POSTEFFECT 5, PROPGRID 4, WATER 4, INLANDWATER 4, CAMERA 4, UNDISCOVERED 4, BORDER 4, GLOBAL 3, RENDERTARGET 3, VERTEX 3, INDEX 3, GROUND 3, PHYSICS 3, MESSAGE 2, EFFECT 2, ENGINESETTINGS/RI/SKY/RESOURCELOADER/ADD/MODULAR/CLEAR/SPAWN 1 each — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:46
- PHOENIX_EXPERIMENTAL_* 0xe7..0xf2 all dispatch to the same case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:325
- 0x076 PROP_SET_FLAGS posted by rdgs::CRegrowManager::CutTree `0x1408d59c0` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:212
- 0x081 SESSION_CREATE_TERRAIN payload 3 x u32 WorldSizeX, WorldSizeY, sessionObjectId — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:223
#### Every opcode (name, dispatcher case) — PROVEN table bytes; handler/payload not recovered unless noted
- opcode 0x000 `MESSAGE_QUEUE_EXECUTE` case `0x141c46190` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:94
- opcode 0x001 `MESSAGE_QUEUE_CLEAR` case `0x141c461e0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:95
- opcode 0x002 `GLOBAL_MAKE_RAY` case `0x141c4622a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:96
- opcode 0x003 `GLOBAL_CURSOR_INTERSECT` case `0x141c462b5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:97
- opcode 0x004 `GLOBAL_RAY_INTERSECT` case `0x141c46331` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:98
- opcode 0x005 `RENDERENGINE_BEGIN_FRAME` case `0x141c463d8` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:99
- opcode 0x006 `RENDERENGINE_END_FRAME` case `0x141c46453` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:100
- opcode 0x007 `RENDERENGINE_CAPTURE_STATISTICS` case `0x141c4646b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:101
- opcode 0x008 `RENDERENGINE_UPDATE_SETTINGS` case `0x141c464b9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:102
- opcode 0x009 `RENDERENGINE_FORCE_LOD_THIS_FRAME` case `0x141c46536` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:103
- opcode 0x00a `RENDERENGINE_FORCE_LOD` case `0x141c46585` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:104
- opcode 0x00b `RENDERENGINE_ADD_FLAGS` case `0x141c465d4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:105
- opcode 0x00c `RENDERENGINE_REMOVE_FLAGS` case `0x141c46625` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:106
- opcode 0x00d `RENDERENGINE_ADD_ENABLE_FLAGS` case `0x141c46679` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:107
- opcode 0x00e `RENDERENGINE_REMOVE_ENABLE_FLAGS` case `0x141c466f4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:108
- opcode 0x00f `RENDERENGINE_SET_ENABLE_FLAGS` case `0x141c4676f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:109
- opcode 0x010 `RENDERENGINE_SET_MANAGED_RENDER_FLAGS` case `0x141c467ea` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:110
- opcode 0x011 `RENDERENGINE_SET_CLEARCOLOR` case `0x141c46832` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:111
- opcode 0x012 `RENDERENGINE_SET_GAMMA` case `0x141c46880` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:112
- opcode 0x013 `RENDERENGINE_ARE_ESSENTIALS_LOADED` case `0x141c468cc` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:113
- opcode 0x014 `RENDERENGINE_GET_LOADING_STATUS` case `0x141c468e4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:114
- opcode 0x015 `RENDERENGINE_CAPTURE_SCREEN` case `0x141c4692f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:115
- opcode 0x016 `RENDERENGINE_CAPTURE_START` case `0x141c469ba` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:116
- opcode 0x017 `RENDERENGINE_CAPTURE_STOP` case `0x141c46a24` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:117
- opcode 0x018 `RENDERENGINE_SET_SHADER_INITS_PER_FRAME` case `0x141c46a40` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:118
- opcode 0x019 `ENGINESETTINGS_GET_VIEW_DISTANCE` case `0x141c46a8f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:119
- opcode 0x01a `RENDERTARGET_CREATE` case `0x141c46ada` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:120
- opcode 0x01b `RENDERTARGET_DELETE` case `0x141c46c43` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:121
- opcode 0x01c `RENDERTARGET_SAVE_TO_FILE` case `0x141c46cb6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:122
- opcode 0x01d `TEXTURE_CREATE` case `0x141c46dab` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:123
- opcode 0x01e `TEXTURE_CREATE_BY_DESC` case `0x141c46e67` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:124
- opcode 0x01f `TEXTURE_RELEASE` case `0x141c46f5f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:125
- opcode 0x020 `TEXTURE_UPDATE` case `0x141c46faf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:126
- opcode 0x021 `TEXTURE_UPDATE_RECT` case `0x141c470a4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:127
- opcode 0x022 `TEXTURE_GET_IS_INITIALIZED` case `0x141c471d2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:128
- opcode 0x023 `TEXTURE_GET_SIZE` case `0x141c47222` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:129
- opcode 0x024 `TEXTURE_RELOAD_ALL` case `0x141c472aa` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:130
- opcode 0x025 `TEXTURE_ATLAS_ADD_TEXTURE` case `0x141c472bf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:131
- opcode 0x026 `TEXTURE_ATLAS_CLEAR` case `0x141c47340` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:132
- opcode 0x027 `VERTEX_BUFFER_CREATE` case `0x141c47355` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:133
- opcode 0x028 `VERTEX_BUFFER_RELEASE` case `0x141c4744c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:134
- opcode 0x029 `VERTEX_BUFFER_UPDATE` case `0x141c474bf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:135
- opcode 0x02a `INDEX_BUFFER_CREATE` case `0x141c4754c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:136
- opcode 0x02b `INDEX_BUFFER_RELEASE` case `0x141c4760a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:137
- opcode 0x02c `INDEX_BUFFER_UPDATE` case `0x141c4767d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:138
- opcode 0x02d `MOVIE_CREATE` case `0x141c4770a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:139
- opcode 0x02e `MOVIE_DELETE` case `0x141c47876` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:140
- opcode 0x02f `MOVIE_PLAY` case `0x141c478e4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:141
- opcode 0x030 `MOVIE_PAUSE` case `0x141c47934` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:142
- opcode 0x031 `MOVIE_GOTO_FRAME` case `0x141c479bc` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:143
- opcode 0x032 `MOVIE_GET_PLAYBACK_INFO` case `0x141c47a43` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:144
- opcode 0x033 `MOVIE_PLAYBACK_INFO_BY_FILENAME` case `0x141c47a93` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:145
- opcode 0x034 `SCENE_CREATE` case `0x141c47b18` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:146
- opcode 0x035 `SCENE_RELEASE` case `0x141c47b9c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:147
- opcode 0x036 `SCENE_SET_FLAGS` case `0x141c47dad` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:148
- opcode 0x037 `SCENE_ADD_FLAGS` case `0x141c47e34` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:149
- opcode 0x038 `SCENE_REMOVE_FLAGS` case `0x141c47ebb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:150
- opcode 0x039 `SCENE_SET_TIMEOFDAY` case `0x141c47bec` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:151
- opcode 0x03a `SCENE_SET_TIMEOFDAY_INTERPOLATED` case `0x141c47c74` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:152
- opcode 0x03b `CONFIG_ROOT_GET_PARAMETER` case `0x141c47f42` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:153
- opcode 0x03c `CONFIG_ROOT_SET_PARAMETER` case `0x141c48001` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:154
- opcode 0x03d `CONFIG_GET_PARAMETER` case `0x141c480c0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:155
- opcode 0x03e `CONFIG_SET_PARAMETER` case `0x141c481f4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:156
- opcode 0x03f `CONFIG_SAVE` case `0x141c4832a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:157
- opcode 0x040 `CONFIG_SAVE_AS` case `0x141c4837a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:158
- opcode 0x041 `CONFIG_SAVE_AS_OBJ` case `0x141c483fe` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:159
- opcode 0x042 `CONFIG_SAVE_AS_CFG` case `0x141c484cd` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:160
- opcode 0x043 `CONFIG_DELETE_DATA` case `0x141c485d8` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:161
- opcode 0x044 `CONFIG_SET_SPECIFIC_DATA` case `0x141c48623` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:162
- opcode 0x045 `OBJECT_CREATE` case `0x141c48754` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:163
- opcode 0x046 `RI_MSG_OBJECT_GET_CREATE_COUNT` case `0x141c488bd` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:164
- opcode 0x047 `OBJECT_SPAWN` case `0x141c488d5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:165
- opcode 0x048 `OBJECT_CONVERT` case `0x141c48a3c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:166
- opcode 0x049 `OBJECT_CONVERT_TO_SPLINE_BASED_MESH` case `0x141c48afb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:167
- opcode 0x04a `OBJECT_DELETE` case `0x141c48bf4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:168
- opcode 0x04b `OBJECT_RENDER` case `0x141c48c44` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:169
- opcode 0x04c `OBJECT_SET_POSITION` case `0x141c48c94` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:170
- opcode 0x04d `OBJECT_SET_ROTATION` case `0x141c48d18` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:171
- opcode 0x04e `OBJECT_SET_SCALE` case `0x141c48d9c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:172
- opcode 0x04f `OBJECT_SET_GLOBAL_FLAGS` case `0x141c48e24` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:173
- opcode 0x050 `OBJECT_SET_CONDITIONS` case `0x141c48ee2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:174
- opcode 0x051 `OBJECT_SET_DAMAGE` case `0x141c48fa0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:175
- opcode 0x052 `OBJECT_SET_COLOR` case `0x141c49028` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:176
- opcode 0x053 `OBJECT_SET_COLOR_INTERPOLATED` case `0x141c490af` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:177
- opcode 0x054 `OBJECT_SET_DYE_COLOR` case `0x141c491e3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:178
- opcode 0x055 `OBJECT_SET_SPECIAL_COLOR` case `0x141c4926a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:179
- opcode 0x056 `OBJECT_SET_RENDER_PROPERTIES` case `0x141c492f1` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:180
- opcode 0x057 `OBJECT_SET_RENDER_PROPERTIES_INTERPOLATED` case `0x141c49375` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:181
- opcode 0x058 `OBJECT_SET_PROPCONTAINER_YSCALE_INTERPOLATED` case `0x141c494a5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:182 — **confirmed 2026-12-29 (Job 151, animation-and-feedback.md): six payload values, calls `0x141c60170` at `0x141c495c9`; sent as game-message record type 14 by `0x140efbfd0` at `0x140efc251`.**
- opcode 0x059 `OBJECT_START_SEQUENCE` case `0x141c495de` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:183
- opcode 0x05a `OBJECT_START_SEQUENCE_RELATIVE` case `0x141c49753` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:184
- opcode 0x05b `OBJECT_START_SEQUENCE_PAIR` case `0x141c49889` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:185
- opcode 0x05c `OBJECT_START_SEQUENCE_PAIR_RELATIVE` case `0x141c49ab3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:186
- opcode 0x05d `OBJECT_STOP_SEQUENCE` case `0x141c49ca3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:187
- opcode 0x05e `OBJECT_SET_SEQUENCE_SPEED` case `0x141c49d61` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:188
- opcode 0x05f `OBJECT_SET_SEQUENCE_WEIGHT` case `0x141c49e20` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:189
- opcode 0x060 `OBJECT_SET_SEQUENCE_PAIR_WEIGHT` case `0x141c49edf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:190
- opcode 0x061 `OBJECT_SET_SEQUENCE_PAIR_WEIGHT_INTERPOLATED` case `0x141c4a016` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:191
- opcode 0x062 `OBJECT_START_SEQUENCE_SOUNDS` case `0x141c4a146` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:192
- opcode 0x063 `OBJECT_STOP_SEQUENCE_SOUNDS` case `0x141c4a196` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:193
- opcode 0x064 `OBJECT_INTERSECT` case `0x141c4a1e6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:194
- opcode 0x065 `OBJECT_RAY_INTERSECT` case `0x141c4a316` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:195
- opcode 0x066 `OBJECT_PRELOAD` case `0x141c4a446` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:196
- opcode 0x067 `OBJECT_START_TIMED_EFFECT` case `0x141c4a491` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:197
- opcode 0x068 `OBJECT_STOP_TIMED_EFFECT` case `0x141c4a60e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:198
- opcode 0x069 `OBJECT_SET_TEXTURE_ATLAS_INDEX` case `0x141c4a65e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:199
- opcode 0x06a `OBJECT_GENERATE_SPECULAR_OCCLUSION_MAP` case `0x141c4a719` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:200
- opcode 0x06b `OBJECT_GENERATE_IMPOSTOR_ATLASES` case `0x141c4a79d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:201
- opcode 0x06c `OBJECT_LINK` case `0x141c4a821` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:202
- opcode 0x06d `OBJECT_UNLINK` case `0x141c4a953` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:203
- opcode 0x06e `PROP_SET_REGROW_DURATION` case `0x141c4a9da` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:204
- opcode 0x06f `PROP_SAVE` case `0x141c4aa33` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:205
- opcode 0x070 `PROP_CREATE` case `0x141c4aa7e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:206
- opcode 0x071 `PROP_CONVERT` case `0x141c4abe8` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:207
- opcode 0x072 `PROP_DELETE` case `0x141c4aca6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:208
- opcode 0x073 `PROP_RENDER` case `0x141c4ad2d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:209
- opcode 0x074 `PROP_PRELOAD` case `0x141c4ad7d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:210
- opcode 0x075 `PROP_SET_VISIBLE` case `0x141c4adc8` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:211
- opcode 0x076 `PROP_SET_FLAGS` case `0x141c4ae50` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:212
- opcode 0x077 `PROP_SET_RENDER_PROPERTIES` case `0x141c4aed7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:213
- opcode 0x078 `PROP_SET_SCALE` case `0x141c4af5b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:214
- opcode 0x079 `PROP_INTERSECT` case `0x141c4afe3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:215
- opcode 0x07a `PROP_RAY_INTERSECT` case `0x141c4b09f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:216
- opcode 0x07b `PROPGRID_MODIFY` case `0x141c4b15b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:217
- opcode 0x07c `PROPGRID_CHUNK_REMAINING_CAPACITY` case `0x141c4b293` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:218
- opcode 0x07d `PROPGRID_ASSIGN_PROPSET` case `0x141c4b34f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:219
- opcode 0x07e `PROPGRID_GET_PROP_AT` case `0x141c4b40b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:220
- opcode 0x07f `SESSION_CREATE` case `0x141c4b4f7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:221
- opcode 0x080 `SESSION_DELETE` case `0x141c4b57b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:222
- opcode 0x081 `SESSION_CREATE_TERRAIN` case `0x141c4b5cb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:223
- opcode 0x082 `SESSION_DELETE_TERRAIN` case `0x141c4b689` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:224
- opcode 0x083 `SESSION_LOAD_ISLAND` case `0x141c4b6d9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:225
- opcode 0x084 `SESSION_CREATE_EMPTY_ISLAND` case `0x141c4b808` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:226
- opcode 0x085 `SESSION_FINALIZE_LOADING` case `0x141c4b8c3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:227
- opcode 0x086 `SESSION_SAVE` case `0x141c4b913` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:228
- opcode 0x087 `SESSION_LOADED` case `0x141c4bb0a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:229
- opcode 0x088 `SESSION_ACTIVATE` case `0x141c4bb92` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:230
- opcode 0x089 `SESSION_SET_PLAYABLE_AREA` case `0x141c4bbe2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:231
- opcode 0x08a `TERRAIN_INTERSECT` case `0x141c4bc66` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:232
- opcode 0x08b `TERRAIN_RAY_INTERSECT` case `0x141c4bd22` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:233
- opcode 0x08c `TERRAIN_SET_MATERIAL_SET` case `0x141c4be17` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:234
- opcode 0x08d `TERRAIN_SET_SHADING_PARAMS` case `0x141c4be9b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:235
- opcode 0x08e `TERRAIN_REFRESH` case `0x141c4bee6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:236
- opcode 0x08f `TERRAIN_SET_NODE_DATA` case `0x141c4bf6d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:237
- opcode 0x090 `TERRAIN_SET_MATERIAL_DATA` case `0x141c4c14a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:238
- opcode 0x091 `TERRAIN_SET_GRIT_DATA` case `0x141c4c363` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:239
- opcode 0x092 `TERRAIN_CLEAR_NODE_OBJECTS` case `0x141c4c493` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:240
- opcode 0x093 `TERRAIN_ADD_NODE_OBJECTS` case `0x141c4c58b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:241
- opcode 0x094 `TERRAIN_SET_NORMAL_PAGE_DATA` case `0x141c4c70d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:242
- opcode 0x095 `TERRAIN_SET_TINT_PAGE_DATA` case `0x141c4c87a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:243
- opcode 0x096 `TERRAIN_UPDATE_TINT_BASE_MAP` case `0x141c4ca1f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:244
- opcode 0x097 `TERRAIN_UPDATE_COARSE_HEIGHT_MAP` case `0x141c4cb16` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:245
- opcode 0x098 `TERRAIN_UPDATE_ACTIVE_MAP` case `0x141c4cc0d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:246
- opcode 0x099 `TERRAIN_NOTIFY_HEIGHT_CHANGE` case `0x141c4cd02` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:247
- opcode 0x09a `TERRAIN_SET_ISLAND_FLAGS` case `0x141c4cd87` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:248
- opcode 0x09b `TERRAIN_DISABLE_BAKE_LIMIT_THIS_FRAME` case `0x141c4ce0e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:249
- opcode 0x09c `TERRAIN_ENABLE_MESH_CLUSTER_CACHE` case `0x141c4ce2c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:250
- opcode 0x09d `TERRAIN_SET_UNEVEN_PREVIEW` case `0x141c4ce86` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:251
- opcode 0x09e `TERRAIN_VEGETATE_MASK_INITIALIZE` case `0x141c4cf46` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:252
- opcode 0x09f `TERRAIN_VEGETATE_MASK_UPDATE` case `0x141c4cfca` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:253
- opcode 0x0a0 `WATER_INFO_UPDATE` case `0x141c4d0bd` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:254
- opcode 0x0a1 `WATER_CHUNKS_UPDATE` case `0x141c4d25f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:255
- opcode 0x0a2 `WATER_SET_DESC_FFT` case `0x141c4d399` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:256
- opcode 0x0a3 `WATER_SET_WATER_INFO_DEBUG_MODE` case `0x141c4d450` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:257
- opcode 0x0a4 `INLANDWATER_CREATE` case `0x141c4d4a9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:258
- opcode 0x0a5 `INLANDWATER_UPDATE` case `0x141c4d5d7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:259
- opcode 0x0a6 `INLANDWATER_DELETE` case `0x141c4d6cb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:260
- opcode 0x0a7 `INLANDWATER_SET_HEIGHT_OFFSET` case `0x141c4d71b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:261
- opcode 0x0a8 `DEBUG_CREATE_OBJECT` case `0x141c4d7a3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:262
- opcode 0x0a9 `DEBUG_DELETE_OBJECT` case `0x141c4d827` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:263
- opcode 0x0aa `DEBUG_RENDER_OBJECT` case `0x141c4d877` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:264
- opcode 0x0ab `DEBUG_SET_DESC` case `0x141c4d8c7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:265
- opcode 0x0ac `DEBUG_SET_LINES` case `0x141c4d94b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:266
- opcode 0x0ad `DEBUG_SET_TRIANGLES` case `0x141c4da2d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:267
- opcode 0x0ae `DEBUG_SET_INSTANCE_DATA` case `0x141c4db0f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:268
- opcode 0x0af `DEBUG_DRAW_LINES` case `0x141c4dba6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:269
- opcode 0x0b0 `DEBUG_DRAW_TRIANGLES` case `0x141c4dcc5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:270
- opcode 0x0b1 `DEBUG_DRAW_POLYGON` case `0x141c4dde4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:271
- opcode 0x0b2 `DEBUG_DRAW_BOX` case `0x141c4de73` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:272
- opcode 0x0b3 `DEBUG_DRAW_CIRCLE` case `0x141c4df26` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:273
- opcode 0x0b4 `DEBUG_DRAW_SPHERE` case `0x141c4dfa9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:274
- opcode 0x0b5 `DEBUG_DRAW_CYLINDER` case `0x141c4e02c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:275
- opcode 0x0b6 `DEBUG_DRAW_CAPSULE` case `0x141c4e0e7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:276
- opcode 0x0b7 `DEBUG_DRAW_PLANE` case `0x141c4e1a2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:277
- opcode 0x0b8 `DEBUG_DRAW_CONE` case `0x141c4e221` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:278
- opcode 0x0b9 `DEBUG_DRAW_POST_EFFECT` case `0x141c4e2dc` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:279
- opcode 0x0ba `GUI_CREATE_FONT` case `0x141c4e3a7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:280
- opcode 0x0bb `GUI_DELETE_FONT` case `0x141c4e42b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:281
- opcode 0x0bc `GUI_FONT_SET_OUTLINE_COLOR` case `0x141c4e625` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:282
- opcode 0x0bd `GUI_SET_ICON_TECHNIQUE` case `0x141c4e6f9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:283
- opcode 0x0be `GUI_SET_ICON_TECHNIQUE_INTERPOLATED` case `0x141c4e746` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:284
- opcode 0x0bf `GUI_SET_ICON_HIGHLIGHTCOLOR` case `0x141c4e6ac` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:285
- opcode 0x0c0 `GUI_SET_TEXTURE` case `0x141c4e801` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:286
- opcode 0x0c1 `GUI_SET_TEXTURE_MASK` case `0x141c4e851` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:287
- opcode 0x0c2 `GUI_SET_RENDERTARGET` case `0x141c4e8a1` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:288
- opcode 0x0c3 `GUI_SET_RENDERTARGET_MASK` case `0x141c4e8f1` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:289
- opcode 0x0c4 `GUI_ADD_GUIXELS` case `0x141c4e978` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:290
- opcode 0x0c5 `GUI_DRAW_TEXT` case `0x141c4e47b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:291
- opcode 0x0c6 `GUI_DRAW_SYSTEM_TEXT` case `0x141c4e56f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:292
- opcode 0x0c7 `GUI_DRAW_TEXT_SCALED` case `0x141c4e9c3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:293
- opcode 0x0c8 `GUI_DRAW_TEXT_PROJECT` case `0x141c4eb33` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:294
- opcode 0x0c9 `GUI_DRAW_SYSTEM_TEXT_PROJECT` case `0x141c4ec27` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:295
- opcode 0x0ca `GUI_SET_CLIPRECT` case `0x141c4ecdc` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:296
- opcode 0x0cb `GUI_RESTORE_CLIPRECT` case `0x141c4ed27` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:297
- opcode 0x0cc `PHOENIX_SET_BLEND_MODE` case `0x141c4ed3c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:298
- opcode 0x0cd `PHOENIX_SET_RENDER_MODE` case `0x141c4ed89` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:299
- opcode 0x0ce `PHOENIX_SET_TEXTURE` case `0x141c4edd6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:300
- opcode 0x0cf `PHOENIX_SET_RENDER_TARGET` case `0x141c4eec4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:301
- opcode 0x0d0 `PHOENIX_SET_MOVIE` case `0x141c4ef4b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:302
- opcode 0x0d1 `PHOENIX_SET_PRETRANSFORMED_MATRIX` case `0x141c4efd2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:303
- opcode 0x0d2 `PHOENIX_BEGIN_RENDERING` case `0x141c4f01d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:304
- opcode 0x0d3 `PHOENIX_END_RENDERING` case `0x141c4f032` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:305
- opcode 0x0d4 `PHOENIX_RENDER` case `0x141c4f047` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:306
- opcode 0x0d5 `PHOENIX_SET_SOFT_MASKS` case `0x141c4f1ef` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:307
- opcode 0x0d6 `PHOENIX_BEGIN_DISTANCE_FIELD` case `0x141c4f23d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:308
- opcode 0x0d7 `PHOENIX_END_DISTANCE_FIELD` case `0x141c4f288` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:309
- opcode 0x0d8 `PHOENIX_SET_ALPHA_TEST` case `0x141c4f29d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:310
- opcode 0x0d9 `PHOENIX_BEGIN_EFFECT_BLUR` case `0x141c4f323` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:311
- opcode 0x0da `PHOENIX_BEGIN_EFFECT_COLORIZE` case `0x141c4f36e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:312
- opcode 0x0db `PHOENIX_BEGIN_EFFECT_GLOW` case `0x141c4f3b9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:313
- opcode 0x0dc `PHOENIX_BEGIN_EFFECT_DROP_SHADOW` case `0x141c4f404` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:314
- opcode 0x0dd `PHOENIX_BEGIN_EFFECT_WORLD_POSITIONING` case `0x141c4f44f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:315
- opcode 0x0de `PHOENIX_BEGIN_EFFECT_OBJECT_LINK` case `0x141c4f49a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:316
- opcode 0x0df `PHOENIX_BEGIN_EFFECT_TEXTURE_SCROLL` case `0x141c4f4e8` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:317
- opcode 0x0e0 `PHOENIX_BEGIN_EFFECT_MATRIX_TRANSFORM` case `0x141c4f533` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:318
- opcode 0x0e1 `PHOENIX_BEGIN_EFFECT_ISLAND_SHADING` case `0x141c4f57e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:319
- opcode 0x0e2 `PHOENIX_BEGIN_EFFECT_BLINK` case `0x141c4f5c9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:320
- opcode 0x0e3 `PHOENIX_END_EFFECT` case `0x141c4f614` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:321
- opcode 0x0e4 `PHOENIX_BEGIN_BACKGROUND_BLUR` case `0x141c4f65f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:322
- opcode 0x0e5 `PHOENIX_END_BACKGROUND_BLUR` case `0x141c4f674` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:323
- opcode 0x0e6 `PHOENIX_RENDER_SPRITES` case `0x141c4f689` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:324
- opcode 0x0e7 `PHOENIX_EXPERIMENTAL_BEGIN_RENDER_SCENES` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:325
- opcode 0x0e8 `PHOENIX_EXPERIMENTAL_END_RENDER_SCENES` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:326
- opcode 0x0e9 `PHOENIX_EXPERIMENTAL_BEGIN_SCENE` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:327
- opcode 0x0ea `PHOENIX_EXPERIMENTAL_END_SCENE` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:328
- opcode 0x0eb `PHOENIX_EXPERIMENTAL_SET_RENDER_BUFFERS` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:329
- opcode 0x0ec `PHOENIX_EXPERIMENTAL_SET_TEXTURES` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:330
- opcode 0x0ed `PHOENIX_EXPERIMENTAL_SET_MOVIES` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:331
- opcode 0x0ee `PHOENIX_EXPERIMENTAL_SET_SOFTMASKS` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:332
- opcode 0x0ef `PHOENIX_EXPERIMENTAL_SET_SOFTMASK_INDICES` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:333
- opcode 0x0f0 `PHOENIX_EXPERIMENTAL_SET_EFFECTS` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:334
- opcode 0x0f1 `PHOENIX_EXPERIMENTAL_SET_EFFECT_INDICES` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:335
- opcode 0x0f2 `PHOENIX_EXPERIMENTAL_SET_DRAW_CALLS` case `0x141c53638` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:336
- opcode 0x0f3 `CAMERA_SET` case `0x141c4f762` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:337
- opcode 0x0f4 `CAMERA_MOVE` case `0x141c4f81b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:338
- opcode 0x0f5 `CAMERA_ROTATE` case `0x141c4f8dc` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:339
- opcode 0x0f6 `CAMERA_ZOOM` case `0x141c4f99d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:340
- opcode 0x0f7 `AMBIENT_SET_DESC` case `0x141c4fa26` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:341
- opcode 0x0f8 `AMBIENT_SET_GLOBAL` case `0x141c4faab` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:342
- opcode 0x0f9 `AMBIENT_SET_DEFAULT` case `0x141c4fb2a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:343
- opcode 0x0fa `AMBIENT_SET_NORTHSOUTH` case `0x141c4fbaf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:344
- opcode 0x0fb `AMBIENT_DISABLE_NORTHSOUTH` case `0x141c4fc6c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:345
- opcode 0x0fc `AMBIENT_CREATE_AREA` case `0x141c4fcf4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:346
- opcode 0x0fd `AMBIENT_DELETE_AREA` case `0x141c4fdaf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:347
- opcode 0x0fe `AMBIENT_SET_AREA` case `0x141c4fe36` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:348
- opcode 0x0ff `AMBIENT_AREA_SET_POSITION` case `0x141c4feba` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:349
- opcode 0x100 `AMBIENT_UPDATE_ENVIRONMENT_MAP` case `0x141c4ff3e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:350
- opcode 0x101 `AMBIENT_STORE_ENVIRONMENT_MAP` case `0x141c4ffae` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:351
- opcode 0x102 `AMBIENT_RESET_ENVIRONMENT_MAP` case `0x141c4ffc3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:352
- opcode 0x103 `SKY_UPDATE_TEXTURES` case `0x141c4ffdf` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:353
- opcode 0x104 `ENVIRONMENT_SET_SNOW_DENSITY` case `0x141c4fff4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:354
- opcode 0x105 `ENVIRONMENT_SET_RAIN_DENSITY` case `0x141c5007d` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:355
- opcode 0x106 `ENVIRONMENT_SET_RAIN_GUSTS` case `0x141c50106` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:356
- opcode 0x107 `ENVIRONMENT_SET_WETNESS` case `0x141c5018f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:357
- opcode 0x108 `ENVIRONMENT_SET_WIND_STRENGTH_DELTA` case `0x141c50218` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:358
- opcode 0x109 `ENVIRONMENT_SET_WIND_DIR_INTERPOLATED` case `0x141c5026a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:359
- opcode 0x10a `ENVIRONMENT_SET_LIGHTNING_DESC` case `0x141c50365` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:360
- opcode 0x10b `AMBIENT_SET_WATER_QUALITY` case `0x141c503c5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:361
- opcode 0x10c `AMBIENT_SET_AIR_QUALITY` case `0x141c5044e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:362
- opcode 0x10d `AMBIENT_SET_SOIL_QUALITY` case `0x141c504d7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:363
- opcode 0x10e `ENVIRONMENT_POLLUTION_MAP_UPDATE` case `0x141c50560` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:364
- opcode 0x10f `GROUND_EFFECT_FOGBANK_CREATE` case `0x141c505f7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:365
- opcode 0x110 `GROUND_EFFECT_FOGBANK_UPDATE` case `0x141c506eb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:366
- opcode 0x111 `GROUND_EFFECT_FOGBANK_DELETE` case `0x141c507df` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:367
- opcode 0x112 `UNDISCOVERED_INITIALIZE` case `0x141c50866` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:368
- opcode 0x113 `UNDISCOVERED_INITIALIZE` case `0x141c508ee` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:369
- opcode 0x114 `UNDISCOVERED_UPDATE` case `0x141c509af` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:370
- opcode 0x115 `UNDISCOVERED_SET_DESC` case `0x141c50a90` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:371
- opcode 0x116 `RESOURCELOADER_LOADING_COUNT` case `0x141c50b14` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:372
- opcode 0x117 `ADD_POINT_IMPULSE` case `0x141c50b65` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:373
- opcode 0x118 `PHYSICS_ENABLE_DEBUG_OUTPUT` case `0x141c50bb0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:374
- opcode 0x119 `PHYSICS_SPAWN_OBJECT` case `0x141c50bfe` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:375
- opcode 0x11a `PHYSICS_SPAWN_OBJECTS` case `0x141c50cb7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:376
- opcode 0x11b `BORDERLINE_RENDER` case `0x141c50da9` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:377
- opcode 0x11c `BORDERLINE_RENDER_SINGLE` case `0x141c50e6e` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:378
- opcode 0x11d `BORDERLINE_RENDER_POSITION` case `0x141c50f2b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:379
- opcode 0x11e `BORDERLINE_RENDER_POSITION_LIST` case `0x141c50fe2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:380
- opcode 0x11f `BORDERLINE_RENDER_INTERSECTING` case `0x141c51064` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:381
- opcode 0x120 `BORDER_RECT_CREATE` case `0x141c5111b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:382
- opcode 0x121 `BORDER_RECT_DELETE` case `0x141c5116b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:383
- opcode 0x122 `BORDER_RECT_SET_DATA` case `0x141c511bb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:384
- opcode 0x123 `BORDER_RECT_RENDER` case `0x141c512eb` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:385
- opcode 0x124 `MISC_RENDER_ARROW` case `0x141c5133b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:386
- opcode 0x125 `MISC_RENDER_ARROW_OBJECT` case `0x141c515cd` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:387
- opcode 0x126 `MISC_RENDER_POINT_ARROW` case `0x141c51864` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:388
- opcode 0x127 `MISC_CREATE_WIRE` case `0x141c51a85` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:389
- opcode 0x128 `MISC_CREATE_WIRE_STATIC` case `0x141c51c20` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:390
- opcode 0x129 `MISC_DELETE_WIRE` case `0x141c51d45` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:391
- opcode 0x12a `MISC_RENDER_WIRE` case `0x141c51d95` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:392
- opcode 0x12b `MISC_CREATE_ROUTE` case `0x141c51de5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:393
- opcode 0x12c `MISC_DELETE_ROUTE` case `0x141c52055` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:394
- opcode 0x12d `MISC_RENDER_ROUTE` case `0x141c520a5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:395
- opcode 0x12e `MISC_RENDER_TERRAIN_LINE` case `0x141c520f5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:396
- opcode 0x12f `MISC_RENDER_TERRAIN_LINE_INTERPOLATED` case `0x141c521ab` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:397
- opcode 0x130 `MISC_SET_GLOBAL_BUILD_GRIDS_DESC` case `0x141c5234b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:398
- opcode 0x131 `MISC_SET_BUILD_GRID_STYLES` case `0x141c523a4` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:399
- opcode 0x132 `MISC_CREATE_BUILD_GRID` case `0x141c52402` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:400
- opcode 0x133 `MISC_DELETE_BUILD_GRID` case `0x141c52575` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:401
- opcode 0x134 `MISC_SET_BUILD_GRID_DESC` case `0x141c525c5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:402
- opcode 0x135 `MISC_SET_BUILD_GRID_PROPERTIES` case `0x141c52649` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:403
- opcode 0x136 `MISC_RENDER_BUILD_GRID` case `0x141c527bc` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:404
- opcode 0x137 `MISC_SET_BUILD_GRID_TILES` case `0x141c5280c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:405
- opcode 0x138 `MISC_CLEAR_BUILD_GRID_TILES` case `0x141c528a3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:406
- opcode 0x139 `STREET_UPDATE` case `0x141c528f3` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:407
- opcode 0x13a `STREET_UPDATE2` case `0x141c5298b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:408
- opcode 0x13b `STREET_UPDATE_OVERLAY` case `0x141c52a8a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:409
- opcode 0x13c `STREET_CLEAR_ALL` case `0x141c52b14` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:410
- opcode 0x13d `EFFECT_TILE_UPDATE` case `0x141c52b64` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:411
- opcode 0x13e `EFFECT_TILE_CLEAR_ALL` case `0x141c52c29` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:412
- opcode 0x13f `STREET_SET_STYLE` case `0x141c52c79` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:413
- opcode 0x140 `STREET_CHANGE_STYLE` case `0x141c52e1c` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:414
- opcode 0x141 `STREET_CLEAR_STYLES` case `0x141c52ed7` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:415
- opcode 0x142 `STREET_SHOW_OVERLAY` case `0x141c52f27` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:416
- opcode 0x143 `STREET_SET_MAX_CHUNKUPDATES_PERFRAME` case `0x141c52f7a` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:417
- opcode 0x144 `MODULAR_BORDERLINE` case `0x141c52fd6` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:418
- opcode 0x145 `CLEAR_MODULAR_BORDERLINES` case `0x141c530f5` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:419
- opcode 0x146 `SPAWN_GRID_HIGHLIGHT` case `0x141c53111` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:420
- opcode 0x147 `POSTEFFECT_SET_ENABLE_FLAGS` case `0x141c53194` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:421
- opcode 0x148 `POSTEFFECT_ADD_ENABLE_FLAGS_ONE_FRAME` case `0x141c5321b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:422
- opcode 0x149 `POSTEFFECT_ADD_ENABLE_FLAGS` case `0x141c532a2` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:423
- opcode 0x14a `POSTEFFECT_REMOVE_ENABLE_FLAGS` case `0x141c53329` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:424
- opcode 0x14b `POSTEFFECT_SET_PARAMETERS` case `0x141c533b0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:425
- opcode 0x14c `STATISTICS_SET_FLAGS` case `0x141c5346b` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:426
- opcode 0x14d `STATISTICS_ADD_FLAGS` case `0x141c534bd` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:427
- opcode 0x14e `STATISTICS_REMOVE_FLAGS` case `0x141c5350f` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:428
- opcode 0x14f `STATISTICS_BENCHMARK_STARTED` case `0x141c53563` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:429
- opcode 0x150 `STATISTICS_BENCHMARK_STOPPED` case `0x141c53578` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:430
- opcode 0x151 `STATISTICS_BENCHMARK_SEQUENCE_STARTED` case `0x141c53594` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:431
- opcode 0x152 `STATISTICS_BENCHMARK_SEQUENCE_STOPPED` case `0x141c535e1` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-MESSAGES.md:432

#### Namespaces and rd3d classes (exe symbol scan)
- Namespaces (string refs/classes): rdui 6,063/1,135; rdgs 1,589/294; rdsdk 139 (CLogger, CInOut); rd3d 128/55; rdse 18/1 CSoundEngine; rdnet 15 (CConnectionTo); rdps 12/6; rdgc 5/3 (CGameClient, CAreaGameJob, CSessionGameJob); rdlf 2/2; rdbb 1 CBloombergInterface; rdto 1 CToolOneDataLoader; rdtxt 1; 1,526 class symbols; rdgs::CGameManager exists (29) — [PROVEN (byte scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:9
- rd3d classes: CRenderInterface, CRenderEngine (0x410 B; 40 managers, 26 renderers), CSessionManager, CSession; CDevice3D, CDevice3D12 (0x330 B) with CCommandQueue12, CCommandList12, CCommandAllocatorPool12, CCommandManager12, CCommandContext12, CommandQueueFenceHandle12, CDescriptorHeap12, CFrameBuffer12, CFence12, CConstantBuffer12, CTexture12, CBreadcrumbBuffer12, descriptor/resource pools, CGPUInfo; CDevice3D11 (0x300 B, not executed); CShaderManager, CShaderManager12 (id 4, 0x260 B), CEffectFilePass12, CPostSequenceCompiler/Lexer/Parser, CConfigMaterialTransformData; CSessionTerrain, CTerrainIsland (0x6b8 B); CStreamedTexture (0xe0 B); CMiscRenderer, CParticleRenderer, CClothRenderer (id 0x05), CPhoenixRenderer (id 0x11) + 22 unnamed; CGhostObject, CLowPolyData, CClothEdgeTessellator, CUndiscoveredManager; COutputWindow, CBinkMovie, CStatisticsManager, CGUIFontWin, CMessageQueue, CAftermath, CAmdGpuServices; rdgs::CDebugRenderManager — sizes/roles LEAD — [PROVEN names / LEAD sizes+roles] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:22
#### Render loop
- host tick `0x1400e8640`; ApplyFrameParams `0x141c42600`; CRenderEngine::BeginFrame `0x141c40ce0` (TestDevice `0x141c40930`, managers +0xf0..+0x230, renderers +0x230..+0x300 EssentialsLoaded sweeps, 6 contexts at +0x28, managers BeginFrame +0x48, renderers +0x38; no pass execution); CRenderInterface::EndFrame `0x141c54c40` (`0x141c56340` = TRS->matrix math, flush label withdrawn); CRenderEngine::EndFrame `0x141c412f0` (EndFrame +0x40/+0x48/+0x50/+0x58, Prepare +0x18, reset RT lists `0x141c42b00`, graph entry `0x141c41f80` -> ExecutePassList `0x141c42170` (engine vtable slot 2; bind ctx+0x248, pass->Execute +0x28, per-pass child via AddChild `0x141da1a60`), finalize +0x60/+0x68/+0x70, present (*DAT_1462bc820+0xb0)(0,0,!loading)) — [PROVEN (decompiled, per old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:101
- Contradiction: `0x141da1a60` is named AddChild here and AddTerrainObject (vtable 0x1451fcd60) in DECODE-CBPERFRAME-POST — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:135
- Pass graph: 16 live phases, 91 sub-passes: 0x0b Z pre-pass 6; 0x0d SDSM 1; 4-7 shadow cascades 7 each; 8 reflections 5; 9 wave particles 1; 0x0a SSR 3; 2 opaque 17; 0x10 ocean 1; 3 transparent 18; 0x12 compute (FFT/physical waves/SSAO) 3; 0x0e vegetation generation 1 (no-op); 1 post + post-GUI 7 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:144
- Data sources: engine.ini RenderEngine; enginesettings/ ViewDistance + LODDistances per tier; ambientsettings/; material_sets/terra_01.xml 37 materials (28 ground + 9 vegetation); .a7m rd3d.data, gamedata.data (GlobalAmbientName), normalmaps/*.ctt height pages, meshes/*.tmc 16-B vertices — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:164
- .text1 320 MB at 10.2 % analysis; backend DX12 from runtime log — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHITECTURE.md:185

### From batch-24


#### Binary layout
- Anno1800.exe 430,808,600 B, SHA-256 c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7, image base 0x140000000, 18 sections — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:11-12,26
- Sections: .text 82,608,128 B; .text1 320,851,968 B RWX; .xtext 16,302,080 B; .rdata 6,811,648; .data 3,358,720; .link 2,904,064; .sxdata 3,358,720 — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:28
- .text1 RVA 0x682d000, vsize 0x131fc5c5, raw 0x131fc600 at file 0x62b7a00, CODE|EXEC|READ|WRITE; entropy 6.72-6.84 uniform (obfuscated/VM code, not encrypted); function at 0x159733930 in .text1 interns "NORMAL" via 0x144893e90; uses obfuscated constant data_149ae98fa ^ 0xd0013e38; .text1 reached via j_sub_ thunks — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:812-843
- No .pdata section: exception directory RVA 0x19a52000 size 0x3330c0 coincides with .data; 279,568 RUNTIME_FUNCTION entries — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:846-849; Old docs/E/ENGINE-EXE-KNOWLEDGE.md:30
- Mutable globals live in .rdata BSS tail (vsize 0x67f000 > raw 0x43f600, file-backed end 0x146294600): VFS 0x1462bc1b8, engine 0x1462d7748, active engine 0x1462d7888, inland-water 0x1462bc7b0; constants: opcode names 0x1451f0d10 (.xtext+0x327d10), vertex formats 0x145f24520 — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:850-855; Old docs/E/ENGINE-INPUT-ACTIONS.md:277-281
- Contradiction: .rdata header MEM_WRITE (0x200000C0) vs BN maps zero tail r-- unbound; unresolved — [UNKNOWN] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:283-297
- VA->file: .text raw -0xA00, .rdata raw -0x1600 for this build — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-CONSTANTS.md:79
- Imports 797 over 36 DLLs (KERNEL32 262, PYTHON35 141, USER32 75); exports 374 (dir RVA 0x19a45920); strings 110,261 (106,433 ASCII + 3,828 UTF-16LE) — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:32-34
- .xtext executable with zero .pdata entries = RTTI/vtable/string block — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:41-43
- Engine has no official name; binary namespaces rd3d; "Empire Engine" is Anno 117 only — [LEAD (old doc, public source)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:47-54
- Runtimes: C++/MSVC; static C libs (zlib, OpenSSL, libcurl, ANTLR3 for effect grammar); Python 3.5 (python35.dll, PyInit_Anno6 0x1415ec250, PyInit_TextSources 0x14120de80, PyInit_anno7 0x1415f0b30, PyInit_rdmath 0x1415f06c0, PyInit_scriptengine 0x1415f0e30, PyInit_uiscenes 0x14295c460); Lua 5.3 (string 0x1454aa9a0; benchmark.lua, json.lua as text); CEF/V8; no CLR/JVM — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:61-97
- Ghidra: 213,148 functions at import; 6-hour auto-analysis timed out at 272,473 functions, 342,095 symbols, 67,511 strings, 37,889,831 instructions — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:882-921

#### Call graph (whole population)
- 279,568 .pdata functions; 2,251,851 E8 sites; 1,155,392 mapped calls; 761,622 unique edges; 211,034 callers; 105,742 called; 173,826 never called directly; 1,040,300 E9 sites, 16,310 unique E9 edges; named graph 2,557/2,557 reproduced — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CALLGRAPH-FULL.md:14-25
- Largest fan-out 0x14120dfb0 (4,692 callees; settings script-property registration pass); largest fan-in 0x14004f460 (33,701 callers; std::string::append) — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CALLGRAPH-FULL.md:29-30; Old docs/E/ENGINE-INPUT-ACTIONS.md:44
- Top fan-out list incl. 0x14295c590 (phoenix::Color shared), 0x140323660 (1,026; ~32 KB stack frame), 0x144257690 (897; input option list), 0x1417dc170 (746; COptionsManagerTextSource registration), 0x1448f5e80 JobManageConnection::checkMessageAvailability — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CALLGRAPH-FULL.md:36-55
- Top fan-in: 0x1443e9a48, 0x14004f180, 0x1440a8750, 0x1443d5968 (allocator), 0x1443d6014, 0x1443d5fb4, 0x1443d81d4, 0x1440aae10, 0x140139810, 0x1400f2a10, 0x1400f2a70 cpp_function::cpp_function, 0x14408af60 (property register), 0x1449979e0, 0x14004f950, 0x1443d5e74, 0x1443f7284, 0x14004ee50, 0x1443d8d00 (memcmp), 0x140a119f0 — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CALLGRAPH-FULL.md:61-79
- Limits: direct calls only; virtual/indirect not edges — [PROVEN (old doc)] — src: Old docs/E/ENGINE-CALLGRAPH-FULL.md:100-106
- Artifact engine-callgraph-hubs.tsv referenced — [LEAD] — src: Old docs/E/ENGINE-CALLGRAPH-FULL.md:95
- Call-graph hot functions (callers count): 0x141072e70 603, 0x142871d40 518, 0x1441b0ea0 483, 0x1417e8900 476, 0x142869900 468, 0x140acd770 468 (unnamed) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-CALLGRAPH-FULL.md:48-54

#### RTTI / class hierarchy
- RTTI layout: locator+16 -> ClassHierarchyDescriptor {sig, attrs, numBaseClasses, baseArrayRva}; BaseClassDescriptor {tdRva, numContainedBases, mdisp, pdisp, vdisp, attrs}; base[0] = self — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CLASS-HIERARCHY.md:13-20
- 22,427 classes with base list; 38,493 base edges; 667 roots; 10,808 single base; 10,952 multiple; max 17 bases; max depth 15; 24,963 vtables/locators; 30,000 TypeDescriptors (28,122 .?AV, 1,715 .?AU); 240,052 vtable slots; 2,040 classes with >1 vtable — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CLASS-HIERARCHY.md:32-39; Old docs/E/ENGINE-EXE-KNOWLEDGE.md:236-248
- Class names obfuscated 4-letter codes (BCBW, BCBV, NJF...); no CArchive/CFileIO/ModManager RTTI names — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CLASS-HIERARCHY.md:71-82; Old docs/E/ENGINE-BOOT-ORDER.md:874
- Deepest chain example BFQV ... GCS -> BFJX -> GCA -> BBYG -> FXH (depth 15) — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CLASS-HIERARCHY.md:88
- rd3d::CMessageQueue vtable 0x1451f1a60 has 11 slots — [PROVEN (old doc)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:252
- Artifacts engine-class-hierarchy.tsv, engine-vtables.tsv, engine-rtti-types.tsv referenced — [LEAD] — src: Old docs/E/ENGINE-CLASS-HIERARCHY.md:103

#### Storm/Phoenix module registry
- Builder 0x1400010b0 (3,780 B) fills 155-entry {u32 id, pad, char* name} array (RBP-relative stores), passed to 0x140073db0 hash map FNV-1a 64 (buckets 0x1462bd3a8, mask 0x1462bd3c0=7, count 0x1462bd3c8=8, load 1.0f 0x1462bd390, node 0x20 B record at +0x10, dtor 0x144e738d0 atexit) — [PROVEN (old doc, A, two methods)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:103-125
- 132 Storm::STORM_EAL_ID_*, 21 Phoenix::* (root 0x41800000), roots Storm, Phoenix; 0x14504fe98 = STORM_EAL_ID_DEBUG_DEFAULT — [PROVEN (old doc)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:110-125

#### Corpus and named functions
- Named functions via log strings: 2,866 symbols -> 546 classes -> 23 namespaces; 2,851 resolve to .pdata; name = references log string, not proof of identity — [PROVEN (old doc); naming INFERRED] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:35,204-228
- Corpus: 213,160 Ghidra-defined functions decompiled (ghproj_corpus); 66,456 .pdata begins nested inside other entries; 48 Ghidra functions with no .pdata; zero multi-fragment functions — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-CORPUS.md:20-39; Old docs/E/ENGINE-EXE-KNOWLEDGE.md:213-215
- 5 functions fail decompilation deterministically (overlapping instruction, likely jump tables): 0x1408f1480, 0x140b4e020, 0x140c77050, 0x1415377d0, 0x142e20960; ProcessRenderMessage 0x141c46150 needs 900 s (11,715 lines) — [PROVEN (old doc); cause INFERRED] — src: Old docs/E/ENGINE-CORPUS.md:210-225
- Named: ExecutePassList 0x141c42170 (loop param_2+0x10..+0x18); ProcessRenderMessage 0x141c46150; RecordQueue_Dispatch 0x1402aa9b0 — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-CORPUS.md:91-103
- Artifact engine-corpus-index.tsv referenced — [LEAD] — src: Old docs/E/ENGINE-CORPUS.md:229

#### Reader/tool entry points (pointers to other maps)
- FileDB primitives 0x140098ec0..0x14009dca0, walker 0x140098930; .ctt CHeightPage::DeserializeCTT 0x141dd11e0, GetHeight 0x141dd8730; .tmc chain 0x141ddcbe0->0x141ddbe80->0x141e14700->0x141e280e0->0x141ddecd0 (0x141e238b0 write-side); .dds format decision 0x141db9090; island header 0x141dd6890 CTerrainIsland::SerializeBinary; .prp/.cfg grammar 0x14008eb40, 0x14008c860; material set 0x141d0a860 — [LEAD (old doc, "decompiled" claims)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:178-188
- Session create: rdgs::CSessionLoaderJob::Execute (vtable QCA slot 2) -> LoadTemplate 0x14072f8c0 -> 0x1411762d0 -> opcodes 0x81/0x83/0x85; job at session+0x2d0, submitted by CGameSessionLoader slot 12 0x1403654e0 -> 0x1400ca070; MetaGameTick 0x1403655a0 calls slot 50 (+0x190) not 12; caller of slot 12 open — [LEAD (old doc)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:184-187,317-319
- String-only names: CInOutBinary::ReadFromFile 0x145050dd8, CResourceHandler::LoadResourceDirectImpl 0x1452a1048, CZipArchive::Open 0x145053110, CSession::LoadIsland 0x1452010a8, CGameObjectMapSerializer::LoadBinaryAdd 0x145112590, CGUIDVariation::LoadFcFile 0x145112930; tools: CToolOneManager 0x145077d30, CGameToolOneDataHelper 0x1450fef18, Scenario3_Editor 0x14506df50, OpenBuildTools 0x145079580 — [LEAD (old doc, strings only)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:190-197

#### Shader cache .fxo naming
- data/shaders/cache/<hash1>_<hash2>_<hash3>.fxo; hash1 1322b0adf14ac311be950389d1a13dc9 in all 56,832 (input not recovered); hash2 = MD5 of shipped .fx (80/89 .fx, 55,104 containers); 1,728 containers in 18 families x96 have zero DXBC (bytecode-less descriptions); hash3 = MD5(stem|variant|GlobalDefines|LocalDefines) verified 2,976 containers; producer 0x141e99c20, name builder 0x141e99d80, path builder 0x141e9a040, entry 0x141e97d00 (vtable slot 0x145207208); TLV 0x8001 name, 0x8002 value, 0x8008 DXBC — [PROVEN (old doc, measured)] — src: Old docs/E/ENGINE-EXE-KNOWLEDGE.md:133-156

### From batch-25

#### Anno1800.exe static PE map (src ENGINE-PE-MAP.md; old doc labels "measured/parsed" = read from exe bytes, kept as PROVEN (old measured); progress chatter: none; Appendix A per-export rows not copied one by one: full table at research/anno1800/old-docs/engine/engine-exports.tsv)
- File identity: Anno1800.exe 430,808,600 B, SHA-256 c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7, e_lfanew 0xe0, AMD64, image base 0x140000000, entry 0x159a40020 (RVA 0x19a40020 in .xtls), GUI subsystem, linker 14.22, COFF timestamp 1731336610 = 2024-11-11 14:50:10 UTC, checksum 0x19ae9c1e (matches computed), 18 sections, 11 of 16 data dirs — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:15
- Cross-check vs ENGINE-EXE-KNOWLEDGE: 374 exports, 797 imports = 762 regular (30 DLLs) + 35 delay (6 DLLs), 279,568 .pdata entries (3,354,816/12), 1,165,488 relocations; pefile agrees — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:39
- DOS header standard (e_cblp 0x90, e_cp 3, e_cparhdr 4, e_maxalloc 0xffff, e_sp 0xb8, e_lfarlc 0x40); Rich header DanS at 0x80, key 0xae73f3c7, 6 entries, 827 objects (product ids 257/1/0/256/255/258, build 27905, counts 61/762/1/1/1/1) — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:59
- COFF Characteristics 0x22 (EXECUTABLE_IMAGE, LARGE_ADDRESS_AWARE); SizeOfOptionalHeader 0xf0; no symbol table — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:87
- Optional header PE32+: SizeOfCode 430,166,528; SizeOfInitializedData 6,351,360; BaseOfCode 0x1000; SectionAlignment 0x1000; FileAlignment 0x200; OS/subsystem 6.0; SizeOfImage 0x1a055000; SizeOfHeaders 0x600; DllCharacteristics 0x8160 (HIGH_ENTROPY_VA, DYNAMIC_BASE, NX_COMPAT, TERMINAL_SERVER_AWARE; GUARD_CF clear); stack/heap reserve 1 MiB commit 4 KiB — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:119
- Sections (VA, vsize, raw size, raw off, chars, entropy): .text 0x1000 82,608,128 @0x600 0x60000020 6.54; .xtext 0x4ec9000 16,302,080/16,299,008 @0x4ec8600 0x40000040 5.70; .rdata 0x5e55000 6,811,648/4,453,888 @0x5e53a00 0xc0000020 1.95; .sxdata 0x64d4000 3,358,720/512 @0x6293000 (all zero); .sdata 0x6808000 151,552/149,504; .text1 0x682d000 320,849,349/320,849,408 @0x62b7a00 0xe0000020 (RWX, 74.5% of file) 6.91; .data2 0x19a2a000 58,596; .xdata 0x19a39000 277; .idata 0x19a3a000 36; .debug$P 0x19a3b000 10,400; .edata 0x19a3e000 5; .udata 0x19a3f000 634; .xtls 0x19a40000 97; .reloc 0x19a41000 11,984; .impdata 0x19a44000 53,896; .data 0x19a52000 3,354,816 (holds .pdata); .rsrc 0x19d86000 37,808; .link 0x19d90000 2,903,680 (discardable, holds basereloc) — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:167
- Per-section raw MD5 listed in Appendix C (e.g. .text 17cddfd5a7f4a3b3ec0f2ff4229a5c2e, .text1 fba09413e5e5d6c06c2f9d37cb4aa7a4, .rdata 65cd9fd31636568f4eacbc51d07aa1ee) — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:1189
- File layout: section table at 0x1e8; last section raw end 0x19ad7600; 10,264 trailing bytes = Authenticode (one WIN_CERTIFICATE rev 2.0 PKCS#7, NOT verified) — [PROVEN (old measured)] / signature [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:198
- Data directories: export RVA 0x19a45920 size 24,496 (.impdata); import 0x19a4bb3c 620; resource 0x19d86000 37,808; exception 0x19a52000 3,354,816; security file-offset 0x19ad7600 10,264; basereloc 0x19d90000 2,903,680; debug 0x550ffa8 84; tls 0x5510000 40; load_config 0x5044c70 312 (GuardFlags 0x100); iat 0x19a44000 6,336; delay_import 0x5e48978 224; architecture/globalptr/bound_import/clr/reserved absent — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:215
- Export directory: name Anno1800.exe, base 1, 374 functions all named, AddressOfFunctions 0x19a45948, Names 0x19a45f20, NameOrdinals 0x19a464f8, no forwarders. Families: 274 @AK@@ (Wwise AK::), 59 antlr3*, 10 ANTLR* (incl. ANTLREffectFileLexerNew 0x141f37270, ANTLREffectFileParserNew 0x141f411a0, ANTLRMaterialLexerNew 0x141f59ab0, ANTLRMaterialParserNew 0x141f5c270, plus *SSD variants +0x10), 4 AkTls*, 6 PyInit_*, 21 other — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:240
- PyInit exports: PyInit_Anno6 ord 308 0x1415ec250; PyInit_TextSources 309 0x14120de80; PyInit_anno7 310 0x1415f0b30; PyInit_rdmath 311 0x1415f06c0; PyInit_scriptengine 312 0x1415f0e30; PyInit_uiscenes 313 0x14295c460 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:374
- Notable AK export addresses: Monitor::PostCode/PostString all 0x1402b0f00; g_pAssertHook 0x145e5cc80, g_pRTPCMgr 0x1462b82e0, g_pRegistryMgr 0x1462b8258, g_pSwitchMgr 0x1462b8300, IAkStreamMgr::m_pStreamMgr 0x1462b8ea8; several AK stubs alias 0x14004ee00 (RET) / 0x140068c00 / 0x1400783c0 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:853
- Imports: 30 DLLs/762 entries (729 by name, 33 by ordinal): kernel32 262, python35 141, user32 75, ws2_32 47 (29 ordinal), libcef 46, upc_r2_loader64 37, bcrypt 21, gdi32 17, winhttp 15, steam_api64 12, advapi32 11, iphlpapi 11, crypt32 9, ntdll 9, ole32 8, shell32 8, dbghelp 7, setupapi 5, d3dcompiler_47 3, version 3, dxgi 2, ncrypt 2, oleaut32 2, shlwapi 2, wininet 2, comctl32 1, d3d11 1, mfreadwrite 1, msvcrt 1, xinput9_1_0 1 (INT/IAT RVAs per DLL in source table; full list research/anno1800/old-docs/engine/engine-imports.tsv) — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:391
- Delay imports 6 DLLs/35 entries: amd_ags_x64 2 (IAT 0x6294418), bink2w64 19 (0x6294430), d3d12 2 (1 by ordinal 101, IAT 0x62944d0), GFSDK_Aftermath_Lib.x64 3 (0x62943c0), libHAPI 3 (0x62944e8), MFPlat 6 (0x62943e0); list research/anno1800/old-docs/engine/engine-delay-imports.tsv — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:473
- Resources: RT_ICON 36,270 B PNG 256x256 RGBA (lang 1031); RT_GROUP_ICON id 101; RT_VERSION file/product version 21.35902.2.34201, CompanyName Ubisoft, InternalName/OriginalFilename Anno7.exe, Copyright (C) 2017; RT_MANIFEST asInvoker + Common-Controls 6.0.0.0 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:640
- .pdata first entry begin 0x1000 end 0x1094 unwind 0x583a274; last begin 0x19a295b0 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:270
- Debug dir 3 entries: CodeView RSDS PDB Anno1800.pdb GUID 7a47a979-96ec-46d8-ab55-1ee177df1125 age 2 (data RVA 0x19a4b8d0); VC_FEATURE 0x5835550; POGO 1,220 B 0x5835564 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:291
- TLS: raw data 0x145835a60..0x145837df8 (9,112 B), index 0x146294fb0, callbacks array 0x159a3a000 = {0x159a39000 (.xdata), 0x1443d6274, 0x1443d62ec}, Characteristics 0x500000 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:494
- Entry stub 0x159a40020: touches one qword per 4 KiB page from 0x140000000 to 0x159a43ed0 (end of .reloc), sets byte 0x159a40000=1, jumps to 0x159a3f000 (.udata start); target not analysed — [PROVEN (old measured)] / target [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:519
- Load config: GuardFlags 0x100 (CF_INSTRUMENTED only; no CFG function table); security cookie 0x145e551e8; guard CF check ptr 0x144eca7e8, dispatch 0x144eca7f8; XFG ptrs 0x144eca7f0/0x144eca800/0x144eca808 non-zero though XFG disabled; cast_guard 0x146294fa0 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:543
- Relocations: 71,588 blocks, 1,165,488 entries; DIR64 1,129,789, ABSOLUTE 35,699; first block page RVA 0x4eca000 — [PROVEN (old measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:688
- Absent: no CLR, no JVM import, no vcruntime/msvcp/ucrt import (only msvcrt 1), no DX9/10/OpenGL/Vulkan module — [NOT PRESENT (import table scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:754
- Tools: tools\annore\re\pe\pe_map.py, pe_doc.py, crosscheck.py producing pe_map.json, engine-exports.tsv, engine-imports.tsv, engine-delay-imports.tsv — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PE-MAP.md:765

### From batch-26

#### Engine identity / namespaces
- Engine project AnnoEngine (313 strings "D:\Projects\AnnoEngine\Source\..."), game project Anno7 ("D:\Projects\Anno7\Source\...", "Anno7.exe"); renderer namespace rd3d (rd3d::CRenderEngine, CDevice3D12, CSessionTerrain, CTerrainIsland); base SDK rdsdk (rdsdk::CLogger); UI rdui; online SDK Storm (CStormManager facade string); 0 occurrences of Anvil/AnvilNext — [PROVEN (string scan)] — src: Old docs/E/ENGINE-RENDERER.md:8-24
- External: PCGamingWiki names the engine RD3D by Related Designs — [LEAD (old doc, unconfirmed; external)] — src: Old docs/E/ENGINE-RENDERER.md:26-30
- Dual backend DX11 (rd3d::CDevice3D11, CByteAddressBuffer11, CVertexBuffer11, CFrameBuffer11) and DX12 (CCommandList12, CDescriptorHeap12, CFence12, CShaderManager12, CEffectFilePass12, CFrameBuffer12, root_descriptor12), selected by engine.ini RenderEngine.DeviceType — [PROVEN strings / INFERRED selection] — src: Old docs/E/ENGINE-RENDERER.md:32-53
- engine.ini at %USERPROFILE%\Documents\Anno 1800\config\engine.ini: RenderEngine.DeviceType "DX12", QualitySetting "UltraHigh" on this install — [SUSPECT (capture; user config)] — src: Old docs/E/ENGINE-RENDERER.md:34-43
- Runtime log lines (CDevice3D12::CreateDevice feature level 12.0 RTX 4090; COutputWindow::Create 3840x2160; CDevice3D::Reset BackBuffer; CShaderManager::InitDirectories precompiled shader path user Documents\Anno 1800\shaders\; rdgc::CGameClient::Run app entry; CSession::LoadIsland 'data/sessions/islands/pool/moderate/moderate_3rdparty02_01/moderate_3rdparty02_01.a7m|rd3d.data') — [SUSPECT (capture; runtime log)] — src: Old docs/E/ENGINE-RENDERER.md:45-71,240-249
- rd3d.data bundle member of .a7m is the island document the renderer consumes — [INFERRED (runtime log)] — src: Old docs/E/ENGINE-RENDERER.md:248-249
- Class list: rd3d::CRenderEngine, CRenderInterface, CSessionManager, CSession, CSessionTerrain, CTerrainIsland, CStreamedTexture, CShaderManager(12), CEffectFilePass12, CPostSequenceCompiler/Lexer/Parser, CParticleRenderer, CClothRenderer, CMiscRenderer, CPhoenixRenderer, CUndiscoveredManager, CGhostObject — [PROVEN (strings)] — src: Old docs/E/ENGINE-RENDERER.md:217-238
- Bin\Win64 DLLs: dxcompiler.dll, dxil.dll (DXIL), d3dcompiler_47.dll, GFSDK_Aftermath_Lib.x64.dll, amd_ags_x64.dll, bink2w64.dll, libcef.dll (UI), python35.dll — [PROVEN (file list)] — src: Old docs/E/ENGINE-RENDERER.md:81-91
#### Render engine object model (also for FRAME-PASS-MAP, formerly RENDER-PASS-MAP)
- rd3d::CEngineSettings size 0x1b8, ctor 0x141c34cd0 (writes "CEngineSettings"), vtable 0x1451f1968, created by 0x141c3f810 (earlier record of 0x1451f1968 as CRenderEngine vtable was wrong) — [PROVEN] — src: Old docs/E/ENGINE-RENDERER.md:97-104
- rd3d::CRenderEngine size 0x410, ctor 0x141c376e0, vtable 0x1451f5638 (device type 0) / 0x1451f3fb8 (device type 1), created by CRenderInterface::CreateEngine 0x141c43a10; 40 manager slots +0xf0..+0x230, 26 renderer slots +0x230..+0x300; vtable slot 2 ExecutePassList 0x141c42170, slot 6 CreateRenderer(id) 0x141c3e920 (26 cases), slot 7 CreateManager(id) 0x141c3dd70 (40 cases) — [PROVEN] — src: Old docs/E/ENGINE-RENDERER.md:99-110
- Which engine vtable is DX12 not distinguished statically — [UNKNOWN] — src: Old docs/E/ENGINE-RENDERER.md:69-71
#### RTTI and vtable table
- MSVC x64 RTTI layout: TypeDescriptor {vftable, spare 0, char name[] ".?A..."}; CompleteObjectLocator {+0 u32 signature 1, +4 offset, +8 cdOffset, +12 pTypeDescriptor RVA, +16 pClassDescriptor RVA, +20 pSelf RVA}; vtable qword[-1]=locator — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:12-24
- RTTI block lives in .xtext (16.3 MB, executable, no .pdata), contiguous [locator][slots]... — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:26-27
- Validation: 24,963/24,963 locators pSelf == own RVA; 23,903 vtables followed by next locator; slot = pointer into .text or .text1 (sections holding .pdata functions), .xtext pointers are data — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:29-40
- Counts: 30,000 TypeDescriptors (28,122 .?AV, 1,715 .?AU, 163 other); 24,963 locators/vtables; 22,427 distinct classes with vtable; 2,040 with >1 vtable (max 9); 240,052 slots; 7,573 descriptors without vtable; 237 vtables with named slot, 329 named slots; max 422 slots — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:52-96
- Class names obfuscated to short codes (.?AVBZD etc.); class_code is the only stable id — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:135,168-169
- Known vtables: 0x1451f1a60 rd3d::CMessageQueue (.?AVZED, 11 slots; ENGINE-RENDER-CONTRACT dumped 12 — contradiction); 0x1451fb550 pass-type vtable 9 slots; 0x1451fa460 15 slots; 0x145206d78 18 slots; 0x145207208 is slot 3 of 0x1452071f0 (28 slots) — [PROVEN / contradiction recorded] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:42-50; ENGINE-RENDER-CONTRACT.md:871
- Largest: .?AVBFNI 0x145340f88 422, .?AVBFMN 0x145341cc0 422, .?AVGDL 0x14532e620 348, .?AVBEMS 0x14532f108 348, .?AVFWT 0x14532c718 320, .?AVBEMK 0x14532d298 320, .?AVGDZ 0x145411488 284, .?AVBNKJ 0x145411d70 284, .?AVFWJ 0x145313718 282, .?AVBCZH 0x145313ff0 282 — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:98-111
- Most reused slot targets: 0x14004ee00 (_guard_check_icall 1-byte ret stub outside .pdata) 36,625; 0x1400783c0 12,391; 0x140068c00 8,816; 0x1400fb630 7,268; 0x1443d7da0 6,200; 0x14004eb10 4,560; 0x140559d50 4,227; 0x1423f1e40 4,130; 0x140056210 2,959; 0x14006b010 2,650; 0x14006abe0 1,858; 0x140be8710 1,519 — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:113-131
- Named bridge: .?AVVIS 0x145149380 slot17 0x1410e8fe0 rdgs::CLogisticNode::ReserveStorageSpace; .?AVSQR 0x14510a298 slot1 0x140bac430 rdgs::CEventRouter::OnSessionEvent; .?AVRSY 0x1450f4048 slot15 0x1410efaa0 rdgs::CLogisticNode::OnPrepareSendTransporter; .?AVVHU 0x1451484d8 slot2 0x14108fdf0 rdgs::CPropertyMonument::Init; .?AVSEV 0x145104c80 slot2 0x140ab9890 rdgs::IIncident::OnStop; .?AVEAQ 0x14514b7c0 slot2 0x1410fa110 rdgs::CTrain::HandleNextWaypoint; .?AVZFP 0x1451f3b70 slot1 0x141d44780 rd3d::CDevice3D12::Create; .?AVBAEM 0x1452a0610 slot1 0x141f640f0 Settings::GameSettings::SetVersionInfo (more in table) — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:133-155
- Class-code annotations (from ENGINE-VTABLE-NAMES.md): ZFP = rd3d::CDevice3D12, SQR = rdgs::CEventRouter, VIS/RSN = rdgs::CLogisticNode — [INFERRED] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:157-159
- Limits: 984 vtables not followed by locator, 76 followed by zero; only complete-object vtables counted — [PROVEN] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:170-175
- Tables engine-rtti-types.tsv / engine-vtables.tsv (scripts tools\annore\re\rtti_scan.py, rtti_publish.py) — [LEAD (old doc, unconfirmed); check research/anno1800/old-docs/engine/] — src: Old docs/E/ENGINE-RTTI-VTABLES.md:161-182

### From batch-28

#### Obfuscated RTTI class naming by vtable slot votes (src ENGINE-VTABLE-NAMES.md)
- RTTI class names are obfuscated 3-4 letter codes (.?AVZED); class named by majority owner of named slots (log-string namespace::Class::Method); annotation only, vtable is the stable id; base-class slots can win the vote — [INFERRED (method)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-VTABLE-NAMES.md:8-14,89-95
- Counts: 237 vtables with >=1 named slot; 49 with owner 2+ votes; 188 single-vote; CONTRADICTION: Limits says 175 of 237 single-vote — record both — LEAD (old doc, unconfirmed) — src: Old docs/.../engine/ENGINE-VTABLE-NAMES.md:20-22,95
- Strong mappings (code vtable slots named class votes): VIS 0x145149380 26/7 rdgs::CLogisticNode 7/7; RSN 0x14514bdb0 26/7 CLogisticNode 7/7; SQR 0x14510a298 11/6 rdgs::CEventRouter 6/6; RSY 0x1450f4048, SJQ 0x145106cc0, VIS 0x145149258, RSO 0x14514b960, RSN 0x14514bc88, SJV 0x14514bff0 (36 slots) CLogisticNode 4/4; EAQ 0x14514b7c0 rdgs::CTrain 3/3; ZFP 0x1451f3b70 31 slots rd3d::CDevice3D12 3/3; VHU 0x1451484d8 rdgs::CPropertyMonument 2/4; SJV 0x14514c118 CLogisticNode 2/4; SEV 0x145104c80 rdgs::IIncident 2/3; BAEM 0x1452a0610 CBloombergInterface 2/3; (empty) 0x1454a1598 ConnectionManager::FileConnection 2/3 — LEAD (old doc, unconfirmed) — src: Old docs/.../engine/ENGINE-VTABLE-NAMES.md:28-43
- 2/2 mappings: RFB 0x1450ebe18 rdgs::CCameraSequenceManager; RHV 0x1450ec620 rdgs::CAIUnitManager; RTN 0x1450ee7e0, RTV 0x1450fb4a8, RYH 0x1450fb510 rdgs::CTriggerDescription; RVR 0x1450f3ab8 rdgs::CMetaGameObjectManager; RSY 0x1450f3f18, SJQ 0x145106be8, VIS 0x145149130, RSO 0x14514b830, RSN 0x14514bb60, SJV 0x14514be90 CLogisticNode; SEW 0x145104950, SEM 0x145104b78, SEU 0x145104d88, SEN 0x145104e90 rdgs::IIncident; TZJ 0x145115ac8 rdgs::CPropertyResidence7; TZF 0x1451180d8, CZG 0x145122638 rdgs::CPropertyFactory7; VIF 0x145149a10 rdgs::CPropertyIncidentResolver; EAP 0x14514b7f8 rdgs::CTransporter; ZDX 0x1451ec688 rd3d::CDevice3D; ZHY 0x1451f2af8 rd3d::CGUIFontWin; ZFT 0x1451f32b0 rd3d::CPermanentGPUDescriptorPool12; ZFM 0x1451f34e0 rd3d::CCommandManager12; ZFN 0x1451f3d10 rd3d::CCommandContext12 (INFERRED; the voted pool name was inlined from TransientGPUDescriptorPool12.inl); ZJA 0x1451f5210 rd3d::CDevice3D11; ZRC 0x1452069c0 nu::CNuggetsAPIImpl; BRCL 0x145499dd0 CAkIOHookBlockingImpl; BREY 0x14549cdd8, BRIP 0x1454a3810 MarkerVariableLengthWriter; BREZ 0x14549ce18 HttpVariableLengthWriter; BRHZ 0x1454a1128 CrashAnalyser — LEAD (old doc, unconfirmed) — src: Old docs/.../engine/ENGINE-VTABLE-NAMES.md:44-76
- Full bridge list (incl. single-vote) in research/anno1800/old-docs/engine/engine-vtable-names.tsv (columns class_code, vtable, slots, named_slots, semantic_name, owner_votes, evidence); source vtable list research/anno1800/old-docs/engine/engine-vtables.tsv — LEAD (old doc, unconfirmed) — src: Old docs/.../engine/ENGINE-VTABLE-NAMES.md:13,78,99

### From batch-29

#### Exe strings and engine layers (CONTENT-LAYERS)
- Anno1800.exe 430,808,600 B; exe is the only source of semantics (boot order, file.db layout, "DX11 pipeline" claim, script bindings) — [PROVEN size / LEAD DX11 claim; other docs bind DX12 .fxo variants] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:117-119
- Exe strings: Lua 5.3; startSequence, startSequenceByAsset, startIslandSequence (camera-sequence entry points); recordCameraSequence; forceSequenceCamera; OnCameraSequenceEnd; CameraSequenceEventIdentifier, cameraSequenceID, MyCameraSequenceID; MaterialSetFileName (rd3d field name, not present in tested island's rd3d) — [PROVEN (strings), addresses not recorded] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:121-129
- Script API surface: event names, session.*, render.*, ts.*, game.*, system.*, sequence entry points — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:139-140

#### NOTES (skipped per file)
- Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md: skipped only reproduce commands (§8) beyond tool names; all values kept
- Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md: skipped viewer line-by-line replacement HLSL snippets and session chatter about concurrent Dx12Viewer edits; deviations summarised under HARDCODE-AUDIT
- Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE-PORT.md: skipped viewer design/acceptance plan (§4, §6, §7) except engine facts
- Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-BAKE.md: nothing skipped beyond acceptance-gate procedure text
- Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-DEFINES-RE.md: nothing skipped
- Old docs/anno1800/archive/superseded-2026-11-27/engine/TERRAIN-SSAO-SPEC.md: skipped viewer implementation ranking, frame-diff recipe and root-signature budget details (summarised as viewer state)
- Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md: viewer UI behaviour only; kept as LEAD; Anno 117 items routed to research/anno117
- Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-AMBIENT-CENSUS-2026-11-24.md: skipped reproduction commands
- Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-ASSET-MAP-2026-11-24.md: skipped reproduction commands
- Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-COMPLETENESS.md: skipped viewer work-order list (§6)
- Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-CROSS-REFERENCE.md: skipped per-row viewer fix suggestions and ranked fix list (§6); viewer state summarised under HARDCODE-AUDIT
- Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-FFT-PORT.md: skipped milestone/progress chatter; measured readbacks labelled SUSPECT
- Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-FFT-RESOURCES.md: skipped reproduction commands; measured readbacks labelled SUSPECT
- Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md: nothing skipped; viewer-reader coverage labelled LEAD
- Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md: skipped editor-consequence advice (rules restatement)
### From batch-30

#### Island load order and command stream
- Eager order: FUN_14072f8c0 map-template loader (scans ".a7tinfo") -> FUN_1411762d0 (53-line straight-line dispatcher) -> FUN_140288620 posts opcode 0x81 (3 × u32 WorldSizeX, WorldSizeY, sessionObjectId), FUN_1411763e0 document list -> render job, thunk_FUN_14f8ed6a0 submit — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:431
- Posting protocol: obj = *(*(DAT_1462d6d58+0x70) + tid*8); vtable+0x30 begin(opcode), +0x38 append(4,&word), +0x40 submit(0/1) — slots, not opcodes — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:441
- Per-thread `rd3d::CMessageQueue`: 0x88 bytes, vtable 0x1451f1a60 (11 slots), created FUN_141c36140, allocated FUN_1443d5968(0x88) from FUN_141c43ef0; begin 0x141c36620, append 0x141c36680, submit 0x141c366e0 (rewrites a header word in a plain buffer) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:451
- Frame thread slot 0 drains in FUN_141c45f30, jump table 0x141c53648 (opcodes 0..0x152) -> CRenderInterface::Process*; island loader posts from slot 9; FIFO within one queue, queues indexed by thread slot — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:455
- Opcodes: 0x81 session-create-terrain (case-body reads 141c4b66f/141c4b665/141c4b65b), 0x76 regrow, 0x103 (unnamed) — [PROVEN/LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:460
- Falsified: 0x159b2c7d4 is .pdata, not a message registration array; PTR_FUN_1450548c8 is the base vtable (slot 6 float->int helper), not the command vtable; FUN_141d2c9c0 0x68-byte pool is not the command pool; FUN_1411762d0 is not a scheduler hub; _CTT pages are not truncated — [PROVEN (negative)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:465

### From batch-31

#### Engine boot / load order leads
- Old boot sequence: file.db -> checksum.db -> assets.xml -> properties.xml -> templates.xml (with archive/offset/size per step); island: gamedata.data + rd3d.data -> rd3d header (shipped FileDbSchema) -> ambient and vegetation names from gamedata -> bundle and live page set — [LEAD (viewer probe order, not exe-proven)] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/BUILD.md:53-63; process/SEQUENCE-FIRST.md:27-35,67-68
- Engine `LoadIsland` job queue with residency priorities/eviction referenced as model for streaming — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:59-60
- Session/island load functions: CSession::LoadIsland 0x141dbeb20, DoFinalizeLoading 0x141dbf970, ProcessResource 0x141dbdec0; CSessionLoaderJob::LoadTemplate 0x14072f8c0 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:346-349,187

### From batch-33

#### per-thread command post mechanism (READER-RD3D-HEADER.md)
- Terrain creation posted to per-thread command object *(*(DAT_1462d6d58+0x70)+tid*8): vtable +0x30 begin(obj, opcode arg), +0x38 append(obj,4,&payload), +0x40 submit(obj,0); fallback FUN_141c626a0(DAT_1462d6d58, id, 0x10) when slot null — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:48
- 0x30/0x38/0x40 are vtable slot offsets, not opcodes; opcode is argument (e.g. 0x76 in rdgs::CRegrowManager::CutTree 0x1408d59c0); generic mechanism, no dispatch table — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:60
- ENGINE-PASS-INVENTORY.md:539 / ENGINE-PRIORITY.md:100 count 3 data refs to RegisterPass; 0x159b2b8b4 is exception-table entry #74,255, real count 2 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:39
#### CEngineSettings quality-tier record (CEngineSettings+0x90, 22 floats) (READER-RD3D-HEADER.md)
- FUN_141c72190 fills record and squares: ViewDistance +0x90 / +0x94 (0x141c723e2..0x141c723eb); ObjectViewDistance +0x98 / +0x9c (0x141c723f1..0x141c723fb); ClusterStartDistance +0xa0/+0xa4 (0x141c72401..); ClusterViewDistance +0xa8/+0xac (0x141c72411..); LOD0..LOD4 +0xc0..+0xd0 / squares +0xd4..+0xe4 (0x141c7241f..0x141c72469) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:325
- Read sites in FUN_141c72190: 0x141c721b8 ViewDistance, 0x141c721cb ObjectViewDistance, 0x141c721de, 0x141c721f4, 0x141c72207, 0x141c7221a, 0x141c7222d, 0x141c72240, 0x141c72252 LODDistances — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:338
- +0xb4 DClusterCacheSizeFactor, +0xb8 MinimumObjectSizeInPixels, +0xbc PropFadeDistanceMultiplier not squared — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:342
- Squaring gate 0x141c723d5 CMP [RDI+0x91],0 / JZ 0x141c7246f; doc+0x91 = text-doc direction flag (FUN_140090960: ==0 writes via FUN_14008b120 stream doc+0x138 and FUN_14008bb90 formats with FUN_140050d00; !=0 reads node text [node+0x10] via FUN_1443f3c8c strtod); squares recomputed on every load — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:345
- Consumers: 0x141da6dbf MOVSS XMM6,[RAX+0x9c] / 0x141da6dc7 DIVSS [RAX+0xbc]; 0x141e50380 compares squared distance to +0xd4 floats and +0x9c (fVar6 = fVar7 - 10000.0); singleton DAT_1462bc5e8 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:367
- FUN_141c352e0 loops five QualityLevelN blocks (0x141c35339 MOV R12D,5), calls FUN_141c72190 at 0x141c35416 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:374
- rd3d/island path does not touch settings singleton (FUN_141c72510 no ref to DAT_1462bc5e8) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:376
- Constructor FUN_141c720f0 (from FUN_141c34cd0, called 0x141c3f810 in rd3d::CRenderEngine::Create 0x141c3f7b0) writes consistent pairs: +0x90=800/+0x94=640000 (0x44480000/0x491c4000), +0x98=800/+0x9c=640000, +0xa0=200/+0xa4=40000, +0xa8=800/+0xac=640000, +0xc0..+0xd0 = 20/60/140/200/400, +0xd4..+0xe4 = 400/3600/19600/40000/160000 — [PROVEN (exe immediates; engine defaults, read at runtime not typed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:380
- ENGINE-GRAPHICS-SETTINGS.md §4 wrong: +0x91 does not select binary path; no stale squares — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:389
- Scan: 144 refs to 0x1462bc5e8, 14-instruction windows; only writer of squared offsets 0x141c723e2-0x141c72469 — [PROVEN (scan, window-limited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RD3D-HEADER.md:396

### From batch-34


#### Engine identity
- Engine is RD3D (Related Designs, `AnnoEngine` internally); `Anvil` occurs 0 times in Anno1800.exe — [LEAD (old doc, unconfirmed)] — src: Old docs/T/APPDATA-FINDINGS.md:8-9
- Game project name `Anno7`; source tree `D:\Projects\Anno7\Source\Components\RenderEngine\...` recovered from log literals — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:8,21-42; Old docs/T/RD3D-PASSBIND.md:571-573
- Function naming method: no usable MSVC RTTI; `rd3d::Class::Method` names come from the string literal each function writes into the log object (`*(char**)(log+0xa0)` = name, `log+0xa8` = source path, `log+0xb0` = line) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:13-17
- Ghidra project used: 272,473 functions, 342,095 symbols, 67,506 defined strings, 9,415 scope strings, 5,121 log-string-derived function names — [LEAD (old doc, unconfirmed)] — src: Old docs/T/ANNOTOOL.md:93-102,316
- `main` = `0x14004ddb0` (770 B): reads `__argc/__argv` (`0x1443e9718`/`0x1443e9720`), calls game init `0x1400de180`; no direct call site in .text, reached via protected entry `0x159a40020 -> 0x159a3f000` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/ANNOTOOL.md:177-185

#### Render engine entry points (CRenderEngine)
- `rd3d::CRenderEngine::DefineRenderPassIO` `0x141c3db80` (326 B, 149 callers); `::Create` `0x141c3f7b0` (2856 B); `::TestDevice` `0x141c40930` (544 B); `::BeginFrame` `0x141c40ce0` (1491 B) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/ANNOTOOL.md:160-165 *(addresses also in §1-8)*
- vtable `0x1451f5638`: slot0 `0x141d1d020`, slot2 `0x141c42170` (= `ExecutePassList` body), slot4 `0x140068c00`, slot5 `0x141d1d070`; `0x141c42170` also referenced from `0x1451f18d0`, `0x1451f3fc8`, `0x1451f5648`, `0x159b2ba04` (claimed CEngineSettings/CRenderEngine vtable slots) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/ANNOTOOL.md:121-156
- String `DisableTMMU` @ `0x1450ff6d0` referenced by `FUN_140a6f7a0`; `FSR_FP16_PATH` @ `0x14520ea70` referenced twice by `FUN_141ee3930` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/ANNOTOOL.md:133-139
- `0x1451f5920` is referenced by `CDevice3D11::Reset` `0x141d21240`, `CDevice3D11::SetupSwapChain` `0x141d22760`, `CFrameBuffer11::Create` `0x141d30d90`, `CDevice3D12::Reset` `0x141d44ef0` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/ANNOTOOL.md:194-199

### From batch-35


#### Cross-subsystem pointers
- Render frame order: host tick → BeginFrame (reset/broadcast/aspect) → EndFrame (broadcast, per-pass Prepare, ExecutePassList, finalize, present via DAT_1462bc820 +0xb0, timing, deferred free) — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:993-1008
- Pass id roles: 0 default (empty), 1 post/UI, 2 opaque, 3 transparent, 4..7 shadow cascades, 8 reflection, 9 wave particles, 0x0a SSR, 0x0b Z pre-pass, 0x0d SDSM, 0x0e vegetation, 0x10 ocean, 0x12 compute — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:527-541; RD3D-SESSION.md:766-767
- Key globals: DAT_1462d7748 CRenderEngine, DAT_1462bc5e8 CEngineSettings, DAT_1462bc5e0 device, DAT_1462bc600 CDevice3D12/0x330 config, DAT_1462bc750 ITextureManager, DAT_1462bc740 CSessionManager, DAT_1462bc728 shader/effect manager (FUN_141e9b9b0 loader), DAT_1462bc210 GPU timing/instance group manager, DAT_1462bc820 present aggregator, DAT_1462bc818 statistics, DAT_1462d7758 COutputWindow, DAT_1462d7730 CRenderInterface, DAT_1462d7738 per-frame log/queue — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:27-39; RD3D-RTT-DEFINITIONS.md:33-37; RD3D-RENDER-MAP.md:95, 3505-3560
- Reference: "docs/anno1800/engine/ENGINE-PRIORITY.md §0" cited for withdrawn 0x141c56340 label; companion docs RD3D-DEVICE12.md, RD3D-TERRAIN.md, RD3D-SHADERS.md, RD3D-VTABLES.md (other batches) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:106, 1044-1045
### From batch-36

#### CRenderEngine12 vtable 0x1451f3fb8 and manager table (src RD3D-SHADERMANAGER.md)
- Vtable 0x1451f3fb8: [0] 0x141d376e0 deleting dtor (frees 0x410); [2] 0x141c42170 pass/command dispatch loop; [4] 0x140068c00 return 0; [5] 0x141d37730 CreateDevice new(0x330) vtable 0x1451f3b70 sets DAT_1462bc600; [6] 0x141d1d0a0 thunk->0x141c3e920; [7] 0x141d378e0 CreateManager; [8] 0x141d37e10 CreateX new vtable 0x1451f2de8; [9] 0x141d37ed0 CreateY(id) new(0x18) vtable 0x1451f3288; [10] 0x14566bb40 COL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:74-86
- CRenderEngine has 40-entry table +0xf0..+0x230 and 26-entry renderer table +0x230..+0x300 indexed by pass id via vtable+0x248 (0x141c42170 reads this+0x230+id*8); manager id 4 -> +0x110 is arithmetic — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:112-121
- CONTRADICTION: archive/testings/CRENDERENGINE.md §3 labels +0x230 as manager table; this doc says +0x230 is renderer table — record both — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:123-125,815-818
- Fill loop storing CreateManager(i) into +0xf0+i*8 NOT FOUND (ByteFind of 10 mov encodings 488984dff0000000 etc and load forms zero hits; no direct callers of 0x141d378e0) — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:806-818
- 0x141c376e0 CRenderEngine::CRenderEngine (0x410, zeroes +0xf0..+0x2f8); CRenderEngine+0x3d0 frame counter used via DAT_1462d7748 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SHADERMANAGER.md:874,340

#### Engine object vtables (src T/RD3D-VTABLES.md)
- Ghidra program 272,473 functions; vtable end detected at first non-code pointer (COL precedes vtable); shared stubs 0x14004ee00 _guard_check_icall (placeholders), 0x14006b010 trivial ret stub, 0x140068c00 AK::WriteBytesCount::Bytes folded trivial stub, 0x1400783c0 AK::WriteBytesCount::Reserve, 0x1443d7da0 purecall-like — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:12-31
- Correction: 0x1451f1968 is CEngineSettings, not CRenderEngine: CRenderEngine::Create 0x141c3f7b0 allocates 0x1b8, ctor 0x141c34cd0 writes "CEngineSettings", stored in DAT_1462bc5e8, loads L"data/config/engine/enginesettings/default.xml" via FUN_141c35170; slot 6 FUN_141c352e0 parses "EngineSettings", "ViewDistance", "QualityLevel%d" into +0x4c..+0x7c — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:33-55
- CRenderEngine 0x410 bytes, ctor FUN_141c376e0 (*this = 0x1451f18c0 base vtable, then 40+26+vector members); factory FUN_141c43a10 overwrites vptr with 0x1451f5638 (device type 0; dtor 0x141d1d020) or 0x1451f3fb8 (device type 1; dtor 0x141d376e0) from *param_3 (engine config DeviceType); singleton DAT_1462d7748 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:56-67
- Variant 0 device 0x300 B (0x141d1d070 -> ctor 0x141d1fa40, base vtable 0x1451f5210); variant 1 device 0x330 B (0x141d37730, vtable 0x1451f3b70, stored 0x1462bc600); engine.ini "DeviceType": "DX12" and runtime log rd3d::CDevice3D12::CreateDevice -> doc concludes variant 0 is DX12, but no string distinguishes the vtables — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:66-73
- CONTRADICTION backend identity: RD3D-VTABLES labels 0x1451f5638 "DX12 backend" and 0x1451f3fb8 "DX11 backend"; RD3D-SHADERMANAGER/RD3D-TEXTURES treat 0x1451f3fb8 (CreateManager 0x141d378e0, CreateDevice 0x141d37730 0x330 B -> DAT_1462bc600 CDevice3D12) as the DX12 engine (CShaderManager12, CTextureManager12) and 0x141d1d0b0 as DX11 (CTextureManager11) — record both — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:62-73,116-148
- CRenderEngine slots (both variants): 0 deleting dtor (release FUN_141c40500, dtor body FUN_141c37ab0, free 0x410); 1,3 placeholders; 2 0x141c42170 ExecutePassList (0x20-byte render records); 4 trivial; 5 CreateDevice (0x141d1d070 / 0x141d37730); 6 CreateRenderer(id) thunk 0x141d1d0a0 -> 0x141c3e920; 7 CreateManager (0x141d1d0b0 default -> 0x141c3dd70 / 0x141d378e0); 8 CreateSession (0x141d1d480 new 0x48 vtable 0x1451f40b0 / 0x141d37e10); 9 CreateAuxObject (0x141d1d4d0 new 8 vtable 0x1451f4c50 / 0x141d37ed0); Create uses +0x28/+0x30/+0x38/+0x40, BeginFrame +0x48/+0x38, EssentialsLoaded +0x28/+0x20; DefineRenderPassIO calls +0x80 on the manager — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:27-31,75-92
- CEngineSettings vtable 0x1451f1968 (15 slots): 0 0x141c35110 dtor (clears DAT_1462bc5e8, frees 0x1b8); 1 0x141fbef30; 3 0x14006b010; 6 0x141c35560 LoadFromXML (doc +0x38/+0x41, calls 0x141c352e0); 10 0x141fbefc0; 11 0x141c356d0 Apply(device) (vtable+0x30 then FUN_141c42600(DAT_1462d7748, this+8, -3)); 12,14 0x1400783c0; rest placeholders — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:94-107
- CONTRADICTION DAT_1462bc5e8: CEngineSettings singleton here vs "engine render settings (+0xf4 water effects, +0xf5 physical waves, +0xf8 grid, +0xed contact shadows)" in RD3D-SHADOW-WATER (compatible if the same object) — [LEAD (old doc, unconfirmed) / note] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:64
- Pass-renderer for pass id 0 vtable 0x1451fb550 (9 slots): 0x141dabbd0, 0x141dab710, 0x141dab5a0, 0x141dabc40, -, 0x141dab7f0, 0x141dab810, 0x141dad040, stub — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:172-186

#### Manager vtables (src T/RD3D-VTABLES.md; table set belongs to the 0x1451f5638 variant per heading order — stub slots omitted)
- CManagerBase primary vtable 0x145207908 (18 slots): slot 0 0x141e7a320, rest stubs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:932-955
- manager[0x00] 0x1451f4990 (30): 0x141d2d0f0, 3 0x141d2d140, 4 0x141d2d160, 6 0x141d2d170, 7 0x141d2d180, 9 0x141d2d190, 12 0x141d2d1a0, 13 0x141d2d1b0, 18 0x141d2d1c0, 19 0x141d2d1d0, 22 0x141d2d380, 23 0x141e538c0, 24 0x141e53530, 25/27 0x141d2d390, 29 0x141d2d3a0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:957-992
- manager[0x03] 0x1451f4ca8 (27): 0x141d2eeb0, 2 0x141d2ef70, 3 0x141d2ef90, 4 0x141d2efe0, 6 0x141ebbc30, 7 0x141ebbce0, 9 0x141d2f030, 10 0x141ebbff0, 12 0x141ebc170, 14 0x141ebc2a0, 17 0x141ebc2b0, 18 0x141d2f1b0, 19 0x141d2f200, 20 0x141d2f820, 21 0x141d2f8f0, 22 0x141d2f9c0, 23 0x141ebe730, 24 0x141d2fa10, 25 0x141d2faf0, 26 0x141d2fb00 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:994-1026
- manager[0x04] 0x1451f4648 (28): 0x141d2d980, 3 0x141d2d9e0, 4 0x141d2da00, 10 0x141e98090, 11 0x141e98230, 15 0x141d2da50, 18 0x141d2ea70, 19 0x141d2ead0, 20 0x141d2eb50, 21 0x141d2ec50, 22 0x141d2ec90, 23 0x141d2ece0, 24 0x141d2ed90, 26 0x141d2edd0, 27 0x141e99a00 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1028-1061
- CONTRADICTION manager vtables per backend: shader manager (id 4) = 0x1451f4648 here vs 0x1451f2fa0 (CShaderManager12) in RD3D-SHADERMANAGER; texture manager (id 3) = 0x1451f4ca8 here vs 0x1451f3300 (CTextureManager12) in RD3D-TEXTURES; consistent with two backend factories (0x141d1d0b0 vs 0x141d378e0) — which is DX12 is disputed (see above) — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:994-1061
- manager[0x05] 0x1451f4730 (27): 0x141d2d650, 3 0x141e7a5a0, 4 0x141d2d6b0, 8 0x141e7a870, 18 0x141e7aab0, 19 0x141e7bdb0 (cbMaterial resolve per SHADERS), 20 0x141e7c100, 21 0x141e7c1a0 (cbMaterial alias), 22 0x141e7c420, 23 0x141d2d760, 24 0x141d2d780, 25 0x141d2d890, 26 0x141d2d970 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1063-1095
- manager[0x06] 0x1451f48e8: 0x141d2d3b0, 3 0x141e66650, 4 0x141e66da0, 5 0x141e67030, 8 0x141e67040, 12 0x141e670d0, 19 0x141d2d410; manager[0x07] 0x145207358: 0x141e968e0, 3 0x141e96940, 4 0x141e96980, 8 0x141e96be0, 10 0x141e969b0, 11 0x141e96b10 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1097-1147
- manager[0x0a] 0x145208698: 0x141e4dd60, 12 0x141e4ddc0; manager[0x0b] 0x1452076a0: 0x141e813d0, 1 0x141d9e250, 4 0x141e81480, 8 0x141e814d0, 12 0x141e81a90, 13 0x141e81e10; manager[0x12] 0x1452080b8: 0x141e752e0, 1 0x141d8bda0, 3 0x141e753a0, 4 0x141e753d0, 8 0x141e75410, 12 0x141e75420 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1149-1222
- manager[0x15] 0x145208750: 0x141e4c720, 4 0x141e4c7c0, 12 0x141e4c850; manager[0x16] 0x145206ea8: 0x141eafb90, 3 0x141eafbe0, 4 0x141eafdd0, 5 0x141eafe10, 8 0x141eafe90, 9 0x141eafe20, 12 0x141eb0010, 15 0x141eb0050; manager[0x18] 0x145206f40: 0x141eaf1d0, 3 0x141eaf240, 4 0x141eafb00, 8 0x141eafb80 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1224-1297
- manager[0x1a] 0x145206c48: 0x141eb6ff0, 1 0x141da4230; manager[0x1c] 0x145207eb0: 0x141e76e80, 1 0x141d8cd10, 3 0x141e76f30, 4 0x141e77090, 5 0x141e77170, 8 0x141e771a0; manager[0x1d] 0x145206d78: 0x141eae390, 1 0x141da2400, 3 0x141eae440, 4 0x141eae730 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1299-1372
- manager[0x1f] 0x145207738: 0x141e7c590, 3 0x141e7c5e0, 4 0x141e7c670, 8 0x141e7c6a0; manager[0x21] 0x145206678: 0x141ec1df0, 1 0x141da71d0, 3 0x141ec1e50, 4 0x141ec1e70, 5 0x141e9e380, 8 0x141ec1e80; manager[0x22] 0x145206730: 0x141ec1f10, 1 0x141da8a00, 3 0x141ec1fa0, 4 0x141ec2300 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1374-1447
- manager[0x24] 0x1452081e8: 0x141e68bc0, 4 0x141e68c30; manager[0x26] 0x1451f4830 (22): 0x141d2d470, 1 0x141d0b8f0, 3 0x141e75ef0, 4 0x141d2d4d0, 9 0x141d2d5b0, 12 0x141e760c0, 14 0x141e76860, 18 0x141d2d630, 19 0x141d2d640, 20 0x141e76730, 21 0x141e76770 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-VTABLES.md:1449-1501

### From batch-37

#### Executable section map and .text1
- Sections: .text 0x140001000 size 82,608,128 R-X (217,630 fns, 93.4% covered); .xtext 0x144ec9000 16,302,080; .rdata 0x145e55000 6,811,648 (listed RW-); .sxdata 0x1464d4000 3,358,720; .text1 0x14682d000 320,851,968 RWX (54,705 fns, 10.2% covered); .data 0x159a52000 3,358,720; .link 0x159d90000 2,904,064; total 272,473 fns — [LEAD (old doc, unconfirmed)] Ghidra Blocks.java — src: Old docs/anno1800/archive/testings/TEXT1-COVERAGE.md:11
- .text1 is code (entropy ~6.7, decompiles) mixed with data islands (opcode fingerprint), not 288 MB pure code — earlier 400,000-function estimate retracted — [INFERRED] — src: Old docs/anno1800/archive/testings/TEXT1-COVERAGE.md:55
- FUN_14f9b28a0 (.text1) copies CEngineSettings (DAT_1462bc5e8) +0x104/+0x10c/+0x114/+0x11c into param_1+0x1e0..0x1f8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/testings/TEXT1-COVERAGE.md:30
- Thunks 0x141e9e9c0 -> 0x14f9b28a0, 0x141d8c330 -> 0x14f97a4b0, and 0x14f931440 land in .text1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/testings/TEXT1-COVERAGE.md:81

### From batch-39


#### BezierPath decompiled set (component)
- BezierPath dump: 29 files, 5,851 lines; line 1 of each file gives its status. CONFIRMED functions:
  - add_point `0x141fb5c30`; bounds_recompute `0x141fb5d50`; curve_ctor `0x141fb5aa0`; curve_fields_serialize `0x141fb7bc0`
  - path_component: ctor `0x140d00fc0`, dtor `0x140d01020`, name `0x140d010d0`, serialize_Path `0x140d01120`
  - path_props_serialize `0x14fb9ea80`; point_fields_serialize `0x141fb5480`; point_node_serialize `0x141fb9490`
  - points_write `0x141fb8a00`; reset `0x141fb5b10`; tangents_update `0x141fb5e80`; tessellate `0x141fb6420`
  - u0_bracket_fetch `0x141fb8350`; curve_sampler_u0_lerp `0x140eb51a0`
  - [PROVEN (old doc CONFIRMED; re-verify in exe)] — src: Old docs/anno1800/decompiled/full-2026-11-09/MANIFEST.md:12-40; files in research/anno1800/old-docs/decompiled/full-2026-11-09/
- Other statuses — [INFERRED / UNKNOWN] — src: Old docs/anno1800/decompiled/full-2026-11-09/MANIFEST.md:14-37
  - INFERRED: approx_binary_search `0x141fb7180`, approx_lookup_a `0x141fb7000`, approx_lookup_b `0x141fb70c0`, eval_direction `0x141fb6b50`, eval_position `0x141fb69f0`, points_resize `0x141fb86f0`, subdivide `0x141fb71d0`
  - OBSERVED: add_point_wrapper `0x141fb5bc0`, angle_helper `0x141fb5130`, json_dump `0x141fb9550`, path_component_type_id `0x140d01110`
  - UNVERIFIED: `0x141fb4e10`
- Earlier 4-file set: `bezier_func_0x141fb7bc0.c`, `bezier_func_0x141fb8a00.c`, `bezier_props_register_0x14fb9ea80.c`, `bezier_ref_0x140d010d0.c`. The doc that used them was `docs/anno1800/BEZIERPATH.md` — [LEAD] — src: Old docs/anno1800/decompiled/MANIFEST.md:8-15; research/anno1800/old-docs/decompiled/

### From batch-40

#### Executable identity and PE layout
- Anno1800.exe is 430,808,600 bytes, image base 0x140000000, SHA-256 c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7; PE32+ (optional-header magic 0x20B) — [PROVEN] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:19-20,41-43
- Exception directory (data dir 3, .pdata) RVA 0x19a52000, size 0x3330c0 = 3,354,816 B = exactly the VA and VirtualSize of section `.data` (linker merged .pdata into .data); 279,568 RUNTIME_FUNCTION entries (size/12, no remainder) — [PROVEN] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:21-28
- Data dir 4 (certificate table) Address 0x19ad7600 is a FILE OFFSET, not an RVA; 0x2818 bytes ending at file size (Authenticode blob), unrelated to .pdata — [PROVEN] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:32-34
- Contradiction: ENGINE-TREE lists data dir 4 (security) as VA range 0x159ad7600-0x159ad9e18 (10,264 B), i.e. treats it as an RVA; ENGINE-FUNCTION-INVENTORY says it is a file offset — both sides recorded; the inventory's reading is the PE-spec one — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:51 vs ENGINE-FUNCTION-INVENTORY.md:32
- Image entry point RVA 0x19a40020 (VA 0x159a40020) lies in `.xtls` and has no .pdata record — [PROVEN] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:35-37
- Section table (start-end, bytes, perm): Headers 0x140000000 (1,536 r--); .text 0x140001000-0x144ec8fff 82,608,128 r-x; .xtext 0x144ec9000-0x145e54fff 16,302,080 r--; .rdata 0x145e55000-0x1464d3fff 6,811,648 rw-; .sxdata 0x1464d4000-0x146807fff 3,358,720 r--; .sdata 0x146808000-0x14682cfff 151,552 r--; .text1 0x14682d000-0x159a29fff 320,851,968 rwx; .data2 0x159a2a000 61,440 r--; .xdata 0x159a39000 4,096 r-x; .idata 0x159a3a000 4,096 rw-; .debug$P 0x159a3b000 12,288 r-x; .edata 0x159a3e000 4,096 r-x; .udata 0x159a3f000 4,096 r-x; .xtls 0x159a40000 4,096 rwx; .reloc 0x159a41000 12,288 rw-; .impdata 0x159a44000 57,344 r--; .data 0x159a52000-0x159d85fff 3,358,720 r--; .rsrc 0x159d86000 40,960 r--; .link 0x159d90000-0x15a054fff 2,904,064 r-- (non-standard names/permissions suggest a protector) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:17-39
- Contradiction: .text1 size given as VirtualSize 320,849,349 (inventory) vs 320,851,968 (tree, page-aligned extent) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:182; ENGINE-TREE.md:28
- Data directories: export 0x159a45920 (24,496 B); import 0x159a4bb3c (620 B); resource 0x159d86000 (37,808); exception 0x159a52000 (3,354,816); basereloc 0x159d90000 (2,903,680); debug 0x14550ffa8 (84); tls 0x145510000 (40); load_config 0x145044c70 (312); iat 0x159a44000 (6,336); delay_import 0x145e48978 (224) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:41-55
- Imports: 797 entries over 36 DLLs; KERNEL32 262, PYTHON35 141, USER32 75, WS2_32 47, LIBCEF 46, UPC_R2_LOADER64 37, BCRYPT 21, BINK2W64 19, GDI32 17, WINHTTP 15, STEAM_API64 12, ADVAPI32 11, IPHLPAPI 11, CRYPT32 9, NTDLL 9, OLE32 8, SHELL32 8, DBGHELP 7, MFPLAT 6, SETUPAPI 5, D3DCOMPILER_47 3, VERSION 3, GFSDK_AFTERMATH_LIB.X64 3, LIBHAPI 3, DXGI 2 (table truncated at 25 DLLs in source) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:57-85
- Export directory RVA 0x19a45920, 374 exports; CPython 3.5 module inits: PyInit_Anno6 0x1415ec250, PyInit_TextSources 0x14120de80, PyInit_anno7 0x1415f0b30, PyInit_rdmath 0x1415f06c0, PyInit_scriptengine 0x1415f0e30, PyInit_uiscenes 0x14295c460; some exports ICF-folded onto 3-byte bodies (??1CAkGameObject@@UEAA@XZ, ?WriteBytesCount@AK@@...) so an export name is not proof of a body — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3612-3628
- Runtimes present: C++/MSVC engine; C (CRT, zlib, OpenSSL, libcurl, ANTLR3); Python 3.5; Lua 5.3 ("Lua 5.3" string + shipped .lua); JavaScript/V8 via CEF (string counts libcef 100, CEF 371, V8 24) — [INFERRED] (string evidence) — src: Old docs/anno1800/engine/ENGINE-TREE.md:3630-3632

#### Function population (.pdata inventory)
- 279,568 functions (.pdata entries); 0 duplicate Begin, 0 End<=Begin, 0 nested entries, 0 End past section VirtualSize: no multi-fragment functions in this build — [PROVEN] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:67-72,126-139
- Only .text (270,709 functions, 77,082,168 B, 93.3% coverage) and .text1 (8,859 functions, 4,218,679 B, 1.3% coverage) hold function starts — [PROVEN] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:179-183
- .text1 is ~316.6 MB with no unwind records; entropy 6.91 b/B, E8 density 0.22%, C3 0.92%, ordinary prologues (48 8d 64 24 f8 lea rsp,[rsp-8]; 48 89 04 24 mov [rsp],rax) mid-section -> code without unwind info, not ciphertext; nature (obfuscation/VM/compile flag) unsettled — [INFERRED] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:185-199,352-354
- Function size distribution: median 115 B, mean 290.8 B, min 1 B, max 273,925 B; 422 one-byte bodies (383 C3, 39 90); 96.61% of bodies start with a REX prefix, 0.00% CC/00 (table-validity evidence) — [INFERRED] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:150-175
- Direct-call graph (E8 rel32, source inside a body AND target an exact .pdata start): 2,251,851 E8 bytes, 1,572,460 in bodies, 1,155,392 mapped call sites, 761,622 unique edges; 211,034 functions call, 105,742 are called; 173,826 (62.2%) zero fan-in; 55,621 isolated; 18,315 E8 targets dropped (17,578 in .text, 737 in .text1); reproduced by independent scanner and by tools/annore/re/full_callgraph.py — [PROVEN] (structural, reproduced twice) — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:65-122,201-215
- Fan-out distribution (distinct callees -> functions): 0: 68,534; 1-4: 159,046; 5-16: 49,050; 17-64: 2,875; 65-256: 56; 257+: 7. Of the 173,826 zero fan-in functions 1,195 are named (vtable slots, message handlers via table 0x141c53648, exports, TLS/CRT stubs). 98.68% of functions have no log-string name — [PROVEN] (structural) — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:275-291,339-341
- Limits: E9 tail jumps, FF/2 FF/3, call [rip+x], imports and vtable dispatch not edges; zero fan-in != dead code — [PROVEN] (method limit) — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:336-355
- Render messages dispatched through a jump table at 0x141c53648 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:289,340-342
- Top fan-in hubs: 0x1443e9a48 (17,201 callers, size 47), 0x1443d5968 (15,167), 0x1443d81d4 (14,940), 0x1443d6014/0x1443d5fb4 (14,601), 0x140139810 (12,725), 0x1400f2a70 cpp_function::cpp_function (11,141, size 5,836), 0x1400f2a10 (11,141), 0x1443d5e74, 0x1443f7284, 0x1400d2c10, 0x1400ee190, 0x140138970, 0x140139350, 0x1400ee370, 0x14004f180, 0x1400f0030, 0x1400ee080, 0x14020d310, 0x14020cf20 — [PROVEN] (structural) — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:219-242
- Top fan-out hubs: 0x14120dfb0 (1,818 callees, 273,925 B — largest function), 0x14295c590 phoenix::Color shared label (1,191), 0x142998ed0 (1,184), 0x141feb9b0 (931), 0x14289b820 (909), 0x1402aa9b0, 0x14126ea80, 0x141c46150 (55,876 B), 0x141930910, 0x1428997e0, 0x142436370, 0x141ff4d70, 0x1417e0a10, 0x1415ec380, 0x1402a4d80, 0x1411b7bd0, 0x142dfd5d0, 0x141272f50, 0x140caf5c0, 0x141250dc0; 38 of 40 hubs absent from vtable tables — [PROVEN] (structural) — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:244-272
- Companion data: engine-functions.tsv (address,size,section,named,names,fan_in,fan_out), now at research/anno1800/engine/tables/engine-functions.tsv; names from engine-tree.tsv (research/anno1800/engine/tables/engine-tree.tsv) — [PROVEN] (file) — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:293-307
- Contradiction on named count: inventory 3,686 named addresses (4,575 tokens, 449 multi-name; worst 0x1400010b0 with 152 Storm/Phoenix labels); tree 2,866 symbols, 446 multi-name, 3,114 single-name; call-graph section 3,560 named functions — both recorded — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-FUNCTION-INVENTORY.md:81-83,141-147; ENGINE-TREE.md:89-95,3642
- Named-method direct call graph (E8 rel32, both ends log-string-named .pdata functions): 3,560 named functions, 2,557 edges, 1,190 callers with >=1 named callee, 1,403 callees with >=1 named caller; file engine-callgraph.tsv — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3634-3645
- Named-graph top fan-out rows: 0x1418d6820 rdgs::ISquad::TickAICalculations (11), 0x1418e3510 rdgs::ISquad::FinishCurrentTask (10), 0x1418d6500 rdgs::ISquad::Release (9), 0x140cec030 rdgs::CPropertyAttackable::AddDamage (8), 0x140d33c60 rdgs::CPropertyCommandQueue::ExecuteAttackBehaviour (7), 0x140e9d130 events::NewspaperAddArticleEvent (7), 0x1409bbb60 rdgs::CParticipantManager::CleanupAndRemoveParticipant (6), 0x140dc89c0 rdgs::CPropertyTradeRouteVehicle::TradeGoodsFromRoute (6), 0x140ea67c0 rdgs::CExpeditionPreparation::ExecutePreparation (6) — names are log-string references, not proven method identity — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3646-3656

#### Engine class tree from log strings (method: RIP-relative ref to log string -> .pdata function)
- 2,866 symbols, 546 classes, 23 namespaces; per-namespace classes/methods: (global) 160/1723, rdgs 283/966, rd3d 55/89, rdsdk 14/19, rdse 1/18, rdnet 7/12, rdps 6/12, rdgc 3/5 ... ; a row is a log string, not a method body; shared(N names) rows are not reliable — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:87-121,3604-3610
- (global) prefixes: rdui 1134, Storm 132, halo 41 (UI behaviour objects), Phoenix 20 (module labels Animation/Atom/Client/Databinding/Effect/Event/Graffiti/Libtess/Nest/PWL/PageAllocation/Pool/PoolManagement/Profile/Rendering/Scene/String/Tools/UnitTests/Widget, all resolving to shared initialiser 0x1400010b0; Effect also 0x143db62b0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:1394-1455
- phoenix::Color/String/Vector2/Vector3 -> 0x14295c590 (shared 16 names; top fan-out 903 named callees; likely the uiscenes binding registrar near PyInit_uiscenes 0x14295c460) — [INFERRED] — src: Old docs/anno1800/engine/ENGINE-TREE.md:1639-1644,3644
- rd3d (global-prefixed) config optimizer: IntegrateOrientationTransformer 0x141df3680, IsRedundantTransformer 0x141df3050, OptimizeCfg 0x141df5940, OptimizeFileConfig 0x141df5130, OptimizePropContainers 0x141df53a0, OptimizeProps 0x141df4470, OptimizeTransformers 0x141df4970 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:1563-1570
- rd3d::CRenderEngine: BeginFrame 0x141c40ce0, Create 0x141c3f7b0, DefineRenderPassIO 0x141c3db80, TestDevice 0x141c40930 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3287-3291 *(addresses also in §1-8)*
- rd3d::CRenderInterface: DumpUGLUTLeaks 0x141c57270, ProcessSessionCreate 0x141c63200, ProcessSessionCreateEmptyIsland 0x141c63c20, ProcessSessionCreateTerrain 0x141c63620, ProcessSessionDelete 0x141c63400, ProcessSessionDeleteTerrain 0x141c63880 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3263-3269
- rd3d::CMessageQueue::Resize 0x141c363d0 (0 callers / 6 callees) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3376; ENGINE-FUNCTION-INVENTORY.md:121
- rd3d D3D12 backend: CDevice3D12 Create 0x141d44780, CreateDevice 0x141d45e50, CreateFrameBuffers 0x141d45900, Reset 0x141d44ef0, SetupSwapChain 0x1405833d0/0x141d461d0; CCommandContext12 CreateBuffer 0x141d3e6e0, CreateTexture 0x141d3f8c0; CCommandManager12 Create 0x141d55e00, PreCreate 0x141d55a80; CCommandList12::Create 0x141d43980; CCommandQueue12::Create 0x141d43e70; CCommandAllocatorPool12::GetNewCommandAllocator 0x141d38570; CFence12::Create 0x141d44390; CommandQueueFenceHandle12 0x141d6d640; CDescriptorHeap12::Create 0x141d5f960; CCPUDescriptorPool12 AllocateCPUDescriptor 0x141d6a830/0x141d6aa90/0x141d6ad00/0x141d6af80/0x141d6b300/0x141d6b570, Create 0x141d5f690; CTransientGPUDescriptorPool12 AllocateGPUDescriptor 0x141d3aea0/0x141d3b220, AllocateGPUDescriptors 0x141d397e0/0x141d39fb0/0x141d5ce10; CPermanentGPUDescriptorPool12::AllocateGPUDescriptors 0x141d5bbb0/0x141d5c270; CDynamicResourcePool12 Allocate 0x141d60500, Create 0x141d60150; CStaticResourcePool12 Allocate 0x141d66ee0, Create 0x141d669f0; CConstantBuffer12::CreateStaticConstantBuffer 0x141d5eb00; BufferResource12::Map 0x141d639a0; CTexture12::CreateViews 0x141d69150; CFrameBuffer12::Create 0x141d60be0; CBreadcrumbBuffer12::Report 0x141d38060 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3270-3404
- rd3d pipeline/shaders: CEffectFilePass12 CreateGraphicsPipelineStateObject 0x141d4ba70, DebugCheckRenderTargetFormat 0x141d4d2a0; CShaderManager12::GetD3DRootSignature 0x141d5a0d0; CShaderManager::InitDirectories 0x141e9a040 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3307-3309,3384-3387
- rd3d post-sequence language: CPostSequenceCompiler GetGlobalTexture 0x141eeafe0, MarkError 0x141eed980, ParseDefinesString 0x141eecb50; CPostSequenceLexer::MarkError 0x141eef780; CPostSequenceParser::MarkError 0x141ef21c0/0x141ef23c0/0x1433878c0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3292-3295,3380-3383
- rd3d D3D11 backend: CDevice3D11 Create 0x141d1fea0, GetAdapter 0x141d22370, Reset 0x141d21240, SetupSwapChain 0x141d22760; CByteAddressBuffer11 0x141d2fe90; CFrameBuffer11 0x141d30d90; CIndexBuffer11 0x141d31940; CStructuredBuffer11 0x141d34170; CVertexBuffer11 0x141d36ca0; CDevice3D OnPresentFailed 0x141cd1130, Reset 0x141cd0f40; CGPUInfo::DetermineFastestAdapter 0x141d07b10; CAftermath::CreateCrashReport 0x141c72f00; CAmdGpuServices::InitLibrary 0x141df2720 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3275-3366
- rd3d other renderers: CParticleRenderer FillParticleStructuredBuffers 0x141d985a0, GetParticlePerConfigBuffer 0x141d97f20, GetParticlePerConfigDataBuffer 0x141d97be0/0x1448167a0, GetParticlePerDrawCallBuffer 0x141d98260; CClothRenderer ResizeClothSimVertexSB 0x141d87cc0, UpdateClothSimVertexSB 0x141d87840; CClothEdgeTessellator::TessellateEdges 0x141c7c330; CMiscRenderer::UpdateDecalOutlines 0x141d92a40; CLowPolyData::Add 0x141cd9050; CGhostObject::Init 0x141e382f0; CConfigMaterialTransformData::ValidateMaterialNames 0x141c9a070; CUndiscoveredManager::Create 0x141ec1fa0; CBinkMovie Suspend 0x141c73f00/0x143954e20, Wakeup 0x141c740f0; CGUIFontWin Create 0x141d6b8a0, Release 0x141d6bce0; CStatisticsManager::BenchmarkStopped 0x141eb11b0/0x144923420 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3280-3398
- rdsdk: CZipArchive ExtractFile 0x1400ce6d0, Open 0x144c1b650, Save 0x144c1b4f0/0x144c1b5b0; CInOutBinary ReadFromFile 0x14009c4b0, WriteToFile 0x14009c9a0; CInOutJson AssignFile 0x1400c34f0/0x1440b91d0, PrepareWithoutFile 0x1400c3260; CResourceHandler CreateResource 0x141f78910, LoadResourceDirectImpl 0x141f78c80; CEXRLoader::Load 0x141fda0e0; CImageInfos::GetInfo 0x141fcdc60; CInOut::ProcessWarningLevel 0x14008c070; CLogger::TraceLastError 0x14006d710; CScheduler::Run 0x1400c95e0; CThreadObject::CreateThread 0x1400b0c20; CTimer::Init 0x141fc9040; CZipUtils::LogError 0x1400929b0; CCryptUtils::SignResourceFile 0x14006bae0; CBink::InitRDSdk 0x141fc9a50 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3408-3442
- rdse::CSoundEngine (Wwise) 18 methods incl. Init 0x14401e2c0, PlaySoundEffect 0x14401f530, SetListenerPosition 0x144020390, SetState 0x14401fbb0, SetSwitch 0x14401fd90, ChangeRTPCValue 0x14401ff80/0x144022ab0, HandleWwiseCallbacks 0x144021640 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3444-3464
- rdgc::CGameClient CheckFileIntegrity 0x1400e0450, InitWorkingDirectory/Run 0x1400de180 (shared); CAreaGameJob::DoAreaGameTick 0x1400dd1d0; CSessionGameJob::DoSessionGameTick 0x1400e92c0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3509-3518
- Misc named: rdto::CToolOneDataLoader::FinalizeLoad 0x1420479f0; CToolOneManager::SetVariable 0x140779fe0 (shared); halo::CSceneLoader::LoadSceneInternal 0x14422aa50; CTextEngine::FindGUIDCollisions 0x144028f30/0x1440295f0; Rasterizer::Initialize 0x14404f750; CPreprocessor::MarkErrorOrWarning 0x1423b35e0; CPreprocessorLexer::MarkError 0x1423b5490; CConfigManager m_pPropertyCriticalSection -> 0x141e55bb0; rdgs::CFrameGrabber::TakeScreenshotInternal 0x140723170; CScriptEngineLUA, CScriptEnginePython classes present; nu::CNuggetsAPIImpl SerializeRawArray 0x141d09fb0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:1860-1890,3538-3600,3158-3159
- Named-only direct call graph (engine-callgraph.tsv, research/anno1800/engine/tables/engine-callgraph.tsv): 2,557 edges, 1,190 callers, 1,403 callees; top fan-in cpp_function::cpp_function 0x1400f2a70 (601), ios_base::badbit 0x140090560 (67), AsyncResultBaseImpl::m_mutex 0x14487fc60 (50), Reporter::GetInstance 0x141f61830, Job::startRequest 0x144887240, rdgs::CBuildCost::Pay 0x140b22a60 (16), CPropertyItemContainer::OnLoadChanged 0x14104eef0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3634-3665

#### Superseded-stub redirects (no facts in these files; original text is in the archive)
- ENGINE-GRAPHICS-OPTION-TABLES, -GRAPHICS-SETTINGS, -SETTINGS-APPLY/-BINDINGS/-DEFAULTS/-GAPS-RE/-MENU-DATA/-MENU/-RE-RESULTS -> ANNO1800-17-GRAPHICS-SETTINGS.md; INPUT-ACTIONS, LOADING-SCREEN, WINDOW -> ANNO1800-18-CAMERA-WINDOW-INPUT.md; LIGHTING, POST-CONSTANTS -> ANNO1800-14-LIGHTING-ATMOSPHERE-POST.md; LOGGING, PE-MAP, PHOENIX-MODULES, PUBLIC-CROSSCHECK, PYTHON-BRIDGE, PYTHON-DEPTH2, RTTI-VTABLES, TOOLONE-LIVE-STATE -> ANNO1800-20-EXE-MAP-TOOLING.md; PASS-INVENTORY, PIPELINE-INVENTORY, RENDER-CONTRACT, RENDERER, WPF-D3DIMAGE -> ANNO1800-16-RENDERER-CORE.md; PRIORITY -> engine/PERFORMANCE.md; PROP-SHADING -> ANNO1800-12-PROPS-RENDER.md; PYTHON-NAMES, VTABLE-NAMES -> ANNO1800-07-ISLAND-DOCUMENTS.md; RUNTIME-CHAIN, SEQUENCE-CONFIG, SEQUENCE-ISLANDS, SESSION-LOADER-JOB, STREAMING, TERRAIN-MESSAGE-MAP -> ANNO1800-08-LOAD-SEQUENCE-STREAMING.md; SEQUENCE-ARCHIVES -> ANNO1800-01-CONTAINERS-FILEDB.md; SHADER-CACHE-HASH3, SHADER-CACHE-KEY, SHADER-FAMILIES, SHADER-RUNTIME-CACHE, TECHNIQUE-SETS -> ANNO1800-06-SHADERS-FXO.md; SHADOW-CPU-PARTITIONS, SHADOW-PASS, SHADOWS -> ANNO1800-15-SHADOWS.md; TERRAIN-BAKE-ARRAYS, TERRAIN-PARITY-BAKE/-RUNTIME, TERRAIN-SCENE-GRAPH, TERRAIN-SPLAT, TERRAIN-SURFACE -> ANNO1800-10-TERRAIN-MATERIALS-BAKE-TINT.md; VEGETATION, VEGETATION-CROSSGAME -> ANNO1800-11-VEGETATION.md; WATER, WATER-IMPL -> water/ANNO1800-WATER.md. Originals under Old docs/anno1800/archive/superseded-2026-11-27/engine/ — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/<each stub>.md:5-6

### From batch-41

#### Frame order and command stream
- Host tick `FUN_1400e83b0`: `0x1400e8506 MOV EDX,1/CALL 0x141c44880` commit slot1; `0x1400e851d CALL 0x1400e8640` post commands; `0x1400e8522` commit slot0; `0x1400e8562 CALL 0x141c44be0` render tick draining (+0xf8)[i], +0x158, (+0x88)[0] — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:456-463
- Drain `FUN_141c45f30` → `FUN_141c46150(manager,opcode)` → jump table `0x141c53648` (0x153 = 339 entries, `0x141c4616f CMP EDX,0x152`, `0x141c46184 MOV EDX,[RCX+RAX*4+0x1c53648]`, `0x141c4618e JMP RDX`) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:465-468
- `ProcessRenderMessage 0x141c46150` is one 55,876-byte .pdata function (only RUNTIME_FUNCTION in `0x141c46150..0x141c53ba0`); jump-table targets are regions not functions; Ghidra decompile fails — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:543-552
- CONTRADICTION F1 (INDEX): SCENE-GRAPH doc said "310-case switch" `JMP [0x1451f0d10+EDX*4]`; RENDER-MESSAGES says `0x1451f0d10` is the 8-byte name table and cases are at `0x141c53648` with 0x153 entries; INDEX left UNRESOLVED, PERFORMANCE instruction read supports 0x141c53648/339; INDEX also records 339/339 names match `qword[0x1451f0d10+op*8]` — [PROVEN (old doc) for 0x141c53648; other side LEAD] — src: Old docs/anno1800/engine/INDEX.md:339-345, :175-177
- F22: `0x141c46150` has three names in old docs: ProcessRenderMessage, ProcessCommands, ConfigCommandHandler — one function — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:484-489 *(addresses also in §1-8)*
- `CMessageQueue` vtable `0x1451f1a60`, ctor `0x141c36140` (0x88-byte buffer); `0x141c363d0` flush/commit logs `Common\MessageQueue.cpp` (`0x1451e3ae0`), lock block `[0x1462bc1a8]+0xf8`; begin(opcode) `0x141c36620`; append(size,data) `0x141c36680`; subclass ctor `0x141c367e0` (`&UNK_1451f19e8`); commit slot `0x141c44880` (852 B) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1439-1443, :1457
- Gap G10: CMessageQueue submit vtable slot `0x141c366e0` absent from dump index (tail of 0x141c36680 or undefined code) — [UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:1724
- `0x141c376e0` ctor of render-message manager published `[0x1462d7738]`, name record `CTempAllocatorInternal` (`0x1451e9b10`, len 0x17) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1444
- No `RenderJob` class; one command record = whole document (e.g. `0x83 SESSION_LOAD_ISLAND` with doc id + path) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:576-586
#### BeginFrame / EndFrame / passes
- `CRenderEngine_BeginFrame 0x141c40ce0` (1,544 B): calls `FUN_141c40930` (engine update, logs RenderEngine.cpp) then 40 managers `engine+0xf0+i*8` (i<0x28, vtable+0x40) and 26 renderers `engine+0x230+i*8` (i<0x1a, +0x40/+0x48/+0x50) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:473-479, :1452 *(addresses also in §1-8)*
- `engine+0x300` bit0 set once at `0x141c40efb` after all 40 managers (vtable+0x28) and 26 renderers (vtable+0x20) report ready; name UNKNOWN (O4) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2726-2728, :3094
- `CRenderEngine_EndFrame 0x141c412f0` (2,006 B): `(engine+0x300&1)==0` → `ctx->vtable[0x38]()` only; else `FUN_141c42b00`, `FUN_141db83c0`×2, `FUN_141c41f80`; present `0x141c41608 MOV RCX,[0x1462bc820]` … `0x141c41612 CMP [RDI+0x388],R13` (loads in flight) `SETZ R9B`, RDX=R8=0, `0x141c41622 CALL [RAX+0xb0]` (device vtable 0x16) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:505-516, :2717-2724
- SyncInterval reaching DXGI is UNKNOWN; `ApplyFrameParams 0x141c42600` (13-byte thunk) collects vsync/quality; no frame cap / sleep in Begin/EndFrame — [UNKNOWN / PROVEN absence in code examined] — src: Old docs/anno1800/engine/PERFORMANCE.md:516-527, :1775
- `CRenderEngine_Create 0x141c3f7b0` (2,860 B, logs `Common\RenderEngine.cpp` `0x1451e48f0`): 40 managers (engine vtable+0x38) at +0xf0; 26 renderers (+0x30) at +0x230; 6 pass contexts (+0x40 → `FUN_141d1d480`) at vector +0x330; 19 pass-object slots at +0x348; pass record lists at +0x318; then `FUN_141c37c30`, `FUN_141c389b0` RegisterPasses, managers vtable+0x78, +0x18 gate, `FUN_141c398e0` pass I/O, renderers +0x10 gate — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2718, :2730-2739
- `CRenderEngine::RegisterPass 0x141c3d9f0`: append-only 0x20-byte record {u8 rendererIdx +0, callback +8, arg +0x10, name +0x18} into `engine->passList[passId]` (vector<vector> at +0x318); 73 xrefs = 70 calls inside RegisterPasses `0x141c389b0` + 3 unwind refs — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2743-2754
- `FUN_141c37c30` (3,313 B) creates 0xf8-byte pass objects (vtables `0x1451fb550`, `0x1451fb5f0`, `0x1451fbc28`…) and pushes into contexts: ctx0 main thread 10 SSR, 8 Reflections, 9 Wave Particles, 1 Post; ctx1 unused; ctx2 job 2 Opaque; ctx3 job 14 Vegetation, 18 Compute, 16 Ocean, 3 Transparent; ctx4 job 13 SDSM, 11 Z Pre-Pass; ctx5 job 4-7 shadow cascades; context object 0x48 B, vtable `0x1451f40b0`, vector at +0x10/+0x18/+0x20 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2758-2776
- CONFLICT C12: the dump index described `0x141c37c30` as installing renderer objects kinds 0xe,0xb,0xd into `[engine+0x348]` slots +0x70/+0x58/+0x68 via `FUN_141dace10` (vtables `UNK_1451fb6e0/fb730/fbd18`); both readings kept — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1445, :3081
- CONTRADICTION F13: ARCHITECTURE/RENDERER docs "6 contexts at +0x28" vs PRIORITY "5 contexts" (ctx1 unused); PERFORMANCE shows 6 context objects created, 5 used — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:417-422
- `FUN_141c41f80` (19-byte thunk entry): parallel mode (`engine[0x6f]!=-1 && !(engine+0xe4&0x40)`) runs 4 jobs for ctx2..5 + `engine->vtable[0x10](ctx0)` ExecutePassList on main, waits; then serial list `engine+0x360..+0x368` (`pass->vtable[0x38]` prepare, `FUN_141c423d0` execute when serial mode); pass 0 last, directly — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2780-2820
- `engine+0x360` serial ids in creation order: 0,14,11,13,9,10,18,4,5,6,7,8,2,16,3,1 (16 ids); pass-object vector resized to 19 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2810-2812
- `ExecutePassList 0x141c42170` (91 B) = same body as `FUN_141c423d0`: iterate ctx+0x10..+0x18; skip if !pass->hasWork (+0xd); bind `pass->context(+0x18)->vtable[0x248](ctx, pass->id u32 +8)`; `pass->vtable[0x28]` execute; records → renderer `engine+0x230[idx]` `vtable[0x08]` IsReady then callback(arg); pass id 1 → `FUN_141db83c0(DAT_1462bc820[0xa0]/[0xa8])`; unbind `ctx->vtable[0x30]` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:483-501, :2824-2843
- ExecutePassList has zero code xrefs; reachable only via engine vtable slot +0x10 (`0x1451f5648`) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2671
- Pass object fields: +0 vtable, +8 u32 id, +0xc u8 manager idx, +0xd u8 has-work (cleared end of EndFrame), +0x18 bound ctx, +0x18..+0x38 four sub-objects, +0x68/+0xa0/+0xd8..+0xe0 vectors for `FUN_141c42b00`, +0xf0 mip effect `data/shaders/fx/generate_mips.fx` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2845-2854
- Pass ids/records: 1 Post (6), 2 Opaque (14), 3 Transparent (12), 4-7 shadow cascades (7 each), 8 Reflections (5), 9 Wave Particles (1), 10 SSR (3), 11 Z Pre-Pass (6), 13 SDSM (1), 14 Dynamic vegetation (1, callback 3-byte ret `0x14004ee00`), 16 "Ocean water rendering" (renderer idx 8, manager idx 0x1b, active when `DAT_1462bc748+0x4658/+0x4660` non-empty; `0x141c38f9f..0x141c38fbb`), 18 Compute (Water FFT simulation, Physical waves simulation, +1 unnamed); 12/15/17 dead — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2860-2880
- Pass 0: base instance, Execute `0x141dab7f0` → `0x141dacfc0` submits own command list +0x68, notifies engine +0x60, returns 1; skipped in record loop at `0x141c420b6`; owner manager 0 (`CMiscRenderer`) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2876-2879, :3093
- Terrain pass callbacks: `TerrainShadowPassCallback 0x141c39400` SubmitTerrainSceneGroup(p,6,4)+DrawTerrainNode(p,..,5,3), gated `[0x1462bc5e8]+0x119`; `TerrainReflectionPassCallback 0x141c39500` (3,7)/(4,8); `TerrainOpaquePassCallback 0x141c39550` (2,2),(0,0)/(1,1) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1447-1449
- Retractions: EndFrame never calls ExecutePassList; "pass order = registration order" wrong; no 15-step linear chain; `0x141c56340` is not FlushCommandLists (zero calls; recomputes two float3 points per node via conjugate(q)/|q|², writes 6 floats +0x08..+0x1c); `0x141c42b00` clears pass+0x90=+0x88, +0xc8=+0xc0 and builds dependency descriptors for ids in engine+0x360 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2669-2675
#### GPU submission
- `CRenderInterface::EndFrame 0x141c54c40` call order: `FUN_141dca050`, `FUN_141d0f0f0`, `FUN_141efd4a0` (skipped while +0x388 pends), `FUN_141c55b80`×2 (+0x1cc bits 0,1), `(*DAT_1462bc670+8)()`, `FUN_141da57b0`, `slot->vtable[0x10](slot,0)` then +0x4e30++, `FUN_1400c9fe0`, deferred task drain, `FUN_141c56340`, `FUN_141c412f0`, clear +0x1d0 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2698-2713
- Submit: `FUN_141d56480` (via vtable `0x1451f3590`) cross-queue submits `0x141d56679`/`0x141d566b6` + queue->Wait(+0x78); loop over 4 queue types `&DAT_1451f4150` → `FUN_141d56a60`: Close (+0x48) `0x141d56bf6`, ExecuteCommandLists (+0x50) `0x141d56cc1`, Signal (+0x70) `0x141d56ce7`; queue = CCommandQueue12+8 via manager+0xb8+i*8; TLS vector `DAT_146421ad8` of lists from wrapper+0x1a8 when +0x1c0!=0, allocators TLS `DAT_146421af8`, equal lengths check `0x141d56cb6` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2679-2696
- Open O1/O2/O6: TLS appender order not traced; callbacks record vs execute INFERRED record; identity of `*DAT_1462bc698` (vtable `0x1451fc7c8`, 0x200 B) — [UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:3091-3096
- `0x141c53ba0` (3,764 B) calls `[+0x148]->vtable[0x50]()` with `UNK_1451e8xxx` descriptors — parameter/CB binder — [INFERRED] — src: Old docs/anno1800/engine/PERFORMANCE.md:1461
#### Props batching and GPU culling
- `rd3d::OptimizeProps 0x141df4470` (1,267 B, logs `Common\Utilities\Config\ConfigOptimizer.cpp` `0x1452022b0`): merge key = material id +0x78 and mesh ptr +0x38 (else value-equality `FUN_141f07120`); ≥2 → `FUN_141df3d90` + `FUN_141cbe7f0`; second path `0x141df4970` (`FUN_141df3050`, `FUN_141c9b8f0`, `FUN_141e5c300([0x1462bc7e8],..)`), wrapper `0x141df4e70`, per-instance decision `0x141df4f30` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:556-572, :1534-1537
- GPU cullers: `data/shaders/fx/prop_culler.fx` (wide str `0x1451ffb10`; `PropGPUCull_Input/InputDrawArgs/DrawArgs/Output`, `cPropGPUCulledInstanceData`; `cbPropCull` `0x145210518` xref `0x141f082f1` in `FUN_141f07fc0`; `cbPropCulledRender`); `model_culler.fx` (`0x1451fe050`; `ModelGPUCull_*`, `cModelGPUCulledInstanceData`; `cbModelCull` `0x14520e340` xref `0x141ed6a51` in `FUN_141ed6720`); resource strings `0x1451fe0c8`, `0x1451ffaf8`, `0x1451fe1d0`, `0x1451ffb50`; dispatch site UNKNOWN — [PROVEN (old doc) existence; dispatch UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:782-792, :1778
- Replay counts: m01_frame18345 2,269 DrawIndexedInstanced (236 instanced), 146 ExecuteIndirect, 35,141 instances, max 9,216; anno1800_frame125265 3,186/738, 190 EI, 84,378; 16-17 RTs, 104-129 shader modules; args e.g. `<294,164>`, `<216,165>`, `<1140,18>` — [SUSPECT (capture)] — src: Old docs/anno1800/engine/PERFORMANCE.md:590-607, :796-803
- CPU prop pre-add test: `0x141cd8bc3 MOVSS XMM0,[0x14550d794]` 0.7f, `JA 0x141cd8c26` (extent product < 0.7 → mesh not added) in `0x141cd8a30` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:819-826
- No hi-Z/occlusion pass found (strings hiZ/occlusioncull 0 hits over 110,261); only Z_REDUCTION_* (16/256/128) for SDSM `csReduceLightBounds` at `0x141da1bf3` — [NOT FOUND] — src: Old docs/anno1800/engine/PERFORMANCE.md:811-817
- Model render: `0x141ed6e90` logs `Common\Model\ModelRenderContext.cpp` (`0x14520e350`) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1571
#### Settings object and LOD tier
- Settings singleton `QWORD [0x1462bc5e8]`, 0x1b8 B (`0x141c3f7ff MOV ECX,0x1b8` → `0x1443d5968`, ctor `0x141c34cd0`); active tier at +0x90 (`0x141c34deb LEA RCX,[RDI+0x90]` → `0x141c720f0`); tier array +0x198 (`0x141c34f90`) stride 0x58, ≤5 (`0x141c35339 MOV R12D,5`, `/0x58` magic `0x2e8ba2e8ba2e8ba3`, `0x141c354b8 ADD R14,0x58`); serializer `0x141c72190` writes tiers in place (`0x141c35416`); parser `FUN_141c35560` reached only via vtable slot `0x1451f1998` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:987-992, :1110-1124
- Settings reader `0x141c72190` (180 instr) key order: ViewDistance +0x00, ObjectViewDistance +0x08, ClusterStartDistance +0x10, ClusterViewDistance +0x18, TerrainCacheSizeFactor +0x20, DClusterCacheSizeFactor +0x24, MinimumObjectSizeInPixels +0x28, PropFadeDistanceMultiplier +0x2c, LODDistances LOD0..4 +0x30..+0x40; squares into +0x04/+0x0c/+0x14/+0x1c and +0x44..+0x54; strings xref `0x141c72252`/`0x141c723a1` LODDistances, `0x141c721cb` ObjectViewDistance, `0x141c721f4` ClusterViewDistance; square stores `0x141c72419`, `0x141c72429..0x141c72469` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2945-2961, :927-929, :961-963
- With base settings+0x90: +0x98 ObjectViewDistance, +0x9c OV², +0xa8 ClusterViewDistance (+0xac square), +0xb0 TerrainCacheSizeFactor, +0xb8 MinimumObjectSizeInPixels (C8), +0xbc PropFadeDistanceMultiplier, +0xc0..+0xd0 LOD0..4, +0xd4..+0xe4 LOD²; base CORROBORATED by consumers, not from a call site (O9) — [INFERRED (corroborated)] — src: Old docs/anno1800/engine/PERFORMANCE.md:946-951, :2961-2965
- NOT FOUND: the 0x58-byte copy tiers[i] → settings+0x90 (scanned 113 fns' +0x90 operands, MOVUPS runs, vtable neighbours `0x141c36870`, `0x141c36c20`, `0x141c36c70`, `0x141c36e00`, `0x141c36eb0`, `0x141c363d0`, `0x141c36680`, `0x141c366e0`, `0x141c367a0`); `.text1` candidates `0x14a21b560`, `0x14b7f3503`, `0x14edd4bc6` — [NOT FOUND] — src: Old docs/anno1800/engine/PERFORMANCE.md:1126-1142, :3097
- Constructor tier defaults 20/60/140/200/400 and 0.01f vs live 30/60/100/200/1000 with multiplier 20; PRIORITY doc live read 30/60/100/200/600, viewDistance 750 (UltraHigh of enginesettings/default.xml) — C15 not decided — [SUSPECT (capture)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1139-1141, :3084
- Live read CEngineSettings+0x90: ViewDistance 1250, OV 1000, ClusterViewDistance 1125, PropFadeDistanceMultiplier 20, LOD 30/60/100/200/1000, +0x84=-1, fov 0.785398 — [SUSPECT (capture)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1085-1091
- settings+0xbc written only by the XML deserializer; four other +0xbc stores write other objects (`0x141c913ff`, `0x141dc4307`, `0x141e67d1d`, `0x141e86909`) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1093-1106
- `CGraphicsSettings_ApplyAndClamp 0x141c35770` clears dirty word +0x1b0 of `[0x1462bc5e8]`; `RefreshTerrainTechniques 0x141da5770` when +0x1b0 & 0x20 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1438, :1517
- FSRUpscaling key `0x1451e9138`, define `FSR_FP16_PATH` `0x14520ea70`, RTTI `.?AVFSR`; no adaptive quality symbol (DynamicResolution/AdaptiveQuality/ResolutionScale/TargetFrameTime 0 hits) — [PROVEN (old doc) / NOT FOUND] — src: Old docs/anno1800/engine/PERFORMANCE.md:1245-1257, :2377
- engine.ini switches in same record: DisableTMMU +0x35 (`0x140a6f7a0`, string `0x1450ff6d0`), EnableAnimationPruning +0x36, PreloadConfigs +0x30, EnablePropLoading +0x33, EnableShaderCache +0x31 — [PROVEN (old doc) for +0x35; others LEAD] — src: Old docs/anno1800/engine/PERFORMANCE.md:2510, :2609-2610
- Texture quality: start level = 2 − tier (`0x141c359bc`) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2605
#### Old-index contradictions (settings, shadows, gamma)
- F8 shadow depth format: SHADOWS "D32" unproven vs SHADOW-PASS descriptor `+0x34=2` D24_UNORM_S8_UINT or fallback D32_FLOAT_S8X24_UINT — UNRESOLVED — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:386-391
- F9 shadow kernel 16-tap Poisson vs 6 taps radius 1.5 (`defines.fxh:41-47` BRDF_SHADOW_SAMPLES 6) — UNRESOLVED — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:393-397
- F10 shadow up vector: test on light.x/light.y vs dir.x/dir.z (+0x18,+0x20) — UNRESOLVED — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:399-402
- F14 gamma: cInvGammaAdjusted +0x19c, cGammaAdjust +0x1a0 (constants.fxh:143-144), `cInvGammaAdjusted = 1/((device+0x34 - 1)+fVar41)`, `cGammaAdjust = cInvGammaAdjusted*fVar41` (fVar41 ±1) vs other docs 1/g swapped names vs `2.2/((device+0x34-1)+2.2)` — UNRESOLVED (read XMM9 constant) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:424-432
- F15 shadow tier: RE-RESULTS says tier changes neither partitions nor map size vs GRAPHICS-SETTINGS tier helper writing +0x108/+0x10c map edge 2048/2560/3072/4096/5120 and +0x120 count 2,2,3,3,4 for +0x54 tier — UNRESOLVED — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:434-441
- F29: `FUN_1417e3270` is SetTerrain (not ViewDistance shim); CEngineSettings+0x40 = first qword of 0x40-byte preset block (not AA sample table); per-preset values read from engine.ini not compiled — newer doc, older stale — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:549-550
- Old index row facts: 13-slot quality table CEngineSettings+0x4c..+0x7c, SMAA at +0x64 unread; GraphicsQuality preset enum `0x145e64f08` (6 entries), option/maxima tables `0x145f046a0`/`0x1451e3780` (13); Shadow is slot 2 (+0x54); apply order Object, ViewDistance, Lighting, Water, Shadow, Terrain; 51 ini keys/8 sections + 13 enginesettings keys; DeviceType code default DX11; preset readers `FUN_140a70370` vs `FUN_140a70580` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:55, :115, :123, :131
- Old index row facts: pass table at `0x141c389b0` (70 entries); `rd3d::CMessageQueue` 0x88 B 11 slots; session loader `CSessionLoaderJob::Execute` (vtable QCA slot 2) → LoadTemplate → `FUN_1411762d0` → 0x81/0x83 (XOR-masked submit)/0x85, job at session+0x2d0, submitted by `CGameSessionLoader` slot 12 → `FUN_1400ca070`; vertex-format registry `.rdata 0x145f24520` 25 entries (loop bound `0x141d4cf62 cmp r9d,0x19`), InlandWaterVertex `P3f_T4b_T4b_T4b_T2f_T3f_T1u`, NuggetsVertex `C4u_C4c_C4c` 16 B; input-action emitter `0x144257690` 299 entries, ladder `0x14247ADC0..0x14247C070` called from `0x1423C1253`, sentinels Invalid `0x5044C610`, AnyKey `0x58DEC725` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:72, :118, :132, :171, :196

### From batch-43

#### Pass table
- 0x141c389b0 registers 70 passes via FUN_141c3d9f0(context, group, index, jmp-thunk handler, name); groups 0xb Z pre-passes (CutOut, Terrain, Props, Streets, Decals, Model), shadows, reflections, main opaque, water, 0x12 compute (Water FFT, Physical waves, SSAO 0x141dc28d0), 0xd SDSM, 10 SSR, 0xe dynamic vegetation, 9 wave particles, tail (Post Effects, Phoenix, GUI, ImGui, ...); table research/anno1800/old-docs/readers/data/ENGINE-PASS-TABLE-2026-11-27.tsv — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1765-1787
- Handlers: terrain Z-pre 0x141DE4180, props Z-pre 0x141F07CE0, model Z-pre 0x141ED5E10, cut-out Z-pre 0x141ED5410, decals Z-pre 0x141CCDF00, distance cluster 0x141CD48A0 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1789-1792
#### Loaders (name -> containing function via .pdata)
- CSessionLoaderJob::Execute 0x140731c40, LoadTemplate 0x14072f8c0, StartLoading 0x14072d3b0, PrepareLoading 0x140730950, PublishSession 0x14072cb60; CSession::LoadIsland 0x141dbeb20; CTerrainIsland::SerializeBinary 0x141dd6890; CAreaLoader::CreateAreaContext 0x140aff650; CResourceHandler::LoadResourceDirectImpl 0x141f78c80; CShaderManager::InitDirectories 0x141e9a040; data/ENGINE-NAME-FUNCS.tsv (7,212/7,227 resolved) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:469-494,2111-2127
- LoadIsland 0x141dbeb20: alloc 0x118 doc (ctor 0x1400982f0 at +4), island alloc 0x6b8 ctor FUN_141dd5980(island, session+0x80), render obj 0x2d8 FUN_141efc6c0, path into puVar6[0x1f]+0x10, queue FUN_141f78490(renderObj,path,session,0,doc,0x70,0); 0x141f78490 allocs 0x58 job, vtable [+0x48](path) then [+0x10](job); island document read by callback (not decoded) — [PROVEN] / callback [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2129-2143
#### Command queue opcodes
- Message-name table 0x1451f0d10: 0x00 MESSAGE_QUEUE_EXECUTE 0x1451e5330, 0x49 OBJECT_CONVERT_TO_SPLINE_BASED_MESH 0x1451e58c0, 0x4a OBJECT_DELETE 0x1451e5f70, 0x4b OBJECT_RENDER 0x1451e5f60, 0x50 OBJECT_SET_CONDITIONS 0x1451e5ff8 (slot 0x1451f0f90), 0x76 PROP_SET_FLAGS 0x1451e5db0, 0x81 SESSION_CREATE_TERRAIN 0x1451e5e70 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:657-701
- DAT_1462d6d58 = per-thread rd3d::CMessageQueue; poster 0x141c58c50: queue=*(DAT+0xc8)[thread], vtable+0x30 begin(0x4a), +0x38 append 4 bytes, +0x40 submit — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:652-665
- 0x141c58f00 = OBJECT_SET_CONDITIONS poster; callers 0x141064f09, 0x140ad782d (in 0x140ad76c0, conds ebx, mask ebp), 0x140ad7d7c (in 0x140ad7b60, single-bit mask 1<<cl, id ax), 0x140b010b0 (0x140b00ef0), 0x140c6d88c (0x140c6d340), 0x141065ff7 (0x141065f50); 0x140ad7b60 posts both 0x4a and 0x50 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:671-689
- 0x140ad7b60 checks own +0xe flag, manager FUN_1400ea2a0, branches on manager+0x1f8 and +0x49 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:649
- rdgs::CRegrowManager::CutTree 0x1408d59c0 posts PROP_SET_FLAGS — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:703-707
#### Runtime log (game logfile)
- Log Anno1800_LOGFILE_..._2026-11-03 (352,421 B, 3,586 lines): DX12 device feature level 12.0 on RTX 4090; class counts CTexture12 2,714, CSession 640 (LoadIsland 210, ProcessResource 420, DoFinalizeLoading 10), CSessionLoaderJob 27, CBinkMovie 23, CCommandList12 18, CRenderInterface 11, CSessionManager 7, CMapGenerator 5, CToolOneDataLoader 3; rdgc::CGameClient::Run app entry; CRenderEngine::BeginFrame EssentialsLoaded gate live — [SUSPECT (capture)] — src: Old docs/anno1800/reference/testings/RUNTIME-LOG.md:8-99
- 7 sessions created via CRenderInterface::ProcessSessionCreate -> CSessionManager::CreateSession, terrain via ProcessSessionCreateTerrain; session type plain int at CSession+0x40, names from string — [SUSPECT (capture)] / +0x40 [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/reference/testings/RUNTIME-LOG.md:101-115
- Errors: CreateShaderResourceView failed 2/2,714; terrain_tundra.fx missing; dlc03_01_storm.xml ambient missing; test_data/ and data/dev/ placeholders; AMD GPU Services rc 6; ID3D12DebugCommandList1 query failed 18 — [SUSPECT (capture)] — src: Old docs/anno1800/reference/testings/RUNTIME-LOG.md:117-128
- Log does not show swapchain format, MSAA, vsync, RT formats, pass names — [NOT FOUND] — src: Old docs/anno1800/reference/testings/RUNTIME-LOG.md:130-138

### From batch-44

#### Superseded pointers
- RENDERING-ASSETS merged into ANNO1800-16-RENDERER-CORE.md; SCENE-CAPTURE into ANNO1800-08-LOAD-SEQUENCE-STREAMING.md; originals under Old docs/anno1800/archive/superseded-2026-11-27/ — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/rendering/RENDERING-ASSETS-2026-11-12.md:5-6; Old docs/anno1800/scene/SCENE-CAPTURE-2026-11-12.md:5-6
### From batch-46

#### Jobs / residency / timing
- Job pool:
  - Pool 0x1400c8fb0, sized from dwNumberOfProcessors (0x1400c909d).
  - 8 slots; the frame slot uses TIME_CRITICAL (0x1400c90dc..0x1400c9182; frame slot 0x1400c929a).
  - Work stealing keyed by job->vtable[0x20].
  - 10 ms SRW wait at 0x1400d2100.
  - Pass list: 0x141c42170.
  - [LEAD (old doc, unconfirmed)] — src: Old docs/audit/INDEX.md:64-66
- Residency and streaming:
  - 80 MiB residency over compressed .tmc payload, at 0x14f9937f0 / 0x14f993842 (CMP [RDI+0x24],0x5000000).
  - Streaming requests: 0x141dcfb40 / 0x141dde030.
  - Timing: 0x141eb3db0. The benchmark writer never auto-tunes.
  - [LEAD (old doc, unconfirmed)] — src: Old docs/audit/INDEX.md:64-66; Old docs/audit/PERF-BASELINE-2026-11-14.md:102-103
- Name leak: the 1800 name CreateTerrainQuadNode 0x141de21d0 leaked to 117. Overlays are per game; names-117.json is absent — [PROVEN per old doc] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:180-190
- The 1800 Bin\Win64 DLLs are third-party only, with no engine code — [PROVEN (scan)] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:392-407
- RenderDoc through engine.ini LoadRenderDocDLL does not work in this build, and injection into the running game is refused — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:370-388

### From batch-47

#### Shadows
- The engine ships 4 shadow partitions (viewer had 1): `settings+0x110 = 6 -> manager+0x1ec`, an SDSM 3-cascade chain. Split formula `n*(f/n)^((i+1)/N)`, overlap 1.1, `cLastFrameBlend = 0.9*sat(...)`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ENGINE-ARCHITECTURE.md:46
#### Distance clusters (`_fusedprop`)
- Engine distance-cluster pipeline: octree 16 m, builder `FUN_141d11110`, decision `FUN_141d136d0`, at most 20 builds per walk, FIFO cache `DClusterCacheSizeFactor x 50 MiB`, 8-byte vertices, 64x64 atlas tiles, 12-byte material elements capped at 0x4000. Gate variable `ClusterStartDistance`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ENGINE-ARCHITECTURE.md:45,56-57
- `LowPolyData` is the shipped distance-cluster geometry (old `READER-LOWPOLYDATA.md`). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:183
#### Per-object cull
- Engine cull formula: `D = (1 + 0.1*h/65535)*d^2 - |ext|^2`; cull when `D > OV^2`; fade over `0.8*OV^2 .. OV^2`. Min size `540*size/(sqrt(D)*tan 0.375)` vs `MinimumObjectSizeInPixels` (6 at Q4). The viewer log printed minpx 18 against the tier value 6; this mismatch is unresolved. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ENGINE-ARCHITECTURE.md:48,61
- Prop distance + screen-size cull is at decompiled `renderer.c` 270408-270434 and 85370-85378. These are corpus line numbers, not addresses. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:84
- The prop draw constant block is 56 dwords. `GLOW_ENABLED` travels as a toneMap.y bit in the viewer layout. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/REFACTOR-SPLIT.md:85,100
#### Device
- The query at 0x141d44780 is `D3D12_FEATURE_D3D12_OPTIONS` (feature 0), not ARCHITECTURE (1). The size 0x3c is the 15-dword OPTIONS struct. +8 is `MinPrecisionSupport`, and `+0x320` bit0 holds its bit 1, `SHADER_MIN_PRECISION_SUPPORT_16_BIT` (`d3d12.h:2337-2338,2391`). This corrects the old `ANNO1800-16-RENDERER-CORE.md:55,189,190,505`. — [INFERRED] — src: Old docs/process/REFACTOR-SPLIT.md:103
#### Other addresses named in the old doc set (pointers to old sources)
- DDS reader 0x141db9090. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:56
- `cbPerFrame` fill 0x141e678a0. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:366-367
- Session-loader job `FUN_1411762d0`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:261
- EndFrame chain 0x141c56340. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:394
- The active quality tier is copied into `CEngineSettings + 0x90`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:68,436
- Pass object 0: engine+0x300 bit 0, +0x360 membership, dead pass ids, pass 16. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:396
- Logger `rdsdk::CLogger`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:476
- Python 3.5 binding surface. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:480
- Live-state path `CToolOneManager` / `/uset9export`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:483
- Subsystem list from the old consolidation (where each topic lived): containers/FileDB, PseudoXML (tag walker, CDATA, escape table, `+0x91` direction, grammar over 24,643 files), `.cfg` ConfigType table, `.rdm`/BONELINK/`LowPolyData`, DDS, `.fxo` (cache key/hash3, families, define table, technique sets, PSO cache `pso_cache.xml`), island documents, load sequence, terrain pages (`.ctt`/`.tmc`, `cbTerrainNode`, skirts, LOD), materials/bake/tint, vegetation (`cbPropGenerate`), lighting (`cLgtAmbient/Diffuse`, scattering, eye adaptation), SDSM shadows, renderer core, graphics settings, camera/window/input, PHX UI, unread formats/sound/`.a7t*`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:50-76
- The old `.text1` section holds 320 MB of code, of which only 10% was analysed (2026-11-03). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:568
- Binary Ninja string scan on one Anno executable database: 3,565,714 strings, scan range 0x140001000-0x157c0ca00. The default `analysis.limits.stringSearch` (0x100000) truncates it. Which game's database this was is not stated. — [UNKNOWN] — src: Old docs/tooling/BINJA-SETTINGS.md:80
