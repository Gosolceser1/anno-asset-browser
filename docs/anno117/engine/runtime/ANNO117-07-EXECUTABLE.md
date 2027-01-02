# Anno 117 — the executable

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. PE facts](#1-pe-facts)
- [2. String scan — method and totals](#2-string-scan--method-and-totals)
- [3. The RDA / FileDB layer](#3-the-rda--filedb-layer)
- [4. The renderer](#4-the-renderer)
- [5. Version and identity](#5-version-and-identity)
- [6. Compared with `Anno1800.exe`](#6-compared-with-anno1800exe)
- [7. What the string table tells you about structure](#7-what-the-string-table-tells-you-about-structure)
- [8. Absence claims — exact scans](#8-absence-claims--exact-scans)
- [9. What a Ghidra pass on `Anno117.exe` would have to answer first](#9-what-a-ghidra-pass-on-anno117exe-would-have-to-answer-first)
- [10. Evidence index](#10-evidence-index)
- [11. Deliverables, the five findings that matter, and what is still open](#11-deliverables-the-five-findings-that-matter-and-what-is-still-open)
- [Job 154 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs` + shipped 117 `assets.xml`/`properties.xml`/`templates.xml`; own work (a,b,c,e) + subagent 154A (d), parent raw-verified `0x14046573b`, `0x14040e5cc`, `0x14040a78d`, `0x14045d426`, `0x14045d5c4`, `0x140729887`, `0x140465621`, `0x140465504`): how Anno 117's own mod loader mounts a mod — folders, `modinfo.json` fields, activation, order, ModOps, log](#job-154-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutcallersrefs--shipped-117-assetsxmlpropertiesxmltemplatesxml-own-work-abce--subagent-154a-d-parent-raw-verified-0x14046573b-0x14040e5cc-0x14040a78d-0x14045d426-0x14045d5c4-0x140729887-0x140465621-0x140465504-how-anno-117s-own-mod-loader-mounts-a-mod--folders-modinfojson-fields-activation-order-modops-log)
- [Job 154(d) — ModOps XML patch engine (raw-code report)](#job-154d--modops-xml-patch-engine-raw-code-report)
- [Job 159 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs` + shipped 117 `config.rda` text files and `assets.xml`; own work): how a mod's texts and its localized name reach the game](#job-159-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutrefs--shipped-117-configrda-text-files-and-assetsxml-own-work-how-a-mods-texts-and-its-localized-name-reach-the-game)
- [Job 157 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs`/`files` + shipped 117 `.cfg`/`.fc`/`.ifo`; subagent 157A, parent raw-verified `0x140408920`, `0x140407750` branches `0x140407bb2/0x140407be6/0x140407c45/0x140407f51/0x140407922/0x140407a29`, `0x140408b10` serialize `0x140408b83/0x140408c6a/0x140408f9c/0x140408ffe/0x140409006`, `0x1407657c0` CDATA/format calls, `0x140765d40` CDATA/repack bytes, `0x14072b9d0` writers and all key call-site bytes today): how a mod patches a cfg, an fc or an ifo file](#job-157-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesaboutcallersrefsfiles--shipped-117-cfgfcifo-subagent-157a-parent-raw-verified-0x140408920-0x140407750-branches-0x140407bb20x140407be60x140407c450x140407f510x1404079220x140407a29-0x140408b10-serialize-0x140408b830x140408c6a0x140408f9c0x140408ffe0x140409006-0x1407657c0-cdataformat-calls-0x140765d40-cdatarepack-bytes-0x14072b9d0-writers-and-all-key-call-site-bytes-today-how-a-mod-patches-a-cfg-an-fc-or-an-ifo-file)
- [Job 165 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`text`/`twin`; own work, parent raw-verified `0x1425583fd`, `0x142558443`, `0x1425584da`, `0x142558479`, `0x1403debc0`, `0x1403deb2e`, `0x1403debb6`, `0x1403dec1b`, `0x1403dcf12`, `0x1403dcf3e`, `0x1403dcf80`, `0x142421540`, `0x1403deaa0`, `0x1404655b0` call sites and `1800 text "shared/"`=0): a mod's file under `data/` against the game's own copy under `shared/` — which is loaded, the VFS source order, and what a folder type decides — PROVEN unless marked](#job-165-anno-117-2026-12-29-installed-anno117exe-raw-shortcodebytesabouttexttwin-own-work-parent-raw-verified-0x1425583fd-0x142558443-0x1425584da-0x142558479-0x1403debc0-0x1403deb2e-0x1403debb6-0x1403dec1b-0x1403dcf12-0x1403dcf3e-0x1403dcf80-0x142421540-0x1403deaa0-0x1404655b0-call-sites-and-1800-text-shared0-a-mods-file-under-data-against-the-games-own-copy-under-shared--which-is-loaded-the-vfs-source-order-and-what-a-folder-type-decides--proven-unless-marked)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> Brought over on 2026-12-25 from `IslandEditor-Old/Old docs/anno117/07-EXECUTABLE.md`. Older than the engine maps: a lead, to be proven in the exe or the shipped files before it is used.

Game: 117        Topic: decompiled
Status: current
Last verified: 2026-11-07 (mtime)
Supersedes: -        Superseded by: -

Static, read-only survey of `Bin\Win64\Anno117.exe` (396,163,064 B) in
`C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana`, measured 2026-11-07.

**There is no Ghidra project for this binary and none was created.** Nothing in this document is
decompiled. The evidence is exactly two things:

1. the PE header and directory structures, read from the header bytes
   (`tools\annore\pe_inspect.py`, plus a scratch reader in `%TEMP%\opencode\anno117\exe\pe_detail.py`
   that adds sections/data directories/TLS/resources/checksum — `tools\` was not modified);
2. a raw whole-file string scan (`%TEMP%\opencode\anno117\exe\scan_strings.py`), method in §2.

Every offset below is a **file offset** unless it says RVA or VA. Decimal is given for the small
ones and hex for the ones a hex editor needs.

Companion data files:

| file | rows | content |
|---|---:|---|
| exe-classes.csv (`exe-classes.csv`, not in this project) | 3,435 | every `namespace::Class::Method`-shaped string: `scope,offset,count` |
| exe-paths.csv (`exe-paths.csv`, not in this project) | 433 | every string containing `data/`, `shared/` or `filebrowsercache/`: `path,offset,encoding` |

---

## 1. PE facts

### 1.1 Header

| field | value | where |
|---|---|---|
| size | 396,163,064 B | `GetFileSize` |
| signature | `PE\0\0`, `e_lfanew` at `0x3C` | `+0x3C` |
| optional-header magic | `0x20B` = PE32+ | opt+0 |
| machine | `0x8664` = AMD64 | COFF+0 |
| sections | **14** | COFF+2 |
| `TimeDateStamp` | 1,792,077,446 = **2026-10-15 15:17:26 UTC** | COFF+4 |
| `SizeOfOptionalHeader` | `0xF0` = 240 | COFF+16 |
| `Characteristics` | `0x22` = `EXECUTABLE_IMAGE \| LARGE_ADDRESS_AWARE` | COFF+18 |
| `ImageBase` | `0x140000000` | opt+24 |
| `AddressOfEntryPoint` | RVA `0xC413B60` → VA `0x14C413B60` | opt+16 |
| `SectionAlignment` / `FileAlignment` | `0x1000` / `0x200` | opt+32 |
| `OS` / `Subsystem` version | 6.0 / 6.0 | opt+40, opt+48 |
| `Subsystem` | `2` = `WINDOWS_GUI` | opt+68 |
| `DllCharacteristics` | `0x8160` = `HIGH_ENTROPY_VA \| DYNAMIC_BASE (ASLR) \| NX_COMPAT (DEP) \| TERMINAL_SERVER_AWARE` | opt+70 |
| `CheckSum` field | `0x179DEDDD` (non-zero) | opt+64 |
| certificate table | file offset `0x179CBE00` (396,148,224), size `0x39F8` (14,840), `WIN_CERTIFICATE` revision `0x0200`, type 2 `PKCS_SIGNED_DATA`, **not verified** | dir 4 |

The entry point lands inside `.didata` (RVA `0x7978000 .. 0x176C6888`), the 265 MB read-write-execute
section — the same shape as Anno 1800, whose entry `0x159a40020` lies in `.xtls` and which
`AGENTS.md` records as a protection stub. **INFERRED**: the 117 entry point is a protection stub for
the same reason; nothing here proves it.

### 1.2 Sections

| name | RVA | VA | virtual size | raw ptr | raw size | characteristics |
|---|---|---:|---:|---:|---:|---|
| `.sdata` | `0x1000` | `0x140001000` | 87,732,224 | `0x400` | 87,732,224 | `0x60000020` CODE\|EXECUTE\|READ |
| `.tls$` | `0x53AC000` | `0x1453AC000` | 25,608,192 | `0x53AB400` | 25,608,192 | `0x40000040` INIT_DATA\|READ |
| `.idata` | `0x6C18000` | `0x146C18000` | 9,875,456 | `0x6C17400` | 7,540,736 | `0xC0000040` INIT_DATA\|READ\|WRITE |
| `.bss` | `0x7583000` | `0x147583000` | 3,325,952 | `0x7348400` | 3,325,952 | `0x40000040` |
| `.text1` | `0x78AF000` | `0x1478AF000` | 12,288 | `0x7674400` | 12,288 | `0x40000040` |
| `.code` | `0x78B2000` | `0x1478B2000` | 69,632 | `0x7677400` | 69,632 | `0x40000040` |
| `.debug` | `0x78C3000` | `0x1478C3000` | 741,376 | `0x7688400` | 741,376 | `0x42000040` DISCARDABLE |
| `.didata` | `0x7978000` | `0x147978000` | 265,611,400 | `0x773D400` | 265,611,776 | `0xE0000020` CODE\|EXECUTE\|READ\|WRITE |
| `.xtext` | `0x176C7000` | `0x1576C7000` | 386,543 | `0x1748BE00` | 386,560 | `0x40000020` CODE\|READ |
| `.trace` | `0x17726000` | `0x157726000` | 288 | `0x174EA400` | 512 | `0xC0000020` CODE\|READ\|WRITE |
| `.xdata` | `0x17727000` | `0x157727000` | 34,532 | `0x174EA600` | 34,816 | `0x40000040` |
| `.tls` | `0x17730000` | `0x157730000` | 3,323,100 | `0x174F2E00` | 3,323,392 | `0x40000040` |
| `.udata` | `0x17A5C000` | `0x15A5C0000` | 1,758,056 | `0x1781E400` | 1,758,208 | `0x42000040` DISCARDABLE |
| `.nidata` | `0x17C0A000` | `0x15C0A0000` | 4,096 | `0x179CB800` | 1,536 | `0xC0000000` READ\|WRITE |

**The section names are not a description of their contents.** Each of these is proven by the data
directory that points into it:

| section | what actually lives there | proof |
|---|---|---|
| `.tls` | the **exception table** (`RUNTIME_FUNCTION` array), 3,323,100 B | dir 3 EXCEPTION RVA `0x17730000` = `.tls` RVA |
| `.udata` | the **base relocations**, 1,758,056 B | dir 5 BASERELOC RVA `0x17A5C000` = `.udata` RVA |
| `.nidata` | the **import directory**, 700 B | dir 1 IMPORT RVA `0x17C0A000` = `.nidata` RVA |
| `.code` | the **resource directory** (icons, version, manifest) | dir 2 RESOURCE RVA `0x78B2000` = `.code` RVA |
| `.xdata` | the **export directory** (34,532 of 34,816 B) | dir 0 EXPORT RVA `0x17727040` = `.xdata` RVA |
| `.tls$` | TLS image **and the engine's whole string table** (§2) | dir 9 TLS RVA `0x6394F80`; 3,434/3,435 scopes and 433/433 paths are inside `0x53AB400..0x6C17400` |
| `.didata` | 265 MB RWX blob, contains the entry point | §1.1 |

This is the same trap `AGENTS.md` records for Anno 1800 (`Ghidra labels this binary's exception
table .data`), now applied to more sections. Do not trust the names.

### 1.3 Data directories

| # | name | RVA | size | section |
|---:|---|---:|---:|---|
| 0 | EXPORT | `0x17727040` | 34,352 | `.xdata` |
| 1 | IMPORT | `0x17C0A000` | 700 | `.nidata` |
| 2 | RESOURCE | `0x78B2000` | 69,208 | `.code` |
| 3 | EXCEPTION | `0x17730000` | 3,323,100 | `.tls` |
| 4 | CERTIFICATE | `0x179CBE00` (file offset) | 14,840 | — |
| 5 | BASERELOC | `0x17A5C000` | 1,758,056 | `.udata` |
| 6 | DEBUG | `0x6394D84` | 84 | `.tls$` |
| 9 | TLS | `0x6394F80` | 40 | `.tls$` |
| 10 | LOAD_CONFIG | `0x5497350` | 320 | `.tls$` |
| 12 | IAT | `0x53AC000` | 6,232 | `.tls$` |
| 13 | DELAY_IMPORT | `0x6C06858` | 192 | `.idata` |

Absent (RVA 0, size 0): 7 ARCHITECTURE, 8 GLOBALPTR, 11 BOUND_IMPORT, 14 CLR_RUNTIME,
15 RESERVED. No CLR — native only.

### 1.4 Exports — the module calls itself `Anno117_prot.exe`

| field | value |
|---|---|
| `Name` | **`Anno117_prot.exe`** |
| `NumberOfFunctions` / `NumberOfNames` | 565 / 562 |

The 562 names fall into three groups (counted from the name table, whole export directory):

| group | n | examples |
|---|---:|---|
| Wwise / AK | 386 | `?ExecuteActionOnEvent@SoundEngine@AK@@YA…`, `AK_CommandBuffer_Add`, `??1CAkEmitter@@UEAA@XZ` |
| ANTLR3 | 69 | `ANTLREffectFileLexerNew`, `ANTLREffectFileParserNew`, `ANTLREffectFileParserNewSSD`, `ANTLRMaterialLexerNew`, `ANTLRMaterialParserNew`, `antlr3CommonTokenNew` |
| everything else | 107 | 101 `ctl*` (Intel IGCL: `ctlInit`, `ctlEnumFans`, `ctlOverclockGpuFrequencyOffsetSet`, …), `D3D12SDKPath`, `D3D12SDKVersion`, `NvOptimusEnablement`, `AmdPowerXpressRequestHighPerformance`, `ExportProductMetadata` |

Three consequences, all readable off the export table:

1. **The effect-file and material parsers are ANTLR3 grammars**, and their entry points are exported
   (`ANTLREffectFileLexerNew` / `ANTLREffectFileParserNew` / `ANTLRMaterialLexerNew` /
   `ANTLRMaterialParserNew`, each with an `SSD` variant). `docs/anno117/engine/rendering/ANNO117-06-SHADERS.md` should assume
   ANTLR3 grammar-driven parsing of `.fx`/`.fxm`, not a hand-written tokenizer.
2. **`D3D12SDKPath` + `D3D12SDKVersion` are exported**, which is how a D3D12 Agility SDK is located
   and version-negotiated — and `Bin\Win64\D3D12\` is a shipped directory. The exe therefore uses an
   app-local D3D12 runtime, not the system one.
3. **Intel IGCL is statically linked and re-exported** (101 `ctl*` symbols). Anno 1800 exports none.

Anno 1800's export table has 374 names: also 69 ANTLR3 names, no `ctl*`, no D3D12 SDK exports.

The `_prot` suffix plus the `Anno117_prot.pdb` CodeView name (§1.7) is the protection wrapper
naming itself. **INFERRED**: the shipped module is a protected build of an internal module called
`Anno117_prot`; the `_prot` suffix is not a shipped game name.

### 1.5 Imports — 34 descriptors, 789 functions, imphash `64a5560f6c46b3e0cbf17410bc41dd40`

| DLL | n | | DLL | n |
|---|---:|---|---|---:|
| `KERNEL32.dll` | 259 | | `libxess_fg.dll` | 13 |
| `Jolt.dll` | **223** | | `ADVAPI32.dll` | 9 |
| `USER32.dll` | 82 | | `ole32.dll` | 9 |
| `WS2_32.dll` | 42 | | `libxess.dll` | 9 |
| `upc_r2_loader64.dll` | 30 | | `SHELL32.dll` | 7 |
| `ws2_32.dll` | 20 | | `CRYPT32.dll` | 6 |
| `GDI32.dll` | 17 | | `dbghelp.dll` | 6 |
| `libxell.dll` | 6 | | `kernel32.dll` | 6 |
| `WINHTTP.dll` | 6 | | `ntdll.dll` | 5 |
| `amd_fidelityfx_loader_dx12.dll` | 5 | | `advapi32.dll` | 4 |
| `IPHLPAPI.DLL` | 4 | | `bcrypt.dll` | 3 |
| `VERSION.dll` | 3 | | `amd_ags_x64.dll` | 3 |
| `dxgi.dll` | 2 | | `WININET.dll` | 2 |
| `SHLWAPI.dll`, `WINMM.dll`, `COMCTL32.dll`, `GameInput.dll`, `MFReadWrite.dll`, `XINPUT9_1_0.dll`, `shell32.dll`, `Steam64.dll` | 1 each | | | |

Delay imports (dir 13): `bink2w64.dll`, `d3d12.dll`, `dxcompiler.dll`,
`GFSDK_Aftermath_Lib.x64.dll`, `MFPlat.DLL`.

**Two import layers are visible.** Four DLLs appear twice with different casing, and the
lower-case copy imports process-introspection APIs the upper-case one does not:

| lower-case descriptor | functions |
|---|---|
| `kernel32.dll` | `FreeEnvironmentStringsA`, `GetComputerNameW`, `GetEnvironmentStrings`, `GetFileAttributesA`, `GetVolumeInformationW`, `GetWindowsDirectoryW` |
| `advapi32.dll` | `CryptAcquireContextA`, `CryptGetProvParam`, `CryptReleaseContext`, `GetUserNameW` |
| `ntdll.dll` | `NtClose`, `NtCreateSection`, `NtMapViewOfSection`, `NtQuerySystemInformation`, `NtUnmapViewOfSection` |
| `ws2_32.dll` | 20 imports **by ordinal** (`ord1`, `ord2`, `ord3`, `ord4`… `ord116`) |
| `shell32.dll` | `CommandLineToArgvW` |
| `GameInput.dll` | `ord1` |
| `Steam64.dll` | `Test` |

Anno 1800 has no duplicate descriptors. **INFERRED**: the lower-case set belongs to the protection
wrapper (it maps sections, reads volume/computer identity and imports by ordinal to hide names);
nothing in the header says which layer each descriptor comes from.

Renderer/upscaler stack present as *static* imports: `amd_ags_x64`, `amd_fidelityfx_loader_dx12`,
`libxell` (XeLL), `libxess`, `libxess_fg`. DLSS/Streamline (`nvngx_dlss*.dll`, `sl.*.dll`) are
present in `Bin\Win64` but **not** imported — they must be loaded dynamically.

### 1.6 Resources, TLS, load config

Resources — 4 leaves:

| type | path | size | file offset |
|---|---|---:|---|
| 3 `RT_ICON` | `3/1/1031` | 67,624 | `0x7677530` |
| 14 `RT_GROUP_ICON` | `14/101/1031` | 20 | `0x7687D58` |
| 16 `RT_VERSION` | `16/1/1031` | 616 | `0x7687D70` |
| 24 `RT_MANIFEST` | `24/1/1033` | 638 | `0x7687FD8` |

The manifest is the plain default: `requestedExecutionLevel level='asInvoker' uiAccess='false'`,
Common-Controls 6.0 dependency, no DPI or long-path settings.

TLS (dir 9 at `0x6394F80`, raw `0x6394380`):

| field | value |
|---|---|
| `StartAddressOfRawData` | `0x1576C7038` |
| `EndAddressOfRawData` | `0x1576CB978` (47,424 B of TLS image) |
| `AddressOfIndex` | `0x147349844` |
| `AddressOfCallBacks` | `0x1576C7000` — **6 callbacks**: `0x153436C50`, `0x148459780`, `0x14E124740`, `0x144F79DF0`, `0x144F79E68`, `0x14AB16BD0` |
| `SizeOfZeroFill`, `Characteristics` | 0, `0x500000` |

`0x1576C7000` is RVA `0x176C7000` — the first byte of `.xtext`. The TLS callback array therefore
occupies the head of the executable `.xtext` section (Anno 1800's `.xtext` is likewise executable
and holds vtables). A Ghidra pass must treat those six addresses as entry points, not as dead data.

Load config (dir 10, size `0x140`):

| field | value |
|---|---|
| security cookie | `0x146C1BB00` |
| SE handler table / count | 0 / 0 |
| `GuardCFCheckFunctionPointer` | `0x1453AD860` |
| `GuardCFDispatchFunctionPointer` | `0x1453AD870` |
| `GuardCFFunctionTable` / count | 0 / 0 |
| `GuardFlags` | `0x100` = `CF_INSTRUMENTED` **only** |

CFG is instrumented but has no function table, exactly as in Anno 1800 (`GuardFlags 0x100`,
`DllCharacteristics 0x8160`). No `/guard:cf` enforcement, no retpoline record.

### 1.7 Debug directory — the original section names survive

Dir 6 has three entries, all in `.tls$`:

| type | size | file offset | content |
|---:|---:|---|---|
| 2 `CODEVIEW` | 69 | `0x174F2C88` | `RSDS` + GUID + age 4 + **`Anno117_prot.pdb`** |
| 12 `VC_FEATURE` | 20 | `0x67EBB3C` | `00000000 EC110000 4A040000 00000000 B6010000` |
| 13 `POGO` (`GCTL`) | 1,300 | `0x67EBB50` | original linker section list |

The type-13 record enumerates the sections **before** the protector renamed them — a free map of
what the shipped `.sdata`/`.tls$`/`.didata` actually are:

```
.text  .text$di  .text$mn  .text$mn$00  .text$mn$21  .text$x  .text$yd
.idata$5  .00cfg  .CRT$XCA … .CRT$XTZ  .rdata  .rdata$00  .rdata$T  .rdata$r
.rdata$voltmd  .rdata$zzzdbg  .rtc$IAA … .rtc$TZZ  .tls$ZZZ  .xdata  .xdata$x
.didat$2 … .didat$7  .edata  .idata$2 … .idata$6  .data$r  .data$rs  .didat$5
.pdata  _RDATA  .rsrc$01  .rsrc$02
```

(strings at `108,968,812 … 108,970,072`; the first entry `.text` precedes the window shown)

Note `.tls$ZZZ` — the shipped 25.6 MB `.tls$` carries the name of that original linker contribution,
not of a TLS directory. Anno 1800's POGO record is the same shape (`.text$di .text$mn .text$x …`).

### 1.8 RTTI

36,092 strings begin with `.?AV` or `.?AU`, and **every one is obfuscated**: random-length
alphanumeric suffixes, no `@@`, no readable class name — e.g. `.?AVQWdfdahDkbuaxggbyiPLvLonclI`,
`.?AVgwMdRYisYZTATrIWf`, `.?AViyyAomZnpXEhURjbhmw`. This is the Anno 1800 situation (`RTTI — do not
bother`) continuing, with longer random names. RTTI is not a name source for 117 either.

---

## 2. String scan — method and totals

### 2.1 Method

`%TEMP%\opencode\anno117\exe\scan_strings.py`, read-only `mmap`, 64 MiB windows with 4 KiB
overlap, two regexes over the **whole file** (396,163,064 B, every byte visited once):

```
ASCII   [\x20-\x7e]{6,}
UTF-16  (?:[\x20-\x7e]\x00){6,}     (LE, printable + 0x00, >= 6 pairs)
```

A run is counted at the window that contains its first byte, so no run is double-counted.

One correction was needed and applied: a UTF-16 run that directly follows an ASCII string
terminated by a *single* `0x00` can start one byte early and swallow the ASCII string's last
character (`"DiffuseFileName\0" + "data/…"` was being read as `"edata/…"`). The scanner now advances
the start while the preceding byte is printable ASCII. Verified against a hexdump at `90069854`:
the true string starts at `90069856`.

### 2.2 Totals

| measure | Anno117.exe | Anno1800.exe (same scanner) |
|---|---:|---:|
| file bytes | 396,163,064 | 430,808,600 |
| ASCII runs ≥ 6 | 1,120,591 | 1,106,499 |
| UTF-16LE runs ≥ 6 | **1,984** | 3,662 |
| distinct strings | 364,028 | 438,274 |
| total string characters | 14,472,828 | 9,681,439 |
| of which length 6–9 | 929,382 (82.8 %) | — |

82.8 % of the ASCII runs are 6–9 characters of machine code that happens to be printable
(`UVWATAUAVAWH`, `H!<$_H`, `ffffff.`). The **meaningful** text is a small fraction; that is why the
category counts below matter more than the totals.

### 2.3 `namespace::Class::Method` scope strings — `exe-classes.csv`

* **3,435** distinct scope-shaped strings, **3,435 occurrences** — every one appears exactly once
  in the file (`count` column is 1 for all 3,435 rows). Of these, **2,437 start with an engine
  namespace** (`rdgs` 1,004, `halo` 1,169, `rd3d` 160, `rdsdk` 29, `rdui` 20, `rdse` 19, `rdps` 17,
  `rdnet` 12, `rdgc` 7, …) and **998 are library/other** (`Storm` 132, `Result` 40, `AK` 24,
  `Phoenix` 20, `JobLogin` 19, `session` 18, `harbour` 18, `Modio` 15, CRT internals such as
  `__crt_strtox::floating_point_value::as_double`, …). The CSV is the raw set, not a filtered one.
* 3,434 of them sit in `.tls$` (`0x53AB400..0x6C17400`). The one exception is the 6-character
  string `NR::NR` at 386,260,485, inside the protected `.didata` blob — a false positive of the
  shape rule, not an engine name. So the whole log-name surface is one contiguous 25.6 MB block.
* 2,109 have two components (`ns::Name`), 1,326 have three or more (`ns::Class::Method`).
* Aggregating by `ns::Class` gives **2,573 distinct `ns::X` prefixes**, of which **1,986** have an
  upper-case second component (class-shaped). 464 of those prefixes carry ≥ 3-component scopes.

The count is far below Anno 1800's (7,379 scope strings, same scanner). §6 gives the comparison;
the short version is that 117 ships **less than half** the engine log-name surface, and its UI
framework changed name from `rdui`/`phoenix` to `halo`.

**Top 40 `ns::Class` prefixes by number of distinct scopes** (full list in the CSV):

| # | class | scopes | first offset | | # | class | scopes | first offset |
|---:|---|---:|---:|---|---:|---|---:|---:|
| 1 | `rdgs::CAIUnitManager` | 38 | 91,661,208 | | 21 | `rdgs::CPropertyNavalMilitaryAI` | 10 | 91,914,456 |
| 2 | `rdgs::CNavalSquad` | 25 | 91,751,072 | | 22 | `rdgs::CGameSessionManager` | 9 | 91,671,920 |
| 3 | `rdgs::CPropertyItemContainer` | 25 | 91,968,152 | | 23 | `rdgs::CPropertyFactory7` | 9 | 91,962,064 |
| 4 | `rdgs::CGameObject` | 19 | 91,814,792 | | 24 | `rdgs::CMetaPropertyTechHandler` | 9 | 92,032,368 |
| 5 | `rdse::CSoundEngine` | 19 | 92,526,960 | | 25 | `rdgs::CNotificationManager` | 8 | 91,527,624 |
| 6 | `session::MessageType` | 18 | 88,933,560 | | 26 | `rdgs::CAreaPathManager` | 8 | 91,600,248 |
| 7 | `AK::SpatialAudio` | 17 | 88,135,064 | | 27 | `rdgs::CDiplomacyActionHandler` | 8 | 91,734,328 |
| 8 | `rdgs::CPropertyTradeRouteVehicle` | 16 | 91,986,552 | | 28 | `rdgs::CAppLifecycleFlow` | 8 | 91,742,360 |
| 9 | `rdgs::CMapGenerator` | 16 | 92,021,760 | | 29 | `rdgs::CConstructionArea` | 8 | 91,756,864 |
| 10 | `rdgs::CMessageExecutor` | 15 | 92,393,360 | | 30 | `rdgs::CConditionManager` | 8 | 91,839,032 |
| 11 | `rd3d::CRenderInterface` | 13 | 89,947,800 | | 31 | `rdgs::CPropertyPirate` | 8 | 91,916,720 |
| 12 | `rdgs::COnlineManager` | 13 | 91,532,128 | | 32 | `rdgs::CPropertyHealth` | 8 | 91,964,624 |
| 13 | `rdui::CUiWindowManager` | 12 | 89,319,656 | | 33 | `rdgs::CTransporter` | 8 | 92,110,440 |
| 14 | `rdgs::CStorageNode` | 12 | 92,107,256 | | 34 | `rdnet::CSyncController` | 7 | 88,776,448 |
| 15 | `rdgs::CSessionLoaderJob` | 11 | 91,586,472 | | 35 | `rd3d::CRenderEngine` | 7 | 89,942,728 |
| 16 | `rdgs::CMetaPropertyEmperor` | 11 | 92,017,136 | | 36 | `rdps::CSecondaryStoreClient` | 7 | 91,372,032 |
| 17 | `rdgs::CTradeRouteManager` | 10 | 91,659,984 | | 37 | `rdgs::CItemSocketContainer` | 7 | 91,832,120 |
| 18 | `rdgs::CSquadBase<0>` | 10 | 91,761,560 | | 38 | `rdgs::CHarbor` | 7 | 91,944,640 |
| 19 | `rdgs::CSquadBase<1>` | 10 | 91,762,104 | | 39 | `rdgs::CAISavegameRepairHandler` | 7 | 92,250,616 |
| 20 | `rdgs::CPropertyMilitaryAI` | 10 | 91,906,440 | | 40 | `rd3d::CSession` | 6 | 90,086,024 |

Distinct prefixes per namespace (class-shaped): `halo` 1,168, `rdgs` 328, `Storm` 132, `rd3d` 82,
`Phoenix` 20, `rdsdk` 19, `Modio` 15, `CAkAudioMgr` 10, `CAkLEngine` 9,
`CAkStochasticReflectionEngine` 9, `rdps` 9, `AK` 8, `rdui` 6, `rdgc` 5, `rdnet` 5.

`halo::` is a **new UI/scene framework** in 117: 1,169 type names of the shape
`halo::C…SceneObject` / `…SceneData` / `…View` / `…BtnData`, stored **alphabetically** in one block
(89,604,680 … 89,880,080) — i.e. a generated registration table, not call sites. Anno 1800's
equivalents are `rdui::` (3,402 strings) and `phoenix::` (1,988); 117 has 20 and 20.

### 2.4 Strings containing `data/`, `shared/`, `filebrowsercache/` — `exe-paths.csv`

**433** distinct, **433 occurrences**, all in `.tls$`. **278 are UTF-16LE, 155 ASCII** — i.e. the
engine stores most shipped paths wide.

Distribution by prefix (count of distinct strings): `data/shaders` **118**,
`data/base/graphics/engine` 63, `data/cdlc03/graphics/skins` 34, `data/cdlc02/graphics/roman` 29,
`data/cdlc03/graphics/roman` 25, `data/cdlc01/graphics/roman` 18, `data/cdlc01/graphics/celtic` 17,
`data/base/graphics/library` 14, `data/base/config/engine` 10, `data/dlc01/graphics/roman` 9,
`data/base/config/game` 7, `data/base/config/export` 4, `data/dev/graphics/engine` 3.

The 14 rows that are not `data/…`:

| offset | enc | string |
|---:|---|---|
| 88,749,880 | u | `maindata/file_h.db` |
| 88,749,952 | u | `maindata/checksum_h.db` |
| 91,818,592 | u | `maindata/ifo_checksum.db` |
| 88,750,208 | u | `maindata/benchmark.rda` |
| 91,524,656 | u | `maindata/{}{}.rda` |
| 90,060,192 | u | `/_gamedata/` |
| 90,060,248 | u | `/_a6mdata/` |
| 90,067,488 | u | `shared/` |
| 90,067,376 | u | `test_data/base/ambientsettings/` |
| 90,067,536 | u | `test_data/` |
| 91,838,656 | a | `Browse data/clips/` |
| 92,060,448 | a | `{}/metadata/` |
| 92,096,624 | u | `/app0/data/script/modules/*.lua` |
| 92,612,112 | a | `Not all required log categories are enabled in your data/config/game/debug_ini.lua.` |

`mods/.ubi` and the bare `filebrowsercache` do **not** match the `data/`/`shared/`/`filebrowsercache/`
filter; they are in §3 instead.

35 of the most load-bearing `data/` entries:

| offset | enc | string |
|---:|---|---|
| 88,750,312 | u | `data/dev/mods` |
| 88,734,064 | u | `data/base/config/file_browser_patterns.xml` |
| 88,737,680 | u | `data/base/config/export/assets.xml` |
| 91,140,048 | u | `data/base/config/game/asset/assets.xml` |
| 91,140,128 | u | `data/base/config/game/asset/baseassets.xml` |
| 91,139,856 | u | `data/base/config/game/asset/templates.xml` |
| 88,750,048 | u | `data/base/config/export/templates.xml` |
| 88,750,128 | u | `data/base/config/export/properties.xml` |
| 88,737,776 | u | `data/config/gui/texts_german.xml` |
| 88,737,856 | u | `data/config/gui/texts_english.xml` |
| 88,749,600 | u | `data/console` |
| 88,750,512 | u | `data/base/graphics/ui/appicons/anno8.png` |
| 88,749,656 | a | `data/base/config/pc/bloomberg/bloomberg_settings.ini` |
| 90,155,904 | u | `data/base/graphics/engine/feedback/blueprintfill.png` |
| 90,155,072 | u | `data/base/graphics/engine/noise/noise_3d.dds` |
| 90,069,856 | u | `data/base/graphics/engine/default_diffuse.png` |
| 91,846,032 | u | `data/base/graphics/library/wildlife/sheep/sheep_04.cfg` |
| 90,062,192 | u | `data/shaders/fx/terrain_baking.fx` |
| 90,056,352 | u | `data/shaders/fx/terrain_compress.fx` |
| 90,070,240 | u | `data/shaders/fx/terrain.fx` |
| 90,070,176 | u | `data/shaders/fx/terrain_dawn.fx` |
| 90,070,320 | u | `data/shaders/fx/terrain_britannia.fx` |
| 90,183,920 | u | `data/shaders/fx/terrain_shadow_cull.fx` |
| 90,187,520 | u | `data/shaders/include/constants_terrain.fxh` |
| 90,049,376 | u | `data/shaders/include/constants_material.fxh` |
| 90,167,016 | u | `data/shaders/materials/` |
| 90,167,064 | u | `data/shaders/materials/*.fxm` |
| 90,178,880 | u | `data/shaders/` |
| 90,179,008 | u | `data/shaders/cache/` |
| 91,838,656 | a | `Browse data/clips/` |
| 91,838,616 | u | `data/clips` |
| 92,096,376 | a | `data/script/core/core.lua` |
| 92,095,168 | a | `data/script/core/scriptsystem.lua` |
| 91,744,064 | a | `data/script/benchmark/benchmark.lua` |
| 88,738,000 | u | `.cfg.xml` (mod patch suffix) |

(No `mods/` or bare `filebrowsercache` row appears here — neither matches the `data/` filter; both
are in §3.)

All 118 shader paths are in `exe-paths.csv`: **94 `data/shaders/fx/*.fx` files, the glob
`data/shaders/fx/*.fx`, 18 `data/shaders/include/*.fxh`, the glob `data/shaders/materials/*.fxm`,
and 5 directory strings** (`data/shaders/`, `data/shaders/cache/`, `data/shaders/fx/`,
`data/shaders/include/`, `data/shaders/materials/`).

**`.fxo` does not occur anywhere in the file** (0 hits, whole-file ASCII+UTF-16 scan) — 117 names
sources (`.fx`/`.fxh`), not the 1800-era `.fxo` container. Doc 06 owns what that means for shipped
shaders.

Two terrain shader names have no 1800 counterpart worth flagging:
`data/shaders/fx/terrain_britannia.fx` (90,070,320) and `data/shaders/fx/terrain_dawn.fx`
(90,070,176), plus `data/shaders/fx/terrain_shadow_cull.fx` (90,183,920).

### 2.5 Engine namespace prefixes

Distinct strings containing each prefix (whole file):

| prefix | strings | | prefix | strings |
|---|---:|---|---|---:|
| `halo::` | 2,198 | | `rdse::` | 19 |
| `rdgs::` | **1,013** | | `rdps::` | 17 |
| `rd3d::` | **172** | | `rdnet::` | 12 |
| `Storm::` | 132 | | `rdgc::` | **7** |
| `rdsdk::` | **30** | | `rdlf::` | 1 |
| `AK::` | 24 | | `Phoenix::` | 20 |
| `rdui::` | 20 | | | |

(The task asked for `rdsdk::`/`rd3d::`/`rdgc::`/`rdgs::`: 30 / 172 / 7 / 1,013.)

---

## 3. The RDA / FileDB layer

All of these sit in one contiguous block of `.tls$` (88,734,000 … 88,751,000), i.e. the `rdsdk`
file-system unit's own literal pool; all but two (the salt and `mods{}`) are **wide (UTF-16LE)**.
"Nearest preceding scope" is the closest scope-shaped string at a **lower file offset**; it is
adjacency in a string table, **not** a call relationship (marked INFERRED where used that way).

| string | offset (dec / hex) | enc | nearest preceding scope |
|---|---:|---|---|
| `5443083368c9be33b50e3fdb3a8fa287` (salt) | 88,749,712 / `0x54A3690` | a | `rdgc::CGameClient::InitWorkingDirectory` @ 88,749,496 |
| `maindata/file_h.db` | 88,749,880 / `0x54A3738` | u | `rdgc::CGameClient::InitWorkingDirectory` |
| `maindata/checksum_h.db` | 88,749,952 / **`0x54A3780`** | u | `rdgc::CGameClient::InitWorkingDirectory` |
| `maindata/ifo_checksum.db` | 91,818,592 / `0x5790A60` | u | `rdgs::CGUIDVariation::LoadFcFile` @ 91,818,200 |
| `mods/.ubi` | 88,750,288 / `0x54A38D0` | u | `rdgc::CGameClient::InitRDAFileSystem` @ 88,750,000 |
| `mods{}` | 88,750,256 / `0x54A38B0` | a | `rdgc::CGameClient::InitRDAFileSystem` |
| `modinfo.json` | 88,746,632 / `0x54A2A88` | u | `rdsdk::CZipUtils::LogError` @ 88,746,408 |
| `mod-loader.log` | 88,737,096 / `0x54A0548` | a | `rdsdk::CModArchive::Init` @ 88,737,016 |
| `active-profile.txt` | 88,736,864 / `0x54A0460` | u | `rdsdk::CInOutBinary::WriteToFile` @ 88,735,984 |

**Correction to FORMAT-SURVEY.md (`FORMAT-SURVEY.md`, not in this project) §4:** that document gives the wide
`maindata/checksum_h.db` string as `0x54A3792`. The string starts at `0x54A3780` (88,749,952);
`0x54A3792` is 18 bytes into it. Byte-verified: at `0x54A3780` the bytes are
`6d 00 61 00 69 00 6e 00 …` (`m\0a\0i\0n\0…`). The salt offset (`0x54A3690`) and the
`file_h.db` offset (`0x54A3738`) in that document are correct.

The layout around the salt, in file order (hexdump-verified for 88,749,696 … 88,750,016; the tail
rows come from the string dump):

```
88,749,696  "settings.ini\0\0\0\0"                      (tail of bloomberg_settings.ini)
88,749,712  "5443083368c9be33b50e3fdb3a8fa287\0"        salt, ASCII, 32 chars
88,749,752  ".\0c\0h\0e\0c\0k\0s\0u\0m\0\0\0"          wide ".checksum"
88,749,776  "File corruption detected\0"
88,749,808  "Please use the verify function from your uplay client to resolve.\0"
88,749,880  "maindata/file_h.db"                        wide, 18 chars
88,749,920  "Loading archive map failed\n\0"
88,749,952  "maindata/checksum_h.db"                    wide, 22 chars
88,750,000  "rdgc::CGameClient::InitRDAFileSystem"
88,750,048  "data/base/config/export/templates.xml"     wide
88,750,128  "data/base/config/export/properties.xml"    wide
88,750,208  "maindata/benchmark.rda"                    wide
88,750,256  "mods{}"                                    ASCII
88,750,288  "mods/.ubi"                                 wide
88,750,312  "data/dev/mods"                             wide
```

So the same function's literal pool contains the index name, the checksum name, the salt, the
"verify from your uplay client" message and the two export XML names. **INFERRED**: the salt is
consumed by the same unit that opens `maindata/checksum_h.db` (`rdgc::CGameClient::InitRDAFileSystem`
is 48 bytes *after* the checksum string, and the checksum string sits between the salt and that
scope).

### 3.1 The mod loader, in the engine's own words

Strings 88,736,752 … 88,739,000 are the `rdsdk::CModArchive` unit's whole log/format vocabulary, in
file order — i.e. a readable specification of what the loader does. Selected, verbatim:

```
88,736,752  "ActiveProfile "                    88,737,016  "rdsdk::CModArchive::Init"
88,736,768  "DisplayName "                      88,737,048  "Failed to create log file: {}"
88,736,784  "profile.txt"        (wide)         88,737,080  "unversioned"
88,736,808  "default"            (wide)         88,737,096  "mod-loader.log"
88,736,824  "active-options.json"(wide)         88,737,112  "Load \"{}\" {}@{} (from \"{}\")"
88,736,864  "active-profile.txt" (wide)         88,737,144  "-- Load {}@{} (from {})"
88,736,904  "Init modloader (see mods/mod-loader.log for mod related logs)"
88,736,968  "active-options.jsonc" (wide)       88,737,168  "{}: is incompatible with {}"
88,737,200  "{}: is missing a dependency {}"    88,737,264  "Activated mods: 0"
88,737,288  "export.bin"         (wide)         88,737,312  "[SubMod]"
88,737,328  "Activated mods: {} (plus {} nested)"  88,737,368  "Enabled mods: {} (plus {} nested)"
88,737,408  "Enabled mod: {} {} ({}@{})"        88,737,440  "Option: {}: {}"
88,737,456  "rdsdk::CModArchive::LoadMods"      88,737,488  "{}: is replaced by {}@{}"
88,737,520  "{} mod options found"              88,737,544  "Patching completed in {:.0f}s"
88,737,576  "FilesChanged: {}"                  88,737,600  "Search mods..."
88,737,616  "Unload all mods"                   88,737,632  " (enabled by default)"
88,737,656  "<game dir>/"                       88,737,752  "Path: \"{}{}\"{}"
88,738,000  ".cfg.xml"           (wide)         88,738,024  "export.bin.xml" (wide)
88,738,056  ".fc.xml"            (wide)         88,738,072  "{}: Can't find file to patch: {}"
88,738,112  "rdsdk::CModArchive::Log"           88,738,136  "ModArchive Log: {}"
88,738,168  "profiles"
88,738,184  "## Download mods at: https://mod.io/g/anno-117-pax-romana"
88,738,248  "EnableNewMods"   88,738,480  "EnableNewMods"   88,738,592  "# EnableNewMods"
88,738,616  " # not installed"
88,738,704  "## Example: \"ActiveProfile default\" will cause the game to read the profile located at \"/profiles/default.txt\""
88,738,936  "active-options.jsonc: {}"
88,737,952  ".include.xml" (wide)
```

Three facts fall out of this block with no inference:

1. **The mod.io game slug is `anno-117-pax-romana`** (88,738,184).
2. The profile is a **text file** `<game>\profiles\<name>.txt` selected by a line `ActiveProfile <name>`
   in `active-profile.txt`, and mod options live in `active-options.jsonc` — 117's loader is the 1800
   loader plus `active-options.jsonc`. **(corrected 2026-12-29 — Job 154:** profile selection is `<Documents>/Anno 117 - Pax Romana/mods/profile.txt` (`ActiveProfile <name>` line) → `profiles/<name>.txt`; old `active-profile.txt` is migrated to `profiles/default.txt` by `0x14040e2d0`; the loader also has Options + `active-options.jsonc`, localized ModName/Category, Difficulty/GameSetup, Scripts, short ModOps, `.zip` scan code; see Job 154 above.)**
3. `Expected "Anno": 8 in modinfo.json` (88,747,760) — the `modinfo.json` game key is still **8**,
   which matches `InternalName = Anno8.exe`. A 117 mod declares `"Anno": 8`.

`{}/mods/` and `mods/{}/logos/`, `mods/{}/gallery/{}/` (92,047,672 / 92,060,000 / 92,060,096) are
the mod.io client's own paths, not the loader's.

---

## 4. The renderer

**No render order is claimed here.** Strings cannot order passes; they only name them.

| category (this doc's regex) | distinct | note |
|---|---:|---|
| `RT_…` render targets | **54** | `^RT_[A-Za-z0-9_]*$` |
| `cb…` constant buffers | **83** | `^cb[A-Z][A-Za-z0-9_]*$` |
| strings containing `Pass` (< 80 chars) | 176 | mostly false positives (`CPassiveTrade*`) |
| shader/technique strings | 213 | `Shader`, `shader`, `technique`, `fxo` |

### 4.1 Render targets — 54 names, and they are not 1800's

All 54 (each occurs once):

```
RT_BLUR_INTERMEDIATE  RT_DEFAULT  RT_DEFAULT_ALPHA  RT_DEFAULT_COPY  RT_DEFAULT_DEPTH
RT_DEFAULT_DEPTH_COPY RT_DEPTH_AFTER_TRANSPARENT RT_DESATURATE_MASK RT_DOWNSAMPLED_DEPTH
RT_GBUFFER_0_NORMALS  RT_GBUFFER_1_ALBEDO  RT_GBUFFER_2_GLOSS  RT_GBUFFER_3_VELOCITY
RT_GUI  RT_GUI_DEPTH  RT_HDR_SCREEN  RT_IMPOSTOR_COLOR  RT_IMPOSTOR_DEPTH
RT_LOCAL_SHADOW_DEPTH RT_OCEAN_FOAM RT_OUTLINE RT_OUTLINE_DEPTH RT_PARTICLE_DEPTH
RT_PARTICLE_TARGET RT_PARTICLE_VIEWZ RT_PARTICLE_VOLUME RT_PHYSICAL_WAVES RT_POST_INTERMEDIATE
RT_POST_OUT RT_PropDensityMRT_0 RT_PropDensityMRT_1 RT_REFLECTION_MAP_COLOR
RT_REFLECTION_MAP_DEPTH RT_SDR_SCREEN RT_SHADOW_DEBUG RT_SHADOW_DEPTH RT_SKIN_DEPTH
RT_SKIN_DIFF RT_SKIN_PARAMS RT_SKIN_RESULT RT_SKIN_TEMP RT_SMAA_EDGES RT_SMAA_FEEDBACK
RT_SMAA_FEEDBACK_DEPTH RT_SMAA_RESOLUTION RT_SMAA_RESOLUTION_ALPHA RT_SMAA_RESULT
RT_SMAA_RESULT_DEPTH RT_SMAA_SAMPLES0 RT_SMAA_SAMPLES1 RT_SMAA_WEIGHTS RT_VOLUMETRIC_ACCUM
RT_VOLUME_TARGET RT_VOL_SHADOW_TRANSMITTANCE
```

Only **15** of the 54 exist in Anno 1800. 117 adds a **deferred G-buffer**
(`RT_GBUFFER_0_NORMALS … RT_GBUFFER_3_VELOCITY`), a full SMAA chain (10 `RT_SMAA_*` targets), an
HDR/SDR screen pair (`RT_HDR_SCREEN` / `RT_SDR_SCREEN`) and a volumetric set
(`RT_VOLUMETRIC_ACCUM`, `RT_VOLUME_TARGET`, `RT_VOL_SHADOW_TRANSMITTANCE`); it drops 1800's whole
per-domain set (`RT_TERRAIN`, `RT_WATER`, `RT_MODEL`, `RT_PROP`, `RT_SKY`, `RT_CLOTH`, `RT_GHOST`,
`RT_PHOENIX`, `RT_UNDISCOVERED`, `RT_SSAO`, `RT_DECAL`, …). See §6.

### 4.2 Constant buffers

83 `cb*` names. 6 terrain-relevant, all full names in `.tls$`:

```
90,058,744  cbTerrainRenderParams
90,059,056  cbTerrainNodeShadowCulled        <- the "cbTerrainNode"-like name
90,059,792  cbTerrainUpload
90,060,840  cbTerrainBakingCoarseAlbedo
90,061,688  cbTerrainBaking
90,187,608  cbTerrainShadowCull
```

Anno 1800 has `cbTerrainNode` exactly (see
READER-CBTERRAINNODE.md (`../anno1800/readers/READER-CBTERRAINNODE.md`, not in this project), b1 of the terrain pass);
**117 has no exact `cbTerrainNode`** — its nearest name is `cbTerrainNodeShadowCulled`, plus a
separate `cbTerrainShadowCull`. Whether that is the same 60-byte b1 block under a new name, or a
new block, cannot be answered from strings.

Only **7 of the 83** `cb*` names exist in Anno 1800 as well: `cbMiscWireLines`, `cbPerContext`,
`cbPropTerrainConstants`, `cbPropUpdateDensity`, `cbShadow`, `cbTerrainBaking`,
`cbTerrainRenderParams`.

Other full names: `cbInlandWaterGlobal`, `cbGrassPlacementConstantBuffer`,
`cbGrassRootConstantsRendering`, `cbGradientCircleRootConstant`, `cbLocalShadowModelRoot`,
`cbDrawCallIndex`, `cbDrawCallIndexData`, `cbEnvironmentUpdate`, `cbAnimationCommands`,
`cbAMAYM1`, `cbAtlasPL`, `cbAtmospL`, `cbClouds`, `cbInland`, `cbInlandH`, `cbDeferr`, …

**`cbPerFrame` occurs 0 times in the whole 396,163,064 B file, in both encodings.** Anno 1800 has
it. Whatever 117 calls its per-frame block, it is not `cbPerFrame` (see the truncation note).

**A second, truncated family exists outside the string table.** Names like `cbModelDH`, `cbShadowH`,
`cbShadowL`, `cbTerraiA`, `cbAreaLi`, `cbBlurRaL`, `cbBorderL`, `cbDistanH` are 7–8 characters and
sit at 38,167,802 / 39,410,474 / 39,720,216 — i.e. in `.sdata` (raw `0x400..0x53AB400`), **not** in
`.tls$`. The same buffer appears in both forms (`cbShadow` full at 38,786,138 and
`cbShadowH`/`cbShadowL` short). **INFERRED**: an 8-byte-inline small-string-optimised name table in
the compiled code, so the scan recovers only the first 8 characters there. Nothing here proves the
full name.

### 4.3 Pass and technique names

The `rd3d` render-layer strings that name a pass are **five**, plus **two** technique names:

| string | offset |
|---|---:|
| `rd3d::CEffectFilePass::Create` | 90,098,624 |
| `rd3d::CEffectFilePassFS::CreatePipelineStateObjects` | 90,047,832 |
| `rd3d::CEffectFilePassFS::CreateRaytracingPipelineStateObject` | 90,048,032 |
| `rd3d::CEffectFilePassFS::CreateShaderTableDesc` | 90,048,176 |
| `rd3d::CEffectFilePassFS::CreateVertexBinding` | 90,047,720 |
| `BorderRenderTechnique` / `RenderBorderLineTechnique` | 90,972,120 / 91,129,392 |

plus `StencilPass`, `CCWStencilPass`, `EarlyPass`, `VolumeBlendOpaquePass` as bare words.
`FS` in `CEffectFilePassFS` is a suffix on the whole 117 render layer (`CDevice3DFS`,
`CCommandQueueFS`, `CPSOCreatorFS`, `CShaderCompilerDXC`, …) where 1800 had `…12`/`…11`
(`CDevice3D12`, `CCommandQueue12`, …). **INFERRED**: `FS` denotes the 117 frame-submission/PSO
layer that replaced the numbered D3D11/D3D12 classes; the suffix is not expanded anywhere in the
strings.

`RD_FX_VERSION` appears twice (90,044,096 `// Shader RD_FX_VERSION %u`, 90,050,040). `EffectFilePass
{} - {} - {}: Shader {} (type {}) not valid` and `Couldn't find shader method "{}", referenced in
"{}", technique "{}"!` are the effect-file loader's diagnostics.

---

## 5. Version and identity

### 5.1 `VS_VERSIONINFO` (resource `16/1/1031`, 616 B at `0x7687D70`)

| key | value |
|---|---|
| `CompanyName` | `Ubisoft` |
| `FileDescription` | `Anno 117: Pax Romana` |
| `InternalName` | **`Anno8.exe`** |
| `OriginalFilename` | **`Anno8.exe`** |
| `LegalCopyright` | `Copyright (C) 2023` |
| `ProductName` | `Anno 117: Pax Romana` |
| `Translation` | `0x0400 0x04B0` (en-US, Unicode) |
| `dwSignature` / `dwStrucVersion` | `0xFEEF04BD` / `0x00010000` |
| `dwFileVersionMS` / `LS` | **1,733,841** (`0x1A74D1`) / **313,942** (`0x4CA56`) |
| `dwProductVersionMS` / `LS` | 1,733,841 / 313,942 |
| `dwFileFlags`, `dwFileOS`, `dwFileType` | `0`, `0x40004` (NT/Win32), `1` (APP) |

There is **no `FileVersion` string key** — the four-part version lives only in the fixed block, and
it is the changelist, not a semantic version: `dwFileVersionMS` = 1,733,841 = the `ChangeList` in the
build string below.

### 5.2 Build string

One ASCII build record at **113,556,064** (inside `.idata`):

```
ChangeList:1733841;Version:3.0.1733841_//Anno8/Anno117_v3_0;User:mnz-svc-build;
Branch://Anno8/Anno117_v3_0;Project Name:Anno8;Time:Thu Oct 15 16:50:52 2026;SDK:N/A;
Exec:anno8.exe;MD5:N/A;
```

plus a short form `3.0.1733841.313942 //Anno8/Anno117_v3_0` at 88,749,152, and the build-stamp
pieces `2026-10-15` (88,749,224), `16:26:49` (88,749,200), `[Build:` (88,749,216), `Anno8 `,
` Win64 `, `GoldmasterSteam`, `Retail`, `Steam ` at 88,749,112 … 88,749,192.

`Anno117_v` occurs **4** times in the file (whole-file ASCII scan), all in those build strings.

Timestamps: PE `TimeDateStamp` 2026-10-15 **15:17:26 UTC**; build string 2026-10-15 **16:50:52**
(local). The PE stamp is ~26 minutes *after* the recorded build time. **INFERRED**: the header was
re-stamped by the protect/repack step, so the PE stamp is not the link time.

### 5.3 Name facts that matter to a reader

* the module's internal name is `Anno8.exe` in both `InternalName` and `OriginalFilename`;
* the engine still calls the project `Anno8` (`Project Name:Anno8`, `Exec:anno8.exe`);
* `Expected "Anno": 8 in modinfo.json` — the mod schema's game id is 8, not 117;
* the export module name is `Anno117_prot.exe` and the PDB is `Anno117_prot.pdb`;
* there is **no** `FileVersion` string and **no** `ProductVersion` string in the resource.

---

## 6. Compared with `Anno1800.exe`

1800: `C:\Program Files (x86)\Steam\steamapps\common\Anno 1800\Bin\Win64\Anno1800.exe`,
430,808,600 B, `TimeDateStamp` 2024-11-11 14:50:10, image base `0x140000000`, entry
`0x159A40020` (in `.xtls`), imphash `de3b4e616cc471116e14b0d5f3029bef`, 30 import descriptors /
762 functions, export name `Anno1800.exe` (374 names), `Anno1800.pdb`.

### 6.1 Shape

| | 117 | 1800 |
|---|---|---|
| file bytes | 396,163,064 (−8.0 %) | 430,808,600 |
| sections | **14** | 17 |
| largest section | `.didata` 265,611,776 B (RWX) | `.text1` 320,849,408 B (RWX) |
| code section | `.sdata` 87,732,224 B (RX) | `.text` 82,608,128 B (RX) |
| string table section | `.tls$` 25,608,192 B | `.xtext` 16,302,080 B (+ `.data` 3.35 MB) |
| import descriptors / functions | 34 / 789 | 30 / 762 |
| delay-import DLLs | 5 | 6 (has `libHAPI.dll`) |
| exports | 565 (386 Wwise, 69 ANTLR3, 101 IGCL `ctl*`, 4 D3D12/GPU) | 374 (Wwise + 69 ANTLR3) |
| certificate size | 14,840 B | 10,264 B |
| load-config size | `0x140` | `0x138` |

Both use the same protector shape: an RWX section of hundreds of MB, an entry point inside it, a
CodeView record naming a `_prot`/plain module, and section names that do not describe their
contents. **INFERRED**: same protection family; not proven.

### 6.2 Imports: what 117 dropped and what it added

Dropped (present in 1800, absent in 117): `libcef.dll` (46), `python35.dll` (141), `d3d11.dll`,
`d3dcompiler_47.dll`, `msvcrt.dll`, `ncrypt.dll`, `oleaut32.dll`, `setupapi.dll`, `steam_api64.dll`
(12), `libHAPI.dll` (delay). Anno 1800 also **exports six Python module entry points**
(`PyInit_Anno6`, `PyInit_anno7`, `PyInit_TextSources`, `PyInit_rdmath`, `PyInit_scriptengine`,
`PyInit_uiscenes`); 117 exports **no `PyInit_*`** at all.

Added: `Jolt.dll` (223), `libxess.dll` (9), `libxess_fg.dll` (13), `libxell.dll` (6),
`amd_ags_x64.dll` (3), `amd_fidelityfx_loader_dx12.dll` (5), `GameInput.dll`, `Steam64.dll`,
`WINMM.dll`, and 101 re-exported Intel IGCL `ctl*` symbols (§1.4). `kernel32` imports fall from
262 to 259 + 6 duplicated, `ws2_32` from 47 to 42 + 20 duplicated (§1.5).

**INFERRED**: the 1800 build embedded Chromium (CEF) and Python 3.5 for UI/scripting; 117 has
neither in the exe (the `data/script/...lua` paths and `rdgs::CScriptBindings` remain, so scripting
moved elsewhere or is statically linked). This is not proven by imports alone.

### 6.3 Scope-string overlap (same scanner, same regex, both whole-file)

| measure | 117 | 1800 | shared | only 117 | only 1800 |
|---|---:|---:|---:|---:|---:|
| distinct scope strings | 3,435 | 7,379 | **918** | 2,517 | 6,461 |
| distinct `ns::Class` prefixes | 464 | 541 | **234** | 230 | 307 |
| distinct path strings | 433 | 1,257 | **64** | 369 | 1,193 |

Only **918 of 117's 3,435** scope names exist in 1800 as well, and only **234 of 464** class
prefixes. The class-name overlap is the useful number for porting: **50.4 % of 117's class prefixes
are 1800 class prefixes**, but only **234 / 541 = 43 %** of 1800's.

Namespace-level class counts (117 vs 1800): `rdgs` 332/435, `rd3d` 68/56, `rdsdk` 18/14, `rdgc` 5/3,
`rdse` 1/1, `rdnet` 5/8, `rdps` 9/6, `rdui` 5/2, `phoenix` 0/2, `halo` 1/1 (prefix only — the
1,168 `halo::C…` type names are counted under their own namespace, see §2.3).

### 6.4 What 117 renamed

| 1800 | 117 | evidence |
|---|---|---|
| `rd3d::CDevice3D12`, `CCommandQueue12`, `CCommandContext12`, `CDescriptorHeap12`, `CConstantBuffer12`, `CFence12`, `CTexture12` … (the `…12`/`…11` family) | `rd3d::CDevice3DFS`, `CCommandQueueFS`, `CCommandContextFS`, `CPermanentDescriptorTablePoolFS`, `CStaticResourcePoolFS`, `CPSOCreatorFS` … | `only1800` list has 20 `…12`/`…11` classes, none in 117; `only117` has 17 `…FS` classes |
| `rd3d::CTerrainIsland` | `rd3d::CTerrainManager`, `rd3d::CTerrainMeshClusterTree`, `rd3d::IslandVolatileDataBuffer` | `CTerrainIsland` occurs **0** times in 117 (§8) |
| `rd3d::CMessageQueue` | **not found** in 117's strings | `MessageQueue` occurs 0 times in 117 |
| `rdui` + `phoenix` UI framework | `halo::` scene framework | 1800: 3,402 + 1,988 strings; 117: 20 + 20, and 1,169 `halo::C…` type names |
| `cbPerFrame` | not found | 0 occurrences in 117 |

The `rd3d::CRenderInterface::Process*` command handlers survive almost unchanged — 13 in 117:

```
89,947,800 EndFrame                              89,948,896 ProcessSessionCreateEmptyIsland
89,947,968 ProcessRenderTargetDelete             89,949,000 ProcessSessionDeleteTerrain
89,948,480 BeginFrame                            89,949,096 ProcessSessionCreateTerrain
89,948,696 SuspendRendering                      89,949,192 ProcessSessionDelete
89,948,776 ProcessPhoenixSetRenderBuffers        89,949,264 ProcessSessionCreate
89,949,336 ProcessAmbientUpdateLocalWaterArea    89,949,440 ProcessAmbientDeleteLocalWaterArea
89,949,544 ProcessAmbientCreateLocalWaterArea
```

This is the same opcode-handler surface `docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md` documents for 1800
(`ProcessSessionCreateTerrain` = opcode `0x81` there), plus three new ambient-water handlers.
**INFERRED**: the per-thread command-stream protocol is unchanged in 117; no byte of 117's
dispatcher was read, so this is name-level only.

---

## 7. What the string table tells you about structure

* The whole engine vocabulary is in **one 25.6 MB read-only section** (`.tls$`), and within it the
  names are grouped by unit: 88.13 M `AK::`/Wwise, 88.73 M `rdsdk` file/zip/thread/scheduler,
  88.93 M `session`/`harbour`, 89.32 M `rdui`, 89.60 M `halo` type names, 89.94 M `rd3d` renderer,
  91.45 M `rdgs` gameplay, 92.53 M `rdse` sound.
* Source-file paths are embedded (`D:\Projects\Anno8MS\Source\Components\…`) for at least
  `GameClient\AreaGameJob.cpp`, `RenderEngine\Common\Manager\ShaderManager.cpp`,
  `GameSession\Manager\LanguageManager.cpp`. `D:\Projects\Anno8MS` is the build root — 117 is
  developed in the **same `Anno8MS` source tree** as 1800.
* `filebrowsercache` (88,734,024) is immediately followed by `data/base/config/file_browser_patterns.xml`
  (88,734,064) and the archive-map names `Buffer` / `CArchive` / `ArchiveMap` / `FileMap`
  (88,734,160 … 88,734,200), matching the shipped `file_browse_patterns` archive and the flat
  `ArchiveMap > FileMap` schema of [02-INDEX.md](../resources/ANNO117-02-INDEX.md).
* The FileDB attribute names 117's reader must accept are all present as literals in the same
  block: `FileName` (88,736,176), `Position` (88,736,192), `ArchiveFileIndex` (88,736,208),
  `UncompressedSize` (88,736,232), `CompressedSize` (88,736,256), `ModificationTime` (88,736,280),
  `PathMap` (88,736,304), `ResidentBufferIndex` (88,736,312), `BrowsePattern` (88,736,352),
  `BrowserPatterns` (88,736,368), `Pattern` (88,736,384), `SearchSubDirs` (88,736,392).
  Note `ResidentBufferIndex` **is** still a name in 117 — it just is not emitted by 117's records
  (see [02-INDEX.md](../resources/ANNO117-02-INDEX.md)); do not infer the schema from this list.

---

## 8. Absence claims — exact scans

All of the following are `mmap.find()` over **every one of the 396,163,064 bytes**, in both the
ASCII form and the UTF-16LE form, counting all occurrences:

| pattern | ASCII | UTF-16LE |
|---|---:|---:|
| `cbPerFrame` | 0 | 0 |
| `CMessageQueue` (and the bare word `MessageQueue`) | 0 | 0 |
| `CTerrainIsland` | 0 | 0 |
| `file.db` (bare) | 0 | 0 |
| `cbPerFrameTerrain` | 0 | 0 |
| `.fxo` | 0 | 0 |
| `5443083368c9be33b50e3fdb3a8fa287` | 1 | 0 |
| `Anno117_v` | 4 | 0 |
| `Anno8.exe` | 0 | 2 (both in the version resource) |

These are **string-absence** results. They do **not** prove the code is absent: a class whose log
strings were compiled out, or which lives in the 265 MB protected blob, leaves no trace in a raw
scan. Everything in §8 is "not found in the string table", never "does not exist".

---

## 9. What a Ghidra pass on `Anno117.exe` would have to answer first

> **Correction, same day, later pass.** The project now exists (`ghproj_117`, 208,553 `.pdata`
> functions, 133,131 raw strings) and the literal pool **is** referenced from real code:
> `maindata/file_h.db` at `0x1454a4338` is loaded by `lea rdx,[rip+…]` at `0x140468ea6`, and
> `FUN_14338a4e0` (the `ifo_checksum.db` check) decompiles to 382 lines. What remains unreliable is
> the **call graph**: some `E8 rel32` targets are patched at load, so `xref`/`callees` are empty and
> a call target read from disk can point outside the image. So item 1 below is a blocker for
> *call-graph* work, not for string-anchored work. Recipe and first results:
> 10-GHIDRA.md (`10-GHIDRA.md`, not in this project).

In dependency order — each item blocks the next:

1. **Which bytes are code?** The entry point (`0x14C413B60`) is inside `.didata`, a 265 MB RWX
   section, and `.sdata` (87 MB) is also executable. Auto-analysis on this file will either
   produce millions of false functions or nothing. The first question is the *unpacking* boundary:
   does `.didata` decrypt itself at startup (the 6 TLS callbacks at `0x1576C7000` are the natural
   suspects) and, if so, what is the memory layout after it runs. Without that, "decompile
   `ProcessSessionCreateTerrain`" has no address to start from.
2. **Does the 1800 symbol map transfer?** 918 scope strings are shared and `AGENTS.md` lists 5,121
   renamed functions for 1800 from 9,415 log strings; 117 has 3,435. The first cheap win is a
   `namescan`-style pass on 117's `.tls$` strings, then a BSim/Function-ID match of 117 functions
   against the 1800 project — but only after (1), because a BSim match on packed bytes is noise.
3. **What replaced `rd3d::CTerrainIsland`?** The 1800 island reader (`SerializeBinary`
   `0x141dd6890`, the mesh chain `0x141ddcbe0 → …`) has no 117 name counterpart. `CTerrainManager`,
   `CTerrainMeshClusterTree::LoadMeshCluster` and `IslandVolatileDataBuffer::SerializeTerrainData`
   are the candidate owners; the question to answer first is which one opens `rd3d.data`, and with
   what header.
4. **What is the `FS` layer's contract?** `CEffectFilePassFS::CreatePipelineStateObjects` /
   `CreateShaderTableDesc` / `CreateRaytracingPipelineStateObject` suggest a persistent-PSO +
   ray-tracing submission model. Whether that changes the pass order relative to 1800 cannot be
   answered from strings; the entry is `rd3d::CRenderEngine::DefineRenderPassIO` (89,942,728) and
   `PrepareNextFramePass` (89,943,952).
5. **Which of the two import layers is the wrapper?** Answering it settles whether the imports,
   exports and the POGO record describe the game or the protector (compare `Anno117_prot.pdb`).

Cheapest first probe, in order: (a) run the POGO/`.xtext`/TLS-callback addresses through
`ghidra_power.py recover`, (b) `dumpall named` on an 1800 project to build the BSim corpus,
(c) only then create a 117 project. Nothing in this document depends on that work.

---

## 10. Evidence index

| claim | source |
|---|---|
| all PE header/section/directory/TLS/resource/load-config values | `tools\annore\pe_inspect.py` + `%TEMP%\opencode\anno117\exe\pe_detail.py` on the header bytes |
| export names, `Anno117_prot.exe` | export directory at RVA `0x17727040`, 562 names read |
| delay imports | dir 13 at RVA `0x6C06858`, 5 descriptors |
| `VS_VERSIONINFO` keys/values | resource `16/1/1031` at `0x7687D70`, 616 B, parsed + hexdump-verified |
| build string, `ChangeList:1733841` | ASCII at 113,556,064 |
| PDB name, original section names | debug dir at RVA `0x6394D84`: type 2 `RSDS` at `0x174F2C88`, type 13 `GCTL` at `0x67EBB50` |
| 36,092 obfuscated RTTI strings | string dump, prefix `.?AV`/`.?AU` |
| every scope/path/salt/mod offset | `strings.tsv.gz` from the whole-file scan; hexdump cross-check at `88,749,696` and `90069854` |
| absence of `cbPerFrame` / `CMessageQueue` / `CTerrainIsland` / `file.db` / `.fxo` | `mmap.find()` over 396,163,064 B, both encodings |
| 1800 comparison | identical scan of `Anno1800.exe` (430,808,600 B) + `pe_inspect.py` |
| section↔directory mapping | data-directory RVAs vs section RVAs (§1.2) |

Scratch (not part of the repo): `%TEMP%\opencode\anno117\exe\{scan_strings.py, analyze.py,
pe_detail.py, 117\, 1800\}`. Nothing under the game install was written; `tools\`, `src\` and every
other document were left untouched.

---

## 11. Deliverables, the five findings that matter, and what is still open

### Deliverables

| path | content |
|---|---|
| `docs/anno117/engine/runtime/ANNO117-07-EXECUTABLE.md` | this document |
| `docs/anno117/exe-classes.csv` | 3,435 rows: `scope,offset,count` — every `ns::Class::Method`-shaped string |
| `docs/anno117/exe-paths.csv` | 433 rows: `path,offset,encoding` — every `data/`/`shared/`/`filebrowsercache/` string |

### The five findings

1. **The whole name surface is one 25.6 MB block, and it is less than half of 1800's.** 3,434 of
   3,435 scope strings and all 433 paths live in `.tls$` (`0x53AB400..0x6C17400`). 117 has 3,435
   scope strings against 1800's 7,379, and only 918 are shared; only 234 of 464 class prefixes are
   shared. That is the hard ceiling on a `namescan` pass for 117 and the reason BSim/Function-ID
   against an 1800 project is the only way to recover the rest.

2. **The section table lies, and the POGO record still tells the truth.** The exception table is in
   `.tls`, relocations in `.udata`, imports in `.nidata`, the export directory in `.xdata`,
   resources in `.code` — each proven by the data directory RVA. The type-13 `GCTL` record at
   `0x67EBB50` (108,968,784) still lists the original MSVC sections (`.text`, `.text$mn`, `.rdata`,
   `.pdata`, `.rsrc$01`, `.tls$ZZZ`, …). This is the 1800 trap (`Ghidra labels the exception table
   .data`) in a worse form; any analysis that trusts names will be wrong.

3. **The RDA/FileDB layer is the same unit, unchanged, with the same salt.** `maindata/file_h.db`
   (88,749,880), `maindata/checksum_h.db` (88,749,952) and `5443083368c9be33b50e3fdb3a8fa287`
   (88,749,712) sit within 240 bytes of one another in one literal pool (salt → `file_h.db` +168 →
   `checksum_h.db` +240), with `rdgc::CGameClient::InitRDAFileSystem` 48 bytes after the checksum
   string. The mod loader is also the 1800 loader: `modinfo.json`, `mods/mod-loader.log`,
   `active-profile.txt`, `profiles/<name>.txt`, `ActiveProfile <name>`, `EnableNewMods`, and the
   game key is still **`"Anno": 8`**. 117's difference from 1800 is the index **schema**, not the
   code that opens it. **(clarified 2026-12-29 — Job 154:** same loader family (rdsdk::CModArchive, same string vocabulary) but 117 has its own features: profile.txt+profiles, Options/active-options.jsonc, Difficulty/GameSetup, localized ModName/Category, Scripts, short ModOps; see Job 154 above.)**

4. **The renderer changed shape, not just names.** 117 adds a deferred G-buffer
   (`RT_GBUFFER_0_NORMALS … RT_GBUFFER_3_VELOCITY`), a 10-target SMAA chain, a volumetric set and an
   HDR/SDR screen pair, and drops 1800's per-domain targets (`RT_TERRAIN`, `RT_WATER`, `RT_MODEL`,
   `RT_PROP`, `RT_SKY`, …). Only 15 of 54 `RT_` names and 7 of 83 `cb*` names are shared;
   `cbPerFrame` is gone entirely, and `cbTerrainNode` is replaced by `cbTerrainNodeShadowCulled`
   plus `cbTerrainShadowCull`. A pass graph ported from 1800 is invalid until re-derived.

5. **The binary is protected, and the 1800 names cannot be used as xref anchors in it.** Entry point
   `0x14C413B60` is inside a 265 MB RWX `.didata`; the export module is `Anno117_prot.exe` and the
   CodeView name is `Anno117_prot.pdb`; two import layers exist (one importing `NtMapViewOfSection`,
   `GetVolumeInformationW`, `CryptGetProvParam`, `ws2_32` by ordinal); 36,092 RTTI names are
   obfuscated. `rd3d::CTerrainIsland` and `rd3d::CMessageQueue` — the 1800 island-reader and
   command-queue anchors — occur **0 times** in 117, so a Ghidra pass cannot start from a string
   xref the way the 1800 work did.

### Unresolved questions

**Blocking (must be answered before any decompilation is meaningful)**

1. Is `.didata` self-decrypting, and what is the memory image after the six TLS callbacks at
   `0x1576C7000` run? Without this there is no code to analyse — §9.1.
2. Which of the two import-descriptor sets belongs to the protection wrapper, and does the POGO
   record describe the pre- or post-protection link?
3. Does auto-analysis even see `.sdata` (87 MB, RX) as code, or is that section also packed?

**Names and structure**

4. Where did `rd3d::CTerrainIsland` go? Is `rd3d::CTerrainManager` (or
   `CTerrainMeshClusterTree::LoadMeshCluster`, or `IslandVolatileDataBuffer::SerializeTerrainData`)
   the owner of `rd3d.data`? String absence proves nothing about the code.
5. What is `rd3d::CMessageQueue` called in 117, if it exists? The `Process*` handlers survive
   (13 of them), so the queue almost certainly does too, unnamed.
6. What does `FS` mean (`CDevice3DFS`, `CCommandQueueFS`, `CPSOCreatorFS`, `CEffectFilePassFS`)?
   Frame submission? A new PSO cache? Not expanded anywhere in the strings.
7. Are the 7–8 character `cb*` names (`cbShadowH`, `cbModelDH`, `cbTerraiA`) truncations of the full
   names, or distinct short names? §4.2 marks the SSO explanation INFERRED.
8. `cbTerrainNodeShadowCulled` vs 1800's `cbTerrainNode` — same 60-byte b1 block renamed, or a new
   block? The shipped `constants_terrain.fxh` layout is the test.
9. Did `halo::` replace `rdui`/`phoenix` entirely, or do those namespaces still exist in code with
   their log strings compiled out? 117 has 40 `rdui::`/`Phoenix::` strings, 1800 has 5,390.

**Data layer**

10. `maindata/{}{}.rda` (91,524,656) — which two values does the engine substitute, and which
    archives does that produce at runtime? Does it include `maindata/benchmark.rda`?
11. `ifo_checksum.db` — only `[IFO] Failed to find ifo checksum in ifo_checksum.db` and
    `ifo_checksum_debug.txt` name it; which code reads it, and what does `3368597954` cover?
    (FORMAT-SURVEY.md (`FORMAT-SURVEY.md`, not in this project) §7 still lists this as UNKNOWN.)
12. Why is `file_h.db` 4× smaller than 1800's while the install is 2× larger? Still open from
    FORMAT-SURVEY §7, and the exe does not answer it.
13. Is `ResidentBufferIndex` still written by 117's writer (it is still a literal at 88,736,312),
    even though 117's shipped records do not emit it?

**Renderer, for doc 06**

14. Are the `.fx`/`.fxm` files parsed by the exported ANTLR3 grammars
    (`ANTLREffectFileLexerNew`/`ParserNew`, `ANTLRMaterialLexerNew`/`ParserNew`) at runtime, or only
    at cook time? If runtime, the shipped grammar is the spec for `.fx`.
15. Does `D3D12SDKPath`/`D3D12SDKVersion` mean the shipped `Bin\Win64\D3D12\` Agility SDK is the one
    the game loads (i.e. the viewer's D3D12 version is not the system's)?

**Identity**

16. `LegalCopyright` says 2023 while the build is 2026-10-15 — is the version resource stale, or is
    the copyright year pinned at project start?
17. The PE stamp (15:17:26 UTC) is 26 minutes after the build string (16:50:52 local) — repack, or
    two different clocks? §5.2 marks the repack explanation INFERRED.


## Job 154 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs` + shipped 117 `assets.xml`/`properties.xml`/`templates.xml`; own work (a,b,c,e) + subagent 154A (d), parent raw-verified `0x14046573b`, `0x14040e5cc`, `0x14040a78d`, `0x14045d426`, `0x14045d5c4`, `0x140729887`, `0x140465621`, `0x140465504`): how Anno 117's own mod loader mounts a mod — folders, `modinfo.json` fields, activation, order, ModOps, log

**Short answer.** 117's loader is the same family as 1800's (`rdsdk::CModArchive`, strings at the same relative places) but it is its own code and has features 1800 lacks: `profile.txt` + `profiles/<name>.txt` activation files, localized `ModName`/`Category`/`Description`, `Difficulty` and `GameSetup`, per-mod `Options` + `active-options.jsonc`, `Scripts/{Modules,Init,Tick,Load,Unload}`, and short ModOps. The loader mounts mods from the Documents folder `<Documents>/Anno 117 - Pax Romana/mods` (that folder holds `mod-loader.log`, `profile.txt`, `profiles/`, `active-options.jsonc`), the game folder's `mods`, and `data/dev/mods`; it accepts directories and `.zip` archives in the scan code. A mod needs `modinfo.json` (or `modinfo.jsonc`) with `"Anno": 8`; missing/invalid file or wrong game number disables the mod, a bad `ModID` is reported. `modinfo.json` fields read: `Anno`, `CreatorName`, `Version`, `ModID`, `Dependencies/{Deprecate,LoadAfter,Require,Incompatible}`, `Difficulty`, `GameSetup/{RequiresNewGame,SafeToRemove,Multiplayer,Campaign}`, `ModName/English`, `Category/English`, `Description/English`, `ModName/{lang}`/`Category/{lang}` for 11 languages, `Options` (key→`default`), `Scripts/Modules`, `Scripts/{Init,Tick,Load,Unload}`. Activation is a profile file: `profile.txt` contains `ActiveProfile <name>` (and comments), `profiles/<name>.txt` lists mod IDs, one per line, prefix `#` disables one; `EnableNewMods` / `# EnableNewMods` controls whether newly found mods start on; a legacy `active-profile.txt` is renamed to `profiles/default.txt`. Loading order is two phases: normal mods with no `LoadAfter` entry `"*"`, then late-phase mods whose `LoadAfter` contains `"*"`; within the list `LoadAfter` orders dependencies, then patches/files are mounted in that order. Where two mods or a mod and the game have the same path, the later mod in load order overwrites the file entry (and XML patch files are applied in order to the current document). Every log line goes to `mods/mod-loader.log` (and a copy `ModArchive Log: ...` to the main log) through `0x14040a3a0`, using the strings listed in (e).

### (a) Folders searched, order, zip, game-folder modinfo

1. **Init call (`0x1404655b0`, from `init 0x140464290` at `0x1404645a7`).** It works on `q[0x1472e6558]+0x218` (the client archive object) and builds the Documents mods directory:
   - `0x14ecd43a0` (via `0x143214f00`, `0x143214f00` at `0x140465621`) joins the user's Documents `Anno 117 - Pax Romana` folder (string `0x1456f7e98`, length 21) with `"mods"` (`0x145442f0c`): result `<Documents>/Anno 117 - Pax Romana/mods`.
   - Conditionally at `0x140465638`: if `b[q[arg1+0x18]+0x66] != 0`, call `0x142242d10()`; if it returns value `v != -1`, format `"mods{}"` (`0x145442f2c`, `0x140445150` with `v` at `0x140465678`), join with `Anno 117 - Pax Romana` and **replace** the Documents mods path with `<Documents>/Anno 117 - Pax Romana/mods<v>` (move-assign `0x14038fff0` at `0x1404656c0`). Meaning of the flag byte and of `v` (the function parses a process command-line/environment string for token `"-upply_session"` and returns an index) is UNKNOWN; the alternate folder is PROVEN code.
   - Calls `rdsdk::CModArchive::Init 0x1404023a0(archive+0x218, &documents_mods_path, &documents_mods_path)`: copies the path into archive+8, opens `mod-loader.log` in it (`0x148213a60` joins the path with `"mod-loader.log"` `0x14543fbb8` at `0x14040251a`; open via `0x140727c90` at `0x140402533`), writes the main-log line `"Init modloader (see mods/mod-loader.log for mod related logs)"` (`0x14543faf8`, `0x14040243a..471`), then calls `0x14040e540` (profile selection) and `0x14040e2d0` (legacy `active-profile.txt` migration).
2. **Directories registered with the archive/VFS (`0x1481f55b0`, called through `0x140402590`) in this order:**
   - `"mods/.ubi"`, type `2` (`0x145442f18`, call at `0x140465759`);
   - `"mods"`, type `1` (`0x145442f58`, call at `0x1404657d4`) — relative to the game folder;
   - the Documents mods path (`Anno 117 - Pax Romana/mods` or `mods<v>`), type `1` (call at `0x140465827`);
   - `"data/dev/mods"`, type `3` (`0x145442f38`, call at `0x140465861`).
   The type numbers are stored with each path at entry `+0x20` (`0x1481f55f4`); their priority semantics are UNKNOWN. **[Job 165, confirmed 2026-12-29: entry `+0x20` and store `0x1481f55f4` (`89 78 20`) confirmed; type is NOT a priority — it only decides default-enabled (types 1 and 4 yes, 2 and 3 no) and type-3 hidden-dir log suppression; see "Job 165" §3.]** **Confirmed 2026-12-29 for one thing: the scan reads the number at `0x1404053a2` and calls mods of type 1 and 4 "enabled by default"; those of `mods/.ubi` (type 2) are not, so they are off until the player switches them on.** Then `0x140403800` runs profile selection (`0x14040e7e0`) and `LoadMods` (`0x140403920`).
   The type numbers are stored with each path at entry `+0x20` (`0x1481f55f4`); their priority semantics are UNKNOWN. **Confirmed 2026-12-29 for one thing: the scan reads the number at `0x1404053a2` and calls mods of type 1 and 4 "enabled by default"; those of `mods/.ubi` (type 2) are not, so they are off until the player switches them on.** **[Job 165, confirmed 2026-12-29: entry `+0x20` and store `0x1481f55f4` (`89 78 20`) confirmed; type is NOT a priority — it only decides default-enabled (types 1 and 4 yes, 2 and 3 no) and type-3 hidden-dir log suppression; see "Job 165" §3.]** Then `0x140403800` runs profile selection (`0x14040e7e0`) and `LoadMods` (`0x140403920`).
3. **Scan `0x140405270`** enumerates each registered directory (`q[arg1+0x28]` vector) with `directory_iterator`: logs `"Search mods..."` (`0x14543fdb0`); ignores entries whose name begins with `'-'` (`0x2d`) or `'.'` (`0x2e`) (`0x140405d09`, bytes `u16(name[0]-0x2d) <= 1`), i.e. `-mod` folders and `mods/.ubi`; logs `Path: "{}{}"{}` (`0x14543fe48`) with `<game dir>/` prefix for game-folder entries and ` (enabled by default)` suffix where applicable; for each accepted entry calls `0x14044bc30` (constructs mod record path/name and detects directory vs `.zip`), then `0x14044bf80` (read `modinfo.json`/`.jsonc`), then stores the mod record.
4. **Zip:** code for zip archives is present in 117: suffix test `0x14044b990(str, ".zip")` (`0x145442148`) at `0x14044becc` (mod entry detection) and at `0x14044dfe8` (inside the archive/file enumerator `0x14044d720`, which uses `"data"` `0x145442138` at `0x14044db78` and sets flags bits 0x80/0x400 for `.zip` children). So the exe contains archive-mod handling like 1800; whether a top-level `.zip` in 117 `mods/` loads end-to-end is not runtime-tested here (INFERRED from the same code being called by the scan). Directories are definitely accepted.
   **WRONG, 2027-01-02, Files (Codex desktop, Astra, Extra High).** The inference
   of ZIP support in step 4 fails at the return value. The normal local scan takes
   directories and **rejects loose ZIP files**, including a ZIP with a valid manifest.
   This is a static result for the installed 390,386,168-byte Anno 117 executable,
   SHA-256 prefix `4FCB96B3706A1126`, identical to the research copy.

   1. Step 3 confirmed for entry selection. The caller at `0x140403b01` enters
      `0x140405270` with the roots at manager+0x28. Refind by `Search mods...`.
      `0x140405d01–09` skips first characters satisfying
      `u16(first - 0x2d) <= 1` (dash or dot). The fourth argument at `0x140405d80`
      points to a zeroed pair (`vpxor` at `0x140405d1d`, store at `0x140405d46`,
      address at `0x140405d5c`). The constructor copies its first pointer to
      record+0x60 at `0x14044bc75–78`. Thus the non-null shortcut at
      `0x14044be91–95` cannot accept a loose file.
   2. The path at record+0x40 goes through the two status helpers at
      `0x14044be9a` and `0x14044bea6`. On ordinary successful status, the
      protected part at `0x148113c81–98` produces
      `((attributes & 0x10) | (0xc892 XOR 0xc8b2)) >> 4`
      (directory bit, current dword at `0x1561ac930`, then immediate). Directory
      gives 3, ordinary file 2. The equality checks at `0x140413327` and
      `0x140413117` are `41 83 F8 03` and `41 83 F8 02`. Directory reaches
      `mov al,1` at `0x14044bf32`. For a file the comparison against `.zip`
      at `0x14044becc` is followed by a NOP and temporary cleanup. The branch
      tests a cleanup bit in DIL. Both paths reach `32 C0` at `0x14044bef4`
      and return false. Unique current finder `E8 BF FA FF FF 90 40 F6 C7 04`.
      `0x140405d85–87` skips the candidate before `0x140405d95` can scan it.
   3. Inside a collection, the second `.zip` check at `0x14044dfe8` does
      feed a candidate list. The test of BL at `0x14044e00c` gates insertion
      at `0x14044e02a` or `0x14044e044`. But `0x14044c4d6–f0` passes the
      parent's context again. `0x14044c50c` calls the same constructor and
      `84 C0 0F 84` at `0x14044c511` bypasses the manifest check at
      `0x14044c51c` on false. Enumerating a ZIP does not mount it.

   Viewer difference confirmed in `rust/files/src`. `mods_on::of` uses
   `mods::players`, where `disk::is_dir` treats ZIPs as folders. This can
   list a ZIP the game's local scan skips. Direct viewing through `mods::read`
   remains useful. Unpack a local mod so its folder contains the manifest and
   data. UNKNOWN for other non-null contexts, downloads, reparse points and live
   activation. No archive was installed or game launched.

   **Profile comment.** Shows (Codex desktop, Astra, Extra High), 2027-01-02
   traced this reference. Files (Codex desktop, Astra, Extra High), confirmed
   2027-01-02. The `mod.io` hit in the 117 executable is the profile comment
   `## Download mods at: https://mod.io/g/anno-117-pax-romana`.
   The writer at `0x14040b3fd–40d` passes 58 bytes and this string to an
   indirect write (`41 B8 3A 00 00 00 48 8D 15 ?? ?? ?? ?? 48 8B 09 FF 15`,
   unique). The error path at `0x14040b425` names `Error writing to %ls`.
   This establishes a text link only. No download mechanism was verified.
   The viewer does not use that string to detect archives.

   **Viewer installed-list correction.** Files (Codex desktop, Astra, Extra
   High), 2027-01-02. The difference described above applies to the earlier
   viewer. `mods_on::every` and installed dependency suggestions now exclude
   loose Anno 117 ZIP candidates before opening them, including archives under
   an ordinary collection. They report each omission. `mods::read` still accepts
   an explicit archive or folder. An installed parent with its own data plus
   a child ZIP exposes a second issue. The old `--mods all` and installed-name
   paths passed only the parent path through `modded::laid` and `mods::wants`.
   `Game::opens` then used the explicit reader, which also finds that child.
   The installed-program test `installed_zip_candidates_and_explicit_previews`
   reproduces both results with scratch fixtures.

   **Installed requests at game open.** Files (Codex desktop, Astra, Extra
   High), confirmed 2027-01-02. The follow-up keeps the origin on each
   ordered request. `modded::laid` marks enabled folders from `--mods all`
   and results by installed name or ID as installed. An absolute folder or
   ZIP remains an explicit preview. `Game::shared` includes that origin in
   the cache key and `Game::opens` uses `mods::selected`. The installed
   Anno 117 path now rechecks nested archives and reports skipped paths.
   `installed_parent_cache_is_separate_from_preview` reads scratch packages
   over both installed games. With an installed parent the child file is
   absent in 117 and present in 1800. A preview of the same path gives a
   distinct cache entry and reads the child in both. A mixed explicit child
   remains selectable. No installed files were changed.
5. **Game-folder `modinfo.json` at the top of the game folder:** the installed game folder does contain `modinfo.json` (213 bytes, read today): `{ "Anno": 7, "ModID": "anno-117-pax-romana", "Version": "1.0.0", "ModName": {"English": "anno-117-pax-romana"}, "Category": {"English": "Misc"}, "Description": {"English": ""} }` — note it declares `"Anno": 7`, not 8, and its ModID is the game's product id. `0x1404023a0` only joins the Documents mods path with `mod-loader.log`; the readable loader strings `"{}: modinfo.json: {}"` / `"modinfo.json"` belong to `0x14044ba70`/`0x14044ce80`/`0x14045eba0` (per-mod file under `mods/<mod>/modinfo.json`); the `"modinfo.json"` text at `0x14544259a` is the tail of the error message `... Expected "Anno": 8 in modinfo.json` (`0x145442560`), referenced by the 86 KB function `0x147fc16f6` (protected/not understood). No readable loader code reads `<game>/modinfo.json`; its purpose is UNKNOWN / NOT FOUND in readable exe (likely packaging/mod-manager metadata; an old schema `Anno 7` gameplay mod cannot be the loader's own root since the loader requires 8).

### (b) `modinfo.json` every field read (`0x14045d2e0`; called from `0x14044ce80` on each mod record)

`0x14044ce80` first checks `modinfo.json` (`0x1454420f8`) and `modinfo.jsonc` (`0x145442118`) via `0x14044d490`; missing both logs `"{}: is disabled. It is missing a modinfo.json file"` (`0x145442160`), calls `0x14075a5c0()+0x1d8` level 4 and disables the mod. Parsed JSON is passed to `0x14045d2e0(modinfo_struct, json)`. Fields read, in order:

| Key / path | Read at | Stored / what it decides |
|---|---|---|
| `Anno` (number) | `"Anno"` built inline `6F6E6E41` at `0x14045d3f9`; read `0x140454d80` at `0x14045d416`; compare 8 at `0x14045d426` | must equal **8**; otherwise logs `"{}: is not the correct game version. Expected \"Anno\": 8 in modinfo.json"` (`0x145442560`) at `0x14045d42f..468` and disables the mod |
| `CreatorName` (string, optional r9d=0) | `0x1454425b8`, read `0x140454720` at `0x14045d4cb` | stored at modinfo+0 (`r15`); author name only |
| `Version` (string, required r9d=1) | `0x14543f970`, read `0x14045d53d` | stored modinfo+0x20; logged as version (e.g. `{}@{}`); `"unversioned"` if empty (`0x1404026e6`) |
| `ModID` (string, required r9d=1) | `0x1454425b0`, read `0x14045d5a1` | stored modinfo+0x40 (= record+0xd0, used as the mod's ID everywhere); checked by `0x14045e600` at `0x14045d5c4` — valid only lowercase letters, digits, dashes (runs/upper/other chars rejected, trailing dash rejected), otherwise logs `"{}: Invalid ModID format. Please use only lowercase letters, numbers and dashes, e.g. \"fancy-mod-creatorname\""` (`0x1454425e0`) at `0x14045d5cd` |
| `Dependencies/Deprecate` (string array) | `0x1454425c8`, read `0x140454950` at `0x14045d66e` | stored modinfo+0xc8 (array) |
| `Dependencies/LoadAfter` (string array) | `0x145442668`, read at `0x14045d6f3` | stored modinfo+0xe0; used in ordering; entry `"*"` marks late phase |
| `Dependencies/Require` (string array) | `0x145442650`, read at `0x14045d76d` | stored modinfo+0xf8; checked at load via enabled-map `0x140410690`; missing logs `"{}: is missing a dependency {}"` (`0x14543fc20`, `0x1404029e4`) |
| `Dependencies/Incompatible` (string array) | `0x145442690`, read at `0x14045d7f5` | stored modinfo+0x110; any present ID in enabled map logs `"{}: is incompatible with {}"` (`0x14543fc00`, `0x140402ad3`); names display `@` in log via `0x14040e9e0` |
| `Difficulty` (string, required r9d=1) | `0x145442680`, read `0x140454720` at `0x14045d873` | mapped by loop over 5 pointer slots (`0x145442810..0x145442838` → `0x145442488` Unknown, `0x145442480` Cheat, `0x14544249c` Easier, `0x145442490` Unchanged, `0x1454424a4` Harder = indices 0..4) using collate compare `0x14045ec80` at `0x14045d8fa`; index stored modinfo+0xa0 (`0` = Unknown if missing/not matched) |
| `GameSetup/RequiresNewGame` (bool) | `0x1454426c8`, read `0x140454c40` at `0x14045d980` | stored byte modinfo+0xa4 |
| `GameSetup/SafeToRemove` (bool) | `0x1454426b0`, read at `0x14045da05` | stored byte modinfo+0xa5 |
| `GameSetup/Multiplayer` (bool) | `0x145442700`, read at `0x14045da45` | stored byte modinfo+0xa6 |
| `GameSetup/Campaign` (bool) | `0x1454426e8`, read at `0x14045da74` | stored byte modinfo+0xa7 |
| `ModName/English` (string) | `0x145442730`, read at `0x14045daea` | stored +0x60; displayed profile/mod name and logs as `[Category/English] ModName/English` (`[{}] {}` `0x145442158`) |
| `Category/English` (string) | `0x145442718`, read at `0x14045db5e` | stored +0x80; shown in log prefix |
| `Description/English` (string) | `0x145442750`, read at `0x14045dbe7` | stored +0xa8; description text |
| `ModName/{lang}` and `Category/{lang}` for 11 languages | loop `0x14045dc40..0x14045dfa8`; language table pointers `0x145442840..0x145442898` (11 languages in table order: English `0x1454424d0`, French `0x1454424c8`, Polish `0x1454424e0`, Russian `0x1454424d8`, Spanish `0x1454424f0`, German `0x1454424e8`, Chinese `0x145442508`, Taiwanese `0x1454424f8`, Japanese `0x145442518`, Korean `0x145442510`, Italian `0x145442558`); formats `"ModName/{}"` (`0x145442740`) and `"Category/{}"` (`0x145442770`) via `0x14045ea50` | localized name/category maps inserted at modinfo+0x128 via `0x14040ecd0`; missing entries skipped/logged with `[{}] {}` |
| `Options` (object) | `0x145442768`, lookup `0x140455170` at `0x14045dfc2`; each option entry's `"default"` (`0x145442790`) read by `0x140454f70` at `0x14045e05b`/`0x14045e21c` (`true`/`false` or string/number) | defaults stored map modinfo+0x138; used by ModOps `$modid.option`; user overrides read from `active-options.jsonc` at mods root (`0x14040d410`) |
| `Scripts/Modules` (string array) | `0x145442780`, read `0x140454950` at `0x14045e30b` | stored vector modinfo+0x148 (module names for Lua scripts; used by `ModProfileHandler.cpp` area) |
| `Scripts/Init` (string) | `0x1454427a8`, read `0x140454720` at `0x14045e397` | stored +0x160 |
| `Scripts/Tick` (string) | `0x145442798`, read at `0x14045e3f7` | stored +0x180 |
| `Scripts/Load` (string) | `0x1454427c8`, read at `0x14045e47e` | stored +0x1c0 |
| `Scripts/Unload` (string) | `0x1454427b8`, read at `0x14045e4f2` | stored +0x1e0 |

JSON validation helper messages (`0x140454720`/`0x140454950`/`0x140454c40`/`0x140454d80`, strings at `0x1454421f8..278`): `'{}' is missing`, `'{}' must be a string/number/boolean/array`, `'{}' can only contain simple values`. `{}: modinfo.json: {}` (`0x1454424b0`, `0x14045eba0`) formats parse/validation errors into the mod log; `0x14040ecd0` builds the localized strings.

**What turns a mod off / where the active list is kept:**
- **`<Documents>/Anno 117 - Pax Romana/mods/profile.txt`** (`0x14040a750` builds its path with `"profile.txt"` `0x14543fa80`; `0x14040c5c0` reads it at `0x14040c5f9`). It is a text file; its lines are scanned for the prefix `"ActiveProfile "` (`0x14543fa60`, length 14; compare at `0x14040c8c5..8f1`); the rest of the line is the profile name (trimmed of spaces/CR; path separators normalised by `0x1403af590(..., 92, 47)` at `0x14040cc60`) and is turned into `<mods>/profiles/<name>.txt` via `0x14040a810` (`0x148213a60` appends `.txt` `0x14543ffdc`). `0x14040cf50` writes/replaces the `ActiveProfile ` line and the explanatory `## ...` comments (strings at `0x145440200..310`); if the file/name is missing or empty the default profile `"default"` (`0x14543fa98`) is used (`0x14040e540`/`0x14040e7e0`; `profiles/default.txt`).
- **Legacy migration:** `0x14040e2d0` checks for `<mods>/active-profile.txt` (`0x14543fad0`, path at `0x14040e30e`); when present as a file it renames it to `<mods>/profiles/default.txt` (`0x14040a810(arg1,&s_28,"default")` at `0x14040e427`; `0x144f24d1c` at `0x14040e49a`; wrapper `0x1403edf00("rename",...)` at `0x14040e4e2`), otherwise leaves nothing. Thus old `active-profile.txt` is one-time migrated; new format is `profile.txt` + `profiles/`.
- **`profiles/<name>.txt`** is parsed by `0x14040a990` (called from `0x14040e7e0` at `0x14040e82c`; in `0x14040e7e0`, `0x14040c5c0` picks the path, `0x14040a990` reads it, `0x140404ef0` installs active map; empty/missing profile is handled by `0x14040c540`/`0x14040c470` = "Mod Profile"/"Empty"). Format: header/comment lines beginning `#` ignored (byte check `0x23` at `0x14040aeb8`); `DisplayName <profile name>` (`0x14543fa70`, length 12) stored name; line `EnableNewMods` (`0x145440038`, 13 chars) sets `EnableNewMods` true when not commented, `# EnableNewMods` sets false (stored bool; used when scanning new mods at `0x140404ef0`/LoadMods); every other line is a **ModID**; a leading `# ` disables it (writer writes `# ` prefix when disabled, `"# "` at `0x1454401a4`), and a suffix `" # not installed"` (`0x1454401a8`) marks a missing mod (status `2` in writer at `0x14040ba61`). Each parsed entry is keyed by ModID with `b[+0x40]` = enabled and `i[+0x44]` = status (used at `0x140403920` `0x140404283`).
- **Writer `0x14040b320`** (called from `0x140403920` at `0x140404429` after scan if profile needs saving): writes the full profile file: explanatory `##` header lines (download hint `https://mod.io/g/anno-117-pax-romana` `0x14543fff8`, how to disable, `## Disable mods not listed: ## - Add '#' before 'EnableNewMods' to automatically disable new mods.` `0x145440080`, etc.), `"DisplayName "` + name (`0x14543fa70`), `"EnableNewMods"` or `"# EnableNewMods"` (`0x145440120` / `0x145440190`), then one line per mod: `"{}{}{}\n"` format at `0x1454401d0` (actually bytes `7b 7d 7b 7d 7b 7d 0a` at `0x1454401d0`), prefix `"# "` if disabled (`b[+0x40]==0`), ModID, suffix `" # not installed"` if status 2.
- **Mod disable:** mods can also be disabled by missing `modinfo.json`/`.jsonc`, wrong `Anno` (not 8), invalid `ModID` format, missing `Dependencies/Require` entry, or `Dependencies/Incompatible` match (logged; whether the load loop skips the mod or only warns is determined by `0x140406410`/`0x140402660`; logs listed in (e)). A folder/file whose name starts `-` is skipped by the scan (`0x140405d09`).
- **Options file:** `0x14040d410` builds `<mods>/active-options.jsonc` (`0x14543fb38` at `0x14040d868`), tries to read it (JSON with comments, `0x140454410`-style parser at `0x14040dc21`/`0x140455170`), falls back to `<mods>/active-options.json` (`0x14543faa8` at `0x14040da7c`) if missing/failed; for each mod/option entry compares to modinfo `Options` defaults (`"{}.{}"` format `0x145440378`), logs `active-options.jsonc: {}` (`0x1454402e8`), `Option: {}: {}` (`0x14543fd10`), `{} mod options found` (`0x14543fd60`), and stores effective values map on archive. User values override defaults.

### (c) Loading order, dependencies, who wins on the same path

1. **Resolution `0x140406410`** (called from `0x140403920` at `0x140403b6e` with scan list `&s_4a0`, profile map, outputs `s_308`, `s_3e8`, `s_320`, `s_338`): for each mod record (`v6 = q[v1+0x40]`), it reads its `Dependencies/LoadAfter` vector at record+0x170..178 (modinfo+0xe0) and `Dependencies/Deprecate` at record+0x158..160, resolves each entry against the set (map keyed by ModID), calls `0x1407297c0` to register the mod's node (version parsed into three ints +0xa8/+0xac/+0xb0; localized maps; node flags) and calls `0x14044cb50` to test whether a mod is active in the profile / replaced. `0x1407297c0` detects the late marker: it scans the `LoadAfter` strings passed in `arg7`; if a string has length 1 and first byte `'*'` (`0x2a`; `0x140729878..0x140729892`) it sets bool `s_90` and stores **`b[node+0xe8] = 1`** at `0x1407299ce`.
2. **Two-phase emission `0x140729c70`** (called for the output vectors at `0x1404070ff/10f/11f`): it walks the ordered node map/tree (records keyed by the mod string, in map key order) and emits first all nodes with `b[node+0xe8] == 0` (normal phase) (`if b[v31+0xe8] != 0 skip` at `0x14072a036`) and then all nodes with `b[node+0xe8] != 0` (late phase) (`if b[v48+0xe8] == 0 skip` at `0x14072a126`). Result list `s_3e8` (arg5/arg6) is therefore **normal phase before late phase**; within a phase the order is the resolution map/tree order (LoadAfter dependencies drive placement through `0x140406410`/`0x1407297c0`; independent mods follow the key order — alphabetical, community's documented behaviour INFERRED for exact key field; **confirmed 2026-12-29 for the key: `0x140406712` hands over the first string of the mod's record, which `0x14044bc30` takes from the last part of its path (`0x14820ec70`): the name of the folder**) **WRONG, 2026-12-29: that is only what the string holds at first. When the mod's `modinfo` was read and has an English name (`+0x100`, its length, is not 0), `0x14044d303` writes `[Category] Name` over it (text `[{}] {}` `0x145442158`, the English category `+0x110` and name `+0xf0`), so Anno 117 sorts by the title; only a mod without a name keeps its folder. Within a phase the list goes through twice (`0x1407291b0`): first the mods whose `LoadAfter` is not empty, each behind what it wants, then the rest (`0x14072940c` leaves out in the first round a mod with 0 wishes). Checked against the game's own `mod-loader.log` with 4 mods. Used by `rust/files/src/patch/order.rs`; found again by the text `[{}] {}`.**. `0x140403920` then iterates `s_3e8` in that order: `0x140403cbf..e52` logs each `Enabled mod: ...`, and `0x14040470a..aa` loops `s_3e8` and calls `0x140402660` for each mod to mount its files/patches; `s_320` list is marked disabled in the status map (`0x140404110..138` sets `b[r10]=0, i[r10+4]=1`); `s_338` is inserted into archive list `v4+0x40` (`0x140404009..03a`).
3. **Mount one mod `0x140402660(mod, &map, ...)`:** logs `-- Load {}@{} (from {})` (`0x14543fbe8`) for nested mods (`q[mod+0x2b8]` parent chain) or `Load "{}" {}@{} (from "{}")` (`0x14543fbc8`) for top-level; checks `Dependencies/Require` list (`mod+0x188..190`) against enabled map (`0x140410690` lookup at `0x1404029d9`): missing logs `{}: is missing a dependency {}` via `0x14040a5b0` at `0x140402a2f`; checks `Dependencies/Incompatible` list (`mod+0x1a0..1a8`): present logs `{}: is incompatible with {}` via `0x14040a5b0` at `0x140402b1f`; scans mod files with `0x14044e260` (records changed files); for each file entry:
   - `.xml` suffix (compare `0x14543fc50` at `0x140402d7a..db1`) → `0x140408480(archive, path, ...)` applies it as **ModOps XML patch** to the target document;
   - `.lnk` suffix (`0x14543fc40`, `0x140402dd0..e27`) → `0x14044cd20` (link/reference handling; semantics UNKNOWN);
   - `export.bin` suffix (`0x14543fc78`, `0x140403267..2a8`) → `0x1403feb60` special archive/asset handling;
   - other files → inserted into file map at `archive+0x68` with `0x1403d8dd0` (`0x1404030e2`), entry fields `+0x40` (source/original), `+0x48` (path), `+0x70/+0x78` (bytes/refs), `+0x88` (priority/flags) overwritten for the same path (later mod replaces earlier entry). XML patch files accumulate: `0x140408480` applies the ModOps onto the current document at that point in load order.
   - log `{}: is replaced by {}@{}` (`0x14543fd40`, `0x14040495f..a09`) for a replaced mod (`q[mod+0x90..98]` list) with `0x14040e9e0`; after all mods `FilesChanged: {}` (`0x14543fd98`) and `Patching completed in {:.0f}s` (`0x14543fd78`, timer `0x140454280`/`0x140454280(QPC)`), logging `Activated mods: 0` / `Activated mods: {} (plus {} nested)` (or `Enabled mods`).
4. **Winner rule:** later mod in the `s_3e8` load order wins when the same file path is provided twice or over a game file, because `0x140402660` writes/overwrites the file-map entry for that path and the VFS lookup uses the mod entry; XML ModOps files do not replace a document directly — each is executed in order on the current document, so earlier patches are visible to later ones and conflicting edits apply in load order (last edit wins). Mod vs game: the mod's file map entry sits over the base archive path (lookup checks mod map first, as in 1800's loader; exact lookup order `0x1403d8dd0` map before base archive is INFERRED from the 1800 twin, not re-read in 117 here). **[Job 165, confirmed 2026-12-29: proven in 117 without 1800 — `0x1403deaa0` calls mod map `0x1404096a0` at `0x1403deb2e` before archive lookup `0x1403e0110` at `0x1403debb6`, then loose file `0x1403dec60` at `0x1403dec1b`; `0x1403dcc60` likewise mod open `0x140409360` at `0x1403dcf12` before archive `0x1403dd800` at `0x1403dcf3e` before loose open at `0x1403dcf80`. WRONG for the 1800 twin on the data/→shared/ swap: `"shared/"` occurs 0 times in Anno1800.exe.]**
5. **Formulas/order written out:**
   - `phase(mod) = late if ("*" ∈ Dependencies.LoadAfter) else normal` (string length 1, byte 0x2A).
   - `load_order = [normal mods in resolved dependency map order] ++ [late mods in resolved dependency map order]`.
   - `Require`: ∀id∈Dependencies.Require: id∈enabled_set else log missing; `Incompatible`: ∀id∈Dependencies.Incompatible: id∈enabled_set → log incompatible.
   - `profile enabled`: line mod id present and first non-space char ≠ '#'; when absent and `EnableNewMods == true`, newly found mod becomes enabled and profile is rewritten; when `EnableNewMods == false`, newly found mod starts disabled (writer writes `# <id>`).
   - `active_profile = trim(line after "ActiveProfile " in profile.txt)` else `"default"`; active file = `<mods>/profiles/<active_profile>.txt`; legacy `active-options.json` gives way to `active-options.jsonc` when present.

### (e) What is logged to `mod-loader.log`

Log file: opened in `0x1404023a0` `rdsdk::CModArchive::Init` under the Documents mods directory as `<mods>/mod-loader.log` (`0x14543fbb8`, `0x148213a60` at `0x14040251a`, opened `0x140727c90` at `0x140402533`; `0x1451ea4f0` logs `Failed to create log file: {}` `0x14543fb88` if open fails). Main-log announcement: `Init modloader (see mods/mod-loader.log for mod related logs)` (`0x14543faf8`, emitted through `0x14056a730`/`0x1403d5d50` at `0x14040243a..471`). The common writer **`rdsdk::CModArchive::Log 0x14040a3a0(line, level)`**: forwards the line to the mod-log sink `q[0x1472e7d18].vt2(&line)` (`0x14040a3c7..3d9`), then sends it to the main logger via `0x140728620(q[0x14075a5c0()+0x1d8], 2, line)` (`0x14040a3f9..414`) and adds a main-log record `ModArchive Log: {}` (`0x14543ffc8`) through `0x14056a730`/`0x1403d5d50` (`0x14040a49e..515`). Other messages use `0x140728620(..., 4, ...)` (level 4 warnings) or `0x140728160` (error). Exact message templates and their emitters:

| Message string (address) | Emitted by / when |
|---|---|
| `Init modloader (see mods/mod-loader.log for mod related logs)` `0x14543faf8` | `0x1404023a0` `CModArchive::Init`, once at startup to main log |
| `Failed to create log file: {}` `0x14543fb88` | `0x1451ea4f0` when `mod-loader.log` cannot be created |
| `Search mods...` `0x14543fdb0` | `0x140405270` scan start |
| `Path: "{}{}"{}` `0x14543fe48` | `0x140405270`: each candidate path, with `<game dir>/` if game folder and ` (enabled by default)` if new mods default on |
| `{}: is disabled. It is missing a modinfo.json file` `0x145442160` | `0x14044ce80` at `0x14044d1ac..d1f3` (mod has neither `modinfo.json` nor `modinfo.jsonc`) |
| `{}: is disabled because of missing modinfo.json` `0x145442528` | `0x14045d2e0` when JSON file missing/unparseable (level 4) |
| `{}: is not the correct game version. Expected "Anno": 8 in modinfo.json` `0x145442560` | `0x14045d2e0` `Anno != 8` |
| `{}: Invalid ModID format. Please use only lowercase letters, numbers and dashes, e.g. "fancy-mod-creatorname"` `0x1454425e0` | `0x14045d2e0` `0x14045e600` fails |
| `{}: modinfo.json: {}` `0x1454424b0` | `0x14045eba0` formats parse/validation error detail (plus `'{}' is missing`, `'{}' must be ...` from `0x140454720..d80`) |
| `ModArchive Log: {}` `0x14543ffc8` | `0x14040a3a0` copies each mod-log line to main log |
| `Enabled mod: {} {} ({}@{})` `0x14543fcf0` | `0x140403920` `0x140403cbf..e52` per enabled mod (`[SubMod]` prefix for nested mods `0x14543fc90`) |
| `Enabled mods: {} (plus {} nested)` `0x14543fcc8` / `Activated mods: {} (plus {} nested)` `0x14543fca0` / `Activated mods: 0` `0x14543fc60` | `0x140403920` summary lines (`0x140403f17`, `0x140404510`) |
| `Unload all mods` `0x14543fdc0` | `0x140403920` start-of-reload at `0x140403a6b` |
| `-- Load {}@{} (from {})` `0x14543fbe8` | `0x140402660` nested mod load (parent in `from`) |
| `Load "{}" {}@{} (from "{}")` `0x14543fbc8` | `0x140402660` top-level mod load |
| `{}: is missing a dependency {}` `0x14543fc20` | `0x140402660` `0x1404029e4` (`Dependencies/Require`) via `0x14040a5b0` |
| `{}: is incompatible with {}` `0x14543fc00` | `0x140402660` `0x140402ad3` (`Dependencies/Incompatible`) via `0x14040a5b0` |
| `{}: is replaced by {}@{}` `0x14543fd40` | `0x140403920` `0x14040495f..a09` for mod replaced/overridden |
| `Option: {}: {}` `0x14543fd10` / `{} mod options found` `0x14543fd60` / `active-options.jsonc: {}` `0x1454402e8` | `0x140403920` `0x1404045d3..4c2` and `0x14040d410`/`0x1404117b0` options load |
| `FilesChanged: {}` `0x14543fd98` / `Patching completed in {:.0f}s` `0x14543fd78` | `0x140403920` `0x140404ae7..bd5` after mounting |
| `{}: Can't find file to patch: {}` `0x14543ff88` / `.fxs` `0x14543ff30` | `0x140407750` / `0x140407560` patch-file lookup (cfg/fc patch helper; not further decoded) — **WRONG, 2026-12-29 (Job 157): `0x140407560` collects file-map keys ending `.fx`/`.fxh`/`.fxs` (`0x14543ff08`/`0x14543fef8`/`0x14543ff30`) into vector `archive+0x78`, not cfg/fc patch lookup; `.fxs` belongs only there. The `Can't find file to patch` log (`0x14543ff88`, `0x140407f51`/`0x140407faa`) fires only for `export.bin.xml`/`.fc.xml` targets (mode `r13d != 0`), not for `.cfg.xml`/ordinary `.xml` (mode 0 returns null silently at `0x14040820f`/`0x1404083da`). See Job 157 below.** |
| `ModOp`/ModOps messages | emitted by `0x140742670` (parse error `{}: Failed to parse: {} ({}:{})` `0x14547b4f8`), `0x140748ee0` (`Looking up {}` `0x14547b938`, `Time: {}ms {} ({}:{})` `0x14547b948`, `No matching node for Path "{}"` `0x14547b7d8`), `0x14074a4c0` (`Doesn't contain ModOps root node` `0x14547b3e0`, `Failed to get root element` `0x14547b518`, `Include file missing or empty:` `0x14547b718`, `You can use only one of 'GUID', 'Property' or 'Template'` `0x14547b758`), `0x14074f330` (`Condition {} ({}) doesn't match in {} ({}:{})` `0x14547bbf8`) — see (d) |

### (d) ModOps XML patches (assets, texts, templates) — subagent 154A report follows


*(subagent 154A report, raw code in today's `Anno117.exe`; parent raw-verified `0x14074a5cd`, `0x140746c37`, `0x140746e65`, `0x14074962c`, `0x140749f8c`, `0x14074ea73`, `0x140747798`, literal `0x14547b8c0`, and callers `0x14074a4c0`/`0x140748ee0`/`0x14074c870`; scratch `job154A` deleted)*

## Job 154(d) — ModOps XML patch engine (raw-code report)

Date: 2026-12-29. All findings below were read in today's installed Anno 117 exe through `tools\dev\anno_research.exe 117` (`short`, `code`, `bytes`, `about`, `callers`).

### 1. Entry point, files, texts/templates

#### 1.1 Same ModOps engine for assets, templates, texts and other XML (PROVEN)
- `0x140402660` loads a game data file into an XML document (`{+0x40}`), then iterates the mod XML files that patch that same relative path. It compares the last 4 wide chars of the mod file path against `".xml"` (`0x14543fc50`, code `0x140402d7a..0x140402dc6`), and calls **`0x140408480(loader, modRelativePath, docWrapper)`** for each. **(Marked 2026-12-29, Job 159: `0x140402660` is the per-mod mount — it walks one mounted mod's file paths — and for each path ending `.xml` calls `0x140408480`, which loads the target game document at the mapped path; there is no per-resource loop in `0x140402660`.)**
- `0x140408480`:
  - calls `0x140407750` to resolve/load the mod XML file (`0x1404084c8`); **WRONG (name), 2026-12-29 (Job 159): `0x140407750` loads/caches the target game document at the mapped relative path (VFS/cache `archive+0x68` entry `+0x78`), not the mod XML file; the mod patch XML is loaded through `s_90.vt2` at `0x140408575` into `s_1b8`.**
  - if the parsed document exists (`s_178 != 0`), compiles it with `0x14074a4c0` (`0x14040875e`); **Job 159: `s_178` is the target game document; the compiled document is `s_1b8` (the mod patch, loaded at `0x140408575`), and its ops are applied to `s_178`.**
  - then applies each compiled op in order with `0x140748ee0(op, ctx, 1, 1)` (`0x1404087fa`).
- Therefore the **same ModOps compiler/applier** runs for `assets.xml`, `templates.xml`, `texts_*.xml`, `export.bin.xml`, `.cfg.xml`, `.fc.xml` — anything loaded through this XML resource hook whose mod patch file is XML. There is **no separate text or template patch engine** in the 117 exe.
  - `assets.xml`: root `<AssetList><Groups><Group><Assets><Asset>` (PROVEN by fixed XPath at `0x14547b8c0`: `/AssetList/Groups[Group/Assets][last()]/Group[Assets][last()]/Assets[last()] | (/Group//Assets)[last()]`).
  - `templates.xml`: root `<Templates>`, entries `<Template><Name>…` (PROVEN by lookup strings `"Templates"` `0x14547b980`, `"Template"` `0x14547b870`, `"Name"` `0x14543f9a8`, code `0x1407486e0`, `0x140748950`).
  - `texts_english.xml`: root `<TextExport><Texts><Text><LineId>…<Text>` (PROVEN by shipped file; 117 uses LineId, not GUID). Texts are patched with ordinary XPath into the target document (`<ModOp Add="/TextExport/Texts[1]">…` from community docs is consistent). No text-specific lookup helper exists in the ModOps code; `GUID=`/`@` helpers generate Asset-shape XPaths and do not resolve `<Text>` nodes.
  - `export.bin.xml`, `*.cfg.xml`, `*.fc.xml`: filename mapping proven in `0x140407750` (see table §9); InfoTips branch string `//InfoTipData[Guid='...']` exists at `0x140744ff2` but its caller condition (`arg7 == 2`) is not reached by the normal `0x140408480` call, which passes `1` — **UNKNOWN/unused for assets/texts/templates**.

#### 1.2 Mod file suffix mapping in `0x140407750` (PROVEN)
Wide-string suffix comparisons (table §9):
- `".include.xml"` (`0x14543ff10`): returns null — include-only file, not applied on its own (`0x140407755..0x1404077e0`).
- `"export.bin.xml"` (`0x14543ff58`): strips `.xml` → targets `export.bin` (`0x140407819..0x1404078f7`).
- `".cfg.xml"` (`0x14543ff40`): strips `.xml` → targets `.cfg` (`0x140407917..0x1404079e8`).
- `".fc.xml"` (`0x14543ff78`): strips `.xml` → targets `.fc` (`0x140407a24..0x140407abf`).
- otherwise: same relative path (`assets.xml`, `templates.xml`, `texts_english.xml`, …). **Confirmed 2026-12-29 (Job 157); `.ifo` has no patch suffix at all: `text "ifo.xml"` = 0 and `foo.ifo.xml` targets literal `foo.ifo.xml`; a `.ifo` file is only a whole-file replacement.**
- If no matching game resource exists, logs `"{}: Can't find file to patch: {}"` (`0x14543ff88`, call `0x140407faa`). **WRONG, 2026-12-29 (Job 157): that log fires only for `export.bin.xml`/`.fc.xml` targets (mode `r13d != 0`, branch `0x140407c4e..0x140407faa`); for `.cfg.xml` and ordinary `.xml` the mode-0 branch `0x140408187` returns null silently when `0x1403deaa0`/open fails (`0x14040820f je 0x1404083da`), no log.**

The patch file itself is XML; its root must be `<ModOps>`. Parse errors of the loaded patch XML go through `0x140742670` with `"{}: Failed to parse: {} ({}:{})"` (`0x14547b4f8`).

### 2. ModOps file compilation (`0x14074a4c0`, PROVEN)

#### 2.1 Root
- No root element → logs `"Failed to get root element"` (`0x14547b518`, `0x14074aa23`).
- Root element name must be exactly `"ModOps"` (`0x14547b3d8`, `0x14074a5cd`); otherwise logs `"Doesn't contain ModOps root node"` (`0x14547b3e0`, `0x14074aa12`).
- `include` files are parsed by the same recursive `0x14074a4c0`.

#### 2.2 Child processing — document order
`0x14074a4c0` walks the root/Group children in XML document order (element-node check `(i[node]&0xf)==2` at `0x14074a69e`, next sibling `+0x30`):
1. **`Skip`**: any child element carrying an attribute literally named `Skip` (`0x14547b7b4`) is ignored completely, **regardless of its value** (comparison is attribute-name bytes only, `0x14074a6cc`; presence test `0x14074a6db`). `Skip` therefore works on `ModOp`, `Group`, `Include`, `Asset` — anything that is a child of `ModOps`/`Group` (PROVEN).
2. **`<ModOp>`** (`0x14547b960`): read attributes `GUID`, `Template`, `Property` (constructed on stack as stack qwords, not from the static `"Property"` string; see §10 WRONG note). If more than one of the three is non-empty → error `"You can use only one of \`GUID\`, \`Property\` or \`Template\`"` (`0x14547b758`, check `0x14074a93f..0x14074a960`). Each is stored on the compiled ModOp at `+0x4f8` (GUID), `+0x518` (Property), `+0x538` (Template) via `0x1407468e0`.
   - `GUID="a,b,c"` is split on `,` (`0x14076d9e0` delimiter 44, `0x14074a9c0..0x14074ab6e`); **one ModOp copy per GUID token**, appended in token order (`s_d90 += 0x570` per token; slot size `0x570` = 1392 bytes).
   - Compiled with `0x1407468e0` + `0x140746bd0`, appended to the output vector (stride `0x570`).
3. **`<Group>`** (`0x14547b688`): compiled as type 9 (`0x140746c92` / `0x14074adce..0x14074af5d`); its children are recursively compiled by `0x14074a4c0` into the Group's child vector; Conditions/Skip/MaxRepeat apply to the Group as a whole.
4. **`<Include File="…">`** (`0x14547b6b8`): compiled as a Group-like type-9 node with its attributes (Condition/MaxRepeat/Skip); then:
   - attribute `File` read by `0x1407425b0` (`0x14074b062`);
   - if path starts with `/` (`0x145442420` = `"/"`): leading `/` stripped and resolved from the mod root (`0x14074b0bc..0x14074b12d`);
   - otherwise resolved relative to the directory of the including file: parent-path `0x14820ee70`, join `0x148213a60`, normalize `0x140451410` (`0x14074b151..0x14074b1f8`);
   - file loaded through the virtual loader `q[context+0xc8].vt2(path, &doc)` (`0x14074b30a`), parsed/compiled recursively by `0x14074a4c0` (`0x14074b3c6`), and the resulting children inserted into the Include group at the Include's document position (`0x140751c80` / `0x140750830`);
   - missing/empty included document → logs `"Include file missing or empty: <resolved path>"` (`0x14547b718`, `0x14074b4a6..0x14074b50c`).
   - Includes are read at **compile time**; Condition on the Include controls execution of the already-expanded children.
5. **`<Asset>`** (`0x14547b690`) / **`<Assets>`** (`0x14547b584`): appended as operation type 1 / type 2 (`0x14074ad49..0x14074ad81`, constructors `0x140751a30` / `0x140750680`).
6. Any other child element name is **silently ignored** (no error log found).

#### 2.3 Operation parse and type encoding (`0x140746bd0`, PROVEN)
`i[ModOp+0x0]` type enum:
- Element names: `Include`/`Group` → **9**, `Asset` → **1**, `Assets` → **2** (`0x140746c37..0x140746d32`).
- Legacy attribute `Type="…"`: compared **exact lowercase** (**WRONG, 2026-12-29: `0x144f53c54` and `0x144f53c08` compare without regard to capitals, as Anno 1800 does; also the names of the elements and of the short attributes**):
  - `add` → **3**
  - `assets` → **2**
  - `addAfter` or `addNextSibling` → **4**
  - `addBefore` or `addPrevSibling` → **5**
  - `remove` → **6**
  - `replace` → **7**
  - `merge` → **8**
  - anything else/absent → type 0; at execution type 0 logs `"Unknown ModOp <Type value>"` (`0x14547b5c8` `"Unknown ModOp "` + value, `0x14074708e..0x140747147` via `0x140742f00`).
- Short-form attributes (attribute **name**, exact capitalisation, value = Path):
  - `Add` → **3** (`0x14547b5b8`)
  - `Append` → **4** (`0x14547b5a0`)
  - `Prepend` → **5** (`0x14547b5a8`)
  - `Remove` → **6** (`0x14547b590`)
  - `Replace` → **7** (`0x14547b598`)
  - `Merge` → **8** (`0x14547b8b8`)
  - Set by `0x140747620`: stores Path string at `+0x8`, sets `b[ModOp+4]=1` (short-form flag). Legacy `Type` leaves `b[+4]=0`.
- `Path` (`0x14547b5b0`) stores string at `+0x8` (`0x140747271`).
- Duplicate errors: `"Cannot specify \"Type\" twice."` (`0x14547b698`) and `"Cannot specify \"Path\" twice."` (`0x14547b6d8`), checked at `0x140746df5`, `0x140747230`, and inside `0x140747620`.
- Special rule: short `Add` with **empty Path** and no GUID/Property/Template is re-encoded type **3 → 2** (`0x1407475b3`), i.e. uses the fixed `<Assets>` container XPath (see §3.3).

### 3. Target resolution — how a target node is found (PROVEN)

#### 3.1 Compiled expression (`0x140743070`) and Path semantics
`0x1407476f0` compiles Path (or the fixed Assets XPath for types 1/2) once per ModOp into a 0xd8-byte expression at `ModOp+0x28` (`0x140747805`, `0x140747a01` → `0x140748190`). `0x140743070`:
- strips a leading `!` and sets negation flag (`+0x21`); sets empty-expression flag (`+0x20`) when the expression string is empty;
- runs option/ModID substitution `0x140743aa0` (§5.9);
- handles a leading `~` (legacy explicit-relative prefix: strips `~` and keeps the helper strings; `0x1407436fc..0x140743817`);
- if expression starts with `//` or `@`, it clears the inherited lookup helpers (`0x140743875..0x1407438cc`);
- calls `0x140744a10`, which rewrites the expression and stores:
  - final main XPath in expression string #1 (`+0x28`), and
  - when a direct lookup helper (GUID or Template attr) is used, the **residual path** in expression string #4 (`+0xb0`). `0x140748c50` evaluates the residual relative to the node found by the helper; without a contextual helper it evaluates string #1 (`+0x28`).

Short vs legacy helper context (PROVEN by generated literals, `0x140744a10`):
- **Legacy** (`Type` + `Path`, `b[ModOp+4]==0`):
  - `GUID="N"` + `Path="/Values/X"` → `//Asset[Values/Standard/GUID='N']` + `/Values/X` (literal `//Asset[Values/Standard/GUID='` at `0x14547b618`; doc kind `1`) — target starts at the `<Asset>` node.
  - `Path="/Templates/Template[Name='…']"` uses normal absolute XPath.
- **Short** (`Merge=`, `Replace=`, etc., `b[ModOp+4]==1`):
  - `GUID="N"` + `Merge="Building/X"` → `//Values[Standard/GUID='N']` + `/Building/X` (literal `//Values[Standard/GUID='` at `0x14547b4d0`; doc kind `2`) — **short paths skip `/Values/`**.
  - leading `/` inside short Path keeps the helper context for the residual (code `0x140745dcd`, `0x140746222`, strips leading `/` when evaluating residual relative to helper node).
- **`Property="X"`** helper → literal `"//"` (`0x1454444c4`) + `X` + `"[../../Values]"` (`0x14547b638`), doc kind `2` (e.g. `Property="ModuleOwner" Merge=".[FarmType='PlantFarm']"` → `//ModuleOwner[../../Values]/self::node()[FarmType='PlantFarm']`). This selects only properties directly present in `assets.xml` under an Asset's `Values`.
- **`Template="X"`** helper → literal `//Template[Name='` (`0x14547b600`) + `X` + `']` (format string `//Template[Name='%s']` at `0x14547b5e8`), doc kind `4`; lookup scan `0x1407486e0`. In `templates.xml` doc kind `5` returns the ancestor `<Templates>` node (`0x140748b2e..0x140748bd0`).
- **`@GUID` shorthand** at start of an expression: `0x140744a10` tries the patterns
  - `@%d` (`0x14547b4ec`)
  - `//Assets[Asset/Values/Standard/GUID='%d']` (`0x14547b488`, doc kind `3`)
  - `//Asset/Values[Standard/GUID='%d']` (`0x14547b430`)
  - `//Values[Standard/GUID='%d']` (`0x14547b668`)
  and rewrites the `@123/…` prefix; failure logs `"Failed to construct speculative path lookup: \"<expr>\""` (`0x14547b458`, `0x14074512b`). Net effect: `@123/X` = `//Values[Standard/GUID='123']/X`.
- **`.[` prefix** (community docs): code replaces `.` + `[…]` with `/self::node()[…]` (`"/self::node()"` `0x14547b5d8`, `"self::node()"` `0x14547b6f8`; `0x140745ddc..0x140745ee8`).
- Trailing `/` removed; lone `/` becomes `/*` (root element) (`0x140745f9c..0x140746016`, word `0x2A2F`).
- XML entities `&gt;`/`&lt;` are unescaped before XPath compilation (`0x145440c34`/`0x145440c1c`, `0x140744af2`, `0x140744cae`).
- **InfoTips** branch: `//InfoTipData[Guid='<value>']` (`0x14547b4b8`, `0x140744ff2`) when expression context `arg7 == 2`; not reached by the normal `0x140408480` apply path (`arg3 = 1`).

#### 3.2 Lookup execution (`0x1407463a0` → `0x140748c50` → `0x1407482a0`/`0x140748950`)
- `0x140748c50` decision (`0x140748c8f..0x140748dd9`):
  - if compiled expr has GUID helper string (`q[expr+0x58] != 0`): resolves target document node with `0x1407482a0(expr, &out, expr+0x48, currentContextNode, 2)`; return node rules for doc kind (`i[expr+0xd0]`):
    - `2` → returns the `<Values>` child of the matching `<Asset>`
    - `3` → returns the ancestor `<Assets>` node of the matching `<Asset>`
    - otherwise → returns the `<Asset>` node
  - else if Template helper string (`q[expr+0x98] != 0`): `0x140748950`, which scans `<Template>` with child `<Name>` equal to the template name; doc kind `5` → ancestor `<Templates>`, else the `<Template>` node;
  - then evaluates the residual/main XPath with `0x140739cc0` in that context node.
- `0x1407482a0` scans the actual target XML DOM for `<Asset>` having child chain `Values` (`0x145440b3c`) → `Standard` (`0x14547b860`) → `GUID` (`0x145448250`) text equal to the GUID string (`0x140391c40` string compare); last found node cached at globals `0x14746eb80`/`0x14746eb88`.
- `0x1407463a0` is the XPath evaluator wrapper: calls `0x140748c50`; returns node-set, boolean, or scalar; non-node results create an internal synthetic node named **`ModOpEval`** (`0x14547b708`, only creation reference at `0x14074664c`; not a user element).
- All path/condition/content expressions use pugixml XPath; scalar functions work (evaluator supports scalar results as `ModOpEval`).

#### 3.3 Fixed XPath for `<Asset>` / `<Assets>` / short `Add=""` (PROVEN)
`0x1407476f0` type 1/2 branch (`0x1407478c0..0x140747a01`) compiles the literal 97-char string at `0x14547b8c0`:
```
/AssetList/Groups[Group/Assets][last()]/Group[Assets][last()]/Assets[last()] | (/Group//Assets)[last()]
```
`|` union selects the last `<Assets>` node in the last `<Group>` that has `<Assets>` under `/AssetList/Groups`, fallback last `<Assets>` under any `<Group>`. New assets are appended there (or after their base asset if `BaseAssetGUID`, §4.9).

#### 3.4 No-match behaviour (PROVEN)
- No target nodes:
  - `AllowNoMatch` **absent** (`b[ModOp+0x100]==0`): builds `No matching node for Path "<compiled path>"` and logs via `0x140742e30` (location-aware error logger) at `0x14074964f..0x1407497de`.
  - `AllowNoMatch` **present** (presence only; value ignored, `0x140747dca`): logs the template `"No matching node for Path \"{}\""` (`0x14547b7d8`) through the lighter logger `0x14074f6d0 → 0x140752620` (`0x140749623..0x140749642`).
  - Both paths produce a log line; the difference in exe is which logger (`0x140742e30` location error vs `0x140752620` plain log).

### 4. Every operation type and its exact effect (PROVEN unless marked)

Dispatch in `0x140748ee0`; each target in the evaluated node-set is mutated in turn.

| Type | Forms | Exact effect on each target node |
|---|---|---|
| **1 `Asset`** | `<Asset>…</Asset>` child of ModOps/Group | Target = fixed Assets XPath result (§3.3). `0x14074df80`: if content `<Asset>` has a direct child `<BaseAssetGUID>` → finds base Asset and inserts a clone **immediately after the base Asset node**; otherwise appends clone of `<Asset>` as child of target container. `ModValue` inside clone processed (`0x14074bcf0`). |
| **2 `assets`/`Assets`** | `<Assets>…</Assets>` element; legacy `Type="assets"`; short `Add=""` (empty Path, no helper) | Same dispatch branch as Add: `0x14074df80` appends clones of content children to each target node; for the standalone form target is the fixed Assets XPath (type 1/2 compiler). |
| **3 `add`/`Add`** | legacy `Type="add"`; short `Add="Path"` | For each target node, in order, append a clone of each content child as child of target (`0x1407304e0` = create node in target's doc + link as last child + deep copy), then run `ModValue` processing on each clone (`0x14074bcf0`). Does not check duplicates. |
| **4 `addAfter`/`addNextSibling`/`Append`** | legacy `Type="addAfter"`/`Type="addNextSibling"`; short `Append="Path"` | For each target node, for each content node in vector order: clone node and insert **right after** current anchor (`0x14076d6c0` → `0x14072c040` links after); anchor becomes the new clone (so multiple nodes keep order); `ModValue` processed in each clone. |
| **5 `addBefore`/`addPrevSibling`/`Prepend`** | legacy `Type="addBefore"`/`Type="addPrevSibling"`; short `Prepend="Path"` | For each target node, for each content node in order: clone and insert **before** target (`0x14076d7a0` → `0x14072c080` links before); `ModValue` processed in each clone. |
| **6 `remove`/`Remove`** | legacy `Type="remove"`; short `Remove="Path"` | Detaches target from parent (`0x14072c0c0`) and frees it (`0x14072beb0`) (`0x140749fe1..0x14074a014`). Nodes without parent skipped. Content expansion skipped for Remove (`0x140747ef1`). |
| **7 `replace`/`Replace`** | legacy `Type="replace"`; short `Replace="Path"` | For each target node: clone each content node after the target (`0x14076d6c0`, `0x14074a040..0x14074a0b1`), process ModValue, then detach/free target. **Empty content = Remove.** Quirk PROVEN: loop keeps the same anchor `v62 = target`, so multiple top-level content nodes are inserted immediately after target in **reverse sibling order**. |
| **8 `merge`/`Merge`** | legacy `Type="merge"`; short `Merge="Path"` | Merges content into target via recursive `0x14074c870` (see §6.3): existing children matched by name/occurrence and merged recursively, missing children appended, `ModItem` handles list matching; existing non-mentioned children are preserved; target node itself is kept. If content empty, no-op. |
| **9 `Group`/`Include`** | `<Group>`; `<Include File="…">` | Runs children (stride `0x570`) in order. Condition evaluated before first pass (empty condition returns true, `0xFF`); `MaxRepeat` (default 1, clamped 1..1000) re-evaluates Condition after each pass and repeats while true, up to MaxRepeat total passes. On a failed repeat/initial check logs `"Condition {} ({}) doesn't match in {} ({}:{})"` (`0x14547bbf8`) and stops. |

Content vector (`s_358`): when no `Content` attribute, it is the children of the ModOp element (raw nodes); when `Content` is present, expanded by `0x14074ea30` (§6.1). For type 6 it is skipped.

### 5. Attributes, defaults, semantics

| Attribute | Where read | Semantics / default |
|---|---|---|
| `Type` (legacy) | `0x140746bd0` (attr name `0x1454488d0`) | Exact lowercase values listed §2.3; mutually exclusive with any short type attribute (duplicate error). |
| Short `Add`/`Append`/`Prepend`/`Remove`/`Replace`/`Merge` | `0x140746bd0` → `0x140747620` | Exact capitalised attr names; value is Path; sets short-mode flag `b[+4]=1`. |
| `Path` | `0x140746bd0` | Legacy path string at `+0x8`; duplicate error. |
| `GUID` | `0x14074a4c0` | Comma-separated; one ModOp copy per token; helper value at `+0x4f8`. Exclusive with Property/Template. |
| `Property` | `0x14074a4c0` (stack-built `"Property"` qword `0x79747265706f7250`) | Helper at `+0x518`; XPath `//<prop>[../../Values]`. Exclusive. |
| `Template` | `0x14074a4c0` (stack-built `"Template"` qword `0x6574616c706d6554`) | Helper at `+0x538`; XPath `//Template[Name='<value>']`. Exclusive. |
| `Condition` | `0x1407476f0` (`0x14547b898`) → compiled at `+0x108` | XPath expression; `!` prefix negates (`+0x21`); empty condition is always true (`0x14074f330`: flag `[+0x128] != 0` returns `0xFF`). Evaluated before target lookup; supports `@GUID`, GUID/Property/Template helpers, `#modid` and `$option` substitution. False → log message, op skipped. |
| `Skip` | `0x14074a4c0` (`0x14547b7b4`) | Presence only, any value; skips the whole node (ModOp/Group/Include/Asset), no log. |
| `AllowNoMatch` | `0x1407476f0` (`0x14547b8a8`) | Presence only (`b[+0x100]`); switches no-match log from location-aware `0x140742e30` to plain `0x14074f6d0/0x140752620`; op still does nothing. |
| `MaxRepeat` | `0x1407476f0` (`0x14547b880`) | Group/Include loop count; parsed unsigned (`0x140438e70`), clamped `[1,1000]`, default `1` (constants 1000/1 at `0x140747e60..0x140747eb8`, store `0x140747ee6`). |
| `Content` | `0x1407476f0` (`0x14547b890`) → compiled at `+0x1e0` | XPath/scalar expression whose result becomes the operation content, with `<ModOpContent/>` placeholders replaced (§6.1). Remove type ignores it (`0x140747ef1`). Body must be empty or contain `<ModOpContent/>`; otherwise logs `"ModOps with 'Content' attribute must be empty or contain '<ModOpContent />'"` (`0x14547bc40`, `0x14074f019..0x14074f048`). |
| `File` on `Include` | `0x1407425b0` (`0x14547b6b8` name Include, `"File"` stack qword) | Path resolution as §2.2(4). `Skip` on Include skips before File is read. |
| `SkipParent` | `0x14074ea30` (`0x14547bbe8`) | Presence on `<ModOpContent/>` / `<ModValueContent/>`; switches cloning path (`0x14074ef23..0x14074efa8` calls `0x14076d600` instead of `0x14076d6c0`). Per docs the effect is to exclude the top-level parent wrapper so multi-element items can be inserted (code branch PROVEN; exact wrapper node effect INFERRED from docs + branch). Works for both ModValueContent and ModOpContent. |
| `ModValue Merge` / `Remove` | `0x14074bcf0` (`0x14547b8b8`, `0x14547b590`) | Semicolon-separated flag list; modify parent element's text flag list in place (`0x14074b6b0`), create text node type 3 if missing; then delete `<ModValue>`. |
| `ModValue Insert` | `0x14074bcf0` (`0x14547b840`) | XPath/scalar expression; result fills `<ModValueContent/>` or replaces the `<ModValue>` itself when it has no children; scalar arithmetic like `self::node() + 10` supported (short flag =1 passed to compiler). |
| `ModItem Merge` | `0x14074c870` (`0x14547b8b8`, name `ModItem` `0x14547b838`) | Required; `Merge="Attr"` (value from `<Attr>` child) or `Merge="Attr='Value'"` (split on `=` `0x1454779d8`); builds selector `Item[Attr='Value']` (`"Item["` `0x14547b818`, `"='"` `0x14547b814`, `"']"` `0x14543cf50`); first matching `<Item>` is merged into; mismatch without append/prepend appends at end. |
| `ModItem Append` / `Prepend` | `0x14074c870` (`0x14547b5a0`, `0x14547b5a8`) | Selects anchor `Item[<expr>]`; missing item inserted as clone after (`Append`) or before (`Prepend`) anchor and renamed `Item`; anchor not found logs `ModItem Append="<expr>" not found` (`0x14547bbc8`, reused for both). Default append = end (`Append='last()'` per docs; code renames ModItem to `Item` in place when no Append/Prepend found). |
| `SkipParent` on ModValueContent/ModOpContent | `0x14074ea30` | See above. |

#### 5.9 Options and ModID variables (`0x140743aa0`, PROVEN)
- Regex at `0x14547b3c0`: `[\$#][a-zA-Z_][\w\-\.]*`.
- Token starting `#`: active-mod check, replaced by `"true()"` (`0x14547b38c`) or `"false()"` (`0x14547b398`), so expressions like `#mod-a and not(#mod-b)` work as XPath booleans.
- Token starting `$`: option value lookup (qualified `modid.option` or unqualified current mod option); numeric/boolean values substituted as text (`true`/`false` → `true()`/`false()` constants/strings); unknown token logs `"Variable '<name>' not found …"` (`0x14547b380`, `0x14547b3a0`, via `0x140743aa0` → `0x140750f20`).
- **`$auto`**: pattern `"$auto"` (`24 61 75 74 6f`) has **0 occurrences** in the 117 exe; no auto-ID counter or special-casing exists in ModOps. Only generic `$option` substitution exists. If a mod declared an option literally named `auto`, its value would substitute generically; the 1800 `$auto` ID-assignment feature is **NOT PRESENT** in 117 ModOps. (CFG/FC suffix handling exists at `0x140407750`, but auto-ID assignment was not found in 117 ModOps; mark UNKNOWN whether 117 FC tooling elsewhere assigns IDs.)

### 6. Deep semantics / formulas

#### 6.1 Content, `<ModOpContent/>`, `<ModValueContent/>`, `ModOpTemp` (`0x14074ea30`, PROVEN mechanics)
- Name selectors used by callers: `".//ModOpContent"` (`0x14547b928`, call `0x1407493be`) and `".//ModValueContent"` (`0x14547b848`, call `0x14074c1c8`).
- Requires a non-empty compiled expression (`b[expr+0x20] == 0`); evaluates via `0x1407463a0`.
- Empty result logs `"<expr>\" not found"` (fragment `" not found"` `0x14547bb98`; `0x14074eb22..0x14074ec2b` via `0x140742e30`).
- If result nodes exist and a current target context is present: creates a temporary element node named **`ModOpTemp`** (`0x14547bc28`, `0x14073ac40(r3+8, r3, 32, "ModOpTemp", 9)` at `0x14074ee73`), attaches it under the document, copies/evaluates result nodes into it (`0x1407304e0`), finds placeholders `.//<placeholder>` (`0x140739cc0` at `0x14074ee93`), and either:
  - placeholder present: clones template nodes around placeholder, replacing placeholder with result (or with result's nodes), honouring `SkipParent`; or
  - no placeholder and body non-empty: logs `"ModOps with 'Content' attribute must be empty or contain '<ModOpContent />'"` (`0x14547bc40`).
- After the operation, `ModOpTemp` is detached/freed by `0x1407306e0(doc, &tempHolder)` (calls at `0x140749955`, `0x140749cd8`). **`ModOpTemp` is internal only**; static string has 1 reference (creation at `0x14074ee63`), no parser accepts it as a user element.
- **`ModOpEval`** (`0x14547b708`) is likewise internal: created at `0x14074664c` as a synthetic carrier node for non-node XPath results; no user-facing syntax/reader.
- Inline `Content` on an empty/self-closing ModOp uses the result directly as content; with a wrapper body like `<ResidentMax><ModOpContent/></ResidentMax>`, the wrapper is copied and the placeholder replaced.

#### 6.2 `ModValue` (`0x14074bcf0`, PROVEN)
1. Recursively walks children of the supplied node (clones/targets).
2. On `<ModValue>` element (`0x14547b738`), scans its attributes in order for `Merge` / `Remove` / `Insert`:
   - **Merge/Remove** (`0x14074b6b0`):
     - `L = split(attrValue, ';')` (delim 59; `0x14076d9e0`).
     - `E = split(parentText, ';')` (if parent has no text child, E empty; create pcdata node type 3 as first child, `0x14072bd70(doc,3)` at `0x14074b83a`).
     - For each `x ∈ L`:
       - Merge: if `x ∉ E` then append `x` to `E` (order preserved; duplicates in L handled).
       - Remove: erase every element of `E` equal to `x` (order preserved).
     - Join `E` with `';'` (`0x14074b916` appends char 59 `0x1403ac7e0`), replace parent text, then detach/free the `<ModValue>` node.
   - **Insert**:
     - Compiles attr value as expression (short flag = 1, doc context from current node; `0x140743070` at `0x14074bffa`), evaluates, then calls `0x14074ea30(..., ".//ModValueContent")` (`0x14074c1c8`).
     - If result empty: error string `"Content \""` (`0x14547bb58`) + expression + `"\" not found"` (`0x14547bb98`) logged via `0x140742e30` (`0x14074c4c3..0x14074c559`).
     - If result non-empty:
       - if `<ModValue>` has element children (template wrapper, e.g. `<ModValue Insert="..."><ModItem Merge="GUID"><ModValueContent/></ModItem></ModValue>`): merges result template into the target/previous sibling context via `0x14074c870` (`0x14074c40b`), then removes the `<ModValue>`;
       - if `<ModValue>` is empty/self-closing: inserts clones of result after `<ModValue>` via `0x14076d600` (`0x14074c3b0`) and removes `<ModValue>` — so `<Workforce><ModValue Insert="…"/></Workforce>` becomes the inserted value in place.
     - Evaluates with context = current target element (`self::node()` / relative paths resolve there).
   - **Confirmed 2026-12-29: Merge, Remove and Insert as they stand here; and with an empty `<ModValue Insert>` the first node found goes in together with all that stands behind it in the file (`0x14076d600`), and the words of the parent go away when it has no other elements (`0x14074c2f1`).**
3. Non-`ModValue` element: recursively applies `0x14074bcf0` to each child (`0x14074c722..0x14074c7a2`).

#### 6.3 Merge / `ModItem` (`0x14074c870`, PROVEN core; details labelled)
- Called for type 8 Merge with target node and each source content node; also called recursively for ModItem and for ModValue-with-wrapper.
- General merge: builds a lookup of target children (name/order); for each source child:
  - non-`ModItem` element: merges recursively into matching target child (updates existing values/text, recurses children, adds missing children; does not remove unmentioned target nodes). Matching by element name and occurrence order (example in community docs; code builds map/tree and recurses; exact matching tree data structure not fully line-traced → **INFERRED order/name matching**).
  - **Confirmed 2026-12-29 (`0x14074ce12` to `0x14074de75`): the n-th child of a name goes over the n-th of that name, a missing one is appended and its `ModValue` carried out; the `ModItem` rules of the next lines. The guard for "not allowed after ModItem" is a flag that the first `ModItem` clears: every other element behind one is left out.**
  - `<ModItem>` (`ModItem` string `0x14547b838` at `0x14074ceed`):
    - requires `Merge` attr else logs `"ModItem needs attribute 'Merge'"` (`0x14547bba8`, `0x14074dab3`);
    - if `Merge` value contains `=`: uses it literally to build `Item[<value>]` (`0x14074d15e` branch, `=` byte at `0x1454779d8`);
    - else reads child element named by Merge value from ModItem (`0x14076d880`), selects `<Merge>=<value>` and builds `Item[<attr>='<value>']` (`0x14074cfd0..0x14074d200`);
    - evaluates selector against target Item list via `0x14073a600` (`0x14074d227`);
    - match found (`home_18 != 0`): merges ModItem's children recursively into matched Item and drops ModItem wrapper (`0x14074dd63..0x14074dddc`);
    - no match:
      - `Append` attr (`0x14547b5a0`): builds `Item[<Append expr>]`, evaluates; if found inserts clone of ModItem after that item and renames clone to `"Item"` (`0x14074d4f9`, rename `0x14073ac40` "Item" `0x14547bbdc`); if not found logs `ModItem Append="<expr>" not found` (`0x14547bbc8`, `0x14074d541..0x14074d643`);
      - `Prepend` attr (`0x14547b5a8`): same with before (`0x14076d7a0`), same not-found message;
      - neither: renames the `<ModItem>` element to `Item` in place (`0x14074da87`), which is then appended at the end by normal merge (default append last).
    - A source child that is not a ModItem after a ModItem triggers message `"<name> is not allowed after ModItem"` (`0x14547bb68`, `0x14074db65`/`0x14074dbe8`) — exact guard condition not fully decoded (**message and site PROVEN, trigger INFERRED**).

#### 6.4 Asset / `BaseAssetGUID` (`0x14074df80`, PROVEN)
For each node in source vector (each `<Asset>` / content node):
1. Scan its direct children for element `BaseAssetGUID` (`0x14547bb88`; child loop `0x14074e011..0x14074e06f`).
2. If found, take its text value `G`; compile expression with `0x140743070` (empty path + GUID helper, legacy flag 0) → `//Asset[Values/Standard/GUID='<G>']` (doc kind 1); log `"Looking up {}"` (`0x14547b938`, `0x14074e2d1..0x14074e32d`); evaluate `0x1407463a0` against target document.
   - If base found: for each found node, **clone source node and insert after the found base node** (`0x14076d6c0` with `0x14072c040` insert-after; `0x14074e69b..0x14074e737`), then run `0x14074bcf0` (ModValue) on the clone.
   - If not found: logs `BaseAssetGUID not found "<G>"` (`0x14547bb38` = `"BaseAssetGUID not found \""`, `0x14074e45b..0x14074e5e3`); node is not appended.
3. If no `BaseAssetGUID`: append a clone of the source node as child of the target node (`0x1407304e0` at `0x14074e8bd`; creates node in target doc, links as child, deep copies `0x14072fb10`), then run `0x14074bcf0`.

**Ordering formula**: when many assets are added, each `BaseAssetGUID` asset is placed directly behind the current position of its base asset in the DOM (not at the end of `<Assets>`), so the base precedes the derived in document order even if the base itself was added by an earlier op; inheritance later reads the base first.

### 7. Order of operations when many mods/ops apply
1. Per mod XML file matched to a resource (loading order of mods is parent's part (c)), `0x140408480` compiles the file fully:
   - root must be `ModOps`;
   - children visited in XML document order; `Skip` nodes dropped;
   - `Include` contents expanded at the Include's position (recursively, compile time);
   - `Group` children kept nested and compiled in order;
   - `GUID="a,b"` expands to one ModOp per GUID in left-to-right order;
   - resulting top-level op vector order = document order.
2. `0x140408480` then calls `0x140748ee0` once per top-level op in that vector order; each op executes completely before the next:
   - Condition check (empty=true);
   - content expansion (`Content`/`ModOpContent` or child nodes);
   - target XPath evaluation once → node-set in the XPath result order (pugixml node-set order; loop visits entries in returned order, PROVEN; doc-order assumption INFERRED);
   - for each target node in that order, mutation applied to the live DOM;
   - Group/Include executes its children in order, repeating while Condition holds up to MaxRepeat (≤1000).
3. Multiple mods' XML patches for the same resource run sequentially on the same live document in mod loading order (0x140402660 loops the matched mod-file list and calls `0x140408480` for each); later mods see all DOM changes of earlier mods/ops.
4. `Include` is loaded/expanded at compile time regardless of runtime `Condition`; a missing include is logged at compile time.
5. `Replaces` inserts multiple top-level nodes in reverse order (quirk §4 type 7); `Append`/`Prepend` keep order.

### 8. Messages emitted by ModOps code (for parent’s (e) cross-check)

| Message string (address) | Emitter |
|---|---|
| `{}: Failed to parse: {} ({}:{})` `0x14547b4f8` | `0x140742670` (patch XML parse) |
| `Failed to get root element` `0x14547b518` | `0x14074a4c0` |
| `Doesn't contain ModOps root node` `0x14547b3e0` | `0x14074a4c0` |
| `Include file missing or empty: ` `0x14547b718` | `0x14074a4c0` |
| `You can use only one of \`GUID\`, \`Property\` or \`Template\`` `0x14547b758` | `0x14074a4c0` |
| `Cannot specify "Type" twice.` `0x14547b698` | `0x140746bd0` / `0x140747620` |
| `Cannot specify "Path" twice.` `0x14547b6d8` | `0x140746bd0` / `0x140747620` |
| `Unknown ModOp ` + value (`0x14547b5c8` + attr value) | `0x140746bd0` via `0x140742f00` |
| `Condition {} ({}) doesn't match in {} ({}:{})` `0x14547bbf8` | `0x14074f330` via `0x140752890` |
| `ModOps with 'Content' attribute must be empty or contain '<ModOpContent />'` `0x14547bc40` | `0x14074ea30` |
| `No matching node for Path "{}"` `0x14547b7d8`; default path builds `No matching node for Path "<path>"` | `0x140748ee0` (`0x14074f6d0 → 0x140752620` vs `0x140742e30`) |
| `Looking up {}` `0x14547b938` | `0x140748ee0`, `0x14074df80` |
| `BaseAssetGUID not found "` `0x14547bb38` (+ value + `"`) | `0x14074df80` via `0x140742e30` |
| `Content "` `0x14547bb58` + expr + `" not found` `0x14547bb98` | `0x14074bcf0` via `0x140742e30`; `0x14074ea30` uses `" not found` fragment |
| `ModItem needs attribute 'Merge'` `0x14547bba8` | `0x14074c870` |
| `ModItem Append="` `0x14547bbc8` + expr + `" not found` `0x14547bb98` | `0x14074c870` (Append and Prepend misses) |
| `<name> is not allowed after ModItem` `0x14547bb68` | `0x14074c870` |
| `Failed to construct speculative path lookup: "` `0x14547b458` | `0x140744a10` |
| `Variable '` `0x14547b380` + name + `' not found ` `0x14547b3a0` | `0x140743aa0` |
| `Time: {}ms {} ({}:{})` `0x14547b948` | `0x140748ee0` / `0x14074a2d0` (timing log, only when log category enabled) |
| `{}: Can't find file to patch: {}` `0x14543ff88` | `0x140407750` (file mapping) |

Log sinks: `0x140742e30`/`0x140742f00` → `0x140750f20` (location-aware error/warning with `{}: {} ({}:{})`, severity 4); `0x14074f6d0`/`0x140748ee0` → `0x140752620` (plain log); `0x140752890` (condition); `0x140751fb0` (timing via `0x14075a5c0()` logger context).

### 9. Address / byte proof table (what it does; viewer use; find it again)

| Address / bytes | What it does in engine | Viewer use (rust/files/src/mods.rs) | Find again after game update |
|---|---|---|---|
| `0x14074a4c0` (4584 B) | Compiles ModOps file: root check, doc-order children, Skip, Group, Include(+path/load), Asset/Assets, GUID comma split. | Core mod XML compiler. | Strings `0x14547b3d8`, `0x14547b518`, `0x14547b3e0`, `0x14547b718`, `0x14547b758`; caller `0x14040875e`. |
| `0x140746bd0` (2625 B) | Parses element/Type/short attrs into type 1..9 + Path; duplicate errors; unknown type log. | Op + type parser. | Strings `0x14547b58c/570/578/550/560/538/590/598/8b8/5b8/5a0/5a8/5a0/840/5b0/960/690/688/6b8/6d8/698`. |
| `0x140747620` (208 B) | Sets short-form type/path and short flag; duplicate check. | Short attribute parser. | Strings `0x14547b6d8`, `0x14547b698`; called from `0x140746bd0` six sites. |
| `0x1407468e0` (746 B) | Initialises compiled ModOp slot: XML node/doc, GUID/Property/Template strings at `+0x4f8/+0x518/+0x538`, zero state, calls `0x140746bd0`. | Op struct init. | Callers `0x14074ae3a/b2a8/7515d4/7517cc/75195c/751b13`; field init sequence at `0x14074690d`. |
| `0x1407476f0` (2706 B) | Compiles Path/Condition/Content, reads AllowNoMatch/MaxRepeat; fixed Assets XPath for type 1/2. | Attribute handling. | Strings `0x14547b898/890/8a8/880`; fixed XPath bytes `0x14547b8c0` (`/AssetList/Groups[...]`). |
| `0x140743070` (2601 B) | Expression compiler/preprocessor: `!`, empty, `~`, `//`/`@`, calls `0x140743aa0` and `0x140744a10`. | XPath compiler wrapper. | Calls `0x140747805/747a01/747cb8/74803b/74bffa/74e194`; regex/`$` strings. |
| `0x140743aa0` (3948 B) | `$option`/`#modid` substitution using regex `[\$#][a-zA-Z_][\w\-\.]*`; true()/false(); not-found log. | Option/ModID variables. | Regex `0x14547b3c0`, `"true()"` `0x14547b38c`, `"false()"` `0x14547b398`, `"Variable '"` `0x14547b380`. |
| `0x140744a10` (6539 B) | Lookup-helper translator: GUID short/legacy, Property `//X[../../Values]`, Template `//Template[Name='…']`, `@GUID` patterns, `.[` → `self::node()[`, slash rules, InfoTipData branch, entity unescape. | Target XPath generation. | Literals `0x14547b618/4d0/638/600/5e8/488/430/668/4b8/458/4ec/5d8/6f8`; `&gt;` `0x145440c34`. |
| `0x1407482a0` (1086 B) | Scans XML for `<Asset>/Values/Standard/GUID = value`; returns Values / ancestor Assets / Asset by doc kind; caches last match globals `0x14746eb80/88`. | GUID lookup helper. | Strings `0x145448250`, `0x14547b860`, `0x145440b3c`, `0x14547b690/584`; called `0x140748cbe/d24`. |
| `0x1407486e0` (613 B) | Finds `<Template>` with `<Name>` matching value; doc kind 5 climbs to `<Templates>`. | Template lookup helper. | Strings `0x14547b870`, `0x14543f9a8`, `0x14547b980`. |
| `0x140748950` (756 B) | Executes Template helper lookup (same rules) and returns context node. | Template helper runtime. | Strings `0x14547b870/980`; called `0x140748d8a`. |
| `0x140748c50` (642 B) | Expression lookup dispatch: GUID helper → `0x1407482a0`, Template helper → `0x140748950`, else main node; then residual eval. | Target resolution. | Loads `q[arg1+0x58]`, `q[arg1+0x98]`; calls `0x1407463a0`; called `0x140746433`. |
| `0x1407463a0` (1307 B) | XPath evaluator wrapper; result variants; creates internal `ModOpEval` (`0x14547b708`) node for scalar results. | XPath evaluation / scalar Content/Insert. | String `0x14547b708` (only ref `0x14074664c`); calls `0x140748c50`. |
| `0x14074f330` (557 B) | Evaluates compiled Condition; empty condition flag `[+0x128] !=0` returns `0xFF` true (`0x14074f34d..0x14074f397`); mismatch logs and returns 0. | Condition evaluation. | String `0x14547bbf8`; callers `0x140748fa6/7490a0`; bytes `80 B9 28 01 00 00 00 74 53`. |
| `0x140748ee0` (5101 B) | Core apply: condition, Group/MaxRepeat, Content expansion, lookup, no-match logging, type dispatch (Asset/Add/Append/Prepend/Remove/Replace/Merge), ModValue/ModItem calls, clean-up, timing log. | Main patcher. | Strings `0x14547b938/7d8/690/960/688/948`; callers `0x1404087fa`, recursive `0x140749043`. |
| `0x14074ea30` (2303 B) | Content/Insert expansion + placeholder replacement (`ModOpContent`/`ModValueContent`), temp `ModOpTemp` create/remove, `SkipParent`, content-must-be-empty error. | Content/placeholder substitution. | Selectors `0x14547b928/848`, `"ModOpTemp"` `0x14547bc28` (only ref `0x14074ee63`), `"SkipParent"` `0x14547bbe8`, error `0x14547bc40`. |
| `0x14074bcf0` (2943 B) | Applies all `<ModValue>` Merge/Remove/Insert recursively; deletes ModValue; handles ModValueContent via `0x14074ea30`; errors. | ModValue implementation. | Strings `0x14547b738/8b8/590/840/848/bb58/bb98`; callers `0x140749c93/749ed5/74a0a5/74c797/74de75/74e72b/74e92d`. |
| `0x14074c870` (5894 B) | Recursive Merge; ModItem selector construction/evaluation, Append/Prepend/insert/rename Item, recursive merge; errors. | Merge + ModItem implementation. | Strings `0x14547b838/8b8/5a0/5a8/bbdc/b818/b814/cf50/bba8/bbc8/bb68`; callers `0x140749bbe/74c40b/74de75/74dddc`. |
| `0x14074df80` (2723 B) | Appends content clones to target; detects `BaseAssetGUID`, looks up base by legacy GUID XPath and inserts clone after base; errors. | Asset add/BaseAssetGUID ordering. | Strings `0x14547bb88/bb38/938`; callers `0x140749f8c/74a138`. |
| `0x14074b6b0` (914 B) | Implements `ModValue Merge/Remove` flag list split/merge/join on `';'`; creates text node type 3. | Flag merge/remove. | Delim 59 at `0x14074b75c/775`; join char 59 at `0x14074b916`; node type 3 at `0x14074b83a`. |
| `0x140751a30` / `0x140750680` / `0x1407514e0` / `0x140751710` / `0x1407518a0` / `0x140750150/0300/04c0` / `0x140751c80` | Create/append compiled op slots (stride `0x570`), pass GUID/Property/Template strings, deep-copy op tree. | Op vector building. | Calls to `0x1407468e0`; vector arithmetic `/ 1392` (`0x570`). |
| `0x14076d6c0` / `0x14076d7a0` / `0x1407304e0` / `0x14076d600` / `0x14072c040` / `0x14072c080` / `0x14072c0c0` / `0x14072beb0` | DOM primitives: clone+insert after/before, append child clone, insert sibling run, link after/before, detach, free. | XML DOM mutations. | Called from apply paths above; link offsets `+0x18` parent, `+0x20` first child, `+0x28` last child, `+0x30` next sibling. |
| `0x140402660` (partial) | Loads a game resource XML; for each matching mod XML path ending `.xml` calls `0x140408480`. **(Job 159: per-mod mount; each XML path goes to `0x140408480`, which loads the target doc.)** | Ties patch engine to each resource file. | `".xml"` wide string `0x14543fc50`; call `0x140402dc6`. |
| `0x140408480` (1177 B) | Loads one mod XML file (`0x140407750`), compiles (`0x14074a4c0`), applies ops in order (`0x140748ee0`). **(Job 159: `0x140407750` = target game doc; mod XML at `0x140408575` → `s_1b8` compiled; applied to target `s_178`.)** | Per-file entry. | Caller `0x140402dc6`; calls `0x140407750`, `0x14074a4c0`, `0x140748ee0`. |
| `0x140407750` (3368 B) | Mod filename mapping: ignore `.include.xml`, map `export.bin.xml`→`export.bin`, `.cfg.xml`→`.cfg`, `.fc.xml`→`.fc`; loads XML; logs missing target. **(Job 157: resolves target path and loads/caches the TARGET doc — generic pugixml `0x14072ff00` for `.cfg`/xml, factory `0x14072b540`→`.fc` reader `0x1407657c0` for `.fc`; not the mod patch XML, which is read at `0x140408920`/`0x140742670`; missing-target log `0x14543ff88` only for mode 1/2 at `0x140407f51`/`0x140407faa`.)** | File mapping. | Wide strings `0x14543ff10/ff40/ff58/ff78`, error `0x14543ff88`. |
| `0x14547b8c0` (97 bytes) | Fixed XPath selecting the `<Assets>` container for `<Asset>`/`<Assets>`/empty short Add. | Asset insertion target. | Literal `/AssetList/Groups[Group/Assets][last()]...`; referenced in `0x1407478c0` block. |
| `0x14547bb88` `"BaseAssetGUID"` | Child element name handled by `0x14074df80` (also game inheritance 0x142a2d5f0). | BaseAssetGUID detection. | String xref `0x14074e025`. |
| `0x14547b7b4` `"Skip"` | Attr presence test in `0x14074a4c0`. | Skip support. | Bytes `53 6b 69 70 00`; loop `0x14074a6cc`. |
| `0x14547bbe8` `"SkipParent"` | Attr presence test on placeholder in `0x14074ea30`. | SkipParent support. | Compare at `0x14074ef5c`. |
| `0x14547b708` `"ModOpEval"` / `0x14547bc28` `"ModOpTemp"` | Internal synthetic node names only; one xref each (creation). | Not user syntax; no viewer input needed. | Single xrefs `0x14074664c`, `0x14074ee63`. |

### 10. Lead confirmations / WRONG notes

- **Confirmed 2026-12-29**: all static strings and readers in the job lead: `ModOps` `0x14547b3d8`→`0x14074a4c0`; `ModOp` `0x14547b960`→`0x140748ee0`, `0x14074a4c0` (and log helper `0x1451fa430`); `ModOpTemp` `0x14547bc28`→`0x14074ea30`; `ModOpEval` `0x14547b708`→`0x1407463a0`; `ModOpContent`/`.//ModValueContent` `0x14547b928`/`0x14547b848`; `ModValue` `0x14547b738`→`0x14074bcf0`; `ModItem` `0x14547b838`→`0x14074c870`; `BaseAssetGUID` `0x14547bb88`→`0x14074df80`; type/attr strings `0x14547b538..0x14547b8b8` → `0x140746bd0` (+ ModValue/ModItem uses); `AllowNoMatch/MaxRepeat/Condition/Content`→`0x1407476f0`; `Skip`→`0x14074a4c0`; `SkipParent`→`0x14074ea30`; `Template/Templates`→`0x1407486e0`/`0x140748950`; `Standard`→`0x1407482a0`; `Item`→`0x14074c870`; `Append/Prepend`→`0x14074c870`; `Insert/Remove/Merge` on ModValue→`0x14074bcf0`.
- **WRONG (old lead assumption, 2026-12-29)**: `Property` static string `0x14547b748` is **not** the ModOps Property attribute reader — its only xrefs are game asset readers `0x142861f90`/`0x1428698e0`. `0x14074a4c0` builds the attribute name `"Property"` on the stack at `0x14074a87a` (`s_b78 = 0x79747265706f7250`). Likewise `GUID` static `0x145448250` is used as a child-node lookup name in `0x1407482a0`, while the ModOp attribute name `GUID` is stack-built at `0x14074a724`.
- **Clarified 2026-12-29**: `ModOpTemp` and `ModOpEval` are **internal synthetic node names**, not accepted user XML elements (single reference each, creation only). `ModOpContent`/`ModValueContent` are matched through `".//ModOpContent"` / `".//ModValueContent"` selectors passed to `0x14074ea30`.
- **NOT PRESENT in 117 ModOps (2026-12-29)**: literal `"$auto"` / auto-ID assignment; only generic `$option`/`#modid` substitution (`0x140743aa0`). **Confirmed 2026-12-29 (Job 157): `text '$auto'` = 0; the `"auto"` string `0x145479e48` is used only by unrelated functions `0x140721cc0`/`0x144f0f760`/`0x145174eb0`.** `$auto` appears only in the 1800 `changes-117`/cfg-fc docs as an FC concept; no 117 ModOps code found for it (117 `.fc.xml` suffix mapping exists in `0x140407750`, but auto-ID logic was not found there).
- **UNKNOWN / not decoded further**: exact internal matching tree of normal Merge in `0x14074c870` (name/order semantics taken from flow + docs, marked INFERRED); exact trigger of `<name> is not allowed after ModItem`; exact node direction of `SkipParent` beyond the proven separate branch (`0x14076d600`) + docs semantics; InfoTips branch arg7==2 caller; non-XML file replacement rule and mod order (parent job 154 parts a/b/c/e).


## Job 159 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`refs` + shipped 117 `config.rda` text files and `assets.xml`; own work): how a mod's texts and its localized name reach the game

> **Read again by `checks`, 2026-12-29, in today's `Anno117.exe`: right.**
> - confirmed 2026-12-29: the file of the language `data/base/config/gui/texts_<language>.xml`, and the whole English file only if that file is missing or the number is over 11 (`0x14fd08322`..`0x14fd083d8`); a text is
>   found by its `LineId`, an empty one is left out (`0x1436a3dc2`, `0x1436a3e42`, `0x1436a3f91`); one that the language lacks is looked for in one stand-in table, then "... missing." (`0x143005fdb`..`0x143006032`).
> - NOT read again: how a mod's file finds the game's file it changes, the numbers counted in `assets.xml`, what fills the stand-in table.

**Short answer — the four Wanted points.**

1. **Which files of a mod are read as texts, for which language.**
   - **The game's own language texts:** `data/base/config/gui/texts_<lang>.xml`, one file per language id `0..11` (table `0x145657830` order: english, german, spanish, french, italian, japanese, korean, polish, brazilian, russian, simplified_chinese, traditional_chinese; all 12 ship in `config.rda`, plus `texts_metadata.xml`). The protected text-file loader `0x14fd082d0` formats `"data/base/config/gui/texts_%hs.xml"` from the chosen language id's table name (`0x14fd08342`, string `0x14574ec80`), lowercases it (`0x14fd0834b`, call `0x1403e2e30`), checks the file exists through VFS (`0x1403deaa0` at `0x14fd083be`), and if `langid > 11` or absent substitutes `"data/base/config/gui/texts_english.xml"` (`0x14fd083c7`, string `0x14574ecf0`, `0x14fd083d8`); then `0x14fd08d60` parses the stored path through `0x1403ab250` and the plain XML callback `0x1436a3b20` fills the per-language map at object `+0x20` keyed by `LineId`.
   - **A mod's text patch is recognized by its relative path:** any mod file ending `.xml` at the **same relative path as a game text document**, e.g. `data/base/config/gui/texts_german.xml` (German), `data/base/config/gui/texts_english.xml` (English), … `data/base/config/gui/texts_metadata.xml`. Mechanism: the per-mod mount `0x140402660` tests the mod file path's last 4 wide chars against `".xml"` (`0x14543fc50`, `0x140402d7a..db1`, call `0x140408480` at `0x140402dc6`); `0x140407750` maps the path to the target document path — `.include.xml` → ignored (`0x1404077a2..0x1404077e0`), `export.bin.xml` → `export.bin`, `.cfg.xml` → `.cfg`, `.fc.xml` → `.fc`, otherwise unchanged (`0x1404077e9..0x140407abf`; all `texts_*.xml` stay unchanged) — loads that **game target document** from VFS (`0x1403deaa0` at `0x14040820a`, open `0x1403dcc60` at `0x140408275`, read `0x1403ab990` at `0x140408286`, parse, cache in the archive's document map `archive+0x68` at `entry+0x78` via `0x14040f490` at `0x14040835e` and `0x140403640` at `0x14040836d`), and returns it. `0x140408480` loads the mod's own XML file through its virtual loader (`s_90.vt2` call at `0x140408575`, path arg2), compiles it as ModOps (`0x14074a4c0` at `0x14040875e`; root must be `<ModOps>`, `0x14074a5cd`, else `"Doesn't contain ModOps root node"` `0x14547b3e0`) and applies each op to the target document (`0x140748ee0` at `0x1404087fa`, context = the target doc `s_178`). **A mod text file must therefore be a `<ModOps>` patch; a plain `<TextExport>` document at that path is rejected at compile.**
   - **No other text folder/path is read in 117.** The hardcoded `data/config/gui/texts_english.xml` (`0x14543feb0`) and `data/config/gui/texts_german.xml` (`0x14543fe60`) at `0x1404072d0` — called from LoadMods `0x140403920` at `0x14040459f` when enabled mods exist — are **Anno 1800 paths** (1800's `0x1400a5160` uses the same two strings, 1800 names-files lines 1809-1810); 117's text files are under `data/base/config/gui/` and the 117 file index has **0 files** at `data/config/gui/texts_*`. `0x1404072d0` calls `0x140407750(archive, &out, path, 0)` on `data/base/config/export/assets.xml`, then those two text paths; for the two text paths the VFS check fails, the doc is null (missing-file log `{}` empty at `0x140407f51..0x140407f84`), and nothing is applied. A 117 mod file at `data/config/gui/texts_english.xml` (without `base/`) has no game target: its mount call of `0x140407750` reaches the same log `{}: Can't find file to patch: {}` (`0x14543ff88`, `0x140407f84`) and applies nothing.
   - **Mod's own localized name (profile/UI/log)** is separate: `modinfo.json` `ModName/{}` and `Category/{}` for 11 languages (English, French, Polish, Russian, Spanish, German, Chinese, Taiwanese, Japanese, Korean, Italian) and `Description/English` are read by `0x14045d2e0` (loop `0x14045dc40..0x14045dfa8`; formats `"ModName/{}"` `0x145442740`, `"Category/{}"` `0x145442770` via `0x14045ea50`) into modinfo+0x128 (job 154(b)); these are not game text files and say nothing about asset names.

2. **How a text is found for an asset (GUID, LineId, the Text element inside a ModOp).**
   - **Key is `LineId` (int64), not asset GUID.** Text-file callback `0x1436a3b20` (called from protected `0x14fddb490`) checks root `TextExport` (`0x14574ed40` via `0x142421490`), then `Texts` (`0x145640ff4`), iterates each `Text` (`0x14547f5f0`), finds child `LineId` (`0x14574ed4c`, compare at `0x1436a3dc2`), finds child `Text` (`0x1436a3e42`), converts its UTF-8 value to UTF-16 (`0x6b9d280(65001,…)` at `0x1436a3f86`/`0x1436a3fcb`), and inserts `LineId → wide string` into the map at target+`+0x20` (`lea rcx,[rdi+20h]` at `0x1436a401f`, call `0x1436e4500` at `0x1436a4034`). If converted length `<= 0` (`0x1436a3f91`) it skips — so `<Text />`/empty is absent.
   - **The asset carries that LineId as `OasisId`:** in 117 `assets.xml` the localised text key sits in `/Values/Text/OasisId` (int64), and its value equals a `LineId` in the language text file. Shipped checks: asset `1000212` (`GUID 1000212`, `Template Collectable`, `<Standard><Name>Collectable Flotsam Water</Name>`) has `<Text><OasisId>-6917297453044695070</OasisId></Text>` and `texts_english.xml` has `<Text><LineId>-6917297453044695070</LineId><Text>Flotsam</Text></Text>`; asset `151995` (`Template ModulePolygonField`, `<Name>Module Field Egyptian Barley</Name>`) has `OasisId -6904207109909194293` → `LineId -6904207109909194293` = `"Barley Field"`; numeric `InfoDescription` also matches a LineId (`-6907600993066211861` → `"Collect this with a ship before it sinks."`). Counted in 117 `assets.xml` (46,557,274 B): `<Name>` 43,564 (literal English authoring name, not a text-map key), `<Text>` 14,413, `<OasisId>` 7,947, `<LineId>` **0**, `LocaText`/`LineID` **0**; a shipped asset GUID (e.g. 1000212) occurs 0 times in `texts_english.xml`. Reader of the string `"OasisId"` `0x145662748` (only ref): `0x142870980` (`0x142870993..0x1428709c8`, call `0x14279ff70` with `"OasisId"` and dest `arg1+0x10`; registered in table `0x145668db0`) parses child `OasisId` of the Text block.
   - **GUID** is asset identity and the ModOps target helper only: `GUID="N"` becomes `//Asset[Values/Standard/GUID='N']` (legacy) or `//Values[Standard/GUID='N']` (short) via `0x140744a10`/`0x1407482a0` (job 154(d)); texts files contain no GUID keys.
   - **A `<Text>` element inside a ModOp** is ordinary XML content: ModOps (`0x140748ee0`, clone `0x1407304e0`, merge `0x14074c870`) inserts/merges it into the target document; the ModOps engine has no text lookup. For a mod's new building name the text must therefore end up in the language document as `<Text><LineId>N</LineId><Text>My name</Text></Text>` under `/TextExport/Texts` (e.g. `Add="/TextExport/Texts"` or a targeted `Replace`/`Merge`), while the asset's `/Values/Text/OasisId` (existing or added/merged by another ModOp) is `N`.
   - **Runtime lookup `0x143005e80` (637 B; args `manager`, `LineId`, `allowMissingMarker`, `langId`):** `LineId == 0` → null (`0x143005eaa`); optional id override map `0x1432f03d0()+0x98` (`0x143005ecb`); variation resolution in `texts_metadata.xml` map `manager+0x88` (`0x1436a41c0`, selectors `0xa03677464479f8f7`/`0x8010f99b4be4f3d2`, retry `0xa01c3be5ac2bd2c9`); then finds the language entry for `u16(langId)` in manager map `+0x40` (FNV-1a over the two bytes at `0x143005f9a`, key `w[node+0x10]` at `0x143005fa4`) and looks the resolved LineId up in that entry's map at `q[node+0x18]+0x20` (`0x143005fdb`), returning the wide string at node+0x18; if absent and `allowMissingMarker != 0` and `q[manager+0x80] != 0`, looks in the **single fallback map** `q[manager+0x80]` (`0x143006000`..`0x143006016` → `0x1436a39a0`); if that also misses, formats wide `"{0:08X} missing."` (`0x1456f8ac0`; `0x143006032`, formatting `0x1404fcc60` at `0x143006067` with the resolved LineId), inserts it into `q[manager+0x80]+0x20` (`0x143006080`) and returns it. With `allowMissingMarker == 0` it returns null instead (`0x1430060ce`).

3. **What happens when the language's file is missing.**
   - **File level:** protected `0x14fd082d0` — if `langid > 11` (`0x14fd08322`) or the VFS existence check `0x1403deaa0` (`0x14fd083be`) fails for `data/base/config/gui/texts_<lang>.xml`, it replaces the path with `data/base/config/gui/texts_english.xml` (`0x14fd083c7`, `0x14fd083d8`) and loads that **whole file**. This is a file-level stand-in, not a per-text fallback. In a full 117 install all 12 language files ship (`config.rda`), so for valid language ids this branch is not taken.
   - **Mod patch without target:** if a mod's text patch path has no game document (e.g. `data/config/gui/…` without `base/`, or a mistyped name), `0x140407750` finds no target, logs `{}: Can't find file to patch: {}` (`0x14543ff88` at `0x140407f51..0x140407f84`), and applies nothing.
   - **Chosen language file exists but lacks the LineId** (e.g. a mod patched only `texts_english.xml`, game language German): the chosen-language map lookup (`0x143005fdb`) misses; the getter then consults only the single fallback map at `CTextManager+0x80` (`0x143006000`, filled by protected code — no plain writer, job 72 UNKNOWN whether it is English); if `allowMissingMarker` is nonzero and the fallback map misses too, the game returns/caches `"{0:08X} missing."` with the LineId in uppercase hex; with `allowMissingMarker == 0` it returns null. **A mod must patch `texts_<lang>.xml` for every language it wants the text in**; `0x14fd082d0` does not per-text fall back to English.

4. **Order against the game's own text.**
   - The game's `texts_<lang>.xml` document (from `config.rda`) is the base DOM; every matching mod XML patch is applied to that same live document in **mod load order** (order formula = normal mods in dependency-resolved order, then mods with `Dependencies/LoadAfter: ["*"]`; job 154(c)); within one patch file ops run in XML document order; later mods see all DOM changes of earlier mods. A later mod's `Replace`/`Merge`/`Remove` on a `<Text>` element therefore replaces/removes the game's or an earlier mod's text.
   - **Duplicate LineIds — first wins.** `0x1436a3b20` inserts each `<Text>` record in document order via map insert `0x1436e4500`; if the key already exists, `0x1436e4500` returns the existing node (`0x1436e45d7`) without overwriting its value, and only a new key moves the wide string in (`0x1436e4659`). So simply `Add`-ing a second `<Text><LineId>N</LineId>…` for an existing game LineId does **not** override it; the mod must target the existing node (e.g. `Path="/TextExport/Texts/Text[LineId='N']"` with Replace/Merge) or use a new LineId in the asset's `OasisId`.
   - Different language files are separate documents and separate per-language maps: patching `texts_german.xml` does not change `texts_english.xml` or any other language; the chosen language id alone selects which map the getter reads (`0x143005f9a..0x143005fdb`).
   - `texts_metadata.xml` (`data/base/config/gui/texts_metadata.xml`, parsed by `0x1436a4280`, `CTextMetaData::LoadTexts`) is a separate `.xml` resource that can be patched the same way; it holds LineId/Name/FolderId/MasterId/VariationId and drives the getter's variation resolution (`0x1436a41c0`), not the text strings.

### Address / byte table (what · viewer today · finds again)

Viewer today: `rust/files/src/catalogue.rs` lines 43/49 hardcode `data/config/gui/texts_english.xml` (1800) and `data/base/config/gui/texts_english.xml` (117) — always English, no mod XML patch applied (`rust/files/src/mods.rs` does not exist in this tree yet). No code reads `OasisId`, ModOps texts or language maps; all rows not used.

| Address / bytes (today's `Anno117.exe`) | What the code does in the engine | Viewer | Finds again |
|---|---|---|---|
| `0x14fd082d0` (480 B, protected; thunk `0x1436a37d0`); `0x14fd08342 e8 99 f9 74 f0`, `0x14fd0834b e8 e0 aa 6d f0`, `0x14fd083d8 e8 f3 7a 68 f0` | Text-file loader for one language: formats `data/base/config/gui/texts_%hs.xml` from language table `0x145657830[langid]`, lowercases via `0x1403e2e30`, checks VFS (`0x1403deaa0`); if `langid>11` or absent uses whole `data/base/config/gui/texts_english.xml`; stores path and calls `0x14fd08d60` to parse. | not used (catalogue.rs hardcodes English) | strings `0x14574ec80` (`texts_%hs.xml`), `0x14574ecf0` (`texts_english.xml`); bytes at `0x14fd08342/4b/d8`; call at `0x14fd083be` |
| `0x14fd08d60` (314 B, protected) → `0x1403ab250` (1227 B) with callbacks `0x1436a39e0`/`0x1436a3b20` | Parses the text XML file stored in the language object: `0x1403ab250` opens via `0x1403dcc60`, reads via `0x1403ab990`, feeds the XML callback (`0x1436a3b20` from protected `0x14fddb490`). | not used | call `0x1403ab250` at `0x14fd08e72`; callback pointer `0x1436a39e0` at `0x14fd08446` |
| `0x1436a3b20` (1689 B); `0x1436a3dc2`, `0x1436a3e42`, `0x1436a401f 48 8d 4f 20`, `0x1436a4034 e8 c7 04 04 00` | Text-file XML callback: root `TextExport`, `Texts`, each `Text` with child `LineId` and child `Text`; UTF-8→UTF-16 (`0x6b9d280` cp 65001); inserts `LineId→wide string` in map `target+0x20` via `0x1436e4500`; skips empty/self-closing text (`0x1436a3f91`). | not used | strings `"TextExport"` `0x14574ed40`, `"Texts"` `0x145640ff4`, `"Text"` `0x14547f5f0`, `"LineId"` `0x14574ed4c`; call `0x1436e4500` at `0x1436a4034` |
| `0x1436e4500` (636 B) map insert; `0x1436e45d7` existing return; `0x1436e4659` value move | Inserts or finds a hash-map node; if the key exists it returns the existing node without touching its value (first occurrence wins); a new node takes the wide string value. | not used | callers `0x1436a4034` (text callback), `0x143006080` (missing marker cache); FNV-1a hash at `0x1436e45b9` |
| `0x143005e80` (637 B) text getter; `0x143005fdb e8 60 76 b5 fd`, `0x143006000 49 8b b6 80 00 00 00`, `0x143006016 e8 85 d9 69 00`, `0x143006032 48 89 45 d0` | Getter `(manager, LineId, allowMissingMarker, langId)`: id override map, variation resolve `0x1436a41c0`, chosen-language map `+0x40` → per-language map `+0x20` at `q[node+0x18]+0x20`; else single fallback map `+0x80` if marker allowed; else formats `"{0:08X} missing."`, caches it in `+0x80` map, returns it. | not used | strings `0x1456f8ac0` (`{0:08X} missing.`), selectors `0xa03677464479f8f7`/`0x8010f99b4be4f3d2`/`0xa01c3be5ac2bd2c9`; calls `0x140b5d640`/`0x1436a41c0`/`0x1436a39a0`/`0x1404fcc60` |
| `0x1404072d0` (649 B); `0x1404073c1`, `0x140407470` | Preload called from LoadMods `0x140403920` at `0x14040459f` when mods exist: calls `0x140407750(archive,&out,path,0)` for `data/base/config/export/assets.xml`, `data/config/gui/texts_english.xml`, `data/config/gui/texts_german.xml` (the last two are 1800 paths, absent in 117 → null doc and no effect). | not used | strings `0x14543fe00`, `0x14543feb0`, `0x14543fe60` (refs all 1 = this function) |
| `0x140407750` (3368 B); suffix tests `0x1404077a2`, `0x140407917`, `0x140407a24`; log `0x140407f51`..`0x140407f84`; target load `0x14040820a`, `0x140408275`, `0x140408286`; cache store `0x14040835e`, `0x14040836d` | Mod XML path mapping + target document loader: ignores `.include.xml`, maps `export.bin.xml`→`export.bin`, `.cfg.xml`→`.cfg`, `.fc.xml`→`.fc`, leaves all other `.xml` unchanged; loads target doc from VFS (or cached map `archive+0x68` entry `+0x78`) and caches it; logs `{}: Can't find file to patch: {}` on missing target; returns shared doc. | not used | wide strings `0x14543ff10`/`ff40`/`ff58`/`ff78`, log `0x14543ff88`; VFS `0x1403deaa0` call `0x14040820a`; doc at entry+0x78 |
| `0x140408480` (1177 B); `0x1404084c8`, `0x140408575`, `0x14040875e`, `0x1404087fa` | Per mod XML file: gets target doc via `0x140407750`, loads mod patch XML through `s_90.vt2` (path arg2) into `s_1b8`, compiles with `0x14074a4c0`, applies ops with `0x140748ee0(op, ctx=target doc, 1, 1)` in order. | not used | callers `0x140402dc6`; strings/roots `ModOps` `0x14547b3d8`, `0x14547b518`, `0x14547b3e0` |
| `0x140402660` (partial), `.xml` compare at `0x140402d7a..db1` against `0x14543fc50`, call `0x140408480` at `0x140402dc6` | Mount one mod: walks its files; for every path ending `.xml` calls `0x140408480(archive, path, modRecord)` (texts, assets, templates, metadata all through this). | not used | string `.xml` `0x14543fc50`; call `0x140402dc6` |
| `0x1403deaa0` (438 B) VFS exists; `0x1403deb2e` call `0x1404096a0(archive+0x218,…)`; `0x1403dcc60` (908 B) VFS open; `0x1403dcf12` call `0x140409360(archive+0x218, file)` | VFS existence/open: checks mod archive file map (`archive+0x68` via `0x1404096a0`) before game archive index; `0x140409360` serves mod-replaced files from byte vector `entry+0x70` (raw bytes) or through modinfo/handler; `0x1403deaa0` is what protected text loader uses for the language-file existence test. | not used | calls `0x1403deaa0` at `0x14fd083be`, `0x1403dcc60` at `0x1403ab32f`/`0x140408275` |
| `0x1436a4280` (1097 B) `CTextMetaData::LoadTexts`; path `"data/base/config/gui/texts_metadata.xml"` `0x14574ec30` | Loads texts_metadata.xml into four maps (LineId/Name/FolderId/MasterId/VariationId); used by getter's variation resolution `0x1436a41c0`; patchable as an ordinary `.xml` resource at its path. | not used | path string `0x14574ec30`, call at `0x1430071ea`; callback `0x1436a46d0` |
| `0x142870980` (73 B) `OasisId` reader; `0x1428709b7` call `0x14279ff70` | Parses `OasisId` child of an XML node (`"OasisId"` at `0x145662748`) into field +0x10 (table `0x145668db0`); only reference to the `OasisId` string. | not used | string `0x145662748` (single ref `0x142870996`) |
| `0x14045d2e0` language loop `0x14045dc40..0x14045dfa8`; `"ModName/{}"` `0x145442740`, `"Category/{}"` `0x145442770` | Reads modinfo.json localized `ModName/{lang}`/`Category/{lang}` (11 languages) + `Description/English` into modinfo+0x128 maps; the mod's own display name in log/profile, not asset texts. | not used | job 154(b); loop call `0x14045dc89`/`0x14045dcb5`; strings `0x145442740`, `0x145442770` |
| `0x140744a10` / `0x1407482a0` (job 154(d)) | ModOp `GUID="N"` helper → `//Asset[Values/Standard/GUID='N']` (legacy) or `//Values[Standard/GUID='N']` (short); scans asset XML for Standard/GUID. GUID is not a text key. | not used | job 154(d) §3.1; strings `0x14547b618`/`0x14547b4d0` |

### Shipped data examples (re-read 2026-12-29)

- **117 text files in `config.rda`:** 13 files under `data/base/config/gui/`: `texts_english.xml` (6,959,228 B; 44,530 `<Text>` records; 44,400 unique LineIds; 44,327 non-empty), `texts_german.xml` 7,181,365 B, `texts_spanish.xml` 6,913,723 B, `texts_french.xml` 7,274,021 B, `texts_italian.xml` 6,838,877 B, `texts_japanese.xml` 9,312,818 B, `texts_korean.xml` 8,348,377 B, `texts_polish.xml` 7,016,014 B, `texts_brazilian.xml` 6,866,795 B, `texts_russian.xml` 8,666,944 B, `texts_simplified_chinese.xml` 8,059,303 B, `texts_traditional_chinese.xml` 7,924,253 B, `texts_metadata.xml` 7,898,151 B; all 12 language files have the same 44,400 LineId set (old counts confirmed in `data-loading-speed.md`). Exact index search for `data/config/gui/texts_english.xml` (without `base/`) = **0 files**.
- **117 `assets.xml`:** 46,557,274 B; 43,564 `<Name>`, 14,413 `<Text>`, 7,947 `<OasisId>`, 0 `<LineId>`, 0 `<LocaText>`/`<LineID>`. `texts_english.xml` contains 0 occurrences of asset GUID `1000212`.
- **LineId match examples:** asset 1000212 `<OasisId>-6917297453044695070</OasisId>` ↔ `texts_english.xml` line 2506 `<LineId>-6917297453044695070</LineId>` / line 2507 `<Text>Flotsam</Text>`; asset 151995 ModulePolygonField (Name "Module Field Egyptian Barley") OasisId `-6904207109909194293` ↔ texts line 134571/134572 "Barley Field"; asset 1000212 InfoDescription `-6907600993066211861` ↔ texts line 100297/100298 "Collect this with a ship before it sinks."
- **`0x1404072d0` proof of dead 1800 paths:** only three refs of the three path strings exist (each used once at `0x140407302/0x1404073b6/0x140407465`); `refs 0x14543feb0` = 1 hit in `0x1404072d0`; same strings in 1800 names-files under `0x1400a5160`.

### Old-doc corrections (placed at the old lines)

- `docs/anno117/engine/runtime/ANNO117-07-EXECUTABLE.md` Job 154(d) §1.1 (line 1160) and §9 row (line 1463): **clarified 2026-12-29 (Job 159):** `0x140407750` loads/caches the **target game document** at the mapped relative path from VFS (or returns the cached doc at `archive+0x68` entry `+0x78`); it is not the loader of the mod XML file. The mod patch XML itself is loaded via `s_90.vt2` (`0x140408575`) into `s_1b8`, compiled by `0x14074a4c0` and applied to that target doc `s_178` with `0x140748ee0`. Also job 154(d) §1.1 line 1158/1462's "loads a game data file … then iterates mod XML files" describes the net effect; `0x140402660` is the per-mod mount and the target doc is loaded per mod file inside `0x140408480`.
- `docs/anno117/engine/data-loading-speed.md` §4 (lines 1623-1625, text loader) and line 1400-1404: **confirmed 2026-12-29 (Job 159):** protected loader `0x14fd082d0` body is read (filename `data/base/config/gui/texts_%hs.xml` from table `0x145657830`, lowercase, VFS existence, whole-file fallback `data/base/config/gui/texts_english.xml` when language file absent or langid > 11, then `0x14fd08d60` → `0x1403ab250` with callback `0x1436a3b20` inserting LineId→wide string into `+0x20`). File-level English fallback only; `q[CTextManager+0x80]` filler remains UNKNOWN (job 72 WRONG stands).
- `docs/anno117/engine/data-loading-speed.md` §4 line 1615-1622 (text callback `0x1436a3b20`): **confirmed 2026-12-29 (Job 159)** including UTF-8 cp 65001, empty skip `0x1436a3f91`, map insert at `0x1436a401f`/`0x1436a4034`.

### UNKNOWN / not checked

- Which UI panel reads `Values/Text/OasisId` and calls getter `0x143005e80` for a building name was not traced end to end; the OasisId↔LineId data link and the OasisId reader `0x142870980` + getter are proven.
- Allocator/filler of `q[CTextManager+0x80]` (fallback map) remains protected/UNKNOWN (job 72); only its two uses in the getter are plain (`0x143006000`, `0x143006016`) and `0x1436a3b20`/`0x143006080` write into it.
- Whether a mod's `texts_<lang>.xml` patch doc cached in `archive+0x68` is what the protected language loader reads after LoadMods was not stepped in a live process; code chain proven: mount loads/patches target doc at the path, loader later asks VFS/archive for the same path (existence via `0x1403deaa0`/`0x1404096a0`), and job 154(d) §7.3 proves mods patch the same live document in load order. Startup order of LoadMods vs first `CTextManager` load is INFERRED (mods load during init `0x140403800`; `0x143005a20` registers text callbacks and calls `0x14e22a0b0`).
- `0x1404072d0`'s two dead text paths: whether the missing-file log line actually appears in `mod-loader.log` at startup was not observed in a run; code path builds the log with empty `{}` (`0x140407f0f..0x140407f84`) and arg4=0.
- No game frame/run observed; proof is exe code + shipped files. Scratch `job159` deleted after answer.

## Job 157 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`callers`/`refs`/`files` + shipped 117 `.cfg`/`.fc`/`.ifo`; subagent 157A, parent raw-verified `0x140408920`, `0x140407750` branches `0x140407bb2/0x140407be6/0x140407c45/0x140407f51/0x140407922/0x140407a29`, `0x140408b10` serialize `0x140408b83/0x140408c6a/0x140408f9c/0x140408ffe/0x140409006`, `0x1407657c0` CDATA/format calls, `0x140765d40` CDATA/repack bytes, `0x14072b9d0` writers and all key call-site bytes today): how a mod patches a cfg, an fc or an ifo file

> **Read again by `checks`, 2026-12-29, in today's `Anno117.exe`: usable for `rust/files/src/mods.rs`.**
> - confirmed 2026-12-29: every name is made small (`0x140402cf8`); a name that ends in `.xml` goes to the patches (`0x140402d76`..`dc6`), all others are whole files. Of the patches
>   `.include.xml` is left out, `.cfg.xml`, `.fc.xml` and `export.bin.xml` lose their `.xml`, any other keeps its name (`0x1404077a9`, `0x140407832`, `0x140407922`, `0x140407a29`).
>   No text "ifo.xml" is in the exe, so an `.ifo` can only be replaced whole.
> - confirmed 2026-12-29: the order. A patch takes the text that is in memory already, if an earlier patch made one (`0x140407bb7`), else the file as it stands by then; a later whole file
>   takes the place of all before it (`0x1404034a8`..`e3` writes over the text and its bytes); at the end each changed text is written out once (`0x140408b83`, `0x140408c6a`, `0x140408f9c`).
> - confirmed 2026-12-29: a `.cfg.xml` whose `.cfg` is nowhere is dropped without a word (`0x14040820f` to `0x1404083da`).
> - NOT read again: how the numbers in a `.fc` are taken apart and put together (`0x1407657c0`, `0x140765d40`), the operations themselves (job 154), in which order the mods come.

**Short answer — the Wanted points.**
1. **Which kinds are patched?** **`.cfg`: YES** — a mod file ending `*.cfg.xml` (lowercased) is a `<ModOps>` XML patch applied to the same path minus `.xml` (`*.cfg`). **`.fc`: YES** — a mod file ending `*.fc.xml` is a `<ModOps>` patch applied to `*.fc`, read through the dedicated `.fc` reader `0x1407657c0` and written back through `0x140765d40`. **`.ifo`: NO** — there is no `.ifo.xml` suffix or branch anywhere in the loader (`text "ifo.xml"` = 0 occurrences); `foo.ifo.xml` falls into the default suffix branch (target = literal `foo.ifo.xml`, which does not exist) and is dropped; a `.ifo` file (no `.xml` suffix) is only a whole-file replacement.
2. **How patch vs whole file is told.** By the **lowercased file-name suffix** in `0x140402660`: each mod path is lowercased through the locale facet (`0x140391050` at `0x140402cf8..0x140402d18`), then last 4 wide chars compared with `".xml"` (`0x14543fc50`, `0x140402d7a..0x140402db1`, call `0x140408480` at `0x140402dc6`); every non-`.xml` suffix (including `.cfg`, `.fc`, `.ifo`) goes to the whole-file branch `0x1404032d0`. A `.xml` file is *always* treated as a patch: `0x140408480` compiles it with `0x14074a4c0`; root must be exactly `ModOps` (`0x14547b3d8`, check `0x14074a5c6..5cd`), else `Doesn't contain ModOps root node` (`0x14547b3e0`, log at `0x14074aa12`); there is no whole-file fallback for a non-ModOps `.xml`. Inside `0x140407750` the patch's target path is chosen by suffix: `.include.xml` (`0x14543ff10` at `0x1404077a9`) → skipped/null (`0x1404077d4`); `export.bin.xml` (`0x14543ff58` at `0x140407832`) → `export.bin`, mode 1 (`0x1404078f7`); **`.cfg.xml`** (`0x14543ff40` at `0x140407922`) → strip `.xml` → `.cfg`, mode 0 (`0x140407969..0x14040799b`, `r12d=0x10`, `r13d=0`); **`.fc.xml`** (`0x14543ff78` at `0x140407a29`) → strip `.xml` → `.fc`, mode 2 (`0x140407a69..0x140407a77`, `r13d=2` at `0x140407a92`); anything else → same path unchanged, mode 0 (`0x140407aba`). So `foo.ifo.xml` targets `foo.ifo.xml`, not `foo.ifo`.
   - The outside lead (cfg-fc-patches) is only a hint; in 117 the decision is the `.xml` suffix, not the XML root. `$auto` is **NOT PRESENT** in 117 (`text '$auto'` = 0; the `"auto"` string `0x145479e48` is unrelated functions `0x140721cc0`/`0x144f0f760`/`0x145174eb0`).
3. **Every operation / target finding.** cfg/fc patch files run through the **same ModOps compiler/applier as assets and texts** (job 154(d)): `0x140408480` → `0x140407750` (target doc) → mod XML read at `0x140408575` (table `0x145440460` slot `[+0x10]` → `0x1404118a0` → `0x140408920`: `0x14044cc40` at `0x14040895c` joins `mod+0x40`+path and reads the mod file, `0x140742670` at `0x140408aa4` parses XML into `s_1b8`) → compile `0x14074a4c0` at `0x14040875e` → apply `0x140748ee0(op, &targetDoc, 1, 1)` at `0x1404087fa`. There is no cfg/fc-specific operation set and no `$auto` ID assignment. Operations (PROVEN, line-level proof in Job 154(d) §2–§6): 1 `Asset` (fixed `/AssetList/Groups[Group/Assets][last()]/Group[Assets][last()]/Assets[last()] | (/Group//Assets)[last()]`; `BaseAssetGUID` clone inserted after base, else append); 2 `Assets`/legacy `Type="assets"`/short `Add=""`; 3 `add`/`Add`; 4 `addAfter`/`addNextSibling`/`Append`; 5 `addBefore`/`addPrevSibling`/`Prepend`; 6 `remove`/`Remove`; 7 `replace`/`Replace` (empty content = remove; multiple top-level nodes inserted in reverse order); 8 `merge`/`Merge` (recursive by name/occurrence, `ModItem Merge/Append/Prepend`); 9 `Group`/`Include` (children in order, Condition, MaxRepeat 1..1000). Modifiers: `Condition`, `Skip` (presence), `AllowNoMatch` (presence, logger only), `Content`/`ModOpContent`/`ModValueContent`/`ModOpTemp`, `ModValue Merge/Remove/Insert`, `SkipParent`. Target resolution: `Path` (legacy `Type`+`Path` or short `Add=`/`Append=`/… value) is compiled once (`0x140743070` → `0x140744a10`) to XPath 1.0 and evaluated against the **target document DOM** (`0x140748c50` → pugixml `0x140739cc0`); for cfg the DOM is `<Config>…`, for fc `<DummyRoot>…` (ordinary absolute/descendant XPath works, e.g. `//Models`, `/DummyRoot/Groups`). Helpers build assets.xml-shaped paths only: `GUID=` → `//Asset[Values/Standard/GUID='N']` legacy / `//Values[Standard/GUID='N']` short (`0x1407482a0`), `Property=` → `//X[../../Values]`, `Template=` → `//Template[Name='X']` (`0x140748950`), `@N/…` → `//Values[Standard/GUID='N']/…`; they normally match nothing in cfg/fc. `$option` and `#modid` substitution (`0x140743aa0`) works in cfg/fc expressions too. No match logs `No matching node for Path "…"` (`AllowNoMatch` only picks the lighter logger; op still does nothing).
   - **Target loading:** map lookup in `archive+0x68` tree by lowercased target path; if entry `+0x78 != 0` (`0x140407bb2 48 83 7b 78 00`, `0x140407be6 48 8b 43 78 … 48 8b 83 80 00 00 00`) returns the cached doc holder (+0x80 ref). Else branch on mode `r13d` (`0x140407c45 45 85 ed 0f 84 39 05 00 00`): **mode 0** (`.cfg.xml`, plain `.xml`) → `0x140408187`: VFS resolve `0x1403deaa0` at `0x14040820a` (fail → `je 0x1404083da` returns null **silently**, no log), VFS open `0x1403dcc60` at `0x140408275`, size `0x1403ab990`, alloc/read, doc holder `0x1404105b0` at `0x1404082c8`, reset `0x140731100` at `0x1404082d6`, pugixml parse `0x14072ff00` at `0x140408305` (bytes `e8 f6 7b 32 00`); caches entry via `0x14040f490` + `0x140403640` (`0x14040835e..0x14040836d`) with mode 0 at `+0x88`. **mode 1/2** (`export.bin.xml`, `.fc.xml`) → `0x140407c4e..0x140407ecc`: VFS read; empty/missing logs `"{}: Can't find file to patch: {}"` (`0x14543ff88`, lea at `0x140407f51` `48 8d 0d 30 80 03 05`, log call `0x14040a680` at `0x140407faa` `e8 d1 26 00 00`); success calls factory `0x14072b540(out, data, size, targetPath)` at `0x140408036` (`e8 05 35 32 00`). Factory `0x14072b540`: filename `export.bin` (`0x14547a8a8`) → `0x140768770` (`0x14072ba68`), extension `.fc` (`0x14547a8a0`) → `0x1407657c0` (`0x14072b800`, `about 0x1407657c0`: one caller `0x14072b800` in `0x14072b540`), else pugixml (`0x1404105b0`, `0x140731100`, `0x14072c3d0`, `0x14072c730`, `0x14072d210`, BOM `0x14072b943`).
4. **Order against a whole file of another mod at the same path P.** Mods mount one by one in `s_3e8` load order (normal phase then late phase; `0x140403920` calls `0x140402660` at `0x14040493c`). File-map entry (`archive+0x68`): `+0x40` source mod, `+0x48` path, `+0x70` serialized/raw bytes vector pointer, `+0x78` doc holder (+0x80 ref), `+0x88` mode dword (`0` XML/cfg, `1` export.bin, `2` fc). VFS open `0x140409360` (called by `0x1403dcc60` at `0x1403dcf12` `e8 49 c4 02 00`) serves `entry+0x70` bytes if present (`0x140409525`), else reads the source mod via `0x14044d490` (`0x140409575` `e8 16 3f 04 00`).
   - whole `P` → whole `P`: later whole file wins (map entry overwritten: source=later, path, bytes/doc/mode reset; `0x1404032d0`, `0x1404034a8..0x1404034e3`).
   - patch `P` → patch `P`: both apply sequentially to the **same cached DOM**; later sees earlier's changes (`0x140407bb2`/`0x140407be6` + `0x140408480`); conflicting edits last-wins.
   - whole `P` (earlier) → patch `P` (later): patch sees entry with `+0x78==0`, mode-0/fc target load reads the earlier mod's whole file through VFS (`0x140409360` → source read) and patches it → **earlier whole file + later patch**.
   - patch `P` (earlier) → whole `P` (later): later whole overwrites map entry and clears the doc holder (`0x1404034db` moves zeros to `+0x78`; `0x1404034e3` sets `+0x88=0`) → **later whole file, earlier patch discarded** (a still later patch would patch it).
   - **Finalization:** after the mount loop, `0x140408b10` (called from `0x140403920` at `0x140404ad5` `e8 36 40 00 00`) walks the file map; for each entry with `+0x78 != 0` (`0x140408b88`) calls `0x14072b9d0(holder, writer, path)` at `0x140408c6a` (`e8 61 2d 32 00`); `0x14072b9d0` dispatches `export.bin` → `0x140769bd0` (`0x14072ba68`), `.fc` → `0x140765d40` (`0x14072bae4`), else generic XML writer `0x140730730` (`0x14072bb16`). It stores the resulting byte vector at `entry+0x70` (`0x140408f9c 48 89 4f 70`), clears `+0x78` (`0x140408ffe` `0x1403f5bb0` move zeros) and `+0x88` (`0x140409006 89 87 88 00 00 00`). VFS then serves the patched bytes to the game's readers (`0x140409360`).

### `.fc` format, reader and writer (117's `.fc` is XML-like text with binary `CDATA[...]` blocks)
- Shipped example `data/dlc03/graphics/roman_egypt/buildings/production/field/dovevote/egypt_dovecote_01.fc`: starts `<DummyRoot><hasValue>1</hasValue>…`; at file offset 19962 bytes `…3c 6d 5f 53 65 71 75 65 6e 63 65 49 64 73 3e 43 44 41 54 41 5b 04 00 00 00 02 7e 00 0f 5d 3c 2f…` = `<m_SequenceIds>CDATA[` + u32 byte length 4 + 4 raw bytes + `]`. `.cfg` (`<Config>…`) and `.ifo` (`<Info>…`) are plain XML text.
- Reader `0x1407657c0` (1404 B; one caller `0x14072b800`): tokenizes `.fc` text; on `[` (`0x140765ba3 if t1 != 91`) reads six chars and compares `"CDAT"` (`0x54414443` at `0x140765faa` in writer / reader `0x140765bd0` compares `s_2e8 != 6` and word `0x5b41`), sets CDATA flag; reads u32 `N` via `0x140566aa0(arg2,&home_10,4)` at `0x140765972`, computes `count = N/4` (signed `div 4`: `0x14076598e if home_10 / 4 <= 0`), loops `count` times reading 4-byte little-endian int32 (`0x140566aa0(...,4)` at `0x1407659e8`) and formatting decimal `"{:d}"` (`0x14547f280`, `0x14076599b`) via `0x1404706e0` at `0x1407659d0`; then parses transformed text into a doc (`0x1404105b0` at `0x140765aee`, `0x14072c730` at `0x140765b92`, `0x14072d210` at `0x140765c67`).
- Writer `0x140765d40` (1052 B; one caller `0x14072bae4`): writes DOM as XML via `0x140730730` at `0x140765db6`; scans text: on `[` (`0x140765f67 80 fb 5b 0f 85 41 ff ff ff`) + six chars `"CDAT"` (`0x54414443` at `0x140765faa`) + `"A["` (`0x5b41` at `0x140765fb0`), collects decimal ints until `]` (`0x140765fe0 `if r2 == 93`), writes u32 byte length `(end-begin)&~3` (`0x140766025 home_10 = (s_280 - s_288) & 0xfffffffc`; call `0x140740310(arg2,&home_10,4)` at `0x14076603b`), then each int32 raw (`0x140740310(arg2,&home_10,4)` at `0x140766068`), restoring `.fc` `CDATA[...]` blocks.

### Viewer today
`rust/files/src/mods.rs` does **not exist in this tree** and no mod-loading code exists under `rust/` (no modinfo/ModOps references); all rows "not used". Today the viewer reads unpatched `.cfg`/`.fc`/`.ifo` files. Needed rule for planned F51 step 3: `.cfg.xml`/`.fc.xml` → ModOps patches on `<Config>`/`<DummyRoot>` DOM; `.ifo` only whole-file replacement; order table above.

### Address / byte table (what · viewer today · finds again)
| Address / bytes (today's `Anno117.exe`) | What the code does in the engine | Viewer | Finds again |
|---|---|---|---|
| `0x140402660` lowercasing `0x140402cf8 e8 53 e3 f8 ff` call `0x140391050`; `.xml` test `0x140402d76 49 83 fe 04 72 54 ba 04 00 00 00 4c 8d 05 c8 ce 03 05`; call `0x140402dc6 e8 b5 56 00 00` | Per-mod mount: lowercases each path wchar via locale facet, tests suffix `.xml` (`0x14543fc50`) → `0x140408480`; `.lnk`/`export.bin`/other branches → whole-file `0x1404032d0`. | patch-vs-whole rule | wide string `0x14543fc50`; call `0x140408480`; byte pattern at `0x140402d76` |
| `0x1404032d0..0x1404034e3` (`0x1404032d0 4c 8b 9d c8 03 00 00 4c 89 5d 00 c6 45 28 00 48 89 5d 30`, `0x1404034db e8 d0 26 ff ff`, `0x1404034e3 41 89 87 88 00 00 00`) | Whole-file replacement: inserts/overwrites file-map entry with source mod `+0x40`, path `+0x48`, clears bytes `+0x70`/doc `+0x78`, mode `0` at `+0x88`; later mod wins. | whole file order | bytes at `0x1404032d0/4db/4e3`; `0x1403f5bb0` move |
| `0x140407750` suffixes `0x1404077a9` (`.include.xml`), `0x140407832` (`export.bin.xml`), `0x140407922` (`.cfg.xml`), `0x140407a29` (`.fc.xml`), `0x140407aba` (same path), `0x1404078f7` (`r13d=1`), `0x140407a92` (`r13d=2`) | Mod patch path → target path + mode (0 XML/cfg, 1 export.bin, 2 fc); `.include.xml` null; `.ifo` has no suffix branch. | cfg/fc target mapping | wide strings `0x14543ff10/ff58/ff40/ff78`; bytes at branch sites |
| `0x140407bb2 48 83 7b 78 00 0f 84 88 00 00 00`; `0x140407be6 48 8b 43 78 49 89 06 48 8b 83 80 00 00 00` | If map entry has cached doc `+0x78 != 0`, returns its holder (`+0x78` ptr, `+0x80` ref); patch+patch shares the DOM. | cached doc reuse | bytes at `0x140407bb2`/`0x140407be6` |
| `0x140407c45 45 85 ed 0f 84 39 05 00 00`; `0x140407f51 48 8d 0d 30 80 03 05`; `0x140407faa e8 d1 26 00 00`; `0x140408036 e8 05 35 32 00` | Mode dispatch: 0 → silent parse branch `0x140408187`; 1/2 → VFS read + factory `0x14072b540`; missing/empty in 1/2 logs `Can't find file to patch` (`0x14543ff88`). | `.fc` target load/error | bytes at `0x140407c45/0x140407f51/0x140407faa/0x140408036`; string `0x14543ff88` |
| `0x140408187..0x140408305` (`0x140408202` call `0x1403deaa0`; `0x140408275` call `0x1403dcc60`; `0x1404082c8` call `0x1404105b0`; `0x140408305 e8 f6 7b 32 00`) | Mode-0 target loader: VFS exists/open/read, doc holder `0x1404105b0`, `0x140731100`, pugixml parse `0x14072ff00`; caches entry via `0x14040f490`/`0x140403640` (`0x14040835e..36d`). | parsing target `.cfg` DOM | calls `0x1403deaa0`/`0x1403dcc60`/`0x14072ff00` inside `0x140407750` |
| `0x14072b540` (filename `export.bin` `0x14547a8a8` → `0x140768770` at `0x14072ba68`; `.fc` `0x14547a8a0` → `0x1407657c0` at `0x14072b800`; else pugixml `0x14072c730`/`0x14072d210`) | Target factory: export.bin → `0x140768770`; `.fc` → dedicated `.fc` reader `0x1407657c0`; `*.cfg.xml` (mode 0) uses direct parse at `0x140408305`; generic XML parse. | fc reader choice | strings `0x14547a8a8`/`0x14547a8a0`; call site `0x14072b800` |
| `0x1407657c0` (`0x140765ba3` `[`; `0x140765bd0`/`0x140765be0` `CDATA[`; `0x140765972` call `0x140566aa0`; `0x14076599b` `{:d}` `0x14547f280`; `0x1407659d0` call `0x1404706e0`; `0x140765aee`/`0x140765b92`/`0x140765c67`) | `.fc` reader: detects `[CDATA[`, reads u32 byte count, formats `count/4` int32s as decimal (`{:d}`), parses pugixml doc. | reading 117 `.fc` target | bytes/format string; calls `0x140566aa0`, `0x1404706e0`; `0x1404105b0`/`0x14072c730`/`0x14072d210` |
| `0x140765d40` (`0x140765db6` call `0x140730730`; `0x140765f67 80 fb 5b 0f 85 41 ff ff ff`; `0x140765faa` `0x54414443`; `0x140765fb0` `0x5b41`; `0x140765fe0` `0x5d`; `0x140766025` `& 0xfffffffc`; `0x14076603b` call `0x140740310`) | `.fc` writer: XML text via `0x140730730`, then repacks decimal number list after `[CDATA[` until `]` into u32 byte length + int32 array. | writing patched `.fc` bytes | bytes at `0x140765f67/0x14076603b`; immediates `0x54414443`/`0x5b41`/`0x5d` |
| `0x140730730` | Generic pugixml XML writer (writes DOM to text); cfg patch output; first step of `.fc` writer. | writing `.cfg` bytes | called from `0x14072bb16` and `0x140765db6` |
| `0x140408b10` (`0x140408b88` check `+0x78`; `0x140408c6a e8 61 2d 32 00` call `0x14072b9d0`; `0x140408f9c 48 89 4f 70`; `0x140408ffe e8 ad cb fe ff`; `0x140409006 89 87 88 00 00 00`) | Post-mount finalizer: every cached doc (`+0x78 != 0`) serialized via `0x14072b9d0`; byte vector stored at `+0x70`, doc `+0x78` cleared, mode `+0x88` cleared. | final bytes for VFS/game | caller `0x140404ad5`; bytes at `0x140408b88/0x140408c6a/0x140408f9c/0x140408ffe/0x140409006` |
| `0x14072b9d0` (`export.bin` → `0x140769bd0` at `0x14072ba68`; `.fc` → `0x140765d40` at `0x14072bae4`; else `0x140730730` at `0x14072bb16`) | Writer dispatch by path: export.bin / `.fc` / generic XML. | cfg/fc output selection | strings `0x14547a8a8`/`0x14547a8a0`; call sites above |
| `0x140408480` (`0x1404084c8 e8 83 f2 ff ff`; `0x140408575 ff 50 10`; `0x14040875e e8 5d 1d 34 00`; `0x1404087fa e8 e1 06 34 00`) | Per-patch handler: target doc via `0x140407750`; mod XML via table `0x145440460` slot `[+0x10]` (`0x1404118a0` → `0x140408920`); compile `0x14074a4c0`; apply `0x140748ee0`. | per-file entry | call sites and table `0x145440460` |
| `0x140408920` (`0x14040895c e8 df 42 04 00` call `0x14044cc40`; `0x140408aa4 e8 c7 9b 33 00` call `0x140742670`) | Mod XML loader: `0x14044cc40` reads mod file from `mod+0x40`+path; `0x140742670` parses XML. | reading patch XML from mod | calls `0x14044cc40`/`0x140742670`; table slot `0x145440470` = `0x1404118a0` |
| `0x14074a4c0` (`0x14074a5c4 8b c0 48 8d 15 0b 0e d3 04 e8 82 96 80 04 85 c0 0f 85 38 04 00 00`; `0x14074aa12`) | ModOps compiler: root must equal `ModOps` (`0x14547b3d8`), else logs `Doesn't contain ModOps root node` (`0x14547b3e0`). | root rule for patches | strings `0x14547b3d8`/`0x14547b3e0`; bytes at `0x14074a5c6` |
| `0x140407560` (`0x14543ff08` at `0x1404075c5`, `0x14543fef8` at `0x1404075be`, `0x14543ff30` at `0x1404075cc`; call `0x1403af0b0` at `0x1404076c0`) | Walks file map and collects keys ending `.fx`, `.fxh`, `.fxs` into vector `archive+0x78`; called from LoadMods at `0x140404457`/`0x140404b4d`. **Not** cfg/fc patch lookup. | not used for cfg/fc; purpose outside job | strings `0x14543ff08/0x14543fef8/0x14543ff30`; callers in `0x140403920` |
| `0x140409360` (`0x140409525` copies `+0x70` bytes; `0x140409575 e8 16 3f 04 00` call `0x14044d490`) | Mod archive/VFS open hook: serves entry `+0x70` bytes if present, else reads the source mod file via `0x14044d490`. | reading earlier whole file / final patched bytes | call at `0x1403dcf12`; offsets `+0x70`/`+0x40` |
| `0x1403deaa0` / `0x1404096a0` / `0x1403dcc60` | VFS existence/open: `0x1403deaa0` checks mod archive map (`0x1404096a0`); `0x1403dcc60` open (calls `0x140409360` at `0x1403dcf12`). | mod overlay reading | call chain `0x140407750` → `0x1403deaa0`/`0x1403dcc60` |

### Shipped data / checks
- `.cfg` XML-like text: `data/dlc03/graphics/roman_egypt/buildings/production/field/dovevote/egypt_dovecote_01.cfg` starts `<Config><ConfigType>MAIN</ConfigType>`.
- `.fc` XML-like text with binary `CDATA[...]` blocks: same folder `egypt_dovecote_01.fc` starts `<DummyRoot><hasValue>1</hasValue>…`; offset 19962 shows `<m_SequenceIds>CDATA[` + u32 `4` + `02 7e 00 0f` + `]`.
- `.ifo` plain XML: `data/base/graphics/celtic/buildings/ornaments/grounds/dirt_ground/dirt_ground_01x01_v1.ifo` starts `<Info><BoundingBox>`.
- Strings: `.cfg.xml` `0x14543ff40` (only `0x140407922`), `.fc.xml` `0x14543ff78` (only `0x140407a29`), `.include.xml` `0x14543ff10` (only `0x1404077a9`), `export.bin.xml` `0x14543ff58` (only `0x140407832`), `.ifo.xml` **0 found**, `$auto` **0 found**.

### Old-doc corrections (placed at the old lines too)
- §1.1 (old line): "`0x140408480`: calls `0x140407750` to resolve/load the mod XML file (`0x1404084c8`)" → **WRONG, 2026-12-29 (Job 157):** `0x140407750` resolves the **target game/mod file** to a target path (`.cfg`/`.fc`/`export.bin`/same path) and returns the target's current doc holder (`s_178`); the mod patch XML is loaded at `0x140408575` (table `0x145440460` slot `[+0x10]` → `0x1404118a0` → `0x140408920`; `0x14044cc40` + `0x140742670`) into `s_1b8`, compiled by `0x14074a4c0`, applied by `0x140748ee0` with `s_178` as context.
- §1.2 old line: "If no matching game resource exists, logs `Can't find file to patch`" → **WRONG, 2026-12-29 (Job 157):** that log (`0x14543ff88`, `0x140407f51`/`0x140407faa`) fires only for `export.bin.xml`/`.fc.xml` targets (mode `r13d != 0`); `.cfg.xml`/ordinary `.xml` mode-0 branch `0x140408187` returns null silently on missing target (`0x14040820f`/`0x1404083da`).
- Old table line 1143 `.fxs`/`0x140407560` "patch-file lookup (cfg/fc patch helper; not further decoded)" → **WRONG, 2026-12-29 (Job 157):** `0x140407560` collects file-map keys ending `.fx`/`.fxh`/`.fxs` (`0x14543ff08`/`0x14543fef8`/`0x14543ff30`) into vector `archive+0x78`; it is not cfg/fc lookup; `.fxs` belongs only there.
- Old table row `0x140407750`: "loads XML; logs missing target" → **clarified:** resolves target path, loads/caches target doc (`0x72ff00` for cfg/XML, `0x14072b540` → `0x1407657c0` for `.fc`), not the mod patch XML; missing-target log only as above.
- Old line 1476 `$auto` NOT PRESENT: **confirmed 2026-12-29** (`'$auto'` 0 occurrences; `"auto"` `0x145479e48` unrelated).
- Job 154(d) line "`.include.xml` ... `.cfg.xml` ... `.fc.xml` ... otherwise same relative path" **confirmed 2026-12-29**, and suffix decision by `.xml` in `0x140402660` before root check.

### UNKNOWN / not checked
- Exact DOM text shape of `.fc` `CDATA[...]` blocks between reader and writer (quad values formatted `{:d}`; whether bracket markers stay in text not fully traced; reader/writer pair `0x1407657c0`/`0x140765d40` proven).
- Whether every shipped `.cfg` parses in pugixml at runtime (not run; source bytes path proven).
- Downstream game readers after VFS serialized bytes; `0x140407560` list consumer; `.lnk`/`export.bin` branches; `0x140408b10` return value semantics; no 117 mod example (outside page is 1800-only).
- No live game/mod run; proof is exe code + shipped files. Scratch `job157` deleted.

## Job 165 (Anno 117, 2026-12-29, installed `Anno117.exe` raw `short`/`code`/`bytes`/`about`/`text`/`twin`; own work, parent raw-verified `0x1425583fd`, `0x142558443`, `0x1425584da`, `0x142558479`, `0x1403debc0`, `0x1403deb2e`, `0x1403debb6`, `0x1403dec1b`, `0x1403dcf12`, `0x1403dcf3e`, `0x1403dcf80`, `0x142421540`, `0x1403deaa0`, `0x1404655b0` call sites and `1800 text "shared/"`=0): a mod's file under `data/` against the game's own copy under `shared/` — which is loaded, the VFS source order, and what a folder type decides — PROVEN unless marked

> **Read again by `checks`, 2026-12-29, in today's `Anno117.exe`: right in what decides it.**
> - confirmed 2026-12-29: a path that begins with `data/` is asked for under `shared/` first, and read there if it exists (`0x142558404`..`0x1425584da`, the change of the name in `0x142421540`); a path is asked in the
>   files of the mods before the game's own (`0x1403deaf6`, `0x1403deb2e`, `0x1403deb7b`).
> - NOT read again: where the switch 0x20 is set, that the later mod wins, the patches `.cfg.xml`, the order of the archives.

**Short answer.** `data/` against `shared/` is decided **before the VFS**, inside `rd3d::CConfigManager::LoadConfigData 0x142557d40` (`0x142557d40`, 2230 B, debug string `0x145599fc0` at `0x1425587de`): the path is normalised, `.prp` is rewritten to `.cfg`, and if the switch is on (`byte [q[0x14746f0c8]+0x81] & 0x20`, set in the engine constructor; a second older switch is bit 49 (`0x2000000000000`) of `[0x14746f0c8]+0x220`, off by default) the loader computes `shared/...` from `data/...` (`0x142421540`), asks the VFS whether that candidate exists (`0x142558443` → `0x1403acaa0` → `0x1403deaa0`), and then reads the `shared/...` path instead of the `data/...` path. The VFS for one exact path asks, in this hard-coded order: (1) an optional hidden-path filter `0x1403e22d0` (gated by `[client+0x18a]`, forced 0 at startup `0x140463b59`), (2) the **mod file map** at `client+0x218` (`CModArchive`)+`0x68` via `0x1404096a0` (`0x1403deaa0` call at `0x1403deb2e`; open side `0x140409360` at `0x1403dcf12`), (3) the **game archive index** via `0x1403e0110` (`0x1403deaa0` call at `0x1403debb6`; entry counts only if byte `+0x15` bit 3 is clear — tombstone flag `0x08` inverted at `0x1403debc0` `0f b6 78 15 40 c0 ef 03 40 f6 d7 40 80 e7 01`; open/size side `0x1403dd800` at `0x1403dcf3e`), (4) a **loose file on local disk** via `0x1403dec60` (`0x1403deaa0` call at `0x1403dec1b`; `0x1403dcf80` → `0x1403dd270` thunk → `0x1480ebd20`) only when `b[client+0x148]==0`.

**Result for the asks:**
- **Mod `<mod>/data/.../foo.cfg` against the game's `shared/.../foo.cfg`:** the loader asks `shared/.../foo.cfg`; the mod map has key `data/.../foo.cfg` (different key), misses; the archive index has the game's `shared/.../foo.cfg`, hits; **the game's `shared/` copy is loaded, the mod's `data/` file is ignored.**
- **Mod `<mod>/shared/.../foo.cfg`:** the loader asks `shared/.../foo.cfg`; the mod map is checked first and has that key; **the mod's `shared/` copy wins over the game's `shared/` copy.**
- **Mod `<mod>/data/.../foo.cfg` when no `shared/.../foo.cfg` exists in mod or game:** the `shared/` candidate fails the VFS existence test; the loader reads the original `data/.../foo.cfg`; the mod map is checked first; **the mod's `data/` file wins over the game's `data/` copy.**
- **Two mods, same path:** later mod in the resolved load order (`s_3e8`, normal phase then late phase, Job 154(c)) replaces the file-map entry while mounting (`0x140402660` reuses the existing tree node for the key and overwrites fields at `0x1404030f0..0x14040313b`, insert path `0x1404030e2` call `0x1403d8dd0`); **last mounted mod wins**, independent of its folder type.
- **Practical consequence for config patches (re-checked today from `0x140407750`):** `*.cfg.xml` maps to target `*.cfg` at the same path minus `.xml` and is loaded through VFS directly (`0x1403deaa0` at `0x14040820a`, `0x1403dcc60` at `0x140408275`) without the `LoadConfigData` swap. So a patch named `<mod>/data/.../foo.cfg.xml` produces file-map key `data/.../foo.cfg`, which the runtime skips if the game ships `shared/.../foo.cfg`; naming it `<mod>/shared/.../foo.cfg.xml` patches the shared target and stores patched bytes under key `shared/.../foo.cfg`, which the runtime picks through the mod map.

### 1. Order of the sources for one config path (PROVEN)

**Step 0 — path normalisation inside `LoadConfigData 0x142557d40`:**
- Copy the wide path; if length > 1 and the 2nd wide char is not `':'` (`0x142557dd7`), lower-case A–Z (`0x142557e00..0x142557e1d`, `0x142557e12 w[v2] = ...`); `\`→`/` via `0x1403af590(&s_1b8, 92, 47)` (`0x142557e2f`).
- If the path starts with `"//"` leave its leading slashes; otherwise cut all leading `'/'` characters (`0x142557ee7..0x142557f95`).
- If length ≥ 4 and the last 4 wide chars are `".prp"` (`0x142557fe8`), replace the last 3 chars (`prp`) with `"cfg"` (`0x14559a518`) at `0x142558012` → call `0x147fb2590`; `foo.prp` becomes `foo.cfg`. This happens **before** the `data/`→`shared/` swap.

**Step 1 — `data/`→`shared/` candidate (`0x142557d40`):**
- Converter `0x142421540(dst, src)` (362 B): copies `src`; if it starts with `"shared/"` (`0x145584e80`, length ≥ 7, loop `0x142421568..0x1424215a2`) returns the copy unchanged (`0x1424215a7` call `0x1403aa0f0`); if length < 5 or it does not start with `"data/"` (`0x145584e90`, loop `0x1424215de..0x1424215fb`) returns the copy unchanged; otherwise finds `"data/"` and replaces those 5 chars with `"shared/"` (length 7). Only paths starting with `data/` are converted; no `data/base` ↔ `data/config` aliases exist here.
- **Early route, bit 49 of `[0x14746f0c8]+0x220`** (`0x14255801c..0x142558034`): `if (q[q[0x14746f0c8] + 0x220] & 0x2000000000000) == 0 goto 0x142558221`. If set: candidate = `0x142421540(&s_180, &s_1b8)` at `0x142558044`; existence test on candidate truncated at `'|'` (124) via `0x144f21420` (`0x142558082`) then `0x1403deaa0` (`0x1425580bf`); if it exists the candidate replaces the path (`0x1425580e9..0x1425581ac`). This bit starts 0 (constructor).
- **Normal route, bit 0x20 of `[0x14746f0c8]+0x81`** (`0x1425583f6..0x14255852f`): `0x1425583fd f6 80 81 00 00 00 20` + `0x142558404` (`je`); if clear skip to `0x142558457`. If set:
  - candidate = `0x142421540(&s_160, &s_1b8)` (`0x14255840f`);
  - `0x1403acaa0(&candidate, 0)` at `0x142558443` (truncates at `'|'` and calls `0x1403deaa0` at `0x1403acb39`);
  - when the candidate exists (`r8 != 0`) the config object's byte `+0x14` bit 8 (`0x08`) is set: `0x142558479 f0 41 80 49 14 08` (`lock or byte [r9+14h],8`);
  - `0x142558493`: if config object `+0x14 & 8` is set → if bit 0x20 still set (`0x1425584a7`), build the candidate again (`0x1425584b7` call `0x142421540`) and read it via `0x142558600(arg1, &s_160, 0, 0, home_18, v40)` at `0x1425584da`; if bit 0x20 is clear, copy the original path (`0x1425584b0` call `0x1403aa0f0`) and read that instead.
  - if the config object's bit 8 is not set (candidate missing): `0x1425584eb..0x14255852a` checks whether the original path starts with `"shared/"` (length ≥ 7); if yes it sets bit 8 (`0x14255852a f0 80 48 14 08`) and reads the path unchanged; the actual read is `0x142558600(arg1, &s_1b8, 0, 0, home_18, home_10)` at `0x142558554`. So candidate missing → original `data/...` path is loaded.
- `0x142558600` (debug string names it `rd3d::CConfigManager::LoadConfigData` `0x145599fc0`) reads the path given as argument 2: async queue `0x1426625e0` at `0x14255882e`, or synchronous VFS read `0x1403ab250` at `0x1425589df` (VFS open `0x1403dcc60`), so the chosen path reaches the VFS as-is.
- Shipped default: `EnableGeneratedConfigs` parsed by `0x143212c80` (`0x143213311` string `0x14571b090` `"EnableGeneratedConfigs"`) and set true in shipped `engine.ini` (`docs/anno117/engine/05-CONFIG.md` lines 719–760; not recounted here). Engine constructor `0x1422ac0c0` writes word `0x6011` at `+0x80` (`0x1422ac143`, bytes `66 c7 81 80 00 00 00 11 60`), i.e. `+0x81 = 0x60` → bit 0x20 set. Copy of the setting into `+0x81` bit 0x20 is **INFERRED** (old note; mapped code at `0x1483216f5` is VM-obfuscated today).

**Step 2 — VFS existence `0x1403deaa0` and open `0x1403dcc60` per exact path X:**
1. **Hidden-path filter:** `0x1403deaa0` first calls `0x1403e22d0(q[0x1472e6558], &X)` at `0x1403deadf`; non-zero → missing. Open `0x1403dcc60` calls the same filter at `0x1403dcef6`. `0x1403e22d0` gated by `b[client+0x18a]`; hashes path (FNV-1a 64 over UTF-16) in two hash maps (`+0x198/+0x1a8/+0x1c0`, `+0x1d8/+0x1e8/+0x200`) and has a `"data/dlc"` prefix branch. Startup `0x140463850` writes `client+0x18a = 0` (`0x140463b59 c6 86 8a 01 00 00 00`) and skips loading the DLC-hide list `0x1403e11f0` (`0x140463b7f`); so in normal startup hidden filter is off.
2. **Mod file map:** if `b[client+0x218] != 0`, `0x1403deaa0` calls `0x1404096a0(t1+0x218, &X)` at `0x1403deb2e` (`e8 6d ab 02 00`); finds a tree node in `CModArchive+0x68` (key compared after `\`→`/` via `0x140413420`); hit → exists (`0x1403deb7b` `if u8(r2) != 0 goto 0x1403debfa`). Open `0x1403dcc60` calls `0x140409360(client+0x218, file)` at `0x1403dcf12`: serves raw bytes at `entry+0x70` (`0x140409525`), else reads the source mod file through `0x14044d490(entry+0x40, ...)` at `0x140409575`, else handler slot `entry+0x68` (`0x1404095b9`). Mod map is always before the archive lookup; no folder type is read here.
3. **Game archive index:** unless flag bit 24 of arg3 is set (`0x1403deb81`), `0x1403deaa0` calls `0x1403e0110(t1, &X, ...)` at `0x1403debb6` (`e8 55 15 00 00`). `0x1403e0110` normalises the path (`0x1403e2f10`: `\`→`/`, lower-case A–Z, leading separators stripped), hashes with FNV-1a 64 over UTF-16 (offset basis `0xcbf29ce484222325`, prime `0x100000001b3`), looks up hash table at `client+0x80`/mask `+0x98`, falls back to tree at `client+0xa8` via `0x1403fcb30`; result entry pointer. `0x1403debd2`: `t2 = (~(b[r3+0x15] >> 3)) & 1` → entry exists only if byte `+0x15` bit 3 (deleted/tombstone `0x08`) is clear. If no live entry, `0x1403debe4..0x1403debfa` sets result 0. Open/size side `0x1403dcc60` calls `0x1403dd800` at `0x1403dcf3e`.
4. **Loose local file:** if `b[t1+0x148] != 0` skip (returns result so far); else if result still 0, `0x1403dec1b` calls `0x1403dec60(v11, &s_38, arg3, v13)`. `0x1403dec60` checks flag bits 25/27, optional `q[0x1472e65b0]` check `0x140413a80`, builds wide path `0x147fe1710`, opens/stats via `0x144f50d2c` → `0x144f501b4`; exists iff return 0. Open side uses `0x1403dd270` thunk → `0x1480ebd20` at `0x1403dcf80`.

**Archive order itself:** `CGameClient::InitRDAFileSystem 0x140463850` loads `maindata/file_h.db` (`0x1404638d1` string `0x145442de8`; VFS existence `0x140463942`; parse `0x1403f9e20` at `0x140463965`), then `maindata/benchmark.rda` if present (`0x140463ed5`/`0x140463f24`). Per-path lookup `0x1403e0110` returns the one winning entry already resolved in `file_h.db`; no per-archive search loop at lookup.

### 2. Where the order is set

- VFS source order is hard-coded in the two VFS functions themselves: `0x1403deaa0` (filter → mod map at `0x1403deb2e` → archive at `0x1403debb6` → loose at `0x1403dec1b`) and `0x1403dcc60` (filter → mod open at `0x1403dcf12` → archive open at `0x1403dcf3e` → loose open at `0x1403dcf80`). Nothing in mod folder list or folder types changes this order.
- The `shared/`-before-`data/` order is set only in `CConfigManager::LoadConfigData 0x142557d40`: early bit-49 route `0x14255801c..0x1425580bf`, normal bit-0x20 route `0x1425583f6..0x142558554`. Other callers of converter `0x142421540` are not this loader: `0x1422f7cf0` (Simplygon mesh bake `0x1425ebba0` at `0x1425ebd35`) and studio `shared/` baker `0x1425ec520` / `0x1425ed720`.
- Mod-vs-mod overwrite order is set by `LoadMods 0x140403920` mounting mods in resolved order `s_3e8` (Job 154(c)): per mod it calls `0x140402660` at `0x14040493c`; `0x140402660` inserts/overwrites each file-map key in `archive+0x68` (`0x140403011` lookup existing node, `0x1404030e2` call `0x1403d8dd0` if new; existing node fields overwritten at `0x1404030f1..0x14040313b`).

### 3. Folder registration, structure and what the type number decides (PROVEN)

**Registration.** `0x140402590` is a jump thunk (`e9 1b 30 df 07` → `0x1481f55b0`). `0x1481f55b0(archive, path, type)` copies path into a `0x28`-byte entry (wide string at +0, type dword at `+0x20`: `0x1481f55f4` bytes `89 78 20`), appends to vector at `archive+0x28`/end `+0x30`/cap `+0x38` (`archive = q[0x1472e6558]+0x218`). Registrations in startup `0x1404655b0` (calls `0x140465759`, `0x1404657d4`, `0x140465827`, `0x140465861`; in order):
1. `"mods/.ubi"` — type **2**;
2. `"mods"` — type **1** (relative to game folder);
3. `<Documents>/Anno 117 - Pax Romana/mods` (or `mods<v>`) — type **1**;
4. `"data/dev/mods"` — type **3**.
Two further calls to `0x1481f55b0` with type 1 exist in `0x1443f7860` (`0x1443f78f2`, `0x1443f79df`; exception string `CModProfileHandler`); not decoded here because not startup mod folders.

**Consumers.** The vector is scanned by `0x140405270` (called from `LoadMods 0x140403920` at `0x140403b01` with `arg2 = archive+0x28`, `0x140403af8 49 8d 56 28`). Entry type read in only three places, passed into the mod record:
- scan `0x140405270`: `i[entry+0x20] == 3` special existence/directory check at `0x1404052f2` (`41 83 7e 20 03 0f 85 90 00 00 00`); `i[entry+0x20] == 1 || == 4` sets "enabled by default" for the log suffix at `0x1404053a2` (`41 8b 46 20 83 f8 01 74 16 83 f8 04 74 11`); type passed to `0x14044bc30(record, dir, type, ...)` at `0x140405d80` (`e8 ab 5e 04 00`), stored at record `+0x88` (`0x14044be82` `44 89 ab 88 00 00`; nested mod records copy parent's type at `0x14044c50c`);
- enabled test `0x14044cb50` (called per mod from `0x140406410` at `0x1404065aa`): reads `i[record+0x88]` at `0x14044cbf3` (`8b 86 88 00 00 00 83 f8 01 74 05 83 f8 04 75 2d 41 80 7f 58 00 74 26 ...`).

**What each type decides:**

| Type | Used by in 117 | `Path:` log / scan | New mod enabled by default? (`EnableNewMods` on, no profile line) |
|---|---|---|---|
| **1** | `mods` (game folder), Documents `mods` path; also two non-startup calls in `0x1443f7860` | logged; suffix ` (enabled by default)` | **YES** (`0x1404053a2` and `0x14044cbf3` accept 1 or 4) |
| **2** | `mods/.ubi` | logged; no suffix | **NO** (normal profile rule: absent from profile = disabled; present only if profile line enabled) |
| **3** | `data/dev/mods` | hidden entirely (no `Path:` log, no scan) if folder does not exist or is not a directory (`0x1404052f2` branch, `0x148113bd0` status; status 3 = directory); otherwise logged without suffix | **NO** (same normal profile rule as type 2) |
| **4** | no caller in 117 | treated exactly like type 1 (`0x1404053a2`, `0x14044cbf3`) | **YES** like type 1 |

**Formulas.**
- `enabled(mod)`: let `t = i[record+0x88]`, `N = b[profile+0x58]` (`EnableNewMods`, name from Job 154), `E = profile entry for ModID`. If `t ∈ {1,4}` and `N != 0`: `E` absent → `enabled = true`; `E` present → `enabled = (b[E+0x40] != 0)`. Otherwise (`t ∈ {2,3}`, or `N == 0`): `enabled = (E exists and b[E+0x40] != 0)`. Derived from `0x14044cb50` branches `0x14044cbf3..0x14044cc3b`.
- `scan(type 3 dir)`: skipped silently iff `status(dir) != directory`; types 1/2 log the path regardless and `0x140405940` skips missing dirs in the enumeration loop.
- **Priority among folders/mods is not a function of type.** Types never enter `0x1403deaa0`, `0x1403dcc60`, `0x1404096a0`, `0x140409360` or `0x140402660`; folder order only sets scan/log order.

**Path keys for mod files.** Mod folder root maps to game root: `0x14044e260` enumerates files under the mod folder and keys inserted into `archive+0x68` are mod-relative paths (`<mod>/data/.../foo.cfg` → key `data/.../foo.cfg`; `<mod>/shared/.../foo.cfg` → key `shared/.../foo.cfg`). Keys compared after `\`→`/` (`0x140413420`, called at `0x1404096d5` and `0x1404093d0`).

### 4. Anno 1800

Anno 1800 is **not the twin** for this rule: `anno_research 1800 text "shared/"` finds **0** strings (the 32 `shared` text hits are generic strings and `data/graphics/shared_textures/...`, no `shared/` directory literal); `1800 text "mods/.ubi"` and `"data/dev/mods"` are also **0 found**; `117 twin 0x142557d40` finds no clear twin (`0x141e91ed0`, 0.9 points, common only `".prp"`), and `117 twin 0x142421540` none clearly ahead. Anno 1800 does read `EnableGeneratedConfigs` (`0x1450ff6a0`, used at `0x140a6f8f6` in `0x140a6f7a0`), but no shared/-swap code is present. Not checked further.

### 5. Viewer (`rust/files/src/game.rs`)

`loaded_cfg` (lines 411–417) and `shipped` (392–395) implement `data/...cfg` → `shared/...cfg` when the game has `shared/`; that matches the game's shipped-file behaviour (`EnableGeneratedConfigs` on). It is **not used yet for mods** (no mod file layer in `rust/files/src/game.rs`): when a mod overlay is added, `loaded_cfg` must make the `shared/` existence test and the final read through the **same VFS order** (mod file map for the `shared/...` key first, then game archive index, then loose file), and only fall back to `data/...` if that candidate is absent; otherwise a mod's `data/...cfg` would wrongly appear to win over the game's `shared/...cfg`. No viewer change was made here.

### 6. Address / byte table

| Address / bytes (verified with `bytes` / `code` / `short`) | (a) What the code does | (b) Our program's use | (c) Finds it again after an update |
|---|---|---|---|
| `0x1481f55b0`; `0x1481f55f4 89 78 20`; thunk `0x140402590 e9 1b 30 df 07` | Registers a mod search folder: copies wide path into a 0x28-byte vector entry at `archive+0x28`, stores type at entry+0x20; `archive` = `q[0x1472e6558]+0x218`. | not used yet (for `loaded_cfg` in `rust/files/src/game.rs`) | call sites `0x140465759/7d4/827/861` in `0x1404655b0`; bytes `89 78 20`; vector offsets +0x28/+0x30/+0x38 |
| `0x1404655b0` calls `0x140465759`, `0x1404657d4`, `0x140465827`, `0x140465861`; strings `0x145442f18`/`f58`/`f38` | Registers in order `mods/.ubi` type 2, `mods` type 1, Documents mods type 1, `data/dev/mods` type 3; then `0x140403800` runs profile selection/LoadMods. | not used yet | four call sites + strings; `short 0x1404655b0` |
| `0x140405270` (`0x140403b01` call); `0x1404052f2 41 83 7e 20 03 0f 85 90 00 00 00`; `0x1404053a2 41 8b 46 20 83 f8 01 74 16 83 f8 04 74 11`; `0x140405d80 e8 ab 5e 04 00`; `0x140403af8 49 8d 56 28` | Scans registered folders in vector order; type 3 skipped silently if not directory; types 1/4 log `(enabled by default)`; passes type into record constructor. | not used yet | strings `Search mods...` `0x14543fdb0`, `Path: "{}{}"{}` `0x14543fe48`; bytes above; `0x140403920` call `0x140403b01` |
| `0x14044bc30` (`0x14044be82 44 89 ab 88 00 00`); `0x14044cb50` (`0x14044cbf3 8b 86 88 00 00 00 83 f8 01 74 05 83 f8 04 75 2d 41 80 7f 58 00 74 26`) | Stores folder type in mod record +0x88; decides default-enabled: type 1/4 + `EnableNewMods` (byte +0x58) and absent profile entry → enabled; else profile entry `+0x40` must be enabled. | not used yet | bytes above; called from `0x140405d80`, `0x1404065aa`; no priority use |
| `0x142557d40` (`LoadConfigData`; debug string `0x145599fc0` at `0x1425587de`); `0x142557e12 66 41 89 08`; `0x142557e1d 75 e1`; `0x142558012 e8 49 a6 e3 fd` | Normalises path (lower-case unless 2nd char `:`, `\`→`/`, strips leading `/` unless `//`), replaces `.prp` suffix with `.cfg` (string `0x145569fc8`, replacement `"cfg"` `0x14559a518` bytes `63 00 66 00 67 00`), then picks shared/ vs data/ path and reads it. | not used yet for mods; `game.rs` `loaded_cfg` mimics only the result for shipped files | string `"void __cdecl rd3d::CConfigManager::LoadConfigData..."` `0x145599fc0` used `0x1425587de`; calls `0x142421540`, `0x1403acaa0`, `0x142558600` |
| `0x14255801c..0x142558034`; `0x142558044 e8 f7 94 ec ff`; `0x1425580bf` | Early route: if bit 49 (`0x2000000000000`) of `[0x14746f0c8]+0x220` is set, convert `data/`→`shared/`, test VFS existence (truncated at `|`), replace the path if it exists. Bit is 0 by default. | not used yet (shipped game does not take this branch) | bytes above; `short 0x142557d40`; string `"shared/"` `0x145584e80` |
| `0x1425583f6..0x142558404` (`f6 80 81 00 00 00 20`, `74 51`); `0x14255840f e8 2c 91 ec ff`; `0x142558443 e8 58 46 e5 fd`; `0x142558479 f0 41 80 49 14 08`; `0x1425584a7`; `0x1425584b7 e8 84 90 ec ff`; `0x1425584da e8 21 01 00 00`; `0x1425584eb..0x14255852a`; `0x142558554 e8 a7 00 00 00` | Normal route: if `[0x14746f0c8]+0x81` bit 0x20 is set, convert `data/`→`shared/`, set config object `+0x14` bit 8 when the candidate exists, read the `shared/` path with `0x142558600`; otherwise read the original `data/` path. Also marks direct `shared/` paths bit 8. | not used yet for mods; explains why `game.rs::loaded_cfg` must test VFS for `shared/` before choosing `data/` | bytes above; `short 0x142557d40`; `0x142558600` call sites `0x1425584da`, `0x142558554` |
| `0x142421540` (`0x1424215f2` prefix compare; strings `0x145584e80` `"shared/"`, `0x145584e90` `"data/"`) | Converts a path that starts with `"data/"` to the same path with `"shared/"` (len 5→7); returns `"shared/"` paths and non-`data/` paths unchanged. | not used yet | strings; calls at `0x142558044`, `0x14255840f`, `0x1425584b7`; other callers `0x1422f7cf0`/`0x1425ec520` are studio tools |
| `0x1403acaa0` (`0x1403acb39` call `0x1403deaa0`) | Existence helper for a path that may contain `|` (nested pack): truncates at `'|'` (124) and calls VFS exists `0x1403deaa0`. | not used yet | call at `0x142558443` in `0x142557d40`; `0x1403acb39` |
| `0x142558600` (`0x14255882e e8 ad 9d 10 00`; `0x1425589df e8 6c 28 e5 fd`; strings `0x14559a570`, `0x145599fc0`) | Reads the chosen config path (argument 2): async read through `0x1426625e0`, or synchronous through `0x1403ab250` (VFS open `0x1403dcc60`). | not used yet | two call sites in `0x142557d40`; string `rd3d::CConfigManager::LoadConfigData` |
| `0x1422ac0c0` constructor, `0x1422ac143` bytes `66 c7 81 80 00 00 00 11 60`; `0x143212c80` (`0x143213311` string `0x14571b090`; `0x14321331b e8 40 b5 04 ff`) | Constructor initialises `[0x14746f0c8]+0x80` word `0x6011` (`+0x81 = 0x60`, bit 0x20 set); `engine.ini` parser reads `"EnableGeneratedConfigs"` into settings field `+0x36` via `0x14225e860`. | not used yet | word bytes at `0x1422ac143`; string `0x14571b090`; old note mapped store at `0x1483216f5` (VM bytes today) |
| `0x1403deaa0` (`0x1403deadf` call `0x1403e22d0`; `0x1403deb2e e8 6d ab 02 00` call `0x1404096a0`; `0x1403debb6 e8 55 15 00 00` call `0x1403e0110`; `0x1403debc0 0f b6 78 15 40 c0 ef 03 40 f6 d7 40 80 e7 01`; `0x1403debfa`; `0x1403dec1b e8 40 00 00 00` call `0x1403dec60`) | VFS exists: hidden filter → mod map → archive index (deleted bit 3 of entry+0x15 inverted) → loose file (if client+0x148==0). | not used yet | bytes above; call sites `0x1425580bf`, `0x1403acb39`, `0x140407ce7`, `0x14040820a`, `0x140463942`; `short/code 0x1403deaa0` |
| `0x1403dec60` (`0x1403dec71 0f 82 d6 00 00 00`; `0x1403deca9 e8 d2 4d 03 00`; `0x1403ded1a e8 0d 20 b7 04`; `0x1403ded1c 85 c0 0f 94 c3`); `0x144f501b4` | Loose-file existence on disk: optional `q[0x1472e65b0]` map check `0x140413a80`, builds wide path `0x147fe1710`, open/stat via `0x144f50d2c`→`0x144f501b4`, exists iff return 0. | not used yet | bytes above; `short 0x1403dec60`, `0x144f501b4` call sites; `0x1403deaa0` call `0x1403dec1b` |
| `0x1403dcc60` (`0x1403dcef6 e8 d5 53 00 00`; `0x1403dcf12 e8 49 c4 02 00`; `0x1403dcf3e e8 bd 08 00 00`; `0x1403dcf80 e8 eb 02 00 00`) | VFS open: hidden filter → mod open `0x140409360` → archive size/open `0x1403dd800` → loose open `0x1403dd270`→`0x1480ebd20`. | not used yet | bytes above; `short/code 0x1403dcc60` |
| `0x1404096a0` (`0x1404096af 75 08`; `0x1404096d5 e8 46 9d 00 00`; `0x1404096f9` tree at `q[arg1+0x68]`); `0x140409360` (`0x14040938a 75 07`; `0x1404093d0 e8 4b a0 00 00`; `0x140409525 e8 7e 34 b1 04`; `0x140409575 e8 16 3f 04 00`; `0x1404095b9 41 ff d1`) | Mod file map lookup by `\`→`/`-normalised path in `CModArchive+0x68`; open serves `entry+0x70` raw bytes, else source mod read `0x14044d490` from `entry+0x40`, else handler slot `entry+0x68`. | not used yet | bytes above; `block CModArchive+0x68` from Job 159/165; `0x1403deb2e`, `0x1403dcf12` |
| `0x1403e0110` (`0x1403e0172` call `0x1403e2f10`; FNV loop `0x1403e019f..0x1403e01c4`; maps `client+0x80/+0x98/+0x70`; fallback `0x1403e022b` call `0x1403fcb30` at `client+0xa8`) | Game archive index lookup: normalise path, FNV-1a 64 hash of UTF-16, hash table lookup, tree fallback, returns entry pointer. | not used yet | bytes `48` start at `0x1403e0110`; call `0x1403debb6`; strings/fields |
| `0x140463850` (`0x1404638d1` string `0x145442de8` `maindata/file_h.db`; `0x140463942` call `0x1403deaa0`; `0x140463965` call `0x1403f9e20`; `0x140463b59 c6 86 8a 01 00 00 00`; `0x140463ed5` call `0x1403deaa0`; `0x140463f24` call `0x1403dc060`) | `InitRDAFileSystem`: loads `maindata/file_h.db` through VFS, parses its ArchiveMap, forces `client+0x18a=0` (DLC-hide filter off), conditionally loads `maindata/benchmark.rda`. | not used yet for mods; viewer reads archives directly | strings `maindata/file_h.db` `0x145442de8`, `maindata/benchmark.rda` `0x145442e90`; bytes above |
| `0x1403e2f10`, `0x1403e2c40` (`144f21420` find `|` 124), `0x1403e22d0` (gated `b[client+0x18a]`, two FNV maps, `data/dlc` prefix) | Archive-key path normalisation; `|` nested-path test; optional hidden/DLC path filter used by VFS exists/open. | not used yet | `144f21420` with 124; `0x1403deadf`, `0x1403dcef6`; `0x140463b59` |
| `0x140402660` (`0x140403011 0x1404112c0`; `0x1404030e2 e8 e9 5c fd ff` call `0x1403d8dd0`; `0x1404030f1..0x14040313b`; `0x140402be5` call `0x14044e260`; `0x140402dc6` call `0x140408480`) | Mounts one mod: scans mod files (`0x14044e260`), non-XML files insert/reuse key in `archive+0x68` (later mod overwrites earlier), XML files go to ModOps patch `0x140408480`; folder type is not read. | not used yet | bytes above; `short 0x140402660`; call `0x14040493c` from LoadMods |
| `0x140407750` (`0x14040820a` call `0x1403deaa0`; `0x140408275` call `0x1403dcc60`; suffix strings `0x14543ff40` `.cfg.xml`, `0x14543ff58` `export.bin.xml`, `0x14543ff78` `.fc.xml`) | Mod XML path mapping: `.cfg.xml`→`.cfg`, `.fc.xml`→`.fc`, `export.bin.xml`→`export.bin`; loads target through VFS directly (no `LoadConfigData` shared swap). | not used yet | strings and call sites; `short 0x140407750` |
| `0x1425ec520`, `0x1422f7cf0` | Studio `shared/` baker / Simplygon mesh bake path helpers; use the same path converters/tools, not runtime loaders. | not used yet | notes in `0x1425ec520`; call `0x1425ebd35` |
| `0x1403d8dd0` (`q[arg1+8]++`, tree insert at `q[arg1]`) | Inserts an entry into the map used for `archive+0x68` (and other maps); used only for a new key in `0x140402660`. | not used yet | call `0x1404030e2`; `short 0x1403d8dd0` |

### 7. Old-doc corrections

- `docs/anno117/engine/runtime/ANNO117-07-EXECUTABLE.md:1055` — "The type numbers are stored with each path at entry `+0x20` (`0x1481f55f4`); their priority semantics are UNKNOWN." **CONFIRMED + CORRECTED 2026-12-29 (Job 165):** entry `+0x20` and store address confirmed (`89 78 20`); the type is **not** a priority: it is the folder class used only for default-enabled (types 1/4 yes, 2/3 no) and type-3 existence/directory log suppression (§3).
- `docs/anno117/engine/runtime/ANNO117-07-EXECUTABLE.md:1110` — "Mod vs game: ... lookup checks mod map first, as in 1800's loader; exact lookup order `0x1403d8dd0` map before base archive is INFERRED from the 1800 twin, not re-read in 117 here." **CONFIRMED 2026-12-29 (Job 165):** proven in 117 without 1800: `0x1403deaa0` calls mod map `0x1404096a0` at `0x1403deb2e` before archive lookup `0x1403e0110` at `0x1403debb6`, then loose file `0x1403dec60` at `0x1403dec1b`; `0x1403dcc60` likewise calls `0x140409360` at `0x1403dcf12` before `0x1403dd800` at `0x1403dcf3e` before loose open at `0x1403dcf80`. (The 1800 twin claim is not supported for the `shared/` rule: see §4.)
- `docs/anno117/engine/resources/ANNO117-05-CONFIG.md:1053-1056` — "LoadConfigData `0x142557d40` ... normalizes the wide path (same rule as other aliases: lowercase A-Z unless 2nd char `:`, `\`→`/`, strip leading `//`/duplicate separators), handles generated `shared/` companion copies (the shared-config switch seen at `0x1425572ad..0x14255738a` ...)" **PARTLY WRONG, 2026-12-29 (Job 165):** addresses are the older analysed exe (installed shift +0x1150: `0x1425572ad..0x14255738a` = installed `0x1425583fd..0x1425584da`; `0x142556bf0` = `0x142557d40`); normalisation strips **all leading `/` except a path starting `"//"`** and also rewrites suffix `.prp`→`.cfg` before the shared swap. Line `:1110` "Full shared/companion resolution ... only entry/exit and switch references checked" is now **DONE** in §1 above.
- `docs/anno117/engine/data-loading-speed.md:29` — "CConfigManager function 0x142556bf0: ... 0x142556ef4 call 0x1424203f0" **ADDRESSES ARE OLDER EXE:** installed equivalents: function `0x142557d40`; bit-49 test `0x14255801c..0x142558034`; converter call `0x142558044`; converter `0x142421540` (not `0x1424203f0`). Concept (early bit-49 swap; `0x1403deaa0` existence check before swap) **CONFIRMED** today (early swap existence check at `0x1425580bf`; normal swap check at `0x142558443`). Line `:67` constructor setting word `0x6011` at old `0x1422ab013` = installed `0x1422ac143` **CONFIRMED**; protected link old `0x1483205a5` = installed `0x1483216f5` remains **INFERRED** (VM bytes). Line `:68` normal switch old range `0x1425572ad..0x14255738a` = installed `0x1425583fd..0x1425584da` **CONFIRMED**.
- `docs/anno117/engine/resources/ANNO117-MODEL-RESOLVER.md:218` — "The `.cfg` `data/`→`shared/` swap in `0x142556bf0` applies to configs, not to model names." **ADDRESS CORRECTED (installed `0x142557d40`), CLAIM CONFIRMED:** model request path has no `shared/` swap; the only other data→shared converter caller `0x1422f7cf0` belongs to the Simplygon bake tool `0x1425ebba0`.

### 8. Checks and UNKNOWN

**Ran (all on installed `Anno117.exe`, unless stated):** `short` and `code` (from own function starts) for `0x142557d40`, `0x142421540`, `0x142558600`, `0x1403deaa0`, `0x1403dcc60`, `0x1403dec60`, `0x1404096a0`, `0x140409360`, `0x1403e0110`, `0x1403e2c40`, `0x1403e2f10`, `0x1481f55b0`, `0x140405270`, `0x14044bc30`, `0x14044bf80`, `0x14044cb50`, `0x140463850`, `0x140407750`, `0x1422ac0c0`, `0x1422baed0`; `bytes` at `0x1481f55f4`, `0x140402590`, `0x1404052f2`, `0x1404053a2`, `0x140405d80`, `0x14044be82`, `0x14044cbf3`, `0x142558012`, `0x14255801c..0x142558034`, `0x1425583f6..0x1425584b7`, `0x142421656`, `0x142421686`, `0x1403debb6`, `0x1403debc0`, `0x1403debfa`, `0x1403dec1b`, `0x1403deca9`, `0x1403ded1a`, `0x1403ded1c`, `0x1403dcf12`, `0x1403dcf3e`, `0x1403dcf80`, `0x140409525`, `0x140409575`, `0x140463942`, `0x140463b59`, `0x1422ac143`, `0x14321330c`, `0x1404030e2`; parent raw-verified `0x1425583fd`, `0x142558443`, `0x1425584da`, `0x142558479`, `0x1403debc0`, `0x1403deb2e`, `0x1403debb6`, `0x1403dec1b`, `0x1403dcf12`, `0x1403dcf3e`, `0x1403dcf80`, `0x1403deaa0` order, `0x142421540`, `0x142557d40` normal route, `1800 text "shared/"`=0. Scratch folder `job165` deleted.

**UNKNOWN / not checked:** (1) the exact instruction that copies `EnableGeneratedConfigs` (settings field +0x36) into `[0x14746f0c8]+0x81` bit 0x20 is in VM-obfuscated bytes at mapped `0x1483216f5`; constructor default `0x6011` and the read at `0x1425583fd/0x1425584a7` are proven; semantic identity with `EnableGeneratedConfigs` is INFERRED from the old note and shipped setting. (2) Exact meaning/content of the hidden-path list `0x1403e22d0` (gated off by `client+0x18a=0` in normal init) and of flag bit 24 of `0x1403deaa0`'s arg3 / bits 25,27 of `0x1403dec60`'s arg3 were not traced. (3) Per-archive order inside `maindata/file_h.db` (one winner per path already resolved) was not recounted here; taken from `docs/anno117/engine/data-loading-speed.md:23`. (4) The two type-1 calls in `0x1443f7860` (`0x1443f78f2`, `0x1443f79df`) and origin/purpose of unused type 4 were not decoded. (5) No live game/mod run was made; all conclusions are from exe code and shipped-file mechanics.


## Job 323 — Anno 117: the game's speed (2027-01-01)

### S323 clip clock input

**PROVEN, confirmed 2027-01-01 by shows (Codex Astra, Extra High).** In installed Anno 117
the call at `0x142529349` (`E8 02 F0 FF FF`) enters the clip update at `0x142528350`.
At `0x1425283b1` the update loads the active view pointer from +0x3dc8
(`48 8B 88 C8 3D 00 00`). At `0x1425283c5` it reads that view's 32-bit +0x2c,
subtracts the previous value at the selected record's +4 and stores the current value
there (`8B 71 2C 8B C6 2B 43 04 89 73 04`). The raw difference is
(current − previous) modulo 2³², before any later adjustment. These bytes locate
the reads after an update. The viewer does not use this record in
`rust/app/src/shown.rs`. This check does not identify the ordinary-pause writer,
prove seek behavior or justify replacing cinematic time with a game clock.

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagent piece read 2027-01-01 (`deepseek's subagent, not read again by deepseek`); parent merged. Cross-links: Job 232 (`docs/shared/fixes/animation-and-feedback.md`), 1800 half in `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md ## Job 323`.

### (a) Speed steps and factors; the one step formula

- **Data (117's own):** asset 140416 `GameSpeedFeature`: `NormalGameSpeedFactor 1` → `f[feature+0x7C]`, `FastGameSpeedFactor 2` → `+0x80`, `FastestGameSpeedFactor 5` → `+0x84`; reader `0x1429406e0` bytes confirmed 2027-01-01: `0x142940935 lea r8,[r12+0x7c]`, `0x142940959 lea r8,[r12+0x80]`, `0x142940980 lea r8,[r12+0x84]`. Enum `rdgs.GameSpeed` (`0x1456e08b8`): `0 PausePlayable, 1 Slowdown (Deleted), 2 Normal, 3 Fast, 4 Fastest, 5 PauseFull`. Shipped `datasets.xml` DataSet `GameSpeed` Id 2387: `Paused 0, HalfSpeed 1, Normal 2, Fast 3, Fastest 4`.
- **`CPauseManager::ApplyGameSpeed 0x142e2e470` (short + bytes confirmed 2027-01-01):** called from loop `0x14046a2a7` when requested `i[pm+0x40] != applied i[pm+0x44]`; writes applied `i[arg1+0x44]` (`0x142e2e7c3 41 89 76 44`); if `b[clock+0x1F0]!=0` clears it (`0x142e2e7d0 c6 83 f0 01 00 00 00`), calls `0x1403f1d20(1,13)`, re-anchors view `q[q[0x14746f610]+0x78] = q[clock+0x68] − i[q[0x14746f610]+0x6c]` (`0x142e2e7ef..80b`); base factor = `b[clock+0x1F8]!=0 ? 0.5 : f[feature+0x7C]` (`0x142e2e833..846`), passed to `0x142fb5dd0` → `0x14e0a15d0` **(protected part, body NOT read)**; for applied state 3 or 4 calls `0x142fb5cb0` → `0x14e0a12c0` **(protected part, body NOT read)**; **state 3→2.0, 4→5.0 is INFERRED** from the data tags/fields and below-boundary cap users.
- Below-boundary proven writers: `0x142fb5e40` (`SetGameSpeedToLegacySlowMo`): `f[clock+0xB0] = max(0.1f, min(f[feature+0x7C], f[feature+0x84]))` (bytes confirmed `0x142fb5e49 edx=0x22480`, loads `[rax+0x7c]`/`[rax+0x84]`, 0.1f `0x1463238f4`, store `[rbx+0xb0]` at `0x142fb5ebd`) = 1.0 shipped, not slow; debug `0x143cbde40` writes `max(0.1,f[+0x84])` = 5.0. Second factor `f[+0xB4]` = 1.0 normally; `0x142e0f8c0` at `0x142e0fa29` sets `1.0` if `i[owner+0x78]<=1` else `float(i[owner+0x78]−1)*1.05` (online).
- **The one place the step is made — main loop `0x140469b00` (bytes confirmed 2027-01-01):**
  - Fixed-rate mode: if `i[clock+0xB8]!=0`, `q[clock+0x50] = 1000 / i[clock+0xB8]` (`0x14046a004..015`).
  - Else real ms: `now_s = QPC_s(clock+8)` or `d[+0x10]−d[+8]` if `b[clock+0x18]!=0`; `raw_ms = int(now_s*1000.0) − q[clock+0x40]`; `q[+0x48]=raw_ms`; `q[+0x40]=now_ms` (`0x14046a03e..052`).
  - **Scale:** `q[clock+0x50] = trunc_i64(float32(raw_ms) * f[clock+0xB0] * f[clock+0xB4])` (`0x14046a05f vmulss xmm0,xmm0,[r14+0xB0]`; `0x14046a068 vmulss xmm1,xmm0,[r14+0xB4]`; `0x14046a071 vcvttss2si rcx,xmm1`; `0x14046a083 mov [rax+r13],rcx`).
  - **Tick gate `0x142fb52e0`:** normal tick iff `q[clock+0x98] + 100 <= q[clock+0x68] + q[clock+0x50]` (`0x142fb5405..541d`: `mov r8,[rdi+0x68]; mov rax,[rdi+0x98]; add r8,[rdi+0x50]; add rax,64h; cmp rax,r8; je 0x142fb5423` ticks on equality; `jge 0x142fb5551` returns 0 and sets `b[+0xAC]=1`). `NextGameTick 0x142fb5580` mode 1: `q[clock+0x98]+=100` (`0x142fb59c3`), `i[+0xA8]++`. At most one tick per pass.
  - **Used step:** if `i[+0xB8]!=0` `q[+0x58]=q[+0x50]`; else `q[+0x58] = max(0, min(q[+0x50], q[+0x98] − q[+0x68] + 100))` (`0x14046a5d6..5fc`), `q[+0x68] += q[+0x58]` (`0x14046a628`); second accumulator from raw `q[+0x48]` into `q[+0x60]`/`q[+0x88]−q[+0x70]+100` (`0x14046a600..630`); pass counter `i[+0x78]++`.
  - **Sustained rate:** `min(pictures/s, 10 * f[+0xB0] * f[+0xB4])` ticks of 100 ms game time per real s; excess time discarded.

### (b) Who follows game time and who follows real time

Clock chain (confirmed 2027-01-01): window job `0x14046e1d0` calls `0x142fb4fd0` at `0x14046e2a9`; `0x142fb4fd0` returns `q[clock+0x68]` when `b[clock+0x1F0]==0` (`0x142fb5060 8b 41 68`), else real-time compensated value (see (c)); `0x14046e1d0` writes view clock `V = q[0x14746f610]+0x40` (`0x14046e2b5 add rcx,0x40`) with 0..400 ms clamp: `delta = home − i[V+0x2c] − q[V+0x38]`, if `<0` or `>400` (`0x14046e2d3 48 81 fa 90 01 00 00 cmp rdx,0x190`) re-base `V+0x38 = home − old`, delta=0; `V+0x2c = old + delta` (`0x14046e2ea 89 41 2c`). Per picture `0x142474810` writes `V+0x34 = V+0x2c − V+0x30` (`0x142474820 2b 51 30` `sub edx,[rcx+0x30]`; `0x142474868 89 51 34`; `0x142474865 44 89 41 30` = `V+0x30 = V+0x2c`), plus seconds `V+0x44/0x40/0x48/0x4c`. Render frame tick `0x1422bef30` (called by window job at `0x14046e38f`) writes REAL clock into `env = q[0x14746f0c8]`: `+0x320` now ms, `+0x324` delta ms, `+0x328` accum s, `+0x32c` delta s, `+0x330` abs s (bytes `0x1422bef7d..bf007` confirmed).

| Row | Clock picked / code | Verdict |
|---|---|---|
| Animation — model clips | clip advance `0x142528350`: `0x1425283b1 mov rcx,[rax+0x3dc8]` (V); `0x1425283c5 mov esi,[rcx+0x2c]` (`V+0x2c`, bytes `48 8b 88 c8 3d 00 00; 8b 71 2c` confirmed); advances by delta*rate | GAME `V+0x2c` |
| Animation — sequences | run clock `0x142476c10`: layer flag `0x1000` → `i[env+0x320]` real (`0x142476c60 mov r12d,[rax+0x320]`); else `V+0x2c` (`0x142476c70 mov rcx,[rax+0x3dc8]; 0x142476c77 mov r12d,[rcx+0x2c]`); `local += delta*speed` (`0x142476cfd`) | GAME default; REAL if layer flag `0x1000` |
| Particles | `0x1424c52e0`: parent `+0x44 & 0x1000` → `env+0x320` real (`0x1424c53c2`); else `V+0x2c` (`0x1424c53ca mov rax,[r11+0x3dc8]; 0x1424c53d1 mov edx,[rax+0x2c]`); 1200 ms fade | GAME default; REAL if flag `0x1000` |
| Sound pitch / playback | sequence sound events on sequence run clock (game) → Wwise; audio block info `0x144fbc410` returns 48000 Hz / 512 samples (real blocks); speed-change bank events `evt_logic_game_speed_*`→states `A_speed_regular/C_speed_faster/D_speed_fastest/B_paused` (`1412296107.xml` 4518..4537); no game-speed pitch scaling found; Wwise bodies **(protected part)** | cues GAME; playback REAL audio blocks INFERRED; pitch UNKNOWN |
| Camera | manager tick `0x143155e90`: reads raw `q[q[0x1472e6600]+0x48]` at `0x143156014 48 8b 58 48` (confirmed), clamps min 100/max 5 (`0x143155ff3 mov r15d,100; 0x143155ff9 mov r12d,5; 0x143156018 cmp rbx,r15; cmovg rbx,r15; 0x14315601f cmp rbx,r12; cmovl rbx,r12`) and passes to controller vt10 `0x143c6fc20`; controller mixes: damping `expf(−f[+0x30]*float(arg2)/1000)` real (`0x143c6fd4b`), one target term `s_d0/1000 * float(arg2) * f[q[0x1472e6600]+0xB0]` game-speed scaled (`0x143c6ffa8..ffb0`: `movss xmm1,[rdi+0x1f0]; ... vmulss xmm8,xmm0,[rax+0xb0]` with `rax=q[0x1472e6600]`) | REAL frame delta picked; motion partly GAME-scaled (mixed) |
| Day / light | render command 70 handler `0x1422dfae0` reads `now = dword[V+0x2c]` (`0x1422dfb59 45 8b 40 2c`, confirmed), subtracts `V+0x38`, interpolates token pair → `f[V+0x3c80]` day fraction; tokens `0x14348c9e0`/`0x143bfc830` from session `C+0x618` or `clock+0x98+100`; auto-advance `0x14348b880` advances one transition step per picture and posts 100 ms tokens | GAME `V+0x2c` |
| Interface (HUD) | HUD day-time text `0x140b0bda0` reads DaytimeManager hour `f[t3+0x3c]` and formats `"%02d:%02d"` — day manager advances on 100 ms game ticks; render real clock `env+0x320/+0x328/+0x32c/+0x330` copied into cbPerFrame (`0x1425657a0..`: `[r8+0x324]→[rdi+0x2ac]`, `+0x328→+0x2b0`, `+0x32c→+0x2b4`, `+0x330→+0x2b8`) | HUD clock text GAME; real clock in env/cbuffer; UI animation UNKNOWN |
| Production | component gate `0x1433c5350` skips when applied `i[pm+0x44]==0` (`0x1433c5379..5387`), calls factory tick `0x143717df0`: `f[+0x13C] -= f[+0x1C8]*100.0f` (`0x143717e83 vmovss [rsi+13Ch],xmm2`, constant 100 @`0x146324498`), no clock read | GAME 100 ms tick |
| Carts/people | handler tick `0x143e4c830`: reads `clock=q[0x1472e6600]`; `now = q[C+0x618]` if session exists and state not 5/6 (`0x143e4c8cb 8b 42 2c; 83 f8 08; 74 12; 83 f8 05; 74 12; 83 f8 06; 74 09; 48 8b 82 18 06 00 00` confirmed), else `q[clock+0x98]+100` (`0x143e4c8eb 49 8b 80 98 00 00 00; 48 83 c0 64`); `t=now−q[handler+0x50]; if t>100 frac=clamp(t/(arrival−departure),0,1); i[handler+0x40]=trunc(path_ms*frac)` | GAME/session clock |
| Cloth | `0x142533410` reads `V+0x2c` ×0.001 for wave phase (`0x14253368e`, `0x142533811`) | GAME `V+0x2c` |
| Water | step gate `0x14260e190` compares due with `V+0x2c`; phase `0x14260e607..631` `clock_wave += float(V+0x34)/1000`, and `V+0x34` is GAME delta | GAME (both) |
| Weather / wind | wind scheduler `0x143bfc830`: `C+0x618` or `clock+0x98+100` (game); cbPerFrame wind dt reads `V+0x34` (game; Job 232) and copies env real seconds into cbuffer (`0x1425657a0` confirmed) | GAME scheduler; real counters copied to cbuffer |

### (c) What pause does (Anno 117)

- Pause is applied speed **0 `PausePlayable` or 5 `PauseFull`** in `CPauseManager` (`i[pm+0x44]`), not factor 0; `ApplyGameSpeed` still writes base factor on pause (`0x142e2e833..846`), so `f[+0xB0]` stays 1.0 (protected mapping of state 3/4 aside).
- Gate `0x142fb52e0`: reads `i[pm+0x44]` (`0x142fb53d9 8b 46 44`), compares 0 (`0x142fb53de 85 c0; jz`) and 5 (`0x142fb53e7 83 f8 05; jz`) → pause path: compares `q[clock+0x1C0]` with real elapsed ms; if due → mode 2 else 0 (Job 232 bytes confirmed 2026-12-30; not re-read beyond `0x142fb53d0..3e7` today).
- `NextGameTick 0x142fb5580` mode 2 does not add to `q[+0x98]` or `i[+0xA8]`; sets `q[+0x1C0]=real_ms+100` (`0x142fb5744`), `q[+0x1C8]+=100` (`0x142fb574b`); only state 0 (`arg3!=0`) adds `min(real−q[+0x80],100)` to `q[+0x88]` and stores real at `q[+0x80]` (`0x142fb577d/5784`). Loop clamp freezes `q[+0x68]` at ≤ `q[+0x98]+100`. Simulation ticks and production/cart/day ticks stop.
- **Visual clock `V+0x2c`:** from `0x142fb4fd0` = `q[clock+0x68]` while `b[clock+0x1F0]==0`, so it freezes at ≤ +100 ms and clips/sequences/particles/cloth/day interpolation/wind stop. If `b[+0x1F0]!=0`, `0x142fb4fd0` returns `q[+0x68] − (t3<=100 ? 0 : t3−100) − q[+0x1e0] + t2` with `t2=int(elapsed real s*1000)`, `t3=t2−q[+0x1e8]` (`0x142fb5051..5068` confirmed 2027-01-01): real-time 1× compensation. `ApplyGameSpeed` clears `+0x1F0` on each speed change (`0x142e2e7d0`); writer of 1 not found below boundary → **UNKNOWN** whether ordinary 117 pause has it set.
- **Real-clock layers keep going regardless:** layer flag `0x1000` sequences and particles read `env+0x320` (real ms), not gated by game clock; camera tick still runs on raw `q[+0x48]` (real, 5..100 ms clamp) and controller `f[+0xB0]` stays 1.0 during pause, so camera keeps moving. Interface real clock `env+0x320..0x330` updates every frame; HUD day-time text freezes (game hour). Sound cue scheduling stops with frozen sequence clock; Wwise playback real/protected.

Refuter (two rows of (b) tested): 117 animation/particles/sequences = game clock, not real time — found real-time branch: sequences `0x142476c60` and particles `0x1424c53c2` switch to `env+0x320` (real ms) on layer/parent flag `0x1000`, so those flagged layers are REAL; default path `V+0x2c` from `0x142fb4fd0` returning `q[clock+0x68]` (`0x142fb5060 8b 41 68`), fed by gameplay `q[+0x58]` at `0x14046a628`; `V+0x34` is `V+0x2c − V+0x30` (`0x142474820 2b 51 30`, `0x142474868 89 51 34`); clips read `V+0x2c` (`0x1425283c5`). Second exception: pause flag `b[clock+0x1F0]` would make `0x142fb4fd0` real-time compensated, but `ApplyGameSpeed` clears it each speed change (`0x142e2e7d0`) and no below-boundary writer of 1 found. Row stands with two exceptions (flag `0x1000` layers = real; pause + `+0x1F0` unproven).

UNKNOWN / not read: protected `(protected part)` bodies NOT read (`0x14e0a15d0` base factor setter/clamp, `0x14e0a12c0` state 3/4 mapping, `0x14c599b60` GameSpeedFeature resolver, `0x14dbe2b50` speed validator, speed request helpers `0x14dbef920`/`0x14dbf0f80`/`0x14dbe4280`/`0x14dbec1c0`, `0x14e0a06c0`, `0x148132bf0`, unit/Wwise handlers as listed in Job 232 B4). Sound pitch scaling and Wwise playback under pause/speed change; writer of `b[clock+0x1F0]`, writer of `b[clock+0x1F8]`/`i[clock+0xB8]`, mapping of state 3/4 to 2.0/5.0 (protected), whether ordinary 117 pause sets `+0x1F0`; UI animation clock readers.

### Job 323 addendum — refuter corrections (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper refute read 2027-01-01 (deepseek's subagent, not read again by deepseek).

**Anno 1800:**
- **Water wave clock does NOT stop on pause — WRONG as written above.** `0x141daa5b0` (69 B) skips only when `q[[0x1462d7748]+0x388] != 0` (`48 8B 05 91 D1 52 04`, `48 83 B8 88 03 00 00 00`, `75 33`); `[CRenderEngine+0x388]` is the bound render-target / explicit pass override written by `CRenderEngine::BeginFrame 0x141c40ce0` at `0x141c40f1f` (`4C 89 A7 88 03 00 00`, r12=rdx, tested `0x141c40f26`, pass path `0x141c40fe7`; callers `0x141c5c930`, `0x141c612b0`; normal frame passes 0), not the pause flags `b[clock+0x101]/b[clock+0x100]`. Formula: `cWaveTime(+0x40) += float(A+0x3c)/1000 * 0.1` (`0x141daa5d2 8B 42 3C`, /1000 `0x14550df10`, *0.1 `0x14550d580`, store `0x141daa5ef`). During pause `A+0x3c` is real frame ms: pause key `0x1416b28a2..c8` sets `b[clock+0x101]=1` (`dl=1` via `sete`), `i[+0x104]=0`, calls `0x1407247b0` → `b[+0x100]=1`, `q[+0xf0]=q[+0xf8]=int((now_s−d[+8])*1000)`; `0x140724080` returns `game_ms + (now_real_ms − p0) − max(0, now_real_ms − p1 − 100)` (≈real 1:1 for frames ≤100 ms apart); host tick `0x1400e83b0` writes `A+0x34` delta (max 400 ms `0x1400e84aa..ba`); `CRenderInterface::Tick 0x141c44be0` sets `A+0x3c = A+0x34 − A+0x38` (`0x141c44c36/3f/42`). So during pause wave advances `float(real_frame_ms)/1000*0.1` per picture; FFT gate `0x141ec5410` reads `t=i[A+0x34]/1000` (`0x141ec545f`) and likewise advances. Wave/FFT = scene clock (game while running, real-time 1× during pause), skipped only on explicit render-target override frame.
- **Sound pitch: not absent — shipped Init bank carries game-speed pitch state.** In `1355168291.bnk` (49,100 B) state group id `429095583` (`st_aui_game_speed`) at offsets 408, 15767, 17047, 33703, 41745, 42761, 45319; state bundles `474476315` at 33388/33713 and `155012157` at 33405/33721 with float 400.0 at 33396 and 800.0 at 33413 (another 800.0 at 47546). Per sound.md §2 (Job 35 lead): prop 0x02 Pitch, +400 cents and +800 cents on SFX bus 393239870 under `st_aui_game_speed`; `2^(400/1200)=1.2599`, `2^(800/1200)=1.5874` — discrete pitch shift, not game-clock proportional and not 2×/5×. Exe `0x1409b1b00` (sound sender) detects speed-level change: `0x1409b1c40 call 0x1407248e0` (clock factor → level 0..5 via table `0x145e64ed0`), compares `i[arg1+0x3c]`, selects SessionSoundConfig asset: level 2 → `i[r2+0xc54]` Slowdown (`0x1409b1c7a`), 3 → `+0xc48` Normal (`0x1409b1c72`), 4 → `+0xc4c` Fast (`0x1409b1c6a`), 5 → `+0xc50` Fastest (`0x1409b1c62`), plays via `0x14076b0f0` at `0x1409b1c92`. Shipped assets: 239765 `wwe_sfx_aui_speed_regular` (GameSpeedChange_Normal), 239763 `wwe_sfx_aui_speed_fast`, 239764 `wwe_sfx_aui_speed_fastest`; Slowdown +0xc54 default 0 (no shipped event). Exact trigger setting `st_aui_game_speed` (bank event action or SetState) NOT FOUND → link INFERRED; bank pitch values stand. Audio blocks real audio time; 1800 Wwise RenderAudio ≥`0x159a49559` (protected part) UNKNOWN.
- **Pause/day qualification:** production/carts/day hour/weather ticks stop; clips/sequences/particles/cloth/wind/water/light interpolation run at 1× real time during pause; day hour last token glides out up to 100 ms real then holds (render interpolates with real-compensated A+0x34). 1800 camera real delta stands (fixed-rate caveat); interface real clock has no readers of `+0x3d4/+0x3dc` in `0x141c00000..0x141e00000` → UI animation clock UNKNOWN.

**Anno 117:**
- **Model clips/ANIMATION_TRANSFORM oscillators have a real-time branch for layers with flag `0x1000`** (parent row `Animation = GAME V+0x2c` holds for default but incomplete): `ANIMATION_TRANSFORM` evaluator `0x14a471360` (protected part, calls read only: spring `0x1423188f0` at `0x14a471401`, alignment `0x142318f60` at `0x14a471415`, position offset `0x1423180d0` at `0x14a471457`, rotation `0x1423184a0` at `0x14a471490`). Position oscillator `0x1423180d0`: `0x142318146 F7 43 44 00 10 00 00 test dword [rbx+0x44],1000h`; if set `0x142318157..15e mov rax,[14746F0C8]; mov ecx,[rax+324]` = real frame delta ms `env+0x324`; else `0x142318166..174 mov rax,[14746F610]; mov rcx,[rax+3DC8]; mov ecx,[rcx+34]` = game delta ms `V+0x34`; phase `f[arg1+0x20] = fmod(float(dt_ms)/1000 * f[arg3+0x2c] + f[arg1+0x20], 2π)` (`0x14231819c`, 6.28318548), sin/cos offsets; `rbx` owner walking `arg1.vt1` stops at type 9 or 0 (`0x142318120..146`) carrying flags +0x44. Rotation oscillator `0x1423184a0` same branch `0x1423186dd`/`6e4` real `env+0x324` vs game `V+0x34` `0x1423186f5..703`; phase `f[arg1+0x24] = fmod(float(dt_ms)/1000 * (v9*f[arg3+0x40]) + f[arg1+0x24], 2π)` (`0x14231872c`). Producers of `+0x44 |= 0x1000`: visual-state record spawner `0x1424d2030` at `0x1424d2486`, `0x1424d271a`, `0x1424d28d6` (e.g. construct_dust feedback layer via `0x14255bd70` at `0x1424d246d`); effect spawn helpers `0x1422cc280` and `0x1422e0bc0` when spawn flag bit 10 set (`(v8>>10)&1`): `0x1422cc3c8..3ca 81 4B 44 00 10 00 00 or dword [rbx+44h],1000h`, `0x1422e0d49..d4b 81 4F 44 00 10 00 00 or dword [rdi+44h],1000h`. Consequence: inside a 0x1000-flagged layer, model clip/oscillator runs on real frame delta `env+0x324` (keeps going during pause, does not speed up at 2×/5×); default/game layers run on game delta `V+0x34`.
- **117 camera mixed stands** (raw `q[clock+0x48]` clamped 5..100 at `0x143156014/026`; controller `0x143c6fc20` uses real `float(arg2)/1000` in damping `exp(-f[+0x30]*arg2/1000)` `0x143c6fd4b` but scales one motion term by game speed `s_d0/1000*float(arg2)*f[q[0x1472e6600]+0xb0]` `0x143c6fffb`) — so "camera = real time" wrong for 117. Real clock `env+0x324` has 6 readers (e.g. `0x1423180d0/0x1423184a0`, `0x142405050`, `0x142458310`, `0x14247e000`, `0x1425d8450`); HUD text game hour; UI animation UNKNOWN. Pause: `b[clock+0x1F0]` writer still NOT FOUND below boundary (`117 field 0x1f0 --in 0x142e2d000 0x142e2f000` only read `0x142e2e7c6` and clear `0x142e2e7d0` in `ApplyGameSpeed`; in `0x142fb0000..0x142fc0000` reads only) → whether ordinary 117 pause sets it UNKNOWN. Protected not read: `0x14a471360`, `0x14e0a15d0`/`0x14e0a12c0`, `0x14c599b60`, `0x14dbe2b50`, speed request helpers, `0x14dbe4280` (protected part).
