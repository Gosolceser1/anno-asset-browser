# Questions to Binary Ninja

`tools/dev/bn.exe` asks the open Binary Ninja about the exes of this project. Everything here is Rust; there are no
Python scripts any more. It works on `tools/Anno1800.exe` and `tools/Anno117.exe` and the databases made from them, and
refuses every other file (AGENTS.md, section 7).

What needs only the exe, asks `tools/dev/anno_research.exe` (first `both about <name>`, then text, refs, field, floats,
readers, storers, writers, slots, tag, schema, pattern, number, class, twin and more): it is faster, needs no Binary Ninja and no memory. Use `bn.exe` for what the analysis
knows: Pseudo Rust, values, callers, names, tables.

## How it works

| Part | Where | What it does |
| --- | --- | --- |
| `rust/binja-host` | `%APPDATA%\Binary Ninja\plugins\anno_binja_host.dll` | loaded by Binary Ninja at its start; keeps the list of open files and hands on the jobs |
| `rust/binja` (library) | `tools/dev/binja/anno_binja.dll` | the questions; loaded again whenever the file changed, so a new question needs no new start |
| `rust/binja` (program) | `tools/dev/bn.exe` | puts a job in `%TEMP%\anno-rda-extract\bn\waiting` and shows the answer |

Binary Ninja Personal answers only inside its own window, so a plugin has to be there. The plugin sees files that are
opened after it was loaded. The declarations (`rust/binja/src/core.rs`) belong to interface 187 of Binary Ninja 6.0;
after an update of Binary Ninja the plugin is not loaded until they are checked again: sizes in the test
`records_are_as_large_as_binary_ninjas`, numbers against its `python/binaryninja/enums.py`.

Build and install (Binary Ninja may stay open; only a change of `binja-host` needs a new start):

```powershell
cargo build --release --offline -j2 -p anno_binja -p anno_binja_host
```

Nothing built holds a folder of the PC that built it. `bn.exe` lies in `tools/dev` and tells with each question that the
exes are in the folder above; the plugin refuses a question about any other folder than its own. The plugin loads the questions from the folder that one line of text beside it names; without
that text it says so in the answer. Where the download was unpacked, in the folder that holds `tools` (then start Binary
Ninja anew):

```powershell
Copy-Item tools\dev\binja\anno_binja_host.dll "$env:APPDATA\Binary Ninja\plugins"
```

```powershell
Set-Content "$env:APPDATA\Binary Ninja\plugins\anno_binja_host.txt" "$PWD\tools" -Encoding utf8
```

## Retrying an answer

checks (Codex desktop, Astra, Extra High), 2027-01-01. Client change in `6515ebb2`.
If a successful answer cannot be written to the output file or console, the client
keeps it and prints its ID. Choose a writable destination and use the reported ID.

```powershell
$answerId = Read-Host 'Answer ID'
tools\dev\bn.exe "out=$env:TEMP\calls-$answerId.txt" answer $answerId
```

Successful delivery removes the queued answer. A server error is reported and consumed.
The retry only retrieves an existing answer and does not submit the question again.

## Use

```powershell
tools\dev\bn.exe status
tools\dev\bn.exe game=1800 text 0x140ed75d0
tools\dev\bn.exe game=1800 out=work\calls.txt background args 0x141c59440
```

`bn.exe help` lists all questions with their options. Work order for a finding: `text` in Pseudo Rust to understand it,
`value` and `args` to follow values, `text level=disasm` as the proof.

- Several chats share one Binary Ninja. Short questions run one after the other; `background` ones beside them. Each
  one shows in Binary Ninja's status bar and can be stopped there.
- `text ADDRESS` gives the whole function as the window shows it, in Pseudo Rust with the types of the variables and the casts
  (`as *mut u64`: how wide a value is; since 2026-12-26). `out=FILE` before the question writes it into a file.
- What asks `in=all` runs in the background by itself (since 2026-12-26): 117,783 functions of Anno 117 take minutes.
- A question about many functions needs `in=SPANS`, or `all` on purpose. Binary Ninja keeps what it makes for each
  function: `find`, `together` and `switch` only read bytes, but `field`, `flag` and other levels of text fill the
  memory. They stop by themselves below 3 GB of free memory. Find the places with `anno_research.exe field` first.
- What changes a database only says what it would do; `apply` does it. Each change is one step in the history. It refuses
  while there are unsaved changes, because another one may be at work. `save` gives up before the memory runs out.
