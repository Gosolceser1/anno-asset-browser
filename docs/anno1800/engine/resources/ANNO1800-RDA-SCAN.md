# Anno 1800: full RDA archive scan (2026-12-02)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Archive layout facts (PROVEN by the scan)](#archive-layout-facts-proven-by-the-scan)
- [Text census](#text-census)
- [Findings](#findings)
- [Migrated findings from Old docs (archive, file.db, container reader, census)](#migrated-findings-from-old-docs-archive-filedb-container-reader-census)
<!-- contents: end -->

Scope: the 34 archives `maindata/data0.rda`..`data33.rda` of the Steam install (89 GB). Tools:
`tools/re-scan/rda/rda_index.py` (directory-only index, seconds) and `tools/re-scan/rda/rda_tag_census.py` (every XML-style tag
of every live text file). Outputs in `work/engine/scan/`: `rda-index.tsv`, `tag-census.tsv`, `skipped.tsv`.

## Archive layout facts (PROVEN by the scan)

- 1,076,562 directory entries. Block flags: 0 plain (459,123), 4 memory-resident (10,458), 8 deleted (606,981).
- Conflicting leads (from Old docs): `file.db` v3 reports 606,849 deleted records and 38 archives (data0..data33 + de_de0, en_us0, fr_fr0, ru_ru0); `file_db_diff` reported 1,048,916 files in 38 archives. This scan counts 606,981 deleted blocks over data0..data33 only; the scopes differ (directory entries vs file.db records), not reconciled. — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:38-49; Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:39; Old docs/tooling/DUAL-GAME-SCRIPTS.md:117-121
- A memory-resident block (flags & 4) keeps 16 bytes (u64 blob packed, u64 blob unpacked) before the block header; the
  directory ends there and the file blob sits before the directory; entry offsets are relative to the blob. Reading
  such a directory without the 16-byte shift cuts 16 bytes off every name (`data8.rda`: `phics/...`).
- The viewer's reader already handles both (`RdaDirectory.cs:89` memory-resident, `RdaFileSystem.cs:76` /
  `RdaMemberReader.cs` skip deleted entries); the fault was only in the first version of the scan tool.

## Text census

26,018 live text files (`.xml .cfg .prp .fxh .fx .rdp .ifo .fc .cdf`; highest archive wins, deleted blocks skipped),
all read (20,744 plain, 5,274 from memory-resident blobs), 11,882 distinct tags.

## Findings

| Item | Result | Consequence |
| --- | --- | --- |
| Source citations | 105 `data/...` paths cited in `src/`; every Anno 1800 one exists except `data/shaders/fx/terrain.fxh` | fixed to `data/shaders/include/terrain.fxh` (TerrainHeightPages.cs, TerrainNormals.cs). Remaining misses are Anno 117 paths, placeholders and `ocean_simulation.fx` (117). |
| `Turbidity` | in no 1800 text file | lake/river turbidity can only come from the binary island documents or the serializer default; text data has no value. |
| `AbsorptionShallow`, `ColorDeep`, `ColorShallow`, `ShallowDepth` | in no 1800 text file | Anno 117 vocabulary; an 1800 read of them never fires. |
| `WaterQuality` | only `<DefaultValue>100` in SeasonFeature asset 25690 (Scenario 02), `assetspc.xml` | supports `cWaterQuality` = 100 / [0x14550dde8] = 1 for that scenario; the general session default stays NOT FOUND. |
| `WindDirection` | 45 in WorldMapConfig 500475 and a MinimapScene text id; 7 ambient documents | world map only; the engine never reads the ambient one (sub_141c70b20). |
| `MaxSH` | 4-float `.rdp` header field in 35 of 307 files, read by the exe into the particle system +0x44 (string 0x14520e078) | DECODED: loader `0x141edac80` (`sub_141cef030`) writes +0x44 after zeroing it; the only `MaxSH` string reference is that loader and no particle code loads the system's +0x44; the shipped `GetSelfOcclusion` (functions_particle.fxh:312) is analytic (effect centre, extents, `cLgtDirection`) and ignores its `tickCoords`, and no particle cbuffer has an SH field. So `MaxSH` (with `T_Occlusion`) is baked data the shipped build never consumes. The viewer now reads it for parity (`WaterfallParticleSystem.MaxSH`) and shows it in Object Info. All 35 files carry Lighting 1 + SelfOcclusion 1; closing tags are `</>`. |
| Water effect tags | 96 tags in the 47 water/waterfall `.cfg/.rdp/.xml` files; all read by the viewer except `MaxSH` and `Sequences` | DECODED `Sequences`: a generic `.cfg` element (4,230 files), engine reader `0x141cc8330` (SequenceID, Looped, Speed, DisableEffects, RestartEffects; already in EngineConfigSchema, and ParticleGate uses SequenceID + TrackElements). All 9 shipped water/waterfall `.cfg` were read (memory-resident blobs included): 4 SEQUENCE blocks, all SequenceID 0, Speed 1, DisableEffects 0. The waterfalls loop (Looped 1, no tracks), so the viewer's always-looping age matches. The only non-looping ones are `splash_bird_vs_fish.cfg` / `splash_fish_vs_fish.cfg` (one track, 0..~1.85 s, played once); they are referenced only from the ambient animal settings in assets.xml (`<SplashFishVsFish>`, 26 references; that key points at the bird file), i.e. the runtime animal simulation, never an island placement, and no viewer run has drawn them. No change needed. |

## Migrated findings from Old docs (archive, file.db, container reader, census)

Merged from the Old docs migration. Labels and src citations are kept as written; LEAD/SUSPECT items are leads to re-confirm in Anno1800.exe and the shipped archives (AGENTS.md 3). Internal contradictions between old docs are kept beside each other where they occur.

<!-- migrated from docs-migration extract batch-07 -->
### maindata census
- maindata: file.db (442,067 live, 5,278 resident), data0..data33.rda (34), de_de0/en_us0/fr_fr0/ru_ru0.rda voice, checksum.db (MD5 of file.db), benchmark.rda (named by boot) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:79-85
- Per-archive table: files/GB/top types/folders for data0..data33 and language archives (e.g. data1 57,000 files .fxo 56,832; data6 83,487 .ctt 29,421; data8 34,177 .rdm 8,307) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:89-128
- Totals: 442,067 files = 436,789 in 38 .rda + 5,278 resident; 80,587,678,611 B uncompressed; .rda on disk 100,006,387,261 B; file.db 589,185,296 B; 117 extensions — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:130-132
- --latest-audit: archives 38, checked 436,789, stale 0, missing 0; --archive-audit: merged 441,372, 695 virtual .a7m members, 0 differences — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:756-760
- Island bundles/_gamedata pages per archive (data6 91/68,802 … data29 1/6); 116 of 301 islands have a page in a later archive than the bundle; no field marks base vs patch — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:761-764
- Island origins: moderate_3rdparty06_01 bundle data21/pages data11; colony03_a01_01 data13; colony03_d_02 data13; colony01_m_06 data24/data24 (patched control case, 417 pages) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:765-767
- Archive scan 2026-11-07: 117 extensions, 121 families, READ 15, NOT RENDER 105, UNKNOWN 1; older "39 archives / NOT RENDER 101" superseded — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:979-982, :1396
- UNKNOWN: data/config/game/2052503.sp 409 B, bytes 8d 01 00 00 00 00 2f 73 57 2f 84 b1…, length prefix 0x18d = 409−12; no .sp/2052503 exe string — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:984-986
- Identified: .rdp 307 (FrameCount/FrameTime particles); .a6cam 1 (meta_background_camera.a6cam); .g 1 (grammar TCD; tcd.g); .bin 17 (15×512 B street masks, infotips export.bin 1.98 MB FileDB-like `04 00 00 00 01 80 00 00` **[Job 186, confirmed 2026-12-29: FileDB dialect A (records `{u32 size,u16 id,u16 0}` padded to 8, 24-byte footer −3, two u32-count name tables); first record size 4 id 0x8001 InfoTipCount = 993; see ANNO1800-ARCHIVE-FILEDB-MAP.md "Job 186".]**, lang.lm.bin 29.2 MB speech model) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:987-991
- (none)-extension by directory: ui/studio/generated 6,357, script 56, config/defaultstamp 16, sound/stt 7, config/http 3 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:992-993
- Lone binary siblings: .brp 3,424 (3,398 with .prp, 26 without — list incl. rock_coast_01..03; rock_coast_01.brp only Prop/ProbeGrid); .bfg 7,885 (7,848 with .cfg, 37 without) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:994-1001
- --verify-all: 442,067 ok, 0 failed, 80,587,678,611 B — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:950-952
- File classes 2026-11-02 (asset xml 8 files 515 MB; material sets 19; graphics .cfg 3,360 / .rdm 10,104 / .bfg 3,315 / .ifo 4,366; .tmc 26,339 2.5 GB; .ctt 52,547 3.4 GB; .dds 160,374 37 GB; shaders 57,000; sound 71,259) — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1025-1030
- --read-all: 442,067 files, 8 failures (7 HTML + noisedict); DDS 160,374; FileDB 95,662 + 695 nested; RIFF:WAVE 71,000; CTT 52,547; PseudoXML 24,643; RDM 23,790; PHX 6,357; Unknown 123 in 68 magics — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1119-1123
- RdaConsole list --all: 441,373 files, 115 extensions + 6,439 extension-less (count differs from 442,067 / 117 elsewhere) — [CONFIRMED (data); contradiction recorded] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1059

<!-- migrated from docs-migration extract batch-09 -->

### RDA archive names applied in the 1800 database
- `0x140076d80` `rda_header_read`: `(*(*arg1+0x18))(arg2, &arg1[0x13], 0x318) == 0x318`, compares `"Resource File V2.2"`; on success `arg1[0x80] = arg1[0x75]` (flag at 0x80; 117 uses 0x7d) — [PROVEN] — src: 07:4705
- `0x14007fd40` `rda_header_write`: `memset` 0x318 (792) bytes then `lea r9,[data_145050360]` magic — [PROVEN] — src: 07:4706
- `0x145050360` `rda_magic_v22` bytes = `Resource File V2.2` — [PROVEN] — src: 07:4707
- `0x140076ea0` `rda_read_descriptor`: `0x140076ee2 mov r8d,0x20`, `0x140076eeb call qword [rax+0x18]` with `rdx = this+0x3c0`; next position from `[+0x3d8]` (record +0x18) — [PROVEN] — src: 07:4708
- `0x14007e480` contains `strncmp(buf,"Resource File V2.2",n)` guarded by `cmp rbx,0x104`; reaches `rdsdk::CCryptUtils::SignResourceFile`; direction (open vs save) not established; caller chain `0x1400e0db0` (CheckFileIntegrity) -> `0x1400813a0` (mount) -> `0x140080500` -> `0x14007e480` is a hypothesis — [UNKNOWN / INFERRED] — src: 07:4712-4716, 07:4737-4740
- `0x145050360` has 3 references: `lea 0x140076df8` (in reader), `lea 0x14007e8fb` (in `0x14007e480`), `lea 0x140080124` (in writer), via `tools\annore\pe_refs.py` (REX 8D/8B modrm disp32 decode) — [PROVEN] — src: 07:4746-4753
- CONFLICTING (vs `0x145050360` above): Binary Ninja shows `data_1454a0f58` holding bytes `52 65 73 6f ...` = `Resource File V2.2` with three references in the reference pane, while `bn_data_xrefs_to` returns 0 rows and `bn_symbol_list_at` no symbol for `0x1454A0F58` (differs from the documented magic address 0x145050360; database/version mismatch to resolve) — [LEAD (old doc, unconfirmed)] — src: Old docs/tooling/BINJA-KEYBINDINGS.md:74-76,139
- Archive-class vtable `0x145050388` (stored by constructor `0x140076290`), `+0x18` = read, `+0x48` = signing — [LEAD (reported, not re-verified)] — src: 07:4727-4728
- Tool caveat: `tools\annore\pe_vtable.py` can dump `.pdata` as if a vtable (e.g. `(0x19a56af4 − 0x19a52000)/12 = 1599` = RUNTIME_FUNCTION entry); 12-byte `{Begin,End,UnwindInfo}` stride = `.pdata` — [PROVEN] — src: 07:4720-4725
- `maindata` = 93.7 GB in 38 `.rda` files with per-block compression — [MEASURED] — src: 07:4531-4532
- `.a7t` is RDA v2.2 — [MEASURED] — src: 07:2542

<!-- migrated from docs-migration extract batch-11 -->

### Archive census facts
- data/shaders/fx/terrain_baking.fx in archive 1 at offset 9,203,522,875 (42,828 B); 156 shader sources (89 .fx + 67 .fxh) under data/shaders — [PROVEN data] — src: T10:560-563, V11:592, V11:857-858
- 301 .a7m (unique stems); 93 .a7t maps (22.4-74.2 MB, 3.8 GB); 154 entries under data/config/engine/ (1,039,041 B); material sets 20 files — [PROVEN data] — src: T10:253-269, T10:365-368
- Tint pages 69,658 .dds (L0-L6); .ctt 52,547; .tmc 26,339 (3,501 with geometry) — [PROVEN data] — src: T10:1217, T10:1453, T10:1463-1466, T10:1479
- prop_sets.xml in 9 archives (data0 21,864 B ... data25 61,715 B, highest order resolved) — [PROVEN data] — src: V11:117-118
- 116 extracted ambientsettings documents (3 with <GrassTint>); 89 ambient documents with <CloudShadowParams> — [PROVEN data] — src: V11:904, V11:1001

<!-- migrated from docs-migration extract batch-17 -->
### RDA container reader (AGENT-ARCHIVE)
- Exe 430,808,600 B, image base 0x140000000; names Rda_ReadHeader/CArchive_ReadDirectory/FileDb_* were project annotations re-verified on bytes — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/AGENT-ARCHIVE.md:8-12
- Ground truth: maindata/data0.rda 228,816,703 B (5,640 entries), maindata/file.db 589,185,296 B (FileDB V1); .a7t files are RDA V2.2; .a7tinfo FileDB V2 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AGENT-ARCHIVE.md:14-20
- CArchive_Mount 14007f5f0 (opens via FUN_140092650, temp CArchive FUN_14007c8d0, ReadDirectory, recurses nested); CArchive_MountEx 14007f870 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:34-35
- boot_load_filedb_and_config 1400e0db0: "maindata/file.db" @1450551f8 (ref 1400e0e0d), "maindata/checksum.db" @1450551c8, "maindata/benchmark.rda" @1450552e0 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:36
- FUN_14007fd40 open path + rda probe (stream FUN_140076290, open FUN_14007ee90, "Resource File V2.2" @145050360 ref 140080124) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:37
- Rda_ReadHeader 140076d80 reads 0x318 B to obj+0x98, compares "Resource File V2.2" (FUN_14004e8b0), cursor obj+0x400 = header+0x310 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:38,51-53
- Rda_NextBlock 140076ea0: 32-byte descriptor, next = desc+0x18, ends when cursor == stream size; obj fields +0x3c0 flags/+0x3c4 count/+0x3c8 csize/+0x3d0 usize/+0x3d8 next — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:39,77-78
- Rda_LoadBlock 140076f80: seek tell()-0x20-csize (-0x10 more if flags&4); stream vtable +0x28 tell, +0x20 seek, +0x18 read; block data stored immediately BEFORE descriptor — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:40,80-85
- CArchive_ReadDirectory 14007e480: nested-archive recursion 14007e8fb, PathTrie_Insert per 0x230-byte record; nested case when (blockFlags&0xf)==0 && entry+0x208!=0 reads 0x104 B and compares V2.2 (FUN_1443f7b00) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:41,101-106
- CFileIO_Open 1400757a0 -> FUN_14007ee90 -> FUN_1400758d0 -> FUN_14007c430 (CreateFileW-style, DAT_144ec94f0), optional file map — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:42
- Header 0x318: +0x000 char[0x104] version; +0x104..+0x30F zero (UNKNOWN); +0x310 u64 first descriptor offset; data0.rda[0x310]=0x09155E5F — [PROVEN layout; +0x104 UNKNOWN] — src: Old docs/.../testings/AGENT-ARCHIVE.md:46-53,415-417
- Exactly one "Resource File" string in exe (file offset 0x504F960 = 145050360, .rdata RVA-offset diff 0xA00); no "Resource File V3"/"V2.0" — build cannot read/write V3 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:55-58
- Block descriptor 32 B: +0 u32 flags (bit0 zlib, bit1 XOR, bit2 16-byte prefix), +4 u32 entryCount (0x230 entries), +8 u64 csize, +0x10 u64 usize, +0x18 u64 next (== file size terminates); data0.rda chain of 3 descriptors (294/498/4848 entries) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:62-78
- Entry record 0x230: +0x000 wchar[0x104] path UTF-16; +0x208 u64 data offset; +0x210 u64 csize; +0x218 u64 usize; +0x220 u64 mtime (unix s); +0x228/+0x22c u32 zero (UNKNOWN, no reader) — [PROVEN per old doc; tail UNKNOWN] — src: Old docs/.../testings/AGENT-ARCHIVE.md:89-103,418-419
- XOR obfuscation flags&2: FUN_14006ba80, seed FUN_1443f7ad8(0x71c71c71), generator FUN_1443f7aac, u16 ^= gen() over csize>>1; srand/rand identification INFERRED; untested on shipped data — [INFERRED] — src: Old docs/.../testings/AGENT-ARCHIVE.md:111-115,351
- zlib flags&1: FUN_140093560 -> FUN_140166520 (z_stream 0x1bf0, init FUN_1401676c0, loop FUN_140167a80); strings "bad zlib header" @1452a2140, "zlib corrupt" @1452a2160, "ZLib decompression Failed" @144f66340 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:116-118,350
- Block handed to FUN_140091830 (0x70-byte object, vtable PTR__guard_check_icall_145050ad8) — memory-stream wrapper INFERRED — [INFERRED] — src: Old docs/.../testings/AGENT-ARCHIVE.md:120-122
- .a7t is an RDA: one entry gamedata.data pos 792 (moderate_c_01: csize 7,886,840 usize 41,724,553 zlib; colony01_m_01: 138,257/31,339,861); .a7tinfo is bare FileDB V2 (830 B) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:124-131
- No RDA writer in exe: V2.2 literal has 3 code refs all read paths (140076df8, 14007e8fb, 140080124); rdsdk::CZipArchive::Save @145053038/Open @145053110/ExtractFile @145053170, CInOutBinary::WriteToFile @145050e68, CCryptUtils::SignResourceFile @14504e0c0 (FUN_14006bae0, "an't write to the resource file" @14504e139 ref 14006bbec) — signing not packing — [NOT PRESENT per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:135-154,411-414
- Per-entry single-file zlib wrapper not isolated (open path FUN_14007ee90->FUN_1400758d0->FUN_14007c430 doesn't decompress) — [UNKNOWN] — src: Old docs/.../testings/AGENT-ARCHIVE.md:353,419-422
- No LZ4/Oodle/Snappy/ZSTD (snappy @144f65448 unrelated) — [NOT PRESENT per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:356-357
- .a7te not inspected — [UNKNOWN] — src: Old docs/.../testings/AGENT-ARCHIVE.md:427-428

<!-- migrated from docs-migration extract batch-18 -->
### Index census (2026-11-02)
- 442,067 files, all readable, 80,587,678,611 bytes; top extensions .dds 160,374, .bk2 90, .fxo 56,832, .data 695, .wem 70,997, .ctt 52,547, .tmc 26,339, .rdm 23,790, .xml 415, .png 979, .a7m 301, .bfg 7,885, .cfg 7,927, .a7t 93, .fc 2,017, .rdp 307, .ifo 10,206, .brp 3,424, .prp 3,405, .ani 30, .fx 89, .fxh 67, .a7minfo 301, .a7tinfo 93, .a7te 93, .a7me 258, .fxb 12, .a6cam 1, .portraitcam* (full table in source) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/index-verify.md:8
### Archive scan 2026-11-07
- 38 .rda (100,006,387,261 B on disk) + file.db (589,185,296 B, 5,278 resident records); 442,067 records, 80,587,678,611 uncompressed B; 117 extensions / 121 families; READ 15, NOT RENDER 105, UNKNOWN 1; 695 container members (301 rd3d.data + 394 gamedata.data); 258 island folders, 301 .a7minfo — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:343
- Only UNKNOWN: data/config/game/2052503.sp (409 B, length-prefixed 0x18d blob, no magic; no .sp string in Anno1800.exe) in data0.rda (5,384 files) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:376
- (none) family by directory: data/ui/studio/generated 6,357; data/script 56; data/config/defaultstamp 16; data/sound/stt 7; data/config/http 3 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:404
- Island folder layouts include dlc11/scenario03/sessions/islands/pool/<island>, sessions/islands/campaign/moderate/chapter01, campaign/colony01/chapter03, dlc12/scenario04/sessions/islands/colony01/... — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:437
- CSV outputs referenced: research/anno1800/old-docs/audit/ARCHIVE-FILES-2026-11-07.csv, ISLAND-FILES-2026-11-07.csv, XML-AUDIT-ALL-2026-11-07.csv (if copied) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:335
### Install identity
- file.db v3 live=442,067 deleted=606,849 resident=5,278 buffers=4 archives=38; md5(file.db) 4e72cc883480ea26b719089537dd6981; checksum.db verified salt=5443083368c9be33b50e3fdb3a8fa287 expected=computed=5c95022cd1c0dc28055f03187bc14774; 301 *.a7m with unique stems; .a7m nested archive members addressed as <path>.a7m|rd3d.data — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/AUDIT-MATERIALS.md:23

<!-- migrated from docs-migration extract batch-19 -->
### Reader performance facts
- 1800 file.db 589 MB, md5 4e72cc883480ea26b719089537dd6981; 117 file_h.db md5 1166739437647760a2cfba312cbc1693 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-READER-SPEED-2026-11-07.md:22,81-82
- Resident RDA blocks: each island's resident reads came from one block; previously each read decoded the whole block again (~11-15 ms per redundant decode) — [SUSPECT (capture/measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-READER-SPEED-2026-11-07.md:128-147
- Timings (HashOf 1,541 ms; lazy MD5 −1,296 ms; assets.xml parse ~1.4 s dominated by tokenizing) — [SUSPECT (measured)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HANDOFF-DEEPSEEK-READER-SPEED-2026-11-07.md:20-27,63-79,105-126
### Shared pool families (index census)
- Per extension (files / outside island folders): .dds 160,374/93,885; .wem 70,997; .fxo 56,832 (data/shaders/cache/<hash>_<hash>_<hash>.fxo); .ctt 52,547/3,100; .tmc 26,339/1,538; .rdm 23,790; .ifo 10,206 (<Info> BoundingBox/Position/Rotation); .cfg 7,927; .bfg 7,885 (binary geometry blob beside buildings/units); .brp 3,424 (FileDB prop descriptor); .prp 3,405; .py 2,185; .pyc 2,151; .fc 2,017 (<DummyRoot><Groups> XML beside ornamental buildings); .png 979/118; .json 864; .data 695/322 (.a7m members rd3d.data/gamedata.data); .xml 415; .rdp 307 (particle/effect definition); .a7m 301/155; .a7minfo 301/155; .a7me 258/154 (<AnnoEditorLevel> FileVersion, Dimensions, grid); .txt 242; .dectest 143 — [PROVEN (index census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:171-196
- Island page samples: data/dlc12/scenario04/sessions/islands/colony01/hub_island_01/_gamedata/hub_island_01/normalmaps/0/2x7.ctt and .../meshes/0/0x0.tmc; .a7m path pattern data/dlc01/sessions/islands/pool/<name>/<name>.a7m|gamedata.data — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ISLAND-REFS-2026-11-07.md:176-177,189,192

<!-- migrated from docs-migration extract batch-20 -->
### Archive census (2026-11-07)
- 442,067 files, 80,587,678,611 B, 0 duplicated paths (gameindex: distinct 442,067) — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:18,22
- 38 .rda archives plus 5,278 files stored inside file.db (flag 4, "resident"): .ifo 2,910, .cfg 1,866, .fc 497, .bfg 5. The tool's earlier "39 archives" counted the resident pseudo-archive (-1) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:19,29-31,137
- 117 extension families. The suffix-less (none) bucket of 6,439 files splits as data/ui/studio 6,357, data/script/lib 56, data/config/defaultstamp 16, data/sound/stt 7, data/config/http 3 — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:20,34-36,138
- 301 .a7minfo in 258 folders. All 394 .a7m/.a7t open; only two member names exist: gamedata.data 394 (301 + 93) and rd3d.data 301. Census of 695 .data entries — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:23-24,51-52
- Same-stem sibling counts: .brp 3,424 / 3,398 / 26; .bfg 7,885 / 7,848 / 37 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:86-87
- Under sessions/maps/: 92 .a7t, 92 .a7te, 92 .a7tinfo, 92 gamedata.data, 0 rd3d.data. The 93rd set is _benchmark/template/benchmark_session.* — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:22-24,295-296
- Sample sizes: moderate_ll_01.a7t is 209,537 B (member 47,467,930 B uncompressed, 208,669 stored, offset 792); .a7te 29,182 B; .a7tinfo 1,300 B — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:48-53
- 0 _fusedprop files in maindata (the 37 _cluster hits are unrelated ornaments). Distance clusters are built at run time by distance_cluster_atlas_packer.fx:30-33 (RWTexture2D BC3/BC1) and consumed by distance_cluster.fx — [NOT PRESENT] (files) / runtime [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:86,179

<!-- migrated from docs-migration extract batch-21 -->
### Archive and texture population
- `file.db` v3: 442,067 live records, 606,849 deleted, 38 archives (`data0..data33` + `de_de0`, `en_us0`, `fr_fr0`, `ru_ru0`) — [LEAD] — src: DA/DOC-AUDIT-FACTS.md:40-41; DA/DOC-AUDIT-REPORT.md:70
- RDA entry `+0x218` = UncompressedSize, `+0x220` = Unix mtime (57,294 entries) — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:57-58
- 160,374 `.dds`, 0 unreadable; formats: 87,564 DX10 BC7_UNORM, 69,658 DXT1 512² 1-mip (tint pages), 2,562 DXT1 mips, 423 BC4U, 62 DXT5, 30 BC7 1-mip, 22 uncompressed 32bpp 1-mip, 17 DXT5 1-mip, 6+5 `q`, 5+3 8bpp, 4+2 `t`, 3 32bpp, 2 BC7_SRGB, 2 R8G8, 2 BC6H_SF16, 1 DX10 #34 (R16G16_FLOAT BRDF LUT), 1 R8G8B8A8; `q`/`t` = Anno fourCCs for sky panorama pair — [LEAD] — src: DA/DOC-AUDIT-FACTS.md:54-61
- Material slots name `.psd`/`.png`; shipped `<stem>_{diff,norm,height}_{0,1,2}.dds` (`_0` 1024 11 mips, `_1` 512, `_2` 256); which level engine selects NOT established — [UNKNOWN] — src: DA/DOC-AUDIT-FACTS.md:62-65
- Shader sources shipped: 89 `.fx` + 67 `.fxh` in `data1.rda` (e.g. `terrain_baking.fx` 42,828 B, `terrain.fxh` 79,545 B) + 56,832 `.fxo`; `terrain_tundra.fx` absent — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:59-62
- `assets.xml` 289,292,488 B — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:85
- Shipped Lua: `bench.lua`/`benchmark.lua` (+ `.pyc`), 27 Lua files — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:79-80
- Anno 1800 install 4,144 files, 97.1 GB — [LEAD] — src: DA/HANDOFF-DEEPSEEK-ANNO117-2026-11-07.md:17-20
- `ENGINE-GRAPHICS-SETTINGS` value `0.39363` (bytes `6c 89 c9 3e`), not 0.39347 — [LEAD] — src: DA/DOC-AUDIT-REPORT.md:71-72

<!-- migrated from docs-migration extract batch-22 -->

### Archive reach / unfollowed references (READER-REACH, Anno 1800)
- Anno 1800 --verify-all: 442,067 files OK, 0 failed, 80,587,678,611 B — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-REACH-2026-11-11.md:62-65
- Material sets 20 / 527 materials, every Repetition and AlphaSharpness present — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-REACH-2026-11-11.md:68-69
- --island-refs: 104 fields carry a game path; 250,907 reference occurrences followed, 98,318 not (by family: .cfg->.png 29,506; .cfg->.rdm 22,446; .cfg->.psd 21,622; .prp->.psd 15,026; .prp->.png 5,899; .cfg->.prp 3,483; materialset.xml->.png/.psd 336) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-REACH-2026-11-11.md:76,82-100
- Largest unfollowed fields: Config/Models/Config/Animations/Config/FileName .rdm 21,459; cSeparateAOTex .png 17,483; Prop/Materials/Material/cPropNormalTex .psd 13,438; cHeightMap .png 7,705; cWindRippleTex .psd 7,665; material set SlushDiffuse/Normal/HeightTexture 101 each + SubSurfaceTexture 33 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-REACH-2026-11-11.md:102-115
- scale-audit: 2,181,668 prop instances, 93,195 objects (45,813 with shipped scale); water-audit: 521 River splines / 8,217 knots (500 with WaterColor); sessions: 93 templates/176 elements, 301 island infos; editor level: dimensions == GridWidth*UnitScale on 301 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-REACH-2026-11-11.md:77-80

<!-- migrated from docs-migration extract batch-23 -->
### Archive order and file.db
- Boot chain: engine.ini -> maindata\file.db (archives + one live record per path) -> maindata\checksum.db (MD5 verifies file.db) -> archives in ArchiveFiles order -> assets.xml -> properties.xml -> templates.xml -> engine config — [PROVEN (per ENGINE-BOOT-ORDER.md, cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:14
- ArchiveFiles order on install: 0..21 data0..data21, 22..33 data22..data33, 34..37 de_de0, en_us0, fr_fr0, ru_ru0, last maindata/ru_ru0.rda; 38 entries; positional, later replaces earlier; patch archives not loaded by name/date — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:24
- file.db: 442,067 live records, 0 duplicate paths, 606,849 tombstones, 5,278 memory-resident (ArchiveIndex -1), sorted by path, MD5 4e72cc883480ea26b719089537dd6981 (one install/version) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:39
- latest-audit: 436,789 checked, 0 stale, 0 missing; bundle/page counts per archive (data6 91/68,802; data11 13/8,358; data13 36/12,806; data16 29/12,381; data21 16/2,032; data22 16/2,989; data24 56/20,113; data25 26/21,362; data27 5/876; data29 1/6); 116 islands have pages in a later archive than their bundle; no shipped base/patch field — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:58
- archive-audit merge: 441,372 merged vs 442,067; 695 virtual .a7m|member records (gamedata.data/rd3d.data addressed by offset inside bundle); 0 differences otherwise — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:94
- Island origins: moderate_3rdparty06_01 bundle data21 pages data11; colony03_a01_01 data13/data13; colony03_d_02 data13/data13; colony01_m_06 data24/data24 (417 pages) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:131
- Skipped: editor command list / "what this means" — tooling — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ARCHIVE-ORDER.md:110-127

<!-- migrated from docs-migration extract batch-29 -->
### Shader archive contents (SDT, SSM)
- data/shaders/cache/*.fxo in maindata\data1.rda: 56,832 entries 9,202,344,272 B; data1.rda info 57,000 entries 9,204,721,249 B, plain (uncompressed); remainder 2,376,977 B = 156 .fx/.fxh (2,284,401 B) + 12 data/shaders/binaries/*.fxb (92,576 B) — [PROVEN counts / INFERRED per-archive attribution] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:225-236
- Shader sources: data/shaders/fx/ 89 .fx + data/shaders/include/ 67 .fxh = 156 files 2,284,401 B; water_ocean.fx 57,960 B, functions_water.fxh 16,693 B, constants_water.fxh 2,775 B — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:28-42
- No shipped data file holds the define table; 12 .pfx post-effect configs; filedb_leaves.tsv (605,409 .fxo, 15 first/299 second hashes) does NOT match live file.db (56,832/1/98) — from another build, not current corpus — [NOT PRESENT (scan) / PROVEN mismatch] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-DEFINE-TABLE.md:310-314, :328-332
- SequenceCore --extract takes one exact path and writes one file (Program.cs:333-353), not a directory (corrects ENGINE-WATER.md §0) — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/SHADER-SOURCE-MAP.md:37-42

### Archive override order (CFG-AUDIT)
- data/config/export/main/asset/assets.xml ships in 23 archives (data0..data33; 90,951,631 B -> 289,292,488 B); file.db one record per path (442,067 records, 0 duplicates), assets.xml record ArchiveFileIndex -> archive 33; engine builds archive array in ArchiveFiles order: FUN_14007db50 (0x14007ded7 reads "ArchiveFiles", 0x14007e402 allocates one 0xa8-byte object per 0x28-byte entry); FUN_14009eb20 reads ArchiveFileIndex (0x14009f377); full evidence old ENGINE-ARCHIVE-OVERRIDE.md — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:343-351
- Reading data0.rda directly gives stale asset document; record 120243 fortress_platforms_02 (GU18.4, 8 variation configs) present only from data16 on — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:353-355

### Content layers in the archives (CONTENT-LAYERS)
- Live index file.db v3: 442,067 live files, 38 archives (SequenceCore --find; sizes = uncompressed) — [PROVEN (index)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:14-16
- data\script 4,850 files 70,091,825 B: lib\ 4,630 / 68,682,814 B CPython 3.5 stdlib (2,078 .py, 2,053 .pyc; site-packages pip 8.1.2, requests 2.11.1, jira 1.0.7, tlslite 0.4.9, oauthlib, setuptools); pydevd\ 191 / 1,363,077 B; 29 Anno-authored files 45,934 B (flow\__init__.py, trigger.py, level.py, decorator.py, condition.txt; benchmark\bench.lua, benchmark.lua playlist {12,12,12,13,13,13,14,14,14}, test1.py loads session 5100000, __init__.py; system\__init__.py imports Anno6 module, stdoutcatcher.py -> Anno6.Console.print; support\jira.py/jira.txt; predefs\anno6.pypredef (Console, Game, Session, UI, Cheat, Quest); core\json.lua; automation\visitallmarkets.lua; 13 cached .pyc incl. scripts/tls, scripts/tlsdb, feedback with no shipped source) — [PROVEN (index)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:20-53
- Script hosts: CPython 3.5 (Bin\Win64\python35.dll 4,426,752 B; .pyc magic 16 0d 0d 0a = 3350); Lua 5.3 (exe string "Lua 5.3", one hit in Lua core) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:55-60
- data\config 417 files 658,168,857 B: export\main\asset\assets.xml 289,292,488 B; properties.xml + templates.xml 2,076,316 B (the three boot documents); gui\texts_*.xml 13 languages 107,214,725 B; engine\ 154 / 1,039,041 B; http\ 78 / 8,685,289 B (in-game browser JS); portraitcam\ 84; street\ 47; game\ 5 (camera.xml, meta_background_camera.a6cam, shortcuts); online\ 2; defaultstamp\ + scenedata.json 17 — [PROVEN (index) / LEAD "read at boot"] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:64-77
- data\config\engine: ambientsettings (27 global + 89 local) 116 / 465,766 B; material_sets 19 / 156,527 B (terra_01.xml 11,606 B); posteffects\post 12 .pfx / 11,002 B; prop_sets\prop_sets.xml 61,715 B; enginesettings\default.xml + extended.xml 7,731 B (view distance, LOD distances per quality); underwater\underwater.xml 1,788 B; unit_scales\unit_scales.xml 6,080 B; animations.db + imageinfos\ 328,432 B — semantics only from exe readers — [PROVEN (index) / LEAD purposes] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:79-93
- data\infotips 788 JSON per asset GUID (25000020.json 186,862 B), tooltip layout/icon/text refs — [PROVEN (index)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:24, :95-98 **[Job 183, 2026-12-29: 788 JSON count confirmed; runtime-source claim WRONG/partial: installed exe loads only `data/infotips/export.bin` (`0x141f6e005`); 25000020.json differs (7 vs 9 root children); see "Job 183".]**
- Geometry locations: <island>.a7m|_gamedata/<island>/*.ctt (63 per medium island), *.tmc (26), rd3d.data (35 attributes, 19 tags), gamedata.data (87 tags, 34 attributes); data\graphics\**\*.cfg + .ifo + .bfg (244 models / 3,459 instances on one island); ".rdm 23,790 files" labelled animations (likely meshes — unconfirmed); .dds 160,374 files; shaders 156 sources + 56,832 .fxo — [PROVEN counts / LEAD (old doc) rdm label] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CONTENT-LAYERS.md:100-113

<!-- migrated from docs-migration extract batch-31 -->
### maindata layout
- `maindata/file.db` archive index: 442,067 live records, 5,278 small files resident in it; `data0..data33.rda` (34 content archives); `de_de0`, `en_us0`, `fr_fr0`, `ru_ru0` `.rda` per-language voice; `checksum.db` install checksums — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:8-15
- STREAMING run: file.db v3, 442,067 live, 38 archives; checksum.db verifies index MD5 `5c95022cd1c0dc28055f03187bc14774`; file.db memory-mapped and hashed in one pass — [MEASURED (install-specific)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/STREAMING.md:22,42-43
- Per-archive contents (files, GB, top types, top folders), e.g. data0 5,640 (.py/.pyc/.json; data/script/lib); data1 57,000 / 8.57 GB (.fxo 56,832, .fx 89, .fxh 67, .fxb 12); data2 42,008 (.dds 35,622, ui/2kimages); data3 65 (.bk2 59, .bik 6); data5 213 (.a7t/.a7te/.a7tinfo 71 each, data/sessions/maps); data6 83,487 / 8.5 GB (.dds 39,152, .ctt 29,421, .tmc 14,157, .png 396, .a7m 132, data/sessions/islands); data7 859 (data/sessions/_benchmark); data8 34,177 / 10.8 GB (.dds, .rdm 8,307, .ifo 3,897, .cfg 3,024, .bfg 2,972); language archives ~17,700 .wem each; full table rows data0-data33 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:17-58
- File type totals: .dds 160,374; .wem/.bnk 70,997/59; .fxo/.fx/.fxh/.fxb 56,832/89/67/12; .ctt 52,547; .tmc 26,339; .rdm 23,790 (magic `RDM\x01`); .cfg/.bfg 7,927/7,885; .prp/.brp 3,405/3,424; .ifo 10,206; .fc 2,017; .rdp 307; .a7m/.a7minfo/.a7me 301/301/258; .a7t/.a7te/.a7tinfo 93 each; .data 695; .xml/.json 415/864; .png 979; .bk2/.bik 90; .pfx 12; .ani 30 (RIFF cursor); no-extension 6,439 (UI studio) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:60-84
- `.cfg` is XML (models, materials, bounds, PropContainers); `.bfg` FileDB companion holding `LowPolyData` (not in .cfg) + binary `PropContainers` (checked on barrel_pile_small_04); engine 0x141e59210 renames .cfg -> .bfg (LEA 0x141e59a29) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:70
- `.ctt` path 0x141dcfb40; `.tmc` reader 0x141ddcbe0; `.rdm` reader 0x144287560; `.data` FileDB open 0x14009c4b0 — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:67-77
- Full read of every file by magic: 442,067 files, 8 failures (7 HTML under data/config/http, data/config/gui; `data/sound/stt/en-us/acoustics/noisedict`); formats: DDS 160,374; FileDB 95,662 (+695 inside containers); RIFF:WAVE 71,000; CTT 52,547; PseudoXML 24,643; RDM 23,790; PHXW/I/S/E/T/B/C/V/L/P 6,357; Text 2,874; PythonBytecode 2,151; JSON 865; ~1,700 other named; 123 Unknown in 68 magics — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:191-223
- Boot document `assets.xml` in archive = 289,292,488 B (SHA-256 prefix 08b6cc7023aa); a local workspace copy (90,951,631 B, aff3f685d1db) is a different document — counts must come from the archive — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/STREAMING.md:76-94
- Engine opens assets.xml, properties.xml, templates.xml together at 0x1400e0ea8 / 0x1400e0ecf / 0x1400e0ef6 — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:521-522
- Island containers identified by content: RDA ("Resource File V") whose members include `rd3d.data` (UTF-16 0x1450763e0, opened at 0x1411764b6 in FUN_1411763e0) and `gamedata.data` (0x1450dda78, opened at 0x14072f29a): 301 island containers (typed roots reached only 136, then 244 across data/, dlc01/03/06/12, eoy21) — [LEAD (exe) / MEASURED (count)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:414-419,445-449,462-471

<!-- migrated from docs-migration extract batch-32 -->
### maindata inventory (FORMAT-INVENTORY)
- maindata\file.db index: 442,067 live files, 80,587,678,611 B; per-extension table e.g. .dds 160,374 (39.2 GB), .bk2 90, .fxo 56,832, .data 695, .wem 70,997, .ctt 52,547, .tmc 26,339, .rdm 23,790, .xml 415, .png 979, .bnk 59, .a7m 301, .bfg 7,885, .cfg 7,927, .a7t 93, .fc 2,017, .rdp 307, .ifo 10,206, no-ext 6,439, .brp 3,424, .prp 3,405, .fx 89, .fxh 67, .fxb 12, .a7minfo 301, .a7tinfo 93, .a7te 93, .a7me 258, .mem_bnk 5, .pfx 12, .db 2 (animations.db), .dat 1 (imageinfos.dat), .a6cam 1, .portraitcam* 84, .lua 31, .bin 17 (e.g. crossingdecal.txt.bin) — [PROVEN (game data, 2026-11-07)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:10
- .data files are archive members like <island>.a7m|gamedata.data (nested) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:17
- SequenceCore --verify-all: files 442,067 ok 442,067 failed 0; every path resolves and every block decompresses to declared size; does not prove format decoding — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:234

### RDA container reader (READER-CONTAINER-AND-TINT)
- Function map: 0x140076290 archive-stream ctor (vtable 0x145050388, 0x1400762ab); 0x140076d80 Rda_ReadHeader; 0x140076ea0 Rda_NextBlock; 0x140076f80 Rda_LoadBlock; 0x14007e480 CArchive_ReadDirectory; 0x14009f700 PathTrie_Insert; 0x14009fb60 PathTrie_Find; 0x140080910 VFS_Stat; 0x140080e20 VFS_Size; 0x140080500 VFS_Exists; 0x140080740 VFS_Open; 0x14007f5f0 CArchive_Mount; 0x14007f870 CArchive_MountEx; 0x14007f290 stream-open hook; 0x140077110 member read dispatcher; 0x1400935e0 streaming member inflate; 0x140093560 block inflate; 0x140166520 zlib uncompress entry — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:39
- Archive-stream object: +0x58 OS handle (via [DAT_144ec9518]); +0x60 mapped view; +0x68; +0x80 in-memory buffer; +0x98 0x318 header; +0x3a8 first block offset; +0x3b8 compressed scratch; +0x3c0 block header; +0x3e0 sub-header (flags&4); +0x3f0 second scratch; +0x400 block cursor; +0x410 decompressed buffer wrapper (FUN_140091830); +0x420 archive base offset added on SEEK_SET; +0x428 size override when +0x50 != 0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:59
- Vtable 0x145050388 slots: +0x18 0x140074c90 read (three sources); +0x20 0x140076680 seek (adds +0x420 when origin 0, then FUN_140075550); +0x28 0x1400766a0 tell (FUN_140075690 - base); +0x30 0x1400766c0 size; +0x40 0x140076620 open (thunk_FUN_14684dbd0 -> CFileIO_Open); +0x48 0x140076650 close (FUN_140075b10) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:76
- Header 0x318 bytes read at 0x140076d95..0x140076dae; magic "Resource File V2.2" at 0x145050360 compared via 0x14004e8b0; only consumed field u64 at +0x310 first block offset (0x140076e5b/0x140076e62); all other bytes zero in 5 shipped .a7m (colony01_d_06 0x3c2b, colony01_m_06 0x635e8, colony03_a01_01 0x4668d, colony03_d_02 0x21a3, moderate_3rdparty06_01 0x22662) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:92
- Block header 0x20 bytes: +0x00 u32 flags; +0x04 u32 entry count (max 0x989680, 0x140076f26); +0x08 u64 compressed size < 4 GiB (0x140076f33); +0x10 u64 uncompressed size (0x140076f3c); +0x18 u64 next offset (0x140076eee/0x140076efe); flags bit0 zlib (0x14007704b -> 0x140093560), bit1 checksum 0x14006ba80 (0x140077032), bit2 sub payload + 0x10 sub-header (0x14007707a) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:140
- Chain ends when current == size (0x140076ec3) or next > size (0x140076f1a) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:164
- Payload position = blockHeaderOffset - compressedSize (- 0x10 more if flags&4); on-disk order [sub payload][0x10 sub-header][main payload][0x20 block header]; sub size = first u32 of sub-header (0x14007709c); verified on colony03_d_02.a7m 2 blocks (flags 1, count 1, comp 42/40, uncomp 560) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:179
- Directory entry 0x230 bytes (stride IMUL 0x230 at 0x14007e6bf): +0x000 wchar_t[260] name (FUN_140051850 at 0x14007e6e2/0x14007e771); +0x208 absolute payload offset; +0x210 compressed size; +0x218 uncompressed size; +0x220, +0x228 u64 zero in all 5 files (meaning UNKNOWN); trie insert 0x14007e862 into CArchive+0x28 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:222
- Cross-check colony03_d_02: gamedata.data off 0x318 comp 7777 uncomp 58286; rd3d.data off 0x21c3 comp 11388 uncomp 270947 — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:256
- PathTrie: names lower-cased (0x14009f7bd ADD CX,0x20), split dir+leaf (0x1400a03b0), map at trie+0x18 (0x1400a0db0), nested trie node+0x40, insert 0x1400a0f20; value 7 qwords (0x38), last insert wins — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:271
- Trie value: +0x00 archive index (CArchive+0x50, 0x28 elems); +0x08 offset; +0x10 compressed; +0x18 uncompressed; +0x20 entry+0x220 (VFS_Size returns it - suspect); +0x28 block flags (VFS_Exists bit3, MountEx bit2, FUN_140077110 bits0-3); +0x2c archive index in CArchive+0xb0 (0x14007e7c7..0x14007e7d5); +0x30 shared lock/buffer (CArchive+0xa8) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:291
- Member read: 0x140074c90 third branch -> FUN_14007f290 -> CArchive_MountEx (0x14007f2f8); size check vs requested; flags bit2 = in-memory blob value+0x30; FUN_140077110 branches: bit3 invalid (0x140077148), bit2 in-memory memcpy (0x140077152..0x140077198, memcpy 0x1443d82b0), bit0 clear stored seek+read+checksum if flags&2 (0x1400771bb..0x14007725c), bit0 set streaming inflate 0x1400935e0 (0x140077212); allocator 0x1443d6124 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:320
- Member inflate 0x1400935e0 hard-requires 2-byte header 78 01 (0x140093859/0x14009385f; 78 9c/da/5e rejected); len -= 6 (header + Adler-32); 1 MiB output chunk (0x140093870); inflate loop 0x1401667d0; all members of 5 .a7m start 78 01 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:361
- Nested RDA: CArchive_ReadDirectory reads 0x104 bytes at entry+0x208 and memcmp (0x1443f7b00) with "Resource File V2.2" only when block flags low 4 bits are 0 (14007e87b..14007e910); nested offsets relative via +0x420 base — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:385
- Open: entry +0x220/+0x228 meaning; other header bytes; whether island path actually inflates through 0x1400935e0 not stepped — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:725
- Byte scan of exe: "DDS " 8 hits, "DXT1" 3, "DXT5" 2, "DX10" 6, ".dds" 1, ".ctt" 0, "Resource File V2.2" 1 (272,536 functions) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:743

<!-- migrated from docs-migration extract batch-34 -->

### Engine file access order (ETW FileIo capture, 2026-11-03)
- Engine opens `maindata\file.db` at +1.873 s, before any archive; then all 39 `.rda` in numeric order data0..data33, de_de0, en_us0, fr_fr0, ru_ru0 within 3 ms (+4.273..+4.276 s); `benchmark.rda` 720 ms later — [SUSPECT (capture)] — src: Old docs/T/FILEIO-TRACE.md:21-26,230-257
- Archives are re-opened per batch (181 creates/39 archives; data18.rda 95 times), read with buffered unaligned 16 KiB ReadFile (data3.rda 128 KiB), not memory-mapped; file.db read page-aligned: one whole-file read (589,185,296 B) + 2 MiB units = 2× file size — [SUSPECT (capture)] — src: Old docs/T/FILEIO-TRACE.md:27-34,259-310
- Engine probes loose paths mirroring archive layout (5,206 .rdm, 3,896 .dds, 2,077 .fc, `data\shaders\fx\*.fx`, `data\shaders\cache\`) and all fail; assets come from archives — [SUSPECT (capture)] — src: Old docs/T/FILEIO-TRACE.md:35-38,239,357-383
- All 4 language archives opened, only ru_ru0 read in that run; 22 archives opened and never read — [SUSPECT (capture)] — src: Old docs/T/FILEIO-TRACE.md:242-243,263-281
- Engine reads `engine.ini` after creating its log; savegame `.a7s` (meta/header/gamesetup/data) at +98.6 s — [SUSPECT (capture)] — src: Old docs/T/FILEIO-TRACE.md:119,240
- Member names inside .rda, file.db content, cached reads: not visible — [UNKNOWN] — src: Old docs/T/FILEIO-TRACE.md:397-416
- checksum.db (32 B) and `data\graphics\effects\water\caustics_1.dds` rows are paging artefacts — [SUSPECT (capture)] — src: Old docs/T/FILEIO-TRACE.md:385-393

<!-- migrated from docs-migration extract batch-37 -->
### Rendering-asset keyword sweep (non-water)
- 18-keyword sweep of archive index: 17,076 distinct paths; vegetation 9028 files/1.35 GB, decals 5995/1.01 GB, sky 751, particles 831, lighting 1606, post 766, fog 91, shadow 267, ambient 218 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/rendering/RENDERING-ASSETS-2026-11-12.md:13
- Shaders per subsystem: ambient (ambient_ssao.fx, probe_gi.fx, functions_scattering.fxh, constants_scattering.fxh, functions_ambient_occlusion.fxh, functions_probe.fxh, constants_probe.fxh); decals (prop_decal_detail, decal_pbr, prop_decal, decal_terrain, decal_generate_detail, model_decal, constants_decal.fxh); lighting (light.fx, functions_lighting_base, functions_pbr_lighting, functions_light, functions_oren_nayar_lighting, functions_tree_lighting, constants_light); particles (particle.fx, functions_particle, constants_particle); post (25 incl. posteffect_aa_bloom, lensflare, vignette, ssr, snowdrift, depth_of_field, mirage, worldend, godrays, cas, blur, motionblur, fisheye, radialblur, debugview, overdraw, colorgrade, colorize, prop_impostor, model_impostor, debug_post, constants_posteffect, constants/functions_impostor, posteffect_dof_blur.fxh); shadow (functions_shadow, shadow.fx, constants_shadow); sky (sky.fx, functions_sky.fxh); vegetation (prop_plant.fx, street.fx, functions_tree_lighting, prop_grass.fx) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/rendering/RENDERING-ASSETS-2026-11-12.md:27
- Full inventory CSV data/rendering-assets-1800.csv (path, bytes, family, subsystems, keywords) — research/anno1800/old-docs/... copy — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/rendering/RENDERING-ASSETS-2026-11-12.md:113
### Install index and DDS inventory
- maindata file.db v3: 442,067 live files, 38 archives (data0..data33 + de_de0, en_us0, fr_fr0, ru_ru0); merged 441,372; 695 virtual .a7m members; 5,278 resident skipped; 0 duplicate paths — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:8
- 160,374 .dds (39,222,297,477 B), 0 unreadable headers: 87,564 DX10 BC7_UNORM, 69,658 DXT1 512x512 one-mip (tint pages), 2,562 DXT1 with mips, 423 BC4U, 62 DXT5, plus BC6H, R8G8, R8G8B8A8, uncompressed 8/32-bpp; 20 format classes — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ALL-ISLAND-TESTS.md:48

<!-- migrated from docs-migration extract batch-39 -->

### file.db / archive stack
- `file.db` version 3, md5 `4e72cc883480ea26b719089537dd6981`, 38 archives (last `maindata/ru_ru0.rda`), 442,067 live files, 606,849 deleted, 5,278 resident, 442,067 distinct paths, 0 duplicate paths — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:38-49
- Index order: 0 = data0 … 33 = data33, then 34 de_de0, 35 en_us0, 36 fr_fr0, 37 ru_ru0 — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:83-85
- 695 virtual records of the form `<bundle>.a7m|<member>` (e.g. `…moderate_3rdparty06_01.a7m|rd3d.data`); because of them data7 shows 862 live records vs 859 members. `--archive-audit`: file.db 442,067 vs merged 441,372, missing 0, virtual 695, extra 0, different location 0, resident skipped 5,278 — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:226-230; Old docs/anno1800/audit/RDA-DATA-12-22.md:65-73
- Another count: 602 indexed sub-entries (`…a7m|gamedata.data`, `…a7m|rd3d.data`) for the 301 live bundles, which differs from the 695 virtual records above — [PROVEN; count contradiction noted] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:469-471
- Archive members are stored raw: every member of data0..33 reports `Size == StoredSize` and flags `None`, so there is no per-member compression at RDA level — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:53-56; Old docs/anno1800/audit/RDA-DATA-12-22.md:40-61; Old docs/anno1800/audit/RDA-DATA-23-33.md:27-31
- Contradiction: RDA-DATA-00-11 says "No zlib-compressed member exists". 12-22 and 23-33 show the `.a7m` is compressed internally:
  - `colony01_l_01.a7m|gamedata.data` stored 546,760 / size 1,536,296
  - `colony01_l_01.a7m|rd3d.data` stored 3,286,737 / size 10,656,944
  - `colony03_a03_01.a7m` 9,349,582 B yields a 38,674,475 B rd3d.data
  - [PROVEN (inner compression)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:55-56; Old docs/anno1800/audit/RDA-DATA-12-22.md:1181-1184; Old docs/anno1800/audit/RDA-DATA-23-33.md:455-459
- The winner per path is set by file.db (`duplicate paths 0`), and the newest layer wins:
  - assets.xml: archive 33, offset 306,648, stored 289,292,488
  - properties.xml: archive 31, offset 292,747,482, stored 629,867
  - templates.xml: archive 27, offset 288,852,439, stored 1,446,449
  - [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:406-416
- Live owners identified by size: unit_scales.xml 6,080 = data26; prop_sets.xml 61,715 = data25; camera.xml 6,563 = data25; datasets.xml 562,617 = data33; imageinfos.dat 305,856 = data33; infotips/export.bin 1,983,824 = data30; texts_english.xml 8,527,337 = data33 — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:417-423,392-394; Old docs/anno1800/audit/RDA-DATA-00-11.md:1418-1420
- Contradiction: 23-33 calls data25's `camera.xml` "the only copy in the whole install". 00-11 lists physical copies in data0 (3,062 B) and data11 (4,280 B); data25's is only the only *live* copy — [contradiction] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:180-181; Old docs/anno1800/audit/RDA-DATA-00-11.md:162
- data33 has 0 superseded members (the language archives do not override it); data24 has 2,304 superseded — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:425-428
- Live copies still found in data0..11: `terra_01.xml` 11,606 (data0), `underwater/underwater.xml` 1,788 (data0), `shaders/fx/terrain.fx` 2,809 and `include/terrain.fxh` 79,545 (data1), `m_beach_01.xml` 339 (data8), `moderate_l_01.a7minfo` 3,171 (data6). Superseded there:
  - `moderate_l_01.a7m` (live 3,222,729 = data16)
  - `ambientsettings/local/moderate_01.xml` (live 3,008; owner not established)
  - enginesettings `default.xml` (live 3,863; owner not established)
  - [PROVEN / owner UNKNOWN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:152-175; Old docs/anno1800/audit/RDA-DATA-12-22.md:122-128
- Physical copies of single paths:
  - `moderate_l_01.a7m`: data6 3,218,459, data13 3,218,850, data16 3,222,729 (live)
  - `moderate_c_01.a7m`: 17,714,401 (data12) / 17,709,902 (data13) / 17,690,560 (data14)
  - `airship.bfg`: 110,620 (data17) / 56,024 (data22) / live 211,176 (a later archive)
  - [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:111-129
- Live island bundle owners in data23..33: data24 56, data25 26, data26 1, data27 5, data29 1 = 89/301. colony01_m_05 live = data29 (2,204,997 B); colony01_c_01 live = data27 (23,235,009 B) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:475-490
- Each `assets.xml` is a cumulative full snapshot, growing from 246,448,240 B (data23) to 289,292,488 B (data33). Counts: data0 51,260 Asset / 58,562 Template; data10 50,580 / 59,087; data11 53,007 / 62,312; data33 141,882 `<Template>`, 900 distinct — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:430-451; Old docs/anno1800/audit/RDA-DATA-00-11.md:249-251,955-957,1079-1081
- Other asset documents:
  - `assetspc.xml` (243,712,968 B): a second, PC-specific registry, only in data25
  - `templates.xml`: the live template schema
  - `properties.xml`: the live property schema
  - `properties-toolone.xml`: `<ToolOneVersion>10`
  - `datasets.xml`: `<DataSets>` (e.g. `AchievementCategory` Id 251)
  - [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:185-186,246-249,273-274,298-299,341-343

### Archive roles (per-archive summary)
- data0..data11 — [PROVEN (paths); overlay and `data/dm` identity INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:1163-1224
  - data0: config, scripts, gamedata, texts
  - data1: all shaders (100 % live)
  - data2: UI (BC7 atlases, PHXS scenes; 34 % live)
  - data3: video
  - data4: fonts + blacklists (one regex per line; 5 of 12 language files are 0 B)
  - data5: map templates
  - data6: island bundles + pages
  - data7: benchmark fixture `data/sessions/_benchmark/`
  - data8: 3D graphics
  - data9: Wwise banks (26/391 live)
  - data10: overlay + `data/dm/` tree
  - data11: DLC01 Sunken Treasures + overlay + speech model (`data/sound/stt/en-us`, Sphinx-style)
- data12..data22 — [PROVEN (paths); DLC04..10 and cdlc names INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:1157-1176
  - data12: DLC01/DLC02 + base pool islands
  - data13: DLC03 arctic (`skybox_arctic2048.dds` 402,653,312 B)
  - data14: DLC04
  - data15: DLC05 + single-file override
  - data16: DLC06 colony02 + the full base moderate pool
  - data17: cdlc04 + dlc07
  - data18: low-mip `_3`/`_4` tails (7,754 each) + DLC08
  - data19: DLC09 + 2K UI + web UI (`data/config/http`)
  - data20: cdlc05
  - data21: eoy21 + cdlc06/07
  - data22: DLC10 scenario02
- data23..data33 — [PROVEN (paths); names INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:566-591,614-620
  - data23: cdlc08 industrial
  - data24: dlc11 + base pool
  - data25: dlc12 + assetspc + camera
  - data26: cdlc10
  - data27: cdlc09 + campaign + templates
  - data28: cdlc11
  - data29: cdlc12 + colony01_m_05
  - data30: cdlc13
  - data31: cdlc14 + properties
  - data32: cdlc15
  - data33: cdlc16 + live assets/datasets
  - The identities of `data/jp`, `data/dm`, `data/grand_gallery` and `data/eoy21` are INFERRED
- Totals: data0..11 45,803,552,753 B / 239,663 members / 179,159 live; data12..22 28,935,154,795 B / 144,443 members / 107,525 live; data23..33 20,325,086,857 B / 85,475 members / 79,253 live; all 38 `.rda` = 100,006,387,261 B — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:83; Old docs/anno1800/audit/RDA-DATA-12-22.md:1136-1137; Old docs/anno1800/audit/RDA-DATA-23-33.md:51
- The archives irrelevant to island rendering (data2, data3, data4, data7, data9) are 12.42 GB of data0..11 — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:1386-1390
- Open:
  - which archive holds the live `ambientsettings/local/moderate_01.xml` and `enginesettings/default.xml`
  - which archive wins for each of the 12,999 duplicate paths in data12..22 (only two checked)
  - where the other 212 live bundles live
  - [UNKNOWN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:1413-1420; Old docs/anno1800/audit/RDA-DATA-12-22.md:1270; Old docs/anno1800/audit/RDA-DATA-23-33.md:614-615
- Raw per-archive CSVs referenced: research/anno1800/old-docs/audit/ARCHIVE-FILES-2026-11-07.csv, research/anno1800/old-docs/audit/ISLAND-FILES-2026-11-07.csv — [LEAD] — src: research/anno1800/old-docs/audit/

<!-- migrated from docs-migration extract batch-42 -->
### RDA container layout (from reference tool formats/rda.py bytecode; tool reader, engine reader not cited)
- Flags: 1 = zlib-compressed, 2 = XOR-encrypted, 4 = contiguous (one shared blob per block; old viewer name MemoryResident), 8 = deleted block; path field 520 B UTF-16LE — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:66
- V2.2: magic b'Resource File V2.2' 18 B, padding 766 -> first block pointer at 784, uint = u64, seed 1908874353; block header 32 B {flags u32, num_files u32, comp_hdr u64, uncomp_hdr u64, next_block u64}; entry 560 B {path[520] UTF-16LE, offset, comp, size, mtime, unused u64}; blob_info 16 B {comp, size} — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:79
- V2.0 (2070): magic 'Resource File V2.0' UTF-16LE 36 B, padding 1008 -> first block 1044, uint u32, block header 20 B, entry 540 B, blob_info 8 B, seed 666666 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:78
- V1.1 (1701): magic 'Crypted Resource File V1.1' 26 B (detected by decrypting head with seed 666666), header 260 B, count u32 at 256, entry '<256s5I' 276 B, latin-1 path, only bit 1 = zlib, data never encrypted — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:80
- Version detection reads first 64 bytes, magic prefix match — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:112
- Key stream: x = x*214013 + 2531011 mod 2^32; key word = (x>>16) & 0x7FFF little-endian 2 bytes (MSVC rand); XOR only even-length prefix, odd trailing byte untouched; decode order decrypt then zlib then size check — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:117
- Index walk: seek first_block_pos, read next_block; loop while 0 < next < file_size; later block entry with same path replaces earlier; tool's `seen` loop guard is a tool rule — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:137
- Block parse: skip if deleted or num_files == 0; headers at offset - comp_hdr_size; contiguous block layout on disk [compressed blob][blob_info][compressed headers][block header]; entry.offset is inside the decompressed blob; blob cached by blob_offset — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:157
- `.a7m` is an RDA V2.2 archive, one block per file, flag 1 (zlib), blocks chained, last pointing at end (write_v22 docstring); member order/block count not sampled from shipped data — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:206
- Old viewer RdaDirectory: 784/792/32/560/520; requires next == length and throws on num < 792 (stricter than tool); V2.0/V1.1 not implemented — viewer state, verify — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:827

<!-- migrated from docs-migration extract batch-44 -->
### Rendering asset inventory
- Keyword sweep (tree, vegetation, foliage, plant, grass, light, shadow, sun, sky, cloud, ambient, scattering, probe, particle, decal, fog, weather, post) gives 17,076 distinct paths; CSV data/rendering-assets-1800.csv by data/manifest-rendering-assets.py — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/rendering/RENDERING-DELIVERY-STATUS-2026-11-12.md:14-18
- Per subsystem files/bytes/shaders: vegetation 9,028/1,350,243,332/4; decals 5,995/1,011,408,069/7; lighting 1,606/291,538,460/7; particles 831/319,744,996/3; post 766/140,528,102/25; sky 751/432,271,971/2; shadow 267/5,004,651/3; ambient 218/711,526/7; fog 91/8,602,731/0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/rendering/RENDERING-DELIVERY-STATUS-2026-11-12.md:20-30
- Name-level inventory proves existence only, not consumption — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/rendering/RENDERING-DELIVERY-STATUS-2026-11-12.md:34-37

<!-- migrated from docs-migration extract batch-47 -->
### Index and archives (Anno 1800)
- `RdaConsole gameindex` reports `file.db` v3: live 442,067, deleted 606,849, resident 5,278, buffers 4, archives 38. `file_db_diff` parsed 7,757,227 records, 38 archives, 1,048,916 files, 0 mismatches. `format_audit` found 117 extensions, 442,067 files, 80,587,678,611 bytes. — [LEAD (old doc, unconfirmed)] — src: Old docs/tooling/DUAL-GAME-SCRIPTS.md:117-121
- `--archive-audit` reports 442,067 live records, 441,372 merged, 695 virtual `.a7m|member` records and 0 differences. `--latest-audit` reports 38 archives, 436,789 records, stale 0, missing 0. — [LEAD (old doc, unconfirmed)] — src: Old docs/process/CLEAN-CODE-AUDIT-2026-11-15.md:226-229,250-254
- 1800 FileDB schema ids are FileTree=3, PathMap=4, FileMap=5, with 11 attributes. Install layout: `maindata\file.db`, `checksum.db`, `Bin\Win64\Anno1800.exe`, confirming archive `data0.rda`. — [LEAD (old doc, unconfirmed)] — src: Old docs/tooling/DUAL-GAME-SCRIPTS.md:32-35,55-57
- `checksum.db = md5(md5(file.db) + "\r\n" + "5443083368c9be33b50e3fdb3a8fa287")`. The old doc says 1800 uses the same formula and salt as 117. The salt's address in Anno1800.exe is not given. — [LEAD (old doc, unconfirmed)] — src: Old docs/tooling/DUAL-GAME-SCRIPTS.md:51-52
