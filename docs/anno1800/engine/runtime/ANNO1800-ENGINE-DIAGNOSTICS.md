# Anno 1800 engine diagnostics: what the original executable can tell us

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Summary](#summary)
- [1. Logging (CLogger) - PROVEN, ACTIVE](#1-logging-clogger---proven-active)
- [2. Assertions, errors, crash handling](#2-assertions-errors-crash-handling)
- [3. File/archive loading diagnostics - PROVEN, ACTIVE](#3-filearchive-loading-diagnostics---proven-active)
- [4. Resource lifetime / session diagnostics - PROVEN, ACTIVE](#4-resource-lifetime--session-diagnostics---proven-active)
- [5. Memory diagnostics - INFERRED](#5-memory-diagnostics---inferred)
- [6. CPU profiling / timing - INFERRED](#6-cpu-profiling--timing---inferred)
- [7. GPU markers / GPU error checks](#7-gpu-markers--gpu-error-checks)
- [8. Visualization modes - INFERRED (strings only)](#8-visualization-modes---inferred-strings-only)
- [9. Console / debug commands / overlays - INFERRED](#9-console--debug-commands--overlays---inferred)
- [10. Config keys (engine.ini, `OneDrive\Documents\Anno 1800\config\engine.ini`)](#10-config-keys-engineini-onedrivedocumentsanno-1800configengineini)
- [DLLs (Bin\Win64)](#dlls-binwin64)
- [Activation map](#activation-map)
- [Useful for our viewer's debugger (suggestions only)](#useful-for-our-viewers-debugger-suggestions-only)
- [11. Migrated findings (from Old docs)](#11-migrated-findings-from-old-docs)
- [Stub files (no facts; superseded/archived pointers only)](#stub-files-no-facts-supersededarchived-pointers-only)
<!-- contents: end -->

Scope: `Anno1800.exe` (Steam, build string in the log: "Anno7 Steam Goldmaster Win64 Release-Static v18.4.1412158"),
its DLLs, the user's `engine.ini`, and the log files the game writes. Read-only RE: Binary Ninja (view_3,
`tools\Anno1800.exe.bndb`, view re-selected before every batch) and Ghidra byte-scan xrefs/disasm (`tools\annore\ghidra\ghidra.ps1`).

Address note: string VAs = file offset + 0x140000A00 (checked: `rdsdk::CLogger::TraceLastError` file 0x504D918 = VA
0x14504E318). Anno 117 findings are in `docs/anno117/engine/ANNO117-ENGINE-DIAGNOSTICS.md` and are not mixed in here.

Labels: PROVEN (read in code or seen in a real game log), INFERRED (reason given), UNKNOWN, NOT PRESENT (evidence given).
Retail state classes: ACTIVE (compiled in and runs in retail), DISABLED (compiled in, gate off in retail),
GATED (reachable only through a named ini key / switch / file), STRIPPED (string/stub only).

## Summary

| System | Location | Activation | Reachable in normal play? | Label |
|---|---|---|---|---|
| CLogger file log | ctor 0x14006C010, write 0x14006C490 (372 callers), TraceLastError 0x14006D710 (107 callers) | always; level/category filter in logger object (+0x28 mask, +0x94 level, default 7) | YES - ACTIVE (log files exist) | PROVEN |
| Severity levels (syslog 8) | table 0x145E64870 -> strings 0x14504E208..0x14504E278 | per call | NOTICE, ERROR seen in logs | PROVEN |
| OutputDebugString | IAT 0x159A44860/68 | only CRT and ThreadSafeQueue semaphore failure (0x14FA39EA0) | not used by CLogger | PROVEN |
| Graphics-debugger detection | 0x141D21A80, 0x141D457B0 | module present: renderdoc / PIX / Nsight / shim | only when such a tool is injected | PROVEN |
| RenderDoc load | ini `LoadRenderDocDLL` (string 0x1450FF6E0, read in 0x140A6F7A0) | engine.ini, user value false | GATED | PROVEN key / INFERRED effect |
| NVIDIA Aftermath crash report | 0x141C72F00 (`rd3d::CAftermath::CreateCrashReport`), caller 0x141CD1130 (Present failed) | only after DXGI Present failure and only if an Aftermath object exists | effectively NO - no Initialize/CreateContext import | PROVEN path / INFERRED inert |
| D3D12 breadcrumbs report | `rd3d::CBreadcrumbBuffer12::Report` 0x141D38060 via thunk 0x141D42260 (vtable 0x1451F3F80) | device+0x9500 non-null | UNKNOWN (no log line seen) | PROVEN gate / UNKNOWN state |
| D3D12 debug layer | no `D3D12GetDebugInterface` import or string | - | QueryInterface for ID3D12DebugCommandList1 fails in every log | NOT PRESENT (enable path) / PROVEN (probe) |
| RT format check | `rd3d::CEffectFilePass12::DebugCheckRenderTargetFormat` 0x141D4D2A0, called unconditionally at 0x141D4B5B7 | always | YES - ACTIVE | PROVEN |
| Minidump + UplayCrashReporter | `m_takeMinidump` reflected at 0x144042A80; Minidump::PrepareForWrite strings | crash path | UplayCrashReporter.exe not shipped in Bin\Win64 | INFERRED |
| Failure / test-data highlighting | engine.ini `Debugging` section, reader 0x140A6F7A0 | `EnableFailureHighlighting`, `EnableTestDataHighlighting` (false) | GATED | PROVEN key / UNKNOWN effect |
| DebugInfoServer | engine.ini `DebugInfoServerPort`=1800, `DebugInfoServerName` | config | UNKNOWN | UNKNOWN |
| Network (Storm) debug logs | `EnableDebugLogs` bool at settings+0x145, reader 0x140115B90; `rdnet::CStormLogger::OnLog` | network ini section | GATED | PROVEN key |
| Overdraw / debug-view shaders | `RTT_OVERDRAW`, `cbOverdraw`, `psOverdraw`, `cOverdrawVisualize`, `cDebugView`, `cbDebugPostEffect`, `cDebugTex`, "Transparent Debug" | UNKNOWN | UNKNOWN | INFERRED (strings) |
| ImGui | only render-graph name `imGuiSelectedTextureInUI` (sub_141C398E0); 1 imgui string in whole exe | - | NO | STRIPPED (INFERRED) |
| Cheat / debug overlay + TextSource debug commands | `DebugToggleCheatOverlay` key binding, ~100 `TextSources...Debug*` commands, `CDebugRenderManager` | input binding / Python-Lua text sources | UNKNOWN | INFERRED |
| Assert dialog | `SetEnableShowAssertDialog` refs 0x141221D8F, 0x1416B4D51 | UNKNOWN | UNKNOWN | UNKNOWN |
| Benchmark CSV | Documents\Anno 1800\benchmarks\*.csv | benchmark mode | YES (file exists) | PROVEN (output) |
| Memory stats | strings `MemoryPrivateUsage`, `VideoDedicatedVideoMemory`, `UseMemoryLimits`, `MemoryLimitsConfig` | UNKNOWN | UNKNOWN | INFERRED |
| PIX event markers (BeginEvent) | no WinPixEventRuntime.dll shipped, no PIX import | - | NO | NOT PRESENT (import/DLL) |
| CPU profiler | `ToggleGearPerfProfiler`, `ToggleProfiling` (sound), `startProfileStream` | debug text sources | UNKNOWN | INFERRED |

## 1. Logging (CLogger) - PROVEN, ACTIVE

- Source file: `D:\Projects\Anno7\Source\Components\RDSdk\Debugger\Logger.cpp` (0x14504E338).
- Constructor `sub_14006C010` (callers 0x1405237FC, 0x141F769F0): names the object "CLogger", sets `[+0x40]=0x46`,
  `[+0x94]=7` (level threshold = DEBUG index), category mask `[+0x28]=0x0FFFFFFFFFFFFFFF`, builds the path from
  `u"Logs"` (0x14504E290) and `u"LOGFILE"` (0x14504E2A8) via `sub_1400797B0`.
- Writer `sub_14006C490` (372 call sites, byte scan): tests the category mask (+0x28/+0x30) and level (+0x94/+0x98),
  stamps `strftime("%H:%M:%S")`, looks up the level name in table 0x145E64870 and formats `"[{}][{}][{}] {}"`
  (0x14504E2E0) / `"[{}][{}][{}] {}: {}"` (0x14504E2C8) = `[time][thread id][LEVEL] func: msg`.
- `rdsdk::CLogger::TraceLastError` `sub_14006D710` (107 callers): `"{} failed with error {}\n"` + Win32 message.
- Levels (syslog order, 0..7): EMERGENCY, ALERT, CRITICAL, ERROR, WARNING, NOTICE, INFO, DEBUG.
- Output: file only. `OutputDebugStringA/W` are referenced only at 0x14FA39F99/0x14FA39FA3 (semaphore creation failure in a
  "ThreadSafeQueue" ctor) and in CRT code 0x159A295B0; none from the logger.
- Live proof: `OneDrive\Documents\Anno 1800\log\Anno1800_LOGFILE_<machine>_<date>.log` (and `Anno1800.real_LOGFILE_...`,
  the same writer when the exe was launched under that module name). Format matches exactly, e.g.
  `[17:28:05][33548][   NOTICE] rd3d::CDevice3D12::CreateDevice: Created DirectX12 device ...`.
  Two recent logs: 961 NOTICE, 84 ERROR, no WARNING/INFO/DEBUG lines.
- Module prefixes seen: rd3d (render), rdgs (game session), rdgc (client), rdsdk, rdto (ToolOne data), rdnet, rdui, rdps.
  Most frequent: `rd3d::CSession::ProcessResource` (528), `rd3d::CSession::LoadIsland` (264), `TraceLastError` (73).
- Category mask semantics and whether INFO/DEBUG calls exist: UNKNOWN (threshold 7 should let them through; none observed).

## 2. Assertions, errors, crash handling

- Present failure handler `sub_141CD1130`: writes `u"Present failed.\n"`, then either calls Aftermath
  `sub_141C72F00` (if `[this+0x78]` != 0) or walks 4 device lists via vfunc +0x270, then shows a message box
  `"DirectX Error" / "An unexpected DirectX error occurred."` - PROVEN.
- Aftermath `sub_141C72F00` (`Aftermath.cpp`, 0x1451E9360): returns immediately if `arg1[1]` is null; otherwise builds
  "Aftermath status report:", per-context state strings, device status and page-fault info (VA, heap, format). Imports
  only `GFSDK_Aftermath_GetData/GetDeviceStatus/GetPageFaultInformation` (IAT 0x1462943C0..D0); no `DX12_Initialize` or
  `CreateContextHandle` import or string in the exe -> contexts can not be created, so the report is INFERRED inert.
  `GFSDK_Aftermath_Lib.x64.dll` is shipped and statically imported.
- Minidump/crash reporter (Ubisoft lib): "Minidump::PrepareForWrite: Writing minidump to %s", `minidumppath`,
  `minidumpflags`, `m_takeMinidump` (reflection at 0x144042A80), `UplayCrashReporter.exe -ucr_report_filename %s -ucr_hash %s`.
  `dbghelp.dll`/`dbgcore.dll` shipped. `UplayCrashReporter.exe` not in Bin\Win64; install `logs\client_crash_reporter.txt`
  is empty. INFERRED: compiled in, reporting path cannot launch.
- `CrashAnalyzerInterface::AnalyzePrologue: Quitting analysis ... debugger is present` - IsDebuggerPresent IAT 0x159A44798
  referenced only from 0x159A295B0; INFERRED.
- Assert dialog: `SetEnableShowAssertDialog` (0x14515A9E0) refs in 0x14120DFB0 and 0x1416B4840 (text-source binding
  tables). Assert macro output: UNKNOWN. OpenSSL `assertion failed:` strings are library code, not engine.

## 3. File/archive loading diagnostics - PROVEN, ACTIVE

Logged via `TraceLastError`: `Failed to open file data/shaders/fx/terrain_tundra.fx failed with error 3` (seen in log);
`rd3d::CShaderManager::InitDirectories` prints effect root and precompiled shader path; `rdto::CToolOneDataLoader::FinalizeLoad`.

## 4. Resource lifetime / session diagnostics - PROVEN, ACTIVE

Log lines from `rd3d::CSession::ProcessResource`, `rd3d::CSession::LoadIsland`, `rd3d::CSession::DoFinalizeLoading`,
`rdgs::CSessionLoaderJob::{StartLoading,Execute,PublishSession}`, `rd3d::CRenderInterface::ProcessSessionCreate(Terrain)`,
`rd3d::CTexture12::CreateViews`, `rd3d::CSessionManager::CreateSession`.

## 5. Memory diagnostics - INFERRED

Strings `TotalMemory:`, `MemoryPrivateUsage`, `MemoryWorkingSet`, `VideoDedicatedVideoMemory`, `SetMemoryDebugBreakContext`,
`SetMemoryDebugBreakType`, `UseMemoryLimits`, `MemoryLimitsConfig`. Readers not traced: UNKNOWN reachability.

## 6. CPU profiling / timing - INFERRED

`ToggleGearPerfProfiler`, `ToggleCollectDebugTimestamps`, `startProfileStream/stopProfileStream`, `SetUIProfilingSceneNameFilter`,
`Phoenix::Profile`. Benchmark CSV output proven by the file `benchmarks\anno1800_benchmark_dx12_*.csv`.

## 7. GPU markers / GPU error checks

- PIX: no `WinPixEventRuntime.dll` shipped, no PIX import; `WinPixCaptureExperiment.dll` only as a detection string -
  NOT PRESENT as event runtime.
- Tool detection `sub_141D21A80` / `sub_141D457B0` (PROVEN): GetModuleHandle-style checks for `WinPixCaptureExperiment.dll`(1),
  `renderdoc.dll`(2), `Nvda.Graphics.Interception.dll`/`nvperfapi64.dll`(4), `shimd3d64.dll`/`shimd3d12_64.dll`(5).
- Debug layer: every command list logs `rd3d::CCommandList12::Create: Failed querying ID3D12DebugCommandList1!` (21x per run) -
  the probe runs, the layer is never enabled (no `D3D12GetDebugInterface`, no `EnableDRED`/`GPUValidation` key in 1800).
- `rd3d::CBreadcrumbBuffer12::Report` (`BreadcrumbBuffer12.cpp`): thunk 0x141D42260 = `if (device[0x9500]) Report()`.
- `DebugCheckRenderTargetFormat` 0x141D4D2A0: called unconditionally from 0x141D4B4B0 after binding the pass.

## 8. Visualization modes - INFERRED (strings only)

Render: `RTT_OVERDRAW`, `cbOverdraw`/`psOverdraw`/`cOverdrawVisualize`, `cDebugView`, `cbDebugPostEffect`, `cDebugTex`,
"Transparent Debug", `imGuiSelectedTextureInUI`. Gameplay: `ToggleRiverDebugDraw`, `SetToggleGridDebugDraw`,
`ToggleLOSDebugView`, `ToggleAttackDebugView`, `SetEnableDebugDrawPicking`, `SetToggleDebugVisualization`,
feedback `SetDebugRenderMode`. Underwater builder debug view 0x141EC1E80 (obj+0x1E0 bit 0; from earlier work).

## 9. Console / debug commands / overlays - INFERRED

`DebugToggleCheatOverlay`, `DebugToggleCheatOverlayAlternative`, `DebugCheatOverlayFavouritesToggle`, `DebugToggleHideUI`
in the embedded default key-binding JSON (0x1454D3050 region); `ToggleInGameDebugCheatPage`, `ToggleDebugUI`,
`CDebugRenderManagerTextSource`, `ExecuteDebugCommand`, `ConsoleDebug`. Gate: UNKNOWN. ImGui: only one string -> STRIPPED (INFERRED).

## 10. Config keys (engine.ini, `OneDrive\Documents\Anno 1800\config\engine.ini`)

| Key | Section | Reader | User value |
|---|---|---|---|
| LoadRenderDocDLL | root | 0x140A6F7A0 (ref 0x140A6F8BD) | false |
| EnableFailureHighlighting, FailureConfigFileName, FailureTextureFileName | Debugging | 0x140A6F7A0 (ref 0x140A701F9 for "Debugging") | false, data/graphics/effects/failure/... |
| EnableTestDataHighlighting, TestData* | Debugging | same | false |
| EnableFindHardcodedStringMode, GetTextsFromToolOne | Debugging | same | false |
| DebugInfoServerPort / DebugInfoServerName | Debugging | same | 1800 / "Anno 7" |
| PauseCallInThreadDuringLoading, DisableInputWhenClientIsNotFocused | Debugging | same | true / false |
| EnableDebugLogs (+ OutputFilePath, BufferSize, FlushBufferPeriodMS) | network/Storm | 0x140115B90 (field +0x145) | not in user ini |

No command-line switch for diagnostics found (`-debug` at file 0x4EFDDA8 belongs to the speech-to-text library).

## DLLs (Bin\Win64)

| DLL | Diagnostic? | Loaded by exe |
|---|---|---|
| GFSDK_Aftermath_Lib.x64.dll | yes (NVIDIA Aftermath) | static import (3 Get* functions only) |
| dbghelp.dll, dbgcore.dll | yes (minidump) | `MiniDumpWriteDump` string; INFERRED dynamic |
| amd_ags_x64.dll | GPU vendor services | yes; log "Failed initializing AMD GPU Services (return code 6)" |
| d3dcompiler_47, dxcompiler, dxil | shader compile | - |
| others (bink, cef, python35, steam, upc) | no | - |

No WinPixEventRuntime, no RenderDoc, no crash reporter exe shipped.

## Activation map

| Diagnostic | Gate | Who sets it | Retail state |
|---|---|---|---|
| CLogger file | category mask +0x28, level +0x94 | ctor 0x14006C010 (mask all, level 7) | ACTIVE |
| TraceLastError | none | - | ACTIVE |
| RT format check | none | - | ACTIVE |
| Breadcrumb report | device+0x9500 != 0 | UNKNOWN | UNKNOWN |
| Aftermath report | Present failure + `[this+0x78]` + context handles | no init import | DISABLED (INFERRED) |
| RenderDoc | `LoadRenderDocDLL` | engine.ini | GATED, off |
| Failure/test-data highlight | `EnableFailureHighlighting` / `EnableTestDataHighlighting` | engine.ini | GATED, off |
| Storm debug logs | `EnableDebugLogs` (+0x145) | network config | GATED, off |
| Debug layer | none (never enabled) | - | NOT PRESENT |
| PIX events | - | - | NOT PRESENT |
| ImGui | - | - | STRIPPED (INFERRED) |
| Cheat overlay / debug text sources | UNKNOWN | UNKNOWN | UNKNOWN |

## Useful for our viewer's debugger (suggestions only)

- Mirror the CLogger line format `[HH:MM:SS][tid][   LEVEL] module::Class::Func: msg` and the 8 syslog levels, so our
  log can be diffed against `Anno1800_LOGFILE_*.log`.
- Mirror the engine's own failure messages: `TraceLastError` "{} failed with error {}", `CSession::ProcessResource`
  / `LoadIsland` lines, `CShaderManager::InitDirectories` paths - compare resource order with a real game log.
- Port the `DebugCheckRenderTargetFormat` idea as a check (format of bound RT vs pass expectation), with the engine's name.
- Overdraw / `cDebugView` visualization exist as shader constants in the shipped .fxo; can be driven once their
  shader bindings are traced (not yet).
- Graphics-tool detection list (renderdoc/PIX/Nsight) explains behaviour differences under capture tools.

## 11. Migrated findings (from Old docs)

Facts carried over from the Old docs migration (extract batches 10-47), with their evidence labels and src citations kept. Old docs are leads (AGENTS.md 3). Overlaps with sections 1-10: CLogger (sec 1), engine.ini Debugging keys (sec 10), RenderDoc/tool detection (sec 7), session/load log lines (sec 4) - the lines below add the old-doc sources and extra detail.

> Conflicting leads (from Old docs): the old docs give the engine log folder as `%USERPROFILE%\Documents\Anno 1800\log\`; this doc (sec 1, 10) states `OneDrive\Documents\Anno 1800\...`. The doc statement is kept; both are the user Documents folder (OneDrive redirection is INFERRED).

<!-- from extract batch-10 -->
### 11. Engine log run-time order
- Engine log (build Anno7 Steam Goldmaster Win64 Release-Static v18.4.1412158.165273, %USERPROFILE%\Documents\Anno 1800\log\Anno1800_LOGFILE_<machine>_<date>.log): CGameClient::Run → engine.ini missing ×2 → COutputWindow::Create → CDevice3D11::Create → CShaderManager::InitDirectories (0x141e9a040) → CSessionManager::CreateSession -1:'Default' → CToolOneDataLoader::FinalizeLoad → InitializeTextAndAudioLanguage → BeginFrame essentials gate → Startup Complete (A) → ProcessSessionCreate ×6 + StartLoading ×6 → Execute Creating new session .a7t → CreateRandomMapInternal ×5 → ProcessSessionCreateTerrain ×5 → CSession::LoadIsland ×210 → ProcessResource ×210 → DoFinalizeLoading ×5 → PublishSession ×6 — [PROVEN] (log data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1123
- Sessions: Worldmap 180039, SouthAmerica 180025, SunkenTreasures 110934 (moderate_c_01.a7t), Arctic 180045, African 112132 (colony02_01.a7t), Europe 180023 (colony_03_sp.a7t) — [PROVEN] (log data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1127-1130
- DX12 run: engine.ini RenderEngine.DeviceType="DX12", CDevice3D12::CreateDevice 12.0; CTexture12::CreateViews failure = skipped draw for missing texture; pso_cache.xml (<CachedPSOs><PSO><Hash><LastUsage><Size><Data>), .fxo cache key = three 32-hex hashes; placeholder data/dev/graphics/placeholder/placeholder.{ifo,cfg,bfg} absent — [PROVEN] (log data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1137-1145
### 11. ETW file-IO trace (2026-11-03)
- Trace: file.db at +1.873 s before any archive; all 39 archives opened +4.273…+4.276 s in numeric order; benchmark.rda +4.996 s; shader probes +6.8…+10.8 s; savegame .a7s at +98.6 s — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1165-1167
- file.db read 282/282 page-aligned = 2 × size (1,178,374,416 B); archives buffered unaligned 16,384 B reads (data3 131,072), not mapped, re-opened (data18 95 times); per-archive reads data33 12,461/204,117,979 B, data21 5,637, data3 751, data27 4,419, data25 2,081, data18 1,757, data29, data24, data22, data19, ru_ru0, data0, data5; loose probes all miss (5,206 .rdm, 3,896 .dds, 2,077 .fc, 1 .fx, 29 .bnk, 33 .py) — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1167-1182
- ETW parsing method: Create opcode 64 / Read opcode 67 columns; size is cols[-3]; join by (PID, FileObject); do not drop on Close; register every handle — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1151-1160


<!-- from extract batch-15 -->

### 11. rdsdk::CLogger
- Source Logger.cpp (path string 0x14504e338); other loggers: rdsdk::EALLog (forwards into CLogger), rdnet Storm logger 0x1447a0b60, spdlog in UBISDK; `data/console` is a data mount path, not a log — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:837
- Emit 0x14006c490; format 0x14504e2c8 `[{}][{}][{}] {}: {}` when record line >= 0 else 0x14504e2e0 `[{}][{}][{}] {}` (branch on [RDI+0xb0]); time strftime "%H:%M:%S" (string 0x14504e2b8, call 0x1443f4b08); thread id decimal; level label right-aligned 9 chars; source = record+0xa0; shape `[HH:MM:SS][tid][level:9] module::Class::Method: message\n`, LF only, no BOM; 6,186 real log lines match — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:842
- Level table 0x145e64870 stride 8: EMERGENCY…DEBUG (0..7), strings 0x14504e208..0x14504e278; filter drops level > logger+0x94; ctor 0x14006c010 sets 7, initialiser 0x1400e20d0 sets 6; no runtime setter found — [PROVEN / setter NOT FOUND] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:861
- Correction: "INFO and DEBUG pass the gate with +0x94=6" wrong — DEBUG (7) filtered — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1603
- Channels: 64-bit mask; include +0x28 = 0x0FFFFFFFFFFFFFFF, exclude +0x30 = 0 → all on; bits 0,7,8,27–32 owners observed; others OPEN; strings after vtable are a named-logger registry, not channels — [PROVEN / owners OPEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:872
- Record fields +0x98 level, +0xa0 source, +0xa8 source path (not printed), +0xb0 line (not printed) — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:880
- Sinks +0x40: bit0 file (WriteFile), bit1 OutputDebugStringA, bit2 disables flush, bit3 stdout, bit5 listener, bit6 never tested; default 0x46/0x66, live 0x47/0x67; listener list +0xb8 cap 1024; CRITICAL_SECTION +0xf8 — [PROVEN / bit6 OPEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:895
- Object 0x100 B, vtable 0x14504e700; singleton DAT_1462bc1a8 written at 0x141f76bdf/0x141f77334 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:911
- File name built by 0x1400797b0: folder + exe stem + "_LOGFILE_" + computer name + "_%04d-%02d-%02d-%02d-%02d-%02d" + ".log"; folder = Documents\Anno 1800\log (known-folder identity INFERRED); ctor default L"Logs" is pre-init only — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:917
- TraceLastError 0x14006d710 (Logger.cpp line 546, level 3, channel 0x100): FormatMessageA, "{} failed with error {}\n" 0x14504e2f8; writes CR LF LF — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:931
- FUN_142046a60 builds 23 content roots (data/dm, dlc01..12, cdlc04..09, cdlc14, eoy21, gamemodes, console) at param_1+0x138 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:938
- rdnet log patterns table FUN_1447a0b60 ("file:", ".log", date patterns, "socket:", "console:"); live pattern OPEN — [PROVEN strings / OPEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:940
- Viewer DebugLog mapping guidance: keep line shape, one file per run, never print file/line; viewer attribution prefixes are fiction — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:952
- Channel test instruction range 0x14006c4e1-0x14006c4ec (enabled = (include & ch) != 0 && (exclude & ch) == 0); bit 32 0x100000000 owner 0x40c00000 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:873-878
- Level-name pointer table slots 0x145e64878..0x145e648a8 (CRITICAL..DEBUG) — [PROVEN] [CONFLICTING: the level-table line above puts index 0 EMERGENCY at 0x145e64870 stride 8, which would make 0x145e64878 ALERT and CRITICAL 0x145e64880; recheck in the exe] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:862-864
- Log flush IAT slots FlushViewOfFile 0x144ec9510, FlushFileBuffers 0x144ec9538 — [PROVEN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:898
- Invalid "81 7a 08" scan (152 sites, e.g. 0x143b58260) must not be quoted — [PROVEN (withdrawn)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1050

### 11. engine.ini debug switches and failure highlighting
- engine.ini (engine-written, JSON) Debugging block keys: EnableFailureHighlighting, FailureConfigFileName data/graphics/effects/failure/failure_config.cfg, FailureTextureFileName, EnableTestDataHighlighting, TestData*, TestDataConfigColor 0xFF00FFFF, EnableFindHardcodedStringMode, GetTextsFromToolOne, DebugInfoServerPort 1800, DebugInfoServerName, PauseCallInThreadDuringLoading, DisableInputWhenClientIsNotFocused; readers UNKNOWN; DebugInfoServer NOT FOUND in exe — [LEAD values / UNKNOWN readers] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:966
- Shipped failure assets: failure_config.bfg/.cfg/.ifo, failure_mesh.rdm, failure_texture_0..4.dds (ini names .png); failure_config.cfg ShaderID 8, VertexFormat P4h_N4b_G4b_B4b_T2h, centre (0,0.75,0) extent 0.75 — [PROVEN (game data)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:979
- Which pass renders it, which slice is bound, marker transform, engine trigger — UNKNOWN; viewer FailureMarkers.cs diagnostic verified on colony01_m_09 — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:990


<!-- from extract batch-17 -->
### 11. Command stream / sequencer (PROMPT-SEQUENCER-READER)
- rd3d::CMessageQueue 0x88 B, vtable 0x1451f1a60 (RenderEngine/Common/MessageQueue.cpp); slots +0x30 begin 0x141c36620, +0x38 append 0x141c36680, +0x40 submit 0x141c366e0 — [PROVEN per old doc] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:70-78
- Frame thread (slot 0) drains in FUN_141c45f30, jump table 0x141c53648 opcodes 0..0x152 -> rd3d::CRenderInterface::Process*; island loader posts from slot 9; FIFO per queue — [PROVEN per old doc] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:80-83
- Opcode 0x81 session-create-terrain (FUN_140288620) payload 3 x u32 WorldSizeX, WorldSizeY, sessionObjectId (reads 141c4b66f/141c4b665/141c4b65b); 0x76 regrow/tree (rdgs::CRegrowManager::CutTree 0x1408d59c0); see READER-COMMAND-STREAM.md — [PROVEN per old doc] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:85-89
- FUN_1411762d0 order: FUN_1402877a0 get object -> FUN_140288620 terrain create -> FUN_1411763e0 document hand-off -> thunk_FUN_14f8ed6a0 submit (PROVEN partial order) — [PROVEN per old doc] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:112-123
- Falsified: ProcessSessionCreateTerrain 0x141c63620 DATA ref is PE exception table (RUNTIME_FUNCTION #74,578/279,568, RVA 0x19a52000; UNWIND_INFO 0x145b02778); 0x159b2c7d4 is same table; FUN_1411762d0 not a scheduler (0x10D bytes) — [NOT PRESENT] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:97-108
- FUN_140288620 (250 B) also called from property setter FUN_140288470; FUN_1403664f0 (868 B) single caller — [LEAD (old doc, unconfirmed)] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:125-127
- Open: what drives FUN_1411762d0 (single caller FUN_14072f8c0, 3 callers in 0x14072xxxx layer beside gamedata reader FUN_14072f230); FUN_1400ea2a0 -> FUN_1402a84a0(*(lVar4+0x40),5) conditional job choice — [UNKNOWN] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:131-137
- Function naming: 9,415 log strings name 5,121 functions; RTTI obfuscated to four-letter codes; ~430 MB PE — [LEAD (old doc, unconfirmed)] — src: Old docs/.../PROMPT-GHIDRA-TOOLING-REVIEW.md:82-83
- Ghidra tooling review prompt (tools/annore ghidra.ps1/ghidra_cli.py/ghidra_session.py, failure modes: writers mistaken for readers, decompiler narrative, stub project copies) — tooling, no engine facts; rest skipped as prompt text — [LEAD (old doc, unconfirmed)] — src: Old docs/.../PROMPT-GHIDRA-TOOLING-REVIEW.md:24-103
### 11. Ghidra workflow notes (GHIDRA-WORKFLOW) — tooling, superseded by Binary Ninja (AGENTS.md 7)
- ghproj_isl incomplete (213,155 functions, 258,297 instructions); full ghproj: FUNCTIONS_TOTAL 272,473, SYMBOLS 342,095, DEFINED_STRINGS 67,511, INSTRUCTIONS 37,889,831 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/GHIDRA-WORKFLOW.md:71-95
- Exe has 28,122 ".?AV" strings that are short IDs (.?AVBAB ...), not MSVC names; RecoverClassesFromRTTIScript: "This program does not contain RTTI" — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/GHIDRA-WORKFLOW.md:115-127
- CDevice3D12::CreateDevice calls D3D12CreateDevice(adapter, 0xC000 (FL 12.0), &DAT_1451f5840, ...) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/GHIDRA-WORKFLOW.md:99-102,132
- CRenderEngine::Create: default.xml vs extended.xml on (bVar1 & 2), FUN_140051850 then FUN_141c35170 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/GHIDRA-WORKFLOW.md:104-113
- Engine-config keys present in exe by byte scan (ascii/utf16 counts): VSYNC, QualitySetting, Anti-Aliasing, SMAA, ViewDistance, ScreenXSize, FullscreenType, RefreshRate, Gamma, LightBoundToCamera, FSRUpscaling, FeedbackQualityLevel, DisableTMMU, EnableAnimationPruning, EnablePropLoading, DeviceType, PreferLocalFiles, InitFileVersion, DebugInfoServerName; IslandBaseTexture is UTF-16 only; partial strings file must not be used for NOT FOUND — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/GHIDRA-WORKFLOW.md:146-175
- CSessionTerrain height/tint/grit/slush textures and vegetate mask; CTerrainIsland::SerializeBinary fields incl. Deltas/Downsampled/QuantBits/ScaleFactor (claimed recovered, no addresses) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/GHIDRA-WORKFLOW.md:140-141
- Ghidra headless option notes (analyzeHeadless, -analysisTimeoutPerFile seconds) — tooling only, skipped as non-engine — src: Old docs/.../testings/GHIDRA-WORKFLOW.md:8-69


<!-- from extract batch-19 -->
### 11. Viewer log/debug surface (2026-11-06)
- Engine-format log line `[HH:MM:SS][threadId][LEVEL] module::Class::Method:` with 8 severities; viewer emits only its own CIslandViewer::Load/Render/Configure/Input classes — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:98-112
- Run folder %LOCALAPPDATA%\IslandEditor\log\runs\<session>\ with events.jsonl, run.json, summary.json; omission codes RO-WATER, RO-SHADOW, RO-ATMOSPHERE, RO-TINT, NF-TINT; per-key cap 3 with collapse footer; Log.Time/Defaulted/Metric/Check/Output — [LEAD (viewer design)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:16-50
- --debug-device: D3D12 debug layer cannot create a device on RTX 4090/current driver (DXGI_ERROR_DEVICE_RESET), exits 2 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:44-47
- Near grid honours 600,000 vertex budget (597,529 vertices) — [LEAD (old doc, unconfirmed); budget source not cited] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:29-30
- Diagnostic tools: --probe, --trace-reader (ReaderTrace), --dump-props, --dump-tint, --dump-lut, --stream-*, --failure-markers (draws engine failure_config.cfg mesh), --bake-edge, --software, --debug-views — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:57-91,259-271
- RenderProvenance BeginScene/WriteReport had 0 call sites; DiagnosticsLog/StreamingLog Core-only — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:155-162
- Open then: GPU timestamps, frame snapshot, pick, RenderDoc — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:51-52
- Timing: material arrays resample 3687 ms, arrays+upload 1183 ms; tint atlas 27 s on a 384 WS run — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:148-151
- Diagnostic ISLAND_ORBIT_CAPTURE="<prefix>;<frames>;<deg>"; --debug-device orbit capture once exited silently (not reproduced) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-NEXT-CHAT-2026-11-07.md:23,39
- Skipped: proposal/question sections (sec 4-5) as non-decoding — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DEBUGGER-AUDIT.md:172-255


<!-- from extract batch-24 -->

### 11. engine.ini Debugging block
- engine.ini (engine-written, Documents\Anno 1800\config): Debugging keys EnableFailureHighlighting, FailureConfigFileName data/graphics/effects/failure/failure_config.cfg, FailureTextureFileName .../failure_texture.png, EnableTestDataHighlighting, TestDataTextureFileName, TestDataConfigFileName, TestDataConfigColor 4278255615 (0xFF00FFFF), EnableFindHardcodedStringMode, GetTextsFromToolOne, DebugInfoServerPort 1800, DebugInfoServerName "Anno 7", PauseCallInThreadDuringLoading, DisableInputWhenClientIsNotFocused; Window and Capture blocks — [PROVEN (old doc, user file)] — src: Old docs/E/ENGINE-DEBUGGING.md:16-51
- Readers for these switches in exe UNKNOWN; DebugInfoServer string NOT FOUND — [UNKNOWN / NOT FOUND] — src: Old docs/E/ENGINE-DEBUGGING.md:55-65,267
- failure_config.cfg: ConfigType MAIN, RenderPropertyFlags 131968, Center (0,0.75,0), Extent 0.75, Radius 1.299038, ShaderID 8, VertexFormat P4h_N4b_G4b_B4b_T2h, cModelDiffTex failure_texture.png, cAlphaRef 0.5, etc.; mesh 24 verts/12 tris; shipped texture is _0..4.dds — [PROVEN (old doc, game data)] — src: Old docs/E/ENGINE-DEBUGGING.md:88-114,284
- Which pass renders ShaderID 8, which failure texture bound, transform: UNKNOWN — [UNKNOWN] — src: Old docs/E/ENGINE-DEBUGGING.md:303-304
- .cfg closes containers with named tags (</Config>) vs .prp bare </> — [PROVEN (old doc, game data)] — src: Old docs/E/ENGINE-DEBUGGING.md:289-292

### 11. rdsdk::CLogger
- ctor 0x14006c010 ("CLogger", L"Logs", L"LOGFILE"); vtable 0x14504e700 (slot0 0x14006c2c0 dtor, slot3 0x14006c410 flag setter); line formatter 0x14006c490; TraceLastError 0x14006d710 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-DEBUGGING.md:120-125
- Format literals "[{}][{}][{}] {}: {}" 0x14504e2c8 (19), "[{}][{}][{}] {}" 0x14504e2e0 (15, +0xb0<0 path), "%H:%M:%S" (address quoted 0x144f4b08 — likely truncated) ; overlap trap when dumping from 0x14504e2d0 — [PROVEN (old doc); time-string address suspect typo] — src: Old docs/E/ENGINE-DEBUGGING.md:129-137
- Source = logger+0xa0 (module::Class::Method); no newline appended — [PROVEN (old doc)] — src: Old docs/E/ENGINE-DEBUGGING.md:139-143
- Severity table 0x145e64870 stride 8: EMERGENCY 0x14504e208 ... DEBUG 0x14504e278, 9-char right aligned; index logger+0x98 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-DEBUGGING.md:147-163
- Gate at 0x14006c4f0: logger+0x94 < logger+0x98; initializer 0x1400e20d0 sets +0x94 = 6 (INFO) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-DEBUGGING.md:167-174
- Sinks console: 0x144f45868, file: 0x144f45870; "LOGFILE" 0x14504e2a8; L"Logs" 0x14504e290; real file <Documents>\Anno 1800\log\Anno1800_LOGFILE_<machine>_<stamp>.log; console = OutputDebugStringA (flag 0x2 at logger+0x40); live flag 0x47/0x67 — [PROVEN (old doc); live flag SUSPECT (capture)] — src: Old docs/E/ENGINE-DEBUGGING.md:176-188
- rdnet Storm logger table 0x1447a0b60 owns `_%4d-%02d-%02d.log` (0x144f45888) etc., not CLogger; data/console is one of 23 content roots built by 0x142046a60 — [PROVEN (old doc)] — src: Old docs/E/ENGINE-DEBUGGING.md:190-196
- rdnet Storm logger format strings also include 0x144f458a0 and `-%07d.log` at 0x144f458d0 (not CLogger); dump CLogger format literals from 0x14504e2c0 or earlier to avoid the overlap trap — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-DEBUGGING.md:137,191
- Log channels after vtable: Storm, Phoenix::Databinding ... Phoenix::Libtess — [PROVEN (old doc)] — src: Old docs/E/ENGINE-DEBUGGING.md:200-204
- Observed game log lines (rdgc::CGameClient::Run, rd3d::COutputWindow::Create, rd3d::CDevice3D12::CreateDevice DX12 FL 12.0) — [SUSPECT (capture)] — src: Old docs/E/ENGINE-DEBUGGING.md:208-215


<!-- from extract batch-25 -->
### 11. Engine logger rdsdk::CLogger (src ENGINE-LOGGING.md; progress chatter: none; section 10 viewer-mapping advice kept as viewer-impact)
- Exe analysed: Anno1800.exe 430,808,600 bytes, image base 0x140000000; Ghidra 12.2 project ghproj_anim (272,536 functions), corpus named.c 5,121 named functions — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:12
- rdsdk::CLogger source path D:\Projects\Anno7\Source\Components\RDSdk\Debugger\Logger.cpp string at 0x14504e338 — [PROVEN (old C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:38
- Other "log" subsystems: rdsdk::EALLog (EAL\EALLog.cpp 0x14504e080) forwards into CLogger; rdnet Storm logger (table 0x1447a0b60, logmanager); spdlog in UBISDK layer (0x1450657c0 trace/debug, 0x145065a40); data/console (0x142046a60, 0x1400df2d0) is a data mount path — [PROVEN (old A/C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:42
- Single emit function 0x14006c490; format strings 0x14504e2c8 "[{}][{}][{}] {}: {}" (len 0x13 at 0x14006c674, record has source line) and 0x14504e2e0 "[{}][{}][{}] {}" (len 0xf at 0x14006c961, no source line; selected by 0x14006c593 CMP [RDI+0xb0],0 / 0x14006c59a JL 0x14006c891) — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:56
- Emit args: (1) timestamp via 0x14006c585 CALL 0x1443f4b08 = strftime(buf,0x40,"%H:%M:%S") with time/localtime at 0x14006c553/0x14006c566; (2) thread id GetCurrentThreadId (IAT 0x145e5133c) via FUN_14006e2b0; (3) level label table 0x145e64870[logger+0x98] read at 0x14006c5c1/0x14006c6b1/0x14006c8b2/0x14006c99d; (4) source *(char**)(logger+0xa0); (5) preformatted std::string message (arg 3) — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:66
- Emit appends no newline; messages carry "\n" (e.g. "Starting island loading ('{}')\n" at 0x145201008) — [PROVEN (old A/C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:74
- Line shape "[HH:MM:SS][<tid decimal unpadded>][<level right-aligned 9>] <module::Class::Method>: <message>\n"; "%H:%M:%S" at 0x14504e2b8; local time, date only in file name; all 6,186 lines of 5 shipped sessions match, none uses 4-field form — [PROVEN (old A/B)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:88
- Encoding: no BOM, pure ASCII in observed files; non-ASCII would be UTF-8 (paths converted with MultiByteToWideChar(CP_UTF8) at 0x1400798f6, 0x1400799df) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:108
- Lines end LF only; TraceLastError lines end CR LF LF (FormatMessageA "\r\n" + "\n") — [PROVEN (old B)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:113
- Level label table 0x145e64870 (8 ptrs, 16-byte label slots): 0 EMERGENCY 0x14504e208, 1 ALERT 0x14504e218, 2 CRITICAL 0x14504e228, 3 ERROR 0x14504e238, 4 WARNING 0x14504e248, 5 NOTICE 0x14504e258, 6 INFO 0x14504e268, 7 DEBUG 0x14504e278 (each right-aligned in 9 chars); no TRACE/VERBOSE (those at 0x1450657c0, 0x1450945e0, 0x14549b744 are spdlog/audio) — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:124
- Levels used in corpus (333 emit call sites): 0 x16 (CGameClient::CheckFileIntegrity), 2 x6 (CGUIDVariation::GetFilenames/LoadFcFile), 3 x238, 5 x68; 1/4/6/7 never; shipped logs contain only NOTICE (3,181) and ERROR (3,005) — [PROVEN (old A/B), counts indicative] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:144
- Level filter: 0x14006c50e MOV EAX,[RDI+0x94] / 0x14006c514 CMP [RDI+0x98],EAX / 0x14006c51a JLE — dropped if level > max at +0x94; ctor 0x14006c010 sets 7 (0x14006c17f), initialiser 0x1400e20d0 sets 6 (0x1400e227a) — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:170
- No runtime setter for logger+0x94 found; setLogLevel at 0x14509d5b0 (Python net.setLogLevel, registered by 0x14161d9b0) and 0x145058dc0 belong to rdnet; unnamed functions not scanned — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:182
- Channels: arg 2 = ptr to uint64 mask; include at logger+0x28 (ctor 0x0FFFFFFFFFFFFFFF, 56 bits), exclude at +0x30 (ctor 0, never written); enabled = (incl&ch)!=0 && (excl&ch)==0; code 0x14006c4cf..0x14006c4ec, ctor store 0x14006c1c6 from stack literal 0x14006c1b2 — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:193
- Channel bits seen: 0 CheckFileIntegrity; 7 (0x80) CSession::LoadIsland; 8 (0x100) CZipUtils::LogError, CLogger::TraceLastError; 27 EalLogOutput default; 28 AK 0x41600000; 29 0x41800000; 30 0x41a00000; 31 0x40100000/0x42000000; 32 0x40c00000. Owners of bits 1-6, 9-26, 33-55 unknown; no name table — [PROVEN (old A)] / [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:207
- Per-record fields on singleton: +0x98 int level, +0xa0 char* source literal (printed), +0xa8 char* absolute .cpp path (not printed), +0xb0 int line (not printed; only <0 test picks 4-field format) — [PROVEN (old A/B)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:230
- 28 distinct sources observed in shipped logs (rd3d::CAmdGpuServices::InitLibrary, CBinkMovie::Suspend/Wakeup, CCommandList12::Create, CDevice3D::Reset, CDevice3D12::CreateDevice, COutputWindow::Create, CRenderEngine::BeginFrame, CRenderInterface::ProcessSessionCreate/ProcessSessionCreateTerrain, CSession::DoFinalizeLoading/LoadIsland/ProcessResource, CSessionManager::CreateSession, CShaderManager::InitDirectories, CTexture12::CreateViews, rdgc::CGameClient::Run, rdgs::CAccountSettings::InitializeTextAndAudioLanguage, CMapGenerator::CreateRandomMapInternal, CSessionLoaderJob::Execute/PublishSession/StartLoading, CTextSourceResolver::BindPythonInterface, rdto::CToolOneDataLoader::FinalizeLoad, rdnet::CConnectionTo::OnFailure, rdui::CUiCore::SetIsEnabled, rdui::SendTelemetryMarker, rdsdk::CLogger::TraceLastError) — [PROVEN (old B)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:245
- Sink flags at logger+0x40: bit0 file (0x14006cc66; open via 0x14006ccab CALL [RAX+0x40] mode 2; WriteFile 0x14006cd2b via [0x144ec9520]); bit1 OutputDebugStringA (0x14006cc1a, call 0x14006cc34 IAT 0x144ec9490, name 0x145e513be); bit2 disables per-line flush (0x14006cd31; else FlushViewOfFile 0x14006cd49 / FlushFileBuffers 0x14006cd5b); bit3 stdout vfprintf "%s" (0x14006cc3d, "%s" 0x14504e2f0, CALL 0x140073a70 -> __acrt_iob_func(1) FUN_1443e9db0); bit5 listener (0x14006cd61; FUN_14006d090 + FUN_14007c1c0); bit6 set by default, never tested — [PROVEN (old A)] / bit6 [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:269
- Default flags 0x46 or 0x66 when archive manager DAT_1462bc1b0 non-null (0x14006c16c-0x14006c17c CMOVNZ); initialiser ORs bit0 at 0x1400e2284 -> live 0x47/0x67: file on, debugger on, listener on, flush off, stdout off — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:278
- Listener: +0x10 installed by vtable slot 2 0x140078520 (if *p3==0x7fffffff); slot 3 0x14006c410 toggles bit5; FUN_14006d090 appends 0x40-byte node {wstring text;int level;uint64 channels} to std::list at +0xb8 capped 0x400; vectors<wstring> at +0xc8 (level 4) and +0xe0 (levels 0..3), each cap 1000, never written to file — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:289
- Thread safety: CRITICAL_SECTION at +0xf8 (0x30-byte alloc, InitializeCriticalSection IAT 0x145e51656 in ctor), TryEnter 0x145e516a2 / Enter 0x145e5168a / Leave 0x145e516bc; TLS recursion counter at +0x158c; per-record fields on singleton race between threads — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:301
- EalLogOutput FUN_14006b020 maps AK::Monitor::ErrorCode to channel bit, level 3 or 5, messages "[EAL]: {}{}" 0x14504e060 / "{}{}" 0x14504e058 — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:311
- CLogger object: ctor 0x14006c010, size 0x100, vtable 0x14504e700 (slots 0x14006c2c0 dtor, 0x1400783c0 return 0, 0x140078520, 0x14006c410); +0x48 file wrapper (0x98 bytes, ctor 0x140074790; +0x4c bit1 open, +0x58 handle, +0x80 mapped view); +0x50 folder wstring (ctor "Logs"); +0x70 file path wstring; +0x90 open-failed flag; +0xf8 CS — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:320
- Singleton DAT_1462bc1a8 written at 0x141f76bdf (FUN_141f769f0) and 0x141f77334 (FUN_141f77010); call sites return if null. After vtable: 0x14504e720 _guard_check_icall, 0x14504e728 named-logger strings ("Storm", "Phoenix::...") — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:338
- File name builder 0x1400797b0 (0x140079b8e..0x140079f74): folder (+0x50, 0x140079c0d) + "/" (L"/" 0x145050418, 0x140079d00) + exe stem via GetModuleFileNameA(NULL,buf,0x104)->MultiByteToWideChar(0xfde9)->path FUN_140088a30 (0x140079d2e) + "_" (0x145050420) + "LOGFILE" (0x140079d72) + "_"+GetComputerNameA (0x145e51400; 0x140079d9e/0x140079ea6) + "_"+"%04d-%02d-%02d-%02d-%02d-%02d" (0x14504cbe8, formatter 0x140050d00; 0x140079f1e/0x140079f34) + "." (0x14504e384, 0x140079f43) + "log" (0x140079f74); fallback stem L"Unknown" 0x145050408 — [PROVEN (old A/B/C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:353
- Folder: ctor 0x14006c1a3 FUN_14004e610(folder,L"Logs",4) ("Logs" 0x14504e290, pre-init only); initialiser 0x1400e20d0 (singleton reads 0x1400e20f7, 0x1400e2273): folder = 0x140a71ad0("Anno 1800") + "log" + "/"; path = 0x1400797b0(folder,"LOGFILE","log",1); maxLevel=6; flags|=1. 0x140a71ad0 queries shell interface FUN_1401c73c0()+0x68 virtual slot 0x50 for wchar[260] — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:382
- Folder resolves to <Documents>\Anno 1800\log (known-folder identity from artifact path only) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:397
- "LOGFILE" 0x14504e2a8 is a config key with default "log" 0x14504e2a0; no shipped config sets it — [PROVEN (old B/C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:401
- No rotation; file opened on first surviving line via wrapper slot 0x40 mode 2; folder created by FUN_14007a1b0 (skips if FUN_140079700 says exists); open failure sets +0x90 — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:407
- Whether mode 2 truncates or appends — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:414
- TraceLastError 0x14006d710 (Logger.cpp line 0x222=546, level 3, channel 0x100): GetLastError; FormatMessageA(0x1300,0,err,0x400) (0x144ec94b8); sprintf_s "%u: %s" (0x14007c410); sprintf_s caller fmt (0x1443e7eb4); fmt "{} failed with error {}\n" 0x14504e2f8; 239 of 3,005 ERROR lines are TraceLastError — [PROVEN (old A/B)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:421
- FUN_142046a60 builds 23-entry content-root vector installed at param_1+0x138: data/dm, data/dlc01..dlc12, data/cdlc04..cdlc09, data/cdlc14, data/eoy21, data/gamemodes, data/console; FUN_1400df2d0 pushes L"data/console" to FUN_140738360 (file-system add-search-path) — [PROVEN (old A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:450
- rdnet Storm log-spec table FUN_1447a0b60 (magic static 0x145e5b840): {fnptr,"file:",".log","_%4d-%02d-%02d.log","_%4d-%02d-%02d_%02dh-%02dm-%02ds-%04dms.log","-%07d.log","socket:","console:"} (0x144f45874..0x144f45868); related logmanager 0x144f45a00, Logging/StormLoggingSettings 0x145058d60/0x145058d78, EnableDebugLogs 0x1450585b8; live pattern/destination unknown — [PROVEN (old A/C)] / [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:465
- spdlog strings trace/debug 0x1450657c0/0x1450657e0, "logger with name '" 0x145065810, "[*** LOG ERROR #%04zu ***]..." 0x145065a40; mod-loader.log is a foreign spdlog-format file — [PROVEN (old B/C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:484
- Non-log names: 0x14504e728 named-logger registry ("Storm","Phoenix::Rendering","Phoenix::Databinding"); 0x14504e9c0/0x14504eb10 EAL profiler marker ids; in-game UI debug log strings 0x14507c128 "Debug Log", 0x14507cb18, 0x14507c995, 0x14509a610 "FlushLogBuffer", 0x14509a650 "FlushManagementLog" (not investigated) — [PROVEN (old C)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:503
- Viewer impact: DebugLog.cs matches shape; recommendations: Source holds full module::Class::Method, don't print file/line, Prefixes attribution table is viewer fiction (drop UnattributedCount fallback to rd3d::CRenderInterface), write "\n" not WriteLine, console = OutputDebugStringA, ModuleFilter is viewer-side — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:515
- 0x140159d10 / 0x1443f4b08 are fmt::format / strftime — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-LOGGING.md:614

### 11. Storm / Phoenix named-logger / EAL id registry (src ENGINE-PHOENIX-MODULES.md; skipped: withdrawn 148-row mismatch story except the trap lessons)
- Static initializer FUN_1400010b0 (.pdata 0x1400010b0..0x140001f74, 3,780 B) builds 155 x 16-byte records {u32 id @+0, pad, char* name @+8} on stack (rsp+0x20..rsp+0x9d0; frame push rbp; lea rbp,[rsp-0x8d0]; sub rsp,0x9d0; insert passes lea r8,[rbp+0x8d0] @0x140001f4e); first record 0x1400010c1 mov [rsp+0x20],0x41200000 / lea -> 0x14504e728 "Storm" — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:16
- Consumer FUN_140073db0 inserts each record into a hash map keyed by FNV-1a 64 over the 4 id bytes (basis 0xcbf29ce484222325 @0x140073e00, prime 0x100000001b3 @0x140073ddb, loop 0x140073e0a..0x140073e35); destructor 0x144e738d0 registered via atexit (jmp 0x1443d5e74) at 0x140001f6f — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:18
- Map globals: 0x1462bd390 f32 max load factor 1.0 (from 0x14550d868, stored @0x140001f2d); 0x1462bd398 sentinel node ptr (new(0x20) @0x140001ee6, self-linked); 0x1462bd3a0 count (guard ==0x07ffffffffffffff @0x140073e7d); 0x1462bd3a8 bucket array; 0x1462bd3c0 mask 7 (@0x140001f0f); 0x1462bd3c8 bucket count 8 (@0x140001f1a) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:40
- Bucket array built by 0x14005a420(&0x1462bd3a8,0x10,sentinel) @0x140001f48 (qword count; fills with sentinel @0x14005a4d0); buckets 16-byte {first,last}; index (hash&mask)*16 (0x140073e39..0x140073e4d) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:47
- Insert: key at node+0x10 compared @0x140073e5b; duplicates skipped (0x140073e61 -> 0x140074008); new(0x20) @0x140073e9e, movups copy @0x140073eab; count++ @0x140073f9b/0x140073f9e; rehash 0x140074070 @0x140073f1a when (count+1)/buckets > maxLF (comiss @0x140073f11), new buckets ceilf((count+1)/maxLF) (ceilf 0x14499c1dc); destructor frees via 0x14005a200 and node walk (0x144e7391a) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:64
- Layout equals MSVC std::unordered_map control block — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:84
- 155/155 records verified by decompiler text and by machine-code decode; record 0x41808000 name is CSE-reused pointer to "Phoenix::Graffiti"; last name at 0x14504fe98 = Storm::STORM_EAL_ID_DEBUG_DEFAULT — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:107
- Decompiler traps: 10 ids shown as __builtin_strncpy (0x41202009, 0x4120200a, 0x41203009, 0x4120300a, 0x4120300d, 0x41206009, 0x4120600a, 0x41207009, 0x4120700a, 0x4120700d); BN frame labels drift one slot (stores are RBP-relative) — use instruction layout — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:115
- Composition: Phoenix 21, Storm 132, root 2 (Storm 0x41200000, Phoenix 0x41800000); Storm groups by id prefix: 0x41201 GENERAL 9, 0x41202 ENGINE 11, 0x41203 OBJECT 24, 0x41204 SESSION 9, 0x41205 GROUP 1, 0x41206 PLAYER 11, 0x41207 PEER 14, 0x41208 VOICE 12, 0x41209 VIDEO 7, 0x4120a TRANSPORT 15, 0x4120b BANDWIDTH 1, 0x4120c STREAMPACKER 1, 0x4120d PUNCH 3, 0x4120e RELAY 3, 0x4120f CONTROLLERS 1, 0x41210 DOTNET 1, 0x41211 AAS 1, 0x41212 THREADPOOL 2 (BEGIN 0x41212000, END 0x41212200), 0x41213 SERVERCOMMON 1, 0x41214 GRO 1, 0x412f8xxx TEST/SAMPLE/TOOL/DEBUG 4 (0x412f80d3, 0x412f90d4, 0x412fa0d5, 0x412fb0d6) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:143
- Phoenix ids: 0x41800100 Databinding, 0x200 String, 0x300 Rendering (renderer subtree), 0x400 Effect, 0x600 Widget, 0x700 Animation, 0x800 Graffiti, 0x900 Scene, 0xa00 Tools, 0xb00 Event, 0xc00 Profile, 0xd00 Pool, 0xe00 PoolManagement, 0x41804000 Nest, 0x41808000 Graffiti (dup name, both kept), 0x4180c000 Atom, 0x41810000 Libtess, 0x41814000 Client, 0x41818000 PWL, 0x4181c000 UnitTests, 0x41820000 PageAllocation — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:188
- Full 155-row id/name table (incl. all STORM_EAL_ID_* names) is in the old doc lines 186-342; tsv engine-phoenix-registry.tsv (columns order, frame_offset, id, name, string_address, family) was NOT found under research/anno1800/old-docs/engine — [PROVEN table] / tsv [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:183
- Full registry table (order=id name, record order as built by FUN_1400010b0): 0=0x41200000 Storm; 1=0x41800000 Phoenix; 2=0x41800100 Phoenix::Databinding; 3=0x41800200 Phoenix::String; 4=0x41800300 Phoenix::Rendering; 5=0x41800400 Phoenix::Effect; 6=0x41800600 Phoenix::Widget; 7=0x41800700 Phoenix::Animation; 8=0x41800800 Phoenix::Graffiti; 9=0x41800900 Phoenix::Scene; 10=0x41800a00 Phoenix::Tools; 11=0x41800b00 Phoenix::Event; 12=0x41800c00 Phoenix::Profile; 13=0x41800d00 Phoenix::Pool; 14=0x41800e00 Phoenix::PoolManagement; 15=0x41804000 Phoenix::Nest; 16=0x41808000 Phoenix::Graffiti; 17=0x4180c000 Phoenix::Atom; 18=0x41810000 Phoenix::Libtess; 19=0x41814000 Phoenix::Client; 20=0x41818000 Phoenix::PWL; 21=0x4181c000 Phoenix::UnitTests; 22=0x41820000 Phoenix::PageAllocation; 23=0x41201000 Storm::STORM_EAL_ID_GENERAL_DEFAULT; 24=0x41201001 Storm::STORM_EAL_ID_GENERAL_TOUCH_BITS; 25=0x41201002 Storm::STORM_EAL_ID_GENERAL_GUID; 26=0x41201003 Storm::STORM_EAL_ID_GENERAL_SECURITY; 27=0x41201004 Storm::STORM_EAL_ID_GENERAL_DNS_RESOLVER; 28=0x41201005 Storm::STORM_EAL_ID_GENERAL_NETWORK_THREAD; 29=0x41201006 Storm::STORM_EAL_ID_GENERAL_LOG_THREAD; 30=0x41201007 Storm::STORM_EAL_ID_GENERAL_STRING; 31=0x41201008 Storm::STORM_EAL_ID_GENERAL_TCALLOCATOR; 32=0x41202000 Storm::STORM_EAL_ID_ENGINE_DEFAULT; 33=0x41202001 Storm::STORM_EAL_ID_ENGINE_DYNAMIC_TYPE; 34=0x41202002 Storm::STORM_EAL_ID_ENGINE_HANDLER_REF_ID; 35=0x41202003 Storm::STORM_EAL_ID_ENGINE_EVENT_DISPATCHER; 36=0x41202004 Storm::STORM_EAL_ID_ENGINE_ACTOR; 37=0x41202005 Storm::STORM_EAL_ID_ENGINE_LOG; 38=0x41202006 Storm::STORM_EAL_ID_ENGINE_STATE_MACHINE; 39=0x41202007 Storm::STORM_EAL_ID_ENGINE_TIMER; 40=0x41202008 Storm::STORM_EAL_ID_ENGINE_STATS; 41=0x41202009 Storm::STORM_EAL_ID_ENGINE_CORE; 42=0x4120200a Storm::STORM_EAL_ID_ENGINE_DATA; 43=0x41203000 Storm::STORM_EAL_ID_OBJECT_DEFAULT; 44=0x41203001 Storm::STORM_EAL_ID_OBJECT_OBJECT; 45=0x41203002 Storm::STORM_EAL_ID_OBJECT_OBJECT_ID; 46=0x41203003 Storm::STORM_EAL_ID_OBJECT_LOOPBACK_EVENT; 47=0x41203004 Storm::STORM_EAL_ID_OBJECT_LOOPBACK_DATA; 48=0x41203005 Storm::STORM_EAL_ID_OBJECT_SERIALIZE_PEER; 49=0x41203006 Storm::STORM_EAL_ID_OBJECT_SYNC_MEMENTO; 50=0x41203007 Storm::STORM_EAL_ID_OBJECT_MASTER_ROLE_TRANSACTION; 51=0x41203008 Storm::STORM_EAL_ID_OBJECT_PROXY; 52=0x41203009 Storm::STORM_EAL_ID_OBJECT_PEER_GUID; 53=0x4120300a Storm::STORM_EAL_ID_OBJECT_PEER; 54=0x4120300b Storm::STORM_EAL_ID_OBJECT_PUBLISHED_CONNECTION; 55=0x4120300c Storm::STORM_EAL_ID_OBJECT_GROUP_HANDLER_INFO; 56=0x4120300d Storm::STORM_EAL_ID_OBJECT_AGENT; 57=0x4120300e Storm::STORM_EAL_ID_OBJECT_PROTOCOL_ENTRY; 58=0x4120300f Storm::STORM_EAL_ID_OBJECT_SIMULATION_CAMERA; 59=0x41203010 Storm::STORM_EAL_ID_OBJECT_SESSION_DATA; 60=0x41203011 Storm::STORM_EAL_ID_OBJECT_PEER_CHANNEL_PROTOCOL_ENTRY; 61=0x41203012 Storm::STORM_EAL_ID_OBJECT_OBJECT_TYPE_REGISTRY; 62=0x41203013 Storm::STORM_EAL_ID_OBJECT_OBJECT_GROUP_REGISTRY; 63=0x41203014 Storm::STORM_EAL_ID_OBJECT_OBJECT_ROUTE; 64=0x41203015 Storm::STORM_EAL_ID_OBJECT_SCAN_INFO; 65=0x41203016 Storm::STORM_EAL_ID_OBJECT_LATENCY; 66=0x41203017 Storm::STORM_EAL_ID_OBJECT_EVENT; 67=0x41204000 Storm::STORM_EAL_ID_SESSION_DEFAULT; 68=0x41204001 Storm::STORM_EAL_ID_SESSION_TICKET; 69=0x41204002 Storm::STORM_EAL_ID_SESSION_SESSION; 70=0x41204003 Storm::STORM_EAL_ID_SESSION_SESSION_INFO; 71=0x41204004 Storm::STORM_EAL_ID_SESSION_SESSION_PEER; 72=0x41204005 Storm::STORM_EAL_ID_SESSION_SESSION_PEER_INFO; 73=0x41204006 Storm::STORM_EAL_ID_SESSION_SESSION_TABLE; 74=0x41204007 Storm::STORM_EAL_ID_SESSION_SESSION_JOIN_ATTACHMENT; 75=0x41204008 Storm::STORM_EAL_ID_SESSION_SESSION_STREAM_HANDLER; 76=0x41205000 Storm::STORM_EAL_ID_GROUP_DEFAULT; 77=0x41214000 Storm::STORM_EAL_ID_GRO_DEFAULT; 78=0x41206000 Storm::STORM_EAL_ID_PLAYER_DEFAULT; 79=0x41206001 Storm::STORM_EAL_ID_PLAYER_DESCRIPTOR; 80=0x41206002 Storm::STORM_EAL_ID_PLAYER_PLAYER_DATA; 81=0x41206003 Storm::STORM_EAL_ID_PLAYER_SESSION_DATA; 82=0x41206004 Storm::STORM_EAL_ID_PLAYER_PLAYER_INFO; 83=0x41206005 Storm::STORM_EAL_ID_PLAYER_SESSION_INFO; 84=0x41206006 Storm::STORM_EAL_ID_PLAYER_FOLLOW_HOST_DATA; 85=0x41206007 Storm::STORM_EAL_ID_PLAYER_ACCEPT_DATA; 86=0x41206008 Storm::STORM_EAL_ID_PLAYER_REQUEST_OUT_DATA; 87=0x41206009 Storm::STORM_EAL_ID_PLAYER_REQUEST_ADD_DATA; 88=0x4120600a Storm::STORM_EAL_ID_PLAYER_MESSAGE; 89=0x41207000 Storm::STORM_EAL_ID_PEER_DEFAULT; 90=0x41207001 Storm::STORM_EAL_ID_PEER_TRANSMISSION_HISTORY; 91=0x41207002 Storm::STORM_EAL_ID_PEER_TRANSMISSION; 92=0x41207003 Storm::STORM_EAL_ID_PEER_TRANSMISSION_ID; 93=0x41207004 Storm::STORM_EAL_ID_PEER_TRANSMISSION_MESSAGE; 94=0x41207005 Storm::STORM_EAL_ID_PEER_MESSAGE_DELIVERY_ENTRY; 95=0x41207006 Storm::STORM_EAL_ID_PEER_MESSAGE_SORTER; 96=0x41207007 Storm::STORM_EAL_ID_PEER_MESSAGE_PROXY; 97=0x41207008 Storm::STORM_EAL_ID_PEER_MESSAGE_NET_ORDER; 98=0x41207009 Storm::STORM_EAL_ID_PEER_PING_AGENT; 99=0x4120700a Storm::STORM_EAL_ID_PEER_PING_REQUEST; 100=0x4120700b Storm::STORM_EAL_ID_PEER_PROXY; 101=0x4120700c Storm::STORM_EAL_ID_PEER_REFRESH_RATE; 102=0x4120700d Storm::STORM_EAL_ID_PEER_TRANSMISSION_OBSERVER; 103=0x41208000 Storm::STORM_EAL_ID_VOICE_DEFAULT; 104=0x41208001 Storm::STORM_EAL_ID_VOICE_ENCODER; 105=0x41208002 Storm::STORM_EAL_ID_VOICE_DECODER; 106=0x41208003 Storm::STORM_EAL_ID_VOICE_CAPTURE; 107=0x41208004 Storm::STORM_EAL_ID_VOICE_PLAYBACK; 108=0x41208005 Storm::STORM_EAL_ID_VOICE_ENGINE; 109=0x41208006 Storm::STORM_EAL_ID_VOICE_BUFFER; 110=0x41208007 Storm::STORM_EAL_ID_VOICE_CONTROLLER; 111=0x41208008 Storm::STORM_EAL_ID_VOICE_DEVICE; 112=0x41208009 Storm::STORM_EAL_ID_VOICE_MANAGER; 113=0x4120800a Storm::STORM_EAL_ID_VOICE_TEXT_TO_SPEECH; 114=0x4120800b Storm::STORM_EAL_ID_VOICE_SPEECH_TO_TEXT; 115=0x41209000 Storm::STORM_EAL_ID_VIDEO_DEFAULT; 116=0x41209001 Storm::STORM_EAL_ID_VIDEO_ENCODER; 117=0x41209002 Storm::STORM_EAL_ID_VIDEO_DECODER; 118=0x41209003 Storm::STORM_EAL_ID_VIDEO_CAPTURE; 119=0x41209004 Storm::STORM_EAL_ID_VIDEO_PLAYBACK; 120=0x41209005 Storm::STORM_EAL_ID_VIDEO_ENGINE; 121=0x41209006 Storm::STORM_EAL_ID_VIDEO_BUFFER; 122=0x4120a000 Storm::STORM_EAL_ID_TRANSPORT_DEFAULT; 123=0x4120a001 Storm::STORM_EAL_ID_TRANSPORT_IPADDRESS; 124=0x4120a002 Storm::STORM_EAL_ID_TRANSPORT_PACKET; 125=0x4120a003 Storm::STORM_EAL_ID_TRANSPORT_PEERDESCRIPTOR; 126=0x4120a004 Storm::STORM_EAL_ID_TRANSPORT_NETWORK_MANAGER; 127=0x4120a005 Storm::STORM_EAL_ID_TRANSPORT_TRANSPORT_MANAGER; 128=0x4120a006 Storm::STORM_EAL_ID_TRANSPORT_LINK; 129=0x4120a007 Storm::STORM_EAL_ID_TRANSPORT_SDA; 130=0x4120a008 Storm::STORM_EAL_ID_TRANSPORT_CONNECTION; 131=0x4120a009 Storm::STORM_EAL_ID_TRANSPORT_HANDLER_REF_ID; 132=0x4120a00a Storm::STORM_EAL_ID_TRANSPORT_ROUTING_PROTOCOL_MANAGER; 133=0x4120a00b Storm::STORM_EAL_ID_TRANSPORT_ROUTING_PROTOCOL_MESSAGE_HANDLER; 134=0x4120a00c Storm::STORM_EAL_ID_TRANSPORT_SOCKET; 135=0x4120a00d Storm::STORM_EAL_ID_TRANSPORT_EMULATOR; 136=0x4120a00e Storm::STORM_EAL_ID_TRANSPORT_LINK_MANAGER; 137=0x4120b000 Storm::STORM_EAL_ID_BANDWIDTH_DEFAULT; 138=0x4120c000 Storm::STORM_EAL_ID_STREAMPACKER_DEFAULT; 139=0x4120d000 Storm::STORM_EAL_ID_PUNCH_DEFAULT; 140=0x4120d001 Storm::STORM_EAL_ID_PUNCH_CLIENT; 141=0x4120d002 Storm::STORM_EAL_ID_PUNCH_SERVER; 142=0x4120e000 Storm::STORM_EAL_ID_RELAY_DEFAULT; 143=0x4120e001 Storm::STORM_EAL_ID_RELAY_CLIENT; 144=0x4120e002 Storm::STORM_EAL_ID_RELAY_SERVER; 145=0x4120f000 Storm::STORM_EAL_ID_CONTROLLERS_DEFAULT; 146=0x41210000 Storm::STORM_EAL_ID_DOTNET_DEFAULT; 147=0x41211000 Storm::STORM_EAL_ID_AAS_DEFAULT; 148=0x41212000 Storm::STORM_EAL_ID_THREADPOOL_BEGIN; 149=0x41212200 Storm::STORM_EAL_ID_THREADPOOL_END; 150=0x41213000 Storm::STORM_EAL_ID_SERVERCOMMON_DEFAULT; 151=0x412f80d3 Storm::STORM_EAL_ID_TEST_DEFAULT; 152=0x412f90d4 Storm::STORM_EAL_ID_SAMPLE_DEFAULT; 153=0x412fa0d5 Storm::STORM_EAL_ID_TOOL_DEFAULT; 154=0x412fb0d6 Storm::STORM_EAL_ID_DEBUG_DEFAULT — [PROVEN (old doc, machine-code decoded)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:186-342
- Ids are opaque keys; bit-shape is observation only; no consumer interpreting bits read; Storm = Ubisoft networking/EAL middleware inferred from group names — [UNKNOWN]/[INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:346
- Tools: tools\annore\re\phoenix_table.py, verify_phoenix_frame.py, render_registry_doc.py — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PHOENIX-MODULES.md:359

### 11. RTT stages and technique families (src ENGINE-PIPELINE-INVENTORY.md; skipped as progress/strategy chatter: sections 1, 5 recommendations to adopt IslandEditor-Decompiled (viewer-project planning, not engine facts), merge namespace counts)
- 26 RTT_* render-target identifiers in 156 shipped .fx/.fxh sources; 363 technique declarations — [PROVEN (old: shipped sources)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:10
- RTT list: RTT_BACKBUFFER, RTT_DEFAULT, RTT_DEFAULT_DEPTH_COPY (copy.fx:117-129 DepthCopy, DX11 workaround per old doc), RTT_DEFAULT_WITHOUT_DEPTH (only light.fx:1229-1241 SunLensFlare), RTT_EQUIRECTANGULAR_COLOR (authoring capture), RTT_FOAM_PARTICLES, RTT_GI_SAMPLE, RTT_NORMALS, RTT_OVERDRAW, RTT_PHYSICAL_WAVES_COLOR_1, RTT_POST_INTERMEDIATE, RTT_PROP_DENSITY_MAP(_BLURRED), RTT_PROP_VISIBILITY_MAP_BLURRED, RTT_REFLECTION, RTT_SCATTERING_VOLUMES(_DEPTH), RTT_SHADOW, RTT_SKY_CUBEMAP, RTT_SSR(_BLUR), RTT_TERRAIN_BAKE, RTT_TERRAIN_GRIT_BAKE, RTT_UNDERWATER_BUILDER (underwater_builder.fx, 7 passes), RTT_WATER_PARTICLES, RTT_WATER_REFLECTION — [PROVEN names]; "DX11 workaround / authoring-only / n/a in DX12" readings [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:35
- Viewer coverage then: no foam particles, no normal target, flat water, no SSR, no sky cubemap RT, one 2048² shadow partition (ShadowPass.cs), terrain bake replaced by per-pixel composite (MaterialIDs2/MaterialAlphas2, GritDiffuseTexture + GritMap2) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:40
- Largest technique families: ghost.fx 25, water_ocean.fx 12, terrain_compress.fx 11 (page compaction, normal page, BC5 compress), terrain_baking.fx 10, environment.fx 10, terrain.fxh 9, decal_terrain.fx/decal_pbr.fx/borderline.fx 8 each, underwater_builder.fx/model_impostor.fx/posteffect_vignette.fx/street.fx/misc.fx/model_frame_cycle.fx 7 each — [PROVEN (old: shipped sources)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:64
- Reflections are per-family techniques: model_water.fx, model_planet_water.fx, model_impostor.fx declare Default/Reflection/ScreenSpaceReflect/SSRDepth — [PROVEN (old: shipped sources)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:76
- Decompiled reference renderer (IslandEditor-Decompiled\IslandEditor.Render) features: CSM (Dx12CascadedShadowMap.cs, ShadowCascades.MaxCascades cited to functions_shadow.fxh:9), ocean ViewDepth/LightDepth/Absorption (WaterPass.cs:393,483,1231-1234), WaterFFT.hlsl, TAA, SSR, depth-as-SRV (GameFrameTargets.cs:188-195) — third-party/other-codebase, not engine evidence — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PIPELINE-INVENTORY.md:84


<!-- from extract batch-28 -->
### 11. CToolOneManager live-state path (src ENGINE-TOOLONE-LIVE-STATE.md; header/status lines skipped)
- Correction: thunk 0x1407c7990 bytes e9 7b a2 c1 0e -> 0x14f3e1c10 (earlier note 0x14f3c1c10 wrong); twin 0x1407c7d90 (e9 8b ab c1 0e) -> 0x14f3e2920 — [PROVEN (raw bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-TOOLONE-LIVE-STATE.md:18-20,245-246
- .text1 is 320.9 MB packed code but routines behind these thunks are ordinary decompilable x86 (0x14f3e2920); .text 82.6 MB; .rdata raw 0x43f600 vs virtual 0x67f000 (zero-init tail) — [PROVEN (PE headers)] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:22-25,259-262
- CToolOneManager SetVariable 0x140779fe0, GetVariable 0x140779ee0, SetVariableOp 0x14077a250 (op 0/1/2/3 = set,+=,*=,/=; .text1 twin 0x14f3d2820); Get/Set have no .pdata entry (nearest 0x140779700) but are direct call targets — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:31-38
- Bound/store: 0x14077a1fc CMP DI,6; 0x14077a218 CMP RDI,7/JNC 0x14077a244 (STL verify CALL 0x1407cabc0; INT3); 0x14077a21e MOVSS [RAX+RDI*4],XMM6 — value is float, 7 slots — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:42-46,248
- Record accessor 0x14f3e2920: GS:[0x58] TLS; index [0x149ae9d40] XOR 0x4830F5B5 (key u16); [0x149ae9d44] XOR 0x4C241C21 (high-water bound, JA 0x14f3e29d4 at 0x14f3e2953); vector begin/end [R10+8]/[R10+0x10]; count SAR 5 — manager+0x30 = sorted vector of 32-byte records keyed by TLS u16; not readable externally via ReadProcessMemory — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:48-74
- TLS key semantic (thread id vs context id; same idiom with +0x1574 and sentinel 0xa9 in 0x14152fa40) — [INFERRED/UNKNOWN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:229-231
- Slot users: 0x1407981a7 (fn 0x140798000) literal 5; 0x140a9b55c (0x140a9b520) index vtable[0x50], returns (long long)(value*1000); 0x140a9fb72 (0x140a9f810) index *(u16*)(this+0x50) or vtable[0x40], value*0.01 clamped vtable[0xb0]..[0xc0]; 0x140aa4281 (0x140aa3fc0) vtable[0x40] — slots are per-object tuning factors — [PROVEN sites; meaning INFERRED] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:78-88
- CToolOneManagerTextSource property DebugVariable via manager+0x118 (0x1411b1a04 MOVZX EDX,[R10+0x118]; 0x1411b1a0f CALL GetVariable); ctor 0x140778f10 zeroes it; no writer found in .text (11 refs of [0x1462d6dd0] searched) => pinned to slot 0 — [INFERRED] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:92-102,222-223
- 0x1407d0830 index->enum for log only; table 0x1450d8e88 = {0,1,2,3,4,6,7} (5 skipped); not an array bound — [PROVEN (raw bytes)] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:107-116,247
- Transport: producer FUN_1411b1830 (text-source interpreter, stride 0x60, opcode 0xB272115D=CRC32("DebugVariable") at 0x1411b187f, mode 1 = write; writes classSID 0xD097C517=CRC32("CToolOneManager") at 0x1411b1952, fieldSID 0x000B4D3F at 0x1411b1959); flush FUN_1409ae7c0 (fn-ptr slot 0x1450f3690) toggles parity this+0x68, parses buffer this+0x58/+0x60 via FUN_1402a87a0, clears via FUN_140092240; dispatch FUN_1402aa9b0 (0x1402ac892 CMP EAX,0xd097c517; 0x1402ac89d CMP [RDX+8],0xb4d3f; CALL 0x14152fa40); decode FUN_14152fa40 calls SetVariable([0x1462d6dd0]-8, *(u16*)([0x1462d6dd0]+0x110), u32) — in-process double-buffered per-frame queue — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:122-152,253
- Second ingress 0x1402aa510 rdgs::CAbstractMessageTimer::ExecuteTimeEvents (log strings 0x145077080, 0x145076fa0, 0x145077120) runs same FUN_1402aa9b0 loop — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:148-149
- TextSources is separate: PyInit_TextSources 0x14120de80 (PyModule_Create2 0x3f5), PyImport_AppendInittab at 0x140f92fa0, dotted path 0x140f92ec0->0x141250dc0, storage name->wstring at [0x1462bc4e8] stride 0x38; "TextSources" string 0x145157af8; only bridge FUN_1411b1830 **[Job 183, 2026-12-29: dotted path `0x140f92ec0->0x141250dc0` confirmed; `0x1462bc4e8` is CTextSourceManager 24-B path vector (`0x140775cd0`), not name->wstring storage; see "Job 183".]** — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:158-170,257
- Class SIDs are CRC-32 of class name (CToolOneManager 0xD097C517, CSessionTradeRouteFolder 0xCF8D950E, CPropertyWarehouse 0xCE59D973); field SID 0x000B4D3F not derivable (crc32/utf16/FNV/djb2/sdbm over 106,110 strings, ~50k combos all fail; only 2 occurrences of 3F 4D 0B 00 in image) — [PROVEN class rule; field derivation NOT FOUND] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:218-221,266-292
- Invalid statistic: scan of 81 7a 08 (152 sites/137 values) matches data bytes — must not be quoted — [NOT EVIDENCE] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:283-287
- /uset9export: static init 0x140002390 (literal 0x1450554d8, string object 0x1462bd6d0, StringInitFromLiteral 0x14004f950, dtor reg 0x144e73ba0); handler CmdLine_UseT9Export 0x1400e3970 (.pdata 0x1400e3970..0x1400e4079) from FUN_1400e3800 argv scan over 0x38-stride switch table at [config+0x18]; comparison chain (CompareStringName 0x14004e920, first name 0x1462bd4f0); effect MOV byte [RCX+0x7a],1 at 0x1400e4040 — [PROVEN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:176-199,254-255
- Consumer FUN_1400df2d0 session creator (HeapAllocate 0x1608): session+0x1602 = 0 if param+0x40==0 and config+0x7a==0 else 1; FUN_142047740(session+0x15f8, flag) adjacent to rdto::CToolOneDataLoader::FinalizeLoad 0x1420479f0 => /uset9export enables ToolOne data loader export — [PROVEN sites; meaning INFERRED] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:201-212,256
- Instruction sites: producer FUN_1411b1830 stride 0x1411b186f (LEA R8,[RSI+RSI*2]/SHL R8,0x5 = 0x60), read/write branch 0x1411b188d/0x1411b1896 (CMP RAX,1), size prefix store 0x1411b199e; /uset9export init 0x140002394 LEA literal, 0x14000239b LEA object, 0x1400023a2 CALL 0x14004f950, 0x1400023a7 dtor reg; handler chain 0x1400e399e LEA [0x1462bd4f0], 0x1400e39a8 CALL CompareStringName, 0x1400e39af JNZ 0x1400e39d9, 0x1400e402c ref to 0x1462bd6d0; c6 41 7a 01 occurs once at 0x1400e4040; .pdata 0x142047740..0x1420479f0 exactly adjacent to FinalizeLoad; flush parses buffer[parity^1] via *(this+0x58+(parity&1)*8); thunk rel32 e9 7b a2 c1 0e at 0x1407c7990 / e9 8b ab c1 0e at 0x1407c7d90; record accessor range 0x14f3e2920..0x14f3e2990 (SAR RCX,5 / SHL RAX,5 search) — [PROVEN (disassembly)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-TOOLONE-LIVE-STATE.md:125-133,137-140,179-199,249,256
- UNKNOWN: off-process shipping of queue ([0x1462d5c50]+0x38, 208 refs, one store 0x1409ae21a, no send reached); JS->C++ receiver for annoD3.executeScript (template 0x1452a1a60 used at 0x141f8a06d) — [UNKNOWN] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:224-228
- Viewer impact: nothing to port; tooling surface only — [INFERRED] — src: Old docs/.../engine/ENGINE-TOOLONE-LIVE-STATE.md:233-234


<!-- from extract batch-34 -->

### 11. Engine log / user folders
- Game writes its log to `%USERPROFILE%\OneDrive\Documents\Anno 1800\log\Anno1800_LOGFILE_<host>_<date>.log`; no game data/log/config in %APPDATA% — [LEAD (old doc, unconfirmed)] — src: Old docs/T/APPDATA-FINDINGS.md:23-24; Old docs/T/FILEIO-TRACE.md:14-15
- PSO cache under `Documents\Anno 1800\shaders\precompiled\` (see SHADER-EFFECT-MAP) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-PSO-CACHE.md:9
- Present failure path `CDevice3D::OnPresentFailed` `0x141cd1130` shows "DirectX Error"/"An unexpected DirectX error occurred." and aborts; breadcrumb report `0x141d38060` formats `"[%s, %s] '%s'\n"` / `"[%s, %s] Last started event: '%s'\n"`; settings dump `0x141cd13c0` `"\nResolution: %dx%d\n"`, `"\nSettings:"`, 13× `" %hs: %d"` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:114-115,166
- Editor settings.json render options mirror game options: water, lighting, shadow, terrain, texture, antiAliasing, smaa, shader, postEffects, vSync, object, viewDistance, fsrUpscaling, feedbackQualityLevel (our tool, not game evidence) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/APPDATA-FINDINGS.md:30-42


<!-- from extract batch-37 -->
### 11. RenderDoc / external capture hooks in the exe
- Game reads JSON config at Documents\Anno 1800\config\engine.ini (Documents may be OneDrive-redirected); key "RenderEngine": {"LoadRenderDocDLL": true}; an INI at game root does nothing — [LEAD (old doc, unconfirmed)] measured — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:8
- "LoadRenderDocDLL" string 0x1450ff6e0 has 1 ref at 0x140a6f8bd inside settings reader FUN_140a6f7a0, which only stores the flag at +0x34; no LoadLibraryW("renderdoc.dll") in exe — flag has no loader consumer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:80
- Earlier claim (2026-11-07) INFERRED that LoadRenderDocDLL calls LoadLibrary("renderdoc.dll") — contradicted by later ref scan above — [INFERRED, contradicted] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:49
- "renderdoc.dll" string 0x1451f6b20: 2 refs, both GetModuleHandleW probes FUN_141d21a80 (0x141d21aa1) and FUN_141d457b0 (0x141d457e0) returning a tool code: 1 WinPixCaptureExperiment.dll, 2 renderdoc.dll, 4 Nvda.Graphics.Interception.dll/nvperfapi64.dll, 5 shimd3d12_64.dll — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:80
- Live: settings byte +0x34 stayed 0 after flag set; renderdoc.dll never loaded — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:85
- Working capture route = launch shim replacing Bin\Win64\Anno1800.exe (renamed Anno1800.real.exe) running renderdoccmd capture --opt-hook-children; tools/rdc/anno1800/*.ps1 — [LEAD (old doc, unconfirmed)] tooling — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:18
- Open capture questions listed: baked terrain array sizes (cBakedDiff/Height/Spec/NormalTexArray via DrawTerrainNode), cTrnBakedTexArrayIndex in cbTerrainNode (b1 space3), TerrainBakeSplat MRT x4 draws, present sync interval/flags/frame-latency waitable, shadow partitions — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-CAPTURE.md:59
### 11. Capture/replay facts (RenderDoc playbook)
- Terrain draw has Vertex+Hull+Domain+Pixel stages (anno1800_frame100367.rdc.draws.jsonl); domain shader sampling cNodeHeightMap not debuggable in RenderDoc — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-PLAYBOOK.md:90
- Anno ships stripped .fxo: assembly-level debugging only — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-PLAYBOOK.md:100
- D3D12 constant buffers are a ring: (resource id, byteOffset) recurs across events; key dumps by (key, event) — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-PLAYBOOK.md:147
- One frame capture 0.7-2.5 GB (anno1800_frame100367 2.48 GB) — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RENDERDOC-PLAYBOOK.md:61
### 11. Live process reader (tools/annore/live_read.py)
- Static chains: CEngineSettings = *(0x1462bc5e8) (FUN_141e678a0 reads it and +0x4c; tier at +0x90, LOD0..4 at +0x30..0x40); cbPerFrame = *(0x1462bc5f8)+0x60 (case 6 of FUN_141d37919 allocates 0x390 stored in DAT_1462bc5f8; FUN_141e678a0 uploads 0x2ec from param_1+0x60); CAmbientSettings = *(*(0x1462bc7d0)+0x4d60)+0x1048 (FUN_141e95bc0 -> FUN_141e43a90(*(p+0x4d60)+0x58) -> FUN_141c719f0(p+0xff0) reads +0x6f8/+0x6fc/+0x700) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RUNTIME-CAPTURE.md:176
- cbPerFrame owner DAT_1462bc5f8 inferred: FUN_141d57320 walks param_1+0x378..0x388 before FUN_141e678a0(param_1); FUN_141d57630 walks DAT_1462bc5f8+0x378..0x388 — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RUNTIME-CAPTURE.md:181
- Earlier alternative suggested HW breakpoint on tier LOD^2 field settings+0xD4 to settle +0x90 vs +0x198 — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RUNTIME-CAPTURE.md:93
- Breakpoint/attach method crashed game once; full 17.6 GB memory walk coincided with AppHangTransient; scan bounded to 2 GB — [LEAD (old doc, unconfirmed)] tooling — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RUNTIME-CAPTURE.md:275
- Prerequisites: no Denuvo; Bin\Win64\steam_api64.dll, UplayR2Unlocker.jsonc present; D3D12 FL 12.0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RUNTIME-CAPTURE.md:26
- ETW FileIO trace (wpr) shows only .rda archive access order; .ctt/.tmc/.dds/.fxo are inside .rda so member names never appear; tools/annore/parse_fileio.py — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/RUNTIME-CAPTURE.md:282


<!-- from extract batch-38 -->
### 11. Live reads
- LIVE-READ 2026-11-06/07 (terrain bake, scene groups, tools/annore/live_state.py) merged into ANNO1800-20-EXE-MAP-TOOLING.md; contents not here — [SUSPECT (capture)] — src: Old docs/anno1800/audit/LIVE-READ-2026-11-07.md:5


<!-- from extract batch-41 -->
### 11. Timing overlay and benchmark
- `FUN_141eb3db0` (2,522 B) overlay: wait = +0x6e200/+0x6e204 → +0x6e238, frame = +0x6e208/+0x6e20c → +0x6e23c, CPU-only = max(0,frame−wait); window gated `[0x1462d7748]+0x3d0` vs +0x3d4; strings `0x14520cdd8` "TIMING INFOS  (DX%i)", `0x14520ce10`, `0x14520ce58`, `0x14520cf60`, `0x14520cf98`; CPU/GPU `0x14520cf94`/`0x1451f8dac`; verdict CPU when wait ≤ 0.5 ms — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1201-1224
- Producer of the wait counters (timestamp query vs fence wait) UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:1226-1228, :1776
- `FUN_141eb11b0` (4,217 B) benchmark CSV under `.\Benchmarks\` (`0x14520c708`), header `Frame;Time (ms);FrameTime (ms);PresentTime (ms);` (`0x14520bfc0`), `rd3d::CStatisticsManager::BenchmarkStopped` (`0x14520c728`), logs `Common\Manager\StatisticsManager.cpp` (`0x14520c760`) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1232-1241, :1549
- timing.c: `0x141eb0050` init; `0x141eb06c0` object ctor called by RenderObjectFactoryCreate case 1 with 0x6e2d8-byte block (`0x141c3dd70`); `0x141eb0d00` accumulation; `0x141eb23b0`, `0x141eb2c90`, `0x141eb4790`, `0x141eb4cd0` overlay rows/layout/draw/teardown — [PROVEN (old doc) / roles LEAD] — src: Old docs/anno1800/engine/PERFORMANCE.md:1547-1554


<!-- from extract batch-43 -->
### 11. Test coverage (old)
- Tested: index 442,067/38 archives (--archive-audit, --verify-all); 301 .a7minfo (300 playable + 1 benchmark); 78,886 pages (52,547 .ctt + 26,339 .tmc); props 15,927 entries / 2,181,668 instances; 20 material sets, 560 .dds per set (.psd -> <stem>_N.dds); 300 island renders; 56,832 .fxo; 160,374 DDS 0 unknown; sound; streaming 2 islands 475 pages 8 MiB budget — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/reference/testings/COVERAGE.md:10-27
- Not tested: .a7t 93, .a7tinfo 93, .rdm animations 23,790, .cfg/.ifo/.bfg models, .prp/.brp contents 653 distinct, loca 15 languages, data/infotips 498, .bk2, assets.xml/properties.xml/templates.xml 289 MB — [NOT FOUND] — src: Old docs/anno1800/reference/testings/COVERAGE.md:29-41
- Viewer GPU timers GpuTimers.cs 21 marks x 2 slots (ISLAND_GPU_TIMERS=0 disables); colony02_3rdparty10_01 10,906 instances -> 674 meshes -> 22,941 draw instances; tint atlas 72/48/1064 ms — [SUSPECT (capture)] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1734-1744,1838-1840

## Stub files (no facts; superseded/archived pointers only)
- Old docs/anno1800/process/BUILD.md, D3D12-RULES.md, SEQUENCE-FIRST.md; readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md, ANNO1800-ISLAND-DATA-COVERAGE-2026-11-24.md, ANNO1800-MAINDATA-MAP-2026-11-24.md, DDS-READER.md, ENGINE-IMPLICIT-LOADS-2026-11-24.md, ENGINE-REFERENCE-FIELDS-2026-11-24.md, FORMAT-INVENTORY.md, HANDOFF-PHX-READER-2026-11-24.md, NEWCHAT-BRIEF-2026-11-24.md, PHX-CLASS-TABLE-2026-11-24.md, READER-*.md (21 files); reference/testings/AGENT-*.md (3), ANNOTOOL.md, APPDATA-FINDINGS.md, AUDIT-SHADERS.md, FILEIO-TRACE.md, HEIGHT-PAGE-PROOF.md, RD3D-*.md (16), README.md, RENDER-IMPROVEMENTS.md, TERRAIN-MATERIAL-SET.md — each only says "Merged into anno1800/ANNO1800-NN-*.md" or "archived" — [skipped: no content]

<!-- from extract batch-47 -->
### 11. Render-message command queue (method references)
- Producer chain: producer -> queue object -> begin(opcode) -> append(payload) -> submit -> drain thread -> opcode dispatch -> handler -> consumer. The queue vtable slots are not opcodes. The opcode is an argument and may be computed. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-ANNO117-RE-METHODOLOGY.md:47-54
- `rd3d::CMessageQueue` vtable slots: +0x30 begin, +0x38 append, +0x40 submit. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-ANNO117-RE-METHODOLOGY.md:50-51
- Consumer side: `ProcessRenderMessage` 0x141c46150, jump table 0x141c53648 (4-byte RVA entries), name table 0x1451f0d10. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-ANNO117-RE-METHODOLOGY.md:52-53,82
- Worked example: the TERRAIN_SET_NODE_DATA handler is 0x141c648c0. Evidence chain: 0x141c53648[0x8f] = 0x141c4bf6d; 0x141c4c135 CALL 0x141c648c0 (8 payload reads through queue vtable+0x50); 0x141c64983 CALL 0x141dd9c60; 0x141c6498f MOV byte [[0x1462bc670]+0x1d8],1. The old doc labels this CONFIRMED (instructions + jump table + name table). — [PROVEN per old doc (CONFIRMED); re-verify in exe] — src: Old docs/process/ANNO1800-ANNO117-RE-METHODOLOGY.md:78-87
- Queue vtable+0x50 is the payload read slot on the consumer side. This is inferred from the example above. — [INFERRED] — src: Old docs/process/ANNO1800-ANNO117-RE-METHODOLOGY.md:83
- 339 render opcodes are reported (old doc `ANNO1800-RENDER-MESSAGES.md`, 2026-11-07). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ANNO1800-DOCS-CONSOLIDATION-PLAN-2026-11-27.md:59,256

### 11. Viewer GPU timing instrumentation (viewer, not engine)
- Viewer `frame.gpu`: 21 timestamp marks per frame (`GpuMark.Count`), 20 spans. Query heap holds 21 x FrameCount = 42 queries. Readback is 168 B per slot. Resolve happens in the frame's own list before Close. Only the DIRECT queue is marked. `ISLAND_GPU_TIMERS=0` disables it. Pixel-identical with timers on and off (MD5 `AEF6729B99FC794417A47EE547373DEC`). — [SUSPECT (capture)] — src: Old docs/process/GPU-PASS-TIMINGS.md:28-46,179-191
- Viewer span list in order: shadow, terrain-bake-shipped, terrain-bake, reflection-terrain, reflection-blur (`psWaterReflection` x2 + two mip copies), scene-setup-clear, opaque-terrain, opaque-props, failure-markers, sky (1800: `sky.fx` scattering graphs), water-prepare (`cColorBufferCopy`, `cDepthBufferCopy`, DSV unbind), water-spectrum (1800: shipped DXBC FFT chain), water-ocean, water-rivers, decals (stencil-gated), waterfalls (particles), msaa-resolve, haze-aerial (none on 1800), eye-adaptation, post-bloom-combine (tone map, dither, gamma, LUT). — [LEAD (old doc, unconfirmed)] — src: Old docs/process/GPU-PASS-TIMINGS.md:69-92
- 1800 `campaign_moderate_player01_01` GPU timings on an RTX 4090: water-ocean is the largest pass (1.96 ms at 720p, 4.50 ms at 3816x2000 default, 1.83 ms at `--distance 234`). Opaque-terrain 1.03 ms and reflection-terrain 0.73 ms vs opaque-props 0.62 ms at 4K. FFT about 0.45-0.49 ms. GPU sum at 4K is 7.23 ms (default) and 5.44 ms (dist 234). — [SUSPECT (capture)] — src: Old docs/process/GPU-PASS-TIMINGS.md:106-129,155-177
- The viewer caches the shadow map (redrawn only when light, residency or prop count changes). Per the old doc the engine redraws it every frame, so the viewer shadow pass reads 0.00 ms. A redraw is about 1-2 ms amortised. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/GPU-PASS-TIMINGS.md:170-175,246-247
- Pre-existing D3D12 debug-layer messages in the viewer: 538 (`SetComputeRootDescriptorTable` on a resource left in PIXEL_SHADER_RESOURCE where NON_PIXEL is declared; water/surf depth copy path), 527 (barrier state mismatch), 646 (out-of-range descriptor handle), 989 (`CheckFeatureSupport` deprecation; Vortice 3.8.3 lacks `CheckFeatureSupport1`). 1800 totals: 603 messages, exit 4. — [SUSPECT (capture)] — src: Old docs/process/GPU-PASS-TIMINGS.md:202-218; Old docs/process/REFACTOR-SPLIT.md:101
- D3D12 message severity values (`d3d12sdklayers.h`): CORRUPTION 0, ERROR 1, WARNING 2. The viewer mapping was off by one. `--debug-device` exits 4 on ERROR/CORRUPTION. — [PROVEN (SDK header)] — src: Old docs/process/REFACTOR-SPLIT.md:101
- Viewer frame-bench baseline (1800 `campaign_moderate_player01_01`, 3816x2000): 65.2 fps at the default fit, 90.5 fps at `--distance 234`. Record CPU 6.53/4.86 ms, of which props are 5.84/4.37 ms. — [SUSPECT (capture)] — src: Old docs/process/ENGINE-ARCHITECTURE.md:10-21
- Viewer shader-build trap: shaders load from the built copy, so editing a `.hlsl` without rebuilding measures the old bytecode. Build before every measured arm and prove the arms differ. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ENGINEERING-STANDARDS.md:116-128
- Viewer log contract: message prefixes `RenderOmission` / `NOT FOUND` / `PASS` drive `DebugLog.Classify`/`Attribute`. Typed `Log.Omission/NotFound/Defaulted/Info/Check/Metric/Output`. Run folder holds `events.jsonl`, `run.json`, `summary.json` and `trace.tsv`. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/ENGINEERING-STANDARDS.md:73-104