- Types hold proven fields only, each with its instruction: `types/anno1800_engine.h`. The name of the header begins with
  the game, and a header is refused for the other one.

## Tried inside Binary Ninja (2026-12-27, Anno 117, only reading)

- An answer came from `status`, `sections`, `text` (Pseudo Rust and `level=disasm`), `refs`, `callers`, `callees`, `args`, `value`, `table`, `texts`, `find`,
  `together`, `switch`, `field`, `strings`, `names`. Beside `anno_research.exe`: `refs 0x142618250` gives the same five calls, `switch 31` finds the
  comparison at 0x1424b5e0d that stands in the bytes. The other answers were not compared with a second source; `field` was asked for one that is not there.
- Time: under a second for one function; `strings` with `exact=1` 7 seconds, `names` 15, the first `text` 8.
- NOT tried: Anno 1800 (not open), `flag`, `typed`, `through`, `classes`, `pointers`, `functions`, and all that changes a database (`name`, `types`, `label`, `set`, `save`).

## Saving a database: what costs memory and space (2026-12-26)

**Save only when the analysis is through (state Idle).** Two saves of the new Anno 117 analysis were started while it
still ran (state Analyze). Each took more than 100 GB and ended in a crash: 111 GB on 2026-12-25 at 18:18, 115 GB on
2026-12-26 at 8:55 (from 35 GB in three minutes), both in `binaryninjacore.dll` at offset `0xb17faf` (Windows event
log). Nothing usable was left behind.

The two old databases were saved without trouble. Read as SQLite files, only to look:

| | `Anno117.exe..bndb` (older build) | `Anno1800.exe.bndb` |
| --- | --- | --- |
| Size | 2.05 GB | 5.13 GB |
| State at the first save | Idle, first analysis complete | Idle, first analysis complete |
| `analysis.mode`, limits, linear and pointer sweep | full, defaults, both on | full, defaults, both on |
| Functions (two entries for each in a snapshot) | about 232,000 | about 359,000 |
| Snapshots with a full list of the functions | 7 | 33 |
| What the functions and tables say (`snapshot_field_chunks`) | 1,131 MB | 1,896 MB |
| Names and hashes of these lists (`snapshot_data_fields`) | 185 MB | 1,344 MB |
| The exe itself (`file_data`) | 277 MB | 326 MB |
| `analysis_cache` | 131 MB | 137 MB |
| Undo | 0.1 MB | 53 MB |

- PROVEN by these files: the settings were those that we use now (also `analysis.limits.stringSearch` 4,194,304), so no
  setting made our save so large. A finished analysis of this size makes a file of a few GB.
- INFERRED: the running analysis is the cause. It is the one difference that was found, but only four saves are known
  and the old Anno 117 is another build. What Binary Ninja holds in memory during a save is UNKNOWN.
- Every snapshot lists all functions again: that, not the undo steps, makes a file grow. For 1800 it is a quarter of it.

What its own documentation says (installed with it, `docs/guide/`):

- `settings.html`: `analysis.database.purgeSnapshots` keeps only the current snapshot in a save and
  `analysis.database.purgeUndoHistory` drops the undo history; both are off. They make a smaller file. That they save
  memory in a first save, which has neither, is not said.
- `index.html`: "Save As" writes a new file with the current state only, and is usually faster than the save with options.
- `troubleshooting.html`: an `analysis.mode` below full leaves out the full decompilation of every function, and a smaller
  `analysis.limits.cacheSize` (256 functions) needs less memory. `settings.html`: `cacheCeilingFactor` (2) is by how much
  the cache may grow over that during the analysis, `workerThreadCount` (11 here) how many functions are worked on at once.
- `settings.html`: `analysis.initialAnalysisHold` holds the analysis when a file is opened.

So, in this order: wait for Idle; stop all other work; save once, to a new file; watch the reserved memory of the process
and not only the free memory. If the analysis never comes to Idle, `analysis.mode` below full is the setting to try.
Whether `text` still gives Pseudo Rust for single functions then was not tried.

## A saved database read as a file (2026-12-27, Anno 117)

Read with `tools/dev/anno_research.exe 117 database`, never with Binary Ninja running; the source is `database.rs`, `known.rs`,
`states.rs` and `carried.rs` in `rust/research/src`. All of this is PROVEN by reading `tools/Anno117.exe.bndb` (11 GB, saved by
the user after the linear sweep) unless it says otherwise.

