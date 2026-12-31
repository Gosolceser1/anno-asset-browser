# ANNO 117 — engine architecture and reconstruction map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [The whole run, from start to finished picture (Anno 117, installed exe, 2026-12-27)](#the-whole-run-from-start-to-finished-picture-anno-117-installed-exe-2026-12-27)
- [0. Evidence base — correction of the 2026-11-30 "packed exe" premise](#0-evidence-base--correction-of-the-2026-11-30-packed-exe-premise)
- [1. Image layout — where code and data actually are](#1-image-layout--where-code-and-data-actually-are)
- [2. Bootstrap and lifecycle](#2-bootstrap-and-lifecycle)
- [3. Object system — RTTI and vtables](#3-object-system--rtti-and-vtables)
- [4. Manager architecture — the 309-name corpus](#4-manager-architecture--the-309-name-corpus)
- [5. What is connected, end to end (PROVEN flows)](#5-what-is-connected-end-to-end-proven-flows)
- [6. Priority order for the next recovery steps](#6-priority-order-for-the-next-recovery-steps)
- [7. Tables and tools](#7-tables-and-tools)
- [8. CDaytimeManager: the clock of the day, its advance, and the light over 24 h (job 89, installed exe, 2026-12-27)](#8-cdaytimemanager-the-clock-of-the-day-its-advance-and-the-light-over-24-h-job-89-installed-exe-2026-12-27)
- [Job 74: the elements a building carries on its dummies (catapults, scorpions, archers) (2026-12-27, installed Anno 117 exe + shipped files)](#job-74-the-elements-a-building-carries-on-its-dummies-catapults-scorpions-archers-2026-12-27-installed-anno-117-exe--shipped-files)
- [Job 76: where a trailer stands behind its vehicle (Anno 117, 2026-12-27, installed exe raw `code` + shipped files)](#job-76-where-a-trailer-stands-behind-its-vehicle-anno-117-2026-12-27-installed-exe-raw-code--shipped-files)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

Game: **Anno 117 - Pax Romana**, `Anno117.exe` (385,723,896 B, SHA-256
`12C74B5C106F9C8B29A47B2952DD25356E603EC92F99BF50FBB23ED6C67CF45E`), image base `0x140000000`, image end
`0x157203910`. Database: `tools/Anno117.exe.bndb` (Binary Ninja view_1; 232,292 functions, analysis idle).
Anno 117 only: no Anno 1800 address or behaviour is evidence here. Labels: **PROVEN**, **INFERRED**, **UNKNOWN**,
**NOT FOUND**, **NOT PRESENT**. Viewer status is not part of this map; it is in the per-subsystem notes.

**The installed game is a newer build** (found 2026-12-20: 390,386,168 B, SHA-256 `4FCB96B3706A1126...`). Addresses in these
documents are from the analysed 385,723,896 B copy and do not hold in the installed exe. The viewer's 117 reads were moved
to the installed build; to find a moved or stale address run `tools/dev/anno_research.exe both addresses rust "<game folder>"`
(`tools/dev/README.md`).

This map is the index and the connection layer: what the engine is made of, what is proven about how the parts
call each other, and what is still missing before a 1:1 reconstruction is possible. The per-subsystem notes are
linked where they exist.

## The whole run, from start to finished picture (Anno 117, installed exe, 2026-12-27)

One list of the whole run of the installed `Anno117.exe` (`4FCB96B3...`), in the order things happen. Read with
`tools/dev/anno_research.exe 117 code/short/callers/slots`. Anno 117 only; the list of Anno 1800 is in
`docs/anno1800/engine/ANNO1800-ENGINE-MAP.md`.

How to read a row:

- **Function**: the address where the function starts.
- **Name**: (T) = the name stands as a text in the exe, in or for this function; (o) = our own name.
- **Called from**: the address of the call instruction, and the function it stands in. "slot" = the call goes through
  a table of functions; the address of the table slot that holds the function is given.
- **Label**: PROVEN = the call stands at that address and goes to that function (checked, see below). What a function
  does is told in a few words from its texts and its calls; where that is only read from texts it says "by its texts".
- "goes on to" = the first address only jumps to the second one.

**Check (2026-12-27):** every row was tested by a script against the exe: the function starts at its address, and the
instruction at the cited call address is a call or jump to it (or the cited table slot holds it, and the call
instruction uses that slot offset). Rows tested: 144 links in the 87 rows, 0 wrong. Not tested: row 1 (copy-protected code).

**Start**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 1 | Program entry | `0x14e28fbe0`, jumps to `0x14df6e3dc` | PE entry (o) | Touches all pages, then enters copy-protected code. | Windows | PROVEN start; the way from here to row 2 is UNKNOWN (no reference to `0x144f1c960` found; protected code, not unpicked) | section 2 |
| 2 | C runtime start | `0x144f1c960` goes on to `0x155af8b30` | CRT start (o) | Sets up the stack check value (`0x144f1d730`), then jumps to row 3. | jump at `0x144f1c960` | PROVEN | - |
| 3 | C runtime main | `0x144f1c7ec` | `__scrt_common_main_seh` (o, by its shape) | Runs the start-up lists of the C runtime, calls row 4, then the exit functions. | jump at `0x155af8b3d` in `0x155af8b30` | PROVEN | - |
| 4 | main | `0x140386d90` | main (o) | Builds the client object on its stack (constructor `0x14831b180`, class table `0x145445498`; its field +0x10 is the window job object, class table `0x145445250`), reads the argument count and list (`0x1472da140`, `0x1472da148`). | `0x144f1c8ed` in `0x144f1c7ec` | PROVEN | - |
| 5 | Game main | `0x1404608a0` | game main (o) | Makes the life-cycle object `[0x1474cae28]` (`0x1432a0a70`), runs rows 6, 35 and 84 in this order: start-up, the loop, shutdown. | `0x140386dd2` in `0x140386d90` | PROVEN | - |
| 6 | Global start-up | `0x143279aa0` | `rdgs::CAppLifecycleFlow::PerformGlobalStartup` (T) | Sets life-cycle state 1, calls the start function object (row 7), sets state 2. | `0x1404609cf` in `0x1404608a0` | PROVEN | - |
| 7 | Run | `0x140473dd0` -> `0x140460c70` | `rdgc::CGameClient::Run` (T: "rdgc::CGameClient::Run::<lambda_1>") | Refuses a second running game (OpenMutexA/CreateMutexA "Anno 117: Pax Romana"), copies the arguments, then rows 8 to 34. | slot `0x145444d70`, called at `0x143279ae4`; then `0x140473dd4` | PROVEN | - |
| 8 | SDK start | `0x14223ef60` | `rdsdk::InitRDSdk` (T) | Job scheduler (object `[0x1472e65d0]`), log, file thread, video, GPU vendor libraries (by its texts). | `0x140460fb9` in Run | PROVEN | - |
| 9 | Start options | `0x140466f70`; lookup `0x140467870` | options (o) | Registers the option names ("/checksum", "/nointro", ...); `0x140467870` asks whether one was given. | `0x140460dd6`; first lookup `0x14046100b` | PROVEN | `data-loading-speed.md` ("Start options") |
| 10 | Crash and report settings | `0x1404626a0` | (o) | "Anno8", `data/base/config/pc/bloomberg/bloomberg_settings.ini` (by its texts). | `0x14046128c` in Run | PROVEN | - |
| 11 | Init | `0x140464290` | init (o) | Rows 12 to 32. | `0x140461547` in Run | PROVEN | - |
| 12 | Archives and file index | `0x140463850` | `CGameClient::InitRDAFileSystem` (T) | `maindata/file_h.db`, checksum, the `.rda` archives, `data/base/config/game/vanilla.txt`. | `0x14046457f` in init | PROVEN | `data-loading-speed.md` (job 131) |
| 13 | Mods | `0x1404655b0` | (o) | Folders "mods", "mods{}" (by its texts). | `0x1404645a7` in init | PROVEN | - |
| 14 | Start flags, data job | `0x140461eb0` | (o) | "data/console"; starts the loading of the game data (row 15). | `0x140464603` in init | PROVEN | `data-loading-speed.md` |
| 15 | assets.xml, templates, properties | `0x14330a900` -> `0x142a32650` | data loader (o) | Reads `assets.xml`, `templates.xml`, `properties.xml`. | `0x140462210` in `0x140461eb0`; `0x14330a918` | PROVEN | `data-loading-speed.md` (job 131) |
| 16 | Rendering init | `0x140465bf0` -> `0x140465c80` | `CGameClientWindow::InitRendering` (o, from older notes) | Picks the graphics adapter, then rows 17 to 28. | client slot `0x1454454a8`, called at `0x140464741` in init; then slot `0x1454454d0`, called at `0x140465c1b` | PROVEN | section 2 |
| 17 | Window | `0x140466a20` -> `0x1423ac0a0` goes on to `0x14a6f9460` | create window (o) | Icon `data/base/graphics/ui/appicons/anno8.png`; `0x14a6f9460` calls RegisterClassExA (`0x14a6f95bb`) and CreateWindowExA (`0x14a6f95fc`, import slot `0x14534c0f0`). | `0x1404663fe` in InitRendering; `0x140466a69` | PROVEN | - |
| 18 | Render interface | `0x142fba3f0` goes on to `0x14e0dffa0`; constructor `0x1422bd0c0` | `CRenderInterface` (T, lock name) | Makes the object that takes the render commands, global `[0x14746f878]`. | `0x1404664d4` in InitRendering; `0x14e0dffd1` | PROVEN | section 2 |
| 19 | Engine object | `0x1422ac0c0` | engine constructor (o) | 968 bytes; clears the manager array, writes the engine global `[0x14746f0c8]` at `0x1422ac249`; class table `0x1455726c0` set at `0x14046651f`. | `0x140466513` in InitRendering | PROVEN | section 2, 5.4 |
| 20 | Engine creation | `0x1422b6310` | `rd3d::CRenderEngine::Create` (T) | Rows 21 to 28. | `0x14046653e` in InitRendering | PROVEN | 4.1, 5.4 |
| 21 | Engine settings | `0x1422a7d10`; files `0x1422badd0` | `CEngineSettings` (T) | Settings object; `data/base/config/engine/enginesettings/default.xml` and `extended.xml`. | `0x1422b64b1`, `0x1422b64d3` in Create | PROVEN | 5.3 |
| 22 | Graphics device | `0x14235a440` goes on to `0x14a5e98e0` | device init (o) | Engine slot 5. What it makes was not read: UNKNOWN beyond the call. | engine slot `0x1455726e8`, called at `0x1422b64de` | PROVEN link | - |
| 23 | Settings applied | `0x1422baed0` | `rd3d::CRenderEngine::UpdateEngineSettings` (T) | Applies the settings to the engine. | `0x1422b662d`, `0x1422b663e` in Create | PROVEN | `data-loading-speed.md` |
| 24 | Managers | `0x14235a470`; common factory `0x1422b5600` | manager factory (o) | Loop over the 49 manager ids; result stored at engine+0x90+id*8 (`0x1422b665c`). | engine slot `0x1455726f0`, called at `0x1422b6659`; `0x14235a8f5` | PROVEN | 4.1, 5.4, `managers/ANNO117-MANAGER-MAP.md` |
| 25 | Engine slot 7 | `0x14235a960` | UNKNOWN | Called once in Create after the managers. What it creates was not read. | engine slot `0x1455726f8`, called at `0x1422b66c6` | PROVEN link, purpose UNKNOWN | - |
| 26 | Drawing steps (passes) | `0x1422aca10`; one step `0x1422b5170` | register passes (o) | 162 calls of `0x1422b5170`, with names like "Compute Animations", "Build TLAS". | `0x1422b6d81` in Create; first `0x1422aca51` | PROVEN | `data-loading-speed.md` |
| 27 | Inputs and outputs of the steps | `0x1422aee20`; `0x1422b52e0` | `DefineRenderPassIO` (o, from older notes) | 292 calls, each with a resource name ("animationBlendCommands", ...). | `0x1422b6df5` in Create; first `0x1422af995` | PROVEN | - |
| 28 | Shaders | `0x1425e0390` | `rd3d::CShaderManager::CheckForPrecompiledShaders` (T) | Checks the compiled shader files. | `0x1422b71de` in Create | PROVEN | `data-loading-speed.md` |
| 29 | Wait for the game data | `0x14330a990` | (o) | Waits until the data job of row 15 has finished. | `0x140464754` in init | PROVEN | `data-loading-speed.md` |
| 30 | Render command queues | `0x140464e40` | (o) | Makes queues 1 to 6 and 8 with `0x1422bd8b0` (queue 0 is made in InitRendering at `0x140466572`, 7 in row 34, 9 and 10 in row 33). | `0x140464c4c` in init | PROVEN | - |
| 31 | Interface | `0x140a63730` | (o) | "Init UiCore", "Create UI Managers" (by its texts). | `0x140464c51` in init | PROVEN | - |
| 32 | Scripts | `0x142e35fa0` | (o) | "config", "banana.lua" (by its texts). | `0x140464c69` in init | PROVEN | - |
| 33 | Loop object | `0x140469140` | loop constructor (o) | 160 bytes, class table `0x1454453f0`; +8 = the window job object; makes the eight jobs at +0x10 to +0x48 (rows 47 to 54). | `0x1404615fe` in Run | PROVEN | - |
| 34 | Loop start | `0x140469730` | (o) | Makes eight job queues with `0x148266f30` (thread groups 7, 2, 3, 4, 5, 5, 6, 1 into loop+0x5c, +0x64, +0x60, +0x68, +0x6c, +0x70, +0x74, +0x78); queues the loop itself (`0x1404699dd`) and the job of row 53 (`0x140469a0b`) with `0x140420f40`. Names of the thread groups: NOT FOUND as texts. | loop slot `0x145445418`, called at `0x140461615` in Run | PROVEN | - |

**Main loop**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 35 | The loop runs | `0x140469ae0` -> `0x1404202b0` | `rdsdk::CScheduler::Run` (T) | The main thread takes jobs until the scheduler is told to stop (byte +0x1564). If `[0x1472e6680]` is set, game main takes another way through `0x1404796d0`: UNKNOWN. | loop slot `0x145445428`, called at `0x140460b27` in game main; `0x140469aeb` | PROVEN | - |
| 36 | One job is run | `0x140421f40` -> `0x140421a50` | (o) | Takes the next job and calls slot 2 of its object (`0x140421a7d`). All "run" functions below are slot 2. | `0x140420321`; `0x14042236e` | PROVEN | - |
| 37 | One pass of the loop | `0x140469b00` | loop pass (o; T inside: "rdgs::CGameClock::NextGameTick", "Do pause tick") | Game clock, decides whether a game tick is due, then rows 38 to 55. | loop slot `0x145445400` (slot 2) | PROVEN | - |
| 38 | Wait for the jobs of the last pass | `0x140420b80` | wait for a queue (o) | Waits for queues loop+0x64 and +0x60 and two more. | `0x140469fad`, `0x140469fbc` in the pass | PROVEN | - |
| 39 | Sync point | `0x14046a9c0` | sync (o; T inside: "CGameEventManager::SynchronizeAndDispatchSyncEvents") | Rows 40 to 43; calls slots 3, 4, 5 of one object (which one was not read); commits render queues 5, 9, 10. | `0x14046a6ee` in the pass | PROVEN | - |
| 40 | Session loader step | `0x142fbe0d0` | `CSessionLoaderJob::UpdateState` (T, in older notes) | Jump table at `0x142fbe127`; see rows 56 to 64. Only when a loader exists (`[0x1472e6618]+0x290`) and the low two bits of its +0x38 are 0. | `0x14046ae4c` in sync | PROVEN | `data-loading-speed.md` ("Open points of the last rounds", 1) |
| 41 | Game events | `0x142fe7050` | (o) | Hands out the synchronised game events. | `0x14046ae80` in sync | PROVEN | - |
| 42 | Extra frame | `0x14046e630` | frame builder (row 67) | Only when byte +0x1a9b of the game object was set: builds and runs whole frames at once. | `0x14046adb6` in sync | PROVEN | - |
| 43 | Commit of a render queue | `0x1422be910` | commit (o) | Hands the recorded commands of one queue over (queue 8 here; 5, 9, 10 further down). | `0x14046ae66` in sync | PROVEN | - |
| 44 | Render queue wait | `0x1422beea0` | (o) | Called with the render interface and the queue number of the window job (+0x44). | `0x14046a766` in the pass | PROVEN | - |
| 45 | Second part of the pass | `0x14046b540` | (o) | Calls slots 6, 7, 8 of three objects (which ones was not read); commits render queues 2, 3, 4, 6, 7. | `0x14046a7d9` in the pass | PROVEN | - |
| 46 | Job: window and picture | `0x14046e1c0` goes on to `0x14046e1d0` | window job (o) | Builds the frame, see rows 66 to 73. Object = loop+8. | slot `0x145445260`; queued at `0x14046a803` (queue loop+0x5c) | PROVEN | - |
| 47 | Job at loop+0x10 | `0x14046be20` | (o) | Calls slot 16, 17 and 18 of three objects (which ones was not read). | slot `0x1454453d0`; queued at `0x14046a835` (queue +0x64) | PROVEN | - |
| 48 | Job at loop+0x18 | `0x140468c90` -> `0x140468ce0` | (o) | Events (`0x142fe7050`) and more; not read further. | slot `0x145445478`; `0x140468c99`; queued at `0x14046a870` (queue +0x60) | PROVEN | - |
| 49 | Job at loop+0x30 | `0x14046d7b0` goes on to `0x1483492f0` -> `0x14046d5b0` | (o) | Calls slot 12 of one object (which one was not read). | slot `0x1454452f0`; `0x14834944d`; queued at `0x14046a8a7` (queue +0x60) | PROVEN | - |
| 50 | Job at loop+0x28 | object made by `0x14046bf10` goes on to `0x1483328e0` | (o) | Its run function was not read: UNKNOWN. It has an inner job, queued at `0x14046a923`. | made at `0x140469369`; queued at `0x14046a8e0` (queue +0x60) | PROVEN link | - |
| 51 | Job at loop+0x38: game tick | `0x140468f50` -> `0x140468f90` | tick job (o) | Calls slots 13, 14, 15 of the objects it walks, with the byte job+9. That this is the game tick is INFERRED (the pass sets it up after `NextGameTick`). | slot `0x145445448`; `0x140468f67`; queued at `0x14046a950` (queue +0x60) | PROVEN | - |
| 52 | Job at loop+0x40 | `0x14046d950` goes on to `0x14834a870` | (o) | Not read further. | slot `0x145445320`; queued at `0x14046a97a` (queue +0x6c) | PROVEN link | - |
| 53 | Job at loop+0x20 | `0x14046d280` -> `0x14046d300` | (o) | Runs beside the loop and queues itself again through its function object (`0x140473c90`, slot `0x145444cc8`, queues at `0x140473cc0`) until loop+0x58 is set. That the job reaches this object through its +0x48 is INFERRED. | slot `0x145445360`; `0x14046d2a1`; first queued at `0x140469a0b` (queue +0x68) | PROVEN | - |
| 54 | Job at loop+0x48 | `0x140470420` goes on to `0x148350f30` | (o) | Calls `0x14e68ce60`. Who queues it: NOT FOUND in the pass (the pass only reads its done byte at `0x14046a0f6`). | slot `0x1454451d0` | PROVEN slot, caller UNKNOWN | - |
| 55 | The loop queues itself again | `0x140420f40` | queue a job (o) | Puts the loop object into its own queue (loop+0x5c): the next pass. | `0x14046a994` in the pass | PROVEN | - |

**Loading a session and its islands**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 56 | Ask for a session | `0x142fbeca0` | `CSessionLoaderJob::QueueSessionLoad` (T) | | `0x142fb6fa7` in `0x142fb67e0` | PROVEN | `data-loading-speed.md` |
| 57 | Start | `0x142fbf1f0` | `rdgs::CSessionLoaderJob::StartLoading` (T) | | `0x142fbe3ec` in UpdateState | PROVEN | same |
| 58 | Prepare | `0x142fc39f0` | `CSessionLoaderJob::PrepareLoading` (T) | | `0x142fbf2a0` in StartLoading | PROVEN | same |
| 59 | The loading job | `0x142fc5270` | `CSessionLoaderJob::Execute` (T) | Run function of the job. Who queues it: UNKNOWN (no direct caller). | slot `0x1456f6348` | PROVEN slot | same |
| 60 | Template | `0x142fc2990` | `CSessionLoaderJob::LoadTemplate` (T) | | `0x142fbf868` in `0x142fbf6e0`; also `0x142fc0efa`, `0x14e0facaf` | PROVEN | same |
| 61 | Events after loading | `0x142fc3db0` | `rdgs::CSessionLoaderJob::ConfigureEventSystemAfterLoad` (T) | | `0x142fbe5c2` in UpdateState | PROVEN | same |
| 62 | Finish | `0x142fc4270`; `0x142fc4850` | `rdgs::CSessionLoaderJob::FinishLoading` (T); `InitAfterLoadComplete` (T) | | `0x142fbe5cc` in UpdateState; `0x142fc46bd` | PROVEN | same |
| 63 | Publish | `0x142fc4ce0` | `rdgs::CSessionLoaderJob::PublishSession` (T) | | `0x142fbe5da` in UpdateState | PROVEN | same |
| 64 | Start the session | `0x142fc4f00` | `rdgs::CSessionLoaderJob::StartSession` (T) | | `0x142fbe5e4` in UpdateState | PROVEN | same |
| 65 | Island, render side | `0x1422e76c0` -> `0x14247a6c0` | `rd3d::CSession::LoadIsland` (T) | A render command starts the loading of one island. The steps inside were not listed here. | `0x1422c5741` in the replay (row 74); `0x1422e7781` | PROVEN link | - |

A second caller of UpdateState, `0x142df1a10` (table slot `0x1456e3610`), is known; who calls it is UNKNOWN.

**One picture**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 66 | Commit before the frame | `0x1422be910` | commit (o) | Window job: commits render queue 1, later queue 0 (`0x14046e353`). | `0x14046e33e` in `0x14046e1d0` | PROVEN | - |
| 67 | Building the frame | `0x14046e630` | frame builder (o) | Records the commands of one frame: rows 68 to 72. | `0x14046e349` in the window job; also rows 42 and 85 | PROVEN | section 2 |
| 68 | Settings of the frame | `0x1422baed0` | `rd3d::CRenderEngine::UpdateEngineSettings` (T) | | `0x14046e845` in the frame builder | PROVEN | - |
| 69 | Camera | `0x140a9b720`; `0x1422d9500` | camera (o) | Game camera, then the camera command. | `0x14046e926`; `0x14046e9f6` | PROVEN | - |
| 70 | Recording commands | `0x1422cefa0`; `0x1422cf090` | record (o) | Many calls, each records one command. | first `0x14046e676`; first `0x14046ea1c` | PROVEN | - |
| 71 | Begin of the frame is sent | `0x1422cf1b0` | begin-frame command (o) | Command 6; with picture kind 1 for the normal frame. Records it, or calls row 75 at once (`0x1422cf2bd`). | `0x14046ec72` in the frame builder | PROVEN | `data-loading-speed.md` ("Pass kind +0x3bc") |
| 72 | End of the frame is sent | `0x1422cf2f0` | end-frame command (o) | Command 7. Records it, or calls row 78 at once (`0x1422cf373`). | `0x14046eeca` in the frame builder | PROVEN | - |
| 73 | The commands are run | `0x1422bef30` -> `0x1422c07e0` | run the queues (o) | | `0x14046e38f` in the window job; `0x1422bf0cf` | PROVEN | - |
| 74 | Replay | `0x1422c0ae0` | replay (o) | 36168 bytes, one switch over all render commands. | `0x1422c099b`, `0x1422c0a6a` in `0x1422c07e0` | PROVEN | - |
| 75 | BeginFrame, interface | `0x1422cb4b0` -> `0x1422cb300` | `rd3d::CRenderInterface::BeginFrame` (T) | Marker "BEGIN_FRAME". | `0x1422c0d98` in the replay; `0x1422cb649` | PROVEN | 5.4 |
| 76 | Next frame pass, device test | `0x1422b85c0`; `0x1422b87b0` | `rd3d::CRenderEngine::PrepareNextFramePass` (T); `rd3d::CRenderEngine::TestDevice` (T) | Sets the picture kind (+0x3bc) and the first-pass byte. | `0x1422cb324` in `0x1422cb300`; `0x1422b8601` | PROVEN | 5.4 |
| 77 | BeginFrame, engine | `0x1422b8bf0` | `rd3d::CRenderEngine::BeginFrame` (T) | Asks all managers whether their loading is done (+0x3be). | `0x1422cb3fa` in `0x1422cb300` | PROVEN | 5.4 |
| 78 | EndFrame, interface | `0x1422cb690`; `0x1425d7990` | `rd3d::CRenderInterface::EndFrame` (T) | Mesh levels (`0x1425d7990`), then row 79. | `0x1422c0da7` in the replay; `0x1422cbceb` | PROVEN | 5.4 |
| 79 | The frame function | `0x1422b9220` | frame function (o; T inside: "PRERENDER (MANAGERS)", "PRERENDER: %hs", "EXECUTE_RENDER_PASSES", "POST_RENDER", "RESET", "PRESENT") | All drawing phases of one picture, rows 80 to 83. | `0x1422cbcff` in EndFrame | PROVEN | 5.4, `managers/ANNO117-MANAGER-MAP.md` 4.7a |
| 80 | Manager phases | `0x1422b9940` | (o) | Engine slot 8: four loops over the 49 managers (slots +0x50 to +0x68). | engine slot `0x145572700`, called at `0x1422b926c` | PROVEN | 5.4 |
| 81 | Drawing steps | `0x1422ba720`; `0x1422ba970` | execute passes (o) | Sorts the steps, starts the renderer jobs, runs each enabled step; `0x1422ba970` is engine slot 2 (slot `0x1455726d0`, called at `0x1422ba80f`). | `0x1422b9523` in the frame function | PROVEN | 5.4 |
| 82 | Present | device `[0x1472e7210]`, slot +0x98 | present (o) | Between device slot +0x78 with 5 and with 6. Which function the slot holds: UNKNOWN (device table not resolved here). | called at `0x1422b9772` in the frame function | PROVEN call, target UNKNOWN | 5.4 |
| 83 | Frame counters | `0x1422b8330` | (o) | Frame time block, once per presented frame. | `0x1422b979a` in the frame function | PROVEN | 5.4 |

**Shutdown**

| No | Stage | Function | Name | What it does | Called from | Label | More in |
|---|---|---|---|---|---|---|---|
| 84 | Shutdown | `0x140473d60` -> `0x1404616c0` | shutdown (o) | Life-cycle state 13 before, 14 after. | slot `0x145444de0`, called at `0x140460c1d` in game main; `0x140473d64` | PROVEN | - |
| 85 | Last frame, objects deleted | `0x140465180` | (o) | One last frame (`0x14046e630` at `0x1404651ca`), then deletes the game objects and the render interface. | `0x14046196f` in `0x1404616c0` | PROVEN | section 2 |
| 86 | Loop object ends | `0x140469a30`; `0x1404694a0` | (o) | Loop slot 6 gives the eight job queues back (`0x148269b00`); slot 0 deletes the loop. | slots `0x145445420`, `0x1454453f0`, called at `0x140465362`, `0x140465376` | PROVEN | - |
| 87 | Engine released | `0x14235a3f0` -> `0x1422b7460` | `rd3d::CRenderEngine::Release` (T) | Engine slot 0. | slot `0x1455726c0`; `0x14235a409` | PROVEN | - |

**Still UNKNOWN in this list (Anno 117):** the way from the protected entry to `0x144f1c960` (row 1); the other start
path through `0x1404796d0` (row 35); client slot 3 `0x140465900` (goes on to `0x148328fb0`, called at `0x140461297`
in Run); device init `0x14235a440` and engine slot 7 `0x14235a960` (rows 22, 25); names of the thread groups (row 34);
run function of the job at loop+0x28 (row 50); who queues the job at loop+0x48 (row 54); who queues
`CSessionLoaderJob::Execute` (row 59) and who calls `0x142df1a10`; the steps inside the island loading (row 65); the function behind device slot +0x98 (row 82).

### Where to start looking for ... (Anno 117)

| Looking for | Start at row |
|---|---|
| Program start, command line options | 4, 7, 9 |
| Archives, file index | 12 |
| Game data (assets.xml, templates, properties) | 14, 15, 29 |
| Settings of the engine | 21, 23, 68 |
| Window, graphics device | 16, 17, 22 |
| Managers of the engine | 24, 80 |
| Passes (drawing steps), their order and resources | 26, 27, 81 |
| Shaders | 28 |
| Main loop, jobs, threads | 34 to 37, 46 to 55 |
| Game tick, game clock | 37, 51 |
| Game events | 39, 41 |
| Loading a session, islands | 40, 56 to 65 |
| Camera | 69 |
| Render commands (who records, who replays) | 30, 43, 70, 73, 74 |
| Begin and end of a frame, present | 75 to 83 |
| Animation | 26 ("Compute Animations"), 27 ("animation..." resources), 79 |
| Interface, scripts | 31, 32 |
| Shutdown | 84 to 87 |

## 0. Evidence base — correction of the 2026-11-30 "packed exe" premise

The three 2026-11-30 Anno 117 notes (`ANNO117-OCEAN.md`, `ANNO117-SKY-CUBE.md`, `ANNO117-MODEL-RESOLVER.md`, and
the two others with the same block) said the shipped exe is packed, that BN analyses a different image, and that
data addresses from a byte scan are invalid. **That premise is wrong** (PROVEN 2026-12-05):

- BN's database names the same file (`original_filename = .../tools/Anno117.exe`), and BN reads at VA
  `0x14555f918` the bytes `CEngineSettings`, which is exactly the address the on-disk PE section table gives
  (`research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`).
- The addresses quoted as "BN 117" in the 2026-11-30 corrections (`CEngineSettings 0x1451e3a70`,
  `RTT_SKY_CUBEMAP 0x1451e4db0`, `cClothSimVertices 0x1451e9ee0`, …) are the addresses of those strings in
  **Anno1800.exe**. That is consistent with a cross-database mix-up when the two views were open (INFERRED); the
  addresses themselves are PROVEN by the byte search of both files.
- All corrected addresses and the proof per literal: `ANNO117-STRING-VA-CROSSCHECK.tsv`.

What is true (and was mistaken for packing): the image has non-standard section names/semantics — most functions
live in sections the PE header calls read-only data (§1) — and the **entry point is protected**: the PE entry is a
page-touch stub that jumps into an obfuscated blob (§2). Neither changes the address space. Consequence for the
tools: a code search for another address (string, global, vtable) must scan **all** sections, not only the
executable ones: `python -I tools/annore/pe/pe_xrefs.py tools/Anno117.exe --to 0xADDR --all-sections`.

## 1. Image layout — where code and data actually are

BN section table (PROVEN; semantics from `bv.sections`, sizes from the PE headers):

| section | start | size | BN semantics | what BN found there |
|---|---|---:|---|---|
| `.rdata` | `0x140001000` | `0x5345000` | ReadOnlyData | 0x140-0x145 function starts (code) |
| `.udata` | `0x145346000` | `0x1859000` | ReadOnlyData | engine strings (`CEngineSettings`, RTT block), code |
| `.text` | `0x146b9f000` | `0x957000` | Code | code |
| `.didata` | `0x1474f6000` | `0x328000` | ReadOnlyData | data/import-ish, some code |
| `.ecode` | `0x14781e000` | `0x3000` | ReadOnlyData | – |
| `.xdata` | `0x147821000` | `0x11000` | ReadOnlyData | – |
| `.edata` | `0x147832000` | `0xb5000` | ReadOnlyData | – |
| `.trace` | `0x1478e7000` | `0xf3e2bb4` | Unknown | **entry stub jumps here**; obfuscated blob (§2) |
| `.sbss` | `0x156cca000` | `0x5e668` | ReadOnlyData | globals |
| `.code` | `0x156d33000` | `0x327a68` | Code | code |
| `.rodata` | `0x15705b000` | `0x1a5a78` | ReadOnlyData | data |

Function starts by address byte (PROVEN, `bv.functions`): `0x140` 36,799; `0x141` 35,094; `0x142` 35,887; `0x143`
31,640; `0x144` 50,256; `0x145` 17,327; `0x146` 3,355; `0x147` 820; `0x148`-`0x156` about 1,400 each. About 207,000
of the 232,292 functions start below `0x146000000`, i.e. in the sections the header calls `.rdata`/`.udata` — the
section names and the execute flag are not a reliable code/data discriminator in this image. **Tool consequence:**
never select code by section characteristics for 117.

**Pseudo C warning (measured 2026-12-22):** `.text` is really the writable globals section (segment `rw-`). Its label makes
Binary Ninja replace globals by the file's value, usually 0. Of 286 sampled functions that read it, 262 show a null
access or an already decided `if` (15 of 766 other functions). Check branches and globals in the disassembly until the
label is corrected (`tools/binja/README.md`, `fix_section_label`).

Strings used by the engine (PROVEN): the render-target name block `0x145561c98..0x145562198` (45 `RTT_*` strings,
listed in `rendering/ANNO117-OCEAN.md` §4); `CEngineSettings` `0x14555f918`; the effect-parameter strings
`cSkyTarget` `0x14559be70`, `cSkyTexture` `0x14559be80`; `cClothSimVertices` `0x145588880`. All in `.udata`.

## 2. Bootstrap and lifecycle

**Addresses of the installed exe (looked up again 2026-12-27).** This section was written for the older build. Where an older address has a confirmed place in the installed exe, it stands behind it as "installed exe: ...". Call addresses and offsets inside these sentences are still those of the older build. The order of the whole run in the installed exe, with its call addresses, is the list "The whole run, from start to finished picture" near the top of this file. Two statements below no longer hold there: `main` is found (rows 2 to 5 of that list), and the window is created in `0x14a6f9460` (row 17).

**PE entry `0x14e28fbe0`** — PROVEN from the disassembly (BN `_start`, `0x14e28fbe0..0x14e28fd5d`):

1. Saves the volatile registers, walks the section headers at `[__dos_header + e_lfanew + 0x18]` and, for every
   section with `IMAGE_SCN_MEM_READ` whose VA is below `0x1478e7000` (`.trace`), reads one qword from every `0x1000`
   page (`0x14e28fc8f..0x14e28fcce`). This is a **page-touch/warm-up stub**, not CRT startup.
2. Restores the registers and `jmp`s to `0x14df6e3dc` (`e9 82 e0 12 04` at `0x14e28fd59`).

**`0x14df6e3dc`** — the first bytes are `41 54 9c 52 49 c7 c4 03 6f 2a 6a 48 c7 c2 …` (PROVEN read): obfuscated
control flow, not a normal prologue. BN merged it into one function spanning `0x14df6e3dc..0x15548c1ce` (≈124 MB,
from `.trace` to the end of the image), which cannot be a real function. Decompiling at that address (2026-12-05)
produces obfuscated HLIL — flag-bit arithmetic (`var_10 = (o<<0xb)|…`), stack juggling (`*(rsp-8) = arg7`,
`*(rsp-0x18)` reads) and an invalid `❓` line — so the layer is not decompilable as-is. **The real CRT entry/main is
NOT FOUND** by static entry walking: the replacement entry goes through a protection/obfuscation layer. What it does
before reaching the engine is UNKNOWN.

Consequence for recovery: the bootstrap must be reconstructed from **anchors** (imports, subsystem strings,
constructors, settings objects, window class) rather than from the entry chain.

**RTTI verification of the anchor classes (offline, 2026-12-05).** Resolving each vtable's Complete Object Locator
(`tools/annore/pe/rtti_class.py`) confirms the class identities used throughout this map: the engine's concrete vtable
`0x14556cfa8` -> `CAmKUsHLMIykvrFctfcicx`, the base engine vtable `0x145569870` -> `JTsawsaiNdLToAPbHXql`, the host
vtable `0x145569288` -> `dkdlSNAuByZMmmlrVqPvkoo`. The texture manager's secondary vtable `0x14556bc50` resolves to the
*same* class `oJgBenwDaHvqzLSsTXvARTdK` with COL offset **32**, i.e. a multiple-inheritance base subobject at `+0x20` —
independently confirming the secondary-vtable layout derived from the factory store at `0x1423594dd`.

**Unwind-map evidence for the anchor chain (offline, no BN).** The exception directory (`.pdata`) plus a
relative-call scan (`tools/annore/pe/pe_callers.py`, mmap-based) resolves the creators without the decompiler:
the engine constructor `sub_1422aaf90` (installed exe: `0x1422ac0c0`, looked up again 2026-12-27) is called at **`0x140466443`** inside the device setup `sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27) [WRONG, 2026-12-28 (job 92): the caller of `0x1422ac0c0` in today's exe is **`0x140466513`** (`0x140466513 E8 A8 5B E4 01 call 0x1422ac0c0`; tool `about 0x1422ac0c0` lists only this call site), not `0x140466443`]
(which itself has no direct callers — it is invoked through the device table `0x1454404b0`). The host constructor
`sub_1422bbf90` is called at **`0x14e03bfbb`** inside **`0x14e03bf90`**, and that function is called from
**`0x142fb8cd0`**, which has **no `.pdata` range** (code in `.rdata`, i.e. the protected/obfuscated region; the
function body also carries obfuscated string data). So the last unprotected bootstrap step is the engine creation in
`sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27); the host is created from the protected layer, and the code connecting the entry to it deliberately
has no unwind data — which is why `main` cannot be reached by function walking.

**Frame chain upward (older build, offline `.pdata` scan 2026-12-05; installed frame function is `0x1422b9220`, see §5.4):** the per-frame phases function `sub_1422b80f0` (installed exe: `0x1422b9220`, looked up again 2026-12-27) is
called only from `sub_1422ca560` (installed exe: `0x1422cb690`, looked up again 2026-12-27) (`END_FRAME`), which is called from `sub_1422bf9b0` (installed exe: `0x1422c0ae0`, looked up again 2026-12-27), `sub_1422ce1c0` (installed exe: `0x1422cf2f0`, looked up again 2026-12-27) and
`sub_142427650` (installed exe: `0x1424287a0`, looked up again 2026-12-27). `sub_1422ce1c0` (installed exe: `0x1422cf2f0`, looked up again 2026-12-27) is called from the device module at `sub_14046e560` (installed exe: `0x14046e630`, looked up again 2026-12-27) (0x14046edfa) and from
`0x140b3f88d` (no `.pdata`). `sub_14046e560` (installed exe: `0x14046e630`, looked up again 2026-12-27) is called from `sub_1404650b0` (installed exe: `0x140465180`, looked up again 2026-12-27), `sub_14046a8f0` (installed exe: `0x14046a9c0`, looked up again 2026-12-27) and `sub_14046e100` (installed exe: `0x14046e1d0`, looked up again 2026-12-27);
`sub_1404650b0` (installed exe: `0x140465180`, looked up again 2026-12-27) is called from `sub_1404615f0` (installed exe: `0x1404616c0`, looked up again 2026-12-27) (0x14046189f), and `sub_1404615f0` (installed: `0x1404616c0`) is called from **`0x140473c94`**,
a site with **no `.pdata` range** — i.e. the protected layer owns the outer loop. So the unprotected frame driver
tops out at `sub_1404615f0` (installed exe: `0x1404616c0`, looked up again 2026-12-27); everything above it is the protection layer. This mirrors the bootstrap result: the
engine is created in unprotected code, while the host and the outer loop live behind the stripped-unwind layer.

**Anchor path established 2026-12-05 (PROVEN, one step at a time):**

1. `CEngineSettings` is a **runtime-named object**, not an RTTI class. Its constructor is `sub_1422a6be0`
   (PROVEN, `0x1422a6be0..0x1422a6d60`): it stores the vtable `.?AVzWrprKlRgxUJmSrueegNVsnN::vftable` at
   `[this]`, builds a std::string at `+0x8` and assigns it the literal **"CEngineSettings"** (`lea rdx,
   [data_14555f918]` at `0x1422a6c6c`), then initialises the containers at `+0x28`/`+0x30`. The earlier note called
   this address a destructor; it is the constructor (the function starts 0x80 bytes earlier than the quoted
   `sub_1422a6c60`; `sub_1422a6c60` is mid-body).
2. It is called from `sub_1422b51e0` (`0x1422b51e0..0x1422b6175`) exactly once, after `operator new(0x258)` — the
   object is **0x258 bytes** (PROVEN immediate). `sub_1422b51e0` gates on `*(arg2+0x7a) & 8` and calls
   `j_sub_14a08bbf0(&arg1[1], arg2)` before the allocation (a settings/config input, UNKNOWN type).
3. `sub_1422b51e0` is called from `sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27) (`0x140465bb0 (installed: `0x140465c80`)..0x14046684d`) at `0x14046646e` — a device/adapter
   setup function that emits **"No compatible graphics adapter found"** and calls `sub_1424259e0`,
   `sub_142425cd0`, `sub_1424264b0` (D3D adapter/device selection, INFERRED from the strings and callees).
4. `sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27) has **no direct callers**: it is referenced only as data at `0x1454404f0`, a slot in the
   function-pointer table at `0x1454404b0..0x145440520` (entries include `0x140465ac0`, `0x140466890`, `0x140465b20`,
   `0x140465830`, `0x1404668e0`, `0x140466b00`, `0x140460160`, `0x140464d00`). That table is referenced from
   `.trace` (`0x148310d57` -> `0x145440508`, `0x152879658` -> `0x145440500`) — i.e. the protected/obfuscated start
   code calls the renderer's device entry points through this table (PROVEN references, INFERRED direction).
5. The same `sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27) allocates the engine object: `operator new(0x3c8)` at `0x14046642c`, calls
   **`sub_1422aaf90` (installed exe: `0x1422ac0c0`, looked up again 2026-12-27)** at `0x140466443` (the **base constructor**, PROVEN `0x1422aaf90 (installed: `0x1422ac0c0`)..0x1422ab3b9`), then installs
   the **concrete vtable `.?AVCAmKUsHLMIykvrFctfcicx::vftable`** over it at `0x140466448` (PROVEN). The base
   constructor zeroes the **49-entry manager array at `+0x90`** (`memset(&arg1[0x12], 0, 0x188)`), initialises the
   phase word and the `+0x300/+0x328/+0x35c/+0x3a4/+0x3c4` fields, creates the temp allocator (`new(0x30)` +
   `InitializeCriticalSection`, string **`CTempAllocatorInternal`** at `0x1422ab364`, published at
   `data_1474697a8`), and publishes the engine at **`data_147469840` (installed exe: `0x14746f0c8`, looked up again 2026-12-27)** (`0x1422ab119`). A second writer
   `sub_14a091430` (`0x14a091477`, relocated region, caller `0x1422bc4b0`) also stores the global; its role is
   UNKNOWN (re-init or engine swap).
6. A second object is involved in the same setup: `data_147469fd8` (the app/host object, role INFERRED from its
   use). It is set by `sub_14e03bf90` (`0x14e03bfc3`, a `.trace` function called through the thunk
   `j_sub_14e03bf90` at `0x140466404`) and by `sub_1404650b0` (installed exe: `0x140465180`, looked up again 2026-12-27) (`0x140465278`). `sub_14e03bf90` allocates
   **0x278 bytes**, constructs the host with **`sub_1422bbf90`** (PROVEN, `0x1422bbf90..0x1422bc33c`), publishes it
   at **`data_147469818`** (inside the ctor) and at `data_147469fd8` (caller), then allocates a **0x1b8**-byte object
   with vtable `.?AVHGYNNtCycDQtgpgdxFrMRoiu::vftable{for .?AVGlCMryFVIaXJpOa}` at `data_147469fe0`, and registers
   two callbacks in `data_1474c39a0`/`data_1474c39c0` (`sub_1404b25c0` with `sub_1422be280` / `data_1422be490`).
   The host ctor installs `.?AVdkdlSNAuByZMmmlrVqPvkoo::vftable`, embeds an object at `+0x30` (vtable
   `.?AVBkGVcSgGNcjOPqxzDxBDqnJDSKFzEkysfjcOE::vftable`), creates the named locks
   **`NoteDispatcherRegisterAccessLock`** (0x30 bytes) and **`CRenderInterface`** (0x30 bytes), and initialises
   vectors at `+0x70` (0x30), `+0xb0` (0x90), `+0x150` (0x30), `+0x190` (0x28), `+0x1c0` (capacity 0x2000),
   `+0x1d8` (capacity 0x2000) and `+0x1f0` (0x18), with `-1` sentinels at `+0x21c`/`+0x26c` (PROVEN). `sub_1422bc780`
   looks objects up across the host's vectors; `sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27) then creates two 0x140-byte aligned objects
   (`sub_1422a9fd0`) at `[host+0x180]`/`[host+0x188]` (0x1404664cf/0x1404664fe), a 0xa8-byte object at `[host+0x50]`
   and a 0x18-byte object at `[host+0x60]` (PROVEN stores).

So the current anchor chain is: protected `.trace` start -> device dispatch table `0x1454404b0` -> device/adapter
setup `sub_140465bb0` (installed exe: `0x140465c80`, looked up again 2026-12-27) -> **engine object** (`new(0x3c8)`, base ctor `sub_1422aaf90` (installed exe: `0x1422ac0c0`, looked up again 2026-12-27), concrete vtable
`CAmKUsHLMIykvrFctfcicx`, global `data_147469840` (installed exe: `0x14746f0c8`, looked up again 2026-12-27)) + **settings object** (`sub_1422b51e0` ->
`CEngineSettings` ctor `sub_1422a6be0`) + **app/host object** `data_147469fd8`. The real `main`/`wWinMain` itself is
still **NOT FOUND**; the chain proves which engine code the protected start reaches first. The window
class/creation path is NOT FOUND yet.

## 3. Object system — RTTI and vtables

Census (offline, `tools/re-scan/tables/rtti_census.py --exe tools/Anno117.exe`; table
`research/anno117/engine/tables/ANNO117-RTTI-CLASSES.tsv`): **32,172 type descriptors**, **27,158 complete object
locators**, **23,899 classes with a vtable**, one or more vtables per class, slot counts recorded per class (max 2000,
i.e. a heuristic cap for tables that run on).

- The *structure* is standard MSVC x64 RTTI and is usable: TypeDescriptor → COL → vtable slots, with the class
  hierarchy RVA available for base-class recovery.
- The *names* are obfuscated: most class names are long random identifiers (`CloaHmWP…`, `FCteQksZ…`), while
  template arguments and some namespaces survive (`?$CJobGeneric@…CJolt@rd3d…UpdateTerrain…` proves a Jolt physics
  integration class and the `rd3d` namespace). `CEngineSettings` is **not** an RTTI class name (it is a runtime
  string assigned by the constructor `sub_1422a6be0`); the class behind it is one of the obfuscated ones — class
  identity for 117 has to be established from strings/callers, not from the RTTI spelling.
- **NOT PRESENT in the RTTI names: human-readable `*Manager` class names.** The 104 table rows matching
  `Manager|Mgr` are random substrings of obfuscated identifiers, not manager classes. This is a real difference
  from Anno 1800's manager corpus (where `CTextureManager` etc. are RTTI names); it is why the 117 manager corpus
  below is string-based.
- Class identity that *is* proven: the vtable address and its slots (e.g. the texture interface table
  `0x14556bbc8`, §5). Vtable-function maps for all 23,899 classes are in the TSV.

Open: the class-registry/reflection layer (how a class name maps to a factory) is UNKNOWN; 1800 uses a CRC32
class-name hash for save/network identity — whether 117 does the same must be proven in Anno117.exe, not assumed.

## 4. Manager architecture — the 309-name corpus

Method: one offline pass over every section for manager identifiers in ASCII (`C…Manager`, qualified
`…Manager::Method`, and source paths `…\FooManager.cpp`), then every RIP-relative load of those strings
(`tools/re-scan/managers/manager_census117.py`). Table:
`research/anno117/engine/tables/ANNO117-MANAGERS.tsv`; summary: `managers/ANNO117-MANAGER-MAP.md`.

| count | item |
|---:|---|
| 309 | distinct manager names |
| 754 | manager name strings |
| 271 | managers with at least one code reference to one of their strings |
| 97 | managers with at least one named method (`C…::Method`) |
| 68 | managers with a source path (`D:\Projects\Anno8MS\Source\Components\…`) |
| 64 / 4 | managers whose source is under `Components\GameSession` / `Components\RenderEngine` |

The source root is **`D:\Projects\Anno8MS\Source\Components\`** (PROVEN string) — internal project name `Anno8MS`.
The categories this exposes: `GameSession\Manager\{Session,Meta,AI,…}` (game/session managers: `CGameSessionManager`,
`CSessionManager`, `CSeasonManager`, `CGameObjectManager`, `CMetaGameObjectManager`, `CWorldManager`,
`CTerrainManager`, `CSessionRandomManager`, …) and `RenderEngine\{Common,Fusion}\Manager`
(`CTextureManagerFS` `RenderEngine\Fusion\Manager\TextureManagerFS.cpp`, `CModelManager`
`RenderEngine\Common\Manager\ModelManager.cpp`, `CTerrainManager` also under `RenderEngine\Common\Manager\Terrain…`).

Evidence grade of this corpus: the **names, methods, source paths and referencing code addresses are PROVEN**; the
manager *implementations* are not. A name string referenced by a function proves the function mentions the manager,
not that it is a member. Per-manager construction, ownership, update and shutdown are the next recovery step
(method in `managers/ANNO117-MANAGER-MAP.md` §4).

Core (engine-facing) managers already located, with the strongest evidence:

| manager | methods / strings | source | user addresses (PROVEN refs to the name strings) |
|---|---|---|---|
| `CGameSessionManager` | `OnStartSession`, `CloseCurrentSession`, `OnResumeSession`, `GetRegionGUID`, `PeerEnteredSession`, … | `GameSession\Manager\Session\GameSessionManager.cpp` | `0x14317cd0e`, `0x14317db32`, … |
| `CTerrainManager` | `AddHeightAdjustmentDirtyRect`, `LoadMaterialSet` | `GameSession\Manager\Session\TerrainManager.cpp`; `RenderEngine\Common\Manager\Terrain…` | `0x1425f8060`, `0x1425fccff`, `0x142d26542` |
| `CTextureManagerFS` | `Initialize`, `LoadTexture` | `RenderEngine\Fusion\Manager\TextureManagerFS.cpp` | `0x142391afb`, `0x142391db4`, `0x142392475` |
| `CTextureManager` | `UpdateEngineSettings` | — | `0x142600684`, `0x142602723` |
| `CWorldManager` | `BuildTrees` | `GameSession\Manager\Session\WorldManager.cpp` | `0x142d3993b`, `0x1444d82b9` |
| `CModelManager` | `LoadModelObjectLOD` | `RenderEngine\Common\Manager\ModelManager.cpp` | `0x142593668`, `0x14259902c` |
| `CGameObjectManager` | `ReInitDummyPositions`, `ReInitFeedbackAssetDefinition` | `GameSession\Manager\Session\GameObjectManager.cpp` | `0x14317799b`, `0x14424f4a3` |
| `CMetaGameObjectManager` | `CreateGameObject`, `DeleteGameObject`, `SerializeBinary` | `GameSession\Manager\Meta\MetaGameObjectManager.cpp` | `0x1434ac567`, `0x1434ac799` |
| `CSeasonManager` | `UpdateSeasonalRiverHeight`, `ForceSeason`, `SwitchToNextSeason` | `GameSession\Manager\Session\SeasonManager.cpp` | `0x142cd1ac5`, `0x142cd51f9` |
| `CSessionRandomManager` | `Init` | `GameSession\Manager\Session\SessionRandomManager.cpp` | `0x142d0845e`, `0x142d0870f` |
| `CMemoryTrackingManager` | — | — | `0x14439c854`, `0x1443bbcc9` |
| `CRenderManager` | member names `m_TextureMapLock`, `m_VideoLoadLock` | — | `0x140b48942`, `0x140b48a4b` |

`CSessionRandomManager` is the first deterministic-state anchor: its only proven method name is `Init`, which
suggests its state is seeded once rather than per frame (INFERRED from the name; the body is not read) — the
random/scheduling path to trace for simulation parity. `CTerrainManager`'s two proven methods are the terrain
dirty-rect and material-set path into the world system. Neither is implemented yet.

### 4.1 The two manager factories — construction is found (PROVEN)

Manager objects are not created ad hoc: both factories are `switch` dispatchers that allocate a fixed size, call
one constructor and publish the object in a global. This is the 117 analogue of Anno 1800's manager type-id
registry. Full table (id, size, alignment, constructor, name, global):
`research/anno117/engine/tables/ANNO117-MANAGER-FACTORY.tsv`.

- **Engine/common factory `sub_1422b44d0`** (`0x1422b44d0..0x1422b5113`). The type id is the **low byte of RDX**
  (`movzx eax, dl`), accepted range `0..0x30`; the dispatch is a 4-byte relative jump table at **`0x1422b5114`**
  (`mov ecx, [__dos_header + rax*4 + 0x22b5114]; add rcx, __dos_header; jmp rcx`). Each case allocates and calls a
  constructor; several publish a global (`data_1472e19xx`). Named so far (constructor's own string, PROVEN):
  `0x0e`=`CParticleManager` (`0x500`), `0x0f`=`CModelManager` (`0x1900`), `0x10`=`CPropManager` (`0x8380`),
  `0x11`=`CClothManager` (`0x280`), `0x12`=`CCollisionManager` (`0x200`),
  `0x13`=`DecalUpdateContextPool` (`0x340`), `0x16`=`CConfigManager` (`0x7d20`),
  `0x1b`=`CTerrainManager` (`0xe40`, alignment `0x40`), `0x25`=`LowPolyDataPoolCS` (`0x290`),
  `0x26`=`CPostEffectManager` (`0xff0`). The other ids keep their size/constructor as UNKNOWN names.
- **Render/backend factory `sub_142359340`** (`0x142359340..0x1423597dc`). Type id in the second argument (byte),
  accepted range `0..0x27`; a second switch. Proven case: **id 3 = `CTextureManager`** — `new(0x2110)`, constructor
  `sub_1426005e0` (its own strings are `CTextureManager`), vtable `.?AVoJgBenwDaHvqzLSsTXvARTdK::vftable`, two
  secondary interface tables stored at index `[4]` = byte **+0x20** = `data_14556bc50` and index `[0x412]` = byte
**+0x2090** = `data_14556bab8`, fields
  `[0x413]=0`, `[0x414]=0`, and the instance published at **`0x1472e1938`**.
- **The factories are virtual methods of the engine object**, not free functions called through a data
  table (PROVEN 2026-12-05):
  - base engine vtable `.?AVJTsawsaiNdLToAPbHXql::vftable` at **`0x145569870`**: slot 6 (`+0x30`, data ref
    `0x1455698a0`) = **`sub_1422b44d0`**, the common manager factory;
  - concrete engine vtable `.?AVCAmKUsHLMIykvrFctfcicx::vftable` at **`0x14556cfa8`**: slot 6 (`+0x30`, data ref
    `0x14556cfd8`) = **`sub_142359340`**, the backend manager factory (override). Other slots: 0 = destructor
    `sub_1423592c0` (frees the 0x3c8-byte engine), 2 = `sub_1422b9840`, 5 = `0x142359310`, 7 = `sub_142359830`,
    8 = `sub_1422b8810` (manager lifecycle pass, §5.4), 9 = `sub_142359970` (**streaming pump**: when
    `[engine+0x3c1]` is set and `[engine+0x3a0]` is 1/2, iterates the ring at `[engine+0x378]` with the mask at
    `[engine+0x380]`, start `[engine+0x388]`, count `[engine+0x390]`, under the lock at `[engine+0x398]`, calling
    `sub_14239aac0(0x370, entry)` up to 0x400000 per entry, then resets the state), 10 = `sub_142359a70`, 13 = `0x140469410`,
    15 = `0x1423a09a0`.
    The worker `sub_14239aac0` (`0x14239aac0..0x14239ae81`) keeps a cursor at `+0x50` and a pending entry at
    `+0x58` over the entry's vector `+0x18/+0x20`, walks the per-entry sub-list at `+0x18/+0x20`, and only schedules
    when the two sub-entries exist and their byte counters at `+0x14` pass the `0x400000` / `0x800000` budget
    comparisons; otherwise it advances the cursor (PROVEN fields).
  So the engine exposes a virtual `CreateManager(type)` at `+0x30`, implemented by the base and overridden by the
  backend; the *caller* that loops the 49 ids and stores the results at `engine+0x90` is still NOT FOUND (see the
  negative scan in `managers/ANNO117-MANAGER-MAP.md` §4.7).

**The manager type enum (PROVEN).** Both factories switch on the same 49-value type id, and the engine names those
ids: `0x145569390..0x145569518` is an array of **49 string pointers** read by the frame loop (§5.4) into
`PRERENDER: %hs` markers. In order (id = index, name VA in `ANNO117-MANAGER-TYPES.tsv`):

`MT_COMMAND`, `MT_STATISTICS`, `MT_BUFFER`, `MT_TEXTURE`, `MT_SHADER`, `MT_MATERIAL`, `MT_CONSTANTS`, `MT_RAYTRACE`,
`MT_SESSION`, `MT_LIGHT`, `MT_CAMERA`, `MT_SCENE`, `MT_SHADOW`, `MT_PHYSICS`, `MT_PARTICLE`, `MT_MODEL`, `MT_PROP`,
`MT_CLOTH`, `MT_COLLISION`, `MT_DECAL`, `MT_GHOST`, `MT_DEBUG`, `MT_CONFIG`, `MT_AMBIENT`, `MT_SSAO`, `MT_PROBEGRID`,
`MT_SPRITE`, `MT_TERRAIN`, `MT_SPLINE`, `MT_STREET`, `MT_WATER`, `MT_INLANDWATER`, `MT_SKY`, `MT_BORDERLINE`, `MT_MISC`,
`MT_ENVIRONMENT`, `MT_UNDISCOVERED`, `MT_DISTANCECLUSTER`, `MT_POSTEFFECT`, `MT_GUI`, `MT_HOUDINI`, `MT_SIMPLYGON`,
`MT_LOCALSHADOW`, `MT_PROTOTYPE`, `MT_PHOENIX`, `MT_PATHTRACE`, `MT_ANIMATION`, `MT_POLYGON`, `MT_GRADIENT_CIRCLE`.

The name↔class join is PROVEN where both sides exist: `0x0e` MT_PARTICLE = `CParticleManager`, `0x0f` MT_MODEL =
`CModelManager`, `0x10` MT_PROP = `CPropManager`, `0x11` MT_CLOTH = `CClothManager`, `0x12` MT_COLLISION =
`CCollisionManager`, `0x13` MT_DECAL = `DecalUpdateContextPool`, `0x16` MT_CONFIG = `CConfigManager`, `0x1b`
MT_TERRAIN = `CTerrainManager`, `0x25` MT_DISTANCECLUSTER = `LowPolyDataPoolCS`, `0x26` MT_POSTEFFECT =
`CPostEffectManager`, `0x03` MT_TEXTURE = `CTextureManager` (device factory). In addition `0x08` MT_SESSION is the
render engine's `rd3d::CSessionManager` (`CreateSession` `sub_14ad9f370`, `ReleaseSession` `sub_1425d7a60`, global
`0x1472e19d0`) — INFERRED from the type name and the factory's 0x50-byte object whose vector at `+0x30..+0x40` is
exactly what those methods use; it is **not** the gameplay `CGameSessionManager`
(`managers/ANNO117-MANAGER-MAP.md` §4.8). The common factory creates 38 of the 49 ids; the other 11 (e.g. MT_COMMAND,
MT_TEXTURE, MT_SHADER, MT_MATERIAL, MT_CONSTANTS, MT_GUI, MT_HOUDINI, MT_SIMPLYGON) are backend-specific and come from
the second factory or are not created there.

The `CTextureManager` construction and the per-frame update now join at field level: the constructor initialises
`+0x2090/+0x2098/+0x20a0` (decompiler indices `[0x412]/[0x413]/[0x414]`), and `sub_1423915c0` (`CTextureManager`
update, vtable `0x14556bb38` slot 5) reads exactly
`arg1[0x413]`, `arg1[0x414]` and the budget at `+0x2108` (inside the 0x2110-byte object). The `CTextureManagerFS`
loader functions (`Initialize` `sub_1423923c0`, `LoadTexture` `sub_1423917f0`) are driven from that update; the FS
class's own constructor is still NOT FOUND.

`CTerrainManager` construction: factory id `0x1b` -> `new(0xe40, 0x40)` -> constructor **`sub_1425f77e0`** (PROVEN;
its own name string `rd3d::CTerrainManager::CTerrainManager` at `0x1425f8060`). The constructor stores primary
vtable **`0x145590a40`** (`lea` at `0x1425f780b`, bytes `48 8d 05 2e 92 f9 02`) and a secondary table
`data_1455909b0` at `+0x20`; slot 0 is `sub_1425f8170`, slot 3 `sub_1425f84e0`, slot 4 `sub_1425f91d0`, slot 5
`sub_1425f99c0`. Which slot is its per-frame update is UNKNOWN (the slot bodies reference no `TerrainManager`
string).

## 5. What is connected, end to end (PROVEN flows)

Only flows with both ends in Anno117.exe are listed; name-only managers are not counted as recovered.

### 5.1 Effect-parameter name → runtime resource (render-resource registry)

`sub_1424e8af0(renderer, name)` walks the name-keyed resource vectors at `renderer+0xc8..+0xd0`; each element's
`+0x28..+0x30` vector holds string-keyed resources; the comparison is length (`+0x18`) then `memcmp`. A second
lookup `sub_1424e8bd0` and a default creator `sub_1425638e0(nullptr, name, type)` complete the chain. This is the
route by which the shipped shaders' parameter names become GPU resources: the **sky** binder
(`sub_1425f02a0`/`sub_1425ef030`) uses it for eight targets and is documented step by step in
`rendering/ANNO117-SKY-CUBE.md` §3. Consumers of the same registry: cloth (`cClothSimVertices` family) and water.

### 5.2 Texture manager interface

`CTextureManager`'s **primary vtable is `0x14556bae8`** (symbol
`.?AVoJgBenwDaHvqzLSsTXvARTdK::vftable`, device factory case 3). Its FS interface is the vtable region at
**+0xE0 = `0x14556bbc8`**: `+0xE0` `0x14252c330`, `+0xE8` `0x142391780`, `+0xF0` `0x1423917c0`, `+0xF8`
`sub_1423917f0` (`CTextureManagerFS::LoadTexture`), `+0x100` `0x142392030`, `+0x108` `sub_1423927f0` (request
entry), `+0x110` `0x142392b60`, `+0x118` `0x1423929e0`, `+0x120` `0x142392a50` (PROVEN reads, 2026-12-05). The
earlier note called `0x14556bbc8` a standalone function-pointer table; it is offset +0xE0 inside this vtable. The
manager-interface slots are `+0x70` `0x142602310`, `+0x78` `sub_1423915c0` (the update with the request queues),
`+0x90` `0x142524e90`, `+0x98` `0x142391440`, `+0xa0` `0x1426024d0` — candidates for the four frame passes (§5.4)
**if** the engine array stores the primary pointer (INFERRED; the dispatcher is not traced).
`Initialize` `sub_1423923c0` and `LoadTexture` `sub_1423917f0` are the manager's proven entry points; the
request-object fields and format/level branches are in `resources/ANNO117-TEXTURE-RESOLVER.md` §3.

The per-frame driver is `CTextureManager` (factory id 3, §4.1): update `sub_1423915c0` owns two 0x60-stride request
vectors (byte `+0x20d8..+0x20e0`; decompiler index `[0x41b]`), an upload vector (`+0x20f0..+0x2100`; index `[0x41e]`)
and a byte budget
(`+0x2108`), and flushes them through `sub_142393440`/`Initialize` (PROVEN; table in
`managers/ANNO117-MANAGER-MAP.md` §5). The path from a model/material to this manager (the caller that fills the
request) is **NOT FOUND**.

### 5.3 Settings object

`CEngineSettings` `0x14555f918` is the name assigned by the object constructor `sub_1422a6be0` (`0x258`-byte
object, created by `sub_1422b51e0`; §2). The 117 settings documents are
`data/base/config/engine/enginesettings/{default,extended}.xml` with 117-only keys (`LODAreas`, `LODMinDistances`,
`LODBias`, `FadeDistanceMultiplier`); the quality appliers that consume this object are **NOT FOUND**
(`runtime/ANNO117-ENGINE-SETTINGS.md`).

### 5.4 Frame execution and the manager schedule (installed exe, PROVEN)

The installed render-engine **frame function** is **`0x1422b9220`** (`~0x712` bytes, one part). It is called once
per frame from **`EndFrame 0x1422cb690`** at **`0x1422cbd00`**. It works on the 0x3c8-byte engine object at
**`[0x14746f0c8]`** (built at `0x1404664fc..0x14046653e` with `0x1422b6310`, primary vtable **`0x1455726c0`**).
It advances `[engine+0x358]` through phases **2, 3, 4, 5, 6, 7** and emits the UTF-16 markers `PRERENDER (MANAGERS)`
(`0x145566738`), `PRERENDER: %hs` (`0x145566718`), `EXECUTE_RENDER_PASSES` (`0x1455666e8`), `POST_RENDER`
(`0x1455666d0`), `RESET` (`0x1455666c0`) and `PRESENT` (`0x1455666b0`). The old `sub_1422b80f0` / `[data_147469840]`
addresses are from an older build and do not describe the installed frame function.

**Manager array fill (installed, PROVEN).** In the engine setup **`0x1422b6310`**, the loop
`0x1422b6650..0x1422b666d` runs id = 0..48, calls engine vtable slot **`+0x30`** (`0x1455726c0 + 0x30` =
**`0x14235a470`**) with `(engine, id)` and stores the returned pointer at **`engine+0x90+id*8`** (`0x1422b665c:
mov [rsi+rdi+0x90h], rax`). `0x14235a470` handles ids **0..6 and 39** explicitly (its own constructors/vtables);
for all other ids it tail-calls the common factory **`0x1422b5600`**. The common factory returns **null** for
ids **29 (MT_STREET), 40 (MT_HOUDINI), 41 (MT_SIMPLYGON) and 43 (MT_PROTOTYPE)**. Id **45 (MT_PATHTRACE)** is
built only when device `[0x1472e7210]` slot `+0x108` answers true for feature 2, and then returns the subobject at
`+8` (vtable `0x1455967e8`). The installed 49 manager names are the qword table at
**`0x14556e630..0x14556e7b8`**, in the same id order as the old `0x145569390` table.

**Before the `PRERENDER (MANAGERS)` marker (PROVEN order):**

1. `[engine+0x358] = 2`. If main-view byte **`[engine+0x3c0] != 0`**, the device `[0x1472e7210]` gets
   `vtable+0x78(2)`. Then engine `vtable+0x40` = **`0x1422b9940`** runs four 49-entry loops calling manager
   slots **`+0x50`, `+0x58`, `+0x60`, `+0x68`** in that order.
2. `[engine+0x358] = 3`.
   - **`0x1425993e0(M)`** (`M = [0x1472e7308]`, model manager): updates model instance data. Calls
     `0x14259aaf0(M, [M+0x528])` and `0x14259af00(M, [M+0xda0])`; sizes/reuses the
     **`ModelInstanceDataUpdateBuffer`** at `M+0x6c8` (`0x1455a38b8`) from the byte lengths at
     `M+0x6d8/+0x6e0` and `M+0x728/+0x730` rounded to 512; uploads the staging slices through renderer
     `0x1424e9790/0x1424e9870/...` effect passes and clears the scratch vectors.
   - **`0x1425f3f10()`**: spline-manager work. Takes `[0x14746f5f0]` (MT_SPLINE manager), calls `0x1423cf3b0`
     on `manager+0x48` (GPU vertex buffer for the 48-byte records at `+0x68..+0x70`), binds the effect at
     `manager+0x60` and mesh at `manager+0xa8`, uploads the records when non-empty and draws, then empties
     `+0x68..+0x70`.
   - **Pass A (`+0x70`)**: for id = 0..48, if `engine+0x90+id*8` is non-null call `[mgr vtable+0x70]`
     (`0x1422b9298..0x1422b92ae`, `rbx=|engine+0x90..|`, `ebp=0x31`).
   - **`[0x1472e72c8]`** is the **MT_CONSTANTS manager** (primary vtable **`0x145570ad8`**, set in
     `0x14238c320` at `0x14238c3cc`; also published as `0x1472e71c8`). The frame calls its slot **`+0xF0`** =
     **`0x14238c600`**: calls `0x142564460`, reads shader manager `[0x14746f2a0]+0x9f8`, and manages
     permanent GPU descriptor tables for constant buffers (`CPermanentDescriptorTablePoolFS`).
3. **Screen-target gate (main view only).** `0x1422b7f60` creates **`RT_SDR_SCREEN`** at `engine+0x308` and,
   when `([engine+0x384]&4) || [engine+0x3c2] || [engine+0x3c3]`, **`RT_HDR_SCREEN`** at `engine+0x310`
   (names `0x1455668b0` / `0x1455668a0`, creator `0x1426051c0`, then `[obj+0x48] &= ~2`).
   - If **`engine+0x300 != 0`** (video-capture object) **or `engine+0x3bf != 0`** (screenshot request), and
     the targets are absent, call `0x1422b7f60(engine)` to create them.
   - If **`engine+0x300 == 0` and `engine+0x3bf == 0`**, and `engine+0x308 != 0`, call `0x1422b82d0(engine)`,
     which releases both `+0x308`/`+0x310` through `[0x1472e7300]` (`0x1426052f0`) and clears them.
4. `[engine+0x358] = 4`. If `engine+0x300 != 0` and `[engine+0x3c0] != 0`, call `0x1424314b0(capture)`: reads
   the capture rectangle from capture `+0x50` and appends four 32-byte vertices to GUI manager
   `[0x1472e72b0]`'s `+0x90` list (via `0x14257ddd0` and the vector append in `0x1424314b0`).
5. Log **`PRERENDER (MANAGERS)`** (`0x1422b9324..0x1422b9333`).

**Pass B — `PRERENDER: <MT_*>` (`0x1422b9350..0x1422b938c`, PROVEN).** `rbx` walks the 49 name pointers at
`0x14556e630..0x14556e7b8`; `engine = rsi + 0x14556e630`. For each id: log `PRERENDER: %hs`, load
`rcx = [rbx+rsi+0x90]` = `engine+0x90+id*8`; if non-null call **`[mgr vtable+0x90]`**, else skip. The full
id → manager vtable → `+0x90` target and the action of every target is in
`managers/ANNO117-MANAGER-MAP.md` §4.7a. In short: 22 ids resolve to the shared helper `0x142525fe0` (walk the
step-helper vector at `this+8..+0x10` and call element `vtable+0x18`), 2 non-null ids are bare `ret` stubs
(`0x140394bf0`), 21 have their own function, 4 ids are null.

**After the manager loop and before `POST_RENDER` (PROVEN):**

- If `[engine+0xc8] != 0` and **`engine+0x3be != 0`**, call **`0x1425c97b0`** with `rcx = [engine+0xc8]`
  (ray-tracing prepare: checks `[rcx+0x40]`, main view `[engine+0x3c0]`, logs `RT Prepare` at `0x14559f860`, and
  builds RT buffer/instance data; called here only when the ready flag is set).
- If **`engine+0x350 != 0`**, call **`0x14250ec50`** (ImGui overlay; it returns at once unless
  `[engine+0x3c0]` and `[imgui+0xa8]` are nonzero; see `ANNO117-OPTIMIZATION-MAP.md` §7.4).
- `[engine+0x358] = 5`.
  - If **`engine+0x3be != 0`**: call `0x1422bc820(engine)` (clears renderer/pass command lists, walks the pass
    vector at `+0x270..+0x278` and resets per-pass/step work), bind `[0x1472e72e0]`'s lists at `+0x98` and
    `+0x90` through `0x1424735b0`, log **`EXECUTE_RENDER_PASSES`**, call **`0x1422ba720(engine)`** (runs the
    renderer jobs on `engine+0x240`, then calls each enabled pass object in `engine+0x258`), and finish the
    marker.
  - If `engine+0x3be == 0`: call the TLS render interface object (`gs:[0x58] -> +0x180 -> +0x10`) slot
    `+0x38` and skip the render passes/marker.
- `[engine+0x358] = 6`; log `POST_RENDER`; run all 49 managers slot `+0x98`; loop `engine+0x240` renderers
  slot `+0x38`; log `RESET`; run all 49 managers slot `+0xa0`; then the reset/PRESENT/PRESENT-end work
  (clear `+0x3c1`, increment `+0x338`, clear `+0x3c0`, call `0x1422b8330(engine)` for the FPS block, increment
  `+0x33c`, clear `+0x3bc`, etc.). The old `sub_1422b8810` is not the installed lifecycle entry.

**Gating bytes on the engine (PROVEN unless noted):** `+0x3c0` main view (set by BeginFrame path, cleared at
`0x1422b9790`); `+0x3c1` first pass for frame counter `+0x338` (set in `0x1422b85c0` at `0x1422b85f7`, cleared at
`0x1422b97a6`); `+0x3bc` picture kind (1 game frame, 2 off-screen, 0 impostor, set in `0x1422b85c0`, cleared at
`0x1422b988b`); `+0x3be` "all managers and renderers finished their essential loading" flag (set to 1 in
`0x1422b8bf0` at `0x1422b8db9` after checking every manager `vtable+0x30` and the renderer readiness checks);
`+0x3bf` screenshot request (set by `0x1422dda70` at `0x1422ddbfa`, consumed by `0x1422bb4f0` for `.png`/`.jpg`
at `0x1422b96c5..0x1422b96ca`); `+0x300` video-capture object (created by `0x1422bc470`, released by
`0x1422bc540`); `+0x2b0` render-interface pointer; `+0x350` ImGui object; `+0x308/+0x310` SDR/HDR screen targets.

**Manager interface slots.** Managers expose up to eight virtuals: `+0x50/+0x58/+0x60/+0x68` (called by engine
vtable slot `+0x40` = `0x1422b9940`), `+0x70` (pass A), `+0x90` (pass B, PRERENDER), `+0x98` (POST_RENDER) and
`+0xa0` (RESET). The shared no-op target `0x140394bf0` is a bare `ret`. The exact per-manager PRERENDER map is
in `managers/ANNO117-MANAGER-MAP.md` §4.7a.

### 5.5 Material system (PROVEN method contracts)

The material pipeline is now visible from the manager side:

- **Material file loading (PROVEN calls).** `sub_14258b8a0` (`0x14258b8a0..0x14258c7fd`) enumerates
  `data/shaders/materials/*.fxm` and processes each file through the relocated callbacks `sub_1482d31a0` and
  `sub_14ad167b0` plus string/path helpers; `ParseMaterialBlueprint` `sub_14258abb0` only parses component/option
  names (`.fxh` includes, unknown-name logging). No texture object is created in this stage, so the material→texture
  binding must happen later, when a material set is applied (UNKNOWN).
- **Model material-set application through the render command stream (PROVEN call chain).** `sub_1422e6980`
  (`0x1422e6980..0x1422e6bd5`) is a render-context command builder: it resolves the entity at
  `arg1+0x1c0/+0x1c8/+0x1d8` whose type byte satisfies `(flags & 0x1f) == 0xe` (entity type 14), builds the
  material-set path string from `arg3`, calls `sub_14247b0e0(entity, path, …)` — which parses the set via
  `sub_1423e34e0` — and then appends a command through the writer at `arg1+0x140` (opcode `0x17`,
  `(*[arg1+0x140] + 0x28)(…, 0x17)`). So model entities (type 14) receive their material set inside the render
  command stream that the scene/render path executes, and the set's textures are then loaded through the
  material-set loader chain (`sub_1423f8b30` → `sub_142602b60`). This is the model-side link; the entity-array
  layout is the same one the render context uses for other types (e.g. `(flags & 0x1f) == 0xa` in
  `sub_1422bf6b0`). **Upward closure (offline call scan):** `sub_1422e6980` is called only from the render-pass
  executor `sub_1422bf9b0` (site `0x1422c4766`), the same function that drives `END_FRAME`; `sub_14247b0e0` is called
  only by `sub_1422e6980`. The render context `sub_1422bf6b0` is called from `sub_1422bd7e0`, `sub_1422bde00`
  (three sites), `sub_1422cdf60`, `sub_1422dbab0` (two sites) and `0x1422dbb92` (no `.pdata`). So the model material
  command is issued during render-pass execution, driven by the per-frame schedule. **Terrain material sets use the same
  pattern (PROVEN call chain):** the render-pass executor `sub_1422bf9b0` also calls `sub_1422e7630` (site
  `0x1422c49eb`), which calls `rd3d::CTerrainManager::LoadMaterialSet` (`sub_1425fc8d0`, site `0x1422e7755`), which
  loads the set's textures through `sub_1423f8b30` → `sub_142602b60`. So both model-entity material commands
  (`sub_1422e6980`, site `0x1422c4766`) and terrain material-set commands (`sub_1422e7630`, site `0x1422c49eb`) are
  issued by the same render-pass executor. `sub_1425fc8d0`'s other direct callers are `sub_14247b660` (site
  `0x14247b821`) and a relocated function `0xa8f1d07` (site `0x14a8f1dc6`).
- **Material-component -> material-set -> texture link (PROVEN calls).** The material-component factory `sub_14269e980`
  (`0x14269e980..0x14269eb96`) creates component objects (0x58/0x60 bytes, kinds 3/4) whose handler table at
  `0x14558c990` contains `sub_1426b4bf0`. That handler applies a material set: `sub_1425fd370` copies the set record
  (fields `+0x20..+0x1e8`, incl. name strings) into the live handler and calls `sub_1423f8b30`, which loads the
  set's textures through `sub_142602b60` (`+0x110` alloc + object vtable `+0x70`). This is the closest proven chain
  from a material component (the object models/materials use) to texture acquisition; it is the same loader the
  terrain `LoadMaterialSet` uses, so model materials plausibly share it (INFERRED for models, PROVEN for the
  component path).
- **Material-set handlers are table-dispatched (PROVEN).** `sub_1426908a0` (`0x1426908a0..0x142690a41`) is the
  material-set record handler: it loads the set via `sub_1425fcec0` and builds its components via
  `sub_14269e980`, then tears down the temporaries. `sub_142690ab0` is its sibling. Both are referenced only as
  **data** (`0x14558f698`, `0x14558f608`) — they are entries in a serializer/handler table, not called directly. So
  material sets and components are created through the engine's table-dispatched deserialization path, which is
  why no fixed "model material loader" exists: the model-side binding is data-driven through this registry
  (specific model entry UNKNOWN).
- **Material-set parser is shared beyond terrain (PROVEN callers).** `sub_1423e34e0` (the material-set XML parser) is
  called from `sub_14247b0e0`, `sub_142479880` and `sub_142479950`; those in turn are called from `sub_1422e6980`
  (engine/render module) and `sub_142490da0` / `sub_14249d3d0` (scene/render module), not only from the terrain
  manager. So the material-set definition and its texture entries are consumed by the general render/scene path —
  the mechanism by which models receive material-set textures (the per-model entry point is still UNKNOWN).
- **Blueprint loading.** `sub_14258b8a0` scans **`data/shaders/materials/*.fxm`** (`0x14258b99d`) — the material
  blueprint directory. `rd3d::CMaterialManager::ParseMaterialBlueprint` `sub_14258abb0`
  (`0x14258abb0..0x14258b710`) parses a blueprint (`wchar16` path + manager), handles **`.fxh`** includes
  (`0x14258ac13`), and logs `"FX file {} references unknown material component {}"` / `"… unknown option {} from
  material component {}"` for unresolved names.
- **Bindless material tables.** `rd3d::CMaterialManagerFS::CreateBindlessMaterialTables` `sub_14238cb80`
  (`0x14238cb80..0x14238d0bb`) builds the per-component descriptor ranges and logs
  `"Could not find range for material component {} in material descriptor table"`.
  `rd3d::CMaterialManagerFS::BuildMaterialStructures` `sub_14238d650` (`0x14238d650..0x14238e980`) builds the
  structured/bindless material buffers, enforces **`MAX_MATERIAL_COMPONENTS`**, and logs missing components,
  non-structured-buffer components and missing bindless descriptor entries.
- **Registry.** `MT_MATERIAL` (id 5): class `AxgMkauxvQOjPjVBHAsskmWhW`, vtable `0x14556b7e8`, ctor
  `sub_142589da0`, size `0x1f70` (device factory case 5); `CMaterialManager`/`CMaterialManagerFS` name strings
  (`0x1455973a8…`, `0x14557ae88…`). The FS divide mirrors the texture manager (`CTextureManager`/
  `CTextureManagerFS`).
- **UNKNOWN:** the link from a material instance's texture names to `CTextureManager` requests — the bindless path
  builds descriptor tables, but the request-creation call site has not been traced.

### 5.6 Which way a building faces when it is placed (read in the installed exe 2026-12-27; job 42)

- **No file names a front, and no asset property sets a player start direction on land.** `GlobalConstructionAIBalancing` >
  `BuildingRotationOffset` exists in Anno 117 only with its default: `properties.xml` line 9467 says `Offset _0`; no asset or template fills the
  list (`anno_research.exe both about BuildingRotationOffset`). Readers `0x14294f3e0` (tag test `0x14294f52f..53a`, parser protected) and
  `0x14294fe50` keep the list at +0xB0/+0xB8. **PROVEN** (game data and code). `0x143eecd40` (called only by `0x143eeaba0`, which logs
  `rdgs::CAIStaticInfos::Create`) reads the same list from asset 141032 (`0x143eed37c mov edx,226E8h`; `0x143eed390 call 0x142a26590 ->
  0x14c819b50`; `0x143eed39e..3ac` loads +0xB0/+0xB8; empty list branches to `0x143eed495` at `0x143eed3af`). For each 8-byte item,
  `w[item+4]` is mapped 1→1, 2→2, 3→3 and 0 is skipped (`0x143eed3c3..3e5`, `0x143eed3ca je 0x143eed437`); a record in the CAIStaticInfos
  tree with the item's building id gets `mov byte ptr [r8+0DCh],r10b` (`0x143eed430`, bytes `45 88 90 DC 00 00 00`). So +0xDC is the stored
  BuildingRotationOffset quarter-turn (AI data), not a player ghost direction; with no entries in 117 it is never written from this list.
  Consumer of +0xDC: **UNKNOWN**. **PROVEN** for the store and data; **NOT PRESENT** for 117 asset entries.
- **`BuildModeStartDirectionOffset` is unused in 117 data.** `both about BuildModeStartDirectionOffset`: properties-meta.xml line 9904
  (definition only); 0 occurrences in `assets.xml`, `templates.xml` or `properties.xml`. Reader `0x142a78c40` takes tag
  `BuildModeStartDirectionOffset` (`0x142a79e33/0x142a79e37`; int +0x148 through `0x140402180`, default 0, call at `0x142a79e58`). Its only
  consumer in the executable is `0x14350c300`: `vcvtsi2ss xmm0,[rsi+148h]` (`0x14350c5fb`), `*1.57079637/90` (`0x14350c603/60b`;
  constants `0x146323e10`, `0x146324490`). **NOT PRESENT** as data values; default 0. **PROVEN**.
- **Only Water/Coast buildings are turned by `0x14350c300`.** The function looks up the Building component of asset `i[arg1+8]`
  (`0x14350c412` vtable call → `0x1429f5210` at `0x14350c41d`) and tests `byte [rsi+0x48]` (the `TerrainType2` bitmask read by
  `0x142a78c40`: bit 0 = `Water`, bit 1 = `Coast`; enum strings `Water` 0x1455682dc, `Coast` 0x14544b1dc, `Embankment`, `NormalLand`
  0x1456a7bb8, `Marsh`, `MarshStatic` via table `0x1456a31f0`; default `NormalLand`, properties.xml line 2594). Bit 0 test `0x14350c42e F6
  01 01`, bit 1 test `0x14350c44a..450`; if neither is set it returns at `0x14350c45f 0F 84 AA 02 00 00 je 0x14350c70f` **without writing
  +0x28/+0x29**. So the old “bit 0 = coast” wording was wrong: it is Water **or** Coast, and ordinary NormalLand buildings never enter this
  code. **PROVEN.**
  Special case: building id 117653 (`0x1CB95`, `MultiCopyDummy`, assets.xml line 406113) takes asset id and negated angle
  `-f[obj+0xa8]` (`0x14350c3f8`, `0x14350c400 vxorps`, mask 0x146327760) from a manager-held object (`0x14350c371..3ef`). For the normal
  path: `0x14350c470` builds a query key from the cursor point and u16 handle, `0x143176430` fetches the object, `vt2(...,446,1)` yields the
  terrain-point list; `arg3=0` calls protected `0x14fe90370` (collects points within 15, constant `0x146324348`; internals **UNKNOWN**) and
  takes the nearest point's angle `f[point+8]` (`0x14350c579..5bb`); `arg3=1` takes the middle point's angle (`0x14350c4d8..4f0`).
  Direction = `floor((angle_point + angle_extra + int(+0x148)*pi/2/90 + pi/8)/(pi/4)) mod 8` through `0x142266620`
  (`0x142266620..645`, constants `0x146323a74` pi/8, `0x146323bd4` pi/4; returns byte 0..7), stored to `b[+0x28]` and `b[+0x29]`
  (`0x14350c647 88 47 28`, `0x14350c64a 88 47 29`). If bit 0 (Water) is set, an extra branch reads `AllowWaterPlacement` +0x4C
  (`0x14350c64d..67f`) and may call vtable +0xE8 with a rotated direction (`0x14350c6fc..70d`). **PROVEN** except protected `0x14fe90370`
  **UNKNOWN**.
- **Where the ghost direction is really initialized: `0x1434fd070`, with no fixed land default.** The placing object is
  `rdgs::CBuildModeObject` (vtable `0x145740910`, size 832; factory `0x14314e9c0` case 0 allocates, calls ctor `0x1434fb090` and
  `0x1434fce80(r1, buildingId)` at `0x14314ea4f`). `0x1434fce80` gets the u16 handle under the cursor from `0x1432e4640`
  (`app+0x288+0x78` grid, cursor x/z `0x140a9b6c0()+0xa8/+0xb0`; fallback word +0x60), stores it in `w[obj+0x2cc]`, sets
  `i[obj+8]=buildingId`, and calls `0x1434fd070(obj,w[obj+0x2cc])` (`0x1434fcfe1 e8 8a 00 00 00`). During placement update
  `0x143501570` calls `0x1434fd070` again (`0x143501efa e8 71 b1 ff ff`). `0x1434fd070`:
  1. Returns immediately when building id is 0 or 117653: `0x1434fd09c je`, `0x1434fd0a2 3D 95 CB 01 00`, `0x1434fd0a7 je`.
  2. Takes `BuildModeRandomRotation` from Building +0x8C (`0x1434fd102 41 8B B7 8C 00 00 00 mov esi,[r15+8Ch]`; reader
     `0x142a78c40` tag at 0x142a799e8, default 0; 117 data: 386 assets.xml entries, 120×90 and 266×180, plus 5 templates at 180).
  3. Calls thunk `0x1431508e0` (`0x1434fd117 e8 c4 37 c5 ff`; bytes at 0x1431508e0 `E9 BB 8C 71 0B jmp 0x14e8695a0`, **protected**,
     reads manager+0xF8/+0x108/+0x120, writes one byte to +0x28). If it returns true, its byte is used. In another unprotected caller
     `0x14353bc60` this call is gated by debug option `"cache start direction for area (combined with buildings)"` (bit 6 of manager mode
     flags, string 0x14570b1d8; set in `0x14314c3a0` at `0x14314cbfc..cc36`). Whether it returns true for handle 0 is **UNKNOWN**
     (protected). **PROVEN** call/thunk/debug option.
  4. If it returns false and u16 handle ≠ 0: `0x1432e8180` (`jmp 0x14ef3c720`, protected) returns a record; weak-ref resolution
     `0x1437c4a40` on `[rec+0x40/+0x48]` gives object; direction = `0x142266620(f[obj+0xa8])` (`0x1434fd198..1a5`), i.e. adopts the
     target object's angle. **PROVEN** call path; record internals **UNKNOWN** (protected).
  5. If no handle/object resolves: sets `esi=90` (`0x1434fd1ab BE 5A 00 00 00`; thus even when `BuildModeRandomRotation` is 0, the
     default-0 case is overridden to the 90° random branch). Rotation code: for 90 (`0x1434fd1dd..1f0`) calls `0x140458ba0` (thunk to
     protected `0x1482fa620`) on `q[0x142d09730()+0x50]`, takes `i[p + i[p]*4 + 8] >> 30` = 0..3 quarter turns; for 180
     (`0x1434fd1c2..1db`) takes `(value >> 31)*2` = 0 or 2 quarter turns; rotates `b[+0x28]` by the table `[6,7,0,1,2,3,4,5,8]`
     (one call = −90°; bytes at `0x1434fd1fc..21c`) and writes it back (`0x1434fd21e`). The same pattern in unprotected `0x142cb6420`
     (`q[0x142d09730()+0x48]`, `0x142cb64ce/650b/653c`) picks one of `(0, pi/2, pi, 3*pi/2)` (`0x145586900`), so these top bits are
     quarter-turn counts; generator `0x1482fa620` itself is protected (**UNKNOWN** seed/distribution). Initial `b[+0x28]` before this:
     ctor `0x1434fb090` calls protected base ctor `0x14f980060` (`0x1434fb0aa`) and its unprotected body writes no +0x28/+0x29 (only
     +0x2B=1 at `0x1434fb571`); initial byte is **UNKNOWN** (protected base ctor; if 0, the fallback yields one of 0/6/4/2 =
     0°/270°/180°/90°, INFERRED).
  6. Calls `0x14350c300(obj, handle, 1, &cursorPoint)` (`0x1434fd25c e8 9f f0 00 00`) — for NormalLand this returns without change;
     for Water/Coast it overwrites +0x28/+0x29 as above.
  7. Applies `BuildModePlacement` flags at Building +0x174/+0x175/+0x176 = `AllowXZ`, `AllowAQ00`, `AllowAQ10` (`0x142a77e10` reads
     those three tags; `0x142a7a4f2..50a` copies defaults). If +0x174==0 and direction is even (parity table `[0,1,0,1,0,1,0,1,0]`) →
     −45°; if +0x175==0 and +0x176==0 and direction is odd → −45° (both branches `0x1434fd274..2a9` and `0x1434fd2c1..2f6` use
     table `[7,0,1,2,3,4,5,6,8]` = −1 index; table `[6,7,0,1,2,3,4,5,8]` at `0x1434fd1fc..21c` is the random-rotation table only).
     117 data: properties.xml line 2601 defaults all three to 1; 11 harbor assets (8 HarborWarehouse, 2 PirateBuildingKontorUnit,
     1 PirateBuildingKontor) set `AllowAQ00 0`/`AllowAQ10 0`. **PROVEN.** confirmed 2026-12-28 (job 104, raw code: reader
    `0x142a77e10` calls at `0x142a77e43/5c/6c/95`, block copy `0x142a7a4e1..50a`, ghost tables `0x1434fd26a..2f6`):
    `AllowXZ` allows straight dirs 0,2,4,6; `AllowAQ00`/`AllowAQ10` allow the two slanted-grid parity classes and
    slanted dirs (both 0 forbids slanted; only one -> parity test `0x14352af20`); full formula in
    `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md` "Job 104 (a)".
  8. Copies `b[+0x29] = b[+0x28]` (`0x1434fd2fa 41 0F B6 46 28`, `0x1434fd2ff 41 88 46 29`).
- **All writers/readers of +0x28/+0x29 found on CBuildModeObject:** writer `0x1434fd070` (current direction; also copies to +0x29 as saved
  start direction), writer `0x14350c300` (Water/Coast, both bytes), writer `0x1434fd330` (vtable slot +0x98: takes a placed-object handle
  in `arg2`, looks it up through `0x143176430(...,33)` at `0x1434fd39b`, and copies `0x142266620(f[obj+0xa8])` into `b[+0x28]` and
  `b[+0x29]` at `0x1434fd3d9 88 47 28`, `0x1434fd3dc 88 47 29`; **PROVEN**), and restore `b[+0x28] = b[+0x29]` in slot `0x1434fc110` at
  `0x1434fc278 0F B6 46 29`, `0x1434fc27c 88 46 28`. No fixed default store exists in unprotected code;
  `BuildModeStartVariation` (default −1, no 117 asset sets it) is not used by this direction path. **PROVEN** for stores/reads; base-ctor
  initial value **UNKNOWN**.
- **Build menu / statistics small pictures are shipped textures, not rendered by the exe.** Build menu icon: `IconFilename` (Building reader
  `0x142a78c40`, tag `0x142a7a2b3/0x142a7a2ee`) and `ConstructionMenuIconOverride` (+0x38, `0x142a78ed9..f2b`; Standard `IconFilename`
  readers `0x1427274b0`, `0x14284b810`, `0x142a780c0`). 117 `assets.xml` has 11,551 `IconFilename` entries (building icons under
  `data/ui/fhd/base/icon_content/...png`) and 42 `ConstructionMenuIconOverride` entries; installed archives contain **72** shipped
  building pictures (`icon_content/building/`): **67 under `data/ui/4k/base/icon_content/building/`** (56 active in `ui.rda`, 1 in
  `zz_patchfiles_150.rda`, 10 in `zz_patchfiles_300.rda`; 70 index rows including replaced, 58 rows in `ui.rda` alone) and **5 under
  `data/ui/4k/dlc03/icon_content/building/`** (4 patch200, 1 patch300); all 72 are 349,700 bytes each and `icon_3d_harbour_shipyard_0.dds`
  is present in `ui.rda`. **PROVEN** (data + readers).
  Statistics screen: all `halo::CStatistics*` classes in the name table are UI data classes (e.g. `CStatisticsIconData` 0x1455502f0, ctor
  0x141f4b980; `CStatisticsProductionBuildingData` 0x145550f18, ctor 0x141fb9810; strings `Statistics_Items` 0x145559cd0,
  `ObjectMenuOpenStatistics` 0x1454cb8b8); no camera/model-render path uses them. **PROVEN** by callers/names; a render path is
  **NOT FOUND**.
  `Thumbnail` string: only `ThumbnailImage` 0x14567db80 (HallOfFameItem, 144 assets, shipped png paths; reader 0x14295b4c0),
  `PreviewImage` 0x14567db90, `PreviewConfig`/`PreviewConfigs` 0x14567df30/f40 (28 HallOfFameItem entries pointing at `_preview.cfg`),
  not Building. No standalone `PreviewCamera`, `ThumbnailCamera`, `ThumbnailRenderer`, `PreviewRender`, `IconRender`,
  `BuildingPreview`, `ModelPreview` or `RenderTexture` string is present (`RenderPreview` only as substring of
  `ModelRenderPreviewType`). `ModelRenderPreviewType` 0x145557f30 only in Lua UI hook `0x1421ff9a0`
  (`CyclePreviewItems`/`CombinePreviewItems`); `PreviewModel` tag only in shop/hall-of-fame UI data classes (`CShopPreviewModelData`
  etc., no shipped text file uses it). **NOT FOUND** for any camera that renders a building into the build-menu or statistics picture in
  the unprotected exe; **NOT PRESENT** as an engine-rendered building thumbnail in shipped UI/data. Protected code
  `>= 0x1478ed000` was not read (**UNKNOWN** there).
- **Viewer:** as 117 names no front in any file, and neither `BuildingRotationOffset` (AI-only, empty list),
  `BuildModeStartDirectionOffset` (absent, Water/Coast only) nor the build-mode ghost start (target-object angle or random quarter-turns;
  `BuildModeRandomRotation` 90/180 on 386 assets, `BuildModePlacement` on 11 harbor assets) gives a fixed per-asset front, and the
  menu/statistics pictures are shipped icons with no engine camera, `rust/app/src/front.rs` keeps its own best-of-eight rule
  (colours/edges, `feedback_door` dummies, cart places). That rule is the viewer's, not the game's: **APPROXIMATE** (46 of 52 objects right
  by eye, 2026-12-27). No new 117 data field can replace it.

**Checked by the renderer chat, 2026-12-27** (installed Anno117.exe, `code` of each address)
- **HOLDS: no asset sets a start direction on land.** `BuildModeStartDirectionOffset` stands only in `properties-meta.xml`, `BuildingRotationOffset` only as an empty
  default (`Offset _0`).
- **HOLDS: `0x14350c300` turns only what stands on Water or Coast.** `0x14350c42e F6 01 01` (Water), `0x14350c44c D1 E8` and `0x14350c44e A8 01` (Coast), else
  `0x14350c45f 0F 84 AA 02 00 00` leaves before +0x28 is written (`0x14350c647 88 47 28`). The first two names of the table `0x1456a31f0` point to
  `0x1455682dc` and `0x14544b1dc`. 40 of the 69 assets with `TerrainType2` name Water or Coast, 13 of them together with NormalLand.
- **WRONG: "`0x14e8695a0` is protected, whether it returns true for handle 0 is UNKNOWN".** It can be read whole: it looks up the u16 key alone
  (`0x14e869603 44 3B 48 10`), hands the remembered direction over (`0x14e869632 0F B6 48 14`, `0x14e869638 41 88 0A`) and returns 1, else 0. Key 0 is a key
  like any other. The building's id is no part of the key: by the debug text it is the **area**. So 117 remembers one direction for an area, 1800 one for a building.
- **HOLDS, with one addition:** a direction that is remembered or taken from the area's object (`0x1434fd198`, +0xA8) is still turned at random by
  `BuildModeRandomRotation`, as `esi` keeps its value (`0x1434fd102 41 8B B7 8C 00 00 00`, `0x1434fd1b4`). Only without both it is 90: `0x1434fd1ab BE 5A 00 00 00`,
  `0x1434fd1f0 C1 EF 1E`, a random quarter.
- NOT CHECKED: which object the area's record holds, the start value of +0x28, the harbour flags' data, the statistics classes, the count of shipped pictures.
- **confirmed 2026-12-29, with what comes after a click (PROVEN):** `0x1434fd070` as told above (a remembered direction is turned by
  `BuildModeRandomRotation`, without one it is any quarter). After a building was put down, `0x143501570` (the end of a click) makes the next one ready:
  a new look (`0x143501ae6`), then, only if `BuildModeRandomRotation` R (Building +0x8C) is not 0 (`0x143501af5`), a new direction that goes by the tile
  of the one just built: `h = hash(int(x) + (int(z) << 16) + 0x1617E)` (`0x143501afb` to `0x143501b38`; the hash of the field looks,
  `rust/files/src/field_looks.rs`), `q = h & 3` for R = 90, `(h & 1) * 2` for R = 180, else 0; `direction = direction - q quarters` (`0x142fb3a60` with 2:
  each step goes two eighths back in the table 6,7,0,1,2,3,4,5). That direction is remembered for the area (`0x143501b7b` -> `0x1431508a0`).
  x, z: where it was built. Ours: `rust/app/src/desk/town.rs`, "Build on one ground". Found again by `81 C2 7E 61 01 00`.

### 5.7 Which door groups are doors: `feedback_door` and its numbered/time groups (job 40, 2026-12-27)

- **The actor-door reader asks for the exact whole name `feedback_door` only.** `0x143d52250` uses the 13-letter
  text at `0x145780ed0` (`0x143d52557`), resolves the dummies by hash of all letters then exact compare
  (`0x14f252370..412`; list from `0x14f252330`); with several door dummies it picks `r % count` (`0x143d524a8`,
  `0x143d525ae`). Second exact user `0x143d47d80` (`0x143d488ff`, len 13) -> `0x14339f5d0` (`0x14339f5f0` ->
  `0x14f252330`, picks `arg4 % count` at `0x14339f63f`). All 17 callers of thunk `0x14339cc90` were checked; none
  passes a `feedback_door_*` name. The exact string has only these two users; exe text has no `feedback_door_`,
  `feedback_door_01`, `feedback_door_5000ms`, `5000ms` or `10000ms` (0 hits; `about`: no exe `feedback_door_`); no
  format or prefix-built `feedback_door_*` exists. Whole-name proof and both games: shared doc
  `docs/shared/engine/feedback-actors-timing.md` 5.1a. **PROVEN.**
- **Numbered/time groups are read only through the prefix `feedback_` (`0x14f257b10`, thunk `0x14339d630`).** The
  prefix literal `feedback_` (9 chars, `0x1456e7a78`) is used by exactly two readers:
  (a) overlay/marker drawing `0x143665260` -> `0x143665860` (chain from `0x143663ed0`, `0x142cf9310`), which strips
  `feedback_`, truncates at the first `_` (`0x14543d3c8`) and uses only the type word (`door`), ignoring every suffix;
  this chain only draws labels/lines (`0x14338af90`, `0x143664490`, `0x143287210`, `0x14328db60`), no actor spawn.
  (b) feedback-dummy registry `0x143e150f0` (callers `0x14302c250`, `0x14e2b9100`; removal `0x143705ad0` ->
  `0x143e157c0`), which passes the full group name to classifier `0x1513ebdc0` via thunk `0x143e14620`; it stores the
  classifier output (`-1` default) in record vtable `0x14578bbf8` (expiry slot `0x143e14020`, `+0x30`), appends door
  records to bucket `r1+0x620` via `0x143e4ffb0`/`0x1515027f0` and ship records to `r1+0x660`. In the readable 1800
  twin (`0x140eea260`/`0x140eea5b0`) tokens ending in `ms` are parsed as decimal milliseconds (`_5000ms` -> 5000 ms)
  and non-`ms` tokens (`_01`, `_06`, `_10`, ...) are ignored; 117 classifier `0x1513ebdc0` lies in protected `.code`
  (not read), so ms parsing is **INFERRED** for 117 (consistent with the timed record used by `0x143e14020`).
  **PROVEN** call sites for 117; 1800 semantics proven; 117 ms semantics INFERRED.
- **Shipped files (792 buildings = visible `.cfg` under `/buildings/` with same-stem `.fc`; 7 extra `.fc` lack `.cfg`).**
  568 of 792 have one `feedback_door*` group in `.fc` DummyRoot (572 groups in 572 `.fc` files):
  - **381 plain `feedback_door`** (380 non-empty + 1 empty `egypt_dovecote_01.fc`; 380 = 154 with one door + 226
    with several; 1086 children; max 26 in coliseums).
  - **124 numbered `feedback_door_NN`** (16 two-digit names `01..25`, absent 02/03/05/17/19/20/21/22/24; 285
    children). Earlier "504 of 792 with numbered" = 380 plain + 124 NN; it excludes the 63 time-suffixed buildings.
  - **63 time-suffixed `feedback_door_<n>ms`** (7 names: 1000, 2000, 3000, 4000, 5000, 10000 ms and
    `feedback_door_10000ms_0`; 155 children). `feedback_door_5000ms` is on 18 Roman/Romano-Celtic buildings
    (`coast_salt` + 17 productions/modules/school); `_<n>ms` is a general feedback-group suffix
    (`feedback_talk_10000ms`, `feedback_trade_10000ms`, `feedback_workThink_5000ms`).
  - Every child dummy is `<GroupName>_<k>` with k=0..N-1 contiguous; a child name such as `feedback_door_10` is not
    a top-level group name (keep the two apart). `.fc` holds 578 files game-wide mentioning `feedback_door*` (2133
    `<Name>`; 572 under `/buildings/`, 6 outside); `.ifo` has 19 files/30 flat Dummies (12 Egyptian buildings with
    `feedback_door`, `_1`, `_2`, `_01`, `feedback_door1`; 7 Heron modular kits `feedback_door_1..4`); `.cfg` 0;
    Lua/assets/properties/templates 0.
- **No sequence/actor use (PROVEN from files):** in all 572 `.fc`, 0 occurrences of `feedback_door*` outside `<Name>`,
  0 in `ActorNames`, and 0 of 1548 door dummies referenced by `DummyId`/`StartDummyId`/`TargetDummyId` (vs
  19,623/45,687 other grouped dummies). Other door-named groups `small_door_01`, `large_animated_door`
  (kontor/warehouse) and `door_guards_01` are referenced by `StartDummyGroup`/actor data; near-miss typos
  `feeback_door`, `feeback_door_12`, `feeedback_door_13` exist.
- **Meaning of the numbers:** no data field in `.fc`, `.ifo`, `.cfg`, `assets.xml`, `properties.xml`, `templates.xml`
  or 2544 Lua scripts states it; `MaxPlayTime=5000` is generic (587/792 `.fc`). `0x143665860` truncates the NN/ms
  suffixes away (`PROVEN`); the 1800 classifier parses only `ms` tokens and ignores NN tokens (`PROVEN` 1800, INFERRED
  117); the existence of `feedback_door_10000ms_0` confirms plain name suffixes, not sequence/state ids. The `<n>ms`
  values are milliseconds in the registry path (residences 1000, tavern/kontor 2000/4000, sanctuaries 3000, Roman
  productions 5000, warehouses/logistics 10000 ms); NN numbers look like per-asset/revision variant labels
  (INFERRED). No game code reads NN as a door rule. `.ifo` Info dummy names (`feedback_door_1..4` etc) are not in the
  `.fc` group map queried by `0x14f252330`/`0x14f257b10`; no literal/format user found (**NOT FOUND**).
- **Viewer:** `rust/files/src/people/mod.rs::doors` reads exact `feedback_door` marks from the `.fc` beside the
  `.cfg` (`beside` + `document::marks`, `document::marks` compares group name case-insensitively) for walking people
  and `rust/app/src/front.rs`; it matches the engine's exact-name actor-door rule and ignores numbered/time groups,
  which act only through the prefix readers above. **CLOSE** (viewer uses the same plain doors).

**Checked by the renderer chat, 2026-12-27** (both installed exes, `code` and `short`; all .fc and .ifo files taken out and counted again)
- **HOLDS: who comes out of a door asks for the exact name.** `0x143d52554` with length 13 (`0x143d5255f 48 C7 45 8F 0D 00 00 00`), `0x143d5257b` the list, `div` by its
  length, `0x143d525ae` the place. Anno 1800 has the same text at `0x14519a2e0`, with one user, `0x141875f7e`.
- **HOLDS: the counts.** 799 .fc under `/buildings/`: 381 with a filled `feedback_door`, 125 numbered, 65 with a time, one empty. Among the 792 with a .cfg: 124 and 63.
- **WRONG: "117 classifier `0x1513ebdc0` is protected, not read".** It can be read. After the 9 letters of `feedback_` it compares four:
  `0x1513ebe5a 41 81 3E 64 6F 6F 72` ("door"), then `0x1513ebe6a 41 C6 07 01` marks a door. What follows is handed to `0x1513eca00`, which splits it at `_` and
  reads parts that end in "ms" as a number (`0x1513ecaa8`). So the time is **PROVEN** for 117 too, no longer INFERRED.
- **WRONG: "the numbered and time groups are unused by the engine".** For this registry every group that begins with `feedback_door` and reads on is a door, in both games
  (1800: `0x140eea260`, "door" at `0x145136134`). The number alone changes nothing. What the registry's doors are used for: **UNKNOWN**.
- **Viewer:** `people::doors` asks for the exact name: right for the people who come out. For the question where a building has its doors (`front.rs`) both games
  also count the others: 187 more buildings in 117, 11 more in 1800 (7 with a time, 4 with another ending, not looked at one by one).
- NOT CHECKED: the second user of the exact name, `0x143d47d80`, and the count of what `DummyId` refers to.

## 6. Priority order for the next recovery steps

1. **Bootstrap anchors** (§2): find the true main by following the protection layer's transfer to the CRT (search
   for `__scrt_common_main_seh`/`_initterm`/`GetCommandLineW` users), or reconstruct the app object from the
   settings and manager-constructor anchors if the entry stays opaque.
2. **Manager construction/ownership** (§4): for each core manager, find its constructor (vtable store), global
   instance, creation order and per-frame slot. This is the step that turns the 309 names into a registry like
   Anno 1800's 40 type ids.
3. **Resource pipeline** (§5.2): the request filler and the file→decode→GPU stages behind `CTextureManagerFS`.
4. **World/terrain** (§4): `CTerrainManager` dirty rects and material sets into `CWorldManager`/islands.
5. **Scheduling/simulation** (§3): the per-frame manager slots and `CSessionRandomManager::Init`.
6. **Rendering passes** (§5.1): the pass that consumes the sky/water binding structs, the RTT registration, the
   render-graph descriptors.
7. Persistence/editing and performance after 1-6 have implementations to measure.

## 7. Tables and tools

| artifact | content |
|---|---|
| `research/anno117/engine/tables/ANNO117-RTTI-CLASSES.tsv` | 23,899 RTTI classes, vtable addresses/slots |
| `research/anno117/engine/tables/ANNO117-MANAGERS.tsv` | 309 managers: methods, source paths, strings, users |
| `research/anno117/engine/tables/ANNO117-MANAGER-TYPES.tsv` | 49 manager type ids with the engine's `MT_*` names |
| `research/anno117/engine/tables/ANNO117-MANAGER-FACTORY.tsv` | factory id -> size, constructor, known class, global |
| `research/anno117/engine/tables/ANNO117-SOURCE-PATHS.tsv` | 333 `__FILE__` strings with VAs |
| `research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv` | 117 vs 1800 VA of every quoted literal |
| `tools/re-scan/tables/rtti_census.py --exe tools/Anno117.exe` | rebuilds the RTTI table |
| `tools/re-scan/managers/manager_census117.py` | rebuilds the manager table |
| `tools/annore/pe/pe_xrefs.py --all-sections` | code refs to any VA in this image |
| `tools/binja/scans/scan_engine_array_writes.py`, `scan_engine_slot_reads.py`, `scan_range_stores.py` | MLIL/disassembly scans for engine-field access |
| `tools/binja/scans/cross_108.py` | cross-check `call [reg+0x108]` sites against the engine/host globals |
| `SequenceCore --anno117-managers <Anno117.exe>` | reads the 49 manager-type names from the executable at run time and verifies every pointer/name (49/49) |
| `SequenceCore --anno117-factories <Anno117.exe>` | reads both factory dispatch tables and prints each id's construction block |
| `SequenceCore --anno117-class <Anno117.exe> <vtableVa...>` | resolves vtable -> RTTI class name from the file |

### 7.1 Method constraint: the decompiler folds the engine base away

Binary Ninja's HLIL/MLIL renders engine fields as `*0xNNN` (e.g. the frame function's `[engine+0x90]` appears as
`*0x90`) — the base pointer is folded out of the expression. Consequences, both measured:

- MLIL-based scans for "stores into `[engine+0x90..+0x218]`" or "loads of `[engine+slot]`" under-report: the
  scripts above return 0 even where the disassembly clearly shows `mov rdi,[data_147469840]` followed by
  `[rdi+0xNNN]`. Use **disassembly with register tracking** for these fields, not MLIL struct accesses.
- Register-tracking the 586 `mov reg,[data_147469840]` sites for a field load of the same register within 90 bytes
  yields only **9** genuine engine field loads (`+0x90`, `+0xa0` ×3, `+0xb0` ×2, `+0x118`, `+0x130`, `+0x180`), none
  in the manager slots used by the texture path, and **no** `engine -> [engine] (vtable) -> call [vtable+0x30]`
  chain. So the `CreateManager` caller does not consume the engine through the global in a straight line; it most
  likely receives the engine as an argument or uses a cached pointer field.
- `CSessionRandomManager`'s name strings (`0x1456d2898`, `0x1456d28e0`) are referenced by a single function
  (`sub_142d081b0`, the logging lambda) — its state/algorithm has no further name-based anchor. Measured: that lambda
  is `rdgs::CSessionRandomManager::Init::<lambda_1>::operator ()` and has **zero code references** (it is held in a
  `std::function`), so `Init` cannot be reached by direct xref. The canonical MT19937 constants in their usual
  encodings (`mov ecx/eax, 0x6C078965`, `imul eax,eax,0x6C078965`, `xor eax,0x9908B0DF`) are **not present** in the
  image — and the script-system generator is now identified as **PCG32**, not MT19937:
  `sub_144bac7c0` (`0x144bac7c0..0x144baca5f`) advances the state at **`[owner+0xcb0]`** with
  `state = state * 0x5851F42D4C957F2D + 0x69` and emits the XSH-RR output
  `rotr32((state >> 0x1b) ^ (state >> 0x2d), state >> 0x3b)`. For a double in `[0,1)` it assembles **two
  consecutive 32-bit outputs** into a 64-bit value (`hi << 32 | lo`) and scales by `2^-64` (`ldexp -64`, with the
  sign-correction path); for integer ranges it uses `min + ((output * (max-min+1)) >> 32)`. The attribute object it
  reads has its vector at `+8..+0x10` and the owning generator at `+0x18`; the result record is `{value, +0xc = 3}`
  (type 3). The generator owner is constructed by `sub_144b8d910` (`0x144b8d910..0x144b8e280`): it allocates a
  **0x1a98-byte** object (type tag `0x909`), zeroes the PCG state at `+0xcb0`, sets `+0xcb8 = 1`, and initialises the
  ring at `+0xb00`/`+0xb10`/`+0xb18`. So this 0x1a98-byte owner is a script-runtime context (see below), not yet proven to be `CSessionRandomManager`; its caller
  chain (who creates it per session) is the remaining construction question. Note the owner's first dword is a
  **type tag `0x909`**, not a C++ vtable pointer, and it stores a parent at `+0x98` and an allocator/function pointer
  at `+0x90` — i.e. the PCG state lives inside a **context object**, and the random-attribute object (`arg1` of
  `sub_144bac7c0`) reaches it through its `+0x18` field. The constructor has **no qword data reference** in the
  image (scanned); a byte scan for relative calls found exactly one direct call site: **`0x143acb83a`**
  (`e8` to `0x144b8d910`). The containing function is **`0x143acb670..0x143accafc`** (resolved offline from the
  exception directory / `.pdata`, no BN needed) and it references the **Lua script system**:
  `data/script/core/scriptsystem.lua`, `data/script/core/core.lua`, `data/script`, `__luabridge_main_thread`,
  `registerCoroutine`, `require`, `logInfo`, `logError`, `gen_error_handler`, `error_handler`, `assert`, `uint64`,
  `sleepUILoaded`, `sleepPP`. So the 0x1a98-byte context with the PCG32 state at `+0xcb0` is the **script-runtime
  context**, and PCG32 is the **script-system RNG** (PROVEN). Whether `CSessionRandomManager` uses the same generator
  is **UNKNOWN** — the earlier attribution to the session manager was an inference from the module, now corrected.
  **Dispatch note:** the value producer `sub_144bac7c0` has **no direct callers**; it is referenced exactly once, by
  the function table at **`0x14588b768`** (entries `0x144bac380`, data `0x14571c870`, `0x144bac7c0`, `0x14588b950`,
  `0x144baca70`, `0x145887078`, `0x144bab4b0`), and that table base itself has **no direct references** either — so
  the random-distribution object is reached through computed/relative dispatch (table/RTTI-based), not a plain
  vtable. That is why no static caller path to the RNG exists.
- **The render-pass executor reads one manager-window field (measured).** Scanning the full merged range of
  `sub_1422bf9b0` (`0x1422bf9b0..0x1422c86f8`, 36 KB) for loads with displacement in `0x90..0x218` yields exactly one
  hit: **`[reg+0x180]`** at `0x1422c80c4`. If the base register is the engine object, that is manager slot `0x1e`;
  the base identity is not proven from the bytes alone, so the slot attribution is a candidate. No other
  manager-window read exists in the executor.
- **`.pdata` fragment caveat (measured).** An exception-directory entry does not always cover the whole function:
  `sub_1422bf6b0` has a `.pdata` range of only 9 bytes (`0x1422bf6b0..0x1422bf6b9`) while its body runs to
  `0x1422bf9a7` (BN), i.e. the entry describes one unwind fragment of a larger function. Byte scans that use a single
  `.pdata` entry as the function range can therefore miss most of a function (the "no hits" scan of
  `sub_1422bf9b0`'s first 36 KB fragment is not conclusive for the whole executor). For precise scanning, merge
  adjacent/chained ranges or use BN's function boundaries when available.
- **Serializer descriptors live in the raw-less .text tail (measured).** The material/random serializer descriptor
  addresses `0x1472e0d28` and `0x1474796f0` fall into `.text` beyond its raw data (`.text` virtual size `0x957000`
  vs raw size `0x730400`), i.e. the runtime-expanded, zero-filled tail of the section. They are therefore
  **initialized at run time**, and their field-name tables cannot be read from the file; the schema of the
  serialized random state (~0x180 bytes) is not recoverable by static data reads. Any static scan that assumes
  file bytes for these addresses will read zeros.
- **Decompiler-failure caveat (measured):** `sub_142d081b0` and `sub_14307c440` (`CAreaRandomManager` methods,
  source `GameSession\Manager\Area\AreaRandomManager.cpp`, strings `0x1456f6600`/`0x1456f6658`, users
  `0x14307c6ee`/`0x14307c99f`) both render as degenerate HLIL (`*arg1; return 0;`) although their **disassembly is
  valid** (normal prologues, real bodies). HLIL/MLIL generation fails on these functions, so they must be read from
  disassembly. `CAreaRandomManager` is a second RNG manager and the most promising lead for the generator shared with
  `CSessionRandomManager`.
- **Area-random state is a ~0x180-byte blob (PROVEN from disassembly):** walking `sub_14307c440` instruction by
  instruction (`tools/annore/binja/walk.py`) shows it is a **state serializer**, not the generator: it writes fields
  into a buffer (`word [rsp+0x70]`, dword `[rsp+0x70]`, …), compares the running offset against **0x180**, and calls
  the engine serializer helpers `0x14045ed50`, `0x140473020` and `0x140570770` with descriptor lengths 1/1/4/5. So the
  manager's serialized state is about 0x180 bytes; the generator itself is a separate function (UNKNOWN).
- **The arithmetic-heavy functions in that module are hashers, not a PRNG (measured):** an opcode scan of
  `0x143070000..0x143080000` ranked `sub_14307bb50` first; walking it shows the classic **FNV-1a** constants
  (`0xcbf29ce484222325` / `0x100000001b3`) and repeated `xor`/`imul` mixing — the same string hasher used by the
  texture cache, not a random generator. The other top candidates are serializers/`xor`-zeroing prologues. So the RNG
  implementation is not in this module's arithmetic profile (UNKNOWN).
- `CTerrainManager`'s constructor `sub_1425f77e0` publishes **no global** in its first 0x320 bytes (scan for
  `mov [rip+…], reg` targeting `0x147000000..0x157300000` returns nothing), so the terrain manager is not reachable
  through a published pointer; its ownership goes through the still-unfound engine array or an owner object.
- An MLIL scan of `0x142200000..0x142400000` (`tools/binja/scans/scan_call30.py`) found **535** functions with constant
  stores in `[+0x90,+0x218)` but only **two** that also call `[vtable+0x30]`: `sub_14223f200` and `sub_142240040`;
  the latter is a state/handler dispatcher calling `[rbx+0x30]`/`[rbx+0x40]` on a context object, not the manager
  factory loop. A manager fill by `[engine + id*8 + 0x90]` is a **computed-index store** and is invisible to the
  constant-offset matcher, so this scan cannot settle the `CreateManager` caller (UNKNOWN).
- Two further disassembly scans (2026-12-05) also came back negative: (a) `lea r,[base+0x90..+0x217]` occurs 71,687
  times but only **one** is followed by a scaled-index store with the same base (`0x143c16fc4` -> store
  `0x143c1702d`, `+0x178`), unrelated to the engine; (b) `call [vtable+0x30]` preceded by a manager-type immediate
  (`mov dl/edx, id <= 0x30`) gives 195 candidates, all generic slot-6 calls, none in the engine module.
- The engine teardown `sub_1422b6330` (`0x1422b6330..0x1422b6bda`, called from the engine destructor) clears
  `+0x2b8`, `+0x308`, `+0x310`, the ids at `+0x2a0..+0x2ac` and the vectors at `+0x240`/`+0x258`, but does **not**
  touch `[+0x90,+0x218)` — the manager array's release path is also UNKNOWN.
- **Superseded by the installed exe (2026-12-26).** The older-build negative scans above (no static writer of
  `engine+0x90`, `CreateManager` caller UNKNOWN, `sub_1425fa180` only a candidate) were for `sub_1422b80f0` and the
  old addresses. In the installed `Anno117.exe` the fill is proven in **`0x1422b6310`**: loop
  `0x1422b6650..0x1422b666d`, `call [engine vtable+0x30]`, store at `0x1422b665c` (`[rsi+rdi+0x90h]`). The concrete
  `CreateManager` is `0x14235a470` (engine vtable `0x1455726c0`, slot `+0x30`), and the frame function is
  `0x1422b9220`. See §5.4 and `managers/ANNO117-MANAGER-MAP.md` §4.7/§4.7a/§4.10 for the installed map; the old
  `sub_1425fa180` candidate is not in the installed terrain vtable (installed terrain target: `0x1425fb2d0`).

Per-subsystem notes: `rendering/ANNO117-OCEAN.md`, `rendering/ANNO117-SKY-CUBE.md`, `rendering/ANNO117-CLOTH.md`,
`resources/ANNO117-TEXTURE-RESOLVER.md`, `resources/ANNO117-MODEL-RESOLVER.md`,
`resources/ANNO117-FILE-TYPE-ENGINE-MAP.md`, `runtime/ANNO117-ENGINE-SETTINGS.md`,
`managers/ANNO117-MANAGER-MAP.md`.

## 8. CDaytimeManager: the clock of the day, its advance, and the light over 24 h (job 89, installed exe, 2026-12-27)

All addresses are the installed `Anno117.exe`. Nothing at `>= 0x1478ed000` was inspected; such targets are marked
protected/UNKNOWN. Related detail already in `rendering/ANNO117-06-ATMOSPHERE.md` §7, §10.4 and §10.6, in
`docs/shared/fixes/sound.md` (117 sender), and in `docs/shared/engine/shaders-117-1800.md` ("Colour grading tables").

### 8.1 Class, object, global, lifetime

- **Object** is `0x80` bytes. In the gameplay component factory switch **`0x142eae6c0`** case **59** (`0x3B`) does
  `mov ecx,80h` (`0x142eb122a B9 80 00 00 00`), `call 0x144f1cbf0` (operator new, `0x142eb122f E8 BC B9 06 02`), then
  `call 0x14348abf0` (`0x142eb123c E8 AF 99 5D 00`); `0x14348abf0` is a thunk to the constructor **`0x14f5ec620`**.
  `0x142eae6c0` is called from `0x140464e40` (with id 72) and is also reached through table `0x1456f43a0`.
- **Vtables:** object `+0x00` = **`0x14573a0e8`**, object `+0x08` = `0x14573a0d8` (stored at `0x14f5ec744` and
  `0x14f5ec74e` after two base-class vtable steps `0x145445588/0x145736c28` -> `0x145736ab0/0x145736aa0`).
  Vtable bytes confirm the slots below (`0x14573a0e8: c0 ad 48 43 01 00 00 00 70 ae 48 43 01 00 00 00 ...`;
  `0x14573a140: 80 b7 48 43 01 00 00 00 80 b8 48 43 01 00 00 00`; `0x14573a1c0: f0 bc 48 43 01 00 00 00`).
- **Global:** constructor writes `qword [0x14746ECB8] = obj + 8` (`0x14f5ec6bd 4C 89 35 F4 25 E8 F7`, `r14 = rbx+8`).
  Every caller uses `qword [0x14746ECB8] - 8` as the manager base; the destructor clears it (`0x14f5ece4d`). It is in
  the runtime-zeroed tail of `.text` (no file bytes).
- **Class name:** weak-reference error strings and the Lua binding name the type **`CDaytimeManager`** (`0x14573ce78`);
  the object's own `+0x10` std::string is **`DaytimeManager`** (the constructor decrypts 14 bytes with rolling key
  `0x2e0953e5`, rotate-left-1 per byte, at `0x14f5ec63b..0x14f5ec6a0`, stores with `0x1403906a0`).
- **Vtable slots (vtable `0x14573a0e8`):** slot 0 `+0x00` destructor `0x14348adc0 -> 0x14f5ece20` (clears global,
  frees 0x80 at `0x14f5ece72`); slot 1 `+0x08` `0x14348ae70 -> 0x14f5f17e0` (re-read asset and recompute period);
  slot 11 `+0x58` `0x14348b780 -> 0x14f5f18a0` (**Auto_Advance tick**); slot 12 `+0x60` `0x14348b880` (**frame
  update**: transition step, Real_Sync and world-map path); slot 22 `+0xb0` `0x14348bab0 -> 0x14f5f9a60` (touches a
  list/struct argument, purpose not decoded); slot 27 `+0xd8` `0x14348bcf0 -> 0x14348c1e0 -> 0x14f600290` (**asset
  init**); slot 39 `+0x138` `0x14348aea0` (debug text, "Current Daytime:", "Current Daytime Setting:",
  "DaylightPercentage:", "DaytimePeriod:", "PeriodProgress:" at `0x14573ce88..0x14573cef0`). All other slots are the
  bare-`ret` stub `0x140394bf0`.
- **Not an MT_* render manager.** The engine's 49-pointer array `engine+0x90` (`ANNO117-ENGINE-MAP.md` §5.4) and the
  lifecycle loop `0x1422b9940` (calls slots `+0x50/+0x58/+0x60/+0x68`) do **not** contain it. Which gameplay loop calls
  its `+0x58` and `+0x60` was not found (UNKNOWN §8.8).

### 8.2 Runtime state and constructor defaults (`0x14f5ec620`)

| off | type | meaning | default in ctor (bytes/address) |
|---|---|---|---|
| `+0x00` | ptr | vtable `0x14573a0e8` | `0x14f5ec744` |
| `+0x08` | ptr | weak-ref / second vtable `0x14573a0d8`; global points here | `0x14f5ec74e` |
| `+0x10` | std::string | `"DaytimeManager"` | name |
| `+0x30` | byte | 1 (role UNKNOWN) | `0x14f5ec701 C6 43 30 01` |
| `+0x38` | qword | 0; UI toggle at `0x140b0bd40` flips word `+0x38` 0/1 then calls `0x14348bfd0` (role partly UNKNOWN) | `0x14f5ec705` |
| `+0x40` | word | **daytime setting**: 0 Manual, 1 Auto_Advance, 2 Real_Sync (`0xFFFF` none not stored) | 1 if the chain via `[0x14746ec58]`/`[0x14746ede0]` resolves and its byte +0x10 is non-zero, else 0 (`0x14f5ec782..0x14f5ec7d2`); skipped (left unwritten) if `[0x14746ec58]==0` |
| `+0x42` | word | **period**: 0 Sunrise, 1 Day, 2 Sunset, 3 Night (`0x1456a47f8` -> `Sunrise/Day/Sunset/Night` at `0x1456a4b28/0x1456a4b30/0x1456a4a58/0x1456a4a60`) | `0xFFFF` (`0x14f5ec751 66 44 89 7B 42`) |
| `+0x44` | float | **game hour** `[0,24)` | 0.0 (`0x14f5ec756 89 7B 44`) |
| `+0x48` | float | **hours per tick** in Auto_Advance | 0.1f (`0x14f5ec759 48 C7 43 48 CD CC CC 3D`; low dword 0.1f, high dword 0 at `+0x4c`) |
| `+0x4c` | float | **daylight percentage** `[0,1]` | 0 until first `0x14348c290` |
| `+0x50` | float | **period progress** `[0,1]` | -1.0f (`0x14f5ec761 C7 43 50 00 00 80 BF`) |
| `+0x54..+0x68` | 6 floats | game->renderer map: GametimeSunriseStart (+54), GametimeSunriseEnd (+58), GametimeSunsetStart (+5c), GametimeSunsetEnd (+60), RendertimeSunriseStart (+64), RenderertimeSunsetStart (+68) | 0 (`vmovups` at `0x14f5ec76c`, qword 0 at `0x14f5ec773`) |
| `+0x6c` | byte | **transition active** | 0 (`0x14f5ec777 88 43 6C`) |
| `+0x70` | dword | transition step index (0-based) | 0 (`qword [rbx+70h]=0` at `0x14f5ec77a`) |
| `+0x74` | dword | transition step count N | 0 |
| `+0x78` | float | current transition hour | 0 (`qword [rbx+78h]=0` at `0x14f5ec77e`) |
| `+0x7c` | float | transition step size (delta/N) | 0 |

### 8.3 Asset 142671 `DayNightFeature` and the two init entries

Shipped 117 `data/base/config/export/assets.xml`, asset 142671 `DayNightFeature` (lines 233186-233227):
`DefaultStartTime 18` (233192), `FixTimes` Dawn 6 / Day 12 / Dusk 18, Night with Icon+InfoTip and **no `<Time>`**
(233193..), `DayCycleDuration 1440000` (233214), `NightTimespans` BeginSunset 19.8 / EndSunset 22.8 (233215),
`GameDaytimeToRendererDaytimeMapInfo` = 6, 8, 18, 21, 6, 15 (from §7), `TimeInterpolationFactor 4` (233227).
`properties.xml` DefaultValues/DayNightFeature/NightTimespans (line 4523) supplies BeginSunrise 2.4 and EndSunrise 7.2
(the asset omits both) -> runtime spans `s0..s3 = 2.4, 7.2, 19.8, 22.8`.

- **`0x14f600290(manager)`** (called directly by vtable slot 27, and by slot 1 through `0x14f5f17e0`):
  asset manager `[0x14746F648]` vtable +0x18 lookup `0x22D4F` -> runtime record via `0x1429fffd0` (`jmp 0x14c593670`).
  - `+0x48` = `24.0 / float(qword[record+0x48] / 100)` (`0x14f6002c4..0x14f6002f9`; bytes
    `0x14f6002cc 48 B8 0B D7 A3 70 3D 0A D7 A3` signed-magic division by 100, `0x14f6002f5 C5 FA 5E C1`,
    `0x14f6002f9 C5 FA 11 43 48`). With 1,440,000 this is 24/14,400 = **0.0016666668 h/tick**; at 10 ticks/s a day is
    1,440 s = 24 min = `DayCycleDuration` ms.
  - copies six map floats `record+0x70..0x84` -> `+0x54..+0x68` (`0x14f6002fe..0x14f60032b`);
  - sets `+0x44` = `record+0x10` DefaultStartTime 18 (`0x14f60032e 41 8B 40 10`, `0x14f600332 89 43 44`).
  If the asset or record is null it returns without touching the manager.
- **Slot 1 `0x14f5f17e0`** calls `0x14348c1e0` (= `0x14f600290`), then tail-jumps to `0x14348c290` with `+0x44`
  (`0x14f5f17e9`, `0x14f5f17ee..0x14f5f1804`): resets the hour to DefaultStartTime 18 and recomputes period/progress/
  daylight. (Session-start/reset hook; its caller was not traced.)

### 8.4 Hour -> renderer day, period, progress, daylight

- **Map `0x14f5fcc60(manager, game_hour)`** (through 6-byte jump `0x14348c0c0` **[Job 184, WRONG, 2026-12-29: 5-byte jmp `E9 9B 0B 17 0C` at `0x14348c0c0`; see "Job 184".]**, called at `0x14348bfb3` / `0x14348cb1e`
  / `0x14348cb32`): returns a **normalised renderer day in [0,1)**, 0.5 = noon. Piecewise linear through
  `(0,0) - (a,rs) - (b, rs+b-a) - (c,ss) - (d, ss+d-c) - (24,24)` with a=6,b=8,c=18,d=21,rs=6,ss=15 from the six
  floats `+0x54..+0x68`, then wrap mod 24 and divide by 24 (exact branches in `06-ATMOSPHERE.md` §7).
  Checks: hour 12 -> renderer 10.8 h = 0.45; hour 13 -> 11.5/24 = 0.4791667; **hour 18 (DefaultStartTime) ->
  15/24 = 0.625**; hour 0 -> 0; hour 21 -> 18/24 = 0.75. **[Job 184, confirmed 2026-12-29: map checks 0,6,8,12,13,18,0,21 confirmed plus hour 23 -> 22/24=0.9166667; see "Job 184".]**
- **Period/progress/daylight `0x14348c290(hour, &period, &progress, &daylight)`**: **[Job 184, confirmed 2026-12-29: no manager arg; xmm0=H, rdx=&period, r8=&progress, r9=&daylight; asset 142671 looked up inside; table/hours 12/18/21 confirmed, hour-23 progress corrected below; see "Job 184".]** asset missing sets period=1,
  progress=0.5, daylight=1.0 (`0x14348c2bf 66 89 2A`, `0x14348c2cd ... 3F000000`, `0x14348c2d8 ... 3F800000`).
  With the record it wraps `H, s0..s3` into [0,24), adds 24 where below `s0`, then:

  | H range | period | progress | daylight |
  |---|---|---|---|
  | `H < s1` | 0 Sunrise | `(H-s0)/(s1-s0)` | progress |
  | `s1 <= H < s2` | 1 Day | `(H-s1)/(s2-s1)` | 1 |
  | `s2 <= H < s3` | 2 Sunset | `(H-s2)/(s3-s2)` | `1-progress` |
  | `s3 <= H <= s0+24` | 3 Night | `(H-s3)/(s0+24-s3)` | 0 |

  progress clamped 0..1. Shipped values: hour 12 -> period 1, progress (12-7.2)/(19.8-7.2)=0.3809524, daylight 1;
  hour 18 -> period 1, progress 10.8/12.6=0.8571429, daylight 1; hour 21 -> period 2, progress 0.4, daylight 0.6;
  hour 23 -> period 3, progress 0.1428571, daylight 0. **[Job 184, WRONG, 2026-12-29: progress = (23-22.8)/(24+2.4-22.8) = 0.2/3.6 = 0.0555556; `0.1428571` would need H=23.3143; see "Job 184".]** (Formula proofs and branch addresses: `06-ATMOSPHERE.md` §7;
  code bytes at `0x14348c30d..0x14348c52f`.)

### 8.5 Advance, transitions and the setter `0x14348bd00`

**Setter** `0x14348bd00(mgr, xmm1=hour, r8d=queue_index, r9b=use_transition, stack=flag5)`:
1. If `r8d == 0xFFFF` return (`0x14348bd00 41 81 F8 FF FF 00 00`, `0x14348bd07 0F 84 7F 02 00 00`). `queue_index`
   comes from `0x14348c8b0` (current render queue; 0xFFFF when no context).
2. Wrap hour to `[0,24)` (fmodf `0x1451e0328` + add 24 if negative, `0x14348bd2a..0x14348bd65`), store `+0x44`
   (`0x14348bd7b C5 FA 11 47 44`), call `0x14348c290` (`0x14348bd80`) -> updates `+0x42/+0x50/+0x4c`.
3. **`use_transition == 0`** (`0x14348bd8c je 0x14348bf8d`): clear transition (`qword +0x70=0`, `qword +0x78=0`,
   byte `+0x6c=0` at `0x14348bf91..0x14348bf9b`), then if `[0x14746F878]` (render interface) is non-null map `+0x44` with
   `0x14f5fcc60` and call **`0x1422d15d0(iface, queue, queue, renderer_day)`** (`0x14348bfc1`, 5-byte jump
   `0x1422d15d0 E9 3B 54 F8 07` to **protected `0x14a256a10`**): immediate renderer-day set, UNKNOWN inside.
4. **`use_transition != 0`** (`0x14348bd92..`):
   - origin `origin = (byte[+0x6c] ? float[+0x78] : old float[+0x44])` (`0x14348bda0..0x14348bda7`);
   - signed shortest delta `delta = new_hour - origin` wrapped into `(-12, 12]` using sign-bit helper
     `0x144f57860` (`(bits>>16)&0x8000`): if `|d| > 12`, or `|d| == 12 && d < 0`, `d = -sign(d)*(24-|d|)`
     (`0x14348bdb4..0x14348be1d`, constants 12 at `0x14632431c`, 24 at `0x146324398`, ±1 at `0x146323cb0/0x14632489c`);
   - if **both** origin and new hour have daylight > 0.2 (`0x14348be59..0x14348be7c`, constant `0x1463239a4`), the
     transition must not wrap through night: if new > origin and `delta < 0`, `delta += 24`; if origin > new and
     `delta > 0`, `delta = -(24 - delta)` (`0x14348be7e..0x14348becf`);
   - `byte[+0x6c] = 1`, `dword[+0x70] = 0` (`0x14348bedf C6 47 6C 01`, `0x14348bee3 89 77 70`); lookup asset 142671
     record (`0x14348bed3..0x14348bf02`, null -> return);
   - `N = max(1, trunc(|delta| * TimeInterpolationFactor))` (`0x14348bf04 C5 C2 59 80 88 00 00 00`,
     `0x14348bf0c C5 FA 2C C0`, `0x14348bf1b 0F 4C C1`; factor at record `+0x88` = 4 shipped), `step = delta / N`
     (`0x14348bf22 C5 CA 5E D0`), store `+0x7c=step` (`0x14348bf2b`), `+0x74=N` (`0x14348bf30`);
   - first hour `wrap24(origin + step)` stored `+0x78` (`0x14348bf33..0x14348bf53`), then
     **`0x14348c9e0(mgr, origin, first_hour, queue, flag5)`** (`0x14348bf58`).
   Worked check: 12 -> 18 h, both daylit: shortest delta +6 h, `N = trunc(6*4) = 24`, step 0.25 h; renderer day goes
   0.45 (hour 12) to 0.625 (hour 18) in 24 per-frame steps via command 70.
5. **`0x14348c9e0(mgr, xmm2=from_hour, xmm3=to_hour, queue, flag5)`** maps both hours with `0x14f5fcc60`
   (`0x14348cb1e`, `0x14348cb32`), chooses a time base (`[current_view+0x618]` or `[0x1472e6600]+0x98` plus 0x64,
   `0x14348ca22..0x14348cb17`, flag5 chooses the path), and posts **render command 70**:
   `0x1422d1700(iface, queue, ignored, target, from_day, target+0x64, to_day)` (`0x14348cb50`). Then increments
   `dword[+0x70]` (`0x14348cb55 41 FF 46 70`); if `+0x70 > +0x74` it clears `qword +0x70`, `qword +0x78` and byte
   `+0x6c` (`0x14348cb63..0x14348cb6b`). `flag5=1` is only passed from the Lua setter `0x14348c550` (with transition
   off, so unused there) and Lua preset `0x14348c820(...,1)`.

**Command 70** (`0x1422d1700`): `mov edx,46h; call [rax+30h]` (`0x1422d175a BA 46 00 00 00`, `0x1422d1762 FF 50 30`);
writes `-1` dword, qword target, dword from_day, qword target+0x64, dword to_day; when no queue exists it calls the
handler directly `0x1422dfae0(iface, -1, target, from_day, target+0x64, to_day)` (`0x1422d1878 E8 63 E2 00 00`). The
stream replay `0x1422c0ae0` case 70 (`0x1422c23b0..0x1422c2473`) calls the same `0x1422dfae0`. Handler:
- only when the selected view is the current `V = [[0x14746F610]+0x3DC8]` (`0x1422dfb34..0x1422dfb47`);
- the two 64-bit time tokens posted as arg4/arg6 (from the view time base `[current+0x618]` or
  `[0x1472e6600]+0x98`, 100 units apart): `start = token1_low32 - dword[V+0x38]`,
  `end = token2_low32 - dword[V+0x38]` (`0x1422dfb4d 45 2B 48 38`, `0x1422dfb55 41 2B 50 38`),
  `now = dword[V+0x2C]` (`0x1422dfb59 45 8B 40 2C`);
  if `now < start` or `now > end`, return; else `v2 = clamp((now-start)/(end-start),0,1)`
  (`0x1422dfb73..0x1422dfbb5`);
- `to = clamp(to_day)`, `from = clamp(from_day)`; interpolate on the 24 h circle: if `to-from >= 0.5` wrap backwards
  through 0, if `from-to >= 0.5` wrap forwards through 0, else linear (`0x1422dfbb9..0x1422dfc53`); store
  **`float [V+0x3C80] = max(value, 0)`** (`0x1422dfc5b C5 FA 11 81 80 3C 00 00`) — the renderer time of day t,
  0..1, 0.5 = noon.

**Mode 0 Manual:** no handler reads `+0x40` for 0; hour changes only by scripts/UI (below).
**Mode 1 Auto_Advance** — vtable slot 11 `0x14348b780 -> 0x14f5f18a0`:
`if word[+0x40] != 1 return` (`0x14f5f18db 66 83 79 40 01`); TLS reentrancy byte `[gs:58]+0x190` saved/cleared/restored;
checks session interface `[0x1472E6618]-8` + `+0x270` vtable slot 1 called with arg 1: if it returns **`0x910F`**
(`0x14f5f190b FF 50 08`, `0x14f5f190e 3D 0F 91 00 00`) skip; if that pointer is null skip; if transition active
(`byte[+0x6c] != 0`) skip; else `hour = wrap24(hour + rate)` (`0x14f5f1935 C5 FA 10 47 48`,
`0x14f5f193a C5 FA 58 47 44`, `0x14f5f193f`), call setter with transition=1, flag5=0
(`0x14f5f1964 E8 97 A3 E9 F3`), then call `0x14348c290` again (`0x14f5f197a`). With shipped rate 0.0016667 h and
factor 4, `trunc(0.0016667*4)=0 -> N=1`: each tick queues one step and needs the next frame-update to close the
transition (clear `+0x6c`). **Tick period is not proven**: the formula's `/100` and `DayCycleDuration` ms imply a **WRONG, 2026-12-28: the period is proven.** `0x142fb59c3` (`49 83 86 98 00 00 00 64`) adds 100 to the game clock at +0x98 on each tick, and `0x14f6002c4` to `0x14f6002f9` stores 24 / (DayCycleDuration / 100) into +0x48: a step of the day is 100 thousandths of a second, a day of 1,440,000 lasts 24 minutes. Job 93 in `rendering/ANNO117-06-ATMOSPHERE.md`, "The step of the day"; read again by checks and by window, confirmed 2026-12-28.
100 ms tick for a 24 min day (INFERRED; the caller loop of slot `+0x58` was not found).
confirmed 2026-12-28 by `window`, read again in today's exe: 0x14f5f18e0 to 0x14f5f1964 (mode 1, hour + f[+0x48] around 24, a glide of one step), 0x14f6002f9 (the rate), and that
0x14348b880 closes that glide (0x14348cb6b). *Used in* `rust/app/src/clock.rs` (`Running`): "The day goes on by itself" in the Light menu.
**Mode 2 Real_Sync** — vtable slot 12 `0x14348b880` (per-frame update):
- TLS byte guard `0x14348b8a5..0x14348b8ba`;
- session state check `[0x1472E6618]-8 +0x270` slot 1 -> if **`0x910F`** (`0x14348b8e7 3D 0F 91 00 00`,
  `0x14348b8ec 75 5B`): lookup asset 500475 `WorldMapConfig` (`0x14348b8f8`), runtime record `0x142a12310 ->
  0x14c6cca50` (`0x14348b90c`), read `float [record+0xB4]` (`0x14348b921 C5 FA 10 B0 B4 00 00 00`), get queue
  index (`0x14348b931`), call **`0x1422d15d0(iface, queue, queue, float)`** (`0x14348b93f`; protected target
  `0x14a256a10`) -> forces renderer day to the WorldMapConfig value and returns (skips transition/Real_Sync).
  (0x910F is a session/game state enum also compared by many world-map handlers, e.g. `0x142d3fd20`; its exact enum
  name is UNKNOWN. WorldMapConfig `+0xB4`'s tag is UNKNOWN.)
- transition step: if `byte[+0x6c] != 0`: `prev = float[+0x78]`; if `dword[+0x70] < dword[+0x74]` then
  `next = wrap24(prev + float[+0x7c])`, store `+0x78` (`0x14348b956..0x14348b96d`); call
  `0x14348c9e0(mgr, prev, next, queue, 0)` (`0x14348b993`). Each frame advances one step; after `N` steps `+0x70 >
  +0x74` closes the transition.
- Real_Sync: if `word[+0x40] != 2` return (`0x14348b99f 66 83 7E 40 02`); if session ptr or its `+0x270` is null or a
  transition is active, return; read OS clock `0x144f25d48()` (`0x14348b9cb`), integer-divide by 10,000,000
  (`0x14348b9f1..`; bytes at `0x14348b9d3` load magic `0xD6BF94D5E57A42BD`, `sar 0x17`) -> convert via
  `0x144f4d0a8` (`0x14348b9fb`), which jumps to protected `0x155c8a530` (>=0x1478ed000), -> 16-byte local time
  struct `t7`: `hour = wrap24(float(dword1)/60 +
  float(dword2))` (`0x14348ba23..0x14348ba51`, minute /60 + hour; **seconds are not used**), call setter with
  transition=1, flag5=0 (`0x14348ba68`), then `0x14348c290` (`0x14348ba7e`). So Real_Sync updates the hour to the
  current wall-clock hour (minute resolution) each frame when no transition is running.

**Other entry points** (all call the same setter):
- **Script/Lua binding table** `0x144229ef0` (strings "CurrentDaytimeAdvanceSetting", "DaytimePreset"): weak-ref
  accessors `0x14422ac50` sets `+0x40=0` Manual; `0x14422ad80` sets `+0x40=1` Auto_Advance; `0x14422aeb0` clamps
  arg2<=2, stores `+0x40`, then calls `0x14348bfd0`; `0x14422a990` selects a `FixTimes` preset (index arg2) via
  `0x14348c820`; `0x14422b020 -> 0x14348c610` sets hour directly (wrap, map old/new, one `0x1422d1700` command 70,
  store `+0x44`; it does not call `0x14348c290`); `0x14429f330` reads hour `+0x44`; `0x14429f4c0` formats
  `"%02d:%02d"` from `+0x44`; `0x14429f740` reads setting `+0x40`; `0x1442afa50 -> 0x14348c550` wraps hour and calls
  the setter with transition=0, flag5=1.
- **Setting-change mirror `0x14348bfd0`**: writes `byte[r+0x10] = (word[mgr+0x40] != 0)` where
  `r = 0x14c85c380(q[q[q[0x14746ede0]+0x70]+0x10]+0x278)` when `[0x14746ec58]`/`[0x14746ede0]` resolve
  (`0x14348bfde..0x14348c025`); target object/tag UNKNOWN (likely related to account setting `DayNightCycleEnabled`;
  INFERRED).
- **Preset `0x14348c820(mgr, index, arg3)`**: runtime record `FixTimes` array at `+0x14`, stride 12 bytes
  (`0x14348c85e lea rdx,[rdi+rdi*2]`, `0x14348c868 C5 FA 10 74 90 14`: `float [record + index*12 + 0x14]`), then
  setter with transition=1 and flag5=arg3. Shipped order Dawn 6, Day 12, Dusk 18, Night (no Time -> reader default;
  INFERRED 0, viewer uses 0.0).
- **Hotkeys `0x140f50c60`**: key hashes choose preset index 0/1/2/3 (Dawn/Day/Dusk/Night) via `0x14348c820`, or toggle
  cycle sets `+0x40=1` and mirrors via `0x14348bfd0`; **dial `0x140f50da0` / `0x140f5cd60`** converts angle to hour
  `hour = (360 - deg) * 0.06666667 = (360-deg)/15` and calls `0x14348c040` (setter with transition=1);
  **relative change `0x140b0ade0`** calls setter(hour+arg, transition=1); **clock text `0x140b0bda0`** parses
  `"%02d:%02d"` and calls `0x14348c040`, or formats `int(hour+1e-6)` and minute fraction.
- **One-shot re-apply** at `0x14046e49d` (inside `0x14046e1d0`): when byte `[0x1472e6618]+0x388` changes 1->0 and a
  thread context matches, calls `0x14348bd00(mgr, current hour, queue=1, transition=0, flag5=0)` -> immediate
  renderer-day restore. Flag meaning UNKNOWN.

### 8.6 What the clock drives over a full day and night

**Chain (all installed-exe proven):** game hour -> `0x14f5fcc60` renderer day -> command 70 / `0x1422dfae0` writes
`V+0x3C80` -> per-frame `0x1425d6c00` -> `0x142474a60(V)` computes day/night classification and directions and
triggers sky rebuild -> cbPerFrame writer `0x142564bd0` -> shaders (details of `0x1425d6c00`/cbPerFrame are in
`06-ATMOSPHERE.md` §10.6).

- **Day/night classification `0x142475780(V)`** (called at `0x142474aa1` from `0x142474a60`): reads
  `t = V+0x3C80`, `Min=V+0x27C` (record +0x1E4), `Max=V+0x280` (record +0x1E8). `Min>=0` = always day, `Max<=0` =
  always night; else sunrise fraction `t4` from `asin(Min)/asin(Max)` and `0.1`-wide ramps write day flag
  `V+0x3C84`, DayProgress `V+0x3C88`, NightProgress `V+0x3C8C`, and day ratio/night ratio/day value/night value at
  `V+0x3C90/0x3C98/0x3C94/0x3C9C`. (With the three province docs Min -0.2, Max 0.644444/0.655556: sunrise t≈0.1567,
  sunset t≈0.8433.) Copies into `cTimeOfDay`/`cDayNight` of `cbPerFrame` at `0x14256538f`/`0x14256539c`.
- **Sun/moon/light directions `0x142474de0(V)`** (called `0x142474aa9`): if `byte[V+0x260]` StaticLightDir != 0, copies
  the document's `SunDirection V+0x264` / `MoonDirection V+0x270` and does not move them with t
  (`0x142474ea5..0x142474ee7`); otherwise computes sun height from `asin(Min)..asin(Max)` with the `t` lift, sun
  azimuth `2πt`, moon height `asin(-0.8)..asin(0.6)`, azimuth `π-2πt`, turns by `CamYRotOffset2+3π/4` (or camera-bound
  light), stores `V+0x3CAC` sun, `V+0x3CB8` moon, `V+0x3CC4` light (§9). So dusk/dawn/night sun and moon motion is
  dynamic only for the 38 documents with StaticLightDir 0; the 62 with 1 use fixed baked directions.
- **Sky and its derived lighting are rebuilt when dirty; t controls the step:** the MT_SKY effect-bind callback
  `0x1425f0c90` starts state 1/2 when dirty byte `V+0x3D08` (PhysicalAtmosphere block changed, compared by
  `0x142475b50(V+0x1bc)` in `0x142474a60`) or `V+0x3CDD` (`MoonLight`/`MoonSkyStrength` at `V+0x1ac..0x1b8` changed)
  is set (`0x1425f0f31..0x1425f0fb8`). It compares `V+0x3C80` with the cached copy at `[sky_pass+0x2C0]`
  (`0x1425f0fd4..0x1425f0fff`, constant `0.0005` at `0x146323bc0`): only when the dirty state is fresh and
  `|t - cached| < 0.0005` does it pass `single_step=1` to `0x1425f1050` (`0x1425f1010..0x1425f1013`), otherwise the
  state machine runs to completion; cached t is updated every call at `0x1425f103d`. Chain `0x1425f1050` ->
  `0x1425f11b0` (`06-ATMOSPHERE.md` §4, `SKY-CUBE.md` §7/§8): clear-sky cube 128x128x6, clouds, SH irradiance,
  reflection map 1024+4096r samples, atmospheric light buffer.
- **Atmospheric sun/moon light:** `sky.fx` `csComputeAtmosphericLight` fades sun by `LinearStep(0,0.1,cDayNight.z)` and
  moon by `LinearStep(0,0.1,cDayNight.w)` (`sky.fx:813-814`) and writes `cLightDataUAV[0].LgtDiffuse` / `LgtSky`;
  moon scattering gate `LinearStep(0,0.2,cDayNight.w)` (`functions_atmosphere.fxh:72`, `environment.fx:3133`);
  stars fade by `cDayNight.y` (`sky.fx:464`); lightning `cLightningBrightness`/`cLightningTimeOfDay`
  (`sky.fx:834-835`, from ambient record +0xA94/+0xA98).
- **Ambient sample / colour grading:** **[Job 199, confirmed 2026-12-29: ambient sample/spatial blend and LUT call confirmed; list is view V+0x35e8; add area/extra weather samples push primary-only paths and top-3 truncation; see "Job 199".]** `0x142518d90` evaluates the ambient area sample(s) (spatial weights + blend of
  two staged samples over `V+0x2028..0x2030`) and calls `0x142519a50(manager, sample, weight)`, which blends
  `LUTTexturePath` (sample +0x538) against `LUTTextureTwoPath` (+0x638) by `t = V+0x3C80` with renderer limits
  `0.18, 0.22, 0.79, 0.81` (constructor defaults, no other writer) into the post-grading list. `<AOIntensity>`,
  `<SunAO>`, `<Exposure>` etc. are taken per sample into cbPerFrame (§10.5). Village/island `GlobalAmbientName` picks
  the province document (04-ISLANDS.md).
- **Weather:** the weather/cloud document fields (WeatherMap, CloudAlbedo, CloudShadowIntensity(+Ngt),
  PlanarCloudsDir) are per ambient sample and do not follow the clock; weather switches come from ambient-area sample
  changes/fades (`0x142504a70`, `0x142506be0`, SKY-CUBE §9.6). Cloud lighting uses the same sun/moon
  `cDayNight`/light buffer; scrolling clouds follow real time in `0x142571f40`. Whether an ambient-area switch sets
  `V+0x3CDD` was not traced (UNKNOWN).
- **Other consumers of `CDaytimeManager` values:** sound sender `0x1434b8d40` maps `+0x4C` daylight -> RTPC
  DaylightPercentage, `+0x50` progress -> DaytimeProgress, `+0x42` period -> state (`sound.md` lines 158-165); debug
  `0x14348aea0`; scripts/Lua getters; HUD clock `0x140b0bda0`; DAYNIGHT_TRANSFORM `0x142327820` reads
  `V+0x3C90..+0x3C9C` for lamps/fires/decals (`06-ATMOSPHERE.md` §8). People/feedback schedules reading `period` /
  `daylight` were not traced here (sound is the only proven non-render consumer).

**Baked per province vs dynamic (shipped 101 ambient docs in `ambientsettings/`, extracted and counted):**

| item | baked in the document (per province/area) | dynamic with renderer time t |
|---|---|---|
| sun/moon/light direction | `SunDirection`, `MoonDirection`, `LightColor`, `CamYRotOffset2`; **StaticLightDir 1 in 62/101** files: directions used as-is (portraits, movies, sequences, province-select, senate lights, `ui_modelviewer`, `ui_world_map`); 38 files have StaticLightDir 0 (all playable `amb_roman_*` incl. DLC, `amb_celtic_*`, `amb_egypt_*`, several portraits/UI) | `0x142474de0` sun height/azimuth and moon orbit from t, Min/MaxSunElevation |
| day/night factors | `MinSunElevation` -0.2 and `MaxSunElevation` 0.644444 (roman/egypt) / 0.655556 (celtic) | day/night flags, progresses, ratios/values `V+0x3C84..3C9C` -> `cTimeOfDay`/`cDayNight` |
| sky, ambient light, reflections | PhysicalAtmosphere coefficients, SunIrradiance/SunStrength, MoonLight/MoonSkyStrength, clouds/WeatherMap (81/101 have a WeatherMap; 34/101 a second LUT), temperature/water/terrain constants | clear sky cube + clouds + SH irradiance + reflection map rebuilt on dirty state (`V+0x3D08`/`V+0x3CDD`), stepped by t; sun/moon diffuse light; stars/aurora/night-sky mix |
| colour grading | `LUTTexturePath`, `LUTTextureTwoPath` (roman_01/egypt_01 second = neutral_01_hdr.exr; celtic_01 has none) **[Job 199, confirmed 2026-12-29: 81/101 WeatherMap and 34/101 second LUT (32 neutral_01_hdr.exr + 2 roman_01_sepia_hdr.exr); add 38/101 empty primary, 5 non-.exr fallback, 4 absent .exr (7 docs); weather map not a LUT; see "Job 199".]** | weights by t: day 0.18..0.22, night 0.79..0.81 |
| weather | WeatherMap texture path, cloud fields, lightning strength/time-of-day | only ambient-area switch/fade and sky re-bake; no clock schedule found |
| gameplay/UI/sound | — | hour/period/progress/daylight, sound RTPC/state, HUD clock, DAYNIGHT_TRANSFORM gates |

### 8.7 Viewer status and what is missing for dusk/dawn/night

Today's Rust viewer (`rust/app/src/daylight.rs`, `rust/files/src/daylight_117.rs`, `rust/files/src/clock.rs`,
`rust/app/src/shelf.rs`):
- The normal province light calls `Day::read(..., hour=None)`, which reaches `daylight_117::read(game, name, None)`:
  `fraction = at.unwrap_or(0.5)` = **noon fixed, baked once per province** (`daylight_117.rs:147`). Only
  `--light <document> [0..1]` supplies another fraction at load time.
- `Clock::read` reads asset 142671's FixTimes (Dawn 6, Day 12, Dusk 18, Night default 0.0) and `clock.light/period`
  implement the exe map and spans; the menu's "Game day/dawn/dusk/night" (`desk/menus.rs:255-258`) prepares static
  snapshots through `Day::read`/`daylight_117::read` and `picture.rs:539-548` re-bakes on switch. There is no
  `CDaytimeManager` state (modes, `+0x40`, rate `+0x48`, `+0x42/+0x4C/+0x50`, transition `+0x6C..+0x7C`), no
  Auto_Advance/Real_Sync, no command 70 interpolation, and no world-map fixed-time path.
- Consequences at hours other than the chosen snapshot: default start in game is DefaultStartTime 18 ->
  renderer t=0.625 (renderer sunset start), not t=0.5; the engine blends the two LUTs at 0.18/0.22/0.79/0.81 and
  recomputes sun/moon directions and `cTimeOfDay`/`cDayNight` every frame; when the sky is rebuilt (dirty state and
  |t - cached| < 0.0005) the state machine advances in single steps, while the viewer has only one baked moment.
- `daylight_117.rs:138-158` computes sun/moon directions from t unconditionally; the exe copies `SunDirection`/
  `MoonDirection` when `<StaticLightDir>1` (62 of 101 documents, plus 1 legacy file lacks the tag), so those
  documents are wrong at any hour until StaticLightDir is honoured.
- What already exists and needs only to be driven by a clock: `daylight_117::read(game, name, Some(fraction))`
  computes sun/moon from t, atmosphere, clear sky cube, clouds, SH irradiance, LUT weights (0.18..0.81 read from
  exe) and moon/star/night factors from exe constants; `clock.rs` has the hour map/spans. Missing pieces are the
  manager runtime/advance/transition, StaticLightDir, continuous sky/reflection re-bake on dirty/time change, world-map
  time and feeding hour changes into the light instead of baking one moment per province. (Item 88 MT_SKY and item
  124 MT_AMBIENT cover the sky/ambient baking side.)

**Checked by the renderer chat, 2026-12-27** (installed Anno117.exe, `short` of each address): the curve `0x14f5fcc60` (equal to
`files/src/clock.rs`), the setter `0x14348bd00` (shorter way, daylight above 0.2 on both sides, steps), one step for each update
(`0x14348b880`), a new sky above 0.0005 (`0x1425f1003`). Not checked: the protected code. Checked 2026-12-27, 05:55: the tick takes one step at a time (0x14348b954 to 0x14348b993) and sends each with a begin and
an end 100 later (0x14348cb13, 0x14348cb17); the renderer goes evenly between the two lights, the shorter way round the day from a distance of 0.5 on
(0x1422dfae0: 0x1422dfb9c to 0x1422dfc5b, 0.5 at 0x146323af0). So six hours are 24 steps of 100; INFERRED: milliseconds. [PROVEN, 2026-12-28 (job 93): milliseconds (100 = 100 ms); the end token is `0x14348cb27 48 8D 73 64 lea rsi,[rbx+64h]` and `0x14348cb17` is `vmovaps xmm1,xmm2` (0x14348cb13 adds 100 to the start token on the clock path); the compared time is game-clock ms `dword[V+0x2c]` (`0x1422dfb59`) + base `V+0x38` from `CGameClock+0x68`, tick `clock+0x98 += 0x64` at `0x142fb59c3`; `DayCycleDuration` is divided by 100 at `0x14f6002c4..2f9` (`24/(DayCycleDuration/100)`). See `docs/anno117/engine/rendering/ANNO117-06-ATMOSPHERE.md` "The step of the day".] Correction to 8.7: the
plain province light is light hour 12.0, about 13:43 on the clock, not the preset "Day" (12:00, light hour 10.8).

### 8.8 UNKNOWN (with what was tried)

- **Caller loop of manager slots `+0x58` and `+0x60`** (Auto_Advance tick and frame update): neither is called from
  the render engine's 49-manager loop `0x1422b9940` (CDaytimeManager is not at `engine+0x90`); `refs` shows only the
  vtable entries; direct-call search empty (`callers` = 0). The 100 ms tick period of `+0x58` is INFERRED from
  `DayCycleDuration` ms / 100 in the rate formula.
- **State `0x910F`** returned by `[0x1472E6618]-8 +0x270` vtable slot 1: exact enum/name UNKNOWN (also compared in
  world-map/UI handlers such as `0x142d3fd20`; behaviour here: skip auto/real-sync and force renderer day to
  WorldMapConfig `+0xB4`).
- **WorldMapConfig runtime `+0xB4`** XML tag/meaning UNKNOWN (asset 500475; only the read at `0x14348b921` proven).
- **Protected code (>=0x1478ed000):** `0x14a256a10` (immediate renderer-day target of `0x1422d15d0`),
  `0x155c8a530` (OS time -> 16-byte local time struct in Real_Sync; layout inferred from dword1 minutes /60 + dword2
  hours), other writers of `V+0x3C80` (`0x14a320872`, `0x14aa1d9c0`, `0x14aa28cb0`; see `06-ATMOSPHERE.md` §10.7).
- **Target of `0x14348bfd0`** (byte +0x10 mirror via `[0x14746ec58]`/`0x14746ede0`): object/name UNKNOWN (possibly
  `DayNightCycleEnabled`, INFERRED).
- **Slot 22 handler `0x14f5f9a60`** and fields `+0x30` byte / `+0x38` word semantics: purpose only partly read.
- **FixTimes Night entry Time** when `<Time>` is omitted: runtime array default not read at the parser (viewer uses
  0.0; UNKNOWN whether 0 or inherited from properties).
- **Other gameplay consumers of period/daylight** beyond the sound sender `0x1434b8d40` (people schedules, houses)
  were not traced here.

### 5.6a Job 44: which way a moving model points — heading to object turn in Anno 117 (installed exe, 2026-12-27)

All addresses are in the installed `tools\Anno117.exe` (390,386,168 B); bytes are quoted at the cited address.
Code at or above `0x1478ed000` was **not inspected**; such calls are recorded UNKNOWN. The 1800 twin answer was
read only for the shape of the question; every rule below is from the 117 exe and 117 data.

**Answer in one line:** a 117 model that moves goes along its own **+X**: object yaw `θ` gives the Mesh
quaternion `q = (0, -sin(θ/2), 0, cos(θ/2))` (a turn about +Y by `-θ`), which maps local `(1,0,0)` to
`(cos θ, 0, sin θ)`; **no quarter turn is added**, and no asset or template property changes the axis or adds
one.

#### (a) The shared object turn: yaw `+0xa8` -> Mesh quaternion (PROVEN)

- **The object's turn is one float at `CGameObject +0xa8`.** Readable writer: `0x143383bf0` at `0x143383d6e`
  `C5 FA 11 BF A8 00 00 00 vmovss dword ptr [rdi+0A8h],xmm7` (it also keeps the old yaw in
  `0x143383d22`). `CGameObject` constructor `0x14337a010` initialises `+0xa8` at `0x14337a18d`.
- **Mesh sync `0x143762fc0` (337 B)** is called from readable `0x143383bf0` at `0x143383dc9`
  (`E8 F2 F1 3D 00`), from the readable Mesh state handler `0x143759450` at `0x143759854`, and from the
  protected `0x14f1c9ef0` at `0x14f1c9ff0` (caller list only; body UNKNOWN). It reads the owner's yaw
  `vmovss xmm0,[rax+0A8h]` at `0x143762ff5`, halves it `vmulss xmm6,xmm0,[0x146323af0]` (`0.5`) at
  `0x143762ffd`, calls `sinf` (`0x14076e2d0`) at `0x143763009` and `cosf` (`0x14076e070`) at `0x143763016`,
  and computes sin/cos of `0` four times for the other two angles (`0x14376301f..4a`, so no pitch and no roll;
  117 has no lean in this path). The four floats at `[rsp+20h..2ch]` are passed to `0x143762ab0` at
  `0x1437630d5`; expanded (y = `θ`, the other angles 0):
  ```text
  qx = 0
  qy = -sin(θ/2)
  qz = 0
  qw =  cos(θ/2)
  ```
- **`0x143762ab0`** compares those four floats with the Mesh component's quaternion at `+0x34..+0x40`
  (`0x143762b03..b2c`); if they differ it calls `rdgs::CPropertyMesh::SetQuaternion` `0x14376e060` at
  `0x143762be5` and **overwrites all 16 bytes** `vmovups xmm0,[rbx]; vmovups [rsi+34h],xmm0` at
  `0x143762bea..bee`, then calls `0x143761170` (`0x143762c1a`). So a Mesh orientation set earlier (static
  placement / save data) is replaced the moment the object's yaw changes.
- **Why local +X is the forward axis.** The quaternion is the rotation about +Y by `-θ`; in the same
  `(x,z)` convention as the engine's own object frame (§19.2, `0x14339d130`: `x' = cos(yaw)x - sin(yaw)z`,
  `z' = sin(yaw)x + cos(yaw)z`) it maps `(1,0,0)` to `(cos θ, 0, sin θ)` and `(0,0,1)` to
  `(-sin θ, 0, cos θ)`. The shipped 117 shader agrees: `data/shaders/include/functions.fxh`,
  `RotateWithQuaternion(p,q) = p + 2·cross(q.xyz, cross(q.xyz,p) + q.w·p)`; with `q=(0,-sin(θ/2),0,cos(θ/2))`
  and `p=(1,0,0)` this gives `(cos θ, 0, sin θ)`. With `θ = atan2(dz, dx)` the local +X lies on the way.

**Check — the formula with headings put in (PROVEN arithmetic):**

| movement `(dx, dz)` | `θ = atan2(dz, dx)` | `q = (x, y, z, w)` | image of local +X |
|---|---:|---|---|
| `(1, 0)` (+X) | `0` | `(0, 0, 0, 1)` | `(1, 0, 0)` |
| `(0, 1)` (+Z) | `π/2 = 1.57079637` | `(0, -0.70710678, 0, 0.70710678)` | `(0, 0, 1)` |
| `(-1, 0)` (−X) | `π = 3.14159274` | `(0, -1, 0, ≈0)` | `(-1, 0, 0)` |
| `(1, 1)/√2` | `π/4 = 0.78539816` | `(0, -0.38268343, 0, 0.92387953)` | `(0.70710678, 0, 0.70710678)` |

#### (b) Ships, land units, vehicles, inhabitants, land animals with `<Movement>` (PROVEN)

Shipped 117 `templates.xml` carries `<Movement>` on 10 templates: `Collectable` (line 13351), `Bird` (13434),
`Fish` (13449), `Inhabitant` (13470), `LandAnimal` (13486), `SimpleVehicle` (13521),
`DEPRECATEDVisualQuestObject` (13629), `DEPRECATEDProvinceStoryQuestUnit` (13782), `LandUnit` (25431), `NavalUnit`
(25589). (117's `Movement` is the counterpart of 1800's `Walking`; reader `0x14271c520`.)

1. **Heading.** The movement planner produces the piece yaws: primitive planner `0x1404ec3d0` takes the first
   leg heading `atan2(dz, dx)` at `0x1404ec60d..0x1404ec613` (`call 0x140526cd0` = atan2f; e.g.
   `vmovss xmm2,[r8+14h]; vsubss xmm0,xmm2,[r8+8]; call atan2f`) and wraps it 2π at `0x1404ec624`; accelerated
   planner `0x1404ed6f0` likewise at `0x1404eda55`/`0x1404eda67` and for every leg/corner. Piece yaw evaluation
   is job 112 (`docs/shared/fixes/animation-and-feedback.md`, installed exe): still/turn/ramp/move yaws, with a
   straight move's yaw `wrap(atan2(dz, dx))` (`0x1404c2a30`).
2. **Movement component.** `CUnitMovementComponent::TickWaystepMovement` `0x143bd23f0` (+ `0x143be4000`)
   evaluates the current path piece: piece vtable `vt1` gives the position, stored at component `+0xb0..+0xb8`
   (`0x143bd2652/265a`), piece `vt3` gives the yaw, stored at **`+0xbc`** (`0x143bd2661..266e`; also at
   `0x143bd2551` on path end). Job 112's serializers name these fields: `WaystepRotationY` -> `+0xbc`,
   `DriftingRotationDelta` -> `+0xc8` (`0x143bd1840`), `MainRotationY` -> `+0x8c` (`0x143bd6c00`).
3. **Unit tick `0x14358da80`** (called from `rdgs::units::CUnitSystem::UnitInternalTick` `0x14359e240` at
   `0x14359e588`): position = `+0xb0/+0xb4/+0xb8` plus drift offsets `+0xc0/+0xc4` (`0x14358dcbd..0x14358dce5`),
   `CUnit::SetLogicPosition` called at `0x14358dceb`; **yaw = `wrap(f[comp+0xc8] + f[comp+0xbc], 2π)`**:
   `vmovss xmm0,[rbx+0C8h]` at `0x14358dcf0`, `vaddss xmm0,xmm0,[rbx+0BCh]` at `0x14358dd03`, `fmodf` at
   `0x14358dd15`, wrap to `[0,2π)` at `0x14358dd1a..2d`, then `CUnit::SetLogicRotationY` (`0x14358f0a0`) at
   `0x14358dd36`. `SetLogicRotationY` stores `f[unit+0x44] = yaw` (`0x14358f338` / `0x14358f33f`
   `vmovss [rdi+44h],xmm6`). **No angle is added here** (the only add is the drift angle `+0xc8` of currents).
4. **Unit to game object.** `rdgs::units::CUnitSystem::UnitSyncTick_SessionAccess` `0x14359d210` calls
   `0x1435a0690` at `0x14359dc78` for each unit. `0x1435a0690` reads the unit's logic yaw
   `vmovss xmm1,[rbx+44h]` at `0x1435a07ff`, gets the game object's component **385 (`0x181`) `CPropertyUnit`**
   (`mov edx,181h` at `0x1435a0704`), packs `{x, z}` (from `0x14358efb0`: unit `+0x38`, `+0x40`) and the yaw and
   flags into 16 bytes (`[rsp+40h..4Ch]`: yaw stored at `0x1435a0818`, flags at `0x1435a091a`) and copies
   them with `vmovups [rbp+210h],xmm0` at `0x1435a091f/0925`, then sets the dirty byte
   `mov byte ptr [rbp+220h],1` at `0x1435a0936`. So **`CPropertyUnit+0x210 = x`, `+0x214 = z`,
   `+0x218 = yaw`, `+0x21c = flags`**.
5. **`CPropertyUnit` tick `0x1437f8e40`** (table `0x145728b20`; called from the component loop `0x1433cb520`
   at `0x1433cb588`) calls `0x1437f9d30` at `0x1437f8e78`. `0x1437f9d30` reads `+0x210` (x) at `0x1437f9dce` and
   `+0x214` (z) at `0x1437f9dc6`, samples the surface height with `0x142d26880` (`0x1437f9d9c`/`0x1437f9e3b`,
   flags `0x27bf`), then calls **`rdgs::CGameObject::Move` `0x14337e2d0`** at `0x1437f9ede` with position
   `{x, height, z}` and **argument 3 = `&component+0x218`** (`lea r8,[rbx+218h]` at `0x1437f9ec3`, yaw given
   unchanged), argument 4 = `byte[+0x21c] & 1` (`0x1437f9ebb..eca`), argument 5 = 3 (`[rsp+20h]=3` at
   `0x1437f9ece`).
6. **`CGameObject::Move` `0x14337e2d0`** calls `CGameObject::SetPositionAndDirection` `0x143384300` at
   `0x14337e796`. That stores `x/z` at `0x143384787/0x143384793` and calls the **protected `0x14f1c9ef0`**
   with the yaw at `0x1433847ac` (`body not inspected, UNKNOWN`); `0x143762fc0` is called from that protected
   function at `0x14f1c9ff0` (caller list), so the yaw reaches the Mesh quaternion of (a) without any offset.

**Result for ships/land units:** yaw = piece heading (+ drift), local **+X** on the way, **no quarter added**
(CHECK row above).

#### (c) Street / area feedback units: path follower `0x143c26f80` (PROVEN; asset link INFERRED)

`0x143c26f80` (1578 B) is the movement tick of the session/area feedback units (it calls the session getter
`0x142cf8910` and `0x142cfd680` at `0x143c27410/0x143c2741c`, §20). It is called for each unit record from
`0x143da8f80` at `0x143da901e` (walking a vector at `+0x250` of 0xd8-byte records) and from `0x143db5410` at
`0x143db55b5` (called from `0x143db3910`, walking 0x40-byte records at `+0x388`). The moving record has:
`+0x08` word id, `+0x34` x, `+0x38` z; `+0x70` path pointer (the same timed-piece vector as feedback paths,
total ms at `+0x20`), `+0x78` elapsed ms (`-1` = not started), `+0x8c` handle of its CGameObject
(`0x143176430(0x140a9c1b0(), q[rbx+8Ch], 1)` at `0x143c271b3..c8`), `+0x2c/+0x30` last direction,
`+0x14..+0x23` a 4-float x/z box (`x±4, z±4`, `0x143c27551`).

- **Step:** `+0x78 += 0x64` (100 ms) at `0x143c2700b` `add r8d,64h`, clamped to path total - 1
  (`0x143c27013..1f`); piece `vt1` at `0x143c2708c` yields the new position; new x stored at record `+0x34`
  (`0x143c270a6`), new z at `+0x38` (`0x143c270b1`).
- **Heading:** `atan2f(new_z - old_z, new_x - old_x)` called at `0x143c27114` (`call 0x140526cd0`), wrapped to
  `[0,2π)` with `fmodf` (`0x1451e0328`) at `0x143c27125` with `2π` at `0x1463242b8`.
- **Cardinal snap:** inside 0.2 rad of a multiple of `π/2`, the heading is snapped to that multiple:
  `0x143c27148` loads `π/2 = 1.57079637` from `0x146323e10` (`db 0f c9 3f`), `0x143c2715e` loads
  `0.2 = 0.200000003` from `0x1463239a4` (`cd cc 4c 3e`). If `v11 mod π/2 < 0.2` -> `t8 = floor(v11/(π/2))·π/2`;
  else if `(v11+0.2) mod π/2 < 0.2` -> `t8 = floor((v11+0.2)/(π/2))·π/2`; otherwise the raw direction is kept
  (`0x143c27185..0x143c271b3`: `vdivss/ vcvttss2si / vcvtsi2ss / vmulss`, then `sinf` at `0x143c2719d` and
  `cosf` at `0x143c271aa`).
- **Turn toward it (40 % per 100 ms):** current object yaw `t10 = f[obj+0xa8]` read at `0x143c27253`; heading
  `atan2f` at `0x143c27265`; wrapped at `0x143c2726e`; difference `wrap(heading - yaw, 2π)` at `0x143c27288..290`;
  if the difference is `>= π` (`0x146324188`, `db 0f 49 40`) it subtracts `2π` (`0x143c272aa..b1`), giving the
  shortest signed angle; `new_yaw = wrap(yaw + 0.4 * diff, 2π)` at `0x143c272b5` (`vmulss xmm0,xmm0,[0x146323a80]`
  = `0.4`, bytes `cd cc cc 3e`) and `fmodf` at `0x143c272c5`; then **`CGameObject::Move`** is called at
  `0x143c27301` with `{x, surface height, z}` (`[rsp+30h..38h]`, height via `0x142d26880` with flags record
  `0x14577a354`), `arg3 = &new_yaw`, `arg4 = 1`, `arg5 = 3`. `+0x2c/+0x30` keep the direction vector used
  (`0x143c2730e/27313`).
- **Check with headings:** `(1,0)` -> `θ=0`, `(0,1)` -> `π/2`, `(-1,0)` -> `π`, `(1,1)/√2` -> `π/4`; all are
  multiples of `π/2` or far from one, so the target is exact and the turn table (a) applies as the yaw arrives.
  Edge cases of the snap (from the instructions): raw `0.15 rad` (`0.15 mod π/2 = 0.15 < 0.2`) -> target `0`;
  raw `1.45 rad` (`1.45+0.2 = 1.65`, `1.65 mod π/2 = 0.0792 < 0.2`) -> target `π/2`; raw `0.9 rad` (both
  remainders `> 0.2`) -> target stays `0.9`. Easing start `0` toward `π/2` at 100 ms ticks: `0.62831853`,
  `1.00530965`, `1.23150432`, ... (remaining share `0.6^n`). No quarter is added; local +X is forward, as in (a).
- **What these units are:** they are the session feedback units of §20 (the traffic/crowd/ambient unit system
  with `CSessionFeedbackManager`); `TrafficFeedbackUnit` (template line 15808; people, vehicles/trailers,
  parade) and `AnimalBase` (templates `FishShoal` 15844, `Flock` 15860, `Herd` 15875) are the template
  properties that mark such street/ambient units. **INFERRED:** that the `TrafficFeedbackUnit` and
  `AnimalBase` assets are exactly the records driven by `0x143c26f80`; the property-to-spawner link was not
  traced here (**UNKNOWN**).

#### (d) Building `.fc` feedback actors (already in §12/§19; same axis and formula, PROVEN for the slots)

- Class A actor vtable `0x145779c70` slot 1 `+0x8` = **`0x143c30b00`**: stores the yaw at actor `+0x10`
  (`0x143c30b50 vmovss [rcx+10h],xmm1`), halves it (`0x143c30b5a`, 0.5), calls cos/sin, and writes the same
  quaternion `(0, -sin(yaw/2), 0, cos(yaw/2))` into the render-transform record at actor `+0x80` (its
  `+0xb8..+0xc4` = actor `+0x138..+0x144`; `0x143c30bda/bf5/c10/c2b`), then calls `0x1433a30e0` (`0x143c30bb8`).
- Class B wrapper vtable `0x145779d70` slot 1 `+0x8` = **`0x143c31b00`**: stores yaw at `+0x10`
  (`0x143c31b0e`), keeps x/z, and calls `CGameObject::Move` `0x14337e2d0` at `0x143c31b89` with the yaw
  unchanged (slots 2/3 `0x143c31ba0`/`0x143c31bf0` move position keeping the object's yaw at `+0xa8`).
- Their walk yaws come from the same 117 planner (job 112: straight-leg heading `atan2(dz, dx)` wrapped 2π;
  turn/still/ramp pieces). So walking people/animals/vehicles from `.fc` also have local +X on the way, no
  quarter. The runtime caller that passes a piece's yaw into these slots was not traced here (**UNKNOWN**;
  slots found in the two tables at `0x145779c70+8` and `0x145779d70+8`).

#### (e) Can an asset or a template change it? (PROVEN: no)

- **`Movement`** (reader `0x14271c520`; job 112 §1 and `about Movement`): tags are `Layer`, `BaseSpeed`,
  `Acceleration`, `Deceleration`, `TurnCornerRadius`, `TurnDecelerationFactor`, `RotationSpeed`,
  `SpotTurnRotationSpeed`, `TurnAroundCircleRadius`, `RotateWhileMovingFactor`,
  `CornerJumpingDistance90DegreeAngle`, `BuffBaseSpeed`, `BuffTransferSpeed`, `Wind`, `RiverCurrent`,
  `Collisions`. No forward axis, no quarter/rotation offset. Assets override these speeds/turn values only.
- **`TrafficFeedbackUnit`** (reader `0x142894510`): fields `+0x10` UnitType word (`UnitType` tag),
  `+0x18` CfgPath string, `+0x20` SpeedSource word, `+0x24` OverwriteSpeed float, `+0x28` ResidentCamInteraction
  word. No rotation field.
- **`AnimalBase`** (reader `0x142a5b880`): `AnimalCFGs`, `AutoSpawn_AmbientZones`, `AutoSpawn_Regions`,
  `UnitCountMin/Max` (`+0x34/+0x38`), `AutoSpawn_RelativeProbability` (`+0x3c`), `Animal_AudioLoop` (`+0x40`),
  `ScaleFactor` (`+0x44`), `ScaleDeviationFactorMin/Max` (`+0x48/+0x4c`), `AutoSpawnDuringMapLoad` (`+0x28`),
  `HappyDayRestriction`, `AnimalSize`. No rotation field.
- **No settings tag sets a forward axis or quarter.** `about Orientation`: not in the settings files (117
  `Orientation` exists only as the `.fc` dummy quaternion and as an object/Mesh state field; 55,444 dummies);
  `about ForwardRotationY`: not in settings/templates/assets, only a save-state serializer field
  (`0x143b7e780`, writes `[arg2+0x4]`, called from protected `0x150b15ef0`); `MainRotationY`,
  `WaystepRotationY`, `DriftingRotationDelta` are save-state serializers of the movement component
  (`0x143bd6c00`, `0x143bd1840`), not asset switches. `AdditionalRotationPerObject` belongs to `ConstructionAI`
  avenue ornaments; `BuildingRotationOffset`/`Rotation90` are build/AI rotation, not unit movement.
- **The Mesh quaternion cannot be offset by an asset:** the only Mesh quaternion written by the transform sync
  is `0x143762ab0`'s store at `0x143762bee` (from yaw, formula (a)), which replaces `+0x34..+0x40` whenever
  the yaw changes; no `Orientation` tag exists in settings files.

#### (f) Viewer status, limits and residual UNKNOWNs

- `rust/files/src/facing.rs` marks moving cfg files by the three 117 template properties (`movement`,
  `trafficfeedbackunit`, `animalbase`) and records forward = +X from 7 pictures (INFERRED for all others).
  This job upgrades **+X forward** to **PROVEN** for 117 `Movement` units and the area/session feedback path
  follower, and gives the exact rotation `q = (0, -sin(θ/2), 0, cos(θ/2))` with `θ` the travel heading (no
  quarter, no lean in this path). `rust/app/src/front.rs` uses `Facing::moves` only to choose the viewer's
  opening camera side ("it goes that way"), a viewer choice, not an engine rule. No code change in this doc job.
- **Residual UNKNOWNs:** body of protected `0x14f1c9ef0` (called at `0x1433847ac` with yaw; its call to
  `0x143762fc0` is only the caller list) and other code >= `0x1478ed000`; the exact asset-template -> area
  feedback record link for `TrafficFeedbackUnit`/`AnimalBase` (INFERRED above); the runtime caller that feeds
  piece yaw into the `.fc` actor transform slots (`0x145779c70+8`, `0x145779d70+8`); whether any shipped moving
  model is authored facing another axis (not surveyed); how the Mesh quaternion `+0x34..+0x40` reaches the GPU
  buffer after `0x143761170` (render side not followed here); trailer attachment orientation
  (`trailer_front`/`vehicle_back` read at `0x143c4fab0` in the traffic config loader `0x143c47540`, attached
  math not decoded).

## Job 74: the elements a building carries on its dummies (catapults, scorpions, archers) (2026-12-27, installed Anno 117 exe + shipped files)

- **(a) The reader of `PreConfiguredElements` and the fields it fills.** `SingleUnitActor` values reader **`0x14282abd0`** (2675 B, vtable/data table `0x145669fd0`; every method/field below read with raw `code`):
  - **confirmed 2026-12-27** (checks, read again in the installed exe): the reader `0x14282abd0`, the item (`ElementAsset` +0, `DummyName` +8, `AlwaysHide` +0x10) and the byte `+0x40`; `PreConfiguredElements` 37 times, `HidesElementsWhenOutOfCombat` 8 + 2 times in the shipped files. An item with `InheritedIndex` starts as a copy of that item of the base asset.
  - `0x14282ac23 lea rbx,[0x14565ff90]` `"PreConfiguredElements"`, length `0x15` at `0x14282ac2f`; has-test `0x14042c1b0` at `0x14282ac40`, clears vector `arg1+0x10` via `0x1428c2790` at `0x14282ac4e`; presence `0x14042b7a0` at `0x14282ac6c`; walks `Item` nodes (`"Item"` via `0x14045ec80` at `0x14282acf5`, `"Item "` at `0x14282ad20`), handles `VectorElement`/`InheritedIndex` (copies base item at vector index: `0x14282afa4 4B 8D 04 40 lea rax,[r8+r8*2]` / `lea rbx,[r9+rax*8]`; out of range -> empty thread item `0x14282a870` -> `0x1474b98a0`), appends a 0x18-byte item (`add qword [r14+0x18],18h` at `0x14282b016`, grow `0x1428cf450` at `0x14282b027`), then calls item reader `0x14282a790` at `0x14282b03e`; also reads `ElementCountHealthThresholds` into vector `+0x28..+0x30` (8-byte entries) and `HidesElementsWhenOutOfCombat` (`0x14282b557 lea rax,[0x14565ff60]` len `0x1c` at `0x14282b563`, output `lea r8,[r12+40h]` at `0x14282b56c`, `0x14282b57c call 0x140400350`) -> byte at values `+0x40`.
  - **Item reader `0x14282a790`** (219 B), item 0x18 B: **`+0x00` dword `ElementAsset`** (`0x14565ff80` len 12, `0x140402180` at `0x14282a7c8`); **`+0x08` qword `DummyName`** owned narrow C-string pointer (`0x1456487a0` len 9, `0x1427a0360` at `0x14282a828`; old buffer freed via `0x144f1c9a0`/`0x14072bba0` at `0x14282a809`; built by `0x14042a740(arg1,&s_58,arg3)` at `0x1427a03e0`); **`+0x10` byte `AlwaysHide`** (`0x14565f6d8` len 10, `0x140400350` at `0x14282a856`); bytes `+4..+7`, `+0x11..+0x17` padding. Copy in `0x14282abd0` at `0x14282b002..0x14282b016` (`i[t5]=i[v13]`, `0x1427a19e0(t5+8,v13+8)`, `b[t5+0x10]=b[v13+0x10]`). **No count field: multiplicity is the number of `Item` entries.**
  - **Data block layout:** vtable `0x145669fd0`; `+0x10..+0x20` vector of 0x18-B items (count `(end-start)/24`); `+0x28..+0x38` 8-B `ElementCountHealthThresholds` vector; `+0x40` byte `HidesElementsWhenOutOfCombat`; copy slot 2 `0x14282ab20` (copies vectors via `0x1428c6540` at `0x14282ab6f` and `0x1427a56e0` at `0x14282ab8f`, byte `0x14282ab98`; null source clears at `0x14282aba6`); clone slot 7 `0x14282b6f0` allocates 0x48 B with vtable `0x145669fc8`; slots 3-6 `0x140392b10`. Twin single-item reader `0x14b8ea040` (328 B; callers `0x14282a950` and protected `0x14d66298c` at `0x14d664d9c`) reads `PreConfiguredElements` via `0x14282a790` at `0x14b8ea0a5`.
  - **Shipped data (extracted `assets.xml`/`templates.xml`):** `assets.xml` has 37 `<PreConfiguredElements` tags = 30 assets with items + 7 empty `<PreConfiguredElements />`; 266 items, max 32 per asset; 24 items use `VectorElement/InheritedIndex`; `templates.xml` 3 tags = 12 items. Distinct `ElementAsset` in assets.xml: `42533`=80, `141259`=55, `166645`=48, `41151`=32, `87368`=24, `42536`=13, `50973`=11, `185769`=1, `87410`=1, `87417`=1 (templates: 42533=10, 42536=2). `DummyName`: `element01..12`, `turret_0/1`, `archer_01..16` (54 distinct names). `AlwaysHide` only `1`: 83 items assets.xml, 0 templates. `HidesElementsWhenOutOfCombat`: assets.xml 8 (1×6, 0×2), templates 2 (1×2), on kinds MilitaryTowerUnit/MilitaryGate/PirateBuildingAttackableMainBuilding/VillaUrban.
- **(b) How an element finds its place: dummy name, transform, missing dummy.** **`rdgs::units::CSingleUnitActor::InitializeElements`** **`0x1435b0e20`** (log string at `0x1435b10bf`, `SingleUnitActor.cpp:269`; callers `0x1435b0660(0)`, `0x1435b0670(2)`, `0x1435ec260(0)`, `0x14fad97e0(0)`): calls `0x1435b1200(arg1,arg2)` and `0x1435b1570`, loops the 216-byte element array `actor+0x38..+0x40`, calls `0x1437feb30(CPropertyUnit, index, elem+0xa0, elem+0xac, elem+0x98, 0)` at `0x1435b11a8`.
  - Values to element: **`0x1435b1200`** resolves the values object via `[0x14746f648].vt3(i[q[actor+8]+8])` -> `0x14c531440` -> `0x14c828290(q[r2+0x10])` -> `r3` (values vector `r3+0x10..+0x18`); arg2==0 appends 216-byte records (`arg2==2` reconciles in place when counts match, `0x1435b13bf`); per item calls **`0x1435b1820(actor, elem, index, i[item], &dummyName, b[item+0x10], 0)`** at `0x1435b134c`.
  - **`0x1435b1820`** (1538 B): `elem+8 = q[actor+8]` (`0x1435b1d5d/64`), `elem+0x10 = index` (`0x1435b1d68`); **`AlwaysHide` -> `elem+0x89`** (`0x1435b1ddc movzx eax,[rbp+98h]`, `0x1435b1de3 mov [rsi+89h],al`), always-hide AND at `actor+0x50` (`0x1435b1892..be`); ElementAsset handle lookup in tree `q[q[object+0x20]+0x140]+0x60` by key = ElementAsset id -> `elem+0x90`, copied to `elem+0x98` via `0x1435c4560` (`0x1435b1d16..72`).
  - **Dummy lookup by name:** model = default `q[container+0x88]` or named entry looked up via `0x143391670` in global `[0x1472e6630]`; **`0x1435b19de call 0x14339c7a0(model, {DummyName, strlen})`** (`0x1435b19e3 mov rdi,rax; 0x1435b19e6 test rax,rax`). `0x14339c7a0` trims trailing `[0-9_]` only for the bucket key (`0x1404126b0`, set `"0123456789_"`), then full-name case-sensitive memcmp `0x1451e6f50`.
  - **Transform:** `0x1435b1a74 call 0x14339d130(&out4, dummy, container, flags)` (flags `0x00010001` if `container.vt2(381,0)` nonzero else 0); object pos from comp 403 `vt2(403,0)` -> `0x143761310` (x,z qword + y dword) else `q[container+0x9c]` + `dword[container+0xa4]`; yaw `f[container+0xa8]` (`0x1435b1a79`); sin/cos(2π-yaw) at `0x1435b1af7`/`0x1435b1b04`; stores `elem+0xa0` (rotated x offset, z diff; `0x1435b1d77 vmovsd [rsi+0A0h],xmm8`), `elem+0xa8` rotated y delta (`0x1435b1d7f`), `elem+0xac` and `+0xcc` dummy quaternion yaw wrapped [0,2π) (`0x1435b1d86/8e`).
    - **confirmed 2026-12-27:** the place is that of the dummy, taken back into the space of the building; the element turns by the yaw of the dummy alone, its other two angles are dropped (`0x1435b1b87..0x1435b1c8e`).
  - **Missing dummy:** **`0x1435b19e3 test rax,rax / 0x1435b19e9 je 0x1435b1cb0`** -> silent fallback, no log/call: constants `0.300000012`@`0x1463239f8`, `0.449999988`@`0x146323ab8`, `5.4000001`@`0x146324288` with count*0 -> `xmm2=-0.3`, `xmm1=5.4`, `xmm3=0`: **`elem+0xa0=(-0.3, 5.4)`**, **`elem+0xa8=0`**, yaw `elem+0xac/+0xcc=0`; the element is still created, its ElementAsset resolved and configured.
    - **WRONG, 2026-12-27: "count*0", "(-0.3, 5.4)".** Only x and y are times 0. The place is x = -0.3, y = 0, z = 5.4 - 0.45 * number of the element (from 0): `0x1435b1cc6..0x1435b1ce3` make (first element - this one) / 216, `0x1435b1cef` times 0.45, `0x1435b1cf7` plus 5.4. So elements without a dummy stand in a row, 0.45 apart, and not in one another.
- **(c) `HidesElementsWhenOutOfCombat`: where read and what it switches.** Read in both the values reader (`0x14282b557..0x14282b57c` -> values `+0x40`) and the runtime:
  - **confirmed 2026-12-27:** the order in `0x1435c4f80`: `AlwaysHide` -> 98, before all else; dead -> 122; the flag and `CPropertyUnit +0x1e8` -> 98; else turning 99 / 100, 105 or 94; the event names of 94, 98, 99, 100, 105, 122 in the table `0x145672090`. The flag is not asked when the word `+0x28` of the unit is not 0 (`0x1435c4fae`): what that is stays UNKNOWN. That `+0x1e8` means "out of combat" stays INFERRED. [PROVEN, 2026-12-28 (job 95): `+0x1e8` is the out-of-combat byte written in tick `0x1437f9150` at `0x1437f9213` and in the bulk unit tick `0x1433cb5d0` at `0x1433cb6e5` from `(0x143801a80(unit)==0 && i[area+0x220]==0)`: `area+0x220` is the area's invasion state index 0..2 (table `0x145722bd8`: 0 "No Invasion", 1 "Feud Invasion", 2 "War Invasion"; writer `0x1432ee920`, reader `0x1432e60b0`), and `0x143801a80` is "recently damaged / recent combat timer" (Health property 386: `OnDamageTaken 0x14372e450` writes `health+0x100`, checked by `0x143732350`; own unit timer `+0xf8/+0x100/+0x60`). See `docs/shared/fixes/assets-and-packages.md` "Job 95 (Anno 117)".]
  - **What hides them, PROVEN 2026-12-27 in the shipped files:** event 98 `MilitaryHiddenIdle` (asset 2001270) plays `Combat`/`Negative`, else `Neutral`/`Idle`. As a sequence of the `.cfg` that is 16810497 = 1 << 24 | 130 << 8 | 1. In `archer_stationary_01.cfg` and `scorpion_large_01.cfg` it raises the condition 0, and all their parts have a gate that needs a bit: nothing of them is drawn. In `roman/.../onager.cfg` it raises none at all. `voada_ship_archer_01.cfg` does not have it, so by the `Default` it would play 100691457 and be seen (INFERRED: the choice of `Default` was not read in the exe).
  - `0x143597090` (5393 B, called from `0x1430f8550`/`0x1430f9250` with `q[arg1+0xd0]`) builds 336-byte unit records: **`0x1435981a9 mov byte ptr [rdi+0ACh],al`** (`0x1435981aa`) copies `b[values+0x40]`; `0x1435981d0` stores item count `(q[values+0x18]-q[values+0x10])/24` at `unitRec+0x5d`; loops items; if `unitRec+0xac != 0` (`0x1435982b1 cmp byte [rdi+0ACh],0`) calls `0x143598321 call 0x14fab0f00(..., 98)` -> `0x1438c40e0(event=98)` -> GlobalConfig asset 2001270 `SequenceEvents` (`event*32 + 0x168`, reader `0x14294bf00`, 232×0x20).
  - Per-element selector **`0x1435c4f80`** (425 B, slot 0 of 4-slot table `0x145742c18`): `0x1435c4f90 jne 0x1435c511e` (return 98 when `elem+0x89` AlwaysHide != 0); `0x1435c4f96 80 B9 88 00 00 00 00 cmp byte [rcx+88h],0` / `0x1435c4f9d je 0x1435c4faa`; `0x1435c4f9f mov eax,7Ah` return **122** (IsDead); `0x1435c4faa mov rcx,[rcx+8]`; `0x1435c4fae cmp word [rcx+28h],0 / jne 0x1435c4ff8`; `0x1435c4fb5 call 0x14358f530` (unit record); **`0x1435c4fba 80 B8 AC 00 00 00 00 cmp byte ptr [rax+0ACh],0 / 0x1435c4fc1 je 0x1435c4ff8`**; `0x1435c4fc3 mov rax,[rbx+8]`; `0x1435c4fd7 mov edx,181h` (385), `call [rax+0x10]` -> `CPropertyUnit`; **`0x1435c4feb 80 B8 E8 01 00 00 00 cmp byte ptr [rax+1E8h],0 / 0x1435c4ff2 jne 0x1435c511e`** -> returns **98** when flag set and out of combat; else yaw delta >0.08 -> 99, <-0.08 -> 100, else `0x14fa9f2a0 ? 105 : 94`. `CPropertyUnit+0x1e8` is written in tick `0x1437f9150` (table `0x145728b28`, writes `0x1437f9202`/`0x1437f9213`) as `(0x143801a80(arg1)==0 && i[r3+0x220]==0) ? 1 : 0`; nonzero = out of combat (INFERRED from polarity/name).
  - **Event names** (asset 2001270 SequenceEvents 232-entry name table `0x145672090` stride 8): **98 = `MilitaryHiddenIdle`** (`0x1456723a0`), 94 `MilitaryRegularIdle`, 99 `MilitaryTurnClockwiseStill` (`0x1456723a8`), 100 `MilitaryTurnCounterClockwiseStill`, 105 `MilitaryCombatIdleRanged`, 122 `MilitaryDeath` (`0x145672460`).
  - **What it switches:** the flag does not stop spawning or delete the element; it switches the element's sequence/visibility state. When set and the unit is out of combat (`CPropertyUnit+0x1e8 != 0`) the element gets event **98 `MilitaryHiddenIdle`** (same as `AlwaysHide=1`), applied immediately on init at `0x143598321`; in combat (`+0x1e8 == 0`) it takes normal/combat state 94/99/100/105 and shows. `AlwaysHide=1` stays at 98 always (also serialized/deserialized at `+0x89` by `0x1435ea760`/`0x14fae0360`, copied at `0x1435ee110`). [confirmed 2026-12-28 (job 95): selector `0x1435c4f80` raw re-read (`0x1435c4f86..90` AlwaysHide first -> `0x1435c511e mov eax,62h` = 98 unconditionally; dead `+0x88` -> 122 `0x1435c4f9f`; flag `b[unitRec+0xac]` at `0x1435c4fba` then `CPropertyUnit+0x1e8` at `0x1435c4feb` -> `jne 0x1435c511e` = 98; else 94/99/100/105); shipped `archer_stationary_01.cfg` has 4 `VISIBILITY_TRANSFORM` gates (Conditions 1024/32/256/16384) and `SequenceID 16810497` (event 98) raises `Condition 0`; the `+0x89` serializer addresses were not re-read. See `docs/shared/fixes/assets-and-packages.md` Job 95.]
- **Viewer impact:** `rust/files/src/` does not read `SingleUnitActor`/`PreConfiguredElements` yet (F0b); the game reads 30 shipped assets with 266 item entries (plus 12 inherited/template entries), pairs each item's `ElementAsset` with its `DummyName` full-name dummy (trailing `[0-9_]` only for bucket lookup, case-sensitive full compare) and composes the dummy transform with the container (component 403 position/yaw or container `+0x9c/+0xa4/+0xa8`); missing dummy silently places at `(-0.3, 5.4, 0)` with yaw 0; `HidesElementsWhenOutOfCombat=1` switches the element to `MilitaryHiddenIdle` only while out of combat while `AlwaysHide=1` keeps `MilitaryHiddenIdle` always.

## Job 76: where a trailer stands behind its vehicle (Anno 117, 2026-12-27, installed exe raw `code` + shipped files)

- **(a) Reader and fields.** Property `"Trailer"` = **id 421 (`0x1A5`)**. Getter `0x14c5485b0`: `0x14c5485c3 B8 A5 01 00 00 mov eax,1A5h`, `0x14c5485d8 E8 33 94 54 F6 call 0x142a91a10`; used by part builder `0x1437f75b0` at `0x1437f7635`. **Reader `0x142894cf0`** (descriptor table `0x145668900`, copy ctor `0x142895850`), 0x50-byte object: `+0x10` word **`TrailerType`** (wide `"TrailerType"` via `0x140402050` at `0x142894d75`, enum parse `0x1428e1e10` at `0x142894da0`); `+0x14` int **`TrailerCount`** (`0x140402180` at `0x142894dce`); `+0x18..+0x28` **`TrailerMiddlePartCfgVariations`** (presence `0x14042c1b0` at `0x142894df0`, list `0x14042b7a0` at `0x142894e1b`, item reader `0x1428948a0`); `+0x30..+0x40` **`TrailerEndPartCfgVariations`** (presence `0x14289526a`, list `0x142895295`); `+0x48` float **`Stiffness`** (`0x14042e8e0` at `0x1428956dc`). Separate **DetachedElement "Trailer"** schema reader **`0x14ce102c0`** (branch `0x142b3ae90`): `+0x0` bool `HasTrailer` (`0x140400350`), `+0x8` string `ModelPath` (`0x14279fe40` at `0x14ce10371`), `+0x10` float `Stiffness` (`0x14042e8e0` at `0x14ce1039c`); example asset 37502 "Soldier Celtic Chariot". Element = 16 B `{CfgVariation string @+0, int RelativeProbability @+8}`.
- **Shipped data:** `assets.xml` Trailer 265 elements; TrailerCount 14 assets all 1 (12 TrafficFeedbackUnit, 2 RacerObject); TrailerEndPartCfgVariations 19 assets (13 TrafficFeedbackUnit, 5 RacerObject, 1 none); TrailerType once (98460 "Invisible Parade Head" TrainDynamic); Stiffness 7 assets (0×5, 0.5, 0.85; 6 TrafficFeedbackUnit + asset 37502 DetachedElement); 16 unique-cfg count.
- **(b) Where the parts stand.** Part actor builder **`0x1437f75b0`** (vtable slots `0x14572b800` via wrappers `0x1437f70e0`/`0x1437f70f0`): gets Trailer `r1 = 0x14c5485b0(asset)` at `0x1437f7635`; returns if config/asset null, `TrailerType == 2` (`0x1437f76db`) or `TrailerCount <= 0` (`0x1437f76e9`). Loops 0..count−1 (`0x1437f7707..0x1437f7d98`); first previous model = body model at `q[actor+8]+0x88` (`0x1437f7670..0x1437f76b2`), previous pos/yaw = vehicle's (`+0x9c`/`+0xa8` or component `0x143761310`); after each part previous = new part's. **`0x1437f7260`**: scale `xmm6 = f[0x14337e220(q[actor+8], ...)]` at `0x1437f72bc`. Coach (type 0): node `0x151431830(session+0xf0, 0)` (`0x1437f7317`); **`trailer_front`** on new part model via `0x14339c7a0` at `0x1437f73a8` (offset `(f[r4+8], f[r4+0x10])×scale`, default `(0, +scale)`); **`vehicle_back`** on previous/vehicle model via `0x14339c7a0` at `0x1437f7405` (offset ×scale, default `(−scale, 0)`); block `r3+0x20 = {Stiffness @+0x48, vehicle_back, trailer_front}` (`0x1437f7423..0x1437f744c`), guards `0x1437f7461..0x1437f7489`, call **`0x1404eb870(r3+0xc, r3+8, r3+0x20, prevPos, prevYaw, 1)`** at `0x1437f74b1`: part yaw = prev yaw, pos = prevPos + R(yaw)·(vehicle_back − trailer_front) — **first part on vehicle's `vehicle_back`, each next on previous part's `vehicle_back` via its own `trailer_front`**. Types 1/2: fixed 1.0 stiffness via `0x1404ebd70(r2, &1.0, prevPos, prevYaw)` at `0x1437f7346` (`0x1437f731c vmovss 1`). Related traffic-config loader `0x143c47540` (sub `0x143c4fab0` at `0x143c47b1f`) reads `trailer_front` (`0x143c4fd79`) and `vehicle_back` (`0x143c4fdd3`) to orient bounds.
  - **confirmed 2026-12-27** (checks, read again in the installed exe): place = place of the one before + turned by its yaw (`vehicle_back` - `trailer_front`), both times the size of the vehicle, x and z only (`0x1404eb8d1..0x1404eb95f`).
  - **WRONG, 2026-12-27: "`trailer_front` default (0, +scale)".** It is (+scale, 0) in (x, z), as in 1800 (`0x1437f73b6..0x1437f73d2`: x = scale, z = scale * 0). With the noted one a wagon without that dummy would stand beside the road.
  - **Left out: the z of `trailer_front` becomes 0 always** (`0x1437f7451..0x1437f745e`). The signs of x are not mended here, unlike in 1800. **[Job 243, confirmed 2026-12-31: rest formula `pos = prevPos + R(yaw)·(vehicle_back − trailer_front)` at `0x1404eb954/5f`; default `trailer_front` (+scale,0), `vehicle_back` (−scale,0); DetachedElement Trailer reader `0x14ce102c0` fields +0 HasTrailer/+8 ModelPath/+0x10 Stiffness; see `docs/shared/fixes/assets-and-packages.md` Job 243 (chariot wagon asset 37502, dummies `vehicle_back`/`trailer_front`, record +0x4c4/+0x4f8/+0x4c8).]**
- **(c) Which variation.** `0x1437f75b0` (`0x1437f77aa..0x1437f77f7`): both vectors empty -> empty; middle empty OR (end present and last index `v13 == TrailerCount−1`) -> **`0x143850440(seed, out, config+0x30)`** (End); else **`0x143850440(seed, out, config+0x18)`** (Middle). `0x143850440`: sums int `RelativeProbability` at element+8; total <= 0 -> empty (`0x146be21c8`); RNG via `0x1404587e0` -> `0x1482f2e10(&state, i[q[seed]], ...)` at `0x143850654`; roll = 1 if total == 1 else `((rand32*total)>>32)+1` (`0x143850776`); cumulative scan from `0x1438507a4`, winner copied by `0x1493d0880` at `0x143850818`. **Weighted chance by RelativeProbability, not by number/index.**
  - **confirmed 2026-12-27.** **Found besides, PROVEN 2026-12-27:** the chance starts from the number of the vehicle again for each part (`0x1437f773f`, `0x143850654`), so all middle parts of one vehicle get the same variation.
- **(d) Stiffness.** Float `+0x48`, default 0.5, Coach path only. In `0x1404eb870` (same block layout) allowed yaw deviation at follow = `(1−Stiffness)·π + Stiffness·0.08726646 rad` (0.5 -> ~92.5°, 1 -> 5°, 0 -> 180°), pull-back factor 0.8 -> 0.2, correction capped at `(1−Stiffness)·3.8397243 + Stiffness·0.17453292 rad` (0 -> 220°, 1 -> 10°; `0x1404ebb1e..0x1404ebbc9`): **Stiffness in [0,1] is angular rigidity: 1 = tight ±5° behind parent yaw, 0 = free half-turn swing; at rest the part hangs on the vehicle_back/trailer_front line and swings by yaw lag limited to that cone.**
  - **2026-12-27, what was asked:** at rest it does nothing. A part is put down with the last argument 1, and that way (`0x1404eb8be`) never reads the stiffness: it stands in line with the vehicle. The limits given above are right (`0x1404ebb1e..0x1404ebb58`).
