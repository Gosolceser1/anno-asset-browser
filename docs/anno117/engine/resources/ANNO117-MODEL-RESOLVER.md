# ANNO 117 — model resolver (Anno117.exe)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. `.fbx` → `.rdm`: same stem, extension replaced — PROVEN](#1-fbx--rdm-same-stem-extension-replaced--proven)
- [2. Which files are the levels of a mesh — PROVEN (installed exe, 2026-12-26)](#2-which-files-are-the-levels-of-a-mesh--proven-installed-exe-2026-12-26)
- [3. What was called the model loader is the studio's own tool — PROVEN (installed exe, 2026-12-26)](#3-what-was-called-the-model-loader-is-the-studios-own-tool--proven-installed-exe-2026-12-26)
- [4. `.cfg` / `.bfg` companion — the question the fifth review left open](#4-cfg--bfg-companion--the-question-the-fifth-review-left-open)
- [5. `.ifo` — a name, not a consumer](#5-ifo--a-name-not-a-consumer)
- [6. Viewer status](#6-viewer-status)
- [7. Next steps](#7-next-steps)
- [8. Job 118 (2026-12-27, installed `tools/Anno117.exe`): CModelManager request path, missing files, viewer guesses](#8-job-118-2026-12-27-installed-toolsanno117exe-cmodelmanager-request-path-missing-files-viewer-guesses)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> **Evidence-base correction (2026-12-05; supersedes the 2026-11-30 "packed exe" note).** `Anno117.exe` is **not**
> packed in the sense that note claimed: Binary Ninja's view (view_1, `tools/Anno117.exe.bndb`) is the same file at
> the same addresses (BN reads `CEngineSettings` at `0x14555f918`, the address the PE section table gives). The
> UTF-16 literals quoted below are therefore at real 117 VAs — `.fbx` `0x145564868`, `.rdm` `0x145564858`, `.bfg`
> `0x14557ffc8`, `.ifo` `0x14557ffb8` (BN read of the bytes, 2026-12-05; cross-check table
> `research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`). The exe is protected at its entry and its
> section names are non-standard (`docs/anno117/engine/ANNO117-ENGINE-MAP.md` §1-§2), but file, BN and instruction
> addresses are one address space. Code references live in sections the PE header does not mark executable, so
> `pe_xrefs.py` needs `--all-sections`.


Game: **Anno 117 - Pax Romana** (`Anno117.exe`). Anno 117 only; the Anno 1800 addresses in the job
brief were hints, not evidence. Labels: **PROVEN** (instruction or shipped byte), **INFERRED**,
**UNKNOWN** (with what was tried).

Method: Binary Ninja view_1 (117) plus `tools/annore/pe/pe_xrefs.py` (byte scan of the exe → VA →
instruction, then `bn_step.py at/decompile`), because BN's MCP has no code-xref-to-address tool.

## 1. `.fbx` → `.rdm`: same stem, extension replaced — PROVEN

`sub_1423161b0` (`0x1423161b0..0x1423165a6`) holds the two extension constants and rewrites the name:

```
0x1423161b0  wchar16 const* const var_a8 = u".fbx";          // insn 0x1423161da loads 0x145564868
             sub_1403aea40(&arg1[3], &var_a8);               // test/extract the .fbx suffix
0x14231628b  sub_1403a9280(&var_98, 4, arg2, u".rdm", 4);    // replace 4 chars with u".rdm"
```

The `4`/`4` in the replace call is the length of both suffixes, so the rule is **replace the trailing
`.fbx` with `.rdm` on the same stem** — no directory change, no name change. (The two suffix strings are UTF-16 in
the shipped exe, so BN's string index does not list them, but the VAs `0x145564868` (`u".fbx"`) and `0x145564858`
(`u".rdm"`) are correct and BN-readable; they are also PROVEN by the BN decompile of `sub_1423161b0`, which prints
`u".fbx"` and `u".rdm"`.)

Input -> output: a model `FileName` ending `.fbx` -> the cooked mesh path `<same stem>.rdm`.

*Installed exe (2026-12-26):* the same rewriting stands twice: 0x1423172e0 (slot 3 of the table 0x14556d300; the name is at
+0x18 of its object) and 0x14ab41de0 (through 0x1424bdb30; the name at +0x90); `.fbx` 0x1455699a0, `.rdm` 0x145569990. The
model manager itself, 0x1425971d0 (callers 0x142323150, 0x142323450, 0x142323580, 0x1423235e0, 0x14ab448c0), takes only
names that end in `.rdm` (0x14259722a..0x142597256); it makes the letters `A`..`Z` small (0x1425972e0..0x1425972fd) and
`\` to `/` (0x1425972ff..0x14259730f) before it looks for a mesh that it has already.

## 2. Which files are the levels of a mesh — PROVEN (installed exe, 2026-12-26)

**0x14ae67bc0** (reached through 0x142598ce0; asked by 0x14242bec0, 0x1424e4c10, 0x14257a0d0, 0x142599e50, 0x14aff67e0)
makes the file name of one level out of the name of the mesh:

| The name | Level 0 | Level N |
|---|---|---|
| has `_lod0.` in it (0x14559ce00) | `<what stands before it>_lod0.rdm` | `<what stands before it>_lodN.rdm` |
| has not | the name itself (0x14ae67c36..0x14ae67c46) | cut at the last `.` (0x14ae67c4b), then `_lodN.rdm` |

The pattern is `{}_lod{}.rdm` (0x14559ce10). So `wall.rdm` has the levels `wall_lod1.rdm` to `wall_lod4.rdm`, and
`wall_lod0.rdm` is never tried for it. No folder is added either.

**What is not shipped.** 0x14aff67e0 (through 0x142621ea0, called by the loader 0x14ae68680) makes the names of the levels
0 to 4 and asks the file system for each (0x1403deaa0 at 0x14aff68bb); it sets the bit of each level that is there at +2, the
finest in bits 6 to 8 of the word at +0 (0x14aff6930), the coarsest in bits 9 to 11 (0x14aff6952). None is there: both
are 5 (0x14aff698d) and 0x14ae68680 loads nothing (0x14ae68734): the part is not drawn. Else the loader asks for every level
from the finest to the coarsest (0x142599e50), and whoever draws keeps the wanted level between the two
(0x14242c13a..0x14242c188). **So the finest shipped level stands in for finer ones that are missing.**

**The shipped files say the same.** `ship_01_elephant.cfg` names `elephant_african_01.rdm`; shipped are its `_lod0` to
`_lod4`, and the list of materials for level 0 is empty, those of 1 to 4 are not. `roman_chariot.cfg` (only `_lod1` to
`_lod4` are shipped) has an empty first list too.

**Counted over the archives** (52,496 `.rdm`; 18,265 MODEL entries of the loaded `.cfg` with 9,479 meshes): 4,571 entries
(1,299 meshes) have no `_lod0` in the name and have simpler meshes; 4 meshes begin with level 1 (`chariot_rig_01`,
`roman_chariot`, `town_crier_santaedition_01`, `elephant_african_01`). 3 entries leave out the folder `rdm` and are not
found by the game (`oxen_base_01`, `oxen_base_02`, `donkey_01`); none of them names a material for any level, so nothing
would be drawn of them anyway.

Which material each part of a level has: [ANNO117-OPTIMIZATION-MAP.md](../managers/ANNO117-OPTIMIZATION-MAP.md), 3.3.
0x142598830 (`_lod%d.` 0x14559cdf0, `_lod0.`) goes the other way, from the name of a level to that of the finest; it is
probably for files that are changed while the game runs (INFERRED). *Viewer:* `rust/files/src/mesh_levels.rs`.

## 3. What was called the model loader is the studio's own tool — PROVEN (installed exe, 2026-12-26)

The function of the older build that was named here (`sub_1425eaa50`) is 0x1425ebba0 in the installed one. It starts
`python.exe` with `\Tools\Simplygon\projects\fbx_optimizer\main.py` (0x1455a0e68) and says `Generate LODs finished`
(0x1455a0ea0). Its only caller is 0x1425e8a30, which works in `\Tools\ConfigOptimizer\Temp\` with an `OptimizeList.txt` and
also calls 0x1425ec520 (`_lod0.rdm`, `/rdm/`, `clth_`). This is how the studio bakes the copies under `shared/`: one mesh
out of all parts of a `.cfg`, with five levels, and the cloths as `clth_...` beside it. It does not run in a shipped game;
its name `_lod0.rdm` is that of a file it writes, not a rule for what is loaded.

The loader of meshes is 0x14ae68680 (section 2).

## 4. `.cfg` / `.bfg` companion — the question the fifth review left open

Anno 117 **does construct a `.bfg` name from a `.cfg` name**:

```
sub_1425e8610 (0x1425e8610..0x1425e88d2)   insn 0x1425e874f loads u".bfg"
u".bfg" = 0x14557ffc8 (UTF-16), u".cfg" built in the same body
sub_1403d7de0(&var_38, &var_68, &var_78)   // .cfg -> .bfg transform
... then:  sub_142559f90(rcx_6, &var_38); DeleteFileW(lpFileName); DeleteFileW(lpFileName_1);
```

**But this is a deletion/cleanup routine, not a request**: after building the `.bfg` name the function
calls `DeleteFileW` on both names (it is the "optimized .cfg" regeneration/cleanup path — cf. the ASCII
strings `Saved optimized .cfg to '{}'` / `Saving optimized .cfg to '{}' failed!` at `0x14557f788` /
`0x14557f7a9`). So:

- **PROVEN**: 117 knows the `.cfg` -> `.bfg` name relation and can delete both files.
- **UNKNOWN**: whether a `.cfg` *load* also requests a `.bfg` companion (no request call observed). The
  ledger row for the 117 companion therefore stays UNKNOWN — with this note as the evidence that the
  name relation exists but the request path does not.

Other `.bfg` references: insns `0x14a70d1e2` (`sub_14a70d1c0`) and `0x14ac5b070` (`sub_14ac5b000`) —
small functions in the relocated region, roles UNKNOWN.

## 5. `.ifo` — a name, not a consumer

`.ifo` UTF-16 at `0x14557ffb8`, one code reference: insn `0x142420785` in `sub_1424205d0`
(`0x1424205d0..0x1424207d6`). That function is a **path-rewrite** routine, not a bounds reader: it tests
a `u"test_data/"` prefix and replaces `u"/gen/"` inside the path (`j_sub_144f1e550`), then works on the
`.ifo` name in that context. **What reads the `.ifo` bounds in Anno 117 is UNKNOWN**, and the file
content itself has not been decoded (ledger: 117 `.ifo` stays AuditOnly).

## 6. Viewer status

- `IslandEditor.Core/Games/EngineModelResolver.cs`: the 117 branch returns **no companion**
  (`game == GameId.Anno1800 ? CompanionOf1800(path) : null`) — consistent with §4: the request path is
  not established. Status **UNKNOWN**.
- `.fbx`→`.rdm` and the levels: the Rust program does as §1 and §2 say (`rust/files/src/mesh_levels.rs`).
  Job 118 (2026-12-27, §8) checked this against all 28,104 shipped 117 `MODEL` entries: `mesh_levels::finest`
  (on `cfg::resolved`) picks the same finest level as the engine's rule for all 14,572 names that have a mesh and
  none for the same 127 names where the engine has none. The broad guesses still live in `Game::pick`/`look_for`
  (`game.rs`, §8.5) and as two extra guesses inside `Game::shipped` (`_0.rdm`, `data/`↔`shared/` twin); see §8.
- `.ifo`: 117 stays AuditOnly / UNKNOWN (no 117 bounds consumer found).

## 7. Next steps

1. Find the `.cfg` *loader* (not the delete routine); the `.bfg` companion question is answered there.
2. Find the `.ifo` consumer by scanning refs to a loaded-info accessor; the `.ifo` *name* ref above is a
   rewrite path only.

## 8. Job 118 (2026-12-27, installed `tools/Anno117.exe`): CModelManager request path, missing files, viewer guesses

> **Protected-code rule of this job.** No code at `>= 0x1478ed000` was inspected in this job. Any older
> target there is **UNKNOWN** here: `0x14ab41de0` (`.fbx`→`.rdm` name rewrite for a MODEL), `0x14ab448c0`
> (bind/model request from a MODEL node), `0x14ab48450` (MODEL ready slot), `0x14ae67bc0` (LOD file-name
> builder), `0x14ae68680` (loader entry), `0x14aff67e0` (level existence probe). §1 and §2 above are earlier
> notes (2026-12-26) that cite those addresses; this job did not re-verify them and uses their rules only
> where it says so. Everything marked PROVEN below is from addresses `< 0x1478ed000` or from the shipped data.

### 8.1 Manager, class, MODEL `FileName` (PROVEN below threshold)

- `CModelManager` is the object at `[0x1472e7308]` (loaded as `mov r13,[0x1472E7308h]` at `0x142597200`,
  bytes `4C 8B 2D 01 01 D5 04`; also `0x142599ed8`). Its MT_MODEL id/vtable/constructor (`0x0f`,
  `0x145592b50`, `0x1425935c0`, size `0x1900`) are in `ANNO117-MANAGER-MAP.md`.
- The MODEL config reader is `0x1424be5c0` (table entry `0x145591140`). Tag `FileName`
  (`0x14543f820`, length 8) is read by `0x1404004d0` into **`CModelConfig+0x90`**:
  `0x1424be649 48 8D 05 D0 11 F8 02 lea rax,[0x14543f820]` … `0x1424be66d call 0x1404004d0` (tag
  table in `logs/readers`: `FileName arg1+0x90 0x1404004d0 0x1424be66d`). `Name` is tag
  `0x14543f9a8`, stored at `+0x70` (`short 0x1424be5c0`).
- Ready config MODEL slot `0x14ab48450` → `0x14ab448c0` → model request is cited by older note
  `ANNO117-01-CONTAINER.md` §0c.7 / §0c.9; those targets are `>= 0x1478ed000` (UNKNOWN here). The model
  request itself, `0x1425971d0`, is below the threshold and is decoded in 8.2.

### 8.2 What `0x1425971d0` does with a model name (PROVEN)

`0x1425971d0` (1299 bytes; callers `0x142323150`, `0x142323450`, `0x142323580`, `0x1423235e0` below
threshold and protected `0x14ab448c0`). Arguments: `rdx` = `std::wstring*` name, `r8b` = mode.

1. **Suffix gate:** rejects (`0x1425976ab xor eax,eax` → returns 0) unless the wide string is at least 4
   units and its last four units are exactly `u".rdm"` (UTF-16 `0x145569990`, bytes
   `2e 00 72 00 64 00 6d 00`): `0x14259721b cmp r8,4; 0x14259721f jb 0x1425976ab`; comparison loop
   `0x142597240..0x142597256`; mismatch `0x142597248 jne 0x1425976ab`. **Case-sensitive, before any
   other cleanup** — `.RDM` or `.fbx` reaching this function returns NULL, no map entry, no loader call,
   no log.
2. **Copy and clean** (`0x14038fed0` at `0x14259728c`):
   - lowercase only ASCII `A`–`Z` (`0x1425972e0..0x1425972fd`), **skipped** when `len > 1` and second
     wchar is `:` (`0x1425972b3 cmp word [rax+2],3Ah; je 0x1425972ff`);
   - `\` → `/` by `0x1403af590` (`0x1425972ff mov edx,5Ch; mov r8d,2Fh; call 0x1403af590`);
   - if the result begins with `//` (compared with `0x14543d3a0`, bytes `2f 00 2f 00`) it jumps to
     `0x142597417`; otherwise it zeroes a 256-byte table, marks only `/` (table at `0x14543d3b0`, bytes
     `2f 00`), scans from the start and on the first non-`/` wchar (`0x1425973d0..0x1425973e2`) moves the
     suffix down over the leading `/` (`0x142597523 call 0x1451e6510`), updating the length
     (`0x142597528`). All-slash strings become empty (`0x1425973f1`).
3. **Cache lookup by hash** (`0x142597417..0x1425975a8`): FNV-1a 64 over the **bytes of the UTF-16LE
   name** (`len*2` bytes): seed `0xCBF29CE484222325` (`0x142597424`), prime `0x100000001B3`
   (`0x14259743a`), loop `0x142597450..0x14259745f`. Bucket index `hash & [manager+0x808]`, buckets at
   `[manager+0x7f0]`, end node `[manager+0x7e0]`; compare full length (`+0x20`) and content (`+0x10`)
   case-sensitively with the cleaned name. A hit returns `[node+0x30]` (`0x1425975a8`) and **does not
   load again**.
4. **Miss** (`0x1425975b3..0x142597660`): pops a recycled 0x68-byte model object from the list at
   `manager+0x798` (calls `0x14268d1f0` if empty), runs `0x142621e00` (clears `+0x30`, `+0x38`, `+0x40`,
   clears word `+2`, and forces the low 12 bits of word `+0` to `0xB6D` — four 3-bit fields all 5:
   `0x142621e15 mov eax,0FB6Dh; 0x142621e2b and word [rcx],ax; mov eax,0B6Dh; 0x142621e33 or word [rcx],ax`
   — only bits 12–15 survive), assigns the cleaned name to object `+0x48` (`0x142597630`), inserts it into
   the map at `manager+0x7d8` (`0x14259764d call 0x1426653b0`), then calls `0x142598ef0` with the third
   argument set to `(mode == 3)` (`0x142597652 cmp r12b,3; sete r8b; 0x142597660 call 0x142598ef0`).
   `0x142598ef0` delegates to protected `0x14ae68680` (UNKNOWN here).
   Returns the model pointer in `rax` (`0x1425976a6`).

There is **no directory scan, wildcard, case-insensitive retry, folder guess, extension guess or
data/shared twin swap** in this request. The only name changes are the suffix gate, `.fbx`→`.rdm`
(protected `0x14ab41de0`, older §1 note — needed because 16,454 shipped MODEL names end `.fbx`),
the cleaning above, and the LOD naming rule of §2 (protected `0x14ae67bc0`, UNKNOWN here). The
`.cfg` `data/`→`shared/` swap in `0x142556bf0` applies to configs, not to model names. **[Job 165, 2026-12-29: address is the older exe; installed `0x142557d40`; claim confirmed — no `shared/` swap on model requests; see ANNO117-07-EXECUTABLE.md "Job 165".]**

### 8.3 Missing LOD / missing file behaviour (PROVEN below threshold; loader internals of §2 protected)

- **Level request** `0x142599e50` (`rd3d::CModelManager::LoadModelObjectLOD`, 1079 bytes): returns without
  doing anything if model is null, level >= 5, or **level bit is clear** in model byte `+2`
  (`0x142599ea1 movzx eax,byte ptr [rdx+2]; shr al,cl; test al,1; je 0x14259a266`), or if the level record
  at `model + level*8 + 8` already exists (it releases it via `0x142621c20` first: `0x142599ebb..ec0`).
  Allocates and zeroes a 0x98-byte level record (manager pool `+0x7b8`; clears `+0x18` at `0x142599f42`,
  name buffer `+0x20` etc.), stores it at `0x142599f84 mov [rbx+rdi*8+8],rcx`, builds the level file name
  via `0x142598ce0` (`0x142599fde`), then:
  - `arg4 != 0` (sync): creates a 0x40-byte handler (vtable `0x145592a90`, slot 2 `0x1426b3010` success)
    and calls `0x1403ab250` synchronously (`0x14259a105`);
  - `arg4 == 0` (async): calls `0x142665900` (`0x14259a229`) which submits the read through
    `0x1403aadb0` to CFileIO.
  Ends with a virtual call `[manager+0x20].vt+0x40(levelName)` (`0x14259a258 call qword ptr [rax+40h]`),
  purpose **UNKNOWN**.
- **No level present** (existence probe `0x14aff67e0` and name builder `0x14ae67bc0` are protected/UNKNOWN
  here; §2 older note says names are exact as §2, bits `+2` set per level, missing all leaves finest/coarsest
  = 5): under that rule, the level bits stay 0, so no `0x142599e50` call happens, no level record exists
  and no log is written. Below-threshold draw code confirms it is simply not drawn:
  - `0x1424b60c0` returns 5 ("not drawn") when the mesh/model pointer at `[obj+0x10]+0x150` is null
    (`0x1424b6169`, `0x1424b6179`) or no level record exists for the word's level bits reached at
    `0x1424b617f..188` (`movzx eax,word ptr [rcx]; shr ax,3; and eax,7; cmp eax,5; jb …`);
  - `0x1424bccc0` (per-mesh level choice) treats wanted 5 as not drawn (`0x1424bcd31 cmp al,5;
    0x1424bcd33 jne`), treats model byte `+3 != 0` (coarsest still loading/never cleared) as not drawn
    (`0x1424bcd5b cmp byte [r8+3],0; jne 0x1424bce06`), and any failure lands on
    `0x1424bce06 mov edi,5` (level 5).
- **Some LODs missing / fallback**: below-threshold draw path clamps the wanted level into the model's
  level range (`0x1424bcd65..0x1424bcd8d`: bits 0–2 and bits 3–5) and then walks **upward to the
  coarsest** looking for a level record that is loaded (`+0x94` bit 31 set at `0x1424bcdad/b3`) **and has
  RDM data (`+0x18 != 0` at `0x1424bcdba`)**; records failing either test are skipped
  (`0x1424bcda0..0x1424bcdc5`). If no loaded level with data is found it stores level 5
  (`0x1424bce06`). When a finer level is wanted it calls `0x1424b6290` (`0x1424bce4c`) to request the
  next present level; `0x1424b6290` clamps with `(word>>6)&7` and `(word>>9)&7`
  (`0x1424b6315..0x1424b633f`), checks `manager+0xda6`, `+0xd58 > +0xdac` budget (`0x1424b6345..634c`),
  and calls `0x142599e50` (`0x1424b6428`). Thus a missing finest level is stood in for by the next
  present/loaded coarser level, and if none is loaded nothing is drawn.
- **File present in the index but read/parse fails**:
  - Success handler `0x1426b3010` calls `.rdm` reader `0x14497b800` then `0x1425984c0` ->
    `InitLOD 0x1426218b0` (`0x142598523 call 0x1426218b0`). `0x1425984c0` clears model byte `+3` when
    the completed level equals `(word>>9)&7` (`0x1425984fa..50b`), only writes the model box when the
    loaded RDM pair is non-null (`0x142598514 cmp qword [r8],0; je 0x14259880e`).
  - Failure wrapper `0x1426b89d0` (in handler tables `0x1455924b8` / `0x1455924f8`) calls
    `0x14259a290` (`rd3d::CModelManager::LoadModelObjectLOD::<lambda_4>::operator()`, string
    `0x14559de70`). `0x14259a290` formats **`"Loading mesh file {} failed\n"`** (format `0x14559de48`,
    length `0x1c` = 28) with logger `[0x1472e6548]` (`0x14056a730` at `0x14259a3bc`, logger call
    `0x1403d5d50` at `0x14259a3d9`), then if level record `+0x28` (model pointer) is non-null and record
    byte `+0x30` equals `(word[model]>>9)&7` clears model byte `+3`
    (`0x14259a48a..0x14259a498`). It loads nothing and tries no other name. (This message has one user:
    `117 text "Loading mesh file"`.)
  - `InitLOD 0x1426218b0` stores the RDM pointer at level record `+0x18` (`0x1426218fa`) and joints at
    `+0x88`; on a failed RDM it logs **`"CModelObjectLOD creation failed ('{}')\n"`** (string
    `0x1455a3890`, length `0x27`; logger call `0x142621a8a`) and sets level `+0x94 |= 0x80000000`
    (`0x14262197c`) — but draw requires `+0x18 != 0` (`0x1424bcdba`), so a record without RDM data is
    skipped and the coarser loaded level (if any) is used, else level 5.
- **Sum:** a missing/unresolvable model name is **silently skipped (not drawn, no log)**; a read/parse
  failure logs the two lines above and still draws nothing for that level (coarser loaded level if
  present). No alternate name, folder, extension or different model file is tried by the engine.

> **[Job 221, added 2026-12-30 below `0x1478ed000`]** Below-boundary `0x142599e50`, `0x1425984c0`, `0x14259a290`, `0x1424b60c0`, `0x1424bccc0`, `0x1426218b0`, `0x142621e00` re-read and confirmed as written here (plus `byte+3` cleared on failure at `0x14259a498`, counters `+0xd58/+0xd5c` from `rec+0x8c`, level record 0x98 B). Protected `0x14ae67bc0`, `0x14ae68680`, `0x14aff67e0` (and writer of `byte[M+3]=1`, old lead `0x14ae686a4`) are **UNKNOWN / protected** today (not read). See `docs/shared/fixes/animation-and-feedback.md`, "Job 221" Anno 117 piece.

### 8.4 Shipped data check (installed 117 `maindata`: 42 archives, 430,836 live paths, 52,496 `.rdm`, 19,444 live `.cfg`)

Read: `file_h`-based index (`anno_research 117 index`, live = last entry per name with flag != 8; matches
the documented 52,496 `.rdm`), and all 19,444 live `.cfg` texts; the regex
`<Config><ConfigType>MODEL</ConfigType>.*?<FileName>([^<]*)</FileName>` found **28,104 MODEL entries**
(identical to the 28,104 `ConfigType MODEL` count), with **14,700 distinct raw `FileName` strings** (14,699
non-empty; 17 rows have empty `FileName`).

Raw `FileName` shapes (rows of 28,104):

| shape | rows |
|---|---:|
| ends `.fbx` (all lowercase; 0 other case) | 16,454 |
| ends `.rdm` (all lowercase) | 11,633 |
| empty `<FileName>` (e.g. `empty_render_object_01.cfg`, `invisible_channel_connector.cfg`) | 17 |
| any other extension | 0 |
| contains `\` (all must be turned into `/`) | 3,323 |
| contains uppercase ASCII (one name, 2 rows: `roman_food_porriadge_LOD0.fbx`; lowercased file exists and has all 5 LODs) | 2 |
| contains interior space (3 names, 7 rows, e.g. `wooden _beam_ornament_lod0.fbx`, `egypt_temple_ground decal.fbx`) | 7 |
| starts `data/` or `data\` | 21,298 |
| starts `shared/` | 6,787 (all resolve exact, no data/shared twin needed) |
| starts `test_data/` | 2 (both missing in engine and viewer) |
| leading `/`, drive `X:`, `..` or `//` | 0 |

Applying the §1/§2 older rules (`.fbx`→`.rdm`; lower/backslash cleanup; exact LOD names; never add
`/rdm/` or `_lod0.` for a name without `_lod0.`), non-empty rows split:

| engine outcome (rows) | count |
|---|---:|
| at least one level exists (finest level 0) | 27,830 |
| finest level 1 (4 names: `chariot_rig_01.rdm`, `elephant_african_01.rdm`, `roman_chariot.fbx`, `town_crier_santaedition_01.rdm`) | 4 |
| no level exists (127 distinct names, under §2 rule) | 253 |
| empty `FileName` (0x1425971d0 would also reject len < 4) | 17 |

Level bit patterns over the 14,699 non-empty distinct names (sum 14,699): all five 7,992; only level 0
5,765; 0+1 116; 0+1+2 295; 0+1+2+3 390; 0+1+3 7; 0+1+3+4 2; 0+1+2+4 1; no level 0 but 1–4 2; no level 0
but 1–3 1; no level 0 but 1–2 1; none 127. So 4 names have no level-0 file and start at level 1
(`chariot_rig_01` count 2, `town_crier_santaedition_01` count 3, `roman_chariot`/`elephant_african_01`
count 4) — the 4 names of §2. No shipped MODEL name has `_lod0.` followed by more text (only terminal
`_lod0.rdm`/`_lod0.fbx`, 11,657 rows), so the suffix-drop branch never fires in shipped data.

### 8.5 Viewer impact (current `rust/files/src/...`, 2026-12-27)

- **Current CFG MODEL/CLOTH path** (`rust/files/src/parts.rs` uses `mesh_levels::finest(game, &cfg::resolved(...))`;
  `mesh_levels::file` + `Game::shipped`): simulated over all 14,699 non-empty distinct MODEL names, it
  gives the **same** finest path as the engine rule for all 14,572 names that have a mesh and `None` for
  the same 127 names — 0 differences. `Game::shipped`'s extra guesses (`_0.rdm`, `data/`↔`shared/` twin,
  `.rdm` for `.max`) triggered on **0** shipped MODEL rows; `mesh_levels::file` also matches the §2
  formula. (Its unit test at `mesh_levels.rs` for `a/hole_lod0_cutout.rdm` still expects the suffix kept,
  which contradicts the function and the §2 `_lod0.` prefix rule; no shipped MODEL name exercises it.)
- **Broad viewer guesses still in `Game::pick` / `Game::look_for`** (`rust/files/src/game.rs`, used by
  `pick`, `lacks`, `desk`, and the FILE-container `.rdm` branch in `parts.rs`): `shipped` tries
  `data/`↔`shared/` twin, `_0.rdm` and `.max`→`.rdm`; `look_for` adds space→underscore repair,
  `data/graphics/`↔`data/base/graphics/`↔`shared/base/graphics/` roots, `nearest_level` (adds
  `folder/rdm/` and tries `_lod0.._lod4` sorted by closeness to the name's `_lodN`), skin removal and
  other-people substitution. Compared against the engine rule on the 28,104 shipped MODEL entries it
  produces exactly two kinds of wrong result:
  1. **A part appears where the game loads none — 3 MODEL entries (all in configs the engine loads):**
     - `data\base\graphics\library\wildlife\donkey\donkey_01.rdm` in
       `data/base/graphics/library/wildlife/donkey/animal_handler_group.cfg`: engine probes
       `.../donkey/donkey_01.rdm` then `_lod1..4` (no `/rdm/`, no `_lod0`) → none; viewer
       `nearest_level` picks `.../donkey/rdm/donkey_01_lod0.rdm`.
     - `data\base\graphics\library\wildlife\oxen\oxen_base_01.rdm` in
       `.../roman_economy_market_horse_carriage_01/celtic_economy_market_horse_carriage_01.cfg` →
       viewer picks `.../oxen/rdm/oxen_base_01_lod0.rdm`.
     - `data\base\graphics\library\wildlife\oxen\oxen_base_02.rdm` in
       `.../celtic_economy_market_oxen_carriage_01/celtic_economy_market_oxen_carriage_01_front.cfg` →
       viewer picks `.../oxen/rdm/oxen_base_02_lod0.rdm`.
     (§2 notes these three name no material for any level; still a wrong file.)
  2. **A finer/different level than the game's finest — 2 MODEL entries (loaded configs):**
     - `data/base/graphics/celtic/units/army/chariot_01/rdm/chariot_rig_01.rdm`
       (`regular_chariot_front.cfg`): shipped `_lod0,_lod1,_lod2`; engine finest = `_lod1` (never tries
       `_lod0` for a name without `_lod0.`), viewer `nearest_level` picks `_lod0.rdm`.
     - `data/base/graphics/library/wildlife/elephant/rdm/elephant_african_01.rdm`
       (`ship_01_elephant.cfg`): shipped `_lod0.._lod4`; engine finest = `_lod1`, viewer picks
       `_lod0.rdm`.
  - 250 further rows (124 distinct names) are missing in both engine and viewer (viewer draws nothing);
    no shipped MODEL row triggers the space, folder-root, skin or other-people guesses, nor the
    data/shared twin or `_0.rdm` guesses. `cfg::resolved` foreign-path/data-root normalization is also
    viewer-only (0 drive/`..`/leading-slash MODEL rows; the 2 `test_data/` names miss in both).
- **Viewer status:** `mesh_levels::finest` path EXACT on all shipped MODEL names (data check above);
  `Game::shipped` extra guesses and `Game::pick`/`look_for` are **APPROXIMATE** and wrong on the 3+2
  shipped MODEL entries above. To be exact the model path must use only the engine rules: exact cleaned
  path (no twin, `_0.rdm`, folder `rdm`, `_lod0` for a name without `_lod0.`, spaces, skins, peoples) and
  the §2 LOD naming/fallback.

- **Checked 2026-12-27 against the code that goes in next (not in the project yet):** the broad guesses are gone there. `Game::pick` tries the name, then the
  levels of 2 (`mesh_levels::finest`), then for pictures of Anno 117 alone a name without its space; the `data/`-`shared/` twin is asked for `.cfg` only. No folder
  `rdm`, no `_lod0` for a name without it, no skins, no other peoples. The five wrong entries above are a test (`game.rs`). Read again in the exe: 0x1425971d0
  (one name, no second one), 0x14259a290 (writes its line, loads nothing), the loop 0x1424bcda0 to 0x1424bcdc5.
- The test for `a/hole_lod0_cutout.rdm` is right: that name has `_lod0_` and no `_lod0.`, so it is cut at its last dot.

### 8.6 Residual UNKNOWNs

- Protected `>= 0x1478ed000` not inspected here: `0x14ab41de0` (`.fbx` rewrite details), `0x14ab448c0`
  (MODEL node → request, empty-name skip), `0x14ab48450` (ready slot), `0x14ae67bc0` (exact LOD name
  builder), `0x14ae68680` (loader loop, `+0xda6` default and meaning, bits 6–8/9–11 writes),
  `0x14aff67e0` (existence probe, `|` prefix handling). Their older §1–§2 claims are leads, not re-proven
  here.
- Writer of model word bits 0–2 and bits 3–5 (read by `0x1424b60c0`, `0x1424bccc0`, `0x1424b6290`,
  `0x1425984c0`) was not found below the threshold (init `0x142621e00` sets all four 3-bit fields to 5);
  **UNKNOWN**.
- Purpose of the `[manager+0x20]` vtable `+0x40` call with the level name at the end of `0x142599e50`
  (`0x14259a258`): **UNKNOWN**.
- Exact dispatch from the sync/async file handler to `0x1426b89d0`/`0x14259a290` (which slots of handler
  tables `0x1455924b8`/`0x1455924f8` are taken when): **UNKNOWN**; the logging/clear function itself is
  proven above.
- Behaviour after `InitLOD 0x1426218b0` fails on non-null RDM bytes (it logs and sets `+0x94` bit 31
  while `+0x18` was already written): runtime effect not traced; **UNKNOWN**.
- 1800 was not part of this job (117 only).


## Explode survey — Ben Baalion and three other narrative portraits

Files (Codex desktop, Astra Extra High), confirmed 2027-01-02. PROVEN for
the installed Anno 117 geometry and the raw join operation. No change to
the viewer. The following counts describe different ways to group the same
triangles, before animation, material visibility or final Explode grouping.

**Source.** `anno_research 117 copy` matched assets.xml. Asset 144147,
Advisor Character (Ben Baalion) Campaign Act 2 Portrait, points to
`data/base/graphics/portrait/narrative/advisor_ben_baalion/advisor_ben_baalion_sick_01.cfg`.
Use `117 files <maindata> advisor_ben_baalion_01.cfg advisor_ben_baalion_sick_01.cfg /rdm/advisor_ben_baalion_01`.
Sick (24,622 bytes, graphics_portrait.rda) and normal (27,804 bytes,
zz_patchfiles_300.rda) both reference the same FBX stem, with five named
materials. In the rdm subfolder the unsuffixed advisor_ben_baalion_01.rdm
is 756,348 bytes. It and _lod1 through _lod4 come from graphics_portrait.rda.

**Method.** Read each RDM with rust/files/src/rdm.rs read(data, true).
Assert ordered contiguous Group.first/count ranges cover each index buffer.
For each mesh join triangles transitively by a shared vertex index (IV),
unordered edge of indices (IE), shared decoded XYZ (PV), or unordered edge
of XYZ pairs (PE). Positions use exact f32 bits with both zeros treated
alike. No tolerance, normal, UV or bone matching. J counts distinct joints
with any nonzero decoded weight in that mesh. Joint sets overlap. The table
uses mesh names without the shared _benbaalion_001 suffix.

| LOD0 mesh | Verts | Triangles | Material slot × triangles | J | IV | IE | PV | PE |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| cloth_08 | 4888 | 7591 | 0 × 7591 | 8 | 15 | 82 | 1 | 1 |
| body_05 | 1579 | 2876 | 0 × 2876 | 9 | 2 | 6 | 2 | 2 |
| eyelashes_01 | 174 | 216 | 1 × 216 | 9 | 4 | 4 | 4 | 4 |
| gumteeth_03 | 3988 | 5844 | 2 × 5844 | 23 | 46 | 100 | 1 | 1 |
| tongue_04 | 450 | 762 | 2 × 762 | 5 | 2 | 2 | 1 | 1 |
| leather_07 | 1173 | 1748 | 0 × 1748 | 2 | 10 | 10 | 2 | 2 |
| head_01 | 4734 | 8182 | 2 × 600, 3 × 7582 | 50 | 9 | 115 | 1 | 1 |
| eyes_02 | 846 | 1536 | 4 × 1536 | 6 | 4 | 4 | 2 | 2 |
| All 8 | 17832 | 28755 | 9 ranges, 5 slots | 68 of 75 | 92 | 323 | 14 | 14 |

The sick CFG lists cloth, eyelashes, gumteeth, head and eyes in slots 0–4.
Its MaterialLODInfos gives 0,1,2,3,4 for levels 0–3 and 0,2,3,4 for level 4.
Raw IE alone creates 129 single-triangle components at LOD0. Repeated
positions at index boundaries can fragment an apparently continuous surface.
Material slots combine cloth, body and leather and also divide the head.

**Cross-mesh control.** Pass all raw mesh records together in order to
rust/crowd/src/joined.rs find(meshes, None), with cumulative first triangle
offsets and separate XYZ arrays. This is the primitive used in
cutting/split.rs bits. Its global equal-position map joins gumteeth and
head into a single 14,026-triangle component. Remaining sizes in mesh order
are cloth 7591, body 1452 + 1424, lashes 56 + 52 + 56 + 52, tongue 762,
leather 874 + 874 and eyes 768 + 768. This yields 13 groups. The viewer
can supply different runs and applies additional size and grouping rules.

| RDM | Meshes | Ranges | Triangles | IV | IE | PV | PE | Cross-mesh find |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Ben LOD1 | 8 | 10 | 13998 | 112 | 501 | 14 | 14 | 13 |
| Ben LOD2 | 8 | 10 | 10387 | 120 | 519 | 14 | 14 | 13 |
| Ben LOD3 | 8 | 10 | 5736 | 179 | 569 | 12 | 12 | 11 |
| Ben LOD4 | 7 | 9 | 2708 | 191 | 484 | 10 | 10 | 10 |
| emperor_calidus_01 | 11 | 12 | 100732 | 2006 | 3214 | 1101 | 1103 | 1096 |
| pirate_voada_01 | 32 | 34 | 87866 | 1949 | 3013 | 1449 | 1452 | 1442 |
| player_marcia_01 | 8 | 8 | 67096 | 623 | 2094 | 367 | 368 | 362 |

The three comparison files are unsuffixed RDMs from graphics_portrait.rda,
found by /rdm/ plus the indicated stem and .rdm. For inspection, preserving
the mesh record and offering a separate connectivity breakdown would keep
the authored separation visible. Connectivity alone does not identify
meaningful detachable parts. UNKNOWN here are visible counts in a particular
pose, movable assembly semantics and final interactive slider results.