**The layout.** A `.bndb` is an SQLite 3 file (pages of 4,096 bytes, application id `0x56333500`).

| Table | What it holds |
| --- | --- |
| `snapshot` | the saved states; ours has 39 |
| `snapshot_data`, `snapshot_data_fields(data_id, field_name, field_hash)` | for each state the names of its fields and the hash of each field's text |
| `snapshot_fields(hash, chunk_id, chunk_offset)` | where the text of a hash lies |
| `snapshot_field_chunks(id, hash, contents)` | the texts |
| `analysis_cache(id, chunk)` | what the analysis worked out of the code: blocks, calls, references |
| `file_data`, `file_contents`, `file_section` | the exe itself |
| `global`, `undo` | settings of the file, undo steps |

- A field's name is a number of four bytes, `length | 0x80000000`, then the name.
- A chunk begins with a number of four bytes. High bit set: the rest is plain text of that many bytes. Else it is the size
  after unpacking, and the rest is packed with LZF.
- A text of more than 512 MB is cut into pieces of 512 MB, each a chunk of its own; `chunk_offset` is where the piece
  lies in the whole text. (First read as something else; a reader that takes one chunk for the text gets the head only.)
- How the 16 bytes of a hash are made from the text is NOT identified.
- Each function has two fields: `PE/func_windows-x86_64_<place in the exe, hex>/analysis` (JSON with 23 keys; it ends
  in `"skipped":true}` when Binary Ninja gave the analysis of that function up) and `.../data`. The lists are fields too:
  `PE/functions`, `PE/symbols`, `PE/auto_symbols`, `PE/auto_data_vars` and others.
- The cache is one chunk (147 MB packed, 388,566,706 bytes). Four bytes, then entries: name length (two bytes), name,
  value length (four bytes), value; a value is plain or packed like a chunk. Three single entries (`build`, `snapshot`,
  `version_string`) and nine for each of the 366,294 functions, named like the fields:

| Entry | Records |
| --- | --- |
| `basic_block_info` | 24 bytes a block: first address, address behind it, number of ways out |
| `basic_block_edges` | pairs of four-byte numbers: kind of the way out (0 always, 1 if not, 2 if so, as Binary Ninja's `BranchType`), number of the block it leads to |
| `direct_refs` | 24 bytes: 0, from, to. Jumps and calls: 5,912,776 |
| `indirect_refs` | the same layout. Every other address an instruction works with, also one that a register carries from an earlier instruction: 3,935,657 |
| `callSites` | 32 bytes: 0, address of the call, 8 or 0, target (0: not known). 44,635 entries have another size: layout not fully known |
| `indirect_struct_refs`, `type_field_refs_v2`, `type_refs` | not read |
| `analysis` | small JSON: architectures, qualified names, list of types |

**Why ours cannot be opened with 32 GB.** `anno_research.exe 117 database weight` tells it in a minute:

| | Fields | In the file | As text |
| --- | --- | --- | --- |
| The state in use (39) | 732,665 | 4.69 GB | 73.83 GB |
| of it: 313,365 functions of the main code (`.rodata`) | | | 9.17 GB |
| of it: 52,929 functions of the protected code (`.code`) | | | 63.61 GB |
| of it: 77 lists | | | 1.05 GB |
| Texts that only older states use | 216,122 of 653,013 | 3.30 GB | |

36 functions have 16 MB of text or more. 16 of them are marked as given up, and those 16 alone are 58.31 GB: the linear sweep
took protected bytes for code, and each such "function" has a list of millions of variables (`auto_vars.list`). So the older
states make the file large, but the 16 make the opening heavy: Binary Ninja has to unpack the texts of the state in use.

**What was tried** (copies; the original stays as it is):

| File | What is in it | Result |
| --- | --- | --- |
| `tools/Anno117_newest_state.bndb`, 5.78 GB | only state 39 | did NOT open: at 74 % of the loading 30.3 of 31.6 GB were in use and the PC stood still (user, 13:00) |
| `tools/Anno117_slim.bndb`, 2.20 GB | state 39 with the variable lists of the 16 given-up functions emptied: 15.64 GB of text; every other text and table the same, byte for byte | NOT KNOWN: not tried in Binary Ninja yet. The hashes of the 16 new texts are made up |

For the next save: `analysis.database.purgeSnapshots` keeps only the state in use (from Binary Ninja's own documentation, see
above; not tried). It does not take the 16 heavy functions away.

**What our searches take from it.** `anno_research.exe 117 database` writes two files beside the exe:

- `Anno117.exe.known`: where the 367,114 functions begin and the 5,242 names that Binary Ninja did not make up. `short` and
  `code` show them.
- `Anno117.exe.carried`: 143,224 uses of 60,402 addresses outside a function that no instruction of that function names (9,802 of the addresses in the main code, 1,997 in `.00cfg`, 3,692 in `.impdata`, 44,673 in the protected `.code`). `refs <address>` lists them as `carried` lines behind its own, and `about` counts them. They are leads from Binary Ninja's analysis: confirm each with `code`. Reading the database and writing both files took 7 seconds.

Measured against our own search for references (`refs`), to see what the database adds: for two constants ours found 101
and 59 places, the database 93 and 58; a search over the bytes misses nothing that an instruction names. What it cannot see
is an address that no instruction names: a function takes the address of a table and works with the table plus 0x20. Counted
over the main code, for pairs of a function and an address outside it:

| The address lies in | Pairs | No instruction of the function names it |
| --- | --- | --- |
| the main code | 1,136,475 | 8,769 (0.8 %) |
| constants and tables (`.00cfg`) | 417,248 | 1,467 (0.4 %) |
| globals (`.impdata`) | 217,205 | 24,518 (11.3 %) |
| the protected code (`.code`) | 30,463 | 9,172 (30.1 %) |

So the gain is with globals, and `refs` adds those lines marked `carried`. They are leads (section 2 of `AGENTS.md`): Binary
Ninja's data flow says that the instruction works with the address; what it does there is read in the code.

Not in the database: decompiled code (Pseudo Rust is made when one looks) and anything of Anno 1800 (it has no database here).

## What became of the old scripts

The scripts of the old project were written anew here; that project was not changed.

| Old scripts | Now |
| --- | --- |
| status, views, where, hello, bv_modified | `status`, `views` |
| goto, decompile, disasm, dump_*, func_*, decompile_list, disasm_around | `show`, `text` with `level=`, `find=`, `around=` |
| query, xrefs, code_refs_to, global_ptr_users, import_callers, const_flow_users | `refs` |
| pointers_to | `pointers` |
| caller_tree, callee_closure | `callers`, `callees` with `depth=` |
| callargs | `args` |
| reg_base_trace | `value` |
| field_flow, field_writers, disp_*, byte_* | `field` (with `writes=1`: source and conditions), `anno_research field` |
| flag_setters, flag_or_sites | `flag` |
| functions_with_offsets, paired_field_writes | `together` |
| type_field_users | `typed` |
| match_insns, _mine_*, scan_* over instructions | `find` |
| jump_table_switch, find_type_switch | `switch` |
| string_*, material_fields, magic_strings_preview | `strings`, `texts` |
| names_*, name_*, symbol_at | `names`, `refs` |
| vtables_of, vtable_scan, class_*, ctor_* | `table`, `tables`, `classes` |
| class_calls, vcall_potential | `through` |
| export_functions, range_corpus | `functions` |
| section_*, sections117, db_gaps, skipped | `sections`, `count`, `skipped` |
| settings_get, settings_set | `settings`, `set` |
| save_guarded | `save` |
| apply_checked_names, apply_lua_bindings, fix_wrong_names | `name FILE` |
| names_from_strings, apply_vtable_names | `name-from-texts`, `name-from-classes` |
| apply_types | `types FILE` |
| fix_section_label, release_analysis_hold | `label`, `continue` |

Not written anew, with the reason:

- `ttd/*` (recordings of a running game): they need the calls of Binary Ninja's debugger, which are not declared in
  `core.rs` yet. OPEN.
- `apply_class_type` (the type of a table as the first field of a structure): OPEN; `through` answers the same question
  without a type.
- `compare_build`, `warp_guids`, `warp_compare`: compare with another build or the other game's database; only the
  current exes may be used, and one is open at a time.
- `com_guid_preview`, `apply_com_renderer`, `classypp_run`, `plugin_commands`, `run_commands`, `list_extensions`,
  `install_extensions`: drive plugins of others, which are Python.
- `render_package`, `probe_image`, `cross_108`, `const_refs` and the rest of `annore/bn`: single investigations with typed
  addresses, or ways around the free version of Binary Ninja (key strokes, MCP loops).

## How far Pseudo Rust can be trusted

Tested on 2026-12-25 with 400 random functions of the database of the **older** Anno 117 build:

- Bytes: no block differs from the exe. Line addresses: 4 of 21,726 are not an instruction of their function.
- The address of a line is where its statement counts, not always the instruction that reads the field: with one field
  offset in the line, that instruction itself has it in 1,186 of 1,910 cases. Take addresses from the disassembly.
- Code was missing where a section that the game writes to was labelled as code: globals were read as the 0 of the file
  (`*(u64*)0`), and the branches behind them were gone. `sections` marks such a label with WRONG LABEL and `label`
  corrects it.

## Rules in full (moved here from AGENTS.md, section 7, on 2026-12-26)

- **Binary Ninja works on the exes of this project only (user rule, 2026-12-25): `tools\Anno1800.exe` and
  `tools\Anno117.exe`**, the same files as the installed games (gone from `tools` since
  2026-12-26: nobody copies them back; `anno_research` then reads the installed game's exe, `dumpbin` gets its path), and on the databases made from them,
  `tools\Anno1800.exe.bndb` and `tools\Anno117.exe.bndb`. The one of Anno 1800 is a copy of the saved database of
  `IslandEditor-Old` (user's wish, 2026-12-26; both exes are byte for byte the same): names, comments and types in it that
  an agent gave are leads, not proof. An older database of Anno 117 (`tools\Anno117.exe..bndb`, two dots) lay beside it for some hours
  on 2026-12-26 and is gone again: addresses that came from it are of an older build and none of them is right for
  `tools\Anno117.exe`, look them up again with `anno_research`. Ours does not exist yet. A save by hand during its first analysis took more than 107 GB of memory on 2026-12-26 and Binary Ninja
  crashed: nobody saves without the user's word, and then with all other work stopped. Nothing else of
  `IslandEditor-Old` or `anno-rda-dev` is opened, asked or copied. An address of Anno 117 in older docs can be one of the
  older build: look the code up again in `tools\Anno117.exe` before you use it.
- Binary Ninja must be running with your game open before any exe tracing. If it is not, start it with the database, or
  with the exe while there is no database yet, as in
  `& "C:\Program Files\Vector35\BinaryNinja\binaryninja.exe" "C:\Users\vadim\Desktop\anno-rda-extract\tools\Anno1800.exe"`
  (dismiss a welcome dialog yourself with computer use if one appears). Open one game at a time: two do not fit into
  memory. Wait until the MCP lists the view, then select it (`bn_binary_view_list` -> `bn_binary_view_set_active`) and
  check that its path is in this project's `tools`. A first analysis takes long; only one agent runs it, with a watch
  on the free memory.
- Binary Ninja is **Personal 6.0**. It answers only inside its own window, so our Rust plugin runs there and
  `tools/dev/bn.exe` asks it (`bn.exe help` lists the questions). How-to: `tools/dev/binja/README.md` (read it before
  Binary Ninja work). The rules:
  - Name the game: `bn.exe game=117 ...` or `game=1800`. Files outside this project's `tools` are refused.
  - Always these tools, no manual searches in its window (user rule, 2026-12-25).
  - What needs only the exe asks `tools/dev/anno_research.exe`: faster, and without Binary Ninja's memory. `anno_research.exe <game> code <address>`
    shows a whole function with its bytes, texts, numbers and callers. While Binary
    Ninja is busy, `dumpbin /disasm:nobytes /range:0x...,0x... tools/Anno117.exe` (Visual Studio Build Tools) shows the
    instructions of a function in a moment.
  - Look a name or a function up in `docs/<game>/engine/names/` first (user's wish, 2026-12-25): all names in
    the exe with their address and the functions that use them. Search the files, never read them whole.
  - Pseudo Rust to read (user rule, 2026-12-25: no Pseudo C), `value`, `args` and `field` to follow values,
    `text level=disasm` as proof of offsets and widths.
  - Several agents share one Binary Ninja. Anything longer than about a minute runs as `bn.exe background ...`; the
    answer comes with `bn.exe answer <number>`. A question about all functions fills the memory: name spans.
  - Changes to a database: look first without `apply`, save before and after, one writer at a time, and record what you
    changed. Types hold proven fields only, each with its proving instruction (`tools/dev/binja/types/`).
  - A question that is missing is added in Rust: in `rust/binja` when it needs the analysis, in `rust/research` when it
    needs only the exe. No new Python scripts.
